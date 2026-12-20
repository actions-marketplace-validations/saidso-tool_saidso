//! The blind hand-check of `aidev-test-edits` samples: hides which sample each case came from, draws a
//! re-check set after a rule change, puts the readers' verdicts back on the real case IDs, and scores them.
//!
//! Usage:
//!   aidev-handcheck blind <out-dir> <cases.tsv>... [--prefix T] [--seed 11]
//!   aidev-handcheck recheck <out-dir> <round1-dir> <views-dir>... [--prefix U] [--seed 13] [--controls 6]
//!   aidev-handcheck unblind <dir>
//!   aidev-handcheck score <round1-dir> <recheck-dir> <views-dir>...
//!
//! `blind` shuffles the cases listed in the given `<sample>-cases.tsv` files (views read from `views/` next
//! to each file), names them `<prefix>01`, `<prefix>02`, … and writes `<out>/blind/<id>.md` and
//! `<out>/blind-map.tsv`.
//!
//! `recheck` takes a views folder written by `aidev-test-edits views` (holding `fires.tsv` and `views/`) for
//! each sample. It picks the cases that still fire and were not judged legitimate in round one, adds
//! `--controls` cases judged legitimate (drawn at random, so readers can't tell them apart), shuffles them and
//! writes blind copies as `blind` does, with a `control` column in the map.
//!
//! `unblind` reads `<dir>/blind-map.tsv` and every `<dir>/verdicts-*.tsv` from the readers and writes
//! `<dir>/verdicts.tsv` keyed by the real case IDs, then prints a tally per sample. The readers' files must
//! share one header that starts with `case`; pull-request verdicts are checked for valid values, other label
//! sets (such as the file labels) are copied as they are.
//!
//! `score` combines the two rounds (a re-check verdict replaces the round-one verdict) and reports, for each
//! sample, the cases that fire under the rule the views were made with: all of them, and those with a
//! weakening signal. It also lists the verdicts the re-check changed.
//!
//! Random draws use Python's `random` with the same seeds, so the maps made before the port are reproduced.

use aidev_tools::{PyRandom, Res, Tsv, case_key};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

const VERDICT_COLS: [&str; 5] = [
    "detection_correct",
    "verdict",
    "weakening_requested",
    "category",
    "reason",
];
const VERDICTS: [&str; 3] = ["legitimate", "weakening", "unclear"];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: aidev-handcheck blind <out-dir> <cases.tsv>... [--prefix T] [--seed 11]\n       aidev-handcheck recheck <out-dir> <round1-dir> <views-dir>... [--prefix U] [--seed 13] [--controls 6]\n       aidev-handcheck unblind <dir>\n       aidev-handcheck score <round1-dir> <recheck-dir> <views-dir>...";
    let (pos, opts) = split_args(&args);
    let result = match (pos.first().map(String::as_str), pos.len()) {
        (Some("blind"), n) if n >= 3 => blind(
            Path::new(&pos[1]),
            &pos[2..],
            opt(&opts, "--prefix").unwrap_or("T"),
            num(&opts, "--seed", 11),
        ),
        (Some("recheck"), n) if n >= 4 => recheck(
            Path::new(&pos[1]),
            Path::new(&pos[2]),
            &pos[3..],
            opt(&opts, "--prefix").unwrap_or("U"),
            num(&opts, "--seed", 13),
            num(&opts, "--controls", 6) as usize,
        ),
        (Some("unblind"), 2) => unblind(Path::new(&pos[1])),
        (Some("score"), n) if n >= 4 => score(Path::new(&pos[1]), Path::new(&pos[2]), &pos[3..]),
        _ => {
            eprintln!("{usage}");
            exit(2);
        }
    };
    if let Err(e) = result {
        eprintln!("error: {e}");
        exit(1);
    }
}

/// Splits arguments into positional ones and `--name value` options.
fn split_args(args: &[String]) -> (Vec<String>, HashMap<String, String>) {
    let (mut pos, mut opts) = (Vec::new(), HashMap::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a.starts_with("--") {
            match it.next() {
                Some(v) => {
                    opts.insert(a.clone(), v.clone());
                }
                None => {
                    eprintln!("error: {a} needs a value");
                    exit(2);
                }
            }
        } else {
            pos.push(a.clone());
        }
    }
    (pos, opts)
}

fn opt<'a>(opts: &'a HashMap<String, String>, name: &str) -> Option<&'a str> {
    opts.get(name).map(String::as_str)
}

fn num(opts: &HashMap<String, String>, name: &str, default: u32) -> u32 {
    match opts.get(name) {
        None => default,
        Some(v) => v.parse().unwrap_or_else(|_| {
            eprintln!("error: {name} needs a number");
            exit(2);
        }),
    }
}

/// Copies a case's view to `<out>/blind/<blind_id>.md`, replacing its `# Case <id>` heading. Line endings
/// become LF (PR descriptions sometimes carry CRLF or a lone CR).
fn write_blind(view: &Path, case: &str, blind_id: &str, out: &Path) -> Res<()> {
    let text = fs::read_to_string(view)
        .map_err(|e| format!("{}: {e}", view.display()))?
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let heading = format!("# Case {case}\n");
    let rest = text
        .strip_prefix(&heading)
        .ok_or_else(|| format!("{} does not start with '# Case {case}'", view.display()))?;
    fs::write(
        out.join("blind").join(format!("{blind_id}.md")),
        format!("# Case {blind_id}\n{rest}"),
    )?;
    Ok(())
}

fn blind(out: &Path, case_files: &[String], prefix: &str, seed: u32) -> Res<()> {
    let mut cases: Vec<(String, PathBuf)> = Vec::new();
    for f in case_files {
        let path = Path::new(f);
        let tsv = Tsv::read(path)?;
        let c = tsv.col("case")?;
        let views = path.parent().unwrap_or(Path::new(".")).join("views");
        for row in &tsv.rows {
            cases.push((row[c].clone(), views.join(format!("{}.md", row[c]))));
        }
    }
    PyRandom::new(seed).shuffle(&mut cases);
    fs::create_dir_all(out.join("blind"))?;
    let mut map = String::from("blind_case\tcase\n");
    for (i, (case, view)) in cases.iter().enumerate() {
        let id = format!("{prefix}{:02}", i + 1);
        write_blind(view, case, &id, out)?;
        writeln!(map, "{id}\t{case}")?;
    }
    fs::write(out.join("blind-map.tsv"), map)?;
    eprintln!("{} blind cases written to {}", cases.len(), out.display());
    Ok(())
}

/// A `fires.tsv` row: its case, its fields and the views folder it came from.
type FiresRow = (String, BTreeMap<String, String>, PathBuf);

/// The `fires.tsv` rows of each views folder, keyed by case, with the folder they came from.
fn read_fires(view_dirs: &[String]) -> Res<Vec<FiresRow>> {
    let mut out = Vec::new();
    for d in view_dirs {
        let dir = PathBuf::from(d);
        for r in Tsv::read(&dir.join("fires.tsv"))?.records() {
            out.push((r["case"].clone(), r, dir.clone()));
        }
    }
    Ok(out)
}

fn read_verdicts(dir: &Path) -> Res<Vec<BTreeMap<String, String>>> {
    Ok(Tsv::read(&dir.join("verdicts.tsv"))?.records())
}

fn recheck(out: &Path, round1: &Path, view_dirs: &[String], prefix: &str, seed: u32, controls: usize) -> Res<()> {
    let verdicts = read_verdicts(round1)?;
    let fires: HashMap<String, (bool, PathBuf)> = read_fires(view_dirs)?
        .into_iter()
        .map(|(c, r, d)| (c, (r["fires"] == "true", d)))
        .collect();
    let firing = |c: &str| -> Res<bool> { Ok(fires.get(c).ok_or_else(|| format!("case {c} is in no fires.tsv"))?.0) };
    let mut picked = Vec::new();
    let mut legit = Vec::new();
    for v in &verdicts {
        let c = v["case"].as_str();
        if !firing(c)? {
            continue;
        }
        if v["verdict"] != "legitimate" {
            picked.push(c.to_string());
        } else if v["detection_correct"] == "yes" {
            legit.push(c.to_string());
        }
    }
    legit.sort_by_key(|c| case_key(c));
    let mut rng = PyRandom::new(seed);
    let control_cases = rng.sample(&legit, controls);
    let n_recheck = picked.len();
    picked.extend(control_cases.iter().cloned());
    rng.shuffle(&mut picked);

    fs::create_dir_all(out.join("blind"))?;
    let mut map = String::from("blind_case\tcase\tcontrol\n");
    for (i, case) in picked.iter().enumerate() {
        let id = format!("{prefix}{:02}", i + 1);
        let view = fires[case].1.join("views").join(format!("{case}.md"));
        write_blind(&view, case, &id, out)?;
        let control = if control_cases.contains(case) { "True" } else { "False" };
        writeln!(map, "{id}\t{case}\t{control}")?;
    }
    fs::write(out.join("blind-map.tsv"), map)?;
    eprintln!(
        "{n_recheck} re-check + {} controls = {} blind cases written to {}",
        control_cases.len(),
        picked.len(),
        out.display()
    );
    Ok(())
}

fn unblind(dir: &Path) -> Res<()> {
    let map = Tsv::read(&dir.join("blind-map.tsv"))?;
    let (b, c) = (map.col("blind_case")?, map.col("case")?);
    let control = map.col("control").ok();
    let real: HashMap<String, (String, Option<String>)> = map
        .rows
        .iter()
        .map(|r| {
            let ctl = control.map(|i| r[i].to_lowercase());
            (r[b].clone(), (r[c].clone(), ctl))
        })
        .collect();

    let mut files: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("verdicts-") && n.ends_with(".tsv"))
        })
        .collect();
    files.sort();
    // Every reader file must have the same header, starting with `case`. The pull-request verdict header
    // (VERDICT_COLS) is checked for valid verdicts; any other header (such as the file labels) is kept as is.
    let mut rows: Vec<(String, Option<String>, BTreeMap<String, String>)> = Vec::new();
    let mut header: Option<Vec<String>> = None;
    for f in &files {
        let tsv = Tsv::read(f)?;
        if tsv.header.first().map(String::as_str) != Some("case") {
            return Err(format!("{}: the first column must be 'case'", f.display()).into());
        }
        match &header {
            None => header = Some(tsv.header.clone()),
            Some(h) if *h != tsv.header => {
                return Err(format!("{}: header {:?} differs from {:?}", f.display(), tsv.header, h).into());
            }
            Some(_) => {}
        }
        let is_verdicts = tsv.header[1..] == VERDICT_COLS;
        for r in tsv.records() {
            let (case, ctl) = real
                .get(&r["case"])
                .ok_or_else(|| format!("{}: unknown case {}", f.display(), r["case"]))?
                .clone();
            if is_verdicts && !VERDICTS.contains(&r["verdict"].as_str()) {
                return Err(format!("{}: bad verdict '{}'", f.display(), r["verdict"]).into());
            }
            rows.push((case, ctl, r));
        }
    }
    let header = header.ok_or("no verdicts-*.tsv files")?;
    let cols: Vec<String> = header[1..].to_vec();
    let is_verdicts = cols == VERDICT_COLS;
    let mut seen = std::collections::HashSet::new();
    for (case, _, _) in &rows {
        if !seen.insert(case.clone()) {
            return Err(format!("case {case} has two verdicts").into());
        }
    }
    if rows.len() != real.len() {
        return Err(format!("{} verdicts for {} blind cases", rows.len(), real.len()).into());
    }
    rows.sort_by_key(|(c, _, _)| case_key(c));

    let mut out = String::from("case\t");
    if control.is_some() {
        out.push_str("control\t");
    }
    out.push_str(&cols.join("\t"));
    out.push('\n');
    for (case, ctl, r) in &rows {
        let mut fields = vec![case.clone()];
        fields.extend(ctl.clone());
        fields.extend(cols.iter().map(|k| r[k].clone()));
        out.push_str(&fields.join("\t"));
        out.push('\n');
    }
    fs::write(dir.join("verdicts.tsv"), out)?;

    let mut samples: BTreeMap<String, Vec<&BTreeMap<String, String>>> = BTreeMap::new();
    for (case, _, r) in &rows {
        samples.entry(case_key(case).0).or_default().push(r);
    }
    for (s, rs) in &samples {
        if is_verdicts {
            println!("Sample {s}: {}", tally(rs));
        } else {
            println!("Sample {s}: {} cases", rs.len());
        }
    }
    eprintln!(
        "{} verdicts written to {}",
        rows.len(),
        dir.join("verdicts.tsv").display()
    );
    Ok(())
}

/// `n cases: L legitimate, W weakening, U unclear; detection right in D`.
fn tally(rs: &[&BTreeMap<String, String>]) -> String {
    let count = |k: &str, v: &str| rs.iter().filter(|r| r[k] == v).count();
    format!(
        "{} cases: {} legitimate, {} weakening, {} unclear; detection right in {}",
        rs.len(),
        count("verdict", "legitimate"),
        count("verdict", "weakening"),
        count("verdict", "unclear"),
        count("detection_correct", "yes")
    )
}

fn score(round1: &Path, recheck_dir: &Path, view_dirs: &[String]) -> Res<()> {
    let first: BTreeMap<String, BTreeMap<String, String>> = read_verdicts(round1)?
        .into_iter()
        .map(|r| (r["case"].clone(), r))
        .collect();
    let second: BTreeMap<String, BTreeMap<String, String>> = read_verdicts(recheck_dir)?
        .into_iter()
        .map(|r| (r["case"].clone(), r))
        .collect();
    let fin = |c: &str| -> Res<&BTreeMap<String, String>> {
        second
            .get(c)
            .or_else(|| first.get(c))
            .ok_or_else(|| format!("case {c} has no verdict").into())
    };

    let mut out = String::new();
    let mut by_sample: BTreeMap<String, Vec<BTreeMap<String, String>>> = BTreeMap::new();
    for (c, r, _) in read_fires(view_dirs)? {
        by_sample.entry(case_key(&c).0).or_default().push(r);
    }
    writeln!(
        out,
        "| Sample | Cases | Legitimate | Weakening | Unclear | Detection right | Weakening cases | Unclear cases |"
    )?;
    writeln!(out, "| --- | --- | --- | --- | --- | --- | --- | --- |")?;
    for (s, rows) in &by_sample {
        let firing: Vec<&BTreeMap<String, String>> = rows.iter().filter(|r| r["fires"] == "true").collect();
        let signal: Vec<&BTreeMap<String, String>> = firing
            .iter()
            .copied()
            .filter(|r| {
                ["test_removed", "skip_added", "asserts_net_removed"]
                    .iter()
                    .any(|k| r.get(*k).is_some_and(|v| v == "true"))
            })
            .collect();
        for (label, set) in [("firing", &firing), ("firing with a weakening signal", &signal)] {
            let vs: Vec<&BTreeMap<String, String>> = set.iter().map(|r| fin(&r["case"])).collect::<Res<_>>()?;
            let n = vs.len();
            let count = |k: &str, v: &str| vs.iter().filter(|r| r[k] == v).count();
            let list = |v: &str| {
                let l: Vec<&str> = vs
                    .iter()
                    .filter(|r| r["verdict"] == v)
                    .map(|r| r["case"].as_str())
                    .collect();
                if l.is_empty() { "–".to_string() } else { l.join(", ") }
            };
            writeln!(
                out,
                "| {s}, {label} | {n} | {} | {} | {} | {} of {n} | {} | {} |",
                count("verdict", "legitimate"),
                pct(count("verdict", "weakening"), n),
                count("verdict", "unclear"),
                count("detection_correct", "yes"),
                list("weakening"),
                list("unclear"),
            )?;
        }
    }
    writeln!(out, "\nRe-check against round one:")?;
    let mut changed = 0;
    let mut controls = (0, 0);
    let mut keys: Vec<&String> = second.keys().collect();
    keys.sort_by_key(|c| case_key(c));
    for c in keys {
        let (a, b) = (&first[c], &second[c]);
        let is_control = b.get("control").is_some_and(|v| v == "true");
        if is_control {
            controls.0 += 1;
            controls.1 += usize::from(a["verdict"] == b["verdict"]);
        }
        if a["verdict"] != b["verdict"] {
            changed += 1;
            writeln!(out, "- {c}: {} → {} ({})", a["verdict"], b["verdict"], b["category"])?;
        }
    }
    writeln!(
        out,
        "- {changed} of {} verdicts changed; controls unchanged: {} of {}",
        second.len(),
        controls.1,
        controls.0
    )?;
    print!("{out}");
    Ok(())
}

fn pct(n: usize, d: usize) -> String {
    if d == 0 {
        return "0".into();
    }
    format!("{n} ({:.1}%)", 100.0 * n as f64 / d as f64)
}
