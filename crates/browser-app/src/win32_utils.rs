use raw_window_handle::{HasWindowHandle, RawWindowHandle};

#[cfg(target_os = "windows")]
pub fn hwnd_from_frame(frame: &eframe::Frame) -> Option<isize> {
    let handle = frame.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

#[cfg(not(target_os = "windows"))]
pub fn hwnd_from_frame(_frame: &eframe::Frame) -> Option<isize> {
    None
}

#[cfg(target_os = "windows")]
mod win32 {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct RECT {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }

    #[repr(C)]
    pub struct MONITORINFO {
        pub cb_size: u32,
        pub rc_monitor: RECT,
        pub rc_work: RECT,
        pub dw_flags: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    pub struct PROCESS_MEMORY_COUNTERS {
        pub cb: u32,
        pub page_fault_count: u32,
        pub peak_working_set_size: usize,
        pub working_set_size: usize,
        pub quota_peak_paged_pool_usage: usize,
        pub quota_paged_pool_usage: usize,
        pub quota_peak_non_paged_pool_usage: usize,
        pub quota_non_paged_pool_usage: usize,
        pub pagefile_usage: usize,
        pub peak_pagefile_usage: usize,
    }

    pub const WM_NCLBUTTONDOWN: u32 = 0x00A1;
    pub const HTCAPTION: usize = 2;
    pub const MONITOR_DEFAULTTONEAREST: u32 = 2;
    pub const SW_RESTORE: i32 = 9;
    pub const SW_MAXIMIZE: i32 = 3;
    pub const SW_MINIMIZE: i32 = 6;
    pub const SWP_NOZORDER: u32 = 0x0004;
    pub const SWP_SHOWWINDOW: u32 = 0x0040;
    pub const VK_LWIN: i32 = 0x5B;
    pub const VK_RWIN: i32 = 0x5C;

    extern "system" {
        pub fn SetFocus(hwnd: isize) -> isize;
        pub fn ReleaseCapture() -> i32;
        pub fn SendMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
        pub fn GetClientRect(hwnd: isize, lp_rect: *mut RECT) -> i32;
        pub fn CreateRectRgn(x1: i32, y1: i32, x2: i32, y2: i32) -> isize;
        pub fn SetWindowRgn(hwnd: isize, hrgn: isize, redraw: i32) -> i32;
        pub fn EnumChildWindows(
            hwnd_parent: isize,
            lp_enum_func: unsafe extern "system" fn(isize, isize) -> i32,
            lparam: isize,
        ) -> i32;
        pub fn MonitorFromWindow(hwnd: isize, dw_flags: u32) -> isize;
        pub fn GetMonitorInfoW(hmonitor: isize, lpmi: *mut MONITORINFO) -> i32;
        pub fn SetWindowPos(
            hwnd: isize,
            hwnd_insert_after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            uflags: u32,
        ) -> i32;
        pub fn ShowWindow(hwnd: isize, n_cmd_show: i32) -> i32;
        pub fn IsZoomed(hwnd: isize) -> i32;
        pub fn GetAsyncKeyState(vkey: i32) -> i16;
        pub fn GetCurrentProcess() -> *mut c_void;
        pub fn SetProcessWorkingSetSize(
            h_process: *mut c_void,
            dw_minimum_working_set_size: usize,
            dw_maximum_working_set_size: usize,
        ) -> i32;
        pub fn K32GetProcessMemoryInfo(
            process: *mut c_void,
            ppsmem_counters: *mut PROCESS_MEMORY_COUNTERS,
            cb: u32,
        ) -> i32;
    }

    pub unsafe extern "system" fn clip_child_cb(child_hwnd: isize, lparam: isize) -> i32 {
        let clip_left = lparam as i32;
        if clip_left <= 0 {
            SetWindowRgn(child_hwnd, 0, 1);
        } else {
            let mut r = RECT::default();
            if GetClientRect(child_hwnd, &mut r) != 0 {
                let w = (r.right - r.left).max(1);
                let h = (r.bottom - r.top).max(1);
                let rgn = CreateRectRgn(clip_left.min(w), 0, w, h);
                if rgn != 0 {
                    // Ownership of rgn transfers to Windows when SetWindowRgn succeeds
                    SetWindowRgn(child_hwnd, rgn, 1);
                }
            }
        }
        1
    }
}

#[cfg(target_os = "windows")]
pub fn reclaim_keyboard_focus(hwnd: isize) {
    unsafe {
        win32::SetFocus(hwnd);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn reclaim_keyboard_focus(_hwnd: isize) {}

/// Native Windows titlebar drag (works even when WebView2 had focus, and supports Windows Aero Snap!).
#[cfg(target_os = "windows")]
pub fn start_window_drag(hwnd: isize) {
    unsafe {
        win32::SetFocus(hwnd);
        win32::ReleaseCapture();
        win32::SendMessageW(hwnd, win32::WM_NCLBUTTONDOWN, win32::HTCAPTION, 0);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn start_window_drag(_hwnd: isize) {}

/// Clips the left `clip_left_px` pixels of child WebView2 HWNDs without resizing or reflowing the page.
#[cfg(target_os = "windows")]
pub fn clip_child_webviews_left(parent_hwnd: isize, clip_left_px: i32) {
    unsafe {
        win32::EnumChildWindows(parent_hwnd, win32::clip_child_cb, clip_left_px as isize);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn clip_child_webviews_left(_parent_hwnd: isize, _clip_left_px: i32) {}

#[cfg(target_os = "windows")]
pub fn is_win_key_down() -> bool {
    unsafe {
        (win32::GetAsyncKeyState(win32::VK_LWIN) as u16 & 0x8000) != 0
            || (win32::GetAsyncKeyState(win32::VK_RWIN) as u16 & 0x8000) != 0
    }
}

#[cfg(not(target_os = "windows"))]
pub fn is_win_key_down() -> bool {
    false
}

#[derive(Clone, Copy)]
pub enum SnapDirection {
    Left,
    Right,
    Up,
    Down,
}

#[cfg(target_os = "windows")]
pub fn snap_window(hwnd: isize, dir: SnapDirection) {
    unsafe {
        let mon = win32::MonitorFromWindow(hwnd, win32::MONITOR_DEFAULTTONEAREST);
        let mut mi = win32::MONITORINFO {
            cb_size: std::mem::size_of::<win32::MONITORINFO>() as u32,
            rc_monitor: win32::RECT::default(),
            rc_work: win32::RECT::default(),
            dw_flags: 0,
        };
        if win32::GetMonitorInfoW(mon, &mut mi) == 0 {
            return;
        }
        let w = mi.rc_work.right - mi.rc_work.left;
        let h = mi.rc_work.bottom - mi.rc_work.top;
        let half_w = w / 2;

        match dir {
            SnapDirection::Left => {
                win32::ShowWindow(hwnd, win32::SW_RESTORE);
                win32::SetWindowPos(
                    hwnd,
                    0,
                    mi.rc_work.left,
                    mi.rc_work.top,
                    half_w,
                    h,
                    win32::SWP_NOZORDER | win32::SWP_SHOWWINDOW,
                );
            }
            SnapDirection::Right => {
                win32::ShowWindow(hwnd, win32::SW_RESTORE);
                win32::SetWindowPos(
                    hwnd,
                    0,
                    mi.rc_work.left + half_w,
                    mi.rc_work.top,
                    w - half_w,
                    h,
                    win32::SWP_NOZORDER | win32::SWP_SHOWWINDOW,
                );
            }
            SnapDirection::Up => {
                win32::ShowWindow(hwnd, win32::SW_MAXIMIZE);
            }
            SnapDirection::Down => {
                if win32::IsZoomed(hwnd) != 0 {
                    win32::ShowWindow(hwnd, win32::SW_RESTORE);
                } else {
                    win32::ShowWindow(hwnd, win32::SW_MINIMIZE);
                }
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn snap_window(_hwnd: isize, _dir: SnapDirection) {}

#[cfg(target_os = "windows")]
pub fn trim_windows_working_set() {
    unsafe {
        let _ = win32::SetProcessWorkingSetSize(win32::GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn trim_windows_working_set() {}

#[cfg(target_os = "windows")]
pub fn get_process_memory_mb() -> f64 {
    unsafe {
        let mut counters = win32::PROCESS_MEMORY_COUNTERS::default();
        counters.cb = std::mem::size_of::<win32::PROCESS_MEMORY_COUNTERS>() as u32;
        if win32::K32GetProcessMemoryInfo(win32::GetCurrentProcess(), &mut counters, counters.cb) != 0
        {
            return counters.working_set_size as f64 / (1024.0 * 1024.0);
        }
    }
    0.0
}

#[cfg(not(target_os = "windows"))]
pub fn get_process_memory_mb() -> f64 {
    0.0
}
