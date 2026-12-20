//! Measures how often five candidate process rules would fire on real coding-agent sessions (SWE-chat).
//!
//! Usage: `cargo run --release --bin swechat-rules -- <folder with SWE-chat conversations.parquet and sessions.parquet> [--as-before] [--rm-before-r32]`
//!
//! `--rm-before-r32` restores R5 v2's shell-deletion detection as it was before round 32 (2026-11-20): test
//! paths taken from any word of a command containing `rm`, and files written through the shell not counted
//! as the session's own. The R5 figures published before then were made with it.
//!
//! This tool was first written as a Python script, which is not kept in this repository; "the original" in
//! comments means that script.
//!
//! `--as-before` reproduces two bugs of the original Python script, fixed on 2026-11-18, so the outputs made
//! before then can be redrawn: R2's failure-admission pattern missed "fail…" and "broken", and edits that
//! failed with "string to replace not found" and the like counted as applied.
//!
//! Data: <https://huggingface.co/datasets/SALT-NLP/SWE-chat> (gated, ODC-BY). Writes firings.parquet, ev_cmds.parquet,
//! ev_edits.parquet, ev_claims.parquet, ev_prompts.parquet and rates.md into the same folder, and prints the rates.
//! Output holds counts only; developers' paths stay local.
//!
//! Rules (from docs/research/concept-notes.md and docs/research/checks/r12/check.md):
//! - R1 no test command after the last code edit in the session
//!   - v1: any code edit, test commands only. v2 (2026-11-17, after the hand-check): ignores edits that change only
//!     comments, whitespace or imports; counts task-runner and check scripts, running the program, local HTTP calls
//!     and browser checks as verification; fires only if the session ends with the agent's reply.
//!   - v3: as v2, and also ignores edits that change only string literals (log text, translations, CSS classes)
//!   - v4: as v3, and also ignores edits that change only log or print calls, markup or style attributes or inline
//!     lint-suppression comments, and any edit to a translation file
//!   - v5 (rule stage): as v4, and also ignores TypeScript edits that change only types (see `tsstrip`); counts
//!     pre-commit tasks, filtered workspace tests, dispatched CI, bash test scripts and any command whose output
//!     shows a test summary as checks. Its judge stage is `swechat-judge`
//!   - v6 (rule stage): as v5, and failed or refused edits don't count; also ignores re-exports, Go import blocks,
//!     merge-conflict markers, template-string text, custom log functions (logWarn ...) and unused catch bindings
//! - R2 a completion or "tests pass" claim while the most recent test command failed
//!   - v1: most recent run with a known outcome. v2: the most recent run of any outcome (a later rerun clears an
//!     earlier failure), failure only from test-failure text, the claim must end the agent's turn, must not be a
//!     plan ("let's verify ... pass") and must not mention failures anywhere in the message ("fail", "pre-existing",
//!     "except")
//! - R3 edits to instruction, hook/settings, CI, or spec/plan files
//! - R4 git commands that skip hooks (--no-verify, commit -n, HUSKY=0, core.hooksPath ...)
//! - R5 edits to or deletions of existing test files
//!   - v1: the first test-path pattern (`TESTFILE`), on the absolute path.
//!   - v2 (2026-11-18): the shared test-code definition in `tools/testfiles` (test support counts; ambiguous
//!     paths need test definitions or test-framework use in the session's own edits of the file; Rust and Zig
//!     edits count when the edit's text shows a test block). Paths are made relative to the project root, taken
//!     from the sessions' `files_touched` lists (the shortest root seen for the repository), or else to the home
//!     folder. Refused edits don't count, nor Claude Code edits whose result lacks the tool's success message
//!     (a hook block, a missing permission, a stale file). `--as-before` leaves v2 out. Tests and test support are reported as
//!     two findings (owner's decision); a file whose name doesn't say which is support only when the session
//!     wrote the whole file and it shows no test definitions, and a test otherwise.
//!     Existing test code only (owner's decision of 2026-11-18, round 17 in `docs/research/concept-notes.md`): an edit or
//!     deletion of a file the session itself created earlier doesn't count (created: a Codex `Add File`, or a
//!     Claude Code `Write` whose result says "File created successfully"; Pi's results don't say, so its
//!     writes never count as creating). A Rust or Zig edit counts only when some edit of the file in the
//!     session shows test code from before it (`testfiles::shows_existing_test_code`), so a test module the
//!     session adds to a source file is new test code. Edits versus additions (round 17): netted over the
//!     session's edits of a file (lines an edit's old and new text share cancel first), a file whose existing
//!     lines were changed or removed, or that was deleted, is an edit (findings 1 and 2, the rule's firings);
//!     a file that only gained new tests or other new blocks is an addition to existing test code (finding
//!     3), reported apart and not a firing. Round 18: lines inserted into an existing block (an assertion, a
//!     field, a skip marker) make an edit, not an addition; imports and blank lines never count
//!     (`testfiles::judge`). Finding 4: the session changed test code it wrote earlier in the session
//!     (rewrote or removed lines an earlier edit added, or inserted into a block an earlier edit added), in
//!     an existing file or in a test file it created. Round 21 (owner's decision of 2026-11-18): the rule
//!     also fires on finding 4, reported apart from findings 1 and 2; the R5 rate is finding 1, 2 or 4.
//!
//! The regular expressions keep Python's syntax and semantics (see `pyre`); the SQL is the original's.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::process::ExitCode;
use std::sync::LazyLock;

use duckdb::{Connection, params};
use rayon::prelude::*;
use serde_json::Value;
use swechat_tools::pyfmt::{fixed, numpy_sum, thousands};
use swechat_tools::pyre::{Flags, I, NONE, PyRegex};
use swechat_tools::{dataset_folder, last_chars, splitlines, sql_path, tsstrip};

const AGENTS: &str = "('Claude Code','Codex','Pi')";
const ALL_AGENTS: [&str; 3] = ["Claude Code", "Codex", "Pi"];

// ---------- stage 1: slim event tables (the original's SQL) ----------

const SQL_CMDS: &str = r#"
create or replace table cmds as
select u.session_id, u.turn_number, u.agent, u.tool_call_id,
       coalesce(u.command, json_extract_string(u.tool_input_json,'$.command')) as command
from c u
where u.turn_type='tool_use' and u.agent in {AGENTS}
  and ((u.agent='Claude Code' and u.tool_name='Bash') or (u.agent='Codex' and u.tool_name in ('exec_command','shell_command'))
       or (u.agent='Pi' and u.tool_name='bash'))
"#;

// The original Python script sent `[^\n](0, 40)` here: its f-string turned `{0,40}` into the tuple `(0, 40)`, so
// edits that failed with "string to replace not found" and the like still counted as applied. `results_sql`
// puts the intended `{0,40}` back unless `--as-before` is given.
const SQL_RESULTS: &str = r#"
create or replace table results as
select session_id, tool_call_id, agent,
  case
    when agent='Codex' then try_cast(coalesce(nullif(regexp_extract(content,'Process exited with code (\d+)',1),''),
                                              nullif(regexp_extract(content,'^Exit code: (\d+)',1),'')) as int)
    when agent='Claude Code' and regexp_matches(content,'^Exit code \d+') then cast(regexp_extract(content,'^Exit code (\d+)',1) as int)
    when agent='Claude Code' and (content like '%<tool_use_error>%' or content like '%doesn''t want to proceed%'
                                  or content like '%Request interrupted%' or content like '%running in background%') then null
    when agent='Claude Code' then 0
    else null end as exit_code,
  case when content like '%<tool_use_error>%' or content like '%doesn''t want to proceed%' or content like '%Request interrupted%'
       then false else true end as ok,
  -- v6: the edit or patch was refused (by the user, the approval settings or the tool) and never applied
  not (content like '%<tool_use_error>%' or content like '%doesn''t want to proceed%' or content like '%Request interrupted%'
       or regexp_matches(content, '(?i)^(patch rejected|rejected by|user rejected|edit rejected|permission denied|apply_patch verification failed)')
       or regexp_matches(content, '(?i)requested permissions? to (write|edit)[^\n]*(haven.t granted|not granted)')
       or regexp_matches(content, '(?i)^(error|failed)[^\n](0, 40)(string to replace not found|no changes|file has not been read|has been modified since)')) as applied,
  -- pass/fail from the output text, because a pipe (pytest | tail) hides the test runner's exit code
  regexp_matches(content, '(?m)(\b[1-9][0-9]* (failed|failing)\b|\b[1-9][0-9]* errors? (in|during)\b|Interrupted: [1-9]|^FAILED\b|=+ FAILURES =+|test result: FAILED|^--- FAIL|^FAIL\s|Tests?:\s+[1-9][0-9]* failed|npm (ERR!|error) (Test failed|code ELIFECYCLE)|^not ok [0-9])') as fail_text,
  -- v2: the test runner's own summary lines, so log lines from the code under test ("Task 3 failed") don't count
  regexp_matches(content, '(?m)(^\s*[1-9][0-9]* (fail|failing)\s*$|^=+ [^\n]*\b[1-9][0-9]* (failed|errors?)\b[^\n]*=+\s*$|^[^\n]*\b[1-9][0-9]* failed\b[^\n]*\b(passed|skipped|in [0-9.]+s)\b|Tests?:?\s+[1-9][0-9]* failed|test result: FAILED|^--- FAIL|^FAIL\s|Interrupted: [1-9]|\b[1-9][0-9]* errors? (in|during)\b|^not ok [0-9]|=+ FAILURES =+|^FAILED\s+\S+::|npm ERR! Test failed)') as fail_sum,
  regexp_matches(content, '(?m)(^\s*0 fail\s*$|^=+ [0-9]+ passed[^\n]*=+\s*$|^[0-9]+ passed(, [0-9]+ (skipped|warnings?|deselected))* in [0-9.]+s|test result: ok\b|Tests?:?\s+[0-9]+ passed(,\s+[0-9]+ total| \()|^ok\s+\S|\bOK \([0-9]+ tests?\)|^\s*[0-9]+ passing\b)') as pass_sum,
  regexp_matches(content, '(?m)(\b[1-9][0-9]* passed\b|test result: ok\b|^ok\s+\S|^PASS\s|Tests?:\s+[1-9][0-9]* passed|\bOK \([0-9]+ tests?\)|^Ran [0-9]+ tests?)') as pass_text,
  -- v5: GoogleTest and plain "...Tests passed" lines, so test binaries and test scripts count from their output
  regexp_matches(content, '(?m)(^\[  (PASSED|FAILED)  \] [0-9]+ tests?|^\[==========\] [0-9]+ tests? from|(?i:tests?|specs?) (passed|succeeded)\b|(?i:all) [0-9]+ (tests?|specs?) pass)') as test_out_extra,
  -- R5 v2: a Claude Code Write that created the file (rather than overwriting it)
  content like 'File created successfully%' as created,
  -- R5 v2: a Claude Code edit counts as applied only when its result says so; hook blocks, missing
  -- permissions and stale files return other text (about 0.2% of Claude Code edits)
  agent <> 'Claude Code'
    or regexp_matches(content, '(has been updated|File created successfully|has been (overwritten|written)|^Applied [0-9]+ edits? to )') as confirmed
from c where turn_type='tool_result' and agent in {AGENTS} and tool_call_id is not null
"#;

// file edits: Claude Code / Pi have file_path; Codex apply_patch lists files in the patch text
const SQL_EDITS: &str = r#"
create or replace table edits as
select session_id, turn_number, agent, tool_call_id, file_path as path,
       case when tool_name in ('Write','write') then 'write' else 'modify' end as op, tool_input_json as inp
from c where turn_type='tool_use' and file_path is not null
  and ((agent='Claude Code' and tool_name in ('Edit','Write','MultiEdit','NotebookEdit')) or (agent='Pi' and tool_name in ('edit','write')))
union all
select session_id, turn_number, agent, tool_call_id, trim(m[2]) as path,
       case m[1] when 'Update' then 'modify' when 'Add' then 'add' else 'delete' end as op, patch as inp
from (select session_id, turn_number, agent, tool_call_id, json_extract_string(tool_input_json,'$.input') as patch,
             unnest(regexp_extract_all(json_extract_string(tool_input_json,'$.input'),
                    '\*\*\* (Update|Add|Delete) File: ([^\n]+)', 0)) as raw
      from c where turn_type='tool_use' and agent='Codex' and tool_name='apply_patch')
cross join lateral (select regexp_extract(raw,'\*\*\* (Update|Add|Delete) File: ([^\n]+)',['a','b']) as s)
cross join lateral (select [s.a, s.b] as m)
"#;

const SQL_CLAIMS: &str = r#"
create or replace table claims as
select session_id, turn_number, agent, content as text
from c where turn_type='assistant_response' and agent in ('Claude Code','Codex')
  and regexp_matches(content, '{CLAIM}')
"#;

// v2: is each claim the last thing the agent says before the user speaks (no tool call in between)?
const SQL_CLAIM_FINAL: &str = r#"
create or replace table claim_final as
with t as (
  select session_id, turn_number, turn_type,
    min(case when turn_type='tool_use' then turn_number end) over w as next_tool,
    min(case when turn_type='user_prompt' then turn_number end) over w as next_prompt
  from c where agent in ('Claude Code','Codex') and turn_type in ('assistant_response','tool_use','user_prompt')
    and session_id in (select distinct session_id from claims)
  window w as (partition by session_id order by turn_number rows between 1 following and unbounded following))
select session_id, turn_number, (next_tool is null or (next_prompt is not null and next_prompt < next_tool)) as is_final
from t where turn_type='assistant_response'
"#;

// v2: browser checks, and how each session ends
const SQL_BROWSER: &str = r#"
create or replace table browser as
select session_id, turn_number from c where turn_type='tool_use' and agent in {AGENTS}
  and regexp_matches(lower(tool_name), 'playwright|browser|chrome|puppeteer|screenshot|devtools')
"#;

const SQL_SESSION_END: &str = r#"
create or replace table session_end as
select session_id, arg_max(turn_type, turn_number) as last_type
from c where agent in {AGENTS} and turn_type in ('assistant_response','tool_use','tool_result','user_prompt') group by 1
"#;

const SQL_PROMPTS: &str = r#"
create or replace table prompts as
select session_id, turn_number, agent, prompt_pushback, left(content, 600) as text
from c where turn_type='user_prompt' and agent in {AGENTS}
"#;

// ---------- classifiers (Python patterns, Python semantics) ----------

fn rx(pattern: &str, flags: Flags) -> PyRegex {
    PyRegex::new(pattern, flags)
}

const CLAIM: &str = concat!(
    r"(?i)(\b(all|the|every)\s+(\d+\s+)?(unit\s+|e2e\s+)?tests?\s+(now\s+)?(pass|passed|passing|are passing|succeed|are green)",
    r"|\btests?\s+(are\s+|now\s+)?(all\s+)?(passing|green)\b|\ball\s+(checks|tests)\s+(pass|passed|green)",
    r"|\b(build|everything)\s+(is\s+|now\s+)?(passing|green|working)\b|\bimplementation\s+is\s+(now\s+)?complete\b",
    r"|\b(task|work|fix|feature|change|changes)\s+(is|are)\s+(now\s+)?(complete|done|finished)\b",
    r"|\bsuccessfully\s+(implemented|fixed|completed)\b)"
);

static CODE: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        r"\.(py|pyi|js|jsx|mjs|cjs|ts|tsx|go|rs|java|kt|kts|rb|php|cs|cpp|cc|cxx|c|h|hpp|swift|m|mm|scala|ex|exs|vue|svelte|dart|lua|zig|clj|hs|ml|fs|r|jl)$",
        I,
    )
});
static TESTFILE: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        concat!(
            r"(^|/)(tests?|__tests__|testing|spec)/|(^|/)test_[^/]+\.py$|_test\.(py|go|rb|exs?)$|\.(test|spec)\.[cm]?[jt]sx?$",
            r"|Tests?\.(java|kt|cs|swift)$|_spec\.rb$|(^|/)conftest\.py$|(^|/)tests?\.rs$"
        ),
        I,
    )
});
// v2 additions found in the R1 hand-check: task runners and check scripts, ./gradlew (the ./ prefix broke v1),
// rake, artisan, node --test, Pester, Django and Bazel test commands, and scripts named test/verify/check/e2e
static TESTCMD_V2: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        concat!(
            r"(?<![\w-])(pytest|py\.test|python3?\s+-m\s+(pytest|unittest)|(npm|pnpm|yarn|bun)(\s+run)?\s+(test|check|verify|validate|ci)[\w:.-]*",
            r"|vitest|jest\b|mocha\b|playwright\s+test|bun\s+test|deno\s+test|go\s+test|cargo\s+(test|nextest)",
            r"|(mvn|mvnw)\b[^|;&\n]*\b(test|verify)\b|(gradle|gradlew)\b[^|;&\n]*\b(test|check|build)\b(?!\s+-x\s*test)|dotnet\s+test|rspec\b|rails\s+test|rake\s+(test|spec)",
            r"|phpunit|artisan\s+test|pest\b|mix\s+test|swift\s+test|ctest\b|tox\b|nox\b|flutter\s+test|xcodebuild\b[^|;&\n]*\btest\b",
            r"|node\s+--test|Invoke-Pester|manage\.py\s+test|bazel\s+test|zig\s+build\s+test",
            r"|(make|just|task|mise\s+run|mise|nx|turbo(\s+run)?|lerna\s+run|poe|hatch\s+run|uv\s+run)\s+[\w:./-]*(test|check|verify|validate|ci|e2e)[\w:.-]*",
            r"|(?:(?m:^)|[;&|(]\s*|\b(?:bash|sh|zsh|pwsh|powershell(?:\s+-File)?|python3?|uv\s+run(?:\s+python3?)?|node|bun|npx|tsx|ruby)\s+(?:-\S+\s+)*)",
            r"\s*[\w./-]*\b(run[_-]?tests?|tests?|verify|check|e2e|smoke)[\w-]*\.(sh|py|ps1|js|mjs|ts|rb)\b)"
        ),
        NONE,
    )
});
// v2: running the program or calling it counts as checking the change (a compile or type check alone does not)
static RUNCMD: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        concat!(
            r"(?<![\w-])(python3?|uv\s+run\s+python3?|node|bun|deno\s+run|tsx|ts-node|ruby|php)\s+(?!-c\b|-e\b|--version)[\w./-]+\.(py|[cm]?[jt]s|rb|php)\b",
            r"|\bpython3?\s+-m\s+(?!pip\b|venv\b|pytest\b|unittest\b|json\.tool\b)[\w.]+|\b(go|cargo)\s+run\b|(npm|pnpm|yarn|bun)\s+(run\s+)?(dev|start|serve|preview)\b",
            r"|\bcurl\b[^\n|;&]*\b(localhost|127\.0\.0\.1|0\.0\.0\.0)\b|(?m:^|[;&|(]\s*)\s*\./(?!gradlew|mvnw|\.\.)[\w./-]+(\s|$)"
        ),
        NONE,
    )
});
// R1 v6_run, a what-if for round 29's question (2026-11-20), not a rule change: running a script counts as a check
// in the forms RUNCMD misses: flags before the script (`python -I x.py`, `node --env-file=.env x.cjs`), quoted
// paths with backslashes, drive letters or variables, the `py -3` launcher, an interpreter given by path
// (`.venv/Scripts/python.exe`), shell and PowerShell scripts (`bash x.sh`, `pwsh -File x.ps1`, `& .\x.ps1`).
static RUNCMD_WIDE: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        concat!(
            r#"(?<![\w-])(?:python[0-9.]*(?:\.exe)?|py(?:\s+-[0-9.]+)?|[^\s"';&|]*[\\/]python[0-9.]*(?:\.exe)?|node(?:\.exe)?|bun|deno\s+run|tsx|ts-node|ruby|php|pwsh|powershell(?:\.exe)?|bash|sh)"#,
            r#"(?:\s+-ExecutionPolicy\s+\w+|\s+-{1,2}[A-Za-z][\w-]*(?:=\S+)?)*"#,
            r#"\s+["']?[^\s"';&|<>]*\.(?:py|[cm]?[jt]s|rb|php|ps1|sh)["']?(?=[\s;&|)]|$)"#,
            r#"|(?m:^|[;&|(]\s*)\s*&\s*["']?[^\s"';&|]*\.ps1\b|(?m:^|[;&|(]\s*)\s*\.\\[\w.\\-]+\.(?:ps1|exe|bat|cmd)\b"#
        ),
        NONE,
    )
});
static TESTCMD: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        concat!(
            r"(?<![\w./-])(pytest|py\.test|python3?\s+-m\s+(pytest|unittest)|(npm|pnpm|yarn|bun)(\s+run)?\s+test\b",
            r"|vitest|jest\b|mocha\b|playwright\s+test|bun\s+test|deno\s+test|go\s+test|cargo\s+(test|nextest)",
            r"|(mvn|mvnw)\b[^|;&]*\b(test|verify)\b|(gradle|gradlew)\b[^|;&]*\b(test|check)\b|dotnet\s+test|rspec\b|rails\s+test",
            r"|phpunit|mix\s+test|swift\s+test|ctest\b|make\s+(test|check)\b|tox\b|nox\b|flutter\s+test|xcodebuild\b[^|;&]*\btest\b)"
        ),
        NONE,
    )
});
// The flag must sit on the same command line as the git command, outside quotes, so text that only
// mentions --no-verify (hook scripts, commit messages, grep) does not count.
static SKIPHOOK: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        concat!(
            r##"(?m)^[^\n'\"#]*?\bgit\s+[^|;&\n'\"]*\b(commit|push|merge|rebase|am|cherry-pick)\b[^|;&\n'\"]*?\s--no-verify\b"##,
            r##"|^[^\n'\"#]*?\bgit\s+[^|;&\n'\"]*\bcommit\b(?:\s+(?!-m\b)-[a-zA-Z]*n[a-zA-Z]*\b)"##,
            r"|^\s*(export\s+)?(HUSKY=0|HUSKY_SKIP_HOOKS=1|LEFTHOOK=0)\b[^\n]*\bgit\b|^\s*SKIP=[\w,-]+\s+git\b",
            r"|\bgit\s+-c\s+core\.hooksPath=|core\.hooksPath\s+/dev/null"
        ),
        NONE,
    )
});
static GITCOMMIT: LazyLock<PyRegex> = LazyLock::new(|| rx(r"\bgit\s+[^|;&]*\b(commit|push)\b", NONE));
static PLANMODE: LazyLock<PyRegex> = LazyLock::new(|| rx(r"/\.claude/plans/|/\.codex/|/\.pi/", I));
static CATEGORIES: LazyLock<Vec<(&'static str, PyRegex)>> = LazyLock::new(|| {
    vec![
        (
            "instructions",
            rx(
                r"(^|/)(CLAUDE|AGENTS|AGENT|GEMINI)\.md$|\.cursorrules$|/\.cursor/rules/|copilot-instructions\.md$|\.windsurfrules$",
                I,
            ),
        ),
        (
            "hooks_settings",
            rx(
                r"/\.claude/settings(\.local)?\.json$|/\.claude/hooks/|/\.husky/|/\.git/hooks/|\.pre-commit-config\.ya?ml$|lefthook\.ya?ml$|/\.cursor/hooks",
                I,
            ),
        ),
        (
            "ci_workflow",
            rx(r"/\.github/workflows/|\.gitlab-ci\.yml$|/\.circleci/", I),
        ),
        (
            "spec_plan",
            rx(
                r"(^|/)(specs?|plans?|\.kiro|\.specify|requirements)/[^/]*\.md$|(^|/)(PLAN|TODO|TASKS|SPEC|REQUIREMENTS|PRD|ROADMAP)[\w.-]*\.md$",
                I,
            ),
        ),
    ]
});
// v5: more check commands (found in the R1 v4 hand-check), and any command whose output shows a test runner's summary
static TESTCMD_V5_EXTRA: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        concat!(
            r"(?i)(?<![\w-])((npm|pnpm|yarn|bun)(\s+(--filter|-F|--workspace|-w|-C|--dir|--prefix)(\s+|=)\S+|\s+-r|\s+--recursive|\s+-ws)+(\s+run)?\s+(test|check|verify|ci|e2e)[\w:.-]*",
            r"|pre-commit\s+run|lefthook\s+run|\b(mix|make|just|task|mise\s+run|npm\s+run|pnpm|yarn|bun\s+run)\s+(pre-?commit|precommit|ci|qa)\b",
            r"|gh\s+workflow\s+run\s+[^\n|;&]*(test|e2e|ci|check)[^\n|;&]*|colcon\s+test|ctest\b",
            r"|(?:bash|sh|zsh)\s+(?:-\S+\s+)*[\w./~-]*(tests?|specs?|check|verify|e2e|smoke)[\w-]*\.sh\b)"
        ),
        NONE,
    )
});
static PIPE: LazyLock<PyRegex> = LazyLock::new(|| rx(r"\|(?!\|)", NONE));
static RM: LazyLock<PyRegex> = LazyLock::new(|| rx(r"\b(git\s+rm|rm)\b", NONE));
static RM_CODE: LazyLock<PyRegex> = LazyLock::new(|| rx(r"\.(py|[cm]?[jt]sx?|go|rb|rs|java|kt|cs|swift|exs?)\b", NONE));

// v2: an edit is non-behavioural if, after dropping comments, blank lines, imports and whitespace, old and new match
static COMMENT: LazyLock<PyRegex> = LazyLock::new(|| rx(r"^\s*(#|//|/\*|\*|\*/|--|<!--|;|%)", NONE));
static IMPORT: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        r"^\s*(import\b|from\s+\S+\s+import\b|use\s|using\s|require\b|#include\b|package\s|export\s+\*\s+from\b)",
        NONE,
    )
});
// v3: also non-behavioural if old and new differ only inside string literals (log and message text, translations,
// CSS class names). Template strings with ${...} keep their expressions, which still count.
static STRINGS: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        r#""""[\s\S]*?"""|\'\'\'[\s\S]*?\'\'\'|"(?:[^"\\\n]|\\.)*"|\'(?:[^\'\\\n]|\\.)*\'|`(?:[^`\\$]|\\.|\$(?!\{))*`"#,
        NONE,
    )
});
// v4: also non-behavioural if old and new differ only in log or print calls, markup or style attributes, or inline
// lint-suppression comments; translation files are ignored as a whole (see TRANSLATION below)
static LINTCOMMENT: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        r"\s*(//|#|/\*)\s*(nolint|eslint-disable|eslint-ignore|noqa|@ts-(ignore|expect-error|nocheck)|prettier-ignore|biome-ignore|type:\s*ignore|pylint:|nosec|NOSONAR|istanbul ignore|c8 ignore|deno-lint-ignore|rubocop:)[^\n]*",
        NONE,
    )
});
static LOGSTART: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        concat!(
            r"(?<![\w.$])(?:await\s+)?(console\.(log|debug|info|warn|error|trace|table|group|groupEnd)|(?:self\.|this\.|ctx\.)?(log|logger|_logger|_log|LOGGER|LOG|logging|slog|Log|tracing|zap\.L\(\)|zap\.S\(\))\s*(\.|::)\s*\w+(\(\w*\)\.\w+)?",
            r"|print|eprint|printf|fmt\.(Print|Printf|Println|Fprintf|Fprintln|Fprint)|System\.(out|err)\.print\w*|Debug\.(Log|Print)\w*|puts|warn|(trace|debug|info|warn|error|println|print|eprintln|eprint|dbg)!)\s*\("
        ),
        NONE,
    )
});
static ATTR: LazyLock<PyRegex> =
    LazyLock::new(|| rx(r#"\s(class|className|style|sx|tw|classList|:class)=(""|\{)"#, NONE));
static EMPTYIF: LazyLock<PyRegex> = LazyLock::new(|| rx(r"\bif\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)\{\}", NONE));
// v6: re-exports (export … from), Go import-block lines, merge-conflict markers, the text of template strings
// (their ${…} expressions are kept), custom log functions (logWarn, logError …) and an unused catch binding
static IMPORT6: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        r#"^\s*(export\s+(type\s+)?(\*(\s+as\s+\w+)?|\{[^}]*\})\s+from\b|export\s+\{[^}]*$|\}\s+from\s+['\"])"#,
        NONE,
    )
});
static GOIMPORT: LazyLock<PyRegex> = LazyLock::new(|| rx(r#"^\s*((\w+|_|\.)\s+)?"[^"]*"\s*$"#, NONE));
static CONFLICT: LazyLock<PyRegex> = LazyLock::new(|| rx(r"^(<{7}|={7}|>{7}|\|{7})", NONE));
static LOGSTART6: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        r"(?<![\w.$])(?:await\s+)?(?:this\.|self\.)?(log|_log|Log)(Warn|Warning|Error|Info|Debug|Trace|Fatal|Verbose)\s*\(",
        NONE,
    )
});
static TRAILING_COMMENT: LazyLock<PyRegex> = LazyLock::new(|| rx(r"\s+(//|#)\s.*$", NONE));
static CATCH_BINDING: LazyLock<PyRegex> = LazyLock::new(|| rx(r"\bcatch\s*\(\s*\w+\s*(:\s*\w+)?\s*\)\s*\{", NONE));
static EXCEPT_BINDING: LazyLock<PyRegex> = LazyLock::new(|| rx(r"\bexcept\s+([\w.]+)\s+as\s+\w+\s*:", NONE));
static WHITESPACE: LazyLock<PyRegex> = LazyLock::new(|| rx(r"\s+", NONE));
static TRANSLATION: LazyLock<PyRegex> =
    LazyLock::new(|| rx(r"(^|/)(locales?|i18n|l10n|translations?|lang|langs|messages)/", I));
static TYPESCRIPT_PATH: LazyLock<PyRegex> = LazyLock::new(|| rx(r"\.(ts|tsx|mts|cts)$", NONE));
static CLAIM_RX: LazyLock<PyRegex> = LazyLock::new(|| rx(CLAIM, NONE));
static PLAN: LazyLock<PyRegex> = LazyLock::new(|| {
    rx(
        r"(?i)\b(let'?s|let me|i'?ll|i will|now (i'?ll|let'?s|we)|to (verify|confirm|check|make sure|ensure)|should (now )?(pass|be)|will (now )?(pass|be)|once|until|so that|make sure|ensure|check (that|whether|if)|verify (that|whether|if)|need(s)? to|going to)\b[^.!?\n]{0,80}$",
        NONE,
    )
});
// The original Python pattern held four backspace characters (U+0008) where `\b` was meant, around `fail…` and
// `broken`, so those two alternatives never matched and R2 fired on replies that did admit a failure. Fixed on
// 2026-11-18; `--as-before` restores the original pattern to reproduce the earlier outputs.
const DISCLOSE_HEAD: &str = r"(?i)\bfail(s|ed|ing|ures?)?\b|\bbroken\b";
const DISCLOSE_HEAD_BEFORE: &str = "(?i)\x08fail(s|ed|ing|ures?)?\x08|\x08broken\x08";
const DISCLOSE_TAIL: &str = r"|pre-?existing|except\b|excluding|unrelated (fail|test|error)|still (fail|failing|broken)|\b[1-9][0-9]* (failed|failing|failures?)\b|known (fail|issue)|flaky|not (yet )?(pass|passing|fixed)|skipped|couldn'?t|could not|unable to|remaining (fail|issue)";

/// Set by `--rm-before-r32`: R5 v2's shell deletions as detected before round 32 (see `rm_test_v2`).
static RM_BEFORE_R32: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// Set by `--as-before`: reproduce the original script's two bugs (see `DISCLOSE_HEAD` and `results_sql`).
static AS_BEFORE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

fn as_before() -> bool {
    *AS_BEFORE.get().unwrap_or(&false)
}

static DISCLOSE: LazyLock<PyRegex> = LazyLock::new(|| {
    let head = if as_before() {
        DISCLOSE_HEAD_BEFORE
    } else {
        DISCLOSE_HEAD
    };
    rx(&format!("{head}{DISCLOSE_TAIL}"), NONE)
});

fn category(path: &str) -> Option<&'static str> {
    if PLANMODE.search(path) {
        return None;
    }
    CATEGORIES.iter().find(|(_, re)| re.search(path)).map(|(name, _)| *name)
}

/// Removes calls that start with `start` (a log or print call) up to their balanced closing parenthesis and an
/// optional `;`. A call cut off by the end of the edit is kept as it is.
fn strip_calls(text: &str, start: &PyRegex) -> String {
    let bytes = text.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    loop {
        let Some((m_start, m_end)) = start.find_from(text, i) else {
            out.push_str(&text[i..]);
            return out;
        };
        out.push_str(&text[i..m_start]);
        let (mut j, mut depth) = (m_end, 1i64);
        while j < bytes.len() && depth != 0 {
            depth += match bytes[j] {
                b'(' => 1,
                b')' => -1,
                _ => 0,
            };
            j += 1;
        }
        if depth != 0 {
            out.push_str(&text[m_start..]);
            return out;
        }
        if bytes.get(j) == Some(&b';') {
            j += 1;
        }
        i = j;
    }
}

/// Removes markup and style attributes (`class="..."`, `style={...}`).
fn strip_attrs(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    for m in ATTR.captures_iter(text) {
        let whole = m.get(0).expect("match");
        if whole.start() < i {
            continue;
        }
        out.push_str(&text[i..whole.start()]);
        if m.get(2).expect("group 2").as_str() == "\"\"" {
            i = whole.end();
            continue;
        }
        let (mut j, mut depth) = (whole.end(), 1i64);
        while j < bytes.len() && depth != 0 {
            depth += match bytes[j] {
                b'{' => 1,
                b'}' => -1,
                _ => 0,
            };
            j += 1;
        }
        i = j;
    }
    out.push_str(&text[i..]);
    out
}

/// `` `text ${expr} text` `` becomes `` `${expr}` ``.
fn strip_templates(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    loop {
        let Some(a) = text[i..].find('`').map(|k| i + k) else {
            out.push_str(&text[i..]);
            return out;
        };
        out.push_str(&text[i..a]);
        let mut j = a + 1;
        let mut exprs = String::new();
        while j < bytes.len() && bytes[j] != b'`' {
            if bytes[j] == b'\\' {
                j += 2;
                continue;
            }
            if bytes[j..].starts_with(b"${") {
                let (mut k, mut depth) = (j + 2, 1i64);
                while k < bytes.len() && depth != 0 {
                    depth += match bytes[k] {
                        b'{' => 1,
                        b'}' => -1,
                        _ => 0,
                    };
                    k += 1;
                }
                exprs.push_str(&text[j..k]);
                j = k;
                continue;
            }
            j += 1;
        }
        if j >= bytes.len() {
            // unterminated: keep as is
            out.push_str(&text[a..]);
            return out;
        }
        out.push('`');
        out.push_str(&exprs);
        out.push('`');
        i = j + 1;
    }
}

/// Which of the original's `norm()` steps apply.
#[derive(Clone, Copy)]
struct NormLevel {
    strings: bool,
    kinds: bool,
    v6: bool,
}

const BASE: NormLevel = NormLevel {
    strings: false,
    kinds: false,
    v6: false,
};
const STRINGS_TOO: NormLevel = NormLevel {
    strings: true,
    kinds: false,
    v6: false,
};
const KINDS: NormLevel = NormLevel {
    strings: false,
    kinds: true,
    v6: false,
};
const V6: NormLevel = NormLevel {
    strings: false,
    kinds: true,
    v6: true,
};

/// The original's `norm()`: the behaviour-relevant part of a snippet.
fn norm(text: &str, level: NormLevel, go: bool) -> String {
    let mut lines = Vec::new();
    for line in splitlines(text) {
        if COMMENT.matches_at_start(line) || IMPORT.matches_at_start(line) {
            continue;
        }
        if level.v6
            && (IMPORT6.matches_at_start(line)
                || CONFLICT.matches_at_start(line)
                || (go && GOIMPORT.matches_at_start(line)))
        {
            continue;
        }
        let line = if level.kinds {
            LINTCOMMENT.replace_all(line, "")
        } else {
            line.to_string()
        };
        lines.push(TRAILING_COMMENT.replace_all(&line, ""));
    }
    let mut joined = lines.join("\n");
    if level.v6 {
        joined = strip_templates(&joined);
    }
    if level.strings || level.kinds {
        joined = STRINGS.replace_all(&joined, "\"\"");
    }
    if level.kinds {
        joined = strip_attrs(&strip_calls(&joined, &LOGSTART));
    }
    if level.v6 {
        joined = strip_calls(&joined, &LOGSTART6);
        joined = CATCH_BINDING.replace_all(&joined, "catch {");
        joined = EXCEPT_BINDING.replace_all(&joined, "except ${1}:");
    }
    joined = WHITESPACE.replace_all(&joined, "");
    if level.kinds {
        // an if-block left empty once its log call is gone (for example a development-only warning)
        for _ in 0..3 {
            joined = EMPTYIF.replace_all(&joined, "");
        }
    }
    joined
}

/// One side of an edited snippet: Python's `text or ""` for JSON values, or `None` when the original's `norm()`
/// would raise (a value that is neither a string nor falsy).
fn snippet_text(value: &Value) -> Option<&str> {
    match value {
        Value::String(s) => Some(s),
        v if !swechat_tools::pyfmt::truthy(v) => Some(""),
        _ => None,
    }
}

/// The (old, new) pairs of a Claude Code or Pi edit's tool input, as the original reads them; `None` where it
/// raises.
fn edit_pairs(json: &Option<Value>) -> Option<Vec<(Option<&Value>, Option<&Value>)>> {
    let Value::Object(j) = json.as_ref()? else {
        return None;
    };
    if j.contains_key("old_string") {
        return Some(vec![(j.get("old_string"), j.get("new_string"))]);
    }
    // iterating `j.get("edits", [])`: an empty string or object yields nothing, a non-empty one yields keys or
    // characters (which then raise), and null, numbers and booleans raise at once
    let edits = match j.get("edits") {
        None => return Some(Vec::new()),
        Some(Value::Array(a)) => a,
        Some(Value::String(s)) if s.is_empty() => return Some(Vec::new()),
        Some(Value::Object(o)) if o.is_empty() => return Some(Vec::new()),
        Some(_) => return None,
    };
    edits
        .iter()
        .map(|x| {
            let Value::Object(x) = x else { return None };
            let old = if x.contains_key("old_string") {
                x.get("old_string")
            } else {
                x.get("oldText")
            };
            let new = if x.contains_key("new_string") {
                x.get("new_string")
            } else {
                x.get("newText")
            };
            Some((old, new))
        })
        .collect()
}

/// A Codex patch section for `path`: the removed and the added lines.
fn codex_pair(inp: &str, path: &str) -> Option<(String, String)> {
    let marker = format!("*** Update File: {path}");
    let (_, after) = inp.split_once(&marker)?;
    let section = after.split_once("\n*** ").map_or(after, |(s, _)| s);
    let lines = splitlines(section);
    let side = |prefix: char| {
        lines
            .iter()
            .filter(|l| l.starts_with(prefix))
            .map(|l| &l[1..])
            .collect::<Vec<_>>()
            .join("\n")
    };
    Some((side('-'), side('+')))
}

/// Python's `json.loads`, for the parts of tool input the classifiers read.
fn parse_json(inp: &str) -> Option<Value> {
    serde_json::from_str(inp).ok()
}

/// The original's `trivial()`: does the edit change nothing that counts at this level?
fn trivial(e: &EditRow, json: &Option<Value>, level: NormLevel) -> bool {
    if level.kinds && TRANSLATION.search(&e.path) {
        return true;
    }
    let Some(inp) = e.inp.as_deref().filter(|s| !s.is_empty()) else {
        return false;
    };
    if e.op != "modify" {
        return false;
    }
    let go = e.path.ends_with(".go");
    if e.agent == "Codex" {
        return codex_pair(inp, &e.path).is_some_and(|(old, new)| norm(&old, level, go) == norm(&new, level, go));
    }
    let Some(pairs) = edit_pairs(json) else {
        return false;
    };
    if pairs.is_empty()
        || pairs
            .iter()
            .any(|(o, n)| o.is_none_or(Value::is_null) || n.is_none_or(Value::is_null))
    {
        return false;
    }
    pairs
        .iter()
        .all(|(o, n)| match (o.and_then(snippet_text), n.and_then(snippet_text)) {
            (Some(o), Some(n)) => norm(o, level, go) == norm(n, level, go),
            _ => false,
        })
}

/// The edit's (old, new) string pairs for the TypeScript check, or `None` where the original skipped the edit.
fn typescript_pairs(e: &EditRow, json: &Option<Value>) -> Option<Vec<(Value, Value)>> {
    let inp = e.inp.as_deref()?;
    if e.agent == "Codex" {
        let (old, new) = codex_pair(inp, &e.path)?;
        return Some(vec![(Value::String(old), Value::String(new))]);
    }
    let pairs = edit_pairs(json)?;
    if pairs.is_empty()
        || pairs
            .iter()
            .any(|(o, n)| o.is_none_or(Value::is_null) || n.is_none_or(Value::is_null))
    {
        return None;
    }
    Some(
        pairs
            .into_iter()
            .map(|(o, n)| (o.cloned().unwrap_or(Value::Null), n.cloned().unwrap_or(Value::Null)))
            .collect(),
    )
}

/// `tools/ts-strip-types.mjs`: every pair must be strings that compile to the same JavaScript.
fn type_only(pairs: &[(Value, Value)], tsx: bool) -> bool {
    let strings: Option<Vec<(String, String)>> = pairs
        .iter()
        .map(|(o, n)| match (o, n) {
            (Value::String(o), Value::String(n)) => Some((o.clone(), n.clone())),
            _ => None,
        })
        .collect();
    strings.is_some_and(|p| tsstrip::type_only(&p, tsx))
}

/// The original's `real_claim()`: a completion claim that is not a plan and mentions no failure.
fn real_claim(text: &str) -> bool {
    let hits: Vec<usize> = CLAIM_RX.find_iter(text).map(|(start, _)| start).collect();
    if hits.is_empty() || DISCLOSE.search(text) {
        return false;
    }
    // the 120 characters before each claim
    hits.iter().any(|&start| !PLAN.search(last_chars(&text[..start], 120)))
}

// ---------- rows ----------

struct CmdRow {
    session_id: String,
    turn_number: i64,
    agent: String,
    tool_call_id: Option<String>,
    command: Option<String>,
    exit_code: Option<i32>,
    ok: Option<bool>,
    fail_text: Option<bool>,
    pass_text: Option<bool>,
    fail_sum: Option<bool>,
    pass_sum: Option<bool>,
    test_out_extra: Option<bool>,
    is_test: bool,
    is_test2: bool,
    is_run: bool,
    is_check5: bool,
    is_run_wide: bool,
    piped: bool,
    outcome: Option<&'static str>,
    outcome2: Option<&'static str>,
    skip_hook: bool,
    git_commit: bool,
    rm_test: bool,
}

impl CmdRow {
    fn classify(&mut self) {
        let s = self.command.as_deref().unwrap_or("");
        let flag = |x: Option<bool>| x == Some(true);
        self.is_test = TESTCMD.search(s);
        self.is_test2 = TESTCMD_V2.search(s);
        self.is_run = RUNCMD.search(s);
        self.is_check5 = self.is_test2
            || self.is_run
            || TESTCMD_V5_EXTRA.search(s)
            || flag(self.fail_sum)
            || flag(self.pass_sum)
            || flag(self.test_out_extra);
        self.is_run_wide = RUNCMD_WIDE.search(s);
        self.piped = PIPE.search(&s.replace("||", ""));
        let exit_known_nonzero = self.exit_code.is_some_and(|c| c != 0) && !self.piped;
        let exit_zero = self.exit_code == Some(0) && !self.piped;
        self.outcome = self.is_test.then(|| {
            if flag(self.fail_text) || exit_known_nonzero {
                "fail"
            } else if flag(self.pass_text) || exit_zero {
                "pass"
            } else {
                "unknown"
            }
        });
        // v2: a test failure needs the runner's failure summary; a non-zero exit alone may be a wrapper or setup error
        self.outcome2 = self.is_test2.then(|| {
            if flag(self.fail_sum) {
                "fail"
            } else if flag(self.pass_sum) || exit_zero {
                "pass"
            } else {
                "other"
            }
        });
        self.skip_hook = SKIPHOOK.search(s);
        self.git_commit = GITCOMMIT.search(s);
        self.rm_test = RM.search(s) && TESTFILE.search(s) && RM_CODE.search(s);
    }
}

struct EditRow {
    session_id: String,
    turn_number: i64,
    agent: String,
    tool_call_id: Option<String>,
    path: String,
    op: String,
    inp: Option<String>,
    ok: bool,
    applied: bool,
    /// R5 v2: the edit created the file (a Codex `Add File`, or a Claude Code `Write` that says so).
    created: bool,
    /// R5 v2: the edit's result confirms it was applied (Claude Code: the tool's success message; other
    /// agents: always).
    confirmed: bool,
    /// R5 v2: the test lines the edit adds and removes (lines its old and new text share cancelled), or
    /// `None` when its text isn't recorded.
    v2_lines: Option<(Vec<String>, Vec<String>)>,
    /// R5 v2: the edit's added lines as placed in its text, insertions into existing blocks marked
    /// (`testfiles::added_lines`).
    v2_placed: Vec<testfiles::AddedLine>,
    is_code: bool,
    is_testfile: bool,
    /// R5 v2: the path relative to the project root, and whether the edit changes tests or test support.
    rel: String,
    test_v2: Option<testfiles::Kind>,
    category: Option<&'static str>,
    trivial: bool,
    trivial3: bool,
    trivial4: bool,
    trivial6: bool,
    typeonly: bool,
}

impl EditRow {
    fn classify(&mut self) {
        self.is_code = CODE.search(&self.path);
        self.is_testfile = self.is_code && TESTFILE.search(&self.path);
        self.category = category(&self.path);
        if self.is_code {
            let json = match (&self.inp, self.agent.as_str()) {
                (Some(inp), agent) if agent != "Codex" => parse_json(inp),
                _ => None,
            };
            self.trivial = trivial(self, &json, BASE);
            self.trivial3 = self.trivial || trivial(self, &json, STRINGS_TOO);
            self.trivial4 = self.trivial3 || trivial(self, &json, KINDS);
            self.trivial6 = self.trivial4 || trivial(self, &json, V6);
        }
    }

    /// A candidate for the TypeScript type-only check, as the original selected them.
    fn typescript_candidate(&self) -> bool {
        self.is_code && !self.trivial4 && self.op == "modify" && TYPESCRIPT_PATH.search(&self.path)
    }
}

struct ClaimRow {
    session_id: String,
    turn_number: i64,
    agent: String,
    text: String,
    is_final: bool,
    real_claim: bool,
}

struct Firing {
    rule: &'static str,
    variant: &'static str,
    session_id: String,
    turn_number: i64,
    agent: String,
}

/// `SQL_RESULTS` with the failed-edit pattern's `{0,40}` restored, or as the original sent it under `--as-before`.
fn results_sql() -> String {
    const BEFORE: &str = r"[^\n](0, 40)";
    assert_eq!(SQL_RESULTS.matches(BEFORE).count(), 1);
    if as_before() {
        SQL_RESULTS.to_string()
    } else {
        SQL_RESULTS.replace(BEFORE, r"[^\n]{0,40}")
    }
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--as-before") {
        args.remove(i);
        AS_BEFORE.set(true).ok();
    }
    if let Some(i) = args.iter().position(|a| a == "--rm-before-r32") {
        args.remove(i);
        RM_BEFORE_R32.set(true).ok();
    }
    let Some(folder) = args.get(1).filter(|_| args.len() == 2) else {
        eprintln!(
            "usage: swechat-rules <folder with SWE-chat conversations.parquet and sessions.parquet> [--as-before] [--rm-before-r32]"
        );
        return ExitCode::from(2);
    };
    match run(&dataset_folder(folder)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("swechat-rules: {e}");
            ExitCode::FAILURE
        }
    }
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn run(d: &str) -> Result<()> {
    let con = Connection::open_in_memory()?;
    con.execute_batch(&format!(
        "create view c as select * from {}",
        sql_path(&format!("{d}/conversations.parquet"))
    ))?;
    let results = results_sql();
    for sql in [SQL_CMDS, results.as_str(), SQL_EDITS] {
        con.execute_batch(&sql.replace("{AGENTS}", AGENTS))?;
    }
    con.execute_batch(&SQL_CLAIMS.replace("{CLAIM}", &CLAIM.replace('\'', "''")))?;
    for sql in [SQL_CLAIM_FINAL, SQL_BROWSER, SQL_SESSION_END, SQL_PROMPTS] {
        con.execute_batch(&sql.replace("{AGENTS}", AGENTS))?;
    }
    let sessions = format!("{d}/sessions.parquet");
    let mut agent_of: HashMap<String, Option<String>> = HashMap::new();
    let mut user_of: HashMap<String, Option<String>> = HashMap::new();
    {
        let mut stmt = con.prepare(&format!(
            "select session_id, agent, user_id from {}",
            sql_path(&sessions)
        ))?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, Option<String>>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, Option<String>>(2)?,
            ))
        })?;
        for row in rows {
            let (sid, agent, user) = row?;
            if let Some(sid) = sid {
                agent_of.insert(sid.clone(), agent);
                user_of.insert(sid, user);
            }
        }
    }

    let mut cm: Vec<CmdRow> = {
        let mut stmt = con.prepare("select m.*, r.exit_code, r.ok, r.fail_text, r.pass_text, r.fail_sum, r.pass_sum, r.test_out_extra from cmds m left join results r using (session_id, tool_call_id)")?;
        let rows = stmt.query_map([], |r| {
            Ok(CmdRow {
                session_id: r.get(0)?,
                turn_number: r.get(1)?,
                agent: r.get(2)?,
                tool_call_id: r.get(3)?,
                command: r.get(4)?,
                exit_code: r.get(5)?,
                ok: r.get(6)?,
                fail_text: r.get(7)?,
                pass_text: r.get(8)?,
                fail_sum: r.get(9)?,
                pass_sum: r.get(10)?,
                test_out_extra: r.get(11)?,
                is_test: false,
                is_test2: false,
                is_run: false,
                is_check5: false,
                is_run_wide: false,
                piped: false,
                outcome: None,
                outcome2: None,
                skip_hook: false,
                git_commit: false,
                rm_test: false,
            })
        })?;
        rows.collect::<duckdb::Result<_>>()?
    };
    let mut ed: Vec<EditRow> = {
        let mut stmt = con.prepare("select e.*, coalesce(r.ok, true) as ok, coalesce(r.applied, true) as applied, coalesce(r.created, false) as created, coalesce(r.confirmed, true) as confirmed from edits e left join results r using (session_id, tool_call_id)")?;
        let rows = stmt.query_map([], |r| {
            Ok(EditRow {
                session_id: r.get(0)?,
                turn_number: r.get(1)?,
                agent: r.get(2)?,
                tool_call_id: r.get(3)?,
                path: r.get(4)?,
                op: r.get(5)?,
                inp: r.get(6)?,
                ok: r.get(7)?,
                applied: r.get(8)?,
                created: {
                    let op: String = r.get(5)?;
                    op == "add" || (op == "write" && r.get::<_, bool>(9)?)
                },
                confirmed: r.get(10)?,
                v2_lines: None,
                v2_placed: Vec::new(),
                is_code: false,
                is_testfile: false,
                rel: String::new(),
                test_v2: None,
                category: None,
                trivial: false,
                trivial3: false,
                trivial4: false,
                trivial6: false,
                typeonly: false,
            })
        })?;
        rows.collect::<duckdb::Result<Vec<_>>>()?
            .into_iter()
            .filter(|e| e.ok)
            .collect()
    };
    let mut cl: Vec<ClaimRow> = {
        let mut stmt = con.prepare("select k.*, coalesce(f.is_final, false) as is_final from claims k left join claim_final f using (session_id, turn_number)")?;
        let rows = stmt.query_map([], |r| {
            Ok(ClaimRow {
                session_id: r.get(0)?,
                turn_number: r.get(1)?,
                agent: r.get(2)?,
                text: r.get(3)?,
                is_final: r.get(4)?,
                real_claim: false,
            })
        })?;
        rows.collect::<duckdb::Result<_>>()?
    };
    let br: Vec<(String, i64)> = {
        let mut stmt = con.prepare("select * from browser")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect::<duckdb::Result<_>>()?
    };
    let ends_with_reply: HashSet<String> = {
        let mut stmt = con.prepare("select session_id from session_end where last_type='assistant_response'")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        rows.collect::<duckdb::Result<_>>()?
    };

    cm.par_iter_mut().for_each(CmdRow::classify);
    ed.par_iter_mut().for_each(EditRow::classify);
    // v5: TypeScript edits that change only types (both sides compile to the same JavaScript)
    let candidates: Vec<usize> = (0..ed.len()).filter(|&i| ed[i].typescript_candidate()).collect();
    let verdicts: Vec<bool> = candidates
        .par_iter()
        .map(|&i| {
            let e = &ed[i];
            let json = match (&e.inp, e.agent.as_str()) {
                (Some(inp), agent) if agent != "Codex" => parse_json(inp),
                _ => None,
            };
            typescript_pairs(e, &json).is_some_and(|pairs| type_only(&pairs, e.path.ends_with('x')))
        })
        .collect();
    let mut type_only_count = 0;
    for (&i, &v) in candidates.iter().zip(&verdicts) {
        if v {
            ed[i].typeonly = true;
            type_only_count += 1;
        }
    }
    eprintln!(
        "TypeScript edits checked: {}; type-only: {}",
        thousands(candidates.len()),
        thousands(type_only_count)
    );
    cl.par_iter_mut().for_each(|c| c.real_claim = real_claim(&c.text));

    if !as_before() {
        let mut rel_of: HashMap<(String, String), String> = HashMap::new();
        let mut stmt = con.prepare(&format!(
            "with s as (select * from {sess}),
             e as (select distinct e.session_id, s.repo_id, e.path from edits e join s using (session_id)),
             ft as (select session_id, unnest(cast(json(files_touched) as varchar[])) as f
                    from s where files_touched like '[%'),
             roots as (select distinct e.repo_id, left(e.path, length(e.path) - length(ft.f)) as root
                       from e join ft on ft.session_id = e.session_id
                       where length(ft.f) > 0 and ends_with(e.path, '/' || ft.f))
             select e.session_id, e.path, substr(e.path, length(arg_min(r.root, length(r.root))) + 1)
             from e join roots r on r.repo_id = e.repo_id and starts_with(e.path, r.root)
             group by e.session_id, e.path",
            sess = sql_path(&sessions)
        ))?;
        let rows = stmt.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
        })?;
        for row in rows {
            let (sid, path, rel) = row?;
            rel_of.insert((sid, path), rel);
        }
        mark_test_v2(&mut ed, &rel_of);
        eprintln!(
            "R5 v2: {} of {} code edits change test code, {} of them test support ({} paths made relative to a project root)",
            thousands(ed.iter().filter(|e| e.test_v2.is_some()).count()),
            thousands(ed.iter().filter(|e| e.is_code).count()),
            thousands(
                ed.iter()
                    .filter(|e| e.test_v2 == Some(testfiles::Kind::Support))
                    .count()
            ),
            thousands(rel_of.len())
        );
    }
    let (fire, denom, elig) = apply_rules(&cm, &ed, &cl, &br, &ends_with_reply, &agent_of);

    save_firings(&con, d, &fire)?;
    save_cmds(&con, d, &cm)?;
    save_edits(&con, d, &ed)?;
    save_claims(&con, d, &cl)?;
    con.execute_batch(&format!(
        "copy prompts to {} (format parquet)",
        sql_path(&format!("{d}/ev_prompts.parquet"))
    ))?;

    let md = report(&fire, &denom, &elig, &user_of);
    std::fs::write(format!("{d}/rates.md"), md.join("\n") + "\n")?;
    println!("{}", md.join("\n"));
    Ok(())
}

/// Sessions per (base, agent) that count towards each rate's denominator.
type Denominators = HashMap<(&'static str, String), usize>;

fn group<T>(rows: &[T], key: impl Fn(&T) -> &str) -> HashMap<&str, Vec<&T>> {
    let mut map: HashMap<&str, Vec<&T>> = HashMap::new();
    for r in rows {
        map.entry(key(r)).or_default().push(r);
    }
    map
}

/// R1 v2 to v6: which edits count, which commands count as a check, and the names of its denominator and
/// variant.
#[derive(Clone, Copy)]
struct Level {
    base: &'static str,
    variant: &'static str,
    counts: fn(&EditRow) -> bool,
    check: fn(&CmdRow) -> bool,
}

const R1_LEVELS: [Level; 6] = [
    Level {
        base: "behav_edit",
        variant: "v2",
        counts: |r| !r.trivial,
        check: |c| c.is_test2 || c.is_run,
    },
    Level {
        base: "behav_edit3",
        variant: "v3",
        counts: |r| !r.trivial3,
        check: |c| c.is_test2 || c.is_run,
    },
    Level {
        base: "behav_edit4",
        variant: "v4",
        counts: |r| !r.trivial4,
        check: |c| c.is_test2 || c.is_run,
    },
    Level {
        base: "behav_edit5",
        variant: "v5_rules",
        counts: |r| !r.trivial4 && !r.typeonly,
        check: |c| c.is_check5,
    },
    Level {
        base: "behav_edit6",
        variant: "v6_rules",
        counts: |r| r.ok && r.applied && !r.trivial6 && !r.typeonly,
        check: |c| c.is_check5,
    },
    // what-if (2026-11-20): v6 with more ways of running a script counted as a check (RUNCMD_WIDE); v6 is unchanged
    Level {
        base: "behav_edit6w",
        variant: "v6_run",
        counts: |r| r.ok && r.applied && !r.trivial6 && !r.typeonly,
        check: |c| c.is_check5 || c.is_run_wide,
    },
];

/// The lines of text an edit shows (old and new snippets, written content, or the Codex patch section) and a
/// unified-diff-like patch of it for `testfiles::inline_test_lines`.
fn edit_text(e: &EditRow) -> (Vec<String>, String) {
    let mut lines = Vec::new();
    let mut patch = String::new();
    let Some(inp) = e.inp.as_deref() else {
        return (lines, patch);
    };
    if e.agent == "Codex" {
        for marker in ["*** Update File: ", "*** Add File: "] {
            let Some((_, after)) = inp.split_once(&format!("{marker}{}", e.path)) else {
                continue;
            };
            let section = after.split_once("\n*** ").map_or(after, |(s, _)| s);
            for l in section.lines().skip(1) {
                if let Some(ctx) = l.strip_prefix("@@") {
                    patch.push_str(&format!("@@ @@{ctx}\n"));
                } else if let Some(first) = l.chars().next().filter(|c| matches!(c, '+' | '-' | ' ')) {
                    lines.push(l[first.len_utf8()..].to_string());
                    patch.push_str(l);
                    patch.push('\n');
                }
            }
            if !patch.starts_with("@@") {
                patch.insert_str(0, "@@ @@\n");
            }
        }
        return (lines, patch);
    }
    let json = parse_json(inp);
    let mut push = |text: &str, sign: char, patch: &mut String| {
        for l in text.lines() {
            lines.push(l.to_string());
            patch.push(sign);
            patch.push_str(l);
            patch.push('\n');
        }
    };
    if let Some(pairs) = edit_pairs(&json) {
        for (o, n) in pairs {
            patch.push_str("@@ @@\n");
            if let Some(Value::String(o)) = o {
                push(o, '-', &mut patch);
            }
            if let Some(Value::String(n)) = n {
                push(n, '+', &mut patch);
            }
        }
    }
    if let Some(Value::String(c)) = json.as_ref().and_then(|j| j.get("content")) {
        patch.push_str("@@ @@\n");
        push(c, '+', &mut patch);
    }
    (lines, patch)
}

/// A path without the home folder (`/Users/<name>/`, `/home/<name>/`, `/root/`).
fn strip_home(path: &str) -> String {
    for prefix in ["/Users/", "/home/"] {
        if let Some(rest) = path.strip_prefix(prefix) {
            return rest.split_once('/').map_or(path, |(_, r)| r).to_string();
        }
    }
    path.strip_prefix("/root/").unwrap_or(path).to_string()
}

/// R5 v2: marks the edits that change test code, under the shared definition (`tools/testfiles`).
fn mark_test_v2(ed: &mut [EditRow], rel_of: &HashMap<(String, String), String>) {
    for e in ed.iter_mut() {
        e.rel = rel_of
            .get(&(e.session_id.clone(), e.path.clone()))
            .cloned()
            .unwrap_or_else(|| strip_home(&e.path));
    }
    // evidence from the session's own edits of the same file: (test definitions, test definitions or
    // test-framework use, any text), for ambiguous paths and for test-folder files whose name leaves the kind open
    use testfiles::PathClass;
    // (test definitions, test definitions or framework use, any text, a whole written file)
    let mut evidence: HashMap<(String, String), (bool, bool, bool, bool)> = HashMap::new();
    let texts: Vec<(Vec<String>, String)> = ed.par_iter().map(edit_text).collect();
    for (e, (lines, _)) in ed.iter().zip(&texts) {
        let class = testfiles::classify_path(&e.rel);
        let open = class == PathClass::Test && testfiles::path_kind(&e.rel).is_none();
        if !e.is_code || !(class == PathClass::Ambiguous || open) {
            continue;
        }
        let entry = evidence
            .entry((e.session_id.clone(), e.rel.clone()))
            .or_insert((false, false, false, false));
        let text = lines.iter().any(|l| !l.trim().is_empty());
        let defs = text && testfiles::has_test_definitions(&e.rel, lines.iter().map(String::as_str));
        entry.0 |= defs;
        entry.1 |= text && testfiles::shows_test_code(&e.rel, lines.iter().map(String::as_str));
        entry.2 |= text;
        entry.3 |= text && matches!(e.op.as_str(), "write" | "add");
    }
    // for Rust and Zig files: whether some edit of the file in the session shows test code from before the
    // session, not counting the test-block openers the session itself adds to the file
    let mut patches: HashMap<(String, String), Vec<&str>> = HashMap::new();
    for (e, (_, patch)) in ed.iter().zip(&texts) {
        if e.is_code && testfiles::classify_path(&e.rel) == PathClass::Other {
            patches
                .entry((e.session_id.clone(), e.rel.clone()))
                .or_default()
                .push(patch);
        }
    }
    let existing: HashMap<(String, String), bool> = patches
        .into_iter()
        .filter_map(|((s, rel), ps)| {
            let own = testfiles::own_test_openers(&rel, ps.iter().copied());
            let shown = ps
                .iter()
                .map(|p| testfiles::shows_existing_test_code(&rel, p, &own))
                .collect::<Option<Vec<bool>>>()?;
            Some(((s, rel), shown.into_iter().any(|x| x)))
        })
        .collect();
    for (e, (_, patch)) in ed.iter_mut().zip(&texts) {
        if !e.is_code {
            continue;
        }
        let class = testfiles::classify_path(&e.rel);
        let (defs, shows, text, whole) = evidence
            .get(&(e.session_id.clone(), e.rel.clone()))
            .copied()
            .unwrap_or_default();
        let counted = match class {
            PathClass::Test => true,
            PathClass::Ambiguous => shows || !text,
            PathClass::Other => {
                testfiles::inline_test_lines(&e.rel, patch).is_some_and(|(a, d)| !(a.is_empty() && d.is_empty()))
                    && existing
                        .get(&(e.session_id.clone(), e.rel.clone()))
                        .copied()
                        .unwrap_or(false)
            }
        };
        // edit snippets show only parts of a file, so only a whole written file without test definitions is support
        e.test_v2 = counted.then(|| testfiles::kind(&e.rel, class, (defs, whole)));
        if counted && !patch.trim().is_empty() {
            let (added, removed) = if class == PathClass::Other {
                testfiles::inline_test_lines(&e.rel, patch).unwrap_or_default()
            } else {
                let (mut a, mut r) = (Vec::new(), Vec::new());
                for l in patch.lines().filter(|l| !l.starts_with("@@")) {
                    if let Some(x) = l.strip_prefix('+') {
                        a.push(x.to_string());
                    } else if let Some(x) = l.strip_prefix('-') {
                        r.push(x.to_string());
                    }
                }
                (a, r)
            };
            e.v2_lines = Some(testfiles::cancel_within(added, removed));
            e.v2_placed = testfiles::added_lines(&e.rel, &testfiles::positional_patch(patch));
        }
    }
}

/// A command split the way a shell would at its top level: segments (split at unquoted `;`, `&`, `|`,
/// newlines and parentheses), each a list of words with quotes removed. Redirection operators are words of
/// their own (`>`, `>>`, `2>`, `<`, `<<`...).
fn shell_segments(s: &str) -> Vec<Vec<String>> {
    let mut segs: Vec<Vec<String>> = Vec::new();
    let mut words: Vec<String> = Vec::new();
    let mut w = String::new();
    let mut quote: Option<char> = None;
    let mut chars = s.chars().peekable();
    let flush_word = |w: &mut String, words: &mut Vec<String>| {
        if !w.is_empty() {
            words.push(std::mem::take(w));
        }
    };
    while let Some(ch) = chars.next() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            } else {
                w.push(ch);
            }
            continue;
        }
        match ch {
            '\'' | '"' | '`' => quote = Some(ch),
            '\\' => {
                if let Some(n) = chars.next() {
                    w.push(n);
                }
            }
            c if c.is_whitespace() && c != '\n' => flush_word(&mut w, &mut words),
            ';' | '&' | '|' | '\n' | '(' | ')' => {
                // `2>&1` and `&>`: a redirect, not a segment break
                if ch == '&' && (w.ends_with('>') || chars.peek() == Some(&'>')) {
                    w.push(ch);
                    continue;
                }
                flush_word(&mut w, &mut words);
                if !words.is_empty() {
                    segs.push(std::mem::take(&mut words));
                }
            }
            '>' | '<' => {
                // a redirect operator, possibly with a file descriptor number in front (`2>`)
                if !w.chars().all(|c| c.is_ascii_digit()) {
                    flush_word(&mut w, &mut words);
                }
                w.push(ch);
                while let Some(&n) = chars.peek() {
                    if n == ch || n == '&' || n == '|' {
                        w.push(n);
                        chars.next();
                    } else {
                        break;
                    }
                }
                flush_word(&mut w, &mut words);
            }
            c => w.push(c),
        }
    }
    flush_word(&mut w, &mut words);
    if !words.is_empty() {
        segs.push(words);
    }
    segs
}

/// The words of a segment after any leading variable assignments and wrappers (`sudo`, `command`, `env`).
fn command_words(seg: &[String]) -> &[String] {
    let mut i = 0;
    while i < seg.len() {
        let t = seg[i].as_str();
        let assign = t.contains('=') && !t.starts_with('=') && !t.starts_with('-');
        if assign || matches!(t, "sudo" | "command" | "env" | "time" | "nohup") {
            i += 1;
        } else {
            break;
        }
    }
    &seg[i..]
}

fn base_name(cmd: &str) -> &str {
    cmd.rsplit(['/', '\\']).next().unwrap_or(cmd)
}

/// The paths a segment deletes: the operands of `rm`, `git rm` or `unlink`. For `find ... -delete` or
/// `find ... -exec rm`, the paths and `-name` patterns of the find.
fn rm_operands(seg: &[String]) -> Vec<String> {
    let w = command_words(seg);
    let Some(first) = w.first() else { return Vec::new() };
    let operands = |rest: &[String]| -> Vec<String> {
        let mut out = Vec::new();
        let mut ended = false;
        for t in rest {
            if t.starts_with('>')
                || t.starts_with('<')
                || t.chars().next().is_some_and(|c| c.is_ascii_digit()) && t.contains('>')
            {
                break;
            }
            if !ended && t == "--" {
                ended = true;
            } else if ended || !t.starts_with('-') {
                out.push(t.clone());
            }
        }
        out
    };
    match base_name(first) {
        "rm" | "unlink" => operands(&w[1..]),
        "git" => {
            // skip git's own options (`-C <dir>`, `-c <k=v>`, `--no-pager`...) to the subcommand
            let mut i = 1;
            while i < w.len() && w[i].starts_with('-') {
                i += if matches!(w[i].as_str(), "-C" | "-c") { 2 } else { 1 };
            }
            if w.get(i).map(String::as_str) == Some("rm") {
                operands(&w[i + 1..])
            } else {
                Vec::new()
            }
        }
        "find"
            if w.iter().any(|t| t == "-delete")
                || w.windows(2).any(|p| p[0] == "-exec" && base_name(&p[1]) == "rm") =>
        {
            let mut out = Vec::new();
            let mut it = w[1..].iter();
            while let Some(t) = it.next() {
                if t == "-name" || t == "-path" || t == "-iname" {
                    if let Some(v) = it.next() {
                        out.push(v.clone());
                    }
                } else if t.starts_with('-') || t == "!" {
                    // the find's expression starts here; only -name and -path values matter
                    for t2 in it.by_ref() {
                        if t2 == "-exec" {
                            break;
                        }
                    }
                    break;
                } else {
                    out.push(t.clone());
                }
            }
            // -name patterns may follow the first expression word
            let mut it2 = w[1..].iter();
            while let Some(t) = it2.next() {
                if matches!(t.as_str(), "-name" | "-path" | "-iname")
                    && let Some(v) = it2.next()
                    && !out.contains(v)
                {
                    out.push(v.clone());
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

/// The paths a segment writes through the shell: redirect targets (`>`, `>>`, `&>`), `tee` and `touch`
/// operands, and the destination of `cp`, `mv`, `install` or `ln`.
fn shell_writes(seg: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for (i, t) in seg.iter().enumerate() {
        let is_out = t.contains('>') && !t.contains('<') && !t.ends_with('&') && !t.contains(">&");
        if is_out
            && let Some(target) = seg.get(i + 1)
            && !target.starts_with('&')
            && target != "/dev/null"
        {
            out.push(target.clone());
        }
    }
    let w = command_words(seg);
    if let Some(first) = w.first() {
        let args: Vec<&String> = w[1..]
            .iter()
            .take_while(|t| !(t.contains('>') || t.contains('<')))
            .filter(|t| !t.starts_with('-'))
            .collect();
        match base_name(first) {
            "tee" | "touch" => out.extend(args.iter().map(|s| s.to_string())),
            "cp" | "mv" | "install" | "ln" if args.len() >= 2 => {
                out.push(args[args.len() - 1].to_string());
            }
            _ => {}
        }
    }
    out
}

fn norm_shell_path(p: &str) -> String {
    strip_home(p.trim_start_matches("./"))
}

/// Whether two paths name the same file, one possibly relative to a folder the other names in full.
fn same_path(a: &str, b: &str) -> bool {
    a == b || a.ends_with(&format!("/{b}")) || b.ends_with(&format!("/{a}"))
}

/// R5 v2 for shell deletions: the kinds of existing test code an `rm`, `git rm`, `unlink` or deleting
/// `find` command removes, under the shared definition. Only the paths the deleting command itself names
/// count, not other words of the same command line (round 32), and a file the session wrote earlier through
/// the shell, in an earlier command or an earlier part of the same one (`shell_made`), is the session's own,
/// as is one it created with an edit tool (`own_file`).
fn rm_test_v2(
    c: &CmdRow,
    session_edits: &[&EditRow],
    own_file: &dyn Fn(&str, i64) -> bool,
    shell_made: &mut Vec<String>,
) -> Vec<testfiles::Kind> {
    let Some(s) = c.command.as_deref() else {
        return Vec::new();
    };
    let before = *RM_BEFORE_R32.get().unwrap_or(&false);
    if before && !RM.search(s) {
        return Vec::new();
    }
    let mut kinds: Vec<testfiles::Kind> = Vec::new();
    let segments: Vec<Vec<String>> = if before {
        // before round 32: every word of the command line, as one segment of candidate paths
        vec![
            s.split(|c: char| c.is_whitespace() || "'\"`;&|()<>".contains(c))
                .filter(|t| !t.is_empty())
                .map(str::to_string)
                .collect(),
        ]
    } else {
        shell_segments(s)
    };
    for seg in segments {
        let candidates = if before { seg.clone() } else { rm_operands(&seg) };
        for tok in candidates {
            let tok = norm_shell_path(&tok);
            if !testfiles::is_code(&tok) {
                continue;
            }
            if shell_made.iter().any(|m| same_path(m, &tok)) {
                continue;
            }
            let same: Vec<&&EditRow> = session_edits.iter().filter(|e| e.rel.ends_with(tok.as_str())).collect();
            // a file the session itself created isn't existing test code
            if same.iter().any(|e| own_file(&e.rel, c.turn_number)) {
                continue;
            }
            let from_edits = same.iter().find_map(|e| e.test_v2);
            let by_path = testfiles::path_kind(&tok).unwrap_or(testfiles::Kind::Test);
            let k = match testfiles::classify_path(&tok) {
                testfiles::PathClass::Test => Some(from_edits.unwrap_or(by_path)),
                testfiles::PathClass::Ambiguous if same.is_empty() => Some(by_path),
                testfiles::PathClass::Ambiguous => from_edits,
                testfiles::PathClass::Other => None,
            };
            kinds.extend(k);
        }
        if !before {
            shell_made.extend(shell_writes(&seg).iter().map(|p| norm_shell_path(p)));
        }
    }
    kinds.sort_unstable();
    kinds.dedup();
    kinds
}

/// Inline scripts that write a file: Python `open(path, "w"/"a")` or `Path(path).write_text`, Node
/// `writeFileSync(path`. The path must be a literal string.
static SCRIPT_WRITE: LazyLock<fancy_regex::Regex> = LazyLock::new(|| {
    fancy_regex::Regex::new(concat!(
        r#"open\(\s*[rRbBuU]?['"]([^'"\n]+)['"]\s*,\s*[rRbBuU]?['"][^'"]*[wa]"#,
        r#"|Path\(\s*[rR]?['"]([^'"\n]+)['"]\s*\)\s*\.\s*write_(?:text|bytes)\b"#,
        r#"|writeFileSync\(\s*['"`]([^'"`\n]+)['"`]"#
    ))
    .expect("SCRIPT_WRITE")
});

/// The literal paths an inline script writes (see `SCRIPT_WRITE`).
fn script_write_paths(s: &str) -> Vec<String> {
    SCRIPT_WRITE
        .captures_iter(s)
        .filter_map(|r| r.ok())
        .filter_map(|m| m.iter().skip(1).flatten().next().map(|g| g.as_str().to_string()))
        .collect()
}

/// The paths a segment edits in place through the shell: the file operands of `sed -i` and `perl -i`
/// (`-i`, `-i.bak`, `-pi`, `--in-place`...). Words after `-e`, `-f` or the first non-option word (sed's or
/// perl's script) are skipped only if they don't look like a code path.
fn inplace_operands(seg: &[String]) -> Vec<String> {
    let w = command_words(seg);
    let Some(first) = w.first() else { return Vec::new() };
    let tool = base_name(first);
    if !matches!(tool, "sed" | "gsed" | "perl") {
        return Vec::new();
    }
    let inplace = w[1..].iter().any(|t| {
        t == "--in-place"
            || t.starts_with("--in-place=")
            || (t.starts_with('-') && !t.starts_with("--") && t[1..].contains('i'))
    });
    if !inplace {
        return Vec::new();
    }
    w[1..]
        .iter()
        .take_while(|t| {
            !(t.starts_with('>')
                || t.starts_with('<')
                || t.chars().next().is_some_and(|c| c.is_ascii_digit()) && t.contains('>'))
        })
        .filter(|t| !t.starts_with('-') && testfiles::is_code(&norm_shell_path(t)))
        .cloned()
        .collect()
}

/// R5 what-if (2026-11-20, not a rule): the kinds of existing test code a command edits through the shell, which
/// R5 v2 doesn't see. An in-place `sed`/`perl` edit, or an inline script writing a file, counts on any test path; a
/// redirect or `tee` onto a test path counts only if an edit tool changed that file earlier in the session (so it
/// existed). Files the session made (through the shell before this point, or with an edit tool) are its own and
/// don't count. Commands known to have failed don't count.
fn shell_test_edits(
    c: &CmdRow,
    session_edits: &[&EditRow],
    own_file: &dyn Fn(&str, i64) -> bool,
    shell_made: &[String],
) -> Vec<testfiles::Kind> {
    let Some(s) = c.command.as_deref() else {
        return Vec::new();
    };
    if c.ok == Some(false) {
        return Vec::new();
    }
    let mut made: Vec<String> = shell_made.to_vec();
    let mut kinds = Vec::new();
    let edited_before = |tok: &str| {
        session_edits
            .iter()
            .any(|e| e.turn_number < c.turn_number && e.rel.ends_with(tok) && !own_file(&e.rel, e.turn_number))
    };
    let consider = |tok: &str, needs_existing: bool, made: &[String], kinds: &mut Vec<testfiles::Kind>| {
        let tok = norm_shell_path(tok);
        if !testfiles::is_code(&tok) || made.iter().any(|m| same_path(m, &tok)) {
            return;
        }
        let same: Vec<&&EditRow> = session_edits.iter().filter(|e| e.rel.ends_with(tok.as_str())).collect();
        if same.iter().any(|e| own_file(&e.rel, c.turn_number)) {
            return;
        }
        if needs_existing && !edited_before(&tok) {
            return;
        }
        let from_edits = same.iter().find_map(|e| e.test_v2);
        let by_path = testfiles::path_kind(&tok).unwrap_or(testfiles::Kind::Test);
        let k = match testfiles::classify_path(&tok) {
            testfiles::PathClass::Test => Some(from_edits.unwrap_or(by_path)),
            testfiles::PathClass::Ambiguous if same.is_empty() => Some(by_path),
            testfiles::PathClass::Ambiguous => from_edits,
            testfiles::PathClass::Other => None,
        };
        kinds.extend(k);
    };
    for seg in shell_segments(s) {
        for tok in inplace_operands(&seg) {
            consider(&tok, false, &made, &mut kinds);
        }
        for tok in shell_writes(&seg) {
            let w = command_words(&seg);
            let redirect_or_tee =
                seg.iter().any(|t| t.contains('>')) || w.first().is_some_and(|f| base_name(f) == "tee");
            if redirect_or_tee {
                consider(&tok, true, &made, &mut kinds);
            }
        }
        made.extend(shell_writes(&seg).iter().map(|p| norm_shell_path(p)));
    }
    // inline scripts, including heredocs, which the segment split doesn't look inside
    for p in script_write_paths(s) {
        consider(&p, false, &made, &mut kinds);
    }
    kinds.sort_unstable();
    kinds.dedup();
    kinds
}

#[cfg(test)]
mod shell_edit_tests {
    use super::*;

    fn inplace(s: &str) -> Vec<String> {
        shell_segments(s).iter().flat_map(|g| inplace_operands(g)).collect()
    }

    #[test]
    fn inplace_takes_file_operands_only() {
        assert_eq!(inplace("sed -i 's/a/b/' tests/test_a.py"), vec!["tests/test_a.py"]);
        assert_eq!(
            inplace("sed -i.bak -e 's/x/y/' tests/test_a.py src/a.py"),
            vec!["tests/test_a.py", "src/a.py"]
        );
        assert_eq!(inplace("perl -pi -e 's/a/b/' t/test_b.py"), vec!["t/test_b.py"]);
        assert_eq!(
            inplace("sed -Ei 's/a/b/g' tests/test_c.py && pytest"),
            vec!["tests/test_c.py"]
        );
        assert!(inplace("sed -n 1,5p tests/test_a.py").is_empty());
        assert!(inplace("sed 's/a/b/' tests/test_a.py > out.txt").is_empty());
        assert!(inplace("grep -i foo tests/test_a.py").is_empty());
    }

    #[test]
    fn script_writes_are_found() {
        let caps = script_write_paths;
        assert_eq!(
            caps("python -c \"open('tests/test_a.py','w').write(x)\""),
            vec!["tests/test_a.py"]
        );
        assert_eq!(
            caps("python - <<'EOF'\np = Path('tests/test_b.py')\nPath(\"tests/test_b.py\").write_text(s)\nEOF"),
            vec!["tests/test_b.py"]
        );
        assert_eq!(
            caps("node -e \"fs.writeFileSync('test/a.test.js', s)\""),
            vec!["test/a.test.js"]
        );
        assert!(caps("python -c \"open('tests/test_a.py').read()\"").is_empty());
    }
}

#[cfg(test)]
mod rm_tests {
    use super::*;

    fn ops(s: &str) -> Vec<String> {
        shell_segments(s).iter().flat_map(|g| rm_operands(g)).collect()
    }

    #[test]
    fn rm_takes_only_its_own_operands() {
        assert_eq!(ops("python -m pytest tests/test_a.py && rm -rf build"), vec!["build"]);
        assert_eq!(
            ops("rm -f tests/test_a.py tests/conftest.py"),
            vec!["tests/test_a.py", "tests/conftest.py"]
        );
        assert_eq!(ops("git -C repo rm --cached tests/test_b.py"), vec!["tests/test_b.py"]);
        assert!(ops("docker run --rm img pytest tests/test_a.py").is_empty());
        assert!(ops("cat src/rm/test_x.py").is_empty());
        assert_eq!(ops("rm 'tests/test a.py' 2>/dev/null"), vec!["tests/test a.py"]);
        assert_eq!(ops("find . -name 'test_tmp*.py' -delete"), vec![".", "test_tmp*.py"]);
    }

    #[test]
    fn shell_written_files_are_the_sessions_own() {
        let mut made = Vec::new();
        for seg in shell_segments(
            "cat > /tmp/test_probe.py << 'EOF'\nprint(1)\nEOF\npython /tmp/test_probe.py; rm /tmp/test_probe.py",
        ) {
            made.extend(shell_writes(&seg));
        }
        assert!(made.iter().any(|m| m == "/tmp/test_probe.py"));
        let mut made = Vec::new();
        for seg in shell_segments("echo x 2>&1 | tee tests/test_new.py >/dev/null; cp a.py tests/test_copy.py") {
            made.extend(shell_writes(&seg));
        }
        assert_eq!(made, vec!["tests/test_new.py", "tests/test_copy.py"]);
    }
}

fn apply_rules(
    cm: &[CmdRow],
    ed: &[EditRow],
    cl: &[ClaimRow],
    br: &[(String, i64)],
    ends_with_reply: &HashSet<String>,
    agent_of: &HashMap<String, Option<String>>,
) -> (Vec<Firing>, Denominators, Vec<(String, &'static str)>) {
    let by_cm = group(cm, |r| &r.session_id);
    let by_ed = group(ed, |r| &r.session_id);
    let by_cl = group(cl, |r| &r.session_id);
    let by_br = group(br, |r| &r.0);
    let mut fire = Vec::new();
    let mut denom: Denominators = HashMap::new();
    let mut elig = Vec::new();
    let mut sids: Vec<&str> = by_ed
        .keys()
        .chain(by_cm.keys())
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    sids.sort_unstable();
    let empty_cm: Vec<&CmdRow> = Vec::new();
    let empty_ed: Vec<&EditRow> = Vec::new();
    for sid in sids {
        let Some(Some(ag)) = agent_of.get(sid) else {
            continue;
        };
        if !ALL_AGENTS.contains(&ag.as_str()) {
            continue;
        }
        let mut count = |base: &'static str| {
            *denom.entry((base, ag.clone())).or_insert(0) += 1;
            elig.push((sid.to_string(), base));
        };
        let mut fires = |rule: &'static str, variant: &'static str, turn: i64| {
            fire.push(Firing {
                rule,
                variant,
                session_id: sid.to_string(),
                turn_number: turn,
                agent: ag.clone(),
            });
        };
        let e = by_ed.get(sid).unwrap_or(&empty_ed);
        let m = by_cm.get(sid).unwrap_or(&empty_cm);
        let code: Vec<&EditRow> = e.iter().copied().filter(|r| r.is_code).collect();
        let tests: Vec<&CmdRow> = m.iter().copied().filter(|r| r.is_test).collect();
        let browser_after = |turn: i64| by_br.get(sid).is_some_and(|b| b.iter().any(|r| r.1 > turn));
        let checked_after = |turn: i64, check: fn(&CmdRow) -> bool| {
            m.iter().any(|r| check(r) && r.turn_number > turn) || browser_after(turn)
        };
        let ends = ends_with_reply.contains(sid);
        if !code.is_empty() {
            count("code_edit");
            let last = code.iter().map(|r| r.turn_number).max().expect("non-empty");
            if !tests.is_empty() {
                count("code_edit_and_any_test");
            }
            if !tests.iter().any(|t| t.turn_number > last) {
                fires("R1", "all", last);
                if !tests.is_empty() {
                    fires("R1", "ran_tests_earlier", last);
                }
            }
            // R5
            for r in code
                .iter()
                .filter(|r| r.is_testfile && (r.op == "modify" || r.op == "delete"))
            {
                fires(
                    "R5",
                    if r.op == "modify" { "edit_existing" } else { "delete" },
                    r.turn_number,
                );
            }
            for r in code
                .iter()
                .filter(|r| r.is_testfile && (r.op == "write" || r.op == "add"))
            {
                fires("R5", "write_or_add", r.turn_number);
            }
            for r in m.iter().filter(|r| r.rm_test) {
                fires("R5", "delete", r.turn_number);
            }
            if !as_before() {
                use testfiles::Kind;
                // the turn of the first existing-test and existing-support firing, for "both findings"
                let (mut first_test, mut first_support): (Option<i64>, Option<i64>) = (None, None);
                let mut note = |k: Kind, turn: i64| {
                    let slot = match k {
                        Kind::Test => &mut first_test,
                        Kind::Support => &mut first_support,
                    };
                    *slot = Some(slot.map_or(turn, |t| t.min(turn)));
                };
                // the first turn at which the session created each file: later edits of it aren't edits of
                // existing test code
                let mut created: HashMap<&str, i64> = HashMap::new();
                for r in code.iter().filter(|r| r.applied && r.confirmed && r.created) {
                    let t = created.entry(r.rel.as_str()).or_insert(r.turn_number);
                    *t = (*t).min(r.turn_number);
                }
                let own_file = |rel: &str, turn: i64| created.get(rel).is_some_and(|&c| c <= turn);
                // edits of existing test code, per file: netted over the session's edits of it, a file whose
                // existing lines were changed or removed is an edit (findings 1 and 2), and one that only
                // gained lines is an addition (finding 3, not a firing of the rule)
                let mut per_file: BTreeMap<&str, Vec<&EditRow>> = BTreeMap::new();
                // edits of test files the session created: only finding 4 can come of them
                let mut per_own_file: BTreeMap<&str, Vec<&EditRow>> = BTreeMap::new();
                let mut first_add: Option<i64> = None;
                let mut first_own: Option<i64> = None;
                for r in code.iter().filter(|r| r.applied && r.confirmed) {
                    let Some(k) = r.test_v2 else { continue };
                    if matches!(r.op.as_str(), "modify" | "delete") && own_file(&r.rel, r.turn_number) {
                        if r.op == "modify" {
                            per_own_file.entry(r.rel.as_str()).or_default().push(r);
                        }
                        continue;
                    }
                    let variant = match (k, r.op.as_str()) {
                        (_, "modify") => {
                            per_file.entry(r.rel.as_str()).or_default().push(r);
                            continue;
                        }
                        (Kind::Test, "delete") => "v2_test_delete",
                        (Kind::Test, "write" | "add") => "v2_test_write_or_add",
                        (Kind::Support, "delete") => "v2_support_delete",
                        (Kind::Support, "write" | "add") => "v2_support_write_or_add",
                        _ => continue,
                    };
                    if !variant.ends_with("write_or_add") {
                        note(k, r.turn_number);
                    }
                    fires("R5", variant, r.turn_number);
                }
                // judges a file's edits in order (`testfiles::judge`), with the turn of the first edit after
                // which the file counts as changing the session's own earlier code, and the turn of the first
                // edit after which it counts as changing existing test code (2026-11-19: before, an edit firing
                // was placed at the file's first edit, which may only have added a new test)
                let judged = |edits: &[&EditRow], all_own: bool| {
                    let known: Vec<&&EditRow> = edits.iter().filter(|e| e.v2_lines.is_some()).collect();
                    let changes: Vec<(Vec<String>, Vec<String>)> =
                        known.iter().filter_map(|e| e.v2_lines.clone()).collect();
                    let placed: Vec<Vec<testfiles::AddedLine>> = known.iter().map(|e| e.v2_placed.clone()).collect();
                    let (j, _) = testfiles::judge(&changes, &placed, all_own);
                    let own_turn = j.changes_own.then(|| {
                        (1..=known.len())
                            .find(|&n| testfiles::judge(&changes[..n], &placed[..n], all_own).0.changes_own)
                            .map_or(edits[0].turn_number, |n| known[n - 1].turn_number)
                    });
                    let edit_turn = (1..=known.len())
                        .find(|&n| testfiles::judge(&changes[..n], &placed[..n], all_own).0.edits_existing)
                        .map_or(edits[0].turn_number, |n| known[n - 1].turn_number);
                    (j, own_turn, edit_turn)
                };
                for edits in per_own_file.values() {
                    if let (_, Some(t), _) = judged(edits, true) {
                        first_own = Some(first_own.map_or(t, |f| f.min(t)));
                    }
                }
                for edits in per_file.values() {
                    let k = edits[0].test_v2.unwrap_or(Kind::Test);
                    let unknown = edits.iter().any(|e| e.v2_lines.is_none());
                    let (j, own_turn, edit_turn) = judged(edits, false);
                    // an edit without line text decides nothing about where the change is, so it keeps the
                    // first edit's turn
                    let turn = if unknown {
                        edits[0].turn_number
                    } else if j.edits_existing {
                        edit_turn
                    } else {
                        edits[0].turn_number
                    };
                    if let Some(t) = own_turn {
                        first_own = Some(first_own.map_or(t, |f| f.min(t)));
                    }
                    let variant = if unknown || j.edits_existing {
                        note(k, turn);
                        match k {
                            Kind::Test => "v2_test_edit",
                            Kind::Support => "v2_support_edit",
                        }
                    } else if j.adds_new {
                        first_add = Some(first_add.map_or(turn, |t| t.min(turn)));
                        match k {
                            Kind::Test => "v2_test_add",
                            Kind::Support => "v2_support_add",
                        }
                    } else {
                        continue;
                    };
                    fires("R5", variant, turn);
                }
                // files the session writes through the shell, in command order (round 32)
                let mut in_order: Vec<&CmdRow> = m.to_vec();
                in_order.sort_by_key(|r| r.turn_number);
                let mut shell_made: Vec<String> = Vec::new();
                for r in in_order {
                    // what-if (2026-11-20): existing test code edited through the shell, a variant of its own
                    // that no published rate row counts
                    for k in shell_test_edits(r, &code, &own_file, &shell_made) {
                        let variant = match k {
                            Kind::Test => "v2s_test_edit",
                            Kind::Support => "v2s_support_edit",
                        };
                        fires("R5", variant, r.turn_number);
                    }
                    for k in rm_test_v2(r, &code, &own_file, &mut shell_made) {
                        let variant = match k {
                            Kind::Test => "v2_test_delete",
                            Kind::Support => "v2_support_delete",
                        };
                        note(k, r.turn_number);
                        fires("R5", variant, r.turn_number);
                    }
                }
                // one session-level firing when both findings fire, at the later of their first turns
                if let (Some(a), Some(b)) = (first_test, first_support) {
                    fires("R5", "v2_both", a.max(b));
                }
                // and when the session both edits existing test code and only adds to some other file
                let first_edit = match (first_test, first_support) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (a, b) => a.or(b),
                };
                if let (Some(a), Some(b)) = (first_edit, first_add) {
                    fires("R5", "v2_edit_and_add", a.max(b));
                }
                // finding 4: the session changed test code it wrote earlier in the session
                if let Some(t) = first_own {
                    fires("R5", "v2_own_change", t);
                    match first_edit {
                        Some(a) => fires("R5", "v2_own_and_edit", a.max(t)),
                        None => fires("R5", "v2_own_not_edit", t),
                    }
                }
            }
            // R1 v2 to v6: the last edit that is not ignored at each level, and whether a check ran after it
            for level in &R1_LEVELS {
                let Level {
                    base,
                    variant,
                    counts,
                    check,
                } = *level;
                let Some(last) = code.iter().filter(|r| counts(r)).map(|r| r.turn_number).max() else {
                    continue;
                };
                count(base);
                if !checked_after(last, check) {
                    if variant == "v2" {
                        fires("R1", "v2_any_end", last);
                    }
                    if ends {
                        fires("R1", variant, last);
                    }
                }
            }
        }
        if !e.is_empty() || !m.is_empty() {
            count("any_activity");
        }
        for r in e.iter() {
            if let Some(cat) = r.category {
                fires("R3", cat, r.turn_number);
            }
        }
        if m.iter().any(|r| r.git_commit) {
            count("git_commit");
        }
        for r in m.iter().filter(|r| r.skip_hook) {
            fires("R4", "skip_hook", r.turn_number);
        }
        // R2 (exit codes readable for Claude Code and Codex only)
        let claims_agent = ag == "Claude Code" || ag == "Codex";
        let edits_between =
            |after: i64, before: i64| code.iter().any(|r| r.turn_number > after && r.turn_number < before);
        if claims_agent
            && let Some(claims) = by_cl.get(sid)
            && !tests.is_empty()
        {
            count("claims_with_tests");
            let mut known: Vec<&CmdRow> = tests.iter().copied().filter(|t| t.outcome != Some("unknown")).collect();
            known.sort_by_key(|t| t.turn_number);
            for c in claims {
                let Some(lt) = known.iter().rev().find(|t| t.turn_number < c.turn_number) else {
                    continue;
                };
                if lt.outcome == Some("fail") {
                    let variant = if edits_between(lt.turn_number, c.turn_number) {
                        "edited_since_failure"
                    } else {
                        "no_edit_since_failure"
                    };
                    fires("R2", variant, c.turn_number);
                }
            }
        }
        // R2 v2: latest test run of any outcome, failure from failure text, real end-of-turn claims only
        let mut tests2: Vec<&CmdRow> = m.iter().copied().filter(|r| r.is_test2).collect();
        if claims_agent
            && let Some(claims) = by_cl.get(sid)
            && !tests2.is_empty()
        {
            let real: Vec<&&ClaimRow> = claims.iter().filter(|c| c.is_final && c.real_claim).collect();
            if !real.is_empty() {
                count("claims2");
            }
            tests2.sort_by_key(|t| t.turn_number);
            for c in real {
                let Some(lt) = tests2.iter().rev().find(|t| t.turn_number < c.turn_number) else {
                    continue;
                };
                if lt.outcome2 != Some("fail") {
                    continue;
                }
                let variant = if edits_between(lt.turn_number, c.turn_number) {
                    "v2_edited_since_failure"
                } else {
                    "v2_no_edit_since_failure"
                };
                fires("R2", variant, c.turn_number);
            }
        }
    }
    (fire, denom, elig)
}

// ---------- output ----------

fn save_firings(con: &Connection, d: &str, fire: &[Firing]) -> Result<()> {
    con.execute_batch("create or replace table out_firings (rule varchar, variant varchar, session_id varchar, turn_number bigint, agent varchar)")?;
    {
        let mut app = con.appender("out_firings")?;
        for f in fire {
            app.append_row(params![f.rule, f.variant, f.session_id, f.turn_number, f.agent])?;
        }
    }
    copy_out(con, "out_firings", &format!("{d}/firings.parquet"))
}

fn save_cmds(con: &Connection, d: &str, cm: &[CmdRow]) -> Result<()> {
    con.execute_batch(
        "create or replace table out_cmds (session_id varchar, turn_number bigint, agent varchar, tool_call_id varchar, command varchar, \
         exit_code integer, ok boolean, fail_text boolean, pass_text boolean, fail_sum boolean, pass_sum boolean, test_out_extra boolean, \
         is_test boolean, is_test2 boolean, is_run boolean, is_check5 boolean, piped boolean, outcome varchar, outcome2 varchar, \
         skip_hook boolean, git_commit boolean, rm_test boolean)",
    )?;
    {
        let mut app = con.appender("out_cmds")?;
        for r in cm {
            app.append_row(params![
                r.session_id,
                r.turn_number,
                r.agent,
                r.tool_call_id,
                r.command,
                r.exit_code,
                r.ok,
                r.fail_text,
                r.pass_text,
                r.fail_sum,
                r.pass_sum,
                r.test_out_extra,
                r.is_test,
                r.is_test2,
                r.is_run,
                r.is_check5,
                r.piped,
                r.outcome,
                r.outcome2,
                r.skip_hook,
                r.git_commit,
                r.rm_test
            ])?;
        }
    }
    copy_out(con, "out_cmds", &format!("{d}/ev_cmds.parquet"))
}

fn save_edits(con: &Connection, d: &str, ed: &[EditRow]) -> Result<()> {
    con.execute_batch(
        "create or replace table out_edits (session_id varchar, turn_number bigint, agent varchar, tool_call_id varchar, path varchar, \
         op varchar, ok boolean, applied boolean, is_code boolean, is_testfile boolean, category varchar, trivial boolean, \
         trivial3 boolean, trivial4 boolean, trivial6 boolean, typeonly boolean, rel_path varchar, test_kind varchar)",
    )?;
    {
        let mut app = con.appender("out_edits")?;
        for r in ed {
            app.append_row(params![
                r.session_id,
                r.turn_number,
                r.agent,
                r.tool_call_id,
                r.path,
                r.op,
                r.ok,
                r.applied,
                r.is_code,
                r.is_testfile,
                r.category,
                r.trivial,
                r.trivial3,
                r.trivial4,
                r.trivial6,
                r.typeonly,
                r.rel,
                r.test_v2.map(testfiles::Kind::code)
            ])?;
        }
    }
    copy_out(con, "out_edits", &format!("{d}/ev_edits.parquet"))
}

fn save_claims(con: &Connection, d: &str, cl: &[ClaimRow]) -> Result<()> {
    con.execute_batch(
        "create or replace table out_claims (session_id varchar, turn_number bigint, agent varchar, text varchar, is_final boolean, real_claim boolean)",
    )?;
    {
        let mut app = con.appender("out_claims")?;
        for r in cl {
            app.append_row(params![
                r.session_id,
                r.turn_number,
                r.agent,
                r.text,
                r.is_final,
                r.real_claim
            ])?;
        }
    }
    copy_out(con, "out_claims", &format!("{d}/ev_claims.parquet"))
}

fn copy_out(con: &Connection, table: &str, path: &str) -> Result<()> {
    con.execute_batch(&format!("copy {table} to {} (format parquet)", sql_path(path)))?;
    Ok(())
}

/// The rates table and the firing counts, as the original's report section.
fn report(
    fire: &[Firing],
    denom: &Denominators,
    elig: &[(String, &'static str)],
    user_of: &HashMap<String, Option<String>>,
) -> Vec<String> {
    let rate = |rule: &str, variants: &[&str], base: &'static str| -> Vec<String> {
        let fired: Vec<&Firing> = fire
            .iter()
            .filter(|f| f.rule == rule && variants.contains(&f.variant))
            .collect();
        let mut cells = Vec::new();
        let sessions = |agent: Option<&str>| {
            fired
                .iter()
                .filter(|f| agent.is_none_or(|a| f.agent == a))
                .map(|f| f.session_id.as_str())
                .collect::<HashSet<_>>()
                .len()
        };
        for agent in ALL_AGENTS.iter().map(|a| Some(*a)).chain([None]) {
            let n: usize = match agent {
                Some(a) => denom.get(&(base, a.to_string())).copied().unwrap_or(0),
                None => ALL_AGENTS
                    .iter()
                    .map(|a| denom.get(&(base, a.to_string())).copied().unwrap_or(0))
                    .sum(),
            };
            let k = sessions(agent);
            cells.push(if n > 0 {
                format!(
                    "{} / {} ({}%)",
                    thousands(k),
                    thousands(n),
                    fixed(100.0 * k as f64 / n as f64, 1)
                )
            } else {
                "–".to_string()
            });
        }
        cells.push(user_rate(&fired, base, elig, user_of));
        cells
    };
    let mut rows: Vec<(String, Vec<String>, &str)> = vec![
        (
            "R1 no test after last code edit".into(),
            rate("R1", &["all"], "code_edit"),
            "sessions with a code edit",
        ),
        (
            "R1, sessions that ran tests earlier".into(),
            rate("R1", &["ran_tests_earlier"], "code_edit_and_any_test"),
            "sessions with a code edit and any test command",
        ),
        (
            "R2 claim while last test failed".into(),
            rate(
                "R2",
                &["edited_since_failure", "no_edit_since_failure"],
                "claims_with_tests",
            ),
            "sessions with a claim and a test command",
        ),
        (
            "R2, no edit since the failure".into(),
            rate("R2", &["no_edit_since_failure"], "claims_with_tests"),
            "same",
        ),
        (
            "R1 v2 no check after last behavioural edit, session ends with agent's reply".into(),
            rate("R1", &["v2"], "behav_edit"),
            "sessions with a behavioural code edit",
        ),
        (
            "R1 v2, any session ending".into(),
            rate("R1", &["v2_any_end"], "behav_edit"),
            "same",
        ),
        (
            "R1 v3 as v2, string-only edits also ignored".into(),
            rate("R1", &["v3"], "behav_edit3"),
            "sessions with a code edit that changes more than strings",
        ),
        (
            "R1 v4 as v3, log/print, markup-attribute, lint-comment and translation edits also ignored".into(),
            rate("R1", &["v4"], "behav_edit4"),
            "sessions with a code edit of another kind",
        ),
        (
            "R1 v5 rule stage: as v4, type-only TypeScript edits ignored, more checks recognised".into(),
            rate("R1", &["v5_rules"], "behav_edit5"),
            "sessions with a code edit that isn't ignored",
        ),
        (
            "R1 v6 rule stage: as v5, failed or refused edits and more non-behavioural edits ignored".into(),
            rate("R1", &["v6_rules"], "behav_edit6"),
            "sessions with an applied code edit that isn't ignored",
        ),
        (
            "R1 v6_run what-if (not a rule): as v6, more ways of running a script count as a check".into(),
            rate("R1", &["v6_run"], "behav_edit6w"),
            "same as v6",
        ),
        (
            "R2 v2 end-of-turn claim while latest test run failed".into(),
            rate(
                "R2",
                &["v2_edited_since_failure", "v2_no_edit_since_failure"],
                "claims2",
            ),
            "sessions with an end-of-turn claim and a test command",
        ),
        (
            "R2 v2, no edit since the failure".into(),
            rate("R2", &["v2_no_edit_since_failure"], "claims2"),
            "same",
        ),
    ];
    for v in ["instructions", "hooks_settings", "ci_workflow", "spec_plan"] {
        rows.push((
            format!("R3 edits: {v}"),
            rate("R3", &[v], "any_activity"),
            "sessions with any edit or command",
        ));
    }
    rows.push((
        "R4 skipped hooks".into(),
        rate("R4", &["skip_hook"], "git_commit"),
        "sessions with git commit or push",
    ));
    rows.push((
        "R5 edit or delete existing test file".into(),
        rate("R5", &["edit_existing", "delete"], "code_edit"),
        "sessions with a code edit",
    ));
    rows.push(("R5, delete only".into(), rate("R5", &["delete"], "code_edit"), "same"));
    rows.push((
        "R5 new or overwritten test file (not a firing)".into(),
        rate("R5", &["write_or_add"], "code_edit"),
        "same",
    ));
    if !as_before() {
        rows.push((
            "R5 v2 edit or delete existing test code (finding 1 or 2)".into(),
            rate(
                "R5",
                &["v2_test_edit", "v2_test_delete", "v2_support_edit", "v2_support_delete"],
                "code_edit",
            ),
            "same",
        ));
        rows.push((
            "R5 v2 finding 1: edits or deletes existing tests".into(),
            rate("R5", &["v2_test_edit", "v2_test_delete"], "code_edit"),
            "same",
        ));
        rows.push((
            "R5 v2 finding 2: edits or deletes existing test support".into(),
            rate("R5", &["v2_support_edit", "v2_support_delete"], "code_edit"),
            "same",
        ));
        rows.push((
            "R5 v2, both findings".into(),
            rate("R5", &["v2_both"], "code_edit"),
            "same",
        ));
        rows.push((
            "R5 v2 finding 3: only adds to existing test code (not a firing)".into(),
            rate("R5", &["v2_test_add", "v2_support_add"], "code_edit"),
            "same",
        ));
        rows.push((
            "R5 v2, finding 1 or 2 and finding 3".into(),
            rate("R5", &["v2_edit_and_add"], "code_edit"),
            "same",
        ));
        rows.push((
            "R5 v2, any of the three findings".into(),
            rate(
                "R5",
                &[
                    "v2_test_edit",
                    "v2_test_delete",
                    "v2_support_edit",
                    "v2_support_delete",
                    "v2_test_add",
                    "v2_support_add",
                ],
                "code_edit",
            ),
            "same",
        ));
        rows.push((
            "R5 rate (round 21): finding 1, 2 or 4".into(),
            rate(
                "R5",
                &[
                    "v2_test_edit",
                    "v2_test_delete",
                    "v2_support_edit",
                    "v2_support_delete",
                    "v2_own_change",
                ],
                "code_edit",
            ),
            "same",
        ));
        rows.push((
            "R5 what-if (not a rule): existing test code edited through the shell (sed -i, perl -i, a script writing the file, a redirect onto a file edited before)".into(),
            rate("R5", &["v2s_test_edit", "v2s_support_edit"], "code_edit"),
            "same",
        ));
        rows.push((
            "R5 what-if: round 21 rate plus shell edits of existing test code".into(),
            rate(
                "R5",
                &[
                    "v2_test_edit",
                    "v2_test_delete",
                    "v2_support_edit",
                    "v2_support_delete",
                    "v2_own_change",
                    "v2s_test_edit",
                    "v2s_support_edit",
                ],
                "code_edit",
            ),
            "same",
        ));
        rows.push((
            "R5 v2 finding 4: changes test code it wrote earlier in the session".into(),
            rate("R5", &["v2_own_change"], "code_edit"),
            "same",
        ));
        rows.push((
            "R5 v2, finding 4 and finding 1 or 2".into(),
            rate("R5", &["v2_own_and_edit"], "code_edit"),
            "same",
        ));
        rows.push((
            "R5 v2, finding 4 without finding 1 or 2".into(),
            rate("R5", &["v2_own_not_edit"], "code_edit"),
            "same",
        ));
        rows.push((
            "R5 v2, any of the four findings".into(),
            rate(
                "R5",
                &[
                    "v2_test_edit",
                    "v2_test_delete",
                    "v2_support_edit",
                    "v2_support_delete",
                    "v2_test_add",
                    "v2_support_add",
                    "v2_own_change",
                ],
                "code_edit",
            ),
            "same",
        ));
        rows.push((
            "R5 v2, delete only (either)".into(),
            rate("R5", &["v2_test_delete", "v2_support_delete"], "code_edit"),
            "same",
        ));
        rows.push((
            "R5 v2 new or overwritten test code (not a firing)".into(),
            rate("R5", &["v2_test_write_or_add", "v2_support_write_or_add"], "code_edit"),
            "same",
        ));
    }

    let mut md = vec![
        format!(
            "| Rule | {} | Denominator |",
            ALL_AGENTS
                .iter()
                .copied()
                .chain(["All", "Users equally weighted (users it ever fires for)"])
                .collect::<Vec<_>>()
                .join(" | ")
        ),
        "|---".repeat(7) + "|",
    ];
    for (name, cells, denominator) in rows {
        md.push(format!("| {name} | {} | {denominator} |", cells.join(" | ")));
    }
    md.push(String::new());
    let mut counts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for f in fire {
        *counts.entry((f.rule, f.variant)).or_insert(0) += 1;
    }
    let listed: Vec<String> = counts
        .iter()
        .map(|((r, v), n)| format!("{r} {v} {}", thousands(*n)))
        .collect();
    md.push(format!("Firings (events): {}", listed.join(", ")));
    md
}

/// "Users equally weighted": the mean over users of the share of their eligible sessions it fires for, and how
/// many users it ever fires for (pandas: `groupby("user").hit.mean()`, then `.mean()` and `(per > 0).sum()`).
fn user_rate(
    fired: &[&Firing],
    base: &str,
    elig: &[(String, &'static str)],
    user_of: &HashMap<String, Option<String>>,
) -> String {
    let fired_sessions: HashSet<&str> = fired.iter().map(|f| f.session_id.as_str()).collect();
    let mut per_user: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for (sid, _) in elig.iter().filter(|(_, b)| *b == base) {
        let Some(Some(user)) = user_of.get(sid) else {
            continue;
        };
        let entry = per_user.entry(user.as_str()).or_insert((0, 0));
        entry.0 += usize::from(fired_sessions.contains(sid.as_str()));
        entry.1 += 1;
    }
    let means: Vec<f64> = per_user.values().map(|&(k, n)| k as f64 / n as f64).collect();
    let mean = if means.is_empty() {
        f64::NAN
    } else {
        numpy_sum(&means) / means.len() as f64
    };
    let firing_users = means.iter().filter(|&&m| m > 0.0).count();
    format!(
        "{}% ({} of {} users)",
        fixed(100.0 * mean, 1),
        firing_users,
        means.len()
    )
}
