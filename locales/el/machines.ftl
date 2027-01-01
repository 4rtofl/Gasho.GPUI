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
