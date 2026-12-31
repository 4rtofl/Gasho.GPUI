# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Ouvrir dans la visionneuse
viewer-close = Fermer (Esc)
viewer-open-elsewhere = Ouvrir dans une autre application
viewer-open-elsewhere-tip = L’enregistrer sur cet appareil en lecture seule et l’ouvrir dans l’application par défaut du système
viewer-opening = Ouverture…
viewer-opened = Le fichier a été transmis à une autre application. S’il ne s’ouvre pas, ouvrez vous-même le fichier enregistré : { $file }
viewer-not-opened = Impossible d’ouvrir le fichier dans une autre application : { $error }
viewer-folder-not-made = Impossible de créer un dossier pour l’enregistrer : { $error }
viewer-save = Enregistrer
viewer-save-tip = Enregistrer sur cet appareil
viewer-save-tip-busy = Un autre fichier est en cours d’enregistrement. Vous pourrez enregistrer celui-ci ensuite.
viewer-saving = Enregistrement…
viewer-kind = Fichier { $extension }
viewer-kind-unknown = Fichier
viewer-loading = Chargement…
viewer-empty = Ce fichier est vide.
viewer-offline = Le serveur d’exécution est hors ligne : impossible de lire le fichier. Rouvrez-le une fois le serveur connecté.
viewer-too-large = Ce fichier dépasse 50 Mo : son contenu n’est pas affiché. Cliquez sur « Enregistrer » pour l’enregistrer sur cet appareil.
viewer-text-too-large = Ce fichier est trop volumineux : son contenu n’est pas affiché. La limite est de 1 Mo pour le texte.
viewer-not-shown = Impossible d’afficher le contenu des fichiers de ce format.
viewer-not-shown-large = Impossible d’afficher le contenu des fichiers de ce format. (La limite est de 1 Mo pour les fichiers texte.)
viewer-not-text = Impossible d’afficher le contenu, car il n’est pas lisible comme du texte UTF-8. Le fichier a un autre encodage, ou ce n’est pas du texte.
viewer-reader-stopped = Impossible d’ouvrir le fichier. Le processus qui lit le contenu s’est arrêté en cours de route.
viewer-timed-out = Impossible d’ouvrir le fichier. Le contenu n’était toujours pas lu au bout de 30 secondes : la lecture a été arrêtée.
viewer-given-up = La lecture du fichier a été arrêtée.

## A 3D model

viewer-model-broken = Impossible d’ouvrir le fichier, car il est endommagé.
viewer-model-empty = Impossible à afficher, car le fichier ne contient aucune surface 3D.
viewer-model-too-fine = Impossible à afficher, car le modèle est trop détaillé.
viewer-model-too-complex = Impossible à afficher, car le modèle est trop complexe.
viewer-model-version = Impossible d’afficher les fichiers glTF { $version }. Seule la version 2 est prise en charge.
viewer-model-needs = Impossible à afficher, car le fichier utilise { $name }, qui n’est pas pris en charge.
viewer-model-elsewhere = Impossible à afficher, car une partie du contenu se trouve dans un autre fichier.
viewer-model-size = Profondeur { $depth } × largeur { $width } × hauteur { $height }
viewer-model-size-meters = Profondeur { $depth } × largeur { $width } × hauteur { $height } m
viewer-model-size-tip = Le fichier n’indique ni l’unité des longueurs ni le sens du haut. La plupart des logiciels d’impression 3D les lisent en mm. Le modèle est affiché avec l’axe { $up } vers le haut.
viewer-model-size-meters-tip = Les longueurs sont lues en mètres, comme le prévoit glTF. Certains logiciels les exportent en mm sans les convertir.
viewer-model-triangles = Triangles : { $count }
viewer-model-pictures-missing = Les textures illisibles sont remplacées par des couleurs unies.
viewer-model-front = Face
viewer-model-front-tip = Voir de face, avec le modèle entier dans la vue
viewer-model-top = Dessus
viewer-model-top-tip = Voir de dessus, avec le modèle entier dans la vue
viewer-model-side = Côté
viewer-model-side-tip = Voir de la droite, avec le modèle entier dans la vue
viewer-model-flat-tip = Le modèle est plat : il est invisible de ce côté

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Nom non indiqué
viewer-font-weight = Graisse
viewer-font-weights = { $min }–{ $max } (affichée en { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Conception
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Licence
viewer-font-not-said = Non indiqué
viewer-font-field = Saisir un texte d’exemple
viewer-font-absent = Absents de cette police : { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = lettres latines
viewer-font-digits = chiffres
viewer-font-hiragana = hiragana
viewer-font-kanji = kanji
viewer-font-missing = □ indique un caractère absent de cette police.
viewer-font-colored = Les caractères dessinés en couleur ou sous forme d’images ne peuvent pas être affichés correctement.
viewer-font-broken = Impossible d’ouvrir le fichier. Il est endommagé ou n’est pas un fichier de police.
viewer-font-only-images = Impossible d’afficher les polices dont les caractères sont des images.
viewer-font-too-detailed = Impossible d’afficher cette police, car ses caractères sont trop détaillés.
viewer-font-text-too-long = Impossible d’afficher un texte aussi long, car les caractères de la police sont détaillés. Essayez un texte plus court.

viewer-book-broken = Impossible d’ouvrir le fichier. Il est endommagé ou n’est pas un fichier EPUB.
viewer-book-drm = Impossible d’ouvrir ce livre numérique, car il est protégé par des DRM, qui empêchent la copie.
viewer-book-no-chapter = Impossible d’afficher le texte, car le fichier de ce chapitre est illisible.
viewer-book-empty-chapter = Ce chapitre n’a aucun texte à afficher.
viewer-book-broken-chapter = Le fichier de ce chapitre est endommagé : seule la partie lisible est affichée.
viewer-book-long-chapter = Ce chapitre est long : seule la première partie est affichée.
viewer-book-many-pictures = Certaines images ne sont pas affichées, car ce chapitre en contient beaucoup ou elles sont trop longues à dessiner.
viewer-book-no-picture = Image impossible à afficher
viewer-book-no-picture-named = Image impossible à afficher : { $name }
viewer-book-chapter = Chapitre { $number }
viewer-book-contents = Sommaire
viewer-book-text = Texte
viewer-book-previous = Chapitre précédent
viewer-book-next = Chapitre suivant
viewer-book-smaller = Réduire le texte
viewer-book-larger = Agrandir le texte

viewer-json-search = Rechercher dans les noms et les valeurs
viewer-json-not-found = Introuvable
viewer-json-previous = Précédent
viewer-json-next = Suivant
viewer-json-copy-path = Copier le chemin
viewer-json-copy-value = Copier la valeur
viewer-json-copied = Copié
viewer-json-line-broken = Lecture en JSON impossible
viewer-json-broken = La syntaxe JSON est incorrecte à la ligne { $line }. Le fichier est affiché en texte.
viewer-json-broken-large = La syntaxe JSON est incorrecte à la ligne { $line }. Seuls les fichiers de 1 Mo au plus peuvent être affichés en texte.
viewer-json-too-many = Ce fichier compte plus de 600 000 éléments, son contenu n’est donc pas affiché.
viewer-json-too-large = Ce fichier est trop volumineux, son contenu n’est donc pas affiché. Un JSON peut peser jusqu’à 10 Mo.
viewer-notebook-not-one = Ce fichier n’est pas un Jupyter Notebook valide. Le fichier est affiché en texte.
viewer-notebook-not-one-large = Ce fichier n’est pas un Jupyter Notebook valide. Seuls les fichiers de 1 Mo au plus peuvent être affichés en texte.
viewer-notebook-old = Ce Jupyter Notebook est dans un ancien format (nbformat 3 ou antérieur), il ne peut donc pas être affiché en cellules. Le fichier est affiché en texte.
viewer-notebook-old-large = Ce Jupyter Notebook est dans un ancien format (nbformat 3 ou antérieur), il ne peut donc pas être affiché en cellules. Seuls les fichiers de 1 Mo au plus peuvent être affichés en texte.
viewer-notebook-empty = Ce notebook n’a aucune cellule.
viewer-notebook-more-cells = { $count ->
    [one] Ce notebook est volumineux : { $count } autre cellule n’est pas affichée.
   *[other] Ce notebook est volumineux : { $count } autres cellules ne sont pas affichées.
}
viewer-notebook-large-cell = Cette cellule est trop volumineuse, elle n’est donc pas affichée.
viewer-notebook-more-results = { $count ->
    [one] Il y a trop de résultats : { $count } autre n’est pas affiché.
   *[other] Il y a trop de résultats : { $count } autres ne sont pas affichés.
}
viewer-notebook-more-lines = { $count ->
    [one] Le texte est trop long : { $count } autre ligne n’est pas affichée.
   *[other] Le texte est trop long : { $count } autres lignes ne sont pas affichées.
}
viewer-notebook-html-cell = Cette cellule est en HTML : impossible de l’afficher ici.
viewer-notebook-html-cell-pictures = Cette cellule est en HTML : seules ses images sont affichées ici.
viewer-notebook-html-attachment = Cette pièce jointe est en HTML : impossible de l’afficher ici.
viewer-notebook-html-attachment-pictures = Cette pièce jointe est en HTML : seules ses images sont affichées ici.
viewer-notebook-html-result = Ce résultat est en HTML : impossible de l’afficher ici.
viewer-notebook-html-result-pictures = Ce résultat est en HTML : seules ses images sont affichées ici.
viewer-notebook-attachment-not-shown = Cette pièce jointe ({ $type }) ne peut pas s’afficher ici.
viewer-notebook-result-not-shown = Ce résultat ({ $type }) ne peut pas s’afficher ici.
viewer-notebook-picture-too-large = Cette image est trop grande pour être affichée.
viewer-notebook-picture-not-read = Impossible d’afficher l’image.
viewer-frames-play = Lire
viewer-frames-stop = Arrêter
viewer-frame-previous = Image précédente
viewer-frame-next = Image suivante

viewer-play = Lire
viewer-pause = Mettre en pause
viewer-sound-not-played = Impossible de lire le son. { $why }
viewer-sound-broken = Impossible de lire ce son. Le fichier est endommagé ou son format n’est pas pris en charge.
viewer-sound-timed-out = Le son n’était toujours pas lu au bout de 30 secondes : la lecture a été arrêtée.
viewer-sound-reader-stopped = Le processus qui lit le son s’est arrêté en cours de route.
viewer-sound-no-device = Aucun périphérique de sortie audio n’a été trouvé.
viewer-sound-device-busy = Une autre application utilise le périphérique de sortie audio.
viewer-sound-device-failed = Impossible d’utiliser le périphérique de sortie audio ({ $error }).
viewer-sound-no-library = La bibliothèque pour lire le son (libasound.so.2) manque sur cet appareil.
viewer-archive-facts = Fichiers : { $count } · { $size } après extraction
viewer-archive-cut = Il y a trop de fichiers : seules les lignes 1–{ $count } sont affichées.
viewer-archive-empty = Cette archive ne contient aucun fichier.
viewer-archive-password = Impossible à ouvrir, car le fichier est protégé par un mot de passe.
viewer-archive-unsupported = Impossible à ouvrir, car la méthode de compression n’est pas prise en charge.
viewer-archive-too-much-memory = Impossible à ouvrir, car il faudrait trop de mémoire.
viewer-archive-split = Impossible à ouvrir, car ce n’est qu’une partie d’une archive fractionnée.
viewer-archive-broken = Impossible d’ouvrir le fichier. Il n’est pas lisible comme une archive et est peut-être endommagé.
viewer-archive-broken-file = Impossible d’extraire le fichier de l’archive. Elle est peut-être endommagée.
viewer-archive-no-file = Impossible à ouvrir, car c’est un lien ou un autre élément sans contenu propre.
viewer-mail-facts = Pièces jointes : { $count }
viewer-mail-no-subject = (Sans objet)
viewer-mail-from = De
viewer-mail-to = À
viewer-mail-cc = Cc
viewer-mail-date = Date
viewer-mail-unnamed = Pièce jointe { $number }{ $extension }
viewer-mail-no-body = Cet e-mail ne contient pas de texte.
viewer-mail-only-rtf = Impossible d’afficher le texte, car son format (RTF) n’est pas pris en charge.
viewer-mail-sealed = Impossible d’afficher le texte, car il est chiffré ou signé numériquement (S/MIME ou PGP).
viewer-mail-cut = Le texte est long : seul le premier 1 Mo est affiché.
viewer-mail-broken = Impossible d’ouvrir le fichier. Il n’est pas lisible comme un e-mail et est peut-être endommagé.
viewer-mail-broken-file = Impossible d’extraire le fichier de l’e-mail. Il est peut-être endommagé.
viewer-mail-no-contents = Le contenu de ce fichier n’est pas dans l’e-mail.
viewer-mail-embedded = Impossible à extraire, car c’est une figure ou un tableau intégré au texte.
viewer-image-broken = Impossible d’afficher l’image. Elle est peut-être endommagée.
viewer-image-too-large = L’image est trop grande : elle n’est pas affichée.
viewer-inner-save-timed-out = L’enregistrement n’était toujours pas terminé au bout de 10 minutes : il a été arrêté.
viewer-inner-save-stopped = Le processus qui extrait le fichier s’est arrêté en cours de route.
viewer-video-press = { $name } (appuyez pour lire)
viewer-full-screen = Plein écran
viewer-full-screen-leave = Quitter le plein écran
viewer-video-broken = Impossible de lire cette vidéo. Le fichier est endommagé ou son format n’est pas pris en charge.
viewer-video-no-picture = Ce fichier ne contient pas de vidéo.
viewer-video-codec = Impossible de lire cette vidéo. La vidéo { $what } n’est pas prise en charge.
viewer-video-codec-in-webm = Impossible de lire cette vidéo. La vidéo { $what } dans un fichier webm n’est pas prise en charge.
viewer-video-h264-not-here = Impossible de lire cette vidéo. Ce système ne peut pas lire la vidéo H.264. Une autre application pourra peut-être l’ouvrir.
viewer-video-h264-no-media-foundation = Impossible de lire cette vidéo. La fonction qui lit la vidéo H.264 (Media Foundation) est absente de ce Windows.
viewer-video-h264-refused = Impossible de lire cette vidéo. macOS ne peut pas lire sa vidéo H.264 ({ $what }).
viewer-video-timed-out = La vidéo n’était toujours pas lue au bout de 30 secondes : la lecture a été arrêtée.
viewer-video-reader-stopped = Le processus qui lit la vidéo s’est arrêté en cours de route.
viewer-video-silent = Impossible de lire le son. { $why }
viewer-video-sound-codec = Pas de son. L’audio { $what } n’est pas pris en charge.
viewer-video-sound-unknown = Pas de son. L’audio dans ce format n’est pas pris en charge.
viewer-video-sound-aac = Pas de son. Ce type d’audio AAC n’est pas pris en charge.
viewer-video-sound-aac-channels = Pas de son. L’audio AAC à 3 canaux ou plus n’est pas pris en charge.
viewer-video-sound-not-aac = Pas de son. Seul l’audio AAC est pris en charge.
viewer-video-sound-opus = Pas de son. Cet audio Opus n’est pas pris en charge.
viewer-video-sound-opus-channels = Pas de son. L’audio Opus à 3 canaux ou plus n’est pas pris en charge.
viewer-video-sound-vorbis = Pas de son. Cet audio Vorbis n’est pas pris en charge.
viewer-video-sound-in-webm = Pas de son. Seul l’audio Opus ou Vorbis est pris en charge.
viewer-part-whole = Le serveur Gasho n’a pas permis de lire le fichier à partir du milieu
viewer-part-changed = Le fichier a changé pendant la lecture
viewer-pdf-broken = Impossible d’ouvrir le fichier. Il n’est pas lisible comme un PDF et est peut-être endommagé.
viewer-pdf-locked = Impossible à ouvrir, car le fichier est protégé par un mot de passe.
viewer-pdf-unknown-lock = Impossible d’ouvrir ce PDF, car son chiffrement n’est pas pris en charge.
viewer-page-not-shown = Impossible d’afficher cette page. { $why }
viewer-page-not-shown-zoomed = Impossible d’afficher cette page à ce niveau de zoom. { $why }
viewer-page-timed-out = Le dessin n’était toujours pas terminé au bout de 30 secondes : il a été arrêté.
viewer-page-stopped = Le processus qui dessine la page s’est arrêté en cours de route.
viewer-page-drawing = Dessin de la page…
viewer-page-not-shown-short = Non affichable
viewer-page-drawing-short = Dessin…
viewer-word-broken = Impossible d’ouvrir le fichier. Il n’est pas lisible comme un fichier Word et est peut-être endommagé ou dans un autre format.
viewer-word-no-text = Impossible d’ouvrir le fichier. Aucun texte n’y est lisible. Il est peut-être endommagé ou ne contient que des images.
viewer-word-95 = Impossible d’ouvrir le fichier. Le texte des fichiers créés avec Word 95 en japonais et dans certaines autres langues n’est pas lisible.
viewer-word-doc-note = Ce fichier est dans un ancien format Word : seuls le texte et les tableaux sont affichés. L’original a un autre aspect.
viewer-powerpoint-broken = Impossible d’ouvrir le fichier. Il n’est pas lisible comme un fichier PowerPoint et est peut-être endommagé ou dans un autre format.
viewer-powerpoint-empty = Ce fichier ne contient aucune diapositive.
viewer-powerpoint-ppt-note = Ce fichier est dans un ancien format PowerPoint : seul le texte des diapositives est affiché. L’original a un autre aspect.
viewer-chart-not-shown = Impossible d’afficher ce graphique.
viewer-chart-title = Titre du graphique
viewer-chart-axis-title = Titre de l’axe
viewer-chart-series = Série { $number }
viewer-chart-hundreds = Centaines
viewer-chart-thousands = Milliers
viewer-chart-ten-thousands = Dizaines de milliers
viewer-chart-hundred-thousands = Centaines de milliers
viewer-chart-millions = Millions
viewer-chart-ten-millions = Dizaines de millions
viewer-chart-hundred-millions = Centaines de millions
viewer-chart-billions = Milliards
viewer-chart-trillions = Billions
viewer-zoom = Zoom
viewer-zoom-in = Zoom avant
viewer-zoom-out = Zoom arrière
viewer-zoom-width = Ajuster à la largeur
viewer-zoom-width-tip = Ajuster la largeur des pages à celle du cadre
viewer-zoom-whole = Ajuster la diapositive
viewer-zoom-whole-tip = Ajuster toute la diapositive au cadre
viewer-slide-previous = Diapositive précédente
viewer-slide-next = Diapositive suivante
viewer-excel-locked = Impossible à ouvrir, car le fichier est protégé, par exemple par un mot de passe.
viewer-excel-broken = Impossible d’ouvrir le fichier. Il est endommagé ou n’est pas un fichier Excel.
viewer-excel-too-wide = Impossible à afficher, car les cellules couvrent une plage trop grande. Cliquez sur « Ouvrir dans une autre application » pour l’ouvrir dans Excel ou une application similaire.
viewer-sheet-empty = Cette feuille n’a aucune cellule à afficher.
viewer-sheet-not-read = Impossible de lire cette feuille. Cliquez sur « Ouvrir dans une autre application » pour la voir.
viewer-sheet-timed-out = Cette feuille n’était toujours pas lue au bout de 30 secondes : la lecture a été arrêtée. Cliquez sur « Ouvrir dans une autre application » pour la voir.
viewer-table-cut = Le tableau est grand : seules les lignes 1–{ $count } sont affichées.
viewer-table-cut-in-row = Le tableau est grand : seules les lignes 1–{ $count } sont affichées, la dernière en partie.
viewer-table-cell = Ligne { $row } · { $column }

viewer-database-not-sqlite = Impossible d’ouvrir le fichier. Il est chiffré, ou ce n’est pas une base de données SQLite.
viewer-database-broken = Impossible d’ouvrir le fichier. Il est endommagé et ne peut pas être lu.
viewer-database-no-tables = Cette base de données n’a aucune table.
viewer-database-table-unread = Impossible de lire les lignes de cette table.
viewer-database-wal = Cette base de données est en mode WAL. Les lignes tout juste écrites peuvent ne pas encore apparaître.
viewer-database-rows = { $count ->
    [one] { $count } ligne
   *[other] { $count } lignes
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ ligne
   *[other] { $count }+ lignes
}
viewer-database-rows-cut = Certaines lignes ne sont pas affichées, car elles contiennent de grandes valeurs.
viewer-database-rows-unread = Impossible de lire certaines lignes.
viewer-database-cell-unread = Illisible
viewer-database-cell-text = Texte, { $size }
viewer-database-cell-binary = Binaire, { $size }
