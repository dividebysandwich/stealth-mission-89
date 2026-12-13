# Η οθόνη επιχειρήσεων της εκστρατείας (src/campaign/ops.rs).

ops-thunderstorms = ΚΑΤΑΙΓΙΔΕΣ
ops-wx-short = WX { $now }, { $next } ΣΤΙΣ { $at }
ops-wx-line = { $weather } Αλλάζει σε { $next } στις { $at }.
ops-clock = ΗΜΕΡΑ { $day }  { $time }
ops-landed-at = ΠΡΟΣΓΕΙΩΣΗ ΣΤΗ ΒΑΣΗ { $base }
ops-ground-crew = Το πλήρωμα εδάφους είναι έτοιμο
ops-rearm = ΕΠΑΝΟΠΛΙΣΜΟΣ & ΑΝΕΦΟΔΙΑΣΜΟΣ
ops-end-sortie = ΤΕΡΜΑΤΙΣΜΟΣ ΕΞΟΡΜΗΣΗΣ
ops-on-server = ΣΤΟΝ { $server }
ops-serving = ΦΙΛΟΞΕΝΙΑ
ops-tab-missions = ΑΠΟΣΤΟΛΕΣ
ops-tab-map = ΧΑΡΤΗΣ ΠΟΛΕΜΟΥ
ops-tab-flights = ΠΤΗΣΕΙΣ
ops-tab-air-defence = ΑΕΡΑΜΥΝΑ
ops-tab-forces = ΔΥΝΑΜΕΙΣ
ops-tab-players = ΠΑΙΚΤΕΣ
ops-tab-debrief = DEBRIEF
ops-tab-log = ΗΜΕΡΟΛΟΓΙΟ
ops-tab-chat = CHAT
ops-top-campaign = ΕΚΣΤΡΑΤΕΙΑ
ops-view-war = ΠΟΛΕΜΟΣ
ops-view-ground = ΞΗΡΑ
ops-view-weather = ΚΑΙΡΟΣ
ops-bar-missions = Αποστολές στον πίνακα: { $count }
ops-bar-hint = Κάντε κλικ σε σημάδι στόχου ή ΑΠΟΣΤΟΛΕΣ για επιλογή, σε μονάδα για ζωντανή παρακολούθηση
ops-filter-all = ΟΛΕΣ
ops-filter-attack = ΕΠΙΘΕΣΗ
ops-filter-support = ΥΠΟΣΤΗΡΙΞΗ
ops-watch = ΠΑΡΑΚΟΛΟΥΘΗΣΗ
ops-blue = ΜΠΛΕ { $count }
ops-red = ΚΟΚΚΙΝΟΙ { $count }
ops-war-over = Ο πόλεμος τελείωσε
ops-running = Η προσομοίωση του πολέμου εκτελείται
ops-save-exit = ΑΠΟΘΗΚΕΥΣΗ & ΕΞΟΔΟΣ
ops-disconnect = ΑΠΟΣΥΝΔΕΣΗ
ops-leave-local = ΑΠΟΘΗΚΕΥΣΗ ΚΑΙ ΕΞΟΔΟΣ ΑΠΟ ΤΗΝ ΕΚΣΤΡΑΤΕΙΑ;
    .text = Ο πόλεμος σταματά μέχρι να τον συνεχίσετε. Τα αεροσκάφη στον αέρα χάνονται· οι αποβάσεις που βρίσκονται σε εξέλιξη ξεκινούν ξανά από τη βάση τους.
ops-leave-host = ΑΠΟΘΗΚΕΥΣΗ ΚΑΙ ΔΙΑΚΟΠΗ ΤΗΣ ΦΙΛΟΞΕΝΙΑΣ ΤΗΣ ΕΚΣΤΡΑΤΕΙΑΣ;
    .text = Οι παίκτες που συνδέθηκαν αποσυνδέονται και ο πόλεμος σταματά μέχρι να τον συνεχίσετε. Τα αεροσκάφη στον αέρα χάνονται· οι αποβάσεις που βρίσκονται σε εξέλιξη ξεκινούν ξανά από τη βάση τους.
ops-leave-client = ΑΠΟΣΥΝΔΕΣΗ ΑΠΟ ΤΟΝ SERVER;
    .text = Η εκστρατεία συνεχίζεται στον server· τίποτα δεν αποθηκεύεται εδώ. Η εξόρμησή σας τελειώνει.
ops-leave-stay = Για να μείνετε, επιλέξτε άλλο κουμπί αριστερά.
ops-unit-destroyed = Η μονάδα { $unit } καταστράφηκε: επιστροφή στις επιχειρήσεις

## Αποστολές

ops-section-missions = Αποστολές
ops-threat = ΑΠΕΙΛΗ { $threat }
ops-no-missions = Καμία αποστολή: το μέτωπο είναι ήσυχο
ops-ai-helicopter = Ένα ελικόπτερο της AI την αναλαμβάνει σε { $time } εκτός αν την αναλάβει πιλότος UH-60
ops-defences = Άμυνες: { $sams } θέσεις SAM, απειλή { $threat }
ops-recon-intel = ΠΛΗΡΟΦΟΡΙΕΣ ΑΝΑΓΝΩΡΙΣΗΣ
ops-order-insertion = ΔΙΑΤΑΓΗ ΑΠΟΒΑΣΗΣ
    .facts = Πετάξτε τη συνοδεία για να τα καλύψετε ή οδηγήστε τα με το UH-60
ops-from = Από
ops-planned-by-group = Σχεδιάστηκε από την ομάδα
ops-stores = { $aircraft } - φορτία: { $stores }
ops-fly-uh60 = ΠΕΤΑΞΤΕ ΤΟ UH-60
ops-accept = ΑΠΟΔΟΧΗ ΑΠΟΣΤΟΛΗΣ
ops-fly-with-ai = ΑΠΟΓΕΙΩΣΗ
ops-take-control = ΑΝΑΛΗΨΗ ΕΛΕΓΧΟΥ
    .facts = Συνέχισε με ένα αεροσκάφος του σμήνους ΤΝ από εκεί που βρίσκεται
ops-join-gunner = ΣΥΜΜΕΤΟΧΗ ΩΣ ΠΥΡΟΒΟΛΗΤΗΣ
    .facts = Κάτσε στην κονσόλα του πυροβολητή αυτού του αεροσκάφους: στρέψε το λοβό σκόπευσης και ρίξε με τα πλευρικά πυροβόλα ενώ ο πιλότος του πετά
    .ai = Κάτσε στην κονσόλα του πυροβολητή αυτού του αεροσκάφους: η ΤΝ κάνει κύκλους γύρω από το σημείο που κρατάς με το λοβό σκόπευσης
ops-planning = ΣΧΕΔΙΑΣΜΟΣ: { $pilots }
ops-flying = ΣΕ ΠΤΗΣΗ: { $pilots }
ops-package = PACKAGE με { $kinds }: επιτύχετε δύο είδη εδώ μέσα σε { $mins } λεπτά, +{ $bonus } πόντοι το καθένα
ops-sead-on-way = Το SEAD της AI είναι καθ' οδόν
ops-request-sead = ΑΙΤΗΣΗ SEAD ΤΗΣ AI ({ $cost } υλικό, { $aircraft } αεροσκάφη)
    .facts = Φίλια αεροσκάφη κρούσης πηγαίνουν εναντίον μιας θέσης SAM αυτού του τόπου πριν από εσάς
    .disabled = Δεν υπάρχει αρκετό υλικό ή αεροσκάφη στο έδαφος (δείτε ΔΥΝΑΜΕΙΣ)

## Κανόνες, υλικό, δυνάμεις

ops-rule-damage = ρεαλιστικές ζημιές
ops-rule-guidance = ρεαλιστική καθοδήγηση
ops-rule-no-crashes = χωρίς συντριβές
ops-rule-time = συνεχής χρόνος
ops-rule-friendly-fire = φίλια πυρά
ops-rule-airframe-losses = οι απώλειες κοστίζουν πόρους
ops-rule-no-ai-missions = χωρίς φιλικές αποστολές ΤΝ
ops-rule-classic = κλασικό
ops-materiel = ΥΛΙΚΟ
ops-materiel-blue = ΜΠΛΕ { $materiel } (+{ $income }/ώρα)
ops-materiel-red = ΚΟΚΚΙΝΟΙ { $materiel } (+{ $income }/ώρα)
ops-crew-tempo = ΡΥΘΜΟΣ ΕΧΘΡΟΥ ×{ $pace }
ops-due = T-{ $mins } λεπ.
ops-due-now = ΤΩΡΑ
ops-front-blue = ΜΕΤΩΠΟ: ΟΙ ΜΠΛΕ ΚΕΡΔΙΖΟΥΝ
ops-front-red = ΜΕΤΩΠΟ: ΟΙ ΚΟΚΚΙΝΟΙ ΚΕΡΔΙΖΟΥΝ
ops-front-even = ΜΕΤΩΠΟ: ΣΤΑΘΕΡΟ
ops-operation = Κατάληψη: { $place }
ops-friendly = ΦΙΛΙΟΙ
ops-enemy = ΕΧΘΡΟΣ
ops-section-forces = Δυνάμεις
ops-places-held = Τόποι υπό έλεγχο
ops-materiel-row = Υλικό
ops-income = Εισόδημα ανά ώρα
ops-income-from = από
ops-income-sources = { $base } + { $places } τόποι x { $per_place } + { $cities } πόλεις x { $per_city }
ops-fighters-ground = Μαχητικά στο έδαφος
ops-helicopters-ground = Ελικόπτερα στο έδαφος
ops-in-air = Στον αέρα
ops-in-air-value = { $fighters } μαχητικά, { $strike } κρούσης, { $helicopters } ελικόπτερα
ops-since-start = Από την αρχή
ops-earned = κέρδη
ops-repairs = επισκευές
ops-operations = εξορμήσεις, επιδρομές, αποβάσεις
ops-new-aircraft = νέα αεροσκάφη
ops-lost = απώλειες (πόλεις, πιλότοι)
ops-section-how = Πώς λειτουργεί
ops-how =
    Κάθε πλευρά κερδίζει υλικό κάθε ώρα: ένα βασικό ποσό, περισσότερο για κάθε τόπο που κατέχει και για κάθε άθικτη πόλη ανάμεσά τους. Βομβαρδίστε τις πόλεις του εχθρού (INTERDICTION) για να περικόψετε το εισόδημά του.
    Η AI πληρώνει για όλα όσα κάνει: επισκευές, κάθε εξόρμηση μαχητικών, επιδρομές και τις δικές της αποβάσεις. Αν της λείψει υλικό, οι ζημιές της μένουν ανεπισκεύαστες και τα αεροσκάφη της μένουν στη βάση.
    Η AI πετά μόνο τα αεροσκάφη που έχει· όσα καταρριφθούν χάνονται, όσα προσγειωθούν πετούν ξανά. Κάθε ώρα κάθε πλευρά αγοράζει νέα όσο διαρκεί το υλικό της.
    Σε εσάς δεν λείπει ποτέ τίποτα: τα αεροσκάφη σας, οι βάσεις σας (βομβαρδισμένες ή όχι) και τα ελικόπτερα των δικών σας διαταγών απόβασης είναι πάντα διαθέσιμα.
ops-how-repairs = Κάθε πλευρά επισκευάζει λίγες μόνο θέσεις τη φορά (περισσότερες με περισσότερες άθικτες πόλεις), πρώτα τις πλησιέστερες στο μέτωπο, και μια θέση που καταστρέφεται ξανά λίγο μετά την επισκευή της αργεί κάθε φορά περισσότερο.
ops-how-airframes = Οι απώλειες κοστίζουν πόρους: κάθε αεροσκάφος που χάνει ένας πιλότος είναι ένα μαχητικό ή ελικόπτερο λιγότερο για τη φίλια ΤΝ.
ops-section-prices = Τιμές
ops-price-airfield = Επισκευή αεροδρομίου
ops-price-sam = Επισκευή θέσης SAM
ops-price-city = Ανοικοδόμηση πόλης
ops-price-ship = Επισκευή πλοίου
ops-price-gun = Πυροβόλο ή ομάδα MANPADS
ops-price-sortie = Εξόρμηση μαχητικού
ops-price-raid = Επιδρομή
ops-price-insertion = Απόβαση της AI
ops-price-fighter = Νέο μαχητικό
ops-price-helicopter = Νέο ελικόπτερο
ops-price-city-lost = Πόλη καταστράφηκε (απώλεια)
ops-price-captured = Πιλότος αιχμαλωτίστηκε (απώλεια)

## Χάρτης πολέμου

ops-click-to-watch = { $unit } - κλικ για παρακολούθηση
ops-section-legend = Υπόμνημα
ops-legend-friendly-airfield = Φίλιο αεροδρόμιο
ops-legend-enemy-airfield = Εχθρικό αεροδρόμιο
ops-legend-city = Φίλια / εχθρική πόλη
ops-legend-airfield = Φίλιο / εχθρικό αεροδρόμιο
ops-legend-insertion = Διαδρομή απόβασης
ops-legend-missions = Αποστολές στον πίνακα
ops-legend-defence-reach = Θέσεις αεράμυνας και εμβέλεια
ops-watch-hint = Κάντε κλικ σε μια μονάδα για ζωντανή παρακολούθηση
ops-map-hint = Ροδάκι: ζουμ, σύρσιμο: μετατόπιση
ops-patriot = Πυροβολαρχία Patriot
ops-nasams = Πυροβολαρχία NASAMS
ops-manned-by = Επανδρώνεται από: { $pilot }
ops-manned-by-other = Την επανδρώνει άλλος παίκτης
ops-control = ΕΛΕΓΧΟΣ
    .facts = Αναλάβετε την κονσόλα της

## Debrief, τέλος, ημερολόγιο, chat

ops-no-sortie = Καμία εξόρμηση ακόμη
ops-section-sortie = Εξόρμηση
ops-achieved = Ο ΣΤΟΧΟΣ ΕΠΙΤΕΥΧΘΗΚΕ
ops-not-achieved = Ο ΣΤΟΧΟΣ ΔΕΝ ΕΠΙΤΕΥΧΘΗΚΕ
ops-waiting-raid = ΑΝΑΜΟΝΗ ΤΗΣ ΕΠΙΔΡΟΜΗΣ
ops-waiting-insertion = ΑΝΑΜΟΝΗ ΤΗΣ ΑΠΟΒΑΣΗΣ
ops-flight-time = Χρόνος πτήσης { $mins } λεπτά
ops-kills = Καταρρίψεις: { $air } αεροσκάφη, { $ground } στο έδαφος
ops-kill-near = { $what } - { $place }
ops-kill-weapon = { $what } - { $place } ({ $weapon }, { $km } χλμ)
ops-crew = Πλήρωμα: { $names }
ops-points = { $points } πόντοι
ops-points-bonus = { $points } πόντοι (μπόνους package +{ $bonus })
ops-campaign-points = { $rank } - { $points } πόντοι εκστρατείας
ops-campaign-record = Εκστρατεία: { $sorties } εξορμήσεις, { $won } στόχοι επιτεύχθηκαν
ops-section-meanwhile = Στο μεταξύ
ops-section-effects = Η επίδρασή σου στον πόλεμο
ops-victory = ΝΙΚΗ
    .text = Ο εχθρός δεν κατέχει πια κανένα αεροδρόμιο: το θέατρο επιχειρήσεων είναι δικό μας.
ops-defeat = ΗΤΤΑ
    .text = Δεν απέμεινε κανένα φίλιο αεροδρόμιο: το θέατρο επιχειρήσεων χάθηκε.
ops-end-day = Ημέρα { $day }. Φίλιοι τόποι { $friendly }, εχθρικοί τόποι { $enemy }.
ops-next-campaign = Η ΕΠΟΜΕΝΗ ΕΚΣΤΡΑΤΕΙΑ ΞΕΚΙΝΑ ΣΕ { $time }
ops-next-campaign-now = Η ΕΠΟΜΕΝΗ ΕΚΣΤΡΑΤΕΙΑ ΞΕΚΙΝΑ
ops-next-from-menu = Ξεκινήστε την επόμενη εκστρατεία από το κύριο μενού.
ops-section-log = Ημερολόγιο εκστρατείας
ops-section-chat = Chat
ops-no-messages = Κανένα μήνυμα ακόμη
ops-message = Μήνυμα
    .hint = Πληκτρολογήστε ένα μήνυμα, το Enter το στέλνει
ops-send = ΑΠΟΣΤΟΛΗ

## Briefing

ops-briefing = BRIEFING ΑΠΟΣΤΟΛΗΣ
ops-briefing-line = Από { $base } - { $km } km ως τον στόχο - { $aircraft } - φορτία: { $stores }
brief-choose-aircraft = ΕΠΙΛΕΞΤΕ ΑΕΡΟΣΚΑΦΟΣ
brief-aircraft-for = Αεροσκάφη στη βάση { $base } για { $kind }
brief-next = ΕΠΟΜΕΝΟ: { $step }
brief-from = { $aircraft } από { $base }, { $km } χλμ. ως τον στόχο
ops-route-locked = Η διαδρομή είναι κλειδωμένη: πετά ο/η { $pilots }
ops-route-threats = ΔΙΑΔΡΟΜΗ & ΑΠΕΙΛΕΣ
ops-take-off = ΑΠΟΓΕΙΩΣΗ
ops-radars-shown = Radar που εμφανίζονται: εντοπίστηκαν από φίλια αεροσκάφη και λειτουργούν ακόμη

## Παίκτες

ops-section-players = Παίκτες
ops-col-name = ΟΝΟΜΑ
ops-col-status = ΚΑΤΑΣΤΑΣΗ
ops-col-sorties = ΕΞΟΡΜΗΣΕΙΣ
ops-col-points = ΠΟΝΤΟΙ
ops-col-pilot = ΠΙΛΟΤΟΣ
ops-col-objectives = ΣΤΟΧΟΙ
ops-col-kills = ΚΑΤΑΡΡΙΨΕΙΣ ΑΕΡΑ/ΕΔΑΦΟΣ
ops-col-medal = ΚΑΛΥΤΕΡΟ ΜΕΤΑΛΛΙΟ
ops-you = (εσείς)
ops-host = ΟΙΚΟΔΕΣΠΟΤΗΣ
ops-status-planning = Σχεδιάζει: { $title }
ops-status-board = Στον πίνακα αποστολών
ops-status-flying = Πετά: { $title } - { $aircraft }
ops-status-reconnecting = Η σύνδεση χάθηκε - το αεροσκάφος κρατείται { $seconds } s
ops-status-gunner = Πυροβολητής με { $pilot }: { $title } - { $aircraft }
ops-flown = { $flown } ({ $won } επιτεύχθηκαν)
ops-section-leaderboard = Κατάταξη
ops-alone = Πετάτε μόνοι. Για να πετάξετε μαζί με άλλους, φιλοξενήστε αυτή την εκστρατεία από το ΠΟΛΛΟΙ ΠΑΙΚΤΕΣ στο κύριο μενού.
ops-rules = Κανόνες αυτής της εκστρατείας (διατηρούνται από την αρχή της): { $rules }
ops-no-sorties = Καμία εξόρμηση ακόμη
ops-ai-load = Ένα ελικόπτερο ΤΝ παίρνει φορτίο σε { $time } αν δεν το κάνει πιλότος UH-60
ops-ai-takes-off = Απογείωση σε { $time }
ops-ai-aircraft = ΤΝ { $aircraft }
ops-cargo-in = Φορτίο { $delivered } από { $loads } παραδόθηκε - το ελικοδρόμιο περιμένει άλλες { $time } ώρες
ops-rule-classic-terrain = κλασικό έδαφος
ops-rule-classic-ai-flight = κλασική πτήση ΤΝ
ops-layers-hint = ΕΠΙΠΕΔΑ (πάνω δεξιά): τι δείχνει ο χάρτης
ops-map-tab = ΧΑΡΤΗΣ
ops-on-radio = ΣΤΟ ΡΑΔΙΟ
ops-mute = ΣΙΓΑΣΗ
    .facts = Ακούτε (ή όχι) αυτόν τον παίκτη στο ραδιόφωνο
ops-unmute = ΗΧΟΣ

## Flights

ops-section-flights = Φίλιες πτήσεις
ops-no-flights = Κανένα φίλιο αεροσκάφος στον αέρα ή σε αναμονή απογείωσης
ops-flight-pilot = Πιλότος:
ops-flight-gunner = Πυροβολητής:
ops-seat-ai = ΤΝ
ops-seat-free = ελεύθερη
ops-flight-airborne = Στον αέρα
ops-flight-on-ground = Στο έδαφος
ops-flight-starting = Εκκίνηση
ops-wind-rising = Ο άνεμος ενισχύεται έως περίπου { $kt } kt.
ops-filter-frags = FRAG
ops-fragged-by = FRAG από { $pilot }
fr-frag-mission = ΑΠΟΣΤΟΛΗ FRAG
    .facts = Δημιουργήστε δική σας αποστολή: επιλέξτε είδος αποστολής και στόχο στον χάρτη
fr-title = ΑΠΟΣΤΟΛΗ FRAG
fr-banner = FRAG { $kind }: κάντε κλικ στον στόχο στον χάρτη
fr-hint-sead = Κάντε κλικ στον χάρτη σε 1 έως { $max } γνωστές εχθρικές θέσεις SAM ή ραντάρ, όλες έως 30 km από την πρώτη
fr-hint-strike = Κάντε κλικ σε εχθρικό αεροδρόμιο στον χάρτη
fr-hint-interdiction = Κάντε κλικ σε εχθρική πόλη, αεροδρόμιο ή στρατηγική εγκατάσταση στον χάρτη
fr-hint-cas = Κάντε κλικ στον χάρτη σε τοποθεσία με εχθρικά πυροβόλα, πυροβολαρχία, Iskander TEL ή θέση εκτόξευσης, ή τεθωρακισμένη φάλαγγα (εχθρική φάλαγγα για να σταματήσει, φίλια για να ανοίξει ο δρόμος της)
fr-hint-recon = Κάντε κλικ σε εχθρική τοποθεσία στον χάρτη
fr-hint-anti-ship = Κάντε κλικ σε εχθρικό πλοίο στον χάρτη
fr-hint-cap = Κάντε κλικ στο σημείο που πρέπει να κρατηθεί στον χάρτη
fr-none-picked = Δεν επιλέχθηκε στόχος
fr-remove = Αφαίρεση
tk-strike = ΠΛΗΓΜΑ TOMAHAWK
    .facts = Διάταξε πυραύλους κρουζ από τα συνοδά πλοία της ομάδας αεροπλανοφόρου κατά στόχου στον χάρτη, έναντι υλικού
tk-banner = ΠΛΗΓΜΑ TOMAHAWK: κάνε κλικ στον στόχο στον χάρτη
tk-hint = Κάνε κλικ στον χάρτη σε γνωστή εχθρική θέση SAM, αεροδρόμιο, πλοίο, εγκατάσταση ή πυροβολαρχία
tk-missiles = Πύραυλοι
tk-cost = { $cost } υλικό · πρόσκρουση περίπου { $mins } λεπτά μετά τη διαταγή
tk-order = ΔΙΑΤΑΞΕ
fr-open = Τα ανοιχτά σας FRAG: { $count } από { $max }
fr-targets = Στόχοι: { $count }
fr-frag = FRAG
    .facts = Βάλτε την αποστολή στον πίνακα. Εσείς, άλλοι παίκτες ή η ΤΝ μπορείτε να την πετάξετε
fr-cancel-frag = ΑΚΥΡΩΣΗ FRAG
