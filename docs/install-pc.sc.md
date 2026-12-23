[English](install-pc.md) · [日本語](install-pc.ja.md) · **简体中文** · [Deutsch](install-pc.de.md) · [Français](install-pc.fr.md) · [Español](install-pc.es.md) · [Italiano](install-pc.it.md)

[← README](../README.sc.md)

# 安装 PC 音频设备

**Frame Audio Link** 是装在串流用 PC 上的 SteamVR 插件。它最多为 PC 添加八个音频设备。要哪些、叫什么名字，都由你决定：

| PC 上的名称 | 用途 |
|---|---|
| **B1 Steam Streaming Mic** … **B4 Steam Streaming Mic** | 麦克风，传来头显上混音器的 B1–B4。 |
| **PC1 Steam Streaming Out** … **PC4 Steam Streaming Out** | 输出。在这里播放的声音可以在混音器中作为通道 PC1–PC4 添加。 |

B1 或 PC1 后面的部分可以自己取，例如 **B1 Discord** 或 **PC1 Game**。头显上的混音器会显示相同的名称。

Steam 自带的 **Steam Streaming Microphone** 和 **Steam Streaming Speakers** 保持不变。

## 开始之前

- 头显上装有 Frame Audio Mixer 2.3 或更新版本（见[安装](../README.sc.md#-安装)）。
- PC 上装有 SteamVR，并且到 Steam Frame 的无线串流可以正常使用。

## Windows

1. 从[下载页面](https://frame-audio-mixer.marcus-universe.com/download.html)或[最新版本](https://github.com/marcus-universe/frame-audio-mixer/releases/latest)下载 **Frame Audio Link Setup**（`frame-audio-link-setup-<version>-windows-x86_64.exe`）并运行。该文件没有签名，Windows SmartScreen 可能会提示：选择**更多信息**，再选**仍要运行**。
2. 选择需要几个麦克风和几个输出，并输入名称。关闭的设备不会出现在 Windows 中。
3. 按**安装**。Windows 会请求一次管理员权限。这一步会创建设备。

**以后修改：**从开始菜单打开 **Frame Audio Link Setup**。它会显示已有的设备，包括旧版本创建的。重命名、关闭或重新打开它们，然后按**应用更改**。关闭的设备只是被禁用，不会被删除，重新打开后应用又能找到它。

不用安装程序，也可以在 PowerShell 中运行（全部八个设备，或之前选择的设备）：

```powershell
irm https://frame-audio-mixer.marcus-universe.com/get-windows | iex
```

程序安装在 `%LOCALAPPDATA%\Programs\FrameAudioLink`。

- 这些设备是 Steam 已安装的两个音频驱动的额外实例，不会安装新的驱动。
- Steam 会在第一次使用 Remote Play 或无线 VR 串流时安装它的驱动。如果安装程序提示缺少驱动，请先串流一次，再重新运行。
- 如果 Windows 把某个新设备设为默认，安装程序会恢复你原来的默认设备。

即使关闭 SteamVR，这些设备也会保留。

## Linux

支持 Ubuntu 22.10 或更新版本、Fedora 和 Arch。声音服务器必须是 PipeWire。用下面的命令检查：

```sh
pactl info | grep "Server Name"
```

应显示 `PulseAudio (on PipeWire …)`。Ubuntu 22.04 仍使用 PulseAudio，不受支持。在 Arch 上，如果缺少 `pipewire-pulse` 和 `wireplumber`，请先安装。

以普通用户安装，不需要 `sudo`：

```sh
curl -fsSL https://frame-audio-mixer.marcus-universe.com/get-linux | sh
```

程序安装在 `~/.local/bin/frame-audio-link`。在 Linux 上，这八个设备是 PipeWire 节点：只在插件运行时存在，也就是 SteamVR 运行期间。不会在声音系统中安装任何东西。

在 Linux 上为设备命名或去掉其中一些的方法，见 [PC audio link](pc-link.md#names-on-linux)（英文）。

## 在 SteamVR 中启用

安装程序会把插件登记为启动应用。请确认它已启用：**SteamVR → 设置 → 启动/关闭 → 选择启动时的叠加应用 → Frame Audio Link**。

之后仪表板上会有 **Audio Link** 标签页。它显示是否找到了头显，并为八路串流各提供一个开关。关闭的串流不占用带宽。

## 使用

- **从头显到 PC**：在混音器中把麦克风或某个通道路由到 B1–B4。在 PC 上，任何应用（Discord、OBS、游戏）都可以选择 **B1 Steam Streaming Mic** … **B4 Steam Streaming Mic** 作为麦克风。
- **从 PC 到头显**：在 PC 上让应用输出到 **PC1 Steam Streaming Out** … **PC4 Steam Streaming Out**。在混音器中按 **+**，在“正在运行”下选择 **PC1** … **PC4**。

## 检查

- **Windows**：设备会出现在声音控制面板（`mmsys.cpl`）中。在终端运行 `frame-audio-link devices status` 也会列出它们。
- **Linux**：插件运行期间，`pactl list short sources` 和 `pactl list short sinks` 会显示 `frame_link_b1` … 和 `frame_link_pc1` …。
- **叠加层一直显示“正在搜索”**：在 Steam Frame 上开始无线串流，并在那里打开 Frame Audio Mixer。头显只响应它正在串流的那台 PC。
- **叠加层提示缺少设备**：在 Windows 上打开 **Frame Audio Link Setup**，按**应用更改**。

日志在 Windows 上位于 `%APPDATA%\frame-audio-link\frame-audio-link.log`，在 Linux 上位于 `~/.config/frame-audio-link/frame-audio-link.log`。

## 卸载

- **Windows**：打开 **Frame Audio Link Setup** 并按**卸载**，或使用**设置 → 应用 → 已安装的应用**。它会移除音频设备、SteamVR 条目和程序。zip 压缩包中的 **uninstall.cmd** 作用相同。
- **Linux**：运行压缩包中的 `./install-linux.sh --uninstall`。

链接的工作原理见 [PC audio link](pc-link.md)（英文）。
