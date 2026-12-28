# Pi GPUI 日本語カタログ。
# 形式は Fluent（https://projectfluent.org/fluent/guide/）。
# id と { $name } はそのままにしてください。ショートカットは macOS の書き方（⌘⇧R）。
# 日本語の複数形は *[other] のみを使います。
#
# ここに無いもの（pi・モデル・プラグインが書く内容、プラグインが受け取るエラー）は
# 常に英語のままです。

# この言語の名前（その言語自身で）。
language-name = 日本語

## メニューバー

menu-about = Pi GPUI について
menu-check-for-updates = アップデートを確認…
menu-settings = 設定…
menu-services = サービス
menu-hide = Pi GPUI を隠す
menu-hide-others = その他を隠す
menu-show-all = すべてを表示
menu-quit = Pi GPUI を終了
menu-file = ファイル
menu-new-session = 新規セッション
menu-close-session = セッションを閉じる
menu-reload-sessions = プロジェクトのセッションを再読み込み
menu-reload-all-sessions = すべてのセッションを再読み込み
menu-add-project = プロジェクトを追加…
menu-search-sessions = セッションを検索…
menu-edit = 編集
menu-undo = 取り消す
menu-redo = やり直す
menu-cut = カット
menu-copy = コピー
menu-paste = ペースト
menu-select-all = すべて選択
menu-find = 検索…
menu-find-next = 次を検索
menu-find-previous = 前を検索
menu-view = 表示
menu-left-panel = 左パネル
menu-right-panel = 右パネル
menu-files = ファイル
menu-changes = 変更
menu-session-tree = セッションツリー
menu-change-model = モデルを変更
menu-toggle-details = ステップ詳細の展開／折りたたみ
menu-bigger-text = 文字を大きく
menu-smaller-text = 文字を小さく
menu-default-text-size = デフォルトの文字サイズ
menu-enter-full-screen = フルスクリーンにする
menu-window = ウインドウ
menu-minimize = 最小化
menu-zoom = 拡大/縮小

## タイトルバー

titlebar-working = 作業中
titlebar-ready = 準備完了
titlebar-stopped = 停止
titlebar-settings = 設定
titlebar-search = 検索
titlebar-session-tree = セッションツリー
titlebar-collapse-step-details = ステップ詳細を折りたたむ
titlebar-expand-step-details = ステップ詳細を展開
titlebar-settings-and-more = 設定とその他
titlebar-left-panel = 左パネル
titlebar-right-panel = 右パネル
titlebar-downloading = { $version } をダウンロード中
titlebar-restart-to-update = 再起動して更新
titlebar-downloaded = Pi GPUI { $version } をダウンロードしました
titlebar-dismiss = 閉じる
titlebar-minimize = 最小化
titlebar-restore = 復元
titlebar-maximize = 最大化
titlebar-close = 閉じる

## サイドパネル

panel-projects = プロジェクト
panel-files = ファイル
panel-changes = 変更

## タブとサイドバー

hub-empty-no-projects = プロジェクトフォルダーを追加して始めましょう
hub-empty-no-session = 左からセッションを選ぶか、新しいセッションを始めましょう
hub-add-project = プロジェクトを追加
hub-new-session = 新規セッション
hub-close-question = 「{ $title }」を閉じますか？
hub-close-about = pi はまだこのセッションで作業中です。閉じると実行が止まります。セッション自体は保持されます。
hub-close = 閉じる
hub-stop-pi = pi を停止
hub-stop-question = 「{ $title }」の pi を停止しますか？
hub-stop = 停止
hub-cancel = キャンセル
hub-projects-not-saved = プロジェクト一覧を保存できませんでした: { $error }
hub-close-all-sessions = すべてのセッションを閉じる
hub-settings = 設定
hub-close-settings = 設定を閉じる
hub-close-session = セッションを閉じる
hub-close-file = ファイルを閉じる
hub-search-sessions = セッションを検索
# サイドパネルのメニュー。
hub-move-to-the-left = 左へ移動
hub-move-to-the-right = 右へ移動
hub-hide-panel = パネルを隠す
hub-check-for-updates = アップデートを確認
hub-about = Pi GPUI について
hub-quit = 終了
hub-reload-project = このプロジェクトのセッションを再読み込み
hub-remove-while-running = 作業中です: 先に止めてください
hub-remove-project = 一覧から削除
hub-hide-hidden-sessions = 非表示のセッションを隠す
hub-no-sessions-yet = セッションはまだありません
hub-loading-sessions = セッションを読み込み中…
# サイドバーのセッションにある「…」ボタン。
hub-more = その他
# サイドバーのセッションにある目のボタン。
hub-show-hidden-toggle = 表示
hub-hide-toggle = 非表示
hub-move-to-trash = ゴミ箱へ移動
hub-rename = 名前を変更
hub-show-session = セッションを表示
hub-hide-session = セッションを隠す
hub-delete-menu = 削除…
hub-session-name = セッション名
hub-pi-not-ready = pi の準備がまだ整っていません。少し待ってから再度お試しください。
# { $holder } は別のアプリの名前、または hub-another-app のテキスト。
hub-rename-open-elsewhere = このセッションは { $holder } で開いています。そこで名前を変更するか、先にそちらを閉じてください。
hub-could-not-rename = セッションの名前を変更できませんでした: { $error }
hub-close-all-about = 閉じると実行が止まります。セッション自体は保持されます。
hub-close-all = すべて閉じる
hub-delete-question = 「{ $title }」を削除しますか？
hub-delete-about = セッションファイルはゴミ箱へ移動するので、ゴミ箱から復元できます。
hub-delete-confirm = 削除
hub-delete-open-elsewhere = このセッションは { $holder } で開いています。先にそちらを閉じてください。
hub-could-not-delete = セッションを削除できませんでした: { $error }
hub-hidden-sessions = { $count ->
   *[other] 非表示のセッション { $count } 件
}
hub-close-all-question = { $count ->
   *[other] { $count } 件のセッションで pi が作業中です。それでもすべて閉じますか？
}

## ウインドウの通知と確認

hub-up-to-date = Pi GPUI { $version } は最新です。
hub-update-ready = Pi GPUI { $version } の準備ができました: タイトルバーの「再起動して更新」を使ってください。
hub-update-available = Pi GPUI { $version } が利用できます: 左パネルの下にある表示をクリックすると、変更点の確認とダウンロードができます。
hub-update-failed = 更新に失敗しました: { $error }
hub-updated = Pi GPUI { $version } に更新しました（{ $previous } から）。
hub-restart-question = pi はまだ作業中です。それでも再起動しますか？
hub-restart-about = 実行中の作業は止まりますが、セッション自体は保存されます。
hub-restart = 再起動
hub-reload = 再読み込み
hub-plugin-needs-session = 先にセッションを開いてください: プラグインにはテキストを挿入する場所がありません。
# 存在しないフォルダーを指す pi-gpui:// リンク。
hub-link-no-project = { $url } を開けません: そのようなプロジェクトフォルダーはありません。
# フォルダーピッカーのボタン。
hub-add = 追加
hub-picker-failed = フォルダーピッカーを開けませんでした: { $error }
hub-project-still-running = 「{ $project }」で作業がまだ実行中です。プロジェクトを削除する前に止めてください。
hub-add-a-project-first = 先にプロジェクトを追加してください。
hub-another-app = 別のアプリ
hub-open-elsewhere = このセッションは { $holder } で開いています。先にそちらを閉じてください: pi は2つの書き込みからセッションファイルを守りません。
hub-pi-being-checked = pi を確認中です。少し待ってから再度お試しください。
hub-pi-not-ready-steps = pi の準備ができていません: メイン領域の手順を確認してください。
hub-reload-question = { $count ->
   *[other] { $count } 件のセッションで pi が作業中です。それでも再読み込みしますか？
}
hub-reloaded = { $count ->
   *[other] { $count } 件のセッションを再読み込みしました。
}

## pi が無い、古すぎる、新しすぎるとき

setup-checking-pi = pi を確認中…
# サイドバー下部のチップ。
setup-chip-not-installed = pi 未インストール
setup-chip-did-not-start = pi が起動しませんでした
setup-chip-update-needed = pi { $version } · 更新が必要
setup-chip-not-supported = pi { $version } · まだ未対応
setup-install-title = pi をインストールして始めましょう
setup-install-about = Pi GPUI は pi コーディングエージェントのためのウインドウです。pi を一度インストールすれば、モデル・拡張機能・セッションはターミナルと共有されます。
setup-update-title = pi を更新
setup-update-about = pi { $version } がインストールされています。このアプリには pi { $needed } 以降が必要です。
setup-newer-title = pi { $major }.{ $minor } はこのアプリより新しいです
setup-newer-about = このバージョンの Pi GPUI は pi { $major }.x に対応しています。新しいアプリのバージョンなら pi { $installed } に対応しているかもしれません。
setup-failed-title = pi を起動できませんでした
setup-failed-about = pi は見つかりましたが、`pi --version` が応答しませんでした。
setup-copy = コピー
setup-check-again = 再確認
setup-checks-on-return = アプリに戻ったときにも再確認します
# コピーするコマンドの上。
setup-installer = インストーラー
setup-npm = または npm で（Node.js 22.19 以降）
setup-pi-documentation = pi のドキュメント
setup-unusual-place = 通常とは違う場所にインストールしましたか？ PI_EXECUTABLE にそのパスを設定してアプリを開き直してください。
setup-run-in-a-terminal = ターミナルで実行
setup-update-with-npm = npm でインストールしましたか？ 代わりに npm install コマンドを再実行してください。
setup-found = { $program } を見つけました
setup-check-for-updates = アップデートを確認
setup-check-pi-again = pi を再確認
setup-found-version = pi { $version } が { $program } に見つかりました
setup-error = エラー
setup-needs-node = pi には同じ PATH 上に Node.js 22.19 以降が必要です。

## チャット

chat-message-placeholder = pi へメッセージ…
# メッセージ欄に貼り付けた画像の名前。
attachment-image = 画像 { $number }
chat-link-checking = { $session } を確認中
chat-link-open = { $session } を開く
chat-link-project-missing = プロジェクト { $project } がサイドバーにありません
chat-link-add-project = このセッションは { $folder } に属しています。ここで開くにはそのプロジェクトをサイドバーに追加してください。
chat-link-current = これは今いるセッションです
chat-new-session = 新規セッション
chat-could-not-start = { $program } を起動できませんでした: { $error }
chat-pi-is-not-connected = pi に接続されていません
chat-unrecognized-line-from-pi = pi からの不明な行: { $line }
chat-run-stopped = 実行が停止しました。
chat-retry = 再試行 { $attempt }/{ $attempts }: { $error }
chat-retries-did-not-help = 再試行しても解決しませんでした
chat-compaction-failed = 圧縮に失敗しました
chat-extension-error = { $extension } で拡張機能エラー: { $error }
chat-unknown-error = 不明なエラー
chat-go-back-not-in-tree = 移動できません: このメッセージは pi のセッションツリーにありません。
# /session が表示する内容。{ $context } はこの直後の2行のうちの1つ。
chat-info =
    セッション: { $file }
    メッセージ: あなたから { $from_you } 件、回答 { $answers } 件、ツール呼び出し { $tool_calls } 件。
    トークン: 入力 { $input }、出力 { $output }、キャッシュ読み取り { $cache_read }。
    コスト: ${ $cost }。
    { $context }
chat-info-not-saved = まだ保存されていません
chat-info-context = コンテキスト: { $window } 中 { $tokens }（{ $percent }%）。
chat-info-context-unknown = コンテキスト: 次の回答まで不明です。
chat-copied-the-last-answer = 最後の回答をコピーしました。
chat-nothing-to-copy = コピーできる回答がまだありません。
chat-exported-to = { $path } にエクスポートしました
chat-wait-to-clone = pi がアイドルになるまで待ってから複製してください。
chat-name-usage = 使い方: /name <新しいセッション名>
chat-wait-to-compact = pi が終了するまで待ってから圧縮してください。
chat-wait-to-move = pi がアイドルになるまで待ってからツリー内を移動してください。
chat-move-needs-extension = ツリー内の移動にはこのアプリの pi 拡張機能が必要ですが、アプリのデータフォルダーに書き込めませんでした。
chat-fork-not-a-point = フォークできません: pi はこのメッセージをフォークポイントとして挙げていません。
chat-fork-cancelled = 拡張機能がフォークをキャンセルしました。
chat-search-models = モデルを検索…
chat-unknown-status = 不明な状態
chat-pi-exited = pi が終了しました（{ $status }）。
chat-status-forking = フォーク中…
chat-status-moving = セッションツリー内を移動中…
chat-status-compacting = コンテキストを圧縮中…
chat-status-loading = 履歴を読み込み中…
chat-status-sending = 送信中…
chat-status-waiting = 回答を待っています…
chat-status-running = { $tool } を実行中…
chat-status-writing = 書き込み中…
chat-status-thinking = 思考中…
chat-status-working = 作業中…
chat-model = モデル
chat-restart-pi = pi を再起動
chat-steering-message = ステアリングメッセージ
chat-live-log = ライブログ
chat-full-log = 全体ログ
chat-summary-branch = 離れたブランチの要約
chat-summary-compacted = コンテキストを圧縮しました
chat-summary-stopped = 圧縮を停止しました
chat-summary-failed = 圧縮に失敗しました: { $reason }
chat-summary-tokens = { $before } → { $after } トークン
chat-summary-from-tokens = { $before } トークンから
chat-fork-from-this-message = このメッセージからフォーク
chat-fork-after-this-turn = このターンの後でフォーク
chat-go-back-to-message = 戻ってこのメッセージを編集
chat-go-back-to-this-answer = 戻ってこの回答を編集
chat-loading-models = モデルを読み込み中…
chat-no-models-match = 一致するモデルがありません
chat-thinking-level = 思考
chat-change-model = モデルを変更
chat-to-stop = で停止
# Next to the keys, like "to stop": the message waits until pi is done.
chat-to-queue = でキューに追加
chat-steer-the-run = 実行を操作
chat-queued-header = キュー ({ $count })
# After a run was stopped or failed: nothing is sent by itself until then.
chat-queue-held = キュー ({ $count })、次のメッセージの後に送信されます
chat-queue-steer-now = 今すぐ割り込み送信
chat-queue-send-now = 今すぐ送信
chat-queue-edit = キュー内のメッセージを編集
chat-queue-remove = キューから削除
chat-send = 送信
chat-bash-already-running = シェルコマンドが実行中です。先に Esc で停止してください。
chat-bash-cancelled = コマンドをキャンセルしました。
chat-bash-exit-code = 終了コード { $code } で終了
chat-run-shell-command = シェルコマンドを実行
chat-shell-input = シェルコマンド（出力は pi に見えます）
chat-shell-input-private = シェルコマンド（pi には見えません）
chat-stop = 停止
chat-compact-context = コンテキストを圧縮
chat-attach-files = ファイルまたはフォルダを添付
chat-attach-prompt = 添付
chat-loading-session-history = セッション履歴を読み込み中…
chat-ready = 準備完了
# $key is the key that sends, like "Enter" or "⌘↩".
chat-empty-hint = 下にタスクを書いてください。{ $key } で pi に送信します。
chat-provider-error = プロバイダーエラー
chat-response-interrupted = 応答が中断されました。
chat-hide-output = 出力を隠す
chat-show-output = 出力を表示
chat-hide-details = 詳細を隠す
chat-show-details = 詳細を表示
chat-show-in-full = 全体を表示
chat-hide-summary = 要約を隠す
chat-show-summary = 要約を表示
chat-hide-thought = 思考を隠す
chat-show-thought = 思考を表示
chat-open-file = ファイルを開く
# ツール出力の最初の行の下。
chat-more-lines = { $count ->
   *[other] … 他 { $count } 行
}
# ツール出力の最後の行の上。
chat-earlier-lines = { $count ->
   *[other] … 前の { $count } 行
}
# 回答の速さ: "48 tok/s"、"1.2k tokens in 25.7 s"。
chat-speed-rate = { $rate } tok/s
chat-speed-detail = { $seconds } 秒で { $tokens } トークン
chat-copy-code = コードをコピー
chat-copy-as-markdown = Markdown としてコピー
chat-copy-message = メッセージをコピー
# pi が理由を返さないときの「再試行 2/3: …」の中。
chat-provider-error-short = プロバイダーエラー

## チャット: コマンドメニュー、セッションツリー、コンテキストリング

chat-select = 選択
chat-complete = 補完
chat-run = 実行
chat-add-the-skill = スキルを追加
chat-add-the-file = ファイルを追加
chat-loading-files = ファイルを読み込み中…
chat-close = 閉じる
chat-loading-the-session-tree = セッションツリーを読み込み中…
chat-tree-empty = まだ何もありません: 先にメッセージを送ってください。
chat-your-message = あなたのメッセージ
chat-answer = 回答
chat-compaction-summary = 圧縮の要約
chat-branch-summary = ブランチの要約
chat-session-tree = セッションツリー
# タイトルの下: 「12 件のエントリ、2 件の分岐点」。
chat-tree-summary = { $entries ->
   *[other] { $entries } 件のエントリ
}、{ $branches ->
    [0] 分岐なし
   *[other] { $branches } 件の分岐点
}
chat-move = 移動
chat-branches = ブランチ
chat-go-here = ここへ移動
chat-go-here-summarize = ここへ移動し、離れるブランチを要約
chat-fork-into-a-new-session = 新規セッションにフォーク
chat-context-compacted = コンテキストを圧縮しました
chat-branch-summary-of = ブランチの要約: { $text }
# ツリーのエントリを書いた人。
chat-tree-you = あなた
# セッションがいるツリーのエントリの印。
chat-tree-current = 現在
chat-context-used = コンテキスト使用率 { $percent }%
chat-context-usage = コンテキスト使用量
chat-context-used-of = { $percent }% 使用 · { $tokens } / { $window } トークン
chat-context-known-later = 次の回答後に判明 · { $window } トークン
chat-unknown-for-this-model = このモデルでは不明
chat-compacts-automatically-at = { $percent }% で自動的に圧縮
chat-automatic-compaction-is-off = 自動圧縮はオフです
chat-context-window = コンテキストウインドウ
chat-last-turn = 前のターン
chat-cache-share = { $percent }% キャッシュ済み
chat-expires-in = 有効期限
# 「有効期限」の残り時間の代わりに表示。
chat-cache-expired = 期限切れ
chat-prompt-cache = プロンプトキャッシュ
chat-plan-limits = プラン制限
# { $time } は下の「until」テキストの1つ: 「3時間25分」。
chat-resets-in = あと { $time } でリセット
# { $limit } は下の「limit」テキストの1つ: 「週間制限」。
chat-limit-used = { $limit } の { $percent }%
chat-last-answer = 最後の回答
chat-speed = 速度
chat-written = 書き出し
chat-this-session = このセッション
chat-input-output = 入力 / 出力
chat-cache-read-write = キャッシュ読み取り / 書き込み
chat-cost = コスト
chat-subscription = サブスクリプション

## チャット: 「/」に続くコマンド

# メニューのコマンドの出どころ。コマンドの横に表示。
slash-source-app = アプリ
slash-source-extension = 拡張機能
slash-source-prompt = プロンプト
slash-source-skill = スキル
# コマンド名の後に受け取るもの。省略しても動くものは角括弧。
slash-arguments-instructions = [指示]
slash-arguments-provider = [プロバイダー]
slash-arguments-name = <名前>
slash-compact = 以前の履歴を要約してコンテキストを空ける
slash-tree = セッションツリーを見て別の位置へ移動
slash-fork = 自分のメッセージから新規セッションをフォーク（ツリーを開く）
slash-clone = このセッションを新しいセッションに複製
slash-model = モデルを切り替え
slash-login = モデルプロバイダーに pi をログイン
slash-logout = pi をモデルプロバイダーからログアウト
slash-new = 新規セッションを開始
slash-name = このセッションの名前を変更
slash-session = セッションの情報・使用量・コストを表示
slash-copy = 最後の回答をコピー
slash-export = セッションを HTML にエクスポート

## チャット: pi やプラグインからの質問

# 質問が入力されたテキストを待っている間のメッセージ欄。
dialog-answer-placeholder = 回答を入力してください。Enter で送信、Esc でキャンセル。
dialog-yes = はい
dialog-no = いいえ
dialog-answer-below = 下のメッセージ欄に回答してください
dialog-empty-answer = （空の回答）
dialog-cancelled = キャンセルされました
dialog-closed = 回答待ちを終了しました
# 質問の下のキーが何をするか: 「↑↓ 選ぶ」「Enter 回答」「Esc キャンセル」。
dialog-key-choose = 選ぶ
dialog-key-answer = 回答
dialog-key-send = 送信
dialog-key-cancel = キャンセル
dialog-or-type = または番号か自分の回答を下に入力
dialog-pi-is-asking = pi が質問中
dialog-pi-asked = pi の質問

## チャット: コマンドの全体出力

log-lines = { $count ->
   *[other] { $count } 行
}
log-loading = 全体ログを読み込み中…
log-file-gone = 全体ログはありません（{ $error }）。これは pi が報告した内容です。
log-showing-the-end = 最後の 16 MB を表示中。残り { $megabytes } MB はログファイルにあります。
log-live = ライブ: 最新の出力（pi は最大 2,000 行または 50 KB を送信）。コマンド終了時に全体ログがここで開きます。
log-cut-and-gone = pi がこの出力を切り詰め、全体ログファイルもありません。
log-no-output-yet = まだ出力はありません…
log-no-output = 出力はありません。
log-copy-the-log = ログをコピー
log-call = 呼び出し
log-output = 出力
log-copy-the-call = 呼び出しをコピー
log-open-in-editor = エディターで開く
log-close = 閉じる

## チャット: ツール呼び出し内の他セッションへのリンク

# 開けないリンクの横の短い理由と、ツールチップ用の長い理由。
link-file-not-found = ファイルが見つかりません
link-file-not-found-long = { $file } は存在しません。
link-unreadable = 読み取れません
link-unreadable-long = { $file } を読み取れません: { $error }。
link-not-a-session = pi セッションではありません
link-not-a-session-long = { $file } は pi のセッションファイルではありません。

## プラグイン

plugin-show = 表示
plugin-hide = 隠す
plugin-cancel = キャンセル
# プラグインの質問の下のキーが何をするか: 「Enter 送信」「Esc キャンセル」。
plugin-key-submit = 送信
plugin-key-next = 次へ
plugin-key-cancel = キャンセル
plugin-key-move = 移動
plugin-key-toggle = 切り替え
plugin-key-pick = 選択
# API キーなどの秘密の入力欄の下。
plugin-secret-note = モデルやチャットではなくプラグインに送られます
plugin-next = 次へ
plugin-back = 戻る
# ゲームなど、プラグインがツール呼び出しに描画するビュー。
plugin-playing-elsewhere = より新しいメッセージでプレイ中
plugin-release-keyboard = Esc でキーボードを解放
plugin-click-to-play = クリックしてプレイ
plugin-starting = { $title } を開始中…
plugin-type-your-answer = 回答を入力してください
plugin-other = その他
plugin-already-loaded = プラグイン { $id } は読み込み済みです。{ $folder } のコピーを飛ばしました。
plugin-not-loaded = 読み込まれなかったプラグイン: { $errors }
plugin-input = 入力
plugin-secret-placeholder = 値を貼り付けるか入力してください
plugin-submit = 送信
plugin-unavailable = プラグイン「{ $name }」は利用できません: { $error }
plugin-no-messages = プラグイン「{ $name }」はメッセージを受け付けません: { $error }
plugin-could-not-start = プラグイン「{ $name }」を起動できませんでした: { $error }
plugin-stopped = プラグイン「{ $name }」がエラーで停止しました。{ $details }

## セッションの検索

search-placeholder = セッションを検索…
search-match-case = 大文字と小文字を区別
search-match-whole-words = 単語単位で一致
search-use-regular-expression = 正規表現を使用
search-invalid-regular-expression = 正規表現が無効です: { $error }
search-about = サイドバーにある全プロジェクトのセッションで、あなたの書き込みと pi の回答を検索します。ツール出力は検索されません。
search-no-matches = 一致なし
# { $matches } と { $sessions } は数値で文の形を選びます。{ $shown } は
# 読みやすい形で書いた { $matches }: 「1,204」。
search-found = { $matches ->
   *[other] { $shown } 件の一致
}（{ $sessions ->
   *[other] { $sessions } 件のセッション
}）
# { $found } は上のテキスト。
search-found-truncated = { $found }。{ $limit } 件で停止しました: 検索を絞り込むと残りを表示できます
search-matches = { $matches ->
   *[other] { $shown } 件の一致
}
search-searching = 検索中
search-more-lines = このセッションでさらに一致する行があります。開くと表示されます。
# 検索のタイトル。
search-title = セッションを検索
search-close-search = 検索を閉じる
search-regex-too-big = 正規表現が大きすぎます
search-untitled-session = 無題のセッション

## セッション内の検索（⌘F）: メッセージ上のバー

find-placeholder = このセッション内を検索…
find-no-matches = 一致なし
find-previous = 前の一致
find-next = 次の一致
find-close = 閉じる

## 変更パネル

changes-modified = 変更
changes-added = 追加
changes-deleted = 削除
changes-renamed = 名前変更
changes-untracked = 未追跡
changes-renamed-from = { $path } から名前変更
# 一覧の上: 「3 files  +12 −4」。
changes-files = { $count ->
   *[other] { $count } ファイル
}
changes-more-lines = { $count ->
   *[other] 表示されていない行が { $count } 行あります
}
changes-binary-file = バイナリファイル
changes-no-text-changes = テキストの変更はありません
changes-no-session = プロジェクトの変更を見るにはセッションを開いてください。
changes-reading-git-diff = git diff を読み込み中…
changes-not-a-repository = このプロジェクトは git リポジトリではありません。
changes-git-diff-failed = git diff に失敗しました: { $error }
changes-none = HEAD に対する変更はありません。
changes-title = HEAD に対する作業ツリー
changes-refresh = 更新
changes-unified = 統合
changes-split = 分割
changes-split-needs-room = 2 列で表示するにはパネルの幅が足りません
changes-could-not-run-git = git を実行できませんでした: { $error }
changes-git-exited-with = git が終了しました（{ $status }）
changes-review-add-comment = この行にレビューコメントを追加
changes-review-clear = レビューコメントをすべて削除
changes-review-comment-placeholder = エージェントへのレビューコメントを入力…
changes-review-count = レビューコメント { $count } 件
changes-review-delete = コメントを削除
changes-review-edit = コメントを編集
changes-review-save = 保存
changes-review-send = エージェントに送信

## ファイルパネル

files-reveal-in-finder = Finder で表示
files-show-in-file-manager = ファイルマネージャーで表示
files-no-session = プロジェクトのファイルを見るにはセッションを開いてください。
files-could-not-read = フォルダーを読み込めませんでした: { $error }
files-empty = このフォルダーは空です。
files-refresh = 更新
files-open-in-editor = エディターで開く
files-add-to-message = メッセージに追加
files-copy-relative-path = 相対パスをコピー

## ファイルビューアー

file-loading = 読み込み中…
file-empty = このファイルは空です。
file-binary = バイナリファイルのため、ここでは表示しません。
file-too-large = このファイルは { $megabytes } MB より大きく、ここでは表示できません。
file-read-failed = ファイルを読み込めませんでした: { $error }
file-image-failed = 画像を表示できませんでした: { $error }
file-image-too-large = この画像は大きすぎるため、ここでは表示できません。
file-preview = プレビュー
file-source = ソース
file-wrap = 折り返し
file-wrap-hint-on = 長い行を折り返します
file-wrap-hint-off = 長い行を横にスクロールします
file-edit = 編集
file-edit-hint = このファイルを編集
file-edit-too-large = 100 KB を超えるファイルはここでは編集できません
file-edit-not-utf8 = ここで編集できるのは UTF-8 のテキストだけです
file-edit-done = 完了
file-save = 保存
file-save-hint = ファイルを保存
file-save-failed = 保存できませんでした: { $error }
file-unsaved = 未保存の変更
file-disk-changed = 編集を始めてからディスク上のファイルが変更されました。
file-disk-gone = ファイルがディスクから削除されました。テキストはここに残っています。
file-disk-load = ファイルを読み込む
file-disk-overwrite = 上書き
file-close-dirty-question = { $name } への変更を保存しますか？
file-close-dirty-about = 保存しないと変更は失われます。
file-close-discard = 保存しない
file-changes-count = ±{ $count }
file-changes-count-hint = HEAD 以降の次の変更へ移動
file-find-placeholder = このファイル内を検索…
file-find-count = { $current } / { $total }
file-find-count-more = { $current } / { $total }+
# { $count } は数値で文の形を選びます。{ $shown } は読みやすい形で書いた
# { $count }: 「1,204」。
file-status-lines = { $count ->
   *[other] { $shown } 行
}
file-status-chars = { $count ->
   *[other] { $shown } 文字
}
file-status-eol-mixed = 混在した改行コード
# ファイルタブの下部に表示するファイルサイズ。{ $size } はその単位での数値: 「512」「1.5」。
file-status-bytes = { $size } B
file-status-kilobytes = { $size } KB
file-status-megabytes = { $size } MB
file-status-gigabytes = { $size } GB

## 設定

settings-no-such-theme = テーマフォルダーに「{ $name }」というテーマがありません。システムの外観に従います。
settings-could-not-save = 保存できませんでした: { $error }
settings-not-an-object = ファイルには1つの JSON オブジェクトが必要です
settings-theme-file-empty = "themes" にテーマがありません
settings-theme-needs-background = "background" 色が必要です（または "style": {"{"}"editor.background"{"}"}）
# プラグインの設定に打ち込んだ値。{ $setting } はそのタイトル。
settings-does-not-fit = 「{ $text }」は { $setting } に合いません。
settings-theme-not-loaded = テーマを読み込めませんでした: { $error }
settings-width-standard = 標準
settings-width-wide = 広め
settings-width-full = 全体
settings-new-theme = 新しいテーマ
settings-could-not-create-a-theme = テーマを作成できませんでした: { $error }
settings-open-the-themes-folder = テーマフォルダーを開く
# 文字サイズの周りのボタン。
settings-smaller = 小さく
settings-larger = 大きく
settings-title = 設定
settings-about = { $file } に保存されます。ファイルが唯一の情報源です: 手で編集するかエージェントに変更させると、保存時にアプリが反映します。
settings-open-settings-json = settings.json を開く
settings-file-unreadable = settings.json を読み込めませんでした。以前の設定が有効なままです: { $error }
settings-model-providers = モデルプロバイダー
settings-language = 言語
settings-language-about = インターフェースの言語です。システムは端末の言語に従います。pi やモデルが書く内容はそのままです。
# 言語の最初の選択肢: システムに従う。
settings-language-system = システム
settings-your-languages = あなたの言語
settings-your-languages-about = { $folder } にある Fluent ファイル。de.ftl のように新しい言語の名前を付けたファイルは追加され、上にある言語の名前を付けたファイルはそのテキストを変更します。編集は保存時に反映されます。
settings-new-language = 新しい言語
settings-could-not-create-a-language = 言語ファイルを作成できませんでした: { $error }
settings-open-the-languages-folder = 言語フォルダーを開く
settings-appearance = 外観
settings-theme-palette = テーマパレット
settings-theme-palette-about = インターフェースとコード用の組み込みの色。
settings-theme-mode = テーマモード
settings-mode-system = システム
settings-mode-light = ライト
settings-mode-dark = ダーク
settings-theme-mode-about = システムは端末のライト/ダークの外観に従います。
settings-your-themes = あなたのテーマ
settings-your-themes-about = { $folder } にある JSON ファイル。6色で足ります。Zed のテーマも使えます。編集は保存時に反映されます。
settings-chat-width = チャット幅
settings-chat-width-about = メッセージとメッセージ欄の幅は最大 { $width } px です。別の幅は settings.json で設定できます。
settings-chat-width-full-about = メッセージとメッセージ欄はウインドウの全幅を使います。
settings-scrollbar = スクロールバー
settings-scrollbar-about = システムは端末に従います: macOS では「スクロールバーを表示」の設定、Windows と Linux では常に表示です。
settings-scrollbar-system = システム
settings-scrollbar-always = 常に表示
settings-scrollbar-never = 表示しない
settings-file-tabs = ファイルタブ
settings-file-tabs-about = ファイルパネルから開いたファイルを表示する場所です。
settings-file-tabs-tabs = タブ
settings-file-tabs-pane = サイドペイン
settings-send-key = メッセージの送信
settings-send-key-about = 「pi と同じ」は pi のフォルダーの keybindings.json のキーを使います。組み合わせキーのときは Enter で改行します。
settings-send-key-pi = pi と同じ
settings-status-bar = ステータスバー
settings-status-bar-about = ウインドウ下部のバー。モデル、コンテキスト、プランの上限を表示します。
settings-status-bar-show = 表示
settings-status-bar-hide = 非表示
settings-fonts = フォント
settings-interface-font = インターフェースフォント
settings-interface-font-about = インターフェース全体のフォントファミリー。".SystemUIFont" はシステムフォントです。
settings-interface-size = インターフェースのサイズ
settings-interface-size-about = インターフェースを拡大・縮小します：テキスト、アイコン、行、ボタン。メッセージとコードはそれぞれのサイズのままです。
settings-message-size = メッセージサイズ
settings-message-size-about = あなたのメッセージとエージェントの回答の文字サイズ。
settings-code-font = コードフォント
settings-code-font-about = コードブロック・ツール出力・インラインコードのフォントファミリー。
settings-code-size = コードサイズ
settings-code-size-about = メッセージ内のコードブロックと開いたファイルの文字サイズ。
settings-updates = アップデート
settings-auto-update = アプリの更新
settings-auto-update-about = 「自動」は新しいバージョンをバックグラウンドでダウンロードし、再起動は好きなときに行えます。「先に確認」は新しいバージョンがあることを知らせ、クリックするとダウンロードします。「オフ」は「アップデートを確認」を使ったときだけ探し、その場合も先に確認します。
settings-auto-update-auto = 自動
settings-auto-update-ask = 先に確認
settings-auto-update-off = オフ

## 設定: pi をモデルプロバイダーにログイン

login-filter-placeholder = プロバイダーを検索…
login-pi-is-not-ready-yet = pi の準備がまだ整っていません。
login-your-answer = あなたの回答
login-could-not-start-pi = pi を起動できませんでした: { $error }
login-done = pi は { $provider } を使えるようになりました。
login-done-reloaded = pi は { $provider } を使えるようになりました。開いていたセッションを再読み込みしました。
login-done-reload-later = pi は { $provider } を使えるようになりました。作業が終わったらセッションを再読み込み（⌘⇧R）すると、それらも使えるようになります。
login-could-not-answer-pi = pi に回答できませんでした: { $error }
login-logged-out = { $provider } からログアウトしました。開いているセッションは再読み込み（⌘⇧R）するまで使い続けます。
login-about = アカウントや API キーで pi をプロバイダーにログインします。pi のターミナルでの /login と同じです。サインインは pi が行い、認証情報は { $file } に保持されます。このアプリはそれを読みません。
login-asking-pi-about-providers = pi にプロバイダーを問い合わせ中
login-could-not-list-providers = プロバイダーを一覧できませんでした: { $error }
# 準備ができたプロバイダーが認証情報をどこから得たか。
login-how-account = アカウント
login-how-api-key = API キー
login-how-stored = 保存された認証情報
login-how-environment = 環境変数または models.json
login-no-provider-yet = pi にはまだプロバイダーが設定されていません。
login-ready = 準備完了
# プロバイダーのボタンの列の前。
login-log-in-to = ログイン先
login-more-providers = ほか { $count } 件: 入力して探せます
login-no-provider-matches = 一致するプロバイダーがありません。pi がログインできるものを列挙します。
login-logging-in-to = { $provider } にログイン中
login-logged-in-to = { $provider } にログインしました
login-cancelled = { $provider } へのログインをキャンセルしました
login-did-not-finish = { $provider } へのログインが完了しませんでした
login-open-in-the-browser = ブラウザーで開く
login-log-out = ログアウト
login-send = 送信
login-use-an-api-key-instead = 代わりに API キーを使う
login-cancel = キャンセル
login-close = 閉じる
login-could-not-run-pi = pi を実行できませんでした: { $error }
login-no-provider-list = pi がプロバイダーを一覧しませんでした
login-logout-failed = pi の認証ログアウトに失敗しました

## pi のバージョン、pi と拡張機能の更新

piup-not-tested-tooltip = このアプリは pi { $major }.{ $minor }.x まで検証されています。動くはずですが、アプリの更新を確認してください。
piup-works = このバージョンの Pi GPUI で動作します。
piup-not-tested = このアプリではまだ検証されていません（{ $major }.{ $minor }.x まで検証済み）。動くはずですが、何か壊れたらアプリの更新を確認してください。
piup-too-new = このアプリは pi { $major }.x に対応しています。先に Pi GPUI を更新するか、pi { $latest } に対応したバージョンを待ってください。
piup-title = pi の更新
piup-update-pi = pi を更新
piup-updating-pi-to = pi を { $latest } に更新中
piup-check-for-app-updates = アプリの更新を確認
piup-updating-package = { $package } を更新中
piup-update = 更新
piup-extension-updates = 拡張機能の更新
# 更新の後。{ $label } は上の「Updating …」テキストの1つ。
piup-done = { $label }: 完了しました。
piup-done-reloaded = { $label }: 完了しました。開いていたセッションを再読み込みしました。
# 一部のセッションは再読み込みされませんでした。pi がそこで作業中だからです。
piup-done-reload = { $label }: 完了しました。pi が作業中のセッションは、再読み込み（⌘⇧R）するまで前のバージョンのままです。
piup-failed = { $label } に失敗しました: { $error }
# pi のバージョンの横にあるボタンと、その確認の結果。
piup-check = pi と拡張機能の更新を確認
piup-checking = 確認中…
piup-up-to-date = pi と拡張機能は最新です。
piup-check-failed = 更新を確認できませんでした: { $error }
# 拡張機能に更新があるときのタイトルバー。
piup-extensions = { $count ->
   *[other] { $count } 件の拡張機能
}
piup-update-all = { $count } 件をすべて更新
piup-updating-extensions = { $count ->
   *[other] { $count } 件の拡張機能を更新中
}

appup-available = Pi GPUI { $version } が利用できます
appup-title = Pi GPUI の更新
appup-about = バックグラウンドでダウンロードします。準備ができると、タイトルバーに「再起動して更新」が表示されます。
appup-download = ダウンロード
appup-see-changes = 変更点を見る

## pi の実行

pi-not-found = pi が見つかりません。pi をインストールするか、PI_EXECUTABLE にパスを設定してください。
pi-version-unreadable = { $program } のバージョンを読み取れませんでした: { $details }
pi-too-old = インストールされている pi { $version }（{ $program }）は古すぎます: このアプリには pi { $needed } 以降が必要です。pi を更新してからアプリを開き直してください。
pi-too-new = インストールされている pi { $version }（{ $program }）は新しいメジャーバージョンです: このアプリは pi { $major }.x に対応しています。アプリの更新を確認してください。
# セットアップが指す pi が無い。
pi-no-such-file = そのようなファイルはありません
pi-could-not-run-pi = pi を実行できませんでした: { $error }
pi-update-failed = pi の更新に失敗しました
pi-unexpected-output = 予期しない出力 `{ $output }`
pi-exited-with = 終了しました（{ $status }）
pi-timed-out = タイムアウトし、停止できませんでした: { $error }
pi-no-answer = { $seconds } 秒以内に応答がありません
pi-exited-before-rename = セッションの名前を変更する前に pi が終了しました
pi-rename-failed = 名前の変更に失敗しました
pi-process-stopped = プロセスは停止しています
pi-process-no-input = プロセスは入力を受け付けません

## アプリの更新

update-not-in-dev-build = 更新はインストール版のアプリで動きます（開発ビルドでは動きません）
update-download-gone = ダウンロードした更新が消えました。もう一度ダウンロードします
update-could-not-restart = 再起動して更新できませんでした: { $error }
update-app-not-found = 再起動するアプリが見つかりませんでした: { $error }
update-could-not-relaunch = 再起動できませんでした: { $error }。アプリをもう一度開いてください
update-unexpected-answer = GitHub からの予期しない応答: { $error }
update-could-not-run-curl = curl を実行できませんでした: { $error }
update-rate-limited = GitHub がこのネットワークからの更新確認を一時的に制限しています。アプリは後で自動的に再試行します。
update-github-did-not-answer = GitHub が応答しませんでした: { $error }
update-no-home = ホームディレクトリがありません
update-no-app-inside = ダウンロードしたものの中にアプリがありません
update-wrong-app = ダウンロードしたのは Pi GPUI { $version } ではありません（{ $identifier } { $found }）
update-cannot-write-move = { $folder } のアプリの隣に書き込めませんでした（{ $error }）。書き込めるフォルダーにアプリを移動してください
update-app-does-not-run = ダウンロードしたアプリは動作しません: { $error }
update-wrong-version = ダウンロードしたのは Pi GPUI { $version } ではありません（{ $found }）
update-cannot-write = { $folder } のアプリの隣に書き込めませんでした（{ $error }）
update-could-not-replace = アプリを置き換えできませんでした: { $error }
update-could-not-install = 更新をインストールできませんでした: { $error }
update-app-has-no-name = アプリに名前がありません
update-missing-key = ダウンロードしたものに { $key } がありません
update-not-signed-by-developer = この更新は Pi GPUI の開発者の署名がないため、インストールしませんでした。今のバージョンのままです（{ $error }）
update-not-signed = Pi GPUI { $version } には署名がないため、インストールしませんでした。今のバージョンのままです。新しいリリースには、すべてのビルドが終わってから署名が付きます。
update-signature-not-valid = Pi GPUI { $version } の署名が正しくないため、インストールしませんでした。今のバージョンのままです
update-signature-other-version = Pi GPUI { $version } の署名はバージョン { $found } のものなので、インストールしませんでした。今のバージョンのままです
update-signature-other-file = 更新の署名に { $file } が含まれていないため、インストールしませんでした。今のバージョンのままです
update-download-changed = ダウンロードしたファイルは署名されたものと違うため、インストールしませんでした。今のバージョンのままです

## セッションファイルの削除

trash-failed = ファイルをゴミ箱へ移動できませんでした
trash-failed-recycle-bin = ファイルをごみ箱へ移動できませんでした
trash-no-tool = ゴミ箱ツールが見つかりません（gio、kioclient、trash-cli をインストールしてください）

## 日付と期間

# { $month } は 1 から 12 の数値。
month-short = { $month ->
    [1] 1月
    [2] 2月
    [3] 3月
    [4] 4月
    [5] 5月
    [6] 6月
    [7] 7月
    [8] 8月
    [9] 9月
    [10] 10月
    [11] 11月
   *[12] 12月
}
# メッセージが送られたとき: 「11月12日 14:05」「2025年11月12日 14:05」、
# ツールチップでは「2025年11月12日 14:05:09」。
time-this-year = { month-short }{ $day }日 { $time }
time-other-year = { $year }年{ month-short }{ $day }日 { $time }
time-full = { $year }年{ month-short }{ $day }日 { $time }
# サイドバーでセッションが最後に使われてからの時間: 「今」「5分」「2時間」「3日」。
# 短く保ってください。
age-now = 今
age-minutes = { $count }分
age-hours = { $count }時間
age-days = { $count }日
# ツールの実行時間: 「850 ms」「4.2 s」「3 m 05 s」。
duration-ms = { $ms } ms
duration-s = { $seconds } s
duration-m-s = { $minutes } m { $seconds } s
# 制限のリセットやプロンプトキャッシュの期限までの残り時間。
until-under-a-minute = 1分未満
until-minutes = { $minutes }分
until-hours = { $hours }時間 { $minutes }分
until-days = { $days }日 { $hours }時間
# サブスクリプションプランの制限。
limit-weekly = 週間制限
limit-monthly = 月間制限
# In the bar at the bottom of the window; very little room.
status-limit-monthly = 月間
status-limit-weekly = 週間
status-limit-daily = 日間
status-limit-hours = { $hours }時間
status-usage-context = コンテキスト { $percent }%
# In place of the cost: the model runs on this computer.
status-usage-local = ローカル
status-usage-tooltip = クリックして詳細を表示
limit-daily = 1日の制限
limit-hours = { $hours }時間の制限
limit-minutes = { $minutes }分の制限

## pi セットアップ: プロジェクトごとの独自の pi

setups-not-a-list = "pi_setups" はセットアップの一覧である必要があります。
setups-no-name = "pi_setups" のセットアップ { $number } に "name" が無いため除外しました。
setups-duplicate = 「{ $name }」という名前のセットアップが2つあります。2つ目は除外しました。
setups-project-twice = { $project } はセットアップ「{ $first }」と「{ $second }」の両方にあります。「{ $first }」で実行します。
# pi がこれらのプロジェクトで作業中のため、セッションは再起動されませんでした。
setups-reload-to-apply = { $projects } の pi セットアップが変わりました。pi の作業が終わったらセッションを再読み込み（⌘⇧R）すると反映されます。
# 設定のセクション。
setups-title = pi セットアップ
setups-about = セットアップはプロジェクトで pi をどう動かすかを定めます: どの pi を使い、どのエージェントフォルダー（独自のアカウント・設定・拡張機能を含む）を使うか。どのセットアップにも属さないプロジェクトはデフォルトの pi で動きます。pi の変数と引数は settings.json で設定します。
# システムで見つかった pi（独自のエージェントフォルダー付き）。
setups-default = デフォルト
# サイドバーのプロジェクトのメニュー。
setups-menu-title = このプロジェクトを実行する pi
setups-manage = セットアップを管理…
setups-new = 新しいセットアップ
# 新しいセットアップに付く名前。
setups-new-name = セットアップ { $number }
setups-remove = セットアップを削除
setups-field-name = 名前
setups-field-agent-dir = エージェントフォルダー
setups-field-pi = pi
# セットアップの空の pi 欄に表示。
setups-field-pi-placeholder = システムで見つかった pi
setups-projects = { $count ->
   *[other] { $count } 件のプロジェクト
}
# セットアップは settings.json で環境変数と引数も設定します。
setups-extras = 変数: { $variables }、引数: { $arguments }
# モデルプロバイダーの一覧の上: 誰のアカウントか。
setups-providers-of = アカウントの持ち主:

## Setups on other machines

# Section on the Settings page: machines that run pi for the app, reached with ssh.
remote-title = ほかのマシン
remote-about = pi は別のマシンで動き、アプリは ssh で接続します。アプリを閉じたり接続が切れたりしても、pi はそこで作業を続けます。ssh はパスワードなしでログインできる必要があります。初回接続時に、アプリはそのマシンの ~/.pi-gpui に小さな補助プログラムを置きます。削除するにはこのフォルダーを消してください。
remote-new = マシンを追加

# What comes after "ssh": a name from ~/.ssh/config or user@address.
remote-field-host = ssh のアドレス
remote-field-pi-placeholder = そのマシンで見つかった pi
remote-connected = { $host } に接続済み
remote-connecting = { $host } に接続中…
remote-installing = { $host } を準備中…
remote-retry = 再接続
remote-reload = このマシンの pi と開いているセッションを再読み込み
remote-goes-on = pi は { $host } で作業を続けます。サイドバーの緑の点が目印で、そこから停止もできます。
remote-add-project = プロジェクトを追加
remote-no-projects = プロジェクトはまだありません
remote-folder-placeholder = そのマシンのフォルダー
# The dialog that chooses a folder there. $name is the name of the setup.
remote-folder-title = { $name } にプロジェクトを追加
# In place of the version in the sidebar; very little room.
remote-no-pi = pi なし

# The panel of a machine, opened from its row in the sidebar.
machine-panel-open = このマシンの状態、セッション、アップデート
# Under a number: how many pi processes there do this.
machine-panel-working = 作業中
machine-panel-asking = 返答待ち
machine-panel-idle = 待機中
machine-panel-system = システム
# Since when the machine is on; the value is one of the three times below.
machine-panel-uptime = 稼働時間
# Busy cores on average over the last minute.
machine-panel-load = 負荷
machine-panel-load-of = { $cores } コア中 { $load }
machine-panel-memory = 使用中のメモリ
machine-panel-disk-free = ディスクの空き
# An amount of memory or disk, like "8 GB of 16 GB".
machine-panel-of = { $total } 中 { $part }
machine-panel-days = { $days } 日 { $hours } 時間
machine-panel-hours = { $hours } 時間 { $minutes } 分
machine-panel-minutes = { $minutes } 分
machine-panel-check = アップデートを確認
machine-panel-reload = pi を再読み込み
machine-panel-old-helper = このマシンの補助プログラムは古いバージョンのアプリのものです。何も作業していないときに「pi を再読み込み」を押すと置き換えられます。

remote-not-a-folder = フォルダーではありません。
remote-offline-title = { $host } に接続していません
remote-chip-offline = { $host }: 未接続
remote-try-in-a-terminal = ターミナルで試す
remote-setups-not-a-list = "remote_setups" はセットアップのリストにしてください。
remote-setups-no-host = "remote_setups" の { $number } 番目のセットアップには ssh で使える "host" がないため、無視しました。
remote-upload-failed = { $file } を { $host } にコピーできませんでした: { $error }
remote-upload-folder = { $file } はフォルダーです。別のマシンのセッションに添付できるのはファイルだけです。
remote-upload-too-big = { $file } は大きすぎます。別のマシンにコピーできるのは 100 MB までです。

# Above the message field while the connection is lost.
remote-chat-offline = 接続が切れました。pi は { $host } で作業を続けています。再接続中…
remote-chat-sending = 送信中
remote-chat-cut-off = 接続が切れている間に、pi は作業を終える前に停止しました。続けるように伝えてください。

# $reason is a sentence from below or ssh's own words.
machine-not-connected = { $host } に接続していません: { $reason }
machine-no-answer = { $host } が応答しません。
machine-lost = { $host } との接続が切れました。
machine-no-login = { $host } にログインできませんでした。ssh は鍵を使い、パスワードなしで動く必要があります。
machine-unknown-host-key = ssh はまだ { $host } の鍵を知りません。ターミナルで一度 ssh 接続して確認してください。
machine-no-ssh = ssh を起動できませんでした: { $error }
machine-other-version = { $host } では別バージョンのアプリの補助プログラムがまだ動いています。両方のコンピューターでアプリを更新してください。
machine-unknown-system = { $host } は { $system } です。アプリが pi を動かせるのは macOS と Linux（x86_64 と arm64）だけです。
machine-program-missing = このビルドには { $target } 用の補助プログラムが含まれていません。
machine-install-failed = { $host } で補助プログラムを起動できませんでした。
machine-pi-gone = 接続がない間に pi が終了しました。マシンの再起動などが考えられます。セッションは保存されています。続けるには再読み込みしてください。

# After "pi stopped": why.
machine-pi-taken = このセッションは別のウインドウまたは別のコンピューターで開かれました。
machine-wrong-project = このプロジェクトのマシンは、どのセットアップにもありません。
pi-not-found-there = { $host } に pi が見つかりません。そこにインストールするか、設定でパスを指定してください。

# Workbench additions
settings-mention-color = ファイルメンション
settings-mention-color-about = メッセージ内の @ ファイル参照のハイライト色。settings.json で任意の16進カラーも指定できます。
settings-mention-color-accent = アクセント
settings-mention-color-blue = ブルー
settings-mention-color-green = グリーン
settings-mention-color-amber = アンバー
settings-mention-color-purple = パープル
settings-mention-color-red = レッド
chat-commands-and-skills = コマンドとスキル (/)
chat-menu-clone = セッションを複製
chat-menu-copy-last = 最後の回答をコピー
chat-menu-export-html = HTML をエクスポート
chat-menu-session-info = セッション情報
chat-queue-followup = フォローアップをキューに追加
chat-shell-mode = シェルモード (!コマンド)
chat-shell-placeholder = このプロジェクトでシェルコマンドを実行…
chat-steer = 割り込み
notify-needs-input = 入力を待っています
notify-needs-input-title = 入力を待っています: { $title }
notify-run-finished = 応答が完了しました
settings-behavior = 動作
settings-notify-on-complete = 完了通知
settings-notify-on-complete-about = ウィンドウが非アクティブなときに、応答完了や入力待ちをデスクトップ通知でお知らせします。
titlebar-session-actions = セッション操作
changes-ask-review = エージェントにファイルレビューを依頼
changes-ask-review-all = エージェントに全変更のレビューを依頼
changes-branch = 現在のブランチ: { $branch }
changes-commit = コミット
changes-commit-placeholder = コミットメッセージ…
changes-commit-staged = コミット ({ $count })
changes-commit-tooltip = ステージ済みの変更をコミット
changes-committed = 変更をコミットしました。
changes-committed-hash = { $hash } をコミットしました。
changes-discard = 破棄
changes-discard-confirm = { $path } の未コミットの変更を破棄しますか？
changes-discard-file = 変更を破棄
changes-none-staged = ステージ済みなし
changes-stage-all = すべての変更をステージ
changes-stage-before-commit = コミット前に少なくとも 1 つのファイルをステージしてください。
changes-stage-file = ファイルをステージ
changes-staged-count = { $count } 件ステージ済み
changes-suggest-commit = コミットメッセージを下書き
changes-unstage-all = すべてアンステージ
changes-unstage-file = アンステージ
palette-cmd-quick-open = ファイルをクイックオープン…
palette-cmd-reload-sessions = セッションを再読み込み
palette-commands-placeholder = コマンド、セッション、または @ファイルを入力…
palette-files-placeholder = このプロジェクトのファイルを開く（> でコマンドへ切替）…
palette-footer-hint = ↑↓ 移動 · Enter 開く · Esc 閉じる · > コマンド · @ ファイル
palette-group-app = アプリ
palette-group-files = ファイル
palette-group-session = セッション
palette-group-view = 表示
palette-indexing-files = プロジェクトファイルをインデックス中…
palette-new-in-project = { $project } で新規セッション
palette-no-matches = 一致する結果がありません
palette-no-project = ファイルを参照するにはまずプロジェクトを開いてください
palette-tab-commands = コマンド
palette-tab-files = ファイル
resources-about = { $folder } とアクティブプロジェクトの .pi 設定の読み取り専用ビュー。
resources-endpoint-offline = オフライン
resources-endpoint-online = オンライン · { $ms } ms
resources-endpoint-online-models = オンライン · { $ms } ms · { $count } モデル
resources-endpoint-remote = リモート
resources-extensions-empty = 拡張機能やパッケージはインストールされていません。
resources-extensions-title = 拡張機能とパッケージ
resources-loading = pi 設定を確認中…
resources-mcp-empty = mcp.json に MCP サーバーが設定されていません。
resources-mcp-title = MCP サーバー
resources-models-empty = models.json にカスタムまたはローカルプロバイダーが設定されていません。
resources-models-title = ローカル＆カスタムモデル
resources-open-agent-dir = pi エージェントフォルダを開く
resources-scope-global = グローバル
resources-scope-project = プロジェクト
resources-skills-empty = スキルやプロンプトテンプレートが見つかりません。
resources-skills-title = スキルとプロンプトテンプレート
resources-title = 拡張機能・スキル・MCP・モデル
titlebar-command-palette = コマンドパレット
chat-mode-ask = 確認
chat-mode-ask-tooltip = 確認モード：編集やシェルコマンド実行前に確認します。クリックで切替（自動 / 確認 / プラン）。
chat-mode-auto = 自動
chat-mode-auto-tooltip = 自動モード：確認なしでツールを実行します。クリックで切替（自動 / 確認 / プラン）。
chat-mode-plan = プラン
chat-mode-plan-tooltip = プランモード：読み取り専用分析。編集とシェルコマンドをブロックします。クリックで切替。
checkpoint-already-matches = ワークスペースのファイルはすでにこのチェックポイントと一致しています。
checkpoint-checking-diff = チェックポイントとの差分を確認中…
checkpoint-confirm-title = このメッセージより前の状態にファイルを復元しますか？
checkpoint-files-will-change = { $count } 件のファイルが元に戻されます：{ $files }
checkpoint-restore-and-rewind = ファイルを復元してチャットも巻き戻す
checkpoint-restore-failed = チェックポイントを復元できませんでした：{ $error }
checkpoint-restore-only = ファイルのみ復元
checkpoint-restore-tooltip = このターン前のチェックポイントへファイルを復元
checkpoint-restored = チェックポイントから { $count } 件のファイルを復元しました。
mission-active-sessions = 開いているセッション
mission-no-open-sessions = 開いているセッションはまだありません。サイドバーから開始してください。
mission-recent-sessions = 最近のセッション
mission-stat-projects = { $count } プロジェクト
mission-stat-ready = { $count } 待機中
mission-stat-running = { $count } 実行中
mission-stat-waiting = { $count } 入力待ち
mission-status-waiting = 入力待ち
mission-subtitle = 全プロジェクトの実行中・入力待ち・最近のセッションを一覧表示します。
mission-title = ミッションコントロール
panel-terminal = ターミナル
terminal-clear = 画面をクリア (Ctrl+L)
terminal-copy = 表示中のターミナルテキストをコピー
terminal-exited = シェルが終了しました
terminal-exited-code = シェルが終了しました ({ $code })
terminal-restart = シェルを再起動
terminal-new-tab = 新しいターミナルタブ
terminal-close-tab = ターミナルタブを閉じる
terminal-spawn-failed = シェルを起動できませんでした：{ $error }
worktree-badge-tooltip = Git worktree { $branch }（メインリポジトリ：{ $repo }）。クリックで操作。
worktree-commit-first = マージする前にこの worktree の未コミット変更をコミットまたは破棄してください。
worktree-created = ブランチ { $branch } に分離 worktree を作成しました。
worktree-creating = 分離 Git worktree を作成中…
worktree-failed = worktree を作成できませんでした：{ $error }
worktree-main-dirty = メインリポジトリに未コミットの変更があります。先にコミットまたはスタッシュしてください。
worktree-merge-back = ブランチをメインリポジトリへマージ
worktree-merged = { $branch } をメインリポジトリへマージしました（{ $summary }）。
worktree-merging = { $branch } をメインリポジトリへマージ中…
worktree-needs-commit = worktree を作成するには最低 1 つのコミットが必要です。
worktree-new-session = 新規 worktree セッション
worktree-remove = worktree を削除
worktree-removed = worktree { $branch } を削除しました。
worktree-stop-before-remove = 削除する前にこの worktree で実行中のセッションを停止してください。
worktree-view-changes = 変更パネルを開く
status-usage-unlimited = 無制限
status-usage-unlimited-local = 無制限（ローカル）
status-usage-tokens = { $tokens } tok
limit-quota = クォータ制限
status-limit-quota = 枠
changes-branch-none = { $base } より先のブランチコミットはありません。
changes-ci-failed = { $count } 件失敗
changes-create-pr = PR を作成
changes-create-pr-tooltip = GitHub でプルリクエストを作成または開く
changes-discard-hunk = このハンクを破棄
changes-discard-hunk-confirm = { $path } のハンク #{ $hunk } を破棄しますか？元に戻せません。
changes-fix-ci = CI を修正
changes-fix-ci-tooltip = 失敗した CI チェックの調査と修正をエージェントに依頼
changes-open-in-editor = 外部エディタで開く
changes-pr-checking = PR を確認中…
changes-pr-created = プルリクエストを作成しました
changes-publish-branch = 公開
changes-publish-branch-tooltip = { $branch } をプッシュして追跡ブランチを設定
changes-push = プッシュ
changes-push-ahead-behind = ブランチをプッシュ（先行 { $ahead }、遅延 { $behind }）
changes-push-tooltip = コミット済み変更をリモートにプッシュ
changes-pushed-branch = { $branch } をプッシュしました
changes-scope-branch = ブランチ
changes-scope-branch-tooltip = { $base } に対するすべてのブランチ変更を表示
changes-scope-working = 作業ツリー
changes-scope-working-tooltip = 未コミットの作業ツリー変更を表示
changes-stage-hunk = このハンクをステージ
changes-unstage-hunk = このハンクのステージを解除
changes-view-split = 分割
changes-view-split-tooltip = 左右比較の差分表示
changes-view-unified = 統合
changes-view-unified-tooltip = 統合差分表示
