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
        }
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
const BG_DARK: u32 = rgba(18, 22, 33, 255);
#[cfg(target_os = "android")]
const HUD_BAR: u32 = rgba(30, 38, 56, 255);
#[cfg(target_os = "android")]
const CARD_PROMPT: u32 = rgba(42, 54, 78, 255);
#[cfg(target_os = "android")]
const TILE_IDLE: u32 = rgba(52, 66, 94, 255);
#[cfg(target_os = "android")]
const TILE_BORDER: u32 = rgba(120, 150, 205, 255);
#[cfg(target_os = "android")]
const TILE_OK: u32 = rgba(36, 158, 107, 255);
#[cfg(target_os = "android")]
const TILE_BAD: u32 = rgba(196, 62, 74, 255);
#[cfg(target_os = "android")]
const LIFE_ON: u32 = rgba(235, 94, 109, 255);
#[cfg(target_os = "android")]
const LIFE_OFF: u32 = rgba(70, 80, 100, 255);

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
        canvas.fill_rect(
            Rect {
                x: 0,
                y: 0,
                w: width,
                h: height,
            },
            BG_DARK,
        );

        let pad = (width / 16).max(20);
        let hud_h = (height / 10).max(96);
        canvas.fill_rect(
            Rect {
                x: 0,
                y: 0,
                w: width,
                h: hud_h,
            },
            HUD_BAR,
        );
        for level in 1..=3_u8 {
            let color = if level <= game.unlocked {
                TILE_OK
            } else {
                LIFE_OFF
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
                    LIFE_ON
                } else {
                    LIFE_OFF
                },
            );
        }

        let prompt_rect = Rect {
            x: pad,
            y: hud_h + pad,
            w: width - pad * 2,
            h: (height as f32 * 0.24) as i32,
        };
        canvas.fill_rect(prompt_rect, CARD_PROMPT);
        canvas.stroke_rect(prompt_rect, 3, TILE_BORDER);
        let prompt = game.current();
        if let Some(atlas) = atlas {
            canvas.draw_phrase(atlas, prompt.english, prompt_rect);
        }

        for (i, rect) in tile_rects(width, height).into_iter().enumerate() {
            let color = if game.last_picked == Some(i) {
                match game.flash {
                    Flash::Correct => TILE_OK,
                    Flash::Wrong => TILE_BAD,
                    Flash::None => TILE_IDLE,
                }
            } else {
                TILE_IDLE
            };
            canvas.fill_rect(rect, color);
            canvas.stroke_rect(rect, 3, TILE_BORDER);
            if let Some(atlas) = atlas {
                canvas.draw_phrase(atlas, prompt.choices[i], rect);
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
                    if let Some(choice) = tile_rects(width, height)
                        .iter()
                        .position(|rect| rect.contains(x, y))
                    {
                        game.submit_choice(choice);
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
