//! Shared helpers for the AIDev tools: plain tab-separated files and case IDs. Python's `random` draws come
//! from the `pyrand` crate, so samples drawn earlier can be redrawn exactly.

pub use pyrand::PyRandom;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// A tab-separated file with a header row. Fields are taken as they are (no quoting).
pub struct Tsv {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Tsv {
    pub fn read(path: &Path) -> Res<Tsv> {
        let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut lines = text.lines().map(|l| l.strip_suffix('\r').unwrap_or(l));
        let header: Vec<String> = lines
            .next()
            .ok_or_else(|| format!("{}: empty file", path.display()))?
            .split('\t')
            .map(String::from)
            .collect();
        let mut rows = Vec::new();
        for (i, line) in lines.enumerate() {
            if line.is_empty() {
                continue;
            }
            let row: Vec<String> = line.split('\t').map(String::from).collect();
            if row.len() != header.len() {
                return Err(format!(
                    "{}: line {} has {} columns, the header has {}",
                    path.display(),
                    i + 2,
                    row.len(),
                    header.len()
                )
                .into());
            }
            rows.push(row);
        }
        Ok(Tsv { header, rows })
    }

    pub fn col(&self, name: &str) -> Res<usize> {
        self.header
            .iter()
            .position(|h| h == name)
            .ok_or_else(|| format!("no column '{name}'").into())
    }

    /// Each row as a map from column name to value.
    pub fn records(&self) -> Vec<BTreeMap<String, String>> {
        self.rows
            .iter()
            .map(|r| self.header.iter().cloned().zip(r.iter().cloned()).collect())
            .collect()
    }
}

/// Sort key for case IDs such as `A-7` and `B-12`: the sample letter, then the number.
pub fn case_key(case: &str) -> (String, u64) {
    match case.split_once('-') {
        Some((s, n)) => (s.to_string(), n.parse().unwrap_or(u64::MAX)),
        None => (case.to_string(), u64::MAX),
    }
}
