use std::{
    env,
    ffi::OsStr,
    path::{Path, PathBuf},
};

use crate::{
    error::{Error, FfmpegOrigin, Result},
    process::command,
};

const FFMPEG_BIN: &str = if cfg!(windows) {
    "ffmpeg.exe"
} else {
    "ffmpeg"
};

/// Returns true if `ffmpeg_exe` can be executed and `ffmpeg_exe --version` exits successfully
fn runs(ffmpeg_exe: &Path) -> bool {
    command(ffmpeg_exe)
        .arg("-hide_banner")
        .arg("-version")
        .output()
        .is_ok_and(|out| out.status.success())
}

/// Possible ffmpeg executables for a configured location, in the order they are tried: the
/// location itself, `<location>/ffmpeg(.exe)`, then `<location>/bin/ffmpeg(.exe)`.
fn location_candidates(location: &Path) -> [PathBuf; 3] {
    [
        location.to_path_buf(),
        location.join(FFMPEG_BIN),
        location.join("bin").join(FFMPEG_BIN),
    ]
}

/// Possible ffmpeg executables in each directory of a `PATH`-style list, in list order.
///
/// Empty entries are skipped rather than treated as the current directory.
fn path_candidates(path_var: Option<&OsStr>) -> Vec<PathBuf> {
    path_var
        .map(|paths| {
            env::split_paths(paths)
                .filter(|dir| !dir.as_os_str().is_empty())
                .map(|dir| dir.join(FFMPEG_BIN))
                .collect()
        })
        .unwrap_or_default()
}

/// The first candidate that is an existing file and for which `works` returns true.
fn first_working(
    candidates: impl IntoIterator<Item = PathBuf>,
    mut works: impl FnMut(&Path) -> bool,
) -> Option<PathBuf> {
    candidates
        .into_iter()
        .find(|candidate| candidate.is_file() && works(candidate))
}

/// Attempt to locate a working ffmpeg executable, returning its absolute path.
///
/// The first available source is used:
///   1. `location`, if provided by the caller (e.g. from the CLI or GUI)
///   2. The `FFMPEG_PATH` environment variable, if set
///   3. `ffmpeg` in a directory on the system `PATH`, in `PATH` order
///
/// `location` and `FFMPEG_PATH` may be the ffmpeg executable itself, the directory containing it,
/// or ffmpeg's base directory with the executable at `bin/ffmpeg(.exe)`. A configured location that
/// does not provide a working ffmpeg is an error.
///
/// Symbolic links are not resolved, so ffprobe is looked up beside the path returned here.
///
/// # Examples
/// ```no_run
/// use std::path::Path;
///
/// use vid2pdf_core::resolve_ffmpeg;
///
/// // Search FFMPEG_PATH, then the system PATH
/// let found = resolve_ffmpeg(None)?;
/// println!("Using: {}", found.display());
///
/// // A configured location; "C:/ffmpeg/bin" or "C:/ffmpeg/bin/ffmpeg.exe" would also work
/// let configured = resolve_ffmpeg(Some(Path::new("C:/ffmpeg")))?;
/// assert!(configured.is_absolute());
/// # Ok::<(), vid2pdf_core::Error>(())
/// ```
///
/// # Errors
/// Returns [`Error::FfmpegNotRunnable`] if a configured location does not provide a working ffmpeg,
/// or [`Error::FfmpegNotFound`] if no location is configured and no working ffmpeg is on the
/// `PATH`.
pub fn resolve_ffmpeg(location: Option<&Path>) -> Result<PathBuf> {
    let configured = location
        .map(|loc| (FfmpegOrigin::Configured, loc.to_path_buf()))
        .or_else(|| {
            env::var_os("FFMPEG_PATH")
                .filter(|v| !v.is_empty())
                .map(|v| (FfmpegOrigin::EnvVar, PathBuf::from(v)))
        });

    let found = match configured {
        Some((origin, location)) => {
            let candidates = location_candidates(&location);
            first_working(candidates.clone(), runs).ok_or_else(|| {
                // Report the executable that failed to run, if there was one
                let path = candidates
                    .into_iter()
                    .find(|c| c.is_file())
                    .unwrap_or(location);
                Error::FfmpegNotRunnable { path, origin }
            })?
        }
        None => first_working(path_candidates(env::var_os("PATH").as_deref()), runs)
            .ok_or(Error::FfmpegNotFound)?,
    };

    Ok(std::path::absolute(&found).unwrap_or(found))
}

#[cfg(test)]
#[path = "locate_tests.rs"]
mod tests;
