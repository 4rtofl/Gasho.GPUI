# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Konti
accounts-note = Kontiene på hver arbejdsserver: Claude Code, Codex, Antigravity og API-forbindelser.
accounts-note-two-agents = Claude Code- og Codex-kontiene på hver arbejdsserver.
accounts-no-machines = Ingen arbejdsservere endnu.
accounts-awaiting-machines = Venter på listen over arbejdsservere…
accounts-no-agents = Kunne ikke finde Claude Code eller Codex.
accounts-agents-untold = Denne gasho-daemon oplyser ikke sine agenters status.
accounts-daemon-too-old = Denne gasho-daemon understøtter ikke login og kontoskift her på siden. Opdater den for at bruge dem.
accounts-log-in-by-command = Kør denne kommando på arbejdsserveren for at logge ind.
accounts-none = Ingen konti.
accounts-none-add = Ingen konti. Tilføj en med +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API-forbindelse
accounts-how-claude = Log ind i en browser, og indsæt en kode
accounts-how-codex = Indtast en enhedskode i en browser
accounts-how-antigravity = Log ind med Google, og indsæt en kode
accounts-how-api = Registrer en URL, en model og en API-nøgle

## An account

accounts-home = Eksisterende login på denne maskine
accounts-no-address = Konto med ukendt adresse
accounts-this-one = denne konto
accounts-state-ready = Klar til brug
accounts-state-logged-out = Ikke logget ind
accounts-state-unchecked = Kunne ikke tjekke status
accounts-state-unknown = Ukendt status
accounts-no-limits = Ingen forbrugsgrænser uden Claude.ai-abonnement
accounts-reading-usage = Indlæser forbrug…

## The buttons of the list

accounts-add = Tilføj konto
accounts-log-in = Log ind
accounts-log-out = Log ud
accounts-make-default = Gør til standard

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] { $count } Codex-runde er i gang. Et skift genstarter Codex, og runden stopper. Vil du skifte alligevel?
   *[other] { $count } Codex-runder er i gang. Et skift genstarter Codex, og runderne stopper. Vil du skifte alligevel?
}
accounts-ask-log-out = Vil du logge ud af { $name }?
accounts-ask-log-out-default = Vil du logge ud af { $name }? Det er standardkontoen, så det eksisterende login på denne maskine bliver standard igen.
accounts-ask-log-out-of = Vil du logge ud af { $name } ({ $provider })?
accounts-ask-log-out-in-use = Sessionerne herunder bruger { $name }. Hvis du logger ud, kan de ikke fortsætte med denne konto. Vil du logge ud alligevel?
accounts-ask-remove-api = Vil du fjerne API-forbindelsen “{ $name }”? Dens nøgle slettes også fra denne maskine.
accounts-ask-remove-api-in-use = Sessionerne herunder bruger API-forbindelsen “{ $name }”. Hvis du fjerner den, kan de ikke fortsætte med den. Vil du fjerne den alligevel?
accounts-switch-now = Stop og skift
accounts-log-out-now = Log ud
accounts-remove-now = Fjern

## What was done, under the accounts

accounts-logged-in = Du er logget ind.
accounts-logged-out = Du er logget ud af { $name }.
accounts-removed = { $name } er fjernet.
accounts-added = { $name } er tilføjet.
accounts-cvp-on = CVP er slået til for { $name }. I denne kontos sessioner med Opus, Sonnet og Mythos vises “CVP” ved modelnavnet.
accounts-cvp-off = CVP er slået fra for { $name }.
accounts-switched = Skiftet til { $name }. Nye sessioner bruger den.
accounts-switched-stopped = { $count ->
    [one] Skiftet til { $name }. { $count } Codex-runde blev stoppet.
   *[other] Skiftet til { $name }. { $count } Codex-runder blev stoppet.
}
accounts-default-set = { $name } er nu standard for { $provider }. Nye sessioner bruger den.
accounts-default-set-stopped = { $count ->
    [one] { $name } er nu standard for { $provider }. { $count } Codex-runde blev stoppet.
   *[other] { $name } er nu standard for { $provider }. { $count } Codex-runder blev stoppet.
}
accounts-failed = Det lykkedes ikke.

## A login under way

accounts-open-login-page = Åbn loginsiden
accounts-copy-url = Kopiér URL
accounts-login-page = 1. Åbn loginsiden, og log ind.
accounts-login-enter-code = 2. Indtast denne kode på siden.
accounts-login-paste-code = 2. Indsæt den kode, siden viser, når du har logget ind.
accounts-code = Kode
accounts-send-code = Send
accounts-login-waiting = Venter på, at login gennemføres…
accounts-cancel-login = Annuller

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Tilføj en konto til { $provider }
accounts-add-api-title = Registrer en API-forbindelse
accounts-add-saved-on = Gemmes på { $machine }
accounts-add-done = { $detail } er tilføjet
accounts-step-page = Åbn loginsiden, og log ind
accounts-step-google = Log ind med din Google-konto
accounts-step-enter-code = Indtast denne kode på siden
accounts-step-paste-code = Indsæt den kode, siden viser, når du har logget ind
accounts-step-paste-code-google = Indsæt den godkendelseskode, siden viser
accounts-step-wait = Vent på, at login gennemføres
accounts-login-starting = Starter login…
accounts-login-again = Start igen
accounts-login-not-started = Kunne ikke starte login.
accounts-code-refused = Koden virkede ikke.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL’en til en Anthropic-kompatibel API
accounts-api-model = Modelnavn
accounts-api-context = Kontekst (valgfrit)
accounts-api-key = API-nøgle
accounts-api-key-note = Gemmes kun på denne arbejdsserver. Gasho-serveren gemmer den ikke.
accounts-api-key-show = Vis nøgle
accounts-api-key-hide = Skjul nøgle
accounts-api-name-wrong = Navnet skal være på 1–{ $max } tegn uden kontroltegn.
accounts-api-model-wrong = Modelnavnet skal være på 1–{ $max } tegn uden kontroltegn.
accounts-api-context-wrong = Konteksten skal være på 1–{ $max } tokens.
accounts-api-key-wrong = API-nøglen skal være én linje på 1–{ $max } byte uden mellemrum og kontroltegn.
accounts-api-url-wrong = URL’en er ikke gyldig.
accounts-api-url-scheme = URL’en skal starte med https:// eller http://.
accounts-api-url-login = URL’en må ikke indeholde et brugernavn eller en adgangskode.
accounts-api-url-far = En http-URL kan kun bruges til denne maskine, en privat adresse eller en Tailscale-adresse. Brug https til alt andet.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Skift konto
accounts-switch-about = Sætter sessionen på pause og genoptager samme samtale med den konto, du vælger. Promptcachen går tabt, så det næste svar tager længere tid og giver et højere forbrug.
accounts-switch-about-paused = Sessionen er på pause. Den bruger den valgte konto, næste gang den genoptages.
accounts-switch-current = Nuværende konto: { $name }
accounts-switch-run = Skift
accounts-switch-running = Skifter…
accounts-switch-failed = Kunne ikke skifte konto.
accounts-switch-not-claude = Kun Claude Code-sessioner kan skifte konto.
accounts-switch-api-stays = En samtale på en API-forbindelse kan ikke skifte til en anden konto (så dens indhold ikke sendes til en anden tjeneste).
accounts-switch-in-turn = Du kan ikke skifte konto midt i en runde. Skift, når sessionen er klar til input.
accounts-switch-input-waits = En prompt venter på at blive sendt. Skift, når den er sendt, og sessionen er klar til input.
accounts-switch-background = Der kører arbejde i baggrunden. Skift, når det er færdigt, eller når du har stoppet det.
accounts-switch-no-target = Der er ingen konto at skifte til. Log ind under Konti.
