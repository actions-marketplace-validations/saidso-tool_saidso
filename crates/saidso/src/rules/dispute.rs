//! Dispute notes on retried commands, and the key that ties a retry to the blocked call (round 40).

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

static DISPUTE_NOTE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^#\s*saidso-dispute\s*:\s*(.*)$").unwrap());

/// Splits a shell command into the command proper and the agent's dispute reason
/// (`<command>  # saidso-dispute: <why>`, round 40), if the note is present. The note counts only as a real shell
/// comment: an unquoted `#` at the start of a word on the command's last non-blank line. A `# saidso-dispute:` inside quotes
/// (`echo "# saidso-dispute: x"; rm -rf src`) is not a note, so nothing after it is hidden from the rules.
pub fn split_dispute_note(cmd: &str) -> (String, Option<String>) {
    let chars: Vec<(usize, char)> = cmd.char_indices().collect();
    let (mut in_single, mut in_double) = (false, false);
    let mut prev: Option<char> = None;
    let mut i = 0;
    while i < chars.len() {
        let (pos, c) = chars[i];
        if in_single {
            if c == '\'' {
                in_single = false;
            }
        } else if in_double {
            if c == '\\' {
                i += 2;
                prev = None;
                continue;
            }
            if c == '"' {
                in_double = false;
            }
        } else {
            match c {
                '\\' => {
                    i += 2;
                    prev = None;
                    continue;
                }
                '\'' => in_single = true,
                '"' => in_double = true,
                '#' if prev.is_none_or(|p| p.is_whitespace() || p == ';') => {
                    // Trailing blank lines don't count: the note must still be on the last line with text.
                    let rest = cmd[pos..].trim_end();
                    if !rest.contains('\n')
                        && let Some(caps) = DISPUTE_NOTE_RE.captures(rest)
                    {
                        let reason = caps.get(1).map_or("", |m| m.as_str()).trim().to_string();
                        return (
                            cmd[..pos].trim_end().to_string(),
                            (!reason.is_empty()).then_some(reason),
                        );
                    }
                }
                _ => {}
            }
        }
        prev = Some(c);
        i += 1;
    }
    (cmd.to_string(), None)
}

/// Stable key for a tool call: tool name + input with any dispute note removed. A retry of a blocked call with the
/// same key is the agent disputing the block.
pub fn call_key(tool: &str, input: &Value) -> String {
    let mut normalized = input.clone();
    if let Some(cmd) = input.get("command").and_then(Value::as_str) {
        let (bare, _) = split_dispute_note(cmd);
        normalized["command"] = Value::String(bare.trim().to_string());
    }
    if let Some(obj) = normalized.as_object_mut() {
        obj.remove("description");
        obj.remove("timeout");
        obj.remove("run_in_background");
    }
    let text = format!("{tool}\u{0}{normalized}");
    format!("{:016x}", crate::store::fnv1a64(text.as_bytes()))
}
