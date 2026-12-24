# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Αυτοματισμοί
reactions-automations-list = Όλοι οι αυτοματισμοί
reactions-automations-none = Δεν υπάρχουν αυτοματισμοί. Για να δημιουργήσετε έναν, ζητήστε τον σε μια συνεδρία, π.χ. «Όταν γίνεται αξιολόγηση σε PR, εκτέλεσε το /auto-review-triage».
reactions-with-chrome = Με Chrome
reactions-with-chrome-tip = Οι συνεδρίες που ξεκινά έχουν το Claude in Chrome
reactions-draft = Πρόχειρο (δεν έχει αποφασιστεί ακόμη τι κάνει και πότε)
reactions-conditions = Συνθήκες: { $conditions }
reactions-folder-undecided = Δεν έχει αποφασιστεί
reactions-prompt = Προτροπή
reactions-working-server = Εκτελείται σε
reactions-last-run = Τελευταία
reactions-never-ran = Ποτέ

## The list of the Reactions

reactions-new = Νέο Reaction
reactions-group-draft = Πρόχειρα
reactions-group-enabled = Ενεργά
reactions-group-paused = Σε παύση
reactions-enabled = Ενεργός
reactions-paused = Σε παύση
reactions-none-yet = Δεν υπάρχουν ακόμη Reactions
reactions-none-yet-how = Επιλέξτε emoji και όνομα για να δημιουργήσετε ένα και μετά αποφασίστε στη συνομιλία του τι κάνει και πότε.
reactions-older-daemon = Παλιό gasho-daemon σε: { $names }. Οι αυτοματισμοί εκεί δεν εμφανίζονται εδώ. Ενημερώστε το για να τους δείτε ως Reactions.

## A Reaction and its conversation

reactions-not-found = Αυτό το Reaction δεν βρέθηκε. Είτε διαγράφηκε είτε ο διακομιστής εργασίας του είναι offline.
reactions-chat-preparing = Προετοιμασία της συνομιλίας…
reactions-chat-failed = Δεν ήταν δυνατή η προετοιμασία της συνομιλίας.
reactions-offline = Ο { $server } είναι offline. Μόλις συνδεθεί ξανά, μπορείτε να συνεχίσετε από εκεί που σταματήσατε.
reactions-intro-draft = Αποφασίστε σε αυτή τη συνομιλία τι κάνει και πότε. Για παράδειγμα, γράψτε «Όταν μια αξιολόγηση ζητά αλλαγές σε PR του 4rtofl/Gasho.Epic, εκτέλεσε το /auto-review-triage στο worktree του».
reactions-intro = Σε αυτή τη συνομιλία μπορείτε να αλλάξετε το συμβάν, τις συνθήκες και την προτροπή του ή να το βάλετε σε παύση. Κάθε φορά που εκτελείται, εδώ δημοσιεύεται τι έκανε.
reactions-pause = Παύση
reactions-resume = Συνέχιση
reactions-resume-undecided = Μπορείτε να το ενεργοποιήσετε μόλις αποφασιστεί τι κάνει και πότε
reactions-run-now = Εκτέλεση τώρα
reactions-run-undecided = Μπορείτε να το εκτελέσετε μόλις αποφασιστεί τι κάνει και πότε
reactions-run-needs-pr = Αυτό το Reaction εκτελείται στο worktree του κλάδου ενός PR, οπότε δεν μπορεί να εκτελεστεί τώρα χωρίς PR
reactions-run-needs-session = Αυτό το Reaction εκτελείται στον φάκελο μιας συνεδρίας που σταμάτησε, οπότε δεν μπορεί να εκτελεστεί τώρα χωρίς τέτοια συνεδρία
reactions-edit = Αλλαγή ονόματος και emoji
reactions-delete-note = Διαγράφει και τη συνομιλία του.

## Its dialog

reactions-new-note = Επιλέξτε το emoji και το όνομα που εμφανίζονται στην πλαϊνή γραμμή και στη λίστα. Μόλις δημιουργηθεί, αποφασίζετε στη συνομιλία του τι κάνει και πότε.
reactions-edit-note = Αλλάξτε το emoji και το όνομα που εμφανίζονται στην πλαϊνή γραμμή και στη λίστα.
reactions-emoji = Emoji εικονιδίου
reactions-no-emoji = Χωρίς emoji (τα αρχικά του ονόματος)
reactions-create = Δημιουργία
reactions-creating = Δημιουργία…
reactions-name-empty = Πληκτρολογήστε ένα όνομα.
reactions-name-long = Το όνομα μπορεί να έχει έως { $max } χαρακτήρες.
reactions-name-taken = Αυτός ο διακομιστής εργασίας έχει ήδη Reaction με αυτό το όνομα.
reactions-not-created = Η δημιουργία απέτυχε.
reactions-not-run = Η εκτέλεση απέτυχε.

## What starts it (src/automation.rs)

reactions-when-review = Όταν γίνεται αξιολόγηση σε PR του { $repo }
reactions-when-checks = Όταν ολοκληρώνεται το CI σε PR του { $repo }
reactions-when-comment-issue = Όταν γίνεται σχόλιο σε issue του { $repo }
reactions-when-comment-pr = Όταν γίνεται σχόλιο σε PR του { $repo }
reactions-when-comment = Όταν γίνεται σχόλιο σε issue ή PR του { $repo }
reactions-when-review-request = Όταν ζητείται αξιολόγηση σε PR του { $repo }
reactions-when-days = Κάθε { $days } στις { $time }
reactions-when-every-day = Κάθε μέρα στις { $time }
reactions-when-stopped-question = Όταν μια συνεδρία σταματά με ερώτηση
reactions-when-stopped-ended = Όταν μια συνεδρία ολοκληρώνει τον γύρο της
reactions-when-stopped-either = Όταν μια συνεδρία σταματά με ερώτηση ή ολοκληρώνει τον γύρο της
reactions-when-stopped = Όταν μια συνεδρία σταματά
reactions-when-unknown = Έναυσμα που δεν μπορεί να διαβάσει αυτή η έκδοση του Gasho
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = Το worktree του κλάδου του PR
reactions-folder-of-stopped = Ο φάκελος της συνεδρίας που σταμάτησε

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = αξιολόγηση από { $author }
reactions-if-approved = εγκρίθηκε
reactions-if-changes-requested = ζητήθηκαν αλλαγές
reactions-if-commented = με σχόλιο
reactions-if-verdict = η κρίση είναι { $state }
reactions-if-body = το κείμενο περιέχει «{ $body }»
reactions-if-success = οι έλεγχοι πέτυχαν
reactions-if-failure = οι έλεγχοι απέτυχαν
reactions-if-result = το αποτέλεσμα είναι { $state }
reactions-if-comment-by = σχόλιο από { $author }
reactions-requested-of = αίτημα προς { $reviewer }
reactions-requested-of-me = αίτημα προς εσάς
reactions-pr-of = PR από { $author }
reactions-if-session-in = συνεδρία στον φάκελο { $folder }
reactions-if-question = η ερώτηση περιέχει «{ $body }»
reactions-if-last-reply = η τελευταία απάντηση περιέχει «{ $body }»
reactions-if-question-or-reply = η ερώτηση ή η τελευταία απάντηση περιέχει «{ $body }»

## The event that ran it

reactions-event-review = Αξιολόγηση
reactions-event-checks = Τέλος CI
reactions-event-comment = Σχόλιο
reactions-event-review-request = Αίτημα αξιολόγησης
reactions-event-question = Ερώτηση συνεδρίας
reactions-event-turn-ended = Τέλος γύρου
reactions-event-stopped = Η συνεδρία σταμάτησε
reactions-event-schedule = Προγραμματισμός: { $time }
reactions-event-manual = Χειροκίνητη εκτέλεση
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = εγκρίθηκε
reactions-verdict-changes-requested = ζητήθηκαν αλλαγές
reactions-verdict-commented = με σχόλιο
reactions-result-success = πέτυχε
reactions-result-failure = απέτυχε

## What came of a run

reactions-skipped-no-worktree = Παραλείφθηκε, επειδή δεν υπάρχει worktree
reactions-skipped-daily-limit = Παραλείφθηκε, επειδή συμπληρώθηκε το ημερήσιο όριο
reactions-not-started = Η έναρξη απέτυχε
reactions-running = Εκτελείται
reactions-no-reply = Χωρίς κείμενο απάντησης
reactions-open-session = Άνοιγμα συνεδρίας
reactions-session-ended = Η συνεδρία τερματίστηκε

## The records of the runs

reactions-history = Ιστορικό
reactions-history-note = Τι έκαναν τα Reactions κάθε φορά που εκτελέστηκαν
reactions-filter-automations = Φιλτράρισμα ανά όνομα ή συμβάν
reactions-filter = Φιλτράρισμα ανά όνομα ή συμβάν
reactions-runs = { $count ->
    [one] { $count } εκτέλεση
   *[other] { $count } εκτελέσεις
}
reactions-no-runs = Δεν υπάρχουν ακόμη εκτελέσεις.
reactions-runs-shown = Εμφανίζονται { $shown } από { $total }
reactions-runs-more = Εμφάνιση { $count } ακόμη
reactions-column-time = Ώρα
reactions-column-automation = Αυτοματισμός
reactions-column-event = Συμβάν
reactions-column-result = Αποτέλεσμα
reactions-sort-none = Ταξινόμηση: προεπιλεγμένη σειρά
reactions-sort-time = Ταξινόμηση: ώρα
reactions-sort-automation = Ταξινόμηση: αυτοματισμός
reactions-sort-reaction = Ταξινόμηση: Reaction
reactions-name-deleted = { $name } (διαγράφηκε)
reactions-history-not-loaded = Δεν ήταν δυνατή η φόρτωση του ιστορικού.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Συμβάν:{ " " }
reactions-post-skipped = Παραλείφθηκε
reactions-post-done = Ολοκληρώθηκε
reactions-post-working = Εργάζεται…
reactions-post-no-reply = Δεν υπάρχει κείμενο απάντησης.
