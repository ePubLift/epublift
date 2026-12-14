// Front-end logic for epublift-web. Served at /app.js as a same-origin script so
// the Content-Security-Policy can use `script-src 'self'` (no inline scripts).
// Safe translation lookup — falls back to the key if i18n.js hasn't loaded.
const T = (key) => (window.i18n && window.i18n.t) ? window.i18n.t(key) : key;
// Fill {name} placeholders in a translated template.
const fill = (key, vars) => T(key).replace(/\{(\w+)\}/g, (_, k) => (k in vars ? vars[k] : '{' + k + '}'));

const q = document.getElementById('quality');
const qval = document.getElementById('qval');
const setFill = () => {
  qval.textContent = q.value;
  q.style.setProperty('--p', ((q.value - 1) / 99 * 100) + '%');
};
q.addEventListener('input', setFill); setFill();

const drop = document.getElementById('drop');
const file = document.getElementById('file');
const chip = document.getElementById('chip');
const chipname = document.getElementById('chipname');
const result = document.getElementById('result');
const outname = document.getElementById('outname');
const ascii = document.getElementById('ascii');
const subset = document.getElementById('subset');
const kepub = document.getElementById('kepub');
const kepubDesc = document.getElementById('kepubDesc');
const wsf = document.getElementById('wsf');
const modernize = document.getElementById('modernize');
const go = document.getElementById('go');

const dropTitle = document.getElementById('dropTitle');
const optsH = document.getElementById('optsH');
const ctaLabel = document.getElementById('ctaLabel');
const resReady = document.getElementById('resReady');
const resultSub = document.getElementById('resultSub');
const modeswitch = document.getElementById('modeswitch');

let selectedFile = null;

// EPUB target version (Optimize) + the experimental 3.4 image-format choice.
const verpills = document.getElementById('verpills');
const imgfmtpills = document.getElementById('imgfmtpills');
const ver34note = document.getElementById('ver34note');
let ver = '3.3';
let imgfmt = 'keep';

// Per-mode configuration: which file type, which i18n keys, which endpoint.
const MODE_CFG = {
  optimize: { accept: '.epub',  dropKey: 'drop_title',       hKey: 'opt_h',         ctaKey: 'cta',         workKey: 'cta_working',         readyKey: 'res_ready',         endpoint: '/convert' },
  archive:  { accept: '.epub',  dropKey: 'drop_title',       hKey: 'opt_h_archive', ctaKey: 'cta_archive', workKey: 'cta_working_archive', readyKey: 'res_ready_archive', endpoint: '/archive' },
  restore:  { accept: '.eparc', dropKey: 'drop_title_eparc', hKey: 'opt_h_restore', ctaKey: 'cta_restore', workKey: 'cta_working_restore', readyKey: 'res_ready_restore', endpoint: '/restore' },
  import:   { accept: '.pdf,.md,.markdown,.zip', dropKey: 'drop_title_pdf', hKey: 'opt_h_import', ctaKey: 'cta_import', workKey: 'cta_working_import', readyKey: 'res_ready_import', endpoint: '/import' },
  smart:    { accept: '.pdf', dropKey: 'drop_title_smart', hKey: 'opt_h_import', ctaKey: 'cta_import', workKey: 'cta_working_import', readyKey: 'res_ready_import', endpoint: '/smart-import' },
  metadata: { accept: '.epub',  dropKey: 'drop_title' },
  // Validate runs entirely client-side (WASM) — no endpoint, no upload.
  validate: { accept: '.epub',  dropKey: 'drop_title', hKey: 'opt_h_validate', ctaKey: 'cta_validate', workKey: 'cta_working_validate' },
  // Repair also runs client-side (epubsana's WASM build) — no upload.
  repair:   { accept: '.epub',  dropKey: 'drop_title', hKey: 'opt_h_repair', ctaKey: 'cta_repair', workKey: 'cta_working_repair' },
};
const importLang = document.getElementById('importLang');
// Smart Import (AI OCR) elements + capability flag (set from /config on load).
const smartProvider = document.getElementById('smartProvider');
const smartLang = document.getElementById('smartLang');
const smartDisabledEl = document.getElementById('smartDisabled');
const smartEnabledEl = document.getElementById('smartEnabled');
let smartEnabled = false;
let ocrMaxPages = 50; // replaced from /config on load

// Metadata editor elements.
const ctaRow = document.getElementById('ctaRow');
const metaForm = document.getElementById('metaForm');
const mStatus = document.getElementById('m_status');
const mDone = document.getElementById('m_done');
const mFetch = document.getElementById('m_fetch');
const mSave = document.getElementById('m_save');
const valFixBtn = document.getElementById('valFixBtn');
let mode = 'optimize';

['dragenter','dragover'].forEach(e => drop.addEventListener(e, ev => { ev.preventDefault(); drop.classList.add('drag'); }));
['dragleave','drop'].forEach(e => drop.addEventListener(e, ev => { ev.preventDefault(); drop.classList.remove('drag'); }));
drop.addEventListener('drop', ev => { const f = ev.dataTransfer.files[0]; if (f) pickFile(f); });
file.addEventListener('change', () => { if (file.files[0]) pickFile(file.files[0]); });

function pickFile(f){
  // A dropped file skips the picker's `accept` filter: check it here, before
  // anything is uploaded.
  const accept = MODE_CFG[mode].accept.split(',');
  const name = f.name.toLowerCase();
  if (!accept.some(ext => name.endsWith(ext))){
    alertErr(fill('err_wrong_type', { types: accept.join(' ') }));
    return;
  }
  selectedFile = f; chipname.textContent = f.name; chip.classList.add('show');
  if (mode === 'metadata') loadMetadata(f);
}
function fmtBytes(n){ if (n >= 1048576) return (n/1048576).toFixed(2)+' MB'; if (n >= 1024) return (n/1024).toFixed(1)+' KB'; return n+' B'; }

// ---- mode switching ----------------------------------------------------------
function applyMode(m){
  mode = m;
  const cfg = MODE_CFG[m];

  modeswitch.querySelectorAll('.mode').forEach(b => {
    const on = b.dataset.mode === m;
    b.classList.toggle('on', on);
    b.setAttribute('aria-selected', on ? 'true' : 'false');
  });

  file.setAttribute('accept', cfg.accept);
  // Update the i18n keys on the dynamic labels so they also survive a language
  // switch, then render them immediately for the current language.
  dropTitle.setAttribute('data-i18n-html', cfg.dropKey); dropTitle.innerHTML = T(cfg.dropKey);

  // The metadata editor has its own form + save button, so it hides the generic
  // options header and the global "go" CTA.
  const isMeta = m === 'metadata';
  // Smart Import hides the upload CTA until a provider key is configured.
  const smartLocked = (m === 'smart') && !smartEnabled;
  ctaRow.classList.toggle('hide', isMeta || smartLocked);
  optsH.classList.toggle('hide', isMeta);
  if (!isMeta) {
    optsH.setAttribute('data-i18n', cfg.hKey);      optsH.textContent = T(cfg.hKey);
    ctaLabel.setAttribute('data-i18n', cfg.ctaKey); ctaLabel.textContent = T(cfg.ctaKey);
  }
  // Reset the metadata form (it re-reveals once a file is read).
  metaForm.classList.add('hide'); mDone.classList.add('hide');
  mStatus.textContent = ''; mStatus.classList.remove('warn');

  updateOptionVisibility();
  localizeBookLangs();

  // A file picked for one type rarely fits another (.epub vs .eparc) — start fresh.
  selectedFile = null; file.value = ''; chip.classList.remove('show');
  result.classList.remove('show');
}

// Show only the option rows that belong to the current mode. Rows tagged data-mz
// are the optimizer controls reused by Restore — only shown there when
// "Modernize" is on. (Kept separate from applyMode so toggling Modernize doesn't
// reset the already-dropped file.)
function updateOptionVisibility(){
  document.querySelectorAll('.opts [data-modes]').forEach(el => {
    const modes = el.getAttribute('data-modes').split(/\s+/);
    let show = modes.includes(mode);
    if (show && mode === 'restore' && el.hasAttribute('data-mz')) show = modernize.checked;
    // Version-specific controls (Optimize only): a data-ver gate.
    if (show && mode === 'optimize' && el.dataset.ver) show = el.dataset.ver === ver;
    // Kobo sub-options show only while Kobo output is on.
    if (show && el.hasAttribute('data-kepub')) show = kepub.checked;
    el.classList.toggle('hide', !show);
  });
  // The 3.4 explainer shows only when Optimize + 3.4 is selected.
  if (ver34note) ver34note.classList.toggle('hide', !(mode === 'optimize' && ver === '3.4'));
  // Smart Import: show the "add an API key" notice or the provider controls.
  if (smartDisabledEl) smartDisabledEl.classList.toggle('hide', smartEnabled);
  if (smartEnabledEl) smartEnabledEl.classList.toggle('hide', !smartEnabled);
}

modeswitch.querySelectorAll('.mode').forEach(b => {
  b.addEventListener('click', () => applyMode(b.dataset.mode));
});
modernize.addEventListener('change', () => { if (mode === 'restore') updateOptionVisibility(); });
kepub.addEventListener('change', updateOptionVisibility);

// Target version pills (Optimize).
if (verpills) verpills.querySelectorAll('.pill').forEach(p => {
  p.addEventListener('click', () => {
    ver = p.dataset.ver;
    verpills.querySelectorAll('.pill').forEach(x => x.classList.toggle('on', x === p));
    updateOptionVisibility();
    // Snap the image format to the new version's default (3.3 → Keep original,
    // 3.4 → JPEG XL: asking for 3.4 is asking for its image formats); the JPEG
    // XL and AVIF pills don't exist on 3.3, nor the JPEG one on 3.4.
    setImgfmt(ver === '3.4' ? 'jxl' : 'keep', false);
    renderKepubDesc(); // filename in the .kepub note follows the version
  });
});

// The .kepub description names the output file with the selected version
// (_v3.3 / _v3.4), so re-render it on version and language changes.
function renderKepubDesc() {
  if (kepubDesc) kepubDesc.innerHTML = fill('kepub_desc', { ver });
}

// Image-format pills (Keep original / WebP / JPEG / JPEG XL / AVIF).
function setImgfmt(fmt, locked) {
  imgfmt = fmt;
  if (!imgfmtpills) return;
  imgfmtpills.querySelectorAll('.pill').forEach(x => {
    x.classList.toggle('on', x.dataset.fmt === fmt);
    x.classList.toggle('locked', locked);
  });
}
if (imgfmtpills) imgfmtpills.querySelectorAll('.pill').forEach(p => {
  p.addEventListener('click', () => {
    if (p.classList.contains('locked')) return;
    setImgfmt(p.dataset.fmt, false);
  });
});

// ---- submit ------------------------------------------------------------------
go.addEventListener('click', async () => {
  if (!selectedFile){ drop.classList.add('drag'); setTimeout(()=>drop.classList.remove('drag'),350); return; }
  const cfg = MODE_CFG[mode];
  // Swap only the label text (not go.innerHTML) so the #ctaLabel element — and
  // its later per-mode updates — survive; keep the icon intact.
  const prev = ctaLabel.textContent;
  go.disabled = true; go.style.opacity = .7; ctaLabel.textContent = T(cfg.workKey);
  try {
    // Validate is fully client-side: load the WASM validator and run it here —
    // the file never leaves the browser (no fetch, no upload).
    if (mode === 'validate') {
      await runValidate();
      return;
    }
    // Repair is client-side too: plan the fixes in the browser and show them.
    if (mode === 'repair') {
      await runRepairPlan();
      return;
    }
    const fd = new FormData();
    fd.append('file', selectedFile);
    if (mode === 'optimize'){
      fd.append('quality', q.value);
      fd.append('ascii', ascii.checked ? 'true' : 'false');
      fd.append('kepub', kepub.checked ? 'true' : 'false');
      fd.append('wrapper_style_fixes', wsf.checked ? 'true' : 'false');
      fd.append('subset_fonts', subset.checked ? 'true' : 'false');
      fd.append('target', ver);
      // The image-format pill drives everything (keep | webp | jpeg | jxl | avif);
      // the backend maps it for both versions.
      fd.append('image_format', imgfmt);
    } else if (mode === 'archive'){
      fd.append('ascii', ascii.checked ? 'true' : 'false');
    } else if (mode === 'restore'){
      fd.append('modernize', modernize.checked ? 'true' : 'false');
      if (modernize.checked){
        fd.append('quality', q.value);
        fd.append('kepub', kepub.checked ? 'true' : 'false');
        fd.append('wrapper_style_fixes', wsf.checked ? 'true' : 'false');
        fd.append('subset_fonts', subset.checked ? 'true' : 'false');
        fd.append('image_format', imgfmt);
      }
    } else if (mode === 'import'){
      if (importLang) fd.append('language', importLang.value);
    } else if (mode === 'smart'){
      if (smartProvider) fd.append('provider', smartProvider.value);
      if (smartLang) fd.append('language', smartLang.value);
    }
    // archive sends only the file.
    const res = await fetch(cfg.endpoint, { method:'POST', body: fd });
    if (!res.ok) throw new Error(await errMsg(res));
    const data = await res.json();
    renderResult(mode, data);
  } catch (err) {
    alertErr(err.message || T('err_generic'));
  } finally {
    go.disabled = false; go.style.opacity = 1; ctaLabel.textContent = prev;
  }
});

// ---- result rendering --------------------------------------------------------
const labBefore = document.getElementById('labBefore');
const labAfter  = document.getElementById('labAfter');
const labSaved  = document.getElementById('labSaved');

// Show only the result sections that belong to this mode.
function applyResultVisibility(m){
  document.querySelectorAll('[data-result-modes]').forEach(el => {
    el.classList.toggle('hide', !el.getAttribute('data-result-modes').split(/\s+/).includes(m));
  });
}

// Set a stat label's i18n key + text so it also survives a language switch.
function setLabel(el, key){ el.setAttribute('data-i18n', key); el.textContent = T(key); }

function fillStats(beforeBytes, afterBytes, savedPct){
  document.getElementById('sBefore').textContent = fmtBytes(beforeBytes);
  document.getElementById('sAfter').textContent  = fmtBytes(afterBytes);
  // A grown file (an .eparc can outgrow its EPUB) is said as such, never as a
  // negative saving.
  const grew = afterBytes > beforeBytes;
  const sSaved = document.getElementById('sSaved');
  if (grew) setLabel(labSaved, 'stat_grew');
  sSaved.classList.toggle('save', !grew);
  sSaved.textContent = grew
    ? '+' + ((afterBytes / beforeBytes - 1) * 100).toFixed(1) + '%'
    : Math.round(savedPct) + '%';
  const frac = beforeBytes > 0 ? Math.max(4, Math.min(100, afterBytes / beforeBytes * 100)) : 100;
  document.getElementById('sBar').style.width = frac + '%';
}

function renderResult(m, data){
  outname.textContent = data.output_name;
  resReady.setAttribute('data-i18n', MODE_CFG[m].readyKey);
  resReady.textContent = T(MODE_CFG[m].readyKey);

  const dl = document.getElementById('dl');
  // Restore the shared result-top after a Validate run may have altered it.
  dl.classList.remove('hide');
  resReady.style.color = '';
  const badge = document.querySelector('.result-top .badge');
  if (badge) badge.style.display = '';
  dl.href = '/download/' + encodeURIComponent(data.download_token);
  dl.download = data.output_name;

  applyResultVisibility(m);
  resultSub.hidden = (m === 'optimize');

  if (m === 'optimize'){
    setLabel(labBefore, 'stat_before'); setLabel(labAfter, 'stat_after'); setLabel(labSaved, 'stat_saved');
    fillStats(data.original_size, data.final_size, data.saved_pct);
    renderImageReport(data);
    // AVIF images that would have run past the time limit went to WebP.
    if (data.avif_fallbacks > 0){
      resultSub.textContent = fill('avif_fallback', { n: data.avif_fallbacks });
      resultSub.hidden = false;
    }
  } else if (m === 'archive'){
    setLabel(labBefore, 'stat_original'); setLabel(labAfter, 'stat_archive'); setLabel(labSaved, 'stat_saved');
    fillStats(data.original_size, data.archive_size, data.saved_pct);
    resultSub.innerHTML = fill('sub_archive', {
      c: '<b>' + data.compressed_entries + '</b>',
      s: '<b>' + data.stored_entries + '</b>',
    });
  } else if (m === 'import' || m === 'smart'){
    // Markdown imports report images; PDF imports report paragraphs.
    if (data.kind === 'markdown'){
      resultSub.innerHTML = fill('sub_import_md', {
        c: '<b>' + data.chapters + '</b>',
        i: '<b>' + data.images + '</b>',
        size: '<b>' + fmtBytes(data.final_size) + '</b>',
      });
    } else {
      resultSub.innerHTML = fill('sub_import', {
        c: '<b>' + data.chapters + '</b>',
        p: '<b>' + data.paragraphs + '</b>',
        size: '<b>' + fmtBytes(data.final_size) + '</b>',
      });
    }
    renderImportNotes(data);
  } else if (m === 'restore'){
    const sizeStr = '<b>' + fmtBytes(data.output_size) + '</b>';
    const key = data.modernized ? 'sub_restore_modernized' : 'sub_restore_exact';
    resultSub.innerHTML = fill(key, { n: '<b>' + data.entries + '</b>', size: sizeStr });
  }

  result.classList.remove('show'); void result.offsetWidth; result.classList.add('show');
  result.scrollIntoView({ behavior:'smooth', block:'center' });
}

// What a PDF import says beyond its counts: read by OCR, a language OCR
// cannot read, and the pages not read. Text only (textContent), one per line.
const IMPORT_PAGE_KEYS = {
  ocr_failed: 'imp_ocr_failed',
  undecodable_images: 'imp_undecodable',
  image_not_read: 'imp_image_not_read',
};
function pageList(pages){
  const shown = pages.slice(0, 20).join(', ');
  return pages.length > 20 ? fill('imp_pages_more', { p: shown, n: pages.length - 20 }) : shown;
}
function renderImportNotes(data){
  const note = text => {
    const div = document.createElement('div');
    div.className = 'imp-note';
    div.textContent = text;
    resultSub.appendChild(div);
  };
  if (data.ocr) note(T('imp_by_ocr'));
  if (data.ocr_misreads_language) note(T('imp_ocr_language'));
  for (const u of (data.unread_pages || [])){
    const key = IMPORT_PAGE_KEYS[u.problem];
    if (key) note(fill(key, { p: pageList(u.pages) }));
  }
}

// ---- validate (client-side WASM) ---------------------------------------------
// The epubveri validator is a ~2 MB WASM module; load it lazily the first time
// the user validates, then cache it. Dynamic import of a same-origin module is
// allowed under `script-src 'self'`; WASM compilation needs `'wasm-unsafe-eval'`
// (both set in the CSP — see the server's main.rs).
let _epubveri = null;
async function loadEpubveri(){
  if (_epubveri) return _epubveri;
  const mod = await import('/vendor/epubveri.js');
  await mod.default(); // our loader's init(): fetch + instantiate the .wasm (see vendor/VENDOR.md)
  _epubveri = mod;
  return mod;
}

async function runValidate(){
  const mod = await loadEpubveri();
  const bytes = new Uint8Array(await selectedFile.arrayBuffer());
  const report = mod.validate(bytes, undefined); // profile: default (base EPUB 3)
  renderValidate(report, selectedFile.name);
  // The validator that actually ran in this browser, e.g. "epubveri 0.17.5+ec09da4".
  document.getElementById('valEngine').textContent = 'epubveri ' + mod.version();
}

function renderValidate(report, filename){
  // The engine returns the veripublica envelope's `inputs[i]` shape: a `status`
  // verdict, a `summary` of counts, and `items` (not `messages`). Bytes in memory
  // are always readable, so "error" (unprocessable) never reaches us here — only
  // "ok" or "problems".
  const ok = report.status === 'ok';
  outname.textContent = filename;
  // No download for a validation run: hide the button, repurpose the headline
  // and badge to carry the pass/fail verdict.
  const dl = document.getElementById('dl');
  dl.classList.add('hide');
  resReady.removeAttribute('data-i18n'); // verdict is set directly, not a static key
  resReady.textContent = (ok ? '✓ ' : '✗ ') + T(ok ? 'val_valid' : 'val_invalid');
  resReady.style.color = ok ? '' : '#b4540a';
  const badge = document.querySelector('.result-top .badge');
  if (badge) badge.style.display = ok ? '' : 'none'; // a green check would contradict a fail
  // Only a failing verdict gets a "fix these issues" hand-off to Repair.
  if (valFixBtn) valFixBtn.classList.toggle('hide', ok);

  applyResultVisibility('validate');
  resultSub.hidden = true;

  // Name fatals only when there are any: a fatal stops processing and is counted
  // apart from errors, so a book killed by a corrupt container would otherwise
  // report "0 error(s), 0 warning(s)" — a failure that names nothing. (The
  // summary keys are singular — `fatal`, `error`, `warning` — and always present.)
  const fatals = report.summary.fatal;
  rpState.findings = {};
  for (const m of report.items) rpState.findings[m.code] = (rpState.findings[m.code] || 0) + 1;
  const counts = { e: report.summary.error, w: report.summary.warning, n: report.items.length };
  document.getElementById('valCounts').textContent = fatals > 0
    ? fill('val_counts_fatal', { f: fatals, ...counts })
    : fill('val_counts', counts);

  const table = document.getElementById('valTable');
  const clean = document.getElementById('valClean');
  const tbody = document.getElementById('valTbody');
  tbody.textContent = '';
  if (report.items.length === 0){
    table.hidden = true; clean.classList.remove('hide');
  } else {
    clean.classList.add('hide'); table.hidden = false;
    for (const m of report.items){
      const tr = document.createElement('tr');
      // Colour class is the engine's lowercase severity written straight through
      // (fatal|error|warning|info|usage); the visible label is localized (e.g.
      // "HATA", "エラー").
      const sev = document.createElement('td'); sev.className = 'sev ' + m.severity;
      sev.textContent = T('val_sev_' + m.severity);
      const id = document.createElement('td'); id.className = 'vid';
      const c = document.createElement('code'); c.style.fontFamily = 'inherit'; c.textContent = m.code; id.appendChild(c);
      const txt = document.createElement('td'); txt.textContent = m.message;
      // Show epubveri's exact source spot when it pinned one — `file.xhtml:12:5`,
      // mirroring the CLI's diagnostic-style location (a bare path when there's
      // a location but no position, empty when there's neither).
      const loc = document.createElement('td'); loc.className = 'vloc';
      loc.textContent = m.position
        ? `${m.location || ''}:${m.position.line}:${m.position.column}`
        : (m.location || '');
      tr.append(sev, id, txt, loc);
      tbody.appendChild(tr);
    }
  }

  result.classList.remove('show'); void result.offsetWidth; result.classList.add('show');
  result.scrollIntoView({ behavior:'smooth', block:'center' });
}

// ---- repair (client-side WASM) -----------------------------------------------
// epubsana's WASM build (~3 MB, with its own copy of epubveri) is loaded lazily
// like the validator. A `Session` holds the book in memory: `plan()` lists the
// fixes, `repair(approved)` runs the core repair the CLI runs — applying the
// approved fixes, undoing any that makes the book worse — and `result_bytes()`
// is the repaired book. Nothing is uploaded.
let _epubsana = null;
async function loadEpubsana(){
  if (_epubsana) return _epubsana;
  const mod = await import('/vendor/epubsana.js');
  await mod.default(); // our loader's init(): fetch + instantiate the .wasm (see vendor/VENDOR.md)
  _epubsana = mod;
  return mod;
}

const repResult = document.getElementById('repResult');
const repCounts = document.getElementById('repCounts');
const repMsg = document.getElementById('repMsg');
const repTools = document.getElementById('repTools');
const repList = document.getElementById('repList');
const repApply = document.getElementById('repApply');
const repRevealed = document.getElementById('repRevealed');
const repAgain = document.getElementById('repAgain');

// One repair run: the live Session, its plan, the fixes ticked, the counts the
// book started with (kept across "find more fixes" rounds), the last report.
let rep = null;
let repUrl = null; // object URL of the repaired book, revoked when replaced

function repairOutputName(name){ return name.replace(/\.epub$/i, '') + '_repaired.epub'; }

async function runRepairPlan(){
  const mod = await loadEpubsana();
  const bytes = new Uint8Array(await selectedFile.arrayBuffer());
  startRepairRound(mod, bytes, selectedFile.name, null);
}

// Load bytes into a fresh Session and show its plan. `first` carries the
// counts of the book as dropped, so a later round still reports from there.
function startRepairRound(mod, bytes, name, first){
  if (rep && rep.session) rep.session.free();
  const session = mod.Session.load(bytes);
  const plan = session.plan();
  rep = {
    mod, session, plan, name, report: null,
    ticked: new Set(plan.fixes.filter(f => f.tier === 'AutoSafe').map(f => f.index)),
    first: first || { fatals: plan.fatals_before, errors: plan.errors_before, warnings: plan.warnings_before },
    round: first ? (first.round + 1) : 1,
  };
  rep.first.round = rep.round;
  renderRepair();
  result.classList.remove('show'); void result.offsetWidth; result.classList.add('show');
  result.scrollIntoView({ behavior:'smooth', block:'center' });
}

// Render the current stage — the plan (checkboxes) or the outcome — and the
// shared result frame. Re-callable on a language change.
function renderRepair(){
  if (!rep) return;
  const { plan, report } = rep;
  outname.textContent = report ? repairOutputName(rep.name) : rep.name;
  const dl = document.getElementById('dl');
  const badge = document.querySelector('.result-top .badge');
  resReady.removeAttribute('data-i18n'); // set directly, per stage
  resReady.style.color = '';
  applyResultVisibility('repair');
  resultSub.hidden = true;
  repResult.classList.remove('hide');
  repRevealed.classList.add('hide'); repAgain.classList.add('hide');
  repList.textContent = '';
  document.getElementById('repEngine').textContent = 'epubsana ' + rep.mod.version();

  if (!report) {
    // Plan stage: nothing written yet, so no download.
    dl.classList.add('hide');
    if (badge) badge.style.display = 'none';
    repCounts.textContent = fill('rep_counts_before', { f: plan.fatals_before, e: plan.errors_before, w: plan.warnings_before });
    if (plan.fixes.length === 0) {
      const valid = plan.fatals_before === 0 && plan.errors_before === 0;
      resReady.textContent = T(valid ? 'rep_h_nothing_valid' : 'rep_h_nothing');
      repMsg.className = 'rep-msg' + (valid ? ' good' : '');
      repMsg.textContent = T(valid ? 'rep_nothing_valid' : 'rep_nothing');
      repTools.classList.add('hide'); repApply.classList.add('hide');
      return;
    }
    const safe = plan.fixes.filter(f => f.tier === 'AutoSafe').length;
    resReady.textContent = T('rep_h_plan');
    repMsg.className = 'rep-msg';
    repMsg.textContent = fill('rep_plan', { n: plan.fixes.length, s: safe, d: plan.fixes.length - safe });
    repTools.classList.remove('hide');
    for (const f of plan.fixes) repList.appendChild(repairRow(f, null));
    repApply.classList.remove('hide');
    updateApplyLabel();
    return;
  }

  // Outcome stage.
  const s = report.summary;
  const ok = report.status === 'ok';
  repTools.classList.add('hide'); repApply.classList.add('hide');
  resReady.textContent = (ok ? '✓ ' : '') + T(s.applied > 0 ? 'rep_h_done' : 'rep_h_unchanged');
  if (badge) badge.style.display = ok ? '' : 'none';
  repCounts.textContent = fill('rep_counts_after', {
    fb: rep.first.fatals, eb: rep.first.errors, fa: s.fatals_after, ea: s.errors_after,
  });
  repMsg.className = 'rep-msg' + (ok ? ' good' : '');
  repMsg.textContent = s.applied === 0 ? T('rep_none_applied') : T(ok ? 'rep_valid' : 'rep_not_valid');
  const items = report.items;
  plan.fixes.forEach((f, i) => repList.appendChild(repairRow(f, items[i])));

  if (s.applied > 0) {
    if (repUrl) URL.revokeObjectURL(repUrl);
    repUrl = URL.createObjectURL(new Blob([rep.session.result_bytes()], { type: 'application/epub+zip' }));
    dl.href = repUrl; dl.download = repairOutputName(rep.name);
    dl.classList.remove('hide');
  } else {
    dl.classList.add('hide');
  }
  // A fix let the validator into part of the book for the first time: what it
  // found was always there and was not in this plan, so offer another round.
  const revealed = rep.session.revealed();
  if (revealed > 0 && s.applied > 0) {
    repRevealed.textContent = fill('rep_revealed', { n: revealed });
    repRevealed.className = 'rep-msg';
    repAgain.classList.remove('hide');
  }
}

// One fix as a list row: a checkbox in the plan stage, its outcome afterwards.
function repairRow(f, item){
  const li = document.createElement('li'); li.className = 'rep-fix';
  const head = document.createElement('label'); head.className = 'rep-head';
  const tag = document.createElement('span');
  if (item) {
    tag.className = 'rep-tag ' + item.outcome;
    tag.textContent = T('rep_out_' + item.outcome);
  } else {
    const box = document.createElement('input'); box.type = 'checkbox';
    box.checked = rep.ticked.has(f.index);
    box.addEventListener('change', () => {
      if (box.checked) rep.ticked.add(f.index); else rep.ticked.delete(f.index);
      updateApplyLabel();
    });
    head.appendChild(box);
    const safe = f.tier === 'AutoSafe';
    tag.className = 'rep-tag ' + (safe ? 'safe' : 'decide');
    tag.textContent = T(safe ? 'rep_tier_safe' : 'rep_tier_decide');
  }
  const title = document.createElement('span'); title.textContent = f.title; // epubsana's own words (English)
  head.append(tag, title);
  li.appendChild(head);
  if (item && item.outcome === 'reverted') {
    const why = document.createElement('div'); why.className = 'rep-undone';
    why.textContent = fill('rep_reverted_for', { f: rep.plan.fixes[f.index].reverted_for || item.code });
    li.appendChild(why);
  }
  const det = document.createElement('details');
  const sum = document.createElement('summary'); sum.textContent = T('rep_why');
  const p = document.createElement('p'); p.textContent = f.rationale;
  const ul = document.createElement('ul');
  for (const c of f.preview) { const x = document.createElement('li'); x.textContent = c.note; ul.appendChild(x); }
  det.append(sum, p, ul);
  li.appendChild(det);
  return li;
}

function updateApplyLabel(){
  const n = rep ? rep.ticked.size : 0;
  repApply.textContent = fill('rep_apply', { n });
  repApply.disabled = n === 0;
}

document.getElementById('repAll').addEventListener('click', () => {
  rep.ticked = new Set(rep.plan.fixes.map(f => f.index)); renderRepair();
});
document.getElementById('repSafe').addEventListener('click', () => {
  rep.ticked = new Set(rep.plan.fixes.filter(f => f.tier === 'AutoSafe').map(f => f.index)); renderRepair();
});
repApply.addEventListener('click', () => {
  if (!rep || rep.ticked.size === 0) return;
  repApply.disabled = true; repApply.textContent = T('cta_working_repair');
  // Let the label paint before the (synchronous) repair runs.
  setTimeout(() => {
    try {
      rep.report = rep.session.repair(Uint32Array.from(rep.ticked), 'valid');
      // The plan's fixes carry `reverted_for`; refresh them from the session.
      rep.plan = rep.session.plan();
      renderRepair();
    } catch (err) {
      alertErr(err.message || T('err_generic'));
      updateApplyLabel();
    }
  }, 30);
});
repAgain.addEventListener('click', () => {
  const bytes = rep.session.result_bytes();
  startRepairRound(rep.mod, bytes, rep.name, rep.first);
});
document.addEventListener('i18n:change', () => {
  if (mode === 'repair' && result.classList.contains('show')) renderRepair();
});

// Hand the already-selected file over to the Repair tab (no re-upload) after
// a failing Validate run. Preloads the file but doesn't auto-run — the user
// still clicks the Repair CTA explicitly, like every other mode.
function goToRepair(){
  const f = selectedFile;
  if (!f) return;
  applyMode('repair'); // resets selectedFile/chip/result — re-applied below
  selectedFile = f;
  chipname.textContent = f.name;
  chip.classList.add('show');
}
if (valFixBtn) valFixBtn.addEventListener('click', goToRepair);

// Human format name for the report header, from the current 3.3/3.4 selection.
function reportFmtName(){
  if (imgfmt === 'jpeg') return 'JPEG / PNG';
  if (ver === '3.3') return 'WebP';
  if (imgfmt === 'jxl') return 'JPEG XL';
  if (imgfmt === 'avif') return 'AVIF';
  return 'WebP';
}
// Fill the two version/format-specific report headers (re-callable on lang change).
function fillReportLabels(){
  document.getElementById('rcolModernized').textContent = fill('rcol_modernized', { ver });
  document.getElementById('rcolImages').textContent = fill('rcol_images', { fmt: reportFmtName() });
}

// The convert-only image audit table + downloadable text report.
function renderImageReport(data){
  fillReportLabels();
  document.getElementById('imgCount').textContent = data.images.length;
  const tb = document.getElementById('itbody');
  tb.replaceChildren();
  const rows = data.images.slice().sort((a,b) => b.saved_pct - a.saved_pct);
  if (rows.length === 0){
    const tr = document.createElement('tr');
    const td = document.createElement('td');
    td.colSpan = 4; td.style.color = 'rgba(244,238,225,0.6)';
    td.textContent = T('tbl_noimages');
    tr.appendChild(td); tb.appendChild(tr);
  } else {
    for (const im of rows){
      const tr = document.createElement('tr');
      const c = (t, cls) => { const td = document.createElement('td'); td.textContent = t; if (cls) td.className = cls; return td; };
      tr.appendChild(c(im.name, 'name'));        // textContent => safe from HTML injection
      tr.appendChild(c(fmtBytes(im.before)));
      tr.appendChild(c(fmtBytes(im.after)));
      tr.appendChild(c(Math.round(im.saved_pct) + '%', 'pct'));
      tb.appendChild(tr);
    }
  }

  // The text report is small, so it rides along in the JSON.
  const txt = document.getElementById('txtdl');
  txt.href = URL.createObjectURL(new Blob([data.report_text], { type:'text/plain' }));
  txt.download = data.output_name.replace(/\.epub$/i, '') + '_report.txt';
}

const rtoggle = document.getElementById('rtoggle');
const report = document.getElementById('report');
const rtxt = document.getElementById('rtoggle-txt');
rtoggle.addEventListener('click', () => {
  const open = report.classList.toggle('open');
  rtoggle.classList.toggle('open', open);
  rtxt.textContent = open ? T('report_hide') : T('report_view');
});

// Keep the report toggle label + the version/format headers correct when the
// language changes mid-view (applyStatic would otherwise show raw placeholders).
document.addEventListener('i18n:change', () => {
  rtxt.textContent = report.classList.contains('open') ? T('report_hide') : T('report_view');
  if (result.classList.contains('show') && mode === 'optimize') fillReportLabels();
  updateDateHint(); // re-append the localized date format hint after applyStatic
  localizeBookLangs(); // re-localize the book-language names to the new UI language
  renderKepubDesc(); // re-render the .kepub note in the new language (with the version)
});

// Footer build info: "web 1.17.1 · cli 2.1.0 · @9abafee" — the web release, the
// CLI release whose engine it runs (web and CLI are built from the same library,
// so this is the CLI version matching this page), and the commit, each linked
// to its GitHub page. The separators are real text so a copied footer reads right.
fetch('/version').then(r => r.json()).then(d => {
  rpState.version = d;
  const repo = 'https://github.com/ePubLift/epublift';
  const box = document.getElementById('buildinfo');
  if (!d || !box) return;
  const parts = [];
  if (d.version) parts.push(['web ' + d.version, repo + '/releases/tag/web-v' + d.version]);
  if (d.engine) parts.push(['cli ' + d.engine, repo + '/releases/tag/cli-v' + d.engine]);
  if (d.commit) parts.push(['@' + d.commit, repo + '/commit/' + d.commit]);
  box.textContent = '';
  parts.forEach(([text, href]) => {
    box.append(' · ');
    const a = document.createElement('a');
    a.textContent = text; a.href = href; a.target = '_blank'; a.rel = 'noopener';
    box.append(a);
  });
}).catch(() => { /* version is non-essential; ignore */ });

// Smart Import capability: ask the server whether a provider key is configured.
// The key never reaches the browser — only whether one exists, and the provider
// list. Until this resolves, Smart Import shows its "add an API key" notice.
fetch('/config').then(r => r.json()).then(cfg => {
  if (cfg && cfg.ocr_max_pages) ocrMaxPages = cfg.ocr_max_pages;
  const si = cfg && cfg.smart_import;
  smartEnabled = !!(si && si.enabled);
  if (smartProvider && si && Array.isArray(si.providers) && si.providers.length){
    smartProvider.innerHTML = si.providers
      .map(p => '<option value="' + p.id + '">' + p.label + '</option>')
      .join('');
  }
  updateOptionVisibility();
  if (mode === 'smart') applyMode('smart'); // re-evaluate the CTA gating
}).catch(() => { /* config is non-essential; Smart Import stays locked */ });

// ---- metadata editor ---------------------------------------------------------
async function errMsg(res){
  let m = T('err_failed') + ' (HTTP ' + res.status + ').';
  try {
    const e = await res.clone().json();
    // The server's own words, in English, for Report a problem.
    noteError('HTTP ' + res.status + ' ' + (res.url ? new URL(res.url).pathname : '') +
      (e && e.code ? ' ' + e.code : '') + (e && e.error ? ': ' + e.error : ''));
    if (e) {
      // Localize the common, expected failures by their code; fall back to the
      // server's English detail for anything unexpected.
      const errs = (fldL().err) || FLD.en.err;
      if (e.code && errs && errs[e.code]) {
        // isbn_check: the server names the check digit as "should end in D".
        const d = /should end in (\S)/.exec(e.error || '');
        m = errs[e.code].replace(/\{n\}/g, String(ocrMaxPages)).replace(/\{d\}/g, d ? d[1] : '?');
      }
      else if (e.error) m = e.error;
    }
  } catch (_) { noteError('HTTP ' + res.status + ' ' + (res.url ? new URL(res.url).pathname : '')); }
  return m;
}
function setv(id, val){ document.getElementById(id).value = (val == null) ? '' : val; }
function seriesStr(s){ return s ? (s.position ? s.name + ':' + s.position : s.name) : ''; }
function curLang(){ return (window.i18n && window.i18n.lang) ? window.i18n.lang : 'en'; }

// Localize the "Book language" <select> labels into the CURRENT PAGE language
// (e.g. a Turkish UI shows "İngilizce, Almanca…"). The user is choosing the
// book's language here, not the page language, so the names follow the page
// language — unlike the top-right UI-language switcher, which uses endonyms.
// Uses the browser's built-in Intl.DisplayNames (no translation tables); older
// browsers keep the native-name fallbacks baked into the HTML.
function localizeBookLangs(){
  let dn;
  try { dn = new Intl.DisplayNames([curLang()], { type: 'language' }); }
  catch (_) { return; }
  [importLang, smartLang].forEach(sel => {
    if (!sel) return;
    Array.from(sel.options).forEach(o => {
      try {
        const name = dn.of(o.value);
        if (name) o.textContent = name.charAt(0).toLocaleUpperCase(curLang()) + name.slice(1);
      } catch (_) { /* keep the HTML fallback for this option */ }
    });
  });
}

// --- author name: show as "First Last" (flip a single-comma "Last, First") ---
function authorDisplay(name){
  const m = /^([^,]+),\s*([^,]+)$/.exec((name || '').trim());
  return m ? (m[2].trim() + ' ' + m[1].trim()) : name;
}

// --- date: locale-aware display, ISO 8601 in the file -------------------------
// East-Asian locales, Swedish and Hungarian use year-first; the rest day-first.
function ymdLang(l){ return ['ja', 'ko', 'zh', 'sv', 'hu'].includes(l); }
const DATE_HINT = {
  en:'dd.mm.yyyy', es:'dd.mm.aaaa', tr:'gg.aa.yyyy', de:'tt.mm.jjjj', fr:'jj.mm.aaaa',
  pt:'dd.mm.aaaa', it:'gg.mm.aaaa', nl:'dd.mm.jjjj', pl:'dd.mm.rrrr', ru:'дд.мм.гггг',
  cs:'dd.mm.rrrr', sv:'åååå.mm.dd', ro:'zz.ll.aaaa', hu:'éééé.hh.nn', id:'hh.bb.tttt',
  vi:'dd.mm.yyyy', uk:'дд.мм.рррр',
  ja:'yyyy.mm.dd', ko:'yyyy.mm.dd', zh:'yyyy.mm.dd',
};
function pad2(n){ n = String(n); return n.length < 2 ? '0' + n : n; }
// ISO (yyyy-mm-dd) -> localized display; partial/non-ISO shown as-is.
function isoToDisplay(s){
  const m = /^(\d{4})-(\d{2})-(\d{2})/.exec(s || '');
  if (!m) return s || '';
  return ymdLang(curLang()) ? `${m[1]}.${m[2]}.${m[3]}` : `${m[3]}.${m[2]}.${m[1]}`;
}
// Localized display -> ISO yyyy-mm-dd (best effort; year-only/unknown kept as-is).
function displayToIso(s){
  s = (s || '').trim(); if (!s) return s;
  let m;
  if ((m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(s))) return s;
  if ((m = /^(\d{4})[.\/-](\d{1,2})[.\/-](\d{1,2})$/.exec(s))) return `${m[1]}-${pad2(m[2])}-${pad2(m[3])}`;
  if ((m = /^(\d{1,2})[.\/-](\d{1,2})[.\/-](\d{4})$/.exec(s))) return `${m[3]}-${pad2(m[2])}-${pad2(m[1])}`;
  return s;
}
// Append the localized format hint to the date field's label.
function updateDateHint(){
  const el = document.getElementById('m_date_label');
  if (el) el.textContent = T('meta_f_date') + ' (' + (DATE_HINT[curLang()] || DATE_HINT.en) + ')';
}

// Localized field names + skip reasons for the enrich status (server sends keys).
const FLD = {
  en: { f:{title:'title',subtitle:'subtitle',authors:'authors',publisher:'publisher',date:'date',isbn:'ISBN',subjects:'subjects',description:'description',series:'series'}, present:'already set', lang:'language mismatch', omitted:'description omitted', epub2:'EPUB 2 has no subtitle field', pick:'pick them below', ed:"The matched edition is in '{e}', not '{b}' — those fields were skipped.", err:{isbn_check:'The ISBN\'s last digit does not match the others: with these digits it should end in {d}.', fonts_obfuscated:'This book\'s fonts are obfuscated with a key made from this identifier, so it can\'t change.',rate_limited:"The provider's quota is exhausted (rate limited). Try again later, or set a Google Books API key.", not_found:"This ISBN wasn't found by the selected provider — try the other provider or check the number.", no_isbn:'Enter an ISBN first.', busy:'Too many requests — please wait a moment and try again.', scan_too_long:'This scan is longer than {n} pages, the most the web reads by OCR. Use the epublift command line (epublift import --language …), or Smart Import.'} },
  tr: { f:{title:'başlık',subtitle:'alt başlık',authors:'yazarlar',publisher:'yayınevi',date:'tarih',isbn:'ISBN',subjects:'konular',description:'açıklama',series:'seri'}, present:'zaten var', lang:'dil uyuşmuyor', omitted:'açıklama atlandı', epub2:'EPUB 2\'de alt başlık alanı yok', pick:'aşağıdan seç', ed:"Eşleşen baskı '{b}' değil '{e}' dilinde — o alanlar atlandı.", err:{isbn_check:'ISBN\'in son hanesi diğerleriyle uyuşmuyor: bu rakamlarla {d} ile bitmeli.', fonts_obfuscated:'Bu kitabın fontları bu tanımlayıcıdan üretilen bir anahtarla gizlenmiş, bu yüzden değiştirilemez.',rate_limited:'Sağlayıcının kotası doldu (hız sınırı). Daha sonra tekrar dene ya da bir Google Books API anahtarı tanımla.', not_found:'Bu ISBN seçili sağlayıcıda bulunamadı — diğer sağlayıcıyı dene ya da numarayı kontrol et.', no_isbn:'Önce bir ISBN gir.', busy:'Çok fazla istek — lütfen biraz bekleyip tekrar dene.', scan_too_long:'Bu tarama {n} sayfadan uzun; web\'de OCR en çok {n} sayfa okur. epublift komut satırını (epublift import --language …) ya da Akıllı İçe Aktarma\'yı kullan.'} },
  es: { f:{title:'título',subtitle:'subtítulo',authors:'autores',publisher:'editorial',date:'fecha',isbn:'ISBN',subjects:'materias',description:'descripción',series:'serie'}, present:'ya está', lang:'idioma distinto', omitted:'descripción omitida', epub2:'EPUB 2 no tiene campo de subtítulo', pick:'elígelas abajo', ed:"La edición encontrada está en '{e}', no en '{b}' — esos campos se omitieron.", err:{isbn_check:'El último dígito del ISBN no concuerda con los demás: con estos dígitos debería terminar en {d}.', fonts_obfuscated:'Las fuentes de este libro están ofuscadas con una clave creada a partir de este identificador, así que no puede cambiarse.',rate_limited:'Se agotó la cuota del proveedor (límite de peticiones). Inténtalo más tarde o configura una clave de API de Google Books.', not_found:'El proveedor seleccionado no encontró este ISBN — prueba el otro proveedor o revisa el número.', no_isbn:'Introduce primero un ISBN.', busy:'Demasiadas peticiones — espera un momento e inténtalo de nuevo.', scan_too_long:'Este escaneo tiene más de {n} páginas, el máximo que la web lee por OCR. Usa la línea de comandos de epublift (epublift import --language …) o la Importación inteligente.'} },
  de: { f:{title:'Titel',subtitle:'Untertitel',authors:'Autoren',publisher:'Verlag',date:'Datum',isbn:'ISBN',subjects:'Themen',description:'Beschreibung',series:'Reihe'}, present:'bereits vorhanden', lang:'andere Sprache', omitted:'Beschreibung übersprungen', epub2:'EPUB 2 hat kein Untertitelfeld', pick:'unten auswählen', ed:"Die gefundene Ausgabe ist in '{e}', nicht '{b}' — diese Felder wurden übersprungen.", err:{isbn_check:'Die letzte Ziffer der ISBN passt nicht zu den anderen: Mit diesen Ziffern müsste sie auf {d} enden.', fonts_obfuscated:'Die Schriften dieses Buchs sind mit einem aus dieser Kennung abgeleiteten Schlüssel verschleiert, daher kann sie nicht geändert werden.',rate_limited:'Das Kontingent des Anbieters ist erschöpft (Rate-Limit). Später erneut versuchen oder einen Google-Books-API-Schlüssel setzen.', not_found:'Der gewählte Anbieter hat diese ISBN nicht gefunden — anderen Anbieter versuchen oder Nummer prüfen.', no_isbn:'Zuerst eine ISBN eingeben.', busy:'Zu viele Anfragen — bitte einen Moment warten und erneut versuchen.', scan_too_long:'Dieser Scan hat mehr als {n} Seiten, die Höchstzahl, die das Web per OCR liest. Nutze die epublift-Kommandozeile (epublift import --language …) oder den Smart Import.'} },
  fr: { f:{title:'titre',subtitle:'sous-titre',authors:'auteurs',publisher:'éditeur',date:'date',isbn:'ISBN',subjects:'sujets',description:'description',series:'série'}, present:'déjà défini', lang:'langue différente', omitted:'description ignorée', epub2:'EPUB 2 n\'a pas de champ sous-titre', pick:'à choisir ci-dessous', ed:"L'édition trouvée est en '{e}', pas en '{b}' — ces champs ont été ignorés.", err:{isbn_check:'Le dernier chiffre de l’ISBN ne correspond pas aux autres : avec ces chiffres, il devrait finir par {d}.', fonts_obfuscated:'Les polices de ce livre sont obscurcies avec une clé tirée de cet identifiant : il ne peut donc pas changer.',rate_limited:"Le quota du fournisseur est épuisé (limite de requêtes). Réessayez plus tard ou définissez une clé API Google Books.", not_found:"Le fournisseur sélectionné n'a pas trouvé cet ISBN — essayez l'autre fournisseur ou vérifiez le numéro.", no_isbn:"Saisissez d'abord un ISBN.", busy:'Trop de requêtes — patientez un instant puis réessayez.', scan_too_long:'Ce scan dépasse {n} pages, le maximum que le web lit par OCR. Utilisez la ligne de commande epublift (epublift import --language …) ou l’Import intelligent.'} },
  pt: { f:{title:'título',subtitle:'subtítulo',authors:'autores',publisher:'editora',date:'data',isbn:'ISBN',subjects:'assuntos',description:'descrição',series:'série'}, present:'já definido', lang:'idioma diferente', omitted:'descrição omitida', epub2:'EPUB 2 não tem campo de subtítulo', pick:'escolha abaixo', ed:"A edição encontrada está em '{e}', não em '{b}' — esses campos foram ignorados.", err:{isbn_check:'O último dígito do ISBN não corresponde aos outros: com estes dígitos devia terminar em {d}.', fonts_obfuscated:'As fontes deste livro estão ofuscadas com uma chave criada a partir deste identificador, por isso ele não pode mudar.',rate_limited:'A cota do provedor esgotou (limite de requisições). Tente mais tarde ou defina uma chave de API do Google Books.', not_found:'O provedor selecionado não encontrou este ISBN — tente o outro provedor ou verifique o número.', no_isbn:'Digite um ISBN primeiro.', busy:'Muitas requisições — aguarde um momento e tente novamente.', scan_too_long:'Esta digitalização tem mais de {n} páginas, o máximo que a web lê por OCR. Use a linha de comandos do epublift (epublift import --language …) ou a Importação inteligente.'} },
  it: { f:{title:'titolo',subtitle:'sottotitolo',authors:'autori',publisher:'editore',date:'data',isbn:'ISBN',subjects:'soggetti',description:'descrizione',series:'collana'}, present:'già presente', lang:'lingua diversa', omitted:'descrizione saltata', epub2:'EPUB 2 non ha un campo sottotitolo', pick:'scegli qui sotto', ed:"L'edizione trovata è in '{e}', non in '{b}' — quei campi sono stati saltati.", err:{isbn_check:'L’ultima cifra dell’ISBN non corrisponde alle altre: con queste cifre dovrebbe finire con {d}.', fonts_obfuscated:'I font di questo libro sono offuscati con una chiave ricavata da questo identificatore, quindi non può cambiare.',rate_limited:'Quota del fornitore esaurita (limite di richieste). Riprova più tardi o imposta una chiave API di Google Books.', not_found:"Il fornitore selezionato non ha trovato questo ISBN — prova l'altro fornitore o controlla il numero.", no_isbn:'Inserisci prima un ISBN.', busy:'Troppe richieste — attendi un momento e riprova.', scan_too_long:'Questa scansione supera le {n} pagine, il massimo che il web legge con l’OCR. Usa la riga di comando di epublift (epublift import --language …) o Smart Import.'} },
  nl: { f:{title:'titel',subtitle:'ondertitel',authors:'auteurs',publisher:'uitgever',date:'datum',isbn:'ISBN',subjects:'onderwerpen',description:'beschrijving',series:'reeks'}, present:'al ingevuld', lang:'andere taal', omitted:'beschrijving overgeslagen', epub2:'EPUB 2 heeft geen ondertitelveld', pick:'kies ze hieronder', ed:"De gevonden editie is in '{e}', niet '{b}' — die velden zijn overgeslagen.", err:{isbn_check:'Het laatste cijfer van het ISBN past niet bij de andere: met deze cijfers zou het op {d} moeten eindigen.', fonts_obfuscated:'De lettertypen van dit boek zijn versluierd met een sleutel uit deze identificatie, dus die kan niet veranderen.',rate_limited:'Het quotum van de aanbieder is op (rate limit). Probeer later opnieuw of stel een Google Books API-sleutel in.', not_found:'De gekozen aanbieder vond deze ISBN niet — probeer de andere aanbieder of controleer het nummer.', no_isbn:'Voer eerst een ISBN in.', busy:'Te veel verzoeken — wacht even en probeer opnieuw.', scan_too_long:'Deze scan is langer dan {n} pagina’s, het maximum dat het web met OCR leest. Gebruik de epublift-opdrachtregel (epublift import --language …) of Smart Import.'} },
  pl: { f:{title:'tytuł',subtitle:'podtytuł',authors:'autorzy',publisher:'wydawca',date:'data',isbn:'ISBN',subjects:'tematy',description:'opis',series:'seria'}, present:'już jest', lang:'inny język', omitted:'opis pominięty', epub2:'EPUB 2 nie ma pola podtytułu', pick:'wybierz poniżej', ed:"Znalezione wydanie jest w '{e}', nie '{b}' — te pola pominięto.", err:{isbn_check:'Ostatnia cyfra ISBN nie zgadza się z pozostałymi: przy tych cyfrach powinna to być {d}.', fonts_obfuscated:'Czcionki tej książki są zaciemnione kluczem utworzonym z tego identyfikatora, więc nie można go zmienić.',rate_limited:'Wyczerpano limit dostawcy (rate limit). Spróbuj później lub ustaw klucz API Google Books.', not_found:'Wybrany dostawca nie znalazł tego ISBN — wypróbuj drugiego dostawcę lub sprawdź numer.', no_isbn:'Najpierw podaj ISBN.', busy:'Zbyt wiele żądań — odczekaj chwilę i spróbuj ponownie.', scan_too_long:'Ten skan ma ponad {n} stron, a w sieci OCR czyta najwyżej tyle. Użyj wiersza poleceń epublift (epublift import --language …) lub Inteligentnego importu.'} },
  ru: { f:{title:'название',subtitle:'подзаголовок',authors:'авторы',publisher:'издательство',date:'дата',isbn:'ISBN',subjects:'темы',description:'описание',series:'серия'}, present:'уже задано', lang:'другой язык', omitted:'описание пропущено', epub2:'в EPUB 2 нет поля подзаголовка', pick:'выберите ниже', ed:"Найденное издание на '{e}', а не '{b}' — эти поля пропущены.", err:{isbn_check:'Последняя цифра ISBN не сходится с остальными: при этих цифрах он должен оканчиваться на {d}.', fonts_obfuscated:'Шрифты этой книги скрыты ключом, созданным из этого идентификатора, поэтому его нельзя изменить.',rate_limited:'Квота провайдера исчерпана (ограничение запросов). Повторите позже или задайте ключ API Google Books.', not_found:'Выбранный провайдер не нашёл этот ISBN — попробуйте другого провайдера или проверьте номер.', no_isbn:'Сначала введите ISBN.', busy:'Слишком много запросов — подождите немного и повторите.', scan_too_long:'В этом скане больше {n} страниц — это предел OCR в веб-версии. Используйте командную строку epublift (epublift import --language …) или Умный импорт.'} },
  cs: { f:{title:'název',subtitle:'podtitul',authors:'autoři',publisher:'nakladatel',date:'datum',isbn:'ISBN',subjects:'témata',description:'popis',series:'řada'}, present:'už je vyplněno', lang:'jiný jazyk', omitted:'popis vynechán', epub2:'EPUB 2 nemá pole podtitulu', pick:'vyberte níže', ed:"Nalezené vydání je v '{e}', ne v '{b}' — tato pole byla přeskočena.", err:{isbn_check:'Poslední číslice ISBN nesedí s ostatními: s těmito číslicemi by mělo končit na {d}.', fonts_obfuscated:'Písma této knihy jsou zamaskována klíčem z tohoto identifikátoru, takže ho nelze změnit.',rate_limited:'Kvóta poskytovatele je vyčerpána (omezení požadavků). Zkuste to později nebo nastavte klíč API Google Books.', not_found:'Zvolený poskytovatel toto ISBN nenašel — zkuste druhého poskytovatele nebo zkontrolujte číslo.', no_isbn:'Nejdřív zadejte ISBN.', busy:'Příliš mnoho požadavků — chvíli počkejte a zkuste to znovu.', scan_too_long:'Tento sken má víc než {n} stran, nejvíc, kolik web přečte přes OCR. Použijte příkazový řádek epublift (epublift import --language …) nebo Chytrý import.'} },
  sv: { f:{title:'titel',subtitle:'undertitel',authors:'författare',publisher:'förlag',date:'datum',isbn:'ISBN',subjects:'ämnen',description:'beskrivning',series:'serie'}, present:'redan ifyllt', lang:'annat språk', omitted:'beskrivning utelämnad', epub2:'EPUB 2 har inget fält för undertitel', pick:'välj nedan', ed:"Den hittade utgåvan är på '{e}', inte '{b}' — de fälten hoppades över.", err:{isbn_check:'ISBN:ets sista siffra stämmer inte med de andra: med de här siffrorna borde det sluta på {d}.', fonts_obfuscated:'Den här bokens typsnitt är förvanskade med en nyckel gjord av den här identifieraren, så den kan inte ändras.',rate_limited:'Leverantörens kvot är slut (begränsning av förfrågningar). Försök igen senare eller ange en API-nyckel för Google Books.', not_found:'Den valda leverantören hittade inte detta ISBN — prova den andra leverantören eller kontrollera numret.', no_isbn:'Ange ett ISBN först.', busy:'För många förfrågningar — vänta en stund och försök igen.', scan_too_long:'Den här skanningen har fler än {n} sidor, det mesta webben läser med OCR. Använd epublifts kommandorad (epublift import --language …) eller Smart import.'} },
  ro: { f:{title:'titlu',subtitle:'subtitlu',authors:'autori',publisher:'editură',date:'dată',isbn:'ISBN',subjects:'subiecte',description:'descriere',series:'serie'}, present:'deja completat', lang:'altă limbă', omitted:'descriere omisă', epub2:'EPUB 2 nu are câmp pentru subtitlu', pick:'alege mai jos', ed:"Ediția găsită e în '{e}', nu în '{b}' — acele câmpuri au fost omise.", err:{isbn_check:'Ultima cifră a ISBN-ului nu se potrivește cu celelalte: cu aceste cifre ar trebui să se termine în {d}.', fonts_obfuscated:'Fonturile acestei cărți sunt mascate cu o cheie făcută din acest identificator, deci nu poate fi schimbat.',rate_limited:'Cota furnizorului s-a epuizat (limită de cereri). Încearcă mai târziu sau setează o cheie API Google Books.', not_found:'Furnizorul ales nu a găsit acest ISBN — încearcă celălalt furnizor sau verifică numărul.', no_isbn:'Introdu întâi un ISBN.', busy:'Prea multe cereri — așteaptă puțin și încearcă din nou.', scan_too_long:'Această scanare are peste {n} pagini, cel mult cât citește web-ul prin OCR. Folosește linia de comandă epublift (epublift import --language …) sau Importul inteligent.'} },
  hu: { f:{title:'cím',subtitle:'alcím',authors:'szerzők',publisher:'kiadó',date:'dátum',isbn:'ISBN',subjects:'témák',description:'leírás',series:'sorozat'}, present:'már kitöltve', lang:'más nyelv', omitted:'leírás kihagyva', epub2:'az EPUB 2-ben nincs alcím mező', pick:'válasszon lent', ed:"A talált kiadás nyelve '{e}', nem '{b}' — ezek a mezők kimaradtak.", err:{isbn_check:'Az ISBN utolsó számjegye nem illik a többihez: ezekkel a számjegyekkel erre kellene végződnie: {d}.', fonts_obfuscated:'A könyv betűtípusai ebből az azonosítóból készült kulccsal vannak elrejtve, ezért nem módosítható.',rate_limited:'A szolgáltató kerete elfogyott (kéréskorlát). Próbálja később, vagy állítson be Google Books API-kulcsot.', not_found:'A választott szolgáltató nem találta ezt az ISBN-t — próbálja a másikat, vagy ellenőrizze a számot.', no_isbn:'Előbb adjon meg egy ISBN-t.', busy:'Túl sok kérés — várjon egy kicsit, és próbálja újra.', scan_too_long:'Ez a szkennelés hosszabb {n} oldalnál, ennyit olvas a web legfeljebb OCR-rel. Használja az epublift parancssort (epublift import --language …) vagy az Okos importálást.'} },
  id: { f:{title:'judul',subtitle:'subjudul',authors:'penulis',publisher:'penerbit',date:'tanggal',isbn:'ISBN',subjects:'subjek',description:'deskripsi',series:'seri'}, present:'sudah diisi', lang:'bahasa berbeda', omitted:'deskripsi dilewati', epub2:'EPUB 2 tidak punya kolom subjudul', pick:'pilih di bawah', ed:"Edisi yang ditemukan berbahasa '{e}', bukan '{b}' — kolom itu dilewati.", err:{isbn_check:'Digit terakhir ISBN tidak cocok dengan yang lain: dengan digit ini seharusnya berakhir dengan {d}.', fonts_obfuscated:'Fon buku ini disamarkan dengan kunci yang dibuat dari pengenal ini, jadi tidak dapat diubah.',rate_limited:'Kuota penyedia habis (batas permintaan). Coba lagi nanti, atau atur kunci API Google Books.', not_found:'Penyedia yang dipilih tidak menemukan ISBN ini — coba penyedia lain atau periksa nomornya.', no_isbn:'Masukkan ISBN terlebih dahulu.', busy:'Terlalu banyak permintaan — tunggu sebentar lalu coba lagi.', scan_too_long:'Pindaian ini lebih dari {n} halaman, batas yang dibaca web dengan OCR. Gunakan baris perintah epublift (epublift import --language …) atau Impor Pintar.'} },
  vi: { f:{title:'tên sách',subtitle:'phụ đề',authors:'tác giả',publisher:'nhà xuất bản',date:'ngày',isbn:'ISBN',subjects:'chủ đề',description:'mô tả',series:'bộ sách'}, present:'đã có', lang:'khác ngôn ngữ', omitted:'đã bỏ qua mô tả', epub2:'EPUB 2 không có trường phụ đề', pick:'chọn bên dưới', ed:"Ấn bản tìm thấy bằng '{e}', không phải '{b}' — các trường đó đã được bỏ qua.", err:{isbn_check:'Chữ số cuối của ISBN không khớp với các số còn lại: với các chữ số này, nó phải kết thúc bằng {d}.', fonts_obfuscated:'Phông chữ của sách này được làm rối bằng khóa tạo từ mã định danh này, nên không thể đổi.',rate_limited:'Nhà cung cấp đã hết hạn mức (giới hạn yêu cầu). Hãy thử lại sau, hoặc đặt khóa API Google Books.', not_found:'Nhà cung cấp đã chọn không tìm thấy ISBN này — hãy thử nhà cung cấp kia hoặc kiểm tra lại số.', no_isbn:'Hãy nhập ISBN trước.', busy:'Quá nhiều yêu cầu — vui lòng đợi một lát rồi thử lại.', scan_too_long:'Bản quét này dài hơn {n} trang, mức tối đa web đọc bằng OCR. Hãy dùng dòng lệnh epublift (epublift import --language …) hoặc Nhập thông minh.'} },
  uk: { f:{title:'назва',subtitle:'підзаголовок',authors:'автори',publisher:'видавництво',date:'дата',isbn:'ISBN',subjects:'теми',description:'опис',series:'серія'}, present:'уже задано', lang:'інша мова', omitted:'опис пропущено', epub2:'в EPUB 2 немає поля підзаголовка', pick:'виберіть нижче', ed:"Знайдене видання мовою '{e}', а не '{b}' — ці поля пропущено.", err:{isbn_check:'Остання цифра ISBN не збігається з іншими: з цими цифрами він має закінчуватися на {d}.', fonts_obfuscated:'Шрифти цієї книги приховано ключем, створеним із цього ідентифікатора, тому його не можна змінити.',rate_limited:'Квоту постачальника вичерпано (обмеження запитів). Спробуйте пізніше або задайте ключ API Google Books.', not_found:'Вибраний постачальник не знайшов цей ISBN — спробуйте іншого постачальника або перевірте номер.', no_isbn:'Спершу введіть ISBN.', busy:'Забагато запитів — зачекайте трохи й спробуйте знову.', scan_too_long:'У цьому скані понад {n} сторінок — це межа OCR у веб-версії. Скористайтеся командним рядком epublift (epublift import --language …) або Розумним імпортом.'} },
  ja: { f:{title:'タイトル',subtitle:'サブタイトル',authors:'著者',publisher:'出版社',date:'発行日',isbn:'ISBN',subjects:'件名',description:'説明',series:'シリーズ'}, present:'設定済み', lang:'言語が不一致', omitted:'説明はスキップ', epub2:'EPUB 2 にはサブタイトルの項目がありません', pick:'下で選択', ed:"見つかった版は '{b}' ではなく '{e}' です — これらの項目はスキップしました。", err:{isbn_check:'ISBN の最後の数字がほかの数字と合いません。この数字なら末尾は {d} のはずです。', fonts_obfuscated:'この本のフォントはこの識別子から作った鍵で難読化されているため、変更できません。',rate_limited:'プロバイダーのクォータを使い切りました（レート制限）。後でもう一度試すか、Google Books の API キーを設定してください。', not_found:'選択したプロバイダーでこの ISBN が見つかりませんでした — 別のプロバイダーを試すか番号を確認してください。', no_isbn:'先に ISBN を入力してください。', busy:'リクエストが多すぎます — 少し待ってからもう一度お試しください。', scan_too_long:'このスキャンは {n} ページを超えています。Web 版の OCR が読み取るのは {n} ページまでです。epublift のコマンドライン（epublift import --language …）か、スマートインポートをお使いください。'} },
  ko: { f:{title:'제목',subtitle:'부제',authors:'저자',publisher:'출판사',date:'날짜',isbn:'ISBN',subjects:'주제',description:'설명',series:'시리즈'}, present:'이미 있음', lang:'언어 불일치', omitted:'설명 건너뜀', epub2:'EPUB 2에는 부제 필드가 없습니다', pick:'아래에서 선택', ed:"찾은 판이 '{b}'가 아닌 '{e}'입니다 — 해당 항목은 건너뛰었습니다.", err:{isbn_check:'ISBN의 마지막 자리가 나머지와 맞지 않습니다. 이 숫자라면 {d}(으)로 끝나야 합니다.', fonts_obfuscated:'이 책의 글꼴은 이 식별자로 만든 키로 난독화되어 있어 변경할 수 없습니다.',rate_limited:'공급자 할당량이 소진되었습니다(요청 제한). 나중에 다시 시도하거나 Google Books API 키를 설정하세요.', not_found:'선택한 공급자에서 이 ISBN을 찾지 못했습니다 — 다른 공급자를 시도하거나 번호를 확인하세요.', no_isbn:'먼저 ISBN을 입력하세요.', busy:'요청이 너무 많습니다 — 잠시 후 다시 시도하세요.', scan_too_long:'이 스캔본은 {n}페이지를 넘습니다. 웹에서 OCR은 최대 {n}페이지까지 읽습니다. epublift 명령줄(epublift import --language …)이나 스마트 가져오기를 사용하세요.'} },
  zh: { f:{title:'标题',subtitle:'副标题',authors:'作者',publisher:'出版社',date:'日期',isbn:'ISBN',subjects:'主题',description:'简介',series:'丛书'}, present:'已存在', lang:'语言不符', omitted:'已跳过简介', epub2:'EPUB 2 没有副标题字段', pick:'请在下方选择', ed:"找到的版本为 '{e}'，而非 '{b}' —— 这些字段已跳过。", err:{isbn_check:'ISBN 的最后一位与其他数字不符：按这些数字，应以 {d} 结尾。', fonts_obfuscated:'这本书的字体使用由此标识符生成的密钥进行了混淆，因此不能更改。',rate_limited:'提供方配额已用尽（速率限制）。请稍后重试，或设置 Google Books API 密钥。', not_found:'所选提供方未找到该 ISBN——请尝试另一个提供方或核对号码。', no_isbn:'请先输入 ISBN。', busy:'请求过多——请稍候再试。', scan_too_long:'此扫描件超过 {n} 页，网页版 OCR 最多读取 {n} 页。请使用 epublift 命令行（epublift import --language …）或智能导入。'} },
};
function fldL(){ return FLD[curLang()] || FLD.en; }
function fldName(k){ return fldL().f[k] || k; }
function reasonText(r){ const L = fldL(); return r === 'present' ? L.present : r === 'lang' ? L.lang : r === 'epub2' ? L.epub2 : r === 'pick' ? L.pick : L.omitted; }

let descOrig = '';
function markDescEdited(){
  document.getElementById('m_desc_rich').classList.toggle('warn', document.getElementById('m_description').value.trim() !== descOrig);
}
document.getElementById('m_description').addEventListener('input', markDescEdited);

function fillForm(md){
  setv('m_title', md.title); setv('m_subtitle', md.subtitle);
  // EPUB 2 has no subtitle field: the input is off, with a line saying why.
  const epub2 = !String(md.epub_version || '').trim().startsWith('3');
  document.getElementById('m_subtitle').disabled = epub2;
  document.getElementById('m_subtitle_epub2').classList.toggle('hide', !epub2);
  setv('m_authors', (md.authors || []).map(authorDisplay).join('\n'));
  setv('m_language', md.language); setv('m_publisher', md.publisher);
  setv('m_date', isoToDisplay(md.date));
  setv('m_series', seriesStr(md.series));
  setv('m_subjects', (md.subjects || []).join('\n'));
  setv('m_description', md.description);
  // The book's description has italic, bold or links: the form shows it as
  // plain text, and an edit writes it so. The note turns amber once edited.
  descOrig = (md.description || '').trim();
  document.getElementById('m_desc_rich').classList.toggle('hide', !md.description_rich);
  markDescEdited();
  if (md.isbn) setv('m_isbn', md.isbn);
  updateDateHint();
}

// The unique identifier: keep it, take another of the book's, or make a new one.
function fillUid(md){
  const sel = byId('m_uid');
  [...sel.options].filter(o => o.value.startsWith('v:')).forEach(o => o.remove());
  const others = (md.identifiers || []).filter(i => !i.unique);
  others.forEach(i => {
    const o = document.createElement('option');
    o.value = 'v:' + i.value;
    o.textContent = i.value;
    sel.insertBefore(o, sel.querySelector('option[value="new"]'));
  });
  sel.value = 'keep';
  sel.disabled = !!md.fonts_obfuscated;
  byId('m_uid_cur').textContent = (md.identifiers || []).find(i => i.unique)?.value || '—';
  byId('m_uid_fonts').classList.toggle('hide', !md.fonts_obfuscated);
}

// Cover: keep the book's own, take the catalogue's, or upload one. The book's
// and the catalogue's arrive from the server as data: URLs (the CSP allows
// img-src data:), so the browser never contacts a catalogue itself.
const MAX_COVER = 10 * 1024 * 1024;
let cover = { cur: null, found: null, own: null, err: '' };
const byId = (id) => document.getElementById(id);
const coverChoice = () => document.querySelector('input[name="m_cover"]:checked').value;
const sizeText = (o) => (o && o.width && o.height) ? `${o.width}×${o.height}` : '';
const area = (o) => (o && o.width && o.height) ? o.width * o.height : 0;

function setCoverChoice(v){
  document.querySelector(`input[name="m_cover"][value="${v}"]`).checked = true;
  renderCover();
}

function renderCover(){
  const c = cover.cur, f = cover.found, o = cover.own;
  const curImg = byId('mc_cur_img'), curNone = byId('mc_cur_none');
  curImg.classList.toggle('hide', !(c && c.preview));
  curNone.classList.toggle('hide', !!(c && c.preview));
  if (c && c.preview) curImg.src = c.preview;
  curNone.textContent = T(c ? 'meta_cover_nopreview' : 'meta_cover_none');
  byId('mc_cur_cap').textContent = c ? [T('meta_cover_current'), sizeText(c)].filter(Boolean).join(' · ') : '';
  byId('mc_keep_label').textContent = T(c ? 'meta_cover_keep' : 'meta_cover_keep_none');

  byId('mc_found_fig').classList.toggle('hide', !f);
  byId('mc_found_row').classList.toggle('hide', !f);
  if (f) {
    byId('mc_found_img').src = f.data_url;
    byId('mc_found_cap').textContent = `${f.provider} · ${sizeText(f)}`;
    byId('mc_found_label').textContent = fill('meta_cover_found', { p: f.provider });
  }
  // Catalogue covers are often smaller than the book's own: say so, still offer it.
  byId('mc_found_warn').classList.toggle('hide', !(f && c && area(f) < area(c)));

  byId('mc_own_fig').classList.toggle('hide', !o);
  if (o) {
    byId('mc_own_img').src = o.url;
    byId('mc_own_cap').textContent = `${T('meta_cover_yours')} · ${sizeText(o)}`;
  }

  const choice = coverChoice(), lines = [];
  if (cover.err) lines.push('⚠ ' + cover.err);
  if (choice === 'own' && o && Math.min(o.width, o.height) < 600) lines.push('⚠ ' + fill('meta_cover_small', { s: sizeText(o) }));
  if (choice !== 'keep') lines.push(T('meta_cover_kobo'));
  byId('mc_msg').textContent = lines.join('\n');
}

function resetCover(current){
  cover = { cur: current || null, found: null, own: null, err: '' };
  byId('mc_file').value = '';
  setCoverChoice('keep');
}

// The reader's own image: JPEG or PNG, at most 10 MB (the server checks again).
function pickOwnCover(f){
  cover.err = '';
  if (!f) { renderCover(); return; }
  if (!['image/jpeg', 'image/png'].includes(f.type)) cover.err = T('meta_cover_bad_type');
  else if (f.size > MAX_COVER) cover.err = T('meta_cover_too_big');
  if (cover.err) {
    cover.own = null; byId('mc_file').value = '';
    setCoverChoice('keep'); return;
  }
  const reader = new FileReader();
  reader.onload = () => {
    const img = new Image();
    img.onload = () => {
      cover.own = { file: f, url: reader.result, width: img.naturalWidth, height: img.naturalHeight };
      setCoverChoice('own');
    };
    img.onerror = () => { cover.own = null; cover.err = T('meta_cover_unreadable'); setCoverChoice('keep'); };
    img.src = reader.result;
  };
  reader.readAsDataURL(f);
}

byId('mc_pick').addEventListener('click', (e) => { e.preventDefault(); byId('mc_file').click(); });
byId('mc_file').addEventListener('change', () => pickOwnCover(byId('mc_file').files[0]));
document.querySelectorAll('input[name="m_cover"]').forEach(r => r.addEventListener('change', () => {
  // "Upload my own" with no image yet opens the picker and waits for a file.
  if (coverChoice() === 'own' && !cover.own) { setCoverChoice('keep'); byId('mc_file').click(); return; }
  renderCover();
}));
document.addEventListener('i18n:change', () => { if (mode === 'metadata') renderCover(); });

// The chosen cover as a file for the save request, or null to keep the book's.
function chosenCoverBlob(){
  const choice = coverChoice();
  if (choice === 'own' && cover.own) return cover.own.file;
  if (choice === 'found' && cover.found) {
    const [head, b64] = cover.found.data_url.split(',');
    const bin = atob(b64), bytes = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
    return new Blob([bytes], { type: head.slice(5, head.indexOf(';')) });
  }
  return null;
}

// Subjects found by the lookup, offered one by one: a catalogue such as Open
// Library merges many libraries' headings, in their own languages, with no
// language tag, so none is added unless the reader ticks it.
function subjectLines(){
  return byId('m_subjects').value.split('\n').map(s => s.trim()).filter(Boolean);
}
function renderSubjectsFound(list, provider){
  const box = byId('m_subj_found'), ul = byId('m_subj_list');
  ul.textContent = '';
  box.classList.toggle('hide', !(list && list.length));
  if (!list || !list.length) return;
  box.dataset.provider = provider;
  byId('m_subj_h').textContent = fill('meta_subj_found', { p: provider });
  const have = new Set(subjectLines().map(s => s.toLowerCase()));
  for (const s of list) {
    const label = document.createElement('label');
    const tick = document.createElement('input'); tick.type = 'checkbox';
    tick.checked = have.has(s.toLowerCase());
    tick.addEventListener('change', () => {
      const lines = subjectLines().filter(x => x.toLowerCase() !== s.toLowerCase());
      if (tick.checked) lines.push(s);
      byId('m_subjects').value = lines.join('\n');
    });
    const span = document.createElement('span'); span.textContent = s;
    label.append(tick, span);
    ul.appendChild(label);
  }
}

// Read the dropped book's current metadata and reveal the editable form.
async function loadMetadata(f){
  metaForm.classList.add('hide'); mDone.classList.add('hide');
  mStatus.classList.remove('warn'); mStatus.textContent = T('meta_reading');
  try {
    const fd = new FormData(); fd.append('file', f);
    const res = await fetch('/meta/read', { method:'POST', body: fd });
    if (!res.ok) throw new Error(await errMsg(res));
    const md = await res.json();
    fillForm(md);
    fillUid(md);
    resetCover(md.cover);
    renderSubjectsFound([], '');
    metaForm.classList.remove('hide');
    mStatus.textContent = '';
  } catch (e) {
    mStatus.textContent = e.message || T('meta_read_err'); noteError(mStatus.textContent);
    mStatus.classList.add('warn');
  }
}

// Look up the ISBN and merge Open Library's language-aware suggestions in.
async function doEnrich(){
  if (!selectedFile) return;
  const isbn = document.getElementById('m_isbn').value.trim();
  if (!isbn){ mStatus.textContent = T('meta_isbn_required'); mStatus.classList.add('warn'); return; }
  const prev = mFetch.textContent;
  mFetch.disabled = true; mFetch.textContent = '…';
  mStatus.classList.remove('warn'); mStatus.textContent = T('meta_looking');
  try {
    const fd = new FormData();
    fd.append('file', selectedFile);
    fd.append('isbn', isbn);
    fd.append('provider', document.getElementById('m_provider').value);
    fd.append('lang', document.getElementById('m_language').value.trim());
    if (document.getElementById('m_allow_foreign').checked) fd.append('allow_foreign_meta', 'true');
    if (document.getElementById('m_include_desc').checked) fd.append('include_description', 'true');
    const res = await fetch('/meta/enrich', { method:'POST', body: fd });
    if (!res.ok) throw new Error(await errMsg(res));
    applyEnrich(await res.json());
  } catch (e) {
    mStatus.textContent = e.message || T('meta_lookup_err'); mStatus.classList.add('warn'); noteError(mStatus.textContent);
  } finally {
    mFetch.disabled = false; mFetch.textContent = prev;
  }
}

function applyEnrich(data){
  const f = data.fields || {};
  if (f.title != null) setv('m_title', f.title);
  if (f.subtitle != null && !document.getElementById('m_subtitle').disabled) setv('m_subtitle', f.subtitle);
  if (f.authors != null) setv('m_authors', f.authors.map(authorDisplay).join('\n'));
  if (f.publisher != null) setv('m_publisher', f.publisher);
  if (f.date != null) setv('m_date', isoToDisplay(f.date));
  if (f.description != null) { setv('m_description', f.description); markDescEdited(); }
  if (f.subjects != null) setv('m_subjects', f.subjects.join('\n'));
  if (f.series != null) setv('m_series', seriesStr(f.series));
  if (f.isbn != null) setv('m_isbn', f.isbn);

  const provider = document.getElementById('m_provider');
  const providerName = provider.options[provider.selectedIndex].text;
  renderSubjectsFound(data.subjects_found || [], providerName);
  cover.found = data.cover ? { ...data.cover, provider: providerName } : null;
  if (!cover.found && coverChoice() === 'found') setCoverChoice('keep'); else renderCover();

  // Build a localized status from the structured applied/skipped/warnings.
  const lines = [];
  (data.warnings || []).forEach(w => {
    if (w.type === 'edition_lang') lines.push('⚠ ' + fldL().ed.replace('{e}', w.edition).replace('{b}', w.book));
  });
  const applied = (data.applied || []).map(a => a.value ? `${fldName(a.field)} = ${a.value}` : fldName(a.field));
  lines.push(applied.length ? T('meta_filled') + applied.join(', ') : T('meta_nothing'));
  const skipped = (data.skipped || []).map(s => `${fldName(s.field)} (${reasonText(s.reason)})`);
  if (skipped.length) lines.push(T('meta_skipped') + skipped.join(', '));
  mStatus.textContent = lines.join('\n');
  mStatus.classList.toggle('warn', (data.warnings || []).length > 0);
}

// Write the edited fields into the book and offer the result for download.
async function doSave(){
  if (!selectedFile) return;
  const fd = new FormData();
  fd.append('file', selectedFile);
  ['title','subtitle','language','publisher','series','isbn'].forEach(k => {
    const input = document.getElementById('m_' + k);
    const v = input.value.trim();
    if (v && !input.disabled) fd.append(k, v);
  });
  ['authors','subjects','description'].forEach(k => {
    const v = document.getElementById('m_' + k).value.trim();
    if (v) fd.append(k, v);
  });
  // Date: store ISO 8601 in the file regardless of the localized display format.
  const dateIso = displayToIso(document.getElementById('m_date').value);
  if (dateIso) fd.append('date', dateIso);
  const uid = byId('m_uid');
  if (!uid.disabled && uid.value === 'new') fd.append('new_unique_identifier', 'on');
  else if (!uid.disabled && uid.value.startsWith('v:')) fd.append('unique_identifier', uid.value.slice(2));
  const coverBlob = chosenCoverBlob();
  if (coverBlob) fd.append('cover', coverBlob, coverBlob.type === 'image/png' ? 'cover.png' : 'cover.jpg');
  const label = mSave.querySelector('span');
  const prev = label.textContent;
  mSave.disabled = true; mSave.style.opacity = .7; label.textContent = T('meta_saving');
  try {
    const res = await fetch('/meta/write', { method:'POST', body: fd });
    if (!res.ok) throw new Error(await errMsg(res));
    const data = await res.json();
    const dl = document.getElementById('m_dl');
    dl.href = '/download/' + encodeURIComponent(data.download_token);
    dl.download = data.output_name;
    mDone.classList.remove('hide');
    mDone.scrollIntoView({ behavior:'smooth', block:'center' });
  } catch (e) {
    alertErr(e.message || T('err_generic'));
  } finally {
    mSave.disabled = false; mSave.style.opacity = 1; label.textContent = prev;
  }
}

mFetch.addEventListener('click', doEnrich);
mSave.addEventListener('click', doSave);

// Open on Validate, the first step: check a book before changing it (also
// sets the per-mode option visibility).
applyMode('validate');
renderKepubDesc(); // initial render of the .kepub note with the current version

// ---- Report a problem --------------------------------------------------------
// A note plus what the page noticed, shown in full before it leaves: on GitHub
// (public) or copied. The page sends nothing itself.
var rpState = { errors: [], findings: null, version: null, start: Date.now() };
function noteError(msg){
  msg = String(msg || '').slice(0, 500);
  if (!msg || rpState.errors.some(e => e.msg === msg)) return;
  const s = Math.round((Date.now() - rpState.start) / 1000);
  rpState.errors.push({ at: Math.floor(s / 60) + ':' + String(s % 60).padStart(2, '0'), mode, msg });
  if (rpState.errors.length > 10) rpState.errors.shift();
}
function alertErr(msg){ noteError(msg); alert(msg); }
window.addEventListener('error', e => {
  const src = (e.filename || '').split('/').pop();
  noteError('script: ' + e.message + (src ? ' (' + src + ':' + e.lineno + ')' : ''));
});
window.addEventListener('unhandledrejection', e => {
  const r = e.reason;
  noteError('script: ' + ((r && r.message) || String(r)));
});

function rpSize(n){ return n >= 1048576 ? (n / 1048576).toFixed(1) + ' MB' : Math.ceil(n / 1024) + ' KB'; }
function rpText(){
  const note = document.getElementById('rpNote').value.trim();
  const withName = document.getElementById('rpName').checked;
  const v = rpState.version || {};
  const L = [];
  L.push('### What happened', '', note || '(no note)', '', '### Details (added by ePubLift)', '');
  L.push('- App: ePubLift web ' + (v.version || '?') + ' (engine ' + (v.engine || '?') +
    ', epubveri ' + (v.epubveri || '?') + ', commit ' + (v.commit || '?') + ')');
  L.push('- Browser: ' + navigator.userAgent);
  L.push('- Language: page ' + curLang() + ', browser ' + (navigator.language || '?'));
  L.push('- Window: ' + innerWidth + '×' + innerHeight + ' at ' + Math.round((window.devicePixelRatio || 1) * 100) / 100 + '×');
  L.push('- Mode: ' + mode);
  const opts = ['target ' + ver, 'images ' + imgfmt, 'quality ' + q.value, 'kepub ' + (kepub.checked ? 'on' : 'off'),
    'Kobo styles ' + (wsf.checked ? 'kept' : 'as kepubify'),
    'smaller fonts ' + (subset.checked ? 'on' : 'off'), 'ASCII names ' + (ascii.checked ? 'on' : 'off')];
  if (mode === 'restore') opts.push('modernize ' + (modernize.checked ? 'on' : 'off'));
  L.push('- Options: ' + opts.join(', '));
  if (selectedFile) {
    L.push('- Book: ' + (withName ? selectedFile.name + ', ' : '') + rpSize(selectedFile.size) +
      (selectedFile.type ? ', ' + selectedFile.type : ''));
  } else {
    L.push('- Book: none picked');
  }
  if (rpState.findings && Object.keys(rpState.findings).length) {
    const f = Object.entries(rpState.findings).sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))
      .map(([k, n]) => n > 1 ? k + ' ×' + n : k);
    L.push('- Findings: ' + f.join(', '));
  }
  if (!rpState.errors.length) L.push('- Errors this visit: none');
  else {
    L.push('- Errors this visit:');
    for (const e of rpState.errors) L.push('  - ' + e.at + ' ' + e.mode + ': ' + e.msg);
  }
  let text = L.join('\n') + '\n';
  if (!withName && selectedFile && selectedFile.name) text = text.split(selectedFile.name).join('[book]');
  return text;
}
// A new-issue address with the report filled in; a report too long for an
// address is cut and says so (Copy has all of it).
function rpIssueUrl(text){
  const v = rpState.version || {};
  const title = 'Problem report: ' + mode + ' (ePubLift web ' + (v.version || '?') + ')';
  const head = 'https://github.com/ePubLift/epublift/issues/new?template=problem_report.md&title=' +
    encodeURIComponent(title) + '&body=';
  const cut = '\n\n_Shortened to fit; the page\'s Copy has the whole report._\n';
  if (head.length + encodeURIComponent(text).length <= 7500) return head + encodeURIComponent(text);
  let body = text;
  while (body && head.length + encodeURIComponent(body + cut).length > 7500) body = body.slice(0, -200);
  return head + encodeURIComponent(body + cut);
}
(function(){
  const dlg = document.getElementById('rpDlg');
  const open = document.getElementById('rpOpen');
  if (!dlg || !open) return;
  const pre = document.getElementById('rpText');
  const line = document.getElementById('rpNoteLine');
  const refresh = () => { pre.textContent = rpText(); };
  open.addEventListener('click', () => {
    refresh();
    line.textContent = T('rp_public');
    if (dlg.showModal) dlg.showModal(); else dlg.setAttribute('open', '');
  });
  document.getElementById('rpNote').addEventListener('input', refresh);
  document.getElementById('rpName').addEventListener('change', refresh);
  document.getElementById('rpClose').addEventListener('click', () => dlg.close());
  document.getElementById('rpCopy').addEventListener('click', async () => {
    try { await navigator.clipboard.writeText(rpText()); line.textContent = T('rp_copied'); }
    catch (_) { line.textContent = T('rp_copy_failed'); }
  });
  document.getElementById('rpGithub').addEventListener('click', () => {
    window.open(rpIssueUrl(rpText()), '_blank', 'noopener');
  });
  document.addEventListener('i18n:change', () => { if (dlg.open) refresh(); });
})();
