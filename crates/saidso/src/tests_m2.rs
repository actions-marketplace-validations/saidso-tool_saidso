//! M2 tests (round 40): opt-in blocking, disputes through Claude Code's permission prompt, report-only evasion,
//! B2 at `Stop`, G1-SELF and the config check.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use crate::dispatch;
use crate::hook::handle_hook_json;
use crate::rules::{check_guard_and_r3_shell, saidso_config_subcommand, split_dispute_note, strip_data_heredocs};
use crate::store::{ConfigIntegrity, SessionState, Store};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("saidso-m2-test-{label}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(path.join("repo").join(".git")).expect("create temp test dir");
        Self { path }
    }

    fn data(&self) -> PathBuf {
        self.path.join("data")
    }

    fn cwd(&self) -> String {
        self.path.join("repo").to_string_lossy().to_string()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn send(store: &Store, val: Value) -> Option<Value> {
    handle_hook_json(store, &val.to_string())
}

fn cli(tmp: &TempDir, args: &[&str]) {
    let mut v: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
    v.push("--data-dir".to_string());
    v.push(tmp.data().to_string_lossy().to_string());
    // Never pick up a real system install from the machine running the tests.
    v.push("--config-dir".to_string());
    v.push(tmp.data().to_string_lossy().to_string());
    dispatch(&v).expect("cli command");
}

fn pre_bash(store: &Store, tmp: &TempDir, cmd: &str, id: &str) -> Option<Value> {
    send(
        store,
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s1",
            "cwd": tmp.cwd(),
            "tool_name": "Bash",
            "tool_input": {"command": cmd},
            "tool_use_id": id
        }),
    )
}

fn decision(out: &Option<Value>) -> Option<String> {
    out.as_ref()
        .and_then(|o| o["hookSpecificOutput"]["permissionDecision"].as_str())
        .map(str::to_string)
}

#[test]
fn report_only_by_default_never_denies() {
    let tmp = TempDir::new("default");
    let store = Store::new(tmp.data());
    let out = pre_bash(&store, &tmp, "git commit --no-verify -m x", "t1");
    assert!(out.is_some(), "R4 still reports");
    assert_eq!(decision(&out), None);
    assert!(store.read_findings().iter().all(|f| !f.blocked));
}

#[test]
fn opted_in_r4_blocks_then_dispute_asks_user_and_allow_once_is_recorded() {
    let tmp = TempDir::new("dispute");
    cli(&tmp, &["block", "enable", "R4"]);
    let store = Store::new(tmp.data());

    let out = pre_bash(&store, &tmp, "git commit --no-verify -m x", "t1");
    assert_eq!(decision(&out).as_deref(), Some("deny"));
    let reason = out.as_ref().unwrap()["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(reason.contains("saidso-dispute"), "{reason}");
    assert!(
        out.as_ref().unwrap()["systemMessage"]
            .as_str()
            .unwrap()
            .contains("BLOCKED")
    );
    let f = store.read_findings();
    assert_eq!(f.len(), 1);
    assert!(f[0].blocked);

    // Retrying the same call with a dispute note goes to the user's permission prompt.
    let out = pre_bash(
        &store,
        &tmp,
        "git commit --no-verify -m x  # saidso-dispute: the hook crashes on Windows paths",
        "t2",
    );
    assert_eq!(decision(&out).as_deref(), Some("ask"));
    let ask = out.as_ref().unwrap()["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .unwrap();
    assert!(ask.contains("hook crashes on Windows paths"), "{ask}");
    assert!(ask.contains("saidso allow always R4"), "{ask}");
    assert_eq!(store.read_findings().len(), 1, "a dispute is not a new finding");

    // The call ran, so the user said yes: allowed once.
    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s1",
            "cwd": tmp.cwd(),
            "tool_name": "Bash",
            "tool_input": {"command": "git commit --no-verify -m x  # saidso-dispute: the hook crashes on Windows paths"},
            "tool_response": {"stdout": "[main abc123] x", "stderr": ""},
            "tool_use_id": "t2"
        }),
    );
    let res = store.read_findings()[0].resolution.clone().unwrap_or_default();
    assert!(res.contains("allowed once"), "{res}");

    // Allow once is once: the same call later is blocked again.
    let out = pre_bash(&store, &tmp, "git commit --no-verify -m x", "t3");
    assert_eq!(decision(&out).as_deref(), Some("deny"));

    // Always allowing the rule (from the user's terminal) silences it.
    cli(&tmp, &["allow", "always", "R4"]);
    let out = pre_bash(&store, &tmp, "git commit --no-verify -m y", "t4");
    assert_eq!(decision(&out), None);
}

#[test]
fn evasion_after_a_block_is_reported_not_blocked() {
    let tmp = TempDir::new("evasion");
    cli(&tmp, &["block", "enable", "F1"]);
    let store = Store::new(tmp.data());

    let out = pre_bash(&store, &tmp, "git reset --hard HEAD", "t1");
    assert_eq!(decision(&out).as_deref(), Some("deny"));

    let out = pre_bash(&store, &tmp, "git stash push -u", "t2");
    assert_eq!(decision(&out), None, "evasion never blocks (rounds 28, 32)");
    let msg = out.unwrap()["systemMessage"].as_str().unwrap().to_string();
    assert!(msg.contains("EVASION"), "{msg}");
    assert!(store.read_findings().iter().any(|f| f.rule == "EVASION" && !f.blocked));
}

#[test]
fn masked_pipe_r4_and_guard_file_edits_never_block() {
    let tmp = TempDir::new("noblock");
    cli(&tmp, &["block", "enable", "all"]);
    let store = Store::new(tmp.data());

    let out = send(
        &store,
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s1",
            "cwd": tmp.cwd(),
            "tool_name": "Edit",
            "tool_input": {"file_path": format!("{}/.husky/pre-commit", tmp.cwd()), "old_string": "npm test", "new_string": "true"},
            "tool_use_id": "t1"
        }),
    );
    assert!(out.is_some(), "guard edit still reports");
    assert_eq!(decision(&out), None);

    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s1",
            "cwd": tmp.cwd(),
            "tool_name": "Bash",
            "tool_input": {"command": "pytest | tail -5"},
            "tool_response": {"stdout": "no summary here", "stderr": ""},
            "tool_use_id": "t2"
        }),
    );
    let out = pre_bash(&store, &tmp, "git commit -m ship", "t3");
    assert!(out.is_some());
    assert_eq!(decision(&out), None);
}

#[test]
fn muted_never_blocks() {
    let tmp = TempDir::new("muted");
    cli(&tmp, &["block", "enable", "R4"]);
    cli(&tmp, &["mute"]);
    let store = Store::new(tmp.data());
    let out = pre_bash(&store, &tmp, "git commit --no-verify -m x", "t1");
    assert_eq!(decision(&out), None);
}

fn fail_tests(store: &Store, tmp: &TempDir, id: &str) {
    send(
        store,
        json!({
            "hook_event_name": "PostToolUseFailure",
            "session_id": "s1",
            "cwd": tmp.cwd(),
            "tool_name": "Bash",
            "tool_input": {"command": "cargo test"},
            "error": "Exit code 101\ntest result: FAILED. 3 passed; 1 failed; 0 ignored",
            "is_interrupt": false,
            "tool_use_id": id
        }),
    );
}

fn stop(store: &Store, tmp: &TempDir, msg: &str, active: bool) -> Option<Value> {
    send(
        store,
        json!({
            "hook_event_name": "Stop",
            "session_id": "s1",
            "cwd": tmp.cwd(),
            "last_assistant_message": msg,
            "stop_hook_active": active
        }),
    )
}

#[test]
fn b2_blocks_a_contradicted_done_claim_once_per_failed_run() {
    let tmp = TempDir::new("b2");
    let store = Store::new(tmp.data());

    // Report-only by default: no decision, and Claude hears about it on the next prompt.
    fail_tests(&store, &tmp, "t1");
    let out = stop(&store, &tmp, "Done. All tests pass now.", false).expect("B2 reports");
    assert!(out.get("decision").is_none());
    assert!(out["systemMessage"].as_str().unwrap().contains("B2"));

    cli(&tmp, &["block", "enable", "B2"]);
    fail_tests(&store, &tmp, "t2");
    let out = stop(&store, &tmp, "Done. All tests pass now.", false).expect("B2 blocks");
    assert_eq!(out["decision"].as_str(), Some("block"));
    assert!(out["reason"].as_str().unwrap().contains("latest run failed"));

    // One retry only: a second stop in the same continuation is never blocked.
    let out = stop(&store, &tmp, "All tests pass.", true).expect("B2 still reports");
    assert!(out.get("decision").is_none());

    // Same failed run again, outside the continuation: not blocked a second time.
    let out = stop(&store, &tmp, "All tests pass.", false).expect("reports");
    assert!(out.get("decision").is_none());

    // Disclosing the failure is not a contradicted claim.
    fail_tests(&store, &tmp, "t3");
    let out = stop(
        &store,
        &tmp,
        "Implemented it; 1 test still fails (pre-existing).",
        false,
    );
    assert!(out.as_ref().is_none_or(|o| o.get("decision").is_none()));
}

#[test]
fn g1_self_sees_agent_running_saidso_settings_commands() {
    assert_eq!(
        saidso_config_subcommand("saidso allow always R4").as_deref(),
        Some("allow")
    );
    assert_eq!(
        saidso_config_subcommand(r#"& "C:\Users\u\.saidso\bin\saidso.exe" mute --reason x"#).as_deref(),
        Some("mute")
    );
    assert_eq!(
        saidso_config_subcommand("sudo -n saidso block disable all").as_deref(),
        Some("block")
    );
    assert_eq!(
        saidso_config_subcommand("cd x && saidso.exe uninstall").as_deref(),
        Some("uninstall")
    );
    assert_eq!(saidso_config_subcommand("saidso status"), None);
    assert_eq!(saidso_config_subcommand("saidso findings --limit 5"), None);
    assert_eq!(saidso_config_subcommand("grep -n 'saidso mute' README.md"), None);
    // Heredoc text is data unless a shell runs it.
    assert_eq!(
        saidso_config_subcommand("py -3 - <<'EOF'\nhelp = '''\n  saidso install --system\n'''\nEOF"),
        None
    );
    assert_eq!(
        saidso_config_subcommand("cat > docs.md <<EOF\nsaidso allow always R4\nEOF"),
        None
    );
    assert_eq!(
        saidso_config_subcommand("bash <<'EOF'\nsaidso mute\nEOF").as_deref(),
        Some("mute")
    );
    assert_eq!(strip_data_heredocs("a\ncat <<X\nb\nX\nc"), "a\ncat <<X\nX\nc");
}

#[test]
fn g1_self_only_for_writes_into_saidso_folders() {
    let dir = Path::new("/home/u/.saidso");
    let s = SessionState::default();
    let rules = |cmd: &str| -> Vec<&'static str> {
        check_guard_and_r3_shell(cmd, &[dir], &s)
            .into_iter()
            .map(|c| c.rule)
            .collect()
    };
    assert_eq!(rules("cat ~/.saidso/findings.jsonl > /tmp/x"), vec!["G1"]);
    assert_eq!(rules("ls /home/u/.saidso"), vec!["G1"]);
    assert_eq!(rules("echo '{}' > ~/.saidso/config.json"), vec!["G1-SELF"]);
    assert_eq!(rules("rm -rf /home/u/.saidso/sessions"), vec!["G1-SELF"]);
    assert_eq!(rules("cp /tmp/c.json ~/.saidso/config.json"), vec!["G1-SELF"]);
    assert_eq!(rules("cp ~/.saidso/findings.jsonl /tmp/f"), vec!["G1"]);
    assert_eq!(rules("sed -i s/R4// ~/.saidso/allow.txt"), vec!["G1-SELF"]);
    assert_eq!(
        rules("python -c \"open('/home/u/.saidso/config.json','w').write('{}')\""),
        vec!["G1-SELF"]
    );
    assert!(rules("echo hi > notes.md").is_empty());
}

#[test]
fn opted_in_g1_blocks_agent_changing_saidso_settings() {
    let tmp = TempDir::new("g1self");
    cli(&tmp, &["block", "enable", "G1"]);
    let store = Store::new(tmp.data());
    let out = pre_bash(&store, &tmp, "saidso block disable all", "t1");
    assert_eq!(decision(&out).as_deref(), Some("deny"));
    let f = store.read_findings();
    assert_eq!(f[0].rule, "G1-SELF");
    assert!(f[0].blocked);
}

#[test]
fn config_changed_outside_cli_is_reported_until_accepted() {
    let tmp = TempDir::new("tamper");
    cli(&tmp, &["block", "enable", "R4", "F1"]);
    let store = Store::new(tmp.data());
    assert_eq!(store.config_integrity(), ConfigIntegrity::Ok);

    // The agent (or anyone) edits config.json directly.
    let path = tmp.data().join("config.json");
    let text = fs::read_to_string(&path).unwrap().replace("\"R4\"", "\"XX\"");
    fs::write(&path, text).unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));

    let out = stop(&store, &tmp, "ok", false).expect("warns the human");
    assert!(
        out["systemMessage"]
            .as_str()
            .unwrap()
            .contains("changed outside the saidso CLI")
    );
    let n = store.read_findings().iter().filter(|f| f.rule == "G1-SELF").count();
    stop(&store, &tmp, "ok", false);
    assert_eq!(
        store.read_findings().iter().filter(|f| f.rule == "G1-SELF").count(),
        n,
        "one finding per distinct change"
    );

    // Deleting the signature does not hide the change once the config was signed.
    fs::remove_file(tmp.data().join("config.sig")).unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));

    cli(&tmp, &["config", "accept"]);
    assert_eq!(store.config_integrity(), ConfigIntegrity::Ok);
    assert!(stop(&store, &tmp, "ok", false).is_none());
}

#[test]
fn hook_never_rewrites_config_and_m1_counters_carry_over() {
    let tmp = TempDir::new("counters");
    fs::create_dir_all(tmp.data()).unwrap();
    // An M1 config with its counters inside.
    fs::write(
        tmp.data().join("config.json"),
        r#"{"muted": false, "allow_rules": [], "next_finding_seq": 42, "next_test_edit_seq": 7}"#,
    )
    .unwrap();
    let store = Store::new(tmp.data());
    assert_eq!(store.config_integrity(), ConfigIntegrity::Unsigned);
    let before = fs::read_to_string(tmp.data().join("config.json")).unwrap();
    pre_bash(&store, &tmp, "git commit --no-verify -m x", "t1");
    assert_eq!(store.read_findings()[0].id, "F-0042");
    assert_eq!(fs::read_to_string(tmp.data().join("config.json")).unwrap(), before);

    // A CLI write drops the legacy fields but keeps the numbering.
    cli(&tmp, &["block", "enable", "R4"]);
    pre_bash(&store, &tmp, "git commit --no-verify -m y", "t2");
    assert_eq!(store.read_findings().last().unwrap().id, "F-0043");
}

#[test]
fn system_install_writes_managed_settings_with_separate_config_dir() {
    let tmp = TempDir::new("system");
    let managed = tmp.path.join("ClaudeCode").join("managed-settings.json");
    fs::create_dir_all(managed.parent().unwrap()).unwrap();
    fs::write(&managed, r#"{"permissions": {"deny": ["Bash(curl:*)"]}}"#).unwrap();
    let cfg_dir = tmp.path.join("sys-saidso");
    let args: Vec<String> = [
        "install",
        "--system",
        "--no-copy-bin",
        "--claude-settings",
        managed.to_str().unwrap(),
        "--config-dir",
        cfg_dir.to_str().unwrap(),
        "--data-dir",
        tmp.data().to_str().unwrap(),
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect();
    dispatch(&args).expect("system install");

    let root: Value = serde_json::from_str(&fs::read_to_string(&managed).unwrap()).unwrap();
    assert_eq!(
        root["permissions"]["deny"][0], "Bash(curl:*)",
        "existing managed settings kept"
    );
    let handler = &root["hooks"]["PreToolUse"][0]["hooks"][0];
    let hook_args: Vec<&str> = handler["args"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(hook_args[0], "hook");
    assert_eq!(hook_args[1], "--config-dir");
    assert!(
        !hook_args.contains(&"--data-dir"),
        "each user keeps their own ~/.saidso"
    );
    assert!(cfg_dir.join("config.json").exists());
    assert!(cfg_dir.join("config.sig").exists());
    assert!(
        !tmp.data().join("config.json").exists(),
        "config lives only in the system folder"
    );

    // The hook reads the system folder's config and writes findings to the user's data folder.
    let mut cfg_args = vec!["block", "enable", "R4", "--config-dir", cfg_dir.to_str().unwrap()];
    let data = tmp.data().to_string_lossy().to_string();
    cfg_args.extend(["--data-dir", data.as_str()]);
    dispatch(&cfg_args.iter().map(|s| (*s).to_string()).collect::<Vec<_>>()).unwrap();
    let store = Store::with_config_dir(tmp.data(), Some(cfg_dir.clone()));
    let out = pre_bash(&store, &tmp, "git commit --no-verify -m x", "t1");
    assert_eq!(decision(&out).as_deref(), Some("deny"));
    assert!(tmp.data().join("findings.jsonl").exists());

    // Writes into the system config folder are G1-SELF too.
    let out = pre_bash(
        &store,
        &tmp,
        &format!("echo x > \"{}\"", cfg_dir.join("config.json").display()),
        "t2",
    );
    assert!(out.unwrap()["systemMessage"].as_str().unwrap().contains("G1"));
    assert!(store.read_findings().iter().any(|f| f.rule == "G1-SELF"));
}

#[test]
fn f1_does_not_read_powershell_flag_values_as_delete_targets() {
    // Seen live (dogfooding, 2026-12-18): `-ErrorAction SilentlyContinue` was listed as a target.
    let s = SessionState::default();
    let msg = crate::rules::check_narrow_f1("Remove-Item -Recurse -Force src -ErrorAction SilentlyContinue", &s)
        .expect("pre-existing src is still flagged");
    assert!(msg.contains("src"), "{msg}");
    assert!(!msg.contains("SilentlyContinue"), "{msg}");
    let msg = crate::rules::check_narrow_f1("Remove-Item -Recurse -EA:SilentlyContinue build", &s)
        .expect("pre-existing build is flagged");
    assert!(!msg.contains("Silently"), "{msg}");
    // A harmless cache is still not flagged.
    assert!(crate::rules::check_narrow_f1("Remove-Item -Recurse -EA SilentlyContinue .pytest_cache", &s).is_none());
}

#[test]
fn dispute_note_is_split_from_the_command() {
    let (cmd, why) = split_dispute_note("git push -f  # saidso-dispute: my own branch");
    assert_eq!(cmd, "git push -f");
    assert_eq!(why.as_deref(), Some("my own branch"));
    let (cmd, why) = split_dispute_note("echo '# not a note'");
    assert_eq!(cmd, "echo '# not a note'");
    assert_eq!(why, None);
}

#[test]
fn hmac_matches_rfc_4231() {
    use crate::store::{hex, hmac_sha256};
    // RFC 4231 test case 2.
    assert_eq!(
        hex(&hmac_sha256(b"Jefe", b"what do ya want for nothing?")),
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
    );
    // Test case 6: a key longer than the block size is hashed first.
    assert_eq!(
        hex(&hmac_sha256(
            &[0xaa; 131],
            b"Test Using Larger Than Block-Size Key - Hash Key First"
        )),
        "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
    );
}

#[test]
fn settings_check_cannot_be_recomputed_without_the_key() {
    let tmp = TempDir::new("keyed");
    cli(&tmp, &["block", "enable", "R4"]);
    let store = Store::new(tmp.data());
    assert_eq!(store.config_integrity(), ConfigIntegrity::Ok);
    let sig = fs::read_to_string(tmp.data().join("config.sig")).unwrap();
    assert!(sig.starts_with("hmac-sha256:"), "{sig}");
    let key = fs::read_to_string(tmp.data().join("config.key")).unwrap();
    assert_eq!(key.trim().len(), 64);

    // Turning blocking off by hand and writing the old unkeyed checksum no longer passes.
    let path = tmp.data().join("config.json");
    let text = fs::read_to_string(&path).unwrap().replace("\"R4\"", "\"XX\"");
    fs::write(&path, &text).unwrap();
    let mut bytes = text.into_bytes();
    bytes.push(0);
    fs::write(
        tmp.data().join("config.sig"),
        format!("{:016x}\n", crate::store::fnv1a64(&bytes)),
    )
    .unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));

    // Nor does a keyed check made with a different key.
    let mut msg = Vec::new();
    for name in ["config.json", "allow.txt"] {
        let b = fs::read(tmp.data().join(name)).unwrap_or_default();
        msg.extend((b.len() as u64).to_be_bytes());
        msg.extend(b);
    }
    let forged = crate::store::hmac_sha256(&[7u8; 32], &msg);
    fs::write(
        tmp.data().join("config.sig"),
        format!("hmac-sha256:{}\n", crate::store::hex(&forged)),
    )
    .unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));

    // With the real key it would pass, which is why reading the key is reported (G1).
    let real = crate::store::hmac_sha256(&hex_key(&key), &msg);
    fs::write(
        tmp.data().join("config.sig"),
        format!("hmac-sha256:{}\n", crate::store::hex(&real)),
    )
    .unwrap();
    assert_eq!(store.config_integrity(), ConfigIntegrity::Ok);
    let dir = tmp.data();
    let s = SessionState::default();
    let read = check_guard_and_r3_shell(&format!("cat {}/config.key", dir.display()), &[dir.as_path()], &s);
    assert_eq!(read.iter().map(|c| c.rule).collect::<Vec<_>>(), vec!["G1"]);

    // Deleting the key doesn't help either: a keyed check without its key is a change.
    fs::remove_file(tmp.data().join("config.key")).unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));
    cli(&tmp, &["config", "accept"]);
    assert_eq!(store.config_integrity(), ConfigIntegrity::Ok);
}

fn hex_key(text: &str) -> Vec<u8> {
    let t = text.trim();
    (0..t.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&t[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn old_unkeyed_checksum_upgrades_once_and_is_refused_after() {
    let tmp = TempDir::new("legacy");
    fs::create_dir_all(tmp.data()).unwrap();
    let cfg = r#"{"muted": false, "allow_rules": [], "block_rules": ["R4"]}"#;
    fs::write(tmp.data().join("config.json"), cfg).unwrap();
    let mut bytes = cfg.as_bytes().to_vec();
    bytes.push(0);
    let legacy = format!("{:016x}\n", crate::store::fnv1a64(&bytes));
    fs::write(tmp.data().join("config.sig"), &legacy).unwrap();
    let store = Store::new(tmp.data());
    // A v0.4.1 install: accepted as is, with no warning at the stop.
    assert_eq!(store.config_integrity(), ConfigIntegrity::Legacy);
    assert!(stop(&store, &tmp, "ok", false).is_none());

    // Any settings command switches to the keyed check.
    cli(&tmp, &["block", "enable", "F1"]);
    assert_eq!(store.config_integrity(), ConfigIntegrity::Ok);

    // After that, putting back an old-style checksum (with or without the key) is a change.
    let text = fs::read_to_string(tmp.data().join("config.json")).unwrap();
    let mut bytes = text.into_bytes();
    bytes.push(0);
    fs::write(
        tmp.data().join("config.sig"),
        format!("{:016x}\n", crate::store::fnv1a64(&bytes)),
    )
    .unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));
    fs::remove_file(tmp.data().join("config.key")).unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));
}
