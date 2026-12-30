// Run against the local Axum instance to export the optional offline reader.
import { readFileSync, writeFileSync } from 'node:fs';
async function exportPreview() {
  const root = new URL('../', import.meta.url);
  const base = new URL(process.argv[2] || 'http://127.0.0.1:8080');
  if (!['localhost', '127.0.0.1'].includes(base.hostname)) throw Error('Gunakan server lokal.');
  const read = (path) => readFileSync(new URL(path, root), 'utf8');
  const encode = (path, kind) => {
    if (!/^\/(?:media\/|fonts\/|artifacts\/)?[a-zA-Z0-9_.-]+$/.test(path) || path.includes('..'))
      throw Error('Path tidak valid');
    return 'data:' + kind + ';base64,' + readFileSync(new URL('public' + path, root)).toString('base64');
  };
  async function page(path) {
    const res = await fetch(new URL(path, base));
    if (!res.ok) throw Error('Respons ' + res.status + ' untuk ' + path);
    return (await res.text()).replaceAll('&#x2f;', '/');
  }
  const projects = JSON.parse(read('content/projects.json'));
  const additional = [];
  for (const project of projects) {
    const html = await page('/projects/' + project.slug);
    const article = html.match(/<article class="wrap detail">[\s\S]*?<\/article>/);
    if (!article) throw Error('Periksa template detail proyek.');
    additional.push(
      article[0]
        .replace('<article ', `<article hidden data-page="${project.slug}" `)
        .replace('<h1>', '<h1 tabindex="-1">'),
    );
  }
  const css = read('public/site.css').replace(
    /url\(['"]?(\/fonts\/[^"')]+)['"]?\)/g,
    (_, path) => `url('${encode(path, 'font/woff2')}')`,
  );
  const js = read('public/site.js');
  function localPages() {
    const front = document.querySelector('#front');
    const articles = [...document.querySelectorAll('[data-page]')];
    const originalTitle = document.title;
    function change() {
      const id = location.hash.slice(1);
      const active = articles.find((article) => 'proyek/' + article.dataset.page === id);
      articles.forEach((article) => (article.hidden = article !== active));
      front.hidden = !!active;
      if (active) {
        const title = active.querySelector('h1');
        document.title = title.textContent + ' — Rama';
        window.scrollTo({ top: 0, behavior: 'instant' });
        title.focus({ preventScroll: true });
      } else {
        document.title = originalTitle;
        document.getElementById(id || 'atas')?.scrollIntoView({ behavior: 'instant' });
      }
      window.dispatchEvent(new Event('scroll'));
    }
    window.addEventListener('hashchange', change);
    change();
  }
  const result = (await page('/'))
    .replace(/<link rel="preload"[^>]+>/g, '')
    .replace('<link rel="stylesheet" href="/site.css">', () => `<style>${css}</style>`)
    .replace('<script src="/site.js" defer></script>', '')
    .replace('<main id="utama">', '<main id="utama"><div id="front">')
    .replace('</main>', () => `</div>${additional.join('\n')}</main>`)
    .replace(
      /<form id="inquiry"[\s\S]*?<\/form>/,
      '<p class="notice">Pratinjau offline. Formulir kontak tersedia saat aplikasi Rust dijalankan.</p>',
    )
    .replaceAll('href="/#', 'href="#')
    .replaceAll('href="/"', 'href="#atas"')
    .replaceAll('href="/projects/', 'href="#proyek/')
    .replace(
      /href="\/artifacts\/([a-zA-Z0-9_.-]+)" download/g,
      (_, name) => `href="${encode('/artifacts/' + name, 'application/octet-stream')}" download="${name}"`,
    )
    .replaceAll('href="/media/', 'href="#media/')
    .replace(
      /(src|href)="(\/(?:media\/)?[a-zA-Z0-9._-]+\.(?:svg|webp|jpe?g|png|avif))"/g,
      (_, attr, path) => {
        const kind = path.split('.').pop();
        const type = kind === 'svg' ? 'svg+xml' : kind === 'jpg' ? 'jpeg' : kind;
        return `${attr}="${encode(path, 'image/' + type)}"`;
      },
    )
    .replace('</body>', () => `<script>${js}\n(${localPages.toString()})();</script></body>`);
  if (result.includes('<form ') || result.includes('src="/')) throw Error('Pratinjau belum mandiri.');
  writeFileSync(new URL('PRATINJAU.html', root), result);
  console.log('PRATINJAU.html — ' + projects.length + ' proyek.');
}
await exportPreview();
