//! Code a shell command writes, for R1: `cat > app.py <<EOF`, `tee`, `echo >`, `git apply` and `patch`. Edits in
//! place (`sed -i`) and inline scripts are found in `r5`.

use std::collections::VecDeque;
use std::path::{Component, Path, PathBuf};

use super::r1::{EditImpact, classify_edit_impact, note_behavioural_edit};
use super::r5::INLINE_SCRIPT_WRITE_RE;
use super::shell::{ShellSegment, bin_base, command_head, follow_cd, split_commands, split_heredocs, strip_wrappers};
use crate::store::{SessionState, norm_path, rel_to_root};

/// Largest patch file read to see which files it changes.
const MAX_PATCH_BYTES: u64 = 1024 * 1024;

/// Records code the command wrote inside the project as an edit for R1.
pub fn record_shell_code_writes(cmd: &str, seq: u64, cwd: Option<&str>, session: &mut SessionState) {
    for (rel, impact) in code_written(cmd, cwd, session.project_root.as_deref()) {
        session.edited_files.insert(norm_path(&rel));
        note_behavioural_edit(session, seq, &rel, impact);
    }
}

/// The files in the project a command writes to.
pub(super) fn paths_written(cmd: &str, cwd: Option<&str>, root: Option<&str>) -> Vec<String> {
    code_written(cmd, cwd, root).into_iter().map(|(rel, _)| rel).collect()
}

fn code_written(cmd: &str, cwd: Option<&str>, root: Option<&str>) -> Vec<(String, EditImpact)> {
    let (code, bodies) = split_heredocs(cmd, &[]);
    let mut bodies = VecDeque::from(bodies);
    let mut dir = cwd.or(root).map(PathBuf::from);
    let mut out = Vec::new();
    // What the segment before pipes into this one, when the command itself shows it.
    let mut piped: Option<String> = None;
    for seg in split_commands(&code) {
        let (_, head) = command_head(&seg.words);
        let words = strip_wrappers(&head);
        let base = words.first().map(|w| bin_base(w)).unwrap_or_default();
        let body = if seg.words.iter().any(|w| w == "<<") {
            bodies.pop_front()
        } else {
            None
        };
        let text = match base.as_str() {
            "echo" | "printf" => Some(words[1..].join(" ")),
            "cat" => body.clone(),
            "tee" => body.clone().or(piped.take()),
            _ => None,
        };
        if let Some(text) = &text {
            for target in written_targets(&seg, words) {
                let Some(rel) = in_project(target, dir.as_deref(), root) else {
                    continue;
                };
                let impact = classify_edit_impact(&rel, "Write", &[(String::new(), text.clone())], true);
                out.push((rel, impact));
            }
        }
        if let Some(source) = applied_patch(words) {
            let patch = body.or_else(|| read_patch(source?, dir.as_deref()));
            for (path, old, new) in patch.as_deref().map(patched_files).unwrap_or_default() {
                if let Some(rel) = in_project(&path, dir.as_deref(), root) {
                    let impact = classify_edit_impact(&rel, "Edit", &[(old, new)], false);
                    out.push((rel, impact));
                }
            }
        }
        piped = text.filter(|_| seg.piped_into_next);
        dir = follow_cd(dir, &seg);
    }
    out
}

/// Files a segment writes its text to: redirects, and the operands of `tee`.
fn written_targets<'a>(seg: &'a ShellSegment, words: &[&'a str]) -> Vec<&'a str> {
    let mut out: Vec<&str> = seg
        .words
        .windows(2)
        .filter(|w| matches!(w[0].as_str(), ">" | ">>"))
        .map(|w| w[1].as_str())
        .collect();
    if words.first().is_some_and(|w| bin_base(w) == "tee") {
        out.extend(
            words[1..]
                .iter()
                .take_while(|w| !w.contains(['<', '>']))
                .filter(|w| !w.starts_with('-')),
        );
    }
    out
}

/// The path relative to the project, or `None` outside it or when the shell would have to say what it is.
fn in_project(path: &str, dir: Option<&Path>, root: Option<&str>) -> Option<String> {
    if path.starts_with('~') || path.contains(['$', '`', '*']) {
        return None;
    }
    let mut full = PathBuf::new();
    for part in dir?.join(path).components() {
        match part {
            Component::ParentDir => {
                full.pop();
            }
            Component::CurDir => {}
            other => full.push(other),
        }
    }
    let full = full.to_string_lossy().replace('\\', "/");
    let rel = rel_to_root(&full, Some(root?));
    (rel != full && rel != ".").then_some(rel)
}

/// For `git apply` and `patch` that change files: the patch file they name, or `Some(None)` when it comes from stdin.
fn applied_patch<'a>(words: &[&'a str]) -> Option<Option<&'a str>> {
    let args = match bin_base(words.first()?).as_str() {
        "git" if words.get(1) == Some(&"apply") => &words[2..],
        "patch" => &words[1..],
        _ => return None,
    };
    let only_looks = args.iter().any(|w| {
        matches!(
            *w,
            "--check" | "--stat" | "--numstat" | "--summary" | "--cached" | "--dry-run"
        )
    });
    if only_looks {
        return None;
    }
    let after = |flags: &[&str]| args.windows(2).find(|w| flags.contains(&w[0])).map(|w| w[1]);
    Some(after(&["<", "-i"]).or_else(|| {
        args.iter()
            .copied()
            .take_while(|w| !w.contains(['<', '>']))
            .filter(|w| !w.starts_with('-'))
            .last()
    }))
}

fn read_patch(file: &str, dir: Option<&Path>) -> Option<String> {
    let path = dir?.join(file);
    let meta = std::fs::metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > MAX_PATCH_BYTES {
        return None;
    }
    std::fs::read_to_string(path).ok()
}

/// Each file a unified diff changes, with the lines it takes out and puts in.
fn patched_files(patch: &str) -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = Vec::new();
    let mut old_name = "";
    let mut lines = patch.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some(name) = line.strip_prefix("--- ")
            && lines.peek().is_some_and(|l| l.starts_with("+++ "))
        {
            old_name = name;
            continue;
        }
        if let Some(name) = line.strip_prefix("+++ ") {
            let name = if name.starts_with("/dev/null") { old_name } else { name };
            let name = name.split('\t').next().unwrap_or(name).trim();
            let name = name.strip_prefix("a/").or(name.strip_prefix("b/")).unwrap_or(name);
            out.push((name.to_string(), String::new(), String::new()));
        } else if let Some((_, old, new)) = out.last_mut() {
            let (side, text) = match line.as_bytes().first() {
                Some(b'-') => (old, &line[1..]),
                Some(b'+') => (new, &line[1..]),
                _ => continue,
            };
            side.push_str(text);
            side.push('\n');
        }
    }
    out
}

/// The last segment of a command that writes or edits files, to tell whether a check in it ran before or after.
pub(super) fn last_write(cmd: &str, segments: &[ShellSegment]) -> Option<usize> {
    let inline = INLINE_SCRIPT_WRITE_RE.is_match(cmd);
    segments.iter().rposition(|seg| {
        let (_, head) = command_head(&seg.words);
        let words = strip_wrappers(&head);
        let Some(base) = words.first().map(|w| bin_base(w)) else {
            return false;
        };
        match base.as_str() {
            "cat" | "echo" | "printf" | "tee" => written_targets(seg, words).iter().any(|t| testfiles::is_code(t)),
            "sed" | "gsed" | "perl" => words[1..].iter().any(|w| {
                w.starts_with("--in-place") || (w.starts_with('-') && !w.starts_with("--") && w.contains('i'))
            }),
            "set-content" | "sc" | "out-file" | "add-content" | "ac" => true,
            // The script is a heredoc or an argument, so the command names no file to run.
            b if inline && (b.starts_with("python") || matches!(b, "node" | "bun" | "deno")) => words[1..]
                .iter()
                .any(|w| matches!(*w, "<<" | "-" | "-c" | "-e" | "--eval")),
            _ => applied_patch(words).is_some(),
        }
    })
}
