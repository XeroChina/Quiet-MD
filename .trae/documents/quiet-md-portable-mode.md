# Quiet.md 便携化（Windows 便携版：Program/ + 启动器 + Data/）+ GitHub 云端编译

## Context

`XeroChina/quiet-md` 是 `s1dashu/quiet-md`（Rpm + GPUI 本地笔记应用）的 fork，版本 0.1.14。
用户要求：只做 **Windows x64 便携包**，目录归拢为「根目录启动器 + `Program/` 程序 + `Data/` 用户文件」，
根目录放 `portable` 标记激活便携模式；根目录 `quiet_md.exe` 支持 `-r` 静默登记 `.md` / `.markdown` 关联；
改完推送到 GitHub 由 Actions 云端编译。

## 目录结构

```
<根>/
  quiet_md.exe        <- 启动器（小 exe，Quiet.md 图标）
  portable            <- 空标记，激活便携模式
  LICENSE / THIRD_PARTY.md
  Program/
    quiet_md.exe      <- 程序本体
    vcruntime140.dll
  Data/               <- 运行时创建
    Quiet.md/         <- 默认文档库
    quiet-md/         <- library.json、libraries/、list/、recovery/、logs/、updates/、WebView2/
```

## 方案

**便携检测**（`crates/core/src/portable.rs`）
- `QUIET_MD_PORTABLE_DIR`（启动器显式指定）→ 直接用。
- 否则找标记：`<exe 目录>/portable`，再找上层 `<exe 目录>/../portable`（程序在 `Program/`，标记在根）。
- `state_dir()` / `cache_state_dir()` 在便携时是 `<根>/Data/quiet-md`。
- macOS / wasm 恒为 `None`。

**启动器**（`src/launcher/main.rs`，`[[bin]] quiet_md_launcher`）
- 无参数：拉起 `Program/quiet_md.exe` 并转发参数；根目录有 `portable` 时设 `QUIET_MD_PORTABLE_DIR=<根>/Data`。
- `-r` / `--register`：只做登记，不启动程序，然后退出。
- 非 Windows 编译成空 `main`。

**`-r` 静默登记**（写 HKCU，无需管理员）
- ProgId `QuietMd.Markdown`：默认值、`DefaultIcon`、`shell\open\command` = `"根\quiet_md.exe" "%1"`。
- `.md` / `.markdown` 的 `OpenWithProgids` 与 Classes 默认值。
- `Software\RegisteredApplications` + `Software\QuietMd\App\Capabilities`（出现在「设置 › 默认应用」）。
- `SHChangeNotify(SHCNE_ASSOCCHANGED)` 让资源管理器立即刷新。
- **限制**：Windows 10/11 不允许程序静默取代用户已选的默认程序（实测 `SetAppAsDefault` 返回 `E_FAIL`，改 Classes 也被忽略）。
  所以已选过默认的扩展仍归原程序；Quiet.md 会出现在「打开方式」和「设置 › 默认应用」里。

**打包 / CI**
- `scripts/package-windows.ps1`：`-Portable` 组装便携布局并压 zip；`-SkipInstaller` 跳过 Inno Setup。
- `packaging/windows/quiet-md.iss`：`[Files]` 改为启动器 → `{app}\quiet_md.exe`、程序 → `{app}\Program\`。
- `.github/workflows/ci.yml`：只保留 `windows-portable` job（构建 + `scripts/check.py` + 打包），
  产物 `windows-x64-portable`（zip + sha256，保留 30 天）。

## 验证

1. CI `windows-portable` 全绿（`cargo build --release --locked`、`scripts/check.py` 的测试与 clippy `-D warnings`、打包）。
2. 产物 zip 内含：根 `quiet_md.exe`、`portable`、`Program/quiet_md.exe`、`Program/vcruntime140.dll`、LICENSE、THIRD_PARTY.md。
3. 解压运行根 `quiet_md.exe`：生成 `Data/Quiet.md` 与 `Data/quiet-md/`；`%LOCALAPPDATA%\quiet-md`、`~/Documents/Quiet.md` 不出现。
4. `quiet_md.exe -r`：HKCU 出现 `Classes\QuietMd.Markdown`、`.md/.markdown` 的 OpenWithProgids、`RegisteredApplications`。

## 风险

- 本机无 Rust 工具链，编译验证全靠 CI；每次推送都是一次验证。
- `-r` 无法静默取代既有默认程序（平台限制，已实测并还原注册表）。
- fork 的 Actions 已启用，CI 可正常触发。
