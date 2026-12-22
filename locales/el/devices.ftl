# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Συσκευές
devices-machines = Διακομιστές εργασίας
devices-browsers = Προγράμματα περιήγησης
devices-add-machine = Καταχώριση διακομιστή εργασίας
devices-add-browser = Καταχώριση προγράμματος περιήγησης
devices-shown-once-connected = Εμφανίζονται μόλις γίνει σύνδεση με τον διακομιστή Gasho.
devices-no-machines = Δεν υπάρχουν ακόμη διακομιστές εργασίας
devices-no-senju = Δεν υπάρχουν ακόμη Senju

## The sentence at the top, and what it offers

devices-see-changes = Προβολή αλλαγών
devices-update-all = Ενημέρωση όλων ({ $count })
devices-updating-all = Ενημέρωση ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Ενημέρωση στην έκδοση { $version }
devices-lost-machine = Ο { $name } δεν αποκρίνεται
devices-lost-machine-latin = Ο { $name } δεν αποκρίνεται
devices-lost-machine-since = Επανεκκινήθηκε πριν από περισσότερα από 2 λεπτά
devices-lost-hub = Ο διακομιστής Gasho δεν αποκρίνεται
devices-lost-hub-since = Επανεκκινήθηκε πριν από περισσότερα από 2 λεπτά
devices-offline = Δεν υπάρχει σύνδεση με τον διακομιστή Gasho
devices-offline-note = Η τρέχουσα κατάσταση θα εμφανιστεί μόλις αποκατασταθεί η σύνδεση
devices-some-not-updated = Ορισμένα δεν ενημερώθηκαν
devices-some-not-updated-to = Ορισμένα δεν ενημερώθηκαν στην έκδοση { $version }
devices-still-previous = { $count ->
    [one] { $count } μένει στην προηγούμενη έκδοση
   *[other] { $count } μένουν στην προηγούμενη έκδοση
}
devices-not-logged-in = Δεν έχετε συνδεθεί σε λογαριασμό { $agent }
devices-not-logged-in-note = Το { $agent } δεν μπορεί να χρησιμοποιηθεί στον { $machine }
devices-db-failing = Ο διακομιστής Gasho δεν μπορεί να γράψει στη βάση δεδομένων του
devices-db-failing-note = Στο μεταξύ δεν καταγράφονται συμβάντα, ειδοποιήσεις και ενέργειες
devices-checking = Έλεγχος για τις πιο πρόσφατες εκδόσεις
devices-update-out = Διαθέσιμη έκδοση { $version }
devices-can-update = Έτοιμα για ενημέρωση: { $names }
devices-update-by-command = Ενημέρωση με εντολή στο ίδιο το μηχάνημα: { $names }
devices-machine-count = { $count ->
    [one] { $count } διακομιστής εργασίας
   *[other] { $count } διακομιστές εργασίας
}
devices-updated-to = Έγινε ενημέρωση στην έκδοση { $version }
devices-does-not-check = Αυτός ο διακομιστής Gasho δεν ελέγχει για τις πιο πρόσφατες εκδόσεις
devices-check-failed = Δεν ήταν δυνατός ο έλεγχος για τις πιο πρόσφατες εκδόσεις
devices-latest-unknown = Οι πιο πρόσφατες εκδόσεις δεν είναι ακόμη γνωστές
devices-all-latest = Όλα είναι ενημερωμένα
devices-checked = Ελέγχθηκε { $ago }
devices-check-now = Έλεγχος τώρα

## The steps of an update

devices-step-install = Εγκατάσταση της νέας έκδοσης
devices-step-check = Έλεγχος αν μπορεί να ξεκινήσει
devices-step-wait = Αναμονή για αποστολή των προτροπών στην ουρά
devices-step-restart = Εναλλαγή έκδοσης και επανεκκίνηση
devices-step-trial = Δοκιμή της νέας έκδοσης
devices-step-unknown = Σε εξέλιξη
devices-hub-step-check = Έλεγχος αν μπορεί να ξεκινήσει και να ανοίξει τη βάση δεδομένων
devices-hub-step-drain = Αναμονή για ολοκλήρωση των εντολών σε εξέλιξη
devices-hub-step-restart = Εναλλαγή έκδοσης και επανεκκίνηση
devices-hub-step-trial = Δοκιμή της νέας έκδοσης (περίπου 1 λεπτό· αν δεν μπορεί να ξεκινήσει, επανέρχεται αυτόματα η προηγούμενη έκδοση)
devices-trial = Δοκιμή της νέας έκδοσης (αν δεν μπορεί να ξεκινήσει, επανέρχεται αυτόματα η προηγούμενη έκδοση)
devices-trial-for = Δοκιμή της νέας έκδοσης (περίπου { $length }· αν δεν μπορεί να ξεκινήσει, επανέρχεται αυτόματα η προηγούμενη έκδοση)
devices-minutes = { $count ->
    [one] { $count } λεπτό
   *[other] { $count } λεπτά
}
devices-seconds = { $count ->
    [one] { $count } δευτερόλεπτο
   *[other] { $count } δευτερόλεπτα
}

## The cards

devices-hub-version-unknown = gasho-hub · άγνωστη έκδοση
devices-version-unknown = άγνωστη έκδοση
devices-not-connected-yet = Δεν έχει συνδεθεί ακόμη
devices-this-device = Αυτή η συσκευή
devices-last-seen = Τελευταία σύνδεση
devices-queued = Στην ουρά

## What a card says when something is to be done about it

devices-lost-machine-note = Επανεκκινήθηκε πριν από περισσότερα από 2 λεπτά και ακόμη δεν αποκρίνεται. Ελέγξτε το αρχείο καταγραφής του διακομιστή εργασίας.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Επανεκκινήθηκε πριν από περισσότερα από 2 λεπτά και ακόμη δεν αποκρίνεται. Ελέγξτε το αρχείο καταγραφής στο μηχάνημα του διακομιστή Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Αυτή η έκδοση δεν μπορεί να ενημερωθεί από το Gasho. Ενημερώστε την μία φορά με αυτή την εντολή και από εκεί και πέρα θα μπορεί να την ενημερώνει το Gasho.
devices-machine-install-to = Αυτή η έκδοση δεν μπορεί να ενημερωθεί στην { $version } από το Gasho. Ενημερώστε την μία φορά με αυτή την εντολή και από εκεί και πέρα θα μπορεί να την ενημερώνει το Gasho.
devices-hub-install = Αυτή η έκδοση δεν μπορεί να ενημερωθεί από το Gasho. Εκτελέστε αυτή την εντολή μία φορά και από εκεί και πέρα θα μπορεί να την ενημερώνει το Gasho.
devices-cannot-update = Δεν μπορεί να ενημερωθεί από το Gasho.
devices-update-failed = Η ενημέρωση στην έκδοση { $version } απέτυχε ({ $ago }). Δεν άλλαξε τίποτα.
devices-rolled-back = Η έκδοση { $from } δεν ξεκίνησε, οπότε επανήλθε αυτόματα η { $to } ({ $ago }).
devices-db-failed = Η βάση δεδομένων (hub.db) δεν δέχεται εγγραφές εδώ και { $elapsed } (τελευταία αποτυχία: { $ago }). Οι οθόνες συνεχίζουν να ενημερώνονται και να λειτουργούν, αλλά στο μεταξύ δεν καταγράφονται συμβάντα, ειδοποιήσεις και ενέργειες. Στο μηχάνημα του διακομιστή Gasho, ελέγξτε τον ελεύθερο χώρο στον δίσκο και αν είναι δυνατή η εγγραφή στο hub.db.
devices-codex-old = Παλαιότερο από την έκδοση { $version }, που έχει δοκιμαστεί με το Gasho
devices-agy-missing = Το agy δεν βρέθηκε (βάλτε το στο PATH ή ορίστε το στο GASHO_AGY_BIN)
devices-agy-needs-hub = Για να το χρησιμοποιήσετε, ενημερώστε τον διακομιστή Gasho στην έκδοση { $version } ή νεότερη

## The menu of a card

devices-menu-update = Ενημέρωση στην { $version }
devices-menu-revert = Επαναφορά στην { $version }
devices-unregister = Κατάργηση καταχώρισης

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Ενημέρωση του gasho-daemon στον «{ $name }» στην έκδοση { $version };
devices-revert-machine-title = Επαναφορά του gasho-daemon στον «{ $name }» στην έκδοση { $version };
devices-update-hub-title = Ενημέρωση του διακομιστή Gasho στην έκδοση { $version };
devices-revert-hub-title = Επαναφορά του διακομιστή Gasho στην έκδοση { $version };
devices-update-all-title = { $count ->
    [one] Ενημέρωση { $count } στοιχείου;
   *[other] Ενημέρωση { $count } στοιχείων;
}
devices-update-all-title-to = { $count ->
    [one] Ενημέρωση { $count } στοιχείου στην έκδοση { $version };
   *[other] Ενημέρωση { $count } στοιχείων στην έκδοση { $version };
}
devices-update-run = Ενημέρωση
devices-revert-run = Επαναφορά
devices-update-starting = Έναρξη…
devices-changes-since = Δείτε στο GitHub τι άλλαξε από την έκδοση { $version }
devices-changes-tip = Προβολή των αλλαγών στο GitHub
devices-machine-switches = Μεταβαίνει στην έκδοση { $version }, που είναι ήδη εγκατεστημένη, και επανεκκινεί το gasho-daemon.
devices-machine-installs = Εγκαθιστά την έκδοση { $version }, ελέγχει ότι μπορεί να ξεκινήσει, μεταβαίνει σε αυτήν και επανεκκινεί το gasho-daemon. Αν κάτι δεν πάει καλά, δεν αλλάζει τίποτα.
devices-machine-restart = Οι συνεδρίες συνεχίζουν να εκτελούνται. Κατά την επανεκκίνηση (περίπου 10 δευτερόλεπτα) το Gasho δεν λαμβάνει τίποτα από αυτόν τον διακομιστή εργασίας.
devices-machine-goes-back = Αν η νέα έκδοση δεν ξεκινήσει σωστά (σταματήσει μέσα σε { $length }), επανέρχεται αυτόματα η προηγούμενη έκδοση.
devices-inputs-wait = { $count ->
    [one] { $count } προτροπή περιμένει αποστολή. Η εναλλαγή γίνεται αφού σταλεί. Αν περιμένει ακόμη μετά από 5 λεπτά, η ενημέρωση ακυρώνεται.
   *[other] { $count } προτροπές περιμένουν αποστολή. Η εναλλαγή γίνεται αφού σταλούν. Αν κάποιες περιμένουν ακόμη μετά από 5 λεπτά, η ενημέρωση ακυρώνεται.
}
devices-inputs-wait-one = { $count ->
    [one] { $count } προτροπή περιμένει αποστολή. Η εναλλαγή γίνεται αφού σταλεί. Αν περιμένει ακόμη μετά από 5 λεπτά, ακυρώνεται η ενημέρωση αυτού του διακομιστή εργασίας.
   *[other] { $count } προτροπές περιμένουν αποστολή. Η εναλλαγή γίνεται αφού σταλούν. Αν κάποιες περιμένουν ακόμη μετά από 5 λεπτά, ακυρώνεται η ενημέρωση αυτού του διακομιστή εργασίας.
}
devices-requests-wait = { $count ->
    [one] { $count } αίτημα άδειας βρίσκεται σε αναμονή. Μετά την επανεκκίνηση δεν θα μπορείτε να απαντήσετε από το Gasho, οπότε απαντήστε στο τερματικό ή στην επίσημη εφαρμογή.
   *[other] { $count } αιτήματα άδειας βρίσκονται σε αναμονή. Μετά την επανεκκίνηση δεν θα μπορείτε να απαντήσετε από το Gasho, οπότε απαντήστε στο τερματικό ή στην επίσημη εφαρμογή.
}
devices-hub-switches = Μεταβαίνει στην έκδοση { $version }, που είναι ήδη εγκατεστημένη, και επανεκκινεί τον διακομιστή Gasho.
devices-hub-installs = Εγκαθιστά την έκδοση { $version }, ελέγχει ότι μπορεί να ξεκινήσει και να ανοίξει τη βάση δεδομένων (ένα αντίγραφό της), μεταβαίνει σε αυτήν και επανεκκινεί τον διακομιστή Gasho. Αν κάτι δεν πάει καλά, δεν αλλάζει τίποτα.
devices-hub-drains = Πριν από την επανεκκίνηση περιμένει να ολοκληρωθούν οι εντολές σε εξέλιξη (αποστολή σε συνεδρία, έναρξη συνεδρίας, προσθήκη προσθέτου κ.λπ.). Στο μεταξύ δεν δέχεται νέες εντολές και, αν δεν ολοκληρωθούν μετά από 2 λεπτά, ακυρώνει την ενημέρωση.
devices-hub-restart = Κατά την επανεκκίνηση (λίγα δευτερόλεπτα) δεν μπορείτε να συνδεθείτε με το Gasho. Οι συνεδρίες συνεχίζουν να εκτελούνται στους διακομιστές εργασίας.
devices-hub-goes-back = Αν η νέα έκδοση δεν ξεκινήσει σωστά (σταματήσει μέσα σε 1 λεπτό), επανέρχεται αυτόματα η προηγούμενη έκδοση.
devices-hub-reloads = Οι ανοιχτές σελίδες επαναφορτώνονται με τις νέες οθόνες μόλις συνδεθούν ξανά. Μια σελίδα με κείμενο που δεν έχει σταλεί στο πλαίσιο μηνύματος ρωτά πριν από την επαναφόρτωση.
devices-update-all-note = Η ενημέρωση γίνεται από πάνω προς τα κάτω. Οι συνεδρίες δεν σταματούν. Αν φύγετε από αυτή την οθόνη, τα υπόλοιπα δεν ενημερώνονται.

## Why an update did not go

devices-already-starting = Η ενημέρωση ήδη ξεκινά
devices-start-unconfirmed = Δεν ήταν δυνατό να επιβεβαιωθεί ότι ξεκίνησε η ενημέρωση.
devices-start-failed = Δεν ήταν δυνατή η έναρξη της ενημέρωσης.
devices-start-failed-why = Δεν ήταν δυνατή η έναρξη της ενημέρωσης
devices-not-started = Δεν ήταν δυνατή η έναρξη της ενημέρωσης στην έκδοση { $version }. { $why }
devices-gave-up = Η ενημέρωση στην έκδοση { $version } δεν είχε ολοκληρωθεί μετά από 10 λεπτά, οπότε τα υπόλοιπα συνέχισαν χωρίς να την περιμένουν.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Αλλάζει το όνομα που εμφανίζεται στη λίστα συσκευών και στην πλαϊνή γραμμή. Όλες οι συσκευές δείχνουν το ίδιο όνομα.
devices-rename-note = Αλλάζει το όνομα που εμφανίζεται στη λίστα συσκευών. Όλες οι συσκευές δείχνουν το ίδιο όνομα.
devices-unregistering = Κατάργηση…
devices-unregister-this-title = Κατάργηση καταχώρισης αυτής της συσκευής;
devices-unregister-this-note = Είναι η συσκευή που χρησιμοποιείτε τώρα («{ $name }»). Με την κατάργηση επιστρέφετε στην οθόνη καταχώρισης και δεν μπορείτε να χρησιμοποιήσετε το Gasho εδώ μέχρι να την καταχωρίσετε ξανά.
devices-unregister-title = Κατάργηση καταχώρισης για { $device };
devices-unregister-note = Δεν θα μπορεί να χρησιμοποιηθεί μέχρι να καταχωριστεί ξανά.
devices-named = { $kind } «{ $name }»
devices-kind-machine = τον διακομιστή εργασίας
devices-kind-browser = το πρόγραμμα περιήγησης

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Καταχώριση συσκευής
devices-tab-browser = Πρόγραμμα περιήγησης
devices-tab-machine = Διακομιστής εργασίας
devices-code-new = Λήψη κωδικού
devices-code-issuing = Λήψη κωδικού…
devices-code-failed = Δεν ήταν δυνατή η λήψη κωδικού.
devices-code-left = Απομένουν { $time }
devices-code-expired = Έληξε
devices-code-again = Λήψη νέου κωδικού
devices-register-browser = Ανοίξτε το Gasho στη νέα συσκευή και πληκτρολογήστε αυτόν τον κωδικό.
devices-register-machine = Εκτελέστε αυτή την εντολή στο μηχάνημα που θέλετε να καταχωρίσετε.
devices-register-copy = Αντιγραφή κωδικού καταχώρισης

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Τερματίστηκε το Claude Code σε { $count } συνομιλία. Μπορείτε να την ανοίξετε ξανά στο Gasho από τις προηγούμενες συνομιλίες, αριστερά από τις καρτέλες.
   *[other] Τερματίστηκε το Claude Code σε { $count } συνομιλίες. Μπορείτε να τις ανοίξετε ξανά στο Gasho από τις προηγούμενες συνομιλίες, αριστερά από τις καρτέλες.
}
