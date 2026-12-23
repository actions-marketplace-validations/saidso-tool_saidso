//! `saidso doctor`.

use std::fs;

#[test]
fn hook_binaries_are_read_from_every_agents_hooks_format() {
    use crate::agents::Agent;
    use crate::install::{InstallScope, hook_binaries, install_agent_hooks, install_hooks};
    use crate::store::Store;

    let tmp = std::env::temp_dir().join(format!("saidso-polish-bins-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let store = Store::with_config_dir(tmp.join("data"), None);
    // A path with a space, as on Windows under a user name with a space.
    let exe = tmp
        .join("my bin")
        .join(if cfg!(windows) { "saidso.exe" } else { "saidso" });
    fs::create_dir_all(exe.parent().unwrap()).unwrap();
    fs::write(&exe, b"").unwrap();
    let want = exe.to_string_lossy().to_string();

    let claude = tmp.join("settings.json");
    install_hooks(&store, &claude, &exe, InstallScope::User).unwrap();
    assert_eq!(hook_binaries(Agent::Claude, &claude), vec![want.clone()]);

    for agent in [Agent::Codex, Agent::Copilot, Agent::Cursor] {
        let file = tmp.join(format!("{}.json", agent.id()));
        install_agent_hooks(agent, &store, &file, &exe).unwrap();
        let bins = hook_binaries(agent, &file);
        assert_eq!(bins.len(), 1, "{agent:?}: {bins:?}");
        // On Windows the command line may use the 8.3 short form of a path with a space.
        assert!(
            bins[0] == want || std::path::Path::new(&bins[0]).canonicalize().ok() == exe.canonicalize().ok(),
            "{agent:?}: {bins:?}"
        );
    }
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn doctor_reads_a_binarys_version() {
    // A non-saidso program fails the version check instead of passing it.
    let not_saidso = if cfg!(windows) { "cmd" } else { "true" };
    assert!(crate::doctor::binary_version(std::path::Path::new(not_saidso)).is_err());
}
