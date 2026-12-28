//! The terminal openscrap was started from, on Windows.
//!
//! There openscrap is a program with windows of its own, so Windows opens no console beside them.
//! Such a program is not connected to the terminal it is started from either, and what it prints
//! would be lost. More in `research/windows-terminal.md`.

/// Print to the terminal openscrap was started from, if there is one.
#[cfg(windows)]
pub fn connect() {
    use windows::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
        SetConsoleCtrlHandler, SetStdHandle,
    };

    // SAFETY: these take and give plain values. No other thread runs yet to print meanwhile.
    unsafe {
        // Where the output was sent to a file or another program, it stays going there.
        let sent = [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE].map(|one| (one, GetStdHandle(one)));
        if AttachConsole(ATTACH_PARENT_PROCESS).is_err() {
            // Started from the Start menu or Explorer.
            return;
        }
        for (one, handle) in sent {
            if let Ok(handle) = handle
                && !handle.is_invalid()
            {
                let _ = SetStdHandle(one, handle);
            }
        }
        // The terminal does not wait for openscrap, so a Ctrl+C there is meant for something else.
        // It would end openscrap, with the changes that are not saved.
        let _ = SetConsoleCtrlHandler(None, true);
    }
}

/// Elsewhere a program always has the terminal it was started from.
#[cfg(not(windows))]
pub fn connect() {}
