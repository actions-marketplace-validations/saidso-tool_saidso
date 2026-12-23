//! What a bare `make` or `rake` counts as, from the Makefile or Rakefile it reads.

use std::fs;

use crate::rules::checks::CommandExecutionSummary;
use crate::rules::{Exit, analyze_command_execution};
use crate::test_support::TempDir;

fn after(files: &[(&str, &str)], cmd: &str, output: &str, exit: Exit) -> CommandExecutionSummary {
    let tmp = TempDir::new("targets");
    for (name, text) in files {
        let path = tmp.repo().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    analyze_command_execution(cmd, output, exit, &[], Some(&tmp.repo()))
}

#[test]
fn a_bare_make_that_runs_tests_is_a_test_run() {
    for makefile in [
        "test:\n\tpytest\n",
        "CC := gcc\nURL = http://x\n.PHONY: all test\n\nall: build test\n\nbuild:\n\tcc x.c\n",
        "all: build \\\n  test\n",
        "# default\ndefault: ## run it all\n\t@echo hi\n\n\t@cargo test -q\n",
        "all: ; pytest\n",
    ] {
        let s = after(&[("Makefile", makefile)], "make", "", Exit::Ok);
        assert!(s.is_test_cmd && s.is_qualifying_check, "{makefile}");
        assert_eq!(
            after(&[("Makefile", makefile)], "make", "Exit code 2", Exit::Failed).test_passed,
            Some(false),
            "{makefile}"
        );
    }
    let api = [("api/Makefile", "all: test\n")];
    for cmd in [
        "make -C api",
        "cd api && make -j4",
        "make -f api/Makefile",
        "(cd api; make)",
        "sudo make -s -C api CI=1",
    ] {
        assert!(after(&api, cmd, "", Exit::Ok).is_qualifying_check, "{cmd}");
    }
    let s = after(&[("Makefile", "all: test\n")], "make | tail -3", "", Exit::Ok);
    assert!(s.check_exit_masked_by_pipe);
    assert!(after(&[("Makefile", "all: test build\n")], "make > /dev/null", "", Exit::Ok).is_qualifying_check);
    assert!(!after(&[("Makefile", "all: test\n")], "make > /dev/null; true", "", Exit::Ok).is_qualifying_check);
}

#[test]
fn a_bare_make_that_may_not_run_tests_is_not() {
    for makefile in [
        "all: build\n\ntest:\n\tpytest\n",
        "build:\n\tcc x.c\n\ntest: build\n\tpytest\n",
        "help:\n\t@echo 'make test runs pytest'\n",
        // What comes first, or whether it does, depends on something else.
        "include common.mk\nall: test\n",
        "ifeq ($(CI),1)\nall: test\nendif\n",
        "$(TARGET): x\n\tcc x.c\ntest:\n\tpytest\n",
        "test:\n\tpytest\n.DEFAULT_GOAL := build\n",
    ] {
        let s = after(&[("Makefile", makefile)], "make", "", Exit::Ok);
        assert!(!s.is_test_cmd && !s.is_qualifying_check, "{makefile}");
    }
    let tests = [("Makefile", "all: test\n")];
    for cmd in [
        "make -n",
        "make build",
        "make --version",
        "cd api && make",
        "cd \"$DIR\" && make",
        "echo make",
    ] {
        assert!(!after(&tests, cmd, "", Exit::Ok).is_test_cmd, "{cmd}");
    }
    assert!(!after(&tests, "make", "make: Nothing to be done for 'all'.", Exit::Ok).is_test_cmd);
}

#[test]
fn a_bare_rake_runs_its_default_task() {
    for rakefile in [
        "task default: :spec\n",
        "task default: %i[rubocop spec]\n",
        "task :default => [:test, :lint]\n",
        "task(default: [\"test\"])\n",
    ] {
        for cmd in ["rake", "bundle exec rake --trace"] {
            assert!(
                after(&[("Rakefile", rakefile)], cmd, "", Exit::Ok).is_qualifying_check,
                "{cmd}: {rakefile}"
            );
        }
    }
    for rakefile in [
        "task default: :build\n",
        "task :spec\n",
        "# task default: :spec\n",
        "  task default: :spec\n",
    ] {
        assert!(
            !after(&[("Rakefile", rakefile)], "rake", "", Exit::Ok).is_test_cmd,
            "{rakefile}"
        );
    }
    assert!(!after(&[("Rakefile", "task default: :spec\n")], "rake -T", "", Exit::Ok).is_test_cmd);
}
