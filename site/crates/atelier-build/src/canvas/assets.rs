//! 100% offline, zero-CDN HTML/CSS/JS bundles for Plan Canvas and UI Canvas.
//!
//! Security properties:
//! - Zero external `<script>`, `<link>`, or font URLs.
//! - Zero inline `<script>` blocks: JS is served strictly from same-origin
//!   `/canvas-plan.js` and `/canvas-ui.js` under `script-src 'self'`.
//! - Browser auth uses single-use `#code=...` exchange into an `HttpOnly`
//!   session cookie + per-session CSRF header, immediately scrubbing `location.hash`.
//! - Zero `window.addEventListener('message', ...)` handlers: verdicts and
//!   feedback submissions originate strictly from top-window chrome.

use super::CanvasMode;

pub fn shell_html(mode: CanvasMode) -> String {
    match mode {
        CanvasMode::Plan => PLAN_CANVAS_HTML.to_string(),
        CanvasMode::Ui => UI_CANVAS_HTML.to_string(),
    }
}

const PLAN_CANVAS_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Atelier Plan Canvas</title>
<style>
:root {
  --bg: #f6f3ec; --surface: #fffdf8; --ink: #1e1c1a; --muted: #655f57;
  --line: #ddd5c7; --accent: #9a4a24; --ok: #1f6b45; --warn: #9e4718;
  --font-sans: ui-sans-serif, system-ui, -apple-system, "Segoe UI", sans-serif;
  --font-mono: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
}
* { box-sizing: border-box; }
body { margin: 0; background: var(--bg); color: var(--ink); font-family: var(--font-sans); line-height: 1.55; }
header.chrome {
  position: sticky; top: 0; z-index: 20; display: flex; flex-wrap: wrap; align-items: center;
  gap: 12px; justify-content: space-between; padding: 12px 20px; background: var(--surface);
  border-bottom: 1px solid var(--line);
}
.title-block { display: flex; align-items: center; gap: 10px; min-width: 0; }
.badge { font-size: 12px; padding: 2px 8px; border-radius: 999px; border: 1px solid var(--line); color: var(--muted); }
.badge.live { border-color: var(--ok); color: var(--ok); }
.badge.presence { border-color: var(--accent); color: var(--accent); display: none; }
.actions { display: flex; gap: 8px; flex-wrap: wrap; }
button {
  font: inherit; font-size: 13px; padding: 7px 14px; border-radius: 6px; cursor: pointer;
  border: 1px solid var(--line); background: var(--surface); color: var(--ink);
}
button.primary { background: var(--ok); color: #fff; border-color: var(--ok); }
button.warn { background: var(--warn); color: #fff; border-color: var(--warn); }
main.layout { display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 20px; max-width: 1380px; margin: 20px auto; padding: 0 20px; }
@media (max-width: 960px) { main.layout { grid-template-columns: 1fr; } }
article.doc {
  background: var(--surface); border: 1px solid var(--line); border-radius: 10px;
  padding: 28px 32px; min-height: 70vh; overflow-wrap: anywhere;
}
article.doc [data-ann-block]:hover { outline: 1px dashed var(--accent); outline-offset: 4px; cursor: pointer; }
article.doc pre { background: #f0ece3; padding: 12px; border-radius: 6px; overflow-x: auto; font-family: var(--font-mono); font-size: 13px; }
article.doc code { font-family: var(--font-mono); font-size: 0.92em; }
aside.panel { background: var(--surface); border: 1px solid var(--line); border-radius: 10px; padding: 16px; align-self: start; position: sticky; top: 72px; }
textarea { width: 100%; min-height: 80px; font: inherit; padding: 8px; border: 1px solid var(--line); border-radius: 6px; background: #fff; }
.ann-list { list-style: none; padding: 0; margin: 12px 0; display: flex; flex-direction: column; gap: 8px; }
.ann-item { border: 1px solid var(--line); border-radius: 6px; padding: 8px 10px; font-size: 13px; background: var(--bg); }
.ann-quote { font-family: var(--font-mono); font-size: 11px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.status-msg { font-size: 12px; color: var(--muted); margin-top: 8px; min-height: 18px; }
</style>
</head>
<body>
<header class="chrome" data-canvas-chrome="top">
  <div class="title-block">
    <strong>Atelier Plan Canvas</strong>
    <span class="badge" id="file-label">loading...</span>
    <span class="badge live" id="reload-badge">offline loopback</span>
    <span class="badge presence" id="presence-pill"></span>
  </div>
  <div class="actions">
    <button id="btn-approve" class="primary" type="button">Approve</button>
    <button id="btn-changes" class="warn" type="button">Request Changes</button>
    <button id="btn-comment" type="button">Send Feedback</button>
  </div>
</header>
<main class="layout">
  <article class="doc" id="doc-root"><p>Loading plan document...</p></article>
  <aside class="panel">
    <h3 style="margin-top:0">Review Notes</h3>
    <p style="font-size:13px;color:var(--muted);margin-top:0">Click any paragraph, heading, or list item on the left to anchor an annotation.</p>
    <textarea id="summary-input" placeholder="Overall verdict note or changes requested..."></textarea>
    <ul class="ann-list" id="ann-list"></ul>
    <div class="status-msg" id="status-msg"></div>
  </aside>
</main>
<script src="/canvas-plan.js" defer></script>
</body>
</html>
"##;

pub const PLAN_CANVAS_JS: &str = r##"(() => {
  const nativeFetch = window.fetch.bind(window);
  const hash = new URLSearchParams(location.hash.replace(/^#/, ''));
  const CODE = hash.get('code') || '';
  const LEGACY_TOKEN = hash.get('token') || '';
  if (CODE || LEGACY_TOKEN) history.replaceState(null, '', location.pathname);

  let csrfToken = '';
  const state = { sha256: '', mtimeMs: 0, annotations: [] };
  const docRoot = document.getElementById('doc-root');
  const fileLabel = document.getElementById('file-label');
  const presencePill = document.getElementById('presence-pill');
  const annList = document.getElementById('ann-list');
  const summaryInput = document.getElementById('summary-input');
  const statusMsg = document.getElementById('status-msg');

  function authHeaders(extra) {
    const base = csrfToken
      ? { 'X-Canvas-Csrf': csrfToken }
      : (LEGACY_TOKEN ? { 'Authorization': 'Bearer ' + LEGACY_TOKEN } : {});
    return Object.assign(base, extra || {});
  }

  async function bootstrapAuth() {
    if (!CODE) return true;
    const res = await nativeFetch('/api/exchange', {
      method: 'POST',
      credentials: 'same-origin',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ code: CODE }),
    });
    if (!res.ok) {
      statusMsg.textContent = 'Session bootstrap failed (' + res.status + ')';
      return false;
    }
    const data = await res.json();
    csrfToken = data.csrf || '';
    return true;
  }

  function renderAnnotations() {
    annList.innerHTML = '';
    for (const ann of state.annotations) {
      const li = document.createElement('li');
      li.className = 'ann-item';
      const q = document.createElement('div');
      q.className = 'ann-quote';
      q.textContent = ann.selector + ': ' + ann.quote;
      const body = document.createElement('div');
      body.textContent = ann.comment;
      const del = document.createElement('button');
      del.type = 'button';
      del.textContent = 'Remove';
      del.style.marginTop = '6px';
      del.addEventListener('click', () => {
        state.annotations = state.annotations.filter(a => a.id !== ann.id);
        renderAnnotations();
      });
      li.append(q, body, del);
      annList.appendChild(li);
    }
  }

  function wireBlocks() {
    const nodes = docRoot.querySelectorAll('h1,h2,h3,h4,p,li,pre,blockquote,tr');
    nodes.forEach((el, idx) => {
      el.setAttribute('data-ann-block', String(idx));
      el.addEventListener('click', () => {
        const quote = (el.textContent || '').trim().slice(0, 100);
        const note = window.prompt('Annotation for: "' + quote + '"');
        if (!note || !note.trim()) return;
        state.annotations.push({
          id: 'a-' + Date.now() + '-' + idx,
          selector: el.tagName.toLowerCase() + '[data-ann-block="' + idx + '"]',
          quote,
          comment: note.trim(),
        });
        renderAnnotations();
      });
    });
  }

  async function refreshDoc() {
    const res = await nativeFetch('/api/doc', { credentials: 'same-origin', headers: authHeaders() });
    if (!res.ok) {
      statusMsg.textContent = 'Auth or load error (' + res.status + ')';
      return;
    }
    const data = await res.json();
    fileLabel.textContent = data.path;
    if (data.presence && data.presence.label) {
      presencePill.textContent = data.presence.label;
      presencePill.style.display = 'inline-block';
    } else {
      presencePill.style.display = 'none';
    }
    if (data.sha256 !== state.sha256) {
      state.sha256 = data.sha256;
      state.mtimeMs = data.mtime_ms;
      docRoot.innerHTML = data.html;
      wireBlocks();
    }
  }

  async function submitVerdict(verdict) {
    const payload = {
      verdict,
      summary: summaryInput.value.trim(),
      annotations: state.annotations,
    };
    const res = await nativeFetch('/api/feedback', {
      method: 'POST',
      credentials: 'same-origin',
      headers: authHeaders({ 'Content-Type': 'application/json' }),
      body: JSON.stringify(payload),
    });
    if (!res.ok) {
      statusMsg.textContent = 'Submit failed (' + res.status + ')';
      return;
    }
    const saved = await res.json();
    statusMsg.textContent = 'Queued ' + verdict + ' (item #' + saved.id + ') for two-phase agent delivery.';
    summaryInput.value = '';
    state.annotations = [];
    renderAnnotations();
  }

  document.getElementById('btn-approve').addEventListener('click', () => submitVerdict('approve'));
  document.getElementById('btn-changes').addEventListener('click', () => submitVerdict('request_changes'));
  document.getElementById('btn-comment').addEventListener('click', () => submitVerdict('comment'));

  bootstrapAuth().then((ok) => {
    if (!ok) return;
    refreshDoc();
    setInterval(refreshDoc, 1500);
  });
})();
"##;

const UI_CANVAS_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Atelier UI Canvas</title>
<style>
:root {
  --bg: #17181c; --panel: #202228; --ink: #ecebe7; --muted: #9a9da6;
  --line: #323540; --accent: #d97736; --ok: #2c9661;
  --font-sans: ui-sans-serif, system-ui, -apple-system, "Segoe UI", sans-serif;
  --font-mono: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
}
* { box-sizing: border-box; }
body { margin: 0; background: var(--bg); color: var(--ink); font-family: var(--font-sans); height: 100vh; display: flex; flex-direction: column; overflow: hidden; }
header.chrome {
  display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-wrap: wrap;
  padding: 8px 14px; background: var(--panel); border-bottom: 1px solid var(--line);
}
.group { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
button, input, select {
  font: inherit; font-size: 12px; background: #292c34; color: var(--ink);
  border: 1px solid var(--line); border-radius: 5px; padding: 5px 9px;
}
button { cursor: pointer; }
button.active { border-color: var(--accent); color: #fff; background: #4a301e; }
button.primary { background: var(--ok); border-color: var(--ok); color: #fff; }
.workspace { flex: 1; display: grid; grid-template-columns: minmax(0, 1fr) 290px; min-height: 0; }
.stage-wrap { overflow: auto; display: flex; align-items: flex-start; justify-content: center; padding: 20px; position: relative; }
.viewport-frame {
  background: #fff; color: #111; position: relative; box-shadow: 0 12px 40px rgba(0,0,0,0.45);
  transform-origin: top center; border: 1px solid var(--line); overflow: auto;
}
aside.inspector {
  background: var(--panel); border-left: 1px solid var(--line); padding: 12px; overflow-y: auto;
  display: flex; flex-direction: column; gap: 8px; font-size: 12px;
}
.prop-row { display: grid; grid-template-columns: 92px 1fr; align-items: center; gap: 6px; }
.dim-pill { font-family: var(--font-mono); font-size: 11px; color: var(--muted); }
.overlay-box {
  position: fixed; pointer-events: none; border: 2px solid var(--accent); z-index: 40; display: none;
}
.overlay-tag {
  position: absolute; top: -20px; left: 0; background: var(--accent); color: #fff;
  font-family: var(--font-mono); font-size: 11px; padding: 1px 6px; border-radius: 3px; white-space: nowrap;
}
.handle {
  position: absolute; width: 8px; height: 8px; background: #fff; border: 1px solid var(--accent);
  pointer-events: auto;
}
.h-nw { top: -4px; left: -4px; cursor: nwse-resize; }
.h-n  { top: -4px; left: calc(50% - 4px); cursor: ns-resize; }
.h-ne { top: -4px; right: -4px; cursor: nesw-resize; }
.h-e  { top: calc(50% - 4px); right: -4px; cursor: ew-resize; }
.h-se { bottom: -4px; right: -4px; cursor: nwse-resize; }
.h-s  { bottom: -4px; left: calc(50% - 4px); cursor: ns-resize; }
.h-sw { bottom: -4px; left: -4px; cursor: nesw-resize; }
.h-w  { top: calc(50% - 4px); left: -4px; cursor: ew-resize; }
</style>
</head>
<body>
<header class="chrome" data-canvas-chrome="top">
  <div class="group">
    <strong>Atelier UI Canvas</strong>
    <span class="dim-pill" id="file-label">loading...</span>
  </div>
  <div class="group">
    <button type="button" id="vp-desktop" class="active">Desktop 1280×800</button>
    <button type="button" id="vp-mobile">Mobile 393×852</button>
    <input id="vp-w" type="number" value="1280" style="width:68px" aria-label="Viewport width">
    <span>×</span>
    <input id="vp-h" type="number" value="800" style="width:68px" aria-label="Viewport height">
    <button type="button" id="vp-apply">Set</button>
  </div>
  <div class="group">
    <button type="button" id="btn-pause-anim">Pause Animations</button>
    <button type="button" id="btn-undo">Undo</button>
    <button type="button" id="btn-redo">Redo</button>
    <button type="button" id="btn-delete">Delete</button>
    <button type="button" id="btn-export" class="primary">Export Edits</button>
  </div>
</header>
<div class="workspace">
  <div class="stage-wrap" id="stage-wrap">
    <div class="viewport-frame" id="viewport-frame" style="width:1280px;height:800px">
      <div id="shadow-host"></div>
    </div>
  </div>
  <aside class="inspector">
    <strong>Property Inspector</strong>
    <div class="dim-pill" id="sel-info">Click any element to select; double-click to edit text; arrows nudge (Shift=10px); drag to reorder siblings.</div>
    <div class="prop-row"><label>Width</label><input id="p-width" placeholder="auto"></div>
    <div class="prop-row"><label>Height</label><input id="p-height" placeholder="auto"></div>
    <div class="prop-row"><label>Padding</label><input id="p-padding"></div>
    <div class="prop-row"><label>Margin</label><input id="p-margin"></div>
    <div class="prop-row"><label>Color</label><input id="p-color"></div>
    <div class="prop-row"><label>Background</label><input id="p-bg"></div>
    <div class="prop-row"><label>Font size</label><input id="p-font"></div>
    <div class="prop-row"><label>Radius</label><input id="p-radius"></div>
    <div class="prop-row"><label>Display</label><input id="p-display"></div>
    <div class="prop-row"><label>Text</label><input id="p-text"></div>
    <div class="dim-pill" id="status-msg"></div>
  </aside>
</div>
<div class="overlay-box" id="select-box">
  <div class="overlay-tag" id="select-tag"></div>
  <div class="handle h-nw" data-dir="nw"></div><div class="handle h-n" data-dir="n"></div>
  <div class="handle h-ne" data-dir="ne"></div><div class="handle h-e" data-dir="e"></div>
  <div class="handle h-se" data-dir="se"></div><div class="handle h-s" data-dir="s"></div>
  <div class="handle h-sw" data-dir="sw"></div><div class="handle h-w" data-dir="w"></div>
</div>
<script src="/canvas-ui.js" defer></script>
</body>
</html>
"##;

pub const UI_CANVAS_JS: &str = r##"(() => {
  const nativeFetch = window.fetch.bind(window);
  const hash = new URLSearchParams(location.hash.replace(/^#/, ''));
  const CODE = hash.get('code') || '';
  const LEGACY_TOKEN = hash.get('token') || '';
  if (CODE || LEGACY_TOKEN) history.replaceState(null, '', location.pathname);

  let csrfToken = '';
  const host = document.getElementById('shadow-host');
  const shadow = host.attachShadow({ mode: 'open' });
  const stageWrap = document.getElementById('stage-wrap');
  const vpFrame = document.getElementById('viewport-frame');
  const selectBox = document.getElementById('select-box');
  const selectTag = document.getElementById('select-tag');
  const statusMsg = document.getElementById('status-msg');
  const selInfo = document.getElementById('sel-info');
  const fileLabel = document.getElementById('file-label');

  let sourceSha256 = '';
  let origShell = null; // { prefix, suffix } if source had <body>...</body>
  let currentScale = 1;
  let selected = null;
  let animPaused = false;
  let ops = [];
  let undoStack = [];
  let redoStack = [];

  function authHeaders(extra) {
    const base = csrfToken
      ? { 'X-Canvas-Csrf': csrfToken }
      : (LEGACY_TOKEN ? { 'Authorization': 'Bearer ' + LEGACY_TOKEN } : {});
    return Object.assign(base, extra || {});
  }

  async function bootstrapAuth() {
    if (!CODE) return true;
    const res = await nativeFetch('/api/exchange', {
      method: 'POST',
      credentials: 'same-origin',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ code: CODE }),
    });
    if (!res.ok) {
      statusMsg.textContent = 'Session bootstrap failed (' + res.status + ')';
      return false;
    }
    const data = await res.json();
    csrfToken = data.csrf || '';
    return true;
  }

  function snapshot() {
    undoStack.push(shadow.innerHTML);
    if (undoStack.length > 50) undoStack.shift();
    redoStack = [];
  }

  function applyScale() {
    const w = parseInt(document.getElementById('vp-w').value, 10) || 1280;
    const h = parseInt(document.getElementById('vp-h').value, 10) || 800;
    vpFrame.style.width = w + 'px';
    vpFrame.style.height = h + 'px';
    const availW = Math.max(320, stageWrap.clientWidth - 48);
    currentScale = Math.min(1, availW / w);
    vpFrame.style.transform = currentScale < 1 ? 'scale(' + currentScale.toFixed(4) + ')' : 'none';
    updateOverlay();
  }

  function setViewport(w, h, activeId) {
    document.getElementById('vp-w').value = w;
    document.getElementById('vp-h').value = h;
    document.getElementById('vp-desktop').classList.toggle('active', activeId === 'vp-desktop');
    document.getElementById('vp-mobile').classList.toggle('active', activeId === 'vp-mobile');
    applyScale();
  }

  function updateOverlay() {
    if (!selected || !shadow.contains(selected)) {
      selectBox.style.display = 'none';
      return;
    }
    const r = selected.getBoundingClientRect();
    const unscaledW = Math.round(r.width / currentScale);
    const unscaledH = Math.round(r.height / currentScale);
    selectBox.style.display = 'block';
    selectBox.style.left = r.left + 'px';
    selectBox.style.top = r.top + 'px';
    selectBox.style.width = r.width + 'px';
    selectBox.style.height = r.height + 'px';
    selectTag.textContent = selected.tagName.toLowerCase() + ' ' + unscaledW + '×' + unscaledH;
  }

  function syncInspector() {
    if (!selected) return;
    const cs = getComputedStyle(selected);
    document.getElementById('p-width').value = selected.style.width || cs.width;
    document.getElementById('p-height').value = selected.style.height || cs.height;
    document.getElementById('p-padding').value = selected.style.padding || cs.padding;
    document.getElementById('p-margin').value = selected.style.margin || cs.margin;
    document.getElementById('p-color').value = selected.style.color || cs.color;
    document.getElementById('p-bg').value = selected.style.backgroundColor || cs.backgroundColor;
    document.getElementById('p-font').value = selected.style.fontSize || cs.fontSize;
    document.getElementById('p-radius').value = selected.style.borderRadius || cs.borderRadius;
    document.getElementById('p-display').value = selected.style.display || cs.display;
    document.getElementById('p-text').value = selected.childElementCount === 0 ? selected.textContent : '';
    selInfo.textContent = 'Selected: <' + selected.tagName.toLowerCase() + '>';
    updateOverlay();
  }

  const propBindings = [
    ['p-width', 'width'], ['p-height', 'height'], ['p-padding', 'padding'],
    ['p-margin', 'margin'], ['p-color', 'color'], ['p-bg', 'backgroundColor'],
    ['p-font', 'fontSize'], ['p-radius', 'borderRadius'], ['p-display', 'display'],
  ];
  for (const [id, cssProp] of propBindings) {
    document.getElementById(id).addEventListener('change', (ev) => {
      if (!selected) return;
      snapshot();
      selected.style[cssProp] = ev.target.value;
      ops.push({ op: 'style', tag: selected.tagName.toLowerCase(), prop: cssProp, value: ev.target.value });
      updateOverlay();
    });
  }
  document.getElementById('p-text').addEventListener('change', (ev) => {
    if (!selected || selected.childElementCount > 0) return;
    snapshot();
    selected.textContent = ev.target.value;
    ops.push({ op: 'text', tag: selected.tagName.toLowerCase(), value: ev.target.value });
    updateOverlay();
  });

  // 8-handle resize interaction (unscaled by active viewport scale)
  selectBox.querySelectorAll('.handle').forEach(h => {
    h.addEventListener('mousedown', (ev) => {
      if (!selected) return;
      ev.preventDefault();
      snapshot();
      const dir = h.dataset.dir;
      const startX = ev.clientX, startY = ev.clientY;
      const rect = selected.getBoundingClientRect();
      const scale = currentScale || 1;
      const origW = rect.width / scale, origH = rect.height / scale;
      const onMove = (m) => {
        const dx = (m.clientX - startX) / scale;
        const dy = (m.clientY - startY) / scale;
        if (dir.includes('e')) selected.style.width = Math.max(8, Math.round(origW + dx)) + 'px';
        if (dir.includes('w')) selected.style.width = Math.max(8, Math.round(origW - dx)) + 'px';
        if (dir.includes('s')) selected.style.height = Math.max(8, Math.round(origH + dy)) + 'px';
        if (dir.includes('n')) selected.style.height = Math.max(8, Math.round(origH - dy)) + 'px';
        updateOverlay();
      };
      const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
        ops.push({ op: 'resize', tag: selected.tagName.toLowerCase(), width: selected.style.width, height: selected.style.height });
        syncInspector();
      };
      window.addEventListener('mousemove', onMove);
      window.addEventListener('mouseup', onUp);
    });
  });

  // Shadow DOM click selection, double-click inline text edit, drag-reorder siblings
  shadow.addEventListener('click', (ev) => {
    if (ev.target && ev.target.isContentEditable) return;
    ev.preventDefault();
    ev.stopPropagation();
    selected = ev.target;
    selected.setAttribute('data-atelier-draggable', '1');
    selected.setAttribute('draggable', 'true');
    syncInspector();
  });
  shadow.addEventListener('dblclick', (ev) => {
    ev.preventDefault();
    if (ev.target && ev.target.childElementCount === 0) {
      snapshot();
      ev.target.setAttribute('contenteditable', 'true');
      ev.target.focus();
      ev.target.addEventListener('blur', () => {
        ev.target.removeAttribute('contenteditable');
        ops.push({ op: 'inline-text', tag: ev.target.tagName.toLowerCase(), value: ev.target.textContent });
        syncInspector();
      }, { once: true });
    }
  });
  let dragged = null;
  shadow.addEventListener('dragstart', (ev) => { dragged = ev.target; });
  shadow.addEventListener('dragover', (ev) => { if (dragged) ev.preventDefault(); });
  shadow.addEventListener('drop', (ev) => {
    if (!dragged || !ev.target || dragged === ev.target) return;
    if (dragged.parentElement && dragged.parentElement === ev.target.parentElement) {
      ev.preventDefault();
      snapshot();
      ev.target.parentElement.insertBefore(dragged, ev.target);
      ops.push({ op: 'reorder', tag: dragged.tagName.toLowerCase() });
      updateOverlay();
    }
    dragged = null;
  });

  function isEditingText(ev) {
    if (document.activeElement && ['INPUT', 'TEXTAREA', 'SELECT'].includes(document.activeElement.tagName)) {
      return true;
    }
    if (shadow.activeElement && shadow.activeElement.isContentEditable) {
      return true;
    }
    const path = typeof ev.composedPath === 'function' ? ev.composedPath() : [];
    return path.some(n => n && n.isContentEditable);
  }

  // Keyboard arrow nudge + undo/redo + delete
  window.addEventListener('keydown', (ev) => {
    if (isEditingText(ev)) return;
    if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 'z') {
      ev.preventDefault();
      if (ev.shiftKey) document.getElementById('btn-redo').click();
      else document.getElementById('btn-undo').click();
      return;
    }
    if (!selected) return;
    const step = ev.shiftKey ? 10 : 1;
    if (['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(ev.key)) {
      ev.preventDefault();
      snapshot();
      const ml = parseInt(getComputedStyle(selected).marginLeft, 10) || 0;
      const mt = parseInt(getComputedStyle(selected).marginTop, 10) || 0;
      if (ev.key === 'ArrowLeft') selected.style.marginLeft = (ml - step) + 'px';
      if (ev.key === 'ArrowRight') selected.style.marginLeft = (ml + step) + 'px';
      if (ev.key === 'ArrowUp') selected.style.marginTop = (mt - step) + 'px';
      if (ev.key === 'ArrowDown') selected.style.marginTop = (mt + step) + 'px';
      ops.push({ op: 'nudge', key: ev.key, step });
      syncInspector();
    } else if (ev.key === 'Delete' || ev.key === 'Backspace') {
      ev.preventDefault();
      document.getElementById('btn-delete').click();
    }
  });

  function cleanExportHtml() {
    const tmp = document.createElement('div');
    tmp.innerHTML = shadow.innerHTML;
    const pauseEl = tmp.querySelector('#atelier-pause-anim');
    if (pauseEl) pauseEl.remove();
    tmp.querySelectorAll('[data-atelier-draggable]').forEach(el => {
      el.removeAttribute('draggable');
      el.removeAttribute('data-atelier-draggable');
    });
    tmp.querySelectorAll('[contenteditable]').forEach(el => {
      el.removeAttribute('contenteditable');
    });
    const inner = tmp.innerHTML;
    if (origShell) {
      return origShell.prefix + inner + origShell.suffix;
    }
    return inner;
  }

  document.getElementById('vp-desktop').addEventListener('click', () => setViewport(1280, 800, 'vp-desktop'));
  document.getElementById('vp-mobile').addEventListener('click', () => setViewport(393, 852, 'vp-mobile'));
  document.getElementById('vp-apply').addEventListener('click', applyScale);
  document.getElementById('btn-pause-anim').addEventListener('click', (ev) => {
    animPaused = !animPaused;
    ev.target.classList.toggle('active', animPaused);
    let styleEl = shadow.getElementById('atelier-pause-anim');
    if (animPaused && !styleEl) {
      styleEl = document.createElement('style');
      styleEl.id = 'atelier-pause-anim';
      styleEl.textContent = '*, *::before, *::after { animation-play-state: paused !important; transition: none !important; }';
      shadow.prepend(styleEl);
    } else if (!animPaused && styleEl) {
      styleEl.remove();
    }
  });
  document.getElementById('btn-undo').addEventListener('click', () => {
    if (!undoStack.length) return;
    redoStack.push(shadow.innerHTML);
    shadow.innerHTML = undoStack.pop();
    selected = null;
    updateOverlay();
  });
  document.getElementById('btn-redo').addEventListener('click', () => {
    if (!redoStack.length) return;
    undoStack.push(shadow.innerHTML);
    shadow.innerHTML = redoStack.pop();
    selected = null;
    updateOverlay();
  });
  document.getElementById('btn-delete').addEventListener('click', () => {
    if (!selected) return;
    snapshot();
    const tag = selected.tagName.toLowerCase();
    selected.remove();
    selected = null;
    ops.push({ op: 'delete', tag });
    updateOverlay();
  });
  document.getElementById('btn-export').addEventListener('click', async () => {
    const res = await nativeFetch('/api/export-ui', {
      method: 'POST',
      credentials: 'same-origin',
      headers: authHeaders({ 'Content-Type': 'application/json' }),
      body: JSON.stringify({
        sourceSha256,
        editedHtml: cleanExportHtml(),
        operations: ops,
      }),
    });
    const out = await res.json();
    if (!res.ok) {
      statusMsg.textContent = 'Export failed: ' + (out.error || res.status);
      return;
    }
    statusMsg.textContent = 'Exported ' + out.editedHtmlFile + ' + ' + out.editsJsonFile;
  });

  window.addEventListener('resize', applyScale);
  stageWrap.addEventListener('scroll', updateOverlay);

  async function init() {
    const ok = await bootstrapAuth();
    if (!ok) return;
    const res = await nativeFetch('/api/doc', { credentials: 'same-origin', headers: authHeaders() });
    if (!res.ok) {
      statusMsg.textContent = 'Load error (' + res.status + ')';
      return;
    }
    const data = await res.json();
    sourceSha256 = data.sha256;
    fileLabel.textContent = data.path;
    const bodyOpen = data.html.match(/<body[^>]*>/i);
    const bodyClose = data.html.match(/<\/body>/i);
    if (bodyOpen && bodyClose && bodyClose.index > bodyOpen.index) {
      const start = bodyOpen.index + bodyOpen[0].length;
      origShell = {
        prefix: data.html.slice(0, start),
        suffix: data.html.slice(bodyClose.index),
      };
      shadow.innerHTML = data.html.slice(start, bodyClose.index);
    } else {
      origShell = null;
      shadow.innerHTML = data.html;
    }
    shadow.host.setAttribute('data-source-sha256', sourceSha256);
    applyScale();
  }
  init();
})();
"##;
