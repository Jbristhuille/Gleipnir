//! Shows errors to a player who has no terminal.

/// Shows an error in a window of the system, when there is no terminal to read it.
#[cfg(windows)]
pub fn show_error(title: &str, message: &str) {
    use std::{io::stderr, os::windows::io::AsRawHandle, ptr::null_mut};
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};

    let has_terminal = !stderr().as_raw_handle().is_null();
    if has_terminal {
        return;
    }

    let to_wide = |text: &str| -> Vec<u16> { text.encode_utf16().chain([0]).collect() };
    let title = to_wide(title);
    let message = to_wide(&format!(
        "Le jeu a rencontré un problème et doit s'arrêter.\n\n{message}"
    ));
    // SAFETY: both texts end with a zero and live until the function returns, and a message box
    // does not need a parent window.
    unsafe {
        MessageBoxW(
            null_mut(),
            message.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(not(windows))]
pub fn show_error(_title: &str, _message: &str) {}

/// Also shows unexpected errors (panics), in addition to their usual description.
pub fn show_panics(title: &str) {
    let title = title.to_owned();
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        default_hook(panic);
        show_error(&title, &panic.to_string());
    }));
}
