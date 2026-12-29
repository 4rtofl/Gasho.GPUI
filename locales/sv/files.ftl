# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Filer
files-new = Ny fil
files-new-tip = Skapa en ny fil i den här mappen
files-edit = Redigera
files-edit-tip = Redigera den här filen
files-edit-read-only = Det går inte att skriva till den här filen (skrivskyddad)
files-stop-editing = Avbryt
files-save-tip = Spara (Ctrl+S, ⌘S)

## A new file

files-new-name = Den nya filens namn (den skapas i den här mappen)
files-create = Skapa
files-creating = Skapar…
files-not-created = Kunde inte skapa filen.
files-name-missing = Ange ett namn på filen.
files-name-spaces = Filnamnet får inte börja eller sluta med blanksteg.
files-name-not-allowed = Det här namnet kan inte användas.
files-name-slash = Namnet får inte innehålla /. Om du vill skapa filen i en annan mapp öppnar du den mappen först.
files-name-control = Filnamnet får inte innehålla radbrytningar eller styrtecken.
files-name-long = Filnamnet är för långt.

## The files of a folder

files-empty-folder = Mappen är tom.
files-truncated = Visar de { $count } första, sorterade efter namn.
files-read-at = Laddades kl. { $time }
files-outside = Utanför mappen
files-outside-tip = Det går inte att öppna länkar som leder utanför sessionens mapp.
files-broken-link = Bruten länk
files-cannot-open = Kan inte öppnas
files-unsaved = Inte sparad

## A file

files-changed = Uppdaterades { $time }
files-lines = { $count ->
    [one] { $count } rad
   *[other] { $count } rader
}
files-crlf = Filens radbrytningar är CRLF. De förblir CRLF när filen sparas.
files-read-only = Skrivskyddad
files-unsaved-changes = Ändringar som inte har sparats
files-saved = Sparad ({ $time })
files-view = Förhandsvisning
files-source = Text
files-wrap = Radbryt
files-wrap-tip = Radbryt långa rader
files-too-large = Filen är för stor för att visas ({ $size }). Text får vara högst 1 MB och bilder högst 5 MB.
files-not-text = Det här är inte en textfil (den är binär eller har en annan teckenkodning än UTF-8), så den visas inte.
files-empty-file = Filen är tom.
files-encoding-auto = Automatisk
files-view-only = Endast visning
files-view-only-tip = Bara filer som läses korrekt som UTF-8 kan redigeras och sparas
files-crlf-view-only = Den här filen har CRLF-radbrytningar.
files-loading = Laddar…
files-line-too-long = En rad är för lång, så texten visas inte. Om teckenkodningen är fel kan du välja en annan i fältet ovanför.
files-not-text-in-encoding = Filen kan inte läsas som text, så den visas inte. Prova att välja en annan teckenkodning i fältet ovanför.

## Saving a file

files-not-saved = Kunde inte spara filen.
files-conflict = Filen har ändrats sedan du började redigera (det kan vara Claude som har ändrat den). Om du skriver över den går ändringarna förlorade.
files-conflict-refused = Filen sparades inte. Den har ändrats sedan du började redigera (det kan vara Claude som har ändrat den). Om du skriver över den går ändringarna förlorade.
files-overwrite = Skriv över
files-discard-and-reload = Förkasta redigeringar och ladda om
files-discard-and-reload-question = Vill du förkasta dina redigeringar och ladda filen som den är nu?
files-discard-question = Vill du förkasta dina osparade ändringar och sluta redigera?
files-leave-title = Vill du lämna webbplatsen?
files-leave-detail = Ändringar du har gjort kanske inte sparas.
files-leave = Lämna
files-view-not-kept = Kunde inte spara hur filer visas. { $error }

## A picture

files-image-loading = Laddar bilden…
files-image-format = Bilder i det här formatet kan inte visas ({ $type }).
files-image-unreadable = Kunde inte läsa bildens data.
files-image-not-decoded = Kunde inte avkoda bilden. { $error }
files-image-not-read = Filen kunde inte läsas som en bild, så den visas inte.
files-image-too-large = Bilden är för stor för att visas ({ $size }). Bilder får vara högst 5 MB.
files-image-previous = Föregående bild (←)
files-image-next = Nästa bild (→)
files-image-scale = Zoom
files-image-fit = Anpassa
files-image-fit-tip = Tillbaka till storleken där hela bilden syns

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Tillbaka till sessionen
files-panel-width-not-kept = Kunde inte spara panelens bredd. { $error }
files-session-not-found = Sessionen hittades inte. Den har avslutats, eller så är gasho-daemon på { $name } inte ansluten.
files-session-not-found-unnamed = Sessionen hittades inte. Den har avslutats, eller så är gasho-daemon på den här arbetsservern inte ansluten.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Avsluta shell
files-terminal-opening = Öppnar…
files-terminal-reopen = Öppna igen
files-terminal-reconnecting = Återansluter till Gasho-servern…
files-terminal-exited = Shell-processen har avslutats.
files-terminal-exited-code = Shell-processen har avslutats (slutkod { $code }).
files-terminal-exited-error = Terminalen har avslutats: { $error }
files-terminal-not-opened = Kunde inte öppna terminalen.
files-terminal-hub-old = Den här versionen av gasho-hub har inte stöd för terminaler. Uppdatera gasho-hub.
files-terminal-not-permitted = { $plugin } har inte behörighet att öppna en terminal (permissions i gasho-plugin.json).
files-terminal-server-unknown = Den här arbetsservern är okänd.
files-terminal-daemon-old = gasho-daemon på den här arbetsservern är för gammal för att öppna en terminal. Uppdatera gasho-daemon.
files-terminal-no-session = Den här sessionen finns inte på arbetsservern.
