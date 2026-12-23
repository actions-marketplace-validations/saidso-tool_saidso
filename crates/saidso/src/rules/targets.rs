//! What a bare `make` or `rake` runs, read from the Makefile or Rakefile in the folder it ran in.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

use super::shell::{ShellSegment, bin_base, command_head, follow_cd, split_commands, strip_wrappers};

const MAX_FILE_BYTES: u64 = 256 * 1024;

/// Replaces each `make` or `rake` call that names no target with the commands behind it, so they count as if the
/// agent had run them. A call whose default can't be read for certain stays as it is.
pub(super) fn with_default_targets(segments: Vec<ShellSegment>, output: &str, cwd: Option<&Path>) -> Vec<ShellSegment> {
    // make had nothing to run.
    let idle = output.contains("Nothing to be done for") || output.contains("is up to date.");
    let mut dir = cwd.map(Path::to_path_buf);
    let mut out = Vec::new();
    let last = segments.len().saturating_sub(1);
    for (i, seg) in segments.into_iter().enumerate() {
        let runs = dir
            .as_deref()
            .filter(|_| !idle)
            .map(|d| default_commands(&seg, d))
            .unwrap_or_default();
        dir = follow_cd(dir, &seg);
        // Where the output goes, and what follows, holds for everything the call runs.
        let redirect = seg
            .words
            .iter()
            .position(|w| w.contains('>'))
            .unwrap_or(seg.words.len());
        if runs.is_empty() {
            out.push(seg);
            continue;
        }
        for cmd in runs {
            for mut s in split_commands(&cmd) {
                s.words.extend_from_slice(&seg.words[redirect..]);
                s.piped_into_next |= seg.piped_into_next;
                s.or_next = seg.or_next;
                // As the command's last part, the call shows its exit code, whichever of these fails.
                s.and_next = seg.and_next || i == last;
                out.push(s);
            }
        }
    }
    out
}

fn default_commands(seg: &ShellSegment, dir: &Path) -> Vec<String> {
    let (_, words) = command_head(&seg.words);
    // `(cd api; make)`
    let words: Vec<&str> = words
        .iter()
        .map(|w| w.trim_start_matches(['(', '{']).trim_end_matches(')'))
        .filter(|w| !w.is_empty())
        .collect();
    let mut ws = strip_wrappers(&words);
    if ws.starts_with(&["bundle", "exec"]) {
        ws = &ws[2..];
    }
    let Some(tool) = ws.first() else {
        return Vec::new();
    };
    match bin_base(tool).as_str() {
        "make" | "gmake" => bare_make_file(&ws[1..], dir)
            .and_then(|f| read_small(&f))
            .and_then(|t| make_default(&t))
            .unwrap_or_default(),
        "rake"
            if ws[1..]
                .iter()
                .all(|w| matches!(*w, "-m" | "-q" | "-s" | "-t" | "--trace")) =>
        {
            ["rakefile", "Rakefile", "rakefile.rb", "Rakefile.rb"]
                .iter()
                .find_map(|f| read_small(&dir.join(f)))
                .map(|t| rake_default(&t))
                .unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

/// The makefile a call without a target reads. `None` when it names a target, or has an option that isn't known to
/// leave the default alone (`-n` runs nothing).
fn bare_make_file(args: &[&str], dir: &Path) -> Option<PathBuf> {
    let mut dir = dir.to_path_buf();
    let mut file = None;
    let mut args = args.iter();
    while let Some(w) = args.next() {
        if w.contains('>') {
            break;
        }
        match *w {
            "-C" | "--directory" => dir = dir.join(args.next()?),
            "-f" | "--file" | "--makefile" => file = Some(*args.next()?),
            "-s" | "--silent" | "--quiet" | "-k" | "--keep-going" | "-B" | "--always-make" => {}
            w if w.starts_with("-j") && w[2..].chars().all(|c| c.is_ascii_digit()) => {}
            w if w.contains('=') && !w.starts_with('-') => {}
            _ => return None,
        }
    }
    match file {
        Some(f) => Some(dir.join(f)),
        None => ["GNUmakefile", "makefile", "Makefile"]
            .iter()
            .map(|f| dir.join(f))
            .find(|p| p.is_file()),
    }
}

fn read_small(path: &Path) -> Option<String> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return None;
    }
    fs::read_to_string(path).ok()
}

/// The default goal of a makefile, the targets it depends on (as `make <target>`) and its own recipe. `None` when
/// an include, a condition or a computed name could change which goal comes first.
fn make_default(text: &str) -> Option<Vec<String>> {
    static RULE_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^([A-Za-z0-9_][\w./-]*)\s*::?(?:\s+([^=]*))?$").unwrap());
    static OTHER_RULE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[^\s.#=][^=]*:([^=]|$)").unwrap());
    static UNSURE_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\s*(-?include|sinclude|ifn?eq|ifn?def|define)\b|\$\(eval\b").unwrap());
    if text.contains(".DEFAULT_GOAL") {
        return None;
    }
    let text = text.replace("\r\n", "\n").replace("\\\n", " ");
    let mut lines = text.lines();
    let (goal, deps) = loop {
        let line = lines.next()?;
        if line.starts_with('\t') {
            continue;
        }
        let line = line.split('#').next().unwrap_or("").trim_end();
        if UNSURE_RE.is_match(line) {
            return None;
        }
        if let Some(c) = RULE_RE.captures(line) {
            let deps = c.get(2).map_or("", |m| m.as_str()).to_string();
            break (c[1].to_string(), deps);
        }
        if OTHER_RULE_RE.is_match(line) {
            return None;
        }
    };
    let (deps, inline) = deps.split_once(';').unwrap_or((&deps, ""));
    let mut out = vec![format!("make {goal}")];
    out.extend(
        deps.split_whitespace()
            .filter(|d| !d.contains(['$', '%', '|', '*']))
            .map(|d| format!("make {d}")),
    );
    let recipe = lines.take_while(|l| l.starts_with('\t') || l.trim().is_empty());
    out.extend(
        std::iter::once(inline)
            .chain(recipe)
            .map(|l| l.trim().trim_start_matches(['@', '-', '+']).to_string())
            .filter(|l| !l.is_empty()),
    );
    Some(out)
}

/// The tasks a Rakefile's top-level `task default: ...` runs (as `rake <task>`).
fn rake_default(text: &str) -> Vec<String> {
    static DEFAULT_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?m)^task[ (]\s*(?:default:|:default\s*=>|["']default["']\s*=>)\s*(%[iw]\[[^\]]*\]|\[[^\]]*\]|:\w+|["'][\w:]+["'])"#)
            .unwrap()
    });
    static NAME_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z_][\w:]*").unwrap());
    DEFAULT_RE
        .captures_iter(text)
        .flat_map(|c| {
            let list = c[1].trim_start_matches("%i").trim_start_matches("%w").to_string();
            NAME_RE
                .find_iter(&list)
                .map(|m| format!("rake {}", m.as_str()))
                .collect::<Vec<_>>()
        })
        .collect()
}
