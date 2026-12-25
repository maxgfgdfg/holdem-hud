use std::time::Instant;

use super::card::{Card, Rank};
use super::eval::evaluate_best;
use super::Lang;

/// Lightweight deterministic `XorShift64` PRNG (no external `rand` crate).
#[derive(Clone, Debug)]
pub struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    pub const fn new(seed: u64) -> Self {
        let state = if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        };
        Self { state }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    #[inline]
    pub fn gen_range_usize(&mut self, upper: usize) -> usize {
        if upper <= 1 {
            return 0;
        }
        (self.next_u64() as usize) % upper
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EquityResult {
    pub win_pct: f64,
    pub tie_pct: f64,
    pub lose_pct: f64,
    pub equity_pct: f64,
    pub iterations: u32,
    pub elapsed_ms: f64,
}

impl Default for EquityResult {
    fn default() -> Self {
        Self {
            win_pct: 0.0,
            tie_pct: 0.0,
            lose_pct: 0.0,
            equity_pct: 0.0,
            iterations: 0,
            elapsed_ms: 0.0,
        }
    }
}

/// Runs fast Monte Carlo Texas Hold'em equity simulation vs `opponents` (clamped to `1..=8`).
pub fn simulate_equity(
    hole: [Card; 2],
    board: &[Card],
    opponents: usize,
    iterations: u32,
    seed: u64,
) -> EquityResult {
    let opps = opponents.clamp(1, 8);
    let iters = iterations.max(1);
    let board_len = board.len().min(5);
    let needed_board = 5 - board_len;

    let mut used_mask = hole[0].bit() | hole[1].bit();
    for &c in &board[..board_len] {
        used_mask |= c.bit();
    }

    let mut deck = [Card(0); 52];
    let mut deck_len = 0usize;
    for i in 0u8..52 {
        let c = Card(i);
        if (used_mask & c.bit()) == 0 {
            deck[deck_len] = c;
            deck_len += 1;
        }
    }

    let cards_to_draw = needed_board + opps * 2;
    if cards_to_draw > deck_len {
        return EquityResult::default();
    }

    let start = Instant::now();
    let mut rng = XorShift64::new(seed);
    let mut wins: u64 = 0;
    let mut ties: u64 = 0;
    let mut losses: u64 = 0;
    let mut equity_sum: f64 = 0.0;

    let mut hero_7 = [Card(0); 7];
    hero_7[0] = hole[0];
    hero_7[1] = hole[1];
    for i in 0..board_len {
        hero_7[2 + i] = board[i];
    }

    let mut opp_7 = [Card(0); 7];

    for _ in 0..iters {
        // Partial Fisher-Yates shuffle only for the cards needed this runout.
        for i in 0..cards_to_draw {
            let j = i + rng.gen_range_usize(deck_len - i);
            deck.swap(i, j);
        }

        // Fill remaining board cards.
        for i in 0..needed_board {
            hero_7[2 + board_len + i] = deck[i];
        }
        let hero_score = evaluate_best(&hero_7);

        // Copy board into opponent buffer once per runout.
        opp_7[2..7].copy_from_slice(&hero_7[2..7]);

        let mut beaten = false;
        let mut tied_with = 0u32;
        let mut cursor = needed_board;

        for _ in 0..opps {
            opp_7[0] = deck[cursor];
            opp_7[1] = deck[cursor + 1];
            cursor += 2;

            let opp_score = evaluate_best(&opp_7);
            if opp_score > hero_score {
                beaten = true;
                break;
            } else if opp_score == hero_score {
                tied_with += 1;
            }
        }

        if beaten {
            losses += 1;
        } else if tied_with == 0 {
            wins += 1;
            equity_sum += 1.0;
        } else {
            ties += 1;
            equity_sum += 1.0 / ((tied_with + 1) as f64);
        }
    }

    let total = iters as f64;
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

    EquityResult {
        win_pct: (wins as f64 / total) * 100.0,
        tie_pct: (ties as f64 / total) * 100.0,
        lose_pct: (losses as f64 / total) * 100.0,
        equity_pct: (equity_sum / total) * 100.0,
        iterations: iters,
        elapsed_ms,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreflopTier {
    Premium,
    Strong,
    Playable,
    Marginal,
    Weak,
}

impl PreflopTier {
    pub const fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (PreflopTier::Premium, Lang::Ru) => "Премиум",
            (PreflopTier::Premium, Lang::En) => "Premium",
            (PreflopTier::Strong, Lang::Ru) => "Сильная",
            (PreflopTier::Strong, Lang::En) => "Strong",
            (PreflopTier::Playable, Lang::Ru) => "Играбельная",
            (PreflopTier::Playable, Lang::En) => "Playable",
            (PreflopTier::Marginal, Lang::Ru) => "Пограничная",
            (PreflopTier::Marginal, Lang::En) => "Marginal",
            (PreflopTier::Weak, Lang::Ru) => "Слабая",
            (PreflopTier::Weak, Lang::En) => "Weak",
        }
    }

    pub const fn rgb(self) -> [u8; 3] {
        match self {
            PreflopTier::Premium => [16, 185, 129],  // emerald
            PreflopTier::Strong => [56, 189, 248],   // sky
            PreflopTier::Playable => [132, 204, 22], // lime
            PreflopTier::Marginal => [245, 158, 11], // amber
            PreflopTier::Weak => [239, 68, 68],      // crimson
        }
    }
}

pub fn preflop_notation(c1: Card, c2: Card) -> String {
    let (hi, lo) = if c1.rank() >= c2.rank() {
        (c1, c2)
    } else {
        (c2, c1)
    };
    if hi.rank() == lo.rank() {
        format!("{}{}", hi.rank().label(), lo.rank().label())
    } else if hi.suit() == lo.suit() {
        format!("{}{}s", hi.rank().label(), lo.rank().label())
    } else {
        format!("{}{}o", hi.rank().label(), lo.rank().label())
    }
}

pub fn preflop_tier(c1: Card, c2: Card) -> PreflopTier {
    let r1 = c1.rank();
    let r2 = c2.rank();
    let (hi, lo) = if r1 >= r2 { (r1, r2) } else { (r2, r1) };
    let suited = c1.suit() == c2.suit();
    let hv = hi.value();
    let lv = lo.value();
    let gap = hv - lv;

    if hi == lo {
        return match hi {
            Rank::Ace | Rank::King | Rank::Queen | Rank::Jack => PreflopTier::Premium,
            Rank::Ten | Rank::Nine => PreflopTier::Strong,
            _ => PreflopTier::Playable,
        };
    }

    if suited {
        match (hi, lo) {
            (Rank::Ace, Rank::King) => PreflopTier::Premium,
            (Rank::Ace, Rank::Queen)
            | (Rank::Ace, Rank::Jack)
            | (Rank::Ace, Rank::Ten)
            | (Rank::King, Rank::Queen)
            | (Rank::King, Rank::Jack) => PreflopTier::Strong,
            (Rank::Ace, _) => PreflopTier::Playable,
            (Rank::King, lo) if lo >= Rank::Nine => PreflopTier::Playable,
            (Rank::Queen, lo) if lo >= Rank::Nine => PreflopTier::Playable,
            (Rank::Jack, lo) if lo >= Rank::Nine => PreflopTier::Playable,
            (Rank::Ten, Rank::Nine)
            | (Rank::Ten, Rank::Eight)
            | (Rank::Nine, Rank::Eight)
            | (Rank::Nine, Rank::Seven)
            | (Rank::Eight, Rank::Seven)
            | (Rank::Eight, Rank::Six)
            | (Rank::Seven, Rank::Six)
            | (Rank::Six, Rank::Five)
            | (Rank::Five, Rank::Four) => PreflopTier::Playable,
            (Rank::King, _) => PreflopTier::Marginal,
            (Rank::Queen, lo) if lo >= Rank::Five => PreflopTier::Marginal,
            (Rank::Jack, Rank::Eight)
            | (Rank::Seven, Rank::Five)
            | (Rank::Six, Rank::Four)
            | (Rank::Five, Rank::Three) => PreflopTier::Marginal,
            _ if gap <= 2 && lv >= 4 => PreflopTier::Marginal,
            _ => PreflopTier::Weak,
        }
    } else {
        match (hi, lo) {
            (Rank::Ace, Rank::King) => PreflopTier::Premium,
            (Rank::Ace, Rank::Queen) | (Rank::Ace, Rank::Jack) | (Rank::King, Rank::Queen) => {
                PreflopTier::Strong
            }
            (Rank::Ace, Rank::Ten)
            | (Rank::Ace, Rank::Nine)
            | (Rank::King, Rank::Jack)
            | (Rank::King, Rank::Ten)
            | (Rank::Queen, Rank::Jack)
            | (Rank::Queen, Rank::Ten)
            | (Rank::Jack, Rank::Ten) => PreflopTier::Playable,
            (Rank::Ace, _) => PreflopTier::Marginal,
            (Rank::King, Rank::Nine)
            | (Rank::King, Rank::Eight)
            | (Rank::Queen, Rank::Nine)
            | (Rank::Jack, Rank::Nine)
            | (Rank::Ten, Rank::Nine)
            | (Rank::Ten, Rank::Eight)
            | (Rank::Nine, Rank::Eight)
            | (Rank::Eight, Rank::Seven)
            | (Rank::Seven, Rank::Six) => PreflopTier::Marginal,
            _ => PreflopTier::Weak,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(s: &str) -> Card {
        Card::parse(s).unwrap()
    }

    #[test]
    fn aa_vs_random_and_sanity_vs_72o() {
        let aa = simulate_equity([c("As"), c("Ah")], &[], 1, 20_000, 12345);
        assert!(
            (82.0..=88.5).contains(&aa.equity_pct),
            "AA vs 1 random should be ~85%, got {:.2}%",
            aa.equity_pct
        );

        let junk = simulate_equity([c("7c"), c("2d")], &[], 1, 20_000, 12345);
        assert!(
            (30.0..=39.0).contains(&junk.equity_pct),
            "72o vs 1 random should be ~34-35%, got {:.2}%",
            junk.equity_pct
        );

        assert!(aa.equity_pct > junk.equity_pct + 45.0);
        let sum = aa.win_pct + aa.tie_pct + aa.lose_pct;
        assert!((sum - 100.0).abs() < 1e-6);
    }

    #[test]
    fn preflop_multiway_equity_drops_with_more_opponents() {
        let eq1 = simulate_equity([c("As"), c("Ks")], &[], 1, 10_000, 777).equity_pct;
        let eq4 = simulate_equity([c("As"), c("Ks")], &[], 4, 10_000, 777).equity_pct;
        let eq8 = simulate_equity([c("As"), c("Ks")], &[], 8, 10_000, 777).equity_pct;
        assert!(eq1 > eq4);
        assert!(eq4 > eq8);
    }

    #[test]
    fn completed_board_nut_hand_has_100_percent() {
        let res = simulate_equity(
            [c("As"), c("Ks")],
            &[c("Qs"), c("Js"), c("Ts"), c("2d"), c("3c")],
            3,
            2_000,
            42,
        );
        assert!((res.win_pct - 100.0).abs() < 1e-6);
        assert!((res.equity_pct - 100.0).abs() < 1e-6);
    }

    #[test]
    fn preflop_tiers_and_notation() {
        assert_eq!(preflop_notation(c("Kh"), c("Ah")), "AKs");
        assert_eq!(preflop_notation(c("Qd"), c("Jc")), "QJo");
        assert_eq!(preflop_notation(c("Ts"), c("Th")), "1010");
        assert_eq!(preflop_notation(c("10s"), c("10h")), "1010");
        assert_eq!(preflop_notation(c("As"), c("10s")), "A10s");
        assert_eq!(preflop_tier(c("As"), c("Ad")), PreflopTier::Premium);
        assert_eq!(preflop_tier(c("As"), c("Qs")), PreflopTier::Strong);
        assert_eq!(preflop_tier(c("7s"), c("6s")), PreflopTier::Playable);
        assert_eq!(preflop_tier(c("7c"), c("2d")), PreflopTier::Weak);
    }
}
