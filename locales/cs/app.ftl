# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = Relace { $session } dokončila odpověď
app-notification-error = Relace { $session } se zastavila kvůli chybě
app-notification-question = Relace { $session } má na vás otázku
app-notification-plan = Relace { $session } čeká, až schválíte plán
app-notification-permission = Relace { $session } čeká na vaše povolení
app-notification-idle = Relace { $session } je připravená na další prompt
app-notice-done = Odpověď je hotová
app-notice-permission = Čeká na vás
app-notice-idle = Připraveno na prompt
app-notice-error = Zastaveno kvůli chybě
app-notification-open = Otevřít

## Before the connection (src/ui/auth.rs)

app-connecting = Připojuje se k serveru Gasho…
app-connect-failed = Nelze se připojit k serveru Gasho
app-connect-failed-note = Připojení se automaticky zkouší znovu. Pokud jste změnili URL, stiskněte „Znovu připojit“.
app-server-url = URL serveru
app-reconnect = Znovu připojit
app-register-again = Znovu zaregistrovat
app-register-title = Registrace tohoto zařízení
app-register-note = Abyste mohli používat Gasho, zaregistrujte toto zařízení pomocí registračního kódu.
app-registration-code = Registrační kód
app-device-name = Název tohoto zařízení
app-code-how = Registrační kód získáte jedním z těchto způsobů. Platí 10 minut a lze ho použít jen jednou.
app-code-by-command = Na serveru Gasho spusťte { $command }
app-code-by-device = Na zaregistrovaném zařízení otevřete v Gasho obrazovku Zařízení
app-connects-to = Server: { $url }
app-change-server = Změnit

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Server Gasho (gasho-hub) je starší než tato aplikace, takže některé věci nebudou fungovat správně. Aktualizujte server Gasho na obrazovce Zařízení.
app-outdated = Aplikace GPUI (gasho-gpui) je starší než server Gasho, takže některé věci nebudou fungovat správně. Aktualizujte aplikaci GPUI.
app-open-devices = Otevřít Zařízení
app-open-releases = Otevřít vydání aplikace GPUI
app-list-unread-newer = Nový seznam ze serveru Gasho (gasho-hub) se nepodařilo přečíst. Zobrazuje se předchozí seznam, takže je zčásti zastaralý.
app-list-unread-first = Seznam ze serveru Gasho (gasho-hub) se nepodařilo přečíst, takže pracovní servery a relace nelze zobrazit.
app-list-unread-update = { $told } Aktualizujte aplikaci GPUI i server Gasho na nejnovější verze.
app-list-unread = Seznam se nepodařilo přečíst.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = K dispozici je verze { $version }. Aktualizujte aplikaci stejným způsobem, jakým jste ji nainstalovali.
app-update-by-package = K dispozici je verze { $version }. Aktualizujte aplikaci tímto příkazem.
app-update-move-app = K dispozici je verze { $version }. Chcete-li aktualizovat odsud, přesuňte { $app }.app do složky Aplikace a aplikaci znovu otevřete.
app-update-downloading = Stahuje se verze { $version } ({ $percent } %)
app-update-checking = Ověřuje se verze { $version }…
app-update-ready = Verze { $version } je připravená. Když aplikaci znovu otevřete, neodeslaný text se ztratí.
app-update-ready-unsaved = Verze { $version } je připravená. Když aplikaci znovu otevřete, neodeslaný text a neuložené změny v souborech se ztratí.
app-update-leave = Znovu otevřít
app-update-leaving = Aplikace se znovu otevírá ve verzi { $version }…
app-update-failed = Aktualizace na verzi { $version } se nezdařila. { $why }.
app-update-again = Zkusit znovu
app-update-open-release = Otevřít vydání
app-update-did-not-start = Verze { $version } se nespustila, takže se aplikace vrátila na verzi { $this }.
app-update-not-put = Aplikaci se nepodařilo nahradit verzí { $version }, takže se znovu otevřela ve verzi { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Domů
app-worktree-not-listed = Tento worktree není v bočním panelu.
app-worktree-empty = V tomto worktree nejsou žádné relace. Novou spustíte tlačítkem + vpravo od karet, minulou konverzaci znovu otevřete z historie vlevo.
app-worktree-empty-without-tabs = V tomto worktree nejsou žádné relace. Spusťte novou, nebo znovu otevřete minulou konverzaci z historie vlevo v řádku nahoře.
app-worktree-of-registered = Je to worktree repozitáře, který jste přidali, takže zůstane v bočním panelu, dokud ho Git uvádí v seznamu.
app-worktree-of-registered-named = Je to worktree repozitáře, který jste přidali ({ $repo }), takže zůstane v bočním panelu, dokud ho Git uvádí v seznamu.
app-worktree-forget = Odebrat z bočního panelu
app-session-starting = Relace se spouští. Za chvíli se zobrazí.
app-session-not-gasho = Tato relace se nezobrazuje, protože nebyla spuštěna z Gasho.
app-session-missing = Tuto relaci nelze najít. Buď skončila, nebo gasho-daemon na tomto pracovním serveru není připojený.
app-session-missing-on = Tuto relaci nelze najít. Buď skončila, nebo gasho-daemon na pracovním serveru { $server } není připojený.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Hledat worktree, relace a akce
app-palette-none = Výrazu „{ $query }“ nic neodpovídá
app-palette-move = Procházet
app-palette-run = Spustit
app-palette-toggle = Otevřít nebo zavřít
app-palette-actions = Akce
app-palette-pages = Stránky
app-palette-worktrees = Worktree
app-palette-sessions = Relace
app-palette-open-sidebar = Otevřít boční panel
app-palette-fold-sidebar = Sbalit boční panel
app-palette-next = Přejít na další worktree
app-palette-no-next = Toto je poslední worktree v bočním panelu.
app-palette-previous = Přejít na předchozí worktree
app-palette-no-previous = Toto je první worktree v bočním panelu.
app-palette-next-session = Přejít na další relaci
app-palette-no-next-session = Toto je poslední relace v bočním panelu.
app-palette-previous-session = Přejít na předchozí relaci
app-palette-no-previous-session = Toto je první relace v bočním panelu.
app-palette-delete-session = Smazat otevřenou relaci…
app-palette-no-session = K dispozici, když je otevřená relace.
app-palette-new-session = Nová relace…
app-palette-repos = Přidat nebo odebrat repozitáře…
app-palette-clone = Klonovat repozitář…
app-palette-settings = Nastavení
app-palette-accounts = Účty
app-palette-branch = Větev { $branch }
app-palette-folder = Složka { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = Název nové sekce
app-heading-name = Název sekce
app-filter-conversations = Filtrovat podle promptu nebo prvního řádku
app-search-settings = Hledat v nastavení
app-login-code = Kód
app-api-name = Příklad: Firemní inferenční server
app-reaction-name = Příklad: epic-review
app-folder-name = Příklad: my-workspace
app-clone-repo = owner/name nebo URL na GitHubu
app-clone-folder = Když nevyplníte, použije se název repozitáře
app-other-answer = Jiné (odpovědět vlastními slovy)
app-plan-feedback = Napište, co změnit, a Claude plán přepracuje
app-screen-feedback = Sdělte agentovi { $agent } důvod nebo co má udělat místo toho (nepovinné)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Chcete-li ho používat, nastavte model a klíč API v ~/.qwen/ na pracovním serveru { $server }.
app-agent-needs-login = Chcete-li ho používat, spusťte { $command } na pracovním serveru { $server }.
app-agent-not-checked = Nelze ověřit stav agenta { $agent } na pracovním serveru { $server }.
app-launch-tip = { $action }: { $agent } (agenta vyberete kliknutím pravým tlačítkem nebo dlouhým stisknutím)
app-folder-missing = Zadejte složku.
app-launched = Spuštěno
app-launched-warning = Spuštěno ({ $warning })
app-not-launched = Spuštění se nezdařilo.
app-not-launched-in = Nová relace ve worktree „{ $worktree }“: { $why }
app-unknown-reason = neznámý důvod
app-register-folder-in-panel = Tuto složku můžete přidat tlačítkem „Přidat repozitář“ v bočním panelu.
app-register-folder-in-menu = Tuto složku můžete přidat příkazem „Přidat nebo odebrat repozitáře…“ v nabídce filtru.

## The open session (src/ui/mod.rs)

app-send-failed = Odeslání se nezdařilo
app-not-sent = Odeslání se nezdařilo.
app-task-not-stopped = Zastavení se nezdařilo.
app-not-answered = Odpověď se nepodařilo odeslat.
app-cancel-failed = Zrušení se nezdařilo.
app-background-not-kept = Nepodařilo se uložit, jestli je seznam úloh na pozadí rozbalený. { $error }
app-skills-outdated = gasho-daemon na tomto pracovním serveru je na navrhování dovedností příliš starý. Aktualizujte gasho-daemon.
app-skills-failed = Nepodařilo se načíst dovednosti: { $error }
app-skills-not-loaded = neznámý důvod
app-skills-loading = Načítají se dovednosti…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = V této relaci nelze přikládat soubory.
app-attach-remove = V této relaci nelze přikládat soubory. Odeberte přílohy.
app-attach-pick = Vyberte soubory k přiložení
app-attach-pick-failed = Nepodařilo se otevřít výběr souborů: { $error }
app-save-where-failed = Nepodařilo se otevřít dialog pro uložení: { $error }
app-file-saved = Uloženo: { $path }
app-file-not-saved = Uložení se nezdařilo: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Nepodařilo se načíst minulé konverzace.
app-history-not-reopened = Konverzaci se nepodařilo znovu otevřít.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Odhlášení se nezdařilo: { $error }
app-worktree-not-moved = Nepodařilo se přesunout { $worktrees } ({ $reason }).
app-worktree-not-moved-first = „{ $worktree }“
app-worktree-not-moved-next = { $worktrees }, „{ $worktree }“
app-sidebar-not-kept = Nepodařilo se uložit stav bočního panelu. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = K dispozici
app-agent-logged-out = Nepřihlášeno
app-agent-unknown = Stav se nepodařilo ověřit
app-agy-missing = agy nelze najít (přidejte ho do PATH nebo na něj nasměrujte GASHO_AGY_BIN)
app-agy-hub-outdated = Chcete-li ho používat, aktualizujte server Gasho na verzi { $version } nebo novější

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Otevřeno
app-ref-draft = Koncept
app-ref-done = Hotovo
app-ref-not-planned = Neplánováno
app-ref-merged = Sloučeno
app-ref-closed = Uzavřeno
app-ref-issue-opened = · vytvořeno { $date }
app-ref-pr-opened = · otevřeno { $date }
app-ref-pr-merged = · uzavřeno { $date }
app-ref-files = { $count ->
    [one] { $count } soubor
    [few] { $count } soubory
   *[other] { $count } souborů
}
app-ref-no-changes = Beze změn
app-ref-sub-issues = Sub-issues { $done }/{ $total }
app-ref-no-sub-issues = Bez sub-issues
app-ref-comments = { $count ->
    [one] { $count } komentář
    [few] { $count } komentáře
   *[other] { $count } komentářů
}
app-ref-closed-on = Uzavřeno { $date }
app-ref-missing = #{ $number } nelze najít
app-ref-failed = Z GitHubu se nepodařilo načíst
app-ref-gh-logged-out = Nástroj gh na tomto počítači není přihlášený. Aby se obsah zobrazil, spusťte v terminálu gh auth login.
app-ref-rate-limit = Byl dosažen limit API. Zkuste to za chvíli znovu.
app-ref-gh-missing = Na tomto počítači není nainstalovaný nástroj gh.

## Small parts

app-resize-tip = Tažením změníte šířku (dvojklikem ji obnovíte)
app-undo = Vrátit zpět
app-badge = { $count ->
    [one] { $count } relace čeká na vás
    [few] { $count } relace čekají na vás
   *[other] { $count } relací čeká na vás
}
app-desktop-comment = Nativní aplikace { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Nelze určit umístění souboru nastavení (nastavte { $variable })
app-config-failed = Soubor nastavení nelze číst nebo zapisovat: { $error }
app-settings-not-kept = Nastavení se nepodařilo uložit. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Toto zařízení není zaregistrované.
app-hub-shuts-out = Server Gasho nepovoluje připojení ze sítě tohoto zařízení. Zkontrolujte nastavení serveru (GASHO_ALLOW_NETS) nebo použijte URL začínající https://.
app-hub-too-old = Tento gasho-hub je příliš starý. Jeho protokol je { $protocol }, tato aplikace podporuje { $from }–{ $to }.
app-hub-too-new = Tato aplikace GPUI je příliš stará. Protokol gasho-hub je { $protocol }, tato aplikace podporuje { $from }–{ $to }.
app-hub-url = URL musí začínat http:// nebo https://: { $url }
app-hub-not-there = { $url } neodpovídá jako server Gasho ({ $why }). { $then }
app-hub-not-where-told = { $hub }, kam odkazuje { $url }, neodpovídá jako server Gasho ({ $why })
app-hub-unreachable = Nelze se připojit k serveru Gasho.
app-hub-status = { $path } vrací { $status }
app-hub-status-alone = Server Gasho vrací { $status }
app-hub-status-why = Server Gasho vrací { $status }: { $why }
app-hub-odd-answer = Odpověď z { $path } nemá podobu odpovědi serveru Gasho
app-hub-not-ok = { $path } vrací ok: false
app-hub-not-json = Odpověď z { $path } není JSON s { "{" }"hub"{ "}" }
app-hub-not-url = Hodnota hub v { $path } není URL: { $value }
app-hub-redirect-not-followed = Tato aplikace se sama nepřepne na adresu, na kterou přesměrovává { $path }. Pokud jste server přesunuli, zaregistrujte toto zařízení znovu s novou URL.
app-hub-not-followed = Tato aplikace se sama nepřepne na { $hub }, kam odkazuje { $path }. Pokud jste server přesunuli, zaregistrujte toto zařízení znovu s novou URL.
app-hub-no-cookie = V odpovědi serveru Gasho chybí cookie gasho_device
app-hub-refused-too-often = Příliš mnoho pokusů. Počkejte několik minut a zadejte kód znovu.
app-hub-refused-code = Kód je nesprávný, už použitý, nebo mu vypršela platnost.
app-hub-refused = Chyba ({ $status }): { $why }
app-hub-answer-unread = Nelze přečíst odpověď: { $error }
app-hub-file-unread = Soubor se nepodařilo přečíst ({ $status })
app-hub-file-unread-why = Soubor se nepodařilo přečíst ({ $status }): { $why }
app-hub-file-cut = Nepodařilo se přečíst celý soubor: { $error }
app-hub-file-cut-or-changed = Spojení se přerušilo, nebo se soubor během čtení změnil
app-hub-file-size-unknown = Nepodařilo se zjistit velikost souboru
app-hub-file-refused = Pracovní server nemohl tento soubor přečíst (403)
app-hub-file-gone = Soubor neexistuje (byl smazán nebo přesunut)
app-hub-file-offline = Soubor se nepodařilo přečíst, protože pracovní server je offline (503)
app-hub-file-no-answer = Pracovní server neodpověděl (504)
app-hub-file-too-large = Soubor je příliš velký (limit: { $limit } MiB)
app-hub-image-failed = Obrázek se nepodařilo přečíst: { $error }
app-hub-image-unread = Obrázek se nepodařilo přečíst ({ $status })
app-hub-download-failed = Soubor se nepodařilo stáhnout ({ $status })
app-hub-download-failed-why = Soubor se nepodařilo stáhnout ({ $status }): { $why }
app-hub-save-cut = Nepodařilo se uložit celý soubor: { $error }
app-hub-save-not-placed = Soubor se nepodařilo umístit tam, kam se měl uložit: { $error }
app-hub-no-temporary = Nepodařilo se vytvořit dočasný soubor
app-hub-no-temporary-why = Nepodařilo se vytvořit dočasný soubor: { $error }
app-hub-no-connection = Nelze se připojit k serveru gasho-hub: { $error }
app-hub-component-refused = Komponentu se nepodařilo stáhnout ({ $status })
app-hub-component-refused-why = Komponentu se nepodařilo stáhnout ({ $status }): { $why }
app-hub-component-failed = Komponentu se nepodařilo stáhnout: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = Probíhá jiná aktualizace. Počkejte, až skončí.
app-update-unreachable = Nelze se připojit k webu pro stahování: { $error }
app-update-status = Web pro stahování vrací { $status }
app-update-answer-unread = Odpověď webu pro stahování nelze přečíst: { $error }
app-update-cut = Stahování se přerušilo: { $error }
app-update-no-folder = Nelze vytvořit složku pro aktualizaci: { $error }
app-update-no-lock = Nelze získat zámek pro aktualizaci: { $error }
app-update-not-written = Stažená data nelze uložit: { $error }
app-update-wrong-size = Soubor { $file } má { $came } B, ale podle webu pro stahování má mít { $told } B
app-update-wrong-sha256 = SHA-256 souboru { $file } se neshoduje s hodnotou, kterou uvádí web pro stahování
app-update-not-unpacked = Soubor { $file } nelze rozbalit: { $error }
app-update-bad-path = Archiv obsahuje odkaz nebo cestu, která vede mimo archiv: { $path }
app-update-without-app = Soubor { $file } tuto aplikaci neobsahuje
app-update-no-program = V archivu není žádný spustitelný program
app-update-not-run = Novou verzi nelze spustit: { $error }
app-update-run-failed = Novou verzi nelze spustit ({ $status })
app-update-says-nothing = Nová verze neuvádí, o kterou aplikaci jde
app-update-says-unread = Odpověď nové verze nelze přečíst
app-update-other-app = Archiv obsahuje { $found }, ne { $told }
app-update-not-started = Nelze spustit proces aktualizace: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Nelze se připojit k { $url }: { $error }
app-ws-cookie = Uložený token nelze vložit do cookie
app-ws-no-wait = Nelze připravit čekání na WebSocket: { $error }
app-ws-no-thread = Nelze spustit vlákno pro WebSocket: { $error }
app-ws-handshake = Vypršel časový limit pro handshake
app-ws-ping = gasho-hub neodpovídá na ping
app-ws-closed = gasho-hub uzavřel spojení
app-ws-closed-code = gasho-hub uzavřel spojení ({ $code })
app-ws-closed-why = gasho-hub uzavřel spojení ({ $code }: { $reason })
app-ws-cut = Spojení se serverem gasho-hub se přerušilo
app-ws-kind = Na tento druh spojení nelze čekat
app-ws-address = Nelze najít adresu pro { $host }
app-ws-full = Nepodařilo se odeslat, protože gasho-hub nepřijímá zprávy
app-ws-too-large = Zprávu se nepodařilo odeslat, protože je příliš velká

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = Na stránce chybí gashoHost
app-page-version = Verze gashoHost se neshodují (stránka: { $page }, tato aplikace: { $app })
app-page-stopped = Aplikace přestala fungovat: { $error }
app-page-no-reason = Stránka neuvedla důvod
app-page-no-answer = Stránka neodpověděla
app-direct-registers-both = Zaregistruje se i gasho-daemon na tomto počítači a sekce i nastavení zůstanou zachovány.
app-direct-back = Používat bez registrace
app-direct-moved = gasho-daemon na tomto počítači byl zaregistrován k serveru Gasho. Chcete-li pokračovat tam, kde jste přestali, zaregistrujte i toto zařízení.
app-direct-not-registered = Nepodařilo se zaregistrovat gasho-daemon na tomto počítači: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Aplikace pro Android neposkytla host
