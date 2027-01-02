# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Το Gasho App μπορεί να ενημερωθεί
machines-can-update-both =
    { $count ->
        [one] Το Gasho App και { $count } μηχάνημα μπορούν να ενημερωθούν
       *[other] Το Gasho App και { $count } μηχανήματα μπορούν να ενημερωθούν
    }
machines-can-update =
    { $count ->
        [one] { $count } μηχάνημα μπορεί να ενημερωθεί
       *[other] { $count } μηχανήματα μπορούν να ενημερωθούν
    }
machines-update-all = Ενημέρωση όλων
machines-checking = Έλεγχος για τις πιο πρόσφατες εκδόσεις
machines-all-latest = Όλα είναι ενημερωμένα
machines-updating = Γίνεται ενημέρωση
machines-restarting = Γίνεται επανεκκίνηση
machines-coming = Εγκατάσταση του Daemon

## The page of a machine

machines-not-reached = Αν η τροφοδοσία και το δίκτυο λειτουργούν σωστά, κάντε επανεκκίνηση του Daemon.
machines-restart = Επανεκκίνηση του Daemon
machines-software = Λογισμικό
machines-screen = Έλεγχος οθόνης
machines-connection = Σύνδεση και εκδόσεις
machines-edit = Επεξεργασία
machines-unregister-title = Κατάργηση καταχώρισης για «{ $name }»;

## The devices that are no machine

machines-devices = Άλλες συσκευές
machines-device-add = Προσθήκη συσκευής
machines-devices-none = Δεν υπάρχουν καταχωρισμένες συσκευές.
machines-device-add-title = Προσθήκη συσκευής
machines-device-add-note = Ανοίξτε το Gasho στη νέα συσκευή και πληκτρολογήστε τη διεύθυνση του διακομιστή αναμετάδοσης και αυτόν τον κωδικό.
machines-device-address = Διεύθυνση
machines-device-code = Κωδικός καταχώρισης

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Ενημέρωση στην έκδοση { $version };
machines-update-one = Ενημέρωση του { $name } στην έκδοση { $version };
machines-update-one-close = Ενημέρωση του { $name } στην έκδοση { $version };
machines-update-lock = Μέχρι να ολοκληρωθεί (1–2 λεπτά), δεν μπορείτε να χρησιμοποιήσετε το Gasho.
machines-update-goes-on = Οι συνεδρίες συνεχίζουν να εκτελούνται.
machines-update-app-last = Στο τέλος γίνεται επανεκκίνηση του Gasho App.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = μηχανήματα ενημέρωση Gasho App Daemon Senju πράκτορες σύνδεση κωδικός καταχώρισης
machines-shown-once-connected = Εμφανίζονται μόλις γίνει σύνδεση με τον διακομιστή αναμετάδοσης.
machines-none = Δεν υπάρχουν ακόμη μηχανήματα
machines-count = { $count ->
    [one] { $count } μηχάνημα
   *[other] { $count } μηχανήματα
}
machines-lost-relay = Ο διακομιστής αναμετάδοσης δεν αποκρίνεται
machines-offline = Δεν υπάρχει σύνδεση με τον διακομιστή αναμετάδοσης
machines-db-failing = Ο διακομιστής αναμετάδοσης δεν μπορεί να γράψει στη βάση δεδομένων του
machines-does-not-check = Αυτός ο διακομιστής αναμετάδοσης δεν ελέγχει για τις πιο πρόσφατες εκδόσεις
machines-lost-note = Επανεκκινήθηκε πριν από περισσότερα από 2 λεπτά και ακόμη δεν αποκρίνεται. Ελέγξτε το αρχείο καταγραφής του μηχανήματος.
machines-lost-relay-note = Επανεκκινήθηκε πριν από περισσότερα από 2 λεπτά και ακόμη δεν αποκρίνεται. Ελέγξτε το αρχείο καταγραφής στο μηχάνημα του διακομιστή αναμετάδοσης.
machines-db-failed = Η βάση δεδομένων (hub.db) δεν δέχεται εγγραφές εδώ και { $elapsed } (τελευταία αποτυχία: { $ago }). Οι οθόνες συνεχίζουν να ενημερώνονται και να λειτουργούν, αλλά στο μεταξύ δεν καταγράφονται συμβάντα, ειδοποιήσεις και ενέργειες. Στο μηχάνημα του διακομιστή αναμετάδοσης, ελέγξτε τον ελεύθερο χώρο στον δίσκο και αν είναι δυνατή η εγγραφή στο hub.db.
machines-agy-needs-relay = Για να το χρησιμοποιήσετε, ενημερώστε τον διακομιστή αναμετάδοσης στην έκδοση { $version } ή νεότερη
machines-update-relay-title = Ενημέρωση του διακομιστή αναμετάδοσης στην έκδοση { $version };
machines-revert-relay-title = Επαναφορά του διακομιστή αναμετάδοσης στην έκδοση { $version };
machines-restart-note = Οι συνεδρίες συνεχίζουν να εκτελούνται. Κατά την επανεκκίνηση (περίπου 10 δευτερόλεπτα) το Gasho δεν λαμβάνει τίποτα από αυτό το μηχάνημα.

machines-gassho-on = Λειτουργία Gassho: ναι
machines-gassho-turn-off = Απενεργοποίηση
machines-gassho-switched-on = Η λειτουργία Gassho ενεργοποιήθηκε. Το μόνο emoji στις απαντήσεις θα είναι το 🙏.
machines-gassho-switched-off = Η λειτουργία Gassho απενεργοποιήθηκε.
machines-gassho-not-saved = Δεν ήταν δυνατή η αποθήκευση της ρύθμισης της λειτουργίας Gassho. { $error }
