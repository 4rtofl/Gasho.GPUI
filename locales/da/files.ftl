# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Filer
files-new = Ny fil
files-new-tip = Opret en ny fil i denne mappe
files-edit = Rediger
files-edit-tip = Rediger denne fil
files-edit-read-only = Kan ikke skrive til denne fil (skrivebeskyttet)
files-stop-editing = Annuller
files-save-tip = Gem (Ctrl+S, ⌘S)

## A new file

files-new-name = Navn på den nye fil (den oprettes i denne mappe)
files-create = Opret
files-creating = Opretter…
files-not-created = Kunne ikke oprette filen.
files-name-missing = Angiv et navn til filen.
files-name-spaces = Et filnavn må ikke starte eller slutte med et mellemrum.
files-name-not-allowed = Navnet kan ikke bruges.
files-name-slash = Et navn må ikke indeholde /. Hvis filen skal oprettes i en anden mappe, skal du åbne den mappe først.
files-name-control = Et filnavn må ikke indeholde linjeskift eller kontroltegn.
files-name-long = Filnavnet er for langt.

## The files of a folder

files-empty-folder = Denne mappe er tom.
files-truncated = Viser de første { $count }, sorteret efter navn.
files-read-at = Indlæst kl. { $time }
files-outside = Uden for mappen
files-outside-tip = Kan ikke åbne links til steder uden for sessionens mappe.
files-broken-link = Brudt link
files-cannot-open = Kan ikke åbnes
files-unsaved = Ikke gemt

## A file

files-changed = Opdateret { $time }
files-lines = { $count ->
    [one] { $count } linje
   *[other] { $count } linjer
}
files-crlf = Filens linjeskift er CRLF. De forbliver CRLF, når den gemmes.
files-read-only = Skrivebeskyttet
files-unsaved-changes = Ikke-gemte ændringer
files-saved = Gemt (kl. { $time })
files-view = Forhåndsvisning
files-source = Tekst
files-wrap = Ombryd
files-wrap-tip = Ombryd lange linjer
files-too-large = Filen er for stor til at blive vist ({ $size }). Tekst kan højst fylde 1 MB og billeder 5 MB.
files-not-text = Dette er ikke en tekstfil (den er binær, eller dens tegnkodning er ikke UTF-8), så den vises ikke.
files-empty-file = Denne fil er tom.
files-encoding-auto = Automatisk
files-view-only = Kun visning
files-view-only-tip = Kun filer, der læses korrekt som UTF-8, kan redigeres og gemmes
files-crlf-view-only = Denne fil har CRLF-linjeskift.
files-loading = Indlæser…
files-line-too-long = En linje er for lang, så teksten vises ikke. Hvis tegnkodningen er forkert, kan du vælge en anden i feltet ovenfor.
files-not-text-in-encoding = Filen kan ikke læses som tekst, så den vises ikke. Prøv at vælge en anden tegnkodning i feltet ovenfor.

## Saving a file

files-not-saved = Kunne ikke gemme filen.
files-conflict = Filen er ændret, siden du begyndte at redigere (måske af Claude). Hvis du overskriver den, går de ændringer tabt.
files-conflict-refused = Filen blev ikke gemt. Den er ændret, siden du begyndte at redigere (måske af Claude). Hvis du overskriver den, går de ændringer tabt.
files-overwrite = Overskriv
files-discard-and-reload = Kassér ændringer og genindlæs
files-discard-and-reload-question = Vil du kassere dine ændringer og indlæse filen, som den er nu?
files-discard-question = Vil du kassere de ændringer, der ikke er gemt, og stoppe med at redigere?
files-leave-title = Vil du forlade websitet?
files-leave-detail = De ændringer, du har foretaget, gemmes muligvis ikke.
files-leave = Forlad
files-view-not-kept = Kunne ikke gemme, hvordan filer vises. { $error }

## A picture

files-image-loading = Indlæser billedet…
files-image-format = Kan ikke vise billeder i dette format ({ $type }).
files-image-unreadable = Kunne ikke læse billedets data.
files-image-not-decoded = Kunne ikke afkode billedet. { $error }
files-image-not-read = Kunne ikke læse filen som et billede, så den vises ikke.
files-image-too-large = Billedet er for stort til at blive vist ({ $size }). Billeder kan højst fylde 5 MB.
files-image-previous = Forrige billede (←)
files-image-next = Næste billede (→)
files-image-scale = Zoom
files-image-fit = Tilpas
files-image-fit-tip = Tilbage til den størrelse, hvor hele billedet kan ses

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Tilbage til sessionen
files-panel-width-not-kept = Kunne ikke gemme panelets bredde. { $error }
files-session-not-found = Sessionen blev ikke fundet. Enten er den afsluttet, eller også er gasho-daemon på { $name } ikke forbundet.
files-session-not-found-unnamed = Sessionen blev ikke fundet. Enten er den afsluttet, eller også er gasho-daemon på denne arbejdsserver ikke forbundet.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Afslut shell
files-terminal-opening = Åbner…
files-terminal-reopen = Genåbn
files-terminal-reconnecting = Genopretter forbindelsen til Gasho-serveren…
files-terminal-exited = Shellen er afsluttet.
files-terminal-exited-code = Shellen er afsluttet (afslutningskode { $code }).
files-terminal-exited-error = Terminalen er afsluttet: { $error }
files-terminal-not-opened = Kunne ikke åbne terminalen.
files-terminal-hub-old = Denne gasho-hub understøtter ikke terminaler. Opdater gasho-hub.
files-terminal-not-permitted = { $plugin } har ikke tilladelse til at åbne en terminal (permissions i gasho-plugin.json).
files-terminal-server-unknown = Denne arbejdsserver er ukendt.
files-terminal-daemon-old = gasho-daemon på denne arbejdsserver er for gammel til at åbne en terminal. Opdater gasho-daemon.
files-terminal-no-session = Denne session er ikke på arbejdsserveren.
