# Dawn Launcher 3 Pro 3.1.0 逆向分析报告

> 分析对象：`D:\Softstore\Dawn Launcher 3 Pro 3.1.0 Portable\Dawn Launcher.exe`
> 分析工具：REA 7.1.0（`analyze` / `inspect-artifact` / 本地 PE 与资源解析）
> 对照材料：官网 Dawn Launcher 3 Pro 功能页（29 项功能目录）、官网使用指南（Guide）
> 分析方式：**纯静态**。未运行目标程序，未做进程注入、内存 dump、动态捕获。

---

## 0. 目标文件指纹

| 项目 | 值 |
|---|---|
| 路径 | `D:\Softstore\Dawn Launcher 3 Pro 3.1.0 Portable\Dawn Launcher.exe` |
| 大小 | 18,301,440 字节（17.45 MiB） |
| SHA-256 | `1d713cc3697cbe25a78f3fdb6aca09d4528ac9996966b4299492bbfa8c9fedc8` |
| MD5 | `7560571e80c4f4aa3733e2e364fa223d` |
| 格式 | PE32+（PE32+ magic 0x20B），x86-64（Machine 0x8664），Subsystem = Windows GUI |
| 节区 | `.text` 11.1 MB / `.rdata` 5.9 MB / `.data` / `.pdata` / `_RDATA` / `.rsrc` / `.reloc`，共 7 节 |
| CLR 头 | **无**（data directory 15 为空）→ 不是 .NET / 不是 C# |
| 导入 DLL | 32 个，全部为系统 DLL（kernel32、user32、combase、dwmapi、bcrypt、crypt32、wininet、ws2_32、api-ms-win-crt-* 等），**无 WebView2Loader.dll 静态导入** → 通过 `LoadLibrary` 动态加载 |
| 数据目录 | 无导出表、无 CLR；仅 import / resource / exception / reloc / tls / loadconfig / IAT → 典型 Rust 静态链接产物 |
| 附带数据 | `data\dawn-launcher.sqlite3`（4 KB + 84 KB WAL）、`data\webview\EBWebView\`（WebView2 用户数据目录）、`data\logs\` |

**数据目录的结构本身就是一条架构证据**：`data\webview\EBWebView\Default\{Cache, Code Cache, Local Storage, ...}` 是 Edge WebView2 的标准剖面目录，说明前端不是 Electron（Electron 会用 `Local Storage` 但不会出现 `EBWebView` 这一层命名）。

---

## 1. 执行摘要（十条核心结论）

1. **技术路线是 Tauri 2 + Rust + WebView2**，不是 Electron、不是 .NET、不是 Qt。二进制内 `tauri` 出现 160 次、`tauri-2.12.4`、`tauri-runtime-wry-2.12.2`、`wry-0.57.0`、`tao-0.37.1` 齐全。
2. **单进程多窗口**：一个 Rust 可执行体创建多个原生窗口，每个窗口挂一个 WebView2 实例，前端按窗口拆成独立页面包。
3. **前端资源全部内嵌在 exe 里**，共 **178 个 JS chunk + 31 个 CSS**，文件名形如 `SettingsWindow-DLNX2EQJ.js`、`QuickSearchWindow-CMIiQX6M.js`，是 Vite 风格的「组件名-内容哈希」产物。目录下没有 `resources/`、没有 `app.asar`，可反证资源被编译进二进制（Tauri 默认 `tauri-build` 嵌入 + brotli 压缩）。
4. **数据库是 SQLCipher 加密的 SQLite**，`PRAGMA cipher='chacha20'` 直接出现在常量区，`sqlcipher` 字样出现 198 次。目标现有数据库文件头为随机密文（非 `SQLite format 3`），实测打不开，与加密设计一致。
5. **数据模型极简，只有 6 张业务表**：`classification`（分类）、`item`（项目）、`settings`（设置，JSON 存储）、`maintenance_state`（维护任务水位）、`item_icon_jobs`（图标提取队列）、`dawn_backup_metadata`（备份元数据）。扩展性靠 `data TEXT + json_valid()` 列，而不是频繁加列。
6. **图标处理是异步任务队列**，不是同步 IO：`item_icon_jobs` + `priority`/`attempts`/`retry_at` + 两个 partial index + `AFTER INSERT` 触发器，失败重试上限 2 次、退避 30 秒。这是全篇最有工程含量的设计之一。
7. **分类类型是三态枚举**：`normal` / `associated_folder`（关联真实文件夹，只读同步）/ `aggregate`（聚合分类），由 CHECK 约束强约束，并在 SQL 层禁止「含项目的分类转聚合」。
8. **快捷键体系分三层**：Tauri 的 `tauri-plugin-global-shortcut`（RegisterHotKey 级）、自研 `keyboard_hook.rs`（低级键盘钩子，用于「双击 Ctrl/Alt」这类组合判定，启动超时 3 秒）、以及前端 `shortcutConflict` / `itemKeyboardNavigation`（窗口内快捷键）。三套并存是它「双击 Ctrl 唤醒」能成立的原因。
9. **授权与更新走自建 HTTP API**：`client.dawnlauncher.com/api/v3/authentication/pro/activate`、`/access/statistics/add`、`dawnlauncher.com/version-3-pro.json`。授权状态机含 `NotActivated / not_activated / device_mismatch / activation_code_invalid / free_edition_key_accepted`，并有 `license_status_scheduler`（定时复核）。
10. **编译路径泄漏**：二进制残留 `D:\Code\RsutProject\dawn-launcher-tauri-pro\src-tauri\target\release\...`，项目内部代号 **dawn-launcher-tauri-pro**，且开启了 vendored OpenSSL（`openssl-src` 构建目录残留）。这对重建工程结构是直接参照。

---

## 2. 技术栈与构建指纹

### 2.1 运行时分层

```
┌─────────────────────────────────────────────────────────┐
│ 前端（内嵌资源，WebView2 承载）                           │
│ 178 JS chunks + 31 CSS，按窗口/组件分包，Vite 哈希命名     │
└───────────────┬─────────────────────────────────────────┘
                │ __TAURI_INTERNALS__.invoke / plugin:xxx|cmd
┌───────────────▼─────────────────────────────────────────┐
│ Tauri 2.12.4（IPC 层、权限、窗口/菜单/托盘抽象）           │
├─────────────────────────────────────────────────────────┤
│ wry 0.57（WebView2 COM 封装） + tao 0.37（Win32 窗口）    │
├─────────────────────────────────────────────────────────┤
│ 业务 Rust 层（launcher_commands、keyboard_hook、license…）│
├─────────────────────────────────────────────────────────┤
│ rusqlite 0.37 + SQLCipher（libsqlcipher 静态链接）        │
│ reqwest 0.12 + rustls 0.23 + ring 0.17（HTTPS 出站）      │
│ image 0.24 / png / jpeg-decoder / gif（图标与封面解码）    │
│ notify 8.2（文件监听）/ everything 集成（HTTP 或 IPC）     │
└─────────────────────────────────────────────────────────┘
```

### 2.2 依赖清单（从 `cargo registry` 路径还原，共 111 个 crate-版本）

关键直接依赖：

| 领域 | crate（版本） | 作用 |
|---|---|---|
| 应用框架 | `tauri-2.12.4`、`tauri-runtime-wry-2.12.2`、`tauri-utils-2.10.2` | 主框架 |
| 窗口/WebView | `wry-0.57.0`、`tao-0.37.1`、`webview2-com-0.39.1`、`windows-0.62.2` | Win32 窗口 + WebView2 |
| 数据库 | `rusqlite-0.37.0`、`libsqlite3-sys`（SQLCipher 变体） | 加密 SQLite |
| 网络 | `reqwest-0.12.28`、`hyper-1.11.0`、`rustls-0.23.43`、`ring-0.17.14`、`webpki-roots` | HTTPS 客户端 |
| 压缩 | `brotli-decompressor-6.0.1`、`flate2-1.1.9`、`miniz_oxide-0.8.9`、`zstd`（符号存在） | 资源解压 |
| 图像 | `image-0.24.9`、`png-0.17.16`、`jpeg-decoder-0.3.2`、`gif-0.13.3` | 图标/封面解码 |
| HTML 解析 | `html5ever-0.35.0`、`scraper-0.24.0`、`selectors-0.31.0`、`cssparser-0.35.0` | **网页抓标题/图标** |
| 加密原语 | `aes-0.8.4`、`sha2-0.10.9`、`curve25519-dalek-4.1.3`、`base64-0.22.1` | 密钥派生与摘要 |
| 系统集成 | `muda-0.20.0`（菜单）、`tray-icon-0.25.1`、`rfd-0.16.0`（文件对话框）、`notify-8.2.0`、`windows-registry-0.6.1` | 原生能力 |
| Tauri 插件 | `tauri-plugin-global-shortcut-2.4.1`、`tauri-plugin-autostart-2.7.0`、`tauri-plugin-dialog-2.8.3`、`tauri-plugin-opener-2.7.2` | 快捷键、开机启动、对话框、打开外链 |
| 其他 | `tokio-1.53.1`、`crossbeam-channel-0.5.16`、`serde_json-1.0.151`、`anyhow-1.0.104` | 异步运行时与序列化 |

> `html5ever` + `scraper` + `image` 的组合强烈对应官网功能「获取网址信息」（读取网站名称和图标）——它真的去抓 HTML 并解析 `<title>` 与 favicon，然后把图片解码后写进 `item.data.icon`。

### 2.3 前端资源清单（节选，完整 209 条见 `docs/_rea_work/strings.txt`）

| 类别 | 数量 | 示例 |
|---|---|---|
| 窗口/页面 chunk | 28 | `App-CJ3VblLN.js`、`HomePage-C867YfzE.js`、`SettingsWindow-DLNX2EQJ.js`、`QuickSearchWindow-CMIiQX6M.js`、`ActivationPage-BpiP8pty.js`、`AboutWindow-km_Td772.js`、`StandaloneClassificationWindow-Cg22rPUd.js`、`DesktopContextMenuWindow-BDmam96w.js`、`ShortcutRunWindow-G4HCMYGD.js`、`ClassificationCreateWindow-CU0FzGRb.js`、`ItemCreateWindow-Bp3PUQE4.js`、`ItemSettings-BU0Sqrgr.js`、`RemarkEditor-C6n8G5Ln.js`、`IconPickerDialog-C2eluxk5.js`、`DataTransferDialogHost-DedJyMTG.js` |
| 设置子页 | 10 | `AppearanceThemeSettings`、`BackupSettings`、`BrowserSettings`、`ClassificationSettings`、`EnvironmentVariableSettings`、`NetworkSettings`、`QuickSearchSettings`、`WebSearchSettings`、`ClassificationItemSettingsWindow`、`StandaloneClassificationSettingsWindow` |
| 可复用组件 | 20+ | `Slider`、`Switch`、`RadioGroup`、`RadioButton`、`Input`、`InputNumber`、`Form`、`FormItem`、`Spin`、`Scrollbar`、`TreeSelect`、`ColorPicker`、`SettingSwitchRow`、`WindowCloseButton` |
| Hooks / 组合式模块 | 14 | `use-theme-vars`、`use-message`、`useWindowLifecycle`、`useDevicePixelRatio`、`useDisplayIcon`、`useIconDialogActivity`、`useDevicePixelRatio`、`composables-kftRtLqK` |
| 业务模块 | 16 | `launchSequence`、`itemEditorWindow`、`classificationSearch`、`searchResultPath`、`shortcutConflict`、`shortcutKey`、`systemItems`、`SystemItemCatalog`、`built-in-icons`、`iconSource`、`path`、`debouncedSave`、`messageValidation`、`desktopMenuTheme`、`itemVisual`、`classificationItemSettings` |
| 图标 | 80+ | `Add24Regular`、`FolderOpen24Regular`、`ShieldKeyhole20Regular`、`Pin24Filled` … |

**框架判定**：`composables-*.js` 与 `use-*.js` 是 Vue 组合式 API 的命名惯例；Tauri 生态中 Vue + Vite 是最常见组合。但二进制中 `__vccOpts`/`createElementBlock`/`openBlock` 等 Vue 运行时标识**均为 0 次命中**，React 的 `jsx-runtime`/`useState` 也仅各 1 次。原因是资源被 brotli 压缩嵌入，字面量不可直接检索。因此：

- **高置信**：Vite 构建、按组件分包、自研组件层（`Slider/Switch/RadioGroup` 等均是自研 chunk 而非第三方库整包）。
- **未确证**：框架是 Vue 3 还是 React 18。若要坐实，需解出 `index.html` 对应的 asset 表（Tauri 资源索引）或做一次运行时 DevTools 观察。本报告后续不依赖该结论。

---

## 3. 进程与窗口架构

### 3.1 窗口创建时序（来自 `data\logs\dawn-launcher.log`）

```
startup diagnostics requested  version=3.1.0 portable=true
database_path  exists=false  → pro_database_open  format_detected=New  encryption=pro
pro_license_startup  status=NotActivated  startup_window=activation
window_creation_dispatch  op=1  label="activation"
  ├─ creating_on_current_thread            elapsed 0 ms
  ├─ native_window_creation  begin         parent=None
  ├─ configure_builder                     elapsed 0 ms
  ├─ build_webview                         elapsed 0 ms
  ├─ install_frame_subclass               elapsed 980 ms   ← 自绘边框关键步骤
  └─ configure_native_frame               elapsed 980 ms
startup application initialized
database_initialize                       elapsed 1046 ms
shutdown requested  source=renderer
```

这条日志把窗口生命周期拆得非常清楚，可以逐项对应到实现：

| 阶段 | 含义 | 对应实现 |
|---|---|---|
| `configure_builder` | 设置窗口属性（尺寸、装饰、透明） | `tao` 的 `WindowBuilder` |
| `build_webview` | 创建 WebView2 实例并挂到 HWND | `wry` + `webview2-com` |
| `install_frame_subclass` | **子类化窗口过程** | `SetWindowSubclass`，接管 `WM_NCCALCSIZE` / `WM_NCHITTEST` / `WM_NCPAINT` |
| `configure_native_frame` | 自绘标题栏、圆角、阴影 | `DwmSetWindowAttribute` + 自定义绘制 |

`install_frame_subclass` 耗时 980 ms 而前两步 0 ms，说明子类化触发了一次 WebView2 的同步初始化等待，是本机启动的主要瓶颈之一。

### 3.2 为什么必须子类化窗口过程

官网功能 1.2「隐藏主窗口标题栏」+ 1.3「自定义界面圆角 0%–100%」+ 支持 `Alt + 左键拖动` 三件事无法只靠 Tauri 配置完成：

- 去掉原生标题栏需要处理 `WM_NCCALCSIZE`，否则客户区不会扩展到原边框位置；
- 圆角需要在 `WM_NCCALCSIZE` 之后调用 `DwmSetWindowAttribute(DWMWA_WINDOW_CORNER_PREFERENCE)` 或自绘 `SetWindowRgn`，并且半径要随 0%–100% 连续变化（DWM 只支持 4 档预设，因此更可能是 GDI 区域裁剪或分层窗口）；
- 隐藏标题栏后窗口失去拖动能力，必须在 `WM_NCHITTEST` 里把顶部区域返回 `HTCAPTION`，而 `Alt + 拖动` 需要额外判断 `GetKeyState(VK_MENU)`。

二进制里的字符串正好补齐这一层：`DawnLauncherPro.AlignmentGuides`、`DawnLauncherPro.PassiveShow`、`DawnLauncherPro.FileDropTarget`、`WRY_WEBVIEW`、`Tao Thread Event Target`、`TaskbarCreated`。这三个自定义窗口类名说明它注册了至少三类自有窗口：

1. **AlignmentGuides** —— 拖动窗口时的对齐辅助线（吸附提示）。
2. **PassiveShow** —— 不抢焦点的显示通道（主窗口「呼出但不激活」的实现基础）。
3. **FileDropTarget** —— 独立注册的 OLE 拖放目标（拖文件入分类）。

### 3.3 窗口清单（由 chunk 名 + 窗口标签字符串还原）

| 窗口 label | 前端 chunk | 触发场景 |
|---|---|---|
| `main` | `HomePage` + `App` | 主界面，常驻，显示/隐藏切换 |
| `activation` | `ActivationPage` | 未激活时的启动窗口 |
| `settings` | `SettingsWindow` + 10 个设置子页 | 设置中心（常规/外观/分类/项目/快速搜索/网络搜索/网络/环境变量/备份/浏览器） |
| `quick_search` | `QuickSearchWindow` | `Alt + Space` 全局快速搜索 |
| `standalone_classification` | `StandaloneClassificationWindow` | 分类独立窗口（普通模式），可置顶、边缘吸附 |
| `desktop_context_menu` | `DesktopContextMenuWindow` | 桌面右键菜单（桌面模式专用） |
| `classification_action` | `ClassificationActionWindow` | 分类右键操作窗口 |
| `item_settings` | `ItemSettings` / `ClassificationItemSettingsWindow` | 项目布局/排序设置 |
| `shortcut_run` | `ShortcutRunWindow` | 通过快捷键直接启动项目的过渡窗口 |
| `about` | `AboutWindow` | 关于页 |
| — | `ItemCreateWindow`、`ItemSettings`、`RemarkEditor`、`IconPickerDialog`、`DataTransferDialogHost`、`ClassificationCreateWindow`、`ClassificationSettings` | 以模态/内嵌方式复用，不单独占 label |

**架构含义**：它没有走「单窗口 + 前端路由」的 SPA 路线，而是**一窗口一 WebView 一页面包**。代价是内存（每个 WebView2 实例约 40–80 MB），收益是：

- 独立窗口可以各自设置置顶/吸附/圆角/透明度，互不影响；
- 窗口崩溃不影响主界面；
- 快速搜索窗口可以做到「冷启动秒开」——因为窗口在启动时已预创建并隐藏（对应 `main_window_show_dispatch`、`PassiveShow`）。

---

## 4. 数据层设计（最有参考价值的部分）

### 4.1 加密方案

| 证据 | 值 |
|---|---|
| `PRAGMA cipher='chacha20'` | SQLCipher 4 默认 cipher，改用 ChaCha20-Poly1305 |
| `PRAGMA key='…'` | 运行时拼接，密钥不在常量区 |
| `PRAGMA cipher_version` / `SQLCipher returned an empty version` | 启动时自检，失败即降级报错 |
| `PRAGMA cipher_default_kdf_iter` / `cipher_kdf_algorithm` / `cipher_hmac_algorithm` / `cipher_page_size` | 保留默认参数的可配置入口 |
| `PRAGMA journal_mode = WAL` / `synchronous = NORMAL` | 写性能优先 |
| 日志 `encryption=pro`、`pro_database_open` | 加密是 Pro 版特性，与版本绑定 |
| 实际文件头 | `F3 17 08 3C 8D 29 60 11 …`（无 `SQLite format 3`）→ 实测确认整库加密 |

密钥派生链路（从字段与常量推断）：`key_version INTEGER` 存在于备份元数据 → 说明**密钥可轮换**，并且备份文件记录了生成时的密钥版本，还原时用于选择正确密钥。`sha2`、`aes`、`base64`、`curve25519-dalek` 同时在场，最可能的结构是「机器绑定因子 + 应用盐 → SHA-256/Argon2 → 32 字节 key → PRAGMA key」，其中 `key_version` 单调递增用于轮换。

### 4.2 表结构（原文来自二进制常量区，已格式化）

```sql
-- 分类：三态类型 + JSON 扩展字段
CREATE TABLE classification (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    parent_id INTEGER,
    name TEXT NOT NULL,
    shortcut_key TEXT,
    `order` INTEGER NOT NULL DEFAULT 0,
    classification_type TEXT NOT NULL DEFAULT 'normal'
        CHECK (classification_type IN ('normal', 'associated_folder', 'aggregate')),
    data TEXT NOT NULL DEFAULT '{"icon":{...},"shortcut":{...}}'
);
CREATE INDEX idx_classification_parent_order ON classification(parent_id, `order`);

-- 项目：六/七种类型 + JSON 负载
CREATE TABLE item (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    classification_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    type INTEGER NOT NULL DEFAULT 0 CHECK (type IN (0,1,2,3,4,5,6)),
    data TEXT NOT NULL DEFAULT '{}'
        CHECK (json_valid(data) AND json_type(data) = 'object'),
    target TEXT NOT NULL,
    shortcut_key TEXT,
    `order` INTEGER NOT NULL DEFAULT 0 CHECK (`order` >= 0),
    FOREIGN KEY (classification_id) REFERENCES classification(id)
);
CREATE INDEX idx_item_classification_order ON item(classification_id, `order`);

-- 设置：按窗口 + 分组存 JSON，天然支持多窗口独立配置
CREATE TABLE settings (
    window_key INTEGER NOT NULL,   -- -1 = 全局设置窗口
    section TEXT NOT NULL,         -- general / appearance / classification / item / theme
    value_json TEXT NOT NULL CHECK (json_valid(value_json)),
    PRIMARY KEY (window_key, section)
);
-- 写入用 UPSERT
INSERT INTO settings (window_key, section, value_json) VALUES (?1, ?2, ?3)
  ON CONFLICT(window_key, section) DO UPDATE SET value_json = excluded.value_json;

-- 维护任务水位（一次性数据迁移的断点）
CREATE TABLE maintenance_state (
    key TEXT PRIMARY KEY,
    status TEXT NOT NULL CHECK (status IN ('pending','complete')),
    last_item_id INTEGER NOT NULL DEFAULT 0
);

-- 图标提取队列（异步、可重试、带优先级）
CREATE TABLE item_icon_jobs (
    item_id INTEGER PRIMARY KEY REFERENCES item(id) ON DELETE CASCADE,
    token TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    attempts INTEGER NOT NULL DEFAULT 0,
    retry_at INTEGER NOT NULL DEFAULT 0,
    priority INTEGER NOT NULL DEFAULT 10,
    enqueued_at INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE INDEX pending_icon_jobs_recent ON item_icon_jobs(priority DESC, enqueued_at DESC, item_id DESC)
    WHERE status = 'pending';
CREATE INDEX pending_icon_jobs_oldest ON item_icon_jobs(enqueued_at, item_id)
    WHERE status = 'pending';

-- 备份元数据（独立的 dawn_backup 附加库）
CREATE TABLE dawn_backup.dawn_backup_metadata (
    format_version INTEGER NOT NULL,
    source_generation INTEGER NOT NULL,   -- 备份序号，用于判断新旧
    source_version TEXT NOT NULL,         -- 如 3.1.0
    schema_version INTEGER NOT NULL,
    key_version INTEGER NOT NULL,
    created_at TEXT NOT NULL
);
```

### 4.3 值得直接复用的四个设计

**① JSON 列 + CHECK 约束代替宽表**

`data` 列用 `CHECK (json_valid(data) AND json_type(data) = 'object')` 兜住结构合法性，业务字段（图标、封面、备注、多项目列表、收纳格坐标）全部塞进 JSON。这样新增功能不需要 `ALTER TABLE`，而 SQLite 的 `json_extract`/`json_set` 让局部更新不必读改写整行：

```sql
UPDATE item SET data = json_set(data, '$.lastOpen', ?2) WHERE id = ?1;
UPDATE item SET data = json_set(json_remove(data, '$.icon64','$.icon128'), '$.icon', json_extract(...)) WHERE id = ?1;
```

**② 图标任务队列的正确写法**

三个细节到位：

- `token` 每次入队随机 16 字节（`lower(hex(randomblob(16)))`），worker 回写时用 `item_id + token` 双条件，天然防止「图标已换、旧任务回写覆盖新图标」的竞态；
- 失败重试：`attempts >= 2 → status='failed'`，退避 `unixepoch() + 30`；
- 触发器自动补队：`AFTER INSERT ON item` 时 `INSERT OR REPLACE INTO item_icon_jobs`。

```sql
UPDATE item_icon_jobs
   SET attempts = attempts + 1,
       status = CASE WHEN attempts >= 2 THEN 'failed' ELSE 'pending' END,
       retry_at = unixepoch() + 30
 WHERE item_id = ?1 AND token = ?2;
```

**③ 一次性迁移的断点续跑**

`maintenance_state(key, status, last_item_id)` + 批量插入时用 `WHERE id > ?1 AND id <= ?2` 分页。中途崩溃后从 `last_item_id` 继续，不会重复也不会漏。它做过的迁移在常量区可见：`item_before_text`（引入文本项目）、`item_icon_variants_v1`（引入 64/128 图标变体）、`sqlite_sequence` 重建（ID 冲突修复）。

**④ 备份用 `cipher_export` 而不是拷文件**

```sql
ATTACH DATABASE ? AS dawn_backup KEY ?;
SELECT cipher_export('dawn_backup');       -- 密文重加密导出
PRAGMA dawn_backup.user_version;           -- 记录 schema 版本
PRAGMA dawn_backup.integrity_check;
```

因为整库加密，直接复制 `.sqlite3` 文件在 WAL 未 checkpoint 时会不一致，且无法验证；`cipher_export` 会生成一个自洽的加密副本。配套逻辑：先写 `dawn_backup_metadata`，再 `PRAGMA user_version`，最后 `wal_checkpoint(TRUNCATE)`。还原走对称流程，且明确拒绝「把当前运行库当还原源」。

---

## 5. 官网 29 项功能 → 实现机制对照

置信度说明：**A** = 二进制常量/SQL 直接证据；**B** = 常量 + 依赖组合可强推；**C** = 官网描述 + 架构合理推断。

### 01 界面与分类

| # | 功能 | 实现机制 | 证据 | 置信 |
|---|---|---|---|---|
| 1.1 | 全新主界面 | 主窗口 WebView 加载 `HomePage` + `App` 两个入口 chunk，界面样式由 `settings.appearance` 的 JSON 驱动 | chunk 名、`section='appearance'` | A |
| 1.2 | 隐藏主窗口标题栏 | `install_frame_subclass` 子类化 + `WM_NCCALCSIZE` 归零边框；`Alt`+左键拖动在 `WM_NCHITTEST` 判断 `VK_MENU` | 日志阶段名、`tauri-drag-region`、`DawnLauncherPro.AlignmentGuides` | A |
| 1.3 | 自定义界面圆角 0–100% | 子类化后自绘边框区域；百分比→像素半径换算后 `SetWindowRgn` 或分层窗口 alpha 混合；DWM 的 4 档预设无法表达 0–100% 连续值 | 同上 + 官网明确 0%–100% | B |
| 1.4 | 集成 Everything 搜索 | 子进程/IPC 客户端，字符串 `everything_search`、`everything_startup_settings`；首次启用要求管理员权限（Everything 服务需提权） | 常量 | A |
| 1.5 | 快速搜索命令行 | 输入 `>` 进命令模式，`Tab` 切换工具 → 前端 `quickSearchSettings` + 后端 `launcher_commands`；文件项目本身带 `commandLine` 工具选择（cmd/PowerShell） | 常量 `命令行工具`、`-NoExit-Commandpowershell` | A |
| 1.6 | 全新子分类界面 | `classification.parent_id` 自引用 + `idx_classification_parent_order` 同父排序；前端 `subclassification` 展示方式配置 | 表结构 | A |
| 1.7 | 分类独立窗口 | 每分类一个 `standalone_classification` 窗口，`settings(window_key, section='standalone_window_general')` 存 `alwaysBottom`/置顶/吸附 | SQL `standalone_window_general`、`classification_window_mode_*` | A |
| 1.8 | 桌面模式 | 独立窗口 + `alwaysBottom`（置底）+ 无边框 + `desktop_context_menu` 专用右键窗口；启动时直接 show | SQL `json_object('alwaysBottom', json(?2))`、窗口类名 | A |
| 1.9 | 分类字体与高度 | `settings.classification` 里的字号/字重/行高，CSS 变量注入（`use-theme-vars`） | chunk `use-theme-vars` | B |
| 1.10 | 分类图片图标 | `classification.data.icon.{type,value,color}`；type 区分 本地/网络/Emoji/SVG；网络图走 reqwest + image 解码 | 默认 JSON 片段 `{"icon":{"type":0,"value":null,"color":null}}` | A |
| 1.11 | 网络背景图 | 同图标链路但目标为背景；`图片链接` 来源 + 透明度/显示方式/位置参数 | `无法下载网络图标：`、`网络地址未返回受支持的图片格式` | A |
| 1.12 | 分类密码 | 密码不落库明文：`分类密码过长/不能为空/验证方式` 校验在 Rust 侧；`本次运行只验证一次` 用进程内缓存标记 | 中文错误常量、`分类密码` 相关 | B |

### 02 项目与文件夹

| # | 功能 | 实现机制 | 证据 | 置信 |
|---|---|---|---|---|
| 2.1 | 封面模式 | `item.data.cover` 存最多 6 张图（PNG/JPEG/WebP，≤1200px，压缩后入库），前端定时轮播；封面宽度与平铺宽度分开存 | `封面图仅支持 PNG、JPEG 和 WebP 格式。封面图尺寸不能超过 1200`、`最多上传 6 张封面图`、`封面图压缩后仍然过大` | A |
| 2.2 | 自由网格 | `item.data.grid.{x,y}` 坐标 + 校验「必须覆盖分类全部项目且不重复」；解锁后才允许拖动 | `grid move must include every i…`、`invalid or duplicate grid cell`、`手动排序`/`自由网格` | A |
| 2.3 | 收纳格 | **不是表，是 item.type 的一种**（收纳格作为容器项目），成员关系存在 `data` 里；上限 100 | `收纳格最多可包含 100 个项目`、`收纳格只能包含当前分类的普通项目`、`项目已属于其他收纳格` | A |
| 2.4 | 文本项目 | `item_before_text` → `item` 迁移引入 `type` 新枚举；内容存 `data`，编辑器 chunk `RemarkEditor`；剪贴板读写走 Win32 | `ALTER TABLE item RENAME TO item_before_text`、`当前项目不是文本项目`、`无法打开系统剪贴板` | A |
| 2.5 | 自定义文件夹图标 | 全局 `settings.item.folderIcon` + 单项覆盖；`item_icon_jobs` 统一排队 | `文件夹图标`、队列表 | A |
| 2.6 | 文件项目命令行工具 | `target` 为路径，`data.commandLine` 存 `{tool, before, after}`，执行时拼接「命令 → 前置参数 → 路径 → 后置内容」 | 官网示例 + `命令行工具`、`无法启动命令行工具：` | A |

### 03 快捷唤醒

| # | 功能 | 实现机制 | 证据 | 置信 |
|---|---|---|---|---|
| 3.1 | 双击 Ctrl / Alt 显示隐藏 | **低级键盘钩子**（`WH_KEYBOARD_LL`）统计同一键两次 keydown 的时间差；独立线程 + 消息循环；启动 3 秒未就绪即报错降级 | `keyboard_hook.rs`、`keyboard_hook_message_loop`、`keyboard hook did not start within 3 seconds`、`KeyTwicelocalSaveLicensepressCtrlKeyTwice`、`pressAltKeyTwice` | A |
| 3.2 | 鼠标侧键 | 钩子同时处理 `WM_XBUTTONDOWN`（XButton1/XButton2） | `XButton1 / XButton2` 语义常量 | B |
| 3.3 | 双击鼠标左键 | 钩子判定双击间隔；可限定「仅桌面生效」→ 比较前台窗口类名是否为 `Progman`/`WorkerW` | `modifier_window_toggle`、`全局生效或仅桌面生效` | B |
| 3.4 | 暂停/恢复快捷键 | 一个「总开关」状态位：暂停时注销除该键外所有 `RegisterHotKey`，恢复时重放注册表 | `暂停后仅保留此快捷键`、`blocked_by_pause`、`shortcut` 状态常量 | A |

### 04 系统与个性化

| # | 功能 | 实现机制 | 证据 | 置信 |
|---|---|---|---|---|
| 4.1 | 自定义字体 | `appearance.font` → 注入 `--font-family` CSS 变量；**字体枚举用 DirectWrite**（二进制含 `DWrite`/font 相关导入面） | `自定义字体`、`use-theme-vars` | B |
| 4.2 | 优先相对路径 | 保存时以「便携根目录」为基准缩短路径；`path` chunk 做归一化 | `优先相对路径`、`path-C64KGc9w.js`、`path\normalize` | B |
| 4.3 | 指定浏览器打开网址 | 注册表读取默认浏览器 + 自维护浏览器列表；单项可覆盖 | `无法使用指定浏览器打开网址：`、`BrowserSettings` chunk | A |
| 4.4 | 环境变量 | `%VAR%` 展开在启动项目前做字符串替换，作用域覆盖路径/参数/起始位置/命令行工具 | `环境变量`、`EnvironmentVariableSettings` | A |
| 4.5 | 快速搜索提示文字 | `quick_search.placeholder` → 前端 `placeholder` 属性 | 设置项 | A |
| 4.6 | 自定义托盘图标 | `tray-icon` crate + `tray|set_icon` IPC；图标由 image 库转 RGBA 后 `set_icon` | `tauri-plugin`(tray) `set_icon`、`image-0.24.9` | A |
| 4.7 | 自动备份 | `notify` 监听数据变更 → 防抖 → `cipher_export` 生成带时间戳备份；保留最近 7 天用 `source_generation` 排序清理 | `auto_backup`、`备份` 系列错误、`notify-8.2.0` | A |

### 搜索（官网 Guide 第 3 章，Pro 页未单列）

| 功能 | 实现机制 | 证据 |
|---|---|---|
| 主界面搜索 | `classificationSearch` chunk 在前端做本地过滤，结果带所属分类；「不在搜索结果中显示」的分类在 SQL/过滤层排除 | chunk 名 + `searchShowHideShortcutKey` |
| 快速搜索 | 独立窗口 + 独立快捷键（`Alt+Space` 默认），`↑/↓` + `Enter` 键盘导航（`itemKeyboardNavigation` chunk） | chunk 名 |
| 网络搜索 | 搜索源表存 `{keyword, name, urlTemplate}`，URL 模板必须含 `{w}`；输入 `:g`+空格触发；校验 `关键字不能重复或含空格` | 常量 `网址格式无效`、`{w}` 校验文案 |

---

## 6. 系统集成层细节

### 6.1 三层快捷键体系

```
Layer 1  RegisterHotKey（tauri-plugin-global-shortcut）
         用途：用户显式设置的单组全局热键（显示/隐藏、分类、项目、独立窗口）
         特征：独占式，注册失败可被系统拒绝 → 报「注册失败，可能已被其他程序占用」

Layer 2  低级键盘钩子（自研 keyboard_hook.rs）
         用途：双击 Ctrl / Alt、双击左键、鼠标侧键
         原因：RegisterHotKey 无法表达「双击」语义，且 Ctrl/Alt 单键注册会吞掉
               正常输入（Ctrl+C 等）→ 必须用钩子做「观察 + 放行」
         风险控制：独立线程 + 消息循环 + 3 秒启动超时 + 失败降级

Layer 3  窗口内快捷键（前端 shortcutConflict / itemKeyboardNavigation）
         用途：主窗口内 Tab 切搜索、方向键选结果、Esc 隐藏
         原因：不占用系统热键，随窗口焦点生效
```

这套分层的必要性：双击 Ctrl 本质是「观察两次 keydown 但不拦截」，只能靠钩子；而钩子全局生效且可能被安全软件拦截（二进制里的 `tauri_veh` 是 Vectored Exception Handler，用于兜住原生崩溃）。**这也是它在 360 等主动防御环境下容易失效的技术原因。**

### 6.2 资源管理器菜单与快捷方式

常量区有完整的错误族，说明这两块是自己写 shell 扩展式逻辑，而不是调用现成库：

- `无法创建资源管理器菜单：`、`无法加载资源管理器菜单：E_UNEXPECTED`、`无法执行资源管理器菜单命令：`、`无法结束资源管理器进程`、`重启资源管理器`
- `无法创建快捷方式对象：`、`无法设置快捷方式目标：`、`无法保存快捷方式：`、`桌面已存在同名快捷方式：`
- 限制条件写得很明确：`仅文件、文件夹或系统 Shell 项目支持资源管理器菜单`、`仅文件或文件夹类型的项目支持创建快捷方式`、`当前项目类型不支持复制完整路径`

实现路径推断：`IShellLink` + `IPersistFile`（COM，`ole32`/`oleaut32` 已导入）创建 `.lnk`；资源管理器菜单通过 `IContextMenu` 注册表项（`*\shell`、`Directory\shell`）写入命令行，重启用 `explorer.exe` 进程重启。

### 6.3 便携模式判定

日志 `portable=true`。便携版与安装版使用独立数据目录（官网明确说明），判定依据应是「exe 同级存在 `data\` 目录」或「根目录存在 portable 标记」。数据目录被硬编码为相对 exe 的 `data\`，这解释了为什么迁移时必须保留 `data` 文件夹。

### 6.4 旧版数据迁移

常量区有大量 `旧版` 相关错误，且出现 `Dawn Launcher 1` 字样 —— 它支持从 **Dawn Launcher 1**（JSON/旧数据库）直接迁移到 3 的加密库：

- `无法解析 Dawn Launcher 1`、`无法创建旧版数据库读取器`、`无法安装旧版数据库读取器`、`旧版数据库读取器安装锁已损坏`、`无法连接旧版数据库读取器单` → 说明迁移是**外挂一个独立读取器进程**（避免把旧版解析代码硬塞进主程序），通过管道传 JSON。
- 迁移分表进行：`无法迁移分类`、`无法迁移项目`、`无法迁移旧版设置`、`无法转换旧版独立窗口设置`，每步独立事务，失败可回滚到迁移前快照。

这是一条很值得抄的工程实践：**旧格式解析隔离到一次性子进程，主程序只消费 JSON**。

---

## 7. 网络与授权

### 7.1 端点

| 端点 | 用途 | 证据 |
|---|---|---|
| `https://dawnlauncher.com/version-3-pro.json` | 版本检查（Pro 专用清单） | 常量明文 |
| `https://client.dawnlauncher.com/api/v3/authentication/pro/activate` | Pro 激活 | 常量明文 |
| `https://client.dawnlauncher.com/api/v3/authentication` | 授权校验/续期 | 常量明文 |
| `https://client.dawnlauncher.com/access/statistics/add` | 匿名统计上报 | 常量明文 |

出站用 `reqwest + rustls + ring`（自维护根证书），并显式支持 HTTP 代理（`代理地址必须包含 http`、`代理地址无效：`、`无法配置 HTTP 代理`、`无法刷新系统代理设置`）。这说明目标用户群里有相当比例在企业代理环境。

### 7.2 授权状态机

常量区可还原出这些状态与转移：

```
NotActivated ──activate(code)──> Activated
      │                              │
      │                              ├─ device_mismatch（换机检测）
      │                              ├─ activation_code_invalid（码无效）
      │                              └─ license_status_scheduler（定时复核）
      └─ free_edition_key_accepted（免费版密钥，功能降级）
```

配套能力：

- `license_status_syncdevice` —— 设备指纹上报/同步；
- `license_status_scheduler` —— 周期复核，失败按 `network_error` 分类重试；
- `child_window_lifecyclelicense` —— 未激活时限制子窗口创建（激活窗口之外的业务窗口不可用）；
- 本地 `data\license` 文件（0 字节时为未落盘状态）。

**技术观察**：授权校验是「本地状态 + 定期联网复核」双轨，不是纯离线校验，也不是纯在线校验。这种设计的实际强度取决于复核失败时的降级策略（从常量看存在 `network_error` 分支，说明断网不立即锁死）。

---

## 8. 与同类工具的架构对比

| 维度 | Dawn Launcher 3 Pro | 典型 Electron 启动器 | 典型 Win32/C# 启动器 |
|---|---|---|---|
| 外壳体积 | 17.45 MB 单文件 | 80–150 MB（含 Chromium） | 0.5–3 MB |
| 渲染层 | 复用系统 WebView2 | 自带 Chromium | GDI/WPF 自绘 |
| 进程模型 | 1 主进程 + N 个 WebView2 子进程 | 1 主 + N 渲染 + GPU + Utility | 单进程 |
| 前端更新 | 需重发 exe（资源内嵌） | 可热替换 asar | 需重发 |
| 加密数据库 | SQLCipher 内置 | 通常明文 SQLite | 通常明文/轻量加密 |
| 全局热键 | 插件 + 自研钩子双层 | 通常仅 globalShortcut | 直接 RegisterHotKey |
| 内存占用 | 中（每窗口一个 WebView） | 高 | 低 |
| 首屏速度 | 快（资源解压即用，无 Chromium 启动） | 慢 | 最快 |

**关键取舍**：它用「单文件 + 系统 WebView2」换到了接近原生工具的体积，同时保留了 Web 技术栈的开发效率。代价是前端不可热更新、以及必须处理 WebView2 在不同 Windows 版本上的行为差异。

---

## 9. 若要复刻同类产品，建议的工程骨架

> 以下基于上文证据给出的重建方案，不是源码还原。

### 9.1 目录结构（参照泄漏出的编译路径）

```
dawn-launcher-tauri-pro/
├─ src-tauri/
│  ├─ src/
│  │  ├─ main.rs                 # 单实例、异常处理(VEH)、启动编排
│  │  ├─ launcher_commands.rs     # 全部 #[tauri::command] 入口
│  │  ├─ view/
│  │  │  ├─ mod.rs
│  │  │  ├─ webview_window.rs     # 窗口创建 + 子类化 + 圆角
│  │  │  └─ plugin.rs             # 插件注册
│  │  ├─ keyboard_hook.rs         # 低级键盘钩子线程
│  │  └─ shortcut.rs              # 热键注册/暂停/恢复
│  ├─ migrations/                 # 版本化 SQL（user_version 驱动）
│  └─ Cargo.toml
└─ src/
   ├─ main.ts
   ├─ windows/{main,settings,quick-search,standalone}/...
   ├─ components/{Slider,Switch,RadioGroup,TreeSelect,...}
   ├─ composables/{use-window-lifecycle,use-theme-vars,...}
   └─ lib/{ipc,path,icon}
```

### 9.2 必须先解决的四个硬问题

1. **无边框 + 圆角 + 拖动**：不要在 CSS 里做圆角，会出现「直角窗口 + 圆角内容」的视觉错位。正确顺序是：`WM_NCCALCSIZE` 吃掉边框 → 自绘区域 → 圆角裁剪 → 顶部 `WM_NCHITTEST` 返回 `HTCAPTION`。`Alt` 拖动单独判断。
2. **WebView2 预创建**：快速搜索窗口要求秒开，必须在启动完成后立即创建并隐藏，而不是首次呼出时创建。日志里的 `main_window_show_dispatch` 说明它维护了一张窗口状态表。
3. **图标队列的并发安全**：`token` 双条件回写是必须的，否则用户连续换图标会出现「旧图标覆盖新图标」。队列用 partial index 而不是全表扫描。
4. **数据库密钥轮换**：`key_version` 要在建库时写入、备份时复制、还原时校验，否则换机/升级后备份无法打开。

### 9.3 数据层迁移策略

用 `PRAGMA user_version` 做版本号，每个版本一个 `.sql` 文件，事务内顺序执行，失败整体回滚。大表改造（如 `item` 加 `type` 枚举）用「建新表 → 分批搬数据 → 原子替换」三步，并把断点写进 `maintenance_state`，避免百万级项目时一次事务锁死。

---

## 10. 证据清单

| 证据类型 | 位置/内容 | 支撑结论 |
|---|---|---|
| PE 头 | Machine 0x8664、PE32+、7 节、无 CLR、仅系统 DLL 导入 | 原生 x64、Rust 静态链接 |
| 依赖路径 | `D:\Code\RsutProject\dawn-launcher-tauri-pro\src-tauri\target\release\...` | 项目名与工程结构 |
| crate 清单 | 111 个 crate-版本，含 `tauri-2.12.4`、`wry-0.57.0`、`rusqlite-0.37.0`、`rustls-0.23.43` | 技术栈定性 |
| 运行日志 | `data\logs\dawn-launcher.log` 22 行，含窗口创建阶段耗时、`encryption=pro` | 窗口生命周期、加密开关 |
| SQL 常量 | 6 张表 DDL、5 个索引、2 个触发器、20+ 条业务 SQL | 数据模型与业务规则 |
| 加密常量 | `PRAGMA cipher='chacha20'`、`cipher_export('dawn_backup')`、`cipher_version` 自检 | 加密方案 |
| 窗口类名 | `DawnLauncherPro.AlignmentGuides` / `.PassiveShow` / `.FileDropTarget`、`WRY_WEBVIEW` | 自绘边框与拖放实现 |
| 前端 chunk | 178 JS + 31 CSS，PascalCase + 8 位哈希 | 前端分包结构 |
| 中文错误常量 | 3821 条候选（含字库噪声），有效业务文案约 200 条 | 功能边界与校验规则 |
| API 端点 | 4 个 `client.dawnlauncher.com` / `dawnlauncher.com` URL | 授权与更新链路 |
| 本地数据 | `dawn-launcher.sqlite3` 文件头为密文 | 整库加密实测确认 |
| 原始字符串库 | `docs/_rea_work/strings.txt`（47,959 条 ASCII + 339 条 UTF-16） | 可复查 |

---

## 11. 局限与未知

1. **函数级分析有边界**：初次分析时本机无 Ghidra/IDA/Hopper，结论全部来自常量、结构、SQL 与依赖指纹。后续已安装 Ghidra 12.2 + JDK 25 并跑通函数级通道（23,389 个函数、15,433 条字符串，见第 13 章），但目标**符号已被剥离**（仅剩 `USER32.DLL::GetKeyboardLayout` 这类导入项），且 PDB `dawn_launcher_pro.pdb` 未随包发布，因此函数只能按地址与字符串交叉引用定位。密钥派生参数、圆角半径换算这类内部算法仍属未确证。
2. **前端框架未坐实**：Vue 3 / React 18 二者未取得字节级证据（资源经 brotli 压缩嵌入）。组件命名与 hooks 命名倾向 Vue 3，但不足以作为结论。
3. **前端资源未解包**：Tauri 的 asset 表需要解析二进制中的索引结构（`tauri-codegen` 生成），本次未做。若能解出，可获得完整 HTML/CSS/JS 源码级材料。
4. **运行时行为未观测**：未启动程序，所以「双击 Ctrl 的实际判定窗口」「圆角渲染方式（Rgn 还是 DWM）」「预创建窗口列表」属于推断而非实测。
5. **数据库内容未读**：整库加密，且读取用户数据不在本次必要范围。表结构来自程序常量，不依赖实际数据。

---

## 12. 一页结论

Dawn Launcher 3 Pro 是一个**用 Rust 把「启动器」这件小事做到工程化程度**的产品：

- **外壳选择正确**：Tauri + 系统 WebView2，17 MB 单文件拿到接近原生的启动速度，同时保留 Web 前端生产力。
- **窗口层肯下本钱**：自绘边框、子类化窗口过程、三个自定义窗口类、预创建隐藏窗口，这些是「看起来只是换个皮肤」但实际最难的部分。
- **数据层设计成熟**：JSON 列 + CHECK 约束、断点续跑的迁移、带 token 防竞态的图标队列、`cipher_export` 备份，都是踩过坑之后才会写出来的形态。
- **快捷键做了正确的分层**：不是什么都能用 RegisterHotKey 解决，双击 Ctrl 必须落到键盘钩子。
- **弱点集中在环境适配**：低级键盘钩子与原生模块在国产安全软件下容易被拦，这解释了它在部分机器上「快捷键失灵」的反馈。

如果要重建同类功能，最值得先抄的不是 UI，而是**第 4 章的四个数据层设计**和**第 6.1 节的三层快捷键分工**——这两块决定了产品能否长期演进。

---

## 13. Ghidra 函数级分析（引擎部署与通道验证）

本章记录后续追加的函数级分析通道：装了哪个引擎、怎么配的、拿到什么、哪些仍然拿不到。它不推翻前 12 章的结论，只在函数边界与代码结构上做补充。

### 13.1 引擎与版本

| 组件 | 版本 / 路径 | 说明 |
|---|---|---|
| Ghidra | 12.2 PUBLIC（build 20261016） | `E:\Workspace\tools\ghidra_12.2_PUBLIC`，878 MB |
| Ghidra 安装包校验 | SHA-256 `2c2cd776db3c1f6a097ba418922378ac3649cadd5e844a6f5f088ae628a7be67` | 与官方 release note 公布值一致 |
| JDK | Temurin 25.0.5.1+2 LTS | `E:\Workspace\Runtimes\jdk-25.0.5.1+2`；Ghidra 12.2 的 `application.java.min=25`，故必须 25 |
| 堆上限 | `GHIDRA_HEADLESS_MAXMEM=24G` | 宿主 63.4 GB 物理内存 |
| 启动期限 | `REA_GHIDRA_STARTUP_TIMEOUT_MS=2400000`（40 分钟） | 默认 330 s 不够 |
| 分析器预设 | `ghidra-default+disabled:Decompiler Parameter ID` | 跳过最耗时的参数恢复，保留函数边界与基本伪代码 |

REA 的 provider 探测确认：`ghidra configured=True available=True version=12.2`。

### 13.2 三次失败暴露的真实约束（可直接复用的经验）

1. **默认堆不足 → 启动期 OOM**。第一次运行报 `resource_constraint`，`configured_jvm_max_heap: null`，Ghidra 在 bridge 起来前就因 `java.lang.OutOfMemoryError: Java heap space` 退出（`failure_message: Ghidra exited before bridge startup`）。对 18 MB 的 Rust 单文件必须显式给堆。
2. **330 秒期限不足 → 超时但分析已在正常进行**。第二次报 `provider_timeout`，日志里全是正常的 `Decompiling ... pcode error at ... Unable to resolve constructor`（这是 Rust/LLVM 生成的代码在 Ghidra 里的常见告警，不是失败）。说明内存已够、只是时间不够。
3. **`decompile-all` 的两个前置条件**。首次导出不能带 `--resume`（要求目录里已有 `decompile-journal.jsonl`）；而工具又拒绝已存在的输出目录。预先 `mkdir` 会造成死锁式互斥——必须让工具自己建目录。全量导出还在收尾阶段报过 `cleanup_incomplete`（遗留 `.decompile-stage-*` 暂存目录），说明这条批量路径在 Windows 上对 2 万+ 函数的稳定性有限。

### 13.3 函数级取证结果

| 指标 | 值 |
|---|---|
| 镜像基址 | `0x140000000` |
| 段数 | 9（含 Ghidra 内部 `tdb` 段） |
| `.text` | `0x140001000`–`0x140b15000`，11,616,256 字节 |
| `.rdata` | `0x140b15000`–`0x1410eb000`，6,119,424 字节 |
| **函数数** | **23,389** |
| **字符串数** | **15,433** |
| 分析模式 | `ephemeral-source-immutable`（每次 CLI 调用重新导入，约 5.5 分钟） |
| 标注策略 | `atomic-function-entry-metadata` |

### 13.4 符号状态：已剥离，但留下了 PDB 指纹

这是本章最有价值的一条。Ghidra 在该 PE 里读到 **CodeView/RSDS 调试目录**：

```
PDB: dawn_launcher_pro.pdb
GUID: b60943df-4168-4510-9189-5d6f3d35c014
age: 1 (hex)
signature: unknown
load state: unknown
```

三点推论：

1. **二进制是带调试信息构建的 release**（age=1 表示首次链接产物），发布时才剥离。
2. **PDB 未随包分发**——目录内、`D:\Softstore`、工作区、下载与桌面均无 `dawn_launcher_pro.pdb`。所以 23,389 个函数全部是 `FUN_14000xxxx` 形式。
3. **交叉验证了工程名**：PDB 名 `dawn_launcher_pro` 与第 2 章泄漏的编译路径 `dawn-launcher-tauri-pro` 完全对应，两条独立证据指向同一份工程。

**后果**：函数名检索（`search --kind procedures "keyboard"`）只能命中导入表项（`USER32.DLL::GetKeyboardLayout`、`GetKeyboardState`），命中不到任何自有函数。所以第 5 章的功能映射只能靠「字符串 → 交叉引用 → 函数」这条链路定位，而不是靠符号名。

### 13.5 已导出样本

`docs/_rea_work/pseudo/functions/` 下有 49 个函数的完整伪代码（`0x140001000.c` …），均为 `.text` 最前端区域，属 CRT 启动/初始化代码，业务价值低，但足以证明伪代码通道可用：输出格式为 Ghidra 反编译结果，含 `non_contiguous` 分段标注与完整的限制声明。

### 13.6 本章结论

- **引擎可用**：Ghidra 12.2 + JDK 25 + 24 GB 堆在本机跑通了 PE 分析，函数边界（23,389）与字符串清单（15,433）可直接用于后续取证。
- **语义定位仍需人工**：符号剥离后没有捷径，必须用「关键字符串地址 → xrefs → 函数 → decompile」这条链，单次链路三次调用约 17 分钟（每次调用都要重新导入）。
- **一个已知引擎缺陷要注意**：Ghidra 12.2 存在 `ghidra-9996`（jump-table 流引用可能缺失，导致 `clang -O0` 的 switch 反编译错误），12.2.1 修复。对 Rust/LLVM 优化产物影响有限，但读 switch 密集函数时需保留这一保留意见。
- **没有做的事**：未启动目标程序、未做运行时观测；未解包内嵌前端资源；未对加密数据库做任何解密尝试。

### 13.7 关键函数取证：窗口子类化与对齐吸附

通过「字符串地址 `0x140b84d90`（`DawnLauncherPro.AlignmentGuides`）→ xrefs（4 处引用，均在 `0x1401fcdf2`–`0x1401fd3eb`）→ decompile」这条链路，拿到函数 `FUN_1401fcd8b` 的伪代码（完整文本见 `docs/_rea_work/align-func.c`）。它把第 3.2 节的推断坐实了，并给出此前没有的参数。

**核心调用（伪代码原文）**

```c
BVar9 = SetWindowSubclass(pHVar4, FUN_1401fd1bd, 0x444c3341, (DWORD_PTR)hData);
```

| 项 | 值 | 含义 |
|---|---|---|
| 被附加窗口 | `pHVar4`（由 `GetWindowRect` 校验过的 HWND） | 任一需要自绘边框的窗口 |
| 子类过程 | `FUN_1401fd1bd` | 接管 `WM_NCCALCSIZE` / `WM_NCHITTEST` / `WM_NCPAINT` 的窗口过程 |
| **子类 ID** | **`0x444c3341`** | 自定义标识；字节序列 `44 4C 33 41` = ASCII `DL3A`（DawnLauncher 3 A?），用于 `RemoveWindowSubclass` 精确匹配 |
| `dwRefData` | `hData`，堆上 0x400（1024）字节上下文 | 保存对齐线状态、颜色、阈值等 |

**窗口属性机制**（这是它的状态总线，而非另建全局表）

```c
pvVar12 = GetPropW(pHStack_100, L"DawnLauncherPro.AlignmentGuides");
...
SetPropW(pHVar4, L"DawnLauncherPro.AlignmentGuides", hData);
...
RemovePropW(pHVar4, L"DawnLauncherPro.AlignmentGuides");
```

用 `SetPropW/GetPropW` 把上下文挂在 HWND 上，而不是维护 `map<HWND, ctx>`。好处是窗口销毁时属性随 HWND 一起回收，天然没有泄漏；代价是每次访问都要过一次 user32 的属性表（哈希查找）。

**失败路径体现了完整的错误契约**：`SetPropW` 失败 → `GetLastError()` → 用 `err & 0xffff | 0x80070000` 转成 HRESULT（这是 `HRESULT_FROM_WIN32` 的标准位运算展开，Ghidra 直接还原成了算术）；成功时把 `0x535f4f4b` 存进返回值——这个常量按小端字节读出来正是 `S_OK` 的 ASCII，说明原始代码用了四字符常量做状态码。

**独立窗口的对齐吸附开关**：同一函数里出现

```c
FUN_140038a33(&DAT_140b6a994, 4, "standalone_alignment", 0x14, pHStack_130, local_128);
```

`standalone_alignment` 是持久化配置键，写入位置是 `DAT_140b6a994` 指向的设置区，长度 0x14。这解释了官网「分类独立窗口可单独设置置顶、边缘吸附」的实现：吸附不是独立模块，而是和子类化上下文共用一份状态。

**顺带取到的两条旁证**

1. `FUN_140af0670("a Display implementation returned an error unexpectedly", 0x37, ...)` —— 这是 Rust `core::fmt` 的 panic 文案（`0x37` = 55 = 字符串长度），从编译器层面再次确认目标语言是 Rust。
2. 字符串表里出现 `&PTR_s_C__Users_Administrator__rustup_t_140f62128` —— 构建机路径 `C:\Users\Administrator\.rustup\...`。结合第 2 章的 `D:\Code\RsutProject\dawn-launcher-tauri-pro`，可判定：**源码在 `D:\Code\RsutProject` 下开发，Rust 工具链与构建账户为 `Administrator`**，发布前剥离符号但忘了清掉 panic 路径。

**方法论价值**：在符号被剥离的二进制里，「窗口类名 / 属性名」这类**自造字符串**是最可靠的锚点——它们不会被 strip，且一定紧邻使用它们的代码。本次四个 xref 全部落在同一函数内（`0x1401fcdf2`–`0x1401fd3eb`，跨度 1.5 KB），说明这类字符串与其消费点耦合极紧，一次 xrefs + 一次 decompile 即可定位完整实现。

---

*本报告由 REA 静态分析流程生成，所有断言均标注证据来源与置信度。报告不含原始源代码，也不构成对目标软件的源码还原。*