//! Shared code for the SWE-chat tools: Python-compatible regular expressions, random draws and formatting,
//! the TypeScript type-only check, and helpers for the dataset folder.

pub mod pyfmt;
pub use pyrand;
pub mod pyre;
pub mod tsstrip;

use pyre::{NONE, PyRegex};
use std::sync::LazyLock;

/// The dataset folder argument without trailing slashes (`sys.argv[1].rstrip("/\\")`).
pub fn dataset_folder(arg: &str) -> String {
    arg.trim_end_matches(['/', '\\']).to_string()
}

/// A path as a single-quoted SQL string literal.
pub fn sql_path(path: &str) -> String {
    format!("'{}'", path.replace('\'', "''"))
}

static MASK: LazyLock<PyRegex> = LazyLock::new(|| PyRegex::new(r#"/(Users|home)/[^/\s\"']+"#, NONE));

/// Masks usernames in paths: `/Users/name` and `/home/name` become `/~`.
pub fn mask(text: &str) -> String {
    MASK.replace_all(text, "/~")
}

/// `str.splitlines()`: splits at every line boundary Python knows, without a trailing empty line.
pub fn splitlines(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if matches!(
            c,
            '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        ) {
            lines.push(&text[start..i]);
            start = i + c.len_utf8();
            if c == '\r' && chars.peek().is_some_and(|&(_, n)| n == '\n') {
                chars.next();
                start += 1;
            }
        }
    }
    if start < text.len() {
        lines.push(&text[start..]);
    }
    lines
}

/// The first `n` characters (code points) of `text`, like `text[:n]` in Python.
pub fn first_chars(text: &str, n: usize) -> &str {
    text.char_indices().nth(n).map_or(text, |(i, _)| &text[..i])
}

/// The last `n` characters (code points) of `text`, like `text[-n:]` in Python for `n > 0`.
pub fn last_chars(text: &str, n: usize) -> &str {
    assert!(n > 0, "text[-0:] is the whole text in Python");
    text.char_indices().rev().nth(n - 1).map_or(text, |(i, _)| &text[i..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_lines_like_python() {
        assert_eq!(splitlines("a\r\nb\rc\u{2028}d\n"), ["a", "b", "c", "d"]);
        assert_eq!(splitlines("\n"), [""]);
        assert!(splitlines("").is_empty());
    }

    #[test]
    fn masks_user_names() {
        assert_eq!(mask("cd /Users/ann/x && ls /home/bob"), "cd /~/x && ls /~");
    }
}
