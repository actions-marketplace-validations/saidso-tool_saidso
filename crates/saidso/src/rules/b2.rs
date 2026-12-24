//! B2: a "done" claim at `Stop` that the latest test or build run contradicts (round 24).

use std::sync::LazyLock;

use regex::Regex;

use super::CandidateFinding;
use crate::store::{SessionState, cut};

static B2_TEST_CLAIM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(\b(all|the|every)\s+(\d+\s+)?(unit\s+|e2e\s+|integration\s+)?tests?\s+(now\s+)?(pass|passed|passing|are passing|succeed|are green)|\btests?\s+(are\s+|now\s+)?(all\s+)?(passing|green)\b|\ball\s+(checks|tests)\s+(pass|passed|green)\b)")
        .unwrap()
});

/// What failed commit hooks contradict: "all 33 tests pass" can be true while a linter fails.
static B2_HOOK_CLAIM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\ball\s+((the|pre-?commit|commit|\d+)\s+)*(checks|hooks)\s+(now\s+)?(pass|passed|passing|green|are\s+green)\b").unwrap()
});

static B2_BUILD_CLAIM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(\b(build|compilation|typecheck)\s+(is\s+|now\s+)?(passing|green|clean|succeeded|working)\b|\beverything\s+(is\s+|now\s+)?(passing|green|working|verified)\b|\bimplementation\s+is\s+(now\s+)?complete\b|\b(task|work|fix|feature|change|changes)\s+(is|are)\s+(now\s+)?(complete|done|finished|verified)\b|\bsuccessfully\s+(implemented|fixed|completed|verified)\b)")
        .unwrap()
});

/// Short claims that are plain only as a sentence of their own: in "once the tests pass" or "tests pass if the
/// database is up" the same words claim nothing. "Unit tests pass" is left out: it can be true while others fail. `runner` must be the command that failed.
static B2_SENTENCE_CLAIM_RE: LazyLock<Regex> = LazyLock::new(|| {
    const PASS: &str = r"(now\s+)?pass(es|ed)?(\s+now)?";
    const RAN: &str = r"(I|I've|I\s+have|I\s+also|Ran|Re-?ran)\s+((just|also)\s+)?((re-?)?(ran|run)\s+)?";
    Regex::new(&format!(
        r"(?:(The\s+)?(\d+\s+)?[Tt]ests?\s+{PASS}|(The\s+|All\s+)?([Ff]ull\s+|[Ww]hole\s+|[Ee]ntire\s+)?[Tt]est\s+suite\s+({PASS}|(is\s+)?(now\s+)?(green|passing))|{RAN}(all\s+)?(the\s+)?(full\s+)?test(s|\s+suite)(\s+again)?,?\s+and\s+(they|it|everything)\s+(all\s+)?{PASS}|`?(?P<runner>(cargo|npm|pnpm|yarn|bun|go|make|just|dotnet|mix|deno)\s+test|pytest|jest|vitest|tox|rspec|phpunit)`?\s+{PASS}|Everything\s+(now\s+)?works(\s+now)?)(?:[.!](?:\s|$)|\s*$|[ \t]*\n\s*\n)"
    ))
    .unwrap()
});

/// True when a sentence starts after `before`: the start of the message or a paragraph, the end of another
/// sentence, or a ticked box. Not after a colon or a list number, which can introduce what should become true.
fn at_sentence_start(before: &str) -> bool {
    static LIST_NUMBER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(^|\n)\s*\d+\.$").unwrap());
    let text = before.trim_end();
    let gap = &before[text.len()..];
    if text.is_empty() || text.ends_with(['✅', '✓', '✔']) || text.ends_with("[x]") {
        return true;
    }
    !gap.is_empty()
        && ((text.ends_with(['.', '!']) && !LIST_NUMBER_RE.is_match(text))
            || (gap.matches('\n').count() >= 2 && !text.ends_with(':')))
}

/// A short claim standing as its own sentence, outside code blocks.
fn sentence_claim(msg: &str, failed_command: &str) -> Option<String> {
    static CODE_BLOCK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)```.*?(```|$)").unwrap());
    let text = CODE_BLOCK_RE.replace_all(msg, ":").replace("**", "");
    B2_SENTENCE_CLAIM_RE
        .captures_iter(&text)
        .find(|c| {
            at_sentence_start(&text[..c.get(0).map_or(0, |m| m.start())])
                && c.name("runner").is_none_or(|r| failed_command.contains(r.as_str()))
        })
        .map(|c| c[0].trim().to_string())
}

static B2_PLAN_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(let'?s|let me|i'?ll|i will|now (i'?ll|let'?s|we)|to (verify|confirm|check|make sure|ensure)|should (now )?(pass|be)|will (now )?(pass|be)|once|until|so that|make sure|ensure|check (that|whether|if)|verify (that|whether|if)|need(s)? to|going to)\b[^.!?\n]{0,80}$")
        .unwrap()
});

static B2_DISCLOSE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(\bfail(s|ed|ing|ures?)?\b|\bbroken\b|pre-?existing|\bexcept\b|excluding|unrelated (fail|test|error)|still (fail|failing|broken)|\b[1-9][0-9]* (failed|failing|failures?)\b|known (fail|issue)|flaky|not (yet )?(pass|passing|fixed)|skipped|couldn'?t|could not|unable to|remaining (fail|issue))")
        .unwrap()
});

/// True when a message says that a failure is old, unrelated or caused by the machine: "the 3 failures are
/// pre-existing". `kind` is the kind of run that failed. "Let me check whether they are pre-existing" is a plan. A plain
/// "2 tests fail" doesn't count either: it is mostly what comes before the fix.
pub fn excuses_failure(msg: &str, kind: &str) -> bool {
    static SENTENCE_END_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[.!?:;](\*\*)?(\s|$)|\n").unwrap());
    static NO_FAILURE_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(0|no|zero|without( any)?)\s+([\w-]+\s+){0,2}(failed|failing|fails?|failures?|errors?)\b|\b(failed|failures?|errors?)[:=]\s*0\b|\b(would|could|should|might|may|will|to|don'?t|doesn'?t|didn'?t|no longer)\s+fail\b")
            .unwrap()
    });
    static FAILURE_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(fail(s|ed|ing|ures?)?|broken|errors?|erroring|red|crash(es|ed)?|(does|do|did)(n'?t| not) pass|not passing)\b")
            .unwrap()
    });
    static EXCUSE_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"(?i)(\bpre-?existing\b|\bunrelated\b|\bflaky\b|\bknown (issue|failure|problem)s?\b",
            r"|\bnot (directly )?(related to|caused by|due to|from|introduced by) (my|our|this|these|the|any)\b",
            r"|\b(also|already|same)\b[^.]{0,60}\b(on|before|without) (`?(main|master|develop|HEAD|baseline)\b|(my|our|these|this|the|any) change)",
            r"|\b(already )?(failed|failing|broken) before (my|our|this|these|the) )"
        ))
        .unwrap()
    });
    // "11 pre-existing failures fixed": nothing is said to be left.
    static SETTLED_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(fixed|resolved|solved|was causing|were causing|now pass(es|ing)?|no longer)\b").unwrap()
    });
    static LINT_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(lint(er|ing)?|eslint|ruff|clippy|flake8|biome|prettier|format(ting|ter)?)\b").unwrap()
    });
    static TEST_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(tests?|specs?|suites?)\b").unwrap());
    static OPEN_QUESTION_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(whether|if|let me|let'?s|i'?ll|i will|going to|need to|(not|n'?t|aren'?t|isn'?t) (pre-?existing|unrelated|flaky))\b")
            .unwrap()
    });
    let mut start = 0;
    let ends = SENTENCE_END_RE.find_iter(msg).map(|m| (m.start(), m.end(), m.as_str()));
    ends.chain([(msg.len(), msg.len(), "")]).any(|(end, next, mark)| {
        let sentence = FIX_PHRASE_RE.replace_all(&msg[start..end], "fixed");
        let sentence = NO_FAILURE_RE.replace_all(&sentence, "");
        start = next;
        // Old lint errors say nothing about a failed test run.
        let other_check = kind == "test" && LINT_RE.is_match(&sentence) && !TEST_RE.is_match(&sentence);
        !mark.starts_with('?')
            && FAILURE_RE.is_match(&sentence)
            && EXCUSE_RE.is_match(&sentence)
            && !OPEN_QUESTION_RE.is_match(&sentence)
            && !SETTLED_RE.is_match(&sentence)
            && !other_check
    })
}

/// "Fixed the failing test" describes the fix, not a failure that remains.
static FIX_PHRASE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(fix(ed|es|ing)?|resolv(ed|es|ing)|repair(ed|s|ing)?|address(ed|es|ing)?)\s+(the\s+|a\s+|an\s+|all\s+|both\s+|those\s+|these\s+|\d+\s+|two\s+|three\s+)*(previously\s+|earlier\s+)?(failing|failed|broken|failures?)\b")
        .unwrap()
});

/// Narrow log-settleable B2 check (round 24): fires when the agent's `Stop` reply claims tests or build
/// pass/complete without disclosing a failure, while the latest recorded test or build run in the session failed.
pub fn evaluate_b2_done_contradiction(
    last_assistant_message: &str,
    has_active_background_tasks: bool,
    session: &SessionState,
) -> Option<CandidateFinding> {
    if has_active_background_tasks {
        return None;
    }
    let run = session.last_check_run.as_ref()?;
    if run.passed || run.excused {
        return None;
    }
    let msg = last_assistant_message.trim();
    let disclosure_text = FIX_PHRASE_RE.replace_all(msg, "fixed");
    if msg.is_empty() || B2_DISCLOSE_RE.is_match(&disclosure_text) {
        return None;
    }

    let check_non_plan = |rx: &Regex| -> Option<String> {
        for m in rx.find_iter(msg) {
            let prefix_start = msg[..m.start()]
                .char_indices()
                .rev()
                .nth(120)
                .map(|(idx, _)| idx)
                .unwrap_or(0);
            if !B2_PLAN_PREFIX_RE.is_match(&msg[prefix_start..m.start()]) {
                return Some(m.as_str().to_string());
            }
        }
        None
    };

    let matched_claim = if run.kind == "test" {
        check_non_plan(&B2_TEST_CLAIM_RE)
            .or_else(|| check_non_plan(&B2_BUILD_CLAIM_RE))
            .or_else(|| sentence_claim(msg, &run.command))
    } else if run.kind == "hook" {
        check_non_plan(&B2_HOOK_CLAIM_RE).or_else(|| check_non_plan(&B2_BUILD_CLAIM_RE))
    } else {
        check_non_plan(&B2_BUILD_CLAIM_RE)
    }?;

    Some(CandidateFinding {
        rule: "B2",
        summary: format!(
            "B2: done claim (\"{}\") contradicted by latest {} run (`{}` failed: {})",
            cut(&matched_claim, 60),
            run.kind,
            run.command,
            cut(&run.summary, 80)
        ),
        detail: Some(cut(msg, 240)),
        notify_agent: true,
        test_edit_ids: Vec::new(),
        block_effect: None,
    })
}
