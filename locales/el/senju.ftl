# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Προβολή
senju-level-operate = Έλεγχος
senju-level-use = Χρήση
senju-level-view-note = Τραβά στιγμιότυπα οθόνης και τα μεγεθύνει
senju-level-operate-note = Κάνει κλικ, πληκτρολογεί, κάνει κύλιση κ.λπ. (περιλαμβάνει την προβολή)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Άδεια οθόνης
senju-ask-view = Προβολή οθόνης της συσκευής { $device }
senju-ask-operate = Έλεγχος οθόνης της συσκευής { $device }
senju-ask-use = Χρήση οθόνης της συσκευής { $device }
senju-ask-operate-note = Ο έλεγχος περιλαμβάνει την προβολή.
senju-ask-held = Τον έλεγχο έχει τώρα η συνεδρία «{ $session }». Αν τον μεταφέρετε σε αυτή τη συνεδρία, εκείνη τον χάνει.
senju-answer-once = Μόνο αυτή τη φορά
senju-answer-once-tip = Το επιτρέπει μόνο αυτή τη φορά
senju-answer-session = Για αυτή τη συνεδρία
senju-answer-session-view-tip = Προβολή της οθόνης για το υπόλοιπο αυτής της συνεδρίας
senju-answer-session-operate-tip = Έλεγχος της οθόνης για το υπόλοιπο αυτής της συνεδρίας
senju-answer-session-use-tip = Χρήση της οθόνης για το υπόλοιπο αυτής της συνεδρίας
senju-answer-move = Μεταφορά σε αυτή τη συνεδρία
senju-answer-move-tip = Μεταφέρει τον έλεγχο σε αυτή τη συνεδρία
senju-ask-refuse = Άρνηση
senju-ask-refuse-tip = Το αρνείται και δεν ρωτά ξανά σε αυτή τη συνεδρία. Ό,τι γράψετε μαζί φτάνει στο { $agent }.

## What a session is allowed, on its card on the home

senju-revoke = Ανάκληση
senju-grant = Άδεια για οθόνη
senju-not-revoked = Η ανάκληση απέτυχε.
senju-connection-lost = Η σύνδεση χάθηκε και το αποτέλεσμα είναι άγνωστο.

## The dialog that allows a session a screen

senju-grant-heading = Άδεια για οθόνη
senju-grant-note = Επιτρέπει σε αυτή τη συνεδρία να χρησιμοποιεί, μέχρι να τερματιστεί, την οθόνη της συσκευής που επιλέγετε. Μπορείτε να ανακαλέσετε την άδεια οποτεδήποτε στην κάρτα της συνεδρίας.
senju-grant-device = Συσκευή
senju-grant-no-device = Δεν υπάρχουν συσκευές με Senju.
senju-grant-device-off = Η συσκευή έχει τη ρύθμιση «{ $policy }»
senju-grant-level = Τι μπορεί να κάνει
senju-grant-moves = Τον έλεγχο έχει τώρα η συνεδρία «{ $session }». Αν δώσετε την άδεια, ο έλεγχος μεταφέρεται σε αυτή τη συνεδρία.
senju-grant-confirm = Να επιτραπεί
senju-grant-move = Μεταφορά από { $session }
senju-not-granted = Δεν ήταν δυνατό να δοθεί η άδεια.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Σταμάτησε
senju-needs-human = Απαιτεί ενέργεια στη συσκευή
senju-stopped-note = Ο διακόπτης διακοπής είναι ενεργός. Όλες οι κλήσεις στα εργαλεία οθόνης απορρίπτονται και οι άδειες που είχαν δοθεί δεν ισχύουν πια.
senju-operator = Συνεδρία που έχει τον έλεγχο: { $session }
senju-policy-heading = Τι επιτρέπεται στις συνεδρίες
senju-policy-off = Να μην επιτρέπεται
senju-policy-off-note = Καμία συνεδρία δεν μπορεί να τη χρησιμοποιήσει και καμία δεν το ζητά
senju-policy-ask = Ερώτηση κάθε φορά
senju-policy-ask-note = Ρωτά σε κάθε συνεδρία, και για προβολή και για έλεγχο
senju-policy-view = Να επιτρέπεται η προβολή
senju-policy-view-note = Επιτρέπει την προβολή χωρίς ερώτηση και ρωτά για τον έλεγχο
senju-policy-operate = Να επιτρέπεται ο έλεγχος
senju-policy-operate-note = Επιτρέπει και την προβολή και τον έλεγχο χωρίς ερώτηση
