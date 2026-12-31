# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] { $count } συνομιλία είναι ανοιχτή εκτός Gasho
   *[other] { $count } συνομιλίες είναι ανοιχτές εκτός Gasho
}
tabs-outside-move = Μεταφορά στο Gasho

## The tabs

tabs-header-hide = Απόκρυψη κεφαλίδας
tabs-header-show = Εμφάνιση κεφαλίδας
tabs-launch = Έναρξη νέας συνεδρίας σε αυτό το worktree
tabs-delete-asks = Διαγραφή…
tabs-session-of-account = { $session } ({ $account })
tabs-account = Λογαριασμός: { $account }
tabs-background = { $count ->
    [one] { $count } εργασία εκτελείται στο παρασκήνιο
   *[other] { $count } εργασίες εκτελούνται στο παρασκήνιο
}
tabs-order-not-saved = Δεν ήταν δυνατή η αποθήκευση της σειράς των καρτελών. { $error }
tabs-not-pinned = Δεν ήταν δυνατό το καρφίτσωμα της καρτέλας.
tabs-not-unpinned = Δεν ήταν δυνατό το ξεκαρφίτσωμα της καρτέλας.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Άνοιγμα ξανά προηγούμενης συνομιλίας
tabs-history = Προηγούμενες συνομιλίες
tabs-history-agent-account = Λογαριασμός { $agent }
tabs-history-own-account = Ο ίδιος με πριν
tabs-history-loading = Φόρτωση…
tabs-history-untitled = (Συνομιλία χωρίς τίτλο)
tabs-history-empty = Δεν υπάρχουν προηγούμενες συνομιλίες για να ανοίξετε ξανά.
tabs-history-open = Άνοιγμα

## The header

tabs-home = Αρχική
tabs-session-account = Ο λογαριασμός αυτής της συνεδρίας (όχι ο προεπιλεγμένος)
tabs-session-api = Η σύνδεση API αυτής της συνεδρίας ({ $model })
tabs-header-account = Λογαριασμός: { $account }
tabs-files = Αρχεία
tabs-files-tip = Άνοιγμα των αρχείων στον φάκελο αυτής της συνεδρίας
tabs-last-active = Τελευταία δραστηριότητα { $ago }
tabs-cost = Κόστος ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = Πολλά αποθετήρια…
tabs-repos-tip = Επιλέξτε αποθετήριο για άνοιγμα στο GitHub
tabs-repos-count = Αποθετήρια ({ $count })
tabs-repo-on-github = Άνοιγμα στο GitHub
tabs-repo-without-github = Δεν είναι στο GitHub
tabs-repo-without-github-tip = Δεν έχει απομακρυσμένο αποθετήριο στο GitHub (origin)
tabs-branches = Κλάδοι…
tabs-branches-tip = Άνοιγμα του γραφήματος κλάδων με εναλλαγή μεταξύ αποθετηρίων
tabs-branch-tip = Άνοιγμα του γραφήματος κλάδων
tabs-branch-on-github = Άνοιγμα στο GitHub

tabs-island-more = Πίνακες προσθέτων
tabs-island-close = Σύμπτυξη κεφαλίδας
