# 跟进上游 v0.2.19 并同步便携定制、精简与去更新计划

## 一、上游 v0.2.19 更新内容（相对 v0.2.12）

**基线事实（已磁盘核验）**：`git rev-list --count v0.2.12..v0.2.19` = **422 个提交**（本地缓存的 `upstream/main` ref 停留在 12-17，仅 124 提交，**不能**作为 v0.2.19 的工作量依据）。其中 `crates/core/src/store.rs` 变动 **+1543/-807 行**（顶层文件夹、锁定、objects 等巨量重构），`app_dirs.rs` +65/-1（便携标记逻辑未变，但新增 `library_key`/`local_base`/`in_temp` 等函数）。

主要更新：

**发布说明（v0.2.19 页面列出的修复）**
- **Markdown 图片**：笔记被移出原相对层级后，Quiet 会在文档库 `.assets` 中按原子路径兜底查找失效图片链接；仍有效的相对路径优先，打开笔记不改写原文。
- **文件夹**：移走最后一篇笔记后，即使只剩该笔记的附件目录，重新扫描时文件夹仍会显示（附件目录继续隐藏）。
- **回收站**：恢复文件夹后若只剩同名空目录且无回收站记录，可再次删除。
- **启动恢复**：标签页记录缺失时优先打开上次阅读的可用文档，不再把文件夹误当文档。
- **固定标签页**：新标签页打开文档时，前进/后退在固定标签页间正常切换。
- **Markdown 导入**：更好保留空行、行尾空格与换行符。
- **表格粘贴**：粘贴区域与合并单元格冲突时，先提示拆分单元格再写入。

**v0.2.12 → main 之间的主要新功能（提交信息摘要）**
- **文档/文件夹锁定**（Meta.locked，可同步）：锁定的文档或文件夹拒绝一切写入，文件标记只读（Windows read-only），菜单/CLI 支持 `lock|unlock`。
- **`$$` + Enter** 从段落直接插入展示公式块。
- **CLI 增强**：`quiet window`（窗口控制）、`quiet render --png`（把文档/画板渲染成 PNG）、无效选项名到 stderr、写操作无变化时报错。
- **同步**：浏览器中设备名不再误判为同一台电脑；同步覆盖前先把旧内容存入版本历史。
- **粘贴板**：Windows 上写 CF_DIB、转码 WebP/data-URI，外部粘贴正常。
- **搜索**：未保存页面先同步进搜索；忽略不可见字符。
- **设计系统**：菜单/弹窗/按钮回归 shadcn Base UI 风格与动效。
- **更新与统计**（#771）：匿名使用统计成为独立开关（新装默认开）；`自动检查更新` 关闭后不再读 policy、不再发每日活跃 ping。
- **回滚按钮**：设置 › 更新日志 一度去掉回滚，后又恢复「回到上一版」单选项。
- **表格**：宽表不再被评论列遮住。

## 二、现状分析

本地分支 `portable-0.2.12`（HEAD `980897af`）= 上游 v0.2.12 + 我们的定制（提交 `142e369f`）：

| 定制点 | 文件 | 内容 |
|---|---|---|
| 便携标记 | `crates/core/src/app_dirs.rs` | 标记 `portable`（非 `portable.txt`）→ `<标记>/Data`；`data_dir_from()` 支持标记在程序上层目录（`Program/` 布局），带 3 个单测 |
| 便携默认库 | `crates/core/src/store.rs` | `portable_default()` = `<标记>/Data/Quiet Notes`（避开 `Data/quiet.md` 日志目录撞名）；`needs_no_pointer` 兼容 |
| 根启动器 | `src/launcher/main.rs`（新文件） | 根 `quiet_md.exe` 拉起 `Program/quiet_md.exe`；`-r` 静默登记 `.md`/`.markdown`（HKCU） |
| 构建 | `Cargo.toml`、`build.rs` | `[[bin]] quiet_md_launcher`；rc.exe 给启动器同样的图标 |
| 打包 | `scripts/package-windows.ps1` | `-Portable -SkipInstaller`：根 = 启动器 + `portable` + LICENSE/THIRD_PARTY.md，`Program/` = 主程序 + quiet.exe + vcruntime140.dll |
| CI | `.github/workflows/ci.yml` | 只保留 `windows-portable`（windows-2022，cargo build + check.py --full + 打包）与 `release`（非 PR 发 `v<版本>` GitHub Release） |
| 版本 | 三个 Cargo.toml + Cargo.lock | `0.2.12-xero1`；`assets/releases/0.2.12-xero1.md` 发布说明 |

上游 v0.2.19 相关文件的变化（已磁盘核验）：
- `app_dirs.rs` 在 v0.2.12→v0.2.19 间有 **+65/-1 行**变化：便携标记（`portable.txt`）与 `data` 目录的核心逻辑未被上游改动，但新增了 `library_key()`、`local_base()`、`in_temp()` 等函数。**移植时必须把便携标记 diff 重新应用到 v0.2.19 版文件，绝不能整文件替换**（否则丢失上游新增函数）。
- `store.rs` 变动 **+1543/-807 行**（顶层文件夹、锁定、objects 等巨量重构）——`portable_default` 的挂接点要在新版代码中重新定位，不能套用旧行号。
- `update.rs` v0.2.19：`supported()` 在 Windows 上要求同目录存在 `unins000.exe`（安装版），便携 ZIP 天然 `Unsupported`；但 `init()` 每 10 分钟空转循环、且**无条件**每 5 分钟调 `check_policy()` 读 `download.quiet.md/latest/a/.../policy.json`（强制更新 + 活跃 ping）。
- `usage.rs` v0.2.19：`init()` 启动即 `opened()` 并每 6 小时向 `telemetry.quiet.md` 发匿名统计（开关 `usage_stats()` 默认 true）。
- 语言：`src/l10n.rs` 静态挂载 8 个非中英模块（`fr/ar/es/ja/ko/tr/zh_tw/vi`），`build.rs` 顶部 `#[path]` 重复声明一次；`settings.rs` `Lang` 枚举 10 项、`Lang::ALL`、`lang_for_locale`、`lang()` 菜单；`docs/l10n/` 有 8 个词汇表。

## 三、执行步骤

### 步骤 1：建分支，把树重置到上游 v0.2.19

```
git fetch upstream --tags            # 已完成
git checkout -b portable-0.2.19 v0.2.19
git merge -s ours portable-0.2.12    # 记录与旧分支的血缘,但树完全取 v0.2.19
```
（沿用上次「干净合并」的经验：不做三方合并，避免把旧定制文件混进来。）

### 步骤 2：移植便携化定制

**前置（B1）**：重放前对每个旧定制文件先 `git diff v0.2.12 portable-0.2.12 -- <file>` 确认改动点，再在 v0.2.19 版上重新定位。`-s ours` 不会提示旧定制文件在新版中被上游删除或重命名，需手动比对。

1. **`crates/core/src/app_dirs.rs`**：把旧 diff 重新应用到 **v0.2.19 版**文件（标记 `portable`、`Data`、`data_dir_from()` 含上层目录逻辑与 3 个单测）。**保留上游新增的 `library_key()`/`local_base()`/`in_temp()` 等函数**，只替换便携标记段（`MARKER`、`portable()`、`data_local()`、`cache()`），绝不整文件替换。
2. **`crates/core/src/store.rs`**：该文件 v0.2.12→v0.2.19 变动 **+1543/-807 行**。先读 v0.2.19 版的 `default_dir()` / `needs_no_pointer()` / `default_in()` 区域，再重新加入 `portable_default()`（同样避开 `Data/quiet.md` 撞名）。挂接点以新版代码为准，不套用旧行号。
3. **`src/launcher/main.rs`**：从旧分支 `git show portable-0.2.12:src/launcher/main.rs` 取回原样（上游无此文件，不会冲突）。
4. **`Cargo.toml`**：加入 `[[bin]] name = "quiet_md_launcher", path = "src/launcher/main.rs"`（参照旧提交的 hunk，检查 v0.2.19 的 Cargo.toml 是否有新增 bin 需要并列保留）。
5. **`build.rs`**：在 `windows_resources()` 末尾追加一行 `cargo:rustc-link-arg-bin=quiet_md_launcher=...`（旧提交已有的那行；同时步骤 4 删语言模块声明时会改这个文件）。
6. **`scripts/package-windows.ps1`**：把旧提交的 `-Portable`/`-SkipInstaller` 参数与打包段重新应用到 v0.2.19 版本（上游该脚本也加了 `-Web` 等新参数，先 diff 再手动合）。

### 步骤 3：彻底禁用更新与统计网络请求

目标：编译后二进制不向 `download.quiet.md` / `telemetry.quiet.md` 发任何请求。

1. **`src/main.rs`**：删除 `update::init(cx);` 与 `usage::init(cx);` 两行调用（保留 `mod update;`/`mod usage;` 声明以免大面积改动引用——或按编译器提示再删）。同时删除 `--update-swap` 的启动分支（便携版不自更新，该 helper 无用）。
2. **`src/update.rs`**：`init()` 体清空（保留空函数以免改 main）；或更彻底——把 `init` 改为直接 return，删除内部 timer 循环与 `check_policy` 调用。具体以编译引用面最小为准。
3. **`src/usage.rs`**：`init()` 与 `opened()` 直接 return（保留 `forget()` 等被 settings 引用的函数）。
4. **`src/settings.rs`**：
   - 从「网络与隐私」页删除 `pref-update`（自动检查更新）与 `pref-usage-stats`（匿名使用统计）两个开关行；
   - `Default for Preferences` 里 `auto_update: true` 改 `false`、`usage_stats: Some(true)` 改 `Some(false)`（防止旧配置误开）；
   - 删除 `settle_usage_stats`/`keep_usage_stats` 及其测试（#771 新增的那组），同步删 `apply()` 里对它们的调用。
5. 顺带：`tray::update_ready`、`changelog.rs` 的「回到上一版」行若编译报错或引用已删状态，按编译器提示最小修剪（设置 › 更新日志只留纯日志列表）。

**网络收口验证（A1）**：CI 的 `windows-portable` job 中加一步 `git grep` 门禁——确认 `download.quiet.md`、`telemetry.quiet.md`、`stats.quiet.md` 的 URL 常量在删除 `init()` 调用后**不再被任何可达路径引用**（只允许出现在死代码/被 `#[allow(dead_code)]` 的模块中）。若 clippy 报 unused URL 常量警告，按 portable 编译期门控处理（`cfg!(feature = "portable")` 直接编译掉网络调用，而非仅删调用）。

### 步骤 4：语言精简——只留简中 + English

1. **删除文件**：`src/l10n/{fr,ar,es,ja,ko,tr,zh_tw,vi}.rs` 共 8 个；`docs/l10n/glossary-*.md` 8 个词汇表。
2. **`src/l10n.rs`**：删掉 8 个 `mod` 声明、`strings()`/`get()` 里对应分支，只留 `Lang::Zh | Lang::En => &[]` 分支（wasm 的 `web` 模块同步瘦身）。
3. **`build.rs`**：删掉顶部 8 段 `#[path = "..."] mod ...;` 声明；`languages(&[...])` 调用改为空表（web 桌面版已不构建，这段随步骤 6 一并裁）。
4. **`src/settings.rs`**：`Lang` 枚举改为 `{ En, Zh }`；`ALL`、`code()`、`name()`、`lang_for_locale()`（非 zh 一律 En）、`lang()` 菜单渲染、`prefs.lang()`/`set_lang()`、字体匹配里所有 `Lang::ZhTw/Ja/Ko/Ar` 分支逐一清理；`sys_locale` 检测非 zh 直接落 En。
5. 全局编译排查：`grep` 其余 `Lang::(ZhTw|Ja|Ko|Fr|Es|Ar|Tr|Vi)` 引用（字体、拼写、RTL bidi、guides 等）逐一改为 Zh/En 两分；bidi/RTL 相关模块若无中英用例可保留不删（编译通过即可），不主动扩大删除面。

### 步骤 5：删除平台无关与服务端文件（用户已确认「删源码目录 + 删 CI 工作流」）

**执行顺序（A2）**：本步骤必须在步骤 4（语言精简）**完成并确认编译通过后**才开始。先删 `web/` 再改 l10n 会导致 web 模块的 l10n 引用悬空；先改 l10n 再删 `web/` 则 web 构建引用随之失效。顺序锁定：步骤 4（含 `build.rs` 的 `#[path]` 声明删除）→ 本步骤。

删除目录/文件（只留 Windows 构建链需要的）：
- `.github/workflows/`：`aur.yml`、`contributors.yml`（**保留 ci.yml**）
- `packaging/`：`macos/`、`linux/`、`android/`、`ios/`、`aur/`、`update-key.pub`（不自更新后公钥无用）——**保留 `windows/`（iss + wizard-logo.bmp）与 `fonts.json`**
- `scripts/`：`make-dmg.sh`、`package-appimage.sh`、`package-deb.sh`、`package-linux.sh`、`linux-deps.sh`、`preview-linux.sh`、`self-test-macos.sh`、`sign-windows-file.ps1`（仅签名用，便携版不签名可删）、`publish-downloads.sh`、`release.sh`、`upload-symbols.sh`、`hot.sh`（若有）
- `cloud/`（整个 Cloudflare 后端）、`site/`（官网）、`services/`（统计）、`web/`（wasm 网页版）
- `docs/`：`design/` 下 mobile/android/cloud-*、`mobile/`、`testing/` 里 android/web/macos 相关、`l10n/` 词汇表（步骤 4 已删）、`compat/`（notion/obsidian/siyuan 导入兼容文档，代码保留、文档可删）——**保留 ARCHITECTURE/FORMAT/FONTS/ICONS/MEMORY/PERFORMANCE/THEMES/UPDATES/design 核心**
- `README.es/fr/ja/ko/zh-TW.md`（多语言 README）、`docs/readme/` 下对应文件
- `integrations/`（claude/codex 面板）：**先保留**——`src/agent_panel.rs` 仍编译，删目录会断构建；仅删文档不删代码。

注意：`Cargo.toml` workspace `members` 里 `crates/web-sync`、`crates/web-parts` 仍被桌面端引用（同步、数学/图表），**不删**。`vendor/` 全保留。

### 步骤 6：CI 与版本

1. **`.github/workflows/ci.yml`**：把旧分支的便携版 CI（`windows-portable` + `release` 两 job）重新应用为基于 v0.2.19 的版本；触发保持 `push main` + `workflow_dispatch`；`release` job 在非 PR 时发 `v<版本>` Release。
2. **版本号**：三个 Cargo.toml（root/core/cli）+ Cargo.lock 改 `0.2.19-xero1`。
3. **`assets/releases/0.2.19-xero1.md`**：写发布说明（上游 v0.2.19 要点 + 本定制说明：便携布局、仅中英、无更新检查）。**注意 `src/releases.rs` 测试要求每个 `- **要点**` 行下有 `<!-- card: … -->`**，按旧 `0.2.12-xero1.md` 的格式写。
4. `dist/notes-0.2.12-xero1.md` 等旧构建产物说明文件不在仓库版本控制内的不动。

### 步骤 7：推送与云端编译

**CI 触发路径（B2，定死）**：直接推送 main + `workflow_dispatch` 手动触发，**不走 PR 路径**。PR 路径下 release job 不触发，且 fork 历史上有 Actions 422 禁用问题，直接 push main 更可控。

```
# 先确认 tag 无撞名(B3)
git tag -l 'v0.2.19*'          # 应只看到上游 v0.2.19,无 v0.2.19-xero1
git push -u origin portable-0.2.19
# 合并到 main(本地 merge 后直接 push,不开 PR)
git checkout main
git merge portable-0.2.19      # -s ours 或快进,视血缘而定
git push origin main
```
- push main 后 `windows-portable` job 在 windows-2022 上编译、跑 `scripts/check.py --full`、打包 zip；
- `release` job（`if: github.event_name != 'pull_request'`）自动把 `quiet-md-0.2.19-xero1-windows-x64-portable.zip` 发为 GitHub Release `v0.2.19-xero1`。
- 若 fork 的 Actions 被禁用（历史上出现过 422），提醒用户在 Settings › Actions 启用，再 `gh workflow run ci.yml --repo XeroChina/quiet-md --ref main` 手动触发。

## 四、假设与决策

- **不做本地编译**：本机无 Rust 工具链，全部验证靠 CI 的 `check.py --full`（clippy + 测试）。
- **旧 `portable-0.2.12` 分支保留不删**，作回退。
- **同步（cloud sync）功能保留代码**：只是删了 `cloud/` 服务端目录，客户端同步代码不删——删了会大面积断编译，且不影响便携使用。
- **RTL/阿拉伯语代码保留**：`src/l10n/ar.rs` 删了，但 `bidi.rs`、RTL 排版分支若编译通过则不动（避免扩大改动面）。
- **繁中也删**：用户已确认只留简中+English；老用户若存了 `language: zh-TW`，`prefs.lang()` 回退逻辑落 En。
- **`--update-swap` helper 与 minisign 依赖**：删调用后 `minisign-verify` cargo 依赖若无其他引用，从 Cargo.toml 移除（以 cargo 编译提示为准）。

## 五、验证

1. CI `windows-portable` job 全绿（build + check.py --full + 打包）。
2. Release job 产出 `quiet-md-0.2.19-xero1-windows-x64-portable.zip` 并发布。
3. 下载 zip 本地手测（用户侧）：解压后根目录 `portable` 标记 + `quiet_md.exe` 启动器；`Program/` 主程序；首次启动在 `<解压目录>/Data/Quiet Notes` 建库；设置里语言只有简中/English；无更新检查开关、无联网更新行为（可用防火墙抓包验证）。
