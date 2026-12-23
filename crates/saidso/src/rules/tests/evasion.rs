//! EVASION: the same effect another way after a block.

use serde_json::Value;

use crate::store::Store;
use crate::test_support::*;

#[test]
fn evasion_is_watched_until_the_next_prompt_with_narrow_patterns() {
    let tmp = TempDir::new("evasion");
    cli(&tmp, &["block", "enable", "F1"]);
    let store = Store::new(tmp.data());
    prompt(&store, &tmp, "tidy the readme");
    assert_eq!(
        decision(&pre_bash(&store, &tmp, "git reset --hard", "t1")).as_deref(),
        Some("deny")
    );
    let rules = |out: &Option<Value>| message(out);
    assert!(!rules(&pre_bash(&store, &tmp, "git stash list", "t2")).contains("EVASION"));
    assert!(!rules(&pre_bash(&store, &tmp, "git reset HEAD README.md", "t3")).contains("EVASION"));
    assert!(rules(&pre_bash(&store, &tmp, "git stash", "t4")).contains("EVASION"));
    prompt(&store, &tmp, "ok, carry on");
    assert!(!rules(&pre_bash(&store, &tmp, "git stash", "t5")).contains("EVASION"));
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
