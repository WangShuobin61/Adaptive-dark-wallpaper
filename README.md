# Windows 深浅色壁纸同步

`Sync-ThemeWallpaper.exe` 由登录任务 `\AutomaticDarkColor\ThemeWallpaperSync` 启动。日常使用只需要这个程序和两张壁纸。PowerToys Light Switch 负责按日出日落切换系统模式，手动切换系统模式也能触发换图。

程序启动时同步一次，随后等待 Windows 注册表变更通知。它读取当前用户的 `Themes\Personalize\SystemUsesLightTheme`，仅在系统模式改变时换图。单独切换应用模式不会换图。正常运行时没有定时轮询，读取设置、注册监听或换图失败时会在 10 秒后重试。

## 文件

- `Sync-ThemeWallpaper.rs` 是完整 Rust 源码，仅使用标准库和 Windows API。
- `Cargo.toml` 指定源码路径和发布版编译选项。
- `ThemeWallpaperSync.xml` 是本机 Rust 版登录任务的导出备份，包含本机账户标识与绝对路径。分享源码时可只分享 `.rs` 和 `Cargo.toml`。
- `Sync-ThemeWallpaper.ps1` 是原 PowerShell 版本的备份。请避免和 Rust 版同时运行。

## 更换壁纸

在任务计划程序里打开上述任务，编辑“操作”中的参数。保留双引号，将对应文件替换为图片的绝对路径。默认参数如下。

```text
-LightWallpaper "C:\WINDOWS\Web\Wallpaper\Windows\img0.jpg" -DarkWallpaper "C:\WINDOWS\Web\Wallpaper\Windows\img19.jpg"
```

保存后结束并重新运行该任务，新参数即可生效。

## 重新编译

只有重新编译才需要 Windows Rust 工具链和对应的链接器。原程序使用 Rust 1.100.1，目标为 `x86_64-pc-windows-gnu`。在此目录打开 PowerShell，使用 Cargo 编译。

```powershell
cargo build --release --offline
```

默认生成 `target\release\Sync-ThemeWallpaper.exe`。也可以直接使用 rustc 编译到单独的目录。

```powershell
New-Item -ItemType Directory -Force -Path .\build | Out-Null
rustc --edition=2021 --crate-name theme_wallpaper_sync -C opt-level=s -C panic=abort -C lto -C strip=symbols .\Sync-ThemeWallpaper.rs -o .\build\Sync-ThemeWallpaper.exe
```

这两种命令都保留目录中的在用版本。要启用新版本，先在任务计划程序中结束任务，备份原程序，用新程序替换同名文件，然后重新运行任务。
