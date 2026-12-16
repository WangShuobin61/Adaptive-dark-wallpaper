#![windows_subsystem = "windows"]
use adc_core::*;
use std::{ffi::OsString, io, path::PathBuf, process::ExitCode, thread, time::Duration};

fn parse(mut args: impl Iterator<Item = OsString>) -> Option<[PathBuf; 2]> {
    let mut files = defaults();
    while let Some(flag) = args.next() {
        let path = PathBuf::from(args.next()?);
        if !path.is_absolute() {
            return None;
        }
        if flag.eq_ignore_ascii_case("-LightWallpaper") {
            files[1] = path;
        } else if flag.eq_ignore_ascii_case("-DarkWallpaper") {
            files[0] = path;
        } else {
            return None;
        }
    }
    Some(files)
}
fn watch(files: &[PathBuf; 2]) -> io::Result<()> {
    let event = event("")?;
    let key = ThemeKey::open()?;
    let mut last = None;
    let mut retry = Retry::default();
    loop {
        // Arm before reading to retain a change during SPI_SETDESKWALLPAPER.
        key.arm(&event)?;
        loop {
            let mode = key.light();
            if let Some(light) = mode {
                if mode != last && set_wallpaper(&files[light as usize]).is_ok() {
                    last = mode
                }
            }
            if wait(&event, retry.timeout(mode.is_some() && last == mode))? {
                break;
            }
        }
    }
}
fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1).peekable();
    if args
        .peek()
        .is_some_and(|a| a == "--help" || a == "/?" || a == "--version")
    {
        notice("AutomaticDarkColor Lite",concat!("v",env!("CARGO_PKG_VERSION"),"\nSync-ThemeWallpaper.exe\n  -LightWallpaper \"C:\\Images\\day.jpg\"\n  -DarkWallpaper \"C:\\Images\\night.jpg\"\n\nBoth arguments are optional."));
        return ExitCode::SUCCESS;
    }
    let Some(files) = parse(args) else {
        return ExitCode::from(2);
    };
    let _guard = match lock(INSTANCE) {
        Ok(Some(g)) => g,
        Ok(None) => return ExitCode::SUCCESS,
        Err(_) => return ExitCode::FAILURE,
    };
    let mut retry = Retry::default();
    loop {
        if watch(&files).is_err() {
            thread::sleep(Duration::from_millis(retry.timeout(false).into()));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_flags() {
        let args = [
            "-lightwallpaper",
            r"D:\图片\明 亮.jpg",
            "-DarkWallpaper",
            r"\\server\share\dark.png",
        ];
        let paths = parse(args.into_iter().map(OsString::from)).unwrap();
        assert_eq!(paths[1].as_os_str(), args[1]);
        assert_eq!(paths[0].as_os_str(), args[3]);
        for bad in [
            vec!["-DarkWallpaper"],
            vec!["-LightWallpaper", "relative.png"],
            vec!["-other", r"D:\x.jpg"],
        ] {
            assert!(parse(bad.into_iter().map(OsString::from)).is_none())
        }
    }
}
