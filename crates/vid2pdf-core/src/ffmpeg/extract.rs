use std::{
    fs,
    io::{self, BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::atomic::AtomicBool,
    thread,
};

use crate::{
    cancel::is_cancelled,
    error::{Error, Result},
    process::{FFMPEG_QUIET_ARGS, check_ffmpeg_output, command, launch_error, require_source},
    temp_dir::NeighborTempDir,
};

/// File name prefix of extracted frames, followed by the frame number.
const FRAME_PREFIX: &str = "frame_";

/// Image format used for the intermediate frames.
///
/// Defaults to [`FrameFormat::Jpeg`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum FrameFormat {
    /// Lossless frames; typically a longer run and a larger PDF.
    Png,
    /// Lossy compressed frames; typically a shorter run and a smaller PDF.
    #[default]
    Jpeg,
}

impl FrameFormat {
    /// Map to extension expected by ffmpeg.
    pub fn extension(self) -> &'static str {
        match self {
            FrameFormat::Png => "png",
            FrameFormat::Jpeg => "jpg",
        }
    }
}

/// What to extract from a video: a time span and the frame image format.
///
/// The default extracts the whole video as JPEG frames.
///
/// # Examples
/// ```
/// use vid2pdf_core::{ExtractOptions, FrameFormat};
///
/// let opts = ExtractOptions { end: Some("1:30".into()), ..Default::default() };
/// assert_eq!(opts.start, None);
/// assert_eq!(opts.format, FrameFormat::Jpeg);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExtractOptions {
    /// Time to start extracting from; `None` starts at the beginning of the video.
    ///
    /// Passed to ffmpeg as written, so any ffmpeg time duration is accepted. Only
    /// `[HH:]MM:SS[.m…]` and plain seconds are understood by [`estimate_request`]; other forms
    /// leave the request's span unknown.
    ///
    /// [`estimate_request`]: crate::estimate_request
    pub start: Option<String>,
    /// Time to stop extracting at; `None` runs to the end of the video.
    ///
    /// Measured from the start of the video, not from `start`, and passed to ffmpeg as written.
    pub end: Option<String>,
    /// Image format of the extracted frames.
    pub format: FrameFormat,
}

/// Frames extracted by [`extract_frames`], held in a temporary directory.
///
/// Dropping this deletes the directory and its frames, ignoring any failure; use [`Frames::close`]
/// if error reporting is desired.
#[derive(Debug)]
pub struct Frames {
    dir: NeighborTempDir,
    paths: Vec<PathBuf>,
    format: FrameFormat,
}

impl Frames {
    /// Paths of the extracted frames, in frame order.
    pub fn paths(&self) -> &[PathBuf] {
        &self.paths
    }

    /// Image format the frames were extracted as.
    pub fn format(&self) -> FrameFormat {
        self.format
    }

    /// Delete the temporary directory and its frames, reporting any failure.
    ///
    /// # Errors
    /// Returns [`Error::TempDir`] if the directory cannot be fully removed.
    pub fn close(self) -> Result<()> {
        self.dir.close()
    }

    /// Assemble frames from existing parts, for tests that need frames without running ffmpeg.
    #[cfg(test)]
    pub(crate) fn from_parts(
        dir: NeighborTempDir,
        paths: Vec<PathBuf>,
        format: FrameFormat,
    ) -> Self {
        Self { dir, paths, format }
    }
}

/// Result of a frame extraction that did not fail.
#[derive(Debug)]
pub enum Extraction {
    /// All requested frames were extracted.
    Complete(Frames),
    /// The extraction was cancelled; its temporary frames have been removed.
    Cancelled,
}

/// Sort frame paths by frame number.
fn sort_frames(paths: &mut [PathBuf]) {
    paths.sort_by_cached_key(|path| (frame_number(path), path.clone()));
}

/// Frame number of an extracted frame, e.g. `12` for `frame_00012.jpg`.
///
/// Returns `None` for file names that do not follow the frame naming pattern.
fn frame_number(path: &Path) -> Option<u64> {
    path.file_stem()?
        .to_str()?
        .strip_prefix(FRAME_PREFIX)?
        .parse()
        .ok()
}

/// Use ffmpeg to extract frames from `source` into a temporary directory beside it.
///
/// Frames are written as `frame_00001.<ext>`, `frame_00002.<ext>`, ..., in the format given by
/// `opts`, covering the span between its start and end times. The temporary directory is removed
/// when the returned [`Frames`] is closed or dropped.
///
/// If `on_progress` is provided, it is called with the running count of extracted frames as ffmpeg
/// reports it, roughly twice per second.
///
/// If `cancel` is provided, it is checked each time ffmpeg reports progress. Once set, ffmpeg is
/// stopped and [`Extraction::Cancelled`] is returned. A cancellation is also reported if ffmpeg
/// exits with an error while `cancel` is set, e.g. when a terminal interrupt reaches both
/// processes.
///
/// # Examples
/// ```no_run
/// use std::path::Path;
///
/// use vid2pdf_core::{Extraction, ExtractOptions, FrameFormat, extract_frames, resolve_ffmpeg};
///
/// let ffmpeg = resolve_ffmpeg(None)?;
/// let opts = ExtractOptions { start: None, end: Some("0:30".into()), format: FrameFormat::Jpeg };
///
/// let mut report = |frames: u64| println!("{frames} frames");
/// if let Extraction::Complete(frames) =
///     extract_frames(&ffmpeg, Path::new("clip.mp4"), &opts, None, Some(&mut report))?
/// {
///     println!("Extracted {} frames", frames.paths().len());
///     frames.close()?;
/// }
/// # Ok::<(), vid2pdf_core::Error>(())
/// ```
///
/// # Errors
/// Returns an error if `source` does not exist, the temporary directory cannot be created, ffmpeg
/// cannot be launched or exits with an error, or no frames were extracted.
pub fn extract_frames(
    ffmpeg_exe: &Path,
    source: &Path,
    opts: &ExtractOptions,
    cancel: Option<&AtomicBool>,
    mut on_progress: Option<&mut dyn FnMut(u64)>,
) -> Result<Extraction> {
    require_source(source)?;
    let tmpdir = NeighborTempDir::create_beside(source)?;

    let mut cmd = command(ffmpeg_exe);
    cmd.args(FFMPEG_QUIET_ARGS);
    cmd.args(["-progress", "pipe:1"]);
    if let Some(start) = &opts.start {
        cmd.args(["-ss", start]);
    }
    if let Some(end) = &opts.end {
        cmd.args(["-to", end]);
    }

    cmd.arg("-i").arg(source);
    if opts.format == FrameFormat::Jpeg {
        // Quality scale is 2-31, lower is better
        cmd.args(["-q:v", "2"]);
    }

    let pattern = format!("{FRAME_PREFIX}%05d.{}", opts.format.extension());
    cmd.arg(tmpdir.path().join(pattern));

    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(launch_error(ffmpeg_exe))?;

    // Drain stderr concurrently so ffmpeg cannot block on a full pipe while stdout is being read
    let stderr = child.stderr.take().ok_or_else(missing_pipe("stderr"))?;
    let stderr_reader = thread::spawn(move || read_lossy(stderr));

    let progress = follow_progress(&mut child, cancel, &mut on_progress);
    if progress.is_err() || is_cancelled(cancel) {
        // Stop ffmpeg before the temporary directory is removed; it may already have exited
        let _ = child.kill();
    }
    let status = child
        .wait()
        .map_err(Error::io("failed to wait for ffmpeg"))?;
    // The reader only collects bytes, so a panic there is not expected; drop the text if it does
    let stderr = stderr_reader.join().unwrap_or_default();
    progress?;

    if is_cancelled(cancel) {
        return Ok(Extraction::Cancelled);
    }

    let mut paths: Vec<PathBuf> = fs::read_dir(tmpdir.path())
        .and_then(|entries| entries.map(|entry| entry.map(|e| e.path())).collect())
        .map_err(Error::io("failed to list extracted frames"))?;
    sort_frames(&mut paths);

    check_ffmpeg_output(!paths.is_empty(), status, &stderr)?;

    Ok(Extraction::Complete(Frames {
        dir: tmpdir,
        paths,
        format: opts.format,
    }))
}

/// Read ffmpeg's `-progress` output from its stdout until it exits or `cancel` is set,
/// reporting each running frame count to `on_progress`.
fn follow_progress(
    child: &mut Child,
    cancel: Option<&AtomicBool>,
    on_progress: &mut Option<&mut dyn FnMut(u64)>,
) -> Result<()> {
    let stdout = child.stdout.take().ok_or_else(missing_pipe("stdout"))?;

    for line in BufReader::new(stdout).lines() {
        if is_cancelled(cancel) {
            break;
        }
        let line = line.map_err(Error::io("failed to read ffmpeg progress"))?;
        if let (Some(report), Some(frames)) = (on_progress.as_mut(), parse_progress_frame(&line)) {
            report(frames);
        }
    }
    Ok(())
}

/// Parse the running frame count from a line of ffmpeg's `-progress` output, e.g. `frame=90`.
fn parse_progress_frame(line: &str) -> Option<u64> {
    line.trim().strip_prefix("frame=")?.parse().ok()
}

/// Error for a child process pipe that was not captured, despite being configured as piped.
fn missing_pipe(stream: &'static str) -> impl FnOnce() -> Error {
    move || Error::Io {
        context: "failed to capture ffmpeg output",
        source: io::Error::new(
            io::ErrorKind::BrokenPipe,
            format!("ffmpeg {stream} was not piped"),
        ),
    }
}

/// Read a stream to the end, replacing invalid UTF-8; read errors end the text early.
fn read_lossy(mut stream: impl Read) -> String {
    let mut bytes = Vec::new();
    let _ = stream.read_to_end(&mut bytes);
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(test)]
#[path = "extract_tests.rs"]
mod tests;
