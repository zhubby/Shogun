# Packaging Icons

Run `make icons` after changing icon source files.
This regenerates macOS, Linux, and Windows packaging icons.

`assets/icons/macos.png` is the canonical source for macOS app icons.
`make icons-macos` generates `packaging/macos/Shogun.icns` from that file.
Copy it into the app bundle's `Contents/Resources` directory alongside an `Info.plist` that references `Shogun.icns`.

`assets/icons/icon.png` is the canonical source for Linux and other runtime icons.
`make icons-linux` regenerates the Linux hicolor PNGs.
The Linux hicolor PNGs under `packaging/linux/hicolor/` are intended for installation under `share/icons/hicolor/`, and `packaging/linux/io.github.zhubby.Shogun.desktop` should be installed under `share/applications/`.

`make icons-windows` generates `packaging/windows/Shogun.ico` from `assets/icons/icon.png`.
The Windows package is a portable zip that includes the icon as an asset; the runtime window icon is set by winit. `packaging/windows/package.ps1` builds with native PowerShell, verifies the staged installation, and includes licenses, playing instructions, a file manifest, and a ZIP checksum. It uses the checked-in icon without regenerating it.

All package entry points stage runtime resources through the executable's `--stage-runtime-assets` command and the embedded `packaging/runtime-assets.json` allowlist. Finished images retain their original bytes. Authoring originals, previews and generation tools remain in the source repository; `ASSET-SOURCES.zh-CN.md` explains the bundled provenance records. The destination must be a new directory.

The runtime Bevy/winit icon path only affects platforms where winit supports window icons, such as Linux on X11.
macOS Dock/Finder icons require the bundle `.icns`, and Linux Wayland launchers require the `.desktop` file plus installed hicolor icons.

Package commands:

```text
make package-macos
make package-linux
make package-windows
make package
```

On Windows without Make, use `powershell -NoProfile -ExecutionPolicy Bypass -File packaging/windows/package.ps1`. See `windows/README.md` for debug packages and reuse of an existing build.
