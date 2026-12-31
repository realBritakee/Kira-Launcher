// Kira Launcher demo for the website: plays the launcher's Rust side in the browser with the sample answers
// of demo-data.js, so the launcher's own page (ui/index.html, app.js, style.css, unchanged) runs on sample
// data. Installs, updates and starts are simulated; nothing is read from or written to the visitor's PC.
// Every command the launcher registers (src/main.rs `generate_handler!`) needs a handler in HANDLERS:
// `cargo test` checks it (main.rs `demo_answers_every_command`).
'use strict';

(() => {
  const S = window.KIRA_DEMO_SAMPLES;
  const copy = (x) => JSON.parse(JSON.stringify(x));
  const HOME = 'C:\\Users\\Player\\AppData\\Local\\kira';
  const GAME_DIR = 'C:\\Games\\Grand Theft Auto VI\\game';
  const state = {
    info: copy(S.info),
    runtimes: copy(S.poll.runtimes),
    update: copy(S.poll.update),
    lines: [],
    run: { running: false, pid: null, exit: null, log: null, name: '' },
    pages: copy(S.pages),
    undo: {},
    analyses: copy(S.analyses),
    saves: copy(S.saves),
    live: 0,
    timers: [],
  };

  // Sample playtime (T1): a few finished sessions; the demo's own starts add none.
  const NOW = Math.floor(Date.now() / 1000);
  const DAY = 86400;
  // VISE (V1): the demo's CNF builds start with it installed; the buttons change this sample state only.
  const vise = { installed: true, on: true };
  // Mods (M2): two sample entries, since Kira's own list starts short; the buttons change this sample state only.
  const DEMO_MODS = [
    { id: 'sample-wheel', name: 'Steering wheel support', author: 'sample', summary: 'Sample entry: a plugin that reads a racing wheel.', repo: 'sample/steering-wheel', kind: 'plugin', tag: 'v1.2.0', size: 184320, files: ['plugins/sample-wheel.asi'] },
    { id: 'sample-hud', name: 'Speedometer script', author: 'sample', summary: 'Sample entry: a Luau script that shows the speed.', repo: 'sample/speedometer', kind: 'script', tag: 'v0.4.1', size: 8192, files: ['scripts/speedometer.luau'] },
  ];
  const mods = { 'sample-hud': { version: 'v0.3.0', enabled: true } };
  const playtime = {
    on: true,
    sessions: [
      { start: NOW - 6 * DAY, secs: 5400, runtime: 'cnf-amd', label: 'LarpCity AMD optimized', profile: 'Default' },
      { start: NOW - 3 * DAY, secs: 7500, runtime: 'cnf-amd', label: 'LarpCity AMD optimized', profile: 'Default' },
      { start: NOW - 2 * DAY, secs: 1800, runtime: 'larp', label: 'LarpCity', profile: 'Default', fps: { avg: 44, low: 27, frame_gen: { on: 2 } } },
      { start: NOW - DAY - 7200, secs: 11400, runtime: 'cnf-amd', label: 'LarpCity AMD optimized', profile: 'Default', fps: { avg: 41, low: 29, frame_gen: 'off' } },
      { start: NOW - 5400, secs: 3900, runtime: 'cnf-amd', label: 'LarpCity AMD optimized', profile: 'Default', fps: { avg: 39, low: 26, frame_gen: 'off' } },
    ],
  };

  const wait = (ms) => new Promise((ok) => { setTimeout(ok, ms); });
  const runtime = (id) => state.runtimes.find((r) => r.id === id);
  function modsView(id) {
    const entries = DEMO_MODS.map((m) => {
      const have = mods[m.id];
      const state = have
        ? { installed: true, version: have.version, enabled: have.enabled, complete: true, missing: [] }
        : { installed: false, version: null, enabled: false, complete: false, missing: [] };
      const to = m.files[0];
      return {
        id: m.id, name: m.name, author: m.author, summary: m.summary, repo: m.repo, asset: '*.zip', kind: m.kind, runtimes: ['cnf', 'cnf-amd'],
        install: [{ from: to.split('/')[1], to }], settings: [], needs_vise: null, can_switch: true, state,
      };
    });
    return {
      folder: `C:\\Users\\you\\AppData\\Local\\kira\\runtimes\\${id}\\bin`,
      vise: vise.installed ? { version: '0.3.2', enabled: vise.on } : null,
      mods: entries,
      untracked: ['plugins/my-own-tweak.asi'],
      error: null,
    };
  }
  const savesNow = () => ({ ...copy(state.saves), did: [], running: state.run.running });

  // ---- demo-only bits on the page: the "Demo" tag and a note for what the real launcher would open ----
  function addTag() {
    const css = document.createElement('style');
    css.textContent = '.demo-tag{position:absolute;top:12px;left:24px;z-index:5;font:700 11px/1 var(--f-ui);'
      + 'letter-spacing:.12em;text-transform:uppercase;color:#16171a;background:var(--accent);padding:5px 8px;'
      + 'border-radius:var(--r-xs)}.demo-note{position:fixed;left:50%;bottom:64px;transform:translateX(-50%);'
      + 'z-index:60;max-width:560px;font:400 13px/1.45 var(--f-ui);color:var(--text);background:var(--panel-2);'
      + 'border:1px solid var(--line-strong);border-left:3px solid var(--accent);border-radius:var(--r-sm);'
      + 'padding:10px 14px}.demo-note[hidden]{display:none}';
    document.head.append(css);
    const tag = document.createElement('span');
    tag.className = 'demo-tag';
    tag.textContent = 'Demo';
    tag.title = 'Sample data: nothing is installed, downloaded or started on this PC';
    document.querySelector('.top').append(tag);
    const note = document.createElement('p');
    note.className = 'demo-note';
    note.id = 'demo-note';
    note.setAttribute('role', 'status');
    note.hidden = true;
    document.body.append(note);
  }

  let noteTimer = null;
  function tell(text) {
    const note = document.getElementById('demo-note');
    if (!note) return;
    note.textContent = `Demo: ${text}`;
    note.hidden = false;
    clearTimeout(noteTimer);
    noteTimer = setTimeout(() => { note.hidden = true; }, 5000);
  }

  // ---- runtimes: install, update and remove run their phases as the real ones do ----
  function later(ms, step) {
    state.timers.push(setTimeout(step, ms));
  }

  function finishInstall(r, tag) {
    Object.assign(r, { phase: 'checked', installed: tag, update: false, done: 0, total: 0, note: null });
    r.folder = `${HOME}\\runtimes\\${r.id}`;
    if (r.added && !r.guess) r.guess = `"${r.exe_name}" run "{game}" --console {console} --execute`;
  }

  // Download (about 4 seconds), then "Checking and installing" (1 second), then installed.
  function simulateInstall(r, tag, size) {
    Object.assign(r, { phase: 'downloading', done: 0, total: size, note: null });
    const steps = 16;
    for (let i = 1; i <= steps; i += 1) later(250 * i, () => { r.done = Math.round((size * i) / steps); });
    later(250 * steps + 50, () => { Object.assign(r, { phase: 'installing', note: null }); });
    later(250 * steps + 1200, () => finishInstall(r, tag));
  }

  function busyRuntime() {
    return state.runtimes.some((r) => ['downloading', 'installing', 'checking'].includes(r.phase));
  }

  function runtimeFree() {
    if (state.run.running) throw 'Stop the game first: it is running.';
    if (busyRuntime()) throw 'A runtime is being installed.';
  }

  function needRuntime(id) {
    const r = runtime(id);
    if (!r) throw `There is no runtime "${id}".`;
    return r;
  }

  // ---- Settings > Keys: a sample key file per runtime ----
  // Codes are Windows key codes, as keys.js takes them.
  const sampleKeys = () => ({
    rows: [
      ['MoveUp', [87]], ['MoveDown', [83]], ['MoveLeft', [65]], ['MoveRight', [68]], ['RT', [1]], ['LT', [2]],
      ['A', [16, 13]], ['B', [82, 8]], ['X', [32]], ['Y', [70]], ['LB', [9]], ['RB', [81]], ['LS', [17]],
      ['RS', [4]], ['Menu', [27]], ['View', [86]], ['DpadUp', [38]], ['DpadDown', [40]], ['DpadLeft', [37]],
      ['DpadRight', [39]],
    ].map(([action, keys]) => ({ action, keys, single: false })),
    settings: [{ name: 'Sensitivity', value: '0.135' }],
  });
  // LarpCity's and ReVIctory's files name actions, not only controller buttons.
  const actionKeys = (list, settings) => ({ rows: list.map(([action, keys]) => ({ action, keys, single: false })), settings });
  const ownKeys = {
    larp: () => actionKeys([
      ['move_up', [87]], ['move_down', [83]], ['move_left', [65]], ['move_right', [68]], ['walk', [71]],
      ['sprint', [32]], ['jump', [66]], ['crouch', [16]], ['reload', [17]], ['enter_vehicle', [70, 69]],
      ['weapon_wheel', [9]], ['cover', [81, 4]],
    ], [{ name: 'Sensitivity', value: '1.00' }, { name: 'InvertY', value: '0' }]),
    revictory: () => actionKeys([
      ['forward', [87]], ['back', [83]], ['left', [65]], ['right', [68]], ['shoot', [1]], ['aim', [2]],
      ['sprint', [16, 13]], ['jump', [32, 88]], ['crouch', [17]], ['enter_vehicle', [70]], ['reload', [82, 8]],
      ['cover', [81]], ['weapon_wheel', [9]],
    ], []),
  };
  // LarpCity Neo reads LarpCity's file.
  ownKeys['larp-neo'] = ownKeys.larp;
  const KEY_FILES = {
    darner: '%LOCALAPPDATA%\\darner\\bindings.ini',
    revictory: '%LOCALAPPDATA%\\revictory\\bindings.txt',
    larp: `${HOME}\\runtimes\\larp\\controls.ini`,
  };
  // The letters and digits, as the launcher gets them from the player's keyboard.
  const KEY_CHARS = Object.fromEntries([...'0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ'].map((c) => [c.charCodeAt(0), c]));
  const keyFiles = {};
  const keyUndo = {};

  function keysPage(id) {
    const file = keyFiles[id] || (keyFiles[id] = (ownKeys[id] || sampleKeys)());
    return copy({
      installed: true, exists: true, wheel: !['cnf-amd', 'larp', 'larp-neo'].includes(id), refused: [], chars: KEY_CHARS,
      format: ownKeys[id] ? id.replace('-neo', '') : 'pad', lowest: id.startsWith('larp') ? 0.05 : 0.001,
      file: KEY_FILES[id] || `${HOME}\\runtimes\\${id}\\${id === 'larp-neo' ? 'controls' : 'bindings'}.ini`,
      rows: file.rows, settings: file.settings, undo: !!keyUndo[id],
    });
  }

  function saveKeys(id, changes, settings) {
    keysPage(id);
    keyUndo[id] = copy(keyFiles[id]);
    for (const c of changes) keyFiles[id].rows.find((r) => r.action === c.action).keys = c.keys;
    for (const s of settings) keyFiles[id].settings.find((x) => x.name === s.name).value = s.value;
    return keysPage(id);
  }

  // ---- PLAY: a sample run with log lines; "the game" runs until Stop ----
  function addLines(lines) {
    state.lines.push(...lines);
  }

  const PROGRAMS = { darner: 'darner.exe', revictory: 'victory.exe', larp: 'larp.exe' };

  function startLines(r) {
    const consoleId = state.info.console;
    const game = `${GAME_DIR}\\game_scarlett_master.exe`;
    const command = r.added
      ? r.start.split('{game}').join(game).split('{game_dir}').join(GAME_DIR).split('{console}').join(consoleId)
      : `${HOME}\\runtimes\\${r.id}\\${PROGRAMS[r.id] || 'bin\\larp.exe'} run "${game}" --console ${consoleId}`;
    return [
      `> ${command}`,
      `${r.name} ${r.installed} starting`,
      `game: ${GAME_DIR}\\game_scarlett_master.exe`,
      `console: Xbox ${consoleId === 'series-s' ? 'Series S' : 'Series X'}`,
    ];
  }

  function play() {
    const id = state.info.runtime;
    const r = needRuntime(id);
    if (state.run.running) throw 'The game is already running.';
    if (!r.installed) throw `${r.name} is not installed.`;
    if (r.added && !r.start) throw 'Save its start command on the Runtimes page first.';
    Object.assign(state.run, { running: true, pid: 4242, exit: null, stopped: false, name: r.name, log: `${HOME}\\logs\\${id}-demo.log (sample)` });
    addLines(startLines(r));
    if (!r.added) later(900, () => addLines(['shader cache: 155 replacements read, 0 refused', 'title mapped, save folder found']));
    later(1800, () => addLines(['Demo: the game would start now. This page runs on sample data, nothing starts on your PC.']));
    const after = [];
    if (state.info.console_window) after.push('open a small console window with these lines');
    if (state.info.hide_while_playing) after.push('go to the tray and come back when the game ends');
    if (after.length) tell(`the real launcher would ${after.join(' and ')} now.`);
    return null;
  }

  function stop() {
    if (!state.run.running) return null;
    Object.assign(state.run, { running: false, exit: 1, stopped: true });
    addLines(['> Stopped: the game ended (code 0).']);
    return null;
  }

  // The Crash page's sample data: a few of the real table's codes (Microsoft's NTSTATUS and DXGI lists) and the problem list.
  const CRASH_CODES = {
    3221225477: ['STATUS_ACCESS_VIOLATION', 'The game used memory it must not touch. Most often the graphics driver or a shader is behind it.', 'Update the graphics driver (Stats > PC check). On a Radeon card keep "AMD crash fix" on default in the build\'s settings. Then try "Without mods" on PLAY.'],
    3221225781: ['STATUS_DLL_NOT_FOUND', 'A file the game needs was not found next to it.', 'Remove the build on the Runtimes page and install it again. An antivirus can also take a file out: look at its history.'],
    2289696773: ['DXGI_ERROR_DEVICE_REMOVED', 'Windows lost the graphics card while the game ran: the card was removed or its driver was reset or updated.', 'On a Radeon card keep "AMD crash fix" on default in the build\'s settings and update the graphics driver. Lower the graphics settings if it comes back.'],
  };
  const crashMeaning = (code) => {
    const known = CRASH_CODES[code];
    return { code, hex: `0x${code.toString(16).toUpperCase().padStart(8, '0')}`, name: known ? known[0] : null, meaning: known ? known[1] : null, fix: known ? known[2] : null };
  };
  const crashSample = (ago, run, code, log) => ({ at: Math.floor(Date.now() / 1000) - ago, run, ...crashMeaning(code), log });
  const CRASH_PROBLEMS = [
    { title: 'Crash on a Radeon card', signs: 'The game ends on entering the world, in a cutscene or in the gun shop; the code is often 0x887A0005 (device removed) or 0xC0000005.', fix: 'Keep "AMD crash fix (heap first lane)" on default in the build\'s settings; "Analyze" there names what to change.', page: 'cnfset', page_name: 'CNF settings' },
    { title: 'CNF Original closes on a Radeon card', signs: 'It stops while the AMD driver prepares the shaders.', fix: 'CNF Original is for NVIDIA cards. On a Radeon card use LarpCity AMD optimized.', page: 'runtimes', page_name: 'Runtimes' },
    { title: 'Crash after installing a mod', signs: 'The game ran before the mod and ends now, or does not reach the menu.', fix: 'Press "Without mods" on PLAY to check. If it runs, turn the newest mod off on the Mods page.', page: 'mods', page_name: 'Mods' },
    { title: 'Out of memory in long sessions', signs: 'The game ends after a while, often with 0xC0000017.', fix: 'Give Windows a pagefile of 32 GB or more; the PC details show the one you have.', page: 'stats', page_name: 'Stats' },
    { title: 'The game does not start or ends at once', signs: 'The log stays short or empty.', fix: 'Read the PC check: Resizable BAR, graphics driver, free space and the game on an SSD. Reinstall the build if a file is named missing.', page: 'stats', page_name: 'Stats' },
  ];
  const crashes = [crashSample(3 * 3600, 'LarpCity AMD optimized', 3221225477, 'play.log'), crashSample(30 * 3600, 'LarpCity AMD optimized', 2289696773, 'play.log')];

  // Measuring fps (SS): nothing is downloaded or changed in the demo.
  const fps = { on: false, downloaded: false, member: false };

  // What the launcher's playtime_summary answers, worked out from the sample sessions.
  function playtimeNow() {
    if (!playtime.on) return { enabled: false, summary: null };
    const sorted = playtime.sessions.slice().sort((a, b) => a.start - b.start);
    const names = ((state.saves && state.saves.profiles) || []).map((p) => p.name);
    const runtimes = [];
    for (const s of sorted) {
      let r = runtimes.find((x) => x.id === s.runtime);
      if (!r) runtimes.push(r = { id: s.runtime, label: s.label, secs: 0, sessions: 0, last_secs: 0, last_end: 0 });
      Object.assign(r, { secs: r.secs + s.secs, sessions: r.sessions + 1, last_secs: s.secs, last_end: s.start + s.secs });
    }
    runtimes.sort((a, b) => b.secs - a.secs);
    // As the launcher: a mean weighted by length. The samples have one kind of frame generation per build.
    for (const r of runtimes) {
      const measured = sorted.filter((s) => s.runtime === r.id && s.fps);
      const secs = measured.reduce((sum, s) => sum + s.secs, 0);
      const mean = (key) => measured.reduce((sum, s) => sum + s.fps[key] * s.secs, 0) / secs;
      r.fps = secs ? [{ avg: mean('avg'), low: mean('low'), frame_gen: measured[0].fps.frame_gen }] : [];
    }
    return {
      enabled: true,
      summary: {
        total: sorted.reduce((sum, s) => sum + s.secs, 0),
        runtimes,
        profiles: names.map((name) => ({ name, secs: sorted.filter((s) => s.profile === name).reduce((sum, s) => sum + s.secs, 0) })),
        gone: 0,
        recent: sorted.slice(-10).reverse().map((s) => ({
          start: s.start, end: s.start + s.secs, secs: s.secs, label: s.label, profile: s.profile, gone: false, fps: s.fps,
        })),
      },
    };
  }

  // ---- CNF settings pages, the analyzer and save profiles ----
  function page(id) {
    const p = state.pages[id];
    const r = runtime(id);
    // Darner's page needs a settings.ini the demo has none of: it shows the "start the game once" note.
    if (!p && id === 'darner') return { rows: [], installed: !!(r && r.installed), profile: state.saves.current, undo: false };
    if (!p) throw `There is no settings page for "${id}".`;
    return { ...copy(p), installed: !!(r && r.installed), profile: state.saves.current, undo: !!state.undo[id] };
  }

  function applyChanges(id, changes) {
    const p = state.pages[id];
    for (const c of changes) {
      const row = p.rows.find((x) => x.file === c.file && x.key === c.key);
      if (!row) throw `There is no setting ${c.key}.`;
      row.value = String(c.value);
    }
  }

  function saveSettings(id, changes) {
    if (state.run.running) throw 'Stop the game first: it writes these settings itself while it runs.';
    state.undo[id] = copy(state.pages[id]);
    applyChanges(id, changes);
    return page(id);
  }

  function analysis(id) {
    const a = state.analyses[id];
    if (!a) throw `There is nothing to analyze for "${id}".`;
    const out = copy(a);
    for (const s of out.rows) {
      const row = state.pages[id].rows.find((x) => x.file === s.file && x.key === s.key);
      if (row) s.now = row.value;
      if (s.kind === 'change' && s.now === s.suggested) s.kind = 'right';
    }
    return out;
  }

  function profile(name) {
    return state.saves.profiles.find((p) => p.name.toLowerCase() === String(name).toLowerCase());
  }

  function freeName(name) {
    const clean = String(name || '').trim();
    if (!clean) throw 'Give the profile a name.';
    if (/[\\/:*?"<>|]/.test(clean)) throw 'A profile name cannot contain \\ / : * ? " < > |.';
    if (profile(clean)) throw `There is a profile "${clean}" already.`;
    return clean;
  }

  function saveProfilesFree() {
    if (state.run.running) throw 'The game is running and saves into the profile in use: profiles cannot change until it ends.';
  }

  function addProfile(name, from) {
    const base = from || { files: 0, bytes: 0, changed: null };
    state.saves.profiles.push({ name, default: false, analyzer: false, files: base.files, bytes: base.bytes, changed: base.changed });
  }

  function loadZip(file, replace) {
    saveProfilesFree();
    const zip = state.saves.zips.find((z) => z.file === file);
    if (!zip) throw `There is no ${file} in the library.`;
    const old = profile(zip.name);
    if (old && !replace) throw `There is a profile "${zip.name}" already.`;
    if (old) Object.assign(old, { files: 3, bytes: zip.bytes, changed: zip.changed });
    else addProfile(zip.name, { files: 3, bytes: zip.bytes, changed: zip.changed });
    return savesNow();
  }

  function zipOf(name, replace) {
    saveProfilesFree();
    const p = profile(name);
    if (!p || !p.files) throw `"${name}" has no saves to zip.`;
    const file = `${p.name}.zip`;
    const old = state.saves.zips.find((z) => z.file.toLowerCase() === file.toLowerCase());
    if (old && !replace) throw `${file} is in the library already.`;
    const entry = { file, name: p.name, bytes: Math.round(p.bytes * 0.6), changed: Math.floor(Date.now() / 1000) };
    if (old) Object.assign(old, entry);
    else state.saves.zips.push(entry);
    return savesNow();
  }

  function applyAnalysis(id, changes) {
    if (state.run.running) throw 'Stop the game first: it writes these settings itself while it runs.';
    if (!profile('Analyzer')) {
      const from = profile(state.saves.current);
      state.saves.profiles.push({ ...copy(from), name: 'Analyzer', default: false, analyzer: true });
    }
    state.saves.current = 'Analyzer';
    state.undo[id] = copy(state.pages[id]);
    applyChanges(id, changes);
    return page(id);
  }

  // ---- added builds (R1): a Watcher card's "Install" ----
  // The release GitHub showed for the top Watcher cards on the sample day (or the launcher's refusal);
  // other cards say what the real launcher would do. An empty error text shows no red banner.
  // A larp fork without a release, so that the link field can show the warning before a build from source.
  const SOURCE_ONLY = {
    id: 'pkmnplatin-vodka-amd', repo: 'PKMNPlatin/vodka-amd', tag: '', published: '', test: false, files: [], picked: null,
    no_download: true,
    source: { commit: 'a2871ae', date: '2026-12-12T12:00:00Z', need_gb: 8, fault: 'Frame generation is broken in this build: leave it off.' },
  };

  function preview(repo) {
    if (String(repo).toLowerCase() === 'pkmnplatin/vodka-amd') return copy(SOURCE_ONLY);
    const saved = S.previews[String(repo).toLowerCase()];
    if (!saved) {
      tell(`the real launcher reads the newest release of ${repo} from GitHub now; this demo has the top builds' releases only.`);
      throw '';
    }
    if ('err' in saved && /has no release with a Windows download/.test(saved.err)) {
      return { id: String(repo).toLowerCase().replace('/', '-'), repo, tag: '', published: '', test: false, files: [], picked: null, no_download: true };
    }
    if ('err' in saved) throw saved.err;
    return copy(saved.ok);
  }

  function addBuild(repo, name, asset) {
    runtimeFree();
    const p = preview(repo);
    const file = p.files.find((f) => f.name === asset) || p.files[0];
    const program = file.name.toLowerCase().endsWith('.exe') ? file.name : `${repo.split('/')[1]}.exe`;
    const r = {
      ...copy(S.poll.runtimes[0]), id: p.id, name: name || repo, page: `github.com/${repo}/releases`, folder: null,
      installed: null, release: { tag: p.tag, published: p.published, url: '', size: file.size, digest: null, name: file.name },
      links: [], builds: false, added: true, repo, start: null, guess: null, exe_name: program,
    };
    state.runtimes.push(r);
    simulateInstall(r, p.tag, file.size);
    return p.id;
  }

  // ---- the launcher's own update (Settings > Updates): this copy has the newest release ----
  function checkUpdate() {
    Object.assign(state.update, { phase: 'checking' });
    later(900, () => Object.assign(state.update, { phase: 'checked' }));
    return null;
  }

  function poll(since) {
    const from = Math.min(Math.max(0, Number(since) || 0), state.lines.length);
    const r = state.run;
    return {
      lines: state.lines.slice(from), next: state.lines.length, running: r.running, pid: r.pid, exit: r.exit, stopped: !!r.stopped,
      log: r.log, run_name: r.name, update: copy(state.update), runtimes: copy(state.runtimes),
    };
  }

  function openLink(url) {
    if (!/^https:\/\/[^\s]+$/.test(String(url))) throw 'Only https links open.';
    window.open(url, '_blank', 'noopener');
    return null;
  }

  const FOLDERS = { saves: 'the game\'s saves folder', logs: 'Kira\'s logs folder', presets: 'the presets file' };

  // One handler per command of src/main.rs, in its order. A thrown string is the command's error text.
  const HANDLERS = {
    info() {
      return copy(state.info);
    },
    set_language({ code }) {
      if (code !== 'en') throw 'The demo shows English only. Kira itself switches to this language at once.';
      return null;
    },
    set_preset({ id }) {
      if (!state.info.presets.some((p) => p.id === id)) throw `There is no preset "${id}".`;
      state.info.preset = id;
      return null;
    },
    set_runtime({ id }) {
      needRuntime(id);
      state.info.runtime = id;
      return null;
    },
    set_console({ id }) {
      if (!['series-x', 'series-s'].includes(id)) throw `There is no console "${id}".`;
      state.info.console = id;
      return null;
    },
    check_runtimes() {
      if (busyRuntime()) throw 'A runtime is being installed.';
      const feeds = state.runtimes.filter((r) => r.feed || r.added);
      for (const r of feeds) r.phase = 'checking';
      later(800, () => { for (const r of feeds) if (r.phase === 'checking') r.phase = 'checked'; });
      return null;
    },
    set_runtime_build({ id, build }) {
      const r = needRuntime(id);
      if (!['auto', 'nvidia', 'amd'].includes(build)) throw `There is no build "${build}".`;
      r.build = build;
      r.picked = build === 'auto' ? r.auto : build;
      return null;
    },
    set_test_releases({ id, on }) {
      needRuntime(id).test_releases = !!on;
      return null;
    },
    install_runtime({ id }) {
      runtimeFree();
      const r = needRuntime(id);
      if (!r.release) throw `${r.name} has no release to install.`;
      simulateInstall(r, r.release.tag, r.release.size);
      return null;
    },
    install_runtime_file({ id }) {
      runtimeFree();
      const r = needRuntime(id);
      tell("Kira would ask for the author's src.zip and build it (5-15 minutes the first time); the demo skips that.");
      Object.assign(r, { phase: 'installing', note: 'Building CNF Original: 312 of 540 parts' });
      later(1500, () => finishInstall(r, r.installed || 'cnf-2026-12-07'));
      return true;
    },
    install_zip_runtime() {
      runtimeFree();
      tell('Kira would ask for a runtime zip, show what it found in it and install it; the demo skips that.');
      return false;
    },
    remove_runtime({ id }) {
      runtimeFree();
      const r = needRuntime(id);
      if (r.added) state.runtimes = state.runtimes.filter((x) => x.id !== id);
      else Object.assign(r, { installed: null, update: false, folder: null, phase: 'checked' });
      return null;
    },
    async add_preview({ repo }) {
      await wait(500);
      return preview(repo);
    },
    async add_link_preview({ link }) {
      await wait(500);
      const found = /^\s*(?:https?:\/\/)?(?:www\.)?(?:github\.com\/)?([\w-]+\/[\w.-]+?)(?:\.git)?\/?\s*$/i.exec(String(link));
      if (!found) throw `"${String(link).trim()}" is no GitHub repository.`;
      return preview(found[1]);
    },
    build_fork() {
      throw 'The demo cannot build from source: that happens in the real launcher.';
    },
    add_build({ repo, name, asset }) {
      return addBuild(repo, name, asset);
    },
    save_start({ id, line }) {
      const r = needRuntime(id);
      if (!r.added) throw `${r.name} starts by itself.`;
      if (!String(line).trim()) throw 'The start command is empty.';
      r.start = String(line).trim();
      return null;
    },
    set_own_launcher({ id, on }) {
      const r = needRuntime(id);
      if (!r.added) throw `${r.name} starts by itself.`;
      r.own_launcher = Boolean(on);
      return null;
    },
    cnf_settings({ id }) {
      return page(id);
    },
    save_cnf_settings({ id, changes }) {
      return saveSettings(id, changes);
    },
    undo_cnf_settings({ id }) {
      if (!state.undo[id]) throw 'There is no earlier save to go back to.';
      state.pages[id] = state.undo[id];
      delete state.undo[id];
      return page(id);
    },
    keys_page({ id }) {
      return keysPage(id);
    },
    save_keys({ id, changes, settings }) {
      return saveKeys(id, changes, settings);
    },
    undo_keys({ id }) {
      if (!keyUndo[id]) throw 'There is no earlier save to go back to.';
      keyFiles[id] = keyUndo[id];
      delete keyUndo[id];
      return keysPage(id);
    },
    async analyze_cnf_settings({ id }) {
      await wait(700);
      return analysis(id);
    },
    apply_analysis({ id, changes }) {
      return applyAnalysis(id, changes);
    },
    save_profiles() {
      return savesNow();
    },
    set_profile({ name }) {
      saveProfilesFree();
      const p = profile(name);
      if (!p) throw `There is no profile "${name}".`;
      state.saves.current = p.name;
      return savesNow();
    },
    new_profile({ name }) {
      saveProfilesFree();
      addProfile(freeName(name));
      return savesNow();
    },
    copy_profile({ from, to }) {
      saveProfilesFree();
      const p = profile(from);
      if (!p) throw `There is no profile "${from}".`;
      addProfile(freeName(to), p);
      return savesNow();
    },
    rename_profile({ from, to }) {
      saveProfilesFree();
      const p = profile(from);
      if (!p) throw `There is no profile "${from}".`;
      if (p.default) throw 'Default cannot be renamed.';
      const name = freeName(to);
      if (state.saves.current === p.name) state.saves.current = name;
      p.name = name;
      return savesNow();
    },
    delete_profile({ name }) {
      saveProfilesFree();
      const p = profile(name);
      if (!p) throw `There is no profile "${name}".`;
      if (p.default) throw 'Default cannot be deleted.';
      state.saves.profiles = state.saves.profiles.filter((x) => x !== p);
      if (state.saves.current === p.name) state.saves.current = 'Default';
      return savesNow();
    },
    open_profile({ name }) {
      tell(`Kira would open the folder of the profile "${name}" in Explorer.`);
      return null;
    },
    pick_library() {
      tell('Kira would ask for the folder that holds your save zips.');
      return savesNow();
    },
    open_library() {
      tell('Kira would open the save library folder in Explorer.');
      return null;
    },
    load_save_zip({ file, replace }) {
      return loadZip(file, replace);
    },
    save_to_library({ name, replace }) {
      return zipOf(name, replace);
    },
    runtime_icon() {
      throw 'No program icons in the demo.';
    },
    find_games() {
      return [{ exe: 'C:\\Games\\Grand Theft Auto VI\\game\\game_scarlett_master.exe', version: '1.0.2.1', note: null }];
    },
    check_game({ path }) {
      return { exe: path, version: '1.0.2.1', note: null };
    },
    set_game({ path }) {
      return { exe: path, version: '1.0.2.1', note: null };
    },
    choose_game() {
      tell('Kira would ask for the game\'s folder or program.');
      return null;
    },
    open_setup() {
      tell('Kira would open its setup window: game, PC, runtime and options.');
      return null;
    },
    setup_done() {
      return null;
    },
    runtime_states() {
      return copy(state.runtimes);
    },
    choose_data_folder() {
      return 'D:\\Kira';
    },
    data_move_plan({ target }) {
      return {
        from: 'C:\\Users\\you\\AppData\\Local\\kira',
        to: target,
        entries: ['cache', 'runtimes'],
        files: 1240,
        bytes: 5905580032,
        same_drive: false,
        back: false,
        free: 214748364800,
      };
    },
    move_data() {
      tell('Kira would copy its data to the new folder, check the copy and remove the old one.');
      return null;
    },
    data_move_state() {
      return {
        phase: 'idle',
        done: 0,
        total: 0,
        error: null,
        left: [],
        folder: 'C:\\Users\\you\\AppData\\Local\\kira',
        default_folder: 'C:\\Users\\you\\AppData\\Local\\kira',
      };
    },
    pick_game() {
      tell('Kira would ask for the game\'s program (game_scarlett_master.exe).');
      return null;
    },
    pick_sound() {
      tell('Kira would ask for a music file for the PLAY page.');
      return null;
    },
    own_sound_name() {
      return null;
    },
    own_sound() {
      return [];
    },
    clear_sound() {
      return null;
    },
    build_tools_size() {
      return 0;
    },
    remove_build_tools() {
      return 0;
    },
    open_folder({ which }) {
      tell(`Kira would open ${FOLDERS[which] || 'that folder'} in Explorer.`);
      return null;
    },
    open_runtime_folder() {
      tell('Kira would open the runtime folder in Explorer.');
      return null;
    },
    async pc_check() {
      await wait(600);
      return copy(S.pc);
    },
    pc_live() {
      state.live = (state.live + 1) % S.lives.length;
      return copy(S.lives[state.live]);
    },
    save_dxdiag() {
      // The real launcher asks where to save and writes a short DxDiag.txt; the demo writes no files.
      throw new Error('the demo saves no files');
    },
    portwatch() {
      return copy(S.board);
    },
    buildwatch() {
      return copy(S.watch);
    },
    servers() {
      // Sample servers: the website asks AmericasM for nothing.
      const server = (digit, name, desc, tags, players, max, whitelist) => ({ id: `cta:${digit.repeat(32)}`, name, desc, tags, players, max, whitelist });
      return {
        fetched: Math.floor(Date.now() / 1000), note: null, installed: true,
        servers: [
          server('1', 'Sample Roleplay', 'Sample entry: jobs, vehicles and voice chat.', ['rp', 'english'], 42, 128, false),
          server('2', 'Sample Freeroam', 'Sample entry: drive around together.', ['freeroam', 'cross-play'], 7, 64, false),
          server('3', 'Sample Crew', 'Sample entry: a server for invited players.', ['rp', 'deutsch'], 0, 32, true),
        ],
      };
    },
    join_server() {
      throw new Error('the demo joins no server');
    },
    open_link({ url }) {
      return openLink(url);
    },
    changelog() {
      // The real window reads GitHub's release list; the demo has no such window (see open_changelog).
      return { entries: [], note: null, limited_until: null, roadmap: '' };
    },
    update_feed() {
      // The real feed adds Kira's releases from GitHub; the demo shows PortWatch's news only.
      return S.board.news.slice(0, 6).map((n) => ({ kind: 'news', id: n.id, date: n.date, tag: n.category, title: n.title, line: '' }));
    },
    open_changelog() {
      // The real launcher opens its "What's new" window; here the same notes open on GitHub.
      return openLink('https://github.com/realBritakee/Kira-Launcher/releases');
    },
    open_release({ url }) {
      return openLink(url);
    },
    check_update() {
      return checkUpdate();
    },
    install_update() {
      tell('this copy has the newest release; the real launcher downloads and checks it here.');
      return null;
    },
    playtime_summary() {
      return playtimeNow();
    },
    set_playtime({ on }) {
      playtime.on = !!on;
      return null;
    },
    fps_state() {
      return { on: fps.on, playtime: playtime.on, downloaded: fps.downloaded, member: fps.member, active: fps.member };
    },
    set_measure_fps({ on }) {
      fps.on = !!on;
      return null;
    },
    download_presentmon() {
      fps.downloaded = true;
      return null;
    },
    set_fps_permission({ allow }) {
      fps.member = !!allow;
      return null;
    },
    set_hide_while_playing({ on }) {
      state.info.hide_while_playing = !!on;
      return null;
    },
    set_whats_new_after_update({ on }) {
      state.info.whats_new_after_update = !!on;
      return null;
    },
    set_console_window({ on }) {
      state.info.console_window = !!on;
      return null;
    },
    console_lines({ since }) {
      const from = Math.min(Math.max(0, Number(since) || 0), state.lines.length);
      const r = state.run;
      return { lines: state.lines.slice(from), next: state.lines.length, running: !!r.running, run_name: r.name || '', log: r.log || null };
    },
    show_kira() {
      return null;
    },
    crash_info() {
      return { last: crashes[0], recent: crashes, problems: CRASH_PROBLEMS };
    },
    crash_lookup({ code }) {
      const text = String(code).trim();
      if (!text) throw 'Type an exit code first.';
      const hexForm = /^0x[0-9a-f]+$/i.test(text) ? parseInt(text.slice(2), 16) : null;
      const value = hexForm !== null ? hexForm : /^\d+$/.test(text) ? Number(text) : /^-\d+$/.test(text) ? Number(text) + 2 ** 32 : null;
      if (value === null || !Number.isInteger(value) || value < 0 || value > 0xFFFFFFFF) {
        throw `"${text}" is not an exit code. Write it as 3221225477 or 0xC0000005.`;
      }
      return crashMeaning(value);
    },
    crash_report() {
      const last = crashes[0];
      return [
        'Kira Launcher (demo)',
        `Build: ${last.run}`,
        `Last crash: ${last.run} ended with code ${last.code} (${last.hex}), ${last.name}`,
        'VISE 0.3.2, on',
        'Mods: none installed by Kira',
        '',
        'PC',
        'Sample PC: this demo reads nothing from your computer.',
        '',
        'Last 3 log lines',
        ...state.lines.slice(-3),
      ].join('\n');
    },
    vise_info({ runtime }) {
      const installed = vise.installed ? { version: '0.3.2', enabled: vise.on } : null;
      return { folder: `C:\\Users\\you\\AppData\\Local\\kira\\runtimes\\${runtime}\\bin`, installed };
    },
    vise_newest() {
      return { version: '0.3.2', size: 3768827, error: null, limited_until: null };
    },
    async install_vise() {
      await wait(800);
      vise.installed = true;
      vise.on = true;
      return { version: '0.3.2', enabled: true };
    },
    remove_vise() {
      vise.installed = false;
      return [];
    },
    vise_log() {
      return { found: true, matched: true, plugins: ['vise-menu.asi', 'vise-luau.asi', 'vise-mnk.asi'], problem: null };
    },
    set_vise({ on }) {
      vise.on = !!on;
      return null;
    },
    open_vise_folder({ which }) {
      tell(`Kira would open VISE's ${which} folder in Explorer.`);
      return null;
    },
    mods_list({ runtime }) {
      return modsView(runtime);
    },
    mods_newest() {
      return {
        found: DEMO_MODS.map((m) => ({ id: m.id, tag: m.tag, size: m.size, update: !!mods[m.id] && mods[m.id].version !== m.tag, error: null })),
        limited_until: null,
      };
    },
    async install_mod({ id }) {
      await wait(900);
      const m = DEMO_MODS.find((x) => x.id === id);
      mods[id] = { version: m.tag, enabled: true };
      tell('this copy has no PC to write to; the real launcher downloads the release, checks it and writes its files into VISE\'s folders.');
      return { state: { installed: true, version: m.tag, enabled: true, complete: true, missing: [] }, kept: [] };
    },
    set_mod({ id, on }) {
      mods[id].enabled = !!on;
      return null;
    },
    remove_mod({ id }) {
      delete mods[id];
      return [];
    },
    play_without_mods() {
      return play();
    },
    play() {
      return play();
    },
    stop() {
      return stop();
    },
    poll({ since }) {
      return poll(since);
    },
  };

  async function invoke(command, args) {
    const handler = HANDLERS[command];
    if (!handler) throw `Command ${command} not found`;
    // poll answers at once, as Rust does: two polls in flight would both get the same new log lines.
    if (command !== 'poll') await wait(40);
    return handler(args || {});
  }

  // The window buttons: the website's frame (when there is one) closes or enlarges the demo.
  function tellFrame(what) {
    if (window.parent !== window) window.parent.postMessage({ kiraDemo: what }, '*');
  }

  const win = { minimize: () => tellFrame('close'), toggleMaximize: () => tellFrame('large'), close: () => tellFrame('close') };
  // No second windows in the demo, so no window ever sends an event.
  const event = { listen: async () => () => {} };
  window.__TAURI__ = { core: { invoke }, window: { getCurrentWindow: () => win }, event };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', addTag);
  else addTag();
})();
