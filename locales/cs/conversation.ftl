# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count ->
    [one] { $count } volání nástroje
    [few] { $count } volání nástrojů
   *[other] { $count } volání nástrojů
}
conversation-tool-input = Vstup
conversation-tool-result = { $count ->
    [one] Výsledek ({ $count } znak)
    [few] Výsledek ({ $count } znaky)
   *[other] Výsledek ({ $count } znaků)
}
conversation-tool-error = { $count ->
    [one] Chyba ({ $count } znak)
    [few] Chyba ({ $count } znaky)
   *[other] Chyba ({ $count } znaků)
}
conversation-tool-result-label = Výsledek
conversation-tool-no-result = (Zatím žádný)
conversation-tool-no-output = (Žádný výstup)
conversation-tool-failed = Chyba
conversation-tools-failed = { $count ->
    [one] { $count } chyba
    [few] { $count } chyby
   *[other] { $count } chyb
}
conversation-subagent = Subagent
conversation-copy = Kopírovat
conversation-copied = Zkopírováno

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Pracovní server je offline, takže konverzaci nelze načíst. Načte se, až se server připojí.
conversation-not-loaded = Konverzaci se nepodařilo načíst: { $error }
conversation-empty = Zatím žádné zprávy
conversation-loading-older = Načítají se starší zprávy…

## Lines of the conversation

conversation-unreadable = Tento řádek nelze zobrazit
conversation-interrupted = Přerušeno
conversation-summarized = Konverzace byla shrnuta
conversation-link-disabled = Odkaz byl z bezpečnostních důvodů vypnut

## What the person sent

conversation-sent = Odeslané zprávy
conversation-image = Obrázek
conversation-pending-command = Čeká na spuštění (po dokončení práce)
conversation-pending-running = Probíhá…
conversation-pending-message = Čeká na odeslání (po dokončení práce)
conversation-pending-step = Čeká na odeslání (po aktuálním kroku)

## Files and images

conversation-press-to-show = { $name } (kliknutím zobrazíte)
conversation-press-to-save = { $name } (kliknutím uložíte)
conversation-press-to-enlarge = { $name } (kliknutím zvětšíte)
conversation-files-offline = Pracovní server je offline, takže soubory nelze uložit.
conversation-media-offline = Pracovní server je offline, takže obrázky a videa nelze zobrazit.
conversation-media-files-offline = Pracovní server je offline, takže obrázky a videa nelze zobrazit a soubory nelze uložit.
conversation-files-not-sent = Odeslání se nezdařilo: { $error }
conversation-no-reason = (důvod nebyl zaznamenán)
conversation-image-named = Obrázek: { $name }
conversation-image-unsupported = { $name }: Tento formát nelze zobrazit ({ $type })
conversation-image-missing = { $name }: Nelze zobrazit (soubor mohl být smazán nebo přesunut)
conversation-type-unknown = neznámý typ

## An image over the whole window

conversation-viewer-previous = Předchozí (←)
conversation-viewer-next = Další (→)
conversation-viewer-unsupported = Tento formát nelze zobrazit ({ $type })
conversation-viewer-missing = Nelze zobrazit (soubor mohl být smazán nebo přesunut)
conversation-viewer-unreadable = Obrázek se nepodařilo přečíst. Soubor už možná neexistuje nebo pracovní server není připojený.
conversation-viewer-scale = Zvětšení
conversation-viewer-fit = Přizpůsobit
conversation-viewer-fit-tip = Přizpůsobit tak, aby byl vidět celý obrázek
