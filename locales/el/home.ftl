# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Αρχική
home-server-count = { $count ->
    [one] { $count } διακομιστής εργασίας
   *[other] { $count } διακομιστές εργασίας
}
home-session-count = { $count ->
    [one] { $count } συνεδρία
   *[other] { $count } συνεδρίες
}
home-new-session = Νέα συνεδρία
home-reset-order = Επαναφορά διάταξης
home-reset-order-tip = Επαναφέρει τα πλακίδια στην αρχική τους σειρά
home-order-not-saved = Δεν ήταν δυνατή η αποθήκευση της σειράς των πλακιδίων. { $error }
home-tile-move = Σύρετε για μετακίνηση (ή με τα πλήκτρα βέλους)

## The numbers at the top

home-busy = Εργάζεται
home-waiting = Σας περιμένει
home-idle = Σε αδράνεια
home-sent = Απεσταλμένες προτροπές
home-tokens = Token
home-names-more = { $names } + { $count } ακόμη
home-names-none = Καμία
home-last-day = Τελευταίο 24ωρο
home-last-day-both = Τελευταίο 24ωρο, Claude Code/Codex
home-last-day-subagents = Τελευταίο 24ωρο + υποπράκτορες
home-day-before = Σε σύγκριση με το προηγούμενο 24ωρο
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Συνεδρίες
home-sessions-none = Δεν έχουν ξεκινήσει ακόμη συνεδρίες από το Gasho.
home-sessions-loading = Αναμονή για τη λίστα…
home-start-session = Έναρξη συνεδρίας
home-show-less = Εμφάνιση λιγότερων
home-show-all = Εμφάνιση όλων ({ $count })
home-queued = { $count } στην ουρά
home-session-tokens = { $total } token
home-session-tokens-with = Token που έχει χρησιμοποιήσει έως τώρα αυτή η συνεδρία (μαζί με τους υποπράκτορες)
home-session-tokens-without = Token που έχει χρησιμοποιήσει έως τώρα αυτή η συνεδρία (χωρίς τους υποπράκτορες)
home-cost = ${ $cost }
home-needs-permission = Αίτημα άδειας
home-needs-answer = Αναμονή απάντησης
home-waits-for-answer = Περιμένει να απαντήσετε σε ερώτηση
home-waits-for-plan = Περιμένει να εγκρίνετε το σχέδιο
home-waits = Σας περιμένει

## The notifications

home-notifications = Ειδοποιήσεις
home-notifications-count = { " " }({ $count })
home-notifications-spread = Λίστα
home-notifications-stack = Στοίβα
home-notifications-read = Όλες διαβασμένες
home-notifications-none = Δεν υπάρχουν νέες ειδοποιήσεις

## The tokens

home-breakdown = Ανάλυση token (τελευταίο 24ωρο)
home-breakdown-none = Δεν χρησιμοποιήθηκαν token το τελευταίο 24ωρο.
home-tokens-input = Είσοδος
home-tokens-output = Έξοδος
home-tokens-cache-write = Εγγραφή στην κρυφή μνήμη
home-tokens-cache-read = Ανάγνωση από την κρυφή μνήμη
home-tokens-cache-read-note = Η ανάγνωση από την κρυφή μνήμη είναι η έως τώρα συνομιλία, που διαβάζεται ξανά κάθε φορά.
home-heatmap = Χάρτης θερμότητας token
home-heatmap-loading = Φόρτωση…
home-heatmap-none = Δεν έχουν χρησιμοποιηθεί ακόμη token. Μόλις μια συνεδρία που ξεκίνησε από το Gasho χρησιμοποιήσει token, εδώ θα εμφανίζεται η ποσότητα για κάθε ημέρα.
home-heatmap-outdated = Κανένα gasho-daemon δεν στέλνει τα token ανά ημέρα. Ενημερώστε το gasho-daemon για να εμφανίζονται εδώ.
home-heatmap-note = Οι ημέρες είναι σε ώρα Ιαπωνίας. Περιλαμβάνονται οι υποπράκτορες.
home-heatmap-note-both = Οι ημέρες είναι σε ώρα Ιαπωνίας. Οι υποπράκτορες περιλαμβάνονται για το Claude Code, αλλά όχι για το Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = token
home-heatmap-less = Λιγότερα
home-heatmap-more = Περισσότερα
home-heatmap-best = Κορύφωση: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } το τελευταίο έτος
home-heatmap-months = { $count ->
    [one] { $total } { $unit } τον τελευταίο { $count } μήνα
   *[other] { $total } { $unit } τους τελευταίους { $count } μήνες
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } την τελευταία { $count } εβδομάδα
   *[other] { $total } { $unit } τις τελευταίες { $count } εβδομάδες
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] Στάλθηκε { $count } αρχείο
   *[other] Στάλθηκαν { $count } αρχεία
}
home-did-send-prompt = Στάλθηκε προτροπή
home-did-what = { $did }: { $what }
home-did-allow = Επιτράπηκε
home-did-allow-always = Επιτρέπεται πάντα
home-did-deny = Δεν επιτράπηκε
home-did-answer = Απαντήθηκε ερώτηση
home-did-approve = Εγκρίθηκε το σχέδιο
home-did-revise = Ζητήθηκαν αλλαγές στο σχέδιο
home-did-answer-permission = Απαντήθηκε αίτημα άδειας
home-did-stop-at-question = Διακοπή χωρίς απάντηση στην ερώτηση
home-did-stop-at-plan = Διακοπή χωρίς έγκριση του σχεδίου
home-did-screen = Ενέργεια στην οθόνη
home-did-screen-times = { $count ->
    [one] { $count } ενέργεια στην οθόνη
   *[other] { $count } ενέργειες στην οθόνη
}
home-did-screen-times-on = { $count ->
    [one] { $count } ενέργεια στην οθόνη · { $device }
   *[other] { $count } ενέργειες στην οθόνη · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } ενέργεια στην οθόνη · { $device } και άλλες
   *[other] { $count } ενέργειες στην οθόνη · { $device } και άλλες
}
home-did-enable-plugin = Ενεργοποιήθηκε πρόσθετο
home-did-disable-plugin = Απενεργοποιήθηκε πρόσθετο
home-did-move-plugin = Άλλαξαν οι διακομιστές εργασίας προσθέτου
home-did-set-plugin = Άλλαξε ρύθμιση προσθέτου
home-did-add-plugin = Προστέθηκε πρόσθετο
home-did-update-plugin = Ενημερώθηκε πρόσθετο
home-did-remove-plugin = Αφαιρέθηκε πρόσθετο
home-did-update-daemon = Ενημερώθηκε το gasho-daemon
home-did-open-terminal = Άνοιξε τερματικό
home-did-close-terminal = Έκλεισε τερματικό
home-did-end-terminal = Τερματίστηκε τερματικό
home-did-create-folder = Δημιουργήθηκε φάκελος
home-did-start = Ξεκίνησε
home-did-trust-and-start = Εμπιστοσύνη και έναρξη
home-did-clone = Κλωνοποιήθηκε
home-did-add-repo = Προστέθηκε αποθετήριο
home-did-remove-repo = Αφαιρέθηκε αποθετήριο
home-did-create-file = Δημιουργήθηκε αρχείο
home-did-save-file = Αποθηκεύτηκε αρχείο
home-did-interrupt = Διακόπηκε η εργασία
home-did-stop-task = Διακόπηκε εργασία στο παρασκήνιο
home-did-stop-tasks = Διακόπηκαν όλες οι εργασίες στο παρασκήνιο
home-did-rename = Μετονομάστηκε
home-did-rename-unnamed = Μετονομάστηκε συνεδρία
home-did-fork = Διακλαδώθηκε
home-did-fork-unnamed = Διακλαδώθηκε συνεδρία
home-did-delete = Διαγράφηκε
home-did-delete-unnamed = Διαγράφηκε συνεδρία
home-did-pin = Καρφιτσώθηκε καρτέλα
home-did-unpin = Ξεκαρφιτσώθηκε καρτέλα
home-did-end-outside = Τερματίστηκε συνομιλία εκτός Gasho
home-did-delete-worktree = Διαγράφηκε worktree
home-did-delete-worktree-force = Διαγράφηκε worktree (και οι αλλαγές του)
home-operations = Πρόσφατες ενέργειες
home-operations-none = Δεν υπάρχουν ακόμη ενέργειες.
home-operation-of-plugin = Πρόσθετο
home-operation-of-ended = Συνεδρία που τερματίστηκε

## The working servers

home-machines = Διακομιστές εργασίας
home-machines-none = Δεν έχουν καταχωριστεί διακομιστές εργασίας.
home-machine-sessions = { $count ->
    [one] { $count } συνεδρία
   *[other] { $count } συνεδρίες
}
home-machine-can-update = { $facts } (διαθέσιμη ενημέρωση)
home-machine-offline = Offline · Τελευταία σύνδεση { $when }

## The memory

home-memory = Μνήμη
home-memory-caution = Προσοχή
home-memory-warning = Προειδοποίηση
home-memory-unsupported = Δεν υποστηρίζεται
