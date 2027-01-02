# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Ρυθμίσεις
settings-none-found = Δεν ταιριάζει καμία ρύθμιση.
settings-agents-heading = Προεπιλογές για νέες συνεδρίες
settings-agents = Πράκτορες

## 一般

settings-general = Γενικά
settings-general-value-on = Αποστολή με Ctrl+Enter: Ναι
settings-general-value-off = Αποστολή με Ctrl+Enter: Όχι
settings-general-words = αποστολή με Ctrl+Enter νέα γραμμή αλλαγή γραμμής Return

settings-ctrl-enter-send = Αποστολή με Ctrl+Enter
settings-ctrl-enter-send-description = Όταν είναι ενεργό, το Enter αλλάζει γραμμή στο πλαίσιο μηνύματος και το Ctrl+Enter (⌘+Enter στο macOS) στέλνει το μήνυμα. Όταν είναι ανενεργό, το Enter στέλνει το μήνυμα και το Shift+Enter αλλάζει γραμμή. Ισχύει μόνο σε αυτή τη συσκευή.
settings-ctrl-enter-send-not-saved = Δεν ήταν δυνατή η αποθήκευση του τρόπου αποστολής. { $error }

## 表示

settings-display = Εμφάνιση
settings-display-value = Κείμενο συνομιλίας: { $size }px
settings-display-words = κείμενο συνομιλίας μέγεθος γραμματοσειρά δείγμα επαναφορά προεπιλογής

settings-theme = Θέμα
settings-theme-description = Τα χρώματα ολόκληρης της οθόνης. Μέχρι να επιλέξετε θέμα, χρησιμοποιούνται τα χρώματα του ενεργού προσθέτου θέματος. Ισχύει μόνο σε αυτή τη συσκευή.
settings-theme-gasho = Gasho (προεπιλογή)
settings-theme-light = Φωτεινό
settings-theme-not-saved = Δεν ήταν δυνατή η αποθήκευση του θέματος. { $error }
settings-theme-plugin-note = Μπορείτε να επιλέξετε θέμα στις Ρυθμίσεις, στην ενότητα «Εμφάνιση».
settings-theme-words = θέμα χρώματα χρωματικός συνδυασμός

settings-island-header = Εμφάνιση της κεφαλίδας ως Dynamic Island
settings-island-header-description = Η κεφαλίδα στην οθόνη της συνεδρίας αιωρείται πάνω από τη συνομιλία ως Dynamic Island. Συνήθως είναι συμπτυγμένη και ανοίγει όταν τοποθετείτε τον δείκτη πάνω της. Ισχύει μόνο σε αυτή τη συσκευή.
settings-island-header-not-saved = Δεν ήταν δυνατή η αποθήκευση της ρύθμισης της κεφαλίδας. { $error }

settings-text-size = Μέγεθος κειμένου συνομιλίας
settings-text-size-description = Το κείμενο της συνομιλίας στην οθόνη συνεδρίας. Το πλαίσιο μηνύματος δεν αλλάζει. Ισχύει μόνο σε αυτή τη συσκευή.
settings-text-size-description-plugins = Το κείμενο της συνομιλίας στην οθόνη συνεδρίας και το κείμενο που διαβάζετε στις οθόνες των προσθέτων. Το πλαίσιο μηνύματος και τα κουμπιά δεν αλλάζουν. Ισχύει μόνο σε αυτή τη συσκευή.
settings-text-size-standard = { " " }(προεπιλογή)
settings-text-size-reset = Επαναφορά προεπιλογής
settings-text-size-smaller = Μικρότερο
settings-text-size-larger = Μεγαλύτερο
settings-text-size-sample = Δείγμα
settings-text-size-not-saved = Δεν ήταν δυνατή η αποθήκευση του μεγέθους κειμένου. { $error }

settings-sample-request = Μερικές φορές το κουμπί σύνδεσης δεν πατιέται. Βρες γιατί και διόρθωσέ το
settings-sample-cause = Η αιτία ήταν η συνθήκη που απενεργοποιεί το κουμπί. Μια διεύθυνση email με **κενά** πριν ή μετά θεωρούνταν μη έγκυρη.
settings-sample-trimmed = Τα κενά πριν και μετά τη διεύθυνση αφαιρούνται πλέον πριν από τον έλεγχο
settings-sample-tested = Προστέθηκε ένα τεστ για το `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Πληροφορίες: { $title }

## 通知

settings-notifications = Ειδοποιήσεις
settings-notifications-on = { $count ->
    [one] Ενεργές · { $count } είδος
   *[other] Ενεργές · { $count } είδη
}
settings-notifications-off = Ανενεργές
settings-notifications-words = καμπανάκι ειδοποιήσεις επιφάνειας εργασίας ειδοποίηση σε αυτή τη συσκευή ειδοποιήσεις στην Αρχική ολοκληρώθηκε σας περιμένει έτοιμη για προτροπή σφάλμα

settings-notify = Ειδοποίηση σε αυτή τη συσκευή
settings-notify-description = Όσο εκτελείται το Gasho, οι ειδοποιήσεις συστήματος δείχνουν μόνο το όνομα της συνεδρίας και το είδος της ειδοποίησης, ποτέ το περιεχόμενο της συνομιλίας. Αυτή η συσκευή δεν ειδοποιείται όσο το Gasho είναι σε πρώτο πλάνο. Ισχύει μόνο σε αυτή τη συσκευή.
settings-notify-choose = Ενεργοποιήστε το για να επιλέξετε για τι θα λαμβάνετε ειδοποιήσεις.
settings-notify-not-saved = Δεν ήταν δυνατή η αποθήκευση των ρυθμίσεων ειδοποιήσεων. { $error }
settings-notify-not-shown = Δεν ήταν δυνατή η εμφάνιση ειδοποίησης σε αυτή τη συσκευή: { $why }

settings-home-notify = Ειδοποιήσεις στην Αρχική
settings-home-notify-description = Τα είδη που εμφανίζονται στη λίστα της Αρχικής, στον αριθμό δίπλα στην «Αρχική» και στα καμπανάκια της πλαϊνής γραμμής και των καρτελών. Οι ειδοποιήσεις των ειδών που απενεργοποιείτε διατηρούνται. Ποιες φτάνουν σε αυτή τη συσκευή ορίζεται στην «Ειδοποίηση σε αυτή τη συσκευή». Ισχύει το ίδιο σε κάθε συσκευή.

settings-notify-done = Ολοκληρώθηκε
settings-notify-done-note = Όταν ο πράκτορας ολοκληρώνει την απάντησή του
settings-notify-permission = Σας περιμένει
settings-notify-permission-note = Όταν ένα αίτημα άδειας, μια ερώτηση ή ένα σχέδιο χρειάζεται την απάντησή σας
settings-notify-idle = Έτοιμη για προτροπή
settings-notify-idle-note = Όταν δεν στέλνετε κάτι για λίγη ώρα μετά από μια απάντηση
settings-notify-error = Σφάλμα
settings-notify-error-note = Όταν μια συνεδρία σταματά με σφάλμα

## The agents' defaults

settings-agent-default = Προεπιλογή { $agent }
settings-no-effort = Χωρίς Effort
settings-claude-words = προεπιλεγμένος πράκτορας προεπιλεγμένο μοντέλο προεπιλεγμένο Effort Opus Fable Sonnet Haiku
settings-agent-words = προεπιλεγμένος πράκτορας μοντέλο Effort
settings-qwen-words = προεπιλεγμένος πράκτορας μοντέλο Effort χωρίς σκέψη
settings-defaults-words = προεπιλεγμένος πράκτορας μοντέλο Effort τιμές

settings-default-agent = Ορισμός ως προεπιλεγμένου πράκτορα
settings-default-agent-claude = Το «+» ξεκινά το Claude Code. Απενεργοποιείται όταν ορίσετε άλλον πράκτορα ως προεπιλογή. Ισχύει το ίδιο σε κάθε συσκευή.
settings-default-agent-other = Το «+» ξεκινά το { $agent }, ή το Claude Code σε διακομιστή εργασίας που δεν μπορεί να χρησιμοποιήσει το { $agent }. Απενεργοποιήστε το για να επιστρέψετε στο Claude Code. Ισχύει το ίδιο σε κάθε συσκευή.
settings-defaults-agent = Προεπιλεγμένος πράκτορας
settings-defaults-agent-description = Ο πράκτορας που ξεκινά με το «+». Σε διακομιστή εργασίας που δεν μπορεί να χρησιμοποιήσει τον πράκτορα που επιλέγετε, ξεκινά το Claude Code. Ισχύει το ίδιο σε κάθε συσκευή.
settings-defaults-claude-description = Το μοντέλο και το Effort για νέες συνεδρίες Claude Code, είτε ξεκινούν από την οθόνη, είτε από πρόσθετο, είτε με gasho-daemon session launch. Αν το μοντέλο δεν διαθέτει το Effort, η συνεδρία ξεκινά με το πλησιέστερο που έχει το μοντέλο. Αφού ξεκινήσει μια συνεδρία, μπορείτε να αλλάξετε και τα δύο στο πλαίσιο μηνύματος, μόνο για εκείνη τη συνεδρία. Δεν χρησιμοποιούνται όταν ανοίγετε ξανά ή διακλαδώνετε μια συνεδρία. Ισχύει το ίδιο σε κάθε συσκευή.
settings-defaults-pick-model = Επιλογή μοντέλου
settings-defaults-models = Μοντέλα του { $agent }
settings-defaults-price = Είσοδος ${ $input } · Έξοδος ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Το μοντέλο για νέες συνεδρίες Claude Code, είτε ξεκινούν από την οθόνη, είτε από πρόσθετο, είτε με gasho-daemon session launch. Αφού ξεκινήσει μια συνεδρία, μπορείτε να αλλάξετε το μοντέλο της στο πλαίσιο μηνύματος. Δεν χρησιμοποιείται όταν ανοίγετε ξανά ή διακλαδώνετε μια συνεδρία. Ισχύει το ίδιο σε κάθε συσκευή.
settings-claude-effort-description = Το Effort για νέες συνεδρίες Claude Code. Αν το μοντέλο δεν το διαθέτει, η συνεδρία ξεκινά με το πλησιέστερο που έχει το μοντέλο. Δεν χρησιμοποιείται όταν ανοίγετε ξανά ή διακλαδώνετε μια συνεδρία. Ισχύει το ίδιο σε κάθε συσκευή.
settings-agent-model-description = Το μοντέλο και το Effort για νέες συνεδρίες { $agent }, είτε ξεκινούν από την οθόνη, είτε από πρόσθετο, είτε με gasho-daemon session launch. Αν το { $agent } στον διακομιστή εργασίας δεν διαθέτει κάποιο από τα δύο, η συνεδρία ξεκινά χωρίς αυτό και εμφανίζεται σχετική ένδειξη στην οθόνη. Δεν χρησιμοποιούνται όταν ανοίγετε ξανά ή διακλαδώνετε μια συνεδρία. Ισχύει το ίδιο σε κάθε συσκευή.
settings-agent-model-description-near = Το μοντέλο και το Effort για νέες συνεδρίες { $agent }, είτε ξεκινούν από την οθόνη, είτε από πρόσθετο, είτε με gasho-daemon session launch. Αν το { $agent } στον διακομιστή εργασίας δεν διαθέτει το μοντέλο, η συνεδρία ξεκινά χωρίς αυτό. Αν το μοντέλο δεν διαθέτει το Effort, χρησιμοποιείται το πλησιέστερο. Και στις δύο περιπτώσεις εμφανίζεται σχετική ένδειξη στην οθόνη. Δεν χρησιμοποιούνται όταν ανοίγετε ξανά ή διακλαδώνετε μια συνεδρία. Ισχύει το ίδιο σε κάθε συσκευή.

settings-model-own = Όπως έχει οριστεί στο { $agent } στον διακομιστή εργασίας
settings-model-not-listed = Δεν είναι στη λίστα
settings-model-not-anywhere = Δεν είναι στη λίστα κανενός διακομιστή εργασίας
settings-model-not-on-pro = Δεν διατίθεται στο πρόγραμμα Pro
settings-more-models = Άλλα μοντέλα
settings-no-fable-on-pro = Το Fable δεν μπορεί να χρησιμοποιηθεί σε διακομιστή εργασίας με πρόγραμμα Pro. Ακόμη και αν το προεπιλεγμένο μοντέλο είναι το Fable, οι συνεδρίες εκεί ξεκινούν με το προεπιλεγμένο μοντέλο του Claude Code.
settings-no-models-yet = Ανοίξτε μια συνεδρία { $agent } για να επιλέγετε εδώ από τα μοντέλα του { $agent }.

settings-claude-effort-own = Ξεκινά όπως έχει οριστεί στο Claude Code στον διακομιστή εργασίας (effortLevel).
settings-agent-effort-own = Ξεκινά όπως έχει οριστεί στο { $agent }.
settings-model-without-effort = Το { $model } δεν έχει επίπεδα Effort.
settings-effort-none = Χωρίς σκέψη
settings-effort-none-note = Απαντά χωρίς να σκεφτεί
settings-effort-minimal-note = Απαντά σχεδόν χωρίς να σκεφτεί
settings-effort-ultra-note = Σκέφτεται περισσότερο από κάθε άλλο και μοιράζει μόνο του την εργασία

settings-default-model-gone = Το προεπιλεγμένο μοντέλο «{ $model }» δεν υπάρχει στη λίστα του { $agent } σε κανέναν διακομιστή εργασίας. Οι συνεδρίες ξεκινούν με το προεπιλεγμένο μοντέλο του ίδιου του { $agent }.
settings-default-effort-without = Το { $model } δεν έχει επίπεδα Effort. Οι συνεδρίες ξεκινούν χωρίς το προεπιλεγμένο Effort «{ $effort }».
settings-default-effort-near = Το { $model } δεν έχει το προεπιλεγμένο Effort «{ $effort }». Οι συνεδρίες ξεκινούν με το πλησιέστερο που έχει.
settings-default-effort-not-on-model = Το προεπιλεγμένο Effort «{ $effort }» δεν μπορεί να χρησιμοποιηθεί με το { $model }. Οι συνεδρίες ξεκινούν με το προεπιλεγμένο Effort του ίδιου του { $agent }.
settings-default-effort-not-on-any = Το προεπιλεγμένο Effort «{ $effort }» δεν μπορεί να χρησιμοποιηθεί με κανένα μοντέλο του { $agent }. Οι συνεδρίες ξεκινούν με το προεπιλεγμένο Effort του ίδιου του { $agent }.

## サイドバー

settings-sidebar = Πλαϊνή γραμμή
settings-sidebar-value-no-headings = Χωρίς επικεφαλίδες worktree
settings-sidebar-value-headings = { $count ->
    [one] { $count } επικεφαλίδα worktree
   *[other] { $count } επικεφαλίδες worktree
}
settings-sidebar-value-items = { $count ->
    [one] { $count } στοιχείο · κρυφά: { $hidden }
   *[other] { $count } στοιχεία · κρυφά: { $hidden }
}
settings-sidebar-words = επικεφαλίδες worktree δικές σας καταστάσεις στοιχεία πλαϊνής γραμμής αναδιάταξη άλλα εργαλεία επαναφορά αρχικής σειράς

settings-item-look = Εμφάνιση στοιχείων πλαϊνής γραμμής
settings-item-look-description = Πώς εμφανίζονται τα στοιχεία στο πάνω μέρος της πλαϊνής γραμμής, από την «Αρχική» έως τις «Ρυθμίσεις». Ισχύει μόνο σε αυτή τη συσκευή.
settings-item-look-names = Με ονόματα
settings-item-look-standard = (προεπιλογή)
settings-item-look-tiles = Μόνο εικονίδια
settings-item-look-not-saved = Δεν ήταν δυνατή η αποθήκευση της εμφάνισης των στοιχείων της πλαϊνής γραμμής. { $error }
settings-item-look-words = εμφάνιση στοιχείων πλαϊνής γραμμής με ονόματα μόνο εικονίδια πλακίδια

settings-items = Στοιχεία πλαϊνής γραμμής
settings-items-description = Αναδιατάξτε με σύρσιμο ή με τα ↑↓. Απενεργοποιήστε ένα στοιχείο που πρόσθεσε κάποιο πρόσθετο για να το κρύψετε από την πλαϊνή γραμμή· θα το ανοίγετε από τα «Άλλα εργαλεία», πάνω από τις «Ρυθμίσεις». Ισχύει το ίδιο σε κάθε συσκευή.
settings-items-reset = Επαναφορά αρχικής σειράς
settings-items-drag = Σύρετε για αναδιάταξη
settings-items-show = Εμφάνιση στην πλαϊνή γραμμή: { $item }
settings-items-of-gasho = Μέρος του Gasho
settings-items-of-plugin = Πρόσθετο { $plugin }
settings-items-of-plugin-hidden = Πρόσθετο { $plugin } · Στα «Άλλα εργαλεία»
settings-items-more = Άλλα εργαλεία
settings-items-more-holds = { $count ->
    [one] Περιέχει { $count } κρυφό στοιχείο. Πάντα πάνω από τις «Ρυθμίσεις»
   *[other] Περιέχει { $count } κρυφά στοιχεία. Πάντα πάνω από τις «Ρυθμίσεις»
}
settings-items-more-empty = Εμφανίζεται μόνο όταν υπάρχουν κρυφά στοιχεία
settings-items-last = Πάντα τελευταίο

settings-headings = Επικεφαλίδες worktree
settings-headings-description = Οι επικεφαλίδες που χρησιμοποιούνται όταν η πλαϊνή γραμμή ομαδοποιεί τα worktree με τις «Δικές σας καταστάσεις». Για να τις δείτε με αυτή τη σειρά, ανοίξτε το μενού ▤ της λίστας worktree στην πλαϊνή γραμμή και επιλέξτε ομαδοποίηση με τις «Δικές σας καταστάσεις». Σύρετε ένα worktree σε μια επικεφαλίδα για να το βάλετε εκεί. Όσα worktree δεν έχετε βάλει σε επικεφαλίδα, και όσα είχαν επικεφαλίδα που διαγράφηκε, εμφανίζονται στο τέλος, στα «Άλλα». Οι επικεφαλίδες και τα worktree τους είναι ίδια σε κάθε συσκευή.
settings-headings-count = { $count ->
    [one] { $count } επικεφαλίδα
   *[other] { $count } επικεφαλίδες
}
settings-headings-none = Δεν υπάρχουν ακόμη επικεφαλίδες. Όλα τα worktree εμφανίζονται στα «Άλλα».
settings-headings-add = Προσθήκη επικεφαλίδας
settings-headings-delete = Διαγραφή
settings-headings-too-long = Το όνομα μιας επικεφαλίδας μπορεί να έχει έως { $max } χαρακτήρες.
settings-move-up = Μετακίνηση πάνω
settings-move-down = Μετακίνηση κάτω

## プラグイン

settings-plugins = Πρόσθετα
settings-plugins-words = ρυθμίσεις προσθέτων
settings-orchestration-words = ενορχηστρωτής μοντέλα ανά ρόλο υποψήφια Effort προσθήκη ρόλου όταν πλησιάζει ένα όριο χρήση δυνατά σημεία των μοντέλων επαναφορά προεπιλογών

## バージョン

settings-versions = Εκδόσεις
settings-versions-words = εκδόσεις gasho-hub gasho-daemon gasho-gpui API προσθέτων αντιγραφή ενημέρωση
settings-versions-hub = Διακομιστής Gasho (gasho-hub)
settings-versions-build = Build εφαρμογής
settings-versions-plugin-api = API προσθέτων
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API προσθέτων { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Αντιγραφή εκδόσεων
settings-versions-copied = Αντιγράφηκαν
settings-versions-update = Ενημέρωση στην { $version }
settings-versions-newer = Κυκλοφόρησε η { $version }
settings-versions-open-updates = Άνοιγμα των ενημερώσεων στην οθόνη «Συσκευές»

## ログ

settings-logs = Αρχεία καταγραφής
settings-logs-words = log καταγραφή σφάλμα προειδοποίηση εξαγωγή
settings-logs-source = Αρχείο καταγραφής προς ανάγνωση
settings-logs-level = Επίπεδο
settings-logs-level-all = Όλα τα επίπεδα
settings-logs-level-info = Πληροφορίες και πάνω
settings-logs-level-warn = Προειδοποιήσεις και πάνω
settings-logs-level-error = Μόνο σφάλματα
settings-logs-since = Πρώτη ημέρα
settings-logs-since-all = Από την αρχή
settings-logs-since-day = Από: { $day }
settings-logs-until = Τελευταία ημέρα
settings-logs-until-all = Έως τα πιο πρόσφατα
settings-logs-until-day = Έως: { $day }
settings-logs-search = Φιλτράρισμα με λέξεις
settings-logs-refresh = Ανανέωση
settings-logs-export = Εξαγωγή
settings-logs-offline = Δεν είναι δυνατή η ανάγνωση του αρχείου καταγραφής χωρίς σύνδεση.
settings-logs-outdated = Για να διαβαστεί, ενημερώστε: { $programs }
settings-logs-off = Η καταγραφή είναι απενεργοποιημένη στις ρυθμίσεις.
settings-logs-unreadable = Η ανάγνωση του αρχείου καταγραφής απέτυχε.
settings-logs-no-answer = Δεν ήρθε απάντηση.
settings-logs-none = Καμία γραμμή δεν ταιριάζει.
settings-logs-empty = Δεν υπάρχουν ακόμη καταγραφές.
settings-logs-end = Δεν υπάρχουν παλαιότερες καταγραφές.
settings-logs-searched = Καμία γραμμή δεν ταιριάζει έως εδώ.
settings-logs-search-on = Συνέχεια αναζήτησης
settings-logs-skipped = Γραμμές που δεν διαβάστηκαν: { $count }
settings-logs-saved = Αποθηκεύτηκε: { $file }
settings-logs-not-saved = Η αποθήκευση απέτυχε: { $error }

## モニタ

settings-monitor = Παρακολούθηση
settings-monitor-words = υλικό παρακολούθηση CPU GPU μνήμη δίσκος δίκτυο φόρτος χρήση
settings-monitor-every = Ενημέρωση κάθε 2 δευτερόλεπτα
settings-monitor-outdated = Ενημερώστε το gasho-daemon και τον διακομιστή Gasho για να εμφανίζονται οι τιμές.
settings-monitor-outdated-direct = Ενημερώστε το gasho-daemon για να εμφανίζονται οι τιμές.
settings-monitor-behind = Η ενημέρωση διακόπτεται όσο το παράθυρο βρίσκεται πίσω από άλλο.
settings-monitor-stopped = Η ενημέρωση σταμάτησε.
settings-monitor-cores = { $count ->
    [one] { $count } πυρήνας
   *[other] { $count } πυρήνες
}
settings-monitor-load = Φόρτος { $load }
settings-monitor-disk = Δίσκος
settings-monitor-network = Δίκτυο
settings-monitor-read = Ανάγνωση { $speed }
settings-monitor-written = Εγγραφή { $speed }
settings-monitor-received = Λήψη { $speed }
settings-monitor-sent = Αποστολή { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Μέγιστο { $speed }
settings-monitor-graph = Τελευταία 5 λεπτά: { $values }
settings-monitor-range = { $low } έως { $high }
settings-monitor-gpus-unreadable = Δεν είναι δυνατή η ανάγνωση των τιμών της GPU
settings-monitor-no-gpu = Δεν υπάρχει GPU
settings-monitor-gpu-driver = Δεν είναι δυνατή η ανάγνωση της χρήσης, επειδή το nvidia-smi δεν είναι διαθέσιμο
settings-monitor-gpu-permission = Δεν είναι δυνατή η ανάγνωση της χρήσης χωρίς δικαίωμα
settings-monitor-gpu-unsupported = Δεν είναι δυνατή η ανάγνωση της χρήσης αυτής της GPU
settings-monitor-unreadable = Δεν είναι δυνατή η ανάγνωση
settings-monitor-disk-space-unreadable = Δεν είναι δυνατή η ανάγνωση του χώρου σε χρήση
settings-monitor-disk-speed-unreadable = Δεν είναι δυνατή η ανάγνωση της ταχύτητας ανάγνωσης και εγγραφής

## Errors

settings-file-missing = Το αρχείο ρυθμίσεων δεν βρέθηκε.
settings-not-saved = Η αποθήκευση απέτυχε: { $error }
settings-refused = Ο διακομιστής Gasho το απέρριψε.
settings-no-answer = Δεν ήρθε απάντηση.
