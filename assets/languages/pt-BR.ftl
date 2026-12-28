# Pi GPUI in Brazilian Portuguese. The source of every text is en.ftl next to
# this file; a text that is missing here is shown in English.
#
# Keep the ids and the { $names } as they are. Shortcuts are written the macOS
# way (⌘⇧R); on Linux and Windows the app shows them as Ctrl+Shift+R.

# The name of this language, in the language itself.
language-name = Português (Brasil)

## The menu bar

menu-about = Sobre o Pi GPUI
menu-check-for-updates = Procurar atualizações…
menu-settings = Configurações…
menu-services = Serviços
menu-hide = Ocultar Pi GPUI
menu-hide-others = Ocultar outros
menu-show-all = Mostrar tudo
menu-quit = Sair do Pi GPUI
menu-file = Arquivo
menu-new-session = Nova sessão
menu-close-session = Fechar sessão
menu-reload-sessions = Recarregar as sessões do projeto
menu-reload-all-sessions = Recarregar todas as sessões
menu-add-project = Adicionar projeto…
menu-search-sessions = Buscar nas sessões…
menu-edit = Editar
menu-undo = Desfazer
menu-redo = Refazer
menu-cut = Recortar
menu-copy = Copiar
menu-paste = Colar
menu-select-all = Selecionar tudo
menu-find = Buscar…
menu-find-next = Buscar próximo
menu-find-previous = Buscar anterior
menu-view = Visualizar
menu-left-panel = Painel esquerdo
menu-right-panel = Painel direito
menu-files = Arquivos
menu-changes = Alterações
menu-session-tree = Árvore da sessão
menu-change-model = Trocar de modelo
menu-toggle-details = Expandir ou recolher os detalhes das etapas
menu-bigger-text = Texto maior
menu-smaller-text = Texto menor
menu-default-text-size = Tamanho de texto padrão
menu-enter-full-screen = Tela cheia
menu-window = Janela
menu-minimize = Minimizar
menu-zoom = Zoom

## The title bar

titlebar-working = Trabalhando
titlebar-ready = Pronto
titlebar-stopped = Parado
titlebar-settings = Configurações
titlebar-search = Buscar
titlebar-session-tree = Árvore da sessão
titlebar-collapse-step-details = Recolher os detalhes das etapas
titlebar-expand-step-details = Expandir os detalhes das etapas
titlebar-settings-and-more = Configurações e mais
titlebar-left-panel = Painel esquerdo
titlebar-right-panel = Painel direito
titlebar-downloading = Baixando { $version }
titlebar-restart-to-update = Reiniciar para atualizar
titlebar-downloaded = Pi GPUI { $version } foi baixado
titlebar-dismiss = Dispensar
titlebar-minimize = Minimizar
titlebar-restore = Restaurar
titlebar-maximize = Maximizar
titlebar-close = Fechar

## The side panels

panel-projects = Projetos
panel-files = Arquivos
panel-changes = Alterações

## Tabs and the sidebar

hub-empty-no-projects = Adicione uma pasta de projeto para começar
hub-empty-no-session = Escolha uma sessão à esquerda ou comece uma nova
hub-add-project = Adicionar projeto
hub-new-session = Nova sessão
hub-close-question = Fechar “{ $title }”?
hub-close-about = O pi ainda está trabalhando nesta sessão. Fechar interrompe o trabalho. A sessão em si é mantida.
hub-close = Fechar
hub-stop-pi = Parar o pi
hub-stop-question = Parar o pi em "{ $title }"?
hub-stop = Parar
hub-cancel = Cancelar
hub-projects-not-saved = Não foi possível salvar a lista de projetos: { $error }
hub-close-all-sessions = Fechar todas as sessões
hub-settings = Configurações
hub-close-settings = Fechar as configurações
hub-close-session = Fechar sessão
hub-close-file = Fechar arquivo
hub-search-sessions = Buscar nas sessões
# The menu of a side panel.
hub-move-to-the-left = Mover para a esquerda
hub-move-to-the-right = Mover para a direita
hub-hide-panel = Ocultar o painel
hub-check-for-updates = Procurar atualizações
hub-about = Sobre o Pi GPUI
hub-quit = Sair
hub-reload-project = Recarregar as sessões deste projeto
hub-remove-while-running = Há trabalho em andamento: pare-o primeiro
hub-remove-project = Remover da lista
hub-hide-hidden-sessions = Ocultar as sessões ocultas
hub-no-sessions-yet = Ainda não há sessões
hub-loading-sessions = Carregando sessões…
# The "…" button on a session of the sidebar.
hub-more = Mais
# The eye button on a session of the sidebar.
hub-show-hidden-toggle = Mostrar
hub-hide-toggle = Ocultar
hub-move-to-trash = Mover para a lixeira
hub-rename = Renomear
hub-show-session = Mostrar a sessão
hub-hide-session = Ocultar a sessão
hub-delete-menu = Excluir…
hub-session-name = Nome da sessão
hub-pi-not-ready = O pi ainda não está pronto; tente de novo em instantes.
# { $holder } is the name of another program, or the text of hub-another-app.
hub-rename-open-elsewhere = Esta sessão está aberta em { $holder }. Renomeie lá ou feche-a primeiro.
hub-could-not-rename = Não foi possível renomear a sessão: { $error }
hub-close-all-about = Fechar interrompe o trabalho em andamento. As sessões em si são mantidas.
hub-close-all = Fechar todas
hub-delete-question = Excluir “{ $title }”?
hub-delete-about = O arquivo da sessão vai para a lixeira, de onde ainda pode ser recuperado.
hub-delete-confirm = Excluir
hub-delete-open-elsewhere = Esta sessão está aberta em { $holder }. Feche-a lá primeiro.
hub-could-not-delete = Não foi possível excluir a sessão: { $error }
hub-hidden-sessions = { $count ->
    [one] { $count } sessão oculta
   *[other] { $count } sessões ocultas
}
hub-close-all-question = { $count ->
    [one] O pi está trabalhando em uma sessão. Fechar todas mesmo assim?
   *[other] O pi está trabalhando em { $count } sessões. Fechar todas mesmo assim?
}

## Notices and questions of the window

hub-up-to-date = O Pi GPUI { $version } está atualizado.
hub-update-ready = O Pi GPUI { $version } está pronto: use “Reiniciar para atualizar” na barra de título.
hub-update-available = O Pi GPUI { $version } está disponível: clique no aviso na parte de baixo do painel esquerdo para ver as mudanças e baixar.
hub-update-failed = Não foi possível atualizar: { $error }
hub-updated = Atualizado para o Pi GPUI { $version } (antes { $previous }).
hub-restart-question = O pi ainda está trabalhando. Reiniciar mesmo assim?
hub-restart-about = O trabalho em andamento é interrompido; as sessões em si são salvas.
hub-restart = Reiniciar
hub-reload = Recarregar
hub-plugin-needs-session = Abra uma sessão primeiro: o plugin não tem onde inserir o texto.
# A pi-gpui:// link that points to a folder that is gone.
hub-link-no-project = Não foi possível abrir { $url }: essa pasta de projeto não existe.
# The button of the folder picker.
hub-add = Adicionar
hub-picker-failed = Não foi possível abrir o seletor de pastas: { $error }
hub-project-still-running = Ainda há trabalho em andamento em “{ $project }”. Pare-o antes de remover o projeto.
hub-add-a-project-first = Adicione um projeto primeiro.
hub-another-app = outro aplicativo
hub-open-elsewhere = Esta sessão está aberta em { $holder }. Feche-a lá primeiro: o pi não protege um arquivo de sessão contra dois escritores ao mesmo tempo.
hub-pi-being-checked = O pi ainda está sendo verificado; tente de novo em instantes.
hub-pi-not-ready-steps = O pi não está pronto: veja os passos na área principal.
hub-reload-question = { $count ->
    [one] O pi está trabalhando em uma sessão. Recarregar mesmo assim?
   *[other] O pi está trabalhando em { $count } sessões. Recarregar mesmo assim?
}
hub-reloaded = { $count ->
    [one] { $count } sessão recarregada.
   *[other] { $count } sessões recarregadas.
}

## When pi is missing, too old or too new

setup-checking-pi = Verificando o pi…
# The chip at the bottom of the sidebar.
setup-chip-not-installed = pi não instalado
setup-chip-did-not-start = o pi não iniciou
setup-chip-update-needed = pi { $version } · precisa atualizar
setup-chip-not-supported = pi { $version } · ainda sem suporte
setup-install-title = Instale o pi para começar
setup-install-about = O Pi GPUI é uma janela para o agente de programação pi. Instale o pi uma vez; seus modelos, extensões e sessões são compartilhados com o terminal.
setup-update-title = Atualize o pi
setup-update-about = O pi { $version } está instalado. Este aplicativo precisa do pi { $needed } ou mais recente.
setup-newer-title = O pi { $major }.{ $minor } é mais novo que este aplicativo
setup-newer-about = Esta versão do Pi GPUI suporta o pi { $major }.x. Uma versão mais nova do aplicativo pode suportar o pi { $installed }.
setup-failed-title = Não foi possível iniciar o pi
setup-failed-about = O pi foi encontrado, mas `pi --version` não respondeu.
setup-copy = Copiar
setup-check-again = Verificar de novo
setup-checks-on-return = Também verifica de novo quando você volta ao aplicativo
# Above a command to copy.
setup-installer = Instalador
setup-npm = Ou com npm (Node.js 22.19+)
setup-pi-documentation = Documentação do pi
setup-unusual-place = Instalado num lugar incomum? Coloque o caminho em PI_EXECUTABLE e abra o aplicativo de novo.
setup-run-in-a-terminal = Rode num terminal
setup-update-with-npm = Instalou com npm? Rode o comando npm install de novo.
setup-found = { $program } encontrado
setup-check-for-updates = Procurar atualizações
setup-check-pi-again = Verificar o pi de novo
setup-found-version = pi { $version } encontrado em { $program }
setup-error = Erro
setup-needs-node = O pi precisa do Node.js 22.19 ou mais recente no mesmo PATH.

## Chat

chat-message-placeholder = Mensagem para o pi…
# The name of a pasted picture in the message field.
attachment-image = Imagem { $number }
chat-link-checking = Verificando { $session }
chat-link-open = Abrir { $session }
chat-link-project-missing = o projeto { $project } não está na barra lateral
chat-link-add-project = Esta sessão pertence a { $folder }. Adicione esse projeto à barra lateral para abri-la aqui.
chat-link-current = Esta é a sessão em que você está
chat-new-session = Nova sessão
chat-could-not-start = Não foi possível iniciar { $program }: { $error }
chat-pi-is-not-connected = O pi não está conectado
chat-unrecognized-line-from-pi = Linha do pi não reconhecida: { $line }
chat-run-stopped = Trabalho interrompido.
chat-retry = Nova tentativa { $attempt }/{ $attempts }: { $error }
chat-retries-did-not-help = As novas tentativas não resolveram
chat-compaction-failed = A compactação falhou
chat-extension-error = Erro da extensão { $extension }: { $error }
chat-unknown-error = erro desconhecido
chat-go-back-not-in-tree = Não foi possível ir até lá: esta mensagem não está na árvore da sessão do pi.
# What /session prints. { $context } is one of the two lines after this one.
chat-info =
    Sessão: { $file }
    Mensagens: { $from_you } suas, { $answers } respostas, { $tool_calls } chamadas de ferramentas.
    Tokens: { $input } de entrada, { $output } de saída, { $cache_read } lidos do cache.
    Custo: ${ $cost }.
    { $context }
chat-info-not-saved = ainda não salva
chat-info-context = Contexto: { $tokens } de { $window } ({ $percent }%).
chat-info-context-unknown = Contexto: desconhecido até a próxima resposta.
chat-copied-the-last-answer = Última resposta copiada.
chat-nothing-to-copy = Ainda não há resposta para copiar.
chat-exported-to = Exportado para { $path }
chat-wait-to-clone = Espere o pi ficar livre e depois clone.
chat-name-usage = Uso: /name <novo nome da sessão>
chat-wait-to-compact = Espere o pi terminar e depois compacte.
chat-wait-to-move = Espere o pi ficar livre e depois navegue pela árvore.
chat-move-needs-extension = Navegar pela árvore precisa da extensão do pi do aplicativo, que não pôde ser gravada na pasta de dados do aplicativo.
chat-fork-not-a-point = Não foi possível bifurcar: o pi não considera esta mensagem um ponto de bifurcação.
chat-fork-cancelled = Uma extensão cancelou a bifurcação.
chat-search-models = Buscar modelos…
chat-unknown-status = estado desconhecido
chat-pi-exited = O pi encerrou ({ $status }).
chat-status-forking = Bifurcando…
chat-status-moving = Navegando pela árvore da sessão…
chat-status-compacting = Compactando o contexto…
chat-status-loading = Carregando o histórico…
chat-status-sending = Enviando…
chat-status-waiting = Esperando sua resposta…
chat-status-running = Executando { $tool }…
chat-status-writing = Escrevendo…
chat-status-thinking = Pensando…
chat-status-working = Trabalhando…
chat-model = Modelo
chat-restart-pi = Reiniciar o pi
chat-steering-message = Mensagem de direcionamento
chat-live-log = Log ao vivo
chat-full-log = Log completo
chat-summary-branch = Resumo do ramo que você deixou
chat-summary-compacted = Contexto compactado
chat-summary-stopped = Compactação interrompida
chat-summary-failed = A compactação falhou: { $reason }
chat-summary-tokens = { $before } → { $after } tokens
chat-summary-from-tokens = a partir de { $before } tokens
chat-fork-from-this-message = Bifurcar a partir desta mensagem
chat-fork-after-this-turn = Bifurcar depois desta rodada
chat-go-back-to-message = Voltar e editar esta mensagem
chat-go-back-to-this-answer = Voltar para esta resposta
chat-loading-models = Carregando modelos…
chat-no-models-match = Nenhum modelo corresponde
chat-thinking-level = Raciocínio
chat-change-model = Trocar de modelo
chat-to-stop = para parar
# Next to the keys, like "to stop": the message waits until pi is done.
chat-to-queue = para enfileirar
chat-steer-the-run = Direcionar o trabalho
chat-queued-header = Na fila ({ $count })
# After a run was stopped or failed: nothing is sent by itself until then.
chat-queue-held = Na fila ({ $count }), envio após sua próxima mensagem
chat-queue-steer-now = Direcionar agora
chat-queue-send-now = Enviar agora
chat-queue-edit = Editar mensagem na fila
chat-queue-remove = Remover da fila
chat-send = Enviar
chat-bash-already-running = Um comando de shell já está em execução. Pressione Esc para pará-lo primeiro.
chat-bash-cancelled = Comando cancelado.
chat-bash-exit-code = Finalizado com código { $code }
chat-run-shell-command = Executar comando de shell
chat-shell-input = Comando de shell, o pi vê a saída
chat-shell-input-private = Comando de shell, o pi não vê
chat-stop = Parar
chat-compact-context = Compactar o contexto
chat-attach-files = Anexar arquivos ou pastas
chat-attach-prompt = Anexar
chat-loading-session-history = Carregando o histórico da sessão…
chat-ready = Pronto
# $key is the key that sends, like "Enter" or "⌘↩".
chat-empty-hint = Descreva uma tarefa abaixo. { $key } envia para o pi.
chat-provider-error = Erro do provedor
chat-response-interrupted = Resposta interrompida.
chat-hide-output = Ocultar a saída
chat-show-output = Mostrar a saída
chat-hide-details = Ocultar detalhes
chat-show-details = Mostrar detalhes
chat-show-in-full = Mostrar por completo
chat-hide-summary = Ocultar o resumo
chat-show-summary = Mostrar o resumo
chat-hide-thought = Ocultar o raciocínio
chat-show-thought = Mostrar o raciocínio
chat-open-file = Abrir arquivo
# Under the first lines of a tool's output.
chat-more-lines = { $count ->
    [one] … mais { $count } linha
   *[other] … mais { $count } linhas
}
# Above the last lines of a tool's output.
chat-earlier-lines = { $count ->
    [one] … { $count } linha anterior
   *[other] … { $count } linhas anteriores
}
# How fast an answer was written: "48 tok/s", "1.2k tokens in 25.7 s".
chat-speed-rate = { $rate } tok/s
chat-speed-detail = { $tokens } tokens em { $seconds } s
chat-copy-code = Copiar código
chat-copy-as-markdown = Copiar como Markdown
chat-copy-message = Copiar mensagem
# Inside "Retry 2/3: …" when pi gives no reason.
chat-provider-error-short = erro do provedor

## Chat: the command menu, the session tree and the context ring

chat-select = Escolher
chat-complete = Completar
chat-run = Executar
chat-add-the-skill = Adicionar o skill
chat-add-the-file = Adicionar o arquivo
chat-loading-files = Carregando arquivos…
chat-close = Fechar
chat-loading-the-session-tree = Carregando a árvore da sessão…
chat-tree-empty = Nada aqui ainda: envie uma mensagem primeiro.
chat-your-message = Sua mensagem
chat-answer = Resposta
chat-compaction-summary = Resumo da compactação
chat-branch-summary = Resumo do ramo
chat-session-tree = Árvore da sessão
# Under the title: "12 entries, 2 branch points".
chat-tree-summary = { $entries ->
    [one] { $entries } entrada
   *[other] { $entries } entradas
}, { $branches ->
    [0] sem ramos
    [one] { $branches } ponto de bifurcação
   *[other] { $branches } pontos de bifurcação
}
chat-move = Navegar
chat-branches = Ramos
chat-go-here = Ir para cá
chat-go-here-summarize = Ir para cá e resumir o ramo que você deixa
chat-fork-into-a-new-session = Bifurcar numa nova sessão
chat-context-compacted = Contexto compactado
chat-branch-summary-of = Resumo do ramo: { $text }
# Who wrote an entry of the tree.
chat-tree-you = Você
# A mark on the entry of the tree the session is at.
chat-tree-current = atual
chat-context-used = { $percent }% do contexto usado
chat-context-usage = Uso do contexto
chat-context-used-of = { $percent }% usado · { $tokens } / { $window } tokens
chat-context-known-later = Conhecido após a próxima resposta · { $window } tokens
chat-unknown-for-this-model = Desconhecido para este modelo
chat-compacts-automatically-at = Compacta automaticamente em { $percent }%
chat-automatic-compaction-is-off = A compactação automática está desligada
chat-context-window = Janela de contexto
chat-last-turn = Última rodada
chat-cache-share = { $percent }% do cache
chat-expires-in = Expira em
# Instead of the time left, in "Expires in".
chat-cache-expired = expirado
chat-prompt-cache = Cache do prompt
chat-plan-limits = Limites do plano
# { $time } is one of the "until" texts below: "3 hr 25 min".
chat-resets-in = reinicia em { $time }
# { $limit } is one of the "limit" texts below: "weekly limit".
chat-limit-used = { $percent }% do { $limit }
chat-last-answer = Última resposta
chat-speed = Velocidade
chat-written = Escrito
chat-this-session = Esta sessão
chat-input-output = Entrada / saída
chat-cache-read-write = Cache: leitura / escrita
chat-cost = Custo
chat-subscription = Assinatura

## Chat: the commands after "/"

# Where a command of the menu comes from, shown next to it.
slash-source-app = aplicativo
slash-source-extension = extensão
slash-source-prompt = prompt
slash-source-skill = skill
# What a command takes after its name: square brackets when it also runs
# without it.
slash-arguments-instructions = [instruções]
slash-arguments-provider = [provedor]
slash-arguments-name = <nome>
slash-compact = Resumir o histórico antigo para liberar contexto
slash-tree = Ver a árvore da sessão e ir para outro ponto
slash-fork = Bifurcar uma nova sessão a partir de uma das suas mensagens (abre a árvore)
slash-clone = Copiar esta sessão para uma nova
slash-model = Trocar de modelo
slash-login = Conectar o pi a um provedor de modelos
slash-logout = Desconectar o pi de um provedor de modelos
slash-new = Começar uma nova sessão
slash-name = Renomear esta sessão
slash-session = Mostrar informações, uso e custo da sessão
slash-copy = Copiar a última resposta
slash-export = Exportar a sessão para HTML

## Chat: a question from pi or a plugin

# In the message field while a question waits for typed text.
dialog-answer-placeholder = Digite sua resposta. Enter envia, Esc cancela.
dialog-yes = Sim
dialog-no = Não
dialog-answer-below = Responda no campo de mensagem abaixo
dialog-empty-answer = (resposta vazia)
dialog-cancelled = Cancelado
dialog-closed = Não espera mais resposta
# What the keys under a question do: "↑↓ choose", "Enter answer", "Esc cancel".
dialog-key-choose = escolher
dialog-key-answer = responder
dialog-key-send = enviar
dialog-key-cancel = cancelar
dialog-or-type = ou digite abaixo o número ou sua própria resposta
dialog-pi-is-asking = O pi pergunta
dialog-pi-asked = O pi perguntou

## Chat: the full output of a command

log-lines = { $count ->
    [one] { $count } linha
   *[other] { $count } linhas
}
log-loading = Carregando o log completo…
log-file-gone = O log completo não existe mais ({ $error }); isto é o que o pi informou.
log-showing-the-end = Mostrando os últimos 16 MB; há mais { $megabytes } MB no arquivo de log.
log-live = Ao vivo: a saída mais recente (o pi envia até 2000 linhas ou 50 KB). O log completo abre aqui quando o comando termina.
log-cut-and-gone = O pi cortou esta saída, e o arquivo de log completo não existe mais.
log-no-output-yet = Ainda sem saída…
log-no-output = Sem saída.
log-copy-the-log = Copiar o log
log-call = Chamada
log-output = Saída
log-copy-the-call = Copiar a chamada
log-open-in-editor = Abrir no editor
log-close = Fechar

## Chat: links to other sessions in a tool call

# A short reason next to a link that cannot be opened, then the long one for
# its tooltip.
link-file-not-found = arquivo não encontrado
link-file-not-found-long = { $file } não existe.
link-unreadable = ilegível
link-unreadable-long = Não foi possível ler { $file }: { $error }.
link-not-a-session = não é uma sessão do pi
link-not-a-session-long = { $file } não é um arquivo de sessão do pi.

## Plugins

plugin-show = Mostrar
plugin-hide = Ocultar
plugin-cancel = Cancelar
# What the keys under a plugin's question do: "Enter submit", "Esc cancel".
plugin-key-submit = enviar
plugin-key-next = próximo
plugin-key-cancel = cancelar
plugin-key-move = mover
plugin-key-toggle = alternar
plugin-key-pick = escolher
# Under a field for a secret such as an API key.
plugin-secret-note = Vai para o plugin, não para o modelo nem para o chat
plugin-next = Próximo
plugin-back = Voltar
# On a view a plugin draws in a tool call, such as a game.
plugin-playing-elsewhere = Rodando numa mensagem mais recente
plugin-release-keyboard = Esc para liberar o teclado
plugin-click-to-play = Clique para jogar
plugin-starting = Iniciando { $title }…
plugin-type-your-answer = Digite sua resposta
plugin-other = Outro
plugin-already-loaded = O plugin { $id } já está carregado; a cópia em { $folder } foi ignorada.
plugin-not-loaded = Plugins não carregados: { $errors }
plugin-input = Entrada
plugin-secret-placeholder = Cole ou digite o valor
plugin-submit = Enviar
plugin-unavailable = O plugin “{ $name }” não está disponível: { $error }
plugin-no-messages = O plugin “{ $name }” não aceita mensagens: { $error }
plugin-could-not-start = Não foi possível iniciar o plugin “{ $name }”: { $error }
plugin-stopped = O plugin “{ $name }” parou com um erro. { $details }

## Search in sessions

search-placeholder = Buscar nas sessões…
search-match-case = Diferenciar maiúsculas
search-match-whole-words = Palavras inteiras
search-use-regular-expression = Usar expressão regular
search-invalid-regular-expression = Expressão regular inválida: { $error }
search-about = Busca no que você escreveu e no que o pi respondeu, nas sessões de todos os projetos da barra lateral. A saída das ferramentas não entra na busca.
search-no-matches = Nenhum resultado
# { $matches } and { $sessions } are numbers that pick the form; { $shown } is
# { $matches } written for reading: "1,204".
search-found = { $matches ->
    [one] { $shown } resultado
   *[other] { $shown } resultados
} em { $sessions ->
    [one] { $sessions } sessão
   *[other] { $sessions } sessões
}
# { $found } is the text above.
search-found-truncated = { $found }. Parou em { $limit }: refine a busca para ver o resto
search-matches = { $matches ->
    [one] { $shown } resultado
   *[other] { $shown } resultados
}
search-searching = Buscando
search-more-lines = Há mais linhas correspondentes nesta sessão; abra-a para vê-las.
# The title of the search.
search-title = Buscar nas sessões
search-close-search = Fechar a busca
search-regex-too-big = a expressão regular é grande demais
search-untitled-session = Sessão sem título

## Find in the session (⌘F): a bar over the messages

find-placeholder = Buscar nesta sessão…
find-no-matches = Nenhum resultado
find-previous = Resultado anterior
find-next = Próximo resultado
find-close = Fechar

## The Changes panel

changes-modified = Modificado
changes-added = Adicionado
changes-deleted = Excluído
changes-renamed = Renomeado
changes-untracked = Não rastreado
changes-renamed-from = Renomeado de { $path }
# Above the list: "3 files  +12 −4".
changes-files = { $count ->
    [one] { $count } arquivo
   *[other] { $count } arquivos
}
changes-more-lines = { $count ->
    [one] mais { $count } linha não mostrada
   *[other] mais { $count } linhas não mostradas
}
changes-binary-file = Arquivo binário
changes-no-text-changes = Sem alterações de texto
changes-no-session = Abra uma sessão para ver as alterações do projeto dela.
changes-reading-git-diff = Lendo git diff…
changes-not-a-repository = Este projeto não é um repositório git.
changes-git-diff-failed = git diff falhou: { $error }
changes-none = Nenhuma alteração em relação ao HEAD.
changes-title = Árvore de trabalho em relação ao HEAD
changes-refresh = Atualizar
changes-unified = Unificado
changes-split = Dividido
changes-split-needs-room = O painel é estreito demais para duas colunas
changes-could-not-run-git = não foi possível rodar o git: { $error }
changes-git-exited-with = o git encerrou com { $status }
changes-review-add-comment = Adicionar comentário de revisão nesta linha
changes-review-clear = Limpar todos os comentários
changes-review-comment-placeholder = Escreva um comentário de revisão para o agente…
changes-review-count =
    { $count ->
        [one] 1 comentário de revisão
       *[other] { $count } comentários de revisão
    }
changes-review-delete = Excluir comentário
changes-review-edit = Editar comentário
changes-review-save = Salvar
changes-review-send = Enviar ao agente

## The Files panel

files-reveal-in-finder = Mostrar no Finder
files-show-in-file-manager = Mostrar no gerenciador de arquivos
files-no-session = Abra uma sessão para ver os arquivos do projeto dela.
files-could-not-read = Não foi possível ler a pasta: { $error }
files-empty = Esta pasta está vazia.
files-refresh = Atualizar
files-open-in-editor = Abrir no editor
files-add-to-message = Adicionar à mensagem
files-copy-relative-path = Copiar o caminho relativo

## The file viewer

file-loading = Carregando…
file-empty = Este arquivo está vazio.
file-binary = Arquivo binário, não exibido aqui.
file-too-large = Este arquivo tem mais de { $megabytes } MB e é grande demais para ser exibido aqui.
file-read-failed = Não foi possível ler o arquivo: { $error }
file-image-failed = Não foi possível exibir a imagem: { $error }
file-image-too-large = Esta imagem é grande demais para ser exibida aqui.
file-preview = Pré-visualização
file-source = Fonte
file-wrap = Quebra
file-wrap-hint-on = Linhas longas quebram
file-wrap-hint-off = Linhas longas rolam lateralmente
file-edit = Editar
file-edit-hint = Editar este arquivo
file-edit-too-large = Arquivos com mais de 100 KB não podem ser editados aqui
file-edit-not-utf8 = Só é possível editar texto UTF-8 aqui
file-edit-done = Concluir
file-save = Salvar
file-save-hint = Salvar o arquivo
file-save-failed = Não foi possível salvar: { $error }
file-unsaved = Alterações não salvas
file-disk-changed = O arquivo mudou no disco desde que você começou a editá-lo.
file-disk-gone = O arquivo foi excluído do disco. Seu texto continua aqui.
file-disk-load = Carregar o arquivo
file-disk-overwrite = Sobrescrever
file-close-dirty-question = Salvar as alterações em { $name }?
file-close-dirty-about = Se não salvar, elas serão perdidas.
file-close-discard = Não salvar
file-changes-count = ±{ $count }
file-changes-count-hint = Ir para a próxima alteração desde HEAD
file-find-placeholder = Buscar neste arquivo…
file-find-count = { $current } de { $total }
file-find-count-more = { $current } de { $total }+
# { $count } is a number that picks the form; { $shown } is { $count }
# written for reading: "1,204".
file-status-lines = { $count ->
    [one] { $shown } linha
   *[other] { $shown } linhas
}
file-status-chars = { $count ->
    [one] { $shown } caractere
   *[other] { $shown } caracteres
}
file-status-eol-mixed = fins de linha mistos
# The size of the file in the footer of a file tab. { $size } is the number
# in that unit: "512", "1.5".
file-status-bytes = { $size } B
file-status-kilobytes = { $size } KB
file-status-megabytes = { $size } MB
file-status-gigabytes = { $size } GB

## Settings

settings-no-such-theme = Não há tema “{ $name }” na pasta de temas; usando a aparência do sistema.
settings-could-not-save = não foi possível salvar: { $error }
settings-not-an-object = o arquivo deve conter um único objeto JSON
settings-theme-file-empty = "themes" não tem temas
settings-theme-needs-background = precisa de uma cor "background" (ou "style": {"{"}"editor.background"{"}"})
# A value typed into a setting of a plugin. { $setting } is its title.
settings-does-not-fit = “{ $text }” não serve para { $setting }.
settings-theme-not-loaded = Tema não carregado: { $error }
settings-width-standard = Padrão
settings-width-wide = Largo
settings-width-full = Inteiro
settings-new-theme = Novo tema
settings-could-not-create-a-theme = Não foi possível criar um tema: { $error }
settings-open-the-themes-folder = Abrir a pasta de temas
# The buttons around a text size.
settings-smaller = Menor
settings-larger = Maior
settings-title = Configurações
settings-about = Salvas em { $file }. O arquivo é que vale: edite à mão ou deixe um agente mudar, e o aplicativo aplica ao salvar.
settings-open-settings-json = Abrir settings.json
settings-file-unreadable = Não foi possível ler o settings.json; as configurações anteriores continuam valendo: { $error }
settings-model-providers = Provedores de modelos
settings-language = Idioma
settings-language-about = O idioma da interface. Sistema segue os idiomas do seu dispositivo. O que o pi e o modelo escrevem fica como está.
# The first choice of the language: follow the system.
settings-language-system = Sistema
settings-your-languages = Seus idiomas
settings-your-languages-about = Arquivos Fluent em { $folder }. Um arquivo com o nome de um idioma novo, como de.ftl, adiciona esse idioma; um com o nome de um idioma acima muda os textos dele. As mudanças valem ao salvar.
settings-new-language = Novo idioma
settings-could-not-create-a-language = Não foi possível criar um arquivo de idioma: { $error }
settings-open-the-languages-folder = Abrir a pasta de idiomas
settings-appearance = Aparência
settings-theme-palette = Paleta do tema
settings-theme-palette-about = Cores embutidas para a interface e o código.
settings-theme-mode = Modo do tema
settings-mode-system = Sistema
settings-mode-light = Claro
settings-mode-dark = Escuro
settings-theme-mode-about = Sistema segue a aparência clara ou escura do seu dispositivo.
settings-your-themes = Seus temas
settings-your-themes-about = Arquivos JSON em { $folder }. Seis cores bastam; temas do Zed também funcionam. As mudanças valem ao salvar.
settings-chat-width = Largura do chat
settings-chat-width-about = As mensagens e o campo de mensagem têm no máximo { $width } px de largura. Outra largura pode ser definida no settings.json.
settings-chat-width-full-about = As mensagens e o campo de mensagem ocupam toda a largura da janela.
settings-scrollbar = Barras de rolagem
settings-scrollbar-about = Sistema segue o seu dispositivo: no macOS, o ajuste “Mostrar barras de rolagem”; no Windows e no Linux, sempre visíveis.
settings-scrollbar-system = Sistema
settings-scrollbar-always = Sempre
settings-scrollbar-never = Nunca
settings-file-tabs = Abas de arquivos
settings-file-tabs-about = Onde abrem os arquivos do painel Arquivos.
settings-file-tabs-tabs = Abas
settings-file-tabs-pane = Painel lateral
settings-send-key = Enviar mensagens com
settings-send-key-about = “Como no pi” usa as teclas de keybindings.json na pasta do pi. Com a combinação, Enter começa uma nova linha.
settings-send-key-pi = Como no pi
settings-status-bar = Barra de status
settings-status-bar-about = A barra inferior com o modelo, o contexto e os limites do seu plano.
settings-status-bar-show = Mostrar
settings-status-bar-hide = Ocultar
settings-fonts = Fontes
settings-interface-font = Fonte da interface
settings-interface-font-about = Família de fonte de toda a interface. ".SystemUIFont" é a do sistema.
settings-interface-size = Tamanho da interface
settings-interface-size-about = Aumenta ou diminui a interface: texto, ícones, linhas e botões. As mensagens e o código mantêm seus próprios tamanhos.
settings-message-size = Tamanho das mensagens
settings-message-size-about = Tamanho do texto das suas mensagens e das respostas do agente.
settings-code-font = Fonte do código
settings-code-font-about = Família de fonte dos blocos de código, da saída das ferramentas e do código em linha.
settings-code-size = Tamanho do código
settings-code-size-about = Tamanho do texto dos blocos de código nas mensagens e dos arquivos abertos.
settings-updates = Atualizações
settings-auto-update = Atualizações do aplicativo
settings-auto-update-about = “Automático” baixa uma versão nova em segundo plano, e você reinicia quando quiser. “Perguntar antes” avisa que há uma e baixa quando você clica. “Desativado” só procura quando você usa “Procurar atualizações”, e também pergunta antes.
settings-auto-update-auto = Automático
settings-auto-update-ask = Perguntar antes
settings-auto-update-off = Desativado

## Settings: logging pi in to a model provider

login-filter-placeholder = Encontrar um provedor…
login-pi-is-not-ready-yet = O pi ainda não está pronto.
login-your-answer = Sua resposta
login-could-not-start-pi = Não foi possível iniciar o pi: { $error }
login-done = O pi agora pode usar { $provider }.
login-done-reloaded = O pi agora pode usar { $provider }. As sessões abertas foram recarregadas.
login-done-reload-later = O pi agora pode usar { $provider }. Recarregue as sessões (⌘⇧R) quando o trabalho terminar, para que elas também usem.
login-could-not-answer-pi = Não foi possível responder ao pi: { $error }
login-logged-out = Desconectado de { $provider }. As sessões abertas continuam usando até serem recarregadas (⌘⇧R).
login-about = Conecte o pi a um provedor com uma conta ou uma chave de API, como /login no terminal do pi. O pi faz o login e guarda as credenciais em { $file }; o aplicativo nunca as lê.
login-asking-pi-about-providers = Perguntando ao pi sobre os provedores
login-could-not-list-providers = Não foi possível listar os provedores: { $error }
# How a provider that is ready got its credentials.
login-how-account = conta
login-how-api-key = chave de API
login-how-stored = credenciais salvas
login-how-environment = ambiente ou models.json
login-no-provider-yet = O pi ainda não tem nenhum provedor configurado.
login-ready = Prontos
# Before the row of provider buttons.
login-log-in-to = Entrar em
login-more-providers = e mais { $count }: digite para encontrá-los
login-no-provider-matches = Nenhum provedor corresponde. O pi lista aqueles em que consegue entrar.
login-logging-in-to = Entrando em { $provider }
login-logged-in-to = Conectado a { $provider }
login-cancelled = Login em { $provider } cancelado
login-did-not-finish = O login em { $provider } não terminou
login-open-in-the-browser = Abrir no navegador
login-log-out = Sair
login-send = Enviar
login-use-an-api-key-instead = Usar uma chave de API
login-cancel = Cancelar
login-close = Fechar
login-could-not-run-pi = não foi possível rodar o pi: { $error }
login-no-provider-list = o pi não listou os provedores
login-logout-failed = pi auth logout falhou

## pi's version, and updates of pi and its extensions

piup-not-tested-tooltip = Este aplicativo foi testado com o pi até { $major }.{ $minor }.x. Deve funcionar; procure atualizações do aplicativo.
piup-works = Funciona com esta versão do Pi GPUI.
piup-not-tested = Ainda não testado com este aplicativo (testado até { $major }.{ $minor }.x). Deve funcionar; se algo quebrar, procure atualizações do aplicativo.
piup-too-new = Este aplicativo suporta o pi { $major }.x. Atualize primeiro o Pi GPUI ou espere uma versão que suporte o pi { $latest }.
piup-title = atualização do pi
piup-update-pi = Atualizar o pi
piup-updating-pi-to = Atualizando o pi para { $latest }
piup-check-for-app-updates = Procurar atualizações do aplicativo
piup-updating-package = Atualizando { $package }
piup-update = Atualizar
piup-extension-updates = Atualizações de extensões
# After an update. { $label } is one of the "Updating …" texts above.
piup-done = { $label }: concluído.
piup-done-reloaded = { $label }: concluído. As sessões abertas foram recarregadas.
# Some sessions were reloaded; these were not, because pi is working in them.
piup-done-reload = { $label }: concluído. As sessões em que o pi está trabalhando ficam com a versão antiga até você recarregá-las (⌘⇧R).
piup-failed = { $label }: falhou: { $error }
# The button next to the pi version, and how its check ended.
piup-check = Procurar atualizações do pi e das extensões
piup-checking = Verificando…
piup-up-to-date = O pi e as extensões estão atualizados.
piup-check-failed = Não foi possível procurar atualizações: { $error }
# In the title bar, when extensions have updates.
piup-extensions = { $count ->
    [one] { $count } extensão
   *[other] { $count } extensões
}
piup-update-all = Atualizar todas ({ $count })
piup-updating-extensions = { $count ->
    [one] Atualizando { $count } extensão
   *[other] Atualizando { $count } extensões
}

appup-available = Pi GPUI { $version } está disponível
appup-title = Atualização do Pi GPUI
appup-about = Ela é baixada em segundo plano. Quando estiver pronta, “Reiniciar para atualizar” aparece na barra de título.
appup-download = Baixar
appup-see-changes = Ver as mudanças

## Running pi

pi-not-found = O pi não foi encontrado. Instale o pi ou coloque o caminho em PI_EXECUTABLE.
pi-version-unreadable = Não foi possível ler a versão de { $program }: { $details }
pi-too-old = O pi instalado { $version } ({ $program }) é antigo demais: este aplicativo precisa do pi { $needed } ou mais recente. Atualize o pi e abra o aplicativo de novo.
pi-too-new = O pi instalado { $version } ({ $program }) é uma nova versão principal: este aplicativo suporta o pi { $major }.x. Procure atualizações do aplicativo.
# A setup names a pi that is not there.
pi-no-such-file = esse arquivo não existe
pi-could-not-run-pi = não foi possível rodar o pi: { $error }
pi-update-failed = pi update falhou
pi-unexpected-output = saída inesperada `{ $output }`
pi-exited-with = encerrou com { $status }
pi-timed-out = o tempo esgotou e não foi possível parar: { $error }
pi-no-answer = sem resposta em { $seconds } s
pi-exited-before-rename = o pi encerrou antes de renomear a sessão
pi-rename-failed = não foi possível renomear
pi-process-stopped = o processo parou
pi-process-no-input = o processo não aceita entrada

## Updating the app

update-not-in-dev-build = as atualizações funcionam no aplicativo instalado, não numa build de desenvolvimento
update-download-gone = a atualização baixada não existe mais; ela será baixada de novo
update-could-not-restart = não foi possível reiniciar para atualizar: { $error }
update-app-not-found = não foi possível encontrar o aplicativo para reabrir: { $error }
update-could-not-relaunch = não foi possível reabrir: { $error }; abra o aplicativo de novo
update-unexpected-answer = resposta inesperada do GitHub: { $error }
update-could-not-run-curl = não foi possível rodar o curl: { $error }
update-rate-limited = O GitHub está limitando as verificações de atualização desta rede por enquanto. O aplicativo tenta de novo mais tarde sozinho.
update-github-did-not-answer = O GitHub não respondeu: { $error }
update-no-home = sem pasta pessoal
update-no-app-inside = o download não contém nenhum aplicativo
update-wrong-app = o download não é o Pi GPUI { $version } ({ $identifier } { $found })
update-cannot-write-move = não foi possível gravar ao lado do aplicativo em { $folder } ({ $error }); mova o aplicativo para uma pasta em que você possa gravar
update-app-does-not-run = o download não contém um aplicativo que funcione: { $error }
update-wrong-version = o download não é o Pi GPUI { $version } ({ $found })
update-cannot-write = não foi possível gravar ao lado do aplicativo em { $folder } ({ $error })
update-could-not-replace = não foi possível substituir o aplicativo: { $error }
update-could-not-install = não foi possível instalar a atualização: { $error }
update-app-has-no-name = o aplicativo não tem nome
update-missing-key = falta { $key } no download
update-not-signed-by-developer = a atualização não está assinada pelo desenvolvedor do Pi GPUI, então não foi instalada e esta versão continua ({ $error })
update-not-signed = o Pi GPUI { $version } não tem assinatura, então não foi instalado e esta versão continua. Uma versão nova recebe a assinatura quando todas as suas compilações terminam.
update-signature-not-valid = a assinatura do Pi GPUI { $version } não é válida, então ele não foi instalado e esta versão continua
update-signature-other-version = a assinatura do Pi GPUI { $version } é da versão { $found }, então ele não foi instalado e esta versão continua
update-signature-other-file = a assinatura da atualização não cobre { $file }, então ela não foi instalada e esta versão continua
update-download-changed = o download não é o arquivo que foi assinado, então não foi instalado e esta versão continua

## Deleting a session file

trash-failed = não foi possível mover o arquivo para a lixeira
trash-failed-recycle-bin = não foi possível mover o arquivo para a Lixeira do Windows
trash-no-tool = nenhuma ferramenta de lixeira encontrada (instale gio, kioclient ou trash-cli)

## Dates and durations

# { $month } is a number from 1 to 12.
month-short = { $month ->
    [1] jan
    [2] fev
    [3] mar
    [4] abr
    [5] mai
    [6] jun
    [7] jul
    [8] ago
    [9] set
    [10] out
    [11] nov
   *[12] dez
}
# When a message was sent: "12 Nov 14:05", "12 Nov 2025 14:05" and, in the
# tooltip, "12 Nov 2025, 14:05:09".
time-this-year = { $day } { month-short } { $time }
time-other-year = { $day } { month-short } { $year } { $time }
time-full = { $day } { month-short } { $year }, { $time }
# How long ago a session was used, next to it in the sidebar: "now", "5m",
# "2h", "3d". Keep it short.
age-now = agora
age-minutes = { $count } min
age-hours = { $count } h
age-days = { $count } d
# How long a tool ran: "850 ms", "4.2 s", "3 m 05 s".
duration-ms = { $ms } ms
duration-s = { $seconds } s
duration-m-s = { $minutes } min { $seconds } s
# The time left until a limit resets or the prompt cache expires.
until-under-a-minute = menos de um minuto
until-minutes = { $minutes } min
until-hours = { $hours } h { $minutes } min
until-days = { $days } d { $hours } h
# The limits of a subscription plan.
limit-weekly = limite semanal
limit-monthly = limite mensal
# In the bar at the bottom of the window; very little room.
status-limit-monthly = Mensal
status-limit-weekly = Semanal
status-limit-daily = Diário
status-limit-hours = { $hours } h
status-usage-context = Contexto { $percent }%
# In place of the cost: the model runs on this computer.
status-usage-local = Local
status-usage-tooltip = Clique para ver os detalhes
limit-daily = limite diário
limit-hours = limite de { $hours } horas
limit-minutes = limite de { $minutes } minutos

## pi setups: a pi of its own for a project

setups-not-a-list = "pi_setups" deve ser uma lista de configurações.
setups-no-name = A configuração { $number } em "pi_setups" não tem "name" e foi ignorada.
setups-duplicate = Duas configurações se chamam “{ $name }”; a segunda foi ignorada.
setups-project-twice = { $project } está nas configurações “{ $first }” e “{ $second }”; ele roda em “{ $first }”.
# pi is working in these projects, so their sessions were not restarted.
setups-reload-to-apply = A configuração do pi mudou para { $projects }. Recarregue as sessões (⌘⇧R) quando o pi terminar, para que elas a usem.
# The section of Settings.
setups-title = Configurações do pi
setups-about = Uma configuração diz como o pi roda para os projetos dela: qual pi e qual pasta de agente, com contas, configurações e extensões próprias. Um projeto que não está em nenhuma usa o pi padrão. Variáveis e argumentos do pi ficam no settings.json.
# The pi found on the system, with its own agent folder.
setups-default = Padrão
# The menu of a project in the sidebar.
setups-menu-title = Rodar este projeto com
setups-manage = Gerenciar configurações…
setups-new = Nova configuração
# The name a new setup gets.
setups-new-name = Configuração { $number }
setups-remove = Remover a configuração
setups-field-name = Nome
setups-field-agent-dir = Pasta do agente
setups-field-pi = pi
# Shown in the empty pi field of a setup.
setups-field-pi-placeholder = O pi encontrado no sistema
setups-projects = { $count ->
    [one] { $count } projeto
   *[other] { $count } projetos
}
# A setup also sets environment variables and arguments in settings.json.
setups-extras = Variáveis: { $variables }, argumentos: { $arguments }
# Above the list of model providers: whose accounts they are.
setups-providers-of = Contas de

## Setups on other machines

# Section on the Settings page: machines that run pi for the app, reached with ssh.
remote-title = Outras máquinas
remote-about = O pi roda em outra máquina e o aplicativo se conecta a ela por ssh. Se você fechar o aplicativo ou perder a conexão, o pi continua trabalhando lá. O acesso por ssh precisa funcionar sem senha. Na primeira conexão, o aplicativo coloca um pequeno programa auxiliar em ~/.pi-gpui nessa máquina; para removê-lo, apague a pasta.
remote-new = Adicionar máquina

# What comes after "ssh": a name from ~/.ssh/config or user@address.
remote-field-host = Endereço para ssh
remote-field-pi-placeholder = o pi encontrado nessa máquina
remote-connected = Conectado a { $host }
remote-connecting = Conectando a { $host }…
remote-installing = Preparando { $host }…
remote-retry = Conectar novamente
remote-reload = Recarregar o pi e as sessões abertas nesta máquina
remote-goes-on = O pi continua trabalhando em { $host }. O ponto verde na barra lateral mostra isso; você também pode pará-lo ali.
remote-add-project = Adicionar projeto
remote-no-projects = Ainda não há projetos
remote-folder-placeholder = Pasta nessa máquina
# The dialog that chooses a folder there. $name is the name of the setup.
remote-folder-title = Adicionar um projeto em { $name }
# In place of the version in the sidebar; very little room.
remote-no-pi = sem pi

# The panel of a machine, opened from its row in the sidebar.
machine-panel-open = Estado, sessões e atualizações desta máquina
# Under a number: how many pi processes there do this.
machine-panel-working = Trabalhando
machine-panel-asking = Esperam você
machine-panel-idle = Ociosas
machine-panel-system = Sistema
# Since when the machine is on; the value is one of the three times below.
machine-panel-uptime = Ligada há
# Busy cores on average over the last minute.
machine-panel-load = Carga
machine-panel-load-of = { $load } de { $cores } núcleos
machine-panel-memory = Memória em uso
machine-panel-disk-free = Livre no disco
# An amount of memory or disk, like "8 GB of 16 GB".
machine-panel-of = { $part } de { $total }
machine-panel-days = { $days } d { $hours } h
machine-panel-hours = { $hours } h { $minutes } min
machine-panel-minutes = { $minutes } min
machine-panel-check = Buscar atualizações
machine-panel-reload = Recarregar o pi
machine-panel-old-helper = O programa auxiliar desta máquina é de uma versão mais antiga do app. Ele é substituído quando você clica em “Recarregar o pi” e nada está trabalhando aqui.

remote-not-a-folder = Isso não é uma pasta.
remote-offline-title = Sem conexão com { $host }
remote-chip-offline = { $host }: sem conexão
remote-try-in-a-terminal = Teste em um terminal
remote-setups-not-a-list = "remote_setups" precisa ser uma lista de configurações.
remote-setups-no-host = A configuração { $number } em "remote_setups" não tem um "host" que o ssh possa usar e foi ignorada.
remote-upload-failed = Não foi possível copiar { $file } para { $host }: { $error }
remote-upload-folder = { $file } é uma pasta. Só é possível anexar arquivos a uma sessão em outra máquina.
remote-upload-too-big = { $file } é grande demais. Arquivos de até 100 MB podem ser copiados para outra máquina.

# Above the message field while the connection is lost.
remote-chat-offline = Sem conexão. O pi continua trabalhando em { $host }; conectando novamente…
remote-chat-sending = Enviando
remote-chat-cut-off = O pi parou enquanto não havia conexão, antes de terminar. Diga a ele para continuar.

# $reason is a sentence from below or ssh's own words.
machine-not-connected = Sem conexão com { $host }: { $reason }
machine-no-answer = { $host } não responde.
machine-lost = A conexão com { $host } foi perdida.
machine-no-login = { $host } recusou o acesso. O ssh precisa funcionar com uma chave, sem senha.
machine-unknown-host-key = O ssh ainda não conhece a chave de { $host }. Conecte-se uma vez por ssh em um terminal e confirme-a.
machine-no-ssh = Não foi possível iniciar o ssh: { $error }
machine-other-version = Em { $host } ainda trabalha o programa auxiliar de outra versão. Atualize o aplicativo nos dois computadores.
machine-unknown-system = { $host } usa { $system }. O aplicativo só pode rodar o pi lá no macOS e no Linux (x86_64 e arm64).
machine-program-missing = Falta o programa auxiliar para { $target } nesta versão do aplicativo.
machine-install-failed = Não foi possível iniciar o programa auxiliar em { $host }.
machine-pi-gone = O pi parou enquanto não havia conexão, por exemplo porque a máquina foi reiniciada. A sessão está salva; recarregue-a para continuar.

# After "pi stopped": why.
machine-pi-taken = Esta sessão foi aberta em outra janela ou em outro computador.
machine-wrong-project = Este projeto está em uma máquina que não aparece mais em nenhuma configuração.
pi-not-found-there = O pi não foi encontrado em { $host }. Instale-o lá ou informe o caminho nas configurações.

# Workbench additions
settings-mention-color = Menções de arquivos
settings-mention-color-about = Cor de destaque para referências de arquivos com @ nas mensagens. Qualquer cor hexadecimal pode ser definida em settings.json.
settings-mention-color-accent = Destaque
settings-mention-color-blue = Azul
settings-mention-color-green = Verde
settings-mention-color-amber = Âmbar
settings-mention-color-purple = Roxo
settings-mention-color-red = Vermelho
chat-commands-and-skills = Comandos e habilidades (/)
chat-menu-clone = Clonar sessão
chat-menu-copy-last = Copiar última resposta
chat-menu-export-html = Exportar HTML
chat-menu-session-info = Informações da sessão
chat-queue-followup = Adicionar à fila
chat-shell-mode = Modo shell (!comando)
chat-shell-placeholder = Executar um comando de shell neste projeto…
chat-steer = Direcionar
notify-needs-input = Aguardando sua entrada
notify-needs-input-title = Aguardando sua entrada: { $title }
notify-run-finished = Resposta concluída
settings-behavior = Comportamento
settings-notify-on-complete = Notificações de conclusão
settings-notify-on-complete-about = Enviar notificação na área de trabalho quando uma execução terminar ou precisar de entrada com a janela sem foco.
titlebar-session-actions = Ações da sessão
changes-ask-review = Pedir ao agente para revisar o arquivo
changes-ask-review-all = Pedir ao agente para revisar todas as alterações
changes-branch = Branch atual: { $branch }
changes-commit = Commit
changes-commit-placeholder = Mensagem do commit…
changes-commit-staged = Commit ({ $count })
changes-commit-tooltip = Confirmar alterações preparadas
changes-committed = Alterações confirmadas.
changes-committed-hash = Confirmado { $hash }.
changes-discard = Descartar
changes-discard-confirm = Descartar alterações não confirmadas em { $path }?
changes-discard-file = Descartar alterações
changes-none-staged = Nada preparado
changes-stage-all = Preparar todas as alterações
changes-stage-before-commit = Prepare pelo menos um arquivo antes de fazer commit.
changes-stage-file = Preparar arquivo
changes-staged-count = { $count } preparado(s)
changes-suggest-commit = Sugerir mensagem de commit
changes-unstage-all = Remover todos da preparação
changes-unstage-file = Remover da preparação
palette-cmd-quick-open = Abrir arquivo rapidamente…
palette-cmd-reload-sessions = Recarregar sessões
palette-commands-placeholder = Digite um comando, sessão ou @arquivo…
palette-files-placeholder = Abrir um arquivo neste projeto (ou digite > para comandos)…
palette-footer-hint = ↑↓ navegar · Enter abrir · Esc fechar · > comandos · @ arquivos
palette-group-app = App
palette-group-files = Arquivos
palette-group-session = Sessão
palette-group-view = Visualização
palette-indexing-files = Indexando arquivos do projeto…
palette-new-in-project = Nova sessão em { $project }
palette-no-matches = Nenhum resultado encontrado
palette-no-project = Abra um projeto primeiro para explorar arquivos
palette-tab-commands = Comandos
palette-tab-files = Arquivos
resources-about = Visualização somente leitura de { $folder } e da configuração .pi do projeto.
resources-endpoint-offline = Offline
resources-endpoint-online = Online · { $ms } ms
resources-endpoint-online-models = Online · { $ms } ms · { $count } modelos
resources-endpoint-remote = Remoto
resources-extensions-empty = Nenhuma extensão ou pacote instalado.
resources-extensions-title = Extensões e Pacotes
resources-loading = Inspecionando configuração do pi…
resources-mcp-empty = Nenhum servidor MCP configurado em mcp.json.
resources-mcp-title = Servidores MCP
resources-models-empty = Nenhum provedor local ou personalizado em models.json.
resources-models-title = Modelos Locais e Personalizados
resources-open-agent-dir = Abrir pasta do agente pi
resources-scope-global = Global
resources-scope-project = Projeto
resources-skills-empty = Nenhuma habilidade ou modelo de prompt encontrado.
resources-skills-title = Habilidades e Modelos de Prompt
resources-title = Extensões, Habilidades, MCP e Modelos
titlebar-command-palette = Paleta de comandos
chat-mode-ask = Perguntar
chat-mode-ask-tooltip = Modo de aprovação: confirmar edições e comandos de shell antes de executar. Clique para alternar (Auto / Perguntar / Plano).
chat-mode-auto = Auto
chat-mode-auto-tooltip = Modo automático: executar ferramentas sem confirmação. Clique para alternar (Auto / Perguntar / Plano).
chat-mode-plan = Plano
chat-mode-plan-tooltip = Modo plano: análise somente leitura; bloqueia edições e comandos de shell. Clique para alternar.
checkpoint-already-matches = Os arquivos já correspondem a este ponto de verificação.
checkpoint-checking-diff = Comparando arquivos com o ponto de verificação…
checkpoint-confirm-title = Restaurar os arquivos para antes desta mensagem?
checkpoint-files-will-change = { $count } arquivo(s) serão revertidos: { $files }
checkpoint-restore-and-rewind = Restaurar arquivos e voltar no chat
checkpoint-restore-failed = Não foi possível restaurar o ponto de verificação: { $error }
checkpoint-restore-only = Restaurar arquivos
checkpoint-restore-tooltip = Restaurar arquivos para o ponto de verificação antes deste turno
checkpoint-restored = { $count } arquivo(s) restaurados do ponto de verificação.
mission-active-sessions = Sessões abertas
mission-no-open-sessions = Nenhuma sessão aberta ainda. Inicie uma pela barra lateral.
mission-recent-sessions = Sessões recentes
mission-stat-projects = { $count } projetos
mission-stat-ready = { $count } prontas
mission-stat-running = { $count } em execução
mission-stat-waiting = { $count } aguardando
mission-status-waiting = Aguardando entrada
mission-subtitle = Visão geral ao vivo dos agentes ativos, aguardando entrada e recentes em todos os projetos.
mission-title = Controle de Missão
panel-terminal = Terminal
terminal-clear = Limpar tela (Ctrl+L)
terminal-copy = Copiar texto visível do terminal
terminal-exited = Shell encerrado
terminal-exited-code = Shell encerrado ({ $code })
terminal-restart = Reiniciar shell
terminal-new-tab = Nova aba do terminal
terminal-close-tab = Fechar aba do terminal
terminal-spawn-failed = Não foi possível iniciar o shell: { $error }
worktree-badge-tooltip = Worktree Git { $branch } (repositório principal: { $repo }). Clique para ações.
worktree-commit-first = Faça commit ou descarte alterações neste worktree antes de mesclar.
worktree-created = Worktree isolado criado na branch { $branch }.
worktree-creating = Criando worktree Git isolado…
worktree-failed = Não foi possível criar o worktree: { $error }
worktree-main-dirty = O repositório principal tem alterações não confirmadas. Faça commit ou stash antes de mesclar.
worktree-merge-back = Mesclar branch no repositório principal
worktree-merged = Mesclado { $branch } no repositório principal ({ $summary }).
worktree-merging = Mesclando { $branch } no repositório principal…
worktree-needs-commit = O repositório precisa de pelo menos um commit antes de criar um worktree.
worktree-new-session = Nova sessão worktree
worktree-remove = Remover worktree
worktree-removed = Worktree { $branch } removido.
worktree-stop-before-remove = Pare as sessões em execução neste worktree antes de removê-lo.
worktree-view-changes = Abrir painel de alterações
status-usage-unlimited = Ilimitado
status-usage-unlimited-local = Ilimitado (local)
status-usage-tokens = { $tokens } tok
limit-quota = limite de cota
status-limit-quota = Cota
changes-branch-none = Nenhum commit na branch à frente de { $base }.
changes-ci-failed = { $count } falhou
changes-create-pr = Criar PR
changes-create-pr-tooltip = Criar ou abrir um pull request no GitHub
changes-discard-hunk = Descartar este bloco
changes-discard-hunk-confirm = Descartar o bloco #{ $hunk } em { $path }? Isso não pode ser desfeito.
changes-fix-ci = Corrigir CI
changes-fix-ci-tooltip = Pedir ao agente ativo para investigar e corrigir falhas de CI
changes-open-in-editor = Abrir no editor externo
changes-pr-checking = Verificando PR…
changes-pr-created = Pull request criado
changes-publish-branch = Publicar
changes-publish-branch-tooltip = Enviar { $branch } e configurar rastreamento remoto
changes-push = Push
changes-push-ahead-behind = Enviar branch ({ $ahead } à frente, { $behind } atrás)
changes-push-tooltip = Enviar alterações confirmadas ao remoto
changes-pushed-branch = { $branch } enviada
changes-scope-branch = Branch
changes-scope-branch-tooltip = Mostrar todos os commits da branch em relação a { $base }
changes-scope-working = Local
changes-scope-working-tooltip = Mostrar alterações não confirmadas
changes-stage-hunk = Preparar este bloco
changes-unstage-hunk = Remover este bloco da preparação
changes-view-split = Dividido
changes-view-split-tooltip = Visualização lado a lado
changes-view-unified = Unificado
changes-view-unified-tooltip = Visualização unificada
