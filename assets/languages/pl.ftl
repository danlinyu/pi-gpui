# Pi GPUI in Polish. The source of every text is en.ftl next to this file;
# a text that is missing here is shown in English.
#
# Keep the ids and the { $names } as they are. Shortcuts are written the macOS
# way (⌘⇧R); on Linux and Windows the app shows them as Ctrl+Shift+R.

# The name of this language, in the language itself.
language-name = Polski

## The menu bar

menu-about = Informacje o Pi GPUI
menu-check-for-updates = Sprawdź uaktualnienia…
menu-settings = Ustawienia…
menu-services = Usługi
menu-hide = Ukryj Pi GPUI
menu-hide-others = Ukryj pozostałe
menu-show-all = Pokaż wszystkie
menu-quit = Zakończ Pi GPUI
menu-file = Plik
menu-new-session = Nowa sesja
menu-close-session = Zamknij sesję
menu-reload-sessions = Przeładuj sesje projektu
menu-reload-all-sessions = Przeładuj wszystkie sesje
menu-add-project = Dodaj projekt…
menu-search-sessions = Szukaj w sesjach…
menu-edit = Edycja
menu-undo = Cofnij
menu-redo = Ponów
menu-cut = Wytnij
menu-copy = Kopiuj
menu-paste = Wklej
menu-select-all = Zaznacz wszystko
menu-find = Znajdź…
menu-find-next = Znajdź następne
menu-find-previous = Znajdź poprzednie
menu-view = Widok
menu-left-panel = Lewy panel
menu-right-panel = Prawy panel
menu-files = Pliki
menu-changes = Zmiany
menu-session-tree = Drzewo sesji
menu-change-model = Zmień model
menu-toggle-details = Rozwiń lub zwiń szczegóły kroków
menu-bigger-text = Większy tekst
menu-smaller-text = Mniejszy tekst
menu-default-text-size = Domyślny rozmiar tekstu
menu-enter-full-screen = Włącz pełny ekran
menu-window = Okno
menu-minimize = Zminimalizuj
menu-zoom = Powiększ

## The title bar

titlebar-working = Pracuje
titlebar-ready = Gotowe
titlebar-stopped = Zatrzymano
titlebar-settings = Ustawienia
titlebar-search = Szukaj
titlebar-session-tree = Drzewo sesji
titlebar-collapse-step-details = Zwiń szczegóły kroków
titlebar-expand-step-details = Rozwiń szczegóły kroków
titlebar-settings-and-more = Ustawienia i więcej
titlebar-left-panel = Lewy panel
titlebar-right-panel = Prawy panel
titlebar-downloading = Pobieranie { $version }
titlebar-restart-to-update = Uruchom ponownie i uaktualnij
titlebar-downloaded = Pobrano Pi GPUI { $version }
titlebar-dismiss = Ukryj
titlebar-minimize = Zminimalizuj
titlebar-restore = Przywróć
titlebar-maximize = Zmaksymalizuj
titlebar-close = Zamknij

## The side panels

panel-projects = Projekty
panel-files = Pliki
panel-changes = Zmiany

## Tabs and the sidebar

hub-empty-no-projects = Dodaj folder projektu, aby zacząć
hub-empty-no-session = Wybierz sesję po lewej albo zacznij nową
hub-add-project = Dodaj projekt
hub-new-session = Nowa sesja
hub-close-question = Zamknąć „{ $title }”?
hub-close-about = pi nadal pracuje w tej sesji. Zamknięcie zatrzyma pracę. Sama sesja zostanie zachowana.
hub-close = Zamknij
hub-stop-pi = Zatrzymaj pi
hub-stop-question = Zatrzymać pi w „{ $title }”?
hub-stop = Zatrzymaj
hub-cancel = Anuluj
hub-projects-not-saved = Nie udało się zapisać listy projektów: { $error }
hub-close-all-sessions = Zamknij wszystkie sesje
hub-settings = Ustawienia
hub-close-settings = Zamknij ustawienia
hub-close-session = Zamknij sesję
hub-close-file = Zamknij plik
hub-search-sessions = Szukaj w sesjach
# The menu of a side panel.
hub-move-to-the-left = Przenieś na lewo
hub-move-to-the-right = Przenieś na prawo
hub-hide-panel = Ukryj panel
hub-check-for-updates = Sprawdź uaktualnienia
hub-about = Informacje o Pi GPUI
hub-quit = Zakończ
hub-reload-project = Przeładuj sesje tego projektu
hub-remove-while-running = Trwa praca: najpierw ją zatrzymaj
hub-remove-project = Usuń z listy
hub-hide-hidden-sessions = Schowaj ukryte sesje
hub-no-sessions-yet = Nie ma jeszcze sesji
hub-loading-sessions = Wczytywanie sesji…
# The "…" button on a session of the sidebar.
hub-more = Więcej
# The eye button on a session of the sidebar.
hub-show-hidden-toggle = Pokaż
hub-hide-toggle = Ukryj
hub-move-to-trash = Przenieś do Kosza
hub-rename = Zmień nazwę
hub-show-session = Pokaż sesję
hub-hide-session = Ukryj sesję
hub-delete-menu = Usuń…
hub-session-name = Nazwa sesji
hub-pi-not-ready = pi nie jest jeszcze gotowy, spróbuj za chwilę.
# { $holder } is the name of another program, or the text of hub-another-app.
hub-rename-open-elsewhere = Ta sesja jest otwarta w: { $holder }. Zmień jej nazwę tam albo najpierw ją zamknij.
hub-could-not-rename = Nie udało się zmienić nazwy sesji: { $error }
hub-close-all-about = Zamknięcie zatrzyma pracę. Same sesje zostaną zachowane.
hub-close-all = Zamknij wszystkie
hub-delete-question = Usunąć „{ $title }”?
hub-delete-about = Plik sesji trafi do Kosza, więc da się go stamtąd przywrócić.
hub-delete-confirm = Usuń
hub-delete-open-elsewhere = Ta sesja jest otwarta w: { $holder }. Najpierw zamknij ją tam.
hub-could-not-delete = Nie udało się usunąć sesji: { $error }
hub-hidden-sessions = { $count ->
    [one] { $count } ukryta sesja
    [few] { $count } ukryte sesje
   *[many] { $count } ukrytych sesji
}
hub-close-all-question = { $count ->
    [one] pi pracuje w { $count } sesji. Mimo to zamknąć wszystkie?
   *[other] pi pracuje w { $count } sesjach. Mimo to zamknąć wszystkie?
}

## Notices and questions of the window

hub-up-to-date = Pi GPUI { $version } to najnowsza wersja.
hub-update-ready = Pi GPUI { $version } czeka: kliknij „Uruchom ponownie i uaktualnij” na pasku tytułu.
hub-update-available = Dostępna jest wersja Pi GPUI { $version }: kliknij ją na dole lewego panelu, aby zobaczyć zmiany i ją pobrać.
hub-update-failed = Uaktualnienie nie powiodło się: { $error }
hub-updated = Uaktualniono do Pi GPUI { $version } (z { $previous }).
hub-restart-question = pi nadal pracuje. Mimo to uruchomić ponownie?
hub-restart-about = Praca zostanie zatrzymana, same sesje są zapisane.
hub-restart = Uruchom ponownie
hub-reload = Przeładuj
hub-plugin-needs-session = Najpierw otwórz sesję: wtyczka nie ma gdzie wstawić tekstu.
# A pi-gpui:// link that points to a folder that is gone.
hub-link-no-project = Nie można otworzyć { $url }: nie ma takiego folderu projektu.
# The button of the folder picker.
hub-add = Dodaj
hub-picker-failed = Nie udało się otworzyć wyboru folderu: { $error }
hub-project-still-running = W „{ $project }” nadal trwa praca. Zatrzymaj ją, zanim usuniesz projekt.
hub-add-a-project-first = Najpierw dodaj projekt.
hub-another-app = inna aplikacja
hub-open-elsewhere = Ta sesja jest otwarta w: { $holder }. Najpierw zamknij ją tam: pi nie chroni pliku sesji przed zapisem z dwóch miejsc.
hub-pi-being-checked = pi jest jeszcze sprawdzany, spróbuj za chwilę.
hub-pi-not-ready-steps = pi nie jest gotowy: kroki są w głównej części okna.
hub-reload-question = { $count ->
    [one] pi pracuje w { $count } sesji. Mimo to przeładować?
   *[other] pi pracuje w { $count } sesjach. Mimo to przeładować?
}
hub-reloaded = { $count ->
    [one] Przeładowano { $count } sesję.
    [few] Przeładowano { $count } sesje.
   *[many] Przeładowano { $count } sesji.
}

## When pi is missing, too old or too new

setup-checking-pi = Sprawdzanie pi…
# The chip at the bottom of the sidebar.
setup-chip-not-installed = pi nie jest zainstalowany
setup-chip-did-not-start = pi się nie uruchomił
setup-chip-update-needed = pi { $version } · wymaga uaktualnienia
setup-chip-not-supported = pi { $version } · jeszcze nieobsługiwany
setup-install-title = Zainstaluj pi, aby zacząć
setup-install-about = Pi GPUI to okno dla agenta programistycznego pi. Zainstaluj pi raz: modele, rozszerzenia i sesje są wspólne z terminalem.
setup-update-title = Uaktualnij pi
setup-update-about = Zainstalowany jest pi { $version }. Aplikacja wymaga pi { $needed } lub nowszego.
setup-newer-title = pi { $major }.{ $minor } jest nowszy niż ta aplikacja
setup-newer-about = Ta wersja Pi GPUI obsługuje pi { $major }.x. Nowsza wersja aplikacji może obsługiwać pi { $installed }.
setup-failed-title = Nie udało się uruchomić pi
setup-failed-about = Znaleziono pi, ale `pi --version` nie odpowiedział.
setup-copy = Kopiuj
setup-check-again = Sprawdź ponownie
setup-checks-on-return = Sprawdzi też ponownie, gdy wrócisz do aplikacji
# Above a command to copy.
setup-installer = Instalator
setup-npm = Albo przez npm (Node.js 22.19+)
setup-pi-documentation = Dokumentacja pi
setup-unusual-place = Zainstalowany w nietypowym miejscu? Ustaw jego ścieżkę w PI_EXECUTABLE i otwórz aplikację ponownie.
setup-run-in-a-terminal = Uruchom w terminalu
setup-update-with-npm = Instalowany przez npm? Wtedy powtórz polecenie npm install.
setup-found = Znaleziono { $program }
setup-check-for-updates = Sprawdź uaktualnienia
setup-check-pi-again = Sprawdź pi ponownie
setup-found-version = Znaleziono pi { $version } w { $program }
setup-error = Błąd
setup-needs-node = pi wymaga Node.js 22.19 lub nowszego w tym samym PATH.

## Chat

chat-message-placeholder = Wiadomość do pi…
# The name of a pasted picture in the message field.
attachment-image = Obraz { $number }
chat-link-checking = Sprawdzanie { $session }
chat-link-open = Otwórz { $session }
chat-link-project-missing = projektu { $project } nie ma w panelu bocznym
chat-link-add-project = Ta sesja należy do { $folder }. Dodaj ten projekt do panelu bocznego, aby otworzyć ją tutaj.
chat-link-current = To sesja, w której jesteś
chat-new-session = Nowa sesja
chat-could-not-start = Nie udało się uruchomić { $program }: { $error }
chat-pi-is-not-connected = pi nie jest połączony
chat-unrecognized-line-from-pi = Nierozpoznany wiersz od pi: { $line }
chat-run-stopped = Zatrzymano pracę.
chat-retry = Ponowienie { $attempt }/{ $attempts }: { $error }
chat-retries-did-not-help = Ponowienia nie pomogły
chat-compaction-failed = Kompresja nie powiodła się
chat-extension-error = Błąd rozszerzenia { $extension }: { $error }
chat-unknown-error = nieznany błąd
chat-go-back-not-in-tree = Nie można tam przejść: tej wiadomości nie ma w drzewie sesji pi.
# What /session prints. { $context } is one of the two lines after this one.
chat-info =
    Sesja: { $file }
    Wiadomości: { $from_you } od ciebie, odpowiedzi: { $answers }, wywołania narzędzi: { $tool_calls }.
    Tokeny: { $input } wejście, { $output } wyjście, { $cache_read } z pamięci podręcznej.
    Koszt: ${ $cost }.
    { $context }
chat-info-not-saved = jeszcze niezapisana
chat-info-context = Kontekst: { $tokens } z { $window } ({ $percent }%).
chat-info-context-unknown = Kontekst: nieznany do następnej odpowiedzi.
chat-copied-the-last-answer = Skopiowano ostatnią odpowiedź.
chat-nothing-to-copy = Nie ma jeszcze odpowiedzi do skopiowania.
chat-exported-to = Wyeksportowano do { $path }
chat-wait-to-clone = Poczekaj, aż pi będzie bezczynny, i wtedy klonuj.
chat-name-usage = Użycie: /name <nowa nazwa sesji>
chat-wait-to-compact = Poczekaj, aż pi skończy, i wtedy kompresuj.
chat-wait-to-move = Poczekaj, aż pi będzie bezczynny, i wtedy przechodź po drzewie.
chat-move-needs-extension = Przechodzenie po drzewie wymaga rozszerzenia pi z aplikacji, a nie udało się go zapisać w folderze danych aplikacji.
chat-fork-not-a-point = Nie udało się utworzyć forka: pi nie podaje tej wiadomości jako punktu forka.
chat-fork-cancelled = Rozszerzenie anulowało fork.
chat-search-models = Szukaj modeli…
chat-unknown-status = nieznany status
chat-pi-exited = pi zakończył działanie ({ $status }).
chat-status-forking = Tworzenie forka…
chat-status-moving = Przechodzenie po drzewie sesji…
chat-status-compacting = Kompresowanie kontekstu…
chat-status-loading = Wczytywanie historii…
chat-status-sending = Wysyłanie…
chat-status-waiting = Czekam na twoją odpowiedź…
chat-status-running = Działa { $tool }…
chat-status-writing = Pisze…
chat-status-thinking = Myśli…
chat-status-working = Pracuje…
chat-model = Model
chat-restart-pi = Uruchom pi ponownie
chat-steering-message = Wiadomość korygująca
chat-live-log = Log na żywo
chat-full-log = Pełny log
chat-summary-branch = Podsumowanie opuszczonej gałęzi
chat-summary-compacted = Skompresowano kontekst
chat-summary-stopped = Zatrzymano kompresję
chat-summary-failed = Kompresja nie powiodła się: { $reason }
chat-summary-tokens = { $before } → { $after } tokenów
chat-summary-from-tokens = z { $before } tokenów
chat-fork-from-this-message = Fork od tej wiadomości
chat-fork-after-this-turn = Fork po tej turze
chat-go-back-to-message = Wróć i edytuj tę wiadomość
chat-go-back-to-this-answer = Wróć do tej odpowiedzi
chat-loading-models = Wczytywanie modeli…
chat-no-models-match = Brak pasujących modeli
chat-thinking-level = Myślenie
chat-change-model = Zmień model
chat-to-stop = zatrzymaj
# Next to the keys, like "to stop": the message waits until pi is done.
chat-to-queue = do kolejki
chat-steer-the-run = Skoryguj pracę
chat-queued-header = W kolejce ({ $count })
# After a run was stopped or failed: nothing is sent by itself until then.
chat-queue-held = W kolejce ({ $count }), zostaną wysłane po następnej wiadomości
chat-queue-steer-now = Skieruj teraz
chat-queue-send-now = Wyślij teraz
chat-queue-edit = Edytuj wiadomość w kolejce
chat-queue-remove = Usuń z kolejki
chat-send = Wyślij
chat-bash-already-running = Polecenie powłoki już działa. Najpierw naciśnij Esc, aby je zatrzymać.
chat-bash-cancelled = Polecenie anulowane.
chat-bash-exit-code = Zakończono z kodem { $code }
chat-run-shell-command = Uruchom polecenie powłoki
chat-shell-input = Polecenie powłoki, pi zobaczy wynik
chat-shell-input-private = Polecenie powłoki, pi go nie zobaczy
chat-stop = Zatrzymaj
chat-compact-context = Skompresuj kontekst
chat-attach-files = Załącz pliki lub foldery
chat-attach-prompt = Załącz
chat-loading-session-history = Wczytywanie historii sesji…
chat-ready = Gotowe
# $key is the key that sends, like "Enter" or "⌘↩".
chat-empty-hint = Opisz zadanie poniżej. { $key } wyśle je do pi.
chat-provider-error = Błąd dostawcy
chat-response-interrupted = Odpowiedź przerwana.
chat-hide-output = Ukryj wynik
chat-show-output = Pokaż wynik
chat-hide-details = Ukryj szczegóły
chat-show-details = Pokaż szczegóły
chat-show-in-full = Pokaż w całości
chat-hide-summary = Ukryj podsumowanie
chat-show-summary = Pokaż podsumowanie
chat-hide-thought = Ukryj myśl
chat-show-thought = Pokaż myśl
chat-open-file = Otwórz plik
# Under the first lines of a tool's output.
chat-more-lines = { $count ->
    [one] … jeszcze { $count } wiersz
    [few] … jeszcze { $count } wiersze
   *[many] … jeszcze { $count } wierszy
}
# Above the last lines of a tool's output.
chat-earlier-lines = { $count ->
    [one] … { $count } wcześniejszy wiersz
    [few] … { $count } wcześniejsze wiersze
   *[many] … { $count } wcześniejszych wierszy
}
# How fast an answer was written: "48 tok/s", "1.2k tokens in 25.7 s".
chat-speed-rate = { $rate } tok./s
chat-speed-detail = { $tokens } tokenów w { $seconds } s
chat-copy-code = Kopiuj kod
chat-copy-as-markdown = Kopiuj jako Markdown
chat-copy-message = Kopiuj wiadomość
# Inside "Retry 2/3: …" when pi gives no reason.
chat-provider-error-short = błąd dostawcy

## Chat: the command menu, the session tree and the context ring

chat-select = Wybierz
chat-complete = Uzupełnij
chat-run = Uruchom
chat-add-the-skill = Dodaj skill
chat-add-the-file = Dodaj plik
chat-loading-files = Wczytywanie plików…
chat-close = Zamknij
chat-loading-the-session-tree = Wczytywanie drzewa sesji…
chat-tree-empty = Na razie pusto: najpierw wyślij wiadomość.
chat-your-message = Twoja wiadomość
chat-answer = Odpowiedź
chat-compaction-summary = Podsumowanie kompresji
chat-branch-summary = Podsumowanie gałęzi
chat-session-tree = Drzewo sesji
# Under the title: "12 entries, 2 branch points".
chat-tree-summary = { $entries ->
    [one] { $entries } wpis
    [few] { $entries } wpisy
   *[many] { $entries } wpisów
}, { $branches ->
    [0] bez rozgałęzień
    [one] { $branches } punkt rozgałęzienia
    [few] { $branches } punkty rozgałęzienia
   *[many] { $branches } punktów rozgałęzienia
}
chat-move = Ruch
chat-branches = Gałęzie
chat-go-here = Przejdź tutaj
chat-go-here-summarize = Przejdź tutaj i podsumuj opuszczaną gałąź
chat-fork-into-a-new-session = Fork do nowej sesji
chat-context-compacted = Skompresowano kontekst
chat-branch-summary-of = Podsumowanie gałęzi: { $text }
# Who wrote an entry of the tree.
chat-tree-you = Ty
# A mark on the entry of the tree the session is at.
chat-tree-current = bieżąca
chat-context-used = Kontekst zajęty w { $percent }%
chat-context-usage = Użycie kontekstu
chat-context-used-of = Zajęte { $percent }% · { $tokens } / { $window } tokenów
chat-context-known-later = Znane po następnej odpowiedzi · { $window } tokenów
chat-unknown-for-this-model = Nieznane dla tego modelu
chat-compacts-automatically-at = Automatyczna kompresja przy { $percent }%
chat-automatic-compaction-is-off = Automatyczna kompresja jest wyłączona
chat-context-window = Okno kontekstu
chat-last-turn = Ostatnia tura
chat-cache-share = { $percent }% z pamięci podręcznej
chat-expires-in = Wygasa za
# Instead of the time left, in "Expires in".
chat-cache-expired = wygasła
chat-prompt-cache = Pamięć podręczna promptu
chat-plan-limits = Limity planu
# { $time } is one of the "until" texts below: "3 hr 25 min".
chat-resets-in = do resetu: { $time }
# { $limit } is one of the "limit" texts below: "weekly limit".
chat-limit-used = { $percent }%, { $limit }
chat-last-answer = Ostatnia odpowiedź
chat-speed = Szybkość
chat-written = Napisano
chat-this-session = Ta sesja
chat-input-output = Wejście / wyjście
chat-cache-read-write = Pamięć podręczna: odczyt / zapis
chat-cost = Koszt
chat-subscription = Subskrypcja

## Chat: the commands after "/"

# Where a command of the menu comes from, shown next to it.
slash-source-app = aplikacja
slash-source-extension = rozszerzenie
slash-source-prompt = prompt
slash-source-skill = skill
# What a command takes after its name: square brackets when it also runs
# without it.
slash-arguments-instructions = [instrukcje]
slash-arguments-provider = [dostawca]
slash-arguments-name = <nazwa>
slash-compact = Streść wcześniejszą historię, aby zwolnić kontekst
slash-tree = Przejrzyj drzewo sesji i przejdź do innego punktu
slash-fork = Fork od jednej z twoich wiadomości (otwiera drzewo)
slash-clone = Skopiuj tę sesję do nowej
slash-model = Zmień model
slash-login = Zaloguj pi u dostawcy modeli
slash-logout = Wyloguj pi u dostawcy modeli
slash-new = Zacznij nową sesję
slash-name = Zmień nazwę tej sesji
slash-session = Pokaż informacje o sesji, użycie i koszt
slash-copy = Skopiuj ostatnią odpowiedź
slash-export = Wyeksportuj sesję do HTML

## Chat: a question from pi or a plugin

# In the message field while a question waits for typed text.
dialog-answer-placeholder = Wpisz odpowiedź. Enter ją wysyła, Esc anuluje.
dialog-yes = Tak
dialog-no = Nie
dialog-answer-below = Odpowiedz w polu wiadomości poniżej
dialog-empty-answer = (pusta odpowiedź)
dialog-cancelled = Anulowano
dialog-closed = Odpowiedź nie jest już oczekiwana
# What the keys under a question do: "↑↓ choose", "Enter answer", "Esc cancel".
dialog-key-choose = wybór
dialog-key-answer = odpowiedź
dialog-key-send = wyślij
dialog-key-cancel = anuluj
dialog-or-type = albo wpisz poniżej numer lub własną odpowiedź
dialog-pi-is-asking = pi pyta
dialog-pi-asked = pi zapytał

## Chat: the full output of a command

log-lines = { $count ->
    [one] { $count } wiersz
    [few] { $count } wiersze
   *[many] { $count } wierszy
}
log-loading = Wczytywanie pełnego logu…
log-file-gone = Pełnego logu już nie ma ({ $error }); to jest to, co przekazał pi.
log-showing-the-end = Pokazano ostatnie 16 MB; w pliku logu jest jeszcze { $megabytes } MB.
log-live = Na żywo: najnowszy wynik (pi wysyła do 2000 wierszy lub 50 KB). Pełny log otworzy się tutaj, gdy polecenie się zakończy.
log-cut-and-gone = pi przyciął ten wynik, a pliku z pełnym logiem już nie ma.
log-no-output-yet = Jeszcze brak wyniku…
log-no-output = Brak wyniku.
log-copy-the-log = Kopiuj log
log-call = Wywołanie
log-output = Wynik
log-copy-the-call = Kopiuj wywołanie
log-open-in-editor = Otwórz w edytorze
log-close = Zamknij

## Chat: links to other sessions in a tool call

# A short reason next to a link that cannot be opened, then the long one for
# its tooltip.
link-file-not-found = nie znaleziono pliku
link-file-not-found-long = { $file } nie istnieje.
link-unreadable = nie da się odczytać
link-unreadable-long = Nie udało się odczytać { $file }: { $error }.
link-not-a-session = to nie sesja pi
link-not-a-session-long = { $file } nie jest plikiem sesji pi.

## Plugins

plugin-show = Pokaż
plugin-hide = Ukryj
plugin-cancel = Anuluj
# What the keys under a plugin's question do: "Enter submit", "Esc cancel".
plugin-key-submit = wyślij
plugin-key-next = dalej
plugin-key-cancel = anuluj
plugin-key-move = ruch
plugin-key-toggle = przełącz
plugin-key-pick = wybierz
# Under a field for a secret such as an API key.
plugin-secret-note = Trafia do wtyczki, nie do modelu ani do czatu
plugin-next = Dalej
plugin-back = Wstecz
# On a view a plugin draws in a tool call, such as a game.
plugin-playing-elsewhere = Działa w nowszej wiadomości
plugin-release-keyboard = Esc zwalnia klawiaturę
plugin-click-to-play = Kliknij, aby uruchomić
plugin-starting = Uruchamianie { $title }…
plugin-type-your-answer = Wpisz odpowiedź
plugin-other = Inne
plugin-already-loaded = Wtyczka { $id } jest już wczytana; pominięto kopię w { $folder }.
plugin-not-loaded = Nie wczytano wtyczek: { $errors }
plugin-input = Dane
plugin-secret-placeholder = Wklej lub wpisz wartość
plugin-submit = Wyślij
plugin-unavailable = Wtyczka „{ $name }” jest niedostępna: { $error }
plugin-no-messages = Wtyczka „{ $name }” nie przyjmuje wiadomości: { $error }
plugin-could-not-start = Nie udało się uruchomić wtyczki „{ $name }”: { $error }
plugin-stopped = Wtyczka „{ $name }” zakończyła działanie z błędem. { $details }

## Search in sessions

search-placeholder = Szukaj w sesjach…
search-match-case = Uwzględniaj wielkość liter
search-match-whole-words = Całe wyrazy
search-use-regular-expression = Wyrażenie regularne
search-invalid-regular-expression = Błędne wyrażenie regularne: { $error }
search-about = Szuka w twoich wiadomościach i odpowiedziach pi, w sesjach wszystkich projektów z panelu bocznego. Wyniki narzędzi nie są przeszukiwane.
search-no-matches = Brak wyników
# { $matches } and { $sessions } are numbers that pick the form; { $shown } is
# { $matches } written for reading: "1,204".
search-found = { $matches ->
    [one] { $shown } wynik
    [few] { $shown } wyniki
   *[many] { $shown } wyników
} w { $sessions ->
    [one] { $sessions } sesji
   *[other] { $sessions } sesjach
}
# { $found } is the text above.
search-found-truncated = { $found }. Zatrzymano na { $limit }: zawęź wyszukiwanie, aby zobaczyć resztę
search-matches = { $matches ->
    [one] { $shown } wynik
    [few] { $shown } wyniki
   *[many] { $shown } wyników
}
search-searching = Szukam
search-more-lines = W tej sesji pasuje więcej wierszy; otwórz ją, aby je zobaczyć.
# The title of the search.
search-title = Szukaj w sesjach
search-close-search = Zamknij wyszukiwanie
search-regex-too-big = wyrażenie regularne jest za duże
search-untitled-session = Sesja bez nazwy

## Find in the session (⌘F): a bar over the messages

find-placeholder = Znajdź w tej sesji…
find-no-matches = Brak wyników
find-previous = Poprzednie wystąpienie
find-next = Następne wystąpienie
find-close = Zamknij

## The Changes panel

changes-modified = Zmieniony
changes-added = Dodany
changes-deleted = Usunięty
changes-renamed = Zmieniona nazwa
changes-untracked = Nieśledzony
changes-renamed-from = Zmieniona nazwa z { $path }
# Above the list: "3 files  +12 −4".
changes-files = { $count ->
    [one] { $count } plik
    [few] { $count } pliki
   *[many] { $count } plików
}
changes-more-lines = { $count ->
    [one] nie pokazano jeszcze { $count } wiersza
   *[other] nie pokazano jeszcze { $count } wierszy
}
changes-binary-file = Plik binarny
changes-no-text-changes = Brak zmian w tekście
changes-no-session = Otwórz sesję, aby zobaczyć zmiany w jej projekcie.
changes-reading-git-diff = Odczytywanie git diff…
changes-not-a-repository = Ten projekt nie jest repozytorium git.
changes-git-diff-failed = git diff nie powiódł się: { $error }
changes-none = Brak zmian względem HEAD.
changes-title = Drzewo robocze względem HEAD
changes-refresh = Odśwież
changes-unified = Zintegrowany
changes-split = Podzielony
changes-split-needs-room = Panel jest za wąski na dwie kolumny
changes-could-not-run-git = nie udało się uruchomić git: { $error }
changes-git-exited-with = git zakończył działanie: { $status }
changes-review-add-comment = Dodaj komentarz recenzji do tej linii
changes-review-clear = Wyczyść wszystkie komentarze
changes-review-comment-placeholder = Napisz komentarz recenzji dla agenta…
changes-review-count =
    { $count ->
        [one] { $count } komentarz
        [few] { $count } komentarze
       *[many] { $count } komentarzy
    }
changes-review-delete = Usuń komentarz
changes-review-edit = Edytuj komentarz
changes-review-save = Zapisz
changes-review-send = Wyślij do agenta

## The Files panel

files-reveal-in-finder = Pokaż w Finderze
files-show-in-file-manager = Pokaż w menedżerze plików
files-no-session = Otwórz sesję, aby zobaczyć pliki jej projektu.
files-could-not-read = Nie udało się odczytać folderu: { $error }
files-empty = Ten folder jest pusty.
files-refresh = Odśwież
files-open-in-editor = Otwórz w edytorze
files-add-to-message = Dodaj do wiadomości
files-copy-relative-path = Kopiuj ścieżkę względną

## The file viewer

file-loading = Ładowanie…
file-empty = Ten plik jest pusty.
file-binary = Plik binarny, nie jest tu wyświetlany.
file-too-large = Ten plik jest większy niż { $megabytes } MB i za duży, by go tu wyświetlić.
file-read-failed = Nie udało się odczytać pliku: { $error }
file-image-failed = Nie udało się wyświetlić obrazu: { $error }
file-image-too-large = Ten obraz jest za duży, by go tu wyświetlić.
file-preview = Podgląd
file-source = Źródło
file-wrap = Zawijanie
file-wrap-hint-on = Długie linie są zawijane
file-wrap-hint-off = Długie linie przewijają się w poziomie
file-edit = Edytuj
file-edit-hint = Edytuj ten plik
file-edit-too-large = Plików większych niż 100 KB nie można tu edytować
file-edit-not-utf8 = Można tu edytować tylko tekst UTF-8
file-edit-done = Gotowe
file-save = Zapisz
file-save-hint = Zapisz plik
file-save-failed = Nie udało się zapisać: { $error }
file-unsaved = Niezapisane zmiany
file-disk-changed = Plik zmienił się na dysku, odkąd zaczęto go edytować.
file-disk-gone = Plik został usunięty z dysku. Twój tekst nadal tu jest.
file-disk-load = Wczytaj plik
file-disk-overwrite = Nadpisz
file-close-dirty-question = Zapisać zmiany w { $name }?
file-close-dirty-about = Bez zapisania zostaną utracone.
file-close-discard = Nie zapisuj
file-changes-count = ±{ $count }
file-changes-count-hint = Przejdź do następnej zmiany od HEAD
file-find-placeholder = Znajdź w tym pliku…
file-find-count = { $current } z { $total }
file-find-count-more = { $current } z { $total }+
# { $count } is a number that picks the form; { $shown } is { $count }
# written for reading: "1,204".
file-status-lines = { $count ->
    [one] { $shown } wiersz
    [few] { $shown } wiersze
   *[many] { $shown } wierszy
}
file-status-chars = { $count ->
    [one] { $shown } znak
    [few] { $shown } znaki
   *[many] { $shown } znaków
}
file-status-eol-mixed = mieszane końce wierszy
# The size of the file in the footer of a file tab. { $size } is the number
# in that unit: "512", "1.5".
file-status-bytes = { $size } B
file-status-kilobytes = { $size } KB
file-status-megabytes = { $size } MB
file-status-gigabytes = { $size } GB

## Settings

settings-no-such-theme = W folderze motywów nie ma motywu „{ $name }”; używany jest wygląd systemu.
settings-could-not-save = nie udało się zapisać: { $error }
settings-not-an-object = plik musi zawierać jeden obiekt JSON
settings-theme-file-empty = w "themes" nie ma motywów
settings-theme-needs-background = wymaga koloru "background" (lub "style": {"{"}"editor.background"{"}"})
# A value typed into a setting of a plugin. { $setting } is its title.
settings-does-not-fit = „{ $text }” nie pasuje do ustawienia „{ $setting }”.
settings-theme-not-loaded = Nie wczytano motywu: { $error }
settings-width-standard = Standardowa
settings-width-wide = Szeroka
settings-width-full = Pełna
settings-new-theme = Nowy motyw
settings-could-not-create-a-theme = Nie udało się utworzyć motywu: { $error }
settings-open-the-themes-folder = Otwórz folder motywów
# The buttons around a text size.
settings-smaller = Mniejszy
settings-larger = Większy
settings-title = Ustawienia
settings-about = Zapisane w { $file }. Źródłem prawdy jest plik: edytuj go ręcznie albo zleć to agentowi, a aplikacja zastosuje zmiany po zapisaniu.
settings-open-settings-json = Otwórz settings.json
settings-file-unreadable = Nie udało się odczytać settings.json, obowiązują poprzednie ustawienia: { $error }
settings-model-providers = Dostawcy modeli
settings-language = Język
settings-language-about = Język interfejsu. „Systemowy” podąża za językami urządzenia. To, co piszą pi i model, zostaje bez zmian.
# The first choice of the language: follow the system.
settings-language-system = Systemowy
settings-your-languages = Własne języki
settings-your-languages-about = Pliki Fluent w { $folder }. Plik nazwany kodem nowego języka, na przykład de.ftl, dodaje go; plik nazwany kodem języka z listy powyżej zmienia jego teksty. Zmiany działają po zapisaniu.
settings-new-language = Nowy język
settings-could-not-create-a-language = Nie udało się utworzyć pliku języka: { $error }
settings-open-the-languages-folder = Otwórz folder języków
settings-appearance = Wygląd
settings-theme-palette = Paleta motywu
settings-theme-palette-about = Wbudowane kolory interfejsu i kodu.
settings-theme-mode = Tryb motywu
settings-mode-system = Systemowy
settings-mode-light = Jasny
settings-mode-dark = Ciemny
settings-theme-mode-about = „Systemowy” podąża za jasnym lub ciemnym wyglądem urządzenia.
settings-your-themes = Własne motywy
settings-your-themes-about = Pliki JSON w { $folder }. Wystarczy sześć kolorów; motywy Zed też działają. Zmiany działają po zapisaniu.
settings-chat-width = Szerokość czatu
settings-chat-width-about = Wiadomości i pole wiadomości mają najwyżej { $width } px szerokości. Inną szerokość można ustawić w settings.json.
settings-chat-width-full-about = Wiadomości i pole wiadomości zajmują całą szerokość okna.
settings-scrollbar = Paski przewijania
settings-scrollbar-about = „Jak w systemie” podąża za urządzeniem: na macOS za ustawieniem „Pokazuj paski przewijania”, na Windows i Linuksie są widoczne zawsze.
settings-scrollbar-system = Jak w systemie
settings-scrollbar-always = Zawsze
settings-scrollbar-never = Nigdy
settings-file-tabs = Karty plików
settings-file-tabs-about = Gdzie otwierają się pliki z panelu plików.
settings-file-tabs-tabs = Karty
settings-file-tabs-pane = Panel boczny
settings-send-key = Wysyłanie wiadomości
settings-send-key-about = „Jak w pi” używa klawiszy z keybindings.json w folderze pi. Przy skrócie sam Enter zaczyna nowy wiersz.
settings-send-key-pi = Jak w pi
settings-status-bar = Pasek stanu
settings-status-bar-about = Pasek na dole okna: model, jego kontekst i limity abonamentu.
settings-status-bar-show = Pokaż
settings-status-bar-hide = Ukryj
settings-fonts = Czcionki
settings-interface-font = Czcionka interfejsu
settings-interface-font-about = Krój czcionki całego interfejsu. ".SystemUIFont" to czcionka systemowa.
settings-interface-size = Rozmiar interfejsu
settings-interface-size-about = Powiększa lub pomniejsza interfejs: jego tekst, ikony, wiersze i przyciski. Wiadomości i kod zachowują własne rozmiary.
settings-message-size = Rozmiar wiadomości
settings-message-size-about = Rozmiar tekstu twoich wiadomości i odpowiedzi agenta.
settings-code-font = Czcionka kodu
settings-code-font-about = Krój czcionki bloków kodu, wyników narzędzi i kodu w wierszu.
settings-code-size = Rozmiar kodu
settings-code-size-about = Rozmiar tekstu bloków kodu w wiadomościach i otwartych plików.
settings-updates = Uaktualnienia
settings-auto-update = Uaktualnienia aplikacji
settings-auto-update-about = „Automatycznie” pobiera nową wersję w tle, a ponowne uruchomienie zostawia tobie. „Najpierw pytaj” pokazuje, że jest nowa wersja, i pobiera ją po kliknięciu. „Wyłączone” szuka tylko wtedy, gdy użyjesz „Sprawdź uaktualnienia”, i też najpierw pyta.
settings-auto-update-auto = Automatycznie
settings-auto-update-ask = Najpierw pytaj
settings-auto-update-off = Wyłączone

## Settings: logging pi in to a model provider

login-filter-placeholder = Znajdź dostawcę…
login-pi-is-not-ready-yet = pi nie jest jeszcze gotowy.
login-your-answer = Twoja odpowiedź
login-could-not-start-pi = Nie udało się uruchomić pi: { $error }
login-done = pi może już używać { $provider }.
login-done-reloaded = pi może już używać { $provider }. Otwarte sesje zostały przeładowane.
login-done-reload-later = pi może już używać { $provider }. Przeładuj sesje (⌘⇧R), gdy praca się skończy, żeby też z niego korzystały.
login-could-not-answer-pi = Nie udało się odpowiedzieć pi: { $error }
login-logged-out = Wylogowano z { $provider }. Otwarte sesje korzystają z niego do przeładowania (⌘⇧R).
login-about = Zaloguj pi u dostawcy kontem albo kluczem API, tak jak /login w terminalu pi. Logowaniem zajmuje się pi i to on trzyma dane w { $file }; aplikacja nigdy ich nie czyta.
login-asking-pi-about-providers = Pytam pi o dostawców
login-could-not-list-providers = Nie udało się pobrać listy dostawców: { $error }
# How a provider that is ready got its credentials.
login-how-account = konto
login-how-api-key = klucz API
login-how-stored = zapisane dane logowania
login-how-environment = środowisko lub models.json
login-no-provider-yet = pi nie ma jeszcze skonfigurowanego dostawcy.
login-ready = Gotowe
# Before the row of provider buttons.
login-log-in-to = Zaloguj do
login-more-providers = i jeszcze { $count }: zacznij pisać, aby je znaleźć
login-no-provider-matches = Żaden dostawca nie pasuje. pi podaje tych, do których potrafi się zalogować.
login-logging-in-to = Logowanie do { $provider }
login-logged-in-to = Zalogowano do { $provider }
login-cancelled = Anulowano logowanie do { $provider }
login-did-not-finish = Logowanie do { $provider } nie zostało dokończone
login-open-in-the-browser = Otwórz w przeglądarce
login-log-out = Wyloguj
login-send = Wyślij
login-use-an-api-key-instead = Użyj klucza API
login-cancel = Anuluj
login-close = Zamknij
login-could-not-run-pi = nie udało się uruchomić pi: { $error }
login-no-provider-list = pi nie podał listy dostawców
login-logout-failed = pi auth logout nie powiódł się

## pi's version, and updates of pi and its extensions

piup-not-tested-tooltip = Aplikację testowano z pi do { $major }.{ $minor }.x. Powinno działać; sprawdź uaktualnienia aplikacji.
piup-works = Działa z tą wersją Pi GPUI.
piup-not-tested = Jeszcze nietestowany z tą aplikacją (testowano do { $major }.{ $minor }.x). Powinno działać; jeśli coś się zepsuje, sprawdź uaktualnienia aplikacji.
piup-too-new = Aplikacja obsługuje pi { $major }.x. Najpierw uaktualnij Pi GPUI albo poczekaj na wersję obsługującą pi { $latest }.
piup-title = uaktualnienie pi
piup-update-pi = Uaktualnij pi
piup-updating-pi-to = Uaktualnianie pi do { $latest }
piup-check-for-app-updates = Sprawdź uaktualnienia aplikacji
piup-updating-package = Uaktualnianie { $package }
piup-update = Uaktualnij
piup-extension-updates = Uaktualnienia rozszerzeń
# After an update. { $label } is one of the "Updating …" texts above.
piup-done = { $label }: gotowe.
piup-done-reloaded = { $label }: gotowe. Otwarte sesje zostały przeładowane.
# Some sessions were reloaded; these were not, because pi is working in them.
piup-done-reload = { $label }: gotowe. Sesje, w których pracuje pi, zostają przy poprzedniej wersji, dopóki ich nie przeładujesz (⌘⇧R).
piup-failed = { $label }: błąd: { $error }
# The button next to the pi version, and how its check ended.
piup-check = Sprawdź uaktualnienia pi i rozszerzeń
piup-checking = Sprawdzanie…
piup-up-to-date = pi i rozszerzenia są aktualne.
piup-check-failed = Nie udało się sprawdzić uaktualnień: { $error }
# In the title bar, when extensions have updates.
piup-extensions = { $count ->
    [one] { $count } rozszerzenie
    [few] { $count } rozszerzenia
   *[many] { $count } rozszerzeń
}
piup-update-all = Uaktualnij wszystkie ({ $count })
piup-updating-extensions = { $count ->
    [one] Uaktualnianie { $count } rozszerzenia
   *[other] Uaktualnianie { $count } rozszerzeń
}

appup-available = Dostępne Pi GPUI { $version }
appup-title = Uaktualnienie Pi GPUI
appup-about = Pobiera się w tle. Gdy będzie gotowe, na pasku tytułu pojawi się „Uruchom ponownie i uaktualnij”.
appup-download = Pobierz
appup-see-changes = Zobacz zmiany

## Running pi

pi-not-found = Nie znaleziono pi. Zainstaluj pi albo ustaw jego ścieżkę w PI_EXECUTABLE.
pi-version-unreadable = Nie udało się odczytać wersji { $program }: { $details }
pi-too-old = Zainstalowany pi { $version } ({ $program }) jest za stary: aplikacja wymaga pi { $needed } lub nowszego. Uaktualnij pi i otwórz aplikację ponownie.
pi-too-new = Zainstalowany pi { $version } ({ $program }) to nowa wersja główna: aplikacja obsługuje pi { $major }.x. Sprawdź uaktualnienia aplikacji.
# A setup names a pi that is not there.
pi-no-such-file = nie ma takiego pliku
pi-could-not-run-pi = nie udało się uruchomić pi: { $error }
pi-update-failed = pi update nie powiódł się
pi-unexpected-output = nieoczekiwany wynik `{ $output }`
pi-exited-with = zakończył działanie: { $status }
pi-timed-out = upłynął czas i nie udało się go zatrzymać: { $error }
pi-no-answer = brak odpowiedzi przez { $seconds } s
pi-exited-before-rename = pi zakończył działanie przed zmianą nazwy sesji
pi-rename-failed = zmiana nazwy nie powiodła się
pi-process-stopped = proces został zatrzymany
pi-process-no-input = proces nie przyjmuje danych

## Updating the app

update-not-in-dev-build = uaktualnienia działają w zainstalowanej aplikacji, nie w wersji deweloperskiej
update-download-gone = pobranego uaktualnienia już nie ma; zostanie pobrane ponownie
update-could-not-restart = nie udało się uruchomić ponownie, aby uaktualnić: { $error }
update-app-not-found = nie udało się znaleźć aplikacji do ponownego uruchomienia: { $error }
update-could-not-relaunch = nie udało się uruchomić ponownie: { $error }; otwórz aplikację jeszcze raz
update-unexpected-answer = nieoczekiwana odpowiedź GitHuba: { $error }
update-could-not-run-curl = nie udało się uruchomić curl: { $error }
update-rate-limited = GitHub na razie ogranicza sprawdzanie uaktualnień z tej sieci. Aplikacja spróbuje ponownie sama.
update-github-did-not-answer = GitHub nie odpowiedział: { $error }
update-no-home = brak katalogu domowego
update-no-app-inside = w pobranym pliku nie ma aplikacji
update-wrong-app = pobrany plik to nie Pi GPUI { $version } ({ $identifier } { $found })
update-cannot-write-move = nie udało się zapisać obok aplikacji w { $folder } ({ $error }); przenieś aplikację do folderu, w którym możesz zapisywać
update-app-does-not-run = pobrana aplikacja nie działa: { $error }
update-wrong-version = pobrany plik to nie Pi GPUI { $version } ({ $found })
update-cannot-write = nie udało się zapisać obok aplikacji w { $folder } ({ $error })
update-could-not-replace = nie udało się podmienić aplikacji: { $error }
update-could-not-install = nie udało się zainstalować uaktualnienia: { $error }
update-app-has-no-name = aplikacja nie ma nazwy
update-missing-key = w pobranej aplikacji brakuje { $key }
update-not-signed-by-developer = aktualizacja nie jest podpisana przez twórcę Pi GPUI, więc nie została zainstalowana i ta wersja zostaje ({ $error })
update-not-signed = Pi GPUI { $version } nie ma podpisu, więc nie zainstalowano tej wersji i obecna zostaje. Nowe wydanie dostaje podpis, gdy gotowe są wszystkie jego kompilacje.
update-signature-not-valid = podpis Pi GPUI { $version } jest nieprawidłowy, więc nie zainstalowano tej wersji i obecna zostaje
update-signature-other-version = podpis Pi GPUI { $version } należy do wersji { $found }, więc aktualizacja nie została zainstalowana i obecna wersja zostaje
update-signature-other-file = podpis aktualizacji nie obejmuje { $file }, więc nie została zainstalowana i ta wersja zostaje
update-download-changed = pobrany plik nie jest tym, który podpisano, więc nie został zainstalowany i ta wersja zostaje

## Deleting a session file

trash-failed = nie udało się przenieść pliku do Kosza
trash-failed-recycle-bin = nie udało się przenieść pliku do Kosza
trash-no-tool = nie znaleziono narzędzia kosza (zainstaluj gio, kioclient lub trash-cli)

## Dates and durations

# { $month } is a number from 1 to 12.
month-short = { $month ->
    [1] sty
    [2] lut
    [3] mar
    [4] kwi
    [5] maj
    [6] cze
    [7] lip
    [8] sie
    [9] wrz
    [10] paź
    [11] lis
   *[12] gru
}
# When a message was sent: "12 Nov 14:05", "12 Nov 2025 14:05" and, in the
# tooltip, "12 Nov 2025, 14:05:09".
time-this-year = { $day } { month-short } { $time }
time-other-year = { $day } { month-short } { $year } { $time }
time-full = { $day } { month-short } { $year }, { $time }
# How long ago a session was used, next to it in the sidebar: "now", "5m",
# "2h", "3d". Keep it short.
age-now = teraz
age-minutes = { $count } min
age-hours = { $count } h
age-days = { $count } d
# How long a tool ran: "850 ms", "4.2 s", "3 m 05 s".
duration-ms = { $ms } ms
duration-s = { $seconds } s
duration-m-s = { $minutes } min { $seconds } s
# The time left until a limit resets or the prompt cache expires.
until-under-a-minute = mniej niż minuta
until-minutes = { $minutes } min
until-hours = { $hours } godz. { $minutes } min
until-days = { $days } d { $hours } godz.
# The limits of a subscription plan.
limit-weekly = limit tygodniowy
limit-monthly = limit miesięczny
# In the bar at the bottom of the window; very little room.
status-limit-monthly = Miesiąc
status-limit-weekly = Tydzień
status-limit-daily = Dzień
status-limit-hours = { $hours } godz.
status-usage-context = Kontekst { $percent }%
# In place of the cost: the model runs on this computer.
status-usage-local = Lokalny
status-usage-tooltip = Kliknij, aby zobaczyć szczegóły
limit-daily = limit dzienny
limit-hours = limit { $hours }-godzinny
limit-minutes = limit { $minutes }-minutowy

## pi setups: a pi of its own for a project

setups-not-a-list = "pi_setups" musi być listą konfiguracji.
setups-no-name = Konfiguracja { $number } w "pi_setups" nie ma "name" i została pominięta.
setups-duplicate = Są dwie konfiguracje o nazwie „{ $name }”; druga została pominięta.
setups-project-twice = { $project } jest w konfiguracjach „{ $first }” i „{ $second }”; działa na „{ $first }”.
# pi is working in these projects, so their sessions were not restarted.
setups-reload-to-apply = Konfiguracja pi zmieniła się dla: { $projects }. Przeładuj sesje projektu (⌘⇧R), gdy pi skończy, żeby z niej korzystały.
# The section of Settings.
setups-title = Konfiguracje pi
setups-about = Konfiguracja określa, jak pi działa dla jej projektów: który pi i który folder agenta z własnymi kontami, ustawieniami i rozszerzeniami. Projekt, którego nie ma w żadnej konfiguracji, działa na domyślnym pi. Zmienne i argumenty dla pi ustawia się w settings.json.
# The pi found on the system, with its own agent folder.
setups-default = Domyślna
# The menu of a project in the sidebar.
setups-menu-title = Na czym działa projekt
setups-manage = Zarządzaj konfiguracjami…
setups-new = Nowa konfiguracja
# The name a new setup gets.
setups-new-name = Konfiguracja { $number }
setups-remove = Usuń konfigurację
setups-field-name = Nazwa
setups-field-agent-dir = Folder agenta
setups-field-pi = pi
# Shown in the empty pi field of a setup.
setups-field-pi-placeholder = pi znaleziony w systemie
setups-projects = { $count ->
    [one] { $count } projekt
    [few] { $count } projekty
   *[many] { $count } projektów
}
# A setup also sets environment variables and arguments in settings.json.
setups-extras = Zmienne: { $variables }, argumenty: { $arguments }
# Above the list of model providers: whose accounts they are.
setups-providers-of = Konta konfiguracji

## Setups on other machines

# Section on the Settings page: machines that run pi for the app, reached with ssh.
remote-title = Inne komputery
remote-about = pi działa na innym komputerze, a aplikacja łączy się z nim przez ssh. Gdy zamkniesz aplikację albo stracisz połączenie, pi pracuje tam dalej. Logowanie przez ssh musi działać bez hasła. Przy pierwszym połączeniu aplikacja umieszcza mały program pomocniczy w ~/.pi-gpui na tamtym komputerze; aby go usunąć, usuń ten folder.
remote-new = Dodaj komputer

# What comes after "ssh": a name from ~/.ssh/config or user@address.
remote-field-host = Adres dla ssh
remote-field-pi-placeholder = pi znaleziony na tamtym komputerze
remote-connected = Połączono z { $host }
remote-connecting = Łączenie z { $host }…
remote-installing = Przygotowywanie { $host }…
remote-retry = Połącz ponownie
remote-reload = Wczytaj ponownie pi i otwarte sesje na tym komputerze
remote-goes-on = pi dalej pracuje na { $host }. Pokazuje to zielona kropka na pasku bocznym; tam też można go zatrzymać.
remote-add-project = Dodaj projekt
remote-no-projects = Nie ma jeszcze projektów
remote-folder-placeholder = Folder na tamtym komputerze
# The dialog that chooses a folder there. $name is the name of the setup.
remote-folder-title = Dodaj projekt na { $name }
# In place of the version in the sidebar; very little room.
remote-no-pi = brak pi

# The panel of a machine, opened from its row in the sidebar.
machine-panel-open = Stan, sesje i aktualizacje tego komputera
# Under a number: how many pi processes there do this.
machine-panel-working = Pracują
machine-panel-asking = Czekają na ciebie
machine-panel-idle = Bezczynne
machine-panel-system = System
# Since when the machine is on; the value is one of the three times below.
machine-panel-uptime = Działa od
# Busy cores on average over the last minute.
machine-panel-load = Obciążenie
machine-panel-load-of = { $load } z { $cores } rdzeni
machine-panel-memory = Zajęta pamięć
machine-panel-disk-free = Wolne na dysku
# An amount of memory or disk, like "8 GB of 16 GB".
machine-panel-of = { $part } z { $total }
machine-panel-days = { $days } d { $hours } godz.
machine-panel-hours = { $hours } godz. { $minutes } min
machine-panel-minutes = { $minutes } min
machine-panel-check = Sprawdź aktualizacje
machine-panel-reload = Wczytaj ponownie pi
machine-panel-old-helper = Program pomocniczy na tym komputerze pochodzi ze starszej wersji aplikacji. Zostanie zastąpiony, gdy naciśniesz „Wczytaj ponownie pi” i nic nie będzie tu pracować.

remote-not-a-folder = To nie jest folder.
remote-offline-title = Brak połączenia z { $host }
remote-chip-offline = { $host }: brak połączenia
remote-try-in-a-terminal = Spróbuj w terminalu
remote-setups-not-a-list = "remote_setups" musi być listą zestawów.
remote-setups-no-host = Zestaw { $number } w "remote_setups" nie ma "host", którego może użyć ssh, więc został pominięty.
remote-upload-failed = Nie udało się skopiować { $file } na { $host }: { $error }
remote-upload-folder = { $file } to folder. Do sesji na innym komputerze można dołączać tylko pliki.
remote-upload-too-big = { $file } jest za duży. Na inny komputer można skopiować pliki do 100 MB.

# Above the message field while the connection is lost.
remote-chat-offline = Brak połączenia. pi pracuje dalej na { $host }; łączę ponownie…
remote-chat-sending = Wysyłanie
remote-chat-cut-off = pi zatrzymał się, gdy nie było połączenia, i nie zdążył skończyć. Powiedz mu, żeby kontynuował.

# $reason is a sentence from below or ssh's own words.
machine-not-connected = Brak połączenia z { $host }: { $reason }
machine-no-answer = { $host } nie odpowiada.
machine-lost = Utracono połączenie z { $host }.
machine-no-login = { $host } odmówił logowania. ssh musi działać z kluczem, bez hasła.
machine-unknown-host-key = ssh nie zna jeszcze klucza { $host }. Połącz się raz przez ssh w terminalu i go potwierdź.
machine-no-ssh = Nie udało się uruchomić ssh: { $error }
machine-other-version = Na { $host } nadal działa program pomocniczy innej wersji aplikacji. Zaktualizuj aplikację na obu komputerach.
machine-unknown-system = Na { $host } działa { $system }. Aplikacja może uruchamiać tam pi tylko na macOS i Linuksie (x86_64 i arm64).
machine-program-missing = W tej wersji aplikacji brakuje programu pomocniczego dla { $target }.
machine-install-failed = Nie udało się uruchomić programu pomocniczego na { $host }.
machine-pi-gone = pi zatrzymał się, gdy nie było połączenia, na przykład przez ponowne uruchomienie komputera. Sesja jest zapisana; wczytaj ją ponownie, aby kontynuować.

# After "pi stopped": why.
machine-pi-taken = Ta sesja została otwarta w innym oknie albo na innym komputerze.
machine-wrong-project = Ten projekt jest na komputerze, którego nie wymienia już żaden zestaw.
pi-not-found-there = Na { $host } nie znaleziono pi. Zainstaluj go tam albo podaj ścieżkę w ustawieniach.

# Workbench additions
settings-mention-color = Wzmianki plików
settings-mention-color-about = Kolor wyróżnienia odwołań do plików z @ w wiadomościach. Dowolny kolor szesnastkowy można ustawić w settings.json.
settings-mention-color-accent = Akcent
settings-mention-color-blue = Niebieski
settings-mention-color-green = Zielony
settings-mention-color-amber = Bursztynowy
settings-mention-color-purple = Fioletowy
settings-mention-color-red = Czerwony
chat-commands-and-skills = Polecenia i umiejętności (/)
chat-menu-clone = Klonuj sesję
chat-menu-copy-last = Kopiuj ostatnią odpowiedź
chat-menu-export-html = Eksportuj HTML
chat-menu-session-info = Informacje o sesji
chat-queue-followup = Dodaj do kolejki
chat-shell-mode = Tryb powłoki (!polecenie)
chat-shell-placeholder = Uruchom polecenie powłoki w tym projekcie…
chat-steer = Skieruj
notify-needs-input = Oczekuje na Twoją odpowiedź
notify-needs-input-title = Oczekuje na Twoją odpowiedź: { $title }
notify-run-finished = Zakończono odpowiadanie
settings-behavior = Zachowanie
settings-notify-on-complete = Powiadomienia o zakończeniu
settings-notify-on-complete-about = Wyślij powiadomienie systemowe, gdy zadanie się zakończy lub wymaga odpowiedzi, gdy okno nie jest aktywne.
titlebar-session-actions = Akcje sesji
changes-ask-review = Poproś agenta o przegląd pliku
changes-ask-review-all = Poproś agenta o przegląd wszystkich zmian
changes-branch = Bieżąca gałąź: { $branch }
changes-commit = Zatwierdź
changes-commit-placeholder = Opis commita…
changes-commit-staged = Zatwierdź ({ $count })
changes-commit-tooltip = Zatwierdź przygotowane zmiany
changes-committed = Zmiany zostały zatwierdzone.
changes-committed-hash = Zatwierdzono { $hash }.
changes-discard = Odrzuć
changes-discard-confirm = Odrzucić niezatwierdzone zmiany w { $path }?
changes-discard-file = Odrzuć zmiany
changes-none-staged = Nic nie przygotowano
changes-stage-all = Przygotuj wszystkie zmiany
changes-stage-before-commit = Przygotuj przynajmniej jeden plik przed zatwierdzeniem.
changes-stage-file = Przygotuj plik
changes-staged-count = Przygotowano: { $count }
changes-suggest-commit = Zaproponuj opis commita
changes-unstage-all = Cofnij przygotowanie wszystkich
changes-unstage-file = Cofnij przygotowanie
palette-cmd-quick-open = Szybkie otwieranie pliku…
palette-cmd-reload-sessions = Przeładuj sesje
palette-commands-placeholder = Wpisz polecenie, sesję lub @plik…
palette-files-placeholder = Otwórz plik w tym projekcie (lub wpisz > dla poleceń)…
palette-footer-hint = ↑↓ nawigacja · Enter otwórz · Esc zamknij · > polecenia · @ pliki
palette-group-app = Aplikacja
palette-group-files = Pliki
palette-group-session = Sesja
palette-group-view = Widok
palette-indexing-files = Indeksowanie plików projektu…
palette-new-in-project = Nowa sesja w { $project }
palette-no-matches = Brak pasujących wyników
palette-no-project = Najpierw otwórz projekt, aby przeglądać pliki
palette-tab-commands = Polecenia
palette-tab-files = Pliki
resources-about = Podgląd tylko do odczytu { $folder } i konfiguracji .pi projektu.
resources-endpoint-offline = Offline
resources-endpoint-online = Online · { $ms } ms
resources-endpoint-online-models = Online · { $ms } ms · modeli: { $count }
resources-endpoint-remote = Zdalny
resources-extensions-empty = Brak zainstalowanych rozszerzeń lub pakietów.
resources-extensions-title = Rozszerzenia i pakiety
resources-loading = Sprawdzanie konfiguracji pi…
resources-mcp-empty = Brak serwerów MCP skonfigurowanych w mcp.json.
resources-mcp-title = Serwery MCP
resources-models-empty = Brak niestandardowych lub lokalnych dostawców w models.json.
resources-models-title = Lokalne i niestandardowe modele
resources-open-agent-dir = Otwórz folder agenta pi
resources-scope-global = Globalne
resources-scope-project = Projekt
resources-skills-empty = Nie znaleziono umiejętności ani szablonów promptów.
resources-skills-title = Umiejętności i szablony promptów
resources-title = Rozszerzenia, umiejętności, MCP i modele
titlebar-command-palette = Paleta poleceń
chat-mode-ask = Pytaj
chat-mode-ask-tooltip = Tryb zatwierdzania: pytaj przed edycją plików i poleceniami powłoki. Kliknij, aby przełączyć (Auto / Pytaj / Plan).
chat-mode-auto = Auto
chat-mode-auto-tooltip = Tryb automatyczny: uruchamiaj narzędzia bez potwierdzenia. Kliknij, aby przełączyć (Auto / Pytaj / Plan).
chat-mode-plan = Plan
chat-mode-plan-tooltip = Tryb planowania: tylko odczyt, blokuje edycję plików i polecenia powłoki. Kliknij, aby przełączyć.
checkpoint-already-matches = Pliki obszaru roboczego już odpowiadają temu punktowi kontrolnemu.
checkpoint-checking-diff = Porównywanie plików z punktem kontrolnym…
checkpoint-confirm-title = Przywrócić pliki do stanu sprzed tej wiadomości?
checkpoint-files-will-change = Liczba plików do przywrócenia ({ $count }): { $files }
checkpoint-restore-and-rewind = Przywróć pliki i cofnij czat
checkpoint-restore-failed = Nie można przywrócić punktu kontrolnego: { $error }
checkpoint-restore-only = Przywróć pliki
checkpoint-restore-tooltip = Przywróć pliki do punktu kontrolnego sprzed tej tury
checkpoint-restored = Przywrócono pliki z punktu kontrolnego: { $count }.
mission-active-sessions = Otwarte sesje
mission-no-open-sessions = Brak otwartych sesji. Rozpocznij nową z paska bocznego.
mission-recent-sessions = Ostatnie sesje
mission-stat-projects = Projekty: { $count }
mission-stat-ready = Gotowe: { $count }
mission-stat-running = Aktywne: { $count }
mission-stat-waiting = Oczekujące: { $count }
mission-status-waiting = Oczekuje na odpowiedź
mission-subtitle = Podgląd na żywo aktywnych, oczekujących i ostatnich agentów we wszystkich projektach.
mission-title = Centrum sterowania
panel-terminal = Terminal
terminal-clear = Wyczyść ekran (Ctrl+L)
terminal-copy = Kopiuj widoczny tekst terminala
terminal-exited = Powłoka zakończona
terminal-exited-code = Powłoka zakończona ({ $code })
terminal-restart = Uruchom ponownie powłokę
terminal-new-tab = Nowa karta terminala
terminal-close-tab = Zamknij kartę terminala
terminal-spawn-failed = Nie można uruchomić powłoki: { $error }
worktree-badge-tooltip = Git worktree { $branch } (główne repozytorium: { $repo }). Kliknij po akcje.
worktree-commit-first = Zatwierdź lub odrzuć niezatwierdzone zmiany w tym worktree przed scaleniem.
worktree-created = Utworzono izolowane worktree na gałęzi { $branch }.
worktree-creating = Tworzenie izolowanego git worktree…
worktree-failed = Nie można utworzyć worktree: { $error }
worktree-main-dirty = Główne repozytorium ma niezatwierdzone zmiany. Zatwierdź je lub schowaj przed scaleniem.
worktree-merge-back = Scal gałąź do głównego repozytorium
worktree-merged = Scalono { $branch } do głównego repozytorium ({ $summary }).
worktree-merging = Scalanie { $branch } do głównego repozytorium…
worktree-needs-commit = Repozytorium wymaga przynajmniej jednego commita przed utworzeniem worktree.
worktree-new-session = Nowa sesja worktree
worktree-remove = Usuń worktree
worktree-removed = Usunięto worktree { $branch }.
worktree-stop-before-remove = Zatrzymaj uruchomione sesje w tym worktree przed jego usunięciem.
worktree-view-changes = Otwórz panel zmian
status-usage-unlimited = Bez limitu
status-usage-unlimited-local = Bez limitu (lokalny)
status-usage-tokens = { $tokens } tok
limit-quota = limit przydziału
status-limit-quota = Limit
changes-branch-none = Brak commitów na gałęzi przed { $base }.
changes-ci-failed = { $count } nieudane
changes-create-pr = Utwórz PR
changes-create-pr-tooltip = Utwórz lub otwórz pull request na GitHubie
changes-discard-hunk = Odrzuć ten fragment
changes-discard-hunk-confirm = Odrzucić fragment #{ $hunk } w { $path }? Tej operacji nie można cofnąć.
changes-fix-ci = Napraw CI
changes-fix-ci-tooltip = Poproś aktywnego agenta o naprawę nieudanych testów CI
changes-open-in-editor = Otwórz w zewnętrznym edytorze
changes-pr-checking = Sprawdzanie PR…
changes-pr-created = Utworzono pull request
changes-publish-branch = Opublikuj
changes-publish-branch-tooltip = Wypchnij { $branch } i ustaw gałąź śledzącą
changes-push = Wypchnij
changes-push-ahead-behind = Wypchnij gałąź ({ $ahead } do przodu, { $behind } w tyle)
changes-push-tooltip = Wypchnij zatwierdzone zmiany do repozytorium zdalnego
changes-pushed-branch = Wypchnięto { $branch }
changes-scope-branch = Gałąź
changes-scope-branch-tooltip = Pokaż wszystkie commity gałęzi względem { $base }
changes-scope-working = Roboczy
changes-scope-working-tooltip = Pokaż niezatwierdzone zmiany
changes-stage-hunk = Dodaj ten fragment do indeksu
changes-unstage-hunk = Usuń ten fragment z indeksu
changes-view-split = Podzielony
changes-view-split-tooltip = Widok różnic obok siebie
changes-view-unified = Jednolity
changes-view-unified-tooltip = Jednolity widok różnic
