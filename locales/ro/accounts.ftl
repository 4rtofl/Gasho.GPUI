# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Conturi
accounts-note = Conturile de pe fiecare server de lucru: Claude Code, Codex, Antigravity și conexiuni API.
accounts-note-two-agents = Conturile Claude Code și Codex de pe fiecare server de lucru.
accounts-no-machines = Niciun server de lucru deocamdată.
accounts-awaiting-machines = Se așteaptă lista serverelor de lucru…
accounts-no-agents = Nu s-a găsit nici Claude Code, nici Codex.
accounts-agents-untold = Acest gasho-daemon nu raportează starea agenților.
accounts-daemon-too-old = Acest gasho-daemon nu permite autentificarea și schimbarea contului din acest ecran. Actualizați-l pentru a le folosi.
accounts-log-in-by-command = Pentru autentificare, rulați această comandă pe serverul de lucru.
accounts-none = Niciun cont.
accounts-none-add = Niciun cont. Adăugați unul cu „+”.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = Conexiune API
accounts-how-claude = Vă autentificați în browser, apoi lipiți un cod
accounts-how-codex = Introduceți un cod de dispozitiv în browser
accounts-how-antigravity = Vă autentificați cu Google, apoi lipiți un cod
accounts-how-api = Înregistrați un URL, un model și o cheie API

## An account

accounts-home = Autentificarea existentă pe serverul de lucru
accounts-no-address = Cont cu adresă necunoscută
accounts-this-one = acest cont
accounts-state-ready = Gata de utilizare
accounts-state-logged-out = Neautentificat
accounts-state-unchecked = Nu s-a putut verifica starea
accounts-state-unknown = Stare necunoscută
accounts-no-limits = Nu e un plan Claude.ai, deci nu are limite de utilizare
accounts-reading-usage = Se încarcă utilizarea…

## The buttons of the list

accounts-add = Adaugă un cont
accounts-log-in = Autentificare
accounts-log-out = Ieși din cont
accounts-make-default = Setează ca implicit

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] { $count } rundă Codex este în curs. Schimbarea contului repornește Codex, iar runda se oprește. Îl schimbați totuși?
    [few] { $count } runde Codex sunt în curs. Schimbarea contului repornește Codex, iar rundele se opresc. Îl schimbați totuși?
   *[other] { $count } de runde Codex sunt în curs. Schimbarea contului repornește Codex, iar rundele se opresc. Îl schimbați totuși?
}
accounts-ask-log-out = Ieșiți din { $name }?
accounts-ask-log-out-default = Ieșiți din { $name }? Este contul implicit, așa că se revine la autentificarea existentă pe serverul de lucru.
accounts-ask-log-out-of = Ieșiți din { $name } ({ $provider })?
accounts-ask-log-out-in-use = Sesiunile de mai jos folosesc { $name }. Dacă ieșiți din cont, nu mai pot continua cu acest cont. Ieșiți totuși?
accounts-ask-remove-api = Eliminați conexiunea API „{ $name }”? Cheia ei se șterge și de pe acest server de lucru.
accounts-ask-remove-api-in-use = Sesiunile de mai jos folosesc conexiunea API „{ $name }”. Dacă o eliminați, nu mai pot continua cu ea. O eliminați totuși?
accounts-switch-now = Oprește și schimbă
accounts-log-out-now = Ieși din cont
accounts-remove-now = Elimină

## What was done, under the accounts

accounts-logged-in = V-ați autentificat.
accounts-logged-out = Ați ieșit din { $name }.
accounts-removed = S-a eliminat { $name }.
accounts-added = S-a adăugat { $name }.
accounts-cvp-on = CVP a fost activat pentru { $name }. Sesiunile Opus, Sonnet și Mythos ale acestui cont afișează „CVP” lângă numele modelului.
accounts-cvp-off = CVP a fost dezactivat pentru { $name }.
accounts-switched = S-a trecut la { $name }. Va fi folosit de sesiunile noi.
accounts-switched-stopped = { $count ->
    [one] S-a trecut la { $name }. { $count } rundă Codex a fost oprită.
    [few] S-a trecut la { $name }. { $count } runde Codex au fost oprite.
   *[other] S-a trecut la { $name }. { $count } de runde Codex au fost oprite.
}
accounts-default-set = { $name } este acum contul implicit pentru { $provider }. Va fi folosit de sesiunile noi.
accounts-default-set-stopped = { $count ->
    [one] { $name } este acum contul implicit pentru { $provider }. { $count } rundă Codex a fost oprită.
    [few] { $name } este acum contul implicit pentru { $provider }. { $count } runde Codex au fost oprite.
   *[other] { $name } este acum contul implicit pentru { $provider }. { $count } de runde Codex au fost oprite.
}
accounts-failed = Operațiunea nu a reușit.

## A login under way

accounts-open-login-page = Deschide pagina
accounts-copy-url = Copiază URL-ul
accounts-login-page = 1. Deschideți pagina de autentificare și autentificați-vă.
accounts-login-enter-code = 2. Introduceți acest cod în pagină.
accounts-login-paste-code = 2. Lipiți codul afișat în pagină după autentificare.
accounts-code = Cod
accounts-send-code = Trimite
accounts-login-waiting = Se așteaptă finalizarea autentificării…
accounts-cancel-login = Anulează

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Adaugă un cont { $provider }
accounts-add-api-title = Înregistrează o conexiune API
accounts-add-saved-on = Se va salva pe { $machine }
accounts-add-done = S-a adăugat { $detail }
accounts-step-page = Deschideți pagina de autentificare și autentificați-vă
accounts-step-google = Autentificați-vă cu contul Google
accounts-step-enter-code = Introduceți acest cod în pagină
accounts-step-paste-code = Lipiți codul afișat în pagină după autentificare
accounts-step-paste-code-google = Lipiți codul de autorizare afișat în pagină
accounts-step-wait = Așteptați finalizarea autentificării
accounts-login-starting = Se începe autentificarea…
accounts-login-again = Începe din nou
accounts-login-not-started = Nu s-a putut începe autentificarea.
accounts-code-refused = Codul nu a funcționat.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL-ul unui API compatibil cu Anthropic
accounts-api-model = Numele modelului
accounts-api-context = Context (opțional)
accounts-api-key = Cheie API
accounts-api-key-note = Se salvează doar pe acest server de lucru. Serverul Gasho nu o păstrează.
accounts-api-key-show = Afișează cheia
accounts-api-key-hide = Ascunde cheia
accounts-api-name-wrong = Numele trebuie să aibă 1–{ $max } de caractere, fără caractere de control.
accounts-api-model-wrong = Numele modelului trebuie să aibă 1–{ $max } de caractere, fără caractere de control.
accounts-api-context-wrong = Contextul trebuie să aibă 1–{ $max } de tokeni.
accounts-api-key-wrong = Cheia API trebuie să fie o singură linie de 1–{ $max } de octeți, fără spații sau caractere de control.
accounts-api-url-wrong = URL-ul nu este valid.
accounts-api-url-scheme = URL-ul trebuie să înceapă cu https:// sau http://.
accounts-api-url-login = URL-ul nu poate conține un nume de utilizator sau o parolă.
accounts-api-url-far = Un URL http funcționează doar pentru acest server de lucru, o adresă privată sau o adresă Tailscale. Pentru orice altceva, folosiți https.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Schimbă contul
accounts-switch-about = Pune sesiunea în pauză și reia aceeași conversație cu contul ales. Memoria cache a prompturilor se pierde, așa că următorul răspuns durează mai mult și consumă mai mult din limită.
accounts-switch-about-paused = Această sesiune este în pauză. La următoarea reluare va folosi contul ales.
accounts-switch-current = Contul curent: { $name }
accounts-switch-run = Schimbă
accounts-switch-running = Se schimbă…
accounts-switch-failed = Nu s-a putut schimba contul.
accounts-switch-not-claude = Contul se poate schimba doar la sesiunile Claude Code.
accounts-switch-api-stays = O conversație pe o conexiune API nu poate trece la alt cont (conținutul ei nu trebuie să ajungă la alt serviciu).
accounts-switch-in-turn = Contul nu se poate schimba în timpul unei runde. Schimbați-l când sesiunea este gata de un nou prompt.
accounts-switch-input-waits = Un prompt își așteaptă rândul la trimitere. Schimbați contul după ce este trimis și sesiunea este gata de un nou prompt.
accounts-switch-background = Se lucrează în fundal. Schimbați contul după ce lucrul se termină sau îl opriți.
accounts-switch-no-target = Nu există un alt cont la care să treceți. Autentificați-vă în ecranul Conturi.
