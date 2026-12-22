use crate::game::{Game, HitTarget, Screen, STUDY_PAGE_SIZE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(self) -> i32 {
        self.x + self.w
    }

    pub fn bottom(self) -> i32 {
        self.y + self.h
    }

    pub fn contains(self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.right() && py >= self.y && py < self.bottom()
    }

    pub fn overlaps(self, other: Rect) -> bool {
        self.x < other.right()
            && self.right() > other.x
            && self.y < other.bottom()
            && self.bottom() > other.y
    }

    pub fn inset(self, dx: i32, dy: i32) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
            w: (self.w - dx * 2).max(0),
            h: (self.h - dy * 2).max(0),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TitleLayout {
    pub theme_btn: Rect,
    pub hero_card: Rect,
    pub stats_row: Rect,
    pub mode_en_ko: Rect,
    pub mode_ko_en: Rect,
    pub level_pills: [Rect; 3],
    pub play_btn: Rect,
    pub study_btn: Rect,
}

#[derive(Clone, Copy, Debug)]
pub struct PlayLayout {
    pub hud_bar: Rect,
    pub back_btn: Rect,
    pub level_badge: Rect,
    pub score_box: Rect,
    pub lives_box: Rect,
    pub theme_btn: Rect,
    pub progress_bar: Rect,
    pub prompt_card: Rect,
    pub hint_btn: Rect,
    pub tiles: [Rect; 3],
    pub tile_info: [Rect; 3],
    pub feedback_bar: Rect,
    pub feedback_next: Rect,
    pub banner_rect: Rect,
}

#[derive(Clone, Copy, Debug)]
pub struct StudyLayout {
    pub hud_bar: Rect,
    pub back_btn: Rect,
    pub title_box: Rect,
    pub theme_btn: Rect,
    pub level_tabs: [Rect; 3],
    pub rows: [Rect; STUDY_PAGE_SIZE],
    pub prev_btn: Rect,
    pub page_label: Rect,
    pub next_btn: Rect,
}

#[derive(Clone, Copy, Debug)]
pub struct PopupLayout {
    pub screen: Rect,
    pub card: Rect,
    pub close_btn: Rect,
}

#[derive(Clone, Copy, Debug)]
pub struct SummaryLayout {
    pub card: Rect,
    pub stat_boxes: [Rect; 3],
    pub primary_btn: Rect,
    pub home_btn: Rect,
}

pub fn content_column(width: i32, pad: i32) -> (i32, i32) {
    let max_w = 880;
    let cw = (width - pad * 2).clamp(240, max_w);
    let cx = (width - cw) / 2;
    (cx, cw)
}

pub fn pad_for(width: i32, height: i32) -> i32 {
    (width.min(height) / 24).clamp(16, 44)
}

pub fn title_layout(width: i32, height: i32) -> TitleLayout {
    let pad = pad_for(width, height);
    let (cx, cw) = content_column(width, pad);
    let gap = (height / 54).clamp(12, 24);
    let top = (height / 36).clamp(16, 36);

    let btn_sz = (width.min(height) / 10).clamp(56, 88);
    let theme_btn = Rect::new(cx + cw - btn_sz, top, btn_sz, btn_sz);

    let avail_y = theme_btn.bottom() + gap;
    let avail_h = (height - avail_y - pad).max(400);

    let hero_h = (avail_h * 27 / 100).clamp(150, 320);
    let stats_h = (avail_h * 11 / 100).clamp(64, 118);
    let mode_h = (avail_h * 9 / 100).clamp(54, 96);
    let level_h = (avail_h * 14 / 100).clamp(84, 148);
    let play_h = (avail_h * 11 / 100).clamp(66, 118);
    let study_h = (avail_h * 9 / 100).clamp(54, 96);

    let hero_card = Rect::new(cx, avail_y, cw, hero_h);
    let stats_row = Rect::new(cx, hero_card.bottom() + gap, cw, stats_h);

    let mode_y = stats_row.bottom() + gap;
    let half_gap = (gap * 2 / 3).max(10);
    let mode_w = (cw - half_gap) / 2;
    let mode_en_ko = Rect::new(cx, mode_y, mode_w, mode_h);
    let mode_ko_en = Rect::new(cx + cw - mode_w, mode_y, mode_w, mode_h);

    let level_y = mode_en_ko.bottom() + gap;
    let pill_w = (cw - half_gap * 2) / 3;
    let level_pills = [
        Rect::new(cx, level_y, pill_w, level_h),
        Rect::new(cx + pill_w + half_gap, level_y, pill_w, level_h),
        Rect::new(
            cx + (pill_w + half_gap) * 2,
            level_y,
            cw - (pill_w + half_gap) * 2,
            level_h,
        ),
    ];

    let play_y = level_pills[0].bottom() + gap + gap / 2;
    let play_btn = Rect::new(cx, play_y, cw, play_h);
    let study_btn = Rect::new(cx, play_btn.bottom() + half_gap, cw, study_h);

    TitleLayout {
        theme_btn,
        hero_card,
        stats_row,
        mode_en_ko,
        mode_ko_en,
        level_pills,
        play_btn,
        study_btn,
    }
}

pub fn play_layout(width: i32, height: i32) -> PlayLayout {
    let pad = pad_for(width, height);
    let (cx, cw) = content_column(width, pad);
    let gap = (height / 64).clamp(10, 22);

    let hud_h = (height / 13).clamp(76, 124);
    let hud_bar = Rect::new(0, 0, width, hud_h);
    let inner_pad = (hud_h / 7).clamp(8, 16);
    let ctrl_h = (hud_h - inner_pad * 2).max(48);
    let ctrl_y = inner_pad;
    let icon_w = ctrl_h;
    let item_gap = (pad / 2).clamp(8, 16);

    let back_btn = Rect::new(cx, ctrl_y, icon_w, ctrl_h);
    let theme_btn = Rect::new(cx + cw - icon_w, ctrl_y, icon_w, ctrl_h);

    let level_w = (cw * 15 / 100).clamp(76, 132);
    let level_badge = Rect::new(back_btn.right() + item_gap, ctrl_y, level_w, ctrl_h);

    let lives_w = (cw * 21 / 100).clamp(96, 180);
    let lives_box = Rect::new(theme_btn.x - item_gap - lives_w, ctrl_y, lives_w, ctrl_h);

    let score_x = level_badge.right() + item_gap;
    let score_w = (lives_box.x - item_gap - score_x).max(60);
    let score_box = Rect::new(score_x, ctrl_y, score_w, ctrl_h);

    let progress_h = (height / 130).clamp(10, 16);
    let progress_bar = Rect::new(cx, hud_bar.bottom() + gap / 2, cw, progress_h);

    let banner_h = (height / 24).clamp(40, 62);
    let banner_rect = Rect::new(cx, progress_bar.bottom() + 4, cw, banner_h);

    let footer_h = (height / 11).clamp(92, 148);
    let footer_y = height - pad - footer_h;
    let feedback_bar = Rect::new(cx, footer_y, cw, footer_h);
    let next_w = (cw * 28 / 100).clamp(124, 210);
    let next_h = (footer_h - 24).clamp(52, 92);
    let feedback_next = Rect::new(
        feedback_bar.right() - next_w - 14,
        feedback_bar.y + (feedback_bar.h - next_h) / 2,
        next_w,
        next_h,
    );

    let body_top = progress_bar.bottom() + gap;
    let body_bottom = feedback_bar.y - gap;
    let body_h = (body_bottom - body_top).max(320);

    let prompt_h = (body_h * 35 / 100).clamp(150, 360);
    let prompt_card = Rect::new(cx, body_top, cw, prompt_h);

    let hint_w = (cw * 24 / 100).clamp(108, 190);
    let hint_h = (prompt_h / 4).clamp(44, 64);
    let hint_btn = Rect::new(
        prompt_card.right() - hint_w - 16,
        prompt_card.y + 14,
        hint_w,
        hint_h,
    );

    let tiles_top = prompt_card.bottom() + gap;
    let tiles_avail = (body_bottom - tiles_top).max(180);
    let tile_gap = (gap * 9 / 10).clamp(12, 22);
    let tile_h = ((tiles_avail - tile_gap * 2) / 3).max(76);
    let tiles = [
        Rect::new(cx, tiles_top, cw, tile_h),
        Rect::new(cx, tiles_top + tile_h + tile_gap, cw, tile_h),
        Rect::new(cx, tiles_top + (tile_h + tile_gap) * 2, cw, tile_h),
    ];

    let info_size = (tile_h * 46 / 100).clamp(48, 76);
    let info_margin = (tile_h / 10).clamp(10, 18);
    let tile_info = tiles.map(|t| {
        Rect::new(
            t.right() - info_size - info_margin,
            t.y + (t.h - info_size) / 2,
            info_size,
            info_size,
        )
    });

    PlayLayout {
        hud_bar,
        back_btn,
        level_badge,
        score_box,
        lives_box,
        theme_btn,
        progress_bar,
        prompt_card,
        hint_btn,
        tiles,
        tile_info,
        feedback_bar,
        feedback_next,
        banner_rect,
    }
}

pub fn study_layout(width: i32, height: i32) -> StudyLayout {
    let pad = pad_for(width, height);
    let (cx, cw) = content_column(width, pad);
    let gap = (height / 64).clamp(10, 20);

    let hud_h = (height / 13).clamp(76, 124);
    let hud_bar = Rect::new(0, 0, width, hud_h);
    let inner_pad = (hud_h / 7).clamp(8, 16);
    let ctrl_h = (hud_h - inner_pad * 2).max(48);
    let item_gap = (pad / 2).clamp(8, 16);

    let back_btn = Rect::new(cx, inner_pad, ctrl_h, ctrl_h);
    let theme_btn = Rect::new(cx + cw - ctrl_h, inner_pad, ctrl_h, ctrl_h);
    let title_box = Rect::new(
        back_btn.right() + item_gap,
        inner_pad,
        (theme_btn.x - item_gap - (back_btn.right() + item_gap)).max(80),
        ctrl_h,
    );

    let tab_h = (height / 16).clamp(52, 82);
    let tab_y = hud_bar.bottom() + gap;
    let tab_gap = (gap * 2 / 3).max(8);
    let tab_w = (cw - tab_gap * 2) / 3;
    let level_tabs = [
        Rect::new(cx, tab_y, tab_w, tab_h),
        Rect::new(cx + tab_w + tab_gap, tab_y, tab_w, tab_h),
        Rect::new(
            cx + (tab_w + tab_gap) * 2,
            tab_y,
            cw - (tab_w + tab_gap) * 2,
            tab_h,
        ),
    ];

    let pager_h = (height / 14).clamp(60, 92);
    let pager_y = height - pad - pager_h;
    let pager_btn_w = (cw * 28 / 100).clamp(120, 220);
    let prev_btn = Rect::new(cx, pager_y, pager_btn_w, pager_h);
    let next_btn = Rect::new(cx + cw - pager_btn_w, pager_y, pager_btn_w, pager_h);
    let page_label = Rect::new(
        prev_btn.right() + tab_gap,
        pager_y,
        (next_btn.x - tab_gap - (prev_btn.right() + tab_gap)).max(60),
        pager_h,
    );

    let list_top = level_tabs[0].bottom() + gap;
    let list_avail = (pager_y - gap - list_top).max(240);
    let row_gap = (gap * 3 / 4).clamp(10, 18);
    let row_h =
        ((list_avail - row_gap * (STUDY_PAGE_SIZE as i32 - 1)) / STUDY_PAGE_SIZE as i32).max(54);
    let rows =
        std::array::from_fn(|i| Rect::new(cx, list_top + i as i32 * (row_h + row_gap), cw, row_h));

    StudyLayout {
        hud_bar,
        back_btn,
        title_box,
        theme_btn,
        level_tabs,
        rows,
        prev_btn,
        page_label,
        next_btn,
    }
}

pub fn popup_layout(width: i32, height: i32) -> PopupLayout {
    let pad = pad_for(width, height);
    let max_w = (width - pad * 2).clamp(260, 820);
    let max_h = (height * 58 / 100).clamp(380, 740);
    let card = Rect::new((width - max_w) / 2, (height - max_h) / 2, max_w, max_h);
    let close_w = (card.w * 34 / 100).clamp(140, 240);
    let close_h = (card.h / 7).clamp(58, 88);
    let close_btn = Rect::new(
        card.x + (card.w - close_w) / 2,
        card.bottom() - close_h - 28,
        close_w,
        close_h,
    );
    PopupLayout {
        screen: Rect::new(0, 0, width, height),
        card,
        close_btn,
    }
}

pub fn summary_layout(width: i32, height: i32) -> SummaryLayout {
    let pad = pad_for(width, height);
    let (cx, cw) = content_column(width, pad);
    let card_h = (height * 66 / 100).clamp(440, 860);
    let card = Rect::new(cx, (height - card_h) / 2, cw, card_h);
    let inner = card.inset(28, 28);
    let gap = 16;

    let stat_h = (card.h * 20 / 100).clamp(96, 150);
    let stat_y = card.y + card.h * 34 / 100;
    let stat_w = (inner.w - gap * 2) / 3;
    let stat_boxes = [
        Rect::new(inner.x, stat_y, stat_w, stat_h),
        Rect::new(inner.x + stat_w + gap, stat_y, stat_w, stat_h),
        Rect::new(
            inner.x + (stat_w + gap) * 2,
            stat_y,
            inner.w - (stat_w + gap) * 2,
            stat_h,
        ),
    ];

    let btn_h = (card.h * 13 / 100).clamp(64, 98);
    let home_btn = Rect::new(inner.x, inner.bottom() - btn_h, inner.w, btn_h);
    let primary_btn = Rect::new(inner.x, home_btn.y - gap - btn_h, inner.w, btn_h);

    SummaryLayout {
        card,
        stat_boxes,
        primary_btn,
        home_btn,
    }
}

pub fn hit_test(game: &Game, width: i32, height: i32, px: i32, py: i32) -> Option<HitTarget> {
    if game.popup.is_some() {
        let p = popup_layout(width, height);
        if p.close_btn.contains(px, py) {
            return Some(HitTarget::PopupClose);
        }
        if p.card.contains(px, py) {
            return Some(HitTarget::PopupCard);
        }
        return Some(HitTarget::PopupBackdrop);
    }

    match game.screen {
        Screen::Title => {
            let l = title_layout(width, height);
            if l.theme_btn.contains(px, py) {
                Some(HitTarget::ThemeToggle)
            } else if l.mode_en_ko.contains(px, py) {
                Some(HitTarget::ModeEnToKo)
            } else if l.mode_ko_en.contains(px, py) {
                Some(HitTarget::ModeKoToEn)
            } else if let Some(i) = l.level_pills.iter().position(|r| r.contains(px, py)) {
                Some(HitTarget::SelectLevel(i as u8 + 1))
            } else if l.play_btn.contains(px, py) {
                Some(HitTarget::StartPlay)
            } else if l.study_btn.contains(px, py) {
                Some(HitTarget::OpenStudy)
            } else {
                None
            }
        }
        Screen::Playing => {
            let l = play_layout(width, height);
            if l.back_btn.contains(px, py) {
                return Some(HitTarget::BackHome);
            }
            if l.theme_btn.contains(px, py) {
                return Some(HitTarget::ThemeToggle);
            }
            if game.feedback.is_some() && l.feedback_bar.contains(px, py) {
                return Some(HitTarget::FeedbackNext);
            }
            if l.hint_btn.contains(px, py) || l.prompt_card.contains(px, py) {
                return Some(HitTarget::HintToggle);
            }
            for i in 0..3 {
                if l.tile_info[i].contains(px, py) {
                    return Some(HitTarget::ChoiceInfo(i));
                }
                if l.tiles[i].contains(px, py) {
                    return Some(HitTarget::Choice(i));
                }
            }
            None
        }
        Screen::Study => {
            let l = study_layout(width, height);
            if l.back_btn.contains(px, py) {
                return Some(HitTarget::BackHome);
            }
            if l.theme_btn.contains(px, py) {
                return Some(HitTarget::ThemeToggle);
            }
            if let Some(i) = l.level_tabs.iter().position(|r| r.contains(px, py)) {
                return Some(HitTarget::StudyLevel(i as u8 + 1));
            }
            if l.prev_btn.contains(px, py) {
                return Some(HitTarget::StudyPrev);
            }
            if l.next_btn.contains(px, py) {
                return Some(HitTarget::StudyNext);
            }
            if let Some(i) = l.rows.iter().position(|r| r.contains(px, py)) {
                return Some(HitTarget::StudyRow(i));
            }
            None
        }
        Screen::Summary { .. } => {
            let l = summary_layout(width, height);
            if l.primary_btn.contains(px, py) {
                Some(HitTarget::SummaryPrimary)
            } else if l.home_btn.contains(px, py) {
                Some(HitTarget::SummaryHome)
            } else {
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_no_overlaps(rects: &[(&str, Rect)], ctx: &str) {
        for i in 0..rects.len() {
            for j in (i + 1)..rects.len() {
                assert!(
                    !rects[i].1.overlaps(rects[j].1),
                    "{ctx}: {} ({:?}) overlaps {} ({:?})",
                    rects[i].0,
                    rects[i].1,
                    rects[j].0,
                    rects[j].1
                );
            }
        }
    }

    #[test]
    fn hud_and_controls_never_overlap_across_phone_resolutions() {
        let sizes = [
            (720, 1280),
            (1080, 1920),
            (1080, 2400),
            (1440, 3088),
            (1280, 800),
        ];
        for (w, h) in sizes {
            let ctx = format!("{w}x{h}");
            let p = play_layout(w, h);
            assert_no_overlaps(
                &[
                    ("back_btn", p.back_btn),
                    ("level_badge", p.level_badge),
                    ("score_box", p.score_box),
                    ("lives_box", p.lives_box),
                    ("theme_btn", p.theme_btn),
                ],
                &format!("play hud {ctx}"),
            );
            assert_no_overlaps(
                &[
                    ("hud_bar", p.hud_bar),
                    ("progress_bar", p.progress_bar),
                    ("prompt_card", p.prompt_card),
                    ("tile0", p.tiles[0]),
                    ("tile1", p.tiles[1]),
                    ("tile2", p.tiles[2]),
                    ("feedback_bar", p.feedback_bar),
                ],
                &format!("play body {ctx}"),
            );
            for i in 0..3 {
                assert!(p.tiles[i].contains(p.tile_info[i].x, p.tile_info[i].y));
                assert!(
                    p.tiles[i].contains(p.tile_info[i].right() - 1, p.tile_info[i].bottom() - 1)
                );
            }

            let t = title_layout(w, h);
            assert_no_overlaps(
                &[
                    ("theme_btn", t.theme_btn),
                    ("hero_card", t.hero_card),
                    ("stats_row", t.stats_row),
                    ("mode_en_ko", t.mode_en_ko),
                    ("mode_ko_en", t.mode_ko_en),
                    ("lv1", t.level_pills[0]),
                    ("lv2", t.level_pills[1]),
                    ("lv3", t.level_pills[2]),
                    ("play_btn", t.play_btn),
                    ("study_btn", t.study_btn),
                ],
                &format!("title {ctx}"),
            );

            let s = study_layout(w, h);
            assert_no_overlaps(
                &[
                    ("back_btn", s.back_btn),
                    ("title_box", s.title_box),
                    ("theme_btn", s.theme_btn),
                ],
                &format!("study hud {ctx}"),
            );
            assert_no_overlaps(
                &[
                    ("prev", s.prev_btn),
                    ("page", s.page_label),
                    ("next", s.next_btn),
                ],
                &format!("study pager {ctx}"),
            );
        }
    }
}
