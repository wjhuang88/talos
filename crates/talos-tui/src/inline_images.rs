//! Recognize a whole paste, without consulting the filesystem or a shell.
//! Only the host can turn a candidate into an authorized attachment.

use std::ops::Range;
use std::path::Path;
use talos_core::submission::MAX_SUBMISSION_IMAGE_COUNT;

const UNSUPPORTED: &str = "Unsupported attachment. Drop local PNG, JPEG, GIF or WebP images.";
const INVALID: &str = "Invalid local image path. Use a local path or a file:/// URI.";

pub(crate) enum Paste {
    Text,
    Images(Vec<String>),
    Error(&'static str),
}

// Highlight by source range only. In particular a pasted literal label has
// no special style or identity. A visual line can cut through a real label.
pub(crate) fn runs(
    line: &str,
    offset: usize,
    ranges: impl Iterator<Item = Range<usize>>,
) -> Vec<(&str, bool)> {
    let mut pieces = Vec::new();
    let mut pos = 0;
    for range in ranges {
        let start = range.start.saturating_sub(offset);
        let end = range.end.saturating_sub(offset).min(line.len());
        if start < pos || start >= end || line.get(start..end).is_none() {
            continue;
        }
        if pos < start {
            pieces.push((&line[pos..start], false));
        }
        pieces.push((&line[start..end], true));
        pos = end;
    }
    if pos < line.len() || pieces.is_empty() {
        pieces.push((&line[pos..], false));
    }
    pieces
}

pub(crate) fn classify(text: &str) -> Paste {
    let mut rest = text.trim();
    let mut paths = Vec::new();
    let mut error = None;
    while !rest.is_empty() {
        let quoted = rest.starts_with(['\'', '"']);
        let Some((word, tail)) = next_word(rest) else {
            return Paste::Text;
        };
        rest = tail.trim_start();
        let uri = word.starts_with("file:");
        let path = if uri {
            let Some(path) = local_uri(&word) else {
                error = Some(INVALID);
                continue;
            };
            path
        } else {
            word
        };
        // On Windows the whole of //server/image.png can be a UNC prefix,
        // with no file name or extension. Check the spelling on every OS.
        if let Some(suffix) = path
            .strip_prefix(['/', '\\'])
            .and_then(|s| s.strip_prefix(['/', '\\']))
        {
            if !suffix.contains(['/', '\\', '.']) {
                return Paste::Text; // Preserve bare // and simple comments.
            }
            error = Some(INVALID);
            continue;
        }
        if !uri
            && (path.contains("://")
                || (!quoted
                    && (path.starts_with(['$', '~'])
                        || path.contains(['|', '<', '>', '*', '?', '$', '\u{60}']))))
        {
            return Paste::Text;
        }
        let file = Path::new(&path);
        let ext = file
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp") {
            if uri
                || path.starts_with("./")
                || path.starts_with("../")
                || (!ext.is_empty() && path.contains(['/', '\\']))
                || matches!(
                    ext.as_str(),
                    "pdf" | "svg" | "bmp" | "heic" | "tiff" | "tif" | "avif"
                )
            {
                error = Some(UNSUPPORTED);
                continue;
            }
            return Paste::Text;
        }
        if path.chars().any(char::is_control) {
            error = Some(INVALID);
            continue;
        }
        if paths.len() == MAX_SUBMISSION_IMAGE_COUNT {
            error = Some("Image attachment count limit exceeded.");
        } else {
            paths.push(path);
        }
    }
    match error {
        Some(message) => Paste::Error(message),
        None if paths.is_empty() => Paste::Text,
        None => Paste::Images(paths),
    }
}

// Terminal file managers use either whole-path quotes or escaped spaces.
// Do not interpret arbitrary shell syntax, variables or nested expressions.
fn next_word(text: &str) -> Option<(String, &str)> {
    if let Some(quote @ ('\'' | '"')) = text.chars().next() {
        let (word, tail) = text[1..].split_once(quote)?;
        return (tail.is_empty() || tail.starts_with(char::is_whitespace))
            .then(|| (word.to_owned(), tail));
    }
    let mut iter = text.char_indices().peekable();
    let mut word = String::new();
    while let Some((i, ch)) = iter.next() {
        if ch.is_whitespace() {
            return Some((word, &text[i..]));
        }
        if ch == '\\' && iter.next_if(|(_, c)| *c == ' ').is_some() {
            word.push(' ');
        } else {
            word.push(ch);
        }
    }
    Some((word, ""))
}

fn local_uri(uri: &str) -> Option<String> {
    let (authority, path) = uri.strip_prefix("file://")?.split_once('/')?;
    if (!authority.is_empty() && !authority.eq_ignore_ascii_case("localhost"))
        || path.contains(['?', '#'])
    {
        return None;
    }
    let mut bytes = path.bytes();
    let mut decoded = Vec::new();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let high = char::from(bytes.next()?).to_digit(16)?;
            let low = char::from(bytes.next()?).to_digit(16)?;
            decoded.push((high * 16 + low) as u8);
        } else {
            decoded.push(byte);
        }
    }
    let path = String::from_utf8(decoded).ok()?;
    #[cfg(not(windows))]
    let path = format!("/{path}");
    Path::new(&path).is_absolute().then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_images_quoted_names_are_literal_even_with_shell_metacharacters() {
        for path in [
            "/tmp/报价$5.png",
            r"C:\图片\报价$5.png",
            "/tmp/`price`*.jpg",
        ] {
            for quote in ['\'', '"'] {
                let quoted = format!("{quote}{path}{quote}");
                assert!(matches!(classify(&quoted), Paste::Images(paths) if paths == [path]));
                assert!(matches!(
                    classify(&format!("look at {quoted}")),
                    Paste::Text
                ));
            }
        }
        assert!(matches!(classify("$HOME/a.png"), Paste::Text));
        assert!(matches!(
            classify(r#""\\server\share\报价$5.png""#),
            Paste::Error(_)
        ));
    }

    #[test]
    fn inline_images_reject_network_paths_before_platform_extension_lookup() {
        for path in [
            r"/\network\image.png",
            r"\/network/image.png",
            r"\\network\image.png",
            "//network/image.png",
            r"\\network\share",
            r"\\network\share$\image.png",
            r"\\?\UNC\network\share\image.png",
            r#""\\network\shared image.png""#,
            "file:////network/image.png",
        ] {
            for paste in [path.to_owned(), format!("local.png {path}")] {
                assert!(matches!(classify(&paste), Paste::Error(INVALID)), "{paste}");
            }
            assert!(matches!(classify(&format!("see {path}")), Paste::Text));
        }
        for comment in ["//", "//note", "// example.png"] {
            assert!(matches!(classify(comment), Paste::Text));
        }
    }

    #[test]
    fn inline_images_parse_local_paths_without_expansion() {
        let Paste::Images(paths) =
            classify(r#"'目录/图 一.png' two\ words.JPEG "x y.webp" z.GiF "#)
        else {
            panic!("expected paths")
        };
        assert_eq!(
            paths,
            ["目录/图 一.png", "two words.JPEG", "x y.webp", "z.GiF"]
        );
        let Paste::Images(paths) = classify("file://localhost/C:/a%20b/%E7%BA%A2.png") else {
            panic!("expected URI")
        };
        assert_eq!(
            paths[0],
            if cfg!(windows) {
                "C:/a b/红.png"
            } else {
                "/C:/a b/红.png"
            }
        );
        for text in [
            "",
            "look at shot.png",
            "one.png and two.png",
            "hello\nfile.png",
            "/attach a.png",
            "$HOME/a.png",
            "https://host/image.png",
            "I wrote code.rs",
            "'a.png' trailing text",
        ] {
            assert!(matches!(classify(text), Paste::Text), "{text}");
        }
        for text in [
            "./test.pdf",
            "relative/document.txt",
            r"/\network\image.png",
            "file://remote/share/a.png",
            "file:///a%XZ.png",
            "file:///X:/x%00.png",
            "file:///a%FF.png",
            "//server/a.png",
            r"\\server\a.png",
            "a.png b.png c.png d.png e.png",
        ] {
            assert!(matches!(classify(text), Paste::Error(_)), "{text}");
        }
    }
}
