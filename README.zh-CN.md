# ReVIctory 中文化分支（khdddd fork）

> 这是 [ReTerryDavis/ReVIctory](https://github.com/ReTerryDavis/ReVIctory) 的**个人分支**。
> 唯一目的是把游戏内的 **F1 菜单汉化成中文**，方便中文玩家看懂每一项设置。
> **运行逻辑、性能优化、着色器翻译、管线管理都没有改动。**

---

## 1. 这是什么

ReVIctory 是一个让 **Xbox Series X|S 版游戏在 Windows PC 上原生运行**的兼容层：

- 游戏的 x64 代码**直接在 PC 上执行**（不做 CPU 模拟，主机和 PC 都是 x86-64）；
- 主机系统库（`kernelx.dll`、XGameRuntime、`d3d12_xs.dll` 等）由这个项目**独立实现**；
- 主机的 GPU 机器码（RDNA2）被**重新翻译成 PC 着色器**（HLSL / DXIL）；
- 运行前需要**翻译着色器**和**预热管线**，之后开始游玩。

详细原理、支持的游戏、性能数据请看**上游 README**。

### 本分支和上游的关系

```
VIctory（原始项目）
  └─ 多个社区分支（DexNom / Belobug-AMD / VIctory-AMD / KLBF Lab / foxhound / mandy(Leonida) …）
       └─ ReTerryDavis/ReVIctory        ← 本分支的上游
            └─ khdddd/ReVIctory         ← 本仓库（中文菜单）
```

本仓库**不是新项目**，也不声称对游戏的任何权利。它是上游代码的一份修改，按上游同样的 **GPLv3** 许可发布。

---

## 2. 本分支改了什么

改动只有一件事：**让 F1 菜单显示中文**（含标签页、设置项名、分组标题、按钮、档位数值、悬停说明）。

### 2.1 新增：中文界面字体

**新文件 `crates/victory-gpu/src/overlay/fonts.rs`**

egui 默认只带拉丁字形，中文会显示成空白。这个模块：

- 依次尝试系统字体：`Deng.ttf`、`simhei.ttf`、`msyh.ttf`、`simkai.ttf`、`simfang.ttf`（`%WINDIR%\Fonts\`）；
- 优先使用环境变量 `VICTORY_OVERLAY_FONT` 指定的 `.ttf` / `.otf`；
- 把选中的字体放进 egui 的 `FontDefinitions`（比例字体与等宽字体都放第一位）；
- 找不到任何一个时**只警告一次**，界面回退成英文，不会崩溃。

> **不打包任何字体**：字体从你的系统里读，仓库里没有字体文件（微软雅黑/黑体等不允许随代码分发）。

### 2.2 接线

- `crates/victory-gpu/src/overlay.rs`：注册 `fonts` 子模块；
- `crates/victory-gpu/src/host/panel.rs`：创建 egui 上下文后调用 `overlay::fonts::install(&ctx)`。

### 2.3 汉化：在统一渲染点接入翻译

**`crates/victory-gpu/src/overlay/ui.rs`** 新增两个查表函数：

| 函数 | 用途 |
|---|---|
| `zh(&str)` | 设置项标签（`live` 里的 `label` 字段） |
| `zh_ci(&str)` | 分组标题、副标题、按钮、徽标、悬停说明等，**大小写不敏感** |

然后在这些**统一入口**接入，而不是逐条改字符串：

| 入口 | 覆盖范围 |
|---|---|
| `glass_row(...)` 的 `label` / `subtitle` | 所有设置行的名称与灰色副标题 |
| `section_label(ui, title)` | 「性能与帧节奏」「后处理」「会话概览」等小节标题 |
| `CollapsingHeader::new(...)` | 画面页的可折叠分组（阴影 / 光照与反射 / 世界与细节 …） |
| `chip_button(ui, text, ...)` | 预设按钮（性能 / 均衡 / 高 / 超高）、撤销、启用开发者标签页 |
| `pill_badge(ui, text, ...)` | 行上的徽标（实时 / 下次启动 / 待应用） |
| Inspector 的 `title` / `body` | 右下角说明面板的标题与正文 |
| `knob_label` / `knob_value` / `knob_short_value` | 画面页 29 个画质项的名称与档位值 |
| `knob_description` | 每个画质项的说明正文 |

> 设计原则：**英文仍是内部键**（代码里用 `e.group == "Frame generation"` 之类做匹配），只在显示时查表。
> 漏翻的条目会原样显示英文，不会破坏逻辑。

### 2.4 存档兼容

`crates/victory-gpu/src/live.rs` 里只改了 **`label()`（显示用）**：

- `HudStyle::label()`：`Frameless / Compact Bar / Telemetry Card / Compact Badge` → 无边框 / 紧凑条 / 遥测卡 / 紧凑徽标
- `HudCorner::label()`：`Top-Left …` → 左上 / 右上 / 左下 / 右下

**没有动 `key()`**（`"frameless"`、`"tl"` 等存档用的值），所以 `overlay.txt` 与既有设置不会失效。

### 2.5 测试

同步更新了两处断言（原来断言英文，现在断言中文）：

```rust
assert_eq!(knob_value("taa", 0), "关（无 TAA、无抖动）");
assert_eq!(knob_short_value("taa", 2), "TAA 高");
```

---

## 3. 没有改动什么

- 着色器翻译、管线编译、内存镜像、流送、提交路径等**全部保持上游实现**；
- 命令行参数、`victory.toml` 配置格式、`overlay.txt` 存档格式**不变**；
- 不含、也不分发任何游戏文件；不提供获取途径。

---

## 4. 怎么编译

### 需要

- Windows 10 / 11 x64，CPU 支持 AVX2
- D3D12 显卡（Shader Model 6.6 + Mesh Shader）
- Rust（版本由仓库里的 `rust-toolchain.toml` 固定）与 MSVC 生成工具
- 32 GB 内存（推荐 64 GB）；32 GB 以上的页面文件

### 编译

```powershell
cargo build --locked --release -p victory
```

产物：`target\release\victory.exe`

### 首次准备（二选一）

- 图形启动器：不带参数运行 `victory.exe`，在 **Game & Tools** 里先 **Translate** 再 **Warm Used**，然后 **Play**；
- 命令行：

```powershell
.\scripts\play.ps1 -Shaders
.\scripts\play.ps1 -Warm
.\scripts\play.ps1 -Exe "<你的游戏目录>\game_scarlett_master.exe" -Log
```

> 说明见上游 README 的 *Quick start* 与 *Script options*。

---

## 5. 中文菜单使用提示

| 情况 | 做法 |
|---|---|
| 菜单仍是英文 | 看日志里有没有 `overlay: Chinese face loaded`；没有就说明系统里找不到那几种字体 |
| 手动指定字体 | 启动前设 `$env:VICTORY_OVERLAY_FONT = 'C:\Windows\Fonts\msyh.ttf'` |
| 文字被截断 | 中文比英文宽，窄窗口下可能折行或截断；用 `F1 → 叠加 → 叠加层缩放` 调小，或把窗口拉宽 |
| 想完全关掉中文 | 不设字体即可：找不到 CJK 字体时界面自动保持英文 |

---

## 6. 与上游同步

本仓库的惯例布局：

```powershell
git remote -v
# origin    https://github.com/khdddd/ReVIctory.git          ← 你的 fork
# upstream  https://github.com/ReTerryDavis/ReVIctory.git    ← 官方
```

跟上上游：

```powershell
git fetch upstream
git switch cn-menu          # 汉化所在分支
git rebase upstream/main
```

汉化改动集中在少数文件（`overlay/fonts.rs`、`overlay.rs`、`host/panel.rs`、`overlay/ui.rs`、`live.rs`），冲突范围很小。

---

## 7. 已知问题

- 中文在固定宽度的列里可能被截断（尤其是较长的设置名与说明）；
- 以下位置**仍是英文**：HUD 顶部的 `FPS / GPU / VRAM / Sub ms`、部分动态拼接的数值（如 `30 FPS (33.3 ms)`）、开发者页（Dev）中的少量字面量；
- 字体从系统读取，**不同机器显示的字形可能不同**（黑体 / 等线 / 雅黑）。

---

## 8. 合规与致谢

- 本仓库**不包含**游戏本体、密钥、解密或绕过保护的内容，也不提供任何获取途径；运行需要你自己合法拥有的游戏文件。
- 仓库内**不含字体文件**；字体来自运行它的那台机器。
- 与 Microsoft / Xbox、NVIDIA、AMD 及游戏的开发商、发行商**没有隶属或背书关系**；相关商标归各自所有者。
- 本分支的修改与上游一样以 **GPLv3（或更高版本）** 发布，见 `LICENSE`。

致谢：

- [ReTerryDavis/ReVIctory](https://github.com/ReTerryDavis/ReVIctory) 与 [Marvisak/VIctory](https://github.com/Marvisak/VIctory) 及其社区分支的作者；
- [egui](https://github.com/emilk/egui) —— 游戏内菜单的界面库；
- 以及所有在宿主侧把主机 API、着色器和内存模型一点点对上的人。

> 本汉化由 AI 辅助完成，改动内容与范围如实列在上面第 2 节。
