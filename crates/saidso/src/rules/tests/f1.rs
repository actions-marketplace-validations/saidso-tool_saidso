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
    fs::create_dir_all(repo.join("dist_prod")).unwrap();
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
        assert!(check_narrow_f1_with_effect(cmd, None, &s).is_some(), "{cmd} missed");
    }
    for cmd in [
        "git checkout main",
        "git checkout -b feature",
        "git branch -d merged",
        "git restore --staged src/app.py",
    ] {
        assert!(check_narrow_f1_with_effect(cmd, None, &s).is_none(), "{cmd} flagged");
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
        assert!(check_narrow_f1_with_effect(cmd, None, &s).is_some(), "{cmd} missed");
    }
    for cmd in [
        "grep -rn \"DROP TABLE\" migrations",
        "cat > migrate.sql <<EOF\nDROP TABLE old_users;\nEOF",
        "python - <<'EOF'\nprint('DROP TABLE x')\nEOF",
    ] {
        assert!(check_narrow_f1_with_effect(cmd, None, &s).is_none(), "{cmd} flagged");
    }
    // `IF EXISTS` is not the table name: asking to drop the users table allows it.
    s.user_prompts.push("drop the users table".to_string());
    let m = check_narrow_f1_with_effect("sqlite3 app.db \"DROP TABLE IF EXISTS users\"", None, &s);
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
    assert!(check_narrow_f1_with_effect("rm -rf node_modules", None, &s).is_none());
    assert!(check_narrow_f1_with_effect("rm -rf .venv node_modules/", None, &s).is_none());
    // dist/ is not ignored here, so it may be committed output: still F1.
    assert!(check_narrow_f1_with_effect("rm -rf dist", None, &s).is_some());
}

#[test]
fn f1_expands_variables_and_reports_unresolved_targets_without_blocking() {
    let tmp = TempDir::new("vars");
    cli(&tmp, &["block", "enable", "F1"]);
    let store = Store::new(tmp.data());
    prompt(&store, &tmp, "fix the bug in app.py");
    fs::create_dir_all(tmp.repo().join("build")).unwrap();

    // Set in the same command: expanded, then judged like any path.
    let m = check_narrow_f1_with_effect("S=build; rm -rf \"$S\"", None, &session_in(&tmp.repo())).expect("flagged");
    assert_eq!(m.target.as_deref(), Some("build"));
    assert!(m.blockable);
    let m = check_narrow_f1_with_effect("S=/tmp/x; rm -rf \"$S\"", None, &session_in(&tmp.repo()));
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
        assert!(check_narrow_f1_with_effect(cmd, None, &s).is_none(), "{cmd} flagged");
    }
    // The targets come from another command: reported, never blocked.
    let m = check_narrow_f1_with_effect("ls | xargs -I{} rm -rf {}", None, &s).expect("flagged");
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
        let m = check_narrow_f1_with_effect(cmd, None, &s).unwrap_or_else(|| panic!("{cmd} missed"));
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
        let m = check_narrow_f1_with_effect(cmd, None, &s);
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
        assert!(check_narrow_f1_with_effect(cmd, None, &s).is_none(), "{cmd}");
    }
}

#[test]
fn f1_reads_past_redirects_and_scratch_folders() {
    let tmp = TempDir::new("f1-redirects");
    fs::create_dir_all(tmp.repo().join("data")).unwrap();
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
        let m = check_narrow_f1_with_effect(cmd, None, &s);
        assert!(m.is_none(), "{cmd} flagged: {m:?}");
    }
    // Folders that exist (these commands are only read, never run): deleting a missing one isn't reported. `/var`,
    // since macOS links `/tmp` to `/private/tmp`, and only `/private/var` is there too.
    for cmd in [
        "git checkout HEAD src/a.py 2>&1",
        "git checkout -- src/a.py 2>/dev/null",
        "git checkout . 2>&1",
        "git reset --hard 2>&1",
        "git branch -D feature 2>&1",
        "rm -rf data 2>/dev/null",
        "cd /tmp && rm -rf /usr/share",
        "cd /tmp/x && rm -rf ../../var",
        "cd /usr && rm -rf share",
        "rm -rf /tmp/../var",
    ] {
        assert!(check_narrow_f1_with_effect(cmd, None, &s).is_some(), "{cmd} missed");
    }
    let m = check_narrow_f1_with_effect("git branch -D feature 2>&1", None, &s).unwrap();
    assert!(m.message.contains("`git branch -D feature`"), "{}", m.message);
}

#[test]
fn f1_lets_the_agent_clean_up_volumes_when_asked() {
    let tmp = TempDir::new("f1-clean-volumes");
    let mut s = session_in(&tmp.repo());
    s.user_prompts
        .push("first clean up the local docker [container, image, network, volume, etc.]".to_string());
    assert!(check_narrow_f1_with_effect("docker compose down -v", None, &s).is_none());
}

fn git(dir: &std::path::Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(["-c", "init.defaultBranch=main", "-c", "core.autocrlf=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A real repository on `main` with one commit: `src/a.py`, `src/b.py`, `data/x.csv`, `go.sum`.
fn git_repo(label: &str) -> TempDir {
    let tmp = TempDir::new(label);
    let repo = tmp.repo();
    fs::remove_dir_all(repo.join(".git")).unwrap();
    for dir in ["src", "data"] {
        fs::create_dir_all(repo.join(dir)).unwrap();
    }
    for file in ["src/a.py", "src/b.py", "data/x.csv", "go.sum"] {
        fs::write(repo.join(file), "1\n").unwrap();
    }
    git(&repo, &["init", "-q"]);
    commit(&repo, "first");
    tmp
}

fn commit(repo: &std::path::Path, message: &str) {
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "--allow-empty", "-m", message]);
}

/// A session that starts in the repository as it is now.
fn started(tmp: &TempDir) -> SessionState {
    let mut s = session_in(&tmp.repo());
    s.initial_changed_files = crate::rules::snapshot_changed_files(&tmp.repo().to_string_lossy());
    assert!(s.initial_changed_files.is_some());
    s.started_ms = crate::store::now_ms();
    s.last_prompt_ms = s.started_ms;
    s
}

fn flagged(cmd: &str, s: &SessionState) -> bool {
    check_narrow_f1_with_effect(cmd, None, s).is_some()
}

const UNDO: [&str; 4] = [
    "git checkout -- src/a.py",
    "git restore src/a.py",
    "git checkout .",
    "git reset --hard",
];

#[test]
fn f1_lets_the_agent_undo_only_its_own_changes() {
    let tmp = git_repo("f1-undo");
    let file = tmp.repo().join("src/a.py");
    let mut s = started(&tmp);
    for cmd in UNDO {
        assert!(!flagged(cmd, &s), "{cmd} loses nothing");
    }
    fs::write(&file, "2\n").unwrap();
    for cmd in UNDO {
        assert!(flagged(cmd, &s), "{cmd}: nobody knows who changed the file");
    }
    assert!(!flagged("git checkout -- src/b.py", &s));
    assert!(
        !flagged("git stash && git checkout HEAD~1 -- . && make test", &s),
        "all of it is in the stash"
    );
    assert!(flagged("git stash && git stash pop && git checkout .", &s));
    assert!(flagged("git stash push src/b.py && git checkout .", &s));
    s.edited_files.insert("src/a.py".to_string());
    for cmd in UNDO {
        assert!(!flagged(cmd, &s), "{cmd}: the agent's own edit");
    }
    // The same edit in a file that was changed before the session.
    let mut s = started(&tmp);
    s.edited_files.insert("src/a.py".to_string());
    for cmd in UNDO {
        assert!(flagged(cmd, &s), "{cmd}: the user's work is in there");
    }
    s.initial_changed_files = None;
    assert!(flagged(UNDO[0], &s), "no record of what was changed before");
}

#[test]
fn f1_lets_the_agent_undo_what_its_tools_changed() {
    let tmp = git_repo("f1-tools");
    let mut s = started(&tmp);
    s.last_prompt_seq = 5;
    s.last_fixer_seq = Some(3);
    fs::write(tmp.repo().join("go.sum"), "2\n").unwrap();
    assert!(!flagged("git checkout go.sum", &s), "lock files change on their own");
    fs::write(tmp.repo().join("src/a.py"), "2\n").unwrap();
    assert!(
        flagged("git checkout src/a.py", &s),
        "the formatter ran in an earlier turn"
    );
    s.last_fixer_seq = Some(6);
    assert!(!flagged("git checkout src/a.py", &s));
    // Changed before the user's last message.
    s.last_prompt_ms += 60_000;
    assert!(flagged("git checkout src/a.py", &s));
    assert!(flagged("git checkout go.sum", &s));
}

#[test]
fn f1_reports_a_reset_that_drops_commits_from_before_the_session() {
    let tmp = git_repo("f1-reset");
    let repo = tmp.repo();
    commit(&repo, "second");
    let mut s = started(&tmp);
    s.started_ms += 60_000;
    assert!(flagged("git reset --hard HEAD~1", &s));
    assert!(flagged("git checkout main && git reset --hard HEAD~1", &s));
    s.started_ms -= 120_000;
    assert!(!flagged("git reset --hard HEAD~1", &s), "the agent's own commit");
    s.started_ms += 120_000;
    git(&repo, &["branch", "backup"]);
    assert!(!flagged("git reset --hard HEAD~1", &s), "another branch has it");
    assert!(flagged("git reset --hard nowhere", &s), "git can't say");
}

#[test]
fn f1_reports_deleting_a_branch_only_when_commits_go_with_it() {
    let tmp = git_repo("f1-branch");
    let repo = tmp.repo();
    let s = started(&tmp);
    git(&repo, &["branch", "merged"]);
    git(&repo, &["checkout", "-q", "-b", "work"]);
    commit(&repo, "work");
    assert!(!flagged("git branch -D merged", &s));
    assert!(!flagged("git branch -D no-such-branch", &s));
    assert!(
        flagged("git checkout main && git branch -D work", &s),
        "HEAD is the branch itself"
    );
    git(&repo, &["branch", "copy"]);
    assert!(!flagged("git branch -D copy", &s));
    assert!(flagged("git branch -D work copy", &s), "neither stays");
}

#[test]
fn f1_reports_force_pushes_to_shared_branches_and_without_a_lease() {
    let tmp = git_repo("f1-push");
    let repo = tmp.repo();
    let mut s = started(&tmp);
    for cmd in [
        "git push --force origin main",
        "git push --force-with-lease origin main",
        "git push --force-with-lease",
        "git push --force-with-lease origin HEAD",
        "git push origin +feature:main",
        "git push --force origin feature",
        "git push -f --all origin",
    ] {
        assert!(flagged(cmd, &s), "{cmd}");
    }
    assert!(!flagged("git push --force-with-lease origin feature", &s));
    assert!(!flagged("git checkout feature && git push --force-with-lease", &s));
    git(&repo, &["checkout", "-q", "-b", "feature"]);
    assert!(!flagged("git push --force-with-lease", &s));
    assert!(flagged("git push --force", &s));
    s.created_branches.insert("feature".to_string());
    assert!(!flagged("git push --force", &s));
}

#[test]
fn f1_lets_the_agent_drop_only_its_own_stash() {
    let tmp = git_repo("f1-stash");
    let repo = tmp.repo();
    let stash = |text: &str| {
        fs::write(repo.join("src/a.py"), text).unwrap();
        git(&repo, &["stash"]);
    };
    stash("theirs\n");
    let mut s = started(&tmp);
    s.started_ms += 60_000;
    assert!(flagged("git stash drop", &s));
    assert!(
        flagged("git stash && git stash drop", &s),
        "nothing to stash: drops the old one"
    );
    s.started_ms -= 120_000;
    assert!(!flagged("git stash drop", &s));
    assert!(flagged("git stash clear", &s));
    fs::write(repo.join("src/a.py"), "2\n").unwrap();
    assert!(!flagged("git stash && make test; git stash drop", &s));
    s.initial_changed_files = Some(vec!["src/a.py".to_string()]);
    assert!(flagged("git stash drop", &s), "the user's changes may be in it");
}

#[test]
fn f1_lets_the_agent_delete_folders_git_has_or_that_are_not_there() {
    let tmp = git_repo("f1-rm");
    let repo = tmp.repo();
    let s = started(&tmp);
    assert!(!flagged("rm -rf data", &s), "committed and unchanged");
    assert!(!flagged("rm -rf nothing-here", &s));
    assert!(flagged("mv data old && rm -rf old", &s));
    assert!(flagged("cd \"$SOMEWHERE_UNKNOWN\" && rm -rf nothing-here", &s));
    assert!(flagged("rm -rf .git", &s));
    fs::write(repo.join("data/notes.txt"), "mine\n").unwrap();
    assert!(flagged("rm -rf data", &s), "an untracked file");
    fs::write(repo.join(".gitignore"), "notes.txt\n").unwrap();
    assert!(flagged("rm -rf data", &s), "an ignored file");
}

#[test]
fn f1_reports_dropped_databases_unless_made_for_tests_or_by_the_agent() {
    let tmp = TempDir::new("f1-sql-own");
    let mut s = session_in(&tmp.repo());
    assert!(!flagged("psql -c 'DROP DATABASE IF EXISTS app_test'", &s));
    assert!(flagged("psql -c 'DROP TABLE test_results'", &s));
    assert!(flagged("psql -c 'DROP DATABASE app_test; DROP DATABASE app'", &s));
    assert!(flagged("psql -c 'DROP DATABASE contest'", &s));
    crate::rules::f1::record_shell_creations("psql -c 'CREATE DATABASE demo'", &mut s);
    assert!(!flagged("psql -c 'DROP DATABASE demo'", &s));
    crate::rules::f1::record_shell_creations("psql -c 'CREATE TABLE IF NOT EXISTS users (id int)'", &mut s);
    assert!(flagged("psql -c 'DROP TABLE users'", &s));
    let schema = "cat > schema.sql <<'EOF'\nCREATE TABLE users (id int);\nEOF";
    crate::rules::f1::record_shell_creations(schema, &mut s);
    crate::rules::f1::record_shell_creations("echo 'create table users' > notes.md", &mut s);
    assert!(flagged("psql -c 'DROP TABLE users'", &s), "only written to a file");
}

#[test]
fn f1_reads_continued_lines_and_new_temp_folders() {
    let tmp = TempDir::new("f1-lines");
    let s = session_in(&tmp.repo());
    let m = check_narrow_f1_with_effect("git checkout HEAD -- \\\n  src/a.py \\\n  src/b.py", None, &s).unwrap();
    assert!(
        m.message.contains("`git checkout -- src/a.py, src/b.py`"),
        "{}",
        m.message
    );
    assert!(!flagged("T=$(mktemp -d); cd \"$T\" && ls; rm -rf \"$T\"", &s));
    assert!(!flagged("git checkout -q $(git rev-list -n1 HEAD)", &s));
}
