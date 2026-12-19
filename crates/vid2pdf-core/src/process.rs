use std::{
    ffi::OsStr,
    io,
    path::Path,
    process::{Command, ExitStatus},
};

use crate::error::{Error, Result};

/// ffmpeg options for every run: no banner, log errors only, and never read stdin.
pub(crate) const FFMPEG_QUIET_ARGS: [&str; 4] = ["-hide_banner", "-loglevel", "error", "-nostdin"];

/// Build a [`Command`] for `program` that opens no console window when this process has none.
///
/// On Windows, a console program started by a process without a console, e.g. a GUI application,
/// opens a console window of its own. When this process has no console, the child is started with
/// `CREATE_NO_WINDOW` to prevent this. When it does have one, the child shares it, so a terminal
/// interrupt still reaches both processes.
///
/// On other platforms, this is [`Command::new`].
pub(crate) fn command(program: impl AsRef<OsStr>) -> Command {
    #[allow(unused_mut, reason = "only modified on Windows")]
    let mut cmd = Command::new(program);

    #[cfg(windows)]
    if !has_console() {
        use std::os::windows::process::CommandExt;

        /// Process creation flag that starts a console program without a console window.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    cmd
}

/// Returns true if this process is attached to a console.
#[cfg(windows)]
fn has_console() -> bool {
    // SAFETY: GetConsoleWindow takes no arguments and only returns a handle, or null if there is
    // no console
    !unsafe { windows_sys::Win32::System::Console::GetConsoleWindow() }.is_null()
}

/// Fail with [`Error::SourceNotFound`] unless `source` is an existing file.
///
/// Checked before ffmpeg is started, as ffmpeg's own error for a missing input is less clear.
pub(crate) fn require_source(source: &Path) -> Result<()> {
    if source.is_file() {
        Ok(())
    } else {
        Err(Error::SourceNotFound(source.to_path_buf()))
    }
}

/// Map a failure to start the ffmpeg at `ffmpeg_exe` to [`Error::FfmpegLaunch`].
pub(crate) fn launch_error(ffmpeg_exe: &Path) -> impl FnOnce(io::Error) -> Error {
    move |source| Error::FfmpegLaunch {
        path: ffmpeg_exe.to_path_buf(),
        source,
    }
}

/// Check how an ffmpeg run that should have written output ended.
///
/// An empty output is reported as [`Error::NoFramesExtracted`] even if ffmpeg failed, since ffmpeg
/// exits with an error. Otherwise an unsuccessful exit is [`Error::FfmpegFailed`].
///
/// `stderr` is kept with the error.
pub(crate) fn check_ffmpeg_output(wrote_any: bool, status: ExitStatus, stderr: &str) -> Result<()> {
    let stderr = || stderr.trim().to_owned();
    if !wrote_any {
        return Err(Error::NoFramesExtracted { stderr: stderr() });
    }
    if !status.success() {
        return Err(Error::FfmpegFailed {
            status,
            stderr: stderr(),
        });
    }
    Ok(())
}

#[cfg(test)]
#[path = "process_tests.rs"]
mod tests;
