use super::card::{Card, Rank};
use super::eval::{evaluate_best, HandCategory};
use super::odds::OddsResult;
use super::outs::OutsReport;
use super::Lang;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoachTone {
    Green,
    Amber,
    Red,
}

impl CoachTone {
    pub const fn rgb(self) -> [u8; 3] {
        match self {
            CoachTone::Green => [16, 185, 129], // emerald
            CoachTone::Amber => [245, 158, 11], // amber
            CoachTone::Red => [239, 68, 68],    // crimson
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoachTier {
    Premium,
    Strong,
    Playable,
    Speculative,
    Trash,
}

impl CoachTier {
    pub const fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (CoachTier::Premium, Lang::Ru) => "Премиум",
            (CoachTier::Premium, Lang::En) => "Premium",
            (CoachTier::Strong, Lang::Ru) => "Сильная",
            (CoachTier::Strong, Lang::En) => "Strong",
            (CoachTier::Playable, Lang::Ru) => "Играбельная",
            (CoachTier::Playable, Lang::En) => "Playable",
            (CoachTier::Speculative, Lang::Ru) => "Спекулятивная",
            (CoachTier::Speculative, Lang::En) => "Speculative",
            (CoachTier::Trash, Lang::Ru) => "Слабая",
            (CoachTier::Trash, Lang::En) => "Trash",
        }
    }

    pub const fn rgb(self) -> [u8; 3] {
        match self {
            CoachTier::Premium => [16, 185, 129],
            CoachTier::Strong => [56, 189, 248],
            CoachTier::Playable => [132, 204, 22],
            CoachTier::Speculative => [245, 158, 11],
            CoachTier::Trash => [239, 68, 68],
        }
    }

    /// Beginner-friendly pre-flop starting hand classification.
    pub fn classify_preflop(c1: Card, c2: Card) -> Self {
        let (hi, lo) = if c1.rank() >= c2.rank() {
            (c1.rank(), c2.rank())
        } else {
            (c2.rank(), c1.rank())
        };
        let suited = c1.suit() == c2.suit();
        let gap = hi.value() - lo.value();

        if hi == lo {
            return match hi {
                Rank::Ace | Rank::King | Rank::Queen | Rank::Jack => CoachTier::Premium,
                Rank::Ten | Rank::Nine => CoachTier::Strong,
                _ => CoachTier::Playable,
            };
        }

        if suited {
            match (hi, lo) {
                (Rank::Ace, Rank::King) => CoachTier::Premium,
                (Rank::Ace, Rank::Queen)
                | (Rank::Ace, Rank::Jack)
                | (Rank::Ace, Rank::Ten)
                | (Rank::King, Rank::Queen)
                | (Rank::King, Rank::Jack) => CoachTier::Strong,
                (Rank::Ace, _) => CoachTier::Playable,
                (Rank::King, lo) if lo >= Rank::Nine => CoachTier::Playable,
                (Rank::Queen, lo) if lo >= Rank::Nine => CoachTier::Playable,
                (Rank::Jack, lo) if lo >= Rank::Nine => CoachTier::Playable,
                (Rank::Ten, Rank::Nine)
                | (Rank::Ten, Rank::Eight)
                | (Rank::Nine, Rank::Eight)
                | (Rank::Nine, Rank::Seven)
                | (Rank::Eight, Rank::Seven)
                | (Rank::Eight, Rank::Six)
                | (Rank::Seven, Rank::Six)
                | (Rank::Six, Rank::Five)
                | (Rank::Five, Rank::Four) => CoachTier::Playable,
                (Rank::King, _) => CoachTier::Speculative,
                (Rank::Queen, lo) if lo >= Rank::Five => CoachTier::Speculative,
                (Rank::Jack, Rank::Eight)
                | (Rank::Seven, Rank::Five)
                | (Rank::Six, Rank::Four)
                | (Rank::Five, Rank::Three) => CoachTier::Speculative,
                _ if gap <= 2 && lo.value() >= 4 => CoachTier::Speculative,
                _ => CoachTier::Trash,
            }
        } else {
            match (hi, lo) {
                (Rank::Ace, Rank::King) => CoachTier::Premium,
                (Rank::Ace, Rank::Queen)
                | (Rank::Ace, Rank::Jack)
                | (Rank::King, Rank::Queen) => CoachTier::Strong,
                (Rank::Ace, Rank::Ten)
                | (Rank::Ace, Rank::Nine)
                | (Rank::King, Rank::Jack)
                | (Rank::King, Rank::Ten)
                | (Rank::Queen, Rank::Jack)
                | (Rank::Queen, Rank::Ten)
                | (Rank::Jack, Rank::Ten) => CoachTier::Playable,
                (Rank::Ace, _) => CoachTier::Speculative,
                (Rank::King, Rank::Nine)
                | (Rank::King, Rank::Eight)
                | (Rank::Queen, Rank::Nine)
                | (Rank::Jack, Rank::Nine)
                | (Rank::Ten, Rank::Nine)
                | (Rank::Ten, Rank::Eight)
                | (Rank::Nine, Rank::Eight)
                | (Rank::Eight, Rank::Seven)
                | (Rank::Seven, Rank::Six) => CoachTier::Speculative,
                _ => CoachTier::Trash,
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoachAdvice {
    pub tone: CoachTone,
    pub headline: String,
    pub explanation: String,
    pub badge: String,
    pub tier: Option<CoachTier>,
}

pub fn coach_preflop(
    hole: [Card; 2],
    equity_pct: f64,
    odds: &OddsResult,
    lang: Lang,
) -> CoachAdvice {
    let tier = CoachTier::classify_preflop(hole[0], hole[1]);
    let pair = hole[0].rank() == hole[1].rank();
    let suited = hole[0].suit() == hole[1].suit();
    let (hi, lo) = if hole[0].rank() >= hole[1].rank() {
        (hole[0].rank().label(), hole[1].rank().label())
    } else {
        (hole[1].rank().label(), hole[0].rank().label())
    };
    let hand_label = if pair {
        format!("{}{}", hi, lo)
    } else if suited {
        format!("{}{}s", hi, lo)
    } else {
        format!("{}{}o", hi, lo)
    };
    let badge = format!("{} · {}", hand_label, tier.label(lang));
    let free_check = odds.call <= 0.0;

    let (tone, headline, explanation) = match tier {
        CoachTier::Premium => (
            CoachTone::Green,
            tr(lang, "РЕЙЗ", "RAISE").to_string(),
            match lang {
                Lang::Ru => format!(
                    "Одна из лучших стартовых рук ({}). Смело повышайте ставку, чтобы забирать больший банк.",
                    hand_label
                ),
                Lang::En => format!(
                    "One of the best starting hands ({}). Raise confidently to build a bigger pot.",
                    hand_label
                ),
            },
        ),
        CoachTier::Strong => (
            CoachTone::Green,
            tr(lang, "РЕЙЗ", "RAISE").to_string(),
            match lang {
                Lang::Ru => format!(
                    "Сильная рука ({}), часто впереди случайных карт (около {:.0}% на победу). Обычно здесь стоит повышать или спокойно уравнивать.",
                    hand_label, equity_pct
                ),
                Lang::En => format!(
                    "Strong hand ({}), often ahead of random cards (about {:.0}% to win). Raising or calling a modest bet is usually good here.",
                    hand_label, equity_pct
                ),
            },
        ),
        CoachTier::Playable => {
            if free_check {
                (
                    CoachTone::Green,
                    tr(lang, "РЕЙЗ", "RAISE").to_string(),
                    match lang {
                        Lang::Ru => format!(
                            "Хорошая играбельная рука ({}). Можно открыться рейзом или бесплатно посмотреть флоп.",
                            hand_label
                        ),
                        Lang::En => format!(
                            "Good playable hand ({}). You can open with a raise or take a free flop.",
                            hand_label
                        ),
                    },
                )
            } else if odds.call > odds.pot * 0.75 && odds.edge_pct < -12.0 {
                (
                    CoachTone::Red,
                    tr(lang, "ФОЛД", "FOLD").to_string(),
                    match lang {
                        Lang::Ru => format!(
                            "Нормальная рука ({}), но ставка сейчас слишком крупная. Проще сбросить и подождать момент получше.",
                            hand_label
                        ),
                        Lang::En => format!(
                            "Decent hand ({}), but the bet is very large right now. Folding saves chips for a better spot.",
                            hand_label
                        ),
                    },
                )
            } else {
                (
                    CoachTone::Amber,
                    tr(lang, "КОЛЛ", "CALL").to_string(),
                    match lang {
                        Lang::Ru => format!(
                            "Хорошая рука ({}), чтобы посмотреть флоп за разумную цену. Не разгоняйте банк без попадания.",
                            hand_label
                        ),
                        Lang::En => format!(
                            "Good hand ({}) to see a flop for a fair price. Avoid inflating the pot until you connect.",
                            hand_label
                        ),
                    },
                )
            }
        }
        CoachTier::Speculative => {
            if free_check {
                (
                    CoachTone::Amber,
                    tr(lang, "КОЛЛ", "CALL").to_string(),
                    match lang {
                        Lang::Ru => format!(
                            "Рискованная рука ({}), но сейчас бесплатно. Посмотрите флоп и продолжайте только при сильном попадании.",
                            hand_label
                        ),
                        Lang::En => format!(
                            "Speculative hand ({}), but it is free to continue. See the flop and keep going only if it hits well.",
                            hand_label
                        ),
                    },
                )
            } else if odds.edge_pct >= -8.0 || odds.call <= odds.pot * 0.35 {
                (
                    CoachTone::Amber,
                    tr(lang, "КОЛЛ", "CALL").to_string(),
                    match lang {
                        Lang::Ru => format!(
                            "Спекулятивная рука ({}), можно недорого зайти на флоп. Против крупного рейза лучше сбросить.",
                            hand_label
                        ),
                        Lang::En => format!(
                            "Speculative hand ({}) worth a cheap look at the flop. Let it go against a big raise.",
                            hand_label
                        ),
                    },
                )
            } else {
                (
                    CoachTone::Red,
                    tr(lang, "ФОЛД", "FOLD").to_string(),
                    match lang {
                        Lang::Ru => format!(
                            "Рука ({}) редко собирает сильную комбинацию, а платить за вход дорого. Безопаснее сбросить.",
                            hand_label
                        ),
                        Lang::En => format!(
                            "This hand ({}) rarely makes a strong combo, and calling costs too much. Folding is safer.",
                            hand_label
                        ),
                    },
                )
            }
        }
        CoachTier::Trash => {
            if free_check {
                (
                    CoachTone::Amber,
                    tr(lang, "КОЛЛ", "CALL").to_string(),
                    match lang {
                        Lang::Ru => format!(
                            "Слабая рука ({}), но доплачивать ничего не нужно. Посмотрите флоп бесплатно и не вкладывайте фишки без пары.",
                            hand_label
                        ),
                        Lang::En => format!(
                            "Weak hand ({}), though checking costs nothing. Take the free flop and drop it if you miss.",
                            hand_label
                        ),
                    },
                )
            } else {
                (
                    CoachTone::Red,
                    tr(lang, "ФОЛД", "FOLD").to_string(),
                    match lang {
                        Lang::Ru => format!(
                            "Слабая стартовая рука ({}). На дистанции такие карты чаще проигрывают банк, лучше сразу сбросить.",
                            hand_label
                        ),
                        Lang::En => format!(
                            "Weak starting hand ({}). Over time hands like this lose chips, so folding right away is best.",
                            hand_label
                        ),
                    },
                )
            }
        }
    };

    CoachAdvice {
        tone,
        headline,
        explanation,
        badge,
        tier: Some(tier),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PairKind {
    Overpair,
    TopPair,
    MidOrLowPair,
    BoardOnlyPair,
}

fn classify_one_pair(hole: [Card; 2], board: &[Card]) -> PairKind {
    let h0 = hole[0].rank();
    let h1 = hole[1].rank();
    let max_board = board.iter().map(|c| c.rank()).max().unwrap_or(Rank::Two);

    if h0 == h1 {
        if h0 > max_board {
            return PairKind::Overpair;
        }
        return PairKind::MidOrLowPair;
    }

    let h0_hits = board.iter().any(|c| c.rank() == h0);
    let h1_hits = board.iter().any(|c| c.rank() == h1);

    if !h0_hits && !h1_hits {
        return PairKind::BoardOnlyPair;
    }
    if (h0_hits && h0 == max_board) || (h1_hits && h1 == max_board) {
        return PairKind::TopPair;
    }
    PairKind::MidOrLowPair
}

pub fn coach_postflop(
    hole: [Card; 2],
    board: &[Card],
    equity_pct: f64,
    opponents: usize,
    outs: Option<&OutsReport>,
    odds: &OddsResult,
    lang: Lang,
) -> CoachAdvice {
    let mut all = Vec::with_capacity(2 + board.len());
    all.push(hole[0]);
    all.push(hole[1]);
    all.extend_from_slice(board);
    let score = evaluate_best(&all);
    let cat = score.category();
    let pair_kind = if cat == HandCategory::OnePair {
        Some(classify_one_pair(hole, board))
    } else {
        None
    };
    let badge = match (pair_kind, lang) {
        (Some(PairKind::Overpair), Lang::Ru) => "Оверпара".to_string(),
        (Some(PairKind::Overpair), Lang::En) => "Overpair".to_string(),
        (Some(PairKind::TopPair), Lang::Ru) => "Топ-пара".to_string(),
        (Some(PairKind::TopPair), Lang::En) => "Top Pair".to_string(),
        (Some(PairKind::BoardOnlyPair), Lang::Ru) => "Пара на столе".to_string(),
        (Some(PairKind::BoardOnlyPair), Lang::En) => "Board Pair".to_string(),
        _ => cat.name(lang).to_string(),
    };
    let free_check = odds.call <= 0.0;

    // Detect simple draw cues on Flop/Turn.
    let draw_note = if let Some(report) = outs {
        let flush_outs = report.groups.iter().find(|g| g.category == HandCategory::Flush).map(|g| g.count).unwrap_or(0);
        let str_outs = report.groups.iter().find(|g| g.category == HandCategory::Straight).map(|g| g.count).unwrap_or(0);
        let hit_pct = report.two_card_pct.unwrap_or(report.one_card_pct);
        if flush_outs >= 9 && str_outs >= 4 {
            Some(match lang {
                Lang::Ru => format!(
                    "Есть сильное комбо-дро (флеш и стрит, {} аутов, ~{:.0}% на усиление).",
                    report.total_outs, hit_pct
                ),
                Lang::En => format!(
                    "You have a strong combo draw (flush and straight, {} outs, ~{:.0}% to hit).",
                    report.total_outs, hit_pct
                ),
            })
        } else if flush_outs >= 9 {
            Some(match lang {
                Lang::Ru => format!(
                    "Есть флеш-дро (9 аутов на флеш, всего около {:.0}% на усиление).",
                    hit_pct
                ),
                Lang::En => format!(
                    "You have a flush draw (9 flush outs, about {:.0}% overall to improve).",
                    hit_pct
                ),
            })
        } else if str_outs >= 8 {
            Some(match lang {
                Lang::Ru => format!(
                    "Есть двусторонний стрит-дро ({} аутов на стрит, ~{:.0}% на усиление).",
                    str_outs, hit_pct
                ),
                Lang::En => format!(
                    "You have an open-ended straight draw ({} straight outs, ~{:.0}% to improve).",
                    str_outs, hit_pct
                ),
            })
        } else if str_outs >= 4 {
            Some(match lang {
                Lang::Ru => format!(
                    "Есть гатшот — стрит-дро на {} аута (~{:.0}% на усиление).",
                    str_outs, hit_pct
                ),
                Lang::En => format!(
                    "You have a gutshot straight draw ({} outs, ~{:.0}% to improve).",
                    str_outs, hit_pct
                ),
            })
        } else if report.total_outs >= 5 {
            Some(match lang {
                Lang::Ru => format!(
                    "Есть {} карт на усиление (~{:.0}% шанс поймать улучшение).",
                    report.total_outs, hit_pct
                ),
                Lang::En => format!(
                    "You have {} improving cards (~{:.0}% chance to hit).",
                    report.total_outs, hit_pct
                ),
            })
        } else {
            None
        }
    } else {
        None
    };

    let has_big_draw = outs.is_some_and(|r| r.total_outs >= 8);
    let fair_share = 100.0 / (opponents.max(1) + 1) as f64;
    let strong_equity_threshold = (fair_share * 1.65).min(60.0);
    let strong_pair = matches!(pair_kind, Some(PairKind::Overpair) | Some(PairKind::TopPair));
    let strong_made = cat >= HandCategory::TwoPair || strong_pair;
    let board_only_pair = matches!(pair_kind, Some(PairKind::BoardOnlyPair));

    let (tone, headline, pot_sentence) = if free_check {
        if strong_made || equity_pct >= strong_equity_threshold {
            (
                CoachTone::Green,
                tr(lang, "РЕЙЗ", "RAISE").to_string(),
                match lang {
                    Lang::Ru => "Бесплатный ход, но рука сильная. Можно ставить самому, чтобы добрать банк.",
                    Lang::En => "It is free to check, and your hand is strong enough to bet for value.",
                },
            )
        } else {
            (
                CoachTone::Amber,
                tr(lang, "КОЛЛ", "CALL").to_string(),
                match lang {
                    Lang::Ru => "Платить сейчас не нужно. Спокойно посмотрите следующую карту.",
                    Lang::En => "Calling costs nothing right now, so take the next card calmly.",
                },
            )
        }
    } else if strong_made && (odds.edge_pct >= 6.0 || equity_pct >= strong_equity_threshold) && odds.edge_pct >= -2.0 {
        (
            CoachTone::Green,
            tr(lang, "РЕЙЗ", "RAISE").to_string(),
            match lang {
                Lang::Ru => "У вас сильная рука и заметный перевес над столом. Выгодно ставить или повышать.",
                Lang::En => "You hold a strong hand with a clear edge against the table, so raising builds value.",
            },
        )
    } else if odds.edge_pct > 2.5 || (strong_pair && odds.edge_pct >= -5.0) {
        (
            CoachTone::Green,
            tr(lang, "КОЛЛ", "CALL").to_string(),
            match lang {
                Lang::Ru => "Рука и цена колла выгодные для ваших шансов на победу.",
                Lang::En => "Your hand and the call price are favorable compared with your chances to win.",
            },
        )
    } else if odds.edge_pct >= -2.5 || (has_big_draw && odds.edge_pct >= -6.0) {
        (
            CoachTone::Amber,
            tr(lang, "КОЛЛ", "CALL").to_string(),
            match lang {
                Lang::Ru => "Ситуация пограничная: цена близка к вашим шансам, можно аккуратно уравнять.",
                Lang::En => "This spot is close: the price matches your chances well enough for a careful call.",
            },
        )
    } else {
        (
            CoachTone::Red,
            tr(lang, "ФОЛД", "FOLD").to_string(),
            match lang {
                Lang::Ru => "Ставка слишком большая для текущих шансов. Выгоднее сбросить карты.",
                Lang::En => "The bet is too large for your current chances, so folding saves chips.",
            },
        )
    };

    let made_sentence = match (pair_kind, lang) {
        (Some(PairKind::Overpair), Lang::Ru) => "Сейчас у вас оверпара (карманная пара старше всех карт на столе).".to_string(),
        (Some(PairKind::Overpair), Lang::En) => "Right now you have an overpair (your pocket pair beats every board card).".to_string(),
        (Some(PairKind::TopPair), Lang::Ru) => "Сейчас у вас топ-пара (совпадение со старшей картой на столе).".to_string(),
        (Some(PairKind::TopPair), Lang::En) => "Right now you have top pair (matched the highest card on the board).".to_string(),
        (Some(PairKind::BoardOnlyPair), Lang::Ru) => "Пара лежит только на столе, ваши карты с ней не совпали.".to_string(),
        (Some(PairKind::BoardOnlyPair), Lang::En) => "The pair is only on the board; your hole cards did not pair it.".to_string(),
        _ => match lang {
            Lang::Ru => format!("Сейчас у вас: {}.", cat.name(lang)),
            Lang::En => format!("Right now you have: {}.", cat.name(lang)),
        },
    };
    let _ = board_only_pair;

    let explanation = if let Some(draw) = draw_note {
        format!("{} {} {}", made_sentence, draw, pot_sentence)
    } else {
        format!("{} {}", made_sentence, pot_sentence)
    };

    CoachAdvice {
        tone,
        headline,
        explanation,
        badge,
        tier: None,
    }
}

const fn tr<'a>(lang: Lang, ru: &'a str, en: &'a str) -> &'a str {
    match lang {
        Lang::Ru => ru,
        Lang::En => en,
    }
}

pub struct HandRankInfo {
    pub category: HandCategory,
    pub example: &'static str,
    pub summary_ru: &'static str,
    pub summary_en: &'static str,
}

/// All 10 Texas Hold'em hand rankings from strongest (Royal Flush) to weakest (High Card).
pub const HAND_RANKINGS: [HandRankInfo; 10] = [
    HandRankInfo {
        category: HandCategory::RoyalFlush,
        example: "A♠ K♠ Q♠ J♠ 10♠",
        summary_ru: "От десятки до туза одной масти",
        summary_en: "Ten to Ace, same suit",
    },
    HandRankInfo {
        category: HandCategory::StraightFlush,
        example: "9♥ 8♥ 7♥ 6♥ 5♥",
        summary_ru: "Пять карт подряд одной масти",
        summary_en: "Five in a row, same suit",
    },
    HandRankInfo {
        category: HandCategory::FourOfAKind,
        example: "A♠ A♥ A♦ A♣ K♠",
        summary_ru: "Четыре карты одного ранга",
        summary_en: "Four cards of one rank",
    },
    HandRankInfo {
        category: HandCategory::FullHouse,
        example: "Q♠ Q♥ Q♦ 7♣ 7♦",
        summary_ru: "Тройка и пара вместе",
        summary_en: "Three of a kind plus a pair",
    },
    HandRankInfo {
        category: HandCategory::Flush,
        example: "A♥ J♥ 8♥ 5♥ 2♥",
        summary_ru: "Пять карт одной масти",
        summary_en: "Any five cards, same suit",
    },
    HandRankInfo {
        category: HandCategory::Straight,
        example: "9♠ 8♦ 7♣ 6♥ 5♠",
        summary_ru: "Пять карт подряд разных мастей",
        summary_en: "Five in a row, mixed suits",
    },
    HandRankInfo {
        category: HandCategory::ThreeOfAKind,
        example: "K♠ K♥ K♦ 9♣ 4♦",
        summary_ru: "Три карты одного ранга",
        summary_en: "Three cards of one rank",
    },
    HandRankInfo {
        category: HandCategory::TwoPair,
        example: "J♠ J♥ 4♦ 4♣ A♠",
        summary_ru: "Две разные пары",
        summary_en: "Two different pairs",
    },
    HandRankInfo {
        category: HandCategory::OnePair,
        example: "A♠ A♦ K♣ 8♥ 3♠",
        summary_ru: "Две карты одного ранга",
        summary_en: "Two cards of one rank",
    },
    HandRankInfo {
        category: HandCategory::HighCard,
        example: "A♠ K♦ 9♣ 7♥ 2♠",
        summary_ru: "Нет пары, побеждает старшая",
        summary_en: "No pair, highest card plays",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::poker::odds::compute_odds;
    use crate::poker::outs::compute_outs;

    fn c(s: &str) -> Card {
        Card::parse(s).unwrap()
    }

    #[test]
    fn preflop_tiers_and_verdicts_ru_and_en() {
        assert_eq!(CoachTier::classify_preflop(c("As"), c("Ah")), CoachTier::Premium);
        assert_eq!(CoachTier::classify_preflop(c("Jh"), c("Jd")), CoachTier::Premium);
        assert_eq!(CoachTier::classify_preflop(c("As"), c("Ks")), CoachTier::Premium);
        assert_eq!(CoachTier::classify_preflop(c("10h"), c("10d")), CoachTier::Strong);
        assert_eq!(CoachTier::classify_preflop(c("As"), c("Qd")), CoachTier::Strong);
        assert_eq!(CoachTier::classify_preflop(c("Ks"), c("Qd")), CoachTier::Strong);
        assert_eq!(CoachTier::classify_preflop(c("As"), c("Jd")), CoachTier::Strong);
        assert_eq!(CoachTier::classify_preflop(c("7s"), c("6s")), CoachTier::Playable);
        assert_eq!(CoachTier::classify_preflop(c("5c"), c("5d")), CoachTier::Playable);
        assert_eq!(CoachTier::classify_preflop(c("Ks"), c("4s")), CoachTier::Speculative);
        assert_eq!(CoachTier::classify_preflop(c("As"), c("5d")), CoachTier::Speculative);
        assert_eq!(CoachTier::classify_preflop(c("Ks"), c("9d")), CoachTier::Speculative);
        assert_eq!(CoachTier::classify_preflop(c("7c"), c("2d")), CoachTier::Trash);
        assert_eq!(CoachTier::classify_preflop(c("8h"), c("3s")), CoachTier::Trash);

        let odds = compute_odds(85.0, 100.0, 50.0);
        let aa_ru = coach_preflop([c("As"), c("Ah")], 85.0, &odds, Lang::Ru);
        let aa_en = coach_preflop([c("As"), c("Ah")], 85.0, &odds, Lang::En);
        assert_eq!(aa_ru.tone, CoachTone::Green);
        assert_eq!(aa_ru.headline, "РЕЙЗ");
        assert_eq!(aa_en.headline, "RAISE");
        assert!(aa_ru.badge.contains("Премиум"));
        assert!(aa_en.badge.contains("Premium"));

        // Playable hand in a multiway pot facing a moderate bet should stay CALL, not FOLD
        let mw_odds = compute_odds(22.0, 100.0, 50.0);
        let kjo_mw = coach_preflop([c("Ks"), c("Jd")], 22.0, &mw_odds, Lang::Ru);
        assert_ne!(kjo_mw.tone, CoachTone::Red);

        let trash_odds = compute_odds(32.0, 100.0, 100.0);
        let t_ru = coach_preflop([c("7c"), c("2d")], 32.0, &trash_odds, Lang::Ru);
        let t_en = coach_preflop([c("7c"), c("2d")], 32.0, &trash_odds, Lang::En);
        assert_eq!(t_ru.tone, CoachTone::Red);
        assert_eq!(t_ru.headline, "ФОЛД");
        assert_eq!(t_en.headline, "FOLD");

        // Free check with trash hand should not force fold
        let free = compute_odds(32.0, 100.0, 0.0);
        let t_free = coach_preflop([c("7c"), c("2d")], 32.0, &free, Lang::En);
        assert_ne!(t_free.tone, CoachTone::Red);
    }

    #[test]
    fn postflop_strong_draw_and_weak_hand_advice() {
        // Strong made hand (trips/set)
        let board_set = [c("As"), c("7d"), c("2c")];
        let set_odds = compute_odds(92.0, 100.0, 50.0);
        let set_advice = coach_postflop([c("7h"), c("7c")], &board_set, 92.0, 1, None, &set_odds, Lang::En);
        assert_eq!(set_advice.tone, CoachTone::Green);
        assert_eq!(set_advice.headline, "RAISE");
        assert!(set_advice.explanation.contains("Three of a Kind"));

        // Overpair (QQ on J 8 3) in a 5-opponent multiway pot stays Green RAISE/CALL
        let board_op = [c("Jh"), c("8d"), c("3c")];
        let op_odds = compute_odds(35.0, 100.0, 40.0); // required = 28.57%, fair share = 16.67%
        let op_ru = coach_postflop([c("Qs"), c("Qd")], &board_op, 35.0, 5, None, &op_odds, Lang::Ru);
        assert_eq!(op_ru.tone, CoachTone::Green);
        assert_eq!(op_ru.badge, "Оверпара");

        // Top pair (AK on K 8 3) in a 4-opponent multiway pot stays Green
        let board_tp = [c("Kh"), c("8d"), c("3c")];
        let tp_odds = compute_odds(38.0, 100.0, 40.0);
        let tp_ru = coach_postflop([c("As"), c("Kd")], &board_tp, 38.0, 4, None, &tp_odds, Lang::Ru);
        assert_eq!(tp_ru.tone, CoachTone::Green);
        assert_eq!(tp_ru.badge, "Топ-пара");

        // Board-only pair warns clearly
        let board_bp = [c("Kd"), c("Kc"), c("4s")];
        let bp_odds = compute_odds(15.0, 100.0, 50.0);
        let bp_ru = coach_postflop([c("7c"), c("3h")], &board_bp, 15.0, 3, None, &bp_odds, Lang::Ru);
        assert_eq!(bp_ru.badge, "Пара на столе");

        // Flush draw on flop (Ah Kh on Qh 7h 2c) with cheap call
        let board_fd = [c("Qh"), c("7h"), c("2c")];
        let outs = compute_outs([c("Ah"), c("Kh")], &board_fd);
        let fd_odds = compute_odds(52.0, 100.0, 30.0);
        let fd_ru = coach_postflop([c("Ah"), c("Kh")], &board_fd, 52.0, 1, outs.as_ref(), &fd_odds, Lang::Ru);
        assert_eq!(fd_ru.tone, CoachTone::Green);
        assert!(fd_ru.explanation.contains("флеш-дро"));

        let fd_en = coach_postflop([c("Ah"), c("Kh")], &board_fd, 52.0, 1, outs.as_ref(), &fd_odds, Lang::En);
        assert!(fd_en.explanation.contains("flush draw"));

        // Weak high card facing oversized bet
        let board_dry = [c("Kd"), c("Jc"), c("4s"), c("9h"), c("2d")];
        let bad_odds = compute_odds(8.0, 100.0, 150.0);
        let fold_ru = coach_postflop([c("7c"), c("3h")], &board_dry, 8.0, 1, None, &bad_odds, Lang::Ru);
        assert_eq!(fold_ru.tone, CoachTone::Red);
        assert_eq!(fold_ru.headline, "ФОЛД");
    }

    #[test]
    fn hand_rankings_has_all_10_descending() {
        assert_eq!(HAND_RANKINGS.len(), 10);
        assert_eq!(HAND_RANKINGS[0].category, HandCategory::RoyalFlush);
        assert!(HAND_RANKINGS[0].example.contains("10♠"));
        assert!(!HAND_RANKINGS[0].example.contains("T♠"));
        assert_eq!(HAND_RANKINGS[9].category, HandCategory::HighCard);
        for w in HAND_RANKINGS.windows(2) {
            assert!(w[0].category > w[1].category);
            assert!(!w[0].summary_ru.is_empty());
            assert!(!w[0].summary_en.is_empty());
        }
    }
}
