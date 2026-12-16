use std::io::{self, Write};
use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::EnvFilter;

use crate::error::CoreError;

static SECRET_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();

fn secret_patterns() -> &'static [Regex] {
    SECRET_PATTERNS.get_or_init(|| {
        [
            r#"(?i)(authorization\s*[:=]\s*(?:bearer|basic)\s+)([^\s&;,"']+)"#,
            r#"(?i)("(?:api[_-]?key|itad-api-key|sessionid|steamloginsecure|authorization|token|password|secret)"\s*:\s*")([^"]+)"#,
            r#"(?i)(api[_-]?key|itad-api-key|sessionid|steamloginsecure|authorization|token|password|secret)\s*([=:])\s*([^\s&;,"']+)"#,
            r#"(?i)(openid\.sig=)([^\s&,"']+)"#,
        ]
        .iter()
        .filter_map(|pat| Regex::new(pat).ok())
        .collect()
    })
}

/// Redacts sensitive credential and token patterns before log emission.
#[must_use]
pub fn redact_secrets(input: &str) -> String {
    let mut output = input.to_string();
    for re in secret_patterns() {
        output = re
            .replace_all(&output, |caps: &regex::Captures<'_>| {
                if caps.len() >= 4 {
                    format!("{}{}[REDACTED]", &caps[1], &caps[2])
                } else if caps.len() >= 3 {
                    format!("{}[REDACTED]", &caps[1])
                } else {
                    "[REDACTED]".to_string()
                }
            })
            .into_owned();
    }
    output
}

#[derive(Debug)]
pub struct RedactingWriter<W> {
    inner: W,
}

impl<W: Write> Write for RedactingWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let text = String::from_utf8_lossy(buf);
        let cleaned = redact_secrets(&text);
        self.inner.write_all(cleaned.as_bytes())?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

#[derive(Debug, Clone)]
pub struct RedactingMakeWriter<M> {
    inner: M,
}

impl<M> RedactingMakeWriter<M> {
    #[must_use]
    pub const fn new(inner: M) -> Self {
        Self { inner }
    }
}

impl<'a, M> MakeWriter<'a> for RedactingMakeWriter<M>
where
    M: MakeWriter<'a>,
{
    type Writer = RedactingWriter<M::Writer>;

    fn make_writer(&'a self) -> Self::Writer {
        RedactingWriter {
            inner: self.inner.make_writer(),
        }
    }
}

pub fn init_logging(logs_dir: &Path, level: &str) -> Result<(), CoreError> {
    std::fs::create_dir_all(logs_dir)
        .map_err(|err| CoreError::LoggingInit(format!("{}: {err}", logs_dir.display())))?;

    let file_appender = tracing_appender::rolling::daily(logs_dir, "steamfreevault.log");
    let redacting_file = RedactingMakeWriter {
        inner: file_appender,
    };

    let env_filter = EnvFilter::try_new(level).unwrap_or_else(|_| EnvFilter::new("info,sfv=debug"));

    let file_layer = tracing_subscriber::fmt::layer()
        .with_writer(redacting_file)
        .with_ansi(false)
        .json();

    let _ = tracing_subscriber::registry()
        .with(env_filter)
        .with(file_layer)
        .try_init();

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_api_keys_cookies_and_openid_signatures() {
        let raw = "GET /api?api_key=SECRET12345&sessionid=abc999 Authorization: Bearer tok_xyz openid.sig=ABCDEF==";
        let sanitized = redact_secrets(raw);
        assert!(!sanitized.contains("SECRET12345"));
        assert!(!sanitized.contains("abc999"));
        assert!(!sanitized.contains("tok_xyz"));
        assert!(!sanitized.contains("ABCDEF=="));
        assert!(sanitized.contains("[REDACTED]"));
    }
}
