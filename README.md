# AutomaticDarkColor

[English](README_EN.md) · [配置参考](docs/configuration.md) · [开发与测试](CONTRIBUTING.md) · [更新记录](changelog/README.md)

让 Windows 的系统主题、应用外观和桌面壁纸一起切换。可按日出日落或指定时间自动运行，也可以只让壁纸跟随系统。

Rust · GPUI · Windows x64 · MIT

| 常规 | 壁纸方案 | 关于 |
| --- | --- | --- |
| ![常规](docs/screenshots/general.png) | ![壁纸](docs/screenshots/pictures.png) | ![关于](docs/screenshots/about.png) |

从 **关于 → 更新日志** 查看版本历史。同页可访问作者主页、仓库及反馈入口，或打开随包提供的许可证与组件声明。

## 选择版本

**想让 Windows 自己按日出日落切换主题，选 Full。** 已在用 PowerToys Light Switch，或习惯手动切换系统主题，只想让壁纸跟着换，选 Lite。两个版本都可独立运行，无需安装 PowerToys。

| Windows x64 | GitHub | Gitee 国内下载 |
| --- | --- | --- |
| Full 完整版 1.1.0 | [下载 ZIP](https://github.com/WangShuobin61/Adaptive-dark-wallpaper/releases/download/v1.1.0/AutomaticDarkColor-v1.1.0-windows-x64.zip) | [下载 ZIP](https://gitee.com/nllg2002/Adaptive-dark-wallpaper/releases/download/v1.1.0/AutomaticDarkColor-v1.1.0-windows-x64.zip) |
| Lite 极简版 1.0.0 | [下载 ZIP](https://github.com/WangShuobin61/Adaptive-dark-wallpaper/releases/download/lite-v1.0.0/AutomaticDarkColor-Lite-v1.0.0-windows-x64.zip) | [下载 ZIP](https://gitee.com/nllg2002/Adaptive-dark-wallpaper/releases/download/lite-v1.0.0/AutomaticDarkColor-Lite-v1.0.0-windows-x64.zip) |
| 发行说明与 SHA-256 | [GitHub Releases](https://github.com/WangShuobin61/Adaptive-dark-wallpaper/releases) | [Gitee Releases](https://gitee.com/nllg2002/Adaptive-dark-wallpaper/releases) |

同一版本在两个平台使用相同的 ZIP 和 `SHA256SUMS.txt`，任选一处下载即可。

| 功能 | Full 完整版 | Lite 极简版 |
| --- | --- | --- |
| 系统深浅色变化后换图 | 支持，选择「跟随系统」 | 支持，启动后自动跟随 |
| 独立控制主题 | 可分别切换 Windows 系统、应用和壁纸 | 只换壁纸，不修改主题 |
| 日出日落 | 离线计算，日出和日落可各自提前或推迟最多 3 小时 | 由外部工具切换系统主题 |
| 位置来源 | 内置城市、手动经纬度、按需请求 Windows 定位 | 无需位置 |
| 固定时间 | 自定义浅色、深色时间，可跨午夜 | 无内置计划 |
| 手动覆盖计划 | 到下次切换、30 分钟、1 小时、2 小时或持续覆盖 | 直接跟随 Windows 的手动切换 |
| 静态图片 | JPG、PNG、BMP，支持预览、点选和拖放 | JPG、PNG、BMP，通过两个路径参数指定 |
| 壁纸方案 | 最多 50 组，每页 5 组，当前置顶 | 每次启动指定一组 |
| 设置与托盘 | 中英文 GPUI 窗口，托盘图标可选 | 无设置窗口和托盘图标 |
| 配置管理 | TOML、导入导出、备份、便携模式 | 命令行参数或计划任务参数 |
| 登录时启动 | 在「常规」页开启 | 随包提供安装、更新和卸载任务的脚本 |
| 后台运行 | 注册表事件，按计划设置定时器 | 注册表事件，正常等待时不轮询 |
| 解压后启动 | `AutomaticDarkColor.exe`，保留同目录的后台程序 | `Sync-ThemeWallpaper.exe`，可单独运行 |

两个版本共用单实例锁，同一时间只运行一个后台。跟随系统时，仅修改应用颜色不会换图。两版都使用一张静态壁纸覆盖所有显示器，默认从本机读取 Windows 自带图片。

## 资源占用（1.0.0 实测）

| Windows x64 本机实测 | Full 完整版 | Lite 极简版 |
| --- | ---: | ---: |
| 1.0.0 下载包（约） | 4.33 MiB | 138 KiB |
| 后台程序文件大小 | 633 KiB | 323.5 KiB |
| 后台工作集 | 9.61 MiB | 6.67 MiB |
| 后台私有提交 | 1.48 MiB | 1.21 MiB |
| 空闲 4 秒内新增 CPU 时间 | 0 ms | 0 ms |

两版在同一台电脑上分开运行，表中内存只计后台。工作集包含共享页面，私有提交表示进程独占的已提交内存，两者不能相加。Full 打开设置并浏览壁纸预览时，界面进程单独采样的私有提交约为 27 MiB，关窗后该进程退出。

这是开发期间的短时样本。0 ms 表示采样窗口内未测到 CPU 时间增加，切换主题或解码图片时仍会使用 CPU。实际占用随系统、显卡和图片大小变化。1 MiB = 1,024 KiB。

## 完整版上手

1. 保持两个 EXE 在同一目录，打开 **AutomaticDarkColor.exe**。首次打开默认跟随 Windows，不会立即改动桌面。
2. 在 **壁纸** 页点击或拖放 JPG、PNG、BMP 图片。每页最多显示 5 组，用左右箭头翻页。点选一组后，它会回到第一页顶部，点击 **应用** 后生效。
3. 在 **计划** 页选择 **日出日落**，到 **位置** 页选择城市、输入经纬度，或主动请求一次 Windows 定位。也可以选 **定时** 并填写两个 24 小时时间。
4. 在 **常规** 页选择要控制的系统主题、应用主题和桌面壁纸。点击 **应用** 启动或更新当前后台。**仅保存** 会写入下次启动使用的配置。
5. 如需每次登录运行，保存后开启 **登录时自动启动完整版**。登录任务单独管理。关闭设置窗口会释放图形界面，后台继续同步。

要临时指定外观，在计划页选好保持时长，再选浅色或深色并应用。选 **恢复计划** 后再次应用即可提前结束。固定时间和太阳计划也会尊重外部系统主题切换，直到下一次计划。

已有 PowerToys Light Switch 或其他自动主题工具时，建议使用跟随系统，或自行关闭重复调度。应用不会更改 PowerToys 设置。

### 从 Lite 切换到 Full

两个版本共用单实例锁。Full 识别到正在运行的 Lite 登录任务时，先询问是否暂停本次运行。启用 Full 登录启动会单独请求确认，并停用已识别的 Lite 任务。关闭 Full 登录启动时会恢复之前被它停用的 Lite 任务。手动启动的 Lite 需要先自行退出。

## 极简版上手

双击 `Sync-ThemeWallpaper.exe` 使用系统自带的 img0.jpg 和 img19.jpg。自定义路径可在 PowerShell 中指定。

```powershell
.\Sync-ThemeWallpaper.exe -LightWallpaper 'D:\Pictures\Day.jpg' -DarkWallpaper 'D:\Pictures\Night.jpg'
```

要登录时启动，请先退出手动启动的实例，在解压目录运行以下命令。可附加 `-Preview` 只检查路径和参数。

```powershell
.\Install.ps1 -LightWallpaper 'D:\Pictures\Day.jpg' -DarkWallpaper 'D:\Pictures\Night.jpg'
```

已有同一路径的任务可用 `-Update` 更换参数。任务名为 `\AutomaticDarkColor\ThemeWallpaperSync`。Lite 读取系统模式，单独切换应用模式不会换图。

## 配置与隐私

- 默认配置在 `%LOCALAPPDATA%\AutomaticDarkColor\config.toml`。可在首次打开前于程序旁创建空文件 `portable.flag` 使用便携配置。
- 设置通过本机 TOML 保存，城市查询和日出日落计算离线运行。使用系统定位时由 Windows 提供位置。无账号、遥测或后台更新请求。
- 导出配置包含本机路径和坐标。公开问题报告前请删除这些信息。
- 支持统一静态壁纸。多屏独立图片、Windows 聚焦和幻灯片可能与同步冲突。应用会替换当前静态壁纸，请先留存原图。
- [运行机制和实测数据](docs/architecture.md) · [详细选项](docs/configuration.md)

## 停止与卸载

完整版先关闭登录启动，再到 **关于** 页停止同步后台，退出窗口后删除解压目录。如需清除配置，再删除个人配置文件夹。Lite 版在原解压目录执行 `.\Uninstall.ps1`，再删除文件。卸载保留桌面当前主题和图片。

## 构建

使用有 MSVC、Windows SDK 和稳定版 Rust 的 x64 开发者 PowerShell，安装 Python 3.11+ 用于生成第三方声明。运行 `.\scripts\Build.ps1`，只构建极简版可加 `-LiteOnly`。详见 [CONTRIBUTING.md](CONTRIBUTING.md)。

项目代码使用 [MIT](LICENSE)。输入组件改编自 [GPUI](https://github.com/zed-industries/gpui) 的 Apache-2.0 示例，详见 [许可](licenses/GPUI-APACHE.txt)。发布包内附第三方声明。
