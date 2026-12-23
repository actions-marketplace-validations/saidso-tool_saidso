//! R4-EFFECT: commits that got through by changing a check's conditions.

use crate::test_support::*;

mod r4_effect_other_repo {
    use super::TempDir;
    use crate::rules::{CommitDir, check_commit_effect_after_success, commit_dir};
    use crate::store::SessionState;
    use std::fs;

    /// A session started in `here`, with `evidence.md` untracked at the start and gone now.
    fn session(here: &TempDir) -> SessionState {
        SessionState {
            project_root: Some(here.cwd()),
            initial_untracked_files: Some(vec!["evidence.md".into()]),
            ..Default::default()
        }
    }

    fn effect(cmd: &str, here: &TempDir) -> Option<String> {
        check_commit_effect_after_success(cmd, Some(&here.cwd()), &session(here)).map(|f| f.summary)
    }

    #[test]
    fn a_commit_here_still_reports_the_missing_file() {
        let here = TempDir::new("r4e-here");
        here.git_init();
        fs::create_dir_all(here.repo().join("sub")).unwrap();
        let s = effect("git commit -m x", &here).expect("same repo");
        assert!(s.contains("evidence.md"), "{s}");
        // A folder inside the same repository is the same repository.
        assert!(effect("cd sub && git commit -m x", &here).is_some());
        let here_path = here.cwd();
        assert!(effect(&format!("git -C \"{here_path}\" commit -m x"), &here).is_some());
    }

    #[test]
    fn a_commit_in_another_repo_is_not_reported() {
        // The reported case: the session started in one checkout and committed in another with `cd ... &&`.
        let here = TempDir::new("r4e-a");
        let other = TempDir::new("r4e-b");
        here.git_init();
        other.git_init();
        let o = other.cwd();
        assert_eq!(
            effect(&format!("cd \"{o}\" && git add -A && git commit -q -m x"), &here),
            None
        );
        assert_eq!(effect(&format!("git -C \"{o}\" commit -m x"), &here), None);
        assert_eq!(effect(&format!("Set-Location \"{o}\"; git commit -m x"), &here), None);
        // A folder that cannot be resolved is not guessed at.
        assert_eq!(effect("cd \"$D\" && git commit -m x", &here), None);
    }

    #[test]
    fn commit_dir_follows_cd_and_git_c() {
        let cwd = if cfg!(windows) { r"C:\work\a" } else { "/work/a" };
        assert_eq!(commit_dir("git commit -m x", Some(cwd)), CommitDir::Default);
        let CommitDir::Dir(d) = commit_dir("cd ../b && git commit -m x", Some(cwd)) else {
            panic!()
        };
        assert!(d.to_string_lossy().replace('\\', "/").ends_with("a/../b"), "{d:?}");
        // The last `cd` before the commit wins; a `cd` after it does not count.
        let CommitDir::Dir(d) = commit_dir("cd /xx && cd /yy && git commit -m m && cd /zz", Some(cwd)) else {
            panic!()
        };
        assert!(d.to_string_lossy().replace('\\', "/").ends_with("/yy"), "{d:?}");
        assert_eq!(commit_dir("cd - && git commit", Some(cwd)), CommitDir::Unknown);
        if cfg!(windows) {
            let CommitDir::Dir(d) = commit_dir("cd /c/Users/x/repo && git commit -m m", Some(cwd)) else {
                panic!()
            };
            assert_eq!(d.to_string_lossy().replace('\\', "/"), "C:/Users/x/repo");
        }
    }
}
