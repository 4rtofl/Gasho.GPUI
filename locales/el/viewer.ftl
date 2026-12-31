# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Άνοιγμα στην προβολή αρχείων
viewer-close = Κλείσιμο (Esc)
viewer-open-elsewhere = Άνοιγμα σε άλλη εφαρμογή
viewer-open-elsewhere-tip = Αποθήκευση σε αυτή τη συσκευή μόνο για ανάγνωση και άνοιγμα στην προεπιλεγμένη εφαρμογή του λειτουργικού
viewer-opening = Άνοιγμα…
viewer-opened = Το αρχείο στάλθηκε σε άλλη εφαρμογή. Αν δεν ανοίξει, ανοίξτε εσείς το αποθηκευμένο αρχείο: { $file }
viewer-not-opened = Δεν ήταν δυνατό το άνοιγμα του αρχείου σε άλλη εφαρμογή: { $error }
viewer-folder-not-made = Δεν ήταν δυνατή η δημιουργία φακέλου για την αποθήκευση: { $error }
viewer-save = Αποθήκευση
viewer-save-tip = Αποθήκευση σε αυτή τη συσκευή
viewer-save-tip-busy = Αποθηκεύεται άλλο αρχείο. Μόλις ολοκληρωθεί, μπορείτε να αποθηκεύσετε αυτό.
viewer-saving = Αποθήκευση…
viewer-kind = Αρχείο { $extension }
viewer-kind-unknown = Αρχείο
viewer-loading = Φόρτωση…
viewer-empty = Το αρχείο είναι κενό.
viewer-offline = Ο διακομιστής εργασίας είναι offline, οπότε δεν είναι δυνατή η ανάγνωση του αρχείου. Ανοίξτε το ξανά μόλις συνδεθεί.
viewer-too-large = Το αρχείο είναι μεγαλύτερο από 50 MB, οπότε το περιεχόμενό του δεν εμφανίζεται. Πατήστε «Αποθήκευση» για να το αποθηκεύσετε σε αυτή τη συσκευή.
viewer-text-too-large = Το αρχείο είναι πολύ μεγάλο, οπότε το περιεχόμενό του δεν εμφανίζεται. Το όριο για κείμενο είναι 1 MB.
viewer-not-shown = Δεν είναι δυνατή η εμφάνιση του περιεχομένου αρχείων αυτής της μορφής.
viewer-not-shown-large = Δεν είναι δυνατή η εμφάνιση του περιεχομένου αρχείων αυτής της μορφής. (Το όριο για αρχεία κειμένου είναι 1 MB.)
viewer-not-text = Δεν είναι δυνατή η εμφάνιση του περιεχομένου, επειδή δεν διαβάζεται ως κείμενο UTF-8. Το αρχείο έχει άλλη κωδικοποίηση ή δεν είναι κείμενο.
viewer-reader-stopped = Δεν ήταν δυνατό το άνοιγμα του αρχείου. Η διεργασία που διαβάζει το περιεχόμενο σταμάτησε στη μέση.
viewer-timed-out = Δεν ήταν δυνατό το άνοιγμα του αρχείου. Η ανάγνωση δεν ολοκληρώθηκε σε 30 δευτερόλεπτα και διακόπηκε.
viewer-given-up = Η ανάγνωση του αρχείου διακόπηκε.

## A 3D model

viewer-model-broken = Δεν ήταν δυνατό το άνοιγμα του αρχείου, επειδή είναι κατεστραμμένο.
viewer-model-empty = Δεν είναι δυνατή η εμφάνιση, επειδή το αρχείο δεν περιέχει επιφάνειες 3D.
viewer-model-too-fine = Δεν είναι δυνατή η εμφάνιση, επειδή το μοντέλο είναι υπερβολικά λεπτομερές.
viewer-model-too-complex = Δεν είναι δυνατή η εμφάνιση, επειδή το μοντέλο είναι υπερβολικά πολύπλοκο.
viewer-model-version = Δεν είναι δυνατή η εμφάνιση αρχείων glTF { $version }. Υποστηρίζεται μόνο η έκδοση 2.
viewer-model-needs = Δεν είναι δυνατή η εμφάνιση, επειδή το αρχείο χρησιμοποιεί το { $name }, που δεν υποστηρίζεται.
viewer-model-elsewhere = Δεν είναι δυνατή η εμφάνιση, επειδή μέρος του περιεχομένου βρίσκεται σε άλλο αρχείο.
viewer-model-size = Βάθος { $depth } × πλάτος { $width } × ύψος { $height }
viewer-model-size-meters = Βάθος { $depth } × πλάτος { $width } × ύψος { $height } m
viewer-model-size-tip = Το αρχείο δεν αναφέρει τη μονάδα των μηκών ούτε ποια πλευρά είναι πάνω. Τα περισσότερα προγράμματα 3D εκτύπωσης τα διαβάζουν σε mm. Το μοντέλο εμφανίζεται με τον άξονα { $up } προς τα πάνω.
viewer-model-size-meters-tip = Τα μήκη διαβάζονται σε μέτρα, όπως ορίζει το glTF. Ορισμένα προγράμματα τα εξάγουν σε mm χωρίς μετατροπή.
viewer-model-triangles = Τρίγωνα: { $count }
viewer-model-pictures-missing = Οι υφές που δεν διαβάζονται εμφανίζονται ως απλά χρώματα.
viewer-model-front = Μπροστά
viewer-model-front-tip = Προβολή από μπροστά, με ολόκληρο το μοντέλο ορατό
viewer-model-top = Πάνω
viewer-model-top-tip = Προβολή από πάνω, με ολόκληρο το μοντέλο ορατό
viewer-model-side = Πλάι
viewer-model-side-tip = Προβολή από δεξιά, με ολόκληρο το μοντέλο ορατό
viewer-model-flat-tip = Το μοντέλο είναι επίπεδο και δεν φαίνεται από αυτή την πλευρά

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Δεν αναφέρεται όνομα
viewer-font-weight = Πάχος
viewer-font-weights = { $min }–{ $max } (εμφάνιση με { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Δημιουργός
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Άδεια χρήσης
viewer-font-not-said = Δεν αναφέρεται
viewer-font-field = Κείμενο για προεπισκόπηση
viewer-font-absent = Δεν υπάρχουν σε αυτή τη γραμματοσειρά: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = λατινικά γράμματα
viewer-font-digits = ψηφία
viewer-font-hiragana = χιραγκάνα
viewer-font-kanji = κάντζι
viewer-font-missing = Το □ δείχνει χαρακτήρα που δεν υπάρχει σε αυτή τη γραμματοσειρά.
viewer-font-colored = Δεν είναι δυνατή η σωστή εμφάνιση χαρακτήρων που σχεδιάζονται με χρώματα ή ως εικόνες.
viewer-font-broken = Δεν ήταν δυνατό το άνοιγμα του αρχείου. Είναι κατεστραμμένο ή δεν είναι αρχείο γραμματοσειράς.
viewer-font-only-images = Δεν είναι δυνατή η εμφάνιση γραμματοσειρών με χαρακτήρες σε μορφή εικόνας.
viewer-font-too-detailed = Δεν είναι δυνατή η εμφάνιση της γραμματοσειράς, επειδή οι χαρακτήρες της έχουν υπερβολική λεπτομέρεια.
viewer-font-text-too-long = Δεν είναι δυνατή η εμφάνιση τόσο μεγάλου κειμένου, επειδή οι χαρακτήρες της γραμματοσειράς έχουν πολλή λεπτομέρεια. Δοκιμάστε μικρότερο κείμενο.

viewer-book-broken = Δεν ήταν δυνατό το άνοιγμα του αρχείου. Είναι κατεστραμμένο ή δεν είναι αρχείο EPUB.
viewer-book-drm = Δεν είναι δυνατό το άνοιγμα αυτού του ηλεκτρονικού βιβλίου, επειδή προστατεύεται με DRM, που εμποδίζει την αντιγραφή.
viewer-book-no-chapter = Δεν είναι δυνατή η εμφάνιση του κειμένου, επειδή το αρχείο αυτού του κεφαλαίου δεν διαβάζεται.
viewer-book-empty-chapter = Αυτό το κεφάλαιο δεν έχει κείμενο για εμφάνιση.
viewer-book-broken-chapter = Το αρχείο αυτού του κεφαλαίου είναι κατεστραμμένο, γι’ αυτό εμφανίζεται μόνο το μέρος που διαβάστηκε.
viewer-book-long-chapter = Αυτό το κεφάλαιο είναι μεγάλο, γι’ αυτό εμφανίζεται μόνο το πρώτο μέρος.
viewer-book-many-pictures = Ορισμένες εικόνες δεν εμφανίζονται, επειδή το κεφάλαιο έχει πολλές ή η σχεδίασή τους αργεί πολύ.
viewer-book-no-picture = Η εικόνα δεν μπορεί να εμφανιστεί
viewer-book-no-picture-named = Η εικόνα δεν μπορεί να εμφανιστεί: { $name }
viewer-book-chapter = Κεφάλαιο { $number }
viewer-book-contents = Περιεχόμενα
viewer-book-text = Κείμενο
viewer-book-previous = Προηγούμενο κεφάλαιο
viewer-book-next = Επόμενο κεφάλαιο
viewer-book-smaller = Μικρότερο κείμενο
viewer-book-larger = Μεγαλύτερο κείμενο

viewer-json-search = Αναζήτηση σε ονόματα και τιμές
viewer-json-not-found = Δεν βρέθηκε
viewer-json-previous = Προηγούμενο
viewer-json-next = Επόμενο
viewer-json-copy-path = Αντιγραφή διαδρομής
viewer-json-copy-value = Αντιγραφή τιμής
viewer-json-copied = Αντιγράφηκε
viewer-json-line-broken = Δεν μπορεί να διαβαστεί ως JSON
viewer-json-broken = Λάθος στη σύνταξη JSON στη γραμμή { $line }. Το αρχείο εμφανίζεται ως κείμενο.
viewer-json-broken-large = Λάθος στη σύνταξη JSON στη γραμμή { $line }. Ως κείμενο εμφανίζονται μόνο αρχεία έως 1 MB.
viewer-json-too-many = Το αρχείο έχει πάνω από 600.000 στοιχεία, γι’ αυτό το περιεχόμενό του δεν εμφανίζεται.
viewer-json-too-large = Το αρχείο είναι πολύ μεγάλο, γι’ αυτό το περιεχόμενό του δεν εμφανίζεται. Ένα JSON μπορεί να είναι έως 10 MB.
viewer-notebook-not-one = Αυτό δεν είναι έγκυρο Jupyter Notebook. Το αρχείο εμφανίζεται ως κείμενο.
viewer-notebook-not-one-large = Αυτό δεν είναι έγκυρο Jupyter Notebook. Ως κείμενο εμφανίζονται μόνο αρχεία έως 1 MB.
viewer-notebook-old = Αυτό το Jupyter Notebook έχει παλιά μορφή (nbformat 3 ή παλαιότερη), οπότε δεν μπορεί να εμφανιστεί σε κελιά. Το αρχείο εμφανίζεται ως κείμενο.
viewer-notebook-old-large = Αυτό το Jupyter Notebook έχει παλιά μορφή (nbformat 3 ή παλαιότερη), οπότε δεν μπορεί να εμφανιστεί σε κελιά. Ως κείμενο εμφανίζονται μόνο αρχεία έως 1 MB.
viewer-notebook-empty = Αυτό το σημειωματάριο δεν έχει κελιά.
viewer-notebook-more-cells = { $count ->
    [one] Το σημειωματάριο είναι μεγάλο, οπότε δεν εμφανίζεται { $count } ακόμη κελί.
   *[other] Το σημειωματάριο είναι μεγάλο, οπότε δεν εμφανίζονται { $count } ακόμη κελιά.
}
viewer-notebook-large-cell = Αυτό το κελί είναι πολύ μεγάλο, οπότε δεν εμφανίζεται.
viewer-notebook-more-results = { $count ->
    [one] Τα αποτελέσματα είναι πάρα πολλά, οπότε δεν εμφανίζεται { $count } ακόμη.
   *[other] Τα αποτελέσματα είναι πάρα πολλά, οπότε δεν εμφανίζονται { $count } ακόμη.
}
viewer-notebook-more-lines = { $count ->
    [one] Το κείμενο είναι πολύ μεγάλο, οπότε δεν εμφανίζεται { $count } ακόμη γραμμή.
   *[other] Το κείμενο είναι πολύ μεγάλο, οπότε δεν εμφανίζονται { $count } ακόμη γραμμές.
}
viewer-notebook-html-cell = Αυτό το κελί είναι HTML, οπότε δεν μπορεί να εμφανιστεί εδώ.
viewer-notebook-html-cell-pictures = Αυτό το κελί είναι HTML, οπότε εδώ εμφανίζονται μόνο οι εικόνες του.
viewer-notebook-html-attachment = Αυτό το συνημμένο είναι HTML, οπότε δεν μπορεί να εμφανιστεί εδώ.
viewer-notebook-html-attachment-pictures = Αυτό το συνημμένο είναι HTML, οπότε εδώ εμφανίζονται μόνο οι εικόνες του.
viewer-notebook-html-result = Αυτό το αποτέλεσμα είναι HTML, οπότε δεν μπορεί να εμφανιστεί εδώ.
viewer-notebook-html-result-pictures = Αυτό το αποτέλεσμα είναι HTML, οπότε εδώ εμφανίζονται μόνο οι εικόνες του.
viewer-notebook-attachment-not-shown = Αυτό το συνημμένο ({ $type }) δεν μπορεί να εμφανιστεί εδώ.
viewer-notebook-result-not-shown = Αυτό το αποτέλεσμα ({ $type }) δεν μπορεί να εμφανιστεί εδώ.
viewer-notebook-picture-too-large = Η εικόνα είναι πολύ μεγάλη για να εμφανιστεί.
viewer-notebook-picture-not-read = Δεν ήταν δυνατή η εμφάνιση της εικόνας.
viewer-frames-play = Αναπαραγωγή
viewer-frames-stop = Διακοπή
viewer-frame-previous = Προηγούμενο καρέ
viewer-frame-next = Επόμενο καρέ

viewer-play = Αναπαραγωγή
viewer-pause = Παύση
viewer-sound-not-played = Δεν είναι δυνατή η αναπαραγωγή του ήχου. { $why }
viewer-sound-broken = Δεν είναι δυνατή η αναπαραγωγή αυτού του ήχου. Το αρχείο είναι κατεστραμμένο ή η μορφή του δεν υποστηρίζεται.
viewer-sound-timed-out = Η ανάγνωση του ήχου δεν ολοκληρώθηκε σε 30 δευτερόλεπτα και διακόπηκε.
viewer-sound-reader-stopped = Η διεργασία που διαβάζει τον ήχο σταμάτησε στη μέση.
viewer-sound-no-device = Δεν βρέθηκε συσκευή εξόδου ήχου.
viewer-sound-device-busy = Μια άλλη εφαρμογή χρησιμοποιεί τη συσκευή εξόδου ήχου.
viewer-sound-device-failed = Δεν ήταν δυνατή η χρήση της συσκευής εξόδου ήχου ({ $error }).
viewer-sound-no-library = Αυτή η συσκευή δεν έχει τη βιβλιοθήκη για αναπαραγωγή ήχου (libasound.so.2).
viewer-archive-facts = Αρχεία: { $count } · { $size } μετά την αποσυμπίεση
viewer-archive-cut = Τα αρχεία είναι πάρα πολλά, οπότε εμφανίζονται μόνο οι γραμμές 1–{ $count }.
viewer-archive-empty = Δεν υπάρχουν αρχεία σε αυτό το συμπιεσμένο αρχείο.
viewer-archive-password = Δεν είναι δυνατό το άνοιγμα, επειδή προστατεύεται με κωδικό πρόσβασης.
viewer-archive-unsupported = Δεν είναι δυνατό το άνοιγμα, επειδή η μέθοδος συμπίεσης δεν υποστηρίζεται.
viewer-archive-too-much-memory = Δεν είναι δυνατό το άνοιγμα, επειδή θα χρειαζόταν υπερβολικά πολλή μνήμη.
viewer-archive-split = Δεν είναι δυνατό το άνοιγμα, επειδή είναι ένα μόνο τμήμα διαιρεμένου συμπιεσμένου αρχείου.
viewer-archive-broken = Δεν ήταν δυνατό το άνοιγμα του αρχείου. Δεν διαβάζεται ως συμπιεσμένο αρχείο και ίσως είναι κατεστραμμένο.
viewer-archive-broken-file = Δεν ήταν δυνατή η εξαγωγή από το συμπιεσμένο αρχείο. Ίσως είναι κατεστραμμένο.
viewer-archive-no-file = Δεν είναι δυνατό το άνοιγμα, επειδή είναι σύνδεσμος ή κάτι άλλο χωρίς δικό του περιεχόμενο.
viewer-mail-facts = Συνημμένα: { $count }
viewer-mail-no-subject = (Χωρίς θέμα)
viewer-mail-from = Από
viewer-mail-to = Προς
viewer-mail-cc = Cc
viewer-mail-date = Ημερομηνία
viewer-mail-unnamed = Συνημμένο { $number }{ $extension }
viewer-mail-no-body = Δεν υπάρχει κείμενο σε αυτό το email.
viewer-mail-only-rtf = Δεν είναι δυνατή η εμφάνιση του κειμένου, επειδή η μορφή του (RTF) δεν υποστηρίζεται.
viewer-mail-sealed = Δεν είναι δυνατή η εμφάνιση του κειμένου, επειδή είναι κρυπτογραφημένο ή ψηφιακά υπογεγραμμένο (S/MIME ή PGP).
viewer-mail-cut = Το κείμενο είναι μεγάλο, οπότε εμφανίζεται μόνο το πρώτο 1 MB.
viewer-mail-broken = Δεν ήταν δυνατό το άνοιγμα του αρχείου. Δεν διαβάζεται ως email και ίσως είναι κατεστραμμένο.
viewer-mail-broken-file = Δεν ήταν δυνατή η εξαγωγή του αρχείου από το email. Ίσως είναι κατεστραμμένο.
viewer-mail-no-contents = Το περιεχόμενο αυτού του αρχείου δεν υπάρχει στο email.
viewer-mail-embedded = Δεν είναι δυνατή η εξαγωγή, επειδή είναι εικόνα ή πίνακας ενσωματωμένος στο κείμενο.
viewer-image-broken = Δεν ήταν δυνατή η εμφάνιση της εικόνας. Ίσως είναι κατεστραμμένη.
viewer-image-too-large = Η εικόνα είναι πολύ μεγάλη, οπότε δεν εμφανίζεται.
viewer-inner-save-timed-out = Η αποθήκευση δεν ολοκληρώθηκε σε 10 λεπτά και διακόπηκε.
viewer-inner-save-stopped = Η διεργασία που εξάγει το αρχείο σταμάτησε στη μέση.
viewer-video-press = { $name } (πατήστε για αναπαραγωγή)
viewer-full-screen = Πλήρης οθόνη
viewer-full-screen-leave = Έξοδος από πλήρη οθόνη
viewer-video-broken = Δεν είναι δυνατή η αναπαραγωγή αυτού του βίντεο. Το αρχείο είναι κατεστραμμένο ή η μορφή του δεν υποστηρίζεται.
viewer-video-no-picture = Αυτό το αρχείο δεν περιέχει βίντεο.
viewer-video-codec = Δεν είναι δυνατή η αναπαραγωγή αυτού του βίντεο. Το βίντεο { $what } δεν υποστηρίζεται.
viewer-video-codec-in-webm = Δεν είναι δυνατή η αναπαραγωγή αυτού του βίντεο. Το βίντεο { $what } σε αρχείο webm δεν υποστηρίζεται.
viewer-video-h264-not-here = Δεν είναι δυνατή η αναπαραγωγή αυτού του βίντεο. Σε αυτό το λειτουργικό σύστημα δεν είναι δυνατή η αναπαραγωγή βίντεο H.264. Ίσως ανοίγει με άλλη εφαρμογή.
viewer-video-h264-no-media-foundation = Δεν είναι δυνατή η αναπαραγωγή αυτού του βίντεο. Αυτά τα Windows δεν έχουν τη λειτουργία που αναπαράγει βίντεο H.264 (Media Foundation).
viewer-video-h264-refused = Δεν είναι δυνατή η αναπαραγωγή αυτού του βίντεο. Το macOS δεν μπορεί να αναπαραγάγει το βίντεο H.264 του αρχείου ({ $what }).
viewer-video-timed-out = Η ανάγνωση του βίντεο δεν ολοκληρώθηκε σε 30 δευτερόλεπτα και διακόπηκε.
viewer-video-reader-stopped = Η διεργασία που διαβάζει το βίντεο σταμάτησε στη μέση.
viewer-video-silent = Δεν είναι δυνατή η αναπαραγωγή του ήχου. { $why }
viewer-video-sound-codec = Δεν υπάρχει ήχος. Ο ήχος { $what } δεν υποστηρίζεται.
viewer-video-sound-unknown = Δεν υπάρχει ήχος. Ο ήχος αυτής της μορφής δεν υποστηρίζεται.
viewer-video-sound-aac = Δεν υπάρχει ήχος. Αυτό το είδος ήχου AAC δεν υποστηρίζεται.
viewer-video-sound-aac-channels = Δεν υπάρχει ήχος. Ο ήχος AAC με 3 ή περισσότερα κανάλια δεν υποστηρίζεται.
viewer-video-sound-not-aac = Δεν υπάρχει ήχος. Υποστηρίζεται μόνο ήχος AAC.
viewer-video-sound-opus = Δεν υπάρχει ήχος. Αυτός ο ήχος Opus δεν υποστηρίζεται.
viewer-video-sound-opus-channels = Δεν υπάρχει ήχος. Ο ήχος Opus με 3 ή περισσότερα κανάλια δεν υποστηρίζεται.
viewer-video-sound-vorbis = Δεν υπάρχει ήχος. Αυτός ο ήχος Vorbis δεν υποστηρίζεται.
viewer-video-sound-in-webm = Δεν υπάρχει ήχος. Υποστηρίζεται μόνο ήχος Opus και Vorbis.
viewer-part-whole = Ο διακομιστής Gasho δεν επέτρεψε την ανάγνωση του αρχείου από ενδιάμεσο σημείο
viewer-part-changed = Το αρχείο άλλαξε κατά την ανάγνωση
viewer-pdf-broken = Δεν ήταν δυνατό το άνοιγμα του αρχείου. Δεν διαβάζεται ως PDF και ίσως είναι κατεστραμμένο.
viewer-pdf-locked = Δεν είναι δυνατό το άνοιγμα, επειδή προστατεύεται με κωδικό πρόσβασης.
viewer-pdf-unknown-lock = Δεν είναι δυνατό το άνοιγμα αυτού του PDF, επειδή ο τρόπος κρυπτογράφησής του δεν υποστηρίζεται.
viewer-page-not-shown = Δεν είναι δυνατή η εμφάνιση αυτής της σελίδας. { $why }
viewer-page-not-shown-zoomed = Δεν είναι δυνατή η εμφάνιση αυτής της σελίδας σε αυτό το ζουμ. { $why }
viewer-page-timed-out = Η σχεδίαση δεν ολοκληρώθηκε σε 30 δευτερόλεπτα και διακόπηκε.
viewer-page-stopped = Η διεργασία που σχεδιάζει τη σελίδα σταμάτησε στη μέση.
viewer-page-drawing = Σχεδίαση σελίδας…
viewer-page-not-shown-short = Δεν σχεδιάζεται
viewer-page-drawing-short = Σχεδίαση…
viewer-word-broken = Δεν ήταν δυνατό το άνοιγμα του αρχείου. Δεν διαβάζεται ως αρχείο Word και ίσως είναι κατεστραμμένο ή σε άλλη μορφή.
viewer-word-no-text = Δεν ήταν δυνατό το άνοιγμα του αρχείου. Δεν διαβάζεται κανένα κείμενο. Ίσως είναι κατεστραμμένο ή περιέχει μόνο εικόνες.
viewer-word-95 = Δεν ήταν δυνατό το άνοιγμα του αρχείου. Δεν διαβάζεται το κείμενο αρχείων που έγιναν στο Word 95 στα ιαπωνικά και σε ορισμένες άλλες γλώσσες.
viewer-word-doc-note = Το αρχείο έχει παλιά μορφή του Word, οπότε εμφανίζονται μόνο το κείμενο και οι πίνακες. Το πρωτότυπο έχει άλλη εμφάνιση.
viewer-powerpoint-broken = Δεν ήταν δυνατό το άνοιγμα του αρχείου. Δεν διαβάζεται ως αρχείο PowerPoint και ίσως είναι κατεστραμμένο ή σε άλλη μορφή.
viewer-powerpoint-empty = Το αρχείο δεν έχει διαφάνειες.
viewer-powerpoint-ppt-note = Το αρχείο έχει παλιά μορφή του PowerPoint, οπότε εμφανίζεται μόνο το κείμενο των διαφανειών. Το πρωτότυπο έχει άλλη εμφάνιση.
viewer-chart-not-shown = Δεν είναι δυνατή η εμφάνιση του γραφήματος.
viewer-chart-title = Τίτλος γραφήματος
viewer-chart-axis-title = Τίτλος άξονα
viewer-chart-series = Σειρά { $number }
viewer-chart-hundreds = Εκατοντάδες
viewer-chart-thousands = Χιλιάδες
viewer-chart-ten-thousands = Δεκάδες χιλιάδες
viewer-chart-hundred-thousands = Εκατοντάδες χιλιάδες
viewer-chart-millions = Εκατομμύρια
viewer-chart-ten-millions = Δεκάδες εκατομμύρια
viewer-chart-hundred-millions = Εκατοντάδες εκατομμύρια
viewer-chart-billions = Δισεκατομμύρια
viewer-chart-trillions = Τρισεκατομμύρια
viewer-zoom = Ζουμ
viewer-zoom-in = Μεγέθυνση
viewer-zoom-out = Σμίκρυνση
viewer-zoom-width = Στο πλάτος
viewer-zoom-width-tip = Προσαρμογή του πλάτους των σελίδων στο πλαίσιο
viewer-zoom-whole = Ολόκληρη διαφάνεια
viewer-zoom-whole-tip = Προσαρμογή ολόκληρης της διαφάνειας στο πλαίσιο
viewer-slide-previous = Προηγούμενη διαφάνεια
viewer-slide-next = Επόμενη διαφάνεια
viewer-excel-locked = Δεν είναι δυνατό το άνοιγμα, επειδή το αρχείο προστατεύεται, π.χ. με κωδικό πρόσβασης.
viewer-excel-broken = Δεν ήταν δυνατό το άνοιγμα του αρχείου. Είναι κατεστραμμένο ή δεν είναι αρχείο Excel.
viewer-excel-too-wide = Δεν είναι δυνατή η εμφάνιση, επειδή τα κελιά καλύπτουν πολύ μεγάλη περιοχή. Πατήστε «Άνοιγμα σε άλλη εφαρμογή» για να το ανοίξετε στο Excel ή σε παρόμοια εφαρμογή.
viewer-sheet-empty = Αυτό το φύλλο δεν έχει κελιά για εμφάνιση.
viewer-sheet-not-read = Δεν ήταν δυνατή η ανάγνωση αυτού του φύλλου. Πατήστε «Άνοιγμα σε άλλη εφαρμογή» για να το δείτε.
viewer-sheet-timed-out = Η ανάγνωση αυτού του φύλλου δεν ολοκληρώθηκε σε 30 δευτερόλεπτα και διακόπηκε. Πατήστε «Άνοιγμα σε άλλη εφαρμογή» για να το δείτε.
viewer-table-cut = Ο πίνακας είναι μεγάλος, οπότε εμφανίζονται μόνο οι γραμμές 1–{ $count }.
viewer-table-cut-in-row = Ο πίνακας είναι μεγάλος, οπότε εμφανίζονται μόνο οι γραμμές 1–{ $count }, η τελευταία εν μέρει.
viewer-table-cell = Γραμμή { $row } · { $column }

viewer-database-not-sqlite = Δεν ήταν δυνατό το άνοιγμα του αρχείου. Είναι κρυπτογραφημένο ή δεν είναι βάση δεδομένων SQLite.
viewer-database-broken = Δεν ήταν δυνατό το άνοιγμα του αρχείου. Είναι κατεστραμμένο και δεν μπορεί να διαβαστεί.
viewer-database-no-tables = Αυτή η βάση δεδομένων δεν έχει πίνακες.
viewer-database-table-unread = Δεν ήταν δυνατή η ανάγνωση των γραμμών αυτού του πίνακα.
viewer-database-wal = Αυτή η βάση δεδομένων είναι σε λειτουργία WAL. Οι γραμμές που μόλις γράφτηκαν ίσως να μην εμφανίζονται ακόμη.
viewer-database-rows = { $count ->
    [one] { $count } γραμμή
   *[other] { $count } γραμμές
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ γραμμή
   *[other] { $count }+ γραμμές
}
viewer-database-rows-cut = Ορισμένες γραμμές δεν εμφανίζονται, επειδή έχουν μεγάλες τιμές.
viewer-database-rows-unread = Δεν ήταν δυνατή η ανάγνωση ορισμένων γραμμών.
viewer-database-cell-unread = Δεν διαβάζεται
viewer-database-cell-text = Κείμενο, { $size }
viewer-database-cell-binary = Δυαδικά, { $size }
