// Build on Windows: rustc --edition=2021 -C opt-level=s -C panic=abort -C lto -C strip=symbols Sync-ThemeWallpaper.rs -o Sync-ThemeWallpaper.exe
#![windows_subsystem = "windows"]

use std::env;
use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::ptr::{null, null_mut};
use std::thread;
use std::time::Duration;

const THEME_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const HKEY_CURRENT_USER: RawHandle = -2147483647isize as RawHandle;
const KEY_QUERY_VALUE: u32 = 0x0001;
const KEY_NOTIFY: u32 = 0x0010;
const RRF_RT_REG_DWORD: u32 = 0x0010;
const REG_NOTIFY_CHANGE_LAST_SET: u32 = 0x0004;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 258;
const INFINITE: u32 = u32::MAX;
const RETRY_MS: u32 = 10_000;
const ERROR_ALREADY_EXISTS: u32 = 183;
const SPI_SETDESKWALLPAPER: u32 = 0x0014;
const SPIF_UPDATEINIFILE: u32 = 1;
const SPIF_SENDCHANGE: u32 = 2;

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(parent: RawHandle, name: *const u16, options: u32,
                     access: u32, out: *mut RawHandle) -> i32;
    fn RegCloseKey(key: RawHandle) -> i32;
    fn RegGetValueW(key: RawHandle, subkey: *const u16, name: *const u16, flags: u32,
                    kind: *mut u32, data: *mut c_void, size: *mut u32) -> i32;
    fn RegNotifyChangeKeyValue(key: RawHandle, subtree: i32, filter: u32,
                               event: RawHandle, asynchronous: i32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateEventW(attributes: *const c_void, manual: i32, initial: i32,
                    name: *const u16) -> RawHandle;
    fn CreateMutexW(attributes: *const c_void, owner: i32, name: *const u16) -> RawHandle;
    fn GetLastError() -> u32;
    fn WaitForSingleObject(handle: RawHandle, milliseconds: u32) -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn SystemParametersInfoW(action: u32, param: u32, data: *const u16, flags: u32) -> i32;
}

fn wide(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain(std::iter::once(0)).collect()
}

struct Wallpapers {
    light: PathBuf,
    dark: PathBuf,
}

impl Wallpapers {
    fn from_args() -> Option<Self> {
        let folder = PathBuf::from(env::var_os("WINDIR")?).join(r"Web\Wallpaper\Windows");
        let mut files = Self {
            light: folder.join("img0.jpg"),
            dark: folder.join("img19.jpg"),
        };
        let mut args = env::args_os().skip(1);
        while let Some(flag) = args.next() {
            let path = PathBuf::from(args.next()?);
            if !path.is_absolute() {
                return None;
            }
            if flag.eq_ignore_ascii_case("-LightWallpaper") {
                files.light = path;
            } else if flag.eq_ignore_ascii_case("-DarkWallpaper") {
                files.dark = path;
            } else {
                return None;
            }
        }
        Some(files)
    }
}

fn set_wallpaper(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let name = wide(path.as_os_str());
    // This action takes a null-terminated input path and updates the active desktop.
    unsafe {
        SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, name.as_ptr(),
                              SPIF_UPDATEINIFILE | SPIF_SENDCHANGE) != 0
    }
}

struct ThemeKey(RawHandle);

impl Drop for ThemeKey {
    fn drop(&mut self) {
        unsafe { RegCloseKey(self.0); }
    }
}

impl ThemeKey {
    fn open() -> Option<Self> {
        let path = wide(OsStr::new(THEME_KEY));
        let mut key = null_mut();
        let result = unsafe {
            RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_QUERY_VALUE | KEY_NOTIFY, &mut key)
        };
        if result == 0 { Some(Self(key)) } else { None }
    }

    fn is_light(&self) -> Option<bool> {
        let name = wide(OsStr::new("SystemUsesLightTheme"));
        let mut value = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        let result = unsafe {
            RegGetValueW(self.0, null(), name.as_ptr(), RRF_RT_REG_DWORD, null_mut(),
                         std::ptr::addr_of_mut!(value).cast(), &mut size)
        };
        match (result, value) {
            (0, 0) => Some(false),
            (0, 1) => Some(true),
            _ => None,
        }
    }

    fn arm(&self, event: &OwnedHandle) -> bool {
        unsafe {
            RegNotifyChangeKeyValue(self.0, 0, REG_NOTIFY_CHANGE_LAST_SET,
                                    event.as_raw_handle(), 1) == 0
        }
    }
}

fn watch(files: &Wallpapers) -> Result<(), ()> {
    let event = unsafe { CreateEventW(null(), 0, 0, null()) };
    if event.is_null() {
        return Err(());
    }
    // The event outlives the key and its pending asynchronous notification.
    let event = unsafe { OwnedHandle::from_raw_handle(event) };
    let key = ThemeKey::open().ok_or(())?;
    let mut last_applied = None;
    loop {
        // Arm first so a change while reading the mode or applying the image is retained.
        if !key.arm(&event) {
            return Err(());
        }
        loop {
            let light = key.is_light();
            if let Some(mode) = light {
                if last_applied != light {
                    let path = if mode { &files.light } else { &files.dark };
                    if set_wallpaper(path) {
                        last_applied = light;
                    }
                }
            }
            // Retry transient failures without registering a second wait on the same key.
            let synced = light.is_some() && last_applied == light;
            let timeout = if synced { INFINITE } else { RETRY_MS };
            match unsafe { WaitForSingleObject(event.as_raw_handle(), timeout) } {
                WAIT_OBJECT_0 => break,
                WAIT_TIMEOUT => continue,
                _ => return Err(()),
            }
        }
    }
}

fn main() -> ExitCode {
    let Some(files) = Wallpapers::from_args() else { return ExitCode::from(2) };
    let name = wide(OsStr::new(r"Local\ThemeWallpaperSync.Rust.11D98437"));
    let mutex = unsafe { CreateMutexW(null(), 0, name.as_ptr()) };
    if mutex.is_null() {
        return ExitCode::FAILURE;
    }
    let already_running = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    let _instance = unsafe { OwnedHandle::from_raw_handle(mutex) };
    if already_running {
        return ExitCode::SUCCESS;
    }
    // Reopen the registry handle if the key was removed or recreated.
    loop {
        if watch(&files).is_err() {
            thread::sleep(Duration::from_millis(RETRY_MS.into()));
        }
    }
}
