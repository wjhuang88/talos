//! Bound the central directory before indexing and stream each file with a hard cap.

use super::{ArchiveError, Result};
use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use zip::unstable::format::blocks::{Zip32CentralDirectoryEnd, ZipCentralEntryBlock};
use zip::{CompressionMethod, ZipArchive, unstable::read::ZipIterable};

const MAX_ENTRIES: usize = 256;
const MAX_TOTAL: u64 = 256 * 1024 * 1024;
const MAX_FILE: u64 = 64 * 1024 * 1024;
const MAX_MANIFEST: u64 = 1024 * 1024;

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

fn invalid_zip(error: zip::result::ZipError) -> ArchiveError {
    ArchiveError(format!("invalid ZIP: {error}"))
}

// Walk the same directory before indexing it. The general ZIP reader accepts
// trailing bytes and ignores the starting disk recorded for individual files.
fn directory_bounds(bytes: &[u8]) -> Result<(usize, u64)> {
    let mut directory =
        ZipIterable::try_new(Cursor::new(bytes), Default::default()).map_err(invalid_zip)?;
    let count = directory.len();
    if !(2..=MAX_ENTRIES).contains(&count) {
        return Err(ArchiveError("invalid ZIP entry count".into()));
    }
    let entries = directory.files().map_err(invalid_zip)?;
    let start = entries.reader_mut().position();
    let mut remaining = MAX_TOTAL;
    for entry in entries.by_ref() {
        let entry = entry.map_err(invalid_zip)?;
        let mut raw = &bytes[entry.central_header_start() as usize..];
        let block = ZipCentralEntryBlock::parse(&mut raw).map_err(invalid_zip)?;
        if block.disk_number != 0
            || !raw.starts_with(entry.name_raw())
            || block.file_name_length as usize != entry.name_raw().len()
        {
            return Err(ArchiveError(
                "invalid ZIP entry disk or name override".into(),
            ));
        }
        let limit = if entry.name_raw() == b"manifest.toml" {
            MAX_MANIFEST
        } else {
            MAX_FILE
        };
        if entry.size() > limit.min(remaining) {
            return Err(ArchiveError("expanded ZIP size exceeds limit".into()));
        }
        remaining -= entry.size();
    }
    let reader = entries.reader_mut();
    let end = reader.position();
    let footer = Zip32CentralDirectoryEnd::parse(reader).map_err(invalid_zip)?;
    if reader.position() != bytes.len() as u64
        || footer.disk_number != 0
        || footer.disk_with_central_directory != 0
        || usize::from(footer.number_of_files_on_this_disk) != count
        || usize::from(footer.number_of_files) != count
        || u64::from(footer.central_directory_offset) != start
        || u64::from(footer.central_directory_size) != end - start
    {
        return Err(ArchiveError("ambiguous or spanned ZIP directory".into()));
    }
    Ok((count, start))
}

pub(super) fn read(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>> {
    let (count, start) = directory_bounds(bytes)?;
    let mut zip = ZipArchive::new(Cursor::new(bytes)).map_err(invalid_zip)?;
    if zip.len() != count || zip.offset() != 0 || zip.central_directory_start() != start {
        return Err(ArchiveError(
            "duplicate ZIP name or ambiguous directory".into(),
        ));
    }
    zip.validate_header_consistency().map_err(invalid_zip)?;
    let mut files = BTreeMap::new();
    for i in 0..count {
        let file = zip.by_index(i).map_err(invalid_zip)?;
        let name = file.name().map_err(invalid_zip)?.into_owned();
        if !safe_path(&name)
            || name.as_bytes() != file.name_raw()
            || (name != "manifest.toml"
                && matches!(
                    name.rsplit('/').next(),
                    Some("manifest.toml" | "talos-plugin.toml")
                ))
        {
            return Err(ArchiveError(
                "unsafe entry name or competing manifest".into(),
            ));
        }
        if !file.is_file()
            || file.encrypted()
            // Reject DOS volume labels, directories, devices and reparse points.
            || file.external_attributes() & (0x08 | 0x10 | 0x40 | 0x400) != 0
            || file
                .unix_mode()
                .is_some_and(|mode| !matches!(mode & 0o170000, 0 | 0o100000))
            || !matches!(
                file.compression(),
                CompressionMethod::Stored | CompressionMethod::Deflated
            )
        {
            return Err(ArchiveError(format!("{name}: unsupported ZIP entry")));
        }
        let size = file.size();
        let mut data = Vec::new();
        file.take(size + 1)
            .read_to_end(&mut data)
            .map_err(|e| ArchiveError(format!("{name}: ZIP read failed: {e}")))?;
        if data.len() as u64 != size {
            return Err(ArchiveError(format!("{name}: expanded length mismatch")));
        }
        if files.insert(name, data).is_some() {
            return Err(ArchiveError("duplicate entry".into()));
        }
    }
    for name in files.keys() {
        if name
            .match_indices('/')
            .any(|(i, _)| files.contains_key(&name[..i]))
        {
            return Err(ArchiveError(format!("{name}: file and directory conflict")));
        }
    }
    Ok(files)
}
