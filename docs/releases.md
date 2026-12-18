# 在 GitHub 和 Gitee 同步发布

每个稳定版本都有 Full 和 Lite 两个发行版。两个平台的同名附件必须逐字节相同。仓库镜像传递提交和标签，附件需要单独发布。

| 版本 | Git 标签 | 发行版附件 |
| --- | --- | --- |
| Full | `vX.Y.Z` | `AutomaticDarkColor-vX.Y.Z-windows-x64.zip` 和 `SHA256SUMS.txt` |
| Lite | `lite-vX.Y.Z` | `AutomaticDarkColor-Lite-vX.Y.Z-windows-x64.zip` 和同一份 `SHA256SUMS.txt` |

## 发布新版本

1. 更新版本号、锁文件、更新日志和两份 README 的下载表。用 `python -B scripts/test_release.py` 测试发布逻辑。
2. 将两个标签指向同一份已测试的提交，等 [Gitee](https://gitee.com/nllg2002/Adaptive-dark-wallpaper/tags) 与 [GitHub](https://github.com/WangShuobin61/Adaptive-dark-wallpaper/tags) 标签同步。不要移动已有版本的标签。
3. 从该提交一次成功的 Windows x64 构建中取出两个 ZIP 和一份 SHA256SUMS.txt。把三份文件放在同一目录。发布前检查构建来源和测试结果。重跑时保留原文件，重新压缩可能改变哈希。
4. 用 `gh auth status --hostname github.com` 确认已登录 GitHub。在当前进程环境中通过密钥管理工具提供具备目标仓库发行权限的 `GITEE_TOKEN`。无需 Gitee CLI。不要把令牌写入仓库、参数、日志或聊天。
5. 在仓库根目录运行以下命令。将示例版本号和目录换成本次版本。只有显式指定 `--publish` 才会写入远端。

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
