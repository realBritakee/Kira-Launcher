// Fills the download buttons and the download page from GitHub's public release list.
// Without an answer (offline, GitHub's hourly limit) every link keeps its plain releases-page target.
// Each release carries the installer `kira-setup-<version>.exe` (releases after 0.7.1) and the portable `kira-<version>.zip`.
(function () {
  'use strict';
  const REPO = 'realBritakee/Kira-Launcher';
  const API = 'https://api.github.com/repos/' + REPO + '/releases?per_page=30';
  const FILES = { setup: /^kira-setup-.+\.exe$/, zip: /^kira-(?!setup-).+\.zip$/ };

  function assetOf(release, kind) {
    return (release.assets || []).find(function (a) { return FILES[kind].test(a.name); }) || null;
  }

  function zipOf(release) {
    return assetOf(release, 'zip');
  }

  function megabytes(bytes) {
    return (bytes / 1048576).toFixed(1) + ' MB';
  }

  function day(iso) {
    return new Date(iso).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric' });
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
    setText('[data-version]', 'Download ' + version);
    const sizes = setup
      ? 'installer ' + megabytes(setup.size) + ', portable zip ' + megabytes(zip.size)
      : 'portable zip ' + megabytes(zip.size);
    setText('[data-meta]', 'Version ' + version + ': ' + sizes + '. Windows 10 and 11 (64-bit)');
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
    setText('[data-sha]', sha || 'GitHub lists no checksum for this file.', box);
    box.querySelectorAll('[data-file-link]').forEach(function (a) { a.href = asset.browser_download_url; });
  }

  function fillRelease(release, setup, zip) {
    const box = document.getElementById('newest');
    if (!box) return;
    setText('[data-name]', release.name || release.tag_name);
    setText('[data-date]', day(release.published_at));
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
    const sizes = [setup ? 'installer ' + megabytes(setup.size) : '', zip ? 'zip ' + megabytes(zip.size) : '']
      .filter(Boolean).join(', ');
    when.textContent = day(release.published_at) + (sizes ? ', ' + sizes : '');
    const body = document.createElement('div');
    body.className = 'body';
    // body_html is GitHub's own sanitised rendering of the release notes of this repository.
    body.innerHTML = release.body_html || '';
    const link = document.createElement('a');
    link.href = release.html_url;
    link.textContent = 'Release page and downloads';
    article.append(title, when, body, link);
    return article;
  }

  function fillNotes(releases) {
    const list = document.getElementById('notes');
    if (!list) return;
    list.replaceChildren.apply(list, releases.map(noteArticle));
  }

  function failed() {
    setText('[data-status]', 'The release list could not be loaded right now. All releases are on GitHub.');
  }

  fetch(API, { headers: { Accept: 'application/vnd.github.html+json' } })
    .then(function (r) {
      if (!r.ok) throw new Error('HTTP ' + r.status);
      return r.json();
    })
    .then(function (list) {
      const releases = list.filter(function (r) { return !r.draft && !r.prerelease; });
      const newest = releases.find(zipOf);
      if (!newest) return failed();
      const setup = assetOf(newest, 'setup');
      fillButtons(newest, setup, zipOf(newest));
      fillRelease(newest, setup, zipOf(newest));
      fillNotes(releases);
      setText('[data-status]', '');
    })
    .catch(failed);
})();
