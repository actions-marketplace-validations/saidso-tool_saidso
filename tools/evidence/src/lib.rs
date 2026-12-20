//! Shared helpers for the evidence tools.
//!
//! The tools were ported from Node.js scripts and must produce the same bytes, so this module also holds
//! small JavaScript-compatible text helpers (JavaScript's whitespace set, UTF-16 string lengths and slices,
//! `String()` conversion and truthiness of JSON values, `toLocaleString("en-US")`).

pub mod chrome_pdf;

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use regex::{Regex, RegexBuilder};
use serde_json::Value;
use unicode_normalization::UnicodeNormalization;

pub use regex;

/// Errors are reported as one line on stderr.
pub type Result<T> = std::result::Result<T, String>;

/// The characters of JavaScript's `\s`, for use inside a regex character class.
#[macro_export]
macro_rules! js_ws {
    () => {
        r"\t\n\x0B\x0C\r \x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}"
    };
}

/// A regex compiled once, on first use.
#[macro_export]
macro_rules! re {
    ($pattern:expr) => {{
        static RE: std::sync::LazyLock<$crate::regex::Regex> =
            std::sync::LazyLock::new(|| $crate::regex::Regex::new($pattern).expect("valid regex"));
        &*RE
    }};
}

/// Runs a tool's main function: an error is printed to stderr and gives exit code 1.
pub fn finish(result: Result<ExitCode>) -> ExitCode {
    result.unwrap_or_else(|message| {
        eprintln!("error: {message}");
        ExitCode::FAILURE
    })
}

/// The project folder: `SAIDSO_ROOT` if set (and not empty), else the nearest folder at or above the current one
/// that holds both `Cargo.toml` and `docs/research/evidence.md`.
pub fn project_root() -> Result<PathBuf> {
    let dir = match std::env::var_os("SAIDSO_ROOT").filter(|d| !d.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => {
            let cwd = std::env::current_dir().map_err(|e| format!("current folder: {e}"))?;
            cwd.ancestors()
                .find(|d| d.join("Cargo.toml").is_file() && d.join("docs").join("research").join("evidence.md").is_file())
                .ok_or("no folder with Cargo.toml and docs/research/evidence.md at or above the current one; set SAIDSO_ROOT")?
                .to_path_buf()
        }
    };
    std::path::absolute(&dir).map_err(|e| format!("{}: {e}", dir.display()))
}

/// The research folder, `docs/research/` under the project root: evidence, reports and checks.
pub fn research_dir() -> Result<PathBuf> {
    Ok(project_root()?.join("docs").join("research"))
}

/// Reads a text file as UTF-8, replacing invalid bytes like Node's `readFileSync(path, "utf8")`.
pub fn read_text(path: &Path) -> Result<String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Writes a text file atomically: a temporary file next to it, then a rename, so an interrupted run never
/// leaves a half-written `docs/research/evidence.md`.
pub fn write_text(path: &Path, text: &str) -> Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = std::path::PathBuf::from(tmp);
    fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Today's date (UTC) as `YYYY-MM-DD`, for the Checked column of new rows.
pub fn today_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    // Howard Hinnant's days-to-civil algorithm.
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Whether `c` is in JavaScript's `\s` set.
pub fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}'
    )
}

/// JavaScript's `String.prototype.trim`.
pub fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_space)
}

/// JavaScript's `s.length`: the length in UTF-16 code units.
pub fn utf16_len(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

/// JavaScript's `s.slice(0, units)`, as Node would write it out: a surrogate pair cut in half
/// becomes U+FFFD.
pub fn js_prefix(s: &str, units: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for c in s.chars() {
        let len = c.len_utf16();
        if used + len > units {
            if used < units {
                out.push('\u{FFFD}');
            }
            break;
        }
        out.push(c);
        used += len;
    }
    out
}

/// JavaScript's `n.toLocaleString("en-US")` for a whole number.
pub fn en_us(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}

/// JavaScript's `String(v)` for a JSON value; `None` is `undefined`.
pub fn js_string(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => match n.as_f64() {
            Some(f) if n.is_f64() && f.fract() == 0.0 && f.abs() < 1e21 => format!("{f:.0}"),
            _ => n.to_string(),
        },
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| match item {
                Value::Null => String::new(),
                other => js_string(Some(other)),
            })
            .collect::<Vec<_>>()
            .join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// JavaScript truthiness of a JSON value; `None` is `undefined`.
pub fn js_truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(_) | Value::Object(_)) => true,
    }
}

/// Counts per key in first-seen order, printed like JavaScript's `JSON.stringify` of a counts object.
#[derive(Default)]
pub struct Tally(Vec<(String, usize)>);

impl Tally {
    pub fn add(&mut self, key: &str) {
        match self.0.iter_mut().find(|(k, _)| k == key) {
            Some((_, n)) => *n += 1,
            None => self.0.push((key.to_string(), 1)),
        }
    }

    pub fn to_json(&self) -> String {
        let fields: Vec<String> = self
            .0
            .iter()
            .map(|(k, n)| format!("{}:{n}", Value::from(k.as_str())))
            .collect();
        format!("{{{}}}", fields.join(","))
    }
}

/// How quote normalisation treats hyphens followed by whitespace.
#[derive(Clone, Copy)]
pub enum Hyphens {
    /// Leave them as they are.
    Keep,
    /// Rejoin words hyphenated across a line break or a space ("multi-\nline" and "multi- line" become
    /// "multi-line"), as PDF text copies often split them.
    Rejoin,
}

/// Normalises text for quote matching: NFKC, plain quotes and hyphens, no soft hyphens, single spaces,
/// lower case.
pub fn normalize_quote(s: &str, hyphens: Hyphens) -> String {
    let s: String = s
        .nfkc()
        .filter(|&c| c != '\u{AD}')
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{2032}' | '`' | '\u{B4}' => '\'',
            '\u{201C}' | '\u{201D}' | '\u{201E}' | '\u{2033}' => '"',
            '\u{2010}'..='\u{2015}' | '\u{2212}' => '-',
            c => c,
        })
        .collect();
    let s = match hyphens {
        Hyphens::Keep => s,
        Hyphens::Rejoin => {
            let s = re!(concat!("-[", js_ws!(), "]*\n[", js_ws!(), "]*")).replace_all(&s, "-");
            re!(concat!("([A-Za-z0-9_])-[", js_ws!(), "]+([A-Za-z0-9_])"))
                .replace_all(&s, "$1-$2")
                .into_owned()
        }
    };
    let s = re!(concat!("[", js_ws!(), "]+")).replace_all(&s, " ");
    js_trim(&s.to_lowercase()).to_string()
}

/// The looser form of [`normalize_quote`]: only letters, digits, `%` and `.` are kept, so PDF spacing and
/// hyphenation can't cause misses.
pub fn loose(s: &str, hyphens: Hyphens) -> String {
    normalize_quote(s, hyphens)
        .chars()
        .filter(|c| matches!(c, 'a'..='z' | '0'..='9' | '%' | '.'))
        .collect()
}

/// The private-term guard: the terms listed in `<root>/.private-terms` (one per line; blank lines and
/// lines starting with `#` are ignored), matched case-insensitively as substrings. Without the file the
/// guard is inactive.
pub struct PrivateTerms(Option<Regex>);

impl PrivateTerms {
    pub fn load(root: &Path) -> Result<Self> {
        let path = root.join(".private-terms");
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Self(None)),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        let terms: Vec<String> = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(regex::escape)
            .collect();
        if terms.is_empty() {
            return Ok(Self(None));
        }
        let pattern = RegexBuilder::new(&terms.join("|"))
            .case_insensitive(true)
            .build()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self(Some(pattern)))
    }

    /// Whether `text` contains a private term.
    pub fn found_in(&self, text: &str) -> bool {
        self.0.as_ref().is_some_and(|re| re.is_match(text))
    }
}
