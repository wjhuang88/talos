//! GitHub Releases asset mapping for the system downloader (ADR-138).
use super::{Error, Language, Url, header};

pub(super) const ASSETS: &str = "https://release-assets.githubusercontent.com/";
const REPOSITORY_PATH: &str = "github-production-release-asset/1492908369/";

pub(in crate::bundle) fn github_base(language: Language, version: &str) -> String {
    format!(
        "https://github.com/wjhuang88/talos-plugins/releases/download/bundle-{}-v{version}/",
        language.id()
    )
}

// The time-limited query must never be included in an error or receipt.
// Check the original bytes before URL parsing can discard path segments.
pub(super) fn destination(headers: &header::HeaderMap) -> Result<Url, Error> {
    let mut locations = headers.get_all(header::LOCATION).iter();
    let location = locations.next().ok_or(Error::Response)?;
    if locations.next().is_some()
        || location.as_bytes().len() > 4096
        || headers.contains_key(header::CONTENT_RANGE)
        || headers.contains_key(header::CONTENT_ENCODING)
        || headers.contains_key(header::TRANSFER_ENCODING)
        || headers.get_all(header::CONTENT_LENGTH).iter().count() != 1
        || headers.get(header::CONTENT_LENGTH).is_none_or(|v| v != "0")
    {
        return Err(Error::Response);
    }
    let raw = location.to_str().map_err(|_| Error::Response)?;
    let (id, query) = raw
        .strip_prefix(ASSETS)
        .and_then(|s| s.strip_prefix(REPOSITORY_PATH))
        .and_then(|s| s.split_once('?'))
        .ok_or(Error::Response)?;
    // The asset path is a single UUID. Only the query is opaque.
    if id.len() != 36
        || !id.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
        || query.is_empty()
        || !query
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._~%+=&".contains(&b))
        || query.split('%').skip(1).any(|part| {
            part.as_bytes()
                .get(..2)
                .is_none_or(|pair| !pair.iter().all(u8::is_ascii_hexdigit))
        })
    {
        return Err(Error::Response);
    }
    let url = Url::parse(raw).map_err(|_| Error::Response)?;
    if url.as_str() != raw || url.origin().ascii_serialization() != ASSETS.trim_end_matches('/') {
        return Err(Error::Response);
    }
    Ok(url)
}
