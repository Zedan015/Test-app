use crate::data::{
    level_phrase_indices, phrase_index_by_korean, Phrase, LEVEL_COUNT, PHRASES, UNLOCK_STREAK,
};

pub const MAX_LIVES: u8 = 3;
pub const STUDY_PAGE_SIZE: usize = 5;
pub const FEEDBACK_CORRECT_MS: u32 = 1200;
pub const FEEDBACK_WRONG_MS: u32 = 2200;
pub const LEVEL_UP_BANNER_MS: u32 = 2400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Dark,
    Light,
}

impl Theme {
    pub fn toggled(self) -> Self {
        match self {
            Theme::Dark => Theme::Light,
            Theme::Light => Theme::Dark,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
        }
    }

    pub fn parse_key(s: &str) -> Option<Self> {
        match s {
            "dark" => Some(Theme::Dark),
            "light" => Some(Theme::Light),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuizMode {
    EnToKo,
    KoToEn,
}

impl QuizMode {
    pub fn label(self) -> &'static str {
        match self {
            QuizMode::EnToKo => "EN -> KO",
            QuizMode::KoToEn => "KO -> EN",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            QuizMode::EnToKo => "en_to_ko",
            QuizMode::KoToEn => "ko_to_en",
        }
    }

    pub fn parse_key(s: &str) -> Option<Self> {
        match s {
            "en_to_ko" => Some(QuizMode::EnToKo),
            "ko_to_en" => Some(QuizMode::KoToEn),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Playing,
    Study,
    Summary { cleared: bool, all_cleared: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PopupInfo {
    pub phrase_idx: usize,
    pub hide_meaning: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Feedback {
    pub picked: usize,
    pub correct_choice: usize,
    pub is_correct: bool,
    pub points_delta: i32,
    pub leveled_up_to: Option<u8>,
    pub hint_used: bool,
    pub remaining_ms: u32,
    pub total_ms: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitTarget {
    ThemeToggle,
    BackHome,
    ModeEnToKo,
    ModeKoToEn,
    SelectLevel(u8),
    StartPlay,
    OpenStudy,
    HintToggle,
    Choice(usize),
    ChoiceInfo(usize),
    FeedbackNext,
    StudyLevel(u8),
    StudyRow(usize),
    StudyPrev,
    StudyNext,
    PopupClose,
    PopupBackdrop,
    PopupCard,
    SummaryPrimary,
    SummaryHome,
}

#[derive(Clone, Debug)]
struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    fn shuffle<T>(&mut self, slice: &mut [T]) {
        let len = slice.len();
        if len < 2 {
            return;
        }
        for i in (1..len).rev() {
            let j = (self.next_u64() as usize) % (i + 1);
            slice.swap(i, j);
        }
    }
}

pub struct Game {
    pub screen: Screen,
    pub theme: Theme,
    pub mode: QuizMode,
    pub level: u8,
    pub unlocked: u8,
    pub score: u32,
    pub best_score: u32,
    pub new_best: bool,
    pub streak: u32,
    pub max_streak: u32,
    pub best_streak: u32,
    pub lives: u8,
    pub round_order: Vec<usize>,
    pub round_pos: usize,
    pub choices: [usize; 3],
    pub correct_choice: usize,
    pub answered: u32,
    pub correct_count: u32,
    pub hint_used: bool,
    pub hint_visible: bool,
    pub feedback: Option<Feedback>,
    pub level_up_banner: Option<(u8, u32)>,
    pub popup: Option<PopupInfo>,
    pub study_level: u8,
    pub study_page: usize,
    pub pressed: Option<HitTarget>,
    pub dirty_save: bool,
    shuffle_enabled: bool,
    rng: Rng,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut game = Self {
            screen: Screen::Title,
            theme: Theme::Dark,
            mode: QuizMode::EnToKo,
            level: 1,
            unlocked: 1,
            score: 0,
            best_score: 0,
            new_best: false,
            streak: 0,
            max_streak: 0,
            best_streak: 0,
            lives: MAX_LIVES,
            round_order: Vec::new(),
            round_pos: 0,
            choices: [0, 1, 2],
            correct_choice: 0,
            answered: 0,
            correct_count: 0,
            hint_used: false,
            hint_visible: false,
            feedback: None,
            level_up_banner: None,
            popup: None,
            study_level: 1,
            study_page: 0,
            pressed: None,
            dirty_save: false,
            shuffle_enabled: true,
            rng: Rng::new(seed),
        };
        game.setup_round(1, true);
        game
    }

    #[cfg(test)]
    pub fn new_deterministic_for_test() -> Self {
        let mut game = Self::new(42);
        game.shuffle_enabled = false;
        game.setup_round(1, true);
        game.screen = Screen::Playing;
        game
    }

    pub fn start_level(&mut self, level: u8, reset_score: bool) {
        let clamped = level.clamp(1, self.unlocked.min(LEVEL_COUNT as u8));
        self.setup_round(clamped, reset_score);
        self.screen = Screen::Playing;
        self.popup = None;
        self.pressed = None;
    }

    fn setup_round(&mut self, level: u8, reset_score: bool) {
        self.level = level.clamp(1, LEVEL_COUNT as u8);
        if reset_score {
            self.score = 0;
            self.new_best = false;
            self.streak = 0;
            self.max_streak = 0;
            self.answered = 0;
            self.correct_count = 0;
        }
        self.lives = MAX_LIVES;
        self.round_order = level_phrase_indices(self.level);
        if self.shuffle_enabled {
            self.rng.shuffle(&mut self.round_order);
        }
        self.round_pos = 0;
        self.hint_used = false;
        self.hint_visible = false;
        self.feedback = None;
        self.level_up_banner = None;
        self.prepare_choices();
    }

    fn prepare_choices(&mut self) {
        let target_idx = self.current_phrase_idx();
        let phrase = &PHRASES[target_idx];
        let d0 = phrase_index_by_korean(phrase.distractors[0]).unwrap_or(0);
        let d1 = phrase_index_by_korean(phrase.distractors[1]).unwrap_or(1);
        let mut items = [target_idx, d0, d1];
        if self.shuffle_enabled {
            self.rng.shuffle(&mut items);
        }
        self.choices = items;
        self.correct_choice = items.iter().position(|&idx| idx == target_idx).unwrap_or(0);
    }

    pub fn current_phrase_idx(&self) -> usize {
        self.round_order
            .get(self.round_pos)
            .copied()
            .unwrap_or(0)
            .min(PHRASES.len().saturating_sub(1))
    }

    pub fn current_phrase(&self) -> &'static Phrase {
        &PHRASES[self.current_phrase_idx()]
    }

    pub fn accuracy_percent(&self) -> u32 {
        self.correct_count
            .saturating_mul(100)
            .saturating_add(self.answered / 2)
            .checked_div(self.answered)
            .unwrap_or(0)
    }

    pub fn toggle_theme(&mut self) {
        self.theme = self.theme.toggled();
        self.dirty_save = true;
    }

    pub fn set_mode(&mut self, mode: QuizMode) {
        if self.mode != mode {
            self.mode = mode;
            self.dirty_save = true;
        }
    }

    pub fn select_level(&mut self, level: u8) {
        if (1..=self.unlocked.min(LEVEL_COUNT as u8)).contains(&level) {
            self.level = level;
        }
    }

    pub fn toggle_hint(&mut self) {
        if self.screen != Screen::Playing || self.feedback.is_some() {
            return;
        }
        self.hint_visible = !self.hint_visible;
        if self.hint_visible {
            self.hint_used = true;
        }
    }

    pub fn open_choice_info(&mut self, choice_idx: usize) {
        if self.screen != Screen::Playing || choice_idx >= self.choices.len() {
            return;
        }
        let phrase_idx = self.choices[choice_idx];
        // Hide the direct meaning during unanswered questions so `?` teaches
        // pronunciation/formality without spoiling the quiz answer.
        let hide_meaning = self.feedback.is_none();
        self.popup = Some(PopupInfo {
            phrase_idx,
            hide_meaning,
        });
    }

    pub fn submit_choice(&mut self, choice_idx: usize) {
        if self.screen != Screen::Playing || self.feedback.is_some() || choice_idx >= 3 {
            return;
        }
        let is_correct = choice_idx == self.correct_choice;
        self.answered = self.answered.saturating_add(1);

        let mut points_delta: i32 = 0;
        let mut leveled_up_to = None;

        if is_correct {
            self.correct_count = self.correct_count.saturating_add(1);
            self.streak = self.streak.saturating_add(1);
            self.max_streak = self.max_streak.max(self.streak);
            if self.streak > self.best_streak {
                self.best_streak = self.streak;
                self.dirty_save = true;
            }
            let gain = if self.hint_used {
                75
            } else {
                100 + self.streak.min(5) * 15
            };
            self.score = self.score.saturating_add(gain);
            points_delta = gain as i32;
            if self.score > self.best_score {
                self.best_score = self.score;
                self.new_best = true;
                self.dirty_save = true;
            }
            if self.streak >= UNLOCK_STREAK
                && self.level == self.unlocked
                && (self.unlocked as usize) < LEVEL_COUNT
            {
                self.unlocked += 1;
                leveled_up_to = Some(self.unlocked);
                self.level_up_banner = Some((self.unlocked, LEVEL_UP_BANNER_MS));
                self.dirty_save = true;
            }
        } else {
            self.streak = 0;
            self.lives = self.lives.saturating_sub(1);
        }

        let duration = if is_correct {
            FEEDBACK_CORRECT_MS
        } else {
            FEEDBACK_WRONG_MS
        };
        self.feedback = Some(Feedback {
            picked: choice_idx,
            correct_choice: self.correct_choice,
            is_correct,
            points_delta,
            leveled_up_to,
            hint_used: self.hint_used,
            remaining_ms: duration,
            total_ms: duration,
        });
    }

    pub fn advance_after_feedback(&mut self) {
        if self.feedback.is_none() || self.screen != Screen::Playing {
            return;
        }
        self.feedback = None;
        self.hint_used = false;
        self.hint_visible = false;

        if self.lives == 0 {
            self.screen = Screen::Summary {
                cleared: false,
                all_cleared: false,
            };
            return;
        }

        if self.round_pos + 1 >= self.round_order.len() {
            if self.level == self.unlocked && (self.unlocked as usize) < LEVEL_COUNT {
                self.unlocked += 1;
                self.dirty_save = true;
            }
            self.screen = Screen::Summary {
                cleared: true,
                all_cleared: self.level as usize >= LEVEL_COUNT,
            };
            return;
        }

        self.round_pos += 1;
        self.prepare_choices();
    }

    pub fn study_phrases(&self) -> Vec<usize> {
        level_phrase_indices(self.study_level)
    }

    pub fn study_page_count(&self) -> usize {
        let count = self.study_phrases().len();
        count.div_ceil(STUDY_PAGE_SIZE).max(1)
    }

    pub fn handle_target(&mut self, target: HitTarget) {
        if self.popup.is_some() {
            match target {
                HitTarget::PopupClose | HitTarget::PopupBackdrop => {
                    self.popup = None;
                }
                _ => {}
            }
            return;
        }

        match target {
            HitTarget::ThemeToggle => self.toggle_theme(),
            HitTarget::BackHome | HitTarget::SummaryHome => {
                self.screen = Screen::Title;
                self.feedback = None;
                self.popup = None;
            }
            HitTarget::ModeEnToKo => self.set_mode(QuizMode::EnToKo),
            HitTarget::ModeKoToEn => self.set_mode(QuizMode::KoToEn),
            HitTarget::SelectLevel(lv) => self.select_level(lv),
            HitTarget::StartPlay => self.start_level(self.level, true),
            HitTarget::OpenStudy => {
                self.study_level = self.level;
                self.study_page = 0;
                self.screen = Screen::Study;
            }
            HitTarget::HintToggle => self.toggle_hint(),
            HitTarget::Choice(i) => {
                if self.feedback.is_some() {
                    self.advance_after_feedback();
                } else {
                    self.submit_choice(i);
                }
            }
            HitTarget::ChoiceInfo(i) => self.open_choice_info(i),
            HitTarget::FeedbackNext => self.advance_after_feedback(),
            HitTarget::StudyLevel(lv) => {
                self.study_level = lv.clamp(1, LEVEL_COUNT as u8);
                self.study_page = 0;
            }
            HitTarget::StudyRow(row) => {
                let items = self.study_phrases();
                let idx = self.study_page * STUDY_PAGE_SIZE + row;
                if let Some(&phrase_idx) = items.get(idx) {
                    self.popup = Some(PopupInfo {
                        phrase_idx,
                        hide_meaning: false,
                    });
                }
            }
            HitTarget::StudyPrev => {
                self.study_page = self.study_page.saturating_sub(1);
            }
            HitTarget::StudyNext => {
                let max_page = self.study_page_count().saturating_sub(1);
                if self.study_page < max_page {
                    self.study_page += 1;
                }
            }
            HitTarget::SummaryPrimary => {
                if let Screen::Summary {
                    cleared: true,
                    all_cleared: false,
                } = self.screen
                {
                    let next_lv = (self.level + 1).min(LEVEL_COUNT as u8);
                    self.start_level(next_lv, false);
                } else {
                    self.start_level(self.level, true);
                }
            }
            HitTarget::PopupClose | HitTarget::PopupBackdrop | HitTarget::PopupCard => {}
        }
    }

    pub fn tick(&mut self, dt_ms: u32) -> bool {
        if dt_ms == 0 {
            return false;
        }
        let mut changed = false;

        if let Some((_, ref mut banner_ms)) = self.level_up_banner {
            *banner_ms = banner_ms.saturating_sub(dt_ms);
            changed = true;
            if *banner_ms == 0 {
                self.level_up_banner = None;
            }
        }

        if let Some(ref mut fb) = self.feedback {
            fb.remaining_ms = fb.remaining_ms.saturating_sub(dt_ms);
            changed = true;
            if fb.remaining_ms == 0 {
                self.advance_after_feedback();
            }
        }

        changed
    }

    /// Returns the shortest active timer deadline in milliseconds, or `None` when completely idle.
    pub fn next_deadline_ms(&self) -> Option<u32> {
        let mut best: Option<u32> = None;
        if let Some(fb) = self.feedback {
            // Tick smoothly at ~30fps during feedback so the countdown bar animates.
            best = Some(fb.remaining_ms.clamp(1, 33));
        }
        if let Some((_, banner_ms)) = self.level_up_banner {
            let step = banner_ms.clamp(1, 50);
            best = Some(best.map_or(step, |cur| cur.min(step)));
        }
        best
    }

    pub fn serialize_state(&self) -> String {
        format!(
            "version=1\nbest_score={}\nbest_streak={}\nunlocked={}\ntheme={}\nmode={}\n",
            self.best_score,
            self.best_streak,
            self.unlocked.clamp(1, LEVEL_COUNT as u8),
            self.theme.as_str(),
            self.mode.as_str()
        )
    }

    pub fn load_state(&mut self, raw: &str) {
        for line in raw.lines() {
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            match key.trim() {
                "best_score" => {
                    if let Ok(v) = val.trim().parse::<u32>() {
                        self.best_score = v;
                    }
                }
                "best_streak" => {
                    if let Ok(v) = val.trim().parse::<u32>() {
                        self.best_streak = v;
                    }
                }
                "unlocked" => {
                    if let Ok(v) = val.trim().parse::<u8>() {
                        self.unlocked = v.clamp(1, LEVEL_COUNT as u8);
                    }
                }
                "theme" => {
                    if let Some(t) = Theme::parse_key(val.trim()) {
                        self.theme = t;
                    }
                }
                "mode" => {
                    if let Some(m) = QuizMode::parse_key(val.trim()) {
                        self.mode = m;
                    }
                }
                _ => {}
            }
        }
        self.level = self.level.min(self.unlocked);
        self.dirty_save = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streak_of_two_unlocks_next_level_and_wrong_resets_streak() {
        let mut game = Game::new_deterministic_for_test();
        assert_eq!(game.unlocked, 1);

        game.submit_choice(game.correct_choice);
        assert_eq!(game.streak, 1);
        assert_eq!(game.unlocked, 1);
        assert!(game.feedback.is_some());
        game.advance_after_feedback();

        game.submit_choice(game.correct_choice);
        assert_eq!(game.streak, 2);
        assert_eq!(game.unlocked, 2);
        assert_eq!(game.feedback.unwrap().leveled_up_to, Some(2));
        game.advance_after_feedback();

        let wrong = (game.correct_choice + 1) % 3;
        game.submit_choice(wrong);
        assert_eq!(game.streak, 0);
        assert_eq!(game.lives, 2);
    }

    #[test]
    fn losing_all_lives_triggers_game_over_and_restart_resets() {
        let mut game = Game::new_deterministic_for_test();
        for expected_lives in [2, 1, 0] {
            let wrong = (game.correct_choice + 1) % 3;
            game.submit_choice(wrong);
            assert_eq!(game.lives, expected_lives);
            game.advance_after_feedback();
        }
        assert_eq!(
            game.screen,
            Screen::Summary {
                cleared: false,
                all_cleared: false
            }
        );

        game.handle_target(HitTarget::SummaryPrimary);
        assert_eq!(game.screen, Screen::Playing);
        assert_eq!(game.lives, MAX_LIVES);
        assert_eq!(game.score, 0);
        assert_eq!(game.round_pos, 0);
    }

    #[test]
    fn completing_all_ten_questions_clears_stage_and_unlocks_next() {
        let mut game = Game::new_deterministic_for_test();
        for _ in 0..10 {
            game.submit_choice(game.correct_choice);
            assert!(game.feedback.unwrap().is_correct);
            game.advance_after_feedback();
        }
        assert_eq!(
            game.screen,
            Screen::Summary {
                cleared: true,
                all_cleared: false
            }
        );
        assert_eq!(game.accuracy_percent(), 100);
        assert!(game.best_score > 0);
        assert_eq!(game.unlocked, 2);

        game.handle_target(HitTarget::SummaryPrimary);
        assert_eq!(game.screen, Screen::Playing);
        assert_eq!(game.level, 2);
        assert!(game.score > 0, "score should carry across next level");
    }

    #[test]
    fn hint_reduces_bonus_and_popup_hides_meaning_before_answering() {
        let mut game = Game::new_deterministic_for_test();
        game.open_choice_info(0);
        assert!(game.popup.unwrap().hide_meaning);
        game.handle_target(HitTarget::PopupClose);
        assert!(game.popup.is_none());

        game.toggle_hint();
        assert!(game.hint_visible);
        assert!(game.hint_used);
        game.submit_choice(game.correct_choice);
        assert_eq!(game.feedback.unwrap().points_delta, 75);

        game.open_choice_info(0);
        assert!(!game.popup.unwrap().hide_meaning);
    }

    #[test]
    fn state_persistence_round_trips_and_clamps_invalid_values() {
        let mut game = Game::new(7);
        game.best_score = 1240;
        game.best_streak = 8;
        game.unlocked = 3;
        game.theme = Theme::Light;
        game.mode = QuizMode::KoToEn;
        let saved = game.serialize_state();

        let mut loaded = Game::new(9);
        loaded.load_state(&saved);
        assert_eq!(loaded.best_score, 1240);
        assert_eq!(loaded.best_streak, 8);
        assert_eq!(loaded.unlocked, 3);
        assert_eq!(loaded.theme, Theme::Light);
        assert_eq!(loaded.mode, QuizMode::KoToEn);

        loaded.load_state("unlocked=99\nbest_score=oops\ntheme=rainbow\n");
        assert_eq!(loaded.unlocked, 3);
        assert_eq!(loaded.best_score, 1240);
        assert_eq!(loaded.theme, Theme::Light);
    }

    #[test]
    fn tick_advances_feedback_timer_and_returns_idle_when_done() {
        let mut game = Game::new_deterministic_for_test();
        assert_eq!(game.next_deadline_ms(), None);

        game.submit_choice(game.correct_choice);
        assert!(game.next_deadline_ms().is_some());
        assert!(game.tick(500));
        assert!(game.feedback.is_some());
        assert!(game.tick(1000));
        assert!(game.feedback.is_none());
        assert_eq!(game.round_pos, 1);
        assert_eq!(game.next_deadline_ms(), None);
    }
}
