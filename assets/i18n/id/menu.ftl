# Menu utama dan layar misi tunggal (src/menu.rs).

## Teater operasi (stealth_host::theater::THEATERS)

theater-libya = Libya (1986)
    .facts =
        Teluk Sidra dan pesisir Libya
        Era Operasi El Dorado Canyon
        Langit gurun cerah hampir setiap hari
theater-persian_gulf = Teluk Persia (1984)
    .facts =
        Era Perang Tanker Iran-Irak
        Di atas laut dan gurun pesisir
        Cuaca paling cerah dari semua teater operasi
theater-north_cape = Tanjung Utara
    .facts =
        Norwegia Arktik dan Semenanjung Kola
        Markas Armada Utara Soviet
        Awan rendah menutup langit hampir sepanjang waktu
theater-central_europe = Eropa Tengah
    .facts =
        NATO melawan Pakta Warsawa di atas Jerman
        Langit cerah hanya 15% dari waktu
theater-vietnam = Vietnam
    .facts =
        Wilayah Hanoi dan Haiphong
        Medan hutan dan pegunungan
        Badai petir pada 30% misi
theater-middle_east = Timur Tengah
    .facts =
        Mediterania timur dan Levant
        Sebagian besar langit cerah
theater-desert_storm = Badai Gurun
    .facts =
        Kuwait dan Irak, 1991
        Debut tempur sesungguhnya F-117A
        Sebagian besar langit gurun cerah
theater-cuba = Kuba
    .facts =
        Teater operasi pulau di Karibia
        Sasaran laut dan darat
        Tropis: badai pada 15% misi
theater-korea = Korea
    .facts =
        Semenanjung Korea di utara DMZ
        Medan pegunungan
        Cuaca berubah-ubah, langit apa pun mungkin terjadi
theater-ukraine = Ukraina (2026)
    .facts =
        Ukraina timur, Krimea dan Rusia selatan
        Garis depan dari Kharkiv sampai Kherson terbakar
        Lahan pertanian terbuka, kota-kota hancur di garis depan
theater-gulf_of_finland = Teluk Finlandia (2027)
    .facts =
        Finlandia selatan, Estonia, dan wilayah Sankt-Peterburg
        Perang pecah di perbatasan Finlandia dan Estonia
        Hutan boreal, danau, dan laut utara yang kelabu
theater-suwalki = Celah Suwałki (2027)
    .facts =
        Kaliningrad, Polandia timur laut, Lituania, dan Belarus barat
        Capit Rusia menutup Celah Suwałki
        Danau, hutan, dan lahan pertanian

## Situasi (aturan keterlibatan)

roe-0 = Perang Dingin
    .facts =
        Operasi rahasia di masa damai
        Tidak terdeteksi adalah yang terpenting
        Lebih sedikit pesawat musuh berpatroli
        Aturan keterlibatan yang tepat ada di briefing
roe-1 = Perang Terbatas
    .facts =
        Konflik bersenjata regional
        Pertahanan udara musuh siaga
        Pesawat musuh lebih banyak daripada Perang Dingin
roe-2 = Perang Konvensional
    .facts =
        Perang skala penuh
        Semua pasukan musuh aktif
        Pesawat musuh lebih banyak daripada Perang Dingin

## Jenis misi

kind-strike = Serangan
    .facts =
        Hancurkan, foto atau capai sasaran darat
        Sasaran utama dan sekunder
        Persenjataan udara-ke-darat
kind-air = Udara-ke-udara
    .facts =
        Cegat pesawat musuh
        Pesawat angkut, pembom atau patroli tempur
        Persenjataan rudal udara-ke-udara
kind-strike-training = Latihan serangan
    .facts =
        Misi serangan latihan
        Pelajari senjata dan navigasi
kind-air-training = Latihan udara
    .facts =
        Misi udara-ke-udara latihan
        Pelajari intersepsi dan rudal
kind-drone-defense = Pertahanan drone
    .facts =
        Hanya Ukraina, Teluk Finlandia, dan Celah Suwałki
        Hentikan gelombang drone serang Geran sebelum menghantam kota atau pembangkit nuklir
        Lalu bom lokasi peluncurannya
kind-cap = Patroli udara tempur
    .facts =
        Pertahankan lapangan udara atau suatu tempat beberapa menit dari pesawat serang
        Tanpa target darat; rudal udara ke udara
kind-intercept = Pencegatan
    .facts =
        Tembak jatuh pesawat serang sebelum mencapai targetnya
        Tanpa target darat; rudal udara ke udara
kind-cas = Dukungan udara jarak dekat
    .facts =
        Hancurkan kelompok tank di sekitar suatu tempat atau konvoi yang bergerak
        Untuk A-10, helikopter, dan semua jet serang
quick-patriot = Baterai Patriot
    .facts =
        Awaki konsol baterai Patriot
        Pesawat serang musuh menyerang lapangan udara yang dijaganya
quick-gepard = Gepard
    .facts =
        Awaki meriam antipesawat Gepard
        Helikopter, pesawat, dan drone serang menyerang lapangan udara yang dijaganya
quick-drones = Pusat komando drone
    .facts =
        Terbangkan drone pengintai, serang, dan pencegat dari garis depan
        Temukan dan hancurkan meriam dan SAM musuh di dekatnya

## Lawan

opponents-0 = Pemula
    .facts =
        Awak musuh yang belum berpengalaman
        Pengaturan paling mudah
opponents-1 = Reguler
    .facts =
        Awak musuh rata-rata
        Pengaturan bawaan
opponents-2 = Veteran
    .facts =
        Awak musuh yang terampil
        Lebih banyak kapal dan patroli
opponents-3 = Elit
    .facts =
        Pilot musuh dan awak SAM terbaik
        Pengaturan tersulit
opponents-free = Terbang bebas
    .facts =
        Tanpa pasukan musuh, hanya pesawat kawan
        Terbangi rute di atas tempat acak, atau ke mana saja
section-air-defences = Pertahanan udara
air-defences-none = Tidak ada
    .facts =
        Tanpa situs SAM maupun meriam
        Hanya pesawat tempur musuh yang mengancam
air-defences-low = Ringan
    .facts =
        Sekitar separuh situs SAM, tipe lebih tua
        Separuh meriam
air-defences-normal = Normal
    .facts =
        Sesuai situasi dan lawan
        Pengaturan bawaan
air-defences-high = Berat
    .facts =
        Semua situs SAM aktif, tipe lebih baru
        Dua kali lipat meriam
section-enemy-aircraft = Pesawat musuh
enemy-aircraft-none = Tidak ada
    .facts =
        Tanpa pesawat tempur musuh
        Target misi udara tetap terbang
enemy-aircraft-low = Sedikit
    .facts =
        Separuh patroli
        Paling banyak dua lepas landas darurat
enemy-aircraft-normal = Normal
    .facts =
        Sesuai situasi dan lawan
        Pengaturan bawaan
enemy-aircraft-high = Banyak
    .facts =
        Patroli kedua di samping masing-masing
        Lepas landas darurat dua kali lebih sering
section-length = Durasi misi
length-short = Pendek
    .facts =
        Sasaran dekat pangkalan
        Etape pendek, sekitar setengah rute biasa
length-medium = Sedang
    .facts =
        Jarak biasa
        Pengaturan standar
length-long = Panjang
    .facts =
        Pangkalan dan sasaran jauh
        Etape panjang, sekitar satu setengah kali rute biasa
section-support = Dukungan
support-none = Tidak ada
    .facts =
        Anda terbang sendiri
support-wingman = Wingman
    .facts =
        1 sampai 3 wingman AI dengan tipe pesawat Anda
        Menjalankan perintah radio Anda
support-sead = Paket SEAD
    .facts =
        F-16 lepas landas lebih dulu
        HARM ke situs SAM di rute Anda
support-both = Wingman + SEAD
    .facts =
        Wingman AI, dan F-16 di depan Anda
        HARM ke situs SAM di rute Anda
ff-title = Terbang Bebas
ff-summary = Tidak ada pasukan musuh di mana pun: hanya pesawat dan unit kawan. Terbanglah ke mana saja.
ff-objective = Rute yang disarankan: { $route }, lalu kembali ke { $base }.

## Cuaca

sky-random = Acak
    .facts =
        Diundi dari iklim teater operasi
        Berubah di setiap misi baru
        Awan menghalangi garis pandang kedua pihak
sky-clear = Cerah
    .facts =
        Tanpa awan
        Jarak pandang 40 km
        Langit klasik era DOS
sky-scattered = Berawan sebagian
    .facts =
        Cumulus 20-45%, dasar 2500-6000 ft
        Kadang ada altostratus tipis di atasnya
        Jarak pandang 30 km
sky-broken = Berawan banyak
    .facts =
        Cumulus 45-70%, dasar 2000-5000 ft
        Sering ada lapisan stratocumulus di atasnya
        Jarak pandang 25 km
sky-overcast = Mendung
    .facts =
        Stratus 80-100%, dasar 1500-5000 ft
        Beberapa serpihan cumulus di bawahnya
        Jarak pandang 20 km
sky-storm = Badai
    .facts =
        Menara cumulonimbus hingga 40000 ft
        Stratus dan cumulus rendah mulai 1000 ft
        Jarak pandang 8 km
menu-random-cover = Tutupan acak
    .facts =
        Tutupan lapisan awan utama diundi sesuai cuaca
        Hapus centang untuk mengatur sendiri
        Lapisan utama: stratus untuk mendung dan badai, selain itu cumulus
menu-cover-slider =
    .facts =
        Bagian langit yang ditutupi lapisan utama
        Tidak berpengaruh pada langit cerah

## Bulan

moon-date = Tanggal misi
    .facts =
        Bulan asli pada tanggal briefing
        Membutuhkan sakelar waktu hari (modern)
moon-0 = Bulan baru
    .facts =
        Tanpa cahaya bulan: malam gelap gulita, hanya lampu dan bintang
        Pilot musuh melihat Anda pada jarak 2 km
moon-1 = Sabit awal
    .facts = Bulan tipis di langit senja, terbenam sebelum tengah malam
moon-2 = Kuartal pertama
    .facts = Separuh terang, naik di senja hari, terbenam sekitar tengah malam
moon-3 = Cembung awal
    .facts = Terang, naik sejak sore sampai lewat tengah malam
moon-4 = Bulan purnama
    .facts =
        Terbit sepanjang malam, tinggi di tengah malam
        Pilot musuh melihat Anda pada jarak 4 km
moon-5 = Cembung akhir
    .facts = Terang, terbit di malam hari, terlihat sampai pagi
moon-6 = Kuartal terakhir
    .facts = Separuh terang, terbit sekitar tengah malam
moon-7 = Sabit akhir
    .facts = Bulan tipis terbit sebelum fajar

## Pesawat

aircraft-f117 =
    .facts =
        Pesawat serang siluman
        Subsonik, 7 g
        Seperti aslinya: 2 bay, tanpa kanon
aircraft-f117retro =
    .facts =
        F-117A dari game klasik
        Kokpit klasik, 4 bay, kanon
        Rudal udara-ke-udara, jejak radar lebih besar
aircraft-f16 =
    .facts =
        Pesawat tempur multiperan
        Kelas Mach 2, 9 g, roll cepat
        Kokpit F-16 dengan RWR
aircraft-f22 =
    .facts =
        Pesawat tempur siluman superioritas udara
        Kelas Mach 2, supercruise, 9 g
        Ruang senjata internal, vektor dorong
aircraft-fa18e =
    .facts =
        Pesawat tempur multiperan, dari kapal induk
        Mach 1,6 – 7,5 g
        Kokpit kaca, UFC layar sentuh
aircraft-ea18g =
    .facts =
        Serangan elektronik, dari kapal induk
        Mengacau radar musuh untuk serangan
        Dua kursi: pilot dan perwira peperangan elektronik
aircraft-f14 =
    .facts =
        Pesawat tempur kapal induk untuk pertahanan armada, dua awak bertandem
        Mach 1,9, sayap ayun, rudal Phoenix
        Kokpit analog, layar radar RIO
aircraft-f111 =
    .facts =
        Pesawat serang jarak jauh terbang rendah, dua awak berdampingan
        Mach 2, sayap ayun, radar pengikut medan
        Pod Pave Tack, kokpit analog dengan dua MFD
aircraft-f4e =
    .facts =
        Pesawat tempur-pengebom era Vietnam, pilot dan perwira sistem senjata
        Mach 2,2, kanon M61 di bawah hidung
        Sparrow di empat ceruk di bawah perut, Sidewinder
aircraft-f15e =
    .facts =
        Pesawat tempur serang peran ganda, pilot dan perwira sistem senjata
        Mach 2,3, kanon M61, radar pengikut medan
        Bom berjajar di tangki konformal, pod LANTIRN
aircraft-f35c =
    .facts =
        Pesawat tempur siluman multiperan berbasis kapal induk
        Mach 1,6, 7,5 g, kokpit layar sentuh panorama
        Ruang senjata internal, pylon sayap untuk muatan berat
aircraft-rafale =
    .facts =
        Pesawat tempur multiperan bersayap delta dengan canard
        Mach 1,8, 9 g, kanon 30 mm, terrain following
        Kokpit layar sentuh; rudal MICA, bom Hammer
aircraft-typhoon =
    .facts =
        Pesawat tempur lincah bersayap delta dengan canard
        Mach 2, 9 g, meriam 27 mm, supercruise
        Tombol dengan layar dot-matriks; rudal Meteor dan ASRAAM
aircraft-a6 =
    .facts =
        Pesawat serang segala cuaca dari kapal induk, dua awak berdampingan
        Subsonik, 6,5 g, tanpa afterburner
        Kokpit analog: VDI dan layar radar
aircraft-tornado =
    .facts =
        Pesawat serang terbang rendah
        Sayap ayun menyapu sesuai kecepatan
        Kokpit modern, tiga MFD
aircraft-a10 =
    .facts =
        Pesawat dukungan udara jarak dekat
        Lambat dan tangguh, kanon 30 mm
        Kokpit A-10C, dua MFD
aircraft-av8b =
    .facts =
        Pesawat serang V/STOL
        Dorongan vektor: hover, mendarat di mana saja
        Tuas nozzle: R / F, Shift untuk penahan
aircraft-uh60 =
    .facts =
        Helikopter serbaguna
        Menurunkan pasukan: mendarat dekat sasaran
        Cyclic dan collective
aircraft-ah1z =
    .facts =
        Helikopter serang
        Kanon turret, Hellfire, AIM-9
        Kanon dan Hellfire mengikuti pod
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Helikopter serang dua kursi
        Kanon turret, Hellfire, Stinger
        Pemain kedua bisa terbang sebagai penembak
aircraft-mh60r =
    .facts =
        Helikopter antikapal selam, dari kapal induk
        Sonobuoy, sonar celup, MAD, Mk 54
        Pemain kedua dapat menjadi operator sensor

## Bagian dan kelompok

section-theater = Teater operasi
section-era = Era
era-native = Bawaan teater
    .facts =
        Setiap teater sebagaimana dibangun, pada tahunnya sendiri
        Semua pesawat dan persenjataan
era-vietnam = Era Vietnam (1960-1975)
    .facts =
        MiG-17, MiG-21, dan SA-2
        F-4, A-6, dan F-111: tanpa AMRAAM, HARM, atau siluman
era-cold-war = Perang Dingin (1976-1999)
    .facts =
        MiG-29, Flanker, dan SA-10
        Siluman, Tornado, dan F-16
era-modern = Modern (2000-2030)
    .facts =
        Su-35, S-400, dan Pantsir
        F-22, Super Hornet, dan NASAMS
era-any-aircraft = Pesawat apa pun
    .facts =
        Terbangkan pesawat dan persenjataan dari era mana pun
        Musuh dan pertahanan udaranya tetap di era itu
section-opponents = Lawan
section-situation = Situasi
section-mission = Misi
section-moon = Bulan
section-start-time = Waktu mulai
section-weather = Cuaca
section-realism = Realisme
section-tacview = Tacview
section-mission-summary = Ringkasan misi
section-briefing = Taklimat
group-mission = Misi
group-conditions = Kondisi
group-vehicle = Pesawat
group-simulation = Simulasi

## Opsi misi

menu-start-random = Acak
    .facts =
        Diundi di setiap misi baru, seperti pada mode klasik
        06:00-08:00 pada siang hari atau 18:00-20:00 pada malam hari
        Hapus centang untuk memilih jam
menu-start-slider =
    .facts =
        Waktu lepas landas
        Malam dari 18:00 sampai 06:00
        Dipertahankan oleh MISI BARU
menu-crash-protection = Proteksi tabrakan
    .facts =
        Menarik naik otomatis di dekat tanah (roda pendarat naik)
        Menyentuh tanah dan bertabrakan tidak fatal
        Nonaktif: tanah selalu bisa tertabrak
menu-tacview-real-time = Telemetri real-time
    .facts =
        Mengirim penerbangan ke Tacview selama Anda terbang
        Di Tacview: Record > Real-Time Telemetry
        Alamat 127.0.0.1, port 42674 (--tacview-address)
switch-game = GIM
switch-real = NYATA
menu-damage = Kerusakan
    .facts =
        Kerusakan senjata
        Game: kerusakan klasik; tembakan kena menumpuk tetapi tidak pernah menjatuhkan pesawat
        Realistis: satu tembakan rudal bisa menghancurkan pesawat (eject!), merusak lebih banyak sistem dan sering memicu kebakaran, yang padam sendiri atau meledakkan pesawat
        Realistis: permukaan kendali yang rusak membuat pesawat keluar dari trim atau berosilasi
menu-guidance = Pemanduan
    .facts =
        Pemanduan rudal
        Klasik: rudal terbang lurus ke sasarannya
        Realistis: navigasi proporsional ke titik tumbukan; motor habis terbakar dan rudal meluncur, kehilangan kecepatan di setiap belokan (asap hanya selama motor menyala)
        Realistis: SAM melambung melawan sasaran jauh; AIM-120 terbang lurus selama 3 s (tarik naik untuk melambungkannya)
menu-air-defence = Pertahanan udara
    .facts =
        Pertahanan udara ketinggian rendah
        Klasik: hanya situs SAM dan pesawat tempur
        Realistis: kanon ZSU-23-4 dengan radar (radarnya melihat Anda seperti radar SAM) dan baterai flak S-60 menjaga pangkalan udara dan sasaran; regu MANPADS di kota menembakkan SA-14 ke apa yang mereka lihat
        Terbang rendah di atas tempat yang dijaga menjadi berbahaya; bom dan kanon menghancurkan meriam-meriam itu

## Layar utama

menu-title = STEALTH MISSION 89
menu-subtitle = SISTEM PERENCANAAN MISI
menu-single-mission = MISI TUNGGAL
    .facts =
        Satu misi di teater operasi pilihan Anda
        Pilih opsi, rencanakan rute dan persenjataan
menu-career = KARIER
    .facts =
        Catatan pilot: pangkat, tanda jasa, sortie
        Masa dinas: 12 sortie di satu teater operasi
        Apa yang Anda hancurkan tetap hancur
menu-campaign = KAMPANYE DINAMIS
    .facts =
        Kampanye dinamis secara real-time
        Rebut kota dan pangkalan udara musuh
        Misi dari situasi yang sedang berjalan
menu-multiplayer = MULTIPLAYER
    .facts = Koop dalam kampanye dinamis
    .join = Bergabung ke server dari daftar publik
    .host = Bergabung ke server, atau jadi host kampanye dan terbang di dalamnya
menu-reference = REFERENSI
    .facts =
        Semua pesawat, kendaraan, kapal, dan pertahanan udara kedua pihak
        Putar dan perbesar model 3D-nya
ref-helicopters = HELIKOPTER
ref-vehicles = KENDARAAN DARAT
ref-ships = KAPAL
ref-missiles = RUDAL
ref-hint = Seret untuk memutar, gulir untuk memperbesar
ref-view-external = TAMPILAN LUAR
ref-view-front = PANDANGAN DARI KURSI DEPAN
ref-view-back = PANDANGAN DARI KURSI BELAKANG
ref-view-side = PANDANGAN DARI KURSI SAMPING
ref-fishing-boat = Kapal nelayan bersenjata
ref-trawler = Kapal pukat
ref-submarine = Kapal selam
menu-options = OPSI
    .facts =
        Game: gaya kokpit, HUD dan avionik, trim otomatis
        Grafik, volume suara, pengaturan tombol dan joystick
        Disimpan untuk penerbangan berikutnya
    .short = Game, grafik, suara dan kontrol
menu-download = UNDUH
    .facts =
        Game desktop untuk Windows, Linux dan macOS
        Dengan VR dan multiplayer
        Steam Deck dan Steam Frame: AppImage Linux
menu-discord = DISCORD
    .facts =
        Terbang bersama, laporkan bug dan bagikan misi
        Ikuti perkembangan
menu-quit = KELUAR
    .facts = Keluar ke desktop
menu-quit-confirm = KELUAR DARI PERMAINAN?
    .text = Kembali ke desktop.
menu-version = VERSI { $version }
menu-new-version = VERSI BARU { $version } TERSEDIA
    .facts = Membuka halaman unduhan

## Layar misi tunggal

menu-career-sortie = SORTIE KARIER
menu-tour-sortie = { $pilot }  //  SORTIE MASA DINAS { $sortie } DARI { $length }
menu-msn = SISTEM PERENCANAAN MISI  //  MSN { $seed }
menu-no-targets = Tidak ada lagi sasaran yang tersisa untuk masa dinas ini
menu-plan-route = RENCANAKAN RUTE
    .facts =
        Peta teater operasi dengan cakupan radar dan SAM musuh
        Tambah, pindahkan dan hapus titik navigasi
        Sasaran dan pangkalan pendaratan tetap
menu-loadout = PERSENJATAAN
    .facts =
        Pilih persenjataan di setiap bay atau pylon
        Dimulai dengan senjata dari briefing
menu-generating = MEMBUAT...
menu-back-records = Kembali ke catatan pilot
menu-back-main = Kembali ke menu utama
menu-new-sortie = SORTIE BARU
menu-new-mission = MISI BARU
    .facts =
        Mengundi sasaran yang berbeda
        Mempertahankan semua opsi dan waktu mulai
menu-load = MUAT
    .facts =
        Misi yang disimpan saat terbang (menu: SIMPAN MISI)
        Lanjut terbang dari tempat penyimpanan
menu-fly = TERBANG
    .facts = Lepas landas untuk misi dalam briefing
menu-lined-up = MULAI DI LANDASAN
    .facts =
        Aktif: Anda mulai di landasan, siap lepas landas
        Nonaktif: Anda mulai di apron dan taxi ke landasan; wingman Anda taxi di belakang Anda
menu-cold-start = MULAI DINGIN
    .facts =
        Aktif: di apron semuanya mati: hidupkan mesin, nyalakan avionik, dan selaraskan INS
        Nonaktif: semua menyala dan sejajar
menu-fly-vr = TERBANG DALAM VR
    .facts =
        Memulai ulang game di headset VR
        Menerbangkan misi yang persis sama
    .no-mission = Buat misi terlebih dahulu
    .no-runtime = Tidak ada runtime OpenXR (Monado, WiVRn, SteamVR) yang aktif
menu-vr-failed = tidak dapat memulai dalam VR: { $error }

## Ringkasan misi

summary-theater = TEATER
summary-situation = SITUASI
summary-mission = MISI
summary-opponents = LAWAN
summary-time = WAKTU
summary-weather = CUACA
summary-fuel = BAHAN BAKAR
summary-night = Malam
summary-day = Siang
summary-time-value = { $daytime }  berangkat { $depart }
summary-weather-value = { $sky }  jarak pandang { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = Persenjataan: { $stores }
summary-intelligence = INTELIJEN
aircraft-rah66 =
    .facts =
        Helikopter pengintai siluman
        Ruang: Hellfire atau Stinger
        Sulit terlihat di radar, lambat atau melayang
menu-ai-flight = Penerbangan AI
    .facts =
        Pesawat AI
        Klasik: jet AI terbang seperti di atas rel dengan kecepatan tetap dan mengabaikan rudal yang ditembakkan ke arahnya
        Realistis: model terbang seperti milikmu (daya dorong, hambatan, batas g): belokan tajam dan menanjak menguras kecepatannya
        Realistis: mereka bertahan dari rudal yang mereka lihat: crank ke kiri dan kanan terhadap tembakan jauh, menukik dengan flare atau chaff terhadap yang dekat
menu-terrain = Medan
    .facts =
        Relief medan
        Klasik: tanah datar permainan aslinya (pegunungan tetap ada)
        Realistis: perbukitan bergelombang dan dataran tinggi; unit darat, lokasi SAM, dan pilot dapat bersembunyi di baliknya
aircraft-oh58 =
    .facts =
        Helikopter pengintai bersenjata, lincah
        Pilon: Hellfire, Stinger, atau pod 12,7 mm
        Pembidik di tiang, tampilan helm
aircraft-ch47 =
    .facts =
        Helikopter kargo rotor tandem
        Menggantung muatan pasokan ulang dan logistik
        Tanpa torsi yang perlu ditahan: rotor saling meniadakan
aircraft-c5 =
    .facts =
        Pesawat angkut strategis bermesin empat
        Mengangkut amunisi antar pangkalan udara
        Berat: lambat berguling dan mengangkat hidung
aircraft-ac130 =
    .facts =
        Pesawat meriam tembak samping
        Meriam 40 mm dan 105 mm dibidik dengan pod
        Orbit ke kiri agar meriam menjangkau

menu-wind = Angin
wind-random = Acak
    .facts =
        Sesuai cuaca: badai bertiup paling kencang
        Berubah setiap misi baru
wind-calm = Tenang
    .facts =
        0-3 kt
        Udara tenang, laut licin
wind-light = Lemah
    .facts =
        5-10 kt
        Ombak kecil
wind-moderate = Sedang
    .facts =
        12-18 kt, hembusan hingga 25 kt
        Buih putih, kapal sedikit oleng
wind-strong = Kencang
    .facts =
        20-30 kt, hembusan hingga 45 kt
        Turbulensi di ketinggian rendah, laut bergelombang
wind-gale = Badai
    .facts =
        32-45 kt, hembusan hingga 65 kt
        Turbulensi hebat, gelombang tinggi, dek kapal induk bergerak
