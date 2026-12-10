'use strict';
// The first-start setup window (SG, a second window of the launcher): Game, PC, Runtime and Options as
// four screens, one at a time with Back / Next, and "Done" on the last. Step 1 finds the game on every drive and saves the chosen copy; nothing is
// written into a game folder. Closing the window (Done or its X) marks the setup as seen.

const invoke = window.__TAURI__.core.invoke;
const $ = (id) => document.getElementById(id);

// found: checked copies ({ exe, version, note }), the saved one first when the search missed it.
const game = { found: [], chosen: '', busy: true };

function el(tag, cls, text) {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text !== undefined) node.textContent = text;
  return node;
}

const sameFile = (a, b) => a.toLowerCase() === b.toLowerCase();

function showGameError(text) {
  $('su-game-error').textContent = text;
  $('su-game-error').hidden = !text;
}

/** One copy of the game as a choice: its program, version and note. */
function gameChoice(entry) {
  const chosen = sameFile(entry.exe, game.chosen);
  const button = el('button', 'su-choice');
  button.type = 'button';
  button.disabled = game.busy;
  button.setAttribute('role', 'radio');
  button.setAttribute('aria-checked', String(chosen));
  button.append(el('span', 'su-path', entry.exe));
  button.append(el('span', 'su-meta', entry.version ? `Version ${entry.version}` : 'Version not known'));
  if (entry.note) button.append(el('span', 'su-meta su-note', entry.note));
  button.addEventListener('click', () => { if (!chosen) chooseGame(entry.exe); });
  return button;
}

function gameState(done) {
  const count = game.found.length;
  if (game.busy) return count ? 'Checking the game...' : 'Searching your drives for the game...';
  if (done && count > 1) return 'Kira starts the marked copy: click another to change it.';
  if (done) return 'Kira starts this game.';
  if (count) return 'Click the copy Kira should start.';
  return 'No game found in the usual places. Choose its folder, or its program if it has another name.';
}

function drawGames() {
  const done = game.found.some((g) => sameFile(g.exe, game.chosen));
  $('su-games').replaceChildren(...game.found.map(gameChoice));
  $('su-games').hidden = !game.found.length;
  $('su-game').classList.toggle('is-done', done && !game.busy);
  $('su-game-state').textContent = gameState(done);
  $('su-folder').disabled = game.busy;
  $('su-exe').disabled = game.busy;
}

/** Adds a checked copy to the list once (one the search did not find goes first). */
function remember(entry) {
  if (!game.found.some((g) => sameFile(g.exe, entry.exe))) game.found.unshift(entry);
}

/** Checks and saves `path` as the game Kira starts; a failed check is shown and nothing is saved. */
async function chooseGame(path) {
  game.busy = true;
  showGameError('');
  drawGames();
  try {
    const entry = await invoke('set_game', { path });
    remember(entry);
    game.chosen = entry.exe;
  } catch (e) {
    showGameError(String(e));
  } finally {
    game.busy = false;
    drawGames();
  }
}

/** "Choose folder" (`folder`) and "Choose the exe". */
async function chooseOther(folder) {
  showGameError('');
  try {
    const path = await invoke('choose_game', { folder });
    if (path) await chooseGame(path);
  } catch (e) {
    showGameError(String(e));
  }
}

/** The saved game and every copy in the usual places. Only when the saved game file is missing is the
 *  first copy found chosen by itself; a saved file that fails the check stays until the player chooses. */
async function loadGames() {
  const info = await invoke('info');
  let saved = null;
  let problem = '';
  if (info.game_found) {
    saved = await invoke('check_game', { path: info.game }).catch((e) => { problem = String(e); return null; });
  }
  game.found = await invoke('find_games');
  game.chosen = info.game_found ? info.game : '';
  if (saved) remember(saved);
  game.busy = false;
  drawGames();
  if (problem) showGameError(`The saved game file did not pass the check. ${problem}`);
  if (!info.game_found && game.found.length) await chooseGame(game.found[0].exe);
}

function showError(id, text) {
  $(id).textContent = text ? String(text) : '';
  $(id).hidden = !text;
}

// ---- 2 Your PC: graphics card, its memory and driver from the PC check, and the suggested runtime.

const PC_FACTS = [['gpu.name', 'Graphics card'], ['gpu.vram', 'Video memory'], ['gpu.driver', 'Driver']];

function drawPc(report) {
  const facts = PC_FACTS.map(([id, label]) => [label, (report.details.find((d) => d.id === id) || {}).detail]);
  $('su-pc-facts').replaceChildren(...facts.filter(([, v]) => v).flatMap(([label, v]) => [el('dt', '', label), el('dd', '', v)]));
  $('su-pc-facts').hidden = false;
  const driver = report.checks.find((c) => c.id === 'driver' && c.verdict !== 'ok');
  $('su-pc-warn').textContent = driver ? `${driver.title}: ${driver.detail}` : '';
  $('su-pc-warn').hidden = !driver;
  $('su-pc-state').textContent = 'Checked. The full check is on the Stats page.';
  $('su-pc').classList.add('is-done');
}

function drawSuggestion() {
  const name = runtimeName(rt.suggested);
  if (!name) return;
  const line = $('su-pc-suggest');
  line.replaceChildren('Kira suggests ', el('strong', '', name), ' for this card.');
  line.hidden = false;
}

async function loadPc() {
  try {
    drawPc(await invoke('pc_check'));
  } catch (e) {
    $('su-pc-state').textContent = 'The PC check did not finish.';
    showError('su-pc-error', e);
  }
}

// ---- 3 Runtime: the chosen runtime with Install and its progress; "Choose another" lists the mains.

// The main runtimes (CNF's three builds first), as on the Runtimes page.
const MAINS = ['cnf-amd', 'larp', 'cnf', 'darner', 'revictory'];
const WORKING = ['checking', 'downloading', 'installing'];
const rt = { list: [], chosen: '', suggested: '', open: false, timer: 0 };

const runtimeOf = (id) => rt.list.find((r) => r.id === id);
const runtimeName = (id) => (runtimeOf(id) || {}).name || '';
const mb = (bytes) => `${Math.round(bytes / 1048576)} MB`;
const busy = () => rt.list.some((r) => ['downloading', 'installing'].includes(r.phase));

/** The chosen runtime's line under its name. */
function runtimeText(r) {
  if (r.phase === 'downloading') {
    const pct = r.total ? Math.floor((r.done * 100) / r.total) : 0;
    return `Downloading: ${pct} % (${mb(r.done)} of ${mb(r.total)})`;
  }
  if (r.phase === 'installing') return 'Installing...';
  if (r.installed) return r.update ? `Installed: ${r.installed}. A newer version is on the Runtimes page.` : `Installed: ${r.installed}`;
  if (r.phase === 'checking') return 'Not installed. Looking for the newest version...';
  if (!r.feed) return 'Not installed. Kira builds it from the author\'s src.zip: choose that file.';
  if (r.release) return `Not installed. Newest version ${r.release.tag}, ${mb(r.release.size)}.`;
  return 'Not installed.';
}

function drawProgress(r) {
  const on = ['downloading', 'installing'].includes(r.phase);
  $('su-rt-progress').hidden = !on;
  const pct = r.phase === 'installing' || !r.total ? 100 : (r.done * 100) / r.total;
  $('su-rt-fill').style.width = `${on ? pct : 0}%`;
}

function drawChosen() {
  const r = runtimeOf(rt.chosen);
  $('su-rt-name').textContent = r ? r.name : rt.chosen;
  $('su-rt-text').textContent = r ? runtimeText(r) : 'Looking for the newest versions...';
  if (r) drawProgress(r);
  const failed = r && r.phase === 'failed' && !r.installed;
  showError('su-rt-error', failed || (r && r.only_test) ? r.note : '');
  const install = $('su-install');
  install.textContent = r && !r.feed && !r.added ? 'Install from file' : 'Install';
  install.hidden = !!(r && r.installed);
  install.disabled = !r || busy() || r.phase === 'checking' || (r.feed && !r.release);
  $('su-runtime').classList.toggle('is-done', !!(r && r.installed));
}

function runtimeChoice(id) {
  const r = runtimeOf(id);
  const button = el('button', 'su-choice');
  button.type = 'button';
  button.disabled = busy();
  button.setAttribute('role', 'radio');
  button.setAttribute('aria-checked', String(id === rt.chosen));
  button.append(el('span', 'su-now-name', r.name));
  button.append(el('span', 'su-meta', r.installed ? `Installed: ${r.installed}` : 'Not installed'));
  if (id === rt.suggested) button.append(el('span', 'tag tag-kira', 'Best for your card'));
  button.addEventListener('click', () => { if (id !== rt.chosen) chooseRuntime(id); });
  return button;
}

function drawRuntimes() {
  drawChosen();
  const ids = MAINS.filter(runtimeOf);
  $('su-runtimes').replaceChildren(...ids.map(runtimeChoice));
  $('su-runtimes').hidden = !rt.open;
  $('su-rt-other').setAttribute('aria-expanded', String(rt.open));
  $('su-rt-other').textContent = rt.open ? 'Hide the list' : 'Choose another';
}

/** Reads every runtime's status; keeps reading every 0.7 s while a check or install runs. */
async function refreshRuntimes() {
  clearTimeout(rt.timer);
  rt.list = await invoke('runtime_states');
  drawRuntimes();
  drawSuggestion();
  if (rt.list.some((r) => WORKING.includes(r.phase))) {
    rt.timer = setTimeout(() => refreshRuntimes().catch((e) => showError('su-rt-error', e)), 700);
    return;
  }
  loadMods();
}

async function chooseRuntime(id) {
  showError('su-rt-error', '');
  try {
    await invoke('set_runtime', { id });
    rt.chosen = id;
    drawRuntimes();
    loadMods();
  } catch (e) {
    showError('su-rt-error', e);
  }
}

/** "Install": the same install as on the Runtimes page; CNF Original asks for its src.zip. */
async function installRuntime() {
  const r = runtimeOf(rt.chosen);
  if (!r) return;
  showError('su-rt-error', '');
  $('su-install').disabled = true;
  try {
    if (!r.feed && !r.added) await invoke('install_runtime_file', { id: r.id });
    else await invoke('install_runtime', { id: r.id });
  } catch (e) {
    showError('su-rt-error', e);
  }
  await refreshRuntimes();
}

async function loadRuntimes(info) {
  rt.chosen = info.runtime;
  rt.suggested = info.suggested_runtime;
  // Looks for the newest releases; a check or install already running is fine.
  await invoke('check_runtimes').catch(() => {});
  await refreshRuntimes();
}

// ---- 4 Options: the Settings switches, saved at once; the check mark once the card was seen.

async function flip(button, command, args = {}) {
  const on = button.getAttribute('aria-checked') !== 'true';
  showError('su-opt-error', '');
  button.disabled = true;
  try {
    await invoke(command, { ...args, on });
    button.setAttribute('aria-checked', String(on));
    $('su-options').classList.add('is-done');
  } catch (e) {
    showError('su-opt-error', e);
  } finally {
    button.disabled = false;
  }
}

/** The chosen runtime's "Mods on" (its VISE); without VISE there is nothing to switch yet. */
async function loadMods() {
  const id = rt.chosen;
  const vise = await invoke('vise_info', { runtime: id }).catch(() => ({ installed: null }));
  if (id !== rt.chosen) return;
  const on = vise.installed;
  $('su-mods').hidden = !on;
  if (on) $('su-mods').setAttribute('aria-checked', String(!!on.enabled));
  $('su-mods-text').textContent = on
    ? `Mods through VISE for ${runtimeName(id) || id}.`
    : 'Mods run through VISE, which the Mods page adds once the runtime is installed.';
}

async function loadOptions(info) {
  const playtime = await invoke('playtime_summary');
  $('su-hide').setAttribute('aria-checked', String(!!info.hide_while_playing));
  $('su-console').setAttribute('aria-checked', String(!!info.console_window));
  $('su-playtime').setAttribute('aria-checked', String(!!playtime.enabled));
  for (const id of ['su-hide', 'su-console', 'su-playtime']) $(id).disabled = false;
}

// ---- One screen per step: the step row at the top, Back / Next at the bottom, Done on the last step.

const STEPS = ['su-game', 'su-pc', 'su-runtime', 'su-options'];
let step = 0;

function tick() {
  const ns = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(ns, 'svg');
  svg.setAttribute('class', 'i');
  svg.setAttribute('viewBox', '0 0 24 24');
  const path = document.createElementNS(ns, 'path');
  path.setAttribute('d', 'M20 6 9 17l-5-5');
  svg.append(path);
  return svg;
}

function navStep(id, i) {
  const card = $(id);
  const done = card.classList.contains('is-done');
  const button = el('button', 'su-nav-step');
  button.type = 'button';
  button.classList.toggle('is-current', i === step);
  button.classList.toggle('is-done', done);
  if (i === step) button.setAttribute('aria-current', 'step');
  const num = el('span', 'su-nav-num');
  num.append(done ? tick() : String(i + 1));
  button.append(num, el('span', '', card.querySelector('.su-title').textContent));
  button.addEventListener('click', () => showStep(i));
  return button;
}

function drawNav() {
  $('su-nav').replaceChildren(...STEPS.map(navStep));
}

function showStep(i) {
  step = i;
  STEPS.forEach((id, n) => { $(id).hidden = n !== i; });
  const last = i === STEPS.length - 1;
  $('su-back').hidden = i === 0;
  $('su-next').hidden = last;
  $('su-done').hidden = !last;
  // Options has defaults: seeing its screen is enough.
  if (STEPS[i] === 'su-options') $('su-options').classList.add('is-done');
  drawNav();
  document.querySelector('.su').scrollTop = 0;
}

/** The step row follows each card's check mark. */
function watchSteps() {
  const redraw = new MutationObserver(drawNav);
  for (const id of STEPS) redraw.observe($(id), { attributes: true, attributeFilter: ['class'] });
}

async function loadRest() {
  const info = await invoke('info');
  await Promise.all([
    loadOptions(info).catch((e) => showError('su-opt-error', e)),
    loadRuntimes(info).catch((e) => showError('su-rt-error', e)),
    loadPc(),
  ]);
}

function start() {
  // No Windows frame: Kira's own buttons; the bar drags the window (data-tauri-drag-region).
  const win = window.__TAURI__.window.getCurrentWindow();
  $('win-min').addEventListener('click', () => win.minimize());
  $('win-close').addEventListener('click', () => win.close());
  $('su-folder').addEventListener('click', () => chooseOther(true));
  $('su-exe').addEventListener('click', () => chooseOther(false));
  $('su-install').addEventListener('click', installRuntime);
  $('su-rt-other').addEventListener('click', () => { rt.open = !rt.open; drawRuntimes(); });
  $('su-hide').addEventListener('click', (e) => flip(e.currentTarget, 'set_hide_while_playing'));
  $('su-console').addEventListener('click', (e) => flip(e.currentTarget, 'set_console_window'));
  $('su-playtime').addEventListener('click', (e) => flip(e.currentTarget, 'set_playtime'));
  $('su-mods').addEventListener('click', (e) => flip(e.currentTarget, 'set_vise', { runtime: rt.chosen }));
  $('su-done').addEventListener('click', () => invoke('setup_done').catch((e) => showError('su-opt-error', e)));
  $('su-back').addEventListener('click', () => showStep(Math.max(0, step - 1)));
  $('su-next').addEventListener('click', () => showStep(Math.min(STEPS.length - 1, step + 1)));
  drawGames();
  watchSteps();
  showStep(0);
  loadGames().catch((e) => {
    game.busy = false;
    drawGames();
    showGameError(String(e));
  });
  loadRest();
}

start();
