# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Ολοκληρώθηκε
turns-state-ask = Ερώτηση
turns-state-wait = Αναμονή
turns-state-working = Εργάζεται
turns-state-progress = Σε εξέλιξη
turns-state-post = Δημοσίευση

## What the message box says while it is empty

turns-placeholder-reaction = Γράψτε τι να κάνει και πότε
turns-placeholder-next = Στείλτε την επόμενη προτροπή
turns-placeholder-next-number = Η αποστολή ξεκινά τον γύρο { $turn } και σας πηγαίνει στον πιο πρόσφατο
turns-placeholder-interrupt = Στείλτε προτροπή ενώ εργάζεται
turns-placeholder-interrupt-number = Η αποστολή προστίθεται στην εργασία του γύρου { $turn }
turns-placeholder-after-work = Προτροπή για μετά από αυτή την εργασία
turns-placeholder-after-work-number = Η αποστολή ξεκινά τον γύρο { $turn } μετά από αυτή την εργασία

## The button to the latest turn, over the message box

turns-latest = Επιστροφή στον πιο πρόσφατο (γύρος { $turn })
turns-latest-working = Εργάζεται στον γύρο { $turn } · Προβολή
turns-latest-waiting = Ο γύρος { $turn } σας περιμένει · Προβολή
turns-latest-ask = Ο γύρος { $turn } έχει ερώτηση για εσάς · Προβολή
turns-latest-done = Ο γύρος { $turn } ολοκληρώθηκε · Προβολή

## The row of the turns, and what shows over one the pointer is on

turns-earlier = Παλαιότεροι: { $count }
turns-preview = Γύρος { $turn } · { $from } → { $to }
turns-preview-state = Γύρος { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Εσείς: { $prompt }

## The list of the turns

turns-list = Λίστα
turns-list-all = { $count ->
    [one] { $count } γύρος, πρώτα οι πιο πρόσφατοι
   *[other] { $count } γύροι, πρώτα οι πιο πρόσφατοι
}
turns-list-found = { $count ->
    [one] { $count } γύρος
   *[other] { $count } γύροι
}
turns-list-none = Κανένας γύρος δεν ταιριάζει
turns-list-gap = — Τίποτα από { $from } έως { $to }

## A turn's page

turns-heading = Γύρος { $turn } · Εσείς
turns-heading-at = Γύρος { $turn } · Εσείς · { $time }
turns-heading-post = Γύρος { $turn } · Εκτελέστηκε το { $name } · { $time }
turns-post-event = Συμβάν: { $event }
turns-post-ran = Εκτελέστηκε το { $name }
turns-answers-ask = Απαντά στην ερώτηση του γύρου { $turn }
turns-answered-by = Η απάντησή σας: «{ $prompt }» (γύρος { $turn })
turns-took = { $time } · { $minutes } λεπ.
turns-added = Προστέθηκε
turns-added-at = Προστέθηκε · παραλήφθηκε στις { $time }
turns-stop-hook = Συνεχίστηκε από το hook Stop
turns-steps-hidden = Δεν εμφανίζονται: { $said ->
    [one] { $said } ενδιάμεσο μήνυμα
   *[other] { $said } ενδιάμεσα μηνύματα
} και { $tools ->
    [one] { $tools } κλήση εργαλείου
   *[other] { $tools } κλήσεις εργαλείων
}
turns-steps-show = Εμφάνιση
turns-steps-hide = Απόκρυψη

## A turn just sent, or under way

turns-sent-sending = Αποστολή…
turns-sent-starting = Έναρξη εργασίας…
turns-working-tool = Εργάζεται · κλήση εργαλείου { $call }
turns-answer-comes = Η απάντηση θα εμφανιστεί εδώ μόλις ολοκληρωθεί η εργασία.
turns-waiting = Σας περιμένει
turns-waiting-tip = Απαντήστε στο πλαίσιο μηνύματος

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Επιτράπηκε: { $what }
turns-answer-always = Επιτρέπεται από εδώ και πέρα: { $what }
turns-answer-deny = Δεν επιτράπηκε: { $what }
turns-answer-question = Απαντήθηκε ερώτηση: { $what }
turns-answer-approve = Εγκρίθηκε το σχέδιο
turns-answer-revise = Ζητήθηκαν αλλαγές στο σχέδιο: { $what }

## Skills

turns-skill = Δεξιότητα
turns-skill-started = Ξεκίνησε: { $skill }
turns-skills-used = Δεξιότητες που χρησιμοποιήθηκαν
turns-skill-by-person = Την πληκτρολογήσατε εσείς
turns-skill-by-claude = Τη χρησιμοποίησε το Claude
turns-skill-args = Ορίσματα
turns-skill-tools = { $count ->
    [one] { $count } κλήση εργαλείου κατά την εκτέλεσή της
   *[other] { $count } κλήσεις εργαλείων κατά την εκτέλεσή της
}
turns-skill-using = Χρήση: { $skill }
turns-skill-using-since = Χρήση: { $skill } · από τις { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Δημιουργείται
turns-reply-complete = Ολοκληρώθηκε
turns-reply-error = Σφάλμα
turns-reply-cancelled = Διακόπηκε
turns-working-since = Εργάζεται · από τις { $time }
turns-reply-haiku = Επικεφαλίδα γραμμένη από το Haiku
turns-reply-regenerate = Αναδημιουργία
turns-reply-not-regenerated = Δεν ήταν δυνατή η αναδημιουργία της απάντησης: { $error }
turns-reply-not-sent = Δεν ήταν δυνατή η αποστολή της προτροπής.
turns-reply-maybe-sent = Η προτροπή ίσως δεν στάλθηκε. Αν δεν υπάρχει στη συνομιλία, δοκιμάστε ξανά.
turns-cvp = CVP ({ $tier })
turns-cvp-account = Το CVP είναι ενεργοποιημένο στις ρυθμίσεις του λογαριασμού
turns-cvp-on = Το CVP είναι ενεργό

## What the agent does while it works

turns-now = Αυτή τη στιγμή
turns-awaiting-what = Περιμένει
turns-awaiting-then = Μετά από αυτό
turns-told = Τι έγραψε
turns-activity-empty = Δεν έχει γίνει ακόμη τίποτα
turns-activity-waiting = Σε ετοιμότητα
turns-activity-more = { $count ->
    [one] { $count } ακόμη βήμα
   *[other] { $count } ακόμη βήματα
}
turns-activity-less = Εμφάνιση λιγότερων

## Its steps, and the tool calls in them

turns-steps = Βήματα
turns-steps-done = Ολοκληρωμένα: { $done } από { $count }
turns-waiting-steps = Βήματα
turns-waiting-steps-at = Βήμα { $step } / { $steps }
turns-step-tools = { $count ->
    [one] { $count } κλήση εργαλείου
   *[other] { $count } κλήσεις εργαλείων
}
turns-step-errors = { $count ->
    [one] { $count } σφάλμα
   *[other] { $count } σφάλματα
}
turns-step-running = Εκτελείται
turns-step-success = Πέτυχε
turns-step-error = Σφάλμα
turns-step-stopped = Διακόπηκε
turns-step-no-result = Χωρίς αποτέλεσμα
turns-step-said = Ενδιάμεσο μήνυμα
turns-step-args = Ορίσματα
turns-step-no-args = (Κανένα)

## What runs in the background

turns-background = Εκτελούνται στο παρασκήνιο
turns-background-still = Εκτελούνται ακόμη
turns-task-monitor = Παρακολούθηση
turns-task-agent = Υποπράκτορας
turns-task-workflow = Ροή εργασίας
turns-task-shell = Κέλυφος
turns-task-since = εδώ και { $time }
turns-task-stop = Διακοπή
turns-task-stopping = Διακοπή…
turns-task-stop-tip = Το διακόπτει στη λίστα εργασιών του Claude Code και ενημερώνει το Claude
