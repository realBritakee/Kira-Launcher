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
    for (const menu of root.querySelectorAll('[data-lang-select]')) markChosen(menu);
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

  /** The short label of a language: EN, DE, PT-BR, ZH. */
  const shortCode = (c) => (c === 'zh-Hans' ? 'ZH' : c.toUpperCase());

  const GLOBE = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" ' +
    'stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="10"/>' +
    '<path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/></svg>';

  /** Shows which language is chosen: the short code on the button, the highlighted row in the list. */
  function markChosen(menu) {
    const label = menu.querySelector('.lang-code');
    if (label) label.textContent = shortCode(code);
    for (const option of menu.querySelectorAll('[role="option"]')) {
      option.setAttribute('aria-selected', String(option.dataset.code === code));
    }
  }

  /** Builds the language list in a [data-lang-select] element: a button with a globe and the short code that opens a list. */
  function buildMenu(menu) {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'lang-button';
    button.setAttribute('aria-haspopup', 'listbox');
    button.setAttribute('aria-expanded', 'false');
    button.dataset.i18nLabel = 'lang.label';
    button.innerHTML = `${GLOBE}<span class="lang-code"></span>`;

    const list = document.createElement('ul');
    list.className = 'lang-list';
    list.setAttribute('role', 'listbox');
    list.dataset.i18nLabel = 'lang.label';
    list.hidden = true;
    for (const [c, name] of LANGUAGES) {
      const item = document.createElement('li');
      item.setAttribute('role', 'option');
      item.tabIndex = -1;
      item.dataset.code = c;
      item.lang = c;
      item.innerHTML = '<span class="lang-short"></span><span class="lang-name"></span>';
      item.firstChild.textContent = shortCode(c);
      item.lastChild.textContent = name;
      list.append(item);
    }
    menu.replaceChildren(button, list);

    const options = () => Array.from(list.children);
    const isOpen = () => !list.hidden;

    function close(returnFocus) {
      list.hidden = true;
      button.setAttribute('aria-expanded', 'false');
      if (returnFocus) button.focus();
    }

    function open() {
      list.hidden = false;
      list.style.left = '';
      list.style.right = '0';
      // Keep the whole list on the screen when the button sits near the left edge (narrow phones).
      const box = list.getBoundingClientRect();
      if (box.left < 8) {
        list.style.right = 'auto';
        list.style.left = `${8 - menu.getBoundingClientRect().left}px`;
      }
      button.setAttribute('aria-expanded', 'true');
      const chosen = options().find((o) => o.dataset.code === code) || options()[0];
      chosen.scrollIntoView({ block: 'nearest' });
      chosen.focus();
    }

    function choose(item) {
      close(true);
      if (item.dataset.code === code) return;
      remember(item.dataset.code);
      use(item.dataset.code).catch((e) => console.error(e));
    }

    button.addEventListener('click', () => (isOpen() ? close(false) : open()));
    button.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
        e.preventDefault();
        open();
      }
    });
    list.addEventListener('click', (e) => {
      const item = e.target.closest('[role="option"]');
      if (item) choose(item);
    });
    list.addEventListener('keydown', (e) => {
      const all = options();
      const at = all.indexOf(document.activeElement);
      const move = (i) => {
        e.preventDefault();
        all[(i + all.length) % all.length].focus();
      };
      if (e.key === 'ArrowDown') move(at + 1);
      else if (e.key === 'ArrowUp') move(at - 1);
      else if (e.key === 'Home') move(0);
      else if (e.key === 'End') move(all.length - 1);
      else if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        if (at >= 0) choose(all[at]);
      } else if (e.key === 'Escape') {
        e.preventDefault();
        close(true);
      } else if (e.key === 'Tab') close(false);
    });
    document.addEventListener('click', (e) => {
      if (isOpen() && !menu.contains(e.target)) close(false);
    });
  }

  for (const menu of document.querySelectorAll('[data-lang-select]')) buildMenu(menu);
  const start = first();
  document.documentElement.lang = start;
  const ready = use(start).catch((e) => console.error(e));

  /** The locale for dates and numbers: British English for English (day before month), else the language. */
  const locale = () => (code === 'en' ? 'en-GB' : code);

  return { LANGUAGES, t, apply, use, ready, locale, current: () => code };
})();
