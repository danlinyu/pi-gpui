# Pi GPUI in German. The source of every text is en.ftl next to this file;
# a text that is missing here is shown in English.
#
# Keep the ids and the { $names } as they are. Shortcuts are written the macOS
# way (⌘⇧R); on Linux and Windows the app shows them as Ctrl+Shift+R.

# The name of this language, in the language itself.
language-name = Deutsch

## The menu bar

menu-about = Über Pi GPUI
menu-check-for-updates = Nach Updates suchen…
menu-settings = Einstellungen…
menu-services = Dienste
menu-hide = Pi GPUI ausblenden
menu-hide-others = Andere ausblenden
menu-show-all = Alle einblenden
menu-quit = Pi GPUI beenden
menu-file = Datei
menu-new-session = Neue Sitzung
menu-close-session = Sitzung schließen
menu-reload-sessions = Sitzungen des Projekts neu laden
menu-reload-all-sessions = Alle Sitzungen neu laden
menu-add-project = Projekt hinzufügen…
menu-search-sessions = Sitzungen durchsuchen…
menu-edit = Bearbeiten
menu-undo = Widerrufen
menu-redo = Wiederholen
menu-cut = Ausschneiden
menu-copy = Kopieren
menu-paste = Einfügen
menu-select-all = Alles auswählen
menu-find = Suchen…
menu-find-next = Weitersuchen
menu-find-previous = Rückwärts suchen
menu-view = Darstellung
menu-left-panel = Linkes Panel
menu-right-panel = Rechtes Panel
menu-files = Dateien
menu-changes = Änderungen
menu-session-tree = Sitzungsbaum
menu-change-model = Modell wechseln
menu-toggle-details = Schrittdetails aus- oder einklappen
menu-bigger-text = Größerer Text
menu-smaller-text = Kleinerer Text
menu-default-text-size = Standard-Textgröße
menu-enter-full-screen = Vollbild aktivieren
menu-window = Fenster
menu-minimize = Minimieren
menu-zoom = Zoomen

## The title bar

titlebar-working = Arbeitet
titlebar-ready = Bereit
titlebar-stopped = Gestoppt
titlebar-settings = Einstellungen
titlebar-search = Suchen
titlebar-session-tree = Sitzungsbaum
titlebar-collapse-step-details = Schrittdetails einklappen
titlebar-expand-step-details = Schrittdetails ausklappen
titlebar-settings-and-more = Einstellungen und mehr
titlebar-left-panel = Linkes Panel
titlebar-right-panel = Rechtes Panel
titlebar-downloading = { $version } wird heruntergeladen
titlebar-restart-to-update = Neu starten zum Aktualisieren
titlebar-downloaded = Pi GPUI { $version } wurde heruntergeladen
titlebar-dismiss = Ausblenden
titlebar-minimize = Minimieren
titlebar-restore = Wiederherstellen
titlebar-maximize = Maximieren
titlebar-close = Schließen

## The side panels

panel-projects = Projekte
panel-files = Dateien
panel-changes = Änderungen

## Tabs and the sidebar

hub-empty-no-projects = Projektordner hinzufügen, um loszulegen
hub-empty-no-session = Links eine Sitzung auswählen oder eine neue starten
hub-add-project = Projekt hinzufügen
hub-new-session = Neue Sitzung
hub-close-question = „{ $title }“ schließen?
hub-close-about = pi arbeitet noch in dieser Sitzung. Schließen beendet den Lauf. Die Sitzung selbst bleibt erhalten.
hub-close = Schließen
hub-stop-pi = pi stoppen
hub-stop-question = pi in „{ $title }“ stoppen?
hub-stop = Stoppen
hub-cancel = Abbrechen
hub-projects-not-saved = Projektliste konnte nicht gespeichert werden: { $error }
hub-close-all-sessions = Alle Sitzungen schließen
hub-settings = Einstellungen
hub-close-settings = Einstellungen schließen
hub-close-session = Sitzung schließen
hub-close-file = Datei schließen
hub-search-sessions = Sitzungen durchsuchen
# The menu of a side panel.
hub-move-to-the-left = Nach links verschieben
hub-move-to-the-right = Nach rechts verschieben
hub-hide-panel = Panel ausblenden
hub-check-for-updates = Nach Updates suchen
hub-about = Über Pi GPUI
hub-quit = Beenden
hub-reload-project = Die Sitzungen dieses Projekts neu laden
hub-remove-while-running = Arbeit läuft: zuerst stoppen
hub-remove-project = Aus der Liste entfernen
hub-hide-hidden-sessions = Versteckte Sitzungen ausblenden
hub-no-sessions-yet = Noch keine Sitzungen
hub-loading-sessions = Sitzungen werden geladen…
# The "…" button on a session of the sidebar.
hub-more = Mehr
# The eye button on a session of the sidebar.
hub-show-hidden-toggle = Einblenden
hub-hide-toggle = Ausblenden
hub-move-to-trash = In den Papierkorb
hub-rename = Umbenennen
hub-show-session = Sitzung einblenden
hub-hide-session = Sitzung ausblenden
hub-delete-menu = Löschen…
hub-session-name = Sitzungsname
hub-pi-not-ready = pi ist noch nicht bereit; in einem Moment erneut versuchen.
# { $holder } is the name of another program, or the text of hub-another-app.
hub-rename-open-elsewhere = Diese Sitzung ist in { $holder } geöffnet. Dort umbenennen oder zuerst schließen.
hub-could-not-rename = Die Sitzung konnte nicht umbenannt werden: { $error }
hub-close-all-about = Schließen beendet die Läufe. Die Sitzungen selbst bleiben erhalten.
hub-close-all = Alle schließen
hub-delete-question = „{ $title }“ löschen?
hub-delete-about = Die Sitzungsdatei wandert in den Papierkorb und kann von dort noch wiederhergestellt werden.
hub-delete-confirm = Löschen
hub-delete-open-elsewhere = Diese Sitzung ist in { $holder } geöffnet. Dort zuerst schließen.
hub-could-not-delete = Die Sitzung konnte nicht gelöscht werden: { $error }
hub-hidden-sessions = { $count ->
    [one] { $count } versteckte Sitzung
   *[other] { $count } versteckte Sitzungen
}
hub-close-all-question = { $count ->
    [one] pi arbeitet in einer Sitzung. Trotzdem alle schließen?
   *[other] pi arbeitet in { $count } Sitzungen. Trotzdem alle schließen?
}

## Notices and questions of the window

hub-up-to-date = Pi GPUI { $version } ist aktuell.
hub-update-ready = Pi GPUI { $version } ist bereit: „Neu starten zum Aktualisieren“ im Titelbalken wählen.
hub-update-available = Pi GPUI { $version } ist verfügbar: unten im linken Panel anklicken, um die Änderungen zu sehen und es herunterzuladen.
hub-update-failed = Update fehlgeschlagen: { $error }
hub-updated = Auf Pi GPUI { $version } aktualisiert (von { $previous }).
hub-restart-question = pi arbeitet noch. Trotzdem neu starten?
hub-restart-about = Laufende Arbeit wird beendet; die Sitzungen selbst werden gespeichert.
hub-restart = Neu starten
hub-reload = Neu laden
hub-plugin-needs-session = Zuerst eine Sitzung öffnen: Das Plugin hat keinen Ort, um Text einzufügen.
# A pi-gpui:// link that points to a folder that is gone.
hub-link-no-project = { $url } kann nicht geöffnet werden: Es gibt keinen solchen Projektordner.
# The button of the folder picker.
hub-add = Hinzufügen
hub-picker-failed = Die Ordnerauswahl konnte nicht geöffnet werden: { $error }
hub-project-still-running = In „{ $project }“ läuft noch Arbeit. Vor dem Entfernen des Projekts stoppen.
hub-add-a-project-first = Zuerst ein Projekt hinzufügen.
hub-another-app = einer anderen App
hub-open-elsewhere = Diese Sitzung ist in { $holder } geöffnet. Dort zuerst schließen: pi schützt eine Sitzungsdatei nicht vor zwei Schreibern.
hub-pi-being-checked = pi wird noch geprüft, in einem Moment erneut versuchen.
hub-pi-not-ready-steps = pi ist nicht bereit: siehe die Schritte im Hauptbereich.
hub-reload-question = { $count ->
    [one] pi arbeitet in einer Sitzung. Trotzdem neu laden?
   *[other] pi arbeitet in { $count } Sitzungen. Trotzdem neu laden?
}
hub-reloaded = { $count ->
    [one] { $count } Sitzung neu geladen.
   *[other] { $count } Sitzungen neu geladen.
}

## When pi is missing, too old or too new

setup-checking-pi = pi wird geprüft…
# The chip at the bottom of the sidebar.
setup-chip-not-installed = pi nicht installiert
setup-chip-did-not-start = pi ist nicht gestartet
setup-chip-update-needed = pi { $version } · Update nötig
setup-chip-not-supported = pi { $version } · noch nicht unterstützt
setup-install-title = pi installieren, um loszulegen
setup-install-about = Pi GPUI ist ein Fenster für den pi-Coding-Agent. pi einmal installieren; Modelle, Erweiterungen und Sitzungen werden mit dem Terminal geteilt.
setup-update-title = pi aktualisieren
setup-update-about = pi { $version } ist installiert. Diese App braucht pi { $needed } oder neuer.
setup-newer-title = pi { $major }.{ $minor } ist neuer als diese App
setup-newer-about = Diese Version von Pi GPUI unterstützt pi { $major }.x. Eine neuere App-Version unterstützt vielleicht pi { $installed }.
setup-failed-title = pi konnte nicht gestartet werden
setup-failed-about = pi wurde gefunden, aber `pi --version` hat nicht geantwortet.
setup-copy = Kopieren
setup-check-again = Erneut prüfen
setup-checks-on-return = Prüft auch erneut, wenn zur App zurückgekehrt wird
# Above a command to copy.
setup-installer = Installer
setup-npm = Oder mit npm (Node.js 22.19+)
setup-pi-documentation = pi-Dokumentation
setup-unusual-place = An einem ungewöhnlichen Ort installiert? PI_EXECUTABLE auf den Pfad setzen und die App neu öffnen.
setup-run-in-a-terminal = In einem Terminal ausführen
setup-update-with-npm = Mit npm installiert? Stattdessen den npm-install-Befehl erneut ausführen.
setup-found = { $program } gefunden
setup-check-for-updates = Nach Updates suchen
setup-check-pi-again = pi erneut prüfen
setup-found-version = pi { $version } unter { $program } gefunden
setup-error = Fehler
setup-needs-node = pi braucht Node.js 22.19 oder neuer im selben PATH.

## Chat

chat-message-placeholder = Nachricht an pi…
# The name of a pasted picture in the message field.
attachment-image = Bild { $number }
chat-link-checking = { $session } wird geprüft
chat-link-open = { $session } öffnen
chat-link-project-missing = Projekt { $project } ist nicht in der Seitenleiste
chat-link-add-project = Diese Sitzung gehört zu { $folder }. Das Projekt zur Seitenleiste hinzufügen, um sie hier zu öffnen.
chat-link-current = Dies ist die aktuelle Sitzung
chat-new-session = Neue Sitzung
chat-could-not-start = { $program } konnte nicht gestartet werden: { $error }
chat-pi-is-not-connected = pi ist nicht verbunden
chat-unrecognized-line-from-pi = Unbekannte Zeile von pi: { $line }
chat-run-stopped = Lauf gestoppt.
chat-retry = Erneut versuchen { $attempt }/{ $attempts }: { $error }
chat-retries-did-not-help = Erneute Versuche haben nicht geholfen
chat-compaction-failed = Komprimierung fehlgeschlagen
chat-extension-error = Erweiterungsfehler in { $extension }: { $error }
chat-unknown-error = unbekannter Fehler
chat-go-back-not-in-tree = Dorthin kann nicht gewechselt werden: Diese Nachricht ist nicht im Sitzungsbaum von pi.
# What /session prints. { $context } is one of the two lines after this one.
chat-info =
    Sitzung: { $file }
    Nachrichten: { $from_you } gesendet, { $answers } Antworten, { $tool_calls } Tool-Aufrufe.
    Tokens: { $input } ein, { $output } aus, { $cache_read } aus dem Cache gelesen.
    Kosten: ${ $cost }.
    { $context }
chat-info-not-saved = noch nicht gespeichert
chat-info-context = Kontext: { $tokens } von { $window } ({ $percent }%).
chat-info-context-unknown = Kontext: unbekannt bis zur nächsten Antwort.
chat-copied-the-last-answer = Letzte Antwort kopiert.
chat-nothing-to-copy = Es gibt noch keine Antwort zum Kopieren.
chat-exported-to = Nach { $path } exportiert
chat-wait-to-clone = Warten, bis pi untätig ist, dann klonen.
chat-name-usage = Verwendung: /name <neuer Sitzungsname>
chat-wait-to-compact = Warten, bis pi fertig ist, dann komprimieren.
chat-wait-to-move = Warten, bis pi untätig ist, dann im Baum wechseln.
chat-move-needs-extension = Das Wechseln im Baum braucht die pi-Erweiterung der App, die nicht in den App-Datenordner geschrieben werden konnte.
chat-fork-not-a-point = Forken nicht möglich: pi führt diese Nachricht nicht als Fork-Punkt.
chat-fork-cancelled = Eine Erweiterung hat den Fork abgebrochen.
chat-search-models = Modelle suchen…
chat-unknown-status = unbekannter Status
chat-pi-exited = pi wurde beendet ({ $status }).
chat-status-forking = Wird geforkt…
chat-status-moving = Wechselt im Sitzungsbaum…
chat-status-compacting = Kontext wird komprimiert…
chat-status-loading = Verlauf wird geladen…
chat-status-sending = Wird gesendet…
chat-status-waiting = Wartet auf eine Antwort…
chat-status-running = { $tool } läuft…
chat-status-writing = Schreibt…
chat-status-thinking = Denkt nach…
chat-status-working = Arbeitet…
chat-model = Modell
chat-restart-pi = pi neu starten
chat-steering-message = Steuerungsnachricht
chat-live-log = Live-Protokoll
chat-full-log = Vollständiges Protokoll
chat-summary-branch = Zusammenfassung des verlassenen Branches
chat-summary-compacted = Kontext komprimiert
chat-summary-stopped = Komprimierung gestoppt
chat-summary-failed = Komprimierung fehlgeschlagen: { $reason }
chat-summary-tokens = { $before } → { $after } Tokens
chat-summary-from-tokens = von { $before } Tokens
chat-fork-from-this-message = Ab dieser Nachricht forken
chat-fork-after-this-turn = Nach diesem Zug forken
chat-go-back-to-message = Zurückgehen und diese Nachricht bearbeiten
chat-go-back-to-this-answer = Zu dieser Antwort zurückgehen
chat-loading-models = Modelle werden geladen…
chat-no-models-match = Keine Modelle gefunden
chat-thinking-level = Denkstufe
chat-change-model = Modell wechseln
chat-to-stop = zum Stoppen
# Next to the keys, like "to stop": the message waits until pi is done.
chat-to-queue = zum Einreihen
chat-steer-the-run = Den Lauf steuern
chat-queued-header = In Warteschlange ({ $count })
# After a run was stopped or failed: nothing is sent by itself until then.
chat-queue-held = In Warteschlange ({ $count }), wird nach deiner nächsten Nachricht gesendet
chat-queue-steer-now = Jetzt umlenken
chat-queue-send-now = Jetzt senden
chat-queue-edit = Eingereihte Nachricht bearbeiten
chat-queue-remove = Aus Warteschlange entfernen
chat-send = Senden
chat-bash-already-running = Ein Shell-Befehl läuft bereits. Drücke zuerst Esc, um ihn zu stoppen.
chat-bash-cancelled = Befehl abgebrochen.
chat-bash-exit-code = Mit Code { $code } beendet
chat-run-shell-command = Shell-Befehl ausführen
chat-shell-input = Shell-Befehl, pi sieht die Ausgabe
chat-shell-input-private = Shell-Befehl, für pi nicht sichtbar
chat-stop = Stoppen
chat-compact-context = Kontext komprimieren
chat-attach-files = Dateien oder Ordner anhängen
chat-attach-prompt = Anhängen
chat-loading-session-history = Sitzungsverlauf wird geladen…
chat-ready = Bereit
# $key is the key that sends, like "Enter" or "⌘↩".
chat-empty-hint = Unten eine Aufgabe beschreiben. { $key } sendet sie an pi.
chat-provider-error = Provider-Fehler
chat-response-interrupted = Antwort unterbrochen.
chat-hide-output = Ausgabe ausblenden
chat-show-output = Ausgabe einblenden
chat-hide-details = Details ausblenden
chat-show-details = Details anzeigen
chat-show-in-full = Vollständig anzeigen
chat-hide-summary = Zusammenfassung ausblenden
chat-show-summary = Zusammenfassung einblenden
chat-hide-thought = Gedanken ausblenden
chat-show-thought = Gedanken einblenden
chat-open-file = Datei öffnen
# Under the first lines of a tool's output.
chat-more-lines = { $count ->
    [one] … { $count } weitere Zeile
   *[other] … { $count } weitere Zeilen
}
# Above the last lines of a tool's output.
chat-earlier-lines = { $count ->
    [one] … { $count } frühere Zeile
   *[other] … { $count } frühere Zeilen
}
# How fast an answer was written: "48 tok/s", "1.2k tokens in 25.7 s".
chat-speed-rate = { $rate } Tok./s
chat-speed-detail = { $tokens } Tokens in { $seconds } s
chat-copy-code = Code kopieren
chat-copy-as-markdown = Als Markdown kopieren
chat-copy-message = Nachricht kopieren
# Inside "Retry 2/3: …" when pi gives no reason.
chat-provider-error-short = Provider-Fehler

## Chat: the command menu, the session tree and the context ring

chat-select = Auswählen
chat-complete = Vervollständigen
chat-run = Ausführen
chat-add-the-skill = Skill hinzufügen
chat-add-the-file = Datei hinzufügen
chat-loading-files = Dateien werden geladen…
chat-close = Schließen
chat-loading-the-session-tree = Sitzungsbaum wird geladen…
chat-tree-empty = Noch nichts hier: zuerst eine Nachricht senden.
chat-your-message = Eigene Nachricht
chat-answer = Antwort
chat-compaction-summary = Zusammenfassung der Komprimierung
chat-branch-summary = Branch-Zusammenfassung
chat-session-tree = Sitzungsbaum
# Under the title: "12 entries, 2 branch points".
chat-tree-summary = { $entries ->
    [one] { $entries } Eintrag
   *[other] { $entries } Einträge
}, { $branches ->
    [0] keine Branches
    [one] { $branches } Branch-Punkt
   *[other] { $branches } Branch-Punkte
}
chat-move = Verschieben
chat-branches = Branches
chat-go-here = Hierher wechseln
chat-go-here-summarize = Hierher wechseln und den verlassenen Branch zusammenfassen
chat-fork-into-a-new-session = In eine neue Sitzung forken
chat-context-compacted = Kontext komprimiert
chat-branch-summary-of = Branch-Zusammenfassung: { $text }
# Who wrote an entry of the tree.
chat-tree-you = Du
# A mark on the entry of the tree the session is at.
chat-tree-current = aktuell
chat-context-used = Kontext zu { $percent }% belegt
chat-context-usage = Kontextnutzung
chat-context-used-of = { $percent }% belegt · { $tokens } / { $window } Tokens
chat-context-known-later = Bekannt nach der nächsten Antwort · { $window } Tokens
chat-unknown-for-this-model = Für dieses Modell unbekannt
chat-compacts-automatically-at = Komprimiert automatisch bei { $percent }%
chat-automatic-compaction-is-off = Automatische Komprimierung ist aus
chat-context-window = Kontextfenster
chat-last-turn = Letzter Zug
chat-cache-share = { $percent }% aus dem Cache
chat-expires-in = Läuft ab in
# Instead of the time left, in "Expires in".
chat-cache-expired = abgelaufen
chat-prompt-cache = Prompt-Cache
chat-plan-limits = Tariflimits
# { $time } is one of the "until" texts below: "3 hr 25 min".
chat-resets-in = zurückgesetzt in { $time }
# { $limit } is one of the "limit" texts below: "weekly limit".
chat-limit-used = { $percent }% ausgeschöpft ({ $limit })
chat-last-answer = Letzte Antwort
chat-speed = Geschwindigkeit
chat-written = Geschrieben
chat-this-session = Diese Sitzung
chat-input-output = Eingabe / Ausgabe
chat-cache-read-write = Cache lesen / schreiben
chat-cost = Kosten
chat-subscription = Abonnement

## Chat: the commands after "/"

# Where a command of the menu comes from, shown next to it.
slash-source-app = App
slash-source-extension = Erweiterung
slash-source-prompt = Prompt
slash-source-skill = Skill
# What a command takes after its name: square brackets when it also runs
# without it.
slash-arguments-instructions = [Anweisungen]
slash-arguments-provider = [Provider]
slash-arguments-name = <Name>
slash-compact = Früheren Verlauf zusammenfassen, um Kontext freizugeben
slash-tree = Den Sitzungsbaum durchsuchen und an eine andere Stelle wechseln
slash-fork = Eine neue Sitzung von einer eigenen Nachricht forken (öffnet den Baum)
slash-clone = Diese Sitzung in eine neue kopieren
slash-model = Das Modell wechseln
slash-login = pi bei einem Modell-Provider anmelden
slash-logout = pi bei einem Modell-Provider abmelden
slash-new = Eine neue Sitzung starten
slash-name = Diese Sitzung umbenennen
slash-session = Sitzungsinfos, Nutzung und Kosten anzeigen
slash-copy = Die letzte Antwort kopieren
slash-export = Die Sitzung als HTML exportieren

## Chat: a question from pi or a plugin

# In the message field while a question waits for typed text.
dialog-answer-placeholder = Antwort eingeben. Enter sendet sie, Esc bricht ab.
dialog-yes = Ja
dialog-no = Nein
dialog-answer-below = Im Nachrichtenfeld unten antworten
dialog-empty-answer = (leere Antwort)
dialog-cancelled = Abgebrochen
dialog-closed = Es wird nicht mehr auf eine Antwort gewartet
# What the keys under a question do: "↑↓ choose", "Enter answer", "Esc cancel".
dialog-key-choose = auswählen
dialog-key-answer = antworten
dialog-key-send = senden
dialog-key-cancel = abbrechen
dialog-or-type = oder unten die Nummer oder eine eigene Antwort eingeben
dialog-pi-is-asking = pi fragt
dialog-pi-asked = pi hat gefragt

## Chat: the full output of a command

log-lines = { $count ->
    [one] { $count } Zeile
   *[other] { $count } Zeilen
}
log-loading = Vollständiges Protokoll wird geladen…
log-file-gone = Das vollständige Protokoll ist weg ({ $error }); dies ist, was pi gemeldet hat.
log-showing-the-end = Die letzten 16 MB werden angezeigt; { $megabytes } MB weitere stehen in der Protokolldatei.
log-live = Live: die neueste Ausgabe (pi sendet bis zu 2.000 Zeilen oder 50 KB). Das vollständige Protokoll öffnet sich hier, wenn der Befehl endet.
log-cut-and-gone = pi hat diese Ausgabe gekürzt, und die vollständige Protokolldatei ist weg.
log-no-output-yet = Noch keine Ausgabe…
log-no-output = Keine Ausgabe.
log-copy-the-log = Protokoll kopieren
log-call = Aufruf
log-output = Ausgabe
log-copy-the-call = Aufruf kopieren
log-open-in-editor = Im Editor öffnen
log-close = Schließen

## Chat: links to other sessions in a tool call

# A short reason next to a link that cannot be opened, then the long one for
# its tooltip.
link-file-not-found = Datei nicht gefunden
link-file-not-found-long = { $file } existiert nicht.
link-unreadable = kann nicht gelesen werden
link-unreadable-long = { $file } kann nicht gelesen werden: { $error }.
link-not-a-session = keine pi-Sitzung
link-not-a-session-long = { $file } ist keine pi-Sitzungsdatei.

## Plugins

plugin-show = Anzeigen
plugin-hide = Ausblenden
plugin-cancel = Abbrechen
# What the keys under a plugin's question do: "Enter submit", "Esc cancel".
plugin-key-submit = absenden
plugin-key-next = weiter
plugin-key-cancel = abbrechen
plugin-key-move = bewegen
plugin-key-toggle = umschalten
plugin-key-pick = auswählen
# Under a field for a secret such as an API key.
plugin-secret-note = Geht an das Plugin, nicht an das Modell oder den Chat
plugin-next = Weiter
plugin-back = Zurück
# On a view a plugin draws in a tool call, such as a game.
plugin-playing-elsewhere = Läuft in einer neueren Nachricht
plugin-release-keyboard = Esc gibt die Tastatur frei
plugin-click-to-play = Zum Spielen klicken
plugin-starting = { $title } wird gestartet…
plugin-type-your-answer = Antwort eingeben
plugin-other = Sonstiges
plugin-already-loaded = Plugin { $id } ist bereits geladen; die Kopie in { $folder } wurde übersprungen.
plugin-not-loaded = Plugins nicht geladen: { $errors }
plugin-input = Eingabe
plugin-secret-placeholder = Wert einfügen oder eingeben
plugin-submit = Absenden
plugin-unavailable = Plugin „{ $name }“ ist nicht verfügbar: { $error }
plugin-no-messages = Plugin „{ $name }“ nimmt keine Nachrichten an: { $error }
plugin-could-not-start = Plugin „{ $name }“ konnte nicht gestartet werden: { $error }
plugin-stopped = Plugin „{ $name }“ wurde mit einem Fehler beendet. { $details }

## Search in sessions

search-placeholder = Sitzungen durchsuchen…
search-match-case = Groß-/Kleinschreibung beachten
search-match-whole-words = Ganze Wörter suchen
search-use-regular-expression = Regulären Ausdruck verwenden
search-invalid-regular-expression = Ungültiger regulärer Ausdruck: { $error }
search-about = Durchsucht, was geschrieben und was von pi geantwortet wurde, in den Sitzungen aller Projekte in der Seitenleiste. Tool-Ausgaben werden nicht durchsucht.
search-no-matches = Keine Treffer
# { $matches } and { $sessions } are numbers that pick the form; { $shown } is
# { $matches } written for reading: "1,204".
search-found = { $matches ->
    [one] { $shown } Treffer
   *[other] { $shown } Treffer
} in { $sessions ->
    [one] { $sessions } Sitzung
   *[other] { $sessions } Sitzungen
}
# { $found } is the text above.
search-found-truncated = { $found }. Bei { $limit } gestoppt: Suche eingrenzen, um den Rest zu sehen
search-matches = { $matches ->
    [one] { $shown } Treffer
   *[other] { $shown } Treffer
}
search-searching = Wird gesucht
search-more-lines = In dieser Sitzung gibt es weitere Treffer; Sitzung öffnen, um sie zu sehen.
# The title of the search.
search-title = Sitzungen durchsuchen
search-close-search = Suche schließen
search-regex-too-big = der reguläre Ausdruck ist zu groß
search-untitled-session = Unbenannte Sitzung

## Find in the session (⌘F): a bar over the messages

find-placeholder = In dieser Sitzung suchen…
find-no-matches = Keine Treffer
find-previous = Vorheriger Treffer
find-next = Nächster Treffer
find-close = Schließen

## The Changes panel

changes-modified = Geändert
changes-added = Hinzugefügt
changes-deleted = Gelöscht
changes-renamed = Umbenannt
changes-untracked = Unversioniert
changes-renamed-from = Umbenannt von { $path }
# Above the list: "3 files  +12 −4".
changes-files = { $count ->
    [one] { $count } Datei
   *[other] { $count } Dateien
}
changes-more-lines = { $count ->
    [one] { $count } weitere Zeile nicht angezeigt
   *[other] { $count } weitere Zeilen nicht angezeigt
}
changes-binary-file = Binärdatei
changes-no-text-changes = Keine Textänderungen
changes-no-session = Sitzung öffnen, um die Änderungen ihres Projekts zu sehen.
changes-reading-git-diff = git diff wird gelesen…
changes-not-a-repository = Dieses Projekt ist kein git-Repository.
changes-git-diff-failed = git diff fehlgeschlagen: { $error }
changes-none = Keine Änderungen gegenüber HEAD.
changes-title = Working Tree gegen HEAD
changes-refresh = Aktualisieren
changes-unified = Einheitlich
changes-split = Geteilt
changes-split-needs-room = Für zwei Spalten ist das Panel zu schmal
changes-could-not-run-git = git konnte nicht ausgeführt werden: { $error }
changes-git-exited-with = git wurde beendet mit { $status }
changes-review-add-comment = Review-Kommentar zu dieser Zeile hinzufügen
changes-review-clear = Alle Review-Kommentare löschen
changes-review-comment-placeholder = Review-Kommentar für den Agenten schreiben…
changes-review-count =
    { $count ->
        [one] 1 Review-Kommentar
       *[other] { $count } Review-Kommentare
    }
changes-review-delete = Kommentar löschen
changes-review-edit = Kommentar bearbeiten
changes-review-save = Speichern
changes-review-send = An Agent senden

## The Files panel

files-reveal-in-finder = Im Finder anzeigen
files-show-in-file-manager = Im Dateimanager anzeigen
files-no-session = Sitzung öffnen, um die Dateien ihres Projekts zu sehen.
files-could-not-read = Der Ordner konnte nicht gelesen werden: { $error }
files-empty = Dieser Ordner ist leer.
files-refresh = Aktualisieren
files-open-in-editor = Im Editor öffnen
files-add-to-message = Zur Nachricht hinzufügen
files-copy-relative-path = Relativen Pfad kopieren

## The file viewer

file-loading = Wird geladen…
file-empty = Diese Datei ist leer.
file-binary = Binärdatei, wird hier nicht angezeigt.
file-too-large = Diese Datei ist größer als { $megabytes } MB und zu groß, um sie hier anzuzeigen.
file-read-failed = Die Datei konnte nicht gelesen werden: { $error }
file-image-failed = Das Bild konnte nicht angezeigt werden: { $error }
file-image-too-large = Dieses Bild ist zu groß, um es hier anzuzeigen.
file-preview = Vorschau
file-source = Quelltext
file-wrap = Umbruch
file-wrap-hint-on = Lange Zeilen werden umgebrochen
file-wrap-hint-off = Lange Zeilen scrollen seitwärts
file-edit = Bearbeiten
file-edit-hint = Diese Datei bearbeiten
file-edit-too-large = Dateien über 100 KB lassen sich hier nicht bearbeiten
file-edit-not-utf8 = Nur UTF-8-Text lässt sich hier bearbeiten
file-edit-done = Fertig
file-save = Sichern
file-save-hint = Datei sichern
file-save-failed = Sichern fehlgeschlagen: { $error }
file-unsaved = Nicht gesicherte Änderungen
file-disk-changed = Die Datei hat sich auf der Festplatte geändert, während du sie bearbeitet hast.
file-disk-gone = Die Datei wurde gelöscht. Dein Text ist noch hier.
file-disk-load = Datei laden
file-disk-overwrite = Überschreiben
file-close-dirty-question = Änderungen an { $name } sichern?
file-close-dirty-about = Ohne Sichern gehen sie verloren.
file-close-discard = Nicht sichern
file-changes-count = ±{ $count }
file-changes-count-hint = Zur nächsten Änderung seit HEAD springen
file-find-placeholder = In dieser Datei suchen…
file-find-count = { $current } von { $total }
file-find-count-more = { $current } von { $total }+
# { $count } is a number that picks the form; { $shown } is { $count }
# written for reading: "1,204".
file-status-lines = { $count ->
    [one] { $shown } Zeile
   *[other] { $shown } Zeilen
}
file-status-chars = { $count ->
    [one] { $shown } Zeichen
   *[other] { $shown } Zeichen
}
file-status-eol-mixed = gemischte Zeilenenden
# The size of the file in the footer of a file tab. { $size } is the number
# in that unit: "512", "1.5".
file-status-bytes = { $size } B
file-status-kilobytes = { $size } KB
file-status-megabytes = { $size } MB
file-status-gigabytes = { $size } GB

## Settings

settings-no-such-theme = Kein Theme „{ $name }“ im Theme-Ordner; es wird die Systemdarstellung verwendet.
settings-could-not-save = Konnte nicht speichern: { $error }
settings-not-an-object = die Datei muss ein einzelnes JSON-Objekt enthalten
settings-theme-file-empty = "themes" enthält keine Themes
settings-theme-needs-background = braucht eine "background"-Farbe (oder "style": {"{"}"editor.background"{"}"})
# A value typed into a setting of a plugin. { $setting } is its title.
settings-does-not-fit = „{ $text }“ passt nicht zu { $setting }.
settings-theme-not-loaded = Theme nicht geladen: { $error }
settings-width-standard = Standard
settings-width-wide = Breit
settings-width-full = Voll
settings-new-theme = Neues Theme
settings-could-not-create-a-theme = Theme konnte nicht erstellt werden: { $error }
settings-open-the-themes-folder = Theme-Ordner öffnen
# The buttons around a text size.
settings-smaller = Kleiner
settings-larger = Größer
settings-title = Einstellungen
settings-about = Gespeichert in { $file }. Die Datei ist maßgeblich: von Hand oder durch einen Agenten bearbeiten, und die App übernimmt sie beim Speichern.
settings-open-settings-json = settings.json öffnen
settings-file-unreadable = settings.json konnte nicht gelesen werden, die bisherigen Einstellungen gelten weiter: { $error }
settings-model-providers = Modell-Provider
settings-language = Sprache
settings-language-about = Die Sprache der Oberfläche. System folgt den Sprachen des Geräts. Was pi und das Modell schreiben, bleibt unverändert.
# The first choice of the language: follow the system.
settings-language-system = System
settings-your-languages = Eigene Sprachen
settings-your-languages-about = Fluent-Dateien in { $folder }. Eine Datei mit dem Namen einer neuen Sprache, etwa de.ftl, fügt sie hinzu; eine mit dem Namen einer Sprache oben ändert deren Texte. Änderungen gelten beim Speichern.
settings-new-language = Neue Sprache
settings-could-not-create-a-language = Sprachdatei konnte nicht erstellt werden: { $error }
settings-open-the-languages-folder = Sprachen-Ordner öffnen
settings-appearance = Darstellung
settings-theme-palette = Theme-Palette
settings-theme-palette-about = Eingebaute Farben für die Oberfläche und den Code.
settings-theme-mode = Theme-Modus
settings-mode-system = System
settings-mode-light = Hell
settings-mode-dark = Dunkel
settings-theme-mode-about = System folgt der hellen oder dunklen Darstellung des Geräts.
settings-your-themes = Eigene Themes
settings-your-themes-about = JSON-Dateien in { $folder }. Sechs Farben genügen; Zed-Themes funktionieren auch. Änderungen gelten beim Speichern.
settings-chat-width = Chat-Breite
settings-chat-width-about = Nachrichten und das Nachrichtenfeld sind höchstens { $width } px breit. Eine andere Breite lässt sich in settings.json setzen.
settings-chat-width-full-about = Nachrichten und das Nachrichtenfeld nutzen die ganze Breite des Fensters.
settings-scrollbar = Scrollbalken
settings-scrollbar-about = System folgt dem Gerät: unter macOS die Einstellung „Scrollbalken einblenden“, unter Windows und Linux immer sichtbar.
settings-scrollbar-system = System
settings-scrollbar-always = Immer
settings-scrollbar-never = Nie
settings-file-tabs = Datei-Tabs
settings-file-tabs-about = Wo Dateien aus dem Datei-Panel geöffnet werden.
settings-file-tabs-tabs = Tabs
settings-file-tabs-pane = Seitenbereich
settings-send-key = Nachrichten senden mit
settings-send-key-about = „Wie in pi“ nimmt die Tasten aus keybindings.json im Ordner von pi. Mit der Tastenkombination beginnt Enter eine neue Zeile.
settings-send-key-pi = Wie in pi
settings-status-bar = Statusleiste
settings-status-bar-about = Die Leiste unten mit dem Modell, seinem Kontext und den Limits deines Abos.
settings-status-bar-show = Anzeigen
settings-status-bar-hide = Ausblenden
settings-fonts = Schriften
settings-interface-font = Oberflächenschrift
settings-interface-font-about = Schriftfamilie der ganzen Oberfläche. ".SystemUIFont" ist die Systemschrift.
settings-interface-size = Größe der Oberfläche
settings-interface-size-about = Macht die Oberfläche größer oder kleiner: Text, Symbole, Zeilen und Schaltflächen. Nachrichten und Code behalten ihre eigenen Größen.
settings-message-size = Nachrichtengröße
settings-message-size-about = Textgröße eigener Nachrichten und der Antworten des Agenten.
settings-code-font = Code-Schrift
settings-code-font-about = Schriftfamilie von Codeblöcken, Tool-Ausgaben und Inline-Code.
settings-code-size = Codegröße
settings-code-size-about = Textgröße von Codeblöcken in Nachrichten und von geöffneten Dateien.
settings-updates = Updates
settings-auto-update = App-Updates
settings-auto-update-about = „Automatisch“ lädt eine neue Version im Hintergrund herunter; der Neustart kommt erst auf Klick. „Erst fragen“ zeigt, dass es eine gibt, und lädt sie nach einem Klick herunter. „Aus“ sucht nur über „Nach Updates suchen“ und fragt dann auch erst.
settings-auto-update-auto = Automatisch
settings-auto-update-ask = Erst fragen
settings-auto-update-off = Aus

## Settings: logging pi in to a model provider

login-filter-placeholder = Provider suchen…
login-pi-is-not-ready-yet = pi ist noch nicht bereit.
login-your-answer = Eigene Antwort
login-could-not-start-pi = pi konnte nicht gestartet werden: { $error }
login-done = pi kann jetzt { $provider } nutzen.
login-done-reloaded = pi kann jetzt { $provider } nutzen. Geöffnete Sitzungen wurden neu geladen.
login-done-reload-later = pi kann jetzt { $provider } nutzen. Sitzungen neu laden (⌘⇧R), wenn die Arbeit fertig ist, damit sie es auch nutzen.
login-could-not-answer-pi = Die Antwort an pi konnte nicht gesendet werden: { $error }
login-logged-out = Von { $provider } abgemeldet. Geöffnete Sitzungen nutzen es weiter, bis sie neu geladen werden (⌘⇧R).
login-about = pi bei einem Provider mit einem Konto oder einem API-Schlüssel anmelden, wie /login im Terminal von pi. pi führt die Anmeldung aus und bewahrt die Zugangsdaten in { $file } auf; die App liest sie nie.
login-asking-pi-about-providers = pi wird nach Providern gefragt
login-could-not-list-providers = Provider konnten nicht aufgelistet werden: { $error }
# How a provider that is ready got its credentials.
login-how-account = Konto
login-how-api-key = API-Schlüssel
login-how-stored = gespeicherte Zugangsdaten
login-how-environment = Umgebung oder models.json
login-no-provider-yet = pi hat noch keinen Provider eingerichtet.
login-ready = Bereit
# Before the row of provider buttons.
login-log-in-to = Anmelden bei
login-more-providers = und { $count } weitere: tippen, um sie zu finden
login-no-provider-matches = Kein Provider passt. pi listet die auf, bei denen es sich anmelden kann.
login-logging-in-to = Anmeldung bei { $provider }
login-logged-in-to = Bei { $provider } angemeldet
login-cancelled = Anmeldung bei { $provider } abgebrochen
login-did-not-finish = Anmeldung bei { $provider } nicht abgeschlossen
login-open-in-the-browser = Im Browser öffnen
login-log-out = Abmelden
login-send = Senden
login-use-an-api-key-instead = Stattdessen einen API-Schlüssel verwenden
login-cancel = Abbrechen
login-close = Schließen
login-could-not-run-pi = pi konnte nicht ausgeführt werden: { $error }
login-no-provider-list = pi hat seine Provider nicht aufgelistet
login-logout-failed = pi auth logout fehlgeschlagen

## pi's version, and updates of pi and its extensions

piup-not-tested-tooltip = Diese App wurde mit pi bis { $major }.{ $minor }.x getestet. Es sollte funktionieren; nach App-Updates suchen.
piup-works = Funktioniert mit dieser Version von Pi GPUI.
piup-not-tested = Mit dieser App noch nicht getestet (getestet bis { $major }.{ $minor }.x). Es sollte funktionieren; falls etwas nicht klappt, nach App-Updates suchen.
piup-too-new = Diese App unterstützt pi { $major }.x. Zuerst Pi GPUI aktualisieren oder auf eine Version warten, die pi { $latest } unterstützt.
piup-title = pi-Update
piup-update-pi = pi aktualisieren
piup-updating-pi-to = Aktualisierung von pi auf { $latest }
piup-check-for-app-updates = Nach App-Updates suchen
piup-updating-package = Aktualisierung von { $package }
piup-update = Aktualisieren
piup-extension-updates = Erweiterungs-Updates
# After an update. { $label } is one of the update labels above.
piup-done = { $label }: fertig.
piup-done-reloaded = { $label }: fertig. Geöffnete Sitzungen wurden neu geladen.
# Some sessions were reloaded; these were not, because pi is working in them.
piup-done-reload = { $label }: fertig. Sitzungen, in denen pi arbeitet, behalten die vorherige Version, bis sie neu geladen werden (⌘⇧R).
piup-failed = { $label } fehlgeschlagen: { $error }
# The button next to the pi version, and how its check ended.
piup-check = Nach Updates für pi und Erweiterungen suchen
piup-checking = Suche läuft…
piup-up-to-date = pi und die Erweiterungen sind aktuell.
piup-check-failed = Suche nach Updates fehlgeschlagen: { $error }
# In the title bar, when extensions have updates.
piup-extensions = { $count ->
    [one] { $count } Erweiterung
   *[other] { $count } Erweiterungen
}
piup-update-all = Alle { $count } aktualisieren
piup-updating-extensions = { $count ->
    [one] Aktualisierung von { $count } Erweiterung
   *[other] Aktualisierung von { $count } Erweiterungen
}

appup-available = Pi GPUI { $version } ist verfügbar
appup-title = Pi-GPUI-Update
appup-about = Es wird im Hintergrund heruntergeladen. Wenn es bereit ist, erscheint „Neu starten zum Aktualisieren“ im Titelbalken.
appup-download = Herunterladen
appup-see-changes = Änderungen ansehen

## Running pi

pi-not-found = pi wurde nicht gefunden. pi installieren oder den Pfad in PI_EXECUTABLE setzen.
pi-version-unreadable = Die Version von { $program } konnte nicht gelesen werden: { $details }
pi-too-old = Installiertes pi { $version } ({ $program }) ist zu alt: Diese App braucht pi { $needed } oder neuer. pi aktualisieren, dann die App neu öffnen.
pi-too-new = Installiertes pi { $version } ({ $program }) ist eine neue Hauptversion: Diese App unterstützt pi { $major }.x. Nach App-Updates suchen.
# A setup names a pi that is not there.
pi-no-such-file = diese Datei gibt es nicht
pi-could-not-run-pi = pi konnte nicht ausgeführt werden: { $error }
pi-update-failed = pi-Update fehlgeschlagen
pi-unexpected-output = unerwartete Ausgabe `{ $output }`
pi-exited-with = beendet mit { $status }
pi-timed-out = Zeitüberschreitung und konnte nicht gestoppt werden: { $error }
pi-no-answer = keine Antwort innerhalb von { $seconds } s
pi-exited-before-rename = pi wurde beendet, bevor die Sitzung umbenannt wurde
pi-rename-failed = Umbenennen fehlgeschlagen
pi-process-stopped = der Prozess wurde beendet
pi-process-no-input = der Prozess nimmt keine Eingabe an

## Updating the app

update-not-in-dev-build = Updates funktionieren in der installierten App, nicht in einem Entwicklungs-Build
update-download-gone = das heruntergeladene Update ist weg; es wird erneut heruntergeladen
update-could-not-restart = Neustart für das Update nicht möglich: { $error }
update-app-not-found = Die App zum Neustarten konnte nicht gefunden werden: { $error }
update-could-not-relaunch = Neustart nicht möglich: { $error }; die App erneut öffnen
update-unexpected-answer = unerwartete Antwort von GitHub: { $error }
update-could-not-run-curl = curl konnte nicht ausgeführt werden: { $error }
update-rate-limited = GitHub begrenzt Update-Prüfungen aus diesem Netzwerk gerade. Die App versucht es später von selbst erneut.
update-github-did-not-answer = GitHub hat nicht geantwortet: { $error }
update-no-home = kein Home-Verzeichnis
update-no-app-inside = der Download enthält keine App
update-wrong-app = der Download ist nicht Pi GPUI { $version } ({ $identifier } { $found })
update-cannot-write-move = konnte nicht neben der App in { $folder } geschrieben werden ({ $error }); die App in einen Ordner mit Schreibrechten verschieben
update-app-does-not-run = der Download enthält keine lauffähige App: { $error }
update-wrong-version = der Download ist nicht Pi GPUI { $version } ({ $found })
update-cannot-write = konnte nicht neben der App in { $folder } geschrieben werden ({ $error })
update-could-not-replace = Die App konnte nicht ersetzt werden: { $error }
update-could-not-install = Das Update konnte nicht installiert werden: { $error }
update-app-has-no-name = die App hat keinen Namen
update-missing-key = dem Download fehlt { $key }
update-not-signed-by-developer = das Update ist nicht vom Entwickler von Pi GPUI signiert, deshalb wurde es nicht installiert und diese Version bleibt ({ $error })
update-not-signed = Pi GPUI { $version } hat keine Signatur, deshalb wurde es nicht installiert und diese Version bleibt. Eine neue Version bekommt ihre Signatur, wenn alle ihre Builds fertig sind.
update-signature-not-valid = die Signatur von Pi GPUI { $version } ist ungültig, deshalb wurde es nicht installiert und diese Version bleibt
update-signature-other-version = die Signatur von Pi GPUI { $version } gehört zu Version { $found }, deshalb wurde es nicht installiert und diese Version bleibt
update-signature-other-file = die Signatur des Updates gilt nicht für { $file }, deshalb wurde es nicht installiert und diese Version bleibt
update-download-changed = der Download ist nicht die signierte Datei, deshalb wurde er nicht installiert und diese Version bleibt

## Deleting a session file

trash-failed = die Datei konnte nicht in den Papierkorb verschoben werden
trash-failed-recycle-bin = die Datei konnte nicht in den Papierkorb (Recycle Bin) verschoben werden
trash-no-tool = kein Papierkorb-Werkzeug gefunden (gio, kioclient oder trash-cli installieren)

## Dates and durations

# { $month } is a number from 1 to 12.
month-short = { $month ->
    [1] Jan
    [2] Feb
    [3] Mär
    [4] Apr
    [5] Mai
    [6] Jun
    [7] Jul
    [8] Aug
    [9] Sep
    [10] Okt
    [11] Nov
   *[12] Dez
}
# When a message was sent: "12. Nov 14:05", "12. Nov 2025 14:05" and, in the
# tooltip, "12. Nov 2025, 14:05:09".
time-this-year = { $day }. { month-short } { $time }
time-other-year = { $day }. { month-short } { $year } { $time }
time-full = { $day }. { month-short } { $year }, { $time }
# How long ago a session was used, next to it in the sidebar: "now", "5m",
# "2h", "3d". Keep it short.
age-now = jetzt
age-minutes = { $count } Min.
age-hours = { $count } Std.
age-days = { $count } T.
# How long a tool ran: "850 ms", "4.2 s", "3 m 05 s".
duration-ms = { $ms } ms
duration-s = { $seconds } s
duration-m-s = { $minutes } Min. { $seconds } s
# The time left until a limit resets or the prompt cache expires.
until-under-a-minute = unter einer Minute
until-minutes = { $minutes } Min.
until-hours = { $hours } Std. { $minutes } Min.
until-days = { $days } T. { $hours } Std.
# The limits of a subscription plan.
limit-weekly = Wochenlimit
limit-monthly = Monatslimit
# In the bar at the bottom of the window; very little room.
status-limit-monthly = Monat
status-limit-weekly = Woche
status-limit-daily = Tag
status-limit-hours = { $hours } Std.
status-usage-context = Kontext { $percent }%
# In place of the cost: the model runs on this computer.
status-usage-local = Lokal
status-usage-tooltip = Klicken für Einzelheiten
limit-daily = Tageslimit
limit-hours = { $hours }-Stunden-Limit
limit-minutes = { $minutes }-Minuten-Limit

## pi setups: a pi of its own for a project

setups-not-a-list = "pi_setups" muss eine Liste von Setups sein.
setups-no-name = Setup { $number } in "pi_setups" hat keinen "name" und wurde weggelassen.
setups-duplicate = Es gibt zwei Setups mit dem Namen „{ $name }“; das zweite wurde weggelassen.
setups-project-twice = { $project } ist in den Setups „{ $first }“ und „{ $second }“ aufgeführt; es läuft auf „{ $first }“.
# pi is working in these projects, so their sessions were not restarted.
setups-reload-to-apply = Das pi-Setup für { $projects } hat sich geändert. Die Sitzungen neu laden (⌘⇧R), wenn pi fertig ist, damit sie es nutzen.
# The section of Settings.
setups-title = pi-Setups
setups-about = Ein Setup legt fest, wie pi für seine Projekte läuft: welches pi und welcher Agent-Ordner mit eigenen Konten, Einstellungen und Erweiterungen. Ein Projekt, das in keinem Setup ist, läuft mit dem Standard-pi. Variablen und Argumente für pi werden in settings.json gesetzt.
# The pi found on the system, with its own agent folder.
setups-default = Standard
# The menu of a project in the sidebar.
setups-menu-title = Dieses Projekt ausführen mit
setups-manage = Setups verwalten…
setups-new = Neues Setup
# The name a new setup gets.
setups-new-name = Setup { $number }
setups-remove = Setup entfernen
setups-field-name = Name
setups-field-agent-dir = Agent-Ordner
setups-field-pi = pi
# Shown in the empty pi field of a setup.
setups-field-pi-placeholder = Das auf dem System gefundene pi
setups-projects = { $count ->
    [one] { $count } Projekt
   *[other] { $count } Projekte
}
# A setup also sets environment variables and arguments in settings.json.
setups-extras = Variablen: { $variables }, Argumente: { $arguments }
# Above the list of model providers: whose accounts they are.
setups-providers-of = Konten von

## Setups on other machines

# Section on the Settings page: machines that run pi for the app, reached with ssh.
remote-title = Andere Rechner
remote-about = pi läuft auf einem anderen Rechner, und die App verbindet sich per ssh damit. Wenn du die App schließt oder die Verbindung abbricht, arbeitet pi dort weiter. Die Anmeldung per ssh muss ohne Passwort funktionieren. Beim ersten Verbinden legt die App ein kleines Hilfsprogramm in ~/.pi-gpui auf diesem Rechner ab; zum Entfernen den Ordner löschen.
remote-new = Rechner hinzufügen

# What comes after "ssh": a name from ~/.ssh/config or user@address.
remote-field-host = Adresse für ssh
remote-field-pi-placeholder = pi, wie auf dem Rechner gefunden
remote-connected = Verbunden mit { $host }
remote-connecting = Verbinde mit { $host }…
remote-installing = Richte { $host } ein…
remote-retry = Erneut verbinden
remote-reload = pi und die offenen Sitzungen auf diesem Rechner neu laden
remote-goes-on = pi arbeitet auf { $host } weiter. Der grüne Punkt in der Seitenleiste zeigt es an; dort lässt es sich auch stoppen.
remote-add-project = Projekt hinzufügen
remote-no-projects = Noch keine Projekte
remote-folder-placeholder = Ordner auf diesem Rechner
# The dialog that chooses a folder there. $name is the name of the setup.
remote-folder-title = Projekt auf { $name } hinzufügen
# In place of the version in the sidebar; very little room.
remote-no-pi = kein pi

# The panel of a machine, opened from its row in the sidebar.
machine-panel-open = Zustand, Sitzungen und Updates dieses Rechners
# Under a number: how many pi processes there do this.
machine-panel-working = Arbeiten
machine-panel-asking = Warten auf dich
machine-panel-idle = Untätig
machine-panel-system = System
# Since when the machine is on; the value is one of the three times below.
machine-panel-uptime = Läuft seit
# Busy cores on average over the last minute.
machine-panel-load = Last
machine-panel-load-of = { $load } von { $cores } Kernen
machine-panel-memory = Speicher belegt
machine-panel-disk-free = Frei auf der Festplatte
# An amount of memory or disk, like "8 GB of 16 GB".
machine-panel-of = { $part } von { $total }
machine-panel-days = { $days } T. { $hours } Std.
machine-panel-hours = { $hours } Std. { $minutes } Min.
machine-panel-minutes = { $minutes } Min.
machine-panel-check = Nach Updates suchen
machine-panel-reload = pi neu laden
machine-panel-old-helper = Das Hilfsprogramm auf diesem Rechner stammt aus einer älteren Version der App. Es wird ersetzt, wenn du „pi neu laden“ drückst, während hier nichts arbeitet.

remote-not-a-folder = Das ist kein Ordner.
remote-offline-title = Keine Verbindung zu { $host }
remote-chip-offline = { $host }: keine Verbindung
remote-try-in-a-terminal = Im Terminal ausprobieren
remote-setups-not-a-list = "remote_setups" muss eine Liste von Setups sein.
remote-setups-no-host = Setup { $number } in "remote_setups" hat keinen "host", den ssh verwenden kann, und wurde ausgelassen.
remote-upload-failed = { $file } konnte nicht auf { $host } kopiert werden: { $error }
remote-upload-folder = { $file } ist ein Ordner. An eine Sitzung auf einem anderen Rechner lassen sich nur Dateien anhängen.
remote-upload-too-big = { $file } ist zu groß. Dateien bis 100 MB lassen sich auf einen anderen Rechner kopieren.

# Above the message field while the connection is lost.
remote-chat-offline = Keine Verbindung. pi arbeitet auf { $host } weiter; verbinde erneut…
remote-chat-sending = Wird gesendet
remote-chat-cut-off = pi wurde ohne Verbindung beendet, bevor es fertig war. Sag ihm, dass es weitermachen soll.

# $reason is a sentence from below or ssh's own words.
machine-not-connected = Keine Verbindung zu { $host }: { $reason }
machine-no-answer = { $host } antwortet nicht.
machine-lost = Die Verbindung zu { $host } ist abgebrochen.
machine-no-login = { $host } hat die Anmeldung abgelehnt. ssh muss mit einem Schlüssel und ohne Passwort funktionieren.
machine-unknown-host-key = ssh kennt den Schlüssel von { $host } noch nicht. Verbinde dich einmal per ssh im Terminal und bestätige ihn.
machine-no-ssh = ssh konnte nicht gestartet werden: { $error }
machine-other-version = Auf { $host } arbeitet noch das Hilfsprogramm einer anderen App-Version. Aktualisiere die App auf beiden Rechnern.
machine-unknown-system = Auf { $host } läuft { $system }. Die App kann pi dort nur unter macOS und Linux (x86_64 und arm64) ausführen.
machine-program-missing = In dieser App-Version fehlt das Hilfsprogramm für { $target }.
machine-install-failed = Das Hilfsprogramm konnte auf { $host } nicht gestartet werden.
machine-pi-gone = pi wurde beendet, während keine Verbindung bestand, zum Beispiel durch einen Neustart des Rechners. Die Sitzung ist gespeichert; lade sie neu, um weiterzumachen.

# After "pi stopped": why.
machine-pi-taken = Diese Sitzung wurde in einem anderen Fenster oder auf einem anderen Rechner geöffnet.
machine-wrong-project = Dieses Projekt liegt auf einem Rechner, den kein Setup mehr nennt.
pi-not-found-there = pi wurde auf { $host } nicht gefunden. Installiere es dort oder gib den Pfad in den Einstellungen an.

# Workbench additions
settings-mention-color = Dateierwähnungen
settings-mention-color-about = Hervorhebungsfarbe für @-Dateiverweise in Nachrichten. Beliebige Hex-Farben lassen sich in settings.json festlegen.
settings-mention-color-accent = Akzent
settings-mention-color-blue = Blau
settings-mention-color-green = Grün
settings-mention-color-amber = Bernstein
settings-mention-color-purple = Violett
settings-mention-color-red = Rot
chat-commands-and-skills = Befehle & Skills (/)
chat-menu-clone = Sitzung klonen
chat-menu-copy-last = Letzte Antwort kopieren
chat-menu-export-html = Als HTML exportieren
chat-menu-session-info = Sitzungsinformationen
chat-queue-followup = Als Folgeaufgabe einreihen
chat-shell-mode = Shell-Modus (!Befehl)
chat-shell-placeholder = Shell-Befehl in diesem Projekt ausführen…
chat-steer = Umlenken
notify-needs-input = Wartet auf deine Eingabe
notify-needs-input-title = Wartet auf deine Eingabe: { $title }
notify-run-finished = Antwort abgeschlossen
settings-behavior = Verhalten
settings-notify-on-complete = Abschlussbenachrichtigungen
settings-notify-on-complete-about = Desktop-Benachrichtigung senden, wenn ein Lauf endet oder eine Eingabe erfordert, während das Fenster im Hintergrund ist.
titlebar-session-actions = Sitzungsaktionen
changes-ask-review = Agent um Dateiprüfung bitten
changes-ask-review-all = Agent um Prüfung aller Änderungen bitten
changes-branch = Aktueller Branch: { $branch }
changes-commit = Committen
changes-commit-placeholder = Commit-Nachricht…
changes-commit-staged = Committen ({ $count })
changes-commit-tooltip = Vorgemerkte Änderungen committen
changes-committed = Änderungen committet.
changes-committed-hash = Committet: { $hash }.
changes-discard = Verwerfen
changes-discard-confirm = Nicht committete Änderungen in { $path } verwerfen?
changes-discard-file = Änderungen verwerfen
changes-none-staged = Nichts vorgemerkt
changes-stage-all = Alle Änderungen vormerken
changes-stage-before-commit = Merke mindestens eine Datei vor dem Commit vor.
changes-stage-file = Datei vormerken
changes-staged-count = { $count } vorgemerkt
changes-suggest-commit = Commit-Nachricht vorschlagen
changes-unstage-all = Alle Vormerkungen aufheben
changes-unstage-file = Vormerkung aufheben
palette-cmd-quick-open = Datei schnell öffnen…
palette-cmd-reload-sessions = Sitzungen neu laden
palette-commands-placeholder = Befehl, Sitzung oder @Datei eingeben…
palette-files-placeholder = Datei in diesem Projekt öffnen (oder > für Befehle)…
palette-footer-hint = ↑↓ navigieren · Enter öffnen · Esc schließen · > Befehle · @ Dateien
palette-group-app = App
palette-group-files = Dateien
palette-group-session = Sitzung
palette-group-view = Ansicht
palette-indexing-files = Projektdateien werden indiziert…
palette-new-in-project = Neue Sitzung in { $project }
palette-no-matches = Keine Treffer
palette-no-project = Öffne zuerst ein Projekt, um Dateien zu durchsuchen
palette-tab-commands = Befehle
palette-tab-files = Dateien
resources-about = Schreibgeschützte Ansicht von { $folder } und aktiver .pi-Projektkonfiguration.
resources-endpoint-offline = Offline
resources-endpoint-online = Online · { $ms } ms
resources-endpoint-online-models = Online · { $ms } ms · { $count } Modelle
resources-endpoint-remote = Entfernt
resources-extensions-empty = Keine Erweiterungen oder Pakete installiert.
resources-extensions-title = Erweiterungen & Pakete
resources-loading = pi-Konfiguration wird geprüft…
resources-mcp-empty = Keine MCP-Server in mcp.json konfiguriert.
resources-mcp-title = MCP-Server
resources-models-empty = Keine lokalen oder eigenen Anbieter in models.json konfiguriert.
resources-models-title = Lokale & eigene Modelle
resources-open-agent-dir = pi-Agentenordner öffnen
resources-scope-global = Global
resources-scope-project = Projekt
resources-skills-empty = Keine Skills oder Prompt-Vorlagen gefunden.
resources-skills-title = Skills & Prompt-Vorlagen
resources-title = Erweiterungen, Skills, MCP & Modelle
titlebar-command-palette = Befehlspalette
chat-mode-ask = Fragen
chat-mode-ask-tooltip = Bestätigungsmodus: Vor Bearbeitungen und Shell-Befehlen nachfragen. Klicken zum Wechseln (Auto / Fragen / Plan).
chat-mode-auto = Auto
chat-mode-auto-tooltip = Auto-Modus: Werkzeuge ohne Rückfrage ausführen. Klicken zum Wechseln (Auto / Fragen / Plan).
chat-mode-plan = Plan
chat-mode-plan-tooltip = Plan-Modus: Nur-Lese-Analyse, blockiert Bearbeitungen und Shell-Befehle. Klicken zum Wechseln.
checkpoint-already-matches = Die Arbeitsdateien entsprechen bereits diesem Checkpoint.
checkpoint-checking-diff = Dateien werden mit Checkpoint verglichen…
checkpoint-confirm-title = Dateien auf den Stand vor dieser Nachricht zurücksetzen?
checkpoint-files-will-change = { $count } Datei(en) werden zurückgesetzt: { $files }
checkpoint-restore-and-rewind = Dateien wiederherstellen & Chat zurückspulen
checkpoint-restore-failed = Checkpoint konnte nicht wiederhergestellt werden: { $error }
checkpoint-restore-only = Dateien wiederherstellen
checkpoint-restore-tooltip = Dateien auf den Checkpoint vor diesem Schritt zurücksetzen
checkpoint-restored = { $count } Datei(en) aus dem Checkpoint wiederhergestellt.
mission-active-sessions = Offene Sitzungen
mission-no-open-sessions = Noch keine offenen Sitzungen. Starte eine über die Seitenleiste.
mission-recent-sessions = Letzte Sitzungen
mission-stat-projects = { $count } Projekte
mission-stat-ready = { $count } bereit
mission-stat-running = { $count } aktiv
mission-stat-waiting = { $count } wartend
mission-status-waiting = Wartet auf Eingabe
mission-subtitle = Live-Übersicht aller aktiven, wartenden und kürzlichen Agenten über alle Projekte.
mission-title = Missionskontrolle
panel-terminal = Terminal
terminal-clear = Bildschirm leeren (Ctrl+L)
terminal-copy = Sichtbaren Terminaltext kopieren
terminal-exited = Shell beendet
terminal-exited-code = Shell beendet ({ $code })
terminal-restart = Shell neu starten
terminal-new-tab = Neuer Terminal-Tab
terminal-close-tab = Terminal-Tab schließen
terminal-spawn-failed = Shell konnte nicht gestartet werden: { $error }
worktree-badge-tooltip = Git-Worktree { $branch } (Haupt-Repo: { $repo }). Klicken für Aktionen.
worktree-commit-first = Committe oder verwirf ungesicherte Änderungen in diesem Worktree vor dem Zusammenführen.
worktree-created = Isoliertes Worktree auf Branch { $branch } erstellt.
worktree-creating = Isoliertes Git-Worktree wird erstellt…
worktree-failed = Worktree konnte nicht erstellt werden: { $error }
worktree-main-dirty = Das Haupt-Repository hat uncommittete Änderungen. Bitte zuerst committen oder stashen.
worktree-merge-back = Branch ins Haupt-Repo zusammenführen
worktree-merged = { $branch } ins Haupt-Repo zusammengeführt ({ $summary }).
worktree-merging = { $branch } wird ins Haupt-Repository zusammengeführt…
worktree-needs-commit = Das Repository benötigt mindestens einen Commit für ein Worktree.
worktree-new-session = Neue Worktree-Sitzung
worktree-remove = Worktree entfernen
worktree-removed = Worktree { $branch } entfernt.
worktree-stop-before-remove = Stoppe laufende Sitzungen in diesem Worktree vor dem Entfernen.
worktree-view-changes = Änderungsansicht öffnen
status-usage-unlimited = Unbegrenzt
status-usage-unlimited-local = Unbegrenzt (lokal)
status-usage-tokens = { $tokens } Tok.
limit-quota = Kontingentlimit
status-limit-quota = Kontingent
changes-branch-none = Keine Branch-Commits vor { $base }.
changes-ci-failed = { $count } fehlgeschlagen
changes-create-pr = PR erstellen
changes-create-pr-tooltip = Pull Request auf GitHub erstellen oder öffnen
changes-discard-hunk = Diesen Abschnitt verwerfen
changes-discard-hunk-confirm = Abschnitt #{ $hunk } in { $path } verwerfen? Dies kann nicht rückgängig gemacht werden.
changes-fix-ci = CI beheben
changes-fix-ci-tooltip = Aktiven Agenten bitten, fehlgeschlagene CI-Prüfungen zu beheben
changes-open-in-editor = In externem Editor öffnen
changes-pr-checking = PR wird geprüft…
changes-pr-created = Pull Request erstellt
changes-publish-branch = Veröffentlichen
changes-publish-branch-tooltip = { $branch } pushen und Upstream festlegen
changes-push = Push
changes-push-ahead-behind = Branch pushen ({ $ahead } voraus, { $behind } zurück)
changes-push-tooltip = Committete Änderungen zum Remote pushen
changes-pushed-branch = { $branch } gepusht
changes-scope-branch = Branch
changes-scope-branch-tooltip = Alle Branch-Commits gegen { $base } anzeigen
changes-scope-working = Arbeitsbaum
changes-scope-working-tooltip = Nicht committete Änderungen anzeigen
changes-stage-hunk = Diesen Abschnitt stagen
changes-unstage-hunk = Staging für Abschnitt aufheben
changes-view-split = Geteilt
changes-view-split-tooltip = Nebeneinander-Diff-Ansicht
changes-view-unified = Vereint
changes-view-unified-tooltip = Vereinte Diff-Ansicht
