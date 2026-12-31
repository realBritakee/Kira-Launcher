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

// Text keys (ui/lang/*.json) of the hint under PLAY's runtime name.
const RUNTIME_HINTS = {
  darner: 'play.hint.darner',
  revictory: 'play.hint.revictory',
  cnf: 'play.hint.cnf',
  larp: 'play.hint.larp',
  'cnf-amd': 'play.hint.cnfamd',
  'larp-neo': 'play.hint.neo',
};
const RUNTIME_TILES = { darner: 'D', revictory: 'RV', cnf: 'C', larp: 'LC', 'larp-neo': 'LN', 'cnf-amd': 'LA', 'cnf-group': 'C', 'larp-group': 'LC' };
// Runtimes that take their settings from their own menu, not from Kira's presets.
const OWN_SETTINGS = ['revictory', 'cnf', 'larp', 'larp-neo', 'cnf-amd', 'darner'];
// The CNF page's builds, in its order; all start as the console chosen there or on PLAY, with the save profiles.
const CNF_IDS = ['cnf', 'larp', 'larp-neo', 'cnf-amd'];
// The builds with Kira's settings page. LarpCity Neo has none yet: its options.ini has other keys.
const SETTINGS_IDS = ['cnf', 'larp', 'cnf-amd', 'darner'];
const ANALYZER_IDS = ['cnf', 'larp', 'cnf-amd']; // "Analyze for this PC" knows the CNF builds only
// The runtimes whose key file Kira edits (KB, keys.json): a "Keys" section, for Darner the whole page.
const KEY_IDS = ['cnf', 'cnf-amd', 'darner', 'larp', 'larp-neo', 'revictory'];
// An added build has a "Keys" section when the backend knows its key file.
const hasKeys = (id) => KEY_IDS.includes(id) || !!addedOf(id)?.keys;
const hasSettings = (id) => SETTINGS_IDS.includes(id) || hasKeys(id);
// Builds marked "Experimental" on their card and in PLAY's Version choice.
const EXPERIMENTAL = ['larp-neo'];
// Runtimes without a release page: installed from a file (CNF Original: the author's src.zip, built by Kira).
const FROM_FILE = ['cnf'];
const PAGES = ['play', 'runtimes', 'watcher', 'stats', 'settings', 'cnfset', 'profiles', 'mods', 'crash', 'servers'];
let pageNow = 'play';
// Settings > Folders > Kira's data folder (datafolder.js), mounted once the page is wired.
let dataFolder = null;
// The "Measure fps" switch in Settings (fps.js).
let fpsSwitch = null;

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
  if (name !== 'cnfset') Keys.stop(); // a waiting key row would take the other page's keys
  if (name === 'watcher' && watchSource === 'pw') loadBoard(false);
  if (name === 'watcher' && watchSource === 'bw') loadBuildWatch(false);
  // The Runtimes page asks Stats for the graphics card too: "Best for your card" follows it.
  if (['stats', 'runtimes'].includes(name) && !pcChecked) runPcCheck();
  if (name === 'stats') startLive(); else stopLive();
  if (name === 'settings') loadBuildTools().catch((e) => showError(String(e)));
  if (name === 'settings' && dataFolder) dataFolder.refresh();
  if (name === 'mods') openMods();
  if (name === 'crash') loadCrash();
  if (name === 'servers') Servers.open();
  if (['runtimes', 'watcher'].includes(name) && !runtimesChecked) {
    runtimesChecked = true;
    act('check_runtimes');
  }
}

// Every runtime PLAY can start: the runtimes of the Runtimes page, CNF (the main runtime) first.
function runtimeOptions() {
  const options = runtimeList.map((r) => ({ id: r.id, name: r.name, ok: !!r.installed, tag: r.installed }));
  // CNF Original, LarpCity, AMD optimized (so the sidebar shows CNF, then LarpCity), then the rest as listed.
  const cnfFirst = (o) => (CNF_IDS.includes(o.id) ? CNF_IDS.indexOf(o.id) : CNF_IDS.length);
  return options.sort((a, b) => cnfFirst(a) - cnfFirst(b));
}

// A group is one sidebar entry; PLAY's Version choice picks inside it (shown from two members on).
// CNF holds CNF Original; LarpCity holds LarpCity, LarpCity Neo and AMD optimized (a fork of
// LarpCity). The saved runtime stays the member's id (launcher.json unchanged), so a saved `larp`
// or `cnf-amd` opens under LarpCity. A group's id is not a runtime id ("cnf" is CNF Original's).
const GROUPS = [
  { id: 'cnf-group', name: 'CNF', members: ['cnf'], missing: 'rt.not.installed' },
  { id: 'larp-group', name: 'LarpCity', members: ['larp', 'larp-neo', 'cnf-amd'], missing: 'rt.not.installed' },
];
// The Runtimes page's card list of each CNF build.
const CARD_LIST = { cnf: 'cnf-cards', larp: 'larp-cards', 'larp-neo': 'larp-cards', 'cnf-amd': 'larp-cards' };
// Per CNF build, as text keys: the Version choice's label, the full name, the hint under it.
const VERSIONS = {
  cnf: ['cnf.v.original', 'cnf.v.original.name', 'cnf.v.original.hint'],
  larp: ['cnf.v.larp', 'cnf.v.larp', 'cnf.v.larp.hint'],
  'larp-neo': ['cnf.v.neo.short', 'cnf.v.neo', 'cnf.v.neo.hint'],
  'cnf-amd': ['cnf.v.amd', 'cnf.v.amd.name', 'cnf.v.amd.hint'],
};
const groupOf = (id) => GROUPS.find((g) => g.members.includes(id));
// The member each group's entry starts last; LarpCity starts with the build for this PC's card.
const groupPick = {};
const pickOf = (g) => groupPick[g.id] || (g.id === 'larp-group' ? recommendedCnf() : g.members[0]);
// The name PLAY shows: "CNF AMD optimized", "ReVIctory".
const displayName = (o) => (VERSIONS[o.id] ? t(VERSIONS[o.id][1]) : o.name);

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
  const found = groupOf(chosen);
  const g = found && found.members.length > 1 ? found : null;
  $('kira-version-field').hidden = !g;
  $('console-field').hidden = (!CNF_IDS.includes(chosen) && chosen !== 'darner' && !addedOf(chosen)) || hasOwnLauncher(chosen); // {console} of a start command
  $('profile-field').hidden = !CNF_IDS.includes(chosen) && chosen !== 'darner' && chosen !== 'revictory';
  $('open-settings').hidden = !hasSettings(chosen);
  showConsole();
  if (!g) return;
  const select = $('kira-version');
  const versions = g.members.map((id) => options.find((o) => o.id === id)).filter(Boolean);
  const name = (o) => (EXPERIMENTAL.includes(o.id) ? `${t(VERSIONS[o.id][0])} · ${t('cnf.experimental')}` : t(VERSIONS[o.id][0]));
  const label = (o) => (o.ok ? name(o) : `${name(o)} (${t(g.missing)})`);
  const same = select.options.length === versions.length && versions.every((o, i) => select.options[i].value === o.id);
  if (!same) select.replaceChildren(...versions.map((o) => new Option(label(o), o.id)));
  versions.forEach((o, i) => { select.options[i].textContent = label(o); });
  select.value = chosen;
  select.disabled = last.running || busy;
  $('kira-version-hint').textContent = t(VERSIONS[chosen][2]);
}

function runtimeItem(option) {
  const item = el('button', 'rt-item');
  item.type = 'button';
  item.dataset.id = option.id;
  const tile = el('span', 'rt-tile', RUNTIME_TILES[option.id] || option.name.slice(0, 2));
  item.append(tile, el('span', 'rt-name', option.name));
  item.title = option.name;
  item.dataset.menu = 'runtime'; // CM: right-click menu (MENUS)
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

// LarpCity's own logo (ui/larpcity-logo.svg, bundled): the icon of LarpCity, LarpCity Neo and the AMD
// optimized fork in the sidebar, on their cards and on PLAY. Darner's and ReVIctory's program icons (from their repositories)
// are bundled too, so they show before an install. Letters take over if a file is missing.
const LARP_LOGO = 'larpcity-logo.svg';
const LARP_LOGO_IDS = ['larp-group', 'larp', 'larp-neo', 'cnf-amd'];
const OWN_ICONS = { darner: 'darner-icon.png', revictory: 'revictory-icon.png' };
const LOGOS = { ...Object.fromEntries(LARP_LOGO_IDS.map((id) => [id, LARP_LOGO])), ...OWN_ICONS };

function logoImg(src, onMissing) {
  const img = el('img');
  img.src = src;
  img.alt = '';
  img.addEventListener('error', () => onMissing(img));
  return img;
}

function showLogoTile(tile, id) {
  if (tile.dataset.icon === LOGOS[id]) return;
  tile.dataset.icon = LOGOS[id];
  tile.classList.add('has-icon', 'game-logo-tile');
  tile.replaceChildren(logoImg(LOGOS[id], () => {
    tile.classList.remove('has-icon', 'game-logo-tile');
    tile.replaceChildren(RUNTIME_TILES[id] || 'LC');
  }));
}

// PLAY's line under the title: the logo before the name of a LarpCity build, set again only when it changes.
function showPlayRuntime(pick) {
  const name = pick ? displayName(pick) : '';
  const withLogo = !!pick && LARP_LOGO_IDS.includes(pick.id);
  const holder = $('play-runtime');
  const key = `${withLogo}:${name}`;
  if (holder.dataset.shown === key) return;
  holder.dataset.shown = key;
  holder.replaceChildren(...(withLogo ? [logoImg(LARP_LOGO, (img) => img.remove()), name] : [name]));
  holder.classList.toggle('has-logo', withLogo);
}

function showRuntimeIcon(tile, o) {
  if (o.id === 'cnf-group' && gameLogo) {
    showGameLogoTile(tile);
    return;
  }
  if (LOGOS[o.id]) {
    showLogoTile(tile, o.id);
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
// OL: an added build whose own launcher decides console, graphics and controls (PLAY hides Console and Preset).
const hasOwnLauncher = (id) => !!addedOf(id)?.own_launcher;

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
    item.title = o.ok ? o.name : `${o.name} (${t(o.missing || 'rt.not.installed')})`;
    showRuntimeIcon(item.querySelector('.rt-tile'), o);
  });
}

function runtimeHint(pick) {
  if (!pick || !pick.ok) return '';
  const a = addedOf(pick.id);
  if (a) return a.zip ? t('play.hint.zip') : t('play.hint.added', { repo: a.repo });
  // CNF Original has no Version field (one build): its NVIDIA note stands under its name.
  if (pick.id === 'cnf' && cardMaker() === 'amd') return `${t(RUNTIME_HINTS.cnf)} ${t('cnf.v.original.nvidia')}`;
  return RUNTIME_HINTS[pick.id] ? t(RUNTIME_HINTS[pick.id]) : '';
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
  showPlayRuntime(pick);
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
  const name = last.run_name;
  if (last.running) return ['run', t('ready.running'), t('ready.running.text', { name, pid: last.pid }), true];
  if (!gameFound) return ['bad', t('ready.nogame'), t('ready.nogame.text'), false];
  if (!pick.ok) {
    return ['warn', t('ready.missing'), t('ready.missing.text', { name: displayName(pick) }), false];
  }
  const added = addedOf(pick.id);
  if (added && !added.start && !added.own_launcher) {
    return ['warn', t('ready.nostart'), t('ready.nostart.text'), false];
  }
  if (last.stopped && last.exit !== null && last.exit !== undefined) {
    return ['ok', t('ready.stopped'), t('ready.stopped.text', { name }), true];
  }
  if (last.exit !== null && last.exit !== undefined && last.exit !== 0) {
    return ['bad', t('ready.error'), t('ready.error.text', { name, code: last.exit }), true];
  }
  return ['ok', t('ready.ok'), '', true];
}

function showReady() {
  const [kind, word, text, canPress] = readiness();
  const line = $('ready');
  line.className = `ready is-${kind}`;
  $('ready-word').textContent = word;
  $('ready-text').textContent = text;
  const play = $('play');
  play.textContent = last.running ? t('play.stop') : t('play.play');
  play.classList.toggle('is-stop', last.running);
  play.disabled = busy || !canPress;
  $('play-plain').disabled = busy || !canPress || last.running;
}

// Runtimes page: one row per other runtime, built once and filled on every poll.
let runtimesChecked = false;
const removeArmed = {};

// Remove asks for a second click within 4 s; the player's data stays (runtimes.rs `remove`).
// The first call arms it and returns false; the second one (the card's button or the sidebar menu) removes.
function removeStep(id) {
  if (!removeArmed[id]) {
    removeArmed[id] = true;
    setTimeout(() => { removeArmed[id] = false; }, 4000);
    return false;
  }
  removeArmed[id] = false;
  act('remove_runtime', { id });
  return true;
}

function removeButton(id) {
  const remove = el('button', 'btn');
  remove.type = 'button';
  remove.addEventListener('click', () => {
    if (!removeStep(id)) remove.textContent = removeLabel(id);
  });
  return remove;
}

// R1: an added build's start command. Kira fills in its guess; Play stays off until it was saved.
// The hint (rt.start.words) names the command's placeholders: t() leaves {game} and the others as they are.

function startField(r) {
  const box = el('div', 'field rt-start');
  const input = el('input', 'set-input');
  input.id = `start-${r.id}`;
  input.type = 'text';
  input.spellcheck = false;
  input.maxLength = 400;
  const label = el('label', 'field-label', t('rt.start.label'));
  label.htmlFor = input.id;
  const save = el('button', 'btn', t('common.save'));
  save.type = 'button';
  // OL: a build with its own launcher is opened by Play without a start command; the tick wins over what Kira found.
  const own = el('div', 'rt-switch-line');
  const sw = el('button', 'switch');
  sw.type = 'button';
  sw.setAttribute('role', 'switch');
  sw.setAttribute('aria-label', t('rt.own.label', { name: r.name }));
  sw.append(el('span', 'switch-knob'));
  sw.addEventListener('click', () => act('set_own_launcher', { id: r.id, on: sw.getAttribute('aria-checked') !== 'true' }));
  const ownText = el('span', 'field-hint');
  own.append(sw, ownText);
  const ui = { box, input, save, sw, ownText, own, label, hint: el('p', 'field-hint'), edited: false };
  input.addEventListener('input', () => { ui.edited = true; });
  save.addEventListener('click', async () => {
    if ((await act('save_start', { id: r.id, line: input.value })) === null) ui.edited = false;
  });
  const line = el('div', 'rt-start-line');
  line.append(input, save);
  ui.command = el('div', 'rt-start-command'); // label, command line and hint: gone while the build has its own launcher
  ui.command.append(label, line, ui.hint);
  box.append(own, ui.command);
  return ui;
}

function showStartField(ui, r) {
  ui.box.hidden = !r.installed;
  ui.sw.setAttribute('aria-checked', String(!!r.own_launcher));
  ui.sw.disabled = busy || last.running;
  ui.ownText.textContent = r.own_launcher
    ? t(r.launcher ? 'rt.own.found' : 'rt.own.ticked', { launcher: r.launcher || '' })
    : t('rt.own.off');
  ui.command.hidden = !!r.own_launcher;
  if (!ui.edited && document.activeElement !== ui.input) ui.input.value = r.start || r.guess || '';
  const saved = r.start && r.start === ui.input.value;
  ui.hint.textContent = `${t(saved ? 'rt.start.saved' : 'rt.start.guess')} ${t('rt.start.words')}`;
  ui.input.disabled = busy || last.running;
  ui.save.disabled = busy || last.running || !ui.input.value.trim();
}

// U1: a runtime's "Build" choice (runtimes with one build per card maker) and "Test releases"
// switch (runtimes with a release page). A change runs that runtime's release check again.
const MAKER_NAMES = { amd: 'AMD', nvidia: 'NVIDIA', intel: 'Intel' }; // i18n: data (brand names)
const BUILD_CHOICES = [['auto', 'rt.build.auto'], ['nvidia', 'NVIDIA'], ['amd', 'AMD']]; // a text key or a maker's name

function releaseChoices(r) {
  const box = el('div', 'rt-choices');
  const build = el('div', 'field');
  const select = el('select', 'select select-small');
  select.id = `build-${r.id}`;
  const label = el('label', 'field-label', t('rt.build'));
  label.htmlFor = select.id;
  for (const [value, text] of BUILD_CHOICES) {
    const option = el('option', '', value === 'auto' ? t(text) : text);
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
  sw.setAttribute('aria-label', t('rt.test.for', { name: r.name }));
  sw.append(el('span', 'switch-knob'));
  sw.addEventListener('click', () => act('set_test_releases', { id: r.id, on: sw.getAttribute('aria-checked') !== 'true' }));
  line.append(sw, el('span', 'field-hint', t('rt.test.hint')));
  test.append(el('span', 'field-label', t('rt.test')), line);
  box.append(build, test);
  return { box, build, select, buildHint, sw };
}

function showReleaseChoices(ui, r) {
  ui.box.hidden = !r.feed;
  ui.build.hidden = !r.builds;
  if (r.builds && document.activeElement !== ui.select) ui.select.value = r.build;
  const auto = MAKER_NAMES[r.auto];
  let buildHint = '';
  if (auto) buildHint = cardName ? t('rt.build.auto.card', { maker: auto, card: cardName }) : t('rt.build.auto.maker', { maker: auto });
  ui.buildHint.textContent = buildHint;
  ui.sw.setAttribute('aria-checked', String(!!r.test_releases));
  const working = ['checking', 'downloading', 'installing'].includes(r.phase);
  ui.select.disabled = working || busy;
  ui.sw.disabled = working || busy;
}

const shortDate = (iso) => (iso ? iso.slice(0, 10) : t('date.unknown'));
const megabytes = (bytes) => (bytes / 1048576).toFixed(1);

const clock = (secs) => new Date(secs * 1000).toLocaleTimeString(I18n.locale(), { hour: '2-digit', minute: '2-digit' });

// G1: GitHub answers 60 requests an hour per PC; a used-up limit keeps the last known release.
function runtimeText(r) {
  // An added build's note after a check or install: Kira saved its guessed start command.
  if (r.added && r.phase === 'checked' && r.note && !r.only_test && !r.limited_until) return `${releaseText(r)} ${r.note}`;
  if (!r.limited_until) return releaseText(r);
  const time = clock(r.limited_until);
  if (r.phase === 'failed') return t('rt.limit.failed', { time });
  return t('rt.limit.kept', { text: releaseText(r), time });
}

function releaseText(r) {
  const rel = r.release;
  switch (r.phase) {
    case 'checking': return t('update.checking');
    case 'failed': return r.note || t('rt.failed');
    case 'downloading': {
      const name = r.note || rel.tag;
      if (!r.total) return t('rt.downloading', { name, done: megabytes(r.done) });
      return t('rt.downloading.of', { name, done: megabytes(r.done), total: megabytes(r.total) });
    }
    case 'installing': return r.note ? `${r.note}...` : t('rt.installing', { tag: rel.tag });
    default: break;
  }
  if (FROM_FILE.includes(r.id)) {
    return r.installed ? t('rt.file.installed', { version: r.installed }) : t('rt.file.missing');
  }
  if (!rel && r.only_test) return r.installed ? `${t('rt.installed', { version: r.installed })} ${r.note}` : r.note;
  if (!rel) return r.installed ? t('rt.installed', { version: r.installed }) : t('rt.missing');
  return newestText(r, rel);
}

function newestText(r, rel) {
  const date = shortDate(rel.published);
  if (!r.installed) return t('rt.newest.missing', { tag: rel.tag, date, size: megabytes(rel.size) });
  if (r.update) return t('rt.newer', { version: r.installed, tag: rel.tag, date });
  return t('rt.newest', { version: r.installed });
}

function showRuntimes(list, running) {
  runtimeList = list;
  const working = list.some((r) => ['checking', 'downloading', 'installing'].includes(r.phase));
  $('runtimes-check').disabled = working;
  $('rt-zip').disabled = working || last.running || busy;
  showRuntimeCards(list);
  showInstallButtons();
}

// Watcher and CNF cards of the runtimes Kira can install carry the same install button:
// Install / Update / Play, kept in step with each poll. Any other card with a GitHub repo gets an
// "Install" that adds the build first (R1, `addButton`); building from source is R2.
const INSTALLABLE = ['darner', 'revictory', 'cnf', 'larp', 'larp-neo', 'cnf-amd'];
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
  if (installText(r) === t('play.play')) {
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
  if (!r) return t('common.install');
  if (FROM_FILE.includes(r.id) && !r.installed && !['installing', 'downloading'].includes(r.phase)) return t('rt.from.file');
  if (r.phase === 'downloading') return r.total ? t('rt.btn.downloading.pct', { pct: Math.round((100 * r.done) / r.total) }) : t('rt.btn.downloading');
  if (r.phase === 'installing') return t('rt.btn.installing');
  if (r.phase === 'checking') return t('common.checking');
  if (r.installed && r.update && r.release) return t('rt.update.to', { tag: r.release.tag });
  if (r.installed) return t('play.play');
  return r.release ? t('rt.install.tag', { tag: r.release.tag }) : t('common.install');
}

// WP: a build PortWatch lists as taken off GitHub (board.nuked): its card says so and Install stays off.
function takenDown(repo) {
  if (!repo || !board || !board.nuked) return null;
  const key = repo.toLowerCase();
  return board.nuked.find((n) => n.repo.toLowerCase() === key) || null;
}

function takenDownNote(n) {
  const known = { dmca: 'add.taken.dmca', tos: 'add.taken.tos' };
  const cause = Object.hasOwn(known, n.cause) ? t(known[n.cause]) : n.cause || t('add.taken.other');
  return t('add.taken.note', { date: n.date ? dayOf(n.date) : '?', cause });
}

function showInstallButton(id, button) {
  const r = runtimeList.find((x) => x.id === id);
  if (!r && button.dataset.repo) {
    const gone = takenDown(button.dataset.repo);
    if (gone) {
      button.textContent = t('add.taken.down');
      button.disabled = true;
      button.title = takenDownNote(gone);
      return;
    }
    const waiting = !!button.dataset.wait;
    if (noDownload.has(button.dataset.repo)) {
      button.textContent = t('add.no.download');
      button.disabled = true;
      button.title = t('add.no.download.title', { repo: button.dataset.repo });
      return;
    }
    button.textContent = waiting ? t('common.checking') : t('common.install');
    button.disabled = waiting || last.running || busy;
    button.title = t('rt.add.title', { repo: button.dataset.repo });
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
  const gone = runtime ? null : takenDown(repo);
  if (gone && gone.url) buttons.push(linkButton(t('add.taken.notice'), gone.url));
  if (!buttons.length) return null;
  const actions = el('div', 'lab-actions');
  if (gone) actions.append(el('span', 'taken-note', takenDownNote(gone)));
  actions.append(...buttons);
  return actions;
}

// R1: the one prompt before a build is added: its release, the file Kira takes (or a choice when
// it cannot tell), and that Kira has not checked it. Updates later ask nothing.
let addPending = null;
// Repos GitHub showed no Windows download for (WX): their card says so and Install stays off.
const noDownload = new Set();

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
  if (preview && preview.no_download) noDownload.add(button.dataset.repo);
  showInstallButtons();
  if (preview && !preview.no_download) openAddBox(preview, button.dataset.name);
}

// GL2: a typed link without a release asks once before Kira builds the source.
function openBuildBox(p, name) {
  const source = p.source;
  addPending = { repo: p.repo, name, commit: source.commit };
  $('add-title').textContent = t('build.title', { name });
  $('add-text').textContent = t('build.text', { repo: p.repo, commit: source.commit.slice(0, 7), date: shortDate(source.date), space: source.need_gb });
  $('add-field').hidden = true;
  $('add-warn').textContent = source.fault || '';
  $('add-warn').hidden = !source.fault;
  $('add-ok').textContent = t('build.ok');
  $('add-ok').disabled = false;
  $('add-box').hidden = false;
  $('add-cancel').focus();
}

function openAddBox(p, name) {
  if (p.source) {
    openBuildBox(p, name);
    return;
  }
  addPending = { repo: p.repo, name };
  $('add-field').hidden = false;
  $('add-warn').textContent = t('add.warn');
  $('add-warn').hidden = false;
  $('add-ok').textContent = t('common.install');
  $('add-title').textContent = t('add.title.name', { name: name || p.repo });
  $('add-text').textContent = t(p.test ? 'add.text.test' : 'add.text', { repo: p.repo, tag: p.tag, date: shortDate(p.published) });
  const select = $('add-file');
  const options = p.files.map((f) => new Option(`${f.name} (${megabytes(f.size)} MB)`, f.name));
  if (!p.picked) {
    const none = new Option(t('add.choose'), '');
    none.disabled = true;
    options.unshift(none);
  }
  select.replaceChildren(...options);
  select.value = p.picked || '';
  let hint = t('add.hint.only');
  if (p.files.length > 1) hint = p.picked ? t('add.hint.picked') : t('add.hint.choose');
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
  if (pending && pending.commit) act('build_fork', { repo: pending.repo, name: pending.name, commit: pending.commit });
  else if (pending && asset) act('add_build', { repo: pending.repo, name: pending.name, asset });
});

// GL1: a GitHub link typed on the Runtimes page leads into the same prompt as a Watcher card.
function openLinkBox() {
  $('link-url').value = '';
  $('link-error').textContent = '';
  $('link-error').classList.remove('is-bad');
  $('link-ok').disabled = false;
  $('link-box').hidden = false;
  $('link-url').focus();
}

function closeLinkBox() {
  $('link-box').hidden = true;
}

async function readLink(event) {
  event.preventDefault();
  if ($('link-ok').disabled) return;
  $('link-ok').disabled = true;
  $('link-error').textContent = t('link.reading');
  $('link-error').classList.remove('is-bad');
  let preview = null;
  let said = '';
  try {
    preview = await invoke('add_link_preview', { link: $('link-url').value });
  } catch (e) {
    said = String(e);
  }
  if ($('link-box').hidden) return; // closed while GitHub was asked
  if (preview && preview.no_download && !preview.source) said = t('link.no.download', { repo: preview.repo });
  $('link-ok').disabled = false;
  $('link-error').textContent = said;
  $('link-error').classList.toggle('is-bad', Boolean(said));
  if (said || !preview) return;
  closeLinkBox();
  openAddBox(preview, preview.repo.split('/')[1]);
}

$('link-form').addEventListener('submit', readLink);
$('link-cancel').addEventListener('click', closeLinkBox);
$('link-close').addEventListener('click', closeLinkBox);
$('link-box').addEventListener('keydown', (e) => { if (e.key === 'Escape') closeLinkBox(); });

// The share of a download done, in percent (installing shows a full bar).
function progressShare(r) {
  if (r.phase !== 'downloading') return 100;
  return r.total ? Math.min(100, (100 * r.done) / r.total) : 0;
}

// CNF page: one card per build, the one for this PC's graphics card first (Windows' adapter list).
let gpuMaker = null;
let consoleChoice = 'series-x';
let hideWhilePlaying = false; // Settings > Launcher, Z1
let whatsNewAfterUpdate = true; // Settings > Updates, WN
let consoleWindow = false; // Settings > Launcher, Z1b: the small console window while playing
const runtimeCards = {};
// Per CNF card: its title (a text key), the line under it (a text key, or the repository as it is), its text.
const CNF_TEXT = {
  cnf: {
    title: 'cnf.v.original.name',
    repo: 'cnf.card.cnf.repo',
    desc: (maker) => (maker === 'amd' ? `${t('cnf.card.cnf.amd')} ` : '') + t('cnf.card.cnf.desc'),
  },
  larp: {
    title: 'cnf.v.larp',
    repo: 'github.com/larpcity/larp',
    desc: (gpu, r) => {
      const picked = (r && r.picked) || (gpu && gpu !== 'amd' ? 'nvidia' : 'amd');
      const build = picked === 'nvidia' ? t('cnf.card.larp.nvidia') : t('cnf.card.larp.amd');
      return t('cnf.card.larp.desc', { build });
    },
  },
  'larp-neo': {
    title: 'cnf.v.neo',
    repo: 'git.larpcity.xyz/larpcity/larpcity-neo',
    desc: (gpu, r) => {
      const picked = (r && r.picked) || (gpu && gpu !== 'amd' ? 'nvidia' : 'amd');
      const build = picked === 'nvidia' ? t('cnf.card.neo.nvidia') : t('cnf.card.neo.amd');
      return t('cnf.card.neo.desc', { build });
    },
  },
  'cnf-amd': {
    title: 'cnf.v.amd',
    repo: 'github.com/iceboerg00/larp-amd',
    desc: () => t('cnf.card.amd.desc'),
  },
};
// The card makers each CNF build runs on: CNF Original crashes on Radeon cards (tested
// 2026-12-07), LarpCity has an AMD and an NVIDIA build, AMD optimized is for Radeon cards.
const CNF_MAKERS = { cnf: ['nvidia'], larp: ['nvidia', 'amd'], 'larp-neo': ['nvidia', 'amd'], 'cnf-amd': ['amd'] };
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

// RC: one card for every runtime (CNF's four, Darner, ReVIctory and the added builds). CNF's carry their own
// texts (CNF_TEXT); the others show their name and where they come from.
const tileText = (r) => RUNTIME_TILES[r.id] || r.name.slice(0, 2);
const sourceOf = (r) => {
  if (r.zip) return t('rt.zip.source');
  return r.repo ? `github.com/${r.repo}` : r.page.replace(/^https?:\/\//, '').replace(/\/$/, '');
};
const pageGroupOf = (r) => (r.added ? 'added' : ({ cnf: 'cnf', larp: 'larp', 'larp-neo': 'larp', 'cnf-amd': 'larp' })[r.id] || r.id); // Darner, ReVIctory: their own

function runtimeCard(r) {
  const text = CNF_TEXT[r.id];
  const card = el('article', 'cnf-card');
  card.dataset.menu = 'card'; // CM3
  card.dataset.id = r.id;
  const head = el('div', 'lab-head');
  const tile = el('span', 'lab-tile', tileText(r));
  const who = el('div', 'lab-who');
  const name = text ? t(text.title) : r.name;
  const source = text ? (text.repo.includes('/') ? text.repo : t(text.repo)) : sourceOf(r);
  who.append(el('span', 'lab-name', name), el('span', 'lab-repo', source));
  who.title = source; // "Compact rows" shows the name only
  const tags = el('div', 'lab-tags cnf-tags');
  head.append(tile, who, tags);
  const desc = el('p', 'cnf-desc');
  desc.hidden = !text;
  const state = el('p', 'row-desc');
  const taken = el('p', 'row-desc is-bad'); // WP: the build was taken off GitHub; it stays installed
  taken.hidden = true;
  const bar = el('div', 'progress');
  const fill = el('span', 'progress-fill');
  bar.append(fill);
  const actions = cardActions(r.id, r.links) || el('div', 'lab-actions');
  const settings = el('button', 'btn', t('common.settings'));
  settings.type = 'button';
  settings.addEventListener('click', () => openSettings(r.id));
  const remove = removeButton(r.id);
  // A build from a file updates from a file too: the install button says Play once it is installed.
  // RU1: a runtime from a zip updates from a zip too (the manifest's id must be this card's).
  const again = el('button', 'btn', t(r.zip ? 'rt.zip.update' : 'rt.from.file'));
  again.type = 'button';
  again.hidden = true;
  again.addEventListener('click', () => act(r.zip ? 'install_zip_runtime' : 'install_runtime_file', { id: r.id }));
  actions.append(settings, again, remove);
  const choices = releaseChoices(r);
  const modLoader = VISE_IDS.includes(r.id) ? viseBox(r.id) : null;
  const start = r.added ? startField(r) : null; // R1: an added build's start command (or its own launcher)
  const path = text ? null : el('span', 'row-path');
  card.append(head, desc, choices.box, ...(start ? [start.box] : []), taken, state, ...(path ? [path] : []), bar, actions, ...(modLoader ? [modLoader.box] : []));
  const group = pageGroupOf(r);
  $(CARD_LIST[r.id] || `${group}-cards`).append(card);
  return { card, group, find: `${name} ${source}`.toLowerCase(), tile, tags, desc, choices, start, path, state, taken, bar, fill, remove, settings, again, vise: modLoader };
}

// The tile shows the build's own program icon once the sidebar has loaded it.
function showCnfTile(tile, r) {
  if (LOGOS[r.id]) {
    showLogoTile(tile, r.id);
    return;
  }
  const url = r.installed ? iconFor[`${r.id}:${r.installed}`] : null;
  if (!url) {
    if (tile.querySelector('img')) tile.replaceChildren(tileText(r));
    return;
  }
  const img = tile.querySelector('img') || el('img');
  if (img.src !== url) img.src = url;
  img.alt = '';
  if (!img.isConnected) tile.replaceChildren(img);
}

function showRuntimeCards(list) {
  for (const r of list) {
    const id = r.id;
    const ui = runtimeCards[id] || (runtimeCards[id] = runtimeCard(r));
    const working = r.phase === 'downloading' || r.phase === 'installing';
    const text = CNF_TEXT[id];
    const best = !!text && id === recommendedCnf();
    if (text) {
      ui.card.style.order = best ? '0' : '1';
      ui.desc.textContent = text.desc(cardMaker(), r);
    }
    ui.card.classList.toggle('is-kira', best);
    showReleaseChoices(ui.choices, r);
    if (ui.start) showStartField(ui.start, r);
    ui.state.textContent = runtimeText(r);
    ui.state.classList.toggle('is-bad', r.phase === 'failed');
    const gone = r.added && !r.zip ? takenDown(r.repo) : null;
    const warning = gone ? takenDownNote(gone) : r.fault || ''; // GL2: a fault the player is told about
    ui.taken.hidden = !warning;
    ui.taken.textContent = warning;
    if (ui.path) ui.path.textContent = r.installed ? r.folder : r.page;
    ui.bar.hidden = !working;
    ui.fill.style.width = `${progressShare(r)}%`;
    const tags = [];
    if (best) {
      const tag = el('span', 'tag tag-kira', t('cnf.best'));
      tag.title = cardName ? t('cnf.best.card', { card: cardName }) : t('cnf.best.gpu');
      tags.push(tag);
    }
    if (EXPERIMENTAL.includes(id)) {
      const tag = el('span', 'tag tag-warn', t('cnf.experimental'));
      tag.title = t('cnf.experimental.title');
      tags.push(tag);
    }
    const makers = CNF_MAKERS[id] || [];
    if (makers.includes('nvidia')) tags.push(el('span', 'tag tag-nvidia', 'NVIDIA'));
    if (makers.includes('amd')) tags.push(el('span', 'tag tag-amd', 'AMD'));
    if (hasLauncher(r)) tags.push(el('span', 'tag', t('rt.tag.own')));
    if (chosen === id) tags.push(el('span', 'tag', t('cnf.chosen')));
    ui.tags.replaceChildren(...tags);
    ui.remove.hidden = !r.installed || working;
    ui.settings.hidden = !hasSettings(id) || !r.installed || working;
    ui.again.hidden = !(FROM_FILE.includes(id) || r.zip) || !r.installed || working;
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
  for (const id of Object.keys(runtimeCards)) {
    if (list.some((r) => r.id === id)) continue;
    runtimeCards[id].card.remove(); // an added build that was removed
    delete runtimeCards[id];
  }
  showRuntimeView();
}

// RC: the Runtimes page's Search, Filter and Style. Filter and Style are kept between starts, the search is not
// (a kept search would hide cards the next time without saying why).
const RT_FILTERS = ['all', 'installed', 'missing', 'amd', 'nvidia', 'own', 'added'];
const RT_GROUPS = ['cnf', 'larp', 'darner', 'revictory', 'added'];
const OWN_LAUNCHER_IDS = ['revictory']; // opens its own launcher on Play; an added build says so itself (OL)
const rtStored = localStorage.getItem('kira.rt-filter');
const rtView = { query: '', filter: RT_FILTERS.includes(rtStored) ? rtStored : 'all', compact: localStorage.getItem('kira.rt-style') === 'compact' };

const hasLauncher = (r) => (r.added ? !!r.own_launcher : OWN_LAUNCHER_IDS.includes(r.id));

function runtimeMatches(r, ui) {
  const query = rtView.query.trim().toLowerCase();
  if (query && !ui.find.includes(query)) return false;
  switch (rtView.filter) {
    case 'installed': return !!r.installed;
    case 'missing': return !r.installed;
    case 'amd':
    case 'nvidia': return (CNF_MAKERS[r.id] || []).includes(rtView.filter);
    case 'own': return hasLauncher(r);
    case 'added': return !!r.added;
    default: return true;
  }
}

function showRuntimeView() {
  const shown = new Set();
  const present = new Set();
  for (const r of runtimeList) {
    const ui = runtimeCards[r.id];
    if (!ui) continue;
    present.add(ui.group);
    const match = runtimeMatches(r, ui);
    ui.card.hidden = !match;
    if (match) shown.add(ui.group);
  }
  const narrowed = rtView.filter !== 'all' || rtView.query.trim() !== '';
  for (const group of RT_GROUPS) $(`rt-group-${group}`).hidden = !present.has(group) || (narrowed && !shown.has(group));
  $('rt-none').hidden = !narrowed || shown.size > 0 || present.size === 0;
  $('page-runtimes').classList.toggle('rt-compact', rtView.compact);
  $('rt-filter').value = rtView.filter;
  for (const chip of document.querySelectorAll('#rt-style [data-style]')) {
    chip.classList.toggle('is-on', (chip.dataset.style === 'compact') === rtView.compact);
  }
}

$('rt-search').addEventListener('input', () => {
  rtView.query = $('rt-search').value;
  showRuntimeView();
});
$('rt-filter').addEventListener('change', () => {
  rtView.filter = $('rt-filter').value;
  localStorage.setItem('kira.rt-filter', rtView.filter);
  showRuntimeView();
});
for (const chip of document.querySelectorAll('#rt-style [data-style]')) {
  chip.addEventListener('click', () => {
    rtView.compact = chip.dataset.style === 'compact';
    localStorage.setItem('kira.rt-style', rtView.compact ? 'compact' : 'large');
    showRuntimeView();
  });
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
  box.replaceChildren(checkRow('busy', t('common.checking'), t('pc.asking')));
  $('pc-details').replaceChildren(el('p', 'detail-note', t('pc.reading')));
  try {
    const report = await invoke('pc_check');
    pcReport = report;
    box.replaceChildren(...report.checks.map((c) => checkRow(c.verdict, c.title, c.detail)));
    drawDetails(report.details);
    const card = report.details.find((d) => d.id === 'gpu.name');
    cardName = card ? card.detail : '';
    showRuntimeList();
    showRuntimeCards(runtimeList);
  } catch (e) {
    pcReport = null;
    box.replaceChildren(checkRow('bad', t('pc.failed'), String(e)));
    $('pc-details').replaceChildren(el('p', 'detail-note', t('pc.failed.details')));
  }
  $('pc-copy').disabled = !pcReport || !pcReport.details.length;
  $('pc-check-again').disabled = false;
}

// TOOLS > PC details: the check's dotted rows (`cpu.name`), grouped by the part before
// the dot. `live.*` readings are asked again every 3 seconds while TOOLS is open and the window
// is visible; nothing else is read twice.
// [the part before the dot, the group's text key]
const DETAIL_GROUPS = [
  ['cpu', 'pc.group.cpu'],
  ['gpu', 'pc.group.gpu'],
  ['live', 'pc.group.live'],
  ['ram', 'pc.group.memory'],
  ['page', 'pc.group.memory'],
  ['board', 'pc.group.board'],
  ['win', 'pc.group.win'],
  ['display', 'pc.group.display'],
  ['drive', 'pc.group.drive'],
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
    box.replaceChildren(el('p', 'detail-note', t('pc.none')));
    return;
  }
  box.replaceChildren(...groupedDetails(details).map(([name, rows]) => {
    const group = el('div', 'detail-group');
    const head = el('h3', 'detail-head', t(name));
    if (name === 'pc.group.live') head.append(el('span', 'live-tag', t('pc.live')));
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
  const lines = [t('pc.copy.head', { date: new Date().toISOString().slice(0, 10) })];
  for (const [name, rows] of groupedDetails(report.details)) {
    lines.push('', t(name));
    for (const d of rows) lines.push(`  ${d.title}: ${d.detail}`);
  }
  lines.push('', t('stats.check'));
  for (const c of report.checks) lines.push(`  [${c.verdict}] ${c.title}${c.detail ? ` - ${c.detail}` : ''}`);
  return lines.join('\n');
}

// Copied through a hidden text box and the copy command (checked in the launcher's WebView2,
// 2026-12-06: the whole text arrived in the Windows clipboard).
function copyText(text) {
  const box = el('textarea', 'copy-box');
  box.value = text;
  document.body.append(box);
  box.select();
  const copied = document.execCommand('copy');
  box.remove();
  return copied;
}

function copyPcText() {
  if (!pcReport) return;
  const button = $('pc-copy');
  const copied = copyText(pcText(pcReport));
  button.textContent = copied ? t('co.copied') : t('co.copy.failed');
  setTimeout(() => { button.textContent = t('stats.copy'); }, 2000);
}

// "Save as DxDiag.txt": Kira writes the short file for PortWatch Lab > My PC itself (src/pc/dxdiag.rs)
// after a Save dialog; the line under the heading says where it went, or why it did not.
async function saveDxdiag() {
  const button = $('pc-dxdiag');
  const note = $('pc-dxdiag-note');
  button.disabled = true;
  note.hidden = true;
  try {
    const path = await invoke('save_dxdiag');
    if (path) {
      note.textContent = t('stats.dxdiag.saved', { path });
      note.hidden = false;
    }
  } catch (e) {
    note.textContent = t('stats.dxdiag.failed', { error: String(e) });
    note.hidden = false;
  }
  button.disabled = false;
}

// PORTWATCH: PortWatch VI's board (portwatch.rs). Asked at the start (for the PLAY page's news
// cards) and again when the page opens 15 minutes later; Rust fetches anew only when its kept copy
// is 3 hours old. Everything from the board is set as plain text (textContent), never as HTML.
const BOARD_AGAIN_MS = 15 * 60 * 1000;
const PW_TABS = ['race', 'news', 'headlines', 'takedowns', 'projects', 'method'];
let board = null;
let boardAskedAt = 0;

function stamp(value) {
  const d = new Date(value);
  if (Number.isNaN(d.getTime())) return '';
  return d.toLocaleString(I18n.locale(), { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
}

function dayOf(value) {
  const d = new Date(value);
  return Number.isNaN(d.getTime()) ? value || '' : d.toLocaleDateString(I18n.locale(), { day: 'numeric', month: 'short', year: 'numeric' });
}

const percent = (v) => `${Number(v).toFixed(1)}%`;
const share = (v) => `${Math.round(v * 100)}%`;

async function loadBoard(again, refresh) {
  if (!again && board && Date.now() - boardAskedAt < BOARD_AGAIN_MS) return;
  boardAskedAt = Date.now();
  try {
    board = await invoke('portwatch', { refresh: !!refresh });
    showBoard();
    if (buildWatch) showBuildWatchList(); // its cards take PortWatch's links of the same runtime
    showInstallButtons(); // WP: the taken-down marks may have arrived after the cards
    showRuntimeCards(runtimeList);
  } catch (e) {
    if (!board) $('pw-lead').textContent = t('pw.failed', { error: String(e) });
  }
  loadUpdates();
}

// PLAY's update feed (feed.rs): PortWatch's news and Kira's releases, newest first. Asked after
// each board load, so a news card can open its article from `board`.
let updates = [];

async function loadUpdates() {
  try {
    updates = await invoke('update_feed');
  } catch (e) {
    console.warn('update_feed', e); // the strip keeps its last cards
  }
  showUpdates();
}

function updateCard(item) {
  if (item.kind === 'news') return newsCard({ id: item.id, date: item.date, category: item.tag, title: item.title }, false);
  const card = el('button', 'news-card is-kira');
  card.type = 'button';
  card.append(el('span', 'news-band', item.tag));
  const text = el('span', 'news-text');
  text.append(el('span', 'news-date', dayOf(item.date)), el('span', 'news-title', item.title));
  if (item.line) text.append(el('span', 'news-line', item.line));
  card.append(text);
  card.addEventListener('click', () => invoke('open_changelog').catch((e) => showError(String(e))));
  return card;
}

function showUpdates() {
  $('news-row').replaceChildren(...updates.map(updateCard));
  $('news-strip').hidden = !updates.length;
}

function openLink(url) {
  invoke('open_link', { url }).catch((e) => showError(String(e)));
}

// A build's code link: "GitHub", or "Code (host)" for one that moved off GitHub (LarpCity, portwatch.rs MOVED).
function codeLabel(url) {
  const host = new URL(url).host;
  return host === 'github.com' ? 'GitHub' : t('link.code', { host });
}

function linkButton(label, url) {
  const button = el('button', 'btn', label);
  button.type = 'button';
  button.title = url;
  button.dataset.url = url; // CM3: the card menu copies it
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
    parts.push(t('pw.story', { v: share(story) }), t('pw.picture', { v: share(picture) }), t('pw.stability', { v: share(stable) }));
  }
  if (p.stars) parts.push(t('pw.stars', { count: p.stars, n: p.stars.toLocaleString(I18n.locale()) }));
  return parts.join(' · ');
}

function portTags(p) {
  const tags = [];
  if (p.kira) tags.push(el('span', 'tag tag-kira', p.kira));
  for (const gpu of p.gpu) tags.push(el('span', 'tag', gpu));
  if (p.approach) tags.push(el('span', 'tag', p.approach));
  if (p.private) tags.push(el('span', 'tag', t('pw.private')));
  if (p.watchlist) tags.push(el('span', 'tag', t('pw.tag.watch')));
  if (p.gone) tags.push(el('span', 'tag tag-gone', t('pw.filter.gone')));
  return tags;
}

function portMore(p) {
  if (!p.highlights.length && !p.blockers.length) return null;
  const more = el('details');
  more.append(el('summary', '', t('pw.more')));
  for (const [title, list] of [[t('pw.highlights'), p.highlights], [t('pw.blockers'), p.blockers]]) {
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
  mark.title = t('scale.s5');
  meter.append(fill, mark);
  main.append(top, meter, el('p', 'port-sub', portLine(p)));
  if (p.byline) main.append(el('p', 'port-byline', p.byline));
  if (p.summary) main.append(el('p', 'port-summary', p.summary));
  if (p.gone) main.append(el('p', 'port-gone', p.gone));
  const more = portMore(p);
  if (more) main.append(more);
  const actions = el('div', 'port-actions');
  if (p.url) actions.append(linkButton(codeLabel(p.url), p.url));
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
  $('pw-watch-text').textContent = t('pw.watchlist.count', { count: watch });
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
  card.append(el('span', 'news-band', n.category || t('pw.tab.news')));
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
  const sources = n.sources.map((s) => linkRow(s.title, s.outlet, t('settings.open'), s.url));
  $('pw-article-sources').replaceChildren(...sources);
  $('page-watcher').scrollTop = 0;
}

function closeArticle() {
  $('pw-article').hidden = true;
  $('pw-news-list').hidden = false;
}

// Race: PortWatch Lab (lab.rs). A build is ranked in a mode once 25 players tested it there (the Lab's rule).
const LAB_MIN_TESTERS = 25;
// The text keys of the ladder's five steps; lab.rs gives each mode the step it reached (`step`, 1 to 5).
const LADDER_KEYS = ['ladder.exe', 'scale.s2', 'scale.s3', 'scale.s4', 'scale.s5'];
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

// Darner and ReVIctory show their bundled icon, Kira's other runtimes their program icon (when installed
// and loaded); others two letters.
function labTile(b) {
  const tile = el('span', 'lab-tile');
  const installed = b.runtime && runtimeList.find((r) => r.id === b.runtime && r.installed);
  const url = OWN_ICONS[b.runtime] || (installed ? iconFor[`${installed.id}:${installed.installed}`] : null);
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
  who.append(el('span', 'lab-name', b.name), el('span', 'lab-repo', b.repo || (b.url && b.url.replace(/^https:\/\//, '')) || t('pw.nocode')));
  const score = el('div', 'lab-score');
  score.append(el('b', '', percent(m.score)), el('span', '', m.reached));
  head.append(labTile(b), who, score);
  return head;
}

function labTags(b, m, rt) {
  const tags = el('div', 'lab-tags');
  if (b.kira) tags.append(el('span', 'tag tag-kira', b.kira));
  tags.append(el('span', 'tag', rt === 'on' ? t('filter.rt.on') : t('filter.rt.off')));
  for (const s of m.systems) tags.append(el('span', 'tag', s));
  for (const maker of m.makers) tags.append(el('span', 'tag', maker.name));
  return tags;
}

function labFacts(m) {
  const evidence = m.with_evidence != null ? t('lab.evidence', { count: m.with_evidence }) : '';
  const works = m.works != null ? t('lab.works', { share: share(m.works) }) : '';
  const crashes = m.crashes != null ? t('lab.crashes', { n: m.crashes.toFixed(2) }) : '';
  const facts = el('p', 'lab-facts', t('lab.testers', { count: m.testers, evidence }));
  facts.append(el('b', '', m.reached), `${works}${crashes}`);
  return facts;
}

function labLadder(m) {
  const bar = el('div', 'ladder');
  const fill = el('span', 'ladder-fill');
  fill.style.width = `${Math.min(100, Math.max(0, m.score))}%`;
  bar.append(fill);
  for (let i = 1; i <= LADDER_KEYS.length; i++) {
    const tick = el('span', 'ladder-tick');
    tick.style.left = `${i * LADDER_STEP}%`;
    bar.append(tick);
  }
  const reached = m.playable ? LADDER_KEYS.length : Math.min(m.step, LADDER_KEYS.length);
  const steps = el('div', 'steps');
  LADDER_KEYS.forEach((key, i) => steps.append(el('span', i < reached ? 'is-done' : '', t(key))));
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
  const gb = (v, more) => {
    if (v == null) return null;
    return more ? t('lab.gb.over', { v }) : `${v} GB`;
  };
  const memory = [gb(m.vram, m.vram_more) && t('lab.video', { v: gb(m.vram, m.vram_more) }), gb(m.ram, m.ram_more) && `${gb(m.ram, m.ram_more)} RAM`];
  const meters = el('div', 'meters');
  meters.append(
    meterBox(t('filter.sort.fps'), fps, m.fps != null ? m.fps / 30 : null),
    meterBox(t('lab.picture'), m.picture != null ? share(m.picture) : '-', m.picture),
    meterBox(t('lab.memory'), memory.filter(Boolean).join(' · ') || '-', m.memory),
  );
  return meters;
}

function labCard(row, rank) {
  const { b, m, rt } = row;
  const card = el('div', b.kira ? 'lab-card is-kira' : 'lab-card');
  card.dataset.menu = 'card'; // CM3
  const body = el('div', 'lab-body');
  body.append(labHead(b, m), labTags(b, m, rt), labFacts(m), ...labLadder(m), labMeters(m));
  const actions = cardActions(b.runtime, labLinks(b), b.repo, b.name);
  if (actions) body.append(actions);
  card.append(el('div', rank ? 'lab-rank' : 'lab-rank is-low', rank ? String(rank) : '-'), body);
  return card;
}

function showLab() {
  if (!board.lab) {
    $('lab-builds').replaceChildren(el('p', 'lab-empty', t('lab.failed', { note: board.lab_note || t('lab.not.fetched') })));
    $('lab-waiting').hidden = true;
    return;
  }
  const rows = labRows(labFilter, $('lab-sort').value).filter((r) => watchHit(r.b));
  const top = rows.filter(ranked);
  const waiting = rows.filter((r) => !ranked(r));
  const cards = top.map((r, i) => labCard(r, i + 1));
  $('lab-builds').replaceChildren(...(cards.length ? cards : [el('p', 'lab-empty', t('lab.none'))]));
  $('lab-waiting').hidden = !waiting.length;
  $('lab-waiting-title').textContent = t('pw.waiting.count', { count: waiting.length, min: LAB_MIN_TESTERS });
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
  const fetched = board.fetched ? t('pw.fetched', { time: stamp(board.fetched * 1000) }) : '';
  const failed = board.note ? t('pw.fetch.failed', { note: board.note }) : '';
  const lab = board.lab ? t('pw.lab.scores', { time: stamp(board.lab.updated) }) : '';
  const labFailed = board.lab_note ? ` · Lab: ${board.lab_note}` : '';
  $('pw-lead').textContent = t('pw.lead');
  $('pw-when').textContent = t('pw.when', { time: stamp(board.updated), rest: `${lab}${fetched}${failed}${labFailed}` });
  $('pw-when').classList.toggle('is-bad', !!(board.note || board.lab_note));
  $('pw-stats').hidden = false;
  const top = labRows({ mode: 'best', maker: '', system: '' }, 'score').filter(ranked);
  const three = top.slice(0, 3);
  $('pw-leader').textContent = top.length ? percent(top[0].m.score) : '-';
  $('pw-leader-name').textContent = top.length ? top[0].b.name : t('pw.noranked');
  $('pw-top3').textContent = three.length ? percent(three.reduce((s, r) => s + r.m.score, 0) / three.length) : '-';
  $('pw-testers').textContent = board.lab ? board.lab.testers.toLocaleString(I18n.locale()) : '-';
  $('pw-count').textContent = board.lab ? t('pw.count', { reports: board.lab.reports.toLocaleString(I18n.locale()), ranked: top.length }) : '-';
}

function showBoard() {
  showBoardHead();
  showLab();
  showRace();
  $('pw-news-list').replaceChildren(...board.news.map((n) => newsCard(n, true)));
  const press = board.headlines.map((h) => linkRow(h.title, [h.outlet, stamp(h.date)].filter(Boolean).join(' · '), t('settings.open'), h.url));
  $('pw-press').replaceChildren(...press);
  const notices = board.takedowns.map((d) => {
    const title = t('pw.repos', { count: d.repos }) + (d.gta6 ? ` · ${t('pw.about.gta')}` : '');
    const named = d.ports.length ? t('pw.on.board', { names: d.ports.join(', ') }) : '';
    return linkRow(title, [dayOf(d.date), named].filter(Boolean).join(' · '), t('pw.notice'), d.url);
  });
  $('pw-dmca').replaceChildren(...notices);
}

// WATCHER > BuildWatch (buildwatch.rs): buildwatch.online's list, BuildWatch's own estimates.
// Asked when its tab opens and again 15 minutes later; Rust fetches anew only when its kept copy
// is an hour old. Plain text only, as with PortWatch.
// BuildWatch's own labels of the rig facts, as its data gives them (i18n: data).
const RIG_LINE = ['Graphics card', 'CPU', 'CPU and RAM', 'Resolution', 'Upscaling', 'Ray tracing']; // i18n: data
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

// Own links first, then the twin's links that are not there yet; never two buttons with the same label.
function withTwin(own, twin) {
  if (!twin) return own.links;
  const there = (x) => own.links.some((l) => l.url === x.url || l.label === x.label);
  return [...own.links, ...twin.links.filter((x) => !there(x))];
}

const labEntry = (b) => ({ name: b.name, links: [b.url && { label: codeLabel(b.url), url: b.url }, b.site].filter(Boolean) });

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

// The Refresh button of each Watcher source: fetches now (Rust allows one per 30 s and shows the
// kept copy otherwise), so the button rests for the same time.
const REFRESH_REST_MS = 30 * 1000;

async function refreshWatcher(source) {
  const button = $(`${source}-refresh`);
  const label = $(`${source}-refresh-text`);
  button.disabled = true;
  label.textContent = t('watch.refreshing');
  try {
    if (source === 'bw') await loadBuildWatch(true, true);
    else await loadBoard(true, true);
  } finally {
    label.textContent = t('watch.refresh');
    setTimeout(() => { button.disabled = false; }, REFRESH_REST_MS);
  }
}

function wireWatchActions() {
  for (const source of ['pw', 'bw']) {
    $(`${source}-refresh`).addEventListener('click', () => refreshWatcher(source));
    $(`${source}-site`).addEventListener('click', () => openLink(SITE_LINKS[source]));
  }
}

const SITE_LINKS = { pw: 'https://portwatch-vi.xyz', bw: 'https://buildwatch.online' };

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

async function loadBuildWatch(again, refresh) {
  if (!again && buildWatch && Date.now() - buildWatchAskedAt < BOARD_AGAIN_MS) return;
  buildWatchAskedAt = Date.now();
  try {
    buildWatch = await invoke('buildwatch', { refresh: !!refresh });
    showBuildWatch();
    if (board) showLab(); // its cards take BuildWatch's links of the same runtime
  } catch (e) {
    if (!buildWatch) $('bw-lead').textContent = t('bw.failed', { error: String(e) });
  }
}

function bwHead(b) {
  const head = el('div', 'lab-head');
  const who = el('div', 'lab-who');
  who.append(el('span', 'lab-name', b.name), el('span', 'lab-repo', b.author ? t('bw.by', { author: b.author }) : ''));
  const score = el('div', 'lab-score');
  const verdict = b.bench && b.bench.verdict ? b.bench.verdict : t('bw.score');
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
  tags.append(el('span', 'tag', b.verified ? t('bw.verified') : t('bw.unverified')));
  return tags;
}

function bwRig(bench) {
  const shown = RIG_LINE.map((label) => bench.rig.find((f) => f.label === label)).filter(Boolean);
  const line = el('p', 'lab-facts', t('bw.rated'));
  line.append(el('b', '', shown.map((f) => f.value).join(' · ')));
  return line;
}

function bwMeters(b) {
  const fps = parseFloat(b.fps);
  const meters = el('div', 'meters meters-4');
  meters.append(
    meterBox(t('filter.sort.fps'), b.fps != null ? `${b.fps} fps` : '-', Number.isFinite(fps) ? fps / 30 : null),
    meterBox(t('scale.stable'), b.stability || '-', fraction(b.stability)),
    meterBox(t('bw.graphics'), b.graphics || '-', fraction(b.graphics)),
    meterBox(t('bw.story'), b.story || '-', fraction(b.story)),
  );
  return meters;
}

function factGrid(facts) {
  const grid = el('div', 'fact-grid');
  for (const f of facts) grid.append(el('span', 'fact-label', f.label), el('span', 'fact-value', f.value));
  return grid;
}

function bwBench(bench) {
  const parts = [el('h4', '', bench.title || t('bw.bench'))];
  const fps = bench.fps.map((x) => ({ label: x.label, value: `${x.value} fps` }));
  if (bench.target_fps) fps.push({ label: t('bw.target'), value: `${bench.target_fps} fps` });
  parts.push(factGrid([...fps, ...bench.frames, ...bench.memory, ...bench.rig]));
  if (bench.footer) parts.push(el('p', 'bw-details', bench.footer));
  if (bench.note) parts.push(el('p', 'bw-details', bench.note));
  return parts;
}

function bwMore(b) {
  const more = el('details', 'bw-more');
  more.append(el('summary', '', b.bench ? t('bw.more.bench') : t('bw.more')));
  if (b.details) more.append(el('p', 'bw-details', b.details));
  for (const [title, list] of [[t('bw.pros'), b.pros], [t('bw.cons'), b.cons]]) {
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
  card.dataset.menu = 'card'; // CM3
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
  $('bw-builds').replaceChildren(...(cards.length ? cards : [el('p', 'lab-empty', t('bw.none'))]));
}

function showBuildWatchHead() {
  const w = buildWatch;
  const fetched = w.fetched ? t('pw.fetched', { time: stamp(w.fetched * 1000) }) : '';
  const failed = w.note ? t('pw.fetch.failed', { note: w.note }) : '';
  $('bw-lead').textContent = t('bw.lead');
  $('bw-when').textContent = t('bw.when', { time: stamp(w.updated), rest: `${fetched}${failed}` });
  $('bw-when').classList.toggle('is-bad', !!w.note);
  const scored = w.builds.filter((b) => b.score != null);
  const three = scored.slice(0, 3);
  $('bw-stats').hidden = false;
  $('bw-leader').textContent = scored.length ? `${scored[0].score}%` : '-';
  $('bw-leader-name').textContent = scored.length ? scored[0].name : t('bw.noscore');
  $('bw-top3').textContent = three.length ? percent(three.reduce((s, b) => s + b.score, 0) / three.length) : '-';
  $('bw-count').textContent = String(w.builds.length);
  const benched = w.builds.filter((b) => b.bench).length;
  $('bw-count-sub').textContent = t('bw.count.sub', { benched, verified: w.builds.filter((b) => b.verified).length });
}

function showBuildWatch() {
  showBuildWatchHead();
  showBuildWatchList();
  const low = buildWatch.low_end.map((l) => linkRow(l.name, l.score != null ? t('bw.low.score', { score: l.score }) : '', l.link.label, l.link.url));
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

// An added build's start command did not fit (its run ended within seconds with a usage text): the Runtimes
// page opens at its card; the log says what it printed.
function showMisfit(id) {
  showPage('runtimes');
  const card = document.querySelector(`#page-runtimes [data-id="${CSS.escape(id)}"]`);
  if (card) card.scrollIntoView({ block: 'center' });
}

function setRun(p) {
  const started = p.running && !last.running;
  const changed = p.running !== last.running;
  last = { running: p.running, exit: p.exit, stopped: p.stopped, run_name: p.run_name, pid: p.pid };
  if (p.misfit) showMisfit(p.misfit);
  if (started) setDrawer(true);
  if (changed) updateMedia();
  // The session that just ended is in the file by now; its fps numbers follow a little later.
  if ((changed && !p.running) || p.measured !== measuredSeen) loadPlaytime();
  measuredSeen = p.measured;
  if (changed) for (const id of VISE_IDS) loadViseOf(id); // VISE's log and its state (a run without mods switches it)
  if (p.running) refreshViseLog();
  $('preset').disabled = p.running;
  // Runtimes with their own settings menu do not use presets: the runtime line says so.
  $('preset-field').hidden = OWN_SETTINGS.includes(chosen) || hasOwnLauncher(chosen);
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
  if (u.offer === 'update') return t('update.offer.update', { version: r.version, own: ownVersion });
  if (u.offer === 'install') {
    return u.installed
      ? t('update.offer.newer', { version: r.version, installed: u.installed })
      : t('update.offer.new', { version: r.version });
  }
  return u.running_installed
    ? t('update.offer.newest', { version: ownVersion })
    : t('update.offer.installed.newest', { version: r.version });
}

function updateText(u) {
  const r = u.release;
  switch (u.phase) {
    case 'checking': return t('update.checking');
    case 'failed': return u.note || t('update.failed');
    case 'downloading': return t('update.downloading', { version: r.version, done: megabytes(u.done), total: megabytes(u.total) });
    case 'installing': return t('update.installing', { version: r.version });
    case 'restarting': return t('update.restarting', { version: r.version });
    case 'checked': {
      if (!u.limited_until) return offerText(u);
      return t('update.limited', { offer: offerText(u), time: clock(u.limited_until) });
    }
    default: return t('update.unchecked');
  }
}

function showUpdate(u) {
  const working = ['downloading', 'installing', 'restarting'].includes(u.phase);
  const offered = u.phase === 'checked' && (u.offer === 'update' || u.offer === 'install');
  $('update-desc').textContent = updateText(u);
  $('update-desc').classList.toggle('is-bad', u.phase === 'failed');
  const where = t(u.running_installed ? 'update.where.installed' : 'update.where.build', { path: u.app_dir });
  $('update-where').textContent = u.app_dir ? where : '-';
  $('update-bar').hidden = !working;
  const share = u.total ? Math.min(100, (100 * u.done) / u.total) : 0;
  $('update-fill').style.width = `${u.phase === 'downloading' ? share : 100}%`;
  $('check-update').disabled = working || u.phase === 'checking';
  $('install-update').hidden = !offered;
  if (offered) $('install-text').textContent = t(u.offer === 'update' ? 'update.to' : 'update.install', { version: u.release.version });
  $('side-update').hidden = !offered && !working;
  $('side-update-text').textContent = working ? t('update.side.working') : t('update.side.ready', { version: offered ? u.release.version : '' });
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
  if (u.phase === 'downloading') return t('splash.count', { done: megabytes(u.done), total: megabytes(u.total) });
  if (u.phase === 'installing' || u.phase === 'restarting') return t('splash.checked');
  return u.release ? t('splash.size', { size: megabytes(u.release.size) }) : '';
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
  const from = u.offer === 'update' ? t('splash.from', { version: ownVersion }) : t('splash.new');
  $('splash-title').textContent = t(working ? 'splash.installing' : 'splash.ready', { version: u.release.version });
  $('splash-step').textContent = failed || working ? updateText(u) : from;
  $('splash-step').classList.toggle('is-bad', failed);
  const share = u.total ? Math.min(100, (100 * u.done) / u.total) : 0;
  $('splash-fill').style.width = `${u.phase === 'downloading' ? share : working ? 100 : 0}%`;
  $('splash-count').textContent = splashCount(u);
  $('splash-install').disabled = working;
  $('splash-install').textContent = failed ? t('splash.retry') : t('splash.install');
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
// [group id, its text key]
const SET_GROUPS = [
  ['display', 'set.group.display'],
  ['upscaling', 'set.group.upscaling'],
  ['performance', 'set.group.performance'],
  ['controls', 'set.group.controls'],
  ['advanced', 'set.group.advanced'],
];
const RESET_ICON = '<svg class="i" viewBox="0 0 24 24" aria-hidden="true"><path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/></svg>';
const set = { id: null, page: null, edits: {}, group: 'display', from: 'play', armed: '', ui: {} };
// The settings analyzer's view (L1c-3, below leaveSettings).
const ana = { open: false, data: null, picked: {}, armed: false, done: '' };
const rowKey = (r) => `${r.file}:${r.key}`;
const valueOf = (r) => (rowKey(r) in set.edits ? set.edits[rowKey(r)] : r.value);
const fileOf = (r) => (r.file === 'options' ? 'options.ini' : 'settings.ini');
const setLocked = () => last.running || busy;

const setName = (id) => (VERSIONS[id] ? t(VERSIONS[id][1]) : (runtimeList.find((r) => r.id === id) || { name: id }).name);
const pendingCount = () => Object.keys(set.edits).length + Keys.count();

function openSettings(id) {
  if (pageNow !== 'cnfset') set.from = pageNow;
  if (set.id !== id) {
    set.edits = {};
    set.page = null;
    set.group = SETTINGS_IDS.includes(id) ? 'display' : 'keys';
  }
  set.id = id;
  set.armed = '';
  Keys.open(id);
  closeAnalysis();
  $('set-title').textContent = t('set.title', { name: setName(id) });
  showPage('cnfset');
  loadSettings();
}

async function loadSettings() {
  const { id } = set;
  try {
    set.page = SETTINGS_IDS.includes(id) ? await invoke('cnf_settings', { id }) : null;
  } catch (e) {
    set.page = null;
    showError(String(e));
  }
  if (hasKeys(id)) await Keys.load().catch((e) => showError(String(e)));
  drawSettings();
}

function setNote() {
  if (!SETTINGS_IDS.includes(set.id)) return '';
  const p = set.page;
  if (!p) return t('set.failed');
  if (!p.installed) return t('set.missing', { name: setName(set.id) });
  if (!p.game_file) return t('set.nogame') + (p.options_file ? ` ${t('set.options.work')}` : '');
  return '';
}

function drawSettings() {
  const p = set.page;
  const note = setNote();
  $('set-note').textContent = note;
  $('set-note').hidden = !note;
  const rows = p && p.installed ? p.rows : [];
  const keys = hasKeys(set.id);
  if (keys && !rows.length) set.group = 'keys';
  $('set-layout').hidden = !(rows.length || keys) || ana.open;
  $('ana').hidden = !ana.open;
  $('set-bar').hidden = !rows.length && !(p && p.undo) && !(keys && (Keys.exists() || Keys.canUndo()));
  if (rows.length && set.group !== 'keys' && !rows.some((r) => r.group === set.group)) set.group = rows[0].group;
  drawSetLead();
  drawSetMenu();
  drawSetRows();
  showSetState();
}

function drawSetLead() {
  const p = set.page;
  const profile = p && p.profile;
  const name = setName(set.id);
  $('set-title').textContent = profile ? t('set.title.profile', { name, profile }) : t('set.title', { name });
  if (!SETTINGS_IDS.includes(set.id)) {
    $('set-lead').textContent = t('keys.page.lead');
    return;
  }
  const files = [p && p.options_file ? t('set.file.options') : '', p && p.game_file ? t('set.file.game') : '']
    .filter(Boolean).join(t('set.and'));
  let lead = profile ? t('set.lead.none.profile', { profile }) : t('set.lead.none');
  if (files) lead = profile ? t('set.lead.files.profile', { profile, files }) : t('set.lead.files', { files });
  $('set-lead').textContent = `${lead} ${t(profile ? 'set.lead.profile.end' : 'set.lead.end')}`;
}

function drawSetMenu() {
  const rows = set.page ? set.page.rows : [];
  const groups = SET_GROUPS.filter(([id]) => rows.some((r) => r.group === id));
  if (hasKeys(set.id)) groups.push(['keys', 'keys.title']);
  const items = groups.map(([id, name]) => {
    const item = el('button', 'set-menu-item');
    item.type = 'button';
    item.dataset.group = id;
    item.classList.toggle('is-active', id === set.group);
    item.append(el('span', '', t(name)), el('span', 'set-count'));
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
  if (r.rebuild) tags.append(el('span', 'tag tag-warn', t('set.tag.rebuild')));
  if (r.set_by) tags.append(el('span', 'tag', r.set_by_kira ? t('set.tag.kira') : t(r.set_by_menu ? 'set.tag.menu' : 'set.tag.options')));
  if (r.untested) tags.append(el('span', 'tag', t('set.tag.untested')));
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
  reset.title = t('set.reset.title', { value: r.default });
  reset.setAttribute('aria-label', t('set.reset.label', { name: r.label, value: r.default }));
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

// The CNF AMD keys only count while its "Mouse and keyboard (Darner)" option is not off.
function keysNote() {
  const row = (set.page ? set.page.rows : []).find((r) => r.key === 'darner_mouse');
  return row && valueOf(row) === 'off' ? t('keys.mouse.off', { name: row.label }) : '';
}

function drawKeys() {
  set.keysLocked = setLocked();
  Keys.draw($('set-rows'), {
    locked: set.keysLocked,
    note: keysNote(),
    changed: showSetState,
    help: (name, text, where) => {
      $('set-help-name').textContent = name;
      $('set-help-text').textContent = text;
      $('set-help-where').textContent = where;
    },
  });
}

// The side box starts with the section's own words; "Changed from default" has no meaning for keys.
function drawSetSide(keys) {
  $('set-changed').hidden = keys;
  $('set-help-name').textContent = t(keys ? 'keys.title' : 'set.help.name');
  $('set-help-text').textContent = t(keys ? 'keys.help' : 'set.help.text');
  $('set-help-where').textContent = '';
}

function drawSetRows() {
  set.ui = {};
  Keys.stop();
  drawSetSide(set.group === 'keys');
  if (set.group === 'keys') {
    drawKeys();
    showSetState();
    return;
  }
  const rows = (set.page ? set.page.rows : []).filter((r) => r.group === set.group);
  const name = (SET_GROUPS.find(([id]) => id === set.group) || ['', ''])[1];
  const opts = rows.filter((r) => r.file === 'options');
  const game = rows.filter((r) => r.file === 'game' && !r.untested);
  const both = opts.length && game.length;
  const parts = [el('h3', 'set-group-title', name ? t(name) : '')];
  parts.push(...setSection(both ? t('set.sub.options') : '', opts));
  parts.push(...setSection(both ? t('set.sub.game') : '', game));
  const untested = rows.filter((r) => r.untested);
  if (untested.length) {
    const fold = el('details', 'set-fold');
    fold.append(el('summary', '', t('set.untested', { count: untested.length })), ...untested.map(setRow));
    parts.push(fold);
  }
  $('set-rows').replaceChildren(...parts);
  showSetState();
}

function showSetHelp(r) {
  $('set-help-name').textContent = r.label;
  const extra = [];
  if (r.free) {
    extra.push(r.choices.length ? t('set.allowed.list', { list: r.choices.join(', '), free: r.free }) : t('set.allowed', { free: r.free }));
  }
  if (r.set_by && r.set_by_kira) extra.push(t('set.by.kira', { by: r.set_by }));
  else if (r.set_by_menu) extra.push(r.set_by);
  else if (r.set_by) extra.push(t('set.by', { by: r.set_by }));
  if (r.rebuild) extra.push(t('set.rebuild'));
  $('set-help-text').textContent = [r.help || t('set.nohelp'), ...extra].join(' ');
  $('set-help-where').textContent = t('set.where', { file: fileOf(r), key: r.key, value: r.default });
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
    const off = rows.filter((r) => r.group === item.dataset.group && valueOf(r) !== r.default).length;
    const n = item.dataset.group === 'keys' ? Keys.count() : off;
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
  if (set.group === 'keys' && set.keysLocked !== locked) drawKeys();
  showSetBar(locked);
}

function drawSetSummary(rows) {
  const changed = rows.filter((r) => valueOf(r) !== r.default);
  const items = changed.map((r) => {
    const li = el('li');
    li.append(el('span', '', r.label), el('span', '', valueOf(r)));
    return li;
  });
  if (!items.length) items.push(el('li', 'is-empty', t('set.all.default')));
  $('set-summary').replaceChildren(...items);
}

function showSetBar(locked) {
  const n = pendingCount();
  const keys = set.group === 'keys';
  const state = $('set-state');
  state.classList.remove('is-bad');
  for (const id of ['set-save', 'set-discard']) $(id).hidden = ana.open;
  $('set-analyze').hidden = ana.open || keys || !ANALYZER_IDS.includes(set.id);
  $('ana-back').hidden = !ana.open;
  $('ana-apply').hidden = !ana.open;
  const analyze = $('set-analyze');
  analyze.disabled = locked || n > 0 || !(set.page && set.page.installed && set.page.rows.length);
  analyze.title = n ? t('set.analyze.first') : t('set.analyze.title');
  if (ana.open) {
    $('set-undo').hidden = !(set.page && set.page.undo);
    $('set-undo').disabled = locked;
    return showAnaBar(locked);
  }
  const rebuildAsked = set.armed && set.armed !== 'leave';
  if (last.running) state.textContent = t('set.running');
  else if (rebuildAsked) state.textContent = set.armed;
  else state.textContent = n ? t('set.unsaved', { count: n }) : t('set.state.none');
  $('set-save').disabled = locked || !n;
  $('set-save').textContent = rebuildAsked ? t('set.save.anyway') : t('common.save');
  $('set-discard').disabled = locked || !n;
  $('set-undo').hidden = !(keys ? Keys.canUndo() : set.page && set.page.undo); // the shown section's last save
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
    set.armed = t('set.rebuild.ask', { names: rebuild.map((r) => r.label).join(', ') });
    showSetState();
    return;
  }
  if (Object.keys(set.edits).length) {
    const page = await act('save_cnf_settings', { id: set.id, changes: setChanges() });
    set.armed = '';
    if (!page) return showSetState();
    set.page = page;
    set.edits = {};
  }
  set.armed = '';
  const saved = await Keys.save(act);
  drawSettings();
  if (saved) $('set-state').textContent = t('set.saved');
}

async function undoSettings() {
  if (set.group === 'keys') {
    if (!(await Keys.undo(act))) return;
    drawSettings();
    $('set-state').textContent = t('set.undone');
    return;
  }
  const page = await act('undo_cnf_settings', { id: set.id });
  if (!page) return;
  set.page = page;
  set.edits = {};
  closeAnalysis();
  drawSettings();
  $('set-state').textContent = t('set.undone');
}

// The settings rows and the analysis come from Rust in the language they were asked in: after a switch
// they are asked again; unsaved edits and the ticked suggestions stay.
async function refreshSettingsTexts() {
  const redraw = () => (ana.open ? drawAnalysis() : drawSettings());
  redraw();
  if (!SETTINGS_IDS.includes(set.id)) return;
  try {
    set.page = await invoke('cnf_settings', { id: set.id });
    if (ana.open && ana.data) {
      const picked = ana.picked;
      ana.data = await invoke('analyze_cnf_settings', { id: set.id });
      ana.picked = picked;
    }
  } catch (e) {
    showError(String(e));
  }
  redraw();
}

function leaveSettings() {
  const n = pendingCount();
  if (n && set.armed !== 'leave') {
    set.armed = 'leave';
    showSetBar(setLocked());
    $('set-state').textContent = t('set.leave', { count: n });
    return;
  }
  set.armed = '';
  set.edits = {};
  Keys.clear();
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
  box.setAttribute('aria-label', t('ana.pick', { name: s.label, value: s.suggested }));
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
  if (s.rebuild && s.kind !== 'right') name.append(el('span', 'tag tag-warn', t('set.tag.rebuild')));
  const suggested = el('div', 'ana-new');
  suggested.append(el('span', '', s.kind === 'hint' ? t('ana.onlyif', { value: s.suggested }) : s.suggested));
  const why = el('div', 'ana-why');
  why.append(el('span', '', s.why), el('span', 'ana-source', t('ana.source', { source: s.source })));
  row.append(anaPick(s), name, el('div', 'ana-now', s.now), suggested, why);
  for (const cell of row.children) cell.setAttribute('role', 'cell');
  return row;
}

function anaHead() {
  const head = el('div', 'ana-row ana-head');
  head.setAttribute('role', 'row');
  for (const key of ['', 'ana.col.setting', 'ana.col.now', 'ana.col.suggested', 'ana.col.why']) {
    const cell = el('div', '', key ? t(key) : '');
    cell.setAttribute('role', 'columnheader');
    head.append(cell);
  }
  return head;
}

function anaAdvice(a) {
  const row = el('div', 'ana-tip');
  row.append(el('span', 'set-name', a.title), el('span', 'ana-tip-now', t('ana.now', { value: a.now })), el('span', 'ana-tip-steps', a.steps));
  return row;
}

function drawAnalysis() {
  drawSettings();
  const d = ana.data;
  $('ana-pc').textContent = d ? t('ana.looked', { pc: d.pc }) : t('ana.reading');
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
    : [el('p', 'detail-note', t('ana.none'))]));
  $('ana-advice').replaceChildren(...(d.advice.length
    ? d.advice.map(anaAdvice)
    : [el('p', 'detail-note', t('ana.advice.none'))]));
}

function showAnaBar(locked) {
  const state = $('set-state');
  const picks = anaPicks();
  const apply = $('ana-apply');
  apply.disabled = locked || !ana.data || !picks.length;
  let applyText = picks.length ? t('ana.apply.n', { count: picks.length }) : t('ana.apply');
  if (ana.armed) applyText = t('ana.apply.now');
  apply.textContent = applyText;
  if (last.running) state.textContent = t('set.running');
  else if (ana.armed) state.textContent = anaPrompt(picks);
  else if (ana.done) state.textContent = ana.done;
  else if (!ana.data) state.textContent = t('pc.reading');
  else {
    const all = ana.data.rows.filter((s) => s.kind === 'change').length;
    state.textContent = all ? t('ana.ticked', { picked: picks.length, count: all }) : t('ana.fits');
  }
}

// Apply writes into the analyzer's own save profile (made the first time as a copy of the profile in
// use, then used for starts), so the player's own profiles are never changed by it.
function anaPrompt(picks) {
  const current = set.page && set.page.profile;
  let own = current ? t('ana.own.from', { name: current }) : t('ana.own');
  if (current && /^Analyzer( \d+)?$/.test(current)) own = t('ana.own.profile', { name: current });
  const list = picks.map((s) => `${s.label} ${s.now} -> ${s.suggested}`).join('; ');
  const rebuild = picks.some((s) => s.rebuild) ? ` ${t('ana.rebuild')}` : '';
  return t('ana.prompt', { own, list }) + rebuild;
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
  ana.done = t('ana.done', { count: picks.length, profile: page.profile });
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
  if (!p.files) return t('prof.none');
  const files = t('prof.files', { count: p.files });
  const when = p.changed ? t('prof.saved', { time: stamp(p.changed * 1000) }) : '';
  return `${files}, ${sizeText(p.bytes)}${when}`;
}

// ---- VISE (V1): the mod loader in the CNF builds: install, update, on/off, remove, and its line on PLAY ----
const VISE_IDS = ['cnf', 'cnf-amd'];
const vise = { info: {}, log: {}, newest: null, working: {}, kept: {}, seen: {}, armed: {} };
const VISE_WORKING = { install_vise: 'vise.installing', set_vise: 'vise.switching', remove_vise: 'vise.removing' }; // text keys

const viseOf = (id) => (vise.info[id] && vise.info[id].installed) || null;

// The Remove button's second click text: removing the runtime also removes VISE's files and the player's mods in bin\.
function removeLabel(id) {
  if (!removeArmed[id]) return t('settings.remove');
  return viseOf(id) ? t('rt.remove.vise') : t('settings.tools.confirm');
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
  const install = viseButton(t('vise.install'), () => viseDo(id, 'install_vise'), 'btn btn-accent');
  const power = viseButton(t('vise.off'), () => viseDo(id, 'set_vise', { on: !(viseOf(id) && viseOf(id).enabled) }));
  const folderKeys = { plugins: 'mods.plugins', scripts: 'mods.scripts', mods: 'mods.folder' };
  const folders = Object.entries(folderKeys).map(([which, key]) => viseButton(t(key), () => act('open_vise_folder', { runtime: id, which })));
  const remove = viseButton(t('vise.remove'), () => {
    if (!vise.armed[id]) {
      vise.armed[id] = true;
      remove.textContent = t('vise.remove.confirm');
      setTimeout(() => { vise.armed[id] = false; showVise(); }, 4000);
      return;
    }
    vise.armed[id] = false;
    viseDo(id, 'remove_vise');
  });
  actions.append(install, power, ...folders, remove);
  box.append(el('span', 'field-label', t('mods.vise.title')), state, actions);
  return { box, state, install, power, folders, remove };
}

function viseStateText(id, info) {
  const working = vise.working[id];
  if (working) return `${t(VISE_WORKING[working])}...`;
  const newest = vise.newest && vise.newest.version;
  const kept = vise.kept[id] || [];
  const keptText = kept.length ? ` ${t('common.kept', { count: kept.length, files: kept.join(', ') })}` : '';
  if (!info.installed) {
    const offer = newest ? t('vise.offer', { version: newest, size: sizeText(vise.newest.size) }) : t('vise.noanswer');
    return `${t('vise.missing')} ${offer}${keptText}`;
  }
  const version = info.installed.version || t('vise.unknown');
  const power = info.installed.enabled ? t('vise.on') : t('vise.off.state');
  const update = newest && info.installed.version !== newest ? ` · ${t('vise.available', { version: newest })}` : '';
  return t('vise.installed', { version, power }) + update + otherLoaderText(info.installed);
}

// WP: ViceASI's DLL beside VISE: a plugin would load twice. Play stays on.
function otherLoaderText(inst) {
  return inst.others && inst.others.length ? ` · ${t('vise.other', { files: inst.others.join(', ') })}` : '';
}

function showViseCard(id) {
  const ui = runtimeCards[id] && runtimeCards[id].vise;
  const info = vise.info[id];
  if (!ui) return;
  ui.box.hidden = !(info && info.folder);
  if (ui.box.hidden) return;
  const inst = info.installed;
  const newest = vise.newest && vise.newest.version;
  const locked = last.running || busy || !!vise.working[id];
  ui.state.textContent = viseStateText(id, info);
  ui.install.hidden = !!inst && (!newest || inst.version === newest);
  ui.install.textContent = inst ? t('vise.update') : t('vise.install');
  ui.install.disabled = locked || !newest;
  ui.power.hidden = !inst;
  ui.power.textContent = inst && inst.enabled ? t('vise.off') : t('vise.on.btn');
  ui.power.disabled = locked;
  for (const button of ui.folders) {
    button.hidden = !inst;
    button.disabled = locked;
  }
  ui.remove.hidden = !inst;
  ui.remove.disabled = locked;
  ui.remove.textContent = vise.armed[id] ? t('vise.remove.confirm') : t('vise.remove');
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
    line.textContent = (last.running ? t('vise.play.off.once') : t('vise.play.off')) + otherLoaderText(inst);
    return;
  }
  const log = vise.log[chosen] || {};
  let text = inst.version ? t('vise.play.on.v', { version: inst.version }) : t('vise.play.on');
  if (!log.found) text += ` · ${t('vise.log.none')}`;
  else if (log.matched && log.plugins.length) text += ` · ${t('vise.log.loaded', { count: log.plugins.length })}`;
  else if (log.matched) text += ` · ${t('vise.log.noplugins')}`;
  else text += ` · ${t('vise.log.failed', { problem: log.problem || t('vise.log.unknown') })}`;
  line.textContent = text + otherLoaderText(inst);
}

function showVise() {
  for (const id of VISE_IDS) showViseCard(id);
  showVisePlay();
  if (pageNow === 'mods') drawMods();
}

// ---- Mods (M2): Kira's own list of mods for the CNF builds; every file an install writes is journaled ----
const mods = { runtime: 'cnf-amd', view: null, newest: {}, working: null, ask: '', armed: '', kept: {}, limited: null };
const MODS_WORKING = { install_mod: 'mods.installing', set_mod: 'mods.switching', remove_mod: 'mods.removing' }; // text keys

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
    const name = t(VERSIONS[id][1]);
    return new Option(r && r.installed ? name : `${name} (${t('rt.not.installed')})`, id);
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
  const key = { plugin: 'mods.kind.plugin', script: 'mods.kind.script', files: 'mods.kind.files' }[m.kind];
  const by = m.author ? `${t('bw.by', { author: m.author })} · ` : '';
  return `${by}${m.repo} · ${key ? t(key) : m.kind}`;
}

// What the page says under a mod's name: what is installed, what is wrong, what an install would fetch.
function modState(m, found) {
  const w = mods.working;
  if (w && w.id === m.id) return `${t(MODS_WORKING[w.command])}...`;
  const s = m.state;
  const kept = mods.kept[m.id] || [];
  const keptText = kept.length ? ` ${t('common.kept', { count: kept.length, files: kept.join(', ') })}` : '';
  if (!s.installed) {
    if (!mods.view.vise) return (m.needs_vise ? t('mods.needs.v', { version: m.needs_vise }) : t('mods.needs')) + keptText;
    if (!found) return t('vise.noanswer') + keptText;
    return found.error ? `${found.error}${keptText}` : t('mods.newest', { tag: found.tag, size: sizeText(found.size) }) + keptText;
  }
  const bits = [t('mods.installed', { version: s.version })];
  if (!s.enabled) bits.push(t('mods.off'));
  if (found && found.update) bits.push(t('vise.available', { version: found.tag }));
  if (!s.complete) bits.push(t('mods.half'));
  if (s.missing.length) bits.push(t('mods.missing', { files: s.missing.join(', ') }));
  return bits.join(' · ') + keptText;
}

// The warning before every install or update: what it fetches, what it writes, that Kira has not checked it.
function modWarning(m, found) {
  return t('mods.warning', { repo: m.repo, tag: found.tag, size: sizeText(found.size), files: modFiles(m) });
}

function modActions(m, found, locked) {
  const s = m.state;
  const actions = [];
  const offer = found && !found.error && found.tag;
  if (mods.ask === m.id && offer) {
    const go = plainButton(s.installed ? t('update.word') : t('common.install'), () => modDo(m.id, 'install_mod'), locked);
    go.classList.add('btn-accent');
    return [go, plainButton(t('common.cancel'), () => { mods.ask = ''; drawMods(); }, false)];
  }
  if (!s.installed) {
    const install = plainButton(t('common.install'), () => { mods.ask = m.id; mods.armed = ''; drawMods(); }, locked || !offer || !mods.view.vise);
    install.classList.add('btn-accent');
    return [install];
  }
  if (found && found.update && offer) {
    const update = plainButton(t('update.word'), () => { mods.ask = m.id; mods.armed = ''; drawMods(); }, locked);
    update.classList.add('btn-accent');
    actions.push(update);
  }
  if (m.can_switch) actions.push(plainButton(s.enabled ? t('mods.turn.off') : t('mods.turn.on'), () => modDo(m.id, 'set_mod', { on: !s.enabled }), locked));
  const armed = mods.armed === m.id;
  const remove = plainButton(armed ? t('settings.tools.confirm') : t('settings.remove'), () => {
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
  row.dataset.menu = 'card'; // CM3
  const text = el('div', 'row-text');
  const name = el('span', 'row-name', m.name);
  if (m.state.installed) name.append(el('span', `tag${m.state.enabled ? ' tag-kira' : ''}`, m.state.enabled ? t('mods.tag.installed') : t('mods.tag.off')));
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
  $('mods-vise').textContent = mods.view.folder ? viseStateText(id, info) : t('mods.build.missing');
  const newest = vise.newest && vise.newest.version;
  const inst = info.installed;
  const buttons = [];
  if (mods.view.folder && (!inst || (newest && inst.version !== newest))) {
    buttons.push(viseButton(inst ? t('vise.update') : t('vise.install'), () => viseDo(id, 'install_vise'), 'btn btn-accent'));
    buttons[0].disabled = locked || !newest;
  }
  $('mods-vise-actions').replaceChildren(...buttons);
}

function drawMods() {
  if (!mods.view) return;
  const view = mods.view;
  const locked = last.running || busy || !!mods.working || !!vise.working[mods.runtime] || !view.folder;
  const note = $('mods-note');
  const warning = view.error || (last.running ? t('mods.running') : '');
  note.hidden = !warning;
  note.textContent = warning;
  $('mods-runtime').disabled = !!mods.working || !!vise.working[mods.runtime];
  drawModsVise(locked);
  $('mods-list-note').textContent = view.mods.length ? t('mods.list.note') : t('mods.list.empty');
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
const crashUi = { page: null, looked: false };

// One code's meaning as rows: its name, what it means, what to try.
function crashMeaningRow(m) {
  const row = el('div', 'row');
  const text = el('div', 'row-text');
  text.append(el('span', 'row-name', `${m.hex} · ${m.name || t('crash.notlisted')}`));
  if (m.meaning) {
    text.append(el('span', 'row-desc', m.meaning), el('span', 'row-desc', t('crash.try', { fix: m.fix })));
  } else {
    text.append(el('span', 'row-desc', t('crash.unknown')));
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
  $('crash-last-note').textContent = last ? t('crash.last.note', { when: crashWhen(last), code: last.code }) : t('crash.none');
  $('crash-last').replaceChildren(...(last ? [crashMeaningRow(last)] : []));
  $('crash-problems').replaceChildren(...page.problems.map((p) => {
    const row = el('div', 'row');
    const text = el('div', 'row-text');
    text.append(el('span', 'row-name', p.title), el('span', 'row-desc', p.signs), el('span', 'row-desc', t('crash.fix', { fix: p.fix })));
    const actions = el('div', 'row-actions');
    actions.append(plainButton(t('crash.open', { page: p.page_name }), () => openCrashFix(p.page), false));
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
    openSettings(ANALYZER_IDS.includes(chosen) ? chosen : 'cnf-amd');
    return;
  }
  showPage(page);
}

// The meanings, fixes and problems come from Rust in the language they were asked in: ask again after a switch.
function refreshCrashTexts() {
  if (crashUi.page) loadCrash();
  if (crashUi.looked) crashLookup();
}

async function crashLookup() {
  const answer = $('crash-answer');
  crashUi.looked = true;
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
  button.textContent = t('pc.reading');
  let label;
  try {
    label = copyText(await invoke('crash_report')) ? t('co.copied') : t('co.copy.failed');
  } catch (e) {
    showError(String(e));
    label = t('crash.copy');
  }
  button.textContent = label;
  button.disabled = false;
  setTimeout(() => { button.textContent = t('crash.copy'); }, 2000);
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
let measuredSeen = 0; // how many sessions had their fps numbers when the page last looked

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
  if (ago === 0) return t('time.today');
  if (ago === 1) return t('time.yesterday');
  return d.toLocaleDateString(I18n.locale(), { day: 'numeric', month: 'short' });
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
  if (sum) $('play-total-value').textContent = sum.total >= 60 ? hoursText(sum.total) : t('play.total.none');
  if (!sum || !sum.runtimes.length) {
    box.hidden = true;
    return;
  }
  const pick = runtimeOptions().find((o) => o.id === chosen);
  const name = pick ? displayName(pick) : chosen;
  const r = sum.runtimes.find((x) => x.id === chosen);
  let text = r
    ? t('play.time', { time: hoursText(r.secs), name, last: hoursText(r.last_secs), when: whenText(r.last_end) })
    : t('play.time.none', { name, total: hoursText(sum.total) });
  if (addedOf(chosen)) text += ` · ${t('play.time.added')}`;
  box.textContent = text;
  box.hidden = false;
}

function showPlaytimeSwitch() {
  $('playtime-switch').setAttribute('aria-checked', String(playtime.enabled));
}

// "42 fps, 1 % low 19 fps · Frame Gen 2x"; nothing about frame generation when the run's log could not tell.
function fpsText(m) {
  const text = t('stats.fps', { avg: Math.round(m.avg), low: Math.round(m.low) });
  const made = m.frame_gen;
  if (!made) return text;
  if (made === 'off') return `${text} · ${t('stats.fps.nofg')}`;
  if (made === 'part') return `${text} · ${t('stats.fps.partfg')}`;
  return `${text} · ${t('stats.fps.fg', { n: made.on })}`;
}

// A label and its value; measured fps stand on their own lines under the value.
function playtimeRow(label, value, fps = []) {
  const row = el('div', 'detail-row');
  const cell = el('span', fps.length ? 'detail-value is-stack' : 'detail-value', fps.length ? '' : value);
  if (fps.length) cell.append(el('span', '', value), ...fps.map((line) => el('span', 'detail-sub', line)));
  row.append(el('span', 'detail-label', label), cell);
  return row;
}

// Stats: the total, the time per build, then the last sessions.
function showStatsPlaytime() {
  const sum = playSummary();
  $('stats-playtime').hidden = !sum;
  if (!sum) return;
  if (!sum.runtimes.length) {
    $('playtime-rows').replaceChildren(el('p', 'detail-note', t('stats.none')));
    return;
  }
  const totals = el('div', 'detail-group');
  totals.append(el('h3', 'detail-head', t('stats.total')), playtimeRow(t('stats.all'), hoursText(sum.total)));
  for (const r of sum.runtimes) {
    const fps = (r.fps || []).map((m) => t('stats.fps.average', { fps: fpsText(m) }));
    totals.append(playtimeRow(r.label, `${hoursText(r.secs)} · ${t('stats.sessions', { count: r.sessions })}`, fps));
  }
  if (sum.gone) totals.append(playtimeRow(t('stats.deleted'), t('stats.kept', { time: hoursText(sum.gone) })));
  const recent = el('div', 'detail-group');
  recent.append(el('h3', 'detail-head', t('stats.last', { count: sum.recent.length })));
  for (const s of sum.recent) {
    let profile = t('stats.noprofile');
    if (s.profile) profile = s.gone ? t('stats.profile.deleted', { name: s.profile }) : s.profile;
    recent.append(playtimeRow(stamp(s.start * 1000), `${s.label} · ${profile} · ${hoursText(s.secs)}`, s.fps ? [fpsText(s.fps)] : []));
  }
  const measured = sum.runtimes.some((r) => r.fps && r.fps.length);
  $('playtime-rows').replaceChildren(totals, recent, ...(measured ? [el('p', 'detail-note', t('stats.fps.note'))] : []));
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
  input.setAttribute('aria-label', t(mode === 'copy' ? 'prof.copy.name' : 'prof.rename.name', { name: p.name }));
  const command = mode === 'copy' ? 'copy_profile' : 'rename_profile';
  const confirm = () => profAct(command, { from: p.name, to: input.value });
  input.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') confirm();
    if (e.key === 'Escape') { prof.edit = null; drawProfiles(); }
  });
  const ok = plainButton(mode === 'copy' ? t('co.copy') : t('prof.rename'), confirm, profLocked());
  ok.classList.add('btn-accent');
  const cancel = plainButton(t('common.cancel'), () => { prof.edit = null; drawProfiles(); }, false);
  const fresh = !prof.edit.shown;
  prof.edit.shown = true;
  setTimeout(() => { input.focus(); if (fresh) input.select(); }, 0);
  return [input, ok, cancel];
}

function startEdit(p, mode) {
  prof.edit = { name: p.name, mode, value: mode === 'copy' ? t('prof.copy.default', { name: p.name }) : p.name, shown: false };
  disarm();
  drawProfiles();
}

function profileActions(p) {
  if (prof.edit && prof.edit.name === p.name) return editRow(p);
  const s = prof.saves;
  const locked = profLocked();
  const use = plainButton(p.name === s.current ? t('prof.inuse') : t('prof.use'), () => profAct('set_profile', { name: p.name }), locked || p.name === s.current);
  if (p.name !== s.current) use.classList.add('btn-accent');
  const copy = plainButton(t('co.copy'), () => startEdit(p, 'copy'), locked);
  const rename = plainButton(t('prof.rename'), () => startEdit(p, 'rename'), locked || p.default);
  const open = plainButton(t('prof.open'), () => act('open_profile', { name: p.name }), false);
  const zipped = s.zips.some((z) => z.name.toLowerCase() === p.name.toLowerCase());
  const save = () => profAct('save_to_library', { name: p.name, replace: zipped });
  const toLib = zipped
    ? twoClick(`lib:${p.name}`, t('prof.tolib'), t('prof.replace.zip'), save)
    : plainButton(t('prof.tolib'), save, locked || !p.files || !s.library_found);
  if (zipped) toLib.disabled = locked || !p.files;
  const actions = [use, copy, rename, open, toLib];
  if (!p.default) actions.push(twoClick(`del:${p.name}`, t('prof.delete'), t('prof.delete.confirm'), () => profAct('delete_profile', { name: p.name })));
  return actions;
}

function profileRow(p) {
  const row = el('div', 'row prof-row');
  const text = el('div', 'row-text');
  const name = el('span', 'row-name prof-name', p.name);
  if (p.name === prof.saves.current) name.append(el('span', 'tag tag-kira', t('prof.inuse')));
  if (p.default) name.append(el('span', 'tag', t('prof.protected')));
  if (p.analyzer) name.append(el('span', 'tag', t('prof.analyzer')));
  const desc = el('span', 'row-desc', profileFacts(p));
  const played = profilePlayed(p.name);
  if (played) desc.append(el('span', 'nowrap', ` · ${t('prof.played', { time: hoursText(played) })}`));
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
    ? twoClick(`load:${z.file}`, t('lib.load'), t('lib.replace'), load)
    : plainButton(t('lib.load'), load, profLocked());
  const actions = el('div', 'row-actions');
  actions.append(button);
  row.append(text, actions);
  return row;
}

function profNote(s) {
  if (s.running) return t('prof.running');
  if (s.did.length) return `${s.did.join(' ')} ${t('prof.backups')}`;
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
  $('lib-path').textContent = s.library_found ? s.library : t('settings.game.missing', { path: s.library });
  $('lib-path').classList.toggle('is-bad', !s.library_found);
  $('lib-open').disabled = !s.library_found;
  $('lib-pick').disabled = busy;
  const empty = el('p', 'row-desc prof-empty', s.library_found ? t('lib.empty') : t('lib.choose'));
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

// Runtimes that ignore Kira's presets, and the text key that says where their settings come from.
const PRESET_UNUSED = { revictory: 'preset.revictory', 'cnf-amd': 'preset.cnfamd', larp: 'preset.larp', cnf: 'preset.cnf', darner: 'preset.darner' };

function showPresetHint() {
  const unused = PRESET_UNUSED[chosen] || (addedOf(chosen) ? 'preset.added' : '');
  if (unused) {
    $('preset-hint').textContent = t(unused);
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
  whatsNewAfterUpdate = info.whats_new_after_update !== false;
  $('whatsnew-switch').setAttribute('aria-checked', String(whatsNewAfterUpdate));
  consoleWindow = !!info.console_window;
  $('console-window-switch').setAttribute('aria-checked', String(consoleWindow));
  showConsole();
  $('version').textContent = info.version;
  showPaths(info);
  if (info.presets_problem) showError(info.presets_problem);
}

// Settings: the game and folder paths, and the language (LN).
let shownInfo = null;
const ISSUES = 'https://github.com/realBritakee/Kira-Launcher/issues';

function showPaths(info) {
  shownInfo = info;
  $('game-path').textContent = info.game_found ? info.game : t('settings.game.missing', { path: info.game });
  $('game-path').classList.toggle('is-bad', !info.game_found);
  $('saves-path').textContent = info.saves || t('settings.unknown');
  $('logs-path').textContent = info.logs || t('settings.unknown');
  $('presets-path').textContent = info.presets_file || t('settings.presets.builtin');
}

function showLanguage() {
  I18n.fillSelect($('lang-select'));
  $('lang-ai').hidden = I18n.current() === 'en';
}

// Rows and cards built once (labels, buttons) are built again in the new language; the next poll fills them.
function rebuildRuntimeRows() {
  for (const id of Object.keys(runtimeCards)) {
    runtimeCards[id].card.remove();
    delete runtimeCards[id];
  }
  if (runtimeList.length) showRuntimes(runtimeList, last.running);
}

/** Every text app.js wrote, again in the language just chosen (here or in the setup window). The poll
 *  redraws PLAY, the runtime rows and the update texts by itself; the rest is drawn here. */
function redrawTexts() {
  showLanguage();
  setSideSmall(document.body.classList.contains('side-is-small'));
  if (shownInfo) showPaths(shownInfo);
  showMediaSettings();
  loadBuildTools().catch((e) => showError(String(e)));
  rebuildRuntimeRows();
  showRuntimeList();
  if (board) {
    showBoard();
    loadBoard(true); // steps, Kira's marks and notes come from Rust in the language they were asked in
  }
  showUpdates();
  if (buildWatch) {
    showBuildWatch();
    loadBuildWatch(true); // its link names come from Rust in the language they were asked in
  }
  // The PC check's texts come from Rust in the language they were asked in: check again.
  if (pcChecked) {
    runPcCheck().then(() => {
      if (pageNow !== 'stats') stopLive(); // drawDetails starts the live readings, which only Stats needs
    });
  }
  if (set.id && pageNow === 'cnfset') refreshSettingsTexts();
  showPlaytime();
  loadPlaytime(); // run names come from Rust in Kira's language
  if (prof.saves) drawProfiles();
  modsRuntimes();
  if (mods.view) drawMods();
  refreshCrashTexts();
  showVise();
}

async function chooseLanguage() {
  await act('set_language', { code: $('lang-select').value });
  showLanguage();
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
const media = {
  anim: localStorage.getItem('kira.anim') !== '0',
  sound: localStorage.getItem('kira.sound') === '1',
  volume: Number(localStorage.getItem('kira.volume') || 40),
  walls: Array.from({ length: WALLPAPERS }, (_, i) => i),
  shown: -1,
  back: [],
  paused: false, // the right-click menu's "Pause the background": this session only, never saved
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

// Next remembers the picture it leaves, so Previous can go back (this session only).
function advanceSlide() {
  if (media.shown >= 0) media.back.push(media.shown);
  if (media.back.length > 20) media.back.shift();
  showSlide(pickSlide());
}

function nextSlide() {
  if (!animOn() || media.paused || !mediaActive() || media.walls.length < 2) return;
  advanceSlide();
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
  document.body.classList.toggle('slides-paused', !active || media.paused);
  // The music also fades out while another window has the focus; the slideshow keeps going.
  playMusic(active && document.hasFocus() && media.sound && media.soundOk);
}

function showMediaSettings() {
  const anim = $('anim-switch');
  anim.setAttribute('aria-checked', String(animOn()));
  anim.disabled = REDUCED.matches;
  $('anim-desc').textContent = REDUCED.matches ? t('settings.anim.reduced') : t('settings.anim.desc');
  const sound = $('sound-switch');
  sound.setAttribute('aria-checked', String(media.sound && media.soundOk));
  sound.disabled = !media.soundOk;
  $('sound-desc').textContent = media.soundOk ? t('settings.sound.desc') : t('settings.sound.choose.first');
  $('sound-file').textContent = media.own ? t('settings.sound.own', { name: media.own }) : t('settings.sound.none');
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
  toolsArmed = 0;
  button.textContent = t('settings.remove');
  button.disabled = bytes === 0;
  $('tools-desc').textContent = bytes === 0
    ? t('settings.tools.none')
    : t('settings.tools.size', { size: sizeText(bytes) });
}

async function removeBuildTools() {
  const button = $('tools-remove');
  if (!toolsArmed) {
    button.textContent = t('settings.tools.confirm');
    toolsArmed = setTimeout(() => {
      toolsArmed = 0;
      button.textContent = t('settings.remove');
    }, 4000);
    return;
  }
  clearTimeout(toolsArmed);
  toolsArmed = 0;
  const freed = await act('remove_build_tools');
  await loadBuildTools();
  if (typeof freed === 'number') $('tools-desc').textContent = t('settings.tools.removed', { size: sizeText(freed) });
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
    if (fpsSwitch) fpsSwitch.refresh();
  });
  $('hide-switch').addEventListener('click', async () => {
    if (await act('set_hide_while_playing', { on: !hideWhilePlaying }) === undefined) return;
    hideWhilePlaying = !hideWhilePlaying;
    $('hide-switch').setAttribute('aria-checked', String(hideWhilePlaying));
  });
  $('whatsnew-switch').addEventListener('click', async () => {
    if (await act('set_whats_new_after_update', { on: !whatsNewAfterUpdate }) === undefined) return;
    whatsNewAfterUpdate = !whatsNewAfterUpdate;
    $('whatsnew-switch').setAttribute('aria-checked', String(whatsNewAfterUpdate));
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
  const label = small ? t('side.wider') : t('side.smaller');
  $('side-collapse').setAttribute('aria-label', label);
  $('side-collapse').title = label;
  localStorage.setItem('kira.side-small', small ? '1' : '0');
}

// ---- CM: own right-click menus ----
// One component and one table: MENUS[name](node) returns the entries of the element with data-menu="name".
// An entry is { text(), off(), run() }; run() returns true to keep the menu open (Remove asks twice).
// Every action calls what the buttons call, so a menu never does what a button cannot.
let menuBox = null;
let menuFrom = null;

function closeMenu(refocus) {
  if (!menuBox) return;
  menuBox.remove();
  menuBox = null;
  if (refocus && menuFrom && menuFrom.isConnected) menuFrom.focus();
  menuFrom = null;
}

function drawMenu(items) {
  menuBox.replaceChildren(...items.map((item) => {
    if (item.sep) return el('hr', 'ctx-sep');
    const button = el('button', 'ctx-item', item.text());
    button.type = 'button';
    button.setAttribute('role', 'menuitem');
    button.disabled = !!(item.off && item.off());
    button.addEventListener('click', () => {
      if (item.run() === true) button.textContent = item.text();
      else closeMenu(false);
    });
    return button;
  }));
}

function openMenu(x, y, items, from) {
  closeMenu(false);
  if (!items.length) return;
  menuBox = el('div', 'ctx-menu');
  menuBox.setAttribute('role', 'menu');
  menuFrom = from;
  drawMenu(items);
  document.body.append(menuBox);
  const left = Math.min(x, window.innerWidth - menuBox.offsetWidth - 4);
  const top = Math.min(y, window.innerHeight - menuBox.offsetHeight - 4);
  menuBox.style.left = `${Math.max(4, left)}px`;
  menuBox.style.top = `${Math.max(4, top)}px`;
  const first = menuBox.querySelector('.ctx-item:not(:disabled)');
  if (first) first.focus();
}

function menuKey(e) {
  if (!menuBox) return;
  const buttons = [...menuBox.querySelectorAll('.ctx-item:not(:disabled)')];
  const at = buttons.indexOf(document.activeElement);
  const move = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: buttons.length - 1 }[e.key];
  if (e.key === 'Escape') {
    e.preventDefault();
    closeMenu(true);
  } else if (e.key === 'Tab') {
    closeMenu(true);
  } else if (move !== undefined && buttons.length) {
    e.preventDefault();
    buttons[(move + buttons.length) % buttons.length].focus();
  }
}

// The sidebar's runtime entries: Play, Open runtime folder, Settings, Open project page, Remove (what fits).
function runtimeMenu(node) {
  const group = GROUPS.find((x) => x.id === node.dataset.id);
  const id = group ? pickOf(group) : node.dataset.id;
  const r = runtimeList.find((x) => x.id === id);
  if (!r) return [];
  const installed = !!r.installed;
  const working = r.phase === 'downloading' || r.phase === 'installing';
  const locked = () => last.running || busy;
  const items = [
    {
      text: () => t('nav.play'),
      off: () => !installed || locked(),
      run: async () => {
        await chooseRuntime(id);
        showPage('play');
        $('play').click();
      },
    },
    { text: () => t('menu.folder'), off: () => !installed, run: () => act('open_runtime_folder', { id }) },
  ];
  if (hasSettings(id)) {
    items.push({ text: () => t('common.settings'), off: () => !installed || working || locked(), run: () => openSettings(id) });
  }
  // open_link only opens the links a card shows (runtimes.rs `project_link`): the first one is the project page.
  const link = r.links && r.links[0];
  if (link) items.push({ text: () => t('menu.page'), run: () => openLink(link.url) });
  if (installed) items.push({ sep: true }, { text: () => removeLabel(id), off: () => working || locked(), run: () => !removeStep(id) });
  return items;
}

// "Hide the interface": only the wallpaper stays until a click or Esc (the first click is not passed on).
function hideInterface() {
  document.body.classList.add('ui-hidden');
  const back = () => {
    document.body.classList.remove('ui-hidden');
    document.removeEventListener('pointerdown', back, true);
    document.removeEventListener('keydown', onKey, true);
  };
  const onKey = (e) => { if (e.key === 'Escape') back(); };
  document.addEventListener('pointerdown', back, true);
  document.addEventListener('keydown', onKey, true);
}

// The PLAY background: pause or resume it (this session), music, next and previous picture, hide the interface.
function playBackgroundMenu() {
  return [
    {
      text: () => t(media.paused ? 'menu.bg.resume' : 'menu.bg.pause'),
      off: () => !animOn(),
      run: () => { media.paused = !media.paused; updateMedia(); },
    },
    {
      text: () => t(!media.soundOk ? 'menu.music.none' : media.sound ? 'menu.music.off' : 'menu.music.on'),
      off: () => !media.soundOk,
      run: () => setMedia('sound', !media.sound),
    },
    { sep: true },
    { text: () => t('menu.bg.next'), off: () => media.walls.length < 2, run: advanceSlide },
    {
      text: () => t('menu.bg.prev'),
      off: () => !media.back.length,
      run: () => showSlide(media.back.pop()),
    },
    { sep: true },
    { text: () => t('menu.hide'), run: hideInterface },
  ];
}

// A card on Runtimes, Watcher or Mods: its own buttons (the menu clicks them, so it never does what a button
// cannot), then Open runtime folder (a runtime's card) and Copy link for each link the card shows.
function cardMenu(node) {
  const buttons = [...node.querySelectorAll('.lab-actions .btn, .row-actions .btn')].filter((b) => !b.hidden);
  const own = buttons.map((b) => ({
    text: () => b.textContent,
    off: () => b.disabled,
    run: () => {
      const before = b.textContent;
      b.click();
      return b.isConnected && b.textContent !== before; // Remove arms: its text now asks for the second click
    },
  }));
  const r = node.dataset.id && runtimeList.find((x) => x.id === node.dataset.id);
  const folder = r && r.installed ? [{ text: () => t('menu.folder'), run: () => act('open_runtime_folder', { id: r.id }) }] : [];
  const copies = buttons.filter((b) => b.dataset.url).map((b) => ({
    text: () => t('menu.copylink', { label: b.textContent }),
    run: () => { if (!copyText(b.dataset.url)) showError(t('co.copy.failed')); },
  }));
  const groups = [own, [...folder, ...copies]].filter((g) => g.length);
  return groups.flatMap((g, i) => (i ? [{ sep: true }, ...g] : g));
}

// The log panel: copy everything or the clicked line, empty the view (the file stays), open the logs folder.
// A selection keeps the browser's own menu (keepsDefaultMenu), so this menu comes on unselected text.
function logMenu(node, e) {
  const rows = () => [...$('log-lines').children];
  const row = e.target instanceof Element ? e.target.closest('#log-lines > div') : null;
  const copy = (text) => { if (!copyText(text)) showError(t('co.copy.failed')); };
  return [
    { text: () => t('menu.log.copyall'), off: () => !rows().length, run: () => copy(rows().map((r) => r.textContent).join('\n')) },
    { text: () => t('menu.log.copyline'), off: () => !row || !row.isConnected, run: () => copy(row.textContent) },
    { sep: true },
    { text: () => t('menu.log.clear'), off: () => !rows().length, run: () => $('log-lines').replaceChildren() },
    { text: () => t('menu.log.open'), run: () => act('open_folder', { which: 'logs' }) },
  ];
}

const MENUS = { runtime: runtimeMenu, 'play-bg': playBackgroundMenu, card: cardMenu, log: logMenu };

function wireMenus() {
  document.addEventListener('contextmenu', (e) => {
    if (keepsDefaultMenu(e.target)) return;
    const node = e.target instanceof Element ? e.target.closest('[data-menu]') : null;
    const make = node && MENUS[node.dataset.menu];
    if (make) openMenu(e.clientX, e.clientY, make(node, e), node);
    else closeMenu(false);
  });
  document.addEventListener('pointerdown', (e) => {
    if (menuBox && !menuBox.contains(e.target)) closeMenu(false);
  }, true);
  document.addEventListener('keydown', menuKey);
  document.addEventListener('scroll', () => closeMenu(false), true);
  window.addEventListener('blur', () => closeMenu(false));
  window.addEventListener('resize', () => closeMenu(false));
  document.addEventListener('kira-language', () => closeMenu(false));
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
  wireMenus();
  wireMods();
  wireCrash();
  Servers.wire();
  dataFolder = DataFolder.mount($('data-folder'), () => act('check_runtimes'));
  fpsSwitch = Fps.mount($('fps-switch'), $('fps-box'));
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
  $('rt-link').addEventListener('click', openLinkBox);
  $('rt-zip').addEventListener('click', () => act('install_zip_runtime', { id: null }));
  $('error-close').addEventListener('click', () => showError(''));
  for (const select of document.querySelectorAll('[data-console]')) {
    select.addEventListener('change', () => chooseConsole(select.value));
  }
  $('pick-game').addEventListener('click', pickGame);
  $('lang-select').addEventListener('change', chooseLanguage);
  $('lang-fix').addEventListener('click', () => openLink(ISSUES));
  document.addEventListener('kira-language', redrawTexts);
  $('open-setup').addEventListener('click', () => invoke('open_setup').catch((e) => showError(String(e))));
  // The setup window closed: show HOME with the game and runtime it chose (and its option switches).
  window.__TAURI__.event.listen('setup-closed', async () => {
    showInfo(await invoke('info'));
    if (dataFolder) dataFolder.refresh();
    loadPlaytime();
    if (fpsSwitch) fpsSwitch.refresh();
    showPage('play');
  }).catch((e) => showError(String(e)));
  $('open-settings').addEventListener('click', () => openSettings(chosen));
  $('set-back').addEventListener('click', leaveSettings);
  $('set-save').addEventListener('click', saveSettings);
  $('set-discard').addEventListener('click', () => {
    set.edits = {};
    set.armed = '';
    Keys.clear();
    drawSetRows();
    showSetState();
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
  $('pc-dxdiag').addEventListener('click', saveDxdiag);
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
  wireWatchActions();
  for (const button of document.querySelectorAll('.side-link')) button.addEventListener('click', () => openLink(button.dataset.url));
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
  loadGameLogo();
  // The texts first: everything drawn below takes them from the chosen language.
  const info = await invoke('info');
  await I18n.use(info.language).catch((e) => console.error(e));
  setSideSmall(localStorage.getItem('kira.side-small') === '1');
  showLanguage();
  startMedia();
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
