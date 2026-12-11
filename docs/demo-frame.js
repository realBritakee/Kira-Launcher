// The launcher demo in the title area: on wide screens the real launcher page (demo/) runs
// small as a live preview; "Try it" or a click on it opens it large over the page. Phones and browsers without
// JavaScript keep the screenshot.
(function () {
  'use strict';
  const root = document.querySelector('[data-demo]');
  if (!root) return;
  const WIDTH = 1600;
  const HEIGHT = 900;
  const wide = window.matchMedia('(min-width: 901px)');
  const box = document.getElementById('demo-box');
  const closer = document.getElementById('demo-close');
  const backdrop = document.getElementById('demo-backdrop');
  const opener = root.querySelector('.demo-line [data-demo-open]');
  let frame = null;

  function frameTitle() {
    return window.SiteLang ? window.SiteLang.t('demo.frame') : 'Kira Launcher demo with sample data';
  }

  // The demo itself shows English only; the page around it follows the chosen language.
  document.addEventListener('site-language', function () {
    if (frame) frame.title = frameTitle();
  });

  function fit() {
    if (!frame || !box.clientWidth) return;
    frame.style.transform = 'scale(' + box.clientWidth / WIDTH + ')';
  }

  function build() {
    if (frame || !wide.matches) return;
    frame = document.createElement('iframe');
    frame.className = 'demo-frame';
    frame.src = 'demo/';
    frame.title = frameTitle();
    frame.width = String(WIDTH);
    frame.height = String(HEIGHT);
    box.append(frame);
    box.inert = true;
    root.classList.add('has-demo');
    root.querySelectorAll('[hidden]').forEach(function (el) { el.hidden = false; });
    new ResizeObserver(fit).observe(box);
    fit();
  }

  function isLarge() {
    return box.classList.contains('is-large');
  }

  function open() {
    if (!frame || isLarge()) return;
    box.classList.add('is-large');
    box.inert = false;
    closer.hidden = false;
    backdrop.hidden = false;
    document.body.classList.add('demo-open');
    closer.focus();
  }

  function close() {
    if (!isLarge()) return;
    box.classList.remove('is-large');
    box.inert = true;
    closer.hidden = true;
    backdrop.hidden = true;
    document.body.classList.remove('demo-open');
    opener.focus();
  }

  root.querySelectorAll('[data-demo-open]').forEach(function (b) { b.addEventListener('click', open); });
  closer.addEventListener('click', close);
  backdrop.addEventListener('click', close);
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape') close();
  });
  // The launcher's own window buttons (demo.js): minimise and close shut the large view, maximise toggles it.
  window.addEventListener('message', function (e) {
    if (!frame || e.source !== frame.contentWindow || !e.data) return;
    if (e.data.kiraDemo === 'close') close();
    if (e.data.kiraDemo === 'large') {
      if (isLarge()) close();
      else open();
    }
  });
  wide.addEventListener('change', function () {
    if (!wide.matches) close();
    build();
  });
  build();
})();
