# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Αρχεία
files-new = Νέο αρχείο
files-new-tip = Δημιουργία νέου αρχείου σε αυτόν τον φάκελο
files-edit = Επεξεργασία
files-edit-tip = Επεξεργασία αυτού του αρχείου
files-edit-read-only = Δεν είναι δυνατή η εγγραφή σε αυτό το αρχείο (μόνο για ανάγνωση)
files-stop-editing = Ακύρωση
files-save-tip = Αποθήκευση (Ctrl+S, ⌘S)

## A new file

files-new-name = Όνομα του νέου αρχείου (δημιουργείται σε αυτόν τον φάκελο)
files-create = Δημιουργία
files-creating = Δημιουργία…
files-not-created = Δεν ήταν δυνατή η δημιουργία του αρχείου.
files-name-missing = Πληκτρολογήστε όνομα για το αρχείο.
files-name-spaces = Το όνομα του αρχείου δεν μπορεί να αρχίζει ή να τελειώνει με κενό.
files-name-not-allowed = Αυτό το όνομα δεν μπορεί να χρησιμοποιηθεί.
files-name-slash = Το όνομα δεν μπορεί να περιέχει /. Για να δημιουργήσετε το αρχείο σε άλλον φάκελο, ανοίξτε πρώτα εκείνον τον φάκελο.
files-name-control = Το όνομα του αρχείου δεν μπορεί να περιέχει αλλαγές γραμμής ή χαρακτήρες ελέγχου.
files-name-long = Το όνομα του αρχείου είναι πολύ μεγάλο.

## The files of a folder

files-empty-folder = Αυτός ο φάκελος είναι κενός.
files-truncated = Εμφανίζονται τα πρώτα { $count } κατά όνομα.
files-read-at = Φορτώθηκε στις { $time }
files-outside = Εκτός φακέλου
files-outside-tip = Δεν είναι δυνατό το άνοιγμα συνδέσμων προς θέσεις εκτός του φακέλου της συνεδρίας.
files-broken-link = Άκυρος σύνδεσμος
files-cannot-open = Δεν ανοίγει
files-unsaved = Μη αποθηκευμένο

## A file

files-changed = Ενημερώθηκε { $time }
files-lines = { $count ->
    [one] { $count } γραμμή
   *[other] { $count } γραμμές
}
files-crlf = Οι αλλαγές γραμμής αυτού του αρχείου είναι CRLF. Παραμένουν CRLF και κατά την αποθήκευση.
files-read-only = Μόνο για ανάγνωση
files-unsaved-changes = Μη αποθηκευμένες αλλαγές
files-saved = Αποθηκεύτηκε ({ $time })
files-view = Προβολή
files-source = Κείμενο
files-wrap = Αναδίπλωση
files-wrap-tip = Αναδίπλωση μεγάλων γραμμών
files-too-large = Το αρχείο είναι πολύ μεγάλο για να εμφανιστεί ({ $size }). Το όριο είναι 1 MB για κείμενο και 5 MB για εικόνες.
files-not-text = Δεν είναι αρχείο κειμένου (είναι δυαδικό ή η κωδικοποίησή του δεν είναι UTF-8), οπότε δεν εμφανίζεται.
files-empty-file = Αυτό το αρχείο είναι κενό.
files-encoding-auto = Αυτόματα
files-view-only = Μόνο προβολή
files-view-only-tip = Μόνο αρχεία που διαβάζονται σωστά ως UTF-8 μπορούν να τροποποιηθούν και να αποθηκευτούν
files-crlf-view-only = Αυτό το αρχείο έχει αλλαγές γραμμής CRLF.
files-loading = Φόρτωση…
files-line-too-long = Μια γραμμή είναι πολύ μεγάλη, οπότε το κείμενο δεν εμφανίζεται. Αν η κωδικοποίηση είναι λάθος, επιλέξτε άλλη στο πεδίο επάνω.
files-not-text-in-encoding = Το αρχείο δεν διαβάζεται ως κείμενο, οπότε δεν εμφανίζεται. Δοκιμάστε άλλη κωδικοποίηση στο πεδίο επάνω.

## Saving a file

files-not-saved = Δεν ήταν δυνατή η αποθήκευση του αρχείου.
files-conflict = Αυτό το αρχείο άλλαξε αφότου αρχίσατε την επεξεργασία (ίσως το άλλαξε το Claude). Αν το αντικαταστήσετε, εκείνες οι αλλαγές θα χαθούν.
files-conflict-refused = Το αρχείο δεν αποθηκεύτηκε. Άλλαξε αφότου αρχίσατε την επεξεργασία (ίσως το άλλαξε το Claude). Αν το αντικαταστήσετε, εκείνες οι αλλαγές θα χαθούν.
files-overwrite = Αντικατάσταση
files-discard-and-reload = Απόρριψη αλλαγών και επαναφόρτωση
files-discard-and-reload-question = Απόρριψη των αλλαγών σας και φόρτωση του αρχείου όπως είναι τώρα;
files-discard-question = Απόρριψη των μη αποθηκευμένων αλλαγών σας και τέλος επεξεργασίας;
files-leave-title = Αποχώρηση από τον ιστότοπο;
files-leave-detail = Οι αλλαγές που κάνατε ίσως δεν αποθηκευτούν.
files-leave = Αποχώρηση
files-view-not-kept = Δεν ήταν δυνατή η αποθήκευση του τρόπου εμφάνισης των αρχείων. { $error }

## A picture

files-image-loading = Φόρτωση της εικόνας…
files-image-format = Οι εικόνες αυτής της μορφής δεν μπορούν να εμφανιστούν ({ $type }).
files-image-unreadable = Δεν ήταν δυνατή η ανάγνωση των δεδομένων της εικόνας.
files-image-not-decoded = Δεν ήταν δυνατή η αποκωδικοποίηση της εικόνας. { $error }
files-image-not-read = Δεν ήταν δυνατή η ανάγνωσή του ως εικόνας, οπότε δεν εμφανίζεται.
files-image-too-large = Η εικόνα είναι πολύ μεγάλη για να εμφανιστεί ({ $size }). Το όριο για εικόνες είναι 5 MB.
files-image-previous = Προηγούμενη εικόνα (←)
files-image-next = Επόμενη εικόνα (→)
files-image-scale = Ζουμ
files-image-fit = Προσαρμογή
files-image-fit-tip = Επαναφορά στο μέγεθος όπου χωρά ολόκληρη η εικόνα

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Πίσω στη συνεδρία
files-panel-width-not-kept = Δεν ήταν δυνατή η αποθήκευση του πλάτους του πίνακα. { $error }
files-session-not-found = Αυτή η συνεδρία δεν βρέθηκε. Είτε τερματίστηκε είτε το gasho-daemon στον { $name } δεν είναι συνδεδεμένο.
files-session-not-found-unnamed = Αυτή η συνεδρία δεν βρέθηκε. Είτε τερματίστηκε είτε το gasho-daemon σε αυτόν τον διακομιστή εργασίας δεν είναι συνδεδεμένο.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Τερματικό
files-terminal-end = Τερματισμός κελύφους
files-terminal-opening = Άνοιγμα…
files-terminal-reopen = Άνοιγμα ξανά
files-terminal-reconnecting = Επανασύνδεση με τον διακομιστή Gasho…
files-terminal-exited = Το κέλυφος τερματίστηκε.
files-terminal-exited-code = Το κέλυφος τερματίστηκε (κωδικός εξόδου { $code }).
files-terminal-exited-error = Το τερματικό τερματίστηκε: { $error }
files-terminal-not-opened = Δεν ήταν δυνατό το άνοιγμα του τερματικού.
files-terminal-hub-old = Αυτό το gasho-hub δεν υποστηρίζει τερματικά. Ενημερώστε το gasho-hub.
files-terminal-not-permitted = Το { $plugin } δεν έχει άδεια να ανοίξει τερματικό (permissions στο gasho-plugin.json).
files-terminal-server-unknown = Αυτός ο διακομιστής εργασίας δεν είναι γνωστός.
files-terminal-daemon-old = Το gasho-daemon αυτού του διακομιστή εργασίας είναι πολύ παλιό και δεν μπορεί να ανοίξει τερματικό. Ενημερώστε το gasho-daemon.
files-terminal-no-session = Αυτή η συνεδρία δεν υπάρχει στον διακομιστή εργασίας.
