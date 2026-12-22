# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = Η συνεδρία { $session } ολοκλήρωσε την απάντηση
app-notification-error = Η συνεδρία { $session } σταμάτησε με σφάλμα
app-notification-question = Η συνεδρία { $session } έχει μια ερώτηση για εσάς
app-notification-plan = Η συνεδρία { $session } περιμένει να εγκρίνετε το σχέδιό της
app-notification-permission = Η συνεδρία { $session } περιμένει την άδειά σας
app-notification-idle = Η συνεδρία { $session } είναι έτοιμη για προτροπή
app-notification-open = Άνοιγμα

## Before the connection (src/ui/auth.rs)

app-connecting = Σύνδεση με το gasho-hub…
app-connect-failed = Δεν είναι δυνατή η σύνδεση με το gasho-hub
app-connect-failed-note = Ελέγξτε το URL του διακομιστή και συνδεθείτε ξανά.
app-server-url = URL διακομιστή
app-reconnect = Επανασύνδεση
app-register-again = Νέα καταχώριση
app-register-title = Καταχώριση αυτής της συσκευής
app-register-note = Για να χρησιμοποιήσετε το Gasho, καταχωρίστε αυτή τη συσκευή με έναν κωδικό καταχώρισης.
app-registration-code = Κωδικός καταχώρισης
app-device-name = Όνομα αυτής της συσκευής
app-code-how = Μπορείτε να λάβετε κωδικό καταχώρισης με έναν από τους παρακάτω τρόπους. Κάθε κωδικός ισχύει για 10 λεπτά και χρησιμοποιείται μόνο μία φορά.
app-code-by-command = Εκτελέστε { $command } στον διακομιστή Gasho
app-code-by-device = Σε μια καταχωρισμένη συσκευή, ανοίξτε την οθόνη «Συσκευές» του Gasho
app-connects-to = Διακομιστής: { $url }
app-change-server = Αλλαγή

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Ο διακομιστής Gasho (gasho-hub) είναι παλαιότερος από αυτή την εφαρμογή και ορισμένα πράγματα δεν θα λειτουργούν σωστά. Ενημερώστε τον διακομιστή Gasho από την οθόνη «Συσκευές».
app-outdated = Η εφαρμογή GPUI (gasho-gpui) είναι παλαιότερη από τον διακομιστή Gasho και ορισμένα πράγματα δεν θα λειτουργούν σωστά. Ενημερώστε την εφαρμογή GPUI.
app-open-devices = Άνοιγμα οθόνης «Συσκευές»
app-open-releases = Άνοιγμα εκδόσεων της εφαρμογής GPUI

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Αρχική
app-worktree-not-listed = Αυτό το worktree δεν υπάρχει στην πλαϊνή γραμμή.
app-worktree-empty = Αυτό το worktree δεν έχει συνεδρίες. Ξεκινήστε μία με το + δεξιά από τις καρτέλες ή ανοίξτε ξανά μια προηγούμενη συνομιλία από το ιστορικό στα αριστερά.
app-worktree-of-registered = Είναι worktree αποθετηρίου που έχετε προσθέσει, οπότε μένει στην πλαϊνή γραμμή όσο υπάρχει στη λίστα του Git.
app-worktree-of-registered-named = Είναι worktree αποθετηρίου που έχετε προσθέσει ({ $repo }), οπότε μένει στην πλαϊνή γραμμή όσο υπάρχει στη λίστα του Git.
app-worktree-forget = Αφαίρεση από την πλαϊνή γραμμή
app-session-starting = Η συνεδρία ξεκινά. Θα εμφανιστεί σε λίγο.
app-session-not-gasho = Αυτή η συνεδρία δεν εμφανίζεται, επειδή δεν ξεκίνησε από το Gasho.
app-session-missing = Αυτή η συνεδρία δεν βρέθηκε. Είτε τερματίστηκε είτε το gasho-daemon σε αυτόν τον διακομιστή εργασίας δεν είναι συνδεδεμένο.
app-session-missing-on = Αυτή η συνεδρία δεν βρέθηκε. Είτε τερματίστηκε είτε το gasho-daemon στον { $server } δεν είναι συνδεδεμένο.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Αναζήτηση σε worktree, συνεδρίες και ενέργειες
app-palette-none = Κανένα αποτέλεσμα για «{ $query }»
app-palette-move = Μετακίνηση
app-palette-run = Εκτέλεση
app-palette-toggle = Άνοιγμα ή κλείσιμο
app-palette-actions = Ενέργειες
app-palette-pages = Σελίδες
app-palette-worktrees = Worktree
app-palette-sessions = Συνεδρίες
app-palette-open-sidebar = Άνοιγμα πλαϊνής γραμμής
app-palette-fold-sidebar = Σύμπτυξη πλαϊνής γραμμής
app-palette-next = Μετάβαση στο επόμενο worktree
app-palette-no-next = Αυτό είναι το τελευταίο worktree στην πλαϊνή γραμμή.
app-palette-previous = Μετάβαση στο προηγούμενο worktree
app-palette-no-previous = Αυτό είναι το πρώτο worktree στην πλαϊνή γραμμή.
app-palette-delete-session = Διαγραφή της ανοιχτής συνεδρίας…
app-palette-no-session = Διαθέσιμο όταν είναι ανοιχτή μια συνεδρία.
app-palette-new-session = Νέα συνεδρία…
app-palette-repos = Διαχείριση αποθετηρίων…
app-palette-clone = Κλωνοποίηση αποθετηρίου…
app-palette-settings = Ρυθμίσεις
app-palette-accounts = Λογαριασμοί
app-palette-branch = Κλάδος { $branch }
app-palette-folder = Φάκελος { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = Νέο όνομα
app-new-heading-name = Όνομα νέας επικεφαλίδας
app-heading-name = Όνομα επικεφαλίδας
app-filter-conversations = Φιλτράρισμα ανά προτροπή ή πρώτη γραμμή
app-search-settings = Αναζήτηση ρυθμίσεων
app-login-code = Κωδικός
app-api-name = Παράδειγμα: Διακομιστής μοντέλων εταιρείας
app-reaction-name = Παράδειγμα: epic-review
app-folder-name = Παράδειγμα: my-workspace
app-clone-repo = owner/name ή URL του GitHub
app-clone-folder = Αν μείνει κενό, το όνομα του αποθετηρίου
app-other-answer = Άλλο (απαντήστε με δικά σας λόγια)
app-plan-feedback = Γράψτε τι θέλετε να αλλάξει και το Claude θα ξανακάνει το σχέδιο
app-screen-feedback = Πείτε στο { $agent } γιατί ή τι να κάνει αντ’ αυτού (προαιρετικό)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Για να το χρησιμοποιήσετε, ορίστε μοντέλο και κλειδί API στο ~/.qwen/ στον { $server }.
app-agent-needs-login = Για να το χρησιμοποιήσετε, εκτελέστε { $command } στον { $server }.
app-agent-not-checked = Δεν είναι δυνατός ο έλεγχος του { $agent } στον { $server }.
app-launch-tip = { $action }: { $agent } (δεξί κλικ ή παρατεταμένο πάτημα για επιλογή πράκτορα)
app-no-server-launches = Κανένας διακομιστής εργασίας δεν μπορεί να ξεκινήσει συνεδρία.
app-folder-missing = Πληκτρολογήστε έναν φάκελο.
app-launched = Ξεκίνησε
app-launched-warning = Ξεκίνησε ({ $warning })
app-launch-failed = Η έναρξη απέτυχε
app-launch-failed-why = Η έναρξη απέτυχε: { $error }
app-not-launched = Η έναρξη απέτυχε.
app-not-launched-in = Νέα συνεδρία στο «{ $worktree }»: { $why }
app-unknown-reason = άγνωστη αιτία
app-register-folder-in-panel = Μπορείτε να προσθέσετε αυτόν τον φάκελο από την «Προσθήκη αποθετηρίου» στην πλαϊνή γραμμή.
app-register-folder-in-menu = Μπορείτε να προσθέσετε αυτόν τον φάκελο από τη «Διαχείριση αποθετηρίων…» στο μενού φίλτρων.

## The open session (src/ui/mod.rs)

app-result-lost = Η σύνδεση χάθηκε πριν επιστραφεί το αποτέλεσμα. Αν δεν έφτασε, στείλτε το ξανά.
app-refused = Το gasho-hub δεν το δέχτηκε: { $error }
app-send-failed = Η αποστολή απέτυχε
app-send-failed-why = Η αποστολή απέτυχε: { $error }
app-not-sent = Η αποστολή απέτυχε.
app-sent-unknown = Η σύνδεση με τον διακομιστή Gasho χάθηκε, οπότε η προτροπή σας ίσως δεν στάλθηκε. Μια προτροπή που φτάνει ενώ εργάζεται το Claude εμφανίζεται στη συνομιλία μόλις ολοκληρωθεί η εργασία. Αν δεν εμφανιστεί, επαναφέρετέ την στο πλαίσιο μηνύματος και στείλτε την ξανά.
app-sent-unknown-unread = Η σύνδεση με τον διακομιστή Gasho χάθηκε, οπότε η προτροπή σας ίσως δεν στάλθηκε. Μια προτροπή που φτάνει ενώ εργάζεται το Claude εμφανίζεται στη συνομιλία μόλις ολοκληρωθεί η εργασία. Κάντε κύλιση προς τα πάνω για να φορτωθούν όσα ειπώθηκαν όσο δεν υπήρχε σύνδεση. Αν δεν είναι ούτε εκεί, επαναφέρετέ την στο πλαίσιο μηνύματος και στείλτε την ξανά.
app-hub-connection-lost = Η σύνδεση με το gasho-hub χάθηκε.
app-resume-unknown = Η σύνδεση χάθηκε, οπότε η συνεδρία ίσως δεν συνεχίστηκε.
app-stopped = Διακόπηκε
app-stop-failed = Η διακοπή απέτυχε
app-task-not-stopped = Η διακοπή απέτυχε.
app-task-stop-failed = Η διακοπή απέτυχε
app-not-answered = Δεν ήταν δυνατή η αποστολή της απάντησης.
app-cancel-failed = Η ακύρωση απέτυχε
app-background-not-kept = Δεν ήταν δυνατό να αποθηκευτεί αν η λίστα παρασκηνίου είναι ανοιχτή. { $error }
app-skills-outdated = Το gasho-daemon αυτού του διακομιστή εργασίας είναι πολύ παλιό και δεν μπορεί να προτείνει δεξιότητες. Ενημερώστε το gasho-daemon.
app-skills-failed = Δεν ήταν δυνατή η φόρτωση των δεξιοτήτων: { $error }
app-skills-not-loaded = άγνωστη αιτία
app-skills-loading = Φόρτωση δεξιοτήτων…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = Δεν είναι δυνατή η επισύναψη αρχείων σε αυτή τη συνεδρία.
app-attach-remove = Δεν είναι δυνατή η επισύναψη αρχείων σε αυτή τη συνεδρία. Αφαιρέστε τα συνημμένα.
app-attach-pick = Επιλογή αρχείων για επισύναψη
app-attach-pick-failed = Δεν ήταν δυνατό το άνοιγμα της επιλογής αρχείων: { $error }
app-save-where-failed = Δεν ήταν δυνατό το άνοιγμα του παραθύρου αποθήκευσης: { $error }
app-file-saved = Αποθηκεύτηκε: { $path }
app-file-not-saved = Η αποθήκευση απέτυχε: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Δεν ήταν δυνατή η φόρτωση των προηγούμενων συνομιλιών.
app-history-not-reopened = Δεν ήταν δυνατό να ανοίξει ξανά η συνομιλία.
app-history-read-failed = Δεν ήταν δυνατή η φόρτωση του ιστορικού. { $error }
app-history-resume-failed = Η συνέχιση απέτυχε. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Η αποσύνδεση απέτυχε: { $error }
app-not-marked-read = Δεν ήταν δυνατή η σήμανση των ειδοποιήσεων ως διαβασμένων: { $error }
app-worktree-not-moved = Δεν ήταν δυνατή η μετακίνηση του «{ $worktree }» ({ $reason }).
app-sidebar-not-kept = Δεν ήταν δυνατή η αποθήκευση της κατάστασης της πλαϊνής γραμμής. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Διαθέσιμο
app-agent-logged-out = Χωρίς σύνδεση σε λογαριασμό
app-agent-unknown = Ο έλεγχος απέτυχε
app-agy-missing = Το agy δεν βρέθηκε (βάλτε το στο PATH ή ορίστε το στο GASHO_AGY_BIN)
app-agy-hub-outdated = Για να το χρησιμοποιήσετε, ενημερώστε τον διακομιστή Gasho στην έκδοση { $version } ή νεότερη

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Ανοιχτό
app-ref-draft = Πρόχειρο
app-ref-done = Ολοκληρώθηκε
app-ref-not-planned = Δεν προγραμματίζεται
app-ref-merged = Συγχωνεύτηκε
app-ref-closed = Έκλεισε
app-ref-issue-opened = το άνοιξε στις { $date }
app-ref-pr-opened = το άνοιξε στις { $date }
app-ref-pr-merged = · έκλεισε στις { $date }
app-ref-files = { $count ->
    [one] { $count } αρχείο
   *[other] { $count } αρχεία
}
app-ref-no-changes = Χωρίς αλλαγές
app-ref-sub-issues = Sub-issue { $done }/{ $total }
app-ref-no-sub-issues = Χωρίς sub-issue
app-ref-comments = { $count ->
    [one] { $count } σχόλιο
   *[other] { $count } σχόλια
}
app-ref-closed-on = Έκλεισε στις { $date }
app-ref-missing = Το #{ $number } δεν βρέθηκε
app-ref-failed = Δεν ήταν δυνατή η φόρτωση από το GitHub
app-ref-gh-logged-out = Το gh δεν είναι συνδεδεμένο σε λογαριασμό σε αυτό το μηχάνημα. Εκτελέστε gh auth login σε ένα τερματικό για να εμφανιστεί.
app-ref-rate-limit = Συμπληρώθηκε το όριο του API. Δοκιμάστε ξανά σε λίγο.
app-ref-gh-missing = Το gh δεν είναι εγκατεστημένο σε αυτό το μηχάνημα.

## Small parts

app-resize-tip = Σύρετε για αλλαγή πλάτους (διπλό κλικ για επαναφορά)
app-undo = Αναίρεση
app-badge = { $count ->
    [one] { $count } συνεδρία σας περιμένει
   *[other] { $count } συνεδρίες σας περιμένουν
}
app-desktop-comment = Η εγγενής εφαρμογή του { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Δεν είναι δυνατό να βρεθεί η θέση του αρχείου ρυθμίσεων (ορίστε τη μεταβλητή { $variable })
app-config-failed = Δεν είναι δυνατή η ανάγνωση ή η εγγραφή του αρχείου ρυθμίσεων: { $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Η καταχώριση αυτής της συσκευής δεν ισχύει πια. Καταχωρίστε την ξανά.
app-hub-too-old = Αυτό το gasho-hub είναι πολύ παλιό. Το πρωτόκολλό του είναι το { $protocol } και αυτή η εφαρμογή λειτουργεί με τα { $from }–{ $to }.
app-hub-too-new = Αυτή η εφαρμογή GPUI είναι πολύ παλιά. Το πρωτόκολλο του gasho-hub είναι το { $protocol } και αυτή η εφαρμογή λειτουργεί με τα { $from }–{ $to }.
app-hub-url = Το URL πρέπει να αρχίζει με http:// ή https://: { $url }
app-hub-not-there = Το { $url } δεν απαντά ως gasho-hub ({ $why }). { $then }
app-hub-not-where-told = Το { $hub }, στο οποίο παραπέμπει το { $url }, δεν απαντά ως gasho-hub ({ $why })
app-hub-no-answer = Δεν είναι δυνατή η σύνδεση: { $error }
app-hub-unreachable = Δεν είναι δυνατή η σύνδεση με το gasho-hub: { $error }
app-hub-status = Το { $what } επέστρεψε { $status }
app-hub-status-why = Το gasho-hub επέστρεψε { $status }: { $why }
app-hub-odd-answer = Η απάντηση από το { $path } δεν έχει τη μορφή του gasho-hub
app-hub-not-ok = Το { $path } επέστρεψε ok: false
app-hub-path-unread = Δεν είναι δυνατή η ανάγνωση του { $path }: { $error }
app-hub-not-json = Η απάντηση από το { $path } δεν είναι JSON με { "{" }"hub"{ "}" }
app-hub-not-url = Το hub στο { $path } δεν είναι URL: { $value }
app-hub-no-cookie = Η απάντηση του gasho-hub δεν έχει cookie gasho_device
app-hub-answer-unread = Δεν είναι δυνατή η ανάγνωση της απάντησης: { $error }
app-hub-file-unread = Δεν ήταν δυνατή η ανάγνωση του αρχείου ({ $status })
app-hub-file-unread-why = Δεν ήταν δυνατή η ανάγνωση του αρχείου ({ $status }): { $why }
app-hub-file-cut = Δεν ήταν δυνατή η ανάγνωση ολόκληρου του αρχείου: { $error }
app-hub-file-too-large = Το αρχείο είναι πολύ μεγάλο (όριο: { $limit } MiB)
app-hub-image-failed = Δεν ήταν δυνατή η ανάγνωση της εικόνας: { $error }
app-hub-image-unread = Δεν ήταν δυνατή η ανάγνωση της εικόνας ({ $status })
app-hub-download-failed = Δεν ήταν δυνατή η λήψη του αρχείου ({ $status })
app-hub-download-failed-why = Δεν ήταν δυνατή η λήψη του αρχείου ({ $status }): { $why }
app-hub-save-cut = Δεν ήταν δυνατή η αποθήκευση ολόκληρου του αρχείου: { $error }
app-hub-save-not-placed = Δεν ήταν δυνατή η τοποθέτηση του αρχείου στη θέση αποθήκευσης: { $error }
app-hub-no-temporary = Δεν ήταν δυνατή η δημιουργία προσωρινού αρχείου
app-hub-no-temporary-why = Δεν ήταν δυνατή η δημιουργία προσωρινού αρχείου: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Δεν είναι δυνατή η σύνδεση με το { $url }: { $error }
app-ws-cookie = Δεν είναι δυνατή η τοποθέτηση του αποθηκευμένου token σε cookie
app-ws-no-wait = Δεν είναι δυνατή η προετοιμασία της αναμονής για το WebSocket: { $error }
app-ws-no-thread = Δεν είναι δυνατή η έναρξη του νήματος του WebSocket: { $error }
app-ws-over = Η σύνδεση με το gasho-hub είναι κλειστή
app-ws-handshake = Έληξε ο χρόνος αναμονής της χειραψίας
app-ws-ping = Το gasho-hub δεν απαντά στα ping
app-ws-closed = Το gasho-hub έκλεισε τη σύνδεση
app-ws-closed-code = Το gasho-hub έκλεισε τη σύνδεση ({ $code })
app-ws-closed-why = Το gasho-hub έκλεισε τη σύνδεση ({ $code }: { $reason })
app-ws-kind = Δεν είναι δυνατή η αναμονή σε αυτό το είδος σύνδεσης
app-ws-address = Δεν βρέθηκε διεύθυνση για το { $host }
