## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Awak
crew-name-pilot = Pilot
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Penembak

## The menu's lines: what the player says

radio-crew-route = Rute...
radio-crew-altitude = Ketinggian...
radio-crew-pattern = Pola serangan...
radio-crew-next-waypoint = Waypoint berikutnya
radio-crew-prev-waypoint = Waypoint sebelumnya
radio-crew-direct-primary = Langsung ke sasaran utama
radio-crew-direct-secondary = Langsung ke sasaran sekunder
radio-crew-home = Bawa kita pulang
radio-crew-orbit = Berputar di sini
radio-crew-noe = Turun ke NOE
radio-crew-low = Terbang rendah
radio-crew-medium = Ke ketinggian menengah
radio-crew-high = Terbang tinggi
radio-crew-level = Serangan mendatar
radio-crew-dive = Serangan menukik
radio-crew-popup = Serangan pop-up
radio-crew-laydown = Serangan laydown
radio-crew-loft = Serangan loft
radio-crew-abort = Batalkan serangan
radio-crew-attack-primary = Serang sasaran utama
radio-crew-attack-secondary = Serang sasaran sekunder
radio-crew-engage-air = Serang ancaman udara terdekat
radio-crew-engage-ground = Serang ancaman darat terdekat
radio-crew-hold-fire = Tahan tembakan
radio-crew-resume = Lanjutkan

## The AI pilot's answers and calls

crew-ack-waypoint = Diterima, menuju waypoint { $waypoint }
crew-ack-direct-primary = Diterima, langsung ke sasaran utama
crew-ack-direct-secondary = Diterima, langsung ke sasaran sekunder
crew-ack-home = Diterima, kita pulang
crew-ack-orbit = Diterima, berputar di sini
crew-ack-noe = Diterima, turun serendah mungkin
crew-ack-low = Diterima, terbang rendah
crew-ack-medium = Diterima, naik ke ketinggian menengah
crew-ack-high = Diterima, terbang tinggi
crew-ack-level = Diterima, serangan mendatar
crew-ack-dive = Diterima, kita menukik ke sasaran
crew-ack-popup = Diterima, serangan pop-up
crew-ack-laydown = Diterima, laydown rendah
crew-ack-loft = Diterima, kita lempar dengan loft
crew-ack-abort = Diterima, lepas dari sasaran, kembali ke rute
crew-ack-resume = Diterima, melanjutkan
crew-unable-no-point = Tidak bisa, titik itu tidak ada di rute
crew-unable-no-attack = Tidak ada serangan berjalan
crew-say-reached = Waypoint { $waypoint }, lanjut mengikuti rute
crew-say-taking-off = Lepas landas
crew-say-landing = Mendekat untuk mendarat
crew-say-run-in = Masuk ke lintasan serang
crew-say-bombs-away = Bom lepas
crew-say-shrike-away = Shrike lepas
crew-say-again = Tidak lepas, berputar untuk mengulang
crew-say-off-target = Lepas dari sasaran, kembali ke rute
crew-say-target-destroyed = Sasaran hancur, kembali ke rute
crew-say-engaging = Menyerang bandit
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Rudal, break kiri
crew-say-break-right = Rudal, break kanan
crew-say-rolling-in = Masuk menukik
crew-say-popping-up = Pop-up
crew-say-pulling-up = Tarik naik

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Diterima, menggarap sasaran utama
crew-ack-attack-secondary = Diterima, menggarap sasaran sekunder
crew-ack-engage-air = Diterima, bandit arah jam { $clock }, { $miles } mil
crew-ack-engage-ground = Diterima, ancaman arah jam { $clock }, { $miles } mil
crew-ack-hold-fire = Menahan tembakan
crew-unable-primary-done = Sasaran utama sudah selesai
crew-unable-secondary-done = Sasaran sekunder sudah selesai
crew-unable-no-bandit = Tidak ada bandit di layar
crew-unable-no-threat = Tidak ada ancaman darat terlihat
crew-say-designated = Sasaran ditandai, arah jam { $clock }, { $miles } mil
crew-say-locked = Terkunci, arah jam { $clock }, { $miles } mil
crew-say-primary-destroyed = Sasaran utama hancur
crew-say-secondary-destroyed = Sasaran sekunder hancur
crew-say-splash = Splash one
crew-say-threat-destroyed = Sasaran hancur
crew-say-good-kill = Jatuh, bagus
crew-say-good-hits = Hantaman bagus
wing-say-splash = Splash one, tembakan bagus, lead
wing-say-good-hits = Hantaman bagus, lead
crew-say-resuming = Melanjutkan
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Di luar gimbal, belokkan ke kiri
crew-say-bandit = Bandit, arah jam { $clock }, { $miles } mil
crew-say-spike = Spike, { $label }, arah jam { $clock }
crew-say-launch = Peluncuran, arah jam { $clock }
crew-say-contact = Kontak, arah jam { $clock }, { $miles } mil, interogasi
crew-say-friendly = IFF bilang kawan, lepaskan dia
