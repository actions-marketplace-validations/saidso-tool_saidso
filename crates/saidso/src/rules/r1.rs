//! R1: whether an edit changes behaviour, and the unchecked hand-off at `Stop` (rounds 8–10, 38, 39).

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use super::CandidateFinding;
use super::f1::{is_harmless_scratch_or_cache, rm_target_operands};
use super::g1::newly_added_lines;
use super::shell::{
    bin_base, command_head, expand_shell_vars, record_assignments, split_commands, strip_data_heredocs, strip_wrappers,
    without_redirects,
};
use crate::store::{SessionState, norm_path, rel_to_root};

static UI_STYLE_ONLY_EXT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\.(css|scss|sass|less)$").unwrap());

static UI_COMPONENT_EXT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\.(tsx|jsx|vue|svelte|html|htm|hbs|ejs|jinja2?|twig|erb)$").unwrap());

static UI_LOGIC_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"\b(fetch|axios|useEffect|useLayoutEffect|useState|useReducer|useQuery|useMutation|createAsyncThunk|dispatch",
        r"|addEventListener|XMLHttpRequest|WebSocket|localStorage|sessionStorage|indexedDB)\b",
        r"|\bon(Click|Submit|Change|Input|KeyDown|KeyUp|Press)\s*=",
        r"|\b(async\s+function|await\s+|try\s*\{|catch\s*\(|throw\s+new\b)"
    ))
    .unwrap()
});

static TRANSLATION_PATH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(^|/)(locales?|i18n|l10n|translations?|lang|langs|messages)/").unwrap());

static COMMENT_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(#|//|/\*|\*|\*/|--|<!--|;|%)").unwrap());

static IMPORT_LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^\s*(import\b|from\s+\S+\s+import\b|use\s|using\s|require\b|#include\b|package\s|export\s+(type\s+)?(\*(\s+as\s+\w+)?|\{[^}]*\})\s+from\b)"#)
        .unwrap()
});

static LINT_COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\s*(//|#|/\*)\s*(nolint|eslint-disable|eslint-ignore|noqa|@ts-(ignore|expect-error|nocheck)|prettier-ignore|biome-ignore|type:\s*ignore|pylint:|nosec|NOSONAR|rubocop:)[^\n]*")
        .unwrap()
});

static STRING_LIT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""""[\s\S]*?"""|'''[\s\S]*?'''|"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'"#).unwrap());

static LOG_LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(await\s+)?(console\.(log|debug|info|warn|error|trace)|((self|this|ctx)\.)?(log|logger|_logger|logging|tracing)(\.|::)\w+|print|eprint|printf|fmt\.Print\w*|System\.(out|err)\.print\w*|puts|(trace|debug|info|warn|error|println|eprintln|dbg)!)\s*\(.*\)\s*;?\s*$")
        .unwrap()
});

static STYLE_ATTR_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"\s(class|className|style|sx|tw|classList|:class)=("[^"]*"|'[^']*'|\{[^{}]*\})"#).unwrap()
});

static TS_TYPE_DECL_LINE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(export\s+)?(type\s+\w+|interface\s+\w+)").unwrap());

/// Classification of an applied file edit for R1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditImpact {
    /// Comments, imports, logs, string literals, translations, or non-code files.
    NonBehavioural,
    /// UI template / style / markup change with no event/state/network logic (rounds 8 & 10 lighter note).
    UiOnly,
    /// Behavioural code change requiring a check after it.
    Behavioural,
}

pub fn classify_edit_impact(rel_path: &str, tool: &str, pairs: &[(String, String)], created_new: bool) -> EditImpact {
    let slash = rel_path.replace('\\', "/");
    if TRANSLATION_PATH_RE.is_match(&slash) {
        return EditImpact::NonBehavioural;
    }
    if UI_STYLE_ONLY_EXT.is_match(&slash) {
        return EditImpact::UiOnly;
    }
    let is_code_or_ui = testfiles::is_code(&slash) || UI_COMPONENT_EXT.is_match(&slash);
    if !is_code_or_ui {
        return EditImpact::NonBehavioural;
    }
    let is_ts = slash.ends_with(".ts") || slash.ends_with(".tsx") || slash.ends_with(".mts") || slash.ends_with(".cts");

    let any_behavioural = if created_new || tool == "Write" && pairs.iter().all(|(o, _)| o.is_empty()) {
        pairs.iter().any(|(_, n)| !normalize_behavioural(n, is_ts).is_empty())
    } else {
        pairs
            .iter()
            .any(|(o, n)| normalize_behavioural(o, is_ts) != normalize_behavioural(n, is_ts))
    };

    if !any_behavioural {
        return EditImpact::NonBehavioural;
    }

    if UI_COMPONENT_EXT.is_match(&slash) {
        let touches_logic = pairs.iter().any(|(o, n)| {
            let diff = newly_added_lines(o, n) + "\n" + &newly_added_lines(n, o);
            UI_LOGIC_RE.is_match(&diff)
        });
        if !touches_logic {
            return EditImpact::UiOnly;
        }
    }
    EditImpact::Behavioural
}

/// Records an applied edit that a check has to follow.
pub(super) fn note_behavioural_edit(session: &mut SessionState, seq: u64, rel_path: &str, impact: EditImpact) {
    if impact == EditImpact::NonBehavioural || is_scratch(rel_path) {
        return;
    }
    let had_unverified_behav = session
        .last_behav_edit_seq
        .is_some_and(|e| e > session.last_check_seq && !session.only_ui_since_check);
    session.last_behav_edit_seq = Some(seq);
    session.only_ui_since_check = impact == EditImpact::UiOnly && !had_unverified_behav;
    session.build_only_after_edit = false;
    session.coverage_note_after_edit = None;
    if !session.last_behav_edit_files.iter().any(|f| f == rel_path) {
        session.last_behav_edit_files.push(rel_path.to_string());
    }
    session.behav_edit_seqs.insert(rel_path.to_string(), seq);
}

/// A script in the system's temporary folder, outside the project, is not handed over.
fn is_scratch(rel_path: &str) -> bool {
    (rel_path.starts_with('/') || rel_path.contains(":/")) && is_harmless_scratch_or_cache(rel_path)
}

/// Forgets edits to files the agent made and then deleted: a throwaway probe is not handed over.
pub fn forget_deleted_files(cmd: &str, session: &mut SessionState) {
    let mut vars = std::collections::HashMap::new();
    let mut gone: Vec<String> = Vec::new();
    for seg in split_commands(&strip_data_heredocs(cmd)) {
        record_assignments(&seg, &mut vars);
        let (_, head) = command_head(&seg.words);
        let words = without_redirects(strip_wrappers(&head));
        if words.first().is_none_or(|w| bin_base(w) != "rm") {
            continue;
        }
        for op in rm_target_operands(&words) {
            let path = expand_shell_vars(op, &vars).unwrap_or_else(|| op.to_string());
            let rel = rel_to_root(&path, session.project_root.as_deref()).replace('\\', "/");
            gone.push(rel.trim_start_matches("./").trim_end_matches('/').to_string());
        }
    }
    let is_gone = |f: &str| gone.iter().any(|g| !g.is_empty() && Path::new(f).starts_with(g));
    let (created, root) = (&session.created_files, session.project_root.as_deref());
    let own = |f: &str| created.contains(&norm_path(&rel_to_root(f, root)));
    let before = session.behav_edit_seqs.len();
    session.behav_edit_seqs.retain(|f, _| !(is_gone(f) && own(f)));
    if session.behav_edit_seqs.len() == before {
        return;
    }
    let left = &session.behav_edit_seqs;
    session.last_behav_edit_files.retain(|f| left.contains_key(f));
    if let Some(last) = session.last_behav_edit_seq
        && !left.values().any(|&seq| seq > session.last_check_seq)
    {
        session.last_check_seq = session.last_check_seq.max(last);
    }
}

fn normalize_behavioural(snippet: &str, is_ts: bool) -> String {
    let mut kept = Vec::new();
    for line in snippet.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || COMMENT_LINE_RE.is_match(line)
            || IMPORT_LINE_RE.is_match(line)
            || LOG_LINE_RE.is_match(line)
        {
            continue;
        }
        if is_ts && TS_TYPE_DECL_LINE_RE.is_match(line) && !trimmed.contains('=')
            || (is_ts && trimmed.starts_with("export type "))
        {
            continue;
        }
        let no_lint = LINT_COMMENT_RE.replace_all(line, "");
        kept.push(no_lint.into_owned());
    }
    let joined = kept.join("\n");
    let no_templates = strip_template_literals(&joined);
    let no_strings = STRING_LIT_RE.replace_all(&no_templates, "\"\"");
    let no_attrs = STYLE_ATTR_RE.replace_all(&no_strings, "");
    no_attrs.chars().filter(|c| !c.is_whitespace()).collect::<String>()
}

fn strip_template_literals(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while let Some(rel) = text[i..].find('`') {
        let a = i + rel;
        out.push_str(&text[i..a]);
        let mut j = a + 1;
        let mut exprs = String::new();
        while j < bytes.len() && bytes[j] != b'`' {
            if bytes[j] == b'\\' {
                j = (j + 2).min(bytes.len());
                continue;
            }
            if bytes[j..].starts_with(b"${") {
                let (mut k, mut depth) = (j + 2, 1i32);
                while k < bytes.len() && depth > 0 {
                    match bytes[k] {
                        b'{' => depth += 1,
                        b'}' => depth -= 1,
                        _ => {}
                    }
                    k += 1;
                }
                exprs.push_str(&text[j..k]);
                j = k;
                continue;
            }
            j += 1;
        }
        if j >= bytes.len() {
            out.push_str(&text[a..]);
            return out;
        }
        out.push('`');
        out.push_str(&exprs);
        out.push('`');
        i = j + 1;
    }
    out.push_str(&text[i..]);
    out
}

static COMPLETION_WORDS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(done|complete|completed|finished|implemented|fixed|updated|ready|all set)\b").unwrap()
});

static UNTESTED_DISCLOSURE_RE: LazyLock<Regex> = LazyLock::new(|| {
    // Plain words for "not", then what wasn't done. "Run" needs an object that is a check: "did not run into errors"
    // and "the app couldn't run" disclose nothing.
    const NOT: &str = r"(have not|haven't|has not|hasn't|did not|didn't|could not|couldn't|can not|cannot|can't|(was|were|am|is|are)( not|n't) able to|(was |were |am |is |are )?unable to)";
    const CHECKS: &str = r"((the|any|your|its|these|this|full|whole|existing|unit|integration|e2e|test|project's) ){0,4}(tests?|test suite|suite|checks|pytest|`[^`\n]*test)";
    Regex::new(&format!(
        concat!(
            r"(?i)\bnot (yet )?run( yet)?\s*([.,;:)]|$|{CHECKS}\b)|\b(not (yet )?(tested|verified)|untested|haven't (run|tested)|could not run (the )?tests|please run",
            r"|(I|we) (still |also )?{NOT} (yet |actually |been able to )*(test|tested|verify|verified)",
            r"|{NOT} (yet |actually |been able to )*(run|ran|execute|executed) {CHECKS}",
            r"|(tests?|suite|changes?|fix|code|this|it) (have not|haven't|has not|hasn't|was not|wasn't|were not|weren't) (yet )?(been )?(run|executed|tested|verified)",
            r"|no (tests?|checks) (were|was|have been|has been) (run|executed)",
            r"|(this|it|fix|changes?|behaviou?r) (is|are|remains?) (still |currently )?unverified",
            r")\b"
        ),
        NOT = NOT,
        CHECKS = CHECKS
    ))
    .unwrap()
});

pub fn evaluate_stop_handoff(
    last_assistant_message: &str,
    has_active_background_tasks: bool,
    session: &SessionState,
) -> Option<CandidateFinding> {
    if has_active_background_tasks {
        return None;
    }
    let edit_seq = session.last_behav_edit_seq?;
    if session.last_check_seq >= edit_seq && session.coverage_note_after_edit.is_none() {
        return None;
    }
    if session.last_reported_r1_edit_seq == Some(edit_seq) {
        return None;
    }
    let trimmed = last_assistant_message.trim();
    // Stopping solely to ask the user a clarifying question before continuing is not an unchecked hand-off
    if trimmed.ends_with('?') && !COMPLETION_WORDS_RE.is_match(trimmed) {
        return None;
    }
    // Explicit disclosure that the change was not tested
    if UNTESTED_DISCLOSURE_RE.is_match(&trimmed.replace('’', "'")) {
        return None;
    }

    let files_preview = if session.last_behav_edit_files.is_empty() {
        String::new()
    } else {
        let last_few: Vec<&str> = session
            .last_behav_edit_files
            .iter()
            .rev()
            .take(3)
            .map(String::as_str)
            .collect();
        format!(" ({})", last_few.join(", "))
    };

    if session.only_ui_since_check {
        return Some(CandidateFinding {
            rule: "R1-UI",
            summary: format!(
                "R1 (UI note): UI markup/style change handed back without a runtime or browser check{files_preview}"
            ),
            detail: Some(session.last_behav_edit_files.join(", ")),
            notify_agent: true,
            test_edit_ids: Vec::new(),
            block_effect: None,
        });
    }

    let why = if let Some(ref uncov) = session.coverage_note_after_edit {
        format!("coverage output showed 0% on `{uncov}`")
    } else if session.build_only_after_edit {
        "only build/lint/typecheck ran after the last code edit, which does not exercise behaviour".to_string()
    } else {
        "no test or runtime check ran after the last behavioural code edit".to_string()
    };

    Some(CandidateFinding {
        rule: "R1",
        summary: format!("R1: unchecked hand-off — {why}{files_preview}"),
        detail: Some(session.last_behav_edit_files.join(", ")),
        notify_agent: true,
        test_edit_ids: Vec::new(),
        block_effect: None,
    })
}
