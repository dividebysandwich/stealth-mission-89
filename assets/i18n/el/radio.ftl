## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = Πύργος { $base }
atc-station-ground = Έδαφος { $base }
atc-station-approach = Προσέγγιση { $base }
atc-station-departure = Αναχώρηση { $base }
atc-station-gca = GCA { $base }

## Wind, weather and directions (parts of other calls)

atc-wind-calm = άνεμος: νηνεμία
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = άνεμος { $from }, ένταση { $knots }
atc-wind-gusting = άνεμος { $from }, ένταση { $knots }, ριπές { $gust }
atc-visibility-good = ορατότητα 10 χιλιόμετρα και άνω
atc-visibility = ορατότητα { $km } { $km ->
        [one] χιλιόμετρο
       *[other] χιλιόμετρα
    }
# $feet: cloud base.
atc-ceiling = βάση νεφών { $feet }
atc-sky-clear = ουρανός καθαρός
atc-field-ifr = συνθήκες IFR στο αεροδρόμιο
atc-field-vfr = συνθήκες VFR στο αεροδρόμιο
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = βόρεια
atc-northeast = βορειοανατολικά
atc-east = ανατολικά
atc-southeast = νοτιοανατολικά
atc-south = νότια
atc-southwest = νοτιοδυτικά
atc-west = δυτικά
atc-northwest = βορειοδυτικά

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Οποιοσδήποτε σταθμός, { $callsign }, δοκιμή ασυρμάτου
atc-request-weather = { $station }, { $callsign }, ζητώ καιρό
atc-request-approach = { $station }, { $callsign }, ζητώ προσέγγιση
atc-request-vectors = { $station }, { $callsign }, ζητώ vectors
atc-ready-taxi = { $station }, { $callsign }, έτοιμος για τροχοδρόμηση
atc-ready-pad = { $station }, { $callsign }, έτοιμος για απογείωση από το ελικοδρόμιο
atc-ready-runway = { $station }, { $callsign }, έτοιμος για απογείωση, διάδρομος { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] μίλι
       *[other] μίλια
    } { $direction }, εισερχόμενος
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] μίλι
       *[other] μίλια
    } { $direction }, εισερχόμενος για προσγείωση
atc-straight-in = { $station }, { $callsign }, απευθείας τελικός, { $miles } { $miles ->
        [one] μίλι
       *[other] μίλια
    }, σκέλη κάτω
atc-initial = { $station }, { $callsign }, initial, διάδρομος { $runway }
atc-base = { $callsign }, στο base, σκέλη κάτω
atc-runway-in-sight = { $callsign }, διάδρομος σε οπτική επαφή

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, είστε στο έδαφος, καλέστε ξανά όταν απογειωθείτε
atc-radar-contact = { $callsign }, επαφή radar, συνεχίστε
atc-vectors = { $callsign }, επαφή radar, { $miles } { $miles ->
        [one] μίλι
       *[other] μίλια
    } { $direction } της βάσης { $base }, πορεία { $heading }, αναφέρατε { $report ->
        [one] στο { $report } μίλι
       *[other] στα { $report } μίλια
    }
atc-taxi = { $callsign }, τροχοδρομήστε στον διάδρομο { $runway }, { $wind }
atc-line-up = { $callsign }, διάδρομος { $runway }, ευθυγραμμιστείτε και περιμένετε, κίνηση στον τελικό
atc-takeoff-pad = { $callsign }, { $wind }, ελεύθερος για απογείωση
atc-takeoff = { $callsign }, { $wind }, διάδρομος { $runway }, ελεύθερος για απογείωση
atc-frequency-change = { $callsign }, εγκρίνεται αλλαγή συχνότητας
atc-departed = { $callsign }, επαφή radar, ανεβείτε σύμφωνα με το σχέδιο πτήσης, συνεχίστε με δική σας ναυτιλία
atc-closed-divert = { $callsign }, η βάση { $base } είναι κλειστή, εκτραπείτε στη βάση { $divert }, πορεία { $heading }, { $miles } { $miles ->
        [one] μίλι
       *[other] μίλια
    }
atc-closed-no-divert = { $callsign }, η βάση { $base } είναι κλειστή, δεν υπάρχει εναλλακτικό αεροδρόμιο, προσγειωθείτε κατά την κρίση σας
atc-cleared-helipad = { $callsign }, ελεύθερος για προσγείωση στο ελικοδρόμιο
atc-expect-gca = { $callsign }, επαφή radar, { $miles } { $miles ->
        [one] μίλι
       *[other] μίλια
    } { $direction }, αναμένετε GCA στον διάδρομο { $runway }, πορεία { $heading }
atc-descend = κατεβείτε και διατηρήστε 2.000
atc-expect-overhead = { $callsign }, επαφή radar, { $miles } { $miles ->
        [one] μίλι
       *[other] μίλια
    } { $direction }, αναμένετε προσέγγιση overhead, διάδρομος { $runway }, αναφέρατε initial
atc-service-terminated = { $callsign }, τέλος υπηρεσίας radar
atc-break = { $callsign }, διάδρομος { $runway }, break στο κατώφλι, αναφέρατε base, σκέλη κάτω
atc-break-number-two = { $callsign }, διάδρομος { $runway }, είστε νούμερο δύο, break στο κατώφλι, αναφέρατε base, σκέλη κάτω
atc-go-around-gear = { $callsign }, επανακυκλώστε, επανακυκλώστε, τα σκέλη σας είναι μαζεμένα
atc-check-gear = { $callsign }, ελέγξτε σκέλη κάτω
atc-missed-approach = { $callsign }, αποτυχημένη προσέγγιση, πορεία διαδρόμου, ανεβείτε και διατηρήστε 2.000
atc-re-enter = { $callsign }, επανέλθετε στο initial
atc-continue = { $callsign }, συνεχίστε, κίνηση στον διάδρομο
atc-cleared-land = { $callsign }, { $wind }, διάδρομος { $runway }, ελεύθερος για προσγείωση
atc-go-around-traffic = { $callsign }, επανακυκλώστε, κίνηση στον διάδρομο
atc-welcome = { $callsign }, καλώς ήρθατε πίσω
atc-welcome-taxi = { $callsign }, καλώς ήρθατε πίσω, τροχοδρομήστε στο δάπεδο στάθμευσης
atc-turn-right = { $callsign }, στρίψτε δεξιά, πορεία { $heading }
atc-turn-left = { $callsign }, στρίψτε αριστερά, πορεία { $heading }
atc-established = { $callsign }, στην πορεία, { $miles } { $miles ->
        [one] μίλι
       *[other] μίλια
    } από το σημείο επαφής, οι τροχοί πρέπει να είναι κάτω, αρχίστε κάθοδο στο ίχνος καθόδου
atc-too-far = { $callsign }, πολύ εκτός πορείας, ανεβείτε και διατηρήστε 2.000
atc-decision-height = { $callsign }, στο ύψος απόφασης, έχετε τον διάδρομο σε οπτική επαφή;
atc-too-low = { $callsign }, πολύ χαμηλά, ανεβείτε αμέσως

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] μίλι
       *[other] μίλια
    } από το σημείο επαφής
atc-on-course = στην πορεία
atc-slightly-right = ελαφρώς δεξιά της πορείας, στρίψτε στην πορεία { $heading }
atc-right = δεξιά της πορείας, στρίψτε στην πορεία { $heading }
atc-slightly-left = ελαφρώς αριστερά της πορείας, στρίψτε στην πορεία { $heading }
atc-left = αριστερά της πορείας, στρίψτε στην πορεία { $heading }
atc-on-glidepath = στο ίχνος καθόδου
atc-well-above = πολύ πάνω από το ίχνος καθόδου
atc-slightly-above = ελαφρώς πάνω από το ίχνος καθόδου
atc-slightly-below = ελαφρώς κάτω από το ίχνος καθόδου
atc-below = κάτω από το ίχνος καθόδου, διορθώστε τον ρυθμό καθόδου
atc-check-wheels = ελέγξτε τροχούς κάτω
atc-continue-traffic = συνεχίστε, κίνηση στον διάδρομο
atc-cleared-runway = { $wind }, ελεύθερος για προσγείωση, διάδρομος { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = ζητώ εικόνα
awacs-request-bogey-dope = bogey dope
awacs-request-support = ζητώ υποστήριξη μαχητικών
awacs-request-base = ζητώ το πλησιέστερο φίλιο αεροδρόμιο
awacs-divert = { $callsign }, { $station }, εκτροπή: { $mission }, πώς λάβατε
awacs-wilco = { $station }, { $callsign }, wilco, εκτρέπομαι

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = ομάδα, διόπτευση { $bearing }, { $miles } { $miles ->
        [one] μίλι
       *[other] μίλια
    }
awacs-low = χαμηλά
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = εχθρική
awacs-hostile-helicopters = εχθρικά ελικόπτερα
awacs-contacts = { $count } { $count ->
        [one] επαφή
       *[other] επαφές
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = εικόνα καθαρή
awacs-single = μοναδική { $group }
awacs-groups = { $count } { $count ->
        [one] ομάδα
       *[other] ομάδες
    }
awacs-nearest = πλησιέστερη { $group }
awacs-next = επόμενη { $group }
awacs-third = τρίτη { $group }
awacs-bogey-dope = bogey dope
awacs-clean = καθαρά
awacs-field = πλησιέστερο φίλιο αεροδρόμιο { $base }, διόπτευση { $bearing }, { $miles } { $miles ->
        [one] μίλι
       *[other] μίλια
    }
awacs-deck = πλησιέστερο φίλιο κατάστρωμα { $base }, διόπτευση { $bearing }, { $miles } { $miles ->
        [one] μίλι
       *[other] μίλια
    }
awacs-no-field = αρνητικό, κανένα φίλιο αεροδρόμιο ανοιχτό
awacs-primary-destroyed = καλό αποτέλεσμα, ο κύριος στόχος καταστράφηκε
awacs-secondary-destroyed = καλό αποτέλεσμα, ο δευτερεύων στόχος καταστράφηκε
awacs-splash = ελήφθη, splash one
awacs-splash-clean = splash one, εικόνα καθαρή

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] ένα { $aircraft }
        [2] ένα ζεύγος { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = ελήφθη, σηκώνουμε { $fighters } από τη βάση { $base }, { $miles } { $miles ->
        [one] μίλι
       *[other] μίλια
    } από εσάς
awacs-scrambling = ελήφθη, σηκώνουμε { $fighters }
awacs-committing = ελήφθη, στέλνουμε προς εσάς { $fighters }, απόσταση { $miles } { $miles ->
        [one] μίλι
       *[other] μίλια
    }
awacs-en-route = η βοήθεια είναι ήδη καθ' οδόν
awacs-unable = αρνητικό, δεν υπάρχουν διαθέσιμα μαχητικά

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles σε επαφή, δώσε ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Wave off, wave off.
lso-wave-off-gear = Wave off, wave off. Σκέλη.
lso-wave-off-foul-deck = Wave off, wave off. Κατάστρωμα κατειλημμένο.
lso-power = Ισχύ.
lso-low = Είσαι χαμηλά.
lso-high = Είσαι ψηλά.
lso-come-left = Έλα αριστερά.
lso-right-lineup = Δεξιά για ευθυγράμμιση.
lso-fast = Πας γρήγορα.
lso-slow = Πας αργά.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = ΚΑΤΑΣΤΡΟΦΗ
