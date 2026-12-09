import './styles/base.css';
import './styles/hud.css';
import './styles/modals.css';
import { initialState, ModalPage, SettingsTab, StudioState } from './state';
import { applyFontCss, applyThemeCss, CATALOG, FontPairingId, ThemeId } from './tokens/themes';

const state: StudioState = initialState();
let inTitle = true;

function syncDocumentTokens(): void {
  const theme = CATALOG.themes.find((t) => t.id === state.theme) ?? CATALOG.themes[0];
  const font = CATALOG.fonts.find((f) => f.id === state.font) ?? CATALOG.fonts[0];
  applyThemeCss(theme);
  applyFontCss(font);
  document.documentElement.style.setProperty('--ui-scale', String(state.uiScale));
}

function renderSettingsLedger(): string {
  const tabs: Array<[SettingsTab, string]> = [
    ['display', 'Display'],
    ['camera', 'Camera'],
    ['simulation', 'Simulation'],
    ['debug', 'Debug'],
  ];
  const tabHtml = `<div class="tab-strip">${tabs
    .map(
      ([id, label]) =>
        `<button class="tab-btn ${state.settingsTab === id ? 'active' : ''}" data-tab="${id}">${label}</button>`,
    )
    .join('')}</div>`;

  if (state.settingsTab === 'display') {
    return `${tabHtml}<div class="ledger-scroll">
      <div class="ledger-row">
        <div><div>Color Palette</div><div class="micro">Harmonized surface, ink &amp; botanical accent tokens</div></div>
        <div class="seg-group">${CATALOG.themes
          .map((t) => `<button class="seg-btn ${t.id === state.theme ? 'active' : ''}" data-theme-pick="${t.id}">${t.name.split(' ')[0]}</button>`)
          .join('')}</div>
      </div>
      <div class="ledger-row">
        <div><div>Typography</div><div class="micro">Bundled SIL OFL-1.1 display, UI &amp; coordinate faces</div></div>
        <div class="seg-group">${CATALOG.fonts
          .map((f) => `<button class="seg-btn ${f.id === state.font ? 'active' : ''}" data-font-pick="${f.id}">${f.name.split(' ')[0]}</button>`)
          .join('')}</div>
      </div>
    </div>`;
  }

  if (state.settingsTab === 'debug') {
    return `${tabHtml}<div class="ledger-scroll">
      <div class="ledger-row">
        <div><div>Viewport Overlays</div><div class="micro">Chunk grid, bounds, telemetry &amp; hillshade</div></div>
        <div class="seg-group">
          <button class="seg-btn ${state.showChunkGrid ? 'active' : ''}" data-toggle="showChunkGrid">Grid</button>
          <button class="seg-btn ${state.showRenderBounds ? 'active' : ''}" data-toggle="showRenderBounds">Bounds</button>
          <button class="seg-btn ${state.showPerfHud ? 'active' : ''}" data-toggle="showPerfHud">Perf</button>
          <button class="seg-btn ${state.enableHillshade ? 'active' : ''}" data-toggle="enableHillshade">Shade</button>
        </div>
      </div>
      <div class="ledger-row">
        <div><div>Deterministic Step</div><div class="micro">tick=${state.tick} · hash=9c4e71b2a08f3d14</div></div>
        <div class="seg-group">
          <button class="seg-btn" data-step="1">+1</button>
          <button class="seg-btn" data-step="10">+10</button>
          <button class="seg-btn" data-step="100">+100</button>
        </div>
      </div>
    </div>`;
  }

  return `${tabHtml}<div class="ledger-scroll"><div class="ledger-row"><div>${state.settingsTab}</div><span class="micro">Persisted to settings.json</span></div></div>`;
}

function render(): void {
  syncDocumentTokens();
  const root = document.getElementById('app');
  if (!root) return;

  const titleHtml = inTitle && state.page === 'closed'
    ? `<section class="title-col">
        <div>
          <h1 class="title-wordmark display-title">Noumena</h1>
          <div class="title-rule"></div>
          <div class="micro" style="margin-bottom:20px">Worlds spoken from seed &amp; stone · v0.3.0</div>
          <button class="nav-row display-title" data-enter="1"><span>Continue</span><span class="micro">colony.nsave</span></button>
          <button class="nav-row display-title" data-page="world"><span>New World</span><span class="micro">Weave seed</span></button>
          <button class="nav-row display-title" data-page="mods"><span>Mods &amp; Packages</span><span class="micro">1 active</span></button>
          <button class="nav-row display-title" data-page="settings"><span>Settings</span><span class="micro">Ledger &amp; Debug</span></button>
        </div>
        <div class="micro">LIVE RANDOMIZED BIOME DIORAMA</div>
      </section>`
    : '';

  const modalHtml = state.page !== 'closed'
    ? `<div class="folio-backdrop"><div class="folio-sheet">
        <aside class="folio-rail">
          <div class="display-title" style="font-size:1.2rem;color:var(--accent)">Noumena</div>
          <div class="micro" style="margin-bottom:14px">v0.3.0</div>
          <button class="nav-row display-title" data-page="closed"><span>Close</span></button>
          <button class="nav-row display-title" data-page="world"><span>World</span></button>
          <button class="nav-row display-title" data-page="mods"><span>Mods</span></button>
          <button class="nav-row display-title" data-page="settings"><span>Settings</span></button>
          <button class="nav-row display-title" style="margin-top:auto" data-title="1"><span>Title Screen</span></button>
        </aside>
        <div class="folio-main">
          <div class="folio-head"><h2 class="display-title" style="margin:0">${state.page}</h2><button class="link-btn" data-page="closed">Close (Esc)</button></div>
          ${state.page === 'settings' ? renderSettingsLedger() : `<div class="ledger-scroll"><div class="ledger-row"><span>${state.page}</span><span class="micro">Editorial folio</span></div></div>`}
        </div>
      </div></div>`
    : '';

  root.innerHTML = `<div class="studio-root">
    ${state.showChunkGrid ? '<div class="studio-grid"></div>' : ''}
    ${titleHtml}
    ${modalHtml}
    <div class="studio-ribbon">
      <span class="micro">Palette</span>
      <select id="theme-select">${CATALOG.themes.map((t) => `<option value="${t.id}" ${t.id === state.theme ? 'selected' : ''}>${t.name}</option>`).join('')}</select>
      <span class="micro">Type</span>
      <select id="font-select">${CATALOG.fonts.map((f) => `<option value="${f.id}" ${f.id === state.font ? 'selected' : ''}>${f.name}</option>`).join('')}</select>
    </div>
  </div>`;

  root.querySelector('#theme-select')?.addEventListener('change', (e) => { state.theme = (e.target as HTMLSelectElement).value as ThemeId; render(); });
  root.querySelector('#font-select')?.addEventListener('change', (e) => { state.font = (e.target as HTMLSelectElement).value as FontPairingId; render(); });
  root.querySelectorAll<HTMLElement>('[data-theme-pick]').forEach((el) => { el.onclick = () => { state.theme = el.dataset.themePick as ThemeId; render(); }; });
  root.querySelectorAll<HTMLElement>('[data-font-pick]').forEach((el) => { el.onclick = () => { state.font = el.dataset.fontPick as FontPairingId; render(); }; });
  root.querySelectorAll<HTMLElement>('[data-page]').forEach((el) => { el.onclick = () => { state.page = el.dataset.page as ModalPage; render(); }; });
  root.querySelectorAll<HTMLElement>('[data-tab]').forEach((el) => { el.onclick = () => { state.settingsTab = el.dataset.tab as SettingsTab; render(); }; });
  root.querySelectorAll<HTMLElement>('[data-enter]').forEach((el) => { el.onclick = () => { inTitle = false; state.page = 'closed'; render(); }; });
  root.querySelectorAll<HTMLElement>('[data-title]').forEach((el) => { el.onclick = () => { inTitle = true; state.page = 'closed'; render(); }; });
  root.querySelectorAll<HTMLElement>('[data-toggle]').forEach((el) => {
    el.onclick = () => {
      const k = el.dataset.toggle as 'showChunkGrid' | 'showRenderBounds' | 'showPerfHud' | 'enableHillshade';
      state[k] = !state[k];
      render();
    };
  });
  root.querySelectorAll<HTMLElement>('[data-step]').forEach((el) => { el.onclick = () => { state.tick += Number(el.dataset.step); render(); }; });
}

window.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') {
    state.page = state.page === 'closed' ? 'settings' : 'closed';
    render();
  }
});

render();
