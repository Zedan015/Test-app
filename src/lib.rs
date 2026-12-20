#[cfg(target_os = "android")]
use android_activity::input::{InputEvent, MotionAction};
#[cfg(target_os = "android")]
use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
#[cfg(target_os = "android")]
use std::time::Duration;

#[cfg(target_os = "android")]
const ATLAS_BIN: &[u8] = include_bytes!("hangul_atlas.bin");

#[cfg(target_os = "android")]
#[derive(Clone, Copy)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

#[cfg(target_os = "android")]
impl Rect {
    fn contains(self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Theme {
    Dark,
    Light,
}

struct Palette {
    bg_top: u32,
    bg_bottom: u32,
    hud_bar: u32,
    card_prompt: u32,
    tile_idle: u32,
    tile_border: u32,
    tile_ok: u32,
    tile_bad: u32,
    life_on: u32,
    life_off: u32,
    text_rgb: u32,
    popup_bg: u32,
    dim_overlay: u32,
    info_btn: u32,
}

#[derive(Clone, Copy)]
struct WordInfo {
    word: &'static str,
    pronunciation: &'static str,
    description: &'static str,
}

const WORD_INFO: &[WordInfo] = &[
    WordInfo {
        word: "안녕하세요",
        pronunciation: "an-nyeong-ha-se-yo",
        description: "Standard polite greeting.",
    },
    WordInfo {
        word: "감사합니다",
        pronunciation: "gam-sa-ham-ni-da",
        description: "Polite way to say thank you.",
    },
    WordInfo {
        word: "죄송합니다",
        pronunciation: "joe-song-ham-ni-da",
        description: "Polite apology.",
    },
    WordInfo {
        word: "잠시만요",
        pronunciation: "jam-si-man-yo",
        description: "Excuse me / wait a second.",
    },
    WordInfo {
        word: "어디예요?",
        pronunciation: "eo-di-ye-yo?",
        description: "Asking where something is.",
    },
    WordInfo {
        word: "네, 알겠어요",
        pronunciation: "ne, al-ge-sseo-yo",
        description: "Yes, I understand.",
    },
    WordInfo {
        word: "물 주세요",
        pronunciation: "mul ju-se-yo",
        description: "Asking for water.",
    },
    WordInfo {
        word: "아이스 아메리카노 한 잔 주세요",
        pronunciation: "a-i-seu a-me-ri-ka-no han jan ju-se-yo",
        description: "Ordering an iced Americano.",
    },
    WordInfo {
        word: "카드 되나요?",
        pronunciation: "ka-deu doe-na-yo?",
        description: "Asking if card payment works.",
    },
    WordInfo {
        word: "이거 얼마예요?",
        pronunciation: "i-geo eol-ma-ye-yo?",
        description: "Asking the price of an item.",
    },
    WordInfo {
        word: "화장실이 어디예요?",
        pronunciation: "hwa-jang-sil-i eo-di-ye-yo?",
        description: "Asking where the restroom is.",
    },
    WordInfo {
        word: "영수증 주세요",
        pronunciation: "yeong-su-jeung ju-se-yo",
        description: "Asking for a receipt.",
    },
    WordInfo {
        word: "잘 먹었습니다",
        pronunciation: "jal meo-geot-seum-ni-da",
        description: "Said after finishing a meal.",
    },
    WordInfo {
        word: "잘 먹겠습니다",
        pronunciation: "jal meok-get-seum-ni-da",
        description: "Said before starting a meal.",
    },
    WordInfo {
        word: "배고파요",
        pronunciation: "bae-go-pa-yo",
        description: "Saying you are hungry.",
    },
    WordInfo {
        word: "역이 어디예요?",
        pronunciation: "yeog-i eo-di-ye-yo?",
        description: "Asking where the station is.",
    },
    WordInfo {
        word: "몇 시예요?",
        pronunciation: "myeot si-ye-yo?",
        description: "Asking what time it is.",
    },
    WordInfo {
        word: "괜찮아요",
        pronunciation: "gwaen-cha-na-yo",
        description: "It is okay / I am fine.",
    },
];

fn lookup_word(word: &str) -> Option<&'static WordInfo> {
    WORD_INFO.iter().find(|w| w.word == word)
}

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
#[derive(Clone, Copy)]
struct Prompt {
    level: u8,
    english: &'static str,
    korean: &'static str,
    choices: [&'static str; 3],
}

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
const BANK: [Prompt; 6] = [
    Prompt {
        level: 1,
        english: "Hello (polite)",
        korean: "안녕하세요",
        choices: ["안녕하세요", "감사합니다", "죄송합니다"],
    },
    Prompt {
        level: 1,
        english: "Just a moment",
        korean: "잠시만요",
        choices: ["어디예요?", "잠시만요", "네, 알겠어요"],
    },
    Prompt {
        level: 2,
        english: "One iced Americano",
        korean: "아이스 아메리카노 한 잔 주세요",
        choices: [
            "물 주세요",
            "아이스 아메리카노 한 잔 주세요",
            "카드 되나요?",
        ],
    },
    Prompt {
        level: 2,
        english: "How much is this?",
        korean: "이거 얼마예요?",
        choices: ["이거 얼마예요?", "화장실이 어디예요?", "영수증 주세요"],
    },
    Prompt {
        level: 3,
        english: "Before a meal",
        korean: "잘 먹겠습니다",
        choices: ["잘 먹었습니다", "잘 먹겠습니다", "배고파요"],
    },
    Prompt {
        level: 3,
        english: "Where is the station?",
        korean: "역이 어디예요?",
        choices: ["역이 어디예요?", "몇 시예요?", "괜찮아요"],
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Flash {
    None,
    Correct,
    Wrong,
}

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
struct Game {
    level: u8,
    unlocked: u8,
    score: u32,
    streak: u32,
    lives: u8,
    cursor: usize,
    last_picked: Option<usize>,
    flash: Flash,
    theme: Theme,
    popup: Option<&'static WordInfo>,
}

impl Game {
    fn new() -> Self {
        Self {
            level: 1,
            unlocked: 1,
            score: 0,
            streak: 0,
            lives: 3,
            cursor: 0,
            last_picked: None,
            flash: Flash::None,
            theme: Theme::Dark,
            popup: None,
        }
    }

    fn toggle_theme(&mut self) {
        self.theme = match self.theme {
            Theme::Dark => Theme::Light,
            Theme::Light => Theme::Dark,
        };
    }

    fn current(&self) -> &'static Prompt {
        let pool: Vec<&'static Prompt> = BANK.iter().filter(|p| p.level == self.level).collect();
        pool.get(self.cursor % pool.len().max(1))
            .copied()
            .unwrap_or(&BANK[0])
    }

    fn submit_choice(&mut self, choice_idx: usize) {
        let prompt = self.current();
        let picked = prompt.choices.get(choice_idx).copied().unwrap_or("");
        self.last_picked = Some(choice_idx);

        if !prompt.korean.is_empty() && picked == prompt.korean {
            self.flash = Flash::Correct;
            self.streak += 1;
            self.score = self.score.saturating_add(100 + self.streak.min(5) * 15);
            self.cursor += 1;
            if self.streak >= u32::from(self.unlocked) * 2 && self.unlocked < 3 {
                self.unlocked += 1;
                self.level = self.unlocked;
                self.cursor = 0;
            }
        } else {
            self.flash = Flash::Wrong;
            self.streak = 0;
            self.lives = self.lives.saturating_sub(1);
        }
    }
}

#[cfg(target_os = "android")]
#[derive(Clone, Copy)]
struct AtlasEntry {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

#[cfg(target_os = "android")]
struct AtlasView<'a> {
    width: u32,
    height: u32,
    entries_offset: usize,
    entry_count: usize,
    pixels_offset: usize,
    data: &'a [u8],
}

#[cfg(target_os = "android")]
fn read_u32_le(data: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(data[off..off + 4].try_into().unwrap())
}

#[cfg(target_os = "android")]
fn read_u64_le(data: &[u8], off: usize) -> u64 {
    u64::from_le_bytes(data[off..off + 8].try_into().unwrap())
}

#[cfg(target_os = "android")]
fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

#[cfg(target_os = "android")]
impl<'a> AtlasView<'a> {
    fn parse(data: &'a [u8]) -> Option<Self> {
        if data.len() < 16 || &data[0..4] != b"KATL" {
            return None;
        }
        let width = read_u32_le(data, 4);
        let height = read_u32_le(data, 8);
        let entry_count = read_u32_le(data, 12) as usize;
        let entries_offset: usize = 16;
        let pixels_offset = entries_offset.checked_add(entry_count.checked_mul(28)?)?;
        let expected_pixels = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        if data.len() < pixels_offset.checked_add(expected_pixels)? {
            return None;
        }
        Some(Self {
            width,
            height,
            entries_offset,
            entry_count,
            pixels_offset,
            data,
        })
    }

    fn find(&self, phrase: &str) -> Option<AtlasEntry> {
        let target = fnv1a_64(phrase.as_bytes());
        for i in 0..self.entry_count {
            let off = self.entries_offset + i * 28;
            if read_u64_le(self.data, off) == target {
                let entry = AtlasEntry {
                    x: read_u32_le(self.data, off + 8),
                    y: read_u32_le(self.data, off + 12),
                    w: read_u32_le(self.data, off + 16),
                    h: read_u32_le(self.data, off + 20),
                };
                if entry.x.checked_add(entry.w)? <= self.width
                    && entry.y.checked_add(entry.h)? <= self.height
                {
                    return Some(entry);
                }
            }
        }
        None
    }

    fn pixel_abgr(&self, x: u32, y: u32) -> u32 {
        let idx = self.pixels_offset + ((y * self.width + x) as usize) * 4;
        read_u32_le(self.data, idx)
    }
}

#[cfg(target_os = "android")]
const fn rgba(r: u8, g: u8, b: u8, a: u8) -> u32 {
    ((a as u32) << 24) | ((b as u32) << 16) | ((g as u32) << 8) | (r as u32)
}

#[cfg(target_os = "android")]
#[allow(dead_code)]
fn palette_for(theme: Theme) -> Palette {
    match theme {
        Theme::Dark => Palette {
            bg_top: rgba(16, 22, 38, 255),
            bg_bottom: rgba(34, 24, 58, 255),
            hud_bar: rgba(24, 30, 48, 255),
            card_prompt: rgba(40, 50, 76, 255),
            tile_idle: rgba(52, 64, 94, 255),
            tile_border: rgba(120, 150, 210, 255),
            tile_ok: rgba(36, 158, 107, 255),
            tile_bad: rgba(196, 62, 74, 255),
            life_on: rgba(235, 94, 109, 255),
            life_off: rgba(70, 80, 100, 255),
            text_rgb: ((255) << 24) | ((255) << 16) | ((248) << 8) | 245,
            popup_bg: rgba(28, 34, 52, 255),
            dim_overlay: rgba(0, 0, 0, 160),
            info_btn: rgba(78, 106, 165, 255),
        },
        Theme::Light => Palette {
            bg_top: rgba(238, 244, 255, 255),
            bg_bottom: rgba(215, 228, 252, 255),
            hud_bar: rgba(255, 255, 255, 255),
            card_prompt: rgba(255, 255, 255, 255),
            tile_idle: rgba(246, 249, 255, 255),
            tile_border: rgba(105, 132, 188, 255),
            tile_ok: rgba(38, 168, 112, 255),
            tile_bad: rgba(212, 70, 82, 255),
            life_on: rgba(230, 78, 95, 255),
            life_off: rgba(205, 212, 225, 255),
            text_rgb: ((255) << 24) | ((46) << 16) | ((30) << 8) | 24,
            popup_bg: rgba(255, 255, 255, 255),
            dim_overlay: rgba(15, 22, 38, 120),
            info_btn: rgba(88, 124, 198, 255),
        },
    }
}

#[cfg(target_os = "android")]
fn tile_rects(width: i32, height: i32) -> [Rect; 3] {
    let pad = (width / 16).max(20);
    let tile_w = (width - pad * 2).max(120);
    let start_y = (height as f32 * 0.44) as i32;
    let gap = (height / 45).max(18);
    let tile_h = ((height - start_y - pad * 2 - gap * 2) / 3).max(96);
    [
        Rect {
            x: pad,
            y: start_y,
            w: tile_w,
            h: tile_h,
        },
        Rect {
            x: pad,
            y: start_y + tile_h + gap,
            w: tile_w,
            h: tile_h,
        },
        Rect {
            x: pad,
            y: start_y + (tile_h + gap) * 2,
            w: tile_w,
            h: tile_h,
        },
    ]
}

#[cfg(target_os = "android")]
struct SurfaceWriter<'a> {
    pixels: &'a mut [u32],
    width: i32,
    height: i32,
    stride: i32,
}

#[cfg(target_os = "android")]
impl SurfaceWriter<'_> {
    fn fill_rect(&mut self, rect: Rect, color: u32) {
        let x0 = rect.x.max(0);
        let y0 = rect.y.max(0);
        let x1 = (rect.x + rect.w).min(self.width);
        let y1 = (rect.y + rect.h).min(self.height);
        for y in y0..y1 {
            let row = (y * self.stride) as usize;
            for x in x0..x1 {
                self.pixels[row + x as usize] = color;
            }
        }
    }

    fn stroke_rect(&mut self, rect: Rect, border: i32, color: u32) {
        self.fill_rect(
            Rect {
                x: rect.x,
                y: rect.y,
                w: rect.w,
                h: border,
            },
            color,
        );
        self.fill_rect(
            Rect {
                x: rect.x,
                y: rect.y + rect.h - border,
                w: rect.w,
                h: border,
            },
            color,
        );
        self.fill_rect(
            Rect {
                x: rect.x,
                y: rect.y,
                w: border,
                h: rect.h,
            },
            color,
        );
        self.fill_rect(
            Rect {
                x: rect.x + rect.w - border,
                y: rect.y,
                w: border,
                h: rect.h,
            },
            color,
        );
    }

    fn blit_entry(&mut self, atlas: &AtlasView<'_>, entry: AtlasEntry, dst_x: i32, dst_y: i32) {
        for sy in 0..entry.h {
            for sx in 0..entry.w {
                let src_px = atlas.pixel_abgr(entry.x + sx, entry.y + sy);
                let a = (src_px >> 24) & 0xFF;
                if a == 0 {
                    continue;
                }
                let inv_a = 255 - a;
                let sr = src_px & 0xFF;
                let sg = (src_px >> 8) & 0xFF;
                let sb = (src_px >> 16) & 0xFF;
                let px = dst_x + sx as i32;
                let py = dst_y + sy as i32;
                if px < 0 || px >= self.width || py < 0 || py >= self.height {
                    continue;
                }
                let idx = (py * self.stride + px) as usize;
                let dst_px = self.pixels[idx];
                let dr = dst_px & 0xFF;
                let dg = (dst_px >> 8) & 0xFF;
                let db = (dst_px >> 16) & 0xFF;
                let r = (sr * a + dr * inv_a) / 255;
                let g = (sg * a + dg * inv_a) / 255;
                let b = (sb * a + db * inv_a) / 255;
                self.pixels[idx] = (0xFF << 24) | (b << 16) | (g << 8) | r;
            }
        }
    }

    fn draw_phrase(&mut self, atlas: &AtlasView<'_>, phrase: &str, bounds: Rect) {
        let Some(entry) = atlas.find(phrase) else {
            return;
        };
        let x = bounds.x + (bounds.w - entry.w as i32) / 2;
        let y = bounds.y + (bounds.h - entry.h as i32) / 2;
        self.blit_entry(atlas, entry, x, y);
    }

    fn fill_gradient(&mut self, top: u32, bottom: u32) {
        for y in 0..self.height {
            let t = if self.height > 1 {
                y as u32 * 255 / (self.height as u32 - 1)
            } else {
                0
            };
            let tr = top & 0xff;
            let tg = (top >> 8) & 0xff;
            let tb = (top >> 16) & 0xff;
            let br = bottom & 0xff;
            let bg = (bottom >> 8) & 0xff;
            let bb = (bottom >> 16) & 0xff;
            let r = tr + ((br as i32 - tr as i32) * t as i32 / 255) as u32;
            let g = tg + ((bg as i32 - tg as i32) * t as i32 / 255) as u32;
            let b = tb + ((bb as i32 - tb as i32) * t as i32 / 255) as u32;
            let color = (0xff << 24) | (b << 16) | (g << 8) | r;
            self.fill_rect(
                Rect {
                    x: 0,
                    y,
                    w: self.width,
                    h: 1,
                },
                color,
            );
        }
    }
}

#[cfg(target_os = "android")]
fn render_frame(app: &AndroidApp, game: &Game, atlas: Option<&AtlasView<'_>>) {
    let Some(native_window) = app.native_window() else {
        return;
    };
    let ptr = native_window.ptr().as_ptr() as *mut ndk_sys::ANativeWindow;

    unsafe {
        let width = ndk_sys::ANativeWindow_getWidth(ptr);
        let height = ndk_sys::ANativeWindow_getHeight(ptr);
        if width <= 0 || height <= 0 {
            return;
        }
        ndk_sys::ANativeWindow_setBuffersGeometry(
            ptr,
            width,
            height,
            ndk_sys::ANativeWindow_LegacyFormat::WINDOW_FORMAT_RGBA_8888.0 as i32,
        );

        let mut buffer = std::mem::zeroed::<ndk_sys::ANativeWindow_Buffer>();
        let mut bounds = ndk_sys::ARect {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        if ndk_sys::ANativeWindow_lock(ptr, &mut buffer, &mut bounds) != 0 || buffer.bits.is_null()
        {
            return;
        }

        let len = (buffer.stride * buffer.height).max(0) as usize;
        let pixels = std::slice::from_raw_parts_mut(buffer.bits as *mut u32, len);
        let mut canvas = SurfaceWriter {
            pixels,
            width: buffer.width,
            height: buffer.height,
            stride: buffer.stride,
        };
        let palette = palette_for(game.theme);
        canvas.fill_gradient(palette.bg_top, palette.bg_bottom);

        let pad = (width / 16).max(20);
        let hud_h = (height / 10).max(96);
        canvas.fill_rect(
            Rect {
                x: 0,
                y: 0,
                w: width,
                h: hud_h,
            },
            palette.hud_bar,
        );
        for level in 1..=3_u8 {
            let color = if level <= game.unlocked {
                palette.tile_ok
            } else {
                palette.life_off
            };
            canvas.fill_rect(
                Rect {
                    x: pad + (level as i32 - 1) * (pad + 18),
                    y: pad,
                    w: pad,
                    h: (hud_h - pad * 2).max(18),
                },
                color,
            );
        }
        for life in 0..3 {
            canvas.fill_rect(
                Rect {
                    x: width - pad - (life + 1) * (pad / 2 + 8),
                    y: pad,
                    w: pad / 2,
                    h: (hud_h - pad * 2).max(18),
                },
                if life < game.lives as i32 {
                    palette.life_on
                } else {
                    palette.life_off
                },
            );
        }

        let theme_w = (width / 5).clamp(140, 220);
        let theme_rect = Rect {
            x: width - pad - theme_w,
            y: pad,
            w: theme_w,
            h: (hud_h - pad * 2).max(18),
        };
        canvas.fill_rect(theme_rect, palette.info_btn);
        canvas.stroke_rect(theme_rect, 2, palette.tile_border);
        if let Some(atlas) = atlas {
            canvas.draw_phrase(
                atlas,
                match game.theme {
                    Theme::Dark => "DARK",
                    Theme::Light => "LIGHT",
                },
                theme_rect,
            );
        }

        let prompt_rect = Rect {
            x: pad,
            y: hud_h + pad,
            w: width - pad * 2,
            h: (height as f32 * 0.24) as i32,
        };
        canvas.fill_rect(prompt_rect, palette.card_prompt);
        canvas.stroke_rect(prompt_rect, 3, palette.tile_border);
        let prompt = game.current();
        if let Some(atlas) = atlas {
            canvas.draw_phrase(atlas, prompt.english, prompt_rect);
            if let Some(info) = lookup_word(prompt.korean) {
                let pronunciation_bounds = Rect {
                    y: prompt_rect.y + prompt_rect.h * 5 / 12,
                    h: prompt_rect.h / 4,
                    ..prompt_rect
                };
                canvas.draw_phrase(atlas, info.pronunciation, pronunciation_bounds);
            }
            let korean_bounds = Rect {
                y: prompt_rect.y + prompt_rect.h * 2 / 3,
                h: prompt_rect.h / 3,
                ..prompt_rect
            };
            canvas.draw_phrase(atlas, prompt.korean, korean_bounds);
        }

        for (i, rect) in tile_rects(width, height).into_iter().enumerate() {
            let color = if game.last_picked == Some(i) {
                match game.flash {
                    Flash::Correct => palette.tile_ok,
                    Flash::Wrong => palette.tile_bad,
                    Flash::None => palette.tile_idle,
                }
            } else {
                palette.tile_idle
            };
            canvas.fill_rect(rect, color);
            canvas.stroke_rect(rect, 3, palette.tile_border);
            if let Some(atlas) = atlas {
                canvas.draw_phrase(atlas, prompt.choices[i], rect);
                let info_size = (rect.h / 5).clamp(48, 84);
                let info_rect = Rect {
                    x: rect.x + rect.w - info_size - 12,
                    y: rect.y + 12,
                    w: info_size,
                    h: info_size,
                };
                canvas.fill_rect(info_rect, palette.info_btn);
                canvas.draw_phrase(atlas, "?", info_rect);
            }
        }

        if let Some(info) = game.popup {
            canvas.fill_rect(
                Rect {
                    x: 0,
                    y: 0,
                    w: width,
                    h: height,
                },
                palette.dim_overlay,
            );
            let popup_w = (width - pad * 2).clamp(260, 760);
            let popup_h = (height * 55 / 100).clamp(420, 760);
            let popup = Rect {
                x: (width - popup_w) / 2,
                y: (height - popup_h) / 2,
                w: popup_w,
                h: popup_h,
            };
            canvas.fill_rect(popup, palette.popup_bg);
            canvas.stroke_rect(popup, 4, palette.tile_border);
            if let Some(atlas) = atlas {
                canvas.draw_phrase(
                    atlas,
                    info.word,
                    Rect {
                        y: popup.y + popup.h / 8,
                        h: popup.h / 5,
                        ..popup
                    },
                );
                canvas.draw_phrase(
                    atlas,
                    info.pronunciation,
                    Rect {
                        y: popup.y + popup.h * 30 / 100,
                        h: popup.h / 6,
                        ..popup
                    },
                );
                canvas.draw_phrase(
                    atlas,
                    info.description,
                    Rect {
                        y: popup.y + popup.h * 48 / 100,
                        h: popup.h / 5,
                        ..popup
                    },
                );
                let close_w = (popup.w / 4).clamp(120, 220);
                let close_h = (popup.h / 8).clamp(72, 96);
                let close = Rect {
                    x: popup.x + popup.w - close_w - 24,
                    y: popup.y + popup.h - close_h - 24,
                    w: close_w,
                    h: close_h,
                };
                canvas.fill_rect(close, palette.info_btn);
                canvas.draw_phrase(atlas, "CLOSE", close);
            }
        }

        ndk_sys::ANativeWindow_unlockAndPost(ptr);
    }
}

#[cfg(target_os = "android")]
fn handle_input(app: &AndroidApp, game: &mut Game) {
    let Ok(mut events) = app.input_events_iter() else {
        return;
    };
    while events.next(|event| {
        if let InputEvent::MotionEvent(motion) = event {
            if motion.action() == MotionAction::Up && motion.pointer_count() > 0 {
                let pointer = motion.pointer_at_index(0);
                if let Some((width, height)) = app.native_window().map(|window| unsafe {
                    let ptr = window.ptr().as_ptr() as *mut ndk_sys::ANativeWindow;
                    (
                        ndk_sys::ANativeWindow_getWidth(ptr),
                        ndk_sys::ANativeWindow_getHeight(ptr),
                    )
                }) {
                    let x = pointer.x() as i32;
                    let y = pointer.y() as i32;
                    let pad = (width / 16).max(20);
                    let hud_h = (height / 10).max(96);
                    let theme_w = (width / 5).clamp(140, 220);
                    let theme_rect = Rect {
                        x: width - pad - theme_w,
                        y: pad,
                        w: theme_w,
                        h: (hud_h - pad * 2).max(18),
                    };

                    if game.popup.is_some() {
                        game.popup = None;
                    } else {
                        if theme_rect.contains(x, y) {
                            game.toggle_theme();
                        } else {
                            let prompt_rect = Rect {
                                x: pad,
                                y: hud_h + pad,
                                w: width - pad * 2,
                                h: (height as f32 * 0.24) as i32,
                            };
                            if prompt_rect.contains(x, y) {
                                if let Some(info) = lookup_word(game.current().korean) {
                                    game.popup = Some(info);
                                }
                            } else if let Some(choice) = tile_rects(width, height)
                                .iter()
                                .position(|rect| rect.contains(x, y))
                            {
                                let rect = tile_rects(width, height)[choice];
                                let info_size = (rect.h / 5).clamp(48, 84);
                                let info_rect = Rect {
                                    x: rect.x + rect.w - info_size - 12,
                                    y: rect.y + 12,
                                    w: info_size,
                                    h: info_size,
                                };
                                if info_rect.contains(x, y) {
                                    if let Some(info) = lookup_word(game.current().choices[choice])
                                    {
                                        game.popup = Some(info);
                                    }
                                } else {
                                    game.submit_choice(choice);
                                }
                            }
                        }
                    }
                }
            }
            InputStatus::Handled
        } else {
            InputStatus::Unhandled
        }
    }) {}
}

#[no_mangle]
#[cfg(target_os = "android")]
fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    let atlas = AtlasView::parse(ATLAS_BIN);
    if let Some(atlas) = &atlas {
        debug_assert!(BANK.iter().all(|prompt| {
            prompt
                .choices
                .iter()
                .all(|choice| atlas.find(choice).is_some())
                && atlas.find(prompt.korean).is_some()
        }));
    } else {
        log::error!("failed to parse the generated Hangul atlas");
    }

    let mut game = Game::new();
    let mut running = true;
    while running {
        app.poll_events(Some(Duration::from_millis(16)), |event| {
            if let PollEvent::Main(main_event) = event {
                match main_event {
                    MainEvent::InputAvailable => handle_input(&app, &mut game),
                    MainEvent::Destroy => running = false,
                    _ => {}
                }
            }
        });
        if running {
            render_frame(&app, &game, atlas.as_ref());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Game;

    #[test]
    fn each_level_requires_two_consecutive_correct_answers_to_advance() {
        let mut game = Game::new();

        game.submit_choice(0);
        assert_eq!(game.level, 1);
        game.submit_choice(1);
        assert_eq!(game.level, 2);

        game.submit_choice(1);
        assert_eq!(game.level, 2);
        game.submit_choice(0);
        assert_eq!(game.level, 3);
    }

    #[test]
    fn incorrect_answer_resets_progress_toward_next_level() {
        let mut game = Game::new();

        game.submit_choice(0);
        game.submit_choice(0);
        assert_eq!(game.level, 1);
        assert_eq!(game.streak, 0);

        game.submit_choice(1);
        assert_eq!(game.level, 1);
    }
}
