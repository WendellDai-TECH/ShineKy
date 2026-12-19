# ShineKy v0.2.5

修复从托盘唤出主窗口时只闪任务栏、不置顶的问题。

## 窗口置顶

启动时隐藏到托盘后，用快捷键或双击托盘图标唤出主窗口，任务栏图标会亮起，
但窗口本身不置顶——它停在别的窗口后面。

**原因**：`force_foreground` 用 `GetCurrentThreadId()` 取的是**调用者所在的线程**
（键盘钩子线程），而窗口属于 Tauri 主线程。`AttachThreadInput` 因此挂到了错误的
线程上，`SetForegroundWindow` 被系统静默拒绝，只留下任务栏闪烁。

**修复**：
- 改用 `GetWindowThreadProcessId(hwnd)` 取**窗口自己的线程**来做 attach。
- 补上 Windows 的前台权限条件：后台进程只有「拥有最后一次输入事件」时才能抢前台，
  合成一次 Shift 按下/抬起即可满足，按键立即释放、不会有窗口收到它。
- 兜底：若 `SetForegroundWindow` 仍被拒绝，临时置顶 `always_on_top` 再立即取消，
  把窗口拉到最前而不留下置顶状态。
- 已在前台时直接返回，避免无谓的系统调用。

**验证**（Release 包，Vite 已停止）

| 步骤 | visible | isForeground |
|---|---|---|
| 启动后（隐藏在托盘） | False | False |
| 唤出后 | **True** | **True** |

## 安装

下载 `ShineKy-0.2.5-windows-x64.exe`（39.34 MB，便携版，无需安装）。

首次运行会在 `%LOCALAPPDATA%\ShineKy\` 创建数据库。升级前建议先在设置里导出备份。
