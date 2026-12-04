# Bevy 集成

`src/core/` 使用 Bevy 0.18 作为游戏引擎框架，主要利用其窗口管理、资产加载和 ECS 系统。

## App 构建

```rust
App::new()
    .add_plugins(DefaultPlugins
        .set(RenderPlugin { ... })     // 平台渲染后端
        .set(AssetPlugin { ... })      // 资产目录配置
        .set(WindowPlugin { ... })      // 窗口分辨率/模式
    )
    .add_plugins(RenderLifecyclePlugin) // 交换链重建前释放失去相机的视图
    .add_plugins(EguiPlugin { bindless_mode_array_size: None, ..default() })
    .add_plugins(AppIconPlugin)          // 窗口图标
    .init_collection::<MainMenuAssets>() // 主菜单资产
    .insert_resource(GameUiState::new()) // UI 状态
    .add_systems(Startup, setup_camera)
    .add_systems(Update, sync_main_menu_bgm)
    .add_systems(EguiPrimaryContextPass, (prepare_assets, game_ui_system).chain())
    .run();
```

## 系统调度

| 系统 | 调度时机 | 职责 |
|------|----------|------|
| `setup_camera` | `Startup` | 创建 2D 摄像机 |
| `sync_main_menu_bgm` | `Update` | 同步主菜单 BGM 状态 |
| `set_window_icon_on_created` | `Update`，主线程 | 设置原生窗口图标 |
| `release_orphaned_view_targets` | `Render` 的 `ManageViews`，在 `create_surfaces` 前 | 释放已无 `ExtractedCamera` 的旧 `ViewTarget` |
| `prepare_main_menu_assets_for_egui` | `EguiPrimaryContextPass` | 准备 egui 纹理资产 |
| `game_ui_system` | `EguiPrimaryContextPass` | 主 UI 渲染入口 |

## Windows 图形兼容

Windows 默认使用硬件 DirectX 12，避免部分旧 Vulkan 驱动能创建窗口却一直白屏。`renderer_settings()` 保留显式的 `WGPU_BACKEND` 环境变量覆盖，其他平台仍使用引擎默认后端。egui 关闭纹理数组绑定，采用常规逐纹理绑定；无需改变玩法、地图资产或存档格式。

软件渲染保留为 `start-compatible.cmd` 的可选入口。安装自检和无窗口测试不能证明图形兼容；发行版还需在不设置后端及软件渲染环境变量时实际检查菜单、新局、月度报告和存档读取。

`WINIT_WINDOWS` 是线程局部存储。图标系统使用 `NonSendMarker` 强制在主线程运行，避免工作线程看到空窗口列表；对应调度回归会在移除该约束后失败。

Windows 的监视器句柄可能在枚举与读取信息之间失效。项目内 `vendor/winit` 对现用 0.30.13 作局部修补：保留枚举时有效几何信息，读取失败使用快照，名称、刷新率与视频模式返回缺失结果；已经失效、没有有效快照的枚举项不进入 Bevy 的监视器清单。句柄比较仍以本机标识为准，避免尺寸变化被当作新显示器。独占全屏申请失败时保留原状态，退出全屏的恢复失败不会断言退出。补丁覆盖被实测触发的 `GetMonitorInfoW` OS 1461 查询 panic，不代表所有驱动或显示拓扑变化均已实测。

最小化时窗口尺寸可变为零。Bevy 0.18 此时移除 `ExtractedCamera`，但可能留下持有上一帧交换链纹理视图的 `ViewTarget`；引擎自带的尺寸变化清理只遍历仍有相机的实体，会漏过该引用，导致 DirectX 12 的 `ResizeBuffers` 失败。`RenderLifecyclePlugin` 在渲染世界中补充清理失去相机的视图，系统顺序保证延迟删除在 `create_surfaces` 前应用。仍有相机的视图沿用引擎现有清理流程；恢复窗口后照常创建新视图，不忽略 wgpu 校验错误，也不关闭并行渲染。

## 资产路径解析

游戏需要支持多种运行环境（开发、macOS .app、Linux 安装、Windows 便携）：

```
候选路径（按优先级）：
1. 可执行文件目录/../Resources/assets   (macOS .app)
2. 可执行文件目录/assets               (Windows/Linux 便携)
3. 可执行文件目录/../../share/shogun/assets  (Linux FHS 安装)
4. 当前工作目录/assets                 (开发环境)
5. CARGO_MANIFEST_DIR/assets           (cargo run)
```

`runtime_assets_dir()` 依次检查候选路径，返回第一个存在的目录。

## 最小 ECS 使用

项目有意最小化 ECS 的使用——大部分状态存在 `GameUiState` 资源中，而不是分散到多个组件/实体。这是因为：

- 策略游戏的状态高度耦合，拆分到 ECS 组件会增加复杂度
- egui 即时模式渲染需要每帧访问完整状态
- 存档/读档操作需要完整的状态快照

<!-- TODO: 补充 Bevy 版本升级注意事项 -->
