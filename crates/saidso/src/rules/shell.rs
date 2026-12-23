//! Shell command parsing shared by the rules: splitting into segments, unquoting, heredocs, wrappers and variables.

use std::sync::LazyLock;

use regex::Regex;

#[derive(Debug, Clone)]
pub struct ShellSegment {
    pub raw: String,
    pub words: Vec<String>,
    /// True when this segment pipes its stdout into a downstream segment (`cmd | tail`).
    pub piped_into_next: bool,
    /// True when the next segment runs only if this one fails (`cmd || true`).
    pub or_next: bool,
}

/// Splits a shell command line on unquoted `;`, `&&`, `||`, `\n`, and `|` while tracking pipes.
pub fn split_shell(cmd: &str) -> Vec<ShellSegment> {
    let chars: Vec<char> = cmd.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut i = 0;

    let flush = |cur: &mut String, piped: bool, or_next: bool, out: &mut Vec<ShellSegment>| {
        let trimmed = cur.trim().to_string();
        cur.clear();
        if !trimmed.is_empty() {
            let words = shell_words(&trimmed);
            if !words.is_empty() {
                out.push(ShellSegment {
                    raw: trimmed,
                    words,
                    piped_into_next: piped,
                    or_next,
                });
            }
        }
    };

    while i < chars.len() {
        let c = chars[i];
        if in_single {
            cur.push(c);
            if c == '\'' {
                in_single = false;
            }
            i += 1;
            continue;
        }
        if in_double {
            cur.push(c);
            if c == '\\' && i + 1 < chars.len() {
                cur.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if c == '"' {
                in_double = false;
            }
            i += 1;
            continue;
        }
        if c == '\\' && i + 1 < chars.len() {
            cur.push(c);
            cur.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if c == '\'' {
            in_single = true;
            cur.push(c);
            i += 1;
            continue;
        }
        if c == '"' {
            in_double = true;
            cur.push(c);
            i += 1;
            continue;
        }
        // `#` comment outside quotes at word start
        if c == '#' && (cur.is_empty() || cur.ends_with(char::is_whitespace)) {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '\n' || c == ';' {
            flush(&mut cur, false, false, &mut out);
            i += 1;
            continue;
        }
        if c == '&' && chars.get(i + 1) == Some(&'&') {
            flush(&mut cur, false, false, &mut out);
            i += 2;
            continue;
        }
        if c == '|' && chars.get(i + 1) == Some(&'|') {
            flush(&mut cur, false, true, &mut out);
            i += 2;
            continue;
        }
        if c == '|' {
            let next_amp = chars.get(i + 1) == Some(&'&');
            flush(&mut cur, true, false, &mut out);
            i += if next_amp { 2 } else { 1 };
            continue;
        }
        cur.push(c);
        i += 1;
    }
    flush(&mut cur, false, false, &mut out);
    out
}

/// Tokenizes one shell segment into words, stripping outer quotes and keeping redirection tokens separate.
pub fn shell_words(seg: &str) -> Vec<String> {
    let chars: Vec<char> = seg.chars().collect();
    let mut words = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if in_single {
            if c == '\'' {
                in_single = false;
            } else {
                cur.push(c);
            }
            i += 1;
            continue;
        }
        if in_double {
            if c == '\\' && i + 1 < chars.len() && matches!(chars[i + 1], '"' | '\\' | '$' | '`') {
                cur.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if c == '"' {
                in_double = false;
            } else {
                cur.push(c);
            }
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            if !cur.is_empty() {
                words.push(std::mem::take(&mut cur));
            }
            i += 1;
            continue;
        }
        if c == '\'' {
            in_single = true;
            i += 1;
            continue;
        }
        if c == '"' {
            in_double = true;
            i += 1;
            continue;
        }
        // Redirect operators (`>`, `>>`, `2>`, `2>&1`, `&>`)
        if (c == '>' || c == '<')
            || (c.is_ascii_digit() && chars.get(i + 1) == Some(&'>') && cur.is_empty())
            || (c == '&' && chars.get(i + 1) == Some(&'>') && cur.is_empty())
        {
            if !cur.is_empty() {
                words.push(std::mem::take(&mut cur));
            }
            let mut op = String::new();
            op.push(c);
            i += 1;
            while i < chars.len() && matches!(chars[i], '>' | '<' | '&' | '1' | '2') && op.len() < 4 {
                if (chars[i] == '1' || chars[i] == '2') && !op.ends_with('&') {
                    break;
                }
                op.push(chars[i]);
                i += 1;
            }
            words.push(op);
            continue;
        }
        cur.push(c);
        i += 1;
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words
}

/// Strips leading `ENV=val` assignments and common wrappers (`env`, `command`, `time`) from a segment's words,
/// returning `(env_assignments, command_words)`.
pub(super) fn command_head(words: &[String]) -> (Vec<&str>, Vec<&str>) {
    let mut envs = Vec::new();
    let mut idx = 0;
    while idx < words.len() {
        let w = words[idx].as_str();
        if w == "env" || w == "command" || w == "time" {
            idx += 1;
            continue;
        }
        if let Some((k, _)) = w.split_once('=')
            && !k.is_empty()
            && (k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') || k.starts_with("$env:"))
        {
            envs.push(w);
            idx += 1;
            continue;
        }
        break;
    }
    let rest: Vec<&str> = words[idx..].iter().map(String::as_str).collect();
    (envs, rest)
}

pub(super) fn bin_base(word: &str) -> String {
    let s = word.replace('\\', "/");
    let base = s.rsplit('/').next().unwrap_or(&s);
    base.strip_suffix(".exe")
        .or_else(|| base.strip_suffix(".EXE"))
        .unwrap_or(base)
        .to_ascii_lowercase()
}

/// Replaces quoted string literals with `" "` so regexes never match flags or `>` inside quoted commit messages.
pub(super) fn strip_quoted(cmd: &str) -> String {
    static QUOTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""(?:[^"\\]|\\.)*"|'[^']*'"#).unwrap());
    QUOTED.replace_all(cmd, "\" \"").to_string()
}

/// Remembers shell variables assigned earlier in the same command (`S=build;`, `export S=build`, `$S = 'build'`).
pub(super) fn record_assignments(seg: &ShellSegment, vars: &mut std::collections::HashMap<String, String>) {
    let ws = &seg.words;
    if ws.len() >= 3 && ws[0].starts_with('$') && ws[1] == "=" {
        let name = ws[0][1..].trim_start_matches("env:").trim_start_matches("ENV:");
        vars.insert(name.to_ascii_lowercase(), ws[2].clone());
        return;
    }
    let (envs, words) = command_head(ws);
    let mut pairs: Vec<&str> = Vec::new();
    if words.is_empty() {
        pairs.extend(envs);
    } else if words[0] == "export" || words[0] == "local" || words[0] == "declare" {
        pairs.extend(words[1..].iter().copied());
    } else if words.len() == 1 && words[0].starts_with('$') {
        pairs.push(&words[0][1..]);
    }
    for p in pairs {
        if let Some((k, v)) = p.split_once('=') {
            let k = k.trim_start_matches("$env:").trim_start_matches("env:");
            if !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                vars.insert(k.to_ascii_lowercase(), v.to_string());
            }
        }
    }
}

/// Expands `$NAME`, `${NAME}`, `$env:NAME` and a leading `~` from variables set earlier in the command, then from
/// the environment the hook runs in (`$HOME`, `$TEMP`). `None` when something cannot be resolved (`$(...)`,
/// backticks, a variable set in an earlier command).
pub(super) fn expand_shell_vars(word: &str, vars: &std::collections::HashMap<String, String>) -> Option<String> {
    static VAR_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\$(?:\{([A-Za-z_][A-Za-z0-9_]*)\}|(?i:env):([A-Za-z_][A-Za-z0-9_]*)|([A-Za-z_][A-Za-z0-9_]*))")
            .unwrap()
    });
    if word.contains("$(") || word.contains('`') {
        return None;
    }
    let mut w = word.to_string();
    if w == "~" || w.starts_with("~/") || w.starts_with("~\\") {
        let home = crate::store::home_dir()?;
        w = format!("{}{}", home.to_string_lossy(), &w[1..]);
    }
    if !w.contains('$') {
        return Some(w);
    }
    let mut failed = false;
    let out = VAR_RE.replace_all(&w, |c: &regex::Captures| {
        let name = c
            .get(1)
            .or_else(|| c.get(2))
            .or_else(|| c.get(3))
            .map_or("", |m| m.as_str());
        if let Some(v) = vars.get(&name.to_ascii_lowercase()) {
            v.clone()
        } else if let Ok(v) = std::env::var(name) {
            v
        } else {
            failed = true;
            String::new()
        }
    });
    if failed || out.contains('$') {
        None
    } else {
        Some(out.into_owned())
    }
}

/// Removes heredoc bodies that are data (fed to `python`, `cat`, `tee`, ...), keeping bodies fed to a shell
/// (`bash <<EOF`, `sh -s <<EOF`, `pwsh`), which run as commands. Used by the blockable G1-SELF checks so text
/// that merely mentions saidso (docs, scripts being written) is not read as a command; a write that slips
/// through this way still shows up in the config check.
pub fn strip_data_heredocs(cmd: &str) -> String {
    strip_data_heredocs_except(cmd, &[])
}

/// Like `strip_data_heredocs`, also keeping bodies fed to one of `also_keep` (e.g. SQL clients), directly
/// (`sqlite3 db <<EOF`) or through a pipe (`cat <<EOF | psql`).
pub fn strip_data_heredocs_except(cmd: &str, also_keep: &[&str]) -> String {
    static HEREDOC_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"<<-?\s*(?:'([A-Za-z_][\w-]*)'|"([A-Za-z_][\w-]*)"|([A-Za-z_][\w-]*))"#).unwrap()
    });
    const SHELLS: &[&str] = &["bash", "sh", "zsh", "dash", "ksh", "fish", "pwsh", "powershell"];
    let mut out = Vec::new();
    let mut lines = cmd.lines();
    while let Some(line) = lines.next() {
        out.push(line);
        let Some(caps) = HEREDOC_RE.captures(line) else {
            continue;
        };
        let delim = caps
            .get(1)
            .or_else(|| caps.get(2))
            .or_else(|| caps.get(3))
            .map_or("", |m| m.as_str());
        let whole = caps.get(0).expect("match");
        let before = &line[..whole.start()];
        let after = &line[whole.end()..];
        let runs_body = |seg: &ShellSegment| {
            let (_, words) = command_head(&seg.words);
            words.first().is_some_and(|w| {
                let b = bin_base(w);
                SHELLS.contains(&b.as_str()) || also_keep.contains(&b.as_str())
            })
        };
        let mut feeds_shell = split_shell(before).last().is_some_and(runs_body);
        if !feeds_shell && after.trim_start().starts_with('|') {
            // `cat <<EOF | psql`: the body goes down the pipe chain that follows the marker.
            for seg in split_shell(after.trim_start().trim_start_matches('|')) {
                if runs_body(&seg) {
                    feeds_shell = true;
                    break;
                }
                if !seg.piped_into_next {
                    break;
                }
            }
        }
        if feeds_shell || delim.is_empty() {
            continue;
        }
        for body in lines.by_ref() {
            if body.trim() == delim {
                out.push(body);
                break;
            }
        }
    }
    out.join("\n")
}

/// Shells whose `-c` / `/c` / `-Command` argument is itself a command line.
pub(super) const SCRIPT_SHELLS: &[&str] = &["bash", "sh", "zsh", "dash", "ksh", "fish", "pwsh", "powershell", "cmd"];

/// Words that run the command after them: `sudo`, `env`, `timeout 5`, `xargs`, PowerShell's `&`, cmd's `start`.
const WRAPPERS: &[&str] = &[
    "&", ".", "sudo", "doas", "env", "time", "nice", "nohup", "exec", "command", "xargs", "timeout", "start", "call",
    "stdbuf", "ionice", "chronic",
];

/// Drops leading wrappers and their options from a command's words.
pub(super) fn strip_wrappers<'a>(words: &'a [&'a str]) -> &'a [&'a str] {
    let mut ws = words;
    while let Some(first) = ws.first() {
        if !WRAPPERS.contains(&bin_base(first).as_str()) {
            break;
        }
        ws = &ws[1..];
        while ws.first().is_some_and(|w| {
            w.starts_with('-')
                || (w.starts_with('/') && w.len() <= 3)
                || w.contains('=')
                || w.trim_end_matches(['s', 'm', 'h']).parse::<f64>().is_ok()
        }) {
            ws = &ws[1..];
        }
    }
    ws
}

/// Like `split_shell`, with `bash -c '...'`, `cmd /c ...` and `pwsh -Command ...` replaced by the commands they run.
/// Variables set for the nested shell (`HUSKY=0 bash -c '...'`) are put in front of each of its commands.
pub(super) fn split_commands(cmd: &str) -> Vec<ShellSegment> {
    fn expand(cmd: &str, depth: usize) -> Vec<ShellSegment> {
        let mut out = Vec::new();
        for seg in split_shell(cmd) {
            let (envs, words) = command_head(&seg.words);
            let inner = if depth < 3 {
                nested_script(strip_wrappers(&words)).map(|s| expand(&s, depth + 1))
            } else {
                None
            };
            let Some(mut inner) = inner.filter(|i| !i.is_empty()) else {
                out.push(seg);
                continue;
            };
            for s in &mut inner {
                s.words.splice(0..0, envs.iter().map(|e| (*e).to_string()));
            }
            if let Some(last) = inner.last_mut() {
                last.piped_into_next |= seg.piped_into_next;
                last.or_next |= seg.or_next;
            }
            out.extend(inner);
        }
        out
    }
    expand(cmd, 0)
}

/// The script a shell runs from its command line. `None` when it runs a file (`bash run.sh -c x`) or stdin.
fn nested_script(ws: &[&str]) -> Option<String> {
    let shell = bin_base(ws.first()?);
    if !SCRIPT_SHELLS.contains(&shell.as_str()) {
        return None;
    }
    let is_cmd = shell == "cmd";
    let is_ps = shell == "pwsh" || shell == "powershell";
    let mut i = 1;
    while let Some(w) = ws.get(i) {
        let lw = w.to_ascii_lowercase();
        let runs_rest = if is_cmd {
            matches!(lw.as_str(), "/c" | "//c" | "/k" | "//k")
        } else if is_ps {
            matches!(lw.as_str(), "-c" | "-command" | "-commandwithargs")
        } else {
            lw.starts_with('-') && !lw.starts_with("--") && lw.ends_with('c')
        };
        if runs_rest {
            let rest = ws.get(i + 1..).filter(|r| !r.is_empty())?;
            if rest.len() == 1 || !(is_cmd || is_ps) {
                // A POSIX shell runs one word; the ones after it are the script's arguments.
                return Some(rest[0].to_string());
            }
            // cmd and PowerShell run the rest of the line: keep quoted arguments together.
            let quoted: Vec<String> = rest
                .iter()
                .map(|w| match w {
                    w if !w.contains(char::is_whitespace) => (*w).to_string(),
                    w if w.contains('\'') => format!("\"{w}\""),
                    w => format!("'{w}'"),
                })
                .collect();
            return Some(quoted.join(" "));
        }
        let is_option = w.starts_with('-') || (is_cmd && w.starts_with('/'));
        if !is_option || lw == "-file" {
            return None;
        }
        // Options with a value: `bash -eo pipefail -c`, `pwsh -ExecutionPolicy Bypass -Command`.
        let takes_value = if is_ps {
            ws.get(i + 1).is_some_and(|n| !n.starts_with('-'))
        } else {
            !is_cmd && !lw.starts_with("--") && lw.ends_with('o')
        };
        i += if takes_value { 2 } else { 1 };
    }
    None
}
