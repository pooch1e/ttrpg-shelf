/**
 * app.js — renders every specimen on the page from one set of component
 * functions, runs the interactive Shelf window at the top, and reads token
 * values and contrast ratios live from tokens.css so the page can't drift
 * from the stylesheet it documents.
 */
{
  const ICONS = {
    search: '<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>',
    down: '<path d="m6 9 6 6 6-6"/>',
    updown: '<path d="m7 15 5 5 5-5"/><path d="m7 9 5-5 5 5"/>',
    plus: '<path d="M5 12h14"/><path d="M12 5v14"/>',
    minus: '<path d="M5 12h14"/>',
    pencil: '<path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/><path d="m15 5 4 4"/>',
    x: '<path d="M18 6 6 18"/><path d="m6 6 12 12"/>',
    dices: '<rect width="12" height="12" x="2" y="10" rx="2"/><path d="m17.92 14 3.5-3.5a2.24 2.24 0 0 0 0-3l-5-4.92a2.24 2.24 0 0 0-3 0L10 6"/><path d="M6 18h.01"/><path d="M10 14h.01"/><path d="M15 6h.01"/><path d="M18 9h.01"/>',
    folder: '<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>',
    refresh: '<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>',
    library: '<path d="m16 6 4 14"/><path d="M12 6v14"/><path d="M8 8v12"/><path d="M4 4v16"/>',
    lost: '<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M12 9v4"/><path d="M12 17h.01"/>',
    panel: '<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/>',
    back: '<path d="m12 19-7-7 7-7"/><path d="M19 12H5"/>',
    tag: '<path d="M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z"/><circle cx="7.5" cy="7.5" r=".5" fill="currentColor"/>',
    check: '<path d="M20 6 9 17l-5-5"/>',
    fit: '<path d="m18 8 4 4-4 4"/><path d="M2 12h20"/><path d="m6 8-4 4 4 4"/>',
    alert: '<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4"/><path d="M12 17h.01"/>',
    book: '<path d="M12 7v14"/><path d="M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z"/>',
  };
  const ic = (name, size = 16, width = 2, cls = '') =>
    `<svg class="${cls}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICONS[name]}</svg>`;

  const $ = (id) => document.getElementById(id);
  const esc = (s) => String(s).replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
  const SCOPES = [['obsidian', 'light'], ['notion', 'light'], ['obsidian', 'dark'], ['notion', 'dark']];
  const NAME = { obsidian: 'Obsidian', notion: 'Notion' };

  const TAGS = { adventure: 'green', bestiary: 'red', 'core rules': 'blue', horror: 'purple', 'one-shot': 'yellow' };
  const TREE = [
    { id: 'nine', name: 'Nine Lanterns', kids: [{ id: 'adv', name: 'Adventures', kids: [] }, { id: 'sup', name: 'Supplements', kids: [] }] },
    { id: 'hollow', name: 'Hollow Star', kids: [{ id: 'ships', name: 'Ships and stations', kids: [] }] },
    { id: 'quick', name: 'One evening', kids: [] },
  ];
  const BOOKS = [
    ['Ashfall Bestiary', 212, '3 Nov 2026', '27 Dec 2026', 41, ['bestiary'], 'sup'],
    ['Caravans of the Glass Waste', 96, '3 Nov 2026', '14 Dec 2026', 12, ['adventure'], 'adv'],
    ['Hollow Star Crew Manual', 148, '18 Nov 2026', '28 Dec 2026', 88, ['core rules', 'horror'], 'hollow'],
    ['Nine Lanterns Core Rules', 341, '3 Nov 2026', '29 Dec 2026', 164, ['core rules'], 'nine'],
    ['A Quiet Keep', 18, '2 Dec 2026', '–', 0, ['one-shot'], 'quick'],
    ['Saltmarrow Gazetteer', 187, '3 Nov 2026', '9 Dec 2026', 7, [], 'sup'],
    ['Station Nemea', 54, '18 Nov 2026', '20 Dec 2026', 23, ['horror', 'one-shot'], 'ships'],
    ['The Drowned Archive', 73, '3 Nov 2026', '21 Dec 2026', 30, ['adventure', 'horror'], 'adv'],
    ['Wardens of the Low Moon', 129, '24 Nov 2026', '–', 0, ['adventure'], 'adv'],
  ].map(([title, size, added, opened, page, tags, col], id) => ({ id, title, size, added, opened, page, tags, col }));
  const LOST = { id: 99, title: 'Lantern Roads (draft)', size: 31, added: '3 Nov 2026', opened: '8 Nov 2026', page: 0, tags: [], col: 'sup', gone: true };

  const within = (node) => [node.id, ...node.kids.flatMap(within)];
  const flat = (nodes, trail = '') => nodes.flatMap((n) => [{ ...n, path: trail + n.name }, ...flat(n.kids, `${trail}${n.name} / `)]);
  const COLS = Object.fromEntries(flat(TREE).map((n) => [n.id, n]));
  const countIn = (node) => BOOKS.filter((b) => within(node).includes(b.col)).length;

  const btn = (label, cls = '', extra = '', icon = '') => `<button type="button" class="btn ${cls}" ${extra}>${icon && ic(icon)}${label}</button>`;
  const ib = (icon, label, cls = '', extra = '', size = 16) => `<button type="button" class="ib ${cls}" aria-label="${label}" title="${label}" ${extra}>${ic(icon, size)}</button>`;
  const ck = (state, label, extra = '') => `<button type="button" role="checkbox" class="ck" aria-checked="${state}" aria-label="${esc(label)}" ${extra}>${ic(state === 'mixed' ? 'minus' : 'check', 12, 3.5)}</button>`;
  const tag = (name, x = '', cls = '') => `<span class="tag ${TAGS[name] || ''} ${cls}">#${name}${x}</span>`;
  const cross = (label, extra = '') => `<button type="button" aria-label="${esc(label)}" ${extra}>${ic('x', 11, 2.5)}</button>`;
  const field = (icon, ph, cls = '', extra = '') => `<label class="field ${cls}">${icon ? ic(icon, 15) : ''}<input placeholder="${ph}" aria-label="${ph}" ${extra}></label>`;
  const seg = (mode) => `<span class="seg" role="radiogroup" aria-label="Match tags">${['All', 'Any'].map((m) => `<button type="button" role="radio" aria-checked="${m === mode}" data-do="mode" data-v="${m}">${m}</button>`).join('')}</span>`;

  function treeRow(node, depth, s) {
    const has = node.kids.length > 0;
    const shut = s.shut.has(node.id);
    const slot = has
      ? `<button type="button" class="slot has ${shut ? 'shut' : ''}" aria-label="${shut ? 'Expand' : 'Collapse'} ${node.name}" aria-expanded="${!shut}" data-do="fold" data-v="${node.id}">${ic('folder', 16, 2, 'kind')}${ic('down', 13, 3, 'chev')}</button>`
      : `<span class="slot">${ic('folder', 16, 2, 'kind')}</span>`;
    const cls = `${s.view === node.id ? 'current' : ''} ${s.hover === node.id ? 'is-hover' : ''}`;
    const row = s.edit === node.id
      ? `<div class="row editing" style="--d:${depth}">${slot}<span class="nm">${node.name}</span></div>`
      : `<div class="row ${cls}" style="--d:${depth}">${depth ? '<i class="guide" style="left:15px"></i>' : ''}${slot}<button type="button" class="nm" data-do="view" data-v="${node.id}">${node.name}</button><span class="tools">${ib('plus', 'New collection inside', 'small', '', 13)}${ib('pencil', 'Rename', 'small', '', 12)}${ib('x', 'Delete', 'small', '', 13)}</span><span class="ct">${countIn(node)}</span></div>`;
    return row + (shut ? '' : node.kids.map((k) => treeRow(k, depth + 1, s)).join(''));
  }

  const plainRow = (s, id, icon, name, count) =>
    `<div class="row ${s.view === id ? 'current' : ''}"><span class="slot">${ic(icon, 16, 2, 'kind')}</span><button type="button" class="nm" data-do="view" data-v="${id}">${name}</button><span class="ct">${count}</span></div>`;

  const sidebar = (s) => `<nav class="side" aria-label="Library">
    <div>${plainRow(s, 'all', 'library', 'All books', BOOKS.length)}${plainRow(s, 'missing', 'lost', 'Missing', 1)}</div>
    <div><div class="head"><h3>Collections</h3>${ib('plus', 'New collection', 'small', '', 14)}</div>${TREE.map((n) => treeRow(n, 0, s)).join('')}</div>
    <div><div class="head"><h3>Tags</h3>${s.tags.size > 1 ? seg(s.mode) : ''}</div>${Object.keys(TAGS).map((t) =>
      `<div class="row ${s.tags.has(t) ? 'on' : ''}"><span class="slot">${ic('tag', 14, 2, 'kind')}</span><button type="button" class="nm" aria-pressed="${s.tags.has(t)}" data-do="tag" data-v="${t}">#${t}</button><span class="ct">${BOOKS.filter((b) => b.tags.includes(t)).length}</span></div>`).join('')}</div>
  </nav>`;

  function visible(s) {
    let list = s.view === 'all' ? BOOKS : s.view === 'missing' ? [LOST] : BOOKS.filter((b) => within(COLS[s.view]).includes(b.col));
    const tags = [...s.tags];
    if (tags.length) list = list.filter((b) => (s.mode === 'All' ? tags.every((t) => b.tags.includes(t)) : tags.some((t) => b.tags.includes(t))));
    if (s.q) list = list.filter((b) => b.title.toLowerCase().includes(s.q.toLowerCase()));
    const by = { Title: (a, b) => a.title.replace(/^(A|The) /, '').localeCompare(b.title.replace(/^(A|The) /, '')), Size: (a, b) => b.size - a.size };
    return [...list].sort(by[s.sort]);
  }

  function table(s, list) {
    const all = list.length > 0 && list.every((b) => s.sel.has(b.id));
    const some = list.some((b) => s.sel.has(b.id));
    return `<table class="tb"><thead><tr><th class="c">${ck(all ? 'true' : some ? 'mixed' : 'false', 'Select all', 'data-do="all"')}</th><th>Title</th><th class="n">Size</th><th class="d wide">Added</th><th class="d opened">Last opened</th></tr></thead><tbody>${list.map((b) =>
      `<tr class="${s.sel.has(b.id) ? 'sel-row' : ''} ${b.gone ? 'gone' : ''} ${s.hover === b.id ? 'is-hover' : ''}" data-do="row" data-v="${b.id}"><td class="c">${ck(s.sel.has(b.id) ? 'true' : 'false', `Select ${b.title}`, `data-do="pick" data-v="${b.id}"`)}</td><td><div class="t"><b title="${esc(b.title)}">${esc(b.title)}</b>${b.gone ? '<span class="badge">Missing</span>' : ''}${b.page ? `<span class="cnt">p. ${b.page}</span>` : ''}${b.tags.map((t) => tag(t)).join('')}</div></td><td class="n">${b.size} MB</td><td class="d wide">${b.added}</td><td class="d opened">${b.opened}</td></tr>`).join('')}</tbody></table>`;
  }

  const select = (id, label, options, cls = '', extra = '') => `<span class="sel ${cls}"><select id="${id}" aria-label="${label}" ${extra}>${options}</select>${ic('updown', 13)}</span>`;

  function inspector(s, uid) {
    const books = [...BOOKS, LOST].filter((b) => s.sel.has(b.id));
    const one = books.length === 1 ? books[0] : null;
    const tally = (values) => [...values.reduce((m, v) => m.set(v, (m.get(v) || 0) + 1), new Map())];
    const part = (n) => (n < books.length ? ` (${n}/${books.length})` : '');
    const tags = tally(books.flatMap((b) => b.tags));
    const cols = tally(books.map((b) => b.col));
    return `<aside class="insp" aria-label="Selected books">
      <div class="top"><h2>${one ? esc(one.title) : `${books.length} books selected`}</h2>${ib('x', 'Clear selection', 'small', 'data-do="clear"', 15)}</div>
      ${one ? `<p class="path">~/Drive/TTRPG/${COLS[one.col].path.replaceAll(' / ', '/')}/${esc(one.title)}.pdf</p>` : ''}
      ${one?.gone ? `<div class="callout">${ic('alert')}<span>This file can’t be found. It comes back with its tags if the file returns.</span></div>${btn('Forget book…', 'danger')}` : ''}
      <section><div class="head"><h3>Tags</h3></div>${tags.length ? `<div class="chips">${tags.map(([t, n]) => tag(t + part(n), cross(`Remove ${t}`), `${TAGS[t]} ${n < books.length ? 'partial' : ''}`)).join('')}</div>` : ''}${field('', books.length > 1 ? 'Add a tag to all' : 'Add a tag', '', `id="${uid}-tag"`)}</section>
      <section><div class="head"><h3>Collections</h3></div><div class="chips">${cols.map(([c, n]) => `<span class="tag plain ${n < books.length ? 'partial' : ''}">${COLS[c].name}${part(n)}${cross(`Remove from ${COLS[c].name}`)}</span>`).join('')}</div>${select(`${uid}-col`, 'Add to collection', `<option>Add to collection…</option>${Object.values(COLS).map((c) => `<option>${c.path}</option>`).join('')}`, 'block')}</section>
    </aside>`;
  }

  const breakdown = (r) => r.dice.map((d) => (d.kept ? d.v : `<s>${d.v}</s>`)).join(', ');
  const dice = (rolls, uid, typed = '', bad = false) => `<div class="dice" role="group" aria-label="Dice roller"><div class="top"><h2>Dice</h2>${ib('x', 'Close dice roller', 'small', 'data-do="dice"', 15)}</div>
    <div class="res" aria-live="polite"><div class="total">${rolls[0].total}</div><span>${rolls[0].name}</span><span>[${breakdown(rolls[0])}]${rolls[0].mod ? ` ${rolls[0].mod < 0 ? '−' : '+'} ${Math.abs(rolls[0].mod)}` : ''}</span></div>
    <div class="quick">${['d4', 'd6', 'd8', 'd10', 'd12', 'd20', 'd100', 'Adv', 'Dis'].map((d) => btn(d, '', `data-do="roll" data-v="${d}"`)).join('')}</div>
    <form>${field('', '2d6+3, 4d6kh3', bad ? 'is-error' : '', `id="${uid}-dice" autocomplete="off" value="${esc(typed)}" ${bad ? 'aria-invalid="true"' : ''}`)}${btn('Roll', 'primary').replace('type="button"', 'type="submit"')}</form>
    <div><div class="head" style="padding:0 0 2px"><h3>Recent</h3></div>${rolls.slice(1, 4).map((r) => `<button type="button" class="past" data-do="roll" data-v="${r.name}"><span>${r.name}</span><b>${r.total}</b></button>`).join('')}</div></div>`;
  const ROLLS = [
    { name: '2d6+3', total: 12, mod: 3, dice: [{ v: 4, kept: true }, { v: 5, kept: true }] },
    { name: 'Adv', total: 17, dice: [{ v: 17, kept: true }, { v: 6, kept: false }] },
    { name: 'd100', total: 42, dice: [{ v: 42, kept: true }] },
    { name: 'd8', total: 3, dice: [{ v: 3, kept: true }] },
  ];
  const die = (n) => 1 + Math.floor(Math.random() * n);
  function rollDice(name) {
    if (name === 'Adv' || name === 'Dis') {
      const pair = [die(20), die(20)];
      const keep = name === 'Adv' ? Math.max(...pair) : Math.min(...pair);
      const at = pair.indexOf(keep);
      return { name, total: keep, dice: pair.map((v, i) => ({ v, kept: i === at })) };
    }
    const m = /^(\d{0,2})d(\d{1,4}|%)(?:k([hl])(\d{1,2}))?([+-]\d{1,4})?$/i.exec(name.replace(/\s/g, ''));
    const n = Number(m?.[1] || 1), sides = m?.[2] === '%' ? 100 : Number(m?.[2]), keep = Number(m?.[4] || n), mod = Number(m?.[5] || 0);
    if (!m || n < 1 || sides < 1 || keep < 1 || keep > n) return null;
    const rolled = Array.from({ length: n }, () => ({ v: die(sides), kept: false }));
    [...rolled].sort((a, b) => (m[3]?.toLowerCase() === 'l' ? a.v - b.v : b.v - a.v)).slice(0, keep).forEach((d) => { d.kept = true; });
    return { name, mod, dice: rolled, total: rolled.reduce((a, d) => a + (d.kept ? d.v : 0), mod) };
  }

  const MAP = `<svg viewBox="0 0 360 130" aria-hidden="true"><rect width="360" height="130" fill="#1f4a48"/><path d="M0 92C60 70 90 104 150 86s90-40 210-18v62H0z" fill="#2f6b66"/><path d="M0 112c80-18 140 8 210-8s90-14 150-4v30H0z" fill="#d9b36c"/><path d="M204 84V38l16-14 16 14v46z" fill="#f1e2bf"/><path d="M220 24l16 14v46h-16z" fill="#c9a765"/><path d="M214 84V68a6 6 0 0 1 12 0v16z" fill="#1f4a48"/><circle cx="72" cy="34" r="13" fill="#f1e2bf"/></svg>`;
  const SHEET = `<div class="sheet">${MAP}<h4>The Drowned Archive</h4><div><p>The tower stands knee-deep in the tide. Twice a day the sea climbs the stair and takes back a shelf of books.</p><p>Characters who arrive at low water have three hours before the lower hall floods.</p><p><b>Lower hall.</b> Six reading desks, bolted down. The lamps still burn, green and cold.</p><p><b>Archivist.</b> She will trade one true answer for one book returned dry.</p></div></div>`;
  const reader = (s, uid) => `<div class="read"><div class="bar">${ib('back', 'Back to library', '', 'data-do="screen" data-v="library"')}${ib('panel', 'Outline', '', `aria-pressed="${s.outline}" data-do="outline"`)}<h2>The Drowned Archive</h2><label class="field pg"><input id="${uid}-pg" aria-label="Page number" value="30"></label><span class="cnt" style="padding:0 6px">of 64</span><span class="sep opt"></span>${ib('minus', 'Zoom out', 'opt')}<span class="cnt opt">110%</span>${ib('plus', 'Zoom in', 'opt')}${ib('fit', 'Fit width', 'opt')}<span class="sep"></span>${ib('dices', 'Dice roller', '', 'data-do="dice"')}</div>
    <div class="body ${s.outline ? '' : 'solo'}">${s.outline ? `<nav class="out" aria-label="Outline">${[['Background', 0], ['The tower', 0], ['Lower hall', 1, 1], ['Flooded stair', 1], ['Lamp room', 1], ['Tides and time', 0], ['The archivist', 0]].map(([n, d, on]) => `<div class="row ${on ? 'current' : ''}" style="--d:${d}"><button type="button" class="nm">${n}</button></div>`).join('')}</nav>` : ''}<div class="stage">${SHEET}</div></div></div>`;

  const empty = () => `<div class="empty"><h2>Your shelf is empty</h2><p>Add a folder of PDFs to get started. Files stay where they are and are never changed.</p>${btn('Add folder', 'primary', '', 'plus')}</div>`;

  const fresh = (over = {}) => ({ view: 'all', tags: new Set(), mode: 'All', shut: new Set(), sel: new Set(), hover: null, edit: null, q: '', sort: 'Title', dice: false, outline: true, screen: 'library', rolls: ROLLS, typed: '', bad: false, ...over });

  function library(s, uid) {
    const list = visible(s);
    const title = s.view === 'all' ? 'All books' : s.view === 'missing' ? 'Missing books' : COLS[s.view].path;
    const filtering = s.q || s.tags.size > 0;
    return `<div class="lib ${s.sel.size ? 'insp-on' : ''}">${sidebar(s)}<main>
      <div class="bar"><h2>${title}</h2>${ib('refresh', 'Rescan')}${ib('dices', 'Dice roller', '', `aria-pressed="${s.dice}" data-do="dice"`)}${btn('Add folder', 'primary', '', 'plus')}</div>
      <div class="tools-bar">${field('search', 'Filter by title', 'search', `id="${uid}-q" value="${esc(s.q)}"`)}<span class="sort">${select(`${uid}-sort`, 'Sort', ['Title', 'Size'].map((o) => `<option ${o === s.sort ? 'selected' : ''}>${o}</option>`).join(''))}</span>${filtering ? btn('Clear', 'ghost', 'data-do="reset"') : ''}<span class="grow"></span><span class="cnt">${list.length} book${list.length === 1 ? '' : 's'}</span></div>
      ${list.length ? table(s, list) : '<div class="empty"><p>No books match these filters.</p></div>'}</main>${s.sel.size ? inspector(s, uid) : ''}</div>`;
  }

  const S = fresh({ sel: new Set([7]) });
  const look = { sys: 'shelf', mode: 'light', accent: 'rust', titles: 'own' };
  function drawHero() {
    const hero = $('hero');
    const active = document.activeElement;
    const keep = hero.contains(active) ? { id: active.id, sel: `[data-do="${active.dataset.do}"][data-v="${active.dataset.v}"]`, at: active.selectionStart } : null;
    const scroll = ['.lib main', '.side', '.insp'].map((q) => [q, hero.querySelector(q)?.scrollTop]);
    const mixed = look.sys === 'shelf';
    Object.assign(hero.dataset, look, { sys: mixed ? 'obsidian' : look.sys, mix: mixed ? 'shelf' : 'none' });
    hero.innerHTML = (S.screen === 'reader' ? reader(S, 'hero') : library(S, 'hero')) + (S.dice ? dice(S.rolls, 'hero', S.typed, S.bad) : '');
    for (const [q, top] of scroll) if (top && hero.querySelector(q)) hero.querySelector(q).scrollTop = top;
    if (keep) {
      const target = keep.id ? $(keep.id) : hero.querySelector(keep.sel);
      target?.focus({ preventScroll: true });
      if (keep.id && keep.at != null && target?.setSelectionRange) target.setSelectionRange(keep.at, keep.at);
    }
  }
  const flip = (set, v) => { if (!set.delete(v)) set.add(v); };
  const DO = {
    view: (v) => { S.view = v; S.sel.clear(); },
    fold: (v) => flip(S.shut, v),
    tag: (v) => flip(S.tags, v),
    mode: (v) => { S.mode = v; },
    pick: (v) => flip(S.sel, Number(v)),
    row: (v, e) => {
      const id = Number(v);
      if (e.metaKey || e.ctrlKey) return flip(S.sel, id);
      const only = S.sel.size === 1 && S.sel.has(id);
      S.sel = new Set(only ? [] : [id]);
    },
    all: () => { const list = visible(S); S.sel = new Set(list.every((b) => S.sel.has(b.id)) ? [] : list.map((b) => b.id)); },
    clear: () => S.sel.clear(),
    reset: () => { S.tags.clear(); S.q = ''; },
    dice: () => { S.dice = !S.dice; },
    roll: (v) => {
      const result = rollDice(v);
      S.bad = !result;
      if (result) S.rolls = [result, ...S.rolls].slice(0, 6);
    },
    outline: () => { S.outline = !S.outline; },
    screen: (v) => { S.screen = v; $('o-library').checked = v === 'library'; },
  };
  $('hero').addEventListener('click', (e) => {
    const el = e.target.closest('[data-do]');
    if (!el || !DO[el.dataset.do]) return;
    DO[el.dataset.do](el.dataset.v, e);
    drawHero();
  });
  $('hero').addEventListener('submit', (e) => {
    e.preventDefault();
    DO.roll(S.typed);
    drawHero();
  });
  $('hero').addEventListener('input', (e) => {
    if (e.target.id === 'hero-dice') S.typed = e.target.value;
    if (e.target.id === 'hero-q') { S.q = e.target.value; drawHero(); }
    if (e.target.id === 'hero-sort') { S.sort = e.target.value; drawHero(); }
  });
  $('controls').addEventListener('change', (e) => {
    if (e.target.name === 'screen') S.screen = e.target.value;
    else look[e.target.name] = e.target.value;
    if (e.target.name === 'sys') {
      look.accent = look.sys === 'shelf' ? 'rust' : 'own';
      $(look.accent === 'rust' ? 'o-rust' : 'o-own').checked = true;
    }
    drawHero();
  });

  const cells = (render, only = SCOPES) => only.map(([sys, mode]) => `<figure><figcaption>${NAME[sys]}, ${mode}</figcaption><div class="ds spec" data-sys="${sys}" data-mode="${mode}">${render(`${sys}-${mode}`, sys, mode)}</div></figure>`).join('');
  const states = (rows) => `<div class="st">${rows.map(([name, html]) => `<span class="cnt">${name}</span><div>${html}</div>`).join('')}</div>`;

  $('atoms-buttons').innerHTML = cells(() => states([
    ['Rest', btn('Add folder', 'primary') + btn('Rescan') + btn('Forget…', 'danger') + btn('Clear', 'ghost') + ib('dices', 'Dice')],
    ['Hover', btn('Add folder', 'primary is-hover') + btn('Rescan', 'is-hover') + btn('Forget…', 'danger is-hover') + btn('Clear', 'ghost is-hover') + ib('dices', 'Dice', 'is-hover')],
    ['Pressed', btn('Add folder', 'primary is-active') + btn('Rescan', 'is-active') + btn('Forget…', 'danger is-active') + btn('Clear', 'ghost is-hover') + ib('dices', 'Dice', 'is-active')],
    ['Focus', btn('Add folder', 'primary is-focus') + btn('Rescan', 'is-focus') + btn('Forget…', 'danger is-focus') + btn('Clear', 'ghost is-focus') + ib('dices', 'Dice', 'is-focus')],
    ['Disabled', btn('Add folder', 'primary', 'disabled') + btn('Rescan', '', 'disabled') + btn('Forget…', 'danger', 'disabled')],
  ]));
  $('atoms-inputs').innerHTML = cells((uid) => states([
    ['Search', field('search', 'Filter by title', 'search')],
    ['Focus', field('', 'Add a tag', 'is-focus')],
    ['Error', field('', '2d6+3', 'is-error', 'value="2d6++"')],
    ['Select', select(`${uid}-as`, 'Sort', '<option>Date added</option>') + select(`${uid}-ab`, 'Collection', '<option>Add to collection…</option>', 'block')],
    ['Checkbox', ck('false', 'Off') + ck('true', 'On') + ck('mixed', 'Mixed') + ck('false', 'Focused', '').replace('class="ck"', 'class="ck is-focus"')],
    ['Toggle', seg('All')],
  ]));
  $('atoms-tags').innerHTML = cells(() => states([
    ['Tag', `<div class="chips">${Object.keys(TAGS).map((t) => tag(t)).join('')}</div>`],
    ['Removable', `<div class="chips">${tag('horror', cross('Remove horror'))}<span class="tag plain">Adventures${cross('Remove from Adventures')}</span></div>`],
    ['On some', tag('adventure (2/5)', cross('Remove adventure'), 'partial')],
    ['Count', '<span class="cnt">128</span><span class="badge">Missing</span>'],
    ['Tooltip', '<span class="tip">New collection inside</span>'],
  ]));
  $('atoms-float').innerHTML = cells(() => `<div class="stack"><div class="menu"><div class="is-hover">${ic('book', 15)}Open<span class="kb">↵</span></div><div>${ic('pencil', 15)}Rename</div><div>${ic('folder', 15)}Add to…</div><div class="warn">${ic('x', 15)}Delete</div></div><div class="note">4 added · 1 missing</div><div class="callout">${ic('alert')}<span>Couldn’t reach /Volumes/Drive. Its books were left as they were.</span></div></div>`);

  $('org-side').innerHTML = cells(() => sidebar(fresh({ view: 'adv', hover: 'hollow', edit: 'quick', tags: new Set(['horror', 'one-shot']), mode: 'Any' })));
  $('org-insp').innerHTML = cells((uid) => inspector(fresh({ sel: new Set([7]) }), uid) + '<div class="rule"></div>' + inspector(fresh({ sel: new Set([1, 7, 8]) }), `${uid}-m`));
  $('org-table').innerHTML = cells(() => table(fresh({ sel: new Set([2, 3]), hover: 5 }), [...BOOKS.slice(0, 7), LOST]));
  $('org-dice').innerHTML = cells((uid) => dice(ROLLS, uid));
  $('org-read').innerHTML = cells((uid) => reader(fresh(), uid));
  $('org-empty').innerHTML = cells(() => empty());

  const ref = Object.fromEntries(SCOPES.map(([sys, mode]) => {
    const el = document.createElement('div');
    Object.assign(el.dataset, { sys, mode });
    el.hidden = true;
    document.body.append(el);
    return [`${sys}-${mode}`, getComputedStyle(el)];
  }));
  const val = (sys, mode, token) => ref[`${sys}-${mode}`].getPropertyValue(token).trim();
  const swatch = (sys, mode, token) => {
    const v = val(sys, mode, token);
    return `<span class="sw"><i style="--c:${v};--under:${val(sys, mode, '--bg-page')}"></i><code>${v}</code></span>`;
  };
  const TOKENS = [
    ['Surfaces', [
      ['--bg-page', '--bg', '--background-primary', 'background.primary'],
      ['--bg-side', '--surface', '--background-secondary', 'background.secondary'],
      ['--bg-panel', '--surface', '--background-secondary', 'background.elevated'],
      ['--bg-pop', '--surface', '--menu-background', 'popoverBackground'],
      ['--bg-field', '--surface', '--background-modifier-form-field', 'background.secondaryTranslucent'],
      ['--bg-canvas', '--canvas', '--pdf-background', 'ours, from background.tertiary; page colour in dark'],
    ]],
    ['States', [
      ['--hover', '--surface-2', '--background-modifier-hover', 'background.interactiveTranslucent'],
      ['--pressed', 'none', 'same as hover', 'computed: interactiveTranslucent, alpha ×2'],
      ['--nav-selected', 'accent at 14%', '--nav-item-background-active', 'background.interactiveTranslucent'],
      ['--btn-active', 'none', 'none (no pressed rule)', 'computed: interactiveTranslucent, alpha ×1.5'],
      ['--row-hover', '--surface-2', 'ours: tables have no row hover', 'ours: tableRowHoveredBackground'],
      ['--row-selected', 'accent at 12%', 'ours: --nav-item-background-selected', 'palette.uiBlue.200'],
      ['--btn-bg', '--surface', '--interactive-normal', 'none (outline button)'],
      ['--btn-hover', '--surface-2', '--interactive-hover', 'background.interactiveTranslucent'],
    ]],
    ['Text', [
      ['--text', '--text', '--text-normal', 'text.primary'],
      ['--text-2', '--text-muted', '--text-muted', 'text.secondary'],
      ['--text-3', 'none', '--text-faint', 'text.tertiary'],
      ['--text-nav', '--text', '--nav-item-color', 'text.accentPrimary'],
    ]],
    ['Lines', [
      ['--line', '--border', '--background-modifier-border', 'border.secondary'],
      ['--line-strong', '--border', '--background-modifier-border-hover', 'border.primary'],
      ['--line-field', '--border', '--background-modifier-border', 'border.primaryTranslucent'],
      ['--line-check', 'native', '--checkbox-border-color', 'border.strongTranslucent'],
    ]],
    ['Accent and danger', [
      ['--accent', '--accent', '--interactive-accent', 'blue.background.accentPrimary'],
      ['--accent-hover', 'brightness 1.08', '--interactive-accent-hover', 'blueButtonHoveredBackground'],
      ['--accent-active', 'none', 'none (hover colour stays)', 'blueButtonPressedBackground'],
      ['--on-accent', '--accent-text', '--text-on-accent', 'always-white constant'],
      ['--accent-text', '--accent', '--text-accent', 'blue.text.accentPrimary'],
      ['--accent-soft', 'none', '--background-modifier-active-hover', 'blue.background.secondaryTranslucent'],
      ['--danger-bg', 'none', '--background-modifier-error at 10%', 'red.background.accentPrimary'],
      ['--danger-hover', 'none', 'same as rest', 'computed: lightness +5'],
      ['--danger-text', '--danger', '--text-error', 'red.text.secondary'],
    ]],
  ];
  $('tokens').insertAdjacentHTML('beforeend', TOKENS.map(([group, rows]) => `<tbody><tr class="grp"><th colspan="4">${group}</th></tr>${rows.map(([t, now, o, n]) =>
    `<tr><td><code class="tk">${t}</code></td><td>${now.startsWith('--') ? `<code>${now}</code>` : now}</td>${[['obsidian', o], ['notion', n]].map(([sys, src]) => `<td><div class="pair">${swatch(sys, 'light', t)}${swatch(sys, 'dark', t)}</div><small class="${/^(ours|computed)/.test(src) ? 'mine' : ''}">${src}</small></td>`).join('')}</tr>`).join('')}</tbody>`).join(''));

  const TYPE = {
    'Shelf before': [['Page title', 24, 600, 1.15, 1], ['Empty shelf', 20, 600, 1.45, 1], ['Panel title', 16, 600, 1.3, 1], ['Body and controls', 14, 400, 1.45], ['Notices, outline', 13, 400, 1.45], ['Counts, chips', 12, 400, 1.45], ['Section headings, capitals', 11, 600, 1.45]],
    Obsidian: [['Heading 1', 25.89, 700, 1.2], ['Heading 2', 23.39, 680, 1.2], ['--font-ui-large', 20, 400, 1.3], ['--font-ui-medium', 15, 400, 1.3], ['--font-ui-small, most controls', 13, 400, 1.3], ['--font-ui-smaller', 12, 400, 1.3]],
    Notion: [['Database title', 32, 700, 1.2], ['titleXl', 26, 400, 1.23], ['title', 20, 400, 1.25], ['bodyLg', 16, 400, 1.5], ['body, most controls', 14, 400, 1.43], ['bodySm', 13, 400, 1.38], ['caption', 12, 400, 1.33]],
  };
  const SPACE = { 'Shelf before': [4, 8, 12, 16, 24], Obsidian: [2, 4, 6, 8, 12, 16, 20, 24, 32, 36, 40, 48, 64, 72], Notion: [2, 4, 6, 8, 10, 12, 16] };
  const SPACE_NOTE = { 'Shelf before': '--space-1 to --space-5', Obsidian: '--size-2-* and --size-4-*', Notion: 'No named scale. These recur in its code.' };
  const RADIUS = {
    'Shelf before': [[6, 'Everything'], [10, 'Dice panel'], [99, 'Tag chips']],
    Obsidian: [[4, 'Menu rows, checkbox'], [8, 'Controls, rows, menus'], [12, 'Tooltip, prompt'], [24, 'Dialogs'], [99, 'Tags, search']],
    Notion: [[3, 'Checkbox'], [4, 'Tags'], [6, 'Controls, rows'], [8, 'Toast'], [10, 'Popovers'], [12, 'Dialogs'], [99, 'Filter pills']],
  };
  const trio = (data, render) => Object.entries(data).map(([who, rows]) => `<div><h4>${who}</h4>${render(rows, who)}</div>`).join('');
  $('type').innerHTML = trio(TYPE, (rows) => rows.map(([use, px, w, lh, serif]) => `<div class="ty"><span style="font:${w} ${px}px/${lh} ${serif ? '\'Iowan Old Style\',Palatino,Georgia,serif' : '-apple-system,system-ui,sans-serif'}">Drowned Archive</span><small>${use}<br>${px}px, ${w}, line height ${lh}</small></div>`).join(''));
  $('space').innerHTML = trio(SPACE, (rows, who) => `<div class="sp">${rows.map((n) => `<span><i style="width:${n}px;height:${n}px"></i>${n}</span>`).join('')}</div><small>${SPACE_NOTE[who]}</small>`);
  $('radius').innerHTML = trio(RADIUS, (rows) => `<div class="rd">${rows.map(([r, use]) => `<span><i style="border-radius:${r}px 0 0 0"></i><b>${r === 99 ? 'Full' : `${r}px`}</b><small>${use}</small></span>`).join('')}</div>`);

  const DIALOG = {
    'obsidian-light': ['0px 1.8px 7.3px rgba(0,0,0,0.071), 0px 6.3px 24.7px rgba(0,0,0,0.112), 0px 15px 30px rgba(0,0,0,0.1), 0 0 0 1px #dadada', '#ffffff', 24, '--shadow-l'],
    'obsidian-dark': ['0px 1.8px 7.3px rgba(0,0,0,0.071), 0px 6.3px 24.7px rgba(0,0,0,0.112), 0px 30px 90px rgba(0,0,0,0.2), 0 0 0 1px #3f3f3f', '#1c1c1c', 24, '--shadow-l'],
    'notion-light': ['0px 24px 48px 0px #1919193d, 0px 4px 12px 0px #19191924, 0px 0px 0px 1px #2a1c0012', '#ffffff', 12, 'shadow.outline.scrim'],
    'notion-dark': ['0px 0px 0px 1px #383836, 0px 24px 48px 0px #191919a3, 0px 4px 12px 0px #1919198f', '#202020', 12, 'shadow.outline.scrim'],
  };
  const POP = { 'obsidian-light': '--shadow-s', 'obsidian-dark': '--shadow-s', 'notion-light': 'shadow.outline.md', 'notion-dark': 'shadow.outline.lg' };
  $('depth').innerHTML = cells((uid) => `<div class="dp"><div style="background:var(--bg-pop);box-shadow:var(--shadow-pop);border-radius:var(--r-pop)">Menu<small>${POP[uid]}</small></div><div style="background:${DIALOG[uid][1]};box-shadow:${DIALOG[uid][0]};border-radius:${DIALOG[uid][2]}px">Dialog<small>${DIALOG[uid][3]}</small></div></div>`);

  const EXT = [['red', '#e93147', '#fb464c'], ['orange', '#ec7500', '#e9973f'], ['yellow', '#e0ac00', '#e0de71'], ['green', '#08b94e', '#44cf6e'], ['cyan', '#00bfbc', '#53dfdd'], ['blue', '#086ddd', '#027aff'], ['purple', '#7852ee', '#a882ff'], ['pink', '#d53984', '#fa99cd']];
  const PILLS = [['gray', '#494846', '#1c13011c', '#f0efed', '#fffceb4e'], ['brown', '#584437', '#7f330028', '#f5ede9', '#ffb8845d'], ['orange', '#6a4222', '#c4580034', '#fbebde', '#ff8f477b'], ['yellow', '#655121', '#d19c0048', '#f9f3dc', '#ffbc3575'], ['green', '#2a533c', '#00602628', '#e8f1ec', '#71ffaf56'], ['blue', '#264a72', '#0076d934', '#e5f2fc', '#51a6ff7e'], ['purple', '#553b69', '#5c00a324', '#f3ebf9', '#d093ff6d'], ['pink', '#68354e', '#b7004e27', '#fae9f1', '#ff85c06d'], ['red', '#6d3531', '#ce18002a', '#fce9e7', '#ff746986']];
  $('palette').innerHTML = cells((uid, sys, mode) => {
    const dark = mode === 'dark';
    return `<div class="pl">${sys === 'obsidian'
      ? EXT.map(([n, l, d]) => `<i style="background:${dark ? d : l}"></i><span>${n}</span><code>${dark ? d : l}</code>`).join('')
      : PILLS.map(([n, lf, lb, df, db]) => `<span class="tag" style="background:${dark ? db : lb};color:${dark ? df : lf}">${n}</span><code>${dark ? df : lf}</code><code>${dark ? db : lb}</code>`).join('')}</div>`;
  });

  const SIZES = [['Sidebar row', 26, '--row-h'], ['Table row', 37, '--table-row-h'], ['Button', 30, '--control-h'], ['Header bar', 47, '--bar-h'], ['Indent per level', 14, '--indent'], ['Corner radius', 6, '--r-control'], ['UI text', 14, '--fs-ui']];
  $('sizes').innerHTML = SIZES.map(([name, now, t]) => {
    const o = parseFloat(val('obsidian', 'light', t)), n = parseFloat(val('notion', 'light', t));
    return `<div class="sz"><b>${name}</b>${[['Shelf before', now, 's'], ['Obsidian', o, 'o'], ['Notion', n, 'n']].map(([who, v, c]) => `<span>${who}</span><i class="${c}"><u style="width:${(v / 47) * 100}%"></u></i><em>${v}px</em>`).join('')}</div>`;
  }).join('');

  const parse = (c) => {
    if (c.startsWith('#')) return [1, 3, 5, 7].map((i) => (i < c.length ? parseInt(c.slice(i, i + 2), 16) / (i === 7 ? 255 : 1) : 1));
    const p = c.match(/[\d.]+/g).map(Number);
    return [p[0], p[1], p[2], p[3] ?? 1];
  };
  const over = (top, under) => [0, 1, 2].map((i) => top[i] * top[3] + under[i] * (1 - top[3])).concat(1);
  const lum = (c) => { const [r, g, b] = c.map((v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  const ratio = (fg, layers) => {
    const bg = layers.map(parse).reduce((u, t) => over(t, u));
    const [a, b] = [lum(over(parse(fg), bg)), lum(bg)].sort((x, y) => y - x);
    return (a + 0.05) / (b + 0.05);
  };
  const RING = { 'obsidian-light': '#bdbdbd', 'obsidian-dark': '#555555', 'notion-light': '#2383e2', 'notion-dark': '#2383e2' };
  const CHECKS = [
    ['Primary button label', 4.5, '--on-accent', ['--accent'], { 'obsidian-light': ['#ffffff', '#7c49f3'], 'obsidian-dark': ['#ffffff', '#7c49f3'], 'notion-light': ['#ffffff', '#006bc7'], 'notion-dark': ['#ffffff', '#006bc7'] }],
    ['Danger button label', 4.5, '--danger-fg', ['--bg-page', '--danger-bg'], { 'obsidian-light': ['#c41f33'], 'obsidian-dark': ['#ff6b70'], 'notion-light': ['#ffffff', '#c13f36'], 'notion-dark': ['#ffffff', '#c13f36'] }],
    ['Error text', 4.5, '--danger-text', ['--bg-page'], { 'obsidian-light': ['#c9252f'], 'notion-light': ['#c13f36'], 'notion-dark': ['#ff6b70'] }],
    ['Muted text', 4.5, '--text-2', ['--bg-page'], { 'notion-light': ['#6b6864'] }],
    ['Faint text, sidebar', 4.5, '--text-3', ['--bg-side'], { 'obsidian-light': ['#6d6d6d'], 'obsidian-dark': ['#999999'], 'notion-light': ['#706d68'], 'notion-dark': ['#8e8b86'] }],
    ['Tag label', 4.5, '--tag-fg', ['--bg-page', '--tag-bg'], { 'obsidian-light': ['#6e36f2'] }],
    ['Focus ring', 3, null, ['--bg-page'], { 'obsidian-light': ['#7c49f3'], 'obsidian-dark': ['#a68af9'] }],
  ];
  const chip = (fg, layers, need, ring) => {
    const r = ratio(fg, layers);
    const fill = layers.map((l) => `linear-gradient(${l},${l})`).reverse().join(',');
    return `<span class="ch"><i style="background:${fill};color:${fg}">${ring ? `<s style="border-color:${fg}"></s>` : 'Aa'}</i><b>${r.toFixed(2)}</b><small class="${r >= need ? '' : 'bad'}">${r >= need ? 'pass' : 'fail'}</small></span>`;
  };
  $('contrast').innerHTML = CHECKS.map(([name, need, fgT, bgT, fixes]) => `<tr><td><b>${name}</b><br><small>needs ${need}</small></td>${SCOPES.map(([sys, mode]) => {
    const key = `${sys}-${mode}`;
    const fg = fgT ? val(sys, mode, fgT) : RING[key];
    const layers = bgT.map((t) => val(sys, mode, t));
    const fix = fixes[key];
    return `<td>${chip(fg, layers, need, !fgT)}${fix ? `<div class="fx">${chip(fix[0], fix[1] ? [...layers.slice(0, -1), fix[1]] : layers, need, !fgT)}<code>${fix[1] || fix[0]}</code></div>` : ''}</td>`;
  }).join('')}</tr>`).join('');

  for (const el of document.querySelectorAll('.spec :is(button, input, select)')) el.tabIndex = -1;
  drawHero();
}
