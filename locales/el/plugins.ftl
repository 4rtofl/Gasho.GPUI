# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Πρόσθετα
plugins-search = Αναζήτηση ονόματος ή λειτουργίας
plugins-tab-installed = Εγκατεστημένα
plugins-tab-find = Περιήγηση
plugins-tab-updates = Ενημερώσεις
plugins-none-match = Δεν ταιριάζει κανένα πρόσθετο.
plugins-none-to-update = Δεν υπάρχουν πρόσθετα για ενημέρωση.
plugins-none-installed = Δεν έχουν εγκατασταθεί ακόμη πρόσθετα.
plugins-no-catalog = Δεν υπάρχει κατάλογος GashoPlugins.
plugins-catalog-loading = Φόρτωση του καταλόγου…
plugins-catalog-empty = Το GashoPlugins δεν έχει πρόσθετα.
plugins-catalog-not-loaded = Ο κατάλογος δεν έχει φορτωθεί ακόμη.
plugins-on-server = Τα πρόσθετα που είναι εγκατεστημένα στον διακομιστή Gasho.
plugins-catalog-failed = Δεν ήταν δυνατή η φόρτωση του καταλόγου: { $why }

## Updating them all

plugins-update-all = Ενημέρωση όλων ({ $count })
plugins-updating-all = Ενημέρωση ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] Ενημέρωση { $count } προσθέτου;
   *[other] Ενημέρωση { $count } προσθέτων;
}
plugins-update-all-how = Οι νέες εκδόσεις λαμβάνονται από το GashoPlugins και αντικαθιστούν τις παλιές μία προς μία. Κάθε νέα έκδοση αρχίζει να λειτουργεί αμέσως, στις ανοιχτές οθόνες και στο gasho-daemon.
plugins-update-all-failed-one = Όποιο πρόσθετο δεν μπορεί να ενημερωθεί μένει ως έχει και τα υπόλοιπα συνεχίζουν.
plugins-update-all-leaving = Αν φύγετε από αυτή την οθόνη, η ενημέρωση του τρέχοντος προσθέτου ολοκληρώνεται, αλλά τα επόμενα δεν ενημερώνονται.
plugins-confirm-update = Ενημέρωση

## A card and its button

plugins-actions = { $count ->
    [one] { $count } ενέργεια
   *[other] { $count } ενέργειες
}
plugins-asks = Τι ζητά από το Gasho
plugins-runs = Εντολές που εκτελεί
plugins-install = Εγκατάσταση
plugins-installing = Εγκατάσταση…
plugins-installed = Εγκαταστάθηκε
plugins-is-installed = Εγκατεστημένο
plugins-update = Ενημέρωση
plugins-updating = Ενημέρωση…
plugins-updated = Ενημερώθηκε

## What a plugin may do, one to a line

plugins-may-input = Αποστολή μηνυμάτων σε συνεδρίες
plugins-may-launch = Έναρξη συνεδριών
plugins-may-remove-session = Διαγραφή συνεδριών
plugins-may-remove-worktree = Διαγραφή worktree
plugins-may-notification = Λήψη ειδοποιήσεων συνεδριών
plugins-may-terminal = Άνοιγμα τερματικών
plugins-may-process = Εκτέλεση εντολών
plugins-may-github-read = Ανάγνωση δεδομένων από το GitHub
plugins-may-github-write = Εγγραφή δεδομένων στο GitHub
plugins-may-files-read = Ανάγνωση αρχείων αποθετηρίων
plugins-may-session-read = Ανάγνωση συνομιλιών των συνεδριών
plugins-may-session-ask = Υποβολή ερωτήσεων σε αντίγραφο συνεδρίας
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Άδειες: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Δεν εκτελείται σε διακομιστή εργασίας.
plugins-old-daemon = Παλιό gasho-daemon σε διακομιστή εργασίας.
plugins-old-daemons = Πολύ παλιό gasho-daemon σε: { $servers }. Αυτή η έκδοση του προσθέτου δεν θα εκτελείται εκεί. Ενημερώστε πρώτα το gasho-daemon.
plugins-old-daemons-of-all = Πολύ παλιό gasho-daemon σε: { $servers }. Οι νέες εκδόσεις αυτών των προσθέτων δεν θα εκτελούνται εκεί: { $plugins }. Ενημερώστε πρώτα το gasho-daemon.
plugins-not-in-catalog = Δεν είναι στον κατάλογο GashoPlugins.
plugins-absorbed = Ενσωματώθηκε στο Gasho. Αφαιρέστε το.
plugins-two-themes = Είναι ενεργά δύο ή περισσότερα θέματα και χρησιμοποιείται το { $theme }. Απενεργοποιήστε όσα δεν χρησιμοποιείτε.
plugins-version-needs-api = Η { $version } χρειάζεται το API { $api }.
plugins-needs-api = Μη συμβατό με αυτό το Gasho (θέλει API προσθέτων { $api }).
plugins-disabled = Είναι απενεργοποιημένο.
plugins-in-development = Σε ανάπτυξη (συνδεδεμένο από φάκελο)
plugins-web-part = Ό,τι προσθέτει στις οθόνες λειτουργεί μόνο με το Gasho στο πρόγραμμα περιήγησης.
plugins-component-views = Ό,τι προσθέτει στις οθόνες δεν λειτουργεί σε αυτό το Gasho (λειτουργεί στο Gasho Canary).

## Its detail

plugins-asks-nothing = Δεν επιδρά σε συνεδρίες ή worktree
plugins-where = Πού εκτελείται
plugins-where-everywhere = Στην εφαρμογή και σε κάθε διακομιστή εργασίας
plugins-where-app = Μόνο στην εφαρμογή
plugins-where-hub = Στην εφαρμογή και στον διακομιστή Gasho
plugins-where-hub-and-everywhere = Στην εφαρμογή, στον διακομιστή Gasho και σε κάθε διακομιστή εργασίας
plugins-where-unknown = Μπορεί να εκτελείται και εκτός της εφαρμογής
plugins-open-settings = Άνοιγμα ρυθμίσεων αυτού του προσθέτου
plugins-enabled-at-once = Ενεργοποιείται αμέσως μετά την εγκατάσταση.
plugins-detail-installing = Εγκατάσταση…
plugins-detail-updating = Ενημέρωση…
plugins-detail-changing = Αλλαγή…
plugins-update-to = Ενημέρωση στην v{ $version }
plugins-enable = Ενεργοποίηση
plugins-disable = Απενεργοποίηση
plugins-remove = Αφαίρεση
plugins-remove-link = Αφαίρεση (διαγραφή του συνδέσμου)
plugins-disabled-everywhere = Είναι απενεργοποιημένο, οπότε δεν εκτελείται σε κανέναν διακομιστή εργασίας.
plugins-no-working-servers = Δεν έχουν καταχωριστεί ακόμη διακομιστές εργασίας.

## How its part on a working server stands

plugins-state-running = Εκτελείται
plugins-state-stopped = Ξεκινά
plugins-state-off = Ανενεργό
plugins-state-old = Παλιό gasho-daemon
plugins-state-failed = Απέτυχε

## Before it is installed

plugins-install-ask = Εγκατάσταση του { $name };
plugins-version-description = { $version } · { $description }
plugins-install-note = Ενεργοποιείται αμέσως μετά την εγκατάσταση. Τα πρόσθετα εκτελούνται με τις ίδιες άδειες που έχουν οι οθόνες του ίδιου του Gasho.
plugins-install-servers = Το τμήμα που εκτελείται σε διακομιστές εργασίας εκτελείται σε όλους, ακόμη και σε όσους καταχωρίσετε αργότερα.

## Removing it, with 元に戻す

plugins-removed = Αφαιρέθηκε το { $name }
plugins-restored = Επανήλθε το { $name }

## Its settings

plugins-setting-shared = Κοινή ρύθμιση για όλες τις συσκευές
plugins-not-a-number = Πληκτρολογήστε έναν αριθμό.

## Errors

plugins-not-installed-now = Η εγκατάσταση απέτυχε.
plugins-not-updated = Η ενημέρωση απέτυχε.
plugins-not-updated-to = Η ενημέρωση στην { $version } απέτυχε.
plugins-not-removed = Η αφαίρεση απέτυχε.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = Το πρόσθετο δεν είναι εγκατεστημένο.
plugins-is-disabled = Το πρόσθετο είναι απενεργοποιημένο.
plugins-api-unsupported = Αυτή η έκδοση του API προσθέτων δεν υποστηρίζεται.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Αυτό το πρόσθετο δεν έχει component που εκτελείται στην εφαρμογή (app).
plugins-part-newer-api = Αυτό το Gasho εκτελεί τμήματα app για API προσθέτων έως και { $api } (αυτό το πρόσθετο χρειάζεται το { $wanted }).
plugins-part-disabled = Το { $name } είναι απενεργοποιημένο.
plugins-part-unavailable = Δεν είναι δυνατή η εκτέλεση τμημάτων app σε αυτόν τον υπολογιστή.
plugins-part-not-here = Δεν είναι δυνατή η εκτέλεση των τμημάτων app των προσθέτων σε αυτή την οθόνη.
plugins-part-no-wasmtime = Δεν ήταν δυνατή η προετοιμασία του wasmtime: { $error }
plugins-part-no-thread = Δεν είναι δυνατή η έναρξη του νήματος του προσθέτου: { $error }
plugins-part-no-runtime = Δεν είναι δυνατή η προετοιμασία του περιβάλλοντος εκτέλεσης του προσθέτου: { $error }
plugins-part-stopped = Το πρόσθετο σταμάτησε.
plugins-part-panicked = Το πρόσθετο διακόπηκε, επειδή παρουσιάστηκε πρόβλημα στο Gasho κατά την εκτέλεσή του.
plugins-part-failed = Παρουσιάστηκε σφάλμα. Δείτε λεπτομέρειες στο αρχείο καταγραφής του Gasho.
plugins-component-wrong-shape = Το component δεν έχει τη σωστή μορφή: { $error }
plugins-component-too-large = Το component είναι πολύ μεγάλο ({ $size } B).
plugins-component-unread = Δεν ήταν δυνατή η ανάγνωση του component: { $error }
plugins-call-no-answer = Ο διακομιστής Gasho δεν απάντησε.
plugins-call-not-sent = Δεν ήταν δυνατή η αποστολή στον διακομιστή Gasho.
plugins-call-bad-json = Η τιμή δεν είναι JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Αυτή η οθόνη δεν υπάρχει πια. Ανοίξτε την ξανά.
plugins-view-unknown-part = Αυτή η έκδοση του Gasho δεν μπορεί να εμφανίσει αυτό το στοιχείο
plugins-view-bad-tree = Το δέντρο στοιχείων της οθόνης δεν έχει τη σωστή μορφή.
plugins-view-no-part = Το τμήμα του προσθέτου που εμφανίζει αυτή την οθόνη δεν εκτελείται.
plugins-view-starting = Έναρξη…
plugins-view-old-daemon = Το gasho-daemon σε αυτόν τον διακομιστή εργασίας είναι πολύ παλιό και δεν μπορεί να εκτελέσει αυτό το πρόσθετο. Ενημερώστε το gasho-daemon.
plugins-view-part-failed = Δεν ήταν δυνατή η εκτέλεση του προσθέτου.
plugins-view-server-missing = Ο διακομιστής εργασίας αυτής της οθόνης δεν βρέθηκε.
plugins-view-server-offline = Δεν υπάρχει σύνδεση με τον { $server }, οπότε δεν είναι δυνατή η εμφάνιση αυτής της οθόνης.
plugins-view-unusable = Δεν είναι δυνατή η εμφάνιση αυτής της οθόνης, επειδή το πρόσθετο «{ $plugin }» δεν μπορεί να χρησιμοποιηθεί στον { $server } ({ $why }).
plugins-view-why-old = η έκδοση που εκτελείται εκεί δεν υποστηρίζει αυτή την οθόνη
plugins-view-why-not-there = δεν είναι εγκατεστημένο εκεί
plugins-view-too-many = Υπάρχουν πάρα πολλές ανοιχτές οθόνες προσθέτων. Κλείστε τις άλλες.
plugins-view-timed-out = Διακόπηκε, επειδή διαρκούσε πάρα πολύ.
plugins-view-offline = Ο διακομιστής εργασίας είναι offline. Μόλις συνδεθεί, μπορείτε να συνεχίσετε από εκεί που σταματήσατε.
plugins-view-still-loading = Η οθόνη φορτώνεται. Περιμένετε λίγο και δοκιμάστε ξανά.
plugins-view-not-sent-why = Δεν ήταν δυνατή η αποστολή. { $why }
plugins-view-hub-lost-unsent = Δεν ήταν δυνατή η αποστολή: η σύνδεση με τον διακομιστή Gasho χάθηκε.
plugins-view-server-lost = Η σύνδεση με τον διακομιστή εργασίας χάθηκε και το αποτέλεσμα είναι άγνωστο.
plugins-view-server-lost-unsent = Δεν ήταν δυνατή η αποστολή: η σύνδεση με τον διακομιστή εργασίας χάθηκε.
plugins-view-part-lost = Το πρόσθετο σταμάτησε και το αποτέλεσμα είναι άγνωστο.
plugins-view-part-lost-unsent = Δεν ήταν δυνατή η αποστολή: το πρόσθετο σταμάτησε.
plugins-view-no-terminal = Το τερματικό αυτής της συνεδρίας δεν είναι ανοιχτό.
plugins-number-between = Πληκτρολογήστε έναν αριθμό από { $min } έως { $max }.
plugins-number-at-least = Πληκτρολογήστε έναν αριθμό μεγαλύτερο ή ίσο με { $min }.
plugins-number-at-most = Πληκτρολογήστε έναν αριθμό μικρότερο ή ίσο με { $max }.
plugins-view-board-keys = Μετακινήστε την κάρτα με τα πλήκτρα βέλους και αφήστε την με το Enter. Το Esc την επαναφέρει στη θέση της.
plugins-view-menu = Μενού
plugins-view-details = Λεπτομέρειες
plugins-view-pick = Επιλογή
plugins-view-choose = Κάντε μια επιλογή
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = Αφαίρεση: { $name }
plugins-view-lines-before = { $count ->
    [one] Εμφάνιση { $count } προηγούμενης γραμμής
   *[other] Εμφάνιση { $count } προηγούμενων γραμμών
}
plugins-view-lines-after = { $count ->
    [one] Εμφάνιση { $count } ακόμη γραμμής
   *[other] Εμφάνιση { $count } ακόμη γραμμών
}
plugins-view-bad-image = Η μορφή δεν διαβάζεται
plugins-view-filter = Φιλτράρισμα
plugins-view-create = Δημιουργία «{ $name }»
plugins-view-picker-loading = Φόρτωση…
plugins-view-picker-none = Κανένα αποτέλεσμα.
plugins-view-picker-more = Υπάρχουν κι άλλα. Συνεχίστε να πληκτρολογείτε το όνομα.
plugins-view-picker-apply = Εφαρμογή
plugins-view-unknown-server = Άγνωστος διακομιστής εργασίας: { $server }.
plugins-view-no-session = Αυτή η συνεδρία ({ $id }) δεν βρέθηκε. Είτε τερματίστηκε είτε το gasho-daemon στον διακομιστή εργασίας της δεν είναι συνδεδεμένο.
plugins-view-no-worktree = Αυτό το worktree ({ $path }) δεν βρέθηκε.
plugins-view-one-talk = Μια οθόνη μπορεί να εμφανίζει μόνο μία συνομιλία.
plugins-view-not-managed = Αυτή η συνεδρία δεν εμφανίζεται, επειδή δεν ξεκίνησε από το Gasho.
plugins-view-may-not-send = Το πρόσθετο { $plugin } δεν έχει άδεια να στέλνει μηνύματα σε συνεδρίες (permissions στο gasho-plugin.json).
plugins-view-talk-unread = Δεν ήταν δυνατή η ανάγνωση της συνομιλίας: { $why }
plugins-view-talk-waits = Σας περιμένει. Απαντήστε στην οθόνη της συνεδρίας.
plugins-view-talk-works = Εργάζεται…
plugins-no-page = Αυτή η σελίδα δεν υπάρχει.
plugins-no-panel = Αυτός ο πίνακας δεν υπάρχει.
plugins-no-settings = Δεν υπάρχει οθόνη ρυθμίσεων.
plugins-no-tile = Αυτό το πλακίδιο δεν υπάρχει.
plugins-no-view = Αυτή η οθόνη δεν υπάρχει.
plugins-not-on-server = Αυτό το πρόσθετο δεν είναι εγκατεστημένο στον διακομιστή Gasho.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = Δεν ήταν δυνατή η μετακίνηση της συνεδρίας «{ $session }» ({ $why }).
