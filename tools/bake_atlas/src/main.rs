use fontdue::{Font, FontSettings};
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const ATLAS_MAGIC: &[u8; 4] = b"KGLY";
const ATLAS_VERSION: u32 = 1;

struct RasterGlyph {
    codepoint: u32,
    w: u16,
    h: u16,
    xmin: i16,
    ymin: i16,
    advance: u16,
    bitmap: Vec<u8>,
}

struct PackedGlyph {
    codepoint: u32,
    x: u16,
    y: u16,
    w: u16,
    h: u16,
    xmin: i16,
    ymin: i16,
    advance: u16,
    bitmap: Vec<u8>,
}

fn collect_chars_from_dir(dir: &Path, chars: &mut BTreeSet<char>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_chars_from_dir(&path, chars);
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            if let Ok(content) = fs::read_to_string(&path) {
                for ch in content.chars() {
                    if !ch.is_ascii() && !ch.is_control() {
                        chars.insert(ch);
                    }
                }
            }
        }
    }
}

fn pack_glyphs(glyphs: Vec<RasterGlyph>, atlas_w: u32, pad: u32) -> (u32, Vec<PackedGlyph>) {
    let mut pen_x = pad;
    let mut shelf_y = pad;
    let mut shelf_h = 0_u32;
    let mut packed = Vec::with_capacity(glyphs.len());

    for g in glyphs {
        let gw = u32::from(g.w);
        let gh = u32::from(g.h);
        if gw > 0 && gh > 0 {
            if pen_x > pad && pen_x + gw + pad > atlas_w {
                shelf_y += shelf_h + pad;
                shelf_h = 0;
                pen_x = pad;
            }
            let x = pen_x;
            let y = shelf_y;
            pen_x += gw + pad;
            shelf_h = shelf_h.max(gh);
            packed.push(PackedGlyph {
                codepoint: g.codepoint,
                x: x.try_into().expect("atlas x exceeds u16"),
                y: y.try_into().expect("atlas y exceeds u16"),
                w: g.w,
                h: g.h,
                xmin: g.xmin,
                ymin: g.ymin,
                advance: g.advance,
                bitmap: g.bitmap,
            });
        } else {
            packed.push(PackedGlyph {
                codepoint: g.codepoint,
                x: 0,
                y: 0,
                w: 0,
                h: 0,
                xmin: g.xmin,
                ymin: g.ymin,
                advance: g.advance,
                bitmap: Vec::new(),
            });
        }
    }

    let atlas_h = (shelf_y + shelf_h + pad).max(16);
    (atlas_h, packed)
}

fn render_icon_rgba(font: &Font, glyph_ch: char, size: u32) -> Vec<u8> {
    let s = size as f32;
    let radius = s * 0.22;
    let half = s * 0.5;
    let mut rgba = vec![0_u8; (size * size * 4) as usize];

    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            // Rounded square SDF for clean anti-aliased icon silhouette.
            let qx = (px - half).abs() - (half - radius);
            let qy = (py - half).abs() - (half - radius);
            let dist = (qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0)) - radius;
            let cov = (0.5 - dist).clamp(0.0, 1.0);
            if cov <= 0.0 {
                continue;
            }

            let t = (px + py) / (2.0 * s);
            let dx = (px - s * 0.28) / s;
            let dy = (py - s * 0.24) / s;
            let glow = (1.0 - (dx * dx + dy * dy).sqrt() * 1.45).clamp(0.0, 1.0);

            // Rich indigo -> royal violet gradient with soft top-left highlight.
            let mut r = 49.0 + 48.0 * t + 36.0 * glow * glow;
            let mut g = 46.0 + 38.0 * t + 44.0 * glow * glow;
            let mut b = 129.0 + 96.0 * t + 28.0 * glow * glow;

            // Subtle inner crisp border ring.
            let border_dist = (dist + s * 0.025).abs();
            if border_dist < s * 0.012 && dist < -s * 0.012 {
                let ring = 1.0 - border_dist / (s * 0.012);
                r += ring * 55.0;
                g += ring * 65.0;
                b += ring * 75.0;
            }

            // Warm coral accent bar near the bottom edge.
            let bar_w = s * 0.26;
            let bar_h = s * 0.055;
            let bar_y = s * 0.80;
            if (px - half).abs() <= bar_w * 0.5 && (py - bar_y).abs() <= bar_h * 0.5 {
                let br = bar_h * 0.5;
                let bqx = (px - half).abs() - (bar_w * 0.5 - br);
                let bqy = (py - bar_y).abs() - (bar_h * 0.5 - br);
                let bdist = bqx.max(0.0).hypot(bqy.max(0.0)) + bqx.max(bqy).min(0.0) - br;
                let bcov = (0.5 - bdist).clamp(0.0, 1.0);
                r = r * (1.0 - bcov) + 52.0 * bcov;
                g = g * (1.0 - bcov) + 211.0 * bcov;
                b = b * (1.0 - bcov) + 153.0 * bcov;
            }

            let idx = ((y * size + x) * 4) as usize;
            rgba[idx] = r.round().clamp(0.0, 255.0) as u8;
            rgba[idx + 1] = g.round().clamp(0.0, 255.0) as u8;
            rgba[idx + 2] = b.round().clamp(0.0, 255.0) as u8;
            rgba[idx + 3] = (cov * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }

    let glyph_px = s * 0.56;
    let (metrics, bitmap) = font.rasterize(glyph_ch, glyph_px);
    let gx0 = ((size as i32 - metrics.width as i32) / 2).max(0);
    let gy0 = ((s * 0.44) - metrics.height as f32 * 0.5).round() as i32;

    for row in 0..metrics.height {
        for col in 0..metrics.width {
            let a = bitmap[row * metrics.width + col];
            if a == 0 {
                continue;
            }
            // Subtle drop shadow underneath glyph.
            for (ox, oy, sr, sg, sb, sa_mul) in [
                (
                    0_i32,
                    (s * 0.025).round().max(1.0) as i32,
                    15.0_f32,
                    23.0_f32,
                    42.0_f32,
                    0.35_f32,
                ),
                (0_i32, 0_i32, 248.0_f32, 250.0_f32, 252.0_f32, 1.0_f32),
            ] {
                let dx = gx0 + col as i32 + ox;
                let dy = gy0 + row as i32 + oy;
                if dx >= 0 && dy >= 0 && (dx as u32) < size && (dy as u32) < size {
                    let idx = ((dy as u32 * size + dx as u32) * 4) as usize;
                    let dst_a = rgba[idx + 3] as f32 / 255.0;
                    if dst_a <= 0.0 {
                        continue;
                    }
                    let src_a = (a as f32 / 255.0) * sa_mul;
                    let inv = 1.0 - src_a;
                    rgba[idx] = (sr * src_a + rgba[idx] as f32 * inv)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                    rgba[idx + 1] = (sg * src_a + rgba[idx + 1] as f32 * inv)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                    rgba[idx + 2] = (sb * src_a + rgba[idx + 2] as f32 * inv)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                }
            }
        }
    }

    rgba
}

fn main() {
    let mut args = env::args().skip(1);
    let first = args.next();
    if first.as_deref() == Some("--dump-icon") {
        let font_path = PathBuf::from(
            args.next()
                .unwrap_or_else(|| "assets/NotoSansKR-Regular.ttf".into()),
        );
        let size: u32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(192);
        let out_path = PathBuf::from(args.next().expect("missing output path"));
        let font_bytes = fs::read(&font_path).expect("failed to read TTF font");
        let font = Font::from_bytes(font_bytes.as_slice(), FontSettings::default())
            .expect("failed to parse TTF font");
        let rgba = render_icon_rgba(&font, '한', size);
        fs::write(&out_path, rgba).expect("failed to write raw icon RGBA");
        return;
    }

    let font_path = PathBuf::from(first.unwrap_or_else(|| "assets/NotoSansKR-Regular.ttf".into()));
    let bin_path = PathBuf::from(args.next().unwrap_or_else(|| "src/glyph_atlas.bin".into()));
    let px_size: f32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(52.0);
    let src_dir = PathBuf::from(args.next().unwrap_or_else(|| "src".into()));

    let font_bytes = fs::read(&font_path).expect("failed to read TTF font");
    let font = Font::from_bytes(font_bytes.as_slice(), FontSettings::default())
        .expect("failed to parse TTF font");

    let mut chars: BTreeSet<char> = BTreeSet::new();
    for code in 0x20_u8..=0x7E_u8 {
        chars.insert(code as char);
    }
    for extra in ['·', '—', '–', '→', '←', '•', '…'] {
        chars.insert(extra);
    }
    collect_chars_from_dir(&src_dir, &mut chars);

    let line_metrics = font.horizontal_line_metrics(px_size);
    let ascent = line_metrics.map(|m| m.ascent).unwrap_or(px_size * 0.85);
    let line_height = line_metrics
        .map(|m| (m.ascent - m.descent).max(px_size))
        .unwrap_or(px_size * 1.25);

    let mut glyphs = Vec::with_capacity(chars.len());
    for ch in chars {
        if ch != ' ' && font.lookup_glyph_index(ch) == 0 {
            continue;
        }
        let (metrics, bitmap) = font.rasterize(ch, px_size);
        glyphs.push(RasterGlyph {
            codepoint: ch as u32,
            w: metrics.width.try_into().expect("glyph width exceeds u16"),
            h: metrics.height.try_into().expect("glyph height exceeds u16"),
            xmin: metrics.xmin.try_into().expect("glyph xmin exceeds i16"),
            ymin: metrics.ymin.try_into().expect("glyph ymin exceeds i16"),
            advance: metrics.advance_width.round().clamp(0.0, u16::MAX as f32) as u16,
            bitmap,
        });
    }

    let atlas_w: u32 = 512;
    let pad: u32 = 2;
    let (atlas_h, packed) = pack_glyphs(glyphs, atlas_w, pad);
    let mut alpha_pixels = vec![0_u8; (atlas_w * atlas_h) as usize];

    for g in &packed {
        for row in 0..u32::from(g.h) {
            for col in 0..u32::from(g.w) {
                let a = g.bitmap[(row * u32::from(g.w) + col) as usize];
                alpha_pixels[((u32::from(g.y) + row) * atlas_w + u32::from(g.x) + col) as usize] =
                    a;
            }
        }
    }

    let mut blob = Vec::with_capacity(32 + packed.len() * 20 + alpha_pixels.len());
    blob.extend_from_slice(ATLAS_MAGIC);
    blob.extend_from_slice(&ATLAS_VERSION.to_le_bytes());
    blob.extend_from_slice(&atlas_w.to_le_bytes());
    blob.extend_from_slice(&atlas_h.to_le_bytes());
    blob.extend_from_slice(&px_size.to_le_bytes());
    blob.extend_from_slice(&line_height.to_le_bytes());
    blob.extend_from_slice(&ascent.to_le_bytes());
    blob.extend_from_slice(&(packed.len() as u32).to_le_bytes());

    for g in &packed {
        blob.extend_from_slice(&g.codepoint.to_le_bytes());
        blob.extend_from_slice(&g.x.to_le_bytes());
        blob.extend_from_slice(&g.y.to_le_bytes());
        blob.extend_from_slice(&g.w.to_le_bytes());
        blob.extend_from_slice(&g.h.to_le_bytes());
        blob.extend_from_slice(&g.xmin.to_le_bytes());
        blob.extend_from_slice(&g.ymin.to_le_bytes());
        blob.extend_from_slice(&g.advance.to_le_bytes());
        blob.extend_from_slice(&0_u16.to_le_bytes());
    }
    blob.extend_from_slice(&alpha_pixels);

    if let Some(parent) = bin_path.parent() {
        fs::create_dir_all(parent).ok();
    }
    let byte_len = blob.len();
    fs::write(&bin_path, blob).expect("failed to write glyph_atlas.bin");
    println!(
        "Wrote {} ({} bytes, {}x{}, {} glyphs @ {}px)",
        bin_path.display(),
        byte_len,
        atlas_w,
        atlas_h,
        packed.len(),
        px_size
    );
}
