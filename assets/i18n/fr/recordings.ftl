## The TOOLS screen and the recordings (src/recordings)

menu-tools = OUTILS
    .facts = L'éditeur de livrées, la référence et vos enregistrements
rec-title = ENREGISTREMENTS
    .facts = Revoyez vos vols, depuis n'importe quel appareil
menu-auto-record = Enregistrer chaque vol
    .facts =
        Enregistre chaque vol au format Tacview (.acmi)
        Vous les trouvez sous: OUTILS > ENREGISTREMENTS
rec-none = Aucun enregistrement pour l'instant. Vos vols apparaîtront ici.
rec-play = LIRE
    .facts = Lit l'enregistrement dans le monde du jeu
rec-delete-all = TOUT SUPPRIMER
    .facts = Supprimer tous les enregistrements
rec-delete-all-ask = SUPPRIMER TOUS LES ENREGISTREMENTS ?
rec-count = Enregistrements : { $count }
rec-reading = Lecture du fichier...
rec-not-in-vr = Les enregistrements ne se lisent que sur l'écran, pas en VR.
rec-error-read = Impossible de lire le fichier: { $error }
rec-error-format = Ce n'est pas un fichier texte ACMI.
rec-error-theater = Cet enregistrement ne vient pas d'un théâtre du jeu.
rec-error-empty = Il n'y a rien à voir dans cet enregistrement.

## The bar while one plays

rec-bar =
    .play = Lecture (Espace)
    .pause = Pause (Espace)
    .back = 10 secondes en arrière (flèche gauche)
    .forward = 10 secondes en avant (flèche droite)
    .previous = Appareil précédent (Page préc.)
    .next = Appareil suivant (Page suiv.)
rec-speed = Vitesse
rec-free-camera = Caméra libre
    .facts = Pilotez-la avec { KEY("FreeCamera") }, Maj : plus vite, Ctrl : plus lentement
rec-hide = MASQUER
    .facts = Échap fait revenir la barre
rec-gone = disparu
fm-end-playback = RETOUR AUX ENREGISTREMENTS
