# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Πρόσθετα
plugins-search = Αναζήτηση ονόματος ή λειτουργίας
plugins-tab-installed = Εγκατεστημένα
plugins-tab-find = Περιήγηση
plugins-tab-updates = Ενημερώσεις
plugins-none-match = Δεν ταιριάζει κανένα πρόσθετο.
plugins-none-to-update = Δεν υπάρχουν πρόσθετα για ενημέρωση.
plugins-none-installed = Δεν έχουν εγκατασταθεί ακόμη πρόσθετα.
plugins-no-catalog = Δεν υπάρχει κατάλογος GashoPlugins.
plugins-catalog-loading = Φόρτωση του καταλόγου…
plugins-catalog-empty = Το GashoPlugins δεν έχει πρόσθετα.
plugins-catalog-not-loaded = Ο κατάλογος δεν έχει φορτωθεί ακόμη.
plugins-on-server = Τα πρόσθετα που είναι εγκατεστημένα στον διακομιστή Gasho.
plugins-catalog-failed = Δεν ήταν δυνατή η φόρτωση του καταλόγου: { $why }

## Updating them all

plugins-update-all = Ενημέρωση όλων ({ $count })
plugins-updating-all = Ενημέρωση ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] Ενημέρωση { $count } προσθέτου;
   *[other] Ενημέρωση { $count } προσθέτων;
}
plugins-update-all-how = Οι νέες εκδόσεις λαμβάνονται από το GashoPlugins και αντικαθιστούν τις παλιές μία προς μία. Κάθε νέα έκδοση αρχίζει να λειτουργεί αμέσως, στις ανοιχτές οθόνες και στο gasho-daemon.
plugins-update-all-failed-one = Όποιο πρόσθετο δεν μπορεί να ενημερωθεί μένει ως έχει και τα υπόλοιπα συνεχίζουν.
plugins-update-all-leaving = Αν φύγετε από αυτή την οθόνη, η ενημέρωση του τρέχοντος προσθέτου ολοκληρώνεται, αλλά τα επόμενα δεν ενημερώνονται.
plugins-confirm-update = Ενημέρωση

## A card and its button

plugins-actions = { $count ->
    [one] { $count } ενέργεια
   *[other] { $count } ενέργειες
}
plugins-asks = Τι ζητά από το Gasho
plugins-install = Εγκατάσταση
plugins-installing = Εγκατάσταση…
plugins-installed = Εγκαταστάθηκε
plugins-is-installed = Εγκατεστημένο
plugins-update = Ενημέρωση
plugins-updating = Ενημέρωση…
plugins-updated = Ενημερώθηκε

## What a plugin may do, one to a line

plugins-may-input = Αποστολή μηνυμάτων σε συνεδρίες
plugins-may-launch = Έναρξη συνεδριών
plugins-may-remove-session = Διαγραφή συνεδριών
plugins-may-remove-worktree = Διαγραφή worktree
plugins-may-notification = Λήψη ειδοποιήσεων συνεδριών
plugins-may-terminal = Άνοιγμα τερματικών
plugins-permissions = Άδειες: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Δεν εκτελείται σε διακομιστή εργασίας.
plugins-old-daemon = Παλιό gasho-daemon σε διακομιστή εργασίας.
plugins-not-in-catalog = Δεν είναι στον κατάλογο GashoPlugins.
plugins-absorbed = Ενσωματώθηκε στο Gasho. Αφαιρέστε το.
plugins-two-themes = Είναι ενεργά δύο ή περισσότερα θέματα και χρησιμοποιείται το { $theme }. Απενεργοποιήστε όσα δεν χρησιμοποιείτε.
plugins-version-needs-api = Η { $version } χρειάζεται το API { $api }.
plugins-needs-api = Μη συμβατό με αυτό το Gasho (θέλει API προσθέτων { $api }).
plugins-disabled = Είναι απενεργοποιημένο.
plugins-in-development = Σε ανάπτυξη (συνδεδεμένο από φάκελο)
plugins-web-part = Ό,τι προσθέτει στις οθόνες λειτουργεί μόνο με το Gasho στο πρόγραμμα περιήγησης.

## Its detail

plugins-asks-nothing = Δεν επιδρά σε συνεδρίες ή worktree
plugins-where = Πού εκτελείται
plugins-where-everywhere = Στην εφαρμογή και σε κάθε διακομιστή εργασίας
plugins-where-app = Μόνο στην εφαρμογή
plugins-open-settings = Άνοιγμα ρυθμίσεων αυτού του προσθέτου
plugins-enabled-at-once = Ενεργοποιείται αμέσως μετά την εγκατάσταση.
plugins-detail-installing = Εγκατάσταση…
plugins-detail-updating = Ενημέρωση…
plugins-detail-changing = Αλλαγή…
plugins-update-to = Ενημέρωση στην v{ $version }
plugins-enable = Ενεργοποίηση
plugins-disable = Απενεργοποίηση
plugins-remove = Αφαίρεση
plugins-remove-link = Αφαίρεση (διαγραφή του συνδέσμου)
plugins-disabled-everywhere = Είναι απενεργοποιημένο, οπότε δεν εκτελείται σε κανέναν διακομιστή εργασίας.
plugins-no-working-servers = Δεν έχουν καταχωριστεί ακόμη διακομιστές εργασίας.

## How its part on a working server stands

plugins-state-running = Εκτελείται
plugins-state-stopped = Ξεκινά
plugins-state-off = Ανενεργό
plugins-state-old = Παλιό gasho-daemon
plugins-state-failed = Απέτυχε

## Before it is installed

plugins-install-ask = Εγκατάσταση του { $name };
plugins-version-description = { $version } · { $description }
plugins-install-note = Ενεργοποιείται αμέσως μετά την εγκατάσταση. Τα πρόσθετα εκτελούνται με τις ίδιες άδειες που έχουν οι οθόνες του ίδιου του Gasho.
plugins-install-servers = Το τμήμα που εκτελείται σε διακομιστές εργασίας εκτελείται σε όλους, ακόμη και σε όσους καταχωρίσετε αργότερα.

## Removing it, with 元に戻す

plugins-removed = Αφαιρέθηκε το { $name }
plugins-restored = Επανήλθε το { $name }

## Its settings

plugins-setting-shared = Κοινή ρύθμιση για όλες τις συσκευές
plugins-not-a-number = Πληκτρολογήστε έναν αριθμό.

## Errors

plugins-not-installed-now = Η εγκατάσταση απέτυχε.
plugins-not-updated = Η ενημέρωση απέτυχε.
plugins-not-updated-to = Η ενημέρωση στην { $version } απέτυχε.
plugins-not-removed = Η αφαίρεση απέτυχε.
plugins-failed-why = { $failed } { $why }
plugins-waiting = Μια άλλη αλλαγή είναι ακόμη σε εξέλιξη.
plugins-is-missing = Το πρόσθετο δεν είναι εγκατεστημένο.
plugins-is-disabled = Το πρόσθετο είναι απενεργοποιημένο.
plugins-api-unsupported = Αυτή η έκδοση του API προσθέτων δεν υποστηρίζεται.
plugins-result-unknown = Η σύνδεση με τον διακομιστή Gasho χάθηκε και το αποτέλεσμα είναι άγνωστο.
