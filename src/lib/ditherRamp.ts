const BAYER4 = [
  [0, 8, 2, 10],
  [12, 4, 14, 6],
  [3, 11, 1, 9],
  [15, 7, 13, 5],
];

export const RAMP_COLS = 4;
export const RAMP_ROWS = 10;

let cached: string | null = null;

export function rampUrl(): string {
  if (cached) return cached;
  let d = '';
  for (let r = 0; r < RAMP_ROWS; r++) {
    const density = 1 - (r + 0.5) / RAMP_ROWS;
    for (let x = 0; x < RAMP_COLS; x++) {
      if (density > (BAYER4[r % 4][x] + 0.5) / 16) d += `M${x} ${r}h1v1h-1z`;
    }
  }
  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${RAMP_COLS} ${RAMP_ROWS}" ` +
    `width="${RAMP_COLS}" height="${RAMP_ROWS}" shape-rendering="crispEdges"><path d="${d}"/></svg>`;
  cached = `url("data:image/svg+xml,${encodeURIComponent(svg)}")`;
  return cached;
}
