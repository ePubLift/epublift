// epublift-web - Browser front-end for epublift: upload an EPUB, convert it,
// download the result. Part of epublift; licensed under the GNU AGPL-3.0-or-later.
//
// The conversion itself is performed by the `epublift` library `convert()` API.
// This crate is only a thin, hardened HTTP/multipart wrapper around it.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::{
    Json, Router,
    extract::{ConnectInfo, DefaultBodyLimit, Multipart, Path as UrlPath, State},
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use epublift::{EpubVersion, ImageStrategy, Options};
use serde::Serialize;
use tokio::sync::Semaphore;
use tower_http::cors::CorsLayer;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::timeout::TimeoutLayer;

/// Hard limits for the public endpoint. The source is open, so these are the
/// real defense — not obscurity.
const MAX_UPLOAD_BYTES: usize = 50 * 1024 * 1024; // 50 MiB
const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
/// How long after a convert request arrives its images must be done. AVIF is
/// slow (imagoverto 0.2.1 `balanced`: median 2.2 s per megapixel, p90 3.9), so
/// an AVIF encode still running then is stopped (within milliseconds) and the
/// image encoded as WebP instead. The rest of [`REQUEST_TIMEOUT`] is left for
/// packaging, Kobo markup and the response.
const IMAGE_DEADLINE: Duration = Duration::from_secs(90);
/// The most pages Import PDF reads by OCR, so a scan finishes inside
/// [`REQUEST_TIMEOUT`]; a longer one is refused before OCR starts. The CLI has
/// no such limit.
const OCR_MAX_PAGES: usize = 50;
/// How long a converted file waits in memory for its one download before it is
/// evicted. Files live only in RAM and are never written to disk or logged.
const DOWNLOAD_TTL: Duration = Duration::from_secs(300);

/// Token-bucket rate limit per client IP: a burst of `RL_BURST` conversions,
/// refilling at `RL_REFILL_PER_SEC`.
const RL_BURST: f64 = 6.0;
const RL_REFILL_PER_SEC: f64 = 0.2; // ~1 conversion every 5s, sustained

/// A converted/archived/restored file held in memory awaiting download.
struct Pending {
    name: String,
    bytes: Vec<u8>,
    /// MIME type for the download response — `application/epub+zip` for EPUBs,
    /// `application/octet-stream` for `.eparc` archives.
    content_type: &'static str,
    born: Instant,
}

struct Bucket {
    tokens: f64,
    last: Instant,
}

/// Simple per-IP token-bucket limiter.
#[derive(Default)]
struct RateLimiter {
    buckets: Mutex<HashMap<IpAddr, Bucket>>,
}

impl RateLimiter {
    /// Consume a token for `ip`; returns false when the bucket is empty.
    fn allow(&self, ip: IpAddr) -> bool {
        let now = Instant::now();
        let mut map = self.buckets.lock().unwrap();
        let b = map.entry(ip).or_insert(Bucket {
            tokens: RL_BURST,
            last: now,
        });
        let elapsed = now.duration_since(b.last).as_secs_f64();
        b.tokens = (b.tokens + elapsed * RL_REFILL_PER_SEC).min(RL_BURST);
        b.last = now;
        if b.tokens >= 1.0 {
            b.tokens -= 1.0;
            true
        } else {
            false
        }
    }

    /// Drop buckets that have been idle for a while.
    fn prune(&self) {
        let now = Instant::now();
        self.buckets
            .lock()
            .unwrap()
            .retain(|_, b| now.duration_since(b.last) < Duration::from_secs(600));
    }
}

/// Whether a direct peer may speak for the client through `X-Forwarded-For`: a
/// loopback or private-network address, which is where the documented setups
/// run the reverse proxy (same host, or the same Docker network). A peer on a
/// public address is the client itself, and its forwarding headers are ignored.
fn is_trusted_proxy(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local(),
        IpAddr::V6(v6) => v6.is_loopback() || v6.is_unique_local() || v6.is_unicast_link_local(),
    }
}

/// The client address the rate limiter keys on.
///
/// Behind a trusted proxy (see [`is_trusted_proxy`]) it is the **rightmost**
/// `X-Forwarded-For` entry: the address that proxy saw connecting to it. Entries
/// to its left are whatever the client chose to send — a proxy such as Nginx
/// (`$proxy_add_x_forwarded_for`) keeps them and appends the real one — so
/// trusting the first entry let anyone pick a fresh "IP" for every request and
/// never be limited. From any other peer the header is ignored.
fn client_ip(headers: &HeaderMap, peer: SocketAddr) -> IpAddr {
    let peer_ip = peer.ip().to_canonical();
    if !is_trusted_proxy(peer_ip) {
        return peer_ip;
    }
    headers
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .map(str::trim)
        .rfind(|s| !s.is_empty())
        .and_then(|s| s.parse::<IpAddr>().ok())
        .map(|ip| ip.to_canonical())
        .unwrap_or(peer_ip)
}

impl AppState {
    /// Threads for one conversion's images: every core but two, shared out
    /// among the conversions running now (this one included), at least one.
    fn image_workers(&self) -> usize {
        let running = self
            .slots
            .saturating_sub(self.convert_slots.available_permits())
            .max(1);
        (epublift::default_image_workers() / running).max(1)
    }
}

/// Shared service state.
struct AppState {
    /// Caps simultaneous (CPU-heavy) conversions so latency stays predictable.
    convert_slots: Semaphore,
    /// `convert_slots`' size.
    slots: usize,
    /// Converted files awaiting download, keyed by an unguessable token.
    pending: Mutex<HashMap<String, Pending>>,
    /// Per-IP request rate limiter.
    limiter: RateLimiter,
    /// AI "Smart Import" providers whose API key is configured in the server's
    /// environment. Empty = the feature stays locked in the UI. The keys
    /// themselves live only in the process env and are never sent to clients.
    smart_providers: Vec<epublift::smart_import::Provider>,
}

/// Which Smart Import providers have an API key set in the environment.
fn available_smart_providers() -> Vec<epublift::smart_import::Provider> {
    epublift::smart_import::Provider::all()
        .iter()
        .copied()
        .filter(|p| {
            std::env::var(p.env_var())
                .map(|v| !v.trim().is_empty())
                .unwrap_or(false)
        })
        .collect()
}

/// The rolling WARN+ log file in `dir`. Returns an error where
/// `tracing_appender::rolling::daily` would panic, so a dir that exists but can't
/// be written doesn't stop the service from starting.
fn open_log_appender(
    dir: &str,
) -> Result<tracing_appender::rolling::RollingFileAppender, tracing_appender::rolling::InitError> {
    tracing_appender::rolling::RollingFileAppender::builder()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("epublift-web.log")
        .build(dir)
}

#[tokio::main]
async fn main() {
    use tracing_subscriber::filter::LevelFilter;
    use tracing_subscriber::prelude::*;
    use tracing_subscriber::{EnvFilter, fmt};

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "epublift_web=info,tower_http=warn".into());
    // Always log to stdout (so `docker logs` works); additionally write WARN+ to a
    // rolling daily file in EPUBLIFT_LOG_DIR (default `logs/`) for local debugging.
    // If that dir can't be created or written, fall back to stdout only rather
    // than failing to start. Only a dir someone asked for is worth a warning: the
    // default is never writable in the container, whose root is read-only.
    let configured_log_dir = std::env::var("EPUBLIFT_LOG_DIR").ok();
    let log_dir = configured_log_dir.as_deref().unwrap_or("logs");
    let _file_guard = match open_log_appender(log_dir) {
        Ok(appender) => {
            let (writer, guard) = tracing_appender::non_blocking(appender);
            tracing_subscriber::registry()
                .with(fmt::layer().with_filter(env_filter))
                .with(
                    fmt::layer()
                        .with_ansi(false)
                        .with_writer(writer)
                        .with_filter(LevelFilter::WARN),
                )
                .init();
            tracing::info!("writing WARN+ logs to {log_dir}/epublift-web.log");
            Some(guard)
        }
        Err(e) => {
            tracing_subscriber::registry()
                .with(fmt::layer().with_filter(env_filter))
                .init();
            if configured_log_dir.is_some() {
                tracing::warn!("could not open log dir '{log_dir}' ({e}); logging to stdout only");
            } else {
                tracing::info!("no writable '{log_dir}' dir; logging to stdout only");
            }
            None
        }
    };

    // One conversion per core, minimum two; keeps the box responsive.
    let slots = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(2)
        .max(2);
    let smart_providers = available_smart_providers();
    if smart_providers.is_empty() {
        tracing::info!("Smart Import: no provider API key set — feature stays locked");
    } else {
        let ids: Vec<&str> = smart_providers.iter().map(|p| p.id()).collect();
        tracing::info!("Smart Import enabled for: {}", ids.join(", "));
    }
    let state = Arc::new(AppState {
        convert_slots: Semaphore::new(slots),
        slots,
        pending: Mutex::new(HashMap::new()),
        limiter: RateLimiter::default(),
        smart_providers,
    });

    // Sweep expired downloads and idle rate-limit buckets.
    {
        let state = state.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(30));
            loop {
                tick.tick().await;
                state
                    .pending
                    .lock()
                    .unwrap()
                    .retain(|_, p| p.born.elapsed() < DOWNLOAD_TTL);
                state.limiter.prune();
            }
        });
    }

    let app = Router::new()
        .route("/", get(index))
        .route("/app.js", get(app_js))
        .route("/i18n.js", get(i18n_js))
        .route("/favicon.svg", get(favicon_svg))
        .route("/favicon.ico", get(favicon_png))
        .route("/favicon-32.png", get(favicon_png))
        .route("/apple-touch-icon.png", get(apple_touch_icon))
        .route("/vendor/epubveri.js", get(epubveri_js))
        .route("/vendor/epubveri_bg.js", get(epubveri_bg_js))
        .route("/vendor/epubveri_bg.wasm", get(epubveri_wasm))
        .route("/vendor/epubsana.js", get(epubsana_js))
        .route("/vendor/epubsana_wasm_bg.js", get(epubsana_bg_js))
        .route("/vendor/epubsana_wasm_bg.wasm", get(epubsana_wasm))
        .route("/third-party-licenses.txt", get(third_party_licenses))
        .route("/healthz", get(|| async { "ok" }))
        .route("/version", get(version))
        .route("/config", get(config))
        .route("/convert", post(convert))
        .route("/import", post(import))
        .route("/smart-import", post(smart_import))
        .route("/archive", post(archive))
        .route("/restore", post(restore))
        .route("/meta/read", post(meta_read))
        .route("/meta/enrich", post(meta_enrich))
        .route("/meta/write", post(meta_write))
        .route("/download/{token}", get(download))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            REQUEST_TIMEOUT,
        ))
        // Security headers on every response.
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            header::HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::HeaderName::from_static("x-frame-options"),
            header::HeaderValue::from_static("DENY"),
        ))
        // Content-Security-Policy: deny everything by default, then allow only
        // what the single page actually loads. The front-end script lives at
        // its own `/app.js` so we can use `script-src 'self'` (no inline JS).
        // `'wasm-unsafe-eval'` is added so the client-side Validate and Repair
        // modes can compile the same-origin epubveri and epubsana WASM modules
        // (it allows WebAssembly
        // compilation only — not arbitrary `eval`, unlike `'unsafe-eval'`).
        // `'unsafe-inline'` is only granted to styles (the inline <style> block
        // and many style="..." attributes); there is no HTML-injection sink, so
        // this is low-risk. Fonts come from Google Fonts; everything else is
        // same-origin or `data:`.
        .layer(SetResponseHeaderLayer::overriding(
            header::CONTENT_SECURITY_POLICY,
            header::HeaderValue::from_static(
                "default-src 'none'; \
                 script-src 'self' 'wasm-unsafe-eval'; \
                 style-src 'unsafe-inline' https://fonts.googleapis.com; \
                 font-src https://fonts.gstatic.com; \
                 img-src 'self' data:; \
                 connect-src 'self'; \
                 base-uri 'none'; \
                 form-action 'none'; \
                 frame-ancestors 'none'; \
                 object-src 'none'",
            ),
        ))
        // No cross-origin allow-list -> only the page's own origin may read
        // responses, so the endpoint can't be embedded by other sites.
        .layer(CorsLayer::new())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("epublift-web listening on http://{addr}  ({slots} convert slots)");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .unwrap();
}

/// Resolve on Ctrl-C (SIGINT) or SIGTERM (e.g. `docker stop`), so the server
/// stops cleanly on the first signal instead of being force-killed — and a
/// foreground `docker run` doesn't leave an orphaned container holding the port.
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl-C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("shutdown signal received — stopping");
}

/// Serve the single-page front-end.
async fn index() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

/// Report the running build: the `epublift-web` version, the `epublift` engine
/// version it was built with (the same library the CLI ships, so it names the
/// matching CLI release), the linked epubveri, and the short git commit (`commit`
/// is empty if unavailable). Cheap, machine-readable deploy verification, and the
/// source for the footer's version links.
async fn version() -> impl IntoResponse {
    let body = format!(
        r#"{{"version":"{}","engine":"{}","epubveri":"{}","commit":"{}"}}"#,
        env!("CARGO_PKG_VERSION"),
        epublift::VERSION,
        epublift::EPUBVERI_VERSION,
        env!("GIT_SHA"),
    );
    (
        [(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/json"),
        )],
        body,
    )
}

/// Serve the front-end script as a same-origin file (so the CSP can use
/// `script-src 'self'` instead of allowing inline scripts).
/// The crates this service is built with and their license texts
/// (`epublift-gui/tools/third_party.py web`).
async fn third_party_licenses() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("text/plain; charset=utf-8"),
        )],
        include_str!("../static/THIRD-PARTY-LICENSES.txt"),
    )
}

async fn app_js() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("text/javascript; charset=utf-8"),
        )],
        include_str!("../static/app.js"),
    )
}

/// Serve the epubveri loader (our small ES module that instantiates the
/// published WASM build — see static/vendor/VENDOR.md) as a same-origin module,
/// so the client-side Validate mode loads it under `script-src 'self'`. It
/// fetches `epubveri_bg.wasm` and imports `epubveri_bg.js` relative to its own
/// URL, so all three live under `/vendor/`. See the Validate mode in app.js.
async fn epubveri_js() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("text/javascript; charset=utf-8"),
        )],
        include_str!("../static/vendor/epubveri.js"),
    )
}

/// Serve epubveri's wasm-bindgen glue, verbatim from the published npm package.
async fn epubveri_bg_js() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("text/javascript; charset=utf-8"),
        )],
        include_str!("../static/vendor/epubveri_bg.js"),
    )
}

/// Serve the epubveri WASM binary (pure-Rust EPUB validator, ~2 MB) as a
/// same-origin `application/wasm` asset. EPUB validation runs entirely in the
/// browser from this module — the file is never uploaded.
async fn epubveri_wasm() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/wasm"),
        )],
        include_bytes!("../static/vendor/epubveri_bg.wasm").as_slice(),
    )
}

/// Serve the epubsana loader (our small ES module, the same shape as
/// `epubveri.js`; see static/vendor/VENDOR.md). The client-side Repair mode
/// imports it; it fetches `epubsana_wasm_bg.wasm` and imports
/// `epubsana_wasm_bg.js` relative to its own URL under `/vendor/`.
async fn epubsana_js() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("text/javascript; charset=utf-8"),
        )],
        include_str!("../static/vendor/epubsana.js"),
    )
}

/// Serve epubsana's wasm-bindgen glue, verbatim from the published npm package.
async fn epubsana_bg_js() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("text/javascript; charset=utf-8"),
        )],
        include_str!("../static/vendor/epubsana_wasm_bg.js"),
    )
}

/// Serve the epubsana WASM binary (pure-Rust EPUB repairer with its own copy
/// of epubveri, ~3 MB) as a same-origin `application/wasm` asset. Repair runs
/// entirely in the browser from this module — the file is never uploaded.
async fn epubsana_wasm() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/wasm"),
        )],
        include_bytes!("../static/vendor/epubsana_wasm_bg.wasm").as_slice(),
    )
}

/// Serve the i18n bundle (translation strings + language switcher) as a
/// same-origin script, like `/app.js`, so it loads under `script-src 'self'`.
async fn i18n_js() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("text/javascript; charset=utf-8"),
        )],
        include_str!("../static/i18n.js"),
    )
}

/// The icon (drawn from assets/logo.svg, see assets/README.md), cached for a
/// day: it changes with a release at most.
fn icon(kind: &'static str, body: &'static [u8]) -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, header::HeaderValue::from_static(kind)),
            (
                header::CACHE_CONTROL,
                header::HeaderValue::from_static("public, max-age=86400"),
            ),
        ],
        body,
    )
}

async fn favicon_svg() -> impl IntoResponse {
    icon("image/svg+xml", include_bytes!("../static/favicon.svg"))
}

/// `/favicon.ico` too: browsers that ask for it read a PNG.
async fn favicon_png() -> impl IntoResponse {
    icon("image/png", include_bytes!("../static/favicon-32.png"))
}

async fn apple_touch_icon() -> impl IntoResponse {
    icon(
        "image/png",
        include_bytes!("../static/apple-touch-icon.png"),
    )
}

#[derive(Serialize)]
struct ImageRow {
    name: String,
    before: u64,
    after: u64,
    saved_pct: f64,
}

#[derive(Serialize)]
struct ConvertResponse {
    output_name: String,
    original_size: u64,
    final_size: u64,
    saved_pct: f64,
    images: Vec<ImageRow>,
    /// Images encoded as WebP instead of AVIF to stay within the time limit.
    avif_fallbacks: usize,
    /// The CLI-identical text audit report (for the "Download report" link).
    report_text: String,
    /// One-time token to fetch the converted EPUB from `/download/{token}`.
    download_token: String,
}

/// A user-facing error with an HTTP status.
struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        // Attach a stable `code` so the front-end can localize the common cases;
        // `error` keeps the English detail as a fallback / for unexpected errors.
        let message = without_work_dir(&self.1, &std::env::temp_dir());
        let code = classify_error(&message, self.0);
        (
            self.0,
            Json(serde_json::json!({ "error": message, "code": code })),
        )
            .into_response()
    }
}

/// `msg` without the folder each request works in (`<temp>/epublift_…/`): the
/// visitor sees the name of the file they sent, not where the server put it.
fn without_work_dir(msg: &str, temp: &std::path::Path) -> String {
    let start = temp.join("epublift_").to_string_lossy().into_owned();
    let mut out = String::with_capacity(msg.len());
    let mut rest = msg;
    while let Some(at) = rest.find(&start) {
        out.push_str(&rest[..at]);
        // The random end of the folder's name, then the separator.
        let tail = rest[at + start.len()..]
            .trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_');
        rest = tail.strip_prefix(std::path::MAIN_SEPARATOR).unwrap_or(tail);
    }
    out.push_str(rest);
    out
}

/// Classify an error message + status into a stable, translatable code.
fn classify_error(msg: &str, status: StatusCode) -> &'static str {
    let m = msg.to_ascii_lowercase();
    if status == StatusCode::TOO_MANY_REQUESTS
        || m.contains("too many requests")
        || m.contains("server busy")
    {
        "busy"
    } else if m.contains("429") || m.contains("rate limited") {
        "rate_limited"
    } else if m.contains("not found") {
        "not_found"
    } else if m.contains("enter an isbn") {
        "no_isbn"
    } else if m.contains("should end in") {
        "isbn_check"
    } else if m.contains("encryption.xml") {
        "fonts_obfuscated"
    } else if m.contains("pages are read by ocr here") {
        "scan_too_long"
    } else {
        "failed"
    }
}

fn bad_request(msg: impl Into<String>) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, msg.into())
}

/// Convert an uploaded EPUB; return the report as JSON plus a download token.
async fn convert(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<ConvertResponse>, ApiError> {
    let image_deadline = std::time::Instant::now() + IMAGE_DEADLINE;
    // Rate-limit before reading the (potentially large) upload body.
    if !state.limiter.allow(client_ip(&headers, peer)) {
        return Err(ApiError(
            StatusCode::TOO_MANY_REQUESTS,
            "Too many requests — please wait a moment and try again.".into(),
        ));
    }

    let (file_bytes, raw_name, fields) = read_upload(&mut multipart).await?;
    let file_name = if raw_name.trim().is_empty() {
        "book.epub".to_string()
    } else {
        raw_name
    };
    let quality: u8 = fields
        .get("quality")
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(80);
    let ascii = field_on(&fields, "ascii");
    let kepub = field_on(&fields, "kepub");
    let wrapper_style_fixes = !field_off(&fields, "wrapper_style_fixes");
    let subset_fonts = field_on(&fields, "subset_fonts");

    // Experimental EPUB 3.4: JPEG XL images. Defaults to 3.3 / WebP.
    let target_34 = fields.get("target").map(|s| s.trim()) == Some("3.4");
    let target_version = if target_34 {
        EpubVersion::V3_4
    } else {
        EpubVersion::LATEST
    };
    // The image-format pill drives everything: keep | webp | jpeg | jxl | avif
    // (the JPEG pill on 3.3, JXL and AVIF only on 3.4). `webp` is forced
    // explicitly so 3.4 emits WebP rather than its content-adaptive default;
    // `jpeg` turns WebP, AVIF and JPEG XL images back (PNG when lossless or
    // transparent) and leaves JPEG and PNG ones alone.
    let image_format = fields
        .get("image_format")
        .map(|s| s.trim())
        .unwrap_or("keep");
    let keep_images = image_format == "keep";
    let image_policy = match image_format {
        "webp" => Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::WebP)),
        // Offered under 3.3, honoured under either: a `jpeg` must never come
        // back as 3.4's AVIF default.
        "jpeg" => Some(epublift::FormatPolicy::Classic(epublift::ImageFormat::Jpeg)),
        "jxl" if target_34 => Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::Jxl)),
        "avif" if target_34 => Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::Avif)),
        _ => None,
    };
    // For .kepub, WebP opts into emitting it (needs the Kobo WebP plugin);
    // "keep" keeps originals and "jpeg" turns new formats back to JPEG/PNG,
    // both safe on a stock Kobo.
    let jpeg = matches!(image_policy, Some(epublift::FormatPolicy::Classic(_)));
    let kepub_webp = kepub && !keep_images && !jpeg;

    // Bound concurrent conversions.
    let _permit = state
        .convert_slots
        .acquire()
        .await
        .map_err(|_| ApiError(StatusCode::SERVICE_UNAVAILABLE, "server busy".into()))?;
    let image_workers = state.image_workers();

    // Everything below happens in a throwaway temp dir that is deleted when this
    // task ends — on success or error. No upload is ever persisted or logged.
    let result =
        tokio::task::spawn_blocking(move || -> anyhow::Result<(ConvertResponse, Vec<u8>)> {
            let tmp = tempfile::Builder::new().prefix("epublift_web_").tempdir()?;
            let input_path = tmp.path().join(&file_name);
            std::fs::write(&input_path, &file_bytes)?;

            let opts = Options {
                quality,
                ascii,
                target_version,
                image_strategy: if keep_images {
                    ImageStrategy::KeepOriginal
                } else {
                    ImageStrategy::WebP
                },
                image_policy,
                image_deadline: Some(image_deadline),
                // The web stays on balanced: smaller would not fit the deadline.
                image_compression: epublift::ImageCompression::Balanced,
                cancel: None,
                image_progress: None,
                image_workers: Some(image_workers),
                kepub,
                kepub_webp,
                wrapper_style_fixes,
                subset_fonts,
                // The hosted service only ever emits conformant EPUBs; the
                // experimental Zstd packaging is CLI/research-only.
                packaging: epublift::Packaging::Deflate,
                output: None,
            };
            let report = epublift::convert(&input_path, &opts, |_| {})?;

            let out_bytes = std::fs::read(&report.output_path)?;

            // Reuse the CLI's exact report formatting.
            let report_txt_path = tmp.path().join("report.txt");
            report.write_text_report(&report_txt_path)?;
            let report_text = std::fs::read_to_string(&report_txt_path)?;

            let images = report
                .image_metrics
                .iter()
                .map(|m| ImageRow {
                    name: m.name.clone(),
                    before: m.original_size,
                    after: m.new_size,
                    saved_pct: m.percentage,
                })
                .collect();

            let resp = ConvertResponse {
                output_name: report.output_name.clone(),
                original_size: report.original_size,
                final_size: report.final_size,
                saved_pct: report.percent_saved(),
                images,
                avif_fallbacks: report.avif_fallbacks,
                report_text,
                download_token: String::new(), // filled in below
            };
            // `tmp` drops here -> temp dir removed.
            Ok((resp, out_bytes))
        })
        .await
        .map_err(|_| {
            ApiError(
                StatusCode::INTERNAL_SERVER_ERROR,
                "conversion crashed".into(),
            )
        })?;

    let (mut resp, out_bytes) = result
        // Most failures here are invalid/corrupt EPUBs -> client error.
        .map_err(|e| bad_request(format!("could not convert this EPUB: {e}")))?;

    // Stash the result in memory for a single short-lived download.
    let token = uuid::Uuid::new_v4().to_string();
    state.pending.lock().unwrap().insert(
        token.clone(),
        Pending {
            name: resp.output_name.clone(),
            bytes: out_bytes,
            content_type: "application/epub+zip",
            born: Instant::now(),
        },
    );
    resp.download_token = token;

    Ok(Json(resp))
}

/// [EXPERIMENTAL] Import a PDF or Markdown file into a reflow EPUB, routed by the
/// upload's file extension. A `.zip` is treated as Markdown-plus-images: it's
/// safely unpacked and its `.md` imported so relative image paths resolve.
async fn import(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<ImportResponse>, ApiError> {
    if !state.limiter.allow(client_ip(&headers, peer)) {
        return Err(ApiError(
            StatusCode::TOO_MANY_REQUESTS,
            "Too many requests — please wait a moment and try again.".into(),
        ));
    }

    let (file_bytes, raw_name, fields) = read_upload(&mut multipart).await?;
    let file_name = if raw_name.trim().is_empty() {
        "book".to_string()
    } else {
        raw_name
    };
    // A safe, dir-free base name for the output download and temp input file.
    let base = Path::new(&file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "book".to_string());
    let ext = Path::new(&file_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let language = fields
        .get("language")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let mode = match fields.get("mode").map(|s| s.trim()) {
        Some("fixed") => epublift::pdf::Mode::Fixed,
        _ => epublift::pdf::Mode::Reflow,
    };

    // Bound concurrent jobs (shares the convert pool).
    let _permit = state
        .convert_slots
        .acquire()
        .await
        .map_err(|_| ApiError(StatusCode::SERVICE_UNAVAILABLE, "server busy".into()))?;

    // Throwaway temp dir, deleted when the task ends. No upload is persisted.
    let result =
        tokio::task::spawn_blocking(move || -> anyhow::Result<(ImportResponse, Vec<u8>)> {
            let tmp = tempfile::Builder::new().prefix("epublift_web_").tempdir()?;
            let out_path = tmp.path().join(format!("{base}.epub"));
            let output_name = format!("{base}.epub");

            let mut resp = match ext.as_str() {
                "pdf" => {
                    let input_path = tmp.path().join(format!("{base}.pdf"));
                    std::fs::write(&input_path, &file_bytes)?;
                    let opts = epublift::pdf::ImportOptions {
                        mode,
                        language,
                        max_ocr_pages: Some(OCR_MAX_PAGES),
                    };
                    let s = epublift::pdf::import(&input_path, &out_path, &opts)?;
                    ImportResponse {
                        output_name,
                        kind: "pdf",
                        chapters: s.chapters,
                        paragraphs: s.paragraphs,
                        images: 0,
                        final_size: 0,
                        download_token: String::new(),
                        ocr: s.used_ocr,
                        ocr_misreads_language: s.ocr_misreads_language,
                        unread_pages: s
                            .unread_pages
                            .into_iter()
                            .map(|(problem, pages)| UnreadPages { problem, pages })
                            .collect(),
                    }
                }
                "md" | "markdown" => {
                    let input_path = tmp.path().join(format!("{base}.md"));
                    std::fs::write(&input_path, &file_bytes)?;
                    let opts = epublift::markdown::ImportOptions { language };
                    let s = epublift::markdown::import(&input_path, &out_path, &opts)?;
                    ImportResponse {
                        output_name,
                        kind: "markdown",
                        chapters: s.chapters,
                        paragraphs: 0,
                        images: s.images,
                        final_size: 0,
                        download_token: String::new(),
                        ocr: false,
                        ocr_misreads_language: false,
                        unread_pages: Vec::new(),
                    }
                }
                "zip" => {
                    let opts = epublift::markdown::ImportOptions { language };
                    let s =
                        epublift::markdown::import_zip(&file_bytes, &out_path, Some(&base), &opts)?;
                    ImportResponse {
                        output_name,
                        kind: "markdown",
                        chapters: s.chapters,
                        paragraphs: 0,
                        images: s.images,
                        final_size: 0,
                        download_token: String::new(),
                        ocr: false,
                        ocr_misreads_language: false,
                        unread_pages: Vec::new(),
                    }
                }
                other => anyhow::bail!(
                    "unsupported import type '.{other}' — use a .pdf, a .md file, or a \
                     .zip of Markdown plus its images"
                ),
            };

            let out_bytes = std::fs::read(&out_path)?;
            resp.final_size = out_bytes.len() as u64;
            Ok((resp, out_bytes))
        })
        .await
        .map_err(|_| ApiError(StatusCode::INTERNAL_SERVER_ERROR, "import crashed".into()))?;

    // Most failures are scans needing OCR, CID-font PDFs, bad Markdown, or the
    // wrong file type — surface the library's helpful message as a client error.
    let (mut resp, out_bytes) =
        result.map_err(|e| bad_request(format!("could not import this file: {e}")))?;

    resp.download_token = stash(
        &state,
        resp.output_name.clone(),
        out_bytes,
        "application/epub+zip",
    );
    Ok(Json(resp))
}

#[derive(Serialize)]
struct ImportResponse {
    output_name: String,
    /// "pdf" or "markdown" — tells the UI which metric (paragraphs vs images) is
    /// meaningful.
    kind: &'static str,
    chapters: usize,
    paragraphs: usize,
    images: usize,
    final_size: u64,
    download_token: String,
    /// PDF only: the text was read by OCR.
    ocr: bool,
    /// PDF only: OCR's model lacks the letters of the book's language.
    ocr_misreads_language: bool,
    /// PDF only: pages not (fully) read, by problem (`ocr_failed`,
    /// `undecodable_images`, `image_not_read`).
    unread_pages: Vec<UnreadPages>,
}

#[derive(Serialize)]
struct UnreadPages {
    problem: &'static str,
    pages: Vec<u32>,
}

#[derive(Serialize)]
struct ProviderInfo {
    id: &'static str,
    label: &'static str,
}

#[derive(Serialize)]
struct SmartConfig {
    /// True when at least one provider key is configured server-side.
    enabled: bool,
    providers: Vec<ProviderInfo>,
}

#[derive(Serialize)]
struct ConfigResponse {
    smart_import: SmartConfig,
    /// The most pages Import PDF reads by OCR.
    ocr_max_pages: usize,
}

/// Capability endpoint the SPA reads on load to decide whether to unlock Smart
/// Import. It reports only *whether* a provider key exists (and which providers)
/// — never the key itself.
async fn config(State(state): State<Arc<AppState>>) -> Json<ConfigResponse> {
    let providers: Vec<ProviderInfo> = state
        .smart_providers
        .iter()
        .map(|p| ProviderInfo {
            id: p.id(),
            label: p.label(),
        })
        .collect();
    Json(ConfigResponse {
        smart_import: SmartConfig {
            enabled: !providers.is_empty(),
            providers,
        },
        ocr_max_pages: OCR_MAX_PAGES,
    })
}

/// [EXPERIMENTAL] Smart Import: send the uploaded PDF to an AI OCR provider
/// (server-side key) to get Markdown, then build an EPUB from it. The API key is
/// read from the environment and never leaves the server.
async fn smart_import(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<ImportResponse>, ApiError> {
    if !state.limiter.allow(client_ip(&headers, peer)) {
        return Err(ApiError(
            StatusCode::TOO_MANY_REQUESTS,
            "Too many requests — please wait a moment and try again.".into(),
        ));
    }
    if state.smart_providers.is_empty() {
        return Err(ApiError(
            StatusCode::SERVICE_UNAVAILABLE,
            "Smart Import is not configured on this server.".into(),
        ));
    }

    let (file_bytes, raw_name, fields) = read_upload(&mut multipart).await?;

    // Resolve the provider: the requested one if available, else the first
    // configured provider.
    let provider = fields
        .get("provider")
        .map(|s| s.trim())
        .and_then(epublift::smart_import::Provider::from_id)
        .filter(|p| state.smart_providers.contains(p))
        .or_else(|| state.smart_providers.first().copied())
        .ok_or_else(|| bad_request("no Smart Import provider available".to_string()))?;

    let api_key = std::env::var(provider.env_var()).unwrap_or_default();
    if api_key.trim().is_empty() {
        return Err(ApiError(
            StatusCode::SERVICE_UNAVAILABLE,
            "Smart Import is not configured for the selected provider.".into(),
        ));
    }

    let language = fields
        .get("language")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let base = Path::new(&raw_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "book".to_string());

    tracing::info!(
        provider = provider.id(),
        bytes = file_bytes.len(),
        "smart import started"
    );
    let _permit = state
        .convert_slots
        .acquire()
        .await
        .map_err(|_| ApiError(StatusCode::SERVICE_UNAVAILABLE, "server busy".into()))?;

    let result =
        tokio::task::spawn_blocking(move || -> anyhow::Result<(ImportResponse, Vec<u8>)> {
            let tmp = tempfile::Builder::new()
                .prefix("epublift_smart_")
                .tempdir()?;
            let out_path = tmp.path().join(format!("{base}.epub"));
            let opts = epublift::smart_import::SmartOptions {
                provider,
                api_key,
                language,
            };
            let s = epublift::smart_import::import(&file_bytes, &out_path, tmp.path(), &opts)?;
            let out_bytes = std::fs::read(&out_path)?;
            Ok((
                ImportResponse {
                    output_name: format!("{base}.epub"),
                    kind: "markdown",
                    chapters: s.chapters,
                    paragraphs: 0,
                    images: s.images,
                    final_size: out_bytes.len() as u64,
                    download_token: String::new(),
                    ocr: false,
                    ocr_misreads_language: false,
                    unread_pages: Vec::new(),
                },
                out_bytes,
            ))
        })
        .await
        .map_err(|_| {
            ApiError(
                StatusCode::INTERNAL_SERVER_ERROR,
                "smart import crashed".into(),
            )
        })?;

    let (mut resp, out_bytes) = result.map_err(|e| {
        tracing::warn!("smart import failed: {e}");
        bad_request(format!("Smart Import failed: {e}"))
    })?;

    tracing::info!(
        provider = provider.id(),
        chapters = resp.chapters,
        images = resp.images,
        bytes = out_bytes.len(),
        "smart import completed"
    );
    resp.download_token = stash(
        &state,
        resp.output_name.clone(),
        out_bytes,
        "application/epub+zip",
    );
    Ok(Json(resp))
}

/// Stash a finished file in memory for one short-lived token download.
fn stash(state: &AppState, name: String, bytes: Vec<u8>, content_type: &'static str) -> String {
    let token = uuid::Uuid::new_v4().to_string();
    state.pending.lock().unwrap().insert(
        token.clone(),
        Pending {
            name,
            bytes,
            content_type,
            born: Instant::now(),
        },
    );
    token
}

/// Read the single uploaded `file` part (plus any extra text fields) from a
/// multipart body. Returns the file bytes, its basename, and the text fields.
async fn read_upload(
    multipart: &mut Multipart,
) -> Result<(Vec<u8>, String, HashMap<String, String>), ApiError> {
    let (bytes, name, fields, _cover) = read_upload_with_cover(multipart).await?;
    Ok((bytes, name, fields))
}

/// [`read_upload`], also keeping a binary `cover` part (the Metadata form's
/// new cover image).
async fn read_upload_with_cover(
    multipart: &mut Multipart,
) -> Result<(Vec<u8>, String, HashMap<String, String>, Option<Vec<u8>>), ApiError> {
    let mut file_bytes: Option<Vec<u8>> = None;
    let mut cover: Option<Vec<u8>> = None;
    let mut file_name = String::new();
    let mut fields: HashMap<String, String> = HashMap::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| bad_request(format!("malformed upload: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        if name == "file" {
            // Keep only the basename of the (untrusted) filename.
            if let Some(fname) = field.file_name()
                && let Some(base) = Path::new(fname).file_name()
            {
                file_name = base.to_string_lossy().into_owned();
            }
            let bytes = field
                .bytes()
                .await
                .map_err(|e| bad_request(format!("could not read file: {e}")))?;
            file_bytes = Some(bytes.to_vec());
        } else if name == "cover" {
            let bytes = field
                .bytes()
                .await
                .map_err(|e| bad_request(format!("could not read the cover image: {e}")))?;
            cover = Some(bytes.to_vec());
        } else {
            let v = field.text().await.unwrap_or_default();
            fields.insert(name, v);
        }
    }

    let bytes = file_bytes.ok_or_else(|| bad_request("no file was uploaded"))?;
    if bytes.is_empty() {
        return Err(bad_request("the uploaded file is empty"));
    }
    Ok((bytes, file_name, fields, cover))
}

/// Whether a text multipart field reads as "on".
fn field_on(fields: &HashMap<String, String>, key: &str) -> bool {
    matches!(fields.get(key).map(|s| s.trim()), Some("true" | "on" | "1"))
}

/// A switch that is on unless the form turns it off (an absent field is on).
fn field_off(fields: &HashMap<String, String>, key: &str) -> bool {
    matches!(
        fields.get(key).map(|s| s.trim()),
        Some("false" | "off" | "0")
    )
}

#[derive(Serialize)]
struct ArchiveResponse {
    output_name: String,
    original_size: u64,
    archive_size: u64,
    saved_pct: f64,
    compressed_entries: usize,
    stored_entries: usize,
    download_token: String,
}

/// Archive an uploaded `.epub` into a compact `.eparc`; return stats + a token.
async fn archive(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<ArchiveResponse>, ApiError> {
    if !state.limiter.allow(client_ip(&headers, peer)) {
        return Err(ApiError(
            StatusCode::TOO_MANY_REQUESTS,
            "Too many requests — please wait a moment and try again.".into(),
        ));
    }

    let (file_bytes, file_name, fields) = read_upload(&mut multipart).await?;
    // `ascii` transliterates the archive's *download* name (Işık → Isik) for older
    // devices/filesystems. The archived bytes and the manifest's recorded source
    // name keep the original — only the user-facing .eparc filename changes.
    let ascii = field_on(&fields, "ascii");
    let out_stem = {
        let s = epublift::output_stem(Path::new(&file_name), ascii);
        if s.trim().is_empty() {
            "book".to_string()
        } else {
            s
        }
    };
    let src_name = if file_name.trim().is_empty() {
        "book.epub".to_string()
    } else {
        file_name
    };

    let _permit = state
        .convert_slots
        .acquire()
        .await
        .map_err(|_| ApiError(StatusCode::SERVICE_UNAVAILABLE, "server busy".into()))?;

    let result =
        tokio::task::spawn_blocking(move || -> anyhow::Result<(ArchiveResponse, Vec<u8>)> {
            let tmp = tempfile::Builder::new().prefix("epublift_arc_").tempdir()?;
            // Keep the original name on the temp input so it lands in the manifest;
            // the output .eparc carries the (possibly transliterated) out_stem.
            let input_path = tmp.path().join(&src_name);
            let out_path = tmp.path().join(format!("{out_stem}.eparc"));
            std::fs::write(&input_path, &file_bytes)?;

            let stats = epublift::eparc::archive_epub(&input_path, &out_path)?;
            let out_bytes = std::fs::read(&out_path)?;

            let resp = ArchiveResponse {
                output_name: format!("{out_stem}.eparc"),
                original_size: stats.original_size,
                archive_size: stats.archive_size,
                saved_pct: stats.percent_saved(),
                compressed_entries: stats.compressed_entries,
                stored_entries: stats.stored_entries,
                download_token: String::new(),
            };
            Ok((resp, out_bytes))
        })
        .await
        .map_err(|_| ApiError(StatusCode::INTERNAL_SERVER_ERROR, "archive crashed".into()))?;

    let (mut resp, out_bytes) =
        result.map_err(|e| bad_request(format!("could not archive this EPUB: {e}")))?;

    resp.download_token = stash(
        &state,
        resp.output_name.clone(),
        out_bytes,
        "application/octet-stream",
    );
    Ok(Json(resp))
}

#[derive(Serialize)]
struct RestoreResponse {
    output_name: String,
    output_size: u64,
    entries: usize,
    /// Whether the book was re-optimized on the way out (vs. content-exact).
    modernized: bool,
    download_token: String,
}

/// Restore an uploaded `.eparc` back to a `.epub`. Content-exact by default; with
/// `modernize` it re-runs the optimizer (mirroring the CLI `restore --target`).
async fn restore(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<RestoreResponse>, ApiError> {
    if !state.limiter.allow(client_ip(&headers, peer)) {
        return Err(ApiError(
            StatusCode::TOO_MANY_REQUESTS,
            "Too many requests — please wait a moment and try again.".into(),
        ));
    }

    let (file_bytes, file_name, fields) = read_upload(&mut multipart).await?;
    let stem = file_stem_or(&file_name, "book");
    let modernize = field_on(&fields, "modernize");
    let kepub = field_on(&fields, "kepub");
    let wrapper_style_fixes = !field_off(&fields, "wrapper_style_fixes");
    let subset_fonts = field_on(&fields, "subset_fonts");
    // Restore re-targets to 3.3, so the image-format pill is keep | webp.
    let image_format = fields
        .get("image_format")
        .map(|s| s.trim())
        .unwrap_or("keep");
    let keep_images = image_format == "keep";
    let kepub_webp = kepub && !keep_images;
    let quality: u8 = fields
        .get("quality")
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(80);

    let _permit = state
        .convert_slots
        .acquire()
        .await
        .map_err(|_| ApiError(StatusCode::SERVICE_UNAVAILABLE, "server busy".into()))?;
    let image_workers = state.image_workers();

    let result =
        tokio::task::spawn_blocking(move || -> anyhow::Result<(RestoreResponse, Vec<u8>)> {
            let tmp = tempfile::Builder::new().prefix("epublift_res_").tempdir()?;
            let input_path = tmp.path().join(format!("{stem}.eparc"));
            std::fs::write(&input_path, &file_bytes)?;

            if !modernize {
                // Content-exact: hand back the original book, byte-for-byte.
                let out_path = tmp.path().join(format!("{stem}.epub"));
                let stats = epublift::eparc::restore_eparc(&input_path, &out_path)?;
                let out_bytes = std::fs::read(&out_path)?;
                let resp = RestoreResponse {
                    output_name: format!("{stem}.epub"),
                    output_size: stats.output_size,
                    entries: stats.entries,
                    modernized: false,
                    download_token: String::new(),
                };
                return Ok((resp, out_bytes));
            }

            // Modernize: restore content-exact into a temp file, then optimize it.
            let restored = tmp.path().join("restored.epub");
            epublift::eparc::restore_eparc(&input_path, &restored)?;

            let opts = Options {
                quality,
                ascii: false,
                target_version: EpubVersion::LATEST,
                image_strategy: if keep_images {
                    ImageStrategy::KeepOriginal
                } else {
                    ImageStrategy::WebP
                },
                image_policy: None,
                image_deadline: None,
                image_compression: epublift::ImageCompression::Balanced,
                cancel: None,
                image_progress: None,
                image_workers: Some(image_workers),
                kepub,
                kepub_webp,
                wrapper_style_fixes,
                subset_fonts,
                packaging: epublift::Packaging::Deflate,
                output: None,
            };
            // Name the output the way `convert` does, but based on the archive's
            // stem rather than the temp file.
            let name_basis = tmp.path().join(format!("{stem}.epub"));
            let out_path = epublift::default_output_path(&name_basis, &opts);
            let opts = Options {
                output: Some(out_path.clone()),
                ..opts
            };
            let report = epublift::convert(&restored, &opts, |_| {})?;
            let out_bytes = std::fs::read(&report.output_path)?;
            let resp = RestoreResponse {
                output_name: report.output_name.clone(),
                output_size: report.final_size,
                entries: report.image_metrics.len(),
                modernized: true,
                download_token: String::new(),
            };
            Ok((resp, out_bytes))
        })
        .await
        .map_err(|_| ApiError(StatusCode::INTERNAL_SERVER_ERROR, "restore crashed".into()))?;

    let (mut resp, out_bytes) =
        result.map_err(|e| bad_request(format!("could not restore this .eparc: {e}")))?;

    resp.download_token = stash(
        &state,
        resp.output_name.clone(),
        out_bytes,
        "application/epub+zip",
    );
    Ok(Json(resp))
}

// ---------------------------------------------------------------------------
// Metadata editor (read / enrich-by-ISBN / write)
// ---------------------------------------------------------------------------

/// A trimmed multipart field, or `None` if missing/blank.
fn nonempty(fields: &HashMap<String, String>, key: &str) -> Option<String> {
    fields
        .get(key)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Parse a newline-separated multivalue field (authors, subjects) into a list.
fn parse_lines(fields: &HashMap<String, String>, key: &str) -> Option<Vec<String>> {
    let items: Vec<String> = fields
        .get(key)
        .map(|s| {
            s.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    (!items.is_empty()).then_some(items)
}

fn too_many_requests() -> ApiError {
    ApiError(
        StatusCode::TOO_MANY_REQUESTS,
        "Too many requests — please wait a moment and try again.".into(),
    )
}

/// The form-facing JSON view of a book's metadata.
fn metadata_json(md: &epublift::meta::Metadata) -> serde_json::Value {
    let main_title = md
        .titles
        .iter()
        .find(|t| t.title_type.as_deref() != Some("subtitle"))
        .map(|t| t.value.clone());
    let subtitle = md
        .titles
        .iter()
        .find(|t| t.title_type.as_deref() == Some("subtitle"))
        .map(|t| t.value.clone());
    let isbn = md
        .identifiers
        .iter()
        .find_map(|i| {
            if i.scheme
                .as_deref()
                .is_some_and(|s| s.eq_ignore_ascii_case("isbn"))
            {
                Some(i.value.clone())
            } else {
                i.value.strip_prefix("urn:isbn:").map(str::to_string)
            }
        })
        .or_else(|| {
            md.source
                .as_ref()
                .and_then(|s| s.strip_prefix("urn:isbn:").map(str::to_string))
        });
    serde_json::json!({
        "epub_version": md.epub_version,
        "title": main_title,
        "subtitle": subtitle,
        "authors": md.creators.iter().map(|c| c.name.clone()).collect::<Vec<_>>(),
        "language": md.languages.first().cloned(),
        "publisher": md.publisher,
        "date": md.date,
        // Plain text for the form (many books hold HTML); `description_rich`
        // says an edit would drop italic, bold or links.
        "description": md.description.as_deref().map(epublift::description::to_plain),
        "description_rich": md.description.as_deref().is_some_and(epublift::description::has_formatting),
        "subjects": md.subjects,
        "series": md.series.as_ref().map(|s| serde_json::json!({"name": s.name, "position": s.position})),
        "isbn": isbn,
        "identifiers": md.identifiers.iter().map(|i| serde_json::json!({"value": i.value, "unique": i.unique})).collect::<Vec<_>>(),
    })
}

/// Write an uploaded EPUB's bytes to a temp file and read its current metadata.
/// The metadata and the declared cover of an uploaded EPUB, and whether its
/// fonts are obfuscated with a key from the unique identifier.
fn read_book_from_bytes(
    name: &str,
    bytes: &[u8],
) -> anyhow::Result<(
    epublift::meta::Metadata,
    Option<epublift::cover::CurrentCover>,
    bool,
)> {
    let tmp = tempfile::Builder::new().prefix("epublift_web_").tempdir()?;
    let path = tmp.path().join(if name.trim().is_empty() {
        "book.epub"
    } else {
        name
    });
    std::fs::write(&path, bytes)?;
    Ok((
        epublift::read_metadata(&path)?,
        epublift::read_cover(&path)?,
        epublift::fonts_obfuscated(&path)?,
    ))
}

fn read_metadata_from_bytes(name: &str, bytes: &[u8]) -> anyhow::Result<epublift::meta::Metadata> {
    let tmp = tempfile::Builder::new().prefix("epublift_web_").tempdir()?;
    let safe = if name.trim().is_empty() {
        "book.epub"
    } else {
        name
    };
    let path = tmp.path().join(safe);
    std::fs::write(&path, bytes)?;
    epublift::read_metadata(&path)
}

/// A `data:` URL for an image, for the form's cover previews.
fn data_url(media_type: &str, bytes: &[u8]) -> String {
    use base64::Engine;
    format!(
        "data:{media_type};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )
}

/// The book's current cover for the form: its size and a preview.
fn current_cover_json(c: Option<&epublift::cover::CurrentCover>) -> serde_json::Value {
    match c {
        None => serde_json::Value::Null,
        Some(c) => serde_json::json!({
            "width": c.width,
            "height": c.height,
            "media_type": c.media_type,
            "bytes": c.bytes.len(),
            "preview": epublift::cover::preview(c).map(|(mt, b)| data_url(&mt, &b)),
        }),
    }
}

/// Read the current metadata of an uploaded EPUB (to populate the editor form).
async fn meta_read(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>, ApiError> {
    if !state.limiter.allow(client_ip(&headers, peer)) {
        return Err(too_many_requests());
    }
    let (file_bytes, name, _fields) = read_upload(&mut multipart).await?;
    let (md, cover, fonts_obfuscated) =
        tokio::task::spawn_blocking(move || read_book_from_bytes(&name, &file_bytes))
            .await
            .map_err(|_| ApiError(StatusCode::INTERNAL_SERVER_ERROR, "crashed".into()))?
            .map_err(|e| bad_request(format!("could not read this EPUB: {e}")))?;
    let mut json = metadata_json(&md);
    json["cover"] = current_cover_json(cover.as_ref());
    json["fonts_obfuscated"] = fonts_obfuscated.into();
    Ok(Json(json))
}

/// Look up an ISBN on Open Library and return the language-aware suggestion.
async fn meta_enrich(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>, ApiError> {
    if !state.limiter.allow(client_ip(&headers, peer)) {
        return Err(too_many_requests());
    }
    let (file_bytes, name, fields) = read_upload(&mut multipart).await?;
    let isbn = nonempty(&fields, "isbn").ok_or_else(|| bad_request("please enter an ISBN"))?;
    // Only the check digit off: say which one, instead of a lookup that finds nothing.
    if epublift::unique_id::isbn_check_digit(&isbn).is_some() {
        return Err(bad_request(epublift::unique_id::not_an_isbn(&isbn)));
    }
    let provider = nonempty(&fields, "provider").unwrap_or_else(|| "openlibrary".to_string());
    let opts = epublift::enrich::EnrichOptions {
        lang_override: nonempty(&fields, "lang"),
        overwrite: field_on(&fields, "overwrite"),
        allow_foreign_meta: field_on(&fields, "allow_foreign_meta"),
        include_description: field_on(&fields, "include_description"),
        // The form offers the subjects one by one instead (`subjects_found`).
        include_subjects: false,
    };

    let _permit = state
        .convert_slots
        .acquire()
        .await
        .map_err(|_| ApiError(StatusCode::SERVICE_UNAVAILABLE, "server busy".into()))?;

    type Found = (
        epublift::enrich::EnrichPlan,
        Option<epublift::cover::CoverImage>,
        Vec<String>,
    );
    let (plan, found_cover, subjects_found) =
        tokio::task::spawn_blocking(move || -> anyhow::Result<Found> {
            let existing = read_metadata_from_bytes(&name, &file_bytes)?;
            let http = epublift::http::RustlsHttp::new()?;
            let fetched =
                epublift::enrich::fetch_isbn(&provider, &isbn, &http, opts.include_description)?;
            // The catalogue's cover, offered next to the book's own; a cover
            // that cannot be fetched or read is simply not offered.
            let cover = fetched
                .cover_url
                .as_deref()
                .and_then(|url| epublift::enrich::fetch_cover(url, &http).ok());
            // The subjects to offer: the cleaned list, minus what the book has.
            let have: Vec<String> = existing.subjects.iter().map(|s| s.to_lowercase()).collect();
            let subjects = fetched
                .subjects
                .iter()
                .filter(|s| !have.contains(&s.to_lowercase()))
                .cloned()
                .collect();
            Ok((
                epublift::enrich::plan_enrich(&existing, &fetched, &opts)?,
                cover,
                subjects,
            ))
        })
        .await
        .map_err(|_| ApiError(StatusCode::INTERNAL_SERVER_ERROR, "crashed".into()))?
        // `{e:#}` includes the anyhow cause chain (e.g. "… rate limited (HTTP 429) …").
        .map_err(|e| bad_request(format!("lookup failed: {e:#}")))?;

    // Structured applied/skipped/warnings so the front-end localizes the field
    // names and reasons (see app.js `applyEnrich`).
    use epublift::enrich::{SkipReason, Warning};
    let applied: Vec<_> = plan
        .applied
        .iter()
        .map(|a| serde_json::json!({"field": a.field, "value": a.value}))
        .collect();
    let skipped: Vec<_> = plan
        .skipped
        .iter()
        .map(|s| {
            let reason = match s.reason {
                SkipReason::AlreadySet => "present",
                SkipReason::LanguageMismatch => "lang",
                SkipReason::DescriptionOmitted => "omitted",
                SkipReason::NoSubtitleInEpub2 => "epub2",
                SkipReason::SubjectsOmitted => "pick",
            };
            serde_json::json!({"field": s.field, "reason": reason})
        })
        .collect();
    let warnings: Vec<_> = plan
        .warnings
        .iter()
        .map(|w| match w {
            Warning::EditionLanguageMismatch { edition, book } => {
                serde_json::json!({"type": "edition_lang", "edition": edition, "book": book})
            }
        })
        .collect();

    let u = &plan.update;
    Ok(Json(serde_json::json!({
        "book_lang": plan.book_lang,
        "applied": applied,
        "skipped": skipped,
        "warnings": warnings,
        "fields": {
            "title": u.title,
            "subtitle": u.subtitle,
            "authors": u.authors,
            "publisher": u.publisher,
            "date": u.date,
            "description": u.description.as_deref().map(epublift::description::to_plain),
            "subjects": u.subjects,
            "series": u.series.as_ref().map(|s| serde_json::json!({"name": s.name, "position": s.position})),
            "isbn": u.isbn,
        },
        "subjects_found": subjects_found,
        "cover": found_cover.map(|c| serde_json::json!({
            "width": c.width,
            "height": c.height,
            "data_url": data_url(c.format.media_type(), &c.bytes),
        })),
    })))
}

#[derive(Serialize)]
struct MetaWriteResponse {
    output_name: String,
    metadata: serde_json::Value,
    download_token: String,
}

/// Write the edited metadata into the uploaded EPUB and stash it for download.
async fn meta_write(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<MetaWriteResponse>, ApiError> {
    if !state.limiter.allow(client_ip(&headers, peer)) {
        return Err(too_many_requests());
    }
    use epublift::unique_id::UniqueIdentifier;

    let (file_bytes, raw_name, fields, cover) = read_upload_with_cover(&mut multipart).await?;
    let file_name = if raw_name.trim().is_empty() {
        "book.epub".to_string()
    } else {
        raw_name
    };
    let cover = cover
        .map(epublift::cover::CoverImage::from_bytes)
        .transpose()
        .map_err(|e| bad_request(format!("{e:#}")))?;

    let mut update = epublift::meta::MetadataUpdate {
        title: nonempty(&fields, "title"),
        subtitle: nonempty(&fields, "subtitle"),
        authors: parse_lines(&fields, "authors"),
        language: nonempty(&fields, "language"),
        publisher: nonempty(&fields, "publisher"),
        date: nonempty(&fields, "date"),
        description: nonempty(&fields, "description"),
        subjects: parse_lines(&fields, "subjects"),
        series: nonempty(&fields, "series").map(|s| epublift::meta::Series::parse(&s)),
        isbn: nonempty(&fields, "isbn"),
        // Not in this form yet: the book's own are kept.
        translators: None,
        editors: None,
        illustrators: None,
        author_sort: None,
        remove: Vec::new(),
        unique_identifier: match (
            nonempty(&fields, "unique_identifier"),
            field_on(&fields, "new_unique_identifier"),
        ) {
            (Some(_), true) => {
                return Err(bad_request(
                    "choose either an existing identifier or a new one",
                ));
            }
            (Some(value), false) => Some(UniqueIdentifier::Existing(value)),
            (None, true) => Some(UniqueIdentifier::New),
            (None, false) => None,
        },
    };
    if update.is_empty() && cover.is_none() {
        return Err(bad_request("nothing to save — fill in at least one field"));
    }

    let _permit = state
        .convert_slots
        .acquire()
        .await
        .map_err(|_| ApiError(StatusCode::SERVICE_UNAVAILABLE, "server busy".into()))?;

    let result =
        tokio::task::spawn_blocking(move || -> anyhow::Result<(MetaWriteResponse, Vec<u8>)> {
            let tmp = tempfile::Builder::new().prefix("epublift_web_").tempdir()?;
            let input = tmp.path().join(&file_name);
            std::fs::write(&input, &file_bytes)?;
            // The form shows the description as plain text: an unedited one
            // is left as the book has it (its formatting stays), an edited one
            // is written the book's way, HTML paragraphs or plain text.
            if let Some(edited) = update.description.take() {
                let orig = epublift::read_metadata(&input)?
                    .description
                    .unwrap_or_default();
                update.description = description_to_write(&orig, &edited);
            }
            let output = tmp.path().join("output.epub");
            let written =
                epublift::write_metadata_and_cover(&input, &update, cover.as_ref(), &output)?;
            let bytes = std::fs::read(&output)?;
            let resp = MetaWriteResponse {
                output_name: format!("{}_meta.epub", file_stem_or(&file_name, "book")),
                metadata: metadata_json(&written.metadata),
                download_token: String::new(),
            };
            Ok((resp, bytes))
        })
        .await
        .map_err(|_| ApiError(StatusCode::INTERNAL_SERVER_ERROR, "crashed".into()))?
        .map_err(|e| bad_request(format!("could not save metadata: {e}")))?;

    let (mut resp, out_bytes) = result;
    resp.download_token = stash(
        &state,
        resp.output_name.clone(),
        out_bytes,
        "application/epub+zip",
    );
    Ok(Json(resp))
}

/// What a save writes for the form's plain-text description `edited` in a
/// book whose description is `orig`: nothing when unedited (the book's
/// formatting stays), else HTML paragraphs or plain text, as the book had it.
fn description_to_write(orig: &str, edited: &str) -> Option<String> {
    (epublift::description::to_plain(orig).trim() != edited.trim())
        .then(|| epublift::description::for_book(orig, edited))
}

/// The file stem of an (untrusted) upload name, or a fallback if it has none.
fn file_stem_or(name: &str, fallback: &str) -> String {
    Path::new(name)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

/// Stream a converted EPUB by token, then drop it from memory (one-shot).
async fn download(State(state): State<Arc<AppState>>, UrlPath(token): UrlPath<String>) -> Response {
    let pending = {
        let mut map = state.pending.lock().unwrap();
        match map.remove(&token) {
            Some(p) if p.born.elapsed() < DOWNLOAD_TTL => Some(p),
            _ => None,
        }
    };

    match pending {
        Some(p) => {
            let safe = sanitize_filename(&p.name);
            (
                [
                    (header::CONTENT_TYPE, p.content_type.to_string()),
                    (
                        header::CONTENT_DISPOSITION,
                        format!("attachment; filename=\"{safe}\""),
                    ),
                ],
                p.bytes,
            )
                .into_response()
        }
        None => {
            tracing::warn!(
                "download token not found (expired after {}s, already used, or invalid): {token}",
                DOWNLOAD_TTL.as_secs()
            );
            (
                StatusCode::NOT_FOUND,
                "This download link has expired or was already used.",
            )
                .into_response()
        }
    }
}

/// ASCII-safe filename for the `Content-Disposition` header (no header
/// injection, no path separators). The browser uses the page's `download`
/// attribute for the actual saved name, so this is only a fallback.
fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, ' ' | '.' | '-' | '_' | '(' | ')') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "epublift-output.epub".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrong_isbn_check_digit_gets_its_own_code() {
        let msg = epublift::unique_id::not_an_isbn("9780140328722");
        assert_eq!(classify_error(&msg, StatusCode::BAD_REQUEST), "isbn_check");
        assert_eq!(
            classify_error("please enter an ISBN", StatusCode::BAD_REQUEST),
            "no_isbn"
        );
    }

    #[test]
    fn a_description_is_written_only_when_edited_and_the_books_way() {
        let html = "<p>One <i>two</i>.</p><p>Three</p>";
        // Unedited, as the form shows it: the book's own stays.
        assert_eq!(description_to_write(html, "One two.\n\nThree"), None);
        assert_eq!(description_to_write("Plain words", " Plain words "), None);
        // Edited: HTML paragraphs for an HTML book, plain text otherwise.
        assert_eq!(
            description_to_write(html, "One two.\n\nFour").as_deref(),
            Some("<p>One two.</p><p>Four</p>")
        );
        assert_eq!(
            description_to_write("Plain words", "New words ").as_deref(),
            Some("New words")
        );
        // A book without one gets the text as written.
        assert_eq!(description_to_write("", "Fresh").as_deref(), Some("Fresh"));
    }

    fn xff(values: &[&str]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for v in values {
            h.append("x-forwarded-for", v.parse().unwrap());
        }
        h
    }

    fn peer(ip: &str) -> SocketAddr {
        SocketAddr::new(ip.parse().unwrap(), 40000)
    }

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn behind_a_proxy_the_rightmost_entry_wins_over_a_forged_one() {
        // What Nginx Proxy Manager forwards when a client sends a forged header:
        // the client's value, then the address the proxy really saw.
        let h = xff(&["203.0.113.9, 198.51.100.7"]);
        assert_eq!(client_ip(&h, peer("172.18.0.2")), ip("198.51.100.7"));
        assert_eq!(client_ip(&h, peer("127.0.0.1")), ip("198.51.100.7"));
    }

    #[test]
    fn several_headers_are_read_as_one_list() {
        let h = xff(&["203.0.113.9", "198.51.100.7"]);
        assert_eq!(client_ip(&h, peer("10.0.0.5")), ip("198.51.100.7"));
    }

    #[test]
    fn a_public_peer_is_the_client_whatever_it_claims() {
        let h = xff(&["203.0.113.9"]);
        assert_eq!(client_ip(&h, peer("198.51.100.7")), ip("198.51.100.7"));
    }

    #[test]
    fn no_or_unreadable_header_falls_back_to_the_peer() {
        assert_eq!(
            client_ip(&HeaderMap::new(), peer("172.18.0.2")),
            ip("172.18.0.2")
        );
        let h = xff(&["unknown"]);
        assert_eq!(client_ip(&h, peer("172.18.0.2")), ip("172.18.0.2"));
        let h = xff(&["198.51.100.7, "]);
        assert_eq!(client_ip(&h, peer("172.18.0.2")), ip("198.51.100.7"));
    }

    #[test]
    fn ipv4_mapped_addresses_are_recognised() {
        let h = xff(&["198.51.100.7"]);
        assert_eq!(client_ip(&h, peer("::ffff:172.18.0.2")), ip("198.51.100.7"));
        assert_eq!(
            client_ip(&HeaderMap::new(), peer("::ffff:198.51.100.7")),
            ip("198.51.100.7")
        );
    }

    #[test]
    fn an_error_names_the_file_but_not_the_servers_folder() {
        let temp = std::path::Path::new("/tmp");
        for (msg, shown) in [
            (
                "failed to open PDF /tmp/epublift_web_mXhcwi/My book.pdf",
                "failed to open PDF My book.pdf",
            ),
            (
                "'/tmp/epublift_arc_a1/a.epub' -> '/tmp/epublift_arc_a1/a.eparc'",
                "'a.epub' -> 'a.eparc'",
            ),
            (
                "cannot write /tmp/epublift_res_Zz9: full",
                "cannot write : full",
            ),
            (
                "OEBPS/tmp/x.xhtml: not found",
                "OEBPS/tmp/x.xhtml: not found",
            ),
        ] {
            assert_eq!(without_work_dir(msg, temp), shown);
        }
    }

    #[test]
    fn log_dir_that_cannot_be_used_is_an_error_not_a_panic() {
        // A regular file in the way fails for any user, root included.
        let file = tempfile::NamedTempFile::new().unwrap();
        assert!(open_log_appender(file.path().to_str().unwrap()).is_err());
    }

    #[test]
    fn log_dir_is_created_and_keeps_the_file_name() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("logs");
        open_log_appender(dir.to_str().unwrap()).unwrap();
        let name = std::fs::read_dir(&dir)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .file_name();
        assert!(name.to_str().unwrap().starts_with("epublift-web.log."));
    }
}
