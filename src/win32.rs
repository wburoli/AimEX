use crate::config::normalize_input_mode;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;
use windows::core::{w, Interface, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HMODULE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D, D3D11_BOX,
    D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_FLAG, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ,
    D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIOutput1, IDXGIOutputDuplication, DXGI_ERROR_ACCESS_LOST,
    DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO,
};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, GetPixel,
    ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS,
    HBITMAP, HDC, HGDIOBJ, SRCCOPY,
};
use windows::Win32::Media::{timeBeginPeriod, timeEndPeriod};
use windows::Win32::System::Console::{
    AllocConsole, AttachConsole, GetConsoleWindow, ATTACH_PARENT_PROCESS,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    mouse_event, GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_MOVE_NOCOALESCE, MOUSEINPUT, VK_F4,
    VK_LBUTTON, VK_MENU, VK_RBUTTON, VK_SHIFT,
};
use windows::Win32::UI::Shell::{
    IsUserAnAdmin, ShellExecuteW, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD,
    NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu,
    DestroyWindow, DispatchMessageW, GetClipCursor, GetCursorInfo, GetCursorPos,
    GetSystemMetrics, GetWindowRect, LoadImageW, PeekMessageW, RegisterClassExW,
    SetForegroundWindow, SetProcessDPIAware, SetWindowDisplayAffinity, ShowWindow,
    TrackPopupMenu, TranslateMessage, CURSORINFO, CURSOR_SHOWING, HICON, IMAGE_ICON,
    LR_DEFAULTSIZE, LR_LOADFROMFILE, MF_SEPARATOR, MF_STRING, MSG, PM_REMOVE, SM_CXSCREEN,
    SM_CYSCREEN, SW_HIDE, SW_SHOWNORMAL, TPM_LEFTALIGN, TPM_RETURNCMD, WDA_EXCLUDEFROMCAPTURE,
    WDA_MONITOR, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP, WM_USER, WNDCLASSEXW,
    WINDOW_EX_STYLE, WINDOW_STYLE,
};

static HIGH_RES_TIMER_ON: AtomicBool = AtomicBool::new(false);

fn to_wide_null(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

pub fn enable_dpi_awareness() {
    unsafe {
        if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2).is_err() {
            let _ = SetProcessDPIAware();
        }
    }
}

pub fn get_process_ram_mb() -> f64 {
    unsafe {
        let mut pmc = PROCESS_MEMORY_COUNTERS {
            cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
            ..Default::default()
        };
        if K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb).as_bool() {
            let mb = pmc.WorkingSetSize as f64 / (1024.0 * 1024.0);
            (mb * 10.0).round() / 10.0
        } else {
            0.0
        }
    }
}

pub fn set_high_res_timer(enabled: bool) {
    let prev = HIGH_RES_TIMER_ON.swap(enabled, Ordering::SeqCst);
    if prev == enabled {
        return;
    }
    unsafe {
        if enabled {
            let _ = timeBeginPeriod(1);
        } else {
            let _ = timeEndPeriod(1);
        }
    }
}

pub fn is_admin() -> bool {
    unsafe { IsUserAnAdmin().as_bool() }
}

pub fn relaunch_as_admin(mode_arg: &str) -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let mut args: Vec<String> = Vec::new();
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let mut skip_next = false;
    for arg in raw_args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if arg == "--mode" {
            skip_next = true;
            continue;
        }
        args.push(arg);
    }
    if matches!(mode_arg, "1" | "2" | "3") {
        args.push("--mode".to_string());
        args.push(mode_arg.to_string());
    }
    let params = args.join(" ");
    let exe_w = to_wide_null(exe.as_os_str());
    let params_w = to_wide_null(OsStr::new(&params));
    let dir_w = exe
        .parent()
        .map(|p| to_wide_null(p.as_os_str()))
        .unwrap_or_else(|| to_wide_null(OsStr::new(".")));

    unsafe {
        let hinst = ShellExecuteW(
            None,
            w!("runas"),
            PCWSTR(exe_w.as_ptr()),
            PCWSTR(params_w.as_ptr()),
            PCWSTR(dir_w.as_ptr()),
            SW_SHOWNORMAL,
        );
        (hinst.0 as usize) > 32
    }
}

pub fn open_url_in_browser(url: &str) {
    let url_w = to_wide_null(OsStr::new(url));
    unsafe {
        let _ = ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(url_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn hide_console_window() {
    unsafe {
        let hwnd = GetConsoleWindow();
        if !hwnd.0.is_null() {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
}

pub fn attach_parent_console() -> bool {
    unsafe {
        if !GetConsoleWindow().0.is_null() {
            return true;
        }
        AttachConsole(ATTACH_PARENT_PROCESS).is_ok()
    }
}

pub fn attach_or_alloc_console() {
    unsafe {
        if GetConsoleWindow().0.is_null() && AttachConsole(ATTACH_PARENT_PROCESS).is_err() {
            let _ = AllocConsole();
        }
    }
}

pub fn apply_window_capture_exclusion(hwnd_raw: isize) -> bool {
    if hwnd_raw == 0 {
        return false;
    }
    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
    unsafe {
        if SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE).is_ok() {
            return true;
        }
        SetWindowDisplayAffinity(hwnd, WDA_MONITOR).is_ok()
    }
}

pub fn get_window_rect_i32(hwnd_raw: isize) -> Option<(i32, i32, i32, i32)> {
    if hwnd_raw == 0 {
        return None;
    }
    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
    let mut r = RECT::default();
    unsafe {
        if GetWindowRect(hwnd, &mut r).is_ok() {
            Some((r.left, r.top, r.right, r.bottom))
        } else {
            None
        }
    }
}

pub fn get_primary_screen_size() -> (i32, i32) {
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN).max(640);
        let h = GetSystemMetrics(SM_CYSCREEN).max(480);
        (w, h)
    }
}

pub fn get_cursor_pos() -> (i32, i32) {
    let mut pt = POINT::default();
    unsafe {
        if GetCursorPos(&mut pt).is_ok() {
            (pt.x, pt.y)
        } else {
            let (w, h) = get_primary_screen_size();
            (w / 2, h / 2)
        }
    }
}

pub fn is_vk_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

pub fn is_f4_down() -> bool {
    is_vk_down(VK_F4.0 as i32)
}

pub fn is_activation_key_down(key: &str) -> bool {
    match key {
        "always" => true,
        "rmb" => is_vk_down(VK_RBUTTON.0 as i32),
        "lmb" => is_vk_down(VK_LBUTTON.0 as i32),
        "x1" => is_vk_down(0x05),
        "x2" => is_vk_down(0x06),
        "shift" => is_vk_down(VK_SHIFT.0 as i32),
        "alt" => is_vk_down(VK_MENU.0 as i32),
        _ => true,
    }
}

pub fn grab_pixel_rgb(x: i32, y: i32) -> Option<(u8, u8, u8)> {
    unsafe {
        let hdc = GetDC(None);
        if hdc.0.is_null() {
            return None;
        }
        let color = GetPixel(hdc, x, y);
        let _ = ReleaseDC(None, hdc);
        if color.0 == 0xFFFFFFFF {
            return None;
        }
        let r = (color.0 & 0xFF) as u8;
        let g = ((color.0 >> 8) & 0xFF) as u8;
        let b = ((color.0 >> 16) & 0xFF) as u8;
        Some((r, g, b))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorSpace {
    ThreeD,
    TwoD,
}

#[derive(Clone, Debug)]
pub struct AimController {
    pub rem_x: f64,
    pub rem_y: f64,
    pub scurve_prog: f64,
    pub last_step_x: i32,
    pub last_step_y: i32,
    pub last_move_ts: Option<Instant>,
    pub last_move_cursor: (i32, i32),
    pub left_held: bool,
}

impl Default for AimController {
    fn default() -> Self {
        Self {
            rem_x: 0.0,
            rem_y: 0.0,
            scurve_prog: 0.0,
            last_step_x: 0,
            last_step_y: 0,
            last_move_ts: None,
            last_move_cursor: (0, 0),
            left_held: false,
        }
    }
}

impl AimController {
    pub fn reset_remainder(&mut self) {
        self.rem_x = 0.0;
        self.rem_y = 0.0;
        self.scurve_prog = 0.0;
        self.last_step_x = 0;
        self.last_step_y = 0;
        self.last_move_ts = None;
        self.last_move_cursor = (0, 0);
    }

    pub fn resolve_cursor_space(&self, center_x: i32, center_y: i32, anchor: &str) -> (CursorSpace, i32, i32) {
        let (cur_x, cur_y) = get_cursor_pos();
        if anchor == "center" {
            return (CursorSpace::ThreeD, center_x, center_y);
        }
        if anchor == "cursor" {
            return (CursorSpace::TwoD, cur_x, cur_y);
        }

        // 1. Hidden system cursor signals 3D mouselook
        unsafe {
            let mut ci = CURSORINFO {
                cbSize: std::mem::size_of::<CURSORINFO>() as u32,
                ..Default::default()
            };
            if GetCursorInfo(&mut ci).is_ok() && (ci.flags.0 & CURSOR_SHOWING.0) == 0 {
                return (CursorSpace::ThreeD, center_x, center_y);
            }

            // 2. Tight ClipCursor rect (<= 32x32) signals pointer lock in 3D camera
            let mut clip = RECT::default();
            if GetClipCursor(&mut clip).is_ok() {
                let cw = clip.right - clip.left;
                let ch = clip.bottom - clip.top;
                if cw > 0 && cw <= 32 && ch > 0 && ch <= 32 {
                    return (
                        CursorSpace::ThreeD,
                        (clip.left + clip.right) / 2,
                        (clip.top + clip.bottom) / 2,
                    );
                }
            }
        }

        // 3. Cursor warped to screen center or remained pinned despite a recent relative move
        if (cur_x - center_x).abs() <= 6 && (cur_y - center_y).abs() <= 6 {
            return (CursorSpace::ThreeD, center_x, center_y);
        }

        if let Some(ts) = self.last_move_ts {
            if (self.last_step_x.abs() + self.last_step_y.abs()) >= 5
                && ts.elapsed().as_secs_f64() <= 0.12
                && (cur_x - self.last_move_cursor.0).abs() <= 3
                && (cur_y - self.last_move_cursor.1).abs() <= 3
            {
                return (CursorSpace::ThreeD, center_x, center_y);
            }
        }

        (CursorSpace::TwoD, cur_x, cur_y)
    }

    /// Compute Bezier S-curve or linear movement step purely mathematically -> (step_x, step_y, in_deadzone).
    #[allow(clippy::too_many_arguments)]
    pub fn compute_move_step(
        &mut self,
        target_x: i32,
        target_y: i32,
        ref_x: i32,
        ref_y: i32,
        deadzone: i32,
        smoothing_x: i32,
        smoothing_y: i32,
        sens_x: i32,
        sens_y: i32,
        curve_mode: &str,
        humanize_jitter: i32,
        time_sec: f64,
    ) -> (i32, i32, bool) {
        let raw_dx = target_x - ref_x;
        let raw_dy = target_y - ref_y;
        let dist = (raw_dx as f64).hypot(raw_dy as f64);
        let dz = deadzone.max(0);
        if dist <= dz as f64 {
            self.reset_remainder();
            return (0, 0, true);
        }

        let sx = (smoothing_x.max(1)) as f64;
        let sy = (smoothing_y.max(1)) as f64;
        let gain_x = (sens_x as f64 / 100.0).clamp(0.1, 3.0);
        let gain_y = (sens_y as f64 / 100.0).clamp(0.1, 3.0);

        let curve_mul = if curve_mode == "scurve" && (sx > 1.0 || sy > 1.0) {
            self.scurve_prog = (self.scurve_prog + 0.14).min(1.0);
            let t = self.scurve_prog;
            let ease_in = 0.55 + 0.60 * (t * t * (3.0 - 2.0 * t));
            let ease_out = 0.65 + 0.35 * (dist / 28.0).min(1.0);
            ease_in * ease_out
        } else {
            self.scurve_prog = 0.0;
            1.0
        };

        let mut jit_x = 0.0;
        let mut jit_y = 0.0;
        if curve_mode == "scurve" && humanize_jitter > 0 && dist > (dz + 2).max(2) as f64 {
            let amp = (humanize_jitter as f64) * 0.28 * (dist / 18.0).min(1.0);
            jit_x = ((time_sec * 27.3).sin() + 0.5 * (time_sec * 43.1).cos()) * amp;
            jit_y = ((time_sec * 31.7).cos() + 0.5 * (time_sec * 49.9).sin()) * amp;
        }

        let (step_x, step_y) = if sx <= 1.0 && sy <= 1.0 && curve_mode == "linear" {
            self.rem_x = 0.0;
            self.rem_y = 0.0;
            (
                (raw_dx as f64 * gain_x).round() as i32,
                (raw_dy as f64 * gain_y).round() as i32,
            )
        } else {
            let fx = ((raw_dx as f64 / sx) * curve_mul * gain_x) + jit_x + self.rem_x;
            let fy = ((raw_dy as f64 / sy) * curve_mul * gain_y) + jit_y + self.rem_y;
            let ix = fx.trunc() as i32;
            let iy = fy.trunc() as i32;
            self.rem_x = fx - ix as f64;
            self.rem_y = fy - iy as f64;
            (ix, iy)
        };

        (step_x, step_y, false)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn move_mouse_input(
        &mut self,
        target_x: i32,
        target_y: i32,
        center_x: i32,
        center_y: i32,
        mode: &str,
        anchor: &str,
        deadzone: i32,
        smoothing_x: i32,
        smoothing_y: i32,
        sens_x: i32,
        sens_y: i32,
        curve_mode: &str,
        humanize_jitter: i32,
        now_sec: f64,
    ) -> bool {
        let mode = normalize_input_mode(mode);
        let (_space, ref_x, ref_y) = self.resolve_cursor_space(center_x, center_y, anchor);
        let (step_x, step_y, in_deadzone) = self.compute_move_step(
            target_x,
            target_y,
            ref_x,
            ref_y,
            deadzone,
            smoothing_x,
            smoothing_y,
            sens_x,
            sens_y,
            curve_mode,
            humanize_jitter,
            now_sec,
        );
        if in_deadzone {
            return true;
        }
        if step_x == 0 && step_y == 0 {
            return false;
        }

        self.last_move_cursor = get_cursor_pos();
        self.last_step_x = step_x;
        self.last_step_y = step_y;
        self.last_move_ts = Some(Instant::now());

        send_relative_move(step_x, step_y, mode);
        false
    }

    pub fn set_mouse_hold(&mut self, held: bool, mode: &str) {
        if held == self.left_held {
            return;
        }
        self.left_held = held;
        let flag = if held {
            MOUSEEVENTF_LEFTDOWN
        } else {
            MOUSEEVENTF_LEFTUP
        };
        if normalize_input_mode(mode) == "sendinput" {
            let input = INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dx: 0,
                        dy: 0,
                        mouseData: 0,
                        dwFlags: flag,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };
            unsafe {
                let _ = SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
            }
        } else {
            unsafe {
                mouse_event(flag, 0, 0, 0, 0);
            }
        }
    }

    pub fn click_mouse_input(&mut self, mode: &str) {
        self.left_held = false;
        if normalize_input_mode(mode) == "sendinput" {
            let inputs = [
                INPUT {
                    r#type: INPUT_MOUSE,
                    Anonymous: INPUT_0 {
                        mi: MOUSEINPUT {
                            dx: 0,
                            dy: 0,
                            mouseData: 0,
                            dwFlags: MOUSEEVENTF_LEFTDOWN,
                            time: 0,
                            dwExtraInfo: 0,
                        },
                    },
                },
                INPUT {
                    r#type: INPUT_MOUSE,
                    Anonymous: INPUT_0 {
                        mi: MOUSEINPUT {
                            dx: 0,
                            dy: 0,
                            mouseData: 0,
                            dwFlags: MOUSEEVENTF_LEFTUP,
                            time: 0,
                            dwExtraInfo: 0,
                        },
                    },
                },
            ];
            unsafe {
                let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
            }
        } else {
            unsafe {
                mouse_event(MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0);
                mouse_event(MOUSEEVENTF_LEFTUP, 0, 0, 0, 0);
            }
        }
    }
}

pub fn send_relative_move(dx: i32, dy: i32, mode: &str) {
    if normalize_input_mode(mode) == "sendinput" {
        let input = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx,
                    dy,
                    mouseData: 0,
                    dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_MOVE_NOCOALESCE,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        unsafe {
            let _ = SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
        }
    } else {
        unsafe {
            mouse_event(MOUSEEVENTF_MOVE, dx, dy, 0, 0);
        }
    }
}

// ==============================================================================
// DXGI DESKTOP DUPLICATION GPU SCREEN CAPTURER
// ==============================================================================
pub struct DxgiCapturer {
    pub available: bool,
    pub mon_rect: (i32, i32, i32, i32),
    device: Option<ID3D11Device>,
    context: Option<ID3D11DeviceContext>,
    dupl: Option<IDXGIOutputDuplication>,
    staging: Option<ID3D11Texture2D>,
    staging_wh: (u32, u32),
    last_raw: Vec<u8>,
    last_box: (u32, u32, u32, u32),
}

impl DxgiCapturer {
    pub fn new() -> Self {
        let mut cap = Self {
            available: false,
            mon_rect: (0, 0, 1920, 1080),
            device: None,
            context: None,
            dupl: None,
            staging: None,
            staging_wh: (0, 0),
            last_raw: Vec::new(),
            last_box: (0, 0, 0, 0),
        };
        cap.init();
        cap
    }

    pub fn init(&mut self) -> bool {
        self.close();
        unsafe {
            let mut device: Option<ID3D11Device> = None;
            let mut context: Option<ID3D11DeviceContext> = None;
            let hr = D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_FLAG(0),
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            );
            if hr.is_err() {
                return false;
            }
            let (Some(dev), Some(ctx)) = (device, context) else {
                return false;
            };

            let Ok(dxgi_dev) = dev.cast::<IDXGIDevice>() else {
                return false;
            };
            let Ok(adapter) = dxgi_dev.GetAdapter() else {
                return false;
            };
            let Ok(out0) = adapter.EnumOutputs(0) else {
                return false;
            };
            if let Ok(odesc) = out0.GetDesc() {
                let r = odesc.DesktopCoordinates;
                self.mon_rect = (r.left, r.top, r.right - r.left, r.bottom - r.top);
            }
            let Ok(out1) = out0.cast::<IDXGIOutput1>() else {
                return false;
            };
            let Ok(dupl) = out1.DuplicateOutput(&dev) else {
                return false;
            };

            self.device = Some(dev);
            self.context = Some(ctx);
            self.dupl = Some(dupl);
            self.available = true;
            true
        }
    }

    fn ensure_staging(&mut self, w: u32, h: u32) -> bool {
        if self.staging.is_some() && self.staging_wh == (w, h) {
            return true;
        }
        self.staging = None;
        let Some(dev) = &self.device else {
            return false;
        };
        let desc = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_STAGING,
            BindFlags: 0,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            MiscFlags: 0,
        };
        let mut tex: Option<ID3D11Texture2D> = None;
        unsafe {
            if dev.CreateTexture2D(&desc, None, Some(&mut tex)).is_err() || tex.is_none() {
                return false;
            }
        }
        self.staging = tex;
        self.staging_wh = (w, h);
        true
    }

    pub fn grab(&mut self, left: i32, top: i32, width: i32, height: i32) -> Option<&[u8]> {
        if !self.available || width <= 0 || height <= 0 {
            return None;
        }
        let w = width as u32;
        let h = height as u32;
        let (ml, mt, mw, mh) = self.mon_rect;
        let lx = (left - ml).max(0).min((mw - width).max(0)) as u32;
        let ly = (top - mt).max(0).min((mh - height).max(0)) as u32;
        let cur_box = (lx, ly, w, h);

        if !self.ensure_staging(w, h) {
            return None;
        }

        let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut resource = None;
        let hr = unsafe {
            self.dupl
                .as_ref()?
                .AcquireNextFrame(0, &mut info, &mut resource)
        };

        if let Err(err) = hr {
            if err.code() == DXGI_ERROR_WAIT_TIMEOUT {
                if !self.last_raw.is_empty() && self.last_box == cur_box {
                    return Some(&self.last_raw);
                }
                return None;
            }
            if err.code() == DXGI_ERROR_ACCESS_LOST {
                self.init();
                return None;
            }
            return None;
        }

        let Some(res) = resource else {
            unsafe {
                if let Some(dupl) = &self.dupl {
                    let _ = dupl.ReleaseFrame();
                }
            }
            return None;
        };

        let ok = (|| -> Option<()> {
            let gpu_tex: ID3D11Texture2D = res.cast().ok()?;
            let ctx = self.context.as_ref()?;
            let staging = self.staging.as_ref()?;
            let src_box = D3D11_BOX {
                left: lx,
                top: ly,
                front: 0,
                right: lx + w,
                bottom: ly + h,
                back: 1,
            };
            unsafe {
                ctx.CopySubresourceRegion(staging, 0, 0, 0, 0, &gpu_tex, 0, Some(&src_box));
                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                ctx.Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                    .ok()?;

                let row_bytes = (w * 4) as usize;
                let total_bytes = row_bytes * h as usize;
                self.last_raw.resize(total_bytes, 0);
                let src_ptr = mapped.pData as *const u8;
                let pitch = mapped.RowPitch as usize;
                if pitch == row_bytes {
                    std::ptr::copy_nonoverlapping(src_ptr, self.last_raw.as_mut_ptr(), total_bytes);
                } else {
                    for row in 0..h as usize {
                        std::ptr::copy_nonoverlapping(
                            src_ptr.add(row * pitch),
                            self.last_raw.as_mut_ptr().add(row * row_bytes),
                            row_bytes,
                        );
                    }
                }
                ctx.Unmap(staging, 0);
            }
            self.last_box = cur_box;
            Some(())
        })();

        unsafe {
            if let Some(dupl) = &self.dupl {
                let _ = dupl.ReleaseFrame();
            }
        }

        if ok.is_some() {
            Some(&self.last_raw)
        } else {
            None
        }
    }

    pub fn close(&mut self) {
        self.available = false;
        self.staging = None;
        self.staging_wh = (0, 0);
        self.dupl = None;
        self.context = None;
        self.device = None;
    }
}

// ==============================================================================
// GDI BITBLT FALLBACK CAPTURER (ZERO PER-FRAME ALLOCATION)
// ==============================================================================
pub struct GdiCapturer {
    screen_dc: HDC,
    mem_dc: HDC,
    bmp: HBITMAP,
    old_obj: HGDIOBJ,
    bits: *mut u8,
    wh: (i32, i32),
    buf: Vec<u8>,
}

unsafe impl Send for GdiCapturer {}

impl GdiCapturer {
    pub fn new() -> Self {
        unsafe {
            let screen_dc = GetDC(None);
            let mem_dc = CreateCompatibleDC(screen_dc);
            Self {
                screen_dc,
                mem_dc,
                bmp: HBITMAP::default(),
                old_obj: HGDIOBJ::default(),
                bits: std::ptr::null_mut(),
                wh: (0, 0),
                buf: Vec::new(),
            }
        }
    }

    fn ensure_dib(&mut self, w: i32, h: i32) -> bool {
        if !self.bmp.0.is_null() && self.wh == (w, h) {
            return true;
        }
        unsafe {
            if !self.bmp.0.is_null() {
                if !self.old_obj.0.is_null() {
                    let _ = SelectObject(self.mem_dc, self.old_obj);
                    self.old_obj = HGDIOBJ::default();
                }
                let _ = DeleteObject(self.bmp);
                self.bmp = HBITMAP::default();
                self.bits = std::ptr::null_mut();
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // top-down BGRA
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
            let Ok(bmp) = CreateDIBSection(self.mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
                return false;
            };
            if bmp.0.is_null() || bits.is_null() {
                return false;
            }
            self.old_obj = SelectObject(self.mem_dc, bmp);
            self.bmp = bmp;
            self.bits = bits as *mut u8;
            self.wh = (w, h);
            self.buf.resize((w * h * 4) as usize, 0);
            true
        }
    }

    pub fn grab(&mut self, left: i32, top: i32, width: i32, height: i32) -> Option<&[u8]> {
        if self.screen_dc.0.is_null() || self.mem_dc.0.is_null() || width <= 0 || height <= 0 {
            return None;
        }
        if !self.ensure_dib(width, height) {
            return None;
        }
        unsafe {
            if BitBlt(
                self.mem_dc,
                0,
                0,
                width,
                height,
                self.screen_dc,
                left,
                top,
                SRCCOPY | CAPTUREBLT,
            )
            .is_err()
            {
                return None;
            }
            let total = (width * height * 4) as usize;
            std::ptr::copy_nonoverlapping(self.bits, self.buf.as_mut_ptr(), total);
            Some(&self.buf)
        }
    }
}

impl Drop for GdiCapturer {
    fn drop(&mut self) {
        unsafe {
            if !self.bmp.0.is_null() {
                if !self.old_obj.0.is_null() {
                    let _ = SelectObject(self.mem_dc, self.old_obj);
                }
                let _ = DeleteObject(self.bmp);
            }
            if !self.mem_dc.0.is_null() {
                let _ = DeleteDC(self.mem_dc);
            }
            if !self.screen_dc.0.is_null() {
                let _ = ReleaseDC(None, self.screen_dc);
            }
        }
    }
}

// ==============================================================================
// WIN32 SYSTEM TRAY ICON (Shell_NotifyIconW)
// ==============================================================================
const WM_TRAY: u32 = WM_USER + 20;
const ID_SHOW: usize = 1001;
const ID_TOGGLE: usize = 1002;
const ID_QUIT: usize = 1003;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayAction {
    Show,
    Toggle,
    Quit,
}

struct TrayUserData {
    running_flag: Arc<AtomicBool>,
    pending_action: Option<TrayAction>,
}

unsafe extern "system" fn tray_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, GWLP_USERDATA};

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TrayUserData;
    if msg == WM_TRAY && !ptr.is_null() {
        let data = &mut *ptr;
        let ev = (lparam.0 & 0xFFFF) as u32;
        if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK {
            data.pending_action = Some(TrayAction::Show);
            return LRESULT(0);
        } else if ev == WM_RBUTTONUP {
            if let Ok(hmenu) = CreatePopupMenu() {
                let running = data.running_flag.load(Ordering::Relaxed);
                let toggle_label = if running {
                    w!("Stop Scanner (F4)")
                } else {
                    w!("Start Scanner (F4)")
                };
                let _ = AppendMenuW(hmenu, MF_STRING, ID_SHOW, w!("Show AimEX Studio"));
                let _ = AppendMenuW(hmenu, MF_STRING, ID_TOGGLE, toggle_label);
                let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
                let _ = AppendMenuW(hmenu, MF_STRING, ID_QUIT, w!("Quit AimEX"));

                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let _ = SetForegroundWindow(hwnd);
                let cmd = TrackPopupMenu(
                    hmenu,
                    TPM_RETURNCMD | TPM_LEFTALIGN,
                    pt.x,
                    pt.y,
                    0,
                    hwnd,
                    None,
                );
                let _ = DestroyMenu(hmenu);
                match cmd.0 as usize {
                    ID_SHOW => data.pending_action = Some(TrayAction::Show),
                    ID_TOGGLE => data.pending_action = Some(TrayAction::Toggle),
                    ID_QUIT => data.pending_action = Some(TrayAction::Quit),
                    _ => {}
                }
            }
            return LRESULT(0);
        }
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

pub struct Win32TrayIcon {
    pub available: bool,
    hwnd: HWND,
    hicon: HICON,
    user_data: Box<TrayUserData>,
}

impl Win32TrayIcon {
    pub fn new(ico_path: &Path, running_flag: Arc<AtomicBool>) -> Self {
        let user_data = Box::new(TrayUserData {
            running_flag,
            pending_action: None,
        });

        let mut tray = Self {
            available: false,
            hwnd: HWND::default(),
            hicon: HICON::default(),
            user_data,
        };

        unsafe {
            let hinst = GetModuleHandleW(None).unwrap_or_default();
            let cls_name = to_wide_null(OsStr::new(&format!("AimEXTray_{}", std::process::id())));
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(tray_wndproc),
                hInstance: hinst.into(),
                lpszClassName: PCWSTR(cls_name.as_ptr()),
                ..Default::default()
            };
            let _ = RegisterClassExW(&wc);

            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                PCWSTR(cls_name.as_ptr()),
                w!("AimEXTray"),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                None,
                None,
                HINSTANCE::from(hinst),
                None,
            );
            let Ok(hwnd) = hwnd else {
                return tray;
            };
            if hwnd.0.is_null() {
                return tray;
            }
            tray.hwnd = hwnd;

            use windows::Win32::UI::WindowsAndMessaging::{SetWindowLongPtrW, GWLP_USERDATA};
            let ud_ptr = (&mut *tray.user_data) as *mut TrayUserData as isize;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, ud_ptr);

            let mut hicon = HICON::default();
            if ico_path.exists() {
                let ico_w = to_wide_null(ico_path.as_os_str());
                if let Ok(h) = LoadImageW(
                    None,
                    PCWSTR(ico_w.as_ptr()),
                    IMAGE_ICON,
                    0,
                    0,
                    LR_LOADFROMFILE | LR_DEFAULTSIZE,
                ) {
                    hicon = HICON(h.0);
                }
            }
            tray.hicon = hicon;

            let mut nid = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: 1,
                uFlags: NIF_MESSAGE | NIF_TIP | if !hicon.0.is_null() { NIF_ICON } else { Default::default() },
                uCallbackMessage: WM_TRAY,
                hIcon: hicon,
                ..Default::default()
            };
            let tip: Vec<u16> = "AimEX — Pro Color Studio".encode_utf16().collect();
            let n = tip.len().min(nid.szTip.len() - 1);
            nid.szTip[..n].copy_from_slice(&tip[..n]);

            if Shell_NotifyIconW(NIM_ADD, &nid).as_bool() {
                tray.available = true;
            }
        }

        tray
    }

    pub fn pump(&mut self) -> Option<TrayAction> {
        if self.hwnd.0.is_null() {
            return None;
        }
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, self.hwnd, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        self.user_data.pending_action.take()
    }
}

impl Drop for Win32TrayIcon {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.0.is_null() && self.available {
                let nid = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: self.hwnd,
                    uID: 1,
                    ..Default::default()
                };
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            }
            if !self.hwnd.0.is_null() {
                let _ = DestroyWindow(self.hwnd);
                self.hwnd = HWND::default();
            }
            if !self.hicon.0.is_null() {
                let _ = DestroyIcon(self.hicon);
                self.hicon = HICON::default();
            }
        }
        self.available = false;
    }
}
