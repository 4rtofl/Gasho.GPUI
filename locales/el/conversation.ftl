# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count ->
    [one] { $count } κλήση εργαλείου
   *[other] { $count } κλήσεις εργαλείων
}
conversation-tool-input = Είσοδος
conversation-tool-result = { $count ->
    [one] Αποτέλεσμα ({ $count } χαρακτήρας)
   *[other] Αποτέλεσμα ({ $count } χαρακτήρες)
}
conversation-tool-error = { $count ->
    [one] Σφάλμα ({ $count } χαρακτήρας)
   *[other] Σφάλμα ({ $count } χαρακτήρες)
}
conversation-tool-result-label = Αποτέλεσμα
conversation-tool-no-result = (Κανένα ακόμη)
conversation-tool-no-output = (Χωρίς έξοδο)
conversation-tool-failed = Σφάλμα
conversation-tools-failed = { $count ->
    [one] { $count } σφάλμα
   *[other] { $count } σφάλματα
}
conversation-subagent = Υποπράκτορας
conversation-copy = Αντιγραφή
conversation-copied = Αντιγράφηκε

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Ο διακομιστής εργασίας «{ $server }» είναι offline. Τα υπόλοιπα θα φορτωθούν μόλις συνδεθεί.
conversation-not-loaded = Δεν ήταν δυνατή η φόρτωση της συνομιλίας: { $error }
conversation-empty = Δεν υπάρχουν ακόμη μηνύματα
conversation-loading-older = Φόρτωση προηγούμενων μηνυμάτων…

## Lines of the conversation

conversation-unreadable = Αυτή η γραμμή δεν μπορεί να εμφανιστεί
conversation-interrupted = Διακόπηκε
conversation-summarized = Η συνομιλία συνοψίστηκε
conversation-link-disabled = Ο σύνδεσμος απενεργοποιήθηκε για λόγους ασφαλείας

## What the person sent

conversation-sent = Μηνύματα που στείλατε
conversation-image = Εικόνα
conversation-pending-command = Αναμονή για εκτέλεση (μόλις ολοκληρωθεί η εργασία)
conversation-pending-running = Εκτελείται…
conversation-pending-message = Αναμονή για αποστολή (μόλις ολοκληρωθεί η εργασία)
conversation-pending-step = Αναμονή για αποστολή (μετά το τρέχον βήμα)

## Files and images

conversation-press-to-show = { $name } (κλικ για προβολή)
conversation-press-to-save = { $name } (κλικ για αποθήκευση)
conversation-press-to-enlarge = { $name } (κλικ για μεγέθυνση)
conversation-files-offline = Ο διακομιστής εργασίας είναι offline, οπότε τα αρχεία δεν μπορούν να αποθηκευτούν.
conversation-media-offline = Ο διακομιστής εργασίας είναι offline, οπότε οι εικόνες και τα βίντεο δεν μπορούν να εμφανιστούν.
conversation-media-files-offline = Ο διακομιστής εργασίας είναι offline, οπότε οι εικόνες και τα βίντεο δεν μπορούν να εμφανιστούν και τα αρχεία δεν μπορούν να αποθηκευτούν.
conversation-files-not-sent = Δεν ήταν δυνατή η αποστολή: { $error }
conversation-no-reason = (δεν καταγράφηκε αιτία)
conversation-image-named = Εικόνα: { $name }
conversation-image-unsupported = { $name }: Αυτή η μορφή δεν μπορεί να εμφανιστεί ({ $type })
conversation-image-missing = { $name }: Δεν μπορεί να εμφανιστεί (το αρχείο ίσως διαγράφηκε ή μετακινήθηκε)
conversation-type-unknown = άγνωστος τύπος

## An image over the whole window

conversation-viewer-previous = Προηγούμενη (←)
conversation-viewer-next = Επόμενη (→)
conversation-viewer-unsupported = Αυτή η μορφή δεν μπορεί να εμφανιστεί ({ $type })
conversation-viewer-missing = Δεν μπορεί να εμφανιστεί (το αρχείο ίσως διαγράφηκε ή μετακινήθηκε)
conversation-viewer-unreadable = Δεν ήταν δυνατή η ανάγνωση της εικόνας. Το αρχείο ίσως δεν υπάρχει πια ή ο διακομιστής εργασίας ίσως δεν είναι συνδεδεμένος.
conversation-viewer-scale = Ζουμ
conversation-viewer-fit = Προσαρμογή
conversation-viewer-fit-tip = Προσαρμογή ώστε να φαίνεται ολόκληρη η εικόνα
conversation-subtasks = Εργασίες που ανατέθηκαν
conversation-subtask-open = Άνοιγμα
conversation-subtask-stop = Διακοπή
conversation-subtask-stopping = Διακοπή…
conversation-subtask-stop-tip = Διακόπτει αυτή την εργασία. Η συνομιλία παραμένει και μπορείτε να την ανοίξετε αργότερα
conversation-subtask-not-stopped = Δεν ήταν δυνατή η διακοπή
conversation-subtask-full = Άνοιγμα σε πλήρη οθόνη
conversation-subtasks-given = Εργασίες που ανατέθηκαν: { $count }
conversation-subtask-working = Εργάζεται
conversation-subtask-done = Ολοκληρώθηκε
conversation-subtask-stopped = Σταμάτησε
conversation-subtask-unfinished = Δεν ολοκληρώθηκε
conversation-subtask-not-started = Δεν ήταν δυνατή η έναρξη: { $error }
conversation-subtasks-used = Πράκτορες που ανέλαβαν εργασίες
conversation-subtasks-more = { $count } ακόμη
