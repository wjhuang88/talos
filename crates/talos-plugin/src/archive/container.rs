//! The single TBND v1 envelope and bounded Zstandard frame (ADR-118).

use super::{ArchiveError, Manifest, Result};
use crate::install::verify_artifact_digest;
use ruzstd::decoding::{BlockDecodingStrategy, FrameDecoder};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, io::Read};

const MAX_FILES: usize = 255;
const MAX_TOTAL: usize = 256 * 1024 * 1024;
const MAX_FILE: usize = 64 * 1024 * 1024;
const MAX_MANIFEST: usize = 1024 * 1024;
const MAX_WINDOW: u64 = 8 * 1024 * 1024;
// Bound work even if a frame emits little or no data per block.
const MAX_BLOCKS: usize = 65_536;

pub(super) fn safe_path(path: &str) -> bool {
    path.len() <= 240
        && path.split('/').all(|part| {
            let stem = part.split('.').next().unwrap_or_default();
            let device = matches!(stem, "con" | "prn" | "aux" | "nul")
                || ((stem.starts_with("com") || stem.starts_with("lpt"))
                    && stem.len() == 4
                    && matches!(stem.as_bytes()[3], b'1'..=b'9'));
            !device
                && !part.ends_with('.')
                && part
                    .as_bytes()
                    .first()
                    .is_some_and(u8::is_ascii_alphanumeric)
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-_".contains(&b))
        })
}

pub(super) fn split(bytes: &[u8]) -> Result<(&[u8], &[u8])> {
    let (header, rest) = bytes
        .split_first_chunk::<16>()
        .ok_or_else(|| ArchiveError::invalid("missing TBND header".into()))?;
    let [magic, version, manifest, payload] = header.as_chunks::<4>().0 else {
        return Err(ArchiveError::invalid("invalid TBND header".into()));
    };
    if magic == b"TBND" && u32::from_le_bytes(*version) != 1 {
        return Err(ArchiveError::unsupported("expected a TBND v1 file".into()));
    }
    if magic != b"TBND" {
        return Err(ArchiveError::invalid("expected a TBND v1 file".into()));
    }
    let m = u32::from_le_bytes(*manifest) as usize;
    let p = u32::from_le_bytes(*payload) as usize;
    if !(1..=MAX_MANIFEST).contains(&m) || p == 0 || m.checked_add(p) != Some(rest.len()) {
        return Err(ArchiveError::invalid("invalid TBND lengths".into()));
    }
    Ok(rest.split_at(m))
}

pub(super) fn read(
    manifest: &Manifest,
    manifest_len: usize,
    frame: &[u8],
    check: &dyn Fn() -> Result<()>,
) -> Result<BTreeMap<String, Vec<u8>>> {
    let components = manifest
        .components
        .iter()
        .map(|c| (&c.entry, c.size, &c.digest));
    let assets = manifest
        .assets
        .iter()
        .map(|a| (&a.entry, a.size, &a.digest));
    read_entries(components.chain(assets), manifest_len, frame, check)
}

pub(super) fn read_entries<'a>(
    declarations: impl Iterator<Item = (&'a String, usize, &'a String)>,
    manifest_len: usize,
    frame: &[u8],
    check: &dyn Fn() -> Result<()>,
) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut entries = BTreeMap::new();
    let mut total = 0;
    for (name, size, digest) in declarations {
        check()?;
        if entries.len() >= MAX_FILES {
            return Err(ArchiveError::invalid("more than 255 TBND entries".into()));
        }
        if !safe_path(name)
            || matches!(
                name.rsplit('/').next(),
                Some("manifest.toml" | "talos-plugin.toml")
            )
        {
            return Err(ArchiveError::invalid(
                "unsafe entry name or competing manifest".into(),
            ));
        }
        if size > MAX_FILE || size > MAX_TOTAL - manifest_len - total {
            return Err(ArchiveError::invalid(
                "expanded TBND size exceeds limit".into(),
            ));
        }
        total += size;
        if entries.insert(name.as_str(), (size, digest)).is_some() {
            return Err(ArchiveError::invalid(format!(
                "duplicate TBND entry: {name}"
            )));
        }
    }
    for name in entries.keys() {
        if name
            .match_indices('/')
            .any(|(i, _)| entries.contains_key(&name[..i]))
        {
            return Err(ArchiveError::invalid(format!(
                "{name}: file and directory conflict"
            )));
        }
    }
    let mut decoder = Payload::new(frame, total)?;
    let mut files = BTreeMap::new();
    // All paths are ASCII. This order is independent of manifest declaration order.
    for (path, (size, digest)) in entries {
        check()?;
        let mut data = vec![0; size];
        let mut hash = Sha256::new();
        for chunk in data.chunks_mut(64 * 1024) {
            check()?;
            decoder.fill(chunk, check)?;
            hash.update(chunk);
        }
        verify_artifact_digest(hash, digest)
            .map_err(|_| ArchiveError::invalid(format!("{path}: digest mismatch")))?;
        files.insert(path.to_owned(), data);
    }
    decoder.finish(check)?;
    Ok(files)
}

struct Payload<'a> {
    decoder: FrameDecoder,
    remaining: &'a [u8],
}

impl<'a> Payload<'a> {
    fn new(mut frame: &'a [u8], expected: usize) -> Result<Self> {
        // Only the content size and single segment bits are permitted. A zero
        // descriptor would omit the content size, even for a zero-byte payload.
        if !frame.starts_with(&[0x28, 0xb5, 0x2f, 0xfd])
            || !frame
                .get(4)
                .is_some_and(|&flags| flags != 0 && flags & 0x1f == 0)
        {
            return Err(ArchiveError::invalid(
                "unsupported TBND Zstandard frame".into(),
            ));
        }
        let mut decoder = FrameDecoder::new();
        decoder.set_max_window_size(MAX_WINDOW);
        decoder.init(&mut frame).map_err(|_| {
            ArchiveError::invalid("invalid Zstandard header or oversized window".into())
        })?;
        if decoder.content_size() != expected as u64 {
            return Err(ArchiveError::invalid(
                "Zstandard content size mismatch".into(),
            ));
        }
        Ok(Self {
            decoder,
            remaining: frame,
        })
    }

    fn advance(&mut self, check: &dyn Fn() -> Result<()>) -> Result<()> {
        while self.decoder.can_collect() == 0 && !self.decoder.is_finished() {
            check()?;
            if self.decoder.blocks_decoded() >= MAX_BLOCKS {
                return Err(ArchiveError::invalid("too many Zstandard blocks".into()));
            }
            self.decoder
                .decode_blocks(&mut self.remaining, BlockDecodingStrategy::UptoBlocks(1))
                .map_err(|_| ArchiveError::invalid("invalid Zstandard block".into()))?;
        }
        Ok(())
    }

    fn fill(&mut self, mut output: &mut [u8], check: &dyn Fn() -> Result<()>) -> Result<()> {
        while !output.is_empty() {
            self.advance(check)?;
            let n = self
                .decoder
                .read(output)
                .map_err(|_| ArchiveError::invalid("Zstandard read failed".into()))?;
            if n == 0 {
                return Err(ArchiveError::invalid("short TBND payload".into()));
            }
            output = &mut output[n..];
        }
        Ok(())
    }

    fn finish(mut self, check: &dyn Fn() -> Result<()>) -> Result<()> {
        self.advance(check)?;
        if !self.decoder.is_finished()
            || self.decoder.can_collect() != 0
            || !self.remaining.is_empty()
        {
            return Err(ArchiveError::invalid(
                "excess TBND payload or trailing frame data".into(),
            ));
        }
        Ok(())
    }
}
