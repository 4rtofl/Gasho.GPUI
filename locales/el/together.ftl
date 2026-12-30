# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Διακομιστής Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } διακομιστής εργασίας
   *[other] { $count } διακομιστές εργασίας
}
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = Διαθέσιμη έκδοση { $version }
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Έτοιμα για ενημέρωση: { $names }
# …or does not.
together-summary-can-close = Έτοιμα για ενημέρωση: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] Ενημέρωση { $count } στοιχείου στην έκδοση { $version };
   *[other] Ενημέρωση { $count } στοιχείων στην έκδοση { $version };
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] Ενημέρωση { $count } στοιχείου;
   *[other] Ενημέρωση { $count } στοιχείων;
}
together-ask-together = Η ενημέρωση γίνεται ταυτόχρονα. Μέχρι να ολοκληρωθεί (1–2 λεπτά), δεν μπορείτε να χρησιμοποιήσετε το Gasho. Οι συνεδρίες συνεχίζουν να εκτελούνται.
together-ask-back = Ό,τι δεν ξεκινήσει σωστά επανέρχεται αυτόματα στην προηγούμενη έκδοση.
# Only when this app is one of them.
together-ask-app-last = Στο τέλος γίνεται επανεκκίνηση αυτής της εφαρμογής. Αν υπάρχει κείμενο που δεν έχετε στείλει, θα ερωτηθείτε πρώτα.
# The last line of the dialog of one card's update.
together-ask-lock = Μέχρι να ολοκληρωθεί, δεν μπορείτε να χρησιμοποιήσετε το Gasho.
together-ask-senju = Ενημέρωση του gasho-senju στη συσκευή «{ $name }» στην έκδοση { $version };
together-ask-senju-does = Εγκαθιστά την έκδοση { $version }, μεταβαίνει σε αυτήν και επανεκκινεί το gasho-senju. Αν κάτι δεν πάει καλά, δεν αλλάζει τίποτα.
together-ask-senju-meanwhile = Κατά την επανεκκίνηση (λίγα δευτερόλεπτα) οι συνεδρίες δεν μπορούν να ελέγξουν αυτό το Senju.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } προτροπή περιμένει αποστολή. Η εναλλαγή γίνεται αφού σταλεί. Αν περιμένει ακόμη μετά από 5 λεπτά, ακυρώνεται η ενημέρωση αυτού του διακομιστή εργασίας.
   *[other] { $count } προτροπές περιμένουν αποστολή. Η εναλλαγή γίνεται αφού σταλούν. Αν κάποιες περιμένουν ακόμη μετά από 5 λεπτά, ακυρώνεται η ενημέρωση αυτού του διακομιστή εργασίας.
}
together-ask-requests = { $count ->
    [one] { $count } αίτημα άδειας βρίσκεται σε αναμονή. Μετά την επανεκκίνηση δεν θα μπορείτε να απαντήσετε από το Gasho, οπότε απαντήστε στο τερματικό ή στην επίσημη εφαρμογή.
   *[other] { $count } αιτήματα άδειας βρίσκονται σε αναμονή. Μετά την επανεκκίνηση δεν θα μπορείτε να απαντήσετε από το Gasho, οπότε απαντήστε στο τερματικό ή στην επίσημη εφαρμογή.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Προβολή των αλλαγών στο GitHub
together-ask-run = Ενημέρωση

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] Ενημέρωση { $count } στοιχείου
   *[other] Ενημέρωση { $count } στοιχείων
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Ενημέρωση: { $name }
# …or does not.
together-lock-title-one-close = Ενημέρωση: { $name }
together-lock-sub = Μέχρι να ολοκληρωθεί, δεν μπορείτε να χρησιμοποιήσετε το Gasho. Οι συνεδρίες συνεχίζουν να εκτελούνται.
together-lock-leaving = Επανεκκίνηση με την έκδοση { $version }…
together-lock-failed = Ορισμένα δεν ενημερώθηκαν στην έκδοση { $version }
together-lock-failed-sub = { $count ->
    [one] { $count } μένει στην προηγούμενη έκδοση
   *[other] { $count } μένουν στην προηγούμενη έκδοση
}
together-lock-ready = Η έκδοση { $version } είναι έτοιμη
together-lock-ready-sub = Με την επανεκκίνηση θα χαθεί το κείμενο που δεν έχετε στείλει.
together-lock-ready-sub-files = Με την επανεκκίνηση θα χαθούν το κείμενο που δεν έχετε στείλει και οι αλλαγές σε αρχεία που δεν έχετε αποθηκεύσει.
together-lock-done = Έγινε ενημέρωση στην έκδοση { $version }
together-lock-later = Αργότερα
together-lock-reopen = Επανεκκίνηση
together-lock-close = Κλείσιμο

## A line of the panel: the step one update is at

together-step-starting = Έναρξη της ενημέρωσης
together-step-install = Εγκατάσταση της νέας έκδοσης
together-step-check = Έλεγχος αν μπορεί να ξεκινήσει
together-step-check-hub = Έλεγχος αν μπορεί να ξεκινήσει και να ανοίξει τη βάση δεδομένων
together-step-wait = Αναμονή για αποστολή των προτροπών στην ουρά
together-step-drain = Αναμονή για ολοκλήρωση των εντολών σε εξέλιξη
together-step-restart = Εναλλαγή έκδοσης και επανεκκίνηση
together-step-restart-hub = Εναλλαγή έκδοσης και επανεκκίνηση
together-step-trial = Δοκιμή της νέας έκδοσης
# A step this version of the app does not know.
together-step-other = Σε εξέλιξη
together-step-download = Λήψη της έκδοσης { $version } ({ $percent }%)
together-step-checking = Έλεγχος της έκδοσης { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Αναμονή για ολοκλήρωση των άλλων ενημερώσεων
together-step-ready = Η έκδοση { $version } είναι έτοιμη
together-step-leaving = Επανεκκίνηση με την έκδοση { $version }…
together-step-done = Ενημερώθηκε

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Η ενημέρωση στην έκδοση { $version } απέτυχε ({ $error }). Δεν άλλαξε τίποτα.
together-failed-plain = Η ενημέρωση στην έκδοση { $version } απέτυχε. Δεν άλλαξε τίποτα.
together-rolled-back = Η έκδοση { $from } δεν ξεκίνησε, οπότε επανήλθε αυτόματα η { $to }.
together-timed-out = Η ενημέρωση στην έκδοση { $version } δεν είχε ολοκληρωθεί μετά από 10 λεπτά, οπότε η αναμονή σταμάτησε.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Δεν ήταν δυνατή η έναρξη της ενημέρωσης στην έκδοση { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = Είναι πλέον διαθέσιμη η έκδοση { $version }. Κάντε ξανά ενημέρωση.
together-not-answered = Δεν υπήρξε απόκριση.
together-gone = Δεν ήταν δυνατή η ενημέρωση, επειδή η καταχώριση καταργήθηκε.

## A Senju's card

# In its 「…」.
together-senju-update = Ενημέρωση στην { $version }
together-senju-cannot = Δεν μπορεί να ενημερωθεί από το Gasho.
