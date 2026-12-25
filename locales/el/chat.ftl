# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Νέα συζήτηση
chat-today = Σήμερα
chat-yesterday = Χθες
chat-earlier = Παλαιότερα
chat-none = Δεν υπάρχουν ακόμη συζητήσεις.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Η ενσωματωμένη οθόνη του Just Chat δεν είναι διαθέσιμη.
chat-connecting = Αναμονή για σύνδεση με τον διακομιστή Gasho…
chat-missing = Αυτή η συζήτηση δεν βρέθηκε. Είτε διαγράφηκε είτε ο διακομιστής εργασίας της είναι offline.

## The first screen of a new chat

chat-start-with = Συζήτηση με το { $agent }
chat-starting = Έναρξη…
chat-runs-on = Εκτελείται στον { $server } ·{ " " }
chat-change-server = Αλλαγή στις Ρυθμίσεις

## The chat open

chat-saving-name = Αποθήκευση…
chat-rename-tip = Μετονομασία
chat-delete-ends = Τερματίζεται και η συνεδρία.
chat-offline = Ο { $server } είναι offline. Μόλις συνδεθεί ξανά, μπορείτε να συνεχίσετε από εκεί που σταματήσατε.
chat-not-started = Η συνεδρία αυτής της συζήτησης δεν έχει ξεκινήσει ακόμη.
chat-start = Έναρξη
chat-not-reopened = Δεν ήταν δυνατό να ανοίξει ξανά η συνομιλία αυτής της συζήτησης.
chat-open-again = Επανάληψη
chat-start-another = Έναρξη νέας συζήτησης
chat-waiting-session = Αναμονή για τη συνεδρία…
chat-reopening = Άνοιγμα ξανά της συνομιλίας…
chat-keep-session = Αποθήκευση της συνεδρίας στη λίστα

## Why no chat can be started

chat-server-outdated = Το gasho-daemon στον { $server } δεν μπορεί να ξεκινήσει συζητήσεις. Ενημερώστε το gasho-daemon.
chat-server-part-stopped = Το Just Chat δεν εκτελείται στον { $server }.
chat-open-plugins = Άνοιγμα οθόνης «Πρόσθετα»
chat-server-cannot = Δεν είναι δυνατή η έναρξη συζητήσεων σε αυτόν τον διακομιστή εργασίας.
chat-no-server = Κανένας διακομιστής εργασίας δεν μπορεί να ξεκινήσει συζήτηση. Ενημερώστε το gasho-daemon σε έκδοση που υποστηρίζει συζητήσεις.
chat-daemon-cannot = Αυτό το gasho-daemon δεν μπορεί να ξεκινήσει συζητήσεις.
chat-part-stopped = Το τμήμα daemon του Just Chat δεν εκτελείται.
chat-agent-outdated = Το gasho-daemon αυτού του διακομιστή εργασίας δεν μπορεί να ξεκινήσει αυτόν τον πράκτορα.
chat-agent-not-installed = Δεν είναι εγκατεστημένο σε αυτόν τον διακομιστή εργασίας.
chat-agent-logged-out = Πρέπει να συνδεθείτε στον λογαριασμό.
chat-agent-cannot = Δεν μπορεί να ξεκινήσει σε αυτόν τον διακομιστή εργασίας.
chat-agent-no-chats = Το gasho-daemon αυτού του διακομιστή εργασίας δεν υποστηρίζει συζητήσεις με αυτόν τον πράκτορα.

## What went wrong

chat-unknown-reason = Η αιτία είναι άγνωστη.
chat-no-session-id = Δεν επιστράφηκε αναγνωριστικό συνεδρίας.
chat-session-missing = Η συνεδρία που συνεχίστηκε δεν βρέθηκε.
chat-session-ended = Η συνεδρία της συζήτησης τερματίστηκε.
chat-session-not-ended = Δεν ήταν δυνατός ο τερματισμός της συνεδρίας: { $error }
chat-session-not-kept = Δεν ήταν δυνατή η αποθήκευση της συνεδρίας στη λίστα συζητήσεων: { $error }
chat-launched-not-kept = Η συνεδρία ξεκίνησε, αλλά δεν ήταν δυνατή η αποθήκευσή της στη λίστα συζητήσεων: { $error }
chat-resumed-not-kept = Η συνομιλία συνεχίστηκε, αλλά δεν ήταν δυνατή η αποθήκευσή της στη λίστα συζητήσεων: { $error }
chat-setting-not-kept = Η αποθήκευση απέτυχε: { $why }
chat-value-not-saved = Δεν ήταν δυνατή η αποθήκευση της τιμής.
chat-answer-unread = Δεν ήταν δυνατή η ανάγνωση της απόκρισης του Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Δημιουργία συζήτησης
chat-log-attach = Αποθήκευση συνεδρίας συζήτησης
chat-log-rename = Μετονομασία συζήτησης
chat-log-delete = Διαγραφή συζήτησης

## Just Chat's settings

chat-settings-server = Διακομιστής εργασίας
chat-settings-server-note = Οι νέες συζητήσεις ξεκινούν σε αυτόν τον διακομιστή εργασίας. Οι υπάρχουσες συνεχίζουν να εκτελούνται στον διακομιστή εργασίας όπου δημιουργήθηκαν.
chat-settings-offline = { $server } (offline)
