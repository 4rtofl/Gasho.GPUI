# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Soubory
files-new = Nový soubor
files-new-tip = Vytvořit v této složce nový soubor
files-edit = Upravit
files-edit-tip = Upravit tento soubor
files-edit-read-only = Do tohoto souboru nelze zapisovat (jen pro čtení)
files-stop-editing = Zrušit
files-save-tip = Uložit (Ctrl+S, ⌘S)

## A new file

files-new-name = Název nového souboru (vytvoří se v této složce)
files-create = Vytvořit
files-creating = Vytváří se…
files-not-created = Soubor se nepodařilo vytvořit.
files-name-missing = Zadejte název souboru.
files-name-spaces = Název souboru nesmí začínat ani končit mezerou.
files-name-not-allowed = Tento název nelze použít.
files-name-slash = V názvu nelze použít /. Chcete-li soubor vytvořit v jiné složce, nejdřív ji otevřete.
files-name-control = V názvu souboru nelze použít konce řádků ani řídicí znaky.
files-name-long = Název souboru je příliš dlouhý.

## The files of a folder

files-empty-folder = Tato složka je prázdná.
files-truncated = Zobrazuje se prvních { $count } položek podle názvu.
files-read-at = Načteno: { $time }
files-outside = Mimo složku
files-outside-tip = Odkazy vedoucí mimo složku relace nelze otevřít.
files-broken-link = Neplatný odkaz
files-cannot-open = Nelze otevřít
files-unsaved = Neuloženo

## A file

files-changed = Změněno { $time }
files-lines = { $count ->
    [one] { $count } řádek
    [few] { $count } řádky
   *[other] { $count } řádků
}
files-crlf = Tento soubor má konce řádků CRLF. Zůstanou CRLF i po uložení.
files-read-only = Jen pro čtení
files-unsaved-changes = Neuložené změny
files-saved = Uloženo ({ $time })
files-view = Náhled
files-source = Text
files-wrap = Zalamovat
files-wrap-tip = Zalamovat dlouhé řádky
files-too-large = Tento soubor je na zobrazení příliš velký ({ $size }). Text může mít nejvýše 1 MB a obrázky 5 MB.
files-not-text = Toto není textový soubor (je binární nebo jeho kódování není UTF-8), takže se nezobrazuje.
files-empty-file = Tento soubor je prázdný.
files-encoding-auto = Automaticky
files-view-only = Jen pro čtení
files-view-only-tip = Upravovat a ukládat lze jen soubory, které se správně čtou jako UTF-8
files-crlf-view-only = Tento soubor má konce řádků CRLF.
files-loading = Načítá se…
files-line-too-long = Řádek je příliš dlouhý, proto se text nezobrazuje. Pokud je kódování špatně, vyberte v poli nahoře jiné.
files-not-text-in-encoding = Soubor nelze přečíst jako text, proto se nezobrazuje. Zkuste v poli nahoře vybrat jiné kódování.

## Saving a file

files-not-saved = Soubor se nepodařilo uložit.
files-conflict = Tento soubor se od začátku vašich úprav změnil (mohl ho změnit Claude). Pokud ho přepíšete, tyto změny se ztratí.
files-conflict-refused = Soubor nebyl uložen. Od začátku vašich úprav se změnil (mohl ho změnit Claude). Pokud ho přepíšete, tyto změny se ztratí.
files-overwrite = Přepsat
files-discard-and-reload = Zahodit úpravy a načíst znovu
files-discard-and-reload-question = Zahodit úpravy a načíst soubor v aktuální podobě?
files-discard-question = Zahodit neuložené změny a ukončit úpravy?
files-leave-title = Opustit web?
files-leave-detail = Provedené změny se možná neuloží.
files-leave = Opustit
files-view-not-kept = Způsob zobrazení souborů se nepodařilo uložit. { $error }

## A picture

files-image-loading = Načítá se obrázek…
files-image-format = Obrázky v tomto formátu nelze zobrazit ({ $type }).
files-image-unreadable = Data obrázku se nepodařilo přečíst.
files-image-not-decoded = Obrázek se nepodařilo dekódovat. { $error }
files-image-not-read = Soubor se nepodařilo přečíst jako obrázek, takže se nezobrazuje.
files-image-too-large = Tento obrázek je na zobrazení příliš velký ({ $size }). Obrázky mohou mít nejvýše 5 MB.
files-image-previous = Předchozí obrázek (←)
files-image-next = Další obrázek (→)
files-image-scale = Zvětšení
files-image-fit = Přizpůsobit
files-image-fit-tip = Vrátit velikost, při které je vidět celý obrázek

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Zpět do relace
files-panel-width-not-kept = Šířku panelu se nepodařilo uložit. { $error }
files-session-not-found = Tuto relaci nelze najít. Buď skončila, nebo gasho-daemon na pracovním serveru { $name } není připojený.
files-session-not-found-unnamed = Tuto relaci nelze najít. Buď skončila, nebo gasho-daemon na tomto pracovním serveru není připojený.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminál
files-terminal-end = Ukončit shell
files-terminal-opening = Otevírá se…
files-terminal-reopen = Znovu otevřít
files-terminal-reconnecting = Obnovuje se spojení se serverem Gasho…
files-terminal-exited = Shell skončil.
files-terminal-exited-code = Shell skončil (návratový kód { $code }).
files-terminal-exited-error = Terminál skončil: { $error }
files-terminal-not-opened = Terminál se nepodařilo otevřít.
files-terminal-hub-old = Tento gasho-hub nepodporuje terminály. Aktualizujte gasho-hub.
files-terminal-not-permitted = Plugin { $plugin } nemá oprávnění otevřít terminál (permissions v gasho-plugin.json).
files-terminal-server-unknown = Tento pracovní server není známý.
files-terminal-daemon-old = gasho-daemon na tomto pracovním serveru je na otevření terminálu příliš starý. Aktualizujte gasho-daemon.
files-terminal-no-session = Tato relace na pracovním serveru není.
