# AutomaticDarkColor

[简体中文](README.md) · [Build and test](CONTRIBUTING.md)

AutomaticDarkColor is an event-driven Windows x64 utility for matching desktop pictures and appearance to daylight, a fixed schedule or the Windows system theme. No PowerToys installation is required.

![Compact GPUI picture settings](docs/screenshots/pictures.jpg)

## Full

Keep both executables together. Launch **AutomaticDarkColor.exe** and choose pictures on the Pictures tab. Select Sun cycle, Fixed time, Manual, or Windows on Schedule. Pick a city, enter coordinates, or request Windows location on Location. Solar times use the system time zone.

General controls which targets change. **Save only** writes configuration for the next launch. **Apply** starts or reloads the worker. Enable sign-in separately after saving. Closing the window releases the UI. Open the application again to adjust settings or stop the worker under More.

To override a schedule, select a duration and light or dark, then apply. Use Resume and Apply to return early. Avoid running two independent theme schedulers. Windows mode works with existing tools such as PowerToys Light Switch.

The default file is `%LOCALAPPDATA%\AutomaticDarkColor\config.toml`. Create an empty `portable.flag` beside the programs before launch to store configuration next to them. Exported settings can contain private paths and coordinates. Remove them before sharing.

## Lite

Run `Sync-ThemeWallpaper.exe` with optional `-LightWallpaper` and `-DarkWallpaper` absolute paths. For automatic sign-in, use the included PowerShell scripts from the extracted directory. Stop any manually launched instance first.

```powershell
.\Install.ps1 -LightWallpaper 'D:\Pictures\Day.jpg' -DarkWallpaper 'D:\Pictures\Night.jpg'
```

Pass `-Preview` to inspect the command or `-Update` to change an existing installation at the same path. Lite follows **system** appearance. An application-only switch does not affect it.

## Removing

Full and Lite share a single-instance lock. Disable Full auto-start first to restore a previously disabled Lite task. Stop the Full worker in More and close the window. Use `.\Uninstall.ps1` from the Lite directory to remove the Lite task. Delete the extracted files when done. Your last desktop appearance stays in place.

## Requirements and licensing

Windows x64, a Direct3D 11-capable graphics driver for Full, and Windows PowerShell with Task Scheduler for sign-in management. Uses static JPG, PNG or BMP image files and a single wallpaper across monitors. Bundled executables are unsigned. Code is MIT except third-party components. The text field adapts GPUI's Apache-2.0 example. See [LICENSE](LICENSE), [GPUI license](licenses/GPUI-APACHE.txt) and the release notices.
