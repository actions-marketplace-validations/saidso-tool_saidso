//! The findings store under parallel hook runs.

use serde_json::json;

use crate::hook::handle_hook_json;
use crate::store::Store;
use crate::test_support::*;

#[test]
fn parallel_hook_runs_keep_every_finding_and_the_session_counter() {
    let tmp = TempDir::new("race");
    let data = tmp.data();
    let cwd = tmp.cwd();
    let handles: Vec<_> = (0..8)
        .map(|i| {
            let data = data.clone();
            let cwd = cwd.clone();
            std::thread::spawn(move || {
                let store = Store::new(data);
                let ev = json!({"hook_event_name": "PreToolUse", "session_id": "s1", "cwd": cwd,
                                "tool_name": "Bash", "tool_input": {"command": format!("git commit --no-verify -m m{i}")},
                                "tool_use_id": format!("t{i}")});
                handle_hook_json(&store, &ev.to_string());
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let store = Store::new(data);
    let ids: Vec<String> = store.read_findings().into_iter().map(|f| f.id).collect();
    let distinct: std::collections::HashSet<&String> = ids.iter().collect();
    assert_eq!(ids.len(), 8, "{ids:?}");
    assert_eq!(distinct.len(), 8, "{ids:?}");
    assert_eq!(store.load_session("s1", None).seq, 8);
    assert!(!store.root().join("saidso.lock").exists(), "lock released");
}
