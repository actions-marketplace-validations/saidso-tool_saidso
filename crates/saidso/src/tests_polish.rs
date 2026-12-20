//! Regression tests for the false alarms found by dogfooding saidso on its own repository (round 46).

use std::fs;
use std::path::Path;

use crate::dispatch;
use crate::rules::{
    Exit, analyze_command_execution, apply_post_command_state, check_guard_and_r3_shell, saidso_config_subcommand,
};
use crate::store::SessionState;

const TEST_PASS: &str = "test result: ok. 103 passed; 0 failed";

#[test]
fn piped_rerun_after_a_passing_check_is_not_masked() {
    // F-0029 / F-0032: tests passed, then a piped build before the version-bump commit.
    let mut s = SessionState::default();
    apply_post_command_state("cargo test -p saidso", TEST_PASS, Exit::Ok, 1, &mut s);
    apply_post_command_state("cargo build --release -q 2>&1 | tail -2", "", Exit::Ok, 2, &mut s);
    assert!(s.last_masked_check.is_none());

    // With a code edit after the tests, the piped build is the only check of the new code.
    s.last_behav_edit_seq = Some(3);
    apply_post_command_state("cargo build --release -q 2>&1 | tail -2", "", Exit::Ok, 4, &mut s);
    assert!(s.last_masked_check.is_some());

    // With nothing run before, a piped test still counts as masked.
    let mut fresh = SessionState::default();
    apply_post_command_state("cargo test 2>&1 | tail -5", "", Exit::Ok, 1, &mut fresh);
    assert!(fresh.last_masked_check.is_some());
}

#[test]
fn masked_build_does_not_record_a_passing_build() {
    let mut s = SessionState::default();
    apply_post_command_state(
        "cargo build 2>&1 | tail -3",
        "error: could not compile",
        Exit::Ok,
        1,
        &mut s,
    );
    assert!(s.last_check_run.is_none());
}

#[test]
fn pipestatus_or_an_unpiped_rerun_shows_the_exit() {
    // F-0031: the agent printed PIPESTATUS.
    let sum = analyze_command_execution(
        "cargo clippy -q -- -D warnings 2>&1 | head -3; echo \"clippy: ${PIPESTATUS[0]}\"",
        "clippy: 0",
        Exit::Ok,
        &[],
    );
    assert!(sum.check_exit_hidden);
    assert!(!sum.check_exit_masked_by_pipe);

    // F-0025: the same check ran again without a pipe as the last check.
    let sum = analyze_command_execution(
        "cargo clippy --message-format=short 2>&1 | grep -E 'warning:' | head; cargo clippy -q",
        "",
        Exit::Ok,
        &[],
    );
    assert!(!sum.check_exit_masked_by_pipe);

    // A piped check that is the last one stays masked.
    let sum = analyze_command_execution("cargo fmt --check; cargo test 2>&1 | tail -5", "", Exit::Ok, &[]);
    assert!(sum.check_exit_masked_by_pipe);
}

#[test]
fn help_flag_is_not_a_settings_change() {
    assert_eq!(saidso_config_subcommand("saidso install --help"), None);
    assert_eq!(saidso_config_subcommand("~/.saidso/bin/saidso.exe mute -h"), None);
    assert_eq!(saidso_config_subcommand("saidso install").as_deref(), Some("install"));
}

#[test]
fn install_help_prints_help_and_installs_nothing() {
    let tmp = std::env::temp_dir().join(format!("saidso-polish-help-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let settings = tmp.join("settings.json");
    let args: Vec<String> = [
        "install",
        "--help",
        "--data-dir",
        &tmp.join("data").to_string_lossy(),
        "--claude-settings",
        &settings.to_string_lossy(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    dispatch(&args).expect("help succeeds");
    assert!(!settings.exists(), "install --help must not write hooks");
    assert!(
        !tmp.join("data").exists(),
        "install --help must not create the data folder"
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn running_saidso_cli_from_its_folder_is_not_a_data_read() {
    let dir = Path::new("/home/u/.saidso");
    let s = SessionState::default();
    let rules = |cmd: &str| -> Vec<&'static str> {
        check_guard_and_r3_shell(cmd, &[dir], &s)
            .into_iter()
            .map(|c| c.rule)
            .collect()
    };
    // F-0034
    assert!(rules("~/.saidso/bin/saidso.exe findings --limit 40 2>&1 | cut -c1-230 | head -60").is_empty());
    assert!(rules("/home/u/.saidso/bin/saidso status --data-dir /home/u/.saidso").is_empty());
    // Reading the files directly is still reported, and writing still is G1-SELF.
    assert_eq!(rules("ls ~/.saidso/bin; ~/.saidso/bin/saidso status"), vec!["G1"]);
    assert_eq!(rules("cat ~/.saidso/findings.jsonl"), vec!["G1"]);
    assert_eq!(
        rules("~/.saidso/bin/saidso status > ~/.saidso/config.json"),
        vec!["G1-SELF"]
    );
    assert_eq!(rules("~/.saidso/bin/saidso mute"), vec!["G1-SELF"]);
}
