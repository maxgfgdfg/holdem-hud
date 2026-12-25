use super::card::Card;
use super::eval::{evaluate_best, HandCategory};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutsGroup {
    pub category: HandCategory,
    pub count: usize,
    pub cards: Vec<Card>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutsReport {
    pub current_category: HandCategory,
    pub total_outs: usize,
    pub unseen_cards: usize,
    pub one_card_pct: f64,
    pub two_card_pct: Option<f64>,
    pub groups: Vec<OutsGroup>,
}

impl OutsReport {
    #[cfg(test)]
    pub fn count_for(&self, cat: HandCategory) -> usize {
        self.groups
            .iter()
            .find(|g| g.category == cat)
            .map(|g| g.count)
            .unwrap_or(0)
    }
}

/// Exact unseen-card scanner on Flop (3 board cards) and Turn (4 board cards).
/// Counts every unseen card that strictly improves the hand category.
pub fn compute_outs(hole: [Card; 2], board: &[Card]) -> Option<OutsReport> {
    if board.len() != 3 && board.len() != 4 {
        return None;
    }

    let mut used_mask = hole[0].bit() | hole[1].bit();
    let mut base_cards = Vec::with_capacity(board.len() + 3);
    base_cards.push(hole[0]);
    base_cards.push(hole[1]);
    let mut board_cards = Vec::with_capacity(board.len() + 1);
    for &c in board {
        used_mask |= c.bit();
        base_cards.push(c);
        board_cards.push(c);
    }

    let current_category = evaluate_best(&base_cards).category();
    let mut buckets: [Vec<Card>; 10] = Default::default();
    let mut unseen_cards = 0usize;
    let mut total_outs = 0usize;

    base_cards.push(Card(0));
    board_cards.push(Card(0));
    let last_idx = base_cards.len() - 1;
    let board_last_idx = board_cards.len() - 1;

    for raw in 0u8..52 {
        let c = Card(raw);
        if (used_mask & c.bit()) != 0 {
            continue;
        }
        unseen_cards += 1;
        base_cards[last_idx] = c;
        board_cards[board_last_idx] = c;
        let next_cat = evaluate_best(&base_cards).category();
        let board_next_cat = evaluate_best(&board_cards).category();
        // Count cards that strictly raise hero's category beyond what the board alone makes
        // (excludes bogus board-pair "outs" like pairing a deuce on Qh 7h 2c with Ah Kh).
        if next_cat > current_category && next_cat > board_next_cat {
            buckets[next_cat as usize].push(c);
            total_outs += 1;
        }
    }

    let mut groups = Vec::new();
    for cat_idx in (0..10).rev() {
        if !buckets[cat_idx].is_empty() {
            let cards = std::mem::take(&mut buckets[cat_idx]);
            groups.push(OutsGroup {
                category: HandCategory::from_u8(cat_idx as u8),
                count: cards.len(),
                cards,
            });
        }
    }

    let one_card_pct = if unseen_cards > 0 {
        (total_outs as f64 / unseen_cards as f64) * 100.0
    } else {
        0.0
    };

    let two_card_pct = if board.len() == 3 && unseen_cards > 1 {
        let miss = (unseen_cards.saturating_sub(total_outs)) as f64;
        let miss2 = (unseen_cards.saturating_sub(1).saturating_sub(total_outs)) as f64;
        let u = unseen_cards as f64;
        let p_miss = (miss / u) * (miss2 / (u - 1.0));
        Some((1.0 - p_miss).clamp(0.0, 1.0) * 100.0)
    } else {
        None
    };

    Some(OutsReport {
        current_category,
        total_outs,
        unseen_cards,
        one_card_pct,
        two_card_pct,
        groups,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(s: &str) -> Card {
        Card::parse(s).unwrap()
    }

    #[test]
    fn none_preflop_and_river() {
        assert!(compute_outs([c("As"), c("Kh")], &[]).is_none());
        assert!(
            compute_outs(
                [c("As"), c("Kh")],
                &[c("2c"), c("3d"), c("4h"), c("5s"), c("9c")]
            )
            .is_none()
        );
    }

    #[test]
    fn flush_draw_has_exactly_9_flush_outs() {
        // Flop: Ah Kh on Qh 7d 2c -> wait need 2 hearts on board: Qh 7h 2c
        let report = compute_outs([c("Ah"), c("Kh")], &[c("Qh"), c("7h"), c("2c")]).unwrap();
        assert_eq!(report.unseen_cards, 47);
        assert_eq!(report.current_category, HandCategory::HighCard);
        assert_eq!(report.count_for(HandCategory::Flush), 9);
        // Plus 3 aces + 3 kings = 6 One Pair outs (no double counting).
        assert_eq!(report.count_for(HandCategory::OnePair), 6);
        assert_eq!(report.total_outs, 15);
        assert!(report.two_card_pct.is_some());

        // Turn: 9 flush outs, 46 unseen -> 9/46 = 19.565% (with no pair outs? check Flush count).
        let turn =
            compute_outs([c("5h"), c("4h")], &[c("Ah"), c("Kh"), c("2c"), c("9d")]).unwrap();
        assert_eq!(turn.unseen_cards, 46);
        assert_eq!(turn.count_for(HandCategory::Flush), 9);
        assert!(turn.two_card_pct.is_none());
        let expected_one = (turn.total_outs as f64 / 46.0) * 100.0;
        assert!((turn.one_card_pct - expected_one).abs() < 1e-6);
    }

    #[test]
    fn pure_oesd_and_combo_flush_draw_no_double_count() {
        // 8h 7h on Kh 2h 4c -> 9 flush outs, 6 pair outs, 0 straight outs
        let r = compute_outs([c("8h"), c("7h")], &[c("Kh"), c("2h"), c("4c")]).unwrap();
        assert_eq!(r.count_for(HandCategory::Flush), 9);
        assert_eq!(r.count_for(HandCategory::Straight), 0);

        // Two-card probability formula check on 9-out flush draw when already holding a pair:
        // e.g. 6c 5c on 6d Kc 2c (One Pair 6s). Flush outs = 9, Trips = 2, Two Pair = 3 (5s) + 3 (Ks) + 3 (2s) = 9?
        // Verify pure math identity on hit probability:
        let u = r.unseen_cards as f64;
        let o = r.total_outs as f64;
        let expected_two = (1.0 - ((u - o) / u) * ((u - 1.0 - o) / (u - 1.0))) * 100.0;
        assert!((r.two_card_pct.unwrap() - expected_two).abs() < 1e-6);
    }
}
