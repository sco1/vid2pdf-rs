use std::error::Error as _;

use vid2pdf_core::Error;

/// A failure to show the user: a short message and optional details.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorReport {
    /// What went wrong, including its underlying cause(s).
    pub message: String,
    /// Longer output, such as ffmpeg's errors.
    pub details: Option<String>,
}

impl ErrorReport {
    /// A report with no details.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            details: None,
        }
    }
}

impl From<Error> for ErrorReport {
    /// The error's message followed by its causes, with ffmpeg's output as the details.
    fn from(err: Error) -> Self {
        let details = err.ffmpeg_stderr().map(str::to_owned);

        let mut message = err.to_string();
        let mut source = err.source();
        while let Some(cause) = source {
            message.push_str(&format!(": {cause}"));
            source = cause.source();
        }

        Self { message, details }
    }
}

#[cfg(test)]
#[path = "report_tests.rs"]
mod tests;
