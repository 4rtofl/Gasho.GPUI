# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Impostazioni
settings-none-found = Nessuna impostazione corrispondente.
settings-agents-heading = Valori predefiniti per le nuove sessioni
settings-agents = Agenti

## 一般

settings-general = Generali
settings-general-value-on = Invio con Ctrl+Enter: sì
settings-general-value-off = Invio con Ctrl+Enter: no
settings-general-words = invia con Ctrl+Enter a capo nuova riga Return Invio

settings-ctrl-enter-send = Invia con Ctrl+Enter
settings-ctrl-enter-send-description = Se attivo, nella casella del messaggio Enter va a capo e Ctrl+Enter (⌘+Enter su macOS) invia. Se disattivato, Enter invia e Shift+Enter va a capo. Questa impostazione vale solo per questo dispositivo.
settings-ctrl-enter-send-not-saved = Impossibile salvare la modalità di invio dei messaggi. { $error }

## 表示

settings-display = Aspetto
settings-display-value = Testo conversazione { $size }px
settings-display-words = dimensione del testo della conversazione carattere font esempio ripristina predefinito

settings-theme = Tema
settings-theme-description = I colori di tutta la schermata. Finché non scegli un tema, sono quelli del plugin di tema che hai attivato. Questa impostazione vale solo per questo dispositivo.
settings-theme-gasho = Gasho (predefinito)
settings-theme-light = Chiaro
settings-theme-not-saved = Impossibile salvare il tema. { $error }
settings-theme-plugin-note = Puoi scegliere un tema in Impostazioni, sotto “Aspetto”.
settings-theme-words = tema colori combinazione di colori

settings-island-header = Mostra l’intestazione come Dynamic Island
settings-island-header-description = L’intestazione della schermata della sessione fluttua sopra la conversazione come una Dynamic Island. Di solito è compressa e si apre quando ci passi sopra il puntatore. Questa impostazione vale solo per questo dispositivo.
settings-island-header-not-saved = Impossibile salvare l’impostazione dell’intestazione. { $error }

settings-text-size = Dimensione del testo della conversazione
settings-text-size-description = Il testo della conversazione nella schermata della sessione. La casella del messaggio non cambia. Questa impostazione vale solo per questo dispositivo.
settings-text-size-description-plugins = Il testo della conversazione nella schermata della sessione e quello che leggi nelle schermate dei plugin. La casella del messaggio e i pulsanti non cambiano. Questa impostazione vale solo per questo dispositivo.
settings-text-size-standard = { " " }(predefinita)
settings-text-size-reset = Ripristina predefinita
settings-text-size-smaller = Riduci
settings-text-size-larger = Ingrandisci
settings-text-size-sample = Esempio
settings-text-size-not-saved = Impossibile salvare la dimensione del testo. { $error }

settings-sample-request = A volte non si riesce a premere il pulsante di accesso. Scopri perché e correggi
settings-sample-cause = La causa era la condizione che disattiva il pulsante. Un indirizzo email con **spazi** prima o dopo veniva considerato non valido.
settings-sample-trimmed = Ora gli spazi prima e dopo l’indirizzo vengono rimossi prima del controllo
settings-sample-tested = Aggiunto un test per `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Informazioni su { $title }

## 通知

settings-notifications = Notifiche
settings-notifications-on = { $count ->
    [one] Attive · { $count } tipo
   *[other] Attive · { $count } tipi
}
settings-notifications-off = Disattivate
settings-notifications-words = campanella notifiche desktop notifica su questo dispositivo notifiche in Home completato in attesa di te pronta per l’input errore

settings-notify = Notifica su questo dispositivo
settings-notify-description = Mentre Gasho è in esecuzione, le notifiche di sistema mostrano solo il nome della sessione e il tipo di notifica, mai il contenuto della conversazione. Questo dispositivo non riceve notifiche mentre Gasho è in primo piano. Questa impostazione vale solo per questo dispositivo.
settings-notify-choose = Attiva questa opzione per scegliere cosa notificare.
settings-notify-not-saved = Impossibile salvare le impostazioni delle notifiche. { $error }
settings-notify-not-shown = Impossibile mostrare una notifica su questo dispositivo: { $why }

settings-home-notify = Notifiche in Home
settings-home-notify-description = I tipi mostrati nell’elenco in Home, nel numero accanto a “Home” e sulle campanelle della barra laterale e delle schede. Le notifiche dei tipi che disattivi vengono comunque conservate. “Notifica su questo dispositivo” decide quali arrivano a questo dispositivo. Uguale su tutti i dispositivi.

settings-notify-done = Completato
settings-notify-done-note = Quando l’agente finisce la risposta
settings-notify-permission = In attesa di te
settings-notify-permission-note = Quando una richiesta di autorizzazione, una domanda o un piano richiede la tua risposta
settings-notify-idle = Pronta per l’input
settings-notify-idle-note = Quando dopo una risposta non c’è input per un po’
settings-notify-error = Errore
settings-notify-error-note = Quando una sessione si interrompe per un errore

## The agents' defaults

settings-agent-default = Predefinito di { $agent }
settings-no-effort = Senza Effort
settings-claude-words = agente predefinito modello predefinito Effort predefinito Opus Fable Sonnet Haiku
settings-agent-words = agente predefinito modello Effort
settings-qwen-words = agente predefinito modello Effort nessun ragionamento
settings-defaults-words = agente predefinito modello Effort prezzi

settings-default-agent = Rendi predefinito questo agente
settings-default-agent-claude = “+” avvia Claude Code. Si disattiva quando rendi predefinito un altro agente. Uguale su tutti i dispositivi.
settings-default-agent-other = “+” avvia { $agent }, oppure Claude Code sui server di lavoro che non possono usare { $agent }. Disattiva questa opzione per tornare a Claude Code. Uguale su tutti i dispositivi.
settings-defaults-agent = Agente predefinito
settings-defaults-agent-description = L’agente avviato da “+”. Sui server di lavoro che non possono usare l’agente scelto, “+” avvia Claude Code. Uguale su tutti i dispositivi.
settings-defaults-claude-description = Il modello e l’Effort delle nuove sessioni di Claude Code, avviate dall’app, da un plugin o con gasho-daemon session launch. Se il modello non supporta l’Effort, la sessione si avvia con il livello più vicino tra quelli del modello. Dopo l’avvio di una sessione, puoi cambiarli entrambi nella casella del messaggio, solo per quella sessione. Non si usano quando riapri una sessione o ne crei un fork. Uguale su tutti i dispositivi.
settings-defaults-pick-model = Scegli un modello
settings-defaults-models = Modelli di { $agent }
settings-defaults-price = Input ${ $input } · Output ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Il modello delle nuove sessioni di Claude Code, avviate dall’app, da un plugin o con gasho-daemon session launch. Dopo l’avvio di una sessione, puoi cambiarne il modello nella casella del messaggio. Non si usa quando riapri una sessione o ne crei un fork. Uguale su tutti i dispositivi.
settings-claude-effort-description = L’Effort delle nuove sessioni di Claude Code. Se il modello non lo supporta, la sessione si avvia con il livello più vicino tra quelli del modello. Non si usa quando riapri una sessione o ne crei un fork. Uguale su tutti i dispositivi.
settings-agent-model-description = Il modello e l’Effort delle nuove sessioni di { $agent }, avviate dall’app, da un plugin o con gasho-daemon session launch. Se { $agent } sul server di lavoro non ha uno dei due, la sessione si avvia senza e lo segnala sullo schermo. Non si usano quando riapri una sessione o ne crei un fork. Uguale su tutti i dispositivi.
settings-agent-model-description-near = Il modello e l’Effort delle nuove sessioni di { $agent }, avviate dall’app, da un plugin o con gasho-daemon session launch. Se { $agent } sul server di lavoro non ha il modello, la sessione si avvia senza. Se il modello non ha quell’Effort, viene usato il più vicino. In entrambi i casi viene segnalato sullo schermo. Non si usano quando riapri una sessione o ne crei un fork. Uguale su tutti i dispositivi.

settings-model-own = Come impostato in { $agent } sul server di lavoro
settings-model-not-listed = Non in elenco
settings-model-not-anywhere = Non è nell’elenco di nessun server di lavoro
settings-model-not-on-pro = Non disponibile con il piano Pro
settings-more-models = Altri modelli
settings-no-fable-on-pro = Fable non si può usare su un server di lavoro con il piano Pro. Anche se Fable è il modello predefinito, lì le sessioni si avviano con il modello predefinito di Claude Code.
settings-no-models-yet = Apri una sessione di { $agent } per scegliere qui tra i modelli di { $agent }.

settings-claude-effort-own = L’avvio segue le impostazioni di Claude Code sul server di lavoro (effortLevel).
settings-agent-effort-own = L’avvio segue le impostazioni di { $agent }.
settings-model-without-effort = { $model } non ha livelli di Effort.
settings-effort-none = Nessun ragionamento
settings-effort-none-note = Risponde senza ragionare
settings-effort-minimal-note = Risponde quasi senza ragionare
settings-effort-ultra-note = Ragiona il più a lungo possibile e suddivide il lavoro da sé

settings-default-model-gone = Il modello predefinito “{ $model }” non è nell’elenco di { $agent } su nessun server di lavoro. Le sessioni si avviano invece con il modello predefinito di { $agent }.
settings-default-effort-without = { $model } non ha livelli di Effort. Le sessioni si avviano senza l’Effort predefinito “{ $effort }”.
settings-default-effort-near = { $model } non ha l’Effort predefinito “{ $effort }”. Le sessioni si avviano con il più vicino tra quelli disponibili.
settings-default-effort-not-on-model = L’Effort predefinito “{ $effort }” non si può usare con { $model }. Le sessioni si avviano invece con l’Effort predefinito di { $agent }.
settings-default-effort-not-on-any = L’Effort predefinito “{ $effort }” non si può usare con nessun modello di { $agent }. Le sessioni si avviano invece con l’Effort predefinito di { $agent }.

## サイドバー

settings-sidebar = Barra laterale
settings-sidebar-value-no-headings = Nessuna intestazione worktree
settings-sidebar-value-headings = { $count ->
    [one] { $count } intestazione worktree
   *[other] { $count } intestazioni worktree
}
settings-sidebar-value-items = { $count ->
    [one] { $count } elemento · nascosti: { $hidden }
   *[other] { $count } elementi · nascosti: { $hidden }
}
settings-sidebar-words = intestazioni dei worktree stati personalizzati elementi della barra laterale riordina altri strumenti ripristina ordine originale

settings-item-look = Visualizzazione degli elementi della barra laterale
settings-item-look-description = Come vengono mostrati gli elementi nella parte alta della barra laterale, da Home a Impostazioni. Questa impostazione vale solo per questo dispositivo.
settings-item-look-names = Con i nomi
settings-item-look-standard = (predefinita)
settings-item-look-tiles = Solo icone
settings-item-look-not-saved = Impossibile salvare la visualizzazione degli elementi della barra laterale. { $error }
settings-item-look-words = visualizzazione degli elementi della barra laterale con i nomi solo icone riquadri

settings-items = Elementi della barra laterale
settings-items-description = Trascina o usa ↑↓ per riordinare. Disattiva un elemento aggiunto da un plugin per nasconderlo dalla barra laterale; potrai comunque aprirlo da “Altri strumenti”, sopra “Impostazioni”. Uguale su tutti i dispositivi.
settings-items-reset = Ripristina ordine originale
settings-items-drag = Trascina per riordinare
settings-items-show = Mostra { $item } nella barra laterale
settings-items-of-gasho = Parte di Gasho
settings-items-of-plugin = Plugin { $plugin }
settings-items-of-plugin-hidden = Plugin { $plugin } · In “Altri strumenti”
settings-items-more = Altri strumenti
settings-items-more-holds = { $count ->
    [one] Contiene { $count } elemento nascosto. Sempre sopra “Impostazioni”
   *[other] Contiene { $count } elementi nascosti. Sempre sopra “Impostazioni”
}
settings-items-more-empty = Compare solo quando ci sono elementi nascosti
settings-items-last = Sempre per ultimo

settings-headings = Intestazioni dei worktree
settings-headings-description = Le intestazioni usate quando la barra laterale raggruppa i worktree per “Stati personalizzati”. Per vedere le intestazioni in quest’ordine, apri il menu ▤ dell’elenco dei worktree nella barra laterale e raggruppa per “Stati personalizzati”. Trascina un worktree su un’intestazione per inserirlo lì. I worktree che non hai messo sotto un’intestazione e quelli la cui intestazione è stata eliminata sono elencati alla fine, sotto “Altro”. Le intestazioni e i worktree al loro interno sono uguali su tutti i dispositivi.
settings-headings-count = { $count ->
    [one] { $count } intestazione
   *[other] { $count } intestazioni
}
settings-headings-none = Ancora nessuna intestazione. Tutti i worktree sono elencati sotto “Altro”.
settings-headings-add = Aggiungi intestazione
settings-headings-delete = Elimina
settings-headings-too-long = Il nome di un’intestazione può avere al massimo { $max } caratteri.
settings-move-up = Sposta su
settings-move-down = Sposta giù

## プラグイン

settings-plugins = Plugin
settings-plugins-words = impostazioni dei plugin
settings-orchestration-words = orchestratore modelli per ogni ruolo candidati Effort aggiungi un ruolo quando un limite è vicino utilizzo punti di forza dei modelli ripristina predefinite

## バージョン

settings-versions = Versioni
settings-versions-words = versioni gasho-hub gasho-daemon gasho-gpui API dei plugin copia aggiorna
settings-versions-hub = Server Gasho (gasho-hub)
settings-versions-build = Build dell’app
settings-versions-plugin-api = API dei plugin
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API dei plugin { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Copia versioni
settings-versions-copied = Copiato
settings-versions-update = Aggiorna a { $version }
settings-versions-newer = È uscita la versione { $version }
settings-versions-open-updates = Apri gli aggiornamenti nella schermata Dispositivi

## ログ

settings-logs = Log
settings-logs-words = log registro errore avviso esportazione
settings-logs-source = Log da leggere
settings-logs-level = Livello
settings-logs-level-all = Tutti i livelli
settings-logs-level-info = Informazioni e superiori
settings-logs-level-warn = Avvisi e superiori
settings-logs-level-error = Solo errori
settings-logs-since = Primo giorno
settings-logs-since-all = Dall’inizio
settings-logs-since-day = Da: { $day }
settings-logs-until = Ultimo giorno
settings-logs-until-all = Fino al più recente
settings-logs-until-day = Fino a: { $day }
settings-logs-search = Filtra per parole
settings-logs-refresh = Ricarica
settings-logs-export = Esporta
settings-logs-offline = Impossibile leggere il log: manca la connessione.
settings-logs-outdated = Per leggere il log, aggiorna: { $programs }
settings-logs-off = Il log è disattivato nelle impostazioni.
settings-logs-unreadable = Impossibile leggere il log.
settings-logs-no-answer = Non è arrivata alcuna risposta.
settings-logs-none = Nessuna riga corrisponde.
settings-logs-empty = Ancora nessun log.
settings-logs-end = Nessun log precedente.
settings-logs-searched = Nessuna riga corrisponde fin qui.
settings-logs-search-on = Continua a cercare
settings-logs-skipped = Righe non leggibili: { $count }
settings-logs-saved = Salvato: { $file }
settings-logs-not-saved = Salvataggio non riuscito: { $error }

## モニタ

settings-monitor = Monitor
settings-monitor-words = hardware monitor CPU GPU memoria disco rete carico utilizzo
settings-monitor-every = Aggiornato ogni 2 secondi
settings-monitor-outdated = Aggiorna gasho-daemon e il server Gasho per vedere i valori.
settings-monitor-outdated-direct = Aggiorna gasho-daemon per vedere i valori.
settings-monitor-behind = L’aggiornamento è in pausa finché la finestra è dietro un’altra.
settings-monitor-stopped = L’aggiornamento si è fermato.
settings-monitor-cores = { $count } core
settings-monitor-load = Carico { $load }
settings-monitor-disk = Disco
settings-monitor-network = Rete
settings-monitor-read = Lettura { $speed }
settings-monitor-written = Scrittura { $speed }
settings-monitor-received = Ricezione { $speed }
settings-monitor-sent = Invio { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Massimo { $speed }
settings-monitor-graph = Ultimi 5 minuti: { $values }
settings-monitor-range = da { $low } a { $high }
settings-monitor-gpus-unreadable = Impossibile leggere i valori della GPU
settings-monitor-no-gpu = Nessuna GPU
settings-monitor-gpu-driver = Impossibile leggere l’utilizzo perché nvidia-smi non è disponibile
settings-monitor-gpu-permission = Impossibile leggere l’utilizzo senza autorizzazione
settings-monitor-gpu-unsupported = Impossibile leggere l’utilizzo di questa GPU
settings-monitor-unreadable = Impossibile leggere
settings-monitor-disk-space-unreadable = Impossibile leggere lo spazio usato
settings-monitor-disk-speed-unreadable = Impossibile leggere la velocità di lettura e scrittura

## Errors

settings-file-missing = Impossibile trovare il file delle impostazioni.
settings-not-saved = Salvataggio non riuscito: { $error }
settings-refused = Il server Gasho ha rifiutato la richiesta.
settings-no-answer = Nessuna risposta ricevuta.
