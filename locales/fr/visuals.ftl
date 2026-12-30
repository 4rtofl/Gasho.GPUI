# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } s
visuals-minutes-seconds = { $minutes } min { $seconds } s
visuals-minutes = { $minutes } min
visuals-hours-minutes = { $hours } h { $minutes } min
visuals-hours = { $hours } h

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Afficher le tableau
visuals-hide-table = Masquer le tableau
visuals-copy-json = Copier le JSON
visuals-json-copied = Copié
visuals-source = Source :{ " " }
visuals-being-made = Préparation d’un graphique…
visuals-being-made-named = Préparation d’un graphique… ({ $name })
visuals-not-drawn = Impossible de tracer le graphique
visuals-not-drawn-named = Impossible de tracer le graphique ({ $name })
visuals-more-reasons = { $count } de plus
visuals-show-block = Afficher le bloc d’origine

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Aucune donnée
visuals-too-little-data = Données insuffisantes
visuals-total = Total
visuals-unit = éléments
visuals-trend = Tendance
visuals-traffic = Trafic
visuals-earnings = Revenus
visuals-last-range = sur{ " " }
visuals-share-of-total = { $share } du total
visuals-point = Point { $number }
visuals-nth = Point { $number }
visuals-since-previous-period = vs période précédente
visuals-item = Élément
visuals-value = Valeur
visuals-previous-value = Précédente
visuals-period = Période
visuals-share = Part
visuals-date = Date
visuals-interval = Intervalle
visuals-stage = Étape
visuals-count = Nombre
visuals-of-previous-stage = De la précédente
visuals-of-first-stage = De la première
visuals-revenue-source = Source
visuals-amount = Montant
visuals-since-previous = Vs précédente
visuals-open = Ouv.
visuals-high = Haut
visuals-low = Bas
visuals-close = Clôt.
visuals-volume = Volume
visuals-conversion = de conversion globale
visuals-biggest-drop = Plus forte perte :{ " " }
visuals-to-next-stage = Vers l’étape suivante

## A chart of the prices of a stock

visuals-candles-no-price = Aucune donnée
visuals-candles-as-of = Au { $date }
visuals-candles-volume = { " " }· Vol. { $volume }
visuals-candles-waiting = En attente de données
visuals-candles-no-readout = Aucune donnée OHLCV
visuals-candles-loading = Chargement des données…
visuals-candles-error = Impossible de tracer le graphique
visuals-candles-all = Tout
visuals-candles-zoom = Molette : zoomer
visuals-candles-pan = Glisser : déplacer
visuals-candles-reset = Double-clic : réinitialiser
visuals-candles-reset-zoom = Réinitialiser le zoom

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Total { $total }
visuals-table-range = Le tableau montre la période « { $range } » (autres : { $others })
visuals-table-latest = Uniquement les { $shown } derniers points sur { $count }
visuals-table-range-latest = Le tableau montre la période « { $range } » (autres : { $others }), uniquement les { $shown } derniers points sur { $count }
visuals-table-days = { $from } – { $to } : total { $total }, activité sur { $count ->
    [one] { $count } jour
   *[other] { $count } jours
} (le tableau montre les { $top } jours les plus actifs)
visuals-table-tab = Le tableau montre « { $range } »
visuals-table-earnings = { $period } : total { $total }
visuals-table-earnings-previous = { $period } : total { $total } (période précédente : { $previous })
visuals-table-bars = Le tableau montre les { $shown } dernières barres sur { $count }

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Rechercher des lignes…
visuals-rows-count = { $count ->
    [one] { $count } ligne
   *[other] { $count } lignes
}
visuals-rows-selected = { $count ->
    [one] { $count } sélectionnée
   *[other] { $count } sélectionnées
}
visuals-rows-clear-selection = Désélectionner
visuals-rows-default-order = Tri : ordre par défaut
visuals-rows-sort-by = Tri : { $column }
visuals-rows-no-results = Aucun résultat
visuals-rows-empty = Il n’y a encore rien ici.
visuals-rows-no-matches = Aucune ligne ne correspond à « { $query } ».
visuals-rows-clear-search = Effacer la recherche
visuals-rows-showing = { $shown } sur { $total } affichées
visuals-rows-show-more = Afficher { $count } de plus

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Une chaîne est requise.
visuals-check-text = Doit être une chaîne non vide.
visuals-check-number-missing = Un nombre est requis.
visuals-check-number = Doit être un nombre.
visuals-check-number-quoted = Ce nombre est écrit sous forme de chaîne. Retirez les guillemets.
visuals-check-number-from-zero = Doit être un nombre supérieur ou égal à 0.
visuals-check-amount = Doit être supérieur ou égal à 0.
visuals-check-negative = Les valeurs négatives ne sont pas acceptées.
visuals-check-text-or-number = Doit être une chaîne ou un nombre.
visuals-check-flag = Doit être true ou false.
visuals-check-list-missing = Un tableau JSON est requis.
visuals-check-list = Doit être un tableau JSON.
visuals-check-list-short = { $count ->
    [one] Il faut au moins { $count } élément.
   *[other] Il faut au moins { $count } éléments.
}
visuals-check-numbers = Doit être un tableau JSON de nombres.
visuals-check-texts = Doit être un tableau JSON de chaînes.
visuals-check-object = Doit être un objet.
visuals-check-shape = Doit s’écrire { $shape }.
visuals-check-one-of = Doit être l’une de ces valeurs : { $values }.
visuals-check-unit = Doit être une chaîne de 8 caractères maximum.
visuals-check-currency = Doit être un code ISO 4217 à trois lettres, comme JPY ou USD.
visuals-check-currency-unused = La devise n’est pas utilisée, car style n’est pas currency.
visuals-check-digits = Doit être un nombre entier de 0 à 6.
visuals-check-sorted = Trié par date.
visuals-check-same-date = { $count ->
    [one] { $count } date était en double : la dernière occurrence a été conservée.
   *[other] { $count } dates étaient en double : les dernières occurrences ont été conservées.
}
visuals-check-trend-short = La petite courbe n’est pas tracée, car il y a moins de { $count } nombres.
visuals-check-trend-labels = Doit avoir autant d’éléments que trend.
visuals-check-trend-missing = Un tableau JSON de nombres est requis pour la tendance.
visuals-check-bad-metric = « { $name } » semble être un indicateur dont la hausse est défavorable. Si c’est le cas, indiquez "goodWhen": "down".
visuals-check-bad-amount = « { $name } » semble être une quantité dont la hausse est défavorable. Si c’est le cas, indiquez "goodWhen": "down".
visuals-check-bad-money = « { $name } » semble être un montant dont la hausse est défavorable. Si c’est le cas, indiquez "goodWhen": "down".
visuals-check-too-many = 8 au maximum, pour ne répéter aucune couleur. Regroupez les plus petits sous « Autres ».
visuals-check-many-stats = Il y en a { $count }. À partir de 5, un tableau est plus lisible.
visuals-check-many-series = Au-delà de 5 séries, les couleurs sont difficiles à distinguer.
visuals-check-many-channels = Au-delà de 5 sources, les couleurs sont difficiles à distinguer.
visuals-check-many-bars = Il y a { $count } éléments. Au-delà de 24, certaines étiquettes sous le graphique sont omises.
visuals-check-many-slices = Il y a { $count } éléments. À partir de 6, les angles sont difficiles à distinguer : préférez bar-chart.
visuals-check-many-ranges = À partir de 5 périodes, les boutons ne tiennent pas sur un écran étroit.
visuals-check-many-points = Il y a { $count } points. Le maximum est { $most }.
visuals-check-key-twice = La clé « { $key } » est utilisée deux fois.
visuals-check-no-value = Tracé comme 0, car il n’y a pas de valeur.
visuals-check-no-series = Cette clé n’est pas dans series : elle n’est pas tracée.
visuals-check-negative-bars = { $count ->
    [one] Il y a { $count } valeur négative.
   *[other] Il y a { $count } valeurs négatives.
} Un graphique à barres les trace comme 0 : montrez les hausses et les baisses dans le texte ou un tableau.
visuals-check-negative-as-zero = Les valeurs négatives sont tracées comme 0.
visuals-check-one-slice = Il n’y a qu’un élément. Pour montrer une part, faites du reste un élément aussi.
visuals-check-total-zero = Impossible à tracer, car le total est 0.
visuals-check-more-than-before = La valeur est plus élevée qu’à l’étape précédente ({ $stage }) : la part perdue est donc négative. Si les valeurs ne baissent pas à chaque étape, préférez bar-chart.
visuals-check-ranges = Doit s’écrire { "{" } "<période>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = « { $range } » n’est pas dans ranges : la première période est affichée.
visuals-check-point = Doit s’écrire { "{" } "label", "values": { "{" } "<id>": nombre { "}" } { "}" }.
visuals-check-heatmap-unit = Les infobulles sont plus lisibles quand unit indique ce qui est compté, comme « commits » ou « sessions ».
visuals-check-heatmap-long = Seules les 53 dernières semaines sont tracées.
visuals-check-heatmap-short = Sur moins de 2 semaines, aucune tendance n’est visible. Préférez bar-chart.
visuals-check-candle = Le plus haut est inférieur à l’ouverture ou à la clôture, ou le plus bas est supérieur à l’une des deux.
visuals-check-more-candles = { $count ->
    [one] Les cours de { $count } autre barre sont aussi incohérents.
   *[other] Les cours de { $count } autres barres sont aussi incohérents.
}
visuals-check-many-columns = { $count } colonnes au maximum.
visuals-check-many-rows = { $count } lignes au maximum.
visuals-check-many-cells = Il y a { $count } cellules. Le maximum est { $most }.
visuals-check-format-unused = format n’est pas utilisé, car ce n’est pas une colonne number ou sparkline.
visuals-check-good-when-unused = goodWhen n’est pas utilisé, car ce n’est pas une colonne delta.
visuals-check-no-column = Cette clé n’est pas dans columns : elle n’est pas affichée.
visuals-check-no-sort-column = « { $key } » n’est pas dans columns : les lignes ne sont pas triées.
visuals-check-sort-sparkline = Impossible de trier par une colonne sparkline.
visuals-check-json-too-large = Le JSON dépasse { $size } Ko. Utilisez moins de points, ou regroupez-les.
visuals-check-json = Impossible de lire le JSON : { $error }
visuals-check-json-trailing-comma = Impossible de lire le JSON. Retirez la « , » après le dernier élément.
visuals-check-json-comment = Impossible de lire le JSON. Le JSON n’accepte pas les commentaires.
visuals-check-json-object = Doit être un objet JSON ({ "{" } … { "}" }).
visuals-check-no-component = Le nom d’un composant est requis ({ $names }).
visuals-check-unknown-component = Il n’y a pas de composant « { $component } » ({ $names }).
visuals-check-live-line-chart = { $component } : inutilisable dans une réponse, car il lui faut une source qui envoie des données en continu (à concevoir séparément, à l’étape 3). Pour des données passées, utilisez interactive-area-chart.
visuals-check-pull-to-refresh = { $component } : sert à actualiser en tirant vers le bas, pas à montrer des données.
visuals-check-version = La version du format est 1.
visuals-check-title = Avec un titre (title), on comprend ce que montre le graphique sans lire le texte.
visuals-check-source = Avec la source des nombres (source), les lecteurs peuvent les vérifier.
visuals-check-key-unused = Ce composant n’utilise pas cet élément : il est ignoré.
