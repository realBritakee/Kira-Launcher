// Fills the download buttons and the download page from GitHub's public release list.
// Without an answer (offline, GitHub's hourly limit) every link keeps its plain releases-page target.
(function () {
  'use strict';
  const REPO = 'realBritakee/Kira-Launcher';
  const API = 'https://api.github.com/repos/' + REPO + '/releases?per_page=30';
  const ZIP = /^kira-.+\.zip$/;

  function zipOf(release) {
    return (release.assets || []).find(function (a) { return ZIP.test(a.name); }) || null;
  }

  function megabytes(bytes) {
    return (bytes / 1048576).toFixed(1) + ' MB';
  }

  function day(iso) {
    return new Date(iso).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric' });
  }

  function setText(selector, text) {
    document.querySelectorAll(selector).forEach(function (el) { el.textContent = text; });
  }

  function fillButtons(release, zip) {
    const version = release.tag_name.replace(/^v/, '');
    document.querySelectorAll('[data-download]').forEach(function (a) { a.href = zip.browser_download_url; });
    setText('[data-version]', 'Download ' + version);
    setText('[data-meta]', 'Version ' + version + ', ' + megabytes(zip.size) + ', Windows 10 and 11 (64-bit)');
  }

  function fillRelease(release, zip) {
    const box = document.getElementById('newest');
    if (!box) return;
    setText('[data-name]', release.name || release.tag_name);
    setText('[data-date]', day(release.published_at));
    setText('[data-size]', megabytes(zip.size));
    setText('[data-file]', zip.name);
    const sha = (zip.digest || '').replace(/^sha256:/, '');
    setText('[data-sha]', sha || 'GitHub lists no checksum for this file.');
    box.hidden = false;
  }

  function noteArticle(release) {
    const article = document.createElement('article');
    const title = document.createElement('h3');
    title.textContent = release.name || release.tag_name;
    const when = document.createElement('p');
    when.className = 'when';
    const zip = zipOf(release);
    when.textContent = day(release.published_at) + (zip ? ', ' + megabytes(zip.size) : '');
    const body = document.createElement('div');
    body.className = 'body';
    // body_html is GitHub's own sanitised rendering of the release notes of this repository.
    body.innerHTML = release.body_html || '';
    const link = document.createElement('a');
    link.href = release.html_url;
    link.textContent = zip ? 'Release page and ' + zip.name : 'Release page';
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
      fillButtons(newest, zipOf(newest));
      fillRelease(newest, zipOf(newest));
      fillNotes(releases);
      setText('[data-status]', '');
    })
    .catch(failed);
})();
