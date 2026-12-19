use std::{fmt, io, path::PathBuf, process::ExitStatus};

/// Result type for fallible operations in this crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Errors produced while locating ffmpeg, extracting frames, or building a PDF.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A configured ffmpeg location does not provide a working ffmpeg.
    #[error("no working ffmpeg found at '{path}' (from {origin})")]
    FfmpegNotRunnable {
        /// The ffmpeg executable that failed to run, or the configured location if it contains no
        /// ffmpeg executable.
        path: PathBuf,
        /// Where the ffmpeg location was configured.
        origin: FfmpegOrigin,
    },

    /// No ffmpeg location was configured and no working ffmpeg is on the system `PATH`.
    #[error(
        "could not find ffmpeg on the system PATH, and no ffmpeg location or FFMPEG_PATH \
        environment variable was provided"
    )]
    FfmpegNotFound,

    /// The source video does not exist or is not a file.
    #[error("source video does not exist: '{0}'")]
    SourceNotFound(PathBuf),

    /// ffmpeg could not be started.
    #[error("failed to launch ffmpeg at '{path}'")]
    FfmpegLaunch {
        /// The ffmpeg executable that was launched.
        path: PathBuf,
        /// The underlying error.
        source: io::Error,
    },

    /// ffmpeg exited unsuccessfully.
    ///
    /// ffmpeg's error output is kept but not included in the message; see
    /// [`Error::ffmpeg_stderr`].
    #[error("ffmpeg exited with {status}")]
    FfmpegFailed {
        /// ffmpeg's exit status.
        status: ExitStatus,
        /// ffmpeg's error output.
        stderr: String,
    },

    /// ffmpeg wrote no frames, e.g. because the start time is past the end of the video.
    ///
    /// Reported whether or not ffmpeg exited successfully, since ffmpeg may treat an empty output
    /// as an error. ffmpeg's error output is kept but not included in the message; see
    /// [`Error::ffmpeg_stderr`].
    #[error("ffmpeg did not extract any frames, please check the start and end times")]
    NoFramesExtracted {
        /// ffmpeg's error output, which may be empty.
        stderr: String,
    },

    /// A temporary frame directory could not be created or removed.
    #[error("failed to {action} temporary directory in '{path}'")]
    TempDir {
        /// What was being done: `create` or `remove`.
        action: &'static str,
        /// The directory involved.
        path: PathBuf,
        /// The underlying error.
        source: io::Error,
    },

    /// An extracted frame could not be read from disk.
    #[error("failed to read frame '{path}'")]
    FrameRead {
        /// The frame that could not be read.
        path: PathBuf,
        /// The underlying error.
        source: io::Error,
    },

    /// An extracted frame could not be decoded as an image.
    #[error("failed to decode frame '{path}': {reason}")]
    FrameDecode {
        /// The frame that could not be decoded.
        path: PathBuf,
        /// Why decoding failed.
        reason: String,
    },

    /// The assembled PDF could not be serialized.
    #[error("failed to serialize PDF")]
    PdfSerialize(#[source] Box<dyn std::error::Error + Send + Sync>),

    /// The PDF could not be written to its output file.
    #[error("failed to write PDF to '{path}'")]
    PdfWrite {
        /// The output file.
        path: PathBuf,
        /// The underlying error.
        source: io::Error,
    },

    /// A PDF name could not be derived from the source path, e.g. `..`.
    #[error("cannot derive a PDF name from '{0}'")]
    NoFileName(PathBuf),

    /// An I/O error while communicating with ffmpeg or reading its output directory.
    #[error("{context}")]
    Io {
        /// What was being done.
        context: &'static str,
        /// The underlying error.
        source: io::Error,
    },
}

/// Where a configured ffmpeg location came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FfmpegOrigin {
    /// Passed directly by the caller, e.g. from a CLI option or GUI setting.
    Configured,
    /// Read from the `FFMPEG_PATH` environment variable.
    EnvVar,
}

impl fmt::Display for FfmpegOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FfmpegOrigin::Configured => f.write_str("configured ffmpeg location"),
            FfmpegOrigin::EnvVar => f.write_str("FFMPEG_PATH"),
        }
    }
}

impl Error {
    /// ffmpeg's error output, if this error has any.
    ///
    /// Error messages never include ffmpeg's output, as it is often verbose. It is kept on
    /// [`Error::FfmpegFailed`] and [`Error::NoFramesExtracted`] for callers to show separately,
    /// e.g. as details below the message.
    ///
    /// Returns `None` for other errors, and when ffmpeg wrote nothing.
    ///
    /// # Examples
    /// ```
    /// use vid2pdf_core::Error;
    ///
    /// let err = Error::NoFramesExtracted { stderr: "Invalid data found".into() };
    /// assert_eq!(err.ffmpeg_stderr(), Some("Invalid data found"));
    /// assert!(!err.to_string().contains("Invalid data found"));
    ///
    /// assert_eq!(Error::FfmpegNotFound.ffmpeg_stderr(), None);
    /// ```
    pub fn ffmpeg_stderr(&self) -> Option<&str> {
        match self {
            Error::FfmpegFailed { stderr, .. } | Error::NoFramesExtracted { stderr } => {
                Some(stderr.as_str()).filter(|s| !s.is_empty())
            }
            _ => None,
        }
    }

    /// Wrap an I/O error with a description of what was being done.
    pub(crate) fn io(context: &'static str) -> impl FnOnce(io::Error) -> Self {
        move |source| Error::Io { context, source }
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
