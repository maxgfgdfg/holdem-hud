use super::card::{Card, Rank};
use super::Lang;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum HandCategory {
    HighCard = 0,
    OnePair = 1,
    TwoPair = 2,
    ThreeOfAKind = 3,
    Straight = 4,
    Flush = 5,
    FullHouse = 6,
    FourOfAKind = 7,
    StraightFlush = 8,
    RoyalFlush = 9,
}

impl HandCategory {
    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => HandCategory::HighCard,
            1 => HandCategory::OnePair,
            2 => HandCategory::TwoPair,
            3 => HandCategory::ThreeOfAKind,
            4 => HandCategory::Straight,
            5 => HandCategory::Flush,
            6 => HandCategory::FullHouse,
            7 => HandCategory::FourOfAKind,
            8 => HandCategory::StraightFlush,
            _ => HandCategory::RoyalFlush,
        }
    }

    pub const fn name(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (HandCategory::HighCard, Lang::Ru) => "Старшая карта",
            (HandCategory::HighCard, Lang::En) => "High Card",
            (HandCategory::OnePair, Lang::Ru) => "Пара",
            (HandCategory::OnePair, Lang::En) => "One Pair",
            (HandCategory::TwoPair, Lang::Ru) => "Две пары",
            (HandCategory::TwoPair, Lang::En) => "Two Pair",
            (HandCategory::ThreeOfAKind, Lang::Ru) => "Сет / Тройка",
            (HandCategory::ThreeOfAKind, Lang::En) => "Three of a Kind",
            (HandCategory::Straight, Lang::Ru) => "Стрит",
            (HandCategory::Straight, Lang::En) => "Straight",
            (HandCategory::Flush, Lang::Ru) => "Флеш",
            (HandCategory::Flush, Lang::En) => "Flush",
            (HandCategory::FullHouse, Lang::Ru) => "Фулл-хаус",
            (HandCategory::FullHouse, Lang::En) => "Full House",
            (HandCategory::FourOfAKind, Lang::Ru) => "Каре",
            (HandCategory::FourOfAKind, Lang::En) => "Four of a Kind",
            (HandCategory::StraightFlush, Lang::Ru) => "Стрит-флеш",
            (HandCategory::StraightFlush, Lang::En) => "Straight Flush",
            (HandCategory::RoyalFlush, Lang::Ru) => "Роял-флеш",
            (HandCategory::RoyalFlush, Lang::En) => "Royal Flush",
        }
    }

    pub const fn short_name(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (HandCategory::HighCard, Lang::Ru) => "Старшая",
            (HandCategory::HighCard, Lang::En) => "High Card",
            (HandCategory::OnePair, Lang::Ru) => "Пара",
            (HandCategory::OnePair, Lang::En) => "Pair",
            (HandCategory::TwoPair, Lang::Ru) => "2 пары",
            (HandCategory::TwoPair, Lang::En) => "Two Pair",
            (HandCategory::ThreeOfAKind, Lang::Ru) => "Тройка",
            (HandCategory::ThreeOfAKind, Lang::En) => "Trips",
            (HandCategory::Straight, Lang::Ru) => "Стрит",
            (HandCategory::Straight, Lang::En) => "Straight",
            (HandCategory::Flush, Lang::Ru) => "Флеш",
            (HandCategory::Flush, Lang::En) => "Flush",
            (HandCategory::FullHouse, Lang::Ru) => "Фулл-хаус",
            (HandCategory::FullHouse, Lang::En) => "Full House",
            (HandCategory::FourOfAKind, Lang::Ru) => "Каре",
            (HandCategory::FourOfAKind, Lang::En) => "Quads",
            (HandCategory::StraightFlush, Lang::Ru) => "Стрит-флеш",
            (HandCategory::StraightFlush, Lang::En) => "Str. Flush",
            (HandCategory::RoyalFlush, Lang::Ru) => "Роял-флеш",
            (HandCategory::RoyalFlush, Lang::En) => "Royal",
        }
    }
}

/// Packed `u32` score:
/// bits 20..24 = HandCategory (0..=9),
/// bits 16..20, 12..16, 8..12, 4..8, 0..4 = up to five 4-bit ranks (0..=12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HandScore(pub u32);

impl HandScore {
    #[inline]
    pub const fn pack(cat: HandCategory, r0: u8, r1: u8, r2: u8, r3: u8, r4: u8) -> Self {
        Self(
            ((cat as u32) << 20)
                | ((r0 as u32) << 16)
                | ((r1 as u32) << 12)
                | ((r2 as u32) << 8)
                | ((r3 as u32) << 4)
                | (r4 as u32),
        )
    }

    #[inline]
    pub const fn category(self) -> HandCategory {
        HandCategory::from_u8(((self.0 >> 20) & 0xF) as u8)
    }

    #[inline]
    pub const fn kicker(self, idx: usize) -> u8 {
        ((self.0 >> (16 - idx * 4)) & 0xF) as u8
    }
}

/// Returns the highest straight rank index (`3` for wheel 5-high, up to `12` for A-high).
#[inline]
fn find_straight_high(mask: u16) -> Option<u8> {
    // Check A-high (12) down to 6-high (4)
    let mut hi = 8i32; // bottom bit of 5-bit window: 8..=0 -> top rank 12..=4
    while hi >= 0 {
        let pat = 0x1Fu16 << hi;
        if (mask & pat) == pat {
            return Some((hi + 4) as u8);
        }
        hi -= 1;
    }
    // Wheel: A-2-3-4-5 -> bits 12, 0, 1, 2, 3
    const WHEEL: u16 = (1 << 12) | 0x0F;
    if (mask & WHEEL) == WHEEL {
        return Some(Rank::Five as u8);
    }
    None
}

/// Extracts top `n` rank indices from a 13-bit rank mask into `out`, descending.
#[inline]
fn top_ranks(mut mask: u16, n: usize, out: &mut [u8; 5]) -> usize {
    let mut count = 0;
    while count < n && mask != 0 {
        let r = 15 - mask.leading_zeros() as u8;
        out[count] = r;
        mask &= !(1u16 << r);
        count += 1;
    }
    count
}

/// Evaluates an exact 5-card hand into a comparable packed `HandScore`.
#[inline]
pub fn evaluate_5(cards: [Card; 5]) -> HandScore {
    let mut rank_counts = [0u8; 13];
    let mut rank_mask: u16 = 0;
    let first_suit = cards[0].suit();
    let mut is_flush = true;

    for c in cards {
        let r = c.rank() as usize;
        rank_counts[r] += 1;
        rank_mask |= 1u16 << r;
        if c.suit() != first_suit {
            is_flush = false;
        }
    }

    let straight_hi = find_straight_high(rank_mask);
    if is_flush {
        if let Some(hi) = straight_hi {
            if hi == Rank::Ace as u8 {
                return HandScore::pack(HandCategory::RoyalFlush, hi, 0, 0, 0, 0);
            }
            return HandScore::pack(HandCategory::StraightFlush, hi, 0, 0, 0, 0);
        }
    }

    let mut quad: Option<u8> = None;
    let mut trip: Option<u8> = None;
    let mut pair1: Option<u8> = None;
    let mut pair2: Option<u8> = None;
    let mut singles_mask: u16 = 0;

    for r in (0..13).rev() {
        match rank_counts[r] {
            4 => quad = Some(r as u8),
            3 => trip = Some(r as u8),
            2 => {
                if pair1.is_none() {
                    pair1 = Some(r as u8);
                } else {
                    pair2 = Some(r as u8);
                }
            }
            1 => singles_mask |= 1u16 << r,
            _ => {}
        }
    }

    if let Some(q) = quad {
        let k = if singles_mask != 0 {
            15 - singles_mask.leading_zeros() as u8
        } else {
            0
        };
        return HandScore::pack(HandCategory::FourOfAKind, q, k, 0, 0, 0);
    }

    if let (Some(t), Some(p)) = (trip, pair1) {
        return HandScore::pack(HandCategory::FullHouse, t, p, 0, 0, 0);
    }

    if is_flush {
        let mut ks = [0u8; 5];
        top_ranks(rank_mask, 5, &mut ks);
        return HandScore::pack(HandCategory::Flush, ks[0], ks[1], ks[2], ks[3], ks[4]);
    }

    if let Some(hi) = straight_hi {
        return HandScore::pack(HandCategory::Straight, hi, 0, 0, 0, 0);
    }

    if let Some(t) = trip {
        let mut ks = [0u8; 5];
        top_ranks(singles_mask, 2, &mut ks);
        return HandScore::pack(HandCategory::ThreeOfAKind, t, ks[0], ks[1], 0, 0);
    }

    if let (Some(p1), Some(p2)) = (pair1, pair2) {
        let k = if singles_mask != 0 {
            15 - singles_mask.leading_zeros() as u8
        } else {
            0
        };
        return HandScore::pack(HandCategory::TwoPair, p1, p2, k, 0, 0);
    }

    if let Some(p1) = pair1 {
        let mut ks = [0u8; 5];
        top_ranks(singles_mask, 3, &mut ks);
        return HandScore::pack(HandCategory::OnePair, p1, ks[0], ks[1], ks[2], 0);
    }

    let mut ks = [0u8; 5];
    top_ranks(rank_mask, 5, &mut ks);
    HandScore::pack(HandCategory::HighCard, ks[0], ks[1], ks[2], ks[3], ks[4])
}

/// Fast exact evaluator for 2..=7 cards (direct bitmask evaluation for 5–7 cards,
/// partial hand evaluation for 2–4 cards so pre-flop badges work seamlessly).
#[inline]
pub fn evaluate_best(cards: &[Card]) -> HandScore {
    let n = cards.len();
    debug_assert!((2..=7).contains(&n));

    if n == 5 {
        return evaluate_5([cards[0], cards[1], cards[2], cards[3], cards[4]]);
    }

    let mut rank_counts = [0u8; 13];
    let mut suit_counts = [0u8; 4];
    let mut suit_masks = [0u16; 4];
    let mut rank_mask: u16 = 0;

    for &c in cards {
        let r = c.rank() as usize;
        let s = c.suit() as usize;
        let bit = 1u16 << r;
        rank_counts[r] += 1;
        suit_counts[s] += 1;
        suit_masks[s] |= bit;
        rank_mask |= bit;
    }

    // Check flush / straight flush when >= 5 cards exist.
    let mut flush_suit: Option<usize> = None;
    if n >= 5 {
        for s in 0..4 {
            if suit_counts[s] >= 5 {
                flush_suit = Some(s);
                if let Some(sf_hi) = find_straight_high(suit_masks[s]) {
                    if sf_hi == Rank::Ace as u8 {
                        return HandScore::pack(HandCategory::RoyalFlush, sf_hi, 0, 0, 0, 0);
                    }
                    return HandScore::pack(HandCategory::StraightFlush, sf_hi, 0, 0, 0, 0);
                }
                break;
            }
        }
    }

    // Collect quads, trips, pairs in descending rank order.
    let mut quad: Option<u8> = None;
    let mut trip1: Option<u8> = None;
    let mut trip2: Option<u8> = None;
    let mut pair1: Option<u8> = None;
    let mut pair2: Option<u8> = None;

    for r in (0..13).rev() {
        match rank_counts[r] {
            4 => quad = Some(r as u8),
            3 => {
                if trip1.is_none() {
                    trip1 = Some(r as u8);
                } else if trip2.is_none() {
                    trip2 = Some(r as u8);
                }
            }
            2 => {
                if pair1.is_none() {
                    pair1 = Some(r as u8);
                } else if pair2.is_none() {
                    pair2 = Some(r as u8);
                }
            }
            _ => {}
        }
    }

    if let Some(q) = quad {
        let mut ks = [0u8; 5];
        top_ranks(rank_mask & !(1u16 << q), 1, &mut ks);
        return HandScore::pack(HandCategory::FourOfAKind, q, ks[0], 0, 0, 0);
    }

    if let Some(t1) = trip1 {
        let fh_pair = match (trip2, pair1) {
            (Some(t2), Some(p1)) => Some(t2.max(p1)),
            (Some(t2), None) => Some(t2),
            (None, Some(p1)) => Some(p1),
            (None, None) => None,
        };
        if let Some(p) = fh_pair {
            return HandScore::pack(HandCategory::FullHouse, t1, p, 0, 0, 0);
        }
    }

    if let Some(s) = flush_suit {
        let mut ks = [0u8; 5];
        top_ranks(suit_masks[s], 5, &mut ks);
        return HandScore::pack(HandCategory::Flush, ks[0], ks[1], ks[2], ks[3], ks[4]);
    }

    if n >= 5 {
        if let Some(hi) = find_straight_high(rank_mask) {
            return HandScore::pack(HandCategory::Straight, hi, 0, 0, 0, 0);
        }
    }

    if let Some(t1) = trip1 {
        let mut ks = [0u8; 5];
        top_ranks(rank_mask & !(1u16 << t1), 2, &mut ks);
        return HandScore::pack(HandCategory::ThreeOfAKind, t1, ks[0], ks[1], 0, 0);
    }

    if let (Some(p1), Some(p2)) = (pair1, pair2) {
        let mut ks = [0u8; 5];
        top_ranks(rank_mask & !(1u16 << p1) & !(1u16 << p2), 1, &mut ks);
        return HandScore::pack(HandCategory::TwoPair, p1, p2, ks[0], 0, 0);
    }

    if let Some(p1) = pair1 {
        let mut ks = [0u8; 5];
        top_ranks(rank_mask & !(1u16 << p1), 3, &mut ks);
        return HandScore::pack(HandCategory::OnePair, p1, ks[0], ks[1], ks[2], 0);
    }

    let mut ks = [0u8; 5];
    top_ranks(rank_mask, 5, &mut ks);
    HandScore::pack(HandCategory::HighCard, ks[0], ks[1], ks[2], ks[3], ks[4])
}

/// Brute-force evaluator iterating all C(n, 5) combinations (used to verify `evaluate_best`).
#[cfg(test)]
pub fn evaluate_combinations(cards: &[Card]) -> HandScore {
    let n = cards.len();
    assert!((5..=7).contains(&n));
    let mut best = HandScore(0);
    for a in 0..n - 4 {
        for b in a + 1..n - 3 {
            for c in b + 1..n - 2 {
                for d in c + 1..n - 1 {
                    for e in d + 1..n {
                        let s = evaluate_5([cards[a], cards[b], cards[c], cards[d], cards[e]]);
                        if s > best {
                            best = s;
                        }
                    }
                }
            }
        }
    }
    best
}

fn rank_label(idx: u8) -> &'static str {
    Rank::from_u8(idx).map(|r| r.label()).unwrap_or("?")
}

/// Human-readable RU/EN description including key ranks.
pub fn describe_hand(score: HandScore, lang: Lang) -> String {
    let cat = score.category();
    let k0 = rank_label(score.kicker(0));
    let k1 = rank_label(score.kicker(1));
    match cat {
        HandCategory::RoyalFlush => cat.name(lang).to_string(),
        HandCategory::StraightFlush | HandCategory::Straight => {
            format!("{} ({})", cat.name(lang), k0)
        }
        HandCategory::FullHouse | HandCategory::TwoPair => {
            format!("{} ({}/{})", cat.name(lang), k0, k1)
        }
        HandCategory::FourOfAKind
        | HandCategory::Flush
        | HandCategory::ThreeOfAKind
        | HandCategory::OnePair
        | HandCategory::HighCard => {
            format!("{} ({})", cat.name(lang), k0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::poker::equity::XorShift64;

    fn cards(s: &str) -> Vec<Card> {
        s.split_whitespace().map(|t| Card::parse(t).unwrap()).collect()
    }

    #[test]
    fn all_ten_categories_strictly_ordered() {
        let royal = evaluate_best(&cards("As Ks Qs Js Ts 2d 3c"));
        let sf = evaluate_best(&cards("9h 8h 7h 6h 5h As Kd"));
        let wheel_sf = evaluate_best(&cards("5d 4d 3d 2d Ad Kc Qs"));
        let quads = evaluate_best(&cards("Ac Ad Ah As Kc 2d 3h"));
        let fh = evaluate_best(&cards("Kc Kd Kh 2c 2d 9s 8h"));
        let flush = evaluate_best(&cards("As 9s 7s 4s 2s Kc Qd"));
        let straight = evaluate_best(&cards("Tc 9d 8h 7s 6c 2d 3h"));
        let wheel = evaluate_best(&cards("Ac 2d 3h 4s 5c Kd Qh"));
        let trips = evaluate_best(&cards("Qs Qd Qh 9c 4s 2d 3h"));
        let two_pair = evaluate_best(&cards("Js Jd 8c 8h As 3d 2c"));
        let one_pair = evaluate_best(&cards("Tc Td Ah Kd 9s 4c 2h"));
        let high = evaluate_best(&cards("As Kd 9c 7h 4s 3d 2c"));

        assert_eq!(royal.category(), HandCategory::RoyalFlush);
        assert_eq!(sf.category(), HandCategory::StraightFlush);
        assert_eq!(wheel_sf.category(), HandCategory::StraightFlush);
        assert_eq!(wheel_sf.kicker(0), Rank::Five as u8);
        assert_eq!(quads.category(), HandCategory::FourOfAKind);
        assert_eq!(fh.category(), HandCategory::FullHouse);
        assert_eq!(flush.category(), HandCategory::Flush);
        assert_eq!(straight.category(), HandCategory::Straight);
        assert_eq!(wheel.category(), HandCategory::Straight);
        assert_eq!(wheel.kicker(0), Rank::Five as u8);
        assert_eq!(trips.category(), HandCategory::ThreeOfAKind);
        assert_eq!(two_pair.category(), HandCategory::TwoPair);
        assert_eq!(one_pair.category(), HandCategory::OnePair);
        assert_eq!(high.category(), HandCategory::HighCard);

        assert!(royal > sf);
        assert!(sf > wheel_sf);
        assert!(wheel_sf > quads);
        assert!(quads > fh);
        assert!(fh > flush);
        assert!(flush > straight);
        assert!(straight > wheel);
        assert!(wheel > trips);
        assert!(trips > two_pair);
        assert!(two_pair > one_pair);
        assert!(one_pair > high);
    }

    #[test]
    fn exact_tiebreakers_and_kicker_rules() {
        // One pair kicker comparison
        let a = evaluate_best(&cards("As Ad Kh Qc 9s 2d 3c"));
        let b = evaluate_best(&cards("Ah Ac Kd Qs 8s 2d 3c"));
        assert!(a > b);

        // Split pot ignoring 6th and 7th card
        let c = evaluate_best(&cards("As Ad Kh Qc Js 2d 3c"));
        let d = evaluate_best(&cards("Ah Ac Kd Qs Jd 9d 8c"));
        assert_eq!(c, d);

        // Full house: two trips on board picks higher trips + second trips as pair
        let fh = evaluate_best(&cards("Ks Kd Kh 9s 9d 9c 2h"));
        assert_eq!(fh.category(), HandCategory::FullHouse);
        assert_eq!(fh.kicker(0), Rank::King as u8);
        assert_eq!(fh.kicker(1), Rank::Nine as u8);

        // Three pairs on 7 cards picks top two pairs + highest kicker
        let tp = evaluate_best(&cards("As Ad Ks Kd 9s 9d Qc"));
        assert_eq!(tp.category(), HandCategory::TwoPair);
        assert_eq!(tp.kicker(0), Rank::Ace as u8);
        assert_eq!(tp.kicker(1), Rank::King as u8);
        assert_eq!(tp.kicker(2), Rank::Queen as u8);

        // 6-card straight picks higher end
        let st = evaluate_best(&cards("9c 8d 7h 6s 5c 4d 2h"));
        assert_eq!(st.category(), HandCategory::Straight);
        assert_eq!(st.kicker(0), Rank::Nine as u8);

        // Wheel loses to 6-high straight
        let wheel = evaluate_best(&cards("Ac 2d 3h 4s 5c Kd Qh"));
        let six_hi = evaluate_best(&cards("2d 3h 4s 5c 6d Kd Qh"));
        assert!(six_hi > wheel);

        // 7-card flush picks top 5 cards of flush suit, ignores higher off-suit
        let fl = evaluate_best(&cards("As Ks Js 8s 4s 2s Qd"));
        assert_eq!(fl.category(), HandCategory::Flush);
        assert_eq!(fl.kicker(0), Rank::Ace as u8);
        assert_eq!(fl.kicker(4), Rank::Four as u8);
    }

    #[test]
    fn fast_eval_matches_all_21_combos() {
        let mut rng = XorShift64::new(0xC0FF_EE42_1337_BEEF);
        let mut deck = [0u8; 52];
        for i in 0..52 {
            deck[i] = i as u8;
        }
        let mut hand = [Card(0); 7];
        for _ in 0..4000 {
            for i in 0..7 {
                let j = i + rng.gen_range_usize(52 - i);
                deck.swap(i, j);
                hand[i] = Card(deck[i]);
            }
            for len in 5..=7 {
                let slice = &hand[..len];
                assert_eq!(
                    evaluate_best(slice),
                    evaluate_combinations(slice),
                    "Mismatch for len={len} cards={slice:?}"
                );
            }
        }
    }
}
