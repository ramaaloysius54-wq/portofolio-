// Regenerate the isometric diagram. No packages required.
import { writeFileSync } from 'node:fs';
function draw() {
  const blue = '#174af0',
    navy = '#0b32b8',
    paper = '#fcfdff',
    mist = '#e6efff',
    scale = 0.425,
    ox = 322;
  const n = (v) => Number(v.toFixed(2));
  const repeat = (count, render) => Array.from({ length: count }, (_, i) => render(i)).join('');
  const path = (d, attrs = '') => `<path d="${d}" ${attrs}/>`;
  const rect = (x, y, w, h, fill, attrs = '') =>
    `<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${fill}" ${attrs}/>`;
  const circle = (x, y, r, attrs = '') => `<circle cx="${x}" cy="${y}" r="${r}" ${attrs}/>`;
  const g = (tr, art, attrs = '') => `<g transform="${tr}" ${attrs}>${art}</g>`;
  const pl = (x, y, content) => g(`matrix(1 ${scale} -1 ${scale} ${n(x)} ${n(y)})`, content);
  const side = (x, y, flip, content) => g(`matrix(${flip} ${scale} 0 1 ${n(x)} ${n(y)})`, content);
  function block(x, y, r, thick, surface, l, rgt) {
    return (
      pl(x, y - r * scale, rect(0, 0, r, r, surface)) +
      side(x - r, y, 1, rect(0, 0, r, thick, l)) +
      side(x + r, y, -1, rect(0, 0, r, thick, rgt))
    );
  }
  function node(x, y) {
    return circle(x, y, 4, `fill="${paper}"`) + circle(x, y, 1.4, `fill="${blue}" stroke="none"`);
  }
  function fan(x, y) {
    return g(
      `translate(${x} ${y})`,
      rect(-21, -21, 42, 42, paper, 'rx="3"') +
        repeat(4, (i) => circle(i < 2 ? -17 : 17, i % 2 ? -17 : 17, 1)) +
        repeat(6, (i) => circle(0, 0, 3 + i * 2.6)) +
        path('M-12-12L12 12M-12 12L12-12'),
      'stroke-width=".88"',
    );
  }
  function server(y, r) {
    let surface = rect(5, 5, r - 10, r - 10, 'url(#sk-etch)') + rect(10, 10, r - 20, r - 20, paper);
    surface += fan(43, 43) + fan(43, 132) + fan(132, 43) + fan(132, 132);
    surface += repeat(2, (i) =>
      g(
        `translate(70 ${i ? 116 : 18})`,
        repeat(9, (j) => path(`M0 ${4 * j}h36`)),
      ),
    );
    surface += path(
      'M15 72H52L60 80H88L97 71H153M18 102H60L78 84H100L113 97H152M19 94H51L70 75M115 80H144',
    );
    surface += repeat(6, (i) =>
      circle([15, 153, 18, 152, 19, 144][i], [72, 71, 102, 97, 94, 80][i], 2, `fill="${blue}"`),
    );
    let left = rect(5, 5, r - 10, 30, paper) + rect(11, 11, 13, 18, mist);
    left += repeat(
      4,
      (i) =>
        rect(30 + 28 * i, 10, 25, 20, blue) +
        rect(33 + 28 * i, 13, 19, 4, paper, 'stroke="none"') +
        circle(49 + 28 * i, 26, 1.6, `fill="${paper}" stroke="none"`) +
        path(`M${33 + 28 * i} 25h10`, `stroke="${paper}"`),
    );
    left += circle(154, 20, 6.8) + circle(154, 20, 3.5, `fill="${blue}"`) + rect(9, 12, 8, 16, paper);
    let right = rect(5, 5, r - 10, 30, 'url(#sk-hatch)') + rect(10, 9, r - 20, 22, paper);
    right += repeat(29, (i) => path(`M${15 + i * 3} 12v16`, 'stroke-width="1.6"'));
    right += repeat(
      3,
      (i) => rect(105 + i * 19, 12, 16, 16, blue) + rect(108 + i * 19, 15, 10, 6, paper, 'stroke="none"'),
    );
    return (
      block(ox, y + 39, r - 5, 5, mist, paper, blue) +
      block(ox, y, r, 40, paper, paper, mist) +
      pl(ox, y - r * scale, surface) +
      side(ox - r, y, 1, left) +
      side(ox + r, y, -1, right)
    );
  }
  function freight(x, y) {
    const w = 118,
      d = 36,
      h = 33;
    const top =
      rect(0, 0, w, d, paper) + repeat(18, (i) => path(`M${6 + i * 6} 4v28h2V4z`, 'stroke-width=".8"'));
    let front = rect(0, 0, w, h, paper) + rect(3, 4, w - 6, h - 8, mist);
    front += repeat(22, (i) => rect(6 + i * 4.9, 5, 2.4, h - 10, paper, 'stroke-width=".85"'));
    const end =
      rect(0, 0, d, h, mist) +
      rect(3, 3, d - 6, h - 6, paper) +
      path('M18 3V30M6 5V28M13 5V28M23 5V28M30 5V28M6 19H14M23 19H30', 'stroke-width="1.3"');
    return pl(x, y, top) + side(x - d, y + d * scale, 1, front) + side(x + w, y + w * scale, -1, end);
  }
  function containers(y, r) {
    let deck = block(ox, y, r, 13, paper, paper, 'url(#sk-hatch)');
    deck += pl(
      ox,
      y - r * scale,
      rect(4, 4, r - 8, r - 8, 'url(#sk-etch)') +
        repeat(4, (i) => circle(i < 2 ? 8 : r - 8, i % 2 ? 8 : r - 8, 1.6)),
    );
    deck += side(
      ox - r,
      y,
      1,
      repeat(3, (i) => rect(10 + i * 7, 4, 4, 4, blue)) +
        repeat(14, (i) => path(`M${96 + i * 3.7} 4v5`, 'stroke-width="1.7"')),
    );
    return (
      deck +
      repeat(3, (i) => freight(ox + 21 - (17 + i * 45), y - r * scale + (21 + 17 + i * 45) * scale - 33))
    );
  }
  function helm(y, r) {
    const top =
      rect(5, 5, r - 10, r - 10, 'url(#sk-dot)', 'stroke="#90adff" stroke-width=".7"') +
      repeat(4, (i) => circle(i < 2 ? 10 : r - 10, i % 2 ? 10 : r - 10, 2, 'fill="white" stroke="none"'));
    const axle = `<g stroke="${paper}" fill="none">
   ${circle(0, 0, 41, 'stroke-width="7"')}
   ${repeat(7, (i) => g(`rotate(${n((360 * i) / 7)})`, path('M-6 -8L-3 -36Q-2 -45 -3.5 -55Q-3.5 -62 0 -62Q3.5 -62 3.5 -55Q2 -45 3 -36L6 -8Z', 'stroke="none" fill="#fff"') + circle(0, -42, 4, 'fill="#fff"')))}
   ${circle(0, 0, 9, 'stroke-width="8"')}</g>`;
    const l =
      repeat(4, (i) => rect(10 + i * 7, 8, 4, 4, paper, 'stroke="none"')) +
      repeat(16, (i) => path(`M${84 + i * 3.1} 5v10`, 'stroke="#a8c5ff" stroke-width="1.35"'));
    const right =
      repeat(25, (i) => path(`M${12 + i * 3.3} 5v10`, 'stroke="#628aff" stroke-width="1.45"')) +
      rect(109, 6, 19, 8, navy, 'stroke="#91b2ff"');
    return (
      block(ox, y + 19, r - 5, 5, mist, paper, mist) +
      block(ox, y, r, 19, blue, navy, '#092889') +
      pl(ox, y - r * scale, top) +
      g(`translate(${ox} ${y}) scale(1.25 .69)`, axle) +
      side(ox - r, y, 1, l) +
      side(ox + r, y, -1, right)
    );
  }
  function label(x, y, title, elbow, anchor, side) {
    return (
      path(elbow) +
      node(...anchor) +
      `<text x="${x}" y="${y}" stroke="none" fill="#102a6c" text-anchor="${side}" class="layer-label">${title}</text>`
    );
  }
  function risers(top, bottom, r) {
    return `<g stroke-dasharray="4 4" stroke-width="1.2">${[-1, 1]
      .map((dir) =>
        [0, 42, 85, 122]
          .map((a) => path(`M${ox + dir * (r - a)} ${top + a * scale}V${bottom + a * scale}`))
          .join(''),
      )
      .join('')}</g>`;
  }
  const routes = [
    'M146 340l-50 -21H50l-34 -15',
    'M498 340l32 14h71l36 15',
    'M249 391l-74 32h-62l-33 14',
    'M390 395l62 27h59l36 16',
    'M204 366l-71 30H46',
    'M457 373l60 25h83',
    'M180 98l-42 -18H79L43 65',
    'M452 226l55 23h43l53-23h32',
    'M365 64l72-31h56l40-17',
  ];
  const guides = `<g stroke="#7197f9" stroke-width=".9">${path('M28 139L606 386M32 361L613 116M45 245L525 448M127 451L610 246M118 177L490 19M151 23L542 190', 'stroke-dasharray="3 6"')}${routes.map((d) => path(d)).join('')}${[
    [16, 304],
    [637, 369],
    [80, 437],
    [547, 438],
    [46, 396],
    [600, 398],
    [43, 65],
    [635, 226],
    [533, 16],
  ]
    .map((p) => node(...p))
    .join('')}</g>`;
  const svg = `<svg class="stack-drawing" role="img" aria-labelledby="stack-title stack-description" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 660 480" fill="none" stroke="${blue}" stroke-width="1.3" stroke-linejoin="round">
<title id="stack-title">Lapisan infrastruktur</title><desc id="stack-description">Diagram isometrik Kubernetes yang mengatur container Docker pada server cloud atau VPS.</desc>
<defs>
 <pattern id="sk-hatch" width="4" height="4" patternUnits="userSpaceOnUse"><path d="M0 4L4 0" stroke-width=".8"/></pattern>
 <pattern id="sk-etch" width="8" height="8" patternUnits="userSpaceOnUse"><path d="M0 8H8V0" stroke="#8eaaff" stroke-width=".7"/></pattern>
 <pattern id="sk-dot" width="4" height="4" patternUnits="userSpaceOnUse"><circle r=".53" cx="2" cy="2" fill="#8bacff" stroke="none"/></pattern>
</defs>
${guides}
${pl(ox, 355 - 189 * scale, rect(0, 0, 189, 189, 'none', 'stroke-dasharray="4 5" stroke="#91a8eb"'))}
${server(335, 176)}
${risers(221, 335, 151)}
${containers(221, 160)}
${risers(82, 207, 137)}
${helm(86, 142)}
${label(624, 67, 'Kubernetes', 'M625 77H510L461 98', [461, 98], 'end')}
${label(32, 196, 'Docker', 'M32 206H102L171 235', [171, 235], 'start')}
${label(625, 290, 'Cloud / VPS', 'M626 300H553L493 326', [493, 326], 'end')}
</svg>`;
  writeFileSync(new URL('../templates/stack.html', import.meta.url), svg + '\n');
}
draw();
