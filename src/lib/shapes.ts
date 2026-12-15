export type ShapeName = 'circle' | 'squircle' | 'cookie' | 'flower' | 'clover' | 'penta';

const POINTS = 72;
const TAU = Math.PI * 2;

function polygon(radius: (phi: number) => number): string {
  const pts: string[] = [];
  for (let i = 0; i < POINTS; i++) {
    const phi = (i / POINTS) * TAU;
    const r = radius(phi);
    const x = 50 + r * Math.sin(phi);
    const y = 50 - r * Math.cos(phi);
    pts.push(`${x.toFixed(2)}% ${y.toFixed(2)}%`);
  }
  return `polygon(${pts.join(',')})`;
}

const lobed = (n: number, depth: number) => (phi: number) =>
  50 * (1 - (depth * (1 - Math.cos(n * phi))) / 2);

const squircle = (phi: number) => {
  const p = 4;
  return 50 / Math.pow(Math.pow(Math.abs(Math.sin(phi)), p) + Math.pow(Math.abs(Math.cos(phi)), p), 1 / p);
};

const BUILDERS: Record<ShapeName, (phi: number) => number> = {
  circle: () => 50,
  squircle,
  cookie: lobed(9, 0.1),
  flower: lobed(6, 0.2),
  clover: lobed(4, 0.26),
  penta: lobed(5, 0.14),
};

const PERSONAL: ShapeName[] = ['cookie', 'flower', 'clover', 'penta', 'squircle'];

let vars: Record<string, string> | null = null;

export function shapeVars(): Record<string, string> {
  if (!vars) {
    vars = {};
    for (const name of Object.keys(BUILDERS) as ShapeName[]) {
      vars[`--sh-${name}`] = polygon(BUILDERS[name]);
    }
  }
  return vars;
}

export function personalShape(id: string): ShapeName {
  let h = 0;
  for (let i = 0; i < id.length; i++) h = (h * 31 + id.charCodeAt(i)) >>> 0;
  return PERSONAL[h % PERSONAL.length];
}
