// Kira Launcher page: asks the launcher (Rust) for its state twice a second.
'use strict';

const invoke = window.__TAURI__.core.invoke;
const $ = (id) => document.getElementById(id);
const MAX_SHOWN = 2000;
// The number of wallpapers comes from img/walls.js (made by assets.ps1); 0 without it.
const WALLPAPERS = Number(window.KIRA_WALLPAPERS) || 0;
// Optional focus point (x% y%) per wallpaper for crop and zoom; the loading screens are 16:9 and centred,
// so none is set now and every picture uses the centre.
const WALL_FOCUS = [];

let next = 0;
let busy = false;
let presets = [];
let ownVersion = '';
let gameFound = false;
let runtimeList = [];
let chosen = 'cnf-amd';
let last = { running: false, exit: null, run_name: '', pid: null };

const RUNTIME_HINTS = {
  darner: 'The official Darner build. Takes the preset, but its own F1 picture settings may win over it.',
  revictory: "Opens ReVIctory's own launcher: choose its settings there and press PLAY. Presets do not apply.",
  cnf: "The real CNF, built by Kira from its author's source. It reads options.ini in its folder and F10 in the game. Presets do not apply.",
  larp: 'LarpCity, a fork of CNF. Change its settings with F10 in the game. Presets do not apply.',
  'cnf-amd': "A fork of LarpCity for Radeon cards. It reads options.ini in its folder and F10 in the game. Presets do not apply.",
};
const RUNTIME_TILES = { darner: 'D', revictory: 'RV', cnf: 'C', larp: 'LC', 'cnf-amd': 'CA', 'cnf-group': 'C' };
// Runtimes that take their settings from their own menu, not from Kira's presets.
const OWN_SETTINGS = ['revictory', 'cnf', 'larp', 'cnf-amd'];
// The CNF page's builds, in its order; all start as the console chosen there or on PLAY.
const CNF_IDS = ['cnf', 'larp', 'cnf-amd'];
// Runtimes without a release page: installed from a file (CNF Original: the author's src.zip, built by Kira).
const FROM_FILE = ['cnf'];
const PAGES = ['play', 'runtimes', 'watcher', 'stats', 'settings', 'cnfset', 'profiles', 'mods', 'crash'];
let pageNow = 'play';

function el(tag, cls, text) {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text) node.textContent = text;
  return node;
}

// The red banner: closes with its cross, or by itself after ERROR_SECONDS (counted down beside it).
const ERROR_SECONDS = 8;
let errorTimer = null;

function showError(text) {
  const box = $('error');
  clearInterval(errorTimer);
  errorTimer = null;
  $('error-text').textContent = text || '';
  box.hidden = !text;
  if (!text) return;
  let left = ERROR_SECONDS;
  $('error-count').textContent = `${left} s`;
  errorTimer = setInterval(() => {
    left -= 1;
    if (left <= 0) {
      showError('');
      return;
    }
    $('error-count').textContent = `${left} s`;
  }, 1000);
}

function showPage(name) {
  pageNow = name;
  for (const page of PAGES) $(`page-${page}`).hidden = page !== name;
  for (const link of document.querySelectorAll('[data-page]')) {
    link.classList.toggle('is-active', link.dataset.page === name);
  }
  updateMedia();
  if (name === 'watcher' && watchSource === 'pw') loadBoard(false);
  if (name === 'watcher' && watchSource === 'bw') loadBuildWatch(false);
  // The Runtimes page asks Stats for the graphics card too: "Best for your card" follows it.
  if (['stats', 'runtimes'].includes(name) && !pcChecked) runPcCheck();
  if (name === 'stats') startLive(); else stopLive();
  if (name === 'settings') loadBuildTools().catch((e) => showError(String(e)));
  if (name === 'mods') openMods();
  if (name === 'crash') loadCrash();
  if (['runtimes', 'watcher'].includes(name) && !runtimesChecked) {
    runtimesChecked = true;
    act('check_runtimes');
  }
}

// Every runtime PLAY can start: the runtimes of the Runtimes page, CNF (the main runtime) first.
function runtimeOptions() {
  const options = runtimeList.map((r) => ({ id: r.id, name: r.name, ok: !!r.installed, tag: r.installed }));
  const cnfFirst = (o) => (CNF_IDS.includes(o.id) ? 0 : 1);
  return options.sort((a, b) => cnfFirst(a) - cnfFirst(b));
}

// CNF (Original, LarpCity, AMD optimized) is one sidebar entry; PLAY's Version choice picks inside
// the group. The saved runtime stays the member's id (launcher.json unchanged). The group's id is
// not a runtime id ("cnf" is CNF Original's).
const GROUPS = [
  { id: 'cnf-group', name: 'CNF', members: ['cnf', 'larp', 'cnf-amd'], missing: 'not installed' },
];
// Per CNF build: the Version choice's label, the full name, the hint under it.
const VERSIONS = {
  cnf: ['Original', 'CNF Original', "The real CNF, built by Kira from its author's source"],
  larp: ['LarpCity', 'LarpCity', 'A fork of CNF, by gamingwithhomie (now LarpCity)'],
  'cnf-amd': ['AMD optimized', 'CNF AMD optimized', 'A fork of LarpCity for Radeon cards, by iceboerg00'],
};
const groupOf = (id) => GROUPS.find((g) => g.members.includes(id));
// The member each group's entry starts last; CNF starts with the build for this PC's card.
const groupPick = {};
const pickOf = (g) => groupPick[g.id] || (g.id === 'cnf-group' ? recommendedCnf() : g.members[0]);
// The name PLAY shows: "CNF AMD optimized", "ReVIctory".
const displayName = (o) => (VERSIONS[o.id] ? VERSIONS[o.id][1] : o.name);

// Sidebar: one entry per group (its chosen member) and the other runtimes; the chosen one has the orange bar.
function sideOptions() {
  const all = runtimeOptions();
  const side = [];
  for (const o of all) {
    const g = groupOf(o.id);
    if (!g) {
      side.push({ ...o, icon: o.id });
      continue;
    }
    if (side.some((s) => s.id === g.id)) continue;
    const pick = all.find((x) => x.id === pickOf(g)) || o;
    side.push({ ...pick, id: g.id, name: g.name, icon: pick.id, missing: g.missing });
  }
  return side;
}

// PLAY's Version field: the members of the chosen runtime's group.
function showVersions(options) {
  const g = groupOf(chosen);
  $('kira-version-field').hidden = !g;
  $('console-field').hidden = !CNF_IDS.includes(chosen) && !addedOf(chosen); // {console} of a start command
  $('profile-field').hidden = !CNF_IDS.includes(chosen);
  $('open-settings').hidden = !CNF_IDS.includes(chosen);
  showConsole();
  if (!g) return;
  const select = $('kira-version');
  const versions = g.members.map((id) => options.find((o) => o.id === id)).filter(Boolean);
  const label = (o) => (o.ok ? VERSIONS[o.id][0] : `${VERSIONS[o.id][0]} (${g.missing})`);
  const same = select.options.length === versions.length && versions.every((o, i) => select.options[i].value === o.id);
  if (!same) select.replaceChildren(...versions.map((o) => new Option(label(o), o.id)));
  versions.forEach((o, i) => { select.options[i].textContent = label(o); });
  select.value = chosen;
  select.disabled = last.running || busy;
  const nvidiaOnly = chosen === 'cnf' && cardMaker() === 'amd' ? ' For NVIDIA cards: it crashes on Radeon cards.' : '';
  $('kira-version-hint').textContent = VERSIONS[chosen][2] + nvidiaOnly;
}

function runtimeItem(option) {
  const item = el('button', 'rt-item');
  item.type = 'button';
  item.dataset.id = option.id;
  const tile = el('span', 'rt-tile', RUNTIME_TILES[option.id] || option.name.slice(0, 2));
  item.append(tile, el('span', 'rt-name', option.name));
  item.title = option.name;
  item.addEventListener('click', () => {
    const g = GROUPS.find((x) => x.id === option.id);
    chooseRuntime(g ? pickOf(g) : option.id);
    showPage('play');
  });
  return item;
}

// An installed runtime shows its own program's icon (asked once per installed version);
// letters while it loads, when it is not installed, or when its program has no icon.
const iconFor = {};

// The game's logo (assets.ps1 `img/gta-logo.png`): CNF's sidebar icon and above PLAY's title.
// null while it loads, then true or false (a build from the public source has none).
const GAME_LOGO = 'img/gta-logo.png';
let gameLogo = null;

function loadGameLogo() {
  const probe = new Image();
  probe.onload = () => {
    gameLogo = true;
    $('game-logo').src = GAME_LOGO;
    $('game-logo').hidden = false;
    document.querySelectorAll('.rt-item[data-id="cnf-group"] .rt-tile').forEach((t) => { t.dataset.icon = ''; });
  };
  probe.onerror = () => { gameLogo = false; };
  probe.src = GAME_LOGO;
}

function showGameLogoTile(tile) {
  if (tile.dataset.icon === 'game-logo') return;
  tile.dataset.icon = 'game-logo';
  const img = el('img');
  img.src = GAME_LOGO;
  img.alt = '';
  tile.classList.add('has-icon', 'game-logo-tile');
  tile.replaceChildren(img);
}

function showRuntimeIcon(tile, o) {
  if (o.id === 'cnf-group' && gameLogo) {
    showGameLogoTile(tile);
    return;
  }
  const key = o.ok ? `${o.icon}:${o.tag}` : '';
  if (tile.dataset.icon === key) return;
  tile.dataset.icon = key;
  if (key && !(key in iconFor)) {
    iconFor[key] = null;
    invoke('runtime_icon', { id: o.icon })
      .then((bytes) => {
        // A data: URL: the page's policy (tauri.conf.json) allows data: pictures, not blob: ones.
        let text = '';
        for (const b of bytes) text += String.fromCharCode(b);
        iconFor[key] = `data:image/png;base64,${btoa(text)}`;
      })
      .catch(() => { iconFor[key] = false; });
  }
  const url = key ? iconFor[key] : false;
  if (url === null) tile.dataset.icon = ''; // still loading: drawn again on the next poll
  tile.classList.toggle('has-icon', !!url);
  if (url) {
    const img = el('img');
    img.src = url;
    img.alt = '';
    tile.replaceChildren(img);
  } else {
    tile.replaceChildren(RUNTIME_TILES[o.id] || o.name.slice(0, 2));
  }
}

// R1: builds the player added from a Watcher card (runtimes.rs `Status.added`).
const addedOf = (id) => runtimeList.find((r) => r.id === id && r.added);

// One sidebar list: rebuilt when its entries change, refreshed on every poll.
function fillSideList(list, side) {
  const same = list.childElementCount === side.length && side.every((o, i) => list.children[i].dataset.id === o.id);
  if (!same) list.replaceChildren(...side.map(runtimeItem));
  side.forEach((o, i) => {
    const item = list.children[i];
    const g = groupOf(chosen);
    item.classList.toggle('is-active', g ? g.id === o.id : o.id === chosen);
    item.classList.toggle('is-missing', !o.ok);
    item.disabled = last.running || busy;
    item.title = o.ok ? o.name : `${o.name} (${o.missing || 'not installed'})`;
    showRuntimeIcon(item.querySelector('.rt-tile'), o);
  });
}

function runtimeHint(pick) {
  if (!pick || !pick.ok) return '';
  const a = addedOf(pick.id);
  if (a) return `Added from the Watcher: github.com/${a.repo}. Someone else's build that Kira has not checked.`;
  return RUNTIME_HINTS[pick.id] || '';
}

function showRuntimeList() {
  const side = sideOptions();
  fillSideList($('rt-list'), side.filter((o) => !addedOf(o.id)));
  const extra = side.filter((o) => addedOf(o.id));
  fillSideList($('rt-added'), extra);
  $('added-heading').hidden = !extra.length;
  const options = runtimeOptions();
  showVersions(options);
  const pick = options.find((o) => o.id === chosen) || options[0];
  $('play-runtime').textContent = pick ? displayName(pick) : '';
  $('runtime-hint').textContent = runtimeHint(pick);
  showPresetHint();
  showReady();
  showPlayLine();
}

function chooseRuntime(id) {
  if (id === chosen || last.running) return;
  chosen = id;
  const g = groupOf(id);
  if (g) groupPick[g.id] = id;
  showRuntimeList();
  return act('set_runtime', { id });
}

// The line under PLAY: what happens when it is pressed (idea from ReVIctory's launcher).
function readiness() {
  const pick = runtimeOptions().find((o) => o.id === chosen) || { id: chosen, name: 'CNF', ok: false };
  if (last.running) return ['run', 'Running', `${last.run_name} (process ${last.pid}).`, true];
  if (!gameFound) return ['bad', 'Game not found', "Choose the game's program under Settings.", false];
  if (!pick.ok) {
    return ['warn', 'Not installed', `Install ${displayName(pick)} on the Runtimes page.`, false];
  }
  const added = addedOf(pick.id);
  if (added && !added.start) {
    return ['warn', 'Start command not saved', 'Check and save its start command on the Runtimes page, under Added.', false];
  }
  if (last.stopped && last.exit !== null && last.exit !== undefined) {
    return ['ok', 'Stopped', `${last.run_name} was stopped. Ready to launch again.`, true];
  }
  if (last.exit !== null && last.exit !== undefined && last.exit !== 0) {
    return ['bad', 'Last run ended with an error', `${last.run_name} ended with code ${last.exit}. The log is below.`, true];
  }
  return ['ok', 'Ready to launch', '', true];
}

function showReady() {
  const [kind, word, text, canPress] = readiness();
  const line = $('ready');
  line.className = `ready is-${kind}`;
  $('ready-word').textContent = word;
  $('ready-text').textContent = text;
  const play = $('play');
  play.textContent = last.running ? 'Stop' : 'Play';
  play.classList.toggle('is-stop', last.running);
  play.disabled = busy || !canPress;
  $('play-plain').disabled = busy || !canPress || last.running;
}

// Runtimes page: one row per other runtime, built once and filled on every poll.
let runtimesChecked = false;
const removeArmed = {};
const runtimeRows = {};

// Remove asks for a second click within 4 s; the player's data stays (runtimes.rs `remove`).
function removeButton(id) {
  const remove = el('button', 'btn');
  remove.type = 'button';
  remove.addEventListener('click', () => {
    if (!removeArmed[id]) {
      removeArmed[id] = true;
      remove.textContent = removeLabel(id);
      setTimeout(() => { removeArmed[id] = false; }, 4000);
      return;
    }
    removeArmed[id] = false;
    act('remove_runtime', { id });
  });
  return remove;
}

function runtimeRow(r) {
  const row = el('div', 'row');
  const text = el('div', 'row-text');
  const desc = el('span', 'row-desc');
  const path = el('span', 'row-path');
  const bar = el('div', 'progress');
  const fill = el('span', 'progress-fill');
  bar.append(fill);
  const choices = releaseChoices(r);
  const start = r.added ? startField(r) : null;
  text.append(el('span', 'row-name', r.name), desc, choices.box, ...(start ? [start.box] : []), path, bar);
  const actions = el('div', 'row-actions');
  const install = el('button', 'btn btn-accent');
  install.type = 'button';
  install.addEventListener('click', () => act('install_runtime', { id: r.id }));
  const remove = removeButton(r.id);
  actions.append(install, remove);
  row.append(text, actions);
  $(r.added ? 'added-rows' : 'runtime-rows').append(row);
  return { row, desc, choices, start, path, bar, fill, install, remove };
}

// R1: an added build's start command. Kira fills in its guess; Play stays off until it was saved.
const START_WORDS = '{game} is the game file, {game_dir} its folder, {console} series-x or series-s.';

function startField(r) {
  const box = el('div', 'field rt-start');
  const input = el('input', 'set-input');
  input.id = `start-${r.id}`;
  input.type = 'text';
  input.spellcheck = false;
  input.maxLength = 400;
  const label = el('label', 'field-label', 'Start command');
  label.htmlFor = input.id;
  const save = el('button', 'btn', 'Save');
  save.type = 'button';
  const ui = { box, input, save, hint: el('p', 'field-hint'), edited: false };
  input.addEventListener('input', () => { ui.edited = true; });
  save.addEventListener('click', async () => {
    if ((await act('save_start', { id: r.id, line: input.value })) === null) ui.edited = false;
  });
  const line = el('div', 'rt-start-line');
  line.append(input, save);
  box.append(label, line, ui.hint);
  return ui;
}

function showStartField(ui, r) {
  ui.box.hidden = !r.installed;
  if (!ui.edited && document.activeElement !== ui.input) ui.input.value = r.start || r.guess || '';
  const saved = r.start && r.start === ui.input.value;
  ui.hint.textContent = saved
    ? `Play starts this. ${START_WORDS}`
    : `Kira's guess: check it against the build's own instructions, then Save. ${START_WORDS}`;
  ui.input.disabled = busy || last.running;
  ui.save.disabled = busy || last.running || !ui.input.value.trim();
}

// U1: a runtime's "Build" choice (runtimes with one build per card maker) and "Test releases"
// switch (runtimes with a release page). A change runs that runtime's release check again.
const MAKER_NAMES = { amd: 'AMD', nvidia: 'NVIDIA', intel: 'Intel' };
const BUILD_CHOICES = [['auto', 'Auto'], ['nvidia', 'NVIDIA'], ['amd', 'AMD']];

function releaseChoices(r) {
  const box = el('div', 'rt-choices');
  const build = el('div', 'field');
  const select = el('select', 'select select-small');
  select.id = `build-${r.id}`;
  const label = el('label', 'field-label', 'Build');
  label.htmlFor = select.id;
  for (const [value, text] of BUILD_CHOICES) {
    const option = el('option', '', text);
    option.value = value;
    select.append(option);
  }
  select.addEventListener('change', () => act('set_runtime_build', { id: r.id, build: select.value }));
  const buildHint = el('p', 'field-hint');
  build.append(label, select, buildHint);
  const test = el('div', 'field');
  const line = el('div', 'rt-switch-line');
  const sw = el('button', 'switch');
  sw.type = 'button';
  sw.setAttribute('role', 'switch');
  sw.setAttribute('aria-label', `Test releases for ${r.name}`);
  sw.append(el('span', 'switch-knob'));
  sw.addEventListener('click', () => act('set_test_releases', { id: r.id, on: sw.getAttribute('aria-checked') !== 'true' }));
  line.append(sw, el('span', 'field-hint', 'Test builds may crash: for testers.'));
  test.append(el('span', 'field-label', 'Test releases'), line);
  box.append(build, test);
  return { box, build, select, buildHint, sw };
}

function showReleaseChoices(ui, r) {
  ui.box.hidden = !r.feed;
  ui.build.hidden = !r.builds;
  if (r.builds && document.activeElement !== ui.select) ui.select.value = r.build;
  const auto = MAKER_NAMES[r.auto];
  ui.buildHint.textContent = auto ? `Auto: ${auto}${cardName ? `, your ${cardName}` : ''}` : '';
  ui.sw.setAttribute('aria-checked', String(!!r.test_releases));
  const working = ['checking', 'downloading', 'installing'].includes(r.phase);
  ui.select.disabled = working || busy;
  ui.sw.disabled = working || busy;
}

const shortDate = (iso) => (iso ? iso.slice(0, 10) : 'date unknown');
const megabytes = (bytes) => (bytes / 1048576).toFixed(1);

const clock = (secs) => new Date(secs * 1000).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });

// G1: GitHub answers 60 requests an hour per PC; a used-up limit keeps the last known release.
function runtimeText(r) {
  // An added build's note after a check or install: Kira saved its guessed start command.
  if (r.added && r.phase === 'checked' && r.note && !r.only_test && !r.limited_until) return `${releaseText(r)} ${r.note}`;
  if (!r.limited_until) return releaseText(r);
  const until = `GitHub's limit for this PC is used up until ${clock(r.limited_until)}`;
  if (r.phase === 'failed') return `${until}. Check again after that.`;
  return `${releaseText(r)} (${until}: this is the last known release.)`;
}

function releaseText(r) {
  const rel = r.release;
  switch (r.phase) {
    case 'checking': return 'Looking for the newest release...';
    case 'failed': return r.note || 'That did not work.';
    case 'downloading': {
      const of = r.total ? ` of ${megabytes(r.total)}` : '';
      return `Downloading ${r.note || rel.tag}: ${megabytes(r.done)}${of} MB`;
    }
    case 'installing': return r.note ? `${r.note}...` : `Checking and installing ${rel.tag}...`;
    default: break;
  }
  if (FROM_FILE.includes(r.id)) {
    return r.installed
      ? `Installed: ${r.installed}. A newer src.zip from the author: Install from file again.`
      : "Not installed. Save src.zip from the author's post on Fluxer, then choose it with Install from file: Kira builds it.";
  }
  if (!rel && r.only_test) return r.installed ? `Installed: ${r.installed}. ${r.note}` : r.note;
  if (!rel) return r.installed ? `Installed: ${r.installed}.` : 'Not installed.';
  return newestText(r, rel) + (rel.mirror ? ` From the ${rel.mirror}: GitHub has no releases.` : '');
}

function newestText(r, rel) {
  if (!r.installed) return `Not installed. Newest release: ${rel.tag} (${shortDate(rel.published)}, ${megabytes(rel.size)} MB).`;
  if (r.update) return `Installed: ${r.installed}. Newer release: ${rel.tag} (${shortDate(rel.published)}).`;
  return `Installed: ${r.installed}, the newest release.`;
}

function showRuntimes(list, running) {
  runtimeList = list;
  for (const r of list) {
    if (CNF_IDS.includes(r.id)) continue; // CNF has its cards above the rows
    const ui = runtimeRows[r.id] || (runtimeRows[r.id] = runtimeRow(r));
    const working = r.phase === 'downloading' || r.phase === 'installing';
    ui.desc.textContent = runtimeText(r);
    ui.desc.classList.toggle('is-bad', r.phase === 'failed');
    showReleaseChoices(ui.choices, r);
    if (ui.start) showStartField(ui.start, r);
    ui.path.textContent = r.installed ? r.folder : r.page;
    ui.bar.hidden = !working;
    ui.fill.style.width = `${progressShare(r)}%`;
    const offer = r.release && (!r.installed || r.update) && !working;
    ui.install.hidden = !offer;
    if (offer) ui.install.textContent = `${r.installed ? 'Update to' : 'Install'} ${r.release.tag}`;
    ui.remove.hidden = !r.installed || working;
    ui.remove.textContent = removeLabel(r.id);
    ui.install.disabled = running || busy;
    ui.remove.disabled = running || busy;
  }
  for (const id of Object.keys(runtimeRows)) {
    if (list.some((r) => r.id === id)) continue;
    runtimeRows[id].row.remove(); // an added build that was removed
    delete runtimeRows[id];
  }
  $('added-section').hidden = !list.some((r) => r.added);
  const working = list.some((r) => ['checking', 'downloading', 'installing'].includes(r.phase));
  $('runtimes-check').disabled = working;
  showCnf(list);
  showInstallButtons();
}

// Watcher and CNF cards of the runtimes Kira can install carry the same install button:
// Install / Update / Play, kept in step with each poll. Any other card with a GitHub repo gets an
// "Install" that adds the build first (R1, `addButton`); building from source is R2.
const INSTALLABLE = ['darner', 'revictory', 'cnf', 'larp', 'cnf-amd'];
let installButtons = [];

function installButton(id) {
  if (!INSTALLABLE.includes(id) && !addedOf(id)) return null;
  const button = el('button', 'btn btn-accent');
  button.type = 'button';
  button.addEventListener('click', () => installClick(id, button));
  installButtons.push({ id, button });
  showInstallButton(id, button);
  return button;
}

// The click does what the button says right now (its text may lag one poll behind the state).
async function installClick(id, button) {
  const r = runtimeList.find((x) => x.id === id);
  if (!r && button.dataset.repo) {
    addFlow(button);
    return;
  }
  if (button.textContent !== installText(r)) {
    showInstallButton(id, button);
    return;
  }
  if (installText(r) === 'Play') {
    if (last.running) return;
    await chooseRuntime(id); // saved first, so Play starts this runtime
    quietForLaunch();
    showPage('play');
    act('play'); // as the PLAY button: the game starts and the log opens
    return;
  }
  if (FROM_FILE.includes(id)) {
    act('install_runtime_file', { id });
    return;
  }
  act('install_runtime', { id });
}

function installText(r) {
  if (!r) return 'Install';
  if (FROM_FILE.includes(r.id) && !r.installed && !['installing', 'downloading'].includes(r.phase)) return 'Install from file';
  if (r.phase === 'downloading') return r.total ? `Downloading ${Math.round((100 * r.done) / r.total)}%` : 'Downloading...';
  if (r.phase === 'installing') return 'Installing...';
  if (r.phase === 'checking') return 'Checking...';
  if (r.installed && r.update && r.release) return `Update to ${r.release.tag}`;
  if (r.installed) return 'Play';
  return r.release ? `Install ${r.release.tag}` : 'Install';
}

function showInstallButton(id, button) {
  const r = runtimeList.find((x) => x.id === id);
  if (!r && button.dataset.repo) {
    const waiting = !!button.dataset.wait;
    button.textContent = waiting ? 'Checking...' : 'Install';
    button.disabled = waiting || last.running || busy;
    button.title = `Add ${button.dataset.repo} from its GitHub releases`;
    return;
  }
  const working = !r || ['downloading', 'installing', 'checking'].includes(r.phase);
  button.textContent = installText(r);
  const fromFile = r && FROM_FILE.includes(r.id) && !['downloading', 'installing'].includes(r.phase);
  button.disabled = !fromFile && (working || (!r.installed && !r.release)) || last.running || busy;
  button.title = r && r.phase === 'failed' ? r.note || '' : '';
}

// Cards are built before they are put on the page, so buttons are dropped only here, once a
// redraw has taken their card off the page.
function showInstallButtons() {
  installButtons = installButtons.filter((x) => x.button.isConnected);
  for (const x of installButtons) showInstallButton(x.id, x.button);
}

// A card of a build that is no Kira runtime but has a GitHub repo: "Install" adds it (R1). Its id
// is the one Kira gives the added build (added.rs `id_of`), so once added it works as any other.
function addButton(repo, name) {
  if (!repo || !/^[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+$/.test(repo)) return null;
  const id = repo.toLowerCase().replace('/', '-');
  if (INSTALLABLE.includes(id)) return null;
  const button = el('button', 'btn btn-accent');
  button.type = 'button';
  button.dataset.repo = repo;
  button.dataset.name = name || repo;
  button.addEventListener('click', () => installClick(id, button));
  installButtons.push({ id, button });
  showInstallButton(id, button);
  return button;
}

// A card's buttons: install (Kira's runtimes, else adding the build) first, then its links.
function cardActions(runtime, links, repo, name) {
  const install = runtime ? installButton(runtime) : addButton(repo, name);
  const buttons = [install, ...links.map((l) => linkButton(l.label, l.url))].filter(Boolean);
  if (!buttons.length) return null;
  const actions = el('div', 'lab-actions');
  actions.append(...buttons);
  return actions;
}

// R1: the one prompt before a build is added: its release, the file Kira takes (or a choice when
// it cannot tell), and that Kira has not checked it. Updates later ask nothing.
let addPending = null;

async function addFlow(button) {
  button.dataset.wait = '1';
  showInstallButton('', button);
  let preview = null;
  try {
    preview = await invoke('add_preview', { repo: button.dataset.repo });
  } catch (e) {
    showError(String(e));
  }
  delete button.dataset.wait;
  showInstallButtons();
  if (preview) openAddBox(preview, button.dataset.name);
}

function openAddBox(p, name) {
  addPending = { repo: p.repo, name };
  $('add-title').textContent = `Install ${name || p.repo}?`;
  const test = p.test ? ', a test release (the build has no other)' : '';
  $('add-text').textContent = `github.com/${p.repo}, release ${p.tag} (${shortDate(p.published)})${test}.`;
  const select = $('add-file');
  const options = p.files.map((f) => new Option(`${f.name} (${megabytes(f.size)} MB)`, f.name));
  if (!p.picked) {
    const none = new Option('Choose the file for your PC', '');
    none.disabled = true;
    options.unshift(none);
  }
  select.replaceChildren(...options);
  select.value = p.picked || '';
  let hint = "The release's only Windows file.";
  if (p.files.length > 1) hint = p.picked ? 'Kira picked this file for your card.' : 'The release has several Windows files: choose the one for your PC.';
  $('add-file-hint').textContent = hint;
  $('add-ok').disabled = !select.value;
  $('add-box').hidden = false;
  $('add-cancel').focus();
}

function closeAddBox() {
  $('add-box').hidden = true;
  addPending = null;
}

$('add-file').addEventListener('change', () => { $('add-ok').disabled = !$('add-file').value; });
$('add-cancel').addEventListener('click', closeAddBox);
$('add-close').addEventListener('click', closeAddBox);
$('add-box').addEventListener('keydown', (e) => { if (e.key === 'Escape') closeAddBox(); });
$('add-ok').addEventListener('click', () => {
  const pending = addPending;
  const asset = $('add-file').value;
  closeAddBox();
  if (pending && asset) act('add_build', { repo: pending.repo, name: pending.name, asset });
});

// The share of a download done, in percent (installing shows a full bar).
function progressShare(r) {
  if (r.phase !== 'downloading') return 100;
  return r.total ? Math.min(100, (100 * r.done) / r.total) : 0;
}

// CNF page: one card per build, the one for this PC's graphics card first (Windows' adapter list).
let gpuMaker = null;
let consoleChoice = 'series-x';
let hideWhilePlaying = false; // Settings > Launcher, Z1
let consoleWindow = false; // Settings > Launcher, Z1b: the small console window while playing
const cnfCards = {};
const CNF_TEXT = {
  cnf: {
    title: 'CNF Original',
    repo: "Built by Kira from its author's source",
    desc: (maker) => (maker === 'amd'
      ? 'For NVIDIA cards: it crashes on Radeon cards (in AMD\'s driver while it prepares the shaders). On this PC use AMD optimized. '
      : '')
      + "The real CNF by its author \"cnf\", who posts the source on Fluxer only. Kira builds it from that "
      + 'source and starts it as the author\'s own scripts do. FSR comes from AMD; your options.ini and keys stay through updates.',
  },
  larp: {
    title: 'LarpCity',
    repo: 'github.com/larpcity/larp',
    desc: (gpu, r) => {
      const picked = (r && r.picked) || (gpu && gpu !== 'amd' ? 'nvidia' : 'amd');
      const build = picked === 'nvidia'
        ? 'its NVIDIA build (stable releases)'
        : 'its AMD build (published as test releases only)';
      return `A fork of CNF by gamingwithhomie, now called LarpCity. On this PC: ${build}. Settings in its F10 menu in the game.`;
    },
  },
  'cnf-amd': {
    title: 'AMD optimized',
    repo: 'github.com/iceboerg00/larp-amd',
    desc: () => "iceboerg00's fork of LarpCity for Radeon cards: crash fixes for RX 6000 to RX 9000, FSR and XeSS frame "
      + 'generation, Anti-Lag 2. Comes as one whole package; your options.ini values stay through updates.',
  },
};
// The card makers each CNF build runs on: CNF Original crashes on Radeon cards (tested
// 2026-12-07), LarpCity has an AMD and an NVIDIA build, AMD optimized is for Radeon cards.
const CNF_MAKERS = { cnf: ['nvidia'], larp: ['nvidia', 'amd'], 'cnf-amd': ['amd'] };
// "Best for your card": the build for the graphics card the Stats page reads (its name: RTX / GTX /
// Radeon RX / Arc), before that the card maker Windows reports at the start.
const BEST_FOR = { nvidia: 'larp', amd: 'cnf-amd' };
let cardName = '';

function cardMaker() {
  const name = cardName.toLowerCase();
  if (/\b(rtx|gtx|geforce|nvidia)\b/.test(name)) return 'nvidia';
  if (/\b(radeon|rx|amd)\b/.test(name)) return 'amd';
  if (/\b(arc|intel)\b/.test(name)) return 'intel';
  return gpuMaker;
}

const recommendedCnf = () => BEST_FOR[cardMaker()] || 'larp';

function cnfCard(r) {
  const text = CNF_TEXT[r.id];
  const card = el('article', 'cnf-card');
  const head = el('div', 'lab-head');
  const tile = el('span', 'lab-tile', RUNTIME_TILES[r.id]);
  const who = el('div', 'lab-who');
  who.append(el('span', 'lab-name', text.title), el('span', 'lab-repo', text.repo));
  const tags = el('div', 'lab-tags cnf-tags');
  head.append(tile, who, tags);
  const desc = el('p', 'cnf-desc');
  const state = el('p', 'row-desc');
  const bar = el('div', 'progress');
  const fill = el('span', 'progress-fill');
  bar.append(fill);
  const actions = cardActions(r.id, r.links);
  const settings = el('button', 'btn', 'Settings');
  settings.type = 'button';
  settings.addEventListener('click', () => openSettings(r.id));
  const remove = removeButton(r.id);
  // A build from a file updates from a file too: the install button says Play once it is installed.
  const again = el('button', 'btn', 'Install from file');
  again.type = 'button';
  again.hidden = true;
  again.addEventListener('click', () => act('install_runtime_file', { id: r.id }));
  actions.append(settings, again, remove);
  const choices = releaseChoices(r);
  const modLoader = VISE_IDS.includes(r.id) ? viseBox(r.id) : null;
  card.append(head, desc, choices.box, state, bar, actions, ...(modLoader ? [modLoader.box] : []));
  $('cnf-cards').append(card);
  return { card, tile, tags, desc, choices, state, bar, fill, remove, settings, again, vise: modLoader };
}

// The tile shows the build's own program icon once the sidebar has loaded it.
function showCnfTile(tile, r) {
  const url = r.installed ? iconFor[`${r.id}:${r.installed}`] : null;
  if (!url) {
    if (tile.querySelector('img')) tile.replaceChildren(RUNTIME_TILES[r.id]);
    return;
  }
  const img = tile.querySelector('img') || el('img');
  if (img.src !== url) img.src = url;
  img.alt = '';
  if (!img.isConnected) tile.replaceChildren(img);
}

function showCnf(list) {
  for (const id of CNF_IDS) {
    const r = list.find((x) => x.id === id);
    if (!r) continue;
    const ui = cnfCards[id] || (cnfCards[id] = cnfCard(r));
    const working = r.phase === 'downloading' || r.phase === 'installing';
    const best = id === recommendedCnf();
    ui.card.style.order = best ? '0' : '1';
    ui.card.classList.toggle('is-kira', best);
    ui.desc.textContent = CNF_TEXT[id].desc(cardMaker(), r);
    showReleaseChoices(ui.choices, r);
    ui.state.textContent = runtimeText(r);
    ui.state.classList.toggle('is-bad', r.phase === 'failed');
    ui.bar.hidden = !working;
    ui.fill.style.width = `${progressShare(r)}%`;
    const tags = [];
    if (best) {
      const tag = el('span', 'tag tag-kira', 'Best for your card');
      tag.title = cardName ? `For your ${cardName} (read on Stats)` : 'For your graphics card (as Windows reports it)';
      tags.push(tag);
    }
    if (CNF_MAKERS[id].includes('nvidia')) tags.push(el('span', 'tag tag-nvidia', 'NVIDIA'));
    if (CNF_MAKERS[id].includes('amd')) tags.push(el('span', 'tag tag-amd', 'AMD'));
    if (chosen === id) tags.push(el('span', 'tag', 'Chosen on PLAY'));
    ui.tags.replaceChildren(...tags);
    ui.remove.hidden = !r.installed || working;
    ui.settings.hidden = !r.installed || working;
    ui.again.hidden = !FROM_FILE.includes(id) || !r.installed || working;
    ui.again.disabled = last.running || busy;
    ui.remove.textContent = removeLabel(id);
    ui.remove.disabled = last.running || busy;
    if (ui.vise && vise.seen[id] !== r.installed) {
      vise.seen[id] = r.installed; // installed, updated or removed: VISE's state is read again
      loadViseOf(id);
    }
    showViseCard(id);
    showCnfTile(ui.tile, r);
  }
}

// The console the CNF builds start as; the PLAY and CNF pages show the same choice.
function showConsole() {
  for (const select of document.querySelectorAll('[data-console]')) {
    select.value = consoleChoice;
    select.disabled = last.running || busy;
  }
}

function chooseConsole(id) {
  if (id === consoleChoice || last.running) return;
  consoleChoice = id;
  showConsole();
  act('set_console', { id });
}

// TOOLS > PC check (the launcher's own, src/pc), one row per check with a green, amber or red dot.
let pcChecked = false;

function checkRow(verdict, title, detail) {
  const row = el('div', `row check-row is-${verdict}`);
  const text = el('div', 'row-text');
  text.append(el('span', 'row-name', title), el('span', 'row-desc', detail));
  row.append(el('span', 'dot'), text);
  return row;
}

async function runPcCheck() {
  pcChecked = true;
  const box = $('pc-checks');
  $('pc-check-again').disabled = true;
  box.replaceChildren(checkRow('busy', 'Checking...', 'Asking the graphics card, the driver and the drives.'));
  $('pc-details').replaceChildren(el('p', 'detail-note', 'Reading the PC...'));
  try {
    const report = await invoke('pc_check');
    pcReport = report;
    box.replaceChildren(...report.checks.map((c) => checkRow(c.verdict, c.title, c.detail)));
    drawDetails(report.details);
    const card = report.details.find((d) => d.id === 'gpu.name');
    cardName = card ? card.detail : '';
    showRuntimeList();
    showCnf(runtimeList);
  } catch (e) {
    pcReport = null;
    box.replaceChildren(checkRow('bad', 'The PC check could not run', String(e)));
    $('pc-details').replaceChildren(el('p', 'detail-note', 'No details: the PC check could not run.'));
  }
  $('pc-copy').disabled = !pcReport || !pcReport.details.length;
  $('pc-check-again').disabled = false;
}

// TOOLS > PC details: the check's dotted rows (`cpu.name`), grouped by the part before
// the dot. `live.*` readings are asked again every 3 seconds while TOOLS is open and the window
// is visible; nothing else is read twice.
const DETAIL_GROUPS = [
  ['cpu', 'Processor'],
  ['gpu', 'Graphics card'],
  ['live', 'Live readings'],
  ['ram', 'Memory'],
  ['page', 'Memory'],
  ['board', 'Motherboard'],
  ['win', 'Windows'],
  ['display', 'Displays'],
  ['drive', 'Drives'],
];
const LIVE_MS = 3000;
let pcReport = null;
let liveTimer = null;
let liveBusy = false;

function detailRow(d) {
  const row = el('div', `detail-row is-${d.verdict}`);
  row.dataset.id = d.id;
  const value = el('span', 'detail-value');
  if (d.verdict === 'ok' || d.verdict === 'warn' || d.verdict === 'bad') value.append(el('span', 'dot'));
  value.append(document.createTextNode(d.detail));
  row.append(el('span', 'detail-label', d.title), value);
  return row;
}

// The details by group name, in DETAIL_GROUPS' order; groups the check does not give are left out.
function groupedDetails(details) {
  const groups = new Map();
  for (const [, name] of DETAIL_GROUPS) if (!groups.has(name)) groups.set(name, []);
  for (const d of details) {
    const entry = DETAIL_GROUPS.find(([key]) => d.id.split('.')[0] === key);
    if (entry) groups.get(entry[1]).push(d);
  }
  return [...groups].filter(([, rows]) => rows.length);
}

function drawDetails(details) {
  const box = $('pc-details');
  if (!details.length) {
    box.replaceChildren(el('p', 'detail-note', 'No PC details could be read. Press Check again.'));
    return;
  }
  box.replaceChildren(...groupedDetails(details).map(([name, rows]) => {
    const group = el('div', 'detail-group');
    const head = el('h3', 'detail-head', name);
    if (name === 'Live readings') head.append(el('span', 'live-tag', 'Live'));
    group.append(head, ...rows.map(detailRow));
    return group;
  }));
  startLive();
}

function startLive() {
  if (liveTimer || !pcReport) return;
  liveTimer = setInterval(refreshLive, LIVE_MS);
}

function stopLive() {
  clearInterval(liveTimer);
  liveTimer = null;
}

async function refreshLive() {
  if (liveBusy || document.hidden || $('page-stats').hidden) return;
  liveBusy = true;
  try {
    const rows = await invoke('pc_live');
    for (const d of rows) {
      const old = document.querySelector(`#pc-details .detail-row[data-id="${CSS.escape(d.id)}"]`);
      if (old) old.replaceWith(detailRow(d));
      const kept = pcReport.details.findIndex((k) => k.id === d.id);
      if (kept >= 0) pcReport.details[kept] = d;
    }
  } catch (e) {
    console.warn('live readings', e);
  }
  liveBusy = false;
}

// "Copy as text" for bug reports and Discord: the details name no user or PC (no
// paths, serial numbers or drive labels), so they are copied as they are.
function pcText(report) {
  const lines = [`Kira PC details (${new Date().toISOString().slice(0, 10)})`];
  for (const [name, rows] of groupedDetails(report.details)) {
    lines.push('', name);
    for (const d of rows) lines.push(`  ${d.title}: ${d.detail}`);
  }
  lines.push('', 'PC check');
  for (const c of report.checks) lines.push(`  [${c.verdict}] ${c.title}${c.detail ? ` - ${c.detail}` : ''}`);
  return lines.join('\n');
}

// Copied through a hidden text box and the copy command (checked in the launcher's WebView2,
// 2026-12-06: the whole text arrived in the Windows clipboard).
function copyPcText() {
  if (!pcReport) return;
  const button = $('pc-copy');
  const box = el('textarea', 'copy-box');
  box.value = pcText(pcReport);
  document.body.append(box);
  box.select();
  const copied = document.execCommand('copy');
  box.remove();
  button.textContent = copied ? 'Copied' : 'Copy failed';
  setTimeout(() => { button.textContent = 'Copy as text'; }, 2000);
}

// PORTWATCH: PortWatch VI's board (portwatch.rs). Asked at the start (for the PLAY page's news
// cards) and again when the page opens 15 minutes later; Rust fetches anew only when its kept copy
// is 3 hours old. Everything from the board is set as plain text (textContent), never as HTML.
const BOARD_AGAIN_MS = 15 * 60 * 1000;
const STRIP_CARDS = 6;
const PW_TABS = ['race', 'news', 'headlines', 'takedowns', 'projects', 'method'];
let board = null;
let boardAskedAt = 0;

function stamp(value) {
  const d = new Date(value);
  if (Number.isNaN(d.getTime())) return '';
  return d.toLocaleString('en-GB', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
}

function dayOf(value) {
  const d = new Date(value);
  return Number.isNaN(d.getTime()) ? value || '' : d.toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric' });
}

const percent = (v) => `${Number(v).toFixed(1)}%`;
const share = (v) => `${Math.round(v * 100)}%`;

async function loadBoard(again) {
  if (!again && board && Date.now() - boardAskedAt < BOARD_AGAIN_MS) return;
  boardAskedAt = Date.now();
  try {
    board = await invoke('portwatch');
    showBoard();
    if (buildWatch) showBuildWatchList(); // its cards take PortWatch's links of the same runtime
  } catch (e) {
    if (!board) $('pw-lead').textContent = `PortWatch's board could not be loaded: ${e}`;
  }
}

function openLink(url) {
  invoke('open_link', { url }).catch((e) => showError(String(e)));
}

function linkButton(label, url) {
  const button = el('button', 'btn', label);
  button.type = 'button';
  button.title = url;
  button.addEventListener('click', () => openLink(url));
  return button;
}

function setPwTab(name) {
  for (const tab of PW_TABS) $(`pw-${tab}`).hidden = tab !== name;
  for (const button of document.querySelectorAll('#pw-tabs [data-tab]')) {
    const on = button.dataset.tab === name;
    button.classList.toggle('is-active', on);
    button.setAttribute('aria-selected', String(on));
  }
}

// The line under a port's bar: how far it got and, once playable, its four tracks.
function portLine(p) {
  const parts = [p.reached];
  if (p.fps) parts.push(`${p.fps} fps`);
  if (p.tracks) {
    const [story, picture, , stable] = p.tracks;
    parts.push(`story ${share(story)}`, `picture ${share(picture)}`, `stability ${share(stable)}`);
  }
  if (p.stars) parts.push(`${p.stars.toLocaleString('en-GB')} stars`);
  return parts.join(' · ');
}

function portTags(p) {
  const tags = [];
  if (p.kira) tags.push(el('span', 'tag tag-kira', p.kira));
  for (const gpu of p.gpu) tags.push(el('span', 'tag', gpu));
  if (p.approach) tags.push(el('span', 'tag', p.approach));
  if (p.private) tags.push(el('span', 'tag', 'Code not public'));
  if (p.watchlist) tags.push(el('span', 'tag', 'Watchlist'));
  if (p.gone) tags.push(el('span', 'tag tag-gone', 'Taken offline'));
  return tags;
}

function portMore(p) {
  if (!p.highlights.length && !p.blockers.length) return null;
  const more = el('details');
  more.append(el('summary', '', 'Highlights and blockers'));
  for (const [title, list] of [['Highlights', p.highlights], ['Blockers', p.blockers]]) {
    if (!list.length) continue;
    const ul = el('ul');
    ul.append(...list.map((line) => el('li', '', line)));
    more.append(el('h4', '', title), ul);
  }
  return more;
}

function portRow(p, rank) {
  const row = el('div', p.gone ? 'port is-gone' : 'port');
  const main = el('div', 'port-main');
  const top = el('div', 'port-top');
  top.append(el('span', 'port-name', p.name), ...portTags(p), el('span', 'port-score', percent(p.score)));
  const meter = el('div', 'meter');
  const fill = el('span', 'meter-fill');
  fill.style.width = `${Math.min(100, Math.max(0, p.score))}%`;
  const mark = el('span', 'meter-mark');
  mark.style.left = '50%';
  mark.title = 'Playable';
  meter.append(fill, mark);
  main.append(top, meter, el('p', 'port-sub', portLine(p)));
  if (p.byline) main.append(el('p', 'port-byline', p.byline));
  if (p.summary) main.append(el('p', 'port-summary', p.summary));
  if (p.gone) main.append(el('p', 'port-gone', p.gone));
  const more = portMore(p);
  if (more) main.append(more);
  const actions = el('div', 'port-actions');
  if (p.url) actions.append(linkButton('GitHub', p.url));
  row.append(el('div', 'port-rank', rank ? String(rank) : '-'), main, actions);
  return row;
}

let portFilter = '';

// The Watcher page's search: every word must appear somewhere in the entry (name, author, repository, notes).
let watchQuery = [];
const watchHit = (entry) => {
  if (!watchQuery.length) return true;
  const text = JSON.stringify(entry).toLowerCase();
  return watchQuery.every((word) => text.includes(word));
};

function setWatchSearch(value) {
  watchQuery = value.toLowerCase().split(/\s+/).filter(Boolean);
  if (board) { showLab(); showRace(); }
  if (buildWatch) showBuildWatchList();
}

function portWanted(p) {
  if (!watchHit(p)) return false;
  if (portFilter === 'gone') return Boolean(p.gone);
  if (portFilter === 'online') return !p.gone;
  return true;
}

function showRace() {
  const all = board.ports;
  const watch = all.filter((p) => p.watchlist).length;
  $('pw-watch-text').textContent = `Show PortWatch's watchlist (${watch} more ports)`;
  const listed = $('pw-watch').checked ? all : all.filter((p) => !p.watchlist);
  const gone = listed.filter((p) => p.gone).length;
  $('port-count-all').textContent = listed.length;
  $('port-count-online').textContent = listed.length - gone;
  $('port-count-gone').textContent = gone;
  let rank = 0;
  const rows = listed.map((p) => ({ p, rank: p.private ? 0 : ++rank })).filter((r) => portWanted(r.p));
  $('pw-ports').replaceChildren(...rows.map((r) => portRow(r.p, r.rank)));
  $('port-none').hidden = rows.length > 0;
}

function setPortFilter(button) {
  portFilter = button.dataset.value;
  for (const chip of document.querySelectorAll('#port-filters [data-value]')) chip.classList.toggle('is-on', chip === button);
  showRace();
}

function newsCard(n, withDek) {
  const card = el('button', 'news-card');
  card.type = 'button';
  card.append(el('span', 'news-band', n.category || 'News'));
  const text = el('span', 'news-text');
  text.append(el('span', 'news-date', dayOf(n.date)), el('span', 'news-title', n.title));
  if (withDek && n.dek) text.append(el('span', 'news-dek', n.dek));
  card.append(text);
  card.addEventListener('click', () => openArticle(n.id));
  return card;
}

function linkRow(title, meta, label, url) {
  const row = el('div', 'link-row');
  const text = el('div', 'row-text');
  text.append(el('span', 'link-title', title));
  if (meta) text.append(el('span', 'link-meta', meta));
  row.append(text, linkButton(label, url));
  return row;
}

function openArticle(id) {
  const n = board && board.news.find((x) => x.id === id);
  if (!n) return;
  setWatchSource('pw');
  showPage('watcher');
  setPwTab('news');
  $('pw-news-list').hidden = true;
  $('pw-article').hidden = false;
  $('pw-article-meta').textContent = [n.category, dayOf(n.date)].filter(Boolean).join(' · ');
  $('pw-article-title').textContent = n.title;
  $('pw-article-dek').textContent = n.dek;
  $('pw-article-body').replaceChildren(...n.body.map((line) => el('p', '', line)));
  const sources = n.sources.map((s) => linkRow(s.title, s.outlet, 'Open', s.url));
  $('pw-article-sources').replaceChildren(...sources);
  $('page-watcher').scrollTop = 0;
}

function closeArticle() {
  $('pw-article').hidden = true;
  $('pw-news-list').hidden = false;
}

// Race: PortWatch Lab (lab.rs). A build is ranked in a mode once 25 players tested it there (the Lab's rule).
const LAB_MIN_TESTERS = 25;
const LADDER = ['Exe runs', 'First frame', 'Main menu', 'In the world', 'Playable'];
const LADDER_STEP = 6; // the Lab's bar puts Playable at 30 %: 6 % per step
const labFilter = { mode: 'best', maker: '', system: '' };

const labModeOf = (b, mode) => (mode === 'best' ? (b.best === 'on' ? b.on : b.off) : b[mode]);
const ranked = (row) => row.m.testers >= LAB_MIN_TESTERS;

function labSorter(by) {
  if (by === 'fps') return (x, y) => (y.m.fps ?? -1) - (x.m.fps ?? -1) || y.m.score - x.m.score;
  if (by === 'crashes') return (x, y) => (x.m.crashes ?? Infinity) - (y.m.crashes ?? Infinity) || y.m.score - x.m.score;
  return (x, y) => y.m.score - x.m.score || y.m.testers - x.m.testers;
}

// The builds in the chosen mode that fit the filters: { b: build, m: its mode, rt: 'off' | 'on' }.
function labRows(filter, by) {
  const rows = [];
  for (const b of board.lab ? board.lab.builds : []) {
    const m = labModeOf(b, filter.mode);
    if (!m) continue;
    if (filter.maker && !m.makers.some((x) => x.name === filter.maker)) continue;
    if (filter.system && !m.systems.includes(filter.system)) continue;
    rows.push({ b, m, rt: filter.mode === 'best' ? b.best : filter.mode });
  }
  return rows.sort(labSorter(by));
}

// Kira's runtimes show their own program icon (when installed and loaded); others two letters.
function labTile(b) {
  const tile = el('span', 'lab-tile');
  const installed = b.runtime && runtimeList.find((r) => r.id === b.runtime && r.installed);
  const url = installed ? iconFor[`${installed.id}:${installed.installed}`] : null;
  if (url) {
    const img = el('img');
    img.src = url;
    img.alt = '';
    tile.append(img);
  } else {
    tile.textContent = b.name.slice(0, 1).toUpperCase() + b.name.slice(1, 2).toLowerCase();
  }
  return tile;
}

function labHead(b, m) {
  const head = el('div', 'lab-head');
  const who = el('div', 'lab-who');
  who.append(el('span', 'lab-name', b.name), el('span', 'lab-repo', b.repo || 'No public code'));
  const score = el('div', 'lab-score');
  score.append(el('b', '', percent(m.score)), el('span', '', m.reached));
  head.append(labTile(b), who, score);
  return head;
}

function labTags(b, m, rt) {
  const tags = el('div', 'lab-tags');
  if (b.kira) tags.append(el('span', 'tag tag-kira', b.kira));
  tags.append(el('span', 'tag', rt === 'on' ? 'RT on' : 'RT off'));
  for (const s of m.systems) tags.append(el('span', 'tag', s));
  for (const maker of m.makers) tags.append(el('span', 'tag', maker.name));
  return tags;
}

function labFacts(m) {
  const evidence = m.with_evidence != null ? `, ${m.with_evidence} with evidence` : '';
  const works = m.works != null ? ` (on ${share(m.works)} of tested PCs)` : '';
  const crashes = m.crashes != null ? ` · ${m.crashes.toFixed(2)} crashes an hour` : '';
  const facts = el('p', 'lab-facts', `${m.testers} testers${evidence} · furthest step: `);
  facts.append(el('b', '', m.reached), `${works}${crashes}`);
  return facts;
}

function labLadder(m) {
  const bar = el('div', 'ladder');
  const fill = el('span', 'ladder-fill');
  fill.style.width = `${Math.min(100, Math.max(0, m.score))}%`;
  bar.append(fill);
  for (let i = 1; i <= LADDER.length; i++) {
    const tick = el('span', 'ladder-tick');
    tick.style.left = `${i * LADDER_STEP}%`;
    bar.append(tick);
  }
  const reached = m.playable ? LADDER.length : LADDER.indexOf(m.reached) + 1;
  const steps = el('div', 'steps');
  LADDER.forEach((name, i) => steps.append(el('span', i < reached ? 'is-done' : '', name)));
  return [bar, steps];
}

function meterBox(title, value, fill) {
  const box = el('div', 'meter-box');
  const head = el('div', 'meter-head');
  head.append(el('span', '', title), el('span', '', value));
  const meter = el('div', 'meter');
  const bar = el('span', 'meter-fill');
  bar.style.width = `${fill == null ? 0 : Math.round(Math.min(1, Math.max(0, fill)) * 100)}%`;
  meter.append(bar);
  box.append(head, meter);
  return box;
}

function labMeters(m) {
  const range = m.fps_range ? ` (${m.fps_range[0]}-${m.fps_range[1]})` : '';
  const fps = m.fps != null ? `${m.fps} fps${range}` : '-';
  const gb = (v, more) => (v == null ? null : `${more ? 'over ' : ''}${v} GB`);
  const memory = [gb(m.vram, m.vram_more) && `${gb(m.vram, m.vram_more)} video`, gb(m.ram, m.ram_more) && `${gb(m.ram, m.ram_more)} RAM`];
  const meters = el('div', 'meters');
  meters.append(
    meterBox('Frame rate', fps, m.fps != null ? m.fps / 30 : null),
    meterBox('Picture', m.picture != null ? share(m.picture) : '-', m.picture),
    meterBox('Memory use', memory.filter(Boolean).join(' · ') || '-', m.memory),
  );
  return meters;
}

function labCard(row, rank) {
  const { b, m, rt } = row;
  const card = el('div', b.kira ? 'lab-card is-kira' : 'lab-card');
  const body = el('div', 'lab-body');
  body.append(labHead(b, m), labTags(b, m, rt), labFacts(m), ...labLadder(m), labMeters(m));
  const actions = cardActions(b.runtime, labLinks(b), b.repo, b.name);
  if (actions) body.append(actions);
  card.append(el('div', rank ? 'lab-rank' : 'lab-rank is-low', rank ? String(rank) : '-'), body);
  return card;
}

function showLab() {
  if (!board.lab) {
    $('lab-builds').replaceChildren(el('p', 'lab-empty', `PortWatch Lab could not be loaded: ${board.lab_note || 'not fetched yet'}.`));
    $('lab-waiting').hidden = true;
    return;
  }
  const rows = labRows(labFilter, $('lab-sort').value).filter((r) => watchHit(r.b));
  const top = rows.filter(ranked);
  const waiting = rows.filter((r) => !ranked(r));
  const cards = top.map((r, i) => labCard(r, i + 1));
  $('lab-builds').replaceChildren(...(cards.length ? cards : [el('p', 'lab-empty', 'No ranked build fits these filters.')]));
  $('lab-waiting').hidden = !waiting.length;
  $('lab-waiting-title').textContent = `Waiting for testers: ${waiting.length} more builds with fewer than ${LAB_MIN_TESTERS} in this mode`;
  $('lab-waiting-list').replaceChildren(...waiting.map((r) => labCard(r, 0)));
}

function setLabFilter(button) {
  labFilter[button.dataset.filter] = button.dataset.value;
  for (const chip of document.querySelectorAll(`#lab-filters [data-filter="${button.dataset.filter}"]`)) {
    chip.classList.toggle('is-on', chip === button);
  }
  showLab();
}

function showBoardHead() {
  const fetched = board.fetched ? ` · fetched ${stamp(board.fetched * 1000)}` : '';
  const failed = board.note ? ` · a newer copy could not be fetched: ${board.note}` : '';
  const lab = board.lab ? ` · Lab scores ${stamp(board.lab.updated)}` : '';
  const labFailed = board.lab_note ? ` · Lab: ${board.lab_note}` : '';
  $('pw-lead').textContent = 'The race to play GTA VI on PC, with news, press headlines and takedowns.';
  $('pw-when').textContent = `Board updated ${stamp(board.updated)} by PortWatch's scout${lab}${fetched}${failed}${labFailed}`;
  $('pw-when').classList.toggle('is-bad', !!(board.note || board.lab_note));
  $('pw-stats').hidden = false;
  const top = labRows({ mode: 'best', maker: '', system: '' }, 'score').filter(ranked);
  const three = top.slice(0, 3);
  $('pw-leader').textContent = top.length ? percent(top[0].m.score) : '-';
  $('pw-leader-name').textContent = top.length ? top[0].b.name : 'No ranked build yet';
  $('pw-top3').textContent = three.length ? percent(three.reduce((s, r) => s + r.m.score, 0) / three.length) : '-';
  $('pw-testers').textContent = board.lab ? board.lab.testers.toLocaleString('en-GB') : '-';
  $('pw-count').textContent = board.lab ? `${board.lab.reports.toLocaleString('en-GB')} reports · ${top.length} ranked builds` : '-';
}

function showBoard() {
  showBoardHead();
  showLab();
  showRace();
  $('pw-news-list').replaceChildren(...board.news.map((n) => newsCard(n, true)));
  const press = board.headlines.map((h) => linkRow(h.title, [h.outlet, stamp(h.date)].filter(Boolean).join(' · '), 'Open', h.url));
  $('pw-press').replaceChildren(...press);
  const notices = board.takedowns.map((t) => {
    const title = `${t.repos} ${t.repos === 1 ? 'repository' : 'repositories'}${t.gta6 ? ' · about GTA VI' : ''}`;
    const named = t.ports.length ? `On the board: ${t.ports.join(', ')}` : '';
    return linkRow(title, [dayOf(t.date), named].filter(Boolean).join(' · '), 'Notice', t.url);
  });
  $('pw-dmca').replaceChildren(...notices);
  $('news-row').replaceChildren(...board.news.slice(0, STRIP_CARDS).map((n) => newsCard(n, false)));
  $('news-strip').hidden = !board.news.length;
}

// WATCHER > BuildWatch (buildwatch.rs): buildwatch.online's list, BuildWatch's own estimates.
// Asked when its tab opens and again 15 minutes later; Rust fetches anew only when its kept copy
// is an hour old. Plain text only, as with PortWatch.
const RIG_LINE = ['Graphics card', 'CPU', 'CPU and RAM', 'Resolution', 'Upscaling', 'Ray tracing'];
const bwFilter = { maker: '', system: '' };
let watchSource = 'pw';
let buildWatch = null;
let buildWatchAskedAt = 0;

// The same runtime on both sites (same name, letters and digits only, or a shared link) gets the
// other site's links too: CNF has its GitHub repo on PortWatch and a Fluxer invite on BuildWatch.
const nameKey = (s) => (s || '').toLowerCase().replace(/[^a-z0-9]/g, '');

function sameBuild(a, b) {
  const key = nameKey(a.name);
  if (key && key === nameKey(b.name)) return true;
  return a.links.some((x) => b.links.some((y) => x.url === y.url));
}

// Own links first, then the twin's links that are not there yet.
function withTwin(own, twin) {
  if (!twin) return own.links;
  return [...own.links, ...twin.links.filter((t) => !own.links.some((l) => l.url === t.url))];
}

const labEntry = (b) => ({ name: b.name, links: [b.url && { label: 'GitHub', url: b.url }, b.site].filter(Boolean) });

function labLinks(b) {
  const own = labEntry(b);
  return withTwin(own, buildWatch ? buildWatch.builds.find((x) => sameBuild(own, x)) : null);
}

function bwLinks(b) {
  const twin = board && board.lab ? board.lab.builds.map(labEntry).find((x) => sameBuild(b, x)) : null;
  return withTwin(b, twin);
}

// "95%" -> 0.95; "N/A", missing or no number -> null.
function fraction(said) {
  const n = parseFloat(said);
  return Number.isFinite(n) ? n / 100 : null;
}

function setWatchSource(name) {
  watchSource = name;
  for (const s of ['pw', 'bw']) $(`watch-${s}`).hidden = s !== name;
  for (const button of document.querySelectorAll('#watch-tabs [data-source]')) {
    const on = button.dataset.source === name;
    button.classList.toggle('is-active', on);
    button.setAttribute('aria-selected', String(on));
  }
  if (name === 'bw') loadBuildWatch(false);
  else loadBoard(false);
}

async function loadBuildWatch(again) {
  if (!again && buildWatch && Date.now() - buildWatchAskedAt < BOARD_AGAIN_MS) return;
  buildWatchAskedAt = Date.now();
  try {
    buildWatch = await invoke('buildwatch');
    showBuildWatch();
    if (board) showLab(); // its cards take BuildWatch's links of the same runtime
  } catch (e) {
    if (!buildWatch) $('bw-lead').textContent = `BuildWatch's list could not be loaded: ${e}`;
  }
}

function bwHead(b) {
  const head = el('div', 'lab-head');
  const who = el('div', 'lab-who');
  who.append(el('span', 'lab-name', b.name), el('span', 'lab-repo', b.author ? `by ${b.author}` : ''));
  const score = el('div', 'lab-score');
  const verdict = b.bench && b.bench.verdict ? b.bench.verdict : 'BuildWatch score';
  score.append(el('b', '', b.score != null ? `${b.score}%` : '-'), el('span', '', verdict));
  head.append(labTile(b), who, score);
  return head;
}

function bwTags(b) {
  const tags = el('div', 'lab-tags');
  if (b.kira) tags.append(el('span', 'tag tag-kira', b.kira));
  if (b.status) tags.append(el('span', 'tag', b.status));
  for (const maker of b.makers) tags.append(el('span', 'tag', maker));
  if (b.system) tags.append(el('span', 'tag', b.system));
  tags.append(el('span', 'tag', b.verified ? 'Verified by BuildWatch' : 'Not verified'));
  return tags;
}

function bwRig(bench) {
  const shown = RIG_LINE.map((label) => bench.rig.find((f) => f.label === label)).filter(Boolean);
  const line = el('p', 'lab-facts', 'Rated on: ');
  line.append(el('b', '', shown.map((f) => f.value).join(' · ')));
  return line;
}

function bwMeters(b) {
  const fps = parseFloat(b.fps);
  const meters = el('div', 'meters meters-4');
  meters.append(
    meterBox('Frame rate', b.fps != null ? `${b.fps} fps` : '-', Number.isFinite(fps) ? fps / 30 : null),
    meterBox('Stability', b.stability || '-', fraction(b.stability)),
    meterBox('Graphics', b.graphics || '-', fraction(b.graphics)),
    meterBox('Story', b.story || '-', fraction(b.story)),
  );
  return meters;
}

function factGrid(facts) {
  const grid = el('div', 'fact-grid');
  for (const f of facts) grid.append(el('span', 'fact-label', f.label), el('span', 'fact-value', f.value));
  return grid;
}

function bwBench(bench) {
  const parts = [el('h4', '', bench.title || 'Benchmark')];
  const fps = bench.fps.map((x) => ({ label: x.label, value: `${x.value} fps` }));
  if (bench.target_fps) fps.push({ label: 'Target', value: `${bench.target_fps} fps` });
  parts.push(factGrid([...fps, ...bench.frames, ...bench.memory, ...bench.rig]));
  if (bench.footer) parts.push(el('p', 'bw-details', bench.footer));
  if (bench.note) parts.push(el('p', 'bw-details', bench.note));
  return parts;
}

function bwMore(b) {
  const more = el('details', 'bw-more');
  more.append(el('summary', '', b.bench ? 'Details, pros, cons and benchmark' : 'Details, pros and cons'));
  if (b.details) more.append(el('p', 'bw-details', b.details));
  for (const [title, list] of [['Pros', b.pros], ['Cons', b.cons]]) {
    if (!list.length) continue;
    const ul = el('ul');
    ul.append(...list.map((line) => el('li', '', line)));
    more.append(el('h4', '', title), ul);
  }
  if (b.bench) more.append(...bwBench(b.bench));
  return more.childElementCount > 1 ? more : null;
}

function bwCard(b, rank) {
  const card = el('div', b.kira ? 'lab-card is-kira' : 'lab-card');
  const body = el('div', 'lab-body');
  body.append(bwHead(b), bwTags(b));
  if (b.desc) body.append(el('p', 'port-summary', b.desc));
  if (b.bench && b.bench.rig.length) body.append(bwRig(b.bench));
  body.append(bwMeters(b));
  const more = bwMore(b);
  if (more) body.append(more);
  const actions = cardActions(b.runtime, bwLinks(b), b.repo, b.name);
  if (actions) body.append(actions);
  card.append(el('div', 'lab-rank', String(rank)), body);
  return card;
}

const bwWanted = (b) => watchHit(b) && (!bwFilter.maker || b.makers.includes(bwFilter.maker)) && (!bwFilter.system || b.system === bwFilter.system);

// Ranks stay those of the full list, so a filter never renumbers a build.
function showBuildWatchList() {
  const rows = buildWatch.builds.map((b, i) => ({ b, rank: i + 1 })).filter((r) => bwWanted(r.b));
  const cards = rows.map((r) => bwCard(r.b, r.rank));
  $('bw-builds').replaceChildren(...(cards.length ? cards : [el('p', 'lab-empty', 'No build fits these filters.')]));
}

function showBuildWatchHead() {
  const w = buildWatch;
  const fetched = w.fetched ? ` · fetched ${stamp(w.fetched * 1000)}` : '';
  const failed = w.note ? ` · a newer copy could not be fetched: ${w.note}` : '';
  $('bw-lead').textContent = 'Runtimes as BuildWatch ranks them, with the benchmark it shows for each build.';
  $('bw-when').textContent = `List updated ${stamp(w.updated)} by BuildWatch${fetched}${failed}`;
  $('bw-when').classList.toggle('is-bad', !!w.note);
  const scored = w.builds.filter((b) => b.score != null);
  const three = scored.slice(0, 3);
  $('bw-stats').hidden = false;
  $('bw-leader').textContent = scored.length ? `${scored[0].score}%` : '-';
  $('bw-leader-name').textContent = scored.length ? scored[0].name : 'No score yet';
  $('bw-top3').textContent = three.length ? percent(three.reduce((s, b) => s + b.score, 0) / three.length) : '-';
  $('bw-count').textContent = String(w.builds.length);
  const benched = w.builds.filter((b) => b.bench).length;
  $('bw-count-sub').textContent = `${benched} with a benchmark · ${w.builds.filter((b) => b.verified).length} verified`;
}

function showBuildWatch() {
  showBuildWatchHead();
  showBuildWatchList();
  const low = buildWatch.low_end.map((l) => linkRow(l.name, l.score != null ? `Low-end score ${l.score}%` : '', l.link.label, l.link.url));
  $('bw-low-list').replaceChildren(...low);
  $('bw-low').hidden = !low.length;
}

function setBwFilter(button) {
  bwFilter[button.dataset.filter] = button.dataset.value;
  for (const chip of document.querySelectorAll(`#bw-filters [data-filter="${button.dataset.filter}"]`)) {
    chip.classList.toggle('is-on', chip === button);
  }
  showBuildWatchList();
}

function setRun(p) {
  const started = p.running && !last.running;
  const changed = p.running !== last.running;
  last = { running: p.running, exit: p.exit, stopped: p.stopped, run_name: p.run_name, pid: p.pid };
  if (started) setDrawer(true);
  if (changed) updateMedia();
  if (changed && !p.running) loadPlaytime(); // the session that just ended is in the file by now
  if (changed) for (const id of VISE_IDS) loadViseOf(id); // VISE's log and its state (a run without mods switches it)
  if (p.running) refreshViseLog();
  $('preset').disabled = p.running;
  // Runtimes with their own settings menu do not use presets: the runtime line says so.
  $('preset-field').hidden = OWN_SETTINGS.includes(chosen);
  if (p.log) $('log-file').textContent = p.log;
  // The game writes settings.ini itself while it runs: read only meanwhile, read again when it ends.
  if (changed && pageNow === 'cnfset') {
    if (p.running) showSetState();
    else loadSettings();
  }
  // The game writes into the chosen profile: no profile changes while it runs.
  if (changed && prof.saves) {
    prof.saves.running = p.running;
    drawProfiles();
  }
  $('profile').disabled = p.running || busy;
}

function lineClass(line) {
  if (line.startsWith('> ')) return 'l-cmd';
  if (/\b(ERROR|error|panicked)\b/.test(line)) return 'l-err';
  if (/\bWARN\b/.test(line)) return 'l-warn';
  return '';
}

function addLines(lines) {
  if (!lines.length) return;
  const box = $('log-lines');
  const frag = document.createDocumentFragment();
  for (const line of lines) {
    const row = el('div', lineClass(line));
    row.textContent = line;
    frag.appendChild(row);
  }
  box.appendChild(frag);
  while (box.childElementCount > MAX_SHOWN) box.firstElementChild.remove();
  if ($('follow').checked) box.scrollTop = box.scrollHeight;
}

function setDrawer(open) {
  $('drawer').classList.toggle('is-open', open);
  $('page-play').classList.toggle('log-open', open);
  $('drawer-toggle').setAttribute('aria-expanded', String(open));
  if (open && $('follow').checked) $('log-lines').scrollTop = $('log-lines').scrollHeight;
}

// The sentence for a checked release: what this copy can do with it.
function offerText(u) {
  const r = u.release;
  if (u.offer === 'update') return `Version ${r.version} is ready. This launcher is ${ownVersion}.`;
  if (u.offer === 'install') {
    return u.installed
      ? `Release ${r.version} is newer than the installed copy (${u.installed}).`
      : `Release ${r.version} is not installed on this PC yet.`;
  }
  return u.running_installed
    ? `Version ${ownVersion} is the newest release.`
    : `The installed copy has the newest release (${r.version}).`;
}

function updateText(u) {
  const r = u.release;
  switch (u.phase) {
    case 'checking': return 'Looking for the newest release...';
    case 'failed': return u.note || 'The update failed.';
    case 'downloading': return `Downloading ${r.version}: ${megabytes(u.done)} of ${megabytes(u.total)} MB`;
    case 'installing': return `Installing ${r.version}...`;
    case 'restarting': return `Starting the new launcher ${r.version}...`;
    case 'checked': {
      if (!u.limited_until) return offerText(u);
      return `${offerText(u)} (GitHub's limit for this PC is used up until ${clock(u.limited_until)}: this is the last known release.)`;
    }
    default: return 'Not checked yet.';
  }
}

function showUpdate(u) {
  const working = ['downloading', 'installing', 'restarting'].includes(u.phase);
  const offered = u.phase === 'checked' && (u.offer === 'update' || u.offer === 'install');
  $('update-desc').textContent = updateText(u);
  $('update-desc').classList.toggle('is-bad', u.phase === 'failed');
  const where = u.running_installed ? `Installed in ${u.app_dir}` : `This copy is a build. Installs go to ${u.app_dir}`;
  $('update-where').textContent = u.app_dir ? where : '-';
  $('update-bar').hidden = !working;
  const share = u.total ? Math.min(100, (100 * u.done) / u.total) : 0;
  $('update-fill').style.width = `${u.phase === 'downloading' ? share : 100}%`;
  $('check-update').disabled = working || u.phase === 'checking';
  $('install-update').hidden = !offered;
  if (offered) $('install-text').textContent = `${u.offer === 'update' ? 'Update to' : 'Install'} ${u.release.version}`;
  $('side-update').hidden = !offered && !working;
  $('side-update-text').textContent = working ? 'Updating...' : `Update ${offered ? u.release.version : ''} ready`;
}

// The popup opens by itself once per offered version and launcher start.
let splashShownFor = '';
let splashOpen = false;

function setSplash(open) {
  splashOpen = open;
  $('splash').hidden = !open;
  if (open) $('splash-install').focus();
}

function splashCount(u) {
  if (u.phase === 'downloading') return `${megabytes(u.done)} of ${megabytes(u.total)} MB`;
  if (u.phase === 'installing' || u.phase === 'restarting') return 'Download checked';
  return u.release ? `${megabytes(u.release.size)} MB download` : '';
}

function showSplash(u) {
  const offered = u.phase === 'checked' && (u.offer === 'update' || u.offer === 'install');
  if (offered && splashShownFor !== u.release.version) {
    splashShownFor = u.release.version;
    setSplash(true);
  }
  if (!splashOpen || !u.release) return;
  const working = ['downloading', 'installing', 'restarting'].includes(u.phase);
  const failed = u.phase === 'failed';
  const from = u.offer === 'update' ? `This launcher is ${ownVersion}.` : 'Not installed on this PC yet.';
  $('splash-title').textContent = working ? `Installing Kira ${u.release.version}` : `Kira ${u.release.version} is ready`;
  $('splash-step').textContent = failed || working ? updateText(u) : from;
  $('splash-step').classList.toggle('is-bad', failed);
  const share = u.total ? Math.min(100, (100 * u.done) / u.total) : 0;
  $('splash-fill').style.width = `${u.phase === 'downloading' ? share : working ? 100 : 0}%`;
  $('splash-count').textContent = splashCount(u);
  $('splash-install').disabled = working;
  $('splash-install').textContent = failed ? 'Try again' : 'Install now';
  $('splash-later').disabled = working;
}

async function tick() {
  try {
    const p = await invoke('poll', { since: next });
    next = p.next;
    addLines(p.lines);
    setRun(p);
    showRuntimes(p.runtimes, p.running);
    showRuntimeList();
    showUpdate(p.update);
    showSplash(p.update);
  } catch (e) {
    showError(String(e));
  }
}

// ---- CNF settings page (L1c-1): the build's options.ini and its F10 settings.ini as rows ----
const SET_GROUPS = [
  ['display', 'Display & output'],
  ['upscaling', 'Upscaling & frame generation'],
  ['performance', 'Performance & shaders'],
  ['controls', 'Mouse & controls'],
  ['advanced', 'Advanced'],
];
const RESET_ICON = '<svg class="i" viewBox="0 0 24 24" aria-hidden="true"><path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/></svg>';
const set = { id: null, page: null, edits: {}, group: 'display', from: 'play', armed: '', ui: {} };
// The settings analyzer's view (L1c-3, below leaveSettings).
const ana = { open: false, data: null, picked: {}, armed: false, done: '' };
const rowKey = (r) => `${r.file}:${r.key}`;
const valueOf = (r) => (rowKey(r) in set.edits ? set.edits[rowKey(r)] : r.value);
const fileOf = (r) => (r.file === 'options' ? 'options.ini' : 'settings.ini');
const setLocked = () => last.running || busy;

function openSettings(id) {
  if (pageNow !== 'cnfset') set.from = pageNow;
  if (set.id !== id) {
    set.edits = {};
    set.group = 'display';
  }
  set.id = id;
  set.armed = '';
  closeAnalysis();
  $('set-title').textContent = `Settings: ${VERSIONS[id][1]}`;
  showPage('cnfset');
  loadSettings();
}

async function loadSettings() {
  try {
    set.page = await invoke('cnf_settings', { id: set.id });
  } catch (e) {
    set.page = null;
    showError(String(e));
  }
  drawSettings();
}

function setNote() {
  const p = set.page;
  if (!p) return 'The settings could not be read.';
  if (!p.installed) return `${VERSIONS[set.id][1]} is not installed. Install it on the Runtimes page first.`;
  if (!p.game_file) {
    return 'Start the game once with this build: the settings of its F10 menu appear here afterwards.'
      + (p.options_file ? ' The start options below work already.' : '');
  }
  return '';
}

function drawSettings() {
  const p = set.page;
  const note = setNote();
  $('set-note').textContent = note;
  $('set-note').hidden = !note;
  const rows = p && p.installed ? p.rows : [];
  $('set-layout').hidden = !rows.length || ana.open;
  $('ana').hidden = !ana.open;
  $('set-bar').hidden = !rows.length && !(p && p.undo);
  const profile = p && p.profile;
  $('set-title').textContent = `Settings: ${VERSIONS[set.id][1]}` + (profile ? `, profile ${profile}` : '');
  const files = [p && p.options_file ? 'options.ini (read at each start)' : '', p && p.game_file ? 'the F10 menu\'s settings.ini' : '']
    .filter(Boolean).join(' and ');
  const where = profile ? `the save profile "${profile}", its own copy of` : "the build's own";
  $('set-lead').textContent = (files
    ? `Written into ${where} ${files}. Every comment in them stays.`
    : `Written into ${where} settings files.`)
    + (profile ? ' Each start copies them into the build, and F10 changes go back into the profile when the game ends.'
      : ' Changes apply at the next start.');
  if (rows.length && !rows.some((r) => r.group === set.group)) set.group = rows[0].group;
  drawSetMenu();
  drawSetRows();
  showSetState();
}

function drawSetMenu() {
  const rows = set.page ? set.page.rows : [];
  const items = SET_GROUPS.filter(([id]) => rows.some((r) => r.group === id)).map(([id, name]) => {
    const item = el('button', 'set-menu-item');
    item.type = 'button';
    item.dataset.group = id;
    item.classList.toggle('is-active', id === set.group);
    item.append(el('span', '', name), el('span', 'set-count'));
    item.addEventListener('click', () => {
      set.group = id;
      drawSetMenu();
      drawSetRows();
    });
    return item;
  });
  $('set-menu').replaceChildren(...items);
}

function choiceControl(r) {
  const select = el('select', 'select');
  const values = r.choices.includes(r.value) ? r.choices : [...r.choices, r.value];
  select.append(...values.map((v) => new Option(v, v)));
  select.value = valueOf(r);
  select.addEventListener('change', () => editSetting(r, select.value));
  return select;
}

function freeControl(r) {
  const input = el('input', 'set-input');
  input.type = 'text';
  input.spellcheck = false;
  input.value = valueOf(r);
  input.placeholder = r.default;
  const list = el('datalist');
  list.id = `dl-${r.file}-${r.key}`;
  list.append(...r.choices.map((v) => new Option(v, v)));
  input.setAttribute('list', list.id);
  input.addEventListener('input', () => editSetting(r, input.value.trim()));
  return [input, list];
}

function setTags(r) {
  const tags = el('div', 'set-tags');
  if (r.rebuild) tags.append(el('span', 'tag tag-warn', 'Rebuilds shaders'));
  if (r.set_by) tags.append(el('span', 'tag', r.set_by.startsWith("Kira's start") ? 'Kira sets this' : 'Set by options.ini'));
  if (r.untested) tags.append(el('span', 'tag', 'Effect not known'));
  return tags;
}

function setRow(r) {
  const row = el('div', 'set-row');
  const text = el('div', 'set-text');
  text.append(el('span', 'set-name', r.label), setTags(r));
  const control = el('div', 'set-control');
  const parts = r.free ? freeControl(r) : [choiceControl(r)];
  const reset = el('button', 'set-reset');
  reset.type = 'button';
  reset.innerHTML = RESET_ICON;
  reset.title = `Back to ${r.default}`;
  reset.setAttribute('aria-label', `Set ${r.label} back to ${r.default}`);
  reset.addEventListener('click', () => {
    parts[0].value = r.default;
    editSetting(r, r.default);
  });
  control.append(...parts, reset);
  row.append(text, control);
  row.addEventListener('mouseenter', () => showSetHelp(r));
  row.addEventListener('focusin', () => showSetHelp(r));
  set.ui[rowKey(r)] = { r, row, input: parts[0], reset };
  return row;
}

function setSection(title, rows) {
  const out = [];
  if (!rows.length) return out;
  if (title) out.push(el('p', 'set-sub', title));
  out.push(...rows.map(setRow));
  return out;
}

function drawSetRows() {
  set.ui = {};
  const rows = (set.page ? set.page.rows : []).filter((r) => r.group === set.group);
  const name = (SET_GROUPS.find(([id]) => id === set.group) || ['', ''])[1];
  const opts = rows.filter((r) => r.file === 'options');
  const game = rows.filter((r) => r.file === 'game' && !r.untested);
  const both = opts.length && game.length;
  const parts = [el('h3', 'set-group-title', name)];
  parts.push(...setSection(both ? 'Start options (options.ini)' : '', opts));
  parts.push(...setSection(both ? 'Game menu (F10)' : '', game));
  const untested = rows.filter((r) => r.untested);
  if (untested.length) {
    const fold = el('details', 'set-fold');
    fold.append(el('summary', '', `Untested game settings (${untested.length}): effect not known`), ...untested.map(setRow));
    parts.push(fold);
  }
  $('set-rows').replaceChildren(...parts);
  showSetState();
}

function showSetHelp(r) {
  $('set-help-name').textContent = r.label;
  const extra = [];
  if (r.free) extra.push(`Allowed: ${r.choices.length ? `${r.choices.join(', ')} or ` : ''}${r.free}.`);
  if (r.set_by && r.set_by.startsWith("Kira's start")) extra.push(`${r.set_by} sets this at the start; a value here wins over it.`);
  else if (r.set_by) extra.push(`${r.set_by} wins over this row: change it there.`);
  if (r.rebuild) extra.push('A change translates every shader again at the next start (20 to 30 minutes).');
  $('set-help-text').textContent = [r.help || 'The file has no description for it.', ...extra].join(' ');
  $('set-help-where').textContent = `${fileOf(r)}  ·  ${r.key}  ·  default ${r.default}`;
}

function editSetting(r, value) {
  const key = rowKey(r);
  if (value === r.value) delete set.edits[key];
  else set.edits[key] = value;
  set.armed = '';
  showSetState();
}

// Menu counts, row marks, the summary and the save bar, without drawing the rows again (keeps focus).
function showSetState() {
  const rows = set.page ? set.page.rows : [];
  const locked = setLocked();
  for (const item of $('set-menu').children) {
    const n = rows.filter((r) => r.group === item.dataset.group && valueOf(r) !== r.default).length;
    const count = item.querySelector('.set-count');
    count.textContent = n ? String(n) : '';
    count.hidden = !n;
  }
  for (const { r, row, input, reset } of Object.values(set.ui)) {
    row.classList.toggle('is-changed', rowKey(r) in set.edits);
    input.disabled = locked;
    reset.disabled = locked || valueOf(r) === r.default;
  }
  drawSetSummary(rows);
  showSetBar(locked);
}

function drawSetSummary(rows) {
  const changed = rows.filter((r) => valueOf(r) !== r.default);
  const items = changed.map((r) => {
    const li = el('li');
    li.append(el('span', '', r.label), el('span', '', valueOf(r)));
    return li;
  });
  if (!items.length) items.push(el('li', 'is-empty', 'Everything is on its default.'));
  $('set-summary').replaceChildren(...items);
}

function showSetBar(locked) {
  const n = Object.keys(set.edits).length;
  const state = $('set-state');
  state.classList.remove('is-bad');
  for (const id of ['set-save', 'set-discard', 'set-analyze']) $(id).hidden = ana.open;
  $('ana-back').hidden = !ana.open;
  $('ana-apply').hidden = !ana.open;
  const analyze = $('set-analyze');
  analyze.disabled = locked || n > 0 || !(set.page && set.page.installed && set.page.rows.length);
  analyze.title = n ? 'Save or discard your changes first.' : 'Suggests settings for this PC from the builds\' own descriptions.';
  if (ana.open) {
    $('set-undo').hidden = !(set.page && set.page.undo);
    $('set-undo').disabled = locked;
    return showAnaBar(locked);
  }
  const rebuildAsked = set.armed && set.armed !== 'leave';
  if (last.running) state.textContent = 'The game is running and writes these settings itself: read only until it ends.';
  else if (rebuildAsked) state.textContent = set.armed;
  else state.textContent = n ? `${n} unsaved change${n === 1 ? '' : 's'}` : 'No changes';
  $('set-save').disabled = locked || !n;
  $('set-save').textContent = rebuildAsked ? 'Save anyway' : 'Save';
  $('set-discard').disabled = locked || !n;
  $('set-undo').hidden = !(set.page && set.page.undo);
  $('set-undo').disabled = locked;
}

function setChanges() {
  return Object.entries(set.edits).map(([k, value]) => {
    const at = k.indexOf(':');
    return { file: k.slice(0, at), key: k.slice(at + 1), value };
  });
}

async function saveSettings() {
  const rows = set.page ? set.page.rows : [];
  const rebuild = rows.filter((r) => r.rebuild && rowKey(r) in set.edits);
  if (rebuild.length && !set.armed) {
    set.armed = `${rebuild.map((r) => r.label).join(', ')}: the next start translates every shader again (20 to 30 minutes).`;
    showSetState();
    return;
  }
  const page = await act('save_cnf_settings', { id: set.id, changes: setChanges() });
  set.armed = '';
  if (!page) return showSetState();
  set.page = page;
  set.edits = {};
  drawSettings();
  $('set-state').textContent = 'Saved. It applies at the next start.';
}

async function undoSettings() {
  const page = await act('undo_cnf_settings', { id: set.id });
  if (!page) return;
  set.page = page;
  set.edits = {};
  closeAnalysis();
  drawSettings();
  $('set-state').textContent = 'The files are back as they were before the last save.';
}

function leaveSettings() {
  const n = Object.keys(set.edits).length;
  if (n && set.armed !== 'leave') {
    set.armed = 'leave';
    showSetBar(setLocked());
    $('set-state').textContent = `${n} unsaved change${n === 1 ? '' : 's'}: press Back again to leave without saving.`;
    return;
  }
  set.armed = '';
  set.edits = {};
  closeAnalysis();
  showPage(set.from);
}

// Settings analyzer (L1c-3): a table setting / now / suggested / why from `analyze_cnf_settings`.
// "change" rows carry a tick (on by default); Apply lists the ticked ones in the bar first and saves
// them on the second click through `save_cnf_settings` (its Undo copy included). Hints and rows
// already right are never applied.
const KIND_ORDER = { change: 0, hint: 1, right: 2 };
const anaKey = (s) => `${s.file}:${s.key}`;
const anaPicks = () => (ana.data ? ana.data.rows.filter((s) => s.kind === 'change' && ana.picked[anaKey(s)]) : []);

function closeAnalysis() {
  Object.assign(ana, { open: false, data: null, picked: {}, armed: false, done: '' });
}

async function analyzeSettings() {
  Object.assign(ana, { open: true, data: null, picked: {}, armed: false, done: '' });
  drawSettings();
  try {
    ana.data = await invoke('analyze_cnf_settings', { id: set.id });
  } catch (e) {
    closeAnalysis();
    showError(String(e));
    return drawSettings();
  }
  for (const s of ana.data.rows) if (s.kind === 'change') ana.picked[anaKey(s)] = true;
  drawAnalysis();
}

function anaPick(s) {
  if (s.kind !== 'change') return el('span', 'ana-pick');
  const box = el('input');
  box.type = 'checkbox';
  box.checked = !!ana.picked[anaKey(s)];
  box.setAttribute('aria-label', `Apply ${s.label}: ${s.suggested}`);
  box.addEventListener('change', () => {
    ana.picked[anaKey(s)] = box.checked;
    ana.armed = false;
    showSetState();
  });
  const label = el('label', 'ana-pick check');
  label.append(box);
  return label;
}

function anaRow(s) {
  const row = el('div', `ana-row is-${s.kind}`);
  row.setAttribute('role', 'row');
  const name = el('div', 'ana-name');
  name.append(el('span', 'set-name', s.label), el('span', 'ana-where', `${s.file === 'options' ? 'options.ini' : 'settings.ini'} · ${s.key}`));
  if (s.rebuild && s.kind !== 'right') name.append(el('span', 'tag tag-warn', 'Rebuilds shaders'));
  const suggested = el('div', 'ana-new');
  suggested.append(el('span', '', s.kind === 'hint' ? `${s.suggested} (only if)` : s.suggested));
  const why = el('div', 'ana-why');
  why.append(el('span', '', s.why), el('span', 'ana-source', `Source: ${s.source}`));
  row.append(anaPick(s), name, el('div', 'ana-now', s.now), suggested, why);
  for (const cell of row.children) cell.setAttribute('role', 'cell');
  return row;
}

function anaHead() {
  const head = el('div', 'ana-row ana-head');
  head.setAttribute('role', 'row');
  for (const t of ['', 'Setting', 'Now', 'Suggested', 'Why']) {
    const cell = el('div', '', t);
    cell.setAttribute('role', 'columnheader');
    head.append(cell);
  }
  return head;
}

function anaAdvice(a) {
  const row = el('div', 'ana-tip');
  row.append(el('span', 'set-name', a.title), el('span', 'ana-tip-now', `Now: ${a.now}`), el('span', 'ana-tip-steps', a.steps));
  return row;
}

function drawAnalysis() {
  drawSettings();
  const d = ana.data;
  $('ana-pc').textContent = d ? `Looked at: ${d.pc}` : 'Reading the PC (about a second)...';
  $('ana-note').textContent = d && d.note ? d.note : '';
  $('ana-note').hidden = !(d && d.note);
  if (!d) {
    $('ana-table').replaceChildren();
    $('ana-advice').replaceChildren();
    return;
  }
  const rows = [...d.rows].sort((a, b) => KIND_ORDER[a.kind] - KIND_ORDER[b.kind]);
  $('ana-table').replaceChildren(...(rows.length
    ? [anaHead(), ...rows.map(anaRow)]
    : [el('p', 'detail-note', 'The builds\' descriptions name nothing for this PC in these settings.')]));
  $('ana-advice').replaceChildren(...(d.advice.length
    ? d.advice.map(anaAdvice)
    : [el('p', 'detail-note', 'Nothing to change in Windows or the BIOS for the game.')]));
}

function showAnaBar(locked) {
  const state = $('set-state');
  const picks = anaPicks();
  const apply = $('ana-apply');
  apply.disabled = locked || !ana.data || !picks.length;
  apply.textContent = ana.armed ? 'Apply now' : `Apply ${picks.length || ''}`.trim();
  if (last.running) state.textContent = 'The game is running and writes these settings itself: read only until it ends.';
  else if (ana.armed) state.textContent = anaPrompt(picks);
  else if (ana.done) state.textContent = ana.done;
  else if (!ana.data) state.textContent = 'Reading the PC...';
  else {
    const all = ana.data.rows.filter((s) => s.kind === 'change').length;
    state.textContent = all ? `${picks.length} of ${all} suggested change${all === 1 ? '' : 's'} ticked. Nothing changes before you apply.`
      : 'Nothing to change: every setting with a rule already fits this PC.';
  }
}

// Apply writes into the analyzer's own save profile (made the first time as a copy of the profile in
// use, then used for starts), so the player's own profiles are never changed by it.
function anaPrompt(picks) {
  const current = set.page && set.page.profile;
  const own = current && /^Analyzer( \d+)?$/.test(current) ? `the analyzer's profile "${current}"`
    : `the analyzer's own save profile${current ? ` (made from "${current}" the first time; "${current}" stays as it is)` : ''}`;
  const list = picks.map((s) => `${s.label} ${s.now} -> ${s.suggested}`).join('; ');
  const rebuild = picks.some((s) => s.rebuild) ? ' The next start translates every shader again (20 to 30 minutes).' : '';
  return `Apply into ${own}, which then starts the game: ${list}.${rebuild}`;
}

async function applyAnalysis() {
  const picks = anaPicks();
  if (!picks.length) return;
  if (!ana.armed) {
    ana.armed = true;
    return showSetState();
  }
  const changes = picks.map((s) => ({ file: s.file, key: s.key, value: s.suggested }));
  const page = await act('apply_analysis', { id: set.id, changes });
  ana.armed = false;
  if (!page) return showSetState();
  set.page = page;
  set.edits = {};
  for (const s of picks) Object.assign(s, { now: s.suggested, kind: 'right' });
  ana.picked = {};
  ana.done = `Applied ${picks.length} change${picks.length === 1 ? '' : 's'} into the profile "${page.profile}", now in use. `
    + 'Your other profiles stay as they were; Manage saves switches back.';
  drawAnalysis();
  loadProfiles(false);
}

// Save profiles (L1c-2): PLAY's Save profile field and the profiles page. Every command answers
// with the whole page (`Saves`), which both redraw from.
const prof = { saves: null, from: 'play', edit: null, armed: '', armTimer: null };
const ARM_MS = 4000;

const sizeText = (bytes) => (bytes < 1048576 ? `${Math.max(1, Math.round(bytes / 1024))} KB` : `${megabytes(bytes)} MB`);
const profLocked = () => !prof.saves || prof.saves.running || busy;

function profileFacts(p) {
  if (!p.files) return 'No saves yet';
  const files = `${p.files} file${p.files === 1 ? '' : 's'}`;
  const when = p.changed ? `, last saved ${stamp(p.changed * 1000)}` : '';
  return `${files}, ${sizeText(p.bytes)}${when}`;
}

// ---- VISE (V1): the mod loader in the CNF builds: install, update, on/off, remove, and its line on PLAY ----
const VISE_IDS = ['cnf', 'cnf-amd'];
const vise = { info: {}, log: {}, newest: null, working: {}, kept: {}, seen: {}, armed: {} };
const VISE_WORKING = { install_vise: 'Installing VISE', set_vise: 'Switching VISE', remove_vise: 'Removing VISE' };

const viseOf = (id) => (vise.info[id] && vise.info[id].installed) || null;

// The Remove button's second click text: removing the runtime also removes VISE's files and the player's mods in bin\.
function removeLabel(id) {
  if (!removeArmed[id]) return 'Remove';
  return viseOf(id) ? 'Click again: VISE and your mods go too' : 'Click again to remove';
}

async function loadViseOf(id) {
  try {
    const [info, log] = await Promise.all([invoke('vise_info', { runtime: id }), invoke('vise_log', { runtime: id })]);
    vise.info[id] = info;
    vise.log[id] = log;
  } catch (e) {
    console.warn('vise', e);
    return;
  }
  showVise();
}

// VISE's newest release for the Install button; `ask` asks GitHub even when the list was kept.
async function checkVise(ask) {
  try {
    vise.newest = await invoke('vise_newest', { ask });
  } catch (e) {
    console.warn('vise newest', e);
    return;
  }
  showVise();
}

async function viseDo(id, command, args = {}) {
  vise.working[id] = command;
  vise.kept[id] = [];
  showVise();
  const result = await act(command, { runtime: id, ...args });
  vise.working[id] = null;
  if (command === 'remove_vise' && Array.isArray(result)) vise.kept[id] = result;
  await loadViseOf(id);
  if (command === 'install_vise') checkVise(false);
  if (pageNow === 'mods') {
    loadMods(); // VISE came or went: the list's "needs VISE" follows
    checkMods(false);
  }
}

function viseButton(label, onClick, cls = 'btn') {
  const button = el('button', cls, label);
  button.type = 'button';
  button.addEventListener('click', onClick);
  return button;
}

// The block on a CNF card: a label, one line of state, then what can be done.
function viseBox(id) {
  const box = el('div', 'vise-box');
  box.hidden = true;
  const state = el('p', 'row-desc');
  const actions = el('div', 'row-actions vise-actions');
  const install = viseButton('Install VISE', () => viseDo(id, 'install_vise'), 'btn btn-accent');
  const power = viseButton('Turn mods off', () => viseDo(id, 'set_vise', { on: !(viseOf(id) && viseOf(id).enabled) }));
  const folders = ['plugins', 'scripts', 'mods'].map((which) => viseButton(`${which[0].toUpperCase()}${which.slice(1)} folder`, () => act('open_vise_folder', { runtime: id, which })));
  const remove = viseButton('Remove VISE', () => {
    if (!vise.armed[id]) {
      vise.armed[id] = true;
      remove.textContent = 'Click again to remove VISE';
      setTimeout(() => { vise.armed[id] = false; showVise(); }, 4000);
      return;
    }
    vise.armed[id] = false;
    viseDo(id, 'remove_vise');
  });
  actions.append(install, power, ...folders, remove);
  box.append(el('span', 'field-label', 'VISE mod loader'), state, actions);
  return { box, state, install, power, folders, remove };
}

function viseStateText(id, info) {
  const working = vise.working[id];
  if (working) return `${VISE_WORKING[working]}...`;
  const newest = vise.newest && vise.newest.version;
  const kept = vise.kept[id] || [];
  const keptText = kept.length ? ` Kept ${kept.length} file${kept.length === 1 ? '' : 's'} you changed: ${kept.join(', ')}.` : '';
  if (!info.installed) {
    const offer = newest
      ? ` Install downloads VISE ${newest} (${sizeText(vise.newest.size)}) from github.com/letilav0/VISE and checks it against its checksums.`
      : ' The release page did not answer yet.';
    return `Not installed. Most mods need it: it loads plugins, scripts and mod files.${offer}${keptText}`;
  }
  const version = info.installed.version || 'unknown version';
  const power = info.installed.enabled ? 'on' : 'off, mods do not load';
  const update = newest && info.installed.version !== newest ? ` · ${newest} is available` : '';
  return `Installed ${version} · ${power}${update}`;
}

function showViseCard(id) {
  const ui = cnfCards[id] && cnfCards[id].vise;
  const info = vise.info[id];
  if (!ui) return;
  ui.box.hidden = !(info && info.folder);
  if (ui.box.hidden) return;
  const inst = info.installed;
  const newest = vise.newest && vise.newest.version;
  const locked = last.running || busy || !!vise.working[id];
  ui.state.textContent = viseStateText(id, info);
  ui.install.hidden = !!inst && (!newest || inst.version === newest);
  ui.install.textContent = inst ? 'Update VISE' : 'Install VISE';
  ui.install.disabled = locked || !newest;
  ui.power.hidden = !inst;
  ui.power.textContent = inst && inst.enabled ? 'Turn mods off' : 'Turn mods on';
  ui.power.disabled = locked;
  for (const button of ui.folders) {
    button.hidden = !inst;
    button.disabled = locked;
  }
  ui.remove.hidden = !inst;
  ui.remove.disabled = locked;
  ui.remove.textContent = vise.armed[id] ? 'Click again to remove VISE' : 'Remove VISE';
}

// PLAY: one line about VISE for the chosen build, and the "Without mods" button while it is on.
function showVisePlay() {
  const info = vise.info[chosen];
  const inst = VISE_IDS.includes(chosen) && info && info.installed;
  const line = $('play-vise');
  line.hidden = !inst;
  $('play-plain').hidden = !(inst && inst.enabled);
  if (!inst) return;
  if (!inst.enabled) {
    line.textContent = last.running ? 'VISE is off for this start: mods do not load.' : 'VISE is off: mods do not load. Turn it on on the CNF page.';
    return;
  }
  const log = vise.log[chosen] || {};
  let text = `VISE${inst.version ? ` ${inst.version}` : ''} is on`;
  if (!log.found) text += ' · its log appears after the first start';
  else if (log.matched && log.plugins.length) text += ` · loaded ${log.plugins.length} plugin${log.plugins.length === 1 ? '' : 's'} at the last start`;
  else if (log.matched) text += ' · found the game at the last start but loaded no plugins';
  else text += ` · did not load at the last start: ${log.problem || 'it did not recognise the game build, see vise.log'}`;
  line.textContent = text;
}

function showVise() {
  for (const id of VISE_IDS) showViseCard(id);
  showVisePlay();
  if (pageNow === 'mods') drawMods();
}

// ---- Mods (M2): Kira's own list of mods for the CNF builds; every file an install writes is journaled ----
const mods = { runtime: 'cnf-amd', view: null, newest: {}, working: null, ask: '', armed: '', kept: {}, limited: null };
const MODS_WORKING = { install_mod: 'Installing', set_mod: 'Switching', remove_mod: 'Removing' };

async function loadMods() {
  const runtime = mods.runtime;
  let view;
  try {
    view = await invoke('mods_list', { runtime });
  } catch (e) {
    console.warn('mods', e);
    return;
  }
  if (runtime !== mods.runtime) return;
  mods.view = view;
  drawMods();
}

// Each mod's newest release (kept 15 minutes); `ask` asks GitHub even when the answer was kept.
async function checkMods(ask) {
  const runtime = mods.runtime;
  let answer = null;
  try {
    answer = await invoke('mods_newest', { runtime, ask });
  } catch (e) {
    console.warn('mods newest', e);
  }
  if (runtime !== mods.runtime) return;
  mods.newest = answer ? Object.fromEntries(answer.found.map((f) => [f.id, f])) : {};
  mods.limited = answer ? answer.limited_until : null;
  drawMods();
}

function modsRuntimes() {
  const select = $('mods-runtime');
  const options = VISE_IDS.map((id) => {
    const r = runtimeList.find((x) => x.id === id);
    return new Option(r && r.installed ? VERSIONS[id][1] : `${VERSIONS[id][1]} (not installed)`, id);
  });
  select.replaceChildren(...options);
  select.value = mods.runtime;
}

function openMods() {
  if (VISE_IDS.includes(chosen)) mods.runtime = chosen;
  mods.ask = '';
  mods.armed = '';
  modsRuntimes();
  loadMods();
  checkMods(false);
}

async function modDo(id, command, args = {}) {
  mods.working = { id, command };
  mods.ask = '';
  mods.kept[id] = [];
  drawMods();
  const result = await act(command, { runtime: mods.runtime, id, ...args });
  mods.working = null;
  if (Array.isArray(result)) mods.kept[id] = result;
  else if (result && result.kept) mods.kept[id] = result.kept;
  await loadMods();
  checkMods(false);
}

const modFiles = (m) => m.install.map((s) => s.to.replace(/\//g, '\\')).join(', ');

function modFacts(m) {
  const kind = { plugin: 'Plugin', script: 'Script', files: 'Files' }[m.kind] || m.kind;
  return `${m.author ? `by ${m.author} · ` : ''}${m.repo} · ${kind}`;
}

// What the page says under a mod's name: what is installed, what is wrong, what an install would fetch.
function modState(m, found) {
  const w = mods.working;
  if (w && w.id === m.id) return `${MODS_WORKING[w.command]}...`;
  const s = m.state;
  const kept = mods.kept[m.id] || [];
  const keptText = kept.length ? ` Kept ${kept.length} file${kept.length === 1 ? '' : 's'} you changed: ${kept.join(', ')}.` : '';
  if (!s.installed) {
    if (!mods.view.vise) return `Needs VISE${m.needs_vise ? ` ${m.needs_vise} or newer` : ''}: install it above first.${keptText}`;
    if (!found) return `The release page did not answer yet.${keptText}`;
    return found.error ? `${found.error}${keptText}` : `Newest release: ${found.tag} (${sizeText(found.size)}).${keptText}`;
  }
  const bits = [`Installed ${s.version}`];
  if (!s.enabled) bits.push('off, VISE does not load it');
  if (found && found.update) bits.push(`${found.tag} is available`);
  if (!s.complete) bits.push('the last install stopped halfway: Remove cleans up');
  if (s.missing.length) bits.push(`missing: ${s.missing.join(', ')}`);
  return bits.join(' · ') + keptText;
}

// The warning before every install or update: what it fetches, what it writes, that Kira has not checked it.
function modWarning(m, found) {
  return `Kira has not checked this mod, and it runs inside the game. This downloads ${m.repo} ${found.tag} (${sizeText(found.size)}), `
    + `checks it against GitHub's checksum and writes: ${modFiles(m)}. Remove undoes exactly this.`;
}

function modActions(m, found, locked) {
  const s = m.state;
  const actions = [];
  const offer = found && !found.error && found.tag;
  if (mods.ask === m.id && offer) {
    const go = plainButton(s.installed ? 'Update' : 'Install', () => modDo(m.id, 'install_mod'), locked);
    go.classList.add('btn-accent');
    return [go, plainButton('Cancel', () => { mods.ask = ''; drawMods(); }, false)];
  }
  if (!s.installed) {
    const install = plainButton('Install', () => { mods.ask = m.id; mods.armed = ''; drawMods(); }, locked || !offer || !mods.view.vise);
    install.classList.add('btn-accent');
    return [install];
  }
  if (found && found.update && offer) {
    const update = plainButton('Update', () => { mods.ask = m.id; mods.armed = ''; drawMods(); }, locked);
    update.classList.add('btn-accent');
    actions.push(update);
  }
  if (m.can_switch) actions.push(plainButton(s.enabled ? 'Turn off' : 'Turn on', () => modDo(m.id, 'set_mod', { on: !s.enabled }), locked));
  const armed = mods.armed === m.id;
  const remove = plainButton(armed ? 'Click again to remove' : 'Remove', () => {
    if (!armed) {
      mods.armed = m.id;
      setTimeout(() => { if (mods.armed === m.id) { mods.armed = ''; drawMods(); } }, 4000);
      drawMods();
      return;
    }
    mods.armed = '';
    modDo(m.id, 'remove_mod');
  }, locked);
  remove.classList.toggle('btn-armed', armed);
  actions.push(remove);
  return actions;
}

function modRow(m, locked) {
  const found = mods.newest[m.id];
  const row = el('div', 'row mod-row');
  const text = el('div', 'row-text');
  const name = el('span', 'row-name', m.name);
  if (m.state.installed) name.append(el('span', `tag${m.state.enabled ? ' tag-kira' : ''}`, m.state.enabled ? 'Installed' : 'Off'));
  text.append(name);
  if (m.summary) text.append(el('span', 'row-desc', m.summary));
  text.append(el('span', 'row-path', modFacts(m)), el('span', 'row-desc', modState(m, found)));
  if (mods.ask === m.id && found && found.tag) text.append(el('p', 'set-note', modWarning(m, found)));
  const actions = el('div', 'row-actions');
  actions.append(...modActions(m, found, locked));
  row.append(text, actions);
  return row;
}

function drawModsVise(locked) {
  const id = mods.runtime;
  const info = { folder: mods.view.folder, installed: mods.view.vise };
  $('mods-vise').textContent = mods.view.folder ? viseStateText(id, info) : 'This build is not installed: install it on the Runtimes page first.';
  const newest = vise.newest && vise.newest.version;
  const inst = info.installed;
  const buttons = [];
  if (mods.view.folder && (!inst || (newest && inst.version !== newest))) {
    buttons.push(viseButton(inst ? 'Update VISE' : 'Install VISE', () => viseDo(id, 'install_vise'), 'btn btn-accent'));
    buttons[0].disabled = locked || !newest;
  }
  $('mods-vise-actions').replaceChildren(...buttons);
}

function drawMods() {
  if (!mods.view) return;
  const view = mods.view;
  const locked = last.running || busy || !!mods.working || !!vise.working[mods.runtime] || !view.folder;
  const note = $('mods-note');
  const warning = view.error || (last.running ? 'The game is running: stop it to install, switch or remove mods.' : '');
  note.hidden = !warning;
  note.textContent = warning;
  $('mods-runtime').disabled = !!mods.working || !!vise.working[mods.runtime];
  drawModsVise(locked);
  $('mods-list-note').textContent = view.mods.length
    ? 'The mods Kira can install for this build. Each install is written down and can be undone.'
    : "Kira's list has no mods for this build yet.";
  $('mods-rows').replaceChildren(...view.mods.map((m) => modRow(m, locked)));
  $('mods-found').hidden = !view.untracked.length;
  $('mods-found-rows').replaceChildren(...view.untracked.map((path) => {
    const row = el('div', 'row');
    const text = el('div', 'row-text');
    text.append(el('span', 'row-name', path.replace(/\//g, '\\')));
    row.append(text);
    return row;
  }));
}

function wireMods() {
  $('mods-runtime').addEventListener('change', () => {
    mods.runtime = $('mods-runtime').value;
    mods.view = null;
    mods.newest = {};
    mods.ask = '';
    mods.armed = '';
    loadMods();
    checkMods(false);
  });
  $('mods-open-plugins').addEventListener('click', () => act('open_vise_folder', { runtime: mods.runtime, which: 'plugins' }));
  $('mods-open-scripts').addEventListener('click', () => act('open_vise_folder', { runtime: mods.runtime, which: 'scripts' }));
}

// ---- Crash page (Z3): the last crashes Kira saw, an exit-code lookup, common problems, the error report ----
const crashUi = { page: null };

// One code's meaning as rows: its name, what it means, what to try.
function crashMeaningRow(m) {
  const row = el('div', 'row');
  const text = el('div', 'row-text');
  text.append(el('span', 'row-name', m.name ? `${m.hex} · ${m.name}` : `${m.hex} · not in Kira's list`));
  if (m.meaning) {
    text.append(el('span', 'row-desc', m.meaning), el('span', 'row-desc', `Try: ${m.fix}`));
  } else {
    text.append(el('span', 'row-desc', 'Kira lists only codes with a checked source, so it says nothing about this one. Copy the error report and send it with the code.'));
  }
  row.append(text);
  return row;
}

function crashWhen(c) {
  return `${stamp(c.at * 1000)} · ${c.run}${c.log ? ` · ${c.log}` : ''}`;
}

function drawCrash() {
  const page = crashUi.page;
  if (!page) return;
  const last = page.last;
  $('crash-last-note').textContent = last
    ? `${crashWhen(last)} · the game ended with code ${last.code}.`
    : 'No crash recorded yet. A run that ends with an error code (not by Stop) is written down here.';
  $('crash-last').replaceChildren(...(last ? [crashMeaningRow(last)] : []));
  $('crash-problems').replaceChildren(...page.problems.map((p) => {
    const row = el('div', 'row');
    const text = el('div', 'row-text');
    text.append(el('span', 'row-name', p.title), el('span', 'row-desc', p.signs), el('span', 'row-desc', `Fix: ${p.fix}`));
    const actions = el('div', 'row-actions');
    actions.append(plainButton(`Open ${p.page_name}`, () => openCrashFix(p.page), false));
    row.append(text, actions);
    return row;
  }));
  const earlier = page.recent.slice(1);
  $('crash-earlier').hidden = !earlier.length;
  $('crash-earlier-rows').replaceChildren(...earlier.map((c) => {
    const row = el('div', 'row');
    const text = el('div', 'row-text');
    text.append(el('span', 'row-name', c.name ? `${c.hex} · ${c.name}` : c.hex), el('span', 'row-desc', crashWhen(c)));
    row.append(text);
    return row;
  }));
}

async function loadCrash() {
  try {
    crashUi.page = await invoke('crash_info');
  } catch (e) {
    showError(String(e));
    return;
  }
  drawCrash();
}

// The page that fixes a problem; the CNF settings open for the build chosen on PLAY (AMD optimized when it is not a CNF build).
function openCrashFix(page) {
  if (page === 'cnfset') {
    openSettings(CNF_IDS.includes(chosen) ? chosen : 'cnf-amd');
    return;
  }
  showPage(page);
}

async function crashLookup() {
  const answer = $('crash-answer');
  try {
    answer.replaceChildren(crashMeaningRow(await invoke('crash_lookup', { code: $('crash-code').value })));
  } catch (e) {
    const row = el('div', 'row');
    row.append(el('span', 'row-desc is-bad', String(e)));
    answer.replaceChildren(row);
  }
}

// Copied through a hidden text box (see copyPcText).
function copyText(text) {
  const box = el('textarea', 'copy-box');
  box.value = text;
  document.body.append(box);
  box.select();
  const copied = document.execCommand('copy');
  box.remove();
  return copied;
}

async function copyCrashReport() {
  const button = $('crash-copy');
  button.disabled = true;
  button.textContent = 'Reading the PC...';
  let label;
  try {
    label = copyText(await invoke('crash_report')) ? 'Copied' : 'Copy failed';
  } catch (e) {
    showError(String(e));
    label = 'Copy error report';
  }
  button.textContent = label;
  button.disabled = false;
  setTimeout(() => { button.textContent = 'Copy error report'; }, 2000);
}

function wireCrash() {
  $('crash-lookup').addEventListener('click', crashLookup);
  $('crash-code').addEventListener('keydown', (e) => { if (e.key === 'Enter') crashLookup(); });
  $('crash-copy').addEventListener('click', copyCrashReport);
}

// While the game runs, VISE's log fills: PLAY's line follows it (at most every 5 s).
let viseLogAt = 0;
function refreshViseLog() {
  const now = Date.now();
  if (now - viseLogAt < 5000) return;
  viseLogAt = now;
  for (const id of VISE_IDS) {
    invoke('vise_log', { runtime: id }).then((log) => {
      vise.log[id] = log;
      showVisePlay();
    }).catch((e) => console.warn('vise log', e));
  }
}

// ---- Playtime (T1): shown on PLAY, on the save profiles page and on Stats; Settings > Launcher switches it ----
let playtime = { enabled: true, summary: null };

// "12 h 30 min", "45 min": hours, never days.
function hoursText(secs) {
  const mins = Math.floor(secs / 60);
  const [h, m] = [Math.floor(mins / 60), mins % 60];
  if (!h) return `${m} min`;
  return m ? `${h} h ${m} min` : `${h} h`;
}

// "today", "yesterday" or "3 Dec" for a time in seconds since 1970.
function whenText(secs) {
  const d = new Date(secs * 1000);
  const dayStart = (x) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const ago = Math.round((dayStart(new Date()) - dayStart(d)) / 86400000);
  if (ago === 0) return 'today';
  if (ago === 1) return 'yesterday';
  return d.toLocaleDateString('en-GB', { day: 'numeric', month: 'short' });
}

const playSummary = () => (playtime.enabled ? playtime.summary : null);

function profilePlayed(name) {
  const sum = playSummary();
  const found = sum && sum.profiles.find((p) => p.name === name);
  return found ? found.secs : 0;
}

async function loadPlaytime() {
  try {
    playtime = await invoke('playtime_summary');
  } catch (e) {
    console.warn('playtime', e);
    return;
  }
  showPlaytime();
}

function showPlaytime() {
  showPlayLine();
  showPlaytimeSwitch();
  showStatsPlaytime();
  if (prof.saves) drawProfiles();
}

// Under the PLAY buttons: the time with the chosen build and its last session.
function showPlayLine() {
  showVisePlay();
  const box = $('play-time');
  const sum = playSummary();
  // The game's total over every build, as its own value above the runtime.
  $('play-total').hidden = !sum;
  if (sum) $('play-total-value').textContent = sum.total >= 60 ? hoursText(sum.total) : 'Not played yet';
  if (!sum || !sum.runtimes.length) {
    box.hidden = true;
    return;
  }
  const pick = runtimeOptions().find((o) => o.id === chosen);
  const name = pick ? displayName(pick) : chosen;
  const r = sum.runtimes.find((x) => x.id === chosen);
  let text = r
    ? `Played ${hoursText(r.secs)} with ${name} · last session ${hoursText(r.last_secs)}, ${whenText(r.last_end)}`
    : `Not played with ${name} yet · ${hoursText(sum.total)} in total`;
  if (addedOf(chosen)) text += ' · counts the whole run, also its own launcher';
  box.textContent = text;
  box.hidden = false;
}

function showPlaytimeSwitch() {
  $('playtime-switch').setAttribute('aria-checked', String(playtime.enabled));
}

function playtimeRow(label, value) {
  const row = el('div', 'detail-row');
  row.append(el('span', 'detail-label', label), el('span', 'detail-value', value));
  return row;
}

// Stats: the total, the time per build, then the last sessions.
function showStatsPlaytime() {
  const sum = playSummary();
  $('stats-playtime').hidden = !sum;
  if (!sum) return;
  if (!sum.runtimes.length) {
    $('playtime-rows').replaceChildren(el('p', 'detail-note', 'No playtime yet. It is counted from the next start on.'));
    return;
  }
  const totals = el('div', 'detail-group');
  totals.append(el('h3', 'detail-head', 'Total'), playtimeRow('All builds', hoursText(sum.total)));
  for (const r of sum.runtimes) {
    totals.append(playtimeRow(r.label, `${hoursText(r.secs)} · ${r.sessions} session${r.sessions === 1 ? '' : 's'}`));
  }
  if (sum.gone) totals.append(playtimeRow('Deleted profiles', `${hoursText(sum.gone)} (kept in the total)`));
  const recent = el('div', 'detail-group');
  recent.append(el('h3', 'detail-head', `Last ${sum.recent.length === 1 ? 'session' : `${sum.recent.length} sessions`}`));
  for (const s of sum.recent) {
    const profile = s.profile ? `${s.profile}${s.gone ? ' (deleted)' : ''}` : 'no save profile';
    recent.append(playtimeRow(stamp(s.start * 1000), `${s.label} · ${profile} · ${hoursText(s.secs)}`));
  }
  $('playtime-rows').replaceChildren(totals, recent);
}

function zipFacts(z) {
  const when = z.changed ? `, ${dayOf(z.changed * 1000)}` : '';
  return `${z.file}, ${sizeText(z.bytes)}${when}`;
}

async function loadProfiles(prepare) {
  try {
    showSaves(await invoke('save_profiles', { prepare }));
  } catch (e) {
    showError(String(e));
  }
}

function showSaves(saves) {
  if (!saves) return;
  prof.saves = saves;
  const select = $('profile');
  select.replaceChildren(...(saves.profiles.length ? saves.profiles.map((p) => p.name) : [saves.current]).map((n) => new Option(n, n)));
  select.value = saves.current;
  drawProfiles();
  loadPlaytime(); // a created, renamed or deleted profile changes who the time belongs to
}

// On success the row edit closes; on a refusal (a taken or bad name) it stays open to correct.
async function profAct(command, args) {
  disarm();
  const saves = await act(command, args);
  if (saves) prof.edit = null;
  if (saves) showSaves(saves);
  else drawProfiles();
  return saves;
}

function openProfiles() {
  if (pageNow !== 'profiles') prof.from = pageNow;
  prof.edit = null;
  disarm();
  showPage('profiles');
  loadProfiles(true);
}

// Two-click actions (delete, replace): the first click arms the button for ARM_MS.
function arm(key) {
  clearTimeout(prof.armTimer);
  prof.armed = key;
  prof.armTimer = setTimeout(() => { prof.armed = ''; drawProfiles(); }, ARM_MS);
  drawProfiles();
}

function disarm() {
  clearTimeout(prof.armTimer);
  prof.armed = '';
}

function twoClick(key, label, armedLabel, run) {
  const button = el('button', 'btn', prof.armed === key ? armedLabel : label);
  button.type = 'button';
  button.classList.toggle('btn-armed', prof.armed === key);
  button.disabled = profLocked();
  button.addEventListener('click', () => (prof.armed === key ? run() : arm(key)));
  return button;
}

function plainButton(label, run, disabled) {
  const button = el('button', 'btn', label);
  button.type = 'button';
  button.disabled = disabled;
  button.addEventListener('click', run);
  return button;
}

// Copy and Rename ask for the new name in the row itself; Enter confirms, Escape cancels.
function editRow(p) {
  const { mode } = prof.edit;
  const input = el('input', 'set-input');
  input.type = 'text';
  input.spellcheck = false;
  input.maxLength = 60;
  input.value = prof.edit.value;
  input.addEventListener('input', () => { prof.edit.value = input.value; });
  input.setAttribute('aria-label', mode === 'copy' ? `Name of the copy of ${p.name}` : `New name for ${p.name}`);
  const command = mode === 'copy' ? 'copy_profile' : 'rename_profile';
  const confirm = () => profAct(command, { from: p.name, to: input.value });
  input.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') confirm();
    if (e.key === 'Escape') { prof.edit = null; drawProfiles(); }
  });
  const ok = plainButton(mode === 'copy' ? 'Copy' : 'Rename', confirm, profLocked());
  ok.classList.add('btn-accent');
  const cancel = plainButton('Cancel', () => { prof.edit = null; drawProfiles(); }, false);
  const fresh = !prof.edit.shown;
  prof.edit.shown = true;
  setTimeout(() => { input.focus(); if (fresh) input.select(); }, 0);
  return [input, ok, cancel];
}

function startEdit(p, mode) {
  prof.edit = { name: p.name, mode, value: mode === 'copy' ? `${p.name} copy` : p.name, shown: false };
  disarm();
  drawProfiles();
}

function profileActions(p) {
  if (prof.edit && prof.edit.name === p.name) return editRow(p);
  const s = prof.saves;
  const locked = profLocked();
  const use = plainButton(p.name === s.current ? 'In use' : 'Use', () => profAct('set_profile', { name: p.name }), locked || p.name === s.current);
  if (p.name !== s.current) use.classList.add('btn-accent');
  const copy = plainButton('Copy', () => startEdit(p, 'copy'), locked);
  const rename = plainButton('Rename', () => startEdit(p, 'rename'), locked || p.default);
  const open = plainButton('Open folder', () => act('open_profile', { name: p.name }), false);
  const zipped = s.zips.some((z) => z.name.toLowerCase() === p.name.toLowerCase());
  const save = () => profAct('save_to_library', { name: p.name, replace: zipped });
  const toLib = zipped
    ? twoClick(`lib:${p.name}`, 'Save to library', 'Replace the zip', save)
    : plainButton('Save to library', save, locked || !p.files || !s.library_found);
  if (zipped) toLib.disabled = locked || !p.files;
  const actions = [use, copy, rename, open, toLib];
  if (!p.default) actions.push(twoClick(`del:${p.name}`, 'Delete', 'Click to delete', () => profAct('delete_profile', { name: p.name })));
  return actions;
}

function profileRow(p) {
  const row = el('div', 'row prof-row');
  const text = el('div', 'row-text');
  const name = el('span', 'row-name prof-name', p.name);
  if (p.name === prof.saves.current) name.append(el('span', 'tag tag-kira', 'In use'));
  if (p.default) name.append(el('span', 'tag', 'Protected'));
  if (p.analyzer) name.append(el('span', 'tag', 'Made by the analyzer'));
  const desc = el('span', 'row-desc', profileFacts(p));
  const played = profilePlayed(p.name);
  if (played) desc.append(el('span', 'nowrap', ` · ${hoursText(played)} played`));
  text.append(name, desc);
  const actions = el('div', 'row-actions prof-actions');
  actions.append(...profileActions(p));
  row.append(text, actions);
  return row;
}

function zipRow(z) {
  const row = el('div', 'row prof-row');
  const text = el('div', 'row-text');
  text.append(el('span', 'row-name', z.name), el('span', 'row-desc', zipFacts(z)));
  const taken = prof.saves.profiles.some((p) => p.name.toLowerCase() === z.name.toLowerCase());
  const load = () => profAct('load_save_zip', { file: z.file, replace: taken });
  const button = taken
    ? twoClick(`load:${z.file}`, 'Load into profile', 'Replace the profile', load)
    : plainButton('Load into profile', load, profLocked());
  const actions = el('div', 'row-actions');
  actions.append(button);
  row.append(text, actions);
  return row;
}

function profNote(s) {
  if (s.running) return 'The game is running and saves into the profile in use: profiles cannot change until it ends.';
  if (s.did.length) return `${s.did.join(' ')} A zip copy of every moved save is in .backups.`;
  return '';
}

function drawProfiles() {
  const s = prof.saves;
  if (!s) return;
  const note = profNote(s);
  $('prof-note').textContent = note;
  $('prof-note').hidden = !note;
  $('prof-where').textContent = s.root;
  $('prof-name').disabled = profLocked();
  $('prof-create').disabled = profLocked();
  $('prof-rows').replaceChildren(...s.profiles.map(profileRow));
  $('lib-path').textContent = s.library_found ? s.library : `Not found: ${s.library}`;
  $('lib-path').classList.toggle('is-bad', !s.library_found);
  $('lib-open').disabled = !s.library_found;
  $('lib-pick').disabled = busy;
  const empty = el('p', 'row-desc prof-empty', s.library_found ? 'No zips in this folder.' : 'Choose the folder with Change.');
  $('lib-rows').replaceChildren(...(s.zips.length ? s.zips.map(zipRow) : [empty]));
}

async function createProfile() {
  const saves = await profAct('new_profile', { name: $('prof-name').value });
  if (saves) $('prof-name').value = '';
}

function wireProfiles() {
  $('manage-saves').addEventListener('click', openProfiles);
  $('prof-back').addEventListener('click', () => showPage(prof.from));
  $('profile').addEventListener('change', () => profAct('set_profile', { name: $('profile').value }));
  $('prof-create').addEventListener('click', createProfile);
  $('prof-name').addEventListener('keydown', (e) => { if (e.key === 'Enter') createProfile(); });
  $('lib-open').addEventListener('click', () => act('open_library'));
  $('lib-pick').addEventListener('click', () => profAct('pick_library'));
}

async function act(command, args) {
  busy = true;
  showError('');
  let result;
  try {
    result = await invoke(command, args);
  } catch (e) {
    showError(String(e));
  }
  busy = false;
  await tick();
  return result;
}

function showPresetHint() {
  if (chosen === 'revictory') {
    $('preset-hint').textContent = 'Not used: ReVIctory takes the settings from its own launcher.';
    return;
  }
  if (chosen === 'cnf-amd') {
    $('preset-hint').textContent = 'Not used: CNF AMD takes the settings from its options.ini and its F10 menu.';
    return;
  }
  if (chosen === 'larp') {
    $('preset-hint').textContent = 'Not used: LarpCity takes the settings from its F10 menu in the game.';
    return;
  }
  if (chosen === 'cnf') {
    $('preset-hint').textContent = 'Not used: CNF Original takes the settings from its options.ini and its F10 menu.';
    return;
  }
  if (addedOf(chosen)) {
    $('preset-hint').textContent = 'Not used: an added build starts with its start command only.';
    return;
  }
  const pick = presets.find((p) => p.id === $('preset').value);
  $('preset-hint').textContent = pick ? pick.hint : '';
}

function fillPresets(info) {
  presets = info.presets;
  const select = $('preset');
  select.replaceChildren(...presets.map((p) => new Option(p.name, p.id)));
  select.value = info.preset || (presets[0] && presets[0].id) || '';
  showPresetHint();
}

function showInfo(info) {
  ownVersion = info.version;
  gameFound = info.game_found;
  chosen = info.runtime || 'cnf-amd';
  if (groupOf(chosen)) groupPick[groupOf(chosen).id] = chosen;
  consoleChoice = info.console || 'series-x';
  gpuMaker = info.gpu || null;
  hideWhilePlaying = !!info.hide_while_playing;
  $('hide-switch').setAttribute('aria-checked', String(hideWhilePlaying));
  consoleWindow = !!info.console_window;
  $('console-window-switch').setAttribute('aria-checked', String(consoleWindow));
  showConsole();
  $('version').textContent = info.version;
  $('game-path').textContent = info.game_found ? info.game : `Not found: ${info.game}`;
  $('game-path').classList.toggle('is-bad', !info.game_found);
  $('saves-path').textContent = info.saves || 'Not known';
  $('logs-path').textContent = info.logs || 'Not known';
  $('presets-path').textContent = info.presets_file || 'Built-in presets (no file)';
  if (info.presets_problem) showError(info.presets_problem);
}

async function pickGame() {
  const picked = await act('pick_game');
  if (picked) showInfo(await invoke('info'));
}

// PLAY page media: the wallpaper slideshow and the player's own music, both switchable in Settings >
// Launcher. The wallpapers ship with Kira (the slideshow is on by default); without them (assets.ps1 not
// run) the page stays dark. Kira has no music of its own, so without a chosen file it stays quiet.
const SLIDE_MS = 8000;
const FADE_MS = 1200;
const REDUCED = window.matchMedia('(prefers-reduced-motion: reduce)');
const ANIM_DESC = 'The PLAY page shows the wallpapers as a slideshow with a slow zoom. Off: one still wallpaper.';
const SOUND_DESC = 'Music on the PLAY page. It fades out when the game starts or you open another page.';
const media = {
  anim: localStorage.getItem('kira.anim') !== '0',
  sound: localStorage.getItem('kira.sound') === '1',
  volume: Number(localStorage.getItem('kira.volume') || 40),
  walls: Array.from({ length: WALLPAPERS }, (_, i) => i),
  shown: -1,
  layer: 0,
  soundOk: false,
  fade: null,
};

function animOn() {
  return media.anim && !REDUCED.matches;
}

// After Play the music stays off while the game starts (it can take a while to show as running).
const LAUNCH_QUIET_MS = 30000;

// Play: the music fades out at once and stays off while the game starts; if the game never shows as
// running, it may come back after LAUNCH_QUIET_MS.
function quietForLaunch() {
  media.playedAt = Date.now();
  updateMedia();
  setTimeout(updateMedia, LAUNCH_QUIET_MS + 100);
}

function mediaActive() {
  const launching = Date.now() - (media.playedAt || 0) < LAUNCH_QUIET_MS;
  return !$('page-play').hidden && !last.running && !launching && !document.hidden;
}

function pickSlide() {
  const left = media.walls.filter((n) => n !== media.shown);
  return left.length ? left[Math.floor(Math.random() * left.length)] : media.shown;
}

// Two picture layers: the new one fades in over the old one, then the old one fades out.
function showSlide(n) {
  if (n < 0) return;
  const next = $(media.layer ? 'wall-a' : 'wall-b');
  const prev = $(media.layer ? 'wall-b' : 'wall-a');
  media.layer = 1 - media.layer;
  media.shown = n;
  // cover fills the page and crops what does not fit its shape; the crop and the zoom keep the logo.
  const focus = WALL_FOCUS[n] || '50% 50%';
  next.style.objectPosition = focus;
  next.style.transformOrigin = focus;
  const reveal = () => {
    next.hidden = false;
    next.classList.remove('is-on', 'is-zoom');
    void next.offsetWidth; // restarts the zoom on a picture shown before
    next.classList.add('is-on', 'is-zoom');
    // The old picture keeps its zoom while it fades out; it is reset only once it is invisible.
    prev.classList.remove('is-on');
    setTimeout(() => { if (!prev.classList.contains('is-on')) prev.classList.remove('is-zoom'); }, 1800);
  };
  const url = `img/wall-${n + 1}.jpg`;
  next.onload = reveal;
  next.onerror = () => {
    media.walls = media.walls.filter((w) => w !== n);
    if (media.walls.length) showSlide(pickSlide());
  };
  if (next.getAttribute('src') === url && next.complete) reveal();
  else next.src = url;
}

function nextSlide() {
  if (!animOn() || !mediaActive() || media.walls.length < 2) return;
  showSlide(pickSlide());
}

// Fades the music to its volume or to silence; WebView2 may refuse play() before the first click,
// so the first click calls updateMedia again.
function playMusic(on) {
  const music = $('music');
  clearInterval(media.fade);
  const target = on ? media.volume / 100 : 0;
  if (on && music.paused) {
    music.volume = 0;
    music.play().catch((e) => console.info('Music waits for a click:', e.name));
  }
  if (!on && music.paused) return;
  const step = 0.04;
  media.fade = setInterval(() => {
    const v = music.volume;
    if (Math.abs(v - target) <= step) {
      music.volume = target;
      clearInterval(media.fade);
      if (!on) music.pause();
      return;
    }
    music.volume = v + (target > v ? step : -step);
  }, FADE_MS / 25);
}

function updateMedia() {
  const active = mediaActive();
  document.body.classList.toggle('anim-on', animOn());
  document.body.classList.toggle('slides-paused', !active);
  // The music also fades out while another window has the focus; the slideshow keeps going.
  playMusic(active && document.hasFocus() && media.sound && media.soundOk);
}

function showMediaSettings() {
  const anim = $('anim-switch');
  anim.setAttribute('aria-checked', String(animOn()));
  anim.disabled = REDUCED.matches;
  $('anim-desc').textContent = REDUCED.matches ? 'Off, because Windows is set to show fewer animations.' : ANIM_DESC;
  const sound = $('sound-switch');
  sound.setAttribute('aria-checked', String(media.sound && media.soundOk));
  sound.disabled = !media.soundOk;
  $('sound-desc').textContent = media.soundOk ? SOUND_DESC : 'Choose a music file to play on the PLAY page.';
  $('sound-file').textContent = media.own ? `Your music: ${media.own}` : 'No music chosen';
  $('sound-remove').hidden = !media.own;
  $('volume-field').hidden = !media.soundOk || !media.sound;
  $('volume').value = String(media.volume);
}

function setMedia(key, value) {
  media[key] = value;
  const stored = typeof value === 'boolean' ? (value ? '1' : '0') : String(value);
  localStorage.setItem(`kira.${key}`, stored);
  showMediaSettings();
  updateMedia();
}

// The player's own music (Settings > Choose music); without it the page stays quiet.
async function loadMusic() {
  const music = $('music');
  media.soundOk = false;
  if (media.ownUrl) URL.revokeObjectURL(media.ownUrl);
  media.ownUrl = '';
  media.own = (await invoke('own_sound_name')) || '';
  if (media.own) {
    const bytes = await invoke('own_sound');
    media.ownUrl = URL.createObjectURL(new Blob([bytes]));
    music.src = media.ownUrl;
  } else {
    music.pause();
    music.removeAttribute('src');
    music.load();
  }
  showMediaSettings();
}

async function pickMusic() {
  const picked = await act('pick_sound');
  if (!picked) return;
  await loadMusic();
  if (!media.sound) setMedia('sound', true);
}

async function removeMusic() {
  await act('clear_sound');
  await loadMusic();
}

// Settings > Launcher > Build tools (C3c): the size of Kira's own build folder and a two-click remove.
let toolsArmed = 0;

async function loadBuildTools() {
  const bytes = await invoke('build_tools_size');
  const button = $('tools-remove');
  clearTimeout(toolsArmed);
  button.textContent = 'Remove';
  button.disabled = bytes === 0;
  $('tools-desc').textContent = bytes === 0
    ? 'Kira has installed no build tools. They are added when you build CNF Original from its src.zip.'
    : `Rust and the shader compiler Kira installed to build CNF Original, with their downloads: ${sizeText(bytes)}. `
      + "Microsoft's C++ tools stay: remove those in Windows under Settings, Apps. CNF Original stays installed.";
}

async function removeBuildTools() {
  const button = $('tools-remove');
  if (button.textContent === 'Remove') {
    button.textContent = 'Click again to remove';
    toolsArmed = setTimeout(() => { button.textContent = 'Remove'; }, 4000);
    return;
  }
  clearTimeout(toolsArmed);
  const freed = await act('remove_build_tools');
  await loadBuildTools();
  if (typeof freed === 'number') $('tools-desc').textContent = `Removed, ${sizeText(freed)} freed. They are installed again when you build CNF Original.`;
}

function startMedia() {
  const music = $('music');
  music.addEventListener('canplay', () => {
    if (media.soundOk) return;
    media.soundOk = true;
    showMediaSettings();
    updateMedia();
  });
  music.addEventListener('error', () => {
    media.soundOk = false;
    showMediaSettings();
  });
  $('anim-switch').addEventListener('click', () => setMedia('anim', !media.anim));
  $('sound-switch').addEventListener('click', () => setMedia('sound', !media.sound));
  $('playtime-switch').addEventListener('click', async () => {
    await act('set_playtime', { on: !playtime.enabled });
    await loadPlaytime();
  });
  $('hide-switch').addEventListener('click', async () => {
    if (await act('set_hide_while_playing', { on: !hideWhilePlaying }) === undefined) return;
    hideWhilePlaying = !hideWhilePlaying;
    $('hide-switch').setAttribute('aria-checked', String(hideWhilePlaying));
  });
  $('console-window-switch').addEventListener('click', async () => {
    if (await act('set_console_window', { on: !consoleWindow }) === undefined) return;
    consoleWindow = !consoleWindow;
    $('console-window-switch').setAttribute('aria-checked', String(consoleWindow));
  });
  $('volume').addEventListener('input', () => setMedia('volume', Number($('volume').value)));
  $('sound-pick').addEventListener('click', pickMusic);
  $('sound-remove').addEventListener('click', removeMusic);
  $('tools-remove').addEventListener('click', removeBuildTools);
  loadMusic().catch((e) => showError(String(e)));
  document.addEventListener('visibilitychange', updateMedia);
  window.addEventListener('focus', updateMedia);
  window.addEventListener('blur', updateMedia);
  document.addEventListener('pointerdown', () => { if ($('music').paused) updateMedia(); });
  REDUCED.addEventListener('change', () => { showMediaSettings(); updateMedia(); });
  showMediaSettings();
  showSlide(pickSlide());
  updateMedia();
  setInterval(nextSlide, SLIDE_MS);
}

function setSideSmall(small) {
  document.body.classList.toggle('side-is-small', small);
  const label = small ? 'Make the sidebar wider' : 'Make the sidebar smaller';
  $('side-collapse').setAttribute('aria-label', label);
  $('side-collapse').title = label;
  localStorage.setItem('kira.side-small', small ? '1' : '0');
}

// The window has no Windows frame: its own buttons, and the top bar drags it (data-tauri-drag-region).
function wireWindow() {
  const win = window.__TAURI__.window.getCurrentWindow();
  $('win-min').addEventListener('click', () => win.minimize());
  $('win-max').addEventListener('click', () => win.toggleMaximize());
  $('win-close').addEventListener('click', () => win.close());
}

function wire() {
  for (const link of document.querySelectorAll('[data-page]')) {
    link.addEventListener('click', (e) => {
      e.preventDefault();
      showPage(link.dataset.page);
    });
  }
  for (const button of document.querySelectorAll('[data-open]')) {
    button.addEventListener('click', () => act('open_folder', { which: button.dataset.open }));
  }
  wireMods();
  wireCrash();
  $('kira-version').addEventListener('change', () => chooseRuntime($('kira-version').value));
  $('preset').addEventListener('change', () => {
    showPresetHint();
    act('set_preset', { id: $('preset').value });
  });
  $('play').addEventListener('click', () => {
    // Play: quiet while the game starts; Stop: the music may come back as soon as the game ends.
    if (last.running) media.playedAt = 0;
    else quietForLaunch();
    act(last.running ? 'stop' : 'play').then(updateMedia);
  });
  $('play-plain').addEventListener('click', () => {
    quietForLaunch();
    act('play_without_mods').then(updateMedia);
  });
  $('drawer-toggle').addEventListener('click', () => setDrawer(!$('drawer').classList.contains('is-open')));
  $('side-collapse').addEventListener('click', () => setSideSmall(!document.body.classList.contains('side-is-small')));
  $('runtimes-check').addEventListener('click', () => {
    act('check_runtimes', { ask: true });
    checkVise(true);
  });
  $('error-close').addEventListener('click', () => showError(''));
  for (const select of document.querySelectorAll('[data-console]')) {
    select.addEventListener('change', () => chooseConsole(select.value));
  }
  $('pick-game').addEventListener('click', pickGame);
  $('open-setup').addEventListener('click', () => invoke('open_setup').catch((e) => showError(String(e))));
  // The setup window closed: show HOME with the game and runtime it chose (and its option switches).
  window.__TAURI__.event.listen('setup-closed', async () => {
    showInfo(await invoke('info'));
    loadPlaytime();
    showPage('play');
  }).catch((e) => showError(String(e)));
  $('open-settings').addEventListener('click', () => openSettings(chosen));
  $('set-back').addEventListener('click', leaveSettings);
  $('set-save').addEventListener('click', saveSettings);
  $('set-discard').addEventListener('click', () => {
    set.edits = {};
    set.armed = '';
    drawSetRows();
  });
  $('set-undo').addEventListener('click', undoSettings);
  $('set-analyze').addEventListener('click', analyzeSettings);
  $('ana-back').addEventListener('click', () => {
    closeAnalysis();
    drawSettings();
  });
  $('ana-apply').addEventListener('click', applyAnalysis);
  wireProfiles();
  $('pc-check-again').addEventListener('click', runPcCheck);
  $('pc-copy').addEventListener('click', copyPcText);
  for (const tab of document.querySelectorAll('#pw-tabs [data-tab]')) {
    tab.addEventListener('click', () => {
      setPwTab(tab.dataset.tab);
      if (tab.dataset.tab === 'news') closeArticle();
    });
  }
  $('pw-watch').addEventListener('change', () => { if (board) showRace(); });
  for (const chip of document.querySelectorAll('#port-filters [data-value]')) {
    chip.addEventListener('click', () => { if (board) setPortFilter(chip); });
  }
  for (const chip of document.querySelectorAll('#lab-filters [data-filter]')) {
    chip.addEventListener('click', () => { if (board) setLabFilter(chip); });
  }
  $('lab-sort').addEventListener('change', () => { if (board) showLab(); });
  $('pw-back').addEventListener('click', closeArticle);
  for (const button of document.querySelectorAll('#watch-tabs [data-source]')) {
    button.addEventListener('click', () => setWatchSource(button.dataset.source));
  }
  for (const chip of document.querySelectorAll('#bw-filters [data-filter]')) {
    chip.addEventListener('click', () => { if (buildWatch) setBwFilter(chip); });
  }
  $('watch-search').addEventListener('input', () => setWatchSearch($('watch-search').value));
  $('check-update').addEventListener('click', () => act('check_update'));
  $('open-changelog').addEventListener('click', () => invoke('open_changelog').catch((e) => showError(String(e))));
  $('install-update').addEventListener('click', () => {
    setSplash(true);
    act('install_update');
  });
  $('splash-install').addEventListener('click', () => act('install_update'));
  $('splash-later').addEventListener('click', () => setSplash(false));
  $('splash-close').addEventListener('click', () => setSplash(false));
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && splashOpen && !$('splash-later').disabled) setSplash(false);
  });
  wireWindow();
}

async function start() {
  setSideSmall(localStorage.getItem('kira.side-small') === '1');
  loadGameLogo();
  startMedia();
  const info = await invoke('info');
  showInfo(info);
  fillPresets(info);
  wire();
  loadProfiles(false);
  loadPlaytime();
  checkVise(false);
  loadBoard(true);
  loadBuildWatch(true);
  await tick();
  setInterval(tick, 500);
}

start().catch((e) => showError(String(e)));
