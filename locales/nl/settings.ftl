# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Instellingen
settings-none-found = Geen instellingen gevonden.
settings-agents-heading = Standaard voor nieuwe sessies
settings-agents = Agents

## 一般

settings-general = Algemeen
settings-general-value-on = Versturen met Ctrl+Enter: aan
settings-general-value-off = Versturen met Ctrl+Enter: uit
settings-general-words = versturen verzenden met Ctrl+Enter nieuwe regel regeleinde Return

settings-ctrl-enter-send = Versturen met Ctrl+Enter
settings-ctrl-enter-send-description = Als dit aanstaat, begint Enter een nieuwe regel in het berichtveld en verstuurt Ctrl+Enter (⌘+Enter op macOS) het bericht. Als dit uitstaat, verstuurt Enter het bericht en begint Shift+Enter een nieuwe regel. Deze instelling geldt alleen voor dit apparaat.
settings-ctrl-enter-send-not-saved = Kon niet opslaan hoe berichten worden verstuurd. { $error }

## 表示

settings-display = Weergave
settings-display-value = Gesprekstekst { $size }px
settings-display-words = gesprekstekst tekstgrootte lettertype voorbeeld standaard herstellen

settings-theme = Thema
settings-theme-description = De kleuren van de hele app. Zolang je geen thema kiest, gelden de kleuren van de themaplug-in die je hebt ingeschakeld. Deze instelling geldt alleen voor dit apparaat.
settings-theme-gasho = Gasho (standaard)
settings-theme-light = Licht
settings-theme-not-saved = Kon het thema niet opslaan. { $error }
settings-theme-plugin-note = Je kunt een thema kiezen in Instellingen, onder “Weergave”.
settings-theme-words = thema thema’s kleuren kleurenschema

settings-island-header = Header als Dynamic Island tonen
settings-island-header-description = De header op het scherm van de sessie zweeft als een Dynamic Island boven het gesprek. Meestal is hij ingeklapt en hij gaat open als je hem aanwijst. Deze instelling geldt alleen voor dit apparaat.
settings-island-header-not-saved = Kon de instelling voor de header niet opslaan. { $error }

settings-text-size = Grootte van gesprekstekst
settings-text-size-description = De tekst van het gesprek op het sessiescherm. Het berichtveld blijft hetzelfde. Deze instelling geldt alleen voor dit apparaat.
settings-text-size-description-plugins = De tekst van het gesprek op het sessiescherm en de tekst die je op pluginschermen leest. Het berichtveld en de knoppen blijven hetzelfde. Deze instelling geldt alleen voor dit apparaat.
settings-text-size-standard = { " " }(standaard)
settings-text-size-reset = Standaard herstellen
settings-text-size-smaller = Kleiner
settings-text-size-larger = Groter
settings-text-size-sample = Voorbeeld
settings-text-size-not-saved = Kon de tekstgrootte niet opslaan. { $error }

settings-sample-request = De inlogknop reageert soms niet. Zoek uit waarom en los het op
settings-sample-cause = De oorzaak was de voorwaarde die de knop uitschakelt. Een e-mailadres met **spaties** ervoor of erachter werd als ongeldig gezien.
settings-sample-trimmed = Spaties voor en achter het adres worden nu vóór de controle verwijderd
settings-sample-tested = Een test voor `LoginForm` toegevoegd

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Uitleg over “{ $title }”

## 通知

settings-notifications = Meldingen
settings-notifications-on = { $count ->
    [one] Aan · { $count } soort
   *[other] Aan · { $count } soorten
}
settings-notifications-off = Uit
settings-notifications-words = bel bureaubladmeldingen melding op dit apparaat meldingen op Home voltooid wacht op jou klaar voor invoer fout

settings-notify = Meldingen op dit apparaat
settings-notify-description = Zolang Gasho draait, tonen systeemmeldingen alleen de naam van de sessie en het soort melding, nooit wat er in het gesprek staat. Dit apparaat krijgt geen meldingen terwijl Gasho op de voorgrond staat. Deze instelling geldt alleen voor dit apparaat.
settings-notify-choose = Zet dit aan om te kiezen waarover je meldingen krijgt.
settings-notify-not-saved = Kon de instellingen voor meldingen niet opslaan. { $error }
settings-notify-not-shown = Kon geen melding tonen op dit apparaat: { $why }

settings-home-notify = Meldingen op Home
settings-home-notify-description = De soorten die op Home in de lijst staan, in het getal naast “Home” en op de bellen in de zijbalk en de tabbladen. Meldingen van soorten die je uitzet, blijven wel bewaard. Welke meldingen dit apparaat bereiken, bepaal je met “Meldingen op dit apparaat”. Hetzelfde op elk apparaat.

settings-notify-done = Voltooid
settings-notify-done-note = Als de agent klaar is met antwoorden
settings-notify-permission = Wacht op jou
settings-notify-permission-note = Als een toestemmingsverzoek, vraag of plan op je antwoord wacht
settings-notify-idle = Klaar voor invoer
settings-notify-idle-note = Als er na een antwoord een tijdje geen invoer komt
settings-notify-error = Fout
settings-notify-error-note = Als een sessie stopt met een fout

## The agents' defaults

settings-agent-default = Standaard van { $agent }
settings-no-effort = Geen Effort
settings-claude-words = standaardagent standaardmodel standaard Effort Opus Fable Sonnet Haiku
settings-agent-words = standaardagent model Effort
settings-qwen-words = standaardagent model Effort zonder nadenken
settings-defaults-words = standaardagent model Effort prijzen

settings-default-agent = Als standaardagent instellen
settings-default-agent-claude = “+” start Claude Code. Dit gaat uit als je een andere agent als standaard instelt. Hetzelfde op elk apparaat.
settings-default-agent-other = “+” start { $agent }, of Claude Code op een werkserver die { $agent } niet kan gebruiken. Zet dit uit om weer Claude Code te gebruiken. Hetzelfde op elk apparaat.
settings-defaults-agent = Standaardagent
settings-defaults-agent-description = De agent die “+” start. Een werkserver die de gekozen agent niet kan gebruiken, start Claude Code. Hetzelfde op elk apparaat.
settings-defaults-claude-description = Het model en de Effort voor nieuwe sessies van Claude Code, gestart vanaf het scherm, door een plug-in of met gasho-daemon session launch. Als het model die Effort niet heeft, start de sessie met de dichtstbijzijnde die het model wel heeft. Als een sessie loopt, kun je beide voor die sessie wijzigen in het berichtveld. Geldt niet als je een sessie heropent of forkt. Hetzelfde op elk apparaat.
settings-defaults-pick-model = Model kiezen
settings-defaults-models = Modellen van { $agent }
settings-defaults-price = ${ $input } invoer · ${ $output } uitvoer
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Het model voor nieuwe sessies van Claude Code, gestart vanaf het scherm, door een plug-in of met gasho-daemon session launch. Als een sessie loopt, kun je het model ervan wijzigen in het berichtveld. Geldt niet als je een sessie heropent of forkt. Hetzelfde op elk apparaat.
settings-claude-effort-description = De Effort voor nieuwe sessies van Claude Code. Als het model die niet heeft, start de sessie met de dichtstbijzijnde die het model wel heeft. Geldt niet als je een sessie heropent of forkt. Hetzelfde op elk apparaat.
settings-agent-model-description = Het model en de Effort voor nieuwe sessies van { $agent }, gestart vanaf het scherm, door een plug-in of met gasho-daemon session launch. Als { $agent } op de werkserver een van beide niet heeft, start de sessie zonder die instelling en wordt dat op het scherm gemeld. Geldt niet als je een sessie heropent of forkt. Hetzelfde op elk apparaat.
settings-agent-model-description-near = Het model en de Effort voor nieuwe sessies van { $agent }, gestart vanaf het scherm, door een plug-in of met gasho-daemon session launch. Als { $agent } op de werkserver het model niet heeft, start de sessie zonder dat model. Als het model de Effort niet heeft, wordt de dichtstbijzijnde gebruikt. In beide gevallen wordt dat op het scherm gemeld. Geldt niet als je een sessie heropent of forkt. Hetzelfde op elk apparaat.

settings-model-own = Zoals ingesteld in { $agent } op de werkserver
settings-model-not-listed = Staat niet in de lijst
settings-model-not-anywhere = Staat op geen enkele werkserver in de lijst
settings-model-not-on-pro = Niet beschikbaar met het Pro-abonnement
settings-more-models = Andere modellen
settings-no-fable-on-pro = Op een werkserver met het Pro-abonnement kan Fable niet worden gebruikt. Ook als Fable het standaardmodel is, starten sessies daar met het standaardmodel van Claude Code.
settings-no-models-yet = Open een sessie van { $agent } om hier uit de modellen van { $agent } te kiezen.

settings-claude-effort-own = Start zoals ingesteld in Claude Code op de werkserver (effortLevel).
settings-agent-effort-own = Start zoals ingesteld in { $agent }.
settings-model-without-effort = { $model } heeft geen Effort-niveaus.
settings-effort-none = Zonder nadenken
settings-effort-none-note = Antwoordt zonder na te denken
settings-effort-minimal-note = Antwoordt bijna zonder na te denken
settings-effort-ultra-note = Denkt het langst na en verdeelt het werk zelf

settings-default-model-gone = Het standaardmodel “{ $model }” staat op geen enkele werkserver in de lijst van { $agent }. Sessies starten daarom met het eigen standaardmodel van { $agent }.
settings-default-effort-without = { $model } heeft geen Effort-niveaus. Sessies starten zonder de standaard-Effort “{ $effort }”.
settings-default-effort-near = { $model } heeft de standaard-Effort “{ $effort }” niet. Sessies starten met de dichtstbijzijnde die het model wel heeft.
settings-default-effort-not-on-model = De standaard-Effort “{ $effort }” werkt niet met { $model }. Sessies starten daarom met de eigen standaard-Effort van { $agent }.
settings-default-effort-not-on-any = De standaard-Effort “{ $effort }” werkt met geen enkel model van { $agent }. Sessies starten daarom met de eigen standaard-Effort van { $agent }.

## サイドバー

settings-sidebar = Zijbalk
settings-sidebar-value-no-headings = Geen koppen voor worktrees
settings-sidebar-value-headings = { $count ->
    [one] { $count } kop voor worktrees
   *[other] { $count } koppen voor worktrees
}
settings-sidebar-value-items = { $count ->
    [one] { $count } onderdeel · { $hidden } verborgen
   *[other] { $count } onderdelen · { $hidden } verborgen
}
settings-sidebar-words = koppen voor worktrees eigen statussen onderdelen van de zijbalk volgorde wijzigen meer tools oorspronkelijke volgorde herstellen

settings-item-look = Weergave van de zijbalkonderdelen
settings-item-look-description = Hoe de onderdelen boven in de zijbalk worden getoond, van “Home” tot en met “Instellingen”. Deze instelling geldt alleen voor dit apparaat.
settings-item-look-names = Met naam
settings-item-look-standard = (standaard)
settings-item-look-tiles = Alleen pictogrammen
settings-item-look-not-saved = Kon de weergave van de zijbalkonderdelen niet opslaan. { $error }
settings-item-look-words = weergave van de zijbalkonderdelen onderdelen van de zijbalk met naam alleen pictogrammen iconen tegels

settings-items = Onderdelen van de zijbalk
settings-items-description = Sleep of gebruik ↑↓ om de volgorde te wijzigen. Zet een onderdeel van een plug-in uit om het in de zijbalk te verbergen. Je kunt het dan nog openen via “Meer tools” boven “Instellingen”. Hetzelfde op elk apparaat.
settings-items-reset = Oorspronkelijke volgorde herstellen
settings-items-drag = Sleep om de volgorde te wijzigen
settings-items-show = { $item } in de zijbalk tonen
settings-items-of-gasho = Onderdeel van Gasho
settings-items-of-plugin = Plug-in { $plugin }
settings-items-of-plugin-hidden = Plug-in { $plugin } · In “Meer tools”
settings-items-more = Meer tools
settings-items-more-holds = { $count ->
    [one] Bevat { $count } verborgen onderdeel. Staat altijd boven “Instellingen”
   *[other] Bevat { $count } verborgen onderdelen. Staat altijd boven “Instellingen”
}
settings-items-more-empty = Verschijnt alleen als er onderdelen verborgen zijn
settings-items-last = Staat altijd onderaan

settings-headings = Koppen voor worktrees
settings-headings-description = De koppen die worden gebruikt als de zijbalk worktrees groepeert op “Eigen statussen”. Om de koppen in deze volgorde te zien, open je het ▤-menu van de worktreelijst in de zijbalk en groepeer je op “Eigen statussen”. Sleep een worktree naar een kop om hem daar te plaatsen. Worktrees die je niet onder een kop hebt gezet, en worktrees waarvan de kop is verwijderd, staan onderaan bij “Overig”. De koppen en de worktrees eronder zijn hetzelfde op elk apparaat.
settings-headings-count = { $count ->
    [one] { $count } kop
   *[other] { $count } koppen
}
settings-headings-none = Nog geen koppen. Alle worktrees staan bij “Overig”.
settings-headings-add = Kop toevoegen
settings-headings-delete = Verwijderen
settings-headings-too-long = De naam van een kop mag maximaal { $max } tekens lang zijn.
settings-move-up = Omhoog
settings-move-down = Omlaag

## プラグイン

settings-plugins = Plug-ins
settings-plugins-words = instellingen van plug-ins plugins
settings-orchestration-words = orkestrator modellen per rol kandidaten Effort rol toevoegen limiet bijna bereikt gebruik limieten sterke punten van de modellen standaard herstellen

## バージョン

settings-versions = Versies
settings-versions-words = versies gasho-hub gasho-daemon gasho-gpui plug-in-API kopiëren bijwerken update
settings-versions-hub = Gasho-server (gasho-hub)
settings-versions-build = Build van de app
settings-versions-plugin-api = Plug-in-API
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = Plug-in-API { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Versies kopiëren
settings-versions-copied = Gekopieerd
settings-versions-update = Bijwerken naar { $version }
settings-versions-newer = { $version } is uitgebracht
settings-versions-open-updates = De updates openen op het scherm Apparaten

## ログ

settings-logs = Logboeken
settings-logs-words = log logboek fout waarschuwing exporteren
settings-logs-source = Getoond logboek
settings-logs-level = Niveau
settings-logs-level-all = Alle niveaus
settings-logs-level-info = Info en hoger
settings-logs-level-warn = Waarschuwingen en hoger
settings-logs-level-error = Alleen fouten
settings-logs-since = Eerste dag
settings-logs-since-all = Vanaf het begin
settings-logs-since-day = Vanaf: { $day }
settings-logs-until = Laatste dag
settings-logs-until-all = Tot en met het nieuwste
settings-logs-until-day = Tot en met: { $day }
settings-logs-search = Filteren op woorden
settings-logs-refresh = Opnieuw laden
settings-logs-export = Exporteren
settings-logs-offline = Het logboek kan niet worden gelezen, want er is geen verbinding.
settings-logs-outdated = Werk bij om het logboek te lezen: { $programs }
settings-logs-off = Het logboek staat uit in de instellingen.
settings-logs-unreadable = Kan het logboek niet lezen.
settings-logs-no-answer = Er kwam geen antwoord.
settings-logs-none = Geen overeenkomende regels.
settings-logs-empty = Nog geen logboeken.
settings-logs-end = Geen oudere logboeken.
settings-logs-searched = Tot hier geen overeenkomende regels.
settings-logs-search-on = Verder zoeken
settings-logs-skipped = Regels die niet konden worden gelezen: { $count }
settings-logs-saved = Opgeslagen: { $file }
settings-logs-not-saved = Opslaan mislukt: { $error }

## モニタ

settings-monitor = Monitor
settings-monitor-words = hardware monitor CPU GPU geheugen schijf netwerk belasting gebruik
settings-monitor-every = Elke 2 seconden bijgewerkt
settings-monitor-outdated = Werk gasho-daemon en de Gasho-server bij om dit te zien.
settings-monitor-outdated-direct = Werk gasho-daemon bij om dit te zien.
settings-monitor-behind = Het bijwerken is gepauzeerd zolang het venster achter een ander staat.
settings-monitor-stopped = Het bijwerken is gestopt.
settings-monitor-cores = { $count ->
    [one] { $count } kern
   *[other] { $count } kernen
}
settings-monitor-load = Belasting { $load }
settings-monitor-disk = Schijf
settings-monitor-network = Netwerk
settings-monitor-read = Lezen { $speed }
settings-monitor-written = Schrijven { $speed }
settings-monitor-received = Ontvangen { $speed }
settings-monitor-sent = Verzonden { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Hoogste { $speed }
settings-monitor-graph = Afgelopen 5 minuten: { $values }
settings-monitor-range = { $low } tot { $high }
settings-monitor-gpus-unreadable = De waarden van de GPU kunnen niet worden gelezen
settings-monitor-no-gpu = Geen GPU
settings-monitor-gpu-driver = Het gebruik kan niet worden gelezen omdat nvidia-smi niet beschikbaar is
settings-monitor-gpu-permission = Het gebruik kan zonder toestemming niet worden gelezen
settings-monitor-gpu-unsupported = Het gebruik van deze GPU kan niet worden gelezen
settings-monitor-unreadable = Kan niet worden gelezen
settings-monitor-disk-space-unreadable = De gebruikte ruimte kan niet worden gelezen
settings-monitor-disk-speed-unreadable = De lees- en schrijfsnelheid kan niet worden gelezen

## Errors

settings-file-missing = Het instellingenbestand is niet gevonden.
settings-not-saved = Opslaan mislukt: { $error }
settings-refused = De Gasho-server heeft het geweigerd.
settings-no-answer = Er kwam geen antwoord.
