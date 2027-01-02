# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Ενορχήστρωση

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Αυτή η συνεδρία γίνεται ο ενορχηστρωτής: αναθέτει εργασίες σε συνεδρίες άλλων πρακτόρων και μοντέλων και συγκεντρώνει τα αποτελέσματά τους.
orchestration-commander-model = Μοντέλο του ενορχηστρωτή
orchestration-launch = Έναρξη με ενορχήστρωση…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } για το { $agent }
orchestration-limit-of-account = { $limit } για το { $agent } ({ $account })
orchestration-limit-of-model = Όριο { $model }
orchestration-reached = { $limit }: συμπληρώθηκε.
orchestration-used = { $limit }: χρησιμοποιήθηκε το { $percent }%.
orchestration-near = { $limit }: κοντεύει να συμπληρωθεί.
orchestration-as-reached = { $limit }: συμπληρώθηκε
orchestration-as-used = { $limit }: χρησιμοποιήθηκε το { $percent }%
orchestration-as-near = { $limit }: κόντευε να συμπληρωθεί
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Έχει ήδη ανανεωθεί.
orchestration-stays-once-usable = Θα μπορέσετε να συνεχίσετε σε αυτή τη συνομιλία μόλις το επιτρέψει ξανά το όριο
orchestration-stays-after-reset = Θα μπορέσετε να συνεχίσετε σε αυτή τη συνομιλία μετά την ανανέωση
orchestration-stays = Μπορείτε να συνεχίσετε σε αυτή τη συνομιλία ως έχει
orchestration-not-switched = «Χωρίς αλλαγή»: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Μεταβίβαση ενορχήστρωσης
orchestration-handoff-about = Με τη «Μεταβίβαση», το μοντέλο που επιλέγετε γίνεται ο νέος ενορχηστρωτής. Παραλαμβάνει την πρόοδο των βημάτων και τις εργασίες σε εξέλιξη και συνεχίζει. Αυτή η συνομιλία διατηρείται.
orchestration-handoff-none = Κανένα μοντέλο δεν μπορεί να αναλάβει τώρα: όλα είτε δεν είναι διαθέσιμα είτε πλησιάζουν το όριο χρήσης τους. Αυτή η συνομιλία διατηρείται.
orchestration-handoff-best = Προτεινόμενο
orchestration-handoff-keep = Χωρίς αλλαγή
orchestration-handoff-go = Μεταβίβαση
orchestration-handoff-going = Μεταβίβαση…
orchestration-handoff-failed = Κάτι πήγε στραβά. Δοκιμάστε ξανά.
orchestration-handoff-notice = Μεταβίβαση της συνεδρίας «{ $session }»: { $says }
orchestration-rerouted = Έγινε αλλαγή από { $from } σε { $to }
orchestration-trust = Εμπιστοσύνη στον φάκελο
orchestration-trust-asks = Να θεωρηθεί αξιόπιστος αυτός ο φάκελος και να ξεκινήσει το «{ $name }»;
orchestration-trust-about = Αν τον εμπιστευτείτε, το Claude Code θα μπορεί να διαβάζει και να γράφει τα αρχεία του φακέλου και να εκτελεί εντολές. Οι ρυθμίσεις και τα hooks του φακέλου μπορεί να εκτελούνται χωρίς να ερωτηθείτε. Το Claude Code θυμάται την επιλογή σας και δεν θα ερωτηθείτε ξανά.
orchestration-trust-changed = Οι προειδοποιήσεις του Claude Code άλλαξαν, οπότε ο φάκελος δεν θεωρείται ακόμη αξιόπιστος. Ελέγξτε τις νέες προειδοποιήσεις και απαντήστε ξανά.
orchestration-trust-refusing = «Χωρίς εμπιστοσύνη»: η εργασία δεν ξεκινά και ο ενορχηστρωτής ενημερώνεται
orchestration-trust-refuse = Χωρίς εμπιστοσύνη
orchestration-trust-go = Εμπιστοσύνη και έναρξη
orchestration-trust-going = Έναρξη…
orchestration-trust-notice = Εμπιστοσύνη στον φάκελο του «{ $name }»: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = Το { $agent } δεν είναι εγκατεστημένο
orchestration-logged-out = Χωρίς σύνδεση σε λογαριασμό { $agent }
orchestration-untold = Δεν ήταν δυνατός ο έλεγχος του { $agent }
orchestration-no-account = Αυτή η σύνδεση API δεν υπάρχει

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } ρόλος · { $changed }
   *[other] { $count } ρόλοι · { $changed }
}
orchestration-value-built-in = χωρίς αλλαγές
orchestration-value-changed = με αλλαγές
orchestration-needs-update = Χρειάζεται ενημέρωση
orchestration-old-hub = Χρειάζεται έκδοση του διακομιστή Gasho (gasho-hub) που να μπορεί να αποθηκεύει αυτές τις ρυθμίσεις. Ενημερώστε το gasho-hub για να τις αλλάξετε εδώ.
orchestration-old-daemon = Κανένας διακομιστής εργασίας δεν έχει gasho-daemon που να υποστηρίζει αυτές τις ρυθμίσεις. Ενημερώστε το gasho-daemon για να τις αλλάξετε εδώ.
orchestration-not-saved-yet = Όσα εμφανίζονται εδώ δεν έχουν αποθηκευτεί ακόμη. Οι άλλες συσκευές σας και το gasho-daemon χρησιμοποιούν ακόμη τις προηγούμενες ρυθμίσεις.
orchestration-not-kept = Η αποθήκευση απέτυχε: { $why }
orchestration-discard = Απόρριψη αλλαγών
orchestration-save-again = Αποθήκευση ξανά
orchestration-reset = Επαναφορά προεπιλογών
orchestration-reset-ask = Διαγραφή όλων των ρυθμίσεων ενορχήστρωσης και επαναφορά των ενσωματωμένων προεπιλογών; Θα διαγραφούν και οι ρόλοι που προσθέσατε και τα δυνατά σημεία που αλλάξατε.
orchestration-reset-confirm = Επαναφορά ενσωματωμένων προεπιλογών

## Its orchestrator

orchestration-commander = Ενορχηστρωτής
orchestration-commander-about = Το μοντέλο που είναι αρχικά επιλεγμένο όταν ενεργοποιείτε την «Ενορχήστρωση» στην οθόνη έναρξης συνεδρίας
orchestration-commander-none = Δεν έχει οριστεί (επιλογή στην οθόνη έναρξης συνεδρίας)
orchestration-own-model = Προεπιλεγμένο μοντέλο
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (σύνδεση API)
orchestration-api-of = Σύνδεση API για το { $agent }

## Its roles

orchestration-roles = Μοντέλα ανά ρόλο
orchestration-roles-about = Οι ρόλοι είναι τα είδη εργασιών που αναθέτει ο ενορχηστρωτής. Κάθε ρόλο αναλαμβάνει το πρώτο υποψήφιο μοντέλο που μπορεί να χρησιμοποιηθεί, από πάνω προς τα κάτω. Ισχύει το ίδιο σε κάθε συσκευή.
orchestration-role = Ρόλος
orchestration-role-model = Μοντέλο
orchestration-role-and-model = Ρόλος και μοντέλο
orchestration-role-own = Δικός σας
orchestration-role-changed = Με αλλαγές
orchestration-role-no-model = Κανένα διαθέσιμο μοντέλο αυτή τη στιγμή
orchestration-role-others = και { $count } ακόμη
orchestration-passed = { $model }: { $why }
orchestration-unread = Το gasho-daemon διαβάζει τη λίστα μοντέλων του { $agent } την πρώτη φορά που του αναθέτει εργασία
orchestration-unread-short = Άγνωστο ακόμη αν μπορεί να χρησιμοποιηθεί
orchestration-role-reset = Επαναφορά αυτού του ρόλου
orchestration-role-delete = Διαγραφή αυτού του ρόλου
orchestration-candidate-add = Προσθήκη μοντέλου…
orchestration-candidate-remove = Αφαίρεση από τα υποψήφια
orchestration-role-new = Προσθήκη ρόλου
orchestration-role-new-name = Όνομα ρόλου (π.χ. Μετάφραση)
orchestration-role-new-model = Μοντέλο…
orchestration-role-new-add = Προσθήκη
orchestration-role-no-name = Πληκτρολογήστε όνομα για τον ρόλο.
orchestration-role-there = Ο ρόλος «{ $name }» υπάρχει ήδη.
orchestration-role-pick-model = Επιλέξτε μοντέλο για τον ρόλο.
orchestration-role-too-many = Μπορείτε να αλλάξετε ή να προσθέσετε έως { $max } ρόλους συνολικά.

## The Effort of a role

orchestration-effort-recommended = Προτεινόμενο
orchestration-effort-recommended-of = Προτεινόμενο ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Σταθερό
orchestration-effort-as-role = Ίδιο με τον ρόλο
orchestration-effort-fixed-about = Εκτελείται σε αυτό το επίπεδο, ό,τι κι αν αποφασίσει ο ενορχηστρωτής, ή σε ένα κοντινό, αν το μοντέλο δεν το διαθέτει.
orchestration-effort-about = Αποφασίζει ο ενορχηστρωτής, ανάλογα με τη δυσκολία της εργασίας.
orchestration-effort-usual-about = Συνήθως { $usual }. Ο ενορχηστρωτής μπορεί να το αλλάξει ανάλογα με την εργασία.
orchestration-effort-range-about = Συνήθως { $usual }, και { $hard } για δύσκολες εργασίες. Ο ενορχηστρωτής μπορεί να το αλλάξει.

## What the models are good at

orchestration-models = Δυνατά σημεία των μοντέλων
orchestration-models-about = Ο ενορχηστρωτής τα διαβάζει όταν επιλέγει σε ποιο μοντέλο θα αναθέσει μια εργασία. Ισχύει το ίδιο σε κάθε συσκευή.
orchestration-models-others = Άλλα μοντέλα ({ $count })
orchestration-models-none = Δεν έχουν γραφτεί ακόμη δυνατά σημεία
orchestration-tags = Δυνατά σημεία (χωρίστε τα με κόμμα)
orchestration-tags-example = π.χ. ταχύτητα, έρευνα
orchestration-tags-too-many = Μπορείτε να γράψετε έως { $max } δυνατά σημεία.
orchestration-tag-too-long = Κάθε δυνατό σημείο μπορεί να έχει έως { $max } χαρακτήρες.
orchestration-note = Σημειώσεις
orchestration-note-example = π.χ. Καλό στην αξιολόγηση κώδικα Rust
orchestration-model-reset = Επαναφορά ενσωματωμένων
orchestration-model-clear = Εκκαθάριση

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Όταν πλησιάζει ένα όριο
orchestration-limits-about = Πόσο από ένα όριο μπορεί να χρησιμοποιηθεί πριν γίνει αλλαγή σε άλλο μοντέλο, ώστε να μη σταματήσει η εργασία. Οι εργασίες που ανατέθηκαν αλλάζουν μοντέλο αυτόματα, ενώ για τον ενορχηστρωτή ζητείται πρώτα η επιβεβαίωσή σας. Ισχύει το ίδιο σε κάθε συσκευή.
orchestration-limits-worker = Εργασίες που ανατέθηκαν
orchestration-limits-worker-about = Πάνω από αυτό το ποσοστό, η εργασία περνά αυτόματα στο επόμενο υποψήφιο μοντέλο του ρόλου
orchestration-limits-commander-about = Πάνω από αυτό το ποσοστό, σας ζητείται στη συνομιλία να επιλέξετε αν θα γίνει μεταβίβαση σε άλλο μοντέλο
orchestration-limits-default = { $share }% (προεπιλογή)
