//! Hard quotas and the lifetime of one turn's projected reports (ADR-175).
#[cfg(test)]
mod tests;

use std::io::SeekFrom;
use std::ops::Range;
use std::time::Duration;

use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
use tokio::time::timeout;

use super::{Binding, CommandOutputStorage, Page, Source, ToolCall, hint};

const MAX_BYTES: usize = 4 * 1024 * 1024;
const MAX_ENTRIES: usize = 8;
const MAX_DISK_BYTES: usize = 16 * 1024 * 1024;
const MAX_FILES: usize = 8;
// Even after release, observer redaction must remember issued IDs for this turn.
const MAX_ISSUED: usize = 256;
const IO_TIMEOUT: Duration = Duration::from_secs(5);

pub(super) const UNAVAILABLE: &str = "Command output unavailable (expired, released or not saved). Do not rerun the command to retrieve output.";
pub(super) const OFFSET: &str =
    "Invalid UTF-8 byte offset. Use a returned offset. Do not rerun the command.";
const MEMORY_ONLY: &str =
    "Command output capacity exhausted. Temporary storage is disabled. Do not rerun the command.";
const CAPACITY: &str =
    "Command output capacity exhausted. Release unwanted reports. Do not rerun the command.";
const STORAGE: &str = "Protected temporary storage unavailable or full. Do not rerun the command.";

/// Only the report may be written to disk. Its authority stays in memory.
enum Report {
    Memory(Box<str>),
    Temporary { file: File, len: usize },
}

impl Report {
    fn len(&self) -> usize {
        match self {
            Self::Memory(text) => text.len(),
            Self::Temporary { len, .. } => *len,
        }
    }

    async fn spill(text: &str) -> std::io::Result<Self> {
        // tempfile uses exclusive delete-on-close on Windows. Unix can fall
        // back to create + unlink. Check unlink before writing the first byte.
        let file = tokio::task::spawn_blocking(protected_file).await??;
        let mut file = File::from_std(file);
        for chunk in text.as_bytes().chunks(64 * 1024) {
            file.write_all(chunk).await?;
        }
        file.flush().await?;
        Ok(Self::Temporary {
            file,
            len: text.len(),
        })
    }

    async fn slice(
        &mut self,
        policy: &mut CommandOutputStorage,
        start: usize,
        budget: usize,
    ) -> Result<String, &'static str> {
        if start >= self.len() {
            return Err(OFFSET);
        }
        let end = start.saturating_add(budget).min(self.len());
        match self {
            Self::Memory(text) => text
                .get(start..text.floor_char_boundary(end))
                .map(str::to_owned)
                .ok_or(OFFSET),
            Self::Temporary { file, .. } => {
                let mut bytes = vec![0; end - start];
                bounded_io(policy, async {
                    file.seek(SeekFrom::Start(start as u64)).await?;
                    file.read_exact(&mut bytes).await
                })
                .await?;
                if bytes.first().is_some_and(|b| b & 0xc0 == 0x80) {
                    return Err(OFFSET);
                }
                // Trim only a code point split by the end of this page.
                if let Err(error) = str::from_utf8(&bytes) {
                    if error.error_len().is_some() || end == self.len() {
                        return Err(STORAGE);
                    }
                    bytes.truncate(error.valid_up_to());
                }
                String::from_utf8(bytes).map_err(|_| STORAGE)
            }
        }
    }
}

fn protected_file() -> std::io::Result<std::fs::File> {
    #[cfg(any(unix, windows))]
    {
        let file = tempfile::tempfile()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if file.metadata()?.nlink() != 0 {
                return Err(std::io::ErrorKind::PermissionDenied.into());
            }
        }
        Ok(file)
    }
    #[cfg(not(any(unix, windows)))]
    Err(std::io::ErrorKind::Unsupported.into())
}

pub(super) struct Entry {
    id: String,
    // Bound actual retained bytes, including potentially large wrapper inputs.
    source: Box<[u8]>,
    binding: Binding,
    report: Report,
    covered: Vec<Range<usize>>,
}

impl Entry {
    fn complete(&self) -> bool {
        self.covered.first() == Some(&(0..self.report.len()))
    }

    fn delivered(&mut self, mut range: Range<usize>) {
        // A preview, a denied page and a jump to EOF cannot close a gap.
        let first = self.covered.partition_point(|span| span.end < range.start);
        let last = self.covered.partition_point(|span| span.start <= range.end);
        if first != last {
            range.start = range.start.min(self.covered[first].start);
            range.end = range.end.max(self.covered[last - 1].end);
        } else if self.covered.len() >= 8192 {
            // More disjoint ranges than fit in the largest report at the
            // normal page size. Conservatively keep the entry unfinished.
            return;
        }
        self.covered.splice(first..last, [range]);
    }
}

pub(crate) struct Delivery {
    pub(super) id: String,
    // None explicitly releases this report, after the same authorization.
    span: Option<Range<usize>>,
}

#[derive(Default)]
struct Usage {
    memory: usize,
    reports: usize,
    disk: usize,
    files: usize,
}

impl Usage {
    fn fits(&self, bytes: usize) -> bool {
        self.reports < MAX_ENTRIES && bytes <= MAX_BYTES - self.memory
    }
}

#[derive(Default)]
pub(super) struct Store {
    policy: CommandOutputStorage,
    entries: Vec<Entry>,
    issued: usize,
}

impl Store {
    pub(super) fn new(policy: CommandOutputStorage) -> Self {
        Self {
            policy,
            ..Self::default()
        }
    }

    fn usage(&self) -> Usage {
        let mut used = Usage::default();
        for entry in &self.entries {
            used.memory += entry.source.len();
            match &entry.report {
                Report::Memory(text) => {
                    used.memory += text.len();
                    used.reports += 1;
                }
                Report::Temporary { len, .. } => {
                    used.disk += len;
                    used.files += 1;
                }
            }
        }
        used
    }

    pub(super) async fn retain(
        &mut self,
        call: &ToolCall,
        binding: Binding,
        text: &str,
    ) -> Result<String, &'static str> {
        if self.issued >= MAX_ISSUED {
            return Err(
                "Command output reference limit reached for this turn. Do not rerun the command.",
            );
        }
        let source = serde_json::to_vec(call)
            .map_err(|_| UNAVAILABLE)?
            .into_boxed_slice();
        let bytes = source.len().saturating_add(text.len());
        if source.len() > MAX_BYTES || text.len() > MAX_DISK_BYTES {
            return Err(CAPACITY);
        }
        let mut used = self.usage();
        while !used.fits(bytes) {
            let Some(index) = self.entries.iter().position(Entry::complete) else {
                break;
            };
            self.entries.remove(index);
            used = self.usage();
        }
        let report = if used.fits(bytes) {
            Report::Memory(text.into())
        } else {
            if self.policy == CommandOutputStorage::MemoryOnly {
                return Err(MEMORY_ONLY);
            }
            if used.files >= MAX_FILES {
                return Err(CAPACITY);
            }
            // A large normalized input may need room even if its report
            // spills. Check all placements of the eight residents and the
            // incoming report (at most 512), preferring the fewest writes.
            let mut residents: Vec<_> = self
                .entries
                .iter_mut()
                .filter(|entry| matches!(entry.report, Report::Memory(_)))
                .collect();
            let incoming = 1usize << residents.len();
            let plan = (1..2 * incoming)
                .filter(|mask| {
                    if used.files + mask.count_ones() as usize > MAX_FILES {
                        return false;
                    }
                    let mut moved = if mask & incoming != 0 { text.len() } else { 0 };
                    for (i, entry) in residents.iter().enumerate() {
                        if mask & (1 << i) != 0 {
                            moved += entry.report.len();
                        }
                    }
                    used.disk + moved <= MAX_DISK_BYTES && used.memory + bytes <= MAX_BYTES + moved
                })
                .min_by_key(|mask| mask.count_ones())
                .ok_or(CAPACITY)?;
            for (i, entry) in residents.iter_mut().enumerate() {
                if plan & (1 << i) != 0
                    && let Report::Memory(old) = &entry.report
                {
                    // Keep ID, authority and progress, even if a later write fails.
                    entry.report = bounded_io(&mut self.policy, Report::spill(old)).await?;
                }
            }
            if plan & incoming != 0 {
                bounded_io(&mut self.policy, Report::spill(text)).await?
            } else {
                Report::Memory(text.into())
            }
        };
        let id = format!("output_{}", uuid::Uuid::new_v4().simple());
        self.entries.push(Entry {
            id: id.clone(),
            source,
            binding,
            report,
            covered: Vec::new(),
        });
        self.issued += 1;
        Ok(id)
    }

    pub(super) fn source(&self, id: &str) -> Result<Source, &'static str> {
        let entry = self
            .entries
            .iter()
            .find(|e| e.id == id)
            .ok_or(UNAVAILABLE)?;
        Ok(Source {
            call: serde_json::from_slice(&entry.source).map_err(|_| UNAVAILABLE)?,
            binding: entry.binding.clone(),
        })
    }

    pub(super) async fn page(
        &mut self,
        page: Page,
        limit: usize,
    ) -> Result<(String, Delivery), &'static str> {
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.id == page.output)
            .ok_or(UNAVAILABLE)?;
        let start = page.offset;
        if page.release {
            if start != 0 {
                return Err(OFFSET);
            }
            return Ok((
                "Command output released.".into(),
                Delivery {
                    id: page.output,
                    span: None,
                },
            ));
        }
        let part = entry
            .report
            .slice(&mut self.policy, start, limit.saturating_sub(256))
            .await?;
        if part.is_empty() {
            return Err("Command output page budget too small. Do not rerun the command.");
        }
        let end = start + part.len();
        let total = entry.report.len();
        let mut text = format!("[Retained UTF-8 bytes {start}..{end} of {total}]\n{part}");
        if end < total {
            text.push_str(&hint(&entry.id, end));
        }
        Ok((
            text,
            Delivery {
                id: page.output,
                span: Some(start..end),
            },
        ))
    }

    pub(super) fn commit(&mut self, delivery: Delivery) -> Result<Option<Entry>, &'static str> {
        let index = self
            .entries
            .iter()
            .position(|e| e.id == delivery.id)
            .ok_or(UNAVAILABLE)?;
        match delivery.span {
            Some(range) => {
                self.entries[index].delivered(range);
                Ok(None)
            }
            None => Ok(Some(self.entries.remove(index))),
        }
    }
}

async fn bounded_io<T>(
    policy: &mut CommandOutputStorage,
    operation: impl Future<Output = std::io::Result<T>>,
) -> Result<T, &'static str> {
    // The store lock serializes I/O. A blocking worker can outlive a timeout
    // or a dropped future, even after release removes the report. Only allow
    // further spills once we know the worker returned its handle.
    let previous = std::mem::take(policy);
    let result = timeout(IO_TIMEOUT, operation).await.map_err(|_| STORAGE)?;
    *policy = previous;
    result.map_err(|_| STORAGE)
}
