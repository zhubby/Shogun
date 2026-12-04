# Windows Packaging

`packaging/windows/Shogun.ico` is generated from `assets/icons/icon.png`.
Regenerate it with `make icons-windows`.
原生 Windows 打包器构建并检查便携 ZIP，包含 `shogun.exe`、资源、许可、中文游玩说明和文件哈希清单。游戏仅支持中文，英文说明和语言切换已移除。打包使用仓库内图标，无需 macOS `sips`、Python、Make 或 7-Zip。

`start-compatible.cmd` 为出现白屏或图形设备丢失的机器提供软件渲染入口，仅向游戏子进程设置 `WGPU_BACKEND=dx12` 与 `WGPU_FORCE_FALLBACK_ADAPTER=1`，不持久化环境变量或修改系统设置。

Windows 程序默认选择硬件 DirectX 12，界面使用常规逐纹理绑定以兼容较旧的集成显卡驱动。显式的 `WGPU_BACKEND` 环境变量仍可覆盖该选择；其他平台保留引擎的后端选择。

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File packaging/windows/package.ps1
```

The execution policy option applies only to that PowerShell process. The default build is release. For a local development package:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File packaging/windows/package.ps1 -BuildProfile debug
```

Use `-SkipBuild -BinaryPath <built-executable>` only when reusing a known build. A debug ZIP is explicitly named `shogun-<version>-windows-debug.zip`. Release ZIPs use `shogun-<version>-windows.zip`; both include a sibling `.sha256` checksum. Each run creates a fresh staging folder under `dist/windows/` and preserves earlier staging folders.

Before writing the ZIP, the built executable stages only files selected by `packaging/runtime-assets.json`. The same embedded list drives `--verify-installation` from the system temporary directory. It must resolve its own runtime assets, the embedded Chinese UI, and all historical scenarios. These commands are headless and do not access player data. Reusing a binary with `-SkipBuild` requires a build that supports the staging command.

成品立绘与运行地形逐字节复制，保留全部已制作的游戏图片。高清原件、联系表、地图制作分块、提示词和生成工具留在源仓库。包内 `ASSET-SOURCES.zh-CN.md` 与地图/立绘清单保留制作来源说明；源文件不被移动或删除。暂存目标必须是新目录，缺失必需资源或已有目标会使打包失败。

Compression uses .NET shared file reads, so verification does not conflict with PowerShell's exclusive source-file locking. A new ZIP is completed under a unique candidate name before it replaces the release archive.

After extracting, run `shogun.exe` from the extracted directory. Its `assets` folder must remain beside it. Saves, settings, and the editable historical catalog are stored separately in the system user data directory.

The current MSVC x64 build imports `VCRUNTIME140.dll`. The playing instructions list the Microsoft Visual C++ 2015–2022 x64 runtime and its official download link. The package does not bundle or install that system runtime.

The executable uses the runtime winit window icon path. Embedding `Shogun.ico` directly into `shogun.exe` is intentionally left to a future installer or resource-compilation step.
