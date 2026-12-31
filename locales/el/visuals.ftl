# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } δευτ.
visuals-minutes-seconds = { $minutes } λεπ. { $seconds } δευτ.
visuals-minutes = { $minutes } λεπ.
visuals-hours-minutes = { $hours } ώρ. { $minutes } λεπ.
visuals-hours = { $hours } ώρ.

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Εμφάνιση πίνακα
visuals-hide-table = Απόκρυψη πίνακα
visuals-copy-json = Αντιγραφή JSON
visuals-json-copied = Αντιγράφηκε
visuals-source = Πηγή:{ " " }
visuals-being-made = Προετοιμασία γραφήματος…
visuals-being-made-named = Προετοιμασία γραφήματος… ({ $name })
visuals-not-drawn = Δεν ήταν δυνατή η σχεδίαση του γραφήματος
visuals-not-drawn-named = Δεν ήταν δυνατή η σχεδίαση του γραφήματος ({ $name })
visuals-more-reasons = { $count } ακόμη
visuals-show-block = Εμφάνιση του αρχικού μπλοκ

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Δεν υπάρχουν δεδομένα
visuals-too-little-data = Δεν επαρκούν τα δεδομένα
visuals-total = Σύνολο
visuals-unit = στοιχεία
visuals-trend = Τάση
visuals-traffic = Επισκεψιμότητα
visuals-earnings = Έσοδα
visuals-last-range = σε διάστημα{ " " }
visuals-share-of-total = { $share } του συνόλου
visuals-point = Σημείο { $number }
visuals-nth = Σημείο { $number }
visuals-since-previous-period = έναντι προηγούμενης περιόδου
visuals-item = Στοιχείο
visuals-value = Τιμή
visuals-previous-value = Προηγούμενη
visuals-period = Περίοδος
visuals-share = Μερίδιο
visuals-date = Ημερομηνία
visuals-interval = Διάστημα
visuals-stage = Στάδιο
visuals-count = Πλήθος
visuals-of-previous-stage = Από το προηγούμενο
visuals-of-first-stage = Από το πρώτο
visuals-revenue-source = Πηγή
visuals-amount = Ποσό
visuals-since-previous = Έναντι προηγούμενης
visuals-open = Άνοιγ.
visuals-high = Υψηλ.
visuals-low = Χαμ.
visuals-close = Κλείσ.
visuals-volume = Όγκος
visuals-conversion = συνολική μετατροπή
visuals-biggest-drop = Μεγαλύτερη πτώση:{ " " }
visuals-to-next-stage = Προς το επόμενο

## A chart of the prices of a stock

visuals-candles-no-price = Δεν υπάρχουν δεδομένα
visuals-candles-as-of = Στις { $date }
visuals-candles-volume = { " " }· Όγκος { $volume }
visuals-candles-waiting = Αναμονή για δεδομένα
visuals-candles-no-readout = Δεν υπάρχουν δεδομένα OHLCV
visuals-candles-loading = Φόρτωση δεδομένων…
visuals-candles-error = Δεν είναι δυνατή η σχεδίαση του γραφήματος
visuals-candles-all = Όλα
visuals-candles-zoom = Κύλιση για ζουμ
visuals-candles-pan = Σύρσιμο για μετακίνηση
visuals-candles-reset = Διπλό κλικ για επαναφορά
visuals-candles-reset-zoom = Επαναφορά ζουμ

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Σύνολο { $total }
visuals-table-range = Ο πίνακας δείχνει το διάστημα «{ $range }» (άλλα: { $others })
visuals-table-latest = Μόνο τα { $shown } πιο πρόσφατα από { $count } σημεία
visuals-table-range-latest = Ο πίνακας δείχνει το διάστημα «{ $range }» (άλλα: { $others }), μόνο τα { $shown } πιο πρόσφατα από { $count } σημεία
visuals-table-days = { $from } – { $to }: σύνολο { $total }, δραστηριότητα σε { $count ->
    [one] { $count } ημέρα
   *[other] { $count } ημέρες
} (ο πίνακας δείχνει τις { $top } κορυφαίες ημέρες)
visuals-table-tab = Ο πίνακας δείχνει: «{ $range }»
visuals-table-earnings = { $period }: σύνολο { $total }
visuals-table-earnings-previous = { $period }: σύνολο { $total } (προηγούμενη περίοδος: { $previous })
visuals-table-bars = Ο πίνακας δείχνει τις { $shown } πιο πρόσφατες από { $count } ράβδους

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Αναζήτηση γραμμών…
visuals-rows-count = { $count ->
    [one] { $count } γραμμή
   *[other] { $count } γραμμές
}
visuals-rows-selected = Επιλεγμένες: { $count }
visuals-rows-clear-selection = Αποεπιλογή
visuals-rows-default-order = Ταξινόμηση: προεπιλεγμένη σειρά
visuals-rows-sort-by = Ταξινόμηση: { $column }
visuals-rows-no-results = Κανένα αποτέλεσμα
visuals-rows-empty = Δεν υπάρχει ακόμη τίποτα εδώ.
visuals-rows-no-matches = Καμία γραμμή δεν ταιριάζει με «{ $query }».
visuals-rows-clear-search = Καθαρισμός αναζήτησης
visuals-rows-showing = Εμφανίζονται { $shown } από { $total }
visuals-rows-show-more = Εμφάνιση { $count } ακόμη

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Απαιτείται συμβολοσειρά.
visuals-check-text = Πρέπει να είναι μη κενή συμβολοσειρά.
visuals-check-number-missing = Απαιτείται αριθμός.
visuals-check-number = Πρέπει να είναι αριθμός.
visuals-check-number-quoted = Αυτός ο αριθμός είναι γραμμένος ως συμβολοσειρά. Αφαιρέστε τα εισαγωγικά.
visuals-check-number-from-zero = Πρέπει να είναι αριθμός ίσος με 0 ή μεγαλύτερος.
visuals-check-amount = Πρέπει να είναι 0 ή μεγαλύτερο.
visuals-check-negative = Δεν επιτρέπονται αρνητικές τιμές.
visuals-check-text-or-number = Πρέπει να είναι συμβολοσειρά ή αριθμός.
visuals-check-flag = Πρέπει να είναι true ή false.
visuals-check-list-missing = Απαιτείται array.
visuals-check-list = Πρέπει να είναι array.
visuals-check-list-short = { $count ->
    [one] Χρειάζεται τουλάχιστον { $count } στοιχείο.
   *[other] Χρειάζονται τουλάχιστον { $count } στοιχεία.
}
visuals-check-numbers = Πρέπει να είναι array αριθμών.
visuals-check-texts = Πρέπει να είναι array συμβολοσειρών.
visuals-check-object = Πρέπει να είναι αντικείμενο.
visuals-check-shape = Πρέπει να γραφτεί ως { $shape }.
visuals-check-one-of = Πρέπει να είναι ένα από τα εξής: { $values }.
visuals-check-unit = Πρέπει να είναι συμβολοσειρά έως 8 χαρακτήρων.
visuals-check-currency = Πρέπει να είναι κωδικός ISO 4217 τριών γραμμάτων, όπως JPY ή USD.
visuals-check-currency-unused = Το νόμισμα δεν χρησιμοποιείται, επειδή το style δεν είναι currency.
visuals-check-digits = Πρέπει να είναι ακέραιος, 0–6.
visuals-check-sorted = Ταξινομήθηκε κατά ημερομηνία.
visuals-check-same-date = { $count ->
    [one] { $count } ημερομηνία επαναλαμβανόταν, οπότε κρατήθηκε η τελευταία εμφάνισή της.
   *[other] { $count } ημερομηνίες επαναλαμβάνονταν, οπότε κρατήθηκε η τελευταία εμφάνισή τους.
}
visuals-check-trend-short = Η μικρή γραμμή δεν σχεδιάζεται, επειδή οι αριθμοί είναι λιγότεροι από { $count }.
visuals-check-trend-labels = Πρέπει να έχει τόσα στοιχεία όσα και το trend.
visuals-check-trend-missing = Απαιτείται array αριθμών για την τάση.
visuals-check-bad-metric = Το «{ $name }» μοιάζει με δείκτη που χειροτερεύει όταν αυξάνεται. Αν ισχύει, ορίστε "goodWhen": "down".
visuals-check-bad-amount = Το «{ $name }» μοιάζει με ποσότητα που χειροτερεύει όταν αυξάνεται. Αν ισχύει, ορίστε "goodWhen": "down".
visuals-check-bad-money = Το «{ $name }» μοιάζει με χρηματικό ποσό που είναι χειρότερο όταν αυξάνεται. Αν ισχύει, ορίστε "goodWhen": "down".
visuals-check-too-many = Μπορούν να είναι έως 8, ώστε να μην επαναλαμβάνεται κανένα χρώμα. Συγκεντρώστε τα μικρά στα «Άλλα».
visuals-check-many-stats = Υπάρχουν { $count }. Από 5 και πάνω διαβάζονται πιο εύκολα σε πίνακα.
visuals-check-many-series = Περισσότερες από 5 σειρές δύσκολα ξεχωρίζουν από το χρώμα.
visuals-check-many-channels = Περισσότερες από 5 πηγές δύσκολα ξεχωρίζουν από το χρώμα.
visuals-check-many-bars = Υπάρχουν { $count } στοιχεία. Με περισσότερα από 24, ορισμένες ετικέτες κάτω από το γράφημα παραλείπονται.
visuals-check-many-slices = Υπάρχουν { $count } στοιχεία. Οι γωνίες 6 ή περισσότερων δύσκολα ξεχωρίζουν, οπότε το bar-chart είναι καλύτερη επιλογή.
visuals-check-many-ranges = Τα κουμπιά για 5 ή περισσότερα διαστήματα δεν χωρούν σε στενή οθόνη.
visuals-check-many-points = Υπάρχουν { $count } σημεία. Το μέγιστο είναι { $most }.
visuals-check-key-twice = Το κλειδί «{ $key }» χρησιμοποιείται δύο φορές.
visuals-check-no-value = Σχεδιάζεται ως 0, επειδή δεν υπάρχει τιμή.
visuals-check-no-series = Αυτό το κλειδί δεν υπάρχει στο series, οπότε δεν σχεδιάζεται.
visuals-check-negative-bars = { $count ->
    [one] Υπάρχει { $count } αρνητική τιμή.
   *[other] Υπάρχουν { $count } αρνητικές τιμές.
} Ένα ραβδόγραμμα τις σχεδιάζει ως 0, οπότε δείξτε τις αυξομειώσεις με κείμενο ή πίνακα.
visuals-check-negative-as-zero = Οι αρνητικές τιμές σχεδιάζονται ως 0.
visuals-check-one-slice = Υπάρχει μόνο 1 στοιχείο. Για να δείξετε μερίδιο, προσθέστε και το υπόλοιπο ως στοιχείο.
visuals-check-total-zero = Δεν είναι δυνατή η σχεδίαση, επειδή το σύνολο είναι 0.
visuals-check-more-than-before = Είναι περισσότερα από το προηγούμενο στάδιο ({ $stage }), οπότε το ποσοστό απωλειών είναι αρνητικό. Αν δεν μειώνεται σε κάθε στάδιο, το bar-chart είναι καλύτερη επιλογή.
visuals-check-ranges = Πρέπει να γραφτεί ως { "{" } "<διάστημα>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = Το «{ $range }» δεν υπάρχει στο ranges, οπότε εμφανίζεται το πρώτο διάστημα.
visuals-check-point = Πρέπει να γραφτεί ως { "{" } "label", "values": { "{" } "<id>": αριθμός { "}" } { "}" }.
visuals-check-heatmap-unit = Τα tooltip διαβάζονται πιο εύκολα όταν το unit λέει τι μετριέται, όπως «commit» ή «συνεδρίες».
visuals-check-heatmap-long = Σχεδιάζονται μόνο οι 53 πιο πρόσφατες εβδομάδες.
visuals-check-heatmap-short = Σε λιγότερο από 2 εβδομάδες δεν φαίνεται κάποιο μοτίβο. Το bar-chart είναι καλύτερη επιλογή.
visuals-check-candle = Το υψηλό είναι κάτω από το άνοιγμα ή το κλείσιμο, ή το χαμηλό είναι πάνω από κάποιο από αυτά.
visuals-check-more-candles = { $count ->
    [one] Και σε { $count } ακόμη ράβδο οι τιμές δεν συμφωνούν μεταξύ τους.
   *[other] Και σε { $count } ακόμη ράβδους οι τιμές δεν συμφωνούν μεταξύ τους.
}
visuals-check-many-columns = Μπορούν να υπάρχουν έως { $count } στήλες.
visuals-check-many-rows = Μπορούν να υπάρχουν έως { $count } γραμμές.
visuals-check-many-cells = Υπάρχουν { $count } κελιά. Το μέγιστο είναι { $most }.
visuals-check-format-unused = Το format δεν χρησιμοποιείται, επειδή η στήλη δεν είναι number ή sparkline.
visuals-check-good-when-unused = Το goodWhen δεν χρησιμοποιείται, επειδή η στήλη δεν είναι delta.
visuals-check-no-column = Αυτό το κλειδί δεν υπάρχει στο columns, οπότε δεν εμφανίζεται.
visuals-check-no-sort-column = Το «{ $key }» δεν υπάρχει στο columns, οπότε οι γραμμές δεν ταξινομούνται.
visuals-check-sort-sparkline = Δεν είναι δυνατή η ταξινόμηση κατά στήλη sparkline.
visuals-check-json-too-large = Το JSON ξεπερνά τα { $size } KB. Χρησιμοποιήστε λιγότερα σημεία ή ομαδοποιήστε τα.
visuals-check-json = Δεν είναι δυνατή η ανάγνωση ως JSON: { $error }
visuals-check-json-trailing-comma = Δεν είναι δυνατή η ανάγνωση ως JSON. Αφαιρέστε το «,» μετά το τελευταίο στοιχείο.
visuals-check-json-comment = Δεν είναι δυνατή η ανάγνωση ως JSON. Το JSON δεν μπορεί να έχει σχόλια.
visuals-check-json-object = Πρέπει να είναι αντικείμενο JSON ({ "{" } … { "}" }).
visuals-check-no-component = Απαιτείται το όνομα ενός στοιχείου γραφήματος ({ $names }).
visuals-check-unknown-component = Δεν υπάρχει στοιχείο γραφήματος «{ $component }» ({ $names }).
visuals-check-live-line-chart = { $component }: δεν μπορεί να χρησιμοποιηθεί σε απάντηση, επειδή χρειάζεται πηγή που στέλνει συνεχώς δεδομένα (θα σχεδιαστεί χωριστά, στο στάδιο 3). Για παλαιότερα δεδομένα χρησιμοποιήστε το interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: χρησιμεύει για ανανέωση με τράβηγμα προς τα κάτω, όχι για εμφάνιση δεδομένων.
visuals-check-version = Η έκδοση της μορφής είναι 1.
visuals-check-title = Με τίτλο (title), φαίνεται τι δείχνει το γράφημα χωρίς να διαβαστεί το κείμενο.
visuals-check-source = Με την πηγή (source) των αριθμών, όσοι διαβάζουν μπορούν να τους ελέγξουν.
visuals-check-key-unused = Αυτό το στοιχείο γραφήματος δεν το χρησιμοποιεί, οπότε αγνοείται.
