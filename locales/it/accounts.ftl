# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Account
accounts-note = Gli account su ogni server di lavoro: Claude Code, Codex, Antigravity e connessioni API.
accounts-note-two-agents = Gli account Claude Code e Codex su ogni server di lavoro.
accounts-no-machines = Ancora nessun server di lavoro.
accounts-awaiting-machines = In attesa dell’elenco dei server di lavoro…
accounts-no-agents = Impossibile trovare Claude Code o Codex.
accounts-agents-untold = Questa versione di gasho-daemon non comunica lo stato dei suoi agenti.
accounts-daemon-too-old = Questa versione di gasho-daemon non permette di accedere o cambiare account da questa schermata. Aggiornala per farlo.
accounts-log-in-by-command = Per accedere, esegui questo comando sul server di lavoro.
accounts-none = Nessun account.
accounts-none-add = Nessun account. Aggiungine uno con +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = Connessione API
accounts-how-claude = Accedi dal browser, poi incolla un codice
accounts-how-codex = Inserisci un codice dispositivo nel browser
accounts-how-antigravity = Accedi con Google, poi incolla un codice
accounts-how-api = Registra un URL, un modello e una chiave API

## An account

accounts-home = Accesso esistente su questa macchina
accounts-no-address = Account con indirizzo sconosciuto
accounts-this-one = questo account
accounts-state-ready = Pronto all’uso
accounts-state-logged-out = Accesso non effettuato
accounts-state-unchecked = Impossibile verificare lo stato
accounts-state-unknown = Stato sconosciuto
accounts-no-limits = Non è un piano Claude.ai: nessun limite di utilizzo
accounts-reading-usage = Caricamento dell’utilizzo…

## The buttons of the list

accounts-add = Aggiungi account
accounts-log-in = Accedi
accounts-log-out = Esci
accounts-make-default = Rendi predefinito

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] { $count } turno di Codex è in corso. Se cambi account, Codex si riavvia e il turno si interrompe. Cambiare comunque?
   *[other] { $count } turni di Codex sono in corso. Se cambi account, Codex si riavvia e i turni si interrompono. Cambiare comunque?
}
accounts-ask-log-out = Uscire da { $name }?
accounts-ask-log-out-default = Uscire da { $name }? È l’account predefinito: al suo posto tornerà predefinito l’accesso esistente su questa macchina.
accounts-ask-log-out-of = Uscire da { $name } ({ $provider })?
accounts-ask-log-out-in-use = Le sessioni qui sotto usano { $name }. Se esci, non potranno continuare con questo account. Uscire comunque?
accounts-ask-remove-api = Rimuovere la connessione API “{ $name }”? Anche la sua chiave verrà eliminata da questa macchina.
accounts-ask-remove-api-in-use = Le sessioni qui sotto usano la connessione API “{ $name }”. Se la rimuovi, non potranno continuare a usarla. Rimuoverla comunque?
accounts-switch-now = Interrompi e cambia
accounts-log-out-now = Esci
accounts-remove-now = Rimuovi

## What was done, under the accounts

accounts-logged-in = Accesso effettuato.
accounts-logged-out = Uscita da { $name } effettuata.
accounts-removed = Hai rimosso { $name }.
accounts-added = Hai aggiunto { $name }.
accounts-cvp-on = CVP attivato per { $name }. Le sessioni Opus, Sonnet e Mythos di questo account mostrano “CVP” accanto al nome del modello.
accounts-cvp-off = CVP disattivato per { $name }.
accounts-switched = Ora usi { $name }. Vale per le nuove sessioni.
accounts-switched-stopped = { $count ->
    [one] Ora usi { $name }. { $count } turno di Codex è stato interrotto.
   *[other] Ora usi { $name }. { $count } turni di Codex sono stati interrotti.
}
accounts-default-set = { $name } ora è l’account predefinito per { $provider }. Vale per le nuove sessioni.
accounts-default-set-stopped = { $count ->
    [one] { $name } ora è l’account predefinito per { $provider }. { $count } turno di Codex è stato interrotto.
   *[other] { $name } ora è l’account predefinito per { $provider }. { $count } turni di Codex sono stati interrotti.
}
accounts-failed = Operazione non riuscita.

## A login under way

accounts-open-login-page = Apri pagina di accesso
accounts-copy-url = Copia URL
accounts-login-page = 1. Apri la pagina di accesso e accedi.
accounts-login-enter-code = 2. Inserisci questo codice nella pagina.
accounts-login-paste-code = 2. Incolla il codice che la pagina mostra dopo l’accesso.
accounts-code = Codice
accounts-send-code = Invia
accounts-login-waiting = In attesa del completamento dell’accesso…
accounts-cancel-login = Annulla

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Aggiungi un account per { $provider }
accounts-add-api-title = Registra una connessione API
accounts-add-saved-on = I dati verranno salvati su { $machine }
accounts-add-done = Account aggiunto: { $detail }
accounts-step-page = Apri la pagina di accesso e accedi
accounts-step-google = Accedi con il tuo account Google
accounts-step-enter-code = Inserisci questo codice nella pagina
accounts-step-paste-code = Incolla il codice che la pagina mostra dopo l’accesso
accounts-step-paste-code-google = Incolla il codice di autorizzazione mostrato nella pagina
accounts-step-wait = Attendi il completamento dell’accesso
accounts-login-starting = Avvio dell’accesso in corso…
accounts-login-again = Ricomincia
accounts-login-not-started = Impossibile avviare l’accesso.
accounts-code-refused = Il codice non è stato accettato.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = L’URL di un’API compatibile con Anthropic
accounts-api-model = Nome del modello
accounts-api-context = Contesto (opzionale)
accounts-api-key = Chiave API
accounts-api-key-note = Salvata solo su questo server di lavoro. Il server Gasho non la conserva.
accounts-api-key-show = Mostra chiave
accounts-api-key-hide = Nascondi chiave
accounts-api-name-wrong = Il nome deve avere da 1 a { $max } caratteri, senza caratteri di controllo.
accounts-api-model-wrong = Il nome del modello deve avere da 1 a { $max } caratteri, senza caratteri di controllo.
accounts-api-context-wrong = Il contesto deve essere compreso tra 1 e { $max } token.
accounts-api-key-wrong = La chiave API deve essere una sola riga da 1 a { $max } byte, senza spazi o caratteri di controllo.
accounts-api-url-wrong = L’URL non è valido.
accounts-api-url-scheme = L’URL deve iniziare con https:// o http://.
accounts-api-url-login = L’URL non può contenere un nome utente o una password.
accounts-api-url-far = Un URL http funziona solo per questa macchina, un indirizzo privato o un indirizzo Tailscale. Negli altri casi usa https.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Cambia account
accounts-switch-about = Mette in pausa questa sessione e riprende la stessa conversazione con l’account che scegli. La cache del prompt va persa, quindi la prossima risposta richiede più tempo e un utilizzo maggiore.
accounts-switch-about-paused = Questa sessione è in pausa. Alla prossima ripresa userà l’account che scegli.
accounts-switch-current = Account attuale: { $name }
accounts-switch-run = Cambia
accounts-switch-running = Cambio in corso…
accounts-switch-failed = Impossibile cambiare account.
accounts-switch-not-claude = Solo le sessioni di Claude Code possono cambiare account.
accounts-switch-api-stays = Una conversazione su una connessione API non può passare a un altro account (così il suo contenuto non viene inviato a un servizio diverso).
accounts-switch-in-turn = Non puoi cambiare account durante un turno. Fallo quando la sessione è pronta per l’input.
accounts-switch-input-waits = Un prompt è in coda per l’invio. Cambia account quando è stato inviato e la sessione è pronta per l’input.
accounts-switch-background = C’è un lavoro in esecuzione in background. Cambia account quando è finito o dopo averlo interrotto.
accounts-switch-no-target = Non ci sono account a cui passare. Accedi dalla schermata Account.
