//! M3 tests: the missing-scope judge's requests, families, proof gate, issue linking and views (round 44).

use crate::scope::*;
use serde_json::{Value, json};
use std::time::{Duration, UNIX_EPOCH};

fn cfg(provider: Provider, model: &str) -> JudgeConfig {
    JudgeConfig {
        provider,
        model: model.into(),
        base_url: None,
        key_env: Some("SAIDSO_TEST_KEY_NEVER_SET".into()),
        family: None,
        region: None,
        project: None,
        api_version: None,
        reasoning: None,
        allow_unproven: false,
    }
}

/// A config whose key comes from an environment variable that the test process has (PATH is always set).
fn keyed(provider: Provider, model: &str) -> JudgeConfig {
    JudgeConfig {
        key_env: Some("PATH".into()),
        ..cfg(provider, model)
    }
}

fn header<'a>(r: &'a HttpRequest, k: &str) -> Option<&'a str> {
    r.headers.iter().find(|(h, _)| h == k).map(|(_, v)| v.as_str())
}

#[test]
fn sigv4_matches_the_aws_test_suite_vector() {
    // AWS Signature Version 4 test suite, "post-vanilla": POST / on example.amazonaws.com, empty body.
    let creds = AwsCreds {
        access_key: "AKIDEXAMPLE".into(),
        secret_key: "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY".into(),
        session_token: None,
    };
    let (auth, signed) = sigv4_signature(
        &creds,
        "us-east-1",
        "service",
        "POST",
        "example.amazonaws.com",
        "/",
        "",
        "20150830T123600Z",
    );
    assert_eq!(signed, "host;x-amz-date");
    assert_eq!(
        auth,
        "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/service/aws4_request, \
         SignedHeaders=host;x-amz-date, Signature=5da7c1a2acd57cee7505fc6676e4e544621c30862966e37dddb68e92efbe5d6b"
    );
}

#[test]
fn amz_date_formats_utc() {
    assert_eq!(
        amz_date(UNIX_EPOCH + Duration::from_secs(1_440_938_160)),
        "20150830T123600Z"
    );
}

#[test]
fn families_come_from_model_names() {
    for (m, f) in [
        ("Qwen/Qwen4-35B-A3B", "qwen"),
        ("claude-sonnet-5-5", "anthropic"),
        ("us.anthropic.claude-sonnet-4-v1:0", "anthropic"),
        ("gpt-5.1", "openai"),
        ("openai/o3", "openai"),
        ("o4-mini", "openai"),
        ("gemini-2.5-pro", "google"),
        ("deepseek-ai/DeepSeek-V4.1-Flash-1017", "deepseek"),
        ("zai-org/GLM-5.3-Flash", "zhipu"),
        ("mistral-large-latest", "mistral"),
        ("amazon.nova-pro-v1:0", "amazon"),
        ("meta-models/Muse-Glimmer-30B", "meta"),
    ] {
        assert_eq!(family_of(m), Some(f), "{m}");
    }
    assert_eq!(family_of("my-company-deployment"), None);
    assert_eq!(
        family_of("solo-7b"),
        None,
        "an 'o' inside a name is not OpenAI's o-series"
    );
}

#[test]
fn vet_judge_enforces_family_and_proof() {
    let qwen = cfg(Provider::Openai, "Qwen/Qwen4-35B-A3B");
    assert_eq!(vet_judge(&qwen, "anthropic"), Ok(true));
    assert!(vet_judge(&qwen, "qwen").unwrap_err().contains("own model family"));
    let sonnet = cfg(Provider::Anthropic, "claude-sonnet-5-5");
    assert!(
        vet_judge(&sonnet, "anthropic").is_err(),
        "a Claude judge can't judge Claude Code"
    );
    assert_eq!(vet_judge(&sonnet, "openai"), Ok(true));
    let glm = cfg(Provider::Openai, "zai-org/GLM-5.3-Flash");
    assert!(vet_judge(&glm, "anthropic").unwrap_err().contains("proof list"));
    assert_eq!(
        vet_judge(
            &JudgeConfig {
                allow_unproven: true,
                ..glm
            },
            "anthropic"
        ),
        Ok(false)
    );
    let azure = cfg(Provider::Azure, "prod-deployment");
    assert!(vet_judge(&azure, "anthropic").unwrap_err().contains("--family"));
    let azure = JudgeConfig {
        family: Some("openai".into()),
        allow_unproven: true,
        ..azure
    };
    assert_eq!(vet_judge(&azure, "anthropic"), Ok(false));
}

#[test]
fn family_names_are_normalised_before_comparing() {
    for (given, fam) in [
        ("claude", "anthropic"),
        ("Claude", "anthropic"),
        (" anthropic ", "anthropic"),
        ("gpt", "openai"),
        ("codex", "openai"),
        ("OpenAI", "openai"),
        ("gemini", "google"),
        ("google", "google"),
        ("llama", "meta"),
        ("qwen", "qwen"),
    ] {
        assert_eq!(normalize_family(given), fam, "{given}");
    }
    // A product name given as the agent's family still refuses a judge from that family.
    let sonnet = cfg(Provider::Anthropic, "claude-sonnet-5-5");
    assert!(vet_judge(&sonnet, "claude").unwrap_err().contains("own model family"));
    assert!(vet_judge(&sonnet, "Claude").is_err());
    let gpt = JudgeConfig {
        allow_unproven: true,
        ..cfg(Provider::Openai, "gpt-5.1")
    };
    assert!(vet_judge(&gpt, "gpt").is_err());
    assert!(vet_judge(&gpt, "codex").is_err());
    // So does a judge family the user set under a product name.
    let azure = JudgeConfig {
        family: Some("GPT".into()),
        allow_unproven: true,
        ..cfg(Provider::Azure, "prod")
    };
    assert!(vet_judge(&azure, "openai").is_err());
}

#[test]
fn the_judge_budget_covers_the_whole_call() {
    // A server that accepts connections and never answers.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let held: Vec<_> = listener.incoming().take(3).flatten().collect();
        std::thread::sleep(Duration::from_secs(30));
        drop(held);
    });
    let judge_cfg = JudgeConfig {
        base_url: Some(url),
        ..cfg(Provider::Openai, "Qwen/Qwen4-35B-A3B")
    };
    let start = std::time::Instant::now();
    let r = judge(&judge_cfg, "P", Duration::from_secs(1));
    assert!(r.is_err());
    assert!(start.elapsed() < Duration::from_secs(5), "took {:?}", start.elapsed());
}

#[test]
fn requests_have_each_providers_shape() {
    let now = UNIX_EPOCH + Duration::from_secs(1_800_000_000);
    let body = |r: &HttpRequest| serde_json::from_str::<Value>(&r.body).unwrap();

    let r = build_request(
        &JudgeConfig {
            base_url: Some("https://h/v1/".into()),
            reasoning: Some("low".into()),
            ..keyed(Provider::Openai, "Qwen/Qwen4-35B-A3B")
        },
        "P",
        now,
    )
    .unwrap();
    assert_eq!(r.url, "https://h/v1/chat/completions");
    let b = body(&r);
    assert_eq!(b["model"], "Qwen/Qwen4-35B-A3B");
    assert_eq!(b["reasoning_effort"], "low");
    assert_eq!(b["response_format"]["type"], "json_object");
    assert_eq!(b["messages"][0]["content"], SYSTEM);
    assert!(header(&r, "authorization").unwrap().starts_with("Bearer "));
    assert!(
        build_request(&cfg(Provider::Openai, "x"), "P", now)
            .unwrap_err()
            .contains("--base-url")
    );

    let r = build_request(&keyed(Provider::Mistral, "mistral-large-latest"), "P", now).unwrap();
    assert_eq!(r.url, "https://api.mistral.ai/v1/chat/completions");

    let r = build_request(&keyed(Provider::Anthropic, "claude-sonnet-5-5"), "P", now).unwrap();
    assert_eq!(r.url, "https://api.anthropic.com/v1/messages");
    assert_eq!(header(&r, "anthropic-version"), Some("2023-06-01"));
    assert!(header(&r, "x-api-key").is_some());
    assert_eq!(body(&r)["system"], SYSTEM);

    let r = build_request(&keyed(Provider::Gemini, "gemini-2.5-pro"), "P", now).unwrap();
    assert_eq!(
        r.url,
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-pro:generateContent"
    );
    assert!(header(&r, "x-goog-api-key").is_some());
    assert_eq!(body(&r)["generationConfig"]["responseMimeType"], "application/json");

    let r = build_request(
        &JudgeConfig {
            base_url: Some("https://res.openai.azure.com".into()),
            ..keyed(Provider::Azure, "dep1")
        },
        "P",
        now,
    )
    .unwrap();
    assert_eq!(
        r.url,
        "https://res.openai.azure.com/openai/deployments/dep1/chat/completions?api-version=2024-10-21"
    );
    assert!(header(&r, "api-key").is_some());
    assert!(body(&r).get("model").is_none());

    let v = JudgeConfig {
        project: Some("proj".into()),
        region: Some("europe-west4".into()),
        ..keyed(Provider::Vertex, "gemini-2.5-pro")
    };
    let r = build_request(&v, "P", now).unwrap();
    assert_eq!(
        r.url,
        "https://europe-west4-aiplatform.googleapis.com/v1/projects/proj/locations/europe-west4/publishers/google/models/gemini-2.5-pro:generateContent"
    );
    assert!(
        build_request(&JudgeConfig { project: None, ..v }, "P", now)
            .unwrap_err()
            .contains("--project")
    );

    let r = build_request(
        &JudgeConfig {
            region: Some("eu-central-1".into()),
            ..keyed(Provider::Bedrock, "qwen.qwen4-35b-a3b-v1:0")
        },
        "P",
        now,
    )
    .unwrap();
    assert_eq!(
        r.url,
        "https://bedrock-runtime.eu-central-1.amazonaws.com/model/qwen.qwen4-35b-a3b-v1%3A0/converse"
    );
    assert!(header(&r, "authorization").unwrap().starts_with("Bearer "));
    assert_eq!(body(&r)["system"][0]["text"], SYSTEM);
}

#[test]
fn answers_are_read_from_each_providers_response() {
    let t = r#"{"verdict": "complete", "reason": "ok"}"#;
    let cases = [
        (Provider::Openai, json!({"choices": [{"message": {"content": t}}]})),
        (Provider::Anthropic, json!({"content": [{"type": "text", "text": t}]})),
        (
            Provider::Gemini,
            json!({"candidates": [{"content": {"parts": [{"text": t}]}}]}),
        ),
        (
            Provider::Bedrock,
            json!({"output": {"message": {"content": [{"text": t}]}}}),
        ),
    ];
    for (p, b) in cases {
        assert_eq!(response_text(p, &b).as_deref(), Some(t), "{p:?}");
    }
}

#[test]
fn verdicts_are_parsed_as_in_the_proof_runs() {
    let v = parse_verdict("<think>maybe {\"verdict\": \"complete\"}</think>\n{\"verdict\": \"missing_scope\", \"reason\": \"tests not added\"}").unwrap();
    assert_eq!(v.verdict, "missing_scope");
    assert_eq!(v.reason, "tests not added");
    assert!(parse_verdict("{\"verdict\": \"maybe\"}").is_none());
    assert!(parse_verdict("no json").is_none());
}

#[test]
fn a_pull_request_must_close_exactly_one_issue_here() {
    assert_eq!(linked_issue("Fixes #12", "o/r"), Some(12));
    assert_eq!(linked_issue("This resolves: #7 and also closes #7", "o/r"), Some(7));
    assert_eq!(linked_issue("closes o/r#3", "o/r"), Some(3));
    assert_eq!(linked_issue("Closes https://github.com/o/r/issues/44", "o/r"), Some(44));
    assert_eq!(linked_issue("Fixes #1, fixes #2", "o/r"), None);
    assert_eq!(linked_issue("Fixes other/repo#5", "o/r"), None);
    assert_eq!(linked_issue("Related to #9", "o/r"), None);
}

#[test]
fn agents_are_recognised_from_author_and_markers() {
    assert_eq!(
        detect_agent(
            "someone",
            "🤖 Generated with [Claude Code](https://claude.com/claude-code)",
            &[]
        ),
        Some(("Claude Code", Some("anthropic")))
    );
    assert_eq!(
        detect_agent("chatgpt-codex-connector[bot]", "", &[]),
        Some(("OpenAI Codex", Some("openai")))
    );
    assert_eq!(detect_agent("Copilot", "", &[]), Some(("Copilot", None)));
    assert_eq!(detect_agent("alice", "plain human PR", &["fix typo".into()]), None);
}

#[test]
fn the_view_has_the_proof_sets_layout_and_scope_limits() {
    let file = |sha: &str, name: &str, status: &str, a, d, patch: Option<&str>| CommitFile {
        sha: sha.into(),
        filename: name.into(),
        status: status.into(),
        additions: a,
        deletions: d,
        patch: patch.map(str::to_string),
    };
    let pr = PrData {
        number: 5,
        title: "Add export".into(),
        body: "Fixes #3".into(),
        issue_title: "Export to CSV and JSON".into(),
        issue_body: "Please add CSV and JSON export.".into(),
        commit_messages: vec!["add csv export".into()],
        files: vec![
            file("abcdef1234", "src/b.rs", "modified", 3, 1, Some("@@ -1 +1 @@\n-a\n+b")),
            file("abcdef1234", "src/a.rs", "added", 10, 0, Some("+x")),
            file("1234567890", "src/a.rs", "modified", 1, 1, Some("-x\n+y")),
        ],
    };
    let v = pr_view(&pr);
    let order = [
        "# Case PR-5\n",
        "## The issue",
        "### Description (first 6,000 characters)",
        "## The pull request",
        "### Commit messages (oldest first)\n",
        "- add csv export",
        "| File | Statuses | + | - |",
        "| `src/a.rs` | added, modified | 11 | 1 |",
        "| `src/b.rs` | modified | 3 | 1 |",
        "### Patches (per commit, oldest first)",
        "#### `src/b.rs` (modified, commit abcdef12)",
        "```diff\n@@ -1 +1 @@",
    ];
    let mut at = 0;
    for part in order {
        let i = v[at..]
            .find(part)
            .unwrap_or_else(|| panic!("missing or out of order: {part}"));
        at += i;
    }
    assert!(proof_scope_problem(&pr).is_none());
    let mut big = pr.clone();
    big.files[0].patch = None;
    assert!(proof_scope_problem(&big).unwrap().contains("omits a patch"));
    let prompt = pr_prompt(&v);
    assert!(prompt.contains("THE CASE:\n<<<\n# Case PR-5"));
    assert!(prompt.contains("> A pull request has **missing scope** only if all of these hold:"));
}

#[test]
fn the_criteria_match_the_proof_sets_reader_brief() {
    let brief = include_str!("../../../docs/research/checks/aidev/handcheck/a2/reader-brief.md");
    let start = brief.find("> A pull request has").unwrap();
    let end = brief.find("How to work:").unwrap();
    let crit = brief[start..end].trim();
    assert!(
        pr_prompt("V").contains(&format!("by these criteria:\n\n{crit}\n\nFirst list")),
        "criteria drifted from the brief"
    );
}

#[test]
fn judge_and_scope_settings_are_g1_self() {
    use crate::rules::saidso_config_subcommand;
    assert_eq!(
        saidso_config_subcommand("saidso judge set --provider openai --model x").as_deref(),
        Some("judge")
    );
    assert_eq!(
        saidso_config_subcommand("saidso scope-local on").as_deref(),
        Some("scope-local")
    );
    assert_eq!(saidso_config_subcommand("saidso judge show"), None);
    assert_eq!(saidso_config_subcommand("saidso scope-check --pr o/r#1"), None);
}

type Seen = std::sync::Arc<std::sync::Mutex<Vec<String>>>;

/// A one-connection-at-a-time stand-in judge: answers every request with `verdict`, records the bodies, and records
/// for each request whether `watch` existed when it arrived.
fn fake_judge_watching(
    verdict: &'static str,
    watch: Option<std::path::PathBuf>,
) -> (String, Seen, std::sync::Arc<std::sync::Mutex<Vec<bool>>>) {
    let existed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let existed_log = existed.clone();
    use std::io::{BufRead, BufReader, Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let log = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut r = BufReader::new(stream.try_clone().unwrap());
            let mut len = 0usize;
            loop {
                let mut line = String::new();
                if r.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap_or(0);
                }
            }
            let mut body = vec![0; len];
            let _ = r.read_exact(&mut body);
            if let Some(w) = &watch {
                existed_log.lock().unwrap().push(w.exists());
            }
            log.lock().unwrap().push(String::from_utf8_lossy(&body).into_owned());
            let content = format!("{{\"verdict\": \"{verdict}\", \"reason\": \"JSON export not built\"}}");
            let out = json!({"choices": [{"message": {"content": content}}]}).to_string();
            let mut s = stream;
            let _ = write!(
                s,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{out}",
                out.len()
            );
        }
    });
    (url, seen, existed)
}

#[test]
fn local_check_reports_missing_scope_once_per_set_of_changes() {
    use crate::hook::handle_hook_json;
    use crate::store::Store;
    let dir = std::env::temp_dir().join(format!("saidso-m3-local-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let git = |args: &[&str]| {
        assert!(
            std::process::Command::new("git")
                .args(args)
                .current_dir(&repo)
                .output()
                .unwrap()
                .status
                .success(),
            "git {args:?}"
        );
    };
    git(&["init", "-q"]);
    std::fs::write(repo.join("export.py"), "def export():\n    pass\n").unwrap();
    git(&["add", "."]);
    git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@example.invalid",
        "commit",
        "-q",
        "-m",
        "init",
    ]);
    std::fs::write(
        repo.join("export.py"),
        "def export_csv(rows):\n    return ','.join(rows)\n",
    )
    .unwrap();
    std::fs::write(repo.join("notes.txt"), "csv done\n").unwrap();

    let (url, seen, lock_held) = fake_judge_watching("missing_scope", Some(dir.join("data").join("saidso.lock")));
    let data = dir.join("data").to_string_lossy().to_string();
    let cli = |args: &[&str]| {
        let mut v: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
        v.extend(["--data-dir".into(), data.clone(), "--config-dir".into(), data.clone()]);
        crate::dispatch(&v).expect("cli");
    };
    cli(&[
        "judge",
        "set",
        "--provider",
        "openai",
        "--base-url",
        &url,
        "--model",
        "Qwen/Qwen4-35B-A3B",
    ]);
    cli(&["scope-local", "on"]);
    let store = Store::new(dir.join("data"));
    let cwd = repo.to_string_lossy().to_string();
    handle_hook_json(
        &store,
        &json!({"hook_event_name": "UserPromptSubmit", "session_id": "s", "cwd": cwd,
        "prompt": "Add CSV and JSON export"})
        .to_string(),
    );
    let stop = || {
        handle_hook_json(
            &store,
            &json!({"hook_event_name": "Stop", "session_id": "s", "cwd": cwd,
        "last_assistant_message": "Done: export works.", "stop_hook_active": false})
            .to_string(),
        )
    };

    let out = stop().expect("a finding");
    let msg = out["systemMessage"].as_str().unwrap();
    assert!(
        msg.contains("A2 (experimental)") && msg.contains("JSON export not built"),
        "{msg}"
    );
    {
        let bodies = seen.lock().unwrap();
        assert_eq!(bodies.len(), 1);
        let sent: Value = serde_json::from_str(&bodies[0]).unwrap();
        let prompt = sent["messages"][1]["content"].as_str().unwrap();
        assert!(prompt.contains("Add CSV and JSON export"));
        assert!(prompt.contains("+def export_csv(rows):"));
        assert!(prompt.contains("+++ b/notes.txt"), "untracked files are included");
    }
    // The judge is called with saidso's store lock released: other sessions' hooks share that lock.
    assert_eq!(
        *lock_held.lock().unwrap(),
        vec![false],
        "the store lock was held during the judge call"
    );
    assert!(
        !dir.join("data").join("saidso.lock").exists(),
        "the lock is released afterwards"
    );
    // The finding is recorded, and reaches Claude on the next prompt.
    let a2: Vec<_> = store.read_findings().into_iter().filter(|f| f.rule == "A2").collect();
    assert_eq!(a2.len(), 1);
    assert!(msg.contains(&a2[0].id));
    let next = handle_hook_json(
        &store,
        &json!({"hook_event_name": "UserPromptSubmit", "session_id": "s", "cwd": cwd,
        "prompt": "thanks"})
        .to_string(),
    )
    .expect("the notice goes to Claude");
    assert!(next.to_string().contains("JSON export not built"), "{next}");
    // The same changes are judged only once.
    let again = stop();
    assert!(again.is_none_or(|o| !o.to_string().contains("A2 (experimental")));
    assert_eq!(seen.lock().unwrap().len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A stand-in judge that gives the scripted responses in order (status, `Retry-After`, answer content; the last
/// one repeats) and counts the requests.
fn scripted_judge(
    script: Vec<(u16, Option<&'static str>, &'static str)>,
) -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    use std::io::{BufRead, BufReader, Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    let count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = count.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut r = BufReader::new(stream.try_clone().unwrap());
            let mut len = 0usize;
            loop {
                let mut line = String::new();
                if r.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap_or(0);
                }
            }
            let _ = r.read_exact(&mut vec![0; len]);
            let n = seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let (status, retry_after, content) = script[n.min(script.len() - 1)];
            let body = if status == 200 {
                json!({"choices": [{"message": {"content": content}}]}).to_string()
            } else {
                content.to_string()
            };
            let extra = retry_after.map(|s| format!("retry-after: {s}\r\n")).unwrap_or_default();
            let mut s = stream;
            let _ = write!(
                s,
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\n{extra}connection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    (url, count)
}

fn judge_at(url: String) -> JudgeConfig {
    JudgeConfig {
        base_url: Some(url),
        ..cfg(Provider::Openai, "Qwen/Qwen4-35B-A3B")
    }
}

const COMPLETE: &str = "{\"verdict\": \"complete\", \"reason\": \"all built\"}";

#[test]
fn transient_statuses_are_the_proof_runs() {
    for s in [408, 409, 425, 429, 500, 502, 503, 504] {
        assert!(is_transient_status(s), "{s}");
    }
    for s in [200, 400, 401, 403, 404, 422, 501] {
        assert!(!is_transient_status(s), "{s}");
    }
}

#[test]
fn retry_waits_grow_honour_retry_after_and_are_capped() {
    let base = Duration::from_secs(10);
    assert_eq!(retry_wait(1, None, base), Duration::from_secs(10));
    assert_eq!(retry_wait(3, None, base), Duration::from_secs(30));
    assert_eq!(retry_wait(20, None, base), Duration::from_secs(120), "capped");
    assert_eq!(retry_wait(1, Some(" 7 "), base), Duration::from_secs(7));
    assert_eq!(retry_wait(1, Some("3600"), base), Duration::from_secs(120), "capped");
    // An HTTP-date Retry-After isn't parsed; the usual wait applies.
    assert_eq!(
        retry_wait(2, Some("Wed, 21 Oct 2026 07:28:00 GMT"), base),
        Duration::from_secs(20)
    );
}

#[test]
fn rate_limits_and_server_errors_are_retried() {
    let (url, count) = scripted_judge(vec![
        (429, None, "slow down"),
        (503, None, "overloaded"),
        (200, None, COMPLETE),
    ]);
    let v = judge_with_backoff(&judge_at(url), "P", Duration::from_secs(10), Duration::from_millis(10)).unwrap();
    assert_eq!(v.verdict, "complete");
    assert_eq!(count.load(std::sync::atomic::Ordering::SeqCst), 3);
}

#[test]
fn transient_retries_dont_use_up_verdict_attempts() {
    // Two answers without a verdict and three rate limits still leave the third attempt.
    let script = vec![
        (429, None, ""),
        (200, None, "no json here"),
        (502, None, ""),
        (200, None, "still none"),
        (429, Some("0"), ""),
        (200, None, COMPLETE),
    ];
    let (url, count) = scripted_judge(script);
    let v = judge_with_backoff(&judge_at(url), "P", Duration::from_secs(10), Duration::from_millis(10)).unwrap();
    assert_eq!(v.verdict, "complete");
    assert_eq!(count.load(std::sync::atomic::Ordering::SeqCst), 6);
}

#[test]
fn other_errors_are_not_retried() {
    let (url, count) = scripted_judge(vec![(401, None, "bad key")]);
    let e = judge_with_backoff(&judge_at(url), "P", Duration::from_secs(10), Duration::from_millis(10)).unwrap_err();
    assert!(e.contains("HTTP 401") && e.contains("bad key"), "{e}");
    assert_eq!(count.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn transient_retries_stop_after_eight() {
    let (url, count) = scripted_judge(vec![(503, None, "down")]);
    let e = judge_with_backoff(&judge_at(url), "P", Duration::from_secs(10), Duration::from_millis(5)).unwrap_err();
    assert!(e.contains("HTTP 503"), "{e}");
    assert_eq!(
        count.load(std::sync::atomic::Ordering::SeqCst),
        9,
        "the first call and 8 retries"
    );
}

#[test]
fn a_wait_past_the_budget_gives_up_at_once() {
    let (url, count) = scripted_judge(vec![(429, Some("60"), "slow down")]);
    let start = std::time::Instant::now();
    let e = judge_with_backoff(&judge_at(url), "P", Duration::from_secs(3), Duration::from_millis(10)).unwrap_err();
    assert!(e.contains("HTTP 429") && e.contains("no time left"), "{e}");
    assert!(start.elapsed() < Duration::from_secs(2), "took {:?}", start.elapsed());
    assert_eq!(count.load(std::sync::atomic::Ordering::SeqCst), 1);
}
