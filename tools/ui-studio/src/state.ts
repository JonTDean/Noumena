import { CATALOG, FontPairingId, ThemeId } from './tokens/themes';

export type ModalPage = 'closed' | 'main' | 'world' | 'mods' | 'settings';
export type SettingsTab = 'display' | 'camera' | 'simulation' | 'debug';

export interface StudioState {
  theme: ThemeId;
  font: FontPairingId;
  uiScale: number;
  page: ModalPage;
  settingsTab: SettingsTab;
  speed: 'paused' | '1x' | '2x' | '3x';
  tick: number;
  zLevel: number;
  debugEnabled: boolean;
  showChunkGrid: boolean;
  showRenderBounds: boolean;
  showPerfHud: boolean;
  enableHillshade: boolean;
  fadeLevels: number;
}

export function initialState(): StudioState {
  return {
    theme: CATALOG.default_theme,
    font: CATALOG.default_font_pairing,
    uiScale: 1.0,
    page: 'settings',
    settingsTab: 'debug',
    speed: '1x',
    tick: 14820,
    zLevel: 12,
    debugEnabled: true,
    showChunkGrid: true,
    showRenderBounds: false,
    showPerfHud: true,
    enableHillshade: true,
    fadeLevels: 4,
  };
}
