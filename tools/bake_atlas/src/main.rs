use fontdue::{Font, FontSettings};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

const PHRASES: &[&str] = &[
    // Level 1-3 Korean phrases
    "안녕하세요",
    "감사합니다",
    "죄송합니다",
    "잠시만요",
    "어디예요?",
    "네, 알겠어요",
    "물 주세요",
    "아이스 아메리카노 한 잔 주세요",
    "카드 되나요?",
    "이거 얼마예요?",
    "화장실이 어디예요?",
    "영수증 주세요",
    "잘 먹었습니다",
    "잘 먹겠습니다",
    "배고파요",
    "역이 어디예요?",
    "몇 시예요?",
    "괜찮아요",
    // English prompts & UI labels
    "Hello (polite)",
    "Just a moment",
    "One iced Americano",
    "How much is this?",
    "Before a meal",
    "Where is the station?",
    "DARK",
    "LIGHT",
    "?",
    "CLOSE",
    // Romanized pronunciations & short descriptions
    "an-nyeong-ha-se-yo",
    "gam-sa-ham-ni-da",
    "joe-song-ham-ni-da",
    "jam-si-man-yo",
    "eo-di-ye-yo?",
    "ne, al-ge-sseo-yo",
    "mul ju-se-yo",
    "a-i-seu a-me-ri-ka-no han jan ju-se-yo",
    "ka-deu doe-na-yo?",
    "i-geo eol-ma-ye-yo?",
    "hwa-jang-sil-i eo-di-ye-yo?",
    "yeong-su-jeung ju-se-yo",
    "jal meo-geot-seum-ni-da",
    "jal meok-get-seum-ni-da",
    "bae-go-pa-yo",
    "yeog-i eo-di-ye-yo?",
    "myeot si-ye-yo?",
    "gwaen-cha-na-yo",
    "Standard polite greeting.",
    "Polite way to say thank you.",
    "Polite apology.",
    "Excuse me / wait a second.",
    "Asking where something is.",
    "Yes, I understand.",
    "Asking for water.",
    "Ordering an iced Americano.",
    "Asking if card payment works.",
    "Asking the price of an item.",
    "Asking where the restroom is.",
    "Asking for a receipt.",
    "Said after finishing a meal.",
    "Said before starting a meal.",
    "Saying you are hungry.",
    "Asking where the station is.",
    "Asking what time it is.",
    "It is okay / I am fine.",
];

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

struct RasterLine {
    width: u32,
    glyphs: Vec<(u32, fontdue::Metrics, Vec<u8>)>,
}

fn wrap_phrase(font: &Font, phrase: &str, px_size: f32, max_w: u32) -> Vec<RasterLine> {
    let mut lines: Vec<RasterLine> = Vec::new();
    let mut cur_glyphs = Vec::new();
    let mut cur_w: u32 = 0;
    let tokens: Vec<String> = phrase.split_inclusive(' ').map(str::to_string).collect();

    let flush_line = |lines: &mut Vec<RasterLine>,
                      glyphs: &mut Vec<(u32, fontdue::Metrics, Vec<u8>)>,
                      w: &mut u32| {
        if !glyphs.is_empty() {
            lines.push(RasterLine {
                width: (*w).max(1),
                glyphs: std::mem::take(glyphs),
            });
            *w = 0;
        }
    };

    for token in tokens {
        let mut token_glyphs = Vec::new();
        let mut token_w: u32 = 0;
        for ch in token.chars() {
            let (metrics, bitmap) = font.rasterize(ch, px_size);
            let advance = metrics.advance_width.ceil().max(1.0) as u32;
            token_glyphs.push((token_w, metrics, bitmap));
            token_w += advance;
        }

        if cur_w > 0 && cur_w + token_w > max_w {
            flush_line(&mut lines, &mut cur_glyphs, &mut cur_w);
        }

        if token_w > max_w {
            for (_, metrics, bitmap) in token_glyphs {
                let adv = metrics.advance_width.ceil().max(1.0) as u32;
                if cur_w > 0 && cur_w + adv > max_w {
                    flush_line(&mut lines, &mut cur_glyphs, &mut cur_w);
                }
                cur_glyphs.push((cur_w, metrics, bitmap));
                cur_w += adv;
            }
        } else {
            for (rel_x, metrics, bitmap) in token_glyphs {
                cur_glyphs.push((cur_w + rel_x, metrics, bitmap));
            }
            cur_w += token_w;
        }
    }

    flush_line(&mut lines, &mut cur_glyphs, &mut cur_w);
    if lines.is_empty() {
        lines.push(RasterLine {
            width: 1,
            glyphs: Vec::new(),
        });
    }
    lines
}

struct PackedEntry {
    hash: u64,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    lines: u32,
    alpha: Vec<u8>,
}

fn main() {
    let mut args = env::args().skip(1);
    let font_path = PathBuf::from(
        args.next()
            .unwrap_or_else(|| "assets/NotoSansKR-Regular.ttf".into()),
    );
    let bin_path = PathBuf::from(args.next().unwrap_or_else(|| "src/hangul_atlas.bin".into()));
    let px_size: f32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(44.0);

    let font_bytes = fs::read(&font_path).expect("failed to read TTF font");
    let font = Font::from_bytes(font_bytes.as_slice(), FontSettings::default())
        .expect("failed to parse TTF font");

    let atlas_w: u32 = 1024;
    let pad: u32 = 12;
    let line_h: u32 = (px_size * 1.35).ceil() as u32;
    let line_gap: u32 = (px_size * 0.18).ceil() as u32;
    let max_box_w: u32 = atlas_w - pad * 2;

    let mut seen_hashes: HashMap<u64, &str> = HashMap::with_capacity(PHRASES.len());
    for &phrase in PHRASES {
        let h = fnv1a_64(phrase.as_bytes());
        if let Some(&prev) = seen_hashes.get(&h) {
            if prev != phrase {
                panic!(
                    "FNV-1a 64-bit collision between {:?} and {:?} (hash=0x{h:016X})",
                    prev, phrase
                );
            }
        } else {
            seen_hashes.insert(h, phrase);
        }
    }

    let mut shelf_y: u32 = pad;
    let mut shelf_h: u32 = 0;
    let mut pen_x: u32 = pad;
    let mut entries: Vec<PackedEntry> = Vec::with_capacity(PHRASES.len());

    for &phrase in PHRASES {
        let lines = wrap_phrase(&font, phrase, px_size, max_box_w);
        let line_count = lines.len() as u32;
        let box_w = lines
            .iter()
            .map(|l| l.width)
            .max()
            .unwrap_or(1)
            .min(max_box_w);
        let box_h = line_count * line_h + line_count.saturating_sub(1) * line_gap;

        if pen_x > pad && pen_x + box_w + pad > atlas_w {
            shelf_y += shelf_h + pad;
            shelf_h = 0;
            pen_x = pad;
        }

        let mut alpha = vec![0_u8; (box_w * box_h) as usize];
        for (line_idx, line) in lines.iter().enumerate() {
            let y_top = line_idx as u32 * (line_h + line_gap);
            let baseline = y_top as i32 + (px_size * 0.85) as i32;

            for (x_off, metrics, bitmap) in &line.glyphs {
                let gx0 = *x_off as i32 + metrics.xmin;
                let gy0 = baseline - metrics.ymin - metrics.height as i32;
                for row in 0..metrics.height {
                    for col in 0..metrics.width {
                        let dx = gx0 + col as i32;
                        let dy = gy0 + row as i32;
                        if dx >= 0 && dy >= 0 && (dx as u32) < box_w && (dy as u32) < box_h {
                            let a = bitmap[row * metrics.width + col];
                            let idx = (dy as u32 * box_w + dx as u32) as usize;
                            alpha[idx] = alpha[idx].max(a);
                        }
                    }
                }
            }
        }

        entries.push(PackedEntry {
            hash: fnv1a_64(phrase.as_bytes()),
            x: pen_x,
            y: shelf_y,
            w: box_w,
            h: box_h,
            lines: line_count,
            alpha,
        });

        pen_x += box_w + pad;
        shelf_h = shelf_h.max(box_h);
    }

    let atlas_h = (shelf_y + shelf_h + pad).next_power_of_two().max(256);
    let mut atlas_rgba = vec![0_u32; (atlas_w * atlas_h) as usize];

    for entry in &entries {
        for ly in 0..entry.h {
            for lx in 0..entry.w {
                let a = entry.alpha[(ly * entry.w + lx) as usize];
                if a != 0 {
                    atlas_rgba[((entry.y + ly) * atlas_w + (entry.x + lx)) as usize] =
                        ((a as u32) << 24) | 0x00FF_FFFF;
                }
            }
        }
    }

    let mut blob = Vec::with_capacity(16 + entries.len() * 28 + atlas_rgba.len() * 4);
    blob.extend_from_slice(b"KATL");
    blob.extend_from_slice(&atlas_w.to_le_bytes());
    blob.extend_from_slice(&atlas_h.to_le_bytes());
    blob.extend_from_slice(&(entries.len() as u32).to_le_bytes());

    for entry in &entries {
        blob.extend_from_slice(&entry.hash.to_le_bytes());
        blob.extend_from_slice(&entry.x.to_le_bytes());
        blob.extend_from_slice(&entry.y.to_le_bytes());
        blob.extend_from_slice(&entry.w.to_le_bytes());
        blob.extend_from_slice(&entry.h.to_le_bytes());
        blob.extend_from_slice(&entry.lines.to_le_bytes());
    }

    for px in atlas_rgba {
        blob.extend_from_slice(&px.to_le_bytes());
    }

    if let Some(parent) = bin_path.parent() {
        fs::create_dir_all(parent).ok();
    }
    fs::write(&bin_path, blob).expect("failed to write hangul_atlas.bin");
}
