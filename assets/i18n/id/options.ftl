# Jendela OPSI (src/options.rs) dan halamannya di menu dalam penerbangan.

options-title = OPSI
options-tab-game = GIM
options-tab-graphics = GRAFIK
options-tab-sound = SUARA
options-tab-controls = KONTROL
options-footer = Disimpan untuk penerbangan berikutnya; pengaturan realisme dipilih pada setiap permainan

## GAME

options-section-language = Bahasa
options-section-classic-modern = Klasik / Modern
options-hud = HUD
    .facts =
        Modern: HUD hijau beresolusi tinggi ala F-16 dengan mode NAV, AA dan AG
        Klasik: HUD era DOS
options-avionics = Avionik
    .facts =
        Modern: format MFD ala F-16 pada kedua MFD (layar situasi, HARM, targeting pod, peta, persenjataan) dengan kursor yang bisa digeser
        Klasik: peta dan TAC di kiri, kamera, WAY, WPN dan ORD di kanan
options-flight-model = Model penerbangan
    .facts =
        Modern: model penerbangan aerodinamis dengan fly-by-wire: stick memerintah laju pitch dan roll; saat dilepas, hidung pesawat tetap dan lintasan terbang dipertahankan
        Klasik: model penerbangan era DOS
options-section-flying = Menerbangkan
options-auto-trim = Trim otomatis
    .facts =
        Saat stick dilepas, trim mempertahankan sikap pesawat seperti yang Anda tinggalkan
        Helikopter: hidung tidak lagi naik seiring kecepatan; jet: menyeimbangkan permukaan kendali yang rusak
        Trim manual: Alt + tombol panah, Alt + Home memusatkannya
options-keep-time-accel = Pertahankan akselerasi waktu
    .facts =
        Akselerasi tidak lagi terputus saat Anda terdeteksi, melepas senjata, atau ditembak jatuh
        Hanya tombol TIME dan { KEY("TimeAccel") } / { KEY("TimeNormal") } yang mengubahnya
options-tooltips = Tooltip kokpit
    .facts = Apa itu kontrol atau layar kokpit, di bawah mouse atau ujung jari VR
options-kill-cam = Kamera penghancuran
    .facts = Beberapa detik dari apa yang dihancurkan senjata Anda (tidak saat rendah, dikejar rudal, atau di VR)
options-hit-feedback = Umpan balik tembakan
    .facts = Saat senjatamu menghancurkan sesuatu: nada konfirmasi, daftar sasaran hancur, dan hentakan pada tongkat, kontroler VR, atau gamepad
options-player-labels = Nama pemain
    .facts = Multiplayer: nama pilot lain di atas pesawat mereka, sejauh apa pun
options-unit-icons = Ikon unit
    .facts = Tanda di atas pesawat, kendaraan, dan kapal yang terlihat: jenisnya, tipe, jarak (km), biru milik kita, merah milik musuh. Ukuran nama menentukan ukurannya
options-label-size =
    .facts =
        Ukuran nama pemain
        50%: bawaan
options-seat-height = Tinggi kursi
    .facts =
        Seberapa tinggi Anda duduk di kokpit, di layar dan di VR
        0 cm: tinggi mata normal pesawat
options-section-vr-size = Ukuran kokpit VR
options-vr-size =
    .facts =
        Ukuran kokpit (dan dunia) di headset
        100%: ukuran asli
options-section-updates = Pembaruan
options-update-check = Periksa versi baru
    .facts =
        Menanyakan stealth-mission.com setiap kali dimulai apakah ada versi yang lebih baru
        Menu utama menampilkannya. Tidak ada yang diunduh
options-section-gif = Rekaman GIF
options-gif-size = UKURAN
options-gif-rate = BINGKAI
options-gif-scale-100 =
    .facts = Resolusi penuh jendela: berkas besar
options-gif-scale-25 =
    .facts = Berkas kecil
options-gif-rate-50 =
    .facts = Hanya jika permainan berjalan 100 fps atau lebih (setiap bingkai kedua direkam)
options-gif-hint = F12 (kecuali diubah) memulai dan menghentikan; disimpan di folder Gambar Anda

## GRAFIK

options-section-rendering = Rendering
options-shaders = Shader
    .facts =
        Modern: bayangan arah yang halus, kabut jarak yang lembut
        Klasik: bayangan datar
options-shadows = Bayangan
    .facts =
        Modern: bayangan matahari di kokpit dan di dunia (memakai waktu GPU)
        Klasik: tanpa bayangan
options-point-lights = Lampu titik
    .facts =
        Modern: lampu sorot kokpit dan lampu layar; ledakan, kepulan asap dan lampu landasan menerangi pemandangan
        Klasik: hanya cahaya matahari dan langit
options-time-of-day = Waktu hari
    .facts =
        Modern: matahari dan bulan bergerak mengikuti jam misi, langit menggelap dan terang bersama matahari; bintang dan fase bulan di malam hari
        Modern: cahaya bulan menentukan seberapa jauh pilot musuh melihat Anda di malam hari (2 km pada malam tanpa bulan, 4 km saat bulan purnama)
        Klasik: perubahan warna yang lambat dan matahari yang tetap
options-msaa = Anti-aliasing (MSAA)
    .facts =
        Tepi halus: MSAA 4x, 2x di VR (memakai waktu GPU)
        Nonaktif: tepi piksel yang kasar
options-section-display = Tampilan
options-fullscreen = Layar penuh
    .facts = Jendela memenuhi layar (juga Alt Enter atau F11)
options-window-size = Ukuran jendela
    .facts =
        Ukuran jendela dalam piksel di luar layar penuh, disimpan untuk permulaan berikutnya. Daftar berisi ukuran yang muat di layar ini
        Maksimum: seluruh desktop, tanpa menutupi bilah tugas
options-window-size-maximum = Maksimum
options-window-size-forced = Mati selama layar penuh aktif
options-vsync = Sinkronisasi vertikal
    .facts = Bingkai menunggu penyegaran layar: tanpa sobekan. Mati: sebanyak bingkai yang digambar komputer
options-fps-cap = Batas laju bingkai
    .facts = Paling banyak bingkai per detik: lebih hemat daya, panas dan bising kipas (laptop)
options-fps-cap-off = Mati
options-fps-cap-vr = Di VR headset yang menentukan laju bingkai
options-ui-scale = Ukuran menu
    .facts = Ukuran menu dan jendela, sejauh layar cukup. 100%: ukuran aslinya
options-preset = Prasetel
options-preset-low = Rendah
    .facts = Bayangan klasik, awan sederhana, tanpa efek berat: untuk komputer lambat
options-preset-medium = Sedang
    .facts = Bayangan modern, awan sedang, tanpa anti-aliasing, kabut, atau bayangan awan
options-preset-high = Tinggi
    .facts = Pengaturan pemain baru: bayangan modern, anti-aliasing, efek menyala
options-preset-ultra = Ultra
    .facts = Semua menyala: bayangan, lampu titik, awan terbaik dan semua efek, 15 km pemandangan
options-preset-custom = (milik Anda)
options-detect = DETEKSI
    .facts = Mengukur laju bingkai komputer dari Tinggi dan menurunkan detail sampai menu berjalan mulus (beberapa detik)
options-reset = SETEL ULANG TAB
    .facts = Pengaturan tab ini kembali ke bawaan (bertanya dulu)
options-reset-confirm = SETEL ULANG { $tab }?
    .text = Pengaturan ini kembali seperti pemain baru. Bahasa, suara, dan tombol tetap.
options-auto-detail = Detail pemandangan otomatis (VR)
    .facts =
        Di headset, jangkauan kota, hutan dan ladang menyusut saat frame terlambat dan pulih saat ada waktu tersisa
        Pengaturan grafik tetap seperti yang dipilih
options-sun-moon = Matahari dan bulan
    .facts =
        Matahari di langit pada siang hari, bulan dan bintang pada malam hari
        Bulan menunjukkan fase misi
options-scenery-distance = Jarak pemandangan
    .facts = Permukiman jauh: 7–30 km; ladang: 24–30 km. Jarak pepohonan tidak berubah. Detail VR otomatis dapat memperpendek jarak pemandangan.
options-city-light-distance = Jarak lampu kota
    .facts = Lampu jalan, jendela, dan lampu peringatan bangunan, terpisah dari jarak pemandangan. Cuaca dapat membatasi jarak pandang.
options-render-scale = Skala render
    .facts = Menggambar tampilan 3D pada resolusi lebih rendah lalu meregangkannya ke jendela: lebih cepat pada kartu grafis lemah dan layar beresolusi tinggi, sedikit lebih buram. Menu tetap tajam. Tidak di VR.
options-render-scale-forced = Resolusi penuh selama Pixelize (Retro) aktif
options-cloud-quality = Awan
cloud-quality-auto = Otomatis
    .facts = Rendah di VR, tinggi di layar; juga menentukan detail ledakan
cloud-quality-billboard = Billboard
    .facts = Gumpalan datar menghadap mata, bukan awan volumetrik (tercepat)
cloud-quality-polygon = Poligon
    .facts = Poligon berwarna datar, termasuk langit mendung, tanpa sirus: seperti simulator penerbangan DOS lama
cloud-quality-low = Rendah
    .facts = Awan kasar pada sepertiga resolusi (tercepat)
cloud-quality-medium = Sedang
    .facts = Setengah resolusi, detail lebih halus
cloud-quality-high = Tinggi
    .facts = Resolusi penuh, detail terhalus dan bayangan sendiri (memakan waktu GPU)
cloud-quality-ultra = Ultra
    .facts = Lapisan awan, kumulus, dan badai sebagai volume yang bisa diterbangi (paling banyak memakan waktu GPU)

## SUARA

options-section-volume = Volume
options-volume-master = Utama
    .facts = Semua suara
options-volume-engine = Mesin
    .facts = Mesin atau rotor Anda, dan pesawat yang terdengar di sekitar Anda
options-volume-effects = Efek
    .facts = Senjata, ledakan, roda pendarat, radio, dan sisanya
options-volume-warnings = Peringatan
    .facts = Klakson stall, peringatan radar dan rudal, sirene kebakaran, nada Sidewinder
options-volume-rwr = RWR
    .facts = Nada peringatan radar, sebagai bagian dari volume peringatan
options-section-rwr-tones = Nada peringatan radar
rwr-tones-all = SEMUA
    .facts = Radar yang menyorot Anda, setiap sapuan yang mendeteksi Anda, peluncuran rudal
rwr-tones-detect = HANYA DETEKSI
    .facts =
        Satu nada saat radar mendeteksi Anda (lagi setelah radar melepas Anda sebentar)
        Dan peluncuran rudal
rwr-tones-launch = HANYA PELUNCURAN
    .facts = Hanya rudal yang diluncurkan ke Anda
rwr-tones-off = MATI
    .facts = Tanpa nada peringatan radar (lampu dan layar tetap memperingatkan)
options-section-cockpit = Kokpit
options-low-pass = Low-pass mesin
    .facts =
        Di dalam pesawat suara mesin terdengar teredam (kanopi dan helm meredam nada tinggi)
        Nonaktif: sama seperti di luar

## KONTROL

options-section-bindings = Pengaturan tombol
options-keys-joystick = TOMBOL DAN JOYSTICK
    .facts =
        Atur tombol peta, sumbu dan tombol joystick serta HOTAS
        Disimpan untuk penerbangan berikutnya
options-mfd-panels = PANEL MFD
    .facts =
        MFD Anda sendiri: monitor yang menampilkan layar kokpit, dan tombolnya
options-section-mouse-flight = Terbang dengan mouse
mouse-flight-relative = Relatif
    .facts = Mouse menggerakkan titik kemudi di layar: di tengah Anda terbang lurus, makin jauh makin cepat berbelok
mouse-flight-absolute = Absolut
    .facts = Pesawat berguling dan mengangguk selama mouse bergerak, dan berhenti bersamanya
options-section-head-tracking = Pelacakan kepala/mata
options-head-tracking = Pelacakan Kepala/Mata
    .facts =
        Kepala Anda memutar dan menggeser pandangan di kokpit (desktop; di VR, headset yang melakukannya)
        Program pelacakan (OpenTrack...): keluaran FreeTrack, atau UDP ke 127.0.0.1 port 4242
        Home: posisi kepala saat ini menjadi titik tengah
options-tracking = Pelacakan ({ $source })
options-no-tracker = Tidak ada pelacak terdeteksi: jalankan program pelacakan

## EFFECTS

options-section-effects = Efek
options-section-retro = Retro
effect-shake = Guncangan kamera
    .facts =
        Tampilan bergetar karena meriam, ledakan dekat, stall, pendaratan, dan landasan
        VR: kokpit bergetar, kepala Anda tetap diam
effect-flashes = Kilatan pertempuran
    .facts = Ledakan flak, ledakan, dan peluncuran rudal menerangi awan, tanah, dan kokpit sesaat
effect-barrage = Tembakan penghalang malam
    .facts =
        Perang konvensional di malam hari: meriam kota menembakkan peluru pelacak secara membabi buta ke langit, lampu sorot menyapu di atasnya
        Drone musuh di atas kota tertangkap lampu sorotnya dan menarik tembakan meriamnya
        Hanya untuk tampilan: tembakan penghalang tidak mengenai apa pun
effect-cockpit-night = Pencahayaan malam kokpit
    .facts =
        Lampu merah redup di kokpit setelah gelap (biru kehijauan di bawah kacamata)
        Master caution berdenyut kuning amber di atas panel selama peringatan aktif
effect-cockpit-sky = Cahaya langit di kokpit
    .facts =
        Langit menerangi kokpit dari atas dan tanah dari bawah, tidak merata
        Berbelok atau berguling mengubah permukaan mana yang terkena cahaya
effect-cockpit-occlusion = Oklusi ambien kokpit
    .facts =
        Membayangi kokpit di tempat bagian-bagiannya sendiri menutupi langit: ruang kaki, di bawah pelindung silau
        Dihitung saat kokpit dimuat
effect-screen-glare = Sinar matahari di layar
    .facts =
        Matahari dan langit terpantul di kaca layar dan memudarkan gambarnya
        Di tempat teduh, di bawah pelindung silau, layar tetap jelas
effect-dial-glass = Kaca instrumen
    .facts =
        Matahari berkilau dan langit terpantul di kaca penutup instrumen
        Tidak di bawah bayangan pelindung silau
effect-nvg = Kacamata penglihatan malam
    .facts =
        Cahaya terang melebar menjadi lingkaran cahaya, gambar lebih berbintik dalam gelap
        Desktop: bidang pandang bulat kacamata
effect-snow = Salju
    .facts = Di atas ketinggian beku badai membawa salju, bukan hujan: rendah di musim dingin utara, tinggi di musim panas
effect-mist = Kabut tanah
    .facts =
        Shader modern: kabut menyelimuti dataran rendah dan laut saat fajar, senja, dan malam
        Tipis di gurun, tidak ada saat badai
effect-cloud-shadows = Bayangan awan
    .facts = Shader modern: bayangan awan di tanah di bawahnya
effect-ground-detail = Detail tanah
    .facts =
        Shader modern: tanah datar menampakkan permukaannya dari dekat
        Barisan tanaman di ladang, rumpun di rumput, butiran pada beton dan aspal
effect-city-lights = Lampu kota
    .facts =
        Shader modern: kota berkilau di malam hari dengan cahaya lembut, paling rapat di pusatnya
        Gedung tinggi menampilkan jendela yang menyala
effect-world-light = Pencahayaan dunia
    .facts =
        Shader modern: matahari menerangi dunia dengan warnanya sendiri, langit dan tanah mengisi bayangan
        Cat pesawat berkilau dan memantulkan langit, kabut berpendar ke arah matahari
effect-glass = Pantulan kaca
    .facts =
        Shader modern: kaca memantulkan langit
        Kanopi, jendela, dan menara kaca menangkap kilau matahari dan bulan
effect-water = Pantulan air
    .facts =
        Shader modern: laut dan danau memantulkan langit di ombaknya
        Cahaya matahari dan bulan berkilauan di air
        Di air tenang yang dilihat dari sudut landai, kapal, pantai, dan pesawat juga terpantul (desktop)
effect-ocean-waves = Samudra simulasi
    .facts =
        Dengan pantulan air: ombak laut lepas disimulasikan dari spektrum angin
        Alun nyata di sekitar pesawat, kapal dan kapal induk mengapung di atasnya
        Mati: laut beriak yang lebih ringan, untuk Steam Frame dan ponsel
effect-vapour = Uap dan aliran rotor
    .facts =
        Saat manuver tajam, jejak uap dari ujung sayap
        Mendekati kecepatan suara, kerucut uap menyelubungi pesawat
        Helikopter yang melayang rendah menerbangkan debu, atau percikan di atas air
        Kendaraan yang bergerak menerbangkan debu di belakangnya
effect-polygon-explosions = Ledakan poligon
    .facts =
        Ledakan besar dari poligon datar seperti di simulator 3D pertama: api kuning dan merah, asap abu-abu
        Sebagai ganti ledakan volumetrik atau gumpalan asap, apa pun kualitas awannya
effect-night-sky = Langit malam
    .facts =
        Sesekali bintang jatuh, bintang rendah di cakrawala berkelip
        Aurora di atas Tanjung Utara
effect-vga = Warna VGA
    .facts = Tampilan 1989 dengan pembayangan modern: 256 warna sekaligus seperti pada kartu VGA, dalam tingkatan rata, bukan gradasi halus
effect-scanlines = Garis pindai
    .facts = Garis pindai monitor CRT (tidak di VR)

## LANGUAGE NAMES

lang-name-en = Inggris
lang-name-bg = Bulgaria
lang-name-zh-Hans = Tionghoa (Sederhana)
lang-name-hr = Kroasia
lang-name-cs = Ceko
lang-name-da = Denmark
lang-name-nl = Belanda
lang-name-et = Estonia
lang-name-fi = Finlandia
lang-name-fr = Prancis
lang-name-de = Jerman
lang-name-el = Yunani
lang-name-hu = Hungaria
lang-name-id = Indonesia
lang-name-ga = Irlandia
lang-name-it = Italia
lang-name-ja = Jepang
lang-name-ko = Korea
lang-name-lv = Latvia
lang-name-lt = Lituania
lang-name-mt = Malta
lang-name-pl = Polandia
lang-name-pt-BR = Portugis (Brasil)
lang-name-ro = Rumania
lang-name-ru = Rusia
lang-name-sk = Slovakia
lang-name-sl = Slovenia
lang-name-es = Spanyol
lang-name-sv = Swedia
lang-name-uk = Ukraina

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = Bahasa peramban: { $language }. Mainkan game dalam bahasa ini?
language-offer-yes = Ya
language-offer-no = Tidak
language-offer-never = Jangan tanya lagi
detail-benchmark-lowered = Detail grafis diturunkan agar sesuai dengan laju bingkai perangkat ini. OPSI > GRAFIS dapat menaikkannya lagi.
effect-sunbeams = Sinar matahari
    .facts = Berkas sinar matahari melalui celah awan yang terbelah
options-msaa-forced = Mati selama piksel-isasi (retro) aktif
options-volume-radio = Radio
    .facts = Pemain lain yang berbicara di radio koop, dan ATC yang diucapkan
options-volume-atc = Suara ATC
    .facts = Panggilan ATC yang diucapkan, sebagai bagian dari volume radio
options-volume-music = Musik
    .facts = Musik menu utama
options-radio-ducking = Redam saat radio
    .facts = Seberapa jauh mesin dan efek diredam saat ada suara di radio (ATC, wingman, pemain lain). 0%: tidak sama sekali
options-section-atc = ATC lisan
options-section-radio = Radio koop
options-push-to-talk = Tekan untuk bicara
    .facts =
        Tahan tombol bicara (Caps Lock, atau tombol joystick atau VR yang ditetapkan ke PTT) dan semua pemain mendengar Anda
        Mikrofon terbuka saat pertama kali Anda menekan
options-mic-gain = GAIN MIKROFON
    .facts =
        Seberapa keras mikrofon Anda keluar
        100%: apa adanya
options-mic-default = Bawaan
options-voice-text-only = hanya teks
options-voices-line = Pengendali: { $controllers }   Pilot: { $pilot }
options-voices = SUARA
    .facts =
        Unduh suara untuk panggilan radio, hapus
        Pilih suara pengendali dan suara Anda sendiri, lalu dengarkan
options-voices-web = Hanya teks di peramban
options-radio-english = Pesan radio dalam bahasa Inggris
    .facts = Menu radio dan panggilan di panel pesan dalam bahasa Inggris, seperti yang diucapkan suara
options-tracking-mouse = Melihat dengan mouse saat tracking
    .facts =
        Nyala: tombol kanan mouse tetap memutar dan memperbesar tampilan kokpit
        Mati: selama tracker mengirim, tombol kanan mouse tidak melakukan apa pun di kokpit
options-tracking-level = Tampilan datar saat tracking
    .facts =
        Nyala: selama tracker mengirim, tampilan depan kokpit lurus sejajar cakrawala
        Mati: tampilan depan tetap miring ke bawah ke panel instrumen
options-tracking-zoom = Zoom dengan mencondongkan badan
    .facts =
        Nyala: condong ke layar untuk memperbesar, ke belakang untuk memperlebar pandangan (condong tidak lagi menggeser mata)
        Mati: condong menggeser mata di kokpit
options-tracking-fov-default = Bidang pandang, di tengah
options-tracking-fov-min = Bidang pandang, condong ke depan
options-tracking-fov-max = Bidang pandang, condong ke belakang
options-atc = Pengendalian lalu lintas udara
    .facts =
        Panggilan radio menara, pendekatan, dan GCA di lapangan terbang kawan
        Izin lepas landas, overhead break, dan talkdown saat awan rendah atau jarak pandang buruk
        Perwira sinyal pendaratan kapal induk: panggilan ball, koreksi, dan wave-off
options-pixel-block = Ukuran blok piksel-isasi
    .facts = Sisi sebuah blok, dalam piksel layar (2: halus, 5: kasar)
effect-pixelize = Piksel-isasi
    .facts =
        Seluruh tampilan 3D (medan, pesawat, bangunan, kokpit) dalam piksel persegi besar, seperti pada PC MS-DOS; menu dan tooltip tetap tajam (tidak di VR)
        Penggeser mengatur ukuran sebuah blok, dalam piksel layar (2: halus, 5: kasar)
        Anti-aliasing mati selama aktif
        Empat sakelar di bawahnya membiarkan HUD, kokpit, MFD, instrumen, dan papan lutut, atau awan dan langit tetap tajam
effect-sharp-hud = Kecualikan HUD
    .facts =
        Piksel-isasi: HUD (dan layar helm) digambar tajam di atas tampilan yang dipikselkan, agar simbol-simbolnya yang tipis tetap terbaca
effect-sharp-cockpit = Kecualikan kokpit (tombol, sakelar...)
    .facts =
        Piksel-isasi: Panel, rangka, kursi, tombol, sakelar, tongkat kemudi, dan tuas gas kokpit digambar tajam
effect-sharp-gauges = Kecualikan MFD, instrumen, dan papan lutut
    .facts =
        Piksel-isasi: MFD, bola sikap, instrumen, lampu, pembacaan, label, dan papan lutut digambar tajam
effect-sharp-sky = Kecualikan awan dan langit
    .facts =
        Piksel-isasi: awan dan langit tetap halus
options-needs-pixelize = Perlu Piksel-isasi
options-needs-cockpit-lighting = Perlu Bayangan atau Lampu titik
options-needs-shadows = Perlu Bayangan
