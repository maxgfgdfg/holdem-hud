use crate::poker::{ActionRec, Card};

pub const MAX_HISTORY: usize = 25;

#[derive(Clone, Debug, PartialEq)]
pub struct HistoryEntry {
    pub slots: [Option<Card>; 7],
    pub opponents: usize,
    pub pot: f64,
    pub call: f64,
    pub equity_pct: f64,
    pub call_ev: f64,
    pub action: ActionRec,
}

impl HistoryEntry {
    pub fn hole_summary(&self) -> String {
        let mut parts = Vec::with_capacity(2);
        for c in self.slots[0..2].iter().flatten() {
            parts.push(c.format_pretty());
        }
        parts.join(" ")
    }

    pub fn board_summary(&self) -> String {
        let mut parts = Vec::with_capacity(5);
        for c in self.slots[2..7].iter().flatten() {
            parts.push(c.format_pretty());
        }
        parts.join(" ")
    }

    fn same_spot(&self, other: &Self) -> bool {
        self.slots == other.slots
            && self.opponents == other.opponents
            && (self.pot - other.pot).abs() < 1e-6
            && (self.call - other.call).abs() < 1e-6
    }
}

#[derive(Clone, Debug, Default)]
pub struct HandHistory {
    entries: Vec<HistoryEntry>,
}

impl HandHistory {
    pub fn entries(&self) -> &[HistoryEntry] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Archives a hand at the front (newest first) when both hole cards are present,
    /// avoiding duplicate back-to-back entries and capping length at `MAX_HISTORY`.
    pub fn push(&mut self, entry: HistoryEntry) -> bool {
        if entry.slots[0].is_none() || entry.slots[1].is_none() {
            return false;
        }
        if self.entries.first().is_some_and(|head| head.same_spot(&entry)) {
            return false;
        }
        self.entries.insert(0, entry);
        if self.entries.len() > MAX_HISTORY {
            self.entries.truncate(MAX_HISTORY);
        }
        true
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Returns the index of the last filled card slot (River -> Turn -> Flop 3..1 -> Hole 2 -> Hole 1).
pub fn last_filled_slot(slots: &[Option<Card>; 7]) -> Option<usize> {
    (0..7).rev().find(|&i| slots[i].is_some())
}

/// Computes a rounded pot-fraction bet/call amount (1 decimal place, clamped >= 0).
pub fn pot_fraction_call(pot: f64, num: f64, den: f64) -> f64 {
    if den <= 0.0 {
        return 0.0;
    }
    let raw = (pot.max(0.0) * num) / den;
    ((raw * 10.0).round() / 10.0).clamp(0.0, 10_000_000.0)
}

/// Formats compact chip counts (`100`, `1.5K`, `12.5K`).
pub fn format_chip_compact(val: f64) -> String {
    let v = val.max(0.0);
    if v >= 1000.0 {
        let k = v / 1000.0;
        if (k - k.round()).abs() < 0.05 {
            format!("{:.0}K", k.round())
        } else {
            format!("{:.1}K", k)
        }
    } else if (v - v.round()).abs() < 0.05 {
        format!("{:.0}", v.round())
    } else {
        format!("{:.1}", v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(s: &str) -> Card {
        Card::parse(s).unwrap()
    }

    fn sample_entry(h1: &str, h2: &str, pot: f64, call: f64) -> HistoryEntry {
        HistoryEntry {
            slots: [Some(c(h1)), Some(c(h2)), None, None, None, None, None],
            opponents: 1,
            pot,
            call,
            equity_pct: 55.0,
            call_ev: 12.5,
            action: ActionRec::CallPlusEv,
        }
    }

    #[test]
    fn history_caps_at_25_and_skips_incomplete_or_duplicate() {
        let mut h = HandHistory::default();
        assert!(h.is_empty());

        // Incomplete hole cards skipped
        let mut incomplete = sample_entry("As", "Kh", 100.0, 50.0);
        incomplete.slots[1] = None;
        assert!(!h.push(incomplete));
        assert!(h.is_empty());

        // Consecutive duplicate skipped
        assert!(h.push(sample_entry("As", "Kh", 100.0, 50.0)));
        assert!(!h.push(sample_entry("As", "Kh", 100.0, 50.0)));
        assert_eq!(h.len(), 1);

        // Push 30 distinct entries; newest stays at index 0 and len caps at 25
        for i in 1..=30 {
            assert!(h.push(sample_entry("As", "Kh", 100.0 + i as f64, 50.0)));
        }
        assert_eq!(h.len(), MAX_HISTORY);
        assert!((h.entries()[0].pot - 130.0).abs() < 1e-6);
        assert!((h.entries()[MAX_HISTORY - 1].pot - 106.0).abs() < 1e-6);

        h.clear();
        assert!(h.is_empty());
    }

    #[test]
    fn last_filled_slot_walks_backwards() {
        let mut slots = [None; 7];
        assert_eq!(last_filled_slot(&slots), None);

        slots[0] = Some(c("As"));
        assert_eq!(last_filled_slot(&slots), Some(0));

        slots[1] = Some(c("Kh"));
        slots[2] = Some(c("Td"));
        slots[6] = Some(c("2c"));
        assert_eq!(last_filled_slot(&slots), Some(6));

        slots[6] = None;
        assert_eq!(last_filled_slot(&slots), Some(2));
    }

    #[test]
    fn pot_fraction_and_compact_chip_formatting() {
        assert!((pot_fraction_call(100.0, 1.0, 3.0) - 33.3).abs() < 1e-6);
        assert!((pot_fraction_call(100.0, 1.0, 2.0) - 50.0).abs() < 1e-6);
        assert!((pot_fraction_call(100.0, 2.0, 3.0) - 66.7).abs() < 1e-6);
        assert!((pot_fraction_call(100.0, 1.0, 1.0) - 100.0).abs() < 1e-6);
        assert!((pot_fraction_call(100.0, 2.0, 1.0) - 200.0).abs() < 1e-6);
        assert_eq!(pot_fraction_call(-50.0, 1.0, 2.0), 0.0);

        assert_eq!(format_chip_compact(0.0), "0");
        assert_eq!(format_chip_compact(250.0), "250");
        assert_eq!(format_chip_compact(1000.0), "1K");
        assert_eq!(format_chip_compact(1500.0), "1.5K");
    }
}
