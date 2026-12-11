// Fills the download buttons and the download page from GitHub's public release list.
// Without an answer (offline, GitHub's hourly limit) every link keeps its plain releases-page target.
// Each release carries the installer `kira-setup-<version>.exe` (releases after 0.7.1) and the portable `kira-<version>.zip`.
// Its own texts come from lang.js (SiteLang) and are drawn again when the language changes.
(function () {
  'use strict';
  const REPO = 'realBritakee/Kira-Launcher';
  const API = 'https://api.github.com/repos/' + REPO + '/releases?per_page=30';
  const FILES = { setup: /^kira-setup-.+\.exe$/, zip: /^kira-(?!setup-).+\.zip$/ };
  const lang = window.SiteLang;
  const t = lang ? lang.t : function (key) { return key; };
  // 'loading', 'failed' or 'ready'; the releases are the non-draft, non-prerelease ones, newest first.
  const state = { status: 'loading', releases: [] };

  function assetOf(release, kind) {
    return (release.assets || []).find(function (a) { return FILES[kind].test(a.name); }) || null;
  }

  function zipOf(release) {
    return assetOf(release, 'zip');
  }

  function megabytes(bytes) {
    const n = (bytes / 1048576).toLocaleString(lang ? lang.locale() : 'en-GB', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
    return t('size.mb', { n: n });
  }

  function day(iso) {
    return new Date(iso).toLocaleDateString(lang ? lang.locale() : 'en-GB', { day: 'numeric', month: 'long', year: 'numeric' });
  }

  function setText(selector, text, root) {
    (root || document).querySelectorAll(selector).forEach(function (el) { el.textContent = text; });
  }

  function linkTo(selector, asset) {
    document.querySelectorAll(selector).forEach(function (a) {
      if (asset) a.href = asset.browser_download_url;
      a.hidden = !asset;
    });
  }

  // Title area: the main button takes the installer, or the zip for releases without one.
  function fillButtons(release, setup, zip) {
    const version = release.tag_name.replace(/^v/, '');
    document.querySelectorAll('[data-download]').forEach(function (a) { a.href = (setup || zip).browser_download_url; });
    linkTo('[data-download-zip]', setup ? zip : null);
    setText('[data-version]', t('dl.version', { version: version }));
    setText('[data-meta]', setup
      ? t('dl.metaBoth', { version: version, setup: megabytes(setup.size), zip: megabytes(zip.size) })
      : t('dl.metaZip', { version: version, zip: megabytes(zip.size) }));
  }

  function fillFile(kind, asset) {
    const box = document.querySelector('[data-file-box="' + kind + '"]');
    if (!box) return;
    box.querySelectorAll('[data-has-file]').forEach(function (el) { el.hidden = !asset; });
    box.querySelectorAll('[data-no-file]').forEach(function (el) { el.hidden = !!asset; });
    if (!asset) return;
    setText('[data-file]', asset.name, box);
    setText('[data-size]', megabytes(asset.size), box);
    const sha = (asset.digest || '').replace(/^sha256:/, '');
    setText('[data-sha]', sha || t('dl.noChecksum'), box);
    box.querySelectorAll('[data-file-link]').forEach(function (a) { a.href = asset.browser_download_url; });
  }

  function fillRelease(release, setup, zip) {
    const box = document.getElementById('newest');
    if (!box) return;
    setText('[data-name]', release.name || release.tag_name);
    setText('[data-date]', t('dl.published', { date: day(release.published_at) }));
    fillFile('setup', setup);
    fillFile('zip', zip);
    box.hidden = false;
  }

  function noteArticle(release) {
    const article = document.createElement('article');
    const title = document.createElement('h3');
    title.textContent = release.name || release.tag_name;
    const when = document.createElement('p');
    when.className = 'when';
    const zip = zipOf(release);
    const setup = assetOf(release, 'setup');
    const sizes = [setup ? t('notes.installer', { size: megabytes(setup.size) }) : '', zip ? t('notes.zip', { size: megabytes(zip.size) }) : '']
      .filter(Boolean).join(', ');
    when.textContent = day(release.published_at) + (sizes ? ', ' + sizes : '');
    const body = document.createElement('div');
    body.className = 'body';
    // body_html is GitHub's own sanitised rendering of the release notes of this repository.
    body.innerHTML = release.body_html || '';
    const link = document.createElement('a');
    link.href = release.html_url;
    link.textContent = t('notes.link');
    article.append(title, when, body, link);
    return article;
  }

  function fillNotes(releases) {
    const list = document.getElementById('notes');
    if (!list) return;
    list.replaceChildren.apply(list, releases.map(noteArticle));
  }

  // Draws every text this script owns, from what it knows so far.
  function render() {
    if (state.status === 'ready') {
      const newest = state.releases.find(zipOf);
      const setup = assetOf(newest, 'setup');
      fillButtons(newest, setup, zipOf(newest));
      fillRelease(newest, setup, zipOf(newest));
      fillNotes(state.releases);
      setText('[data-status]', '');
      return;
    }
    setText('[data-version]', t('nav.download'));
    setText('[data-meta]', t('hero.meta'));
    setText('[data-status]', t(state.status === 'failed' ? 'dl.failed' : 'dl.loading'));
    const notes = document.querySelector('#notes [data-status]');
    if (notes) notes.textContent = t(state.status === 'failed' ? 'dl.failed' : 'notes.loading');
  }

  document.addEventListener('site-language', render);

  fetch(API, { headers: { Accept: 'application/vnd.github.html+json' } })
    .then(function (r) {
      if (!r.ok) throw new Error('HTTP ' + r.status);
      return r.json();
    })
    .then(function (list) {
      state.releases = list.filter(function (r) { return !r.draft && !r.prerelease; });
      state.status = state.releases.find(zipOf) ? 'ready' : 'failed';
    })
    .catch(function () { state.status = 'failed'; })
    .then(function () { return lang ? lang.ready : null; })
    .then(render);
})();

// The screenshots on the home page open large over the page (click, Enter or Space; Esc, the button or a click on
// the dark area closes). The picture in the demo box is left to demo-frame.js.
(function () {
  'use strict';
  const shots = Array.from(document.querySelectorAll('.shot img:not(.demo-still)'));
  if (!shots.length) return;
  const lang = window.SiteLang;
  const t = lang ? lang.t : function (key) { return key; };
  let layer = null;
  let big = null;
  let closer = null;
  let from = null;

  function build() {
    layer = document.createElement('div');
    layer.className = 'zoom';
    layer.hidden = true;
    big = document.createElement('img');
    big.className = 'zoom-image';
    closer = document.createElement('button');
    closer.type = 'button';
    closer.className = 'zoom-close';
    closer.innerHTML = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" ' +
      'stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>';
    layer.append(big, closer);
    document.body.append(layer);
    closer.addEventListener('click', close);
    layer.addEventListener('click', function (e) { if (e.target !== big) close(); });
  }

  function labels() {
    shots.forEach(function (img) { img.setAttribute('aria-label', t('shot.open') + ': ' + img.alt); });
    if (closer) {
      closer.setAttribute('aria-label', t('shot.close'));
      closer.title = t('shot.close');
    }
  }

  function open(img) {
    if (!layer) {
      build();
      labels();
    }
    from = img;
    big.src = img.currentSrc || img.src;
    big.alt = img.alt;
    layer.hidden = false;
    document.body.classList.add('demo-open');
    closer.focus();
  }

  function close() {
    if (!layer || layer.hidden) return;
    layer.hidden = true;
    document.body.classList.remove('demo-open');
    if (from) from.focus();
  }

  shots.forEach(function (img) {
    img.classList.add('zoomable');
    img.tabIndex = 0;
    img.setAttribute('role', 'button');
    img.addEventListener('click', function () { open(img); });
    img.addEventListener('keydown', function (e) {
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        open(img);
      }
    });
  });
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape') close();
  });
  document.addEventListener('site-language', labels);
  labels();
})();
