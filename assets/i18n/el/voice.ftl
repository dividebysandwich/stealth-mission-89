vd-title = ΦΩΝΕΣ
vd-back = Πίσω στις επιλογές
vd-radio-voices = Φωνές ραδιοφώνου
vd-none-yet = Καμία φωνή ακόμη: κατεβάστε μία παρακάτω. Μέχρι τότε οι κλήσεις είναι κείμενο.
vd-pilot = ΠΙΛΟΤΟΣ
vd-controllers = ΕΛΕΓΚΤΕΣ
vd-none = Καμία (μόνο κείμενο)
vd-speaker = ομιλητής
    .one = Ένας από τους ομιλητές της φωνής (σύρετε ή κάντε κλικ και πληκτρολογήστε)
    .corpus = { $corpus } στις ηχογραφήσεις
    .preview = Προεπισκόπηση για να την ακούσετε
vd-preview = ΠΡΟΕΠΙΣΚΟΠΗΣΗ
    .facts = Ακούστε την στο ραδιόφωνο
vd-vary = Διαφορετικός ελεγκτής σε κάθε σταθμό
    .facts =
        Ο πύργος, η προσέγγιση, η αναχώρηση και το GCA μιλούν το καθένα με άλλον ομιλητή της φωνής
        Του πύργου είναι αυτός που επιλέχθηκε παραπάνω
vd-installed = Εγκατεστημένες
vd-licence-unknown = Άγνωστη άδεια: δείτε το MODEL_CARD της φωνής
vd-speakers = Ομιλητές: { $count }
vd-beside-game = δίπλα στο παιχνίδι
    .facts = Βρέθηκε σε φάκελο φωνών δίπλα στο παιχνίδι: αφαιρέστε την εκεί
vd-keep = ΔΙΑΤΗΡΗΣΗ
vd-delete =
    .facts = Αφαιρεί τα αρχεία της (ρωτά ξανά)
vd-deleted = Η { $name } διαγράφηκε
vd-download = Λήψη
vd-no-folder = Δεν υπάρχει φάκελος για φύλαξη φωνών (χωρίς αρχικό κατάλογο)
vd-download-button = ΛΗΨΗ
    .facts =
        Από το huggingface.co/rhasspy/piper-voices
        Ελέγχεται πριν χρησιμοποιηθεί
vd-open = ΑΝΟΙΓΜΑ
    .facts =
        Ανοίγει τον φάκελο των φωνών
        Φωνές Piper (.onnx με το .onnx.json τους) που τοποθετούνται εδώ βρίσκονται επίσης
vd-folder = Φάκελος φωνών: { $path }
vd-downloading = Λήψη της { $name }
vd-installed-ok = Η { $name } εγκαταστάθηκε
vd-cancelled = { $name }: η λήψη ακυρώθηκε
vd-failed = { $name }: η λήψη απέτυχε: { $error }
vr-pilot = Πιλότος { $id }
vr-on-radio = { $name } στο ραδιόφωνο
vr-transmitting = Εκπομπή
vr-microphone = Μικρόφωνο: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Ακρόαση...
vo-not-an-order = Φωνή: δεν είναι εντολή
vo-heard = Φωνή: το «{ $words }» δεν είναι εντολή
vo-nothing-heard = Φωνή: δεν ακούστηκε τίποτα
vo-unavailable = Φωνή: το «{ $order }» δεν μπορεί να κληθεί τώρα
vo-no-model = Φωνητικές εντολές: κατεβάστε το μοντέλο ομιλίας στο Επιλογές > Ήχος
vo-error = Φωνητικές εντολές: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Πύργε
# OPTIONS > SOUND.
vo-section = Φωνητικές εντολές
vo-privacy = Αναγνωρίζεται στον υπολογιστή σας: η φωνή σας δεν στέλνεται πουθενά
vo-installed = Μοντέλο ομιλίας: Whisper tiny
vo-download = ΛΗΨΗ ΜΟΝΤΕΛΟΥ ΟΜΙΛΙΑΣ ({ $size } MB)
    .facts =
        Το Whisper tiny της OpenAI, από το huggingface.co/onnx-community
        Ελέγχεται πριν χρησιμοποιηθεί
vo-downloading = Λήψη του μοντέλου ομιλίας
vo-failed = Η λήψη απέτυχε: { $error }
vo-delete =
    .facts = Αφαιρεί τα αρχεία του μοντέλου ομιλίας (ρωτά ξανά)
vo-mode-off = Ανενεργό
    .facts = Χωρίς φωνή: μόνο το μενού ασυρμάτου και τα πλήκτρα
vo-mode-key = Πάτα και μίλα
    .facts =
        Κρατήστε πατημένο το πλήκτρο φωνητικής εντολής ({ $key } ή κουμπί joystick ή VR αντιστοιχισμένο σε αυτό), πείτε την εντολή, αφήστε
        Πείτε τη γραμμή του μενού ασυρμάτου, μόνη ή μετά από αυτόν που καλείτε: "Δύο, κάλυψέ με"
        Λέγονται και οι εντολές του πιλοτηρίου: "Σύστημα προσγείωσης"
vo-mode-auto = Αυτόματο
    .facts =
        Πείτε μια εντολή οποιαδήποτε στιγμή: λαμβάνεται όταν κάνετε παύση
        Καλύτερα με ακουστικά· δεν ακούγεται τίποτα όσο μιλά ο ασύρματος
        Λειτουργεί και το πλήκτρο φωνητικής εντολής
vo-english = Φωνητικές εντολές στα αγγλικά
    .facts = Πείτε τις εντολές στα αγγλικά, όποια κι αν είναι η γλώσσα του παιχνιδιού
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = ΛΙΣΤΑ ΕΝΤΟΛΩΝ
    .facts = Όλες οι φράσεις που μπορείτε να πείτε, στη γλώσσα που αναγνωρίζεται
vo-list-intro = Πείτε μια φράση μόνη της ή μετά το όνομα εκείνου που καλείτε. Οι διαθέσιμες εντολές εξαρτώνται από το αεροσκάφος και την κατάσταση.
vo-list-language = Γλώσσα των εντολών: { $language }
vo-list-callers = Μπορείτε να αρχίσετε με: { $names }
vo-list-to-pilot = Πλήρωμα: ο πιλότος σας
vo-list-to-seat = Πλήρωμα: η άλλη θέση
