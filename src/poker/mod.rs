pub mod card;
pub mod coach;
pub mod equity;
pub mod eval;
pub mod odds;
pub mod outs;

pub use card::{parse_hand_input, Card, Rank, Suit};
pub use coach::{coach_postflop, coach_preflop, CoachAdvice, HAND_RANKINGS};
pub use equity::{preflop_notation, preflop_tier, simulate_equity, EquityResult};
pub use eval::{describe_hand, evaluate_best, HandCategory};
pub use odds::{compute_odds, ActionRec, OddsResult};
pub use outs::{compute_outs, OutsReport};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Ru,
    En,
}
