# 第三方许可补充

本发行版使用 winit 0.30.13，作者为 The winit contributors 及 Pierre Krieger，项目地址为 https://github.com/rust-windowing/winit ，采用 Apache License 2.0。完整许可随包保存在 `winit-LICENSE.txt`。

本项目对其 Windows 监视器查询及独占全屏失效处理进行了修改，用于避免显示器句柄失效导致游戏退出；版本号及其他平台实现保持不变。修改说明随包保存在 `winit-SHOGUN-PATCH.md`，源码位于项目的 `vendor/winit`。

中文字体的许可继续保存在 `assets/fonts/OFL.txt`。本文件补充本次修改涉及的许可信息，不替代各资源目录中的原有许可。
