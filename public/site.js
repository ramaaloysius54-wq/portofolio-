'use strict';

const one = (selector, root = document) => root.querySelector(selector);
const many = (selector, root = document) => Array.from(root.querySelectorAll(selector));

function navigation() {
  const toggle = one('.menu-toggle');
  const nav = one('.main-nav');
  function show(open) {
    nav.classList.toggle('open', open);
    toggle.setAttribute('aria-expanded', String(open));
    toggle.setAttribute('aria-label', open ? 'Tutup menu' : 'Buka menu');
    one('use', toggle).setAttribute('href', open ? '#i-close' : '#i-menu');
  }
  toggle.addEventListener('click', () => show(!nav.classList.contains('open')));
  document.addEventListener('click', (event) => {
    if (!toggle.contains(event.target)) show(false);
  });
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && nav.classList.contains('open')) {
      show(false);
      toggle.focus();
    }
  });
  if (!one('.hero')) return;
  const links = many('a', nav);
  const sections = links.map((a) => document.getElementById(a.hash.slice(1)));
  let scheduled = false;
  function update() {
    scheduled = false;
    const index = one('.detail:not([hidden])')
      ? 1
      : sections.findLastIndex((item) => item.getBoundingClientRect().top < innerHeight * 0.34);
    links.forEach((a, i) => {
      if (i === index) a.setAttribute('aria-current', 'location');
      else a.removeAttribute('aria-current');
    });
  }
  update();
  window.addEventListener(
    'scroll',
    () => {
      if (!scheduled) requestAnimationFrame(update);
      scheduled = true;
    },
    { passive: true },
  );
}

function catalog() {
  const container = one('#catalog');
  if (!container) return;
  const cards = many('.project', container);
  const filters = many('[data-filter]');
  const modes = many('[data-view]');
  one('.controls').hidden = false;
  function press(buttons, active) {
    buttons.forEach((b) => b.setAttribute('aria-pressed', String(b === active)));
  }
  filters.forEach((button) =>
    button.addEventListener('click', () => {
      const value = button.dataset.filter;
      press(filters, button);
      const filtering = value !== 'Semua';
      container.classList.toggle('filtered', filtering);
      cards.forEach((card) => {
        card.hidden = filtering && value !== card.dataset.status;
        card.classList.remove('full', 'half');
      });
      const shown = cards.filter((c) => !c.hidden);
      if (filtering) {
        shown.forEach((c, i) => c.classList.add(i === shown.length - 1 && i % 2 === 0 ? 'full' : 'half'));
      }
      one('.count').textContent = '[' + String(shown.length).padStart(2, '0') + ']';
    }),
  );
  modes.forEach((button) =>
    button.addEventListener('click', () => {
      press(modes, button);
      container.classList.toggle('list', button.dataset.view === 'list');
    }),
  );
}

function images() {
  const modal = one('.viewer');
  if (!modal.showModal) return;
  const body = one('.viewer-body', modal);
  many('.zoom').forEach((link) => {
    const img = one('img', link);
    function unavailable() {
      const pending = document.createElement('div');
      pending.className = 'pending';
      pending.textContent = 'PENDING_CAPTURE [' + link.dataset.caption.split(' · ')[0] + ']';
      link.replaceWith(pending);
    }
    img.addEventListener('error', unavailable, { once: true });
    if (img.complete && img.naturalWidth === 0) unavailable();
    link.addEventListener('click', (event) => {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      one('#caption', modal).textContent = link.dataset.caption;
      const full = document.createElement('img');
      full.src = img.currentSrc || img.src;
      full.alt = img.alt;
      body.replaceChildren(full);
      modal.showModal();
    });
  });
  one('button', modal).addEventListener('click', () => modal.close());
  modal.addEventListener('click', (e) => {
    if (e.target === modal) modal.close();
  });
  modal.addEventListener('close', () => body.replaceChildren());
}

function inquiry() {
  const form = one('#inquiry');
  if (!form) return;
  const submit = one('button', form);
  const output = one('#response');
  submit.disabled = false;
  form.addEventListener('submit', async (event) => {
    event.preventDefault();
    if (submit.disabled || !form.reportValidity()) return;
    submit.disabled = true;
    output.classList.remove('error');
    output.textContent = 'Menyimpan pesan…';
    const fields = many('input,textarea', form);
    const data = Object.fromEntries(new FormData(form));
    fields.forEach((field) => (field.readOnly = true));
    try {
      const res = await fetch(form.action, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
        signal: AbortSignal.timeout(18000),
      });
      const result = await res.json();
      if (res.status !== 201 || !result.id) {
        const wait = Number(res.headers.get('retry-after'));
        const extra = wait > 0 ? ' Tunggu ' + Math.ceil(wait / 60) + ' menit.' : '';
        output.classList.add('error');
        output.textContent = (result.error || 'Pesan belum tersimpan.') + extra;
        return;
      }
      form.reset();
      output.textContent = 'Pesan tersimpan. Referensi ' + result.id.slice(0, 8) + '.';
    } catch {
      output.classList.add('error');
      output.textContent = 'Penyimpanan belum dapat dikonfirmasi. Periksa koneksi Anda.';
    } finally {
      fields.forEach((field) => (field.readOnly = false));
      submit.disabled = false;
    }
  });
}

navigation();
catalog();
images();
inquiry();
