vd-title = SUARA
vd-back = Kembali ke opsi
vd-radio-voices = Suara radio
vd-none-yet = Belum ada suara: unduh satu di bawah. Sampai saat itu panggilan berupa teks.
vd-pilot = PILOT
vd-controllers = PENGENDALI
vd-none = Tidak ada (hanya teks)
vd-speaker = pembicara
    .one = Salah satu pembicara suara (seret, atau klik dan ketik)
    .corpus = { $corpus } dalam rekaman
    .preview = Pratinjau untuk mendengarnya
vd-preview = PRATINJAU
    .facts = Dengarkan di radio
vd-vary = Pengendali berbeda di setiap stasiun
    .facts =
        Menara, pendekatan, keberangkatan, dan GCA masing-masing berbicara dengan pembicara suara yang berbeda
        Menara memakai yang dipilih di atas
vd-installed = Terpasang
vd-licence-unknown = Lisensi tidak diketahui: lihat MODEL_CARD suara
vd-speakers = Pembicara: { $count }
vd-beside-game = di samping gim
    .facts = Ditemukan di folder suara di samping gim: hapus di sana
vd-keep = SIMPAN
vd-delete =
    .facts = Menghapus berkasnya (bertanya lagi)
vd-deleted = { $name } dihapus
vd-download = Unduh
vd-no-folder = Tidak ada folder untuk menyimpan suara (tanpa direktori rumah)
vd-download-button = UNDUH
    .facts =
        Dari huggingface.co/rhasspy/piper-voices
        Diperiksa sebelum digunakan
vd-open = BUKA
    .facts =
        Membuka folder suara
        Suara Piper (.onnx dengan .onnx.json-nya) yang ditaruh di sini juga ditemukan
vd-folder = Folder suara: { $path }
vd-downloading = Mengunduh { $name }
vd-installed-ok = { $name } terpasang
vd-cancelled = { $name }: unduhan dibatalkan
vd-failed = { $name }: unduhan gagal: { $error }
vr-pilot = Pilot { $id }
vr-on-radio = { $name } di radio
vr-transmitting = Memancar
vr-microphone = Mikrofon: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Mendengarkan...
vo-not-an-order = Suara: bukan perintah
vo-heard = Suara: "{ $words }" bukan perintah
vo-nothing-heard = Suara: tidak ada yang terdengar
vo-unavailable = Suara: "{ $order }" tidak bisa dipanggil sekarang
vo-no-model = Perintah suara: unduh model ucapan di OPSI > SUARA
vo-error = Perintah suara: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Menara
# OPTIONS > SOUND.
vo-section = Perintah suara
vo-privacy = Dikenali di komputer Anda: suara Anda tidak dikirim ke mana pun
vo-installed = Model ucapan: Whisper tiny
vo-download = UNDUH MODEL UCAPAN ({ $size } MB)
    .facts =
        Whisper tiny dari OpenAI, dari huggingface.co/onnx-community
        Diperiksa sebelum digunakan
vo-downloading = Mengunduh model ucapan
vo-failed = Unduhan gagal: { $error }
vo-delete =
    .facts = Menghapus berkas model ucapan (bertanya lagi)
vo-mode-off = Mati
    .facts = Tanpa suara: hanya menu radio dan tombol
vo-mode-key = Tekan untuk bicara
    .facts =
        Tahan tombol perintah suara ({ $key }, atau tombol joystick atau VR yang ditetapkan untuknya), ucapkan perintah, lalu lepas
        Ucapkan baris di menu radio, langsung atau setelah nama yang Anda panggil: "Dua, lindungi aku"
        Perintah kokpit juga bisa diucapkan: "Roda pendarat"
vo-mode-auto = Otomatis
    .facts =
        Ucapkan perintah kapan saja: diterima saat Anda berhenti sejenak
        Sebaiknya pakai headset; tidak ada yang didengarkan saat radio berbicara
        Tombol perintah suara juga berfungsi
vo-english = Perintah suara dalam bahasa Inggris
    .facts = Ucapkan perintah dalam bahasa Inggris, apa pun bahasa gimnya
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = DAFTAR PERINTAH
    .facts = Semua kalimat yang bisa diucapkan, dalam bahasa yang dikenali
vo-list-intro = Ucapkan satu kalimat saja, atau setelah nama pihak yang Anda panggil. Perintah yang tersedia bergantung pada pesawat dan situasi.
vo-list-language = Bahasa perintah: { $language }
vo-list-callers = Bisa diawali dengan: { $names }
vo-list-to-pilot = Awak: pilot Anda
vo-list-to-seat = Awak: kursi lainnya
