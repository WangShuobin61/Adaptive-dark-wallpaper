use adc_core::*;
use adc_engine::*;
use std::{
    env, fs, io,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::*, System::Diagnostics::ToolHelp::*, UI::WindowsAndMessaging::*,
};

pub fn agent() -> PathBuf {
    env::current_exe()
        .unwrap()
        .with_file_name("AutomaticDarkColor-Worker.exe")
}
pub fn task(action: &str) -> Result<bool, String> {
    let ps = PathBuf::from(env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
        .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let out = Command::new(ps)
        .creation_flags(0x08000000)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("task.ps1"),
        ])
        .env("ADC_AGENT", agent())
        .env("ADC_ACTION", action)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr)
            .chars()
            .take(480)
            .collect());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim() == "on")
}
pub fn has_powertoys() -> bool {
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut e = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut found = false;
        let mut ok = Process32FirstW(snapshot, &mut e);
        while ok != 0 {
            let name = String::from_utf16_lossy(
                &e.szExeFile[..e
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(e.szExeFile.len())],
            );
            if name.eq_ignore_ascii_case("PowerToys.LightSwitchService.exe") {
                found = true;
                break;
            }
            ok = Process32NextW(snapshot, &mut e)
        }
        CloseHandle(snapshot);
        found
    }
}
pub fn ask(msg: &str) -> bool {
    unsafe {
        MessageBoxW(
            GetForegroundWindow(),
            wide(msg).as_ptr(),
            wide("AutomaticDarkColor").as_ptr(),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
        ) == IDYES
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum State {
    Full,
    Lite,
    Off,
}
pub fn state() -> State {
    if signal(STOP, false) {
        State::Full
    } else if instance_exists() {
        State::Lite
    } else {
        State::Off
    }
}
pub fn image_ok(p: &Path) -> Result<(), String> {
    decode(p).map(drop)
}
fn decode(p: &Path) -> Result<image::DynamicImage, String> {
    let failure = || format!("Invalid picture / 无法打开图片\n{}", p.display());
    if !p.is_file() || !p.is_absolute() {
        return Err(failure());
    }
    let mut r = image::ImageReader::open(p)
        .map_err(|_| failure())?
        .with_guessed_format()
        .map_err(|_| failure())?;
    if !matches!(
        r.format(),
        Some(image::ImageFormat::Jpeg | image::ImageFormat::Png | image::ImageFormat::Bmp)
    ) {
        return Err(failure());
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(320 * 1024 * 1024);
    r.limits(limits);
    r.decode().map_err(|_| failure())
}
pub fn apply(cfg: &Config, switch_lite: bool) -> Result<(), String> {
    let file = config_path();
    cfg.check()?;
    if cfg.wallpaper {
        let p = &cfg.profiles[cfg.active];
        image_ok(&p.light)?;
        image_ok(&p.dark)?;
    }
    if !agent().is_file() {
        return Err("Missing AutomaticDarkColor-Worker.exe".into());
    }
    let old = fs::read_to_string(&file).ok();
    if let Some(data) = &old {
        store(&file.with_extension("toml.bak"), data)?;
    }
    cfg.save(&file)?;
    let mut paused = false;
    let run = || -> io::Result<_> { Command::new(agent()).creation_flags(0x08000000).spawn() };
    let result = (|| -> Result<(), String> {
        if signal(RELOAD, true) {
            return Ok(());
        }
        if switch_lite {
            task("pause")?;
            paused = true;
            for _ in 0..40 {
                if state() == State::Off {
                    break;
                }
                thread::sleep(Duration::from_millis(75));
            }
        }
        let mut worker = run().map_err(|e| e.to_string())?;
        for _ in 0..60 {
            if signal(STOP, false) {
                return Ok(());
            }
            if worker.try_wait().ok().flatten().is_some() {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
        let _ = worker.kill();
        Err("Worker unavailable / 启动失败，请确认其他版本已退出".into())
    })();
    if result.is_err() {
        if let Some(data) = old {
            let _ = store(&file, &data);
        } else {
            let _ = fs::remove_file(&file);
        }
        if paused {
            let _ = task("restore");
        }
    }
    result
}
pub fn open_dir() {
    let path = config_path();
    let dir = path.parent().unwrap();
    let _ = fs::create_dir_all(dir);
    let _ = Command::new("explorer.exe").arg(dir).spawn();
}
pub fn locale_zh() -> bool {
    unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() & 0x3ff == 4 }
}
pub async fn locate() -> windows::core::Result<(f64, f64)> {
    use windows::Devices::Geolocation::*;
    use windows::Foundation::TimeSpan;
    let permission = Geolocator::RequestAccessAsync()?.await?;
    if permission != GeolocationAccessStatus::Allowed {
        return Err(windows::core::Error::from_hresult(windows::core::HRESULT(
            0x80070005u32 as i32,
        )));
    }
    let loc = Geolocator::new()?
        .GetGeopositionAsyncWithAgeAndTimeout(
            TimeSpan {
                Duration: 36_000_000_000,
            },
            TimeSpan {
                Duration: 120_000_000,
            },
        )?
        .await?;
    let pos = loc.Coordinate()?.Point()?.Position()?;
    Ok((pos.Latitude, pos.Longitude))
}

pub fn thumbnail(p: &Path) -> Option<std::sync::Arc<gpui::RenderImage>> {
    let mut data = decode(p).ok()?.thumbnail(480, 300).into_rgba8();
    for pixel in data.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Some(std::sync::Arc::new(gpui::RenderImage::new(vec![
        image::Frame::new(data),
    ])))
}
