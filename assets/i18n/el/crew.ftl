## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Πλήρωμα
crew-name-pilot = Πιλότος
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Πυροβολητής

## The menu's lines: what the player says

radio-crew-route = Διαδρομή...
radio-crew-altitude = Ύψος...
radio-crew-pattern = Τρόπος επίθεσης...
radio-crew-next-waypoint = Επόμενο waypoint
radio-crew-prev-waypoint = Προηγούμενο waypoint
radio-crew-direct-primary = Κατευθείαν στον κύριο στόχο
radio-crew-direct-secondary = Κατευθείαν στον δευτερεύοντα στόχο
radio-crew-home = Πήγαινέ μας πίσω στη βάση
radio-crew-orbit = Κάνε κύκλους εδώ
radio-crew-noe = Κατέβασέ μας σε NOE
radio-crew-low = Πήγαινε χαμηλά
radio-crew-medium = Πήγαινε σε μέσο ύψος
radio-crew-high = Πήγαινε ψηλά
radio-crew-level = Οριζόντια επίθεση
radio-crew-dive = Επίθεση με βύθιση
radio-crew-popup = Επίθεση pop-up
radio-crew-laydown = Επίθεση laydown
radio-crew-loft = Επίθεση loft
radio-crew-abort = Ματαίωσε την επίθεση
radio-crew-attack-primary = Χτύπα τον κύριο στόχο
radio-crew-attack-secondary = Χτύπα τον δευτερεύοντα στόχο
radio-crew-engage-air = Χτύπα την πλησιέστερη εναέρια απειλή
radio-crew-engage-ground = Χτύπα την πλησιέστερη απειλή εδάφους
radio-crew-hold-fire = Παύσατε πυρ
radio-crew-resume = Συνέχισε

## The AI pilot's answers and calls

crew-ack-waypoint = Ελήφθη, πορεία προς το waypoint { $waypoint }
crew-ack-direct-primary = Ελήφθη, κατευθείαν στον κύριο στόχο
crew-ack-direct-secondary = Ελήφθη, κατευθείαν στον δευτερεύοντα στόχο
crew-ack-home = Ελήφθη, πορεία για τη βάση
crew-ack-orbit = Ελήφθη, κάνω κύκλους εδώ
crew-ack-noe = Ελήφθη, κατεβαίνουμε ξυστά στο έδαφος
crew-ack-low = Ελήφθη, πάω χαμηλά
crew-ack-medium = Ελήφθη, ανεβαίνω σε μέσο ύψος
crew-ack-high = Ελήφθη, πάω ψηλά
crew-ack-level = Ελήφθη, οριζόντια επίθεση
crew-ack-dive = Ελήφθη, θα του πάμε με βύθιση
crew-ack-popup = Ελήφθη, επίθεση pop-up
crew-ack-laydown = Ελήφθη, laydown σε χαμηλό ύψος
crew-ack-loft = Ελήφθη, θα ρίξουμε με loft
crew-ack-abort = Ελήφθη, απεμπλοκή από τον στόχο, πίσω στη διαδρομή
crew-ack-resume = Ελήφθη, συνεχίζω
crew-unable-no-point = Αδύνατον, δεν υπάρχει τέτοιο σημείο στη διαδρομή
crew-unable-no-attack = Δεν υπάρχει επίθεση σε εξέλιξη
crew-say-reached = Waypoint { $waypoint }, συνεχίζω στη διαδρομή
crew-say-taking-off = Απογειώνομαι
crew-say-landing = Προσέγγιση για προσγείωση
crew-say-run-in = Σε πορεία βολής προς τον στόχο
crew-say-bombs-away = Βόμβες έφυγαν
crew-say-shrike-away = Shrike έφυγε
crew-say-again = Χωρίς άφεση, ξαναγυρίζω
crew-say-off-target = Απεμπλοκή από τον στόχο, πίσω στη διαδρομή
crew-say-target-destroyed = Στόχος καταστράφηκε, πίσω στη διαδρομή
crew-say-engaging = Εμπλέκω τον εχθρό
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Πύραυλος, σπάω αριστερά
crew-say-break-right = Πύραυλος, σπάω δεξιά
crew-say-rolling-in = Μπαίνω για επίθεση
crew-say-popping-up = Τραβάω για pop-up
crew-say-pulling-up = Τραβάω πάνω

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Ελήφθη, δουλεύω τον κύριο στόχο
crew-ack-attack-secondary = Ελήφθη, δουλεύω τον δευτερεύοντα στόχο
crew-ack-engage-air = Ελήφθη, εχθρός ώρα { $clock }, { $miles } μίλια
crew-ack-engage-ground = Ελήφθη, απειλή ώρα { $clock }, { $miles } μίλια
crew-ack-hold-fire = Παύω πυρ
crew-unable-primary-done = Ο κύριος στόχος τελείωσε
crew-unable-secondary-done = Ο δευτερεύων στόχος τελείωσε
crew-unable-no-bandit = Κανένας εχθρός στην οθόνη
crew-unable-no-threat = Καμία απειλή εδάφους σε οπτική επαφή
crew-say-designated = Στόχος σημάνθηκε, ώρα { $clock }, { $miles } μίλια
crew-say-locked = Εγκλωβίστηκε, ώρα { $clock }, { $miles } μίλια
crew-say-primary-destroyed = Κύριος στόχος καταστράφηκε
crew-say-secondary-destroyed = Δευτερεύων στόχος καταστράφηκε
crew-say-splash = Splash one
crew-say-threat-destroyed = Στόχος καταστράφηκε
crew-say-good-kill = Καλή κατάρριψη
crew-say-good-hits = Καλά πλήγματα
wing-say-splash = Splash one, ωραία βολή, αρχηγέ
wing-say-good-hits = Καλά πλήγματα, αρχηγέ
crew-say-resuming = Συνεχίζω
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Εκτός ορίων gimbal, γύρνα το αριστερά
crew-say-bandit = Εχθρός, ώρα { $clock }, { $miles } μίλια
crew-say-spike = Spike, { $label }, ώρα { $clock }
crew-say-launch = Εκτόξευση, ώρα { $clock }
crew-say-contact = Επαφή, ώρα { $clock }, { $miles } μίλια, ερωτώ IFF
crew-say-friendly = Το IFF λέει φίλιος, τον αφήνω
