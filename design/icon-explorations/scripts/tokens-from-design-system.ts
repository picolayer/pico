// Pulls the picolayer colours, type and shadows out of the design system builder
// (the local repo ~/Developer/design-systems) and writes them to ../tokens.json,
// so the icon build itself does not depend on that repo.
//   bun scripts/tokens-from-design-system.ts [path-to-design-systems]
import { writeFileSync } from 'fs';
import { join } from 'path';

const DS = process.argv[2] ?? join(process.env.HOME!, 'Developer/design-systems');
const { BASE_CONFIG, deepMerge } = await import(join(DS, 'src/lib/config.ts'));
const { buildTokens, STEPS } = await import(join(DS, 'src/lib/tokens.ts'));

// The brand colour is pico's teal: --accent in ui/src/app.css and the iPhone's AccentColor (dark).
const cfg = deepMerge(BASE_CONFIG, {
  name: 'picolayer',
  color: { primary: '#00f0c8', neutralTint: 'brand', neutralAmount: 0.35 },
  elevation: { shadow: 'soft', cardStyle: 'both' },
});
const t = buildTokens(cfg);
const scale = (s: { colors: string[] }) => Object.fromEntries(STEPS.map((k: number, i: number) => [k, s.colors[i]]));
const out = {
  source: 'design-systems builder, BASE_CONFIG + primary #00f0c8, brand-tinted neutrals, soft elevation',
  brand: scale(t.scales.brand),
  neutral: scale(t.scales.neutral),
  typography: cfg.typography,
  shadows: { light: t.light.shadows, dark: t.dark.shadows },
  colors: {
    light: Object.fromEntries(Object.entries(t.light.colors).map(([k, v]: any) => [k, v.hex])),
    dark: Object.fromEntries(Object.entries(t.dark.colors).map(([k, v]: any) => [k, v.hex])),
  },
};
writeFileSync(new URL('../tokens.json', import.meta.url), JSON.stringify(out, null, 2) + '\n');
console.log(JSON.stringify({ brand: out.brand, neutral: out.neutral, typography: out.typography, shadowsLight: out.shadows.light.lg, shadowsDark: out.shadows.dark.lg }, null, 1));
