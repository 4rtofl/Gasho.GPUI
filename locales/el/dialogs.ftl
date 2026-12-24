# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Για να το χρησιμοποιήσετε, ενημερώστε το gasho-daemon στον { $name } στην έκδοση 0.9.0 ή νεότερη.
dialogs-working-server = Διακομιστής εργασίας
dialogs-sessions = { $count ->
    [one] { $count } συνεδρία
   *[other] { $count } συνεδρίες
}
dialogs-rename-run = Μετονομασία
dialogs-renaming = Μετονομασία…
dialogs-not-renamed = Η μετονομασία απέτυχε
dialogs-not-deleted = Η διαγραφή απέτυχε
dialogs-not-removed = «{ $name }»: { $error }
dialogs-session-gone = Η συνεδρία δεν βρέθηκε

## Registering repositories

dialogs-repos-title = Διαχείριση αποθετηρίων
dialogs-repos-note = Τα worktree των αποθετηρίων που προσθέτετε εμφανίζονται στην πλαϊνή γραμμή ακόμη και χωρίς συνομιλία στο Gasho. Κάθε διακομιστής εργασίας έχει τα δικά του αποθετήρια.
dialogs-repos-no-server = Δεν υπάρχουν διακομιστές εργασίας.
dialogs-repos-old = Το gasho-daemon σε αυτόν τον διακομιστή εργασίας είναι πολύ παλιό και δεν μπορεί να προσθέσει αποθετήρια. Ενημερώστε το gasho-daemon.
dialogs-repos-offline = Τα αποθετήρια που έχετε προσθέσει θα εμφανιστούν εδώ μόλις συνδεθεί.
dialogs-repos-none = Δεν έχουν προστεθεί αποθετήρια.
dialogs-repos-worktrees = { $count } worktree
dialogs-repos-unregister = Αφαίρεση
dialogs-repos-unregistering = Αφαίρεση…
dialogs-repos-not-unregistered = Η αφαίρεση απέτυχε.
dialogs-repos-offered = Αποθετήρια για προσθήκη
dialogs-repos-search = Φιλτράρισμα ανά όνομα ή διαδρομή αποθετηρίου
dialogs-repos-no-match = Δεν ταιριάζει κανένα αποθετήριο.
dialogs-repos-offers-old = Το gasho-daemon σε αυτόν τον διακομιστή εργασίας είναι πολύ παλιό και δεν μπορεί να προτείνει αποθετήρια. Ενημερώστε το gasho-daemon για να δείτε προτάσεις.
dialogs-repos-none-trusted = Δεν υπάρχουν αποθετήρια Git στους φακέλους που εμπιστεύεται το Claude Code.
dialogs-repos-all-registered = Όλα τα αποθετήρια στους φακέλους που εμπιστεύεται το Claude Code έχουν ήδη προστεθεί.
dialogs-repos-other-folder = Προσθέστε φάκελο που δεν είναι στη λίστα (για worktree ή για φάκελο με worktree, προστίθεται το αποθετήριό τους)
dialogs-repos-register = Προσθήκη
dialogs-repos-not-absolute = Πληκτρολογήστε την απόλυτη διαδρομή του φακέλου.
dialogs-repos-registered = Προστέθηκε: { $path }
dialogs-repos-not-registered = Η προσθήκη απέτυχε.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Αφαίρεση αυτού του αποθετηρίου;
dialogs-repo-unregister-does = Αφαιρεί το { $name } από τα αποθετήρια που έχουν προστεθεί στον { $server }. Οι φάκελοι και τα αρχεία του δεν διαγράφονται.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree με συνεδρίες ({ $sessions }) μένει στη λίστα και μετά την αφαίρεση.
   *[other] { $count } worktree με συνεδρίες ({ $sessions }) μένουν στη λίστα και μετά την αφαίρεση.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree χωρίς συνεδρίες φεύγει από τη λίστα.
   *[other] { $count } worktree χωρίς συνεδρίες φεύγουν από τη λίστα.
}
dialogs-repo-unregister-run = Αφαίρεση
dialogs-repo-unregister-running = Αφαίρεση…
dialogs-repo-unregister-failed = Δεν ήταν δυνατή η αφαίρεση του αποθετηρίου.

## Naming a worktree, and several at once

dialogs-worktree-name-note = Η πλαϊνή γραμμή δείχνει αυτό το όνομα αντί για τον κλάδο, σε κάθε συσκευή. Διαγράψτε το όνομα για να εμφανίζεται ξανά ο κλάδος.
dialogs-worktree-name-clear = Διαγραφή ονόματος
dialogs-worktree-names-title = Μετονομασία { $count } worktree
dialogs-worktree-names-note = Αντικαθιστά παντού το κείμενο που αναζητάτε στα τρέχοντα ονόματα (ή στον κλάδο, όπου δεν υπάρχει όνομα).
dialogs-worktree-names-search = Αναζήτηση
dialogs-worktree-names-replace = Αντικατάσταση με
dialogs-worktree-names-cleared = { $branch } (χωρίς όνομα)
dialogs-worktree-names-unchanged = Καμία αλλαγή
dialogs-worktree-names-run = Μετονομασία { $count }

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Διαγραφή αυτού του worktree;
dialogs-worktree-remove-does = Διαγράφει τα αρχεία στον δίσκο (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Τερματίζει τη { $count } συνεδρία που περιέχει και διαγράφει τα αρχεία στον δίσκο (git worktree remove).
   *[other] Τερματίζει τις { $count } συνεδρίες που περιέχει και διαγράφει τα αρχεία στον δίσκο (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Τερματίζει το Claude Code στη { $count } συνεδρία που περιέχει και διαγράφει τα αρχεία στον δίσκο (git worktree remove).
   *[other] Τερματίζει το Claude Code στις { $count } συνεδρίες που περιέχει και διαγράφει τα αρχεία στον δίσκο (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }Όσες συνεδρίες εργάζονται ακόμη σταματούν στη μέση.
dialogs-worktree-remove-kept = Οι συνομιλίες παραμένουν στον { $server }.
dialogs-worktree-remove-branch = Διαγραφή και του τοπικού κλάδου { $branch }
dialogs-worktree-remove-forced = Απόρριψη αλλαγών και διαγραφή
dialogs-worktree-no-branch = (κανένας)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } αλλαγή χωρίς commit
   *[other] { $count } αλλαγές χωρίς commit
}
dialogs-changes-unpushed = { $count } commit χωρίς push
dialogs-worktree-kept = Δεν διαγράφηκε, επειδή έχει { $changes }. Αν το διαγράψετε, θα χαθούν.
dialogs-worktree-removing = Διαγράφεται.
dialogs-worktree-server-gone = Ο διακομιστής εργασίας του δεν είναι πια στη λίστα.
dialogs-bulk-remove-title = Διαγραφή { $count } worktree;
dialogs-bulk-remove-kept = Οι συνομιλίες παραμένουν στους διακομιστές εργασίας τους.
dialogs-bulk-remove-left-out = Worktree που δεν θα διαγραφούν
dialogs-bulk-remove-branches = Διαγραφή και των τοπικών κλάδων τους
dialogs-bulk-remove-has = Έχει { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree δεν διαγράφηκε, επειδή έχει αλλαγές χωρίς commit ή commit χωρίς push. Αν το διαγράψετε, θα χαθούν.
   *[other] { $count } worktree δεν διαγράφηκαν, επειδή έχουν αλλαγές χωρίς commit ή commit χωρίς push. Αν τα διαγράψετε, αυτές οι αλλαγές θα χαθούν.
}
dialogs-bulk-remove-done = Διαγράφηκε
dialogs-bulk-remove-run = Διαγραφή { $count } worktree
dialogs-bulk-remove-running = Διαγραφή… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Μεταφορά των συνομιλιών αυτού του worktree στο Gasho;
dialogs-end-outside-note = Τερματίζει το Claude Code στις παρακάτω συνομιλίες, που είναι ανοιχτές εκτός Gasho (στο Orca ή σε τερματικό).
dialogs-end-outside-working = Τερματίζει το Claude Code στις παρακάτω συνομιλίες, που είναι ανοιχτές εκτός Gasho (στο Orca ή σε τερματικό). Όσες βρίσκονται σε εξέλιξη σταματούν στη μέση.
dialogs-end-outside-kept = Οι συνομιλίες παραμένουν στον { $server }. Όσες θέλετε να συνεχίσετε μπορείτε να τις ανοίξετε ξανά στο Gasho, από τις προηγούμενες συνομιλίες αριστερά από τις καρτέλες.
dialogs-end-outside-run = Τερματισμός Claude Code
dialogs-end-outside-running = Τερματισμός…
dialogs-end-outside-failed = Δεν ήταν δυνατός ο τερματισμός του Claude Code
dialogs-end-outside-changed = Οι συνομιλίες ή η κατάστασή τους άλλαξαν. Ελέγξτε τη λίστα και πατήστε ξανά «Τερματισμός Claude Code».
dialogs-end-outside-none-left = Δεν απομένουν συνεδρίες εκτός Gasho για τερματισμό.
dialogs-end-outside-no-server = Ο διακομιστής εργασίας δεν βρέθηκε.
dialogs-end-outside-offline = Ο διακομιστής εργασίας είναι offline.
dialogs-end-outside-old = Αυτός ο διακομιστής εργασίας δεν μπορεί να τερματίσει συνεδρίες εκτός Gasho.

## Forking a session

dialogs-fork-title = Διακλάδωση
dialogs-fork-note = Ξεκινά μια νέα συνεδρία στον ίδιο φάκελο, με τη συνομιλία έως τώρα. Μπορείτε να συνεχίσετε να χρησιμοποιείτε την αρχική συνεδρία.
dialogs-fork-name = Όνομα της νέας συνεδρίας (εμφανίζεται και στην επίσημη εφαρμογή)
dialogs-fork-name-codex = Όνομα της νέας συνεδρίας (εμφανίζεται και στο Codex)
dialogs-fork-name-of = { $name } (διακλάδωση)
dialogs-fork-name-empty = Πληκτρολογήστε ένα όνομα.
dialogs-fork-name-long = Το όνομα μπορεί να έχει έως 60 χαρακτήρες.
dialogs-fork-name-control = Το όνομα δεν μπορεί να περιέχει αλλαγές γραμμής ή χαρακτήρες ελέγχου.
dialogs-fork-account-own = { $name } (όπως στην αρχική συνεδρία)
dialogs-fork-run = Διακλάδωση
dialogs-fork-running = Έναρξη…
dialogs-fork-failed = Δεν ήταν δυνατή η διακλάδωση της συνεδρίας.
dialogs-fork-opened = Η συνεδρία της διακλάδωσης άνοιξε.

## Renaming a session

dialogs-session-rename-claude = Αλλάζει το όνομα στο Gasho και στην επίσημη εφαρμογή. Το Claude Code ενημερώνεται με /rename (αν εργάζεται, μόλις ολοκληρώσει).
dialogs-session-rename-codex = Αλλάζει το όνομα στο Gasho και στο Codex.
dialogs-session-rename-antigravity = Αλλάζει το όνομα στο Gasho. Ο τίτλος της συνομιλίας στο Antigravity μένει όπως είναι.
dialogs-session-rename-qwen = Αλλάζει το όνομα στο Gasho. Ο τίτλος της συνομιλίας στο Qwen Code μένει όπως είναι.
dialogs-session-renamed = Το όνομα άλλαξε.
dialogs-session-not-renamed = Δεν ήταν δυνατή η αλλαγή του ονόματος.

## Deleting a session

dialogs-session-remove-title = Διαγραφή αυτής της συνεδρίας;
dialogs-session-remove-does = Αφαιρεί τη συνεδρία «{ $name }» από τη λίστα του Gasho.
dialogs-session-remove-does-claude = Τερματίζει το Claude Code στη συνεδρία «{ $name }» και την αφαιρεί από τη λίστα του Gasho.
dialogs-session-remove-stops = { " " }Η εργασία της σταματά στη μέση.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } μήνυμα που περιμένει αποστολή δεν θα σταλεί.
   *[other] { " " }{ $count } μηνύματα που περιμένουν αποστολή δεν θα σταλούν.
}
dialogs-session-remove-kept = Η συνομιλία παραμένει στον { $server }. Μπορείτε να την ανοίξετε ξανά από τις προηγούμενες συνομιλίες αριστερά από τις καρτέλες.
dialogs-session-remove-kept-terminal = Η συνομιλία παραμένει στον { $server }. Μπορείτε να την ανοίξετε ξανά με { $command } σε τερματικό.
dialogs-session-remove-kept-codex = Η συνομιλία παραμένει στο Codex. Μπορείτε να την ανοίξετε με codex resume στον { $server }.
dialogs-session-remove-kept-agent = Η συνομιλία παραμένει στο { $agent } στον { $server }. Μπορείτε να την ανοίξετε ξανά από τις προηγούμενες συνομιλίες αριστερά από τις καρτέλες (χωρίς τις εικόνες που στείλατε).

## The menus a right click opens

dialogs-menu-rename = Μετονομασία…
dialogs-menu-delete = Διαγραφή…
dialogs-menu-unregister = Αφαίρεση…
dialogs-menu-unregister-named = Αφαίρεση { $name }…
dialogs-menu-worktrees = { $count ->
    [one] { $count } επιλεγμένο worktree
   *[other] { $count } επιλεγμένα worktree
}
dialogs-menu-worktrees-kept = Κανένα από τα επιλεγμένα worktree δεν μπορεί να διαγραφεί.
dialogs-menu-fork = Διακλάδωση…
dialogs-menu-pin = Καρφίτσωμα καρτέλας
dialogs-menu-unpin = Ξεκαρφίτσωμα καρτέλας
dialogs-menu-account-add = Προσθήκη στον { $server }
dialogs-menu-account-add-old = Ενημερώστε πρώτα το gasho-daemon
dialogs-menu-account-default = Ως προεπιλογή για { $provider }
dialogs-menu-account-cvp = CVP ενεργό
dialogs-menu-account-cvp-note = Εμφάνιση της ένδειξης «CVP» δίπλα στο όνομα του μοντέλου στις συνεδρίες Opus, Sonnet και Mythos
dialogs-menu-account-remove = Αφαίρεση…
dialogs-menu-account-logout = Αποσύνδεση…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Επιβεβαίωση
dialogs-plugin-button-yes = Συνέχεια
