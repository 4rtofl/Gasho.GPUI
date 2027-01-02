# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Indstillinger
settings-none-found = Ingen matchende indstillinger.
settings-agents-heading = Standard for nye sessioner
settings-agents = Agenter

## 一般

settings-general = Generelt
settings-general-value-on = Send med Ctrl+Enter: Til
settings-general-value-off = Send med Ctrl+Enter: Fra
settings-general-words = send med Ctrl+Enter ny linje linjeskift Return

settings-ctrl-enter-send = Send med Ctrl+Enter
settings-ctrl-enter-send-description = Når det er slået til, starter Enter en ny linje i beskedfeltet, og Ctrl+Enter (⌘+Enter på macOS) sender. Når det er slået fra, sender Enter, og Shift+Enter starter en ny linje. Denne indstilling gælder kun for denne enhed.
settings-ctrl-enter-send-not-saved = Kunne ikke gemme, hvordan beskeder sendes. { $error }

## 表示

settings-display = Visning
settings-display-value = Samtaletekst { $size }px
settings-display-words = samtale tekststørrelse skriftstørrelse eksempel nulstil til standard

settings-theme = Tema
settings-theme-description = Farverne i hele appen. Indtil du vælger et tema, bruges farverne fra det temaplugin, du har aktiveret. Denne indstilling gælder kun for denne enhed.
settings-theme-gasho = Gasho (standard)
settings-theme-light = Lyst
settings-theme-not-saved = Kunne ikke gemme temaet. { $error }
settings-theme-plugin-note = Du kan vælge et tema i Indstillinger under “Visning”.
settings-theme-words = tema temaer farver farveskema

settings-island-header = Vis headeren som en Dynamic Island
settings-island-header-description = Headeren på sessionens side svæver over samtalen som en Dynamic Island. Den er normalt foldet sammen og åbner, når du peger på den. Denne indstilling gælder kun for denne enhed.
settings-island-header-not-saved = Kunne ikke gemme indstillingen for headeren. { $error }

settings-text-size = Tekststørrelse i samtaler
settings-text-size-description = Teksten i samtalen på sessionens side. Beskedfeltet ændres ikke. Denne indstilling gælder kun for denne enhed.
settings-text-size-description-plugins = Teksten i samtalen på sessionens side og den tekst, du læser på plugins’ sider. Beskedfeltet og knapperne ændres ikke. Denne indstilling gælder kun for denne enhed.
settings-text-size-standard = { " " }(standard)
settings-text-size-reset = Nulstil til standard
settings-text-size-smaller = Mindre
settings-text-size-larger = Større
settings-text-size-sample = Eksempel
settings-text-size-not-saved = Kunne ikke gemme tekststørrelsen. { $error }

settings-sample-request = Nogle gange kan man ikke trykke på loginknappen. Find ud af hvorfor, og ret det
settings-sample-cause = Årsagen var den betingelse, der deaktiverer knappen. En e-mailadresse med **mellemrum** før eller efter blev opfattet som ugyldig.
settings-sample-trimmed = Mellemrum før og efter adressen fjernes nu, før den tjekkes
settings-sample-tested = Tilføjede en test af `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Forklaring til “{ $title }”

## 通知

settings-notifications = Notifikationer
settings-notifications-on = { $count ->
    [one] Til · { $count } type
   *[other] Til · { $count } typer
}
settings-notifications-off = Fra
settings-notifications-words = klokke skrivebordsnotifikationer vis notifikationer på denne enhed notifikationer på Hjem færdig venter på dig klar til input fejl

settings-notify = Vis notifikationer på denne enhed
settings-notify-description = Mens Gasho kører, viser systemets notifikationer kun sessionens navn og typen af notifikation, aldrig, hvad der står i samtalen. Denne enhed får ingen notifikationer, mens Gasho er i forgrunden. Denne indstilling gælder kun for denne enhed.
settings-notify-choose = Slå dette til for at vælge, hvad du får notifikationer om.
settings-notify-not-saved = Kunne ikke gemme indstillingerne for notifikationer. { $error }
settings-notify-not-shown = Kunne ikke vise en notifikation på denne enhed: { $why }

settings-home-notify = Notifikationer på Hjem
settings-home-notify-description = De typer, der vises på listen på Hjem, i tallet ved siden af “Hjem” og på klokkerne i sidepanelet og på fanerne. Notifikationer af de typer, du slår fra, gemmes stadig. “Vis notifikationer på denne enhed” bestemmer, hvilke der når denne enhed. Ens på alle enheder.

settings-notify-done = Færdig
settings-notify-done-note = Når agenten er færdig med sit svar
settings-notify-permission = Venter på dig
settings-notify-permission-note = Når en anmodning om tilladelse, et spørgsmål eller en plan kræver dit svar
settings-notify-idle = Klar til input
settings-notify-idle-note = Når der ikke har været input et stykke tid efter et svar
settings-notify-error = Fejl
settings-notify-error-note = Når en session stopper med en fejl

## The agents' defaults

settings-agent-default = Standard for { $agent }
settings-no-effort = Ingen Effort
settings-claude-words = standardagent standardmodel standard-Effort Opus Fable Sonnet Haiku
settings-agent-words = standardagent model Effort
settings-qwen-words = standardagent model Effort ingen tænkning
settings-defaults-words = standardagent model Effort priser

settings-default-agent = Gør til standardagent
settings-default-agent-claude = “+” starter Claude Code. Dette slås fra, når du gør en anden agent til standard. Ens på alle enheder.
settings-default-agent-other = “+” starter { $agent }, men Claude Code på en arbejdsserver, der ikke kan bruge { $agent }. Slå dette fra for at vende tilbage til Claude Code. Ens på alle enheder.
settings-defaults-agent = Standardagent
settings-defaults-agent-description = Den agent, som “+” starter. En arbejdsserver, der ikke kan bruge den valgte agent, starter Claude Code. Ens på alle enheder.
settings-defaults-claude-description = Model og Effort til nye Claude Code-sessioner, uanset om de startes fra appen, et plugin eller gasho-daemon session launch. Hvis modellen ikke har det niveau, starter sessionen med det nærmeste, modellen har. Når en session er startet, kan du skifte begge dele for den i beskedfeltet. Bruges ikke, når du genåbner eller forker en session. Ens på alle enheder.
settings-defaults-pick-model = Vælg en model
settings-defaults-models = Modeller i { $agent }
settings-defaults-price = ${ $input } input · ${ $output } output
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Modellen til nye Claude Code-sessioner, uanset om de startes fra appen, et plugin eller gasho-daemon session launch. Når en session er startet, kan du skifte dens model i beskedfeltet. Bruges ikke, når du genåbner eller forker en session. Ens på alle enheder.
settings-claude-effort-description = Effort til nye Claude Code-sessioner. Hvis modellen ikke har det niveau, starter sessionen med det nærmeste, modellen har. Bruges ikke, når du genåbner eller forker en session. Ens på alle enheder.
settings-agent-model-description = Model og Effort til nye { $agent }-sessioner, uanset om de startes fra appen, et plugin eller gasho-daemon session launch. Hvis { $agent } på arbejdsserveren mangler en af dem, starter sessionen uden den, og det vises på siden. Bruges ikke, når du genåbner eller forker en session. Ens på alle enheder.
settings-agent-model-description-near = Model og Effort til nye { $agent }-sessioner, uanset om de startes fra appen, et plugin eller gasho-daemon session launch. Hvis { $agent } på arbejdsserveren ikke har modellen, starter sessionen uden den. Hvis modellen ikke har det Effort-niveau, bruges det nærmeste. I begge tilfælde vises det på siden. Bruges ikke, når du genåbner eller forker en session. Ens på alle enheder.

settings-model-own = Som indstillet i { $agent } på arbejdsserveren
settings-model-not-listed = Ikke på listen
settings-model-not-anywhere = Ikke på listen på nogen arbejdsserver
settings-model-not-on-pro = Ikke tilgængelig med Pro-abonnementet
settings-more-models = Andre modeller
settings-no-fable-on-pro = Fable kan ikke bruges på en arbejdsserver med Pro-abonnementet. Selvom Fable er standardmodellen, starter sessioner der med Claude Codes egen standardmodel.
settings-no-models-yet = Åbn en { $agent }-session, så kan du vælge blandt modellerne fra { $agent } her.

settings-claude-effort-own = Starter som indstillet i Claude Code på arbejdsserveren (effortLevel).
settings-agent-effort-own = Starter som indstillet i { $agent }.
settings-model-without-effort = { $model } har ingen Effort-niveauer.
settings-effort-none = Ingen tænkning
settings-effort-none-note = Svarer uden at tænke
settings-effort-minimal-note = Svarer næsten uden at tænke
settings-effort-ultra-note = Tænker længst og deler selv arbejdet op

settings-default-model-gone = Standardmodellen “{ $model }” er ikke på listen for { $agent } på nogen arbejdsserver. Sessioner starter i stedet med den model, der er standard i { $agent }.
settings-default-effort-without = { $model } har ingen Effort-niveauer. Sessioner starter uden standardniveauet “{ $effort }”.
settings-default-effort-near = { $model } har ikke standardniveauet “{ $effort }” for Effort. Sessioner starter med det nærmeste, den har.
settings-default-effort-not-on-model = Standardniveauet “{ $effort }” for Effort kan ikke bruges med { $model }. Sessioner starter i stedet med det niveau, der er standard i { $agent }.
settings-default-effort-not-on-any = Standardniveauet “{ $effort }” for Effort kan ikke bruges med nogen af modellerne fra { $agent }. Sessioner starter i stedet med det niveau, der er standard i { $agent }.

## サイドバー

settings-sidebar = Sidepanel
settings-sidebar-value-no-headings = Ingen worktree-overskrifter
settings-sidebar-value-headings = { $count ->
    [one] { $count } worktree-overskrift
   *[other] { $count } worktree-overskrifter
}
settings-sidebar-value-items = { $count ->
    [one] { $count } element · { $hidden } skjult
   *[other] { $count } elementer · { $hidden } skjult
}
settings-sidebar-words = worktree-overskrifter dine egne statusser elementer i sidepanelet rækkefølge flere værktøjer gendan oprindelig rækkefølge

settings-item-look = Visning af elementer i sidepanelet
settings-item-look-description = Sådan vises elementerne øverst i sidepanelet, fra “Hjem” til “Indstillinger”. Denne indstilling gælder kun for denne enhed.
settings-item-look-names = Med navne
settings-item-look-standard = (standard)
settings-item-look-tiles = Kun ikoner
settings-item-look-not-saved = Kunne ikke gemme visningen af elementer i sidepanelet. { $error }
settings-item-look-words = visning af elementer i sidepanelet med navne kun ikoner fliser

settings-items = Elementer i sidepanelet
settings-items-description = Træk, eller brug ↑↓ for at ændre rækkefølgen. Slå et element fra, som et plugin har tilføjet, for at skjule det i sidepanelet; du kan stadig åbne det fra “Flere værktøjer” over “Indstillinger”. Ens på alle enheder.
settings-items-reset = Gendan oprindelig rækkefølge
settings-items-drag = Træk for at ændre rækkefølgen
settings-items-show = Vis { $item } i sidepanelet
settings-items-of-gasho = En del af Gasho
settings-items-of-plugin = Plugin: { $plugin }
settings-items-of-plugin-hidden = Plugin: { $plugin } · I “Flere værktøjer”
settings-items-more = Flere værktøjer
settings-items-more-holds = { $count ->
    [one] Indeholder { $count } skjult element. Altid over “Indstillinger”
   *[other] Indeholder { $count } skjulte elementer. Altid over “Indstillinger”
}
settings-items-more-empty = Vises kun, når elementer er skjult
settings-items-last = Altid sidst

settings-headings = Worktree-overskrifter
settings-headings-description = De overskrifter, der bruges, når sidepanelet grupperer worktrees efter “Dine egne statusser”. For at se overskrifterne i denne rækkefølge skal du åbne menuen ▤ på sidepanelets liste over worktrees og gruppere efter “Dine egne statusser”. Træk et worktree hen på en overskrift for at lægge det der. Worktrees, du ikke har lagt under en overskrift, og dem, hvis overskrift er slettet, vises under “Andre” til sidst. Overskrifterne og de worktrees, der er under dem, er ens på alle enheder.
settings-headings-count = { $count ->
    [one] { $count } overskrift
   *[other] { $count } overskrifter
}
settings-headings-none = Ingen overskrifter endnu. Alle worktrees vises under “Andre”.
settings-headings-add = Tilføj overskrift
settings-headings-delete = Slet
settings-headings-too-long = En overskrifts navn må højst være på { $max } tegn.
settings-move-up = Flyt op
settings-move-down = Flyt ned

## プラグイン

settings-plugins = Plugins
settings-plugins-words = pluginindstillinger
settings-orchestration-words = orkestrator modeller til hver rolle kandidater Effort tilføj rolle grænse næsten nået forbrug grænser modellernes styrker nulstil til standard

## バージョン

settings-versions = Versioner
settings-versions-words = versioner gasho-hub gasho-daemon gasho-gpui plugin-API kopiér opdater
settings-versions-hub = Gasho-server (gasho-hub)
settings-versions-build = App-build
settings-versions-plugin-api = Plugin-API
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = Plugin-API { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Kopiér versioner
settings-versions-copied = Kopieret
settings-versions-update = Opdater til { $version }
settings-versions-newer = { $version } er udkommet
settings-versions-open-updates = Åbn opdateringerne under Enheder

## ログ

settings-logs = Logge
settings-logs-words = log kørsel fejl advarsel eksport
settings-logs-source = Log, der vises
settings-logs-level = Niveau
settings-logs-level-all = Alle niveauer
settings-logs-level-info = Info og højere
settings-logs-level-warn = Advarsler og højere
settings-logs-level-error = Kun fejl
settings-logs-since = Første dag
settings-logs-since-all = Fra begyndelsen
settings-logs-since-day = Fra: { $day }
settings-logs-until = Sidste dag
settings-logs-until-all = Til det nyeste
settings-logs-until-day = Til: { $day }
settings-logs-search = Filtrer efter ord
settings-logs-refresh = Genindlæs
settings-logs-export = Eksportér
settings-logs-offline = Loggen kan ikke læses, fordi der ikke er forbindelse.
settings-logs-outdated = Opdater for at læse loggen: { $programs }
settings-logs-off = Loggen er slået fra i indstillingerne.
settings-logs-unreadable = Loggen kunne ikke læses.
settings-logs-no-answer = Der kom intet svar.
settings-logs-none = Ingen linjer matcher.
settings-logs-empty = Ingen logge endnu.
settings-logs-end = Ingen ældre logge.
settings-logs-searched = Ingen linjer matcher indtil videre.
settings-logs-search-on = Søg videre
settings-logs-skipped = Linjer, der ikke kunne læses: { $count }
settings-logs-saved = Gemt: { $file }
settings-logs-not-saved = Kunne ikke gemme: { $error }

## モニタ

settings-monitor = Overvågning
settings-monitor-words = hardware overvågning monitor CPU GPU hukommelse disk netværk belastning forbrug
settings-monitor-every = Opdateres hvert 2. sekund
settings-monitor-outdated = Opdater gasho-daemon og Gasho-serveren for at se dette.
settings-monitor-outdated-direct = Opdater gasho-daemon for at se dette.
settings-monitor-behind = Opdateringen er sat på pause, mens vinduet er bag et andet.
settings-monitor-stopped = Opdateringen er stoppet.
settings-monitor-cores = { $count ->
    [one] { $count } kerne
   *[other] { $count } kerner
}
settings-monitor-load = Belastning { $load }
settings-monitor-disk = Disk
settings-monitor-network = Netværk
settings-monitor-read = Læsning { $speed }
settings-monitor-written = Skrivning { $speed }
settings-monitor-received = Modtaget { $speed }
settings-monitor-sent = Sendt { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Højeste { $speed }
settings-monitor-graph = De seneste 5 minutter: { $values }
settings-monitor-range = { $low } til { $high }
settings-monitor-gpus-unreadable = GPU’ens værdier kan ikke læses
settings-monitor-no-gpu = Ingen GPU
settings-monitor-gpu-driver = Forbruget kan ikke læses, fordi nvidia-smi ikke er tilgængelig
settings-monitor-gpu-permission = Forbruget kan ikke læses uden tilladelse
settings-monitor-gpu-unsupported = Denne GPU’s forbrug kan ikke læses
settings-monitor-unreadable = Kan ikke læses
settings-monitor-disk-space-unreadable = Den brugte plads kan ikke læses
settings-monitor-disk-speed-unreadable = Læse- og skrivehastigheden kan ikke læses

## Errors

settings-file-missing = Indstillingsfilen blev ikke fundet.
settings-not-saved = Kunne ikke gemme: { $error }
settings-refused = Gasho-serveren afviste det.
settings-no-answer = Der kom intet svar.
