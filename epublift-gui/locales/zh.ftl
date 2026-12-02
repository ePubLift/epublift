# ePubLift 桌面版 — 简体中文。ID 与 en.ftl 相同。

app-title = ePubLift

## 模式
mode-validate = 校验
mode-repair = 修复
mode-metadata = 元数据
mode-optimize = 优化
mode-ereader = 电子阅读器
mode-archive = 归档
mode-restore = 还原
mode-import = 创建 EPUB
nav-modes = 模式
nav-settings = 设置
coming-soon = 将在后续版本中提供

## 校验
choose-folder = 选择文件夹…
add-files = 添加文件…
validate = 校验
stop = 停止
no-folder = 未选择文件夹
folder-hint = · { $n } 本书 · 将文件或文件夹拖放到这里
tile-books = 书籍
tile-valid = 有效
tile-warnings = 警告
tile-errors = 错误
progress-ready = 就绪
progress-checking = 正在校验 { $done } / { $total }
progress-done = 完成 · { $total } 本书，用时 { $secs } 秒
col-status = 状态
col-title = 标题
col-file = 文件
col-epub = EPUB
col-errors = 错误
col-warnings = 警告
col-size = 大小
status-valid = 有效
status-warnings = 有警告
status-errors = 有错误
status-unreadable = 无法读取
status-checking = 校验中
status-not-checked = 未校验
sev-fatal = 致命
sev-error = 错误
sev-warning = 警告
detail-counts = · { $errors } 个错误，{ $warnings } 个警告 · { $ms } 毫秒
detail-none = 没有发现问题。
detail-empty = 选择一本书以查看发现的问题。
open-in-repair = 在修复中打开
size-mb = { $mb } MB

## 元数据
open-book = 打开书籍…
meta-empty = 打开一本书，或在校验中选择一本
meta-drop = 将 EPUB 拖到这里
meta-pick-validate = 在校验中选择
meta-start-hint = 或在校验中右键点击一本书，选择“在元数据中打开”。在校验中选中的书，切换到元数据时会自动打开。
meta-file = · EPUB { $version } · { $mb } MB
no-cover = 无封面
replace-cover = 更换封面…
f-title = 标题
f-author = 作者
f-translator = 译者
f-sort-as = 排序名
f-language = 语言
blang-none = 未设置
blang-use = 使用“{ $tag }”
f-published = 出版日期
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = 1月 2月 3月 4月 5月 6月 7月 8月 9月 10月 11月 12月
cal-weekdays = 一 二 三 四 五 六 日
date-day = { $y }年{ $m }月{ $d }日
date-month = { $y }年{ $m }月
date-none = 未设置
date-year = 仅年份
f-publisher = 出版社
f-series = 丛书
f-isbn = ISBN
f-identifier = 标识符
f-subjects = 主题
f-description = 简介
desc-rich-note = 以纯文本显示：编辑后斜体、粗体和链接将被移除
fill-gaps = 从 Open Library 补全
fill-gaps-google = 从 Google Books 填补空缺
enrich-busy = 正在查找 ISBN { $isbn }…
enrich-no-isbn = 请先输入有效的 ISBN：按 ISBN 查找
enrich-off = 设置中 Open Library 和 Google Books 均已关闭
enrich-done = 已从 { $provider } 填入：{ $fields }。请检查后保存。
enrich-nothing = { $provider }：没有可填入空白字段的信息
enrich-lang = 部分字段已略过：找到的版本是另一种语言
enrich-failed = 查找失败：{ $reason }
missing = 缺少 { $n } 个字段
revert = 还原更改
save = 保存

## 设置
settings = 设置
restore-defaults = 恢复默认
apply-at-once = 更改立即生效
sec-appearance = 外观
s-theme = 主题
theme-system = 跟随系统
theme-light = 浅色
theme-dark = 深色
theme-rosegold = 玫瑰金
theme-gold = 金色
s-text-size = 文字大小
size-small = 小
size-normal = 标准
size-large = 大
s-language = 语言
lang-system = 跟随系统（{ $name }）
sec-updates = 更新
s-check = 检查
upd-launch = 启动时
upd-daily = 每天
upd-weekly = 每周
upd-never = 从不
upd-note = 读取 github.com 上的版本列表；不发送任何关于您或您的书的信息。新版本只会提示，绝不自动安装：“下载”在签名有效时将其保存到“下载”文件夹。按此版本：测试版跟随测试频道，正式版跟随稳定频道。
s-channel = 频道
upd-ch-build = 按此版本
upd-ch-stable = 稳定
upd-ch-beta = 测试
upd-check-now = 立即检查
upd-checking = 正在检查…
upd-newest = { $version } 是最新版本。
upd-failed = 无法检查：{ $reason }
upd-available = ePubLift { $version } 已发布
upd-beta = 测试版
upd-notes = 新功能
upd-download = 下载
upd-page = 版本页面
upd-later = 稍后
upd-skip = 跳过此版本
upd-close = 关闭
upd-downloading = 正在下载…
upd-downloaded = 已下载：{ $file }
upd-dl-failed = 无法下载：{ $reason }
upd-bad-sig = 下载文件的签名无效，未保存。
upd-no-file = 此版本还没有适用于这台电脑的签名文件；版本页面上有。
upd-replace = 退出 ePubLift，用新版本替换它。
upd-no-notes = 此版本没有说明。
sec-processing = 处理
s-cores = 核心数
cores-note = 批量处理默认使用除两个之外的所有核心。
sec-output = 输出
s-save-to = 保存到
save-next = 书籍所在位置
save-folder = 此文件夹
s-folder = 文件夹
choose = 选择…
s-target = 目标格式
s-image-format = 图片格式
s-quality = 图片质量
img-keep = 保持原样
opt-34-note = EPUB 3.4 是草案：属实验性，并非所有阅读器都已支持。
sec-metadata = 元数据
s-on-save = 保存时
msave-keep = 保留原文件
msave-over = 覆盖原文件
s-open-library = Open Library
s-google-books = Google Books
look-up = 查找缺失的字段
s-api-key = API 密钥
api-key-hint = 可选，用于更多请求
sec-ocr = 文字识别（OCR）
s-models = 模型
models-ready = 已下载 · { $mb } MB
delete-models = 删除模型

## Save
save-done = 已保存为 { $file }
save-updated = 已更新 { $file }
save-over-note = 保存将覆盖原文件
save-nothing = 无需保存：没有字段发生变化
save-bad-isbn = 未保存：ISBN 无效
save-bad-series = 未保存：丛书编号须为数字（4、2.5、1-6），并需要丛书名称
save-bad-cover = 未保存：封面必须是不超过 10 MB 的 JPEG 或 PNG
save-worse = 未保存：结果的错误比原书更多
save-failed = 未保存：{ $reason }
cover-new = 新封面：{ $file } · { $kb } KB
folder-none = 未选择文件夹

## Report
all-findings = 全部问题（{ $n }）
back-to-list = ← 列表
save-report = 保存报告…
filter-all = 全部
filter-errors = 错误
filter-warnings = 警告
report-saved = 报告已保存为 { $file }
more-kinds = + 另外 { $n } 类

## Table
search-hint = 搜索
shown = 显示 { $shown } / { $total }

## Book actions
reveal-finder = 在访达中显示
reveal-folder = 在文件夹中显示
revalidate = 重新校验
open-in-metadata = 在元数据中打开

## Validation profile
sec-validation = 校验
s-profile = 配置
profile-none = 标准
profile-dict = 词典
profile-edupub = EDUPUB
profile-idx = 索引
profile-preview = 预览
profile-note = 同时按 EPUB 扩展规范检查书籍。大多数书籍使用标准即可。
profile-on = 配置：{ $name }

## Next step
go-repair = 继续修复
missing-fields = 缺少：{ $fields }

## Unique identifier
uid-none = 无
uid-new-isbn = 根据 ISBN 新建
uid-new-short = 新：
uid-new-random = 随机新建（保存时）

## Library
summary-checked = 已校验新书 { $new } 本、变更 { $changed } 本
summary-moved = 移动 { $n } 本
summary-gone = 已不在 { $n } 本
up-to-date = 已是最新 · { $total } 本
rules-changed = 规则已变化（epubveri { $version }）：重新校验全部 { $n } 本书？约 { $secs } 秒
recheck-all = 重新校验
later = 稍后
loading-all = 正在读取全部位置…

## Repair (texts shared with the web page)
rep-working = 处理中…
rep-h-nothing = 没有可自动修复的问题
rep-h-nothing-valid = 无需修复
rep-nothing = 这本书有问题，但都没有确定正确的修复 — 需要人来决定。运行校验即可查看。
rep-nothing-valid = 这个 EPUB 已通过校验。✓
rep-plan = 共 { $n } 项修复：{ $s } 项安全，{ $d } 项需要你决定。
rep-select-all = 全选
rep-select-safe = 仅安全项
rep-apply = 应用所选的 { $n } 项修复
rep-tier-safe = 安全
rep-tier-decide = 由你决定
rep-out-applied = 已修复
rep-out-skipped = 已跳过
rep-out-reverted = 已撤销
rep-reverted-for = 已自动撤销：它增加了一条 { $f } 问题。
rep-none-applied = 没有应用任何修复，书未改变。
rep-valid = 修复后的书通过校验。
rep-revealed = 又出现了 { $n } 条一直存在于书中的问题：某项修复让校验器第一次检查到了书的一部分。
rep-again = 查找更多修复 →
tile-fatal = 致命
rep-planning = 正在查找修复…
rep-not-valid = 仍有需要人来决定的问题：校验会列出它们。
rep-start-hint = 或在校验中选择有错误的书，再切换到修复。

## Optimize
open-in-optimize = 在优化中打开
open-in-ereader = 在电子阅读器中打开
go-optimize = 继续优化
go-metadata = 前往元数据
tile-size = 大小
tile-size-after = 之后
tile-change = 变化
opt-blocked-h = 暂不能优化
opt-blocked-repair = 这本书有 { $n } 个错误。有错误的书不做优化：转换可能让它更糟。请先修复。
opt-blocked-meta = 这本书有 { $n } 个错误，且核心元数据不完整。请先补全元数据，再修复：有错误的书不做优化，转换可能让它更糟。
opt-copy-note = 保存前不会写入任何内容；保存时另存为新文件，原文件保留。
opt-over-note = 保存前不会写入任何内容；保存时覆盖原文件。
opt-warnings = 有 { $n } 个警告，不影响优化。
opt-missing = 缺少元数据：{ $fields }。优化无法补上，元数据可以。
opt-settings = 在设置中更改
opt-checking = 正在检查这本书…
opt-working = 正在优化…
opt-images = 已转换 { $total } 张图片中的 { $n } 张
opt-warnings-after = 仍有 { $n } 个警告
opt-worse = 未保存：优化后的书会有 { $n } 个错误。
opt-start-hint = 或在校验中选择一本有效的书，再切换到优化。
why-h = 大小为何变化
why-images = 图片：{ $total } 张中转换了 { $n } 张
why-images-kept = 图片：保持原样，重新打包
why-added = EPUB 3 要求的文件：{ $files }
why-removed = 不再需要的文件：{ $files }
why-changed = 为 EPUB 3 更新的文本、样式和包文件
why-changed-kobo = 加入 Kobo 分页和统计标记、并更新为 EPUB 3 的文本文件
why-packaging = 未改动的文件重新压缩
save-copy = 另存为副本
cancel = 放弃
preview-ready = 尚未保存：请保存或放弃

## About
about = 关于
about-back = 返回
about-desktop = 桌面版
about-what = 为读者和出版者打造、以 Rust 编写的 EPUB 工具箱：校验、补全元数据、修复并优化你的书。
about-license = ePubLift 是自由软件：你可以依照 GNU Affero 通用公共许可证第 3 版或（由你选择）任何更新版本的条款再分发和/或修改它。本软件不提供任何担保。
about-license-text = 许可证全文
about-third-party = 第三方许可证
about-third-party-n = 第三方许可证（{ $n }）
about-source = 源代码
about-privacy-h = 隐私
about-privacy = ePubLift 在这台电脑上运行，你的书永远不会被上传。只有两件事会联网：检查更新会向 github.com 询问是否有新版本；补填空缺会在你要求时把书的 ISBN 发送给 Open Library 或 Google Books。它们都不会发送你的书。
about-support-h = 支持 ePubLift
about-support = ePubLift 免费，并将一直免费，没有广告和跟踪。如果它对你有帮助，欢迎支持它的开发。

## eReader
ere-run = 为 Kobo 准备
ere-note = 生成带有 Kobo 分页和阅读统计标记的 Kobo 副本（.kepub.epub），原书保留不变。保存前不会写入任何内容。
ere-blocked-h = 暂不能为电子阅读器准备
ere-blocked-repair = 这本书有 { $n } 个错误。有错误的书不会为电子阅读器转换：转换可能让它更糟。请先修复。
ere-blocked-meta = 这本书有 { $n } 个错误，且核心元数据不完整。请先补全元数据，再修复：有错误的书不会为电子阅读器转换。
ere-missing = 缺少元数据：{ $fields }。在阅读器书库中会显示为空；元数据可以补上。
ere-worse = 未保存：Kobo 副本会有 { $n } 个错误。
ere-working = 正在准备 Kobo 副本…
kobo-webp-note = Kobo 仅在安装 WebP 插件后才显示 WebP 图片，否则显示为空白。若你的 Kobo 未安装，请保持原样。
ere-start-hint = 或在校验中选择一本有效的书，再切换到电子阅读器。
go-ereader = 继续到电子阅读器
opt-errors-stay = 这本书有 { $n } 个修复无法解决的错误，只能由人处理。优化不会修复它们，它们会留在书中；只有当任何一类错误都没有增加时才会保存结果。
ere-errors-stay = 这本书有 { $n } 个修复无法解决的错误，只能由人处理。Kobo 副本中也会保留；只有当任何一类错误都没有增加时才会保存。
opt-run-anyway = 仍然优化
ere-run-anyway = 仍然为 Kobo 准备
opt-errors-left = 仍有 { $n } 个错误，均为书中原有
opt-alt-revealed = EPUB 3 要求 { $n } 张图片提供替代文本，EPUB 2 不检查这一点
opt-rose = 未保存：优化会增加以下类型的错误：{ $kinds }
ere-rose = 未保存：Kobo 副本会增加以下类型的错误：{ $kinds }
arc-archive = 归档
open-archive = 打开归档…
arc-empty-restore = 打开一个 .eparc 归档
arc-start-hint-archive = 书会被压缩成更小的 .eparc 归档；书本身不会被改动。
arc-start-hint-restore = 把 .eparc 归档中的书还原为 EPUB，每个文件都与归档核对。
arc-note-archive = 保存前不会写入任何内容。提供归档之前，会在这里重新解开，并把每个文件与书中的文件比较。
arc-note-restore = 保存前不会写入任何内容。每个文件都用归档记录的校验和核对。
arc-verified-archive = 已重新解开核对：书中全部 { $n } 个文件逐字节一致。
arc-verified-restore = 全部 { $n } 个文件与归档的校验和一致。
arc-content-exact = 内容相同；.epub 容器会重新写入，因此整个文件可能不完全一致。
arc-restored-valid = 还原的书通过了验证。
arc-restored-errors = 还原的书有 { $n } 个错误；归档时就已存在。
arc-working-archive = 正在归档并核对…
arc-working-restore = 正在还原…
open-in-archive = 在归档中打开
arc-drop-restore = 将 .eparc 归档拖到这里
about-engines-h = 引擎
eng-epubveri = 验证器：按照 EPUB 规范检查书籍
eng-epubsana = 修复器：提出修复建议，并应用您选择的修复
eng-imagoverto = 图片：转换图片，原图更好时保留原图
eng-kepubverto = Kobo：准备阅读器副本（.kepub.epub）
