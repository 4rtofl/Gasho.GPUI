# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Fiókok
accounts-note = Az egyes munkaszerverek fiókjai: Claude Code, Codex, Antigravity és API-kapcsolatok.
accounts-note-two-agents = Az egyes munkaszerverek Claude Code- és Codex-fiókjai.
accounts-no-machines = Még nincs munkaszerver.
accounts-awaiting-machines = Várakozás a munkaszerverek listájára…
accounts-no-agents = Nem található sem a Claude Code, sem a Codex.
accounts-agents-untold = Ez a gasho-daemon nem közli az ügynökei állapotát.
accounts-daemon-too-old = Ez a gasho-daemon nem támogatja a bejelentkezést és a fiókváltást ezen a képernyőn. A használatukhoz frissítse.
accounts-log-in-by-command = A bejelentkezéshez futtassa ezt a parancsot a munkaszerveren.
accounts-none = Nincs fiók.
accounts-none-add = Nincs fiók. A + gombbal adhat hozzá egyet.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API-kapcsolat
accounts-how-claude = Bejelentkezés böngészőben, majd a kód beillesztése
accounts-how-codex = Eszközkód megadása böngészőben
accounts-how-antigravity = Google-bejelentkezés, majd a kód beillesztése
accounts-how-api = URL, modell és API-kulcs regisztrálása

## An account

accounts-home = A gép meglévő bejelentkezése
accounts-no-address = Ismeretlen című fiók
accounts-this-one = ez a fiók
accounts-state-ready = Használatra kész
accounts-state-logged-out = Nincs bejelentkezve
accounts-state-unchecked = Nem sikerült ellenőrizni az állapotát
accounts-state-unknown = Ismeretlen állapot
accounts-no-limits = Nem Claude.ai-csomag, ezért nincs használati korlát
accounts-reading-usage = Használat betöltése…

## The buttons of the list

accounts-add = Fiók hozzáadása
accounts-log-in = Bejelentkezés
accounts-log-out = Kijelentkezés
accounts-make-default = Legyen alap

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] Most { $count } Codex-forduló fut. A váltás újraindítja a Codexet, ami ezt a fordulót leállítja. Mégis vált?
   *[other] Most { $count } Codex-forduló fut. A váltás újraindítja a Codexet, ami ezeket a fordulókat leállítja. Mégis vált?
}
accounts-ask-log-out = Kijelentkezik ebből a fiókból: { $name }?
accounts-ask-log-out-default = Kijelentkezik ebből a fiókból: { $name }? Ez az alapértelmezett fiók, ezért utána ismét a gép meglévő bejelentkezése lesz az alapértelmezett.
accounts-ask-log-out-of = Kijelentkezik ebből a fiókból: { $name } ({ $provider })?
accounts-ask-log-out-in-use = Az alábbi munkamenetek ezt a fiókot használják: { $name }. Ha kijelentkezik, ezzel a fiókkal nem folytathatók. Mégis kijelentkezik?
accounts-ask-remove-api = Eltávolítja ezt az API-kapcsolatot: „{ $name }”? A kulcsa erről a gépről is törlődik.
accounts-ask-remove-api-in-use = Az alábbi munkamenetek ezt az API-kapcsolatot használják: „{ $name }”. Ha eltávolítja, nem folytathatók vele. Mégis eltávolítja?
accounts-switch-now = Leállítás és váltás
accounts-log-out-now = Kijelentkezés
accounts-remove-now = Eltávolítás

## What was done, under the accounts

accounts-logged-in = Sikeres bejelentkezés.
accounts-logged-out = Sikeres kijelentkezés: { $name }.
accounts-removed = Eltávolítva: { $name }.
accounts-added = Hozzáadva: { $name }.
accounts-cvp-on = CVP bekapcsolva ennél a fióknál: { $name }. A fiók Opus-, Sonnet- és Mythos-munkameneteiben a modell neve mellett „CVP” látható.
accounts-cvp-off = CVP kikapcsolva ennél a fióknál: { $name }.
accounts-switched = Átváltva erre: { $name }. Az új munkamenetek már ezt használják.
accounts-switched-stopped = Átváltva erre: { $name }. { $count } Codex-forduló leállt.
accounts-default-set = Új alapértelmezett fiók ({ $provider }): { $name }. Az új munkamenetek már ezt használják.
accounts-default-set-stopped = Új alapértelmezett fiók ({ $provider }): { $name }. { $count } Codex-forduló leállt.
accounts-failed = Nem sikerült.

## A login under way

accounts-open-login-page = Oldal megnyitása
accounts-copy-url = URL másolása
accounts-login-page = 1. Nyissa meg a bejelentkezési oldalt, és jelentkezzen be.
accounts-login-enter-code = 2. Írja be ezt a kódot az oldalon.
accounts-login-paste-code = 2. Illessze be a kódot, amelyet az oldal a bejelentkezés után megjelenít.
accounts-code = Kód
accounts-send-code = Küldés
accounts-login-waiting = Várakozás a bejelentkezés befejezésére…
accounts-cancel-login = Mégse

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Fiók hozzáadása: { $provider }
accounts-add-api-title = API-kapcsolat regisztrálása
accounts-add-saved-on = Mentés helye: { $machine }
accounts-add-done = Hozzáadva: { $detail }
accounts-step-page = Nyissa meg a bejelentkezési oldalt, és jelentkezzen be
accounts-step-google = Jelentkezzen be a Google-fiókjával
accounts-step-enter-code = Írja be ezt a kódot az oldalon
accounts-step-paste-code = Illessze be a kódot, amelyet az oldal a bejelentkezés után megjelenít
accounts-step-paste-code-google = Illessze be az oldalon megjelenő engedélyezési kódot
accounts-step-wait = Várja meg, amíg a bejelentkezés befejeződik
accounts-login-starting = Bejelentkezés indítása…
accounts-login-again = Újrakezdés
accounts-login-not-started = Nem sikerült elindítani a bejelentkezést.
accounts-code-refused = A kód nem megfelelő.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = Egy Anthropic-kompatibilis API URL-címe
accounts-api-model = Modellnév
accounts-api-context = Kontextus (opcionális)
accounts-api-key = API-kulcs
accounts-api-key-note = Csak ezen a munkaszerveren van tárolva. A Gasho-szerver nem őrzi meg.
accounts-api-key-show = Kulcs megjelenítése
accounts-api-key-hide = Kulcs elrejtése
accounts-api-name-wrong = A név 1–{ $max } karakter lehet, vezérlőkarakterek nélkül.
accounts-api-model-wrong = A modellnév 1–{ $max } karakter lehet, vezérlőkarakterek nélkül.
accounts-api-context-wrong = A kontextus 1–{ $max } token lehet.
accounts-api-key-wrong = Az API-kulcs egyetlen sor lehet, 1–{ $max } bájt hosszan, szóközök és vezérlőkarakterek nélkül.
accounts-api-url-wrong = Érvénytelen URL.
accounts-api-url-scheme = Az URL elején https:// vagy http:// álljon.
accounts-api-url-login = Az URL nem tartalmazhat felhasználónevet vagy jelszót.
accounts-api-url-far = A http:// kezdetű URL csak ehhez a géphez, privát címhez vagy Tailscale-címhez használható. Minden máshoz https kell.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Fiókváltás
accounts-switch-about = Szünetelteti ezt a munkamenetet, majd a választott fiókkal folytatja ugyanazt a beszélgetést. A promptgyorsítótár elvész, ezért a következő válasz tovább tart, és többet fogyaszt a keretéből.
accounts-switch-about-paused = Ez a munkamenet szünetel. A következő folytatáskor már a választott fiókot használja.
accounts-switch-current = Jelenlegi fiók: { $name }
accounts-switch-run = Váltás
accounts-switch-running = Váltás…
accounts-switch-failed = Nem sikerült fiókot váltani.
accounts-switch-not-claude = Csak Claude Code-munkamenetben lehet fiókot váltani.
accounts-switch-api-stays = API-kapcsolatot használó beszélgetés nem válthat másik fiókra (hogy a tartalma ne kerüljön másik szolgáltatáshoz).
accounts-switch-in-turn = Forduló közben nem lehet fiókot váltani. Váltson akkor, amikor a munkamenet már utasításra kész.
accounts-switch-input-waits = Egy utasítás még a sorára vár. Váltson akkor, amikor már elment, és a munkamenet utasításra kész.
accounts-switch-background = Munka fut a háttérben. Váltson akkor, amikor befejeződött, vagy miután leállította.
accounts-switch-no-target = Nincs másik fiók, amelyre váltani lehetne. Jelentkezzen be a Fiókok képernyőn.
