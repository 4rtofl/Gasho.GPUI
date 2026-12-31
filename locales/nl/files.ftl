# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Bestanden
files-new = Nieuw bestand
files-new-tip = Een nieuw bestand in deze map maken
files-edit = Bewerken
files-edit-tip = Dit bestand bewerken
files-edit-read-only = Kan niet naar dit bestand schrijven (alleen-lezen)
files-stop-editing = Annuleren
files-save-tip = Opslaan (Ctrl+S, ⌘S)

## A new file

files-new-name = Naam van het nieuwe bestand (wordt in deze map gemaakt)
files-create = Maken
files-creating = Maken…
files-not-created = Kon het bestand niet maken.
files-name-missing = Voer een naam in voor het bestand.
files-name-spaces = Een bestandsnaam mag niet met een spatie beginnen of eindigen.
files-name-not-allowed = Deze naam kan niet worden gebruikt.
files-name-slash = Een naam mag geen / bevatten. Wil je het bestand in een andere map maken, open dan eerst die map.
files-name-control = Een bestandsnaam mag geen regeleinden of besturingstekens bevatten.
files-name-long = De bestandsnaam is te lang.

## The files of a folder

files-empty-folder = Deze map is leeg.
files-truncated = De eerste { $count } worden getoond, gesorteerd op naam.
files-read-at = Geladen om { $time }
files-outside = Buiten de map
files-outside-tip = Kan geen links openen die naar iets buiten de map van de sessie verwijzen.
files-broken-link = Verbroken link
files-cannot-open = Niet te openen
files-unsaved = Niet opgeslagen

## A file

files-changed = Gewijzigd: { $time }
files-lines = { $count ->
    [one] { $count } regel
   *[other] { $count } regels
}
files-crlf = Dit bestand gebruikt CRLF als regeleinde. Dat blijft zo bij het opslaan.
files-read-only = Alleen-lezen
files-unsaved-changes = Niet-opgeslagen wijzigingen
files-saved = Opgeslagen ({ $time })
files-view = Voorbeeld
files-source = Tekst
files-wrap = Terugloop
files-wrap-tip = Lange regels laten teruglopen
files-too-large = Dit bestand is te groot om te tonen ({ $size }). Tekst mag maximaal 1 MB zijn en afbeeldingen maximaal 5 MB.
files-not-text = Dit is geen tekstbestand (het is binair of de codering is geen UTF-8), dus het wordt niet getoond.
files-empty-file = Dit bestand is leeg.
files-encoding-auto = Automatisch
files-view-only = Alleen bekijken
files-view-only-tip = Alleen bestanden die goed als UTF-8 te lezen zijn, kun je bewerken en opslaan
files-crlf-view-only = Dit bestand heeft CRLF-regeleinden.
files-loading = Laden…
files-line-too-long = Een regel is te lang, dus de tekst wordt niet getoond. Klopt de codering niet, kies dan een andere in het veld hierboven.
files-not-text-in-encoding = Het bestand is niet als tekst te lezen en wordt daarom niet getoond. Probeer een andere codering in het veld hierboven.

## Saving a file

files-not-saved = Kon het bestand niet opslaan.
files-conflict = Dit bestand is gewijzigd sinds je begon met bewerken (misschien door Claude). Als je het overschrijft, gaan die wijzigingen verloren.
files-conflict-refused = Het bestand is niet opgeslagen. Het is gewijzigd sinds je begon met bewerken (misschien door Claude). Als je het overschrijft, gaan die wijzigingen verloren.
files-overwrite = Overschrijven
files-discard-and-reload = Bewerkingen weggooien en opnieuw laden
files-discard-and-reload-question = Je bewerkingen weggooien en het bestand laden zoals het nu is?
files-discard-question = Je niet-opgeslagen wijzigingen weggooien en stoppen met bewerken?
files-leave-title = Site verlaten?
files-leave-detail = Je wijzigingen worden mogelijk niet opgeslagen.
files-leave = Verlaten
files-view-not-kept = Kon niet opslaan hoe bestanden worden getoond. { $error }

## A picture

files-image-loading = Afbeelding laden…
files-image-format = Kan geen afbeeldingen van deze indeling tonen ({ $type }).
files-image-unreadable = Kon de gegevens van de afbeelding niet lezen.
files-image-not-decoded = Kon de afbeelding niet decoderen. { $error }
files-image-not-read = Kon dit niet als afbeelding lezen, dus het wordt niet getoond.
files-image-too-large = Deze afbeelding is te groot om te tonen ({ $size }). Afbeeldingen mogen maximaal 5 MB zijn.
files-image-previous = Vorige afbeelding (←)
files-image-next = Volgende afbeelding (→)
files-image-scale = Zoom
files-image-fit = Passend
files-image-fit-tip = Terug naar het formaat waarbij de hele afbeelding past

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Terug naar sessie
files-panel-width-not-kept = Kon de breedte van het paneel niet opslaan. { $error }
files-session-not-found = Deze sessie is niet te vinden. De sessie is beëindigd of gasho-daemon op { $name } is niet verbonden.
files-session-not-found-unnamed = Deze sessie is niet te vinden. De sessie is beëindigd of gasho-daemon op deze werkserver is niet verbonden.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Shell beëindigen
files-terminal-opening = Openen…
files-terminal-reopen = Heropenen
files-terminal-reconnecting = Opnieuw verbinden met de Gasho-server…
files-terminal-exited = De shell is beëindigd.
files-terminal-exited-code = De shell is beëindigd (afsluitcode { $code }).
files-terminal-exited-error = De terminal is beëindigd: { $error }
files-terminal-not-opened = Kon de terminal niet openen.
files-terminal-hub-old = Deze gasho-hub ondersteunt geen terminals. Werk gasho-hub bij.
files-terminal-not-permitted = { $plugin } heeft geen rechten om een terminal te openen (permissions in gasho-plugin.json).
files-terminal-server-unknown = Deze werkserver is niet bekend.
files-terminal-daemon-old = De gasho-daemon van deze werkserver is te oud om een terminal te openen. Werk gasho-daemon bij.
files-terminal-no-session = Deze sessie staat niet op de werkserver.
