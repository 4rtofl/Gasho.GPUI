# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 ώρες
usage-week = Εβδομάδα
usage-model-week = Εβδομάδα { $model }
usage-limit = Όριο
usage-span-minutes = { $count ->
    [one] { $count } λεπτό
   *[other] { $count } λεπτά
}
usage-span-hours = { $count ->
    [one] { $count } ώρα
   *[other] { $count } ώρες
}
usage-span-days = { $count ->
    [one] { $count } ημέρα
   *[other] { $count } ημέρες
}

## The limits' names where there is room

usage-five-hour-limit = Όριο 5 ωρών
usage-week-limit = Εβδομαδιαίο όριο
usage-week-limit-all = Εβδομαδιαίο όριο (όλα τα μοντέλα)
usage-week-limit-of = Εβδομαδιαίο όριο ({ $name })
usage-five-hour-limit-of = Όριο 5 ωρών ({ $name })
usage-plan-limit = Όριο χρήσης
usage-span-limit = Όριο: { $span }
usage-span-limit-of = Όριο: { $span } ({ $name })

## When a limit starts again

usage-reset-done = Ανανεώθηκε
usage-reset-at = Ανανέωση στις { $time }
usage-reset-on = Ανανέωση { $weekday }, { $date }, στις { $time }
usage-reset-in = σε { $time }
usage-reset-until = έως { $time }
usage-week-day = Τώρα: ημέρα { $day } από 7

## The footer

usage-reconnecting = Επανασύνδεση…
usage-connected-tip = Υπάρχει σύνδεση με τον διακομιστή Gasho
usage-reconnecting-tip = Επανασύνδεση με τον διακομιστή Gasho
usage-context = Context
usage-machine-memory = Μνήμη { $machine }
usage-memory-unsupported = Δεν υποστηρίζεται

## The details the footer opens on

usage-memory-of = Μνήμη του { $machine }
usage-context-tokens = { $used } / { $size } token
usage-from-reply = Κατά την τελευταία απάντηση ({ $when })
usage-from-claude = Από το Claude.ai ({ $when })
usage-from-agy = Από το agy usage ({ $when })
usage-from-codex = Από το Codex ({ $when })
usage-from-codex-plan = Από το Codex, πρόγραμμα { $plan } ({ $when })
usage-offline = Ο διακομιστής εργασίας είναι offline. Εμφανίζονται οι τελευταίες τιμές που λήφθηκαν.
usage-reading = Ανάγνωση των ορίων χρήσης…
usage-reading-models = Ανάγνωση του εβδομαδιαίου ορίου κάθε μοντέλου…
usage-none-yet = Με πρόγραμμα Claude.ai, τα όρια χρήσης εμφανίζονται μετά την πρώτη απάντηση.
usage-no-plan = Το Claude Code σε αυτόν τον διακομιστή εργασίας δεν χρησιμοποιεί πρόγραμμα Claude.ai, οπότε δεν υπάρχουν όρια χρήσης.
usage-models-by-login = Το εβδομαδιαίο όριο κάθε μοντέλου δεν μπορεί να διαβαστεί με τον τρόπο σύνδεσης του Claude Code σε αυτόν τον διακομιστή εργασίας.
usage-models-outdated = Το gasho-daemon σε αυτόν τον διακομιστή εργασίας είναι πολύ παλιό και δεν μπορεί να διαβάσει το εβδομαδιαίο όριο κάθε μοντέλου.
usage-models-not-shown = { $problem } Το εβδομαδιαίο όριο κάθε μοντέλου δεν μπορεί να εμφανιστεί.
usage-read-again = Επανάληψη

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Η βάση δεδομένων (hub.db) δεν δέχεται εγγραφές εδώ και { $since } (τελευταία αποτυχία: { $last }). Οι οθόνες συνεχίζουν να ενημερώνονται και μπορείτε να εργάζεστε, αλλά στο μεταξύ δεν καταγράφονται συμβάντα, ειδοποιήσεις και ενέργειες. Ελέγξτε τον ελεύθερο χώρο στον δίσκο του μηχανήματος του διακομιστή Gasho και αν είναι δυνατή η εγγραφή στο hub.db. { $error }
