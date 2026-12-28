# Pi GPUI in Simplified Chinese. The source of every text is en.ftl next to this file;
# a text that is missing here is shown in English.
#
# Keep the ids and the { $names } as they are. Shortcuts are written the macOS
# way (⌘⇧R); on Linux and Windows the app shows them as Ctrl+Shift+R.

# The name of this language, in the language itself.
language-name = 简体中文

## The menu bar

menu-about = 关于 Pi GPUI
menu-check-for-updates = 检查更新…
menu-settings = 设置…
menu-services = 服务
menu-hide = 隐藏 Pi GPUI
menu-hide-others = 隐藏其他
menu-show-all = 全部显示
menu-quit = 退出 Pi GPUI
menu-file = 文件
menu-new-session = 新建会话
menu-close-session = 关闭会话
menu-reload-sessions = 重新加载项目的会话
menu-reload-all-sessions = 重新加载所有会话
menu-add-project = 添加项目…
menu-search-sessions = 搜索会话…
menu-edit = 编辑
menu-undo = 撤销
menu-redo = 重做
menu-cut = 剪切
menu-copy = 复制
menu-paste = 粘贴
menu-select-all = 全选
menu-find = 查找…
menu-find-next = 查找下一个
menu-find-previous = 查找上一个
menu-view = 显示
menu-left-panel = 左侧面板
menu-right-panel = 右侧面板
menu-files = 文件
menu-changes = 更改
menu-session-tree = 会话树
menu-change-model = 切换模型
menu-toggle-details = 展开或折叠步骤详情
menu-bigger-text = 放大文字
menu-smaller-text = 缩小文字
menu-default-text-size = 默认文字大小
menu-enter-full-screen = 进入全屏幕
menu-window = 窗口
menu-minimize = 最小化
menu-zoom = 缩放

## The title bar

titlebar-working = 运行中
titlebar-ready = 就绪
titlebar-stopped = 已停止
titlebar-settings = 设置
titlebar-search = 搜索
titlebar-session-tree = 会话树
titlebar-collapse-step-details = 折叠步骤详情
titlebar-expand-step-details = 展开步骤详情
titlebar-settings-and-more = 设置及更多
titlebar-left-panel = 左侧面板
titlebar-right-panel = 右侧面板
titlebar-downloading = 正在下载 { $version }
titlebar-restart-to-update = 重启以更新
titlebar-downloaded = Pi GPUI { $version } 已下载
titlebar-dismiss = 忽略
titlebar-minimize = 最小化
titlebar-restore = 还原
titlebar-maximize = 最大化
titlebar-close = 关闭

## The side panels

panel-projects = 项目
panel-files = 文件
panel-changes = 更改

## Tabs and the sidebar

hub-empty-no-projects = 添加一个项目文件夹即可开始
hub-empty-no-session = 在左侧选择一个会话，或新建一个
hub-add-project = 添加项目
hub-new-session = 新建会话
hub-close-question = 关闭“{ $title }”？
hub-close-about = pi 仍在这个会话中工作。关闭会话会停止运行，会话本身会保留。
hub-close = 关闭
hub-stop-pi = 停止 pi
hub-stop-question = 停止“{ $title }”中的 pi？
hub-stop = 停止
hub-cancel = 取消
hub-projects-not-saved = 无法保存项目列表：{ $error }
hub-close-all-sessions = 关闭所有会话
hub-settings = 设置
hub-close-settings = 关闭设置
hub-close-session = 关闭会话
hub-close-file = 关闭文件
hub-search-sessions = 搜索会话
# The menu of a side panel.
hub-move-to-the-left = 移到左侧
hub-move-to-the-right = 移到右侧
hub-hide-panel = 隐藏面板
hub-check-for-updates = 检查更新
hub-about = 关于 Pi GPUI
hub-quit = 退出
hub-reload-project = 重新加载这个项目的会话
hub-remove-while-running = 正在运行：请先停止
hub-remove-project = 从列表中移除
hub-hide-hidden-sessions = 收起已隐藏的会话
hub-no-sessions-yet = 还没有会话
hub-loading-sessions = 正在加载会话…
# The "…" button on a session of the sidebar.
hub-more = 更多
# The eye button on a session of the sidebar.
hub-show-hidden-toggle = 显示
hub-hide-toggle = 隐藏
hub-move-to-trash = 移到废纸篓
hub-rename = 重命名
hub-show-session = 显示会话
hub-hide-session = 隐藏会话
hub-delete-menu = 删除…
hub-session-name = 会话名称
hub-pi-not-ready = pi 还没准备好，请稍后再试。
# { $holder } is the name of another program, or the text of hub-another-app.
hub-rename-open-elsewhere = 这个会话已在{ $holder }中打开。请在那里重命名，或先把它关闭。
hub-could-not-rename = 无法重命名会话：{ $error }
hub-close-all-about = 关闭会停止运行，会话本身会保留。
hub-close-all = 全部关闭
hub-delete-question = 删除“{ $title }”？
hub-delete-about = 会话文件会移到废纸篓，之后仍可从那里恢复。
hub-delete-confirm = 删除
hub-delete-open-elsewhere = 这个会话已在{ $holder }中打开。请先在那里关闭它。
hub-could-not-delete = 无法删除会话：{ $error }
hub-hidden-sessions = { $count } 个隐藏的会话
hub-close-all-question = pi 正在 { $count } 个会话中工作。仍要全部关闭吗？

## Notices and questions of the window

hub-up-to-date = Pi GPUI { $version } 已是最新版本。
hub-update-ready = Pi GPUI { $version } 已就绪：请点按标题栏中的“重启以更新”。
hub-update-available = Pi GPUI { $version } 可以更新了：点按左侧面板底部的提示，查看更新内容并下载。
hub-update-failed = 更新失败：{ $error }
hub-updated = 已更新到 Pi GPUI { $version }（原版本 { $previous }）。
hub-restart-question = pi 仍在工作。仍要重启吗？
hub-restart-about = 正在进行的工作会停止，会话本身已保存。
hub-restart = 重启
hub-reload = 重新加载
hub-plugin-needs-session = 请先打开一个会话：插件没有地方插入文本。
# A pi-gpui:// link that points to a folder that is gone.
hub-link-no-project = 无法打开 { $url }：没有这个项目文件夹。
# The button of the folder picker.
hub-add = 添加
hub-picker-failed = 无法打开文件夹选择器：{ $error }
hub-project-still-running = “{ $project }”中仍有工作在运行。请先停止，再移除项目。
hub-add-a-project-first = 请先添加一个项目。
hub-another-app = 其他应用
hub-open-elsewhere = 这个会话已在{ $holder }中打开。请先在那里关闭它：pi 不会防止两个程序同时写入同一个会话文件。
hub-pi-being-checked = 仍在检查 pi，请稍后再试。
hub-pi-not-ready-steps = pi 还没准备好：请查看主区域中的步骤。
hub-reload-question = pi 正在 { $count } 个会话中工作。仍要重新加载吗？
hub-reloaded = 已重新加载 { $count } 个会话。

## When pi is missing, too old or too new

setup-checking-pi = 正在检查 pi…
# The chip at the bottom of the sidebar.
setup-chip-not-installed = 未安装 pi
setup-chip-did-not-start = pi 未能启动
setup-chip-update-needed = pi { $version } · 需要更新
setup-chip-not-supported = pi { $version } · 暂不支持
setup-install-title = 安装 pi 即可开始
setup-install-about = Pi GPUI 是 pi 编程智能体的窗口。pi 只需安装一次，模型、扩展和会话都与终端共用。
setup-update-title = 更新 pi
setup-update-about = 已安装 pi { $version }。本应用需要 pi { $needed } 或更高版本。
setup-newer-title = pi { $major }.{ $minor } 比本应用新
setup-newer-about = 这个版本的 Pi GPUI 支持 pi { $major }.x。更新版本的应用可能支持 pi { $installed }。
setup-failed-title = 无法启动 pi
setup-failed-about = 找到了 pi，但 `pi --version` 没有响应。
setup-copy = 复制
setup-check-again = 再次检查
setup-checks-on-return = 回到应用时也会再次检查
# Above a command to copy.
setup-installer = 安装脚本
setup-npm = 或使用 npm（Node.js 22.19+）
setup-pi-documentation = pi 文档
setup-unusual-place = 安装在不常见的位置？请把 PI_EXECUTABLE 设为它的路径，然后重新打开应用。
setup-run-in-a-terminal = 在终端中运行
setup-update-with-npm = 是用 npm 安装的？请再运行一次 npm install 命令。
setup-found = 找到 { $program }
setup-check-for-updates = 检查更新
setup-check-pi-again = 再次检查 pi
setup-found-version = 在 { $program } 找到 pi { $version }
setup-error = 错误
setup-needs-node = pi 需要同一 PATH 中有 Node.js 22.19 或更高版本。

## Chat

chat-message-placeholder = 给 pi 发消息…
# The name of a pasted picture in the message field.
attachment-image = 图片 { $number }
chat-link-checking = 正在检查 { $session }
chat-link-open = 打开 { $session }
chat-link-project-missing = 项目 { $project } 不在侧边栏中
chat-link-add-project = 这个会话属于 { $folder }。把该项目添加到侧边栏，就能在这里打开它。
chat-link-current = 这就是你当前所在的会话
chat-new-session = 新建会话
chat-could-not-start = 无法启动 { $program }：{ $error }
chat-pi-is-not-connected = pi 未连接
chat-unrecognized-line-from-pi = 无法识别 pi 的输出：{ $line }
chat-run-stopped = 运行已停止。
chat-retry = 重试 { $attempt }/{ $attempts }：{ $error }
chat-retries-did-not-help = 重试无效
chat-compaction-failed = 压缩失败
chat-extension-error = 扩展 { $extension } 出错：{ $error }
chat-unknown-error = 未知错误
chat-go-back-not-in-tree = 无法跳转：这条消息不在 pi 的会话树中。
# What /session prints. { $context } is one of the two lines after this one.
chat-info =
    会话：{ $file }
    消息：你发了 { $from_you } 条，回答 { $answers } 条，工具调用 { $tool_calls } 次。
    Token：输入 { $input }，输出 { $output }，缓存读取 { $cache_read }。
    费用：${ $cost }。
    { $context }
chat-info-not-saved = 尚未保存
chat-info-context = 上下文：{ $tokens } / { $window }（{ $percent }%）。
chat-info-context-unknown = 上下文：下一次回答后才能知道。
chat-copied-the-last-answer = 已复制最后一条回答。
chat-nothing-to-copy = 还没有可复制的回答。
chat-exported-to = 已导出到 { $path }
chat-wait-to-clone = 请等 pi 空闲后再克隆。
chat-name-usage = 用法：/name <新的会话名称>
chat-wait-to-compact = 请等 pi 完成后再压缩。
chat-wait-to-move = 请等 pi 空闲后再在会话树中跳转。
chat-move-needs-extension = 在会话树中跳转需要本应用的 pi 扩展，但它无法写入应用数据文件夹。
chat-fork-not-a-point = 无法分叉：pi 没有把这条消息列为分叉点。
chat-fork-cancelled = 有扩展取消了分叉。
chat-search-models = 搜索模型…
chat-unknown-status = 状态未知
chat-pi-exited = pi 已退出（{ $status }）。
chat-status-forking = 正在分叉…
chat-status-moving = 正在会话树中跳转…
chat-status-compacting = 正在压缩上下文…
chat-status-loading = 正在加载历史…
chat-status-sending = 正在发送…
chat-status-waiting = 正在等待你的回答…
chat-status-running = 正在运行 { $tool }…
chat-status-writing = 正在输出…
chat-status-thinking = 正在思考…
chat-status-working = 正在工作…
chat-model = 模型
chat-restart-pi = 重启 pi
chat-steering-message = 引导消息
chat-live-log = 实时日志
chat-full-log = 完整日志
chat-summary-branch = 你所离开的分支的摘要
chat-summary-compacted = 上下文已压缩
chat-summary-stopped = 压缩已停止
chat-summary-failed = 压缩失败：{ $reason }
chat-summary-tokens = { $before } → { $after } token
chat-summary-from-tokens = 原有 { $before } token
chat-fork-from-this-message = 从这条消息分叉
chat-fork-after-this-turn = 在这一轮之后分叉
chat-go-back-to-message = 回到这条消息并编辑
chat-go-back-to-this-answer = 回到这条回答
chat-loading-models = 正在加载模型…
chat-no-models-match = 没有匹配的模型
chat-thinking-level = 思考
chat-change-model = 切换模型
chat-to-stop = 停止
# Next to the keys, like "to stop": the message waits until pi is done.
chat-to-queue = 加入队列
chat-steer-the-run = 引导当前运行
chat-queued-header = 排队中 ({ $count })
# After a run was stopped or failed: nothing is sent by itself until then.
chat-queue-held = 排队中 ({ $count })，将在你的下一条消息之后发送
chat-queue-steer-now = 立即插话引导
chat-queue-send-now = 立即发送
chat-queue-edit = 编辑排队消息
chat-queue-remove = 从队列移除
chat-send = 发送
chat-bash-already-running = 已有一条 Shell 命令正在运行，请先按 Esc 停止。
chat-bash-cancelled = 命令已取消。
chat-bash-exit-code = 退出代码 { $code }
chat-run-shell-command = 运行 Shell 命令
chat-shell-input = Shell 命令，pi 能看到输出
chat-shell-input-private = Shell 命令，pi 看不到
chat-stop = 停止
chat-compact-context = 压缩上下文
chat-attach-files = 附加文件或文件夹
chat-attach-prompt = 附加
chat-loading-session-history = 正在加载会话历史…
chat-ready = 就绪
# $key is the key that sends, like "Enter" or "⌘↩".
chat-empty-hint = 在下方描述任务，按 { $key } 发送给 pi。
chat-provider-error = 提供商出错
chat-response-interrupted = 回答已中断。
chat-hide-output = 隐藏输出
chat-show-output = 显示输出
chat-hide-details = 隐藏详情
chat-show-details = 显示详情
chat-show-in-full = 查看完整内容
chat-hide-summary = 隐藏摘要
chat-show-summary = 显示摘要
chat-hide-thought = 隐藏思考
chat-show-thought = 显示思考
chat-open-file = 打开文件
# Under the first lines of a tool's output.
chat-more-lines = … 还有 { $count } 行
# Above the last lines of a tool's output.
chat-earlier-lines = … 前面还有 { $count } 行
# How fast an answer was written: "48 tok/s", "1.2k tokens in 25.7 s".
chat-speed-rate = { $rate } token/秒
chat-speed-detail = { $seconds } 秒输出 { $tokens } token
chat-copy-code = 复制代码
chat-copy-as-markdown = 复制为 Markdown
chat-copy-message = 复制消息
# Inside "Retry 2/3: …" when pi gives no reason.
chat-provider-error-short = 提供商出错

## Chat: the command menu, the session tree and the context ring

chat-select = 选择
chat-complete = 补全
chat-run = 运行
chat-add-the-skill = 添加技能
chat-add-the-file = 添加文件
chat-loading-files = 正在加载文件…
chat-close = 关闭
chat-loading-the-session-tree = 正在加载会话树…
chat-tree-empty = 这里还是空的：请先发送一条消息。
chat-your-message = 你的消息
chat-answer = 回答
chat-compaction-summary = 压缩摘要
chat-branch-summary = 分支摘要
chat-session-tree = 会话树
# Under the title: "12 entries, 2 branch points".
chat-tree-summary = { $entries ->
   *[other] { $entries } 条记录
}，{ $branches ->
    [0] 没有分支
   *[other] { $branches } 个分支点
}
chat-move = 移动
chat-branches = 分支
chat-go-here = 跳到这里
chat-go-here-summarize = 跳到这里，并为离开的分支生成摘要
chat-fork-into-a-new-session = 分叉为新会话
chat-context-compacted = 上下文已压缩
chat-branch-summary-of = 分支摘要：{ $text }
# Who wrote an entry of the tree.
chat-tree-you = 你
# A mark on the entry of the tree the session is at.
chat-tree-current = 当前
chat-context-used = 上下文已用 { $percent }%
chat-context-usage = 上下文用量
chat-context-used-of = 已用 { $percent }% · { $tokens } / { $window } token
chat-context-known-later = 下一次回答后才能知道 · { $window } token
chat-unknown-for-this-model = 这个模型的数值未知
chat-compacts-automatically-at = 用到 { $percent }% 时自动压缩
chat-automatic-compaction-is-off = 自动压缩已关闭
chat-context-window = 上下文窗口
chat-last-turn = 上一轮
chat-cache-share = { $percent }% 来自缓存
chat-expires-in = 过期倒计时
# Instead of the time left, in "Expires in".
chat-cache-expired = 已过期
chat-prompt-cache = 提示词缓存
chat-plan-limits = 套餐限额
# { $time } is one of the "until" texts below: "3 hr 25 min".
chat-resets-in = { $time }后重置
# { $limit } is one of the "limit" texts below: "weekly limit".
chat-limit-used = { $limit }已用 { $percent }%
chat-last-answer = 最后一条回答
chat-speed = 速度
chat-written = 输出
chat-this-session = 本会话
chat-input-output = 输入 / 输出
chat-cache-read-write = 缓存读取 / 写入
chat-cost = 费用
chat-subscription = 订阅

## Chat: the commands after "/"

# Where a command of the menu comes from, shown next to it.
slash-source-app = 应用
slash-source-extension = 扩展
slash-source-prompt = 提示词
slash-source-skill = 技能
# What a command takes after its name: square brackets when it also runs
# without it.
slash-arguments-instructions = [说明]
slash-arguments-provider = [提供商]
slash-arguments-name = <名称>
slash-compact = 总结较早的历史，腾出上下文
slash-tree = 浏览会话树并跳到其他位置
slash-fork = 从你的某条消息分叉出新会话（会打开会话树）
slash-clone = 把这个会话复制为新会话
slash-model = 切换模型
slash-login = 让 pi 登录模型提供商
slash-logout = 让 pi 退出模型提供商
slash-new = 新建会话
slash-name = 重命名这个会话
slash-session = 显示会话信息、用量和费用
slash-copy = 复制最后一条回答
slash-export = 把会话导出为 HTML

## Chat: a question from pi or a plugin

# In the message field while a question waits for typed text.
dialog-answer-placeholder = 输入你的回答。按 Enter 发送，按 Esc 取消。
dialog-yes = 是
dialog-no = 否
dialog-answer-below = 请在下方的消息框中回答
dialog-empty-answer = （空回答）
dialog-cancelled = 已取消
dialog-closed = 已不再等待回答
# What the keys under a question do: "↑↓ choose", "Enter answer", "Esc cancel".
dialog-key-choose = 选择
dialog-key-answer = 回答
dialog-key-send = 发送
dialog-key-cancel = 取消
dialog-or-type = 也可以在下方输入编号或自己的回答
dialog-pi-is-asking = pi 正在提问
dialog-pi-asked = pi 提问过

## Chat: the full output of a command

log-lines = { $count } 行
log-loading = 正在加载完整日志…
log-file-gone = 完整日志已不存在（{ $error }）；这里是 pi 返回的内容。
log-showing-the-end = 显示最后 16 MB；日志文件中还有 { $megabytes } MB。
log-live = 实时：最新的输出（pi 最多发送 2000 行或 50 KB）。命令结束后，完整日志会在这里打开。
log-cut-and-gone = pi 截断了这段输出，而完整日志文件已不存在。
log-no-output-yet = 还没有输出…
log-no-output = 没有输出。
log-copy-the-log = 复制日志
log-call = 调用
log-output = 输出
log-copy-the-call = 复制调用内容
log-open-in-editor = 在编辑器中打开
log-close = 关闭

## Chat: links to other sessions in a tool call

# A short reason next to a link that cannot be opened, then the long one for
# its tooltip.
link-file-not-found = 找不到文件
link-file-not-found-long = { $file } 不存在。
link-unreadable = 无法读取
link-unreadable-long = 无法读取 { $file }：{ $error }。
link-not-a-session = 不是 pi 会话
link-not-a-session-long = { $file } 不是 pi 的会话文件。

## Plugins

plugin-show = 显示
plugin-hide = 隐藏
plugin-cancel = 取消
# What the keys under a plugin's question do: "Enter submit", "Esc cancel".
plugin-key-submit = 提交
plugin-key-next = 下一步
plugin-key-cancel = 取消
plugin-key-move = 移动
plugin-key-toggle = 切换
plugin-key-pick = 选择
# Under a field for a secret such as an API key.
plugin-secret-note = 只会交给插件，不会发给模型，也不会出现在聊天中
plugin-next = 下一步
plugin-back = 上一步
# On a view a plugin draws in a tool call, such as a game.
plugin-playing-elsewhere = 正在较新的消息中运行
plugin-release-keyboard = 按 Esc 释放键盘
plugin-click-to-play = 点按开始
plugin-starting = 正在启动 { $title }…
plugin-type-your-answer = 输入你的回答
plugin-other = 其他
plugin-already-loaded = 插件 { $id } 已加载；已跳过 { $folder } 中的副本。
plugin-not-loaded = 未加载的插件：{ $errors }
plugin-input = 输入
plugin-secret-placeholder = 粘贴或输入内容
plugin-submit = 提交
plugin-unavailable = 插件“{ $name }”不可用：{ $error }
plugin-no-messages = 插件“{ $name }”不接受消息：{ $error }
plugin-could-not-start = 无法启动插件“{ $name }”：{ $error }
plugin-stopped = 插件“{ $name }”因出错而停止。{ $details }

## Search in sessions

search-placeholder = 搜索会话…
search-match-case = 区分大小写
search-match-whole-words = 全词匹配
search-use-regular-expression = 使用正则表达式
search-invalid-regular-expression = 正则表达式无效：{ $error }
search-about = 搜索侧边栏中所有项目的会话里你写的内容和 pi 的回答。不搜索工具输出。
search-no-matches = 没有匹配项
# { $matches } and { $sessions } are numbers that pick the form; { $shown } is
# { $matches } written for reading: "1,204".
search-found = 在 { $sessions } 个会话中找到 { $shown } 处匹配
# { $found } is the text above.
search-found-truncated = { $found }。已在 { $limit } 处停止：请缩小搜索范围以查看其余结果
search-matches = { $shown } 处匹配
search-searching = 正在搜索
search-more-lines = 这个会话中还有其他匹配的行；打开它即可查看。
# The title of the search.
search-title = 搜索会话
search-close-search = 关闭搜索
search-regex-too-big = 正则表达式过大
search-untitled-session = 未命名会话

## Find in the session (⌘F): a bar over the messages

find-placeholder = 在此会话中查找…
find-no-matches = 无匹配
find-previous = 上一个匹配
find-next = 下一个匹配
find-close = 关闭

## The Changes panel

changes-modified = 已修改
changes-added = 已添加
changes-deleted = 已删除
changes-renamed = 已重命名
changes-untracked = 未跟踪
changes-renamed-from = 由 { $path } 重命名
# Above the list: "3 files  +12 −4".
changes-files = { $count } 个文件
changes-more-lines = 还有 { $count } 行未显示
changes-binary-file = 二进制文件
changes-no-text-changes = 没有文本更改
changes-no-session = 打开一个会话，即可查看其项目的更改。
changes-reading-git-diff = 正在读取 git diff…
changes-not-a-repository = 这个项目不是 git 仓库。
changes-git-diff-failed = git diff 失败：{ $error }
changes-none = 与 HEAD 相比没有更改。
changes-title = 工作区与 HEAD 的差异
changes-refresh = 刷新
changes-unified = 统一
changes-split = 分栏
changes-split-needs-room = 面板太窄，无法分两栏显示
changes-could-not-run-git = 无法运行 git：{ $error }
changes-git-exited-with = git 已退出：{ $status }
changes-review-add-comment = 在此行添加审查意见
changes-review-clear = 清空所有审查意见
changes-review-comment-placeholder = 输入要发送给智能体的审查意见…
changes-review-count = { $count } 条审查意见
changes-review-delete = 删除意见
changes-review-edit = 编辑意见
changes-review-save = 保存
changes-review-send = 发送给智能体

## The Files panel

files-reveal-in-finder = 在访达中显示
files-show-in-file-manager = 在文件管理器中显示
files-no-session = 打开一个会话，即可查看其项目的文件。
files-could-not-read = 无法读取文件夹：{ $error }
files-empty = 这个文件夹是空的。
files-refresh = 刷新
files-open-in-editor = 在编辑器中打开
files-add-to-message = 添加到消息
files-copy-relative-path = 复制相对路径

## The file viewer

file-loading = 正在加载…
file-empty = 这个文件是空的。
file-binary = 二进制文件，不在此显示。
file-too-large = 这个文件大于 { $megabytes } MB，太大而无法在此显示。
file-read-failed = 无法读取文件：{ $error }
file-image-failed = 无法显示图片：{ $error }
file-image-too-large = 这张图片太大，无法在此显示。
file-preview = 预览
file-source = 源码
file-wrap = 自动换行
file-wrap-hint-on = 长行会自动换行
file-wrap-hint-off = 长行可横向滚动
file-edit = 编辑
file-edit-hint = 编辑此文件
file-edit-too-large = 超过 100 KB 的文件无法在此编辑
file-edit-not-utf8 = 此处只能编辑 UTF-8 文本
file-edit-done = 完成
file-save = 保存
file-save-hint = 保存文件
file-save-failed = 无法保存：{ $error }
file-unsaved = 有未保存的修改
file-disk-changed = 在你编辑期间，磁盘上的文件已更改。
file-disk-gone = 文件已从磁盘删除。你的文本仍保留在这里。
file-disk-load = 加载文件
file-disk-overwrite = 覆盖
file-close-dirty-question = 保存对 { $name } 的修改？
file-close-dirty-about = 不保存的话，修改将会丢失。
file-close-discard = 不保存
file-changes-count = ±{ $count }
file-changes-count-hint = 跳转到自 HEAD 起的下一处更改
file-find-placeholder = 在此文件中查找…
file-find-count = { $current } / { $total }
file-find-count-more = { $current } / { $total }+
# { $count } is a number that picks the form; { $shown } is { $count }
# written for reading: "1,204".
file-status-lines = { $shown } 行
file-status-chars = { $shown } 个字符
file-status-eol-mixed = 混合换行符
# The size of the file in the footer of a file tab. { $size } is the number
# in that unit: "512", "1.5".
file-status-bytes = { $size } B
file-status-kilobytes = { $size } KB
file-status-megabytes = { $size } MB
file-status-gigabytes = { $size } GB

## Settings

settings-no-such-theme = 主题文件夹中没有主题“{ $name }”；改为跟随系统外观。
settings-could-not-save = 无法保存：{ $error }
settings-not-an-object = 文件必须包含一个 JSON 对象
settings-theme-file-empty = "themes" 中没有主题
settings-theme-needs-background = 需要 "background" 颜色（或 "style": {"{"}"editor.background"{"}"}）
# A value typed into a setting of a plugin. { $setting } is its title.
settings-does-not-fit = “{ $text }”不符合“{ $setting }”的要求。
settings-theme-not-loaded = 主题未加载：{ $error }
settings-width-standard = 标准
settings-width-wide = 宽
settings-width-full = 全宽
settings-new-theme = 新建主题
settings-could-not-create-a-theme = 无法创建主题：{ $error }
settings-open-the-themes-folder = 打开主题文件夹
# The buttons around a text size.
settings-smaller = 缩小
settings-larger = 放大
settings-title = 设置
settings-about = 保存在 { $file }。一切以这个文件为准：可以手动编辑，也可以让智能体修改，保存后应用会立即生效。
settings-open-settings-json = 打开 settings.json
settings-file-unreadable = 无法读取 settings.json，继续使用之前的设置：{ $error }
settings-model-providers = 模型提供商
settings-language = 语言
settings-language-about = 界面语言。“跟随系统”会使用设备的语言。pi 和模型输出的内容不会被翻译。
# The first choice of the language: follow the system.
settings-language-system = 跟随系统
settings-your-languages = 自定义语言
settings-your-languages-about = { $folder } 中的 Fluent 文件。以新语言命名的文件（例如 de.ftl）会添加该语言；以上面某种语言命名的文件会修改它的文本。保存后立即生效。
settings-new-language = 新建语言
settings-could-not-create-a-language = 无法创建语言文件：{ $error }
settings-open-the-languages-folder = 打开语言文件夹
settings-appearance = 外观
settings-theme-palette = 主题配色
settings-theme-palette-about = 界面和代码的内置配色。
settings-theme-mode = 主题模式
settings-mode-system = 跟随系统
settings-mode-light = 浅色
settings-mode-dark = 深色
settings-theme-mode-about = “跟随系统”会使用设备的浅色或深色外观。
settings-your-themes = 自定义主题
settings-your-themes-about = { $folder } 中的 JSON 文件。六种颜色就够了；Zed 主题也能用。保存后立即生效。
settings-chat-width = 聊天宽度
settings-chat-width-about = 消息和消息框最宽 { $width } px。其他宽度可以在 settings.json 中设置。
settings-chat-width-full-about = 消息和消息框占满整个窗口宽度。
settings-scrollbar = 滚动条
settings-scrollbar-about = “跟随系统”会按设备设置显示：macOS 上按“显示滚动条”设置，Windows 和 Linux 上始终显示。
settings-scrollbar-system = 跟随系统
settings-scrollbar-always = 始终
settings-scrollbar-never = 从不
settings-file-tabs = 文件标签页
settings-file-tabs-about = 从文件面板打开的文件显示在哪里。
settings-file-tabs-tabs = 标签页
settings-file-tabs-pane = 侧边窗格
settings-send-key = 发送消息的按键
settings-send-key-about = “与 pi 相同”使用 pi 文件夹中 keybindings.json 的按键。使用组合键时，Enter 换行。
settings-send-key-pi = 与 pi 相同
settings-status-bar = 状态栏
settings-status-bar-about = 窗口底部的状态栏，显示模型、上下文和套餐限额。
settings-status-bar-show = 显示
settings-status-bar-hide = 隐藏
settings-fonts = 字体
settings-interface-font = 界面字体
settings-interface-font-about = 整个界面使用的字体。".SystemUIFont" 表示系统字体。
settings-interface-size = 界面大小
settings-interface-size-about = 放大或缩小界面：文字、图标、行和按钮。消息和代码保持各自的字号。
settings-message-size = 消息字号
settings-message-size-about = 你的消息和智能体回答的文字大小。
settings-code-font = 代码字体
settings-code-font-about = 代码块、工具输出和行内代码使用的字体。
settings-code-size = 代码字号
settings-code-size-about = 消息中代码块和已打开文件的文字大小。
settings-updates = 更新
settings-auto-update = 应用更新
settings-auto-update-about = “自动”会在后台下载新版本，由你决定何时重启。“先询问”会提示有新版本，点按后才下载。“关闭”只在你使用“检查更新”时才查找，找到后也会先询问。
settings-auto-update-auto = 自动
settings-auto-update-ask = 先询问
settings-auto-update-off = 关闭

## Settings: logging pi in to a model provider

login-filter-placeholder = 查找提供商…
login-pi-is-not-ready-yet = pi 还没准备好。
login-your-answer = 你的回答
login-could-not-start-pi = 无法启动 pi：{ $error }
login-done = pi 现在可以使用 { $provider } 了。
login-done-reloaded = pi 现在可以使用 { $provider } 了。已重新加载打开的会话。
login-done-reload-later = pi 现在可以使用 { $provider } 了。等工作完成后请重新加载会话（⌘⇧R），它们才会用上。
login-could-not-answer-pi = 无法回复 pi：{ $error }
login-logged-out = 已退出 { $provider }。已打开的会话在重新加载（⌘⇧R）之前仍会使用它。
login-about = 用账号或 API 密钥让 pi 登录提供商，和在 pi 终端里使用 /login 一样。登录由 pi 完成，凭据保存在 { $file }；本应用从不读取。
login-asking-pi-about-providers = 正在向 pi 查询提供商
login-could-not-list-providers = 无法列出提供商：{ $error }
# How a provider that is ready got its credentials.
login-how-account = 账号
login-how-api-key = API 密钥
login-how-stored = 已保存的凭据
login-how-environment = 环境变量或 models.json
login-no-provider-yet = pi 还没有配置任何提供商。
login-ready = 可用
# Before the row of provider buttons.
login-log-in-to = 登录
login-more-providers = 还有 { $count } 个：输入即可查找
login-no-provider-matches = 没有匹配的提供商。这里列出的是 pi 能登录的提供商。
login-logging-in-to = 正在登录 { $provider }
login-logged-in-to = 已登录 { $provider }
login-cancelled = 已取消登录 { $provider }
login-did-not-finish = 登录 { $provider } 未完成
login-open-in-the-browser = 在浏览器中打开
login-log-out = 退出登录
login-send = 发送
login-use-an-api-key-instead = 改用 API 密钥
login-cancel = 取消
login-close = 关闭
login-could-not-run-pi = 无法运行 pi：{ $error }
login-no-provider-list = pi 没有列出提供商
login-logout-failed = pi auth logout 失败

## pi's version, and updates of pi and its extensions

piup-not-tested-tooltip = 本应用测试过的 pi 最高为 { $major }.{ $minor }.x。应该可以正常使用；请检查应用更新。
piup-works = 可与这个版本的 Pi GPUI 配合使用。
piup-not-tested = 尚未与本应用一起测试（测试到 { $major }.{ $minor }.x）。应该可以正常使用；如果出问题，请检查应用更新。
piup-too-new = 本应用支持 pi { $major }.x。请先更新 Pi GPUI，或等待支持 pi { $latest } 的版本。
piup-title = pi 更新
piup-update-pi = 更新 pi
piup-updating-pi-to = 正在把 pi 更新到 { $latest }
piup-check-for-app-updates = 检查应用更新
piup-updating-package = 正在更新 { $package }
piup-update = 更新
piup-extension-updates = 扩展更新
# After an update. { $label } is one of the "Updating …" texts above.
piup-done = { $label }：完成。
piup-done-reloaded = { $label }：完成。已重新加载打开的会话。
# Some sessions were reloaded; these were not, because pi is working in them.
piup-done-reload = { $label }：完成。pi 正在工作的会话在重新加载（⌘⇧R）之前仍使用旧版本。
piup-failed = { $label }失败：{ $error }
# The button next to the pi version, and how its check ended.
piup-check = 检查 pi 和扩展的更新
piup-checking = 正在检查…
piup-up-to-date = pi 和扩展已是最新版本。
piup-check-failed = 无法检查更新：{ $error }
# In the title bar, when extensions have updates.
piup-extensions = { $count } 个扩展
piup-update-all = 全部更新（{ $count }）
piup-updating-extensions = 正在更新 { $count } 个扩展

appup-available = Pi GPUI { $version } 可以更新
appup-title = Pi GPUI 更新
appup-about = 更新会在后台下载。准备好后，标题栏中会出现“重启以更新”。
appup-download = 下载
appup-see-changes = 查看更新内容

## Running pi

pi-not-found = 找不到 pi。请安装 pi，或在 PI_EXECUTABLE 中设置它的路径。
pi-version-unreadable = 无法读取 { $program } 的版本：{ $details }
pi-too-old = 已安装的 pi { $version }（{ $program }）太旧：本应用需要 pi { $needed } 或更高版本。请更新 pi，然后重新打开应用。
pi-too-new = 已安装的 pi { $version }（{ $program }）是新的大版本：本应用支持 pi { $major }.x。请检查应用更新。
# A setup names a pi that is not there.
pi-no-such-file = 没有这个文件
pi-could-not-run-pi = 无法运行 pi：{ $error }
pi-update-failed = pi update 失败
pi-unexpected-output = 意外的输出 `{ $output }`
pi-exited-with = 已退出：{ $status }
pi-timed-out = 超时且无法停止：{ $error }
pi-no-answer = { $seconds } 秒内没有响应
pi-exited-before-rename = pi 在重命名会话之前就退出了
pi-rename-failed = 重命名失败
pi-process-stopped = 进程已停止
pi-process-no-input = 进程不接受输入

## Updating the app

update-not-in-dev-build = 更新只在已安装的应用中可用，开发版本不支持
update-download-gone = 已下载的更新不见了；将重新下载
update-could-not-restart = 无法重启以更新：{ $error }
update-app-not-found = 找不到要重新启动的应用：{ $error }
update-could-not-relaunch = 无法重新启动：{ $error }；请再次打开应用
update-unexpected-answer = GitHub 返回了意外的内容：{ $error }
update-could-not-run-curl = 无法运行 curl：{ $error }
update-rate-limited = GitHub 暂时限制了来自这个网络的更新检查。应用稍后会自动重试。
update-github-did-not-answer = GitHub 没有响应：{ $error }
update-no-home = 没有主目录
update-no-app-inside = 下载的文件中没有应用
update-wrong-app = 下载的不是 Pi GPUI { $version }（{ $identifier } { $found }）
update-cannot-write-move = 无法写入应用所在的 { $folder }（{ $error }）；请把应用移到有写入权限的文件夹
update-app-does-not-run = 下载的应用无法运行：{ $error }
update-wrong-version = 下载的不是 Pi GPUI { $version }（{ $found }）
update-cannot-write = 无法写入应用所在的 { $folder }（{ $error }）
update-could-not-replace = 无法替换应用：{ $error }
update-could-not-install = 无法安装更新：{ $error }
update-app-has-no-name = 应用没有名称
update-missing-key = 下载的应用中没有 { $key }
update-not-signed-by-developer = 更新不是由 Pi GPUI 的开发者签名的，因此没有安装，当前版本保持不变（{ $error }）
update-not-signed = Pi GPUI { $version } 没有签名，因此没有安装，当前版本保持不变。新版本在全部构建完成后才会获得签名。
update-signature-not-valid = Pi GPUI { $version } 的签名无效，因此没有安装，当前版本保持不变
update-signature-other-version = Pi GPUI { $version } 的签名属于版本 { $found }，因此没有安装，当前版本保持不变
update-signature-other-file = 更新的签名不包含 { $file }，因此没有安装，当前版本保持不变
update-download-changed = 下载的文件不是已签名的文件，因此没有安装，当前版本保持不变

## Deleting a session file

trash-failed = 无法把文件移到废纸篓
trash-failed-recycle-bin = 无法把文件移到回收站
trash-no-tool = 找不到回收站工具（请安装 gio、kioclient 或 trash-cli）

## Dates and durations

# { $month } is a number from 1 to 12.
month-short = { $month } 月
# When a message was sent: "12 Nov 14:05", "12 Nov 2025 14:05" and, in the
# tooltip, "12 Nov 2025, 14:05:09".
time-this-year = { month-short } { $day } 日 { $time }
time-other-year = { $year } 年 { month-short } { $day } 日 { $time }
time-full = { $year } 年 { month-short } { $day } 日 { $time }
# How long ago a session was used, next to it in the sidebar: "now", "5m",
# "2h", "3d". Keep it short.
age-now = 刚刚
age-minutes = { $count }分钟
age-hours = { $count }小时
age-days = { $count }天
# How long a tool ran: "850 ms", "4.2 s", "3 m 05 s".
duration-ms = { $ms } 毫秒
duration-s = { $seconds } 秒
duration-m-s = { $minutes } 分 { $seconds } 秒
# The time left until a limit resets or the prompt cache expires.
until-under-a-minute = 不到 1 分钟
until-minutes = { $minutes } 分钟
until-hours = { $hours } 小时 { $minutes } 分钟
until-days = { $days } 天 { $hours } 小时
# The limits of a subscription plan.
limit-weekly = 每周限额
limit-monthly = 每月限额
# In the bar at the bottom of the window; very little room.
status-limit-monthly = 月度
status-limit-weekly = 每周
status-limit-daily = 每日
status-limit-hours = { $hours } 小时
status-usage-context = 上下文 { $percent }%
# In place of the cost: the model runs on this computer.
status-usage-local = 本地
status-usage-tooltip = 点击查看详情
limit-daily = 每日限额
limit-hours = { $hours } 小时限额
limit-minutes = { $minutes } 分钟限额

## pi setups: a pi of its own for a project

setups-not-a-list = "pi_setups" 必须是配置列表。
setups-no-name = "pi_setups" 中的第 { $number } 个配置没有 "name"，已跳过。
setups-duplicate = 有两个名为“{ $name }”的配置；已跳过第二个。
setups-project-twice = { $project } 同时列在配置“{ $first }”和“{ $second }”中；它使用“{ $first }”。
# pi is working in these projects, so their sessions were not restarted.
setups-reload-to-apply = 这些项目的 pi 配置已更改：{ $projects }。请在 pi 完成后重新加载项目的会话（⌘⇧R），它们才会用上。
# The section of Settings.
setups-title = pi 配置
setups-about = 配置决定 pi 如何为其项目运行：使用哪个 pi，以及哪个代理文件夹（含各自的账号、设置和扩展）。不在任何配置中的项目使用默认的 pi。pi 的环境变量和参数在 settings.json 中设置。
# The pi found on the system, with its own agent folder.
setups-default = 默认
# The menu of a project in the sidebar.
setups-menu-title = 此项目运行于
setups-manage = 管理配置…
setups-new = 新建配置
# The name a new setup gets.
setups-new-name = 配置 { $number }
setups-remove = 删除配置
setups-field-name = 名称
setups-field-agent-dir = 代理文件夹
setups-field-pi = pi
# Shown in the empty pi field of a setup.
setups-field-pi-placeholder = 系统中找到的 pi
setups-projects = { $count } 个项目
# A setup also sets environment variables and arguments in settings.json.
setups-extras = 变量：{ $variables }，参数：{ $arguments }
# Above the list of model providers: whose accounts they are.
setups-providers-of = 账号所属配置

## Setups on other machines

# Section on the Settings page: machines that run pi for the app, reached with ssh.
remote-title = 其他机器
remote-about = pi 在另一台机器上运行，应用通过 ssh 连接。关闭应用或断开连接后，pi 会在那里继续工作。ssh 登录必须无需密码。首次连接时，应用会在那台机器的 ~/.pi-gpui 中放入一个小型辅助程序；删除该文件夹即可移除。
remote-new = 添加机器

# What comes after "ssh": a name from ~/.ssh/config or user@address.
remote-field-host = ssh 地址
remote-field-pi-placeholder = 在那台机器上找到的 pi
remote-connected = 已连接到 { $host }
remote-connecting = 正在连接 { $host }…
remote-installing = 正在设置 { $host }…
remote-retry = 重新连接
remote-reload = 重新加载这台机器上的 pi 和已打开的会话
remote-goes-on = pi 会继续在 { $host } 上工作。侧边栏中的绿点表示它在运行，也可以在那里停止它。
remote-add-project = 添加项目
remote-no-projects = 还没有项目
remote-folder-placeholder = 那台机器上的文件夹
# The dialog that chooses a folder there. $name is the name of the setup.
remote-folder-title = 在 { $name } 上添加项目
# In place of the version in the sidebar; very little room.
remote-no-pi = 没有 pi

# The panel of a machine, opened from its row in the sidebar.
machine-panel-open = 这台机器的状态、会话和更新
# Under a number: how many pi processes there do this.
machine-panel-working = 工作中
machine-panel-asking = 等待你回复
machine-panel-idle = 空闲
machine-panel-system = 系统
# Since when the machine is on; the value is one of the three times below.
machine-panel-uptime = 已运行
# Busy cores on average over the last minute.
machine-panel-load = 负载
machine-panel-load-of = { $load } / { $cores } 核
machine-panel-memory = 已用内存
machine-panel-disk-free = 磁盘可用
# An amount of memory or disk, like "8 GB of 16 GB".
machine-panel-of = { $part } / { $total }
machine-panel-days = { $days } 天 { $hours } 小时
machine-panel-hours = { $hours } 小时 { $minutes } 分钟
machine-panel-minutes = { $minutes } 分钟
machine-panel-check = 检查更新
machine-panel-reload = 重新加载 pi
machine-panel-old-helper = 这台机器上的辅助程序来自旧版应用。在没有任何工作进行时点击“重新加载 pi”，即可替换它。

remote-not-a-folder = 这不是文件夹。
remote-offline-title = 未连接到 { $host }
remote-chip-offline = { $host }：未连接
remote-try-in-a-terminal = 在终端中试试
remote-setups-not-a-list = "remote_setups" 必须是配置列表。
remote-setups-no-host = "remote_setups" 中的第 { $number } 个配置没有 ssh 可用的 "host"，已忽略。
remote-upload-failed = 无法将 { $file } 复制到 { $host }：{ $error }
remote-upload-folder = { $file } 是文件夹。另一台机器上的会话只能附加文件。
remote-upload-too-big = { $file } 太大，无法附加。最多可将 100 MB 的文件复制到另一台机器。

# Above the message field while the connection is lost.
remote-chat-offline = 连接已断开。pi 在 { $host } 上继续工作；正在重新连接…
remote-chat-sending = 正在发送
remote-chat-cut-off = 连接断开期间 pi 在完成之前停止了。告诉它继续即可。

# $reason is a sentence from below or ssh's own words.
machine-not-connected = 未连接到 { $host }：{ $reason }
machine-no-answer = { $host } 没有响应。
machine-lost = 与 { $host } 的连接已断开。
machine-no-login = { $host } 拒绝登录。ssh 必须能用密钥登录，无需密码。
machine-unknown-host-key = ssh 还不认识 { $host } 的密钥。请先在终端中用 ssh 连接一次并确认。
machine-no-ssh = 无法启动 ssh：{ $error }
machine-other-version = { $host } 上另一版本应用的辅助程序仍在工作。请更新两台电脑上的应用。
machine-unknown-system = { $host } 运行的是 { $system }。应用只能在 macOS 和 Linux（x86_64 和 arm64）上运行那里的 pi。
machine-program-missing = 此版本的应用缺少适用于 { $target } 的辅助程序。
machine-install-failed = 无法在 { $host } 上启动辅助程序。
machine-pi-gone = 连接断开期间 pi 停止了，例如因为机器重启。会话已保存；重新加载即可继续。

# After "pi stopped": why.
machine-pi-taken = 此会话已在另一个窗口或另一台电脑上打开。
machine-wrong-project = 此项目所在的机器已不在任何配置中。
pi-not-found-there = 在 { $host } 上找不到 pi。请在那里安装，或在设置中指定路径。

# Workbench additions
settings-mention-color = 文件引用
settings-mention-color-about = 消息中 @ 文件引用的高亮颜色。也可在 settings.json 中设置任意十六进制颜色。
settings-mention-color-accent = 主题强调色
settings-mention-color-blue = 蓝色
settings-mention-color-green = 绿色
settings-mention-color-amber = 琥珀色
settings-mention-color-purple = 紫色
settings-mention-color-red = 红色
chat-commands-and-skills = 命令与技能 (/)
chat-menu-clone = 克隆会话
chat-menu-copy-last = 复制最后一条回复
chat-menu-export-html = 导出 HTML
chat-menu-session-info = 会话信息
chat-queue-followup = 加入后续队列
chat-shell-mode = Shell 模式 (!命令)
chat-shell-placeholder = 在此项目中运行 Shell 命令…
chat-steer = 引导
notify-needs-input = 正在等待你的输入
notify-needs-input-title = 正在等待你的输入：{ $title }
notify-run-finished = 已完成回复
settings-behavior = 行为
settings-notify-on-complete = 完成通知
settings-notify-on-complete-about = 当窗口未聚焦时，在运行完成或需要输入时发送桌面通知。
titlebar-session-actions = 会话操作
changes-ask-review = 让代理审查此文件
changes-ask-review-all = 让代理审查所有更改
changes-branch = 当前分支：{ $branch }
changes-commit = 提交
changes-commit-placeholder = 提交信息…
changes-commit-staged = 提交 ({ $count })
changes-commit-tooltip = 提交已暂存的更改
changes-committed = 已提交更改。
changes-committed-hash = 已提交 { $hash }。
changes-discard = 放弃更改
changes-discard-confirm = 确定要放弃 { $path } 中未提交的更改吗？
changes-discard-file = 放弃更改
changes-none-staged = 暂无已暂存文件
changes-stage-all = 暂存全部更改
changes-stage-before-commit = 提交前请至少暂存一个文件。
changes-stage-file = 暂存文件
changes-staged-count = 已暂存 { $count } 个
changes-suggest-commit = 生成提交信息草稿
changes-unstage-all = 取消暂存全部
changes-unstage-file = 取消暂存
palette-cmd-quick-open = 快速打开文件…
palette-cmd-reload-sessions = 重新加载会话
palette-commands-placeholder = 输入命令、会话或 @文件…
palette-files-placeholder = 打开此项目中的文件（或输入 > 切换命令）…
palette-footer-hint = ↑↓ 导航 · Enter 打开 · Esc 关闭 · > 命令 · @ 文件
palette-group-app = 应用
palette-group-files = 文件
palette-group-session = 会话
palette-group-view = 视图
palette-indexing-files = 正在索引项目文件…
palette-new-in-project = 在 { $project } 中新建会话
palette-no-matches = 没有匹配结果
palette-no-project = 请先打开一个项目以浏览文件
palette-tab-commands = 命令
palette-tab-files = 文件
resources-about = 只读查看 { $folder } 及当前项目的 .pi 配置。
resources-endpoint-offline = 离线
resources-endpoint-online = 在线 · { $ms } ms
resources-endpoint-online-models = 在线 · { $ms } ms · { $count } 个模型
resources-endpoint-remote = 远程
resources-extensions-empty = 未安装扩展或包。
resources-extensions-title = 扩展与包
resources-loading = 正在检查 pi 配置…
resources-mcp-empty = mcp.json 中尚未配置 MCP 服务器。
resources-mcp-title = MCP 服务器
resources-models-empty = models.json 中尚未配置自定义或本地模型提供方。
resources-models-title = 本地与自定义模型
resources-open-agent-dir = 打开 pi 配置目录
resources-scope-global = 全局
resources-scope-project = 项目
resources-skills-empty = 未找到技能或提示模板。
resources-skills-title = 技能与提示模板
resources-title = 扩展、技能、MCP 与模型
titlebar-command-palette = 命令面板
chat-mode-ask = 询问
chat-mode-ask-tooltip = 询问模式：修改文件或执行 Shell 命令前先请求确认。点击切换（自动 / 询问 / 仅规划）。
chat-mode-auto = 自动
chat-mode-auto-tooltip = 自动模式：无需确认直接运行工具。点击切换（自动 / 询问 / 仅规划）。
chat-mode-plan = 规划
chat-mode-plan-tooltip = 规划模式：只读分析，阻止文件修改与 Shell 命令。点击切换（自动 / 询问 / 仅规划）。
checkpoint-already-matches = 工作区文件已与此检查点一致。
checkpoint-checking-diff = 正在对比检查点差异…
checkpoint-confirm-title = 将工作区文件恢复到此消息之前的状态？
checkpoint-files-will-change = 将恢复 { $count } 个文件：{ $files }
checkpoint-restore-and-rewind = 恢复文件并回退对话
checkpoint-restore-failed = 无法恢复检查点：{ $error }
checkpoint-restore-only = 仅恢复文件
checkpoint-restore-tooltip = 将文件恢复到此轮对话前的检查点
checkpoint-restored = 已从检查点恢复 { $count } 个文件。
mission-active-sessions = 已打开会话
mission-no-open-sessions = 暂无打开的会话。请从侧边栏打开或点击“新建会话”。
mission-recent-sessions = 最近会话
mission-stat-projects = { $count } 个项目
mission-stat-ready = { $count } 个就绪
mission-stat-running = { $count } 个运行中
mission-stat-waiting = { $count } 个等待输入
mission-status-waiting = 等待输入
mission-subtitle = 实时总览所有项目中正在运行、等待输入和最近的代理会话。
mission-title = 任务控制中心
panel-terminal = 终端
terminal-clear = 清屏 (Ctrl+L)
terminal-copy = 复制终端可见文本
terminal-exited = Shell 已退出
terminal-exited-code = Shell 已退出 ({ $code })
terminal-restart = 重启 Shell
terminal-new-tab = 新建终端标签页
terminal-close-tab = 关闭终端标签页
terminal-spawn-failed = 无法启动 Shell：{ $error }
worktree-badge-tooltip = Git 工作树 { $branch }（主仓库：{ $repo }）。点击查看操作。
worktree-commit-first = 合并前请先提交或放弃此工作树中未提交的更改。
worktree-created = 已在分支 { $branch } 上创建隔离工作树。
worktree-creating = 正在创建隔离的 Git 工作树…
worktree-failed = 无法创建工作树：{ $error }
worktree-main-dirty = 主仓库存在未提交的更改，请先提交或暂存后再合并。
worktree-merge-back = 将分支合并回主仓库
worktree-merged = 已将 { $branch } 合并回主仓库（{ $summary }）。
worktree-merging = 正在将 { $branch } 合并回主仓库…
worktree-needs-commit = 仓库至少需要一次提交后才能创建工作树。
worktree-new-session = 新建工作树会话
worktree-remove = 删除工作树
worktree-removed = 已删除工作树 { $branch }。
worktree-stop-before-remove = 删除工作树前请先停止其中正在运行的会话。
worktree-view-changes = 打开更改面板
status-usage-unlimited = 无限额
status-usage-unlimited-local = 无限额（本地）
status-usage-tokens = { $tokens } tok
limit-quota = 配额限额
status-limit-quota = 配额
changes-branch-none = 当前分支相比 { $base } 没有新提交。
changes-ci-failed = { $count } 项失败
changes-create-pr = 创建 PR
changes-create-pr-tooltip = 在 GitHub 上创建或打开拉取请求
changes-discard-hunk = 丢弃此变更块
changes-discard-hunk-confirm = 确定丢弃 { $path } 中的第 { $hunk } 个变更块？此操作无法撤销。
changes-fix-ci = 修复 CI
changes-fix-ci-tooltip = 让当前智能体排查并修复失败的 CI 检查
changes-open-in-editor = 在外部编辑器中打开
changes-pr-checking = 正在检查 PR…
changes-pr-created = 已创建拉取请求
changes-publish-branch = 发布分支
changes-publish-branch-tooltip = 推送 { $branch } 并设置上游跟踪分支
changes-push = 推送
changes-push-ahead-behind = 推送分支（领先 { $ahead }，落后 { $behind }）
changes-push-tooltip = 将已提交的更改推送到远程
changes-pushed-branch = 已推送 { $branch }
changes-scope-branch = 分支
changes-scope-branch-tooltip = 查看相对 { $base } 的所有分支提交差异
changes-scope-working = 工作区
changes-scope-working-tooltip = 查看未提交的工作区更改
changes-stage-hunk = 暂存此变更块
changes-unstage-hunk = 取消暂存此变更块
changes-view-split = 分栏
changes-view-split-tooltip = 左右并排差异视图
changes-view-unified = 统一
changes-view-unified-tooltip = 统一差异视图
