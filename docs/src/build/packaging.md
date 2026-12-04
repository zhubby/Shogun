# 跨平台打包

项目通过 Makefile 支持三个平台的打包。

## 打包命令

```bash
make package-macos    # dist/Shogun-0.1.0-macos.zip
make package-linux    # dist/shogun-0.1.0-linux.tar.gz
make package-windows  # dist/shogun-0.1.0-windows.zip
make package          # 全平台
```

## macOS

- 构建 `.app` bundle（`dist/macos/Shogun.app`）
- 包含 `Contents/Resources/assets` 目录
- 生成 `.icns` 图标文件
- 打包为 `.zip`

## Linux

- 构建 FHS 兼容目录结构
- 包含 `hicolor` 图标主题
- 打包为 `.tar.gz`

## Windows

- 原生 PowerShell 脚本构建可执行文件并按运行资源清单暂存 assets；使用已提交的 `.ico`，不依赖 macOS 图标工具
- 打包中文游玩说明、项目许可、字体许可、winit 许可及修补说明和各文件 SHA-256 清单
- 从系统临时目录执行无窗口安装检查，确认包内资源、923 条中文界面消息，以及全部五个剧本、34 个可选开局的合法首批军令；计数写入包清单
- 生成 `.zip` 及旁边的 `.sha256`；每次构建使用独立暂存目录，不删除旧目录

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File packaging/windows/package.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File packaging/windows/package.ps1 -BuildProfile debug
```

执行策略参数仅作用于这次 PowerShell 进程。默认生成 release；debug 包在文件名中明确标记。已有构建可传 `-SkipBuild -BinaryPath <路径>` 复用。脚本从 Cargo 的 JSON 构建结果获取真实可执行文件路径。

## 运行资源清单

`packaging/runtime-assets.json` 是资源暂存和安装自检共同使用的清单，编译进程序。Windows 打包器和 macOS/Linux 的 Makefile 入口均调用 `--stage-runtime-assets <源 assets> <新目标目录>`：保留菜单、字体及许可、音乐、边界、运行用全国地形图、成品人物 PNG 和来源说明，排除高清原件、地图制作分块、联系表、生成工具和请求记录。运行图按原字节复制，不降低画质，也不改动源仓库资源。

暂存前检查全部必需资源及路径；目标目录必须不存在，源与目标不能重叠。缺失、空文件、链接或重复路径使操作失败，不覆盖已有文件。未制作可选地形与立绘的开发树仍可按既有回退绘制；当前发行包应包含全部已完成的成品资源。安装报告与包清单记录资源数量、字节数、立绘数量和地形存在状态，打包器核对暂存和安装检查结果一致。

Makefile 在宿主平台执行资源暂存命令；交叉编译时可能额外构建宿主程序。Windows 运行包仍不要求玩家安装 Cargo、Python 或 Node.js。来源说明为随包的 `ASSET-SOURCES.zh-CN.md`；其中引用的原件与制作工具保留于源仓库。

ZIP 使用 .NET 共享读取压缩，避免刚自检过的程序与 PowerShell 独占文件读取冲突。先写入唯一候选 ZIP，完成后再替换正式发行包，压缩失败不会把原包换成不完整文件。

## 图标生成

```bash
make icons            # 生成所有平台图标
make icons-macos      # 仅 macOS (.icns)
make icons-linux      # 仅 Linux (hicolor PNG)
make icons-windows    # 仅 Windows (.ico)
```

图标源文件：
- `assets/icons/icon.png` — 通用图标
- `assets/icons/macos.png` — macOS 专用图标
- `assets/icons/banner_logo.png` — 主菜单横幅

## 资产路径

打包后的应用需要在不同目录结构中找到资产：

```
macOS .app:   Shogun.app/Contents/Resources/assets/
Linux FHS:    /usr/share/shogun/assets/
Windows:      shogun/assets/
开发环境:     ./assets/
```

`runtime_assets_dir()` 自动探测正确的路径。

界面翻译在 debug 和 release 中均嵌入二进制；`build.rs` 跟踪 `locales/` 和 `migrations/`，修改翻译或资料迁移后会重新构建。资源检查可单独运行：

```powershell
./shogun.exe --verify-installation
```

该检查不会创建 Bevy 窗口，也不访问玩家的设置、存档或历史资料库。检查失败时返回非零状态并指出缺失资源。英文文案与英文游玩说明已移除，语言检查数量固定为 1；旧设置中的英文偏好会解析为中文。

Windows GitHub Actions 流水线复用同一个 PowerShell 打包脚本，上传 ZIP 和校验文件；目前由 `workflow_dispatch` 手动触发，不自动发布到外部分发平台。

流水线在打包前另运行 winit 的 Windows 失效监视器回归。发行包包含 `THIRD-PARTY-NOTICES.zh-CN.md`、`winit-LICENSE.txt` 和 `winit-SHOGUN-PATCH.md`，说明项目内窗口库的来源及修改范围。
