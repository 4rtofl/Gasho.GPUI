# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Innstillinger
settings-none-found = Ingen innstillinger samsvarer.
settings-agents-heading = Standard for nye økter
settings-agents = Agenter

## 一般

settings-general = Generelt
settings-general-value-on = Send med Ctrl+Enter: På
settings-general-value-off = Send med Ctrl+Enter: Av
settings-general-words = send sende med Ctrl+Enter ny linje linjeskift Return retur

settings-ctrl-enter-send = Send med Ctrl+Enter
settings-ctrl-enter-send-description = Når dette er på, starter Enter en ny linje i meldingsfeltet, og Ctrl+Enter (⌘+Enter på macOS) sender. Når det er av, sender Enter, og Shift+Enter starter en ny linje. Innstillingen gjelder bare denne enheten.
settings-ctrl-enter-send-not-saved = Kunne ikke lagre hvordan meldinger sendes. { $error }

## 表示

settings-display = Visning
settings-display-value = Samtaletekst { $size }px
settings-display-words = tekststørrelse i samtaler skriftstørrelse skrift eksempel tilbakestill til standard

settings-theme = Tema
settings-theme-description = Fargene i hele grensesnittet. Inntil du velger et tema, brukes fargene fra temapluginen som er aktivert. Innstillingen gjelder bare denne enheten.
settings-theme-gasho = Gasho (standard)
settings-theme-light = Lyst
settings-theme-not-saved = Kunne ikke lagre temaet. { $error }
settings-theme-plugin-note = Du kan velge tema i Innstillinger, under «Visning».
settings-theme-words = tema fargetema fargevalg farger

settings-island-header = Vis toppfeltet som en Dynamic Island
settings-island-header-description = Toppfeltet på siden til økten svever over samtalen som en Dynamic Island. Det er vanligvis foldet sammen og åpnes når du peker på det. Innstillingen gjelder bare denne enheten.
settings-island-header-not-saved = Kunne ikke lagre innstillingen for toppfeltet. { $error }

settings-text-size = Tekststørrelse i samtaler
settings-text-size-description = Teksten i samtalen på øktsiden. Meldingsfeltet endres ikke. Innstillingen gjelder bare denne enheten.
settings-text-size-description-plugins = Teksten i samtalen på øktsiden og teksten du leser på sidene til programtillegg. Meldingsfeltet og knappene endres ikke. Innstillingen gjelder bare denne enheten.
settings-text-size-standard = { " " }(standard)
settings-text-size-reset = Tilbakestill til standard
settings-text-size-smaller = Mindre
settings-text-size-larger = Større
settings-text-size-sample = Eksempel
settings-text-size-not-saved = Kunne ikke lagre tekststørrelsen. { $error }

settings-sample-request = Noen ganger går det ikke an å trykke på innloggingsknappen. Finn ut hvorfor, og fiks det
settings-sample-cause = Årsaken var betingelsen som deaktiverer knappen. En e-postadresse med **mellomrom** foran eller bak ble regnet som ugyldig.
settings-sample-trimmed = Mellomrom foran og bak adressen fjernes nå før sjekken
settings-sample-tested = La til en test av `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Om «{ $title }»

## 通知

settings-notifications = Varsler
settings-notifications-on = { $count ->
    [one] På · { $count } type
   *[other] På · { $count } typer
}
settings-notifications-off = Av
settings-notifications-words = bjelle skrivebordsvarsler varsle på denne enheten varsler på Hjem ferdig venter på deg klar for ny prompt feil

settings-notify = Varsle på denne enheten
settings-notify-description = Mens Gasho kjører, viser systemvarsler bare navnet på økten og typen varsel, aldri hva som står i samtalen. Denne enheten varsles ikke mens Gasho ligger fremst. Innstillingen gjelder bare denne enheten.
settings-notify-choose = Slå på dette for å velge hva du blir varslet om.
settings-notify-not-saved = Kunne ikke lagre varselinnstillingene. { $error }
settings-notify-not-shown = Kunne ikke vise varsler på denne enheten: { $why }

settings-home-notify = Varsler på Hjem
settings-home-notify-description = Typene som vises på listen på Hjem, i tallet ved siden av «Hjem» og på bjellene i sidepanelet og fanene. Varsler av typene du slår av, beholdes likevel. «Varsle på denne enheten» bestemmer hvilke som når denne enheten. Likt på alle enheter.

settings-notify-done = Ferdig
settings-notify-done-note = Når agenten er ferdig med svaret
settings-notify-permission = Venter på deg
settings-notify-permission-note = Når en forespørsel om tillatelse, et spørsmål eller en plan trenger svar fra deg
settings-notify-idle = Klar for ny prompt
settings-notify-idle-note = Når du ikke har skrevet noe på en stund etter et svar
settings-notify-error = Feil
settings-notify-error-note = Når en økt stopper med en feil

## The agents' defaults

settings-agent-default = Standard for { $agent }
settings-no-effort = Ingen Effort
settings-claude-words = standardagent standardmodell standard Effort Opus Fable Sonnet Haiku
settings-agent-words = standardagent modell Effort
settings-qwen-words = standardagent modell Effort uten tenking
settings-defaults-words = standardagent modell Effort priser

settings-default-agent = Gjør til standardagent
settings-default-agent-claude = «+» starter Claude Code. Dette slås av når du gjør en annen agent til standard. Likt på alle enheter.
settings-default-agent-other = «+» starter { $agent }, eller Claude Code på en arbeidsserver som ikke kan bruke { $agent }. Slå av dette for å gå tilbake til Claude Code. Likt på alle enheter.
settings-defaults-agent = Standardagent
settings-defaults-agent-description = Agenten «+» starter. På en arbeidsserver som ikke kan bruke agenten du velger, startes Claude Code. Likt på alle enheter.
settings-defaults-claude-description = Modellen og Effort for nye Claude Code-økter, enten de startes fra appen, en plugin eller gasho-daemon session launch. Hvis modellen ikke har dette Effort-nivået, starter økten med det nærmeste den har. Når en økt er startet, kan du bytte begge deler for den i meldingsfeltet. Brukes ikke når du åpner en økt på nytt eller forker den. Likt på alle enheter.
settings-defaults-pick-model = Velg en modell
settings-defaults-models = Modeller for { $agent }
settings-defaults-price = ${ $input } inn · ${ $output } ut
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Modellen for nye Claude Code-økter, enten de startes fra appen, en plugin eller gasho-daemon session launch. Når en økt er startet, kan du bytte modellen for den i meldingsfeltet. Brukes ikke når du åpner en økt på nytt eller forker den. Likt på alle enheter.
settings-claude-effort-description = Effort for nye Claude Code-økter. Hvis modellen ikke har dette nivået, starter økten med det nærmeste den har. Brukes ikke når du åpner en økt på nytt eller forker den. Likt på alle enheter.
settings-agent-model-description = Modellen og Effort for nye { $agent }-økter, enten de startes fra appen, en plugin eller gasho-daemon session launch. Hvis { $agent } på arbeidsserveren mangler en av dem, starter økten uten den, og det vises på skjermen. Brukes ikke når du åpner en økt på nytt eller forker den. Likt på alle enheter.
settings-agent-model-description-near = Modellen og Effort for nye { $agent }-økter, enten de startes fra appen, en plugin eller gasho-daemon session launch. Hvis { $agent } på arbeidsserveren ikke har modellen, starter økten uten den. Hvis modellen ikke har det valgte Effort-nivået, brukes det nærmeste. I begge tilfeller vises det på skjermen. Brukes ikke når du åpner en økt på nytt eller forker den. Likt på alle enheter.

settings-model-own = Som angitt i { $agent } på arbeidsserveren
settings-model-not-listed = Ikke på listen
settings-model-not-anywhere = Ikke på listen til noen arbeidsserver
settings-model-not-on-pro = Ikke tilgjengelig med Pro-abonnementet
settings-more-models = Andre modeller
settings-no-fable-on-pro = Fable kan ikke brukes på en arbeidsserver med Pro-abonnementet. Selv om Fable er standardmodellen, starter økter der med standardmodellen til Claude Code.
settings-no-models-yet = Åpne en { $agent }-økt, så kan du velge blant modellene til { $agent } her.

settings-claude-effort-own = Starter som angitt i Claude Code på arbeidsserveren (effortLevel).
settings-agent-effort-own = Starter som angitt i { $agent }.
settings-model-without-effort = { $model } har ingen Effort-nivåer.
settings-effort-none = Uten tenking
settings-effort-none-note = Svarer uten å tenke
settings-effort-minimal-note = Svarer nesten uten å tenke
settings-effort-ultra-note = Tenker lengst og deler opp arbeidet på egen hånd

settings-default-model-gone = Standardmodellen «{ $model }» er ikke på listen til { $agent } på noen arbeidsserver. Økter starter med standardmodellen til { $agent } i stedet.
settings-default-effort-without = { $model } har ingen Effort-nivåer. Økter starter uten standard Effort «{ $effort }».
settings-default-effort-near = { $model } har ikke standard Effort «{ $effort }». Økter starter med det nærmeste nivået modellen har.
settings-default-effort-not-on-model = Standard Effort «{ $effort }» kan ikke brukes med { $model }. Økter starter med standard Effort for { $agent } i stedet.
settings-default-effort-not-on-any = Standard Effort «{ $effort }» kan ikke brukes med noen av modellene til { $agent }. Økter starter med standard Effort for { $agent } i stedet.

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
settings-sidebar-words = worktree-overskrifter egne statuser elementer i sidepanelet endre rekkefølge flere verktøy gjenopprett opprinnelig rekkefølge

settings-item-look = Visning av elementer i sidepanelet
settings-item-look-description = Hvordan elementene øverst i sidepanelet vises, fra Hjem til Innstillinger. Innstillingen gjelder bare denne enheten.
settings-item-look-names = Med navn
settings-item-look-standard = (standard)
settings-item-look-tiles = Bare ikoner
settings-item-look-not-saved = Kunne ikke lagre hvordan elementene i sidepanelet vises. { $error }
settings-item-look-words = visning av elementer i sidepanelet med navn bare ikoner fliser

settings-items = Elementer i sidepanelet
settings-items-description = Dra eller bruk ↑↓ for å endre rekkefølgen. Slå av et element en plugin har lagt til, for å skjule det fra sidepanelet; du kan fortsatt åpne det fra «Flere verktøy» over «Innstillinger». Likt på alle enheter.
settings-items-reset = Gjenopprett opprinnelig rekkefølge
settings-items-drag = Dra for å endre rekkefølgen
settings-items-show = Vis { $item } i sidepanelet
settings-items-of-gasho = En del av Gasho
settings-items-of-plugin = Pluginen { $plugin }
settings-items-of-plugin-hidden = Pluginen { $plugin } · Under «Flere verktøy»
settings-items-more = Flere verktøy
settings-items-more-holds = { $count ->
    [one] Har { $count } skjult element. Alltid over «Innstillinger»
   *[other] Har { $count } skjulte elementer. Alltid over «Innstillinger»
}
settings-items-more-empty = Vises bare når elementer er skjult
settings-items-last = Alltid sist

settings-headings = Worktree-overskrifter
settings-headings-description = Overskriftene som brukes når sidepanelet grupperer worktreer etter «Egne statuser». Hvis du vil se overskriftene i denne rekkefølgen, åpner du ▤-menyen på worktree-listen i sidepanelet og grupperer etter «Egne statuser». Dra et worktree til en overskrift for å legge det der. Worktreer du ikke har lagt under en overskrift, og de som lå under en overskrift som er slettet, står under «Andre» til slutt. Overskriftene og worktreene under dem er like på alle enheter.
settings-headings-count = { $count ->
    [one] { $count } overskrift
   *[other] { $count } overskrifter
}
settings-headings-none = Ingen overskrifter ennå. Alle worktreer står under «Andre».
settings-headings-add = Legg til overskrift
settings-headings-delete = Slett
settings-headings-too-long = Navnet på en overskrift kan ha opptil { $max } tegn.
settings-move-up = Flytt opp
settings-move-down = Flytt ned

## プラグイン

settings-plugins = Pluginer
settings-plugins-words = innstillinger for pluginer plugininnstillinger
settings-orchestration-words = orkestrator roller modeller for hver rolle kandidater Effort legg til rolle bruksgrense grenser lite bruk igjen styrkene til modellene tilbakestill til standard

## バージョン

settings-versions = Versjoner
settings-versions-words = versjoner gasho-hub gasho-daemon gasho-gpui plugin-API kopier oppdater
settings-versions-hub = Gasho-server (gasho-hub)
settings-versions-build = Appbygg
settings-versions-plugin-api = Plugin-API
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = Plugin-API { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Kopier versjoner
settings-versions-copied = Kopiert
settings-versions-update = Oppdater til { $version }
settings-versions-newer = { $version } er ute
settings-versions-open-updates = Åpne oppdateringene under Enheter

## ログ

settings-logs = Logger
settings-logs-words = logg kjøring feil advarsel eksport
settings-logs-source = Logg som vises
settings-logs-level = Nivå
settings-logs-level-all = Alle nivåer
settings-logs-level-info = Info og høyere
settings-logs-level-warn = Advarsler og høyere
settings-logs-level-error = Bare feil
settings-logs-since = Første dag
settings-logs-since-all = Fra begynnelsen
settings-logs-since-day = Fra: { $day }
settings-logs-until = Siste dag
settings-logs-until-all = Til det nyeste
settings-logs-until-day = Til: { $day }
settings-logs-search = Filtrer på ord
settings-logs-refresh = Last inn på nytt
settings-logs-export = Eksporter
settings-logs-offline = Loggen kan ikke leses fordi det ikke er forbindelse.
settings-logs-outdated = Oppdater for å lese loggen: { $programs }
settings-logs-off = Loggen er slått av i innstillingene.
settings-logs-unreadable = Kunne ikke lese loggen.
settings-logs-no-answer = Det kom ikke noe svar.
settings-logs-none = Ingen linjer passer.
settings-logs-empty = Ingen logger ennå.
settings-logs-end = Ingen eldre logger.
settings-logs-searched = Ingen linjer passer så langt.
settings-logs-search-on = Søk videre
settings-logs-skipped = Linjer som ikke kunne leses: { $count }
settings-logs-saved = Lagret: { $file }
settings-logs-not-saved = Kunne ikke lagre: { $error }

## モニタ

settings-monitor = Overvåking
settings-monitor-words = maskinvare overvåking monitor CPU GPU minne disk nettverk belastning bruk
settings-monitor-every = Oppdateres hvert 2. sekund
settings-monitor-outdated = Oppdater gasho-daemon og Gasho-serveren for å se dette.
settings-monitor-outdated-direct = Oppdater gasho-daemon for å se dette.
settings-monitor-behind = Oppdateringen er satt på pause mens vinduet er bak et annet.
settings-monitor-stopped = Oppdateringen har stoppet.
settings-monitor-cores = { $count ->
    [one] { $count } kjerne
   *[other] { $count } kjerner
}
settings-monitor-load = Belastning { $load }
settings-monitor-disk = Disk
settings-monitor-network = Nettverk
settings-monitor-read = Lesing { $speed }
settings-monitor-written = Skriving { $speed }
settings-monitor-received = Mottatt { $speed }
settings-monitor-sent = Sendt { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Høyeste { $speed }
settings-monitor-graph = Siste 5 minutter: { $values }
settings-monitor-range = { $low } til { $high }
settings-monitor-gpus-unreadable = GPU-verdiene kan ikke leses
settings-monitor-no-gpu = Ingen GPU
settings-monitor-gpu-driver = Bruken kan ikke leses fordi nvidia-smi ikke er tilgjengelig
settings-monitor-gpu-permission = Bruken kan ikke leses uten tillatelse
settings-monitor-gpu-unsupported = Bruken av denne GPU-en kan ikke leses
settings-monitor-unreadable = Kan ikke leses
settings-monitor-disk-space-unreadable = Brukt plass kan ikke leses
settings-monitor-disk-speed-unreadable = Lese- og skrivehastigheten kan ikke leses

## Errors

settings-file-missing = Fant ikke innstillingsfilen.
settings-not-saved = Kunne ikke lagre: { $error }
settings-refused = Gasho-serveren avviste det.
settings-no-answer = Det kom ikke noe svar.
