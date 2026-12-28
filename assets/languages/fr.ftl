# Pi GPUI in French. The source of every text is en.ftl next to this file;
# a text that is missing here is shown in English.
#
# Keep the ids and the { $names } as they are. Shortcuts are written the macOS
# way (⌘⇧R); on Linux and Windows the app shows them as Ctrl+Shift+R.

# The name of this language, in the language itself.
language-name = Français

## The menu bar

menu-about = À propos de Pi GPUI
menu-check-for-updates = Rechercher des mises à jour…
menu-settings = Réglages…
menu-services = Services
menu-hide = Masquer Pi GPUI
menu-hide-others = Masquer les autres
menu-show-all = Tout afficher
menu-quit = Quitter Pi GPUI
menu-file = Fichier
menu-new-session = Nouvelle session
menu-close-session = Fermer la session
menu-reload-sessions = Recharger les sessions du projet
menu-reload-all-sessions = Recharger toutes les sessions
menu-add-project = Ajouter un projet…
menu-search-sessions = Rechercher dans les sessions…
menu-edit = Édition
menu-undo = Annuler
menu-redo = Rétablir
menu-cut = Couper
menu-copy = Copier
menu-paste = Coller
menu-select-all = Tout sélectionner
menu-find = Rechercher…
menu-find-next = Rechercher le suivant
menu-find-previous = Rechercher le précédent
menu-view = Présentation
menu-left-panel = Panneau de gauche
menu-right-panel = Panneau de droite
menu-files = Fichiers
menu-changes = Modifications
menu-session-tree = Arbre de la session
menu-change-model = Changer de modèle
menu-toggle-details = Déplier ou replier les détails des étapes
menu-bigger-text = Texte plus grand
menu-smaller-text = Texte plus petit
menu-default-text-size = Taille de texte par défaut
menu-enter-full-screen = Plein écran
menu-window = Fenêtre
menu-minimize = Réduire
menu-zoom = Zoom

## The title bar

titlebar-working = En cours
titlebar-ready = Prêt
titlebar-stopped = Arrêté
titlebar-settings = Réglages
titlebar-search = Rechercher
titlebar-session-tree = Arbre de la session
titlebar-collapse-step-details = Replier les détails des étapes
titlebar-expand-step-details = Déplier les détails des étapes
titlebar-settings-and-more = Réglages et plus
titlebar-left-panel = Panneau de gauche
titlebar-right-panel = Panneau de droite
titlebar-downloading = Téléchargement de { $version }
titlebar-restart-to-update = Redémarrer pour mettre à jour
titlebar-downloaded = Pi GPUI { $version } est téléchargé
titlebar-dismiss = Ignorer
titlebar-minimize = Réduire
titlebar-restore = Restaurer
titlebar-maximize = Agrandir
titlebar-close = Fermer

## The side panels

panel-projects = Projets
panel-files = Fichiers
panel-changes = Modifications

## Tabs and the sidebar

hub-empty-no-projects = Ajoutez un dossier de projet pour commencer
hub-empty-no-session = Choisissez une session à gauche ou commencez-en une nouvelle
hub-add-project = Ajouter un projet
hub-new-session = Nouvelle session
hub-close-question = Fermer « { $title } » ?
hub-close-about = pi travaille encore dans cette session. La fermer arrête le travail. La session elle-même est conservée.
hub-close = Fermer
hub-stop-pi = Arrêter pi
hub-stop-question = Arrêter pi dans « { $title } » ?
hub-stop = Arrêter
hub-cancel = Annuler
hub-projects-not-saved = Impossible d’enregistrer la liste des projets : { $error }
hub-close-all-sessions = Fermer toutes les sessions
hub-settings = Réglages
hub-close-settings = Fermer les réglages
hub-close-session = Fermer la session
hub-close-file = Fermer le fichier
hub-search-sessions = Rechercher dans les sessions
# The menu of a side panel.
hub-move-to-the-left = Déplacer à gauche
hub-move-to-the-right = Déplacer à droite
hub-hide-panel = Masquer le panneau
hub-check-for-updates = Rechercher des mises à jour
hub-about = À propos de Pi GPUI
hub-quit = Quitter
hub-reload-project = Recharger les sessions de ce projet
hub-remove-while-running = Un travail est en cours : arrêtez-le d’abord
hub-remove-project = Retirer de la liste
hub-hide-hidden-sessions = Masquer les sessions cachées
hub-no-sessions-yet = Pas encore de session
hub-loading-sessions = Chargement des sessions…
# The "…" button on a session of the sidebar.
hub-more = Plus
# The eye button on a session of the sidebar.
hub-show-hidden-toggle = Afficher
hub-hide-toggle = Masquer
hub-move-to-trash = Mettre à la corbeille
hub-rename = Renommer
hub-show-session = Afficher la session
hub-hide-session = Masquer la session
hub-delete-menu = Supprimer…
hub-session-name = Nom de la session
hub-pi-not-ready = pi n’est pas encore prêt ; réessayez dans un instant.
# { $holder } is the name of another program, or the text of hub-another-app.
hub-rename-open-elsewhere = Cette session est ouverte dans { $holder }. Renommez-la là-bas ou fermez-la d’abord.
hub-could-not-rename = Impossible de renommer la session : { $error }
hub-close-all-about = La fermeture arrête le travail en cours. Les sessions elles-mêmes sont conservées.
hub-close-all = Tout fermer
hub-delete-question = Supprimer « { $title } » ?
hub-delete-about = Le fichier de la session va à la corbeille, d’où il peut encore être restauré.
hub-delete-confirm = Supprimer
hub-delete-open-elsewhere = Cette session est ouverte dans { $holder }. Fermez-la d’abord là-bas.
hub-could-not-delete = Impossible de supprimer la session : { $error }
hub-hidden-sessions = { $count ->
    [one] { $count } session cachée
   *[other] { $count } sessions cachées
}
hub-close-all-question = { $count ->
    [one] pi travaille dans une session. Tout fermer quand même ?
   *[other] pi travaille dans { $count } sessions. Tout fermer quand même ?
}

## Notices and questions of the window

hub-up-to-date = Pi GPUI { $version } est à jour.
hub-update-ready = Pi GPUI { $version } est prêt : utilisez « Redémarrer pour mettre à jour » dans la barre de titre.
hub-update-available = Pi GPUI { $version } est disponible : cliquez dessus en bas du panneau gauche pour voir les changements et le télécharger.
hub-update-failed = Échec de la mise à jour : { $error }
hub-updated = Mis à jour vers Pi GPUI { $version } (depuis { $previous }).
hub-restart-question = pi travaille encore. Redémarrer quand même ?
hub-restart-about = Le travail en cours s’arrête ; les sessions elles-mêmes sont enregistrées.
hub-restart = Redémarrer
hub-reload = Recharger
hub-plugin-needs-session = Ouvrez d’abord une session : le plugin n’a nulle part où insérer du texte.
# A pi-gpui:// link that points to a folder that is gone.
hub-link-no-project = Impossible d’ouvrir { $url } : ce dossier de projet n’existe pas.
# The button of the folder picker.
hub-add = Ajouter
hub-picker-failed = Impossible d’ouvrir le sélecteur de dossier : { $error }
hub-project-still-running = Un travail est encore en cours dans « { $project } ». Arrêtez-le avant de retirer le projet.
hub-add-a-project-first = Ajoutez d’abord un projet.
hub-another-app = une autre application
hub-open-elsewhere = Cette session est ouverte dans { $holder }. Fermez-la d’abord là-bas : pi ne protège pas un fichier de session contre deux écritures en même temps.
hub-pi-being-checked = pi est encore en cours de vérification, réessayez dans un instant.
hub-pi-not-ready-steps = pi n’est pas prêt : voyez les étapes dans la zone principale.
hub-reload-question = { $count ->
    [one] pi travaille dans une session. Recharger quand même ?
   *[other] pi travaille dans { $count } sessions. Recharger quand même ?
}
hub-reloaded = { $count ->
    [one] { $count } session rechargée.
   *[other] { $count } sessions rechargées.
}

## When pi is missing, too old or too new

setup-checking-pi = Vérification de pi…
# The chip at the bottom of the sidebar.
setup-chip-not-installed = pi n’est pas installé
setup-chip-did-not-start = pi n’a pas démarré
setup-chip-update-needed = pi { $version } · mise à jour nécessaire
setup-chip-not-supported = pi { $version } · pas encore pris en charge
setup-install-title = Installez pi pour commencer
setup-install-about = Pi GPUI est une fenêtre pour l’agent de code pi. Installez pi une fois ; vos modèles, extensions et sessions sont partagés avec le terminal.
setup-update-title = Mettez pi à jour
setup-update-about = pi { $version } est installé. Cette application a besoin de pi { $needed } ou plus récent.
setup-newer-title = pi { $major }.{ $minor } est plus récent que cette application
setup-newer-about = Cette version de Pi GPUI prend en charge pi { $major }.x. Une version plus récente de l’application pourra prendre en charge pi { $installed }.
setup-failed-title = Impossible de démarrer pi
setup-failed-about = pi a été trouvé, mais `pi --version` n’a pas répondu.
setup-copy = Copier
setup-check-again = Vérifier à nouveau
setup-checks-on-return = Vérifie aussi à nouveau quand vous revenez dans l’application
# Above a command to copy.
setup-installer = Installeur
setup-npm = Ou avec npm (Node.js 22.19+)
setup-pi-documentation = Documentation de pi
setup-unusual-place = Installé à un endroit inhabituel ? Indiquez son chemin dans PI_EXECUTABLE et rouvrez l’application.
setup-run-in-a-terminal = À lancer dans un terminal
setup-update-with-npm = Installé avec npm ? Relancez plutôt la commande npm install.
setup-found = { $program } trouvé
setup-check-for-updates = Rechercher des mises à jour
setup-check-pi-again = Vérifier pi à nouveau
setup-found-version = pi { $version } trouvé dans { $program }
setup-error = Erreur
setup-needs-node = pi a besoin de Node.js 22.19 ou plus récent dans le même PATH.

## Chat

chat-message-placeholder = Message pour pi…
# The name of a pasted picture in the message field.
attachment-image = Image { $number }
chat-link-checking = Vérification de { $session }
chat-link-open = Ouvrir { $session }
chat-link-project-missing = le projet { $project } n’est pas dans la barre latérale
chat-link-add-project = Cette session appartient à { $folder }. Ajoutez ce projet à la barre latérale pour l’ouvrir ici.
chat-link-current = C’est la session dans laquelle vous êtes
chat-new-session = Nouvelle session
chat-could-not-start = Impossible de démarrer { $program } : { $error }
chat-pi-is-not-connected = pi n’est pas connecté
chat-unrecognized-line-from-pi = Ligne de pi non reconnue : { $line }
chat-run-stopped = Travail arrêté.
chat-retry = Nouvel essai { $attempt }/{ $attempts } : { $error }
chat-retries-did-not-help = Les nouveaux essais n’ont pas suffi
chat-compaction-failed = Échec du compactage
chat-extension-error = Erreur de l’extension { $extension } : { $error }
chat-unknown-error = erreur inconnue
chat-go-back-not-in-tree = Impossible d’y aller : ce message n’est pas dans l’arbre de la session de pi.
# What /session prints. { $context } is one of the two lines after this one.
chat-info =
    Session : { $file }
    Messages : { $from_you } de vous, { $answers } réponses, { $tool_calls } appels d’outils.
    Tokens : { $input } en entrée, { $output } en sortie, { $cache_read } lus depuis le cache.
    Coût : ${ $cost }.
    { $context }
chat-info-not-saved = pas encore enregistrée
chat-info-context = Contexte : { $tokens } sur { $window } ({ $percent } %).
chat-info-context-unknown = Contexte : inconnu jusqu’à la prochaine réponse.
chat-copied-the-last-answer = Dernière réponse copiée.
chat-nothing-to-copy = Il n’y a pas encore de réponse à copier.
chat-exported-to = Exporté vers { $path }
chat-wait-to-clone = Attendez que pi soit libre, puis clonez.
chat-name-usage = Usage : /name <nouveau nom de la session>
chat-wait-to-compact = Attendez que pi ait fini, puis compactez.
chat-wait-to-move = Attendez que pi soit libre, puis déplacez-vous dans l’arbre.
chat-move-needs-extension = Se déplacer dans l’arbre nécessite l’extension pi de l’application, qui n’a pas pu être écrite dans le dossier de données de l’application.
chat-fork-not-a-point = Impossible de bifurquer : pi ne compte pas ce message comme point de bifurcation.
chat-fork-cancelled = Une extension a annulé la bifurcation.
chat-search-models = Rechercher des modèles…
chat-unknown-status = état inconnu
chat-pi-exited = pi s’est arrêté ({ $status }).
chat-status-forking = Bifurcation…
chat-status-moving = Déplacement dans l’arbre de la session…
chat-status-compacting = Compactage du contexte…
chat-status-loading = Chargement de l’historique…
chat-status-sending = Envoi…
chat-status-waiting = En attente de votre réponse…
chat-status-running = { $tool } en cours…
chat-status-writing = Écrit…
chat-status-thinking = Réfléchit…
chat-status-working = Travaille…
chat-model = Modèle
chat-restart-pi = Redémarrer pi
chat-steering-message = Message de guidage
chat-live-log = Journal en direct
chat-full-log = Journal complet
chat-summary-branch = Résumé de la branche que vous avez quittée
chat-summary-compacted = Contexte compacté
chat-summary-stopped = Compactage arrêté
chat-summary-failed = Échec du compactage : { $reason }
chat-summary-tokens = { $before } → { $after } tokens
chat-summary-from-tokens = depuis { $before } tokens
chat-fork-from-this-message = Bifurquer depuis ce message
chat-fork-after-this-turn = Bifurquer après ce tour
chat-go-back-to-message = Revenir et modifier ce message
chat-go-back-to-this-answer = Revenir à cette réponse
chat-loading-models = Chargement des modèles…
chat-no-models-match = Aucun modèle ne correspond
chat-thinking-level = Réflexion
chat-change-model = Changer de modèle
chat-to-stop = pour arrêter
# Next to the keys, like "to stop": the message waits until pi is done.
chat-to-queue = pour mettre en file
chat-steer-the-run = Guider le travail
chat-queued-header = En file d’attente ({ $count })
# After a run was stopped or failed: nothing is sent by itself until then.
chat-queue-held = En file d’attente ({ $count }), envoi après votre prochain message
chat-queue-steer-now = Réorienter maintenant
chat-queue-send-now = Envoyer maintenant
chat-queue-edit = Modifier le message en file
chat-queue-remove = Retirer de la file
chat-send = Envoyer
chat-bash-already-running = Une commande shell est déjà en cours. Appuyez d’abord sur Échap pour l’arrêter.
chat-bash-cancelled = Commande annulée.
chat-bash-exit-code = Terminé avec le code { $code }
chat-run-shell-command = Exécuter la commande shell
chat-shell-input = Commande shell, pi voit la sortie
chat-shell-input-private = Commande shell, invisible pour pi
chat-stop = Arrêter
chat-compact-context = Compacter le contexte
chat-attach-files = Joindre des fichiers ou dossiers
chat-attach-prompt = Joindre
chat-loading-session-history = Chargement de l’historique de la session…
chat-ready = Prêt
# $key is the key that sends, like "Enter" or "⌘↩".
chat-empty-hint = Décrivez une tâche ci-dessous. { $key } l’envoie à pi.
chat-provider-error = Erreur du fournisseur
chat-response-interrupted = Réponse interrompue.
chat-hide-output = Masquer la sortie
chat-show-output = Afficher la sortie
chat-hide-details = Masquer les détails
chat-show-details = Afficher les détails
chat-show-in-full = Afficher en entier
chat-hide-summary = Masquer le résumé
chat-show-summary = Afficher le résumé
chat-hide-thought = Masquer la réflexion
chat-show-thought = Afficher la réflexion
chat-open-file = Ouvrir le fichier
# Under the first lines of a tool's output.
chat-more-lines = { $count ->
    [one] … { $count } ligne de plus
   *[other] … { $count } lignes de plus
}
# Above the last lines of a tool's output.
chat-earlier-lines = { $count ->
    [one] … { $count } ligne précédente
   *[other] … { $count } lignes précédentes
}
# How fast an answer was written: "48 tok/s", "1.2k tokens in 25.7 s".
chat-speed-rate = { $rate } tok/s
chat-speed-detail = { $tokens } tokens en { $seconds } s
chat-copy-code = Copier le code
chat-copy-as-markdown = Copier en Markdown
chat-copy-message = Copier le message
# Inside "Retry 2/3: …" when pi gives no reason.
chat-provider-error-short = erreur du fournisseur

## Chat: the command menu, the session tree and the context ring

chat-select = Choisir
chat-complete = Compléter
chat-run = Lancer
chat-add-the-skill = Ajouter le skill
chat-add-the-file = Ajouter le fichier
chat-loading-files = Chargement des fichiers…
chat-close = Fermer
chat-loading-the-session-tree = Chargement de l’arbre de la session…
chat-tree-empty = Rien ici pour l’instant : envoyez d’abord un message.
chat-your-message = Votre message
chat-answer = Réponse
chat-compaction-summary = Résumé du compactage
chat-branch-summary = Résumé de branche
chat-session-tree = Arbre de la session
# Under the title: "12 entries, 2 branch points".
chat-tree-summary = { $entries ->
    [one] { $entries } entrée
   *[other] { $entries } entrées
}, { $branches ->
    [0] aucune branche
    [one] { $branches } point de bifurcation
   *[other] { $branches } points de bifurcation
}
chat-move = Se déplacer
chat-branches = Branches
chat-go-here = Aller ici
chat-go-here-summarize = Aller ici et résumer la branche quittée
chat-fork-into-a-new-session = Bifurquer dans une nouvelle session
chat-context-compacted = Contexte compacté
chat-branch-summary-of = Résumé de branche : { $text }
# Who wrote an entry of the tree.
chat-tree-you = Vous
# A mark on the entry of the tree the session is at.
chat-tree-current = actuelle
chat-context-used = Contexte utilisé à { $percent } %
chat-context-usage = Utilisation du contexte
chat-context-used-of = { $percent } % utilisé · { $tokens } / { $window } tokens
chat-context-known-later = Connu après la prochaine réponse · { $window } tokens
chat-unknown-for-this-model = Inconnu pour ce modèle
chat-compacts-automatically-at = Compactage automatique à { $percent } %
chat-automatic-compaction-is-off = Le compactage automatique est désactivé
chat-context-window = Fenêtre de contexte
chat-last-turn = Dernier tour
chat-cache-share = { $percent } % depuis le cache
chat-expires-in = Expire dans
# Instead of the time left, in "Expires in".
chat-cache-expired = expiré
chat-prompt-cache = Cache du prompt
chat-plan-limits = Limites de l’abonnement
# { $time } is one of the "until" texts below: "3 hr 25 min".
chat-resets-in = remise à zéro dans { $time }
# { $limit } is one of the "limit" texts below: "weekly limit".
chat-limit-used = { $percent } % de la { $limit }
chat-last-answer = Dernière réponse
chat-speed = Vitesse
chat-written = Écrit
chat-this-session = Cette session
chat-input-output = Entrée / sortie
chat-cache-read-write = Cache : lecture / écriture
chat-cost = Coût
chat-subscription = Abonnement

## Chat: the commands after "/"

# Where a command of the menu comes from, shown next to it.
slash-source-app = application
slash-source-extension = extension
slash-source-prompt = prompt
slash-source-skill = skill
# What a command takes after its name: square brackets when it also runs
# without it.
slash-arguments-instructions = [instructions]
slash-arguments-provider = [fournisseur]
slash-arguments-name = <nom>
slash-compact = Résumer l’historique ancien pour libérer du contexte
slash-tree = Parcourir l’arbre de la session et aller à un autre point
slash-fork = Bifurquer une nouvelle session depuis un de vos messages (ouvre l’arbre)
slash-clone = Copier cette session dans une nouvelle
slash-model = Changer de modèle
slash-login = Connecter pi à un fournisseur de modèles
slash-logout = Déconnecter pi d’un fournisseur de modèles
slash-new = Commencer une nouvelle session
slash-name = Renommer cette session
slash-session = Afficher les infos, l’utilisation et le coût de la session
slash-copy = Copier la dernière réponse
slash-export = Exporter la session en HTML

## Chat: a question from pi or a plugin

# In the message field while a question waits for typed text.
dialog-answer-placeholder = Tapez votre réponse. Entrée l’envoie, Échap annule.
dialog-yes = Oui
dialog-no = Non
dialog-answer-below = Répondez dans le champ de message ci-dessous
dialog-empty-answer = (réponse vide)
dialog-cancelled = Annulé
dialog-closed = Plus de réponse attendue
# What the keys under a question do: "↑↓ choose", "Enter answer", "Esc cancel".
dialog-key-choose = choisir
dialog-key-answer = répondre
dialog-key-send = envoyer
dialog-key-cancel = annuler
dialog-or-type = ou tapez ci-dessous le numéro ou votre propre réponse
dialog-pi-is-asking = pi demande
dialog-pi-asked = pi a demandé

## Chat: the full output of a command

log-lines = { $count ->
    [one] { $count } ligne
   *[other] { $count } lignes
}
log-loading = Chargement du journal complet…
log-file-gone = Le journal complet n’existe plus ({ $error }) ; voici ce que pi a transmis.
log-showing-the-end = Affichage des 16 derniers Mo ; { $megabytes } Mo de plus se trouvent dans le fichier journal.
log-live = En direct : la sortie la plus récente (pi envoie jusqu’à 2 000 lignes ou 50 Ko). Le journal complet s’ouvre ici à la fin de la commande.
log-cut-and-gone = pi a tronqué cette sortie, et son fichier journal complet n’existe plus.
log-no-output-yet = Pas encore de sortie…
log-no-output = Aucune sortie.
log-copy-the-log = Copier le journal
log-call = Appel
log-output = Sortie
log-copy-the-call = Copier l'appel
log-open-in-editor = Ouvrir dans l’éditeur
log-close = Fermer

## Chat: links to other sessions in a tool call

# A short reason next to a link that cannot be opened, then the long one for
# its tooltip.
link-file-not-found = fichier introuvable
link-file-not-found-long = { $file } n’existe pas.
link-unreadable = illisible
link-unreadable-long = Impossible de lire { $file } : { $error }.
link-not-a-session = pas une session pi
link-not-a-session-long = { $file } n’est pas un fichier de session pi.

## Plugins

plugin-show = Afficher
plugin-hide = Masquer
plugin-cancel = Annuler
# What the keys under a plugin's question do: "Enter submit", "Esc cancel".
plugin-key-submit = valider
plugin-key-next = suivant
plugin-key-cancel = annuler
plugin-key-move = se déplacer
plugin-key-toggle = basculer
plugin-key-pick = choisir
# Under a field for a secret such as an API key.
plugin-secret-note = Va au plugin, pas au modèle ni au chat
plugin-next = Suivant
plugin-back = Retour
# On a view a plugin draws in a tool call, such as a game.
plugin-playing-elsewhere = En cours dans un message plus récent
plugin-release-keyboard = Échap pour libérer le clavier
plugin-click-to-play = Cliquez pour jouer
plugin-starting = Démarrage de { $title }…
plugin-type-your-answer = Tapez votre réponse
plugin-other = Autre
plugin-already-loaded = Le plugin { $id } est déjà chargé ; la copie dans { $folder } a été ignorée.
plugin-not-loaded = Plugins non chargés : { $errors }
plugin-input = Saisie
plugin-secret-placeholder = Collez ou tapez la valeur
plugin-submit = Valider
plugin-unavailable = Le plugin « { $name } » n’est pas disponible : { $error }
plugin-no-messages = Le plugin « { $name } » n’accepte pas de messages : { $error }
plugin-could-not-start = Impossible de démarrer le plugin « { $name } » : { $error }
plugin-stopped = Le plugin « { $name } » s’est arrêté sur une erreur. { $details }

## Search in sessions

search-placeholder = Rechercher dans les sessions…
search-match-case = Respecter la casse
search-match-whole-words = Mots entiers
search-use-regular-expression = Expression régulière
search-invalid-regular-expression = Expression régulière invalide : { $error }
search-about = Cherche dans ce que vous avez écrit et ce que pi a répondu, dans les sessions de tous les projets de la barre latérale. La sortie des outils n’est pas parcourue.
search-no-matches = Aucun résultat
# { $matches } and { $sessions } are numbers that pick the form; { $shown } is
# { $matches } written for reading: "1,204".
search-found = { $matches ->
    [one] { $shown } résultat
   *[other] { $shown } résultats
} dans { $sessions ->
    [one] { $sessions } session
   *[other] { $sessions } sessions
}
# { $found } is the text above.
search-found-truncated = { $found }. Arrêt à { $limit } : affinez la recherche pour voir le reste
search-matches = { $matches ->
    [one] { $shown } résultat
   *[other] { $shown } résultats
}
search-searching = Recherche
search-more-lines = D’autres lignes correspondent dans cette session ; ouvrez-la pour les voir.
# The title of the search.
search-title = Rechercher dans les sessions
search-close-search = Fermer la recherche
search-regex-too-big = l’expression régulière est trop grande
search-untitled-session = Session sans titre

## Find in the session (⌘F): a bar over the messages

find-placeholder = Rechercher dans cette session…
find-no-matches = Aucun résultat
find-previous = Résultat précédent
find-next = Résultat suivant
find-close = Fermer

## The Changes panel

changes-modified = Modifié
changes-added = Ajouté
changes-deleted = Supprimé
changes-renamed = Renommé
changes-untracked = Non suivi
changes-renamed-from = Renommé depuis { $path }
# Above the list: "3 files  +12 −4".
changes-files = { $count ->
    [one] { $count } fichier
   *[other] { $count } fichiers
}
changes-more-lines = { $count ->
    [one] { $count } ligne de plus non affichée
   *[other] { $count } lignes de plus non affichées
}
changes-binary-file = Fichier binaire
changes-no-text-changes = Aucune modification de texte
changes-no-session = Ouvrez une session pour voir les modifications de son projet.
changes-reading-git-diff = Lecture de git diff…
changes-not-a-repository = Ce projet n’est pas un dépôt git.
changes-git-diff-failed = git diff a échoué : { $error }
changes-none = Aucune modification par rapport à HEAD.
changes-title = Arbre de travail par rapport à HEAD
changes-refresh = Actualiser
changes-unified = Unifié
changes-split = Côte à côte
changes-split-needs-room = Le panneau est trop étroit pour deux colonnes
changes-could-not-run-git = impossible de lancer git : { $error }
changes-git-exited-with = git s’est terminé avec { $status }
changes-review-add-comment = Ajouter un commentaire de revue sur cette ligne
changes-review-clear = Effacer tous les commentaires
changes-review-comment-placeholder = Écrire un commentaire de revue pour l'agent…
changes-review-count =
    { $count ->
        [one] 1 commentaire de revue
       *[other] { $count } commentaires de revue
    }
changes-review-delete = Supprimer le commentaire
changes-review-edit = Modifier le commentaire
changes-review-save = Enregistrer
changes-review-send = Envoyer à l'agent

## The Files panel

files-reveal-in-finder = Afficher dans le Finder
files-show-in-file-manager = Afficher dans le gestionnaire de fichiers
files-no-session = Ouvrez une session pour voir les fichiers de son projet.
files-could-not-read = Impossible de lire le dossier : { $error }
files-empty = Ce dossier est vide.
files-refresh = Actualiser
files-open-in-editor = Ouvrir dans l’éditeur
files-add-to-message = Ajouter au message
files-copy-relative-path = Copier le chemin relatif

## The file viewer

file-loading = Chargement…
file-empty = Ce fichier est vide.
file-binary = Fichier binaire, non affiché ici.
file-too-large = Ce fichier dépasse { $megabytes } Mo et est trop volumineux pour être affiché ici.
file-read-failed = Impossible de lire le fichier : { $error }
file-image-failed = Impossible d’afficher l’image : { $error }
file-image-too-large = Cette image est trop grande pour être affichée ici.
file-preview = Aperçu
file-source = Source
file-wrap = Retour à la ligne
file-wrap-hint-on = Les lignes longues sont coupées
file-wrap-hint-off = Les lignes longues défilent horizontalement
file-edit = Modifier
file-edit-hint = Modifier ce fichier
file-edit-too-large = Les fichiers de plus de 100 Ko ne peuvent pas être modifiés ici
file-edit-not-utf8 = Seul le texte UTF-8 peut être modifié ici
file-edit-done = Terminé
file-save = Enregistrer
file-save-hint = Enregistrer le fichier
file-save-failed = Échec de l’enregistrement : { $error }
file-unsaved = Modifications non enregistrées
file-disk-changed = Le fichier a changé sur le disque depuis que vous le modifiez.
file-disk-gone = Le fichier a été supprimé du disque. Votre texte est toujours ici.
file-disk-load = Charger le fichier
file-disk-overwrite = Écraser
file-close-dirty-question = Enregistrer les modifications de { $name } ?
file-close-dirty-about = Sinon, elles seront perdues.
file-close-discard = Ne pas enregistrer
file-changes-count = ±{ $count }
file-changes-count-hint = Aller au changement suivant depuis HEAD
file-find-placeholder = Rechercher dans ce fichier…
file-find-count = { $current } sur { $total }
file-find-count-more = { $current } sur { $total }+
# { $count } is a number that picks the form; { $shown } is { $count }
# written for reading: "1,204".
file-status-lines = { $count ->
    [one] { $shown } ligne
   *[other] { $shown } lignes
}
file-status-chars = { $count ->
    [one] { $shown } caractère
   *[other] { $shown } caractères
}
file-status-eol-mixed = fins de ligne mixtes
# The size of the file in the footer of a file tab. { $size } is the number
# in that unit: "512", "1.5".
file-status-bytes = { $size } o
file-status-kilobytes = { $size } Ko
file-status-megabytes = { $size } Mo
file-status-gigabytes = { $size } Go

## Settings

settings-no-such-theme = Aucun thème « { $name } » dans le dossier des thèmes ; l’apparence du système est utilisée.
settings-could-not-save = impossible d’enregistrer : { $error }
settings-not-an-object = le fichier doit contenir un seul objet JSON
settings-theme-file-empty = "themes" ne contient aucun thème
settings-theme-needs-background = il faut une couleur "background" (ou "style": {"{"}"editor.background"{"}"})
# A value typed into a setting of a plugin. { $setting } is its title.
settings-does-not-fit = « { $text } » ne convient pas pour { $setting }.
settings-theme-not-loaded = Thème non chargé : { $error }
settings-width-standard = Standard
settings-width-wide = Large
settings-width-full = Pleine
settings-new-theme = Nouveau thème
settings-could-not-create-a-theme = Impossible de créer un thème : { $error }
settings-open-the-themes-folder = Ouvrir le dossier des thèmes
# The buttons around a text size.
settings-smaller = Plus petit
settings-larger = Plus grand
settings-title = Réglages
settings-about = Enregistrés dans { $file }. Le fichier fait foi : modifiez-le à la main ou laissez un agent le changer, l’application l’applique à l’enregistrement.
settings-open-settings-json = Ouvrir settings.json
settings-file-unreadable = settings.json n’a pas pu être lu, les réglages précédents restent en vigueur : { $error }
settings-model-providers = Fournisseurs de modèles
settings-language = Langue
settings-language-about = La langue de l’interface. Système suit les langues de votre appareil. Ce qu’écrivent pi et le modèle reste tel quel.
# The first choice of the language: follow the system.
settings-language-system = Système
settings-your-languages = Vos langues
settings-your-languages-about = Fichiers Fluent dans { $folder }. Un fichier portant le nom d’une nouvelle langue, comme de.ftl, l’ajoute ; un fichier portant le nom d’une langue ci-dessus change ses textes. Les modifications s’appliquent à l’enregistrement.
settings-new-language = Nouvelle langue
settings-could-not-create-a-language = Impossible de créer un fichier de langue : { $error }
settings-open-the-languages-folder = Ouvrir le dossier des langues
settings-appearance = Apparence
settings-theme-palette = Palette du thème
settings-theme-palette-about = Couleurs intégrées pour l’interface et le code.
settings-theme-mode = Mode du thème
settings-mode-system = Système
settings-mode-light = Clair
settings-mode-dark = Sombre
settings-theme-mode-about = Système suit l’apparence claire ou sombre de votre appareil.
settings-your-themes = Vos thèmes
settings-your-themes-about = Fichiers JSON dans { $folder }. Six couleurs suffisent ; les thèmes Zed fonctionnent aussi. Les modifications s’appliquent à l’enregistrement.
settings-chat-width = Largeur du chat
settings-chat-width-about = Les messages et le champ de message font au plus { $width } px de large. Une autre largeur peut être définie dans settings.json.
settings-chat-width-full-about = Les messages et le champ de message occupent toute la largeur de la fenêtre.
settings-scrollbar = Barres de défilement
settings-scrollbar-about = Système suit votre appareil : sur macOS, le réglage « Afficher les barres de défilement » ; sur Windows et Linux, toujours visibles.
settings-scrollbar-system = Système
settings-scrollbar-always = Toujours
settings-scrollbar-never = Jamais
settings-file-tabs = Onglets de fichiers
settings-file-tabs-about = Où s’ouvrent les fichiers du panneau Fichiers.
settings-file-tabs-tabs = Onglets
settings-file-tabs-pane = Panneau latéral
settings-send-key = Envoyer les messages avec
settings-send-key-about = « Comme dans pi » utilise les touches de keybindings.json dans le dossier de pi. Avec la combinaison, Entrée commence une nouvelle ligne.
settings-send-key-pi = Comme dans pi
settings-status-bar = Barre d’état
settings-status-bar-about = La barre du bas avec le modèle, son contexte et les limites de votre abonnement.
settings-status-bar-show = Afficher
settings-status-bar-hide = Masquer
settings-fonts = Polices
settings-interface-font = Police de l’interface
settings-interface-font-about = Famille de police de toute l’interface. ".SystemUIFont" est la police du système.
settings-interface-size = Taille de l’interface
settings-interface-size-about = Agrandit ou réduit l’interface : son texte, ses icônes, ses lignes et ses boutons. Les messages et le code gardent leurs propres tailles.
settings-message-size = Taille des messages
settings-message-size-about = Taille du texte de vos messages et des réponses de l’agent.
settings-code-font = Police du code
settings-code-font-about = Famille de police des blocs de code, de la sortie des outils et du code en ligne.
settings-code-size = Taille du code
settings-code-size-about = Taille du texte des blocs de code dans les messages et des fichiers ouverts.
settings-updates = Mises à jour
settings-auto-update = Mises à jour de l’application
settings-auto-update-about = « Automatique » télécharge une nouvelle version en arrière-plan ; vous redémarrez quand vous voulez. « Demander d’abord » signale qu’il y en a une et la télécharge quand vous cliquez. « Désactivé » ne cherche que lorsque vous utilisez « Rechercher des mises à jour », et demande aussi d’abord.
settings-auto-update-auto = Automatique
settings-auto-update-ask = Demander d’abord
settings-auto-update-off = Désactivé

## Settings: logging pi in to a model provider

login-filter-placeholder = Trouver un fournisseur…
login-pi-is-not-ready-yet = pi n’est pas encore prêt.
login-your-answer = Votre réponse
login-could-not-start-pi = Impossible de démarrer pi : { $error }
login-done = pi peut maintenant utiliser { $provider }.
login-done-reloaded = pi peut maintenant utiliser { $provider }. Les sessions ouvertes ont été rechargées.
login-done-reload-later = pi peut maintenant utiliser { $provider }. Rechargez les sessions (⌘⇧R) une fois le travail terminé, pour qu’elles l’utilisent aussi.
login-could-not-answer-pi = Impossible de répondre à pi : { $error }
login-logged-out = Déconnecté de { $provider }. Les sessions ouvertes continuent de l’utiliser jusqu’à leur rechargement (⌘⇧R).
login-about = Connectez pi à un fournisseur avec un compte ou une clé d’API, comme /login dans le terminal de pi. pi s’occupe de la connexion et garde les identifiants dans { $file } ; l’application ne les lit jamais.
login-asking-pi-about-providers = Demande des fournisseurs à pi
login-could-not-list-providers = Impossible de lister les fournisseurs : { $error }
# How a provider that is ready got its credentials.
login-how-account = compte
login-how-api-key = clé d’API
login-how-stored = identifiants enregistrés
login-how-environment = environnement ou models.json
login-no-provider-yet = pi n’a encore aucun fournisseur configuré.
login-ready = Prêts
# Before the row of provider buttons.
login-log-in-to = Se connecter à
login-more-providers = et { $count } de plus : tapez pour les trouver
login-no-provider-matches = Aucun fournisseur ne correspond. pi liste ceux auxquels il peut se connecter.
login-logging-in-to = Connexion à { $provider }
login-logged-in-to = Connecté à { $provider }
login-cancelled = Connexion à { $provider } annulée
login-did-not-finish = La connexion à { $provider } n’a pas abouti
login-open-in-the-browser = Ouvrir dans le navigateur
login-log-out = Se déconnecter
login-send = Envoyer
login-use-an-api-key-instead = Utiliser plutôt une clé d’API
login-cancel = Annuler
login-close = Fermer
login-could-not-run-pi = impossible de lancer pi : { $error }
login-no-provider-list = pi n’a pas listé ses fournisseurs
login-logout-failed = pi auth logout a échoué

## pi's version, and updates of pi and its extensions

piup-not-tested-tooltip = Cette application a été testée avec pi jusqu’à { $major }.{ $minor }.x. Ça devrait marcher ; recherchez des mises à jour de l’application.
piup-works = Fonctionne avec cette version de Pi GPUI.
piup-not-tested = Pas encore testé avec cette application (testée jusqu’à { $major }.{ $minor }.x). Ça devrait marcher ; si quelque chose casse, recherchez des mises à jour de l’application.
piup-too-new = Cette application prend en charge pi { $major }.x. Mettez d’abord Pi GPUI à jour, ou attendez une version qui prend en charge pi { $latest }.
piup-title = mise à jour de pi
piup-update-pi = Mettre pi à jour
piup-updating-pi-to = Mise à jour de pi vers { $latest }
piup-check-for-app-updates = Rechercher des mises à jour de l’application
piup-updating-package = Mise à jour de { $package }
piup-update = Mettre à jour
piup-extension-updates = Mises à jour des extensions
# After an update. { $label } is one of the "Updating …" texts above.
piup-done = { $label } : terminé.
piup-done-reloaded = { $label } : terminé. Les sessions ouvertes ont été rechargées.
# Some sessions were reloaded; these were not, because pi is working in them.
piup-done-reload = { $label } : terminé. Les sessions où pi travaille gardent l’ancienne version jusqu’à ce que vous les rechargiez (⌘⇧R).
piup-failed = { $label } : échec : { $error }
# The button next to the pi version, and how its check ended.
piup-check = Rechercher des mises à jour de pi et des extensions
piup-checking = Vérification…
piup-up-to-date = pi et les extensions sont à jour.
piup-check-failed = Impossible de rechercher les mises à jour : { $error }
# In the title bar, when extensions have updates.
piup-extensions = { $count ->
    [one] { $count } extension
   *[other] { $count } extensions
}
piup-update-all = Tout mettre à jour ({ $count })
piup-updating-extensions = { $count ->
    [one] Mise à jour de { $count } extension
   *[other] Mise à jour de { $count } extensions
}

appup-available = Pi GPUI { $version } est disponible
appup-title = Mise à jour de Pi GPUI
appup-about = Elle se télécharge en arrière-plan. Quand elle est prête, « Redémarrer pour mettre à jour » apparaît dans la barre de titre.
appup-download = Télécharger
appup-see-changes = Voir les changements

## Running pi

pi-not-found = pi est introuvable. Installez pi ou indiquez son chemin dans PI_EXECUTABLE.
pi-version-unreadable = Impossible de lire la version de { $program } : { $details }
pi-too-old = Le pi installé { $version } ({ $program }) est trop ancien : cette application a besoin de pi { $needed } ou plus récent. Mettez pi à jour, puis rouvrez l’application.
pi-too-new = Le pi installé { $version } ({ $program }) est une nouvelle version majeure : cette application prend en charge pi { $major }.x. Recherchez des mises à jour de l’application.
# A setup names a pi that is not there.
pi-no-such-file = ce fichier n’existe pas
pi-could-not-run-pi = impossible de lancer pi : { $error }
pi-update-failed = pi update a échoué
pi-unexpected-output = sortie inattendue `{ $output }`
pi-exited-with = terminé avec { $status }
pi-timed-out = délai dépassé et arrêt impossible : { $error }
pi-no-answer = pas de réponse en { $seconds } s
pi-exited-before-rename = pi s’est arrêté avant de renommer la session
pi-rename-failed = échec du renommage
pi-process-stopped = le processus s’est arrêté
pi-process-no-input = le processus n’accepte pas de saisie

## Updating the app

update-not-in-dev-build = les mises à jour fonctionnent dans l’application installée, pas dans une version de développement
update-download-gone = la mise à jour téléchargée n’existe plus ; elle sera téléchargée à nouveau
update-could-not-restart = impossible de redémarrer pour mettre à jour : { $error }
update-app-not-found = impossible de trouver l’application à relancer : { $error }
update-could-not-relaunch = impossible de relancer : { $error } ; rouvrez l’application
update-unexpected-answer = réponse inattendue de GitHub : { $error }
update-could-not-run-curl = impossible de lancer curl : { $error }
update-rate-limited = GitHub limite pour l’instant les vérifications de mises à jour depuis ce réseau. L’application réessaiera plus tard d’elle-même.
update-github-did-not-answer = GitHub n’a pas répondu : { $error }
update-no-home = pas de dossier personnel
update-no-app-inside = le téléchargement ne contient aucune application
update-wrong-app = le téléchargement n’est pas Pi GPUI { $version } ({ $identifier } { $found })
update-cannot-write-move = impossible d’écrire à côté de l’application dans { $folder } ({ $error }) ; déplacez l’application dans un dossier où vous pouvez écrire
update-app-does-not-run = le téléchargement ne contient pas d’application qui fonctionne : { $error }
update-wrong-version = le téléchargement n’est pas Pi GPUI { $version } ({ $found })
update-cannot-write = impossible d’écrire à côté de l’application dans { $folder } ({ $error })
update-could-not-replace = impossible de remplacer l’application : { $error }
update-could-not-install = impossible d’installer la mise à jour : { $error }
update-app-has-no-name = l’application n’a pas de nom
update-missing-key = il manque { $key } dans le téléchargement
update-not-signed-by-developer = la mise à jour n’est pas signée par le développeur de Pi GPUI : elle n’a pas été installée et cette version reste ({ $error })
update-not-signed = Pi GPUI { $version } n’a pas de signature : il n’a pas été installé et cette version reste. Une nouvelle version reçoit sa signature quand toutes ses compilations sont terminées.
update-signature-not-valid = la signature de Pi GPUI { $version } n’est pas valide : il n’a pas été installé et cette version reste
update-signature-other-version = la signature de Pi GPUI { $version } est celle de la version { $found } : il n’a pas été installé et cette version reste
update-signature-other-file = la signature de la mise à jour ne couvre pas { $file } : elle n’a pas été installée et cette version reste
update-download-changed = le téléchargement n’est pas le fichier signé : il n’a pas été installé et cette version reste

## Deleting a session file

trash-failed = impossible de mettre le fichier à la corbeille
trash-failed-recycle-bin = impossible de mettre le fichier dans la Corbeille de Windows
trash-no-tool = aucun outil de corbeille trouvé (installez gio, kioclient ou trash-cli)

## Dates and durations

# { $month } is a number from 1 to 12.
month-short = { $month ->
    [1] janv.
    [2] févr.
    [3] mars
    [4] avr.
    [5] mai
    [6] juin
    [7] juil.
    [8] août
    [9] sept.
    [10] oct.
    [11] nov.
   *[12] déc.
}
# When a message was sent: "12 Nov 14:05", "12 Nov 2025 14:05" and, in the
# tooltip, "12 Nov 2025, 14:05:09".
time-this-year = { $day } { month-short } { $time }
time-other-year = { $day } { month-short } { $year } { $time }
time-full = { $day } { month-short } { $year }, { $time }
# How long ago a session was used, next to it in the sidebar: "now", "5m",
# "2h", "3d". Keep it short.
age-now = maintenant
age-minutes = { $count } min
age-hours = { $count } h
age-days = { $count } j
# How long a tool ran: "850 ms", "4.2 s", "3 m 05 s".
duration-ms = { $ms } ms
duration-s = { $seconds } s
duration-m-s = { $minutes } min { $seconds } s
# The time left until a limit resets or the prompt cache expires.
until-under-a-minute = moins d’une minute
until-minutes = { $minutes } min
until-hours = { $hours } h { $minutes } min
until-days = { $days } j { $hours } h
# The limits of a subscription plan.
limit-weekly = limite hebdomadaire
limit-monthly = limite mensuelle
# In the bar at the bottom of the window; very little room.
status-limit-monthly = Mensuel
status-limit-weekly = Hebdo
status-limit-daily = Jour
status-limit-hours = { $hours } h
status-usage-context = Contexte { $percent }%
# In place of the cost: the model runs on this computer.
status-usage-local = Local
status-usage-tooltip = Cliquez pour voir les détails
limit-daily = limite quotidienne
limit-hours = limite de { $hours } heures
limit-minutes = limite de { $minutes } minutes

## pi setups: a pi of its own for a project

setups-not-a-list = "pi_setups" doit être une liste de configurations.
setups-no-name = La configuration { $number } de "pi_setups" n’a pas de "name" et a été ignorée.
setups-duplicate = Deux configurations s’appellent « { $name } » ; la seconde a été ignorée.
setups-project-twice = { $project } figure dans les configurations « { $first } » et « { $second } » ; il utilise « { $first } ».
# pi is working in these projects, so their sessions were not restarted.
setups-reload-to-apply = La configuration de pi a changé pour { $projects }. Rechargez ses sessions (⌘⇧R) quand pi a fini, pour qu’elles l’utilisent.
# The section of Settings.
setups-title = Configurations de pi
setups-about = Une configuration dit comment pi tourne pour ses projets : quel pi, et quel dossier d’agent avec ses propres comptes, réglages et extensions. Un projet absent de toutes les configurations utilise le pi par défaut. Les variables et les arguments de pi se définissent dans settings.json.
# The pi found on the system, with its own agent folder.
setups-default = Par défaut
# The menu of a project in the sidebar.
setups-menu-title = Faire tourner ce projet avec
setups-manage = Gérer les configurations…
setups-new = Nouvelle configuration
# The name a new setup gets.
setups-new-name = Configuration { $number }
setups-remove = Supprimer la configuration
setups-field-name = Nom
setups-field-agent-dir = Dossier de l’agent
setups-field-pi = pi
# Shown in the empty pi field of a setup.
setups-field-pi-placeholder = Le pi trouvé sur le système
setups-projects = { $count ->
    [one] { $count } projet
   *[other] { $count } projets
}
# A setup also sets environment variables and arguments in settings.json.
setups-extras = Variables : { $variables }, arguments : { $arguments }
# Above the list of model providers: whose accounts they are.
setups-providers-of = Comptes de

## Setups on other machines

# Section on the Settings page: machines that run pi for the app, reached with ssh.
remote-title = Autres machines
remote-about = pi s’exécute sur une autre machine et l’application s’y connecte par ssh. Si vous fermez l’application ou perdez la connexion, pi continue d’y travailler. La connexion ssh doit fonctionner sans mot de passe. À la première connexion, l’application place un petit programme auxiliaire dans ~/.pi-gpui sur cette machine ; pour le retirer, supprimez ce dossier.
remote-new = Ajouter une machine

# What comes after "ssh": a name from ~/.ssh/config or user@address.
remote-field-host = Adresse pour ssh
remote-field-pi-placeholder = le pi trouvé sur cette machine
remote-connected = Connecté à { $host }
remote-connecting = Connexion à { $host }…
remote-installing = Préparation de { $host }…
remote-retry = Se reconnecter
remote-reload = Recharger pi et les sessions ouvertes sur cette machine
remote-goes-on = pi continue de travailler sur { $host }. Le point vert dans la barre latérale l'indique ; vous pouvez aussi l'y arrêter.
remote-add-project = Ajouter un projet
remote-no-projects = Aucun projet pour l’instant
remote-folder-placeholder = Dossier sur cette machine
# The dialog that chooses a folder there. $name is the name of the setup.
remote-folder-title = Ajouter un projet sur { $name }
# In place of the version in the sidebar; very little room.
remote-no-pi = pas de pi

# The panel of a machine, opened from its row in the sidebar.
machine-panel-open = État, sessions et mises à jour de cette machine
# Under a number: how many pi processes there do this.
machine-panel-working = En cours
machine-panel-asking = Vous attendent
machine-panel-idle = Inactives
machine-panel-system = Système
# Since when the machine is on; the value is one of the three times below.
machine-panel-uptime = Allumée depuis
# Busy cores on average over the last minute.
machine-panel-load = Charge
machine-panel-load-of = { $load } sur { $cores } cœurs
machine-panel-memory = Mémoire utilisée
machine-panel-disk-free = Libre sur le disque
# An amount of memory or disk, like "8 GB of 16 GB".
machine-panel-of = { $part } sur { $total }
machine-panel-days = { $days } j { $hours } h
machine-panel-hours = { $hours } h { $minutes } min
machine-panel-minutes = { $minutes } min
machine-panel-check = Rechercher des mises à jour
machine-panel-reload = Recharger pi
machine-panel-old-helper = Le programme auxiliaire de cette machine vient d'une version plus ancienne de l'application. Il est remplacé quand vous cliquez sur « Recharger pi » et que rien n'est en cours ici.

remote-not-a-folder = Ce n’est pas un dossier.
remote-offline-title = Pas de connexion à { $host }
remote-chip-offline = { $host } : pas de connexion
remote-try-in-a-terminal = Essayez dans un terminal
remote-setups-not-a-list = "remote_setups" doit être une liste de configurations.
remote-setups-no-host = La configuration { $number } de "remote_setups" n’a pas de "host" utilisable par ssh, elle est ignorée.
remote-upload-failed = Impossible de copier { $file } sur { $host } : { $error }
remote-upload-folder = { $file } est un dossier. Seuls des fichiers peuvent être joints à une session sur une autre machine.
remote-upload-too-big = { $file } est trop volumineux. Les fichiers jusqu’à 100 Mo peuvent être copiés sur une autre machine.

# Above the message field while the connection is lost.
remote-chat-offline = Pas de connexion. pi continue de travailler sur { $host } ; reconnexion…
remote-chat-sending = Envoi
remote-chat-cut-off = pi s'est arrêté pendant l'absence de connexion, avant d'avoir fini. Dites-lui de continuer.

# $reason is a sentence from below or ssh's own words.
machine-not-connected = Pas de connexion à { $host } : { $reason }
machine-no-answer = { $host } ne répond pas.
machine-lost = La connexion à { $host } est perdue.
machine-no-login = { $host } a refusé la connexion. ssh doit fonctionner avec une clé, sans mot de passe.
machine-unknown-host-key = ssh ne connaît pas encore la clé de { $host }. Connectez-vous une fois par ssh dans un terminal et confirmez-la.
machine-no-ssh = Impossible de lancer ssh : { $error }
machine-other-version = Sur { $host }, le programme auxiliaire d’une autre version travaille encore. Mettez l’application à jour sur les deux ordinateurs.
machine-unknown-system = { $host } utilise { $system }. L’application ne peut y exécuter pi que sous macOS et Linux (x86_64 et arm64).
machine-program-missing = Le programme auxiliaire pour { $target } manque dans cette version de l’application.
machine-install-failed = Impossible de lancer le programme auxiliaire sur { $host }.
machine-pi-gone = pi s’est arrêté pendant l’absence de connexion, par exemple à cause d’un redémarrage de la machine. La session est enregistrée ; rechargez-la pour continuer.

# After "pi stopped": why.
machine-pi-taken = Cette session a été ouverte dans une autre fenêtre ou sur un autre ordinateur.
machine-wrong-project = Ce projet est sur une machine qu’aucune configuration ne mentionne plus.
pi-not-found-there = pi est introuvable sur { $host }. Installez-le là-bas ou indiquez son chemin dans les réglages.

# Workbench additions
settings-mention-color = Mentions de fichiers
settings-mention-color-about = Couleur de surbrillance des références de fichiers avec @ dans les messages. N’importe quelle couleur hexadécimale peut être définie dans settings.json.
settings-mention-color-accent = Accent
settings-mention-color-blue = Bleu
settings-mention-color-green = Vert
settings-mention-color-amber = Ambre
settings-mention-color-purple = Violet
settings-mention-color-red = Rouge
chat-commands-and-skills = Commandes et compétences (/)
chat-menu-clone = Cloner la session
chat-menu-copy-last = Copier la dernière réponse
chat-menu-export-html = Exporter en HTML
chat-menu-session-info = Informations sur la session
chat-queue-followup = Mettre en file d’attente
chat-shell-mode = Mode shell (!commande)
chat-shell-placeholder = Exécuter une commande shell dans ce projet…
chat-steer = Réorienter
notify-needs-input = En attente de votre saisie
notify-needs-input-title = En attente de votre saisie : { $title }
notify-run-finished = Réponse terminée
settings-behavior = Comportement
settings-notify-on-complete = Notifications de fin
settings-notify-on-complete-about = Envoyer une notification système lorsqu’une exécution se termine ou attend une saisie alors que la fenêtre est en arrière-plan.
titlebar-session-actions = Actions de session
changes-ask-review = Demander à l’agent de relire le fichier
changes-ask-review-all = Demander à l’agent de relire tous les changements
changes-branch = Branche actuelle : { $branch }
changes-commit = Valider
changes-commit-placeholder = Message de commit…
changes-commit-staged = Valider ({ $count })
changes-commit-tooltip = Valider les changements indexés
changes-committed = Changements validés.
changes-committed-hash = Commit { $hash } créé.
changes-discard = Annuler
changes-discard-confirm = Annuler les changements non validés dans { $path } ?
changes-discard-file = Annuler les changements
changes-none-staged = Rien d’indexé
changes-stage-all = Tout indexer
changes-stage-before-commit = Indexez au moins un fichier avant de valider.
changes-stage-file = Indexer le fichier
changes-staged-count = { $count } indexé(s)
changes-suggest-commit = Proposer un message de commit
changes-unstage-all = Tout désindexer
changes-unstage-file = Désindexer le fichier
palette-cmd-quick-open = Ouvrir un fichier rapidement…
palette-cmd-reload-sessions = Recharger les sessions
palette-commands-placeholder = Saisissez une commande, session ou @fichier…
palette-files-placeholder = Ouvrir un fichier du projet (ou tapez > pour les commandes)…
palette-footer-hint = ↑↓ naviguer · Entrée ouvrir · Échap fermer · > commandes · @ fichiers
palette-group-app = Application
palette-group-files = Fichiers
palette-group-session = Session
palette-group-view = Affichage
palette-indexing-files = Indexation des fichiers du projet…
palette-new-in-project = Nouvelle session dans { $project }
palette-no-matches = Aucun résultat
palette-no-project = Ouvrez d’abord un projet pour parcourir ses fichiers
palette-tab-commands = Commandes
palette-tab-files = Fichiers
resources-about = Vue en lecture seule de { $folder } et de la configuration .pi du projet.
resources-endpoint-offline = Hors ligne
resources-endpoint-online = En ligne · { $ms } ms
resources-endpoint-online-models = En ligne · { $ms } ms · { $count } modèles
resources-endpoint-remote = Distant
resources-extensions-empty = Aucune extension ni paquet installé.
resources-extensions-title = Extensions et paquets
resources-loading = Inspection de la configuration pi…
resources-mcp-empty = Aucun serveur MCP configuré dans mcp.json.
resources-mcp-title = Serveurs MCP
resources-models-empty = Aucun fournisseur local ou personnalisé dans models.json.
resources-models-title = Modèles locaux et personnalisés
resources-open-agent-dir = Ouvrir le dossier de l’agent pi
resources-scope-global = Global
resources-scope-project = Projet
resources-skills-empty = Aucune compétence ni modèle de prompt trouvé.
resources-skills-title = Compétences et modèles de prompt
resources-title = Extensions, compétences, MCP et modèles
titlebar-command-palette = Palette de commandes
chat-mode-ask = Demander
chat-mode-ask-tooltip = Mode approbation : confirmer les modifications et commandes shell avant exécution. Cliquer pour basculer (Auto / Demander / Plan).
chat-mode-auto = Auto
chat-mode-auto-tooltip = Mode automatique : exécuter les outils sans confirmation. Cliquer pour basculer (Auto / Demander / Plan).
chat-mode-plan = Plan
chat-mode-plan-tooltip = Mode plan : analyse en lecture seule ; bloque les modifications et commandes shell. Cliquer pour basculer.
checkpoint-already-matches = Les fichiers correspondent déjà à ce point de contrôle.
checkpoint-checking-diff = Comparaison avec le point de contrôle…
checkpoint-confirm-title = Restaurer les fichiers à l’état précédent ce message ?
checkpoint-files-will-change = { $count } fichier(s) seront restaurés : { $files }
checkpoint-restore-and-rewind = Restaurer les fichiers et revenir au message
checkpoint-restore-failed = Impossible de restaurer le point de contrôle : { $error }
checkpoint-restore-only = Restaurer les fichiers
checkpoint-restore-tooltip = Restaurer les fichiers au point de contrôle avant ce tour
checkpoint-restored = { $count } fichier(s) restaurés depuis le point de contrôle.
mission-active-sessions = Sessions ouvertes
mission-no-open-sessions = Aucune session ouverte. Lancez-en une depuis la barre latérale.
mission-recent-sessions = Sessions récentes
mission-stat-projects = { $count } projets
mission-stat-ready = { $count } prêtes
mission-stat-running = { $count } en cours
mission-stat-waiting = { $count } en attente
mission-status-waiting = En attente de saisie
mission-subtitle = Vue en direct des agents actifs, en attente et récents dans tous vos projets.
mission-title = Centre de contrôle
panel-terminal = Terminal
terminal-clear = Effacer l’écran (Ctrl+L)
terminal-copy = Copier le texte visible du terminal
terminal-exited = Shell terminé
terminal-exited-code = Shell terminé ({ $code })
terminal-restart = Redémarrer le shell
terminal-new-tab = Nouvel onglet de terminal
terminal-close-tab = Fermer l’onglet de terminal
terminal-spawn-failed = Impossible de démarrer le shell : { $error }
worktree-badge-tooltip = Worktree Git { $branch } (dépôt principal : { $repo }). Cliquer pour les actions.
worktree-commit-first = Validez ou annulez les changements dans ce worktree avant de fusionner.
worktree-created = Worktree isolé créé sur la branche { $branch }.
worktree-creating = Création d’un worktree Git isolé…
worktree-failed = Impossible de créer le worktree : { $error }
worktree-main-dirty = Le dépôt principal contient des changements non validés. Validez-les avant de fusionner.
worktree-merge-back = Fusionner la branche dans le dépôt principal
worktree-merged = { $branch } fusionné dans le dépôt principal ({ $summary }).
worktree-merging = Fusion de { $branch } dans le dépôt principal…
worktree-needs-commit = Le dépôt doit avoir au moins un commit pour créer un worktree.
worktree-new-session = Nouvelle session worktree
worktree-remove = Supprimer le worktree
worktree-removed = Worktree { $branch } supprimé.
worktree-stop-before-remove = Arrêtez les sessions actives dans ce worktree avant de le supprimer.
worktree-view-changes = Ouvrir le panneau Changements
status-usage-unlimited = Illimité
status-usage-unlimited-local = Illimité (local)
status-usage-tokens = { $tokens } tok
limit-quota = limite de quota
status-limit-quota = Quota
changes-branch-none = Aucun commit de branche en avance sur { $base }.
changes-ci-failed = { $count } échec(s)
changes-create-pr = Créer PR
changes-create-pr-tooltip = Créer ou ouvrir une pull request sur GitHub
changes-discard-hunk = Annuler ce bloc
changes-discard-hunk-confirm = Annuler le bloc #{ $hunk } dans { $path } ? Cette action est irréversible.
changes-fix-ci = Corriger CI
changes-fix-ci-tooltip = Demander à l'agent actif de corriger les vérifications CI en échec
changes-open-in-editor = Ouvrir dans l'éditeur externe
changes-pr-checking = Vérification PR…
changes-pr-created = Pull request créée
changes-publish-branch = Publier
changes-publish-branch-tooltip = Pousser { $branch } et définir la branche distante
changes-push = Pousser
changes-push-ahead-behind = Pousser la branche ({ $ahead } en avance, { $behind } en retard)
changes-push-tooltip = Pousser les commits vers le dépôt distant
changes-pushed-branch = { $branch } poussée
changes-scope-branch = Branche
changes-scope-branch-tooltip = Afficher tous les commits de la branche par rapport à { $base }
changes-scope-working = Local
changes-scope-working-tooltip = Afficher les modifications non validées
changes-stage-hunk = Indexer ce bloc
changes-unstage-hunk = Désindexer ce bloc
changes-view-split = Côte à côte
changes-view-split-tooltip = Vue diff côte à côte
changes-view-unified = Unifiée
changes-view-unified-tooltip = Vue diff unifiée
