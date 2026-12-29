#![cfg_attr(not(windows), allow(dead_code))]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    eprintln!("Mesmer only runs on Windows.");
}

#[cfg(windows)]
mod windows_app {
    use std::ffi::c_void;
    use std::fs;
    use std::io::{self, BufRead};
    use std::mem::{size_of, zeroed};
    use std::path::PathBuf;
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, AtomicUsize, Ordering};
    use std::sync::{mpsc, Mutex, OnceLock};
    use std::thread;
    use std::time::Duration;

    type Bool = i32;
    type Dword = u32;
    type Hwnd = *mut c_void;
    type Hmonitor = *mut c_void;
    type Hinstance = *mut c_void;
    type Hicon = *mut c_void;
    type Hcursor = *mut c_void;
    type Hbrush = *mut c_void;
    type Hmenu = *mut c_void;
    type Hdc = *mut c_void;
    type Hgdiobj = *mut c_void;
    type Lparam = isize;
    type LongPtr = isize;

    const GWL_STYLE: i32 = -16;
    const GWL_EXSTYLE: i32 = -20;
    const GW_OWNER: u32 = 4;
    const MONITOR_DEFAULTTONEAREST: u32 = 2;
    const WM_HOTKEY: u32 = 0x0312;
    const PM_REMOVE: u32 = 0x0001;
    const MOD_ALT: u32 = 0x0001;
    const MOD_CONTROL: u32 = 0x0002;
    const MOD_NOREPEAT: u32 = 0x4000;
    const VK_F10: u32 = 0x79;
    const VK_F9: u32 = 0x78;
    const PICK_HOTKEY_ID: i32 = 0x4746;
    const OPTIONS_HOTKEY_ID: i32 = 0x4747;
    const WM_APP_TRAY: u32 = 0x8001;
    const WM_LBUTTONDBLCLK: u32 = 0x0203;
    const WM_RBUTTONUP: u32 = 0x0205;
    const WM_SETICON: u32 = 0x0080;
    const WM_PAINT: u32 = 0x000F;
    const WM_CLOSE: u32 = 0x0010;
    const WM_COMMAND: u32 = 0x0111;
    const WM_DRAWITEM: u32 = 0x002B;
    const WM_CTLCOLOREDIT: u32 = 0x0133;
    const WM_SETFONT: u32 = 0x0030;
    const WM_DPICHANGED: u32 = 0x02E0;
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    const SW_HIDE: i32 = 0;
    const SW_SHOW: i32 = 5;
    const MF_STRING: u32 = 0;
    const TPM_RIGHTBUTTON: u32 = 0x0002;
    const TPM_RETURNCMD: u32 = 0x0100;
    const NIM_ADD: u32 = 0;
    const NIM_DELETE: u32 = 2;
    const NIF_MESSAGE: u32 = 1;
    const NIF_ICON: u32 = 2;
    const NIF_TIP: u32 = 4;
    const IDI_APPLICATION: usize = 32512;
    const STD_OUTPUT_HANDLE: i32 = -11;
    const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
    const WS_OVERLAPPEDWINDOW_U32: u32 = 0x00CF_0000;
    const WS_VISIBLE_U32: u32 = 0x1000_0000;
    const TRANSPARENT: i32 = 1;
    const FW_BOLD: i32 = 700;
    const MB_OK: u32 = 0;
    const MB_ICONERROR: u32 = 0x0000_0010;
    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    const DWMWA_USE_IMMERSIVE_DARK_MODE_OLD: u32 = 19;
    const DWMWA_BORDER_COLOR: u32 = 34;
    const DWMWA_CAPTION_COLOR: u32 = 35;
    const DWMWA_TEXT_COLOR: u32 = 36;
    const WS_CHILD_U32: u32 = 0x4000_0000;
    const ES_CENTER: u32 = 0x0001;
    const ES_NUMBER: u32 = 0x2000;
    const ES_AUTOHSCROLL: u32 = 0x0080;
    const WIDTH_EDIT_ID: usize = 1001;
    const HEIGHT_EDIT_ID: usize = 1002;
    const APPLY_BUTTON_ID: usize = 1003;
    const BS_OWNERDRAW: u32 = 0x000B;
    const ODS_SELECTED: u32 = 0x0001;
    const MM_ANISOTROPIC: i32 = 8;

    const WS_CAPTION: isize = 0x00C0_0000;
    const WS_THICKFRAME: isize = 0x0004_0000;
    const WS_SYSMENU: isize = 0x0008_0000;
    const WS_MINIMIZEBOX: isize = 0x0002_0000;
    const WS_MAXIMIZEBOX: isize = 0x0001_0000;
    const WS_POPUP: isize = 0x8000_0000u32 as isize;
    const FRAME_BITS: isize =
        WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;

    const SW_RESTORE: i32 = 9;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_FRAMECHANGED: u32 = 0x0020;
    const SWP_SHOWWINDOW: u32 = 0x0040;

    // Available since Windows 10 1607. A failure is harmless; physical pixel APIs are
    // still used where Windows permits it.
    const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: isize = -4;

    #[repr(C)]
    #[derive(Clone, Copy, Debug, Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    impl Rect {
        fn width(self) -> i32 {
            self.right - self.left
        }
        fn height(self) -> i32 {
            self.bottom - self.top
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct WindowPlacement {
        length: u32,
        flags: u32,
        show_cmd: u32,
        min_position: Point,
        max_position: Point,
        normal_position: Rect,
    }

    #[repr(C)]
    struct MonitorInfo {
        cb_size: u32,
        monitor: Rect,
        work: Rect,
        flags: u32,
    }

    #[repr(C)]
    struct Message {
        hwnd: Hwnd,
        message: u32,
        w_param: usize,
        l_param: isize,
        time: u32,
        point_x: i32,
        point_y: i32,
        private: u32,
    }

    #[repr(C)]
    struct WindowClass {
        size: u32,
        style: u32,
        wnd_proc: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize>,
        class_extra: i32,
        window_extra: i32,
        instance: Hinstance,
        icon: Hicon,
        cursor: Hcursor,
        background: Hbrush,
        menu_name: *const u16,
        class_name: *const u16,
        icon_small: Hicon,
    }

    #[repr(C)]
    struct NotifyIconData {
        size: u32,
        hwnd: Hwnd,
        id: u32,
        flags: u32,
        callback_message: u32,
        icon: Hicon,
        tip: [u16; 128],
        state: u32,
        state_mask: u32,
        info: [u16; 256],
        timeout_or_version: u32,
        info_title: [u16; 64],
        info_flags: u32,
        guid: [u8; 16],
        balloon_icon: Hicon,
    }

    #[repr(C)]
    struct PaintStruct {
        hdc: Hdc,
        erase: Bool,
        paint: Rect,
        restore: Bool,
        inc_update: Bool,
        reserved: [u8; 32],
    }

    #[repr(C)]
    struct DrawItemStruct {
        control_type: u32,
        control_id: u32,
        item_id: u32,
        item_action: u32,
        item_state: u32,
        item_hwnd: Hwnd,
        hdc: Hdc,
        rect: Rect,
        item_data: usize,
    }

    static EXIT_REQUESTED: AtomicBool = AtomicBool::new(false);
    static UI_HWND: AtomicIsize = AtomicIsize::new(0);
    static UI_MODE: AtomicUsize = AtomicUsize::new(0);
    static UI_TARGET: OnceLock<Mutex<String>> = OnceLock::new();
    static CONFIG_WIDTH: AtomicI32 = AtomicI32::new(3200);
    static CONFIG_HEIGHT: AtomicI32 = AtomicI32::new(1800);
    static OPTIONS_VISIBLE: AtomicBool = AtomicBool::new(false);
    static CONTROL_BRUSH: AtomicIsize = AtomicIsize::new(0);
    static CONTROL_FONT: AtomicIsize = AtomicIsize::new(0);

    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(
            callback: unsafe extern "system" fn(Hwnd, Lparam) -> Bool,
            data: Lparam,
        ) -> Bool;
        fn IsWindow(hwnd: Hwnd) -> Bool;
        fn IsWindowVisible(hwnd: Hwnd) -> Bool;
        fn GetWindow(hwnd: Hwnd, command: u32) -> Hwnd;
        fn GetWindowTextLengthW(hwnd: Hwnd) -> i32;
        fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, count: i32) -> i32;
        fn GetDlgItem(hwnd: Hwnd, id: i32) -> Hwnd;
        fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut Dword) -> Dword;
        fn GetWindowRect(hwnd: Hwnd, rect: *mut Rect) -> Bool;
        fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> Bool;
        fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> LongPtr;
        fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: LongPtr) -> LongPtr;
        fn SetWindowPos(
            hwnd: Hwnd,
            insert_after: Hwnd,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> Bool;
        fn GetDpiForWindow(hwnd: Hwnd) -> u32;
        fn ShowWindow(hwnd: Hwnd, command: i32) -> Bool;
        fn GetWindowPlacement(hwnd: Hwnd, placement: *mut WindowPlacement) -> Bool;
        fn SetWindowPlacement(hwnd: Hwnd, placement: *const WindowPlacement) -> Bool;
        fn MonitorFromWindow(hwnd: Hwnd, flags: Dword) -> Hmonitor;
        fn GetMonitorInfoW(monitor: Hmonitor, info: *mut MonitorInfo) -> Bool;
        fn SetProcessDpiAwarenessContext(value: isize) -> Bool;
        fn GetForegroundWindow() -> Hwnd;
        fn RegisterHotKey(hwnd: Hwnd, id: i32, modifiers: u32, key: u32) -> Bool;
        fn UnregisterHotKey(hwnd: Hwnd, id: i32) -> Bool;
        fn PeekMessageW(message: *mut Message, hwnd: Hwnd, min: u32, max: u32, remove: u32)
            -> Bool;
        fn TranslateMessage(message: *const Message) -> Bool;
        fn DispatchMessageW(message: *const Message) -> isize;
        fn DefWindowProcW(hwnd: Hwnd, message: u32, w_param: usize, l_param: isize) -> isize;
        fn RegisterClassExW(class: *const WindowClass) -> u16;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            title: *const u16,
            style: u32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            parent: Hwnd,
            menu: Hmenu,
            instance: Hinstance,
            param: *mut c_void,
        ) -> Hwnd;
        fn DestroyWindow(hwnd: Hwnd) -> Bool;
        fn LoadIconW(instance: Hinstance, name: *const u16) -> Hicon;
        fn IsIconic(hwnd: Hwnd) -> Bool;
        fn SetForegroundWindow(hwnd: Hwnd) -> Bool;
        fn CreatePopupMenu() -> Hmenu;
        fn AppendMenuW(menu: Hmenu, flags: u32, id: usize, text: *const u16) -> Bool;
        fn TrackPopupMenu(
            menu: Hmenu,
            flags: u32,
            x: i32,
            y: i32,
            reserved: i32,
            hwnd: Hwnd,
            rect: *const Rect,
        ) -> u32;
        fn DestroyMenu(menu: Hmenu) -> Bool;
        fn GetCursorPos(point: *mut Point) -> Bool;
        fn SendMessageW(hwnd: Hwnd, message: u32, w_param: usize, l_param: isize) -> isize;
        fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: Bool) -> Bool;
        fn BeginPaint(hwnd: Hwnd, paint: *mut PaintStruct) -> Hdc;
        fn EndPaint(hwnd: Hwnd, paint: *const PaintStruct) -> Bool;
        fn FillRect(hdc: Hdc, rect: *const Rect, brush: Hbrush) -> i32;
        fn FrameRect(hdc: Hdc, rect: *const Rect, brush: Hbrush) -> i32;
        fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateSolidBrush(color: u32) -> Hbrush;
        fn DeleteObject(object: Hgdiobj) -> Bool;
        fn SetTextColor(hdc: Hdc, color: u32) -> u32;
        fn SetBkColor(hdc: Hdc, color: u32) -> u32;
        fn SetBkMode(hdc: Hdc, mode: i32) -> i32;
        fn CreateFontW(
            height: i32,
            width: i32,
            escapement: i32,
            orientation: i32,
            weight: i32,
            italic: Dword,
            underline: Dword,
            strikeout: Dword,
            charset: Dword,
            output_precision: Dword,
            clip_precision: Dword,
            quality: Dword,
            pitch_and_family: Dword,
            face: *const u16,
        ) -> Hgdiobj;
        fn SelectObject(hdc: Hdc, object: Hgdiobj) -> Hgdiobj;
        fn TextOutW(hdc: Hdc, x: i32, y: i32, text: *const u16, length: i32) -> Bool;
        fn SetMapMode(hdc: Hdc, mode: i32) -> i32;
        fn SetWindowExtEx(hdc: Hdc, x: i32, y: i32, old_size: *mut Point) -> Bool;
        fn SetViewportExtEx(hdc: Hdc, x: i32, y: i32, old_size: *mut Point) -> Bool;
    }

    #[link(name = "shell32")]
    extern "system" {
        fn Shell_NotifyIconW(message: u32, data: *mut NotifyIconData) -> Bool;
    }

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: Hwnd,
            attribute: u32,
            value: *const c_void,
            value_size: u32,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn SetLastError(code: Dword);
        fn GetLastError() -> Dword;
        fn GetConsoleWindow() -> Hwnd;
        fn GetModuleHandleW(name: *const u16) -> Hinstance;
        fn SetConsoleTitleW(title: *const u16) -> Bool;
        fn GetStdHandle(handle: i32) -> *mut c_void;
        fn GetConsoleMode(handle: *mut c_void, mode: *mut u32) -> Bool;
        fn SetConsoleMode(handle: *mut c_void, mode: u32) -> Bool;
    }

    #[derive(Clone, Debug)]
    struct WindowInfo {
        hwnd: usize,
        pid: u32,
        title: String,
        window: Rect,
        client: Rect,
    }

    #[derive(Clone, Copy)]
    struct SavedState {
        hwnd: usize,
        pid: u32,
        style: isize,
        ex_style: isize,
        placement: WindowPlacement,
    }

    unsafe extern "system" fn enum_callback(hwnd: Hwnd, data: Lparam) -> Bool {
        let windows = &mut *(data as *mut Vec<WindowInfo>);
        if IsWindowVisible(hwnd) == 0 || !GetWindow(hwnd, GW_OWNER).is_null() {
            return 1;
        }
        let title_len = GetWindowTextLengthW(hwnd);
        if title_len <= 0 {
            return 1;
        }
        let mut title = vec![0_u16; title_len as usize + 1];
        let copied = GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32);
        if copied <= 0 {
            return 1;
        }
        title.truncate(copied as usize);
        let mut pid = 0;
        let mut window = Rect::default();
        let mut client = Rect::default();
        GetWindowThreadProcessId(hwnd, &mut pid);
        if GetWindowRect(hwnd, &mut window) == 0 || GetClientRect(hwnd, &mut client) == 0 {
            return 1;
        }
        if window.width() < 100 || window.height() < 100 {
            return 1;
        }
        windows.push(WindowInfo {
            hwnd: hwnd as usize,
            pid,
            title: String::from_utf16_lossy(&title),
            window,
            client,
        });
        1
    }

    fn windows() -> Result<Vec<WindowInfo>, String> {
        let mut result = Vec::<WindowInfo>::new();
        let ok = unsafe { EnumWindows(enum_callback, &mut result as *mut _ as isize) };
        if ok == 0 {
            return Err(last_error("EnumWindows"));
        }
        result.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
        Ok(result)
    }

    fn window_title(hwnd: Hwnd) -> String {
        let length = unsafe { GetWindowTextLengthW(hwnd) };
        if length <= 0 {
            return String::new();
        }
        let mut text = vec![0_u16; length as usize + 1];
        let copied = unsafe { GetWindowTextW(hwnd, text.as_mut_ptr(), text.len() as i32) };
        text.truncate(copied.max(0) as usize);
        String::from_utf16_lossy(&text)
    }

    fn last_error(operation: &str) -> String {
        format!("{operation} failed with Windows error {}", unsafe {
            GetLastError()
        })
    }

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(Some(0)).collect()
    }

    fn state_path(pid: u32) -> PathBuf {
        std::env::temp_dir().join(format!("mesmer-{pid}.state"))
    }

    fn settings_path() -> PathBuf {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("Mesmer")
            .join("settings.txt")
    }

    fn load_resolution() -> Option<(i32, i32)> {
        let text = fs::read_to_string(settings_path()).ok()?;
        let mut parts = text.split_whitespace();
        let width = parts.next()?.parse::<i32>().ok()?;
        let height = parts.next()?.parse::<i32>().ok()?;
        if (320..=16384).contains(&width) && (320..=16384).contains(&height) {
            Some((width, height))
        } else {
            None
        }
    }

    fn save_resolution(width: i32, height: i32) -> io::Result<()> {
        let path = settings_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, format!("{width} {height}\n"))
    }

    fn save_state(state: &SavedState) -> io::Result<()> {
        let p = state.placement;
        let text = format!(
            "{} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
            state.hwnd,
            state.pid,
            state.style,
            state.ex_style,
            p.flags,
            p.show_cmd,
            p.min_position.x,
            p.min_position.y,
            p.max_position.x,
            p.max_position.y,
            p.normal_position.left,
            p.normal_position.top,
            p.normal_position.right,
            p.normal_position.bottom
        );
        fs::write(state_path(state.pid), text)
    }

    fn load_state(pid: u32) -> Result<SavedState, String> {
        let text = fs::read_to_string(state_path(pid))
            .map_err(|e| format!("No recovery state for PID {pid}: {e}"))?;
        let values: Vec<i128> = text
            .split_whitespace()
            .map(|v| v.parse::<i128>().map_err(|e| e.to_string()))
            .collect::<Result<_, _>>()?;
        if values.len() != 14 {
            return Err("Recovery state is malformed".into());
        }
        Ok(SavedState {
            hwnd: values[0] as usize,
            pid: values[1] as u32,
            style: values[2] as isize,
            ex_style: values[3] as isize,
            placement: WindowPlacement {
                length: size_of::<WindowPlacement>() as u32,
                flags: values[4] as u32,
                show_cmd: values[5] as u32,
                min_position: Point {
                    x: values[6] as i32,
                    y: values[7] as i32,
                },
                max_position: Point {
                    x: values[8] as i32,
                    y: values[9] as i32,
                },
                normal_position: Rect {
                    left: values[10] as i32,
                    top: values[11] as i32,
                    right: values[12] as i32,
                    bottom: values[13] as i32,
                },
            },
        })
    }

    fn capture(hwnd: Hwnd, pid: u32) -> Result<SavedState, String> {
        let mut placement: WindowPlacement = unsafe { zeroed() };
        placement.length = size_of::<WindowPlacement>() as u32;
        if unsafe { GetWindowPlacement(hwnd, &mut placement) } == 0 {
            return Err(last_error("GetWindowPlacement"));
        }
        Ok(SavedState {
            hwnd: hwnd as usize,
            pid,
            style: unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) },
            ex_style: unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) },
            placement,
        })
    }

    fn set_long(hwnd: Hwnd, index: i32, value: isize) -> Result<(), String> {
        unsafe { SetLastError(0) };
        let previous = unsafe { SetWindowLongPtrW(hwnd, index, value) };
        if previous == 0 {
            let error = unsafe { GetLastError() };
            if error != 0 {
                return Err(format!(
                    "SetWindowLongPtrW failed with Windows error {error}"
                ));
            }
        }
        Ok(())
    }

    fn monitor_rect(hwnd: Hwnd) -> Result<Rect, String> {
        let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
        if monitor.is_null() {
            return Err("Could not find the window's monitor".into());
        }
        let mut info = MonitorInfo {
            cb_size: size_of::<MonitorInfo>() as u32,
            monitor: Rect::default(),
            work: Rect::default(),
            flags: 0,
        };
        if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
            return Err(last_error("GetMonitorInfoW"));
        }
        Ok(info.monitor)
    }

    fn apply_borderless(hwnd: Hwnd, width: i32, height: i32) -> Result<(), String> {
        if unsafe { IsWindow(hwnd) } == 0 {
            return Err("The game window no longer exists".into());
        }
        let bounds = monitor_rect(hwnd)?;
        let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) };
        let borderless = (style & !FRAME_BITS) | WS_POPUP;
        unsafe {
            ShowWindow(hwnd, SW_RESTORE);
        }
        set_long(hwnd, GWL_STYLE, borderless)?;
        // First apply the style and approximate size so Windows recalculates the
        // non-client frame. Some games retain an extended edge even after the
        // ordinary caption and resize frame are removed.
        let ok = unsafe {
            SetWindowPos(
                hwnd,
                null_mut(),
                bounds.left + (bounds.width() - width) / 2,
                bounds.top + (bounds.height() - height) / 2,
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED | SWP_SHOWWINDOW,
            )
        };
        if ok == 0 {
            return Err(last_error("SetWindowPos"));
        }

        // Measure that remaining frame and compensate, making the *client* area
        // exactly the requested resolution.
        let mut client = Rect::default();
        let mut outer = Rect::default();
        if unsafe { GetClientRect(hwnd, &mut client) } == 0
            || unsafe { GetWindowRect(hwnd, &mut outer) } == 0
        {
            return Err(last_error("Measuring the resized window"));
        }
        let outer_width = width + (outer.width() - client.width());
        let outer_height = height + (outer.height() - client.height());
        let x = bounds.left + (bounds.width() - outer_width) / 2;
        let y = bounds.top + (bounds.height() - outer_height) / 2;
        let ok = unsafe {
            SetWindowPos(
                hwnd,
                null_mut(),
                x,
                y,
                outer_width,
                outer_height,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
        };
        if ok == 0 {
            return Err(last_error("Final SetWindowPos"));
        }
        Ok(())
    }

    fn restore(state: SavedState) -> Result<(), String> {
        let hwnd = state.hwnd as Hwnd;
        if unsafe { IsWindow(hwnd) } == 0 {
            let _ = fs::remove_file(state_path(state.pid));
            return Err("That window no longer exists; nothing needs restoring".into());
        }
        let mut current_pid = 0;
        unsafe { GetWindowThreadProcessId(hwnd, &mut current_pid) };
        if current_pid != state.pid {
            return Err(
                "The saved window handle now belongs to another process; refusing to modify it"
                    .into(),
            );
        }
        set_long(hwnd, GWL_STYLE, state.style)?;
        set_long(hwnd, GWL_EXSTYLE, state.ex_style)?;
        if unsafe { SetWindowPlacement(hwnd, &state.placement) } == 0 {
            return Err(last_error("SetWindowPlacement"));
        }
        let ok = unsafe {
            SetWindowPos(
                hwnd,
                null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            )
        };
        if ok == 0 {
            return Err(last_error("SetWindowPos during restore"));
        }
        let _ = fs::remove_file(state_path(state.pid));
        Ok(())
    }

    fn toggle_status_window() {
        let window = UI_HWND.load(Ordering::SeqCst) as Hwnd;
        if window.is_null() {
            return;
        }
        if unsafe { IsWindowVisible(window) } == 0 || unsafe { IsIconic(window) } != 0 {
            unsafe {
                ShowWindow(window, SW_RESTORE);
                SetForegroundWindow(window);
            }
        } else {
            unsafe { ShowWindow(window, SW_HIDE) };
        }
    }

    fn set_status(hwnd: Hwnd, mode: usize, target: &str) {
        UI_MODE.store(mode, Ordering::SeqCst);
        let target_store = UI_TARGET.get_or_init(|| Mutex::new(String::new()));
        if let Ok(mut value) = target_store.lock() {
            *value = target.to_string();
        }
        unsafe { InvalidateRect(hwnd, null_mut(), 1) };
    }

    fn rgb(red: u32, green: u32, blue: u32) -> u32 {
        red | (green << 8) | (blue << 16)
    }

    fn style_title_bar(hwnd: Hwnd) {
        let enabled: i32 = 1;
        let background = rgb(17, 18, 28);
        let foreground = rgb(230, 232, 245);
        unsafe {
            let dark_result = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &enabled as *const _ as *const c_void,
                size_of::<i32>() as u32,
            );
            if dark_result != 0 {
                DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_USE_IMMERSIVE_DARK_MODE_OLD,
                    &enabled as *const _ as *const c_void,
                    size_of::<i32>() as u32,
                );
            }
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_CAPTION_COLOR,
                &background as *const _ as *const c_void,
                size_of::<u32>() as u32,
            );
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                &background as *const _ as *const c_void,
                size_of::<u32>() as u32,
            );
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_TEXT_COLOR,
                &foreground as *const _ as *const c_void,
                size_of::<u32>() as u32,
            );
        }
    }

    unsafe fn draw_text(hdc: Hdc, font: Hgdiobj, color: u32, x: i32, y: i32, text: &str) {
        SelectObject(hdc, font);
        SetTextColor(hdc, color);
        let wide_text: Vec<u16> = text.encode_utf16().collect();
        TextOutW(hdc, x, y, wide_text.as_ptr(), wide_text.len() as i32);
    }

    fn read_resolution_control(parent: Hwnd, id: usize) -> Option<i32> {
        let control = unsafe { GetDlgItem(parent, id as i32) };
        if control.is_null() {
            return None;
        }
        let mut text = [0_u16; 16];
        let length = unsafe { GetWindowTextW(control, text.as_mut_ptr(), text.len() as i32) };
        if length <= 0 {
            return None;
        }
        String::from_utf16_lossy(&text[..length as usize])
            .parse::<i32>()
            .ok()
            .filter(|value| (320..=16384).contains(value))
    }

    fn apply_resolution_controls(hwnd: Hwnd) {
        let Some(width) = read_resolution_control(hwnd, WIDTH_EDIT_ID) else {
            return;
        };
        let Some(height) = read_resolution_control(hwnd, HEIGHT_EDIT_ID) else {
            return;
        };
        CONFIG_WIDTH.store(width, Ordering::SeqCst);
        CONFIG_HEIGHT.store(height, Ordering::SeqCst);
        let _ = save_resolution(width, height);
        unsafe { InvalidateRect(hwnd, null_mut(), 1) };
    }

    fn toggle_options_panel() {
        let hwnd = UI_HWND.load(Ordering::SeqCst) as Hwnd;
        if hwnd.is_null() {
            return;
        }
        let show = !OPTIONS_VISIBLE.fetch_xor(true, Ordering::SeqCst);
        for id in [WIDTH_EDIT_ID, HEIGHT_EDIT_ID, APPLY_BUTTON_ID] {
            let control = unsafe { GetDlgItem(hwnd, id as i32) };
            if !control.is_null() {
                unsafe { ShowWindow(control, if show { SW_SHOW } else { SW_HIDE }) };
            }
        }
        unsafe {
            let dpi = GetDpiForWindow(hwnd).max(96);
            if show {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
            }
            SetWindowPos(
                hwnd,
                null_mut(),
                0,
                0,
                scaled(900, dpi),
                scaled(if show { 500 } else { 420 }, dpi),
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
            InvalidateRect(hwnd, null_mut(), 1);
        }
    }

    fn scaled(value: i32, dpi: u32) -> i32 {
        ((value as i64 * dpi as i64 + 48) / 96) as i32
    }

    unsafe fn layout_controls(hwnd: Hwnd, dpi: u32) {
        for (id, x, y, width, height) in [
            (WIDTH_EDIT_ID, 142, 365, 110, 28),
            (HEIGHT_EDIT_ID, 278, 365, 110, 28),
            (APPLY_BUTTON_ID, 410, 364, 90, 30),
        ] {
            let control = GetDlgItem(hwnd, id as i32);
            if !control.is_null() {
                SetWindowPos(
                    control,
                    null_mut(),
                    scaled(x, dpi),
                    scaled(y, dpi),
                    scaled(width, dpi),
                    scaled(height, dpi),
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }

        let face = wide("Consolas");
        let new_font = CreateFontW(
            -scaled(17, dpi),
            0,
            0,
            0,
            500,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            face.as_ptr(),
        );
        if !new_font.is_null() {
            for id in [WIDTH_EDIT_ID, HEIGHT_EDIT_ID, APPLY_BUTTON_ID] {
                let control = GetDlgItem(hwnd, id as i32);
                if !control.is_null() {
                    SendMessageW(control, WM_SETFONT, new_font as usize, 1);
                }
            }
            let old_font = CONTROL_FONT.swap(new_font as isize, Ordering::SeqCst) as Hgdiobj;
            if !old_font.is_null() {
                DeleteObject(old_font);
            }
        }
    }

    unsafe fn paint_status_window(hwnd: Hwnd) {
        let mut paint: PaintStruct = zeroed();
        let hdc = BeginPaint(hwnd, &mut paint);
        let mut client = Rect::default();
        GetClientRect(hwnd, &mut client);
        let background = CreateSolidBrush(rgb(17, 18, 28));
        FillRect(hdc, &client, background);
        DeleteObject(background as Hgdiobj);
        let dpi = GetDpiForWindow(hwnd).max(96);
        SetMapMode(hdc, MM_ANISOTROPIC);
        SetWindowExtEx(hdc, 96, 96, null_mut());
        SetViewportExtEx(hdc, dpi as i32, dpi as i32, null_mut());
        SetBkMode(hdc, TRANSPARENT);

        let face = wide("Consolas");
        let banner_font = CreateFontW(-17, 0, 0, 0, FW_BOLD, 0, 0, 0, 1, 0, 0, 5, 1, face.as_ptr());
        let heading_font =
            CreateFontW(-25, 0, 0, 0, FW_BOLD, 0, 0, 0, 1, 0, 0, 5, 1, face.as_ptr());
        let body_font = CreateFontW(-18, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 1, face.as_ptr());

        let banner = [
            "███╗   ███╗███████╗███████╗███╗   ███╗███████╗██████╗ ",
            "████╗ ████║██╔════╝██╔════╝████╗ ████║██╔════╝██╔══██╗",
            "██╔████╔██║█████╗  ███████╗██╔████╔██║█████╗  ██████╔╝",
            "██║╚██╔╝██║██╔══╝  ╚════██║██║╚██╔╝██║██╔══╝  ██╔══██╗",
            "██║ ╚═╝ ██║███████╗███████║██║ ╚═╝ ██║███████╗██║  ██║",
            "╚═╝     ╚═╝╚══════╝╚══════╝╚═╝     ╚═╝╚══════╝╚═╝  ╚═╝",
        ];
        let banner_colors = [
            rgb(175, 72, 255),
            rgb(155, 82, 255),
            rgb(125, 100, 255),
            rgb(93, 130, 255),
            rgb(65, 175, 255),
            rgb(45, 220, 255),
        ];
        for (index, line) in banner.iter().enumerate() {
            draw_text(
                hdc,
                banner_font,
                banner_colors[index],
                38,
                24 + index as i32 * 19,
                line,
            );
        }
        draw_text(
            hdc,
            body_font,
            rgb(54, 220, 255),
            40,
            148,
            "borderless windows, exactly where you want them",
        );

        let attached = UI_MODE.load(Ordering::SeqCst) == 1;
        if attached {
            draw_text(
                hdc,
                heading_font,
                rgb(255, 94, 225),
                40,
                202,
                "◆  MESMERIZED",
            );
            let target = UI_TARGET
                .get()
                .and_then(|value| value.lock().ok().map(|text| text.clone()))
                .unwrap_or_default();
            draw_text(hdc, body_font, rgb(230, 232, 245), 41, 249, &target);
            draw_text(
                hdc,
                body_font,
                rgb(150, 155, 180),
                41,
                285,
                "Ctrl + Alt + F10 restores the original window",
            );
        } else {
            draw_text(hdc, heading_font, rgb(65, 235, 155), 40, 202, "●  READY");
            draw_text(
                hdc,
                body_font,
                rgb(230, 232, 245),
                41,
                249,
                "Focus a game, then press Ctrl + Alt + F10",
            );
            let details = UI_TARGET
                .get()
                .and_then(|value| value.lock().ok().map(|text| text.clone()))
                .unwrap_or_else(|| "Target: 3200 × 1800  •  Minimize to tray".to_string());
            draw_text(hdc, body_font, rgb(150, 155, 180), 41, 285, &details);
        }

        let configured_width = CONFIG_WIDTH.load(Ordering::SeqCst);
        let configured_height = CONFIG_HEIGHT.load(Ordering::SeqCst);
        if OPTIONS_VISIBLE.load(Ordering::SeqCst) {
            let accent = CreateSolidBrush(rgb(54, 220, 255));
            let width_frame = Rect {
                left: 139,
                top: 362,
                right: 255,
                bottom: 396,
            };
            let height_frame = Rect {
                left: 275,
                top: 362,
                right: 391,
                bottom: 396,
            };
            FillRect(hdc, &width_frame, accent);
            FillRect(hdc, &height_frame, accent);
            DeleteObject(accent as Hgdiobj);
            draw_text(
                hdc,
                body_font,
                rgb(180, 185, 210),
                41,
                333,
                &format!(
                    "Resolution      ×          Current: {configured_width} × {configured_height}"
                ),
            );
        } else {
            draw_text(
                hdc,
                body_font,
                rgb(180, 185, 210),
                41,
                317,
                &format!("Selected resolution: {configured_width} × {configured_height}"),
            );
            draw_text(
                hdc,
                body_font,
                rgb(105, 110, 138),
                41,
                344,
                "Ctrl + Alt + F9 opens resolution options",
            );
        }

        DeleteObject(banner_font);
        DeleteObject(heading_font);
        DeleteObject(body_font);
        EndPaint(hwnd, &paint);
    }

    unsafe fn draw_apply_button(item: *const DrawItemStruct) {
        if item.is_null() {
            return;
        }
        let item = &*item;
        let pressed = item.item_state & ODS_SELECTED != 0;
        let fill = CreateSolidBrush(if pressed {
            rgb(72, 42, 135)
        } else {
            rgb(112, 54, 205)
        });
        let border = CreateSolidBrush(rgb(54, 220, 255));
        FillRect(item.hdc, &item.rect, fill);
        FrameRect(item.hdc, &item.rect, border);
        DeleteObject(fill as Hgdiobj);
        DeleteObject(border as Hgdiobj);
        SetBkMode(item.hdc, TRANSPARENT);
        let font = CONTROL_FONT.load(Ordering::SeqCst) as Hgdiobj;
        if !font.is_null() {
            SelectObject(item.hdc, font);
        }
        SetTextColor(item.hdc, rgb(240, 242, 255));
        let label: Vec<u16> = "APPLY".encode_utf16().collect();
        let dpi = GetDpiForWindow(item.item_hwnd).max(96);
        TextOutW(
            item.hdc,
            item.rect.left + scaled(22, dpi),
            item.rect.top + scaled(6, dpi),
            label.as_ptr(),
            label.len() as i32,
        );
    }

    unsafe extern "system" fn tray_window_proc(
        hwnd: Hwnd,
        message: u32,
        w_param: usize,
        l_param: isize,
    ) -> isize {
        if message == WM_APP_TRAY {
            match l_param as u32 {
                WM_LBUTTONDBLCLK => toggle_status_window(),
                WM_RBUTTONUP => {
                    let menu = CreatePopupMenu();
                    if !menu.is_null() {
                        let show_hide = wide("Show / Hide Mesmer");
                        let exit = wide("Exit Mesmer");
                        AppendMenuW(menu, MF_STRING, 1, show_hide.as_ptr());
                        AppendMenuW(menu, MF_STRING, 2, exit.as_ptr());
                        let mut point = Point { x: 0, y: 0 };
                        GetCursorPos(&mut point);
                        SetForegroundWindow(hwnd);
                        let command = TrackPopupMenu(
                            menu,
                            TPM_RIGHTBUTTON | TPM_RETURNCMD,
                            point.x,
                            point.y,
                            0,
                            hwnd,
                            null_mut(),
                        );
                        DestroyMenu(menu);
                        if command == 1 {
                            toggle_status_window();
                        } else if command == 2 {
                            EXIT_REQUESTED.store(true, Ordering::SeqCst);
                        }
                    }
                }
                _ => {}
            }
            return 0;
        }
        if message == WM_PAINT {
            paint_status_window(hwnd);
            return 0;
        }
        if message == WM_CLOSE {
            EXIT_REQUESTED.store(true, Ordering::SeqCst);
            return 0;
        }
        if message == WM_DPICHANGED {
            let suggested = &*(l_param as *const Rect);
            SetWindowPos(
                hwnd,
                null_mut(),
                suggested.left,
                suggested.top,
                suggested.right - suggested.left,
                suggested.bottom - suggested.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let dpi = ((w_param >> 16) as u32).max(96);
            layout_controls(hwnd, dpi);
            InvalidateRect(hwnd, null_mut(), 1);
            return 0;
        }
        if message == WM_COMMAND && (w_param & 0xFFFF) == APPLY_BUTTON_ID {
            apply_resolution_controls(hwnd);
            return 0;
        }
        if message == WM_CTLCOLOREDIT {
            let hdc = w_param as Hdc;
            SetTextColor(hdc, rgb(230, 232, 245));
            SetBkColor(hdc, rgb(27, 24, 48));
            return CONTROL_BRUSH.load(Ordering::SeqCst);
        }
        if message == WM_DRAWITEM && w_param == APPLY_BUTTON_ID {
            draw_apply_button(l_param as *const DrawItemStruct);
            return 1;
        }
        DefWindowProcW(hwnd, message, w_param, l_param)
    }

    struct TrayIcon {
        hwnd: Hwnd,
        data: NotifyIconData,
        control_brush: Hbrush,
    }

    impl TrayIcon {
        fn create() -> Result<Self, String> {
            let class_name = wide("MesmerTrayWindow");
            let instance = unsafe { GetModuleHandleW(null_mut()) };
            let app_icon = unsafe { LoadIconW(instance, 1 as *const u16) };
            let class = WindowClass {
                size: size_of::<WindowClass>() as u32,
                style: 0,
                wnd_proc: Some(tray_window_proc),
                class_extra: 0,
                window_extra: 0,
                instance,
                icon: app_icon,
                cursor: null_mut(),
                background: null_mut(),
                menu_name: null_mut(),
                class_name: class_name.as_ptr(),
                icon_small: app_icon,
            };
            if unsafe { RegisterClassExW(&class) } == 0 {
                return Err(last_error("Registering the tray window"));
            }
            let hwnd = unsafe {
                CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    wide("Mesmer • Borderless Window Controller").as_ptr(),
                    WS_OVERLAPPEDWINDOW_U32 | WS_VISIBLE_U32,
                    240,
                    180,
                    900,
                    420,
                    null_mut(),
                    null_mut(),
                    instance,
                    null_mut(),
                )
            };
            if hwnd.is_null() {
                return Err(last_error("Creating the tray window"));
            }
            style_title_bar(hwnd);
            let control_brush = unsafe { CreateSolidBrush(rgb(27, 24, 48)) };
            let control_font = unsafe {
                CreateFontW(
                    -17,
                    0,
                    0,
                    0,
                    500,
                    0,
                    0,
                    0,
                    1,
                    0,
                    0,
                    5,
                    0,
                    wide("Consolas").as_ptr(),
                )
            };
            CONTROL_BRUSH.store(control_brush as isize, Ordering::SeqCst);
            CONTROL_FONT.store(control_font as isize, Ordering::SeqCst);
            let edit_class = wide("EDIT");
            let button_class = wide("BUTTON");
            let width_text = wide(&CONFIG_WIDTH.load(Ordering::SeqCst).to_string());
            let height_text = wide(&CONFIG_HEIGHT.load(Ordering::SeqCst).to_string());
            let apply_text = wide("Apply");
            let control_style = WS_CHILD_U32 | ES_CENTER | ES_NUMBER | ES_AUTOHSCROLL;
            unsafe {
                let width_edit = CreateWindowExW(
                    0,
                    edit_class.as_ptr(),
                    width_text.as_ptr(),
                    control_style,
                    142,
                    365,
                    110,
                    28,
                    hwnd,
                    WIDTH_EDIT_ID as Hmenu,
                    instance,
                    null_mut(),
                );
                let height_edit = CreateWindowExW(
                    0,
                    edit_class.as_ptr(),
                    height_text.as_ptr(),
                    control_style,
                    278,
                    365,
                    110,
                    28,
                    hwnd,
                    HEIGHT_EDIT_ID as Hmenu,
                    instance,
                    null_mut(),
                );
                let apply_button = CreateWindowExW(
                    0,
                    button_class.as_ptr(),
                    apply_text.as_ptr(),
                    WS_CHILD_U32 | BS_OWNERDRAW,
                    410,
                    364,
                    90,
                    30,
                    hwnd,
                    APPLY_BUTTON_ID as Hmenu,
                    instance,
                    null_mut(),
                );
                for control in [width_edit, height_edit, apply_button] {
                    SendMessageW(control, WM_SETFONT, control_font as usize, 1);
                }
                let dpi = GetDpiForWindow(hwnd).max(96);
                layout_controls(hwnd, dpi);
                SetWindowPos(
                    hwnd,
                    null_mut(),
                    0,
                    0,
                    scaled(900, dpi),
                    scaled(420, dpi),
                    SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            UI_HWND.store(hwnd as isize, Ordering::SeqCst);
            let mut data: NotifyIconData = unsafe { zeroed() };
            data.size = size_of::<NotifyIconData>() as u32;
            data.hwnd = hwnd;
            data.id = 1;
            data.flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            data.callback_message = WM_APP_TRAY;
            data.icon = unsafe { LoadIconW(instance, 1 as *const u16) };
            if data.icon.is_null() {
                data.icon = unsafe { LoadIconW(null_mut(), IDI_APPLICATION as *const u16) };
            }
            let tip = wide("Mesmer — Ctrl+Alt+F10 to toggle");
            let count = tip.len().min(data.tip.len());
            data.tip[..count].copy_from_slice(&tip[..count]);
            if unsafe { Shell_NotifyIconW(NIM_ADD, &mut data) } == 0 {
                unsafe {
                    DestroyWindow(hwnd);
                    DeleteObject(control_brush as Hgdiobj);
                    let font = CONTROL_FONT.swap(0, Ordering::SeqCst) as Hgdiobj;
                    if !font.is_null() {
                        DeleteObject(font);
                    }
                }
                CONTROL_BRUSH.store(0, Ordering::SeqCst);
                return Err(last_error("Adding the tray icon"));
            }
            let console = unsafe { GetConsoleWindow() };
            if !console.is_null() {
                unsafe { ShowWindow(console, SW_HIDE) };
            }
            Ok(Self {
                hwnd,
                data,
                control_brush,
            })
        }
    }

    impl Drop for TrayIcon {
        fn drop(&mut self) {
            unsafe {
                Shell_NotifyIconW(NIM_DELETE, &mut self.data);
                DestroyWindow(self.hwnd);
                DeleteObject(self.control_brush as Hgdiobj);
                let font = CONTROL_FONT.swap(0, Ordering::SeqCst) as Hgdiobj;
                if !font.is_null() {
                    DeleteObject(font);
                }
            }
            UI_HWND.store(0, Ordering::SeqCst);
            CONTROL_BRUSH.store(0, Ordering::SeqCst);
        }
    }

    struct Hotkey;

    impl Hotkey {
        fn register() -> Result<Self, String> {
            let ok = unsafe {
                RegisterHotKey(
                    null_mut(),
                    PICK_HOTKEY_ID,
                    MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                    VK_F10,
                )
            };
            if ok == 0 {
                return Err(format!(
                    "Could not register Ctrl+Alt+F10 (Windows error {}). Another app may already use it.",
                    unsafe { GetLastError() }
                ));
            }
            let options_ok = unsafe {
                RegisterHotKey(
                    null_mut(),
                    OPTIONS_HOTKEY_ID,
                    MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                    VK_F9,
                )
            };
            if options_ok == 0 {
                unsafe { UnregisterHotKey(null_mut(), PICK_HOTKEY_ID) };
                return Err(format!(
                    "Could not register Ctrl+Alt+F9 (Windows error {}). Another app may already use it.",
                    unsafe { GetLastError() }
                ));
            }
            Ok(Self)
        }

        fn pressed(&self) -> bool {
            let mut message: Message = unsafe { zeroed() };
            let mut pressed = false;
            while unsafe { PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) } != 0 {
                if message.message == WM_HOTKEY {
                    if message.w_param == PICK_HOTKEY_ID as usize {
                        pressed = true;
                    } else if message.w_param == OPTIONS_HOTKEY_ID as usize {
                        toggle_options_panel();
                    }
                } else {
                    unsafe {
                        TranslateMessage(&message);
                        DispatchMessageW(&message);
                    }
                }
            }
            pressed
        }
    }

    impl Drop for Hotkey {
        fn drop(&mut self) {
            unsafe {
                UnregisterHotKey(null_mut(), PICK_HOTKEY_ID);
                UnregisterHotKey(null_mut(), OPTIONS_HOTKEY_ID);
            }
        }
    }

    fn initialize_terminal() {
        let title = wide("Mesmer • Borderless Window Controller");
        unsafe { SetConsoleTitleW(title.as_ptr()) };
        let output = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
        let mut mode = 0;
        if !output.is_null() && unsafe { GetConsoleMode(output, &mut mode) } != 0 {
            unsafe { SetConsoleMode(output, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) };
        }
        let console = unsafe { GetConsoleWindow() };
        let instance = unsafe { GetModuleHandleW(null_mut()) };
        let icon = unsafe { LoadIconW(instance, 1 as *const u16) };
        if !console.is_null() && !icon.is_null() {
            unsafe {
                SendMessageW(console, WM_SETICON, ICON_SMALL, icon as isize);
                SendMessageW(console, WM_SETICON, ICON_BIG, icon as isize);
            }
        }
    }

    fn print_banner() {
        println!("\x1b[38;5;141m");
        println!(r"  ███╗   ███╗███████╗███████╗███╗   ███╗███████╗██████╗ ");
        println!(r"  ████╗ ████║██╔════╝██╔════╝████╗ ████║██╔════╝██╔══██╗");
        println!(r"  ██╔████╔██║█████╗  ███████╗██╔████╔██║█████╗  ██████╔╝");
        println!(r"  ██║╚██╔╝██║██╔══╝  ╚════██║██║╚██╔╝██║██╔══╝  ██╔══██╗");
        println!(r"  ██║ ╚═╝ ██║███████╗███████║██║ ╚═╝ ██║███████╗██║  ██║");
        println!(r"  ╚═╝     ╚═╝╚══════╝╚══════╝╚═╝     ╚═╝╚══════╝╚═╝  ╚═╝");
        println!("\x1b[38;5;45m        borderless windows, exactly where you want them\x1b[0m\n");
    }

    fn pick_and_run(width: i32, height: i32) -> Result<(), String> {
        CONFIG_WIDTH.store(width, Ordering::SeqCst);
        CONFIG_HEIGHT.store(height, Ordering::SeqCst);
        let tray = TrayIcon::create()?;
        let hotkey = Hotkey::register()?;
        let console = unsafe { GetConsoleWindow() };
        let ready_details = "Minimize to keep Mesmer available in the tray and taskbar";
        set_status(tray.hwnd, 0, &ready_details);
        print_banner();
        println!(
            "  \x1b[38;5;82m● READY\x1b[0m   Focus a game, then press \x1b[1mCtrl+Alt+F10\x1b[0m"
        );
        println!("            Target resolution: \x1b[1m{width} × {height}\x1b[0m");
        println!("            Minimize this window to send Mesmer to the tray.\n");

        loop {
            let hwnd = loop {
                if EXIT_REQUESTED.load(Ordering::SeqCst) {
                    return Ok(());
                }
                if hotkey.pressed() {
                    let candidate = unsafe { GetForegroundWindow() };
                    if candidate.is_null() || candidate == console || candidate == tray.hwnd {
                        println!("Mesmer itself was selected. Focus the game and try again.");
                    } else {
                        let title = window_title(candidate);
                        if title.is_empty() {
                            println!("That window has no title. Focus the game and try again.");
                        } else {
                            break candidate;
                        }
                    }
                }
                thread::sleep(Duration::from_millis(25));
            };

            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
            let title = window_title(hwnd);
            let state = capture(hwnd, pid)?;
            save_state(&state).map_err(|e| format!("Could not save recovery state: {e}"))?;
            let width = CONFIG_WIDTH.load(Ordering::SeqCst);
            let height = CONFIG_HEIGHT.load(Ordering::SeqCst);
            if let Err(error) = apply_borderless(hwnd, width, height) {
                let _ = restore(state);
                return Err(error);
            }
            set_status(tray.hwnd, 1, &format!("{title}  •  PID {pid}"));

            println!("  \x1b[38;5;213m◆ MESMERIZED\x1b[0m   {title}");
            println!("                 PID {pid} • {width} × {height}");
            println!("                 Ctrl+Alt+F10 restores it.\n");
            let mut window_closed = false;
            let mut exit_after_restore = false;
            loop {
                if EXIT_REQUESTED.load(Ordering::SeqCst) {
                    exit_after_restore = true;
                    break;
                }
                if hotkey.pressed() {
                    break;
                }
                if unsafe { IsWindow(hwnd) } == 0 {
                    let _ = fs::remove_file(state_path(pid));
                    println!("The game window closed.");
                    window_closed = true;
                    break;
                }
                let mut client = Rect::default();
                let current_style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) };
                let desired_width = CONFIG_WIDTH.load(Ordering::SeqCst);
                let desired_height = CONFIG_HEIGHT.load(Ordering::SeqCst);
                unsafe { GetClientRect(hwnd, &mut client) };
                if client.width() != desired_width
                    || client.height() != desired_height
                    || current_style & FRAME_BITS != 0
                {
                    apply_borderless(hwnd, desired_width, desired_height)?;
                }
                thread::sleep(Duration::from_millis(100));
            }

            if !window_closed {
                restore(state)?;
                println!("  \x1b[38;5;45m◇ RESTORED\x1b[0m   {title}");
            }
            set_status(tray.hwnd, 0, &ready_details);
            if exit_after_restore {
                return Ok(());
            }
            println!("  \x1b[38;5;82m● READY\x1b[0m      Focus a window and press Ctrl+Alt+F10.\n");
        }
    }

    fn parse_i32(value: Option<&String>, name: &str) -> Result<i32, String> {
        let n = value
            .ok_or_else(|| format!("Missing {name}"))?
            .parse::<i32>()
            .map_err(|_| format!("Invalid {name}"))?;
        if n < 320 || n > 16384 {
            return Err(format!("{name} must be between 320 and 16384"));
        }
        Ok(n)
    }

    fn parse_u32(value: Option<&String>, name: &str) -> Result<u32, String> {
        value
            .ok_or_else(|| format!("Missing {name}"))?
            .parse::<u32>()
            .map_err(|_| format!("Invalid {name}"))
    }

    fn usage() {
        println!("Mesmer 0.5.4\n");
        println!("Usage:");
        println!("  mesmer");
        println!("  mesmer pick [--width 3200] [--height 1800]");
        println!("  mesmer list");
        println!("  mesmer run --pid PID [--width 3200] [--height 1800]");
        println!("  mesmer restore --pid PID");
        println!("\nWith no command, focus a game and press Ctrl+Alt+F10.");
        println!("The PID-based commands remain available for troubleshooting.");
    }

    fn option(args: &[String], name: &str) -> Option<String> {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    }

    fn run() -> Result<(), String> {
        initialize_terminal();
        unsafe {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        let args: Vec<String> = std::env::args().skip(1).collect();
        match args.first().map(String::as_str) {
            None | Some("pick") => {
                let saved = load_resolution().unwrap_or((3200, 1800));
                let width = match option(&args, "--width") {
                    Some(value) => parse_i32(Some(&value), "--width")?,
                    None => saved.0,
                };
                let height = match option(&args, "--height") {
                    Some(value) => parse_i32(Some(&value), "--height")?,
                    None => saved.1,
                };
                pick_and_run(width, height)?;
            }
            Some("list") => {
                println!(
                    "{:<8} {:<18} {:<13} {}",
                    "PID", "CLIENT", "POSITION", "TITLE"
                );
                for w in windows()? {
                    println!(
                        "{:<8} {:>5}x{:<10} {:>5},{:<7} {}",
                        w.pid,
                        w.client.width(),
                        w.client.height(),
                        w.window.left,
                        w.window.top,
                        w.title
                    );
                }
            }
            Some("run") => {
                let pid = parse_u32(option(&args, "--pid").as_ref(), "--pid")?;
                let width = option(&args, "--width").map(|v| vec![v]);
                let height = option(&args, "--height").map(|v| vec![v]);
                let width = match width {
                    Some(v) => parse_i32(v.first(), "--width")?,
                    None => 3200,
                };
                let height = match height {
                    Some(v) => parse_i32(v.first(), "--height")?,
                    None => 1800,
                };
                let candidates: Vec<_> = windows()?.into_iter().filter(|w| w.pid == pid).collect();
                let target = candidates
                    .into_iter()
                    .max_by_key(|w| w.window.width() as i64 * w.window.height() as i64)
                    .ok_or_else(|| format!("No visible top-level window found for PID {pid}"))?;
                let hwnd = target.hwnd as Hwnd;
                let state = capture(hwnd, pid)?;
                save_state(&state).map_err(|e| format!("Could not save recovery state: {e}"))?;
                apply_borderless(hwnd, width, height)?;
                println!(
                    "Applied {width}x{height} borderless mode to:\n  {} (PID {pid})",
                    target.title
                );
                println!("Press Enter to restore the original window and exit.");
                let (tx, rx) = mpsc::channel();
                thread::spawn(move || {
                    let _ = io::stdin().lock().lines().next();
                    let _ = tx.send(());
                });
                loop {
                    if rx.try_recv().is_ok() {
                        break;
                    }
                    if unsafe { IsWindow(hwnd) } == 0 {
                        let _ = fs::remove_file(state_path(pid));
                        println!("The game window closed.");
                        return Ok(());
                    }
                    let mut client = Rect::default();
                    let current_style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) };
                    unsafe {
                        GetClientRect(hwnd, &mut client);
                    }
                    if client.width() != width
                        || client.height() != height
                        || current_style & FRAME_BITS != 0
                    {
                        apply_borderless(hwnd, width, height)?;
                    }
                    thread::sleep(Duration::from_millis(750));
                }
                restore(state)?;
                println!("Original window restored.");
            }
            Some("restore") => {
                let pid = parse_u32(option(&args, "--pid").as_ref(), "--pid")?;
                restore(load_state(pid)?)?;
                println!("Original window restored for PID {pid}.");
            }
            Some("help") | Some("--help") | Some("-h") => usage(),
            Some(command) => return Err(format!("Unknown command: {command}")),
        }
        Ok(())
    }

    pub fn main() {
        if let Err(error) = run() {
            eprintln!("Error: {error}");
            let message = wide(&error);
            let caption = wide("Mesmer could not start");
            unsafe {
                MessageBoxW(
                    null_mut(),
                    message.as_ptr(),
                    caption.as_ptr(),
                    MB_OK | MB_ICONERROR,
                );
            }
            std::process::exit(1);
        }
    }
}

#[cfg(windows)]
fn main() {
    windows_app::main();
}
