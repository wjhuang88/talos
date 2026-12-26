//! Profile-bound global and session Markdown pages. See ADR-161.
//! The runtime supplies identity, current user evidence and permission admission.
//! This crate never extracts, ranks, injects or interprets notes.

pub mod notebook;

/// Bare tokens matched as word boundaries to catch prose-form credentials.
const SENSITIVE_WORD_TOKENS: &[&str] = &[
    "password",
    "secret",
    "token",
    "credential",
    "api_key",
    "apikey",
];

/// Structured patterns always sensitive (unambiguous multi-char sequences).
const SENSITIVE_SUBSTRINGS: &[&str] = &[
    "access_token",
    "refresh_token",
    "authorization:",
    "bearer ",
    "cookie:",
    "set-cookie",
    "private_key",
    "-----begin",
    "sk-ant-",
    "sk-proj-",
];

/// Check if content contains sensitive patterns that must not be persisted.
///
/// Uses word-boundary matching for bare tokens (password, secret, token)
/// to catch prose-form credentials like "my password is hunter2".
/// Uses substring matching for structured patterns (sk-ant-, bearer, etc.).
/// Does NOT use bare `sk-` substring (matches task-, risk-, disk-).
#[must_use]
pub fn is_sensitive_content(content: &str) -> bool {
    let lower = content.to_lowercase();

    // Structured patterns: safe substring match.
    if SENSITIVE_SUBSTRINGS.iter().any(|p| lower.contains(p)) {
        return true;
    }

    // Word-boundary tokens: match as whole words.
    for token in SENSITIVE_WORD_TOKENS {
        let mut search_from = 0;
        while let Some(pos) = lower[search_from..].find(token) {
            let abs_pos = search_from + pos;
            let after = abs_pos + token.len();
            let before_ok = abs_pos == 0
                || lower
                    .as_bytes()
                    .get(abs_pos - 1)
                    .is_some_and(|&c| !c.is_ascii_alphanumeric());
            let after_ok = after >= lower.len()
                || lower
                    .as_bytes()
                    .get(after)
                    .is_some_and(|&c| !c.is_ascii_alphanumeric());
            if before_ok && after_ok {
                return true;
            }
            search_from = abs_pos + 1;
        }
    }

    false
}
