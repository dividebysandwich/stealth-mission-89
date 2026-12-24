## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Tower
atc-station-ground = { $base } Ground
atc-station-approach = { $base } Approach
atc-station-departure = { $base } Departure
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = angin tenang
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = angin { $from }, { $knots } knot
atc-wind-gusting = angin { $from }, { $knots } knot, hembusan { $gust }
atc-visibility-good = jarak pandang 10 kilometer atau lebih
atc-visibility = jarak pandang { $km } kilometer
# $feet: cloud base.
atc-ceiling = dasar awan { $feet }
atc-sky-clear = langit cerah
atc-field-ifr = lapangan IFR
atc-field-vfr = lapangan VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = di utara
atc-northeast = di timur laut
atc-east = di timur
atc-southeast = di tenggara
atc-south = di selatan
atc-southwest = di barat daya
atc-west = di barat
atc-northwest = di barat laut

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Semua stasiun, { $callsign }, cek radio
atc-request-weather = { $station }, { $callsign }, minta info cuaca
atc-request-approach = { $station }, { $callsign }, minta pendekatan
atc-request-vectors = { $station }, { $callsign }, minta vector
atc-ready-taxi = { $station }, { $callsign }, siap taxi
atc-ready-pad = { $station }, { $callsign }, siap berangkat dari helipad
atc-ready-runway = { $station }, { $callsign }, siap berangkat, landasan { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } mil { $direction }, mendekat
atc-inbound-land = { $station }, { $callsign }, { $miles } mil { $direction }, mendekat untuk mendarat
atc-straight-in = { $station }, { $callsign }, straight-in { $miles } mil, roda turun
atc-initial = { $station }, { $callsign }, initial, landasan { $runway }
atc-base = { $callsign }, base, roda turun
atc-runway-in-sight = { $callsign }, landasan terlihat

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, Anda masih di darat, panggil lagi setelah mengudara
atc-radar-contact = { $callsign }, radar kontak, lanjutkan
atc-vectors = { $callsign }, radar kontak, { $miles } mil { $direction } { $base }, terbang heading { $heading }, lapor pada { $report } mil
atc-taxi = { $callsign }, taxi ke landasan { $runway }, { $wind }
atc-line-up = { $callsign }, landasan { $runway }, line up dan tunggu, ada traffic di final
atc-takeoff-pad = { $callsign }, { $wind }, diizinkan lepas landas
atc-takeoff = { $callsign }, { $wind }, landasan { $runway }, diizinkan lepas landas
atc-frequency-change = { $callsign }, pindah frekuensi disetujui
atc-departed = { $callsign }, radar kontak, naik sesuai flight plan, lanjutkan navigasi sendiri
atc-closed-divert = { $callsign }, { $base } ditutup, divert ke { $divert }, heading { $heading }, { $miles } mil
atc-closed-no-divert = { $callsign }, { $base } ditutup, tidak ada lapangan alternatif, mendarat sesuai pertimbangan Anda
atc-cleared-helipad = { $callsign }, diizinkan mendarat di helipad
atc-expect-gca = { $callsign }, radar kontak, { $miles } mil { $direction }, bersiap GCA landasan { $runway }, terbang heading { $heading }
atc-descend = turun dan pertahankan 2.000
atc-expect-overhead = { $callsign }, radar kontak, { $miles } mil { $direction }, bersiap overhead landasan { $runway }, lapor initial
atc-service-terminated = { $callsign }, layanan radar diakhiri
atc-break = { $callsign }, landasan { $runway }, break di nomor landasan, lapor base, roda turun
atc-break-number-two = { $callsign }, landasan { $runway }, nomor dua, break di nomor landasan, lapor base, roda turun
atc-go-around-gear = { $callsign }, go around, go around, roda Anda masih naik
atc-check-gear = { $callsign }, cek roda turun
atc-missed-approach = { $callsign }, missed approach, terbang heading landasan, naik dan pertahankan 2.000
atc-re-enter = { $callsign }, masuk initial lagi
atc-continue = { $callsign }, lanjutkan, ada traffic di landasan
atc-cleared-land = { $callsign }, { $wind }, landasan { $runway }, diizinkan mendarat
atc-go-around-traffic = { $callsign }, go around, ada traffic di landasan
atc-welcome = { $callsign }, selamat pulang
atc-welcome-taxi = { $callsign }, selamat pulang, taxi ke parkir
atc-turn-right = { $callsign }, belok kanan heading { $heading }
atc-turn-left = { $callsign }, belok kiri heading { $heading }
atc-established = { $callsign }, tepat di jalur, { $miles } mil dari touchdown, roda seharusnya sudah turun, mulai turun di glidepath
atc-too-far = { $callsign }, terlalu jauh dari jalur, naik dan pertahankan 2.000
atc-decision-height = { $callsign }, di decision height, landasan terlihat?
atc-too-low = { $callsign }, terlalu rendah, segera naik

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } mil dari touchdown
atc-on-course = di jalur
atc-slightly-right = sedikit di kanan jalur, belok heading { $heading }
atc-right = di kanan jalur, belok heading { $heading }
atc-slightly-left = sedikit di kiri jalur, belok heading { $heading }
atc-left = di kiri jalur, belok heading { $heading }
atc-on-glidepath = di glidepath
atc-well-above = jauh di atas glidepath
atc-slightly-above = sedikit di atas glidepath
atc-slightly-below = sedikit di bawah glidepath
atc-below = di bawah glidepath, atur laju turun
atc-check-wheels = cek roda turun
atc-continue-traffic = lanjutkan, ada traffic di landasan
atc-cleared-runway = { $wind }, diizinkan mendarat di landasan { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = minta gambaran udara
awacs-request-bogey-dope = bogey dope
awacs-request-support = minta dukungan pesawat tempur
awacs-request-base = minta pangkalan kawan terdekat
awacs-divert = { $callsign }, { $station }, divert: { $mission }, harap konfirmasi
awacs-wilco = { $station }, { $callsign }, wilco, divert sekarang

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = grup bearing { $bearing }, { $miles } mil
awacs-low = rendah
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = hostile
awacs-hostile-helicopters = helikopter hostile
awacs-contacts = { $count } kontak
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = picture clean
awacs-single = satu { $group }
awacs-groups = { $count } grup
awacs-nearest = terdekat, { $group }
awacs-next = berikutnya, { $group }
awacs-third = ketiga, { $group }
awacs-bogey-dope = bogey dope
awacs-clean = clean
awacs-field = pangkalan kawan terdekat { $base }, bearing { $bearing }, { $miles } mil
awacs-deck = geladak kawan terdekat { $base }, bearing { $bearing }, { $miles } mil
awacs-no-field = negatif, tidak ada pangkalan kawan yang buka
awacs-primary-destroyed = efek bagus, sasaran utama hancur
awacs-secondary-destroyed = efek bagus, sasaran sekunder hancur
awacs-splash = diterima, splash one
awacs-splash-clean = splash one, picture clean

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] satu { $aircraft }
        [2] sepasang { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = diterima, { $fighters } lepas landas darurat dari { $base }, { $miles } mil dari Anda
awacs-scrambling = diterima, { $fighters } lepas landas darurat
awacs-committing = diterima, { $fighters } menuju Anda, { $miles } mil lagi
awacs-en-route = bantuan sudah dalam perjalanan
awacs-unable = negatif, tidak ada pesawat tempur tersedia

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles contact, laporkan ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Wave off, wave off.
lso-wave-off-gear = Wave off, wave off. Roda.
lso-wave-off-foul-deck = Wave off, wave off. Geladak belum bebas.
lso-power = Tambah power.
lso-low = Terlalu rendah.
lso-high = Terlalu tinggi.
lso-come-left = Geser kiri.
lso-right-lineup = Kanan, luruskan.
lso-fast = Terlalu cepat.
lso-slow = Terlalu lambat.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = HANCUR
