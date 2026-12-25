vd-title = VOIX
vd-back = Retour aux options
vd-radio-voices = Voix radio
vd-none-yet = Aucune voix pour l'instant : téléchargez-en une ci-dessous. D'ici là, les appels restent en texte.
vd-pilot = PILOTE
vd-controllers = CONTRÔLEURS
vd-none = Aucune (texte seul)
vd-speaker = locuteur
    .one = Un des locuteurs de la voix (glisser, ou cliquer et saisir)
    .corpus = { $corpus } dans les enregistrements
    .preview = Prévisualiser pour l'entendre
vd-preview = APERÇU
    .facts = L'entendre à la radio
vd-vary = Un contrôleur différent à chaque poste
    .facts =
        La tour, l'approche, le départ et le GCA parlent chacun avec un autre locuteur de la voix
        Celui de la tour est celui choisi ci-dessus
vd-installed = Installées
vd-licence-unknown = Licence inconnue : voir le MODEL_CARD de la voix
vd-speakers = Locuteurs : { $count }
vd-beside-game = à côté du jeu
    .facts = Trouvée dans un dossier de voix à côté du jeu : supprimez-la là-bas
vd-keep = GARDER
vd-delete =
    .facts = Supprime ses fichiers (redemande confirmation)
vd-deleted = { $name } supprimée
vd-download = Télécharger
vd-no-folder = Aucun dossier pour conserver les voix (pas de dossier personnel)
vd-download-button = TÉLÉCHARGER
    .facts =
        Depuis huggingface.co/rhasspy/piper-voices
        Vérifiée avant d'être utilisée
vd-open = OUVRIR
    .facts =
        Ouvre le dossier des voix
        Les voix Piper (.onnx avec son .onnx.json) placées ici sont trouvées aussi
vd-folder = Dossier des voix : { $path }
vd-downloading = Téléchargement de { $name }
vd-installed-ok = { $name } installée
vd-cancelled = { $name } : téléchargement annulé
vd-failed = { $name } : échec du téléchargement : { $error }
vr-pilot = Pilote { $id }
vr-on-radio = { $name } à la radio
vr-transmitting = Émission
vr-microphone = Micro : { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Écoute...
vo-not-an-order = Voix : pas un ordre
vo-heard = Voix : "{ $words }" n'est pas un ordre
vo-nothing-heard = Voix : rien entendu
vo-unavailable = Voix : "{ $order }" impossible pour l'instant
vo-no-model = Ordres vocaux : téléchargez le modèle vocal dans Options > Son
vo-error = Ordres vocaux : { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Tour
# OPTIONS > SOUND.
vo-section = Ordres vocaux
vo-privacy = Reconnaissance sur votre ordinateur : votre voix n'est envoyée nulle part
vo-installed = Modèle vocal : Whisper tiny
vo-download = TÉLÉCHARGER LE MODÈLE VOCAL ({ $size } Mo)
    .facts =
        Whisper tiny d'OpenAI, depuis huggingface.co/onnx-community
        Vérifié avant d'être utilisé
vo-downloading = Téléchargement du modèle vocal
vo-failed = Échec du téléchargement : { $error }
vo-delete =
    .facts = Supprime les fichiers du modèle vocal (redemande confirmation)
vo-mode-off = Désactivé
    .facts = Sans la voix : le menu radio et les touches uniquement
vo-mode-key = Appuyer pour parler
    .facts =
        Maintenez la touche d'ordre vocal ({ $key }, ou un bouton de joystick ou de VR qui lui est associé), dites l'ordre, relâchez
        Dites la ligne du menu radio, seule ou précédée de celui que vous appelez : "Deux, couvre-moi"
        Les commandes du cockpit se disent aussi : "Train"
vo-mode-auto = Automatique
    .facts =
        Dites un ordre à tout moment : il est pris en compte dès que vous marquez une pause
        Un micro-casque est préférable ; rien n'est écouté pendant que la radio parle
        La touche d'ordre vocal fonctionne aussi
vo-english = Ordres vocaux en anglais
    .facts = Dire les ordres en anglais quelle que soit la langue du jeu
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = LISTE DES COMMANDES
    .facts = Toutes les phrases à dire, dans la langue écoutée
vo-list-intro = Dites une phrase seule, ou précédée du nom de celui que vous appelez. Les ordres proposés dépendent de l'avion et de la situation.
vo-list-language = Langue des ordres : { $language }
vo-list-callers = Vous pouvez commencer par : { $names }
vo-list-to-pilot = Équipage : votre pilote
vo-list-to-seat = Équipage : l'autre place
