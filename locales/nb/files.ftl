# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Filer
files-new = Ny fil
files-new-tip = Opprett en ny fil i denne mappen
files-edit = Rediger
files-edit-tip = Rediger denne filen
files-edit-read-only = Kan ikke skrive til denne filen (skrivebeskyttet)
files-stop-editing = Avbryt
files-save-tip = Lagre (Ctrl+S, ⌘S)

## A new file

files-new-name = Navn på den nye filen (den opprettes i denne mappen)
files-create = Opprett
files-creating = Oppretter …
files-not-created = Kunne ikke opprette filen.
files-name-missing = Skriv inn et navn på filen.
files-name-spaces = Et filnavn kan ikke begynne eller slutte med et mellomrom.
files-name-not-allowed = Dette navnet kan ikke brukes.
files-name-slash = Et navn kan ikke inneholde /. Hvis du vil opprette filen i en annen mappe, åpner du den mappen først.
files-name-control = Et filnavn kan ikke inneholde linjeskift eller kontrolltegn.
files-name-long = Filnavnet er for langt.

## The files of a folder

files-empty-folder = Denne mappen er tom.
files-truncated = Viser de { $count } første, sortert etter navn.
files-read-at = Lastet inn kl. { $time }
files-outside = Utenfor mappen
files-outside-tip = Kan ikke åpne lenker til steder utenfor mappen til økten.
files-broken-link = Brutt lenke
files-cannot-open = Kan ikke åpnes
files-unsaved = Ikke lagret

## A file

files-changed = Oppdatert { $time }
files-lines = { $count ->
    [one] { $count } linje
   *[other] { $count } linjer
}
files-crlf = Linjeskiftene i denne filen er CRLF. De forblir CRLF når den lagres.
files-read-only = Skrivebeskyttet
files-unsaved-changes = Endringer som ikke er lagret
files-saved = Lagret ({ $time })
files-view = Forhåndsvisning
files-source = Tekst
files-wrap = Bryt linjer
files-wrap-tip = Bryt lange linjer
files-too-large = Denne filen er for stor til å vises ({ $size }). Tekst kan være på opptil 1 MB, og bilder på opptil 5 MB.
files-not-text = Dette er ikke en tekstfil (den er binær, eller tegnkodingen er ikke UTF-8), så den vises ikke.
files-empty-file = Denne filen er tom.
files-encoding-auto = Automatisk
files-view-only = Kun visning
files-view-only-tip = Bare filer som leses riktig som UTF-8, kan redigeres og lagres
files-crlf-view-only = Denne filen har CRLF-linjeskift.
files-loading = Laster inn …
files-line-too-long = En linje er for lang, så teksten vises ikke. Hvis tegnkodingen er feil, kan du velge en annen i feltet over.
files-not-text-in-encoding = Filen kan ikke leses som tekst, så den vises ikke. Prøv å velge en annen tegnkoding i feltet over.

## Saving a file

files-not-saved = Kunne ikke lagre filen.
files-conflict = Denne filen er endret siden du begynte å redigere (det kan være Claude som har endret den). Hvis du overskriver den, går disse endringene tapt.
files-conflict-refused = Filen ble ikke lagret. Den er endret siden du begynte å redigere (det kan være Claude som har endret den). Hvis du overskriver den, går disse endringene tapt.
files-overwrite = Overskriv
files-discard-and-reload = Forkast endringer og last inn på nytt
files-discard-and-reload-question = Vil du forkaste endringene dine og laste inn filen slik den er nå?
files-discard-question = Vil du forkaste endringene som ikke er lagret, og slutte å redigere?
files-leave-title = Vil du forlate nettstedet?
files-leave-detail = Det er mulig at endringene du har gjort, ikke blir lagret.
files-leave = Forlat
files-view-not-kept = Kunne ikke lagre hvordan filer vises. { $error }

## A picture

files-image-loading = Laster inn bildet …
files-image-format = Kan ikke vise bilder i dette formatet ({ $type }).
files-image-unreadable = Kunne ikke lese bildedataene.
files-image-not-decoded = Kunne ikke dekode bildet. { $error }
files-image-not-read = Kunne ikke lese dette som et bilde, så det vises ikke.
files-image-too-large = Dette bildet er for stort til å vises ({ $size }). Bilder kan være på opptil 5 MB.
files-image-previous = Forrige bilde (←)
files-image-next = Neste bilde (→)
files-image-scale = Zoom
files-image-fit = Tilpass
files-image-fit-tip = Tilbake til størrelsen der hele bildet får plass

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Tilbake til økten
files-panel-width-not-kept = Kunne ikke lagre bredden på panelet. { $error }
files-session-not-found = Fant ikke denne økten. Den er avsluttet, eller så er ikke gasho-daemon på { $name } tilkoblet.
files-session-not-found-unnamed = Fant ikke denne økten. Den er avsluttet, eller så er ikke gasho-daemon på denne arbeidsserveren tilkoblet.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Avslutt shellet
files-terminal-opening = Åpner …
files-terminal-reopen = Åpne på nytt
files-terminal-reconnecting = Kobler til Gasho-serveren på nytt …
files-terminal-exited = Shellet er avsluttet.
files-terminal-exited-code = Shellet er avsluttet (avslutningskode { $code }).
files-terminal-exited-error = Terminalen er avsluttet: { $error }
files-terminal-not-opened = Kunne ikke åpne terminalen.
files-terminal-hub-old = Denne gasho-hub støtter ikke terminaler. Oppdater gasho-hub.
files-terminal-not-permitted = { $plugin } har ikke tillatelse til å åpne en terminal (permissions i gasho-plugin.json).
files-terminal-server-unknown = Denne arbeidsserveren er ukjent.
files-terminal-daemon-old = gasho-daemon på denne arbeidsserveren er for gammel til å åpne en terminal. Oppdater gasho-daemon.
files-terminal-no-session = Denne økten finnes ikke på arbeidsserveren.
