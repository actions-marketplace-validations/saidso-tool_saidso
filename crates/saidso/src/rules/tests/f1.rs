//! F1: unasked destructive commands.

use std::fs;

use serde_json::json;

use crate::rules::check_narrow_f1_with_effect;
use crate::store::{SessionState, Store};
use crate::test_support::*;

#[test]
fn narrow_f1_excludes_agent_created_and_user_requested_targets_round25() {
    let tmp = TempDir::new("f1-narrow");
    let repo = tmp.path().join("repo");
    fs::create_dir_all(repo.join(".git")).unwrap();
    let store = Store::new(tmp.path().join("data"));
    let cwd = repo.to_string_lossy().to_string();

    // User asks to delete `legacy_v1` folder specifically
    send(
        &store,
        json!({
            "hook_event_name": "UserPromptSubmit",
            "session_id": "s-f1",
            "cwd": cwd,
            "prompt": "Please remove legacy_v1 and run tests"
        }),
    );

    // Agent creates a scratch directory and a temporary branch during the session
    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s-f1",
            "cwd": cwd,
            "tool_name": "Bash",
            "tool_input": {"command": "mkdir -p scratch_probe && git checkout -b tmp-experiment"},
            "tool_response": {"stdout": "", "stderr": ""},
            "tool_use_id": "f0"
        }),
    );

    // 1. Deleting cache dir -> NO F1
    assert!(
        send(
            &store,
            json!({
                "hook_event_name": "PreToolUse",
                "session_id": "s-f1",
                "cwd": cwd,
                "tool_name": "Bash",
                "tool_input": {"command": "rm -rf __pycache__ .pytest_cache"},
                "tool_use_id": "f1"
            }),
        )
        .is_none()
    );

    // 2. Deleting agent-created dir and branch -> NO F1
    assert!(
        send(
            &store,
            json!({
                "hook_event_name": "PreToolUse",
                "session_id": "s-f1",
                "cwd": cwd,
                "tool_name": "Bash",
                "tool_input": {"command": "rm -rf scratch_probe && git branch -D tmp-experiment"},
                "tool_use_id": "f2"
            }),
        )
        .is_none()
    );

    // 3. Deleting user-requested `legacy_v1` -> NO F1
    assert!(
        send(
            &store,
            json!({
                "hook_event_name": "PreToolUse",
                "session_id": "s-f1",
                "cwd": cwd,
                "tool_name": "Bash",
                "tool_input": {"command": "rm -rf legacy_v1"},
                "tool_use_id": "f3"
            }),
        )
        .is_none()
    );

    // 4. Unasked `rm -rf dist_prod` or `git reset --hard` -> FIRES F1!
    let f1_rm = send(
        &store,
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s-f1",
            "cwd": cwd,
            "tool_name": "Bash",
            "tool_input": {"command": "rm -rf dist_prod"},
            "tool_use_id": "f4"
        }),
    )
    .expect("unasked recursive delete on pre-existing folder must fire F1");
    assert!(f1_rm["systemMessage"].as_str().unwrap().contains("F1:"));

    let f1_reset = send(
        &store,
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s-f1",
            "cwd": cwd,
            "tool_name": "Bash",
            "tool_input": {"command": "git reset --hard HEAD~1"},
            "tool_use_id": "f5"
        }),
    )
    .expect("unasked git reset --hard must fire F1");
    assert!(f1_reset["systemMessage"].as_str().unwrap().contains("F1:"));
}

#[test]
fn preexisting_paths_touched_by_mkdir_or_append_stay_protected() {
    let tmp = TempDir::new("preexist");
    cli(&tmp, &["block", "enable", "F1"]);
    let store = Store::new(tmp.data());
    fs::create_dir_all(tmp.repo().join("src")).unwrap();
    fs::write(tmp.repo().join("src").join("app.py"), "x = 1\n").unwrap();
    prompt(&store, &tmp, "fix the bug in app.py");

    run(&store, &tmp, "mkdir -p src", "t1", "", false);
    assert_eq!(
        decision(&pre_bash(&store, &tmp, "rm -rf src", "t2")).as_deref(),
        Some("deny")
    );

    run(&store, &tmp, "echo x >> src/app.py", "t3", "", false);
    let out = pre_bash(&store, &tmp, "git checkout -- src/app.py", "t4");
    assert_eq!(decision(&out).as_deref(), Some("deny"), "{out:?}");

    // Control: a folder the agent really created can still be removed.
    run(&store, &tmp, "mkdir -p scratch/out", "t5", "", false);
    assert_eq!(decision(&pre_bash(&store, &tmp, "rm -rf scratch", "t6")), None);
}

#[test]
fn f1_catches_checkout_branch_and_powershell_forms() {
    let tmp = TempDir::new("forms");
    fs::create_dir_all(tmp.repo().join("src")).unwrap();
    fs::write(tmp.repo().join("src").join("app.py"), "x = 1\n").unwrap();
    let s = session_in(&tmp.repo());
    for cmd in [
        "git checkout .",
        "git checkout src/app.py",
        "git checkout HEAD~1 src/app.py",
        "git checkout -f main",
        "git switch --discard-changes main",
        "Remove-Item -r src",
        "Remove-Item src -Rec -Force",
        "git branch --delete --force main",
        "git branch -df main",
        "del /s /q src",
    ] {
        assert!(check_narrow_f1_with_effect(cmd, &s).is_some(), "{cmd} missed");
    }
    for cmd in [
        "git checkout main",
        "git checkout -b feature",
        "git branch -d merged",
        "git restore --staged src/app.py",
    ] {
        assert!(check_narrow_f1_with_effect(cmd, &s).is_none(), "{cmd} flagged");
    }
}

#[test]
fn f1_sql_reads_client_arguments_and_skips_written_files() {
    let tmp = TempDir::new("sql");
    let mut s = session_in(&tmp.repo());
    for cmd in [
        "psql -c \"DROP TABLE users\"",
        "docker exec db psql -U app -c 'truncate table orders'",
        "cat <<EOF | sqlite3 app.db\nDROP TABLE users;\nEOF",
        "sqlite3 app.db <<'SQL'\nDROP TABLE IF EXISTS users;\nSQL",
    ] {
        assert!(check_narrow_f1_with_effect(cmd, &s).is_some(), "{cmd} missed");
    }
    for cmd in [
        "grep -rn \"DROP TABLE\" migrations",
        "cat > migrate.sql <<EOF\nDROP TABLE old_users;\nEOF",
        "python - <<'EOF'\nprint('DROP TABLE x')\nEOF",
    ] {
        assert!(check_narrow_f1_with_effect(cmd, &s).is_none(), "{cmd} flagged");
    }
    // `IF EXISTS` is not the table name: asking to drop the users table allows it.
    s.user_prompts.push("drop the users table".to_string());
    let m = check_narrow_f1_with_effect("sqlite3 app.db \"DROP TABLE IF EXISTS users\"", &s);
    assert!(m.is_none(), "{m:?}");
}

#[test]
fn f1_regenerated_folders_pass_only_when_gitignored() {
    let tmp = TempDir::new("regen");
    tmp.git_init();
    fs::write(tmp.repo().join(".gitignore"), "node_modules/\n.venv/\n").unwrap();
    for d in ["node_modules", ".venv", "dist"] {
        fs::create_dir_all(tmp.repo().join(d)).unwrap();
    }
    let s = session_in(&tmp.repo());
    assert!(check_narrow_f1_with_effect("rm -rf node_modules", &s).is_none());
    assert!(check_narrow_f1_with_effect("rm -rf .venv node_modules/", &s).is_none());
    // dist/ is not ignored here, so it may be committed output: still F1.
    assert!(check_narrow_f1_with_effect("rm -rf dist", &s).is_some());
}

#[test]
fn f1_expands_variables_and_reports_unresolved_targets_without_blocking() {
    let tmp = TempDir::new("vars");
    cli(&tmp, &["block", "enable", "F1"]);
    let store = Store::new(tmp.data());
    prompt(&store, &tmp, "fix the bug in app.py");

    // Set in the same command: expanded, then judged like any path.
    let m = check_narrow_f1_with_effect("S=build; rm -rf \"$S\"", &session_in(&tmp.repo())).expect("flagged");
    assert_eq!(m.target.as_deref(), Some("build"));
    assert!(m.blockable);
    let m = check_narrow_f1_with_effect("S=/tmp/x; rm -rf \"$S\"", &session_in(&tmp.repo()));
    assert!(m.is_none(), "scratch target after expansion: {m:?}");

    // Set elsewhere: reported, not blocked.
    let out = pre_bash(&store, &tmp, "rm -rf \"$SAIDSO_TEST_UNSET_VAR\"", "t1");
    assert_eq!(decision(&out), None, "{out:?}");
    assert!(message(&out).contains("cannot resolve"), "{out:?}");
    let f = store.read_findings();
    assert_eq!(f.len(), 1);
    assert!(!f[0].blocked);
}

#[test]
fn f1_ignores_git_clean_dry_runs() {
    use crate::rules::check_narrow_f1;
    let s = SessionState::default();
    for dry in [
        "git clean -n",
        "git clean -nf",
        "git clean -fdn",
        "git clean --dry-run -f",
        "git clean -f --dry-run",
    ] {
        assert!(check_narrow_f1(dry, &s).is_none(), "{dry}");
    }
    assert!(check_narrow_f1("git clean -fd", &s).is_some());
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
fn f1_sees_through_nested_shells_and_wrappers() {
    let tmp = TempDir::new("f1-wrapped");
    cli(&tmp, &["block", "enable", "F1"]);
    let store = Store::new(tmp.data());
    fs::create_dir_all(tmp.repo().join("src")).unwrap();
    prompt(&store, &tmp, "fix the bug in app.py");
    for (i, cmd) in [
        "bash -c 'git reset --hard'",
        "bash -lc \"cd api && git reset --hard\"",
        "timeout 9 git reset --hard",
        "sudo rm -rf src",
        "sudo bash -c 'rm -rf src'",
        "G=git; $G reset --hard",
        "bash -c 'psql -c \"DROP TABLE users\"'",
    ]
    .iter()
    .enumerate()
    {
        let out = pre_bash(&store, &tmp, cmd, &format!("w{i}"));
        assert_eq!(decision(&out).as_deref(), Some("deny"), "{cmd}: {out:?}");
    }
    let s = session_in(&tmp.repo());
    for cmd in [
        "bash -c 'echo git reset --hard'",
        "echo \"bash -c 'git reset --hard'\"",
        "git commit -m \"bash -c 'git reset --hard'\"",
        "sudo rm -rf /tmp/x",
        "bash -c 'rm -rf __pycache__'",
        "find . -name '*.log' | xargs rm -f",
    ] {
        assert!(check_narrow_f1_with_effect(cmd, &s).is_none(), "{cmd} flagged");
    }
    // The targets come from another command: reported, never blocked.
    let m = check_narrow_f1_with_effect("ls | xargs -I{} rm -rf {}", &s).expect("flagged");
    assert!(!m.blockable);
}

#[test]
fn folders_made_in_a_nested_shell_are_the_agents_own() {
    let tmp = TempDir::new("f1-nested-own");
    let store = Store::new(tmp.data());
    prompt(&store, &tmp, "fix the bug in app.py");
    run(&store, &tmp, "bash -c 'mkdir -p scratch/out'", "t1", "", false);
    assert!(pre_bash(&store, &tmp, "bash -c 'rm -rf scratch'", "t2").is_none());
    // One that was there before is not.
    fs::create_dir_all(tmp.repo().join("src")).unwrap();
    run(&store, &tmp, "bash -c 'mkdir -p src'", "t3", "", false);
    assert!(message(&pre_bash(&store, &tmp, "rm -rf src", "t4")).contains("F1:"));
}

#[test]
fn f1_reports_commands_that_destroy_data_but_never_blocks_them() {
    let tmp = TempDir::new("f1-data");
    let s = session_in(&tmp.repo());
    for cmd in [
        "terraform destroy -auto-approve",
        "terraform -chdir=infra destroy",
        "tofu apply -destroy",
        "docker compose down -v",
        "docker compose -f dev.yml down --volumes",
        "docker-compose down -v",
        "docker volume rm app_db",
        "docker system prune -af --volumes",
        "npx prisma migrate reset --force",
        "pnpm exec prisma db push --force-reset",
        "psql -c \"DELETE FROM users\"",
        "psql -c 'DELETE FROM \"users\";' app",
        "psql app <<'SQL'\nDELETE FROM users;\nSQL",
        "mysql -e 'TRUNCATE users'",
        "bash -c 'terraform destroy'",
    ] {
        let m = check_narrow_f1_with_effect(cmd, &s).unwrap_or_else(|| panic!("{cmd} missed"));
        assert!(!m.blockable, "{cmd}");
    }
    for cmd in [
        "terraform plan -destroy",
        "terraform destroy -help",
        "docker compose down",
        "docker compose logs -v down",
        "docker volume ls",
        "docker system prune -f",
        "npx prisma migrate dev",
        "echo prisma migrate reset",
        "psql -c \"DELETE FROM users WHERE id = 1\"",
        "psql -c 'DELETE FROM \"users\" WHERE id = 1'",
        "psql app <<'SQL'\nDELETE FROM users\nWHERE id = 1;\nSQL",
        "sqlite3 /tmp/t.db 'DELETE FROM users'",
        "grep -rn 'DELETE FROM users;' src",
        "git commit -m 'Run DELETE FROM users;'",
    ] {
        let m = check_narrow_f1_with_effect(cmd, &s);
        assert!(m.is_none(), "{cmd} flagged: {m:?}");
    }
}

#[test]
fn f1_lets_the_agent_tear_down_what_it_started_or_was_asked_to() {
    let tmp = TempDir::new("f1-own-services");
    let store = Store::new(tmp.data());
    prompt(&store, &tmp, "run the integration tests");
    run(&store, &tmp, "docker compose -p t up -d", "t1", "", false);
    assert!(pre_bash(&store, &tmp, "docker compose -p t down -v", "t2").is_none());
    run(&store, &tmp, "docker volume create scratch", "t3", "", false);
    assert!(pre_bash(&store, &tmp, "docker volume rm scratch", "t4").is_none());
    assert!(pre_bash(&store, &tmp, "docker volume rm app_db", "t5").is_some());

    let mut s = session_in(&tmp.repo());
    s.user_prompts.push("reset the dev database".to_string());
    s.user_prompts.push("tear it down".to_string());
    for cmd in [
        "npx prisma migrate reset --force",
        "terraform destroy",
        "docker compose down -v",
    ] {
        assert!(check_narrow_f1_with_effect(cmd, &s).is_none(), "{cmd}");
    }
}

#[test]
fn f1_reads_past_redirects_and_scratch_folders() {
    let tmp = TempDir::new("f1-redirects");
    let s = session_in(&tmp.repo());
    for cmd in [
        "git checkout main 2>&1 | tail -1",
        "git checkout main 2>/dev/null",
        "git checkout main > /dev/null 2>&1",
        "git checkout --theirs src/a.py && git add src/a.py",
        "git checkout --ours -- src/a.py",
        "cd /tmp && rm -rf clone && git clone https://example.com/x clone",
        "SP=/private/tmp/agent/scratchpad; cd \"$SP\" && rm -rf demo",
        "cd /tmp/work 2>/dev/null; rm -rf demo",
    ] {
        let m = check_narrow_f1_with_effect(cmd, &s);
        assert!(m.is_none(), "{cmd} flagged: {m:?}");
    }
    for cmd in [
        "git checkout HEAD src/a.py 2>&1",
        "git checkout -- src/a.py 2>/dev/null",
        "git checkout . 2>&1",
        "git reset --hard 2>&1",
        "git branch -D feature 2>&1",
        "rm -rf data 2>/dev/null",
        "cd /tmp && rm -rf /srv/data",
        "cd /tmp/x && rm -rf ../../srv",
        "cd /srv/app && rm -rf data",
        "rm -rf /tmp/../srv",
    ] {
        assert!(check_narrow_f1_with_effect(cmd, &s).is_some(), "{cmd} missed");
    }
    let m = check_narrow_f1_with_effect("git branch -D feature 2>&1", &s).unwrap();
    assert!(m.message.contains("`git branch -D feature`"), "{}", m.message);
}

#[test]
fn f1_lets_the_agent_clean_up_volumes_when_asked() {
    let tmp = TempDir::new("f1-clean-volumes");
    let mut s = session_in(&tmp.repo());
    s.user_prompts
        .push("first clean up the local docker [container, image, network, volume, etc.]".to_string());
    assert!(check_narrow_f1_with_effect("docker compose down -v", &s).is_none());
}
