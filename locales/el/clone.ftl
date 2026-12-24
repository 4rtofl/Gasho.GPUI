# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Έναρξη νέας συνεδρίας
clone-launch-note = Ξεκινά μια συνεδρία σε διακομιστή εργασίας. Μπορείτε να γράφετε σε αυτήν από το Gasho.
clone-launch-note-claude = Ξεκινά το { $command } σε διακομιστή εργασίας. Μπορείτε να γράφετε σε αυτό από το Gasho και να το χειρίζεστε και από την επίσημη εφαρμογή.
clone-launch-no-server = Κανένας διακομιστής εργασίας δεν μπορεί να ξεκινήσει συνεδρία. Χρειάζεται ένας που να είναι συνδεδεμένος και να μπορεί να ανοίγει τερματικά για συνεδρίες (δείτε τη γραμμή για τα τερματικά στο gasho-daemon doctor).
clone-launch-server = Διακομιστής εργασίας
clone-launch-name = Όνομα (προαιρετικό)
clone-launch-name-claude = Όνομα (προαιρετικό, ορατό στην εφαρμογή)
clone-launch-name-by-codex = Αν μείνει κενό, το ορίζει το Codex
clone-launch-name-by-message = Αν μείνει κενό, το πρώτο μήνυμα
clone-launch-name-example = Παράδειγμα: Έρευνα Bobert
clone-launch-agent = Πράκτορας
clone-launch-account-default = { $name } (προεπιλογή)
clone-launch-other-folder = Άλλος φάκελος…
clone-launch-folder-example = /home/rg/repos/… (απόλυτη διαδρομή)
clone-launch-folders-note = Η λίστα έχει τους φακέλους που εμπιστεύεται το Claude Code και τους γονικούς τους φακέλους. Αν το Claude Code δεν εμπιστεύεται ακόμη έναν φάκελο, ερωτάστε αν τον εμπιστεύεστε πριν ξεκινήσει εκεί η συνεδρία.
clone-launch-folders-note-old = Η λίστα έχει τους φακέλους που εμπιστεύεται ήδη το Claude Code. Για να χρησιμοποιήσετε άλλον φάκελο, ξεκινήστε εκεί μία φορά το claude σε τερματικό και δηλώστε ότι τον εμπιστεύεστε.
clone-launch-start = Έναρξη
clone-launch-starting = Έναρξη… (έως 30 δευτερόλεπτα)
clone-launch-started = Η συνεδρία ξεκίνησε.
clone-launch-open = Άνοιγμα συνεδρίας

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Ενημερώστε το gasho-daemon στον { $server } στην έκδοση 0.10.0 ή νεότερη για να δημιουργείτε φακέλους και να κλωνοποιείτε αποθετήρια.
clone-launch-new-folder = Νέος φάκελος
clone-launch-from-github = Κλωνοποίηση από το GitHub
clone-launch-new-folder-name = Όνομα του φακέλου που θα δημιουργηθεί μέσα στον επιλεγμένο
clone-launch-make = Δημιουργία
clone-launch-making = Δημιουργία…
clone-launch-made = Ο φάκελος δημιουργήθηκε και επιλέχθηκε
clone-launch-not-made = Δεν ήταν δυνατή η δημιουργία του φακέλου.
clone-launch-repo = Αποθετήριο (owner/name ή URL του GitHub)
clone-launch-repo-example = Παράδειγμα: owner/repo
clone-launch-clone-name = Όνομα φακέλου (προαιρετικό· αν μείνει κενό, το όνομα του αποθετηρίου)
clone-launch-clone-name-empty = Πληκτρολογήστε όνομα για τον φάκελο της κλωνοποίησης.
clone-launch-clone-note = Εκτελεί { $command } με το GitHub CLI στον { $server }. Το gh πρέπει να είναι συνδεδεμένο σε λογαριασμό. Τα μεγάλα αποθετήρια χρειάζονται λίγα λεπτά.
clone-launch-clone = Κλωνοποίηση
clone-launch-cloning = Κλωνοποίηση…
clone-launch-cloned = Κλωνοποιήθηκε το { $repo }
clone-launch-pick-made = Χρήση αυτού του φακέλου

## Claude Code's question whether to trust the folder

clone-trust-title = Το Claude Code δεν εμπιστεύεται ακόμη αυτόν τον φάκελο
clone-trust-note = Αν τον εμπιστευτείτε, το Claude Code θα μπορεί να διαβάζει και να γράφει τα αρχεία του φακέλου και να εκτελεί εντολές. Χρησιμοποιούνται και οι ρυθμίσεις του φακέλου (όπως οι άδειες και τα hooks στο .claude/settings.json). Να εμπιστεύεστε μόνο όσα δημιουργήσατε εσείς και αποθετήρια που γνωρίζετε καλά. Το Claude Code θυμάται την επιλογή σας και δεν θα ερωτηθείτε ξανά.
clone-trust-warnings = Προειδοποιήσεις από το Claude Code
clone-trust-mcp = Αν το .mcp.json του φακέλου έχει διακομιστές MCP, το Gasho δεν τους ενεργοποιεί (η συνεδρία ξεκινά με αυτούς απενεργοποιημένους).
clone-trust-start = Εμπιστοσύνη και έναρξη

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Πληκτρολογήστε όνομα φακέλου.
clone-folder-name-spaces = Το όνομα του φακέλου δεν μπορεί να αρχίζει ή να τελειώνει με κενό.
clone-folder-name-reserved = Αυτό το όνομα δεν μπορεί να χρησιμοποιηθεί.
clone-folder-name-slash = Το όνομα του φακέλου δεν μπορεί να περιέχει /.
clone-folder-name-control = Το όνομα του φακέλου δεν μπορεί να περιέχει αλλαγές γραμμής ή χαρακτήρες ελέγχου.
clone-folder-name-dash = Το όνομα δεν μπορεί να αρχίζει με «-».
clone-folder-name-long = Το όνομα του φακέλου είναι πολύ μεγάλο.
clone-repo-empty = Πληκτρολογήστε το αποθετήριο που θα κλωνοποιηθεί.
clone-repo-long = Το όνομα ή το URL του αποθετηρίου είναι πολύ μεγάλο.
clone-repo-form = Πληκτρολογήστε το αποθετήριο ως «owner/name» ή με το URL του στο GitHub.
clone-parent-empty = Πληκτρολογήστε τον φάκελο όπου θα γίνει η κλωνοποίηση.
clone-parent-not-absolute = Πληκτρολογήστε την απόλυτη διαδρομή του φακέλου όπου θα γίνει η κλωνοποίηση.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Αποθετήριο για κλωνοποίηση (owner/name ή URL)
clone-search-place = Βρείτε φάκελο ή γράψτε διαδρομή από /
clone-search-name = Όνομα φακέλου
clone-step-repo = Αποθετήριο
clone-step-place = Τοποθεσία
clone-step-name = Όνομα
clone-step-clone = Κλωνοποίηση
clone-status-cloning = Κλωνοποίηση
clone-status-registering = Προσθήκη στην πλαϊνή γραμμή
clone-status-done = Ολοκληρώθηκε
clone-status-not-registered = Η προσθήκη απέτυχε

## Its list where no working server can clone

clone-no-server = Κανένας διακομιστής εργασίας δεν μπορεί να κάνει κλωνοποίηση
clone-no-server-note = Χρειάζεται συνδεδεμένος διακομιστής εργασίας με gasho-daemon 0.10.0 ή νεότερο.
clone-servers = Διακομιστές εργασίας
clone-server-old = Το gasho-daemon είναι παλαιότερο από το 0.10.0

## Its list of the repositories

clone-repos-mine = Τα αποθετήριά σας στο GitHub
clone-repos-loading = Φόρτωση
clone-repos-matching = Αποθετήρια που ταιριάζουν
clone-repos-no-match = Δεν ταιριάζει κανένα αποθετήριο. Πληκτρολογήστε owner/name ή URL για να κλωνοποιηθεί όπως είναι.
clone-repos-failed = Δεν ήταν δυνατή η λήψη των αποθετηρίων σας
clone-repos-failed-hint = Πληκτρολογήστε owner/name ή URL για να κλωνοποιηθεί όπως είναι.
clone-repo-typed = Κλωνοποιεί ακριβώς ό,τι πληκτρολογήσατε

## Its list of the folders to clone into

clone-place-typed = Ο φάκελος που πληκτρολογήσατε
clone-place-repos = { $count ->
    [one] Έχει { $count } αποθετήριο που έχετε προσθέσει
   *[other] Έχει { $count } αποθετήρια που έχετε προσθέσει
}
clone-place-holder = { $count ->
    [one] Έχει { $count } αξιόπιστο φάκελο
   *[other] Έχει { $count } αξιόπιστους φακέλους
}
clone-place-trusted = Το Claude Code τον εμπιστεύεται
clone-place-no-match = Δεν ταιριάζει κανένας φάκελος. Πληκτρολογήστε μια διαδρομή που αρχίζει με / για να γίνει εκεί η κλωνοποίηση.
clone-place-server-offline = Offline, δεν μπορεί να κάνει κλωνοποίηση τώρα
clone-place-server-old = Αδύνατη κλωνοποίηση: gasho-daemon παλαιότερο από το 0.10.0

## Its folder's name

clone-name-at = Κλωνοποίηση σε
clone-name-does = Κλωνοποιεί το { $repo } στον { $server }
clone-name-taken = Αυτός ο φάκελος υπάρχει ήδη. Χρησιμοποιήστε άλλο όνομα.
clone-name-server-offline = Δεν είναι δυνατή τώρα η κλωνοποίηση στον { $server }, επειδή είναι offline. Επιλέξτε άλλη τοποθεσία.
clone-name-server-old = Δεν είναι δυνατή τώρα η κλωνοποίηση στον { $server }, επειδή το gasho-daemon του είναι παλαιότερο από το 0.10.0. Επιλέξτε άλλη τοποθεσία.

## The clone as it goes, and how it ended

clone-stage-register = Προσθήκη στην πλαϊνή γραμμή
clone-stage-wait = Τα μεγάλα αποθετήρια μπορεί να χρειαστούν έως 10 λεπτά. Δεν μπορείτε να κλείσετε αυτό το παράθυρο μέχρι να ολοκληρωθεί.
clone-done-start = Έναρξη συνεδρίας εδώ
clone-failed = Η κλωνοποίηση απέτυχε
clone-failed-unknown = Η κλωνοποίηση απέτυχε.
clone-failed-again = Επιλογή άλλου αποθετηρίου
clone-not-registered = Κλωνοποιήθηκε, αλλά η προσθήκη απέτυχε
clone-not-registered-unknown = Η αιτία είναι άγνωστη.
clone-not-registered-again = Νέα προσπάθεια προσθήκης

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Ίσως δεν κλωνοποιήθηκε
clone-lost-cloning-hub = Η σύνδεση με τον διακομιστή Gasho χάθηκε κατά την κλωνοποίηση. Η κλωνοποίηση ίσως συνεχίζεται στον διακομιστή εργασίας.
clone-lost-cloning-server = Ο διακομιστής εργασίας έχασε τη σύνδεσή του με τον διακομιστή Gasho κατά την κλωνοποίηση. Η κλωνοποίηση ίσως συνεχίζεται εκεί.
clone-lost-cloning-hint = Αυτός ο φάκελος θα υπάρχει μόλις ολοκληρωθεί η κλωνοποίηση. { $register }
clone-lost-cloning-server-hint = Αυτός ο φάκελος θα υπάρχει μόλις ολοκληρωθεί η κλωνοποίηση. Περιμένετε να συνδεθεί ξανά ο διακομιστής εργασίας. { $register }
clone-lost-registering = Κλωνοποιήθηκε, αλλά ίσως δεν προστέθηκε
clone-lost-registering-hub = Η σύνδεση με τον διακομιστή Gasho χάθηκε κατά την προσθήκη.
clone-lost-registering-server = Ο διακομιστής εργασίας έχασε τη σύνδεσή του με τον διακομιστή Gasho κατά την προσθήκη.
clone-lost-registering-hint = Δεν είναι στη λίστα της πλαϊνής γραμμής; { $register }
clone-lost-registering-server-hint = Δεν είναι στη λίστα της πλαϊνής γραμμής ούτε αφού συνδεθεί ξανά ο διακομιστής εργασίας; { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Δημιουργήθηκε ο φάκελος: { $path }
clone-left-folder-not-made = Δεν ήταν δυνατή η δημιουργία του φακέλου: { $why }
clone-left-cloned = Κλωνοποιήθηκε στο { $path }
clone-left-not-cloned = Η κλωνοποίηση απέτυχε: { $why }
clone-left-needs-trust = Το Claude Code ρωτά αν εμπιστεύεστε τον φάκελο. Ξεκινήστε ξανά τη συνεδρία για να απαντήσετε.

## The panel that adds a repository, beside the worktrees' title

clone-add = Προσθήκη αποθετηρίου
clone-add-search = Αναζήτηση ή διαδρομή που αρχίζει με /
clone-add-from-github = Κλωνοποίηση από το GitHub…
clone-add-offered = Αποθετήρια για προσθήκη
clone-add-typed = Ο φάκελος που πληκτρολογήσατε
clone-add-unreadable = Αποθετήρια που δεν διαβάζονται
clone-add-unregister = Αφαίρεση
clone-add-done = Προστέθηκε
clone-add-start = Έναρξη συνεδρίας
clone-add-registered = Έχει ήδη προστεθεί
clone-add-failed = Η προσθήκη απέτυχε.
clone-add-refused = Προσθήκη του { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = Δεν υπάρχουν διακομιστές εργασίας.
clone-add-none-connected = Κανένας διακομιστής εργασίας δεν είναι συνδεδεμένος.
clone-add-server-offline = Ο { $server } είναι offline. Μπορείτε να προσθέσετε αποθετήρια μόλις συνδεθεί.
clone-add-server-old = Το gasho-daemon στον { $server } είναι πολύ παλιό και δεν μπορεί να προσθέσει αποθετήρια. Ενημερώστε το gasho-daemon.
clone-add-offers-old = Το gasho-daemon στον { $server } είναι πολύ παλιό και δεν μπορεί να προτείνει αποθετήρια. Ενημερώστε το gasho-daemon για να δείτε προτάσεις.
clone-add-no-match =
    Δεν ταιριάζει κανένα αποθετήριο.
    Πληκτρολογήστε μια διαδρομή που αρχίζει με / για να προσθέσετε φάκελο που δεν είναι στη λίστα.
clone-add-none-trusted =
    Δεν υπάρχουν αποθετήρια Git στους φακέλους που εμπιστεύεται το Claude Code.
    Πληκτρολογήστε μια διαδρομή που αρχίζει με / για να προσθέσετε άλλον φάκελο.
clone-add-all-registered =
    Όλα τα αποθετήρια που βρέθηκαν έχουν ήδη προστεθεί.
    Πληκτρολογήστε μια διαδρομή που αρχίζει με / για να προσθέσετε άλλον φάκελο.

## The sidebar's list while it is empty

clone-add-none-yet = Δεν υπάρχουν ακόμη αποθετήρια.
clone-add-none-shown = Δεν υπάρχουν αποθετήρια για εμφάνιση.
