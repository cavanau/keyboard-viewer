use crate::config::{DockPosition, GlyphMode};

/// Commands sent from the system tray icon thread to the GPUI app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayCommand {
    ToggleClickThrough,
    ToggleAlwaysOnTop,
    ToggleVisible,
    ShowAndFocus,
    SetGlyphMode(GlyphMode),
    Dock(DockPosition),
    OpenSettings,
    Quit,
}

#[derive(Clone, Copy, Debug)]
pub struct TrayState {
    pub click_through: bool,
    pub always_on_top: bool,
    pub visible: bool,
    pub glyph_mode: GlyphMode,
}

#[cfg(target_os = "windows")]
#[allow(clippy::upper_case_acronyms)]
mod win {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicIsize, Ordering};
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::sync::{Arc, Mutex};

    use gpui::Window;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    use super::{TrayCommand, TrayState};
    use crate::config::{DockPosition, GlyphMode};
    use crate::layout::ROWS_60;

    pub const SW_HIDE: i32 = 0;
    pub const SW_SHOW: i32 = 5;
    pub const SW_SHOWNOACTIVATE: i32 = 4;

    pub const WM_DESTROY: u32 = 0x0002;
    pub const WM_SYSCOMMAND: u32 = 0x0112;
    pub const WM_LBUTTONUP: u32 = 0x0202;
    pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
    pub const WM_RBUTTONUP: u32 = 0x0205;
    pub const WM_CONTEXTMENU: u32 = 0x007B;
    pub const WM_USER: u32 = 0x0400;
    pub const WM_TRAY_CALLBACK: u32 = WM_USER + 1;
    pub const WM_TRAY_QUIT: u32 = WM_USER + 2;

    pub const SC_MOVE_CAPTION: usize = 0xF012;
    pub const SC_SIZE_BOTTOMRIGHT: usize = 0xF008;

    pub const GWL_EXSTYLE: i32 = -20;
    pub const WS_EX_TRANSPARENT: isize = 0x0000_0020;
    pub const WS_EX_TOOLWINDOW: isize = 0x0000_0080;
    pub const WS_EX_APPWINDOW: isize = 0x0004_0000;
    pub const WS_EX_LAYERED: isize = 0x0008_0000;
    pub const WS_EX_NOACTIVATE: isize = 0x0800_0000;

    pub const HWND_TOPMOST: isize = -1;
    pub const HWND_NOTOPMOST: isize = -2;

    pub const SWP_NOSIZE: u32 = 0x0001;
    pub const SWP_NOMOVE: u32 = 0x0002;
    pub const SWP_NOZORDER: u32 = 0x0004;
    pub const SWP_NOACTIVATE: u32 = 0x0010;
    pub const SWP_FRAMECHANGED: u32 = 0x0020;

    pub const MONITOR_DEFAULTTONEAREST: u32 = 0x0000_0002;

    pub const LWA_ALPHA: u32 = 0x0000_0002;

    pub const NIM_ADD: u32 = 0x0000_0000;
    pub const NIM_DELETE: u32 = 0x0000_0002;
    pub const NIF_MESSAGE: u32 = 0x0000_0001;
    pub const NIF_ICON: u32 = 0x0000_0002;
    pub const NIF_TIP: u32 = 0x0000_0004;

    pub const MF_STRING: u32 = 0x0000_0000;
    pub const MF_CHECKED: u32 = 0x0000_0008;
    pub const MF_POPUP: u32 = 0x0000_0010;
    pub const MF_SEPARATOR: u32 = 0x0000_0800;

    pub const TPM_RIGHTBUTTON: u32 = 0x0002;
    pub const TPM_NONOTIFY: u32 = 0x0080;
    pub const TPM_RETURNCMD: u32 = 0x0100;

    pub const BI_RGB: u32 = 0;
    pub const DIB_RGB_COLORS: u32 = 0;

    const CMD_CLICK_THROUGH: u32 = 1001;
    const CMD_ALWAYS_ON_TOP: u32 = 1002;
    const CMD_TOGGLE_VISIBLE: u32 = 1003;
    const CMD_MODE_MARSHMALLOW: u32 = 1004;
    const CMD_MODE_DUAL: u32 = 1005;
    const CMD_SETTINGS: u32 = 1006;
    const CMD_QUIT: u32 = 1007;
    const CMD_DOCK_TOP_LEFT: u32 = 1101;
    const CMD_DOCK_TOP_MIDDLE: u32 = 1102;
    const CMD_DOCK_TOP_RIGHT: u32 = 1103;
    const CMD_DOCK_MIDDLE_LEFT: u32 = 1104;
    const CMD_DOCK_CENTER: u32 = 1105;
    const CMD_DOCK_MIDDLE_RIGHT: u32 = 1106;
    const CMD_DOCK_BOTTOM_LEFT: u32 = 1107;
    const CMD_DOCK_BOTTOM_MIDDLE: u32 = 1108;
    const CMD_DOCK_BOTTOM_RIGHT: u32 = 1109;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct POINT {
        pub x: i32,
        pub y: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct RECT {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct MONITORINFO {
        pub cb_size: u32,
        pub rc_monitor: RECT,
        pub rc_work: RECT,
        pub dw_flags: u32,
    }

    #[repr(C)]
    pub struct MSG {
        pub hwnd: isize,
        pub message: u32,
        pub wparam: usize,
        pub lparam: isize,
        pub time: u32,
        pub pt: POINT,
        pub lprivate: u32,
    }

    #[repr(C)]
    pub struct WNDCLASSW {
        pub style: u32,
        pub lpfn_wnd_proc: Option<unsafe extern "system" fn(isize, u32, usize, isize) -> isize>,
        pub cb_cls_extra: i32,
        pub cb_wnd_extra: i32,
        pub h_instance: isize,
        pub h_icon: isize,
        pub h_cursor: isize,
        pub hbr_background: isize,
        pub lpsz_menu_name: *const u16,
        pub lpsz_class_name: *const u16,
    }

    #[repr(C)]
    pub struct NOTIFYICONDATAW {
        pub cb_size: u32,
        pub hwnd: isize,
        pub uid: u32,
        pub uflags: u32,
        pub ucallback_message: u32,
        pub hicon: isize,
        pub sz_tip: [u16; 128],
        pub dw_state: u32,
        pub dw_state_mask: u32,
        pub sz_info: [u16; 256],
        pub utimeout_or_version: u32,
        pub sz_info_title: [u16; 64],
        pub dw_info_flags: u32,
        pub guid_item: [u8; 16],
        pub hballoon_icon: isize,
    }

    #[repr(C)]
    pub struct BITMAPINFOHEADER {
        pub bi_size: u32,
        pub bi_width: i32,
        pub bi_height: i32,
        pub bi_planes: u16,
        pub bi_bit_count: u16,
        pub bi_compression: u32,
        pub bi_size_image: u32,
        pub bi_xpels_per_meter: i32,
        pub bi_ypels_per_meter: i32,
        pub bi_clr_used: u32,
        pub bi_clr_important: u32,
    }

    #[repr(C)]
    pub struct ICONINFO {
        pub f_icon: i32,
        pub x_hotspot: u32,
        pub y_hotspot: u32,
        pub hbm_mask: isize,
        pub hbm_color: isize,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn ShowWindow(hwnd: isize, cmd_show: i32) -> i32;
        pub fn SetForegroundWindow(hwnd: isize) -> i32;
        pub fn ReleaseCapture() -> i32;
        pub fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
        pub fn GetWindowLongPtrW(hwnd: isize, index: i32) -> isize;
        pub fn SetWindowLongPtrW(hwnd: isize, index: i32, new_long: isize) -> isize;
        pub fn SetWindowPos(
            hwnd: isize,
            hwnd_insert_after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
        pub fn SetLayeredWindowAttributes(hwnd: isize, cr_key: u32, b_alpha: u8, flags: u32)
        -> i32;
        pub fn GetDpiForWindow(hwnd: isize) -> u32;
        pub fn GetWindowRect(hwnd: isize, lp_rect: *mut RECT) -> i32;
        pub fn MonitorFromWindow(hwnd: isize, dw_flags: u32) -> isize;
        pub fn GetMonitorInfoW(hmonitor: isize, lpmi: *mut MONITORINFO) -> i32;
        pub fn GetAsyncKeyState(vkey: i32) -> i16;
        pub fn GetKeyState(vkey: i32) -> i16;
        pub fn RegisterClassW(lp_wnd_class: *const WNDCLASSW) -> u16;
        pub fn CreateWindowExW(
            dw_ex_style: u32,
            lp_class_name: *const u16,
            lp_window_name: *const u16,
            dw_style: u32,
            x: i32,
            y: i32,
            n_width: i32,
            n_height: i32,
            hwnd_parent: isize,
            hmenu: isize,
            hinstance: isize,
            lpparam: *mut c_void,
        ) -> isize;
        pub fn DestroyWindow(hwnd: isize) -> i32;
        pub fn DefWindowProcW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
        pub fn GetMessageW(
            lp_msg: *mut MSG,
            hwnd: isize,
            msg_filter_min: u32,
            msg_filter_max: u32,
        ) -> i32;
        pub fn TranslateMessage(lp_msg: *const MSG) -> i32;
        pub fn DispatchMessageW(lp_msg: *const MSG) -> isize;
        pub fn PostQuitMessage(exit_code: i32);
        pub fn CreatePopupMenu() -> isize;
        pub fn AppendMenuW(
            hmenu: isize,
            uflags: u32,
            uid_new_item: usize,
            lp_new_item: *const u16,
        ) -> i32;
        pub fn TrackPopupMenu(
            hmenu: isize,
            uflags: u32,
            x: i32,
            y: i32,
            n_reserved: i32,
            hwnd: isize,
            prc_rect: *const c_void,
        ) -> i32;
        pub fn DestroyMenu(hmenu: isize) -> i32;
        pub fn GetCursorPos(lp_point: *mut POINT) -> i32;
        pub fn CreateIconIndirect(piconinfo: *const ICONINFO) -> isize;
        pub fn DestroyIcon(hicon: isize) -> i32;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        pub fn Shell_NotifyIconW(dw_message: u32, lp_data: *const NOTIFYICONDATAW) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn GetModuleHandleW(lp_module_name: *const u16) -> isize;
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        pub fn CreateDIBSection(
            hdc: isize,
            pbmi: *const BITMAPINFOHEADER,
            usage: u32,
            ppv_bits: *mut *mut c_void,
            hsection: isize,
            offset: u32,
        ) -> isize;
        pub fn CreateBitmap(
            n_width: i32,
            n_height: i32,
            n_planes: u32,
            n_bit_count: u32,
            lp_bits: *const c_void,
        ) -> isize;
        pub fn DeleteObject(ho: isize) -> i32;
    }

    pub fn win32_hwnd(window: &Window) -> Option<isize> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        match handle.as_raw() {
            RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
            _ => None,
        }
    }

    pub fn start_window_drag(window: &Window) {
        if let Some(hwnd) = win32_hwnd(window) {
            unsafe {
                ReleaseCapture();
                PostMessageW(hwnd, WM_SYSCOMMAND, SC_MOVE_CAPTION, 0);
            }
            return;
        }
        window.start_window_move();
    }

    pub fn start_window_resize_se(window: &Window) {
        if let Some(hwnd) = win32_hwnd(window) {
            unsafe {
                ReleaseCapture();
                PostMessageW(hwnd, WM_SYSCOMMAND, SC_SIZE_BOTTOMRIGHT, 0);
            }
        }
    }

    pub fn window_hwnd(window: &Window) -> Option<isize> {
        win32_hwnd(window)
    }

    pub fn bring_hwnd_to_front(hwnd: isize) {
        if hwnd != 0 {
            unsafe {
                ShowWindow(hwnd, SW_SHOW);
                SetForegroundWindow(hwnd);
            }
        }
    }

    /// Moves `hwnd` to a predefined anchor within its current monitor's work area.
    pub fn dock_hwnd(hwnd: isize, pos: DockPosition) {
        if hwnd == 0 {
            return;
        }
        unsafe {
            let mut win_rect = RECT::default();
            if GetWindowRect(hwnd, &mut win_rect) == 0 {
                return;
            }
            let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if hmon == 0 {
                return;
            }
            let mut info = MONITORINFO {
                cb_size: std::mem::size_of::<MONITORINFO>() as u32,
                rc_monitor: RECT::default(),
                rc_work: RECT::default(),
                dw_flags: 0,
            };
            if GetMonitorInfoW(hmon, &mut info) == 0 {
                return;
            }

            let work = info.rc_work;
            let work_w = work.right - work.left;
            let work_h = work.bottom - work.top;
            let win_w = win_rect.right - win_rect.left;
            let win_h = win_rect.bottom - win_rect.top;
            let dpi = GetDpiForWindow(hwnd).max(96) as f32;
            let margin = (16.0 * dpi / 96.0).round() as i32;

            let raw_x = match pos {
                DockPosition::TopLeft | DockPosition::MiddleLeft | DockPosition::BottomLeft => {
                    work.left + margin
                }
                DockPosition::TopMiddle | DockPosition::Center | DockPosition::BottomMiddle => {
                    work.left + (work_w - win_w) / 2
                }
                DockPosition::TopRight | DockPosition::MiddleRight | DockPosition::BottomRight => {
                    work.right - win_w - margin
                }
            };

            let raw_y = match pos {
                DockPosition::TopLeft | DockPosition::TopMiddle | DockPosition::TopRight => {
                    work.top + margin
                }
                DockPosition::MiddleLeft | DockPosition::Center | DockPosition::MiddleRight => {
                    work.top + (work_h - win_h) / 2
                }
                DockPosition::BottomLeft
                | DockPosition::BottomMiddle
                | DockPosition::BottomRight => work.bottom - win_h - margin,
            };

            let max_x = (work.right - win_w).max(work.left);
            let max_y = (work.bottom - win_h).max(work.top);
            let x = raw_x.clamp(work.left, max_x);
            let y = raw_y.clamp(work.top, max_y);

            SetWindowPos(
                hwnd,
                0,
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    pub fn set_window_visible(window: &Window, visible: bool, focus: bool) {
        if let Some(hwnd) = win32_hwnd(window) {
            unsafe {
                if visible {
                    ShowWindow(hwnd, if focus { SW_SHOW } else { SW_SHOWNOACTIVATE });
                    if focus {
                        SetForegroundWindow(hwnd);
                    }
                } else {
                    ShowWindow(hwnd, SW_HIDE);
                }
            }
        }
    }

    pub fn apply_window_flags(
        window: &Window,
        always_on_top: bool,
        click_through: bool,
        opacity: f32,
        hide_from_taskbar: bool,
    ) {
        let Some(hwnd) = win32_hwnd(window) else {
            return;
        };
        unsafe {
            let old_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let mut new_style = old_style;

            if hide_from_taskbar {
                new_style |= WS_EX_TOOLWINDOW;
                new_style &= !WS_EX_APPWINDOW;
            } else {
                new_style &= !WS_EX_TOOLWINDOW;
                new_style |= WS_EX_APPWINDOW;
            }

            let needs_layered = click_through || opacity < 0.995;
            if needs_layered {
                new_style |= WS_EX_LAYERED;
            } else {
                new_style &= !WS_EX_LAYERED;
            }

            if click_through {
                new_style |= WS_EX_TRANSPARENT | WS_EX_NOACTIVATE;
            } else {
                new_style &= !(WS_EX_TRANSPARENT | WS_EX_NOACTIVATE);
            }

            let taskbar_flag_changed =
                (old_style & WS_EX_TOOLWINDOW) != (new_style & WS_EX_TOOLWINDOW);

            if taskbar_flag_changed {
                ShowWindow(hwnd, SW_HIDE);
            }

            if new_style != old_style {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_style);
            }

            if needs_layered {
                let alpha = (opacity.clamp(0.35, 1.0) * 255.0).round() as u8;
                SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
            }

            let insert_after = if always_on_top {
                HWND_TOPMOST
            } else {
                HWND_NOTOPMOST
            };
            SetWindowPos(
                hwnd,
                insert_after,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );

            if taskbar_flag_changed {
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
        }
    }

    pub fn poll_pressed_keys() -> (u64, bool) {
        let mut mask = 0u64;
        let mut bit = 0usize;
        unsafe {
            for row in ROWS_60 {
                for key in row {
                    let down = (GetAsyncKeyState(key.vk) as u16 & 0x8000) != 0
                        || key
                            .alt_vk
                            .is_some_and(|vk| (GetAsyncKeyState(vk) as u16 & 0x8000) != 0);
                    if down {
                        mask |= 1u64 << bit;
                    }
                    bit += 1;
                }
            }
            let caps_on = (GetKeyState(0x14) & 1) != 0;
            (mask, caps_on)
        }
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Creates a crisp 16x16 Dalgona-styled keyboard tray icon in memory.
    unsafe fn create_tray_icon() -> isize {
        const SIZE: i32 = 16;
        let bmi = BITMAPINFOHEADER {
            bi_size: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            bi_width: SIZE,
            bi_height: -SIZE, // top-down DIB
            bi_planes: 1,
            bi_bit_count: 32,
            bi_compression: BI_RGB,
            bi_size_image: 0,
            bi_xpels_per_meter: 0,
            bi_ypels_per_meter: 0,
            bi_clr_used: 0,
            bi_clr_important: 0,
        };

        let mut bits: *mut c_void = null_mut();
        let color_bmp = unsafe { CreateDIBSection(0, &bmi, DIB_RGB_COLORS, &mut bits, 0, 0) };
        if color_bmp == 0 || bits.is_null() {
            return 0;
        }

        // BGRA pixels
        let pixels =
            unsafe { std::slice::from_raw_parts_mut(bits as *mut u32, (SIZE * SIZE) as usize) };
        let bg = 0xFF18_1818u32;
        let border = 0xFFF4_E8D0u32; // latte cream
        let key_lit = 0xFFE6_E2D8u32;
        let key_dim = 0xFF7C_7C7Cu32;

        for y in 0..SIZE {
            for x in 0..SIZE {
                let idx = (y * SIZE + x) as usize;
                if !(2..=13).contains(&y) {
                    pixels[idx] = 0x0000_0000; // transparent top/bottom margin
                } else if y == 2 || y == 13 || x == 0 || x == 15 {
                    pixels[idx] = border;
                } else {
                    pixels[idx] = bg;
                }
            }
        }

        // Draw minimal 2-row keycap grid + spacebar inside the 16x12 chassis
        for kx in [2, 5, 8, 11] {
            for dx in 0..2 {
                pixels[(5 * SIZE + kx + dx) as usize] = key_dim;
                pixels[(8 * SIZE + kx + dx) as usize] = if kx == 5 { key_lit } else { key_dim };
            }
        }
        for sx in 4..12 {
            pixels[(11 * SIZE + sx) as usize] = key_dim;
        }

        let mask_bytes = [0u8; 32];
        let mask_bmp =
            unsafe { CreateBitmap(SIZE, SIZE, 1, 1, mask_bytes.as_ptr() as *const c_void) };

        let info = ICONINFO {
            f_icon: 1,
            x_hotspot: 0,
            y_hotspot: 0,
            hbm_mask: mask_bmp,
            hbm_color: color_bmp,
        };
        let hicon = unsafe { CreateIconIndirect(&info) };
        unsafe {
            DeleteObject(color_bmp);
            if mask_bmp != 0 {
                DeleteObject(mask_bmp);
            }
        }
        hicon
    }

    struct TrayThreadContext {
        tx: Sender<TrayCommand>,
        state: Arc<Mutex<TrayState>>,
    }

    static TRAY_CTX: Mutex<Option<TrayThreadContext>> = Mutex::new(None);

    unsafe extern "system" fn tray_wnd_proc(
        hwnd: isize,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize {
        match msg {
            WM_TRAY_CALLBACK => {
                let event = (lparam as u32) & 0xFFFF;
                match event {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                        if let Ok(guard) = TRAY_CTX.lock()
                            && let Some(ctx) = guard.as_ref()
                        {
                            let _ = ctx.tx.send(TrayCommand::ShowAndFocus);
                        }
                    }
                    WM_RBUTTONUP | WM_CONTEXTMENU => {
                        unsafe { show_tray_context_menu(hwnd) };
                    }
                    _ => {}
                }
                0
            }
            WM_TRAY_QUIT => {
                unsafe { DestroyWindow(hwnd) };
                0
            }
            WM_DESTROY => {
                unsafe { PostQuitMessage(0) };
                0
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }

    unsafe fn show_tray_context_menu(hwnd: isize) {
        let state = {
            let Ok(guard) = TRAY_CTX.lock() else {
                return;
            };
            let Some(ctx) = guard.as_ref() else {
                return;
            };
            ctx.state.lock().map(|s| *s).ok()
        };
        let Some(state) = state else {
            return;
        };

        let hmenu = unsafe { CreatePopupMenu() };
        if hmenu == 0 {
            return;
        }

        let append_item = |id: u32, label: &str, checked: bool| {
            let wide = to_wide(label);
            let flags = MF_STRING | if checked { MF_CHECKED } else { 0 };
            unsafe { AppendMenuW(hmenu, flags, id as usize, wide.as_ptr()) };
        };

        append_item(CMD_CLICK_THROUGH, "Click-through", state.click_through);
        append_item(CMD_ALWAYS_ON_TOP, "Always on top", state.always_on_top);
        append_item(
            CMD_TOGGLE_VISIBLE,
            if state.visible {
                "Hide overlay"
            } else {
                "Show overlay"
            },
            false,
        );
        unsafe { AppendMenuW(hmenu, MF_SEPARATOR, 0, null()) };
        append_item(
            CMD_MODE_MARSHMALLOW,
            "Marshmallow (single glyph)",
            state.glyph_mode == GlyphMode::Marshmallow,
        );
        append_item(
            CMD_MODE_DUAL,
            "Dual (latin + russian)",
            state.glyph_mode == GlyphMode::Dual,
        );
        unsafe { AppendMenuW(hmenu, MF_SEPARATOR, 0, null()) };

        let dock_menu = unsafe { CreatePopupMenu() };
        if dock_menu != 0 {
            let append_dock = |id: u32, label: &str| {
                let wide = to_wide(label);
                unsafe { AppendMenuW(dock_menu, MF_STRING, id as usize, wide.as_ptr()) };
            };
            append_dock(CMD_DOCK_TOP_LEFT, "Top Left");
            append_dock(CMD_DOCK_TOP_MIDDLE, "Top Middle");
            append_dock(CMD_DOCK_TOP_RIGHT, "Top Right");
            unsafe { AppendMenuW(dock_menu, MF_SEPARATOR, 0, null()) };
            append_dock(CMD_DOCK_MIDDLE_LEFT, "Middle Left");
            append_dock(CMD_DOCK_CENTER, "Center");
            append_dock(CMD_DOCK_MIDDLE_RIGHT, "Middle Right");
            unsafe { AppendMenuW(dock_menu, MF_SEPARATOR, 0, null()) };
            append_dock(CMD_DOCK_BOTTOM_LEFT, "Bottom Left");
            append_dock(CMD_DOCK_BOTTOM_MIDDLE, "Bottom Middle");
            append_dock(CMD_DOCK_BOTTOM_RIGHT, "Bottom Right");

            let dock_label = to_wide("Dock");
            unsafe { AppendMenuW(hmenu, MF_POPUP, dock_menu as usize, dock_label.as_ptr()) };
        }

        unsafe { AppendMenuW(hmenu, MF_SEPARATOR, 0, null()) };
        append_item(CMD_SETTINGS, "Settings", false);
        append_item(CMD_QUIT, "Quit", false);

        let mut pt = POINT::default();
        unsafe {
            GetCursorPos(&mut pt);
            SetForegroundWindow(hwnd);
        }
        let chosen = unsafe {
            TrackPopupMenu(
                hmenu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
                pt.x,
                pt.y,
                0,
                hwnd,
                null(),
            ) as u32
        };
        unsafe { DestroyMenu(hmenu) };

        let cmd = match chosen {
            CMD_CLICK_THROUGH => Some(TrayCommand::ToggleClickThrough),
            CMD_ALWAYS_ON_TOP => Some(TrayCommand::ToggleAlwaysOnTop),
            CMD_TOGGLE_VISIBLE => Some(TrayCommand::ToggleVisible),
            CMD_MODE_MARSHMALLOW => Some(TrayCommand::SetGlyphMode(GlyphMode::Marshmallow)),
            CMD_MODE_DUAL => Some(TrayCommand::SetGlyphMode(GlyphMode::Dual)),
            CMD_DOCK_TOP_LEFT => Some(TrayCommand::Dock(DockPosition::TopLeft)),
            CMD_DOCK_TOP_MIDDLE => Some(TrayCommand::Dock(DockPosition::TopMiddle)),
            CMD_DOCK_TOP_RIGHT => Some(TrayCommand::Dock(DockPosition::TopRight)),
            CMD_DOCK_MIDDLE_LEFT => Some(TrayCommand::Dock(DockPosition::MiddleLeft)),
            CMD_DOCK_CENTER => Some(TrayCommand::Dock(DockPosition::Center)),
            CMD_DOCK_MIDDLE_RIGHT => Some(TrayCommand::Dock(DockPosition::MiddleRight)),
            CMD_DOCK_BOTTOM_LEFT => Some(TrayCommand::Dock(DockPosition::BottomLeft)),
            CMD_DOCK_BOTTOM_MIDDLE => Some(TrayCommand::Dock(DockPosition::BottomMiddle)),
            CMD_DOCK_BOTTOM_RIGHT => Some(TrayCommand::Dock(DockPosition::BottomRight)),
            CMD_SETTINGS => Some(TrayCommand::OpenSettings),
            CMD_QUIT => Some(TrayCommand::Quit),
            _ => None,
        };

        if let Some(cmd) = cmd
            && let Ok(guard) = TRAY_CTX.lock()
            && let Some(ctx) = guard.as_ref()
        {
            let _ = ctx.tx.send(cmd);
        }
    }

    pub struct TrayHandle {
        tray_hwnd: Arc<AtomicIsize>,
        state: Arc<Mutex<TrayState>>,
    }

    impl TrayHandle {
        pub fn start(initial: TrayState) -> (Self, Receiver<TrayCommand>) {
            let (tx, rx) = mpsc::channel();
            let state = Arc::new(Mutex::new(initial));
            let tray_hwnd = Arc::new(AtomicIsize::new(0));

            if let Ok(mut guard) = TRAY_CTX.lock() {
                *guard = Some(TrayThreadContext {
                    tx,
                    state: Arc::clone(&state),
                });
            }

            let hwnd_slot = Arc::clone(&tray_hwnd);
            std::thread::Builder::new()
                .name("tray-icon".into())
                .spawn(move || unsafe {
                    let hinstance = GetModuleHandleW(null());
                    let class_name = to_wide("KeyboardViewerTrayWindow");
                    let wc = WNDCLASSW {
                        style: 0,
                        lpfn_wnd_proc: Some(tray_wnd_proc),
                        cb_cls_extra: 0,
                        cb_wnd_extra: 0,
                        h_instance: hinstance,
                        h_icon: 0,
                        h_cursor: 0,
                        hbr_background: 0,
                        lpsz_menu_name: null(),
                        lpsz_class_name: class_name.as_ptr(),
                    };
                    RegisterClassW(&wc);

                    let hwnd = CreateWindowExW(
                        0,
                        class_name.as_ptr(),
                        class_name.as_ptr(),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        hinstance,
                        null_mut(),
                    );
                    if hwnd == 0 {
                        return;
                    }
                    hwnd_slot.store(hwnd, Ordering::SeqCst);

                    let hicon = create_tray_icon();
                    let mut tip = [0u16; 128];
                    for (dst, src) in tip.iter_mut().zip("keyboard viewer".encode_utf16()) {
                        *dst = src;
                    }

                    let nid = NOTIFYICONDATAW {
                        cb_size: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                        hwnd,
                        uid: 1,
                        uflags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                        ucallback_message: WM_TRAY_CALLBACK,
                        hicon,
                        sz_tip: tip,
                        dw_state: 0,
                        dw_state_mask: 0,
                        sz_info: [0; 256],
                        utimeout_or_version: 0,
                        sz_info_title: [0; 64],
                        dw_info_flags: 0,
                        guid_item: [0; 16],
                        hballoon_icon: 0,
                    };
                    Shell_NotifyIconW(NIM_ADD, &nid);

                    let mut msg: MSG = std::mem::zeroed();
                    while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }

                    Shell_NotifyIconW(NIM_DELETE, &nid);
                    if hicon != 0 {
                        DestroyIcon(hicon);
                    }
                    hwnd_slot.store(0, Ordering::SeqCst);
                })
                .ok();

            (Self { tray_hwnd, state }, rx)
        }

        pub fn update_state(&self, next: TrayState) {
            if let Ok(mut s) = self.state.lock() {
                *s = next;
            }
        }

        pub fn shutdown(&self) {
            let hwnd = self.tray_hwnd.load(Ordering::SeqCst);
            if hwnd != 0 {
                unsafe {
                    PostMessageW(hwnd, WM_TRAY_QUIT, 0, 0);
                }
            }
        }
    }

    impl Drop for TrayHandle {
        fn drop(&mut self) {
            self.shutdown();
        }
    }
}

#[cfg(target_os = "windows")]
pub use win::{
    TrayHandle, apply_window_flags, bring_hwnd_to_front, dock_hwnd, poll_pressed_keys,
    set_window_visible, start_window_drag, start_window_resize_se, window_hwnd,
};

#[cfg(not(target_os = "windows"))]
pub struct TrayHandle;

#[cfg(not(target_os = "windows"))]
impl TrayHandle {
    pub fn start(_initial: TrayState) -> (Self, std::sync::mpsc::Receiver<TrayCommand>) {
        let (_tx, rx) = std::sync::mpsc::channel();
        (Self, rx)
    }
    pub fn update_state(&self, _next: TrayState) {}
    pub fn shutdown(&self) {}
}

#[cfg(not(target_os = "windows"))]
pub fn start_window_drag(window: &gpui::Window) {
    window.start_window_move();
}

#[cfg(not(target_os = "windows"))]
pub fn start_window_resize_se(_window: &gpui::Window) {}

#[cfg(not(target_os = "windows"))]
pub fn window_hwnd(_window: &gpui::Window) -> Option<isize> {
    None
}

#[cfg(not(target_os = "windows"))]
pub fn bring_hwnd_to_front(_hwnd: isize) {}

#[cfg(not(target_os = "windows"))]
pub fn dock_hwnd(_hwnd: isize, _pos: crate::config::DockPosition) {}

#[cfg(not(target_os = "windows"))]
pub fn set_window_visible(_window: &gpui::Window, _visible: bool, _focus: bool) {}

#[cfg(not(target_os = "windows"))]
pub fn apply_window_flags(
    _window: &gpui::Window,
    _always_on_top: bool,
    _click_through: bool,
    _opacity: f32,
    _hide_from_taskbar: bool,
) {
}

#[cfg(not(target_os = "windows"))]
pub fn poll_pressed_keys() -> (u64, bool) {
    (0, false)
}
