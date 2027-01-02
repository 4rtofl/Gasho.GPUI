# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Έναρξη
setup-method = Τρόπος ρύθμισης
setup-method-note = Μπορείτε να κάνετε τη ρύθμιση διακομιστών οποιαδήποτε στιγμή.
setup-quick = Γρήγορη ρύθμιση
setup-quick-note-mac = Ρυθμίζει το Gasho σε αυτό το Mac.
setup-quick-note-pc = Ρυθμίζει το Gasho σε αυτό το PC.
setup-servers = Ρύθμιση διακομιστών
setup-servers-note = Συνδέεται με τους διακομιστές μέσω SSH και ρυθμίζει το Gasho σε αυτούς.
setup-have-server = Έχετε ήδη διακομιστή Gasho;
setup-daemon-stopped = Το Daemon δεν εκτελείται
setup-daemon-not-ready = Δεν ήταν δυνατή η προετοιμασία του Daemon.
setup-back = Πίσω στη ρύθμιση

## The machines

setup-step-machines = Μηχανήματα
setup-step-software = Άλλο λογισμικό
setup-machines-title = Μηχανήματα για την εκτέλεση πρακτόρων
setup-machines-note = Προσθέστε μέσω SSH τα μηχανήματα στα οποία θα εργάζονται οι πράκτορες.
setup-machines-none = Δεν βρέθηκαν μηχανήματα με τα οποία έχετε ήδη συνδεθεί.
setup-machine-add = Προσθήκη μηχανήματος
setup-os-unknown = Άγνωστο λειτουργικό
setup-connecting = Σύνδεση…
setup-ssh-unreachable = Δεν είναι δυνατή η σύνδεση με το { $host }. Ελέγξτε τη διεύθυνση και αν εκτελείται εκεί διακομιστής SSH.
setup-next = Επόμενο

## Adding a machine

setup-add-title = Προσθήκη μηχανήματος
setup-add-name = Εμφανιζόμενο όνομα
setup-add-host = Όνομα κεντρικού υπολογιστή
setup-add-more = Σύνθετες ρυθμίσεις
setup-add-port = Θύρα (προαιρετικό)
setup-add = Προσθήκη
setup-add-required = Εισαγάγετε το εμφανιζόμενο όνομα και το όνομα κεντρικού υπολογιστή.
setup-port-invalid = Εισαγάγετε ως θύρα έναν αριθμό από 1 έως 65535.
setup-add-already = Το { $host } έχει ήδη προστεθεί.

## Editing how a machine is connected to

setup-edit = Επεξεργασία σύνδεσης
setup-edit-user = Όνομα χρήστη
setup-edit-address = Διεύθυνση μηχανήματος
setup-edit-port = Θύρα
setup-edit-rejoins = Μετά την αποθήκευση γίνεται νέα σύνδεση με τα νέα στοιχεία.
setup-edit-required = Εισαγάγετε το όνομα χρήστη και τη διεύθυνση του μηχανήματος.
setup-edit-listed = Το { $host } υπάρχει ήδη στη λίστα.

## Connecting to a machine

setup-connect-title = Σύνδεση με το μηχάνημα
setup-ssh-going = Σύνδεση μέσω SSH…
setup-trust = Συνδέεστε με αυτό το μηχάνημα για πρώτη φορά. Ελέγξτε το αποτύπωμα. Να συνεχιστεί η σύνδεση;
setup-trust-yes = Ναι
setup-trust-no = Όχι
setup-checking = Έλεγχος…
setup-print-write = Εισαγωγή αποτυπώματος
setup-print-label = Αποτύπωμα που βρήκατε στο μηχάνημα
setup-print-match = Σύγκριση και σύνδεση
setup-print-required = Εισαγάγετε το αποτύπωμα.
setup-print-differs = Τα αποτυπώματα δεν ταιριάζουν.
setup-password = Κωδικός πρόσβασης
setup-connect = Σύνδεση
setup-password-required = Εισαγάγετε τον κωδικό πρόσβασης.
setup-password-wrong = Ο κωδικός πρόσβασης είναι λανθασμένος. Εισαγάγετέ τον ξανά.
setup-refused = Δεν ήταν δυνατή η σύνδεση με κλειδί SSH και δεν επιτρέπεται η σύνδεση με κωδικό πρόσβασης.
setup-refused-mac = Καταχωρίστε στο μηχάνημα το δημόσιο κλειδί αυτού του Mac και συνδεθείτε ξανά.
setup-refused-pc = Καταχωρίστε στο μηχάνημα το δημόσιο κλειδί αυτού του PC και συνδεθείτε ξανά.

## What is to be installed, before it is

setup-confirm-title = Επιβεβαίωση εγκατάστασης
setup-confirm-daemon = Μηχανήματα για εγκατάσταση του Daemon
setup-confirm-daemon-note = Το Daemon είναι μια εφαρμογή που εκτελείται συνεχώς, ώστε το Gasho να ελέγχει τους πράκτορες.
setup-confirm-windows = Το Daemon δεν μπορεί να εγκατασταθεί μέσω SSH σε μηχανήματα Windows.
setup-relay = Διακομιστής αναμετάδοσης
setup-relay-note = Το Gasho χρειάζεται έναν διακομιστή αναμετάδοσης με τον οποίο συνδέεται κάθε Daemon.
setup-relay-windows = Σε μηχάνημα Windows εγκαθιστάτε μόνοι σας τον διακομιστή αναμετάδοσης. Ανοίξτε αυτό το αρχείο στο μηχάνημα που επιλέξατε. Για να συνδέονται άλλα μηχανήματα, επιτρέψτε εκεί τη θύρα TCP 7742 στο Τείχος προστασίας των Windows.
setup-relay-windows-off = Ο διακομιστής αναμετάδοσης δεν εκτελείται στο { $machine }. Ανοίξτε εκεί το αρχείο που κατεβάσατε και δοκιμάστε ξανά.
setup-relay-best = Προτεινόμενο
setup-relay-find = Αναζήτηση μηχανήματος
setup-relay-none = Δεν βρέθηκαν μηχανήματα.
setup-install = Εγκατάσταση
setup-terminal-run = Εκτελέστε αυτή την εντολή σε ένα τερματικό στο { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Εγκατάσταση άλλου λογισμικού
setup-software-none = Χρειάζεται τουλάχιστον ένα από τα εξής: Claude Code, Codex, Antigravity, Qwen Code.
setup-install-all = Εγκατάσταση σε όλα
setup-login = Σύνδεση
setup-git-set = Ρύθμιση
setup-choose-machine = Επιλογή μηχανήματος για το { $product }
setup-do-install = Εγκατάσταση στο { $machine }
setup-do-login = Σύνδεση λογαριασμού στο { $machine }
setup-do-git = Ρύθμιση στο { $machine }
setup-waiting = Σε αναμονή
setup-installing = Εγκατάσταση…
setup-failed = Απέτυχε
setup-logged-in = Συνδέθηκε
setup-git-done = Ρυθμίστηκε
setup-optional = Προαιρετικό
setup-left = { $count ->
    [one] Απομένει { $count } μηχάνημα
   *[other] Απομένουν { $count } μηχανήματα
}
setup-installing-on = Εγκατάσταση σε: { $machines }
setup-core-installing = Εγκατάσταση του διακομιστή αναμετάδοσης και του Daemon…
setup-not-installed = Δεν ήταν δυνατή η εγκατάσταση στο { $machine }: { $product }
setup-relay-unreachable = Δεν είναι δυνατή η σύνδεση με το { $host }. Ελέγξτε τη διεύθυνση και αν εκτελείται ο διακομιστής αναμετάδοσης.
setup-relay-shut-out = Ο διακομιστής αναμετάδοσης στο { $host } δεν δέχεται συνδέσεις από το Tailscale. Προσθέστε GASHO_ALLOW_NETS=lan,tailscale στο ~/.config/gasho/hub.env σε εκείνο το μηχάνημα και επανεκκινήστε το gasho-hub.
setup-relay-another = Το { $server } δεν είναι ο διακομιστής αναμετάδοσης που επιλέξατε. Ελέγξτε τη διεύθυνση.
setup-daemon-left = Δεν ήταν δυνατή η κατάργηση της καταχώρισης του Daemon στο { $machine }. Σταματήστε εκεί το Daemon από ένα τερματικό.
setup-open = Άνοιγμα του Gasho
setup-quick-title-mac = Το Gasho σε αυτό το Mac
setup-quick-title-pc = Το Gasho σε αυτό το PC
setup-quick-installing-mac = Εγκατάσταση σε αυτό το Mac…
setup-quick-installing-pc = Εγκατάσταση σε αυτό το PC…
setup-quick-agent = Εγκατάσταση πράκτορα
setup-quick-failed = { $count ->
    [one] Δεν ήταν δυνατή η εγκατάσταση { $count } στοιχείου
   *[other] Δεν ήταν δυνατή η εγκατάσταση { $count } στοιχείων
}

## The terms agreed to before a product is installed

setup-terms-title = Εγκατάσταση του { $product }
setup-terms-note = Με την εγκατάσταση αποδέχεστε τους παρακάτω όρους.
setup-terms-on = Εγκατάσταση σε: { $machines }
setup-terms-use = Όροι χρήσης
setup-terms-commercial = Εμπορικοί όροι
setup-terms-consumer = Όροι για καταναλωτές
setup-terms-open = Άνοιγμα: { $terms } ({ $maker })
setup-agree = Αποδοχή και εγκατάσταση

## Logging in, and Git

setup-login-title = Σύνδεση στον λογαριασμό του { $product } στο { $machine }
setup-quick-login = Σύνδεση στον λογαριασμό του { $product }
setup-login-next = Επόμενη σύνδεση στον λογαριασμό σε: { $machines }
setup-git-title = Ρύθμιση του Git
setup-git-note = Αυτό το όνομα και η διεύθυνση email καταγράφονται στα commit.
setup-git-on = Μηχανήματα: { $machines }
setup-git-name = Όνομα
setup-git-email = Διεύθυνση email
setup-git-required = Εισαγάγετε όνομα και διεύθυνση email.
setup-git-email-invalid = Ελέγξτε τη μορφή της διεύθυνσης email.

## The server the person has already

setup-hub-title = Σύνδεση με διακομιστή αναμετάδοσης
setup-hub-address = Διεύθυνση διακομιστή αναμετάδοσης
setup-hub-required = Εισαγάγετε τη διεύθυνση του διακομιστή αναμετάδοσης.
setup-hub-invalid = Ελέγξτε τη μορφή της διεύθυνσης.
