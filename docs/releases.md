# 在 GitHub 和 Gitee 同步发布

默认同步发布 Full 和 Lite。只更新 Full 时，将 crates/lite/Cargo.toml 的 version 固定为已发布的 Lite 版本，根清单使用新版本。恢复同时发布时改回 version.workspace = true。两个平台的同名附件必须逐字节相同。仓库镜像传递提交和标签，附件需要单独发布。

| 版本 | Git 标签 | 发行版附件 |
| --- | --- | --- |
| Full | `vX.Y.Z` | `AutomaticDarkColor-vX.Y.Z-windows-x64.zip` 和 `SHA256SUMS.txt` |
| Lite | `lite-vX.Y.Z` | `AutomaticDarkColor-Lite-vX.Y.Z-windows-x64.zip` 和同一份 `SHA256SUMS.txt` |

## 自动发布

两个平台使用同一份构建产物。更新 Cargo.toml、Cargo.lock、CHANGELOG 和两份 README 的版本与下载地址，提交并推送到 Gitee 的 main。等 GitHub 镜像同步后，在干净的 main 工作区运行以下命令。

```powershell
python -X utf8 scripts/ReleaseCI.py tag
```

命令读取 Cargo 版本并核对本地和两个远端的 main、下载入口与已有标签。它向 Gitee 推送本次版本对应的标签，不会覆盖已存在的标签。此命令是发布操作，普通代码推送和 PR 不会发布。发布后仍要在两个平台核对最终结果。

1. Gitee 的现有镜像将标签同步至 GitHub。Windows x64 工作流只为 `vX.Y.Z` 构建，运行测试、打包并校验所选版本的 ZIP 和清单。Lite 标签不会重复构建。
2. [Publish Full and Lite](https://github.com/WangShuobin61/Adaptive-dark-wallpaper/actions/workflows/release.yml) 在该构建通过后运行主分支的受信任脚本。它核对仓库、工作流、标签、主分支历史、Cargo 版本、构建摘要和文件清单，不执行发行包中的程序。
3. 发布前检查 Gitee 令牌对目标项目的访问权限，并确认本次所有标签都指向该构建的提交。同步更新两版时先发布 Lite，再发布 Full。脚本跳过内容相同的附件，检测到冲突就停止。最后重新下载两边的全部附件并逐字节比较。
4. 若网络或授权导致中断，在原发布工作流上选择 **Re-run failed jobs**，保留同一个 Windows 构建。不要重新压缩文件或移动标签。两个平台的写操作不能原子提交，部分成功时应复用原始构建补传。

### 密钥和只读验证

`dual-release` 环境仅允许 main 分支部署。`GITEE_TOKEN` 存储在该环境中，GitHub 使用工作流临时令牌。普通构建不需要这两个发布凭据。轮换令牌时仅授予 Gitee `projects` 项目权限，在安全终端执行以下命令并在隐藏输入提示中粘贴新令牌。请勿把令牌放入命令参数、代码或日志。

```powershell
gh secret set GITEE_TOKEN --env dual-release --repo WangShuobin61/Adaptive-dark-wallpaper
```

在 main 手动运行发布工作流只检查授权和已发布版本，不执行写操作。可用以下命令复核 1.0.0。检查成功表示可以读取目标项目，实际新建和上传权限会在正式发布时检验。

```powershell
gh workflow run release.yml --ref main -R WangShuobin61/Adaptive-dark-wallpaper -f verify_version=1.0.0
```

## 手动恢复

以下 1.0.0 为同时发布两版的示例。单独发布 Full 时，改用对应版本和目录，给 Release.py 添加 --full-only，核对两个发行页共四个附件。

仅在自动发布无法恢复时使用。GitHub 环境密钥不能从本机读回。若本机没有独立的 Gitee 令牌，可用下方网页流程补传。

1. 从该提交一次成功的 Windows x64 构建中取出两个 ZIP 和一份 SHA256SUMS.txt。把三份文件放在同一目录。发布前检查构建来源和测试结果。重跑时保留原文件，重新压缩可能改变哈希。
2. 用 `gh auth status --hostname github.com` 确认已登录 GitHub。在当前进程环境中通过密钥管理工具提供具备目标仓库发行权限的 `GITEE_TOKEN`。无需 Gitee CLI。不要把令牌写入仓库、参数、日志或聊天。
3. 在仓库根目录运行以下命令。将示例版本号和目录换成本次版本。只有显式指定 `--publish` 才会写入远端。

```powershell
python -X utf8 scripts/Release.py 1.0.0 --dir dist/published-1.0.0 --publish
```

脚本的目标固定为本项目两个仓库。它先核对四个标签和本地校验清单，逐个比对已有附件，跳过相同文件。若同名文件不同会停止，不会删除或替换。发布按 Lite、Full 顺序执行。两个平台不能进行原子提交，网络中断时可用原文件重新运行，只补缺少的条目。发布后脚本公开回下载两站所有附件。

## 没有 Gitee API 令牌时

保留同一批构建产物，使用 [GitHub Releases](https://github.com/WangShuobin61/Adaptive-dark-wallpaper/releases) 和 [Gitee 发行版](https://gitee.com/nllg2002/Adaptive-dark-wallpaper/releases) 网页补齐缺失的版本或附件。在 Gitee 创建发行版时选择已有标签，填写标题、适用场景、启动方式及 ZIP 的 SHA-256，上传上表中的两个文件。正式版不要勾选预览版本。

## 只读复核

```powershell
python -X utf8 scripts/Release.py 1.0.0 --dir dist/published-1.0.0
```

只读模式使用 Python 3.11+ 和 Git，无需令牌。确认输出的提交正确、两个平台共八个附件全部通过，并分别检查四个发行版均已公开。保存本次正式包和校验清单。记录两个平台的 Full、Lite 发行页链接。若某一平台仍有缺失，请注明未完成项。
