# ePubLift desktop — Tiếng Việt.
# Every other file has exactly these message ids (a test checks it).
# Technical tokens (EPUB, ISBN, OCR, API, Open Library, Google Books) stay as they are.

app-title = ePubLift

## Modes (same words as the web app)
mode-validate = Kiểm tra
mode-library = Thư viện
mode-repair = Sửa lỗi
mode-metadata = Siêu dữ liệu
mode-optimize = Tối ưu
mode-ereader = Máy đọc sách
mode-archive = Lưu trữ
mode-restore = Khôi phục
mode-import = Tạo EPUB
nav-modes = Chế độ
nav-settings = Cài đặt
coming-soon = Sẽ có trong phiên bản sau

## Validate
choose-folder = Chọn thư mục…
validate = Kiểm tra
stop = Dừng
no-folder = Chưa có thư mục
lib-hint = · { $n } cuốn · thả thư mục vào đây
check-all = Kiểm tra tất cả
lib-start = Chọn thư mục sách của bạn
lib-start-hint = Thư viện của bạn là một thư mục chứa sách EPUB. ePubLift ghi nhớ chúng và chỉ kiểm tra lại những gì thay đổi. Sách vẫn ở nguyên chỗ cũ.
tile-ready = Sẵn sàng
tile-problems = Có lỗi
tile-repair = Sửa lỗi
repair-auto = Tự động
repair-manual = Thủ công
repair-auto-tip = Sửa lỗi có thể sửa được gì đó trong các sách này.
next-by-hand = Sửa thủ công
by-hand-tip = Không có cách sửa tự động: cần con người quyết định. Danh sách phát hiện cho biết lỗi ở đâu.
col-author = Tác giả
col-lang = Ngôn ngữ
col-next = Bước tiếp
col-done = Đã làm
done-repaired = Đã sửa
done-optimized = Đã tối ưu
done-metadata = Đã chỉnh
tile-books = Sách
tile-warnings = Cảnh báo
tile-errors = Lỗi
progress-ready = Sẵn sàng
progress-checking = Đang kiểm tra { $done } / { $total }
progress-done = Xong · { $total } cuốn trong { $secs } giây
col-title = Tên sách
col-format = Định dạng
col-size = Kích thước
status-valid = Hợp lệ
status-warnings = Cảnh báo
status-errors = Lỗi
status-unreadable = Không đọc được
status-checking = Đang kiểm tra
status-not-checked = Chưa kiểm tra
sev-fatal = NGHIÊM TRỌNG
sev-error = LỖI
sev-warning = CẢNH BÁO
detail-counts = · { $errors } lỗi, { $warnings } cảnh báo · { $ms } ms
detail-none = Không có phát hiện nào.
detail-empty = Chọn một cuốn sách để xem các phát hiện.
open-in-repair = Mở trong Sửa lỗi
size-mb = { $mb } MB
val-empty = Mở một cuốn sách, hoặc thả vào đây
val-hint = · thả cuốn khác để kiểm tra cuốn đó
val-start-hint = Kiểm tra xem xét một cuốn sách và không lưu gì. Để giữ sách và xem vấn đề của chúng bất cứ lúc nào, hãy đưa chúng vào thư viện.
val-many = Đã thả { $n } mục: Kiểm tra xem xét từng cuốn một.
val-next = Bước tiếp: { $mode }
open-in-library = Mở trong Thư viện
check-first = Kiểm tra cuốn đầu
tile-epub = EPUB
tile-missing = Thiếu siêu dữ liệu
copy-to-library = Chép vào thư viện
in-library = Trong thư viện
choose-library = Chọn thư mục thư viện…
copied-to-library = Đã chép vào thư viện với tên { $file }
library-note = Sách trong thư viện được kiểm tra lại mỗi khi thay đổi.

## Metadata
open-book = Mở sách…
prev-book = Cuốn trước
next-book = Cuốn sau
step-unsaved = Thay đổi chưa được lưu: hãy Lưu hoặc Hoàn tác trước
meta-empty = Mở một cuốn sách, hoặc chọn trong Thư viện
meta-drop = Thả tệp EPUB vào đây
meta-pick-validate = Chọn trong Thư viện
meta-start-hint = Hoặc, trong Thư viện, nhấp chuột phải vào một cuốn và chọn Mở trong Siêu dữ liệu. Chuyển sang Siêu dữ liệu sẽ mở cuốn đang chọn ở đó.
meta-file = · EPUB { $version } · { $mb } MB
no-cover = Không có bìa
replace-cover = Thay bìa…
f-title = Tên sách
f-subtitle = Phụ đề
subtitle-epub3 = Chỉ EPUB 3
f-author = Tác giả
f-translator = Dịch giả
f-editor = Biên tập
f-illustrator = Minh họa
f-sort-as = Sắp xếp theo
f-language = Ngôn ngữ
blang-none = Chưa đặt
blang-use = Dùng “{ $tag }”
f-published = Xuất bản
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = Th1 Th2 Th3 Th4 Th5 Th6 Th7 Th8 Th9 Th10 Th11 Th12
cal-months-day = { cal-months }
cal-weekdays = T2 T3 T4 T5 T6 T7 CN
date-day = { $d } tháng { $m }, { $y }
date-month = tháng { $m }/{ $y }
date-none = Chưa đặt
date-year = Chỉ năm
date-month-only = Chỉ tháng
date-clear = Xóa
f-publisher = Nhà xuất bản
f-series = Bộ sách
f-isbn = ISBN
f-identifier = Mã định danh
f-subjects = Chủ đề
f-description = Mô tả
desc-rich-note = Hiển thị dạng văn bản thường: chữ nghiêng, chữ đậm và liên kết sẽ bị bỏ nếu bạn sửa
fill-gaps = Điền từ Open Library
fill-gaps-google = Điền từ Google Books
enrich-busy = Đang tra ISBN { $isbn }…
enrich-no-isbn = Hãy nhập ISBN hợp lệ trước: việc tra cứu dựa trên ISBN
enrich-isbn-digit = Chữ số cuối của ISBN không khớp với các số còn lại: với các chữ số này, nó phải kết thúc bằng { $digit }
enrich-off = Open Library và Google Books đều đang tắt trong Cài đặt
enrich-done = Đã điền từ { $provider }: { $fields }. Hãy kiểm tra rồi Lưu.
enrich-nothing = { $provider }: không có gì cho các ô trống
enrich-lang = một số ô bị bỏ qua: ấn bản tìm thấy bằng ngôn ngữ khác
enrich-failed = Tra cứu thất bại: { $reason }
missing = Thiếu { $n } ô
revert = Hoàn tác
save = Lưu

## Settings
settings = Cài đặt
restore-defaults = Khôi phục mặc định
apply-at-once = Thay đổi có hiệu lực ngay
sec-appearance = Giao diện
s-theme = Chủ đề
theme-system = Hệ thống
theme-light = Sáng
theme-dark = Tối
theme-rosegold = Hồng
theme-gold = Vàng
s-text-size = Cỡ chữ
size-small = Nhỏ
size-normal = Thường
size-large = Lớn
s-language = Ngôn ngữ
lang-system = Hệ thống ({ $name })
sec-updates = Cập nhật
s-check = Kiểm tra
upd-launch = Khi mở
upd-daily = Hằng ngày
upd-weekly = Hằng tuần
upd-never = Không bao giờ
upd-note = Đọc danh sách phát hành trên github.com; không gửi gì về bạn hay sách của bạn. Phiên bản mới chỉ được cài khi bạn yêu cầu, và chỉ khi chữ ký hợp lệ: Cập nhật và khởi động lại thay thế ứng dụng; nếu không ghi được vào thư mục ứng dụng, Tải về sẽ lưu vào Downloads. Theo phiên bản này: bản thử nghiệm theo Beta, bản phát hành theo Stable.
upd-store = Ứng dụng này đến từ Microsoft Store và Store cài các bản cập nhật. ePubLift không tự tìm bản cập nhật.
s-channel = Kênh
upd-ch-build = Theo phiên bản này
upd-ch-stable = Stable
upd-ch-beta = Beta
upd-check-now = Kiểm tra ngay
upd-checking = Đang kiểm tra…
upd-newest = { $version } là phiên bản mới nhất.
upd-failed = Không kiểm tra được: { $reason }
upd-available = Đã có ePubLift { $version }
upd-beta = beta
upd-notes = Có gì mới
upd-download = Tải về
upd-install = Cập nhật và khởi động lại
upd-installing = Đang cập nhật…
upd-install-failed = Không thay được ứng dụng ({ $reason }); đã lưu vào Downloads: { $file }
upd-restart = ePubLift đã được cập nhật. Hãy thoát rồi mở lại.
upd-move-app = Di chuyển ePubLift vào Applications để cập nhật tại chỗ.
upd-page = Trang phát hành
upd-later = Để sau
upd-skip = Bỏ qua phiên bản này
upd-close = Đóng
upd-downloading = Đang tải về…
upd-downloaded = Đã tải về: { $file }
upd-dl-failed = Không tải về được: { $reason }
upd-bad-sig = Chữ ký của tệp tải về không hợp lệ; tệp không được lưu.
upd-no-file = Phiên bản này chưa có tệp đã ký cho máy tính này; trang phát hành có tệp đó.
upd-replace = Thoát ePubLift và thay bằng bản mới.
upd-no-notes = Bản phát hành này không có ghi chú.
sec-processing = Xử lý
s-cores = Lõi
cores-note = Việc hàng loạt mặc định dùng mọi lõi trừ hai.
sec-output = Đầu ra
s-save-to = Lưu vào
save-next = Cạnh cuốn sách
save-folder = Thư mục này
s-folder = Thư mục
s-file-name = Tên tệp
name-keep = Như tên tệp
name-title-author = Tên sách - Tác giả
name-author-title = Tác giả - Tên sách
name-isbn = Ở cuối tên
s-ascii = Tên ASCII
name-example = Ví dụ: { $file }
choose = Chọn…
s-target = Đích
s-image-format = Định dạng ảnh
s-quality = Chất lượng ảnh
s-compression = Nén
comp-balanced = Cân bằng
comp-smallest = Nhỏ nhất (chậm)
comp-smallest-note = Tệp nhỏ nhất, đổi lại mã hóa lâu hơn nhiều: với AVIF khoảng gấp bảy lần, vài phút với sách có nhiều hình. Chất lượng hình ảnh giữ nguyên. Tối ưu cho biết tiến độ, và Dừng sẽ kết thúc mà không ghi gì.
s-fonts = Phông chữ
fonts-cut = Cắt theo sách
fonts-cut-note = Mỗi phông nhúng chỉ giữ những ký tự sách dùng đến. Phông sẽ vẽ sách khác đi, hoặc có giấy phép cấm việc này, được giữ nguyên. Một số giấy phép phông cấm thay đổi phông.
img-keep = Giữ nguyên
opt-34-note = EPUB 3.4 là bản nháp: còn thử nghiệm, và chưa phải trình đọc nào cũng hỗ trợ.
sec-metadata = Siêu dữ liệu
s-on-save = Khi lưu
msave-keep = Giữ bản gốc
msave-over = Ghi đè bản gốc
s-open-library = Open Library
s-google-books = Google Books
look-up = Tra các ô còn thiếu
s-api-key = Khóa API
api-key-hint = Không bắt buộc, để gửi nhiều yêu cầu hơn
sec-ocr = Nhận dạng chữ (OCR)
s-models = Mô hình
models-ready = Đã tải · { $mb } MB
delete-models = Xóa mô hình

## Save
save-done = Đã lưu thành { $file }
save-updated = Đã cập nhật { $file }
save-over-note = Lưu sẽ ghi đè bản gốc
save-over-name = Lưu sẽ ghi đè bản gốc và đặt tên { $file }
save-renamed = Đã đổi tên: { $file }
save-nothing = Không có gì để lưu: không ô nào thay đổi
save-required = { $field } không được để trống: EPUB yêu cầu
save-removes = Lưu sẽ xóa khỏi sách: { $fields }
save-bad-isbn = Chưa lưu: ISBN không hợp lệ
save-isbn-digit = Chưa lưu: chữ số cuối của ISBN không khớp với các số còn lại; với các chữ số này, nó phải kết thúc bằng { $digit }
save-isbn-uid = Chưa lưu: ISBN cũng là mã định danh của sách. Hãy chọn Mã định danh khác và lưu, rồi xóa ISBN.
save-bad-series = Chưa lưu: số trong bộ phải là số (4, 2.5, 1-6) và cần tên bộ sách
save-bad-cover = Chưa lưu: bìa phải là JPEG hoặc PNG tối đa 10 MB
save-worse = Chưa lưu: kết quả có nhiều lỗi hơn cuốn sách
save-failed = Chưa lưu: { $reason }
cover-new = Bìa mới: { $file } · { $kb } KB
folder-none = Chưa chọn thư mục

## Report
all-findings = Mọi phát hiện ({ $n })
save-report = Lưu báo cáo…
filter-all = Tất cả
filter-errors = Lỗi
filter-warnings = Cảnh báo
report-saved = Đã lưu báo cáo thành { $file }
more-kinds = + { $n } loại khác

## Table
search-hint = Tìm
search-clear = Xóa nội dung tìm
shown = Đang hiện { $shown } / { $total }

## Book actions
reveal-finder = Hiện trong Finder
reveal-folder = Hiện trong thư mục
revalidate = Kiểm tra lại
move-to-trash = Chuyển vào Thùng rác
move-to-bin = Chuyển vào Thùng rác
trashed = Đã chuyển { $file } vào Thùng rác
binned = Đã chuyển { $file } vào Thùng rác
undo = Hoàn tác
trash-failed = Chưa chuyển: { $reason }
put-back-failed = Chưa đưa lại được: { $reason }
open-in-metadata = Mở trong Siêu dữ liệu

## Validation profile
sec-validation = Kiểm tra
s-profile = Hồ sơ
profile-none = Chuẩn
profile-dict = Từ điển
profile-edupub = EDUPUB
profile-idx = Chỉ mục
profile-preview = Xem trước
profile-note = Kiểm tra cả sách viết theo một đặc tả mở rộng của EPUB. Hầu hết sách chỉ cần Chuẩn.
profile-on = Hồ sơ: { $name }

## Next step
go-repair = Tiếp tục ở Sửa lỗi
missing-fields = Thiếu: { $fields }

## Unique identifier
uid-none = Không có
uid-new-isbn = Tạo mã mới từ ISBN
uid-new-short = Mới:
uid-new-random = Tạo mã ngẫu nhiên mới (khi lưu)

## Library
summary-checked = Đã kiểm tra { $new } cuốn mới và { $changed } cuốn thay đổi
summary-moved = { $n } đã di chuyển
summary-gone = { $n } không còn ở đây
up-to-date = Đã cập nhật · { $total } cuốn
rules-changed = Quy tắc đã đổi (epubveri { $version }): kiểm tra lại cả { $n } cuốn? Khoảng { $secs } giây
recheck-all = Kiểm tra lại
later = Để sau

## Repair (texts shared with the web page)
rep-working = Đang xử lý…
rep-h-nothing = Không có gì để sửa tự động
rep-h-nothing-valid = Không có gì để sửa
rep-nothing = Cuốn sách này có vấn đề, nhưng không vấn đề nào có cách sửa chắc chắn đúng — cần con người quyết định. Chạy Kiểm tra để xem chúng.
rep-nothing-valid = EPUB này đã đạt kiểm tra. ✓
rep-plan = Có { $n } cách sửa — an toàn: { $s }, do bạn quyết: { $d }.
rep-select-all = Chọn tất cả
rep-select-safe = Chỉ cách an toàn
rep-apply = Áp dụng các cách sửa đã chọn ({ $n })
rep-tier-safe = An toàn
rep-tier-decide = Bạn quyết
rep-out-applied = Đã sửa
rep-out-skipped = Bỏ qua
rep-out-reverted = Đã hoàn tác
rep-reverted-for = Tự động hoàn tác: nó thêm một phát hiện { $f }.
rep-none-applied = Không cách sửa nào được áp dụng, nên sách không đổi.
rep-valid = Sách đã sửa đạt kiểm tra.
rep-revealed = Xuất hiện các phát hiện vốn có sẵn trong sách: { $n }. Một cách sửa giúp trình kiểm tra lần đầu xem được một phần sách.
rep-again = Tìm thêm cách sửa →
tile-fatal = Nghiêm trọng
rep-planning = Đang tìm cách sửa…
rep-not-valid = Vẫn còn vấn đề cần con người quyết định: Kiểm tra liệt kê chúng.
rep-start-hint = Hoặc, trong Thư viện, chọn một cuốn có lỗi rồi chuyển sang Sửa lỗi.

## Optimize
open-in-optimize = Mở trong Tối ưu
open-in-ereader = Mở trong Máy đọc sách
go-optimize = Tiếp tục ở Tối ưu
go-metadata = Tiếp tục ở Siêu dữ liệu
tile-size = Kích thước
tile-size-after = Sau
tile-change = Thay đổi
opt-blocked-h = Chưa tối ưu
opt-blocked-repair = Sách này có { $n } lỗi. Sách có lỗi không được tối ưu: chuyển đổi có thể làm nó tệ hơn. Hãy sửa trước.
opt-blocked-meta = Sách này có { $n } lỗi và siêu dữ liệu cốt lõi chưa đủ. Hãy bổ sung siêu dữ liệu trước, rồi sửa: sách có lỗi không được tối ưu, vì chuyển đổi có thể làm nó tệ hơn.
opt-copy-note = Không ghi gì cho đến khi bạn lưu; khi đó thành tệp mới, bản gốc được giữ.
opt-over-note = Không ghi gì cho đến khi bạn lưu; khi đó ghi đè bản gốc.
opt-warnings = Có { $n } cảnh báo: chúng không ngăn việc tối ưu.
opt-missing = Thiếu siêu dữ liệu: { $fields }. Tối ưu không thể thêm; Siêu dữ liệu thì có.
opt-settings = Đổi trong Cài đặt
opt-checking = Đang kiểm tra sách…
opt-working = Đang tối ưu…
opt-images = Đã chuyển { $n } / { $total } ảnh
opt-stop = Dừng
opt-stopped = Đã dừng. Không có gì được ghi.
opt-images-progress = hình ảnh: { $n } / { $total }
opt-warnings-after = Còn { $n } cảnh báo
opt-worse = Chưa lưu: sách đã tối ưu sẽ có { $n } lỗi.
opt-start-hint = Hoặc, trong Thư viện, chọn một cuốn hợp lệ và chọn Tối ưu.
why-h = Vì sao kích thước thay đổi
why-images = Ảnh: đã chuyển { $n } / { $total }
why-images-kept = Ảnh, giữ nguyên và đóng gói lại
why-added = Tệp EPUB 3 yêu cầu: { $files }
why-removed = Tệp không còn cần: { $files }
why-changed = Tệp văn bản, kiểu và gói được nâng lên EPUB 3
why-changed-kobo = Tệp văn bản có đánh dấu trang và thống kê của Kobo, nâng lên EPUB 3
why-packaging = Tệp không đổi, nén lại
save-copy = Lưu thành bản sao
cancel = Hủy
preview-ready = Chưa lưu: hãy lưu hoặc hủy
opt-nothing-h = Sách này đã được tối ưu
opt-nothing = Với cài đặt hiện tại, không có gì trong sách thay đổi; không có gì để lưu.

## About
about = Giới thiệu
about-back = Quay lại
rp-title = Báo lỗi
rp-intro = Hãy cho chúng tôi biết bạn đang làm gì và điều gì không ổn. Bên dưới là mọi thứ đi kèm ghi chú của bạn: phiên bản ứng dụng, hệ thống, các cài đặt ảnh hưởng đến kết quả, cấu trúc cuốn sách đang mở (không bao giờ có nội dung) và các lỗi đã hiện từ khi mở ứng dụng. Không gì rời khỏi máy tính cho đến khi bạn mở nó trên GitHub hoặc sao chép.
rp-crash = Lần trước ePubLift đã đóng bất ngờ. Báo lại giúp chúng tôi sửa; chi tiết sự cố ở bên dưới.
rp-note = Ghi chú của bạn
rp-note-hint = Bạn đã làm gì, và chuyện gì xảy ra?
rp-with-name = Kèm tên tệp sách
rp-sent = Nội dung được gửi
rp-github = Mở trên GitHub
rp-copy = Sao chép
rp-copied = Đã sao chép. Hãy dán lên MobileRead hoặc vào email.
rp-public = Báo cáo trên GitHub là công khai.
about-desktop = Máy tính
about-what = Bộ công cụ EPUB cho người đọc và nhà xuất bản, viết bằng Rust: kiểm tra, bổ sung siêu dữ liệu, sửa lỗi và tối ưu sách của bạn.
about-license = ePubLift là phần mềm tự do: bạn có thể phân phối lại và/hoặc sửa đổi theo các điều khoản của GNU Affero General Public License, phiên bản 3 hoặc (tùy bạn) bất kỳ phiên bản nào sau đó. Phần mềm KHÔNG KÈM BẤT KỲ BẢO ĐẢM NÀO.
about-license-text = Văn bản giấy phép
about-third-party = Giấy phép bên thứ ba
about-third-party-n = Giấy phép bên thứ ba ({ $n })
about-source = Mã nguồn
about-privacy-h = Quyền riêng tư
about-privacy = ePubLift chạy trên máy tính này; sách của bạn không bao giờ được tải lên. Chỉ hai thứ lên mạng: việc kiểm tra cập nhật hỏi github.com xem có bản mới không; Điền gửi ISBN của sách tới Open Library hoặc Google Books khi bạn yêu cầu. Không thứ nào gửi sách của bạn.
about-privacy-store = ePubLift chạy trên máy tính này; sách của bạn không bao giờ được tải lên. Chỉ một thứ lên mạng: Điền gửi ISBN của sách tới Open Library hoặc Google Books khi bạn yêu cầu. Sách của bạn không được gửi đi. Microsoft Store cập nhật ứng dụng.
about-support-h = Ủng hộ ePubLift
about-support = ePubLift miễn phí và sẽ luôn miễn phí, không quảng cáo hay theo dõi. Nếu nó hữu ích, bạn có thể ủng hộ việc phát triển.

## eReader
ere-run = Chuẩn bị cho Kobo
ere-note = Tạo bản Kobo (.kepub.epub) có đánh dấu trang và thống kê đọc của Kobo; sách gốc được giữ. Không ghi gì cho đến khi bạn lưu.
ere-blocked-h = Chưa sẵn sàng cho máy đọc sách
ere-blocked-repair = Sách này có { $n } lỗi. Sách có lỗi không được chuyển cho máy đọc sách: chuyển đổi có thể làm nó tệ hơn. Hãy sửa trước.
ere-blocked-meta = Sách này có { $n } lỗi và siêu dữ liệu cốt lõi chưa đủ. Hãy bổ sung siêu dữ liệu trước, rồi sửa: sách có lỗi không được chuyển cho máy đọc sách.
ere-missing = Thiếu siêu dữ liệu: { $fields }. Nó sẽ hiện trống trong thư viện của máy đọc; Siêu dữ liệu có thể thêm.
ere-worse = Chưa lưu: bản Kobo sẽ có { $n } lỗi.
ere-working = Đang chuẩn bị bản Kobo…
kobo-webp-note = Kobo chỉ hiện ảnh WebP khi đã cài plugin WebP; nếu không, ảnh sẽ trống. Hãy giữ nguyên trừ khi Kobo của bạn có plugin.
s-book-styles = Kiểu của sách
kobo-styles-kept = Giữ hiệu lực
kobo-styles-kepubify = Như kepubify
img-jpeg-note = Ảnh WebP, AVIF và JPEG XL thành JPEG (PNG nếu không mất dữ liệu hoặc trong suốt); ảnh JPEG và PNG giữ nguyên. Sách có thể lớn hơn.
ere-start-hint = Hoặc, trong Thư viện, chọn một cuốn hợp lệ và chọn Máy đọc sách.
opt-errors-stay = Sách này có { $n } lỗi mà Sửa lỗi không sửa được: chỉ con người làm được. Tối ưu không sửa chúng và chúng vẫn ở trong sách; kết quả chỉ được lưu nếu không loại lỗi nào tăng.
ere-errors-stay = Sách này có { $n } lỗi mà Sửa lỗi không sửa được: chỉ con người làm được. Bản Kobo giữ chúng; chỉ được lưu nếu không loại lỗi nào tăng.
opt-run-anyway = Vẫn tối ưu
ere-run-anyway = Vẫn chuẩn bị cho Kobo
opt-errors-left = Còn { $n } lỗi, đều đã có sẵn trong sách
opt-alt-revealed = EPUB 3 yêu cầu văn bản thay thế cho { $n } ảnh, điều EPUB 2 không kiểm tra
opt-rose = Chưa lưu: tối ưu sẽ thêm lỗi thuộc các loại: { $kinds }
ere-rose = Chưa lưu: bản Kobo sẽ thêm lỗi thuộc các loại: { $kinds }
arc-archive = Lưu trữ
open-archive = Mở tệp lưu trữ…
arc-empty-restore = Mở tệp lưu trữ .eparc
arc-start-hint-archive = Sách được đóng gói thành tệp lưu trữ .eparc nhỏ hơn; bản thân sách không bị động đến.
arc-start-hint-restore = Sách trong tệp .eparc được trả lại dưới dạng EPUB, từng tệp được đối chiếu với tệp lưu trữ.
arc-note-archive = Không ghi gì cho đến khi bạn lưu. Trước khi được đưa ra, tệp lưu trữ được mở lại tại đây và từng tệp được so với tệp của sách.
arc-note-restore = Không ghi gì cho đến khi bạn lưu. Từng tệp được đối chiếu với tổng kiểm mà tệp lưu trữ đã ghi.
arc-verified-archive = Đã mở lại để kiểm tra: cả { $n } tệp của sách trở về đúng từng byte.
arc-verified-restore = Cả { $n } tệp khớp với tổng kiểm của tệp lưu trữ.
arc-content-exact = Nội dung giống nhau; vỏ .epub được ghi mới, nên toàn bộ tệp có thể không giống hệt.
arc-restored-valid = Sách khôi phục đạt kiểm tra.
arc-restored-errors = Sách khôi phục có { $n } lỗi; các lỗi đó đã có khi lưu trữ.
arc-working-archive = Đang lưu trữ và kiểm tra…
arc-working-restore = Đang khôi phục…
open-in-archive = Mở trong Lưu trữ
arc-drop-restore = Thả tệp lưu trữ .eparc vào đây
about-engines-h = Bộ máy
eng-epubveri = Trình kiểm tra: đối chiếu sách với đặc tả EPUB
eng-epubsana = Trình sửa: đề xuất cách sửa và áp dụng những cách bạn chọn
eng-imagoverto = Ảnh: chuyển đổi, giữ bản gốc khi nó tốt hơn
eng-kepubverto = Kobo: chuẩn bị bản cho máy đọc sách (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Hủy
ok = OK
bat-key = { $n ->
    [one] Sửa cuốn này
   *[other] Sửa { $n } cuốn này
}
bat-ask = Sửa { $n } cuốn tại chỗ? Bản gốc được chuyển tới { $folder }
bat-go = Cách sửa an toàn
bat-go-all = Mọi cách sửa
bat-running = Đang sửa { $done } / { $total }…
bat-repaired = Đã sửa { $n } cuốn
bat-left = { $n } vẫn còn lỗi
bat-untouched = { $n } cần quyết định ở Sửa lỗi
bat-unchanged = { $n } không có gì để sửa
bat-failed = { $n } thất bại: { $reason }
bat-stopped = đã dừng
bat-show = Hiện bản gốc
bat-undone = Đã đưa lại { $n } bản gốc
organize = Sắp theo tác giả
org-reading = Đang đọc tác giả: { $done } / { $total }
org-plan = { $n } cuốn vào { $folders } thư mục tác giả
org-in-place = { $n } đã đúng chỗ
org-no-author = { $n } không có tác giả, giữ nguyên
org-nothing = Mọi cuốn đã ở trong thư mục của tác giả
org-go = Chuyển { $n } cuốn
org-moving = Đang chuyển sách…
org-moved = Đã chuyển { $n } cuốn
org-failed = { $n } chưa chuyển: { $reason }
org-undone = Đã chuyển lại { $n } cuốn
org-style-name = Tên Họ
org-style-sort = Họ, Tên
col-folder = Thư mục
col-file = Tệp
col-now-in = Giờ ở

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Đổi tên
bulk-edit-key = Sửa siêu dữ liệu
bulk-scope-chosen = { $n ->
    [one] Cuốn đã chọn
   *[other] { $n } cuốn đã chọn
}
bulk-scope-shown = { $n ->
    [one] Cuốn đang hiện
   *[other] { $n } cuốn đang hiện
}
bulk-scope-all = Chưa chọn gì: cả { $n } cuốn đang hiện
tick-row = Chọn cuốn này; với Shift, chọn cả các cuốn ở giữa
tick-all = Chọn mọi cuốn đang hiện
tick-none = Bỏ chọn
chosen-count = Đã chọn { $n }
bulk-rename-menu = { $n ->
    [one] Đổi tên…
   *[other] Đổi tên { $n } cuốn…
}
bulk-edit-menu = Sửa siêu dữ liệu của { $n } cuốn…
bulk-reading = Đang đọc siêu dữ liệu: { $done } / { $total }
bulk-by-title = Tên sách - Tác giả
bulk-by-author = Tác giả - Tên sách
bulk-rename-plan = { $n } tên mới
bulk-same-name = { $n } đã có tên như vậy
bulk-no-title = { $n } không có tên sách, giữ tên cũ
bulk-unreadable = { $n } không đọc được
bulk-rename-nothing = Mọi cuốn đã có tên như vậy
bulk-rename-go = Đổi tên { $n } cuốn
bulk-form = Sửa { $n } cuốn
bulk-form-hint = { $n ->
    [one] Thay đổi các ô này trong cuốn sách. Ô để Giữ nguyên sẽ không đổi.
   *[other] Thay đổi các ô này trong cả { $n } cuốn. Ô để Giữ nguyên sẽ như mỗi cuốn đang có.
}
bulk-keep = Giữ nguyên
bulk-set = Đặt thành
bulk-clear = Xóa
bulk-number = Đánh số từ
bulk-add = Thêm
bulk-remove = Bỏ
bulk-replace = Thay bằng
f-series-number = Số trong bộ
bulk-hint-list = Ngăn cách bằng ;
bulk-hint-language = vd. en, vi, pt-BR
bulk-rename-too = Đổi cả tên tệp
bulk-preview = Xem trước
bulk-back = Quay lại
bulk-empty = Ô được đặt giá trị cần có giá trị
bulk-bad-number = Số bắt đầu trong bộ phải là số nguyên
bulk-bad-language = Ngôn ngữ không phải thẻ ngôn ngữ (en, vi, pt-BR)
bulk-nothing-chosen = Chọn một ô để đổi, hoặc Đổi cả tên tệp
bulk-file-name = Tên tệp
bulk-change = { $n } cuốn thay đổi
bulk-same = { $n } đã có các giá trị này
bulk-refused-n = { $n } bị bỏ qua
bulk-refused = bị bỏ qua
bulk-refused-required = bị bỏ qua: sách cần tên và ngôn ngữ
bulk-refused-series = bị bỏ qua: số cần tên bộ sách
bulk-nothing = Không có gì để đổi
bulk-backup = bản gốc được chuyển tới { $folder }
bulk-save = Lưu { $n } cuốn
bulk-saving = Đang lưu { $done } / { $total }…
bulk-saved = Đã lưu { $n } cuốn
bulk-renamed = { $n } đã đổi tên
bulk-worse = { $n } giữ như cũ: lưu sẽ thêm lỗi
bulk-undone = Đã đưa lại { $n } cuốn
col-new-name = Tên mới
col-now = Hiện tại
col-book = Sách
col-field = Ô
col-new = Mới
