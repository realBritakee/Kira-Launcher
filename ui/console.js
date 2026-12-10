'use strict';
// The console window (Z1b, a second window of the launcher): the running game's lines, Kira's own and the
// game log's, as plain text. The launcher closes this window when the game ends.

const invoke = window.__TAURI__.core.invoke;
const $ = (id) => document.getElementById(id);
const MAX_SHOWN = 2000;
const POLL_MS = 1000;
let next = null; // null: from the run's first line
let all = []; // every line shown, for Copy

function lineClass(line) {
  if (line.startsWith('> ')) return 'l-cmd';
  if (/\b(ERROR|error|panicked)\b/.test(line)) return 'l-err';
  if (/\bWARN\b/.test(line)) return 'l-warn';
  return '';
}

function addLines(lines) {
  if (!lines.length) return;
  const box = $('co-lines');
  const frag = document.createDocumentFragment();
  for (const line of lines) {
    const row = document.createElement('div');
    row.className = lineClass(line);
    row.textContent = line;
    frag.appendChild(row);
  }
  box.appendChild(frag);
  all = all.concat(lines).slice(-MAX_SHOWN);
  while (box.childElementCount > MAX_SHOWN) box.firstElementChild.remove();
  if ($('co-follow').checked) box.scrollTop = box.scrollHeight;
}

function showError(text) {
  $('co-error').textContent = text;
  $('co-error').hidden = !text;
}

function showRun(view) {
  const name = view.run_name || t('co.game');
  $('co-run').textContent = t(view.running ? 'co.running' : 'co.ended', { name });
  $('co-run').title = view.log || '';
  $('co-dot').classList.toggle('is-on', view.running);
}

async function tick() {
  try {
    const view = await invoke('console_lines', next === null ? {} : { since: next });
    next = view.next;
    addLines(view.lines);
    showRun(view);
    showError('');
  } catch (e) {
    showError(String(e));
  }
  setTimeout(tick, POLL_MS);
}

// Copied through a hidden text box and the copy command, as on the launcher's PC page.
function copyLines() {
  const box = document.createElement('textarea');
  box.className = 'copy-box';
  box.value = all.join('\n');
  document.body.append(box);
  box.select();
  const copied = document.execCommand('copy');
  box.remove();
  $('co-copy').textContent = copied ? t('co.copied') : t('co.copy.failed');
  setTimeout(() => { $('co-copy').textContent = t('co.copy'); }, 2000);
}

$('co-copy').addEventListener('click', copyLines);
// No Windows frame: Kira's own buttons; the top row drags the window (data-tauri-drag-region).
$('win-min').addEventListener('click', () => window.__TAURI__.window.getCurrentWindow().minimize());
$('win-close').addEventListener('click', () => window.__TAURI__.window.getCurrentWindow().close());
$('co-show').addEventListener('click', () => invoke('show_kira').catch((e) => showError(String(e))));
$('co-follow').addEventListener('change', () => {
  if ($('co-follow').checked) $('co-lines').scrollTop = $('co-lines').scrollHeight;
});

async function start() {
  const info = await invoke('info');
  await I18n.use(info.language).catch((e) => console.error(e));
  tick();
}

start().catch((e) => showError(String(e)));
