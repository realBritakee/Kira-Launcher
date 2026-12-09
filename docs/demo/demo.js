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
  const playtime = {
    on: true,
    sessions: [
      { start: NOW - 6 * DAY, secs: 5400, runtime: 'cnf-amd', label: 'CNF AMD optimized', profile: 'Default' },
      { start: NOW - 3 * DAY, secs: 7500, runtime: 'cnf-amd', label: 'CNF AMD optimized', profile: 'Default' },
      { start: NOW - 2 * DAY, secs: 1800, runtime: 'larp', label: 'LarpCity', profile: 'Default' },
      { start: NOW - DAY - 7200, secs: 11400, runtime: 'cnf-amd', label: 'CNF AMD optimized', profile: 'Default' },
      { start: NOW - 5400, secs: 3900, runtime: 'cnf-amd', label: 'CNF AMD optimized', profile: 'Default' },
    ],
  };

  const wait = (ms) => new Promise((ok) => { setTimeout(ok, ms); });
  const runtime = (id) => state.runtimes.find((r) => r.id === id);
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
    return null;
  }

  function stop() {
    if (!state.run.running) return null;
    Object.assign(state.run, { running: false, exit: 1, stopped: true });
    addLines(['> Stopped: the game ended (code 0).']);
    return null;
  }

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
    return {
      enabled: true,
      summary: {
        total: sorted.reduce((sum, s) => sum + s.secs, 0),
        runtimes,
        profiles: names.map((name) => ({ name, secs: sorted.filter((s) => s.profile === name).reduce((sum, s) => sum + s.secs, 0) })),
        gone: 0,
        recent: sorted.slice(-10).reverse().map((s) => ({
          start: s.start, end: s.start + s.secs, secs: s.secs, label: s.label, profile: s.profile, gone: false,
        })),
      },
    };
  }

  // ---- CNF settings pages, the analyzer and save profiles ----
  function page(id) {
    const p = state.pages[id];
    if (!p) throw `There is no settings page for "${id}".`;
    const r = runtime(id);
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
  function preview(repo) {
    const saved = S.previews[String(repo).toLowerCase()];
    if (!saved) {
      tell(`the real launcher reads the newest release of ${repo} from GitHub now; this demo has the top builds' releases only.`);
      throw '';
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
    async pc_check() {
      await wait(600);
      return copy(S.pc);
    },
    pc_live() {
      state.live = (state.live + 1) % S.lives.length;
      return copy(S.lives[state.live]);
    },
    portwatch() {
      return copy(S.board);
    },
    buildwatch() {
      return copy(S.watch);
    },
    open_link({ url }) {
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
  window.__TAURI__ = { core: { invoke }, window: { getCurrentWindow: () => win } };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', addTag);
  else addTag();
})();
