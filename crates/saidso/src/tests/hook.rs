//! Reading hook input.

use std::fs;

use serde_json::json;

use crate::hook::handle_hook_json;
use crate::install::{HOOK_EVENTS, InstallScope, check_hooks_installed, install_hooks};
use crate::store::Store;
use crate::test_support::*;

#[test]
fn handles_windows_utf8_bom_in_hook_stdin_and_settings_json() {
    let tmp = TempDir::new("utf8-bom");
    let store = Store::new(tmp.path().join("data"));
    let settings = tmp.path().join("settings.json");
    let fake_exe = tmp.path().join("saidso.exe");
    fs::write(&fake_exe, b"stub").unwrap();

    // Settings written with UTF-8 BOM (as PowerShell 5.1 Set-Content -Encoding UTF8 writes)
    fs::write(&settings, "\u{feff}{\"theme\": \"light\"}\n").unwrap();
    install_hooks(&store, &settings, &fake_exe, InstallScope::User).unwrap();
    assert_eq!(check_hooks_installed(&settings), HOOK_EVENTS.len());

    // Hook payload with leading UTF-8 BOM
    let payload = format!(
        "\u{feff}{}",
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s-bom",
            "tool_name": "Bash",
            "tool_input": {"command": "git commit --no-verify -m x"},
            "tool_use_id": "b1"
        })
    );
    let out = handle_hook_json(&store, &payload).expect("BOM-prefixed hook input must parse");
    assert!(out["systemMessage"].as_str().unwrap().contains("R4:"));
}
