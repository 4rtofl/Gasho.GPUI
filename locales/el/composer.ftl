# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Προεπιλογή ({ $model })
composer-model-default-note = Το προεπιλεγμένο (προτεινόμενο) μοντέλο του Claude Code
composer-model-opus-note = Για σύνθετες αλλά και καθημερινές εργασίες
composer-model-fable-note = Για τα πιο δύσκολα προβλήματα
composer-model-sonnet-note = Αποδοτικό για απλές εργασίες
composer-model-haiku-note = Οι πιο γρήγορες απαντήσεις σε σύντομες ερωτήσεις
composer-model-now = Τρέχον μοντέλο
composer-model-api-note = Το μοντέλο της σύνδεσης API (δεν αλλάζει)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Άλλα μοντέλα
composer-switches-on-send = Η αλλαγή γίνεται κατά την αποστολή
composer-switches-on-send-simplify = Η αλλαγή γίνεται κατά την αποστολή (Απλοποίηση απαντήσεων: ναι)
composer-switches-on-send-to = Αλλαγή σε { $names } κατά την αποστολή
composer-effort-low = Προτεραιότητα στην ταχύτητα
composer-effort-medium = Τυπικό
composer-effort-high = Σκέφτεται προσεκτικά
composer-effort-xhigh = Σκέφτεται ακόμη πιο προσεκτικά
composer-effort-max = Σκέφτεται όσο πιο προσεκτικά γίνεται
composer-effort-and-ultracode = Effort και Ultracode
composer-tools-heading = Εργαλεία
composer-tools-both = Ultracode και Fast
composer-tools-simplify = Απλοποίηση απαντήσεων
composer-tools-simplify-on = Απλοποίηση απαντήσεων (ναι)
composer-tools-goal = Στόχος
composer-tools-goal-about = Το επόμενο μήνυμα γίνεται ο στόχος

## The message box

composer-placeholder = Γράψτε μια προτροπή για τον πράκτορα…
composer-chat-placeholder = Γράψτε ένα μήνυμα…
composer-read-only = Δεν μπορείτε να γράψετε σε αυτή τη συνεδρία από το Gasho
composer-shell = Κέλυφος
composer-shell-tip = Ό,τι αρχίζει με «!» εκτελείται ως εντολή κελύφους, στη λειτουργία κελύφους του Claude Code
composer-send = Αποστολή
composer-send-run = Εκτέλεση
composer-send-schedule = Προγραμματισμός
composer-send-stop = Διακοπή (Esc)
composer-session-starting = Αναμονή για την έναρξη της συνεδρίας…
composer-session-ended = Αυτή η συνεδρία τερματίστηκε

## The line under the message box

composer-hint-send = { $keys } για αποστολή
composer-hint-run = { $keys } για εκτέλεση της εντολής κελύφους
composer-hint-break = { $keys } για νέα γραμμή
composer-hint-not-started-here = Η συνεδρία δεν ξεκίνησε από το Gasho, οπότε δεν μπορείτε να στείλετε κάτι
composer-too-long = Το μήνυμά σας είναι πολύ μεγάλο. Μπορεί να έχει έως 20.000 χαρακτήρες.
composer-waiting-to-send = { $count ->
    [one] { $count } μήνυμα σε αναμονή. Θα σταλεί μόλις ολοκληρωθεί η εργασία.
   *[other] { $count } μηνύματα σε αναμονή. Θα σταλούν με τη σειρά μόλις ολοκληρωθεί η εργασία.
}
composer-waiting-elsewhere = Δεν μπορείτε να απαντήσετε σε αυτό το αίτημα από το Gasho. Απαντήστε στο τερματικό ή στην επίσημη εφαρμογή.
composer-unsent = Η σύνδεση χάθηκε, οπότε η τελευταία προτροπή σας μπορεί να μην έφτασε.
composer-unsent-put-back = Επαναφορά στο πλαίσιο μηνύματος
composer-unsent-put-back-of = { $count ->
    [one] Επαναφορά στο πλαίσιο μηνύματος (απομένει { $count })
   *[other] Επαναφορά στο πλαίσιο μηνύματος (απομένουν { $count })
}
composer-session-no-model = Δεν μπορείτε να αλλάξετε μοντέλο σε αυτή τη συνεδρία.
composer-session-no-effort = Δεν μπορείτε να αλλάξετε το Effort σε αυτή τη συνεδρία.
composer-session-no-ultracode = Δεν μπορείτε να χρησιμοποιήσετε το Ultracode σε αυτή τη συνεδρία.
composer-session-no-fast = Δεν μπορείτε να χρησιμοποιήσετε το Fast σε αυτή τη συνεδρία.
composer-model-no-model = Το τρέχον μοντέλο δεν επιτρέπει την αλλαγή μοντέλου.
composer-model-no-effort = Το τρέχον μοντέλο δεν επιτρέπει την αλλαγή του Effort.
composer-model-no-ultracode = Δεν μπορείτε να χρησιμοποιήσετε το Ultracode με το τρέχον μοντέλο.
composer-model-no-fast = Δεν μπορείτε να χρησιμοποιήσετε το Fast με το τρέχον μοντέλο.

## Attachments (src/attachment.rs)

composer-attach = Επισύναψη αρχείων
composer-plus-tip = Επισύναψη αρχείων και άλλα
composer-drop = Αφήστε εδώ για επισύναψη
composer-attach-not-to-shell = Δεν είναι δυνατή η επισύναψη αρχείων σε εντολή κελύφους
composer-attach-shell = Δεν είναι δυνατή η επισύναψη αρχείων σε εντολή κελύφους.
composer-attach-shell-remove = Δεν είναι δυνατή η επισύναψη αρχείων σε εντολή κελύφους. Αφαιρέστε τα συνημμένα.
composer-attach-too-many = { $count ->
    [one] Μπορείτε να επισυνάψετε μόνο { $count } αρχείο
   *[other] Μπορείτε να επισυνάψετε έως { $count } αρχεία
}
composer-attach-too-large = Το { $name } ξεπερνά τα { $size } MB
composer-attach-too-large-together = Τα συνημμένα μπορούν να είναι έως { $size } MB συνολικά
composer-attach-too-large-to-send = Τα συνημμένα μπορούν να είναι έως { $size } MB συνολικά.
composer-attach-unreadable = Δεν ήταν δυνατή η ανάγνωση του { $name }: { $error }
composer-attach-folder = Δεν είναι δυνατή η επισύναψη του { $name }, επειδή είναι φάκελος
composer-attach-not-a-file = Δεν είναι δυνατή η επισύναψη του { $name }, επειδή δεν είναι κανονικό αρχείο
composer-attach-problems = { $first } (και { $count } ακόμη)

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] Στάλθηκε { $count } προτροπή
   *[other] Στάλθηκαν { $count } προτροπές
}
composer-waiting-cancel = Ακύρωση
composer-waiting-sending = Αποστολή…
composer-waiting-until-done = Θα σταλεί μόλις ολοκληρωθεί η εργασία
composer-waiting-until-done-turn = Θα σταλεί μόλις ολοκληρωθεί η εργασία · θα γίνει ο γύρος { $turn }
composer-waiting-for-step = Θα φτάσει μετά το τρέχον βήμα · δεν ακυρώνεται
composer-waiting-until-step = Θα φτάσει μετά το τρέχον βήμα
composer-waiting-for-answer = Θα φτάσει μόλις απαντήσετε στο αίτημα
composer-waiting-to-join = Θα ενταχθεί στην εργασία της προηγούμενης προτροπής

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Προγραμματισμός μηνύματος
composer-schedule-at = { $date }, { $hour }:{ $minute }
composer-schedule-sending = Αποστολή: { $time } ({ $left })
composer-schedule-soon = από στιγμή σε στιγμή
composer-schedule-in-minutes = σε { $count } λεπ.
composer-schedule-in-hours = σε { $count } ώρ.
composer-schedule-in-hours-minutes = σε { $hours } ώρ. { $minutes } λεπ.
composer-schedule-in-days = { $count ->
    [one] σε { $count } ημέρα
   *[other] σε { $count } ημέρες
}
composer-schedule-in-days-hours = { $days ->
    [one] σε { $days } ημέρα και { $hours } ώρ.
   *[other] σε { $days } ημέρες και { $hours } ώρ.
}
composer-schedule-sends-note = { $sending }, ακόμη και όταν αυτή η οθόνη είναι κλειστή.
composer-schedule-failed = Το μήνυμα για τις { $time } απέτυχε
composer-schedule-change = Αλλαγή
composer-schedule-cancel = Ακύρωση
composer-schedule-dismiss = Αφαίρεση
composer-schedule-no-files = Δεν είναι δυνατός ο προγραμματισμός μηνύματος με συνημμένα. Αφαιρέστε τα ή στείλτε το χωρίς προγραμματισμό.
composer-schedule-no-goal = Δεν είναι δυνατός ο προγραμματισμός στόχου. Απενεργοποιήστε τον στόχο ή στείλτε το μήνυμα χωρίς προγραμματισμό.
composer-schedule-past = Η ώρα αποστολής έχει περάσει. Επιλέξτε άλλη ώρα.
composer-schedule-not-kept = Ο προγραμματισμός απέτυχε.
composer-schedule-not-canceled = Η ακύρωση απέτυχε.
composer-schedule-heading = Προγραμματισμός μηνύματος
composer-schedule-edit-heading = Αλλαγή ώρας αποστολής
composer-schedule-time = Ώρα
composer-schedule-pick-later = Δεν μπορείτε να επιλέξετε ώρα στο παρελθόν.
composer-schedule-confirm = Επιβεβαίωση
composer-schedule-not-changed = Δεν ήταν δυνατή η αλλαγή της ώρας.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Γύρος { $turn } · { $heading }
composer-next-if-stopped = Αν διακόψετε χωρίς να απαντήσετε, ακολουθεί η πρώτη προτροπή που στείλατε
composer-next-if-denied = Αν το αρνηθείτε, ακολουθεί η πρώτη προτροπή που στείλατε

## A permission request

composer-permission-heading = Αίτημα άδειας
composer-permission-input = Είσοδος
composer-permission-allow = Να επιτραπεί
composer-permission-always = Να επιτρέπεται πάντα ({ $what })
composer-permission-always-tip = Από εδώ και πέρα θα επιτρέπεται χωρίς ερώτηση: { $what }
composer-permission-deny = Άρνηση
composer-permission-deny-claude = Το Claude σταματά την εργασία και περιμένει την επόμενη προτροπή σας
composer-permission-deny-agent = Ενημερώνει το { $agent } για την άρνησή σας και εκείνο απαντά ανάλογα
composer-permission-old-daemon = Δεν μπορείτε να απαντήσετε από το Gasho, επειδή το gasho-daemon αυτού του διακομιστή εργασίας είναι πολύ παλιό. Απαντήστε στο τερματικό ή στην επίσημη εφαρμογή.

## A question

composer-question-from = Ερώτηση από το { $agent }
composer-question-many = Επιλέξτε όσα θέλετε
composer-question-as-message = Δεν μπορείτε να απαντήσετε σε αυτή την ερώτηση απευθείας από το Gasho. Όταν απαντήσετε, η ερώτηση στο τερματικό κλείνει και η απάντησή σας στέλνεται στο Claude ως επόμενο μήνυμα.
composer-question-answered = Απαντημένες: { $answered } από { $total }
composer-question-sent = Στάλθηκε
composer-question-answer = Απάντηση
composer-question-answer-all = Απαντήστε σε όλες τις ερωτήσεις
composer-question-stop = Διακοπή χωρίς απάντηση
composer-question-stop-claude = Διακόπτει το Claude χωρίς απάντηση. Το Claude περιμένει την επόμενη προτροπή σας.
composer-question-stop-agent = Επιστρέφει στο { $agent } χωρίς απάντηση
composer-question-bubble = ✋ Ερώτηση

## A question to answer in the terminal

composer-terminal-badge = Απάντηση στο τερματικό
composer-terminal-expired = Ο χρόνος της ερώτησης έληξε και δεν μπορείτε πια να απαντήσετε από το Gasho. Απαντήστε στο τερματικό.
composer-terminal-undelivered = Αυτή η ερώτηση δεν έφτασε στο Gasho, οπότε δεν μπορείτε να απαντήσετε από εδώ. Απαντήστε στο τερματικό.
composer-terminal-unanswerable = Δεν μπορείτε πια να απαντήσετε σε αυτή την ερώτηση από το Gasho. Απαντήστε στο τερματικό.
composer-terminal-attach = Εκτελέστε αυτή την εντολή στον διακομιστή εργασίας για να ανοίξετε το τερματικό αυτής της συνεδρίας (Ctrl+] για έξοδο).
composer-terminal-list = Εκτελέστε αυτή την εντολή στον διακομιστή εργασίας για να δείτε τη λίστα με τα τερματικά των συνεδριών.
composer-terminal-pick = Βρείτε στη λίστα το όνομα για τον φάκελο αυτής της συνεδρίας ({ $folder }) και ανοίξτε το με { $command } (Ctrl+] για έξοδο).
composer-terminal-pick-command = gasho-daemon attach <όνομα>
composer-open-official-app = Άνοιγμα στην επίσημη εφαρμογή

## A plan to approve

composer-plan-heading = Έγκριση σχεδίου
composer-plan-question = Το { $agent } έφτιαξε ένα σχέδιο. Να προχωρήσει;
composer-plan-auto = Ναι, σε λειτουργία auto
composer-plan-edits = Ναι, με έγκριση κάθε επεξεργασίας
composer-plan-edits-tip = Ζητά άδεια κάθε φορά που επεξεργάζεται ένα αρχείο
composer-plan-revise = Πείτε τι να αλλάξει
composer-plan-send = Αποστολή
composer-plan-stop = Διακοπή
composer-plan-stop-tip = Διακόπτει το Claude χωρίς έγκριση του σχεδίου. Το Claude περιμένει την επόμενη προτροπή σας.

## The work running in the background

composer-background-heading = Εκτελούνται στο παρασκήνιο
composer-background-show = Εμφάνιση όσων εκτελούνται στο παρασκήνιο
composer-background-hide = Απόκρυψη όσων εκτελούνται στο παρασκήνιο
composer-background-stop = Διακοπή
composer-background-stop-tip = Το διακόπτει στη λίστα εργασιών του Claude Code. Το Claude ενημερώνεται για τη διακοπή.
composer-background-stop-all = Διακοπή όλων
composer-background-stop-all-tip = Διακόπτει όλα όσα εκτελούνται στο παρασκήνιο
composer-background-stopping = Διακοπή…

## A paused session coming back

composer-resuming = Συνέχιση του { $agent }.
composer-not-resumed = Η συνέχιση απέτυχε: { $error }
composer-resume-again = Επανάληψη
