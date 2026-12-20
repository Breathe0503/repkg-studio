# RePKG Studio

Wallpaper Engine 壁纸解包与可视化提取工具套件（Monorepo），将命令行核心 **[RePKG](repkg/)** 与桌面图形界面 **[WeRePKG](we_repkg/)** 合并统一维护与构建。

## 目录结构

```text
repkg-studio/
├── repkg/                     # C# (.NET Framework 4.7.2) 命令行核心：PKG 解包与 TEX 转换
├── we_repkg/                  # Flutter + Rust 桌面端 GUI：壁纸浏览、筛选与批量提取
├── scripts/
│   └── build-windows.ps1      # Windows 一键编译与合并打包脚本
└── .github/
    └── workflows/
        └── build.yml          # GitHub Actions 自动构建与 Release 发布
```

## 快速构建（Windows）

### 环境要求

- PowerShell 7 (`pwsh`)
- [.NET SDK](https://dotnet.microsoft.com/)（支持构建 `net472` / Windows 桌面开发组件）
- [Flutter SDK](https://flutter.dev/)（Dart SDK `^3.11.0`）
- [Rust Toolchain](https://rustup.rs/)（`cargo` / `rustc`）
- Visual Studio 2022（使用 C++ 的桌面开发工作负载）

### 一键编译并打包

在仓库根目录执行：

```powershell
pwsh -File scripts/build-windows.ps1
```

脚本会自动完成以下流程：

1. Release 编译 `repkg/RePKG/RePKG.csproj`
2. Release 编译 `we_repkg` Windows 桌面端（含 Rust 原生库）
3. 将 `RePKG.exe` 及其运行依赖合并复制到 `we_repkg` 输出目录，生成开箱即用的整合包
4. 输出目录：`dist/repkg-studio-windows-x64/` 与压缩包 `dist/repkg-studio-windows-x64.zip`

如需跳过压缩包生成：

```powershell
pwsh -File scripts/build-windows.ps1 -SkipZip
```

## 子项目独立开发

- **RePKG (CLI)**：详见 [repkg/README.md](repkg/README.md)
- **WeRePKG (GUI)**：详见 [we_repkg/README.md](we_repkg/README.md)（英文版：[we_repkg/README-EN.md](we_repkg/README-EN.md)）

## 开源协议与致谢

本仓库包含两个子项目，各自遵循原有协议：

- `repkg/`：基于 [notscuffed/repkg](https://github.com/notscuffed/repkg)，采用 [MIT License](repkg/LICENSE)
- `we_repkg/`：基于 [ilgnefz/we_repkg](https://github.com/ilgnefz/we_repkg)，采用 GPL-2.0 License
