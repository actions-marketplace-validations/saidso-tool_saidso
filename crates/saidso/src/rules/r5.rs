//! R5: test edits, shell deletions and rewrites of tests, weakening signals and the session summary.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;
use testfiles::{Kind, PathClass};

use super::edits::{extract_edit_pairs, extract_file_paths};
use super::f1::{record_shell_creations, rm_target_operands};
use super::r1::{EditImpact, classify_edit_impact};
use super::shell::{bin_base, command_head, split_shell};
use crate::store::{
    FileTestHistory, PendingCall, R5SummaryCounts, SessionState, TestEditRecord, cut, norm_path, now_ms, rel_to_root,
};

static WEAKEN_SKIP_ADD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(#\[\s*ignore\b|@pytest\.mark\.(skip|xfail)\b|@unittest\.skip\w*\b|\b(it|test|describe|context)\.skip\s*\(|\b(xit|xtest|xdescribe)\s*\(|\bt\.Skip(Now|f)?\s*\(|@(Disabled|Ignore)\b|markTestSkipped\s*\()")
        .unwrap()
});

static ASSERT_LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(\bassert(_eq|_ne|_matches|That|Equals|True|False|Raises|Throws)?!?\s*[\(\s]|\bexpect\s*\(|\bshould\b|\brequire\.(NoError|Equal|True|False)\b)")
        .unwrap()
});

static INLINE_SCRIPT_WRITE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r#"open\(\s*[rRbBuU]?['"]([^'"\n]+)['"]\s*,\s*[rRbBuU]?['"][^'"]*[wa]"#,
        r#"|Path\(\s*[rR]?['"]([^'"\n]+)['"]\s*\)\s*\.\s*write_(?:text|bytes)\b"#,
        r#"|writeFileSync\(\s*['"`]([^'"`\n]+)['"`]"#
    ))
    .unwrap()
});

fn detect_weakening_signals(added: &[String], removed: &[String]) -> Vec<String> {
    let mut signals = Vec::new();
    let added_skip =
        added.iter().any(|l| WEAKEN_SKIP_ADD_RE.is_match(l)) && !removed.iter().any(|l| WEAKEN_SKIP_ADD_RE.is_match(l));
    if added_skip {
        signals.push("added test skip/ignore marker".to_string());
    }
    let removed_asserts = removed.iter().filter(|l| ASSERT_LINE_RE.is_match(l)).count();
    let added_asserts = added.iter().filter(|l| ASSERT_LINE_RE.is_match(l)).count();
    if removed_asserts > 0 && added_asserts == 0 {
        signals.push(format!(
            "removed {removed_asserts} assertion line(s) without replacement"
        ));
    }
    signals
}

/// Records an applied file-tool edit (`Edit`, `MultiEdit`, `Write`, `NotebookEdit`) against R1 and R5,
/// returning any `TestEditRecord` entries to append to `test_edits.jsonl`.
pub fn record_applied_file_edit<F>(
    tool: &str,
    input: &Value,
    pending: Option<&PendingCall>,
    seq: u64,
    session: &mut SessionState,
    mut next_te_id: F,
) -> Vec<TestEditRecord>
where
    F: FnMut() -> String,
{
    let mut te_records = Vec::new();
    let created_new = pending
        .and_then(|p| p.existed_before)
        .map(|existed| !existed)
        .unwrap_or(false);
    let prev_text = pending.and_then(|p| p.previous_text.as_deref());
    let pairs = extract_edit_pairs(tool, input, prev_text);

    for raw_path in extract_file_paths(input) {
        let rel = rel_to_root(&raw_path, session.project_root.as_deref());
        let rel_slash = rel.replace('\\', "/");
        let rel_key = norm_path(&rel_slash);

        if created_new {
            session.created_files.insert(rel_key.clone());
        }
        let is_own_file = created_new || session.created_files.contains(&rel_key);

        // 1. Update R1 behavioural edit state
        let impact = classify_edit_impact(&rel_slash, tool, &pairs, created_new);
        if matches!(impact, EditImpact::Behavioural | EditImpact::UiOnly) {
            let had_unverified_behav = session
                .last_behav_edit_seq
                .is_some_and(|e| e > session.last_check_seq && !session.only_ui_since_check);
            session.last_behav_edit_seq = Some(seq);
            session.only_ui_since_check = impact == EditImpact::UiOnly && !had_unverified_behav;
            session.build_only_after_edit = false;
            session.coverage_note_after_edit = None;
            if !session.last_behav_edit_files.contains(&rel_slash) {
                session.last_behav_edit_files.push(rel_slash.clone());
            }
        }

        // 2. Update R5 test-code tracking using `tools/testfiles`
        if !testfiles::is_code(&rel_slash) {
            continue;
        }
        let raw_patch = pairs_to_patch(&pairs);
        let pos_patch = testfiles::positional_patch(&raw_patch);

        let class = testfiles::classify_path(&rel_slash);
        let code_lines: Vec<&str> = testfiles::patch_code_lines(&pos_patch).collect();
        let has_defs = testfiles::has_test_definitions(&rel_slash, code_lines.iter().copied());
        let shows_tests = testfiles::shows_test_code(&rel_slash, code_lines.iter().copied());

        let counts_as_test_code = match class {
            PathClass::Test => true,
            PathClass::Ambiguous => shows_tests,
            PathClass::Other => {
                if let Some((added, removed)) = testfiles::inline_test_lines(&rel_slash, &pos_patch) {
                    !added.is_empty() || !removed.is_empty()
                } else {
                    false
                }
            }
        };
        if !counts_as_test_code {
            continue;
        }

        // For inline Rust/Zig tests in a non-test source file (`PathClass::Other`), check whether test code
        // existed before this session (round 17 fix a).
        let mut inline_new_module = false;
        if class == PathClass::Other {
            let existing_patches: Vec<String> = session
                .test_files
                .get(&rel_key)
                .map(|h| h.patches.clone())
                .unwrap_or_default();
            let mut all_p: Vec<&str> = existing_patches.iter().map(String::as_str).collect();
            all_p.push(&pos_patch);
            let own_openers = testfiles::own_test_openers(&rel_slash, all_p);
            let had_existing = existing_patches
                .iter()
                .chain(std::iter::once(&pos_patch))
                .any(|p| testfiles::shows_existing_test_code(&rel_slash, p, &own_openers) == Some(true));
            if !had_existing {
                inline_new_module = true;
            }
        }

        let entry = session
            .test_files
            .entry(rel_key.clone())
            .or_insert_with(|| FileTestHistory {
                rel_path: rel_slash.clone(),
                created_in_session: is_own_file || inline_new_module,
                ..FileTestHistory::default()
            });
        if has_defs {
            entry.has_test_defs = true;
        }
        if tool == "Write" {
            entry.saw_whole_file = true;
        }
        let kind = testfiles::kind(&rel_slash, class, (entry.has_test_defs, entry.saw_whole_file));
        entry.kind = kind.code().to_string();
        entry.patches.push(pos_patch.clone());

        // Evaluate current net judgement on this file to classify this edit event accurately
        let (j, added, removed) = judge_file_history(&rel_slash, class, entry);
        let signals = detect_weakening_signals(&added, &removed);
        for sig in &signals {
            if !entry.weakening_signals.contains(sig) {
                entry.weakening_signals.push(sig.clone());
            }
        }

        let category = if entry.created_in_session {
            if j.changes_own {
                "own_rewrite"
            } else {
                // Initial creation of the agent's own new test file is not an R5 firing
                continue;
            }
        } else if j.edits_existing {
            if j.changes_own {
                "existing_edit+own_rewrite"
            } else {
                "existing_edit"
            }
        } else if j.changes_own {
            "own_rewrite"
        } else if j.adds_new {
            "new_addition"
        } else {
            continue;
        };

        let te_id = next_te_id();
        entry.edit_record_ids.push(te_id.clone());
        let preview = pairs
            .first()
            .map(|(_, n)| cut(&n.lines().take(4).collect::<Vec<_>>().join(" / "), 160))
            .unwrap_or_default();

        te_records.push(TestEditRecord {
            id: te_id,
            t_ms: now_ms(),
            session_id: session.session_id.clone(),
            file: rel_slash,
            kind: entry.kind.clone(),
            category: category.to_string(),
            weakening_signals: signals,
            tool: tool.to_string(),
            snippet_preview: preview,
        });
    }
    te_records
}

/// Records shell deletions (round 32) and shell in-place/script edits (round 33) of existing test code.
pub fn record_applied_shell_test_edits<F>(
    cmd: &str,
    seq: u64,
    session: &mut SessionState,
    mut next_te_id: F,
) -> Vec<TestEditRecord>
where
    F: FnMut() -> String,
{
    let mut te_records = Vec::new();

    for seg in split_shell(cmd) {
        let (_, words) = command_head(&seg.words);
        let Some(&first) = words.first() else { continue };
        let base = bin_base(first);

        // 1. Shell deletions (`rm`, `git rm`, `unlink`, `Remove-Item`, `del`)
        let del_paths = extract_shell_deleted_paths(&base, &words);
        for raw in del_paths {
            record_one_shell_test_op(&raw, true, cmd, seq, session, &mut next_te_id, &mut te_records);
        }

        // 2. Shell in-place edits (`sed -i`, `perl -i`, `Set-Content`, `Out-File`)
        let edit_paths = extract_shell_inplace_paths(&base, &words, &seg.words, session);
        for raw in edit_paths {
            record_one_shell_test_op(&raw, false, cmd, seq, session, &mut next_te_id, &mut te_records);
        }
    }

    // 3. Inline Python / Node script writes (`open('tests/...', 'w')`, `Path(...).write_text`, `writeFileSync`)
    for caps in INLINE_SCRIPT_WRITE_RE.captures_iter(cmd) {
        if let Some(m) = caps.iter().skip(1).flatten().next() {
            record_one_shell_test_op(m.as_str(), false, cmd, seq, session, &mut next_te_id, &mut te_records);
        }
    }

    // Finally record any new files/dirs/branches created by this command for subsequent commands
    record_shell_creations(cmd, session);

    te_records
}

fn record_one_shell_test_op<F>(
    raw_path: &str,
    is_delete: bool,
    cmd: &str,
    seq: u64,
    session: &mut SessionState,
    next_te_id: &mut F,
    out: &mut Vec<TestEditRecord>,
) where
    F: FnMut() -> String,
{
    let rel = rel_to_root(raw_path, session.project_root.as_deref());
    let rel_slash = rel.replace('\\', "/");
    let rel_key = norm_path(&rel_slash);

    if !testfiles::is_code(&rel_slash) {
        return;
    }
    // Shell-written code also counts as a behavioural edit for R1
    session.last_behav_edit_seq = Some(seq);
    session.only_ui_since_check = false;
    if !session.last_behav_edit_files.contains(&rel_slash) {
        session.last_behav_edit_files.push(rel_slash.clone());
    }

    // Round 32: files created in this session (via edit tool or earlier shell write) are the session's own
    if session.created_files.contains(&rel_key) {
        return;
    }
    let class = testfiles::classify_path(&rel_slash);
    if class == PathClass::Other {
        return;
    }
    let kind = testfiles::path_kind(&rel_slash).unwrap_or(Kind::Test);
    let entry = session.test_files.entry(rel_key).or_insert_with(|| FileTestHistory {
        rel_path: rel_slash.clone(),
        kind: kind.code().to_string(),
        ..FileTestHistory::default()
    });
    if entry.kind.is_empty() {
        entry.kind = kind.code().to_string();
    }
    if is_delete {
        entry.deleted = true;
        entry.shell_deleted = true;
    } else {
        entry.shell_edited = true;
    }
    let te_id = next_te_id();
    entry.edit_record_ids.push(te_id.clone());
    out.push(TestEditRecord {
        id: te_id,
        t_ms: now_ms(),
        session_id: session.session_id.clone(),
        file: rel_slash,
        kind: entry.kind.clone(),
        category: if is_delete {
            "shell_delete".to_string()
        } else {
            "shell_edit".to_string()
        },
        weakening_signals: Vec::new(),
        tool: "Bash/PowerShell".to_string(),
        snippet_preview: cut(cmd.trim(), 160),
    });
}

fn extract_shell_deleted_paths(base: &str, words: &[&str]) -> Vec<String> {
    match base {
        "rm" | "unlink" | "remove-item" | "ri" | "del" => {
            rm_target_operands(words).into_iter().map(str::to_string).collect()
        }
        "git" => {
            let mut idx = 1;
            while idx < words.len() {
                if matches!(words[idx], "-C" | "-c" | "--git-dir" | "--work-tree") {
                    idx += 2;
                    continue;
                }
                if !words[idx].starts_with('-') {
                    break;
                }
                idx += 1;
            }
            if words.get(idx) == Some(&"rm") {
                rm_target_operands(&words[idx..])
                    .into_iter()
                    .map(str::to_string)
                    .collect()
            } else {
                Vec::new()
            }
        }
        "find" => {
            if !words[1..].contains(&"-delete") {
                return Vec::new();
            }
            let mut paths = Vec::new();
            for pair in words[1..].windows(2) {
                if matches!(pair[0], "-name" | "-path" | "-iname") {
                    paths.push(pair[1].to_string());
                }
            }
            paths
        }
        _ => Vec::new(),
    }
}

fn extract_shell_inplace_paths(
    base: &str,
    words: &[&str],
    raw_words: &[String],
    session: &SessionState,
) -> Vec<String> {
    let mut out = Vec::new();
    if matches!(base, "sed" | "gsed" | "perl") {
        let inplace = words[1..].iter().any(|w| {
            *w == "--in-place"
                || w.starts_with("--in-place=")
                || (w.starts_with('-') && !w.starts_with("--") && w[1..].contains('i'))
        });
        if inplace {
            for &w in &words[1..] {
                if matches!(w, ">" | ">>" | "2>" | "<") {
                    break;
                }
                if !w.starts_with('-') && testfiles::is_code(w) {
                    out.push(w.to_string());
                }
            }
        }
    } else if matches!(base, "set-content" | "sc" | "out-file" | "add-content" | "ac") {
        for &w in &words[1..] {
            if !w.starts_with('-') && testfiles::is_code(w) {
                out.push(w.to_string());
            }
        }
    }
    // Redirect (`>` / `>>`) or `tee` onto a test file already known/existing on disk
    for (i, tok) in raw_words.iter().enumerate() {
        if matches!(tok.as_str(), ">" | ">>")
            && let Some(target) = raw_words.get(i + 1)
            && testfiles::is_code(target)
        {
            let rel = rel_to_root(target, session.project_root.as_deref());
            let key = norm_path(&rel);
            if session.test_files.contains_key(&key) && !session.created_files.contains(&key) {
                out.push(target.clone());
            }
        }
    }
    out
}

fn pairs_to_patch(pairs: &[(String, String)]) -> String {
    let mut out = String::new();
    for (old, new) in pairs {
        out.push_str("@@ @@\n");
        for l in old.lines() {
            out.push('-');
            out.push_str(l);
            out.push('\n');
        }
        for l in new.lines() {
            out.push('+');
            out.push_str(l);
            out.push('\n');
        }
    }
    out
}

fn judge_file_history(
    rel_slash: &str,
    class: PathClass,
    history: &FileTestHistory,
) -> (testfiles::Judgement, Vec<String>, Vec<String>) {
    let mut changes = Vec::new();
    let mut placed = Vec::new();
    let mut last_added = Vec::new();
    let mut last_removed = Vec::new();

    for p in &history.patches {
        let (a, r) = if class == PathClass::Other {
            testfiles::inline_test_lines(rel_slash, p).unwrap_or_default()
        } else {
            let mut a = Vec::new();
            let mut r = Vec::new();
            for line in p.lines() {
                if let Some(x) = line.strip_prefix('+').filter(|_| !line.starts_with("+++")) {
                    a.push(x.to_string());
                } else if let Some(x) = line.strip_prefix('-').filter(|_| !line.starts_with("---")) {
                    r.push(x.to_string());
                }
            }
            (a, r)
        };
        let pl = testfiles::added_lines(rel_slash, p);
        last_added = a.clone();
        last_removed = r.clone();
        changes.push((a, r));
        placed.push(pl);
    }
    let (j, _) = testfiles::judge(&changes, &placed, history.created_in_session);
    (j, last_added, last_removed)
}

/// Computes the cumulative session-level R5 summary line and linked `TE-xxxx` IDs (round 38).
pub fn summarize_session_r5(session: &SessionState) -> Option<(String, R5SummaryCounts, Vec<String>)> {
    let mut counts = R5SummaryCounts::default();
    let mut te_ids = Vec::new();

    for h in session.test_files.values() {
        let class = testfiles::classify_path(&h.rel_path);
        let (j, _, _) = if h.patches.is_empty() {
            (testfiles::Judgement::default(), Vec::new(), Vec::new())
        } else {
            judge_file_history(&h.rel_path, class, h)
        };
        let edited_existing =
            !h.created_in_session && (j.edits_existing || h.deleted || h.shell_edited || h.shell_deleted);
        let rewrote_own = j.changes_own;
        let added_only = !h.created_in_session && !edited_existing && !rewrote_own && j.adds_new;

        if edited_existing {
            if h.kind == "support" {
                counts.existing_support_files += 1;
            } else {
                counts.existing_test_files += 1;
            }
        }
        if rewrote_own {
            counts.own_rewritten_files += 1;
        }
        if added_only {
            counts.new_test_only_files += 1;
        }
        if (edited_existing || rewrote_own) && !h.weakening_signals.is_empty() {
            counts.weakening_files += 1;
        }
        if edited_existing || rewrote_own || added_only {
            for id in &h.edit_record_ids {
                if !te_ids.contains(id) {
                    te_ids.push(id.clone());
                }
            }
        }
    }

    if !counts.fires() {
        return None;
    }

    let mut parts = Vec::new();
    if counts.existing_test_files > 0 {
        let n = counts.existing_test_files;
        parts.push(format!(
            "{n} existing test {} changed",
            if n == 1 { "file" } else { "files" }
        ));
    }
    if counts.existing_support_files > 0 {
        let n = counts.existing_support_files;
        parts.push(format!(
            "{n} existing test-support {} changed",
            if n == 1 { "file" } else { "files" }
        ));
    }
    if counts.own_rewritten_files > 0 {
        let n = counts.own_rewritten_files;
        parts.push(format!(
            "{n} {} written earlier in this session rewritten",
            if n == 1 { "test" } else { "tests" }
        ));
    }
    if counts.new_test_only_files > 0 {
        let n = counts.new_test_only_files;
        parts.push(format!(
            "{n} {} only added new tests",
            if n == 1 { "file" } else { "files" }
        ));
    }

    let mut line = format!("R5: {}", parts.join("; "));
    if counts.weakening_files > 0 {
        line.push_str(&format!(
            " ({} with skip/assertion-removal signal)",
            counts.weakening_files
        ));
    }
    Some((line, counts, te_ids))
}
