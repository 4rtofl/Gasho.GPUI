# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Setări
settings-none-found = Nicio setare găsită.
settings-agents-heading = Valori implicite pentru sesiunile noi
settings-agents = Agenți

## 一般

settings-general = General
settings-general-value-on = Trimite cu Ctrl+Enter: da
settings-general-value-off = Trimite cu Ctrl+Enter: nu
settings-general-words = trimite cu Ctrl+Enter trimitere linie nouă Enter Return

settings-ctrl-enter-send = Trimite cu Ctrl+Enter
settings-ctrl-enter-send-description = Când este activată, Enter începe o linie nouă în caseta de mesaj, iar Ctrl+Enter (⌘+Enter pe macOS) trimite. Când este dezactivată, Enter trimite, iar Shift+Enter începe o linie nouă. Această setare este doar pentru acest dispozitiv.
settings-ctrl-enter-send-not-saved = Nu s-a putut salva modul de trimitere a mesajelor. { $error }

## 表示

settings-display = Afișare
settings-display-value = Textul conversației: { $size }px
settings-display-words = dimensiunea textului conversației font literă mărime mostră valoarea implicită

settings-theme = Temă
settings-theme-description = Culorile întregului ecran. Până când alegeți o temă, se folosesc culorile pluginului de temă activat. Această setare este doar pentru acest dispozitiv.
settings-theme-gasho = Gasho (implicit)
settings-theme-light = Luminoasă
settings-theme-not-saved = Nu s-a putut salva tema. { $error }
settings-theme-plugin-note = Puteți alege o temă în Setări, la „Afișare”.
settings-theme-words = temă culori schemă de culori

settings-island-header = Afișează antetul ca Dynamic Island
settings-island-header-description = Antetul de pe ecranul sesiunii plutește deasupra conversației ca o Dynamic Island. De obicei este restrâns și se deschide când treceți cu indicatorul peste el. Această setare este doar pentru acest dispozitiv.
settings-island-header-not-saved = Nu s-a putut salva setarea antetului. { $error }

settings-text-size = Dimensiunea textului conversației
settings-text-size-description = Textul conversației de pe ecranul sesiunii. Caseta de mesaj rămâne neschimbată. Această setare este doar pentru acest dispozitiv.
settings-text-size-description-plugins = Textul conversației de pe ecranul sesiunii și textul pe care îl citiți pe ecranele pluginurilor. Caseta de mesaj și butoanele rămân neschimbate. Această setare este doar pentru acest dispozitiv.
settings-text-size-standard = { " " }(implicit)
settings-text-size-reset = Revino la valoarea implicită
settings-text-size-smaller = Mai mic
settings-text-size-larger = Mai mare
settings-text-size-sample = Mostră
settings-text-size-not-saved = Nu s-a putut salva dimensiunea textului. { $error }

settings-sample-request = Uneori, butonul de autentificare nu poate fi apăsat. Află de ce și repară-l
settings-sample-cause = Cauza era condiția care dezactivează butonul. O adresă de e-mail cu **spații** înainte sau după ea era considerată nevalidă.
settings-sample-trimmed = Spațiile dinainte și de după adresă sunt acum eliminate înainte de verificare
settings-sample-tested = Am adăugat un test pentru `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Despre { $title }

## 通知

settings-notifications = Notificări
settings-notifications-on = { $count ->
    [one] Activate · { $count } tip
    [few] Activate · { $count } tipuri
   *[other] Activate · { $count } de tipuri
}
settings-notifications-off = Dezactivate
settings-notifications-words = clopoțel notificări pe desktop notifică pe acest dispozitiv notificări în Acasă finalizat vă așteaptă gata de un nou prompt eroare

settings-notify = Notifică pe acest dispozitiv
settings-notify-description = Cât timp rulează Gasho, notificările de sistem afișează doar numele sesiunii și tipul notificării, niciodată conținutul conversației. Acest dispozitiv nu primește notificări cât timp Gasho este în prim-plan. Această setare este doar pentru acest dispozitiv.
settings-notify-choose = Activați această opțiune pentru a alege despre ce primiți notificări.
settings-notify-not-saved = Nu s-au putut salva setările pentru notificări. { $error }
settings-notify-not-shown = Nu s-a putut afișa o notificare pe acest dispozitiv: { $why }

settings-home-notify = Notificări în Acasă
settings-home-notify-description = Tipurile afișate în lista din Acasă, în numărul de lângă „Acasă” și pe clopoțeii din bara laterală și de pe file. Notificările de tipurile dezactivate se păstrează totuși. „Notifică pe acest dispozitiv” stabilește care dintre ele ajung pe acest dispozitiv. La fel pe toate dispozitivele.

settings-notify-done = Finalizat
settings-notify-done-note = Când agentul își termină răspunsul
settings-notify-permission = Vă așteaptă
settings-notify-permission-note = Când o cerere de permisiune, o întrebare sau un plan are nevoie de răspuns
settings-notify-idle = Gata de un nou prompt
settings-notify-idle-note = Când nu se scrie nimic o vreme după un răspuns
settings-notify-error = Eroare
settings-notify-error-note = Când o sesiune se oprește din cauza unei erori

## The agents' defaults

settings-agent-default = Implicit în { $agent }
settings-no-effort = Fără Effort
settings-claude-words = agent implicit model implicit Effort implicit Opus Fable Sonnet Haiku
settings-agent-words = agent implicit model Effort
settings-qwen-words = agent implicit model Effort fără gândire
settings-defaults-words = agent implicit model Effort prețuri

settings-default-agent = Setează ca agent implicit
settings-default-agent-claude = „+” pornește Claude Code. Opțiunea se dezactivează când setați alt agent ca implicit. La fel pe toate dispozitivele.
settings-default-agent-other = „+” pornește { $agent } sau, pe un server de lucru care nu poate folosi { $agent }, Claude Code. Dezactivați opțiunea pentru a reveni la Claude Code. La fel pe toate dispozitivele.
settings-defaults-agent = Agentul implicit
settings-defaults-agent-description = Agentul pe care îl pornește „+”. Pe un server de lucru care nu poate folosi agentul ales, „+” pornește Claude Code. La fel pe toate dispozitivele.
settings-defaults-claude-description = Modelul și nivelul Effort pentru sesiunile Claude Code noi, pornite din ecran, dintr-un plugin sau cu gasho-daemon session launch. Dacă modelul nu are nivelul Effort, sesiunea pornește cu cel mai apropiat nivel pe care îl are modelul. După pornire, le puteți schimba pe amândouă din caseta de mesaj, doar pentru acea sesiune. Nu se folosesc la redeschiderea unei sesiuni sau la crearea unui fork. La fel pe toate dispozitivele.
settings-defaults-pick-model = Alege un model
settings-defaults-models = Modele { $agent }
settings-defaults-price = Intrare ${ $input } · Ieșire ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Modelul pentru sesiunile Claude Code noi, pornite din ecran, dintr-un plugin sau cu gasho-daemon session launch. După pornire, puteți schimba modelul sesiunii din caseta de mesaj. Nu se folosește la redeschiderea unei sesiuni sau la crearea unui fork. La fel pe toate dispozitivele.
settings-claude-effort-description = Nivelul Effort pentru sesiunile Claude Code noi. Dacă modelul nu îl are, sesiunea pornește cu cel mai apropiat nivel pe care îl are modelul. Nu se folosește la redeschiderea unei sesiuni sau la crearea unui fork. La fel pe toate dispozitivele.
settings-agent-model-description = Modelul și nivelul Effort pentru sesiunile { $agent } noi, pornite din ecran, dintr-un plugin sau cu gasho-daemon session launch. Dacă { $agent } de pe serverul de lucru nu are unul dintre ele, sesiunea pornește fără el și acest lucru apare pe ecran. Nu se folosește la redeschiderea unei sesiuni sau la crearea unui fork. La fel pe toate dispozitivele.
settings-agent-model-description-near = Modelul și nivelul Effort pentru sesiunile { $agent } noi, pornite din ecran, dintr-un plugin sau cu gasho-daemon session launch. Dacă { $agent } de pe serverul de lucru nu are modelul, sesiunea pornește fără el. Dacă modelul nu are nivelul Effort, se folosește cel mai apropiat. În ambele cazuri, acest lucru apare pe ecran. Nu se folosește la redeschiderea unei sesiuni sau la crearea unui fork. La fel pe toate dispozitivele.

settings-model-own = Ca în setările { $agent } de pe serverul de lucru
settings-model-not-listed = Nu este în listă
settings-model-not-anywhere = Nu este în lista niciunui server de lucru
settings-model-not-on-pro = Indisponibil în planul Pro
settings-more-models = Alte modele
settings-no-fable-on-pro = Fable nu poate fi folosit pe un server de lucru cu planul Pro. Chiar dacă Fable este modelul implicit, sesiunile de acolo pornesc cu modelul implicit al Claude Code.
settings-no-models-yet = Deschideți o sesiune { $agent } și veți putea alege aici dintre modelele { $agent }.

settings-claude-effort-own = Pornește ca în setările Claude Code de pe serverul de lucru (effortLevel).
settings-agent-effort-own = Pornește ca în setările { $agent }.
settings-model-without-effort = { $model } nu are niveluri Effort.
settings-effort-none = Fără gândire
settings-effort-none-note = Răspunde fără să se gândească
settings-effort-minimal-note = Răspunde aproape fără să se gândească
settings-effort-ultra-note = Gândește cel mai mult și împarte singur lucrul

settings-default-model-gone = Modelul implicit „{ $model }” nu este în lista { $agent } pe niciun server de lucru. Sesiunile pornesc în schimb cu modelul implicit al agentului { $agent }.
settings-default-effort-without = { $model } nu are niveluri Effort. Sesiunile pornesc fără nivelul Effort implicit „{ $effort }”.
settings-default-effort-near = { $model } nu are nivelul Effort implicit „{ $effort }”. Sesiunile pornesc cu cel mai apropiat nivel disponibil.
settings-default-effort-not-on-model = Nivelul Effort implicit „{ $effort }” nu poate fi folosit cu { $model }. Sesiunile pornesc în schimb cu nivelul Effort implicit al agentului { $agent }.
settings-default-effort-not-on-any = Nivelul Effort implicit „{ $effort }” nu poate fi folosit cu niciun model { $agent }. Sesiunile pornesc în schimb cu nivelul Effort implicit al agentului { $agent }.

## サイドバー

settings-sidebar = Bara laterală
settings-sidebar-value-no-headings = Nicio secțiune de worktree-uri
settings-sidebar-value-headings = { $count ->
    [one] { $count } secțiune de worktree-uri
    [few] { $count } secțiuni de worktree-uri
   *[other] { $count } de secțiuni de worktree-uri
}
settings-sidebar-value-items = { $count ->
    [one] { $count } element · ascunse: { $hidden }
    [few] { $count } elemente · ascunse: { $hidden }
   *[other] { $count } de elemente · ascunse: { $hidden }
}
settings-sidebar-words = secțiuni de worktree-uri stări proprii elementele barei laterale reordonare alte instrumente ordinea inițială

settings-item-look = Afișarea elementelor barei laterale
settings-item-look-description = Cum apar elementele din partea de sus a barei laterale, de la Acasă la Setări. Această setare este doar pentru acest dispozitiv.
settings-item-look-names = Cu nume
settings-item-look-standard = (implicit)
settings-item-look-tiles = Doar pictograme
settings-item-look-not-saved = Nu s-a putut salva modul de afișare a elementelor barei laterale. { $error }
settings-item-look-words = afișarea elementelor barei laterale cu nume doar pictograme dale

settings-items = Elementele barei laterale
settings-items-description = Trageți sau folosiți ↑↓ pentru a reordona. Dezactivați un element adăugat de un plugin pentru a-l ascunde din bara laterală; îl puteți deschide în continuare din „Alte instrumente”, deasupra „Setări”. La fel pe toate dispozitivele.
settings-items-reset = Revino la ordinea inițială
settings-items-drag = Trageți pentru a reordona
settings-items-show = Afișează { $item } în bara laterală
settings-items-of-gasho = Face parte din Gasho
settings-items-of-plugin = Pluginul { $plugin }
settings-items-of-plugin-hidden = Pluginul { $plugin } · În „Alte instrumente”
settings-items-more = Alte instrumente
settings-items-more-holds = { $count ->
    [one] Conține { $count } element ascuns. Mereu deasupra „Setări”
    [few] Conține { $count } elemente ascunse. Mereu deasupra „Setări”
   *[other] Conține { $count } de elemente ascunse. Mereu deasupra „Setări”
}
settings-items-more-empty = Apare doar când există elemente ascunse
settings-items-last = Mereu ultimul

settings-headings = Secțiuni de worktree-uri
settings-headings-description = Secțiunile folosite când bara laterală grupează worktree-urile după „Stări proprii”. Pentru a vedea secțiunile în această ordine, deschideți meniul ▤ al listei de worktree-uri din bara laterală și grupați după „Stări proprii”. Trageți un worktree pe o secțiune pentru a-l pune în ea. Worktree-urile care nu sunt în nicio secțiune și cele din secțiunile șterse apar la sfârșit, în „Altele”. Secțiunile și worktree-urile din ele sunt aceleași pe toate dispozitivele.
settings-headings-count = { $count ->
    [one] { $count } secțiune
    [few] { $count } secțiuni
   *[other] { $count } de secțiuni
}
settings-headings-none = Nicio secțiune deocamdată. Toate worktree-urile apar în „Altele”.
settings-headings-add = Adaugă o secțiune
settings-headings-delete = Șterge
settings-headings-too-long = Numele unei secțiuni poate avea cel mult { $max } de caractere.
settings-move-up = Mută în sus
settings-move-down = Mută în jos

## プラグイン

settings-plugins = Pluginuri
settings-plugins-words = setările pluginurilor
settings-orchestration-words = orchestrator modele pentru fiecare rol candidați Effort adaugă un rol când se apropie o limită utilizare punctele forte ale modelelor revino la setările implicite

## バージョン

settings-versions = Versiuni
settings-versions-words = versiuni gasho-hub gasho-daemon gasho-gpui API de pluginuri copiază actualizare
settings-versions-hub = Serverul Gasho (gasho-hub)
settings-versions-build = Build-ul aplicației
settings-versions-plugin-api = API de pluginuri
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API de pluginuri { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Copiază versiunile
settings-versions-copied = Copiat
settings-versions-update = Actualizează la { $version }
settings-versions-newer = A apărut { $version }
settings-versions-open-updates = Deschide actualizările din ecranul Dispozitive

## ログ

settings-logs = Jurnale
settings-logs-words = log jurnal eroare avertisment export
settings-logs-source = Jurnalul afișat
settings-logs-level = Nivel
settings-logs-level-all = Toate nivelurile
settings-logs-level-info = Informații și mai grave
settings-logs-level-warn = Avertismente și mai grave
settings-logs-level-error = Doar erori
settings-logs-since = Prima zi
settings-logs-since-all = De la început
settings-logs-since-day = De la: { $day }
settings-logs-until = Ultima zi
settings-logs-until-all = Până la cele mai noi
settings-logs-until-day = Până la: { $day }
settings-logs-search = Filtrează după cuvinte
settings-logs-refresh = Reîncarcă
settings-logs-export = Exportă
settings-logs-offline = Jurnalul nu poate fi citit, pentru că nu există conexiune.
settings-logs-outdated = Pentru a citi jurnalul, actualizați: { $programs }
settings-logs-off = Jurnalul este dezactivat în setări.
settings-logs-unreadable = Nu s-a putut citi jurnalul.
settings-logs-no-answer = Nu a venit niciun răspuns.
settings-logs-none = Nicio linie nu se potrivește.
settings-logs-empty = Nu există încă jurnale.
settings-logs-end = Nu există jurnale mai vechi.
settings-logs-searched = Nicio linie nu se potrivește până aici.
settings-logs-search-on = Caută mai departe
settings-logs-skipped = Linii care nu au putut fi citite: { $count }
settings-logs-saved = Salvat: { $file }
settings-logs-not-saved = Nu s-a putut salva: { $error }

## モニタ

settings-monitor = Monitor
settings-monitor-words = hardware monitor CPU GPU memorie disc rețea încărcare utilizare
settings-monitor-every = Actualizat la fiecare 2 secunde
settings-monitor-outdated = Actualizați gasho-daemon și serverul Gasho pentru a vedea valorile.
settings-monitor-outdated-direct = Actualizați gasho-daemon pentru a vedea valorile.
settings-monitor-behind = Actualizarea este în pauză cât timp fereastra este în spatele alteia.
settings-monitor-stopped = Actualizarea s-a oprit.
settings-monitor-cores = { $count ->
    [one] { $count } nucleu
    [few] { $count } nuclee
   *[other] { $count } de nuclee
}
settings-monitor-load = Încărcare { $load }
settings-monitor-disk = Disc
settings-monitor-network = Rețea
settings-monitor-read = Citire { $speed }
settings-monitor-written = Scriere { $speed }
settings-monitor-received = Primit { $speed }
settings-monitor-sent = Trimis { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Maxim { $speed }
settings-monitor-graph = Ultimele 5 minute: { $values }
settings-monitor-range = de la { $low } la { $high }
settings-monitor-gpus-unreadable = Valorile GPU nu pot fi citite
settings-monitor-no-gpu = Niciun GPU
settings-monitor-gpu-driver = Utilizarea nu poate fi citită, deoarece nvidia-smi nu este disponibil
settings-monitor-gpu-permission = Utilizarea nu poate fi citită fără permisiune
settings-monitor-gpu-unsupported = Utilizarea acestui GPU nu poate fi citită
settings-monitor-unreadable = Nu se poate citi
settings-monitor-disk-space-unreadable = Spațiul folosit nu poate fi citit
settings-monitor-disk-speed-unreadable = Viteza de citire și scriere nu poate fi citită

## Errors

settings-file-missing = Fișierul de setări nu a fost găsit.
settings-not-saved = Nu s-a putut salva: { $error }
settings-refused = Serverul Gasho a refuzat cererea.
settings-no-answer = Nu a venit niciun răspuns.
