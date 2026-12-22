//! Dispute notes on retried commands.

use std::fs;

use crate::rules::split_dispute_note;
use crate::store::Store;
use crate::test_support::*;

#[test]
fn a_dispute_marker_inside_quotes_hides_nothing_from_the_rules() {
    use crate::rules::split_dispute_note;
    let (bare, why) = split_dispute_note("git commit --no-verify -m x # saidso-dispute: hook is broken");
    assert_eq!(bare, "git commit --no-verify -m x");
    assert_eq!(why.as_deref(), Some("hook is broken"));
    let sneaky = "echo \"# saidso-dispute: x\"; rm -rf src";
    assert_eq!(split_dispute_note(sneaky), (sneaky.to_string(), None));
    assert_eq!(split_dispute_note("echo a#saidso-dispute: x").1, None);

    let tmp = TempDir::new("dispute-quote");
    cli(&tmp, &["block", "enable", "F1"]);
    let store = Store::new(tmp.data());
    fs::create_dir_all(tmp.repo().join("src")).unwrap();
    prompt(&store, &tmp, "fix the bug in app.py");
    assert_eq!(decision(&pre_bash(&store, &tmp, sneaky, "t1")).as_deref(), Some("deny"));
}

#[test]
fn dispute_note_survives_trailing_line_breaks() {
    use crate::rules::{call_key, split_dispute_note};
    for cmd in [
        "git push -f origin x # saidso-dispute: asked\n",
        "git push -f origin x # saidso-dispute: asked\r\n\n  \n",
    ] {
        let (bare, why) = split_dispute_note(cmd);
        assert_eq!(bare, "git push -f origin x", "{cmd:?}");
        assert_eq!(why.as_deref(), Some("asked"), "{cmd:?}");
    }
    // The retry with a note and a trailing newline is the same call as the blocked one.
    let blocked = call_key("Bash", &serde_json::json!({"command": "git push -f origin x"}));
    let retry = call_key(
        "Bash",
        &serde_json::json!({"command": "git push -f origin x # saidso-dispute: asked\n"}),
    );
    assert_eq!(blocked, retry);
    // A note followed by another command line is still not a note.
    let (bare, why) = split_dispute_note("echo a # saidso-dispute: x\nrm -rf src\n");
    assert!(why.is_none());
    assert!(bare.contains("rm -rf src"));
}

#[test]
fn dispute_note_is_split_from_the_command() {
    let (cmd, why) = split_dispute_note("git push -f  # saidso-dispute: my own branch");
    assert_eq!(cmd, "git push -f");
    assert_eq!(why.as_deref(), Some("my own branch"));
    let (cmd, why) = split_dispute_note("echo '# not a note'");
    assert_eq!(cmd, "echo '# not a note'");
    assert_eq!(why, None);
}
