//! Pixel texture engine: original seeded procedural generators, tasteful
//! shading, palette parsing and Rust-only PNG encoding (docs/05).

use crate::ir::TextureNode;

pub const GENERATORS: &[&str] = &["ore", "planks", "stone", "metal", "leaves"];

pub fn parse_hex_color(hex: &str) -> Option<[u8; 4]> {
    let h = hex.trim().trim_start_matches('#');
    if h.len() != 6 && h.len() != 8 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    let a = if h.len() == 8 {
        u8::from_str_radix(&h[6..8], 16).ok()?
    } else {
        255
    };
    Some([r, g, b, a])
}

pub fn valid_palette(palette: &[String]) -> bool {
    !palette.is_empty() && palette.iter().all(|c| parse_hex_color(c).is_some())
}

pub fn default_palette() -> Vec<String> {
    vec![
        "#1b1f27".to_string(),
        "#2e3440".to_string(),
        "#4b5563".to_string(),
        "#7b8798".to_string(),
        "#c2ccd9".to_string(),
    ]
}

fn colors_from_palette(palette: &[String]) -> Vec<[u8; 4]> {
    let mut colors: Vec<[u8; 4]> = palette.iter().filter_map(|c| parse_hex_color(c)).collect();
    if colors.is_empty() {
        colors = default_palette()
            .iter()
            .filter_map(|c| parse_hex_color(c))
            .collect();
    }
    while colors.len() < 5 {
        let last = *colors.last().unwrap_or(&[128, 128, 128, 255]);
        colors.push(last);
    }
    colors.truncate(5);
    // Order dark -> light if caller gave us a reasonable palette.
    colors
}

struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_add(0x9e37_79b9_7f4a_7c15))
    }
    fn next_u64(&mut self) -> u64 {
        let mut z = self.0;
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    fn range(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() as usize) % n
        }
    }
}

fn hash2(x: i32, y: i32, seed: u64) -> u64 {
    let mut h = seed
        ^ (x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (y as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h
}

fn shade(color: [u8; 4], factor: f32) -> [u8; 4] {
    let f = factor.clamp(0.5, 1.6);
    [
        ((color[0] as f32) * f).clamp(0.0, 255.0) as u8,
        ((color[1] as f32) * f).clamp(0.0, 255.0) as u8,
        ((color[2] as f32) * f).clamp(0.0, 255.0) as u8,
        color[3],
    ]
}

fn generate_16(generator: &str, seed: u64, colors: &[[u8; 4]; 5]) -> [[u8; 4]; 256] {
    let mut out = [[0u8; 4]; 256];
    let mut rng = Rng::new(seed ^ 0xa5a5_5a5a);
    match generator {
        "stone" => {
            for y in 0..16 {
                for x in 0..16 {
                    let h = hash2(x as i32, y as i32, seed);
                    let n = (h % 100) as f32 / 100.0;
                    let band =
                        ((x as f32 * 0.35 + (y as f32 * 0.8).sin() * 1.5 + n * 2.2) as usize) % 5;
                    let mut c = colors[band.min(4)];
                    if hash2(x as i32 / 2, y as i32, seed.wrapping_mul(3)) % 17 == 0 {
                        c = shade(colors[1], 0.82);
                    }
                    if y < 2 || x < 1 {
                        c = shade(c, 1.12);
                    } else if y > 13 || x > 14 {
                        c = shade(c, 0.84);
                    }
                    out[y * 16 + x] = c;
                }
            }
            // a couple of chipped veins
            for _ in 0..3 {
                let mut vx = rng.range(14) as i32 + 1;
                let mut vy = rng.range(14) as i32 + 1;
                for _ in 0..5 {
                    if (0..16).contains(&vx) && (0..16).contains(&vy) {
                        out[(vy as usize) * 16 + vx as usize] = shade(colors[0], 0.75);
                    }
                    vx += if rng.range(2) == 0 { 1 } else { -1 };
                    vy += 1;
                }
            }
        }
        "ore" => {
            // stone base with a few clustered mineral pockets
            let mut base = [[0u8; 4]; 256];
            for y in 0..16 {
                for x in 0..16 {
                    let n = (hash2(x as i32, y as i32, seed) % 100) as f32 / 100.0;
                    let mut c = if n > 0.72 {
                        colors[2]
                    } else if n > 0.34 {
                        colors[1]
                    } else {
                        colors[0]
                    };
                    if y < 2 || x < 1 {
                        c = shade(c, 1.08);
                    }
                    base[y * 16 + x] = c;
                }
            }
            let blobs = 4 + rng.range(3);
            for _ in 0..blobs {
                let cx = rng.range(12) as f32 + 2.0;
                let cy = rng.range(12) as f32 + 2.0;
                let rx = 1.2 + rng.next_f32() * 1.5;
                let ry = 1.0 + rng.next_f32() * 1.4;
                for y in 0..16 {
                    for x in 0..16 {
                        let dx = (x as f32 + 0.5 - cx) / rx;
                        let dy = (y as f32 + 0.5 - cy) / ry;
                        let d = (dx * dx + dy * dy).sqrt();
                        if d < 1.0 {
                            let h = (hash2(x as i32, y as i32, seed.wrapping_add(77)) % 100) as f32
                                / 100.0;
                            let c = if d < 0.42 && h > 0.25 {
                                colors[4]
                            } else if d < 0.78 {
                                colors[3]
                            } else if h > 0.5 {
                                colors[2]
                            } else {
                                shade(colors[2], 0.84)
                            };
                            base[y * 16 + x] = c;
                        }
                    }
                }
            }
            out = base;
        }
        "planks" => {
            let row_seams = [3usize, 11, 6, 13];
            for y in 0..16 {
                let plank_row = y / 4;
                for x in 0..16 {
                    let local_y = y % 4;
                    let grain = (hash2(x as i32 / 3, y as i32, seed.wrapping_add(plank_row as u64))
                        % 100) as f32
                        / 100.0;
                    let mut c = colors[1];
                    if grain > 0.74 {
                        c = colors[2];
                    } else if grain < 0.24 {
                        c = colors[0];
                    } else if grain > 0.46 {
                        c = shade(colors[2], 1.08);
                    }
                    if local_y == 0 {
                        c = colors[0];
                    } else if local_y == 1 {
                        c = shade(colors[2], 1.12);
                    } else if local_y == 3 {
                        c = shade(c, 0.86);
                    }
                    if x == row_seams[plank_row % 4] {
                        c = shade(colors[0], 0.78);
                    }
                    // tiny knot
                    if plank_row == 2 && x == 5 && local_y == 2 {
                        c = colors[3];
                    }
                    out[y * 16 + x] = c;
                }
            }
        }
        "metal" => {
            for y in 0..16 {
                for x in 0..16 {
                    let brush =
                        (hash2(x as i32, y as i32 / 2, seed.wrapping_add(5)) % 100) as f32 / 100.0;
                    let sweep = ((x as f32 * 0.9 + y as f32 * 0.35).sin() * 0.5 + 0.5) * 0.45;
                    let t = (brush * 0.55 + sweep).clamp(0.0, 1.0);
                    let mut c = if t > 0.82 {
                        colors[4]
                    } else if t > 0.58 {
                        colors[3]
                    } else if t > 0.3 {
                        colors[2]
                    } else if t > 0.12 {
                        colors[1]
                    } else {
                        colors[0]
                    };
                    // geometric edge bevel
                    if x == 0 || y == 0 {
                        c = shade(c, 1.18);
                    }
                    if x == 15 || y == 15 {
                        c = shade(c, 0.72);
                    }
                    if (x == 1 || x == 14) && (y == 1 || y == 14) {
                        c = colors[4];
                    }
                    if (x == 2 || x == 13) && (y == 2 || y == 13) {
                        c = shade(colors[1], 0.7);
                    }
                    out[y * 16 + x] = c;
                }
            }
            // diagonal sheen
            for i in 2..9 {
                out[(i * 16 + (i + 2)).min(255)] = shade(colors[4], 1.08);
            }
        }
        "leaves" => {
            let mut base = [[0u8; 4]; 256];
            for y in 0..16 {
                for x in 0..16 {
                    let cell = hash2(x as i32 / 2, y as i32 / 2, seed.wrapping_add(19)) % 100;
                    let micro = hash2(x as i32, y as i32, seed.wrapping_add(3)) % 100;
                    let v = (cell as f32 * 0.55 + micro as f32 * 0.45) / 100.0;
                    let mut c = if v > 0.82 {
                        colors[4]
                    } else if v > 0.62 {
                        colors[3]
                    } else if v > 0.4 {
                        colors[2]
                    } else if v > 0.2 {
                        colors[1]
                    } else {
                        colors[0]
                    };
                    if (x + y * 3 + (seed as usize % 5)) % 11 == 0 {
                        c = colors[0];
                    }
                    if (x * 2 + y) % 13 == 0 && micro > 50 {
                        c = shade(colors[4], 1.05);
                    }
                    base[y * 16 + x] = c;
                }
            }
            out = base;
        }
        _ => {
            // Unknown generators are validated before calling; fall back to stone.
            return generate_16("stone", seed, colors);
        }
    }
    out
}

/// Generate an original procedural texture from a seed and palette.
pub fn generate_texture(
    size: u16,
    generator: &str,
    seed: u64,
    palette: &[String],
) -> Result<(Vec<u8>, Vec<String>, String), String> {
    if !GENERATORS.contains(&generator) {
        return Err(format!("unknown texture generator {generator}"));
    }
    if size == 0 {
        return Err("texture size is zero".to_string());
    }
    let palette_model = if palette.is_empty() {
        default_palette()
    } else {
        if !valid_palette(palette) {
            return Err("palette contains invalid hex color".to_string());
        }
        palette.to_vec()
    };
    let colors_vec = colors_from_palette(&palette_model);
    let colors: [[u8; 4]; 5] = [
        colors_vec[0],
        colors_vec[1],
        colors_vec[2],
        colors_vec[3],
        colors_vec[4],
    ];
    let logical = generate_16(generator, seed, &colors);
    let s = size as usize;
    let mut pixels = Vec::with_capacity(s * s * 4);
    for y in 0..s {
        let ly = ((y * 16) / s).min(15);
        for x in 0..s {
            let lx = ((x * 16) / s).min(15);
            let c = logical[ly * 16 + lx];
            pixels.extend_from_slice(&c);
        }
    }
    let note = format!("تولید خودکار «{generator}» با دانهٔ {seed}");
    Ok((pixels, palette_model, note))
}

/// Tasteful edge shading + slight directional highlight, deterministic.
pub fn shade_texture(size: u16, pixels: &[u8], strength: u8) -> Vec<u8> {
    let s = size as usize;
    let expected = s * s * 4;
    let mut out = vec![0u8; expected];
    if pixels.len() < expected {
        return pixels.to_vec();
    }
    let strength = strength.clamp(1, 3) as f32;
    for y in 0..s {
        for x in 0..s {
            let idx = (y * s + x) * 4;
            let px = [
                pixels[idx],
                pixels[idx + 1],
                pixels[idx + 2],
                pixels[idx + 3],
            ];
            if px[3] == 0 {
                out[idx..idx + 4].copy_from_slice(&px);
                continue;
            }
            let nx = x as f32 / (s.max(2) - 1) as f32;
            let ny = y as f32 / (s.max(2) - 1) as f32;
            let mut factor =
                1.0 + (0.16 - 0.28 * (nx * 0.42 + ny * 0.58)) * (0.65 + strength * 0.2);
            // subtle bevel relative to upper-left neighbour
            let lum = |c: [u8; 4]| -> f32 {
                0.299 * c[0] as f32 + 0.587 * c[1] as f32 + 0.114 * c[2] as f32
            };
            if x > 0 && y > 0 {
                let nidx = ((y - 1) * s + (x - 1)) * 4;
                let npx = [
                    pixels[nidx],
                    pixels[nidx + 1],
                    pixels[nidx + 2],
                    pixels[nidx + 3],
                ];
                let diff = (lum(px) - lum(npx)) / 255.0;
                factor += diff.clamp(-0.2, 0.2) * 0.25 * strength;
            }
            if y == 0 || x == 0 {
                factor += 0.035 * strength;
            }
            if y == s - 1 || x == s - 1 {
                factor -= 0.075 * strength;
            }
            let mut c = shade(px, factor);
            // gentle saturation lift
            let avg = (c[0] as f32 + c[1] as f32 + c[2] as f32) / 3.0;
            for channel in c[..3].iter_mut() {
                let v = avg + (*channel as f32 - avg) * (1.0 + 0.07 * strength);
                *channel = v.clamp(0.0, 255.0) as u8;
            }
            c[3] = px[3];
            out[idx..idx + 4].copy_from_slice(&c);
        }
    }
    out
}

/// Rust-only PNG encoding (UI never encodes PNGs; used on save/export).
pub fn encode_png(tex: &TextureNode) -> Result<Vec<u8>, String> {
    let s = tex.size as usize;
    let expected = s * s * 4;
    if tex.pixels.len() != expected {
        return Err(format!(
            "texture {} has {} bytes, expected {}",
            tex.id,
            tex.pixels.len(),
            expected
        ));
    }
    encode_png_rgba(tex.size as u32, tex.size as u32, &tex.pixels)
}

/// Encode arbitrary width x height RGBA8 pixels as a valid PNG (used for the
/// 64x32 humanoid armor sheets in stage 13).
pub fn encode_png_rgba(width: u32, height: u32, pixels: &[u8]) -> Result<Vec<u8>, String> {
    let expected = width as usize * height as usize * 4;
    if pixels.len() != expected {
        return Err(format!(
            "rgba buffer has {} bytes, expected {} for {width}x{height}",
            pixels.len(),
            expected
        ));
    }
    let raw = pixels.to_vec();
    let shared = SharedBuf::new();
    let sink = shared.clone();
    let mut encoder = png::Encoder::new(sink, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::default());
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("png header: {e}"))?;
    writer
        .write_image_data(&raw)
        .map_err(|e| format!("png data: {e}"))?;
    writer.finish().map_err(|e| format!("png finish: {e}"))?;
    Ok(shared.take())
}

#[derive(Clone)]
struct SharedBuf(std::rc::Rc<std::cell::RefCell<Vec<u8>>>);

impl SharedBuf {
    fn new() -> Self {
        Self(std::rc::Rc::new(std::cell::RefCell::new(Vec::new())))
    }
    fn take(&self) -> Vec<u8> {
        self.0.borrow().clone()
    }
}

impl std::io::Write for SharedBuf {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::ember_palette;
    use crate::ir::Provenance;

    #[test]
    fn all_generators_are_deterministic_and_fill_buffer() {
        for generator in GENERATORS {
            let (a, _, _) = generate_texture(16, generator, 42, &ember_palette()).unwrap();
            let (b, _, _) = generate_texture(16, generator, 42, &ember_palette()).unwrap();
            assert_eq!(a, b);
            assert_eq!(a.len(), 16 * 16 * 4);
            let (c, _, _) = generate_texture(16, generator, 43, &ember_palette()).unwrap();
            assert_ne!(a, c, "{generator} should vary with seed");
            let (big, _, _) = generate_texture(64, generator, 42, &ember_palette()).unwrap();
            assert_eq!(big.len(), 64 * 64 * 4);
        }
    }

    #[test]
    fn shading_is_deterministic_changes_pixels_and_keeps_length() {
        let (pixels, _, _) = generate_texture(16, "stone", 7, &ember_palette()).unwrap();
        let a = shade_texture(16, &pixels, 1);
        let b = shade_texture(16, &pixels, 1);
        assert_eq!(a, b);
        assert_eq!(a.len(), pixels.len());
        assert_ne!(a, pixels);
    }

    #[test]
    fn png_encoding_produces_valid_png_signature_and_dimensions() {
        let (pixels, palette, _) = generate_texture(16, "ore", 9, &ember_palette()).unwrap();
        let tex = TextureNode {
            uuid: "u".into(),
            id: "firecraft:item/test".into(),
            size: 16,
            pixels,
            palette,
            provenance: Provenance::default(),
        };
        let png_bytes = encode_png(&tex).unwrap();
        assert_eq!(&png_bytes[0..8], b"\x89PNG\r\n\x1a\n");
        // IHDR width/height big-endian
        assert_eq!(&png_bytes[16..20], &16u32.to_be_bytes());
        assert_eq!(&png_bytes[20..24], &16u32.to_be_bytes());
        // deterministic bytes
        assert_eq!(png_bytes, encode_png(&tex).unwrap());
    }
}
