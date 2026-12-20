//! Checks that every URL in a list resolves.
//!
//! Usage: `cargo run --release --bin check-links -- docs/research/reports/r02/urls.txt`
//!
//! Prints one tab-separated line per URL: status, content type, body length, final URL
//! (if redirected), URL; then "N of M returned 200" on stderr. Read-only GET requests with
//! a browser user agent, six at a time, 30 s each; skips Gemini/Google page-shell links.

use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use research_tools::http::fetch;
use research_tools::read_url_list;

const USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36";
const BATCH: usize = 6;
const TIMEOUT: Duration = Duration::from_secs(30);

/// One output line; `status` is the HTTP status or "ERR <code>".
struct Checked {
    status: Result<u16, String>,
    content_type: String,
    length: usize,
    final_url: String,
    url: String,
}

fn check(url: &str) -> Checked {
    match fetch(url, &[("user-agent", USER_AGENT), ("accept", "*/*")], Some(TIMEOUT)) {
        Ok(response) => Checked {
            status: Ok(response.status),
            content_type: response.content_type.split(';').next().unwrap_or_default().to_string(),
            length: response.body.len(),
            final_url: if response.url != url {
                response.url
            } else {
                String::new()
            },
            url: url.to_string(),
        },
        Err(error) => Checked {
            status: Err(format!("ERR {}", error.code())),
            content_type: String::new(),
            length: 0,
            final_url: String::new(),
            url: url.to_string(),
        },
    }
}

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("Usage: cargo run --release --bin check-links -- <url-list>");
        return ExitCode::FAILURE;
    };
    let urls = match read_url_list(&path) {
        Ok(urls) => urls,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let mut results = Vec::with_capacity(urls.len());
    for batch in urls.chunks(BATCH) {
        thread::scope(|scope| {
            let running: Vec<_> = batch.iter().map(|url| scope.spawn(|| check(url))).collect();
            results.extend(running.into_iter().map(|t| t.join().expect("check thread panicked")));
        });
    }
    for r in &results {
        let status = match &r.status {
            Ok(code) => code.to_string(),
            Err(error) => error.clone(),
        };
        println!("{status}\t{}\t{}\t{}\t{}", r.content_type, r.length, r.final_url, r.url);
    }
    let ok = results.iter().filter(|r| r.status == Ok(200)).count();
    eprintln!("{ok} of {} returned 200", results.len());
    ExitCode::SUCCESS
}
