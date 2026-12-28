# Pi GPUI in Ukrainian. The source of every text is en.ftl next to this file;
# a text that is missing here is shown in English.
#
# Keep the ids and the { $names } as they are. Shortcuts are written the macOS
# way (⌘⇧R); on Linux and Windows the app shows them as Ctrl+Shift+R.

# The name of this language, in the language itself.
language-name = Українська

## The menu bar

menu-about = Про Pi GPUI
menu-check-for-updates = Перевірити оновлення…
menu-settings = Налаштування…
menu-services = Служби
menu-hide = Приховати Pi GPUI
menu-hide-others = Приховати інші
menu-show-all = Показати всі
menu-quit = Завершити Pi GPUI
menu-file = Файл
menu-new-session = Нова сесія
menu-close-session = Закрити сесію
menu-reload-sessions = Перезавантажити сесії проєкту
menu-reload-all-sessions = Перезавантажити всі сесії
menu-add-project = Додати проєкт…
menu-search-sessions = Пошук у сесіях…
menu-edit = Редагування
menu-undo = Скасувати
menu-redo = Повторити
menu-cut = Вирізати
menu-copy = Скопіювати
menu-paste = Вставити
menu-select-all = Вибрати все
menu-find = Знайти…
menu-find-next = Знайти далі
menu-find-previous = Знайти попереднє
menu-view = Перегляд
menu-left-panel = Ліва панель
menu-right-panel = Права панель
menu-files = Файли
menu-changes = Зміни
menu-session-tree = Дерево сесії
menu-change-model = Змінити модель
menu-toggle-details = Розгорнути або згорнути деталі кроків
menu-bigger-text = Більший текст
menu-smaller-text = Менший текст
menu-default-text-size = Звичайний розмір тексту
menu-enter-full-screen = Перейти в повноекранний режим
menu-window = Вікно
menu-minimize = Згорнути
menu-zoom = Змінити масштаб

## The title bar

titlebar-working = Працює
titlebar-ready = Готово
titlebar-stopped = Зупинено
titlebar-settings = Налаштування
titlebar-search = Пошук
titlebar-session-tree = Дерево сесії
titlebar-collapse-step-details = Згорнути деталі кроків
titlebar-expand-step-details = Розгорнути деталі кроків
titlebar-settings-and-more = Налаштування та інше
titlebar-left-panel = Ліва панель
titlebar-right-panel = Права панель
titlebar-downloading = Завантаження { $version }
titlebar-restart-to-update = Перезапустити й оновити
titlebar-downloaded = Версію Pi GPUI { $version } завантажено
titlebar-dismiss = Сховати
titlebar-minimize = Згорнути
titlebar-restore = Відновити
titlebar-maximize = Розгорнути
titlebar-close = Закрити

## The side panels

panel-projects = Проєкти
panel-files = Файли
panel-changes = Зміни

## Tabs and the sidebar

hub-empty-no-projects = Додайте теку проєкту, щоб почати
hub-empty-no-session = Виберіть сесію ліворуч або почніть нову
hub-add-project = Додати проєкт
hub-new-session = Нова сесія
hub-close-question = Закрити «{ $title }»?
hub-close-about = pi ще працює в цій сесії. Якщо її закрити, робота зупиниться. Сама сесія збережеться.
hub-close = Закрити
hub-stop-pi = Зупинити pi
hub-stop-question = Зупинити pi у «{ $title }»?
hub-stop = Зупинити
hub-cancel = Скасувати
hub-projects-not-saved = Не вдалося зберегти список проєктів: { $error }
hub-close-all-sessions = Закрити всі сесії
hub-settings = Налаштування
hub-close-settings = Закрити налаштування
hub-close-session = Закрити сесію
hub-close-file = Закрити файл
hub-search-sessions = Пошук у сесіях
# The menu of a side panel.
hub-move-to-the-left = Перемістити ліворуч
hub-move-to-the-right = Перемістити праворуч
hub-hide-panel = Сховати панель
hub-check-for-updates = Перевірити оновлення
hub-about = Про Pi GPUI
hub-quit = Вийти
hub-reload-project = Перезавантажити сесії цього проєкту
hub-remove-while-running = Триває робота: спершу зупиніть її
hub-remove-project = Прибрати зі списку
hub-hide-hidden-sessions = Сховати приховані сесії
hub-no-sessions-yet = Сесій поки немає
hub-loading-sessions = Завантаження сесій…
# The "…" button on a session of the sidebar.
hub-more = Ще
# The eye button on a session of the sidebar.
hub-show-hidden-toggle = Показати
hub-hide-toggle = Приховати
hub-move-to-trash = Перемістити в Кошик
hub-rename = Перейменувати
hub-show-session = Показати сесію
hub-hide-session = Приховати сесію
hub-delete-menu = Видалити…
hub-session-name = Назва сесії
hub-pi-not-ready = pi ще не готовий, спробуйте за кілька секунд.
# { $holder } is the name of another program, or the text of hub-another-app.
hub-rename-open-elsewhere = Цю сесію відкрито в { $holder }. Перейменуйте її там або спершу закрийте.
hub-could-not-rename = Не вдалося перейменувати сесію: { $error }
hub-close-all-about = Після закриття робота зупиниться. Самі сесії збережуться.
hub-close-all = Закрити всі
hub-delete-question = Видалити «{ $title }»?
hub-delete-about = Файл сесії переміститься в Кошик, звідти його можна відновити.
hub-delete-confirm = Видалити
hub-delete-open-elsewhere = Цю сесію відкрито в { $holder }. Спершу закрийте її там.
hub-could-not-delete = Не вдалося видалити сесію: { $error }
hub-hidden-sessions = { $count ->
    [one] { $count } прихована сесія
    [few] { $count } приховані сесії
   *[many] { $count } прихованих сесій
}
hub-close-all-question = { $count ->
    [one] pi працює в { $count } сесії. Усе одно закрити всі?
   *[other] pi працює в { $count } сесіях. Усе одно закрити всі?
}

## Notices and questions of the window

hub-up-to-date = Pi GPUI { $version }: це остання версія.
hub-update-ready = Версія Pi GPUI { $version } готова: натисніть «Перезапустити й оновити» в заголовку вікна.
hub-update-available = Доступна версія Pi GPUI { $version }: натисніть на неї внизу лівої панелі, щоб переглянути зміни й завантажити.
hub-update-failed = Не вдалося оновити: { $error }
hub-updated = Застосунок оновлено до Pi GPUI { $version } (з { $previous }).
hub-restart-question = pi ще працює. Усе одно перезапустити?
hub-restart-about = Робота зупиниться, самі сесії збережуться.
hub-restart = Перезапустити
hub-reload = Перезавантажити
hub-plugin-needs-session = Спершу відкрийте сесію: плагіну нікуди вставити текст.
# A pi-gpui:// link that points to a folder that is gone.
hub-link-no-project = Не вдалося відкрити { $url }: такої теки проєкту немає.
# The button of the folder picker.
hub-add = Додати
hub-picker-failed = Не вдалося відкрити вибір теки: { $error }
hub-project-still-running = У «{ $project }» ще триває робота. Зупиніть її, перш ніж прибирати проєкт.
hub-add-a-project-first = Спершу додайте проєкт.
hub-another-app = іншому застосунку
hub-open-elsewhere = Цю сесію відкрито в { $holder }. Спершу закрийте її там: pi не захищає файл сесії від запису з двох місць.
hub-pi-being-checked = pi ще перевіряється, спробуйте за кілька секунд.
hub-pi-not-ready-steps = pi не готовий: кроки показано в основній області.
hub-reload-question = { $count ->
    [one] pi працює в { $count } сесії. Усе одно перезавантажити?
   *[other] pi працює в { $count } сесіях. Усе одно перезавантажити?
}
hub-reloaded = { $count ->
    [one] Перезавантажено { $count } сесію.
    [few] Перезавантажено { $count } сесії.
   *[many] Перезавантажено { $count } сесій.
}

## When pi is missing, too old or too new

setup-checking-pi = Перевірка pi…
# The chip at the bottom of the sidebar.
setup-chip-not-installed = pi не встановлено
setup-chip-did-not-start = pi не запустився
setup-chip-update-needed = pi { $version } · потрібне оновлення
setup-chip-not-supported = pi { $version } · поки не підтримується
setup-install-title = Встановіть pi, щоб почати
setup-install-about = Pi GPUI це вікно для кодинг-агента pi. Встановіть pi один раз: моделі, розширення й сесії спільні з терміналом.
setup-update-title = Оновіть pi
setup-update-about = Встановлено pi { $version }. Застосунку потрібен pi { $needed } або новіший.
setup-newer-title = pi { $major }.{ $minor } новіший за цей застосунок
setup-newer-about = Ця версія Pi GPUI підтримує pi { $major }.x. Новіша версія застосунку може підтримувати pi { $installed }.
setup-failed-title = Не вдалося запустити pi
setup-failed-about = pi знайдено, але `pi --version` не відповів.
setup-copy = Скопіювати
setup-check-again = Перевірити знову
setup-checks-on-return = Перевірка повториться й тоді, коли ви повернетеся в застосунок
# Above a command to copy.
setup-installer = Інсталятор
setup-npm = Або через npm (Node.js 22.19+)
setup-pi-documentation = Документація pi
setup-unusual-place = pi встановлено в незвичному місці? Вкажіть шлях до нього в PI_EXECUTABLE і відкрийте застосунок знову.
setup-run-in-a-terminal = Виконайте в терміналі
setup-update-with-npm = Встановлювали через npm? Тоді повторіть команду npm install.
setup-found = Знайдено { $program }
setup-check-for-updates = Перевірити оновлення
setup-check-pi-again = Перевірити pi знову
setup-found-version = Знайдено pi { $version } у { $program }
setup-error = Помилка
setup-needs-node = pi потрібен Node.js 22.19 або новіший у тому самому PATH.

## Chat

chat-message-placeholder = Повідомлення для pi…
# The name of a pasted picture in the message field.
attachment-image = Зображення { $number }
chat-link-checking = Перевірка { $session }
chat-link-open = Відкрити { $session }
chat-link-project-missing = проєкту { $project } немає в бічній панелі
chat-link-add-project = Ця сесія належить до { $folder }. Додайте цей проєкт у бічну панель, щоб відкрити її тут.
chat-link-current = Ви зараз у цій сесії
chat-new-session = Нова сесія
chat-could-not-start = Не вдалося запустити { $program }: { $error }
chat-pi-is-not-connected = pi не підключено
chat-unrecognized-line-from-pi = Незрозумілий рядок від pi: { $line }
chat-run-stopped = Роботу зупинено.
chat-retry = Повтор { $attempt }/{ $attempts }: { $error }
chat-retries-did-not-help = Повтори не допомогли
chat-compaction-failed = Не вдалося стиснути контекст
chat-extension-error = Помилка розширення { $extension }: { $error }
chat-unknown-error = невідома помилка
chat-go-back-not-in-tree = Не вдалося перейти: цього повідомлення немає в дереві сесії pi.
# What /session prints. { $context } is one of the two lines after this one.
chat-info =
    Сесія: { $file }
    Повідомлення: { $from_you } від вас, відповідей: { $answers }, викликів інструментів: { $tool_calls }.
    Токени: { $input } на вхід, { $output } на вихід, { $cache_read } з кешу.
    Вартість: ${ $cost }.
    { $context }
chat-info-not-saved = ще не збережено
chat-info-context = Контекст: { $tokens } з { $window } ({ $percent }%).
chat-info-context-unknown = Контекст: стане відомий після наступної відповіді.
chat-copied-the-last-answer = Останню відповідь скопійовано.
chat-nothing-to-copy = Поки немає відповіді, яку можна скопіювати.
chat-exported-to = Експортовано в { $path }
chat-wait-to-clone = Дочекайтеся, поки pi звільниться, і клонуйте.
chat-name-usage = Використання: /name <нова назва сесії>
chat-wait-to-compact = Дочекайтеся, поки pi закінчить, і стискайте.
chat-wait-to-move = Дочекайтеся, поки pi звільниться, і переходьте по дереву.
chat-move-needs-extension = Для переходу по дереву потрібне розширення pi від застосунку, а записати його в теку даних застосунку не вдалося.
chat-fork-not-a-point = Не вдалося зробити форк: pi не вважає це повідомлення точкою форку.
chat-fork-cancelled = Розширення скасувало форк.
chat-search-models = Пошук моделей…
chat-unknown-status = статус невідомий
chat-pi-exited = pi завершився ({ $status }).
chat-status-forking = Створюється форк…
chat-status-moving = Перехід по дереву сесії…
chat-status-compacting = Стиснення контексту…
chat-status-loading = Завантаження історії…
chat-status-sending = Надсилання…
chat-status-waiting = Очікування вашої відповіді…
chat-status-running = Виконується { $tool }…
chat-status-writing = Пише…
chat-status-thinking = Думає…
chat-status-working = Працює…
chat-model = Модель
chat-restart-pi = Перезапустити pi
chat-steering-message = Коригувальне повідомлення
chat-live-log = Лог у реальному часі
chat-full-log = Повний лог
chat-summary-branch = Підсумок гілки, з якої ви пішли
chat-summary-compacted = Контекст стиснено
chat-summary-stopped = Стиснення зупинено
chat-summary-failed = Не вдалося стиснути контекст: { $reason }
chat-summary-tokens = { $before } → { $after } токенів
chat-summary-from-tokens = було { $before } токенів
chat-fork-from-this-message = Форк від цього повідомлення
chat-fork-after-this-turn = Форк після цього ходу
chat-go-back-to-message = Повернутися й змінити це повідомлення
chat-go-back-to-this-answer = Повернутися до цієї відповіді
chat-loading-models = Завантаження моделей…
chat-no-models-match = Відповідних моделей немає
chat-thinking-level = Міркування
chat-change-model = Змінити модель
chat-to-stop = зупинити
# Next to the keys, like "to stop": the message waits until pi is done.
chat-to-queue = у чергу
chat-steer-the-run = Скоригувати роботу
chat-queued-header = У черзі ({ $count })
# After a run was stopped or failed: nothing is sent by itself until then.
chat-queue-held = У черзі ({ $count }), підуть після вашого наступного повідомлення
chat-queue-steer-now = Спрямувати зараз
chat-queue-send-now = Надіслати зараз
chat-queue-edit = Редагувати повідомлення в черзі
chat-queue-remove = Видалити з черги
chat-send = Надіслати
chat-bash-already-running = Команда оболонки вже виконується. Спочатку натисніть Esc, щоб зупинити її.
chat-bash-cancelled = Команду скасовано.
chat-bash-exit-code = Завершено з кодом { $code }
chat-run-shell-command = Виконати команду оболонки
chat-shell-input = Команда оболонки, pi побачить вивід
chat-shell-input-private = Команда оболонки, pi її не побачить
chat-stop = Зупинити
chat-compact-context = Стиснути контекст
chat-attach-files = Прикріпити файли або папки
chat-attach-prompt = Прикріпити
chat-loading-session-history = Завантаження історії сесії…
chat-ready = Готово
# $key is the key that sends, like "Enter" or "⌘↩".
chat-empty-hint = Опишіть завдання нижче. { $key } надішле його pi.
chat-provider-error = Помилка провайдера
chat-response-interrupted = Відповідь перервано.
chat-hide-output = Сховати вивід
chat-show-output = Показати вивід
chat-hide-details = Сховати подробиці
chat-show-details = Показати подробиці
chat-show-in-full = Показати повністю
chat-hide-summary = Сховати підсумок
chat-show-summary = Показати підсумок
chat-hide-thought = Сховати міркування
chat-show-thought = Показати міркування
chat-open-file = Відкрити файл
# Under the first lines of a tool's output.
chat-more-lines = { $count ->
    [one] … ще { $count } рядок
    [few] … ще { $count } рядки
   *[many] … ще { $count } рядків
}
# Above the last lines of a tool's output.
chat-earlier-lines = { $count ->
    [one] … { $count } рядок вище
    [few] … { $count } рядки вище
   *[many] … { $count } рядків вище
}
# How fast an answer was written: "48 tok/s", "1.2k tokens in 25.7 s".
chat-speed-rate = { $rate } ток/с
chat-speed-detail = { $tokens } токенів за { $seconds } с
chat-copy-code = Скопіювати код
chat-copy-as-markdown = Скопіювати як Markdown
chat-copy-message = Скопіювати повідомлення
# Inside "Retry 2/3: …" when pi gives no reason.
chat-provider-error-short = помилка провайдера

## Chat: the command menu, the session tree and the context ring

chat-select = Вибрати
chat-complete = Доповнити
chat-run = Виконати
chat-add-the-skill = Додати скіл
chat-add-the-file = Додати файл
chat-loading-files = Завантаження файлів…
chat-close = Закрити
chat-loading-the-session-tree = Завантаження дерева сесії…
chat-tree-empty = Тут поки порожньо: спершу надішліть повідомлення.
chat-your-message = Ваше повідомлення
chat-answer = Відповідь
chat-compaction-summary = Підсумок стиснення
chat-branch-summary = Підсумок гілки
chat-session-tree = Дерево сесії
# Under the title: "12 entries, 2 branch points".
chat-tree-summary = { $entries ->
    [one] { $entries } запис
    [few] { $entries } записи
   *[many] { $entries } записів
}, { $branches ->
    [0] без розгалужень
    [one] { $branches } точка розгалуження
    [few] { $branches } точки розгалуження
   *[many] { $branches } точок розгалуження
}
chat-move = Переміщення
chat-branches = Гілки
chat-go-here = Перейти сюди
chat-go-here-summarize = Перейти сюди й підсумувати гілку, яку залишаєте
chat-fork-into-a-new-session = Форк у нову сесію
chat-context-compacted = Контекст стиснено
chat-branch-summary-of = Підсумок гілки: { $text }
# Who wrote an entry of the tree.
chat-tree-you = Ви
# A mark on the entry of the tree the session is at.
chat-tree-current = поточна
chat-context-used = Контекст зайнято на { $percent }%
chat-context-usage = Використання контексту
chat-context-used-of = Зайнято { $percent }% · { $tokens } / { $window } токенів
chat-context-known-later = Стане відомо після наступної відповіді · { $window } токенів
chat-unknown-for-this-model = Для цієї моделі невідомо
chat-compacts-automatically-at = Автостиснення на { $percent }%
chat-automatic-compaction-is-off = Автостиснення вимкнено
chat-context-window = Контекстне вікно
chat-last-turn = Останній хід
chat-cache-share = { $percent }% з кешу
chat-expires-in = Спливає через
# Instead of the time left, in "Expires in".
chat-cache-expired = сплив
chat-prompt-cache = Кеш промпту
chat-plan-limits = Ліміти тарифу
# { $time } is one of the "until" texts below: "3 hr 25 min".
chat-resets-in = до скидання: { $time }
# { $limit } is one of the "limit" texts below: "weekly limit".
chat-limit-used = { $percent }%, { $limit }
chat-last-answer = Остання відповідь
chat-speed = Швидкість
chat-written = Написано
chat-this-session = Ця сесія
chat-input-output = Вхід / вихід
chat-cache-read-write = Кеш: читання / запис
chat-cost = Вартість
chat-subscription = Підписка

## Chat: the commands after "/"

# Where a command of the menu comes from, shown next to it.
slash-source-app = застосунок
slash-source-extension = розширення
slash-source-prompt = промпт
slash-source-skill = скіл
# What a command takes after its name: square brackets when it also runs
# without it.
slash-arguments-instructions = [інструкції]
slash-arguments-provider = [провайдер]
slash-arguments-name = <назва>
slash-compact = Стиснути історію й звільнити контекст
slash-tree = Відкрити дерево сесії й перейти в іншу точку
slash-fork = Форк від вашого повідомлення (відкриється дерево)
slash-clone = Скопіювати цю сесію в нову
slash-model = Змінити модель
slash-login = Увійти в акаунт провайдера моделей
slash-logout = Вийти з акаунта провайдера моделей
slash-new = Почати нову сесію
slash-name = Перейменувати цю сесію
slash-session = Показати відомості про сесію, витрати й вартість
slash-copy = Скопіювати останню відповідь
slash-export = Експортувати сесію в HTML

## Chat: a question from pi or a plugin

# In the message field while a question waits for typed text.
dialog-answer-placeholder = Введіть відповідь. Enter надішле її, Esc скасує.
dialog-yes = Так
dialog-no = Ні
dialog-answer-below = Дайте відповідь у полі повідомлення нижче
dialog-empty-answer = (порожня відповідь)
dialog-cancelled = Скасовано
dialog-closed = Відповідь більше не очікується
# What the keys under a question do: "↑↓ choose", "Enter answer", "Esc cancel".
dialog-key-choose = вибрати
dialog-key-answer = відповісти
dialog-key-send = надіслати
dialog-key-cancel = скасувати
dialog-or-type = або введіть нижче номер чи свою відповідь
dialog-pi-is-asking = pi запитує
dialog-pi-asked = pi запитав

## Chat: the full output of a command

log-lines = { $count ->
    [one] { $count } рядок
    [few] { $count } рядки
   *[many] { $count } рядків
}
log-loading = Завантаження повного логу…
log-file-gone = Повного логу більше немає ({ $error }); це те, що передав pi.
log-showing-the-end = Показано останні 16 МБ; ще { $megabytes } МБ є у файлі логу.
log-live = У реальному часі: найсвіжіший вивід (pi передає до 2000 рядків або 50 КБ). Повний лог відкриється тут, коли команда завершиться.
log-cut-and-gone = pi обрізав цей вивід, а файлу з повним логом більше немає.
log-no-output-yet = Виводу поки немає…
log-no-output = Виводу немає.
log-copy-the-log = Скопіювати лог
log-call = Виклик
log-output = Вивід
log-copy-the-call = Копіювати виклик
log-open-in-editor = Відкрити в редакторі
log-close = Закрити

## Chat: links to other sessions in a tool call

# A short reason next to a link that cannot be opened, then the long one for
# its tooltip.
link-file-not-found = файл не знайдено
link-file-not-found-long = { $file } не існує.
link-unreadable = не читається
link-unreadable-long = Не вдалося прочитати { $file }: { $error }.
link-not-a-session = не сесія pi
link-not-a-session-long = { $file } не є файлом сесії pi.

## Plugins

plugin-show = Показати
plugin-hide = Сховати
plugin-cancel = Скасувати
# What the keys under a plugin's question do: "Enter submit", "Esc cancel".
plugin-key-submit = надіслати
plugin-key-next = далі
plugin-key-cancel = скасувати
plugin-key-move = переміщення
plugin-key-toggle = перемкнути
plugin-key-pick = вибрати
# Under a field for a secret such as an API key.
plugin-secret-note = Потрапить у плагін, а не в модель і не в чат
plugin-next = Далі
plugin-back = Назад
# On a view a plugin draws in a tool call, such as a game.
plugin-playing-elsewhere = Запущено в новішому повідомленні
plugin-release-keyboard = Esc, щоб повернути клавіатуру
plugin-click-to-play = Натисніть, щоб запустити
plugin-starting = Запуск { $title }…
plugin-type-your-answer = Введіть відповідь
plugin-other = Інше
plugin-already-loaded = Плагін { $id } уже завантажено; копію в { $folder } пропущено.
plugin-not-loaded = Плагіни не завантажено: { $errors }
plugin-input = Введення
plugin-secret-placeholder = Вставте або введіть значення
plugin-submit = Надіслати
plugin-unavailable = Плагін «{ $name }» недоступний: { $error }
plugin-no-messages = Плагін «{ $name }» не приймає повідомлення: { $error }
plugin-could-not-start = Не вдалося запустити плагін «{ $name }»: { $error }
plugin-stopped = Плагін «{ $name }» зупинився з помилкою. { $details }

## Search in sessions

search-placeholder = Пошук у сесіях…
search-match-case = Враховувати регістр
search-match-whole-words = Слова повністю
search-use-regular-expression = Регулярний вираз
search-invalid-regular-expression = Неправильний регулярний вираз: { $error }
search-about = Шукає в тому, що написали ви й що відповів pi, у сесіях усіх проєктів з бічної панелі. У виводі інструментів пошук не ведеться.
search-no-matches = Збігів немає
# { $matches } and { $sessions } are numbers that pick the form; { $shown } is
# { $matches } written for reading: "1,204".
search-found = { $matches ->
    [one] { $shown } збіг
    [few] { $shown } збіги
   *[many] { $shown } збігів
} у { $sessions ->
    [one] { $sessions } сесії
   *[other] { $sessions } сесіях
}
# { $found } is the text above.
search-found-truncated = { $found }. Пошук зупинено на { $limit }: уточніть запит, щоб побачити решту
search-matches = { $matches ->
    [one] { $shown } збіг
    [few] { $shown } збіги
   *[many] { $shown } збігів
}
search-searching = Триває пошук
search-more-lines = У цій сесії збігаються й інші рядки; відкрийте її, щоб їх побачити.
# The title of the search.
search-title = Пошук у сесіях
search-close-search = Закрити пошук
search-regex-too-big = регулярний вираз завеликий
search-untitled-session = Сесія без назви

## Find in the session (⌘F): a bar over the messages

find-placeholder = Знайти в цій сесії…
find-no-matches = Немає збігів
find-previous = Попередній збіг
find-next = Наступний збіг
find-close = Закрити

## The Changes panel

changes-modified = Змінено
changes-added = Додано
changes-deleted = Видалено
changes-renamed = Перейменовано
changes-untracked = Не відстежується
changes-renamed-from = Перейменовано з { $path }
# Above the list: "3 files  +12 −4".
changes-files = { $count ->
    [one] { $count } файл
    [few] { $count } файли
   *[many] { $count } файлів
}
changes-more-lines = { $count ->
    [one] ще { $count } рядок не показано
    [few] ще { $count } рядки не показано
   *[many] ще { $count } рядків не показано
}
changes-binary-file = Двійковий файл
changes-no-text-changes = Змін у тексті немає
changes-no-session = Відкрийте сесію, щоб побачити зміни в її проєкті.
changes-reading-git-diff = Читання git diff…
changes-not-a-repository = Цей проєкт не є репозиторієм git.
changes-git-diff-failed = git diff завершився з помилкою: { $error }
changes-none = Змін відносно HEAD немає.
changes-title = Робоче дерево відносно HEAD
changes-refresh = Оновити
changes-unified = Разом
changes-split = Поруч
changes-split-needs-room = Для двох колонок панель завузька
changes-could-not-run-git = не вдалося запустити git: { $error }
changes-git-exited-with = git завершився: { $status }
changes-review-add-comment = Додати коментар рев'ю до цього рядка
changes-review-clear = Очистити всі коментарі
changes-review-comment-placeholder = Напишіть коментар рев'ю для агента…
changes-review-count = Коментарів: { $count }
changes-review-delete = Видалити коментар
changes-review-edit = Редагувати коментар
changes-review-save = Зберегти
changes-review-send = Надіслати агенту

## The Files panel

files-reveal-in-finder = Показати у Finder
files-show-in-file-manager = Показати у файловому менеджері
files-no-session = Відкрийте сесію, щоб побачити файли її проєкту.
files-could-not-read = Не вдалося прочитати теку: { $error }
files-empty = Ця тека порожня.
files-refresh = Оновити
files-open-in-editor = Відкрити в редакторі
files-add-to-message = Додати в повідомлення
files-copy-relative-path = Скопіювати відносний шлях

## The file viewer

file-loading = Завантаження…
file-empty = Цей файл порожній.
file-binary = Бінарний файл, тут не показано.
file-too-large = Цей файл більший за { $megabytes } МБ і завеликий, щоб показати його тут.
file-read-failed = Не вдалося прочитати файл: { $error }
file-image-failed = Не вдалося показати зображення: { $error }
file-image-too-large = Це зображення завелике, щоб показати його тут.
file-preview = Перегляд
file-source = Джерело
file-wrap = Перенос
file-wrap-hint-on = Довгі рядки переносяться
file-wrap-hint-off = Довгі рядки прокручуються горизонтально
file-edit = Редагувати
file-edit-hint = Редагувати цей файл
file-edit-too-large = Файли понад 100 КБ тут редагувати не можна
file-edit-not-utf8 = Тут можна редагувати лише текст у UTF-8
file-edit-done = Готово
file-save = Зберегти
file-save-hint = Зберегти файл
file-save-failed = Не вдалося зберегти: { $error }
file-unsaved = Є незбережені зміни
file-disk-changed = Файл змінився на диску, поки ви його редагували.
file-disk-gone = Файл видалено з диска. Ваш текст залишився тут.
file-disk-load = Завантажити файл
file-disk-overwrite = Перезаписати
file-close-dirty-question = Зберегти зміни в { $name }?
file-close-dirty-about = Якщо не зберегти, вони зникнуть.
file-close-discard = Не зберігати
file-changes-count = ±{ $count }
file-changes-count-hint = Перейти до наступної зміни відносно HEAD
file-find-placeholder = Знайти в цьому файлі…
file-find-count = { $current } з { $total }
file-find-count-more = { $current } з { $total }+
# { $count } is a number that picks the form; { $shown } is { $count }
# written for reading: "1,204".
file-status-lines = { $count ->
    [one] { $shown } рядок
    [few] { $shown } рядки
   *[many] { $shown } рядків
}
file-status-chars = { $count ->
    [one] { $shown } символ
    [few] { $shown } символи
   *[many] { $shown } символів
}
file-status-eol-mixed = змішані закінчення рядків
# The size of the file in the footer of a file tab. { $size } is the number
# in that unit: "512", "1.5".
file-status-bytes = { $size } Б
file-status-kilobytes = { $size } КБ
file-status-megabytes = { $size } МБ
file-status-gigabytes = { $size } ГБ

## Settings

settings-no-such-theme = У теці тем немає теми «{ $name }»; використовується системне оформлення.
settings-could-not-save = не вдалося зберегти: { $error }
settings-not-an-object = у файлі має бути один об'єкт JSON
settings-theme-file-empty = у "themes" немає тем
settings-theme-needs-background = потрібен колір "background" (або "style": {"{"}"editor.background"{"}"})
# A value typed into a setting of a plugin. { $setting } is its title.
settings-does-not-fit = «{ $text }» не підходить для налаштування «{ $setting }».
settings-theme-not-loaded = Тему не завантажено: { $error }
settings-width-standard = Звичайна
settings-width-wide = Широка
settings-width-full = На все вікно
settings-new-theme = Нова тема
settings-could-not-create-a-theme = Не вдалося створити тему: { $error }
settings-open-the-themes-folder = Відкрити теку тем
# The buttons around a text size.
settings-smaller = Менше
settings-larger = Більше
settings-title = Налаштування
settings-about = Зберігаються в { $file }. Головне джерело це файл: редагуйте його вручну або доручіть агенту, застосунок застосує зміни після збереження.
settings-open-settings-json = Відкрити settings.json
settings-file-unreadable = Не вдалося прочитати settings.json, діють попередні налаштування: { $error }
settings-model-providers = Провайдери моделей
settings-language = Мова
settings-language-about = Мова інтерфейсу. «Системна» наслідує мови вашого пристрою. Те, що пишуть pi і модель, не перекладається.
# The first choice of the language: follow the system.
settings-language-system = Системна
settings-your-languages = Свої мови
settings-your-languages-about = Файли Fluent у { $folder }. Файл з іменем нової мови, наприклад de.ftl, додає мову; файл з іменем мови зі списку вище змінює її тексти. Зміни застосовуються після збереження.
settings-new-language = Нова мова
settings-could-not-create-a-language = Не вдалося створити файл мови: { $error }
settings-open-the-languages-folder = Відкрити теку мов
settings-appearance = Оформлення
settings-theme-palette = Палітра теми
settings-theme-palette-about = Вбудовані кольори інтерфейсу й коду.
settings-theme-mode = Режим теми
settings-mode-system = Системний
settings-mode-light = Світлий
settings-mode-dark = Темний
settings-theme-mode-about = «Системний» наслідує світле або темне оформлення пристрою.
settings-your-themes = Свої теми
settings-your-themes-about = Файли JSON у { $folder }. Достатньо шести кольорів; теми Zed теж підходять. Зміни застосовуються після збереження.
settings-chat-width = Ширина чату
settings-chat-width-about = Повідомлення й поле введення не ширші за { $width } px. Іншу ширину можна задати в settings.json.
settings-chat-width-full-about = Повідомлення й поле введення займають усю ширину вікна.
settings-scrollbar = Смуги прокручування
settings-scrollbar-about = «Як у системі» наслідує пристрій: на macOS налаштування «Показувати смуги прокручування», на Windows і Linux вони видимі завжди.
settings-scrollbar-system = Як у системі
settings-scrollbar-always = Завжди
settings-scrollbar-never = Ніколи
settings-file-tabs = Вкладки файлів
settings-file-tabs-about = Де відкриваються файли з панелі файлів.
settings-file-tabs-tabs = Вкладки
settings-file-tabs-pane = Бічна панель
settings-send-key = Надсилати повідомлення
settings-send-key-about = «Як у pi» бере клавіші з keybindings.json у теці pi. Зі сполученням клавіш звичайний Enter починає новий рядок.
settings-send-key-pi = Як у pi
settings-status-bar = Нижній рядок
settings-status-bar-about = Рядок унизу вікна: модель, її контекст і ліміти підписки.
settings-status-bar-show = Показувати
settings-status-bar-hide = Сховати
settings-fonts = Шрифти
settings-interface-font = Шрифт інтерфейсу
settings-interface-font-about = Шрифт усього інтерфейсу. ".SystemUIFont" означає системний шрифт.
settings-interface-size = Розмір інтерфейсу
settings-interface-size-about = Робить інтерфейс більшим або меншим: його текст, значки, рядки й кнопки. Повідомлення та код зберігають свої розміри.
settings-message-size = Розмір повідомлень
settings-message-size-about = Розмір тексту ваших повідомлень і відповідей агента.
settings-code-font = Шрифт коду
settings-code-font-about = Шрифт блоків коду, виводу інструментів і коду в рядку.
settings-code-size = Розмір коду
settings-code-size-about = Розмір тексту в блоках коду в повідомленнях і у відкритих файлах.
settings-updates = Оновлення
settings-auto-update = Оновлення застосунку
settings-auto-update-about = «Автоматично» завантажує нову версію у фоні, а перезапускаєте ви, коли зручно. «Спершу питати» показує, що вона є, і завантажує після натискання. «Вимкнено» шукає лише тоді, коли ви натиснете «Перевірити оновлення», і теж спершу питає.
settings-auto-update-auto = Автоматично
settings-auto-update-ask = Спершу питати
settings-auto-update-off = Вимкнено

## Settings: logging pi in to a model provider

login-filter-placeholder = Знайти провайдера…
login-pi-is-not-ready-yet = pi ще не готовий.
login-your-answer = Ваша відповідь
login-could-not-start-pi = Не вдалося запустити pi: { $error }
login-done = Тепер pi може використовувати { $provider }.
login-done-reloaded = Тепер pi може використовувати { $provider }. Відкриті сесії перезавантажено.
login-done-reload-later = Тепер pi може використовувати { $provider }. Перезавантажте сесії (⌘⇧R), коли робота закінчиться, щоб і вони його використовували.
login-could-not-answer-pi = Не вдалося відповісти pi: { $error }
login-logged-out = Ви вийшли з { $provider }. Відкриті сесії використовуватимуть його до перезавантаження (⌘⇧R).
login-about = Увійдіть в акаунт провайдера або вкажіть API-ключ, як через /login у терміналі pi. Вхід виконує сам pi і зберігає дані в { $file }; застосунок їх не читає.
login-asking-pi-about-providers = Запитуємо в pi список провайдерів
login-could-not-list-providers = Не вдалося отримати список провайдерів: { $error }
# How a provider that is ready got its credentials.
login-how-account = акаунт
login-how-api-key = API-ключ
login-how-stored = збережені дані
login-how-environment = змінні середовища або models.json
login-no-provider-yet = У pi ще не налаштовано жодного провайдера.
login-ready = Готові
# Before the row of provider buttons.
login-log-in-to = Увійти в
login-more-providers = і ще { $count }: почніть вводити, щоб знайти
login-no-provider-matches = Такого провайдера немає. pi показує ті, у які вміє входити.
login-logging-in-to = Вхід у { $provider }
login-logged-in-to = Вхід у { $provider } виконано
login-cancelled = Вхід у { $provider } скасовано
login-did-not-finish = Вхід у { $provider } не завершено
login-open-in-the-browser = Відкрити в браузері
login-log-out = Вийти
login-send = Надіслати
login-use-an-api-key-instead = Використати API-ключ
login-cancel = Скасувати
login-close = Закрити
login-could-not-run-pi = не вдалося запустити pi: { $error }
login-no-provider-list = pi не повернув список провайдерів
login-logout-failed = pi auth logout завершився з помилкою

## pi's version, and updates of pi and its extensions

piup-not-tested-tooltip = Застосунок перевірено з pi до { $major }.{ $minor }.x. Має працювати; перевірте оновлення застосунку.
piup-works = Працює з цією версією Pi GPUI.
piup-not-tested = Із цим застосунком ще не перевірено (перевірено до { $major }.{ $minor }.x). Має працювати; якщо щось зламається, перевірте оновлення застосунку.
piup-too-new = Застосунок підтримує pi { $major }.x. Спершу оновіть Pi GPUI або дочекайтеся версії з підтримкою pi { $latest }.
piup-title = оновлення pi
piup-update-pi = Оновити pi
piup-updating-pi-to = Оновлення pi до { $latest }
piup-check-for-app-updates = Перевірити оновлення застосунку
piup-updating-package = Оновлення { $package }
piup-update = Оновити
piup-extension-updates = Оновлення розширень
# After an update. { $label } is one of the "Updating …" texts above.
piup-done = { $label }: готово.
piup-done-reloaded = { $label }: готово. Відкриті сесії перезавантажено.
# Some sessions were reloaded; these were not, because pi is working in them.
piup-done-reload = { $label }: готово. Сесії, у яких працює pi, залишаться на попередній версії, поки ви їх не перезавантажите (⌘⇧R).
piup-failed = { $label }: помилка: { $error }
# The button next to the pi version, and how its check ended.
piup-check = Перевірити оновлення pi та розширень
piup-checking = Перевірка…
piup-up-to-date = pi та розширення вже найновіші.
piup-check-failed = Не вдалося перевірити оновлення: { $error }
# In the title bar, when extensions have updates.
piup-extensions = { $count ->
    [one] { $count } розширення
    [few] { $count } розширення
   *[many] { $count } розширень
}
piup-update-all = Оновити всі ({ $count })
piup-updating-extensions = { $count ->
    [one] Оновлення { $count } розширення
   *[other] Оновлення { $count } розширень
}

appup-available = Доступна Pi GPUI { $version }
appup-title = Оновлення Pi GPUI
appup-about = Завантажується у фоні. Коли все буде готово, у заголовку вікна з’явиться «Перезапустити й оновити».
appup-download = Завантажити
appup-see-changes = Переглянути зміни

## Running pi

pi-not-found = pi не знайдено. Встановіть pi або вкажіть шлях до нього в PI_EXECUTABLE.
pi-version-unreadable = Не вдалося дізнатися версію { $program }: { $details }
pi-too-old = Встановлений pi { $version } ({ $program }) застарий: застосунку потрібен pi { $needed } або новіший. Оновіть pi і відкрийте застосунок знову.
pi-too-new = Встановлений pi { $version } ({ $program }) це нова мажорна версія: застосунок підтримує pi { $major }.x. Перевірте оновлення застосунку.
# A setup names a pi that is not there.
pi-no-such-file = такого файлу немає
pi-could-not-run-pi = не вдалося запустити pi: { $error }
pi-update-failed = pi update завершився з помилкою
pi-unexpected-output = неочікуваний вивід `{ $output }`
pi-exited-with = завершився: { $status }
pi-timed-out = час вийшов, а зупинити не вдалося: { $error }
pi-no-answer = немає відповіді за { $seconds } с
pi-exited-before-rename = pi завершився, не перейменувавши сесію
pi-rename-failed = не вдалося перейменувати
pi-process-stopped = процес зупинено
pi-process-no-input = процес не приймає введення

## Updating the app

update-not-in-dev-build = оновлення працюють у встановленому застосунку, а не в збірці для розробки
update-download-gone = завантаженого оновлення більше немає; його буде завантажено знову
update-could-not-restart = не вдалося перезапуститися для оновлення: { $error }
update-app-not-found = не вдалося знайти застосунок для перезапуску: { $error }
update-could-not-relaunch = не вдалося перезапуститися: { $error }; відкрийте застосунок знову
update-unexpected-answer = неочікувана відповідь GitHub: { $error }
update-could-not-run-curl = не вдалося запустити curl: { $error }
update-rate-limited = GitHub поки обмежує перевірку оновлень із цієї мережі. Застосунок спробує знову сам.
update-github-did-not-answer = GitHub не відповів: { $error }
update-no-home = немає домашньої теки
update-no-app-inside = у завантаженому архіві немає застосунку
update-wrong-app = завантажено не Pi GPUI { $version } ({ $identifier } { $found })
update-cannot-write-move = не вдалося записати поруч із застосунком у { $folder } ({ $error }); перенесіть застосунок у теку, куди можна писати
update-app-does-not-run = завантажений застосунок не запускається: { $error }
update-wrong-version = завантажено не Pi GPUI { $version } ({ $found })
update-cannot-write = не вдалося записати поруч із застосунком у { $folder } ({ $error })
update-could-not-replace = не вдалося замінити застосунок: { $error }
update-could-not-install = не вдалося встановити оновлення: { $error }
update-app-has-no-name = у застосунку немає імені
update-missing-key = у завантаженому застосунку немає { $key }
update-not-signed-by-developer = оновлення не підписане розробником Pi GPUI, тому його не встановлено і ця версія лишається ({ $error })
update-not-signed = Pi GPUI { $version } не має підпису, тому її не встановлено і ця версія лишається. Новий випуск отримує підпис, коли готові всі його збірки.
update-signature-not-valid = підпис Pi GPUI { $version } недійсний, тому її не встановлено і ця версія лишається
update-signature-other-version = підпис Pi GPUI { $version } належить версії { $found }, тому її не встановлено і ця версія лишається
update-signature-other-file = підпис оновлення не охоплює { $file }, тому його не встановлено і ця версія лишається
update-download-changed = завантажений файл не той, що був підписаний, тому його не встановлено і ця версія лишається

## Deleting a session file

trash-failed = не вдалося перемістити файл у Кошик
trash-failed-recycle-bin = не вдалося перемістити файл у Кошик
trash-no-tool = немає програми для роботи з кошиком (встановіть gio, kioclient або trash-cli)

## Dates and durations

# { $month } is a number from 1 to 12.
month-short = { $month ->
    [1] січ
    [2] лют
    [3] бер
    [4] квіт
    [5] трав
    [6] черв
    [7] лип
    [8] серп
    [9] вер
    [10] жовт
    [11] лист
   *[12] груд
}
# When a message was sent: "12 Nov 14:05", "12 Nov 2025 14:05" and, in the
# tooltip, "12 Nov 2025, 14:05:09".
time-this-year = { $day } { month-short } { $time }
time-other-year = { $day } { month-short } { $year } { $time }
time-full = { $day } { month-short } { $year }, { $time }
# How long ago a session was used, next to it in the sidebar: "now", "5m",
# "2h", "3d". Keep it short.
age-now = зараз
age-minutes = { $count }хв
age-hours = { $count }год
age-days = { $count }д
# How long a tool ran: "850 ms", "4.2 s", "3 m 05 s".
duration-ms = { $ms } мс
duration-s = { $seconds } с
duration-m-s = { $minutes } хв { $seconds } с
# The time left until a limit resets or the prompt cache expires.
until-under-a-minute = менше хвилини
until-minutes = { $minutes } хв
until-hours = { $hours } год { $minutes } хв
until-days = { $days } д { $hours } год
# The limits of a subscription plan.
limit-weekly = тижневий ліміт
limit-monthly = місячний ліміт
# In the bar at the bottom of the window; very little room.
status-limit-monthly = Місяць
status-limit-weekly = Тиждень
status-limit-daily = День
status-limit-hours = { $hours } год
status-usage-context = Контекст { $percent }%
# In place of the cost: the model runs on this computer.
status-usage-local = Локальна
status-usage-tooltip = Натисніть, щоб побачити подробиці
limit-daily = денний ліміт
limit-hours = ліміт на { $hours } год
limit-minutes = ліміт на { $minutes } хв

## pi setups: a pi of its own for a project

setups-not-a-list = "pi_setups" має бути списком сетапів.
setups-no-name = У сетапу { $number } в "pi_setups" немає "name", його пропущено.
setups-duplicate = Є два сетапи з назвою «{ $name }»; другий пропущено.
setups-project-twice = { $project } вказано в сетапах «{ $first }» і «{ $second }»; він працює на «{ $first }».
# pi is working in these projects, so their sessions were not restarted.
setups-reload-to-apply = Сетап pi змінився для: { $projects }. Перезавантажте сесії проєкту (⌘⇧R), коли pi закінчить, щоб вони його використовували.
# The section of Settings.
setups-title = Сетапи pi
setups-about = Сетап визначає, як pi працює для його проєктів: який pi і яка тека агента з власними акаунтами, налаштуваннями й розширеннями. Проєкт, якого немає в жодному сетапі, працює на pi за замовчуванням. Змінні й аргументи для pi задаються в settings.json.
# The pi found on the system, with its own agent folder.
setups-default = За замовчуванням
# The menu of a project in the sidebar.
setups-menu-title = На чому працює проєкт
setups-manage = Налаштувати сетапи…
setups-new = Новий сетап
# The name a new setup gets.
setups-new-name = Сетап { $number }
setups-remove = Видалити сетап
setups-field-name = Назва
setups-field-agent-dir = Тека агента
setups-field-pi = pi
# Shown in the empty pi field of a setup.
setups-field-pi-placeholder = pi, знайдений у системі
setups-projects = { $count ->
    [one] { $count } проєкт
    [few] { $count } проєкти
   *[many] { $count } проєктів
}
# A setup also sets environment variables and arguments in settings.json.
setups-extras = Змінних: { $variables }, аргументів: { $arguments }
# Above the list of model providers: whose accounts they are.
setups-providers-of = Акаунти сетапу

## Setups on other machines

# Section on the Settings page: machines that run pi for the app, reached with ssh.
remote-title = Інші машини
remote-about = pi працює на іншій машині, а застосунок підключається до неї через ssh. Коли ви закриєте застосунок або зникне зв’язок, pi там працюватиме далі. Вхід через ssh має працювати без пароля. Під час першого підключення застосунок кладе невелику допоміжну програму в ~/.pi-gpui на тій машині; щоб прибрати її, видаліть теку.
remote-new = Додати машину

# What comes after "ssh": a name from ~/.ssh/config or user@address.
remote-field-host = Адреса для ssh
remote-field-pi-placeholder = pi, знайдений на тій машині
remote-connected = Підключено до { $host }
remote-connecting = Підключення до { $host }…
remote-installing = Налаштування { $host }…
remote-retry = Підключитися знову
remote-reload = Перезавантажити pi та відкриті сесії на цій машині
remote-goes-on = pi продовжує працювати на { $host }. Його показує зелена крапка на бічній панелі, там його можна й зупинити.
remote-add-project = Додати проєкт
remote-no-projects = Проєктів ще немає
remote-folder-placeholder = Тека на тій машині
# The dialog that chooses a folder there. $name is the name of the setup.
remote-folder-title = Додати проєкт на { $name }
# In place of the version in the sidebar; very little room.
remote-no-pi = немає pi

# The panel of a machine, opened from its row in the sidebar.
machine-panel-open = Стан, сесії та оновлення цієї машини
# Under a number: how many pi processes there do this.
machine-panel-working = Працюють
machine-panel-asking = Чекають на вас
machine-panel-idle = Простоюють
machine-panel-system = Система
# Since when the machine is on; the value is one of the three times below.
machine-panel-uptime = Працює вже
# Busy cores on average over the last minute.
machine-panel-load = Навантаження
machine-panel-load-of = { $load } з { $cores } ядер
machine-panel-memory = Зайнято пам'яті
machine-panel-disk-free = Вільно на диску
# An amount of memory or disk, like "8 GB of 16 GB".
machine-panel-of = { $part } з { $total }
machine-panel-days = { $days } д { $hours } год
machine-panel-hours = { $hours } год { $minutes } хв
machine-panel-minutes = { $minutes } хв
machine-panel-check = Перевірити оновлення
machine-panel-reload = Перезавантажити pi
machine-panel-old-helper = Допоміжна програма на цій машині від старішої версії застосунку. Вона заміниться, коли ви натиснете «Перезавантажити pi» і тут нічого не працюватиме.

remote-not-a-folder = Це не тека.
remote-offline-title = Немає зв’язку з { $host }
remote-chip-offline = { $host }: немає зв’язку
remote-try-in-a-terminal = Спробуйте в терміналі
remote-setups-not-a-list = "remote_setups" має бути списком сетапів.
remote-setups-no-host = У сетапа { $number } в "remote_setups" немає "host", придатного для ssh, його пропущено.
remote-upload-failed = Не вдалося скопіювати { $file } на { $host }: { $error }
remote-upload-folder = { $file } це тека. До сесії на іншій машині можна додати лише файли.
remote-upload-too-big = { $file } завеликий. На іншу машину можна скопіювати файли до 100 МБ.

# Above the message field while the connection is lost.
remote-chat-offline = Немає зв’язку. pi працює далі на { $host }; підключаємося знову…
remote-chat-sending = Надсилання
remote-chat-cut-off = pi зупинився, поки не було з'єднання, і не встиг закінчити. Скажіть йому продовжувати.

# $reason is a sentence from below or ssh's own words.
machine-not-connected = Немає зв’язку з { $host }: { $reason }
machine-no-answer = { $host } не відповідає.
machine-lost = Зв’язок з { $host } втрачено.
machine-no-login = { $host } не дозволив увійти. ssh має працювати з ключем, без пароля.
machine-unknown-host-key = ssh ще не знає ключа { $host }. Підключіться один раз через ssh у терміналі й підтвердьте його.
machine-no-ssh = Не вдалося запустити ssh: { $error }
machine-other-version = На { $host } ще працює допоміжна програма іншої версії застосунку. Оновіть застосунок на обох комп’ютерах.
machine-unknown-system = На { $host } працює { $system }. Застосунок може запускати там pi лише на macOS і Linux (x86_64 та arm64).
machine-program-missing = У цій збірці застосунку немає допоміжної програми для { $target }.
machine-install-failed = Не вдалося запустити допоміжну програму на { $host }.
machine-pi-gone = pi зупинився, поки не було зв’язку, наприклад через перезавантаження машини. Сесію збережено; перезавантажте її, щоб продовжити.

# After "pi stopped": why.
machine-pi-taken = Цю сесію відкрито в іншому вікні або на іншому комп’ютері.
machine-wrong-project = Цей проєкт на машині, якої більше немає в жодному сетапі.
pi-not-found-there = На { $host } не знайдено pi. Встановіть його там або вкажіть шлях у налаштуваннях.

# Workbench additions
settings-mention-color = Згадки файлів
settings-mention-color-about = Колір підсвічування посилань на файли через @ у повідомленнях. Будь-який hex-колір можна задати у settings.json.
settings-mention-color-accent = Акцент
settings-mention-color-blue = Синій
settings-mention-color-green = Зелений
settings-mention-color-amber = Бурштиновий
settings-mention-color-purple = Фіолетовий
settings-mention-color-red = Червоний
chat-commands-and-skills = Команди та навички (/)
chat-menu-clone = Клонувати сесію
chat-menu-copy-last = Копіювати останню відповідь
chat-menu-export-html = Експортувати HTML
chat-menu-session-info = Інформація про сесію
chat-queue-followup = Додати в чергу
chat-shell-mode = Режим оболонки (!команда)
chat-shell-placeholder = Виконати команду оболонки в цьому проєкті…
chat-steer = Спрямувати
notify-needs-input = Очікує вашої відповіді
notify-needs-input-title = Очікує вашої відповіді: { $title }
notify-run-finished = Відповідь завершено
settings-behavior = Поведінка
settings-notify-on-complete = Сповіщення про завершення
settings-notify-on-complete-about = Надсилати системне сповіщення, коли виконання завершилося або потрібен ввід, поки вікно не в фокусі.
titlebar-session-actions = Дії із сесією
changes-ask-review = Попросити агента перевірити файл
changes-ask-review-all = Попросити агента перевірити всі зміни
changes-branch = Поточна гілка: { $branch }
changes-commit = Коміт
changes-commit-placeholder = Повідомлення коміту…
changes-commit-staged = Коміт ({ $count })
changes-commit-tooltip = Закомітити індексовані зміни
changes-committed = Зміни закомічено.
changes-committed-hash = Закомічено { $hash }.
changes-discard = Скасувати зміни
changes-discard-confirm = Скасувати незакомічені зміни у { $path }?
changes-discard-file = Скасувати зміни
changes-none-staged = Нічого не індексовано
changes-stage-all = Індексувати всі зміни
changes-stage-before-commit = Індексуйте хоча б один файл перед комітом.
changes-stage-file = Індексувати файл
changes-staged-count = Індексовано: { $count }
changes-suggest-commit = Скласти повідомлення коміту
changes-unstage-all = Зняти індексацію з усіх
changes-unstage-file = Зняти індексацію
palette-cmd-quick-open = Швидко відкрити файл…
palette-cmd-reload-sessions = Перезавантажити сесії
palette-commands-placeholder = Введіть команду, сесію або @файл…
palette-files-placeholder = Відкрити файл у проєкті (або введіть > для команд)…
palette-footer-hint = ↑↓ навігація · Enter відкрити · Esc закрити · > команди · @ файли
palette-group-app = Програма
palette-group-files = Файли
palette-group-session = Сесія
palette-group-view = Вигляд
palette-indexing-files = Індексація файлів проєкту…
palette-new-in-project = Нова сесія в { $project }
palette-no-matches = Немає збігів
palette-no-project = Спочатку відкрийте проєкт для перегляду файлів
palette-tab-commands = Команди
palette-tab-files = Файли
resources-about = Огляд лише для читання { $folder } і конфігурації .pi активного проєкту.
resources-endpoint-offline = Офлайн
resources-endpoint-online = Онлайн · { $ms } мс
resources-endpoint-online-models = Онлайн · { $ms } мс · моделей: { $count }
resources-endpoint-remote = Віддалений
resources-extensions-empty = Розширення чи пакунки не встановлено.
resources-extensions-title = Розширення та пакунки
resources-loading = Перевірка конфігурації pi…
resources-mcp-empty = У mcp.json не налаштовано серверів MCP.
resources-mcp-title = Сервери MCP
resources-models-empty = У models.json не налаштовано власних чи локальних провайдерів.
resources-models-title = Локальні та власні моделі
resources-open-agent-dir = Відкрити теку агента pi
resources-scope-global = Глобально
resources-scope-project = Проєкт
resources-skills-empty = Навичок і шаблонів запитів не знайдено.
resources-skills-title = Навички та шаблони запитів
resources-title = Розширення, навички, MCP та моделі
titlebar-command-palette = Палітра команд
chat-mode-ask = Питати
chat-mode-ask-tooltip = Режим підтвердження: запитувати дозвіл перед редагуванням і командами. Натисніть для перемикання (Авто / Питати / План).
chat-mode-auto = Авто
chat-mode-auto-tooltip = Автоматичний режим: запускати інструменти без підтвердження. Натисніть для перемикання (Авто / Питати / План).
chat-mode-plan = План
chat-mode-plan-tooltip = Режим планування: лише читання, блокує редагування та команди оболонки. Натисніть для перемикання.
checkpoint-already-matches = Файли робочої області вже відповідають цій контрольній точці.
checkpoint-checking-diff = Порівняння файлів із контрольною точкою…
checkpoint-confirm-title = Відновити файли до стану перед цим повідомленням?
checkpoint-files-will-change = Буде відновлено файлів ({ $count }): { $files }
checkpoint-restore-and-rewind = Відновити файли й перемотати чат
checkpoint-restore-failed = Не вдалося відновити контрольну точку: { $error }
checkpoint-restore-only = Відновити файли
checkpoint-restore-tooltip = Відновити файли до контрольної точки перед цим кроком
checkpoint-restored = Відновлено файлів із контрольної точки: { $count }.
mission-active-sessions = Відкриті сесії
mission-no-open-sessions = Ще немає відкритих сесій. Запустіть сесію з бічної панелі або натисніть «Нова сесія».
mission-recent-sessions = Останні сесії
mission-stat-projects = Проєктів: { $count }
mission-stat-ready = Готово: { $count }
mission-stat-running = Виконується: { $count }
mission-stat-waiting = Очікує: { $count }
mission-status-waiting = Очікує вводу
mission-subtitle = Огляд активних, очікуючих і нещодавніх агентів у всіх проєктах.
mission-title = Центр керування
panel-terminal = Термінал
terminal-clear = Очистити екран (Ctrl+L)
terminal-copy = Копіювати видимий текст термінала
terminal-exited = Оболонку завершено
terminal-exited-code = Оболонку завершено ({ $code })
terminal-restart = Перезапустити оболонку
terminal-new-tab = Нова вкладка термінала
terminal-close-tab = Закрити вкладку термінала
terminal-spawn-failed = Не вдалося запустити оболонку: { $error }
worktree-badge-tooltip = Git worktree { $branch } (основний репозиторій: { $repo }). Натисніть для дій.
worktree-commit-first = Закомітьте або скасуйте зміни в цьому worktree перед злиттям.
worktree-created = Створено ізольований worktree у гілці { $branch }.
worktree-creating = Створення ізольованого git worktree…
worktree-failed = Не вдалося створити worktree: { $error }
worktree-main-dirty = В основному репозиторії є незакомічені зміни. Закомітьте або сховайте їх перед злиттям.
worktree-merge-back = Злити гілку в основний репозиторій
worktree-merged = Злито { $branch } в основний репозиторій ({ $summary }).
worktree-merging = Злиття { $branch } в основний репозиторій…
worktree-needs-commit = Репозиторій потребує хоча б одного коміту перед створенням worktree.
worktree-new-session = Нова worktree-сесія
worktree-remove = Видалити worktree
worktree-removed = Видалено worktree { $branch }.
worktree-stop-before-remove = Зупиніть активні сесії в цьому worktree перед видаленням.
worktree-view-changes = Відкрити панель змін
status-usage-unlimited = Безлімітно
status-usage-unlimited-local = Безлімітно (локальна)
status-usage-tokens = { $tokens } ток.
limit-quota = ліміт квоти
status-limit-quota = Квота
changes-branch-none = Немає комітів гілки попереду { $base }.
changes-ci-failed = Помилок: { $count }
changes-create-pr = Створити PR
changes-create-pr-tooltip = Створити або відкрити pull request на GitHub
changes-discard-hunk = Скасувати цей фрагмент
changes-discard-hunk-confirm = Скасувати фрагмент #{ $hunk } у { $path }? Цю дію неможливо скасувати.
changes-fix-ci = Виправити CI
changes-fix-ci-tooltip = Попросити активного агента виправити провалені перевірки CI
changes-open-in-editor = Відкрити у зовнішньому редакторі
changes-pr-checking = Перевірка PR…
changes-pr-created = Pull request створено
changes-publish-branch = Опублікувати
changes-publish-branch-tooltip = Надіслати { $branch } і налаштувати відстеження
changes-push = Надіслати
changes-push-ahead-behind = Надіслати гілку (попереду { $ahead }, позаду { $behind })
changes-push-tooltip = Надіслати коміти до віддаленого репозиторію
changes-pushed-branch = Надіслано: { $branch }
changes-scope-branch = Гілка
changes-scope-branch-tooltip = Показати всі коміти гілки відносно { $base }
changes-scope-working = Робоча
changes-scope-working-tooltip = Показати незафіксовані зміни
changes-stage-hunk = Індексувати фрагмент
changes-unstage-hunk = Прибрати фрагмент з індексу
changes-view-split = Поруч
changes-view-split-tooltip = Порівняння пліч-о-пліч
changes-view-unified = Єдиний
changes-view-unified-tooltip = Єдиний diff
