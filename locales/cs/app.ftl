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
app-notification-open = Otevřít

## Before the connection (src/ui/auth.rs)

app-connecting = Připojuje se k serveru gasho-hub…
app-connect-failed = Nelze se připojit k serveru gasho-hub
app-connect-failed-note = Zkontrolujte URL serveru a připojte se znovu.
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

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Domů
app-worktree-not-listed = Tento worktree není v bočním panelu.
app-worktree-empty = V tomto worktree nejsou žádné relace. Novou spustíte tlačítkem + vpravo od karet, minulou konverzaci znovu otevřete z historie vlevo.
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

app-new-name = Nový název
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
app-no-server-launches = Relaci nemůže spustit žádný pracovní server.
app-folder-missing = Zadejte složku.
app-launched = Spuštěno
app-launched-warning = Spuštěno ({ $warning })
app-launch-failed = Spuštění se nezdařilo
app-launch-failed-why = Spuštění se nezdařilo: { $error }
app-not-launched = Spuštění se nezdařilo.
app-not-launched-in = Nová relace ve worktree „{ $worktree }“: { $why }
app-unknown-reason = neznámý důvod
app-register-folder-in-panel = Tuto složku můžete přidat tlačítkem „Přidat repozitář“ v bočním panelu.
app-register-folder-in-menu = Tuto složku můžete přidat příkazem „Přidat nebo odebrat repozitáře…“ v nabídce filtru.

## The open session (src/ui/mod.rs)

app-result-lost = Spojení se přerušilo dřív, než přišel výsledek. Pokud se nic neodeslalo, odešlete to znovu.
app-refused = gasho-hub požadavek nepřijal: { $error }
app-send-failed = Odeslání se nezdařilo
app-send-failed-why = Odeslání se nezdařilo: { $error }
app-not-sent = Odeslání se nezdařilo.
app-sent-unknown = Spojení se serverem Gasho se přerušilo, takže prompt možná nebyl odeslán. Prompt, který dorazí, když Claude pracuje, se v konverzaci objeví až po dokončení práce. Pokud se neobjeví, vraťte ho do pole pro zprávu a odešlete znovu.
app-sent-unknown-unread = Spojení se serverem Gasho se přerušilo, takže prompt možná nebyl odeslán. Prompt, který dorazí, když Claude pracuje, se v konverzaci objeví až po dokončení práce. Posunutím nahoru načtete, co v konverzaci během odpojení přibylo. Pokud prompt není ani tam, vraťte ho do pole pro zprávu a odešlete znovu.
app-hub-connection-lost = Spojení se serverem gasho-hub se přerušilo.
app-resume-unknown = Spojení se přerušilo, takže se relace možná neobnovila.
app-stopped = Přerušeno
app-stop-failed = Přerušení se nezdařilo
app-task-not-stopped = Zastavení se nezdařilo.
app-task-stop-failed = Zastavení se nezdařilo
app-not-answered = Odpověď se nepodařilo odeslat.
app-cancel-failed = Zrušení se nezdařilo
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
app-history-read-failed = Nepodařilo se načíst historii. { $error }
app-history-resume-failed = Obnovení se nezdařilo. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Odhlášení se nezdařilo: { $error }
app-not-marked-read = Nepodařilo se označit jako přečtené: { $error }
app-worktree-not-moved = Nepodařilo se přesunout „{ $worktree }“ ({ $reason }).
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

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Registrace tohoto zařízení už neplatí. Zaregistrujte ho znovu.
app-hub-too-old = Tento gasho-hub je příliš starý. Jeho protokol je { $protocol }, tato aplikace podporuje { $from }–{ $to }.
app-hub-too-new = Tato aplikace GPUI je příliš stará. Protokol gasho-hub je { $protocol }, tato aplikace podporuje { $from }–{ $to }.
app-hub-url = URL musí začínat http:// nebo https://: { $url }
app-hub-not-there = { $url } neodpovídá jako gasho-hub ({ $why }). { $then }
app-hub-not-where-told = { $hub }, kam odkazuje { $url }, neodpovídá jako gasho-hub ({ $why })
app-hub-no-answer = Nelze se připojit: { $error }
app-hub-unreachable = Nelze se připojit k serveru gasho-hub: { $error }
app-hub-status = { $what } vrací { $status }
app-hub-status-why = gasho-hub vrací { $status }: { $why }
app-hub-odd-answer = Odpověď z { $path } nemá podobu odpovědi gasho-hub
app-hub-not-ok = { $path } vrací ok: false
app-hub-path-unread = Nelze přečíst { $path }: { $error }
app-hub-not-json = Odpověď z { $path } není JSON s { "{" }"hub"{ "}" }
app-hub-not-url = Hodnota hub v { $path } není URL: { $value }
app-hub-no-cookie = V odpovědi gasho-hub chybí cookie gasho_device
app-hub-answer-unread = Nelze přečíst odpověď: { $error }
app-hub-file-unread = Soubor se nepodařilo přečíst ({ $status })
app-hub-file-unread-why = Soubor se nepodařilo přečíst ({ $status }): { $why }
app-hub-file-cut = Nepodařilo se přečíst celý soubor: { $error }
app-hub-file-too-large = Soubor je příliš velký (limit: { $limit } MiB)
app-hub-image-failed = Obrázek se nepodařilo přečíst: { $error }
app-hub-image-unread = Obrázek se nepodařilo přečíst ({ $status })
app-hub-download-failed = Soubor se nepodařilo stáhnout ({ $status })
app-hub-download-failed-why = Soubor se nepodařilo stáhnout ({ $status }): { $why }
app-hub-save-cut = Nepodařilo se uložit celý soubor: { $error }
app-hub-save-not-placed = Soubor se nepodařilo umístit tam, kam se měl uložit: { $error }
app-hub-no-temporary = Nepodařilo se vytvořit dočasný soubor
app-hub-no-temporary-why = Nepodařilo se vytvořit dočasný soubor: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Nelze se připojit k { $url }: { $error }
app-ws-cookie = Uložený token nelze vložit do cookie
app-ws-no-wait = Nelze připravit čekání na WebSocket: { $error }
app-ws-no-thread = Nelze spustit vlákno pro WebSocket: { $error }
app-ws-over = Spojení se serverem gasho-hub je uzavřené
app-ws-handshake = Vypršel časový limit pro handshake
app-ws-ping = gasho-hub neodpovídá na ping
app-ws-closed = gasho-hub uzavřel spojení
app-ws-closed-code = gasho-hub uzavřel spojení ({ $code })
app-ws-closed-why = gasho-hub uzavřel spojení ({ $code }: { $reason })
app-ws-kind = Na tento druh spojení nelze čekat
app-ws-address = Nelze najít adresu pro { $host }
