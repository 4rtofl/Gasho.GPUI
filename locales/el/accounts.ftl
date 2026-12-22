# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Λογαριασμοί
accounts-note = Οι λογαριασμοί σε κάθε διακομιστή εργασίας: Claude Code, Codex, Antigravity και συνδέσεις API.
accounts-note-two-agents = Οι λογαριασμοί Claude Code και Codex σε κάθε διακομιστή εργασίας.
accounts-no-machines = Δεν υπάρχουν ακόμη διακομιστές εργασίας.
accounts-awaiting-machines = Αναμονή για τη λίστα των διακομιστών εργασίας…
accounts-no-agents = Δεν βρέθηκε ούτε το Claude Code ούτε το Codex.
accounts-agents-untold = Αυτό το gasho-daemon δεν αναφέρει την κατάσταση των πρακτόρων του.
accounts-daemon-too-old = Αυτό το gasho-daemon δεν υποστηρίζει σύνδεση ή αλλαγή λογαριασμού από αυτή την οθόνη. Ενημερώστε το για να τις χρησιμοποιήσετε.
accounts-log-in-by-command = Για να συνδεθείτε, εκτελέστε αυτή την εντολή στον διακομιστή εργασίας.
accounts-none = Δεν υπάρχουν λογαριασμοί.
accounts-none-add = Δεν υπάρχουν λογαριασμοί. Προσθέστε έναν με το +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = Σύνδεση API
accounts-how-claude = Σύνδεση από πρόγραμμα περιήγησης και επικόλληση κωδικού
accounts-how-codex = Εισαγωγή κωδικού συσκευής σε πρόγραμμα περιήγησης
accounts-how-antigravity = Σύνδεση με Google και επικόλληση κωδικού
accounts-how-api = Καταχώριση URL, μοντέλου και κλειδιού API

## An account

accounts-home = Υπάρχουσα σύνδεση σε αυτό το μηχάνημα
accounts-no-address = Λογαριασμός με άγνωστη διεύθυνση
accounts-this-one = αυτός ο λογαριασμός
accounts-state-ready = Έτοιμος για χρήση
accounts-state-logged-out = Δεν έχετε συνδεθεί
accounts-state-unchecked = Ο έλεγχος της κατάστασης απέτυχε
accounts-state-unknown = Άγνωστη κατάσταση
accounts-no-limits = Χωρίς πρόγραμμα Claude.ai, άρα χωρίς όρια χρήσης
accounts-reading-usage = Φόρτωση χρήσης…

## The buttons of the list

accounts-add = Προσθήκη λογαριασμού
accounts-log-in = Σύνδεση
accounts-log-out = Αποσύνδεση
accounts-make-default = Ως προεπιλογή

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] { $count } γύρος του Codex εκτελείται τώρα. Η αλλαγή επανεκκινεί το Codex και διακόπτει αυτόν τον γύρο. Αλλαγή ούτως ή άλλως;
   *[other] { $count } γύροι του Codex εκτελούνται τώρα. Η αλλαγή επανεκκινεί το Codex και διακόπτει αυτούς τους γύρους. Αλλαγή ούτως ή άλλως;
}
accounts-ask-log-out = Αποσύνδεση: { $name };
accounts-ask-log-out-default = Αποσύνδεση: { $name }; Είναι ο προεπιλεγμένος λογαριασμός, οπότε ως προεπιλογή επανέρχεται η υπάρχουσα σύνδεση σε αυτό το μηχάνημα.
accounts-ask-log-out-of = Αποσύνδεση: { $name } ({ $provider });
accounts-ask-log-out-in-use = { $name }: χρησιμοποιείται από τις παρακάτω συνεδρίες. Αν αποσυνδεθείτε, δεν θα μπορούν να συνεχίσουν με αυτόν τον λογαριασμό. Αποσύνδεση ούτως ή άλλως;
accounts-ask-remove-api = Αφαίρεση της σύνδεσης API «{ $name }»; Διαγράφεται και το κλειδί της από αυτό το μηχάνημα.
accounts-ask-remove-api-in-use = Οι παρακάτω συνεδρίες χρησιμοποιούν τη σύνδεση API «{ $name }». Αν την αφαιρέσετε, δεν θα μπορούν να συνεχίσουν με αυτήν. Αφαίρεση ούτως ή άλλως;
accounts-switch-now = Διακοπή και αλλαγή
accounts-log-out-now = Αποσύνδεση
accounts-remove-now = Αφαίρεση

## What was done, under the accounts

accounts-logged-in = Συνδεθήκατε στον λογαριασμό.
accounts-logged-out = Έγινε αποσύνδεση: { $name }.
accounts-removed = Αφαιρέθηκε: { $name }.
accounts-added = Προστέθηκε: { $name }.
accounts-cvp-on = Ενεργοποιήθηκε το CVP: { $name }. Στις συνεδρίες Opus, Sonnet και Mythos αυτού του λογαριασμού εμφανίζεται η ένδειξη «CVP» δίπλα στο όνομα του μοντέλου.
accounts-cvp-off = Απενεργοποιήθηκε το CVP: { $name }.
accounts-switched = Έγινε αλλαγή σε: { $name }. Θα χρησιμοποιείται στις νέες συνεδρίες.
accounts-switched-stopped = { $count ->
    [one] Έγινε αλλαγή σε: { $name }. Διακόπηκε { $count } γύρος του Codex.
   *[other] Έγινε αλλαγή σε: { $name }. Διακόπηκαν { $count } γύροι του Codex.
}
accounts-default-set = Νέα προεπιλογή για { $provider }: { $name }. Θα χρησιμοποιείται στις νέες συνεδρίες.
accounts-default-set-stopped = { $count ->
    [one] Νέα προεπιλογή για { $provider }: { $name }. Διακόπηκε { $count } γύρος του Codex.
   *[other] Νέα προεπιλογή για { $provider }: { $name }. Διακόπηκαν { $count } γύροι του Codex.
}
accounts-failed = Η ενέργεια απέτυχε.

## A login under way

accounts-open-login-page = Σελίδα σύνδεσης
accounts-copy-url = Αντιγραφή URL
accounts-login-page = 1. Ανοίξτε τη σελίδα σύνδεσης και συνδεθείτε.
accounts-login-enter-code = 2. Πληκτρολογήστε αυτόν τον κωδικό στη σελίδα.
accounts-login-paste-code = 2. Επικολλήστε τον κωδικό που δείχνει η σελίδα αφού συνδεθείτε.
accounts-code = Κωδικός
accounts-send-code = Αποστολή
accounts-login-waiting = Αναμονή για ολοκλήρωση της σύνδεσης…
accounts-cancel-login = Ακύρωση

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Προσθήκη λογαριασμού { $provider }
accounts-add-api-title = Καταχώριση σύνδεσης API
accounts-add-saved-on = Θα αποθηκευτεί στον { $machine }
accounts-add-done = Προστέθηκε: { $detail }
accounts-step-page = Ανοίξτε τη σελίδα σύνδεσης και συνδεθείτε
accounts-step-google = Συνδεθείτε με τον λογαριασμό σας Google
accounts-step-enter-code = Πληκτρολογήστε αυτόν τον κωδικό στη σελίδα
accounts-step-paste-code = Επικολλήστε τον κωδικό που δείχνει η σελίδα αφού συνδεθείτε
accounts-step-paste-code-google = Επικολλήστε τον κωδικό εξουσιοδότησης που δείχνει η σελίδα
accounts-step-wait = Περιμένετε να ολοκληρωθεί η σύνδεση
accounts-login-starting = Έναρξη σύνδεσης…
accounts-login-again = Νέα προσπάθεια
accounts-login-not-started = Δεν ήταν δυνατή η έναρξη της σύνδεσης.
accounts-code-refused = Ο κωδικός δεν έγινε δεκτός.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL ενός API συμβατού με αυτό της Anthropic
accounts-api-model = Όνομα μοντέλου
accounts-api-context = Context (προαιρετικό)
accounts-api-key = Κλειδί API
accounts-api-key-note = Αποθηκεύεται μόνο σε αυτόν τον διακομιστή εργασίας. Ο διακομιστής Gasho δεν το κρατά.
accounts-api-key-show = Εμφάνιση κλειδιού
accounts-api-key-hide = Απόκρυψη κλειδιού
accounts-api-name-wrong = Το όνομα πρέπει να έχει 1–{ $max } χαρακτήρες, χωρίς χαρακτήρες ελέγχου.
accounts-api-model-wrong = Το όνομα του μοντέλου πρέπει να έχει 1–{ $max } χαρακτήρες, χωρίς χαρακτήρες ελέγχου.
accounts-api-context-wrong = Το context πρέπει να είναι 1–{ $max } token.
accounts-api-key-wrong = Το κλειδί API πρέπει να είναι μία γραμμή 1–{ $max } byte, χωρίς κενά ή χαρακτήρες ελέγχου.
accounts-api-url-wrong = Το URL δεν είναι έγκυρο.
accounts-api-url-scheme = Το URL πρέπει να αρχίζει με https:// ή http://.
accounts-api-url-login = Το URL δεν μπορεί να περιέχει όνομα χρήστη ή κωδικό πρόσβασης.
accounts-api-url-far = Ένα URL http λειτουργεί μόνο για αυτό το μηχάνημα, για ιδιωτική διεύθυνση ή για διεύθυνση Tailscale. Για οτιδήποτε άλλο χρησιμοποιήστε https.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Αλλαγή λογαριασμού
accounts-switch-about = Κάνει παύση αυτής της συνεδρίας και συνεχίζει την ίδια συνομιλία με τον λογαριασμό που θα επιλέξετε. Η κρυφή μνήμη προτροπών χάνεται, οπότε η επόμενη απάντηση αργεί περισσότερο και καταναλώνει μεγαλύτερο μέρος του ορίου σας.
accounts-switch-about-paused = Αυτή η συνεδρία είναι σε παύση. Όταν συνεχιστεί, θα χρησιμοποιήσει τον λογαριασμό που θα επιλέξετε.
accounts-switch-current = Τρέχων λογαριασμός: { $name }
accounts-switch-run = Αλλαγή
accounts-switch-running = Αλλαγή…
accounts-switch-failed = Δεν ήταν δυνατή η αλλαγή λογαριασμού.
accounts-switch-not-claude = Μόνο οι συνεδρίες του Claude Code μπορούν να αλλάξουν λογαριασμό.
accounts-switch-api-stays = Μια συνομιλία με σύνδεση API δεν μπορεί να αλλάξει λογαριασμό (ώστε το περιεχόμενό της να μη σταλεί σε άλλη υπηρεσία).
accounts-switch-in-turn = Δεν μπορείτε να αλλάξετε λογαριασμό κατά τη διάρκεια ενός γύρου. Αλλάξτε τον όταν η συνεδρία είναι έτοιμη για προτροπή.
accounts-switch-input-waits = Μια προτροπή περιμένει τη σειρά της για αποστολή. Αλλάξτε λογαριασμό όταν σταλεί και η συνεδρία είναι έτοιμη για προτροπή.
accounts-switch-background = Εκτελείται εργασία στο παρασκήνιο. Αλλάξτε λογαριασμό όταν ολοκληρωθεί ή τη διακόψετε.
accounts-switch-no-target = Δεν υπάρχει άλλος λογαριασμός για αλλαγή. Συνδεθείτε από την οθόνη «Λογαριασμοί».
