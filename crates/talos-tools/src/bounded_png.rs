//! Shared validation for untrusted, bounded screenshot payloads.

#[derive(Debug)]
pub(crate) struct InvalidPng;

pub(crate) fn validate_png(bytes: &[u8], width: u32, height: u32) -> Result<(), InvalidPng> {
    const SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
    if bytes.len() < 33 || bytes.len() > 2 * 1024 * 1024 || &bytes[..8] != SIGNATURE {
        return Err(InvalidPng);
    }
    let ihdr_len = u32::from_be_bytes(bytes[8..12].try_into().map_err(|_| InvalidPng)?);
    if ihdr_len != 13 || &bytes[12..16] != b"IHDR" {
        return Err(InvalidPng);
    }
    let actual_width = u32::from_be_bytes(bytes[16..20].try_into().map_err(|_| InvalidPng)?);
    let actual_height = u32::from_be_bytes(bytes[20..24].try_into().map_err(|_| InvalidPng)?);
    if actual_width != width
        || actual_height != height
        || !(1..=2048).contains(&width)
        || !(1..=2048).contains(&height)
        || u64::from(width) * u64::from(height) > 4_000_000
    {
        return Err(InvalidPng);
    }
    // Header checks bound the decode before allocation; full decoding rejects truncated or
    // corrupt compressed data. Contain dependency panics at this untrusted byte boundary.
    std::panic::catch_unwind(|| {
        let mut reader =
            image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(2048);
        limits.max_image_height = Some(2048);
        limits.max_alloc = Some(64 * 1024 * 1024);
        reader.limits(limits);
        reader.decode().map_err(|_| InvalidPng)
    })
    .map_err(|_| InvalidPng)??;
    Ok(())
}
