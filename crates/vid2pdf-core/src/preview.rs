use std::{ffi::OsString, path::Path, process::Stdio};

use crate::{
    error::{Error, Result},
    process::command,
};

/// ffmpeg arguments that write the frame of `source` at `time` to stdout as a PNG.
fn grab_args(source: &Path, time: &str, max_edge: u32) -> Vec<OsString> {
    // Quoted so the commas in min() are not read as filter separators
    let scale = format!(
        "scale='min(iw,{max_edge})':'min(ih,{max_edge})':force_original_aspect_ratio=decrease"
    );

    let mut args: Vec<OsString> = [
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostdin",
        "-ss",
        time,
    ]
    .map(OsString::from)
    .into();
    args.push("-i".into());
    args.push(source.into());
    args.extend(
        [
            "-an",
            "-sn",
            "-dn",
            "-frames:v",
            "1",
            "-vf",
            &scale,
            "-c:v",
            "png",
            "-f",
            "image2pipe",
            "pipe:1",
        ]
        .map(OsString::from),
    );
    args
}

/// Extract the frame of `source` at `time` as PNG image bytes.
///
/// `time` is passed to ffmpeg as written and seeks the same way as
/// [`extract_frames`](crate::extract_frames), so the frame returned for a time is the first frame
/// an extraction starting at that time would produce. Use
/// [`format_timestamp`](crate::format_timestamp) to turn a position in seconds into a time that
/// [`parse_timestamp`](crate::parse_timestamp) also accepts.
///
/// The frame is scaled down to fit within `max_edge` pixels on each side, keeping its aspect
/// ratio; smaller frames keep their size. Rotation metadata is applied, as in extraction.
///
/// This blocks while ffmpeg runs. ffmpeg decodes from the keyframe before `time`, so this takes
/// longer for videos with widely spaced keyframes.
///
/// # Examples
/// ```no_run
/// use std::path::Path;
///
/// use vid2pdf_core::{format_timestamp, grab_frame, resolve_ffmpeg};
///
/// let ffmpeg = resolve_ffmpeg(None)?;
/// let png = grab_frame(&ffmpeg, Path::new("clip.mp4"), &format_timestamp(12.5), 640)?;
/// std::fs::write("frame.png", png)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
/// Returns [`Error::SourceNotFound`] if `source` does not exist, [`Error::FfmpegLaunch`] if ffmpeg
/// cannot be started, [`Error::NoFramesExtracted`] if there is no frame at `time`, e.g. because it
/// is past the end of the video, or [`Error::FfmpegFailed`] if ffmpeg otherwise exits with an
/// error.
pub fn grab_frame(ffmpeg_exe: &Path, source: &Path, time: &str, max_edge: u32) -> Result<Vec<u8>> {
    if !source.is_file() {
        return Err(Error::SourceNotFound(source.to_path_buf()));
    }

    let output = command(ffmpeg_exe)
        .args(grab_args(source, time, max_edge))
        .stdin(Stdio::null())
        .output()
        .map_err(|source| Error::FfmpegLaunch {
            path: ffmpeg_exe.to_path_buf(),
            source,
        })?;

    // An empty output is reported as such even if ffmpeg failed, matching extract_frames
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    if output.stdout.is_empty() {
        return Err(Error::NoFramesExtracted { stderr });
    }
    if !output.status.success() {
        return Err(Error::FfmpegFailed {
            status: output.status,
            stderr,
        });
    }
    Ok(output.stdout)
}

#[cfg(test)]
#[path = "preview_tests.rs"]
mod tests;
