# Custom missions: the main menu's CUSTOM MISSION, the list of the player's missions and the
# mission editor (src/custom_mission/), and the briefing of a custom mission
# (crates/stealth-mission/src/custom.rs).

## Main menu

menu-custom-mission = ΔΙΚΗ ΣΑΣ ΑΠΟΣΤΟΛΗ
    .facts =
        Αποστολές που φτιάχνετε μόνοι σας στον επεξεργαστή αποστολών
        Τοποθετήστε μονάδες, ορίστε τις διαδρομές τους, επιλέξτε τους στόχους
        Αποθηκεύστε, εξαγάγετε και εισαγάγετε τις ως αρχεία

## The list

cust-list-note = ΟΙ ΑΠΟΣΤΟΛΕΣ ΣΑΣ
cust-none = Δεν υπάρχουν ακόμη δικές σας αποστολές. Πατήστε ΝΕΑ για να φτιάξετε μία.
cust-unnamed = (χωρίς όνομα)
cust-row = { $theater } · { $date } { $time } · μονάδες: { $units }
cust-row-issues = { $count ->
    [one] 1 πράγμα πρέπει να διορθωθεί πριν από την πτήση
   *[other] { $count } πράγματα πρέπει να διορθωθούν πριν από την πτήση
}
cust-unreadable = Δεν ήταν δυνατή η ανάγνωση: { $error }
cust-new = ΝΕΑ
    .facts =
        Μια νέα αποστολή στον επεξεργαστή
cust-edit = ΕΠΕΞΕΡΓΑΣΙΑ
    .facts =
        Ανοίγει την αποστολή στον επεξεργαστή
cust-copy = ΑΝΤΙΓΡΑΦΗ
    .facts =
        Αποθηκεύει ένα αντίγραφο της αποστολής με νέο όνομα
cust-delete = ΔΙΑΓΡΑΦΗ
    .facts =
        Διαγράφει την αποστολή (ρωτά πρώτα)
cust-delete-confirm = ΣΙΓΟΥΡΑ ΔΙΑΓΡΑΦΗ
cust-export = ΕΞΑΓΩΓΗ
    .facts =
        Γράφει την αποστολή σε αρχείο JSON για να τη μοιραστείτε
cust-import = ΕΙΣΑΓΩΓΗ
    .facts =
        Διαβάζει μια αποστολή από αρχείο JSON
        Στον υπολογιστή: από τον φάκελο εξαγωγών, ή αφήστε ένα αρχείο πάνω στο παράθυρο
cust-fly = ΠΤΗΣΗ
    .facts =
        Πετάτε την αποστολή
    .issues = Διορθώστε πρώτα όσα αναφέρει ο επεξεργαστής
cust-exported = Εξήχθη στο { $path }
cust-downloaded = Εξήχθη: ο browser αποθηκεύει το αρχείο
cust-copied = Αντιγράφηκε στο πρόχειρο
cust-import-none = Δεν υπάρχουν αρχεία JSON για εισαγωγή στο { $path }
cust-import-pick = Επιλέξτε αρχείο για εισαγωγή:
cust-paste = Επικολλήστε το JSON της αποστολής:
cust-imported = Εισήχθη η «{ $name }»
cust-import-failed = Δεν ήταν δυνατή η εισαγωγή: { $error }

## The editor

cust-editor = ΕΠΕΞΕΡΓΑΣΤΗΣ ΑΠΟΣΤΟΛΩΝ
cust-unsaved = ΔΕΝ ΑΠΟΘΗΚΕΥΤΗΚΕ
cust-name = Όνομα
    .hint = Όνομα της αποστολής
cust-save = ΑΠΟΘΗΚΕΥΣΗ
    .facts =
        Αποθηκεύει την αποστολή στις αποστολές σας
    .unnamed = Δώστε πρώτα ένα όνομα στην αποστολή
cust-saved = Αποθηκεύτηκε
cust-leave-unsaved = Η αποστολή έχει αλλαγές που δεν έχουν αποθηκευτεί.
cust-leave = ΕΞΟΔΟΣ ΧΩΡΙΣ ΑΠΟΘΗΚΕΥΣΗ
cust-theater-clears = Άλλο θέατρο επιχειρήσεων ή εποχή αφαιρεί τις μονάδες, τις πλευρές των αεροδρομίων και τους στόχους.
cust-change-theater = ΑΛΛΑΓΗ
cust-page-mission = ΑΠΟΣΤΟΛΗ
cust-page-units = ΜΟΝΑΔΕΣ
cust-date = Ημερομηνία
cust-year = Ε
cust-month = Μ
cust-day = Η
cust-defences = Αεράμυνα του θεάτρου
    .switch = ΑΕΡΑΜΥΝΑ ΘΕΑΤΡΟΥ
    .facts =
        Οι θέσεις SAM του ίδιου του θεάτρου και τα πυροβόλα γύρω από τις τοποθεσίες του εχθρού
        Κάθε θέση με την πλευρά του πλησιέστερου αεροδρομίου
cust-briefing = Briefing
    .hint = Τι ακούει ο πιλότος πριν από την πτήση
cust-help-mission = Ορίστε εδώ το θέατρο, την ημερομηνία και τον καιρό, και μετά τοποθετήστε τις μονάδες στη σελίδα ΜΟΝΑΔΕΣ. Κάντε κλικ σε ένα αεροδρόμιο στον χάρτη για να ορίσετε την πλευρά του.
cust-blue = ΜΠΛΕ
cust-red = ΚΟΚΚΙΝΟΙ
cust-cat-player = Το αεροσκάφος σας
cust-cat-aircraft = Αεροσκάφη
cust-cat-helicopters = Ελικόπτερα
cust-cat-air-defence = Αεράμυνα
cust-cat-armour = Τεθωρακισμένα
cust-cat-ships = Πλοία
cust-cat-structures = Κτίρια
cust-player-placed = Το αεροσκάφος σας έχει ήδη τοποθετηθεί: ένα δεύτερο πρέπει να αφαιρεθεί.
cust-other-side-types = Τύποι της άλλης πλευράς:
cust-battery = Συστοιχία { $system }
cust-red-sam-sites = Μια πυροβολαρχία από αυτή τη λίστα στέκεται οπουδήποτε, με τους εκτοξευτές γύρω από το ραντάρ της. Μπορούν να ενεργοποιηθούν και οι θέσεις SAM του θεάτρου: κάντε κλικ σε μία στον χάρτη.
cust-help-place = Κάντε κλικ στον χάρτη για να το τοποθετήσετε.
cust-help-units = Επιλέξτε μια μονάδα και μετά κάντε κλικ στον χάρτη για να την τοποθετήσετε.
cust-in-water = Αυτό βρίσκεται μέσα στο νερό: η θέση του είναι στη στεριά.
cust-ship-aground = Αυτό το πλοίο ή μέρος της διαδρομής του είναι στη στεριά: τα πλοία χρειάζονται νερό.
cust-help-route = Κάντε κλικ στον χάρτη για να προσθέσετε σημεία διαδρομής. ESC για τέλος.
cust-help-pick = Κάντε κλικ στον στόχο στον χάρτη.
cust-help-select = Κάντε κλικ σε μια μονάδα, ένα αεροδρόμιο, μια θέση SAM ή μια τοποθεσία στον χάρτη. Σύρετε μονάδες και σημεία διαδρομής για να τα μετακινήσετε.
cust-nothing-selected = Δεν έχει επιλεγεί τίποτα
cust-primary = ΚΥΡΙΟΣ
cust-secondary-optional = ΔΕΥΤΕΡΕΥΩΝ (ΠΡΟΑΙΡΕΤΙΚΑ)
cust-defend = ΑΜΥΝΑ
    .facts =
        Πρέπει να επιβιώσει, όχι να καταστραφεί
        Επιτυχία μετά από αυτά τα λεπτά ή όταν φύγουν οι επιτιθέμενοι
cust-defend-row = Υπερασπιστείτε: { $target } ({ $minutes } min)
cust-target = Στόχος
cust-owner = Πλευρά
cust-sam-site = Θέση SAM
cust-place = Τοποθεσία
cust-sam-radar = Σύστημα SAM
cust-site-off = Ανενεργή
cust-site-theater = Του θεάτρου
cust-site-help = Μια εχθρική θέση αυτού του συστήματος βρίσκεται εδώ όταν ξεκινά η αποστολή.
cust-player-unit = Το αεροσκάφος σας
cust-side = Πλευρά
cust-type = Τύπος
cust-waiting-soldier = Κίνηση στρατιώτη
cust-soldier-lookout = 1. Σαρώνει τον ορίζοντα
cust-soldier-kneeling = 2. Γονατιστός, γνέφει
cust-soldier-waving = 3. Όρθιος, γνέφει
cust-cat-rescue = Διάσωση
cust-soldier = Στρατιώτης σε αναμονή
cust-soldier-placed = Ο στρατιώτης έχει τοποθετηθεί: μια αποστολή έχει μόνο έναν.
cust-soldier-help = Φίλιος στρατιώτης προς παραλαβή: προσγειώστε ελικόπτερο σε απόσταση κάτω των 40 m και μείνετε ακίνητοι 10 δευτερόλεπτα.
cust-soldier-only-target = Η παραλαβή του είναι ο μόνος στόχος της αποστολής.
cust-issue-two-soldiers = μόνο ένας στρατιώτης μπορεί να περιμένει παραλαβή
cust-issue-soldier-target = ο στρατιώτης πρέπει να είναι ο μόνος στόχος
cust-issue-soldier-settings = διαγράψτε τον στρατιώτη και τοποθετήστε τον ξανά
cust-issue-soldier-helicopter = χρειάζεται ελικόπτερο για την παραλαβή του στρατιώτη
cust-aircraft = Αεροσκάφος
cust-count = αεροσκάφη
cust-wingmen = σμηνίες
cust-vehicles = οχήματα
cust-start = Εκκίνηση
cust-start-air = ΣΤΟΝ ΑΕΡΑ
cust-start-ground = ΑΕΡΟΔΡΟΜΙΟ
cust-start-carrier = ΑΕΡΟΠΛΑΝΟΦΟΡΟ
cust-starts-at = Ξεκινά από { $base }
cust-snap-other = Δεν υπάρχει εκεί βάση της πλευράς του: ξεκινά από βάση της άλλης πλευράς.
cust-snap-none = Δεν υπάρχει τέτοια βάση στο θέατρο: ξεκινά στον αέρα.
cust-heading = Πορεία
cust-delay = Ξεκινά μετά από
cust-route = Διαδρομή
cust-add-waypoints = ΠΡΟΣΘΗΚΗ ΣΗΜΕΙΩΝ
    .facts =
        Μετά κάντε κλικ στον χάρτη για να προσθέσετε σημεία διαδρομής
        Σύρετε τα σημεία για να τα μετακινήσετε, το δεξί κλικ αφαιρεί ένα
cust-adding-waypoints = ΤΕΛΟΣ ΠΡΟΣΘΗΚΗΣ
cust-loop = ΕΠΑΝΑΛΗΨΗ
    .facts =
        Μετά το τελευταίο σημείο πετά (κινείται) ξανά τη διαδρομή
cust-action-continue = Συνέχεια
cust-action-attack = Επίθεση
cust-action-cap = CAP
cust-action-armed-recon = Ένοπλη αναγνώριση
cust-action-sead = SEAD
cust-action-hold = Αναμονή
cust-action-land = Προσγείωση
cust-remove-waypoint = Αφαίρεση του σημείου
cust-no-target = Δεν υπάρχει ακόμη στόχος
cust-pick = ΕΠΙΛΟΓΗ
cust-lands-at = Προσγειώνεται σε { $base }
cust-altitude = Ύψος
cust-delete-unit = ΔΙΑΓΡΑΦΗ ΜΟΝΑΔΑΣ
cust-ready = Έτοιμη για πτήση.
cust-issues = Προς διόρθωση:
cust-issue-no-player = τοποθετήστε το αεροσκάφος σας (ΜΟΝΑΔΕΣ, Το αεροσκάφος σας)
cust-issue-two-players = μόνο ένα αεροσκάφος μπορεί να είναι δικό σας
cust-issue-no-primary = επιλέξτε κύριο στόχο
cust-issue-missing-target = ένας στόχος δεν υπάρχει πια
cust-issue-no-base = { $unit }: δεν έχει βάση για να ξεκινήσει
cust-issue-enemy-base = { $unit }: ξεκινά από βάση της άλλης πλευράς
cust-issue-player-loop = η διαδρομή σας δεν μπορεί να επαναλαμβάνεται
cust-issue-theater = άγνωστο θέατρο
cust-zoom-in = Μεγέθυνση
cust-zoom-out = Σμίκρυνση
cust-zoom-fit = Όλο το θέατρο

## The briefing

cust-briefing-title = Δική σας αποστολή
cust-briefing-none = Κανένας
cust-briefing-primary = Καταστρέψτε: { $targets }
cust-briefing-secondary = Δευτερεύοντες: { $targets }
cust-briefing-defend = Υπερασπιστείτε: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Αναμένονται εχθρικά αεροσκάφη κρούσης πάνω από: { $place }. Κρατήστε τον εναέριο χώρο μέχρι να αποκρουστούν: και ένα μόνο αν περάσει, μπορεί να το θέσει εκτός λειτουργίας.
scen-intercept = Η έγκαιρη προειδοποίηση αναφέρει { $aircraft } με κατεύθυνση: { $place }. Καταρρίψτε τα πριν φτάσουν.
scen-escorted = Τα συνοδεύουν μαχητικά.
scen-cas-column = Εχθρική φάλαγγα { $count } τεθωρακισμένων κινείται κοντά στην τοποθεσία { $place }. Βρείτε την και καταστρέψτε την.
scen-cas-group = { $count } εχθρικά τεθωρακισμένα έχουν συγκεντρωθεί γύρω από την τοποθεσία { $place }. Καταστρέψτε τα πριν προχωρήσουν.
scen-armour = { $count } τεθωρακισμένα κοντά: { $place }
