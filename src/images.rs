//! Image optimization: re-encode raster manifest images (JPEG/PNG) and update
//! every reference to them across the package.
//!
//! One image in, one image out is imagoverto's work: decoding, encoding, the
//! 1–100 quality scale, gray, alpha, limits. This module holds the book's
//! rules on top of it: which images, into what format for the EPUB version,
//! the quality cap at a source JPEG's own, keep the original when the result
//! is not smaller, and the manifest and reference rewrite.

use crate::opf::{ImageChange, ManifestItem};
use crate::util::{basename, quote, unquote, with_ext};
use anyhow::Result;
use image::DynamicImage;
use std::collections::HashMap;
use std::fs;
use std::io::Cursor;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use walkdir::WalkDir;

/// Output image format the optimizer re-encodes raster images to. WebP is the
/// EPUB 3.3 target; AVIF and JPEG XL become core media types in EPUB 3.4 and
/// are emitted under `--target 3.4` (experimental, behind the `epub34`
/// feature). JPEG and PNG, core in every EPUB version, are
/// the way back for readers that show none of the newer formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageFormat {
    #[default]
    WebP,
    Avif,
    Jxl,
    Jpeg,
    Png,
}

/// A way to stop the image pass from another thread (the desktop's Stop):
/// imagoverto's token, whose WebP, AVIF and JPEG XL encoders stop within
/// milliseconds. Clones share one flag.
pub use imagoverto::Cancel;

/// How much encoding time is spent on a smaller file
/// (`--image-compression`). Never changes the quality or the dimensions;
/// handed to imagoverto as it is. JPEG and PNG have no such setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageCompression {
    /// A smaller file for a longer encode: AVIF about seven times as long as
    /// `Balanced` (imagoverto 0.2.1). For the desktop, which has no deadline.
    Smaller,
    #[default]
    Balanced,
    Faster,
}

impl ImageCompression {
    fn to_imagoverto(self) -> imagoverto::Compression {
        match self {
            ImageCompression::Smaller => imagoverto::Compression::Smaller,
            ImageCompression::Balanced => imagoverto::Compression::Balanced,
            ImageCompression::Faster => imagoverto::Compression::Faster,
        }
    }
}

/// How far the image pass is: images encoded, of how many. Read from another
/// thread while the pass runs (the desktop's "image 3 of 12").
#[derive(Debug, Default)]
pub struct ImageProgress {
    pub done: AtomicUsize,
    pub total: AtomicUsize,
}

/// The image pass was stopped by its [`Cancel`] token; nothing was written.
#[derive(Debug)]
pub struct Stopped;

impl std::fmt::Display for Stopped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("stopped before it finished")
    }
}

impl std::error::Error for Stopped {}

/// Whether an encode error is imagoverto stopping on its token.
fn was_cancelled(e: &anyhow::Error) -> bool {
    matches!(
        e.downcast_ref::<imagoverto::Error>(),
        Some(imagoverto::Error::Cancelled)
    )
}

impl ImageFormat {
    /// File extension (no dot) for this format's output files.
    pub fn extension(self) -> &'static str {
        match self {
            ImageFormat::WebP => "webp",
            ImageFormat::Avif => "avif",
            ImageFormat::Jxl => "jxl",
            ImageFormat::Jpeg => "jpg",
            ImageFormat::Png => "png",
        }
    }

    /// OPF manifest media type for this format.
    pub fn media_type(self) -> &'static str {
        match self {
            ImageFormat::WebP => "image/webp",
            ImageFormat::Avif => "image/avif",
            ImageFormat::Jxl => "image/jxl",
            ImageFormat::Jpeg => "image/jpeg",
            ImageFormat::Png => "image/png",
        }
    }

    /// Short label for progress/log lines.
    pub fn label(self) -> &'static str {
        match self {
            ImageFormat::WebP => "WebP",
            ImageFormat::Avif => "AVIF",
            ImageFormat::Jxl => "JPEG XL",
            ImageFormat::Jpeg => "JPEG",
            ImageFormat::Png => "PNG",
        }
    }

    fn to_imagoverto(self) -> imagoverto::Format {
        match self {
            ImageFormat::WebP => imagoverto::Format::WebP,
            ImageFormat::Avif => imagoverto::Format::Avif,
            ImageFormat::Jxl => imagoverto::Format::Jxl,
            ImageFormat::Jpeg => imagoverto::Format::Jpeg,
            ImageFormat::Png => imagoverto::Format::Png,
        }
    }
}

/// How the output format is chosen for each image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatPolicy {
    /// The same format for every image (an explicit `--image-format`, or the
    /// EPUB 3.3 default of WebP).
    Fixed(ImageFormat),
    /// Content-adaptive (the EPUB 3.4 default): pick per image from its *source*
    /// format, a free content-type signal — publishers use JPEG for photographs
    /// and PNG for line-art/screenshots. **JPEG → AVIF, PNG → WebP** (see
    /// docs/design/epub-3.4-image-codec-choice.md).
    Auto,
    /// Thorough: encode every candidate format per image and keep the smallest
    /// (at matched quality, since the quality scale is one across formats).
    Best,
    /// Back to the formats every reading system shows: WebP, AVIF and JPEG XL
    /// images become `Jpeg` or `Png` (JPEG and PNG images stay as they are).
    /// Under `Jpeg`, a lossless or transparent image becomes PNG: JPEG would
    /// blur line-art and cannot hold transparency. Converted even when the
    /// result is larger, since the point is that the reader can show it.
    Classic(ImageFormat),
}

impl FormatPolicy {
    /// The output format for a source of the given media type. Only meaningful
    /// for `Fixed`/`Auto`; `Best` selects per image by encoding all candidates,
    /// so it never calls this (the `WebP` arm is an unreachable safe default).
    pub fn format_for(self, media_type: &str) -> ImageFormat {
        match self {
            FormatPolicy::Fixed(f) => f,
            FormatPolicy::Auto => match media_type {
                "image/jpeg" | "image/jpg" => ImageFormat::Avif,
                _ => ImageFormat::WebP,
            },
            FormatPolicy::Best => ImageFormat::WebP,
            FormatPolicy::Classic(f) => f,
        }
    }

    /// Whether an image of this media type is converted.
    fn converts(self, media_type: &str) -> bool {
        match self {
            FormatPolicy::Classic(_) => {
                matches!(media_type, "image/webp" | "image/avif" | "image/jxl")
            }
            _ => matches!(media_type, "image/jpeg" | "image/jpg" | "image/png"),
        }
    }

    /// Short label for the conversion progress header.
    pub fn label(self) -> &'static str {
        match self {
            FormatPolicy::Fixed(f) => f.label(),
            FormatPolicy::Auto => "AVIF for photos, WebP for line-art",
            FormatPolicy::Best => "smallest per image",
            FormatPolicy::Classic(ImageFormat::Png) => "PNG",
            FormatPolicy::Classic(_) => "JPEG, PNG for lossless or transparent images",
        }
    }

    /// The formats tried for one image.
    fn candidates(self, media_type: &str) -> Vec<ImageFormat> {
        match self {
            FormatPolicy::Fixed(f) => vec![f],
            FormatPolicy::Auto => vec![self.format_for(media_type)],
            FormatPolicy::Best => vec![ImageFormat::WebP, ImageFormat::Jxl, ImageFormat::Avif],
            // JPEG first, PNG when JPEG cannot hold the image (transparency);
            // `encode_one` drops JPEG for a lossless source.
            FormatPolicy::Classic(ImageFormat::Png) => vec![ImageFormat::Png],
            FormatPolicy::Classic(_) => vec![ImageFormat::Jpeg, ImageFormat::Png],
        }
    }
}

/// Per-image size statistics, used by the report.
#[derive(Debug, Clone)]
pub struct ImageMetric {
    pub name: String,
    pub original_size: u64,
    pub new_size: u64,
    pub percentage: f64,
    /// True when the original was kept because the re-encode came out no smaller.
    pub kept: bool,
    /// The output format the image was re-encoded to (`None` when kept as-is).
    pub format: Option<ImageFormat>,
}

/// Result of the optimization pass.
pub struct OptimizeResult {
    pub metrics: Vec<ImageMetric>,
    /// Keyed by the raw manifest `href` -> how the manifest item is rewritten.
    pub manifest_changes: HashMap<String, ImageChange>,
    /// (old_reference, new_reference) pairs for updating document/style files.
    pub ref_pairs: Vec<(String, String)>,
    /// Images encoded as WebP instead of AVIF because their AVIF would have
    /// ended past the deadline.
    pub avif_fallbacks: usize,
}

/// One image read and encoded, before the book is touched.
enum Encoded {
    /// The pass was stopped by the user's token.
    Stopped,
    Missing {
        decoded_href: String,
    },
    Unreadable {
        decoded_href: String,
        err: std::io::Error,
    },
    Done {
        decoded_href: String,
        img_path: std::path::PathBuf,
        orig_size: u64,
        /// The smallest candidate's format and bytes; `None` when none encoded.
        best: Option<(ImageFormat, Vec<u8>)>,
        last_err: Option<anyhow::Error>,
        /// Encoded as WebP instead of AVIF to keep the deadline.
        fell_back: bool,
    },
}

/// Read one manifest image and encode it to memory by `policy`. Only reads:
/// the book is changed by the caller, in manifest order.
fn encode_one(package_dir: &Path, item: &ManifestItem, pass: &ImagePass) -> Encoded {
    let ImagePass {
        quality,
        policy,
        deadline,
        compression,
        ..
    } = *pass;
    let user = pass.cancel.as_ref();
    if user.is_some_and(Cancel::is_cancelled) {
        return Encoded::Stopped;
    }
    // Hrefs are URL-encoded; decode to obtain the real on-disk path.
    let decoded_href = unquote(&item.href);
    let img_path = package_dir.join(&decoded_href);
    if !img_path.exists() {
        return Encoded::Missing { decoded_href };
    }
    let orig_bytes = match fs::read(&img_path) {
        Ok(b) => b,
        Err(err) => return Encoded::Unreadable { decoded_href, err },
    };
    // `Best` tries every candidate and keeps the smallest — valid because the
    // quality scale is one across formats, so smallest bytes = smallest at
    // matched quality.
    let mut candidates = policy.candidates(&item.media_type);
    let mut fell_back = false;
    // AVIF past the deadline becomes WebP: at once when the deadline has
    // passed, or when its token stops the encode there.
    let to_webp = |candidates: &mut Vec<ImageFormat>| {
        candidates.retain(|&f| f != ImageFormat::Avif);
        if !candidates.contains(&ImageFormat::WebP) {
            candidates.push(ImageFormat::WebP);
        }
    };
    if candidates.contains(&ImageFormat::Avif)
        && deadline.is_some_and(|d| std::time::Instant::now() >= d)
    {
        fell_back = true;
        to_webp(&mut candidates);
    }
    if let FormatPolicy::Classic(_) = policy {
        return encode_classic(
            decoded_href,
            img_path,
            &orig_bytes,
            quality,
            candidates,
            user,
        );
    }
    let mut best: Option<(ImageFormat, Vec<u8>)> = None;
    let mut last_err = None;
    let mut queue = candidates.clone();
    while !queue.is_empty() {
        let cand = queue.remove(0);
        // An AVIF encode under a deadline holds a token that stops there; the
        // others hold the user's (with both, the deadline governs AVIF and the
        // user's is seen before the next encode).
        let token = match (cand, deadline) {
            (ImageFormat::Avif, Some(d)) => Some(Cancel::after(
                d.saturating_duration_since(std::time::Instant::now()),
            )),
            _ => user.cloned(),
        };
        match reencode_with(&orig_bytes, quality, cand, compression, token) {
            Ok(bytes) if best.as_ref().is_none_or(|(_, b)| bytes.len() < b.len()) => {
                best = Some((cand, bytes));
            }
            Ok(_) => {}
            Err(_) if user.is_some_and(Cancel::is_cancelled) => return Encoded::Stopped,
            Err(e) if cand == ImageFormat::Avif && deadline.is_some() && was_cancelled(&e) => {
                fell_back = true;
                if !candidates.contains(&ImageFormat::WebP) && !queue.contains(&ImageFormat::WebP) {
                    queue.push(ImageFormat::WebP);
                }
            }
            Err(e) => last_err = Some(e),
        }
    }
    Encoded::Done {
        decoded_href,
        img_path,
        orig_size: orig_bytes.len() as u64,
        best,
        last_err,
        fell_back,
    }
}

/// [`FormatPolicy::Classic`]: the first of `candidates` that can hold the
/// image, whatever its size (JPEG, else PNG). A lossless source skips JPEG.
fn encode_classic(
    decoded_href: String,
    img_path: std::path::PathBuf,
    orig_bytes: &[u8],
    quality: u8,
    mut candidates: Vec<ImageFormat>,
    user: Option<&Cancel>,
) -> Encoded {
    let lossless = imagoverto::inspect(orig_bytes)
        .ok()
        .and_then(|i| i.lossless)
        .unwrap_or(false);
    if lossless && candidates.contains(&ImageFormat::Png) {
        candidates.retain(|&f| f != ImageFormat::Jpeg);
    }
    let mut best = None;
    let mut last_err = None;
    for cand in candidates {
        match reencode_with(
            orig_bytes,
            quality,
            cand,
            ImageCompression::Balanced,
            user.cloned(),
        ) {
            Ok(bytes) => {
                best = Some((cand, bytes));
                break;
            }
            Err(_) if user.is_some_and(Cancel::is_cancelled) => return Encoded::Stopped,
            Err(e) => last_err = Some(e),
        }
    }
    Encoded::Done {
        decoded_href,
        img_path,
        orig_size: orig_bytes.len() as u64,
        best,
        last_err,
        fell_back: false,
    }
}

/// `decoded_href` with the extension `ext`, or with `-2`, `-3` … before it
/// when that names another file already there (`a.webp` and `a.avif` both
/// becoming JPEG, or a book that has an `a.jpg` beside its `a.webp`): a
/// conversion never writes over another image.
fn free_href(package_dir: &Path, decoded_href: &str, img_path: &Path, ext: &str) -> String {
    let first = with_ext(decoded_href, ext);
    let taken = |href: &str| {
        let p = package_dir.join(href);
        p.exists() && p != img_path
    };
    if !taken(&first) {
        return first;
    }
    let stem = with_ext(decoded_href, "");
    let stem = stem.strip_suffix('.').unwrap_or(&stem);
    (2..)
        .map(|n| format!("{stem}-{n}.{ext}"))
        .find(|h| !taken(h))
        .expect("a free name")
}

/// All cores but two, at least one (family rule R1): the image pass's default.
pub fn default_image_workers() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get().saturating_sub(2).max(1))
        .unwrap_or(1)
}

/// How [`optimize_images`] encodes.
#[derive(Debug, Clone)]
pub struct ImagePass {
    /// 1–100, on imagoverto's (WebP-anchored) scale.
    pub quality: u8,
    pub policy: FormatPolicy,
    /// An AVIF encode still running at this moment is stopped and the image
    /// encoded as WebP instead; one that would start later is WebP at once.
    pub deadline: Option<std::time::Instant>,
    /// Images encoded at once, one per thread.
    pub workers: usize,
    /// Encoding time against file size, for every encode.
    pub compression: ImageCompression,
    /// Stops the pass ([`Stopped`]), from another thread.
    pub cancel: Option<Cancel>,
    /// Images done, of how many, as the pass goes.
    pub progress: Option<std::sync::Arc<ImageProgress>>,
}

/// Convert all eligible manifest images by `pass.policy` at `pass.quality`,
/// deleting originals and recording the manifest/reference changes.
///
/// With a `pass.deadline`, an AVIF encode still running then is stopped and
/// the image encoded as WebP instead. With a `pass.cancel` that is cancelled,
/// the pass ends with [`Stopped`] (the caller drops the half-done book).
/// Images are encoded on up to `pass.workers` threads, one image per thread.
pub fn optimize_images(
    package_dir: &Path,
    items: &[ManifestItem],
    cover_id: Option<&str>,
    pass: &ImagePass,
    progress: &dyn Fn(&str),
) -> Result<OptimizeResult> {
    let (policy, workers) = (pass.policy, pass.workers);
    let mut stopped = false;
    let mut result = OptimizeResult {
        metrics: Vec::new(),
        manifest_changes: HashMap::new(),
        ref_pairs: Vec::new(),
        avif_fallbacks: 0,
    };

    // Images to convert, in manifest order. Each is read and encoded on one
    // of `workers` threads; the results are applied here, in manifest order,
    // so the book and the progress lines come out as a sequential run's.
    let jobs: Vec<&ManifestItem> = items
        .iter()
        .filter(|i| policy.converts(&i.media_type))
        .collect();
    let mut apply = |item: &ManifestItem, enc: Encoded| {
        let (decoded_href, img_path, orig_size, best, last_err) = match enc {
            Encoded::Stopped => {
                stopped = true;
                return;
            }
            Encoded::Missing { decoded_href } => {
                progress(&format!(
                    "  [!] Warning: Image file not found: {}",
                    basename(&decoded_href)
                ));
                return;
            }
            Encoded::Unreadable { decoded_href, err } => {
                progress(&format!(
                    "  [!] Failed to read image {}: {err}",
                    basename(&decoded_href)
                ));
                return;
            }
            Encoded::Done {
                decoded_href,
                img_path,
                orig_size,
                best,
                last_err,
                fell_back,
            } => {
                result.avif_fallbacks += usize::from(fell_back);
                (decoded_href, img_path, orig_size, best, last_err)
            }
        };
        let old_name = basename(&decoded_href).to_string();
        let (format, encoded) = match best {
            Some(x) => x,
            None => {
                let why = last_err.map(|e| format!(": {e}")).unwrap_or_default();
                progress(&format!("  [!] Failed to convert image {old_name}{why}"));
                return;
            }
        };
        let new_size = encoded.len() as u64;

        // Keep whichever is smaller. If the re-encode isn't actually smaller,
        // leave the original untouched — no rewrite, no manifest/reference change —
        // so the output can never grow.
        if new_size >= orig_size && !matches!(policy, FormatPolicy::Classic(_)) {
            progress(&format!(
                "  [=] Kept original ({} not smaller): {} ({:.1}KB <= {:.1}KB)",
                format.label(),
                old_name,
                orig_size as f64 / 1024.0,
                new_size as f64 / 1024.0
            ));
            result.metrics.push(ImageMetric {
                name: old_name,
                original_size: orig_size,
                new_size: orig_size,
                percentage: 0.0,
                kept: true,
                format: None,
            });
            return;
        }

        // The output extension/path follow the chosen format (known only now for
        // the `Best` policy, which selects per image).
        let new_href = free_href(package_dir, &decoded_href, &img_path, format.extension());
        let new_img_path = package_dir.join(&new_href);
        if let Err(e) = fs::write(&new_img_path, &encoded) {
            progress(&format!(
                "  [!] Failed to write {}: {e}",
                basename(&new_href)
            ));
            return;
        }
        let _ = fs::remove_file(&img_path);

        let pct = (orig_size as i64 - new_size as i64) as f64 / orig_size as f64 * 100.0;
        let new_name = basename(&new_href).to_string();

        result.metrics.push(ImageMetric {
            name: old_name.clone(),
            original_size: orig_size,
            new_size,
            percentage: pct,
            kept: false,
            format: Some(format),
        });

        progress(&format!(
            "  [+] Converted: {} -> {} ({:.1}KB -> {:.1}KB, {:.1}% saved)",
            old_name,
            new_name,
            orig_size as f64 / 1024.0,
            new_size as f64 / 1024.0,
            pct
        ));

        // Determine whether this is the cover image.
        let id_lower = item.id.to_lowercase();
        let href_lower = item.href.to_lowercase();
        let is_cover = cover_id.map(|c| c == item.id).unwrap_or(false)
            || id_lower.contains("cover")
            || href_lower.contains("cover");

        result.manifest_changes.insert(
            item.href.clone(),
            ImageChange {
                new_href_encoded: quote(&new_href),
                media_type: format.media_type().to_string(),
                is_cover,
            },
        );

        // Both the raw and decoded hrefs should be remapped to the new href.
        push_unique(&mut result.ref_pairs, item.href.clone(), new_href.clone());
        push_unique(
            &mut result.ref_pairs,
            decoded_href.clone(),
            new_href.clone(),
        );
    };

    if let Some(p) = &pass.progress {
        p.total.store(jobs.len(), Ordering::Relaxed);
        p.done.store(0, Ordering::Relaxed);
    }
    let workers = workers.clamp(1, jobs.len().max(1));
    let next = AtomicUsize::new(0);
    let (tx, rx) = mpsc::channel::<(usize, Encoded)>();
    std::thread::scope(|s| {
        for _ in 0..workers {
            let (tx, next, jobs) = (tx.clone(), &next, &jobs);
            s.spawn(move || {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = jobs.get(i) else { break };
                    let enc = encode_one(package_dir, item, pass);
                    if let Some(p) = &pass.progress {
                        p.done.fetch_add(1, Ordering::Relaxed);
                    }
                    if tx.send((i, enc)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(tx);
        // Apply in manifest order as results arrive (they finish out of order).
        let mut waiting: HashMap<usize, Encoded> = HashMap::new();
        let mut due = 0;
        for (i, enc) in rx {
            waiting.insert(i, enc);
            while let Some(enc) = waiting.remove(&due) {
                apply(jobs[due], enc);
                due += 1;
            }
        }
    });

    if stopped {
        return Err(Stopped.into());
    }
    if result.avif_fallbacks > 0 {
        progress(&format!(
            "  [!] Time limit: {} image(s) encoded as WebP instead of AVIF",
            result.avif_fallbacks
        ));
    }
    Ok(result)
}

/// The libjpeg quality (1–100) a JPEG was saved at, read by imagoverto from
/// its quantization table (exact for libjpeg-scaled tables); `None` for
/// anything that is not a readable JPEG.
pub(crate) fn source_jpeg_quality(data: &[u8]) -> Option<u8> {
    imagoverto::inspect(data).ok()?.jpeg_quality
}

/// The libjpeg quality imagoverto writes for a JPEG target at `quality` on its
/// own (WebP) scale: imagoverto's own mapping (public since 0.2.1).
fn imagoverto_jpeg_quality(quality: u8) -> u8 {
    imagoverto::jpeg_quality_for(quality)
}

/// The highest imagoverto quality whose JPEG output is not above `source` on
/// the libjpeg scale; `None` when even its lowest (libjpeg 67) is above it.
fn jpeg_cap(source: u8) -> Option<u8> {
    (1..=100u8)
        .rev()
        .find(|&q| imagoverto_jpeg_quality(q) <= source)
}

/// The quality `original` is re-encoded at for `format`: `quality`, capped for
/// a JPEG source at the source's own (re-encoding above it only inflates).
/// `Ok(None)` is a lossless target (PNG). An error when the cap cannot hold:
/// a JPEG target for a source JPEG saved below anything imagoverto writes.
fn target_quality(original: &[u8], quality: u8, format: ImageFormat) -> Result<Option<u8>> {
    let source = source_jpeg_quality(original);
    Ok(match (format, source) {
        (ImageFormat::Png, _) => None,
        (ImageFormat::Jpeg, Some(src)) => match jpeg_cap(src) {
            Some(cap) => Some(quality.min(cap)),
            None => anyhow::bail!(
                "the source JPEG (quality {src}) is below the lowest JPEG quality written; kept"
            ),
        },
        (_, Some(src)) => Some(quality.min(src)),
        (_, None) => Some(quality),
    })
}

/// Re-encode one in-memory raster image to `format` by the optimizer's own
/// rules (the JPEG quality cap; gray, alpha and limits are imagoverto's),
/// without the keep-if-not-smaller decision: the bytes [`optimize_images`]
/// would weigh against the original. The building block of size estimates.
pub fn reencode(original: &[u8], quality: u8, format: ImageFormat) -> Result<Vec<u8>> {
    reencode_with(original, quality, format, ImageCompression::Balanced, None)
}

/// [`reencode`] at a compression level, stoppable by a token (an error
/// imagoverto reports as `Cancelled` when it stops).
pub fn reencode_with(
    original: &[u8],
    quality: u8,
    format: ImageFormat,
    compression: ImageCompression,
    cancel: Option<Cancel>,
) -> Result<Vec<u8>> {
    let mut options = imagoverto::Options::new(format.to_imagoverto())
        .with_compression(compression.to_imagoverto());
    if let Some(q) = target_quality(original, quality, format)? {
        options = options.with_quality(q);
    }
    if let Some(c) = cancel {
        options = options.with_cancel(c);
    }
    Ok(imagoverto::convert(original, &options)?.bytes)
}

/// One raster image of a book, as an estimate reads it.
pub struct EstimateInput<'a> {
    pub media_type: &'a str,
    pub bytes: &'a [u8],
}

/// What re-encoding a book's images to one format would come to.
///
/// Both totals cover every image: the measured ones by their real encode, the
/// rest by the measured images' ratio. When `images_measured == images`, the
/// totals are exact, not an estimate.
#[derive(Debug, Clone, PartialEq)]
pub struct FormatEstimate {
    pub format: ImageFormat,
    /// The images as they are now.
    pub original_bytes: u64,
    /// Each image re-encoded, or kept where the re-encode is not smaller (the
    /// optimizer's default rule).
    pub smallest_bytes: u64,
    /// Every image re-encoded, whatever the size (a format chosen for a device).
    pub converted_bytes: u64,
    pub images: usize,
    pub images_measured: usize,
    /// Images that could not be decoded or encoded; they stay as they are and
    /// are counted at their original size.
    pub images_failed: usize,
}

impl FormatEstimate {
    pub fn is_exact(&self) -> bool {
        self.images_measured + self.images_failed == self.images
    }
}

/// Estimate the bytes of `images` re-encoded to `format` within `budget` of
/// encode time.
///
/// Measured on 77 shelf books (2026-10-29), a time budget beats a fixed sample
/// size: most books then fit whole and the answer is exact. When a book does
/// not fit, its largest images are encoded first for half the budget (they
/// carry most of the bytes), then an evenly spaced sample of the rest; the
/// unmeasured images are scaled by the sample's ratio. Typical error under
/// 1% for WebP (5 s) and JPEG XL (10 s), with rare books off by up to about
/// 18%. One image is always measured, even past the budget.
pub fn estimate_format(
    images: &[EstimateInput<'_>],
    format: ImageFormat,
    quality: u8,
    budget: std::time::Duration,
) -> FormatEstimate {
    let start = std::time::Instant::now();
    let mut order: Vec<usize> = (0..images.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(images[i].bytes.len()));

    let mut est = FormatEstimate {
        format,
        original_bytes: images.iter().map(|i| i.bytes.len() as u64).sum(),
        smallest_bytes: 0,
        converted_bytes: 0,
        images: images.len(),
        images_measured: 0,
        images_failed: 0,
    };
    let mut measured = vec![false; images.len()];
    let encode = |i: usize, est: &mut FormatEstimate, measured: &mut [bool]| {
        let img = &images[i];
        let orig = img.bytes.len() as u64;
        // imagoverto turns a codec panic into an error, except on wasm.
        match reencode(img.bytes, quality, format) {
            Ok(b) => {
                est.smallest_bytes += (b.len() as u64).min(orig);
                est.converted_bytes += b.len() as u64;
                est.images_measured += 1;
            }
            Err(_) => {
                est.smallest_bytes += orig;
                est.converted_bytes += orig;
                est.images_failed += 1;
            }
        }
        measured[i] = true;
    };

    // Largest first, for half the budget.
    let mut k = 0;
    while k < order.len() && (k == 0 || start.elapsed() < budget / 2) {
        encode(order[k], &mut est, &mut measured);
        k += 1;
    }
    // Then an evenly spaced sample of the rest, smallest stride first, so the
    // sample spreads over the whole size range before it thickens.
    let rest = &order[k..];
    let mut stride = rest.len().next_power_of_two();
    'sample: while stride >= 1 {
        for &i in rest.iter().step_by(stride) {
            if start.elapsed() >= budget {
                break 'sample;
            }
            if !measured[i] {
                encode(i, &mut est, &mut measured);
            }
        }
        stride /= 2;
    }

    // Scale the unmeasured images by the measured ones' ratio.
    let (mut m_orig, mut rest_orig) = (0u64, 0u64);
    for (i, img) in images.iter().enumerate() {
        if measured[i] {
            m_orig += img.bytes.len() as u64;
        } else {
            rest_orig += img.bytes.len() as u64;
        }
    }
    if rest_orig > 0 && m_orig > 0 {
        let scale = |v: u64| v + (rest_orig as f64 * v as f64 / m_orig as f64).round() as u64;
        est.smallest_bytes = scale(est.smallest_bytes);
        est.converted_bytes = scale(est.converted_bytes);
    }
    est
}

/// Re-encode a standalone raster image (e.g. an import cover) to WebP at
/// `quality`, returning the WebP bytes **only if they're smaller** than the
/// original (the same size-safe rule the EPUB optimizer uses). `None` means
/// "keep the original" — the conversion failed, or wasn't smaller.
///
/// Unlike [`optimize_images`], this works on in-memory bytes with no manifest,
/// so the Markdown importer can shrink a cover before embedding it.
#[cfg(feature = "markdown")]
pub fn optimize_to_webp(original: &[u8], quality: u8) -> Option<Vec<u8>> {
    let webp = reencode(original, quality, ImageFormat::WebP).ok()?;
    (webp.len() < original.len()).then_some(webp)
}

fn push_unique(pairs: &mut Vec<(String, String)>, old: String, new: String) {
    if !pairs.iter().any(|(o, _)| *o == old) {
        pairs.push((old, new));
    }
}

/// Bounds on a single image decode, to defend against decode-bombs (e.g. a tiny
/// PNG declaring 100k×100k), for the decodes still done here (covers, imported
/// images): imagoverto's own limits.
pub(crate) const MAX_IMAGE_DIM: u32 = imagoverto::MAX_DIMENSION;
pub(crate) const MAX_IMAGE_ALLOC: u64 = imagoverto::MAX_DECODED_BYTES;

/// Decode an in-memory JPEG or PNG, enforcing the decode-bomb limits. Used for
/// covers and imported images, which epublift resizes itself.
pub(crate) fn decode_image(bytes: &[u8]) -> Result<DynamicImage> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_DIM);
    limits.max_image_height = Some(MAX_IMAGE_DIM);
    limits.max_alloc = Some(MAX_IMAGE_ALLOC);
    reader.limits(limits);
    Ok(reader.decode()?)
}

/// Scan XHTML/HTML/CSS/SVG/NCX files and update references to converted images.
pub fn update_document_references(
    root: &Path,
    ref_pairs: &[(String, String)],
    progress: &dyn Fn(&str),
) {
    if ref_pairs.is_empty() {
        return;
    }
    // Each image by its href, its percent-encoded href and its bare name.
    let mut owned: Vec<(String, String)> = Vec::new();
    for (old_href, new_href) in ref_pairs {
        owned.push((old_href.clone(), new_href.clone()));
        owned.push((quote(old_href), quote(new_href)));
        owned.push((
            basename(old_href).to_string(),
            basename(new_href).to_string(),
        ));
    }
    let pairs: Vec<(&str, &str)> = owned
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();

    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let is_doc = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| {
                matches!(
                    e.to_ascii_lowercase().as_str(),
                    "xhtml" | "html" | "htm" | "css" | "svg" | "ncx"
                )
            })
            .unwrap_or(false);
        if !is_doc {
            continue;
        }

        let raw = match fs::read(path) {
            Ok(b) => b,
            Err(e) => {
                progress(&format!(
                    "  [!] Warning: Failed to update references in {}: {}",
                    path.file_name().unwrap_or_default().to_string_lossy(),
                    e
                ));
                continue;
            }
        };
        let mut content = match String::from_utf8(raw) {
            Ok(text) => text,
            Err(e) => {
                // Not UTF-8: change it only byte for byte, never by decoding.
                let raw = e.into_bytes();
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                match crate::util::replace_ascii_in_bytes(&raw, &pairs) {
                    Some(out) if out != raw => {
                        if let Err(e) = fs::write(path, out) {
                            progress(&format!(
                                "  [!] Warning: Failed to update references in {name}: {e}"
                            ));
                        }
                    }
                    Some(_) => {}
                    None => progress(&format!(
                        "  [!] Warning: references in {name} not updated: the file is not UTF-8"
                    )),
                }
                continue;
            }
        };
        let replaced = crate::util::replace_refs(content.as_bytes(), &pairs);
        let updated = replaced != content.as_bytes();
        // UTF-8 in, UTF-8 replacements at character boundaries: UTF-8 out.
        content = String::from_utf8(replaced).expect("UTF-8 stays UTF-8");

        if updated && let Err(e) = fs::write(path, content) {
            progress(&format!(
                "  [!] Warning: Failed to update references in {}: {}",
                path.file_name().unwrap_or_default().to_string_lossy(),
                e
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};

    /// A detailed (gradient) JPEG encoded at a known IJG quality factor.
    fn jpeg_at(quality: u8) -> Vec<u8> {
        let img = RgbImage::from_fn(64, 64, |x, y| Rgb([(x * 4) as u8, (y * 4) as u8, 128]));
        let mut buf = Cursor::new(Vec::new());
        let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, quality);
        DynamicImage::ImageRgb8(img)
            .write_with_encoder(enc)
            .unwrap();
        buf.into_inner()
    }

    fn png(img: &DynamicImage) -> Vec<u8> {
        let mut buf = Cursor::new(Vec::new());
        img.write_to(&mut buf, image::ImageFormat::Png).unwrap();
        buf.into_inner()
    }

    /// Decode any of the five formats back to pixels, through imagoverto's
    /// lossless PNG output (the `image` crate here reads only JPEG and PNG).
    fn pixels(bytes: &[u8]) -> DynamicImage {
        let back = imagoverto::convert(bytes, &imagoverto::Options::new(imagoverto::Format::Png))
            .unwrap()
            .bytes;
        image::load_from_memory(&back).unwrap()
    }

    fn gradient() -> DynamicImage {
        DynamicImage::ImageRgb8(RgbImage::from_fn(48, 32, |x, y| {
            Rgb([(x * 5) as u8, (y * 7) as u8, 90])
        }))
    }

    fn with_alpha(opaque: bool) -> DynamicImage {
        DynamicImage::ImageRgba8(image::RgbaImage::from_fn(16, 16, |x, _| {
            image::Rgba([200, 100, 50, if opaque || x < 8 { 255 } else { 0 }])
        }))
    }

    #[test]
    fn reads_the_source_jpeg_quality_exactly() {
        // The cap's input: the `image` crate scales the Annex K table the
        // libjpeg way, so the reading is exact at every quality.
        for q in 1u8..=100 {
            assert_eq!(source_jpeg_quality(&jpeg_at(q)), Some(q), "quality {q}");
        }
        assert_eq!(source_jpeg_quality(b"this is not a jpeg at all"), None);
        assert_eq!(source_jpeg_quality(&png(&gradient())), None);
    }

    #[test]
    fn a_jpeg_target_is_capped_on_the_libjpeg_scale() {
        // imagoverto's worked examples (note of 2026-11-27).
        for (source, cap) in [(75, 68), (80, 78), (85, 87), (90, 94), (91, 100), (99, 100)] {
            assert_eq!(jpeg_cap(source), Some(cap), "source {source}");
        }
        assert_eq!(jpeg_cap(67), Some(46));
        assert_eq!(jpeg_cap(66), None);
        // What is written never exceeds the source.
        for source in 67..=100u8 {
            let cap = jpeg_cap(source).unwrap();
            let written =
                source_jpeg_quality(&reencode(&jpeg_at(source), 100, ImageFormat::Jpeg).unwrap());
            assert!(written.unwrap() <= source, "source {source}, cap {cap}");
        }
    }

    #[test]
    fn a_jpeg_saved_below_any_jpeg_output_is_not_turned_into_one() {
        assert!(reencode(&jpeg_at(50), 80, ImageFormat::Jpeg).is_err());
        // Other targets cap on their own scale and still convert.
        assert!(reencode(&jpeg_at(50), 80, ImageFormat::WebP).is_ok());
    }

    #[test]
    fn a_webp_target_is_capped_at_the_source_quality() {
        assert_eq!(
            target_quality(&jpeg_at(43), 80, ImageFormat::WebP).unwrap(),
            Some(43)
        );
        assert_eq!(
            target_quality(&jpeg_at(95), 80, ImageFormat::WebP).unwrap(),
            Some(80)
        );
        assert_eq!(
            target_quality(&png(&gradient()), 80, ImageFormat::WebP).unwrap(),
            Some(80)
        );
        assert_eq!(
            target_quality(&jpeg_at(95), 80, ImageFormat::Png).unwrap(),
            None
        );
    }

    #[test]
    fn webp_keeps_a_gray_image_tones() {
        // A 0-255 ramp: zenwebp's L8 input clipped 16 to 0 and 235 to 253.
        let ramp = DynamicImage::ImageLuma8(image::GrayImage::from_fn(256, 16, |x, _| {
            image::Luma([x as u8])
        }));
        for q in [80u8, 95] {
            let back = pixels(&reencode(&png(&ramp), q, ImageFormat::WebP).unwrap()).to_luma8();
            for x in [16u32, 64, 128, 192, 235] {
                let v = back.get_pixel(x, 8)[0] as i32;
                assert!((v - x as i32).abs() <= 3, "q{q}: {x} came back as {v}");
            }
        }
    }

    #[test]
    fn transparency_survives_webp_and_refuses_jpeg() {
        let src = png(&with_alpha(false));
        assert!(
            pixels(&reencode(&src, 90, ImageFormat::WebP).unwrap())
                .color()
                .has_alpha()
        );
        assert!(reencode(&src, 80, ImageFormat::Jpeg).is_err());
        // An alpha channel that is all opaque carries nothing: JPEG is fine.
        assert!(reencode(&png(&with_alpha(true)), 80, ImageFormat::Jpeg).is_ok());
    }

    #[test]
    fn reencode_turns_a_webp_into_jpeg_and_png() {
        let webp = reencode(&png(&gradient()), 85, ImageFormat::WebP).unwrap();
        let jpeg = reencode(&webp, 85, ImageFormat::Jpeg).unwrap();
        assert_eq!(
            imagoverto::Format::sniff(&jpeg),
            Some(imagoverto::Format::Jpeg)
        );
        let png_back = reencode(&webp, 85, ImageFormat::Png).unwrap();
        assert_eq!(
            imagoverto::Format::sniff(&png_back),
            Some(imagoverto::Format::Png)
        );
    }

    #[test]
    fn jpeg_xl_comes_back_at_its_size() {
        let jxl = reencode(&jpeg_at(90), 85, ImageFormat::Jxl).unwrap();
        assert_eq!(
            imagoverto::Format::sniff(&jxl),
            Some(imagoverto::Format::Jxl)
        );
        let img = pixels(&jxl);
        assert_eq!((img.width(), img.height()), (64, 64));
    }

    #[test]
    fn avif_comes_back_at_its_size() {
        let avif = reencode(&jpeg_at(90), 85, ImageFormat::Avif).unwrap();
        assert_eq!(
            imagoverto::Format::sniff(&avif),
            Some(imagoverto::Format::Avif)
        );
        let info = imagoverto::inspect(&avif).unwrap();
        assert_eq!((info.width, info.height), (64, 64));
    }

    #[test]
    fn photos_go_to_avif_and_best_tries_it() {
        assert_eq!(
            FormatPolicy::Auto.format_for("image/jpeg"),
            ImageFormat::Avif
        );
        assert_eq!(
            FormatPolicy::Auto.format_for("image/png"),
            ImageFormat::WebP
        );
        assert!(
            FormatPolicy::Best
                .candidates("image/jpeg")
                .contains(&ImageFormat::Avif)
        );
    }

    #[test]
    fn avif_past_the_deadline_becomes_webp() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.jpg"), jpeg_at(95)).unwrap();
        let items = [ManifestItem {
            id: "a".into(),
            href: "a.jpg".into(),
            media_type: "image/jpeg".into(),
        }];
        let lines = std::cell::RefCell::new(Vec::new());
        let past = std::time::Instant::now();
        let out = optimize_images(
            dir.path(),
            &items,
            None,
            &ImagePass {
                quality: 80,
                policy: FormatPolicy::Fixed(ImageFormat::Avif),
                deadline: Some(past),
                workers: 2,
                compression: ImageCompression::Balanced,
                cancel: None,
                progress: None,
            },
            &|l| lines.borrow_mut().push(l.to_string()),
        )
        .unwrap();
        assert_eq!(out.metrics[0].format, Some(ImageFormat::WebP));
        assert_eq!(out.avif_fallbacks, 1);
        assert!(lines.borrow().iter().any(|l| l.contains("instead of AVIF")));
        // Without a deadline the same image is AVIF.
        fs::write(dir.path().join("a.jpg"), jpeg_at(95)).unwrap();
        let out = optimize_images(
            dir.path(),
            &items,
            None,
            &ImagePass {
                quality: 80,
                policy: FormatPolicy::Fixed(ImageFormat::Avif),
                deadline: None,
                workers: 2,
                compression: ImageCompression::Balanced,
                cancel: None,
                progress: None,
            },
            &|_| {},
        )
        .unwrap();
        assert_eq!(out.metrics[0].format, Some(ImageFormat::Avif));
    }

    #[test]
    fn an_avif_encode_running_at_the_deadline_becomes_webp() {
        // The deadline falls while the AVIF encode runs (`smaller`, a large
        // photo-like image): its token stops it and the image is WebP.
        let dir = tempfile::tempdir().unwrap();
        let img = RgbImage::from_fn(1000, 1000, |x, y| {
            Rgb([
                (x * 7 % 251) as u8,
                (y * 13 % 241) as u8,
                ((x ^ y) % 239) as u8,
            ])
        });
        let mut jpeg = Vec::new();
        img.write_to(&mut Cursor::new(&mut jpeg), image::ImageFormat::Jpeg)
            .unwrap();
        fs::write(dir.path().join("a.jpg"), &jpeg).unwrap();
        let items = vec![ManifestItem {
            id: "a".into(),
            href: "a.jpg".into(),
            media_type: "image/jpeg".into(),
        }];
        let started = std::time::Instant::now();
        let out = optimize_images(
            dir.path(),
            &items,
            None,
            &ImagePass {
                quality: 80,
                policy: FormatPolicy::Fixed(ImageFormat::Avif),
                deadline: Some(started + std::time::Duration::from_millis(100)),
                workers: 1,
                compression: ImageCompression::Smaller,
                cancel: None,
                progress: None,
            },
            &|_| {},
        )
        .unwrap();
        assert_eq!(out.avif_fallbacks, 1);
        assert_eq!(out.metrics[0].format, Some(ImageFormat::WebP));
    }

    #[test]
    fn a_cancelled_pass_stops_and_says_so() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.jpg"), jpeg_at(95)).unwrap();
        let items = vec![ManifestItem {
            id: "a".into(),
            href: "a.jpg".into(),
            media_type: "image/jpeg".into(),
        }];
        let cancel = Cancel::new();
        cancel.cancel();
        let progress = std::sync::Arc::new(ImageProgress::default());
        let err = optimize_images(
            dir.path(),
            &items,
            None,
            &ImagePass {
                quality: 80,
                policy: FormatPolicy::Fixed(ImageFormat::WebP),
                deadline: None,
                workers: 1,
                compression: ImageCompression::Balanced,
                cancel: Some(cancel),
                progress: Some(progress.clone()),
            },
            &|_| {},
        )
        .err()
        .expect("stopped");
        assert!(err.downcast_ref::<Stopped>().is_some(), "{err}");
        assert_eq!(progress.total.load(Ordering::Relaxed), 1);
        // The original is untouched.
        assert_eq!(fs::read(dir.path().join("a.jpg")).unwrap(), jpeg_at(95));
    }

    #[test]
    fn smaller_compression_is_handed_to_imagoverto() {
        let src = jpeg_at(95);
        let balanced = reencode(&src, 80, ImageFormat::Avif).unwrap();
        let smaller =
            reencode_with(&src, 80, ImageFormat::Avif, ImageCompression::Smaller, None).unwrap();
        assert_ne!(balanced, smaller);
    }

    #[test]
    fn parallel_images_come_out_as_sequential_ones() {
        let raw = estimate_inputs();
        let items: Vec<ManifestItem> = (0..raw.len())
            .map(|k| ManifestItem {
                id: format!("i{k}"),
                href: format!("img%20{k}.jpg"),
                media_type: "image/jpeg".into(),
            })
            .collect();
        let run = |workers: usize| {
            let dir = tempfile::tempdir().unwrap();
            for (k, b) in raw.iter().enumerate() {
                fs::write(dir.path().join(format!("img {k}.jpg")), b).unwrap();
            }
            let lines = std::cell::RefCell::new(Vec::new());
            let out = optimize_images(
                dir.path(),
                &items,
                None,
                &ImagePass {
                    quality: 80,
                    policy: FormatPolicy::Best,
                    deadline: None,
                    workers,
                    compression: ImageCompression::Balanced,
                    cancel: None,
                    progress: None,
                },
                &|l| lines.borrow_mut().push(l.to_string()),
            )
            .unwrap();
            let mut files: Vec<(String, Vec<u8>)> = fs::read_dir(dir.path())
                .unwrap()
                .map(|e| {
                    let e = e.unwrap();
                    (
                        e.file_name().to_string_lossy().into(),
                        fs::read(e.path()).unwrap(),
                    )
                })
                .collect();
            files.sort();
            let metrics: Vec<_> = out
                .metrics
                .iter()
                .map(|m| (m.name.clone(), m.new_size, m.format))
                .collect();
            (metrics, out.ref_pairs, lines.into_inner(), files)
        };
        assert_eq!(run(1), run(4));
    }

    /// Runs `policy` over `files` (name, bytes, media type) in a fresh
    /// folder; the result, and the folder's files afterwards.
    fn run_policy(
        files: &[(&str, Vec<u8>, &str)],
        policy: FormatPolicy,
    ) -> (OptimizeResult, Vec<String>) {
        let dir = tempfile::tempdir().unwrap();
        let items: Vec<ManifestItem> = files
            .iter()
            .enumerate()
            .map(|(k, (name, bytes, mt))| {
                fs::write(dir.path().join(name), bytes).unwrap();
                ManifestItem {
                    id: format!("i{k}"),
                    href: name.to_string(),
                    media_type: mt.to_string(),
                }
            })
            .collect();
        let out = optimize_images(
            dir.path(),
            &items,
            None,
            &ImagePass {
                quality: 80,
                policy,
                deadline: None,
                workers: 2,
                compression: ImageCompression::Balanced,
                cancel: None,
                progress: None,
            },
            &|_| {},
        )
        .unwrap();
        let mut names: Vec<String> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        (out, names)
    }

    fn transparent_png() -> Vec<u8> {
        png(&DynamicImage::ImageRgba8(image::RgbaImage::from_fn(
            32,
            32,
            |x, y| {
                image::Rgba([
                    (x * 8) as u8,
                    (y * 8) as u8,
                    90,
                    if x < 16 { 0 } else { 255 },
                ])
            },
        )))
    }

    #[test]
    fn classic_turns_new_formats_back_and_leaves_old_ones() {
        let lossy_webp = reencode(&jpeg_at(90), 80, ImageFormat::WebP).unwrap();
        let clear_webp = reencode(&transparent_png(), 80, ImageFormat::WebP).unwrap();
        let lossless_webp = imagoverto::convert(
            &png(&DynamicImage::ImageRgb8(RgbImage::from_fn(
                32,
                32,
                |x, _| Rgb([(x * 8) as u8, 0, 0]),
            ))),
            &imagoverto::Options::new(imagoverto::Format::WebP),
        )
        .unwrap()
        .bytes;
        let avif = reencode(&jpeg_at(90), 80, ImageFormat::Avif).unwrap();
        let files = [
            ("photo.webp", lossy_webp.clone(), "image/webp"),
            ("clear.webp", clear_webp, "image/webp"),
            ("line.webp", lossless_webp, "image/webp"),
            ("pic.avif", avif, "image/avif"),
            ("old.jpg", jpeg_at(90), "image/jpeg"),
        ];
        let (out, names) = run_policy(&files, FormatPolicy::Classic(ImageFormat::Jpeg));
        assert_eq!(
            names,
            ["clear.png", "line.png", "old.jpg", "photo.jpg", "pic.jpg"]
        );
        // Every new-format image converted, even where the result is larger.
        assert_eq!(out.metrics.len(), 4);
        assert!(out.metrics.iter().all(|m| !m.kept));
        assert_eq!(out.manifest_changes["clear.webp"].media_type, "image/png");
        // `png`: all of them PNG.
        let (_, names) = run_policy(&files, FormatPolicy::Classic(ImageFormat::Png));
        assert_eq!(
            names,
            ["clear.png", "line.png", "old.jpg", "photo.png", "pic.png"]
        );
    }

    #[test]
    fn a_conversion_never_writes_over_another_image() {
        let webp = reencode(&jpeg_at(90), 80, ImageFormat::WebP).unwrap();
        let avif = reencode(&jpeg_at(90), 80, ImageFormat::Avif).unwrap();
        let files = [
            ("a.webp", webp, "image/webp"),
            ("a.avif", avif, "image/avif"),
            ("a.jpg", jpeg_at(50), "image/jpeg"),
        ];
        let (out, names) = run_policy(&files, FormatPolicy::Classic(ImageFormat::Jpeg));
        assert_eq!(names, ["a-2.jpg", "a-3.jpg", "a.jpg"]);
        assert_eq!(out.manifest_changes["a.webp"].new_href_encoded, "a-2.jpg");
        assert_eq!(out.manifest_changes["a.avif"].new_href_encoded, "a-3.jpg");
    }

    #[test]
    fn a_jpeg_and_a_png_of_one_name_both_survive_webp() {
        // 17 shelf books have such pairs; before, the second WebP wrote over
        // the first and two manifest items named one file (OPF-074).
        let pic = png(&DynamicImage::ImageRgb8(RgbImage::from_fn(
            64,
            64,
            |x, y| Rgb([(x * 3) as u8, (y * 2) as u8, 200]),
        )));
        let files = [
            ("a.jpeg", jpeg_at(95), "image/jpeg"),
            ("a.png", pic, "image/png"),
        ];
        let (out, names) = run_policy(&files, FormatPolicy::Fixed(ImageFormat::WebP));
        assert_eq!(names, ["a-2.webp", "a.webp"]);
        assert_ne!(
            out.manifest_changes["a.jpeg"].new_href_encoded,
            out.manifest_changes["a.png"].new_href_encoded
        );
    }

    fn estimate_inputs() -> Vec<Vec<u8>> {
        // Different sizes and content, so the largest-first order matters.
        (1..=6u32)
            .map(|k| {
                let img = DynamicImage::ImageRgb8(RgbImage::from_fn(16 * k, 12 * k, |x, y| {
                    Rgb([(x * 9 + k) as u8, (y * 5) as u8, (x ^ y) as u8])
                }));
                let mut buf = Cursor::new(Vec::new());
                let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 90);
                img.write_with_encoder(enc).unwrap();
                buf.into_inner()
            })
            .collect()
    }

    fn as_inputs(raw: &[Vec<u8>]) -> Vec<EstimateInput<'_>> {
        raw.iter()
            .map(|b| EstimateInput {
                media_type: "image/jpeg",
                bytes: b,
            })
            .collect()
    }

    #[test]
    fn an_estimate_with_time_to_spare_is_exact() {
        let raw = estimate_inputs();
        let est = estimate_format(
            &as_inputs(&raw),
            ImageFormat::WebP,
            80,
            std::time::Duration::from_secs(60),
        );
        assert!(est.is_exact());
        assert_eq!(est.images_measured, 6);
        let sizes: Vec<(u64, u64)> = raw
            .iter()
            .map(|b| {
                let n = reencode(b, 80, ImageFormat::WebP).unwrap().len() as u64;
                (n, n.min(b.len() as u64))
            })
            .collect();
        assert_eq!(est.converted_bytes, sizes.iter().map(|s| s.0).sum::<u64>());
        assert_eq!(est.smallest_bytes, sizes.iter().map(|s| s.1).sum::<u64>());
        assert_eq!(
            est.original_bytes,
            raw.iter().map(|b| b.len() as u64).sum::<u64>()
        );
    }

    #[test]
    fn an_estimate_without_time_measures_the_largest_image_and_scales() {
        let raw = estimate_inputs();
        let est = estimate_format(
            &as_inputs(&raw),
            ImageFormat::WebP,
            80,
            std::time::Duration::ZERO,
        );
        assert_eq!(est.images_measured, 1);
        assert!(!est.is_exact());
        let largest = raw.iter().max_by_key(|b| b.len()).unwrap();
        let one = reencode(largest, 80, ImageFormat::WebP).unwrap().len() as f64;
        let expected = one * est.original_bytes as f64 / largest.len() as f64;
        assert!((est.converted_bytes as f64 - expected).abs() <= 1.0);
    }

    #[test]
    fn an_image_that_cannot_be_read_counts_at_its_own_size() {
        let raw = estimate_inputs();
        let junk = b"not an image".to_vec();
        let inputs = vec![
            EstimateInput {
                media_type: "image/jpeg",
                bytes: &raw[0],
            },
            EstimateInput {
                media_type: "image/png",
                bytes: &junk,
            },
        ];
        let est = estimate_format(
            &inputs,
            ImageFormat::WebP,
            80,
            std::time::Duration::from_secs(60),
        );
        assert!(est.is_exact());
        assert_eq!((est.images_measured, est.images_failed), (1, 1));
        assert!(est.converted_bytes >= junk.len() as u64);
    }
}
