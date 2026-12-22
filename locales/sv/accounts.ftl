# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Konton
accounts-note = Kontona på varje arbetsserver: Claude Code, Codex, Antigravity och API-anslutningar.
accounts-note-two-agents = Claude Code- och Codex-kontona på varje arbetsserver.
accounts-no-machines = Inga arbetsservrar än.
accounts-awaiting-machines = Väntar på listan över arbetsservrar…
accounts-no-agents = Hittade varken Claude Code eller Codex.
accounts-agents-untold = Den här versionen av gasho-daemon rapporterar inte agenternas status.
accounts-daemon-too-old = Den här versionen av gasho-daemon har inte stöd för att logga in eller byta konto på den här sidan. Uppdatera den för att kunna göra det.
accounts-log-in-by-command = Logga in genom att köra det här kommandot på arbetsservern.
accounts-none = Inga konton.
accounts-none-add = Inga konton. Lägg till ett med +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API-anslutning
accounts-how-claude = Logga in i en webbläsare och klistra in en kod
accounts-how-codex = Ange en enhetskod i en webbläsare
accounts-how-antigravity = Logga in med Google och klistra in en kod
accounts-how-api = Registrera URL, modell och API-nyckel

## An account

accounts-home = Befintlig inloggning på den här maskinen
accounts-no-address = Konto med okänd adress
accounts-this-one = det här kontot
accounts-state-ready = Redo att användas
accounts-state-logged-out = Inte inloggad
accounts-state-unchecked = Kunde inte kontrollera statusen
accounts-state-unknown = Okänd status
accounts-no-limits = Inga användningsgränser utan Claude.ai-abonnemang
accounts-reading-usage = Laddar användning…

## The buttons of the list

accounts-add = Lägg till konto
accounts-log-in = Logga in
accounts-log-out = Logga ut
accounts-make-default = Gör till standard

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] { $count } Codex-omgång körs nu. Om du byter startas Codex om och omgången avbryts. Vill du byta ändå?
   *[other] { $count } Codex-omgångar körs nu. Om du byter startas Codex om och omgångarna avbryts. Vill du byta ändå?
}
accounts-ask-log-out = Vill du logga ut från { $name }?
accounts-ask-log-out-default = Vill du logga ut från { $name }? Det är standardkontot, så den befintliga inloggningen på den här maskinen blir standard igen.
accounts-ask-log-out-of = Vill du logga ut från { $name } ({ $provider })?
accounts-ask-log-out-in-use = Sessionerna nedan använder { $name }. Om du loggar ut kan de inte fortsätta med kontot. Vill du logga ut ändå?
accounts-ask-remove-api = Vill du ta bort API-anslutningen ”{ $name }”? Nyckeln raderas också från den här maskinen.
accounts-ask-remove-api-in-use = Sessionerna nedan använder API-anslutningen ”{ $name }”. Om du tar bort den kan de inte fortsätta med den. Vill du ta bort den ändå?
accounts-switch-now = Stoppa och byt
accounts-log-out-now = Logga ut
accounts-remove-now = Ta bort

## What was done, under the accounts

accounts-logged-in = Du är inloggad.
accounts-logged-out = Du har loggat ut från { $name }.
accounts-removed = { $name } har tagits bort.
accounts-added = { $name } har lagts till.
accounts-cvp-on = CVP har aktiverats för { $name }. I det här kontots sessioner med Opus, Sonnet och Mythos visas ”CVP” vid modellnamnet.
accounts-cvp-off = CVP har inaktiverats för { $name }.
accounts-switched = Bytte till { $name }. Nya sessioner använder det kontot.
accounts-switched-stopped = { $count ->
    [one] Bytte till { $name }. { $count } Codex-omgång avbröts.
   *[other] Bytte till { $name }. { $count } Codex-omgångar avbröts.
}
accounts-default-set = { $name } är nu standard för { $provider }. Nya sessioner använder det kontot.
accounts-default-set-stopped = { $count ->
    [one] { $name } är nu standard för { $provider }. { $count } Codex-omgång avbröts.
   *[other] { $name } är nu standard för { $provider }. { $count } Codex-omgångar avbröts.
}
accounts-failed = Det fungerade inte.

## A login under way

accounts-open-login-page = Öppna inloggningssidan
accounts-copy-url = Kopiera URL
accounts-login-page = 1. Öppna inloggningssidan och logga in.
accounts-login-enter-code = 2. Ange den här koden på sidan.
accounts-login-paste-code = 2. Klistra in koden som visas på sidan när du har loggat in.
accounts-code = Kod
accounts-send-code = Skicka
accounts-login-waiting = Väntar på att inloggningen ska bli klar…
accounts-cancel-login = Avbryt

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Lägg till ett konto för { $provider }
accounts-add-api-title = Registrera en API-anslutning
accounts-add-saved-on = Sparas på { $machine }
accounts-add-done = { $detail } har lagts till
accounts-step-page = Öppna inloggningssidan och logga in
accounts-step-google = Logga in med ditt Google-konto
accounts-step-enter-code = Ange den här koden på sidan
accounts-step-paste-code = Klistra in koden som visas på sidan när du har loggat in
accounts-step-paste-code-google = Klistra in auktoriseringskoden som visas på sidan
accounts-step-wait = Vänta tills inloggningen är klar
accounts-login-starting = Startar inloggningen…
accounts-login-again = Börja om
accounts-login-not-started = Kunde inte starta inloggningen.
accounts-code-refused = Koden fungerade inte.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL till ett Anthropic-kompatibelt API
accounts-api-model = Modellnamn
accounts-api-context = Kontext (valfritt)
accounts-api-key = API-nyckel
accounts-api-key-note = Sparas bara på den här arbetsservern. Gasho-servern sparar den inte.
accounts-api-key-show = Visa nyckeln
accounts-api-key-hide = Dölj nyckeln
accounts-api-name-wrong = Namnet måste vara 1–{ $max } tecken långt och får inte innehålla styrtecken.
accounts-api-model-wrong = Modellnamnet måste vara 1–{ $max } tecken långt och får inte innehålla styrtecken.
accounts-api-context-wrong = Kontexten måste vara 1–{ $max } tokens.
accounts-api-key-wrong = API-nyckeln måste vara en enda rad på 1–{ $max } byte, utan blanksteg och styrtecken.
accounts-api-url-wrong = URL:en är ogiltig.
accounts-api-url-scheme = URL:en måste börja med https:// eller http://.
accounts-api-url-login = URL:en får inte innehålla användarnamn eller lösenord.
accounts-api-url-far = En http-URL fungerar bara för den här maskinen, en privat adress eller en Tailscale-adress. Använd https för allt annat.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Byt konto
accounts-switch-about = Pausar sessionen och återupptar samma konversation med kontot du väljer. Promptcachen går förlorad, så nästa svar tar längre tid och användningen blir högre.
accounts-switch-about-paused = Sessionen är pausad. När den återupptas använder den kontot du väljer.
accounts-switch-current = Nuvarande konto: { $name }
accounts-switch-run = Byt
accounts-switch-running = Byter…
accounts-switch-failed = Kunde inte byta konto.
accounts-switch-not-claude = Bara Claude Code-sessioner kan byta konto.
accounts-switch-api-stays = En konversation på en API-anslutning kan inte byta till ett annat konto (så att innehållet inte skickas till en annan tjänst).
accounts-switch-in-turn = Du kan inte byta konto under en omgång. Byt när sessionen är redo för en ny prompt.
accounts-switch-input-waits = En prompt väntar på att skickas. Byt när den har skickats och sessionen är redo för en ny prompt.
accounts-switch-background = Arbete körs i bakgrunden. Byt när det är klart eller när du har stoppat det.
accounts-switch-no-target = Det finns inget konto att byta till. Logga in på sidan Konton.
