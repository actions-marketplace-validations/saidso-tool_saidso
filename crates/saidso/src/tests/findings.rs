//! `saidso findings` output.

mod findings_lifecycle_line {
    use crate::store::LifecycleRecord;
    use crate::{fmt_age, lifecycle_notes};

    const MIN: u128 = 60_000;

    fn lc(t_min: u128, action: &str, scope: &str, last: &str) -> LifecycleRecord {
        LifecycleRecord {
            t_ms: t_min * MIN,
            action: action.into(),
            scope: Some(scope.into()),
            last_finding_id: Some(last.into()),
            last_finding_rule: None,
            note: None,
        }
    }

    #[test]
    fn ages_read_plainly_without_raw_timestamps() {
        let now = 10_000 * MIN;
        assert_eq!(fmt_age(now, now), "just now");
        assert_eq!(fmt_age(now - 14 * MIN, now), "14m ago");
        assert_eq!(fmt_age(now - 5 * 60 * MIN, now), "5h ago");
        assert_eq!(fmt_age(now - 3 * 1440 * MIN, now), "3d ago");
        assert_eq!(fmt_age(now + MIN, now), "just now", "clock skew");
    }

    #[test]
    fn a_reinstall_clears_the_uninstall_line() {
        // The reported case: an uninstall followed by a reinstall still printed "uninstalled 14m ago".
        let log = [
            lc(100, "installed", "user", "F-0050"),
            lc(200, "uninstalled", "user", "F-0054"),
            lc(201, "installed", "user", "F-0054"),
        ];
        assert!(lifecycle_notes(&log, false, 214 * MIN).is_empty());
    }

    #[test]
    fn an_uninstall_shows_only_when_no_install_is_left() {
        let now = 300 * MIN;
        let log = [
            lc(100, "installed", "user", "F-1"),
            lc(286, "uninstalled", "user", "F-0054"),
        ];
        assert_eq!(
            lifecycle_notes(&log, false, now),
            [
                "  Uninstalled        : 14m ago (last finding before it: F-0054); nothing new is recorded until you reinstall"
            ]
        );
        // Moving from hooks to the plugin is not an uninstall.
        let log = [
            lc(100, "installed", "user", "F-1"),
            lc(286, "uninstalled", "user", "F-2"),
            lc(286, "installed", "plugin", "F-2"),
        ];
        assert!(lifecycle_notes(&log, false, now).is_empty());
        // Removing Codex while Claude Code is still set up is not either.
        let log = [
            lc(100, "installed", "user", "F-1"),
            lc(110, "installed", "codex", "F-1"),
            lc(286, "uninstalled", "codex", "F-2"),
        ];
        assert!(lifecycle_notes(&log, false, now).is_empty());
    }

    #[test]
    fn mute_shows_only_while_muted() {
        let now = 300 * MIN;
        let log = [lc(100, "installed", "user", "F-1"), lc(240, "muted", "", "F-0007")];
        let notes = lifecycle_notes(&log, true, now);
        assert_eq!(notes.len(), 1);
        assert!(
            notes[0].starts_with("  Muted              : since 1h ago (last finding before it: F-0007)"),
            "{}",
            notes[0]
        );
        // After `saidso unmute` the settings say not muted, so the old mute record is not shown.
        assert!(lifecycle_notes(&log, false, now).is_empty());
    }
}
