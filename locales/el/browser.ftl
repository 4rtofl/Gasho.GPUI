# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Άνοιγμα IntegratedBrowser
browser-close = Κλείσιμο IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Νέα καρτέλα
browser-close-tab = Κλείσιμο καρτέλας
browser-widen = Επέκταση πάνω από τη συνομιλία
browser-put-beside = Επαναφορά δίπλα στη συνομιλία
browser-go-forward = Εμπρός
browser-stop-loading = Διακοπή
browser-more-actions = Περισσότερα
browser-address-hint = URL ή αριθμός θύρας

## The menu

browser-page-width = Πλάτος σελίδας
browser-width-of-panel = Πλάτος πλαισίου
browser-width-of-tablet = Tablet
browser-width-of-phone = Κινητό
browser-open-in-default = Άνοιγμα στο προεπιλεγμένο πρόγραμμα περιήγησης
browser-clear-site-data = Διαγραφή cookie και αποθηκευμένων δεδομένων

## The pages offered

browser-ports = Θύρες σε χρήση
browser-ports-of = Θύρες σε χρήση στον { $server }
browser-recent-pages = Πρόσφατες σελίδες

## Why there is no page

browser-starting = Άνοιγμα προγράμματος περιήγησης…
browser-not-opened = Δεν ήταν δυνατό το άνοιγμα του προγράμματος περιήγησης
browser-no-chromium = Το Chromium δεν είναι εγκατεστημένο
browser-needs-chromium = Για να χρησιμοποιήσετε το πρόγραμμα περιήγησης, πρέπει να γίνει λήψη του Chromium στον { $server }.
browser-fetch-chromium = Λήψη Chromium
browser-fetching-chromium = Λήψη Chromium σε εξέλιξη
browser-unreachable = Δεν είναι δυνατή η σύνδεση με { $place }
browser-port-unused = Κανένα πρόγραμμα στον { $server } δεν ακούει σε αυτή τη θύρα.
browser-open-place = Άνοιγμα { $place }
browser-reconnecting = Επανασύνδεση με τον διακομιστή Gasho…
browser-server-unknown = Δεν υπάρχουν πληροφορίες για αυτόν τον διακομιστή εργασίας.
browser-old-daemon = Το gasho-daemon σε αυτόν τον διακομιστή εργασίας είναι πολύ παλιό και δεν μπορεί να ανοίξει πρόγραμμα περιήγησης. Ενημερώστε το gasho-daemon.
browser-session-gone = Αυτή η συνεδρία δεν υπάρχει στον διακομιστή εργασίας.

## Errors

browser-only-web = Μπορούν να ανοίξουν μόνο διευθύνσεις http και https.
browser-address-unreadable = Δεν είναι δυνατή η ανάγνωση της διεύθυνσης.
browser-address-too-long = Η διεύθυνση είναι πολύ μεγάλη.
browser-not-copied = Δεν ήταν δυνατή η αντιγραφή. { $error }
browser-copied-in-part = Το επιλεγμένο κείμενο είναι μεγάλο, οπότε αντιγράφηκαν μόνο οι πρώτοι 100.000 χαρακτήρες.
browser-paste-too-long = Το κείμενο για επικόλληση είναι πολύ μεγάλο (έως 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Εμφανίζεται μόνο η πρώτη επιλογή
   *[other] Εμφανίζονται μόνο οι πρώτες { $count } επιλογές
}

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Διαγραφή cookie και αποθηκευμένων δεδομένων;
browser-data-note = Θα αποσυνδεθείτε από τους ιστότοπους που ανοίξατε στο πρόγραμμα περιήγησης της συνεδρίας «{ $session }».
browser-data-clear-now = Διαγραφή
browser-data-clearing = Διαγραφή…
browser-data-not-open = Το πρόγραμμα περιήγησης δεν είναι ανοιχτό.
