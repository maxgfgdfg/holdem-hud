use super::Lang;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionRec {
    RaiseValue,
    CallPlusEv,
    Borderline,
    FoldMinusEv,
}

impl ActionRec {
    pub const fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (ActionRec::RaiseValue, Lang::Ru) => "РЕЙЗ / ВЭЛЬЮ",
            (ActionRec::RaiseValue, Lang::En) => "RAISE / VALUE",
            (ActionRec::CallPlusEv, Lang::Ru) => "КОЛЛ (+EV)",
            (ActionRec::CallPlusEv, Lang::En) => "CALL (+EV)",
            (ActionRec::Borderline, Lang::Ru) => "ПОГРАНИЧНО",
            (ActionRec::Borderline, Lang::En) => "BORDERLINE",
            (ActionRec::FoldMinusEv, Lang::Ru) => "ФОЛД (-EV)",
            (ActionRec::FoldMinusEv, Lang::En) => "FOLD (-EV)",
        }
    }

    pub const fn rgb(self) -> [u8; 3] {
        match self {
            ActionRec::RaiseValue => [16, 185, 129],  // emerald
            ActionRec::CallPlusEv => [56, 189, 248],  // crisp sky-blue
            ActionRec::Borderline => [245, 158, 11],  // amber
            ActionRec::FoldMinusEv => [239, 68, 68],  // crimson
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OddsResult {
    pub pot: f64,
    pub call: f64,
    pub total_pot_after_call: f64,
    pub pot_odds_pct: f64,
    pub required_equity_pct: f64,
    pub equity_pct: f64,
    pub edge_pct: f64,
    pub call_ev: f64,
    pub action: ActionRec,
}

/// Computes pot odds, required equity, call EV, and action recommendation.
///
/// Here `pot` is the current pot displayed on screen (including the opponent's bet)
/// and `call` is the amount required to call. Thus:
/// - `pot_odds = call / (pot + call)`
/// - `call_ev  = equity * (pot + call) - call` (equivalently `equity * pot - (1 - equity) * call`)
/// so `call_ev == 0.0` precisely when `equity == pot_odds`.
pub fn compute_odds(equity_pct: f64, pot: f64, call: f64) -> OddsResult {
    let pot = pot.max(0.0);
    let call = call.max(0.0);
    let equity = (equity_pct / 100.0).clamp(0.0, 1.0);
    let total_pot_after_call = pot + call;

    let pot_odds_pct = if call > 0.0 && total_pot_after_call > 0.0 {
        (call / total_pot_after_call) * 100.0
    } else {
        0.0
    };
    let required_equity_pct = pot_odds_pct;
    let edge_pct = equity_pct - required_equity_pct;
    let call_ev = equity * total_pot_after_call - call;

    let action = if call <= 0.0 {
        if equity_pct >= 65.0 {
            ActionRec::RaiseValue
        } else if equity_pct >= 35.0 {
            ActionRec::CallPlusEv
        } else {
            ActionRec::Borderline
        }
    } else if equity_pct >= 62.0 && edge_pct >= 12.0 {
        ActionRec::RaiseValue
    } else if edge_pct > 2.5 {
        ActionRec::CallPlusEv
    } else if edge_pct >= -2.5 {
        ActionRec::Borderline
    } else {
        ActionRec::FoldMinusEv
    };

    OddsResult {
        pot,
        call,
        total_pot_after_call,
        pot_odds_pct,
        required_equity_pct,
        equity_pct,
        edge_pct,
        call_ev,
        action,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakeven_pot_odds_equals_zero_ev() {
        // Pot 100, Call 50 -> pot odds = 50 / 150 = 33.3333...%
        let r = compute_odds(100.0 / 3.0, 100.0, 50.0);
        assert!((r.pot_odds_pct - 100.0 / 3.0).abs() < 1e-6);
        assert!((r.required_equity_pct - r.pot_odds_pct).abs() < 1e-6);
        assert!(r.call_ev.abs() < 1e-6);
        assert_eq!(r.action, ActionRec::Borderline);
    }

    #[test]
    fn positive_and_negative_ev_recommendations() {
        let raise = compute_odds(72.0, 100.0, 50.0);
        assert_eq!(raise.action, ActionRec::RaiseValue);
        assert!(raise.call_ev > 50.0);

        let call_ok = compute_odds(45.0, 100.0, 50.0);
        assert_eq!(call_ok.action, ActionRec::CallPlusEv);
        assert!((call_ok.call_ev - 17.5).abs() < 1e-6); // 0.45 * 150 - 50 = 17.5

        let fold = compute_odds(20.0, 100.0, 50.0);
        assert_eq!(fold.action, ActionRec::FoldMinusEv);
        assert!((fold.call_ev + 20.0).abs() < 1e-6); // 0.20 * 150 - 50 = -20.0
    }

    #[test]
    fn free_check_never_recommends_fold() {
        let free = compute_odds(15.0, 100.0, 0.0);
        assert_eq!(free.pot_odds_pct, 0.0);
        assert_eq!(free.call_ev, 15.0);
        assert_eq!(free.action, ActionRec::Borderline);
    }
}
