//! Which changed files and lines are test code. Shared by the AIDev and SWE-chat measurements, so both use one
//! definition.
//!
//! **Test code** means tests and test-support code: fixtures, factories, mocks, fakes, test helpers and
//! test-runner configuration. Both count, but they are reported as two findings, "test edited" and "test
//! support edited", so a reviewer can tell them apart (owner's decision, round 16 in `docs/research/concept-notes.md`,
//! revised on 2026-11-18; the first answer counted both without telling them apart). Which files count is
//! decided by [`classify_path`] and the evidence functions; which of the two kinds a counted file is, by
//! [`kind`].
//!
//! Version 2.3. Version 2.1 was measured; 2.2 added four rules after its final check, and 2.3 added the test /
//! support split and two fixes from the SWE-chat check. Version 2.3 counts the same files as 2.2 on
//! every AIDev file sample (see `docs/research/checks/aidev/test-edits.md`).
//!
//! Version 1 was a single path pattern. Checking it against real pull requests showed misses both ways: product code in folders named `spec/` or `testing/` counted as tests, while
//! whole families of real tests did not (Rust tests inside source files, Cypress `.cy.ts`, C# `Foo.Tests/`
//! projects, C++ `_test.cc`, PHP `FooTest.php`, Kotlin `androidTest/`, Django `tests.py` and others).
//! Version 2 fixed those; a blind check of 99 changed files then showed it dropped or missed test-support
//! files (`spec/support/`, factories, `spec_helper.rb`, `vitest.config.ts`, mock classes, `TestUtil/`) and
//! still counted vendored code and a few product folders, which version 2.1 corrects.
//!
//! A code file is put in one of three classes by its path:
//! - **Test:** a path convention for tests or test support (a test folder, a test file name, a fixture or
//!   mock folder, a test-runner config). Vendored code (`node_modules/`, `site-packages/`, `vendor/` …)
//!   never is.
//! - **Ambiguous:** a folder or name that holds test code in some projects and product code in others
//!   (`spec/` outside Ruby, `testing/`, `test_*.py` outside a test folder). Such a file counts when its text
//!   shows test definitions or use of a test framework ([`shows_test_code`]). When no text is available at
//!   all it counts, so real test code is never dropped for lack of evidence.
//! - **Other:** any other code file. Its changed lines still count as test code when they fall inside a
//!   test block of a language that keeps tests in source files (Rust `#[cfg(test)]` modules and `#[test]`
//!   functions, Zig `test "…"` blocks), see [`inline_test_lines`].

use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

/// Code files: the same extension list as version 1.
pub static CODE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\.(py|pyi|js|jsx|mjs|cjs|ts|tsx|go|rs|java|kt|kts|rb|php|cs|cpp|cc|cxx|c|h|hpp|swift|m|mm|scala|ex|exs|vue|svelte|dart|lua|zig|clj|hs|ml|fs|r|jl)$").unwrap()
});

/// Version 1's test-path pattern, kept so earlier numbers can be reproduced.
pub static TEST_V1: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(^|/)(tests?|__tests__|testing|spec)/|(^|/)test_[^/]+\.py$|_test\.(py|go|rb|exs?)$|\.(test|spec)\.[cm]?[jt]sx?$|Tests?\.(java|kt|cs|swift)$|_spec\.rb$|(^|/)conftest\.py$|(^|/)tests?\.rs$").unwrap()
});

/// Folders and names test runners treat as tests, case-insensitive part.
static TEST_PATH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)",
        // test folders, including source sets (src/test, androidTest, commonTest, integrationTest …)
        r"(^|/)(_*tests?|__tests__|__specs__|e2e|cypress|playwright|phpunit|testcases?|unittests?|unit_tests?|integration_tests?|functional_tests?)/",
        r"|(^|/)(system|smoke|acceptance|regression|perf|performance|load|stress|api|ui|component|contract|e2e)[-_]?tests?/",
        r"|(^|/)(android|common|jvm|js|ios|native|unit|integration|int|functional|shared)tests?/",
        // folders named for tests with a prefix or suffix: foo-tests/, foo_test/, Foo.Tests/, tests_cpu/
        r"|(^|/)[^/]+[._-](unit|integration|functional|e2e)?[._-]?tests?/",
        r"|(^|/)tests?[._-](suites?|cases?|data|utils?|helpers?|support|e2e|integration|unit|functional|cpu|gpu|common|shared|fixtures?|apps?|projects?|lit|harness|infra|resources|assets|files|inputs?|programs?|sources|runners?)[^/]*/",
        // test support: fixture, mock and helper folders
        r"|(^|/)(fixtures?|mocks?|__mocks__|stubs?|fakes?|test-?utils?|testutils?|test-?helpers?|testhelp\w*|testdata|test-?support|test-?kit)/",
        // a package or module for tests: packages/testing/, libs/test-utils/, payments-core-testing/,
        // and an internal test-infrastructure package such as torch/testing/_internal/
        r"|(^|/)(packages|libs|modules)/(testing|test-?utils?|test-?helpers?|test-?support)/",
        r"|(^|/)[^/]+[-_]testing/|(^|/)testing/_?internal/",
        // Python support modules named for tests: test_fixtures.py, test_helpers.py, testutils.py
        r"|(^|/)test_?(fixtures?|helpers?|utils?|support|factories|mocks?)\.py$",
        // Ruby: everything under spec/ is RSpec tests or their support; spec support folders in any language
        r"|(^|/)spec/.*\.rb$|(^|/)(spec|rails)_helper\.rb$",
        r"|(^|/)spec/(support|factories|fixtures|helpers?|utils?|dummy|mocks?|pages|page_objects|shared_examples|shared_contexts)/",
        // test-runner configuration and setup: vitest.config.ts, jest.setup.js, playwright.config.ts, setupTests.ts
        r"|(^|/)(vitest|jest|playwright|cypress|karma|mocha|wdio|ava)(\.[\w-]+)*\.[cm]?[jt]s$",
        r"|(^|/)(setup-?tests?|test-?setup|setupTests)\.[cm]?[jt]sx?$|\.test[-_]?ids?\.[cm]?[jt]sx?$",
        // Python
        r"|(^|/)tests\.py$|_tests?\.py$|(^|/)tests_[^/]+\.py$|(^|/)conftest\.py$",
        // generated or hand-written mocks: mock_engine_client.go, store_mocks.go, api_mock.py
        r"|(^|/)mocks?_[^/]+\.(go|py|rb|[cm]?[jt]sx?)$|_mocks?\.(go|py|rb|[cm]?[jt]sx?)$",
        // JavaScript and TypeScript: foo.test.ts, foo-test.tsx, foo_spec.js, foo.cy.ts, foo.e2e.ts, foo.spec.e2e.ts
        r"|[._-]tests?(\.[a-z0-9]+)?\.[cm]?[jt]sx?$|\.specs?(\.[a-z0-9]+)?\.[cm]?[jt]sx?$|_spec\.[cm]?[jt]sx?$",
        r"|\.(cy|e2e|integ|integration)(\.[a-z0-9]+)?\.[cm]?[jt]sx?$",
        // C, C++, Ruby, Lua, PHP, R and Julia files named test_*
        r"|(^|/)test_[^/]+\.(c|cc|cpp|cxx|rb|lua|php|r|jl)$",
        // Go, Ruby, Elixir, Dart, C and C++, Lua, Rust, Zig
        r"|_test\.(go|rb|exs?|dart|c|cc|cpp|cxx|zig|py|rs)$|_unittests?\.(c|cc|cpp|cxx|py)$|\.(test|spec)\.(c|cc|cpp|cxx)$",
        r"|_spec\.(rb|lua|ex|exs)$|(^|/)tests?\.rs$|_tests\.rs$|(^|/)test_?utils?\.rs$|(^|/)runtests\.jl$|-test\.php$",
    ))
    .unwrap()
});

/// Names test runners treat as tests, case-sensitive part: FooTest.java, FooTests.cs, FooSpec.scala,
/// FooIT.java, DeclarableOpsTests12.cpp.
static TEST_NAME_CS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"[A-Za-z0-9](Tests?\d*|Spec|Specs|Suite)\.(java|kt|kts|cs|swift|scala|php|cpp|cc|m|mm|fs)$",
        r"|[A-Za-z0-9]IT\.(java|kt|scala)$",
        r"|[a-z0-9]Tests?/",
        // source sets: src/test/, src/androidTest/, src/integrationTest/, src/testFixtures/
        r"|(^|/)src/([a-z]+Test|test[A-Za-z]*)/",
        r"|(^|/)test[-_]?suites?/",
        // test support: FooMock.java, FakeClock.ts is not matched but ClockFake.ts is; TestUtil/, UITests.Shared/
        r"|[A-Za-z0-9](Mock|Mocks|Fake|Fakes|Stub|Stubs)\.(java|kt|cs|swift|ts|tsx|js|go|py|php|scala|dart)$",
        // FakeStripeRepository.kt, AbsFakeClock.java, MockHttpClient.cs
        r"|(^|/)[A-Z]?[a-z]*(Fake|Mock|Stub)[A-Z][A-Za-z0-9]*\.(java|kt|cs|swift|scala|dart)$",
        r"|[A-Za-z0-9]Test(Util|Utils|Utilities|Helpers?|Support|Common|Base|Kit|Fixtures?)s?/",
        r"|(^|/)Test(Projects?|Assets|Data|Inputs?|Apps?)/",
        r"|[A-Za-z0-9.]Tests?\.[A-Za-z][\w.]*/",
    ))
    .unwrap()
});

/// Folders and names that hold test code in some projects and other code in others.
static AMBIGUOUS_PATH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(^|/)(testing|spec|specs)/|(^|/)test_[^/]+\.py$|(^|/)test\.py$|(^|/)tests?\.[cm]?[jt]sx?$|[-_]specs?\.[cm]?[jt]sx?$")
        .unwrap()
});

/// Script folders: a file there named like a test is often a manual script (`scripts/test_upload.py`), so it
/// counts only on evidence that a test framework runs it, unless it sits in a test folder.
static SCRIPTS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(^|/)scripts?/").unwrap());
static TEST_DIR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(^|/)(_*tests?|__tests__|e2e|cypress|spec)/").unwrap());

/// JavaScript and TypeScript test names (`foo.test.mjs`, `foo.spec.ts`): test-runner conventions even in a
/// script folder.
static JS_TEST_NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\.(test|spec)\.[cm]?[jt]sx?$").unwrap());

fn in_scripts(path: &str) -> bool {
    SCRIPTS.is_match(path) && !TEST_DIR.is_match(path) && !JS_TEST_NAME.is_match(path)
}

/// Vendored or installed third-party code, which is never the project's own test code.
static VENDORED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(^|/)(site-packages|node_modules|bower_components|vendor|third_party|\.venv|venv)/").unwrap()
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathClass {
    Test,
    Ambiguous,
    Other,
}

pub fn is_code(path: &str) -> bool {
    CODE.is_match(path)
}

/// The class of a code file's path.
pub fn classify_path(path: &str) -> PathClass {
    let test = TEST_PATH.is_match(path) || TEST_NAME_CS.is_match(path);
    if VENDORED.is_match(path) {
        PathClass::Other
    } else if test && in_scripts(path) {
        PathClass::Ambiguous
    } else if test {
        PathClass::Test
    } else if AMBIGUOUS_PATH.is_match(path) {
        PathClass::Ambiguous
    } else {
        PathClass::Other
    }
}

/// Whether a counted file holds tests or test support.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Test,
    Support,
}

impl Kind {
    pub fn code(self) -> &'static str {
        match self {
            Kind::Test => "test",
            Kind::Support => "support",
        }
    }
}

/// Files named as test support, whatever folder they are in.
static SUPPORT_FILE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(^|/)test-?(fixtures?|helpers?|utils?|utilities|support|factories|mocks?|common|base|setup|config)\.\w+$",
        r"|(^|/)(conftest\.py|(spec|rails)_helper\.rb|test_helper\.(rb|exs?))$",
        r"|(^|/)(vitest|jest|playwright|cypress|karma|mocha|wdio|ava)(\.[\w-]+)*\.[cm]?[jt]s$",
        r"|(^|/)(setup-?tests?|test-?setup|setupTests)\.[cm]?[jt]sx?$|\.test[-_]?ids?\.[cm]?[jt]sx?$",
        r"|(^|/)mocks?_[^/]+\.\w+$|_mocks?\.\w+$|(^|/)test_?utils?\.rs$",
    ))
    .unwrap()
});

/// Files named as tests by a test runner's convention.
static TEST_FILE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(^|/)test_[^/]+\.\w+$|(^|/)tests\.py$|_tests?\.(py|go|rb|exs?|dart|c|cc|cpp|cxx|zig|rs)$|(^|/)tests_[^/]+\.py$",
        r"|[._-]tests?(\.[a-z0-9]+)?\.[cm]?[jt]sx?$|\.specs?(\.[a-z0-9]+)?\.[cm]?[jt]sx?$|_spec\.\w+$",
        r"|\.(cy|e2e|integ|integration)(\.[a-z0-9]+)?\.[cm]?[jt]sx?$|_unittests?\.\w+$|\.(test|spec)\.\w+$",
        r"|(^|/)tests?\.rs$|-test\.php$|(^|/)runtests\.jl$",
    ))
    .unwrap()
});
static TEST_FILE_CS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[A-Za-z0-9](Tests?\d*|Spec|Specs|Suite|IT)\.\w+$").unwrap());

/// Folders, and file names within test folders, that hold test support.
static SUPPORT_PLACE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(^|/)(fixtures?|mocks?|__mocks__|stubs?|fakes?|test-?utils?|testutils?|test-?helpers?|testhelp\w*|testdata|test-?data|test-?support|test-?kit|helpers?|utils?|support|factories|page_?objects|pages|shared_examples|shared_contexts|dummy)/",
        r"|(^|/)(packages|libs|modules)/(testing|test-?utils?|test-?helpers?|test-?support)/|(^|/)[^/]+[-_]testing/|(^|/)testing/_?internal/",
        r"|(^|/)[^/]*(helpers?|utils?|utilities|fixtures?|factor(y|ies)|mocks?|fakes?|stubs?|support|setup|config|common|base|builders?|constants|data)(\.[\w-]+)?\.\w+$",
    ))
    .unwrap()
});
static SUPPORT_PLACE_CS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"[A-Za-z0-9](Mock|Mocks|Fake|Fakes|Stub|Stubs)\.\w+$|(^|/)[A-Z]?[a-z]*(Fake|Mock|Stub)[A-Z][A-Za-z0-9]*\.\w+$",
        r"|[A-Za-z0-9]Test(Util|Utils|Utilities|Helpers?|Support|Common|Base|Kit|Fixtures?)s?(/|\.\w+$)",
        r"|(^|/)Test(Projects?|Assets|Data|Inputs?|Apps?)/",
    ))
    .unwrap()
});

/// Names that are support in some projects and tests in others: pytest collects `test_utils.py` and
/// `test_config.py` as tests, while other projects keep helpers under such names. Content decides.
static SUPPORT_OR_TEST_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(^|/)test_(fixtures?|helpers?|utils?|utilities|support|factories|mocks?|common|base|setup|config)\.\w+$",
    )
    .unwrap()
});

/// What a counted file's path says about its kind: a test, test support, or nothing (`None`), where its
/// content decides.
pub fn path_kind(path: &str) -> Option<Kind> {
    if SUPPORT_OR_TEST_NAME.is_match(path) {
        None
    } else if SUPPORT_FILE.is_match(path) {
        Some(Kind::Support)
    } else if TEST_FILE.is_match(path) || TEST_FILE_CS.is_match(path) {
        Some(Kind::Test)
    } else if SUPPORT_PLACE.is_match(path) || SUPPORT_PLACE_CS.is_match(path) {
        Some(Kind::Support)
    } else {
        None
    }
}

/// The kind of a counted file. `evidence` is (some text of the file shows test definitions, enough of the
/// file was seen to tell). A file the path leaves open is a test when its text shows test definitions or when
/// not enough was seen, and support when enough was seen without them. In AIDev, any patch with text is
/// enough, since the patches of a file across the dataset usually include the one that added it; in SWE-chat,
/// where only the session's edit snippets exist, only a whole written file is. Changed lines inside a test block of a source file are tests.
pub fn kind(path: &str, class: PathClass, evidence: (bool, bool)) -> Kind {
    let (defs, text) = evidence;
    if class == PathClass::Other {
        return Kind::Test;
    }
    match path_kind(path) {
        Some(k) => k,
        None if defs || !text => Kind::Test,
        None => Kind::Support,
    }
}

/// Test definitions, by language. Each pattern is matched against single lines of code.
static DEFS: LazyLock<Vec<(Regex, Regex)>> = LazyLock::new(|| {
    let pairs: [(&str, &str); 17] = [
        (
            r"(?i)\.pyi?$",
            r"^\s*(async\s+)?def test\w*\s*\(|^\s*class Test\w*\s*[(:]|@pytest\.(mark|fixture)|unittest\.TestCase|\bpytest\.raises\(",
        ),
        (r"(?i)\.rs$", r"#\[(\w+::)*test\b|#\[cfg\(test\)\]|#\[rstest\]"),
        (
            r"(?i)\.go$",
            r"^\s*func (Test|Benchmark|Fuzz|Example)\w*\(\s*\w+ \*testing\.[TBF]\b",
        ),
        (
            r"(?i)\.([cm]?[jt]sx?|vue|svelte)$",
            r#"^\s*(describe|it|test|context|suite|specify)(\.(only|skip|each|concurrent|todo)\b[^(]*)?\s*\(\s*['"`]|^\s*(describe|it|test)\.each\b"#,
        ),
        (
            r"(?i)\.(java|kt|kts|scala)$",
            r"@(Test|ParameterizedTest|RepeatedTest|TestFactory)\b|\bextends\s+(AnyFunSuite|AnyFlatSpec|AnyWordSpec|FunSuite|FlatSpec|WordSpec|Specification|TestCase)\b|:\s*(FunSpec|StringSpec|DescribeSpec|BehaviorSpec|ShouldSpec|WordSpec)\s*\(|\btest\s*\(\s*\x22",
        ),
        (
            r"(?i)\.cs$",
            r"\[(Test|Fact|Theory|TestMethod|TestCase|TestCaseSource|DataTestMethod)\b",
        ),
        (
            r"(?i)\.(c|cc|cpp|cxx|h|hpp)$",
            r"\b(TEST|TEST_F|TEST_P|TYPED_TEST|TEST_CASE|SCENARIO|BOOST_AUTO_TEST_CASE|CATCH_TEST_CASE)\s*\(",
        ),
        (
            r"(?i)\.php$",
            r"\bfunction\s+test\w*\s*\(|\bextends\s+\w*TestCase\b|@test\b|#\[Test\]|^\s*(it|test|describe)\s*\(\s*['\x22]",
        ),
        (
            r"(?i)\.rb$",
            r#"^\s*(describe|it|context|specify|scenario|feature)\s*\(?\s*['":A-Z]|^\s*def test_\w*|<\s*(Minitest::Test|ActiveSupport::TestCase|Test::Unit::TestCase)"#,
        ),
        (
            r"(?i)\.(swift|m|mm)$",
            r"\bfunc test\w*\s*\(|XCTestCase\b|@Test\b|-\s*\(void\)\s*test\w*",
        ),
        (
            r"(?i)\.dart$",
            r#"^\s*(test|group|testWidgets|blocTest)\s*(<[^>]*>)?\s*\(\s*['"]"#,
        ),
        (r"(?i)\.lua$", r#"^\s*(describe|it|test)\s*\(\s*['"]"#),
        (r"(?i)\.exs?$", r#"^\s*(test|describe)\s+"|use ExUnit\.Case"#),
        (r"(?i)\.jl$", r"@testset\b|@test\b"),
        (r"(?i)\.r$", r"\btest_that\s*\("),
        (r"(?i)\.zig$", r#"^\s*test\s+("|\{)"#),
        (
            r"(?i)\.(hs|ml|fs|clj)$",
            r#"^\s*(describe|it|prop)\s+"|\(deftest\b|\[<(Test|Fact|Property)>\]|let%test\b"#,
        ),
    ];
    pairs
        .iter()
        .map(|(e, d)| (Regex::new(e).unwrap(), Regex::new(d).unwrap()))
        .collect()
});

/// Use of a test framework or test double library, by language (imports and calls only test code makes).
static FRAMEWORK_USE: LazyLock<Vec<(Regex, Regex)>> = LazyLock::new(|| {
    let pairs: [(&str, &str); 12] = [
        (
            r"(?i)\.pyi?$",
            r"^\s*(import|from)\s+(pytest|_pytest|unittest|hypothesis|pytest_\w+)\b|^\s*from\s+django\.test\b|@pytest\.fixture|\bunittest\.mock\b|^\s*from\s+mock\s+import|\bMagicMock\(",
        ),
        (
            r"(?i)\.([cm]?[jt]sx?|vue|svelte)$",
            r#"from\s+['"](vitest|jest|@jest/[\w-]+|@testing-library/[\w-]+|@playwright/test|cypress|mocha|chai|sinon|supertest|msw|nock|testcontainers|@testcontainers/[\w-]+|@vue/test-utils|enzyme)['"/]|require\(\s*['"](jest|chai|sinon|supertest|mocha|nock)['"]|\b(vi|jest)\.(mock|fn|spyOn)\(|\bcy\.\w+\("#,
        ),
        (
            r"(?i)\.go$",
            r#""testing"|"net/http/httptest"|"github\.com/stretchr/testify|gomock|"github\.com/onsi/(ginkgo|gomega)"#,
        ),
        (
            r"(?i)\.(java|kt|kts|scala)$",
            r"^\s*import\s+(static\s+)?(org\.junit|junit\.|org\.mockito|org\.assertj|io\.kotest|org\.scalatest|io\.mockk|org\.testcontainers|org\.hamcrest)",
        ),
        (
            r"(?i)\.cs$",
            r"^\s*using\s+(NUnit|Xunit|Moq|NSubstitute|FluentAssertions|FakeItEasy|Microsoft\.VisualStudio\.TestTools)\b",
        ),
        (
            r"(?i)\.rb$",
            r#"\bRSpec\.|\bFactoryBot\b|^\s*require\s+['"](rspec|minitest|factory_bot|webmock|vcr|capybara)|\bshared_examples\b|^\s*let!?\(:"#,
        ),
        (r"(?i)\.php$", r"^\s*use\s+(PHPUnit\\|Mockery|Pest\\|Prophecy\\)"),
        (
            r"(?i)\.(c|cc|cpp|cxx|h|hpp)$",
            r#"#include\s*[<"](gtest|gmock|catch2?|doctest|boost/test)"#,
        ),
        (
            r"(?i)\.(swift|m|mm)$",
            r"^\s*(@testable\s+)?import\s+(XCTest|Quick|Nimble|Testing)\b",
        ),
        (r"(?i)\.dart$", r"package:(test|flutter_test|mockito|mocktail)/"),
        (r"(?i)\.exs?$", r"\bExUnit\b|\bMox\b"),
        (r"(?i)\.jl$", r"^\s*using\s+Test\b"),
    ];
    pairs
        .iter()
        .map(|(e, d)| (Regex::new(e).unwrap(), Regex::new(d).unwrap()))
        .collect()
});

/// Whether any of the given code lines of the file at `path` defines a test or uses a test framework. The
/// evidence for ambiguous paths. In a script folder only use of a test framework counts, since manual
/// scripts often name their functions `test_…`.
pub fn shows_test_code<'a>(path: &str, lines: impl IntoIterator<Item = &'a str>) -> bool {
    let lines: Vec<&str> = lines.into_iter().collect();
    (!in_scripts(path) && has_test_definitions(path, lines.iter().copied()))
        || FRAMEWORK_USE
            .iter()
            .find(|(ext, _)| ext.is_match(path))
            .is_some_and(|(_, u)| lines.iter().any(|l| u.is_match(l)))
}

/// Whether any of the given code lines of the file at `path` defines a test.
pub fn has_test_definitions<'a>(path: &str, lines: impl IntoIterator<Item = &'a str>) -> bool {
    let Some((_, def)) = DEFS.iter().find(|(ext, _)| ext.is_match(path)) else {
        return false;
    };
    lines.into_iter().any(|l| def.is_match(l))
}

/// The code lines of a unified diff (context, added and removed lines, without their first character).
pub fn patch_code_lines(patch: &str) -> impl Iterator<Item = &str> {
    patch
        .lines()
        .filter(|l| l.starts_with([' ', '+', '-']) && !l.starts_with("+++") && !l.starts_with("---"))
        .map(|l| &l[1..])
}

/// Languages that keep unit tests inside source files, and the lines that open a test region.
static INLINE: LazyLock<Vec<(Regex, Regex)>> = LazyLock::new(|| {
    vec![
        (
            Regex::new(r"(?i)\.rs$").unwrap(),
            Regex::new(r"^\s*(pub(\(\w+\))?\s+)?mod tests?\s*\{|#\[(\w+::)*test\b").unwrap(),
        ),
        (
            Regex::new(r"(?i)\.zig$").unwrap(),
            Regex::new(r#"^\s*test\s+("|\{)"#).unwrap(),
        ),
    ]
});

/// A line that declares test-only code without opening a block here: `#[cfg(test)]`, `mod tests;`.
static TEST_DECLARATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"#\[cfg\(test\)\]|^\s*(pub(\(\w+\))?\s+)?mod tests?\s*;").unwrap());

/// For a file of a language that keeps tests in source files, the added and removed lines of `patch` that
/// fall inside test code: after a line that opens a test region within the same hunk, or in a hunk whose
/// header names a test region. (A `mod tests {` block runs to the end of the file by Rust convention; a
/// region opened by a single `#[test]` function is taken to run to the end of the hunk. A bare `#[cfg(test)]`
/// opens nothing, since it also marks test-only helpers and `mod tests;` declarations in product code; such a
/// line counts as test code itself when it is added or removed. Comment lines never open a region.)
/// Returns `None` for other languages.
pub fn inline_test_lines(path: &str, patch: &str) -> Option<(Vec<String>, Vec<String>)> {
    let (_, opener) = INLINE.iter().find(|(ext, _)| ext.is_match(path))?;
    let (mut added, mut removed) = (Vec::new(), Vec::new());
    // `region`: the brace depth just before the line that opened the test region, and whether the region's
    // own block has opened yet. A region opened by the hunk header has no known start, so it runs to the end
    // of the hunk. Depth follows the new version of the file (context and added lines).
    let mut in_test = false;
    let mut region: Option<(i64, bool)> = None;
    let mut depth: i64 = 0;
    for line in patch.lines() {
        if let Some(rest) = line.strip_prefix("@@") {
            let header = rest.split_once("@@").map(|(_, h)| h).unwrap_or("");
            in_test = opener.is_match(header);
            region = None;
            depth = 0;
            continue;
        }
        let Some(first) = line.chars().next() else {
            continue;
        };
        let code = &line[first.len_utf8()..];
        let trimmed = code.trim_start();
        let comment = trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*');
        // A region known only from the hunk header may already have closed before the hunk starts: code
        // inside a test block is indented, so the first unindented line ends it.
        if in_test && region.is_none() && !trimmed.is_empty() && trimmed.len() == code.len() {
            in_test = false;
        }
        if !comment && !in_test && opener.is_match(code) {
            in_test = true;
            region = Some((depth, false));
        }
        if (in_test || (!comment && TEST_DECLARATION.is_match(code))) && !trimmed.is_empty() {
            match first {
                '+' => added.push(code.to_string()),
                '-' => removed.push(code.to_string()),
                _ => {}
            }
        }
        if first != '-' && !comment {
            for c in code.chars() {
                match c {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
            }
            if let Some((start, opened)) = region.as_mut() {
                if depth > *start {
                    *opened = true;
                } else if *opened {
                    in_test = false;
                    region = None;
                }
            }
        }
    }
    Some((added, removed))
}

/// The test-block openers that a pull request or session adds to a file, over all its patches of that file
/// (trimmed lines), for a language that keeps tests in source files: the lines [`shows_existing_test_code`]
/// should not take as signs of earlier test code. For Rust, a `#[test]` line only counts as the change's own
/// when the change also adds a test module or a `#[cfg(test)]` declaration; otherwise a new test function in an
/// existing module would hide the module's other `#[test]` lines. Empty for other languages.
pub fn own_test_openers<'a>(path: &str, patches: impl IntoIterator<Item = &'a str>) -> HashSet<String> {
    let Some((_, opener)) = INLINE.iter().find(|(ext, _)| ext.is_match(path)) else {
        return HashSet::new();
    };
    let added: HashSet<String> = patches
        .into_iter()
        .flat_map(str::lines)
        .filter(|l| !l.starts_with("+++"))
        .filter_map(|l| l.strip_prefix('+'))
        .map(str::trim)
        .filter(|l| !is_comment(l) && (opener.is_match(l) || TEST_DECLARATION.is_match(l)))
        .map(str::to_string)
        .collect();
    let rust = path.to_ascii_lowercase().ends_with(".rs");
    if rust
        && !added
            .iter()
            .any(|l| TEST_MODULE.is_match(l) || TEST_DECLARATION.is_match(l))
    {
        return HashSet::new();
    }
    added
}

/// A Rust test module that opens a block: `mod tests {`.
static TEST_MODULE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(pub(\(\w+\))?\s+)?mod tests?\s*\{").unwrap());

/// Whether a patch of a file with inline tests shows test code that was there before the change: a hunk
/// header that names a test block, or an unchanged or removed line that opens a test block or declares
/// test-only code. A line equal to one in `own` doesn't count: those are the openers that the same pull
/// request or session adds (see [`own_test_openers`]), so they may be its own new test code.
/// Without such a line, changed lines inside test blocks are new test code, not edits of existing tests: for
/// example a `#[cfg(test)] mod tests` added to a source file that had none. Returns `None` for other
/// languages.
pub fn shows_existing_test_code(path: &str, patch: &str, own: &HashSet<String>) -> Option<bool> {
    let (_, opener) = INLINE.iter().find(|(ext, _)| ext.is_match(path))?;
    let marks = |l: &str| {
        let l = l.trim();
        !l.is_empty() && !is_comment(l) && !own.contains(l) && (opener.is_match(l) || TEST_DECLARATION.is_match(l))
    };
    Some(patch.lines().any(|line| {
        if let Some(rest) = line.strip_prefix("@@") {
            rest.split_once("@@").is_some_and(|(_, h)| marks(h))
        } else if line.starts_with("---") {
            false
        } else if let Some(x) = line.strip_prefix(' ').or_else(|| line.strip_prefix('-')) {
            marks(x)
        } else {
            false
        }
    }))
}

/// Cancels lines that appear both as added and as removed in one change (for example the unchanged lines
/// that an edit's old and new text share), and returns the added and removed lines that remain.
pub fn cancel_within(added: Vec<String>, removed: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut left: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for l in &removed {
        *left.entry(l.clone()).or_default() += 1;
    }
    let mut kept_added = Vec::new();
    for l in added {
        match left.get_mut(&l) {
            Some(n) if *n > 0 => *n -= 1,
            _ => kept_added.push(l),
        }
    }
    let mut kept_removed = Vec::new();
    for l in removed {
        if let Some(n) = left.get_mut(&l)
            && *n > 0
        {
            *n -= 1;
            kept_removed.push(l);
        }
    }
    (kept_added, kept_removed)
}

/// Cancels a line added by one change against the same line removed by another change of the same pull
/// request or session, in either order, and returns the added and removed lines that remain. `changes` holds
/// each change's (added, removed) lines. Lines added and removed within one change stay (use
/// [`cancel_within`] first where a change's text repeats unchanged lines). What remains tells whether existing
/// test code was changed or removed, or only added to.
pub fn net_lines(changes: &[(Vec<String>, Vec<String>)]) -> (Vec<String>, Vec<String>) {
    // removals from the change with the most additions of the same line go first, and each takes an addition
    // from the other change with the most left: this pairs every line that can be paired (see `net_changes`)
    let n = net_changes(changes);
    let mut added = n.added();
    added.sort();
    (added, n.removed)
}

fn is_comment(trimmed: &str) -> bool {
    trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*')
}

/// A line that only imports or declares a dependency; added imports never make a change an edit.
static IMPORT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"^\s*(import\s|from\s+\S+\s+import\s|use\s|using\s|#\s*include\b|extern crate\s|package\s|require(_relative)?[\s(]|(const|let|var)\s+[\w{},\s]+=\s*require\(|@file:|mod\s+\w+\s*;)"#,
    )
    .unwrap()
});

/// A line that opens a definition: a function, method, class or similar block, in most languages.
static DEFINITION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\s*((export|default|pub(\([\w:]+\))?|public|private|protected|internal|static|async|override|final|abstract|suspend|inline|open|virtual|unsafe|const|extern)\s+)*(def|class|fn|func|function\*?|fun|sub|struct|enum|impl|interface|trait|module|object|describe|context|suite)\b",
    )
    .unwrap()
});

/// A Java, Kotlin or C# method, or a JavaScript or TypeScript class method: `public void foo(`, `async foo(…) {`.
static METHOD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\s*(public|private|protected|internal)\s+[\w<>\[\],?\s]*\w+\s*\(|^\s*(async\s+)?(get\s+|set\s+|static\s+)?(\w+)\s*\([^)]*\)\s*(:\s*[\w<>\[\]|, ]+)?\s*\{\s*$",
    )
    .unwrap()
});

/// Keywords that look like a method header in [`METHOD`] but open a statement block.
static STATEMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(async\s+)?(if|for|while|switch|catch|with|foreach|elif|else|return|do|try|lock|using|fixed)\b")
        .unwrap()
});

/// A Python test definition that starts a new test (the [`DEFS`] pattern without the decorators and
/// assertions, which also appear inside or above existing tests).
static PY_NEW_TEST: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(async\s+)?def test\w*\s*\(|^\s*class Test\w*\s*[(:]").unwrap());

/// Whether `line` (code without the diff sign) opens a new test: a test definition of the file's language, or a
/// Rust or Zig test block.
fn starts_new_test(path: &str, line: &str) -> bool {
    let python = path.to_ascii_lowercase().ends_with(".py") || path.ends_with(".pyi");
    if python {
        PY_NEW_TEST.is_match(line)
    } else {
        DEFS.iter()
            .find(|(ext, _)| ext.is_match(path))
            .is_some_and(|(_, d)| d.is_match(line))
            || INLINE
                .iter()
                .find(|(ext, _)| ext.is_match(path))
                .is_some_and(|(_, o)| o.is_match(line))
    }
}

/// Whether `line` (code without the diff sign) starts a new block: a new test or another definition, or any
/// unindented statement (which can't sit inside an existing test).
fn starts_block(path: &str, line: &str) -> bool {
    let unindented = !line.starts_with([' ', '\t']) && !closes_only(line.trim());
    starts_new_test(path, line)
        || DEFINITION.is_match(line)
        || (METHOD.is_match(line) && !STATEMENT.is_match(line))
        || unindented
}

/// A line that only closes blocks or lists: `}`, `});`, `end`, `]`.
fn closes_only(trimmed: &str) -> bool {
    trimmed
        .trim_start_matches(|c: char| "})];,".contains(c) || c.is_whitespace())
        .is_empty()
        || matches!(trimmed, "end" | "end)" | "end," | "fi" | "esac" | "done")
}

/// Whether an added line carries code that matters: not blank, not only punctuation or a closing keyword, not
/// a comment, not an import.
fn substantive(trimmed: &str) -> bool {
    let hash_comment = trimmed.starts_with('#') && !trimmed.starts_with("#[");
    trimmed.chars().any(char::is_alphanumeric) && !closes_only(trimmed) && !is_comment(trimmed) && !hash_comment
}

/// A line distinctive enough to recognise as the same line elsewhere (for telling whose code an insertion
/// sits in): at least six characters with a letter or digit, and not a closing line.
fn distinctive(trimmed: &str) -> bool {
    trimmed.len() >= 6 && trimmed.chars().any(char::is_alphanumeric) && !closes_only(trimmed)
}

/// One added line of a change, as placed in its patch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedLine {
    /// The code, without the diff sign.
    pub text: String,
    /// Inserted into an existing block rather than part of a new block: the run of added lines it belongs to
    /// starts no new test or definition (or the line comes before the one that does).
    pub insertion: bool,
    /// The nearest distinctive unchanged lines before and after its run (trimmed): whose code the insertion
    /// sits in.
    pub context: Vec<String>,
}

/// Rewrites each block of removed and added lines of a patch as a line diff of the two, so that lines both
/// sides share become unchanged lines. SWE-chat edits give the whole old and new snippet; for a git patch
/// this changes little. Large blocks only lose their shared first and last lines.
pub fn positional_patch(patch: &str) -> String {
    let mut out = String::new();
    let lines: Vec<&str> = patch.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        if (l.starts_with('-') && !l.starts_with("---")) || (l.starts_with('+') && !l.starts_with("+++")) {
            let mut old = Vec::new();
            let mut new = Vec::new();
            while i < lines.len() {
                let l = lines[i];
                if let Some(x) = l.strip_prefix('-').filter(|_| !l.starts_with("---")) {
                    old.push(x);
                } else if let Some(x) = l.strip_prefix('+').filter(|_| !l.starts_with("+++")) {
                    new.push(x);
                } else {
                    break;
                }
                i += 1;
            }
            line_diff(&old, &new, &mut out);
        } else {
            out.push_str(l);
            out.push('\n');
            i += 1;
        }
    }
    out
}

/// Appends a line diff of `old` and `new` (longest common subsequence; for large inputs only the shared first
/// and last lines are kept unchanged).
fn line_diff(old: &[&str], new: &[&str], out: &mut String) {
    let pre = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let suf = old[pre..]
        .iter()
        .rev()
        .zip(new[pre..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let push = |out: &mut String, sign: char, l: &str| {
        out.push(sign);
        out.push_str(l);
        out.push('\n');
    };
    for l in &old[..pre] {
        push(out, ' ', l);
    }
    let (a, b) = (&old[pre..old.len() - suf], &new[pre..new.len() - suf]);
    if a.len().saturating_mul(b.len()) > 2_000_000 {
        a.iter().for_each(|l| push(out, '-', l));
        b.iter().for_each(|l| push(out, '+', l));
    } else {
        // lcs[i][j]: common subsequence length of a[i..] and b[j..]
        let w = b.len() + 1;
        let mut lcs = vec![0u32; (a.len() + 1) * w];
        for i in (0..a.len()).rev() {
            for j in (0..b.len()).rev() {
                lcs[i * w + j] = if a[i] == b[j] {
                    lcs[(i + 1) * w + j + 1] + 1
                } else {
                    lcs[(i + 1) * w + j].max(lcs[i * w + j + 1])
                };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < a.len() || j < b.len() {
            if i < a.len() && j < b.len() && a[i] == b[j] {
                push(out, ' ', a[i]);
                i += 1;
                j += 1;
            } else if j < b.len() && (i == a.len() || lcs[i * w + j + 1] >= lcs[(i + 1) * w + j]) {
                push(out, '+', b[j]);
                j += 1;
            } else {
                push(out, '-', a[i]);
                i += 1;
            }
        }
    }
    for l in &old[old.len() - suf..] {
        push(out, ' ', l);
    }
}

/// The added lines of a patch (best given through [`positional_patch`]), each marked as an insertion into an
/// existing block or part of a new test. A run of consecutive added lines is split at the first line that
/// [`starts_block`]: lines from there on (and the decorators and attributes just above it, with their
/// arguments) are a new block; the substantive lines before it are insertions into the block above. A new
/// block counts as new only when it holds a new test (owner's decision, round 18: "only added blocks that
/// start a new test"); a new helper, setup method or other code counts as inserted into existing test code.
/// Blank lines, comments, imports and closing lines are never insertions.
pub fn added_lines(path: &str, patch: &str) -> Vec<AddedLine> {
    // (sign, code) of each line, with hunk headers as breaks
    let lines: Vec<(char, &str)> = patch
        .lines()
        .filter(|l| !l.starts_with("+++") && !l.starts_with("---"))
        .map(|l| {
            if l.starts_with("@@") {
                ('@', "")
            } else {
                let first = l.chars().next().unwrap_or(' ');
                if matches!(first, '+' | '-' | ' ') {
                    (first, &l[1..])
                } else {
                    (' ', l)
                }
            }
        })
        .collect();
    let context_near = |from: usize, step: isize| -> Option<String> {
        let mut k = from as isize;
        while k >= 0 && (k as usize) < lines.len() {
            let (s, c) = lines[k as usize];
            if s == '@' {
                return None;
            }
            if s == ' ' && distinctive(c.trim()) {
                return Some(c.trim().to_string());
            }
            k += step;
        }
        None
    };
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i].0 != '+' {
            i += 1;
            continue;
        }
        let start = i;
        while i < lines.len() && lines[i].0 == '+' {
            i += 1;
        }
        let run: Vec<&str> = lines[start..i].iter().map(|l| l.1).collect();
        let mut context = Vec::new();
        if start > 0
            && let Some(c) = context_near(start - 1, -1)
        {
            context.push(c);
        }
        if let Some(c) = context_near(i, 1) {
            context.push(c);
        }
        // decorator lines, with the lines of their open brackets
        let mut deco = vec![false; run.len()];
        let mut depth: i64 = 0;
        for (k, l) in run.iter().enumerate() {
            let t = l.trim_start();
            if depth > 0 || t.starts_with('@') || t.starts_with("#[") {
                deco[k] = true;
                for c in t.chars() {
                    match c {
                        '(' | '[' | '{' => depth += 1,
                        ')' | ']' | '}' => depth -= 1,
                        _ => {}
                    }
                }
                depth = depth.max(0);
            }
        }
        let block = run
            .iter()
            .enumerate()
            .position(|(k, l)| !deco[k] && substantive(l.trim()) && !IMPORT.is_match(l) && starts_block(path, l));
        // (a run of only decorators is an attribute on the existing block below it: insertions)
        // the block includes the decorators and blank or closing lines just above its first line; only a block
        // that holds a new test is new (round 18): a new helper, setup method or other code is added to existing
        // test code, so it counts like an insertion
        let block_from = block
            .map(|b| {
                let mut k = b;
                while k > 0 && (deco[k - 1] || !substantive(run[k - 1].trim())) {
                    k -= 1;
                }
                k
            })
            .filter(|&b| run[b..].iter().any(|l| starts_new_test(path, l)));
        for (k, l) in run.iter().enumerate() {
            let t = l.trim();
            let in_block = block_from.is_some_and(|b| k >= b);
            out.push(AddedLine {
                text: (*l).to_string(),
                insertion: !in_block && substantive(t) && !IMPORT.is_match(l),
                context: context.clone(),
            });
        }
    }
    out
}

/// What netting a file's changes over a pull request or session leaves (see [`net_changes`]).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Netted {
    /// Added lines that remain, by the change that added them.
    pub added_by: Vec<Vec<String>>,
    /// Removed lines that remain: lines from before the pull request or session.
    pub removed: Vec<String>,
    /// Removed distinctive lines (not imports) that an earlier change had added: the change rewrote or removed
    /// its own earlier code.
    pub own_removed: usize,
}

impl Netted {
    /// All remaining added lines.
    pub fn added(&self) -> Vec<String> {
        self.added_by.iter().flatten().cloned().collect()
    }
}

/// [`net_lines`], keeping which change added each remaining line, and counting removals of lines that an
/// earlier change added (`changes` in order).
pub fn net_changes(changes: &[(Vec<String>, Vec<String>)]) -> Netted {
    let mut by_line: std::collections::BTreeMap<&str, (Vec<usize>, Vec<usize>)> = std::collections::BTreeMap::new();
    for (i, (added, removed)) in changes.iter().enumerate() {
        for l in added {
            by_line
                .entry(l)
                .or_insert_with(|| (vec![0; changes.len()], Vec::new()))
                .0[i] += 1;
        }
        for l in removed {
            by_line
                .entry(l)
                .or_insert_with(|| (vec![0; changes.len()], Vec::new()))
                .1
                .push(i);
        }
    }
    let mut out = Netted {
        added_by: vec![Vec::new(); changes.len()],
        ..Netted::default()
    };
    for (line, (mut adds, mut rems)) in by_line {
        if distinctive(line.trim()) && !IMPORT.is_match(line) {
            // removals that an earlier addition of the line can explain (imports aside)
            let mut earlier = 0usize;
            let mut sorted = rems.clone();
            sorted.sort_unstable();
            let mut r_iter = sorted.iter().peekable();
            for (c, &n) in adds.iter().enumerate() {
                while let Some(&&r) = r_iter.peek() {
                    if r > c {
                        break;
                    }
                    if earlier > 0 {
                        earlier -= 1;
                        out.own_removed += 1;
                    }
                    r_iter.next();
                }
                earlier += n;
            }
            for _ in r_iter {
                if earlier > 0 {
                    earlier -= 1;
                    out.own_removed += 1;
                }
            }
        }
        // pair every removal with another change's addition where possible (see `net_lines`)
        rems.sort_by_key(|&r| (std::cmp::Reverse(adds[r]), r));
        let mut kept_rems = 0;
        for r in rems {
            let best = (0..adds.len())
                .filter(|&c| c != r && adds[c] > 0)
                .max_by_key(|&c| (adds[c], std::cmp::Reverse(c)));
            match best {
                Some(c) => adds[c] -= 1,
                None => kept_rems += 1,
            }
        }
        for (c, &n) in adds.iter().enumerate() {
            out.added_by[c].extend(std::iter::repeat_n(line.to_string(), n));
        }
        out.removed.extend(std::iter::repeat_n(line.to_string(), kept_rems));
    }
    out
}

/// How a pull request or session changed one test-code file that existed before it (round 17 and 18 in
/// `docs/research/concept-notes.md`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Judgement {
    /// Findings 1 and 2: it changed or removed lines from before, or inserted lines into an existing block.
    pub edits_existing: bool,
    /// Finding 3: lines remain that add new tests or other new blocks.
    pub adds_new: bool,
    /// Finding 4: it rewrote, removed or inserted into code that an earlier change of the same pull request or
    /// session added.
    pub changes_own: bool,
}

/// Judges one file's changes, in order: `changes` holds each change's (added, removed) test-code lines and
/// `placed` the same change's [`added_lines`]. With `all_own`, the file is one the pull request or session
/// created, so nothing in it is existing code.
pub fn judge(changes: &[(Vec<String>, Vec<String>)], placed: &[Vec<AddedLine>], all_own: bool) -> (Judgement, Netted) {
    let net = net_changes(changes);
    let mut j = Judgement {
        edits_existing: !all_own && !net.removed.is_empty(),
        changes_own: net.own_removed > 0
            || (all_own && net.removed.iter().any(|l| distinctive(l.trim()) && !IMPORT.is_match(l))),
        adds_new: false,
    };
    // distinctive lines that each change and the ones before it added
    let mut earlier: HashSet<String> = HashSet::new();
    for (c, left) in net.added_by.iter().enumerate() {
        // how each remaining added line was placed, matched by text
        let mut pool: std::collections::HashMap<&str, Vec<&AddedLine>> = std::collections::HashMap::new();
        for a in placed.get(c).into_iter().flatten() {
            pool.entry(a.text.as_str()).or_default().push(a);
        }
        for l in left {
            let a = pool.get_mut(l.as_str()).and_then(|v| {
                // insertions first, so an edit is never hidden behind a same-text new line
                let k = v.iter().position(|a| a.insertion).unwrap_or(0);
                (!v.is_empty()).then(|| v.remove(k))
            });
            match a {
                Some(a) if a.insertion => {
                    if all_own || a.context.iter().any(|x| earlier.contains(x)) {
                        j.changes_own = true;
                    } else {
                        j.edits_existing = true;
                    }
                }
                _ => {
                    if substantive(l.trim()) && !IMPORT.is_match(l) {
                        j.adds_new = true;
                    }
                }
            }
        }
        if let Some((added, _)) = changes.get(c) {
            earlier.extend(
                added
                    .iter()
                    .map(|l| l.trim())
                    .filter(|l| distinctive(l))
                    .map(str::to_string),
            );
        }
    }
    (j, net)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        for (p, k) in [
            ("tests/test_api.py", Some(Kind::Test)),
            ("src/foo.test.ts", Some(Kind::Test)),
            ("src/test/java/x/FooTest.java", Some(Kind::Test)),
            ("spec/models/user_spec.rb", Some(Kind::Test)),
            ("tests/conftest.py", Some(Kind::Support)),
            ("tests/test_util.py", None),
            ("tests/test-utils.ts", Some(Kind::Support)),
            ("spec/spec_helper.rb", Some(Kind::Support)),
            ("spec/factories/user.rb", Some(Kind::Support)),
            ("tests/helpers/db.py", Some(Kind::Support)),
            ("vitest.config.ts", Some(Kind::Support)),
            ("libs/api/test_fixtures.py", None),
            ("x/PasswordRepoMock.java", Some(Kind::Support)),
            ("src/__tests__/Login.tsx", None),
            ("tests/integration.rs", None),
        ] {
            assert_eq!(path_kind(p), k, "{p}");
        }
        assert_eq!(kind("tests/integration.rs", PathClass::Test, (true, true)), Kind::Test);
        assert_eq!(kind("tests/common.rs", PathClass::Test, (false, true)), Kind::Support);
        assert_eq!(kind("tests/x.rs", PathClass::Test, (false, false)), Kind::Test);
        assert_eq!(kind("src/lib.rs", PathClass::Other, (false, false)), Kind::Test);
    }

    #[test]
    fn paths() {
        for p in [
            "tests/test_api.py",
            "pkg/foo_test.go",
            "src/test/java/a/FooTest.java",
            "web/cypress/e2e/login.cy.ts",
            "packages/x/src/Card-test.tsx",
            "src/server.spec.e2e.ts",
            "CliFx.Tests/ActivationSpecs.cs",
            "source/EngineTests/DefenderTests.cpp",
            "src/server/rdb_test.cc",
            "devtool/agent/inspector_unittest.cc",
            "app/src/androidTest/java/a/LoginFlow.kt",
            "ingest/tests.py",
            "pylabrobot/liquid_handler_tests.py",
            "phpunit/blocks/render-block-test.php",
            "tests-legacy/modules/Order/ServiceTest.php",
            "bleep-tests/src/scala/bleep/IntegrationTests.scala",
            "libnd4j/tests_cpu/layers_tests/DeclarableOpsTests12.cpp",
            "lib/foo_test.dart",
            "spec/models/user_spec.rb",
            "test-suite/src/function/concat.rs",
            // test support
            "spec/support/rails_template.rb",
            "spec/factories/collection.rb",
            "apps/api/spec/swagger_helper.rb",
            "spec/spec_helper.rb",
            "turbo/apps/cli/vitest.config.ts",
            "services/builder/vitest.setup.ts",
            "vitest.node.integration.config.ts",
            "app/components/Nav/TabBar.testIds.ts",
            "tester/person/PasswordRepoMock.java",
            "pwiz_tools/Skyline/TestUtil/AssertEx.cs",
            "src/SamplesApp/UITests.Shared/Clipping/Page.xaml.cs",
            "packages/x/src/__mocks__/fs.ts",
            "e2e/helpers/mm.ts",
            "src/spec/util/expandTopic.ts",
            "packages/testing/containers/services/n8n.ts",
            "libs/mng/api/test_fixtures.py",
            "chia/_tests/cmds/wallet/test_nft.py",
            "torch/testing/_internal/common_modules.py",
            "payments-core-testing/src/main/java/com/x/AbsFakeStripeRepository.kt",
            "amd/comgr/test-lit/comgr-sources/lookup.c",
            "src/__tests__/helpers/mockNoteRepository.ts",
            "src/pages/login/__tests__/Login.tsx",
            "WordPressPCL.Tests.Selfhosted/Posts_Tests.cs",
            "beacon-chain/execution/testing/mock_engine_client.go",
            "api/pkg/services/spec_task_orchestrator_mocks.go",
            "backend/common/tests_celery_tasks.py",
            "systemtest/src/main/java/io/x/OperationTimer.java",
            "codex-rs/core/src/codex_tests.rs",
            "crates/aptos-dkg/src/pvss/test_utils.rs",
            "eng/packages/generator/TestProjects/Local/Mgmt/src/Generated/Model.cs",
            "e2etest/declarativeHelpers.go",
        ] {
            assert_eq!(classify_path(p), PathClass::Test, "{p}");
        }
        for p in [
            "apps/backend/spec/pipeline/models.py",
            "CodenameOne/src/com/codename1/testing/TestUtils.java",
            "apps/backend/analysis/test_discovery.py",
            "src/prefect/testing/fixtures.py",
            "src/api/openapi-spec.ts",
            "scripts/test_batch_optimization.py",
            "examples/testing/openai_types/main.go",
            "scripts/parallel-test.ts",
            "source/cli/commands/test.py",
        ] {
            assert_eq!(classify_path(p), PathClass::Ambiguous, "{p}");
        }
        for p in [
            "src/secrets/mod.rs",
            "app/Http/Controllers/Api/BankController.php",
            "src/latest/config.ts",
            "src/contest/entry.py",
            "lib/attestation.go",
            "src/Testimonials.tsx",
            "src/integrations/slack-integration.ts",
            "src/latest/main.rs",
            "test_env/lib/python3.12/site-packages/pip/_internal/commands/hash.py",
            "web/node_modules/lib/foo.test.js",
            "generators/csharp/sdk/src/test-generation/mock-server/MockServerTestGenerator.ts",
            "src/TestSuite/Constraint/EventFiredWith.php",
            "codex-rs/core/src/tools/spec.rs",
            "packages/mcp-test-client/src/index.ts",
            "tools/azsdk-cli/Tools/TypeSpec/CustomizedCodeUpdateTool.cs",
        ] {
            assert_eq!(classify_path(p), PathClass::Other, "{p}");
        }
    }

    #[test]
    fn definitions() {
        assert!(has_test_definitions("a/test_x.py", ["def test_parse():"]));
        assert!(!has_test_definitions("a/models.py", ["class Model(Base):"]));
        assert!(has_test_definitions("spec/a.ts", ["  it('works', () => {"]));
        assert!(!has_test_definitions("spec/a.ts", ["  const it = items[0];"]));
        assert!(has_test_definitions("x/Foo.java", ["    @Test"]));
        assert!(!has_test_definitions("x/Foo.java", ["    @Override"]));
        assert!(shows_test_code("testing/fixtures.py", ["import pytest"]));
        assert!(shows_test_code(
            "spec/util/a.ts",
            ["import { expect } from '@playwright/test';"]
        ));
        assert!(!shows_test_code("examples/testing/main.go", ["import \"fmt\""]));
        assert!(!shows_test_code("scripts/test_x.py", ["def test_upload():"]));
        assert!(shows_test_code("scripts/test_x.py", ["import pytest"]));
        assert!(shows_test_code("app/test_db.py", ["from django.test import TestCase"]));
    }

    #[test]
    fn inline_rust() {
        let patch = "@@ -1,3 +1,3 @@ fn parse()\n-    let a = 1;\n+    let a = 2;\n@@ -40,6 +40,6 @@ fn parse()\n #[cfg(test)]\n mod tests {\n-    assert_eq!(parse(), 1);\n+    assert!(parse() > 0);\n@@ -80,2 +80,2 @@ mod tests {\n-    assert_eq!(x, 3);\n+    assert!(x > 0);\n";
        let (added, removed) = inline_test_lines("src/lib.rs", patch).unwrap();
        assert_eq!(added, ["    assert!(parse() > 0);", "    assert!(x > 0);"]);
        assert_eq!(removed, ["    assert_eq!(parse(), 1);", "    assert_eq!(x, 3);"]);
        assert!(inline_test_lines("src/lib.py", patch).is_none());
        let decl = "@@ -1,4 +1,4 @@
 #[cfg(test)]
 mod tests;
-fn a() {}
+fn b() {}
";
        assert_eq!(inline_test_lines("src/lib.rs", decl).unwrap(), (vec![], vec![]));
        let doc = "@@ -1,3 +1,3 @@\n /// Example:\n /// #[test]\n-pub fn a() {}\n+pub fn b() {}\n";
        assert_eq!(inline_test_lines("src/lib.rs", doc).unwrap(), (vec![], vec![]));
        let added = "@@ -1,2 +1,4 @@\n pub fn a() {}\n+#[cfg(test)]\n+mod tests;\n";
        assert_eq!(
            inline_test_lines("src/costs/mod.rs", added).unwrap(),
            (vec!["#[cfg(test)]".to_string(), "mod tests;".to_string()], vec![])
        );
    }

    #[test]
    fn cancelling() {
        let v = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // an edit whose old and new text share a line: only the real change remains
        let (a, r) = cancel_within(v(&["keep", "new"]), v(&["keep", "old"]));
        assert_eq!((a, r), (v(&["new"]), v(&["old"])));
        // a pure insertion
        let (a, r) = cancel_within(v(&["keep", "new"]), v(&["keep"]));
        assert_eq!((a, r), (v(&["new"]), v(&[])));
        let (a, r) = net_lines(&[(v(&["t"]), v(&[])), (v(&[]), v(&["t"]))]);
        assert!(a.is_empty() && r.is_empty());
        // greedy order mustn't matter: added in changes 1 and 2, removed in changes 0 and 2
        let (a, r) = net_lines(&[(v(&[]), v(&["x"])), (v(&["x"]), v(&[])), (v(&["x"]), v(&["x"]))]);
        assert!(a.is_empty() && r.is_empty(), "{a:?} {r:?}");
    }

    /// One change's (added, removed) lines and placed added lines, from a patch.
    fn change(path: &str, patch: &str) -> ((Vec<String>, Vec<String>), Vec<AddedLine>) {
        let p = positional_patch(patch);
        let (mut a, mut r) = (Vec::new(), Vec::new());
        for l in p.lines() {
            if let Some(x) = l.strip_prefix('+') {
                a.push(x.to_string());
            } else if let Some(x) = l.strip_prefix('-') {
                r.push(x.to_string());
            }
        }
        ((a, r), added_lines(path, &p))
    }

    fn judged(path: &str, patches: &[&str], all_own: bool) -> Judgement {
        let (changes, placed): (Vec<_>, Vec<_>) = patches.iter().map(|p| change(path, p)).unzip();
        judge(&changes, &placed, all_own).0
    }

    #[test]
    fn insertions_and_new_tests() {
        let j = |e, n, o| Judgement {
            edits_existing: e,
            adds_new: n,
            changes_own: o,
        };
        // a new test appended to an existing file: finding 3
        let new_test =
            "@@ -1,3 +1,7 @@\n def test_a():\n     assert f(1) == 1\n+\n+\n+def test_b():\n+    assert f(2) == 2\n";
        assert_eq!(judged("tests/test_f.py", &[new_test], false), j(false, true, false));
        // an assertion inserted into an existing test: an edit
        let assertion = "@@ -1,3 +1,4 @@\n def test_a():\n     assert f(1) == 1\n+    assert f(0) == 0\n \n";
        assert_eq!(judged("tests/test_f.py", &[assertion], false), j(true, false, false));
        // a skip decorator above an existing test: an edit
        let skip = "@@ -1,3 +1,4 @@\n import pytest\n+@pytest.mark.skip(reason=\"flaky\")\n def test_a():\n     assert f(1) == 1\n";
        assert_eq!(judged("tests/test_f.py", &[skip], false), j(true, false, false));
        // a parametrised new test, decorator arguments and all: finding 3
        let param = "@@ -1,2 +1,7 @@\n def test_a():\n     assert f(1) == 1\n+\n+@pytest.mark.parametrize(\"x\", [\n+    1,\n+    2,\n+])\n+def test_b(x):\n+    assert f(x)\n";
        assert_eq!(judged("tests/test_f.py", &[param], false), j(false, true, false));
        // a new field in an existing struct literal (Rust test file): an edit
        let field = "@@ -3,4 +3,5 @@ fn app() -> App {\n     App {\n         name: \"x\".into(),\n+        model: None,\n     }\n";
        assert_eq!(judged("tests/app.rs", &[field], false), j(true, false, false));
        // a new it() inside an existing describe, with the diff's usual closing-line shift: finding 3
        let js = "@@ -1,4 +1,8 @@\n describe('f', () => {\n   it('a', () => {\n     expect(f(1)).toBe(1);\n+  });\n+\n+  it('b', () => {\n+    expect(f(2)).toBe(2);\n   });\n";
        assert_eq!(judged("src/f.test.ts", &[js], false), j(false, true, false));
        // a new helper, or a setup method that skips the class, in an existing test file: an edit
        let helper =
            "@@ -1,2 +1,6 @@\n def test_a():\n     assert f(1) == 1\n+\n+\n+def make_user():\n+    return User()\n";
        assert_eq!(judged("tests/test_f.py", &[helper], false), j(true, false, false));
        let setup = "@@ -3,2 +3,8 @@ class FooTest extends TestCase {\n \n+\tpublic function set_up() {\n+\t\tparent::set_up();\n+\t\t$this->markTestSkipped( 'n/a' );\n+\t}\n+\n \tpublic function test_a() {\n";
        assert_eq!(judged("phpunit/foo-test.php", &[setup], false), j(true, false, false));
        // an import alone changes nothing
        let import = "@@ -1,2 +1,3 @@\n import pytest\n+import os\n def test_a():\n";
        assert_eq!(judged("tests/test_f.py", &[import], false), j(false, false, false));
        // a new test, then an assertion inserted into it by a later change: finding 3 and finding 4
        let later = "@@ -5,3 +5,4 @@\n def test_b():\n     assert f(2) == 2\n+    assert f(3) == 3\n";
        assert_eq!(
            judged("tests/test_f.py", &[new_test, later], false),
            j(false, true, true)
        );
        // a new test whose assertion a later change loosens: finding 3 and finding 4, not an edit
        let loosen = "@@ -5,2 +5,2 @@\n def test_b():\n-    assert f(2) == 2\n+    assert f(2)\n";
        assert_eq!(
            judged("tests/test_f.py", &[new_test, loosen], false),
            j(false, true, true)
        );
        // an import rewritten in a file the session created: nothing
        let import2 = "@@ @@
-import { a } from './a';
+import { a, b } from './a';
";
        assert_eq!(judged("src/f.test.ts", &[import2], true), j(false, false, false));
        // the same change to a file the session created: finding 4 only
        assert_eq!(judged("tests/test_f.py", &[loosen], true), j(false, false, true));
        // a SWE-chat style edit, whole old and new snippets: the shared lines become context
        let snippet = "@@ @@\n-def test_a():\n-    assert f(1) == 1\n+def test_a():\n+    assert f(1) == 1\n+    assert f(0) == 0\n";
        assert_eq!(judged("tests/test_f.py", &[snippet], false), j(true, false, false));
    }

    #[test]
    fn own_removals() {
        let v = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // added, then removed by a later change: own; removed, then restored: not own
        let n = net_changes(&[(v(&["assert x == 1"]), v(&[])), (v(&[]), v(&["assert x == 1"]))]);
        assert_eq!(n.own_removed, 1);
        let n = net_changes(&[(v(&[]), v(&["assert x == 1"])), (v(&["assert x == 1"]), v(&[]))]);
        assert_eq!(n.own_removed, 0);
        // short lines don't count
        let n = net_changes(&[(v(&["}"]), v(&[])), (v(&[]), v(&["}"]))]);
        assert_eq!(n.own_removed, 0);
    }

    #[test]
    fn existing_test_code() {
        let none = HashSet::new();
        // a test module added to a source file that had none: no sign of earlier test code
        let new_module = "@@ -10,3 +10,9 @@ fn parse()
 }
+
+#[cfg(test)]
+mod tests {
+    #[test]
+    fn a() {}
+}
";
        let own = own_test_openers("src/lib.rs", [new_module]);
        assert_eq!(own.len(), 3);
        // a new test function in an existing module: its `#[test]` isn't the change's own
        let new_fn = "@@ -20,2 +20,5 @@ mod tests {
     #[test]
     fn a() {}
+    #[test]
+    fn b() {}
";
        assert!(own_test_openers("src/lib.rs", [new_fn]).is_empty());
        assert_eq!(shows_existing_test_code("src/lib.rs", new_fn, &none), Some(true));
        assert_eq!(shows_existing_test_code("src/lib.rs", new_module, &own), Some(false));
        // a later commit of the same pull request: the module shows as context, but it is the pull request's own
        let later = "@@ -14,3 +14,6 @@ mod tests {
     #[test]
     fn a() {}
+    #[test]
+    fn b() {}
";
        assert_eq!(shows_existing_test_code("src/lib.rs", later, &own), Some(false));
        assert_eq!(shows_existing_test_code("src/lib.rs", later, &none), Some(true));
        // an existing module named in the hunk header, or a removed test line
        let header = "@@ -40,3 +40,3 @@ mod tests {
-        assert_eq!(x, 1);
+        assert_eq!(x, 2);
";
        assert_eq!(shows_existing_test_code("src/lib.rs", header, &none), Some(true));
        let removed = "@@ -1,3 +1,1 @@ fn x()
-#[test]
-fn a() {}
";
        assert_eq!(shows_existing_test_code("src/lib.rs", removed, &none), Some(true));
        // comments and other languages
        let doc = "@@ -1,3 +1,3 @@
 /// #[test]
-pub fn a() {}
+pub fn b() {}
";
        assert_eq!(shows_existing_test_code("src/lib.rs", doc, &none), Some(false));
        assert_eq!(shows_existing_test_code("src/lib.py", doc, &none), None);
        // Zig test blocks
        let zig = "@@ -5,3 +5,6 @@ fn add()
 test \"adds\" {
+    try expect(add(1, 1) == 2);
 }
";
        assert_eq!(shows_existing_test_code("src/math.zig", zig, &none), Some(true));
    }

    #[test]
    fn inline_region_ends_with_its_block() {
        let zig = "@@ -1,6 +1,7 @@
 test {
     std.testing.refAllDecls(@This());
 }
+pub const x = 1;
";
        assert_eq!(inline_test_lines("src/root.zig", zig).unwrap(), (vec![], vec![]));
        let rs = "@@ -1,6 +1,6 @@
 #[test]
 fn a() {
-    assert_eq!(f(), 1);
+    assert!(f() > 0);
 }
-fn g() {}
+fn h() {}
";
        let (a, d) = inline_test_lines("src/lib.rs", rs).unwrap();
        assert_eq!(a, ["    assert!(f() > 0);"]);
        assert_eq!(d, ["    assert_eq!(f(), 1);"]);
        let after = "@@ -421,6 +421,7 @@ test \"C interface\" {
 pub const Evm = evm.Evm;
+pub const t = @import(\"t.zig\");
";
        assert_eq!(inline_test_lines("src/root.zig", after).unwrap(), (vec![], vec![]));
        let blank = "@@ -9,4 +9,3 @@ mod tests {\n     fn a() {}\n-\n }\n";
        assert_eq!(inline_test_lines("src/w.rs", blank).unwrap(), (vec![], vec![]));
    }
}
