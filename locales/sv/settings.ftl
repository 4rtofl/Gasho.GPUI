# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Inställningar
settings-none-found = Inga matchande inställningar.
settings-agents-heading = Standard för nya sessioner
settings-agents = Agenter

## 一般

settings-general = Allmänt
settings-general-value-on = Skicka med Ctrl+Enter: på
settings-general-value-off = Skicka med Ctrl+Enter: av
settings-general-words = skicka med Ctrl+Enter ny rad radbrytning Retur

settings-ctrl-enter-send = Skicka med Ctrl+Enter
settings-ctrl-enter-send-description = När det är på ger Enter en ny rad i meddelandefältet, och Ctrl+Enter (⌘+Enter i macOS) skickar. När det är av skickar Enter, och Shift+Enter ger en ny rad. Inställningen gäller bara den här enheten.
settings-ctrl-enter-send-not-saved = Kunde inte spara hur meddelanden skickas. { $error }

## 表示

settings-display = Utseende
settings-display-value = Konversationstext { $size }px
settings-display-words = konversationstextens storlek textstorlek teckensnitt exempel återställ till standard utseende visning

settings-theme = Tema
settings-theme-description = Färgerna i hela gränssnittet. Tills du väljer ett tema används färgerna från det tematillägg som är aktiverat. Inställningen gäller bara den här enheten.
settings-theme-gasho = Gasho (standard)
settings-theme-light = Ljust
settings-theme-not-saved = Kunde inte spara temat. { $error }
settings-theme-plugin-note = Du kan välja tema i Inställningar, under ”Utseende”.
settings-theme-words = tema färgtema färgschema färger

settings-island-header = Visa sidhuvudet som en Dynamic Island
settings-island-header-description = Sidhuvudet på sessionens sida svävar över konversationen som en Dynamic Island. Det är normalt ihopfällt och öppnas när du pekar på det. Inställningen gäller bara den här enheten.
settings-island-header-not-saved = Kunde inte spara inställningen för sidhuvudet. { $error }

settings-text-size = Konversationstextens storlek
settings-text-size-description = Texten i konversationen på sessionssidan. Meddelandefältet ändras inte. Inställningen gäller bara den här enheten.
settings-text-size-description-plugins = Texten i konversationen på sessionssidan och texten du läser på insticksprogrammens sidor. Meddelandefältet och knapparna ändras inte. Inställningen gäller bara den här enheten.
settings-text-size-standard = { " " }(standard)
settings-text-size-reset = Återställ till standard
settings-text-size-smaller = Mindre
settings-text-size-larger = Större
settings-text-size-sample = Exempel
settings-text-size-not-saved = Kunde inte spara textstorleken. { $error }

settings-sample-request = Ibland går det inte att trycka på inloggningsknappen. Ta reda på varför och åtgärda det
settings-sample-cause = Orsaken var villkoret som inaktiverar knappen. En e-postadress med **blanksteg** före eller efter bedömdes som ogiltig.
settings-sample-trimmed = Blanksteg före och efter adressen tas nu bort före kontrollen
settings-sample-tested = Lade till ett test för `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Om ”{ $title }”

## 通知

settings-notifications = Notiser
settings-notifications-on = { $count ->
    [one] På · { $count } typ
   *[other] På · { $count } typer
}
settings-notifications-off = Av
settings-notifications-words = klocka klocksymbol skrivbordsnotiser notiser på den här enheten notiser på Hem klar väntar på dig redo för ny prompt fel aviseringar

settings-notify = Visa notiser på den här enheten
settings-notify-description = När Gasho körs visar systemets notiser bara sessionens namn och typen av notis, aldrig vad som står i konversationen. Den här enheten får inga notiser medan Gasho ligger överst. Inställningen gäller bara den här enheten.
settings-notify-choose = Slå på det här för att välja vad du får notiser om.
settings-notify-not-saved = Kunde inte spara notisinställningarna. { $error }
settings-notify-not-shown = Kunde inte visa notiser på den här enheten: { $why }

settings-home-notify = Notiser på Hem
settings-home-notify-description = Typerna som visas i listan på Hem, i siffran bredvid ”Hem” och på klocksymbolerna i sidofältet och flikarna. Notiser av de typer du slår av sparas ändå. ”Visa notiser på den här enheten” avgör vilka som når den här enheten. Samma på alla enheter.

settings-notify-done = Klar
settings-notify-done-note = När agenten har svarat klart
settings-notify-permission = Väntar på dig
settings-notify-permission-note = När en behörighetsbegäran, en fråga eller en plan behöver ditt svar
settings-notify-idle = Redo för ny prompt
settings-notify-idle-note = När inget har skrivits på ett tag efter ett svar
settings-notify-error = Fel
settings-notify-error-note = När en session stoppas av ett fel

## The agents' defaults

settings-agent-default = Standard för { $agent }
settings-no-effort = Ingen Effort
settings-claude-words = standardagent standardmodell standard-Effort Opus Fable Sonnet Haiku
settings-agent-words = standardagent modell Effort
settings-qwen-words = standardagent modell Effort inget tänkande
settings-defaults-words = standardagent modell Effort priser

settings-default-agent = Gör till standardagent
settings-default-agent-claude = ”+” startar Claude Code. Slås av när du gör en annan agent till standard. Samma på alla enheter.
settings-default-agent-other = ”+” startar { $agent }, eller Claude Code på en arbetsserver som inte kan använda { $agent }. Slå av för att gå tillbaka till Claude Code. Samma på alla enheter.
settings-defaults-agent = Standardagent
settings-defaults-agent-description = Agenten som ”+” startar. På en arbetsserver som inte kan använda den valda agenten startas Claude Code. Samma på alla enheter.
settings-defaults-claude-description = Modell och Effort för nya Claude Code-sessioner, oavsett om de startas från appen, ett tillägg eller gasho-daemon session launch. Om modellen inte har den nivån av Effort startas sessionen med den närmaste nivån som modellen har. När en session har startat kan du byta båda för just den sessionen i meddelandefältet. Används inte när du öppnar en session igen eller forkar den. Samma på alla enheter.
settings-defaults-pick-model = Välj en modell
settings-defaults-models = Modeller för { $agent }
settings-defaults-price = ${ $input } in · ${ $output } ut
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Modellen för nya Claude Code-sessioner, oavsett om de startas från appen, ett tillägg eller gasho-daemon session launch. När en session har startat kan du byta dess modell i meddelandefältet. Används inte när du öppnar en session igen eller forkar den. Samma på alla enheter.
settings-claude-effort-description = Effort för nya Claude Code-sessioner. Om modellen inte har den nivån startas sessionen med den närmaste nivån som modellen har. Används inte när du öppnar en session igen eller forkar den. Samma på alla enheter.
settings-agent-model-description = Modell och Effort för nya { $agent }-sessioner, oavsett om de startas från appen, ett tillägg eller gasho-daemon session launch. Om { $agent } på arbetsservern saknar någon av dem startas sessionen utan den, och det visas på sidan. Används inte när du öppnar en session igen eller forkar den. Samma på alla enheter.
settings-agent-model-description-near = Modell och Effort för nya { $agent }-sessioner, oavsett om de startas från appen, ett tillägg eller gasho-daemon session launch. Om { $agent } på arbetsservern saknar modellen startas sessionen utan den. Om modellen saknar vald Effort används den närmaste nivån. I båda fallen visas det på sidan. Används inte när du öppnar en session igen eller forkar den. Samma på alla enheter.

settings-model-own = Enligt inställningen i { $agent } på arbetsservern
settings-model-not-listed = Finns inte i listan
settings-model-not-anywhere = Finns inte i listan på någon arbetsserver
settings-model-not-on-pro = Inte tillgänglig med Pro-abonnemanget
settings-more-models = Andra modeller
settings-no-fable-on-pro = Fable kan inte användas på en arbetsserver med Pro-abonnemanget. Även om Fable är standardmodellen startas sessioner där med Claude Codes standardmodell.
settings-no-models-yet = Öppna en session med { $agent }, så kan du välja bland modellerna för { $agent } här.

settings-claude-effort-own = Startar enligt inställningen i Claude Code på arbetsservern (effortLevel).
settings-agent-effort-own = Startar enligt inställningen i { $agent }.
settings-model-without-effort = { $model } har inga Effort-nivåer.
settings-effort-none = Inget tänkande
settings-effort-none-note = Svarar utan att tänka
settings-effort-minimal-note = Svarar nästan utan att tänka
settings-effort-ultra-note = Tänker längst och delar själv upp arbetet

settings-default-model-gone = Standardmodellen ”{ $model }” finns inte i listan för { $agent } på någon arbetsserver. Sessioner startas i stället med standardmodellen i { $agent }.
settings-default-effort-without = { $model } har inga Effort-nivåer. Sessioner startas utan standardvärdet för Effort, ”{ $effort }”.
settings-default-effort-near = { $model } saknar standardvärdet för Effort, ”{ $effort }”. Sessioner startas med den närmaste nivån som modellen har.
settings-default-effort-not-on-model = Standardvärdet för Effort, ”{ $effort }”, kan inte användas med { $model }. Sessioner startas i stället med standardvärdet i { $agent }.
settings-default-effort-not-on-any = Standardvärdet för Effort, ”{ $effort }”, kan inte användas med någon av modellerna för { $agent }. Sessioner startas i stället med standardvärdet i { $agent }.

## サイドバー

settings-sidebar = Sidofält
settings-sidebar-value-no-headings = Inga worktree-rubriker
settings-sidebar-value-headings = { $count ->
    [one] { $count } worktree-rubrik
   *[other] { $count } worktree-rubriker
}
settings-sidebar-value-items = { $count } objekt · dolda: { $hidden }
settings-sidebar-words = worktree-rubriker egna statusar sidofältets objekt ändra ordning fler verktyg återställ ursprunglig ordning

settings-item-look = Visning av objekt i sidofältet
settings-item-look-description = Hur objekten överst i sidofältet visas, från Hem till Inställningar. Inställningen gäller bara den här enheten.
settings-item-look-names = Med namn
settings-item-look-standard = (standard)
settings-item-look-tiles = Bara ikoner
settings-item-look-not-saved = Kunde inte spara hur objekten i sidofältet visas. { $error }
settings-item-look-words = visning av objekt i sidofältet med namn bara ikoner rutor brickor

settings-items = Objekt i sidofältet
settings-items-description = Dra eller använd ↑↓ för att ändra ordningen. Slå av ett objekt som ett tillägg har lagt till för att dölja det i sidofältet. Du kan fortfarande öppna det från ”Fler verktyg” ovanför ”Inställningar”. Samma på alla enheter.
settings-items-reset = Återställ ursprunglig ordning
settings-items-drag = Dra för att ändra ordning
settings-items-show = Visa { $item } i sidofältet
settings-items-of-gasho = Ingår i Gasho
settings-items-of-plugin = Tillägget { $plugin }
settings-items-of-plugin-hidden = Tillägget { $plugin } · Finns i ”Fler verktyg”
settings-items-more = Fler verktyg
settings-items-more-holds = { $count ->
    [one] Innehåller { $count } dolt objekt. Alltid ovanför ”Inställningar”
   *[other] Innehåller { $count } dolda objekt. Alltid ovanför ”Inställningar”
}
settings-items-more-empty = Visas bara när det finns dolda objekt
settings-items-last = Alltid sist

settings-headings = Worktree-rubriker
settings-headings-description = Rubrikerna som används när sidofältet grupperar worktrees efter ”Egna statusar”. För att se rubrikerna i den här ordningen öppnar du menyn ▤ i sidofältets worktree-lista och grupperar efter ”Egna statusar”. Dra en worktree till en rubrik för att lägga den där. Worktrees som du inte har lagt under någon rubrik, och de vars rubrik har raderats, visas under ”Övriga” längst ned. Rubrikerna, och vilka worktrees som ligger under dem, är samma på alla enheter.
settings-headings-count = { $count ->
    [one] { $count } rubrik
   *[other] { $count } rubriker
}
settings-headings-none = Inga rubriker än. Alla worktrees visas under ”Övriga”.
settings-headings-add = Lägg till rubrik
settings-headings-delete = Radera
settings-headings-too-long = Rubrikens namn får vara högst { $max } tecken långt.
settings-move-up = Flytta upp
settings-move-down = Flytta ned

## プラグイン

settings-plugins = Tillägg
settings-plugins-words = tilläggsinställningar inställningar för tillägg plugins
settings-orchestration-words = orkestrerare roller modeller för varje roll kandidater Effort lägg till roll användningsgräns gränser lite användning kvar modellernas styrkor återställ till standard

## バージョン

settings-versions = Versioner
settings-versions-words = versioner gasho-hub gasho-daemon gasho-gpui tilläggs-API plugin-API kopiera uppdatera
settings-versions-hub = Gasho-server (gasho-hub)
settings-versions-build = Appens build
settings-versions-plugin-api = Tilläggs-API
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = Tilläggs-API { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Kopiera versionerna
settings-versions-copied = Kopierat
settings-versions-update = Uppdatera till { $version }
settings-versions-newer = { $version } har släppts
settings-versions-open-updates = Öppna uppdateringarna på sidan Enheter

## ログ

settings-logs = Loggar
settings-logs-words = logg körning fel varning export
settings-logs-source = Logg som visas
settings-logs-level = Nivå
settings-logs-level-all = Alla nivåer
settings-logs-level-info = Info och högre
settings-logs-level-warn = Varningar och högre
settings-logs-level-error = Bara fel
settings-logs-since = Första dagen
settings-logs-since-all = Från början
settings-logs-since-day = Från: { $day }
settings-logs-until = Sista dagen
settings-logs-until-all = Till det senaste
settings-logs-until-day = Till: { $day }
settings-logs-search = Filtrera på ord
settings-logs-refresh = Läs in igen
settings-logs-export = Exportera
settings-logs-offline = Loggen går inte att läsa eftersom anslutning saknas.
settings-logs-outdated = Uppdatera för att läsa loggen: { $programs }
settings-logs-off = Loggen är avstängd i inställningarna.
settings-logs-unreadable = Kunde inte läsa loggen.
settings-logs-no-answer = Inget svar kom.
settings-logs-none = Inga rader matchar.
settings-logs-empty = Inga loggar ännu.
settings-logs-end = Inga äldre loggar.
settings-logs-searched = Inga rader matchar hittills.
settings-logs-search-on = Sök vidare
settings-logs-skipped = Rader som inte kunde läsas: { $count }
settings-logs-saved = Sparad: { $file }
settings-logs-not-saved = Kunde inte spara filen: { $error }

## モニタ

settings-monitor = Övervakning
settings-monitor-words = maskinvara övervakning monitor CPU GPU minne disk nätverk belastning användning
settings-monitor-every = Uppdateras varannan sekund
settings-monitor-outdated = Uppdatera gasho-daemon och Gasho-servern för att se värdena.
settings-monitor-outdated-direct = Uppdatera gasho-daemon för att se värdena.
settings-monitor-behind = Uppdateringen är pausad medan fönstret ligger bakom ett annat.
settings-monitor-stopped = Uppdateringen har stannat.
settings-monitor-cores = { $count ->
    [one] { $count } kärna
   *[other] { $count } kärnor
}
settings-monitor-load = Belastning { $load }
settings-monitor-disk = Disk
settings-monitor-network = Nätverk
settings-monitor-read = Läsning { $speed }
settings-monitor-written = Skrivning { $speed }
settings-monitor-received = Mottaget { $speed }
settings-monitor-sent = Skickat { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Högsta { $speed }
settings-monitor-graph = De senaste 5 minuterna: { $values }
settings-monitor-range = { $low } till { $high }
settings-monitor-gpus-unreadable = GPU:ns värden kan inte läsas
settings-monitor-no-gpu = Ingen GPU
settings-monitor-gpu-driver = Användningen kan inte läsas eftersom nvidia-smi inte är tillgängligt
settings-monitor-gpu-permission = Användningen kan inte läsas utan behörighet
settings-monitor-gpu-unsupported = Den här GPU:ns användning kan inte läsas
settings-monitor-unreadable = Kan inte läsas
settings-monitor-disk-space-unreadable = Använt utrymme kan inte läsas
settings-monitor-disk-speed-unreadable = Läs- och skrivhastigheten kan inte läsas

## Errors

settings-file-missing = Inställningsfilen hittades inte.
settings-not-saved = Kunde inte spara: { $error }
settings-refused = Gasho-servern nekade ändringen.
settings-no-answer = Fick inget svar.
