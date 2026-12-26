# ePubLift desktop — Bahasa Indonesia.
# Every other file has exactly these message ids (a test checks it).
# Technical tokens (EPUB, ISBN, OCR, API, Open Library, Google Books) stay as they are.

app-title = ePubLift

## Modes (same words as the web app)
mode-validate = Validasi
mode-library = Pustaka
mode-repair = Perbaiki
mode-metadata = Metadata
mode-optimize = Optimalkan
mode-ereader = eReader
mode-archive = Arsip
mode-restore = Pulihkan
mode-import = Buat EPUB
nav-modes = Mode
nav-settings = Pengaturan
coming-soon = Hadir di versi berikutnya

## Validate
choose-folder = Pilih folder…
validate = Validasi
stop = Hentikan
no-folder = Tidak ada folder
lib-hint = · { $n } buku · letakkan folder di sini
check-all = Periksa semua
lib-start = Pilih folder buku Anda
lib-start-hint = Pustaka Anda adalah folder berisi buku EPUB. ePubLift mengingatnya dan hanya memeriksa ulang yang berubah. Buku tetap di tempatnya.
tile-ready = Siap
tile-problems = Bermasalah
tile-repair = Perbaikan
repair-auto = Otomatis
repair-manual = Manual
repair-auto-tip = Perbaiki dapat memperbaiki sesuatu di buku-buku ini.
next-by-hand = Perbaikan manual
by-hand-tip = Tidak ada perbaikan otomatis: harus diputuskan oleh manusia. Daftar temuan menunjukkan apa yang salah.
col-author = Penulis
col-lang = Bahasa
col-next = Langkah berikut
col-done = Selesai
done-repaired = Diperbaiki
done-optimized = Dioptimalkan
done-metadata = Diubah
tile-books = Buku
tile-warnings = Peringatan
tile-errors = Galat
progress-ready = Siap
progress-checking = Memeriksa { $done } dari { $total }
progress-done = Selesai · { $total } buku dalam { $secs } dtk
col-title = Judul
col-format = Format
col-size = Ukuran
status-valid = Valid
status-warnings = Peringatan
status-errors = Galat
status-unreadable = Tak terbaca
status-checking = Memeriksa
status-not-checked = Belum diperiksa
sev-fatal = FATAL
sev-error = GALAT
sev-warning = PERINGATAN
detail-counts = · { $errors } galat, { $warnings } peringatan · { $ms } md
detail-none = Tidak ada temuan.
detail-empty = Pilih buku untuk melihat temuannya.
open-in-repair = Buka di Perbaiki
size-mb = { $mb } MB
val-empty = Buka buku, atau letakkan di sini
val-hint = · letakkan buku lain untuk memeriksanya
val-start-hint = Validasi memeriksa satu buku dan tidak menyimpan apa pun. Untuk menyimpan buku dan melihat masalahnya kapan saja, masukkan ke pustaka Anda.
val-many = { $n } item diletakkan: Validasi memeriksa satu buku setiap kali.
val-next = Langkah berikut: { $mode }
open-in-library = Buka di Pustaka
check-first = Periksa yang pertama
tile-epub = EPUB
tile-missing = Metadata kurang
copy-to-library = Salin ke pustaka
in-library = Di pustaka
choose-library = Pilih folder pustaka…
copied-to-library = Disalin ke pustaka sebagai { $file }
library-note = Buku di pustaka Anda diperiksa ulang setiap kali berubah.

## Metadata
open-book = Buka buku…
prev-book = Buku sebelumnya
next-book = Buku berikutnya
step-unsaved = Perubahan belum disimpan: Simpan atau Kembalikan dulu
meta-empty = Buka buku, atau pilih satu di Pustaka
meta-drop = Letakkan EPUB di sini
meta-pick-validate = Pilih di Pustaka
meta-start-hint = Atau, di Pustaka, klik kanan sebuah buku dan pilih Buka di Metadata. Beralih ke Metadata membuka buku yang dipilih di sana.
meta-file = · EPUB { $version } · { $mb } MB
no-cover = Tanpa sampul
replace-cover = Ganti sampul…
f-title = Judul
f-subtitle = Subjudul
subtitle-epub3 = Hanya EPUB 3
f-author = Penulis
f-translator = Penerjemah
f-editor = Penyunting
f-illustrator = Ilustrator
f-sort-as = Urutkan sebagai
f-language = Bahasa
blang-none = Belum diatur
blang-use = Gunakan “{ $tag }”
f-published = Terbit
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = Januari Februari Maret April Mei Juni Juli Agustus September Oktober November Desember
cal-months-day = { cal-months }
cal-weekdays = Sen Sel Rab Kam Jum Sab Min
date-day = { $d } { $month } { $y }
date-month = { $month } { $y }
date-none = Belum diatur
date-year = Hanya tahun
date-month-only = Hanya bulan
date-clear = Hapus
f-publisher = Penerbit
f-series = Seri
f-isbn = ISBN
f-identifier = Pengenal
f-subjects = Subjek
f-description = Deskripsi
desc-rich-note = Ditampilkan sebagai teks biasa: miring, tebal, dan tautan dihapus jika Anda menyuntingnya
fill-gaps = Isi dari Open Library
fill-gaps-google = Isi dari Google Books
enrich-busy = Mencari ISBN { $isbn }…
enrich-no-isbn = Masukkan ISBN yang valid dulu: pencarian menggunakan ISBN
enrich-isbn-digit = Digit terakhir ISBN tidak cocok dengan yang lain: dengan digit ini seharusnya berakhir dengan { $digit }
enrich-off = Open Library dan Google Books keduanya mati di Pengaturan
enrich-done = Diisi dari { $provider }: { $fields }. Periksa, lalu Simpan.
enrich-nothing = { $provider }: tidak ada untuk kolom yang kosong
enrich-lang = beberapa kolom dilewati: edisi yang ditemukan berbahasa lain
enrich-failed = Pencarian gagal: { $reason }
missing = { $n } kolom kurang
revert = Kembalikan
save = Simpan

## Settings
settings = Pengaturan
restore-defaults = Kembalikan bawaan
apply-at-once = Perubahan langsung berlaku
sec-appearance = Tampilan
s-theme = Tema
theme-system = Sistem
theme-light = Terang
theme-dark = Gelap
theme-rosegold = Mawar
theme-gold = Emas
s-text-size = Ukuran teks
size-small = Kecil
size-normal = Normal
size-large = Besar
s-language = Bahasa
lang-system = Sistem ({ $name })
sec-updates = Pembaruan
s-check = Periksa
upd-launch = Saat dibuka
upd-daily = Harian
upd-weekly = Mingguan
upd-never = Tidak pernah
upd-note = Membaca daftar rilis di github.com; tidak mengirim apa pun tentang Anda atau buku Anda. Versi baru dipasang hanya saat Anda memintanya, dan hanya jika tanda tangannya sah: Perbarui dan mulai ulang menaruhnya menggantikan aplikasi; jika folder aplikasi tidak bisa ditulisi, Unduh menyimpannya ke Unduhan. Menurut versi ini: versi uji mengikuti Beta, rilis mengikuti Stable.
upd-store = Aplikasi ini berasal dari Microsoft Store, dan Store memasang pembaruannya. ePubLift tidak mencarinya sendiri.
s-channel = Kanal
upd-ch-build = Menurut versi ini
upd-ch-stable = Stable
upd-ch-beta = Beta
upd-check-now = Periksa sekarang
upd-checking = Memeriksa…
upd-newest = { $version } adalah versi terbaru.
upd-failed = Tidak dapat memeriksa: { $reason }
upd-available = ePubLift { $version } telah rilis
upd-beta = beta
upd-notes = Yang baru
upd-download = Unduh
upd-install = Perbarui dan mulai ulang
upd-installing = Memperbarui…
upd-install-failed = Tidak dapat mengganti aplikasi ({ $reason }); disimpan ke Unduhan: { $file }
upd-restart = ePubLift telah diperbarui. Tutup lalu buka lagi.
upd-move-app = Pindahkan ePubLift ke Applications untuk memperbaruinya di tempat.
upd-page = Halaman rilis
upd-later = Nanti
upd-skip = Lewati versi ini
upd-close = Tutup
upd-downloading = Mengunduh…
upd-downloaded = Diunduh: { $file }
upd-dl-failed = Tidak dapat mengunduh: { $reason }
upd-bad-sig = Tanda tangan unduhan tidak sah; tidak disimpan.
upd-no-file = Versi ini belum punya berkas bertanda tangan untuk komputer ini; ada di halaman rilis.
upd-replace = Tutup ePubLift dan ganti dengan yang baru.
upd-no-notes = Rilis ini tidak punya catatan.
sec-processing = Pemrosesan
s-cores = Inti
cores-note = Pekerjaan massal memakai semua inti kecuali dua secara bawaan.
sec-output = Keluaran
s-save-to = Simpan ke
save-next = Di samping buku
save-folder = Folder ini
s-folder = Folder
s-file-name = Nama berkas
name-keep = Seperti berkasnya
name-title-author = Judul - Penulis
name-author-title = Penulis - Judul
name-isbn = Di akhir nama
s-ascii = Nama ASCII
name-example = Contoh: { $file }
choose = Pilih…
s-target = Target
s-image-format = Format gambar
s-quality = Kualitas gambar
s-compression = Kompresi
comp-balanced = Seimbang
comp-smallest = Terkecil (lambat)
comp-smallest-note = Berkas terkecil, dengan pengodean yang jauh lebih lama: untuk AVIF sekitar tujuh kali lipat, beberapa menit untuk buku dengan banyak gambar. Kualitas gambar tetap sama. Optimalkan menunjukkan kemajuannya, dan Hentikan mengakhirinya tanpa menulis apa pun.
s-fonts = Fon
fonts-cut = Pangkas sesuai buku
fonts-cut-note = Setiap fon tersemat hanya menyimpan karakter yang dipakai buku. Fon yang akan menggambar buku secara berbeda, atau yang lisensinya melarang, dibiarkan apa adanya. Beberapa lisensi fon melarang mengubah fon.
img-keep = Biarkan apa adanya
opt-34-note = EPUB 3.4 masih draf: eksperimental, dan belum semua pembaca mendukungnya.
sec-metadata = Metadata
s-on-save = Saat menyimpan
msave-keep = Simpan aslinya
msave-over = Timpa aslinya
s-open-library = Open Library
s-google-books = Google Books
look-up = Cari kolom yang kurang
s-api-key = Kunci API
api-key-hint = Opsional, untuk lebih banyak permintaan
sec-ocr = Pengenalan teks (OCR)
s-models = Model
models-ready = Terunduh · { $mb } MB
delete-models = Hapus model

## Save
save-done = Disimpan sebagai { $file }
save-updated = { $file } diperbarui
save-over-note = Simpan menimpa aslinya
save-over-name = Simpan menimpa aslinya dan menamainya { $file }
save-renamed = Diganti nama: { $file }
save-nothing = Tidak ada yang disimpan: tidak ada kolom yang berubah
save-required = { $field } tidak boleh kosong: EPUB mewajibkannya
save-removes = Simpan menghapus dari buku: { $fields }
save-bad-isbn = Tidak disimpan: ISBN tidak valid
save-isbn-digit = Tidak disimpan: digit terakhir ISBN tidak cocok dengan yang lain; dengan digit ini seharusnya berakhir dengan { $digit }
save-isbn-uid = Tidak disimpan: ISBN juga merupakan pengenal buku. Pilih Pengenal lain dan simpan, lalu kosongkan ISBN.
save-bad-series = Tidak disimpan: nomor seri harus angka (4, 2.5, 1-6) dan memerlukan nama seri
save-bad-cover = Tidak disimpan: sampul harus JPEG atau PNG hingga 10 MB
save-worse = Tidak disimpan: hasilnya punya lebih banyak galat daripada bukunya
save-failed = Tidak disimpan: { $reason }
cover-new = Sampul baru: { $file } · { $kb } KB
folder-none = Belum ada folder dipilih

## Report
all-findings = Semua temuan ({ $n })
save-report = Simpan laporan…
filter-all = Semua
filter-errors = Galat
filter-warnings = Peringatan
report-saved = Laporan disimpan sebagai { $file }
more-kinds = + { $n } jenis lain

## Table
search-hint = Cari
search-clear = Hapus pencarian
shown = { $shown } dari { $total } ditampilkan

## Book actions
reveal-finder = Tampilkan di Finder
reveal-folder = Tampilkan di folder
revalidate = Validasi lagi
move-to-trash = Pindahkan ke Tempat Sampah
move-to-bin = Pindahkan ke Recycle Bin
trashed = { $file } dipindahkan ke Tempat Sampah
binned = { $file } dipindahkan ke Recycle Bin
undo = Urungkan
trash-failed = Tidak dipindahkan: { $reason }
put-back-failed = Tidak dikembalikan: { $reason }
open-in-metadata = Buka di Metadata

## Validation profile
sec-validation = Validasi
s-profile = Profil
profile-none = Standar
profile-dict = Kamus
profile-edupub = EDUPUB
profile-idx = Indeks
profile-preview = Pratinjau
profile-note = Juga memeriksa buku yang ditulis menurut spesifikasi ekstensi EPUB. Sebagian besar buku cukup Standar.
profile-on = Profil: { $name }

## Next step
go-repair = Lanjut ke Perbaiki
missing-fields = Kurang: { $fields }

## Unique identifier
uid-none = Tidak ada
uid-new-isbn = Buat yang baru dari ISBN
uid-new-short = Baru:
uid-new-random = Buat acak yang baru (saat menyimpan)

## Library
summary-checked = Memeriksa { $new } buku baru dan { $changed } yang berubah
summary-moved = { $n } dipindah
summary-gone = { $n } tidak ada lagi
up-to-date = Terkini · { $total } buku
rules-changed = Aturan berubah (epubveri { $version }): periksa ulang semua { $n } buku? Sekitar { $secs } dtk
recheck-all = Periksa lagi
later = Nanti

## Repair (texts shared with the web page)
rep-working = Memproses…
rep-h-nothing = Tidak ada yang bisa diperbaiki otomatis
rep-h-nothing-valid = Tidak ada yang perlu diperbaiki
rep-nothing = Buku ini punya masalah, tetapi tidak ada yang perbaikannya pasti benar — perlu keputusan manusia. Jalankan Validasi untuk melihatnya.
rep-nothing-valid = EPUB ini sudah lolos validasi. ✓
rep-plan = Perbaikan tersedia: { $n } — aman: { $s }, keputusan Anda: { $d }.
rep-select-all = Pilih semua
rep-select-safe = Hanya yang aman
rep-apply = Terapkan perbaikan terpilih ({ $n })
rep-tier-safe = Aman
rep-tier-decide = Keputusan Anda
rep-out-applied = Diperbaiki
rep-out-skipped = Dilewati
rep-out-reverted = Dibatalkan
rep-reverted-for = Dibatalkan otomatis: menambah temuan { $f }.
rep-none-applied = Tidak ada perbaikan yang diterapkan, jadi buku tidak berubah.
rep-valid = Buku yang diperbaiki lolos validasi.
rep-revealed = Muncul temuan yang selama ini ada di buku: { $n }. Sebuah perbaikan membuat validator bisa memeriksa sebagian buku untuk pertama kali.
rep-again = Cari perbaikan lain →
tile-fatal = Fatal
rep-planning = Mencari perbaikan…
rep-not-valid = Masih ada masalah yang perlu diputuskan manusia: Validasi mencantumkannya.
rep-start-hint = Atau, di Pustaka, pilih buku bergalat lalu beralih ke Perbaiki.

## Optimize
open-in-optimize = Buka di Optimalkan
open-in-ereader = Buka di eReader
go-optimize = Lanjut ke Optimalkan
go-metadata = Lanjut ke Metadata
tile-size = Ukuran
tile-size-after = Sesudah
tile-change = Perubahan
opt-blocked-h = Belum dioptimalkan
opt-blocked-repair = Buku ini punya { $n } galat. Buku bergalat tidak dioptimalkan: mengonversinya bisa memperburuknya. Perbaiki dulu.
opt-blocked-meta = Buku ini punya { $n } galat dan metadata intinya belum lengkap. Lengkapi metadata dulu, lalu perbaiki: buku bergalat tidak dioptimalkan, karena mengonversinya bisa memperburuknya.
opt-copy-note = Tidak ada yang ditulis sampai Anda menyimpan; lalu sebagai berkas baru, aslinya tetap.
opt-over-note = Tidak ada yang ditulis sampai Anda menyimpan; lalu menimpa aslinya.
opt-warnings = Ada { $n } peringatan: tidak menghalangi optimasi.
opt-missing = Metadata kurang: { $fields }. Optimalkan tidak dapat menambahkannya; Metadata bisa.
opt-settings = Ubah di Pengaturan
opt-checking = Memeriksa buku…
opt-working = Mengoptimalkan…
opt-images = { $n } dari { $total } gambar dikonversi
opt-stop = Hentikan
opt-stopped = Dihentikan. Tidak ada yang ditulis.
opt-images-progress = gambar: { $n } dari { $total }
opt-warnings-after = { $n } peringatan tersisa
opt-worse = Tidak disimpan: buku yang dioptimalkan akan punya { $n } galat.
opt-start-hint = Atau, di Pustaka, pilih buku yang valid dan pilih Optimalkan.
why-h = Mengapa ukurannya berubah
why-images = Gambar: { $n } dari { $total } dikonversi
why-images-kept = Gambar, dibiarkan apa adanya dan dikemas ulang
why-added = Berkas yang diwajibkan EPUB 3: { $files }
why-removed = Berkas yang tidak diperlukan lagi: { $files }
why-changed = Berkas teks, gaya, dan paket dinaikkan ke EPUB 3
why-changed-kobo = Berkas teks dengan markah halaman dan statistik Kobo, dinaikkan ke EPUB 3
why-packaging = Berkas yang tidak berubah, dikompres ulang
save-copy = Simpan sebagai salinan
cancel = Batal
preview-ready = Belum disimpan: simpan atau batalkan
opt-nothing-h = Buku ini sudah dioptimalkan
opt-nothing = Dengan pengaturan saat ini tidak ada yang akan berubah; tidak ada yang perlu disimpan.

## About
about = Tentang
about-back = Kembali
rp-title = Laporkan masalah
rp-intro = Ceritakan apa yang sedang Anda lakukan dan apa yang salah. Di bawahnya ada semua yang ikut bersama catatan Anda: versi aplikasi, sistem Anda, pengaturan yang memengaruhi hasil, struktur buku yang terbuka (tidak pernah teksnya), dan galat yang ditampilkan sejak aplikasi dibuka. Tidak ada yang keluar dari komputer Anda sampai Anda membukanya di GitHub atau menyalinnya.
rp-crash = ePubLift tertutup tiba-tiba terakhir kali. Melaporkannya membantu kami memperbaikinya; rincian kerusakannya ada di bawah.
rp-note = Catatan Anda
rp-note-hint = Apa yang Anda lakukan, dan apa yang terjadi?
rp-with-name = Sertakan nama berkas buku
rp-sent = Yang dikirim
rp-github = Buka di GitHub
rp-copy = Salin
rp-copied = Disalin. Tempelkan di MobileRead atau di email.
rp-public = Laporan di GitHub bersifat publik.
about-desktop = Desktop
about-what = Kotak peralatan EPUB untuk pembaca dan penerbit, ditulis dengan Rust: validasi, lengkapi metadata, perbaiki, dan optimalkan buku Anda.
about-license = ePubLift adalah perangkat lunak bebas: Anda boleh menyebarkan dan/atau mengubahnya menurut ketentuan GNU Affero General Public License versi 3 atau (sesuai pilihan Anda) versi yang lebih baru. Perangkat lunak ini TANPA JAMINAN APA PUN.
about-license-text = Teks lisensi
about-third-party = Lisensi pihak ketiga
about-third-party-n = Lisensi pihak ketiga ({ $n })
about-source = Kode sumber
about-privacy-h = Privasi
about-privacy = ePubLift bekerja di komputer ini; buku Anda tidak pernah diunggah. Hanya dua hal yang online: pemeriksaan pembaruan bertanya ke github.com apakah ada versi baru; Isi mengirim ISBN buku ke Open Library atau Google Books saat Anda memintanya. Keduanya tidak mengirim buku Anda.
about-privacy-store = ePubLift bekerja di komputer ini; buku Anda tidak pernah diunggah. Hanya satu hal yang online: Isi mengirim ISBN buku ke Open Library atau Google Books saat Anda memintanya. Buku Anda tidak dikirim. Microsoft Store memperbarui aplikasi ini.
about-support-h = Dukung ePubLift
about-support = ePubLift gratis dan tetap gratis, tanpa iklan atau pelacakan. Jika bermanfaat bagi Anda, Anda bisa mendukung pengembangannya.

## eReader
ere-run = Siapkan untuk Kobo
ere-note = Membuat salinan Kobo (.kepub.epub) dengan markah halaman dan statistik membaca Kobo; bukunya sendiri tetap. Tidak ada yang ditulis sampai Anda menyimpan.
ere-blocked-h = Belum siap untuk eReader
ere-blocked-repair = Buku ini punya { $n } galat. Buku bergalat tidak dikonversi untuk eReader: mengonversinya bisa memperburuknya. Perbaiki dulu.
ere-blocked-meta = Buku ini punya { $n } galat dan metadata intinya belum lengkap. Lengkapi metadata dulu, lalu perbaiki: buku bergalat tidak dikonversi untuk eReader.
ere-missing = Metadata kurang: { $fields }. Akan tampak kosong di pustaka pembaca; Metadata bisa menambahkannya.
ere-worse = Tidak disimpan: salinan Kobo akan punya { $n } galat.
ere-working = Menyiapkan salinan Kobo…
kobo-webp-note = Kobo menampilkan gambar WebP hanya jika plugin WebP terpasang; tanpanya gambar kosong. Biarkan apa adanya kecuali Kobo Anda memilikinya.
s-book-styles = Gaya buku
kobo-styles-kept = Dipertahankan
kobo-styles-kepubify = Seperti kepubify
img-jpeg-note = Gambar WebP, AVIF, dan JPEG XL menjadi JPEG (PNG jika lossless atau transparan); gambar JPEG dan PNG tetap. Buku bisa bertambah besar.
ere-start-hint = Atau, di Pustaka, pilih buku yang valid dan pilih eReader.
opt-errors-stay = Buku ini punya { $n } galat yang tidak bisa diperbaiki Perbaiki: hanya manusia yang bisa. Optimalkan tidak memperbaikinya dan galat tetap di buku; hasilnya disimpan hanya jika tidak ada jenis galat yang bertambah.
ere-errors-stay = Buku ini punya { $n } galat yang tidak bisa diperbaiki Perbaiki: hanya manusia yang bisa. Salinan Kobo mempertahankannya; disimpan hanya jika tidak ada jenis galat yang bertambah.
opt-run-anyway = Tetap optimalkan
ere-run-anyway = Tetap siapkan untuk Kobo
opt-errors-left = { $n } galat tersisa, semuanya sudah ada di buku
opt-alt-revealed = EPUB 3 meminta teks alternatif pada { $n } gambar, yang tidak diperiksa EPUB 2
opt-rose = Tidak disimpan: optimasi akan menambah galat jenis ini: { $kinds }
ere-rose = Tidak disimpan: salinan Kobo akan menambah galat jenis ini: { $kinds }
arc-archive = Arsipkan
open-archive = Buka arsip…
arc-empty-restore = Buka arsip .eparc
arc-start-hint-archive = Buku dikemas menjadi arsip .eparc yang lebih kecil; bukunya sendiri tidak disentuh.
arc-start-hint-restore = Buku dalam arsip .eparc dikembalikan sebagai EPUB, setiap berkas dicocokkan dengan arsip.
arc-note-archive = Tidak ada yang ditulis sampai Anda menyimpan. Sebelum ditawarkan, arsip dibuka lagi di sini dan setiap berkas dibandingkan dengan milik buku.
arc-note-restore = Tidak ada yang ditulis sampai Anda menyimpan. Setiap berkas dicocokkan dengan checksum yang dicatat arsip.
arc-verified-archive = Dibuka lagi untuk diperiksa: semua { $n } berkas buku kembali byte demi byte.
arc-verified-restore = Semua { $n } berkas cocok dengan checksum arsip.
arc-content-exact = Isinya sama; wadah .epub ditulis ulang, jadi berkasnya secara keseluruhan mungkin tidak identik.
arc-restored-valid = Buku yang dipulihkan lolos validasi.
arc-restored-errors = Buku yang dipulihkan punya { $n } galat; galat itu sudah ada saat diarsipkan.
arc-working-archive = Mengarsipkan dan memeriksa…
arc-working-restore = Memulihkan…
open-in-archive = Buka di Arsip
arc-drop-restore = Letakkan arsip .eparc di sini
about-engines-h = Mesin
eng-epubveri = Validator: memeriksa buku terhadap spesifikasi EPUB
eng-epubsana = Perbaikan: mengusulkan perbaikan dan menerapkan yang Anda pilih
eng-imagoverto = Gambar: mengonversinya, mempertahankan aslinya jika lebih baik
eng-kepubverto = Kobo: menyiapkan salinan eReader (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Batal
ok = OK
bat-key = { $n ->
    [one] Perbaiki buku ini
   *[other] Perbaiki { $n } buku ini
}
bat-ask = Perbaiki { $n } buku di tempat? Aslinya dipindahkan ke { $folder }
bat-go = Perbaikan aman
bat-go-all = Semua perbaikan
bat-running = Memperbaiki { $done } dari { $total }…
bat-repaired = { $n } buku diperbaiki
bat-left = { $n } masih bergalat
bat-untouched = { $n } perlu keputusan di Perbaiki
bat-unchanged = { $n } tidak ada yang diperbaiki
bat-failed = { $n } gagal: { $reason }
bat-stopped = dihentikan
bat-show = Tampilkan aslinya
bat-undone = { $n } asli dikembalikan
organize = Atur menurut penulis
org-reading = Membaca penulis: { $done } dari { $total }
org-plan = { $n } buku ke { $folders } folder penulis
org-in-place = { $n } sudah di tempatnya
org-no-author = { $n } tanpa penulis tetap di tempat
org-nothing = Setiap buku sudah di folder penulisnya
org-go = Pindahkan { $n } buku
org-moving = Memindahkan buku…
org-moved = { $n } buku dipindahkan
org-failed = { $n } tidak dipindahkan: { $reason }
org-undone = { $n } buku dikembalikan
org-style-name = Depan Belakang
org-style-sort = Belakang, Depan
col-folder = Folder
col-file = Berkas
col-now-in = Kini di

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Ganti nama
bulk-edit-key = Sunting metadata
bulk-scope-chosen = { $n ->
    [one] Buku yang dipilih
   *[other] { $n } buku yang dipilih
}
bulk-scope-shown = { $n ->
    [one] Buku yang ditampilkan
   *[other] { $n } buku yang ditampilkan
}
bulk-scope-all = Tidak ada pilihan: semua { $n } buku yang ditampilkan
tick-row = Pilih buku ini; dengan Shift, buku di antaranya juga
tick-all = Pilih semua buku yang ditampilkan
tick-none = Kosongkan pilihan
chosen-count = { $n } dipilih
bulk-rename-menu = { $n ->
    [one] Ganti nama…
   *[other] Ganti nama { $n } buku…
}
bulk-edit-menu = Sunting metadata { $n } buku…
bulk-reading = Membaca metadata: { $done } dari { $total }
bulk-by-title = Judul - Penulis
bulk-by-author = Penulis - Judul
bulk-rename-plan = { $n } nama baru
bulk-same-name = { $n } sudah bernama demikian
bulk-no-title = { $n } tanpa judul tetap bernama sama
bulk-unreadable = { $n } tidak dapat dibaca
bulk-rename-nothing = Setiap buku sudah bernama demikian
bulk-rename-go = Ganti nama { $n } buku
bulk-form = Sunting { $n } buku
bulk-form-hint = { $n ->
    [one] Ubah kolom ini di buku ini. Kolom yang dibiarkan Tetap tidak berubah.
   *[other] Ubah kolom ini di semua { $n } buku. Kolom yang dibiarkan Tetap tidak berubah di setiap buku.
}
bulk-keep = Tetap
bulk-set = Atur ke
bulk-clear = Kosongkan
bulk-number = Nomori dari
bulk-add = Tambah
bulk-remove = Hapus
bulk-replace = Ganti dengan
f-series-number = Nomor seri
bulk-hint-list = Pisahkan dengan ;
bulk-hint-language = mis. en, id, pt-BR
bulk-rename-too = Ganti nama berkas juga
bulk-preview = Pratinjau
bulk-back = Kembali
bulk-empty = Kolom yang diatur ke nilai memerlukan nilai
bulk-bad-number = Nomor seri awal harus bilangan bulat
bulk-bad-language = Bahasanya bukan tag bahasa (en, id, pt-BR)
bulk-nothing-chosen = Pilih kolom untuk diubah, atau Ganti nama berkas juga
bulk-file-name = Nama berkas
bulk-change = { $n } buku berubah
bulk-same = { $n } sudah memiliki nilai ini
bulk-refused-n = { $n } dilewati
bulk-refused = dilewati
bulk-refused-required = dilewati: buku memerlukan judul dan bahasa
bulk-refused-series = dilewati: nomor memerlukan nama seri
bulk-nothing = Tidak ada yang diubah
bulk-backup = aslinya dipindahkan ke { $folder }
bulk-save = Simpan { $n } buku
bulk-saving = Menyimpan { $done } dari { $total }…
bulk-saved = { $n } buku disimpan
bulk-renamed = { $n } diganti nama
bulk-worse = { $n } dibiarkan seperti semula: menyimpan akan menambah galat
bulk-undone = { $n } buku dikembalikan
col-new-name = Nama baru
col-now = Sekarang
col-book = Buku
col-field = Kolom
col-new = Baru
