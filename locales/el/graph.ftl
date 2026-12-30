# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Γράφημα κλάδων
graph-branches-not-kept = Δεν ήταν δυνατό να αποθηκευτεί αν η λίστα κλάδων είναι ανοιχτή. { $error }

## The folder as it is now, under the title

graph-detached = Εκτός κλάδου (detached HEAD)
graph-read-at = Φορτώθηκε στις { $time }
graph-changes = Αλλαγές χωρίς commit: { $changes }
graph-staged = { $count } staged
graph-unstaged = { $count } unstaged
graph-untracked = { $count } untracked
graph-no-changes = Καμία αλλαγή χωρίς commit

## Branches

graph-branches = Κλάδοι ({ $count })
graph-checked-out = Checked out
graph-open-on-github = Άνοιγμα στο GitHub
graph-no-upstream = Χωρίς upstream
graph-upstream-gone = Διαγραμμένο upstream
graph-upstream-gone-tip = Το { $upstream } διαγράφηκε
graph-in-sync = Συγχρονισμένος
graph-in-sync-tip = Ίδιος με το { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit δεν έχει γίνει ακόμη push στο { $upstream }
   *[other] { $count } commit δεν έχουν γίνει ακόμη push στο { $upstream }
}
graph-behind = { $count ->
    [one] { $count } commit στο { $upstream } δεν έχει γίνει ακόμη pull
   *[other] { $count } commit στο { $upstream } δεν έχουν γίνει ακόμη pull
}

## Commits

graph-commits = Commit
graph-no-commits = Δεν υπάρχουν ακόμη commit.
graph-truncated = Εμφανίζονται τα { $count } πιο πρόσφατα.
graph-open-commit = Άνοιγμα του commit στο GitHub
graph-head-detached = HEAD (εκτός κλάδου)
graph-ref-checked-out = { $name } (checked out)
graph-ref-synced = { $name }. Ίδιο commit με το { $upstream }
graph-ref-checked-out-synced = { $name } (checked out). Ίδιο commit με το { $upstream }
graph-ref-remote = { $name } (απομακρυσμένος)
graph-ref-tag = Ετικέτα { $name }
