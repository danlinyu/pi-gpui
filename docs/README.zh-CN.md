# Pi GPUI

[English](../README.md) | 中文

[pi](https://github.com/earendil-works/pi) 编程智能体的原生 GUI 桌面客户端，用 Rust 和 [GPUI](https://www.gpui.rs)（Zed 编辑器使用的 UI 框架）编写。支持 macOS、Linux 和 Windows（测试版）。没有 Electron，也没有 webview。它通过 RPC 运行你已经安装的 pi，所以你的模型、扩展、技能和会话都和在终端里一样可用。

应用占用磁盘约 25 MB，窗口约 0.4 秒出现，空闲时占用约 75 MB 内存。基于 Electron 的 pi 客户端需要 0.5 到 1.1 秒和 190 到 430 MB（启动时间和内存用 0.1.11 测得，[测试方法](BENCHMARKS.md)）。

[官网](https://pi-gpui.dev) · [下载](https://github.com/bytesbay/pi-gpui/releases/latest) · [插件文档（英文）](PLUGINS.md)

![Pi GPUI：多个项目里的会话同时工作，pi 给 Rust 客户端加上重试，改动显示在 Changes 面板里](demo.gif)

<sub>录屏中的模型回复是预先写好的，方便重复录制。应用本身、文件修改和 `cargo test` 都是真实运行的。</sub>

## 安装

**macOS**（Apple 芯片和 Intel，macOS 13 或更高版本；Intel 版为测试版，目前只在一台 Intel 机器（运行 macOS Tahoe 的黑苹果）上验证过：应用能打开，会话能启动）

```sh
brew install --cask bytesbay/tap/pi-gpui
```

也可以从 [Releases](https://github.com/bytesbay/pi-gpui/releases) 下载 `Pi-GPUI-*-aarch64.zip`（Apple 芯片）或 `Pi-GPUI-*-x86_64.zip`（Intel），把应用拖进「应用程序」。安装包经过 Apple 签名和公证。

**Linux**（x86_64 和 arm64，测试版）

```sh
curl -fsSL https://pi-gpui.dev/install.sh | sh
```

脚本把应用装到 `~/.local/pi-gpui.app`，不需要 root。支持 X11 和 Wayland，需要 glibc 2.35 或更高版本（Ubuntu 22.04、Debian 12、Fedora 36）和 Vulkan 驱动。Linux 上快捷键用 `Ctrl` 代替 `⌘`，设置在 `~/.config/pi-gpui`。目前只在 arm64 虚拟机里的 Ubuntu 24.04 上测试过，遇到问题请在 [#5](https://github.com/bytesbay/pi-gpui/issues/5) 反馈。

**Windows**（x86_64，Windows 10 或更高版本，测试版）

从 [Releases](https://github.com/bytesbay/pi-gpui/releases) 下载 `pi-gpui-*-x86_64-windows.zip`，解压到任意有写权限的位置，运行 `pi-gpui.app\bin\pi-gpui.exe`。安装包还没有代码签名，SmartScreen 会提示一次：点「更多信息」→「仍要运行」。Windows 版是新的，目前只验证过能启动，还没有完整用过，遇到问题请提 issue。

三个系统上应用都会自动更新：新版本下载完成后，标题栏会出现 "Restart to update"。只会安装带有本项目签名的下载文件。想自己决定何时更新，可以把**设置 → 应用更新**（`settings.json` 中的 `auto_update`）设为“先询问”（`ask`）：显示新版本和更新内容，点击后才下载；或设为“关闭”（`off`）：只在你使用“检查更新”时才查找。

需要 pi 1.4 或更高的 1.x 版本。应用会在 `PI_EXECUTABLE`、`PATH` 或登录 shell 中查找 pi（所以 nvm 安装的 pi 也能找到）。

想把终端里正在进行的会话转到应用里，给 pi 加上 `/gpui` 命令：

```sh
pi install npm:pi-gpui
```

`/gpui` 会关闭终端里的 pi，并在 Pi GPUI 中打开同一个会话。其他工具也可以用链接做到：`open "pi-gpui://open?workspace=/项目/路径&session=/会话/文件.jsonl"`（session 可省略）。

## 它能跑 DOOM

插件可以用任何语言编写，并在工具调用里显示实时画面。[这个插件](../examples/plugins/doom)给 pi 加了一个 `doom` 工具：

![在 Pi GPUI 的工具调用里运行 DOOM](doom.gif)

## 功能

- 侧边栏显示项目和各自的 pi 会话。每个打开的会话都运行自己的 pi，切换会话不会中断工作。
- 斜杠命令：pi 扩展的命令、提示模板和技能，以及 `/compact`、`/tree`、`/fork`、`/clone`、`/model`、`/new`、`/name`、`/session`、`/copy`、`/export`。
- 技能可以写在消息的任何位置，也可以一次用多个：在句子中间输入 `/` 就能选择。pi 本身只认消息开头的 `/skill:name`；其余的由应用按同样的方式把技能说明放在消息前面。
- 会话树，支持键盘导航和分支摘要。
- 可以把文件和图片粘贴或拖进输入框，和 pi 终端一样以路径发送。消息和工具结果里的图片会直接显示。
- 从任意一条消息分叉，或者在当前会话里回到那条消息：把鼠标移到消息上就能看到这两个按钮。回到自己的消息时，它会回到输入框供你修改；回到某条回答时，会话从它之后继续。相当于一键 `/tree`，离开的分支仍保留在会话树里。
- 复制整条消息：将鼠标移到消息上，点击右上角时间旁边的复制按钮。你发送的消息复制为文本，不含附件；pi 的回答复制为 Markdown。
- 扩展的提问（`select`、`confirm`、`input`、`editor`）直接在对话中显示：点击、数字键或方向键选择，也可以自己输入答案。
- 任意语言的插件：按钮、快捷键、状态栏、给 pi 的工具，以及工具调用中的实时画面。见 [PLUGINS.md](PLUGINS.md)。
- pi 配置（setups）：每个项目可以使用自己的 pi 和代理文件夹（账号、设置、扩展），例如每个 Claude 订阅一个。在设置里或 settings.json 的 `pi_setups` 中配置，`⌘⇧R` 只重新加载当前项目的会话。
- 每个会话可以单独选择模型和思考级别，不改动 pi 的默认设置。
- Markdown 回答的样式参考 Zed 的 agent 面板，代码有语法高亮，所有文字都可以选中。选区可以跨越回答中的段落、列表、代码和表格，右键点击选区可以把它复制为 Markdown。
- 模型旁边的上下文环：已用上下文和压缩时机、提示缓存命中率和过期时间、订阅额度、会话的 token 总数。
- 压缩会显示在对话中，带 token 数和摘要。
- Ayu Dark 和 Ayu Light 主题，默认跟随系统的浅色或深色模式。
- 界面支持简体中文，另有英语、乌克兰语、白俄罗斯语、波兰语、俄语、德语、西班牙语、法语、巴西葡萄牙语和日语。默认跟随系统语言，也可以在设置里切换；翻译是文本文件，可以自己修改或添加语言，见 [docs/LANGUAGES.md](LANGUAGES.md)。
- 会话可以重命名、隐藏、关闭（⌘W 停止它的 pi，会话保留）或删除（移到废纸篓）。
- pi 和扩展的更新显示在 pi 版本旁边，并说明应用是否支持新的 pi。只有你点击时才会用 pi 自己的 `pi update` 更新。把鼠标移到 pi 版本上，会出现重新检查更新的按钮。

## 快捷键

| 按键 | 操作 |
|---|---|
| `⌘N` | 新会话 |
| `⌘,` | 设置 |
| `⌘O` | 添加项目 |
| `⌘+` / `⌘−` / `⌘0` | 放大、缩小或恢复聊天文字（消息和代码一起）；保存在 `settings.json` |
| `⌘1` … `⌘9` | 切换到第 n 个标签：会话、文件、搜索或设置（按住 `⌘` 显示编号）。拖动标签可调整顺序 |
| 按住 `⌘` | 每个项目都显示 `+`（新建会话），会话行一键删除；Windows 和 Linux 上按住 `Ctrl` |
| `⌘⇧R` | 重新加载当前项目打开的会话；`⌥⌘R` 重新加载所有项目的会话，包括其他机器上的；只重新加载一个会话，用侧边栏里该会话菜单中的“重新加载” |
| `⌘B` / `⌘R` | 显示或隐藏左侧 / 右侧面板 |
| `⌘⇧T` | 会话树 |
| `⌘⇧C` | 压缩上下文（也可点上下文圆环旁的按钮） |
| `⌘⇧M` | 模型和思考级别 |
| `⌘⇧E` | 展开或折叠步骤详情 |
| `↩` / `⇧↩` | 发送 / 换行（pi 工作时发送会引导它） |
| `↑` / `↓` | 在空的输入框中逐条调出你在本会话里发过的消息，与 pi 终端相同 |
| `Esc` | 停止运行 |
| `/` | 命令菜单 |

## 设置

`~/Library/Application Support/pi-gpui/settings.json` 是唯一的配置来源。保存后立即生效，所以你或 pi 都可以直接编辑它；设置页（`⌘,`）写的是同一个文件，并保留注释。

开发、签名和兼容性说明见[英文 README](../README.md)。

## 相关项目

[RELATED_PROJECTS.md](RELATED_PROJECTS.md)

## 许可证

MIT
