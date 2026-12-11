'use strict';
// Kira's texts in the player's language (LN). Every own text has a key in ui/lang/<code>.json; English
// (en.json) is the source, and a key missing in another language shows its English text.
// Texts take placeholders ({name}) and, where a number decides the form, a plural object
// ({ "one": ..., "few": ..., "many": ..., "other": ... }) chosen by Intl.PluralRules.
// In the pages: data-i18n="key" sets an element's text (the page holds the English text until then),
// data-i18n-label="key" its aria-label, data-i18n-title="key" its title, data-i18n-ph="key" its placeholder,
// data-i18n-alt="key" its alt text.
// After each switch the document gets the event 'kira-language', so scripts redraw the texts they wrote.

const I18n = (() => {
  // [code, the language's own name], in the order of the Language lists. Codes as src/lang.rs CODES.
  const LANGUAGES = [
    ['en', 'English'],
    ['de', 'Deutsch'],
    ['es', 'Español'],
    ['fr', 'Français'],
    ['pt-BR', 'Português (Brasil)'],
    ['pt-PT', 'Português (Portugal)'],
    ['pl', 'Polski'],
    ['tr', 'Türkçe'],
    ['ru', 'Русский'],
    ['uk', 'Українська'],
    ['zh-Hans', '简体中文'],
  ];

  let english = {};
  let own = {};
  let code = 'en';
  let rules = new Intl.PluralRules('en');

  async function read(lang) {
    const reply = await fetch(`lang/${lang}.json`);
    if (!reply.ok) throw new Error(`lang/${lang}.json: ${reply.status}`);
    return reply.json();
  }

  function fill(text, vars) {
    return text.replace(/\{(\w+)\}/g, (hole, name) => (name in vars ? String(vars[name]) : hole));
  }

  /** The raw text of `key` (own language first), choosing the plural form for `count`. */
  function raw(key, count) {
    const value = key in own ? own[key] : english[key];
    if (value === undefined) return key;
    if (typeof value === 'string') return value;
    const form = rules.select(Number(count) || 0);
    return value[form] || value.other;
  }

  /** The text of `key` with its placeholders filled from `vars`. */
  function t(key, vars = {}) {
    return fill(raw(key, vars.count), vars);
  }

  /** The text of `key` as nodes: placeholders whose value is a Node (e.g. a <strong>) are put in as that node. */
  function parts(key, vars = {}) {
    const out = [];
    let rest = raw(key, vars.count);
    for (let m = rest.match(/\{(\w+)\}/); m; m = rest.match(/\{(\w+)\}/)) {
      if (m.index) out.push(rest.slice(0, m.index));
      const value = vars[m[1]];
      out.push(value instanceof Node ? value : (value === undefined ? m[0] : String(value)));
      rest = rest.slice(m.index + m[0].length);
    }
    if (rest) out.push(rest);
    return out;
  }

  /** Sets every marked text, aria-label and title below `root`. */
  function apply(root = document) {
    for (const node of root.querySelectorAll('[data-i18n]')) node.textContent = t(node.dataset.i18n);
    for (const node of root.querySelectorAll('[data-i18n-label]')) node.setAttribute('aria-label', t(node.dataset.i18nLabel));
    for (const node of root.querySelectorAll('[data-i18n-title]')) node.title = t(node.dataset.i18nTitle);
    for (const node of root.querySelectorAll('[data-i18n-ph]')) node.placeholder = t(node.dataset.i18nPh);
    for (const node of root.querySelectorAll('[data-i18n-alt]')) node.alt = t(node.dataset.i18nAlt);
  }

  /** Switches to `lang` (a code of LANGUAGES; anything else is English) and redraws the page. */
  async function use(lang) {
    const wanted = LANGUAGES.some(([c]) => c === lang) ? lang : 'en';
    if (!Object.keys(english).length) english = await read('en');
    own = {};
    if (wanted !== 'en') {
      own = await read(wanted).catch((e) => {
        console.error(`Kira's ${wanted} texts could not be read, English is shown: ${e}`);
        return {};
      });
    }
    code = wanted;
    rules = new Intl.PluralRules(code);
    document.documentElement.lang = code;
    apply();
    document.dispatchEvent(new CustomEvent('kira-language', { detail: code }));
  }

  /** Follows the language other windows choose (the event of src/lang.rs CHANGED). */
  function follow() {
    const events = window.__TAURI__ && window.__TAURI__.event;
    if (!events) return;
    events.listen('language-changed', (e) => use(String(e.payload))).catch((e) => console.error(e));
  }

  /** A <select> of every language in its own name, the current one chosen. */
  function fillSelect(select) {
    select.replaceChildren(...LANGUAGES.map(([c, name]) => {
      const option = document.createElement('option');
      option.value = c;
      option.textContent = name;
      option.lang = c;
      return option;
    }));
    select.value = code;
  }

  /** The locale for dates and times: British English for English (day before month), else the language. */
  const locale = () => (code === 'en' ? 'en-GB' : code);

  follow();
  return { LANGUAGES, t, parts, apply, use, fillSelect, locale, current: () => code };
})();

const t = I18n.t;

// CM: no browser menu anywhere (it offers "Save image as" and the page inspector). Text fields and selected text
// keep the normal copy and paste menu; app.js draws its own menus where they exist.
function keepsDefaultMenu(target) {
  const node = target instanceof Element ? target : target && target.parentElement;
  if (!node) return false;
  if (node.closest('input, textarea, [contenteditable="true"]')) return true;
  const selection = window.getSelection();
  return !!selection && !selection.isCollapsed && node.childElementCount === 0 && selection.containsNode(node, true);
}

document.addEventListener('contextmenu', (e) => {
  if (!keepsDefaultMenu(e.target)) e.preventDefault();
});
