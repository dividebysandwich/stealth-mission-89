# Misi kustom: MISI KUSTOM di menu utama, daftar misi pemain dan editor misi
# (src/custom_mission/), serta taklimat misi kustom
# (crates/stealth-mission/src/custom.rs).

## Menu utama

menu-custom-mission = MISI KUSTOM
    .facts =
        Misi yang kamu buat sendiri di editor misi
        Tempatkan unit, atur rutenya, pilih sasarannya
        Simpan, ekspor, dan impor sebagai file

## Daftar

cust-list-note = MISI-MISIMU
cust-none = Belum ada misi kustom. Tekan BARU untuk membuatnya.
cust-unnamed = (tanpa nama)
cust-row = { $theater } · { $date } { $time } · { $units } unit
cust-row-issues = { $count } hal harus diperbaiki sebelum misi bisa diterbangkan
cust-unreadable = Tidak dapat dibaca: { $error }
cust-new = BARU
    .facts =
        Misi baru di editor
cust-edit = SUNTING
    .facts =
        Membuka misi di editor
cust-copy = SALIN
    .facts =
        Menyimpan salinan misi dengan nama baru
cust-delete = HAPUS
    .facts =
        Menghapus misi (bertanya dulu)
cust-delete-confirm = BENAR-BENAR HAPUS
cust-export = EKSPOR
    .facts =
        Menulis misi ke file JSON untuk dibagikan
cust-import = IMPOR
    .facts =
        Membaca misi dari file JSON
        Di desktop: dari folder ekspor, atau jatuhkan file ke jendela
cust-fly = TERBANG
    .facts =
        Menerbangkan misi
    .issues = Perbaiki dulu yang ditunjukkan editor
cust-exported = Diekspor ke { $path }
cust-downloaded = Diekspor: browser menyimpan file
cust-copied = Disalin ke clipboard
cust-import-none = Tidak ada file JSON untuk diimpor di { $path }
cust-import-pick = Pilih file untuk diimpor:
cust-paste = Tempel JSON misi:
cust-imported = "{ $name }" diimpor
cust-import-failed = Tidak dapat mengimpor: { $error }

## Editor

cust-editor = EDITOR MISI
cust-unsaved = BELUM TERSIMPAN
cust-name = Nama
    .hint = Nama misi
cust-save = SIMPAN
    .facts =
        Menyimpan misi di misi-misimu
    .unnamed = Beri nama misi terlebih dahulu
cust-saved = Tersimpan
cust-leave-unsaved = Misi memiliki perubahan yang belum disimpan.
cust-leave = KELUAR TANPA MENYIMPAN
cust-theater-clears = Teater atau era lain menghapus unit, pihak lapangan terbang, dan sasaran.
cust-change-theater = GANTI
cust-page-mission = MISI
cust-page-units = UNIT
cust-date = Tanggal
cust-year = T
cust-month = B
cust-day = H
cust-defences = Pertahanan teater
    .switch = PERTAHANAN TEATER
    .facts =
        Situs SAM milik teater itu sendiri dan meriam di sekitar tempat-tempat musuh
        Setiap situs ikut pihak lapangan terbang terdekatnya
cust-briefing = Taklimat
    .hint = Apa yang diberitahukan kepada pilot sebelum terbang
cust-help-mission = Atur teater, tanggal, dan cuaca di sini, lalu tempatkan unit di halaman UNIT. Klik lapangan terbang di peta untuk mengatur pihaknya.
cust-blue = BIRU
cust-red = MERAH
cust-cat-player = Pesawatmu
cust-cat-aircraft = Pesawat
cust-cat-helicopters = Helikopter
cust-cat-air-defence = Pertahanan udara
cust-cat-armour = Lapis baja
cust-cat-ships = Kapal
cust-cat-structures = Bangunan
cust-player-placed = Pesawatmu sudah ditempatkan: yang kedua harus dihapus.
cust-other-side-types = Tipe pihak lawan:
cust-battery = Baterai { $system }
cust-red-sam-sites = Baterai dari daftar ini dapat berdiri di mana saja, peluncurnya mengelilingi radarnya. Situs SAM milik wilayah itu sendiri juga dapat diaktifkan: klik salah satunya di peta.
cust-help-place = Klik di peta untuk menempatkannya.
cust-help-units = Pilih unit, lalu klik di peta untuk menempatkannya.
cust-in-water = Ini berada di air: tempatnya di darat.
cust-ship-aground = Kapal ini atau sebagian rutenya berada di darat: kapal memerlukan air.
cust-help-route = Klik di peta untuk menambah waypoint. ESC jika selesai.
cust-help-pick = Klik sasaran di peta.
cust-help-select = Klik unit, lapangan terbang, situs SAM, atau tempat di peta. Seret unit dan waypoint untuk memindahkannya.
cust-nothing-selected = Tidak ada yang dipilih
cust-primary = UTAMA
cust-secondary-optional = SEKUNDER (OPSIONAL)
cust-defend = PERTAHANKAN
    .facts =
        Harus selamat, bukan dihancurkan
        Tercapai setelah sekian menit, atau saat penyerang habis
cust-defend-row = Pertahankan: { $target } ({ $minutes } min)
cust-target = Sasaran
cust-owner = Pihak
cust-sam-site = Situs SAM
cust-place = Tempat
cust-sam-radar = Sistem SAM
cust-site-off = Mati
cust-site-theater = Bawaan teater
cust-site-help = Situs musuh dengan sistem ini berdiri di sini saat misi dimulai.
cust-player-unit = Pesawatmu
cust-side = Pihak
cust-type = Jenis
cust-waiting-soldier = Animasi prajurit
cust-soldier-lookout = 1. Mengamati cakrawala
cust-soldier-kneeling = 2. Berlutut sambil melambai
cust-soldier-waving = 3. Berdiri sambil melambai
cust-cat-rescue = Penyelamatan
cust-soldier = Prajurit yang menunggu
cust-soldier-placed = Prajurit sudah ditempatkan: satu misi hanya punya satu.
cust-soldier-help = Prajurit kawan yang harus dijemput: daratkan helikopter kurang dari 40 m darinya dan diam selama 10 detik.
cust-soldier-only-target = Penjemputannya adalah satu-satunya tujuan misi.
cust-issue-two-soldiers = hanya satu prajurit yang bisa menunggu jemputan
cust-issue-soldier-target = prajurit harus menjadi satu-satunya tujuan
cust-issue-soldier-settings = hapus prajurit lalu tempatkan lagi
cust-issue-soldier-helicopter = diperlukan helikopter untuk menjemput prajurit
cust-aircraft = Pesawat
cust-count = pesawat
cust-wingmen = wingman
cust-vehicles = kendaraan
cust-start = Mulai
cust-start-air = DI UDARA
cust-start-ground = LAPANGAN TERBANG
cust-start-carrier = KAPAL INDUK
cust-starts-at = Mulai di { $base }
cust-snap-other = Tidak ada pangkalan pihaknya di sana: mulai di pangkalan pihak lawan.
cust-snap-none = Tidak ada pangkalan seperti itu di teater: mulai di udara.
cust-heading = Haluan
cust-delay = Mulai setelah
cust-route = Rute
cust-add-waypoints = TAMBAH WAYPOINT
    .facts =
        Lalu klik di peta untuk menambah waypoint
        Seret waypoint untuk memindahkannya, klik kanan menghapusnya
cust-adding-waypoints = SELESAI MENAMBAH
cust-loop = ULANG
    .facts =
        Setelah waypoint terakhir, unit menerbangi (mengendarai) rutenya lagi
cust-action-continue = Lanjutkan
cust-action-attack = Serang
cust-action-cap = CAP
cust-action-armed-recon = Pengintaian bersenjata
cust-action-sead = SEAD
cust-action-hold = Tahan posisi
cust-action-land = Mendarat
cust-remove-waypoint = Hapus waypoint
cust-no-target = Belum ada sasaran
cust-pick = PILIH
cust-lands-at = Mendarat di { $base }
cust-altitude = Ketinggian
cust-delete-unit = HAPUS UNIT
cust-ready = Siap terbang.
cust-issues = Perlu diperbaiki:
cust-issue-no-player = tempatkan pesawatmu (UNIT, Pesawatmu)
cust-issue-two-players = hanya satu pesawat yang bisa menjadi milikmu
cust-issue-no-primary = pilih sasaran utama
cust-issue-missing-target = sebuah sasaran hilang
cust-issue-no-base = { $unit } tidak punya pangkalan untuk memulai
cust-issue-enemy-base = { $unit } mulai di pangkalan pihak lawan
cust-issue-player-loop = rutemu tidak bisa diulang
cust-issue-theater = teater tidak dikenal
cust-zoom-in = Perbesar
cust-zoom-out = Perkecil
cust-zoom-fit = Seluruh teater

## Taklimat

cust-briefing-title = Misi Kustom
cust-briefing-none = Tidak ada
cust-briefing-primary = Hancurkan: { $targets }
cust-briefing-secondary = Sekunder: { $targets }
cust-briefing-defend = Pertahankan: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Pesawat serang musuh diperkirakan datang ke { $place }. Kuasai udara di atasnya sampai mereka dipukul mundur: satu saja yang lolos dapat melumpuhkannya.
scen-intercept = Peringatan dini melaporkan { $aircraft } menuju { $place }. Tembak jatuh sebelum mereka tiba.
scen-escorted = Pesawat tempur mengawal mereka.
scen-cas-column = Konvoi musuh berisi { $count } kendaraan lapis baja bergerak di dekat { $place }. Temukan dan hancurkan.
scen-cas-group = { $count } kendaraan lapis baja musuh berkumpul di sekitar { $place }. Hancurkan sebelum mereka bergerak lagi.
scen-armour = { $count } kendaraan lapis baja dekat { $place }
