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
                Rank::Ace | Rank::King | Rank::Queen => CoachTier::Premium,
                Rank::Jack | Rank::Ten => CoachTier::Strong,
                _ => CoachTier::Playable,
            };
        }

        if suited {
            match (hi, lo) {
                (Rank::Ace, Rank::King) => CoachTier::Premium,
                (Rank::Ace, Rank::Queen) | (Rank::Ace, Rank::Jack) | (Rank::King, Rank::Queen) => {
                    CoachTier::Strong
                }
                (Rank::Ace, _) => CoachTier::Playable,
                (Rank::King, lo) if lo >= Rank::Nine => CoachTier::Playable,
                (Rank::Queen, lo) if lo >= Rank::Nine => CoachTier::Playable,
                (Rank::Jack, lo) if lo >= Rank::Nine => CoachTier::Playable,
                (Rank::Ten, Rank::Nine)
                | (Rank::Nine, Rank::Eight)
                | (Rank::Eight, Rank::Seven)
                | (Rank::Seven, Rank::Six)
                | (Rank::Six, Rank::Five) => CoachTier::Playable,
                (Rank::King, _) => CoachTier::Speculative,
                (Rank::Queen, lo) if lo >= Rank::Six => CoachTier::Speculative,
                _ if gap <= 2 && lo.value() >= 4 => CoachTier::Speculative,
                _ if gap == 1 && lo.value() >= 3 => CoachTier::Speculative,
                _ => CoachTier::Trash,
            }
        } else {
            match (hi, lo) {
                (Rank::Ace, Rank::King) => CoachTier::Premium,
                (Rank::Ace, Rank::Queen) => CoachTier::Strong,
                (Rank::Ace, Rank::Jack)
                | (Rank::Ace, Rank::Ten)
                | (Rank::King, Rank::Queen)
                | (Rank::King, Rank::Jack)
                | (Rank::Queen, Rank::Jack)
                | (Rank::Jack, Rank::Ten) => CoachTier::Playable,
                (Rank::Ace, lo) if lo >= Rank::Six => CoachTier::Speculative,
                (Rank::King, Rank::Ten)
                | (Rank::Queen, Rank::Ten)
                | (Rank::Ten, Rank::Nine)
                | (Rank::Nine, Rank::Eight) => CoachTier::Speculative,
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
            if !free_check && odds.edge_pct < -6.0 {
                (
                    CoachTone::Red,
                    tr(lang, "ФОЛД", "FOLD").to_string(),
                    match lang {
                        Lang::Ru => format!(
                            "Неплохая рука ({}), но ставка сейчас слишком дорогая для нее. Проще сбросить и подождать ситуацию получше.",
                            hand_label
                        ),
                        Lang::En => format!(
                            "Decent hand ({}), but the bet is too expensive right now. Folding saves chips for a better spot.",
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
            } else if odds.edge_pct >= -2.5 {
                (
                    CoachTone::Amber,
                    tr(lang, "КОЛЛ", "CALL").to_string(),
                    match lang {
                        Lang::Ru => format!(
                            "Спекулятивная рука ({}) — можно недорого зайти на флоп. Против крупного рейза лучше сбросить.",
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

pub fn coach_postflop(
    hole: [Card; 2],
    board: &[Card],
    equity_pct: f64,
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
    let badge = cat.name(lang).to_string();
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
    let strong_made = cat >= HandCategory::TwoPair;

    let (tone, headline, pot_sentence) = if free_check {
        if strong_made || equity_pct >= 62.0 {
            (
                CoachTone::Green,
                tr(lang, "РЕЙЗ", "RAISE").to_string(),
                match lang {
                    Lang::Ru => "Бесплатный ход, но рука сильная — можно ставить самому для набора банка.",
                    Lang::En => "It is free to check, and your hand is strong enough to bet for value.",
                },
            )
        } else {
            (
                CoachTone::Amber,
                tr(lang, "КОЛЛ", "CALL").to_string(),
                match lang {
                    Lang::Ru => "Платить сейчас не нужно — спокойно посмотрите следующую карту.",
                    Lang::En => "Calling costs nothing right now, so take the next card calmly.",
                },
            )
        }
    } else if strong_made && odds.edge_pct >= 8.0 && equity_pct >= 60.0 {
        (
            CoachTone::Green,
            tr(lang, "РЕЙЗ", "RAISE").to_string(),
            match lang {
                Lang::Ru => "У вас готовая сильная комбинация и большой перевес по шансам — выгодно повышать.",
                Lang::En => "You hold a strong made hand with a clear edge, so raising builds value.",
            },
        )
    } else if odds.edge_pct > 2.5 {
        (
            CoachTone::Green,
            tr(lang, "КОЛЛ", "CALL").to_string(),
            match lang {
                Lang::Ru => "Цена колла выгодная по сравнению с вашими шансами на победу.",
                Lang::En => "The call price is good compared with your chance to win.",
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
                Lang::Ru => "Ставка слишком большая для текущих шансов — выгоднее сбросить карты.",
                Lang::En => "The bet is too large for your current chances, so folding saves chips.",
            },
        )
    };

    let made_sentence = match lang {
        Lang::Ru => format!("Сейчас у вас: {}.", cat.name(lang)),
        Lang::En => format!("Right now you have: {}.", cat.name(lang)),
    };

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
        assert_eq!(CoachTier::classify_preflop(c("As"), c("Ks")), CoachTier::Premium);
        assert_eq!(CoachTier::classify_preflop(c("Jh"), c("Jd")), CoachTier::Strong);
        assert_eq!(CoachTier::classify_preflop(c("As"), c("Qd")), CoachTier::Strong);
        assert_eq!(CoachTier::classify_preflop(c("7s"), c("6s")), CoachTier::Playable);
        assert_eq!(CoachTier::classify_preflop(c("5c"), c("5d")), CoachTier::Playable);
        assert_eq!(CoachTier::classify_preflop(c("Ks"), c("4s")), CoachTier::Speculative);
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
        let set_advice = coach_postflop([c("7h"), c("7c")], &board_set, 92.0, None, &set_odds, Lang::En);
        assert_eq!(set_advice.tone, CoachTone::Green);
        assert_eq!(set_advice.headline, "RAISE");
        assert!(set_advice.explanation.contains("Three of a Kind"));

        // Flush draw on flop (Ah Kh on Qh 7h 2c) with cheap call
        let board_fd = [c("Qh"), c("7h"), c("2c")];
        let outs = compute_outs([c("Ah"), c("Kh")], &board_fd);
        let fd_odds = compute_odds(52.0, 100.0, 30.0);
        let fd_ru = coach_postflop([c("Ah"), c("Kh")], &board_fd, 52.0, outs.as_ref(), &fd_odds, Lang::Ru);
        assert_eq!(fd_ru.tone, CoachTone::Green);
        assert!(fd_ru.explanation.contains("флеш-дро"));

        let fd_en = coach_postflop([c("Ah"), c("Kh")], &board_fd, 52.0, outs.as_ref(), &fd_odds, Lang::En);
        assert!(fd_en.explanation.contains("flush draw"));

        // Weak high card facing oversized bet
        let board_dry = [c("Kd"), c("Jc"), c("4s"), c("9h"), c("2d")];
        let bad_odds = compute_odds(8.0, 100.0, 150.0);
        let fold_ru = coach_postflop([c("7c"), c("3h")], &board_dry, 8.0, None, &bad_odds, Lang::Ru);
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
