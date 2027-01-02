# Editor persenjataan (src/loadout.rs). Nama senjata adalah nama aslinya, tidak diterjemahkan.

loadout-none = Tidak ada
loadout-briefed = BRIEFING
    .facts = Persenjataan yang direncanakan dalam briefing misi
loadout-own = Persenjataan Anda sendiri: akan kembali pada misi berikutnya jenis ini dengan pesawat ini. { loadout-briefed } mengembalikan milik misi.
loadout-clear = KOSONGKAN
    .facts = Semua hardpoint kosong
loadout-sync = SINKRONKAN FLIGHT
    .facts = Yang lain di misi ini yang masih di briefing mendapat pesawat ini dan persenjataan ini
loadout-synced = Pesawat dan persenjataan dari { $name }, perencana misi
loadout-done = SELESAI
loadout-no-hardpoints = Tidak ada hardpoint
loadout-no-stores = Pesawat ini tidak membawa persenjataan
loadout-fantasy = Tidak ada pada pesawat aslinya
loadout-empty = Kosong
loadout-out-of-stock = Tidak ada stok untuk misi ini
loadout-mirror = Sama di kedua sisi
    .facts = Memuat { $station } juga
loadout-stores = Persenjataan
loadout-stations = Stasiun
loadout-click-drawing = Atau klik stasiun pada gambar
loadout-needs-equipment = Misi membutuhkan kamera atau peralatan khusus

## Kegunaan tiap senjata (jenis senjata 0 sampai 20)

# AIM-9M Sidewinder
weapon-role-0 = Udara-ke-udara, pemandu inframerah, jarak pendek
# AIM-120A AMRAAM
weapon-role-1 = Udara-ke-udara, pemandu radar, jarak menengah
# AGM-88A HARM
weapon-role-2 = Rudal anti-radiasi: radar dan situs SAM
# Penguin 3 ASM
weapon-role-3 = Rudal anti-kapal
# AGM-84A Harpoon
weapon-role-4 = Rudal anti-kapal jarak jauh
# AGM-65 Maverick
weapon-role-5 = Rudal berpemandu TV: kendaraan, bunker, bangunan
# GBU-12 Paveway
weapon-role-6 = Bom berpemandu laser: sasaran keras
# Mk 20 Rockeye
weapon-role-7 = Bom tandan: sasaran lunak dan area
# Durandal
weapon-role-8 = Bom penghancur landasan
# Mk 82 LDGP
weapon-role-9 = Bom jatuh bebas 500 lb
# Mk 82 Snakeye
weapon-role-10 = Bom dengan rem 500 lb untuk pelepasan rendah
# Mk 20 Rockeye II
weapon-role-11 = Bom tandan: kendaraan lapis baja dan sasaran area
# Mk 122 Fireye
weapon-role-12 = Bom pembakar
# CBU-72 FAE
weapon-role-13 = Bahan peledak bahan bakar-udara: sasaran area
# Mk 35 incendiary
weapon-role-14 = Bom tandan pembakar
# ISCB-1 mines
weapon-role-15 = Ranjau penangkal area
# IR/optical camera
weapon-role-16 = Foto pengintaian sasaran
# 1900 lb fuel tank
weapon-role-17 = Bahan bakar tambahan, dipindahkan saat dilepas
# Special cargo
weapon-role-18 = Perbekalan atau kargo untuk misi
# 20 mm cannon
weapon-role-19 = Kanon (bukan persenjataan bawaan)
# AGM-114 Hellfire
weapon-role-20 = Rudal anti-lapis baja berpemandu laser: terbang ke tempat yang dilihat targeting pod

## Cara memakai tiap senjata (jangkauan dalam km HUD, ketinggian dalam kaki)

employment-0 = Jangkauan: 1-12 km, lebih jauh dari depan
employment-1 = Jangkauan: 1-38 km, lebih jauh dari depan
employment-2 =
    Jangkauan: 9-50 km
    Peluncuran: 5.000-20.000 ft
employment-3 =
    Jangkauan: 6-14 km (pemandu klasik: 13-14 km)
    Peluncuran: 100-500 ft
employment-4 =
    Jangkauan: 6-41 km
    Peluncuran: 2.000-5.000 ft
employment-5 =
    Jangkauan: 5-10 km
    Peluncuran: 2.000-5.000 ft
employment-6 =
    Jangkauan: 1,5 km sampai 2,5 kali ketinggian, LOCK tetap (14 km dari 15.000 ft, 18 km dari 25.000 ft)
    Pelepasan: 15.000-25.000 ft
employment-8 =
    Jangkauan: 0,9-1,3 km sebelum landasan
    Pelepasan: 200-500 ft
employment-9 =
    Jangkauan: 5-11 km sebelum sasaran
    Pelepasan: 3.000-20.000 ft
employment-12 =
    Jangkauan: 0,9-2,2 km sebelum sasaran
    Pelepasan: 100-500 ft
employment-16 = Jangkauan: foto dari 2-8 km (semakin banyak lawan, semakin dekat), hidung ke arah sasaran
employment-18 = Jangkauan: lepaskan saat "Drop supplies now", dalam jarak 4 km dari zona jatuh
employment-20 =
    Jangkauan: 4-8 km
    Peluncuran: 2.000-3.000 ft
employment-guided-cluster =
    Jangkauan: 1,5 km sampai 2,5 kali ketinggian, LOCK tetap (3,7 km dari 3.000 ft, 6 km dari 5.000 ft)
    Pelepasan: 3.000-5.000 ft
employment-medium-retarded =
    Jangkauan: 1,1-1,6 km sebelum sasaran
    Pelepasan: 300-1.000 ft
employment-low-retarded =
    Jangkauan: 0,9-1,3 km sebelum sasaran
    Pelepasan: 200-500 ft

## Hardpoint

hardpoint-left-bay = Bay kiri
hardpoint-right-bay = Bay kanan
hardpoint-left-wing-bay = Bay sayap kiri
hardpoint-right-wing-bay = Bay sayap kanan
hardpoint-station-1-left-wingtip = Station 1, ujung sayap kiri
hardpoint-station-2-left-outer-wing = Station 2, sayap kiri luar
hardpoint-station-3-left-wing = Station 3, sayap kiri
hardpoint-station-4-left-inner-wing = Station 4, sayap kiri dalam
hardpoint-station-5-centreline = Station 5, garis tengah
hardpoint-station-6-right-inner-wing = Station 6, sayap kanan dalam
hardpoint-station-7-right-wing = Station 7, sayap kanan
hardpoint-station-8-right-outer-wing = Station 8, sayap kanan luar
hardpoint-station-9-right-wingtip = Station 9, ujung sayap kanan
hardpoint-station-1-left-wingtip-rail = Station 1, rel ujung sayap kiri
hardpoint-station-2-left-outer-pylon = Station 2, pylon kiri luar
hardpoint-station-3-left-inner-pylon = Station 3, pylon kiri dalam
hardpoint-station-4-right-inner-pylon = Station 4, pylon kanan dalam
hardpoint-station-5-right-outer-pylon = Station 5, pylon kanan luar
hardpoint-station-6-right-wingtip-rail = Station 6, rel ujung sayap kanan
hardpoint-tornado-left-wing-rail = Sayap kiri, rel Sidewinder
hardpoint-tornado-left-wing-pylon = Pylon sayap kiri
hardpoint-tornado-left-shoulder-forward = Bahu kiri, depan
hardpoint-tornado-left-shoulder-aft = Bahu kiri, belakang
hardpoint-tornado-right-shoulder-aft = Bahu kanan, belakang
hardpoint-tornado-right-shoulder-forward = Bahu kanan, depan
hardpoint-tornado-right-wing-pylon = Pylon sayap kanan
hardpoint-tornado-right-wing-rail = Sayap kanan, rel Sidewinder
hardpoint-a10-1-left-outer-wing = Station 1, sayap kiri luar
hardpoint-a10-2-left-wing = Station 2, sayap kiri
hardpoint-a10-3-left-wing = Station 3, sayap kiri
hardpoint-a10-4-left-centre-wing = Station 4, sayap kiri tengah
hardpoint-a10-5-left-fuselage = Station 5, badan pesawat kiri
hardpoint-a10-6-centreline = Station 6, garis tengah
hardpoint-a10-7-right-fuselage = Station 7, badan pesawat kanan
hardpoint-a10-8-right-centre-wing = Station 8, sayap kanan tengah
hardpoint-a10-9-right-wing = Station 9, sayap kanan
hardpoint-a10-10-right-wing = Station 10, sayap kanan
hardpoint-a10-11-right-outer-wing = Station 11, sayap kanan luar
hardpoint-av8b-1-left-rail = Station 1, rel Sidewinder kiri
hardpoint-av8b-3-left-middle-wing = Station 3, sayap kiri, tengah
hardpoint-av8b-4-left-inboard-wing = Station 4, sayap kiri, dalam
hardpoint-av8b-6-right-inboard-wing = Station 6, sayap kanan, dalam
hardpoint-av8b-7-right-middle-wing = Station 7, sayap kanan, tengah
hardpoint-av8b-9-right-rail = Station 9, rel Sidewinder kanan
hardpoint-f22-left-side-bay = Bay samping kiri (Sidewinder)
hardpoint-f22-left-main-bay = Bay utama, bagian kiri
hardpoint-f22-right-main-bay = Bay utama, bagian kanan
hardpoint-f22-right-side-bay = Bay samping kanan (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Station 4, bay kiri, luar
hardpoint-f35c-5-left-inner-bay = Station 5, bay kiri, dalam (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Station 7, bay kanan, dalam (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Station 8, bay kanan, luar
hardpoint-fa18e-8-right-inner-wing = Station 8, sayap kanan dalam
hardpoint-fa18e-10-right-outer-wing = Station 10, sayap kanan luar
hardpoint-fa18e-11-right-wingtip = Station 11, ujung sayap kanan
hardpoint-a6-1-left-outer-wing = Station 1, sayap kiri luar
hardpoint-a6-2-left-inner-wing = Station 2, sayap kiri dalam
hardpoint-a6-4-right-inner-wing = Station 4, sayap kanan dalam
hardpoint-a6-5-right-outer-wing = Station 5, sayap kanan luar
hardpoint-f14-1a-left-shoulder = Station 1A, rel bahu kiri
hardpoint-f14-1b-left-glove = Station 1B, pilon pangkal sayap kiri
hardpoint-f14-2-left-nacelle = Station 2, nacelle kiri
hardpoint-f14-3-left-front-tunnel = Station 3, terowongan depan, kiri
hardpoint-f14-4-left-rear-tunnel = Station 4, terowongan belakang, kiri
hardpoint-f14-5-right-rear-tunnel = Station 5, terowongan belakang, kanan
hardpoint-f14-6-right-front-tunnel = Station 6, terowongan depan, kanan
hardpoint-f14-7-right-nacelle = Station 7, nacelle kanan
hardpoint-f14-8b-right-glove = Station 8B, pilon pangkal sayap kanan
hardpoint-f14-8a-right-shoulder = Station 8A, rel bahu kanan
hardpoint-f111-3a-left-rail = Station 3A, rel Sidewinder kiri
hardpoint-f111-3-left-outer-wing = Station 3, sayap kiri luar
hardpoint-f111-4-left-inner-wing = Station 4, sayap kiri dalam
hardpoint-f111-5-right-inner-wing = Station 5, sayap kanan dalam
hardpoint-f111-6-right-outer-wing = Station 6, sayap kanan luar
hardpoint-f111-6a-right-rail = Station 6A, rel Sidewinder kanan
hardpoint-f4-1-left-outboard = Station 1, pylon luar kiri
hardpoint-f4-2a-left-outer-rail = Station 2A, rel Sidewinder luar kiri
hardpoint-f4-2-left-inboard = Station 2, pylon dalam kiri
hardpoint-f4-2b-left-inner-rail = Station 2B, rel Sidewinder dalam kiri
hardpoint-f4-3-left-forward-well = Station 3, ceruk Sparrow depan kiri
hardpoint-f4-4-left-aft-well = Station 4, ceruk Sparrow belakang kiri
hardpoint-f4-5-centreline = Station 5, garis tengah
hardpoint-f4-6-right-aft-well = Station 6, ceruk Sparrow belakang kanan
hardpoint-f4-7-right-forward-well = Station 7, ceruk Sparrow depan kanan
hardpoint-f4-8b-right-inner-rail = Station 8B, rel Sidewinder dalam kanan
hardpoint-f4-8-right-inboard = Station 8, pylon dalam kanan
hardpoint-f4-8a-right-outer-rail = Station 8A, rel Sidewinder luar kanan
hardpoint-f4-9-right-outboard = Station 9, pylon luar kanan
hardpoint-f15e-2a-left-outer-rail = Station 2A, rel rudal luar kiri
hardpoint-f15e-2-left-wing = Station 2, pylon sayap kiri
hardpoint-f15e-2b-left-inner-rail = Station 2B, rel rudal dalam kiri
hardpoint-f15e-lcft-outer = Tangki konformal kiri, baris luar
hardpoint-f15e-lcft-inner = Tangki konformal kiri, baris dalam
hardpoint-f15e-3c-left-forward-cft = Station 3C, tangki konformal kiri, rudal depan
hardpoint-f15e-4c-left-aft-cft = Station 4C, tangki konformal kiri, rudal belakang
hardpoint-f15e-7c-right-aft-cft = Station 7C, tangki konformal kanan, rudal belakang
hardpoint-f15e-6c-right-forward-cft = Station 6C, tangki konformal kanan, rudal depan
hardpoint-f15e-rcft-inner = Tangki konformal kanan, baris dalam
hardpoint-f15e-rcft-outer = Tangki konformal kanan, baris luar
hardpoint-f15e-8b-right-inner-rail = Station 8B, rel rudal dalam kanan
hardpoint-f15e-8-right-wing = Station 8, pylon sayap kanan
hardpoint-f15e-8a-right-outer-rail = Station 8A, rel rudal luar kanan
hardpoint-c5-hold = Ruang kargo (palet jatuhan udara)
hardpoint-ch47-cabin = Kabin (pasukan payung)
weapon-role-21 = Udara-ke-udara, pengarah inframerah, jangkauan sangat pendek
employment-21 = Jangkauan: 1-6 km, lebih jauh dari depan
loadout-none-in-stock = (stok habis)
loadout-empties = Mengosongkan stasiun { $stations } saat dimuat
loadout-empties-two = Mengosongkan stasiun { $first } dan { $second } saat dimuat
hardpoint-oh58-left-pylon = Pilon senjata kiri
hardpoint-oh58-right-pylon = Pilon senjata kanan
hardpoint-mh60r-left-outer = Stasiun luar kiri (peluncur Hellfire)
hardpoint-mh60r-left-inner = Stasiun dalam kiri
hardpoint-mh60r-right-inner = Stasiun dalam kanan
hardpoint-typhoon-5-left-front-fuselage = Station 5, badan pesawat kiri, depan
hardpoint-typhoon-6-left-rear-fuselage = Station 6, badan pesawat kiri, belakang
hardpoint-typhoon-7-centreline = Station 7, garis tengah
hardpoint-typhoon-8-right-rear-fuselage = Station 8, badan pesawat kanan, belakang
hardpoint-typhoon-9-right-front-fuselage = Station 9, badan pesawat kanan, depan
hardpoint-typhoon-10-right-inner-wing = Station 10, sayap kanan dalam
hardpoint-typhoon-11-right-wing = Station 11, sayap kanan
hardpoint-typhoon-12-right-wing = Station 12, sayap kanan
hardpoint-typhoon-13-right-outer-wing = Station 13, sayap kanan luar
weapon-role-22 = Pod senapan mesin: ditembakkan seperti meriam, searah hidung
employment-22 = Jangkauan: hingga 1,5 km, 500 peluru per pod
weapon-role-23 = Senjata pemicu sensor: empat puluh skeet menembak ke bawah ke kendaraan
employment-23 =
    Dipandu ke titik yang ditandai pod penargetan saat dilepas
    Pelepasan: di atas ketinggian ledak di halaman SMS (500-3.000 ft)
weapon-role-24 = Torpedo ringan: turun dengan parasut, mencari di bawah air dan mengarah ke kapal selam
employment-24 =
    Diprogram di halaman WPN operator sensor: arah, jeda aktivasi, pola pencarian
    Pelepasan: di atas air, di bawah 300 ft dan 100 kt
weapon-role-25 = Rudal serang darat jarak jauh: terbang ke sasarannya, lalu pilot mengarahkannya lewat gambar pencarinya
employment-25 =
    Diprogram di halaman SLAM: ketinggian jelajah, jarak pencari aktif, sasaran utama atau sekunder
    Jangkauan: hingga 250 km, empat di udara sekaligus
weapon-role-26 = Bom luncur: meluncur ke titik yang ditentukan; jangkauannya bertambah dengan ketinggian dan kecepatan pelepasan
employment-26 =
    Diarahkan ke titik pod atau kuncian darat, jika tidak ke sasaran utama
    Jangkauan: sekitar 20 km rendah, hingga 130 km dari ketinggian; pertahanan udara bisa menembaknya jatuh
weapon-role-27 = Umpan yang diluncurkan dari udara: terbang dengan jejak pesawat ke pertahanan udara dan menarik rudalnya
employment-27 =
    Terbang ke titik yang ditentukan, lalu lurus hingga 10 menit
    Tidak berbahaya bagi sasaran
weapon-role-28 = Pasukan payung: satu regu prajurit yang diterjunkan di atas tempat yang mereka rebut
employment-28 =
    Dari pintu C-5 (dua regu) atau rampa CH-47 (satu regu) di atas zona penerjunan
    Terjun antara 500 dan 1500 ft di atas tanah, di bawah 150 kt; sebagian besar regu harus mendarat di zona
weapon-role-29 = Pod pengacau taktis: memangkas radar yang dikacau hingga jarak tembus-bakarnya
employment-29 =
    Diatur di halaman JAM: satu radar atau sektor per pod, nyala atau mati
    Mengacau membuatmu terlihat dari lebih jauh
weapon-role-30 = Dispenser serang lapangan udara: menebar bom kecil pembuat kawah dan ranjau antitank berparasut di jalur 500 m
employment-30 =
    Tetap di pylon dan menebar selama dua detik; terbang datar dan rendah di atas sasaran
    Dari ketinggian paling tinggi 1000 ft di atas tanah; tiga kawah menutup landasan, ranjau menunggu kendaraan
weapon-role-31 = Roket 70 mm tanpa pemandu dalam pod: berpasangan atau beruntun melawan kendaraan dan pasukan di tempat terbuka
employment-31 =
    Bidik dengan retikel roket (CCIP): menunjukkan tempat roket yang ditembakkan sekarang jatuh
    Tekan untuk sepasang, tahan untuk tembakan beruntun; terbaik dari menukik landai dalam 4 km
weapon-role-32 = Roket 70 mm berpemandu laser: masing-masing mengarah ke titik laser pod penjejak sasaran
employment-32 =
    Arahkan pod penjejak ke sasaran dan tembak searah hidung; roket berbelok ke titik itu
    Hingga 6 km; tahan pod pada sasaran sampai mengenai
weapon-role-33 = Bom jatuh bebas 1000 lb
weapon-role-34 = Bom jatuh bebas 2000 lb
weapon-role-35 = Rudal anti-radiasi: radar dan situs SAM, pada jarak dekat
employment-35 =
    Jangkauan: 9-20 km
    Peluncuran: 3.000-10.000 ft
weapon-role-36 = Roket 127 mm tanpa pemandu dalam pod: berpasangan atau beruntun melawan kendaraan dan pasukan di tempat terbuka
employment-36 =
    Bidik dengan retikel roket (CCIP): menunjukkan tempat roket yang ditembakkan sekarang jatuh
    Tekan untuk sepasang, tahan untuk tembakan beruntun; terbaik dari menukik landai dalam 6 km
weapon-role-37 = Rudal anti-radiasi dari Sidewinder: radar dan situs SAM, dari helikopter atau ketinggian rendah
employment-37 =
    Jangkauan: 1-10 km
    Di bawah 1.000 ft ia menanjak lalu menukik ke radar dari atas
# AIM-54C Phoenix
weapon-role-38 = Udara-ke-udara, dipandu radar, jarak jauh: hingga enam sasaran sekaligus
employment-38 =
    Jangkauan: 2-76 km, lebih jauh dari depan
    Radar memandunya di jejaknya; pencarinya sendiri dari 10 nmi (PH ACT: sejak lepas rel)
# AIM-7M Sparrow
weapon-role-39 = Udara-ke-udara, pemandu radar semi-aktif, jarak menengah
employment-39 =
    Jangkauan: 1-31 km, lebih jauh dari depan
    Pertahankan pelacakan sasaran tunggal radar sampai kena
# AIM-174B
weapon-role-40 = Udara-ke-udara, dipandu radar, jarak jauh
employment-40 = Jangkauan: 3-112 km, lebih jauh dari depan
# ALARM
weapon-role-41 = Rudal anti-radiasi dengan mode menunggu: radar dan situs SAM
employment-41 =
    Jangkauan: 9-32 km ke radar yang terkunci
    Jika tidak, ia naik di atas titik, menggantung 30 s di parasutnya dan menukik ke radar yang menyala di bawah
# MICA IR
weapon-role-42 = Udara-ke-udara, pemandu inframerah, jarak menengah
employment-42 = Jangkauan: 1-22 km, lebih jauh dari depan
# MICA EM
weapon-role-43 = Udara-ke-udara, pemandu radar, jarak menengah
employment-43 = Jangkauan: 1-36 km, lebih jauh dari depan
# AASM Hammer
weapon-role-44 = Bom luncur: meluncur ke titik yang ditentukan; jangkauannya bertambah dengan ketinggian dan kecepatan pelepasan
employment-44 =
    Diarahkan ke titik pod atau kuncian darat, jika tidak ke sasaran utama
    Jangkauan: sekitar 14 km rendah, hingga 55 km dari ketinggian; pertahanan udara bisa menembaknya jatuh
# Meteor
weapon-role-45 = Udara-ke-udara, dipandu radar, jarak jauh
employment-45 = Jangkauan: 1-72 km, lebih jauh dari depan
# ASRAAM
weapon-role-46 = Udara-ke-udara, pemandu inframerah, jarak pendek
employment-46 = Jangkauan: 1-27 km, lebih jauh dari depan
loadout-wingmen = WINGMAN
    .facts = 1 sampai 3 wingman AI dengan pesawat dan persenjataan yang sama lepas landas bertahap bersama Anda (atau bergabung di udara) dan terbang dalam formasi V; menu radio ({ KEY("RadioMenu") }) memberi mereka perintah

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Kumpulkan intelijen atas sasaran yang dilacak DLIR
employment-sigint =
    Pilih SIGINT POD; Enter menyalakan dan mematikan pengumpulan.
    Buka ruang bom dan pertahankan kuncian sasaran pengintaian di DLIR, dalam jarak pengumpulan.
    Tertutup medan, memori, pelacakan hilang, cuaca, dan pintu tertutup menjeda pengumpulan; kemajuan disimpan per sasaran.
    Jarak dan waktu yang dibutuhkan bergantung pada kesulitan; lihat kemajuan di MFD tengah.
