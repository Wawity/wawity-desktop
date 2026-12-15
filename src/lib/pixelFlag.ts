import { bayer8 } from '../appearance/dither';


const cache = new Map<string, Promise<ImageData>>();

const SUPERSAMPLE = 4;
const TILE_FLOOR = 12;
const FALLBACK_ASPECT = 1.5;

export function pixelFlag(code: string | null | undefined, w = 16, h = 11): Promise<ImageData> {
  const key = `${(code || 'UN').toUpperCase()}:${w}x${h}`;
  let hit = cache.get(key);
  if (!hit) {
    hit = render(code, w, h);
    cache.set(key, hit);
  }
  return hit;
}

function clamp(v: number): number {
  return v < 0 ? 0 : v > 255 ? 255 : v;
}

function unknownFlag(w: number, h: number): ImageData {
  const out = new ImageData(w, h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const lit = bayer8(x, y) + 0.5 > 0.62;
      const v = lit ? 74 : 30;
      const i = (y * w + x) * 4;
      out.data[i] = v;
      out.data[i + 1] = v;
      out.data[i + 2] = v + 4;
      out.data[i + 3] = 255;
    }
  }
  return out;
}

async function aspectOf(url: string): Promise<number> {
  try {
    const text = await (await fetch(url)).text();
    const vb = text.match(/viewBox\s*=\s*["']\s*[-\d.]+[\s,]+[-\d.]+[\s,]+([\d.]+)[\s,]+([\d.]+)\s*["']/i);
    if (vb) {
      const a = parseFloat(vb[1]) / parseFloat(vb[2]);
      if (a > 0 && Number.isFinite(a)) return a;
    }
    const wm = text.match(/<svg[^>]*\swidth\s*=\s*["']([\d.]+)/i);
    const hm = text.match(/<svg[^>]*\sheight\s*=\s*["']([\d.]+)/i);
    if (wm && hm) {
      const a = parseFloat(wm[1]) / parseFloat(hm[1]);
      if (a > 0 && Number.isFinite(a)) return a;
    }
  } catch {
  }
  return FALLBACK_ASPECT;
}

async function render(code: string | null | undefined, w: number, h: number): Promise<ImageData> {
  if (!code || code.toUpperCase() === 'UN') return unknownFlag(w, h);
  try {
    const url = `/flags/${code.toLowerCase()}.svg`;
    const [img, ratio] = await Promise.all([
      new Promise<HTMLImageElement>((resolve, reject) => {
        const el = new Image();
        el.onload = () => resolve(el);
        el.onerror = () => reject(new Error('flag'));
        el.src = url;
      }),
      aspectOf(url),
    ]);

    const S = SUPERSAMPLE;
    const big = document.createElement('canvas');
    big.width = w * S;
    big.height = h * S;
    const g = big.getContext('2d', { willReadFrequently: true });
    if (!g) return unknownFlag(w, h);
    g.imageSmoothingEnabled = true;
    g.imageSmoothingQuality = 'high';

    let dw = big.width;
    let dh = big.height;
    if (ratio > w / h) dw = big.height * ratio;
    else dh = big.width / ratio;
    g.drawImage(img, (big.width - dw) / 2, (big.height - dh) / 2, dw, dh);

    const src = g.getImageData(0, 0, big.width, big.height).data;
    const out = new ImageData(w, h);
    const n = S * S;
    for (let y = 0; y < h; y++) {
      for (let x = 0; x < w; x++) {
        let r = 0;
        let gr = 0;
        let b = 0;
        let a = 0;
        for (let sy = 0; sy < S; sy++) {
          for (let sx = 0; sx < S; sx++) {
            const i = ((y * S + sy) * big.width + (x * S + sx)) * 4;
            const al = src[i + 3] / 255;
            r += src[i] * al;
            gr += src[i + 1] * al;
            b += src[i + 2] * al;
            a += al;
          }
        }
        const gap = 1 - a / n;
        const k = 1 + bayer8(x, y) * 0.14;
        const o = (y * w + x) * 4;
        out.data[o] = clamp((r / n + TILE_FLOOR * gap) * k);
        out.data[o + 1] = clamp((gr / n + TILE_FLOOR * gap) * k);
        out.data[o + 2] = clamp((b / n + TILE_FLOOR * gap) * k);
        out.data[o + 3] = 255;
      }
    }
    return out;
  } catch {
    return unknownFlag(w, h);
  }
}
