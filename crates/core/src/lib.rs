//! Small shared Win32 layer. Nothing here requires a renderer, timer or config file.
use std::{
    ffi::OsStr,
    io,
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    ptr::{null, null_mut},
};
use windows_sys::{
    w,
    Win32::{
        Foundation::*,
        System::{Registry::*, Threading::*},
        UI::WindowsAndMessaging::*,
    },
};
pub const INSTANCE: &str = r"Local\ThemeWallpaperSync.Rust.11D98437";
pub const RELOAD: &str = r"Local\AutomaticDarkColor.Reload.v1";
pub const STOP: &str = r"Local\AutomaticDarkColor.Stop.v1";
pub const THEME: *const u16 =
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
pub const SYSTEM: *const u16 = w!("SystemUsesLightTheme");
pub const APPS: *const u16 = w!("AppsUseLightTheme");
pub fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}
pub fn defaults() -> [PathBuf; 2] {
    let dir = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into()))
        .join(r"Web\Wallpaper\Windows");
    [dir.join("img19.jpg"), dir.join("img0.jpg")]
}
fn own(h: HANDLE) -> io::Result<OwnedHandle> {
    if h.is_null() {
        Err(io::Error::last_os_error())
    } else {
        Ok(unsafe { OwnedHandle::from_raw_handle(h) })
    }
}
pub fn instance_exists() -> bool {
    own(unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, wide(INSTANCE).as_ptr()) }).is_ok()
}
pub fn lock(name: &str) -> io::Result<Option<OwnedHandle>> {
    let name = wide(name);
    unsafe {
        let handle = CreateMutexW(null(), 0, name.as_ptr());
        let exists = GetLastError() == ERROR_ALREADY_EXISTS;
        let handle = own(handle)?;
        Ok((!exists).then_some(handle))
    }
}
pub fn event(name: &str) -> io::Result<OwnedHandle> {
    let n = wide(name);
    own(unsafe {
        CreateEventW(
            null(),
            0,
            0,
            if name.is_empty() { null() } else { n.as_ptr() },
        )
    })
}
pub fn signal(name: &str, send: bool) -> bool {
    let Ok(h) = own(unsafe { OpenEventW(EVENT_MODIFY_STATE, 0, wide(name).as_ptr()) }) else {
        return false;
    };
    !send || unsafe { SetEvent(h.as_raw_handle()) != 0 }
}
pub fn set_wallpaper(path: &Path) -> io::Result<()> {
    if !path.is_absolute() || !path.is_file() {
        return Err(io::ErrorKind::NotFound.into());
    }
    let mut buf = wide(path);
    if unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            buf.as_mut_ptr().cast(),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
fn read(key: HKEY, apps: bool) -> Option<bool> {
    let mut value = 0u32;
    let mut len = 4;
    let status = unsafe {
        RegGetValueW(
            key,
            null(),
            if apps { APPS } else { SYSTEM },
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut value as *mut u32).cast(),
            &mut len,
        )
    };
    (status == ERROR_SUCCESS && value <= 1).then_some(value == 1)
}
pub struct ThemeKey(HKEY);
impl Drop for ThemeKey {
    fn drop(&mut self) {
        unsafe {
            RegCloseKey(self.0);
        }
    }
}
impl ThemeKey {
    pub fn open() -> io::Result<Self> {
        let mut key = null_mut();
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                THEME,
                0,
                KEY_QUERY_VALUE | KEY_NOTIFY,
                &mut key,
            )
        };
        if status != 0 {
            Err(io::Error::from_raw_os_error(status as i32))
        } else {
            Ok(Self(key))
        }
    }
    pub fn light(&self) -> Option<bool> {
        read(self.0, false)
    }
    pub fn apps(&self) -> Option<bool> {
        read(self.0, true)
    }
    pub fn arm(&self, event: &OwnedHandle) -> io::Result<()> {
        let status = unsafe {
            RegNotifyChangeKeyValue(
                self.0,
                0,
                REG_NOTIFY_CHANGE_LAST_SET,
                event.as_raw_handle(),
                1,
            )
        };
        if status != 0 {
            Err(io::Error::from_raw_os_error(status as i32))
        } else {
            Ok(())
        }
    }
}
pub fn wait(handle: &OwnedHandle, timeout: u32) -> io::Result<bool> {
    match unsafe { WaitForSingleObject(handle.as_raw_handle(), timeout) } {
        WAIT_OBJECT_0 => Ok(true),
        WAIT_TIMEOUT => Ok(false),
        _ => Err(io::Error::last_os_error()),
    }
}
#[derive(Default)]
pub struct Retry(u32);
impl Retry {
    pub fn timeout(&mut self, success: bool) -> u32 {
        if success {
            self.0 = 0;
            return INFINITE;
        }
        self.0 = (self.0 * 2).clamp(10_000, 600_000);
        self.0
    }
}
pub fn notice(title: &str, msg: &str) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(msg).as_ptr(),
            wide(title).as_ptr(),
            MB_OK | MB_SETFOREGROUND,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retry_resets() {
        let mut r = Retry::default();
        assert_eq!(r.timeout(false), 10_000);
        for _ in 0..10 {
            r.timeout(false);
        }
        assert_eq!(r.timeout(false), 600_000);
        assert_eq!(r.timeout(true), INFINITE);
        assert_eq!(r.timeout(false), 10_000);
    }
    #[test]
    fn single_instance() {
        let name = format!(r"Local\ADC.Test.{}", std::process::id());
        let lock1 = lock(&name).unwrap().unwrap();
        assert!(lock(&name).unwrap().is_none());
        drop(lock1);
        assert!(lock(&name).unwrap().is_some());
    }
    #[test]
    fn signals() {
        let name = format!(r"Local\ADC.Event.{}", std::process::id());
        let e = event(&name).unwrap();
        assert!(signal(&name, true));
        assert!(wait(&e, 500).unwrap());
        assert!(!wait(&e, 0).unwrap());
    }
}
