//! `saidso report` and path redaction.

use crate::test_support::*;
use crate::{dispatch, false_alarm_url, false_alarm_url_with_home, missed_report_url, redact_paths};

#[test]
fn false_alarm_link_fills_the_form_and_leaves_out_path_and_session() {
    let url = false_alarm_url(&finding(Some("last run: cargo test (exit 101)".into())), "linux");
    assert!(url.starts_with("https://github.com/saidso-tool/saidso/issues/new?template=false-alarm.yml&"));
    assert!(url.contains("&rule=B2&"), "{url}");
    assert!(url.contains("&agent=Claude%20Code&"), "{url}");
    assert!(url.contains(&format!("version=saidso%20{}%20on%20linux", env!("CARGO_PKG_VERSION"))));
    assert!(url.contains("pass%20%26%20the"), "& must be encoded: {url}");
    assert!(url.contains("cargo%20test%20%28exit%20101%29"), "{url}");
    assert!(!url.contains("private-project") && !url.contains("secret-session-id"));
    assert!(!url.contains(' ') && !url.contains('\n'));
}

#[test]
fn false_alarm_link_cuts_long_detail() {
    let url = false_alarm_url(&finding(Some("x".repeat(5000))), "macos");
    assert!(url.contains("%5B%E2%80%A6cut%5D"), "cut marker");
    assert!(url.len() < 8000, "{}", url.len());
}

#[test]
fn missed_link_uses_its_template() {
    let url = missed_report_url("windows");
    assert!(url.contains("template=missed-check.yml"));
    assert!(url.contains("on%20windows"));
}

#[test]
fn report_needs_a_known_finding() {
    let tmp = TempDir::new("report");
    let data = tmp.path.join("data").to_string_lossy().to_string();
    assert!(dispatch(&args(&["report", "--data-dir", &data])).is_err());
    let err = dispatch(&args(&["report", "F-9999", "--data-dir", &data])).unwrap_err();
    assert!(err.contains("not found"), "{err}");
}

#[test]
fn redaction_replaces_home_in_every_spelling() {
    let home = Some(r"C:\Users\miska");
    for cmd in [
        r"cd C:\Users\miska\Desktop\x && ls",
        "cd C:/Users/miska/Desktop/x && ls",
        "cd /c/Users/miska/Desktop/x && ls",
        "cd /mnt/c/Users/miska/Desktop/x && ls",
        "cd /cygdrive/c/users/MISKA/Desktop/x && ls",
    ] {
        let out = redact_paths(cmd, None, home);
        assert!(!out.to_lowercase().contains("miska"), "{cmd} -> {out}");
        assert!(out.starts_with("cd ~") && out.ends_with("x && ls"), "{cmd} -> {out}");
    }
    // A Git Bash HOME is understood too.
    let out = redact_paths(r"type C:\Users\miska\notes.txt", None, Some("/c/Users/miska"));
    assert_eq!(out, r"type ~\notes.txt");
}

#[test]
fn redaction_replaces_the_project_folder_before_home() {
    let out = redact_paths(
        "cd /home/ann/work/secret-client && cat /home/ann/.bashrc",
        Some("/home/ann/work/secret-client"),
        Some("/home/ann"),
    );
    assert_eq!(out, "cd <project> && cat ~/.bashrc");
    // Outside home, the project folder is still replaced.
    let out = redact_paths(
        r"git -C D:\clients\acme status",
        Some(r"D:\clients\acme"),
        Some("/home/ann"),
    );
    assert_eq!(out, "git -C <project> status");
}

#[test]
fn redaction_respects_name_boundaries_and_keeps_urls() {
    // `/home/ann` is not a prefix of someone else's `/home/anna`, but the fallback still hides that home.
    let out = redact_paths("ls /home/anna/x", None, Some("/home/ann"));
    assert_eq!(out, "ls ~/x");
    let out = redact_paths("ls /Users/bob/code and C:\\Users\\eve\\a", None, None);
    assert_eq!(out, "ls ~/code and ~\\a");
    let url = "gh api https://api.github.com/users/octocat/repos";
    assert_eq!(redact_paths(url, None, Some("/home/ann")), url);
    assert_eq!(
        redact_paths("cargo test (exit 101)", Some("/"), Some("/")),
        "cargo test (exit 101)"
    );
}

#[test]
fn false_alarm_link_hides_paths_in_summary_and_detail() {
    let mut f = finding(Some(
        "R=saidso-tool/saidso; cd /c/Users/miska/Desktop/saidso-public && git grep -n x".into(),
    ));
    f.cwd = Some(r"C:\Users\miska\Desktop\saidso-public".into());
    f.summary = r"G1: shell command reads C:\Users\miska\.saidso".into();
    let url = false_alarm_url_with_home(&f, "windows", Some(r"C:\Users\miska"));
    assert!(!url.to_lowercase().contains("miska"), "{url}");
    assert!(url.contains("cd%20%3Cproject%3E%20%26%26%20git%20grep"), "{url}");
    assert!(url.contains("reads%20~%5C.saidso"), "title and summary redacted: {url}");
}
