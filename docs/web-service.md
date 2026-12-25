# Self-hosting the web service (`epublift-web`)

ePubLift ships a small **web service**: drag-and-drop an EPUB in your browser and
choose a mode from the switcher at the top of the panel:

- **Optimize** — modernize to EPUB 3.3, keeping images as they are (pick
  *WebP* to re-encode them smaller), with an in-page audit report. Options:
  image format, image quality, ASCII filenames, Kobo `.kepub` output, and
  **Smaller fonts** (as [`--subset-fonts`](usage.md#fonts-cut-with---subset-fonts),
  off by default). A **Target
  version** selector also offers **EPUB 3.4** (experimental) — the draft spec's
  new **AVIF** and **JPEG XL** image formats; pick AVIF, JPEG XL, WebP, or
  keep original. AVIF is slow to encode: an AVIF encode still running
  90 seconds after the upload is stopped and that image, and every image
  after it, is encoded as WebP instead, so the request stays within the
  120-second limit. The web service encodes at imagoverto's `balanced` level;
  the slower `smaller` level is in the CLI (`--image-compression`) and the
  desktop app. The result then says how many
  images became WebP. A book's images are converted on several cores at
  once: all cores but two, shared among the conversions running.
  Under EPUB 3.3, *JPEG* turns a book's WebP, AVIF and JPEG XL images back
  into JPEG (PNG when lossless or transparent) and leaves its JPEG and PNG
  images alone, for readers that show neither new format; the book can grow.
  With Kobo `.kepub` output it gives a copy a stock Kobo shows.
  With Kobo `.kepub` output on, **Keep the book's styles on Kobo** (on by
  default, as [`--wrapper-style-fixes`](usage.md)) adds CSS so the book's own
  rules keep working inside Kobo's wrapper; off leaves the CSS as kepubify
  does. The form field is `wrapper_style_fixes`; a request without it gets
  the fixes.
- **Archive** — pack a book into a compact, **lossless** [`.eparc`](archiving.md)
  archive (solid Zstandard on text + fonts, media stored verbatim). Optional
  ASCII output name. An `.eparc` is an archive, not a readable e-book — keep it
  for storage and restore it when you want to read.
- **Restore** — turn an `.eparc` back into a working `.epub`. **Content-exact by
  default** (the original book, byte-for-byte per entry); flip on **Modernize**
  to re-run the optimizer on the way out (EPUB 3.3, images kept or WebP,
  `.kepub`, smaller fonts).
- **Metadata** — fix a book's [metadata](metadata.md): drop an `.epub` to load an
  editable form, optionally **Fetch** by ISBN from **Open Library** or **Google
  Books** to fill the gaps (**language-aware** — only the book's own language),
  then **Save & download**. Subjects the lookup finds are offered as tick boxes,
  none ticked (catalogue subjects come from many libraries, in their languages).
  The ISBN is written as a `dc:identifier` so Calibre /
  Apple Books recognize it. The **Cover** section keeps the book's cover, takes
  the one the ISBN lookup found on Open Library, or uploads your own JPEG/PNG
  ([Cover](metadata.md#cover)). The description is edited as plain text
  and written back the book's way ([rules](metadata.md)). The lookup runs server-side over a pure-Rust TLS
  client (no C). Google Books needs an API key for reliable use — see
  [Configuration](#configuration-env).
- **Validate** — check a book with [epubveri](validate.md), epubcheck's message
  IDs and all, **entirely in the browser** (WebAssembly; the book is never
  uploaded). A failing result offers **Fix these issues →**, which hands the
  file to Repair.
- **Repair** — fix what Validate finds with [epubsana](repair.md), also
  **entirely in the browser**: the page lists the proposed fixes with the safe
  ones ticked, you tick the ones that need a decision, and you download the
  repaired book. A fix that makes the book worse is undone automatically.
- **Create EPUB** from a PDF *(experimental)* — turn a [PDF into a reflowable EPUB](pdf-import.md):
  drop a `.pdf`, pick the book's language, convert. Works for PDFs that carry a
  text layer (born-digital books and already-searchable scans), including modern
  Type0/CID fonts. A scan without a text layer is read by OCR, up to 50 pages
  (Latin-script languages; the models are in the image, nothing is downloaded);
  a longer scan is refused before OCR starts, pointing to the CLI.
- **Create EPUB** from Markdown *(experimental)* — turn [Markdown into a reflowable
  EPUB](markdown-import.md): drop a single `.md`, or a **`.zip`** of a whole
  book. Every `.md` in the zip becomes a chapter (in filename order), referenced
  images are embedded, and a `cover.png` / `cover.jpg` is used as the cover
  (re-encoded to WebP when smaller). Fully offline — no API, no network.

It's powered by the same pure-Rust core, and every upload is processed **in memory
and deleted immediately** — nothing is ever stored or logged, in any mode. The
interface is available in **20 languages**, auto-detecting your browser language
with a switcher in the top-right.

> 💡 A hosted instance runs at **<https://epublift.veripublica.org>**.

## Run with Docker

A hardened, multi-arch (amd64 + arm64) image is published to the GitHub Container
Registry on every release:

```bash
docker run -d --name epublift-web \
  -p 127.0.0.1:8080:8080 \
  ghcr.io/epublift/epublift-web:latest
```

Then open <http://127.0.0.1:8080>. Pin a specific version with a tag instead of
`latest`, e.g. `ghcr.io/epublift/epublift-web:1.49.1`. The image is a static musl
binary on Alpine, runs as a non-root user, and is about 23 MB.

To see what a running instance is, ask it — the page footer shows the same
(`web 1.49.1 · cli 7.7.1 · @…`):

```bash
curl -s http://127.0.0.1:8080/version
# {"version":"1.49.1","engine":"7.7.1","epubveri":"0.61.0","commit":"…"}
```

`version` is the web release; `engine` is the epublift library it runs — the
same code as that CLI release; `epubveri` is the validator linked in.

## Run with Docker Compose (recommended)

The repo's [`docker-compose.yml`](../docker-compose.yml) adds the full hardening
profile — read-only root filesystem, all Linux capabilities dropped,
`no-new-privileges`, memory/PID limits, and a `tmpfs` for the only writable path:

```bash
docker compose up -d
```

## Configuration (`.env`)

Optional settings are read from a **`.env`** file next to `docker-compose.yml` —
Docker Compose loads it automatically, so there's no `export` and no editing the
compose file. Copy the template and fill in what you need:

```bash
cp .env.example .env      # then edit .env
docker compose up -d
```

| Variable | Purpose |
| :--- | :--- |
| `GOOGLE_BOOKS_API_KEY` | A [Google Books API key](https://console.cloud.google.com/) for the **Metadata** editor's ISBN enrichment when you pick the *Google Books* provider. Anonymous requests share a small daily quota (HTTP 429 when exhausted); a key raises it. **Optional** — leave it blank to use Open Library only (the default provider needs no key). |
| `MISTRAL_API_KEY` | A [Mistral API key](https://console.mistral.ai/) that enables the **[EXPERIMENTAL] Smart Import** mode (AI OCR: PDF → EPUB, including scans/photos). **Optional** — leave it blank and Smart Import stays switched off (the UI shows an "add an API key" notice). The key stays on the server and is never sent to browsers; with it set, uploaded PDFs are sent to Mistral for OCR and **this key pays for the calls**. See [Smart Import](smart-import.md). |
| `EPUBLIFT_LOG_DIR` | Directory for the rolling **WARN+** log file (default `logs/`). The service always logs to stdout too (`docker logs`). In Docker the container's working dir isn't writable, so to keep file logs point this at a mounted directory (e.g. `EPUBLIFT_LOG_DIR=/logs` with a `./logs:/logs` volume) that uid 10001, the image's user, can write. If the directory can't be created or written, it falls back to stdout only, with a warning when you set this variable. |
| `RUST_LOG` | Log verbosity, e.g. `RUST_LOG=epublift_web=debug,tower_http=debug` (default `epublift_web=info,tower_http=warn`). |

Your real `.env` is git-ignored, so your key stays private.

No API keys or uploaded content are ever logged.

## Put it behind a reverse proxy (TLS)

The service speaks plain HTTP on port `8080` and binds to localhost, so terminate
TLS with a reverse proxy (Nginx Proxy Manager, Caddy, Traefik, …) in front of it.
One required setting: raise the proxy's max request-body size to match the
service's **50 MiB** upload limit — otherwise large uploads are rejected at the
proxy with `413`. For Nginx (and Nginx Proxy Manager's *Advanced* tab):

```nginx
client_max_body_size 50M;
```

The proxy must add the real client address to `X-Forwarded-For`. Nginx Proxy
Manager, Caddy and Traefik all do by default. The service reads only the
rightmost entry, and only when the connection comes from a loopback or
private-network address, so a client can't choose its own rate-limit bucket by
sending the header itself. One consequence: anything that can reach the
container directly from a private address (another container on its network, or
the host) is trusted to set that header, which is why the default compose file
publishes the port on `127.0.0.1` only.

If your proxy **also runs as a container**, it can't reach the host's
`127.0.0.1:8080`. Put both on a shared Docker network and point the proxy at the
service by name — `http://epublift-web:8080` (the container's internal port
`8080`, regardless of how the host port is published).

## Security & privacy

The endpoint is public and the source is open, so these limits are the real
defense — not obscurity:

*   **No retention** — each request is converted in a temp dir wiped on success *or* error; no upload is stored or logged.
*   **Strict Content-Security-Policy** (`default-src 'none'`) plus `X-Frame-Options`, `X-Content-Type-Options`, and locked-down CORS on every response.
*   **Abuse limits** — a 50 MiB body cap, a request timeout, per-IP rate limiting, and a concurrency cap that keeps latency predictable. The IP is the connecting address, except when that address is loopback or a private network (the reverse proxy in the setups above): then it is the **rightmost** `X-Forwarded-For` entry, the address the proxy itself saw. Entries to its left come from the client and are never trusted.
*   **Input hardening** (shared with the CLI) — zip-bomb (uncompressed-size + entry-count caps), image decode-bomb (dimension/allocation limits), and XML guards: every package document, NCX and `container.xml` is checked by epubveri's `xmlguard` before it is parsed, so a document nested deep enough to overflow the parser's stack (which would abort the whole server), or one with thousands of attributes on an element, is declined with an ordinary error.
*   **Optional egress-blocking** — conversion, archiving and validation never make outbound connections; only ISBN enrichment (Open Library / Google Books) and Smart Import (when configured) do. So `docker-compose.yml` documents how to run it on an `internal` Docker network with no route to the internet at all, at the cost of those two features.

*   **Report a problem** (footer) shows a box for the user's note and the whole text that goes with it: the page's version and commit, the browser's user agent, page and browser language, window size, the mode and options chosen, the picked book's size and type (its name only when the user ticks the box), Validate's finding codes, and the errors the page showed since it opened (the last ten, kept in the page only). The page sends nothing: **Open on GitHub** opens a pre-filled public issue in a new tab, **Copy** copies the text.

> **AGPL-3.0 note:** if you run a **modified** copy of this service over a network, §13 requires you to offer your modified source to its users. The page carries a visible **Source** link to satisfy this.
