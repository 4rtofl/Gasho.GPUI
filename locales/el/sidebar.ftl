# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Αρχική
sidebar-devices = Συσκευές
sidebar-devices-update = Ενημέρωση
sidebar-plugins = Πρόσθετα
sidebar-automations = Αυτοματισμοί
sidebar-more = Άλλα εργαλεία
sidebar-more-plugin = Πρόσθετο { $name }
sidebar-more-settings = Προσαρμογή πλαϊνής γραμμής
sidebar-settings = Ρυθμίσεις
sidebar-accounts = Λογαριασμοί
sidebar-accounts-login = Σύνδεση
sidebar-mark-updates = { $count ->
    [one] { $count } διαθέσιμη ενημέρωση
   *[other] { $count } διαθέσιμες ενημερώσεις
}
sidebar-mark-notices = { $count ->
    [one] { $count } ειδοποίηση
   *[other] { $count } ειδοποιήσεις
}
sidebar-mark-update = Διαθέσιμη ενημέρωση
sidebar-reconnecting = Επανασύνδεση…

## The Reactions

sidebar-reactions-none = Δεν υπάρχουν ακόμη Reactions
sidebar-reactions-unfold = Ανάπτυξη
sidebar-reactions-fold = Σύμπτυξη
sidebar-reactions-by-run = Κατά τελευταία εκτέλεση
sidebar-reactions-not-run = Δεν έχει εκτελεστεί ακόμη

## The list of worktrees

sidebar-worktrees = Worktree
sidebar-worktrees-of = Worktree · { $repos }
sidebar-clone = Κλωνοποίηση αποθετηρίου
sidebar-order-reset = Επαναφορά σειράς τελευταίας χρήσης
sidebar-list-not-started = Δεν ξεκίνησε ακόμη
sidebar-list-not-shown = Εμφανίζονται τα worktree, επειδή η λίστα του προσθέτου { $plugin } δεν μπορεί να εμφανιστεί (δείτε την αιτία στην οθόνη του προσθέτου).
sidebar-list-trouble = Λίστα συνεδριών στην πλαϊνή γραμμή: { $why }
sidebar-worktree-deleting = Διαγράφεται
sidebar-worktree-waiting = Αναμονή
sidebar-worktree-unfold = Ανάπτυξη
sidebar-worktree-fold = Σύμπτυξη
sidebar-worktree-branch = Κλάδος { $branch }
sidebar-worktree-folder = Φάκελος { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Φιλτράρισμα ανά αποθετήριο
sidebar-filter-grouping = Ομαδοποίηση
sidebar-filter-flat = Καμία
sidebar-filter-by-repo = Ανά αποθετήριο
sidebar-filter-by-status = Εργάζεται ή σε αδράνεια
sidebar-filter-by-hand = Δικές σας καταστάσεις
sidebar-filter-view = Προβολή
sidebar-filter-nest = Ένθεση των worktree
sidebar-filter-manage = Διαχείριση αποθετηρίων…
sidebar-filter-button = Φιλτράρισμα και ομαδοποίηση
sidebar-filter-button-on = Φιλτράρισμα και ομαδοποίηση ({ $states })
sidebar-filter-on-repos = φιλτράρισμα: { $repos }
sidebar-filter-on-grouping = ομαδοποίηση: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Σας περιμένει
sidebar-group-waiting-tip = Worktree με συνεδρία που περιμένει να απαντήσετε σε αίτημα άδειας ή ερώτηση ή να εγκρίνετε ένα σχέδιο
sidebar-group-busy = Εργάζεται
sidebar-group-busy-tip = Worktree με συνεδρία όπου εργάζεται το Claude
sidebar-group-idle = Σε αδράνεια
sidebar-group-idle-tip = Worktree όπου το Claude είναι έτοιμο για την επόμενη προτροπή σας
sidebar-group-offline-tip = Worktree με συνεδρίες σε διακομιστή εργασίας που δεν είναι συνδεδεμένος
sidebar-group-none = Χωρίς συνεδρίες
sidebar-group-none-tip = Worktree χωρίς συνεδρίες (όσα είχαν συνεδρίες που τερματίστηκαν και όσα ανήκουν σε αποθετήρια που προσθέσατε, ακόμη και σε διακομιστή εργασίας που δεν είναι συνδεδεμένος)
sidebar-group-other = Άλλα
sidebar-group-outside = Εκτός αποθετηρίων
sidebar-group-outside-tip = { $machine } · Φάκελοι εκτός αποθετηρίων
sidebar-group-folder-unknown = Άγνωστος φάκελος
sidebar-group-waiting-count = { $count } σε αναμονή

## Starting a session from a heading

sidebar-launch-in = Έναρξη νέας συνεδρίας στο { $group }
sidebar-launch-with-agent = Έναρξη με πράκτορα
sidebar-launch-with-account = Έναρξη με πράκτορα και λογαριασμό
sidebar-launch-failed = Δεν ήταν δυνατή η έναρξη της συνεδρίας.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Συνέχιση…
sidebar-state-waiting = Αναμονή
sidebar-state-failed = Σφάλμα
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = { $count } ακόμη

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Πληκτρολογήστε ένα όνομα.
sidebar-name-too-long = Το όνομα μπορεί να έχει έως { $count } χαρακτήρες.
sidebar-name-control = Το όνομα δεν μπορεί να περιέχει αλλαγές γραμμής ή χαρακτήρες ελέγχου.
sidebar-delete-outside = Οι φάκελοι εκτός αποθετηρίου Git δεν μπορούν να διαγραφούν από το Gasho.
sidebar-delete-main = Το κύριο worktree ενός αποθετηρίου (ο ίδιος ο φάκελος του αποθετηρίου) δεν μπορεί να διαγραφεί.
sidebar-delete-outdated = Το gasho-daemon στον { $machine } είναι πολύ παλιό και δεν μπορεί να διαγράψει worktree. Ενημερώστε το gasho-daemon.
sidebar-remove-outdated = Το gasho-daemon στον { $machine } είναι πολύ παλιό και δεν μπορεί να αφαιρέσει αποθετήρια. Ενημερώστε το gasho-daemon.
sidebar-remove-not-added = Αυτό το αποθετήριο δεν έχει προστεθεί στον { $machine }.
