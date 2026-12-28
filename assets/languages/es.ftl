# Pi GPUI in Spanish. The source of every text is en.ftl next to this file;
# a text that is missing here is shown in English.
#
# Keep the ids and the { $names } as they are. Shortcuts are written the macOS
# way (⌘⇧R); on Linux and Windows the app shows them as Ctrl+Shift+R.

# The name of this language, in the language itself.
language-name = Español

## The menu bar

menu-about = Acerca de Pi GPUI
menu-check-for-updates = Buscar actualizaciones…
menu-settings = Ajustes…
menu-services = Servicios
menu-hide = Ocultar Pi GPUI
menu-hide-others = Ocultar otros
menu-show-all = Mostrar todo
menu-quit = Salir de Pi GPUI
menu-file = Archivo
menu-new-session = Nueva sesión
menu-close-session = Cerrar sesión
menu-reload-sessions = Recargar las sesiones del proyecto
menu-reload-all-sessions = Recargar todas las sesiones
menu-add-project = Añadir proyecto…
menu-search-sessions = Buscar en las sesiones…
menu-edit = Edición
menu-undo = Deshacer
menu-redo = Rehacer
menu-cut = Cortar
menu-copy = Copiar
menu-paste = Pegar
menu-select-all = Seleccionar todo
menu-find = Buscar…
menu-find-next = Buscar siguiente
menu-find-previous = Buscar anterior
menu-view = Visualización
menu-left-panel = Panel izquierdo
menu-right-panel = Panel derecho
menu-files = Archivos
menu-changes = Cambios
menu-session-tree = Árbol de la sesión
menu-change-model = Cambiar de modelo
menu-toggle-details = Expandir o contraer los detalles de los pasos
menu-bigger-text = Texto más grande
menu-smaller-text = Texto más pequeño
menu-default-text-size = Tamaño de texto predeterminado
menu-enter-full-screen = Pantalla completa
menu-window = Ventana
menu-minimize = Minimizar
menu-zoom = Zoom

## The title bar

titlebar-working = Trabajando
titlebar-ready = Listo
titlebar-stopped = Detenido
titlebar-settings = Ajustes
titlebar-search = Buscar
titlebar-session-tree = Árbol de la sesión
titlebar-collapse-step-details = Contraer los detalles de los pasos
titlebar-expand-step-details = Expandir los detalles de los pasos
titlebar-settings-and-more = Ajustes y más
titlebar-left-panel = Panel izquierdo
titlebar-right-panel = Panel derecho
titlebar-downloading = Descargando { $version }
titlebar-restart-to-update = Reiniciar para actualizar
titlebar-downloaded = Pi GPUI { $version } descargado
titlebar-dismiss = Descartar
titlebar-minimize = Minimizar
titlebar-restore = Restaurar
titlebar-maximize = Maximizar
titlebar-close = Cerrar

## The side panels

panel-projects = Proyectos
panel-files = Archivos
panel-changes = Cambios

## Tabs and the sidebar

hub-empty-no-projects = Añade una carpeta de proyecto para empezar
hub-empty-no-session = Elige una sesión a la izquierda o empieza una nueva
hub-add-project = Añadir proyecto
hub-new-session = Nueva sesión
hub-close-question = ¿Cerrar «{ $title }»?
hub-close-about = pi sigue trabajando en esta sesión. Al cerrarla se detiene el trabajo. La sesión se conserva.
hub-close = Cerrar
hub-stop-pi = Detener pi
hub-stop-question = ¿Detener pi en «{ $title }»?
hub-stop = Detener
hub-cancel = Cancelar
hub-projects-not-saved = No se pudo guardar la lista de proyectos: { $error }
hub-close-all-sessions = Cerrar todas las sesiones
hub-settings = Ajustes
hub-close-settings = Cerrar los ajustes
hub-close-session = Cerrar sesión
hub-close-file = Cerrar archivo
hub-search-sessions = Buscar en las sesiones
# The menu of a side panel.
hub-move-to-the-left = Mover a la izquierda
hub-move-to-the-right = Mover a la derecha
hub-hide-panel = Ocultar el panel
hub-check-for-updates = Buscar actualizaciones
hub-about = Acerca de Pi GPUI
hub-quit = Salir
hub-reload-project = Recargar las sesiones de este proyecto
hub-remove-while-running = Hay trabajo en curso: deténlo primero
hub-remove-project = Quitar de la lista
hub-hide-hidden-sessions = Ocultar las sesiones ocultas
hub-no-sessions-yet = Todavía no hay sesiones
hub-loading-sessions = Cargando sesiones…
# The "…" button on a session of the sidebar.
hub-more = Más
# The eye button on a session of the sidebar.
hub-show-hidden-toggle = Mostrar
hub-hide-toggle = Ocultar
hub-move-to-trash = Mover a la papelera
hub-rename = Cambiar nombre
hub-show-session = Mostrar la sesión
hub-hide-session = Ocultar la sesión
hub-delete-menu = Eliminar…
hub-session-name = Nombre de la sesión
hub-pi-not-ready = pi todavía no está listo; inténtalo de nuevo en un momento.
# { $holder } is the name of another program, or the text of hub-another-app.
hub-rename-open-elsewhere = Esta sesión está abierta en { $holder }. Cámbiale el nombre allí o ciérrala primero.
hub-could-not-rename = No se pudo cambiar el nombre de la sesión: { $error }
hub-close-all-about = Al cerrar se detiene el trabajo. Las sesiones se conservan.
hub-close-all = Cerrar todas
hub-delete-question = ¿Eliminar «{ $title }»?
hub-delete-about = El archivo de la sesión va a la papelera, así que todavía se puede recuperar de allí.
hub-delete-confirm = Eliminar
hub-delete-open-elsewhere = Esta sesión está abierta en { $holder }. Ciérrala allí primero.
hub-could-not-delete = No se pudo eliminar la sesión: { $error }
hub-hidden-sessions = { $count ->
    [one] { $count } sesión oculta
   *[other] { $count } sesiones ocultas
}
hub-close-all-question = { $count ->
    [one] pi está trabajando en una sesión. ¿Cerrar todas de todos modos?
   *[other] pi está trabajando en { $count } sesiones. ¿Cerrar todas de todos modos?
}

## Notices and questions of the window

hub-up-to-date = Pi GPUI { $version } está actualizado.
hub-update-ready = Pi GPUI { $version } está listo: usa «Reiniciar para actualizar» en la barra de título.
hub-update-available = Pi GPUI { $version } está disponible: haz clic en el aviso al pie del panel izquierdo para ver los cambios y descargarlo.
hub-update-failed = No se pudo actualizar: { $error }
hub-updated = Actualizado a Pi GPUI { $version } (desde { $previous }).
hub-restart-question = pi sigue trabajando. ¿Reiniciar de todos modos?
hub-restart-about = El trabajo en curso se detiene; las sesiones se guardan.
hub-restart = Reiniciar
hub-reload = Recargar
hub-plugin-needs-session = Abre primero una sesión: el plugin no tiene dónde insertar el texto.
# A pi-gpui:// link that points to a folder that is gone.
hub-link-no-project = No se puede abrir { $url }: esa carpeta de proyecto no existe.
# The button of the folder picker.
hub-add = Añadir
hub-picker-failed = No se pudo abrir el selector de carpetas: { $error }
hub-project-still-running = Todavía hay trabajo en curso en «{ $project }». Detenlo antes de quitar el proyecto.
hub-add-a-project-first = Añade primero un proyecto.
hub-another-app = otra aplicación
hub-open-elsewhere = Esta sesión está abierta en { $holder }. Ciérrala allí primero: pi no protege un archivo de sesión de dos escritores a la vez.
hub-pi-being-checked = Todavía se está comprobando pi; inténtalo de nuevo en un momento.
hub-pi-not-ready-steps = pi no está listo: mira los pasos en el área principal.
hub-reload-question = { $count ->
    [one] pi está trabajando en una sesión. ¿Recargar de todos modos?
   *[other] pi está trabajando en { $count } sesiones. ¿Recargar de todos modos?
}
hub-reloaded = { $count ->
    [one] Se recargó { $count } sesión.
   *[other] Se recargaron { $count } sesiones.
}

## When pi is missing, too old or too new

setup-checking-pi = Comprobando pi…
# The chip at the bottom of the sidebar.
setup-chip-not-installed = pi no está instalado
setup-chip-did-not-start = pi no arrancó
setup-chip-update-needed = pi { $version } · necesita actualización
setup-chip-not-supported = pi { $version } · todavía no compatible
setup-install-title = Instala pi para empezar
setup-install-about = Pi GPUI es una ventana para el agente de programación pi. Instala pi una vez; tus modelos, extensiones y sesiones se comparten con la terminal.
setup-update-title = Actualiza pi
setup-update-about = Tienes instalado pi { $version }. Esta aplicación necesita pi { $needed } o posterior.
setup-newer-title = pi { $major }.{ $minor } es más nuevo que esta aplicación
setup-newer-about = Esta versión de Pi GPUI es compatible con pi { $major }.x. Una versión más nueva de la aplicación puede ser compatible con pi { $installed }.
setup-failed-title = No se pudo iniciar pi
setup-failed-about = Se encontró pi, pero `pi --version` no respondió.
setup-copy = Copiar
setup-check-again = Comprobar de nuevo
setup-checks-on-return = También se comprueba de nuevo al volver a la aplicación
# Above a command to copy.
setup-installer = Instalador
setup-npm = O con npm (Node.js 22.19+)
setup-pi-documentation = Documentación de pi
setup-unusual-place = ¿Está instalado en un sitio poco habitual? Pon su ruta en PI_EXECUTABLE y vuelve a abrir la aplicación.
setup-run-in-a-terminal = Ejecuta en una terminal
setup-update-with-npm = ¿Lo instalaste con npm? Ejecuta de nuevo el comando npm install.
setup-found = Encontrado { $program }
setup-check-for-updates = Buscar actualizaciones
setup-check-pi-again = Comprobar pi de nuevo
setup-found-version = Encontrado pi { $version } en { $program }
setup-error = Error
setup-needs-node = pi necesita Node.js 22.19 o posterior en el mismo PATH.

## Chat

chat-message-placeholder = Mensaje para pi…
# The name of a pasted picture in the message field.
attachment-image = Imagen { $number }
chat-link-checking = Comprobando { $session }
chat-link-open = Abrir { $session }
chat-link-project-missing = el proyecto { $project } no está en la barra lateral
chat-link-add-project = Esta sesión pertenece a { $folder }. Añade ese proyecto a la barra lateral para abrirla aquí.
chat-link-current = Esta es la sesión en la que estás
chat-new-session = Nueva sesión
chat-could-not-start = No se pudo iniciar { $program }: { $error }
chat-pi-is-not-connected = pi no está conectado
chat-unrecognized-line-from-pi = Línea de pi no reconocida: { $line }
chat-run-stopped = Trabajo detenido.
chat-retry = Reintento { $attempt }/{ $attempts }: { $error }
chat-retries-did-not-help = Los reintentos no sirvieron
chat-compaction-failed = La compactación falló
chat-extension-error = Error de la extensión { $extension }: { $error }
chat-unknown-error = error desconocido
chat-go-back-not-in-tree = No se pudo ir allí: este mensaje no está en el árbol de la sesión de pi.
# What /session prints. { $context } is one of the two lines after this one.
chat-info =
    Sesión: { $file }
    Mensajes: { $from_you } tuyos, { $answers } respuestas, { $tool_calls } llamadas a herramientas.
    Tokens: { $input } de entrada, { $output } de salida, { $cache_read } leídos de la caché.
    Coste: ${ $cost }.
    { $context }
chat-info-not-saved = todavía sin guardar
chat-info-context = Contexto: { $tokens } de { $window } ({ $percent }%).
chat-info-context-unknown = Contexto: se sabrá tras la siguiente respuesta.
chat-copied-the-last-answer = Última respuesta copiada.
chat-nothing-to-copy = Todavía no hay ninguna respuesta que copiar.
chat-exported-to = Exportado a { $path }
chat-wait-to-clone = Espera a que pi esté libre y luego clona.
chat-name-usage = Uso: /name <nuevo nombre de la sesión>
chat-wait-to-compact = Espera a que pi termine y luego compacta.
chat-wait-to-move = Espera a que pi esté libre y luego muévete por el árbol.
chat-move-needs-extension = Para moverse por el árbol hace falta la extensión de pi de la aplicación, y no se pudo escribir en la carpeta de datos de la aplicación.
chat-fork-not-a-point = No se pudo bifurcar: pi no considera este mensaje un punto de bifurcación.
chat-fork-cancelled = Una extensión canceló la bifurcación.
chat-search-models = Buscar modelos…
chat-unknown-status = estado desconocido
chat-pi-exited = pi terminó ({ $status }).
chat-status-forking = Bifurcando…
chat-status-moving = Moviéndose por el árbol de la sesión…
chat-status-compacting = Compactando el contexto…
chat-status-loading = Cargando el historial…
chat-status-sending = Enviando…
chat-status-waiting = Esperando tu respuesta…
chat-status-running = Ejecutando { $tool }…
chat-status-writing = Escribiendo…
chat-status-thinking = Pensando…
chat-status-working = Trabajando…
chat-model = Modelo
chat-restart-pi = Reiniciar pi
chat-steering-message = Mensaje de guía
chat-live-log = Registro en vivo
chat-full-log = Registro completo
chat-summary-branch = Resumen de la rama que dejaste
chat-summary-compacted = Contexto compactado
chat-summary-stopped = Compactación detenida
chat-summary-failed = La compactación falló: { $reason }
chat-summary-tokens = { $before } → { $after } tokens
chat-summary-from-tokens = desde { $before } tokens
chat-fork-from-this-message = Bifurcar desde este mensaje
chat-fork-after-this-turn = Bifurcar después de este turno
chat-go-back-to-message = Volver y editar este mensaje
chat-go-back-to-this-answer = Volver a esta respuesta
chat-loading-models = Cargando modelos…
chat-no-models-match = Ningún modelo coincide
chat-thinking-level = Razonamiento
chat-change-model = Cambiar de modelo
chat-to-stop = para detener
# Next to the keys, like "to stop": the message waits until pi is done.
chat-to-queue = para encolar
chat-steer-the-run = Guiar el trabajo
chat-queued-header = En cola ({ $count })
# After a run was stopped or failed: nothing is sent by itself until then.
chat-queue-held = En cola ({ $count }), se envía después de tu próximo mensaje
chat-queue-steer-now = Redirigir ahora
chat-queue-send-now = Enviar ahora
chat-queue-edit = Editar mensaje en cola
chat-queue-remove = Quitar de la cola
chat-send = Enviar
chat-bash-already-running = Ya hay un comando de shell en ejecución. Pulsa Esc para detenerlo primero.
chat-bash-cancelled = Comando cancelado.
chat-bash-exit-code = Finalizado con código { $code }
chat-run-shell-command = Ejecutar comando de shell
chat-shell-input = Comando de shell, pi ve la salida
chat-shell-input-private = Comando de shell, pi no lo ve
chat-stop = Detener
chat-compact-context = Compactar el contexto
chat-attach-files = Adjuntar archivos o carpetas
chat-attach-prompt = Adjuntar
chat-loading-session-history = Cargando el historial de la sesión…
chat-ready = Listo
# $key is the key that sends, like "Enter" or "⌘↩".
chat-empty-hint = Describe una tarea abajo. { $key } se la envía a pi.
chat-provider-error = Error del proveedor
chat-response-interrupted = Respuesta interrumpida.
chat-hide-output = Ocultar la salida
chat-show-output = Mostrar la salida
chat-hide-details = Ocultar detalles
chat-show-details = Mostrar detalles
chat-show-in-full = Mostrar completo
chat-hide-summary = Ocultar el resumen
chat-show-summary = Mostrar el resumen
chat-hide-thought = Ocultar el razonamiento
chat-show-thought = Mostrar el razonamiento
chat-open-file = Abrir archivo
# Under the first lines of a tool's output.
chat-more-lines = { $count ->
    [one] … { $count } línea más
   *[other] … { $count } líneas más
}
# Above the last lines of a tool's output.
chat-earlier-lines = { $count ->
    [one] … { $count } línea anterior
   *[other] … { $count } líneas anteriores
}
# How fast an answer was written: "48 tok/s", "1.2k tokens in 25.7 s".
chat-speed-rate = { $rate } tok/s
chat-speed-detail = { $tokens } tokens en { $seconds } s
chat-copy-code = Copiar código
chat-copy-as-markdown = Copiar como Markdown
chat-copy-message = Copiar mensaje
# Inside "Retry 2/3: …" when pi gives no reason.
chat-provider-error-short = error del proveedor

## Chat: the command menu, the session tree and the context ring

chat-select = Elegir
chat-complete = Completar
chat-run = Ejecutar
chat-add-the-skill = Añadir el skill
chat-add-the-file = Añadir el archivo
chat-loading-files = Cargando archivos…
chat-close = Cerrar
chat-loading-the-session-tree = Cargando el árbol de la sesión…
chat-tree-empty = Aquí no hay nada todavía: envía primero un mensaje.
chat-your-message = Tu mensaje
chat-answer = Respuesta
chat-compaction-summary = Resumen de la compactación
chat-branch-summary = Resumen de la rama
chat-session-tree = Árbol de la sesión
# Under the title: "12 entries, 2 branch points".
chat-tree-summary = { $entries ->
    [one] { $entries } entrada
   *[other] { $entries } entradas
}, { $branches ->
    [0] sin ramas
    [one] { $branches } punto de bifurcación
   *[other] { $branches } puntos de bifurcación
}
chat-move = Mover
chat-branches = Ramas
chat-go-here = Ir aquí
chat-go-here-summarize = Ir aquí y resumir la rama que dejas
chat-fork-into-a-new-session = Bifurcar en una nueva sesión
chat-context-compacted = Contexto compactado
chat-branch-summary-of = Resumen de la rama: { $text }
# Who wrote an entry of the tree.
chat-tree-you = Tú
# A mark on the entry of the tree the session is at.
chat-tree-current = actual
chat-context-used = Contexto usado al { $percent }%
chat-context-usage = Uso del contexto
chat-context-used-of = { $percent }% usado · { $tokens } / { $window } tokens
chat-context-known-later = Se sabrá tras la siguiente respuesta · { $window } tokens
chat-unknown-for-this-model = Desconocido para este modelo
chat-compacts-automatically-at = Se compacta automáticamente al { $percent }%
chat-automatic-compaction-is-off = La compactación automática está desactivada
chat-context-window = Ventana de contexto
chat-last-turn = Último turno
chat-cache-share = { $percent }% de la caché
chat-expires-in = Caduca en
# Instead of the time left, in "Expires in".
chat-cache-expired = caducada
chat-prompt-cache = Caché del prompt
chat-plan-limits = Límites del plan
# { $time } is one of the "until" texts below: "3 hr 25 min".
chat-resets-in = se reinicia en { $time }
# { $limit } is one of the "limit" texts below: "weekly limit".
chat-limit-used = { $percent }% del { $limit }
chat-last-answer = Última respuesta
chat-speed = Velocidad
chat-written = Escrito
chat-this-session = Esta sesión
chat-input-output = Entrada / salida
chat-cache-read-write = Caché: lectura / escritura
chat-cost = Coste
chat-subscription = Suscripción

## Chat: the commands after "/"

# Where a command of the menu comes from, shown next to it.
slash-source-app = aplicación
slash-source-extension = extensión
slash-source-prompt = prompt
slash-source-skill = skill
# What a command takes after its name: square brackets when it also runs
# without it.
slash-arguments-instructions = [instrucciones]
slash-arguments-provider = [proveedor]
slash-arguments-name = <nombre>
slash-compact = Resumir el historial anterior para liberar contexto
slash-tree = Ver el árbol de la sesión y moverse a otro punto
slash-fork = Bifurcar una sesión nueva desde uno de tus mensajes (abre el árbol)
slash-clone = Copiar esta sesión en una nueva
slash-model = Cambiar de modelo
slash-login = Iniciar sesión de pi en un proveedor de modelos
slash-logout = Cerrar sesión de pi en un proveedor de modelos
slash-new = Empezar una sesión nueva
slash-name = Cambiar el nombre de esta sesión
slash-session = Mostrar información, uso y coste de la sesión
slash-copy = Copiar la última respuesta
slash-export = Exportar la sesión a HTML

## Chat: a question from pi or a plugin

# In the message field while a question waits for typed text.
dialog-answer-placeholder = Escribe tu respuesta. Enter la envía, Esc cancela.
dialog-yes = Sí
dialog-no = No
dialog-answer-below = Responde en el campo de mensaje de abajo
dialog-empty-answer = (respuesta vacía)
dialog-cancelled = Cancelado
dialog-closed = Ya no se espera una respuesta
# What the keys under a question do: "↑↓ choose", "Enter answer", "Esc cancel".
dialog-key-choose = elegir
dialog-key-answer = responder
dialog-key-send = enviar
dialog-key-cancel = cancelar
dialog-or-type = o escribe abajo el número o tu propia respuesta
dialog-pi-is-asking = pi pregunta
dialog-pi-asked = pi preguntó

## Chat: the full output of a command

log-lines = { $count ->
    [one] { $count } línea
   *[other] { $count } líneas
}
log-loading = Cargando el registro completo…
log-file-gone = El registro completo ya no está ({ $error }); esto es lo que informó pi.
log-showing-the-end = Se muestran los últimos 16 MB; hay { $megabytes } MB más en el archivo de registro.
log-live = En vivo: la salida más reciente (pi envía hasta 2000 líneas o 50 KB). El registro completo se abre aquí cuando termina el comando.
log-cut-and-gone = pi recortó esta salida y su archivo de registro completo ya no está.
log-no-output-yet = Todavía no hay salida…
log-no-output = Sin salida.
log-copy-the-log = Copiar el registro
log-call = Llamada
log-output = Salida
log-copy-the-call = Copiar la llamada
log-open-in-editor = Abrir en el editor
log-close = Cerrar

## Chat: links to other sessions in a tool call

# A short reason next to a link that cannot be opened, then the long one for
# its tooltip.
link-file-not-found = archivo no encontrado
link-file-not-found-long = { $file } no existe.
link-unreadable = no se puede leer
link-unreadable-long = No se puede leer { $file }: { $error }.
link-not-a-session = no es una sesión de pi
link-not-a-session-long = { $file } no es un archivo de sesión de pi.

## Plugins

plugin-show = Mostrar
plugin-hide = Ocultar
plugin-cancel = Cancelar
# What the keys under a plugin's question do: "Enter submit", "Esc cancel".
plugin-key-submit = enviar
plugin-key-next = siguiente
plugin-key-cancel = cancelar
plugin-key-move = mover
plugin-key-toggle = alternar
plugin-key-pick = elegir
# Under a field for a secret such as an API key.
plugin-secret-note = Va al plugin, no al modelo ni al chat
plugin-next = Siguiente
plugin-back = Atrás
# On a view a plugin draws in a tool call, such as a game.
plugin-playing-elsewhere = Se está ejecutando en un mensaje más reciente
plugin-release-keyboard = Esc para soltar el teclado
plugin-click-to-play = Haz clic para jugar
plugin-starting = Iniciando { $title }…
plugin-type-your-answer = Escribe tu respuesta
plugin-other = Otro
plugin-already-loaded = El plugin { $id } ya está cargado; se omitió la copia de { $folder }.
plugin-not-loaded = Plugins no cargados: { $errors }
plugin-input = Entrada
plugin-secret-placeholder = Pega o escribe el valor
plugin-submit = Enviar
plugin-unavailable = El plugin «{ $name }» no está disponible: { $error }
plugin-no-messages = El plugin «{ $name }» no acepta mensajes: { $error }
plugin-could-not-start = No se pudo iniciar el plugin «{ $name }»: { $error }
plugin-stopped = El plugin «{ $name }» se detuvo con un error. { $details }

## Search in sessions

search-placeholder = Buscar en las sesiones…
search-match-case = Distinguir mayúsculas
search-match-whole-words = Palabras completas
search-use-regular-expression = Usar expresión regular
search-invalid-regular-expression = Expresión regular no válida: { $error }
search-about = Busca en lo que escribiste y en lo que respondió pi, en las sesiones de todos los proyectos de la barra lateral. La salida de las herramientas no se busca.
search-no-matches = Sin coincidencias
# { $matches } and { $sessions } are numbers that pick the form; { $shown } is
# { $matches } written for reading: "1,204".
search-found = { $matches ->
    [one] { $shown } coincidencia
   *[other] { $shown } coincidencias
} en { $sessions ->
    [one] { $sessions } sesión
   *[other] { $sessions } sesiones
}
# { $found } is the text above.
search-found-truncated = { $found }. Se paró en { $limit }: acota la búsqueda para ver el resto
search-matches = { $matches ->
    [one] { $shown } coincidencia
   *[other] { $shown } coincidencias
}
search-searching = Buscando
search-more-lines = Hay más líneas que coinciden en esta sesión; ábrela para verlas.
# The title of the search.
search-title = Buscar en las sesiones
search-close-search = Cerrar la búsqueda
search-regex-too-big = la expresión regular es demasiado grande
search-untitled-session = Sesión sin título

## Find in the session (⌘F): a bar over the messages

find-placeholder = Buscar en esta sesión…
find-no-matches = Sin coincidencias
find-previous = Coincidencia anterior
find-next = Coincidencia siguiente
find-close = Cerrar

## The Changes panel

changes-modified = Modificado
changes-added = Añadido
changes-deleted = Eliminado
changes-renamed = Renombrado
changes-untracked = Sin seguimiento
changes-renamed-from = Renombrado desde { $path }
# Above the list: "3 files  +12 −4".
changes-files = { $count ->
    [one] { $count } archivo
   *[other] { $count } archivos
}
changes-more-lines = { $count ->
    [one] { $count } línea más sin mostrar
   *[other] { $count } líneas más sin mostrar
}
changes-binary-file = Archivo binario
changes-no-text-changes = Sin cambios de texto
changes-no-session = Abre una sesión para ver los cambios de su proyecto.
changes-reading-git-diff = Leyendo git diff…
changes-not-a-repository = Este proyecto no es un repositorio git.
changes-git-diff-failed = git diff falló: { $error }
changes-none = No hay cambios respecto a HEAD.
changes-title = Árbol de trabajo respecto a HEAD
changes-refresh = Actualizar
changes-unified = Unificado
changes-split = Dividido
changes-split-needs-room = El panel es demasiado estrecho para dos columnas
changes-could-not-run-git = no se pudo ejecutar git: { $error }
changes-git-exited-with = git terminó con { $status }
changes-review-add-comment = Añadir comentario de revisión en esta línea
changes-review-clear = Borrar todos los comentarios
changes-review-comment-placeholder = Escribe un comentario de revisión para el agente…
changes-review-count =
    { $count ->
        [one] 1 comentario de revisión
       *[other] { $count } comentarios de revisión
    }
changes-review-delete = Eliminar comentario
changes-review-edit = Editar comentario
changes-review-save = Guardar
changes-review-send = Enviar al agente

## The Files panel

files-reveal-in-finder = Mostrar en el Finder
files-show-in-file-manager = Mostrar en el gestor de archivos
files-no-session = Abre una sesión para ver los archivos de su proyecto.
files-could-not-read = No se pudo leer la carpeta: { $error }
files-empty = Esta carpeta está vacía.
files-refresh = Actualizar
files-open-in-editor = Abrir en el editor
files-add-to-message = Añadir al mensaje
files-copy-relative-path = Copiar la ruta relativa

## The file viewer

file-loading = Cargando…
file-empty = Este archivo está vacío.
file-binary = Archivo binario, no se muestra aquí.
file-too-large = Este archivo es mayor que { $megabytes } MB y es demasiado grande para mostrarlo aquí.
file-read-failed = No se pudo leer el archivo: { $error }
file-image-failed = No se pudo mostrar la imagen: { $error }
file-image-too-large = Esta imagen es demasiado grande para mostrarla aquí.
file-preview = Vista previa
file-source = Código
file-wrap = Ajuste
file-wrap-hint-on = Las líneas largas se ajustan
file-wrap-hint-off = Las líneas largas se desplazan horizontalmente
file-edit = Editar
file-edit-hint = Editar este archivo
file-edit-too-large = Los archivos de más de 100 KB no se pueden editar aquí
file-edit-not-utf8 = Aquí solo se puede editar texto UTF-8
file-edit-done = Listo
file-save = Guardar
file-save-hint = Guardar el archivo
file-save-failed = No se pudo guardar: { $error }
file-unsaved = Cambios sin guardar
file-disk-changed = El archivo cambió en el disco desde que empezaste a editarlo.
file-disk-gone = El archivo se eliminó del disco. Tu texto sigue aquí.
file-disk-load = Cargar el archivo
file-disk-overwrite = Sobrescribir
file-close-dirty-question = ¿Guardar los cambios en { $name }?
file-close-dirty-about = Si no los guardas, se perderán.
file-close-discard = No guardar
file-changes-count = ±{ $count }
file-changes-count-hint = Ir al siguiente cambio desde HEAD
file-find-placeholder = Buscar en este archivo…
file-find-count = { $current } de { $total }
file-find-count-more = { $current } de { $total }+
# { $count } is a number that picks the form; { $shown } is { $count }
# written for reading: "1,204".
file-status-lines = { $count ->
    [one] { $shown } línea
   *[other] { $shown } líneas
}
file-status-chars = { $count ->
    [one] { $shown } carácter
   *[other] { $shown } caracteres
}
file-status-eol-mixed = finales de línea mixtos
# The size of the file in the footer of a file tab. { $size } is the number
# in that unit: "512", "1.5".
file-status-bytes = { $size } B
file-status-kilobytes = { $size } KB
file-status-megabytes = { $size } MB
file-status-gigabytes = { $size } GB

## Settings

settings-no-such-theme = No hay ningún tema «{ $name }» en la carpeta de temas; se usa la apariencia del sistema.
settings-could-not-save = no se pudo guardar: { $error }
settings-not-an-object = el archivo debe contener un único objeto JSON
settings-theme-file-empty = "themes" no tiene temas
settings-theme-needs-background = necesita un color "background" (o "style": {"{"}"editor.background"{"}"})
# A value typed into a setting of a plugin. { $setting } is its title.
settings-does-not-fit = «{ $text }» no sirve para { $setting }.
settings-theme-not-loaded = Tema no cargado: { $error }
settings-width-standard = Normal
settings-width-wide = Ancho
settings-width-full = Completo
settings-new-theme = Nuevo tema
settings-could-not-create-a-theme = No se pudo crear un tema: { $error }
settings-open-the-themes-folder = Abrir la carpeta de temas
# The buttons around a text size.
settings-smaller = Más pequeño
settings-larger = Más grande
settings-title = Ajustes
settings-about = Se guardan en { $file }. El archivo manda: edítalo a mano o deja que un agente lo cambie, y la aplicación lo aplica al guardar.
settings-open-settings-json = Abrir settings.json
settings-file-unreadable = No se pudo leer settings.json, siguen vigentes los ajustes anteriores: { $error }
settings-model-providers = Proveedores de modelos
settings-language = Idioma
settings-language-about = El idioma de la interfaz. Sistema sigue los idiomas de tu dispositivo. Lo que escriben pi y el modelo se queda como está.
# The first choice of the language: follow the system.
settings-language-system = Sistema
settings-your-languages = Tus idiomas
settings-your-languages-about = Archivos Fluent en { $folder }. Un archivo con el nombre de un idioma nuevo, como de.ftl, lo añade; uno con el nombre de un idioma de arriba cambia sus textos. Los cambios se aplican al guardar.
settings-new-language = Nuevo idioma
settings-could-not-create-a-language = No se pudo crear un archivo de idioma: { $error }
settings-open-the-languages-folder = Abrir la carpeta de idiomas
settings-appearance = Apariencia
settings-theme-palette = Paleta del tema
settings-theme-palette-about = Colores integrados para la interfaz y el código.
settings-theme-mode = Modo del tema
settings-mode-system = Sistema
settings-mode-light = Claro
settings-mode-dark = Oscuro
settings-theme-mode-about = Sistema sigue la apariencia clara u oscura de tu dispositivo.
settings-your-themes = Tus temas
settings-your-themes-about = Archivos JSON en { $folder }. Bastan seis colores; los temas de Zed también funcionan. Los cambios se aplican al guardar.
settings-chat-width = Ancho del chat
settings-chat-width-about = Los mensajes y el campo de mensaje miden como mucho { $width } px de ancho. Otro ancho se puede poner en settings.json.
settings-chat-width-full-about = Los mensajes y el campo de mensaje usan todo el ancho de la ventana.
settings-scrollbar = Barras de desplazamiento
settings-scrollbar-about = Sistema sigue a tu dispositivo: en macOS, el ajuste «Mostrar barras de desplazamiento»; en Windows y Linux, siempre visibles.
settings-scrollbar-system = Sistema
settings-scrollbar-always = Siempre
settings-scrollbar-never = Nunca
settings-file-tabs = Pestañas de archivos
settings-file-tabs-about = Dónde se abren los archivos del panel Archivos.
settings-file-tabs-tabs = Pestañas
settings-file-tabs-pane = Panel lateral
settings-send-key = Enviar mensajes con
settings-send-key-about = «Como en pi» usa las teclas de keybindings.json en la carpeta de pi. Con la combinación, Enter empieza una línea nueva.
settings-send-key-pi = Como en pi
settings-status-bar = Barra de estado
settings-status-bar-about = La barra inferior con el modelo, su contexto y los límites de tu plan.
settings-status-bar-show = Mostrar
settings-status-bar-hide = Ocultar
settings-fonts = Tipos de letra
settings-interface-font = Letra de la interfaz
settings-interface-font-about = Familia tipográfica de toda la interfaz. ".SystemUIFont" es la del sistema.
settings-interface-size = Tamaño de la interfaz
settings-interface-size-about = Agranda o reduce la interfaz: su texto, iconos, filas y botones. Los mensajes y el código conservan sus propios tamaños.
settings-message-size = Tamaño de los mensajes
settings-message-size-about = Tamaño del texto de tus mensajes y de las respuestas del agente.
settings-code-font = Letra del código
settings-code-font-about = Familia tipográfica de los bloques de código, la salida de las herramientas y el código en línea.
settings-code-size = Tamaño del código
settings-code-size-about = Tamaño del texto de los bloques de código en los mensajes y de los archivos abiertos.
settings-updates = Actualizaciones
settings-auto-update = Actualizaciones de la aplicación
settings-auto-update-about = «Automático» descarga una versión nueva en segundo plano y tú reinicias cuando quieras. «Preguntar antes» avisa de que hay una y la descarga cuando haces clic. «Desactivado» solo busca cuando usas «Buscar actualizaciones», y también pregunta antes.
settings-auto-update-auto = Automático
settings-auto-update-ask = Preguntar antes
settings-auto-update-off = Desactivado

## Settings: logging pi in to a model provider

login-filter-placeholder = Buscar un proveedor…
login-pi-is-not-ready-yet = pi todavía no está listo.
login-your-answer = Tu respuesta
login-could-not-start-pi = No se pudo iniciar pi: { $error }
login-done = pi ya puede usar { $provider }.
login-done-reloaded = pi ya puede usar { $provider }. Se recargaron las sesiones abiertas.
login-done-reload-later = pi ya puede usar { $provider }. Recarga las sesiones (⌘⇧R) cuando termine el trabajo, para que también lo usen.
login-could-not-answer-pi = No se pudo responder a pi: { $error }
login-logged-out = Sesión cerrada en { $provider }. Las sesiones abiertas lo siguen usando hasta que se recarguen (⌘⇧R).
login-about = Inicia sesión de pi en un proveedor con una cuenta o una clave API, como /login en la terminal de pi. pi hace el inicio de sesión y guarda las credenciales en { $file }; la aplicación nunca las lee.
login-asking-pi-about-providers = Preguntando a pi por los proveedores
login-could-not-list-providers = No se pudieron listar los proveedores: { $error }
# How a provider that is ready got its credentials.
login-how-account = cuenta
login-how-api-key = clave API
login-how-stored = credenciales guardadas
login-how-environment = entorno o models.json
login-no-provider-yet = pi todavía no tiene ningún proveedor configurado.
login-ready = Listos
# Before the row of provider buttons.
login-log-in-to = Iniciar sesión en
login-more-providers = y { $count } más: escribe para encontrarlos
login-no-provider-matches = Ningún proveedor coincide. pi muestra aquellos en los que puede iniciar sesión.
login-logging-in-to = Iniciando sesión en { $provider }
login-logged-in-to = Sesión iniciada en { $provider }
login-cancelled = Inicio de sesión en { $provider } cancelado
login-did-not-finish = El inicio de sesión en { $provider } no terminó
login-open-in-the-browser = Abrir en el navegador
login-log-out = Cerrar sesión
login-send = Enviar
login-use-an-api-key-instead = Usar una clave API
login-cancel = Cancelar
login-close = Cerrar
login-could-not-run-pi = no se pudo ejecutar pi: { $error }
login-no-provider-list = pi no listó sus proveedores
login-logout-failed = pi auth logout falló

## pi's version, and updates of pi and its extensions

piup-not-tested-tooltip = Esta aplicación se probó con pi hasta { $major }.{ $minor }.x. Debería funcionar; busca actualizaciones de la aplicación.
piup-works = Funciona con esta versión de Pi GPUI.
piup-not-tested = Todavía sin probar con esta aplicación (probada hasta { $major }.{ $minor }.x). Debería funcionar; si algo falla, busca actualizaciones de la aplicación.
piup-too-new = Esta aplicación es compatible con pi { $major }.x. Actualiza primero Pi GPUI o espera una versión compatible con pi { $latest }.
piup-title = actualización de pi
piup-update-pi = Actualizar pi
piup-updating-pi-to = Actualizando pi a { $latest }
piup-check-for-app-updates = Buscar actualizaciones de la aplicación
piup-updating-package = Actualizando { $package }
piup-update = Actualizar
piup-extension-updates = Actualizaciones de extensiones
# After an update. { $label } is one of the "Updating …" texts above.
piup-done = { $label }: hecho.
piup-done-reloaded = { $label }: hecho. Se recargaron las sesiones abiertas.
# Some sessions were reloaded; these were not, because pi is working in them.
piup-done-reload = { $label }: hecho. Las sesiones en las que pi está trabajando mantienen la versión anterior hasta que las recargues (⌘⇧R).
piup-failed = { $label }: falló: { $error }
# The button next to the pi version, and how its check ended.
piup-check = Buscar actualizaciones de pi y las extensiones
piup-checking = Comprobando…
piup-up-to-date = pi y las extensiones están actualizados.
piup-check-failed = No se pudieron buscar actualizaciones: { $error }
# In the title bar, when extensions have updates.
piup-extensions = { $count ->
    [one] { $count } extensión
   *[other] { $count } extensiones
}
piup-update-all = Actualizar las { $count }
piup-updating-extensions = { $count ->
    [one] Actualizando { $count } extensión
   *[other] Actualizando { $count } extensiones
}

appup-available = Pi GPUI { $version } está disponible
appup-title = Actualización de Pi GPUI
appup-about = Se descarga en segundo plano. Cuando esté lista, aparecerá «Reiniciar para actualizar» en la barra de título.
appup-download = Descargar
appup-see-changes = Ver los cambios

## Running pi

pi-not-found = No se encontró pi. Instala pi o pon su ruta en PI_EXECUTABLE.
pi-version-unreadable = No se pudo leer la versión de { $program }: { $details }
pi-too-old = El pi instalado { $version } ({ $program }) es demasiado antiguo: esta aplicación necesita pi { $needed } o posterior. Actualiza pi y vuelve a abrir la aplicación.
pi-too-new = El pi instalado { $version } ({ $program }) es una versión mayor nueva: esta aplicación es compatible con pi { $major }.x. Busca actualizaciones de la aplicación.
# A setup names a pi that is not there.
pi-no-such-file = ese archivo no existe
pi-could-not-run-pi = no se pudo ejecutar pi: { $error }
pi-update-failed = pi update falló
pi-unexpected-output = salida inesperada `{ $output }`
pi-exited-with = terminó con { $status }
pi-timed-out = se agotó el tiempo y no se pudo detener: { $error }
pi-no-answer = sin respuesta en { $seconds } s
pi-exited-before-rename = pi terminó antes de cambiar el nombre de la sesión
pi-rename-failed = no se pudo cambiar el nombre
pi-process-stopped = el proceso se detuvo
pi-process-no-input = el proceso no acepta entrada

## Updating the app

update-not-in-dev-build = las actualizaciones funcionan en la aplicación instalada, no en una compilación de desarrollo
update-download-gone = la actualización descargada ya no está; se volverá a descargar
update-could-not-restart = no se pudo reiniciar para actualizar: { $error }
update-app-not-found = no se encontró la aplicación para volver a abrirla: { $error }
update-could-not-relaunch = no se pudo volver a abrir: { $error }; abre la aplicación de nuevo
update-unexpected-answer = respuesta inesperada de GitHub: { $error }
update-could-not-run-curl = no se pudo ejecutar curl: { $error }
update-rate-limited = GitHub limita por ahora las comprobaciones de actualizaciones desde esta red. La aplicación lo volverá a intentar más tarde por sí sola.
update-github-did-not-answer = GitHub no respondió: { $error }
update-no-home = no hay carpeta personal
update-no-app-inside = la descarga no contiene ninguna aplicación
update-wrong-app = la descarga no es Pi GPUI { $version } ({ $identifier } { $found })
update-cannot-write-move = no se pudo escribir junto a la aplicación en { $folder } ({ $error }); mueve la aplicación a una carpeta en la que puedas escribir
update-app-does-not-run = la descarga no contiene una aplicación que funcione: { $error }
update-wrong-version = la descarga no es Pi GPUI { $version } ({ $found })
update-cannot-write = no se pudo escribir junto a la aplicación en { $folder } ({ $error })
update-could-not-replace = no se pudo reemplazar la aplicación: { $error }
update-could-not-install = no se pudo instalar la actualización: { $error }
update-app-has-no-name = la aplicación no tiene nombre
update-missing-key = a la descarga le falta { $key }
update-not-signed-by-developer = la actualización no está firmada por el desarrollador de Pi GPUI, así que no se instaló y se mantiene esta versión ({ $error })
update-not-signed = Pi GPUI { $version } no tiene firma, así que no se instaló y se mantiene esta versión. Una versión nueva recibe su firma cuando terminan todas sus compilaciones.
update-signature-not-valid = la firma de Pi GPUI { $version } no es válida, así que no se instaló y se mantiene esta versión
update-signature-other-version = la firma de Pi GPUI { $version } es de la versión { $found }, así que no se instaló y se mantiene esta versión
update-signature-other-file = la firma de la actualización no cubre { $file }, así que no se instaló y se mantiene esta versión
update-download-changed = la descarga no es el archivo que se firmó, así que no se instaló y se mantiene esta versión

## Deleting a session file

trash-failed = no se pudo mover el archivo a la papelera
trash-failed-recycle-bin = no se pudo mover el archivo a la papelera de reciclaje
trash-no-tool = no se encontró ninguna herramienta de papelera (instala gio, kioclient o trash-cli)

## Dates and durations

# { $month } is a number from 1 to 12.
month-short = { $month ->
    [1] ene
    [2] feb
    [3] mar
    [4] abr
    [5] may
    [6] jun
    [7] jul
    [8] ago
    [9] sept
    [10] oct
    [11] nov
   *[12] dic
}
# When a message was sent: "12 Nov 14:05", "12 Nov 2025 14:05" and, in the
# tooltip, "12 Nov 2025, 14:05:09".
time-this-year = { $day } { month-short } { $time }
time-other-year = { $day } { month-short } { $year } { $time }
time-full = { $day } { month-short } { $year }, { $time }
# How long ago a session was used, next to it in the sidebar: "now", "5m",
# "2h", "3d". Keep it short.
age-now = ahora
age-minutes = { $count } min
age-hours = { $count } h
age-days = { $count } d
# How long a tool ran: "850 ms", "4.2 s", "3 m 05 s".
duration-ms = { $ms } ms
duration-s = { $seconds } s
duration-m-s = { $minutes } min { $seconds } s
# The time left until a limit resets or the prompt cache expires.
until-under-a-minute = menos de un minuto
until-minutes = { $minutes } min
until-hours = { $hours } h { $minutes } min
until-days = { $days } d { $hours } h
# The limits of a subscription plan.
limit-weekly = límite semanal
limit-monthly = límite mensual
# In the bar at the bottom of the window; very little room.
status-limit-monthly = Mensual
status-limit-weekly = Semanal
status-limit-daily = Diario
status-limit-hours = { $hours } h
status-usage-context = Contexto { $percent }%
# In place of the cost: the model runs on this computer.
status-usage-local = Local
status-usage-tooltip = Haz clic para ver los detalles
limit-daily = límite diario
limit-hours = límite de { $hours } horas
limit-minutes = límite de { $minutes } minutos

## pi setups: a pi of its own for a project

setups-not-a-list = "pi_setups" tiene que ser una lista de configuraciones.
setups-no-name = La configuración { $number } de "pi_setups" no tiene "name" y se omitió.
setups-duplicate = Hay dos configuraciones llamadas «{ $name }»; se omitió la segunda.
setups-project-twice = { $project } aparece en las configuraciones «{ $first }» y «{ $second }»; se ejecuta en «{ $first }».
# pi is working in these projects, so their sessions were not restarted.
setups-reload-to-apply = La configuración de pi cambió para { $projects }. Recarga sus sesiones (⌘⇧R) cuando pi termine, para que la usen.
# The section of Settings.
setups-title = Configuraciones de pi
setups-about = Una configuración dice cómo se ejecuta pi para sus proyectos: qué pi y qué carpeta de agente, con sus propias cuentas, ajustes y extensiones. Un proyecto que no está en ninguna usa el pi predeterminado. Las variables y los argumentos de pi se ponen en settings.json.
# The pi found on the system, with its own agent folder.
setups-default = Predeterminada
# The menu of a project in the sidebar.
setups-menu-title = Ejecutar este proyecto con
setups-manage = Gestionar configuraciones…
setups-new = Nueva configuración
# The name a new setup gets.
setups-new-name = Configuración { $number }
setups-remove = Quitar la configuración
setups-field-name = Nombre
setups-field-agent-dir = Carpeta del agente
setups-field-pi = pi
# Shown in the empty pi field of a setup.
setups-field-pi-placeholder = El pi que se encuentra en el sistema
setups-projects = { $count ->
    [one] { $count } proyecto
   *[other] { $count } proyectos
}
# A setup also sets environment variables and arguments in settings.json.
setups-extras = Variables: { $variables }, argumentos: { $arguments }
# Above the list of model providers: whose accounts they are.
setups-providers-of = Cuentas de

## Setups on other machines

# Section on the Settings page: machines that run pi for the app, reached with ssh.
remote-title = Otros equipos
remote-about = pi se ejecuta en otro equipo y la aplicación se conecta a él por ssh. Si cierras la aplicación o pierdes la conexión, pi sigue trabajando allí. El acceso por ssh debe funcionar sin contraseña. En la primera conexión la aplicación pone un pequeño programa auxiliar en ~/.pi-gpui de ese equipo; para quitarlo, borra la carpeta.
remote-new = Añadir equipo

# What comes after "ssh": a name from ~/.ssh/config or user@address.
remote-field-host = Dirección para ssh
remote-field-pi-placeholder = el pi encontrado en ese equipo
remote-connected = Conectado a { $host }
remote-connecting = Conectando con { $host }…
remote-installing = Preparando { $host }…
remote-retry = Conectar de nuevo
remote-reload = Recargar pi y las sesiones abiertas en este equipo
remote-goes-on = pi sigue trabajando en { $host }. Lo indica el punto verde de la barra lateral; ahí también puedes detenerlo.
remote-add-project = Añadir proyecto
remote-no-projects = Aún no hay proyectos
remote-folder-placeholder = Carpeta en ese equipo
# The dialog that chooses a folder there. $name is the name of the setup.
remote-folder-title = Añadir un proyecto en { $name }
# In place of the version in the sidebar; very little room.
remote-no-pi = sin pi

# The panel of a machine, opened from its row in the sidebar.
machine-panel-open = Estado, sesiones y actualizaciones de este equipo
# Under a number: how many pi processes there do this.
machine-panel-working = Trabajando
machine-panel-asking = Te esperan
machine-panel-idle = Inactivas
machine-panel-system = Sistema
# Since when the machine is on; the value is one of the three times below.
machine-panel-uptime = Encendido desde hace
# Busy cores on average over the last minute.
machine-panel-load = Carga
machine-panel-load-of = { $load } de { $cores } núcleos
machine-panel-memory = Memoria usada
machine-panel-disk-free = Libre en disco
# An amount of memory or disk, like "8 GB of 16 GB".
machine-panel-of = { $part } de { $total }
machine-panel-days = { $days } d { $hours } h
machine-panel-hours = { $hours } h { $minutes } min
machine-panel-minutes = { $minutes } min
machine-panel-check = Buscar actualizaciones
machine-panel-reload = Recargar pi
machine-panel-old-helper = El programa auxiliar de este equipo es de una versión anterior de la aplicación. Se reemplaza cuando pulsas «Recargar pi» y aquí no hay nada trabajando.

remote-not-a-folder = Eso no es una carpeta.
remote-offline-title = Sin conexión con { $host }
remote-chip-offline = { $host }: sin conexión
remote-try-in-a-terminal = Pruébalo en un terminal
remote-setups-not-a-list = "remote_setups" debe ser una lista de configuraciones.
remote-setups-no-host = La configuración { $number } de "remote_setups" no tiene un "host" que ssh pueda usar, así que se omite.
remote-upload-failed = No se pudo copiar { $file } a { $host }: { $error }
remote-upload-folder = { $file } es una carpeta. A una sesión en otro equipo solo se le pueden adjuntar archivos.
remote-upload-too-big = { $file } es demasiado grande. Se pueden copiar a otro equipo archivos de hasta 100 MB.

# Above the message field while the connection is lost.
remote-chat-offline = Sin conexión. pi sigue trabajando en { $host }; conectando de nuevo…
remote-chat-sending = Enviando
remote-chat-cut-off = pi se detuvo mientras no había conexión, antes de terminar. Dile que continúe.

# $reason is a sentence from below or ssh's own words.
machine-not-connected = Sin conexión con { $host }: { $reason }
machine-no-answer = { $host } no responde.
machine-lost = Se perdió la conexión con { $host }.
machine-no-login = { $host } rechazó el acceso. ssh debe funcionar con una clave, sin contraseña.
machine-unknown-host-key = ssh aún no conoce la clave de { $host }. Conéctate una vez por ssh en un terminal y confírmala.
machine-no-ssh = No se pudo iniciar ssh: { $error }
machine-other-version = En { $host } sigue trabajando el programa auxiliar de otra versión. Actualiza la aplicación en ambos equipos.
machine-unknown-system = { $host } usa { $system }. La aplicación solo puede ejecutar pi allí en macOS y Linux (x86_64 y arm64).
machine-program-missing = A esta versión de la aplicación le falta el programa auxiliar para { $target }.
machine-install-failed = No se pudo iniciar el programa auxiliar en { $host }.
machine-pi-gone = pi se detuvo mientras no había conexión, por ejemplo porque se reinició el equipo. La sesión está guardada; recárgala para continuar.

# After "pi stopped": why.
machine-pi-taken = Esta sesión se abrió en otra ventana o en otro equipo.
machine-wrong-project = Este proyecto está en un equipo que ya no aparece en ninguna configuración.
pi-not-found-there = No se encontró pi en { $host }. Instálalo allí o indica su ruta en los ajustes.

# Workbench additions
settings-mention-color = Menciones de archivos
settings-mention-color-about = Color de resaltado para referencias de archivos con @ en los mensajes. Cualquier color hexadecimal puede configurarse en settings.json.
settings-mention-color-accent = Acento
settings-mention-color-blue = Azul
settings-mention-color-green = Verde
settings-mention-color-amber = Ámbar
settings-mention-color-purple = Púrpura
settings-mention-color-red = Rojo
chat-commands-and-skills = Comandos y habilidades (/)
chat-menu-clone = Clonar sesión
chat-menu-copy-last = Copiar última respuesta
chat-menu-export-html = Exportar HTML
chat-menu-session-info = Información de la sesión
chat-queue-followup = Encolar seguimiento
chat-shell-mode = Modo shell (!comando)
chat-shell-placeholder = Ejecutar un comando de shell en este proyecto…
chat-steer = Redirigir
notify-needs-input = Esperando tu respuesta
notify-needs-input-title = Esperando tu respuesta: { $title }
notify-run-finished = Respuesta finalizada
settings-behavior = Comportamiento
settings-notify-on-complete = Notificaciones al finalizar
settings-notify-on-complete-about = Enviar una notificación de escritorio cuando termine una ejecución o necesite tu entrada mientras la ventana no esté activa.
titlebar-session-actions = Acciones de la sesión
changes-ask-review = Pedir al agente que revise este archivo
changes-ask-review-all = Pedir al agente que revise todos los cambios
changes-branch = Rama actual: { $branch }
changes-commit = Confirmar
changes-commit-placeholder = Mensaje de commit…
changes-commit-staged = Confirmar ({ $count })
changes-commit-tooltip = Confirmar cambios preparados
changes-committed = Cambios confirmados.
changes-committed-hash = Confirmado { $hash }.
changes-discard = Descartar
changes-discard-confirm = ¿Descartar cambios sin confirmar en { $path }?
changes-discard-file = Descartar cambios
changes-none-staged = Nada preparado
changes-stage-all = Preparar todos los cambios
changes-stage-before-commit = Prepara al menos un archivo antes de confirmar.
changes-stage-file = Preparar archivo
changes-staged-count = { $count } preparados
changes-suggest-commit = Redactar mensaje de commit
changes-unstage-all = Quitar todos de preparación
changes-unstage-file = Quitar de preparación
palette-cmd-quick-open = Abrir archivo rápido…
palette-cmd-reload-sessions = Recargar sesiones
palette-commands-placeholder = Escribe un comando, sesión o @archivo…
palette-files-placeholder = Abrir un archivo del proyecto (o escribe > para comandos)…
palette-footer-hint = ↑↓ navegar · Enter abrir · Esc cerrar · > comandos · @ archivos
palette-group-app = Aplicación
palette-group-files = Archivos
palette-group-session = Sesión
palette-group-view = Vista
palette-indexing-files = Indexando archivos del proyecto…
palette-new-in-project = Nueva sesión en { $project }
palette-no-matches = Sin coincidencias
palette-no-project = Abre un proyecto primero para explorar archivos
palette-tab-commands = Comandos
palette-tab-files = Archivos
resources-about = Vista de solo lectura de { $folder } y configuración .pi del proyecto.
resources-endpoint-offline = Sin conexión
resources-endpoint-online = En línea · { $ms } ms
resources-endpoint-online-models = En línea · { $ms } ms · { $count } modelos
resources-endpoint-remote = Remoto
resources-extensions-empty = No hay extensiones ni paquetes instalados.
resources-extensions-title = Extensiones y paquetes
resources-loading = Inspeccionando configuración de pi…
resources-mcp-empty = No hay servidores MCP configurados en mcp.json.
resources-mcp-title = Servidores MCP
resources-models-empty = No hay proveedores locales o personalizados en models.json.
resources-models-title = Modelos locales y personalizados
resources-open-agent-dir = Abrir carpeta del agente pi
resources-scope-global = Global
resources-scope-project = Proyecto
resources-skills-empty = No se encontraron habilidades ni plantillas.
resources-skills-title = Habilidades y plantillas de prompts
resources-title = Extensiones, habilidades, MCP y modelos
titlebar-command-palette = Paleta de comandos
chat-mode-ask = Preguntar
chat-mode-ask-tooltip = Modo de aprobación: confirmar ediciones y comandos antes de ejecutarlos. Haz clic para cambiar (Auto / Preguntar / Plan).
chat-mode-auto = Auto
chat-mode-auto-tooltip = Modo automático: ejecutar herramientas sin confirmación. Haz clic para cambiar (Auto / Preguntar / Plan).
chat-mode-plan = Plan
chat-mode-plan-tooltip = Modo plan: solo lectura; bloquea ediciones y comandos de shell. Haz clic para cambiar.
checkpoint-already-matches = Los archivos del espacio de trabajo ya coinciden con este punto de control.
checkpoint-checking-diff = Comparando archivos con el punto de control…
checkpoint-confirm-title = ¿Restaurar los archivos al estado anterior a este mensaje?
checkpoint-files-will-change = Se revertirán { $count } archivo(s): { $files }
checkpoint-restore-and-rewind = Restaurar archivos y retroceder chat
checkpoint-restore-failed = No se pudo restaurar el punto de control: { $error }
checkpoint-restore-only = Restaurar archivos
checkpoint-restore-tooltip = Restaurar archivos al punto de control anterior a este turno
checkpoint-restored = Se restauraron { $count } archivo(s) desde el punto de control.
mission-active-sessions = Sesiones abiertas
mission-no-open-sessions = Aún no hay sesiones abiertas. Inicia una desde la barra lateral.
mission-recent-sessions = Sesiones recientes
mission-stat-projects = { $count } proyectos
mission-stat-ready = { $count } listas
mission-stat-running = { $count } en curso
mission-stat-waiting = { $count } en espera
mission-status-waiting = Esperando entrada
mission-subtitle = Vista en vivo de agentes activos, en espera y recientes en todos los proyectos.
mission-title = Control de misión
panel-terminal = Terminal
terminal-clear = Limpiar pantalla (Ctrl+L)
terminal-copy = Copiar texto visible de la terminal
terminal-exited = Shell finalizada
terminal-exited-code = Shell finalizada ({ $code })
terminal-restart = Reiniciar shell
terminal-new-tab = Nueva pestaña de terminal
terminal-close-tab = Cerrar pestaña de terminal
terminal-spawn-failed = No se pudo iniciar la shell: { $error }
worktree-badge-tooltip = Worktree de Git { $branch } (repo principal: { $repo }). Haz clic para ver acciones.
worktree-commit-first = Confirma o descarta los cambios sin confirmar en este worktree antes de fusionar.
worktree-created = Worktree aislado creado en la rama { $branch }.
worktree-creating = Creando worktree de Git aislado…
worktree-failed = No se pudo crear el worktree: { $error }
worktree-main-dirty = El repositorio principal tiene cambios sin confirmar. Confírmalos o guárdalos antes de fusionar.
worktree-merge-back = Fusionar rama al repositorio principal
worktree-merged = Se fusionó { $branch } en el repositorio principal ({ $summary }).
worktree-merging = Fusionando { $branch } en el repositorio principal…
worktree-needs-commit = El repositorio necesita al menos un commit antes de crear un worktree.
worktree-new-session = Nueva sesión de worktree
worktree-remove = Eliminar worktree
worktree-removed = Se eliminó el worktree { $branch }.
worktree-stop-before-remove = Detén las sesiones activas en este worktree antes de eliminarlo.
worktree-view-changes = Abrir panel de cambios
status-usage-unlimited = Ilimitado
status-usage-unlimited-local = Ilimitado (local)
status-usage-tokens = { $tokens } tok
limit-quota = límite de cuota
status-limit-quota = Cuota
changes-branch-none = No hay commits de rama por delante de { $base }.
changes-ci-failed = { $count } con error
changes-create-pr = Crear PR
changes-create-pr-tooltip = Crear o abrir un pull request en GitHub
changes-discard-hunk = Descartar este bloque
changes-discard-hunk-confirm = ¿Descartar el bloque #{ $hunk } en { $path }? Esta acción no se puede deshacer.
changes-fix-ci = Corregir CI
changes-fix-ci-tooltip = Pedir al agente activo que investigue y corrija los fallos de CI
changes-open-in-editor = Abrir en editor externo
changes-pr-checking = Comprobando PR…
changes-pr-created = Pull request creado
changes-publish-branch = Publicar
changes-publish-branch-tooltip = Subir { $branch } y configurar seguimiento remoto
changes-push = Push
changes-push-ahead-behind = Subir rama ({ $ahead } delante, { $behind } detrás)
changes-push-tooltip = Subir cambios confirmados al remoto
changes-pushed-branch = Subido { $branch }
changes-scope-branch = Rama
changes-scope-branch-tooltip = Mostrar todos los commits de la rama frente a { $base }
changes-scope-working = Trabajo
changes-scope-working-tooltip = Mostrar cambios sin confirmar
changes-stage-hunk = Preparar este bloque
changes-unstage-hunk = Quitar este bloque de preparación
changes-view-split = Dividida
changes-view-split-tooltip = Vista de diferencias lado a lado
changes-view-unified = Unificada
changes-view-unified-tooltip = Vista de diferencias unificada
