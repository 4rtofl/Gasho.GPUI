# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Kontoer
accounts-note = Kontoene på hver arbeidsserver: Claude Code, Codex, Antigravity og API-tilkoblinger.
accounts-note-two-agents = Claude Code- og Codex-kontoene på hver arbeidsserver.
accounts-no-machines = Ingen arbeidsservere ennå.
accounts-awaiting-machines = Venter på listen over arbeidsservere …
accounts-no-agents = Fant verken Claude Code eller Codex.
accounts-agents-untold = Denne gasho-daemon melder ikke fra om tilstanden til agentene sine.
accounts-daemon-too-old = Denne gasho-daemon støtter ikke innlogging og bytte av konto her. Oppdater den for å bruke dette.
accounts-log-in-by-command = Kjør denne kommandoen på arbeidsserveren for å logge inn.
accounts-none = Ingen kontoer.
accounts-none-add = Ingen kontoer. Legg til en med +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API-tilkobling
accounts-how-claude = Logg inn i en nettleser, og lim inn en kode
accounts-how-codex = Skriv inn en enhetskode i en nettleser
accounts-how-antigravity = Logg inn med Google, og lim inn en kode
accounts-how-api = Registrer URL, modell og API-nøkkel

## An account

accounts-home = Eksisterende innlogging på denne maskinen
accounts-no-address = Konto med ukjent adresse
accounts-this-one = denne kontoen
accounts-state-ready = Klar til bruk
accounts-state-logged-out = Ikke logget inn
accounts-state-unchecked = Kunne ikke sjekke tilstanden
accounts-state-unknown = Ukjent tilstand
accounts-no-limits = Ikke et Claude.ai-abonnement, så ingen bruksgrenser
accounts-reading-usage = Laster inn bruk …

## The buttons of the list

accounts-add = Legg til konto
accounts-log-in = Logg inn
accounts-log-out = Logg ut
accounts-make-default = Gjør til standard

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] { $count } Codex-runde kjører nå. Hvis du bytter, starter Codex på nytt, og runden stopper. Vil du bytte likevel?
   *[other] { $count } Codex-runder kjører nå. Hvis du bytter, starter Codex på nytt, og rundene stopper. Vil du bytte likevel?
}
accounts-ask-log-out = Vil du logge ut av { $name }?
accounts-ask-log-out-default = Vil du logge ut av { $name }? Dette er standardkontoen, så standarden går tilbake til den eksisterende innloggingen på denne maskinen.
accounts-ask-log-out-of = Vil du logge ut av { $name } ({ $provider })?
accounts-ask-log-out-in-use = Øktene nedenfor bruker { $name }. Hvis du logger ut, kan de ikke fortsette med denne kontoen. Vil du logge ut likevel?
accounts-ask-remove-api = Vil du fjerne API-tilkoblingen «{ $name }»? Nøkkelen slettes også fra denne maskinen.
accounts-ask-remove-api-in-use = Øktene nedenfor bruker API-tilkoblingen «{ $name }». Hvis du fjerner den, kan de ikke fortsette med den. Vil du fjerne den likevel?
accounts-switch-now = Stopp og bytt
accounts-log-out-now = Logg ut
accounts-remove-now = Fjern

## What was done, under the accounts

accounts-logged-in = Du er logget inn.
accounts-logged-out = Logget ut av { $name }.
accounts-removed = Fjernet { $name }.
accounts-added = La til { $name }.
accounts-cvp-on = Slo på CVP for { $name }. Økter med Opus, Sonnet og Mythos på denne kontoen viser «CVP» ved modellnavnet.
accounts-cvp-off = Slo av CVP for { $name }.
accounts-switched = Byttet til { $name }. Nye økter bruker denne kontoen.
accounts-switched-stopped = { $count ->
    [one] Byttet til { $name }. { $count } Codex-runde ble stoppet.
   *[other] Byttet til { $name }. { $count } Codex-runder ble stoppet.
}
accounts-default-set = { $name } er nå standard for { $provider }. Nye økter bruker denne kontoen.
accounts-default-set-stopped = { $count ->
    [one] { $name } er nå standard for { $provider }. { $count } Codex-runde ble stoppet.
   *[other] { $name } er nå standard for { $provider }. { $count } Codex-runder ble stoppet.
}
accounts-failed = Det gikk ikke.

## A login under way

accounts-open-login-page = Åpne innloggingssiden
accounts-copy-url = Kopier URL
accounts-login-page = 1. Åpne innloggingssiden, og logg inn.
accounts-login-enter-code = 2. Skriv inn denne koden på siden.
accounts-login-paste-code = 2. Lim inn koden som vises på siden etter at du har logget inn.
accounts-code = Kode
accounts-send-code = Send
accounts-login-waiting = Venter på at innloggingen skal bli ferdig …
accounts-cancel-login = Avbryt

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Legg til en konto for { $provider }
accounts-add-api-title = Registrer en API-tilkobling
accounts-add-saved-on = Lagres på { $machine }
accounts-add-done = La til { $detail }
accounts-step-page = Åpne innloggingssiden, og logg inn
accounts-step-google = Logg inn med Google-kontoen din
accounts-step-enter-code = Skriv inn denne koden på siden
accounts-step-paste-code = Lim inn koden som vises på siden etter at du har logget inn
accounts-step-paste-code-google = Lim inn autorisasjonskoden som vises på siden
accounts-step-wait = Vent til innloggingen er ferdig
accounts-login-starting = Starter innloggingen …
accounts-login-again = Start på nytt
accounts-login-not-started = Kunne ikke starte innloggingen.
accounts-code-refused = Koden virket ikke.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL-en til et Anthropic-kompatibelt API
accounts-api-model = Modellnavn
accounts-api-context = Kontekst (valgfritt)
accounts-api-key = API-nøkkel
accounts-api-key-note = Lagres bare på denne arbeidsserveren. Gasho-serveren beholder den ikke.
accounts-api-key-show = Vis nøkkel
accounts-api-key-hide = Skjul nøkkel
accounts-api-name-wrong = Navnet må ha 1–{ $max } tegn og ingen kontrolltegn.
accounts-api-model-wrong = Modellnavnet må ha 1–{ $max } tegn og ingen kontrolltegn.
accounts-api-context-wrong = Konteksten må være på 1–{ $max } tokener.
accounts-api-key-wrong = API-nøkkelen må være én linje på 1–{ $max } byte, uten mellomrom eller kontrolltegn.
accounts-api-url-wrong = URL-en er ikke gyldig.
accounts-api-url-scheme = URL-en må begynne med https:// eller http://.
accounts-api-url-login = URL-en kan ikke inneholde brukernavn eller passord.
accounts-api-url-far = En http-URL fungerer bare for denne maskinen, en privat adresse eller en Tailscale-adresse. Bruk https for alt annet.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Bytt konto
accounts-switch-about = Setter denne økten på pause og gjenopptar den samme samtalen med kontoen du velger. Prompt-cachen går tapt, så det neste svaret tar lengre tid og teller mer mot bruksgrensen din.
accounts-switch-about-paused = Denne økten er på pause. Neste gang den gjenopptas, bruker den kontoen du velger.
accounts-switch-current = Nåværende konto: { $name }
accounts-switch-run = Bytt
accounts-switch-running = Bytter …
accounts-switch-failed = Kunne ikke bytte konto.
accounts-switch-not-claude = Bare Claude Code-økter kan bytte konto.
accounts-switch-api-stays = En samtale på en API-tilkobling kan ikke bytte til en annen konto (slik at innholdet ikke sendes til en annen tjeneste).
accounts-switch-in-turn = Du kan ikke bytte konto midt i en runde. Bytt når økten er klar for ny prompt.
accounts-switch-input-waits = En prompt venter på tur til å bli sendt. Bytt når den er sendt og økten er klar for ny prompt.
accounts-switch-background = Arbeid kjører i bakgrunnen. Bytt når det er ferdig, eller når du har stoppet det.
accounts-switch-no-target = Det finnes ingen konto å bytte til. Logg inn under Kontoer.
