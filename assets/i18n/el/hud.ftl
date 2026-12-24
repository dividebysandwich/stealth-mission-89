# Τα μηνύματα του παιχνιδιού στο HUD και στα 2D επίπεδα της πτήσης (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). Το HUD τα σχεδιάζει με κεφαλαία χωρίς τόνους· οι όροι
# της αβιονικής (CCIP, THR, KM, MAX...) μένουν στα αγγλικά.

hud-no-ejection-seat = ΧΩΡΙΣ ΚΑΘΙΣΜΑ ΕΚΤΙΝΑΞΗΣ
hud-catapult-power = ΠΛΗΡΗΣ ΙΣΧΥΣ ΓΙΑ ΕΚΤΟΞΕΥΣΗ
hud-catapult-wait = ΑΝΑΜΟΝΗ ΓΙΑ ΚΑΤΑΠΕΛΤΗ
hud-waypoint-reached = Το waypoint { $waypoint } επιτεύχθηκε
hud-crew-landing = Πιλότος: προσέγγιση για προσγείωση
hud-crew-takeoff = Πιλότος: απογείωση
hud-select-camera = ΕΠΙΛΟΓΗ ΚΑΜΕΡΑΣ
hud-open-bay = ΑΝΟΙΞΤΕ ΤΟ ΚΑΜΠΑΡΤΙΝΟ
hud-camera-page = ΣΕΛΙΔΑ { $page }
hud-target-in-view-shoot = ΣΤΟΧΟΣ ΣΤΟ ΟΠΤΙΚΟ ΠΕΔΙΟ - ΦΩΤΟΓΡΑΦΙΑ
hud-target-in-view = ΣΤΟΧΟΣ ΣΤΟ ΟΠΤΙΚΟ ΠΕΔΙΟ
hud-aim-at-target = ΣΗΜΑΔΕΨΤΕ ΤΟΝ ΣΤΟΧΟ
hud-photo = ΦΩΤΟ { $state }
hud-rearmed = Επανοπλίστηκε και ανεφοδιάστηκε
hud-jett-select = Επιλέξτε σταθμό για απόρριψη
hud-jettisoned = Σταθμός { $station } απορρίφθηκε
hud-jett-off = Επιλεκτική απόρριψη ανενεργή
hud-jett-station = Απόρριψη: σταθμός { $station } { $store }
hud-iff = Ερώτηση IFF
hud-observing = Παρατήρηση - τερματίστε την αποστολή από το μενού
hud-landed-rearm = Προσγειωθήκατε - επανοπλίστε ή τερματίστε την εξόρμηση
hud-divert-accept = Εκτροπή: { $title } - { $key } για αποδοχή
hud-objective-achieved = Ο στόχος επιτεύχθηκε

## Οθόνη τέλους αποστολής

end-accomplished = επιτεύχθηκε
end-not-accomplished = δεν επιτεύχθηκε
end-primary = Κύριος στόχος: { $result }
end-secondary = Δευτερεύων στόχος: { $result }
end-kills = Καταρρίψεις: { $air } αεροσκάφη, { $ground } στόχοι εδάφους
end-time = Διάρκεια αποστολής { $time }
end-damage = Ζημιές: { $hits } πλήγματα
end-training = Αποστολή εκπαίδευσης

## Το πάνελ του καταρριφθέντος πιλότου

csar-flare = ΦΩΤΟΒΟΛΙΔΑ ΣΗΜΑΤΟΣ
csar-faster = ΠΙΟ ΓΡΗΓΟΡΑ
csar-normal = ΚΑΝΟΝΙΚΟΣ ΧΡΟΝΟΣ
csar-skip = ΠΑΡΑΛΕΙΨΗ ΔΙΑΣΩΣΗΣ
csar-parachute = ΑΝΟΙΧΤΟ ΑΛΕΞΙΠΤΩΤΟ
csar-on-ground = ΣΤΗ ΓΗ
csar-down = ΚΑΤΩ ΣΕ ΕΧΘΡΙΚΟ ΕΔΑΦΟΣ
csar-pickup = ΔΙΑΣΩΣΗ   UH-60 ΑΠΟ ΠΑΝΩ - ΑΝΑΛΗΨΗ
csar-inbound = ΔΙΑΣΩΣΗ   UH-60 ΣΕ { $km } KM { $direction } - ΠΡΟΣΕΓΓΙΖΕΙ
csar-fire-flare = ΔΙΑΣΩΣΗ   UH-60 ΣΕ { $km } KM { $direction } - ΡΙΞΤΕ ΦΩΤΟΒΟΛΙΔΑ ΟΤΑΝ ΠΛΗΣΙΑΣΕΙ
csar-enemy = ΕΧΘΡΟΣ    { $count } HIND, ΠΛΗΣΙΕΣΤΕΡΟ ΣΕ { $km } KM
csar-flares = ΦΩΤΟΒΟΛΙΔΕΣ   { $count }      ΣΤΗ ΓΗ { $time }

## Ειδοποιήσεις συνεργασίας στο πάνελ (src/player_notices.rs), σημείωση της κονσόλας αεράμυνας

notice-joined = Ο/Η { $pilot } συνδέθηκε
notice-left = Ο/Η { $pilot } αποχώρησε
notice-lost-connection = Ο/Η { $pilot } έχασε τη σύνδεση
st-select-track = Επιλέξτε πρώτα ένα ίχνος
hud-auto-hover = ΑΥΤΟΜΑΤΗ ΑΙΩΡΗΣΗ
hud-auto-start-on = ΑΥΤΟΜΑΤΗ ΕΚΚΙΝΗΣΗ
hud-auto-start-off = ΑΥΤΟΜΑΤΗ ΕΚΚΙΝΗΣΗ ΑΝΕΝΕΡΓΗ
hud-auto-start-done = ΚΙΝΗΤΗΡΕΣ ΣΕ ΛΕΙΤΟΥΡΓΙΑ
hud-hover-too-fast = ΠΟΛΥ ΓΡΗΓΟΡΑ ΓΙΑ ΑΙΩΡΗΣΗ (ΠΑΝΩ ΑΠΟ { $knots } KT)
csar-abort = ΔΙΑΚΟΠΗ
radio-wing-title = ΣΜΗΝΙΑΣ
radio-wing-engage = Χτύπα τον στόχο μου
radio-wing-sams = Χτύπα τα SAM
radio-wing-cover = Κάλυψέ με
radio-wing-rejoin = Επανένωση
radio-wing-rtb = Επιστροφή στη βάση
radio-wing-trail = Σε φάλαγγα
radio-wing-spread = Δίπλα μου
radio-wing-ground = Χτύπα στόχους εδάφους
radio-wing-air = Χτύπα στόχους αέρος
radio-wing-type = Χτύπα αυτόν τον τύπο στόχου
radio-wing-callsign = Δύο
radio-menu-title = ΑΣΥΡΜΑΤΟΣ
radio-station-wingman = Σμηνίας
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Ζήτηση εικόνας
radio-awacs-bogey-dope = Πλησιέστερος εχθρός
radio-awacs-reinforce = Ζήτηση ενισχύσεων
radio-awacs-nearest-base = Πλησιέστερη φίλια βάση
radio-atc-title = ATC
radio-atc-approach = Ζήτηση προσέγγισης
radio-atc-weather = Ζήτηση καιρού
radio-station-ground = Πλήρωμα εδάφους
radio-ground-power = Σύνδεση ρεύματος εδάφους
radio-ground-air = Σύνδεση αέρα εκκίνησης
radio-ground-disconnect = Αποσύνδεση
hud-ground-power = ΕΔΑΦΟΣ: ΡΕΥΜΑ
hud-ground-air = ΕΔΑΦΟΣ: ΑΕΡΑΣ
hud-ground-disconnected = ΕΔΑΦΟΣ: ΑΠΟΣΥΝΔΕΘΗΚΕ
radio-panel-hint = ΑΓΓΙΓΜΑ + ΣΚΑΝΔΑΛΗ, Ή ΜΟΧΛΟΣ: ΠΑΝΩ/ΚΑΤΩ, ΔΕΞΙΑ = ΚΛΗΣΗ, ΑΡΙΣΤΕΡΑ = ΠΙΣΩ
