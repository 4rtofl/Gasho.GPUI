# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Άνοιγμα IntegratedBrowser
browser-close = Κλείσιμο IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = Άνοιγμα IntegratedBrowser (τον έλεγχο έχει: { $agent })

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Νέα καρτέλα
browser-close-tab = Κλείσιμο καρτέλας
browser-widen = Επέκταση πάνω από τη συνομιλία
browser-put-beside = Επαναφορά δίπλα στη συνομιλία
browser-go-forward = Εμπρός
browser-stop-loading = Διακοπή
browser-more-actions = Περισσότερα
browser-address-hint = URL ή αριθμός θύρας

## The menu

browser-page-width = Πλάτος σελίδας
browser-width-of-panel = Πλάτος πλαισίου
browser-width-of-tablet = Tablet
browser-width-of-phone = Κινητό
browser-open-in-default = Άνοιγμα στο προεπιλεγμένο πρόγραμμα περιήγησης
browser-clear-site-data = Διαγραφή cookie και αποθηκευμένων δεδομένων

## The pages offered

browser-ports = Θύρες σε χρήση
browser-ports-of = Θύρες σε χρήση στον { $server }
browser-recent-pages = Πρόσφατες σελίδες

## Why there is no page

browser-starting = Άνοιγμα προγράμματος περιήγησης…
browser-not-opened = Δεν ήταν δυνατό το άνοιγμα του προγράμματος περιήγησης
browser-no-chromium = Το Chromium δεν είναι εγκατεστημένο
browser-needs-chromium = Για να χρησιμοποιήσετε το πρόγραμμα περιήγησης, πρέπει να γίνει λήψη του Chromium στον { $server }.
browser-fetch-chromium = Λήψη Chromium
browser-fetching-chromium = Λήψη Chromium σε εξέλιξη
browser-unreachable = Δεν είναι δυνατή η σύνδεση με { $place }
browser-port-unused = Κανένα πρόγραμμα στον { $server } δεν ακούει σε αυτή τη θύρα.
browser-open-place = Άνοιγμα { $place }
browser-reconnecting = Επανασύνδεση με τον διακομιστή Gasho…
browser-server-unknown = Δεν υπάρχουν πληροφορίες για αυτόν τον διακομιστή εργασίας.
browser-old-daemon = Το gasho-daemon σε αυτόν τον διακομιστή εργασίας είναι πολύ παλιό και δεν μπορεί να ανοίξει πρόγραμμα περιήγησης. Ενημερώστε το gasho-daemon.
browser-session-gone = Αυτή η συνεδρία δεν υπάρχει στον διακομιστή εργασίας.

## Errors

browser-only-web = Μπορούν να ανοίξουν μόνο διευθύνσεις http και https.
browser-address-unreadable = Δεν είναι δυνατή η ανάγνωση της διεύθυνσης.
browser-address-too-long = Η διεύθυνση είναι πολύ μεγάλη.
browser-not-copied = Δεν ήταν δυνατή η αντιγραφή. { $error }
browser-copied-in-part = Το επιλεγμένο κείμενο είναι μεγάλο, οπότε αντιγράφηκαν μόνο οι πρώτοι 100.000 χαρακτήρες.
browser-paste-too-long = Το κείμενο για επικόλληση είναι πολύ μεγάλο (έως 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Εμφανίζεται μόνο η πρώτη επιλογή
   *[other] Εμφανίζονται μόνο οι πρώτες { $count } επιλογές
}

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Προσθήκη σχολίου
browser-comment-end = Τέλος (Esc)
browser-comment-hint = Γράψτε ένα σχόλιο
browser-comment-post-now = Άμεση δημοσίευση
browser-comment-post = Δημοσίευση
browser-comment-put = Προσθήκη
browser-comment-delete = Διαγραφή
browser-comment-maybe-sent = Ίσως δεν στάλθηκε
browser-comments-show = Εμφάνιση λίστας σχολίων
browser-comments-hide = Κλείσιμο λίστας σχολίων
browser-comments-post-all = Δημοσίευση όλων των σχολίων
browser-comments-post-all-now = Δημοσίευση όλων
browser-comments-count = { $count ->
    [one] { $count } σχόλιο
   *[other] { $count } σχόλια
}
browser-comments-none = Δεν υπάρχουν σχόλια.
browser-comments-not-sent = Δεν ήταν δυνατή η αποστολή των σχολίων
browser-comments-not-sent-why = Δεν ήταν δυνατή η αποστολή των σχολίων. { $why }
browser-session-takes-none = Δεν είναι δυνατή η αποστολή σε αυτή τη συνεδρία αυτή τη στιγμή.
browser-comments-answer-first = Απαντήστε πρώτα στην ερώτηση ή στο αίτημα άδειας και μετά δημοσιεύστε.
browser-comments-too-long = Μπορούν να σταλούν έως { $max } χαρακτήρες τη φορά. Αφαιρέστε σχόλια ή συντομεύστε τα.
browser-comment-post-now-not-kept = Δεν ήταν δυνατή η αποθήκευση της ρύθμισης «Άμεση δημοσίευση». { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Επισύναψη στιγμιότυπου στη συνομιλία
browser-console-attach = Επισύναψη στη συνομιλία
browser-console-errors = { $count ->
    [one] Κονσόλα ({ $count } σφάλμα)
   *[other] Κονσόλα ({ $count } σφάλματα)
}
browser-console-empty = Δεν υπάρχει τίποτα ακόμη.

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = Τον έλεγχο έχει: { $agent }
browser-agent-held = Τον έλεγχο έχετε εσείς. Σε αναμονή: { $agent }
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Ανάληψη ελέγχου
# The button beside browser-agent-held.
browser-agent-give = Επιστροφή ελέγχου: { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = Κατάδειξη «{ $name }»
browser-cursor-click-of = Κλικ σε «{ $name }»
browser-cursor-click = Κλικ
browser-cursor-type-of = Πληκτρολόγηση σε «{ $name }»
browser-cursor-type = Πληκτρολόγηση
browser-cursor-key-of = Πάτημα πλήκτρου σε «{ $name }»
browser-cursor-key = Πάτημα πλήκτρου
browser-cursor-scroll-of = Κύλιση «{ $name }»
browser-cursor-scroll = Κύλιση
browser-cursor-navigate-of = Άνοιγμα «{ $name }»
browser-cursor-navigate = Άνοιγμα σελίδας
browser-cursor-read-of = Ανάγνωση «{ $name }»
browser-cursor-read = Ανάγνωση σελίδας
browser-cursor-console-of = Ανάγνωση κονσόλας: «{ $name }»
browser-cursor-console = Ανάγνωση κονσόλας
browser-cursor-screenshot-of = Στιγμιότυπο: «{ $name }»
browser-cursor-screenshot = Λήψη στιγμιότυπου οθόνης

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Άδεια προγράμματος περιήγησης
browser-ask = Έλεγχος { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = Άνοιγμα και έλεγχος { $site } στο πρόγραμμα περιήγησης για το υπόλοιπο αυτής της συνεδρίας

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Διαγραφή cookie και αποθηκευμένων δεδομένων;
browser-data-note = Θα αποσυνδεθείτε από τους ιστότοπους που ανοίξατε στο πρόγραμμα περιήγησης της συνεδρίας «{ $session }».
browser-data-clear-now = Διαγραφή
browser-data-clearing = Διαγραφή…
browser-data-not-open = Το πρόγραμμα περιήγησης δεν είναι ανοιχτό.
