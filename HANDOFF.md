# ShineKy 工程交接说明

> 更新日期：2026-12-13  
> 工程根目录：`E:\Workspace\WorkPlatform\OtherProject\ShineKy`  
> 当前版本：`0.1.0`（开发阶段）

## 一、工程目标

ShineKy（闪启）是面向 Windows 的本地快速启动器，后续目标是可靠启动应用、文件、文件夹和网址，并支持本机持久化、托盘、全局快捷键、分类与快速搜索。

当前确认的技术路线：

- 桌面容器：Tauri 2 + Rust + WebView2
- 前端：Vue 3 + TypeScript + Vite
- 本地数据：Rust SQLite，数据库置于 `%LOCALAPPDATA%\ShineKy\shineky.db`
- UI 方向：A 方案左侧分类栏；支持收起；项目网格布局独立选择
- 设计资料：Logo 为 `docs/assets/ShineKy.png`；离线原型为 `ShineKy.html`，预览辅助源位于 `.preview-deps/`

请保留原有 `docs`、`ShineKy.html` 与 `.preview-deps`；其中有 Dawn Launcher 对标研究和原型材料。不要用本轮的新前端替代原型作为唯一设计参考。

## 二、当前状态

### 已实现（源代码）

- Tauri/Vite/Vue 工程骨架和默认 `main` 窗口配置。
- 主窗口 A 方案侧栏、分类导航、收起按钮、网格/列表/封面视图、名称排序、主题与皮肤设置。
- 添加启动项目的文件/文件夹/网址表单；选择分类；搜索；启动/打开；二次确认后仅移除启动记录。
- Rust 命令层与 SQLite WAL 存储、唯一目标索引、设置读写、旧表补充 `category` 与 `last_launched` 列的迁移。
- 托盘图标引用 `src-tauri/icons/icon.ico` 和 `icon.png`；代码包含托盘显示、退出和恢复窗口逻辑。
- 全局 Alt+Space 快捷键及快速搜索界面代码；快速搜索来源键位和参数提示。
- 浏览器预览中禁用本机文件/文件夹选择，并提示需在桌面客户端操作。

### 已验证

- `npm run build`：通过，包含 `vue-tsc --noEmit` 和 Vite production build。
- `cargo fmt --check`：通过。
- Windows Rust 数据层测试：2 项通过，包括 SQLite 项目/设置重开持久化、旧表迁移保留记录。
- 本地 Vite 浏览器检查：主窗口、添加表单、外观设置、快速搜索设置能显示；非桌面模式不会允许伪装本机文件选择。
- `npm run tauri -- info`：识别 Tauri 2、Vue/Vite、Windows WebView2 和 MSVC 工具链。

### 仍未验收 / 阻塞

- **Tauri 原生 GUI `dev` 未成功启动。**上次尝试因 Vite 的 `1420` 端口已被本地预览服务器占用，`beforeDevCommand` 失败。应确认端口释放后再重试，不要并行启动多个 `npm run dev`。
- 未在实际 Tauri/WebView2 窗口验证标题栏拖动、托盘、Alt+Space、文件选择、打开文件/文件夹/网址等端到端体验。
- 尚未构建或验收安装包；`src-tauri/tauri.conf.json` 目前 `bundle.active=false`，当前仅准备 `tauri build --no-bundle` 开发可执行文件路径。
- Everything 搜索后端、Windows 系统索引接入、网络搜索与命令行执行尚未实现。当前 UI 应明确提示不可用，不得显示假搜索结果或执行未确认命令。
- 用户要求对齐 Dawn Launcher 3 Pro 指南；当前桌面工程仍是基础实现，需把 `ShineKy.html` 的已确认交互逐项比对后再宣称完成。

## 三、优先级最高的接续工作

1. **原生启动验收**：检查 Vite 1420 是否占用，必要时只停止明确属于 ShineKy 的预览进程；使用正确的 MSVC Build Tools/Windows SDK 环境运行 `npm run tauri -- dev`。确认 `main` 窗口能启动并显示 Logo，记录真实结果。
2. **修复启动交互**：在 Tauri 窗口中依次添加实际文件、文件夹、HTTP(S) 网址，确认 SQLite 写入，重启后记录仍存在，分别验证打开目标与移除记录不删除原件。
3. **托盘与快捷键**：验证托盘图标初始化、左键恢复、菜单退出、Alt+Space 注册/注销、窗口显示与焦点。若权限 capability 或资源缺失，按实际错误调整。
4. **产品行为修正**：当前 `最近使用` 分类基于 `last_launched`，但 Rust `Item` 可能在创建后值为 `null`，应检查应用筛选行为；当前 `常用收藏` 仅显示该分类记录，并非所有项目，核对它与原型定义是否一致。修正时保留旧数据。
5. **样式回归**：在真实 Tauri WebView2 下对照 `ShineKy.html`，检查 948×620 与最小窗口尺寸、模态框滚动、暗色/浅色、封面布局、键盘可达性和高 DPI。
6. **打包决策**：基础交互稳定后再开启 bundle，生成 Windows MSI/NSIS 之一；明确升级保留 `%LOCALAPPDATA%\ShineKy\shineky.db`，完成安装/升级/卸载验证后再发布。
7. **Git 初始化后的版本管理**：仓库已在根目录初始化为 `main`，目前尚无提交。检查并整理 `.gitignore`；审慎区分可复用的研究资料、必要的预览材料与 REA 临时反编译产物，再由负责人决定首次提交范围；不要擅自删资料或提交所有 `docs/_rea_work/` 文件。

## 四、常用命令

在工程根目录运行：

```powershell
npm install
npm run build
npm run tauri -- info
npm run tauri -- dev
```

数据库单测需要有效的 Windows MSVC + Windows SDK 工具链：

```powershell
cargo test --manifest-path .\src-tauri\Cargo.toml
```

本机上曾用 VS 2022 Build Tools 14.44.35207 和 Windows SDK 10.0.26100.0 通过显式设置 `PATH`、`LIB`、`INCLUDE`、`CC`、`CXX`、`CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER` 运行，两项数据库测试通过。若再次遇到 `msvcrt.lib` 或 C++ 编译器路径错误，先核实已安装的 Build Tools 路径和当前进程实际选择的 `cl.exe/link.exe`，不要仅检查文件是否存在。

## 五、主要文件索引

| 文件 | 用途 |
|---|---|
| `src/App.vue` | 主界面、添加表单、设置、快速搜索 UI 与交互 |
| `src/bridge.ts` | Tauri invoke / 浏览器演示存储边界 |
| `src/types.ts` | 项目数据类型 |
| `src/style.css` | 全局主题与布局样式 |
| `src-tauri/src/main.rs` | Tauri 命令、启动、托盘、路径校验与打开目标 |
| `src-tauri/src/store.rs` | SQLite schema、迁移、项目和设置持久化、单测 |
| `src-tauri/tauri.conf.json` | Tauri 窗口、Vite 地址、安全策略与 bundle 配置 |
| `src-tauri/capabilities/default.json` | 前端窗口 API 与 global-shortcut 权限白名单 |
| `.gitignore` | 构建输出、数据库和图标忽略策略（提交前复核） |
| `.workbuddy/memory/MEMORY.md` | 项目长期决策与历史约定 |
| `.workbuddy/memory/2026-12-13.md` | 当日工作日志 |

## 六、开发约束

- 保留 A 方案、五皮肤和深浅模式；分类侧栏折叠不应改动项目布局。
- 原文件永不因删除启动项而删除或移动；所有实际操作目标都必须经过用户选择或输入校验。
- 旧 SQLite 数据升级必须可重复执行且保留记录；对破坏性 schema 变更先做备份方案。
- 浏览器预览的 `localStorage` 仅为演示模式，不代表桌面端 SQLite 已经通过运行验证。
- Everything/网络/命令行后端未接入前保持诚实空态，不伪装结果。
- 单进程多窗口是 Dawn 对标研究结论；此工程目前只有主窗口，不能将“单实例插件”说成已完成多窗口实现。
- 用户指定工具操作参数使用绝对路径；所有交付结论必须区分“源码已写”“编译通过”“实机交互通过”“已发布”。

## 七、持续追求目标描述语

以下文字可直接作为后续会话的任务描述使用：

> 请基于 `E:\Workspace\WorkPlatform\OtherProject\ShineKy\HANDOFF.md` 和当前工作区继续推进 ShineKy，不要重新搭建、不覆盖 `ShineKy.html`、`docs` 或已有用户修改。目标是交付一个可实际运行、可升级且不损坏本机数据的 Windows 快速启动器：沿用 Tauri 2 + Rust + WebView2、Vue 3 + TypeScript + Vite，保持 A 方案左侧分类栏（可折叠）、五种皮肤、深浅模式和独立项目布局。
>
> 每轮先核实工程和 Git 状态，再优先解决交接文档中最高优先级的未完成项。先让 Tauri 原生客户端实际启动并在 WebView2 中检查，再端到端验证文件/文件夹/网址添加与打开、SQLite 重启持久化、旧数据库迁移、无损移除、托盘和 Alt+Space；修复问题后运行前端构建和 Rust 测试，记录可复现的命令与真实结果。接着按 `ShineKy.html` 和 Dawn Launcher 3 Pro 指南逐项对照 UI 与行为，先处理影响真实使用的差异；Everything 本地索引、网络搜索和命令执行只有在方案与安全边界清楚后才接入，未完成时继续显示诚实空态。
>
> 任何更改不得移动或删除用户原文件、不得清空本地数据库；数据库迁移须兼容旧数据。浏览器演示存储不能冒充桌面 SQLite，代码已写不能冒充实机已验证，不能把源码构建说成安装包交付。先修复真实阻塞并完成验证，再决定是否打包发布；建立 Git 首次提交前，先审查 `.gitignore` 与 `docs/_rea_work/` 等研究产物范围，未经确认不提交无关或临时文件。完成后更新本交接文档和 `.workbuddy/memory/` 项目记录，用中文说明已完成、已验证、未验证和下一步。

## 2026-12-13 后续验证

- Git 仍是 `main` 且没有提交，工作区包含原型、docs、研究资料及既有用户文件。检查过程中没有移动或删除用户文件，也没有改动 `ShineKy.html`、`docs/` 或本机数据库。
- 确认 Vite 端口 1420 本轮开始时可用。`npm run tauri -- dev` 已成功启动 Vite，但原生构建未完成，WebView2 GUI 没有启动。干净环境报 `LNK1104 无法打开文件 msvcrt.lib`。
- 使用现存 `C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Tools\MSVC\14.44.35207\lib\onecore\x64\msvcrt.lib` 加入 LIB 后，CRT 链接阶段可继续，但编译 `vswhom-sys` 因当前 MSVC 安装缺少桌面 C++ 头文件目录（`include/excpt.h`）失败。已确认 10.0.26100.0 SDK 的 ucrt 与 um 库存在，而 SDK include 树不提供该 MSVC 头文件。不能据此认定产品构建失败，当前证据指向本机 C++ Build Tools 安装不完整。`
- `npm run build`：通过（Vue TypeScript 检查和 Vite production build）。`cargo fmt --manifest-path src-tauri/Cargo.toml --check`：通过。`cargo test --manifest-path src-tauri/Cargo.toml`：失败于链接 `msvcrt.lib`，尚未运行任何测试。前述 LIB 修正仅在单次 PowerShell 进程中试过，测试命令需在完整 MSVC C++ 桌面工具链可用的终端重试。
- 可复现步骤：工程根目录运行 `npm run tauri -- dev`；如需单独看 linker 错误运行 `cargo test --manifest-path src-tauri/Cargo.toml`。UI 尚未在 WebView2 实测，不能声称添加/打开、重启持久化、迁移、无损移除、托盘或 Alt+Space 已通过本轮实机验收。
- 下一步优先级仍是让 Windows MSVC 桌面 C++ 工具链完整可用（含桌面 x64 headers 和标准 CRT libs），再启动 Tauri GUI 并逐条验证交互。没有开启 bundle，也没有交付安装包。Everything/网络/命令执行继续保持诚实空态。

## 2026-12-13 原生端首轮实测补记

- 找到完整工具链与之前错误路径的根因：Community 下的 MSVC 目录只有 `bin`/`Auxiliary`，桌面 C++ `include` 与普通 x64 CRT 库实际在 `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207`。用该目录加 Windows SDK 10.0.26100.0 配置环境后，原生编译成功并实际启动 Tauri 2/WebView2 窗口。
- 本机可复现环境：`PATH` 前置 BuildTools `bin/HostX64/x64`，`LIB` 包含 BuildTools `lib/x64`、SDK `Lib/10.0.26100.0/ucrt/x64` 与 `um/x64`，`INCLUDE` 包含 MSVC include 和 SDK ucrt/shared/um/winrt，设置 `CC`、`CXX` 指向 BuildTools `cl.exe`，`CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER` 指向 BuildTools `link.exe`。随后运行 `npm run tauri -- dev`。
- 原生 WebView2 已显示 948×620 主界面、A 侧栏、项目布局、快速搜索、设置。界面操作增加 `https://example.org`、临时验收 txt 与目录，共 3 项，路径位于 `%LOCALAPPDATA%\ShineKy\shineky.db`。文件打开后在 Notepad 显示验收标记文本；网址打开后 Edge 显示 Example Domain；目录启动命令完成并产生 Explorer 窗口。手工关闭开发进程后再次运行，同一 SQLite 中三项仍显示，证明这次桌面库重启持久化。
- `最近使用`分类实测仅显示两条有 `last_launched` 时间的项目，目录记录尚未打开则不出现。左侧分类栏折叠和展开均实测成功，项目区仍保持原布局。通过 Alt+Space 打开快速搜索面板成功，快捷键代码包含 Tauri 全局注册；由于自动化发键时主窗口未聚焦到应用，未独立证实从外部应用唤起。点击快速搜索按钮可以显示快速搜索与三个已保存入口。
- Tray 图标初始化路径编译成功且关闭 UI 后进程仍短时存在，但系统托盘区域未可由当前 UI 自动化捕获，因此左键恢复和托盘菜单退出仍未验收。任务栏中临时未发现运行窗口，不能把代码存在说成托盘已验证。
- 文件/目录移除尚未执行，避免通过 UI 的删除类动作触发测试记录移除。本机验收文件/目录现仍位于 `%TEMP%`，原件未动。因手工加入的验收记录仍留在本机数据库，以便用户复核，未清除数据库。
- Rust 测试：使用 BuildTools + SDK 环境运行 `cargo test --manifest-path src-tauri/Cargo.toml`，2 项通过（旧数据库迁移保留数据、SQLite 重开持久化）。前端 `npm run build` 通过；`cargo fmt --manifest-path src-tauri/Cargo.toml --check` 通过。本轮没有开启 bundle 或生成安装包。
- 原生 WebView 中设置 → 外观可见五种皮肤和浅色/深色/跟随系统选项，本轮未逐个切换回归。没有修改 `ShineKy.html`、`docs/` 或任何既有用户文件。
- Git 仍未首次提交，`.gitignore` 和 `docs/_rea_work/` 范围尚待按首次提交要求审查；无关研究产物未提交。
- 移除流程目前只到确认弹窗：UI 明确提示仅删除启动记录、保留原文件。点确认会实际从本机 SQLite 删除一条记录，因此未替用户确认该删除动作。三个数据库验收入口仍保留，两个临时测试目标也仍在原位。继续验证需在用户确认后点“确定”，再查询数据库确认对应记录消失且文件仍存在。
- 注意本轮 `npm run tauri -- dev` 交互期间出现一次疑似不寻常的窗口消失，相关运行进程随后结束；原因尚未定位。另一次启动及 WebView2 使用过程正常，需后续复查托盘关闭按钮与开发进程退出之间的关系。
- 补充验证：已在原生添加对话框打开“文件”“文件夹”浏览器入口，并实际填入绝对路径添加。临时验收文件及目录路径格式正确，文件/文件夹打开均调用系统默认关联程序。快速搜索的网络/Everything/命令行空态保持明确，不显示假结果。
- 移除端到端未继续：系统弹窗提供的取消按钮已点击，三条启动记录与 TEMP 原件当前均存在。因此“移除仅删启动项、不伤原文件”已有代码路径和提示，但 SQLite 删除效果未经实机验证。
- Alt+Space 第二次测试仍以活动主窗口接收自动化快捷键，未观察到从其他窗口全局唤起。主窗口按钮可确定打开快速搜索；全局注册代码已执行但回调尚无外部触发证据。

## 2026-12-13 热键与托盘复核

- 本轮开始时 ShineKy dev 进程仍在运行，LOCALAPPDATA 数据库有 3 条验收入口，TEMP 验收文件/目录原件仍存在。Git 仍无提交。
- CUA 在 ShineKy 窗口中发送 Alt+Space 的可见结果是打开 Windows 原生窗口系统菜单，不是 ShineKy 快速搜索。故先前“Alt+Space 在应用内成功”不能当作全局热键验收通过。代码中 onMounted 注册插件回调仍存在，但未用另一个应用成功触发。需修复原生系统菜单抢占行为，并从外部窗口验证。
- 托盘图标、左键恢复、托盘菜单尚未验收。关闭窗口按钮会隐藏窗口，但进程仍在任务管理器中；当前 UI Automation 没有给出托盘图标可操作目标。下一步用系统托盘溢出区域截图/窗口清单识别图标，验证恢复和退出。
- 移除对话框在前轮已取消。本轮没有发起删除。数据库 3 条记录及 TEMP 原件保持原样，用户数据没有清理。

## 2026-12-13 后续功能复核

- 原生 UI 实测发现 Alt+Space 被 Windows 系统菜单截获。展示的弹出菜单含移动/大小/最小化/最大化/关闭，快速搜索没有打开。工作区运行于无系统标题栏窗口但系统菜单仍可通过 WebView2 输入传播触发。下一步应在 Tauri 原生层禁用/拦截 WM_SYSCOMMAND/SC_KEYMENU 或选择不冲突的可配置组合键，不能将插件源码注册等同实测可用。
- 皮肤设置页五种色板可见。点击鸢尾紫后界面选中状态变化且 `%LOCALAPPDATA%\ShineKy\shineky.db` 的 settings 表写入 skin 值，证明该设置真实持久化。本轮未完成所有五皮肤及浅/深/系统模式回归。
- 界面设置操作期间出现过短暂的 WebView2 可访问性超时，但窗口进程仍响应，点击应用空白区后 AX 恢复。未清空数据或关闭进程。
- 外观/布局端到端补验：WebView2 中逐项点击并检查选中状态，五种皮肤（极光蓝、鸢尾紫、松石绿、落日橙、石墨灰）均可切换，主题浅色/深色/跟随系统均可切换，网格/列表/封面均可切换；列表行展示路径，封面卡片展示大图块。设置由 SQLite settings 表持久化。实测后将设置恢复为初始极光蓝/system/grid，检查 DB 当前值为上述三项。
- 重新运行 `npm run build`、BuildTools + Windows SDK 环境下 `cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo test --manifest-path src-tauri/Cargo.toml`，均通过，测试 2/2。
- Alt+Space 原生冲突仍是已确认缺陷：向无边框主窗口发送此组合键弹出 Windows 系统菜单，快速搜索未出现。需要实现原生层拦截/禁用系统键菜单或让用户配置另一组合键，之后重新实测。
- 点击主窗口“隐藏到托盘”后进程继续运行，符合隐藏而非退出的行为；托盘图标、左键恢复和菜单退出在当前自动化 UI 中尚未可定位，仍待真实托盘交互验收。关闭开发运行后需监控 Vite/Tauri 进程状态，避免把托盘隐藏误判为退出。
- ShineKy 主进程仍在运行以供用户接手复核。SQLite 仍有 3 条验收记录，测试 txt 和目录原件也在 TEMP 原路径；未删除用户或验收数据。

## 2026-12-13 Alt+Space 修复尝试

- 根因：无边框 Tauri/WebView2 窗口把 Alt+Space 传递给 Windows，Windows 打开窗口系统菜单；原先的前端 keydown 和 global-shortcut 插件没有抢先处理该组合键。
- 已修改桌面端快捷键实现：移除前端 global-shortcut 插件注册及权限，Windows 原生用 `WH_KEYBOARD_LL` 低级键盘 hook 捕获 Alt+Space，屏蔽系统菜单消息并向 Tauri 发 `quick-search-shortcut` 事件；前端订阅后显示快速搜索并显示/聚焦窗口。非 Windows 平台没有启用该 hook。Hook 由 Tauri `AppHandle` 管理并在 drop 时卸载。
- 验证：BuildTools/SDK 下 `cargo fmt --manifest-path src-tauri/Cargo.toml --check` 通过；`cargo test --manifest-path src-tauri/Cargo.toml` 2 项 SQLite 测试通过；`npm run build` 通过；`npm run tauri -- dev` 构建并启动 WebView2 窗口成功。
- 尚未完成快捷键交互验收：Computer Use 中 Edge/Chrome 窗口被操作系统报告为最小化，无法切换至外部窗口发送快捷键；当前屏幕上新 ShineKy 窗口显示正常，但没有另一应用前台状态下的结果截图。因此不能宣称钩子已实测解决冲突。下轮需从可用的外部应用窗口发送 Alt+Space，观察无系统菜单且快速搜索出现，并检查键盘 hook 若注册失败会记录可见错误。
- 本机 `%LOCALAPPDATA%\ShineKy\shineky.db` 仍有三条验收入口，未清空或直接更改；本轮没有修改 ShineKy.html、docs 或删除用户文件。Git 仍无首次提交。

## 2026-12-13 Alt+Space hook verification update

- Added logging around hook registration and capture. Native launch output confirms `Alt+Space low-level hook registered`. On a later foreground ShineKy test, pressing `Alt+Space` opened the quick-search UI and listed all 3 SQLite entries, visibly replacing the main home view. The earlier same-process pipe also recorded `Alt+Space captured and event emitted`, showing the low-level hook saw a keypress and emitted the Tauri event.
- Superseded by the final cross-app test below: WorkBuddy was visible when Alt+Space opened the ShineKy quick-search overlay. The input had focus and all three local entries were visible.
- Hook registration failure now emits a frontend `quick-search-shortcut-error` toast and logs the Windows last-error code. This replaces silent failure with visible diagnosis. Hook unregister remains in `Drop`.
- Vite and Tauri dev currently run in separate sessions (Vite 1420, Tauri `cargo run`), which provided persistent log capture without the previous beforeDev watcher restarts. User data remains unchanged, DB still has 3 entries.
- External shortcut verification completed in the latest pass: with WorkBuddy visible, `Alt+Space` opened ShineKy's quick-search overlay over WorkBuddy. The search textbox had focus and all 3 saved local entries were visible. This verifies the low-level keyboard hook works across applications and prevents the Windows system menu.
- 托盘/隐藏生命周期补验：桌面 UI 点击“隐藏到托盘 / 关闭预览”后，UI Automation 的窗口列表不再列出 ShineKy 主窗口，但 `Get-Process` 仍确认进程运行。随后从 Notepad（已打开的原验收 txt，内容仅见原验收标记）发送 Alt+Space，隐藏的 ShineKy 恢复并显示快速搜索，3 条本地记录可见。此项验证了隐藏后可用快捷键恢复窗口和搜索。系统通知区域的 ShineKy 图标及其左键恢复、右键菜单仍未通过 UI Automation 定位，因此托盘直接交互尚未验收。
- 本轮结束复核：SQLite 条数仍为 3，设置值为 grid/极光蓝/system；TEMP 验收 txt 与目录存在。build、fmt、Rust 两测试通过。未点击移除记录，未清空或直接修改数据库。
- 本轮托盘交互复查：直接点击前端隐藏按钮后，进程仍运行而主窗口从自动化列表暂时消失；按 Alt+Space 可恢复并打开搜索。未定位到通知区域托盘图标，Win+B 未将可观察焦点移至托盘图标，故托盘图标左键/菜单退出仍未验收。通过快捷键恢复为已验证，不等于托盘本身验收。
- 本轮未移除启动记录。SQLite 三条记录、TEMP 文件和目录保持存在。无文件移动/删除，原型/docs未更改，Git 仍无首次提交。
- 本轮再次观察到 Windows 通知区域折叠箭头，但截图区域归属于 Explorer 的窗口客户区映射，向任务栏托盘坐标点击因坐标所属 screenshot region 不匹配而被拒绝。托盘图标本身和图标菜单仍未实测，不能将该箭头截图作为图标可见证据。
- 复跑 `npm run build`、cargo fmt 检查及 Rust SQLite 两项测试，均通过。数据库仍有 3 条入口，原 TEMP 验收对象存在，未移除/清空数据。
- 用户于本轮确认：实际点击系统托盘中的 ShineKy 图标后可显示主窗口。该项托盘左键/图标恢复已有用户实测确认；本代理尚未独立观察该点击。托盘右键菜单中的“打开闪启/退出”仍待核验。
- 用户继续确认右键托盘图标显示“打开闪启”和“退出”两个菜单项。该项菜单内容由用户在系统托盘直接观察确认。实际点击“打开闪启”菜单与“退出”菜单的效果仍需分别实测，本代理未触发退出以保留当前开发实例。
- 窗口白边/透明区域补验：用户澄清最外层白色区域应透出桌面，不应染成主题色。将 `html:root` 与 `body` 背景保持透明，Tauri 主窗口设置为透明，同时保留卡片内容底色；随后根据用户指出仍有的一圈线，确认是 Tauri 对 transparent + undecorated 窗口的原生 shadow 白边，将窗口配置 `shadow` 设为 false，并移除应用 `.window` 卡片自己的 1px 外沿 border，保留圆角和主体样式。重启客户端后主窗口截图显示主题卡片外透出桌面，快速搜索浮层外也能看到后方 WorkBuddy 内容，无白色矩形遮罩。
- 验证：`npm run build` 通过；BuildTools + SDK 下 cargo fmt 检查通过，Rust 测试 2/2 通过。数据库条目仍为 3，未清空。透明窗口的托盘/窗口拖动其它系统行为仍需后续回归。
- 外观与主界面补充：用户指出侧栏中重复出现“收起侧栏”。确认侧栏按钮和页脚（紧邻快速搜索）的按钮重复后，已移除侧栏内的重复项，保留页脚按钮，符合 A 方案底部控件布局。`npm run build`、Rust fmt 检查、SQLite 两项测试通过。
- 窗口外缘调整：按用户澄清，外围空白应透明露出桌面。WebView 根页面和 Tauri 原生窗口启用透明；进一步关闭 Windows DWM 默认边框色并关闭原生 shadow，`.window` 卡片自身的 1px 描边去除，同时保留圆角和主体主题卡片。透明窗口重启后背景可透出桌面；外观改变后已再次构建和运行 Rust 测试。
- 最新原生截图复核：主窗口外围留白透出后方 WorkBuddy 界面，DWM 系统 1px 白色外沿线在 `shadow=false` 与 `DWMWA_BORDER_COLOR=DWMWA_COLOR_NONE` 后已不可见。快速搜索作为主窗口内浮层显示，浮层以主题卡片绘制，周边透出 WorkBuddy 背景。
- 修正项目列表模板多显示的字面 `}`。前端 build、cargo fmt 检查、SQLite 两项 Rust 测试再次通过。

## 2026-12-13 快速搜索交互修订

- 起始核对：Git 为 `main`、无首次提交，文件仍为未跟踪状态；本机 `%LOCALAPPDATA%\ShineKy\shineky.db` 存在且未清理，现有三条验收记录与原 TEMP 文件/目录保留。没有改动 `ShineKy.html` 或 `docs/`。
- 快速搜索的关闭入口统一走隐藏窗口路径。X/Escape 隐藏搜索窗口，不再切回显示完整窗口；增加 `quickVisible` 区分搜索已关闭且完整窗口仍显示的状态，使重复快速搜索热键能够关闭面板。完整窗口/快速搜索切换键在两个界面间互切。搜索面板状态会同步到原生快捷键钩子。
- 失焦关闭设置沿用持久化 `close_quick_on_blur`；原生窗口失焦时按此开关隐藏搜索。点击透明 backdrop 也按同一设置关闭。删除了重复的完整窗口快捷键设置行和重复的“展开结果”只读行；来源和操作键位仍可逐项录制，快捷提示改为读取已配置值。
- 原生低级键盘钩子改为按被截获主键去重，修复普通组合键在 modifiers 先按下时不发事件的情形。旧版快捷键 JSON 缺少新增字段时使用默认值补齐。来源事件精确匹配 source-0 至 source-3。
- 检查结果：`npm run build` 通过；`cargo fmt --manifest-path src-tauri/Cargo.toml --check` 通过；在 Build Tools 14.44.35207 + Windows SDK 10.0.26100.0 环境下 `cargo test --manifest-path src-tauri/Cargo.toml` 通过，3 项测试包括旧库迁移、重开持久化和移除启动项不删除原文件。Tauri `dev` 构建通过，输出确认 `Alt+Space low-level hook registered`。
- 新客户端首次打开未出现在自动化窗口清单中，重启第二实例后窗口可见并显示 WebView2 主界面和 3 条原有验收记录。当前 CUA 对 captured window 激活失败，故 X/Escape、失焦开关、快捷键互切、来源键及新 UI 的逐项 WebView2 点按回归未能完成，暂按代码已实现/构建通过记录，不标实机交互通过。2 个开发运行会话仍可能保留，复测前应检查并清理仅属于 ShineKy 的会话/进程。
- 1420 端口曾被确认命令行为本工程路径的 Vite 进程占用，已停止该明确的预览进程后成功启动 Tauri dev。没有生成安装包，没有提交 Git，也未审查首次提交的 `.gitignore` 和研究文件范围。Everything、网络搜索和命令执行保持空态。

### 快速搜索设置入口状态补充

- 后续检查发现快速搜索的帮助按钮与底部“设置”按钮直接更换到设置视图时，未同步清除 Rust 快捷键钩子的快速搜索活动标记。已统一改为调用 `showQuickSettings`，进入设置前清除可见状态和原生活动标记。
- 再次运行 `npm run build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、MSVC/SDK 配置下 `cargo test --manifest-path src-tauri/Cargo.toml` 均通过，Rust 3/3。
- 新一轮 Computer Use 在选择 Edge 外部窗口时因其判定 URL 未验证停止；当前没有新 WebView2 交互结果。之前记录中的 X/Escape、失焦、互切与来源快捷键实测限制仍然有效。

## 2026-12-13 快捷键钩子复核与原生实测

- 再次核对 Git 仍为 main/无提交；本地 DB 为原 3 条记录，TEMP 验收 txt 与目录均存在。未触碰 `ShineKy.html`、`docs/` 或本机验收数据。
- 发现并修复原生低级键盘钩子在每次按键时同步读 SQLite 的做法，改为启动时读取快捷键并缓存，设置持久化时更新缓存。钩子仅对组合键或 ShineKy 前台窗口内的单键快捷键发送/拦截，避免在其他应用抢走 Escape、Enter、方向键等单键。来源快捷键仅在有修饰键时走全局钩子。支持 Backspace 取消录制，Escape 可被录制；冲突检查排除当前动作原绑定。搜索打开/关闭发出本机事件用于焦点维护，桌面完整窗口的自定义切换键在键盘消息路径也可用。
- 最新验证：`npm run build` 通过，`cargo fmt --manifest-path src-tauri/Cargo.toml --check` 通过，Build Tools 14.44.35207/SDK 10.0.26100.0 下 `cargo test --manifest-path src-tauri/Cargo.toml` 通过 3/3，`cargo check --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-msvc` 通过。`npm run tauri -- dev` 新编译启动成功，控制台确认 `Alt+Space low-level hook registered`。
- 原生 WebView2 实测点击页脚快速搜索按钮能显示面板，四来源标签及来自 SQLite 的三个启动记录均可见。点 X 后面板从窗口内容中消失且进程保留，但 CUA 随后不再可操作该隐藏窗口。通过程序入口恢复后再次点快速搜索显示面板成功。向搜索窗口发送 Alt+Space 后状态无法由 AX 稳定读取，不能标记重复按键 toggle 已通过；X 后隐藏本身的观察为页面消失，但下一次唤起由按钮触发，不是原生快捷键。外部失焦开关、完整窗口热键切换、来源热键和录制修改也仍未逐项验收。
- 新发现快捷键钩子与界面操作虽已构建，真实交互尚未闭环。下一步继续在 CUA 可稳定控制的原生窗口里逐项测试 X/Escape、Alt+Space 两次、主窗口热键、四来源、失焦开关、来源录制后重启持久化；修复任何实测问题。托盘右键菜单项仅由用户报告可见，菜单实际行为仍待验收。未打包。

## 2026-12-13 搜索焦点交接与钩子边沿修订

- 当前仍为 main/无提交，未跟踪文件范围未变。数据库文件保持 24,576 字节，TEMP 验收文件与目录仍存在，未修改 ShineKy.html/docs。
- 原生钩子增加按下事件边沿状态，匹配主键按下时只发送一次事件，松开匹配主键时清除状态。失焦关闭启用时，快速搜索显示后的 300ms 窗口焦点交接不触发自动隐藏，减少旧窗口失焦事件与新窗口聚焦竞态。
- `npm run build`、cargo fmt check、Rust tests 3/3、Windows target cargo check 全通过；最新版 `npm run tauri -- dev` 重新编译启动并注册 hook。1420 首次被占用后再检查已空闲，无需停止其他进程。
- CUA 实测点击主界面页脚按钮可以显示四标签搜索面板和 SQLite 三条记录。点 X 操作时 CUA 随后报告窗口不可用，无法取得点击后的窗口可见性状态；Alt+Space 通过 CUA 注入后截图仍显示主界面，因此不能视为快捷键成功或失败的可靠系统输入验收。上一轮与本轮自动化会话存在焦点/AX通道不稳定。继续验收需得到更稳定的原生窗口输入路径或外部键盘实测。
- 失焦关闭开关、完整窗口/搜索互切键、标签自定义录制及重启持久化仍未做 WebView2 端到端验收。不要将钩子注册与编译通过说成这些行为实机已通过。

## 2026-12-13 热键边沿测试与托盘状态同步

- Git 仍为 main/无首次提交；`ShineKy.html` 和 `docs/` 未改。本机 `%LOCALAPPDATA%\ShineKy\shineky.db` 仍为原文件，TEMP 验收 txt/目录未动。
- Windows 快捷键钩子改为按匹配主键的 keydown/key-up 生命周期管理，一次按住只发一次 Tauri event，松开对应主键才复位，避免修饰键 keyup 把 toggle 状态提前清除。增加 Windows cfg 下 shortcut matcher 单测，覆盖 Alt+Space modifier、Escape、F3、ArrowUp、Delete、越界 F26。托盘图标左键恢复现在也 emit `tray-open-main`，和菜单“打开闪启”路径同步 Quick UI 状态。
- `npm run build` 通过；`cargo fmt --manifest-path src-tauri/Cargo.toml --check` 通过；Build Tools 14.44.35207 + SDK 10.0.26100.0 环境 `cargo test --manifest-path src-tauri/Cargo.toml` 4/4；`cargo check --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-msvc` 通过。
- 最新桌面会话中，CUA 再次报告某些 ShineKy/notepad window 不可用或 minimized。前轮已从 WebView2 观察到点击快速搜索按钮显示四标签及三条入口。当前不能可靠实测 X、Escape、Alt+Space 重复 toggle、失焦开关、来源键位录制及托盘左键状态同步。上述新代码只标构建/测试通过，不能标 UI 端到端通过。Tauri dev 进程在本轮开始时仍运行旧版本，最新更改尚未启动到 GUI；下一轮需释放/确认端口后重启以加载最新二进制。
- 不打包、不提交。Everything/网络/命令执行保持诚实空态。`.trimEnd(); Add-Content -LiteralPath '.workbuddy/memory/2026-12-13.md' -Value @'
- 本轮快捷键改为匹配主键 keydown 与相同 keyup 配对后复位，新增 Windows cfg matcher 单测（Alt+Space、Escape、F3、ArrowUp、Delete、无效 F26）。tray 左键恢复补发 `tray-open-main` 同步前端回主界面。build、fmt、Rust tests 4/4、Windows target cargo check 通过。CUA 当前 window inventory 报 ShineKy/notepad minimized/unusable，故新代码尚未实机启动；X/Escape/toggle/失焦/source/tray 状态仍未端到端验证。DB和TEMP原件保持，没动原型docs，未提交/打包。

## 2026-12-13 最新 WebView2 快捷搜索验收

- 已检查最新工程仍在 main、无首次提交。使用完整 MSVC Build Tools 14.44.35207 与 Windows SDK 10.0.26100.0 启动 `npm run tauri -- dev` 成功，WebView2 主界面可见，三条原 SQLite 项目显示。1420 首次探测与启动时状态不一致，netstat 最终确认空闲后重试成功。控制台确认 `Alt+Space low-level hook registered`。
- WebView2 中主界面快速搜索按钮打开搜索面板成功，四个标签和 SQLite 三条记录可访问。X 按钮触发后的后续 AX 轮次无法使用窗口句柄，呈现为窗口从可操作树中消失；通过单实例入口恢复后主界面显示。按 Escape 后同样窗口句柄失效，单实例恢复检查落在完整主界面，符合快速搜索隐藏行为。快速搜索标题栏的“切换到完整窗口”按钮实测将面板切回完整 A 方案主界面。此项切换实机通过。
- Alt+Space 从完整窗口发送后无法立即读取 AX，但当时屏幕截图显示快速搜索面板在当前前景内容上方。再次打开快速搜索后发第二次 Alt+Space，AX 通道变为 unavailable，随后单实例恢复入口也无法重绑定句柄。本次可记首次快捷键唤起有截图佐证，第二次 toggle 是否确实隐藏仍未最终证实。外部应用失焦关闭开关、四来源自定义热键录制/持久化和主窗口自定义热键互切尚未逐项验收。
- 最终验证 `npm run build` 通过，Rust fmt check 通过，Rust 测试 4/4（包括 Windows matcher 与三项 SQLite 数据测试），Windows target cargo check 通过。本地 SQLite 文件仍为 24,576 字节、LastWriteTime 2026-12-13 19:25，三条原记录未删除；TEMP 验收文件与目录存在。未更改 ShineKy.html/docs，未生成安装包、未提交 Git。

## 2026-12-13 快速搜索交互回归补记与架构对照

- 当前 Git `main` 仍无提交，未跟踪文件范围未变。`ShineKy.html`、`docs/` 和研究产物未改动。本机 DB `%LOCALAPPDATA%\ShineKy\shineky.db` 仍 24,576 bytes、LastWriteTime 仍 2026-12-13 19:25；三条验收记录与 TEMP 测试 txt/目录保留。
- 新版 `tauri dev` 中可见完整主界面和三条 SQLite 记录。点击快速搜索按钮后四来源与三条记录出现。搜索标题栏“切换到完整窗口”点击后切回完整主界面并仍显示三条记录，实机确认通过。点 X/按 Escape 后 CUA 输入窗口不可用，经程序单实例入口恢复后显示完整主界面，符合隐藏搜索的预期，但点击动作后窗口状态由自动化层恢复确认，尚非系统窗口可见性 API 的直接断言。
- 在主窗口按 Alt+Space 后的截图显示快速搜索面板覆盖前景内容，支持首次热键唤起。搜索状态下第二次按 Alt+Space 后 AX 状态不可用，单实例恢复调用本身也无法重绑定窗口，故 toggle 关闭仍为未确定，不宣称通过。自动化对来源快捷键、搜索页主窗口热键、失焦开关和来源键录制仍未完成。
- 产品对照的重要待办：Dawn 指南确认 `quick_search` 为独立 Tauri 窗口，且预创建隐藏以秒开；本项目 `tauri.conf.json` 只有 `main` 窗口，快速搜索为 `App.vue` 条件渲染视图。要实现关闭搜索但保留主窗口、窗口外失焦及跨窗口互切的稳健语义，需后续评估/实现 Tauri 独立 quick_search 窗口与状态同步。该结构差异影响真实使用，优先级高于只做外观细节。不能把当前条件视图称为独立窗口。
- 最新命令结果：`npm run build` 通过；`cargo fmt --manifest-path src-tauri/Cargo.toml --check` 通过；Build Tools 14.44.35207 + Windows SDK 10.0.26100.0 环境下 Rust 测试 4/4；`cargo check --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-msvc` 通过。未生成安装包、未提交 Git、Everything/网络搜索/命令执行仍为空态。

## 2026-12-13 独立快速搜索窗口实现与首轮实测

- 本轮开始核对 Git 为 `main`/无提交，用户文件与研究资料均未跟踪；本机数据库仍为验收用原文件。未修改 `ShineKy.html` 与 `docs/`，没有删除/移动本地文件或清理数据库。
- 按 Dawn 指南的独立 `quick_search` 窗口结构，将快速搜索从 `main` 单窗口视图分离。Tauri 配置新增 `quick_search` 原生窗口，启动时 `visible=false`、置顶、跳过任务栏，窗口尺寸 640×420；Vue 根据当前 window label 分别绘制完整主界面或搜索界面。主窗口搜索按钮与 Alt+Space 显示/隐藏独立搜索窗，来源热键通过定向 Tauri event 传递给搜索窗，完整窗口按钮隐藏搜索窗并显示/聚焦 main；X/Escape 隐藏搜索窗而主页保留。搜索窗帮助/设置操作通过事件切换至主窗口设置。托盘恢复事件只在 main 窗口消费，快捷键 active 状态同步由 main 控制。
- 更新 capability 绑定至实际存在的 `main` 与 `quick_search` label，去除不存在的 settings label。
- 验证：`npm run build` 通过；`cargo fmt --manifest-path src-tauri/Cargo.toml --check` 通过；Build Tools 14.44.35207 + Windows SDK 10.0.26100.0 下 `cargo test --manifest-path src-tauri/Cargo.toml` 4/4；`cargo check --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-msvc` 通过。`npm run tauri -- dev` 成功启动并确认 `Alt+Space low-level hook registered`。
- 原生窗口清单首次显示两个独立 HWND，标题为“ShineKy 闪启”和“ShineKy 快速搜索”。Alt+Space 后仍同时列出两个窗口。独立搜索窗截图显示搜索栏、四个来源标签及 SQLite 三条项目；CUA 对该窗口 AX 读取报告 unavailable，但截图为实际窗口内容。点击其 X 后该搜索 HWND 从窗口清单消失，main HWND 保留，实测确认关闭搜索不会关闭主页。Alt+Space 事件后独立窗口出现，作为快捷键唤起的实机证据。搜索窗 AX 不可用，主窗口页脚按钮的本轮触发未能稳定观察事件送达，主窗口自定义切换键、搜索窗 Escape、失焦关闭开关、来源快捷键操作及录制/重启持久化仍待逐项验收。
- 本轮未改数据库记录；本地 DB 大小/时间需以终端复核为准。TEMP 验收文件/目录未操作。未生成安装包、未提交 Git。Everything、网络搜索和命令执行仍为空态。`.trimEnd(); Add-Content -LiteralPath '.workbuddy/memory/2026-12-13.md' -Value @'
- 依据 Dawn 独立 quick_search 架构，新增启动时隐藏/置顶/skipTaskbar 的 Tauri quick_search 原生窗口，Vue 按窗口 label 渲染主/搜索界面；按钮/热键主控 show/hide，搜索窗X/Escape hide，来源事件定向分发，完整窗口按钮回主界面。capability 标签改为真实 main/quick_search。
- build、fmt、cargo test 4/4、Windows target cargo check 全通过。tauri dev 新编译启动成功，日志 hook registered。CUA 窗口列表明确同时列出“ShineKy 闪启”和“ShineKy 快速搜索”两个 HWND；搜索截图有搜索框/四来源/三 SQLite 项；Alt+Space 后两个窗仍同时存在。点搜索 X 后 quick HWND 从列表消失而 main HWND 保留，实测确认关闭行为。AX 对 quick 窗口 unavailable，主窗搜索按钮本轮触发不确定；Escape/失焦开关/主窗自定义热键/来源键录制仍待验收。未动原型docs/DB，未提交打包。

## 2026-12-13 独立搜索窗完整交互实测

- 新增 Tauri `quick_search` 预创建窗口后，继续修复独立窗布局：`.quick-shell` 去掉主页 620×440 最小尺寸限制，搜索卡片填满 640×420 客户区；所有显示路径统一执行 `center()` → `show()` → `setFocus()`，并在 capability 增加 `core:window:allow-center`。两个窗口均应用 DWM 去边框。
- 将 Alt+Space 的显示/隐藏切换集中到 Rust 原生层 `toggle_quick_search`：原生钩子直接判断 `quick_search` 可见性并执行 `hide` 或 `center/show/setFocus`，再广播 `global-shortcut-pressed` 让两个 WebView 同步 active 状态。前端主窗口收到该事件时只同步 `QUICK_SEARCH_ACTIVE` 与 dismiss 事件，不再自行 toggle，避免双 WebView 竞争。
- 原生 WebView2 实机验证通过：主窗口页脚按钮可打开独立搜索窗，CUA 截图显示搜索卡片完整居中、外围透明，四来源标签和 SQLite 三条记录可见。Alt+Space 在主窗口按下可显示独立 HWND，再次按下可隐藏该 HWND 并保留主窗口；Escape 和标题栏 X 均可隐藏搜索窗；标题栏“切换到完整窗口”按钮可隐藏搜索窗并保留主页。Alt+1/Alt+2 在搜索窗内可切换项目/网络来源，Everything、网络、命令行均保持诚实空态。
- 快速搜索设置入口已实测：点击搜索窗底部“设置”会隐藏搜索窗并在主窗口打开“快速搜索”设置页。失焦关闭开关可在 UI 中切换并真实写入 SQLite `close_quick_on_blur=true/false`，测试后已恢复为 `false`。真实失焦到外部浏览器窗口时，开启状态下搜索窗从窗口清单消失，符合设置语义。
- 最新检查：`npm run build` 通过；`cargo fmt --manifest-path src-tauri/Cargo.toml --check` 通过；Build Tools 14.44.35207 + Windows SDK 10.0.26100.0 下 `cargo test --manifest-path src-tauri/Cargo.toml` 4/4；`cargo check --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-msvc` 通过。Rust 钩子仍保留临时 `shortcut keydown/keyup` 诊断日志，完成验收后应移除。
- 尚未完成的端到端项：Alt+3/Alt+4 来源键、Ctrl+Tab/Ctrl+Shift+Tab 循环来源、F3 展开/收起、来源快捷键自定义录制与重启持久化、完整窗口自定义热键双向切换、外部应用焦点下真实 Alt+Space、托盘菜单“打开闪启”行为。搜索窗 AX 有时返回 unavailable，但截图和原生 HWND 清单可证明状态变化。
- 数据保护复核：本机 `%LOCALAPPDATA%\ShineKy\shineky.db` 仍为原 24,576 字节、三条验收入口保留；TEMP 验收 txt 与目录存在。未修改 `ShineKy.html`、`docs/`，未提交 Git，未生成安装包。Everything/网络搜索/命令执行仍未接入。

## 2026-12-13 快捷键录制、外部唤起与托盘恢复实测

- 移除 Rust 键盘钩子中的临时 `shortcut keydown/keyup` 诊断日志和前端未使用的 `toggleQuickWindow` 函数。将主窗口切换键 `Alt+Shift+Space` 收敛到 Rust 原生 `toggle_between_main_and_quick`：搜索窗可见时隐藏搜索并显示主页，否则显示搜索窗。`Alt+Space` 与 `Alt+Shift+Space` 双向切换均已实测通过。
- 快捷键自定义录制已端到端验证：设置页将“项目”来源录制为 `Ctrl+1` 后，SQLite `settings.shortcuts` 写入完整 JSON；将“网络”录制为同一组合键时 UI 提示“该快捷键已被使用，请选择另一个组合键”，网络保持 `Alt+2`。重启客户端后设置页和搜索窗标签均显示 `Ctrl+1`，通过 `Control_L+1` 成功切回项目来源。测试后已恢复默认 `Alt+1`，数据库复核确认 `shortcuts` 为默认值、`close_quick_on_blur=false`。
- 搜索窗内键盘分发新增来源键匹配，`Alt+1`/`Alt+2`/`Alt+3`/`Alt+4`、`Ctrl+Tab`、`Ctrl+Shift+Tab` 和 `F3` 均已实测。`Alt+3`/`Alt+4` 分别切换到 Everything 和命令行；Everything 下 `F3` 触发展开/收起状态。未接入来源仍显示诚实空态。
- 外部应用唤起已验证：从 Notepad 窗口发送 `Alt+Space` 后，独立 `ShineKy 快速搜索` HWND 重新出现在窗口清单，主窗口同时保留。点击搜索结果打开后，搜索窗自动隐藏，仅主窗口保留，SQLite `last_launched` 更新，原文件未动。
- 托盘生命周期已补验：主窗口点击“隐藏到托盘”后 ShineKy HWND 从窗口清单消失但进程仍存在；再次启动同一 exe 由单实例插件恢复主窗口。托盘图标左键恢复和右键菜单项仍由用户此前确认，菜单“打开闪启”的实际点击未由代理执行。
- 最新检查全部通过：`npm run build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、Build Tools 14.44.35207 + Windows SDK 10.0.26100.0 下 `cargo test --manifest-path src-tauri/Cargo.toml` 4/4、`cargo check --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-msvc`。本机 DB 仍为 24,576 字节、三条验收记录保留，TEMP 验收 txt 与目录存在。未改 `ShineKy.html`/`docs/`，未提交 Git，未生成安装包。
- 剩余未验证项：托盘菜单“打开闪启”按钮的实际点击效果、五个皮肤与三主题在最新独立窗口架构下的回归、安装包构建与升级保留数据验证。CUA 的 `ctrl+1` 组合键注入不稳定，`Control_L+1` 可用；真实键盘输入应优先复测。

## 2026-12-13 五皮肤与主题模式回归

- 在最新独立 `quick_search` 窗口架构下复核外观设置：WebView2 设置页可见五种皮肤（极光蓝、鸢尾紫、松石绿、落日橙、石墨灰）和三种主题模式（浅色、深色、跟随系统）。
- 实测切换鸢尾紫、石墨灰、浅色、深色、跟随系统均可即时改变界面配色；浅色模式整体转为浅色，深色模式恢复暗色，跟随系统恢复当前系统外观。每次切换后 SQLite `settings.skin` 与 `settings.theme` 均写入对应值。
- 重启客户端后主窗口与独立快速搜索窗均加载同一皮肤设置，截图确认搜索窗同步显示石墨灰主题，说明双 WebView 共享 SQLite 设置正常。
- 测试结束后已恢复默认极光蓝、跟随系统、网格布局，SQLite 复核为 `skin=极光蓝`、`theme=system`、`layout=grid`，`close_quick_on_blur=false`，快捷键为默认 JSON。本机 DB 仍为 24,576 字节、三条验收记录保留，TEMP 验收 txt 与目录存在。
- 本轮未修改 `ShineKy.html`/`docs/`，未提交 Git，未生成安装包。剩余未验证项为托盘右键菜单“打开闪启”的实际点击效果和安装包构建/升级保留数据验证。

## 2026-12-13 Release 可执行文件构建与验证

- 使用 `npm run desktop`（即 `tauri build --no-bundle`）在 Build Tools 14.44.35207 + Windows SDK 10.0.26100.0 环境下完成 release 构建，耗时约 1 分 32 秒，生成 `src-tauri/target/release/shineky.exe`，文件大小 11,790,336 字节。
- `bundle.active` 仍为 `false`，因此这是可运行的 release 可执行文件，不是 MSI/NSIS 安装包，不能称为安装包交付。
- 启动 release 版本后，WebView2 主窗口正常显示，读取同一 `%LOCALAPPDATA%\ShineKy\shineky.db` 的三条验收记录和默认外观；Alt+Space 可打开独立 `ShineKy 快速搜索` 窗口，Escape 可隐藏搜索窗，Alt+Shift+Space 可再次打开搜索窗。release 版本与 debug 版本行为一致。
- 构建和 release 启动前后，本机 DB 保持 24,576 字节、LastWriteTime 2026-12-13 19:25:28，`skin=极光蓝`、`theme=system`、`layout=grid`、`close_quick_on_blur=false`、快捷键默认 JSON。TEMP 验收 txt 与目录存在。
- 当前 release 客户端仍在运行以供用户复核。未修改 `ShineKy.html`/`docs/`，未提交 Git。剩余未验证项为托盘右键菜单“打开闪启”的实际点击效果，以及安装包构建、安装、升级和卸载保留数据验证。

## 2026-12-13 托盘菜单用户确认与打包准备

- 用户亲自操作确认：通过通知区域 ShineKy 图标双击，或右键菜单“打开闪启”，均可打开闪启完整窗口。此项为用户直接观察，补齐了此前代理自动化无法访问系统通知区域的验证缺口。代理仍未独立点击托盘菜单。
- 打包准备：`npm run tauri -- info` 确认环境完整（WebView2 158、MSVC、rustc 1.100、Tauri 2.13.1）。Tauri 缓存 `%LOCALAPPDATA%\tauri\NSIS` 已含 makensis 工具链，具备生成 NSIS 安装包的条件。
- 数据保护：启用 bundle 前，已将本机 `%LOCALAPPDATA%\ShineKy\shineky.db` 及 WAL/SHM 备份到 `.workbuddy/db-backups/shineky-20261213-233745.db*`（主库 24,576 字节）。原库被运行中的 release 客户端占用，哈希以备份副本为准。安装/升级/卸载验证后需复核原库三条记录仍在。

## 2026-12-13 窗口互斥显示与免安装发版定稿

- 按用户要求实现完整窗口与快速搜索互斥显示。Rust 原生 `toggle_quick_search` 在显示搜索窗前隐藏主窗口，隐藏搜索窗时恢复并聚焦主窗口；前端 `showQuickWindow` 同样先隐藏主窗口，`hideQuick`（X/Escape 路径）和 `showMainWindow` 在关闭搜索后恢复主页。快速窗口内的 Vue 状态不再被 `hideQuick` 重置为 home，仅隐藏原生窗口。
- 用户确认发版只做免安装版，保持 `bundle.active=false`，未启用 NSIS 安装包。此前确认的 NSIS 工具链保留在 Tauri 缓存，不用于当前发版。
- 重新构建 release 免安装版：`src-tauri/target/release/shineky.exe`，11,748,640 字节，2026-12-13 23:45:19。启动该版本实测互斥行为：初始仅主窗口可见；按 Alt+Space 后原生窗口清单只剩“ShineKy 快速搜索”，主窗口隐藏；再按 Alt+Space 恢复主窗口并隐藏搜索；点击搜索窗 X 后同样恢复主窗口。只读 Win32 查询确认任一时刻只有一个窗口可见。
- 最终检查全部通过：`npm run build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、Build Tools 14.44.35207 + Windows SDK 10.0.26100.0 下 `cargo test --manifest-path src-tauri/Cargo.toml` 4/4、`cargo check --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-msvc`。本机 DB 保持 24,576 字节、三条验收记录，TEMP 验收 txt 与目录存在。数据库备份在 `.workbuddy/db-backups/shineky-20261213-233745.db*`。
- 未修改 `ShineKy.html`/`docs/`，未提交 Git。当前 release 客户端仍在运行以供用户复核。

## 2026-12-14 添加文件项目验证与类型高亮修复

- 修复添加对话框 UI bug：`.sheet button:last-child` 会把 quick-tabs 的最后一个“网址”按钮也染成选中色，导致“文件”和“网址”同时高亮。改为仅 `.sheet .actions button:last-child`，`.quick-tabs .active` 继续负责类型选中态。修复后初始状态三个类型均不高亮，选择“文件”后仅文件高亮。
- 端到端验证添加文件项目：新建 `%TEMP%\ShineKy移除验收\保留原文件.txt`（内容标记为“ShineKy 无损移除验收：此文件必须保留。”），通过主窗口“添加项目”对话框选择文件类型、填入名称“无损移除验收”和路径后保存成功。SQLite `item` 表新增第 4 条记录，界面显示“常用收藏 · 4 项”并弹出“项目已添加”。
- 点击该入口后文件由系统默认关联程序 Notepad 打开，标题为“保留原文件.txt - Notepad”，确认启动路径生效。原文件 SHA256 为 `0FDCE80693BD5CCC948CE5C96A101ED4F22847D5C26C8189E33E279E318C2ABD`。
- 无损移除实机验证进行到确认框：右键项目显示“只从闪启中移除「无损移除验收」的启动记录？原文件不会被删除。”该动作会删除本机启动记录，已向用户请求确认；本轮未点击“确定”，已用 Escape 取消对话框。当前 DB 保持 4 条记录，第 4 条为本轮新增测试项，其余三条原验收记录和所有 TEMP 原文件均保留。
- 重新构建 release 免安装版（`npm run desktop`，19.92 秒）并启动验证。`npm run build`、`cargo fmt --check`、Rust 4/4、Windows target `cargo check` 全部通过。未改 `ShineKy.html`/`docs/`，未提交 Git。
- 待办：用户确认后点击“确定”完成无损移除验证，核对第 4 条记录消失、原文件哈希不变；随后可删除本轮新增的测试文件和第 4 条记录（需用户确认）。

## 2026-12-14 首次提交范围审查（未提交）

- 审查前 `git ls-files --others --exclude-standard` 共 111 个未跟踪文件。发现两类不应进入版本库的内容：`.workbuddy/db-backups/`（本机 SQLite 备份，含用户启动项绝对路径）和 `docs/_rea_work/`（Ghidra/REA 中间产物，含 1.2MB 第三方可执行文件字符串转储、反编译日志、快照和逐函数伪代码）。
- 已更新 `.gitignore`：新增 `.workbuddy/db-backups/` 与 `docs/_rea_work/`，并注明原因。保留 `docs/Dawn-Launcher-3-Pro-逆向分析报告.md`（人工整理的分析结论）和 `docs/assets/ShineKy.png`。
- 复核结果：`git check-ignore -v` 确认数据库备份、字符串转储、反编译日志、`src-tauri/target/`、`node_modules`、`dist` 均被正确忽略；待提交文件从 111 个降至 34 个。
- 34 个待提交文件已逐项核对：工程源码（`src/`、`src-tauri/` 源文件与图标）、配置（`package.json`、`tsconfig.json`、`vite.config.ts`、`.gitignore`）、锁文件、原型 `ShineKy.html` 与 `.preview-deps/`、研究结论 `docs/Dawn-Launcher-3-Pro-逆向分析报告.md`、`docs/assets/ShineKy.png`、交接文档 `HANDOFF.md`，以及 `.workbuddy/memory/` 三个项目记录。未发现密钥、令牌或个人凭据类文件。
- 未执行 `git add` 或 `git commit`。首次提交前仍需你决定两个范围问题：`.preview-deps/`（离线原型的构建脚本与模板）和 `.workbuddy/memory/`（项目过程记录）是否纳入版本库。若只提交运行时工程，可再排除这两个目录，待提交文件将降至 26 个。

## 2026-12-14 快速搜索数据陈旧修复

- 实测发现：主窗口添加项目后，独立快速搜索窗仍显示旧的 3 条记录和“3 项”计数，新添加的「无损移除验收」没有出现。原因是搜索窗是独立 WebView，启动时加载过数据，但主窗口的添加操作不会通知它刷新。
- 修复：搜索窗在 `onFocusChanged` 收到焦点时先执行 `reload()`，再进入搜索态，确保每次唤起都读取最新 SQLite 数据。
- 重新构建 release 免安装版（20.26 秒）并实测：启动后按 Alt+Space 打开搜索窗，截图显示 4 条记录，包括新添加的「无损移除验收」，计数为“4 项”，修复生效。
- 检查全部通过：`npm run build`、`cargo fmt --check`、Rust 4/4、Windows target `cargo check`。本机 DB 仍为 4 条记录（含本轮测试项），所有 TEMP 原文件保留。未改 `ShineKy.html`/`docs/`，未提交 Git。

## 2026-12-14 文件夹与网址添加入口验证

- 补齐三类目标的添加验证。文件类型此前已验证，本轮实测网址和文件夹两个分支：
  - **网址**：对话框选择“网址”后输入框切换为网址字段，填入名称“网址添加验收”和 `https://example.com` 保存成功。SQLite 新增第 5 条记录（kind=网址），界面显示“常用收藏 · 5 项”。点击该入口后 Edge 启动新进程，活动标签页标题变为“Example Domain 和另外 25 个页面”，确认网址打开生效。
  - **文件夹**：对话框选择“文件夹”后标签正确变为“文件夹路径”，填入名称“文件夹添加验收”和 `C:/Users/Wendell/AppData/Local/Temp/ShineKy移除验收` 保存成功。SQLite 新增第 6 条记录（kind=文件夹），界面显示“常用收藏 · 6 项”。
- 三类目标的 UI 切换、类型校验、SQLite 写入均正常。当前数据库共 6 条记录：3 条原始验收记录 + 本轮 3 条测试记录（无损移除验收文件、网址添加验收、文件夹添加验收）。
- 本轮未执行删除操作，所有 TEMP 原文件和目录保留。未改 `ShineKy.html`/`docs/`，未提交 Git。
- 待办：本轮新增的 3 条测试记录（id 4/5/6）和测试文件/目录需在用户确认后清理；无损移除的实机验证仍待用户确认点击“确定”。

## 2026-12-14 拖拽导入、原生图标、磨砂透明与布局交互迭代

- **拖拽自动创建启动项**：
  - Rust 端新增 `add_dropped_paths` 命令，支持批量拖入普通文件、`.lnk` 快捷方式、`.url` 网址快捷方式（自动提取 HTTP(S) 网址并按“网址”类型入库）和文件夹，自动清理扩展名作为显示名称，跳过已存在路径并保留原文件。
  - 前端接入 Tauri `onDragDropEvent`，支持拖入提示浮层和直接拖放到左侧指定分类归类。
  - 实机拖入 `%TEMP%\ShineKy拖拽验收` 下的 `拖入测试文档.txt`、`记事本.lnk`、`闪启文档.url` 全部成功写入 SQLite（共 9 条记录），用户亲自确认可拖入，原文件完好。
- **真实 Windows 图标与无箭头快捷图标**：
  - 新增 `src-tauri/src/icon.rs`（内存缓存、不改动 SQLite 表结构）：`.lnk`/`.exe`/`.msi`/`.ico` 提取自身图标；`.bat`/`.cmd` 提取 `cmd.exe` 应用图标；`.txt`/`.pdf`/`.docx` 等文档类文件通过 `AssocQueryStringW(ASSOCSTR_EXECUTABLE)` 获取默认打开应用并提取该应用图标，失败时自动回退文件自身 Shell 图标。
  - 使用 `SHGetFileInfoW(SHGFI_SYSICONINDEX)` + `SHGetImageList(SHIL_EXTRALARGE)` + `ImageList_GetIcon(..., ILD_TRANSPARENT)` 提取 48×48 高清图标，去除 `.lnk` 快捷方式左下角小箭头。
  - 快速搜索候选栏与主窗口统一使用图标盒，网址显示地球图标、文件夹显示文件夹图标、本地文件显示真实系统/应用图标。
- **磨砂玻璃与透明度（无系统控制按钮）**：
  - 设置 → 外观 → 窗口外观新增“窗口透明度”滑块（35%–100%）与“磨砂玻璃效果”开关，持久化到 SQLite（`opacity`、`frost`），主窗口与快速搜索窗口同步生效。
  - 修复先前调用 `DwmExtendFrameIntoClientArea(-1)` 导致无边框窗口出现系统最小化/最大化/关闭按钮的问题，改用 `SetWindowCompositionAttribute(ACCENT_ENABLE_ACRYLICBLURBEHIND)` 配合 `DWMWA_WINDOW_CORNER_PREFERENCE` 与 `DWMWA_BORDER_COLOR=DWMWA_COLOR_NONE`，实机确认磨砂生效且无原生标题栏按钮。
- **布局、交互与动效**：
  - 添加项目弹窗默认选中“文件”选项卡（浏览器预览默认“网址”），打开即高亮；未选中选项卡和项目悬停增加主题色边缘呼吸光。
  - 主界面默认改为双击打开（单击仅选中，双击触发缩放与扩散波纹动效），在设置 → 项目中可切换“双击打开 / 单击打开”（`open_mode`）。
  - 设置 → 分类新增“侧栏切换方式”（点击切换 / 悬停切换，持久化 `sidebar_switch_mode`），实机验证悬停切换生效。
  - 平铺布局支持在图标上直接滚动滚轮或按 `Ctrl + 滚轮` 等比例调整图标、卡片与字号大小（28px–76px，持久化 `grid_icon_size`），并在设置 → 项目同步提供滑块；收紧卡片内边距与固定列宽网格间距，避免 `1fr` 拉伸导致图标间隔过宽。
  - 修正快速搜索关闭行为：按 X、Esc 或再次按 `Alt+Space` 后直接隐藏搜索窗，不再回弹完整窗口；`Alt+Shift+Space`、标题栏切回按钮和托盘可打开完整窗口，确保两窗口互斥。
- **构建与测试结果**：
  - `npm run build`（`vue-tsc --noEmit && vite build`）：通过。
  - `cargo fmt --manifest-path src-tauri/Cargo.toml --check`：通过。
  - Build Tools 14.44.35207 + Windows SDK 10.0.26100.0 环境下 `cargo test --manifest-path src-tauri/Cargo.toml`：6/6 通过（快捷键匹配、旧库迁移、重开持久化、无损移除保原件、拖拽导入含 `.lnk`/`.url`/去重、Windows 原生图标提取）。
  - 免安装版 `npm run desktop`（`tauri build --no-bundle`）：通过，产物为 `src-tauri/target/release/shineky.exe`（11,849,728 字节，2026-12-14 01:09:52），实机运行正常。
- **数据与仓库边界**：
  - 未修改 `ShineKy.html`、`docs/`，未删除任何用户文件或数据库记录。当前 `%LOCALAPPDATA%\ShineKy\shineky.db` 保留 9 条记录（含验收测试项），Everything、网络搜索与命令行执行保持诚实空态。
  - Git 仍未执行首次提交；待用户确认：① 是否执行无损移除实机确认并清理测试项（id 4–9 及临时目录）；② `.preview-deps/` 与 `.workbuddy/memory/` 是否纳入首次提交。

## 2026-12-14 设置页全量实现与收尾验证

- **设置 10 页全部落地，无“下一阶段”占位**：
  - 常规：开机启动（写 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`，实测开/关注册表值正确）、启动时隐藏主窗口（实测重启后隐藏、Alt+Shift+Space 可唤起）、可录制主窗口快捷键、双击 Ctrl / 双击 Alt 切换主窗口（底层 `WH_KEYBOARD_LL` 钩子实现）。
  - 分类：新建 / 重命名 / 删除分类（删除时项目归回“常用收藏”，实测新建「验收分类」即时同步侧栏、删除后数据无损）、记住上次分类。
  - 项目：打开后隐藏主窗口、无效项目立即检查（实测返回“所有本地启动项均存在且有效”）、工具栏齿轮直达项目设置。
  - 网络搜索：预置 Google / 必应 / 百度 / GitHub，支持前缀触发（如 `bd 关键词`）、增删与默认源；快速搜索“网络”选项卡从空态改为真实候选。实测 `bd 闪启` 回车在 Edge 打开“闪启_百度搜索”。
  - 网络：系统 / 直连 / 手动代理配置，实测连接测试如实返回“连接代理失败：由于目标计算机积极拒绝”（本机 7890 无监听），已恢复系统代理。
  - 浏览器：自动检测 Edge / Chrome，可选定或自定义浏览器打开网址。修复 URL 参数未生效问题（改用 `--new-window`，Firefox 除外），实测选定 Chrome 后双击网址项打开“Example Domain - Google Chrome”。测试后已恢复系统默认。
  - 环境变量：自定义 `%变量名%` 管理，项目路径原样入库、仅在启动/图标/校验时展开。修复了展开路径被写入数据库的问题（新增 `add_with_resolved_target` / `update_with_resolved_target`）。实测 `%WORK%\拖入测试文档.txt` 入库为原样、图标正确提取、双击经变量展开由 Notepad 打开。
  - 备份：显示真实数据目录并可打开；导出 JSON 备份（实测含 9 项与全部设置）；导入恢复自动先写安全快照再合并去重。实测导入同名备份提示“导入 0 项（跳过 9 项）”，并生成 `%LOCALAPPDATA%\ShineKy\backups\pre-restore-*.json`。
- **主界面同步增强**：
  - 项目右键菜单（打开 / 打开所在位置 / 复制路径或网址 / 编辑项目 / 移除启动记录），编辑弹窗正确预填；顶部搜索框 `Tab` 聚焦；“最近使用”按启动时间倒序；底栏快捷键徽章同步自定义值。
  - 无损移除端到端实测通过：确认框文案明确“原文件不会被删除”，删除测试项后 SQLite 记录消失、原文件哈希不变。
- **构建与测试**：
  - `npm run build` 通过；`cargo fmt --check` 通过；`cargo test` 9/9 通过（新增分类重命名、备份导出恢复、环境变量展开测试）。
  - 免安装版 `npm run desktop` 通过，产物 `src-tauri/target/release/shineky.exe`（12,007,424 字节）。
  - 编译告警：`store::update` 方法在桌面路径未被调用（保留给浏览器演示与后续调用），无错误。
- **遗留**：
  - Everything 本地索引与命令行执行仍未接入，保持诚实空态。
  - 双击 Ctrl / Alt 切换已实机验证：双击窗口从 380ms 放宽到 500ms（自动化按键含系统调度延迟时 420ms 会超出原窗口），实测双击 Alt 完成“显示 → 隐藏 → 再显示”三态切换。此前 pyautogui 注入未触发是因按键间隔超窗，非钩子失效。
  - Everything 接入前置调查：本机已安装 Everything 1.4.1.1032（`C:\Program Files\Everything\Everything.exe`），其命令行仅支持打开搜索窗口，不返回结果；在 ShineKy 内嵌查询需要官方 `ES.exe` 命令行客户端（本机未安装）或 Everything SDK IPC。接入前需确认安装与授权边界，当前继续保持空态。
- **Git 首次提交（已完成）**：
  - 用户确认 `.preview-deps/` 与 `.workbuddy/memory/` 纳入提交范围。
  - 提交 `4e44af1`（`feat: ShineKy Windows 快速启动器首次提交`），35 个文件、15,753 行插入，工作区干净。
  - 已排除：`.workbuddy/db-backups/`（含用户路径的本机库备份）、`docs/_rea_work/`（Ghidra/REA 中间产物）、`node_modules/`、`dist/`、`src-tauri/target/`。密钥类文件扫描无命中。
  - 远程仓库已创建并推送至 `https://github.com/WendellDai-TECH/ShineKy`（公开仓库，已配置简介、10 个主题标签、Windows CI 工作流 `.github/workflows/ci.yml` 及双语 `README.md` / `README.zh-CN.md`、`LICENSE`、`CHANGELOG.md`、`CONTRIBUTING.md`、`SECURITY.md`，`origin` URL 不保存令牌）。

## 2026-12-14 第二轮功能增强与 Rolan 数据转换

- **Everything 本地文件搜索（零外部依赖 IPC 接入）**：
  - 新增 `src-tauri/src/everything.rs`，按 voidtools 官方 `everything_ipc.h` 协议通过 `EVERYTHING_TASKBAR_NOTIFICATION`（含 1.5a 兼容）发送 `EVERYTHING_IPC_COPYDATAQUERYW (2)` 的 `WM_COPYDATA` 查询，并用 `HWND_MESSAGE` 窗口接收回传的 `EVERYTHING_IPC_LISTW` 数据。
  - 修复 `WM_COPYDATA` 同步发送消息不会自动唤醒 `GetMessageW` 导致等待 2 秒超时的问题，在收到回复后立即 `PostMessageW(hwnd, WM_APP, 0, 0)` 唤醒；新增 `search_everything` 与 `open_local_path` 命令。
  - 前端快速搜索「Everything」选项卡支持 `/all`、`/f`、`/fo` 过滤、防抖查询、结果计数、回车或点击直接打开、右键定位所在目录、F3 展开至最多 100 项，未运行 Everything 时显示诚实提示。
  - 实测本机 Everything 1.4.1.1032 服务实时 IPC 查询 `ShineKy.html` 耗时约 110ms，返回真实路径 `E:\Workspace\WorkPlatform\OtherProject\ShineKy\ShineKy.html`。
- **命令行执行（独立可见终端窗口）**：
  - 新增 `run_terminal_command` 命令，通过 `CREATE_NEW_CONSOLE` 打开可见的 `cmd.exe`（使用 `CommandExt::raw_arg` 保留原始命令引号与管道）或 `powershell.exe` 窗口，支持切换“执行后保留窗口 / 自动关闭”，不静默后台执行。
  - 快速搜索「命令行」选项卡支持输入命令回车执行、CMD / PowerShell 切换及最近命令历史（持久化到 `terminal_history`）。
- **托盘设置入口与快速搜索底部栏固定**：
  - 系统托盘右键菜单新增「设置」项（`打开闪启` / `设置` / `退出`），点击后恢复主窗口并直接进入设置页（`tray-open-settings`）。
  - 修复 `.quick-content` 缺少 `flex: 1; min-height: 0` 导致底部操作说明与设置栏随结果条数上下浮动的问题，现已固定贴底（CUA 截图已确认）。
- **启动项移除、拖拽归类、分类与项目排序及快捷键显隐切换**：
  - 右键菜单「移除启动记录」更名为「移除启动项」，并用应用内确认弹窗替代 `window.confirm()`（同时替换删除分类的 `window.confirm()`），避免无边框透明 WebView2 中原生确认框被拦截，移除时仍严格保留本机原文件。
  - 采用指针事件实现主界面拖拽交互（避免与 Tauri `dragDropEnabled: true` 外部文件拖入冲突）：
    - 启动项拖到左侧分类栏可直接移动所属分类；
    - 启动项在当前分类面板内拖动到其他项目上可调整顺序，SQLite `item` 表自动迁移新增 `sort_order` 列并新增 `reorder_items` 持久化；
    - 左侧分类栏长按（260ms）分类后拖动可调整分类顺序；设置 → 分类面板直接按住分类行拖动也可调整顺序，自动持久化 `categories`。
  - 平铺图标滚轮缩放收紧为仅在鼠标悬停分类项目面板并按住 `Ctrl + 滚轮` 时生效，普通滚轮保持面板正常滚动。
  - 全局快捷键钩子改为在 `WH_KEYBOARD_LL` 中通过 `run_on_main_thread` 异步派发并修正 `PRESSED_SHORTCUT_KEY` 释放条件，新增 `QUICK_SEARCH_SOURCE` 状态与 `toggle_quick_source`，统一 `Alt+Space`、`Alt+Shift+Space`、双击 Ctrl/Alt 以及 `Alt+1~4` 四个选项卡快捷键的“按一次显示、再按一次隐藏”行为（实机验证三组快捷键均通过）。
- **Rolan 数据分析与备份转换**：
  - 解析确认 `D:\Softstore\Rolan\Data`（4,565B）与 `Settings`（546B）为标准 raw Deflate（`wbits=-15`）压缩的 UTF-8 JSON（共 10 个分组、134 条原始条目）。
  - 已生成符合 ShineKy `BackupPayload` 格式的备份文件 `.workbuddy/db-backups/rolan-to-shineky-backup.json`（已被 `.gitignore` 排除出 Git），包含 117 条去重且本机存在的有效启动项（114 个文件、2 个文件夹、1 个由 Edge PWA 转换的网址 `https://regex101.com/`）及保留现有顺序并合并 `系统工具`、`其它工具` 的 11 个分类；跳过了 12 条 Rolan 内部重复路径和 5 条本机已失效路径，并在临时数据库副本上验证合并导入无报错。
- **构建与测试结果**：
  - `npm run build`（`vue-tsc --noEmit && vite build`）：通过。
  - `cargo fmt --manifest-path src-tauri/Cargo.toml --check`：通过。
  - `cargo test --manifest-path src-tauri/Cargo.toml`：26/26 通过（新增 SemVer 版本比较、纯 Rust FIPS 180-4 SHA-256 向量校验、`SHA256SUMS.txt` 与 Releases JSON 解析、GitHub 官方域名下载白名单校验）。
  - 免安装版 `npm run desktop`（`tauri build --no-bundle`）：通过，产物 `src-tauri/target/release/shineky.exe` 已重启运行。
- **项目图标自由选择与网站标题/Favicon 抓取**：
  - `store.rs` 为 `item` 表自动迁移新增 `custom_icon` 列，备份导出/恢复同步兼容旧数据并保留用户自选图标。
  - `icon.rs` 新增 `list_icon_candidates`、`load_custom_icon_file` 与基于 Windows 原生 `WinHTTP` 的 `fetch_website_meta`：
    - 文件类项目：提取 `.exe`/`.dll`/`.ico` 内嵌多图标，解析 `.lnk` 目标可执行文件与图标源，提取文档关联默认打开应用的全部内嵌图标，并支持自选本地图片或图标文件（PNG/JPG/WEBP/SVG/GIF/ICO/EXE/DLL）。
    - 文件夹类项目：扫描目录内可执行文件/图标并加载 `shell32.dll` 精选系统自带图标，同样支持恢复默认或自选本地图标文件。
    - 网站类项目：一键抓取网页 `<title>`（含 UTF-8/GB18030 解码与 HTML 实体还原）与网站 Favicon，内置自定义颜色与 1–4 字首字母/汉字/词组矢量文字图标生成器，并支持切换软件默认图标或自选本地图片。
    - **离线内置 Lobe Icons 图标库（方案 1）**：引入 `@lobehub/icons-static-svg`（MIT 协议）并整理生成 `src/assets/lobe-icons.json`（360 个品牌图标，含 237 个彩色版与 123 个单色版，按需动态懒加载，gzip 约 276 KB，零首屏开销）。在添加/编辑项目弹窗的图标选择区新增「Lobe 图标库」面板，支持英文品牌名与常用中文别名实时检索及「自动卡片 / 深底白标 / 透明纯标」三种渲染风格，点选即编码保存为本地 `custom_icon`，同时在「关于 → 第三方开源组件」补充 MIT 声明。
- **完整右键菜单、响应式顶部标题栏、关于与快捷键说明弹窗**：
  - 新增 `src-tauri/src/shell_actions.rs`，为项目右键菜单补全：以管理员身份运行(A)、打开方式(W)、打开文件所在位置(F)、原生 Windows 资源管理器菜单(X)（`IShellFolder` + `IContextMenu`）、复制完整路径(C)、创建桌面快捷方式(S)、新建项目(N)、按名称排序(R)、编辑项目信息(E)、更换图标与删除，并支持菜单展开时按字母键触发。
  - 顶部标题栏实现基于窗口宽度的响应式收纳：`<=980px` 时将「设置」「快捷键说明」「关于」统一收纳在 `...` 更多菜单中；窗口拉宽超过 `980px`、`1080px`、`1180px` 时依次移出到顶部直接以仅图标按钮显示，全展开时「关于」位于关闭按钮左侧。
  - 新增「关于 ShineKy 闪启」弹窗（版权归属 **Wendell Dai**，包含版本、诊断信息复制、数据隐私声明、软件版权与免责协议、第三方开源组件列表与退出入口）及「快捷键说明」弹窗（动态读取当前自定义热键、来源直达及折叠操作说明）。
    - **本地自选图标库目录**：在「设置 → 项目 → 本地图标库目录」与项目图标选择器「本地图标库」面板支持添加多个本机图标文件夹（持久化至 SQLite `settings.local_icon_dirs`，只读不修改不删除原文件）。Rust 侧（`scan_local_icon_dirs` / `load_local_icon_data`）支持最多 6 层递归扫描（自动跳过 `.git`、`node_modules` 等目录，支持 PNG/WEBP/SVG/ICO/JPG/GIF）、内存索引缓存、多关键词与目录分组过滤、48 项按需分页预览，以及大尺寸 PNG（如 512–1024px 的 3D 图标，最高 12MB）自动盒滤波缩图至 96px/128px；同时升级「自选图标/图片…」单个大 PNG 的自动缩图，前端对超体积 WEBP/JPG 在保存前经 `<canvas>` 压至 128px 以保持 `shineky.db` 轻量。
    - **第三方图标集授权核查**：已核查 `gaodeng/CraftEcho-Icons`（仅外壳代码开源，图标素材不授权二次分发/商用）与 `thiings.co`（免费版仅限个人非商逐个下载且须署名、禁止全库抓取与再分发；付费版亦禁止作为独立图标素材包再分发），均不内置打包进 ShineKy；用户下载到本机的个人图标可直接挂入「本地图标库目录」检索选用。
    - **离线全量内置 WithIcons 图标库（v0.7.2，MIT）**：通过 `scripts/build-withicons-pack.mjs` 从官方 MIT 包（`@withicons/core`、`@withicons/core-plus`、`@withicons/soft3d`、`@withicons/holiday` v0.7.2）提取全部 **1,200 图标 × 34 种风格 = 40,800 个独立 SVG**，按风格以 Brotli-11 压缩至 `src-tauri/assets/withicons/*.json.br`（原始 146.14 MB 压至 22.81 MB，元数据 `meta.json.br` 仅 58 KB）。Rust 侧新增 `src-tauri/src/withicons.rs`（`withicons_meta`、`query_withicons`），按需解压当前选中风格并限制最多缓存 4 个风格控制内存，零首屏与零 Vite 构建开销。前端图标选择器新增「WithIcons 库」面板，支持常用风格快捷切换、34 风格分组下拉、33 个中英文分类筛选、中英文关键词检索、单色风格「自动卡片 / 深底白标 / 透明纯标」切换及 48 项分页加载，并在「关于 → 第三方开源组件」补充 `with icons (MIT)` 与 `brotli-decompressor` 声明。
  - 仓库、全部自研源码文件（SPDX `GPL-3.0-only` 文件头）、清单文件（`package.json` / `Cargo.toml` / `tauri.conf.json`）及客户端「关于」弹窗已统一切换为 **GNU GPL-3.0** 开源协议（© 2026 Wendell Dai）；同步修复 `icon::tests::lists_multi_icons_for_file_and_system_icons_for_folder` 在 Windows Server CI 环境上的目录扫描确定性问题。
  - 首个免安装版 Release `v0.1.0` 已发布并更新于 `https://github.com/WendellDai-TECH/ShineKy/releases/tag/v0.1.0`，附带新版含 GPL-3.0 声明的 `ShineKy-v0.1.0-windows-x64-portable.zip`、`ShineKy-v0.1.0-windows-x64.exe` 与 `SHA256SUMS.txt`；另增手动触发工作流 `.github/workflows/release.yml` 供后续版本在云端打包。
  - 已按用户要求执行 `git rm --cached` 将 `.workbuddy/` 与 `docs/` 移出 Git 版本库并写入 `.gitignore`（本机原文件完整保留）；同步新增双语交互官网 `site/index.html` 与 GitHub Pages 自动部署工作流 `.github/workflows/pages.yml`（目标地址 `https://wendelldai-tech.github.io/ShineKy/`）。
  - **在线更新与更新说明**：新增 `src-tauri/src/updater.rs`（`check_for_updates` / `download_and_apply_update`），通过 Windows 原生 `WinHTTP`（自动遵循 ShineKy 网络代理设置与系统代理）拉取 `WendellDai-TECH/ShineKy` GitHub Releases 列表与更新说明；免安装自更新采用流式下载 + 实时进度事件 + PE 头与纯 Rust SHA-256 完整性校验 + 隐藏替换脚本（失败回滚 `.bak`），绝不触碰 `%LOCALAPPDATA%\ShineKy\shineky.db`。前端在「设置 → 常规」「关于」「主窗底栏徽章」及专用「版本更新与更新说明」弹窗提供开关、历史版本切换与无 `v-html` 的结构化 Markdown 更新说明展示。
  - **Gitee 国内镜像与双源自动更新**：已在 Gitee 账号 `SmartVision` 下创建公开仓库 `https://gitee.com/SmartVision/ShineKy`（`gitee` 远程地址不保存令牌），同步推送 `main`、`v0.1.0` 标签及 `v0.1.0` Release 全部 3 个附件（已验证匿名 API 与附件下载均返回 `HTTP 200`）；新增 `.github/workflows/sync-gitee.yml`（在 GitHub Secrets 配置 `GITEE_TOKEN` 后自动镜像推送），并在 `updater.rs` 与设置/更新弹窗支持「自动择优 / Gitee 镜像 / GitHub 官方」三模式（自动模式并发探测双源，优先高版本、同版本取响应更快者并支持单源故障自动回退）。
  - **GitHub 匿名限流 403 回退与来源文案精简**：经排查，代码库与客户端均不含任何用户令牌或 API Key，选择 GitHub 出现 403 是由于本机代理共享出口 IP 触发 `api.github.com` 匿名每小时 60 次配额上限。已在 `src-tauri/src/updater.rs` 为 GitHub 更新检查接入无密钥公开页回退（`api.github.com` 失败或 403 时自动改拉 `github.com/.../releases.atom` 与 `releases/expanded_assets/<tag>` 并转换为结构化更新说明与附件列表），同时将前后端及官网文案中的「Gitee 国内镜像」「Gitee 镜像」「GitHub 官方」统一精简为 `Gitee` 与 `GitHub`；`npm run build`、`cargo fmt --check`、`cargo test`（28/28）及 `npm run desktop` 全通过。
  - **Cloudflare Pages 官网部署**：已在 Cloudflare 创建 Pages 项目 `shineky` 并部署 `site/` 静态官网，线上地址 `https://shineky.pages.dev/`（通过代理实测 `index.html` 与 `logo.png` 均返回 `HTTP 200 OK`；本机国内直连 `*.pages.dev:443` 超时，如需免代理稳定直连可绑定个人自定义域名）；`.github/workflows/pages.yml` 新增条件化 `deploy-cloudflare` 作业（在 GitHub Secrets 配置 `CLOUDFLARE_API_TOKEN` 与 `CLOUDFLARE_ACCOUNT_ID` 后自动随 `site/**` 变更同步部署，代码库不保存任何明文令牌）。
  - **官网双仓库与双下载通道调整**：按用户确认方案更新 `site/index.html`，顶部导航栏并列 `GitHub` 与 `Gitee`，首屏下载区新增 `Gitee / GitHub` 下载通道切换（默认 `Gitee`，切换时联动更新压缩包、单文件 EXE 与源码链接），底部下载区并列「前往 Gitee Releases」与「前往 GitHub Releases」，页面脚本并发拉取 Gitee 与 GitHub 公开 Release 接口互为补充，同步推送双仓并重新部署 Cloudflare Pages。
  - **软件与官网 7 语言国际化（zh / en / ja / ko / de / es / fr）**：
    - **架构**：新增 `src/i18n/`（`index.ts` 运行时 + `types.ts` 语言代码 + `locales/{zh,en,ja,ko,de,es,fr}.ts`），以中文为源语言与最终回退，`t` 为 Vue 响应式计算属性，缺失键自动回退中文再回退键名；`formatMessage` 支持 `{name}` 插值；新增语言只需在 `types.ts` 加代码、建 `locales/<code>.ts` 并在 `index.ts` 注册，`MessageTable` 类型在编译期强制所有语言键完整（当前 515 键，7 语言零缺失）。JS bundle 由 238 KB 增至 423 KB（gzip 127 KB）。
    - **语言选择策略**：SQLite `settings.ui_language` 持久化，取值 `system`（默认，跟随系统）或任一语言代码；`syncSettings` 读取后 `setUiLanguage`，未设置或 `system` 时经 `detectSystemLanguage()`（`navigator.language`）自动匹配，未识别语言回退英语；用户手动选择后始终使用所选语言。设置 → 常规顶部新增「语言 / Language」下拉（含「跟随系统」），切换即时生效。
    - **用户数据边界**：项目名称、路径、用户自建分类、搜索引擎名称、环境变量等一律原样显示不翻译；内置 6 个默认分类与「最近使用」在存储层保留中文稳定 ID，仅显示层经 `translateCategory()` 本地化；皮肤名同理保留中文存储值，显示用 `skinLabel()`。
    - **覆盖范围**：`App.vue` 模板与脚本中全部面向用户的标签、占位符、title、toast、确认弹窗、右键菜单、关于/快捷键/更新弹窗文案均已接入 `t`；`setQuickType` 改为接受本地化标签；`settingsPages` 改为计算属性；`shortcutActionLabel`、`kindLabel` 辅助函数处理快捷键动作与项目类型；`langSeparator()` 按语言选择「，」或「, 」。
    - **Rust 托盘**：`main.rs` 新增 `TrayLabels`、`tray_labels()`（7 语言）与 `sys_locale()`（`GetUserDefaultLocaleName`），托盘 ID 固定为 `main-tray`，`settings_set` 监听 `ui_language` 变化后 `rebuild_tray_menu()` 即时更新菜单与 tooltip。
    - **长文本布局**：`style.css` 追加 i18n 自适应规则——`.setting-row` 允许换行、`.mode-row` 换行、`.settings-nav button` 高度自适应、`.shortcut-button/.switch-button` 取消 `min-width:96px` 改为 `min-width:0`、按钮 `white-space:normal`、`.context-menu` 限宽 360px、`.quick-tabs` 换行、`.category/.skin-option/.about-card/.confirm-copy` 启用 `overflow-wrap:anywhere`，并在 `<=720px` 下让标签独占一行、语言下拉占满宽度。
    - **官网**：`site/index.html` 语言切换由中英按钮改为 7 语言下拉框 `#langSelect`，`detectSiteLang()` 优先读取 `localStorage("shineky.site.lang")`，否则按 `navigator.language` 自动匹配，未识别回退英语；新增 ja / ko / de / es / fr 五套完整字典（各 76 键，与 zh/en 完全对齐），`cta_zip` / `cta_source` / `hero_meta` 改为 `{tag}` / `{source}` 占位模板，`applyDownloadChannel` 按当前语言填充；补充 `.lang-select` 样式与卡片/表格/下载面板的 `overflow-wrap` 规则。
    - **验证**：`npx vue-tsc --noEmit` 通过；`npm run build` 通过；`cargo fmt --check` 通过；`cargo test` 28/28 通过；`npm run desktop` 免安装版构建通过并已重启运行。
    - **修复**：用户实测发现切换英文后主窗口底栏主题名仍显示中文，原因是底栏直接渲染存储值 `skin` 而设置页使用了 `skinLabel()`；已统一改为 `skinLabel(skin)`（存储层仍保留中文稳定 ID，仅显示层本地化），重建免安装版并重启验证。
  - **v0.1.1 版本发布**：版本号统一升级至 `0.1.1`（`package.json` / `Cargo.toml` / `tauri.conf.json` / `Cargo.lock`）；客户端内版本显示改为构建时从 `package.json` 读取（`APP_VERSION`），`about_portable` 与 `diag_app` 改为 `{version}` 占位模板，7 个语言文件不再硬编码版本号；`CHANGELOG.md` 新增 0.1.1 中英双语条目（7 语言、跟随系统、用户数据不翻译、托盘本地化、长文本布局、多语言官网、双下载通道、Cloudflare Pages、GitHub 403 回退、底栏主题名修复等）；官网版本引用全部更新为 v0.1.1，指标卡新增「7 内置界面语言」与「28 Rust 测试」，第 9 张功能卡改为 7 语言介绍并把 GPL 信息并入数据安全卡（7 语言字典各 77 键对齐）；双语 README 补充 7 语言说明。
  - **对话框跳转与文件夹面板（原型功能补全）**：用户指出原型 `ShineKy.html` 中已有「对话框跳转」「对话框面板」两个功能但 Tauri 客户端从未实现，本轮按原型设计完整补全。
    - **Rust 侧**（新增 `src-tauri/src/dialog_jump.rs`）：`capture_foreground` 在面板显示前捕获目标 HWND；`visible_children` 经 `EnumChildWindows` 枚举 Edit/ComboBox/ComboBoxEx32/Button/SysTreeView32 等控件；`detect_strategy` 作为**纯函数**（接收 root_class + 控件列表，可单测）判定 5 类对话框——`#32770`+解压按钮→archive、`#32770`+目录树无 Edit→classic、ComboBox+Edit→standard、仅 Edit→custom、否则 unknown；`jump` 按策略执行并严格保留原型安全边界：standard 先写文件名框→回读验证→失败回退地址栏并保留原文件名、classic 只定位树节点不代按确定、archive 只填路径不触发解压、custom 仅对已识别 Edit 输入、elevated 窗口明确拒绝并提示 UAC 授权（绝不静默提权）；`is_elevated_window` 用只读 `WM_GETTEXTLENGTH` 探测；`monitor_work_area` 经 `MonitorFromPoint` 支持多显示器负坐标。
    - **Tauri 集成**：新增 `dialog_panel` 窗口（560×300、置顶、跳过任务栏）；`open_dialog_panel` 在 hook 触发时捕获前台→停靠到目标对话框下方（多屏 clamp）→`AttachThreadInput` 绕过 Windows 前台锁定使面板合法获得焦点；`Ctrl+G`（跳转模式）/ `Ctrl+Shift+G`（面板模式）两个全局快捷键加入 `ShortcutBindings` 与 `matched_shortcut`，可自定义；面板激活时 `Esc` 由全局 hook 处理，关闭面板并 `SetForegroundWindow` 回焦原对话框；命令 `get_dialog_info` / `jump_dialog_to_folder` / `refocus_dialog_window` / `close_dialog_panel` / `open_dialog_panel_preview`。
    - **前端**：`ShortcutAction` 扩展 `dialogJump` / `dialogPanel`；设置页从 10 个增至 **12 个**，完整还原原型全部配置项——跳转热键、5 类对话框开关、管理员辅助进程与权限说明、5 种策略说明、面板启用、随对话框显示、搜索范围、快捷跳转、面板行数、面板宽度、最近文件夹数量、收藏夹含子文件夹、自动跳转到打开文件所在目录、打开时自动跳转、收藏夹管理、默认目录、交互演示；`dialog_panel` 窗口独立渲染文件夹跳转面板（标题+识别徽章+路径搜索+收藏/最近列表+Enter 跳转/Esc 返回+右键移除收藏）；`dialog_jump` / `dialog_favorites` / `dialog_recent` 三个 SQLite 设置键持久化；i18n 新增 64 键 × 7 语言（总 579 键，编译期校验零缺失）。
    - **实机验证（真实 Win32 对话框）**：`Win+R` 打开「运行」对话框（`#32770`）→ `Ctrl+Shift+G` → 诊断确认 `strategy: "standard"`、`class_name: "#32770"`、控件树含 ComboBox+Edit+Button(确定/取消/浏览)、`elevated: false`；面板 `RECT=(8,851)-(568,1151)`（560×300，正确停靠在对话框下方）；200ms 间隔采样 10 次面板持续 `VISIBLE=True`，焦点正确回到目标对话框（`FG=#32770`）。
    - **已确认的真实限制**：Windows 11 的资源管理器（`CabinetWClass`）与新版记事本使用 XAML/WinUI 自绘界面，`EnumChildWindows` 与 UI Automation 均枚举不到 Edit 控件，因此 `detect_strategy` 返回 `unknown`，面板会诚实显示「未识别」并停止，不做猜测性输入——这符合原型「依据真实 HWND、窗口类型、控件树和成功回读选择，不凭外观猜测」的安全边界。传统 Win32 对话框（`#32770`：运行、另存为、打开、7-Zip 等）可正常识别与跳转。
    - **官网**：数字块从 6 个补齐到 **10 个**（新增 3 种布局、5 种可跳转对话框类型、12 个设置分区，测试数更新为 32）；演示工具栏新增「对话框跳转 (Ctrl+G)」「文件夹面板 (Ctrl+Shift+G)」两个视图，`setDemoMode` 统一管理 4 个视图切换；新增对话框目标模拟（标题栏/打开输入框/确定取消浏览按钮/光标闪烁动画）+ 识别策略徽章 + 文件夹面板模拟（搜索框/收藏列表/Enter/Esc/右键提示）；7 语言字典各 92 键，`data-i18n` 引用的 92 键零缺失。
    - **验证**：`cargo fmt --check` 通过；`cargo test` **32/32**（新增 standard/classic 控件树分类、路径校验、`Ctrl+Shift+S` 不匹配 `Ctrl+Shift+G` 防冲突共 4 项）；`npx vue-tsc --noEmit` 通过；`npm run build` 通过；`npm run desktop` 免安装版构建通过并已启动运行。
  - **参考 ALTRun 源码修复文件夹面板显示、切窗隐藏、拖动跟手与资源管理器自动跳转（2026-12-14，待用户确认后再提交/发版）**：
    - **根因排查**：
      1. `src-tauri/capabilities/default.json` 遗漏 `"dialog_panel"` 窗口白名单，导致该窗口内 `listen()` 因 Tauri 2 ACL 拒绝执行，界面停留在透明空态。
      2. 缺少 ALTRun `QuickSwitch.ahk` 同款后台事件监听（`SetWinEventHook`）与窗口生命周期同步，导致不会随「另存为」自动弹出、切窗隐藏不及时、拖动时仅靠定时器重定位出现滞后。
      3. 此前未接入 Windows 原生 COM（`IShellWindows` / `IShellBrowser` / `ShellTabWindowClass`）读取资源管理器当前活动标签页路径，也未跟踪前台切窗来源与 `OwnerPassMs`（500ms）宿主透传，导致从资源管理器切回「另存为」不会自动跳转。
      4. `get_dialog_info` / `jump_dialog_to_folder` 此前误查当前前台窗口（面板自身）而非已捕获的 `DIALOG_TARGET_HWND`，且标准对话框跳转未发 `CBN_EDITCHANGE`/`WM_COMMAND(IDOK)` 完成真实导航。
    - **核心实现**：
      - `src-tauri/capabilities/default.json`：补齐 `"dialog_panel"` 能力白名单。
      - `src-tauri/src/dialog_jump.rs` + `src-tauri/Cargo.toml`：引入已缓存的 `windows = "0.62"`，新增 `IShellWindows` + `IShellBrowser` + `ShellTabWindowClass` 活动标签页路径读取（`explorer_folder_for_window` / `list_open_explorer_folders` / `frontmost_explorer_folder`）、`DWMWA_EXTENDED_FRAME_BOUNDS` 可见边框对齐、多屏负坐标停靠计算、`dock_panel_no_activate`、`move_panel_fast`（`SWP_ASYNCWINDOWPOS | SWP_NOSIZE`）、`hide_panel_immediate`（`ShowWindow(SW_HIDE)`）；标准 `#32770` 对话框跳转升级为 `WM_SETTEXT` + 回读核验 + `CBN_EDITCHANGE`/`EN_CHANGE` + `WM_COMMAND(IDOK)`（仅针对真实存在目录）并自动恢复原文件名。
      - `src-tauri/src/main.rs`：`start_dialog_watcher` 补齐 `TranslateMessage`/`DispatchMessageW` 派发 `SetWinEventHook`，切窗离开时同步调用 `ShowWindow(SW_HIDE)` 并在主线程显示前二次校验前台窗口；拖动开始（`EVENT_SYSTEM_MOVESIZESTART`）时仅向目标对话框 UI 线程挂载 `EVENT_OBJECT_LOCATIONCHANGE`，回调内直接以 `SWP_ASYNCWINDOWPOS` 实时跟手移动，拖动结束（`EVENT_SYSTEM_MOVESIZEEND`）立即卸载；跟踪从资源管理器切回对话框（含 500ms 宿主透传）实现自动跳转与打开时自动跳转；`Ctrl+G` 支持直接跳至最近资源管理器目录；`list_dialog_quick_folders` 置顶已打开的资源管理器目录；清理临时 `diag_log` 与 `DIALOG_PANEL_PENDING`。
      - `src/App.vue` / `src/bridge.ts` / `src/types.ts`：统一 camelCase 响应字段、常驻渲染面板壳体、自动弹出不抢对话框焦点、`autoJumpToCurrent` 默认开启、修复面板底部「打开设置」切回主窗口设置页 11，清理临时前端诊断日志。
    - **验证**：`npm run build`（`vue-tsc --noEmit && vite build`）通过；`cargo fmt --check` 通过；`cargo test` **35/35** 通过；`cargo build --release --features tauri/custom-protocol` 编译通过。**用户已实机确认全部正常**：记事本「另存为」自动停靠渲染、切到其他窗口面板即时隐藏、拖动对话框面板实时跟手、从资源管理器切回对话框自动跳转、点击面板目录跳转且保留原文件名。
  - **v0.1.2 版本发布**：版本号统一升级至 `0.1.2`（`package.json` / `Cargo.toml` / `Cargo.lock` / `tauri.conf.json`）；`CHANGELOG.md` 新增 0.1.2 双语条目（对话框跳转与文件夹面板、资源管理器自动跳转、拖动实时跟手与切窗隐藏、设置页与官网同步、Win32 回读修复）；官网版本引用全部更新为 v0.1.2，指标卡 Rust 测试数更新为 35。产物：`ShineKy-v0.1.2-windows-x64-portable.zip`（29,481,766 字节，SHA256 `0c4f2b72…f40d`）、`ShineKy-v0.1.2-windows-x64.exe`（37,640,704 字节，SHA256 `cae95c89…b7fc`）、`SHA256SUMS.txt`；PE 元数据 `FileVersion/ProductVersion=0.1.2`。
  - **主窗口 UI 动效升级（提交 `35c4ffa`）**：按 Lucian UX/UI #417 / #471 / #013 / #420 移植并映射到 5 套皮肤 × 深浅/磨砂主题——侧栏弹性滑块高亮与标签淡出收起、右侧圆形折叠钮；主窗口 `Ctrl`+`K` 拟物键帽搜索栏（键帽下压、脉冲提示、径向涟漪、一键清空）；新增 `src/components/SpringSwitch.vue` 替换设置页全部 20 处布尔开关（拉伸旋钮、拖动切换、×/✓ 描边）；卡片 #420 悬停动效叠加 240px / 15% 光标聚光灯，经 CSS Mask 仅点亮光圈内卡片边框，5 皮肤 × 深浅模式独立配色（`--spot-glow` / `--spot-border-core` / `--spot-border-mid`）；分类切换 700ms SVG 墨水扩散转场（`feTurbulence` + `feDisplacementMap scale=20`）；「添加项目」液态玻璃按钮（磨砂半透明、液面高光、鼠标跟随折射、按压回弹）。全部动画支持 `prefers-reduced-motion` 降级。
  - **主窗口关闭按钮修复（同提交 `35c4ffa`）**：根因为 Tauri `window.hide()` 在透明 WebView2 窗口上返回 `Ok(())` 但窗口实际仍可见；新增 `hide_main_window` 命令在 `hide()` 后追加 Win32 `ShowWindow(SW_HIDE)` 强制隐藏，`moveWindow` 增加交互控件判定避免 `startDragging()` 模态拖拽吞掉 click，`.titlebar` 提升至 `z-index:10` 位于新侧栏层之上，并修复浏览器预览下 `getCurrentWindow()` 抛错导致无法挂载的问题。实机验证 `BEFORE vis=True → AFTER_CLOSE vis=False → RESTORED vis=True`。
  - **按分类独立设置排列与图标大小（提交 `ddf2ad7`）**：在「设置 → 项目」顶部新增「按分类独立设置」开关（7 语言文案）。关闭时沿用原全局 `layout` / `grid_icon_size`；开启后以 `category_layouts` / `category_icon_sizes` 两个 JSON 映射按分类名存储排列方式与图标尺寸，切换分类时自动套用；未单独配置过的分类继承当前视图，关闭开关时把当前视图写回全局键并保留分类数据。同步修复浏览器预览 `settingsSet` 并发写入互相覆盖的问题（改为串行写链）。验证：开关开启后「常用收藏」设为列表 + 60px 持久化成功，切回后独立恢复；关闭后所有分类统一为全局平铺。
  - **封面图片与分类独立界面配置（提交 `6814afe`）**：
    - **封面图片**：`item` 表新增 `cover_image` 列（自动迁移，备份导出/恢复兼容），校验为 `data:image/` 且不超过 2MB；新增 `pick_cover_image` 命令（png/jpg/jpeg/webp/gif）与编辑弹窗「封面图片」选择区（预览/移除）。封面布局下自定义图片铺满卡片并叠加柔和渐变遮罩，应用图标直接悬浮于玻璃表面（去掉底板）。
    - **封面无图回退**：可选「经典渐变」或「液态玻璃」。液态玻璃按项目 ID 生成确定性随机色相，使用 `rgba(255,255,255,0.18)` + `backdrop-filter: blur(16px) saturate(180%)`、1px 半透明白色描边与内阴影高光、`feDisplacementMap scale=12` 的 12px 折射边缘，以及滚动驱动的背景流动；经典渐变保持原观感并支持自定义主色。
    - **分类独立配置面板**：「设置 → 分类 → 配置」打开三页签面板，配置存于单一 `category_prefs` JSON 映射，未设置字段自动继承全局值。布局页签含排列方式、图标大小、卡片间距、列表行高、名称对齐、图标底板；封面页签含无图样式、渐变主色、圆角、显示路径、名称行数；行为页签含默认排序、打开方式、项目数量、空分类提示、启动后隐藏、双击间隔。提供「恢复继承」与实时 CSS 变量应用，并自动迁移旧的 `category_layouts` / `category_icon_sizes` / `category_cover_liquid` 键。
    - **修复**：未独立配置的分类此前会沿用上一个分类的布局，现改为回退到统一基准值。
    - **验证**：`npm run build`、`cargo fmt --check`、`cargo test` 35/35、`cargo build --release --features tauri/custom-protocol` 全通过；浏览器端到端验证分类配置写入、CSS 变量实时生效（间距 18px、图标底板隐藏）、恢复继承后回到全局 6px、其他分类配置不受影响；桌面端实机截图确认液态玻璃封面、图标悬浮、分类配置面板三页签（6/5/6 项）渲染正常。
  - **背景图三层架构与六种分类转场（提交 `82de634`）**：
    - **背景图**：新增全局背景（`app_background`，设置 → 外观）、快速搜索独立背景（`quick_background`）与分类背景（`category_prefs.background`，分类配置 → 封面页签）。三者均以 `.app-background-layer` 绝对定位铺满，透明度绑定 `--win-alpha` 随窗口透明度同步变化；主窗口显示 `currentPrefs.background ?? appBackgroundImage`，分类激活时覆盖全局背景，切到无背景分类自动回落。
    - **分类转场**：`CategoryPrefs.transition` 支持 7 种模式，在「分类配置 → 行为」页签以 2 列按钮选择，名称按星象/神话对照表本地化（括号内意象说明作为 `title` 悬停提示）：静境承章 Calypso（无动画静切）、墨韵晕章 Nyx（`feDisplacementMap` 墨晕）、叶隙流晖 Eos（9 条错峰百叶）、叠境寻幽 Janus（`perspective` + `rotateX` 空间折进）、月轮舒明 Luna（从点击坐标扩散的圆形蒙版与光环）、碎漪融光 Naiad（噪波置换溶解）、素笺凝韵 Calliope（SVG 描边加粗铺满）。转场层 `.category-transition-layer` 按模式渲染，内容区加 `tr-c-<mode>` 类，`--tr-x`/`--tr-y` 由分类点击坐标注入；全部支持 `prefers-reduced-motion` 降级。
    - **验证**：`npm run build` 与 `cargo build --release` 通过；浏览器端到端确认 7 个转场按钮名称与悬停注释完全对应、切换后 `category_prefs.transition` 正确持久化；实测叶隙流晖触发后内容区带 `tr-c-blinds` 类、生成 9 条百叶、动画结束后层与类名完全清除无残留。
  - **产物**：`ShineKy-v0.1.1-windows-x64-portable.zip`（28.04 MB，SHA256 `ce0d59e1…4165`）、`ShineKy-v0.1.1-windows-x64.exe`（35.67 MB，SHA256 `9a2e7321…4286`）、`SHA256SUMS.txt`；PE 元数据 `FileVersion/ProductVersion=0.1.1`、`LegalCopyright=Copyright (C) 2026 Wendell Dai (GNU GPL-3.0)`；`cargo fmt --check`、`npm run build`、`cargo test` 28/28、`npm run desktop` 全通过，产物启动正常。

## 2026-12-15 全局文件预览与 v0.2.0 发布

- **全局快捷文件预览**：新增独立 `preview` 多窗口预览体系，可在「设置 → 快速搜索 → 文件预览」录制任意组合键或双击键（默认 `Space` × 2）；通过原生 Shell COM（`IShellWindows` + `IShellBrowser` + `IFolderView2::GetSelection`）读取资源管理器/桌面选中项，匹配 Win11 活动标签页。
- **渲染能力**：图片、文本/代码（highlight.js）、Markdown（markdown-it，禁 HTML）、PDF（WebView2 内置）、音频/视频、字体（FontFace）、Office（`@vue-office/docx/excel/pptx`，xlsx 公式、旧版 xls 转换）、CSV（类 Excel 网格、引号字段与分隔符识别、GB18030/UTF-16/UTF-8 编码探测）、压缩包（ZIP 原生解析；7Z/RAR/TAR 等只读调用本机 7-Zip 列目录）与文件夹。
- **窗口交互**：窗口按内容自然尺寸自适应（不小于记忆默认尺寸，不超过鼠标所在显示器工作区 92%）；图钉按钮固定并置顶，固定状态为当前窗口临时设置，固定窗口失焦保留；存在固定窗口时再预览其它文件新建窗口；固定窗口聚焦按 `Esc` 释放；失焦自动隐藏可配置（默认开）。
- **安全**：`preview-asset://` 按预览窗口隔离只读白名单，支持 Range、魔数 MIME、拒绝可执行/脚本扩展名与严格 CSP；多窗口事件改为 `emit_to(window_label)` 定向发送。
- **修复**：release CSP 阻止 `@vue-office/excel` 的 blob XHR 导致 xlsx 解析失败；UTF-8 中文被 4 字节探测误判 GBK；7-Zip 目录使用 `Attributes = D` 未识别；全局钩子改为独立消息线程 + 30 秒心跳重建。
- **发布**：版本号统一升级至 `0.2.0`（`package.json` / `package-lock.json` / `Cargo.toml` / `Cargo.lock` / `tauri.conf.json`）；更新 `CHANGELOG.md`、双语 `README`、`site/index.html`（v0.2.0 下载链接、57 项单测、11+ 预览类型指标、3 张预览特性卡、预览交互演示与 7 语言词典 102 键对齐）。
- **产物**：`ShineKy-v0.2.0-windows-x64-portable.zip`（31,024,005 字节 / 29.6 MB，SHA256 `320cb1c5…4d78`）、`ShineKy-v0.2.0-windows-x64.exe`（40,094,208 字节，SHA256 `2a7624de…f2f94`）、`SHA256SUMS.txt`；PE `FileVersion/ProductVersion=0.2.0`。
- **验证**：`cargo fmt --check`、`cargo test` 57/57、`npx vue-tsc --noEmit`、`npm run desktop` 与官网词典完整性校验通过。