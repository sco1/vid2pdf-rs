use std::{
    env, fs,
    io::{self, BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
};

use anyhow::{Context, Result, anyhow, bail, ensure};

use crate::temp_dir::NeighborTempDir;

/// Returns true if `ffmpeg_exe` can be executed and `ffmpeg_exe --version` exits successfully
fn runs(ffmpeg_exe: &Path) -> bool {
    Command::new(ffmpeg_exe)
        .arg("-hide_banner")
        .arg("-version")
        .output()
        .is_ok_and(|out| out.status.success())
}

/// File name prefix of extracted frames, followed by the frame number.
const FRAME_PREFIX: &str = "frame_";

const FFMPEG_BIN: &str = if cfg!(windows) {
    "ffmpeg.exe"
} else {
    "ffmpeg"
};

/// Attempt to resolve a functioning ffmpeg executable.
///
/// Precedence is given as follows:
///   1. `base_dir`, if provided by the user (e.g. from the CLI or GUI)
///   2. `FFMPEG_PATH` environment variable, if set
///   3. `ffmpeg` on the system `PATH`
///
/// NOTE: `base_dir` and `FFMPEG_PATH` are assumed to be specified as ffmpeg's base directory, where
/// the binary is located at `<path>/bin/ffmpeg(.exe)`
pub fn resolve_ffmpeg(base_dir: Option<&Path>) -> Result<PathBuf> {
    let configured_path = base_dir.map(|dir| ("USER", dir.to_path_buf())).or_else(|| {
        env::var_os("FFMPEG_PATH")
            .filter(|v| !v.is_empty())
            .map(|v| ("ENV", PathBuf::from(v)))
    });

    match configured_path {
        // Try user spec or env var
        Some((origin, base)) => {
            let ffmpeg_bin = base.join("bin").join(FFMPEG_BIN);
            if runs(&ffmpeg_bin) {
                Ok(ffmpeg_bin)
            } else {
                bail!(
                    "could not run ffmpeg at '{}' (from {origin})",
                    ffmpeg_bin.display()
                )
            }
        }
        // Fallthrough to system PATH
        None => {
            let ffmpeg_bin = PathBuf::from(FFMPEG_BIN);
            if runs(&ffmpeg_bin) {
                Ok(ffmpeg_bin)
            } else {
                bail!(
                    "Could not implicitly resolve ffmpeg; ffmpeg was not found on the system PATH \
                    and no FFMPEG_PATH env var was found"
                )
            }
        }
    }
}

/// Image format used for the intermediate frames.
///
/// Available options:
///   * PNG - Retain video resolution, typically higher run time & resulting PDF file size
///   * JPEG - Lossy video frame compression, typically lower run time & resulting PDF file size
#[derive(Debug, Clone, Copy)]
pub enum FrameFormat {
    Png,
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

#[derive(Debug)]
pub struct ExtractOptions {
    pub start: Option<String>,
    pub end: Option<String>,
    pub format: FrameFormat,
}

#[derive(Debug)]
pub struct Frames {
    dir: NeighborTempDir,
    paths: Vec<PathBuf>,
    format: FrameFormat,
}

impl Frames {
    pub fn paths(&self) -> &[PathBuf] {
        &self.paths
    }

    /// Image format the frames were extracted as.
    pub fn format(&self) -> FrameFormat {
        self.format
    }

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
/// # Ok::<(), anyhow::Error>(())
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
    let is_cancelled = || cancel.is_some_and(|c| c.load(Ordering::Relaxed));

    ensure!(
        source.is_file(),
        "Source video does not exist: '{}'",
        source.display()
    );

    let tmpdir = NeighborTempDir::create_beside(source)?;

    let mut cmd = Command::new(ffmpeg_exe);
    cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin"]);
    cmd.args(["-progress", "pipe:1"]);
    if let Some(start) = &opts.start {
        cmd.args(["-ss", start]);
    }
    if let Some(end) = &opts.end {
        cmd.args(["-to", end]);
    }

    let pattern = format!("{FRAME_PREFIX}%05d.{}", opts.format.extension());
    cmd.arg("-i").arg(source).arg(tmpdir.path().join(pattern));

    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("failed to launch ffmpeg at '{}'", ffmpeg_exe.display()))?;

    // Drain stderr concurrently so ffmpeg cannot block on a full pipe while stdout is being read
    let stderr = child
        .stderr
        .take()
        .context("ffmpeg stderr was not captured")?;
    let stderr_reader = thread::spawn(move || read_lossy(stderr));

    let progress = follow_progress(&mut child, &is_cancelled, &mut on_progress);
    if progress.is_err() || is_cancelled() {
        // Stop ffmpeg before the temporary directory is removed; it may already have exited
        let _ = child.kill();
    }
    let status = child.wait().context("failed to wait for ffmpeg")?;
    let stderr = stderr_reader
        .join()
        .map_err(|_| anyhow!("ffmpeg stderr reader panicked"))?;
    progress?;

    if is_cancelled() {
        return Ok(Extraction::Cancelled);
    }
    if !status.success() {
        bail!("ffmpeg exited with {status}:\n{}", stderr.trim());
    }

    let mut paths = fs::read_dir(tmpdir.path())?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<Vec<_>>>()
        .context("Failed to list extracted frames")?;
    sort_frames(&mut paths);

    ensure!(
        !paths.is_empty(),
        "ffmpeg did not extract any frames, please check your start/end parameters"
    );

    Ok(Extraction::Complete(Frames {
        dir: tmpdir,
        paths,
        format: opts.format,
    }))
}

/// Read ffmpeg's `-progress` output from its stdout until it exits or `is_cancelled` returns true,
/// reporting each running frame count to `on_progress`.
fn follow_progress(
    child: &mut Child,
    is_cancelled: &dyn Fn() -> bool,
    on_progress: &mut Option<&mut dyn FnMut(u64)>,
) -> Result<()> {
    let stdout = child
        .stdout
        .take()
        .context("ffmpeg stdout was not captured")?;

    for line in BufReader::new(stdout).lines() {
        if is_cancelled() {
            break;
        }
        let line = line.context("failed to read ffmpeg progress")?;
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

/// Read a stream to the end, replacing invalid UTF-8; read errors end the text early.
fn read_lossy(mut stream: impl Read) -> String {
    let mut bytes = Vec::new();
    let _ = stream.read_to_end(&mut bytes);
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(test)]
#[path = "ffmpeg_tests.rs"]
mod tests;
