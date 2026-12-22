#[derive(Clone, Copy, Debug)]
pub struct LevelMeta {
    pub level: u8,
    pub title: &'static str,
    pub subtitle: &'static str,
}

pub const LEVEL_COUNT: usize = 3;
pub const UNLOCK_STREAK: u32 = 2;

pub const LEVEL_META: [LevelMeta; LEVEL_COUNT] = [
    LevelMeta {
        level: 1,
        title: "Essentials",
        subtitle: "Greetings & everyday replies",
    },
    LevelMeta {
        level: 2,
        title: "Cafe & Shop",
        subtitle: "Ordering, prices & payment",
    },
    LevelMeta {
        level: 3,
        title: "Food & Out",
        subtitle: "Meals, directions & daily life",
    },
];

#[derive(Clone, Copy, Debug)]
pub struct Phrase {
    pub level: u8,
    pub korean: &'static str,
    pub english: &'static str,
    pub pronunciation: &'static str,
    pub formality: &'static str,
    pub category: &'static str,
    pub usage: &'static str,
    pub distractors: [&'static str; 2],
}

pub const PHRASES: &[Phrase] = &[
    // Level 1: Essentials (10 phrases)
    Phrase {
        level: 1,
        korean: "안녕하세요",
        english: "Hello (polite)",
        pronunciation: "an-nyeong-ha-se-yo",
        formality: "Polite (-요)",
        category: "Greeting",
        usage: "Standard greeting for almost any situation.",
        distractors: ["감사합니다", "죄송합니다"],
    },
    Phrase {
        level: 1,
        korean: "감사합니다",
        english: "Thank you (formal)",
        pronunciation: "gam-sa-ham-ni-da",
        formality: "Formal (-습니다)",
        category: "Manners",
        usage: "Polite way to express gratitude to others.",
        distractors: ["죄송합니다", "안녕하세요"],
    },
    Phrase {
        level: 1,
        korean: "죄송합니다",
        english: "I am sorry (formal)",
        pronunciation: "joe-song-ham-ni-da",
        formality: "Formal (-습니다)",
        category: "Manners",
        usage: "Formal apology for mistakes or inconvenience.",
        distractors: ["잠시만요", "감사합니다"],
    },
    Phrase {
        level: 1,
        korean: "잠시만요",
        english: "Just a moment",
        pronunciation: "jam-si-man-yo",
        formality: "Polite (-요)",
        category: "Everyday",
        usage: "Ask someone to wait, or say excuse me passing by.",
        distractors: ["어디예요?", "네, 알겠어요"],
    },
    Phrase {
        level: 1,
        korean: "어디예요?",
        english: "Where is it?",
        pronunciation: "eo-di-ye-yo?",
        formality: "Polite (-요)",
        category: "Question",
        usage: "Ask where a place, person, or object is located.",
        distractors: ["아니요", "잠시만요"],
    },
    Phrase {
        level: 1,
        korean: "네, 알겠어요",
        english: "Yes, I understand",
        pronunciation: "ne, al-ge-sseo-yo",
        formality: "Polite (-요)",
        category: "Reply",
        usage: "Confirms you heard and understood clearly.",
        distractors: ["괜찮아요", "아니요"],
    },
    Phrase {
        level: 1,
        korean: "아니요",
        english: "No (polite)",
        pronunciation: "a-ni-yo",
        formality: "Polite (-요)",
        category: "Reply",
        usage: "Polite way to answer no or gently disagree.",
        distractors: ["네, 알겠어요", "안녕하세요"],
    },
    Phrase {
        level: 1,
        korean: "괜찮아요",
        english: "It is okay / I am fine",
        pronunciation: "gwaen-cha-na-yo",
        formality: "Polite (-요)",
        category: "Reply",
        usage: "Used for no worries, I am fine, or no thank you.",
        distractors: ["죄송합니다", "잘 지냈어요?"],
    },
    Phrase {
        level: 1,
        korean: "잘 지냈어요?",
        english: "How have you been?",
        pronunciation: "jal ji-nae-sseo-yo?",
        formality: "Polite (-요)",
        category: "Greeting",
        usage: "Warm check-in when seeing someone after a while.",
        distractors: ["만나서 반가워요", "어디예요?"],
    },
    Phrase {
        level: 1,
        korean: "만나서 반가워요",
        english: "Nice to meet you",
        pronunciation: "man-na-seo ban-ga-wo-yo",
        formality: "Polite (-요)",
        category: "Greeting",
        usage: "Said when meeting someone for the first time.",
        distractors: ["안녕하세요", "잘 지냈어요?"],
    },
    // Level 2: Cafe & Shop (10 phrases)
    Phrase {
        level: 2,
        korean: "물 주세요",
        english: "Water, please",
        pronunciation: "mul ju-se-yo",
        formality: "Polite (-요)",
        category: "Order",
        usage: "Simple, polite request for water at a table.",
        distractors: ["영수증 주세요", "메뉴판 주세요"],
    },
    Phrase {
        level: 2,
        korean: "아이스 아메리카노 한 잔 주세요",
        english: "One iced Americano",
        pronunciation: "a-i-seu a-me-ri-ka-no han jan ju-se-yo",
        formality: "Polite (-요)",
        category: "Order",
        usage: "Classic Korean cafe order for one cold coffee.",
        distractors: ["물 주세요", "포장해 주세요"],
    },
    Phrase {
        level: 2,
        korean: "카드 되나요?",
        english: "Do you take card?",
        pronunciation: "ka-deu doe-na-yo?",
        formality: "Polite (-요)",
        category: "Payment",
        usage: "Check whether paying by card is accepted.",
        distractors: ["이거 얼마예요?", "계산해 주세요"],
    },
    Phrase {
        level: 2,
        korean: "이거 얼마예요?",
        english: "How much is this?",
        pronunciation: "i-geo eol-ma-ye-yo?",
        formality: "Polite (-요)",
        category: "Shopping",
        usage: "Ask the price while pointing at an item.",
        distractors: ["화장실이 어디예요?", "카드 되나요?"],
    },
    Phrase {
        level: 2,
        korean: "화장실이 어디예요?",
        english: "Where is the restroom?",
        pronunciation: "hwa-jang-si-ri eo-di-ye-yo?",
        formality: "Polite (-요)",
        category: "Directions",
        usage: "Handy in cafes, shops, and subway stations.",
        distractors: ["이거 얼마예요?", "여기요"],
    },
    Phrase {
        level: 2,
        korean: "영수증 주세요",
        english: "Receipt, please",
        pronunciation: "yeong-su-jeung ju-se-yo",
        formality: "Polite (-요)",
        category: "Payment",
        usage: "Request a printed receipt after checkout.",
        distractors: ["메뉴판 주세요", "물 주세요"],
    },
    Phrase {
        level: 2,
        korean: "여기요",
        english: "Over here, please",
        pronunciation: "yeo-gi-yo",
        formality: "Polite (-요)",
        category: "Cafe",
        usage: "Politely get a server's attention to order.",
        distractors: ["화장실이 어디예요?", "카드 되나요?"],
    },
    Phrase {
        level: 2,
        korean: "메뉴판 주세요",
        english: "Menu, please",
        pronunciation: "me-nyu-pan ju-se-yo",
        formality: "Polite (-요)",
        category: "Order",
        usage: "Ask staff for the menu at a cafe or restaurant.",
        distractors: ["영수증 주세요", "계산해 주세요"],
    },
    Phrase {
        level: 2,
        korean: "포장해 주세요",
        english: "To go, please",
        pronunciation: "po-jang-hae ju-se-yo",
        formality: "Polite (-요)",
        category: "Order",
        usage: "Ask for food or drinks to be packed for takeout.",
        distractors: ["아이스 아메리카노 한 잔 주세요", "여기요"],
    },
    Phrase {
        level: 2,
        korean: "계산해 주세요",
        english: "Check, please",
        pronunciation: "gye-san-hae ju-se-yo",
        formality: "Polite (-요)",
        category: "Payment",
        usage: "Let staff know you are ready to pay the bill.",
        distractors: ["포장해 주세요", "메뉴판 주세요"],
    },
    // Level 3: Food & Out (10 phrases)
    Phrase {
        level: 3,
        korean: "잘 먹겠습니다",
        english: "Before a meal",
        pronunciation: "jal meok-get-seum-ni-da",
        formality: "Formal (-습니다)",
        category: "Meal",
        usage: "Said right before eating to show appreciation.",
        distractors: ["잘 먹었습니다", "배고파요"],
    },
    Phrase {
        level: 3,
        korean: "잘 먹었습니다",
        english: "After a meal",
        pronunciation: "jal meo-geot-seum-ni-da",
        formality: "Formal (-습니다)",
        category: "Meal",
        usage: "Said after finishing to thank the host or chef.",
        distractors: ["잘 먹겠습니다", "맛있어요"],
    },
    Phrase {
        level: 3,
        korean: "배고파요",
        english: "I am hungry",
        pronunciation: "bae-go-pa-yo",
        formality: "Polite (-요)",
        category: "Food",
        usage: "Everyday phrase to say you are feeling hungry.",
        distractors: ["맛있어요", "몇 시예요?"],
    },
    Phrase {
        level: 3,
        korean: "맛있어요",
        english: "It is delicious",
        pronunciation: "ma-si-sseo-yo",
        formality: "Polite (-요)",
        category: "Food",
        usage: "Compliment the taste of food or drinks.",
        distractors: ["배고파요", "잘 먹겠습니다"],
    },
    Phrase {
        level: 3,
        korean: "역이 어디예요?",
        english: "Where is the station?",
        pronunciation: "yeo-gi eo-di-ye-yo?",
        formality: "Polite (-요)",
        category: "Directions",
        usage: "Ask directions to the subway or train station.",
        distractors: ["몇 시예요?", "얼마나 걸려요?"],
    },
    Phrase {
        level: 3,
        korean: "몇 시예요?",
        english: "What time is it?",
        pronunciation: "myeot si-ye-yo?",
        formality: "Polite (-요)",
        category: "Time",
        usage: "Ask someone for the current time.",
        distractors: ["얼마나 걸려요?", "역이 어디예요?"],
    },
    Phrase {
        level: 3,
        korean: "도와주세요",
        english: "Please help me",
        pronunciation: "do-wa-ju-se-yo",
        formality: "Polite (-요)",
        category: "Help",
        usage: "Ask someone politely for assistance.",
        distractors: ["천천히 말해 주세요", "배고파요"],
    },
    Phrase {
        level: 3,
        korean: "천천히 말해 주세요",
        english: "Speak slowly, please",
        pronunciation: "cheon-cheon-hi mal-hae ju-se-yo",
        formality: "Polite (-요)",
        category: "Language",
        usage: "Ask a Korean speaker to talk a little slower.",
        distractors: ["도와주세요", "한국어 공부해요"],
    },
    Phrase {
        level: 3,
        korean: "한국어 공부해요",
        english: "I study Korean",
        pronunciation: "han-gu-geo gong-bu-hae-yo",
        formality: "Polite (-요)",
        category: "Language",
        usage: "Let people know you are learning Korean.",
        distractors: ["천천히 말해 주세요", "잘 먹었습니다"],
    },
    Phrase {
        level: 3,
        korean: "얼마나 걸려요?",
        english: "How long does it take?",
        pronunciation: "eol-ma-na geol-lyeo-yo?",
        formality: "Polite (-요)",
        category: "Travel",
        usage: "Ask about travel time or waiting time.",
        distractors: ["역이 어디예요?", "몇 시예요?"],
    },
];

pub fn level_meta(level: u8) -> &'static LevelMeta {
    let idx = (level as usize).saturating_sub(1).min(LEVEL_COUNT - 1);
    &LEVEL_META[idx]
}

pub fn phrase_index_by_korean(korean: &str) -> Option<usize> {
    PHRASES.iter().position(|p| p.korean == korean)
}

pub fn level_phrase_indices(level: u8) -> Vec<usize> {
    PHRASES
        .iter()
        .enumerate()
        .filter_map(|(idx, p)| (p.level == level).then_some(idx))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn vocabulary_bank_is_consistent_and_unambiguous() {
        assert_eq!(PHRASES.len(), 30);

        let mut korean_seen = HashSet::new();
        let mut english_seen = HashSet::new();
        for phrase in PHRASES {
            assert!((1..=LEVEL_COUNT as u8).contains(&phrase.level));
            assert!(!phrase.korean.is_empty());
            assert!(!phrase.english.is_empty());
            assert!(!phrase.pronunciation.is_empty());
            assert!(!phrase.formality.is_empty());
            assert!(!phrase.category.is_empty());
            assert!(!phrase.usage.is_empty());
            assert!(
                korean_seen.insert(phrase.korean),
                "duplicate Korean phrase: {}",
                phrase.korean
            );
            assert!(
                english_seen.insert(phrase.english),
                "duplicate English prompt: {}",
                phrase.english
            );

            let mut choice_set = HashSet::new();
            choice_set.insert(phrase.korean);
            for d in phrase.distractors {
                let d_idx = phrase_index_by_korean(d)
                    .unwrap_or_else(|| panic!("unknown distractor {d:?} for {:?}", phrase.korean));
                assert_eq!(
                    PHRASES[d_idx].level, phrase.level,
                    "distractor {d:?} should be in same level as {:?}",
                    phrase.korean
                );
                assert!(
                    choice_set.insert(d),
                    "duplicate choice {d:?} for {:?}",
                    phrase.korean
                );
            }
        }

        for level in 1..=LEVEL_COUNT as u8 {
            assert_eq!(level_phrase_indices(level).len(), 10);
        }
    }
}
