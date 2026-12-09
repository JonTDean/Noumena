import rawSource from './source.json';

export type ThemeId =
  | 'hearthstone-moss'
  | 'cartographer-slate'
  | 'naturalist-parchment'
  | 'surveyor-blueprint';

export type FontPairingId =
  | 'carved-sanctuary'
  | 'arcane-chronicle'
  | 'runic-wayfinder'
  | 'astral-observatory';

export interface FontPairingSpec {
  id: FontPairingId;
  name: string;
  mood: string;
  display_family: string;
  body_family: string;
  mono_family: string;
  display_file: string;
  body_file: string;
  mono_file: string;
  display_uppercase: boolean;
}

export interface ThemeHexPalette {
  scrim: string;
  surface_hud: string;
  surface_panel: string;
  surface_card: string;
  surface_field: string;
  border: string;
  border_strong: string;
  ink_primary: string;
  ink_muted: string;
  ink_on_accent: string;
  accent: string;
  accent_hover: string;
  positive: string;
  warning: string;
  danger: string;
  button: string;
  button_hover: string;
  button_pressed: string;
}

export interface ThemeSpec {
  id: ThemeId;
  name: string;
  tagline: string;
  hex: ThemeHexPalette;
  alphas: {
    scrim: number;
    surface_hud: number;
    surface_panel: number;
    surface_card: number;
    accent_soft: number;
  };
}

export interface TokenCatalog {
  schema_version: number;
  default_theme: ThemeId;
  default_font_pairing: FontPairingId;
  fonts: FontPairingSpec[];
  themes: ThemeSpec[];
}

export const CATALOG = rawSource as TokenCatalog;

export function applyThemeCss(theme: ThemeSpec): void {
  const root = document.documentElement;
  root.dataset.theme = theme.id;
  for (const [key, value] of Object.entries(theme.hex)) {
    root.style.setProperty(`--${key.replace(/_/g, '-')}`, value);
  }
}

export function applyFontCss(pairing: FontPairingSpec): void {
  const root = document.documentElement;
  root.dataset.font = pairing.id;
  root.style.setProperty('--font-display', `'${pairing.display_family}', Georgia, serif`);
  root.style.setProperty('--font-body', `'${pairing.body_family}', system-ui, sans-serif`);
  root.style.setProperty('--font-mono', `'${pairing.mono_family}', ui-monospace, monospace`);
  root.style.setProperty('--display-transform', pairing.display_uppercase ? 'uppercase' : 'none');
  root.style.setProperty('--display-tracking', pairing.display_uppercase ? '0.09em' : '0.03em');
}
