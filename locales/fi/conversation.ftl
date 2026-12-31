# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count ->
    [one] { $count } työkalukutsu
   *[other] { $count } työkalukutsua
}
conversation-tool-input = Syöte
conversation-tool-result = { $count ->
    [one] Tulos ({ $count } merkki)
   *[other] Tulos ({ $count } merkkiä)
}
conversation-tool-error = { $count ->
    [one] Virhe ({ $count } merkki)
   *[other] Virhe ({ $count } merkkiä)
}
conversation-tool-result-label = Tulos
conversation-tool-no-result = (Ei vielä)
conversation-tool-no-output = (Ei tulostetta)
conversation-tool-failed = Virhe
conversation-tools-failed = { $count ->
    [one] { $count } virhe
   *[other] { $count } virhettä
}
conversation-subagent = Aliagentti
conversation-copy = Kopioi
conversation-copied = Kopioitu

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Työpalvelin ”{ $server }” on offline-tilassa. Loput ladataan, kun se on yhteydessä.
conversation-not-loaded = Keskustelun lataus ei onnistunut: { $error }
conversation-empty = Ei vielä viestejä
conversation-loading-older = Ladataan aiempia viestejä…

## Lines of the conversation

conversation-unreadable = Tätä riviä ei voi näyttää
conversation-interrupted = Keskeytetty
conversation-summarized = Keskustelu tiivistettiin
conversation-link-disabled = Linkki estettiin turvallisuussyistä

## What the person sent

conversation-sent = Lähettämäsi viestit
conversation-image = Kuva
conversation-pending-command = Odottaa suoritusta (kun työ on valmis)
conversation-pending-running = Suoritetaan…
conversation-pending-message = Odottaa lähetystä (kun työ on valmis)
conversation-pending-step = Odottaa lähetystä (nykyisen vaiheen jälkeen)

## Files and images

conversation-press-to-show = { $name } (näytä napsauttamalla)
conversation-press-to-save = { $name } (tallenna napsauttamalla)
conversation-press-to-enlarge = { $name } (suurenna napsauttamalla)
conversation-files-offline = Työpalvelin on offline-tilassa, joten tiedostoja ei voi tallentaa.
conversation-media-offline = Työpalvelin on offline-tilassa, joten kuvia ja videoita ei voi näyttää.
conversation-media-files-offline = Työpalvelin on offline-tilassa, joten kuvia ja videoita ei voi näyttää eikä tiedostoja tallentaa.
conversation-files-not-sent = Lähetys ei onnistunut: { $error }
conversation-no-reason = (syytä ei tallennettu)
conversation-image-named = Kuva: { $name }
conversation-image-unsupported = { $name }: Tätä muotoa ei voi näyttää ({ $type })
conversation-image-missing = { $name }: Ei voi näyttää (tiedosto on ehkä poistettu tai siirretty)
conversation-type-unknown = tuntematon tyyppi

## An image over the whole window

conversation-viewer-previous = Edellinen (←)
conversation-viewer-next = Seuraava (→)
conversation-viewer-unsupported = Tätä muotoa ei voi näyttää ({ $type })
conversation-viewer-missing = Ei voi näyttää (tiedosto on ehkä poistettu tai siirretty)
conversation-viewer-unreadable = Kuvan luku ei onnistunut. Tiedosto on ehkä kadonnut, tai työpalvelin ei ehkä ole yhteydessä.
conversation-viewer-scale = Zoomaus
conversation-viewer-fit = Sovita
conversation-viewer-fit-tip = Sovita koko kuva näkyviin
conversation-subtasks = Delegoitu työ
conversation-subtask-open = Avaa
conversation-subtask-stop = Pysäytä
conversation-subtask-stopping = Pysäytetään…
conversation-subtask-stop-tip = Keskeyttää tämän työn. Keskustelu säilyy, ja voit avata sen myöhemmin
conversation-subtask-not-stopped = Ei voitu pysäyttää
conversation-subtask-full = Avaa koko näytössä
conversation-subtasks-given = Annettuja tehtäviä: { $count }
conversation-subtask-working = Työskentelee
conversation-subtask-done = Valmis
conversation-subtask-stopped = Pysäytetty
conversation-subtask-unfinished = Ei valmistunut
conversation-subtask-not-started = Ei voitu käynnistää: { $error }
conversation-subtasks-used = Tehtäviä saaneet agentit
conversation-subtasks-more = { $count } lisää
