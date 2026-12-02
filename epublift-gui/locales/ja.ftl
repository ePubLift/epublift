# ePubLift デスクトップ — 日本語。ID は en.ftl と同じ。

app-title = ePubLift

## モード
mode-validate = 検証
mode-repair = 修復
mode-metadata = メタデータ
mode-optimize = 最適化
mode-ereader = 電子書籍リーダー
mode-archive = アーカイブ
mode-restore = 復元
mode-import = EPUB を作成
nav-modes = モード
nav-settings = 設定
coming-soon = 今後のバージョンで追加されます

## 検証
choose-folder = フォルダを選択…
add-files = ファイルを追加…
validate = 検証
stop = 停止
no-folder = フォルダ未選択
folder-hint = · { $n } 冊 · ファイルやフォルダをここにドロップ
tile-books = 書籍
tile-valid = 正常
tile-warnings = 警告
tile-errors = エラー
progress-ready = 準備完了
progress-checking = 検証中 { $done } / { $total }
progress-done = 完了 · { $total } 冊を { $secs } 秒で
col-status = 状態
col-title = タイトル
col-file = ファイル
col-epub = EPUB
col-errors = エラー
col-warnings = 警告
col-size = サイズ
status-valid = 正常
status-warnings = 警告あり
status-errors = エラーあり
status-unreadable = 読み込み不可
status-checking = 検証中
status-not-checked = 未検証
sev-fatal = 致命的
sev-error = エラー
sev-warning = 警告
detail-counts = · エラー { $errors } 件、警告 { $warnings } 件 · { $ms } ミリ秒
detail-none = 指摘はありません。
detail-empty = 書籍を選ぶと指摘が表示されます。
open-in-repair = 修復で開く
size-mb = { $mb } MB

## メタデータ
open-book = 書籍を開く…
meta-empty = 書籍を開くか、検証で選択してください
meta-drop = ここに EPUB をドロップ
meta-pick-validate = 検証で選ぶ
meta-start-hint = または検証で本を右クリックして「メタデータで開く」を選びます。検証で選んだ本はメタデータに切り替えると開きます。
meta-file = · EPUB { $version } · { $mb } MB
no-cover = 表紙なし
replace-cover = 表紙を変更…
f-title = タイトル
f-author = 著者
f-translator = 翻訳
f-sort-as = 読み
f-language = 言語
blang-none = 未設定
blang-use = 「{ $tag }」を使う
f-published = 発行日
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = 1月 2月 3月 4月 5月 6月 7月 8月 9月 10月 11月 12月
cal-weekdays = 月 火 水 木 金 土 日
date-day = { $y }年{ $m }月{ $d }日
date-month = { $y }年{ $m }月
date-none = 未設定
date-year = 年のみ
f-publisher = 出版社
f-series = シリーズ
f-isbn = ISBN
f-identifier = 識別子
f-subjects = 件名
f-description = 説明
desc-rich-note = プレーンテキストで表示中：編集すると斜体・太字・リンクは削除されます
fill-gaps = Open Library で補う
fill-gaps-google = Google Books で空欄を埋める
enrich-busy = ISBN { $isbn } を検索中…
enrich-no-isbn = 先に有効な ISBN を入力してください（ISBN で検索します）
enrich-off = 設定で Open Library と Google Books がオフになっています
enrich-done = { $provider } から入力しました：{ $fields }。確認してから保存してください。
enrich-nothing = { $provider }：空欄に入る情報はありません
enrich-lang = 一部の項目を省略：見つかった版は別の言語です
enrich-failed = 検索に失敗しました：{ $reason }
missing = { $n } 項目が未入力
revert = 元に戻す
save = 保存

## 設定
settings = 設定
restore-defaults = 初期設定に戻す
apply-at-once = 変更はすぐに反映されます
sec-appearance = 外観
s-theme = テーマ
theme-system = システム
theme-light = ライト
theme-dark = ダーク
theme-rosegold = ローズ
theme-gold = ゴールド
s-text-size = 文字サイズ
size-small = 小
size-normal = 標準
size-large = 大
s-language = 言語
lang-system = システム（{ $name }）
sec-updates = アップデート
s-check = 確認
upd-launch = 起動時
upd-daily = 毎日
upd-weekly = 毎週
upd-never = しない
upd-note = github.com のリリース一覧を読みます。あなたや本についての情報は何も送りません。新しいバージョンは提案するだけで、インストールはしません。「ダウンロード」は署名が正しい場合に「ダウンロード」フォルダーへ保存します。「このバージョンに従う」: テスト版はベータ、正式版は安定版を追います。
s-channel = チャンネル
upd-ch-build = このバージョンに従う
upd-ch-stable = 安定版
upd-ch-beta = ベータ
upd-check-now = 今すぐ確認
upd-checking = 確認中…
upd-newest = { $version } が最新のバージョンです。
upd-failed = 確認できませんでした: { $reason }
upd-available = ePubLift { $version } が出ました
upd-beta = ベータ
upd-notes = 新機能
upd-download = ダウンロード
upd-page = リリースページ
upd-later = 後で
upd-skip = このバージョンをスキップ
upd-close = 閉じる
upd-downloading = ダウンロード中…
upd-downloaded = ダウンロードしました: { $file }
upd-dl-failed = ダウンロードできませんでした: { $reason }
upd-bad-sig = ダウンロードの署名が正しくないため、保存しませんでした。
upd-no-file = このバージョンにはまだこのコンピューター用の署名付きファイルがありません。リリースページにあります。
upd-replace = ePubLift を終了して、新しいものと置き換えてください。
upd-no-notes = このリリースにはノートがありません。
sec-processing = 処理
s-cores = コア数
cores-note = 一括処理では、既定で 2 つを除くすべてのコアを使います。
sec-output = 出力
s-save-to = 保存先
save-next = 書籍と同じ場所
save-folder = このフォルダ
s-folder = フォルダ
choose = 選択…
s-target = 出力形式
s-image-format = 画像形式
s-quality = 画質
img-keep = そのまま
opt-34-note = EPUB 3.4 は草案です。実験的で、まだすべてのリーダーが対応しているわけではありません。
sec-metadata = メタデータ
s-on-save = 保存時
msave-keep = 元のファイルを残す
msave-over = 元のファイルに上書き
s-open-library = Open Library
s-google-books = Google Books
look-up = 不足項目を検索
s-api-key = API キー
api-key-hint = 任意（問い合わせ回数を増やす場合）
sec-ocr = 文字認識（OCR）
s-models = モデル
models-ready = ダウンロード済み · { $mb } MB
delete-models = モデルを削除

## Save
save-done = { $file } として保存しました
save-updated = { $file } を更新しました
save-over-note = 保存すると元のファイルに上書きします
save-nothing = 保存する内容がありません：変更された項目はありません
save-bad-isbn = 保存されませんでした：ISBN が正しくありません
save-bad-series = 保存されませんでした：シリーズ番号は数字（4、2.5、1-6）で、シリーズ名が必要です
save-bad-cover = 保存されませんでした：表紙は 10 MB 以下の JPEG または PNG にしてください
save-worse = 保存されませんでした：結果のエラーが元の書籍より多くなりました
save-failed = 保存されませんでした：{ $reason }
cover-new = 新しい表紙：{ $file } · { $kb } KB
folder-none = フォルダ未選択

## Report
all-findings = すべての指摘（{ $n }）
back-to-list = ← 一覧
save-report = レポートを保存…
filter-all = すべて
filter-errors = エラー
filter-warnings = 警告
report-saved = レポートを { $file } として保存しました
more-kinds = + ほか { $n } 種類

## Table
search-hint = 検索
shown = { $total } 冊中 { $shown } 冊を表示

## Book actions
reveal-finder = Finder で表示
reveal-folder = フォルダで表示
revalidate = もう一度検証
open-in-metadata = メタデータで開く

## Validation profile
sec-validation = 検証
s-profile = プロファイル
profile-none = 標準
profile-dict = 辞書
profile-edupub = EDUPUB
profile-idx = 索引
profile-preview = プレビュー
profile-note = EPUB 拡張仕様に沿って作られた書籍も検証します。ほとんどの書籍は標準で十分です。
profile-on = プロファイル：{ $name }

## Next step
go-repair = 修復に進む
missing-fields = 未入力：{ $fields }

## Unique identifier
uid-none = なし
uid-new-isbn = ISBN から新しく作成
uid-new-short = 新規：
uid-new-random = ランダムに新しく作成（保存時）

## Library
summary-checked = 新規 { $new } 冊・変更 { $changed } 冊を検証しました
summary-moved = 移動 { $n } 冊
summary-gone = なくなった本 { $n } 冊
up-to-date = 最新 · { $total } 冊
rules-changed = ルールが変わりました（epubveri { $version }）。{ $n } 冊すべてを再検証しますか？ 約 { $secs } 秒
recheck-all = 再検証
later = あとで
loading-all = すべての箇所を読み込み中…

## Repair (texts shared with the web page)
rep-working = 処理中…
rep-h-nothing = 自動で直せるものはありません
rep-h-nothing-valid = 修復するものはありません
rep-nothing = この本には問題がありますが、確実に正しい修正はありません — 人が判断する必要があります。検証を実行すると確認できます。
rep-nothing-valid = この EPUB はすでに検証に合格しています。✓
rep-plan = { $n } 件の修正があります：安全 { $s } 件、要判断 { $d } 件。
rep-select-all = すべて選択
rep-select-safe = 安全なもののみ
rep-apply = 選択した { $n } 件の修正を適用
rep-tier-safe = 安全
rep-tier-decide = 要判断
rep-out-applied = 修正済み
rep-out-skipped = スキップ
rep-out-reverted = 取り消し
rep-reverted-for = 自動的に取り消されました：{ $f } の指摘を増やしたためです。
rep-none-applied = 修正は適用されず、本は変わっていません。
rep-valid = 修復した本は検証に合格しています。
rep-revealed = もともと本にあった指摘がさらに { $n } 件見つかりました：修正によって、検証ツールが初めて一部を確認できるようになったためです。
rep-again = さらに修正を探す →
tile-fatal = 致命的
rep-planning = 修正を探しています…
rep-not-valid = 人が判断すべき問題が残っています。検証で一覧できます。
rep-start-hint = または検証でエラーのある本を選び、修復に切り替えます。

## Optimize
open-in-optimize = 最適化で開く
open-in-ereader = 電子書籍リーダーで開く
go-optimize = 最適化に進む
go-metadata = メタデータに進む
tile-size = サイズ
tile-size-after = 変換後
tile-change = 増減
opt-blocked-h = まだ最適化できません
opt-blocked-repair = この本には { $n } 件のエラーがあります。エラーのある本は最適化しません。変換で悪化することがあるためです。先に修復してください。
opt-blocked-meta = この本には { $n } 件のエラーがあり、基本メタデータも不足しています。先にメタデータを補い、次に修復してください。エラーのある本は最適化しません。
opt-copy-note = 保存するまで何も書き込みません。保存すると新しいファイルとして書き込み、元のファイルは残ります。
opt-over-note = 保存するまで何も書き込みません。保存すると元のファイルに上書きします。
opt-warnings = 警告が { $n } 件ありますが、最適化はできます。
opt-missing = 不足しているメタデータ：{ $fields }。最適化では追加できません。メタデータで追加できます。
opt-settings = 設定で変更
opt-checking = 本を確認しています…
opt-working = 最適化しています…
opt-images = 画像 { $total } 枚中 { $n } 枚を変換
opt-warnings-after = 警告が { $n } 件残っています
opt-worse = 保存されませんでした：最適化した本に { $n } 件のエラーが生じるためです。
opt-start-hint = または検証で有効な本を選び、最適化に切り替えます。
why-h = サイズが変わった理由
why-images = 画像：{ $total } 枚中 { $n } 枚を変換
why-images-kept = 画像：そのまま、再パッケージ
why-added = EPUB 3 に必要なファイル：{ $files }
why-removed = 不要になったファイル：{ $files }
why-changed = EPUB 3 に合わせたテキスト・スタイル・パッケージファイル
why-changed-kobo = Kobo のページ・統計マークアップを加え、EPUB 3 に合わせたテキストファイル
why-packaging = 変更のないファイルを再圧縮
save-copy = コピーとして保存
cancel = 破棄
preview-ready = まだ保存していません。保存するか破棄してください

## About
about = このアプリについて
about-back = 戻る
about-desktop = デスクトップ
about-what = 読者と出版者のための、Rust で書かれた EPUB ツールボックス。本の検証、メタデータの補完、修復、最適化ができます。
about-license = ePubLift はフリーソフトウェアです。GNU Affero General Public License バージョン 3、または（任意で）それ以降のバージョンの条件で再配布や改変ができます。一切の保証はありません。
about-license-text = ライセンス全文
about-third-party = サードパーティのライセンス
about-third-party-n = サードパーティのライセンス（{ $n }）
about-source = ソースコード
about-privacy-h = プライバシー
about-privacy = ePubLift はこのコンピューター上で動作し、本がアップロードされることはありません。ネットに接続するのは次の二つだけです。更新の確認は github.com に新しいバージョンがあるか問い合わせます。空欄を埋めるは、求めたときに本の ISBN を Open Library または Google Books に送ります。どちらも本そのものは送りません。
about-support-h = ePubLift を支援
about-support = ePubLift は無料で、これからも無料です。広告やトラッキングはありません。役に立ったら開発を支援していただけます。

## eReader
ere-run = Kobo 用に準備
ere-note = Kobo のページと読書統計のマークアップを加えた Kobo 用コピー（.kepub.epub）を作ります。元の本はそのまま残ります。保存するまで何も書き込みません。
ere-blocked-h = まだ電子書籍リーダー用に準備できません
ere-blocked-repair = この本には { $n } 件のエラーがあります。エラーのある本は電子書籍リーダー用に変換しません。悪化することがあるためです。先に修復してください。
ere-blocked-meta = この本には { $n } 件のエラーがあり、基本メタデータも不足しています。先にメタデータを補い、次に修復してください。エラーのある本は電子書籍リーダー用に変換しません。
ere-missing = 不足しているメタデータ：{ $fields }。リーダーのライブラリでは空欄になります。メタデータで追加できます。
ere-worse = 保存されませんでした：Kobo 用コピーに { $n } 件のエラーが生じるためです。
ere-working = Kobo 用コピーを準備しています…
kobo-webp-note = Kobo は WebP プラグインが入っている場合だけ WebP 画像を表示します。ない場合は空白になります。プラグインがなければ「そのまま」を選んでください。
ere-start-hint = または検証で有効な本を選び、電子書籍リーダーに切り替えます。
go-ereader = 電子書籍リーダーに進む
opt-errors-stay = この本には修復では直せない { $n } 件のエラーがあります（人の手でしか直せません）。最適化では直らず本に残ります。どの種類のエラーも増えない場合だけ保存されます。
ere-errors-stay = この本には修復では直せない { $n } 件のエラーがあります（人の手でしか直せません）。Kobo 用コピーにも残ります。どの種類のエラーも増えない場合だけ保存されます。
opt-run-anyway = それでも最適化
ere-run-anyway = それでも Kobo 用に準備
opt-errors-left = エラーが { $n } 件残っています（すべて元から本にあったもの）
opt-alt-revealed = EPUB 3 では { $n } 枚の画像に代替テキストが必要です（EPUB 2 は確認していませんでした）
opt-rose = 保存されませんでした：最適化で次の種類のエラーが増えるためです：{ $kinds }
ere-rose = 保存されませんでした：Kobo 用コピーで次の種類のエラーが増えるためです：{ $kinds }
arc-archive = アーカイブする
open-archive = アーカイブを開く…
arc-empty-restore = .eparc アーカイブを開いてください
arc-start-hint-archive = 本はより小さな .eparc アーカイブにまとめられます。本そのものには手を加えません。
arc-start-hint-restore = .eparc アーカイブの本を EPUB として戻します。各ファイルはアーカイブと照合されます。
arc-note-archive = 保存するまで何も書き込みません。提示する前に、ここでアーカイブを開き直し、各ファイルを本のものと比較します。
arc-note-restore = 保存するまで何も書き込みません。各ファイルはアーカイブに記録されたチェックサムで確認します。
arc-verified-archive = 確認のため開き直しました：本の { $n } 個のファイルすべてが 1 バイトも違わず戻りました。
arc-verified-restore = { $n } 個のファイルすべてがアーカイブのチェックサムと一致しました。
arc-content-exact = 内容は同じです。.epub の入れ物は書き直すため、ファイル全体としては同一でないことがあります。
arc-restored-valid = 復元した本は検証に合格しています。
arc-restored-errors = 復元した本には { $n } 件のエラーがあります（アーカイブ時からありました）。
arc-working-archive = アーカイブして確認中…
arc-working-restore = 復元中…
open-in-archive = アーカイブで開く
arc-drop-restore = .eparc アーカイブをここにドロップ
about-engines-h = エンジン
eng-epubveri = 検証器：EPUB 仕様に照らして本を確認します
eng-epubsana = 修復器：修正を提案し、選んだものを適用します
eng-imagoverto = 画像：変換し、元の方が良ければ元を残します
eng-kepubverto = Kobo：電子書籍リーダー用のコピー（.kepub.epub）を作ります
