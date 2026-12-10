'use strict';
// The "What's new" window (a second window of the launcher): the last releases of the public repository.
// Release notes are Markdown from GitHub; they are shown as text built with textContent only (never HTML).

const invoke = window.__TAURI__.core.invoke;
const $ = (id) => document.getElementById(id);

function el(tag, cls, text) {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text !== undefined) node.textContent = text;
  return node;
}

/** `code` and **bold** inside one line, as text nodes and elements. */
function inline(parent, text) {
  const parts = text.split(/(`[^`]+`|\*\*[^*]+\*\*)/);
  for (const part of parts) {
    if (!part) continue;
    if (part.startsWith('`') && part.endsWith('`') && part.length > 2) parent.append(el('code', 'cl-code', part.slice(1, -1)));
    else if (part.startsWith('**') && part.endsWith('**') && part.length > 4) parent.append(el('strong', '', part.slice(2, -2)));
    else parent.append(part);
  }
}

/** The Markdown of a release (headings, bullet lists, paragraphs) as elements. */
function notesBox(markdown) {
  const box = el('div', 'cl-notes');
  let list = null;
  let paragraph = [];
  const endParagraph = () => {
    if (paragraph.length) {
      const p = el('p', 'cl-p');
      inline(p, paragraph.join(' '));
      box.append(p);
      paragraph = [];
    }
  };
  for (const raw of markdown.split('\n')) {
    const line = raw.trimEnd();
    const bullet = /^\s*[-*]\s+(.*)$/.exec(line);
    const heading = /^#{1,6}\s+(.*)$/.exec(line);
    if (bullet) {
      endParagraph();
      if (!list) {
        list = el('ul', 'cl-list-items');
        box.append(list);
      }
      const item = el('li');
      inline(item, bullet[1]);
      list.append(item);
      continue;
    }
    list = null;
    if (heading) {
      endParagraph();
      const h = el('h3', 'cl-h');
      inline(h, heading[1]);
      box.append(h);
    } else if (line.trim() === '') {
      endParagraph();
    } else {
      paragraph.push(line.trim());
    }
  }
  endParagraph();
  return box;
}

function dateText(iso) {
  const date = new Date(iso);
  if (!iso || Number.isNaN(date.getTime())) return '';
  return date.toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric' });
}

function entryBox(e) {
  const box = el('article', e.current ? 'cl-entry is-current' : 'cl-entry');
  const head = el('div', 'cl-entry-head');
  const name = el('div', 'cl-entry-name');
  name.append(el('h2', 'cl-version', `Kira ${e.version}`));
  if (e.current) name.append(el('span', 'tag tag-kira', 'You have this'));
  const when = dateText(e.published);
  if (when) name.append(el('span', 'cl-date', when));
  head.append(name);
  const open = el('button', 'btn cl-open', 'Open on GitHub');
  open.type = 'button';
  open.title = e.url;
  open.addEventListener('click', () => invoke('open_release', { url: e.url }).catch((err) => showError(String(err))));
  head.append(open);
  box.append(head);
  box.append(e.notes ? notesBox(e.notes) : el('p', 'cl-empty', 'This release has no notes.'));
  return box;
}

function showError(text) {
  const box = $('cl-error');
  box.textContent = text;
  box.hidden = !text;
}

function limitText(until) {
  const time = new Date(until * 1000).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });
  return `GitHub's limit for this PC is used up until ${time}. This is the last list Kira kept.`;
}

async function load(ask) {
  const refresh = $('cl-refresh');
  refresh.disabled = true;
  showError('');
  try {
    const view = await invoke('changelog', { ask });
    const list = $('cl-list');
    list.replaceChildren(...view.entries.map(entryBox));
    const current = view.entries.find((e) => e.current);
    $('cl-lead').textContent = current
      ? `The last ${view.entries.length} releases. You have Kira ${current.version}.`
      : `The last ${view.entries.length} releases.`;
    const note = view.note || (view.limited_until ? limitText(view.limited_until) : '');
    $('cl-note').textContent = note;
    $('cl-note').hidden = !note;
  } catch (e) {
    $('cl-lead').textContent = 'The release notes could not be read.';
    showError(String(e));
  }
  refresh.disabled = false;
}

$('cl-refresh').addEventListener('click', () => load(true));
document.addEventListener('keydown', (ev) => {
  if (ev.key === 'Escape') window.__TAURI__.window.getCurrentWindow().close();
});
load(false);
