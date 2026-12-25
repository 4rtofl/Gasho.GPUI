# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Pluginuri
plugins-search = Caută după nume sau funcție
plugins-tab-installed = Instalate
plugins-tab-find = Descoperă
plugins-tab-updates = Actualizări
plugins-none-match = Niciun plugin găsit.
plugins-none-to-update = Niciun plugin de actualizat.
plugins-none-installed = Niciun plugin instalat deocamdată.
plugins-no-catalog = Nu există un catalog GashoPlugins.
plugins-catalog-loading = Se încarcă catalogul…
plugins-catalog-empty = GashoPlugins nu are pluginuri.
plugins-catalog-not-loaded = Catalogul nu a fost încă încărcat.
plugins-on-server = Pluginurile instalate pe serverul Gasho.
plugins-catalog-failed = Nu s-a putut încărca catalogul: { $why }

## Updating them all

plugins-update-all = Actualizează tot ({ $count })
plugins-updating-all = Se actualizează ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] Actualizați { $count } plugin?
    [few] Actualizați { $count } pluginuri?
   *[other] Actualizați { $count } de pluginuri?
}
plugins-update-all-how = Versiunile noi se descarcă din GashoPlugins și le înlocuiesc pe cele vechi, pe rând. Fiecare începe să ruleze imediat, pe ecranele deschise și în gasho-daemon.
plugins-update-all-failed-one = Un plugin care nu poate fi actualizat rămâne neschimbat, iar restul continuă.
plugins-update-all-leaving = Dacă părăsiți acest ecran, actualizarea în curs se termină, dar pluginurile următoare nu se mai actualizează.
plugins-confirm-update = Actualizează

## A card and its button

plugins-actions = { $count ->
    [one] { $count } acțiune
    [few] { $count } acțiuni
   *[other] { $count } de acțiuni
}
plugins-asks = Ce cere de la Gasho
plugins-runs = Comenzi pe care le rulează
plugins-install = Instalează
plugins-installing = Se instalează…
plugins-installed = Instalat
plugins-is-installed = Instalat
plugins-update = Actualizează
plugins-updating = Se actualizează…
plugins-updated = Actualizat

## What a plugin may do, one to a line

plugins-may-input = Trimite mesaje în sesiuni
plugins-may-launch = Pornește sesiuni
plugins-may-remove-session = Șterge sesiuni
plugins-may-remove-worktree = Șterge worktree-uri
plugins-may-notification = Primește notificările sesiunilor
plugins-may-terminal = Deschide terminale
plugins-may-process = Rulează comenzi
plugins-may-github-read = Citește de pe GitHub
plugins-may-github-write = Scrie pe GitHub
plugins-may-files-read = Citește fișierele din depozite
plugins-may-session-read = Citește conversațiile sesiunilor
plugins-may-session-ask = Pune întrebări într-o copie a unei sesiuni
plugins-permissions = Permisiuni: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Nu rulează pe un server de lucru.
plugins-old-daemon = Un server de lucru are un gasho-daemon vechi.
plugins-not-in-catalog = Nu este în catalogul GashoPlugins.
plugins-absorbed = Face parte acum din Gasho. Eliminați pluginul.
plugins-two-themes = Sunt activate două sau mai multe teme, iar cea folosită este { $theme }. Dezactivați-le pe cele pe care nu le folosiți.
plugins-version-needs-api = { $version } necesită API { $api }.
plugins-needs-api = Incompatibil cu acest Gasho (necesită API { $api }).
plugins-disabled = Este dezactivat.
plugins-in-development = În dezvoltare (legat dintr-un folder)
plugins-web-part = Ce adaugă la ecrane nu rulează în aplicația desktop (folosiți Gasho în browser).

## Its detail

plugins-asks-nothing = Nu acționează asupra sesiunilor sau worktree-urilor
plugins-where = Unde rulează
plugins-where-everywhere = În aplicație și pe toate serverele de lucru
plugins-where-app = Doar în aplicație
plugins-where-hub = În aplicație și pe serverul Gasho
plugins-where-hub-and-everywhere = În aplicație, pe serverul Gasho și pe toate serverele de lucru
plugins-where-unknown = Poate rula și în afara aplicației
plugins-open-settings = Deschide setările acestui plugin
plugins-enabled-at-once = Se activează imediat după instalare.
plugins-detail-installing = Se instalează…
plugins-detail-updating = Se actualizează…
plugins-detail-changing = Se modifică…
plugins-update-to = Actualizează la v{ $version }
plugins-enable = Activează
plugins-disable = Dezactivează
plugins-remove = Elimină
plugins-remove-link = Elimină (șterge legătura)
plugins-disabled-everywhere = Este dezactivat, așa că nu rulează pe niciun server de lucru.
plugins-no-working-servers = Niciun server de lucru înregistrat deocamdată.

## How its part on a working server stands

plugins-state-running = Rulează
plugins-state-stopped = În curs de pornire
plugins-state-off = Oprit
plugins-state-old = gasho-daemon este învechit
plugins-state-failed = Eșuat

## Before it is installed

plugins-install-ask = Instalați { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Se activează imediat după instalare. Pluginurile rulează cu aceleași permisiuni ca ecranele Gasho.
plugins-install-servers = Partea care rulează pe servere de lucru rulează pe toate, inclusiv pe cele înregistrate ulterior.

## Removing it, with 元に戻す

plugins-removed = S-a eliminat { $name }
plugins-restored = S-a restaurat { $name }

## Its settings

plugins-setting-shared = Comună tuturor dispozitivelor
plugins-not-a-number = Introduceți un număr.

## Errors

plugins-not-installed-now = Nu s-a putut instala.
plugins-not-updated = Nu s-a putut actualiza.
plugins-not-updated-to = Nu s-a putut actualiza la { $version }.
plugins-not-removed = Nu s-a putut elimina.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = Pluginul nu este instalat.
plugins-is-disabled = Pluginul este dezactivat.
plugins-api-unsupported = Această versiune a API-ului de pluginuri nu este acceptată.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Acest plugin nu are nicio componentă care să ruleze în aplicație (app).
plugins-part-newer-api = Acest Gasho poate rula partea app a pluginurilor până la API { $api } (acest plugin necesită API { $wanted }).
plugins-part-disabled = { $name } este dezactivat.
plugins-part-unavailable = Partea app a pluginurilor nu poate rula pe acest computer.
plugins-part-not-here = Partea app a pluginurilor nu poate rula pe acest ecran.
plugins-part-no-wasmtime = Nu s-a putut pregăti wasmtime: { $error }
plugins-part-no-thread = Nu se poate porni firul de execuție al pluginului: { $error }
plugins-part-no-runtime = Nu se poate pregăti mediul de execuție al pluginului: { $error }
plugins-part-stopped = Pluginul s-a oprit.
plugins-part-panicked = Pluginul a fost oprit, pentru că Gasho a întâmpinat o problemă la rularea lui.
plugins-part-failed = A apărut o eroare. Pentru detalii, verificați jurnalul Gasho.
plugins-component-not-started = Nu s-a putut porni componenta: { $error }
plugins-component-wrong-shape = Componenta nu are forma așteptată: { $error }
plugins-component-too-large = Componenta este prea mare ({ $size } B).
plugins-component-unread = Nu s-a putut citi componenta: { $error }
plugins-call-no-answer = Serverul Gasho nu a răspuns.
plugins-call-not-sent = Nu s-a putut trimite la serverul Gasho.
plugins-call-bad-json = Valoarea nu este JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Această vizualizare nu mai există. Redeschideți-o.
plugins-view-unknown-part = Această versiune Gasho nu poate afișa acest element
plugins-view-bad-tree = Arborele vizualizării nu are forma așteptată.
plugins-view-no-part = Partea din plugin care afișează acest ecran nu rulează.
plugins-view-server-missing = Serverul de lucru al acestui ecran nu a fost găsit.
plugins-view-server-offline = Acest ecran nu poate fi afișat, pentru că nu există conexiune la { $server }.
plugins-view-unusable = Acest ecran nu poate fi afișat, pentru că { $plugin } nu poate fi folosit pe { $server } ({ $why }).
plugins-view-why-old = versiunea care rulează acolo nu îl poate afișa
plugins-view-why-not-there = nu este instalat acolo
plugins-view-too-many = Sunt deschise prea multe ecrane de pluginuri. Închideți-le pe celelalte.
plugins-view-timed-out = Operațiunea a durat prea mult, așa că a fost oprită.
plugins-view-session = Sesiunea { $id }
