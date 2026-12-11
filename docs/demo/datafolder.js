'use strict';
// Kira's data folder (FD1c): the block that shows where Kira keeps its data and moves it, in Settings >
// Folders and in the setup window's Runtime step. Pick a folder, read what the move would do, say yes, watch
// the progress. The move itself is src/datamove.rs; nothing here changes a file.

const DataFolder = (() => {
  const invoke = window.__TAURI__.core.invoke;
  const WORKING = ['copying', 'verifying', 'removing'];
  const PHASE_TEXT = {
    copying: (v) => t('data.phase.copying', { done: size(v.done), total: size(v.total) }),
    verifying: () => t('data.phase.verifying'),
    removing: () => t('data.phase.removing'),
  };

  function size(bytes) {
    if (bytes >= 2 ** 30) return `${(bytes / 2 ** 30).toFixed(1)} GB`;
    return `${Math.round(bytes / 2 ** 20)} MB`;
  }

  const sameFolder = (a, b) => !!a && !!b && a.toLowerCase() === b.toLowerCase();

  function el(tag, cls, text) {
    const node = document.createElement(tag);
    if (cls) node.className = cls;
    if (text) node.textContent = text;
    return node;
  }

  function button(key, cls, onClick) {
    const node = el('button', `btn ${cls}`.trim(), t(key));
    node.type = 'button';
    node.dataset.i18n = key;
    node.addEventListener('click', onClick);
    return node;
  }

  /** What the move would do, in plain words. */
  function confirmText(plan) {
    const vars = { size: size(plan.bytes), files: plan.files, from: plan.from, to: plan.to };
    if (!plan.entries.length || !plan.files) return t('data.confirm.none', vars);
    if (plan.back) return t('data.confirm.back', vars);
    return t(plan.same_drive ? 'data.confirm.rename' : 'data.confirm.copy', vars);
  }

  /** Fills `root` with the folder, its buttons and the move's messages. Returns `{ refresh }`. */
  function mount(root, onMoved = () => {}) {
    // view: the backend's state (folder, default_folder, phase, done, total, error, left); plan: a move waiting for
    // the player's yes; result: what this page's own move ended with; error: why a question or the move failed.
    const me = { view: null, plan: null, result: null, error: '', started: false, timer: 0 };
    const path = el('span', 'row-path df-path', '-');
    const info = el('p', 'df-note');
    const error = el('p', 'error df-error');
    const left = el('p', 'df-note df-warn');
    const bar = el('div', 'progress');
    const fill = el('span', 'progress-fill');
    bar.append(fill);
    const change = button('data.change', '', () => choose());
    const back = button('data.back', '', () => ask(me.view.default_folder));
    const move = button('data.move', 'btn-accent', () => run());
    const cancel = button('data.cancel', '', () => { me.plan = null; me.result = null; render(); });
    const actions = el('div', 'df-actions');
    actions.append(change, back, move, cancel);
    root.classList.add('df');
    root.replaceChildren(path, info, error, left, bar, actions);

    const working = () => !!me.view && WORKING.includes(me.view.phase);
    const away = () => !!me.view && !!me.view.folder && !sameFolder(me.view.folder, me.view.default_folder);

    function render() {
      const v = me.view;
      const busy = working();
      path.textContent = (v && (v.folder || v.default_folder)) || '-';
      let text = '';
      if (me.plan) text = confirmText(me.plan);
      else if (busy) text = PHASE_TEXT[v.phase](v);
      else if (me.result) text = t('data.done', { to: me.result.folder });
      info.textContent = text;
      info.hidden = !text;
      error.textContent = me.error;
      error.hidden = !me.error;
      left.textContent = me.result && me.result.left.length ? t('data.done.left', { list: me.result.left.join(', ') }) : '';
      left.hidden = !left.textContent;
      bar.hidden = !busy;
      fill.style.width = busy && v.total ? `${Math.min(100, (v.done * 100) / v.total)}%` : '0';
      change.hidden = !!me.plan || busy;
      back.hidden = !!me.plan || busy || !away();
      move.hidden = !me.plan;
      cancel.hidden = !me.plan;
    }

    async function refresh() {
      try {
        me.view = await invoke('data_move_state');
      } catch (e) {
        me.error = String(e);
      }
      render();
    }

    /** Follows a running move until it ends; only a move this page started shows its result. */
    async function follow() {
      clearTimeout(me.timer);
      await refresh();
      if (working()) {
        me.timer = setTimeout(follow, 500);
        return;
      }
      if (!me.started) return;
      me.started = false;
      const v = me.view;
      if (v.phase === 'failed') me.error = v.error || '';
      else if (v.phase === 'done') me.result = { folder: v.folder || v.default_folder, left: v.left || [] };
      render();
      onMoved();
    }

    async function ask(target) {
      me.error = '';
      me.result = null;
      try {
        me.plan = await invoke('data_move_plan', { target });
      } catch (e) {
        me.plan = null;
        me.error = String(e);
      }
      render();
    }

    async function choose() {
      me.error = '';
      let target = null;
      try {
        target = await invoke('choose_data_folder');
      } catch (e) {
        me.error = String(e);
      }
      if (target) await ask(target);
      else render();
    }

    async function run() {
      const target = me.plan.to;
      me.plan = null;
      me.error = '';
      try {
        await invoke('move_data', { target });
        me.started = true;
      } catch (e) {
        me.error = String(e);
      }
      await follow();
    }

    document.addEventListener('kira-language', render);
    refresh().then(() => { if (working()) follow(); });
    return { refresh };
  }

  return { mount };
})();
