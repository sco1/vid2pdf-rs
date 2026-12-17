use std::{ffi::OsStr, process::Command};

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
