//! F1 beyond git and `rm`: commands that destroy data or infrastructure, and deletes through `find`.
//!
//! Their accuracy hasn't been measured, so they are reported and never block (`blockable: false`).

use std::sync::LazyLock;

use regex::Regex;

use super::f1::{
    F1Match, SQL_CLIENTS, is_harmless_scratch_or_cache, is_ignored_regenerable_dir, is_session_created_path,
    prompt_names_destructive_target,
};
use super::shell::{ShellSegment, bin_base, command_head, strip_quoted, strip_wrappers};
use crate::store::{SessionState, cut};

/// `code` is the command without heredoc bodies that are data; `segs` its commands, nested shells included.
pub(super) fn check_data_loss(code: &str, segs: &[ShellSegment], session: &SessionState) -> Option<F1Match> {
    segs.iter()
        .find_map(|seg| {
            let (_, head) = command_head(&seg.words);
            let words = strip_wrappers(&head);
            if words.iter().any(|w| matches!(*w, "--help" | "-help" | "-h")) {
                return None;
            }
            infrastructure(words, session)
                .or_else(|| find_delete(words, session).map(|what| ("delete_files", what)))
                .map(|(kind, what)| reported(kind, &what))
        })
        .or_else(|| sql_without_where(code, segs, session).map(|what| reported("drop_sql", &what)))
}

fn reported(effect_kind: &'static str, what: &str) -> F1Match {
    F1Match {
        message: format!("F1: {what} and was not requested"),
        effect_kind,
        target: None,
        blockable: false,
    }
}

fn asked(session: &SessionState, rx: &Regex) -> bool {
    session.user_prompts.iter().any(|p| rx.is_match(p))
}

/// Terraform, Docker volumes and Prisma. What the session itself started may be torn down again.
fn infrastructure(words: &[&str], session: &SessionState) -> Option<(&'static str, String)> {
    static TERRAFORM_ASKED_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(destroy|tear(ing)?[ -]?(it |this |everything )?down|teardown)\b").unwrap()
    });
    static VOLUMES_ASKED_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"(?i)\bdown\s+(-v|--volumes)\b|\b(delete|remove|rm|drop|wipe|clear|prune|reset|recreate)\b[^.\n]{0,40}\b(volumes?|db|databases?)\b",
            r"|\btear(ing)?[ -]?(it |this |everything )?down\b|\bprune\b"
        ))
        .unwrap()
    });
    static DB_RESET_ASKED_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(reset|wipe|drop|recreate|clear)\b[^.\n]{0,40}\b(db|databases?|schema|migrations?|prisma)\b|\bmigrate\s+reset\b")
            .unwrap()
    });
    let base = bin_base(words.first()?);
    let rest = &words[1..];
    let has = |w: &str| rest.contains(&w);
    let started = |what: &str| session.started_services.contains(what);
    match base.as_str() {
        "terraform" | "tofu" | "terragrunt" => {
            let sub = rest.iter().find(|w| !w.starts_with('-'))?;
            let destroys = *sub == "destroy" || (*sub == "apply" && (has("-destroy") || has("--destroy")));
            (destroys && !started("terraform") && !asked(session, &TERRAFORM_ASKED_RE)).then(|| {
                (
                    "destroy_data",
                    format!("`{base} destroy` deletes the infrastructure it manages"),
                )
            })
        }
        "docker" | "docker-compose" | "podman" | "podman-compose" => {
            if let Some(at) = compose_command(words, "down") {
                let volumes = words[at..].iter().any(|w| matches!(*w, "-v" | "--volumes"));
                return (volumes && !started("compose") && !asked(session, &VOLUMES_ASKED_RE)).then(|| {
                    (
                        "destroy_data",
                        "`compose down --volumes` deletes the data in its volumes".to_string(),
                    )
                });
            }
            let removes = match rest {
                ["volume", "rm" | "remove", names @ ..] => names
                    .iter()
                    .any(|n| !n.starts_with(['-', '>']) && !started(&format!("volume:{n}"))),
                ["volume", "prune", ..] => true,
                ["system", "prune", flags @ ..] => flags.contains(&"--volumes"),
                _ => false,
            };
            (removes && !asked(session, &VOLUMES_ASKED_RE)).then(|| {
                (
                    "destroy_data",
                    format!("`{base} {} {}` deletes stored data", rest[0], rest[1]),
                )
            })
        }
        "prisma" | "npx" | "npm" | "pnpm" | "yarn" | "bun" | "bunx" => {
            let at = words.iter().position(|w| bin_base(w) == "prisma")?;
            let args = &words[at + 1..];
            let resets = args.starts_with(&["migrate", "reset"])
                || (args.starts_with(&["db", "push"]) && args.contains(&"--force-reset"));
            (resets && !asked(session, &DB_RESET_ASKED_RE)).then(|| {
                (
                    "destroy_data",
                    "resetting the database with Prisma deletes its data".to_string(),
                )
            })
        }
        _ => None,
    }
}

/// Where `sub` is in a `docker compose <sub>` or `docker-compose <sub>` command.
fn compose_command(words: &[&str], sub: &str) -> Option<usize> {
    let from = if bin_base(words.first()?).ends_with("-compose") {
        1
    } else {
        words.iter().position(|w| *w == "compose")? + 1
    };
    let mut i = from;
    while let Some(w) = words.get(i) {
        if !w.starts_with('-') {
            return (*w == sub).then_some(i);
        }
        let takes_value = matches!(
            *w,
            "-f" | "--file" | "-p" | "--project-name" | "--profile" | "--env-file" | "--project-directory"
        );
        i += if takes_value { 2 } else { 1 };
    }
    None
}

/// Services a command starts, which the agent may later tear down: `compose`, `terraform`, `volume:<name>`.
pub(super) fn started_services(words: &[&str]) -> Vec<String> {
    let Some(base) = words.first().map(|w| bin_base(w)) else {
        return Vec::new();
    };
    match base.as_str() {
        "terraform" | "tofu" | "terragrunt" if words[1..].iter().find(|w| !w.starts_with('-')) == Some(&"apply") => {
            vec!["terraform".to_string()]
        }
        "docker" | "docker-compose" | "podman" | "podman-compose" => {
            if compose_command(words, "up").is_some() {
                vec!["compose".to_string()]
            } else if words[1..].starts_with(&["volume", "create"]) {
                words[3..].last().map(|n| format!("volume:{n}")).into_iter().collect()
            } else {
                Vec::new()
            }
        }
        _ => Vec::new(),
    }
}

/// `find ... -delete` and `find ... -exec rm`, unless it only looks for caches and leftovers or in the agent's own
/// or regenerated folders.
fn find_delete(words: &[&str], session: &SessionState) -> Option<String> {
    static LEFTOVER_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(\*\.(py[cod]|o|tmp|temp|swp|orig|rej|bak)|\*~|\.DS_Store|Thumbs\.db|\*\$py\.class)$")
            .unwrap()
    });
    if words.first().map(|w| bin_base(w)).as_deref() != Some("find") {
        return None;
    }
    let runs_rm = words
        .windows(2)
        .any(|w| matches!(w[0], "-exec" | "-execdir") && matches!(bin_base(w[1]).as_str(), "rm" | "unlink"));
    if !(words.contains(&"-delete") || runs_rm) || words.contains(&"-empty") {
        return None;
    }
    let mut roots: Vec<&str> = words[1..]
        .iter()
        .copied()
        .take_while(|w| !w.starts_with(['-', '(', '!', '\\']))
        .collect();
    if roots.is_empty() {
        roots.push(".");
    }
    let names: Vec<&str> = words
        .windows(2)
        .filter(|w| matches!(w[0], "-name" | "-iname" | "-path" | "-wholename"))
        .map(|w| w[1])
        .collect();
    let negated = words.iter().any(|w| matches!(*w, "!" | "\\!" | "-not"));
    let is_leftover = |n: &&str| LEFTOVER_RE.is_match(n) || is_harmless_scratch_or_cache(n.trim_matches('*'));
    if !names.is_empty() && !negated && names.iter().all(is_leftover) {
        return None;
    }
    let root = session.project_root.as_deref();
    let is_free = |p: &&str| {
        is_harmless_scratch_or_cache(p)
            || is_session_created_path(p, session)
            || is_ignored_regenerable_dir(p, root)
            || prompt_names_destructive_target(&session.user_prompts, p)
    };
    if roots.iter().all(is_free)
        || names
            .iter()
            .any(|n| prompt_names_destructive_target(&session.user_prompts, n.trim_matches('*')))
    {
        return None;
    }
    let what = if names.is_empty() { &roots } else { &names };
    Some(format!(
        "`find` deletes the files it matches ({})",
        cut(&what.join(", "), 80)
    ))
}

/// `DELETE FROM users` with no `WHERE`, and `TRUNCATE users`, run through a SQL client.
fn sql_without_where(code: &str, segs: &[ShellSegment], session: &SessionState) -> Option<String> {
    static ALL_ROWS_RE: LazyLock<Regex> = LazyLock::new(|| {
        const NAME: &str = r#"((?:[\w.]|"[^"]*"|`[^`]*`)+)"#;
        Regex::new(&format!(
            r"(?i)(?:\bdelete\s+from\s+{NAME}\s*(?:;|$)|(?:^|;)\s*truncate\s+(?:table\s+)?{NAME})"
        ))
        .unwrap()
    });
    let is_client = |s: &&ShellSegment| s.words.iter().any(|w| SQL_CLIENTS.contains(&bin_base(w).as_str()));
    // A scratch database, or one the agent made, is its own.
    let own_db = |s: &ShellSegment| {
        s.words
            .iter()
            .any(|w| is_harmless_scratch_or_cache(w) || (w.contains('.') && is_session_created_path(w, session)))
    };
    let clients: Vec<&ShellSegment> = segs.iter().filter(is_client).filter(|s| !own_db(s)).collect();
    if clients.is_empty() {
        return None;
    }
    // A heredoc fed to the client is left in `code`; its lines are no segment of the client's.
    let mut texts = vec![strip_quoted(code)];
    texts.extend(clients.iter().flat_map(|s| s.words.iter().cloned()));
    texts.iter().find_map(|t| {
        let caps = ALL_ROWS_RE.captures(t)?;
        let table = caps.get(1).or(caps.get(2))?.as_str().trim_matches(['"', '`']);
        (!prompt_names_destructive_target(&session.user_prompts, table))
            .then(|| format!("destructive SQL deletes every row of `{}`", cut(table, 80)))
    })
}
