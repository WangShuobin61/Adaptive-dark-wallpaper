//! Receive broadcast time/power changes on a hidden top-level window.
//! The same thread owns the tray icon and dispatches messages.
use adc_core::{ThemeKey, APPS, SYSTEM, THEME};
use std::{
    io,
    mem::size_of,
    ptr::{null, null_mut},
    sync::atomic::{AtomicBool, Ordering},
};
use windows_sys::{
    w,
    Win32::{
        Foundation::*,
        System::{LibraryLoader::GetModuleHandleW, Registry::*},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};
const ICON_MSG: u32 = WM_APP + 37;
static UPDATED: AtomicBool = AtomicBool::new(false);

pub fn write_theme(key: &ThemeKey, system: bool, apps: bool, light: bool) -> io::Result<()> {
    let value = u32::from(light);
    let mut dirty = false;
    let mut result = Ok(());
    for (enabled, name, current) in [(system, SYSTEM, key.light()), (apps, APPS, key.apps())] {
        if enabled && current != Some(light) {
            let code = unsafe {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    THEME,
                    name,
                    REG_DWORD,
                    (&value as *const u32).cast(),
                    4,
                )
            };
            if code != 0 {
                result = Err(io::Error::from_raw_os_error(code as i32));
            } else {
                dirty = true;
            }
        }
    }
    if dirty {
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0,
                w!("ImmersiveColorSet") as isize,
                SMTO_ABORTIFHUNG | SMTO_NORMAL,
                500,
                null_mut(),
            );
        }
    }
    result
}
unsafe extern "system" fn handler(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMECHANGE | WM_POWERBROADCAST | WM_DISPLAYCHANGE => {
            UPDATED.store(true, Ordering::Relaxed);
            PostMessageW(hwnd, WM_NULL, 0, 0);
            return 1;
        }
        WM_SETTINGCHANGE if lp != 0 => {
            // Time zone changes also arrive as setting changes. Avoid dereferencing broadcast data.
            UPDATED.store(true, Ordering::Relaxed);
            PostMessageW(hwnd, WM_NULL, 0, 0);
        }
        ICON_MSG if lp as u32 == WM_LBUTTONUP || lp as u32 == WM_RBUTTONUP => {
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe.with_file_name("AutomaticDarkColor.exe"))
                    .spawn();
            }
        }
        WM_CLOSE => {
            PostQuitMessage(0);
            return 0;
        }
        _ => (),
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}
pub struct Desktop {
    hwnd: HWND,
    tray: bool,
    taskbar: u32,
}
impl Desktop {
    pub fn new() -> io::Result<Self> {
        unsafe {
            let instance = GetModuleHandleW(null());
            let class = w!("AutomaticDarkColor.Agent.v1");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(handler),
                hInstance: instance,
                lpszClassName: class,
                ..Default::default()
            };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                class,
                w!("AutomaticDarkColor Agent"),
                0,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if hwnd.is_null() {
                return Err(io::Error::last_os_error());
            }
            Ok(Self {
                hwnd,
                tray: false,
                taskbar: RegisterWindowMessageW(w!("TaskbarCreated")),
            })
        }
    }
    pub fn tray(&mut self, show: bool) {
        if show == self.tray {
            return;
        }
        unsafe {
            // MAKEINTRESOURCEW(1) is an integer resource identifier, never dereferenced.
            let mut icon = LoadIconW(GetModuleHandleW(null()), std::ptr::without_provenance(1));
            if icon.is_null() {
                icon = LoadIconW(null_mut(), IDI_APPLICATION);
            }
            let mut data = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: self.hwnd,
                uID: 1,
                uFlags: NIF_TIP | NIF_ICON | NIF_MESSAGE,
                uCallbackMessage: ICON_MSG,
                hIcon: icon,
                ..Default::default()
            };
            for (dst, src) in data
                .szTip
                .iter_mut()
                .zip("AutomaticDarkColor".encode_utf16())
            {
                *dst = src;
            }
            if Shell_NotifyIconW(if show { NIM_ADD } else { NIM_DELETE }, &data) != 0 || !show {
                self.tray = show;
            }
        }
    }
    pub fn pump(&mut self) -> Option<bool> {
        let mut msg = MSG::default();
        unsafe {
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    return None;
                }
                if msg.message == self.taskbar && self.tray {
                    self.tray = false;
                    self.tray(true);
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        Some(UPDATED.swap(false, Ordering::Relaxed))
    }
}
impl Drop for Desktop {
    fn drop(&mut self) {
        self.tray(false);
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }
}
