'use strict';
// Measuring fps (SS): the "Measure fps" switch and what measuring still needs, in Settings > Launcher and in
// the setup window's Options step. The download and the Windows permission are src/fps.rs; this only shows
// them and asks.

const Fps = (() => {
  const invoke = window.__TAURI__.core.invoke;

  function el(tag, cls, text) {
    const node = document.createElement(tag);
    if (cls) node.className = cls;
    if (text) node.textContent = text;
    return node;
  }

  function button(key, cls, onClick) {
    const node = el('button', `btn ${cls}`.trim(), t(key));
    node.type = 'button';
    node.addEventListener('click', onClick);
    return node;
  }

  /** Wires `toggle` and fills `box` under it. Returns `{ refresh }`. */
  function mount(toggle, box, onSwitched = () => {}) {
    // view: fps_state's answer; busy: the key of what runs now; error: why the last action failed.
    const me = { view: null, busy: '', error: '' };

    /** What is still missing, in the order to do it, plus the way back. */
    function parts(v) {
      const out = [];
      const note = (key) => out.push(el('p', 'df-note', t(key)));
      const actions = el('div', 'df-actions');
      if (!v.playtime) note('fps.needs.playtime');
      const wanted = v.on && v.playtime;
      if (wanted && !v.downloaded) {
        note('fps.download.note');
        actions.append(button('fps.download', 'btn-accent', () => work('fps.downloading', 'download_presentmon')));
      }
      if (wanted && !v.member) {
        note('fps.allow.note');
        actions.append(button('fps.allow', 'btn-accent', () => work('fps.waiting', 'set_fps_permission', { allow: true })));
      }
      if (wanted && v.member && !v.active) note('fps.sign.out');
      if (wanted && v.downloaded && v.member && v.active) note('fps.ready');
      if (v.member) {
        actions.append(button('fps.remove', '', () => work('fps.waiting', 'set_fps_permission', { allow: false })));
      }
      if (me.busy) out.push(el('p', 'df-note', t(me.busy)));
      for (const node of actions.children) node.disabled = !!me.busy;
      if (actions.children.length) out.push(actions);
      return out;
    }

    function render() {
      const v = me.view;
      toggle.setAttribute('aria-checked', String(!!(v && v.on)));
      toggle.disabled = !v || !v.playtime || !!me.busy;
      const out = v ? parts(v) : [];
      if (me.error) out.push(el('p', 'error df-error', me.error));
      box.replaceChildren(...out);
      box.hidden = !out.length;
    }

    async function refresh() {
      try {
        me.view = await invoke('fps_state');
      } catch (e) {
        me.error = String(e);
      }
      render();
    }

    async function work(busy, command, args = {}) {
      me.busy = busy;
      me.error = '';
      render();
      try {
        await invoke(command, args);
      } catch (e) {
        me.error = String(e);
      }
      me.busy = '';
      await refresh();
    }

    toggle.addEventListener('click', async () => {
      if (!me.view) return;
      await work('', 'set_measure_fps', { on: !me.view.on });
      onSwitched();
    });
    box.classList.add('df', 'fps-box');
    document.addEventListener('kira-language', render);
    refresh();
    return { refresh };
  }

  return { mount };
})();
