//! The pointer back over the launcher at the very pixel it left from, on Windows: the window library (winit 0.30) leaves
//! that move out as a repeat while iced has forgotten the pointer since it left, so clicks do nothing until the mouse moves
//! by a pixel. Live on Windows 11: PLAY, the game opened over the launcher and closed, PLAY ignored twice.

/// The two window positions to tell, a pixel beside the pointer and then its own: neither is a repeat of the last one.
/// Beside it to the left, or to the right at the window's left edge, so both are inside the window.
#[cfg(any(windows, test))]
fn told(x: i32, y: i32) -> [(i32, i32); 2] {
    [(if x > 0 { x - 1 } else { x + 1 }, y), (x, y)]
}

/// Tells the launcher's window under the pointer where the pointer is. The mouse itself doesn't move.
#[cfg(windows)]
pub fn say_again() {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowThreadProcessId, PostMessageW, WM_MOUSEMOVE, WindowFromPoint};
    let mut at = POINT { x: 0, y: 0 };
    // SAFETY: plain calls with a valid out-pointer; the window is only used when it is this process's.
    unsafe {
        if GetCursorPos(&mut at) == 0 { return }
        let window = WindowFromPoint(at);
        let mut process = 0;
        if window.is_null() || GetWindowThreadProcessId(window, &mut process) == 0 || process != std::process::id() { return }
        if ScreenToClient(window, &mut at) == 0 { return }
        for (x, y) in told(at.x, at.y) {
            PostMessageW(window, WM_MOUSEMOVE, 0, ((y as u16 as u32) << 16 | x as u16 as u32) as isize);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_pointer_back_at_the_same_pixel_is_told_as_a_move_that_ends_there() {
        for x in [0, 1, 820] {
            let [beside, own] = super::told(x, 523);
            assert_eq!(own, (x, 523));
            assert!(beside != own && beside.0 >= 0 && beside.0.abs_diff(x) == 1);
        }
    }
}
