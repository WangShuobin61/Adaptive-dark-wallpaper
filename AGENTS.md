# 发布约定

用户要求发布版本时，同时在 GitHub 和 Gitee 提供 Full 与 Lite 正式版。遵循 [双平台发布说明](docs/releases.md)。复用同一批 ZIP 和 SHA256SUMS.txt，四个发行页及其附件都通过验证后再报告发布完成。仅提交代码或推送标签不代表发布完成。

发布新版本时，从已同步的 main 运行 `python -X utf8 scripts/ReleaseCI.py tag`，跟踪 Windows x64 构建和 Publish Full and Lite 工作流。手动触发发布工作流只做只读检查。不要将令牌放入命令参数、源码、聊天或日志。
