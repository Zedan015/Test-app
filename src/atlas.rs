pub const ATLAS_MAGIC: &[u8; 4] = b"KGLY";
pub const ATLAS_VERSION: u32 = 1;
const HEADER_SIZE: usize = 32;
const ENTRY_SIZE: usize = 20;

#[derive(Clone, Copy, Debug)]
pub struct GlyphEntry {
    pub codepoint: u32,
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    pub xmin: i16,
    pub ymin: i16,
    pub advance: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct TextLine {
    pub start: usize,
    pub end: usize,
    pub width: f32,
}

pub struct GlyphAtlas<'a> {
    pub width: u32,
    pub height: u32,
    pub px_size: f32,
    pub line_height: f32,
    pub ascent: f32,
    entry_count: usize,
    pixels_offset: usize,
    data: &'a [u8],
}

fn read_u16_le(data: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([data[off], data[off + 1]])
}

fn read_i16_le(data: &[u8], off: usize) -> i16 {
    i16::from_le_bytes([data[off], data[off + 1]])
}

fn read_u32_le(data: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
}

impl<'a> GlyphAtlas<'a> {
    pub fn parse(data: &'a [u8]) -> Option<Self> {
        if data.len() < HEADER_SIZE || &data[0..4] != ATLAS_MAGIC {
            return None;
        }
        let version = read_u32_le(data, 4);
        if version != ATLAS_VERSION {
            return None;
        }
        let width = read_u32_le(data, 8);
        let height = read_u32_le(data, 12);
        let px_size = f32::from_bits(read_u32_le(data, 16));
        let line_height = f32::from_bits(read_u32_le(data, 20));
        let ascent = f32::from_bits(read_u32_le(data, 24));
        let entry_count = read_u32_le(data, 28) as usize;

        if width == 0 || height == 0 || !px_size.is_finite() || px_size <= 0.0 {
            return None;
        }
        if !line_height.is_finite() || line_height <= 0.0 || !ascent.is_finite() {
            return None;
        }

        let entries_bytes = entry_count.checked_mul(ENTRY_SIZE)?;
        let pixels_offset = HEADER_SIZE.checked_add(entries_bytes)?;
        let pixel_bytes = (width as usize).checked_mul(height as usize)?;
        let total = pixels_offset.checked_add(pixel_bytes)?;
        if data.len() < total {
            return None;
        }

        Some(Self {
            width,
            height,
            px_size,
            line_height,
            ascent,
            entry_count,
            pixels_offset,
            data,
        })
    }

    fn entry_at(&self, index: usize) -> GlyphEntry {
        let off = HEADER_SIZE + index * ENTRY_SIZE;
        GlyphEntry {
            codepoint: read_u32_le(self.data, off),
            x: read_u16_le(self.data, off + 4),
            y: read_u16_le(self.data, off + 6),
            w: read_u16_le(self.data, off + 8),
            h: read_u16_le(self.data, off + 10),
            xmin: read_i16_le(self.data, off + 12),
            ymin: read_i16_le(self.data, off + 14),
            advance: read_u16_le(self.data, off + 16),
        }
    }

    pub fn glyph(&self, ch: char) -> Option<GlyphEntry> {
        let target = ch as u32;
        let mut lo = 0usize;
        let mut hi = self.entry_count;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let off = HEADER_SIZE + mid * ENTRY_SIZE;
            let cp = read_u32_le(self.data, off);
            match cp.cmp(&target) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => {
                    let entry = self.entry_at(mid);
                    let right = u32::from(entry.x).checked_add(u32::from(entry.w))?;
                    let bottom = u32::from(entry.y).checked_add(u32::from(entry.h))?;
                    if right <= self.width && bottom <= self.height {
                        return Some(entry);
                    }
                    return None;
                }
            }
        }
        None
    }

    pub fn alpha_at(&self, x: u32, y: u32) -> u8 {
        if x >= self.width || y >= self.height {
            return 0;
        }
        let idx = self.pixels_offset + (y * self.width + x) as usize;
        self.data[idx]
    }

    pub fn sample_alpha(&self, entry: &GlyphEntry, u: f32, v: f32) -> u8 {
        if entry.w == 0 || entry.h == 0 {
            return 0;
        }
        let x0 = u.floor() as i32;
        let y0 = v.floor() as i32;
        let fx = u - x0 as f32;
        let fy = v - y0 as f32;
        let max_x = entry.w as i32 - 1;
        let max_y = entry.h as i32 - 1;

        let fetch = |lx: i32, ly: i32| -> f32 {
            if lx < 0 || ly < 0 || lx > max_x || ly > max_y {
                0.0
            } else {
                self.alpha_at(
                    u32::from(entry.x) + lx as u32,
                    u32::from(entry.y) + ly as u32,
                ) as f32
            }
        };

        let a00 = fetch(x0, y0);
        let a10 = fetch(x0 + 1, y0);
        let a01 = fetch(x0, y0 + 1);
        let a11 = fetch(x0 + 1, y0 + 1);

        let top = a00 + (a10 - a00) * fx;
        let bot = a01 + (a11 - a01) * fx;
        (top + (bot - top) * fy).round().clamp(0.0, 255.0) as u8
    }

    pub fn char_advance(&self, ch: char, scale: f32) -> f32 {
        if let Some(g) = self.glyph(ch) {
            f32::from(g.advance) * scale
        } else if ch == ' ' {
            self.px_size * 0.28 * scale
        } else {
            self.px_size * 0.45 * scale
        }
    }

    pub fn measure_line(&self, text: &str, scale: f32) -> f32 {
        let mut w = 0.0_f32;
        for ch in text.chars() {
            w += self.char_advance(ch, scale);
        }
        w
    }

    /// Wraps UTF-8 text into lines fitting within `max_width` pixels.
    /// Splits on spaces when possible, and falls back to character-level breaks for long tokens.
    pub fn wrap_text(&self, text: &str, scale: f32, max_width: f32) -> Vec<TextLine> {
        let max_w = max_width.max(1.0);
        let mut lines = Vec::new();

        let mut paragraph_start = 0usize;
        for raw_para in text.split('\n') {
            let para_end = paragraph_start + raw_para.len();
            if raw_para.is_empty() {
                lines.push(TextLine {
                    start: paragraph_start,
                    end: paragraph_start,
                    width: 0.0,
                });
                paragraph_start = para_end + 1;
                continue;
            }

            let mut line_start = paragraph_start;
            let mut line_end = paragraph_start;
            let mut line_w = 0.0_f32;
            let mut cur = paragraph_start;

            while cur < para_end {
                let slice = &text[cur..para_end];
                let token_len = if let Some(sp_off) = slice.find(' ') {
                    sp_off + 1
                } else {
                    slice.len()
                };
                let token_start = cur;
                let token_end = cur + token_len;
                let token = &text[token_start..token_end];
                let trimmed = token.trim_end_matches(' ');
                let token_trimmed_end = token_start + trimmed.len();
                let token_w = self.measure_line(token, scale);
                let trimmed_w = self.measure_line(trimmed, scale);

                if line_end > line_start && line_w + trimmed_w > max_w {
                    let display_slice = text[line_start..line_end].trim_end_matches(' ');
                    let display_end = line_start + display_slice.len();
                    let display_w = self.measure_line(display_slice, scale);
                    lines.push(TextLine {
                        start: line_start,
                        end: display_end,
                        width: display_w,
                    });
                    line_start = token_start;
                    line_end = token_start;
                    line_w = 0.0;
                }

                if trimmed_w > max_w {
                    // Break oversized word/phrase at character boundaries.
                    let mut cpos = token_start;
                    for ch in text[token_start..token_trimmed_end].chars() {
                        let cw = self.char_advance(ch, scale);
                        if line_end > line_start && line_w + cw > max_w {
                            lines.push(TextLine {
                                start: line_start,
                                end: line_end,
                                width: line_w,
                            });
                            line_start = cpos;
                            line_w = 0.0;
                        }
                        cpos += ch.len_utf8();
                        line_end = cpos;
                        line_w += cw;
                    }
                    // Include trailing space on this line only if it fits; otherwise start fresh.
                    if token_end > token_trimmed_end {
                        let sw = self.char_advance(' ', scale);
                        if line_w + sw <= max_w {
                            line_end = token_end;
                            line_w += sw;
                        } else {
                            lines.push(TextLine {
                                start: line_start,
                                end: line_end,
                                width: line_w,
                            });
                            line_start = token_end;
                            line_end = token_end;
                            line_w = 0.0;
                        }
                    }
                } else {
                    if line_end == line_start && token.starts_with(' ') {
                        // Skip leading spaces on wrapped lines.
                        let stripped = token.trim_start_matches(' ');
                        let lead = token.len() - stripped.len();
                        line_start = token_start + lead;
                        line_end = token_end;
                        line_w = self.measure_line(&text[line_start..line_end], scale);
                    } else {
                        line_end = token_end;
                        line_w += token_w;
                    }
                }
                cur = token_end;
            }

            if line_end > line_start {
                let display_slice = text[line_start..line_end].trim_end_matches(' ');
                let display_end = line_start + display_slice.len();
                let display_w = self.measure_line(display_slice, scale);
                lines.push(TextLine {
                    start: line_start,
                    end: display_end,
                    width: display_w,
                });
            }

            paragraph_start = para_end + 1;
        }

        if lines.is_empty() {
            lines.push(TextLine {
                start: 0,
                end: 0,
                width: 0.0,
            });
        }
        lines
    }

    /// Chooses the largest font scale between `min_px` and `preferred_px` that fits `text`
    /// cleanly inside `(max_width, max_height)` with wrapping.
    pub fn fit_text(
        &self,
        text: &str,
        preferred_px: f32,
        min_px: f32,
        max_width: f32,
        max_height: f32,
        line_spacing: f32,
    ) -> (f32, Vec<TextLine>) {
        let mut px = preferred_px.max(min_px);
        let floor = min_px.max(8.0);
        loop {
            let scale = px / self.px_size;
            let lines = self.wrap_text(text, scale, max_width);
            let total_h = if lines.is_empty() {
                0.0
            } else {
                lines.len() as f32 * self.line_height * scale
                    + (lines.len().saturating_sub(1)) as f32 * line_spacing * scale
            };
            let max_line_w = lines.iter().map(|l| l.width).fold(0.0_f32, f32::max);
            if (total_h <= max_height && max_line_w <= max_width + 0.5) || px <= floor {
                return (scale, lines);
            }
            px = (px * 0.90).max(floor);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{LEVEL_META, PHRASES};

    const GLYPH_ATLAS_BIN: &[u8] = include_bytes!("glyph_atlas.bin");

    #[test]
    fn bundled_glyph_atlas_parses_and_covers_all_vocabulary_chars() {
        let atlas = GlyphAtlas::parse(GLYPH_ATLAS_BIN).expect("glyph_atlas.bin must parse cleanly");
        assert!(
            GLYPH_ATLAS_BIN.len() < 1_500_000,
            "glyph atlas should stay compact, got {} bytes",
            GLYPH_ATLAS_BIN.len()
        );

        let check_str = |s: &str| {
            for ch in s.chars() {
                if ch == ' ' || ch == '\n' {
                    continue;
                }
                assert!(
                    atlas.glyph(ch).is_some(),
                    "missing glyph for {ch:?} (U+{:04X}) in string {s:?}",
                    ch as u32
                );
            }
        };

        for ch in '!'..='~' {
            assert!(
                atlas.glyph(ch).is_some(),
                "missing ASCII glyph {ch:?} (U+{:04X})",
                ch as u32
            );
        }
        for meta in &LEVEL_META {
            check_str(meta.title);
            check_str(meta.subtitle);
        }
        for p in PHRASES {
            check_str(p.korean);
            check_str(p.english);
            check_str(p.pronunciation);
            check_str(p.formality);
            check_str(p.category);
            check_str(p.usage);
        }
    }

    #[test]
    fn invalid_atlas_data_is_rejected() {
        assert!(GlyphAtlas::parse(b"").is_none());
        assert!(GlyphAtlas::parse(b"NOPE").is_none());
        assert!(GlyphAtlas::parse(&[0u8; 64]).is_none());
    }

    #[test]
    fn wrapping_splits_long_korean_and_english_text() {
        let atlas = GlyphAtlas::parse(GLYPH_ATLAS_BIN).unwrap();
        let text = "아이스 아메리카노 한 잔 주세요";
        let (scale, lines) = atlas.fit_text(text, 44.0, 22.0, 320.0, 200.0, 8.0);
        assert!(lines.len() >= 2, "expected wrapping on narrow box");
        for line in lines {
            assert!(
                line.width <= 321.0,
                "line exceeded box width: {}",
                line.width
            );
            assert!(text.is_char_boundary(line.start));
            assert!(text.is_char_boundary(line.end));
        }
        assert!(scale > 0.0);
    }
}
