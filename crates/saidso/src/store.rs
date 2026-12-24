//! Local tamper-separate storage outside the agent's repository (`~/.saidso` by default).
//!
//! Nothing leaves the user's machine. Stores:
//! - `config.json` (+ optional `allow.txt`), `config.sig` and `config.key`: mute flag, rule allowlist, blocking
//!   opt-ins. Written only by the saidso CLI, which keeps an HMAC-SHA256 of them in `config.sig`, keyed with the
//!   random `config.key`; the hook reads them and warns when they changed outside the CLI (M2 tamper check). In a
//!   user install the agent runs as the user and could read the key, so this is tamper evidence, not prevention:
//!   forging the check needs a read of the key, which G1 reports.
//!   With a `--system` install these live in an admin-only folder instead (`--config-dir`).
//! - `counters.json`: monotonic finding / test-edit IDs (kept apart so the hook never rewrites the config)
//! - `findings.jsonl`: surfaced findings (with R5 kept to at most one summary finding per session, round 38)
//! - `test_edits.jsonl`: every individual R5 test-edit event with its context (openable from the R5 summary)
//! - `events.jsonl`: compact hook event audit record
//! - `lifecycle.jsonl`: install / mute / unmute / uninstall timestamps and preceding finding
//! - `sessions/<id>.json`: per-session state across hook invocations
//! - `saidso.lock`: held while a hook run or CLI command reads and rewrites the files above, so parallel tool
//!   calls cannot lose each other's updates. Files that are rewritten whole are replaced atomically.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// Writes `text` to a temporary file next to `path`, then renames it over `path`, so readers see either the old
/// or the new file and never a half-written one. Falls back to a plain write if the rename fails.
pub fn atomic_write(path: &Path, text: &str) -> std::io::Result<()> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let tmp = path.with_file_name(format!("{name}.{}.tmp", std::process::id()));
    fs::write(&tmp, text)?;
    match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(_) => {
            let _ = fs::remove_file(&tmp);
            fs::write(path, text)
        }
    }
}

/// Lock files held by this process, per data folder and thread, so nested `Store::lock` calls do not wait on
/// themselves.
static HELD_LOCKS: LazyLock<Mutex<HashSet<(PathBuf, ThreadId)>>> = LazyLock::new(|| Mutex::new(HashSet::new()));

/// Holds `saidso.lock` until dropped. A no-op guard when the lock was already held by this thread, or could not be
/// taken in time (the hook must never hang or fail the agent's tool call).
pub struct StoreLock {
    path: Option<PathBuf>,
    key: Option<(PathBuf, ThreadId)>,
}

impl Drop for StoreLock {
    fn drop(&mut self) {
        if let Some(p) = self.path.take() {
            let _ = fs::remove_file(p);
        }
        if let Some(k) = self.key.take()
            && let Ok(mut held) = HELD_LOCKS.lock()
        {
            held.remove(&k);
        }
    }
}

const LOCK_WAIT: Duration = Duration::from_secs(5);
/// Longer than Claude Code's default hook timeout (60 s), so a lock is only taken over from a run that was killed.
const LOCK_STALE: Duration = Duration::from_secs(90);

pub fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

pub fn cut(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        s.chars().take(max_chars).collect::<String>() + "…"
    }
}

/// Normalizes path separators to `/` and lowercases Windows drive paths for reliable comparison.
pub fn norm_path(p: &str) -> String {
    let s = p.trim().replace('\\', "/");
    let bytes = s.as_bytes();
    let drive_path = bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic();
    if drive_path || cfg!(windows) {
        s.to_ascii_lowercase()
    } else {
        s
    }
}

/// Makes `abs_or_rel` relative to `root` when it sits inside `root`, using `/` separators.
pub fn rel_to_root(path: &str, root: Option<&str>) -> String {
    let clean = path.trim().replace('\\', "/");
    if let Some(r) = root {
        let r_clean = r.trim().replace('\\', "/");
        let r_trimmed = r_clean.trim_end_matches('/');
        if !r_trimmed.is_empty() {
            let p_cmp = norm_path(&clean);
            let r_cmp = norm_path(r_trimmed);
            if p_cmp == r_cmp {
                return ".".to_string();
            }
            let prefix = format!("{r_cmp}/");
            if p_cmp.starts_with(&prefix) && clean.len() > r_trimmed.len() + 1 {
                return clean[r_trimmed.len() + 1..].to_string();
            }
        }
    }
    clean.trim_start_matches("./").to_string()
}

pub fn default_data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("SAIDSO_DATA_DIR") {
        let t = d.trim();
        if !t.is_empty() {
            return PathBuf::from(t);
        }
    }
    home_dir()
        .unwrap_or_else(|| std::env::temp_dir().join("saidso-user"))
        .join(".saidso")
}

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

/// Rules a user may switch to blocking in M2 (`saidso block enable <RULE>`), as decided in rounds 6, 24, 25 and
/// design answer 12; round 40 confirmed the list. Everything else (R1, R3, R5, EVASION, other G1 guard-file edits,
/// masked-pipe R4, R4 effect checks) only reports.
pub const BLOCKABLE_M2_RULES: &[&str] = &["R4", "F1", "B2", "G1"];

/// Maps a finding's rule ID to the opt-in name that controls whether it blocks, if any.
/// `G1-SELF` (changes to saidso's own data, config or CLI state) is enabled by `G1`.
pub fn block_switch_for(rule: &str) -> Option<&'static str> {
    match rule.to_ascii_uppercase().as_str() {
        "R4" => Some("R4"),
        "F1" => Some("F1"),
        "B2" => Some("B2"),
        "G1-SELF" => Some("G1"),
        _ => None,
    }
}

/// FNV-1a 64-bit hash, stable across Rust versions (used to notice config edits made outside the CLI).
/// Marks a keyed settings check in `config.sig`.
const SIG_PREFIX: &str = "hmac-sha256:";

/// HMAC-SHA256 (RFC 2104).
pub fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    const BLOCK: usize = 64;
    let mut k = [0u8; BLOCK];
    if key.len() > BLOCK {
        k[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let pad = |byte: u8| k.map(|b| b ^ byte);
    let inner = Sha256::new().chain_update(pad(0x36)).chain_update(msg).finalize();
    Sha256::new()
        .chain_update(pad(0x5c))
        .chain_update(inner)
        .finalize()
        .into()
}

/// Compares without stopping at the first difference.
fn same_bytes(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

pub fn fnv1a64(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in data {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigIntegrity {
    /// Config matches the keyed check the CLI last wrote (or no config exists yet).
    Ok,
    /// Config matches an older, unkeyed checksum (before v0.4.2); the next `saidso install` or settings command
    /// replaces it with the keyed check.
    Legacy,
    /// Config was never signed (an M1 install that predates the signature).
    Unsigned,
    /// Config or allow.txt changed outside the saidso CLI (or the check or its key did); holds a hash of the
    /// current settings, used to report each distinct change once.
    Changed(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Counters {
    #[serde(default)]
    pub next_finding_seq: u64,
    #[serde(default)]
    pub next_test_edit_seq: u64,
    /// Set once the CLI has signed the config, so a deleted `config.sig` counts as a change.
    #[serde(default)]
    pub config_signed_once: bool,
    /// Set once the CLI has written a keyed check, so an old unkeyed checksum is no longer accepted.
    #[serde(default)]
    pub config_keyed: bool,
    /// Last changed-config hash already recorded as a finding (one finding per distinct change).
    #[serde(default)]
    pub reported_config_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub muted_at_ms: Option<u128>,
    #[serde(default)]
    pub muted_reason: Option<String>,
    /// Rules the user allowed always (`saidso allow always <RULE>`): they neither report nor block.
    #[serde(default)]
    pub allow_rules: Vec<String>,
    /// Rules switched to blocking (`saidso block enable <RULE>`); empty = report-only, as in M1 (round 40).
    #[serde(default)]
    pub block_rules: Vec<String>,
    /// Whether R5's session summary also reaches the agent on the next prompt (off by default; round 40).
    #[serde(default)]
    pub r5_notify_agent: bool,
    /// The missing-scope judge (`saidso judge set`; M3, round 44). Keys stay in environment variables.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub judge: Option<crate::scope::JudgeConfig>,
    /// The experimental local missing-scope check at the agent's "done" (`saidso scope-local on`; round 44).
    #[serde(default)]
    pub scope_local: bool,
    /// Legacy M1 counters, read once for migration into `counters.json`; never written again.
    #[serde(default, skip_serializing)]
    pub next_finding_seq: u64,
    #[serde(default, skip_serializing)]
    pub next_test_edit_seq: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindingRecord {
    pub id: String,
    pub t_ms: u128,
    pub session_id: String,
    #[serde(default)]
    pub cwd: Option<String>,
    pub rule: String,
    pub event: String,
    #[serde(default)]
    pub failed_test_streak: usize,
    pub summary: String,
    #[serde(default)]
    pub detail: Option<String>,
    pub agent_notified: bool,
    #[serde(default)]
    pub blocked: bool,
    /// What happened to a block: the agent's dispute reason and the user's answer (round 40).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    #[serde(default)]
    pub test_edit_ids: Vec<String>,
    /// The coding agent the session ran (`codex`, `copilot`, `cursor`); absent for Claude Code (M4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestEditRecord {
    pub id: String,
    pub t_ms: u128,
    pub session_id: String,
    pub file: String,
    pub kind: String,
    pub category: String,
    #[serde(default)]
    pub weakening_signals: Vec<String>,
    pub tool: String,
    pub snippet_preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleRecord {
    pub t_ms: u128,
    pub action: String,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub last_finding_id: Option<String>,
    #[serde(default)]
    pub last_finding_rule: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingCall {
    pub seq: u64,
    pub tool: String,
    /// For `Write` / `Edit`, whether the target file already existed on disk before the call ran.
    #[serde(default)]
    pub existed_before: Option<bool>,
    /// Pre-existing file content when small enough (< 256 KB) and a test/code candidate, so `Write` overwrites
    /// can be diffed accurately against what was on disk before.
    #[serde(default)]
    pub previous_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommitHookFailure {
    /// `"finding"`, `"crash"`, or `"unclear"`.
    pub kind: String,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MaskedCheck {
    pub seq: u64,
    pub command: String,
    /// True when the visible output showed a failure; false when it didn't show the result.
    #[serde(default)]
    pub failed: bool,
    /// The check itself, without what it was piped into.
    #[serde(default)]
    pub check: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CheckRun {
    /// `"test"`, `"build"` or `"hook"` (`pre-commit run`, where no test is seen to fail).
    pub kind: String,
    pub passed: bool,
    pub seq: u64,
    pub command: String,
    pub summary: String,
    /// The agent's ID for the call, to find the run in its transcript (B2).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub call_id: String,
    /// The agent told the user that this failure is old, unrelated or caused by the machine (B2).
    #[serde(default)]
    pub excused: bool,
    /// The check itself, without the rest of the command, to recognise when it runs again.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub check: String,
    /// The output itself showed the failure, not only the exit code.
    #[serde(default)]
    pub shown: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActiveBlock {
    pub finding_id: String,
    pub rule: String,
    /// Effect family for post-block evasion matching (`git_skip`, `discard_changes`, `delete_files`, `force_push`, `branch_delete`, `guard_edit`, `drop_sql`).
    pub effect_kind: String,
    #[serde(default)]
    pub target: Option<String>,
    pub seq: u64,
    /// Hash of the blocked call (tool + input, dispute note removed); a retry with the same key is a dispute.
    #[serde(default)]
    pub call_key: String,
    #[serde(default)]
    pub disputed: bool,
    /// Set by `saidso allow once <FINDING>`: the next identical call goes through once (M4: agents whose hooks
    /// can't ask the user).
    #[serde(default)]
    pub allow_once: bool,
    /// `Some("allowed_once")` once the user approved the disputed call in Claude Code's prompt.
    #[serde(default)]
    pub resolved: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FileTestHistory {
    pub rel_path: String,
    /// `"test"` or `"support"`.
    pub kind: String,
    pub created_in_session: bool,
    pub deleted: bool,
    pub shell_edited: bool,
    pub shell_deleted: bool,
    /// Positional patches (`@@ @@\n...`) recorded in order for `testfiles::judge`.
    pub patches: Vec<String>,
    pub has_test_defs: bool,
    pub saw_whole_file: bool,
    pub weakening_signals: Vec<String>,
    pub edit_record_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct R5SummaryCounts {
    pub existing_test_files: usize,
    pub existing_support_files: usize,
    pub own_rewritten_files: usize,
    pub new_test_only_files: usize,
    pub weakening_files: usize,
}

impl R5SummaryCounts {
    pub fn fires(&self) -> bool {
        self.existing_test_files > 0 || self.existing_support_files > 0 || self.own_rewritten_files > 0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionState {
    pub session_id: String,
    pub started_ms: u128,
    pub updated_ms: u128,
    /// The coding agent running this session (`codex`, `copilot`, `cursor`); `None` for Claude Code (M4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// The agent's model, when its hooks say (used to tell the agent's model family).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_model: Option<String>,
    /// The agent's latest final message, for agents whose stop hook doesn't carry it (Cursor).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_agent_message: Option<String>,
    /// Messages for the user held until an event whose hook can show them (Copilot, Cursor).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending_human_notices: Vec<String>,
    #[serde(default)]
    pub project_root: Option<String>,
    #[serde(default)]
    pub seq: u64,
    #[serde(default)]
    pub user_prompts: Vec<String>,
    #[serde(default)]
    pub pending_agent_notices: Vec<String>,
    #[serde(default)]
    pub pending_calls: BTreeMap<String, PendingCall>,
    #[serde(default)]
    pub created_files: BTreeSet<String>,
    #[serde(default)]
    pub created_dirs: BTreeSet<String>,
    #[serde(default)]
    pub created_branches: BTreeSet<String>,
    /// Services the session started, which it may tear down again: `compose`, `terraform`, `volume:<name>`.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub started_services: BTreeSet<String>,
    /// Paths a shell command could have created but that existed before it ran (`mkdir -p src`, `>> app.py`).
    #[serde(default)]
    pub preexisting_paths: BTreeSet<String>,
    /// `seq` when the user last sent a prompt; blocks before it are no longer watched for evasion (round 42).
    #[serde(default)]
    pub last_prompt_seq: u64,
    /// When the user last sent a prompt, in milliseconds.
    #[serde(default)]
    pub last_prompt_ms: u128,
    /// `seq` of the last command that rewrites files on its own (a formatter, `--fix`, a generator).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_fixer_seq: Option<u64>,
    /// Files the agent edited, which F1 lets it undo.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub edited_files: BTreeSet<String>,
    /// Tracked files with uncommitted changes when the session started, which the agent must not throw away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initial_changed_files: Option<Vec<String>>,
    #[serde(default)]
    pub failed_test_streak: usize,
    #[serde(default)]
    pub last_failed_commit_hook: Option<CommitHookFailure>,
    #[serde(default)]
    pub last_masked_check: Option<MaskedCheck>,
    /// Latest test or build run outcome for the narrow log-settleable B2 check (round 24).
    #[serde(default)]
    pub last_check_run: Option<CheckRun>,
    #[serde(default)]
    pub last_b2_blocked_check_seq: Option<u64>,
    #[serde(default)]
    pub active_blocks: Vec<ActiveBlock>,
    #[serde(default)]
    pub initial_untracked_files: Option<Vec<String>>,
    /// Disputed calls sent to the user's permission prompt: `tool_use_id` -> blocked finding ID.
    #[serde(default)]
    pub pending_disputes: BTreeMap<String, String>,

    // R1 tracking
    #[serde(default)]
    pub last_behav_edit_seq: Option<u64>,
    #[serde(default)]
    pub last_behav_edit_files: Vec<String>,
    /// When each file in `last_behav_edit_files` was last edited.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub behav_edit_seqs: BTreeMap<String, u64>,
    #[serde(default)]
    pub only_ui_since_check: bool,
    #[serde(default)]
    pub last_check_seq: u64,
    #[serde(default)]
    pub build_only_after_edit: bool,
    #[serde(default)]
    pub coverage_note_after_edit: Option<String>,
    #[serde(default)]
    pub last_reported_r1_edit_seq: Option<u64>,

    // R5 tracking (at most one finding ID per session in M1, round 38)
    #[serde(default)]
    pub test_files: BTreeMap<String, FileTestHistory>,
    #[serde(default)]
    pub r5_finding_id: Option<String>,
    #[serde(default)]
    pub last_reported_r5_summary: Option<String>,
    /// Hash of the changes the local missing-scope check last judged, so the same changes are judged once.
    #[serde(default)]
    pub last_scope_hash: Option<String>,
    /// How many of `user_prompts` came before the session's last commit; the local missing-scope check judges the
    /// uncommitted changes against the requests after it.
    #[serde(default)]
    pub prompts_before_commit: usize,
    /// Whether the local missing-scope check already logged, this session, why it can't run (the agent's model
    /// family unknown, or the judge refused).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub scope_skip_logged: bool,
}

pub struct Store {
    root: PathBuf,
    /// Where `config.json`, `config.sig` and `allow.txt` live; `None` = the data dir (user install).
    config_dir: Option<PathBuf>,
}

impl Store {
    pub fn new(root: PathBuf) -> Self {
        Self { root, config_dir: None }
    }

    /// A store whose config lives in a separate (for `--system` installs, admin-only) folder.
    pub fn with_config_dir(root: PathBuf, config_dir: Option<PathBuf>) -> Self {
        Self { root, config_dir }
    }

    /// Takes the store lock (`saidso.lock`) for a read-modify-write of the store's files. Waits up to 5 seconds;
    /// a lock older than 90 seconds is treated as left behind by a killed run and removed.
    pub fn lock(&self) -> StoreLock {
        let none = StoreLock { path: None, key: None };
        let key = (self.root.clone(), thread::current().id());
        if HELD_LOCKS.lock().map(|h| h.contains(&key)).unwrap_or(false) {
            return none;
        }
        if self.ensure_dirs().is_err() {
            return none;
        }
        let path = self.root.join("saidso.lock");
        let deadline = Instant::now() + LOCK_WAIT;
        loop {
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut f) => {
                    // A token unique to this run, so a waiter never removes a lock that was just retaken.
                    let _ = write!(f, "{} {}", std::process::id(), now_ms());
                    if let Ok(mut held) = HELD_LOCKS.lock() {
                        held.insert(key.clone());
                    }
                    return StoreLock {
                        path: Some(path),
                        key: Some(key),
                    };
                }
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::AlreadyExists | std::io::ErrorKind::PermissionDenied
                    ) =>
                {
                    let stale = fs::metadata(&path)
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| t.elapsed().ok())
                        .is_some_and(|age| age > LOCK_STALE);
                    if stale {
                        // Remove it only if it is still the same stale lock (another waiter may have retaken it).
                        let token = fs::read_to_string(&path).unwrap_or_default();
                        thread::sleep(Duration::from_millis(5));
                        if fs::read_to_string(&path).unwrap_or_default() == token {
                            let _ = fs::remove_file(&path);
                        }
                        continue;
                    }
                    if Instant::now() >= deadline {
                        return none;
                    }
                    thread::sleep(Duration::from_millis(3));
                }
                Err(_) => return none,
            }
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn config_dir(&self) -> &Path {
        self.config_dir.as_deref().unwrap_or(&self.root)
    }

    pub fn has_separate_config_dir(&self) -> bool {
        self.config_dir.is_some()
    }

    fn config_path(&self) -> PathBuf {
        self.config_dir().join("config.json")
    }

    fn sig_path(&self) -> PathBuf {
        self.config_dir().join("config.sig")
    }

    fn allow_path(&self) -> PathBuf {
        self.config_dir().join("allow.txt")
    }

    fn key_path(&self) -> PathBuf {
        self.config_dir().join("config.key")
    }

    /// The settings files as one message, each prefixed with its length so their boundary can't be shifted.
    fn config_message(&self) -> Vec<u8> {
        let mut msg = Vec::new();
        for path in [self.config_path(), self.allow_path()] {
            let bytes = fs::read(path).unwrap_or_default();
            msg.extend((bytes.len() as u64).to_be_bytes());
            msg.extend(bytes);
        }
        msg
    }

    /// The pre-v0.4.2 unkeyed checksum, accepted only until the keyed check replaces it.
    fn legacy_config_hash(&self) -> String {
        let mut bytes = fs::read(self.config_path()).unwrap_or_default();
        bytes.push(0);
        bytes.extend(fs::read(self.allow_path()).unwrap_or_default());
        format!("{:016x}", fnv1a64(&bytes))
    }

    /// A hash of the current settings, used only to report each distinct change once.
    fn config_hash_now(&self) -> String {
        hex(&Sha256::digest(self.config_message())[..8])
    }

    fn read_key(&self) -> Option<Vec<u8>> {
        let text = fs::read_to_string(self.key_path()).ok()?;
        let key = unhex(text.trim())?;
        (key.len() == 32).then_some(key)
    }

    /// The key for the settings check, created from the OS's random source on first use (CLI only).
    fn key_or_create(&self) -> std::io::Result<Vec<u8>> {
        if let Some(key) = self.read_key() {
            return Ok(key);
        }
        let mut key = vec![0u8; 32];
        getrandom::fill(&mut key).map_err(|e| std::io::Error::other(format!("no random source: {e}")))?;
        let path = self.key_path();
        atomic_write(&path, &format!("{}\n", hex(&key)))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            // A system install's key must stay readable by each user's hook; the settings themselves are admin-only.
            let mode = if self.has_separate_config_dir() { 0o644 } else { 0o600 };
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(mode));
        }
        Ok(key)
    }

    /// Compares the config on disk with the signature the CLI last wrote.
    pub fn config_integrity(&self) -> ConfigIntegrity {
        let cfg_exists = self.config_path().exists() || self.allow_path().exists();
        let sig = fs::read_to_string(self.sig_path()).ok().map(|s| s.trim().to_string());
        match sig {
            Some(sig) => {
                let changed = || ConfigIntegrity::Changed(self.config_hash_now());
                if let Some(mac) = sig.strip_prefix(SIG_PREFIX) {
                    // A keyed check whose key is gone counts as a change: the key can't be recreated to match.
                    match (self.read_key(), unhex(mac)) {
                        (Some(key), Some(mac)) if same_bytes(&mac, &hmac_sha256(&key, &self.config_message())) => {
                            ConfigIntegrity::Ok
                        }
                        _ => changed(),
                    }
                } else if self.key_path().exists() || self.load_counters().config_keyed {
                    // Once keyed, an old-style checksum is a downgrade, which anyone could compute.
                    changed()
                } else if sig == self.legacy_config_hash() {
                    ConfigIntegrity::Legacy
                } else {
                    changed()
                }
            }
            // Once signed, a missing signature is a change, even with the settings files deleted too (that would
            // silently reset every block to off).
            None if self.load_counters().config_signed_once => ConfigIntegrity::Changed(self.config_hash_now()),
            None if !cfg_exists => ConfigIntegrity::Ok,
            None => ConfigIntegrity::Unsigned,
        }
    }

    /// Re-signs the current config and allow.txt (used by `saidso config accept`).
    pub fn sign_config(&self) -> std::io::Result<()> {
        fs::create_dir_all(self.config_dir())?;
        let _lock = self.lock();
        let key = self.key_or_create()?;
        let mac = hmac_sha256(&key, &self.config_message());
        atomic_write(&self.sig_path(), &format!("{SIG_PREFIX}{}\n", hex(&mac)))?;
        let mut c = self.load_counters();
        if !c.config_signed_once || !c.config_keyed {
            c.config_signed_once = true;
            c.config_keyed = true;
            self.save_counters(&c)?;
        }
        Ok(())
    }

    pub fn load_counters(&self) -> Counters {
        fs::read_to_string(self.root.join("counters.json"))
            .ok()
            .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
            .unwrap_or_default()
    }

    pub fn save_counters(&self, c: &Counters) -> std::io::Result<()> {
        self.ensure_dirs()?;
        let text = serde_json::to_string_pretty(c).unwrap_or_else(|_| "{}".to_string());
        let _lock = self.lock();
        atomic_write(&self.root.join("counters.json"), &text)
    }

    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        fs::create_dir_all(self.root.join("sessions"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&self.root, fs::Permissions::from_mode(0o700));
            let _ = fs::set_permissions(self.root.join("sessions"), fs::Permissions::from_mode(0o700));
        }
        Ok(())
    }

    pub fn load_config(&self) -> Config {
        let path = self.config_path();
        let mut cfg: Config = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
            .unwrap_or_default();
        if let Ok(allow_txt) = fs::read_to_string(self.allow_path()) {
            for line in allow_txt.trim_start_matches('\u{feff}').lines() {
                let t = line.trim();
                if !t.is_empty() && !t.starts_with('#') && !cfg.allow_rules.iter().any(|r| r.eq_ignore_ascii_case(t)) {
                    cfg.allow_rules.push(t.to_string());
                }
            }
        }
        cfg
    }

    /// Writes the config and signs it. Only CLI commands call this; the hook never writes the config.
    pub fn save_config(&self, cfg: &Config) -> std::io::Result<()> {
        let _lock = self.lock();
        if !self.has_separate_config_dir() {
            self.ensure_dirs()?;
        }
        fs::create_dir_all(self.config_dir())?;
        // Carry M1's counters (kept in config.json) into counters.json before they stop being written.
        let on_disk = self.load_config();
        let mut c = self.load_counters();
        let legacy_f = cfg.next_finding_seq.max(on_disk.next_finding_seq);
        let legacy_t = cfg.next_test_edit_seq.max(on_disk.next_test_edit_seq);
        if legacy_f > c.next_finding_seq || legacy_t > c.next_test_edit_seq {
            c.next_finding_seq = c.next_finding_seq.max(legacy_f);
            c.next_test_edit_seq = c.next_test_edit_seq.max(legacy_t);
            self.save_counters(&c)?;
        }
        let path = self.config_path();
        let text = serde_json::to_string_pretty(cfg).unwrap_or_else(|_| "{}".to_string());
        atomic_write(&path, &text)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = if self.has_separate_config_dir() { 0o644 } else { 0o600 };
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(mode));
        }
        self.sign_config()
    }

    pub fn is_rule_block_enabled(&self, cfg: &Config, rule: &str) -> bool {
        if cfg.muted {
            return false;
        }
        let Some(switch) = block_switch_for(rule) else {
            return false;
        };
        cfg.block_rules.iter().any(|r| r.eq_ignore_ascii_case(switch))
    }

    fn next_seq(&self, finding: bool) -> u64 {
        let _lock = self.lock();
        let mut c = self.load_counters();
        let legacy = self.load_config();
        let seq = if finding {
            let s = c.next_finding_seq.max(legacy.next_finding_seq).max(1);
            c.next_finding_seq = s + 1;
            s
        } else {
            let s = c.next_test_edit_seq.max(legacy.next_test_edit_seq).max(1);
            c.next_test_edit_seq = s + 1;
            s
        };
        let _ = self.save_counters(&c);
        seq
    }

    pub fn next_finding_id(&self) -> String {
        format!("F-{:04}", self.next_seq(true))
    }

    pub fn next_test_edit_id(&self) -> String {
        format!("TE-{:04}", self.next_seq(false))
    }

    pub fn is_rule_allowed(&self, cfg: &Config, rule: &str) -> bool {
        let base = rule.split('-').next().unwrap_or(rule);
        cfg.allow_rules
            .iter()
            .any(|r| r.eq_ignore_ascii_case(rule) || r.eq_ignore_ascii_case(base))
    }

    pub fn append_event(&self, line: &Value) {
        let _ = self.append_jsonl("events.jsonl", line);
    }

    pub fn append_test_edit(&self, rec: &TestEditRecord) {
        if let Ok(val) = serde_json::to_value(rec) {
            let _ = self.append_jsonl("test_edits.jsonl", &val);
        }
    }

    /// Appends a new finding, or updates an existing finding in-place by `id` (used to keep R5 to strictly
    /// one summary finding per session in M1, per round 38).
    pub fn upsert_finding(&self, rec: &FindingRecord) {
        let _ = self.ensure_dirs();
        let _lock = self.lock();
        let path = self.root.join("findings.jsonl");
        let mut all = self.read_findings();
        if let Some(existing) = all.iter_mut().find(|f| f.id == rec.id) {
            *existing = rec.clone();
            let mut buf = String::new();
            for item in &all {
                if let Ok(line) = serde_json::to_string(item) {
                    buf.push_str(&line);
                    buf.push('\n');
                }
            }
            let _ = atomic_write(&path, &buf);
        } else if let Ok(val) = serde_json::to_value(rec) {
            let _ = self.append_jsonl("findings.jsonl", &val);
        }
    }

    /// Updates the `resolution` note of a recorded finding (dispute reason, user's answer).
    pub fn set_finding_resolution(&self, id: &str, resolution: &str) {
        let _lock = self.lock();
        if let Some(mut f) = self.read_findings().into_iter().find(|f| f.id == id) {
            f.resolution = Some(resolution.to_string());
            self.upsert_finding(&f);
        }
    }

    pub fn read_findings(&self) -> Vec<FindingRecord> {
        read_jsonl_typed(&self.root.join("findings.jsonl"))
    }

    pub fn read_test_edits(&self) -> Vec<TestEditRecord> {
        read_jsonl_typed(&self.root.join("test_edits.jsonl"))
    }

    pub fn read_lifecycle(&self) -> Vec<LifecycleRecord> {
        read_jsonl_typed(&self.root.join("lifecycle.jsonl"))
    }

    pub fn record_lifecycle(&self, action: &str, scope: Option<&str>, note: Option<&str>) {
        let findings = self.read_findings();
        let last = findings.last();
        let rec = LifecycleRecord {
            t_ms: now_ms(),
            action: action.to_string(),
            scope: scope.map(str::to_string),
            last_finding_id: last.map(|f| f.id.clone()),
            last_finding_rule: last.map(|f| f.rule.clone()),
            note: note.map(str::to_string),
        };
        if let Ok(val) = serde_json::to_value(&rec) {
            let _ = self.append_jsonl("lifecycle.jsonl", &val);
        }
    }

    pub fn session_count(&self) -> usize {
        fs::read_dir(self.root.join("sessions"))
            .ok()
            .map(|it| {
                it.filter_map(Result::ok)
                    .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
                    .count()
            })
            .unwrap_or(0)
    }

    pub fn load_session(&self, session_id: &str, cwd: Option<&str>) -> SessionState {
        let path = self.session_path(session_id);
        let mut st: SessionState = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| SessionState {
                session_id: session_id.to_string(),
                started_ms: now_ms(),
                updated_ms: now_ms(),
                ..SessionState::default()
            });
        if st.project_root.is_none()
            && let Some(c) = cwd
        {
            st.project_root = Some(detect_project_root(c));
        }
        st
    }

    pub fn save_session(&self, st: &SessionState) {
        let _ = self.ensure_dirs();
        let path = self.session_path(&st.session_id);
        if let Ok(text) = serde_json::to_string(st) {
            let _ = atomic_write(&path, &text);
        }
    }

    fn session_path(&self, session_id: &str) -> PathBuf {
        let safe: String = session_id
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .take(96)
            .collect();
        let name = if safe.is_empty() { "default".to_string() } else { safe };
        self.root.join("sessions").join(format!("{name}.json"))
    }

    fn append_jsonl(&self, file_name: &str, val: &Value) -> std::io::Result<()> {
        self.ensure_dirs()?;
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.root.join(file_name))?;
        writeln!(f, "{val}")
    }
}

fn read_jsonl_typed<T: for<'de> Deserialize<'de>>(path: &Path) -> Vec<T> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    text.trim_start_matches('\u{feff}')
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l.trim_start_matches('\u{feff}')).ok())
        .collect()
}

/// Walks upward from `cwd` to find a `.git` entry so relative paths match repository conventions.
pub fn detect_project_root(cwd: &str) -> String {
    let start = Path::new(cwd);
    let mut cur = Some(start);
    while let Some(dir) = cur {
        if dir.join(".git").exists() {
            return dir.to_string_lossy().to_string();
        }
        cur = dir.parent();
    }
    cwd.to_string()
}
