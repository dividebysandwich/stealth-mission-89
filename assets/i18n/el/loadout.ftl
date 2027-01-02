# Ο επεξεργαστής οπλισμού (src/loadout.rs). Τα ονόματα των όπλων είναι τα πραγματικά, αμετάφραστα.

loadout-none = Κανένα
loadout-briefed = ΟΠΩΣ ΣΤΟ BRIEFING
    .facts = Τα φορτία με τα οποία σχεδιάστηκε η αποστολή
loadout-own = Ο δικός σας οπλισμός: θα ξαναεμφανιστεί στις επόμενες αποστολές αυτού του είδους με αυτό το αεροσκάφος. Το { loadout-briefed } επαναφέρει της αποστολής.
loadout-clear = ΕΚΚΑΘΑΡΙΣΗ
    .facts = Όλα τα σημεία φόρτωσης άδεια
loadout-sync = ΣΥΓΧΡ. ΣΧΗΜΑΤΙΣΜΟΥ
    .facts = Οι υπόλοιποι αυτής της αποστολής που είναι ακόμα στην ενημέρωση παίρνουν αυτό το αεροσκάφος και αυτόν τον οπλισμό
loadout-synced = Αεροσκάφος και οπλισμός από { $name }, τον σχεδιαστή της αποστολής
loadout-done = OK
loadout-no-hardpoints = Κανένα σημείο φόρτωσης
loadout-no-stores = Αυτό το αεροσκάφος δεν φέρει φορτία
loadout-fantasy = Δεν υπάρχει στο πραγματικό αεροσκάφος
loadout-empty = Άδειο
loadout-out-of-stock = Δεν υπάρχει απόθεμα για αυτή την αποστολή
loadout-mirror = Ίδιο και στις δύο πλευρές
    .facts = Φορτώνει και το { $station }
loadout-stores = Φορτία
loadout-stations = Σημεία ανάρτησης
loadout-click-drawing = Ή κάντε κλικ σε σημείο στο σχέδιο
loadout-needs-equipment = Η αποστολή χρειάζεται την κάμερα ή τον ειδικό εξοπλισμό της

## Ο ρόλος κάθε όπλου (τύποι όπλων 0 έως 20)

# AIM-9M Sidewinder
weapon-role-0 = Αέρος-αέρος, καθοδήγηση υπερύθρων, μικρή εμβέλεια
# AIM-120A AMRAAM
weapon-role-1 = Αέρος-αέρος, καθοδήγηση radar, μέση εμβέλεια
# AGM-88A HARM
weapon-role-2 = Αντιραδιοβολιακός πύραυλος: radar και θέσεις SAM
# Penguin 3 ASM
weapon-role-3 = Αντιπλοϊκός πύραυλος
# AGM-84A Harpoon
weapon-role-4 = Αντιπλοϊκός πύραυλος μεγάλης εμβέλειας
# AGM-65 Maverick
weapon-role-5 = Πύραυλος με τηλεοπτική καθοδήγηση: οχήματα, καταφύγια, κτίρια
# GBU-12 Paveway
weapon-role-6 = Βόμβα με καθοδήγηση λέιζερ: ενισχυμένοι στόχοι
# Mk 20 Rockeye
weapon-role-7 = Βόμβα διασποράς: μαλακοί στόχοι και στόχοι περιοχής
# Durandal
weapon-role-8 = Βόμβα καταστροφής διαδρόμου
# Mk 82 LDGP
weapon-role-9 = Βόμβα ελεύθερης πτώσης 500 lb
# Mk 82 Snakeye
weapon-role-10 = Επιβραδυνόμενη βόμβα 500 lb για ρίψεις από χαμηλό ύψος
# Mk 20 Rockeye II
weapon-role-11 = Βόμβα διασποράς: τεθωρακισμένα και στόχοι περιοχής
# Mk 122 Fireye
weapon-role-12 = Εμπρηστική βόμβα
# CBU-72 FAE
weapon-role-13 = Εκρηκτικό καυσίμου-αέρα: στόχοι περιοχής
# Mk 35 incendiary
weapon-role-14 = Εμπρηστική βόμβα διασποράς
# ISCB-1 mines
weapon-role-15 = Νάρκες άρνησης περιοχής
# IR/optical camera
weapon-role-16 = Φωτογραφίες αναγνώρισης του στόχου
# 1900 lb fuel tank
weapon-role-17 = Επιπλέον καύσιμο, μεταφέρεται κατά τη ρίψη
# Special cargo
weapon-role-18 = Εφόδια ή φορτίο για την αποστολή
# 20 mm cannon
weapon-role-19 = Το πυροβόλο (δεν είναι φορτίο)
# AGM-114 Hellfire
weapon-role-20 = Αντιαρματικός πύραυλος με καθοδήγηση λέιζερ: πετά εκεί που κοιτά το targeting pod

## Πώς χρησιμοποιείται κάθε όπλο (εμβέλειες σε km του HUD, ύψη σε πόδια)

employment-0 = Εμβέλεια: 1-12 km, μεγαλύτερη κατά μέτωπο
employment-1 = Εμβέλεια: 1-38 km, μεγαλύτερη κατά μέτωπο
employment-2 =
    Εμβέλεια: 9-50 km
    Εκτόξευση: 5.000-20.000 ft
employment-3 =
    Εμβέλεια: 6-14 km (κλασική καθοδήγηση: 13-14 km)
    Εκτόξευση: 100-500 ft
employment-4 =
    Εμβέλεια: 6-41 km
    Εκτόξευση: 2.000-5.000 ft
employment-5 =
    Εμβέλεια: 5-10 km
    Εκτόξευση: 2.000-5.000 ft
employment-6 =
    Εμβέλεια: από 1,5 km έως 2,5 φορές το ύψος, LOCK σταθερό (14 km από 15.000 ft, 18 km από 25.000 ft)
    Ρίψη: 15.000-25.000 ft
employment-8 =
    Εμβέλεια: 0,9-1,3 km πριν τον διάδρομο
    Ρίψη: 200-500 ft
employment-9 =
    Εμβέλεια: 5-11 km πριν τον στόχο
    Ρίψη: 3.000-20.000 ft
employment-12 =
    Εμβέλεια: 0,9-2,2 km πριν τον στόχο
    Ρίψη: 100-500 ft
employment-16 = Εμβέλεια: φωτογραφίες από 2-8 km (όσο πιο κοντά, τόσο περισσότεροι αντίπαλοι), μύτη προς τον στόχο
employment-18 = Εμβέλεια: ρίψη στο "Drop supplies now", σε απόσταση έως 4 km από τη ζώνη ρίψης
employment-20 =
    Εμβέλεια: 4-8 km
    Εκτόξευση: 2.000-3.000 ft
employment-guided-cluster =
    Εμβέλεια: από 1,5 km έως 2,5 φορές το ύψος, LOCK σταθερό (3,7 km από 3.000 ft, 6 km από 5.000 ft)
    Ρίψη: 3.000-5.000 ft
employment-medium-retarded =
    Εμβέλεια: 1,1-1,6 km πριν τον στόχο
    Ρίψη: 300-1.000 ft
employment-low-retarded =
    Εμβέλεια: 0,9-1,3 km πριν τον στόχο
    Ρίψη: 200-500 ft

## Σημεία φόρτωσης

hardpoint-left-bay = Αριστερός θάλαμος
hardpoint-right-bay = Δεξιός θάλαμος
hardpoint-left-wing-bay = Θάλαμος αριστερής πτέρυγας
hardpoint-right-wing-bay = Θάλαμος δεξιάς πτέρυγας
hardpoint-station-1-left-wingtip = Θέση 1, αριστερό ακροπτερύγιο
hardpoint-station-2-left-outer-wing = Θέση 2, αριστερή πτέρυγα εξωτερικά
hardpoint-station-3-left-wing = Θέση 3, αριστερή πτέρυγα
hardpoint-station-4-left-inner-wing = Θέση 4, αριστερή πτέρυγα εσωτερικά
hardpoint-station-5-centreline = Θέση 5, κεντρική γραμμή
hardpoint-station-6-right-inner-wing = Θέση 6, δεξιά πτέρυγα εσωτερικά
hardpoint-station-7-right-wing = Θέση 7, δεξιά πτέρυγα
hardpoint-station-8-right-outer-wing = Θέση 8, δεξιά πτέρυγα εξωτερικά
hardpoint-station-9-right-wingtip = Θέση 9, δεξί ακροπτερύγιο
hardpoint-station-1-left-wingtip-rail = Θέση 1, ράγα αριστερού ακροπτερυγίου
hardpoint-station-2-left-outer-pylon = Θέση 2, αριστερός εξωτερικός πυλώνας
hardpoint-station-3-left-inner-pylon = Θέση 3, αριστερός εσωτερικός πυλώνας
hardpoint-station-4-right-inner-pylon = Θέση 4, δεξιός εσωτερικός πυλώνας
hardpoint-station-5-right-outer-pylon = Θέση 5, δεξιός εξωτερικός πυλώνας
hardpoint-station-6-right-wingtip-rail = Θέση 6, ράγα δεξιού ακροπτερυγίου
hardpoint-tornado-left-wing-rail = Αριστερή πτέρυγα, ράγα Sidewinder
hardpoint-tornado-left-wing-pylon = Πυλώνας αριστερής πτέρυγας
hardpoint-tornado-left-shoulder-forward = Αριστερός ώμος, εμπρός
hardpoint-tornado-left-shoulder-aft = Αριστερός ώμος, πίσω
hardpoint-tornado-right-shoulder-aft = Δεξιός ώμος, πίσω
hardpoint-tornado-right-shoulder-forward = Δεξιός ώμος, εμπρός
hardpoint-tornado-right-wing-pylon = Πυλώνας δεξιάς πτέρυγας
hardpoint-tornado-right-wing-rail = Δεξιά πτέρυγα, ράγα Sidewinder
hardpoint-a10-1-left-outer-wing = Θέση 1, αριστερή πτέρυγα εξωτερικά
hardpoint-a10-2-left-wing = Θέση 2, αριστερή πτέρυγα
hardpoint-a10-3-left-wing = Θέση 3, αριστερή πτέρυγα
hardpoint-a10-4-left-centre-wing = Θέση 4, αριστερή πτέρυγα κέντρο
hardpoint-a10-5-left-fuselage = Θέση 5, αριστερή άτρακτος
hardpoint-a10-6-centreline = Θέση 6, κεντρική γραμμή
hardpoint-a10-7-right-fuselage = Θέση 7, δεξιά άτρακτος
hardpoint-a10-8-right-centre-wing = Θέση 8, δεξιά πτέρυγα κέντρο
hardpoint-a10-9-right-wing = Θέση 9, δεξιά πτέρυγα
hardpoint-a10-10-right-wing = Θέση 10, δεξιά πτέρυγα
hardpoint-a10-11-right-outer-wing = Θέση 11, δεξιά πτέρυγα εξωτερικά
hardpoint-av8b-1-left-rail = Θέση 1, αριστερή ράγα Sidewinder
hardpoint-av8b-3-left-middle-wing = Θέση 3, αριστερή πτέρυγα, μέση
hardpoint-av8b-4-left-inboard-wing = Θέση 4, αριστερή πτέρυγα, εσωτερική
hardpoint-av8b-6-right-inboard-wing = Θέση 6, δεξιά πτέρυγα, εσωτερική
hardpoint-av8b-7-right-middle-wing = Θέση 7, δεξιά πτέρυγα, μέση
hardpoint-av8b-9-right-rail = Θέση 9, δεξιά ράγα Sidewinder
hardpoint-f22-left-side-bay = Αριστερός πλευρικός θάλαμος (Sidewinder)
hardpoint-f22-left-main-bay = Κύριος θάλαμος, αριστερό μισό
hardpoint-f22-right-main-bay = Κύριος θάλαμος, δεξί μισό
hardpoint-f22-right-side-bay = Δεξιός πλευρικός θάλαμος (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Θέση 4, αριστερός θάλαμος, εξωτερική
hardpoint-f35c-5-left-inner-bay = Θέση 5, αριστερός θάλαμος, εσωτερική (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Θέση 7, δεξιός θάλαμος, εσωτερική (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Θέση 8, δεξιός θάλαμος, εξωτερική
hardpoint-fa18e-8-right-inner-wing = Θέση 8, δεξιά πτέρυγα εσωτερικά
hardpoint-fa18e-10-right-outer-wing = Θέση 10, δεξιά πτέρυγα εξωτερικά
hardpoint-fa18e-11-right-wingtip = Θέση 11, δεξί ακροπτερύγιο
hardpoint-a6-1-left-outer-wing = Θέση 1, αριστερή πτέρυγα εξωτερικά
hardpoint-a6-2-left-inner-wing = Θέση 2, αριστερή πτέρυγα εσωτερικά
hardpoint-a6-4-right-inner-wing = Θέση 4, δεξιά πτέρυγα εσωτερικά
hardpoint-a6-5-right-outer-wing = Θέση 5, δεξιά πτέρυγα εξωτερικά
hardpoint-f14-1a-left-shoulder = Θέση 1A, αριστερή πλευρική ράγα
hardpoint-f14-1b-left-glove = Θέση 1B, αριστερός πυλώνας ρίζας πτέρυγας
hardpoint-f14-2-left-nacelle = Θέση 2, αριστερή άτρακτος κινητήρα
hardpoint-f14-3-left-front-tunnel = Θέση 3, εμπρός τούνελ, αριστερά
hardpoint-f14-4-left-rear-tunnel = Θέση 4, πίσω τούνελ, αριστερά
hardpoint-f14-5-right-rear-tunnel = Θέση 5, πίσω τούνελ, δεξιά
hardpoint-f14-6-right-front-tunnel = Θέση 6, εμπρός τούνελ, δεξιά
hardpoint-f14-7-right-nacelle = Θέση 7, δεξιά άτρακτος κινητήρα
hardpoint-f14-8b-right-glove = Θέση 8B, δεξιός πυλώνας ρίζας πτέρυγας
hardpoint-f14-8a-right-shoulder = Θέση 8A, δεξιά πλευρική ράγα
hardpoint-f111-3a-left-rail = Θέση 3A, αριστερή ράγα Sidewinder
hardpoint-f111-3-left-outer-wing = Θέση 3, αριστερή πτέρυγα εξωτερικά
hardpoint-f111-4-left-inner-wing = Θέση 4, αριστερή πτέρυγα εσωτερικά
hardpoint-f111-5-right-inner-wing = Θέση 5, δεξιά πτέρυγα εσωτερικά
hardpoint-f111-6-right-outer-wing = Θέση 6, δεξιά πτέρυγα εξωτερικά
hardpoint-f111-6a-right-rail = Θέση 6A, δεξιά ράγα Sidewinder
hardpoint-f4-1-left-outboard = Θέση 1, αριστερός εξωτερικός πυλώνας
hardpoint-f4-2a-left-outer-rail = Θέση 2A, αριστερή εξωτερική ράγα Sidewinder
hardpoint-f4-2-left-inboard = Θέση 2, αριστερός εσωτερικός πυλώνας
hardpoint-f4-2b-left-inner-rail = Θέση 2B, αριστερή εσωτερική ράγα Sidewinder
hardpoint-f4-3-left-forward-well = Θέση 3, αριστερή εμπρός υποδοχή Sparrow
hardpoint-f4-4-left-aft-well = Θέση 4, αριστερή πίσω υποδοχή Sparrow
hardpoint-f4-5-centreline = Θέση 5, κεντρική γραμμή
hardpoint-f4-6-right-aft-well = Θέση 6, δεξιά πίσω υποδοχή Sparrow
hardpoint-f4-7-right-forward-well = Θέση 7, δεξιά εμπρός υποδοχή Sparrow
hardpoint-f4-8b-right-inner-rail = Θέση 8B, δεξιά εσωτερική ράγα Sidewinder
hardpoint-f4-8-right-inboard = Θέση 8, δεξιός εσωτερικός πυλώνας
hardpoint-f4-8a-right-outer-rail = Θέση 8A, δεξιά εξωτερική ράγα Sidewinder
hardpoint-f4-9-right-outboard = Θέση 9, δεξιός εξωτερικός πυλώνας
hardpoint-f15e-2a-left-outer-rail = Θέση 2A, αριστερή εξωτερική ράγα πυραύλου
hardpoint-f15e-2-left-wing = Θέση 2, πυλώνας αριστερής πτέρυγας
hardpoint-f15e-2b-left-inner-rail = Θέση 2B, αριστερή εσωτερική ράγα πυραύλου
hardpoint-f15e-lcft-outer = Αριστερή σύμμορφη δεξαμενή, εξωτερική σειρά
hardpoint-f15e-lcft-inner = Αριστερή σύμμορφη δεξαμενή, εσωτερική σειρά
hardpoint-f15e-3c-left-forward-cft = Θέση 3C, αριστερή σύμμορφη δεξαμενή, εμπρός πύραυλος
hardpoint-f15e-4c-left-aft-cft = Θέση 4C, αριστερή σύμμορφη δεξαμενή, πίσω πύραυλος
hardpoint-f15e-7c-right-aft-cft = Θέση 7C, δεξιά σύμμορφη δεξαμενή, πίσω πύραυλος
hardpoint-f15e-6c-right-forward-cft = Θέση 6C, δεξιά σύμμορφη δεξαμενή, εμπρός πύραυλος
hardpoint-f15e-rcft-inner = Δεξιά σύμμορφη δεξαμενή, εσωτερική σειρά
hardpoint-f15e-rcft-outer = Δεξιά σύμμορφη δεξαμενή, εξωτερική σειρά
hardpoint-f15e-8b-right-inner-rail = Θέση 8B, δεξιά εσωτερική ράγα πυραύλου
hardpoint-f15e-8-right-wing = Θέση 8, πυλώνας δεξιάς πτέρυγας
hardpoint-f15e-8a-right-outer-rail = Θέση 8A, δεξιά εξωτερική ράγα πυραύλου
hardpoint-c5-hold = Χώρος φορτίου (παλέτες ρίψης)
hardpoint-ch47-cabin = Καμπίνα (αλεξιπτωτιστές)
weapon-role-21 = Αέρος-αέρος, υπέρυθρη καθοδήγηση, πολύ μικρό βεληνεκές
employment-21 = Βεληνεκές: 1-6 km, μεγαλύτερο κατά μέτωπο
loadout-none-in-stock = (εξαντλημένο)
loadout-empties = Αδειάζει τον σταθμό { $stations } κατά τη φόρτωση
loadout-empties-two = Αδειάζει τους σταθμούς { $first } και { $second } κατά τη φόρτωση
hardpoint-oh58-left-pylon = Αριστερός φορέας όπλων
hardpoint-oh58-right-pylon = Δεξιός φορέας όπλων
hardpoint-mh60r-left-outer = Αριστερός εξωτερικός σταθμός (εκτοξευτής Hellfire)
hardpoint-mh60r-left-inner = Αριστερός εσωτερικός σταθμός
hardpoint-mh60r-right-inner = Δεξιός εσωτερικός σταθμός
hardpoint-typhoon-5-left-front-fuselage = Θέση 5, αριστερή άτρακτος, εμπρός
hardpoint-typhoon-6-left-rear-fuselage = Θέση 6, αριστερή άτρακτος, πίσω
hardpoint-typhoon-7-centreline = Θέση 7, κεντρική γραμμή
hardpoint-typhoon-8-right-rear-fuselage = Θέση 8, δεξιά άτρακτος, πίσω
hardpoint-typhoon-9-right-front-fuselage = Θέση 9, δεξιά άτρακτος, εμπρός
hardpoint-typhoon-10-right-inner-wing = Θέση 10, δεξιά πτέρυγα εσωτερικά
hardpoint-typhoon-11-right-wing = Θέση 11, δεξιά πτέρυγα
hardpoint-typhoon-12-right-wing = Θέση 12, δεξιά πτέρυγα
hardpoint-typhoon-13-right-outer-wing = Θέση 13, δεξιά πτέρυγα εξωτερικά
weapon-role-22 = Κάψουλα πολυβόλου: πυροβολεί όπως το κανόνι, κατά μήκος της μύτης
employment-22 = Βεληνεκές: έως 1,5 km, 500 βολές ανά κάψουλα
weapon-role-23 = Όπλο με αισθητήρα πυροδότησης: σαράντα skeet βάλλουν προς τα κάτω στα οχήματα
employment-23 =
    Κατευθύνεται στο σημείο που σημάνθηκε με το λοβό στόχευσης κατά την απελευθέρωση
    Απελευθέρωση: πάνω από το ύψος διασποράς της σελίδας SMS (500-3.000 ft)
weapon-role-24 = Ελαφριά τορπίλη: πέφτει με αλεξίπτωτο, ερευνά κάτω από το νερό και κατευθύνεται σε υποβρύχιο
employment-24 =
    Προγραμματίζεται στη σελίδα WPN του χειριστή αισθητήρων: πορεία, καθυστέρηση ενεργοποίησης, μοτίβο έρευνας
    Απελευθέρωση: πάνω από νερό, κάτω από 300 ft και 100 kt
weapon-role-25 = Πύραυλος κρούσης επίγειων στόχων από απόσταση: πετά ως τον στόχο και μετά ο πιλότος τον κατευθύνει από την εικόνα του αναζητητή
employment-25 =
    Προγραμματίζεται στη σελίδα SLAM: ύψος πλεύσης, απόσταση ενεργοποίησης αναζητητή, κύριος ή δευτερεύων στόχος
    Εμβέλεια: έως 250 km, τέσσερις στον αέρα ταυτόχρονα
weapon-role-26 = Ολισθαίνουσα βόμβα: ολισθαίνει στο ορισμένο σημείο· η εμβέλεια αυξάνεται με το ύψος και την ταχύτητα ρίψης
employment-26 =
    Στοχεύει το σημείο του λοβού ή το κλείδωμα εδάφους, αλλιώς τον κύριο στόχο
    Εμβέλεια: περίπου 20 km χαμηλά, έως 130 km από ψηλά· η αεράμυνα μπορεί να την καταρρίψει
weapon-role-27 = Δόλωμα αέρος: πετά με την υπογραφή αεροσκάφους μέσα στην αεράμυνα και τραβά τους πυραύλους της
employment-27 =
    Πετά στο ορισμένο σημείο και μετά ευθεία έως 10 λεπτά
    Ακίνδυνο για στόχους
weapon-role-28 = Αλεξιπτωτιστές: ομάδα στρατιωτών που ρίχνεται πάνω από τόπο που καταλαμβάνουν
employment-28 =
    Από τις πόρτες του C-5 (δύο ομάδες) ή τη ράμπα του CH-47 (μία ομάδα) πάνω από τη ζώνη ρίψης
    Άλμα από 500 έως 1500 ft πάνω από το έδαφος, κάτω από 150 kt· οι περισσότεροι πρέπει να προσγειωθούν στη ζώνη
weapon-role-29 = Τακτικός λοβός παρεμβολών: περιορίζει τα ραντάρ που παρεμβάλλει στην εμβέλεια διάτρησής τους
employment-29 =
    Ρυθμίζεται στη σελίδα JAM: ένα ραντάρ ή τομέας ανά λοβό, ενεργό ή ανενεργό
    Η παρεμβολή σε κάνει ορατό από πιο μακριά
weapon-role-30 = Διανομέας προσβολής αεροδρομίων: απλώνει βομβίδια κρατήρων και αντιαρματικές νάρκες με αλεξίπτωτα σε λωρίδα 500 m
employment-30 =
    Μένει στον πυλώνα και ρίχνει για δύο δευτερόλεπτα· πετάξτε οριζόντια και χαμηλά πάνω από τον στόχο
    Από όχι ψηλότερα από 1000 ft πάνω από το έδαφος· τρεις κρατήρες κλείνουν έναν διάδρομο, οι νάρκες περιμένουν οχήματα
weapon-role-31 = Μη κατευθυνόμενες ρουκέτες 70 mm σε εκτοξευτή: ανά ζεύγη ή ριπές κατά οχημάτων και στρατευμάτων σε ανοιχτό πεδίο
employment-31 =
    Σκοπεύστε με το στόχαστρο ρουκετών (CCIP): δείχνει πού πέφτει μια ρουκέτα που βάλλεται τώρα
    Πατήστε για ζεύγος, κρατήστε για ριπή· καλύτερα από ήπια εφόρμηση εντός 4 km
weapon-role-32 = Ρουκέτες 70 mm με καθοδήγηση λέιζερ: η καθεμία κατευθύνεται στο σημείο λέιζερ της ατράκτου σκόπευσης
employment-32 =
    Στρέψτε την άτρακτο σκόπευσης στον στόχο και βάλτε κατά τον άξονα· στρίβουν προς το σημείο
    Έως 6 km· κρατήστε την άτρακτο στον στόχο μέχρι την πρόσκρουση
weapon-role-33 = Βόμβα ελεύθερης πτώσης 1000 lb
weapon-role-34 = Βόμβα ελεύθερης πτώσης 2000 lb
weapon-role-35 = Αντιραδιοβολιακός πύραυλος: radar και θέσεις SAM, σε μικρή απόσταση
employment-35 =
    Εμβέλεια: 9-20 km
    Εκτόξευση: 3.000-10.000 ft
weapon-role-36 = Μη κατευθυνόμενες ρουκέτες 127 mm σε εκτοξευτή: ανά ζεύγη ή ριπές κατά οχημάτων και στρατευμάτων σε ανοιχτό πεδίο
employment-36 =
    Σκοπεύστε με το στόχαστρο ρουκετών (CCIP): δείχνει πού πέφτει μια ρουκέτα που βάλλεται τώρα
    Πατήστε για ζεύγος, κρατήστε για ριπή· καλύτερα από ήπια εφόρμηση εντός 6 km
weapon-role-37 = Αντιραδιοβολιακός πύραυλος από Sidewinder: radar και θέσεις SAM, από ελικόπτερο ή χαμηλό ύψος
employment-37 =
    Εμβέλεια: 1-10 km
    Κάτω από 1.000 ft ανεβαίνει και εφορμά στο radar από ψηλά
# AIM-54C Phoenix
weapon-role-38 = Αέρος-αέρος, καθοδήγηση radar, μεγάλη εμβέλεια: έως έξι στόχοι ταυτόχρονα
employment-38 =
    Εμβέλεια: 2-76 km, μεγαλύτερη κατά μέτωπο
    Το radar τον καθοδηγεί στο ίχνος του· η δική του κεφαλή από 10 nmi (PH ACT: από τη ράγα)
# AIM-7M Sparrow
weapon-role-39 = Αέρος-αέρος, ημιενεργή καθοδήγηση radar, μέση εμβέλεια
employment-39 =
    Εμβέλεια: 1-31 km, μεγαλύτερη κατά μέτωπο
    Κρατήστε την παρακολούθηση μεμονωμένου στόχου του radar ως την πρόσκρουση
# AIM-174B
weapon-role-40 = Αέρος-αέρος, καθοδήγηση radar, μεγάλη εμβέλεια
employment-40 = Εμβέλεια: 3-112 km, μεγαλύτερη κατά μέτωπο
# ALARM
weapon-role-41 = Αντιραδιοβολιακός πύραυλος με λειτουργία αναμονής: radar και θέσεις SAM
employment-41 =
    Βεληνεκές: 9-32 km σε κλειδωμένο radar
    Αλλιώς ανεβαίνει πάνω από το σημείο, κρέμεται 30 s από το αλεξίπτωτό του και εφορμά σε radar που ανάβει από κάτω
# MICA IR
weapon-role-42 = Αέρος-αέρος, καθοδήγηση υπερύθρων, μέση εμβέλεια
employment-42 = Εμβέλεια: 1-22 km, μεγαλύτερη κατά μέτωπο
# MICA EM
weapon-role-43 = Αέρος-αέρος, καθοδήγηση radar, μέση εμβέλεια
employment-43 = Εμβέλεια: 1-36 km, μεγαλύτερη κατά μέτωπο
# AASM Hammer
weapon-role-44 = Ολισθαίνουσα βόμβα: ολισθαίνει στο ορισμένο σημείο· η εμβέλεια αυξάνεται με το ύψος και την ταχύτητα ρίψης
employment-44 =
    Στοχεύει το σημείο του λοβού ή το κλείδωμα εδάφους, αλλιώς τον κύριο στόχο
    Εμβέλεια: περίπου 14 km χαμηλά, έως 55 km από ψηλά· η αεράμυνα μπορεί να την καταρρίψει
# Meteor
weapon-role-45 = Αέρος-αέρος, καθοδήγηση radar, μεγάλη εμβέλεια
employment-45 = Εμβέλεια: 1-72 km, μεγαλύτερη κατά μέτωπο
# ASRAAM
weapon-role-46 = Αέρος-αέρος, καθοδήγηση υπερύθρων, μικρή εμβέλεια
employment-46 = Εμβέλεια: 1-27 km, μεγαλύτερη κατά μέτωπο
loadout-wingmen = ΣΜΗΝΙΕΣ
    .facts = 1 έως 3 σμηνίες ΤΝ στο ίδιο αεροσκάφος με τον ίδιο οπλισμό απογειώνονται κλιμακωτά μαζί σου (ή σε ακολουθούν στον αέρα) και πετούν σε σχηματισμό V· το μενού ασυρμάτου ({ KEY("RadioMenu") }) τους δίνει εντολές

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Συλλογή πληροφοριών για στόχο που παρακολουθείται με DLIR
employment-sigint =
    Επιλέξτε SIGINT POD· το Enter ανοίγει και κλείνει τη συλλογή.
    Ανοίξτε την αποθήκη και κρατήστε τον στόχο αναγνώρισης κλειδωμένο στο DLIR, εντός εμβέλειας συλλογής.
    Κάλυψη, μνήμη, χαμένη παρακολούθηση, καιρός και κλειστές θύρες διακόπτουν τη συλλογή· η πρόοδος κρατιέται για κάθε στόχο.
    Η απαιτούμενη εμβέλεια και ο χρόνος εξαρτώνται από τη δυσκολία· η πρόοδος φαίνεται στη μεσαία MFD.
