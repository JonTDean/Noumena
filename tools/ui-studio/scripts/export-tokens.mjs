import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const studioRoot = path.resolve(__dirname, '..');
const repoRoot = path.resolve(studioRoot, '..', '..');
const sourcePath = path.join(studioRoot, 'src', 'tokens', 'source.json');
const outPath = path.join(
  repoRoot,
  'crates',
  'noumena_client',
  'src',
  'menu',
  'settings',
  'themes.json',
);

const HEX_RE = /^#[0-9a-fA-F]{6}$/;

function hexToRgba(hex, alpha = 1.0) {
  if (!HEX_RE.test(hex)) {
    throw new Error(`Invalid hex color: ${hex}`);
  }
  const r = Number.parseInt(hex.slice(1, 3), 16) / 255;
  const g = Number.parseInt(hex.slice(3, 5), 16) / 255;
  const b = Number.parseInt(hex.slice(5, 7), 16) / 255;
  return [
    Number(r.toFixed(4)),
    Number(g.toFixed(4)),
    Number(b.toFixed(4)),
    Number(alpha.toFixed(4)),
  ];
}

const source = JSON.parse(fs.readFileSync(sourcePath, 'utf8'));
if (!Array.isArray(source.themes) || source.themes.length === 0) {
  throw new Error('source.json must define at least one theme');
}
if (!Array.isArray(source.fonts) || source.fonts.length === 0) {
  throw new Error('source.json must define at least one font pairing');
}

const exported = {
  schema_version: source.schema_version,
  default_theme: source.default_theme,
  default_font_pairing: source.default_font_pairing,
  fonts: source.fonts.map((f) => ({
    id: f.id,
    name: f.name,
    mood: f.mood,
    display_family: f.display_family,
    body_family: f.body_family,
    mono_family: f.mono_family,
    display_file: f.display_file,
    body_file: f.body_file,
    mono_file: f.mono_file,
    display_uppercase: Boolean(f.display_uppercase),
  })),
  themes: source.themes.map((t) => ({
    id: t.id,
    name: t.name,
    tagline: t.tagline,
    colors: {
      scrim: hexToRgba(t.hex.scrim, t.alphas.scrim),
      surface_hud: hexToRgba(t.hex.surface_hud, t.alphas.surface_hud),
      surface_panel: hexToRgba(t.hex.surface_panel, t.alphas.surface_panel),
      surface_card: hexToRgba(t.hex.surface_card, t.alphas.surface_card),
      surface_field: hexToRgba(t.hex.surface_field, 1.0),
      border: hexToRgba(t.hex.border, 1.0),
      border_strong: hexToRgba(t.hex.border_strong, 1.0),
      ink_primary: hexToRgba(t.hex.ink_primary, 1.0),
      ink_muted: hexToRgba(t.hex.ink_muted, 1.0),
      ink_on_accent: hexToRgba(t.hex.ink_on_accent, 1.0),
      accent: hexToRgba(t.hex.accent, 1.0),
      accent_hover: hexToRgba(t.hex.accent_hover, 1.0),
      accent_soft: hexToRgba(t.hex.accent, t.alphas.accent_soft),
      positive: hexToRgba(t.hex.positive, 1.0),
      warning: hexToRgba(t.hex.warning, 1.0),
      danger: hexToRgba(t.hex.danger, 1.0),
      button: hexToRgba(t.hex.button, 1.0),
      button_hover: hexToRgba(t.hex.button_hover, 1.0),
      button_pressed: hexToRgba(t.hex.button_pressed, 1.0),
    },
  })),
};

fs.mkdirSync(path.dirname(outPath), { recursive: true });
fs.writeFileSync(outPath, `${JSON.stringify(exported, null, 2)}\n`, 'utf8');
console.log(
  `Exported ${exported.themes.length} themes and ${exported.fonts.length} font pairings -> ${path.relative(repoRoot, outPath)}`,
);
