# RePKG Studio

Wallpaper Engine 壁纸浏览、筛选与解包提取桌面工具。基于 Flutter 构建界面，并在 `we_repkg/rust` 中使用纯 Rust 重构整合了 RePKG 核心引擎（通过 `flutter_rust_bridge` 直接调用），无需外部 `RePKG.exe` 或 `.NET` 运行时即可开箱即用。

## 核心特性

- **内置纯 Rust RePKG 引擎**：原生解析 PKG 与 TEX（V1–V4），支持 LZ4 解压、DXT1/DXT3/DXT5 纹理块解码、R8/RG88/RGBA8888 转 PNG、GIF 动画帧裁剪旋转编码以及 MP4 视频纹理透传
- **零外部运行时依赖**：不再需要单独下载 `RePKG.exe` 或安装 `.NET Framework` / `.NET Runtime`
- **完整壁纸管理体验**：自动识别 Wallpaper Engine 创意工坊壁纸、多维度筛选搜索、批量提取为图片/视频或还原为 Wallpaper Engine 项目、批量移入回收站与透明 PNG 清理

## 目录结构

```text
repkg-studio/
├── we_repkg/                      # Flutter + Rust 桌面端应用
│   ├── lib/                       # Flutter UI 与业务逻辑
│   ├── rust/
│   │   └── src/
│   │       ├── repkg/             # 纯 Rust RePKG 核心引擎（PKG/TEX/DXT/LZ4/PNG/GIF/MP4）
│   │       └── api/               # flutter_rust_bridge 导出接口
│   └── README.md                  # 应用使用说明（含界面动图）
├── scripts/
│   └── build-windows.ps1          # Windows 一键编译与压缩打包脚本
└── .github/
    └── workflows/
        └── build.yml              # GitHub Actions 自动测试、构建与 Release 发布
```

## 快速构建（Windows）

### 环境要求

- PowerShell 7 (`pwsh`)
- [Flutter SDK](https://flutter.dev/)（Dart SDK `^3.11.0`）
- [Rust Toolchain](https://rustup.rs/)（`cargo` / `rustc`）
- Visual Studio 2022（使用 C++ 的桌面开发工作负载）

### 一键编译并打包

在仓库根目录执行：

```powershell
pwsh -File scripts/build-windows.ps1
```

产物输出位置：
- 解压目录：`dist/repkg-studio-windows-x64/`
- 发布压缩包：`dist/repkg-studio-windows-x64.zip`

本地调试构建（跳过 ZIP 压缩）：

```powershell
pwsh -File scripts/build-windows.ps1 -Configuration Debug -SkipZip
```

### 本地开发与测试

```powershell
# 运行 Rust RePKG 引擎单元测试
cargo test --manifest-path we_repkg/rust/Cargo.toml

# 如修改了 we_repkg/rust/src/api/ 中的接口，重新生成 FRB 绑定
cd we_repkg
flutter_rust_bridge_codegen generate

# 启动 Flutter Windows 热重载调试
flutter run -d windows
```

## 开源协议与致谢

- 界面与业务框架基于 [ilgnefz/we_repkg](https://github.com/ilgnefz/we_repkg)（GPL-2.0 License）
- PKG/TEX 格式规范与解包算法参考 [notscuffed/repkg](https://github.com/notscuffed/repkg)（MIT License）
