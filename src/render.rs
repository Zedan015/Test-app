use crate::atlas::{GlyphAtlas, GlyphEntry};
use crate::data::{level_meta, LEVEL_COUNT, PHRASES};
use crate::game::{Game, HitTarget, QuizMode, Screen, Theme, MAX_LIVES, STUDY_PAGE_SIZE};
use crate::layout::{play_layout, popup_layout, study_layout, summary_layout, title_layout, Rect};

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg_top: u32,
    pub bg_bottom: u32,
    pub hud_bg: u32,
    pub hud_border: u32,
    pub card_bg: u32,
    pub card_alt: u32,
    pub border: u32,
    pub accent: u32,
    pub accent_dark: u32,
    pub accent_soft: u32,
    pub accent_text: u32,
    pub ok: u32,
    pub ok_soft: u32,
    pub ok_text: u32,
    pub bad: u32,
    pub bad_soft: u32,
    pub bad_text: u32,
    pub warn: u32,
    pub warn_soft: u32,
    pub warn_text: u32,
    pub life_on: u32,
    pub life_off: u32,
    pub text_primary: u32,
    pub text_secondary: u32,
    pub text_on_accent: u32,
    pub scrim: u32,
    pub shadow_rgb: u32,
    pub shadow_alpha: u8,
}

#[derive(Clone, Copy)]
pub struct CardStyle {
    pub radius: f32,
    pub fill: u32,
    pub border: u32,
    pub border_w: f32,
    pub pressed: bool,
}

#[derive(Clone, Copy)]
pub struct TextStyle {
    pub pref_px: f32,
    pub min_px: f32,
    pub color: u32,
    pub align: Align,
}

pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> u32 {
    ((a as u32) << 24) | ((b as u32) << 16) | ((g as u32) << 8) | (r as u32)
}

pub fn palette_for(theme: Theme) -> Palette {
    match theme {
        Theme::Dark => Palette {
            bg_top: rgba(15, 23, 42, 255),
            bg_bottom: rgba(30, 27, 75, 255),
            hud_bg: rgba(15, 23, 42, 245),
            hud_border: rgba(51, 65, 85, 255),
            card_bg: rgba(30, 41, 59, 255),
            card_alt: rgba(39, 52, 74, 255),
            border: rgba(71, 85, 105, 255),
            accent: rgba(99, 102, 241, 255),
            accent_dark: rgba(79, 70, 229, 255),
            accent_soft: rgba(49, 46, 129, 255),
            accent_text: rgba(199, 210, 254, 255),
            ok: rgba(16, 185, 129, 255),
            ok_soft: rgba(6, 78, 59, 255),
            ok_text: rgba(110, 231, 183, 255),
            bad: rgba(239, 68, 68, 255),
            bad_soft: rgba(127, 29, 29, 255),
            bad_text: rgba(252, 165, 165, 255),
            warn: rgba(245, 158, 11, 255),
            warn_soft: rgba(120, 53, 15, 255),
            warn_text: rgba(253, 224, 71, 255),
            life_on: rgba(244, 63, 94, 255),
            life_off: rgba(71, 85, 105, 255),
            text_primary: rgba(248, 250, 252, 255),
            text_secondary: rgba(203, 213, 225, 255),
            text_on_accent: rgba(255, 255, 255, 255),
            scrim: rgba(2, 6, 23, 190),
            shadow_rgb: rgba(2, 6, 23, 255),
            shadow_alpha: 95,
        },
        Theme::Light => Palette {
            bg_top: rgba(241, 245, 249, 255),
            bg_bottom: rgba(224, 231, 255, 255),
            hud_bg: rgba(255, 255, 255, 250),
            hud_border: rgba(203, 213, 225, 255),
            card_bg: rgba(255, 255, 255, 255),
            card_alt: rgba(235, 240, 247, 255),
            border: rgba(186, 199, 217, 255),
            accent: rgba(79, 70, 229, 255),
            accent_dark: rgba(67, 56, 202, 255),
            accent_soft: rgba(224, 231, 255, 255),
            accent_text: rgba(55, 48, 163, 255),
            ok: rgba(5, 150, 105, 255),
            ok_soft: rgba(209, 250, 229, 255),
            ok_text: rgba(6, 95, 70, 255),
            bad: rgba(220, 38, 38, 255),
            bad_soft: rgba(254, 226, 226, 255),
            bad_text: rgba(153, 27, 27, 255),
            warn: rgba(217, 119, 6, 255),
            warn_soft: rgba(254, 243, 199, 255),
            warn_text: rgba(146, 64, 14, 255),
            life_on: rgba(225, 29, 72, 255),
            life_off: rgba(203, 213, 225, 255),
            text_primary: rgba(15, 23, 42, 255),
            text_secondary: rgba(51, 65, 85, 255),
            text_on_accent: rgba(255, 255, 255, 255),
            scrim: rgba(15, 23, 42, 135),
            shadow_rgb: rgba(15, 23, 42, 255),
            shadow_alpha: 34,
        },
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
}

#[inline(always)]
fn div255(x: u32) -> u32 {
    (x + 1 + (x >> 8)) >> 8
}

#[inline(always)]
fn blend_packed(dst: u32, r: u32, g: u32, b: u32, a: u32) -> u32 {
    if a == 0 {
        return dst;
    }
    if a >= 255 {
        return (0xFF << 24) | (b << 16) | (g << 8) | r;
    }
    let inv = 255 - a;
    let dr = dst & 0xFF;
    let dg = (dst >> 8) & 0xFF;
    let db = (dst >> 16) & 0xFF;
    let nr = div255(r * a + dr * inv);
    let ng = div255(g * a + dg * inv);
    let nb = div255(b * a + db * inv);
    (0xFF << 24) | (nb << 16) | (ng << 8) | nr
}

#[inline(always)]
fn with_alpha(color: u32, alpha: u8) -> u32 {
    (color & 0x00FF_FFFF) | ((alpha as u32) << 24)
}

#[inline(always)]
fn darken(color: u32, amount: f32) -> u32 {
    let f = (1.0 - amount).clamp(0.0, 1.0);
    let r = ((color & 0xFF) as f32 * f).round() as u32;
    let g = (((color >> 8) & 0xFF) as f32 * f).round() as u32;
    let b = (((color >> 16) & 0xFF) as f32 * f).round() as u32;
    let a = (color >> 24) & 0xFF;
    (a << 24) | (b << 16) | (g << 8) | r
}

fn round_rect_sdf(px: f32, py: f32, rect: Rect, radius: f32) -> f32 {
    let half_w = rect.w as f32 * 0.5;
    let half_h = rect.h as f32 * 0.5;
    let r = radius.min(half_w).min(half_h).max(0.0);
    let cx = rect.x as f32 + half_w;
    let cy = rect.y as f32 + half_h;
    let qx = (px - cx).abs() - (half_w - r);
    let qy = (py - cy).abs() - (half_h - r);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

fn dist_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let abx = bx - ax;
    let aby = by - ay;
    let len2 = abx * abx + aby * aby;
    if len2 <= 1e-6 {
        return (px - ax).hypot(py - ay);
    }
    let t = (((px - ax) * abx + (py - ay) * aby) / len2).clamp(0.0, 1.0);
    (px - (ax + t * abx)).hypot(py - (ay + t * aby))
}

/// Samples a downscaled glyph with 2x2 area taps and slight coverage thickening so
/// thin Regular-weight strokes remain crisp and solid at small phone UI sizes.
fn sample_glyph_coverage(
    atlas: &GlyphAtlas<'_>,
    entry: &GlyphEntry,
    u: f32,
    v: f32,
    inv_s: f32,
) -> u32 {
    let raw = if inv_s > 1.35 {
        let off = (inv_s * 0.25).min(0.85);
        let a0 = u32::from(atlas.sample_alpha(entry, u - off, v - off));
        let a1 = u32::from(atlas.sample_alpha(entry, u + off, v - off));
        let a2 = u32::from(atlas.sample_alpha(entry, u - off, v + off));
        let a3 = u32::from(atlas.sample_alpha(entry, u + off, v + off));
        let avg = (a0 + a1 + a2 + a3) / 4;
        let peak = a0.max(a1).max(a2).max(a3);
        (avg * 3 + peak * 2) / 5
    } else {
        u32::from(atlas.sample_alpha(entry, u, v))
    };

    if raw == 0 {
        return 0;
    }
    if inv_s > 1.25 {
        // Gentle gamma lift restores optical weight when downsampling thin stems.
        let n = (raw as f32 / 255.0).clamp(0.0, 1.0);
        let boosted = (1.0 - (1.0 - n) * (1.0 - n)).min(1.0);
        (boosted * 255.0).round() as u32
    } else {
        raw
    }
}

pub struct Surface<'a> {
    pub pixels: &'a mut [u32],
    pub width: i32,
    pub height: i32,
    pub stride: i32,
}

impl Surface<'_> {
    #[inline(always)]
    fn blend_pixel(&mut self, x: i32, y: i32, r: u32, g: u32, b: u32, a: u32) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height || a == 0 {
            return;
        }
        let idx = (y * self.stride + x) as usize;
        self.pixels[idx] = blend_packed(self.pixels[idx], r, g, b, a);
    }

    pub fn fill_rect(&mut self, rect: Rect, color: u32) {
        let a = (color >> 24) & 0xFF;
        if a == 0 {
            return;
        }
        let x0 = rect.x.max(0);
        let y0 = rect.y.max(0);
        let x1 = rect.right().min(self.width);
        let y1 = rect.bottom().min(self.height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        if a == 255 {
            for y in y0..y1 {
                let row = (y * self.stride) as usize;
                self.pixels[row + x0 as usize..row + x1 as usize].fill(color);
            }
        } else {
            let r = color & 0xFF;
            let g = (color >> 8) & 0xFF;
            let b = (color >> 16) & 0xFF;
            for y in y0..y1 {
                let row = (y * self.stride) as usize;
                for x in x0..x1 {
                    let idx = row + x as usize;
                    self.pixels[idx] = blend_packed(self.pixels[idx], r, g, b, a);
                }
            }
        }
    }

    pub fn fill_gradient_v(&mut self, top: u32, bottom: u32) {
        let tr = (top & 0xFF) as i32;
        let tg = ((top >> 8) & 0xFF) as i32;
        let tb = ((top >> 16) & 0xFF) as i32;
        let dr = (bottom & 0xFF) as i32 - tr;
        let dg = ((bottom >> 8) & 0xFF) as i32 - tg;
        let db = ((bottom >> 16) & 0xFF) as i32 - tb;
        let denom = (self.height - 1).max(1);

        for y in 0..self.height {
            let r = (tr + dr * y / denom) as u32;
            let g = (tg + dg * y / denom) as u32;
            let b = (tb + db * y / denom) as u32;
            let color = (0xFF << 24) | (b << 16) | (g << 8) | r;
            let row = (y * self.stride) as usize;
            self.pixels[row..row + self.width as usize].fill(color);
        }
    }

    pub fn fill_round_rect(&mut self, rect: Rect, radius: f32, color: u32) {
        let base_a = (color >> 24) & 0xFF;
        if base_a == 0 || rect.w <= 0 || rect.h <= 0 {
            return;
        }
        let rad = radius
            .min(rect.w as f32 * 0.5)
            .min(rect.h as f32 * 0.5)
            .max(0.0);
        let r = color & 0xFF;
        let g = (color >> 8) & 0xFF;
        let b = (color >> 16) & 0xFF;

        let x0 = rect.x.max(0);
        let y0 = rect.y.max(0);
        let x1 = rect.right().min(self.width);
        let y1 = rect.bottom().min(self.height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }

        let inner_y0 = (rect.y + rad.ceil() as i32).max(y0);
        let inner_y1 = (rect.bottom() - rad.ceil() as i32).min(y1);
        let inner_x0 = (rect.x + rad.ceil() as i32).max(x0);
        let inner_x1 = (rect.right() - rad.ceil() as i32).min(x1);

        if inner_y0 < inner_y1 {
            self.fill_rect(Rect::new(x0, inner_y0, x1 - x0, inner_y1 - inner_y0), color);
        }

        for y in y0..y1 {
            if y >= inner_y0 && y < inner_y1 {
                continue;
            }
            let py = y as f32 + 0.5;
            let row = (y * self.stride) as usize;
            let left_end = inner_x0.min(x1);
            for x in x0..left_end {
                let d = round_rect_sdf(x as f32 + 0.5, py, rect, rad);
                let cov = (0.5 - d).clamp(0.0, 1.0);
                let a = (cov * base_a as f32).round() as u32;
                if a > 0 {
                    let idx = row + x as usize;
                    self.pixels[idx] = blend_packed(self.pixels[idx], r, g, b, a);
                }
            }
            if inner_x0 < inner_x1 {
                if base_a == 255 {
                    self.pixels[row + inner_x0 as usize..row + inner_x1 as usize].fill(color);
                } else {
                    for x in inner_x0..inner_x1 {
                        let idx = row + x as usize;
                        self.pixels[idx] = blend_packed(self.pixels[idx], r, g, b, base_a);
                    }
                }
            }
            let right_start = inner_x1.max(x0);
            for x in right_start..x1 {
                let d = round_rect_sdf(x as f32 + 0.5, py, rect, rad);
                let cov = (0.5 - d).clamp(0.0, 1.0);
                let a = (cov * base_a as f32).round() as u32;
                if a > 0 {
                    let idx = row + x as usize;
                    self.pixels[idx] = blend_packed(self.pixels[idx], r, g, b, a);
                }
            }
        }
    }

    pub fn stroke_round_rect(&mut self, rect: Rect, radius: f32, thickness: f32, color: u32) {
        let base_a = (color >> 24) & 0xFF;
        if base_a == 0 || rect.w <= 0 || rect.h <= 0 || thickness <= 0.0 {
            return;
        }
        let rad = radius
            .min(rect.w as f32 * 0.5)
            .min(rect.h as f32 * 0.5)
            .max(0.0);
        let r = color & 0xFF;
        let g = (color >> 8) & 0xFF;
        let b = (color >> 16) & 0xFF;
        let half_t = thickness * 0.5;
        let pad = (thickness + 2.0).ceil() as i32;

        let x0 = (rect.x - 1).max(0);
        let y0 = (rect.y - 1).max(0);
        let x1 = (rect.right() + 1).min(self.width);
        let y1 = (rect.bottom() + 1).min(self.height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }

        let inner_y0 = rect.y + rad.max(thickness).ceil() as i32 + pad;
        let inner_y1 = rect.bottom() - rad.max(thickness).ceil() as i32 - pad;
        let t_i = thickness.ceil() as i32 + 1;

        for y in y0..y1 {
            let py = y as f32 + 0.5;
            let row = (y * self.stride) as usize;
            if y >= inner_y0 && y < inner_y1 {
                for x in x0..(rect.x + t_i).min(x1) {
                    let d = round_rect_sdf(x as f32 + 0.5, py, rect, rad);
                    let cov = (half_t + 0.5 - (d + half_t).abs()).clamp(0.0, 1.0);
                    let a = (cov * base_a as f32).round() as u32;
                    if a > 0 {
                        let idx = row + x as usize;
                        self.pixels[idx] = blend_packed(self.pixels[idx], r, g, b, a);
                    }
                }
                for x in (rect.right() - t_i).max(x0)..x1 {
                    let d = round_rect_sdf(x as f32 + 0.5, py, rect, rad);
                    let cov = (half_t + 0.5 - (d + half_t).abs()).clamp(0.0, 1.0);
                    let a = (cov * base_a as f32).round() as u32;
                    if a > 0 {
                        let idx = row + x as usize;
                        self.pixels[idx] = blend_packed(self.pixels[idx], r, g, b, a);
                    }
                }
            } else {
                for x in x0..x1 {
                    let d = round_rect_sdf(x as f32 + 0.5, py, rect, rad);
                    let cov = (half_t + 0.5 - (d + half_t).abs()).clamp(0.0, 1.0);
                    let a = (cov * base_a as f32).round() as u32;
                    if a > 0 {
                        let idx = row + x as usize;
                        self.pixels[idx] = blend_packed(self.pixels[idx], r, g, b, a);
                    }
                }
            }
        }
    }

    pub fn shadow_round_rect(&mut self, rect: Rect, radius: f32, shadow_rgb: u32, alpha: u8) {
        for (spread, mul) in [(5, 0.35), (3, 0.55), (1, 0.75)] {
            let sr = Rect::new(
                rect.x - spread / 2,
                rect.y + spread + 2,
                rect.w + spread,
                rect.h + spread / 2,
            );
            let a = (alpha as f32 * mul).round() as u8;
            self.fill_round_rect(sr, radius + spread as f32 * 0.5, with_alpha(shadow_rgb, a));
        }
    }

    pub fn draw_card(&mut self, rect: Rect, style: CardStyle, palette: &Palette) {
        let r = if style.pressed {
            Rect::new(rect.x, rect.y + 3, rect.w, rect.h)
        } else {
            self.shadow_round_rect(rect, style.radius, palette.shadow_rgb, palette.shadow_alpha);
            rect
        };
        let bg = if style.pressed {
            darken(style.fill, 0.08)
        } else {
            style.fill
        };
        self.fill_round_rect(r, style.radius, bg);
        if style.border_w > 0.0 {
            self.stroke_round_rect(r, style.radius, style.border_w, style.border);
        }
    }

    pub fn draw_segment(&mut self, ax: f32, ay: f32, bx: f32, by: f32, radius: f32, color: u32) {
        let base_a = (color >> 24) & 0xFF;
        if base_a == 0 {
            return;
        }
        let r = color & 0xFF;
        let g = (color >> 8) & 0xFF;
        let b = (color >> 16) & 0xFF;
        let pad = radius.ceil() as i32 + 2;
        let x0 = (ax.min(bx) as i32 - pad).max(0);
        let y0 = (ay.min(by) as i32 - pad).max(0);
        let x1 = (ax.max(bx) as i32 + pad).min(self.width);
        let y1 = (ay.max(by) as i32 + pad).min(self.height);
        for y in y0..y1 {
            let py = y as f32 + 0.5;
            for x in x0..x1 {
                let d = dist_to_segment(x as f32 + 0.5, py, ax, ay, bx, by) - radius;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                let a = (cov * base_a as f32).round() as u32;
                if a > 0 {
                    self.blend_pixel(x, y, r, g, b, a);
                }
            }
        }
    }

    pub fn draw_circle(&mut self, cx: f32, cy: f32, radius: f32, color: u32) {
        let base_a = (color >> 24) & 0xFF;
        let r = color & 0xFF;
        let g = (color >> 8) & 0xFF;
        let b = (color >> 16) & 0xFF;
        let pad = radius.ceil() as i32 + 2;
        let x0 = (cx as i32 - pad).max(0);
        let y0 = (cy as i32 - pad).max(0);
        let x1 = (cx as i32 + pad).min(self.width);
        let y1 = (cy as i32 + pad).min(self.height);
        for y in y0..y1 {
            let dy = y as f32 + 0.5 - cy;
            for x in x0..x1 {
                let dx = x as f32 + 0.5 - cx;
                let d = dx.hypot(dy) - radius;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                let a = (cov * base_a as f32).round() as u32;
                if a > 0 {
                    self.blend_pixel(x, y, r, g, b, a);
                }
            }
        }
    }

    pub fn draw_heart(&mut self, cx: f32, cy: f32, size: f32, color: u32, filled: bool) {
        let base_a = (color >> 24) & 0xFF;
        let r = color & 0xFF;
        let g = (color >> 8) & 0xFF;
        let b = (color >> 16) & 0xFF;
        let half = size.ceil() as i32 + 3;
        let x0 = (cx as i32 - half).max(0);
        let y0 = (cy as i32 - half).max(0);
        let x1 = (cx as i32 + half).min(self.width);
        let y1 = (cy as i32 + half).min(self.height);
        let inv_s = 1.0 / (size * 0.85).max(1.0);

        for y in y0..y1 {
            let ny = (cy - (y as f32 + 0.5)) * inv_s + 0.55;
            for x in x0..x1 {
                let nx = ((x as f32 + 0.5) - cx).abs() * inv_s;
                let d = if ny + nx > 1.0 {
                    let dx = nx - 0.25;
                    let dy = ny - 0.75;
                    (dx * dx + dy * dy).sqrt() - (2.0_f32).sqrt() / 4.0
                } else {
                    let d1 = (nx * nx + (ny - 1.0) * (ny - 1.0)).sqrt();
                    let t = 0.5 * (nx + ny).max(0.0);
                    let dx = nx - t;
                    let dy = ny - t;
                    let d2 = (dx * dx + dy * dy).sqrt();
                    d1.min(d2) * (nx - ny).signum()
                };
                let px_d = d / inv_s;
                let cov = if filled {
                    (0.5 - px_d).clamp(0.0, 1.0)
                } else {
                    let stroke = (size * 0.13).max(2.0);
                    (stroke * 0.5 + 0.5 - (px_d + stroke * 0.5).abs()).clamp(0.0, 1.0)
                };
                let a = (cov * base_a as f32).round() as u32;
                if a > 0 {
                    self.blend_pixel(x, y, r, g, b, a);
                }
            }
        }
    }

    pub fn draw_check(&mut self, cx: f32, cy: f32, size: f32, color: u32) {
        let t = (size * 0.16).max(2.0);
        self.draw_segment(
            cx - size * 0.42,
            cy + size * 0.02,
            cx - size * 0.10,
            cy + size * 0.34,
            t,
            color,
        );
        self.draw_segment(
            cx - size * 0.10,
            cy + size * 0.34,
            cx + size * 0.46,
            cy - size * 0.30,
            t,
            color,
        );
    }

    pub fn draw_cross(&mut self, cx: f32, cy: f32, size: f32, color: u32) {
        let t = (size * 0.15).max(2.0);
        let d = size * 0.34;
        self.draw_segment(cx - d, cy - d, cx + d, cy + d, t, color);
        self.draw_segment(cx + d, cy - d, cx - d, cy + d, t, color);
    }

    pub fn draw_back_arrow(&mut self, cx: f32, cy: f32, size: f32, color: u32) {
        let t = (size * 0.14).max(1.8);
        self.draw_segment(cx - size * 0.28, cy, cx + size * 0.34, cy, t, color);
        self.draw_segment(
            cx - size * 0.30,
            cy,
            cx + size * 0.04,
            cy - size * 0.32,
            t,
            color,
        );
        self.draw_segment(
            cx - size * 0.30,
            cy,
            cx + size * 0.04,
            cy + size * 0.32,
            t,
            color,
        );
    }

    pub fn draw_sun(&mut self, cx: f32, cy: f32, size: f32, color: u32) {
        self.draw_circle(cx, cy, size * 0.30, color);
        let r_in = size * 0.46;
        let r_out = size * 0.66;
        let t = (size * 0.08).max(1.5);
        for i in 0..8 {
            let ang = i as f32 * std::f32::consts::FRAC_PI_4;
            let dx = ang.cos();
            let dy = ang.sin();
            self.draw_segment(
                cx + dx * r_in,
                cy + dy * r_in,
                cx + dx * r_out,
                cy + dy * r_out,
                t,
                color,
            );
        }
    }

    pub fn draw_moon(&mut self, cx: f32, cy: f32, size: f32, color: u32) {
        let base_a = (color >> 24) & 0xFF;
        let r = color & 0xFF;
        let g = (color >> 8) & 0xFF;
        let b = (color >> 16) & 0xFF;
        let rad = size * 0.52;
        let cut_x = cx + size * 0.22;
        let cut_y = cy - size * 0.16;
        let cut_r = size * 0.44;
        let pad = rad.ceil() as i32 + 2;
        for y in (cy as i32 - pad).max(0)..(cy as i32 + pad).min(self.height) {
            let py = y as f32 + 0.5;
            for x in (cx as i32 - pad).max(0)..(cx as i32 + pad).min(self.width) {
                let px = x as f32 + 0.5;
                let outer = (px - cx).hypot(py - cy) - rad;
                let inner = cut_r - (px - cut_x).hypot(py - cut_y);
                let d = outer.max(inner);
                let cov = (0.5 - d).clamp(0.0, 1.0);
                let a = (cov * base_a as f32).round() as u32;
                if a > 0 {
                    self.blend_pixel(x, y, r, g, b, a);
                }
            }
        }
    }

    pub fn draw_lock(&mut self, cx: f32, cy: f32, size: f32, color: u32) {
        let body = Rect::new(
            (cx - size * 0.42).round() as i32,
            (cy - size * 0.04).round() as i32,
            (size * 0.84).round().max(6.0) as i32,
            (size * 0.62).round().max(5.0) as i32,
        );
        self.fill_round_rect(body, size * 0.14, color);
        let t = (size * 0.10).max(1.5);
        let sx = size * 0.24;
        self.draw_segment(
            cx - sx,
            cy - size * 0.02,
            cx - sx,
            cy - size * 0.30,
            t,
            color,
        );
        self.draw_segment(
            cx + sx,
            cy - size * 0.02,
            cx + sx,
            cy - size * 0.30,
            t,
            color,
        );
        self.draw_segment(cx - sx, cy - size * 0.30, cx, cy - size * 0.44, t, color);
        self.draw_segment(cx + sx, cy - size * 0.30, cx, cy - size * 0.44, t, color);
    }

    pub fn draw_text_line(
        &mut self,
        atlas: &GlyphAtlas<'_>,
        text: &str,
        start_x: f32,
        baseline_y: f32,
        scale: f32,
        color: u32,
    ) {
        let base_a = (color >> 24) & 0xFF;
        if base_a == 0 || scale <= 0.0 {
            return;
        }
        let r = color & 0xFF;
        let g = (color >> 8) & 0xFF;
        let b = (color >> 16) & 0xFF;
        let mut pen_x = start_x;
        let nearly_one = (scale - 1.0).abs() < 0.02;

        for ch in text.chars() {
            if let Some(entry) = atlas.glyph(ch) {
                if entry.w > 0 && entry.h > 0 {
                    let gx0 = pen_x + f32::from(entry.xmin) * scale;
                    let gy0 = baseline_y - (f32::from(entry.ymin) + f32::from(entry.h)) * scale;

                    if nearly_one {
                        let ix0 = gx0.round() as i32;
                        let iy0 = gy0.round() as i32;
                        for row in 0..u32::from(entry.h) {
                            let py = iy0 + row as i32;
                            if py < 0 || py >= self.height {
                                continue;
                            }
                            for col in 0..u32::from(entry.w) {
                                let px = ix0 + col as i32;
                                if px < 0 || px >= self.width {
                                    continue;
                                }
                                let ga =
                                    u32::from(atlas.alpha_at(
                                        u32::from(entry.x) + col,
                                        u32::from(entry.y) + row,
                                    ));
                                if ga != 0 {
                                    let a = div255(ga * base_a);
                                    self.blend_pixel(px, py, r, g, b, a);
                                }
                            }
                        }
                    } else {
                        let dst_w = (f32::from(entry.w) * scale).ceil() as i32;
                        let dst_h = (f32::from(entry.h) * scale).ceil() as i32;
                        let ix0 = gx0.floor() as i32;
                        let iy0 = gy0.floor() as i32;
                        let inv_s = 1.0 / scale;

                        let sy_start = (0 - iy0).max(0);
                        let sy_end = (self.height - iy0).min(dst_h + 1);
                        let sx_start = (0 - ix0).max(0);
                        let sx_end = (self.width - ix0).min(dst_w + 1);

                        for dy in sy_start..sy_end {
                            let py = iy0 + dy;
                            let v = (py as f32 + 0.5 - gy0) * inv_s - 0.5;
                            if v < -1.0 || v > f32::from(entry.h) {
                                continue;
                            }
                            for dx in sx_start..sx_end {
                                let px = ix0 + dx;
                                let u = (px as f32 + 0.5 - gx0) * inv_s - 0.5;
                                if u < -1.0 || u > f32::from(entry.w) {
                                    continue;
                                }
                                let ga = sample_glyph_coverage(atlas, &entry, u, v, inv_s);
                                if ga != 0 {
                                    let a = div255(ga * base_a);
                                    self.blend_pixel(px, py, r, g, b, a);
                                }
                            }
                        }
                    }
                }
                pen_x += f32::from(entry.advance) * scale;
            } else {
                pen_x += atlas.char_advance(ch, scale);
            }
        }
    }

    pub fn draw_text_fitted(
        &mut self,
        atlas: &GlyphAtlas<'_>,
        text: &str,
        bounds: Rect,
        style: TextStyle,
    ) {
        if bounds.w <= 4 || bounds.h <= 4 || text.is_empty() {
            return;
        }
        let spacing = 6.0;
        let (scale, lines) = atlas.fit_text(
            text,
            style.pref_px,
            style.min_px,
            bounds.w as f32,
            bounds.h as f32,
            spacing,
        );
        let line_h = atlas.line_height * scale;
        let gap = spacing * scale;
        let total_h = lines.len() as f32 * line_h + lines.len().saturating_sub(1) as f32 * gap;
        let start_y = bounds.y as f32 + (bounds.h as f32 - total_h) * 0.5;

        for (idx, line) in lines.iter().enumerate() {
            let slice = &text[line.start..line.end];
            let x = match style.align {
                Align::Left => bounds.x as f32,
                Align::Center => bounds.x as f32 + (bounds.w as f32 - line.width) * 0.5,
            };
            let baseline = start_y + idx as f32 * (line_h + gap) + atlas.ascent * scale;
            self.draw_text_line(atlas, slice, x, baseline, scale, style.color);
        }
    }
}

fn scale_for(width: i32, height: i32) -> f32 {
    (width.min(height) as f32 / 800.0).clamp(0.76, 1.38)
}

fn draw_theme_button(
    canvas: &mut Surface<'_>,
    rect: Rect,
    theme: Theme,
    palette: &Palette,
    pressed: bool,
) {
    canvas.draw_card(
        rect,
        CardStyle {
            radius: 18.0,
            fill: palette.card_bg,
            border: palette.border,
            border_w: 2.0,
            pressed,
        },
        palette,
    );
    let cy_off = if pressed { 3.0 } else { 0.0 };
    let cx = rect.x as f32 + rect.w as f32 * 0.5;
    let cy = rect.y as f32 + rect.h as f32 * 0.5 + cy_off;
    let icon_sz = rect.w.min(rect.h) as f32 * 0.42;
    match theme {
        Theme::Dark => canvas.draw_sun(cx, cy, icon_sz, palette.warn),
        Theme::Light => canvas.draw_moon(cx, cy, icon_sz, palette.accent),
    }
}

fn draw_back_button(canvas: &mut Surface<'_>, rect: Rect, palette: &Palette, pressed: bool) {
    canvas.draw_card(
        rect,
        CardStyle {
            radius: 18.0,
            fill: palette.card_bg,
            border: palette.border,
            border_w: 2.0,
            pressed,
        },
        palette,
    );
    let cy_off = if pressed { 3.0 } else { 0.0 };
    let cx = rect.x as f32 + rect.w as f32 * 0.5;
    let cy = rect.y as f32 + rect.h as f32 * 0.5 + cy_off;
    canvas.draw_back_arrow(
        cx,
        cy,
        rect.w.min(rect.h) as f32 * 0.42,
        palette.text_primary,
    );
}

fn render_title(canvas: &mut Surface<'_>, game: &Game, atlas: &GlyphAtlas<'_>, palette: &Palette) {
    let l = title_layout(canvas.width, canvas.height);
    let pressed = game.pressed;
    let s = scale_for(canvas.width, canvas.height);

    draw_theme_button(
        canvas,
        l.theme_btn,
        game.theme,
        palette,
        pressed == Some(HitTarget::ThemeToggle),
    );

    canvas.draw_card(
        l.hero_card,
        CardStyle {
            radius: 28.0,
            fill: palette.card_bg,
            border: palette.border,
            border_w: 2.0,
            pressed: false,
        },
        palette,
    );
    let accent_strip = Rect::new(
        l.hero_card.x + l.hero_card.w / 2 - 48,
        l.hero_card.y + 24,
        96,
        8,
    );
    canvas.fill_round_rect(accent_strip, 4.0, palette.accent);

    let hi = l.hero_card.inset(28, 22);
    canvas.draw_text_fitted(
        atlas,
        "한국어 두뇌 게임",
        Rect::new(hi.x, hi.y + hi.h * 12 / 100, hi.w, hi.h * 34 / 100),
        TextStyle {
            pref_px: 56.0 * s,
            min_px: 28.0,
            color: palette.accent_text,
            align: Align::Center,
        },
    );
    canvas.draw_text_fitted(
        atlas,
        "Korean Brain Game",
        Rect::new(hi.x, hi.y + hi.h * 48 / 100, hi.w, hi.h * 24 / 100),
        TextStyle {
            pref_px: 38.0 * s,
            min_px: 22.0,
            color: palette.text_primary,
            align: Align::Center,
        },
    );
    canvas.draw_text_fitted(
        atlas,
        "30 everyday phrases · offline quiz",
        Rect::new(hi.x, hi.y + hi.h * 74 / 100, hi.w, hi.h * 22 / 100),
        TextStyle {
            pref_px: 24.0 * s,
            min_px: 15.0,
            color: palette.text_secondary,
            align: Align::Center,
        },
    );

    let gap = 14;
    let stat_w = (l.stats_row.w - gap * 2) / 3;
    let stats = [
        ("BEST", game.best_score.to_string(), palette.warn_text),
        ("STREAK", game.best_streak.to_string(), palette.ok_text),
        (
            "UNLOCKED",
            format!("{}/{}", game.unlocked, LEVEL_COUNT),
            palette.accent_text,
        ),
    ];
    for (i, (label, val, col)) in stats.iter().enumerate() {
        let bx = l.stats_row.x + i as i32 * (stat_w + gap);
        let bw = if i == 2 {
            l.stats_row.right() - bx
        } else {
            stat_w
        };
        let box_r = Rect::new(bx, l.stats_row.y, bw, l.stats_row.h);
        canvas.draw_card(
            box_r,
            CardStyle {
                radius: 20.0,
                fill: palette.card_bg,
                border: palette.border,
                border_w: 1.5,
                pressed: false,
            },
            palette,
        );
        canvas.draw_text_fitted(
            atlas,
            val,
            Rect::new(box_r.x + 8, box_r.y + 8, box_r.w - 16, box_r.h * 52 / 100),
            TextStyle {
                pref_px: 34.0 * s,
                min_px: 20.0,
                color: *col,
                align: Align::Center,
            },
        );
        canvas.draw_text_fitted(
            atlas,
            label,
            Rect::new(
                box_r.x + 8,
                box_r.y + box_r.h * 56 / 100,
                box_r.w - 16,
                box_r.h * 34 / 100,
            ),
            TextStyle {
                pref_px: 20.0 * s,
                min_px: 13.0,
                color: palette.text_secondary,
                align: Align::Center,
            },
        );
    }

    for (rect, mode, target) in [
        (l.mode_en_ko, QuizMode::EnToKo, HitTarget::ModeEnToKo),
        (l.mode_ko_en, QuizMode::KoToEn, HitTarget::ModeKoToEn),
    ] {
        let active = game.mode == mode;
        let (fill, border, color) = if active {
            (palette.accent, palette.accent_dark, palette.text_on_accent)
        } else {
            (palette.card_bg, palette.border, palette.text_primary)
        };
        canvas.draw_card(
            rect,
            CardStyle {
                radius: 18.0,
                fill,
                border,
                border_w: 2.0,
                pressed: pressed == Some(target),
            },
            palette,
        );
        canvas.draw_text_fitted(
            atlas,
            mode.label(),
            rect.inset(12, 8),
            TextStyle {
                pref_px: 28.0 * s,
                min_px: 17.0,
                color,
                align: Align::Center,
            },
        );
    }

    for (i, &rect) in l.level_pills.iter().enumerate() {
        let lv = i as u8 + 1;
        let meta = level_meta(lv);
        let unlocked = lv <= game.unlocked;
        let selected = game.level == lv;
        let (fill, border, title_col, sub_col) = if !unlocked {
            (
                palette.card_alt,
                palette.border,
                palette.text_secondary,
                palette.text_secondary,
            )
        } else if selected {
            (
                palette.accent_soft,
                palette.accent,
                palette.text_primary,
                palette.text_secondary,
            )
        } else {
            (
                palette.card_bg,
                palette.border,
                palette.text_primary,
                palette.text_secondary,
            )
        };
        canvas.draw_card(
            rect,
            CardStyle {
                radius: 20.0,
                fill,
                border,
                border_w: if selected { 3.0 } else { 1.5 },
                pressed: unlocked && pressed == Some(HitTarget::SelectLevel(lv)),
            },
            palette,
        );
        let inner = rect.inset(10, 10);
        if unlocked {
            canvas.draw_text_fitted(
                atlas,
                &format!("LV {lv}"),
                Rect::new(inner.x, inner.y, inner.w, inner.h * 38 / 100),
                TextStyle {
                    pref_px: 26.0 * s,
                    min_px: 16.0,
                    color: if selected {
                        palette.accent_text
                    } else {
                        palette.ok_text
                    },
                    align: Align::Center,
                },
            );
        } else {
            canvas.draw_lock(
                rect.x as f32 + rect.w as f32 * 0.5,
                inner.y as f32 + inner.h as f32 * 0.22,
                (inner.h as f32 * 0.26).clamp(16.0, 28.0),
                palette.text_secondary,
            );
        }
        canvas.draw_text_fitted(
            atlas,
            meta.title,
            Rect::new(
                inner.x,
                inner.y + inner.h * 39 / 100,
                inner.w,
                inner.h * 34 / 100,
            ),
            TextStyle {
                pref_px: 24.0 * s,
                min_px: 15.0,
                color: title_col,
                align: Align::Center,
            },
        );
        canvas.draw_text_fitted(
            atlas,
            if unlocked { "10 phrases" } else { "Locked" },
            Rect::new(
                inner.x,
                inner.y + inner.h * 73 / 100,
                inner.w,
                inner.h * 27 / 100,
            ),
            TextStyle {
                pref_px: 18.0 * s,
                min_px: 12.0,
                color: sub_col,
                align: Align::Center,
            },
        );
    }

    canvas.draw_card(
        l.play_btn,
        CardStyle {
            radius: 22.0,
            fill: palette.accent,
            border: palette.accent_dark,
            border_w: 2.0,
            pressed: pressed == Some(HitTarget::StartPlay),
        },
        palette,
    );
    canvas.draw_text_fitted(
        atlas,
        &format!("PLAY LEVEL {}", game.level),
        l.play_btn.inset(18, 10),
        TextStyle {
            pref_px: 34.0 * s,
            min_px: 20.0,
            color: palette.text_on_accent,
            align: Align::Center,
        },
    );

    canvas.draw_card(
        l.study_btn,
        CardStyle {
            radius: 20.0,
            fill: palette.card_bg,
            border: palette.border,
            border_w: 2.0,
            pressed: pressed == Some(HitTarget::OpenStudy),
        },
        palette,
    );
    canvas.draw_text_fitted(
        atlas,
        "STUDY PHRASEBOOK",
        l.study_btn.inset(18, 8),
        TextStyle {
            pref_px: 26.0 * s,
            min_px: 16.0,
            color: palette.text_primary,
            align: Align::Center,
        },
    );
}

fn render_playing(
    canvas: &mut Surface<'_>,
    game: &Game,
    atlas: &GlyphAtlas<'_>,
    palette: &Palette,
) {
    let l = play_layout(canvas.width, canvas.height);
    let pressed = game.pressed;
    let s = scale_for(canvas.width, canvas.height);

    canvas.fill_rect(l.hud_bar, palette.hud_bg);
    canvas.fill_rect(
        Rect::new(0, l.hud_bar.bottom() - 2, canvas.width, 2),
        palette.hud_border,
    );

    draw_back_button(
        canvas,
        l.back_btn,
        palette,
        pressed == Some(HitTarget::BackHome),
    );
    draw_theme_button(
        canvas,
        l.theme_btn,
        game.theme,
        palette,
        pressed == Some(HitTarget::ThemeToggle),
    );

    canvas.fill_round_rect(l.level_badge, 16.0, palette.accent_soft);
    canvas.draw_text_fitted(
        atlas,
        &format!("LV {}", game.level),
        l.level_badge.inset(8, 6),
        TextStyle {
            pref_px: 26.0 * s,
            min_px: 15.0,
            color: palette.accent_text,
            align: Align::Center,
        },
    );

    let score_text = if game.streak > 0 {
        format!("{} · {}x", game.score, game.streak)
    } else {
        format!("{}", game.score)
    };
    canvas.draw_text_fitted(
        atlas,
        &score_text,
        l.score_box.inset(6, 4),
        TextStyle {
            pref_px: 29.0 * s,
            min_px: 17.0,
            color: palette.text_primary,
            align: Align::Center,
        },
    );

    let heart_sz = (l.lives_box.h as f32 * 0.34)
        .min(l.lives_box.w as f32 / 6.2)
        .clamp(11.0, 24.0);
    let spacing = l.lives_box.w as f32 / MAX_LIVES as f32;
    let hcy = l.lives_box.y as f32 + l.lives_box.h as f32 * 0.50;
    for i in 0..MAX_LIVES {
        let hcx = l.lives_box.x as f32 + spacing * (i as f32 + 0.5);
        let filled = i < game.lives;
        canvas.draw_heart(
            hcx,
            hcy,
            heart_sz,
            if filled {
                palette.life_on
            } else {
                palette.life_off
            },
            filled,
        );
    }

    canvas.fill_round_rect(
        l.progress_bar,
        l.progress_bar.h as f32 * 0.5,
        palette.card_alt,
    );
    let total = game.round_order.len().max(1);
    let completed = if game.feedback.is_some() {
        game.round_pos + 1
    } else {
        game.round_pos
    };
    let frac = (completed as f32 / total as f32).clamp(0.0, 1.0);
    let fill_w = (l.progress_bar.w as f32 * frac).round() as i32;
    if fill_w > 4 {
        canvas.fill_round_rect(
            Rect::new(l.progress_bar.x, l.progress_bar.y, fill_w, l.progress_bar.h),
            l.progress_bar.h as f32 * 0.5,
            palette.accent,
        );
    }

    let phrase = game.current_phrase();
    canvas.draw_card(
        l.prompt_card,
        CardStyle {
            radius: 26.0,
            fill: palette.card_bg,
            border: palette.border,
            border_w: 2.0,
            pressed: false,
        },
        palette,
    );

    let q_label = format!(
        "{} / {} · {}",
        game.round_pos + 1,
        total,
        level_meta(game.level).title
    );
    let header_rect = Rect::new(
        l.prompt_card.x + 22,
        l.prompt_card.y + 14,
        (l.hint_btn.x - l.prompt_card.x - 34).max(60),
        l.hint_btn.h,
    );
    canvas.draw_text_fitted(
        atlas,
        &q_label,
        header_rect,
        TextStyle {
            pref_px: 23.0 * s,
            min_px: 14.0,
            color: palette.text_secondary,
            align: Align::Left,
        },
    );

    let (hint_bg, hint_fg, hint_border) = if game.hint_visible {
        (palette.warn_soft, palette.warn_text, palette.warn)
    } else {
        (palette.card_alt, palette.text_primary, palette.border)
    };
    canvas.fill_round_rect(l.hint_btn, 14.0, hint_bg);
    canvas.stroke_round_rect(l.hint_btn, 14.0, 1.5, hint_border);
    canvas.draw_text_fitted(
        atlas,
        if game.hint_visible { "HIDE" } else { "HINT" },
        l.hint_btn.inset(10, 6),
        TextStyle {
            pref_px: 23.0 * s,
            min_px: 14.0,
            color: hint_fg,
            align: Align::Center,
        },
    );

    let prompt_text = match game.mode {
        QuizMode::EnToKo => phrase.english,
        QuizMode::KoToEn => phrase.korean,
    };
    let prompt_top = l.hint_btn.bottom() + 8;
    let prompt_avail_h = (l.prompt_card.bottom() - 18 - prompt_top).max(52);
    let has_hint = game.hint_visible;
    let main_h = if has_hint {
        prompt_avail_h * 64 / 100
    } else {
        prompt_avail_h
    };
    let prompt_pref = match game.mode {
        QuizMode::EnToKo => 44.0 * s,
        QuizMode::KoToEn => 50.0 * s,
    };
    canvas.draw_text_fitted(
        atlas,
        prompt_text,
        Rect::new(
            l.prompt_card.x + 24,
            prompt_top,
            l.prompt_card.w - 48,
            main_h,
        ),
        TextStyle {
            pref_px: prompt_pref,
            min_px: 22.0,
            color: palette.text_primary,
            align: Align::Center,
        },
    );

    if has_hint {
        let hint_text = match game.mode {
            QuizMode::EnToKo => format!("Hint: {}", phrase.pronunciation),
            QuizMode::KoToEn => format!("{} · {}", phrase.pronunciation, phrase.category),
        };
        let hint_area = Rect::new(
            l.prompt_card.x + 24,
            prompt_top + main_h + 4,
            l.prompt_card.w - 48,
            (prompt_avail_h - main_h - 4).max(28),
        );
        canvas.fill_round_rect(hint_area.inset(8, 2), 14.0, palette.warn_soft);
        canvas.draw_text_fitted(
            atlas,
            &hint_text,
            hint_area.inset(18, 4),
            TextStyle {
                pref_px: 24.0 * s,
                min_px: 15.0,
                color: palette.warn_text,
                align: Align::Center,
            },
        );
    }

    for i in 0..3 {
        let rect = l.tiles[i];
        let info_rect = l.tile_info[i];
        let choice_phrase = &PHRASES[game.choices[i]];
        let choice_text = match game.mode {
            QuizMode::EnToKo => choice_phrase.korean,
            QuizMode::KoToEn => choice_phrase.english,
        };

        let (bg, bd, fg, icon) = if let Some(fb) = game.feedback {
            if i == fb.correct_choice {
                (palette.ok, palette.ok, palette.text_on_accent, Some(true))
            } else if i == fb.picked && !fb.is_correct {
                (
                    palette.bad,
                    palette.bad,
                    palette.text_on_accent,
                    Some(false),
                )
            } else {
                (
                    palette.card_alt,
                    palette.border,
                    palette.text_secondary,
                    None,
                )
            }
        } else {
            (palette.card_bg, palette.border, palette.text_primary, None)
        };

        let is_pressed = pressed == Some(HitTarget::Choice(i));
        canvas.draw_card(
            rect,
            CardStyle {
                radius: 22.0,
                fill: bg,
                border: bd,
                border_w: 2.0,
                pressed: is_pressed,
            },
            palette,
        );
        let y_off = if is_pressed { 3 } else { 0 };

        let text_rect = Rect::new(
            rect.x + 24,
            rect.y + 12 + y_off,
            (info_rect.x - rect.x - 36).max(60),
            rect.h - 24,
        );
        canvas.draw_text_fitted(
            atlas,
            choice_text,
            text_rect,
            TextStyle {
                pref_px: 38.0 * s,
                min_px: 20.0,
                color: fg,
                align: Align::Left,
            },
        );

        let info_r = Rect::new(info_rect.x, info_rect.y + y_off, info_rect.w, info_rect.h);
        let info_pressed = pressed == Some(HitTarget::ChoiceInfo(i));
        if let Some(is_ok) = icon {
            let badge_bg = with_alpha(rgba(255, 255, 255, 255), 55);
            canvas.fill_round_rect(info_r, info_r.h as f32 * 0.5, badge_bg);
            let cx = info_r.x as f32 + info_r.w as f32 * 0.5;
            let cy = info_r.y as f32 + info_r.h as f32 * 0.5;
            let sz = info_r.w.min(info_r.h) as f32 * 0.56;
            if is_ok {
                canvas.draw_check(cx, cy, sz, palette.text_on_accent);
            } else {
                canvas.draw_cross(cx, cy, sz, palette.text_on_accent);
            }
        } else {
            let (ibg, ifg) = if info_pressed {
                (palette.accent, palette.text_on_accent)
            } else {
                (palette.accent_soft, palette.accent_text)
            };
            canvas.fill_round_rect(info_r, info_r.h as f32 * 0.5, ibg);
            canvas.draw_text_fitted(
                atlas,
                "?",
                info_r.inset(4, 4),
                TextStyle {
                    pref_px: 30.0 * s,
                    min_px: 18.0,
                    color: ifg,
                    align: Align::Center,
                },
            );
        }
    }

    if let Some(fb) = game.feedback {
        let (bar_bg, bar_bd, headline_col) = if fb.is_correct {
            (palette.ok_soft, palette.ok, palette.ok_text)
        } else {
            (palette.bad_soft, palette.bad, palette.bad_text)
        };
        canvas.draw_card(
            l.feedback_bar,
            CardStyle {
                radius: 22.0,
                fill: bar_bg,
                border: bar_bd,
                border_w: 2.5,
                pressed: false,
            },
            palette,
        );

        let frac = (fb.remaining_ms as f32 / fb.total_ms.max(1) as f32).clamp(0.0, 1.0);
        let strip_w = ((l.feedback_bar.w - 32) as f32 * frac).round() as i32;
        if strip_w > 4 {
            canvas.fill_round_rect(
                Rect::new(l.feedback_bar.x + 16, l.feedback_bar.y + 8, strip_w, 6),
                3.0,
                bar_bd,
            );
        }

        let head = if fb.is_correct {
            if fb.hint_used {
                format!("Correct! +{} (hint)", fb.points_delta)
            } else {
                format!("Correct! +{}", fb.points_delta)
            }
        } else {
            "Not quite — remember:".to_string()
        };
        let sub = format!("{} · {}", phrase.korean, phrase.pronunciation);
        let msg_w = (l.feedback_next.x - l.feedback_bar.x - 32).max(80);
        let content_h = (l.feedback_bar.h - 28).max(40);
        canvas.draw_text_fitted(
            atlas,
            &head,
            Rect::new(
                l.feedback_bar.x + 20,
                l.feedback_bar.y + 18,
                msg_w,
                content_h * 45 / 100,
            ),
            TextStyle {
                pref_px: 26.0 * s,
                min_px: 15.0,
                color: headline_col,
                align: Align::Left,
            },
        );
        canvas.draw_text_fitted(
            atlas,
            &sub,
            Rect::new(
                l.feedback_bar.x + 20,
                l.feedback_bar.y + 18 + content_h * 47 / 100,
                msg_w,
                content_h * 51 / 100,
            ),
            TextStyle {
                pref_px: 23.0 * s,
                min_px: 14.0,
                color: palette.text_primary,
                align: Align::Left,
            },
        );

        canvas.draw_card(
            l.feedback_next,
            CardStyle {
                radius: 16.0,
                fill: bar_bd,
                border: bar_bd,
                border_w: 0.0,
                pressed: pressed == Some(HitTarget::FeedbackNext),
            },
            palette,
        );
        canvas.draw_text_fitted(
            atlas,
            "NEXT",
            l.feedback_next.inset(8, 6),
            TextStyle {
                pref_px: 27.0 * s,
                min_px: 15.0,
                color: palette.text_on_accent,
                align: Align::Center,
            },
        );
    } else {
        let tip = match game.mode {
            QuizMode::EnToKo => "Tap the matching Korean phrase · ? for pronunciation",
            QuizMode::KoToEn => "Tap the matching English meaning · ? for hint",
        };
        canvas.draw_text_fitted(
            atlas,
            tip,
            l.feedback_bar.inset(14, 16),
            TextStyle {
                pref_px: 23.0 * s,
                min_px: 14.0,
                color: palette.text_secondary,
                align: Align::Center,
            },
        );
    }

    if let Some((lv, _)) = game.level_up_banner {
        canvas.draw_card(
            l.banner_rect,
            CardStyle {
                radius: 16.0,
                fill: palette.ok,
                border: palette.ok,
                border_w: 0.0,
                pressed: false,
            },
            palette,
        );
        canvas.draw_text_fitted(
            atlas,
            &format!("LEVEL {lv} UNLOCKED!"),
            l.banner_rect.inset(14, 6),
            TextStyle {
                pref_px: 26.0 * s,
                min_px: 15.0,
                color: palette.text_on_accent,
                align: Align::Center,
            },
        );
    }
}

fn render_study(canvas: &mut Surface<'_>, game: &Game, atlas: &GlyphAtlas<'_>, palette: &Palette) {
    let l = study_layout(canvas.width, canvas.height);
    let pressed = game.pressed;
    let s = scale_for(canvas.width, canvas.height);

    canvas.fill_rect(l.hud_bar, palette.hud_bg);
    canvas.fill_rect(
        Rect::new(0, l.hud_bar.bottom() - 2, canvas.width, 2),
        palette.hud_border,
    );
    draw_back_button(
        canvas,
        l.back_btn,
        palette,
        pressed == Some(HitTarget::BackHome),
    );
    draw_theme_button(
        canvas,
        l.theme_btn,
        game.theme,
        palette,
        pressed == Some(HitTarget::ThemeToggle),
    );
    canvas.draw_text_fitted(
        atlas,
        "Phrasebook",
        l.title_box.inset(8, 6),
        TextStyle {
            pref_px: 34.0 * s,
            min_px: 19.0,
            color: palette.text_primary,
            align: Align::Center,
        },
    );

    for (i, &rect) in l.level_tabs.iter().enumerate() {
        let lv = i as u8 + 1;
        let active = game.study_level == lv;
        canvas.draw_card(
            rect,
            CardStyle {
                radius: 16.0,
                fill: if active {
                    palette.accent
                } else {
                    palette.card_bg
                },
                border: if active {
                    palette.accent_dark
                } else {
                    palette.border
                },
                border_w: 1.5,
                pressed: pressed == Some(HitTarget::StudyLevel(lv)),
            },
            palette,
        );
        canvas.draw_text_fitted(
            atlas,
            &format!("LV {lv} · {}", level_meta(lv).title),
            rect.inset(8, 6),
            TextStyle {
                pref_px: 22.0 * s,
                min_px: 13.0,
                color: if active {
                    palette.text_on_accent
                } else {
                    palette.text_primary
                },
                align: Align::Center,
            },
        );
    }

    let items = game.study_phrases();
    let start = game.study_page * STUDY_PAGE_SIZE;
    for (row_i, &rect) in l.rows.iter().enumerate() {
        let Some(&p_idx) = items.get(start + row_i) else {
            continue;
        };
        let phrase = &PHRASES[p_idx];
        canvas.draw_card(
            rect,
            CardStyle {
                radius: 18.0,
                fill: palette.card_bg,
                border: palette.border,
                border_w: 1.5,
                pressed: pressed == Some(HitTarget::StudyRow(row_i)),
            },
            palette,
        );
        let inner = rect.inset(22, (rect.h * 16 / 100).max(12));
        canvas.draw_text_fitted(
            atlas,
            phrase.korean,
            Rect::new(inner.x, inner.y, inner.w - 40, inner.h * 52 / 100),
            TextStyle {
                pref_px: 34.0 * s,
                min_px: 18.0,
                color: palette.text_primary,
                align: Align::Left,
            },
        );
        canvas.draw_text_fitted(
            atlas,
            &format!("{} · {}", phrase.english, phrase.pronunciation),
            Rect::new(
                inner.x,
                inner.y + inner.h * 56 / 100,
                inner.w - 40,
                inner.h * 44 / 100,
            ),
            TextStyle {
                pref_px: 22.0 * s,
                min_px: 13.0,
                color: palette.text_secondary,
                align: Align::Left,
            },
        );
        canvas.draw_text_fitted(
            atlas,
            ">",
            Rect::new(rect.right() - 46, rect.y, 32, rect.h),
            TextStyle {
                pref_px: 28.0 * s,
                min_px: 16.0,
                color: palette.accent_text,
                align: Align::Center,
            },
        );
    }

    let page_count = game.study_page_count();
    let can_prev = game.study_page > 0;
    let can_next = game.study_page + 1 < page_count;

    canvas.draw_card(
        l.prev_btn,
        CardStyle {
            radius: 16.0,
            fill: if can_prev {
                palette.card_bg
            } else {
                palette.card_alt
            },
            border: palette.border,
            border_w: 1.5,
            pressed: can_prev && pressed == Some(HitTarget::StudyPrev),
        },
        palette,
    );
    canvas.draw_text_fitted(
        atlas,
        "<- PREV",
        l.prev_btn.inset(10, 6),
        TextStyle {
            pref_px: 24.0 * s,
            min_px: 14.0,
            color: if can_prev {
                palette.text_primary
            } else {
                palette.text_secondary
            },
            align: Align::Center,
        },
    );

    canvas.draw_text_fitted(
        atlas,
        &format!("{} / {}", game.study_page + 1, page_count),
        l.page_label,
        TextStyle {
            pref_px: 26.0 * s,
            min_px: 15.0,
            color: palette.text_secondary,
            align: Align::Center,
        },
    );

    canvas.draw_card(
        l.next_btn,
        CardStyle {
            radius: 16.0,
            fill: if can_next {
                palette.accent
            } else {
                palette.card_alt
            },
            border: if can_next {
                palette.accent_dark
            } else {
                palette.border
            },
            border_w: 1.5,
            pressed: can_next && pressed == Some(HitTarget::StudyNext),
        },
        palette,
    );
    canvas.draw_text_fitted(
        atlas,
        "NEXT ->",
        l.next_btn.inset(10, 6),
        TextStyle {
            pref_px: 24.0 * s,
            min_px: 14.0,
            color: if can_next {
                palette.text_on_accent
            } else {
                palette.text_secondary
            },
            align: Align::Center,
        },
    );
}

fn render_summary(
    canvas: &mut Surface<'_>,
    game: &Game,
    atlas: &GlyphAtlas<'_>,
    palette: &Palette,
    cleared: bool,
    all_cleared: bool,
) {
    let l = summary_layout(canvas.width, canvas.height);
    let pressed = game.pressed;
    let s = scale_for(canvas.width, canvas.height);

    canvas.draw_card(
        l.card,
        CardStyle {
            radius: 28.0,
            fill: palette.card_bg,
            border: palette.border,
            border_w: 2.5,
            pressed: false,
        },
        palette,
    );
    let inner = l.card.inset(28, 28);

    let (title, title_col, sub) = if all_cleared {
        (
            "ALL CLEAR!",
            palette.ok_text,
            "You completed every Korean level!",
        )
    } else if cleared {
        (
            "STAGE CLEAR!",
            palette.ok_text,
            "Great job — ready for the next level?",
        )
    } else {
        (
            "GAME OVER",
            palette.bad_text,
            "Review the phrases and try again!",
        )
    };

    canvas.draw_text_fitted(
        atlas,
        title,
        Rect::new(inner.x, inner.y, inner.w, l.card.h * 14 / 100),
        TextStyle {
            pref_px: 48.0 * s,
            min_px: 24.0,
            color: title_col,
            align: Align::Center,
        },
    );
    canvas.draw_text_fitted(
        atlas,
        sub,
        Rect::new(
            inner.x,
            inner.y + l.card.h * 14 / 100,
            inner.w,
            l.card.h * 8 / 100,
        ),
        TextStyle {
            pref_px: 25.0 * s,
            min_px: 14.0,
            color: palette.text_secondary,
            align: Align::Center,
        },
    );
    if game.new_best && game.score > 0 {
        let bw = 216;
        let bh = 46;
        let badge = Rect::new(
            l.card.x + (l.card.w - bw) / 2,
            inner.y + l.card.h * 22 / 100,
            bw,
            bh,
        );
        canvas.fill_round_rect(badge, 23.0, palette.warn_soft);
        canvas.draw_text_fitted(
            atlas,
            "NEW BEST!",
            badge.inset(10, 4),
            TextStyle {
                pref_px: 23.0 * s,
                min_px: 13.0,
                color: palette.warn_text,
                align: Align::Center,
            },
        );
    }

    let stats = [
        ("SCORE", game.score.to_string(), palette.accent_text),
        (
            "ACCURACY",
            format!("{}%", game.accuracy_percent()),
            palette.ok_text,
        ),
        ("MAX STREAK", game.max_streak.to_string(), palette.warn_text),
    ];
    for (i, (label, val, col)) in stats.iter().enumerate() {
        let b = l.stat_boxes[i];
        canvas.fill_round_rect(b, 20.0, palette.card_alt);
        canvas.draw_text_fitted(
            atlas,
            val,
            Rect::new(b.x + 8, b.y + 10, b.w - 16, b.h * 52 / 100),
            TextStyle {
                pref_px: 34.0 * s,
                min_px: 19.0,
                color: *col,
                align: Align::Center,
            },
        );
        canvas.draw_text_fitted(
            atlas,
            label,
            Rect::new(b.x + 8, b.y + b.h * 58 / 100, b.w - 16, b.h * 32 / 100),
            TextStyle {
                pref_px: 19.0 * s,
                min_px: 12.0,
                color: palette.text_secondary,
                align: Align::Center,
            },
        );
    }

    let primary_label = if cleared && !all_cleared {
        format!("NEXT: LEVEL {}", (game.level + 1).min(LEVEL_COUNT as u8))
    } else {
        "PLAY AGAIN".to_string()
    };
    canvas.draw_card(
        l.primary_btn,
        CardStyle {
            radius: 20.0,
            fill: if cleared { palette.ok } else { palette.accent },
            border: if cleared {
                palette.ok
            } else {
                palette.accent_dark
            },
            border_w: 0.0,
            pressed: pressed == Some(HitTarget::SummaryPrimary),
        },
        palette,
    );
    canvas.draw_text_fitted(
        atlas,
        &primary_label,
        l.primary_btn.inset(14, 8),
        TextStyle {
            pref_px: 32.0 * s,
            min_px: 18.0,
            color: palette.text_on_accent,
            align: Align::Center,
        },
    );

    canvas.draw_card(
        l.home_btn,
        CardStyle {
            radius: 20.0,
            fill: palette.card_alt,
            border: palette.border,
            border_w: 2.0,
            pressed: pressed == Some(HitTarget::SummaryHome),
        },
        palette,
    );
    canvas.draw_text_fitted(
        atlas,
        "HOME",
        l.home_btn.inset(14, 8),
        TextStyle {
            pref_px: 29.0 * s,
            min_px: 16.0,
            color: palette.text_primary,
            align: Align::Center,
        },
    );
}

fn render_popup(canvas: &mut Surface<'_>, game: &Game, atlas: &GlyphAtlas<'_>, palette: &Palette) {
    let Some(popup) = game.popup else {
        return;
    };
    let phrase = &PHRASES[popup.phrase_idx.min(PHRASES.len() - 1)];
    let l = popup_layout(canvas.width, canvas.height);
    let s = scale_for(canvas.width, canvas.height);

    canvas.fill_rect(l.screen, palette.scrim);
    canvas.draw_card(
        l.card,
        CardStyle {
            radius: 28.0,
            fill: palette.card_bg,
            border: palette.border,
            border_w: 2.5,
            pressed: false,
        },
        palette,
    );

    let inner = l.card.inset(28, 28);
    let body_h = (l.close_btn.y - 16 - inner.y).max(180);

    let badge_text = format!("{} · {}", phrase.formality, phrase.category);
    let badge_w = (inner.w * 4 / 5).max(200);
    let badge_rect = Rect::new(inner.x + (inner.w - badge_w) / 2, inner.y, badge_w, 54);
    canvas.fill_round_rect(badge_rect, 27.0, palette.accent_soft);
    canvas.draw_text_fitted(
        atlas,
        &badge_text,
        badge_rect.inset(16, 6),
        TextStyle {
            pref_px: 24.0 * s,
            min_px: 14.0,
            color: palette.accent_text,
            align: Align::Center,
        },
    );

    canvas.draw_text_fitted(
        atlas,
        phrase.korean,
        Rect::new(
            inner.x,
            inner.y + body_h * 18 / 100,
            inner.w,
            body_h * 25 / 100,
        ),
        TextStyle {
            pref_px: 52.0 * s,
            min_px: 26.0,
            color: palette.text_primary,
            align: Align::Center,
        },
    );

    canvas.draw_text_fitted(
        atlas,
        phrase.pronunciation,
        Rect::new(
            inner.x,
            inner.y + body_h * 44 / 100,
            inner.w,
            body_h * 16 / 100,
        ),
        TextStyle {
            pref_px: 30.0 * s,
            min_px: 17.0,
            color: palette.accent_text,
            align: Align::Center,
        },
    );

    let desc_rect = Rect::new(
        inner.x,
        inner.y + body_h * 63 / 100,
        inner.w,
        body_h * 34 / 100,
    );
    canvas.fill_round_rect(desc_rect, 18.0, palette.card_alt);
    if popup.hide_meaning {
        canvas.draw_text_fitted(
            atlas,
            "Answer the question to reveal the full meaning and usage note.",
            desc_rect.inset(20, 12),
            TextStyle {
                pref_px: 24.0 * s,
                min_px: 14.0,
                color: palette.text_secondary,
                align: Align::Center,
            },
        );
    } else {
        canvas.draw_text_fitted(
            atlas,
            phrase.english,
            Rect::new(
                desc_rect.x + 18,
                desc_rect.y + 12,
                desc_rect.w - 36,
                desc_rect.h * 42 / 100,
            ),
            TextStyle {
                pref_px: 30.0 * s,
                min_px: 16.0,
                color: palette.text_primary,
                align: Align::Center,
            },
        );
        canvas.draw_text_fitted(
            atlas,
            phrase.usage,
            Rect::new(
                desc_rect.x + 18,
                desc_rect.y + desc_rect.h * 49 / 100,
                desc_rect.w - 36,
                desc_rect.h * 45 / 100,
            ),
            TextStyle {
                pref_px: 23.0 * s,
                min_px: 14.0,
                color: palette.text_secondary,
                align: Align::Center,
            },
        );
    }

    canvas.draw_card(
        l.close_btn,
        CardStyle {
            radius: 18.0,
            fill: palette.accent,
            border: palette.accent_dark,
            border_w: 0.0,
            pressed: game.pressed == Some(HitTarget::PopupClose),
        },
        palette,
    );
    canvas.draw_text_fitted(
        atlas,
        "CLOSE",
        l.close_btn.inset(12, 8),
        TextStyle {
            pref_px: 28.0 * s,
            min_px: 16.0,
            color: palette.text_on_accent,
            align: Align::Center,
        },
    );
}

pub fn render_game(canvas: &mut Surface<'_>, game: &Game, atlas: &GlyphAtlas<'_>) {
    let palette = palette_for(game.theme);
    canvas.fill_gradient_v(palette.bg_top, palette.bg_bottom);

    match game.screen {
        Screen::Title => render_title(canvas, game, atlas, &palette),
        Screen::Playing => render_playing(canvas, game, atlas, &palette),
        Screen::Study => render_study(canvas, game, atlas, &palette),
        Screen::Summary {
            cleared,
            all_cleared,
        } => render_summary(canvas, game, atlas, &palette, cleared, all_cleared),
    }

    if game.popup.is_some() {
        render_popup(canvas, game, atlas, &palette);
    }
}
