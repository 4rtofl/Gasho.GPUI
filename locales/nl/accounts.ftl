# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Accounts
accounts-note = De accounts op elke werkserver: Claude Code, Codex, Antigravity en API-verbindingen.
accounts-note-two-agents = De accounts van Claude Code en Codex op elke werkserver.
accounts-no-machines = Nog geen werkservers.
accounts-awaiting-machines = Wachten op de lijst met werkservers…
accounts-no-agents = Kon Claude Code en Codex niet vinden.
accounts-agents-untold = Deze gasho-daemon geeft de status van zijn agents niet door.
accounts-daemon-too-old = Met deze gasho-daemon kun je op dit scherm niet inloggen of van account wisselen. Werk gasho-daemon bij om dat wel te kunnen.
accounts-log-in-by-command = Voer deze opdracht uit op de werkserver om in te loggen.
accounts-none = Geen accounts.
accounts-none-add = Geen accounts. Voeg er een toe met +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API-verbinding
accounts-how-claude = Inloggen in een browser en daarna een code plakken
accounts-how-codex = Een apparaatcode invoeren in een browser
accounts-how-antigravity = Inloggen met Google en daarna een code plakken
accounts-how-api = Een URL, model en API-sleutel registreren

## An account

accounts-home = Bestaande login op deze machine
accounts-no-address = Account met onbekend adres
accounts-this-one = dit account
accounts-state-ready = Klaar voor gebruik
accounts-state-logged-out = Niet ingelogd
accounts-state-unchecked = Kon de status niet controleren
accounts-state-unknown = Status onbekend
accounts-no-limits = Geen Claude.ai-abonnement, dus geen limieten
accounts-reading-usage = Gebruik laden…

## The buttons of the list

accounts-add = Account toevoegen
accounts-log-in = Inloggen
accounts-log-out = Uitloggen
accounts-make-default = Standaard maken

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] Er is nu { $count } Codex-beurt bezig. Als je wisselt, start Codex opnieuw en stopt die beurt. Toch wisselen?
   *[other] Er zijn nu { $count } Codex-beurten bezig. Als je wisselt, start Codex opnieuw en stoppen die beurten. Toch wisselen?
}
accounts-ask-log-out = Uitloggen bij { $name }?
accounts-ask-log-out-default = Uitloggen bij { $name }? Dit is het standaardaccount, dus de standaard wordt weer de bestaande login op deze machine.
accounts-ask-log-out-of = Uitloggen bij { $name } ({ $provider })?
accounts-ask-log-out-in-use = De onderstaande sessies gebruiken { $name }. Als je uitlogt, kunnen ze niet verder met dit account. Toch uitloggen?
accounts-ask-remove-api = API-verbinding “{ $name }” verwijderen? De sleutel wordt ook van deze machine verwijderd.
accounts-ask-remove-api-in-use = De onderstaande sessies gebruiken de API-verbinding “{ $name }”. Als je die verwijdert, kunnen ze er niet mee verder. Toch verwijderen?
accounts-switch-now = Stoppen en wisselen
accounts-log-out-now = Uitloggen
accounts-remove-now = Verwijderen

## What was done, under the accounts

accounts-logged-in = Ingelogd.
accounts-logged-out = Uitgelogd bij { $name }.
accounts-removed = { $name } is verwijderd.
accounts-added = { $name } is toegevoegd.
accounts-cvp-on = CVP is ingeschakeld voor { $name }. Bij sessies van dit account met Opus, Sonnet en Mythos staat “CVP” bij de modelnaam.
accounts-cvp-off = CVP is uitgeschakeld voor { $name }.
accounts-switched = Gewisseld naar { $name }. Nieuwe sessies gebruiken dit account.
accounts-switched-stopped = { $count ->
    [one] Gewisseld naar { $name }. Er is { $count } Codex-beurt gestopt.
   *[other] Gewisseld naar { $name }. Er zijn { $count } Codex-beurten gestopt.
}
accounts-default-set = { $name } is nu de standaard voor { $provider }. Nieuwe sessies gebruiken dit account.
accounts-default-set-stopped = { $count ->
    [one] { $name } is nu de standaard voor { $provider }. Er is { $count } Codex-beurt gestopt.
   *[other] { $name } is nu de standaard voor { $provider }. Er zijn { $count } Codex-beurten gestopt.
}
accounts-failed = Dat is niet gelukt.

## A login under way

accounts-open-login-page = Inlogpagina openen
accounts-copy-url = URL kopiëren
accounts-login-page = 1. Open de inlogpagina en log in.
accounts-login-enter-code = 2. Voer deze code in op de pagina.
accounts-login-paste-code = 2. Plak de code die de pagina toont nadat je bent ingelogd.
accounts-code = Code
accounts-send-code = Versturen
accounts-login-waiting = Wachten tot het inloggen klaar is…
accounts-cancel-login = Annuleren

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Account toevoegen voor { $provider }
accounts-add-api-title = API-verbinding registreren
accounts-add-saved-on = Wordt opgeslagen op { $machine }
accounts-add-done = { $detail } is toegevoegd
accounts-step-page = Open de inlogpagina en log in
accounts-step-google = Log in met je Google-account
accounts-step-enter-code = Voer deze code in op de pagina
accounts-step-paste-code = Plak de code die de pagina toont nadat je bent ingelogd
accounts-step-paste-code-google = Plak de autorisatiecode die de pagina toont
accounts-step-wait = Wacht tot het inloggen klaar is
accounts-login-starting = Inloggen starten…
accounts-login-again = Opnieuw beginnen
accounts-login-not-started = Kon het inloggen niet starten.
accounts-code-refused = De code werkte niet.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = De URL van een API die compatibel is met Anthropic
accounts-api-model = Modelnaam
accounts-api-context = Context (optioneel)
accounts-api-key = API-sleutel
accounts-api-key-note = Wordt alleen op deze werkserver opgeslagen. De Gasho-server bewaart de sleutel niet.
accounts-api-key-show = Sleutel tonen
accounts-api-key-hide = Sleutel verbergen
accounts-api-name-wrong = De naam moet 1–{ $max } tekens lang zijn, zonder besturingstekens.
accounts-api-model-wrong = De modelnaam moet 1–{ $max } tekens lang zijn, zonder besturingstekens.
accounts-api-context-wrong = De context moet 1–{ $max } tokens zijn.
accounts-api-key-wrong = De API-sleutel moet één regel van 1–{ $max } bytes zijn, zonder spaties of besturingstekens.
accounts-api-url-wrong = De URL is niet geldig.
accounts-api-url-scheme = De URL moet beginnen met https:// of http://.
accounts-api-url-login = De URL mag geen gebruikersnaam of wachtwoord bevatten.
accounts-api-url-far = Een http-URL werkt alleen voor deze machine, een privéadres of een Tailscale-adres. Gebruik https voor al het andere.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Van account wisselen
accounts-switch-about = Pauzeert deze sessie en hervat hetzelfde gesprek met het account dat je kiest. De promptcache gaat verloren, dus het volgende antwoord duurt langer en verbruikt meer van je limiet.
accounts-switch-about-paused = Deze sessie is gepauzeerd. Bij het hervatten gebruikt de sessie het account dat je kiest.
accounts-switch-current = Huidig account: { $name }
accounts-switch-run = Wisselen
accounts-switch-running = Wisselen…
accounts-switch-failed = Kon niet van account wisselen.
accounts-switch-not-claude = Alleen sessies van Claude Code kunnen van account wisselen.
accounts-switch-api-stays = Een gesprek via een API-verbinding kan niet naar een ander account wisselen (zo gaat de inhoud niet naar een andere dienst).
accounts-switch-in-turn = Tijdens een beurt kun je niet van account wisselen. Wissel zodra de sessie klaar is voor invoer.
accounts-switch-input-waits = Er wacht nog een prompt om verstuurd te worden. Wissel zodra die verstuurd is en de sessie klaar is voor invoer.
accounts-switch-background = Er is nog werk actief op de achtergrond. Wissel zodra het voltooid is of je het hebt gestopt.
accounts-switch-no-target = Er is geen account om naar te wisselen. Log in op het scherm Accounts.
