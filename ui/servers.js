'use strict';
// SERVERS: AmericasM's public servers (src/servers.rs). Asked for when the page opens and with "Refresh";
// server owners write the texts, so they are only ever shown as plain text.

const Servers = (() => {
  const invoke = window.__TAURI__.core.invoke;
  const DOWNLOAD = 'https://americasm.tech/download';
  // Rust fetches once per 30 s at most, so the button rests for the same time.
  const REST_MS = 30 * 1000;
  const me = { list: null, words: [] };

  const isFull = (s) => s.max > 0 && s.players >= s.max;

  function wanted(s) {
    const text = [s.name, s.desc, ...s.tags].join(' ').toLowerCase();
    return me.words.every((word) => text.includes(word));
  }

  function join(id) {
    showError('');
    invoke('join_server', { id }).catch((e) => showError(String(e)));
  }

  function row(s) {
    const card = el('div', 'sv-card');
    const count = el('div', s.players ? 'sv-players' : 'sv-players is-low');
    count.append(el('b', '', String(s.players)), el('span', '', `/ ${s.max || '-'}`));
    const name = el('div', 'sv-name');
    name.append(el('span', 'lab-name', s.name));
    if (isFull(s)) name.append(el('span', 'tag', t('sv.full')));
    if (s.whitelist) {
      const tag = el('span', 'tag tag-warn', t('sv.whitelist'));
      tag.title = t('sv.whitelist.title');
      name.append(tag);
    }
    const body = el('div', 'sv-body');
    body.append(name);
    if (s.tags.length) body.append(el('p', 'lab-facts', s.tags.join(' · ')));
    if (s.desc) {
      const desc = el('p', 'sv-desc', s.desc);
      desc.title = s.desc;
      body.append(desc);
    }
    const button = el('button', 'btn', t('sv.join'));
    button.type = 'button';
    button.disabled = !me.list.installed;
    button.addEventListener('click', () => join(s.id));
    card.append(count, body, button);
    return card;
  }

  function showRows() {
    const servers = me.list.servers.filter(wanted);
    const empty = () => el('p', 'lab-empty', t(me.list.servers.length ? 'sv.none' : 'sv.empty'));
    $('sv-list').replaceChildren(...(servers.length ? servers.map(row) : [empty()]));
  }

  function show() {
    if (!me.list) return;
    const { servers, fetched, note, installed } = me.list;
    const players = servers.reduce((sum, s) => sum + s.players, 0);
    const time = t('pw.fetched', { time: stamp(fetched * 1000) });
    const failed = note ? t('pw.fetch.failed', { note }) : '';
    $('sv-when').textContent = t('sv.when', { servers: servers.length, players, rest: `${time}${failed}` });
    $('sv-when').classList.toggle('is-bad', !!note);
    $('sv-missing').hidden = installed;
    showRows();
  }

  async function load(refresh) {
    try {
      me.list = await invoke('servers', { refresh });
      show();
    } catch (e) {
      if (me.list) return;
      $('sv-when').textContent = String(e);
      $('sv-when').classList.add('is-bad');
    }
  }

  async function refresh() {
    const button = $('sv-refresh');
    const label = $('sv-refresh-text');
    button.disabled = true;
    label.textContent = t('watch.refreshing');
    await load(true);
    label.textContent = t('watch.refresh');
    setTimeout(() => { button.disabled = false; }, REST_MS);
  }

  function wire() {
    $('sv-refresh').addEventListener('click', refresh);
    $('sv-get').addEventListener('click', () => openLink(DOWNLOAD));
    $('sv-search').addEventListener('input', () => {
      me.words = $('sv-search').value.toLowerCase().split(/\s+/).filter(Boolean);
      if (me.list) showRows();
    });
    document.addEventListener('kira-language', show);
  }

  return { wire, open: () => load(false) };
})();
