// Cached object thumbnails (stage 19). A small LRU (max 64 entries) keeps RAM
// bounded on weak PCs and avoids creating 500 live canvases/WebGL contexts.
export interface ThumbSource {
  uuid: string;
  size: number;
  pixels: number[];
}

const MAX_THUMBS = 64;
const cache = new Map<string, string>();

function signature(tex: ThumbSource): string {
  const px = tex.pixels;
  const n = px.length;
  let h = 2166136261;
  const step = Math.max(1, Math.floor(n / 97));
  for (let i = 0; i < n; i += step) {
    h ^= px[i] & 0xff;
    h = Math.imul(h, 16777619);
  }
  return `${tex.uuid}:${tex.size}:${n}:${h >>> 0}`;
}

export function thumbCacheSize(): number {
  return cache.size;
}

export function getThumb(tex: ThumbSource): string {
  const key = signature(tex);
  const hit = cache.get(key);
  if (hit) {
    cache.delete(key);
    cache.set(key, hit);
    return hit;
  }
  const canvas = document.createElement('canvas');
  const size = Math.max(1, Math.min(64, tex.size));
  canvas.width = size;
  canvas.height = size;
  const ctx = canvas.getContext('2d');
  let url = '';
  if (ctx && tex.pixels.length >= tex.size * tex.size * 4) {
    const data = new Uint8ClampedArray(tex.size * tex.size * 4);
    for (let i = 0; i < data.length; i++) data[i] = tex.pixels[i];
    if (tex.size === size) {
      ctx.putImageData(new ImageData(data, tex.size, tex.size), 0, 0);
    } else {
      const tmp = document.createElement('canvas');
      tmp.width = tex.size;
      tmp.height = tex.size;
      const tctx = tmp.getContext('2d');
      if (tctx) {
        tctx.putImageData(new ImageData(data, tex.size, tex.size), 0, 0);
        ctx.imageSmoothingEnabled = false;
        ctx.drawImage(tmp, 0, 0, size, size);
      }
    }
    url = canvas.toDataURL('image/png');
  }
  while (cache.size >= MAX_THUMBS) {
    const first = cache.keys().next().value;
    if (first === undefined) break;
    cache.delete(first);
  }
  cache.set(key, url);
  return url;
}
