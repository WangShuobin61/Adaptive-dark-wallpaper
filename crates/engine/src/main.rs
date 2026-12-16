#![windows_subsystem = "windows"]
mod desktop;
use adc_core::*;
use adc_engine::*;
use chrono::Local;
use desktop::*;
use std::{
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    process::ExitCode,
    ptr::null,
};
use windows_sys::Win32::{Foundation::*, System::Threading::*, UI::WindowsAndMessaging::*};

fn run(mut cfg: Config) -> io::Result<()> {
    let stop = event(STOP)?;
    let reload = event(RELOAD)?;
    let changed = event("")?;
    let raw = unsafe { CreateWaitableTimerW(null(), 0, null()) };
    if raw.is_null() {
        return Err(io::Error::last_os_error());
    }
    let timer = unsafe { OwnedHandle::from_raw_handle(raw) };
    let handles = [
        stop.as_raw_handle(),
        reload.as_raw_handle(),
        changed.as_raw_handle(),
        timer.as_raw_handle(),
    ];
    let mut desktop = Desktop::new()?;
    let mut key = ThemeKey::open()?;
    let mut retry = Retry::default();
    let mut armed = false;
    let mut previous = None;
    let mut applied = None;
    let mut external = false;
    let mut temporary = None;
    let mut last_error = false;
    let config = config_path();
    let status = config.with_extension("status");
    let _ = std::fs::remove_file(&status);
    loop {
        desktop.tray(cfg.tray);
        if !armed {
            if key.arm(&changed).is_err() {
                key = ThemeKey::open()?;
                key.arm(&changed)?;
            }
            armed = true;
        }
        let now = Local::now();
        let current = key.light();
        let observed = if cfg.system { current } else { key.apps() };
        let p = plan(&cfg, now, current.unwrap_or(true));
        // Honor external manual switches through the next planned transition.
        if external
            && matches!(cfg.mode, Mode::Solar | Mode::Clock)
            && (cfg.system || cfg.apps)
            && observed.is_some()
            && previous.is_some()
            && observed != previous
            && !p.overridden
        {
            temporary = Some((
                observed.unwrap_or(p.light),
                p.scheduled_next.unwrap_or_else(|| tomorrow(now)),
            ));
        }
        if temporary.is_some_and(|(_, until)| until <= now) {
            temporary = None;
        }
        let light = temporary.map_or(p.light, |(v, _)| v);
        let mut error = None;
        if cfg.mode != Mode::Follow {
            if let Err(e) = write_theme(&key, cfg.system, cfg.apps, light) {
                error = Some(format!("Theme / 主题: {e}"));
            }
        } else if current.is_none() {
            error = Some("System theme unavailable / 无法读取主题".into());
        }
        previous = if cfg.system { key.light() } else { key.apps() };
        if cfg.wallpaper
            && applied != Some(light)
            && (cfg.mode != Mode::Follow || current.is_some())
        {
            let profile = &cfg.profiles[cfg.active];
            let file = if light { &profile.light } else { &profile.dark };
            match set_wallpaper(file) {
                Ok(()) => applied = Some(light),
                Err(e) => error = Some(format!("Wallpaper / 壁纸: {e}")),
            }
        }
        if let Some(msg) = &error {
            if !last_error {
                let _ = store(&status, msg);
            }
        } else if last_error {
            let _ = std::fs::remove_file(&status);
        }
        last_error = error.is_some();
        let timeout = retry.timeout(!last_error);
        let next = temporary.map(|(_, until)| until).or(p.next);
        let next = if matches!(cfg.mode, Mode::Clock | Mode::Solar) {
            Some(next.map_or_else(|| tomorrow(now), |t| t.min(tomorrow(now))))
        } else {
            next
        };
        if let Some(t) = next {
            // Absolute UTC deadline in 100 ns units since the Windows epoch.
            let deadline = (t.timestamp() + 11_644_473_600) * 10_000_000;
            if unsafe { SetWaitableTimer(timer.as_raw_handle(), &deadline, 0, None, null(), 0) }
                == 0
            {
                return Err(io::Error::last_os_error());
            }
        } else {
            unsafe {
                CancelWaitableTimer(timer.as_raw_handle());
            }
        }
        external = false;
        let start = std::time::Instant::now();
        loop {
            let remaining = if timeout == INFINITE {
                timeout
            } else {
                timeout.saturating_sub(start.elapsed().as_millis() as u32)
            };
            match unsafe {
                MsgWaitForMultipleObjectsEx(
                    4,
                    handles.as_ptr(),
                    remaining,
                    QS_ALLINPUT,
                    MWMO_INPUTAVAILABLE,
                )
            } {
                0 => {
                    let _ = std::fs::remove_file(status);
                    return Ok(());
                }
                1 => {
                    match Config::load(&config) {
                        Ok(new) => {
                            cfg = new;
                            applied = None;
                            temporary = None;
                            retry = Retry::default();
                        }
                        Err(e) => {
                            let _ = store(&status, &e);
                            continue;
                        }
                    }
                    break;
                }
                2 => {
                    armed = false;
                    external = true;
                    break;
                }
                3 | WAIT_TIMEOUT => break,
                4 => match desktop.pump() {
                    None => return Ok(()),
                    Some(true) => break,
                    Some(false) => continue,
                },
                _ => return Err(io::Error::last_os_error()),
            }
        }
    }
}
fn main() -> ExitCode {
    let path = config_path();
    let cfg = match Config::load(&path) {
        Ok(v) => v,
        Err(e) => {
            let _ = store(&path.with_extension("status"), &e);
            return ExitCode::from(2);
        }
    };
    let _guard = match lock(INSTANCE) {
        Ok(Some(g)) => g,
        Ok(None) => {
            return if signal(RELOAD, true) {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(3)
            }
        }
        Err(_) => return ExitCode::FAILURE,
    };
    match run(cfg) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = store(&path.with_extension("status"), &e.to_string());
            ExitCode::FAILURE
        }
    }
}
