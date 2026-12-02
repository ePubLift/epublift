# ePubLift 데스크톱 — 한국어. ID는 en.ftl과 같습니다.

app-title = ePubLift

## 모드
mode-validate = 검사
mode-repair = 복구
mode-metadata = 메타데이터
mode-optimize = 최적화
mode-ereader = 전자책 리더
mode-archive = 보관
mode-restore = 복원
mode-import = EPUB 만들기
nav-modes = 모드
nav-settings = 설정
coming-soon = 이후 버전에서 제공됩니다

## 검사
choose-folder = 폴더 선택…
add-files = 파일 추가…
validate = 검사
stop = 중지
no-folder = 폴더 없음
folder-hint = · 책 { $n }권 · 파일이나 폴더를 여기에 놓으세요
tile-books = 책
tile-valid = 정상
tile-warnings = 경고
tile-errors = 오류
progress-ready = 준비됨
progress-checking = 검사 중 { $done } / { $total }
progress-done = 완료 · 책 { $total }권, { $secs }초
col-status = 상태
col-title = 제목
col-file = 파일
col-epub = EPUB
col-errors = 오류
col-warnings = 경고
col-size = 크기
status-valid = 정상
status-warnings = 경고 있음
status-errors = 오류 있음
status-unreadable = 읽을 수 없음
status-checking = 검사 중
status-not-checked = 검사 안 함
sev-fatal = 치명적
sev-error = 오류
sev-warning = 경고
detail-counts = · 오류 { $errors }개, 경고 { $warnings }개 · { $ms }ms
detail-none = 발견된 문제가 없습니다.
detail-empty = 책을 선택하면 발견된 문제가 표시됩니다.
open-in-repair = 복구에서 열기
size-mb = { $mb }MB

## 메타데이터
open-book = 책 열기…
meta-empty = 책을 열거나 검사에서 선택하세요
meta-drop = 여기에 EPUB을 놓으세요
meta-pick-validate = 검사에서 선택
meta-start-hint = 또는 검사에서 책을 오른쪽 클릭하고 "메타데이터에서 열기"를 선택하세요. 검사에서 선택한 책은 메타데이터로 전환하면 열립니다.
meta-file = · EPUB { $version } · { $mb }MB
no-cover = 표지 없음
replace-cover = 표지 바꾸기…
f-title = 제목
f-author = 저자
f-translator = 번역
f-sort-as = 정렬 이름
f-language = 언어
blang-none = 지정 안 됨
blang-use = “{ $tag }” 사용
f-published = 출간일
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = 1월 2월 3월 4월 5월 6월 7월 8월 9월 10월 11월 12월
cal-weekdays = 월 화 수 목 금 토 일
date-day = { $y }. { $m }. { $d }.
date-month = { $y }년 { $m }월
date-none = 지정 안 됨
date-year = 연도만
f-publisher = 출판사
f-series = 시리즈
f-isbn = ISBN
f-identifier = 식별자
f-subjects = 주제
f-description = 설명
desc-rich-note = 일반 텍스트로 표시됨: 편집하면 기울임꼴, 굵게, 링크가 제거됩니다
fill-gaps = Open Library에서 채우기
fill-gaps-google = Google Books로 빈칸 채우기
enrich-busy = ISBN { $isbn } 검색 중…
enrich-no-isbn = 먼저 올바른 ISBN을 입력하세요. ISBN으로 검색합니다
enrich-off = 설정에서 Open Library와 Google Books가 꺼져 있습니다
enrich-done = { $provider }에서 채움: { $fields }. 확인 후 저장하세요.
enrich-nothing = { $provider }: 빈 항목에 넣을 정보가 없습니다
enrich-lang = 일부 항목 제외: 찾은 판이 다른 언어입니다
enrich-failed = 검색 실패: { $reason }
missing = { $n }개 항목 비어 있음
revert = 되돌리기
save = 저장

## 설정
settings = 설정
restore-defaults = 기본값 복원
apply-at-once = 변경 사항은 바로 적용됩니다
sec-appearance = 화면
s-theme = 테마
theme-system = 시스템
theme-light = 밝게
theme-dark = 어둡게
theme-rosegold = 로즈
theme-gold = 골드
s-text-size = 글자 크기
size-small = 작게
size-normal = 보통
size-large = 크게
s-language = 언어
lang-system = 시스템({ $name })
sec-updates = 업데이트
s-check = 확인
upd-launch = 실행할 때
upd-daily = 매일
upd-weekly = 매주
upd-never = 안 함
upd-note = github.com의 릴리스 목록을 읽습니다. 사용자나 책에 관한 정보는 보내지 않습니다. 새 버전은 제안만 하고 설치하지 않습니다. 다운로드는 서명이 맞을 때 다운로드 폴더에 저장합니다. 이 버전에 따름: 테스트 빌드는 베타, 정식 릴리스는 안정 채널을 따릅니다.
s-channel = 채널
upd-ch-build = 이 버전에 따름
upd-ch-stable = 안정
upd-ch-beta = 베타
upd-check-now = 지금 확인
upd-checking = 확인 중…
upd-newest = { $version }이(가) 최신 버전입니다.
upd-failed = 확인할 수 없음: { $reason }
upd-available = ePubLift { $version } 출시
upd-beta = 베타
upd-notes = 새로운 기능
upd-download = 다운로드
upd-page = 릴리스 페이지
upd-later = 나중에
upd-skip = 이 버전 건너뛰기
upd-close = 닫기
upd-downloading = 다운로드 중…
upd-downloaded = 다운로드됨: { $file }
upd-dl-failed = 다운로드할 수 없음: { $reason }
upd-bad-sig = 다운로드한 파일의 서명이 맞지 않아 저장하지 않았습니다.
upd-no-file = 이 버전에는 아직 이 컴퓨터용 서명된 파일이 없습니다. 릴리스 페이지에 있습니다.
upd-replace = ePubLift를 종료하고 새 앱으로 바꾸세요.
upd-no-notes = 이 릴리스에는 노트가 없습니다.
sec-processing = 처리
s-cores = 코어
cores-note = 일괄 작업은 기본적으로 두 개를 뺀 모든 코어를 씁니다.
sec-output = 출력
s-save-to = 저장 위치
save-next = 책과 같은 곳
save-folder = 이 폴더
s-folder = 폴더
choose = 선택…
s-target = 대상 형식
s-image-format = 이미지 형식
s-quality = 이미지 품질
img-keep = 그대로 유지
opt-34-note = EPUB 3.4는 초안입니다. 실험적이며 아직 모든 리더가 지원하지는 않습니다.
sec-metadata = 메타데이터
s-on-save = 저장할 때
msave-keep = 원본 유지
msave-over = 원본에 덮어쓰기
s-open-library = Open Library
s-google-books = Google Books
look-up = 빠진 항목 찾기
s-api-key = API 키
api-key-hint = 선택 사항, 더 많은 요청용
sec-ocr = 문자 인식(OCR)
s-models = 모델
models-ready = 다운로드됨 · { $mb }MB
delete-models = 모델 삭제

## Save
save-done = { $file }(으)로 저장했습니다
save-updated = { $file } 업데이트됨
save-over-note = 저장하면 원본에 덮어씁니다
save-nothing = 저장할 내용이 없습니다: 바뀐 항목이 없습니다
save-bad-isbn = 저장하지 않음: ISBN이 올바르지 않습니다
save-bad-series = 저장되지 않음: 시리즈 번호는 숫자(4, 2.5, 1-6)여야 하며 시리즈 이름이 필요합니다
save-bad-cover = 저장하지 않음: 표지는 10MB 이하의 JPEG 또는 PNG여야 합니다
save-worse = 저장하지 않음: 결과에 원본보다 오류가 많았습니다
save-failed = 저장하지 않음: { $reason }
cover-new = 새 표지: { $file } · { $kb }KB
folder-none = 선택한 폴더 없음

## Report
all-findings = 모든 문제 ({ $n })
back-to-list = ← 목록
save-report = 보고서 저장…
filter-all = 전체
filter-errors = 오류
filter-warnings = 경고
report-saved = 보고서를 { $file }(으)로 저장했습니다
more-kinds = + { $n }종류 더

## Table
search-hint = 검색
shown = { $total }권 중 { $shown }권 표시

## Book actions
reveal-finder = Finder에서 보기
reveal-folder = 폴더에서 보기
revalidate = 다시 검사
open-in-metadata = 메타데이터에서 열기

## Validation profile
sec-validation = 검사
s-profile = 프로필
profile-none = 표준
profile-dict = 사전
profile-edupub = EDUPUB
profile-idx = 색인
profile-preview = 미리 보기
profile-note = EPUB 확장 규격에 따라 만든 책도 검사합니다. 대부분의 책은 표준이면 됩니다.
profile-on = 프로필: { $name }

## Next step
go-repair = 복구로 계속
missing-fields = 없음: { $fields }

## Unique identifier
uid-none = 없음
uid-new-isbn = ISBN으로 새로 만들기
uid-new-short = 새로:
uid-new-random = 무작위로 새로 만들기(저장할 때)

## Library
summary-checked = 새 책 { $new }권, 바뀐 책 { $changed }권 검사함
summary-moved = 옮겨진 책 { $n }권
summary-gone = 없어진 책 { $n }권
up-to-date = 최신 · { $total }권
rules-changed = 규칙이 바뀌었습니다(epubveri { $version }). { $n }권을 모두 다시 검사할까요? 약 { $secs }초
recheck-all = 다시 검사
later = 나중에
loading-all = 모든 위치를 읽는 중…

## Repair (texts shared with the web page)
rep-working = 처리 중…
rep-h-nothing = 자동으로 고칠 것이 없습니다
rep-h-nothing-valid = 복구할 것이 없습니다
rep-nothing = 이 책에는 문제가 있지만 확실히 맞는 수정은 없습니다 — 사람이 판단해야 합니다. 검사를 실행하면 볼 수 있습니다.
rep-nothing-valid = 이 EPUB은 이미 검사를 통과합니다. ✓
rep-plan = 수정 { $n }개: 안전 { $s }개, 판단 필요 { $d }개.
rep-select-all = 모두 선택
rep-select-safe = 안전한 것만
rep-apply = 선택한 수정 { $n }개 적용
rep-tier-safe = 안전
rep-tier-decide = 직접 판단
rep-out-applied = 수정됨
rep-out-skipped = 건너뜀
rep-out-reverted = 되돌림
rep-reverted-for = 자동으로 되돌렸습니다: { $f } 항목을 추가했기 때문입니다.
rep-none-applied = 적용된 수정이 없어 책이 바뀌지 않았습니다.
rep-valid = 복구된 책이 검사를 통과합니다.
rep-revealed = 원래부터 책에 있던 항목 { $n }개가 더 나타났습니다: 수정 덕분에 검사기가 책의 일부를 처음으로 확인할 수 있었습니다.
rep-again = 더 많은 수정 찾기 →
tile-fatal = 치명적
rep-planning = 수정 사항을 찾는 중…
rep-not-valid = 사람이 판단해야 할 문제가 남아 있습니다. 검사에서 확인할 수 있습니다.
rep-start-hint = 또는 검사에서 오류가 있는 책을 선택하고 복구(으)로 전환하세요.

## Optimize
open-in-optimize = 최적화에서 열기
open-in-ereader = 전자책 리더에서 열기
go-optimize = 최적화로 계속
go-metadata = 메타데이터로 계속
tile-size = 크기
tile-size-after = 변환 후
tile-change = 변화
opt-blocked-h = 아직 최적화할 수 없습니다
opt-blocked-repair = 이 책에는 오류가 { $n }개 있습니다. 오류가 있는 책은 최적화하지 않습니다. 변환하면 더 나빠질 수 있습니다. 먼저 복구하세요.
opt-blocked-meta = 이 책에는 오류가 { $n }개 있고 핵심 메타데이터가 부족합니다. 먼저 메타데이터를 채운 다음 복구하세요. 오류가 있는 책은 최적화하지 않습니다.
opt-copy-note = 저장할 때까지 아무것도 쓰지 않습니다. 저장하면 새 파일로 쓰고 원본은 유지됩니다.
opt-over-note = 저장할 때까지 아무것도 쓰지 않습니다. 저장하면 원본에 덮어씁니다.
opt-warnings = 경고가 { $n }개 있지만 최적화를 막지는 않습니다.
opt-missing = 누락된 메타데이터: { $fields }. 최적화로는 추가할 수 없고 메타데이터에서 추가할 수 있습니다.
opt-settings = 설정에서 변경
opt-checking = 책을 확인하는 중…
opt-working = 최적화하는 중…
opt-images = 이미지 { $total }개 중 { $n }개 변환
opt-warnings-after = 경고 { $n }개가 남았습니다
opt-worse = 저장되지 않음: 최적화한 책에 오류가 { $n }개 생기기 때문입니다.
opt-start-hint = 또는 검사에서 유효한 책을 선택하고 최적화(으)로 전환하세요.
why-h = 크기가 바뀐 이유
why-images = 이미지: { $total }개 중 { $n }개 변환
why-images-kept = 이미지: 그대로 두고 다시 묶음
why-added = EPUB 3에 필요한 파일: { $files }
why-removed = 더 이상 필요 없는 파일: { $files }
why-changed = EPUB 3에 맞춘 본문, 스타일, 패키지 파일
why-changed-kobo = Kobo의 페이지·통계 표시를 넣고 EPUB 3에 맞춘 본문 파일
why-packaging = 바뀌지 않은 파일을 다시 압축
save-copy = 사본으로 저장
cancel = 취소
preview-ready = 아직 저장되지 않음: 저장하거나 취소하세요

## About
about = 정보
about-back = 뒤로
about-desktop = 데스크톱
about-what = 독자와 출판사를 위한 Rust로 작성된 EPUB 도구 모음: 책을 검사하고, 메타데이터를 채우고, 복구하고, 최적화합니다.
about-license = ePubLift는 자유 소프트웨어입니다. GNU Affero General Public License 버전 3 또는 (원하는 경우) 그 이후 버전의 조건에 따라 재배포하거나 수정할 수 있습니다. 어떠한 보증도 제공하지 않습니다.
about-license-text = 라이선스 전문
about-third-party = 타사 라이선스
about-third-party-n = 타사 라이선스 ({ $n })
about-source = 소스 코드
about-privacy-h = 개인정보
about-privacy = ePubLift는 이 컴퓨터에서 작동하며 책은 절대 업로드되지 않습니다. 인터넷에 연결되는 것은 두 가지뿐입니다: 업데이트 확인은 github.com에 새 버전이 있는지 묻고, 빈칸 채우기는 요청할 때 책의 ISBN을 Open Library나 Google Books로 보냅니다. 어느 것도 책을 보내지 않습니다.
about-support-h = ePubLift 후원
about-support = ePubLift는 무료이며 앞으로도 무료입니다. 광고나 추적이 없습니다. 도움이 되었다면 개발을 후원할 수 있습니다.

## eReader
ere-run = Kobo용으로 준비
ere-note = Kobo의 페이지와 독서 통계 표시를 넣은 Kobo용 사본(.kepub.epub)을 만듭니다. 원래 책은 그대로 유지됩니다. 저장할 때까지 아무것도 쓰지 않습니다.
ere-blocked-h = 아직 전자책 리더용으로 준비할 수 없습니다
ere-blocked-repair = 이 책에는 오류가 { $n }개 있습니다. 오류가 있는 책은 전자책 리더용으로 변환하지 않습니다. 더 나빠질 수 있습니다. 먼저 복구하세요.
ere-blocked-meta = 이 책에는 오류가 { $n }개 있고 핵심 메타데이터가 부족합니다. 먼저 메타데이터를 채운 다음 복구하세요. 오류가 있는 책은 전자책 리더용으로 변환하지 않습니다.
ere-missing = 누락된 메타데이터: { $fields }. 리더의 서재에서 비어 보입니다. 메타데이터에서 추가할 수 있습니다.
ere-worse = 저장되지 않음: Kobo용 사본에 오류가 { $n }개 생기기 때문입니다.
ere-working = Kobo용 사본을 준비하는 중…
kobo-webp-note = Kobo는 WebP 플러그인이 설치된 경우에만 WebP 이미지를 표시합니다. 없으면 빈칸으로 보입니다. 플러그인이 없다면 그대로 두세요.
ere-start-hint = 또는 검사에서 유효한 책을 선택하고 전자책 리더(으)로 전환하세요.
go-ereader = 전자책 리더로 계속
opt-errors-stay = 이 책에는 복구로 고칠 수 없는 오류가 { $n }개 있습니다. 사람만 고칠 수 있습니다. 최적화로도 고쳐지지 않고 책에 남습니다. 어떤 종류의 오류도 늘지 않을 때만 저장됩니다.
ere-errors-stay = 이 책에는 복구로 고칠 수 없는 오류가 { $n }개 있습니다. 사람만 고칠 수 있습니다. Kobo용 사본에도 남습니다. 어떤 종류의 오류도 늘지 않을 때만 저장됩니다.
opt-run-anyway = 그래도 최적화
ere-run-anyway = 그래도 Kobo용으로 준비
opt-errors-left = 오류 { $n }개가 남았습니다. 모두 원래 책에 있던 것입니다
opt-alt-revealed = EPUB 3에서는 이미지 { $n }개에 대체 텍스트가 필요합니다. EPUB 2는 이를 검사하지 않았습니다
opt-rose = 저장되지 않음: 최적화하면 다음 종류의 오류가 늘어납니다: { $kinds }
ere-rose = 저장되지 않음: Kobo용 사본에서 다음 종류의 오류가 늘어납니다: { $kinds }
arc-archive = 보관하기
open-archive = 보관 파일 열기…
arc-empty-restore = .eparc 보관 파일을 여세요
arc-start-hint-archive = 책을 더 작은 .eparc 보관 파일로 압축합니다. 책 자체는 건드리지 않습니다.
arc-start-hint-restore = .eparc 보관 파일의 책을 EPUB으로 되돌립니다. 모든 파일을 보관 파일과 대조합니다.
arc-note-archive = 저장하기 전에는 아무것도 쓰지 않습니다. 보관 파일을 보여 주기 전에 여기서 다시 풀어 각 파일을 책의 파일과 비교합니다.
arc-note-restore = 저장하기 전에는 아무것도 쓰지 않습니다. 각 파일은 보관 파일에 기록된 체크섬으로 확인합니다.
arc-verified-archive = 확인을 위해 다시 풀었습니다: 책의 파일 { $n }개가 모두 바이트 단위로 같게 돌아왔습니다.
arc-verified-restore = 파일 { $n }개가 모두 보관 파일의 체크섬과 일치합니다.
arc-content-exact = 내용은 같습니다. .epub 컨테이너를 새로 쓰므로 파일 전체는 같지 않을 수 있습니다.
arc-restored-valid = 복원한 책은 검증을 통과합니다.
arc-restored-errors = 복원한 책에 오류가 { $n }개 있습니다. 보관할 때부터 있던 것입니다.
arc-working-archive = 보관하고 확인하는 중…
arc-working-restore = 복원하는 중…
open-in-archive = 보관에서 열기
arc-drop-restore = .eparc 보관 파일을 여기에 놓으세요
about-engines-h = 엔진
eng-epubveri = 검증기: EPUB 명세에 따라 책을 확인합니다
eng-epubsana = 복구기: 수정을 제안하고 선택한 것을 적용합니다
eng-imagoverto = 이미지: 변환하되 원본이 더 나으면 원본을 유지합니다
eng-kepubverto = Kobo: 전자책 단말기용 사본(.kepub.epub)을 만듭니다
