'use strict';
// The "Keys" section of a runtime's Settings page (KB): one row per action of its key file with the keys
// that drive it, the file's mouse settings, and recording a key by pressing it. Reading and
// writing the runtime's key file is src/keys.rs; the page's Save, Discard and Undo belong to app.js.

const Keys = (() => {
  const invoke = window.__TAURI__.core.invoke;
  // The key file's names with their text; a name not listed here shows as the file writes it.
  const ACTIONS = {
    MoveUp: 'keys.a.forward', MoveDown: 'keys.a.back', MoveLeft: 'keys.a.left', MoveRight: 'keys.a.right',
    RT: 'keys.a.rt', LT: 'keys.a.lt', A: 'keys.a.a', B: 'keys.a.b', X: 'keys.a.x', Y: 'keys.a.y',
    LB: 'keys.a.lb', RB: 'keys.a.rb', LS: 'keys.a.ls', RS: 'keys.a.rs', Menu: 'keys.a.menu', View: 'keys.a.view',
    DpadUp: 'keys.a.dup', DpadDown: 'keys.a.ddown', DpadLeft: 'keys.a.dleft', DpadRight: 'keys.a.dright',
    LookUp: 'keys.a.lookup', LookDown: 'keys.a.lookdown', LookLeft: 'keys.a.lookleft', LookRight: 'keys.a.lookright',
    Sprint: 'keys.a.sprint', Focus: 'keys.a.focus', Handbrake: 'keys.a.handbrake',
    AircraftYawLeft: 'keys.a.yawleft', AircraftYawRight: 'keys.a.yawright', Headlights: 'keys.a.headlights',
    QuickThrow: 'keys.a.throw', SwitchShoulder: 'keys.a.shoulder', Dive: 'keys.a.dive',
    VehicleAim: 'keys.a.vehicleaim', RightStickMouse: 'keys.a.stickmouse',
  };
  // LarpCity names its actions after the controller's buttons (`sprint` is A, `jump` is X).
  const LARP = {
    move_up: 'keys.a.forward', move_down: 'keys.a.back', move_left: 'keys.a.left', move_right: 'keys.a.right',
    walk: 'keys.a.walk', right_stick_up: 'keys.a.lookup', right_stick_down: 'keys.a.lookdown',
    right_stick_left: 'keys.a.lookleft', right_stick_right: 'keys.a.lookright', shoot_key: 'keys.a.rt',
    aim_key: 'keys.a.lt', sprint: 'keys.a.a', confirm: 'keys.a.confirm', reload: 'keys.a.b', cancel: 'keys.a.cancel',
    jump: 'keys.a.x', melee: 'keys.a.melee', enter_vehicle: 'keys.a.y', weapon_wheel: 'keys.a.lb',
    cover: 'keys.a.rb', crouch: 'keys.a.ls', look_behind: 'keys.a.rs', focus: 'keys.a.focus', menu: 'keys.a.menu',
    pause: 'keys.a.pause', map: 'keys.a.map', view: 'keys.a.view', dpad_up: 'keys.a.dup', dpad_down: 'keys.a.ddown',
    dpad_left: 'keys.a.dleft', dpad_right: 'keys.a.dright', interact: 'keys.a.interact',
    right_stick_mouse: 'keys.a.stickmouse', left_stick_drag: 'keys.a.leftdrag', right_stick_drag: 'keys.a.rightdrag',
    handbrake: 'keys.a.handbrake', horn: 'keys.a.horn', radio_wheel: 'keys.a.radio', headlights: 'keys.a.headlights',
    flight_throttle_up: 'keys.a.thrup', flight_throttle_down: 'keys.a.thrdown', flight_yaw_left: 'keys.a.yawleft',
    flight_yaw_right: 'keys.a.yawright', flight_pitch_down: 'keys.a.nosedown', flight_pitch_up: 'keys.a.noseup',
    flight_roll_left: 'keys.a.rollleft', flight_roll_right: 'keys.a.rollright', flight_fire: 'keys.a.fire',
    flight_gear: 'keys.a.gear',
  };
  // ReVIctory's names are the game's actions; its source says which button each one is.
  const REVICTORY = {
    forward: 'keys.a.forward', back: 'keys.a.back', left: 'keys.a.left', right: 'keys.a.right',
    look_up: 'keys.a.lookup', look_down: 'keys.a.lookdown', look_left: 'keys.a.lookleft', look_right: 'keys.a.lookright',
    shoot: 'keys.a.rt', aim: 'keys.a.lt', sprint: 'keys.a.a', reload: 'keys.a.b', jump: 'keys.a.x',
    enter_vehicle: 'keys.a.y', weapon_wheel: 'keys.a.lb', cover: 'keys.a.rb', crouch: 'keys.a.ls',
    look_behind: 'keys.a.rs', pause: 'keys.a.menu', camera: 'keys.a.view', phone: 'keys.a.dup',
    character_wheel: 'keys.a.ddown', throw: 'keys.a.dleft', interact: 'keys.a.dright',
  };
  // The maps by the file's format (keys.json).
  const NAMES = { pad: ACTIONS, larp: LARP, revictory: REVICTORY };
  // Windows key codes with a name of their own; every other key shows the character printed on it.
  const NAMED = {
    1: 'keys.k.mouse1', 2: 'keys.k.mouse2', 4: 'keys.k.mouse3', 5: 'keys.k.mouse4', 6: 'keys.k.mouse5',
    8: 'keys.k.backspace', 9: 'keys.k.tab', 13: 'keys.k.enter', 14: 'keys.k.wheelup', 15: 'keys.k.wheeldown',
    16: 'keys.k.shift', 17: 'keys.k.ctrl', 18: 'keys.k.alt', 20: 'keys.k.caps', 27: 'keys.k.esc', 32: 'keys.k.space',
    33: 'keys.k.pageup', 34: 'keys.k.pagedown', 35: 'keys.k.end', 36: 'keys.k.home', 37: 'keys.k.left',
    38: 'keys.k.up', 39: 'keys.k.right', 40: 'keys.k.down', 45: 'keys.k.insert', 46: 'keys.k.delete',
    160: 'keys.k.lshift', 161: 'keys.k.rshift', 162: 'keys.k.lctrl', 163: 'keys.k.rctrl', 164: 'keys.k.lalt',
    165: 'keys.k.ralt',
  };
  // The mouse settings a key file may hold: label, help, and the range src/keys.rs accepts.
  const MOUSE = {
    Sensitivity: { label: 'keys.m.sensitivity', help: 'keys.m.sensitivity.help', max: 10 },
    AimSensitivity: { label: 'keys.m.aim', help: 'keys.m.aim.help', min: 0.00005, max: 0.05 },
    InvertY: { label: 'keys.m.invert', help: 'keys.m.invert.help' },
  };
  // The mouse events that follow a recorded button press and must not reach the page.
  const AFTER_PRESS = ['mouseup', 'click', 'auxclick', 'contextmenu'];

  // page: keys_page's answer; keys / mouse: unsaved changes; rec: the row waiting for a key.
  const me = { id: null, page: null, failed: false, keys: {}, mouse: {}, rec: null, refused: '', pending: 0 };
  let view = { host: null, locked: false, note: '', changed: () => {}, help: () => {} };

  function el(tag, cls, text) {
    const node = document.createElement(tag);
    if (cls) node.className = cls;
    if (text) node.textContent = text;
    return node;
  }

  function button(cls, text, label, onClick) {
    const node = el('button', cls, text);
    node.type = 'button';
    node.disabled = view.locked;
    if (label) node.setAttribute('aria-label', label);
    node.addEventListener('click', onClick);
    return node;
  }

  const rows = () => (me.page ? me.page.rows : []);
  const keysOf = (row) => me.keys[row.action] || row.keys;
  const valueOf = (s) => (s.name in me.mouse ? me.mouse[s.name] : s.value);
  const actionName = (action) => {
    const key = me.page && NAMES[me.page.format][action];
    return key ? t(key) : action;
  };
  const count = () => Object.keys(me.keys).length + Object.keys(me.mouse).length;
  const canUndo = () => !!(me.page && me.page.undo);

  function keyName(code) {
    if (NAMED[code]) return t(NAMED[code]);
    if (code >= 96 && code <= 105) return t('keys.k.num', { n: code - 96 });
    const pad = { 106: '*', 107: '+', 109: '-', 110: '.', 111: '/' }[code];
    if (pad) return t('keys.k.num', { n: pad });
    if (code >= 112 && code <= 123) return `F${code - 111}`;
    const printed = me.page && me.page.chars[code];
    return printed || `0x${code.toString(16).toUpperCase().padStart(2, '0')}`;
  }

  // ---- changes ----

  const same = (a, b) => a.length === b.length && a.every((k, i) => k === b[i]);

  function setKeys(row, keys) {
    const unique = [...new Set(keys)];
    if (same(unique, row.keys)) delete me.keys[row.action];
    else me.keys[row.action] = unique;
    render();
    view.changed();
  }

  function setMouse(setting, value) {
    if (value === setting.value) delete me.mouse[setting.name];
    else me.mouse[setting.name] = value;
    view.changed();
  }

  // ---- recording a key ----

  function startRecording(row, index) {
    stopRecording();
    me.rec = { action: row.action, index };
    me.refused = '';
    window.addEventListener('keydown', onKey, true);
    window.addEventListener('mousedown', onMouse, true);
    window.addEventListener('contextmenu', swallow, true);
    window.addEventListener('wheel', onWheel, { capture: true, passive: false });
    render();
  }

  function stopRecording() {
    if (!me.rec) return false;
    me.rec = null;
    clearTimeout(me.pending);
    window.removeEventListener('keydown', onKey, true);
    window.removeEventListener('mousedown', onMouse, true);
    window.removeEventListener('contextmenu', swallow, true);
    window.removeEventListener('wheel', onWheel, { capture: true });
    return true;
  }

  function swallow(e) {
    e.preventDefault();
    e.stopImmediatePropagation();
  }

  /** The key `code` for the waiting row, or why it cannot be one (0: a key without a code). */
  function take(code) {
    const rec = me.rec;
    const row = rec && rows().find((r) => r.action === rec.action);
    if (!row) return;
    const wheel = code === 14 || code === 15;
    if (!code || (wheel && !me.page.wheel)) {
      me.refused = row.action;
      stopRecording();
      render();
      return;
    }
    const keys = [...keysOf(row)];
    if (rec.index < 0) keys.push(code);
    else keys[rec.index] = code;
    stopRecording();
    setKeys(row, keys);
    view.host.querySelector(`[data-key-add="${CSS.escape(row.action)}"]`)?.focus();
  }

  // The Windows keys and keys an input method takes have no code a runtime could read.
  const codeOf = (e) => ([91, 92, 229].includes(e.keyCode) || e.keyCode > 254 ? 0 : e.keyCode);

  function onKey(e) {
    swallow(e);
    if (e.repeat) return;
    const code = codeOf(e);
    clearTimeout(me.pending);
    // AltGr arrives as Ctrl and then Alt: Ctrl waits a moment for it.
    if (code === 17) me.pending = setTimeout(() => take(code), 50);
    else take(code);
  }

  function onMouse(e) {
    if (e.target instanceof Element && e.target.closest('[data-key-cancel]')) return;
    swallow(e);
    // Registered before `swallow`, which would stop it from being called.
    window.addEventListener('mouseup', () => setTimeout(() => {
      for (const type of AFTER_PRESS) window.removeEventListener(type, swallow, true);
    }, 0), { capture: true, once: true });
    for (const type of AFTER_PRESS) window.addEventListener(type, swallow, true);
    take([1, 4, 2, 5, 6][e.button] || 0);
  }

  function onWheel(e) {
    swallow(e);
    if (e.deltaY) take(e.deltaY < 0 ? 14 : 15);
  }

  // ---- drawing ----

  /** The other actions that use one of `row`'s keys. */
  function alsoUsed(row) {
    const mine = keysOf(row);
    // On foot, at the wheel and flying each have their own keys (`group`).
    const same = rows().filter((r) => r !== row && r.group === row.group && keysOf(r).some((k) => mine.includes(k)));
    return same.map((r) => actionName(r.action));
  }

  function keyChip(row, code, index) {
    const chip = el('span', 'key-chip');
    const name = keyName(code);
    const change = button('key-cap', name, t('keys.replace', { key: name, name: actionName(row.action) }), () => startRecording(row, index));
    const remove = button('key-x', '×', t('keys.remove', { key: name, name: actionName(row.action) }), () => {
      stopRecording();
      setKeys(row, keysOf(row).filter((_, i) => i !== index));
    });
    chip.append(change, remove);
    return chip;
  }

  function recordingParts() {
    const cancel = button('btn key-cancel', t('common.cancel'), '', () => {
      stopRecording();
      render();
    });
    cancel.dataset.keyCancel = '';
    return [el('span', 'key-wait', t('keys.press')), cancel];
  }

  function keyControls(row) {
    if (me.rec && me.rec.action === row.action) return recordingParts();
    const keys = keysOf(row);
    const parts = keys.map((code, i) => keyChip(row, code, i));
    if (!keys.length) parts.push(el('span', 'key-none', t('keys.none')));
    if (!row.single || !keys.length) {
      const add = button('key-add', '+', t('keys.add', { name: actionName(row.action) }), () => startRecording(row, -1));
      add.dataset.keyAdd = row.action;
      parts.push(add);
    }
    return parts;
  }

  function line(name, changed, notes, controls, help, where) {
    const row = el('div', 'set-row');
    row.classList.toggle('is-changed', changed);
    const text = el('div', 'set-text');
    text.append(el('span', 'set-name', name), ...notes);
    const control = el('div', 'set-control key-control');
    control.append(...controls);
    row.append(text, control);
    const show = () => view.help(name, help, where);
    row.addEventListener('mouseenter', show);
    row.addEventListener('focusin', show);
    return row;
  }

  function keyRow(row) {
    const notes = [];
    const others = alsoUsed(row);
    if (others.length) notes.push(el('span', 'key-note', t('keys.also', { names: others.join(', ') })));
    if (me.refused === row.action) notes.push(el('span', 'key-note is-bad', t('keys.cannot')));
    const where = `${me.page.file}  ·  ${row.action}`;
    return line(actionName(row.action), row.action in me.keys, notes, keyControls(row), t('keys.help'), where);
  }

  function invertControl(setting) {
    const select = el('select', 'select');
    const value = valueOf(setting);
    select.append(new Option(t('keys.off'), '0'), new Option(t('keys.on'), '1'));
    if (!['0', '1'].includes(value)) select.append(new Option(value, value));
    select.value = value;
    select.addEventListener('change', () => {
      setMouse(setting, select.value);
      render();
    });
    return select;
  }

  function numberControl(setting, info) {
    const input = el('input', 'set-input');
    input.type = 'text';
    input.inputMode = 'decimal';
    input.spellcheck = false;
    input.value = valueOf(setting);
    const check = () => {
      const n = Number(valueOf(setting));
      input.classList.toggle('is-bad', !(n >= info.min && n <= info.max));
    };
    input.addEventListener('input', () => {
      setMouse(setting, input.value.trim().replace(',', '.'));
      input.closest('.set-row').classList.toggle('is-changed', setting.name in me.mouse);
      check();
    });
    check();
    return input;
  }

  function mouseRow(setting) {
    // Sensitivity's lowest value depends on the runtime.
    const info = { min: me.page.lowest, ...MOUSE[setting.name] };
    const control = info.max ? numberControl(setting, info) : invertControl(setting);
    control.disabled = view.locked;
    control.setAttribute('aria-label', t(info.label));
    const where = `${me.page.file}  ·  ${setting.name}`;
    // LarpCity's invert counts for all mouse looking, CNF's only for its 1:1 aim.
    const all = !info.max && me.page.format === 'larp';
    const help = t(all ? 'keys.m.invert.help.all' : info.help, { min: info.min, max: info.max });
    return line(t(info.label), setting.name in me.mouse, [], [control], help, where);
  }

  /** What stands in the way, as one line each. */
  function notes() {
    const p = me.page;
    if (!p) return me.failed ? [t('keys.failed')] : [];
    const out = [];
    // A key file that is there can be edited, whether or not Kira installed the runtime that reads it.
    if (!p.exists) out.push(t(p.installed ? 'keys.nofile' : 'keys.missing'));
    if (p.refused.length) out.push(t('keys.refused', { lines: p.refused.join(', ') }));
    if (view.note) out.push(view.note);
    return out;
  }

  function render() {
    if (!view.host) return;
    const out = [el('h3', 'set-group-title', t('keys.title'))];
    out.push(...notes().map((text) => el('p', 'set-note', text)));
    const p = me.page;
    if (p && p.exists) {
      if (p.settings.length) out.push(el('p', 'set-sub', t('keys.sub.mouse')), ...p.settings.map(mouseRow));
      out.push(el('p', 'set-sub', t('keys.sub.keys')), el('p', 'key-lead', t('keys.lead')), ...p.rows.map(keyRow));
    }
    view.host.replaceChildren(...out);
  }

  return {
    count,
    canUndo,
    exists: () => !!(me.page && me.page.exists),
    stop() {
      if (stopRecording()) render();
    },
    clear() {
      stopRecording();
      me.keys = {};
      me.mouse = {};
      me.refused = '';
    },
    /** Another runtime's page: nothing of the last one stays. */
    open(id) {
      if (me.id !== id) Object.assign(me, { id, page: null, keys: {}, mouse: {} });
      stopRecording();
      me.refused = '';
    },
    async load() {
      const id = me.id;
      try {
        const page = await invoke('keys_page', { id });
        if (me.id !== id) return;
        me.page = page;
        me.failed = false;
      } catch (e) {
        me.page = null;
        me.failed = true;
        throw e;
      }
    },
    /** Draws the section into `host`; `opts`: { locked, note, changed(), help(name, text, where) }. */
    draw(host, opts) {
      view = { host, ...opts };
      if (view.locked) stopRecording();
      render();
    },
    /** `send` is app.js' call that shows errors; `false` when nothing was saved. */
    async save(send) {
      stopRecording();
      if (!count()) return true;
      const changes = Object.entries(me.keys).map(([action, keys]) => ({ action, keys }));
      const settings = Object.entries(me.mouse).map(([name, value]) => ({ name, value }));
      const page = await send('save_keys', { id: me.id, changes, settings });
      if (!page) return false;
      Object.assign(me, { page, keys: {}, mouse: {} });
      return true;
    },
    async undo(send) {
      stopRecording();
      const page = await send('undo_keys', { id: me.id });
      if (!page) return false;
      Object.assign(me, { page, keys: {}, mouse: {} });
      return true;
    },
  };
})();
