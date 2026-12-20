//! Python `re` patterns, matched with Python's semantics.
//!
//! The patterns stay in Python syntax and are translated for `fancy_regex`, so that each match is the one Python's
//! `re` finds on a `str`: `\w`, `\d`, `\s` and `\b` use Python's Unicode classes (`\w` is letters, numbers and `_`;
//! `\s` also holds U+001C–U+001F), `$` also matches before a final newline, `^`/`$` follow `re.M` per group, and
//! `re.I` uses Python's case equivalents (`i` also matches `İ` and `ı`, `k` the Kelvin sign, `s` the long s).

use fancy_regex::{Captures, Regex, RegexBuilder};

/// Python's `\w`: letters, numbers and the underscore (for `str` patterns, with Unicode 16).
const WORD: &str = r"\p{L}\p{N}_";
/// Python's `\s`: Unicode white space plus the information separators U+001C–U+001F.
const SPACE: &str = r"\t-\r\x1c-\x20\x85\xa0\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}";
/// Python's `\d`: decimal digits.
const DIGIT: &str = r"\p{Nd}";

/// `re` flags.
#[derive(Clone, Copy, Default)]
pub struct Flags {
    pub ignore_case: bool,
    pub multiline: bool,
    pub dot_all: bool,
}

pub const NONE: Flags = Flags {
    ignore_case: false,
    multiline: false,
    dot_all: false,
};
pub const I: Flags = Flags {
    ignore_case: true,
    multiline: false,
    dot_all: false,
};

/// A compiled Python pattern.
pub struct PyRegex(Regex);

impl PyRegex {
    /// Compiles `pattern` (Python syntax) with `flags`. Panics on syntax the translation does not cover.
    pub fn new(pattern: &str, flags: Flags) -> Self {
        let translated = translate(pattern, flags);
        let regex = RegexBuilder::new(&translated)
            .backtrack_limit(usize::MAX)
            .delegate_size_limit(1 << 30)
            .delegate_dfa_size_limit(1 << 30)
            .build()
            .unwrap_or_else(|e| panic!("pattern {pattern:?} (as {translated:?}): {e}"));
        PyRegex(regex)
    }

    /// Like `re.compile(pattern).search(text) is not None`.
    pub fn search(&self, text: &str) -> bool {
        self.find_from(text, 0).is_some()
    }

    /// Start and end (byte offsets) of the first match at or after `pos`, like `pattern.search(text, pos)`:
    /// lookbehinds see the text before `pos`.
    pub fn find_from(&self, text: &str, pos: usize) -> Option<(usize, usize)> {
        self.0
            .find_from_pos(text, pos)
            .expect("regex match failed")
            .map(|m| (m.start(), m.end()))
    }

    /// Like `re.match`: a match that starts at the beginning of `text` (a search tries position 0 first, so
    /// it finds such a match whenever there is one).
    pub fn matches_at_start(&self, text: &str) -> bool {
        self.0
            .find(text)
            .expect("regex match failed")
            .is_some_and(|m| m.start() == 0)
    }

    /// Start and end of all non-overlapping matches, like `finditer`.
    pub fn find_iter<'r, 't>(&'r self, text: &'t str) -> impl Iterator<Item = (usize, usize)> + use<'r, 't> {
        self.0
            .find_iter(text)
            .map(|m| m.expect("regex match failed"))
            .map(|m| (m.start(), m.end()))
    }

    /// All non-overlapping matches, like `finditer`, as capture groups.
    pub fn captures_iter<'r, 't>(&'r self, text: &'t str) -> impl Iterator<Item = Captures<'t, str>> + use<'r, 't> {
        self.0.captures_iter(text).map(|c| c.expect("regex match failed"))
    }

    /// Like `re.sub(pattern, replacement, text)`; `replacement` uses `${1}` for groups.
    pub fn replace_all(&self, text: &str, replacement: &str) -> String {
        self.0
            .try_replacen(text, 0, replacement)
            .expect("regex match failed")
            .into_owned()
    }
}

/// Translates a Python pattern into `fancy_regex` syntax with the same matches.
pub fn translate(pattern: &str, flags: Flags) -> String {
    let chars: Vec<char> = pattern.chars().collect();
    let mut i = 0;
    let mut flags = flags;
    // global inline flags, which Python allows only at the start
    while chars[i..].starts_with(&['(', '?']) {
        let mut j = i + 2;
        let mut global = flags;
        while j < chars.len() && "ims".contains(chars[j]) {
            set_flag(&mut global, chars[j], true);
            j += 1;
        }
        if j == i + 2 || chars.get(j) != Some(&')') {
            break;
        }
        flags = global;
        i = j + 1;
    }
    let mut out = String::new();
    let mut stack = vec![flags];
    while i < chars.len() {
        let f = *stack.last().expect("group stack");
        let c = chars[i];
        i += 1;
        match c {
            '\\' => {
                let e = chars[i];
                i += 1;
                out.push_str(&escape_outside_class(e, f));
            }
            '[' => {
                let (class, next) = translate_class(&chars, i, f);
                out.push_str(&class);
                i = next;
            }
            '(' => {
                if chars.get(i) == Some(&'?') {
                    let rest: String = chars[i + 1..].iter().take(3).collect();
                    if rest.starts_with(':') || rest.starts_with('=') || rest.starts_with('!') {
                        out.push_str("(?");
                        out.push(chars[i + 1]);
                        i += 2;
                        stack.push(f);
                    } else if rest.starts_with("<=") || rest.starts_with("<!") {
                        out.push_str("(?");
                        out.push_str(&rest[..2]);
                        i += 3;
                        stack.push(f);
                    } else {
                        // scoped flags: (?m:...), (?i:...), (?-i:...)
                        let mut j = i + 1;
                        let mut scoped = f;
                        let mut on = true;
                        while j < chars.len() && chars[j] != ':' {
                            match chars[j] {
                                '-' => on = false,
                                flag @ ('i' | 'm' | 's') => set_flag(&mut scoped, flag, on),
                                other => {
                                    panic!("unsupported group syntax (?{other} in {pattern:?}")
                                }
                            }
                            j += 1;
                        }
                        out.push_str("(?:");
                        i = j + 1;
                        stack.push(scoped);
                    }
                } else {
                    out.push('(');
                    stack.push(f);
                }
            }
            ')' => {
                stack.pop();
                out.push(')');
            }
            '^' => out.push_str(if f.multiline { r"(?:\A|(?<=\n))" } else { r"\A" }),
            '$' => out.push_str(if f.multiline { r"(?=\n|\z)" } else { r"(?=\n?\z)" }),
            '.' => out.push_str(if f.dot_all { r"(?s:.)" } else { r"[^\n]" }),
            '*' | '+' | '?' | '|' => out.push(c),
            '{' => {
                let close = chars[i..].iter().position(|&x| x == '}').map(|k| i + k);
                let body: Option<String> = close.map(|k| chars[i..k].iter().collect());
                match body {
                    Some(b) if !b.is_empty() && b.chars().all(|x| x.is_ascii_digit() || x == ',') => {
                        out.push('{');
                        out.push_str(&b);
                        out.push('}');
                        i = close.expect("checked") + 1;
                    }
                    _ => out.push_str(r"\{"),
                }
            }
            _ => out.push_str(&literal(c, f)),
        }
    }
    out
}

fn set_flag(flags: &mut Flags, flag: char, on: bool) {
    match flag {
        'i' => flags.ignore_case = on,
        'm' => flags.multiline = on,
        's' => flags.dot_all = on,
        _ => unreachable!(),
    }
}

fn escape_outside_class(e: char, f: Flags) -> String {
    let word = format!("[{WORD}]");
    match e {
        'w' => word,
        'W' => format!("[^{WORD}]"),
        's' => format!("[{SPACE}]"),
        'S' => format!("[^{SPACE}]"),
        'd' => DIGIT.to_string(),
        'D' => format!("[^{DIGIT}]"),
        'b' => format!("(?:(?<={word})(?!{word})|(?<!{word})(?={word}))"),
        'B' => format!("(?:(?<={word})(?={word})|(?<!{word})(?!{word}))"),
        'A' => r"\A".to_string(),
        'Z' => r"\z".to_string(),
        'n' => r"\n".to_string(),
        't' => r"\t".to_string(),
        'r' => r"\r".to_string(),
        'f' => r"\x0c".to_string(),
        'v' => r"\x0b".to_string(),
        c if c.is_ascii_alphanumeric() => panic!("unsupported escape \\{c}"),
        c => literal(c, f),
    }
}

/// One character, with Python's case equivalents under `re.I`.
fn literal(c: char, f: Flags) -> String {
    if f.ignore_case && c.is_ascii_alphabetic() {
        let mut class = String::from("[");
        for x in case_equivalents(c) {
            class.push(x);
        }
        class.push(']');
        return class;
    }
    escape_char(c)
}

/// The characters `re.I` matches for an ASCII letter.
fn case_equivalents(c: char) -> Vec<char> {
    let lower = c.to_ascii_lowercase();
    let mut v = vec![lower, lower.to_ascii_uppercase()];
    match lower {
        'i' => v.extend(['\u{130}', '\u{131}']),
        'k' => v.push('\u{212a}'),
        's' => v.push('\u{17f}'),
        _ => {}
    }
    v
}

fn escape_char(c: char) -> String {
    if r"\.+*?()|[]{}^$#&-~".contains(c) {
        format!("\\{c}")
    } else if c.is_whitespace() || c.is_control() {
        format!("\\x{{{:x}}}", c as u32)
    } else {
        c.to_string()
    }
}

/// Translates a character class starting after its `[`; returns the class and the index after its `]`.
fn translate_class(chars: &[char], mut i: usize, f: Flags) -> (String, usize) {
    let mut out = String::from("[");
    if chars.get(i) == Some(&'^') {
        out.push('^');
        i += 1;
    }
    let mut first = true;
    loop {
        let c = chars[i];
        if c == ']' && !first {
            out.push(']');
            return (out, i + 1);
        }
        first = false;
        i += 1;
        let item = if c == '\\' {
            let e = chars[i];
            i += 1;
            match e {
                'w' => ClassItem::Set(WORD.to_string()),
                'W' => ClassItem::Set(format!("[^{WORD}]")),
                's' => ClassItem::Set(SPACE.to_string()),
                'S' => ClassItem::Set(format!("[^{SPACE}]")),
                'd' => ClassItem::Set(DIGIT.to_string()),
                'D' => ClassItem::Set(format!("[^{DIGIT}]")),
                'n' => ClassItem::Char('\n'),
                't' => ClassItem::Char('\t'),
                'r' => ClassItem::Char('\r'),
                'f' => ClassItem::Char('\x0c'),
                'v' => ClassItem::Char('\x0b'),
                x if x.is_ascii_alphanumeric() => panic!("unsupported class escape \\{x}"),
                x => ClassItem::Char(x),
            }
        } else {
            ClassItem::Char(c)
        };
        match item {
            ClassItem::Set(s) => out.push_str(&s),
            ClassItem::Char(lo) => {
                if chars.get(i) == Some(&'-') && chars.get(i + 1).is_some_and(|&x| x != ']') {
                    let mut hi = chars[i + 1];
                    i += 2;
                    if hi == '\\' {
                        hi = match chars[i] {
                            'n' => '\n',
                            't' => '\t',
                            x => x,
                        };
                        i += 1;
                    }
                    assert!(
                        !(f.ignore_case && (lo.is_ascii_alphabetic() || hi.is_ascii_alphabetic())),
                        "letter ranges under re.I are not supported"
                    );
                    out.push_str(&class_char(lo));
                    out.push('-');
                    out.push_str(&class_char(hi));
                } else if f.ignore_case && lo.is_ascii_alphabetic() {
                    for x in case_equivalents(lo) {
                        out.push(x);
                    }
                } else {
                    out.push_str(&class_char(lo));
                }
            }
        }
    }
}

enum ClassItem {
    Char(char),
    Set(String),
}

fn class_char(c: char) -> String {
    if r"\[]^-&~|".contains(c) {
        format!("\\{c}")
    } else if c.is_whitespace() || c.is_control() {
        format!("\\x{{{:x}}}", c as u32)
    } else {
        c.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_semantics() {
        // `$` also matches before a final newline
        assert!(PyRegex::new(r"a$", NONE).search("a\n"));
        assert!(!PyRegex::new(r"a$", NONE).search("a\nb"));
        assert!(PyRegex::new(r"(?m)a$", NONE).search("a\nb"));
        // `\b` follows Python's `\w`: a combining mark is not a word character
        assert!(PyRegex::new(r"e\b", NONE).search("e\u{301}"));
        // `\s` includes U+001C
        assert!(PyRegex::new(r"a\sb", NONE).search("a\u{1c}b"));
        // re.I equivalents
        assert!(PyRegex::new(r"(?i)tests", NONE).search("teſts"));
        assert!(PyRegex::new(r"link", I).search("lınK"));
        // scoped multiline
        assert!(PyRegex::new(r"(?m:^)x", NONE).search("a\nx"));
        assert!(!PyRegex::new(r"^x", NONE).search("a\nx"));
    }
}
