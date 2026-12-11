'use strict';
// The website's texts in the visitor's language. Every text has a key in lang/<code>.json; the pages hold the
// English text themselves (it shows without JavaScript), en.json is the source of the keys, and a key missing in
// another language shows its English text. Same codes as the launcher's own languages.
// In the pages: data-i18n="key" sets an element's text, data-i18n-html="key" its inner HTML (our own files only:
// texts with <code>, <strong> or a link), data-i18n-label="key" its aria-label, data-i18n-title="key" its title,
// data-i18n-alt="key" its alt text, data-not-en hides an element in English. <html data-page="home"> takes the
// page title and description from the keys home.title and home.desc.
// The choice is kept in this browser; the first visit follows the browser's languages. ?lang=de shows a language
// without keeping it.
// After each switch the document gets the event 'site-language', so scripts redraw the texts they wrote.
window.SiteLang = (() => {
  // [code, the language's own name]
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
  const STORE = 'kira-site-language';

  let english = {};
  let own = {};
  let code = 'en';
  let rules = new Intl.PluralRules('en');

  const known = (c) => LANGUAGES.some(([k]) => k === c);

  /** The code a browser language tag stands for ("pt-BR", "zh-CN" -> zh-Hans), or '' when the site has none. */
  function fromTag(tag) {
    const parts = String(tag).toLowerCase().split(/[-_]/);
    const has = (p) => parts.slice(1).includes(p);
    if (parts[0] === 'pt') return has('br') ? 'pt-BR' : 'pt-PT';
    if (parts[0] === 'zh') return has('hant') || has('tw') || has('hk') || has('mo') ? '' : 'zh-Hans';
    return known(parts[0]) ? parts[0] : '';
  }

  function saved() {
    try {
      return localStorage.getItem(STORE) || '';
    } catch (e) {
      return '';
    }
  }

  function remember(lang) {
    try {
      localStorage.setItem(STORE, lang);
    } catch (e) {
      // Private mode: the choice lasts until the page closes.
    }
  }

  /** The language to start in: the address's ?lang=, the saved choice, the first browser language the site has. */
  function first() {
    const asked = new URLSearchParams(location.search).get('lang');
    if (asked && known(asked)) return asked;
    const kept = saved();
    if (known(kept)) return kept;
    for (const tag of navigator.languages || [navigator.language || 'en']) {
      const found = fromTag(tag);
      if (found) return found;
    }
    return 'en';
  }

  async function read(lang) {
    const reply = await fetch(`lang/${lang}.json`);
    if (!reply.ok) throw new Error(`lang/${lang}.json: ${reply.status}`);
    return reply.json();
  }

  function fill(text, vars) {
    return text.replace(/\{(\w+)\}/g, (hole, name) => (name in vars ? String(vars[name]) : hole));
  }

  function raw(key, count) {
    const value = key in own ? own[key] : english[key];
    if (value === undefined) return key;
    if (typeof value === 'string') return value;
    return value[rules.select(Number(count) || 0)] || value.other;
  }

  /** The text of `key` with its placeholders filled from `vars`. */
  function t(key, vars = {}) {
    return fill(raw(key, vars.count), vars);
  }

  function apply(root = document) {
    for (const node of root.querySelectorAll('[data-i18n]')) node.textContent = t(node.dataset.i18n);
    for (const node of root.querySelectorAll('[data-i18n-html]')) node.innerHTML = t(node.dataset.i18nHtml);
    for (const node of root.querySelectorAll('[data-i18n-label]')) node.setAttribute('aria-label', t(node.dataset.i18nLabel));
    for (const node of root.querySelectorAll('[data-i18n-title]')) node.title = t(node.dataset.i18nTitle);
    for (const node of root.querySelectorAll('[data-i18n-alt]')) node.alt = t(node.dataset.i18nAlt);
    for (const node of root.querySelectorAll('[data-not-en]')) node.hidden = code === 'en';
    const page = document.documentElement.dataset.page;
    if (page) {
      document.title = t(`${page}.title`);
      const description = document.querySelector('meta[name="description"]');
      if (description) description.content = t(`${page}.desc`);
    }
    for (const select of root.querySelectorAll('[data-lang-select]')) select.value = code;
  }

  /** Switches to `lang` (a code of LANGUAGES; anything else is English) and redraws the page. */
  async function use(lang) {
    const wanted = known(lang) ? lang : 'en';
    if (!Object.keys(english).length) english = await read('en');
    own = {};
    if (wanted !== 'en') {
      own = await read(wanted).catch((e) => {
        console.error(`The ${wanted} texts could not be read, English is shown: ${e}`);
        return {};
      });
    }
    code = wanted;
    rules = new Intl.PluralRules(code);
    document.documentElement.lang = code;
    apply();
    document.dispatchEvent(new CustomEvent('site-language', { detail: code }));
  }

  function fillSelects() {
    for (const select of document.querySelectorAll('[data-lang-select]')) {
      select.replaceChildren(...LANGUAGES.map(([c, name]) => {
        const option = document.createElement('option');
        option.value = c;
        option.textContent = name;
        option.lang = c;
        return option;
      }));
      select.addEventListener('change', () => {
        remember(select.value);
        use(select.value).catch((e) => console.error(e));
      });
    }
  }

  fillSelects();
  const start = first();
  document.documentElement.lang = start;
  const ready = use(start).catch((e) => console.error(e));

  /** The locale for dates and numbers: British English for English (day before month), else the language. */
  const locale = () => (code === 'en' ? 'en-GB' : code);

  return { LANGUAGES, t, apply, use, ready, locale, current: () => code };
})();
