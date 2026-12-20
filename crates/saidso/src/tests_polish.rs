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

#[test]
fn hook_binaries_are_read_from_every_agents_hooks_format() {
    use crate::agents::Agent;
    use crate::install::{InstallScope, hook_binaries, install_agent_hooks, install_hooks};
    use crate::store::Store;

    let tmp = std::env::temp_dir().join(format!("saidso-polish-bins-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let store = Store::with_config_dir(tmp.join("data"), None);
    // A path with a space, as on Windows under a user name with a space.
    let exe = tmp
        .join("my bin")
        .join(if cfg!(windows) { "saidso.exe" } else { "saidso" });
    fs::create_dir_all(exe.parent().unwrap()).unwrap();
    fs::write(&exe, b"").unwrap();
    let want = exe.to_string_lossy().to_string();

    let claude = tmp.join("settings.json");
    install_hooks(&store, &claude, &exe, InstallScope::User).unwrap();
    assert_eq!(hook_binaries(Agent::Claude, &claude), vec![want.clone()]);

    for agent in [Agent::Codex, Agent::Copilot, Agent::Cursor] {
        let file = tmp.join(format!("{}.json", agent.id()));
        install_agent_hooks(agent, &store, &file, &exe).unwrap();
        let bins = hook_binaries(agent, &file);
        assert_eq!(bins.len(), 1, "{agent:?}: {bins:?}");
        // On Windows the command line may use the 8.3 short form of a path with a space.
        assert!(
            bins[0] == want || std::path::Path::new(&bins[0]).canonicalize().ok() == exe.canonicalize().ok(),
            "{agent:?}: {bins:?}"
        );
    }
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn doctor_reads_a_binarys_version() {
    // A non-saidso program fails the version check instead of passing it.
    let not_saidso = if cfg!(windows) { "cmd" } else { "true" };
    assert!(crate::doctor::binary_version(std::path::Path::new(not_saidso)).is_err());
}

#[test]
fn agent_all_is_removed_and_refuses_explicit_files() {
    let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(
        crate::without_agent_all(&args(&["--agent", "all", "--project"])).unwrap(),
        args(&["--project"])
    );
    assert!(crate::without_agent_all(&args(&["--agent", "all", "--hooks-file", "x.json"])).is_err());
}

#[test]
fn a_saidso_folder_inside_a_temp_folder_is_not_saidsos_own() {
    let dir = Path::new("/home/u/.saidso");
    let s = SessionState::default();
    let self_hit = |cmd: &str| {
        check_guard_and_r3_shell(cmd, &[dir], &s)
            .iter()
            .any(|c| c.rule.starts_with("G1"))
    };
    // Issue #21 (F-0049): a fake HOME under $TEMP for testing the plugin's hook script.
    assert!(!self_hit(
        r#"T="$TEMP/saidso-launcher-test"; mkdir -p "$T/home/.saidso/bin"; printf 'x' > "$T/home/.saidso/bin/saidso"; chmod +x "$T/home/.saidso/bin/saidso""#
    ));
    assert!(!self_hit(r#"X=$(mktemp -d); mkdir -p "$X/.saidso/bin""#));
    assert!(!self_hit("mkdir -p /tmp/t/.saidso && touch /tmp/t/.saidso/config.json"));
    assert!(!self_hit("rm -rf ${TMPDIR}/case/.saidso"));
    assert!(!self_hit(r"Remove-Item -Recurse $env:TEMP\t\.saidso"));

    // saidso's real folder is still caught, by home reference, full path, or anything unresolved.
    assert!(self_hit("rm -rf ~/.saidso"));
    assert!(self_hit("rm -rf $HOME/.saidso/findings.jsonl"));
    assert!(self_hit("echo x > /home/u/.saidso/config.json"));
    assert!(self_hit(r#"rm -rf "$UNKNOWN/.saidso""#));
    assert!(self_hit("cd ~ && rm -rf ./.saidso"));
    // A variable or temp name doesn't hide it.
    assert!(self_hit("T=$HOME; rm -rf $T/.saidso"));
    assert!(self_hit("TEMP=$HOME; rm -rf $TEMP/.saidso"));
    assert!(self_hit("rm -rf $TEMP/../../home/u/.saidso"));
    assert!(self_hit(r#"T="$TEMP/x"; rm -rf "$T/../../.saidso""#));
    // A temp path elsewhere in the command doesn't excuse the real one.
    assert!(self_hit("mkdir -p /tmp/t/.saidso; rm -rf ~/.saidso"));
}
