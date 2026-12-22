# RePKG Studio

[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-red.svg)](LICENSE)

跨平台 Wallpaper Engine 壁纸浏览、纹理检查与批量解包提取工作台（Windows / Linux / macOS）。基于 Flutter 构建现代工作台界面，内置纯 Rust 编写的 RePKG 核心引擎、并行壁纸扫描器与跨平台 Steam 探测模块（通过 `flutter_rust_bridge` 直接调用），无需外部 `RePKG.exe` 或 `.NET` 运行时即可开箱即用。

## 核心特性

- **内置纯 Rust RePKG 引擎**：原生解析 PKG 与 TEX（V1–V4），支持 LZ4 解压、DXT1/DXT3/DXT5 纹理块解码、R8/RG88/RGBA8888 转 PNG、GIF 动画帧裁剪旋转编码以及 MP4 视频纹理透传
- **交互式 PKG / TEX 纹理浏览器**：支持从壁纸库一键打开或直接选择任意 `.pkg` / `.tex` 文件，左侧检索包内目录树，右侧纯 Rust 内存实时解码预览（棋盘格透明底、无极缩放、纹理元信息），支持勾选单文件或整包导出
- **后台非阻塞多并发任务队列**：告别阻塞式全屏弹窗，支持默认 4 并发（可调 1–12）后台批量提取、实时状态角标、取消排队、一键重试失败项与快速打开输出目录
- **跨平台并行壁纸扫描**：Rust (`rayon`) 并行扫描创意工坊目录与 Steam `.acf` 解析，彻底移除 Windows 弃用的 `wmic` 依赖
- **现代工作台 UI**：自定义桌面标题栏 + 左侧紧凑导航栏（壁纸库 / 浏览器 / 任务 / 设置）+ 可折叠右侧详情抽屉 + Material 3 深浅双色主题

## 目录结构

```text
repkg-studio/
├── lib/
│   ├── features/
│   │   ├── workbench/             # 工作台导航与抽屉状态管理
│   │   ├── inspector/             # 交互式 PKG/TEX 纹理浏览器
│   │   └── tasks/                 # 后台多并发任务队列服务与面板
│   ├── views/                     # 壁纸库、标题栏、详情抽屉与设置面板
│   ├── cores/  provider/  models/ # 业务编排、Riverpod 状态与数据模型
│   └── src/rust/                  # flutter_rust_bridge 自动生成的 Dart 绑定
├── rust/
│   └── src/
│       ├── repkg/                 # 纯 Rust RePKG 核心（PKG/TEX/DXT/LZ4/PNG/GIF/MP4/Inspect）
│       ├── steam/                 # 跨平台 Steam 路径探测与 ACF 解析
│       ├── scanner/               # rayon 并行壁纸目录扫描器
│       └── api/                   # FRB 导出接口
├── windows/  linux/  macos/       # 全桌面端原生工程
├── scripts/
│   └── build-windows.ps1          # Windows 一键编译与压缩打包脚本
└── .github/
    └── workflows/
        └── build.yml              # Windows / Linux / macOS 三平台 CI 与 Release
```

## 快速构建与开发

### 环境要求

- [Flutter SDK](https://flutter.dev/)（Dart SDK `^3.11.0`）
- [Rust Toolchain](https://rustup.rs/)（`cargo` / `rustc`）
- Windows：PowerShell 7 + Visual Studio 2022（C++ 桌面开发工作负载）
- Linux：`clang` `cmake` `ninja-build` `pkg-config` `libgtk-3-dev` `libnotify-dev`
- macOS：Xcode + CocoaPods

### 常用命令

```powershell
# 运行 Rust 核心单元测试
cargo test --manifest-path rust/Cargo.toml

# Windows 一键 Release 构建与压缩打包
pwsh -File scripts/build-windows.ps1

# Windows 本地 Debug 调试构建（跳过压缩）
pwsh -File scripts/build-windows.ps1 -Configuration Debug -SkipZip

# 启动热重载桌面调试
flutter run -d windows

# 修改 rust/src/api/ 后重新生成 FRB 绑定
flutter_rust_bridge_codegen generate
```

## 开源协议与致谢

- 界面基础与业务灵感来自 [ilgnefz/we_repkg](https://github.com/ilgnefz/we_repkg)（GPL-2.0 License）
- PKG/TEX 格式规范与解包算法参考 [notscuffed/repkg](https://github.com/notscuffed/repkg)（MIT License）
