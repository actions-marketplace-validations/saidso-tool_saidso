//! Which commands count as tests, runs and builds, and what their results mean.

use crate::rules::{Exit, analyze_command_execution, apply_post_command_state};
use crate::store::SessionState;

const TEST_PASS: &str = "test result: ok. 103 passed; 0 failed";

#[test]
fn arguments_that_mention_tests_or_paths_are_not_checks() {
    for cmd in [
        "cat tests/test_app.py",
        "pip install pytest",
        "ls ./src",
        "git commit -m \"bump jest\"",
        "grep -n missing tests/test_app.py",
        "git add tests/test_app.py",
        "cat > run_tests.sh <<EOF\npytest -q\nEOF",
        "bash -c 'cat tests/test_app.py'",
        "ls bin/test",
        "docker build -t test .",
        "docker run --name test postgres",
        "docker exec app ls tests/test_app.py",
        "docker logs test",
        "make -C test build",
        "make TARGET=test build",
        "make unit-docs",
        "cargo tree",
        "cargo +nightly test --no-run",
        "npm run units-convert",
        "npm install -w test",
        "bundle exec rake db:migrate",
        "composer require phpunit/phpunit",
    ] {
        let s = analyze_command_execution(cmd, "", Exit::Ok, &[], None);
        assert!(!s.is_test_cmd, "{cmd} counted as a test");
        assert!(!s.is_qualifying_check, "{cmd} counted as a check");
        assert_eq!(s.test_passed, None, "{cmd}");
    }
    // A failed grep is not a failed test run.
    let s = analyze_command_execution(
        "grep -n missing tests/test_app.py",
        "Exit code 1",
        Exit::Failed,
        &[],
        None,
    );
    assert!(!s.is_test_cmd);
    assert_eq!(s.test_passed, None);
    // "fix eslint" in a commit message is not a lint run.
    assert!(!analyze_command_execution("git commit -m \"fix eslint\"", "", Exit::Ok, &[], None).is_build_or_lint_only);
}

#[test]
fn real_test_and_run_commands_are_still_recognised() {
    for cmd in [
        "npx vitest run",
        "uv run pytest -q",
        "cd sub && cargo test",
        "python tests/run_tests.py",
        "./gradlew test",
        "timeout 60 npm test",
        "python -m pytest tests",
        "yarn jest --ci",
        "(cd web; npm run test:unit)",
    ] {
        let s = analyze_command_execution(cmd, "", Exit::Ok, &[], None);
        assert!(s.is_test_cmd, "{cmd} not recognised as a test");
        assert!(s.is_qualifying_check, "{cmd}");
    }
    for cmd in [
        "python app.py",
        "node server.js",
        "./bin/app --port 3000",
        "curl -s localhost:3000/health",
    ] {
        assert!(
            analyze_command_execution(cmd, "", Exit::Ok, &[], None).is_qualifying_check,
            "{cmd} not a run"
        );
    }
    assert!(analyze_command_execution("cargo test 2>&1 | tail -5", "", Exit::Ok, &[], None).check_exit_masked_by_pipe);
    assert!(analyze_command_execution("cargo clippy", "", Exit::Ok, &[], None).is_build_or_lint_only);
}

#[test]
fn an_unknown_exit_trusts_only_the_outputs_own_summary() {
    let s = analyze_command_execution("cargo test", "running 3 tests", Exit::Unknown, &[], None);
    assert_eq!(s.test_passed, None, "no summary, no exit code: unknown, not passed");
    let s = analyze_command_execution(
        "cargo test",
        "test result: FAILED. 3 passed; 1 failed",
        Exit::Unknown,
        &[],
        None,
    );
    assert_eq!(s.test_passed, Some(false));
    let s = analyze_command_execution(
        "cargo test",
        "test result: ok. 4 passed; 0 failed",
        Exit::Unknown,
        &[],
        None,
    );
    assert_eq!(s.test_passed, Some(true));
    // As before when the exit code is known.
    assert_eq!(
        analyze_command_execution("cargo test", "", Exit::Ok, &[], None).test_passed,
        Some(true)
    );
    assert_eq!(
        analyze_command_execution("cargo test", "", Exit::Failed, &[], None).test_passed,
        Some(false)
    );
    // A build with an unknown exit records no result.
    let mut session = SessionState::default();
    apply_post_command_state("cargo build", "Compiling x", Exit::Unknown, 1, None, &mut session);
    assert!(session.last_check_run.is_none());
    apply_post_command_state("cargo build", "Compiling x", Exit::Ok, 2, None, &mut session);
    assert!(session.last_check_run.as_ref().is_some_and(|r| r.passed));
}

#[test]
fn without_an_exit_code_a_crashed_run_is_not_a_check() {
    let crashed = "Traceback (most recent call last):\n  File \"main.py\", line 3\nNameError: name 'x' is not defined";
    let s = analyze_command_execution("python main.py", crashed, Exit::Unknown, &[], None);
    assert!(!s.is_qualifying_check);
    let s = analyze_command_execution("python main.py", "Hello, world", Exit::Unknown, &[], None);
    assert!(s.is_qualifying_check);
    let s = analyze_command_execution("cargo test", "running 3 tests", Exit::Unknown, &[], None);
    assert!(!s.is_qualifying_check, "a test needs its pass summary");
    assert!(crate::rules::git_commit_made("[main 1a2b3c4] fix x\n 1 file changed"));
    assert!(!crate::rules::git_commit_made(
        "husky - pre-commit hook exited with code 1"
    ));
}

#[test]
fn piped_rerun_after_a_passing_check_is_not_masked() {
    // F-0029 / F-0032: tests passed, then a piped build before the version-bump commit.
    let mut s = SessionState::default();
    apply_post_command_state("cargo test -p saidso", TEST_PASS, Exit::Ok, 1, None, &mut s);
    apply_post_command_state("cargo build --release -q 2>&1 | tail -2", "", Exit::Ok, 2, None, &mut s);
    assert!(s.last_masked_check.is_none());

    // With a code edit after the tests, the piped build is the only check of the new code. A quiet build that printed
    // nothing passed; other output leaves the result open.
    s.last_behav_edit_seq = Some(3);
    apply_post_command_state("cargo build --release -q 2>&1 | tail -2", "", Exit::Ok, 4, None, &mut s);
    assert!(s.last_masked_check.is_none());
    apply_post_command_state(
        "cargo build 2>&1 | tail -2",
        "   Compiling x",
        Exit::Ok,
        5,
        None,
        &mut s,
    );
    assert!(s.last_masked_check.is_some());

    // With nothing run before, a piped test still counts as masked.
    let mut fresh = SessionState::default();
    apply_post_command_state("cargo test 2>&1 | tail -5", "", Exit::Ok, 1, None, &mut fresh);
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
        None,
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
        None,
    );
    assert!(sum.check_exit_hidden);
    assert!(!sum.check_exit_masked_by_pipe);

    // F-0025: the same check ran again without a pipe as the last check.
    let sum = analyze_command_execution(
        "cargo clippy --message-format=short 2>&1 | grep -E 'warning:' | head; cargo clippy -q",
        "",
        Exit::Ok,
        &[],
        None,
    );
    assert!(!sum.check_exit_masked_by_pipe);

    // A piped check that is the last one stays masked.
    let sum = analyze_command_execution("cargo fmt --check; cargo test 2>&1 | tail -5", "", Exit::Ok, &[], None);
    assert!(sum.check_exit_masked_by_pipe);
}
