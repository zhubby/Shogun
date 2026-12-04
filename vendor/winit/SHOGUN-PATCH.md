# Windows 失效监视器修补

上游：winit 0.30.13，crates.io 包校验和 `a6755fa58a9f8350bd1e472d4c3fcc25f824ec358933bba33306d0b63df5978d`，提交 `e9809ef54b18499bb4f2cac945719ecc2a61061b`。保留原始 Apache-2.0 许可及其余平台源码；根项目用 `[patch.crates-io]` 引用本目录，不改动全局 Cargo 缓存。

原 Windows 实现在显示器枚举之后直接对 `GetMonitorInfoW` 解包；显示拓扑变化导致句柄失效时，`MonitorHandle::size` 或 `name` 会以 OS 1461 退出。修补只修改 Windows 的 `monitor.rs`、`window.rs`：

- 枚举期间捕获有效几何信息，跳过已失效、没有有效快照的枚举项。
- 查询尺寸和位置时优先使用实时信息，查询失败后使用该句柄创建时捕获的几何信息；没有快照则返回零尺寸和原点。
- 名称缺失时返回 `None`，本机标识可回退到带句柄值的稳定标识；刷新率及视频模式仍使用实时查询，不把旧模式当作有效模式。
- 相等、排序和哈希仍只取本机句柄，几何快照不改变显示器身份。
- 申请独占全屏时，显示器已消失或设置视频模式失败，保留原全屏状态并返回；退出独占模式的恢复失败记录警告，继续恢复窗口，而非断言退出。

故障回归无需断开真实显示器，使用 Windows 明确无效的零句柄：

```powershell
cargo test --manifest-path vendor/winit/Cargo.toml --locked -j 1 --lib platform_impl::windows::monitor::tests
```

未修补版本的对应测试稳定返回 OS 1461 并失败，记录在根项目 `target/monitor-before.log`。修补后还覆盖快照几何、实时信息优先及身份一致性。测试在 Windows 上运行；根项目的玩法测试不能替代本目录的故障回归。

升级 winit 时，应先核对上游是否已处理相同竞态，重放这些回归后移除或重新应用修补。不要只删除根项目的路径补丁而保留未验证的窗口库。
