# ePubLift bureau — français. Mêmes identifiants que en.ftl.

app-title = ePubLift

## Modes
mode-validate = Valider
mode-library = Bibliothèque
mode-repair = Réparer
mode-metadata = Métadonnées
mode-optimize = Optimiser
mode-ereader = Liseuse
mode-archive = Archive
mode-restore = Restaurer
mode-import = Créer un EPUB
nav-modes = Modes
nav-settings = Réglages
coming-soon = Arrive dans une prochaine version

## Valider
choose-folder = Choisir un dossier…
validate = Valider
stop = Arrêter
no-folder = Aucun dossier
lib-hint = { $n ->
    [one] · { $n } livre · déposez un dossier ici
   *[other] · { $n } livres · déposez un dossier ici
}
check-all = Tout vérifier
lib-start = Choisissez le dossier de vos livres
lib-start-hint = Votre bibliothèque est un dossier de livres EPUB. ePubLift s’en souvient et ne revérifie que ce qui change. Les livres restent où ils sont.
tile-ready = Prêts
tile-problems = Problèmes
tile-repair = Réparation
repair-auto = Auto
repair-manual = Manuel
repair-auto-tip = Réparer peut corriger quelque chose dans ces livres.
next-by-hand = Correction manuelle
by-hand-tip = Pas de correction automatique : une personne doit décider. La liste des constats montre ce qui ne va pas.
col-author = Auteur
col-lang = Langue
col-next = Étape suivante
col-done = Fait
done-repaired = Réparé
done-optimized = Optimisé
done-metadata = Modifié
tile-books = Livres
tile-warnings = Avertissements
tile-errors = Erreurs
progress-ready = Prêt
progress-checking = Vérification de { $done } sur { $total }
progress-done = { $total ->
    [one] Terminé · { $total } livre en { $secs } s
   *[other] Terminé · { $total } livres en { $secs } s
}
col-title = Titre
col-format = Format
col-size = Taille
status-valid = Valide
status-warnings = Avertissements
status-errors = Erreurs
status-unreadable = Illisible
status-checking = Vérification
status-not-checked = Non vérifié
sev-fatal = FATAL
sev-error = ERREUR
sev-warning = AVERT.
detail-counts = · { $errors ->
    [one] { $errors } erreur
   *[other] { $errors } erreurs
}, { $warnings ->
    [one] { $warnings } avertissement
   *[other] { $warnings } avertissements
} · { $ms } ms
detail-none = Aucun constat.
detail-empty = Sélectionnez un livre pour voir ses constats.
open-in-repair = Ouvrir dans Réparer
size-mb = { $mb } Mo
val-empty = Ouvrez un livre ou déposez-le ici
val-hint = · déposez un autre livre pour le vérifier à la place
val-start-hint = Valider vérifie un livre et ne garde rien. Pour garder des livres et voir leurs problèmes à tout moment, mettez-les dans votre bibliothèque.
val-many = { $n ->
    [one] { $n } élément déposé : Valider vérifie un livre à la fois.
   *[other] { $n } éléments déposés : Valider vérifie un livre à la fois.
}
val-next = Étape suivante : { $mode }
open-in-library = Ouvrir dans Bibliothèque
check-first = Vérifier le premier
tile-epub = EPUB
tile-missing = Métadonnées manquantes
copy-to-library = Copier dans la bibliothèque
in-library = Dans la bibliothèque
choose-library = Choisir le dossier de la bibliothèque…
copied-to-library = Copié dans la bibliothèque sous { $file }
library-note = Les livres de votre bibliothèque sont revérifiés dès qu’ils changent.

## Métadonnées
open-book = Ouvrir un livre…
prev-book = Livre précédent
next-book = Livre suivant
step-unsaved = Modifications non enregistrées : enregistrez ou annulez d'abord
meta-empty = Ouvrez un livre ou sélectionnez-en un dans Bibliothèque
meta-drop = Déposez un EPUB ici
meta-pick-validate = Choisir dans Bibliothèque
meta-start-hint = Ou, dans Bibliothèque, cliquez droit sur un livre et choisissez Ouvrir dans Métadonnées. Le livre choisi là s’ouvre en passant à Métadonnées.
meta-file = · EPUB { $version } · { $mb } Mo
no-cover = Pas de couverture
replace-cover = Remplacer la couverture…
f-title = Titre
f-subtitle = Sous-titre
subtitle-epub3 = EPUB 3 seulement
f-author = Auteur
f-translator = Traduction
f-editor = Direction
f-illustrator = Illustration
f-sort-as = Trier comme
f-language = Langue
blang-none = Non renseignée
blang-use = Utiliser « { $tag } »
f-published = Publication
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = janvier février mars avril mai juin juillet août septembre octobre novembre décembre
cal-months-day = { cal-months }
cal-weekdays = lu ma me je ve sa di
date-day = { $d } { $month } { $y }
date-month = { $month } { $y }
date-none = Non renseignée
date-year = Année seule
date-month-only = Mois seul
date-clear = Effacer
f-publisher = Éditeur
f-series = Série
f-isbn = ISBN
f-identifier = Identifiant
f-subjects = Sujets
f-description = Description
desc-rich-note = Affichée en texte brut : l’italique, le gras et les liens disparaissent si vous la modifiez
fill-gaps = Compléter depuis Open Library
fill-gaps-google = Compléter depuis Google Books
enrich-busy = Recherche de l’ISBN { $isbn }…
enrich-no-isbn = Saisissez d’abord un ISBN valide : la recherche se fait par ISBN
enrich-isbn-digit = Le dernier chiffre de l'ISBN ne correspond pas aux autres : avec ces chiffres, il devrait finir par { $digit }
enrich-off = Open Library et Google Books sont désactivés dans les Réglages
enrich-done = Complété depuis { $provider } : { $fields }. Vérifiez, puis enregistrez.
enrich-nothing = { $provider } : rien pour les champs vides
enrich-lang = certains champs ignorés : l’édition trouvée est dans une autre langue
enrich-failed = Échec de la recherche : { $reason }
missing = { $n ->
    [one] { $n } champ manquant
   *[other] { $n } champs manquants
}
revert = Annuler
save = Enregistrer

## Réglages
settings = Réglages
restore-defaults = Rétablir les valeurs par défaut
apply-at-once = Les changements s'appliquent aussitôt
sec-appearance = Apparence
s-theme = Thème
theme-system = Système
theme-light = Clair
theme-dark = Sombre
theme-rosegold = Rose
theme-gold = Or
s-text-size = Taille du texte
size-small = Petite
size-normal = Normale
size-large = Grande
s-language = Langue
lang-system = Système ({ $name })
sec-updates = Mises à jour
s-check = Vérifier
upd-launch = Au démarrage
upd-daily = Chaque jour
upd-weekly = Chaque semaine
upd-never = Jamais
upd-note = Lit la liste des versions sur github.com ; n’envoie rien sur vous ni sur vos livres. Une nouvelle version n’est installée qu’à votre demande, et seulement si sa signature est valide : Mettre à jour et redémarrer la met à la place de l’app ; si le dossier de l’app n’est pas modifiable, Télécharger l’enregistre dans Téléchargements. Selon cette version : une version de test suit Bêta, une version officielle suit Stable.
upd-store = Cette app vient du Microsoft Store, qui installe ses mises à jour. ePubLift ne les recherche pas lui-même.
s-channel = Canal
upd-ch-build = Selon cette version
upd-ch-stable = Stable
upd-ch-beta = Bêta
upd-check-now = Vérifier maintenant
upd-checking = Vérification…
upd-newest = { $version } est la version la plus récente.
upd-failed = Vérification impossible : { $reason }
upd-available = ePubLift { $version } est disponible
upd-beta = bêta
upd-notes = Nouveautés
upd-download = Télécharger
upd-install = Mettre à jour et redémarrer
upd-installing = Mise à jour…
upd-install-failed = Impossible de remplacer l’app ({ $reason }) ; enregistrée dans Téléchargements : { $file }
upd-restart = ePubLift a été mis à jour. Quittez-le et rouvrez-le.
upd-move-app = Placez ePubLift dans Applications pour le mettre à jour sur place.
upd-page = Page de la version
upd-later = Plus tard
upd-skip = Ignorer cette version
upd-close = Fermer
upd-downloading = Téléchargement…
upd-downloaded = Téléchargé : { $file }
upd-dl-failed = Téléchargement impossible : { $reason }
upd-bad-sig = La signature du téléchargement n’est pas valide ; il n’a pas été enregistré.
upd-no-file = Cette version n’a pas encore de fichier signé pour cet ordinateur ; la page de la version l’a.
upd-replace = Quittez ePubLift et remplacez-le par le nouveau.
upd-no-notes = Cette version n’a pas de notes.
sec-processing = Traitement
s-cores = Cœurs
cores-note = Le traitement par lots utilise par défaut tous les cœurs sauf deux.
sec-output = Sortie
s-save-to = Enregistrer
save-next = À côté du livre
save-folder = Dans ce dossier
s-folder = Dossier
s-file-name = Nom du fichier
name-keep = Comme le fichier
name-title-author = Titre - Auteur
name-author-title = Auteur - Titre
name-isbn = À la fin du nom
s-ascii = Noms ASCII
name-example = Exemple : { $file }
choose = Choisir…
s-target = Cible
s-image-format = Format d'image
s-quality = Qualité d'image
s-compression = Compression
comp-balanced = Équilibrée
comp-smallest = La plus petite (lente)
comp-smallest-note = Les fichiers les plus petits, pour un encodage bien plus long : environ sept fois plus pour l’AVIF, des minutes pour un livre riche en images. La qualité d’image ne change pas. Optimiser indique l’avancement, et Arrêter y met fin sans rien écrire.
s-fonts = Polices
fonts-cut = Réduire au livre
fonts-cut-note = Chaque police intégrée ne garde que les caractères que le livre utilise. Une police qui dessinerait le livre autrement, ou dont la licence l’interdit, reste telle quelle. Certaines licences de polices interdisent de les modifier.
img-keep = Laisser tels quels
opt-34-note = EPUB 3.4 est un brouillon : expérimental, toutes les liseuses ne le prennent pas encore en charge.
sec-metadata = Métadonnées
s-on-save = À l’enregistrement
msave-keep = Garder l’original
msave-over = Écraser l’original
s-open-library = Open Library
s-google-books = Google Books
look-up = Chercher les champs manquants
s-api-key = Clé API
api-key-hint = Facultative, pour plus de requêtes
sec-ocr = Reconnaissance de texte (OCR)
s-models = Modèles
models-ready = Téléchargés · { $mb } Mo
delete-models = Supprimer les modèles

## Save
save-done = Enregistré sous { $file }
save-updated = { $file } mis à jour
save-over-note = Enregistrer écrase l’original
save-over-name = Enregistrer remplace l’original, nouveau nom : { $file }
save-renamed = Renommé : { $file }
save-nothing = Rien à enregistrer : aucun champ n'a changé
save-required = { $field } ne peut pas être vide : EPUB l'exige
save-removes = Enregistrer retirera du livre : { $fields }
save-bad-isbn = Non enregistré : l'ISBN n'est pas valide
save-isbn-digit = Non enregistré : le dernier chiffre de l'ISBN ne correspond pas aux autres ; avec ces chiffres, il devrait finir par { $digit }
save-isbn-uid = Non enregistré : l'ISBN est aussi l'identifiant du livre. Choisissez un autre identifiant, enregistrez, puis effacez l'ISBN.
save-bad-series = Non enregistré : le numéro doit être un nombre (4, 2.5, 1-6) et la série a besoin d’un nom
save-bad-cover = Non enregistré : la couverture doit être un JPEG ou un PNG de 10 Mo au plus
save-worse = Non enregistré : le résultat avait plus d'erreurs que le livre
save-failed = Non enregistré : { $reason }
cover-new = Nouvelle couverture : { $file } · { $kb } Ko
folder-none = Aucun dossier choisi

## Report
all-findings = Tous les constats ({ $n })
save-report = Enregistrer le rapport…
filter-all = Tout
filter-errors = Erreurs
filter-warnings = Avertissements
report-saved = Rapport enregistré sous { $file }
more-kinds = { $n ->
    [one] + { $n } autre type
   *[other] + { $n } autres types
}

## Table
search-hint = Rechercher
search-clear = Effacer la recherche
shown = { $shown } sur { $total } affichés

## Book actions
reveal-finder = Afficher dans le Finder
reveal-folder = Afficher dans le dossier
revalidate = Valider à nouveau
move-to-trash = Placer dans la corbeille
move-to-bin = Déplacer vers la Corbeille
trashed = { $file } placé dans la corbeille
binned = { $file } déplacé vers la Corbeille
undo = Annuler
trash-failed = Non déplacé : { $reason }
put-back-failed = Non remis en place : { $reason }
open-in-metadata = Ouvrir dans Métadonnées

## Validation profile
sec-validation = Validation
s-profile = Profil
profile-none = Standard
profile-dict = Dictionnaire
profile-edupub = EDUPUB
profile-idx = Index
profile-preview = Aperçu
profile-note = Vérifie aussi les livres écrits selon une spécification d'extension EPUB. La plupart des livres demandent Standard.
profile-on = Profil : { $name }

## Next step
go-repair = Continuer dans Réparer
missing-fields = Manque : { $fields }

## Unique identifier
uid-none = Aucun
uid-new-isbn = En créer un à partir de l'ISBN
uid-new-short = Nouveau :
uid-new-random = En créer un aléatoire (à l'enregistrement)

## Library
summary-checked = { $new } nouveaux et { $changed } modifiés vérifiés
summary-moved = { $n } déplacés
summary-gone = { $n } absents
up-to-date = À jour · { $total } livres
rules-changed = Règles modifiées (epubveri { $version }) : revérifier les { $n } livres ? Environ { $secs } s
recheck-all = Revérifier
later = Plus tard

## Repair (texts shared with the web page)
rep-working = Traitement…
rep-h-nothing = Rien à corriger automatiquement
rep-h-nothing-valid = Rien à réparer
rep-nothing = Ce livre a des problèmes, mais aucun n'a de correction sûre — une personne doit trancher. Lancez Valider pour les voir.
rep-nothing-valid = Cet EPUB passe déjà la validation. ✓
rep-plan = Corrections disponibles : { $n } — sûres : { $s }, à vous de voir : { $d }.
rep-select-all = Tout sélectionner
rep-select-safe = Sûres uniquement
rep-apply = Appliquer la sélection ({ $n })
rep-tier-safe = Sûre
rep-tier-decide = À vous de voir
rep-out-applied = Corrigé
rep-out-skipped = Ignoré
rep-out-reverted = Annulé
rep-reverted-for = Annulé automatiquement : elle ajoutait un constat { $f }.
rep-none-applied = Aucune correction appliquée, le livre est inchangé.
rep-valid = Le livre réparé passe la validation.
rep-revealed = Des constats présents depuis toujours dans le livre sont apparus : { $n }. Une correction a permis au validateur d'en vérifier une partie pour la première fois.
rep-again = Trouver d'autres corrections →
tile-fatal = Fatales
rep-planning = Recherche de corrections…
rep-not-valid = Il reste des problèmes qu’une personne doit trancher : Valider les liste.
rep-start-hint = Ou, dans Bibliothèque, choisissez un livre avec des erreurs et passez à Réparer.

## Optimize
open-in-optimize = Ouvrir dans Optimiser
open-in-ereader = Ouvrir dans Liseuse
go-optimize = Continuer dans Optimiser
go-metadata = Continuer dans Métadonnées
tile-size = Taille
tile-size-after = Après
tile-change = Écart
opt-blocked-h = Pas encore optimisable
opt-blocked-repair = Ce livre a { $n } erreurs. Un livre avec des erreurs n’est pas optimisé : le convertir peut l’aggraver. Réparez-le d’abord.
opt-blocked-meta = Ce livre a { $n } erreurs et ses métadonnées essentielles sont incomplètes. Complétez d’abord les métadonnées, puis réparez-le : un livre avec des erreurs n’est pas optimisé, le convertir peut l’aggraver.
opt-copy-note = Rien n’est écrit avant l’enregistrement ; ensuite dans un nouveau fichier, l’original est conservé.
opt-over-note = Rien n’est écrit avant l’enregistrement ; ensuite par-dessus l’original.
opt-warnings = Il a { $n } avertissements ; ils n’empêchent pas l’optimisation.
opt-missing = Métadonnées manquantes : { $fields }. Optimiser ne peut pas les ajouter ; Métadonnées le peut.
opt-settings = Modifier dans Réglages
opt-checking = Vérification du livre…
opt-working = Optimisation…
opt-images = { $n } images sur { $total } converties
opt-stop = Arrêter
opt-stopped = Arrêté. Rien n’a été écrit.
opt-images-progress = images : { $n } sur { $total }
opt-warnings-after = { $n } avertissements restent
opt-worse = Non enregistré : le livre optimisé aurait eu { $n } erreurs.
opt-start-hint = Ou, dans Bibliothèque, choisissez un livre valide et passez à Optimiser.
why-h = Pourquoi la taille a changé
why-images = Images : { $n } sur { $total } converties
why-images-kept = Images : laissées telles quelles, réempaquetées
why-added = Fichiers exigés par EPUB 3 : { $files }
why-removed = Fichiers devenus inutiles : { $files }
why-changed = Fichiers de texte, de style et de paquet mis à jour pour EPUB 3
why-changed-kobo = Fichiers de texte avec le balisage de pages et de statistiques de Kobo, mis à jour pour EPUB 3
why-packaging = Fichiers inchangés, recompressés
save-copy = Enregistrer une copie
cancel = Annuler
preview-ready = Pas encore enregistré : enregistrez ou annulez
opt-nothing-h = Ce livre est déjà optimisé
opt-nothing = Avec les réglages actuels, rien n’y changerait ; il n’y a rien à enregistrer.

## About
about = À propos
about-back = Retour
rp-title = Signaler un problème
rp-intro = Dites-nous ce que vous faisiez et ce qui n’a pas marché. En dessous figure tout ce qui accompagne votre note : la version de l’app, votre système, les réglages qui influent sur le résultat, la structure du livre ouvert (jamais son texte) et les erreurs affichées depuis l’ouverture de l’app. Rien ne quitte votre ordinateur avant que vous l’ouvriez sur GitHub ou le copiiez.
rp-crash = ePubLift s’est fermé de façon inattendue la dernière fois. Le signaler nous aide à le corriger ; les détails du plantage sont ci-dessous.
rp-note = Votre note
rp-note-hint = Qu’avez-vous fait, et que s’est-il passé ?
rp-with-name = Inclure le nom du fichier du livre
rp-sent = Ce qui est envoyé
rp-github = Ouvrir sur GitHub
rp-copy = Copier
rp-copied = Copié. Collez-le sur MobileRead ou dans un e-mail.
rp-public = Un signalement sur GitHub est public.
about-desktop = Bureau
about-what = Une boîte à outils EPUB pour lecteurs et éditeurs, écrite en Rust : validez, complétez les métadonnées, réparez et optimisez vos livres.
about-license = ePubLift est un logiciel libre : vous pouvez le redistribuer et/ou le modifier selon les termes de la GNU Affero General Public License, version 3 ou (à votre choix) toute version ultérieure. Il est fourni SANS AUCUNE GARANTIE.
about-license-text = Texte de la licence
about-third-party = Licences tierces
about-third-party-n = Licences tierces ({ $n })
about-source = Code source
about-privacy-h = Confidentialité
about-privacy = ePubLift fonctionne sur cet ordinateur ; vos livres ne sont jamais envoyés. Seules deux choses passent par Internet : la vérification des mises à jour demande à github.com s’il existe une version plus récente ; Compléter envoie, à votre demande, l’ISBN d’un livre à Open Library ou Google Books. Aucune n’envoie vos livres.
about-privacy-store = ePubLift fonctionne sur cet ordinateur ; vos livres ne sont jamais envoyés. Une seule chose passe par Internet : Compléter envoie, à votre demande, l’ISBN d’un livre à Open Library ou Google Books. Vos livres ne sont pas envoyés. Le Microsoft Store met l’app à jour.
about-support-h = Soutenir ePubLift
about-support = ePubLift est gratuit et le restera, sans publicité ni pistage. S’il vous est utile, vous pouvez soutenir son développement.

## eReader
ere-run = Préparer pour Kobo
ere-note = Crée une copie Kobo (.kepub.epub) avec le balisage de pages et de statistiques de lecture de Kobo ; le livre lui-même est conservé. Rien n’est écrit avant l’enregistrement.
ere-blocked-h = Pas encore prêt pour une liseuse
ere-blocked-repair = Ce livre a { $n } erreurs. Un livre avec des erreurs n’est pas converti pour une liseuse : cela peut l’aggraver. Réparez-le d’abord.
ere-blocked-meta = Ce livre a { $n } erreurs et ses métadonnées essentielles sont incomplètes. Complétez d’abord les métadonnées, puis réparez-le : un livre avec des erreurs n’est pas converti pour une liseuse.
ere-missing = Métadonnées manquantes : { $fields }. Elles apparaissent vides dans la bibliothèque de la liseuse ; Métadonnées peut les ajouter.
ere-worse = Non enregistré : la copie Kobo aurait eu { $n } erreurs.
ere-working = Préparation de la copie Kobo…
kobo-webp-note = Kobo n’affiche les images WebP qu’avec le module WebP installé ; sinon elles sont vides. Laissez-les telles quelles si votre Kobo ne l’a pas.
s-book-styles = Styles du livre
kobo-styles-kept = Préservés
kobo-styles-kepubify = Comme kepubify
img-jpeg-note = Les images WebP, AVIF et JPEG XL deviennent des JPEG (PNG si sans perte ou transparentes) ; les JPEG et PNG restent tels quels. Le livre peut grossir.
ere-start-hint = Ou, dans Bibliothèque, choisissez un livre valide et passez à Liseuse.
opt-errors-stay = Ce livre a { $n } erreurs que Réparer ne peut pas corriger : seule une personne le peut. Optimiser ne les corrige pas, elles restent ; le résultat n’est enregistré que si aucun type d’erreur n’augmente.
ere-errors-stay = Ce livre a { $n } erreurs que Réparer ne peut pas corriger : seule une personne le peut. La copie Kobo les garde ; elle n’est enregistrée que si aucun type d’erreur n’augmente.
opt-run-anyway = Optimiser quand même
ere-run-anyway = Préparer pour Kobo quand même
opt-errors-left = { $n } erreurs restent, toutes déjà dans le livre
opt-alt-revealed = EPUB 3 demande un texte alt pour { $n } images, ce qu’EPUB 2 ne vérifiait pas
opt-rose = Non enregistré : l’optimisation aurait ajouté des erreurs de ces types : { $kinds }
ere-rose = Non enregistré : la copie Kobo aurait ajouté des erreurs de ces types : { $kinds }
arc-archive = Archiver
open-archive = Ouvrir une archive…
arc-empty-restore = Ouvrez une archive .eparc
arc-start-hint-archive = Le livre est compressé dans une archive .eparc plus petite ; le livre lui-même n’est pas modifié.
arc-start-hint-restore = Le livre d’une archive .eparc est restitué en EPUB, chaque fichier vérifié par rapport à l’archive.
arc-note-archive = Rien n’est écrit avant l’enregistrement. Avant d’être proposée, l’archive est rouverte ici et chaque fichier comparé à celui du livre.
arc-note-restore = Rien n’est écrit avant l’enregistrement. Chaque fichier est vérifié avec la somme de contrôle enregistrée dans l’archive.
arc-verified-archive = Rouverte pour vérifier : les { $n } fichiers du livre sont revenus octet pour octet.
arc-verified-restore = Les { $n } fichiers correspondent aux sommes de contrôle de l’archive.
arc-content-exact = Le contenu est identique ; le conteneur .epub est réécrit, le fichier entier peut donc différer.
arc-restored-valid = Le livre restauré passe la validation.
arc-restored-errors = Le livre restauré a { $n } erreurs ; il les avait déjà à l’archivage.
arc-working-archive = Archivage et vérification…
arc-working-restore = Restauration…
open-in-archive = Ouvrir dans Archive
arc-drop-restore = Déposez une archive .eparc ici
about-engines-h = Moteurs
eng-epubveri = Validateur : vérifie le livre selon la spécification EPUB
eng-epubsana = Réparateur : propose des corrections et applique celles que vous choisissez
eng-imagoverto = Images : les convertit et garde l’original s’il est meilleur
eng-kepubverto = Kobo : prépare la copie pour liseuse (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Annuler
ok = OK
bat-key = { $n ->
    [one] Réparer ce livre
   *[other] Réparer ces { $n } livres
}
bat-ask = { $n ->
    [one] Réparer 1 livre sur place ? L’original va dans { $folder }
   *[other] Réparer { $n } livres sur place ? Les originaux vont dans { $folder }
}
bat-go = Corrections sûres
bat-go-all = Toutes les corrections
bat-running = Réparation { $done } sur { $total }…
bat-repaired = { $n ->
    [one] 1 livre réparé
   *[other] { $n } livres réparés
}
bat-left = { $n ->
    [one] 1 a encore des erreurs
   *[other] { $n } ont encore des erreurs
}
bat-untouched = { $n ->
    [one] 1 demande une décision dans Réparer
   *[other] { $n } demandent une décision dans Réparer
}
bat-unchanged = { $n ->
    [one] 1 sans rien à corriger
   *[other] { $n } sans rien à corriger
}
bat-failed = { $n } en échec : { $reason }
bat-stopped = arrêté
bat-show = Afficher les originaux
bat-undone = { $n ->
    [one] 1 original remis en place
   *[other] { $n } originaux remis en place
}
organize = Ranger par auteur
org-reading = Lecture des auteurs : { $done } sur { $total }
org-plan = { $n ->
    [one] 1 livre
   *[other] { $n } livres
} dans { $folders ->
    [one] 1 dossier d’auteur
   *[other] { $folders } dossiers d’auteur
}
org-in-place = { $n } déjà en place
org-no-author = { $n ->
    [one] 1 sans auteur reste
   *[other] { $n } sans auteur restent
}
org-nothing = Chaque livre est dans le dossier de son auteur
org-go = { $n ->
    [one] Déplacer 1 livre
   *[other] Déplacer { $n } livres
}
org-moving = Déplacement des livres…
org-moved = { $n ->
    [one] 1 livre déplacé
   *[other] { $n } livres déplacés
}
org-failed = { $n } non déplacés : { $reason }
org-undone = { $n ->
    [one] 1 livre remis en place
   *[other] { $n } livres remis en place
}
org-style-name = Prénom Nom
org-style-sort = Nom, Prénom
col-folder = Dossier
col-file = Fichier
col-now-in = Actuellement dans

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Renommer
bulk-edit-key = Modifier les métadonnées
bulk-scope-chosen = { $n ->
    [one] Le livre sélectionné
   *[other] Les { $n } livres sélectionnés
}
bulk-scope-shown = { $n ->
    [one] Le livre affiché
   *[other] Les { $n } livres affichés
}
bulk-scope-all = Aucune sélection : les { $n } livres affichés
tick-row = Sélectionner ce livre ; avec Maj, aussi ceux entre les deux
tick-all = Sélectionner tous les livres affichés
tick-none = Effacer la sélection
chosen-count = { $n ->
    [one] 1 sélectionné
   *[other] { $n } sélectionnés
}
bulk-rename-menu = { $n ->
    [one] Renommer…
   *[other] Renommer { $n } livres…
}
bulk-edit-menu = { $n ->
    [one] Modifier les métadonnées de 1 livre…
   *[other] Modifier les métadonnées de { $n } livres…
}
bulk-reading = Lecture des métadonnées : { $done } sur { $total }
bulk-by-title = Titre - Auteur
bulk-by-author = Auteur - Titre
bulk-rename-plan = { $n ->
    [one] 1 nouveau nom
   *[other] { $n } nouveaux noms
}
bulk-same-name = { $n } déjà nommés ainsi
bulk-no-title = { $n ->
    [one] 1 sans titre garde son nom
   *[other] { $n } sans titre gardent leur nom
}
bulk-unreadable = { $n } illisibles
bulk-rename-nothing = Chaque livre est déjà nommé ainsi
bulk-rename-go = { $n ->
    [one] Renommer 1 livre
   *[other] Renommer { $n } livres
}
bulk-form = { $n ->
    [one] Modifier 1 livre
   *[other] Modifier { $n } livres
}
bulk-form-hint = { $n ->
    [one] Modifier ces champs dans ce livre. Un champ sur Garder reste tel quel.
   *[other] Modifier ces champs dans les { $n } livres. Un champ sur Garder reste tel que chaque livre l’a.
}
bulk-keep = Garder
bulk-set = Mettre
bulk-clear = Vider
bulk-number = Numéroter à partir de
bulk-add = Ajouter
bulk-remove = Retirer
bulk-replace = Remplacer par
f-series-number = Numéro dans la série
bulk-hint-list = Séparer par ;
bulk-hint-language = p. ex. en, tr, pt-BR
bulk-rename-too = Renommer aussi les fichiers
bulk-preview = Aperçu
bulk-back = Retour
bulk-empty = Un champ à mettre a besoin d’une valeur
bulk-bad-number = Le premier numéro de la série doit être un nombre entier
bulk-bad-language = La langue n’est pas une étiquette de langue (en, tr, pt-BR)
bulk-nothing-chosen = Choisissez un champ à modifier, ou Renommer aussi les fichiers
bulk-file-name = Nom de fichier
bulk-change = { $n ->
    [one] 1 livre change
   *[other] { $n } livres changent
}
bulk-same = { $n } ont déjà ces valeurs
bulk-refused-n = { $n } ignorés
bulk-refused = ignoré
bulk-refused-required = ignoré : un livre doit avoir un titre et une langue
bulk-refused-series = ignoré : un numéro demande un nom de série
bulk-nothing = Rien à changer
bulk-backup = les originaux vont dans { $folder }
bulk-save = { $n ->
    [one] Enregistrer 1 livre
   *[other] Enregistrer { $n } livres
}
bulk-saving = Enregistrement : { $done } sur { $total }…
bulk-saved = { $n ->
    [one] 1 livre enregistré
   *[other] { $n } livres enregistrés
}
bulk-renamed = { $n ->
    [one] 1 renommé
   *[other] { $n } renommés
}
bulk-worse = { $n } laissés tels quels : l’enregistrement ajouterait des erreurs
bulk-undone = { $n ->
    [one] 1 livre remis en place
   *[other] { $n } livres remis en place
}
col-new-name = Nouveau nom
col-now = Actuel
col-book = Livre
col-field = Champ
col-new = Nouveau
