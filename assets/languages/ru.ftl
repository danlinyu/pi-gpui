# Pi GPUI in Russian. The source of every text is en.ftl next to this file;
# a text that is missing here is shown in English.
#
# Keep the ids and the { $names } as they are. Shortcuts are written the macOS
# way (⌘⇧R); on Linux and Windows the app shows them as Ctrl+Shift+R.

# The name of this language, in the language itself.
language-name = Русский

## The menu bar

menu-about = О программе Pi GPUI
menu-check-for-updates = Проверить обновления…
menu-settings = Настройки…
menu-services = Службы
menu-hide = Скрыть Pi GPUI
menu-hide-others = Скрыть остальные
menu-show-all = Показать все
menu-quit = Завершить Pi GPUI
menu-file = Файл
menu-new-session = Новая сессия
menu-close-session = Закрыть сессию
menu-reload-sessions = Перезагрузить сессии проекта
menu-reload-all-sessions = Перезагрузить все сессии
menu-add-project = Добавить проект…
menu-search-sessions = Поиск по сессиям…
menu-edit = Правка
menu-undo = Отменить
menu-redo = Повторить
menu-cut = Вырезать
menu-copy = Скопировать
menu-paste = Вставить
menu-select-all = Выбрать все
menu-find = Найти…
menu-find-next = Найти далее
menu-find-previous = Найти предыдущее
menu-view = Вид
menu-left-panel = Левая панель
menu-right-panel = Правая панель
menu-files = Файлы
menu-changes = Изменения
menu-session-tree = Дерево сессии
menu-change-model = Сменить модель
menu-toggle-details = Развернуть или свернуть детали шагов
menu-bigger-text = Крупнее
menu-smaller-text = Мельче
menu-default-text-size = Обычный размер текста
menu-enter-full-screen = Перейти в полноэкранный режим
menu-window = Окно
menu-minimize = Свернуть
menu-zoom = Изменить масштаб

## The title bar

titlebar-working = Работает
titlebar-ready = Готово
titlebar-stopped = Остановлено
titlebar-settings = Настройки
titlebar-search = Поиск
titlebar-session-tree = Дерево сессии
titlebar-collapse-step-details = Свернуть детали шагов
titlebar-expand-step-details = Развернуть детали шагов
titlebar-settings-and-more = Настройки и другое
titlebar-left-panel = Левая панель
titlebar-right-panel = Правая панель
titlebar-downloading = Загрузка { $version }
titlebar-restart-to-update = Перезапустить и обновить
titlebar-downloaded = Версия Pi GPUI { $version } загружена
titlebar-dismiss = Скрыть
titlebar-minimize = Свернуть
titlebar-restore = Восстановить
titlebar-maximize = Развернуть
titlebar-close = Закрыть

## The side panels

panel-projects = Проекты
panel-files = Файлы
panel-changes = Изменения

## Tabs and the sidebar

hub-empty-no-projects = Добавьте папку проекта, чтобы начать
hub-empty-no-session = Выберите сессию слева или начните новую
hub-add-project = Добавить проект
hub-new-session = Новая сессия
hub-close-question = Закрыть «{ $title }»?
hub-close-about = pi ещё работает в этой сессии. Если закрыть её, работа остановится. Сама сессия сохранится.
hub-close = Закрыть
hub-stop-pi = Остановить pi
hub-stop-question = Остановить pi в «{ $title }»?
hub-stop = Остановить
hub-cancel = Отмена
hub-projects-not-saved = Не удалось сохранить список проектов: { $error }
hub-close-all-sessions = Закрыть все сессии
hub-settings = Настройки
hub-close-settings = Закрыть настройки
hub-close-session = Закрыть сессию
hub-close-file = Закрыть файл
hub-search-sessions = Поиск по сессиям
# The menu of a side panel.
hub-move-to-the-left = Переместить влево
hub-move-to-the-right = Переместить вправо
hub-hide-panel = Скрыть панель
hub-check-for-updates = Проверить обновления
hub-about = О программе Pi GPUI
hub-quit = Выйти
hub-reload-project = Перезагрузить сессии этого проекта
hub-remove-while-running = Идёт работа: сначала остановите её
hub-remove-project = Убрать из списка
hub-hide-hidden-sessions = Спрятать скрытые сессии
hub-no-sessions-yet = Сессий пока нет
hub-loading-sessions = Загрузка сессий…
# The "…" button on a session of the sidebar.
hub-more = Ещё
# The eye button on a session of the sidebar.
hub-show-hidden-toggle = Показать
hub-hide-toggle = Скрыть
hub-move-to-trash = Переместить в Корзину
hub-rename = Переименовать
hub-show-session = Показать сессию
hub-hide-session = Скрыть сессию
hub-delete-menu = Удалить…
hub-session-name = Название сессии
hub-pi-not-ready = pi ещё не готов, попробуйте через пару секунд.
# { $holder } is the name of another program, or the text of hub-another-app.
hub-rename-open-elsewhere = Эта сессия открыта в { $holder }. Переименуйте её там или сначала закройте.
hub-could-not-rename = Не удалось переименовать сессию: { $error }
hub-close-all-about = При закрытии работа остановится. Сами сессии сохранятся.
hub-close-all = Закрыть все
hub-delete-question = Удалить «{ $title }»?
hub-delete-about = Файл сессии переместится в Корзину, оттуда его можно восстановить.
hub-delete-confirm = Удалить
hub-delete-open-elsewhere = Эта сессия открыта в { $holder }. Сначала закройте её там.
hub-could-not-delete = Не удалось удалить сессию: { $error }
hub-hidden-sessions = { $count ->
    [one] { $count } скрытая сессия
    [few] { $count } скрытые сессии
   *[many] { $count } скрытых сессий
}
hub-close-all-question = { $count ->
    [one] pi работает в { $count } сессии. Всё равно закрыть все?
   *[other] pi работает в { $count } сессиях. Всё равно закрыть все?
}

## Notices and questions of the window

hub-up-to-date = Pi GPUI { $version }: это последняя версия.
hub-update-ready = Версия Pi GPUI { $version } готова: нажмите «Перезапустить и обновить» в заголовке окна.
hub-update-available = Доступна версия Pi GPUI { $version }: нажмите на неё внизу левой панели, чтобы посмотреть изменения и загрузить.
hub-update-failed = Не удалось обновить: { $error }
hub-updated = Приложение обновлено до Pi GPUI { $version } (с { $previous }).
hub-restart-question = pi ещё работает. Всё равно перезапустить?
hub-restart-about = Работа остановится, сами сессии сохранятся.
hub-restart = Перезапустить
hub-reload = Перезагрузить
hub-plugin-needs-session = Сначала откройте сессию: плагину некуда вставить текст.
# A pi-gpui:// link that points to a folder that is gone.
hub-link-no-project = Не удалось открыть { $url }: такой папки проекта нет.
# The button of the folder picker.
hub-add = Добавить
hub-picker-failed = Не удалось открыть выбор папки: { $error }
hub-project-still-running = В «{ $project }» ещё идёт работа. Остановите её, прежде чем убирать проект.
hub-add-a-project-first = Сначала добавьте проект.
hub-another-app = другом приложении
hub-open-elsewhere = Эта сессия открыта в { $holder }. Сначала закройте её там: pi не защищает файл сессии от записи из двух мест.
hub-pi-being-checked = pi ещё проверяется, попробуйте через пару секунд.
hub-pi-not-ready-steps = pi не готов: шаги показаны в основной области.
hub-reload-question = { $count ->
    [one] pi работает в { $count } сессии. Всё равно перезагрузить?
   *[other] pi работает в { $count } сессиях. Всё равно перезагрузить?
}
hub-reloaded = { $count ->
    [one] Перезагружена { $count } сессия.
    [few] Перезагружены { $count } сессии.
   *[many] Перезагружено { $count } сессий.
}

## When pi is missing, too old or too new

setup-checking-pi = Проверка pi…
# The chip at the bottom of the sidebar.
setup-chip-not-installed = pi не установлен
setup-chip-did-not-start = pi не запустился
setup-chip-update-needed = pi { $version } · нужно обновить
setup-chip-not-supported = pi { $version } · пока не поддерживается
setup-install-title = Установите pi, чтобы начать
setup-install-about = Pi GPUI это окно для кодинг-агента pi. Установите pi один раз: модели, расширения и сессии общие с терминалом.
setup-update-title = Обновите pi
setup-update-about = Установлен pi { $version }. Приложению нужен pi { $needed } или новее.
setup-newer-title = pi { $major }.{ $minor } новее этого приложения
setup-newer-about = Эта версия Pi GPUI поддерживает pi { $major }.x. Более новая версия приложения может поддерживать pi { $installed }.
setup-failed-title = Не удалось запустить pi
setup-failed-about = pi найден, но `pi --version` не ответил.
setup-copy = Скопировать
setup-check-again = Проверить снова
setup-checks-on-return = Проверка повторится и когда вы вернётесь в приложение
# Above a command to copy.
setup-installer = Установщик
setup-npm = Или через npm (Node.js 22.19+)
setup-pi-documentation = Документация pi
setup-unusual-place = pi установлен в необычном месте? Укажите путь к нему в PI_EXECUTABLE и откройте приложение заново.
setup-run-in-a-terminal = Выполните в терминале
setup-update-with-npm = Ставили через npm? Тогда повторите команду npm install.
setup-found = Найден { $program }
setup-check-for-updates = Проверить обновления
setup-check-pi-again = Проверить pi снова
setup-found-version = Найден pi { $version } в { $program }
setup-error = Ошибка
setup-needs-node = pi нужен Node.js 22.19 или новее в том же PATH.

## Chat

chat-message-placeholder = Сообщение для pi…
# The name of a pasted picture in the message field.
attachment-image = Изображение { $number }
chat-link-checking = Проверка { $session }
chat-link-open = Открыть { $session }
chat-link-project-missing = проекта { $project } нет в боковой панели
chat-link-add-project = Эта сессия относится к { $folder }. Добавьте этот проект в боковую панель, чтобы открыть её здесь.
chat-link-current = Вы сейчас в этой сессии
chat-new-session = Новая сессия
chat-could-not-start = Не удалось запустить { $program }: { $error }
chat-pi-is-not-connected = pi не подключён
chat-unrecognized-line-from-pi = Непонятная строка от pi: { $line }
chat-run-stopped = Работа остановлена.
chat-retry = Повтор { $attempt }/{ $attempts }: { $error }
chat-retries-did-not-help = Повторы не помогли
chat-compaction-failed = Не удалось сжать контекст
chat-extension-error = Ошибка расширения { $extension }: { $error }
chat-unknown-error = неизвестная ошибка
chat-go-back-not-in-tree = Не удалось перейти: этого сообщения нет в дереве сессии pi.
# What /session prints. { $context } is one of the two lines after this one.
chat-info =
    Сессия: { $file }
    Сообщения: { $from_you } от вас, ответов: { $answers }, вызовов инструментов: { $tool_calls }.
    Токены: { $input } на вход, { $output } на выход, { $cache_read } из кэша.
    Стоимость: ${ $cost }.
    { $context }
chat-info-not-saved = ещё не сохранена
chat-info-context = Контекст: { $tokens } из { $window } ({ $percent }%).
chat-info-context-unknown = Контекст: станет известен после следующего ответа.
chat-copied-the-last-answer = Последний ответ скопирован.
chat-nothing-to-copy = Пока нет ответа, который можно скопировать.
chat-exported-to = Экспортировано в { $path }
chat-wait-to-clone = Дождитесь, пока pi освободится, и клонируйте.
chat-name-usage = Использование: /name <новое название сессии>
chat-wait-to-compact = Дождитесь, пока pi закончит, и сжимайте.
chat-wait-to-move = Дождитесь, пока pi освободится, и переходите по дереву.
chat-move-needs-extension = Для перехода по дереву нужно расширение pi от приложения, а записать его в папку данных приложения не удалось.
chat-fork-not-a-point = Не удалось сделать форк: pi не считает это сообщение точкой форка.
chat-fork-cancelled = Расширение отменило форк.
chat-search-models = Поиск моделей…
chat-unknown-status = статус неизвестен
chat-pi-exited = pi завершился ({ $status }).
chat-status-forking = Создаётся форк…
chat-status-moving = Переход по дереву сессии…
chat-status-compacting = Сжатие контекста…
chat-status-loading = Загрузка истории…
chat-status-sending = Отправка…
chat-status-waiting = Ожидание вашего ответа…
chat-status-running = Выполняется { $tool }…
chat-status-writing = Пишет…
chat-status-thinking = Думает…
chat-status-working = Работает…
chat-model = Модель
chat-restart-pi = Перезапустить pi
chat-steering-message = Корректирующее сообщение
chat-live-log = Лог в реальном времени
chat-full-log = Полный лог
chat-summary-branch = Сводка ветки, из которой вы ушли
chat-summary-compacted = Контекст сжат
chat-summary-stopped = Сжатие остановлено
chat-summary-failed = Не удалось сжать контекст: { $reason }
chat-summary-tokens = { $before } → { $after } токенов
chat-summary-from-tokens = было { $before } токенов
chat-fork-from-this-message = Форк от этого сообщения
chat-fork-after-this-turn = Форк после этого хода
chat-go-back-to-message = Вернуться и изменить это сообщение
chat-go-back-to-this-answer = Вернуться к этому ответу
chat-loading-models = Загрузка моделей…
chat-no-models-match = Подходящих моделей нет
chat-thinking-level = Размышление
chat-change-model = Сменить модель
chat-to-stop = остановить
# Next to the keys, like "to stop": the message waits until pi is done.
chat-to-queue = в очередь
chat-steer-the-run = Скорректировать работу
chat-queued-header = В очереди ({ $count })
# After a run was stopped or failed: nothing is sent by itself until then.
chat-queue-held = В очереди ({ $count }), уйдут после вашего следующего сообщения
chat-queue-steer-now = Направить сейчас
chat-queue-send-now = Отправить сейчас
chat-queue-edit = Изменить сообщение в очереди
chat-queue-remove = Убрать из очереди
chat-send = Отправить
chat-bash-already-running = Команда оболочки уже выполняется. Сначала нажмите Esc, чтобы остановить её.
chat-bash-cancelled = Команда отменена.
chat-bash-exit-code = Завершено с кодом { $code }
chat-run-shell-command = Выполнить команду оболочки
chat-shell-input = Команда оболочки, pi увидит вывод
chat-shell-input-private = Команда оболочки, pi её не увидит
chat-stop = Остановить
chat-compact-context = Сжать контекст
chat-attach-files = Прикрепить файлы или папки
chat-attach-prompt = Прикрепить
chat-loading-session-history = Загрузка истории сессии…
chat-ready = Готово
# $key is the key that sends, like "Enter" or "⌘↩".
chat-empty-hint = Опишите задачу ниже. { $key } отправит её pi.
chat-provider-error = Ошибка провайдера
chat-response-interrupted = Ответ прерван.
chat-hide-output = Скрыть вывод
chat-show-output = Показать вывод
chat-hide-details = Скрыть подробности
chat-show-details = Показать подробности
chat-show-in-full = Показать полностью
chat-hide-summary = Скрыть сводку
chat-show-summary = Показать сводку
chat-hide-thought = Скрыть размышление
chat-show-thought = Показать размышление
chat-open-file = Открыть файл
# Under the first lines of a tool's output.
chat-more-lines = { $count ->
    [one] … ещё { $count } строка
    [few] … ещё { $count } строки
   *[many] … ещё { $count } строк
}
# Above the last lines of a tool's output.
chat-earlier-lines = { $count ->
    [one] … { $count } строка выше
    [few] … { $count } строки выше
   *[many] … { $count } строк выше
}
# How fast an answer was written: "48 tok/s", "1.2k tokens in 25.7 s".
chat-speed-rate = { $rate } ток/с
chat-speed-detail = { $tokens } токенов за { $seconds } с
chat-copy-code = Скопировать код
chat-copy-as-markdown = Скопировать как Markdown
chat-copy-message = Скопировать сообщение
# Inside "Retry 2/3: …" when pi gives no reason.
chat-provider-error-short = ошибка провайдера

## Chat: the command menu, the session tree and the context ring

chat-select = Выбрать
chat-complete = Дополнить
chat-run = Выполнить
chat-add-the-skill = Добавить скилл
chat-add-the-file = Добавить файл
chat-loading-files = Загрузка файлов…
chat-close = Закрыть
chat-loading-the-session-tree = Загрузка дерева сессии…
chat-tree-empty = Здесь пока пусто: сначала отправьте сообщение.
chat-your-message = Ваше сообщение
chat-answer = Ответ
chat-compaction-summary = Сводка сжатия
chat-branch-summary = Сводка ветки
chat-session-tree = Дерево сессии
# Under the title: "12 entries, 2 branch points".
chat-tree-summary = { $entries ->
    [one] { $entries } запись
    [few] { $entries } записи
   *[many] { $entries } записей
}, { $branches ->
    [0] без ветвлений
    [one] { $branches } точка ветвления
    [few] { $branches } точки ветвления
   *[many] { $branches } точек ветвления
}
chat-move = Перемещение
chat-branches = Ветки
chat-go-here = Перейти сюда
chat-go-here-summarize = Перейти сюда и сделать сводку покидаемой ветки
chat-fork-into-a-new-session = Форк в новую сессию
chat-context-compacted = Контекст сжат
chat-branch-summary-of = Сводка ветки: { $text }
# Who wrote an entry of the tree.
chat-tree-you = Вы
# A mark on the entry of the tree the session is at.
chat-tree-current = текущая
chat-context-used = Контекст занят на { $percent }%
chat-context-usage = Использование контекста
chat-context-used-of = Занято { $percent }% · { $tokens } / { $window } токенов
chat-context-known-later = Станет известно после следующего ответа · { $window } токенов
chat-unknown-for-this-model = Для этой модели неизвестно
chat-compacts-automatically-at = Автосжатие на { $percent }%
chat-automatic-compaction-is-off = Автосжатие выключено
chat-context-window = Контекстное окно
chat-last-turn = Последний ход
chat-cache-share = { $percent }% из кэша
chat-expires-in = Истекает через
# Instead of the time left, in "Expires in".
chat-cache-expired = истёк
chat-prompt-cache = Кэш промпта
chat-plan-limits = Лимиты тарифа
# { $time } is one of the "until" texts below: "3 hr 25 min".
chat-resets-in = до сброса: { $time }
# { $limit } is one of the "limit" texts below: "weekly limit".
chat-limit-used = { $percent }%, { $limit }
chat-last-answer = Последний ответ
chat-speed = Скорость
chat-written = Написано
chat-this-session = Эта сессия
chat-input-output = Вход / выход
chat-cache-read-write = Кэш: чтение / запись
chat-cost = Стоимость
chat-subscription = Подписка

## Chat: the commands after "/"

# Where a command of the menu comes from, shown next to it.
slash-source-app = приложение
slash-source-extension = расширение
slash-source-prompt = промпт
slash-source-skill = скилл
# What a command takes after its name: square brackets when it also runs
# without it.
slash-arguments-instructions = [инструкции]
slash-arguments-provider = [провайдер]
slash-arguments-name = <название>
slash-compact = Сжать историю и освободить контекст
slash-tree = Открыть дерево сессии и перейти в другую точку
slash-fork = Форк от вашего сообщения (откроется дерево)
slash-clone = Скопировать эту сессию в новую
slash-model = Сменить модель
slash-login = Войти в аккаунт провайдера моделей
slash-logout = Выйти из аккаунта провайдера моделей
slash-new = Начать новую сессию
slash-name = Переименовать эту сессию
slash-session = Показать сведения о сессии, расход и стоимость
slash-copy = Скопировать последний ответ
slash-export = Экспортировать сессию в HTML

## Chat: a question from pi or a plugin

# In the message field while a question waits for typed text.
dialog-answer-placeholder = Введите ответ. Enter отправит его, Esc отменит.
dialog-yes = Да
dialog-no = Нет
dialog-answer-below = Ответьте в поле сообщения ниже
dialog-empty-answer = (пустой ответ)
dialog-cancelled = Отменено
dialog-closed = Ответ больше не ожидается
# What the keys under a question do: "↑↓ choose", "Enter answer", "Esc cancel".
dialog-key-choose = выбрать
dialog-key-answer = ответить
dialog-key-send = отправить
dialog-key-cancel = отмена
dialog-or-type = или введите ниже номер либо свой ответ
dialog-pi-is-asking = pi спрашивает
dialog-pi-asked = pi спросил

## Chat: the full output of a command

log-lines = { $count ->
    [one] { $count } строка
    [few] { $count } строки
   *[many] { $count } строк
}
log-loading = Загрузка полного лога…
log-file-gone = Полного лога больше нет ({ $error }); это то, что передал pi.
log-showing-the-end = Показаны последние 16 МБ; ещё { $megabytes } МБ есть в файле лога.
log-live = В реальном времени: самый свежий вывод (pi передаёт до 2000 строк или 50 КБ). Полный лог откроется здесь, когда команда завершится.
log-cut-and-gone = pi обрезал этот вывод, а файла с полным логом больше нет.
log-no-output-yet = Вывода пока нет…
log-no-output = Вывода нет.
log-copy-the-log = Скопировать лог
log-call = Вызов
log-output = Вывод
log-copy-the-call = Копировать вызов
log-open-in-editor = Открыть в редакторе
log-close = Закрыть

## Chat: links to other sessions in a tool call

# A short reason next to a link that cannot be opened, then the long one for
# its tooltip.
link-file-not-found = файл не найден
link-file-not-found-long = { $file } не существует.
link-unreadable = не читается
link-unreadable-long = Не удалось прочитать { $file }: { $error }.
link-not-a-session = не сессия pi
link-not-a-session-long = { $file } не является файлом сессии pi.

## Plugins

plugin-show = Показать
plugin-hide = Скрыть
plugin-cancel = Отмена
# What the keys under a plugin's question do: "Enter submit", "Esc cancel".
plugin-key-submit = отправить
plugin-key-next = далее
plugin-key-cancel = отмена
plugin-key-move = перемещение
plugin-key-toggle = переключить
plugin-key-pick = выбрать
# Under a field for a secret such as an API key.
plugin-secret-note = Попадёт в плагин, а не в модель и не в чат
plugin-next = Далее
plugin-back = Назад
# On a view a plugin draws in a tool call, such as a game.
plugin-playing-elsewhere = Запущено в более новом сообщении
plugin-release-keyboard = Esc, чтобы вернуть клавиатуру
plugin-click-to-play = Нажмите, чтобы запустить
plugin-starting = Запуск { $title }…
plugin-type-your-answer = Введите ответ
plugin-other = Другое
plugin-already-loaded = Плагин { $id } уже загружен; копия в { $folder } пропущена.
plugin-not-loaded = Плагины не загружены: { $errors }
plugin-input = Ввод
plugin-secret-placeholder = Вставьте или введите значение
plugin-submit = Отправить
plugin-unavailable = Плагин «{ $name }» недоступен: { $error }
plugin-no-messages = Плагин «{ $name }» не принимает сообщения: { $error }
plugin-could-not-start = Не удалось запустить плагин «{ $name }»: { $error }
plugin-stopped = Плагин «{ $name }» остановился с ошибкой. { $details }

## Search in sessions

search-placeholder = Поиск по сессиям…
search-match-case = Учитывать регистр
search-match-whole-words = Слова целиком
search-use-regular-expression = Регулярное выражение
search-invalid-regular-expression = Неверное регулярное выражение: { $error }
search-about = Ищет по тому, что написали вы и что ответил pi, в сессиях всех проектов из боковой панели. По выводу инструментов поиск не идёт.
search-no-matches = Совпадений нет
# { $matches } and { $sessions } are numbers that pick the form; { $shown } is
# { $matches } written for reading: "1,204".
search-found = { $matches ->
    [one] { $shown } совпадение
    [few] { $shown } совпадения
   *[many] { $shown } совпадений
} в { $sessions ->
    [one] { $sessions } сессии
   *[other] { $sessions } сессиях
}
# { $found } is the text above.
search-found-truncated = { $found }. Поиск остановлен на { $limit }: уточните запрос, чтобы увидеть остальное
search-matches = { $matches ->
    [one] { $shown } совпадение
    [few] { $shown } совпадения
   *[many] { $shown } совпадений
}
search-searching = Идёт поиск
search-more-lines = В этой сессии совпадают и другие строки; откройте её, чтобы их увидеть.
# The title of the search.
search-title = Поиск по сессиям
search-close-search = Закрыть поиск
search-regex-too-big = регулярное выражение слишком большое
search-untitled-session = Сессия без названия

## Find in the session (⌘F): a bar over the messages

find-placeholder = Найти в этой сессии…
find-no-matches = Нет совпадений
find-previous = Предыдущее совпадение
find-next = Следующее совпадение
find-close = Закрыть

## The Changes panel

changes-modified = Изменён
changes-added = Добавлен
changes-deleted = Удалён
changes-renamed = Переименован
changes-untracked = Не отслеживается
changes-renamed-from = Переименован из { $path }
# Above the list: "3 files  +12 −4".
changes-files = { $count ->
    [one] { $count } файл
    [few] { $count } файла
   *[many] { $count } файлов
}
changes-more-lines = { $count ->
    [one] ещё { $count } строка не показана
    [few] ещё { $count } строки не показаны
   *[many] ещё { $count } строк не показано
}
changes-binary-file = Двоичный файл
changes-no-text-changes = Изменений в тексте нет
changes-no-session = Откройте сессию, чтобы увидеть изменения в её проекте.
changes-reading-git-diff = Чтение git diff…
changes-not-a-repository = Этот проект не является репозиторием git.
changes-git-diff-failed = git diff завершился с ошибкой: { $error }
changes-none = Изменений относительно HEAD нет.
changes-title = Рабочее дерево относительно HEAD
changes-refresh = Обновить
changes-unified = Вместе
changes-split = Рядом
changes-split-needs-room = Для двух колонок панель слишком узкая
changes-could-not-run-git = не удалось запустить git: { $error }
changes-git-exited-with = git завершился: { $status }
changes-review-add-comment = Добавить комментарий к этой строке
changes-review-clear = Очистить все комментарии
changes-review-comment-placeholder = Напишите комментарий ревью для агента…
changes-review-count = Комментариев: { $count }
changes-review-delete = Удалить комментарий
changes-review-edit = Редактировать комментарий
changes-review-save = Сохранить
changes-review-send = Отправить агенту

## The Files panel

files-reveal-in-finder = Показать в Finder
files-show-in-file-manager = Показать в файловом менеджере
files-no-session = Откройте сессию, чтобы увидеть файлы её проекта.
files-could-not-read = Не удалось прочитать папку: { $error }
files-empty = Эта папка пуста.
files-refresh = Обновить
files-open-in-editor = Открыть в редакторе
files-add-to-message = Добавить в сообщение
files-copy-relative-path = Скопировать относительный путь

## The file viewer

file-loading = Загрузка…
file-empty = Этот файл пуст.
file-binary = Двоичный файл, здесь не показан.
file-too-large = Этот файл больше { $megabytes } МБ и слишком велик, чтобы показать его здесь.
file-read-failed = Не удалось прочитать файл: { $error }
file-image-failed = Не удалось показать изображение: { $error }
file-image-too-large = Это изображение слишком велико, чтобы показать его здесь.
file-preview = Просмотр
file-source = Исходник
file-wrap = Перенос
file-wrap-hint-on = Длинные строки переносятся
file-wrap-hint-off = Длинные строки прокручиваются по горизонтали
file-edit = Править
file-edit-hint = Править этот файл
file-edit-too-large = Файлы больше 100 КБ здесь править нельзя
file-edit-not-utf8 = Здесь можно править только текст в UTF-8
file-edit-done = Готово
file-save = Сохранить
file-save-hint = Сохранить файл
file-save-failed = Не удалось сохранить: { $error }
file-unsaved = Есть несохранённые правки
file-disk-changed = Файл изменился на диске, пока вы его правили.
file-disk-gone = Файл удалён с диска. Ваш текст остался здесь.
file-disk-load = Загрузить файл
file-disk-overwrite = Перезаписать
file-close-dirty-question = Сохранить изменения в { $name }?
file-close-dirty-about = Если не сохранить, они пропадут.
file-close-discard = Не сохранять
file-changes-count = ±{ $count }
file-changes-count-hint = Перейти к следующему изменению относительно HEAD
file-find-placeholder = Найти в этом файле…
file-find-count = { $current } из { $total }
file-find-count-more = { $current } из { $total }+
# { $count } is a number that picks the form; { $shown } is { $count }
# written for reading: "1,204".
file-status-lines = { $count ->
    [one] { $shown } строка
    [few] { $shown } строки
   *[many] { $shown } строк
}
file-status-chars = { $count ->
    [one] { $shown } символ
    [few] { $shown } символа
   *[many] { $shown } символов
}
file-status-eol-mixed = смешанные окончания строк
# The size of the file in the footer of a file tab. { $size } is the number
# in that unit: "512", "1.5".
file-status-bytes = { $size } Б
file-status-kilobytes = { $size } КБ
file-status-megabytes = { $size } МБ
file-status-gigabytes = { $size } ГБ

## Settings

settings-no-such-theme = В папке тем нет темы «{ $name }»; используется системное оформление.
settings-could-not-save = не удалось сохранить: { $error }
settings-not-an-object = в файле должен быть один объект JSON
settings-theme-file-empty = в "themes" нет тем
settings-theme-needs-background = нужен цвет "background" (или "style": {"{"}"editor.background"{"}"})
# A value typed into a setting of a plugin. { $setting } is its title.
settings-does-not-fit = «{ $text }» не подходит для настройки «{ $setting }».
settings-theme-not-loaded = Тема не загружена: { $error }
settings-width-standard = Обычная
settings-width-wide = Широкая
settings-width-full = На всё окно
settings-new-theme = Новая тема
settings-could-not-create-a-theme = Не удалось создать тему: { $error }
settings-open-the-themes-folder = Открыть папку тем
# The buttons around a text size.
settings-smaller = Меньше
settings-larger = Больше
settings-title = Настройки
settings-about = Хранятся в { $file }. Главный источник это файл: правьте его вручную или поручите агенту, приложение применит изменения при сохранении.
settings-open-settings-json = Открыть settings.json
settings-file-unreadable = Не удалось прочитать settings.json, действуют прежние настройки: { $error }
settings-model-providers = Провайдеры моделей
settings-language = Язык
settings-language-about = Язык интерфейса. «Системный» следует языкам вашего устройства. То, что пишут pi и модель, не переводится.
# The first choice of the language: follow the system.
settings-language-system = Системный
settings-your-languages = Свои языки
settings-your-languages-about = Файлы Fluent в { $folder }. Файл с именем нового языка, например de.ftl, добавляет язык; файл с именем языка из списка выше меняет его тексты. Правки применяются при сохранении.
settings-new-language = Новый язык
settings-could-not-create-a-language = Не удалось создать файл языка: { $error }
settings-open-the-languages-folder = Открыть папку языков
settings-appearance = Оформление
settings-theme-palette = Палитра темы
settings-theme-palette-about = Встроенные цвета интерфейса и кода.
settings-theme-mode = Режим темы
settings-mode-system = Системный
settings-mode-light = Светлый
settings-mode-dark = Тёмный
settings-theme-mode-about = «Системный» следует светлому или тёмному оформлению устройства.
settings-your-themes = Свои темы
settings-your-themes-about = Файлы JSON в { $folder }. Достаточно шести цветов; темы Zed тоже подходят. Правки применяются при сохранении.
settings-chat-width = Ширина чата
settings-chat-width-about = Сообщения и поле ввода не шире { $width } px. Другую ширину можно задать в settings.json.
settings-chat-width-full-about = Сообщения и поле ввода занимают всю ширину окна.
settings-scrollbar = Полосы прокрутки
settings-scrollbar-about = «Как в системе» следует устройству: на macOS настройке «Показывать полосы прокрутки», на Windows и Linux они видны всегда.
settings-scrollbar-system = Как в системе
settings-scrollbar-always = Всегда
settings-scrollbar-never = Никогда
settings-file-tabs = Вкладки файлов
settings-file-tabs-about = Где открываются файлы из панели файлов.
settings-file-tabs-tabs = Вкладки
settings-file-tabs-pane = Боковая панель
settings-send-key = Отправлять сообщения
settings-send-key-about = «Как в pi» берёт клавиши из keybindings.json в папке pi. С сочетанием клавиш обычный Enter начинает новую строку.
settings-send-key-pi = Как в pi
settings-status-bar = Нижняя строка
settings-status-bar-about = Строка внизу окна: модель, её контекст и лимиты подписки.
settings-status-bar-show = Показывать
settings-status-bar-hide = Скрыть
settings-fonts = Шрифты
settings-interface-font = Шрифт интерфейса
settings-interface-font-about = Шрифт всего интерфейса. ".SystemUIFont" означает системный шрифт.
settings-interface-size = Размер интерфейса
settings-interface-size-about = Делает интерфейс крупнее или мельче: его текст, значки, строки и кнопки. Сообщения и код сохраняют свои размеры.
settings-message-size = Размер сообщений
settings-message-size-about = Размер текста ваших сообщений и ответов агента.
settings-code-font = Шрифт кода
settings-code-font-about = Шрифт блоков кода, вывода инструментов и кода в строке.
settings-code-size = Размер кода
settings-code-size-about = Размер текста в блоках кода в сообщениях и в открытых файлах.
settings-updates = Обновления
settings-auto-update = Обновления приложения
settings-auto-update-about = «Автоматически» загружает новую версию в фоне, а перезапускаете вы, когда удобно. «Сначала спрашивать» показывает, что она есть, и загружает после нажатия. «Выключено» ищет только тогда, когда вы нажмёте «Проверить обновления», и тоже сначала спрашивает.
settings-auto-update-auto = Автоматически
settings-auto-update-ask = Сначала спрашивать
settings-auto-update-off = Выключено

## Settings: logging pi in to a model provider

login-filter-placeholder = Найти провайдера…
login-pi-is-not-ready-yet = pi ещё не готов.
login-your-answer = Ваш ответ
login-could-not-start-pi = Не удалось запустить pi: { $error }
login-done = Теперь pi может использовать { $provider }.
login-done-reloaded = Теперь pi может использовать { $provider }. Открытые сессии перезагружены.
login-done-reload-later = Теперь pi может использовать { $provider }. Перезагрузите сессии (⌘⇧R), когда работа закончится, чтобы и они его использовали.
login-could-not-answer-pi = Не удалось ответить pi: { $error }
login-logged-out = Вы вышли из { $provider }. Открытые сессии продолжат его использовать до перезагрузки (⌘⇧R).
login-about = Войдите в аккаунт провайдера или укажите API-ключ, как через /login в терминале pi. Вход выполняет сам pi и хранит данные в { $file }; приложение их не читает.
login-asking-pi-about-providers = Запрашиваем у pi список провайдеров
login-could-not-list-providers = Не удалось получить список провайдеров: { $error }
# How a provider that is ready got its credentials.
login-how-account = аккаунт
login-how-api-key = API-ключ
login-how-stored = сохранённые данные
login-how-environment = переменные окружения или models.json
login-no-provider-yet = В pi ещё не настроен ни один провайдер.
login-ready = Готовы
# Before the row of provider buttons.
login-log-in-to = Войти в
login-more-providers = и ещё { $count }: начните вводить, чтобы найти
login-no-provider-matches = Такого провайдера нет. pi показывает те, в которые умеет входить.
login-logging-in-to = Вход в { $provider }
login-logged-in-to = Вход в { $provider } выполнен
login-cancelled = Вход в { $provider } отменён
login-did-not-finish = Вход в { $provider } не завершён
login-open-in-the-browser = Открыть в браузере
login-log-out = Выйти
login-send = Отправить
login-use-an-api-key-instead = Использовать API-ключ
login-cancel = Отмена
login-close = Закрыть
login-could-not-run-pi = не удалось запустить pi: { $error }
login-no-provider-list = pi не вернул список провайдеров
login-logout-failed = pi auth logout завершился с ошибкой

## pi's version, and updates of pi and its extensions

piup-not-tested-tooltip = Приложение проверено с pi до { $major }.{ $minor }.x. Должно работать; проверьте обновления приложения.
piup-works = Работает с этой версией Pi GPUI.
piup-not-tested = С этим приложением ещё не проверен (проверено до { $major }.{ $minor }.x). Должно работать; если что-то сломается, проверьте обновления приложения.
piup-too-new = Приложение поддерживает pi { $major }.x. Сначала обновите Pi GPUI или дождитесь версии с поддержкой pi { $latest }.
piup-title = обновление pi
piup-update-pi = Обновить pi
piup-updating-pi-to = Обновление pi до { $latest }
piup-check-for-app-updates = Проверить обновления приложения
piup-updating-package = Обновление { $package }
piup-update = Обновить
piup-extension-updates = Обновления расширений
# After an update. { $label } is one of the "Updating …" texts above.
piup-done = { $label }: готово.
piup-done-reloaded = { $label }: готово. Открытые сессии перезагружены.
# Some sessions were reloaded; these were not, because pi is working in them.
piup-done-reload = { $label }: готово. Сессии, в которых работает pi, останутся на прежней версии, пока вы их не перезагрузите (⌘⇧R).
piup-failed = { $label }: ошибка: { $error }
# The button next to the pi version, and how its check ended.
piup-check = Проверить обновления pi и расширений
piup-checking = Проверка…
piup-up-to-date = pi и расширения уже последних версий.
piup-check-failed = Не удалось проверить обновления: { $error }
# In the title bar, when extensions have updates.
piup-extensions = { $count ->
    [one] { $count } расширение
    [few] { $count } расширения
   *[many] { $count } расширений
}
piup-update-all = Обновить все ({ $count })
piup-updating-extensions = { $count ->
    [one] Обновление { $count } расширения
   *[other] Обновление { $count } расширений
}

appup-available = Доступна Pi GPUI { $version }
appup-title = Обновление Pi GPUI
appup-about = Загружается в фоне. Когда всё будет готово, в заголовке окна появится «Перезапустить и обновить».
appup-download = Загрузить
appup-see-changes = Посмотреть изменения

## Running pi

pi-not-found = pi не найден. Установите pi или укажите путь к нему в PI_EXECUTABLE.
pi-version-unreadable = Не удалось узнать версию { $program }: { $details }
pi-too-old = Установленный pi { $version } ({ $program }) слишком старый: приложению нужен pi { $needed } или новее. Обновите pi и откройте приложение заново.
pi-too-new = Установленный pi { $version } ({ $program }) это новая мажорная версия: приложение поддерживает pi { $major }.x. Проверьте обновления приложения.
# A setup names a pi that is not there.
pi-no-such-file = такого файла нет
pi-could-not-run-pi = не удалось запустить pi: { $error }
pi-update-failed = pi update завершился с ошибкой
pi-unexpected-output = неожиданный вывод `{ $output }`
pi-exited-with = завершился: { $status }
pi-timed-out = время вышло, а остановить не удалось: { $error }
pi-no-answer = нет ответа за { $seconds } с
pi-exited-before-rename = pi завершился, не переименовав сессию
pi-rename-failed = не удалось переименовать
pi-process-stopped = процесс остановлен
pi-process-no-input = процесс не принимает ввод

## Updating the app

update-not-in-dev-build = обновления работают в установленном приложении, а не в сборке для разработки
update-download-gone = загруженного обновления больше нет; оно будет загружено снова
update-could-not-restart = не удалось перезапуститься для обновления: { $error }
update-app-not-found = не удалось найти приложение для перезапуска: { $error }
update-could-not-relaunch = не удалось перезапуститься: { $error }; откройте приложение снова
update-unexpected-answer = неожиданный ответ GitHub: { $error }
update-could-not-run-curl = не удалось запустить curl: { $error }
update-rate-limited = GitHub пока ограничивает проверку обновлений из этой сети. Приложение попробует снова само.
update-github-did-not-answer = GitHub не ответил: { $error }
update-no-home = нет домашней папки
update-no-app-inside = в загруженном архиве нет приложения
update-wrong-app = загружено не Pi GPUI { $version } ({ $identifier } { $found })
update-cannot-write-move = не удалось записать рядом с приложением в { $folder } ({ $error }); перенесите приложение в папку, куда можно писать
update-app-does-not-run = загруженное приложение не запускается: { $error }
update-wrong-version = загружено не Pi GPUI { $version } ({ $found })
update-cannot-write = не удалось записать рядом с приложением в { $folder } ({ $error })
update-could-not-replace = не удалось заменить приложение: { $error }
update-could-not-install = не удалось установить обновление: { $error }
update-app-has-no-name = у приложения нет имени
update-missing-key = в загруженном приложении нет { $key }
update-not-signed-by-developer = обновление не подписано разработчиком Pi GPUI, поэтому оно не установлено и эта версия остаётся ({ $error })
update-not-signed = у Pi GPUI { $version } нет подписи, поэтому она не установлена и эта версия остаётся. Новый выпуск получает подпись, когда готовы все его сборки.
update-signature-not-valid = подпись Pi GPUI { $version } недействительна, поэтому она не установлена и эта версия остаётся
update-signature-other-version = подпись Pi GPUI { $version } относится к версии { $found }, поэтому обновление не установлено и эта версия остаётся
update-signature-other-file = подпись обновления не охватывает { $file }, поэтому оно не установлено и эта версия остаётся
update-download-changed = загруженный файл не тот, что был подписан, поэтому он не установлен и эта версия остаётся

## Deleting a session file

trash-failed = не удалось переместить файл в Корзину
trash-failed-recycle-bin = не удалось переместить файл в Корзину
trash-no-tool = нет программы для работы с корзиной (установите gio, kioclient или trash-cli)

## Dates and durations

# { $month } is a number from 1 to 12.
month-short = { $month ->
    [1] янв
    [2] фев
    [3] мар
    [4] апр
    [5] мая
    [6] июн
    [7] июл
    [8] авг
    [9] сен
    [10] окт
    [11] ноя
   *[12] дек
}
# When a message was sent: "12 Nov 14:05", "12 Nov 2025 14:05" and, in the
# tooltip, "12 Nov 2025, 14:05:09".
time-this-year = { $day } { month-short } { $time }
time-other-year = { $day } { month-short } { $year } { $time }
time-full = { $day } { month-short } { $year }, { $time }
# How long ago a session was used, next to it in the sidebar: "now", "5m",
# "2h", "3d". Keep it short.
age-now = сейчас
age-minutes = { $count }м
age-hours = { $count }ч
age-days = { $count }д
# How long a tool ran: "850 ms", "4.2 s", "3 m 05 s".
duration-ms = { $ms } мс
duration-s = { $seconds } с
duration-m-s = { $minutes } мин { $seconds } с
# The time left until a limit resets or the prompt cache expires.
until-under-a-minute = меньше минуты
until-minutes = { $minutes } мин
until-hours = { $hours } ч { $minutes } мин
until-days = { $days } д { $hours } ч
# The limits of a subscription plan.
limit-weekly = недельный лимит
limit-monthly = месячный лимит
# In the bar at the bottom of the window; very little room.
status-limit-monthly = Месяц
status-limit-weekly = Неделя
status-limit-daily = День
status-limit-hours = { $hours } ч
status-usage-context = Контекст { $percent }%
# In place of the cost: the model runs on this computer.
status-usage-local = Локальная
status-usage-tooltip = Нажмите, чтобы увидеть подробности
limit-daily = дневной лимит
limit-hours = лимит на { $hours } ч
limit-minutes = лимит на { $minutes } мин

## pi setups: a pi of its own for a project

setups-not-a-list = "pi_setups" должен быть списком сетапов.
setups-no-name = У сетапа { $number } в "pi_setups" нет "name", он пропущен.
setups-duplicate = Есть два сетапа с именем «{ $name }»; второй пропущен.
setups-project-twice = { $project } указан в сетапах «{ $first }» и «{ $second }»; он работает на «{ $first }».
# pi is working in these projects, so their sessions were not restarted.
setups-reload-to-apply = Сетап pi изменился для: { $projects }. Перезагрузите сессии проекта (⌘⇧R), когда pi закончит, чтобы они его использовали.
# The section of Settings.
setups-title = Сетапы pi
setups-about = Сетап задаёт, как pi работает для его проектов: какой pi и какая папка агента со своими аккаунтами, настройками и расширениями. Проект, которого нет ни в одном сетапе, работает на pi по умолчанию. Переменные и аргументы для pi задаются в settings.json.
# The pi found on the system, with its own agent folder.
setups-default = По умолчанию
# The menu of a project in the sidebar.
setups-menu-title = На чём работает проект
setups-manage = Настроить сетапы…
setups-new = Новый сетап
# The name a new setup gets.
setups-new-name = Сетап { $number }
setups-remove = Удалить сетап
setups-field-name = Название
setups-field-agent-dir = Папка агента
setups-field-pi = pi
# Shown in the empty pi field of a setup.
setups-field-pi-placeholder = pi, найденный в системе
setups-projects = { $count ->
    [one] { $count } проект
    [few] { $count } проекта
   *[many] { $count } проектов
}
# A setup also sets environment variables and arguments in settings.json.
setups-extras = Переменных: { $variables }, аргументов: { $arguments }
# Above the list of model providers: whose accounts they are.
setups-providers-of = Аккаунты сетапа

## Setups on other machines

# Section on the Settings page: machines that run pi for the app, reached with ssh.
remote-title = Другие машины
remote-about = pi работает на другой машине, а приложение подключается к ней по ssh. Если закрыть приложение или потерять связь, pi продолжит там работать. Вход по ssh должен работать без пароля. При первом подключении приложение кладёт небольшую вспомогательную программу в ~/.pi-gpui на той машине; чтобы убрать её, удалите папку.
remote-new = Добавить машину

# What comes after "ssh": a name from ~/.ssh/config or user@address.
remote-field-host = Адрес для ssh
remote-field-pi-placeholder = pi, найденный на той машине
remote-connected = Подключено к { $host }
remote-connecting = Подключение к { $host }…
remote-installing = Настройка { $host }…
remote-retry = Подключиться снова
remote-reload = Перезагрузить pi и открытые сессии на этой машине
remote-goes-on = pi продолжает работать на { $host }. Его показывает зелёная точка в боковой панели, там же его можно остановить.
remote-add-project = Добавить проект
remote-no-projects = Проектов пока нет
remote-folder-placeholder = Папка на той машине
# The dialog that chooses a folder there. $name is the name of the setup.
remote-folder-title = Добавить проект на { $name }
# In place of the version in the sidebar; very little room.
remote-no-pi = нет pi

# The panel of a machine, opened from its row in the sidebar.
machine-panel-open = Состояние, сессии и обновления этой машины
# Under a number: how many pi processes there do this.
machine-panel-working = Работают
machine-panel-asking = Ждут вас
machine-panel-idle = Простаивают
machine-panel-system = Система
# Since when the machine is on; the value is one of the three times below.
machine-panel-uptime = Работает уже
# Busy cores on average over the last minute.
machine-panel-load = Нагрузка
machine-panel-load-of = { $load } из { $cores } ядер
machine-panel-memory = Занято памяти
machine-panel-disk-free = Свободно на диске
# An amount of memory or disk, like "8 GB of 16 GB".
machine-panel-of = { $part } из { $total }
machine-panel-days = { $days } д { $hours } ч
machine-panel-hours = { $hours } ч { $minutes } мин
machine-panel-minutes = { $minutes } мин
machine-panel-check = Проверить обновления
machine-panel-reload = Перезагрузить pi
machine-panel-old-helper = Вспомогательная программа на этой машине от более старой версии приложения. Она заменится, когда вы нажмёте «Перезагрузить pi» и здесь ничего не будет работать.

remote-not-a-folder = Это не папка.
remote-offline-title = Нет связи с { $host }
remote-chip-offline = { $host }: нет связи
remote-try-in-a-terminal = Попробуйте в терминале
remote-setups-not-a-list = "remote_setups" должен быть списком сетапов.
remote-setups-no-host = У сетапа { $number } в "remote_setups" нет "host", подходящего для ssh, он пропущен.
remote-upload-failed = Не удалось скопировать { $file } на { $host }: { $error }
remote-upload-folder = { $file } это папка. К сессии на другой машине можно приложить только файлы.
remote-upload-too-big = { $file } слишком большой. На другую машину можно скопировать файлы до 100 МБ.

# Above the message field while the connection is lost.
remote-chat-offline = Нет связи. pi продолжает работать на { $host }; подключаемся снова…
remote-chat-sending = Отправка
remote-chat-cut-off = pi остановился, пока не было соединения, и не успел закончить. Скажите ему продолжать.

# $reason is a sentence from below or ssh's own words.
machine-not-connected = Нет связи с { $host }: { $reason }
machine-no-answer = { $host } не отвечает.
machine-lost = Связь с { $host } потеряна.
machine-no-login = { $host } не пустил. ssh должен работать по ключу, без пароля.
machine-unknown-host-key = ssh ещё не знает ключ { $host }. Подключитесь один раз по ssh в терминале и подтвердите его.
machine-no-ssh = Не удалось запустить ssh: { $error }
machine-other-version = На { $host } ещё работает вспомогательная программа другой версии приложения. Обновите приложение на обоих компьютерах.
machine-unknown-system = На { $host } работает { $system }. Приложение может запускать там pi только на macOS и Linux (x86_64 и arm64).
machine-program-missing = В этой сборке приложения нет вспомогательной программы для { $target }.
machine-install-failed = Не удалось запустить вспомогательную программу на { $host }.
machine-pi-gone = pi остановился, пока не было связи, например из-за перезагрузки машины. Сессия сохранена; перезагрузите её, чтобы продолжить.

# After "pi stopped": why.
machine-pi-taken = Эта сессия открыта в другом окне или на другом компьютере.
machine-wrong-project = Этот проект на машине, которой больше нет ни в одном сетапе.
pi-not-found-there = На { $host } не найден pi. Установите его там или укажите путь в настройках.

# Workbench additions
settings-mention-color = Упоминания файлов
settings-mention-color-about = Цвет подсветки ссылок на файлы через @ в сообщениях. Любой hex-цвет можно задать в settings.json.
settings-mention-color-accent = Акцент
settings-mention-color-blue = Синий
settings-mention-color-green = Зелёный
settings-mention-color-amber = Янтарный
settings-mention-color-purple = Фиолетовый
settings-mention-color-red = Красный
chat-commands-and-skills = Команды и навыки (/)
chat-menu-clone = Клонировать сессию
chat-menu-copy-last = Скопировать последний ответ
chat-menu-export-html = Экспортировать HTML
chat-menu-session-info = Сведения о сессии
chat-queue-followup = Поставить в очередь
chat-shell-mode = Режим оболочки (!команда)
chat-shell-placeholder = Выполнить команду оболочки в этом проекте…
chat-steer = Направить
notify-needs-input = Ожидает вашего ввода
notify-needs-input-title = Ожидает вашего ввода: { $title }
notify-run-finished = Ответ завершён
settings-behavior = Поведение
settings-notify-on-complete = Уведомления о завершении
settings-notify-on-complete-about = Отправлять системное уведомление при завершении ответа или запросе ввода, если окно не в фокусе.
titlebar-session-actions = Действия с сессией
changes-ask-review = Попросить агента проверить файл
changes-ask-review-all = Попросить агента проверить все изменения
changes-branch = Текущая ветка: { $branch }
changes-commit = Коммит
changes-commit-placeholder = Сообщение коммита…
changes-commit-staged = Коммит ({ $count })
changes-commit-tooltip = Закоммитить индексированные изменения
changes-committed = Изменения закоммичены.
changes-committed-hash = Закоммичено { $hash }.
changes-discard = Отменить изменения
changes-discard-confirm = Отменить незакоммиченные изменения в { $path }?
changes-discard-file = Отменить изменения
changes-none-staged = Ничего не проиндексировано
changes-stage-all = Проиндексировать все изменения
changes-stage-before-commit = Проиндексируйте хотя бы один файл перед коммитом.
changes-stage-file = Проиндексировать файл
changes-staged-count = Проиндексировано: { $count }
changes-suggest-commit = Сформировать сообщение коммита
changes-unstage-all = Снять индексацию со всех
changes-unstage-file = Снять индексацию
palette-cmd-quick-open = Быстро открыть файл…
palette-cmd-reload-sessions = Перезагрузить сессии
palette-commands-placeholder = Введите команду, сессию или @файл…
palette-files-placeholder = Открыть файл в проекте (или введите > для команд)…
palette-footer-hint = ↑↓ навигация · Enter открыть · Esc закрыть · > команды · @ файлы
palette-group-app = Приложение
palette-group-files = Файлы
palette-group-session = Сессия
palette-group-view = Вид
palette-indexing-files = Индексация файлов проекта…
palette-new-in-project = Новая сессия в { $project }
palette-no-matches = Нет совпадений
palette-no-project = Сначала откройте проект для просмотра файлов
palette-tab-commands = Команды
palette-tab-files = Файлы
resources-about = Просмотр только для чтения { $folder } и конфигурации .pi проекта.
resources-endpoint-offline = Офлайн
resources-endpoint-online = Онлайн · { $ms } мс
resources-endpoint-online-models = Онлайн · { $ms } мс · моделей: { $count }
resources-endpoint-remote = Удалённый
resources-extensions-empty = Расширения или пакеты не установлены.
resources-extensions-title = Расширения и пакеты
resources-loading = Проверка конфигурации pi…
resources-mcp-empty = В mcp.json не настроены серверы MCP.
resources-mcp-title = Серверы MCP
resources-models-empty = В models.json не настроены пользовательские или локальные провайдеры.
resources-models-title = Локальные и пользовательские модели
resources-open-agent-dir = Открыть папку агента pi
resources-scope-global = Глобально
resources-scope-project = Проект
resources-skills-empty = Навыки и шаблоны запросов не найдены.
resources-skills-title = Навыки и шаблоны запросов
resources-title = Расширения, навыки, MCP и модели
titlebar-command-palette = Палитра команд
chat-mode-ask = Спросить
chat-mode-ask-tooltip = Режим подтверждения: запрашивать разрешение перед правками и командами. Нажмите для переключения (Авто / Спросить / План).
chat-mode-auto = Авто
chat-mode-auto-tooltip = Автоматический режим: запускать инструменты без подтверждения. Нажмите для переключения.
chat-mode-plan = План
chat-mode-plan-tooltip = Режим планирования: только чтение, блокирует правки и команды оболочки. Нажмите для переключения.
checkpoint-already-matches = Файлы рабочей области уже соответствуют этой контрольной точке.
checkpoint-checking-diff = Сравнение файлов с контрольной точкой…
checkpoint-confirm-title = Восстановить файлы до состояния перед этим сообщением?
checkpoint-files-will-change = Будет восстановлено файлов ({ $count }): { $files }
checkpoint-restore-and-rewind = Восстановить файлы и откатить чат
checkpoint-restore-failed = Не удалось восстановить контрольную точку: { $error }
checkpoint-restore-only = Восстановить файлы
checkpoint-restore-tooltip = Восстановить файлы к контрольной точке перед этим шагом
checkpoint-restored = Восстановлено файлов из контрольной точки: { $count }.
mission-active-sessions = Открытые сессии
mission-no-open-sessions = Открытых сессий пока нет. Запустите сессию на боковой панели.
mission-recent-sessions = Недавние сессии
mission-stat-projects = Проектов: { $count }
mission-stat-ready = Готово: { $count }
mission-stat-running = Выполняется: { $count }
mission-stat-waiting = Ожидает: { $count }
mission-status-waiting = Ожидает ввода
mission-subtitle = Обзор активных, ожидающих и недавних агентов по всем проектам.
mission-title = Центр управления
panel-terminal = Терминал
terminal-clear = Очистить экран (Ctrl+L)
terminal-copy = Скопировать видимый текст терминала
terminal-exited = Оболочка завершена
terminal-exited-code = Оболочка завершена ({ $code })
terminal-restart = Перезапустить оболочку
terminal-new-tab = Новая вкладка терминала
terminal-close-tab = Закрыть вкладку терминала
terminal-spawn-failed = Не удалось запустить оболочку: { $error }
worktree-badge-tooltip = Git worktree { $branch } (основной репозиторий: { $repo }). Нажмите для действий.
worktree-commit-first = Закоммитьте или отмените изменения в этом worktree перед слиянием.
worktree-created = Создан изолированный worktree на ветке { $branch }.
worktree-creating = Создание изолированного git worktree…
worktree-failed = Не удалось создать worktree: { $error }
worktree-main-dirty = В основном репозитории есть незакоммиченные изменения. Закоммитьте или уберите их в stash.
worktree-merge-back = Слить ветку в основной репозиторий
worktree-merged = Ветка { $branch } слита в основной репозиторий ({ $summary }).
worktree-merging = Слияние { $branch } в основной репозиторий…
worktree-needs-commit = Репозиторию нужен хотя бы один коммит перед созданием worktree.
worktree-new-session = Новая worktree-сессия
worktree-remove = Удалить worktree
worktree-removed = Worktree { $branch } удалён.
worktree-stop-before-remove = Остановите запущенные сессии в этом worktree перед удалением.
worktree-view-changes = Открыть панель изменений
status-usage-unlimited = Без лимита
status-usage-unlimited-local = Без лимита (локальная)
status-usage-tokens = { $tokens } ток.
limit-quota = лимит квоты
status-limit-quota = Квота
changes-branch-none = Нет коммитов ветки впереди { $base }.
changes-ci-failed = Ошибок: { $count }
changes-create-pr = Создать PR
changes-create-pr-tooltip = Создать или открыть pull request на GitHub
changes-discard-hunk = Отменить этот фрагмент
changes-discard-hunk-confirm = Отменить фрагмент #{ $hunk } в { $path }? Это действие нельзя отменить.
changes-fix-ci = Починить CI
changes-fix-ci-tooltip = Попросить активного агента исправить упавшие проверки CI
changes-open-in-editor = Открыть во внешнем редакторе
changes-pr-checking = Проверка PR…
changes-pr-created = Pull request создан
changes-publish-branch = Опубликовать
changes-publish-branch-tooltip = Отправить { $branch } и настроить отслеживание
changes-push = Отправить
changes-push-ahead-behind = Отправить ветку (впереди { $ahead }, позади { $behind })
changes-push-tooltip = Отправить коммиты в удалённый репозиторий
changes-pushed-branch = Отправлено: { $branch }
changes-scope-branch = Ветка
changes-scope-branch-tooltip = Показать все коммиты ветки относительно { $base }
changes-scope-working = Рабочая
changes-scope-working-tooltip = Показать незафиксированные изменения
changes-stage-hunk = Индексировать фрагмент
changes-unstage-hunk = Убрать фрагмент из индекса
changes-view-split = Рядом
changes-view-split-tooltip = Сравнение бок о бок
changes-view-unified = Единый
changes-view-unified-tooltip = Единый diff
