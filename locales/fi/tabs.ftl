# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] { $count } keskustelu on auki Gashon ulkopuolella
   *[other] { $count } keskustelua on auki Gashon ulkopuolella
}
tabs-outside-move = Siirrä Gashoon

## The tabs

tabs-header-hide = Piilota yläpalkki
tabs-header-show = Näytä yläpalkki
tabs-launch = Käynnistä uusi istunto tässä worktreessä
tabs-delete-asks = Poista…
tabs-session-of-account = { $session } ({ $account })
tabs-account = Tili: { $account }
tabs-background = { $count ->
    [one] { $count } tehtävä käynnissä taustalla
   *[other] { $count } tehtävää käynnissä taustalla
}
tabs-order-not-saved = Välilehtien järjestyksen tallennus ei onnistunut. { $error }
tabs-not-pinned = Välilehden kiinnitys ei onnistunut.
tabs-not-unpinned = Kiinnityksen poisto ei onnistunut.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Avaa aiempi keskustelu uudelleen
tabs-history = Aiemmat keskustelut
tabs-history-agent-account = Agentin { $agent } tili
tabs-history-own-account = Sama kuin aiemmin
tabs-history-loading = Ladataan…
tabs-history-untitled = (Nimetön keskustelu)
tabs-history-empty = Ei uudelleen avattavia keskusteluja.
tabs-history-open = Avaa

## The header

tabs-home = Etusivu
tabs-session-account = Tämän istunnon tili (ei oletus)
tabs-session-api = Tämän istunnon API-yhteys ({ $model })
tabs-header-account = Tili: { $account }
tabs-files = Tiedostot
tabs-files-tip = Avaa tämän istunnon kansion tiedostot
tabs-last-active = Viimeksi aktiivinen { $ago }
tabs-cost = Hinta { $cost } $

## The session's repositories and branches, in the header

tabs-repos = Useita repoja…
tabs-repos-tip = Valitse GitHubissa avattava repo
tabs-repos-count = Repot ({ $count })
tabs-repo-on-github = Avaa GitHubissa
tabs-repo-without-github = Ei GitHubissa
tabs-repo-without-github-tip = Sillä ei ole GitHub-etärepoa (origin)
tabs-branches = Haarat…
tabs-branches-tip = Avaa haarakaavio ja vaihda repojen välillä
tabs-branch-tip = Avaa haarakaavio
tabs-branch-on-github = Avaa GitHubissa

tabs-island-more = Lisäosien paneelit
tabs-island-close = Pienennä yläpalkki
