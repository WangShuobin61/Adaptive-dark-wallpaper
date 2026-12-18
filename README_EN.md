# AutomaticDarkColor

[简体中文](README.md) · [Build and test](CONTRIBUTING.md) · [Changelog](changelog/README.md)

AutomaticDarkColor is an event-driven Windows x64 utility for matching desktop pictures and appearance to daylight, a fixed schedule or the Windows system theme. No PowerToys installation is required.

![Compact GPUI picture settings](docs/screenshots/pictures.png)

Select a picture pair to bring it to the top of page one. Click **Apply** to activate it. Open **About → History** to browse changes, or use **View** to read the bundled license and component notices.

## Choose an edition

**Choose Full to schedule Windows themes and wallpapers together.** Choose Lite if you already switch the system theme manually or through a tool such as PowerToys Light Switch. Both editions run without PowerToys.

| Windows x64 | GitHub | Gitee |
| --- | --- | --- |
| Full 1.1.0 | [Download ZIP](https://github.com/WangShuobin61/Adaptive-dark-wallpaper/releases/download/v1.1.0/AutomaticDarkColor-v1.1.0-windows-x64.zip) | [Download ZIP](https://gitee.com/nllg2002/Adaptive-dark-wallpaper/releases/download/v1.1.0/AutomaticDarkColor-v1.1.0-windows-x64.zip) |
| Lite 1.0.0 | [Download ZIP](https://github.com/WangShuobin61/Adaptive-dark-wallpaper/releases/download/lite-v1.0.0/AutomaticDarkColor-Lite-v1.0.0-windows-x64.zip) | [Download ZIP](https://gitee.com/nllg2002/Adaptive-dark-wallpaper/releases/download/lite-v1.0.0/AutomaticDarkColor-Lite-v1.0.0-windows-x64.zip) |
| Release notes and SHA-256 | [GitHub Releases](https://github.com/WangShuobin61/Adaptive-dark-wallpaper/releases) | [Gitee Releases](https://gitee.com/nllg2002/Adaptive-dark-wallpaper/releases) |

Both hosts carry identical ZIP files and `SHA256SUMS.txt`. Choose either host.

| Feature | Full | Lite |
| --- | --- | --- |
| Sync wallpaper with Windows | Select Windows mode | Automatic at launch |
| Theme control | Select system, apps and wallpaper independently | Wallpaper only |
| Sunrise and sunset | Offline calculation with independent offsets up to ±3 hours | Follows changes made by an external scheduler |
| Location | Built-in cities, coordinates or Windows location on request | No location needed |
| Fixed times | Two local times, including schedules across midnight | No built-in schedule |
| Manual override | Until next switch, 30 minutes, 1 hour, 2 hours or indefinitely | Follows manual system theme changes |
| Static pictures | JPG, PNG and BMP with previews, file picker and drag and drop | JPG, PNG and BMP via two path arguments |
| Wallpaper profiles | Up to 50 pairs, five per page, current pair first | One pair per launch |
| Settings and tray | Chinese and English GPUI window, optional tray icon | No settings window or tray icon |
| Configuration | TOML, import, export, backup and portable mode | Command line or task arguments |
| Sign-in | Toggle in General | Included scripts to install, update and remove the task |
| Background operation | Registry events and scheduled timers | Registry events with no idle polling |
| Launch after extraction | `AutomaticDarkColor.exe` with its worker alongside | Standalone `Sync-ThemeWallpaper.exe` |

Only one worker can run at a time. In Windows mode, changing just the app theme leaves the wallpaper alone. Both editions use one static wallpaper across displays and read the default pictures from Windows.

## Resource usage (1.0.0 measurements)

| Windows x64 sample | Full | Lite |
| --- | ---: | ---: |
| Approximate 1.0.0 ZIP size | 4.33 MiB | 138 KiB |
| Worker executable | 633 KiB | 323.5 KiB |
| Worker working set | 9.61 MiB | 6.67 MiB |
| Worker private commit | 1.48 MiB | 1.21 MiB |
| CPU time added over 4 idle seconds | 0 ms | 0 ms |

The workers ran separately on the same PC. Working set includes shared pages. Private commit measures committed memory private to the process. These figures overlap and should not be added together. The separate Full settings process used about 27 MiB of private commit in one sample after browsing previews. It exits when the window closes.

These are brief development measurements. The 0 ms result means no measurable increase during that sample. Switching themes and decoding images use CPU time. Results vary with Windows, graphics hardware and image size. 1 MiB = 1,024 KiB.

## Full

Keep both executables together. Launch **AutomaticDarkColor.exe** and choose pictures on the Pictures tab. Select Sun cycle, Fixed time, Manual, or Windows on Schedule. Pick a city, enter coordinates, or request Windows location on Location. Solar times use the system time zone.

General controls which targets change. **Save only** writes configuration for the next launch. **Apply** starts or reloads the worker. Enable sign-in separately after saving. Closing the window releases the UI. Open the application again to adjust settings or stop the worker under About.

To override a schedule, select a duration and light or dark, then apply. Use Resume and Apply to return early. Avoid running two independent theme schedulers. Windows mode works with existing tools such as PowerToys Light Switch.

The default file is `%LOCALAPPDATA%\AutomaticDarkColor\config.toml`. Create an empty `portable.flag` beside the programs before launch to store configuration next to them. Exported settings can contain private paths and coordinates. Remove them before sharing.

## Lite

Run `Sync-ThemeWallpaper.exe` with optional `-LightWallpaper` and `-DarkWallpaper` absolute paths. For automatic sign-in, use the included PowerShell scripts from the extracted directory. Stop any manually launched instance first.

```powershell
.\Install.ps1 -LightWallpaper 'D:\Pictures\Day.jpg' -DarkWallpaper 'D:\Pictures\Night.jpg'
```

Pass `-Preview` to inspect the command or `-Update` to change an existing installation at the same path. Lite follows **system** appearance. An application-only switch does not affect it.

## Removing

Full and Lite share a single-instance lock. Disable Full auto-start first to restore a previously disabled Lite task. Stop the Full worker in About and close the window. Use `.\Uninstall.ps1` from the Lite directory to remove the Lite task. Delete the extracted files when done. Your last desktop appearance stays in place.

## Requirements and licensing

Windows x64, a Direct3D 11-capable graphics driver for Full, and Windows PowerShell with Task Scheduler for sign-in management. Uses static JPG, PNG or BMP image files and a single wallpaper across monitors. Bundled executables are unsigned. Code is MIT except third-party components. The text field adapts GPUI's Apache-2.0 example. See [LICENSE](LICENSE), [GPUI license](licenses/GPUI-APACHE.txt) and the release notices.
