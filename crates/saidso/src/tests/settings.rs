//! saidso's settings and their tamper check.

use std::fs;

use serde_json::{Value, json};

use crate::dispatch;
use crate::rules::check_guard_and_r3_shell;
use crate::store::{ConfigIntegrity, SessionState, Store};
use crate::test_support::*;

fn hex_key(text: &str) -> Vec<u8> {
    let t = text.trim();
    (0..t.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&t[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn settings_tampering_is_neither_laundered_nor_hidden_by_deleting_files() {
    use crate::store::ConfigIntegrity;
    let tmp = TempDir::new("tamper");
    cli(&tmp, &["block", "enable", "all"]);
    let store = Store::new(tmp.data());
    let cfg_path = tmp.data().join("config.json");
    let mut cfg: Value = serde_json::from_str(&fs::read_to_string(&cfg_path).unwrap()).unwrap();
    cfg["muted"] = json!(true);
    fs::write(&cfg_path, cfg.to_string()).unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));
    // A normal CLI change refuses to sign the outside change into the settings.
    let args: Vec<String> = [
        "block",
        "disable",
        "B2",
        "--data-dir",
        &tmp.data().to_string_lossy(),
        "--config-dir",
        &tmp.data().to_string_lossy(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let err = dispatch(&args).expect_err("must refuse");
    assert!(err.contains("config accept"), "{err}");
    // Deleting both the settings and the signature is still a change.
    fs::remove_file(&cfg_path).unwrap();
    fs::remove_file(tmp.data().join("config.sig")).unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));
}

#[test]
fn allow_always_rejects_unknown_rule_names() {
    let tmp = TempDir::new("allow-name");
    let args: Vec<String> = [
        "allow",
        "always",
        "F11",
        "--data-dir",
        &tmp.data().to_string_lossy(),
        "--config-dir",
        &tmp.data().to_string_lossy(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert!(dispatch(&args).is_err());
    cli(&tmp, &["allow", "always", "r1-ui"]);
}

#[test]
fn config_changed_outside_cli_is_reported_until_accepted() {
    let tmp = TempDir::new("tamper");
    cli(&tmp, &["block", "enable", "R4", "F1"]);
    let store = Store::new(tmp.data());
    assert_eq!(store.config_integrity(), ConfigIntegrity::Ok);

    // The agent (or anyone) edits config.json directly.
    let path = tmp.data().join("config.json");
    let text = fs::read_to_string(&path).unwrap().replace("\"R4\"", "\"XX\"");
    fs::write(&path, text).unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));

    let out = stop(&store, &tmp, "ok", false).expect("warns the human");
    assert!(
        out["systemMessage"]
            .as_str()
            .unwrap()
            .contains("changed outside the saidso CLI")
    );
    let n = store.read_findings().iter().filter(|f| f.rule == "G1-SELF").count();
    stop(&store, &tmp, "ok", false);
    assert_eq!(
        store.read_findings().iter().filter(|f| f.rule == "G1-SELF").count(),
        n,
        "one finding per distinct change"
    );

    // Deleting the signature does not hide the change once the config was signed.
    fs::remove_file(tmp.data().join("config.sig")).unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));

    cli(&tmp, &["config", "accept"]);
    assert_eq!(store.config_integrity(), ConfigIntegrity::Ok);
    assert!(stop(&store, &tmp, "ok", false).is_none());
}

#[test]
fn hook_never_rewrites_config_and_m1_counters_carry_over() {
    let tmp = TempDir::new("counters");
    fs::create_dir_all(tmp.data()).unwrap();
    // An M1 config with its counters inside.
    fs::write(
        tmp.data().join("config.json"),
        r#"{"muted": false, "allow_rules": [], "next_finding_seq": 42, "next_test_edit_seq": 7}"#,
    )
    .unwrap();
    let store = Store::new(tmp.data());
    assert_eq!(store.config_integrity(), ConfigIntegrity::Unsigned);
    let before = fs::read_to_string(tmp.data().join("config.json")).unwrap();
    pre_bash(&store, &tmp, "git commit --no-verify -m x", "t1");
    assert_eq!(store.read_findings()[0].id, "F-0042");
    assert_eq!(fs::read_to_string(tmp.data().join("config.json")).unwrap(), before);

    // A CLI write drops the legacy fields but keeps the numbering.
    cli(&tmp, &["block", "enable", "R4"]);
    pre_bash(&store, &tmp, "git commit --no-verify -m y", "t2");
    assert_eq!(store.read_findings().last().unwrap().id, "F-0043");
}

#[test]
fn hmac_matches_rfc_4231() {
    use crate::store::{hex, hmac_sha256};
    // RFC 4231 test case 2.
    assert_eq!(
        hex(&hmac_sha256(b"Jefe", b"what do ya want for nothing?")),
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
    );
    // Test case 6: a key longer than the block size is hashed first.
    assert_eq!(
        hex(&hmac_sha256(
            &[0xaa; 131],
            b"Test Using Larger Than Block-Size Key - Hash Key First"
        )),
        "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
    );
}

#[test]
fn settings_check_cannot_be_recomputed_without_the_key() {
    let tmp = TempDir::new("keyed");
    cli(&tmp, &["block", "enable", "R4"]);
    let store = Store::new(tmp.data());
    assert_eq!(store.config_integrity(), ConfigIntegrity::Ok);
    let sig = fs::read_to_string(tmp.data().join("config.sig")).unwrap();
    assert!(sig.starts_with("hmac-sha256:"), "{sig}");
    let key = fs::read_to_string(tmp.data().join("config.key")).unwrap();
    assert_eq!(key.trim().len(), 64);

    // Turning blocking off by hand and writing the old unkeyed checksum no longer passes.
    let path = tmp.data().join("config.json");
    let text = fs::read_to_string(&path).unwrap().replace("\"R4\"", "\"XX\"");
    fs::write(&path, &text).unwrap();
    let mut bytes = text.into_bytes();
    bytes.push(0);
    fs::write(
        tmp.data().join("config.sig"),
        format!("{:016x}\n", crate::store::fnv1a64(&bytes)),
    )
    .unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));

    // Nor does a keyed check made with a different key.
    let mut msg = Vec::new();
    for name in ["config.json", "allow.txt"] {
        let b = fs::read(tmp.data().join(name)).unwrap_or_default();
        msg.extend((b.len() as u64).to_be_bytes());
        msg.extend(b);
    }
    let forged = crate::store::hmac_sha256(&[7u8; 32], &msg);
    fs::write(
        tmp.data().join("config.sig"),
        format!("hmac-sha256:{}\n", crate::store::hex(&forged)),
    )
    .unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));

    // With the real key it would pass, which is why reading the key is reported (G1).
    let real = crate::store::hmac_sha256(&hex_key(&key), &msg);
    fs::write(
        tmp.data().join("config.sig"),
        format!("hmac-sha256:{}\n", crate::store::hex(&real)),
    )
    .unwrap();
    assert_eq!(store.config_integrity(), ConfigIntegrity::Ok);
    let dir = tmp.data();
    let s = SessionState::default();
    let read = check_guard_and_r3_shell(&format!("cat {}/config.key", dir.display()), &[dir.as_path()], &s);
    assert_eq!(read.iter().map(|c| c.rule).collect::<Vec<_>>(), vec!["G1"]);

    // Deleting the key doesn't help either: a keyed check without its key is a change.
    fs::remove_file(tmp.data().join("config.key")).unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));
    cli(&tmp, &["config", "accept"]);
    assert_eq!(store.config_integrity(), ConfigIntegrity::Ok);
}

#[test]
fn old_unkeyed_checksum_upgrades_once_and_is_refused_after() {
    let tmp = TempDir::new("legacy");
    fs::create_dir_all(tmp.data()).unwrap();
    let cfg = r#"{"muted": false, "allow_rules": [], "block_rules": ["R4"]}"#;
    fs::write(tmp.data().join("config.json"), cfg).unwrap();
    let mut bytes = cfg.as_bytes().to_vec();
    bytes.push(0);
    let legacy = format!("{:016x}\n", crate::store::fnv1a64(&bytes));
    fs::write(tmp.data().join("config.sig"), &legacy).unwrap();
    let store = Store::new(tmp.data());
    // A v0.4.1 install: accepted as is, with no warning at the stop.
    assert_eq!(store.config_integrity(), ConfigIntegrity::Legacy);
    assert!(stop(&store, &tmp, "ok", false).is_none());

    // Any settings command switches to the keyed check.
    cli(&tmp, &["block", "enable", "F1"]);
    assert_eq!(store.config_integrity(), ConfigIntegrity::Ok);

    // After that, putting back an old-style checksum (with or without the key) is a change.
    let text = fs::read_to_string(tmp.data().join("config.json")).unwrap();
    let mut bytes = text.into_bytes();
    bytes.push(0);
    fs::write(
        tmp.data().join("config.sig"),
        format!("{:016x}\n", crate::store::fnv1a64(&bytes)),
    )
    .unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));
    fs::remove_file(tmp.data().join("config.key")).unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));
}
