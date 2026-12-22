pub mod atlas;
pub mod data;
pub mod game;
pub mod layout;
pub mod render;

#[cfg(target_os = "android")]
mod android_app {
    use crate::atlas::GlyphAtlas;
    use crate::game::Game;
    use crate::layout::hit_test;
    use crate::render::{render_game, Surface};
    use android_activity::input::{InputEvent, MotionAction};
    use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
    use std::fs;
    use std::path::PathBuf;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    const GLYPH_ATLAS_BIN: &[u8] = include_bytes!("glyph_atlas.bin");
    const SAVE_FILE_NAME: &str = "progress.ini";

    fn save_path(app: &AndroidApp) -> Option<PathBuf> {
        app.internal_data_path().map(|dir| dir.join(SAVE_FILE_NAME))
    }

    fn load_progress(app: &AndroidApp, game: &mut Game) {
        let Some(path) = save_path(app) else {
            return;
        };
        if let Ok(raw) = fs::read_to_string(path) {
            game.load_state(&raw);
        }
    }

    fn persist_progress(app: &AndroidApp, game: &mut Game) {
        if !game.dirty_save {
            return;
        }
        let Some(path) = save_path(app) else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if fs::write(&path, game.serialize_state()).is_ok() {
            game.dirty_save = false;
        } else {
            log::warn!("failed to write save file to {}", path.display());
        }
    }

    fn window_size(app: &AndroidApp) -> Option<(i32, i32)> {
        app.native_window().and_then(|win| unsafe {
            let ptr = win.ptr().as_ptr() as *mut ndk_sys::ANativeWindow;
            let w = ndk_sys::ANativeWindow_getWidth(ptr);
            let h = ndk_sys::ANativeWindow_getHeight(ptr);
            if w > 0 && h > 0 {
                Some((w, h))
            } else {
                None
            }
        })
    }

    fn render_frame(
        app: &AndroidApp,
        game: &Game,
        atlas: &GlyphAtlas<'_>,
        configured_size: &mut Option<(i32, i32)>,
    ) {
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
            if *configured_size != Some((width, height)) {
                let rc = ndk_sys::ANativeWindow_setBuffersGeometry(
                    ptr,
                    width,
                    height,
                    ndk_sys::ANativeWindow_LegacyFormat::WINDOW_FORMAT_RGBA_8888.0 as i32,
                );
                if rc != 0 {
                    log::warn!("ANativeWindow_setBuffersGeometry returned {rc}");
                }
                *configured_size = Some((width, height));
            }

            let mut buffer = std::mem::zeroed::<ndk_sys::ANativeWindow_Buffer>();
            let mut bounds = ndk_sys::ARect {
                left: 0,
                top: 0,
                right: width,
                bottom: height,
            };
            if ndk_sys::ANativeWindow_lock(ptr, &mut buffer, &mut bounds) != 0
                || buffer.bits.is_null()
            {
                return;
            }

            if buffer.width > 0 && buffer.height > 0 && buffer.stride >= buffer.width {
                if let (Ok(stride), Ok(bh)) = (
                    usize::try_from(buffer.stride),
                    usize::try_from(buffer.height),
                ) {
                    if let Some(len) = stride.checked_mul(bh) {
                        let pixels = std::slice::from_raw_parts_mut(buffer.bits as *mut u32, len);
                        let mut surface = Surface {
                            pixels,
                            width: buffer.width,
                            height: buffer.height,
                            stride: buffer.stride,
                        };
                        render_game(&mut surface, game, atlas);
                    }
                }
            }

            let _ = ndk_sys::ANativeWindow_unlockAndPost(ptr);
        }
    }

    fn handle_input(app: &AndroidApp, game: &mut Game) -> bool {
        let mut dirty = false;
        let Ok(mut events) = app.input_events_iter() else {
            return false;
        };
        let dims = window_size(app);

        while events.next(|event| {
            if let InputEvent::MotionEvent(motion) = event {
                if let Some((width, height)) = dims {
                    if motion.pointer_count() > 0 {
                        let pointer = motion.pointer_at_index(0);
                        let x = pointer.x() as i32;
                        let y = pointer.y() as i32;
                        match motion.action() {
                            MotionAction::Down => {
                                let target = hit_test(game, width, height, x, y);
                                if game.pressed != target {
                                    game.pressed = target;
                                    dirty = true;
                                }
                            }
                            MotionAction::Move => {
                                let target = hit_test(game, width, height, x, y);
                                if game.pressed.is_some() && game.pressed != target {
                                    game.pressed = None;
                                    dirty = true;
                                }
                            }
                            MotionAction::Cancel => {
                                if game.pressed.take().is_some() {
                                    dirty = true;
                                }
                            }
                            MotionAction::Up => {
                                let up_target = hit_test(game, width, height, x, y);
                                let was_pressed = game.pressed.take();
                                if let Some(target) = up_target {
                                    if was_pressed.is_none() || was_pressed == Some(target) {
                                        game.handle_target(target);
                                    }
                                }
                                dirty = true;
                            }
                            _ => {}
                        }
                    }
                }
                InputStatus::Handled
            } else {
                InputStatus::Unhandled
            }
        }) {}

        dirty
    }

    #[no_mangle]
    fn android_main(app: AndroidApp) {
        android_logger::init_once(
            android_logger::Config::default().with_max_level(log::LevelFilter::Info),
        );

        let Some(atlas) = GlyphAtlas::parse(GLYPH_ATLAS_BIN) else {
            log::error!("failed to parse embedded glyph_atlas.bin");
            return;
        };

        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0xA5A5_5A5A_1234_5678);
        let mut game = Game::new(seed);
        load_progress(&app, &mut game);

        let mut running = true;
        let mut has_window = app.native_window().is_some();
        let mut focused = true;
        let mut paused = false;
        let mut dirty = true;
        let mut configured_size: Option<(i32, i32)> = None;
        let mut last_tick = Instant::now();

        while running {
            let timeout = if paused || !has_window || !focused {
                None
            } else {
                game.next_deadline_ms()
                    .map(|ms| Duration::from_millis(u64::from(ms)))
            };

            app.poll_events(timeout, |event| {
                if let PollEvent::Main(main_event) = event {
                    match main_event {
                        MainEvent::InputAvailable => {
                            if handle_input(&app, &mut game) {
                                dirty = true;
                            }
                        }
                        MainEvent::InitWindow { .. } => {
                            has_window = true;
                            configured_size = None;
                            dirty = true;
                        }
                        MainEvent::TerminateWindow { .. } => {
                            has_window = false;
                            configured_size = None;
                        }
                        MainEvent::WindowResized { .. }
                        | MainEvent::ContentRectChanged { .. }
                        | MainEvent::InsetsChanged { .. }
                        | MainEvent::ConfigChanged { .. } => {
                            configured_size = None;
                            dirty = true;
                        }
                        MainEvent::RedrawNeeded { .. } => {
                            dirty = true;
                        }
                        MainEvent::GainedFocus => {
                            focused = true;
                            dirty = true;
                        }
                        MainEvent::LostFocus => {
                            focused = false;
                        }
                        MainEvent::Pause => {
                            paused = true;
                            persist_progress(&app, &mut game);
                        }
                        MainEvent::Resume { .. } => {
                            paused = false;
                            last_tick = Instant::now();
                            dirty = true;
                        }
                        MainEvent::SaveState { .. } => {
                            persist_progress(&app, &mut game);
                        }
                        MainEvent::Destroy => {
                            persist_progress(&app, &mut game);
                            running = false;
                        }
                        _ => {}
                    }
                }
            });

            if !running {
                break;
            }

            let now = Instant::now();
            let dt_ms = now
                .saturating_duration_since(last_tick)
                .as_millis()
                .min(u32::MAX as u128) as u32;
            last_tick = now;

            if !paused && game.tick(dt_ms) {
                dirty = true;
            }
            if game.dirty_save {
                persist_progress(&app, &mut game);
            }

            if dirty && has_window && !paused {
                render_frame(&app, &game, &atlas, &mut configured_size);
                dirty = false;
            }
        }
    }
}
