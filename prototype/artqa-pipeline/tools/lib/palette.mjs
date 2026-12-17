// P01–P64 world palette — single source copied from draft ch.10 §7.4 (P60 fixed to #ff3b30 per M-03).
// Prototype: palette closure check (Q2) and procedural generation ramps use only these 64 colors.

export const PALETTE_HEX = [
  '#0d0604', '#2a1a12', '#3b2a1e', '#5a4632', '#7a6a55', '#a89a80', '#d8ccb0', '#ffffff', // P01-P08 neutral
  '#f2c9a0', '#d9a06e', '#a86a3f', '#6e3f22', // P09-P12 skin
  '#2b1d14', '#5a3a22', '#9a6a3a', '#d8c090', // P13-P16 hair
  '#b8433a', '#d97752', '#e3b05a', '#efdcb2', '#5fab6b', '#318a99', '#4fa58b', '#7760ac', // P17-P24 cloth
  '#6a4826', '#9a672d', '#ffe9aa', '#f1e7d2', '#c64a3b', '#ff9d82', '#7d2a22', '#433368', // P25-P32 metal/fire
  '#2c6846', '#3f8a4f', '#4f9a52', '#8ccf6a', '#b9ec9e', '#d8f0b0', '#6fbf73', '#e9dcb8', // P33-P40 grass
  '#6e4a2a', '#8a5e36', '#a87a48', '#c9a06a', '#4a2f1a', '#5c3a22', '#7d5230', '#94683f', // P41-P48 earth/wood
  '#47505f', '#6a7280', '#87909c', '#b5bcc6', '#2f3540', '#59606e', '#9aa3b0', '#d6dde6', // P49-P56 stone
  '#163f63', '#1b4f6e', '#2a6a8e', '#ff3b30', '#8fd2f4', '#cfe9f2', '#134a5a', '#c9b98a', // P57-P64 water/sand + disaster red
];

export function hexToRgb(hex) {
  const h = hex.replace('#', '');
  return [parseInt(h.slice(0, 2), 16), parseInt(h.slice(2, 4), 16), parseInt(h.slice(4, 6), 16)];
}

export function rgbToHex(rgb) {
  return '#' + rgb.map((v) => v.toString(16).padStart(2, '0')).join('');
}

export const PALETTE = PALETTE_HEX.map((hex, i) => ({
  id: 'P' + String(i + 1).padStart(2, '0'),
  hex,
  rgb: hexToRgb(hex),
}));

/** Packed 0xRRGGBB -> id lookup for opaque pixels. */
export const PALETTE_BY_RGB = new Map(PALETTE.map((c) => [(c.rgb[0] << 16) | (c.rgb[1] << 8) | c.rgb[2], c.id]));

export const OUTLINE = { id: 'P02', hex: '#2a1a12', rgb: hexToRgb('#2a1a12') };
export const INK = { id: 'P01', hex: '#0d0604', rgb: hexToRgb('#0d0604') };
export const WHITE = { id: 'P08', hex: '#ffffff', rgb: hexToRgb('#ffffff') };

/** Resolve a palette id like "P02" to [r,g,b]. */
export function p(id) {
  const n = parseInt(id.slice(1), 10);
  return PALETTE[n - 1].rgb;
}

/**
 * Named ramps (all colors strictly from P01–P64). Each ramp is ordered dark -> light
 * (shadow / dark / base / light / highlight) for the 3-step shading used by artgen.
 */
export const RAMPS = {
  grass: ['P33', 'P34', 'P35', 'P36', 'P37', 'P38', 'P39'],
  dirt: ['P45', 'P41', 'P42', 'P43', 'P44', 'P48', 'P46', 'P47'],
  water: ['P63', 'P57', 'P58', 'P59', 'P61', 'P62'],
  sand: ['P43', 'P44', 'P64', 'P16', 'P40', 'P20', 'P19'],
  stone: ['P53', 'P49', 'P50', 'P54', 'P51', 'P55', 'P52', 'P56'],
  forest: ['P33', 'P45', 'P34', 'P35', 'P39', 'P21', 'P23'],
  snow: ['P50', 'P51', 'P55', 'P52', 'P56', 'P62', 'P08'],
  lava: ['P31', 'P01', 'P29', 'P60', 'P30', 'P19', 'P27'],
  slime: ['P33', 'P34', 'P21', 'P23', 'P36', 'P37', 'P39'],
  goblin: ['P33', 'P34', 'P35', 'P36', 'P39', 'P17', 'P25'],
  wolf: ['P13', 'P14', 'P05', 'P15', 'P44', 'P16', 'P07'],
  bird: ['P31', 'P17', 'P29', 'P18', 'P19', 'P27', 'P25'],
  icon_gold: ['P25', 'P26', 'P19', 'P27', 'P28'],
  icon_red: ['P31', 'P29', 'P17', 'P18', 'P30'],
  icon_green: ['P33', 'P34', 'P35', 'P39', 'P36'],
  icon_blue: ['P63', 'P57', 'P59', 'P22', 'P61'],
  icon_stone: ['P53', 'P49', 'P50', 'P51', 'P52'],
};

export function rampRgb(name) {
  const ramp = RAMPS[name];
  if (!ramp) throw new Error(`unknown ramp: ${name}`);
  return ramp.map((id) => p(id));
}
