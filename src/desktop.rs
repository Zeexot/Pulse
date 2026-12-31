use super::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    cell::RefCell,
    os::windows::ffi::OsStrExt,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{LibraryLoader::GetModuleHandleW, Registry::*},
    UI::{Shell::*, WindowsAndMessaging::*},
};
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn fill(out: &mut [u16], s: &str) {
    for (a, b) in out.iter_mut().zip(s.encode_utf16()) {
        *a = b
    }
    *out.last_mut().unwrap() = 0;
}
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
fn startup_command() -> std::io::Result<Vec<u16>> {
    let mut value = vec![34];
    value.extend(std::env::current_exe()?.as_os_str().encode_wide());
    value.extend(wide("\" --startup --no-cpu"));
    Ok(value)
}
pub fn starts() -> bool {
    let Ok(value) = startup_command() else {
        return false;
    };
    let mut buf = vec![0u16; value.len()];
    let mut len = (buf.len() * 2) as u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(RUN).as_ptr(),
            wide("Zeexot.Pulse").as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut len,
        ) == 0
            && buf == value
    }
}
pub fn startup(on: bool) -> std::io::Result<()> {
    let cmd = startup_command()?;
    let mut key = null_mut();
    unsafe {
        let err = RegCreateKeyW(HKEY_CURRENT_USER, wide(RUN).as_ptr(), &mut key);
        if err != 0 {
            return Err(std::io::Error::from_raw_os_error(err as i32));
        }
        let name = wide("Zeexot.Pulse");
        let err = if on {
            RegSetValueExW(
                key,
                name.as_ptr(),
                0,
                REG_SZ,
                cmd.as_ptr().cast(),
                (cmd.len() * 2) as u32,
            )
        } else {
            RegDeleteValueW(key, name.as_ptr())
        };
        RegCloseKey(key);
        if err == 0 || (!on && err == ERROR_FILE_NOT_FOUND) {
            Ok(())
        } else {
            Err(std::io::Error::from_raw_os_error(err as i32))
        }
    }
}
const CALLBACK: u32 = WM_APP + 178;
#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    Open,
    Settings,
    Mini,
    Quit,
}
struct ShellState {
    ctx: Context,
    action: Option<Action>,
    restart: u32,
    active: bool,
    minimize: bool,
}
thread_local! {static STATE:RefCell<Option<ShellState>>=const{RefCell::new(None)};}
fn data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut d: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    d.cbSize = std::mem::size_of_val(&d) as u32;
    d.hWnd = hwnd;
    d.uID = 1;
    d
}
fn add(hwnd: HWND) -> bool {
    let mut d = data(hwnd);
    d.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
    d.uCallbackMessage = CALLBACK;
    fill(&mut d.szTip, "Pulse");
    unsafe {
        d.hIcon = LoadIconW(GetModuleHandleW(null()), 101usize as *const u16);
        Shell_NotifyIconW(NIM_ADD, &d) != 0
    }
}
fn show(hwnd: HWND) {
    unsafe {
        ShowWindow(hwnd, SW_RESTORE);
        SetForegroundWindow(hwnd);
    }
}
fn menu(hwnd: HWND) -> Option<Action> {
    unsafe {
        let m = CreatePopupMenu();
        if m.is_null() {
            return None;
        }
        for (id, s) in [
            (1, "Открыть Pulse"),
            (2, "Настройки"),
            (3, "Компактный режим"),
            (4, "Выход"),
        ] {
            if id == 4 {
                AppendMenuW(m, MF_SEPARATOR, 0, null());
            }
            AppendMenuW(m, MF_STRING, id, wide(s).as_ptr());
        }
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let n = TrackPopupMenu(
            m,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            hwnd,
            null(),
        );
        DestroyMenu(m);
        PostMessageW(hwnd, WM_NULL, 0, 0);
        match n {
            1 => Some(Action::Open),
            2 => Some(Action::Settings),
            3 => Some(Action::Mini),
            4 => Some(Action::Quit),
            _ => None,
        }
    }
}
// All subclass notifications run on the window thread. Never hold a RefCell
// borrow across a Windows call: a popup menu pumps nested messages.
unsafe extern "system" fn proc(
    hwnd: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    _: usize,
) -> isize {
    let (restart, minimize) = STATE.with_borrow(|s| {
        s.as_ref()
            .map(|s| (s.restart, s.active && s.minimize))
            .unwrap_or_default()
    });
    if msg != 0 && msg == restart {
        let ok = add(hwnd);
        STATE.with_borrow_mut(|s| {
            if let Some(s) = s {
                s.active = ok
            }
        });
        if !ok {
            show(hwnd)
        }
    } else if msg == CALLBACK + 1 {
        if STATE.with_borrow(|s| s.as_ref().is_some_and(|s| s.active)) {
            unsafe {
                ShowWindow(hwnd, SW_HIDE);
                SetTimer(hwnd, 0x5055, 1000, None);
            }
        }
        return 0;
    } else if msg == WM_SYSCOMMAND && w & 0xfff0 == SC_MINIMIZE as usize && minimize {
        unsafe {
            ShowWindow(hwnd, SW_HIDE);
            SetTimer(hwnd, 0x5055, 1000, None);
        }
        return 0;
    } else if msg == WM_TIMER && w == 0x5055 {
        // Windows suppresses normal repaint requests for hidden windows.
        unsafe {
            if IsWindowVisible(hwnd) != 0 {
                KillTimer(hwnd, w);
            } else {
                PostMessageW(hwnd, WM_PAINT, 0, 0);
            }
        }
        return 0;
    } else if msg == CALLBACK {
        let action = match l as u32 {
            WM_LBUTTONUP | NIN_BALLOONUSERCLICK => Some(Action::Open),
            WM_RBUTTONUP => menu(hwnd),
            _ => None,
        };
        if let Some(a) = action {
            if a != Action::Quit {
                show(hwnd)
            }
            STATE.with_borrow_mut(|s| {
                if let Some(s) = s {
                    s.action = Some(a);
                    s.ctx.request_repaint()
                }
            });
        }
        return 0;
    }
    unsafe { DefSubclassProc(hwnd, msg, w, l) }
}
// Draw the digits into a BGRA bitmap. CreateIcon expects rows bottom-up.
fn temperature(value: u8, color: Color32) -> HICON {
    const DIGITS: [[u8; 5]; 10] = [
        [7, 5, 5, 5, 7],
        [2, 6, 2, 2, 7],
        [7, 1, 7, 4, 7],
        [7, 1, 7, 1, 7],
        [5, 5, 7, 1, 1],
        [7, 4, 7, 1, 7],
        [7, 4, 7, 5, 7],
        [7, 1, 2, 2, 2],
        [7, 5, 7, 5, 7],
        [7, 5, 7, 1, 7],
    ];
    let mut pixels = [0xff0c1018u32; 1024];
    let digits = value.to_string();
    let n = digits.len();
    let w = if n > 2 { 2 } else { 4 };
    let left = (32 - (4 * n - 1) * w) / 2;
    for (i, d) in digits.bytes().enumerate() {
        for (row, bits) in DIGITS[(d - b'0') as usize].iter().enumerate() {
            for col in 0..3 {
                if bits & (4 >> col) != 0 {
                    for dy in 0..4 {
                        for dx in 0..w {
                            pixels[(25 - row * 4 - dy) * 32 + left + (4 * i + col) * w + dx] =
                                u32::from_be_bytes([255, color.r(), color.g(), color.b()]);
                        }
                    }
                }
            }
        }
    }
    unsafe {
        CreateIcon(
            GetModuleHandleW(null()),
            32,
            32,
            1,
            32,
            [0; 128].as_ptr(),
            pixels.as_ptr().cast(),
        )
    }
}
pub struct Tray(HWND);
impl Tray {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let Ok(RawWindowHandle::Win32(h)) = cc.window_handle().map(|x| x.as_raw()) else {
            return Self(null_mut());
        };
        let hwnd = h.hwnd.get() as HWND;
        unsafe {
            if SetWindowSubclass(hwnd, Some(proc), 177, 0) == 0 {
                return Self(null_mut());
            }
            let restart = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
            let active = add(hwnd);
            STATE.set(Some(ShellState {
                ctx: cc.egui_ctx.clone(),
                action: None,
                restart,
                active,
                minimize: false,
            }));
        }
        Self(hwnd)
    }
    pub fn active(&self) -> bool {
        STATE.with_borrow(|s| s.as_ref().is_some_and(|s| s.active))
    }
    pub fn poll(&self, minimize: bool) -> Option<Action> {
        STATE.with_borrow_mut(|s| {
            let s = s.as_mut()?;
            s.minimize = minimize;
            s.action.take()
        })
    }
    pub fn hide(&self) {
        if self.active() {
            unsafe {
                // eframe makes the native window visible after its first paint.
                PostMessageW(self.0, CALLBACK + 1, 0, 0);
            }
        }
    }
    pub fn restore(&self) {
        if !self.0.is_null() {
            show(self.0)
        }
    }
    pub fn tooltip(&self, s: &str, badge: Option<(u8, Color32)>) {
        if !self.active() {
            return;
        }
        let mut d = data(self.0);
        d.uFlags = NIF_TIP | NIF_ICON;
        fill(&mut d.szTip, s);
        unsafe {
            d.hIcon = if let Some((v, c)) = badge {
                temperature(v, c)
            } else {
                LoadIconW(GetModuleHandleW(null()), 101usize as *const u16)
            };
            Shell_NotifyIconW(NIM_MODIFY, &d);
            if badge.is_some() && !d.hIcon.is_null() {
                DestroyIcon(d.hIcon);
            }
        }
    }
    pub fn notify(&self, title: &str, msg: &str, sound: bool) {
        if !self.active() {
            return;
        }
        let mut d = data(self.0);
        d.uFlags = NIF_INFO;
        d.dwInfoFlags = NIIF_INFO | if sound { 0 } else { NIIF_NOSOUND };
        fill(&mut d.szInfoTitle, title);
        fill(&mut d.szInfo, msg);
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &d);
        }
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                KillTimer(self.0, 0x5055);
                RemoveWindowSubclass(self.0, Some(proc), 177);
                Shell_NotifyIconW(NIM_DELETE, &data(self.0));
            }
            STATE.set(None);
        }
    }
}
