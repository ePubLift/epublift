# ePubLift masaüstü — Türkçe.
# Kimlikler en.ftl ile birebir aynıdır. Teknik terimler (EPUB, ISBN, OCR, API,
# Open Library, Google Books) olduğu gibi kalır. Mod adları web uygulamasıyla aynıdır.

app-title = ePubLift

## Modlar
mode-validate = Doğrula
mode-library = Kitaplık
mode-repair = Onar
mode-metadata = Üst veri
mode-optimize = İyileştir
mode-ereader = E-okuyucu
mode-archive = Arşiv
mode-restore = Geri yükle
mode-import = EPUB Oluştur
nav-modes = Modlar
nav-settings = Ayarlar
coming-soon = Sonraki bir sürümde gelecek

## Doğrula
choose-folder = Klasör seç…
validate = Doğrula
stop = Durdur
no-folder = Klasör yok
lib-hint = { $n ->
    [one] · { $n } kitap · buraya bir klasör bırakın
   *[other] · { $n } kitap · buraya bir klasör bırakın
}
check-all = Hepsini denetle
lib-start = Kitap klasörünüzü seçin
lib-start-hint = Kitaplığınız EPUB kitaplarınızın bulunduğu bir klasördür. ePubLift onları hatırlar ve yalnızca değişeni yeniden denetler. Kitaplar yerlerinde kalır.
tile-ready = Hazır
tile-problems = Sorunlu
tile-repair = Onarım
repair-auto = Otomatik
repair-manual = Elle
repair-auto-tip = Onar bu kitaplarda bir şeyleri düzeltebilir.
next-by-hand = Elle onarım
by-hand-tip = Otomatik düzeltmesi yok, bir insanın karar vermesi gerekiyor. Sorunları Tüm bulgular listeler.
col-author = Yazar
col-lang = Dil
col-next = Sonraki adım
col-done = Yapılan
done-repaired = Onarıldı
done-optimized = İyileştirildi
done-metadata = Düzenlendi
tile-books = Kitap
tile-warnings = Uyarı
tile-errors = Hata
progress-ready = Hazır
progress-checking = { $total } kitaptan { $done } tanesi denetleniyor
progress-done = Bitti · { $total } kitap { $secs } sn'de
col-title = Başlık
col-format = Biçim
col-size = Boyut
status-valid = Geçerli
status-warnings = Uyarılı
status-errors = Hatalı
status-unreadable = Okunamadı
status-checking = Denetleniyor
status-not-checked = Denetlenmedi
sev-fatal = ÖLÜMCÜL
sev-error = HATA
sev-warning = UYARI
detail-counts = · { $errors } hata, { $warnings } uyarı · { $ms } ms
detail-none = Bulgu yok.
detail-empty = Bulgularını görmek için bir kitap seçin.
open-in-repair = Onar'da aç
size-mb = { $mb } MB
val-empty = Bir kitap açın ya da buraya bırakın
val-hint = · yerine başka bir kitabı denetlemek için onu bırakın
val-start-hint = Doğrula tek bir kitabı denetler ve hiçbir şey saklamaz. Kitapları saklamak ve sorunlarını istediğiniz zaman görmek için onları kitaplığınıza koyun.
val-many = { $n ->
    [one] { $n } öğe bırakıldı: Doğrula bir seferde tek kitap denetler.
   *[other] { $n } öğe bırakıldı: Doğrula bir seferde tek kitap denetler.
}
val-next = Sonraki adım: { $mode }
open-in-library = Kitaplık'ta aç
check-first = İlkini denetle
tile-epub = EPUB
tile-missing = Eksik üst veri
copy-to-library = Kitaplığa kopyala
in-library = Kitaplıkta
choose-library = Kitaplık klasörü seç…
copied-to-library = Kitaplığa { $file } olarak kopyalandı
library-note = Kitaplığınızdaki kitaplar her değiştiğinde yeniden denetlenir.

## Üst veri
open-book = Kitap aç…
prev-book = Önceki kitap
next-book = Sonraki kitap
step-unsaved = Kaydedilmemiş değişiklikler var: önce Kaydet ya da Geri al
meta-empty = Bir kitap açın ya da Kitaplık'ta bir kitap seçin
meta-drop = Bir EPUB'u buraya bırakın
meta-pick-validate = Kitaplık'ta seç
meta-start-hint = Ya da Kitaplık'ta bir kitaba sağ tıklayıp "Üst veri'de aç"ı seçin. Kitaplık'ta seçili kitap, Üst veri'ye geçince kendiliğinden açılır.
meta-file = · EPUB { $version } · { $mb } MB
no-cover = Kapak yok
replace-cover = Kapağı değiştir…
f-title = Başlık
f-subtitle = Alt başlık
subtitle-epub3 = Yalnızca EPUB 3
f-author = Yazar
f-translator = Çevirmen
f-editor = Editör
f-illustrator = Çizer
f-sort-as = Sıralama adı
f-language = Dil
blang-none = Belirtilmemiş
blang-use = “{ $tag }” kullan
f-published = Yayın tarihi
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = Ocak Şubat Mart Nisan Mayıs Haziran Temmuz Ağustos Eylül Ekim Kasım Aralık
cal-months-day = { cal-months }
cal-weekdays = Pt Sa Ça Pe Cu Ct Pz
date-day = { $d } { $month } { $y }
date-month = { $month } { $y }
date-none = Belirtilmemiş
date-year = Yalnızca yıl
date-month-only = Yalnızca ay
date-clear = Temizle
f-publisher = Yayınevi
f-series = Seri
f-isbn = ISBN
f-identifier = Kimlik
f-subjects = Konular
f-description = Açıklama
desc-rich-note = Düz metin olarak gösteriliyor: düzenlerseniz italik, kalın ve bağlantılar kalkar
fill-gaps = Boşlukları Open Library'den doldur
fill-gaps-google = Boşlukları Google Books'tan doldur
enrich-busy = ISBN { $isbn } aranıyor…
enrich-no-isbn = Önce geçerli bir ISBN girin: arama ISBN ile yapılıyor
enrich-isbn-digit = ISBN'in son hanesi diğerleriyle uyuşmuyor: bu rakamlarla { $digit } ile bitmeli
enrich-off = Open Library ve Google Books Ayarlar'da kapalı
enrich-done = { $provider } ile dolduruldu: { $fields }. Kontrol edip kaydedin.
enrich-nothing = { $provider }: boş alanlar için bilgi yok
enrich-lang = bazı alanlar atlandı: bulunan baskı başka bir dilde
enrich-failed = Arama başarısız: { $reason }
missing = { $n } alan eksik
revert = Geri al
save = Kaydet

## Ayarlar
settings = Ayarlar
restore-defaults = Varsayılanlara dön
apply-at-once = Değişiklikler hemen uygulanır
sec-appearance = Görünüm
s-theme = Tema
theme-system = Sistem
theme-light = Açık
theme-dark = Koyu
theme-rosegold = Roze
theme-gold = Altın
s-text-size = Yazı boyutu
size-small = Küçük
size-normal = Normal
size-large = Büyük
s-language = Dil
lang-system = Sistem ({ $name })
sec-updates = Güncellemeler
s-check = Denetle
upd-launch = Açılışta
upd-daily = Günlük
upd-weekly = Haftalık
upd-never = Asla
upd-note = github.com'daki sürüm listesini okur; sizin ya da kitaplarınız hakkında hiçbir şey göndermez. Yeni sürüm yalnızca siz isteyince ve imzası tutarsa kurulur: Güncelle ve yeniden başlat onu uygulamanın yerine koyar; uygulamanın klasörüne yazılamıyorsa İndir onu İndirilenler'e kaydeder. Bu sürüme göre: deneme sürümü Beta'yı, resmi sürüm Kararlı'yı izler.
upd-store = Bu uygulama Microsoft Store'dan geldi; güncellemelerini Store kurar. ePubLift kendisi güncelleme aramaz.
s-channel = Kanal
upd-ch-build = Bu sürüme göre
upd-ch-stable = Kararlı
upd-ch-beta = Beta
upd-check-now = Şimdi denetle
upd-checking = Denetleniyor…
upd-newest = { $version } en yeni sürüm.
upd-failed = Denetlenemedi: { $reason }
upd-available = ePubLift { $version } çıktı
upd-beta = beta
upd-notes = Yenilikler
upd-download = İndir
upd-install = Güncelle ve yeniden başlat
upd-installing = Güncelleniyor…
upd-install-failed = Uygulama değiştirilemedi ({ $reason }); İndirilenler'e kaydedildi: { $file }
upd-restart = ePubLift güncellendi. Kapatıp yeniden açın.
upd-move-app = Yerinde güncellemek için ePubLift'i Uygulamalar klasörüne taşıyın.
upd-page = Sürüm sayfası
upd-later = Sonra
upd-skip = Bu sürümü atla
upd-close = Kapat
upd-downloading = İndiriliyor…
upd-downloaded = İndirildi: { $file }
upd-dl-failed = İndirilemedi: { $reason }
upd-bad-sig = İndirilen dosyanın imzası tutmuyor; kaydedilmedi.
upd-no-file = Bu sürümün bu bilgisayar için imzalı dosyası henüz yok; sürüm sayfasında var.
upd-replace = ePubLift'ten çıkıp yenisiyle değiştirin.
upd-no-notes = Bu sürümün notu yok.
sec-processing = İşlem
s-cores = Çekirdek
cores-note = Toplu işler varsayılan olarak iki çekirdek dışında hepsini kullanır.
sec-output = Çıktı
s-save-to = Kayıt yeri
save-next = Kitabın yanına
save-folder = Bu klasöre
s-folder = Klasör
s-file-name = Dosya adı
name-keep = Şimdiki ad
name-title-author = Başlık - Yazar
name-author-title = Yazar - Başlık
name-isbn = Adın sonuna ekle
s-ascii = ASCII adlar
name-example = Örnek: { $file }
choose = Seç…
s-target = Hedef
s-image-format = Görsel formatı
s-quality = Görsel kalitesi
s-compression = Sıkıştırma
comp-balanced = Dengeli
comp-smallest = En küçük (yavaş)
comp-smallest-note = En küçük dosyalar, çok daha uzun bir kodlamayla: AVIF'te yaklaşık yedi kat, çok resimli bir kitapta dakikalar. Görsel kalitesi aynı kalır. İyileştir ne kadar ilerlediğini gösterir; Durdur hiçbir şey yazmadan bitirir.
s-fonts = Fontlar
fonts-cut = Kitaba göre küçült
fonts-cut-note = Gömülü her font yalnızca kitapta geçen karakterleri tutar. Kitabı farklı çizecek ya da lisansı buna izin vermeyen bir font olduğu gibi kalır. Bazı font lisansları fontun değiştirilmesini yasaklar.
img-keep = Olduğu gibi koru
opt-34-note = EPUB 3.4 bir taslak: deneysel; her okuyucu henüz desteklemiyor.
sec-metadata = Üst veri
s-on-save = Kaydederken
msave-keep = Orijinali koru
msave-over = Orijinalin üzerine yaz
s-open-library = Open Library
s-google-books = Google Books
look-up = Eksik alanları ara
s-api-key = API anahtarı
api-key-hint = İsteğe bağlı, daha çok sorgu için
sec-ocr = Metin tanıma (OCR)
s-models = Modeller
models-ready = İndirildi · { $mb } MB
delete-models = Modelleri sil

## Save
save-done = { $file } olarak kaydedildi
save-updated = { $file } güncellendi
save-over-note = Kaydet orijinalin üzerine yazar
save-over-name = Kaydet orijinalin üzerine yazar, yeni adı: { $file }
save-renamed = Dosyanın yeni adı: { $file }
save-nothing = Kaydedilecek bir şey yok: hiçbir alan değişmedi
save-required = { $field } boş bırakılamaz: EPUB bunu zorunlu tutar
save-removes = Kaydet şunları kitaptan siler: { $fields }
save-bad-isbn = Kaydedilmedi: ISBN geçerli değil
save-isbn-digit = Kaydedilmedi: ISBN'in son hanesi diğerleriyle uyuşmuyor; bu rakamlarla { $digit } ile bitmeli
save-isbn-uid = Kaydedilmedi: ISBN aynı zamanda kitabın kimliği. Başka bir Kimlik seçip kaydedin, sonra ISBN’i silin.
save-bad-series = Kaydedilmedi: seri numarası sayı olmalı (4, 2.5, 1-6) ve bir seri adı gerekir
save-bad-cover = Kaydedilmedi: kapak en fazla 10 MB'lık bir JPEG ya da PNG olmalı
save-worse = Kaydedilmedi: sonuçta kitaptakinden daha çok hata vardı
save-failed = Kaydedilmedi: { $reason }
cover-new = Yeni kapak: { $file } · { $kb } KB
folder-none = Klasör seçilmedi

## Report
all-findings = Tüm bulgular ({ $n })
save-report = Raporu kaydet…
filter-all = Tümü
filter-errors = Hatalar
filter-warnings = Uyarılar
report-saved = Rapor { $file } olarak kaydedildi
more-kinds = + { $n } tür daha

## Table
search-hint = Ara
search-clear = Aramayı temizle
shown = { $total } kitaptan { $shown } tanesi gösteriliyor

## Book actions
reveal-finder = Finder'da göster
reveal-folder = Klasörde göster
revalidate = Yeniden doğrula
move-to-trash = Çöp Sepeti'ne taşı
move-to-bin = Geri Dönüşüm Kutusu'na taşı
trashed = { $file } Çöp Sepeti'ne taşındı
binned = { $file } Geri Dönüşüm Kutusu'na taşındı
undo = Geri al
trash-failed = Taşınmadı: { $reason }
put-back-failed = Geri konmadı: { $reason }
open-in-metadata = Üst veri'de aç

## Validation profile
sec-validation = Doğrulama
s-profile = Profil
profile-none = Standart
profile-dict = Sözlük
profile-edupub = EDUPUB
profile-idx = Dizin
profile-preview = Önizleme
profile-note = Bir EPUB uzantı belirtimine göre yazılmış kitapları da denetler. Çoğu kitap için Standart yeterlidir.
profile-on = Profil: { $name }

## Next step
go-repair = Onar'a geç
missing-fields = Eksik: { $fields }

## Unique identifier
uid-none = Yok
uid-new-isbn = ISBN'den yenisini oluştur
uid-new-short = Yeni:
uid-new-random = Rastgele yenisini oluştur (kaydederken)

## Library
summary-checked = { $new } yeni, { $changed } değişmiş kitap denetlendi
summary-moved = { $n } kitap taşınmış
summary-gone = { $n } kitap artık yok
up-to-date = Güncel · { $total } kitap
rules-changed = Kurallar değişti (epubveri { $version }): { $n } kitabın hepsi yeniden denetlensin mi? Yaklaşık { $secs } sn
recheck-all = Yeniden denetle
later = Sonra

## Repair (texts shared with the web page)
rep-working = Çalışıyor…
rep-h-nothing = Otomatik düzeltilecek bir şey yok
rep-h-nothing-valid = Onarılacak bir şey yok
rep-nothing = Bu kitapta sorunlar var ama hiçbirinin doğru olduğundan emin olunan bir düzeltmesi yok — bir insanın karar vermesi gerekiyor. Görmek için Doğrula'yı çalıştırın.
rep-nothing-valid = Bu EPUB zaten doğrulamadan geçiyor. ✓
rep-plan = { $n } düzeltme var: { $s } güvenli, { $d } sizin kararınızı bekliyor.
rep-select-all = Tümünü seç
rep-select-safe = Yalnızca güvenli
rep-apply = Seçili { $n } düzeltmeyi uygula
rep-tier-safe = Güvenli
rep-tier-decide = Sizin kararınız
rep-out-applied = Düzeltildi
rep-out-skipped = Atlandı
rep-out-reverted = Geri alındı
rep-reverted-for = Otomatik geri alındı: bir { $f } bulgusu ekliyordu.
rep-none-applied = Hiçbir düzeltme uygulanmadı, kitap değişmedi.
rep-valid = Onarılan kitap doğrulamadan geçiyor.
rep-revealed = Kitapta hep var olan bulgular ortaya çıktı: { $n }. Bir düzeltme, doğrulayıcının kitabın bir kısmını ilk kez kontrol etmesini sağladı.
rep-again = Daha fazla düzeltme bul →
tile-fatal = Ölümcül
rep-planning = Düzeltmeler aranıyor…
rep-not-valid = Bir insanın karar vermesi gereken sorunlar kaldı: Doğrula onları listeler.
rep-start-hint = Ya da Kitaplık'ta hatalı bir kitap seçip Onar'a geçin.

## Optimize
open-in-optimize = İyileştir'de aç
open-in-ereader = E-okuyucu'da aç
go-optimize = İyileştir'e geç
go-metadata = Üst veri'ye geç
tile-size = Boyut
tile-size-after = Sonra
tile-change = Değişim
opt-blocked-h = Henüz iyileştirilemez
opt-blocked-repair = Bu kitapta { $n } hata var. Hatalı bir kitap iyileştirilmez: dönüştürmek onu daha da bozabilir. Önce onarın.
opt-blocked-meta = Bu kitapta { $n } hata var ve temel üst verisi eksik. Önce üst veriyi tamamlayın, sonra onarın: hatalı bir kitap iyileştirilmez, dönüştürmek onu daha da bozabilir.
opt-copy-note = Kaydedene kadar hiçbir şey yazılmaz; kaydedince yeni bir dosya olarak yazılır, orijinal korunur.
opt-over-note = Kaydedene kadar hiçbir şey yazılmaz; kaydedince orijinalin üzerine yazılır.
opt-warnings = Kitapta { $n } uyarı var; bunlar iyileştirmeyi engellemez.
opt-missing = Eksik üst veri: { $fields }. İyileştir bunları ekleyemez; Üst veri ekleyebilir.
opt-settings = Ayarlar'da değiştir
opt-checking = Kitap denetleniyor…
opt-working = İyileştiriliyor…
opt-images = { $total } görselden { $n } tanesi dönüştürüldü
opt-stop = Durdur
opt-stopped = Durduruldu. Hiçbir şey yazılmadı.
opt-images-progress = görseller: { $n } / { $total }
opt-warnings-after = { $n } uyarı kaldı
opt-worse = Kaydedilmedi: iyileştirilen kitapta { $n } hata olacaktı.
opt-start-hint = Ya da Kitaplık'ta geçerli bir kitap seçip İyileştir'e geçin.
why-h = Boyut neden değişti
why-images = Görseller: { $total } görselden { $n } tanesi dönüştürüldü
why-images-kept = Görseller: olduğu gibi korundu, yeniden paketlendi
why-added = EPUB 3’ün gerektirdiği dosyalar: { $files }
why-removed = Artık gerekmeyen dosyalar: { $files }
why-changed = EPUB 3’e uyarlanan metin, stil ve paket dosyaları
why-changed-kobo = Kobo’nun sayfa ve istatistik işaretleri eklenen, EPUB 3’e uyarlanan metin dosyaları
why-packaging = Değişmeyen dosyalar, yeniden sıkıştırıldı
save-copy = Kopya olarak kaydet
cancel = Vazgeç
preview-ready = Henüz kaydedilmedi: kaydedin ya da vazgeçin
opt-nothing-h = Bu kitap zaten iyileştirilmiş
opt-nothing = Şu anki ayarlarla içinde hiçbir şey değişmiyor; kaydedilecek bir şey yok.

## About
about = Hakkında
about-back = Geri
rp-title = Sorun bildir
rp-intro = Ne yapmaya çalıştığını ve neyin ters gittiğini yaz. Altında notunla birlikte gidecek her şey var: uygulama sürümü, sistemin, sonucu etkileyen ayarlar, açık kitabın yapısı (metni asla) ve uygulama açıldığından beri gösterilen hatalar. GitHub’da açana ya da kopyalayana kadar hiçbir şey bilgisayarından çıkmaz.
rp-crash = ePubLift geçen sefer beklenmedik biçimde kapandı. Bildirmen düzeltmemize yardım eder; çökme ayrıntıları aşağıda.
rp-note = Notun
rp-note-hint = Ne yaptın, ne oldu?
rp-with-name = Kitabın dosya adını ekle
rp-sent = Gönderilecekler
rp-github = GitHub’da aç
rp-copy = Kopyala
rp-copied = Kopyalandı. MobileRead’e ya da bir e-postaya yapıştırabilirsin.
rp-public = GitHub’daki bir bildirim herkese açıktır.
about-desktop = Masaüstü
about-what = Okurlar ve yayıncılar için Rust ile yazılmış bir EPUB araç kutusu: kitaplarınızı doğrulayın, üst verisini tamamlayın, onarın ve iyileştirin.
about-license = ePubLift özgür yazılımdır: GNU Affero Genel Kamu Lisansı'nın 3. sürümü ya da (dilediğiniz takdirde) daha sonraki bir sürümü koşullarıyla yeniden dağıtabilir ve/veya değiştirebilirsiniz. HİÇBİR GARANTİ olmadan sunulur.
about-license-text = Lisans metni
about-third-party = Üçüncü taraf lisansları
about-third-party-n = Üçüncü taraf lisansları ({ $n })
about-source = Kaynak kodu
about-privacy-h = Gizlilik
about-privacy = ePubLift bu bilgisayarda çalışır; kitaplarınız hiçbir yere yüklenmez. Yalnızca iki şey internete çıkar: güncelleme denetimi github.com’a yeni bir sürüm olup olmadığını sorar; Boşlukları doldur, siz istediğinizde kitabın ISBN’ini Open Library’ye ya da Google Books’a gönderir. İkisi de kitaplarınızı göndermez.
about-privacy-store = ePubLift bu bilgisayarda çalışır; kitaplarınız hiçbir yere yüklenmez. Yalnızca bir şey internete çıkar: Boşlukları doldur, siz istediğinizde kitabın ISBN’ini Open Library’ye ya da Google Books’a gönderir. Kitaplarınızı göndermez. Uygulamayı Microsoft Store günceller.
about-support-h = ePubLift’i destekleyin
about-support = ePubLift ücretsizdir ve öyle kalacak; reklam ya da izleme yoktur. İşinize yarıyorsa geliştirilmesine destek olabilirsiniz.

## eReader
ere-run = Kobo için hazırla
ere-note = Kobo’ya özel sayfa ve okuma istatistiği işaretleriyle bir Kobo kopyası (.kepub.epub) hazırlar; kitabın kendisi korunur. Kaydedene kadar hiçbir şey yazılmaz.
ere-blocked-h = Henüz e-okuyucu için hazırlanamaz
ere-blocked-repair = Bu kitapta { $n } hata var. Hatalı bir kitap e-okuyucu için dönüştürülmez: dönüştürmek onu daha da bozabilir. Önce onarın.
ere-blocked-meta = Bu kitapta { $n } hata var ve temel üst verisi eksik. Önce üst veriyi tamamlayın, sonra onarın: hatalı bir kitap e-okuyucu için dönüştürülmez.
ere-missing = Eksik üst veri: { $fields }. Okuyucunun kitaplığında boş görünür; Üst veri ekleyebilir.
ere-worse = Kaydedilmedi: Kobo kopyasında { $n } hata olacaktı.
ere-working = Kobo kopyası hazırlanıyor…
kobo-webp-note = Kobo WebP görselleri yalnızca WebP eklentisi kuruluysa gösterir; eklenti yoksa görseller boş görünür. Kobo’nuzda yoksa "Olduğu gibi koru"yu seçin.
s-book-styles = Kitap stilleri
kobo-styles-kept = Korunur
kobo-styles-kepubify = kepubify gibi
img-jpeg-note = WebP, AVIF ve JPEG XL görseller JPEG olur (kayıpsız ya da saydamsa PNG); JPEG ve PNG görseller olduğu gibi kalır. Kitap büyüyebilir.
ere-start-hint = Ya da Kitaplık'ta geçerli bir kitap seçip E-okuyucu'ya geçin.
opt-errors-stay = Bu kitapta Onar’ın düzeltemediği { $n } hata var; bunları ancak bir insan düzeltebilir. İyileştir bunları düzeltmez, kitapta kalırlar; sonuç yalnızca hiçbir hata türü artmıyorsa kaydedilir.
ere-errors-stay = Bu kitapta Onar’ın düzeltemediği { $n } hata var; bunları ancak bir insan düzeltebilir. Kobo kopyasında da kalırlar; kopya yalnızca hiçbir hata türü artmıyorsa kaydedilir.
opt-run-anyway = Yine de iyileştir
ere-run-anyway = Yine de Kobo için hazırla
opt-errors-left = { $n } hata kaldı; hepsi kitapta zaten vardı
opt-alt-revealed = EPUB 3, { $n } görselde alt metni istiyor; EPUB 2 bunu denetlemiyordu
opt-rose = Kaydedilmedi: iyileştirme şu türlerde hata ekleyecekti: { $kinds }
ere-rose = Kaydedilmedi: Kobo kopyası şu türlerde hata ekleyecekti: { $kinds }
arc-archive = Arşivle
open-archive = Arşiv aç…
arc-empty-restore = Bir .eparc arşivi açın
arc-start-hint-archive = Kitap daha küçük bir .eparc arşivine sıkıştırılır; kitabın kendisine dokunulmaz.
arc-start-hint-restore = Bir .eparc arşivindeki kitap EPUB olarak geri verilir; her dosya arşive göre denetlenir.
arc-note-archive = Kaydedene kadar hiçbir şey yazılmaz. Arşiv sunulmadan önce burada geri açılır ve her dosya kitaptakiyle karşılaştırılır.
arc-note-restore = Kaydedene kadar hiçbir şey yazılmaz. Her dosya, arşivin kaydettiği sağlama toplamıyla denetlenir.
arc-verified-archive = Denemek için geri açıldı: kitaptaki { $n } dosyanın hepsi byte byte aynı geldi.
arc-verified-restore = { $n } dosyanın hepsi arşivin sağlama toplamlarıyla tuttu.
arc-content-exact = İçerik aynı; .epub kabı yeniden yazıldığı için dosyanın kendisi bütün olarak aynı olmayabilir.
arc-restored-valid = Geri yüklenen kitap geçerli.
arc-restored-errors = Geri yüklenen kitapta { $n } hata var; arşivlendiğinde de vardı.
arc-working-archive = Arşivleniyor ve denetleniyor…
arc-working-restore = Geri yükleniyor…
open-in-archive = Arşiv’de aç
arc-drop-restore = Bir .eparc arşivini buraya bırakın
about-engines-h = Motorlar
eng-epubveri = Doğrulayıcı: kitabı EPUB belirtimine göre denetler
eng-epubsana = Onarıcı: düzeltmeleri önerir, seçtiklerinizi uygular
eng-imagoverto = Görseller: dönüştürür, orijinal daha iyiyse onu korur
eng-kepubverto = Kobo: e-okuyucu kopyasını hazırlar (.kepub.epub)

## Repair all and Organize by author
lib-cancel = İptal
ok = Tamam
bat-key = { $n ->
    [one] Bu kitabı onar
   *[other] Bu { $n } kitabı onar
}
bat-ask = { $n } kitap yerinde onarılsın mı? Orijinaller { $folder } klasörüne gider
bat-go = Güvenli düzeltmeler
bat-go-all = Tüm düzeltmeler
bat-running = Onarılıyor: { $done } / { $total }…
bat-repaired = { $n } kitap onarıldı
bat-left = { $n } kitapta hâlâ hata var
bat-untouched = { $n } kitap Onar’da karar bekliyor
bat-unchanged = { $n } kitapta düzeltilecek bir şey yoktu
bat-failed = { $n } kitap onarılamadı: { $reason }
bat-stopped = durduruldu
bat-show = Orijinalleri göster
bat-undone = { $n } orijinal geri kondu
organize = Yazara göre düzenle
org-reading = Yazarlar okunuyor: { $done } / { $total }
org-plan = { $n } kitap, { $folders } yazar klasörüne
org-in-place = { $n } kitap zaten yerinde
org-no-author = yazarı olmayan { $n } kitap yerinde kalır
org-nothing = Her kitap yazarının klasöründe
org-go = { $n } kitabı taşı
org-moving = Kitaplar taşınıyor…
org-moved = { $n } kitap taşındı
org-failed = { $n } kitap taşınamadı: { $reason }
org-undone = { $n } kitap geri taşındı
org-style-name = Ad Soyad
org-style-sort = Soyad, Ad
col-folder = Klasör
col-file = Dosya
col-now-in = Şu an

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Yeniden adlandır
bulk-edit-key = Meta verileri düzenle
bulk-scope-chosen = Seçili { $n } kitap
bulk-scope-shown = Gösterilen { $n } kitap
bulk-scope-all = Seçim yok: gösterilen { $n } kitabın hepsi
tick-row = Bu kitabı seç; Shift ile aradakileri de
tick-all = Gösterilen bütün kitapları seç
tick-none = Seçimi kaldır
chosen-count = { $n } seçili
bulk-rename-menu = { $n ->
    [one] Yeniden adlandır…
   *[other] { $n } kitabı yeniden adlandır…
}
bulk-edit-menu = { $n } kitabın meta verilerini düzenle…
bulk-reading = Meta veriler okunuyor: { $done } / { $total }
bulk-by-title = Başlık - Yazar
bulk-by-author = Yazar - Başlık
bulk-rename-plan = { $n } yeni ad
bulk-same-name = { $n } kitap zaten böyle adlandırılmış
bulk-no-title = başlığı olmayan { $n } kitap adını korur
bulk-unreadable = { $n } kitap okunamadı
bulk-rename-nothing = Her kitap zaten böyle adlandırılmış
bulk-rename-go = { $n } kitabı yeniden adlandır
bulk-form = { $n } kitabı düzenle
bulk-form-hint = { $n ->
    [one] Bu kitapta bu alanları değiştir. Koru’da bırakılan alan olduğu gibi kalır.
   *[other] Bu alanları { $n } kitabın hepsinde değiştir. Koru’da bırakılan alan her kitapta olduğu gibi kalır.
}
bulk-keep = Koru
bulk-set = Şuna ayarla
bulk-clear = Temizle
bulk-number = Şundan numarala
bulk-add = Ekle
bulk-remove = Çıkar
bulk-replace = Şununla değiştir
f-series-number = Seri numarası
bulk-hint-list = ; ile ayırın
bulk-hint-language = ör. en, tr, pt-BR
bulk-rename-too = Dosyaları da yeniden adlandır
bulk-preview = Önizle
bulk-back = Geri
bulk-empty = Bir değere ayarlanan alan boş olamaz
bulk-bad-number = Başlangıç seri numarası tam sayı olmalı
bulk-bad-language = Dil, bir dil etiketi değil (en, tr, pt-BR)
bulk-nothing-chosen = Değiştirilecek bir alan seçin ya da Dosyaları da yeniden adlandır’ı açın
bulk-file-name = Dosya adı
bulk-change = { $n } kitap değişiyor
bulk-same = { $n } kitapta bu değerler zaten var
bulk-refused-n = { $n } kitap atlandı
bulk-refused = atlandı
bulk-refused-required = atlandı: kitabın başlığı ve dili olmalı
bulk-refused-series = atlandı: numara için seri adı gerekir
bulk-nothing = Değişecek bir şey yok
bulk-backup = özgün dosyalar { $folder } klasörüne gider
bulk-save = { $n } kitabı kaydet
bulk-saving = Kaydediliyor: { $done } / { $total }…
bulk-saved = { $n } kitap kaydedildi
bulk-renamed = { $n } kitap yeniden adlandırıldı
bulk-worse = { $n } kitap olduğu gibi bırakıldı: kaydetmek hata eklerdi
bulk-undone = { $n } kitap geri kondu
col-new-name = Yeni ad
col-now = Şimdi
col-book = Kitap
col-field = Alan
col-new = Yeni
