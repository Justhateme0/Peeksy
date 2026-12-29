use crate::library::Settings;
use eframe::egui;
use std::{
    ffi::OsStr,
    os::windows::ffi::OsStrExt,
    path::Path,
    ptr::{null, null_mut},
    sync::mpsc,
};
use windows::Win32::{
    System::{Com::IDataObject, Ole::*},
    UI::Shell::{BHID_DataObject, IShellItem, SHCreateItemFromParsingName, SHDoDragDrop},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    Media::Multimedia::mciSendStringW,
    System::{LibraryLoader::GetModuleHandleW, Registry::*, Threading::CreateMutexW},
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};

fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}

pub const LAUNCH_KEYS: [&str; 4] = [
    "Alt + Space",
    "Alt + Q",
    "Ctrl + Alt + Space",
    "Win + Shift + Space",
];
pub const SCREEN_KEYS: [&str; 4] = [
    "Ctrl + Shift + F",
    "Win + Shift + F",
    "Ctrl + Alt + F",
    "Alt + Shift + F",
];

pub enum Action {
    Show,
    Screen,
    Settings,
    Exit,
}
const TRAY: u32 = WM_APP + 10;
const REOPEN: u32 = WM_APP + 11;
struct State {
    tx: mpsc::Sender<Action>,
    ctx: egui::Context,
    reset: u32,
    icon: NOTIFYICONDATAW,
    ru: std::cell::Cell<bool>,
}

pub struct Desktop {
    pub hwnd: HWND,
    rx: mpsc::Receiver<Action>,
    state: Box<State>,
    pub registered: [bool; 2],
    clip: Option<(i32, i32, i32, i32, i32)>,
    alpha: u8,
}

pub const CORNER: u8 = 28;

pub fn motion_enabled(setting: usize) -> bool {
    if setting != 0 {
        return setting == 1;
    }
    let mut enabled = 1i32;
    unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut enabled as *mut i32).cast(),
            0,
        );
    }
    enabled != 0
}

pub fn first_instance() -> bool {
    unsafe {
        let handle = CreateMutexW(null(), 0, wide("Local\\Peeksy.Search.1").as_ptr());
        if !handle.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(handle);
            let win = FindWindowW(null(), wide("Peeksy").as_ptr());
            if !win.is_null() {
                PostMessageW(win, REOPEN, 0, 0);
            }
            return false;
        }
        true
    }
}

unsafe extern "system" fn handle(
    hwnd: HWND,
    msg: u32,
    wp: usize,
    lp: isize,
    _id: usize,
    data: usize,
) -> isize {
    unsafe {
        // The subclass is removed in Desktop::drop before the boxed state goes away.
        let state = &*(data as *const State);
        if msg == WM_MOVE {
            state.ctx.request_repaint();
        }
        let action = match msg {
            WM_HOTKEY if wp == 1 => Action::Show,
            WM_HOTKEY if wp == 2 => Action::Screen,
            REOPEN => Action::Show,
            TRAY if lp as u32 == WM_LBUTTONUP => Action::Show,
            TRAY if lp as u32 == WM_RBUTTONUP => {
                let mut pt = POINT::default();
                GetCursorPos(&mut pt);
                let menu = CreatePopupMenu();
                let names = if state.ru.get() {
                    ["Поиск", "Найти на экране", "Настройки", "Выйти"]
                } else {
                    ["Search", "Find on screen", "Settings", "Quit"]
                };
                for (i, s) in names.iter().enumerate() {
                    if i == 3 {
                        AppendMenuW(menu, MF_SEPARATOR, 0, null());
                    }
                    AppendMenuW(menu, MF_STRING, i + 1, wide(s).as_ptr());
                }
                SetForegroundWindow(hwnd);
                let cmd = TrackPopupMenu(
                    menu,
                    TPM_RETURNCMD | TPM_RIGHTBUTTON,
                    pt.x,
                    pt.y,
                    0,
                    hwnd,
                    null(),
                );
                DestroyMenu(menu);
                PostMessageW(hwnd, WM_NULL, 0, 0);
                match cmd {
                    1 => Action::Show,
                    2 => Action::Screen,
                    3 => Action::Settings,
                    4 => Action::Exit,
                    _ => return 0,
                }
            }
            _ if msg == state.reset && msg != 0 => {
                Shell_NotifyIconW(NIM_ADD, &state.icon);
                return 0;
            }
            _ => return DefSubclassProc(hwnd, msg, wp, lp),
        };
        let _ = state.tx.send(action);
        state.ctx.request_repaint();
        if IsWindowVisible(hwnd) == 0 {
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        SetForegroundWindow(hwnd);
        0
    }
}

impl Desktop {
    pub fn new(hwnd: HWND, ctx: &egui::Context, cfg: &Settings) -> Self {
        unsafe {
            let square = DWMWCP_DONOTROUND;
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE as _,
                (&square as *const i32).cast(),
                4,
            );
            let (tx, rx) = mpsc::channel();
            let ico = LoadIconW(GetModuleHandleW(null()), 1usize as _);
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, ico as isize);
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, ico as isize);
            let mut icon = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as _,
                hWnd: hwnd,
                uID: 1,
                uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
                uCallbackMessage: TRAY,
                hIcon: ico,
                ..Default::default()
            };
            let tip = wide("Peeksy");
            icon.szTip[..tip.len()].copy_from_slice(&tip);
            let state = Box::new(State {
                tx,
                ctx: ctx.clone(),
                reset: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
                icon,
                ru: cfg.ru().into(),
            });
            SetWindowSubclass(hwnd, Some(handle), 1, (&*state as *const State) as usize);
            Shell_NotifyIconW(NIM_ADD, &state.icon);
            let mut this = Self {
                hwnd,
                rx,
                state,
                registered: [false; 2],
                clip: None,
                alpha: 255,
            };
            this.bind(cfg);
            this.opacity(0);
            this
        }
    }
    pub fn next(&self) -> Option<Action> {
        self.rx.try_recv().ok()
    }
    pub fn bind(&mut self, cfg: &Settings) {
        self.state.ru.set(cfg.ru());
        let launch = [
            (MOD_ALT, 0x20),
            (MOD_ALT, 0x51),
            (MOD_CONTROL | MOD_ALT, 0x20),
            (MOD_WIN | MOD_SHIFT, 0x20),
        ][cfg.shortcut];
        let screen = [
            MOD_CONTROL | MOD_SHIFT,
            MOD_WIN | MOD_SHIFT,
            MOD_CONTROL | MOD_ALT,
            MOD_ALT | MOD_SHIFT,
        ][cfg.screen_key];
        unsafe {
            UnregisterHotKey(self.hwnd, 1);
            UnregisterHotKey(self.hwnd, 2);
            self.registered = [
                RegisterHotKey(self.hwnd, 1, launch.0 | MOD_NOREPEAT, launch.1) != 0,
                RegisterHotKey(self.hwnd, 2, screen | MOD_NOREPEAT, 0x46) != 0,
            ];
        }
    }
    pub fn hide(&mut self) {
        unsafe {
            ShowWindow(self.hwnd, SW_HIDE);
        }
        self.opacity(0);
    }
    pub fn origin(&self) -> egui::Pos2 {
        let mut pt = POINT::default();
        unsafe {
            ClientToScreen(self.hwnd, &mut pt);
        }
        egui::pos2(pt.x as f32, pt.y as f32)
    }
    pub fn opacity(&mut self, alpha: u8) {
        unsafe {
            // Winit can rebuild extended styles when the first frame becomes visible.
            let style = GetWindowLongW(self.hwnd, GWL_EXSTYLE);
            let missing = (style & WS_EX_LAYERED as i32) == 0;
            if missing {
                SetWindowLongW(self.hwnd, GWL_EXSTYLE, style | WS_EX_LAYERED as i32);
            }
            if (self.alpha != alpha || missing)
                && SetLayeredWindowAttributes(self.hwnd, 0, alpha, LWA_ALPHA) != 0
            {
                self.alpha = alpha;
            }
        }
    }

    // Clip the HWND itself. Transparent corners in a GL backbuffer can otherwise
    // be composited as black, and they would still intercept clicks.
    pub fn appearance(&mut self, full: bool, progress: f32, scale: f32) {
        unsafe {
            if full {
                if self.clip.is_some() && SetWindowRgn(self.hwnd, null_mut(), 1) != 0 {
                    self.clip = None;
                }
            } else {
                let mut bounds = RECT::default();
                GetWindowRect(self.hwnd, &mut bounds);
                let w = bounds.right - bounds.left;
                let h = bounds.bottom - bounds.top;
                let dx = (w as f32 * (1. - scale) / 2.).round() as i32;
                let dy = (h as f32 * (1. - scale) / 2.).round() as i32;
                let radius = (CORNER as f32 * scale * GetDpiForWindow(self.hwnd) as f32 / 96.)
                    .round() as i32;
                let shape = (w, h, dx, dy, radius);
                if w > 0 && h > 0 && self.clip != Some(shape) {
                    let rgn =
                        CreateRoundRectRgn(dx, dy, w - dx + 1, h - dy + 1, radius * 2, radius * 2);
                    if !rgn.is_null() {
                        // On success the window manager owns the region.
                        if SetWindowRgn(self.hwnd, rgn, 1) != 0 {
                            self.clip = Some(shape);
                        } else {
                            DeleteObject(rgn);
                        }
                    }
                }
            }
        }
        self.opacity((progress * 255.).round() as u8);
    }

    pub fn present(&mut self, m: &Monitor, full: bool) {
        let area = if full { m.bounds } else { m.work };
        let sw = area.right - area.left;
        let sh = area.bottom - area.top;
        let w = if full {
            sw
        } else {
            ((690. * m.scale).round() as i32).min(sw)
        };
        let h = if full {
            sh
        } else {
            ((520. * m.scale).round() as i32).min(sh)
        };
        unsafe {
            if !full {
                self.clip = None;
            }
            SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                area.left + (sw - w) / 2,
                area.top + (sh - h) * 2 / 5,
                w,
                h,
                SWP_SHOWWINDOW,
            );
            SetForegroundWindow(self.hwnd);
        }
    }
}
impl Drop for Desktop {
    fn drop(&mut self) {
        unsafe {
            UnregisterHotKey(self.hwnd, 1);
            UnregisterHotKey(self.hwnd, 2);
            Shell_NotifyIconW(NIM_DELETE, &self.state.icon);
            RemoveWindowSubclass(self.hwnd, Some(handle), 1);
        }
    }
}

pub struct Monitor {
    pub bounds: RECT,
    work: RECT,
    pub scale: f32,
}
pub fn monitor() -> Monitor {
    unsafe {
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        monitor_info(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST))
    }
}
pub fn window_monitor(hwnd: HWND) -> Monitor {
    unsafe { monitor_info(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)) }
}
fn monitor_info(screen: HMONITOR) -> Monitor {
    unsafe {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as _,
            ..Default::default()
        };
        GetMonitorInfoW(screen, &mut info);
        let (mut dpi, mut dy) = (96, 96);
        GetDpiForMonitor(screen, MDT_EFFECTIVE_DPI, &mut dpi, &mut dy);
        Monitor {
            bounds: info.rcMonitor,
            work: info.rcWork,
            scale: dpi as f32 / 96.,
        }
    }
}
pub struct Pixels {
    pub w: i32,
    pub h: i32,
    pub bgra: Vec<u8>,
}
impl Pixels {
    pub fn image(&self) -> egui::ColorImage {
        let pixels = self
            .bgra
            .chunks_exact(4)
            .map(|p| egui::Color32::from_rgb(p[2], p[1], p[0]))
            .collect();
        egui::ColorImage::new([self.w as _, self.h as _], pixels)
    }
}
fn dib(w: i32, h: i32, draw: impl FnOnce(HDC) -> bool) -> Option<Pixels> {
    if w < 1 || h < 1 || i64::from(w) * i64::from(h) > 48_000_000 {
        return None;
    }
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return None;
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as _,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bytes = null_mut();
        let bm = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bytes, null_mut(), 0);
        if bm.is_null() {
            DeleteDC(dc);
            return None;
        }
        let old = SelectObject(dc, bm);
        let success = draw(dc);
        GdiFlush();
        let img = success.then(|| Pixels {
            w,
            h,
            bgra: std::slice::from_raw_parts(bytes as *const u8, (w * h * 4) as usize).to_vec(),
        });
        SelectObject(dc, old);
        DeleteObject(bm);
        DeleteDC(dc);
        img
    }
}
pub fn capture(m: &Monitor) -> Option<Pixels> {
    let b = m.bounds;
    let (w, h) = (b.right - b.left, b.bottom - b.top);
    unsafe {
        DwmFlush();
        let dc = GetDC(null_mut());
        if dc.is_null() {
            return None;
        }
        let data = dib(w, h, |out| {
            BitBlt(out, 0, 0, w, h, dc, b.left, b.top, SRCCOPY | CAPTUREBLT) != 0
        });
        ReleaseDC(null_mut(), dc);
        data
    }
}

pub fn app_icon(path: &Path) -> Option<egui::ColorImage> {
    unsafe {
        let mut info = SHFILEINFOW::default();
        if SHGetFileInfoW(
            wide(path).as_ptr(),
            0,
            &mut info,
            size_of::<SHFILEINFOW>() as _,
            SHGFI_ICON | SHGFI_LARGEICON,
        ) == 0
        {
            return None;
        }
        let img = dib(32, 32, |dc| {
            DrawIconEx(dc, 0, 0, info.hIcon, 32, 32, 0, null_mut(), DI_NORMAL) != 0
        });
        DestroyIcon(info.hIcon);
        let mut img = img?;
        for p in img.bgra.chunks_exact_mut(4) {
            p.swap(0, 2);
        }
        Some(egui::ColorImage::from_rgba_premultiplied(
            [32, 32],
            &img.bgra,
        ))
    }
}
pub fn dark_mode() -> bool {
    let mut value = 0u32;
    let mut len = 4;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize").as_ptr(),
            wide("AppsUseLightTheme").as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut value as *mut u32).cast(),
            &mut len,
        );
    }
    value == 0
}

pub fn open(target: impl AsRef<OsStr>) -> bool {
    unsafe {
        ShellExecuteW(
            null_mut(),
            wide("open").as_ptr(),
            wide(target).as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        ) as isize
            > 32
    }
}
pub fn reveal(path: &Path) -> bool {
    std::process::Command::new("explorer.exe")
        .arg(format!("/select,{}", path.display()))
        .spawn()
        .is_ok()
}
pub fn translate(text: &str, ru: bool) -> bool {
    let target = if ru { "ru" } else { "en" };
    let mut url = format!("https://translate.google.com/?sl=auto&tl={target}&text=");
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() {
            url.push(b as char);
        } else {
            url.push_str(&format!("%{b:02X}"));
        }
    }
    url.push_str("&op=translate");
    open(url)
}

pub fn move_file(hwnd: HWND, source: &Path, target: &Path) -> bool {
    if !source.is_file() || !target.is_dir() {
        return false;
    }
    // SHFileOperation needs a double-NUL terminator for each path list.
    let mut from = wide(source);
    let mut to = wide(target);
    from.push(0);
    to.push(0);
    let mut operation = SHFILEOPSTRUCTW {
        hwnd,
        wFunc: FO_MOVE,
        pFrom: from.as_ptr(),
        pTo: to.as_ptr(),
        fFlags: (FOF_ALLOWUNDO | FOF_RENAMEONCOLLISION | FOF_NO_CONNECTED_ELEMENTS) as _,
        ..Default::default()
    };
    (unsafe { SHFileOperationW(&mut operation) } == 0) && operation.fAnyOperationsAborted == 0
}

impl raw_window_handle::HasWindowHandle for Desktop {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        use raw_window_handle::*;
        let raw = Win32WindowHandle::new(
            std::num::NonZeroIsize::new(self.hwnd as isize).ok_or(HandleError::Unavailable)?,
        );
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(raw)) })
    }
}
impl raw_window_handle::HasDisplayHandle for Desktop {
    fn display_handle(
        &self,
    ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        Ok(raw_window_handle::DisplayHandle::windows())
    }
}

fn shell_data(path: &Path) -> windows::core::Result<IDataObject> {
    let s = wide(path);
    unsafe {
        let item: IShellItem =
            SHCreateItemFromParsingName(windows::core::PCWSTR(s.as_ptr()), None)?;
        item.BindToHandler(None, &BHID_DataObject)
    }
}
pub fn drag(hwnd: HWND, path: &Path, shortcut: bool) -> windows::core::Result<bool> {
    let data = shell_data(path)?;
    let allowed = if shortcut {
        DROPEFFECT_COPY | DROPEFFECT_LINK
    } else {
        DROPEFFECT_COPY | DROPEFFECT_MOVE | DROPEFFECT_LINK
    };
    unsafe {
        let effect = SHDoDragDrop(
            Some(windows::Win32::Foundation::HWND(hwnd)),
            &data,
            None,
            allowed,
        )?;
        Ok(effect != DROPEFFECT_NONE)
    }
}
pub fn copy_file(path: &Path) -> windows::core::Result<()> {
    let data = shell_data(path)?;
    unsafe {
        OleSetClipboard(&data)?;
        OleFlushClipboard()
    }
}

fn mci(cmd: &str) -> Option<String> {
    let mut out = [0u16; 80];
    let code = unsafe {
        mciSendStringW(
            wide(cmd).as_ptr(),
            out.as_mut_ptr(),
            out.len() as _,
            null_mut(),
        )
    };
    (code == 0).then(|| {
        String::from_utf16_lossy(&out[..out.iter().position(|&x| x == 0).unwrap_or(out.len())])
    })
}
pub fn stop() {
    mci("close peeksy_audio");
}
pub fn playing() -> bool {
    mci("status peeksy_audio mode").as_deref() == Some("playing")
}
pub fn play(path: &Path) -> bool {
    stop();
    mci(&format!("open \"{}\" alias peeksy_audio", path.display())).is_some()
        && mci("play peeksy_audio").is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::{DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL};

    #[test]
    fn move_preserves_files_with_colliding_names() {
        let base = std::env::current_dir()
            .unwrap()
            .join("target")
            .join(format!("move-test-{}", std::process::id()));
        let dest = base.join("dest");
        std::fs::create_dir_all(&dest).unwrap();
        let name = "тест.txt";
        let source = base.join(name);
        std::fs::write(&source, b"new").unwrap();
        std::fs::write(dest.join(name), b"original").unwrap();
        assert!(move_file(null_mut(), &source, &dest));
        assert!(!source.exists());
        assert_eq!(std::fs::read(dest.join(name)).unwrap(), b"original");
        let files = std::fs::read_dir(&dest)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(files.len(), 2);
        assert!(
            files
                .iter()
                .any(|file| std::fs::read(file.path()).unwrap() == b"new")
        );
        for entry in files {
            std::fs::remove_file(entry.path()).unwrap();
        }
        std::fs::remove_dir(dest).unwrap();
        std::fs::remove_dir(base).unwrap();
    }
    #[test]
    fn drag_exposes_native_file_list() {
        let path = std::env::current_dir().unwrap().join("Cargo.toml");
        unsafe {
            OleInitialize(None).unwrap();
            let data = shell_data(&path).unwrap();
            let format = FORMATETC {
                cfFormat: 15, // CF_HDROP
                dwAspect: DVASPECT_CONTENT.0,
                lindex: -1,
                tymed: TYMED_HGLOBAL.0 as _,
                ..Default::default()
            };
            assert!(data.QueryGetData(&format).is_ok());
            drop(data);
            OleUninitialize();
        }
    }
}
