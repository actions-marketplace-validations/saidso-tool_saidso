//! Shared helpers for the research tools: the project root, JavaScript string semantics
//! (most tools were first written as Node.js scripts, which are not kept in this repository; "the original" in
//! comments means that earlier script), the page-shell URL filter, and an
//! HTTP GET that behaves like Node's `fetch` (same default headers, redirects, decoding,
//! final URL and error codes).

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

/// The project root: `SAIDSO_ROOT` if set, else the nearest ancestor of the current
/// directory that holds both `Cargo.toml` and `docs/research/evidence.md`.
pub fn project_root() -> Result<PathBuf, String> {
    if let Some(root) = std::env::var_os("SAIDSO_ROOT") {
        return Ok(PathBuf::from(root));
    }
    let cwd = std::env::current_dir().map_err(|e| format!("current directory: {e}"))?;
    cwd.ancestors()
        .find(|dir| dir.join("Cargo.toml").is_file() && dir.join("docs").join("research").join("evidence.md").is_file())
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            format!(
                "no project root (a folder with Cargo.toml and docs/research/evidence.md) at or above {}",
                cwd.display()
            )
        })
}

/// The research folder, `docs/research/` under the project root: evidence, reports and checks.
pub fn research_dir() -> Result<PathBuf, String> {
    Ok(project_root()?.join("docs").join("research"))
}

/// Reads a file as Python's `open(path, encoding='utf-8').read()` does: strict UTF-8
/// (with Python's error message) and universal newlines ("\r\n" and "\r" become "\n").
pub fn read_text_python(path: &str) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => {
            let bytes = error.as_bytes();
            let start = error.utf8_error().valid_up_to();
            let (end, reason) = match error.utf8_error().error_len() {
                None => (bytes.len(), "unexpected end of data"),
                Some(_) if matches!(bytes[start], 0x80..=0xC1 | 0xF5..=0xFF) => (start + 1, "invalid start byte"),
                Some(_) => (start + 1, "invalid continuation byte"),
            };
            let what = if end - start == 1 {
                format!("byte 0x{:02x} in position {start}", bytes[start])
            } else {
                format!("bytes in position {start}-{}", end - 1)
            };
            return Err(format!(
                "UnicodeDecodeError: 'utf-8' codec can't decode {what}: {reason}"
            ));
        }
    };
    Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
}

/// Reads a file as Node's `readFileSync(path, "utf8")` does: invalid UTF-8 becomes U+FFFD.
pub fn read_text_lossy(path: &str) -> Result<String, String> {
    std::fs::read(path)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .map_err(|e| format!("{path}: {e}"))
}

/// A URL list file: one URL per line, trimmed, blank lines and page-shell links dropped.
pub fn read_url_list(path: &str) -> Result<Vec<String>, String> {
    Ok(read_text_lossy(path)?
        .split('\n')
        .map(js::trim)
        .filter(|u| !u.is_empty() && !is_page_shell(u))
        .map(str::to_string)
        .collect())
}

/// Gemini and Google page-shell links (app chrome, sign-in, policies), not cited sources.
pub fn is_page_shell(url: &str) -> bool {
    static SHELL: LazyLock<[Regex; 2]> = LazyLock::new(|| {
        [
            Regex::new(r"^https?://([^/]*\.)?(gemini\.google(\.com)?|accounts\.google(\.com)?|support\.google\.com|one\.google\.com|g\.co)(/|$)").unwrap(),
            Regex::new(r"^https?://(www\.)?google\.[a-z.]+/(intl|policies|accounts|about)").unwrap(),
        ]
    });
    SHELL.iter().any(|re| re.is_match(url))
}

/// JavaScript string semantics the originals relied on.
pub mod js {
    /// The characters JavaScript's `\s` and `String.prototype.trim` treat as white space.
    pub fn is_space(c: char) -> bool {
        matches!(
            c,
            '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
                ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
        )
    }

    /// JavaScript's `\s`, for use inside a regex character class.
    pub const SPACE_CLASS: &str =
        r"\t\n\x0B\x0C\r \xA0\u{1680}\u{2000}-\u{200A}\u{2028}\u{2029}\u{202F}\u{205F}\u{3000}\u{FEFF}";

    /// `s.trim()`.
    pub fn trim(s: &str) -> &str {
        s.trim_matches(is_space)
    }

    /// `s.length`: the length in UTF-16 code units.
    pub fn length(s: &str) -> usize {
        s.encode_utf16().count()
    }

    /// `s.slice(0, units)` as Node prints it: a surrogate pair cut in half becomes U+FFFD.
    pub fn slice_to(s: &str, units: usize) -> String {
        let mut out = String::new();
        let mut used = 0;
        for c in s.chars() {
            if used + c.len_utf16() > units {
                if used < units {
                    out.push('\u{fffd}');
                }
                break;
            }
            used += c.len_utf16();
            out.push(c);
        }
        out
    }
}

/// An HTTP GET with the behaviour of Node's `fetch` (undici) that the originals relied on.
pub mod http {
    use std::io::Read;
    use std::time::{Duration, Instant};

    use url::Url;

    /// undici's limit: the 21st redirect is a network error.
    const MAX_REDIRECTS: u32 = 20;
    /// undici's connect timeout.
    const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
    /// undici's headers and body timeouts.
    const READ_TIMEOUT: Duration = Duration::from_secs(300);
    /// Ports the Fetch standard blocks ("bad port").
    const BAD_PORTS: &[u16] = &[
        1, 7, 9, 11, 13, 15, 17, 19, 20, 21, 22, 23, 25, 37, 42, 43, 53, 69, 77, 79, 87, 95, 101, 102, 103, 104, 109,
        110, 111, 113, 115, 117, 119, 123, 135, 137, 139, 143, 161, 179, 389, 427, 465, 512, 513, 514, 515, 526, 530,
        531, 532, 540, 548, 554, 556, 563, 587, 601, 636, 989, 990, 993, 995, 1719, 1720, 1723, 2049, 3659, 4045, 4190,
        5060, 5061, 6000, 6566, 6665, 6666, 6667, 6668, 6669, 6679, 6697, 10080,
    ];

    pub struct Response {
        pub status: u16,
        /// `response.url`: the final URL after redirects, without its fragment.
        pub url: String,
        /// Every `Content-Type` header value, joined with ", " (empty if none).
        pub content_type: String,
        /// The body after content decoding.
        pub body: Vec<u8>,
    }

    impl Response {
        /// `response.text()`: UTF-8 with a leading BOM removed, invalid bytes as U+FFFD.
        pub fn text(&self) -> String {
            let body = self.body.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&self.body);
            String::from_utf8_lossy(body).into_owned()
        }
    }

    /// Why a fetch failed, as Node reports it.
    #[derive(Debug)]
    pub enum FetchError {
        /// The URL does not parse.
        InvalidUrl(String),
        /// The caller's timeout fired.
        Timeout,
        /// A network error, with the error code Node puts in `error.cause.code`, if any.
        Network(Option<&'static str>),
        /// The body stream broke after the headers arrived, with the cause's code.
        Terminated(String),
    }

    impl FetchError {
        /// `error.message`.
        pub fn message(&self) -> String {
            match self {
                FetchError::InvalidUrl(url) => format!("Failed to parse URL from {url}"),
                FetchError::Timeout => "The operation was aborted due to timeout".to_string(),
                FetchError::Network(_) => "fetch failed".to_string(),
                FetchError::Terminated(_) => "terminated".to_string(),
            }
        }

        /// `"timeout"` for an abort, else `error.cause.code`, else `error.message`.
        pub fn code(&self) -> String {
            match self {
                FetchError::InvalidUrl(_) => "ERR_INVALID_URL".to_string(),
                FetchError::Timeout => "timeout".to_string(),
                FetchError::Network(Some(code)) => code.to_string(),
                FetchError::Terminated(code) => code.clone(),
                FetchError::Network(None) => self.message(),
            }
        }
    }

    /// GETs `url`, following redirects. `headers` come first; undici's defaults fill in the
    /// rest. `timeout` covers the whole fetch including the body, like an `AbortSignal`.
    pub fn fetch(url: &str, headers: &[(&str, &str)], timeout: Option<Duration>) -> Result<Response, FetchError> {
        let deadline = timeout.map(|t| Instant::now() + t);
        let mut current = Url::parse(url).map_err(|_| FetchError::InvalidUrl(url.to_string()))?;
        let agent = ureq::AgentBuilder::new()
            .redirects(0)
            .timeout_connect(CONNECT_TIMEOUT)
            .timeout_read(READ_TIMEOUT)
            .build();
        let mut redirects = 0;
        loop {
            let bad_port = current.port().is_some_and(|port| BAD_PORTS.contains(&port));
            if !matches!(current.scheme(), "http" | "https") || bad_port {
                return Err(FetchError::Network(None));
            }
            let mut request = agent.request_url("GET", &current);
            for (name, value) in request_headers(headers, current.scheme() == "https") {
                request = request.set(&name, &value);
            }
            if let Some(deadline) = deadline {
                request = request.timeout(deadline.saturating_duration_since(Instant::now()));
            }
            let response = match request.call() {
                Ok(response) | Err(ureq::Error::Status(_, response)) => response,
                Err(ureq::Error::Transport(error)) => {
                    return Err(transport_error(&error, deadline));
                }
            };
            let status = response.status();
            // A redirect without a Location header is returned as is.
            let location = response.header("location");
            if let (301 | 302 | 303 | 307 | 308, Some(location)) = (status, location) {
                current = current
                    .join(location)
                    .map_err(|_| FetchError::Network(Some("ERR_INVALID_URL")))?;
                if !matches!(current.scheme(), "http" | "https") || redirects == MAX_REDIRECTS {
                    return Err(FetchError::Network(None));
                }
                redirects += 1;
                continue;
            }
            let content_type = response.all("content-type").join(", ");
            let content_encoding = response.all("content-encoding").join(", ");
            let mut raw = Vec::new();
            if let Err(error) = response.into_reader().read_to_end(&mut raw) {
                return Err(if deadline.is_some_and(|d| Instant::now() >= d) {
                    FetchError::Timeout
                } else {
                    FetchError::Terminated(io_code(&error).unwrap_or("UND_ERR_SOCKET").to_string())
                });
            }
            // undici decodes only bodies it will hand out (not 101/204/205/304).
            let body = if matches!(status, 101 | 204 | 205 | 304) {
                raw
            } else {
                decode(raw, &content_encoding)?
            };
            current.set_fragment(None);
            return Ok(Response {
                status,
                url: current.into(),
                content_type,
                body,
            });
        }
    }

    /// The caller's headers, then undici's defaults for any it did not set.
    fn request_headers(headers: &[(&str, &str)], https: bool) -> Vec<(String, String)> {
        let accept_encoding = if https { "br, gzip, deflate" } else { "gzip, deflate" };
        let defaults = [
            ("accept", "*/*"),
            ("accept-language", "*"),
            ("sec-fetch-mode", "cors"),
            ("user-agent", "node"),
            ("accept-encoding", accept_encoding),
        ];
        let mut all: Vec<(String, String)> = headers
            .iter()
            .map(|(n, v)| (n.to_ascii_lowercase(), v.to_string()))
            .collect();
        for (name, value) in defaults {
            if !all.iter().any(|(n, _)| n == name) {
                all.push((name.to_string(), value.to_string()));
            }
        }
        all
    }

    /// Undoes each listed content coding, last first, as undici does. An unknown coding
    /// anywhere leaves the body as sent. Like Node's zlib with a sync-flush finish, a
    /// truncated gzip, deflate or brotli stream yields what it holds, and bytes after the
    /// end of a stream are ignored (for gzip: only zero padding; anything else must be
    /// another member).
    fn decode(body: Vec<u8>, content_encoding: &str) -> Result<Vec<u8>, FetchError> {
        let codings: Vec<String> = if content_encoding.is_empty() {
            Vec::new()
        } else {
            content_encoding
                .to_lowercase()
                .split(',')
                .map(|c| c.trim().to_string())
                .collect()
        };
        if codings.len() > 5 {
            return Err(FetchError::Network(None));
        }
        let known = |c: &str| matches!(c, "gzip" | "x-gzip" | "deflate" | "br" | "zstd");
        if !codings.iter().all(|c| known(c)) {
            return Ok(body);
        }
        let mut body = body;
        for coding in codings.iter().rev() {
            body = match coding.as_str() {
                "gzip" | "x-gzip" => gunzip(&body),
                "deflate" if body.first().is_some_and(|b| b & 0x0f == 0x08) => {
                    inflate(flate2::read::ZlibDecoder::new(&body[..]))
                }
                "deflate" => inflate(flate2::read::DeflateDecoder::new(&body[..])),
                "br" => unbrotli(&body),
                _ => unzstd(&body),
            }?;
        }
        Ok(body)
    }

    fn zlib_error() -> FetchError {
        FetchError::Terminated("Z_DATA_ERROR".to_string())
    }

    /// Gzip members one after another, as Node's gunzip reads them.
    fn gunzip(mut input: &[u8]) -> Result<Vec<u8>, FetchError> {
        let mut out = Vec::new();
        loop {
            // zlib rejects a bad magic number or method as soon as it sees those bytes.
            if input.iter().zip([0x1f, 0x8b, 0x08]).any(|(&got, want)| got != want) {
                return Err(zlib_error());
            }
            let mut member = flate2::bufread::GzDecoder::new(input);
            match member.read_to_end(&mut out) {
                Ok(_) => input = member.into_inner(),
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(out),
                Err(_) => return Err(zlib_error()),
            }
            if input.first().is_none_or(|&b| b == 0) {
                return Ok(out);
            }
        }
    }

    /// Reads a zlib or raw deflate stream; a truncated one keeps what it decoded.
    fn inflate(mut decoder: impl Read) -> Result<Vec<u8>, FetchError> {
        let mut out = Vec::new();
        match decoder.read_to_end(&mut out) {
            Ok(_) => Ok(out),
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => Ok(out),
            Err(_) => Err(zlib_error()),
        }
    }

    /// A brotli stream; a truncated one keeps what it decoded. Errors carry Node's code.
    fn unbrotli(input: &[u8]) -> Result<Vec<u8>, FetchError> {
        use brotli_decompressor::{BrotliDecompressStream, BrotliResult, BrotliState, StandardAlloc};
        let mut state = BrotliState::new_strict(
            StandardAlloc::default(),
            StandardAlloc::default(),
            StandardAlloc::default(),
        );
        let (mut available_in, mut input_offset, mut total_out) = (input.len(), 0, 0);
        let mut chunk = vec![0u8; 1 << 16];
        let mut out = Vec::new();
        loop {
            let (mut available_out, mut output_offset) = (chunk.len(), 0);
            let result = BrotliDecompressStream(
                &mut available_in,
                &mut input_offset,
                input,
                &mut available_out,
                &mut output_offset,
                &mut chunk,
                &mut total_out,
                &mut state,
            );
            out.extend_from_slice(&chunk[..output_offset]);
            match result {
                BrotliResult::NeedsMoreOutput => {}
                BrotliResult::ResultSuccess | BrotliResult::NeedsMoreInput => return Ok(out),
                BrotliResult::ResultFailure => {
                    let name = format!("{:?}", state.error_code);
                    let name = name.strip_prefix("BROTLI_DECODER").unwrap_or(&name);
                    return Err(FetchError::Terminated(format!("ERR_{name}")));
                }
            }
        }
    }

    /// One zstd frame; unlike the other codings a truncated frame is an error.
    fn unzstd(input: &[u8]) -> Result<Vec<u8>, FetchError> {
        let truncated = || FetchError::Terminated("Z_BUF_ERROR".to_string());
        if input.len() < 4 {
            return Err(truncated());
        }
        let decoder = ruzstd::decoding::StreamingDecoder::new(input)
            .map_err(|_| FetchError::Terminated("ZSTD_error_prefix_unknown".to_string()))?;
        let mut out = Vec::new();
        std::io::BufReader::new(decoder)
            .read_to_end(&mut out)
            .map_err(|_| truncated())?;
        Ok(out)
    }

    fn transport_error(error: &ureq::Transport, deadline: Option<Instant>) -> FetchError {
        if deadline.is_some_and(|d| Instant::now() >= d) {
            return FetchError::Timeout;
        }
        if error.kind() == ureq::ErrorKind::Dns {
            return FetchError::Network(Some("ENOTFOUND"));
        }
        let mut source = std::error::Error::source(error);
        while let Some(cause) = source {
            if let Some(io) = cause.downcast_ref::<std::io::Error>() {
                if matches!(io.kind(), std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock) {
                    return FetchError::Network(Some(if error.kind() == ureq::ErrorKind::ConnectionFailed {
                        "UND_ERR_CONNECT_TIMEOUT"
                    } else {
                        "UND_ERR_HEADERS_TIMEOUT"
                    }));
                }
                if let Some(code) = io_code(io) {
                    return FetchError::Network(Some(code));
                }
            }
            if let Some(code) = cause.downcast_ref::<rustls::Error>().and_then(tls_code) {
                return FetchError::Network(Some(code));
            }
            source = cause.source();
        }
        FetchError::Network(None)
    }

    /// Node's code for a socket error, including a TLS error inside one.
    fn io_code(error: &std::io::Error) -> Option<&'static str> {
        use std::io::ErrorKind;
        match error.kind() {
            ErrorKind::ConnectionRefused => Some("ECONNREFUSED"),
            ErrorKind::ConnectionReset => Some("ECONNRESET"),
            ErrorKind::ConnectionAborted | ErrorKind::UnexpectedEof => Some("UND_ERR_SOCKET"),
            _ => error
                .get_ref()
                .and_then(|e| e.downcast_ref::<rustls::Error>())
                .and_then(tls_code),
        }
    }

    fn tls_code(error: &rustls::Error) -> Option<&'static str> {
        use rustls::CertificateError;
        match error {
            rustls::Error::InvalidCertificate(cert) => match cert {
                CertificateError::Expired | CertificateError::ExpiredContext { .. } => Some("CERT_HAS_EXPIRED"),
                CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. } => {
                    Some("ERR_TLS_CERT_ALTNAME_INVALID")
                }
                CertificateError::UnknownIssuer => Some("UNABLE_TO_VERIFY_LEAF_SIGNATURE"),
                _ => None,
            },
            rustls::Error::InvalidMessage(_) => Some("ERR_SSL_WRONG_VERSION_NUMBER"),
            rustls::Error::AlertReceived(rustls::AlertDescription::HandshakeFailure) => {
                Some("ERR_SSL_SSLV3_ALERT_HANDSHAKE_FAILURE")
            }
            rustls::Error::AlertReceived(rustls::AlertDescription::InternalError) => {
                Some("ERR_SSL_TLSV1_ALERT_INTERNAL_ERROR")
            }
            _ => None,
        }
    }
}
