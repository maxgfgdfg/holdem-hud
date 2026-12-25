use eframe::egui::{
    self, Align, Color32, Event, FontId, Key, Layout, Margin, Modifiers, RichText, Rounding,
    ScrollArea, Stroke, Vec2,
};

use crate::history::{format_chip_compact, last_filled_slot, pot_fraction_call, HandHistory, HistoryEntry};
use crate::poker::{
    coach_postflop, coach_preflop, compute_odds, compute_outs, describe_hand, evaluate_best,
    parse_hand_input, preflop_notation, preflop_tier, simulate_equity, Card, CoachAdvice,
    EquityResult, HandCategory, Lang, OddsResult, OutsReport, Rank, Suit, HAND_RANKINGS,
};

pub const FULL_SIZE: [f32; 2] = [512.0, 668.0];
pub const COMPACT_SIZE: [f32; 2] = [464.0, 386.0];
const HISTORY_EXPAND_H: f32 = 152.0;
const CHEATSHEET_EXPAND_H: f32 = 210.0;
const PRO_DETAILS_EXPAND_H: f32 = 76.0;
const DEFAULT_ITERATIONS: u32 = 20_000;
const QUICK_INPUT_ID: &str = "quick_card_input";

#[derive(Clone, PartialEq, Eq)]
struct CacheKey {
    slots: [Option<Card>; 7],
    opponents: usize,
    iterations: u32,
}

pub struct HoldemHudApp {
    lang: Lang,
    always_on_top: bool,
    opacity: f32,
    compact: bool,
    beginner_mode: bool,
    pro_details_open: bool,
    cheatsheet_open: bool,
    history_open: bool,

    /// [Hole1, Hole2, Flop1, Flop2, Flop3, Turn, River]
    slots: [Option<Card>; 7],
    active_slot: usize,
    quick_input: String,
    input_error: Option<String>,
    focus_quick_input: bool,

    opponents: usize,
    pot: f64,
    call: f64,
    iterations: u32,
    sim_nonce: u64,

    history: HandHistory,

    cache_key: Option<CacheKey>,
    cached_equity: Option<EquityResult>,
    cached_outs: Option<OutsReport>,
    cached_category: Option<HandCategory>,
    cached_hand_ru: Option<String>,
    cached_hand_en: Option<String>,
}

impl Default for HoldemHudApp {
    fn default() -> Self {
        Self {
            lang: Lang::Ru,
            always_on_top: true,
            opacity: 0.93,
            compact: false,
            beginner_mode: true,
            pro_details_open: false,
            cheatsheet_open: false,
            history_open: false,
            slots: [None; 7],
            active_slot: 0,
            quick_input: String::new(),
            input_error: None,
            focus_quick_input: false,
            opponents: 1,
            pot: 100.0,
            call: 25.0,
            iterations: DEFAULT_ITERATIONS,
            sim_nonce: 0x51A7_E9C3_2026_0001,
            history: HandHistory::default(),
            cache_key: None,
            cached_equity: None,
            cached_outs: None,
            cached_category: None,
            cached_hand_ru: None,
            cached_hand_en: None,
        }
    }
}

impl HoldemHudApp {
    fn target_window_size(&self) -> Vec2 {
        let base = if self.compact {
            COMPACT_SIZE
        } else {
            FULL_SIZE
        };
        let mut extra_h = 0.0;
        if self.history_open {
            extra_h += HISTORY_EXPAND_H;
        }
        if self.cheatsheet_open {
            extra_h += CHEATSHEET_EXPAND_H;
        }
        if self.beginner_mode && self.pro_details_open {
            extra_h += PRO_DETAILS_EXPAND_H;
        }
        Vec2::new(base[0], (base[1] + extra_h).min(1020.0))
    }

    fn hole(&self) -> Option<[Card; 2]> {
        match (self.slots[0], self.slots[1]) {
            (Some(a), Some(b)) => Some([a, b]),
            _ => None,
        }
    }

    fn board(&self) -> Vec<Card> {
        self.slots[2..7].iter().filter_map(|&c| c).collect()
    }

    fn sync_quick_input(&mut self) {
        let h: Vec<String> = self.slots[0..2]
            .iter()
            .filter_map(|c| c.map(Card::format_short))
            .collect();
        let b: Vec<String> = self.slots[2..7]
            .iter()
            .filter_map(|c| c.map(Card::format_short))
            .collect();
        if h.is_empty() && b.is_empty() {
            self.quick_input.clear();
        } else if b.is_empty() {
            self.quick_input = h.join(" ");
        } else {
            self.quick_input = format!("{} | {}", h.join(" "), b.join(" "));
        }
    }

    fn next_empty_slot(&self, from: usize) -> usize {
        for offset in 0..7 {
            let idx = (from + offset) % 7;
            if self.slots[idx].is_none() {
                return idx;
            }
        }
        from.min(6)
    }

    fn toggle_card(&mut self, card: Card) {
        self.input_error = None;
        if let Some(pos) = self.slots.iter().position(|&c| c == Some(card)) {
            self.slots[pos] = None;
            self.active_slot = pos;
            self.sync_quick_input();
            self.invalidate_cache();
            return;
        }
        let target = if self.slots[self.active_slot].is_none() {
            self.active_slot
        } else {
            self.next_empty_slot(self.active_slot)
        };
        if self.slots[target].is_none() {
            self.slots[target] = Some(card);
            self.active_slot = self.next_empty_slot((target + 1) % 7);
            self.sync_quick_input();
            self.invalidate_cache();
        }
    }

    fn clear_slot(&mut self, idx: usize) {
        self.input_error = None;
        self.slots[idx] = None;
        self.active_slot = idx;
        self.sync_quick_input();
        self.invalidate_cache();
    }

    fn pop_last_card(&mut self) {
        if let Some(idx) = last_filled_slot(&self.slots) {
            self.clear_slot(idx);
        }
    }

    fn archive_current_hand(&mut self) {
        if self.hole().is_none() {
            return;
        }
        self.ensure_computed();
        if let Some(eq) = self.cached_equity {
            let odds = compute_odds(eq.equity_pct, self.pot, self.call);
            self.history.push(HistoryEntry {
                slots: self.slots,
                opponents: self.opponents,
                pot: self.pot,
                call: self.call,
                equity_pct: eq.equity_pct,
                call_ev: odds.call_ev,
                action: odds.action,
            });
        }
    }

    fn load_history_entry(&mut self, entry: HistoryEntry) {
        self.slots = entry.slots;
        self.opponents = entry.opponents.clamp(1, 8);
        self.pot = entry.pot.max(0.0);
        self.call = entry.call.max(0.0);
        self.active_slot = self.next_empty_slot(0);
        self.input_error = None;
        self.sync_quick_input();
        self.invalidate_cache();
    }

    fn new_hand(&mut self) {
        self.archive_current_hand();
        self.slots = [None; 7];
        self.active_slot = 0;
        self.quick_input.clear();
        self.input_error = None;
        self.sim_nonce = self.sim_nonce.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.invalidate_cache();
    }

    fn apply_quick_input(&mut self) {
        match parse_hand_input(&self.quick_input, self.lang) {
            Ok((hole, board)) => {
                self.slots = [None; 7];
                for (i, c) in hole.into_iter().enumerate() {
                    self.slots[i] = Some(c);
                }
                for (i, c) in board.into_iter().enumerate() {
                    self.slots[2 + i] = Some(c);
                }
                self.active_slot = self.next_empty_slot(0);
                self.input_error = None;
                self.sync_quick_input();
                self.invalidate_cache();
            }
            Err(err) => {
                self.input_error = Some(err);
            }
        }
    }

    fn handle_hotkeys(&mut self, ctx: &egui::Context) {
        let typing = ctx.wants_keyboard_input();

        let new_hand_pressed = ctx.input_mut(|i| {
            i.consume_key(Modifiers::NONE, Key::Escape)
                || i.consume_key(Modifiers::CTRL, Key::R)
                || i.consume_key(Modifiers::COMMAND, Key::R)
        });
        if new_hand_pressed {
            ctx.memory_mut(|m| {
                if let Some(id) = m.focused() {
                    m.surrender_focus(id);
                }
            });
            self.new_hand();
            return;
        }

        if typing {
            return;
        }

        let slash_pressed = ctx.input_mut(|i| {
            let hit = i.consume_key(Modifiers::NONE, Key::Slash);
            if hit {
                i.events.retain(|e| !matches!(e, Event::Text(s) if s == "/"));
            }
            hit
        });
        if slash_pressed {
            if self.compact {
                self.compact = false;
                let size = self.target_window_size();
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
            }
            self.focus_quick_input = true;
            return;
        }

        let backspace_pressed = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Backspace));
        if backspace_pressed {
            self.pop_last_card();
        }
    }

    fn invalidate_cache(&mut self) {
        self.cache_key = None;
    }

    fn ensure_computed(&mut self) {
        let key = CacheKey {
            slots: self.slots,
            opponents: self.opponents,
            iterations: self.iterations,
        };
        if self.cache_key.as_ref() == Some(&key) {
            return;
        }

        self.cache_key = Some(key);
        self.cached_equity = None;
        self.cached_outs = None;
        self.cached_category = None;
        self.cached_hand_ru = None;
        self.cached_hand_en = None;

        if let Some(hole) = self.hole() {
            let board = self.board();
            let seed = self.mix_seed(hole, &board);
            self.cached_equity = Some(simulate_equity(
                hole,
                &board,
                self.opponents,
                self.iterations,
                seed,
            ));

            if board.len() == 3 || board.len() == 4 {
                self.cached_outs = compute_outs(hole, &board);
            }

            let mut all = Vec::with_capacity(2 + board.len());
            all.push(hole[0]);
            all.push(hole[1]);
            all.extend_from_slice(&board);
            let score = evaluate_best(&all);
            self.cached_category = Some(score.category());
            self.cached_hand_ru = Some(describe_hand(score, Lang::Ru));
            self.cached_hand_en = Some(describe_hand(score, Lang::En));
        }
    }

    fn mix_seed(&self, hole: [Card; 2], board: &[Card]) -> u64 {
        let mut h = self.sim_nonce ^ ((self.opponents as u64) << 40);
        for c in hole.iter().chain(board.iter()) {
            h = h.rotate_left(7) ^ (c.raw() as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        }
        h
    }

    fn scale_alpha(&self, base: u8) -> u8 {
        ((base as f32) * self.opacity).round().clamp(40.0, 255.0) as u8
    }

    fn bg_obsidian(&self) -> Color32 {
        Color32::from_rgba_unmultiplied(11, 15, 22, self.scale_alpha(255))
    }

    fn bg_panel(&self) -> Color32 {
        Color32::from_rgba_unmultiplied(19, 25, 36, self.scale_alpha(245))
    }

    fn border_subtle(&self) -> Color32 {
        Color32::from_rgba_unmultiplied(51, 65, 85, self.scale_alpha(220))
    }

    fn t<'a>(&self, ru: &'a str, en: &'a str) -> &'a str {
        match self.lang {
            Lang::Ru => ru,
            Lang::En => en,
        }
    }

    fn draw_header(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let header_h = 32.0;
        let (rect, resp) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), header_h),
            egui::Sense::drag(),
        );
        if resp.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        let painter = ui.painter();
        painter.rect_filled(
            rect,
            Rounding {
                nw: 12.0,
                ne: 12.0,
                sw: 0.0,
                se: 0.0,
            },
            Color32::from_rgba_unmultiplied(15, 21, 31, self.scale_alpha(255)),
        );
        painter.line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0_f32, self.border_subtle()),
        );

        let mut child_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink2(Vec2::new(10.0, 0.0)))
                .layout(Layout::left_to_right(Align::Center)),
        );

        child_ui.label(
            RichText::new("♦")
                .size(14.0)
                .color(Color32::from_rgb(16, 185, 129)),
        );
        child_ui.add_space(4.0);
        child_ui.label(
            RichText::new("HOLD'EM HUD")
                .size(12.0)
                .strong()
                .color(Color32::from_rgb(241, 245, 249)),
        );

        child_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 3.0;

            let close_btn = egui::Button::new(
                RichText::new("×")
                    .size(14.0)
                    .color(Color32::from_rgb(248, 113, 113)),
            )
            .fill(Color32::from_rgba_unmultiplied(127, 29, 29, self.scale_alpha(90)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(127, 29, 29)))
            .rounding(Rounding::same(5.0))
            .min_size(Vec2::new(22.0, 20.0));
            if ui
                .add(close_btn)
                .on_hover_text(self.t("Закрыть", "Close"))
                .clicked()
            {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }

            let min_btn = egui::Button::new(
                RichText::new("–")
                    .size(13.0)
                    .color(Color32::from_rgb(203, 213, 225)),
            )
            .fill(Color32::from_rgba_unmultiplied(30, 41, 59, self.scale_alpha(200)))
            .stroke(Stroke::new(1.0_f32, self.border_subtle()))
            .rounding(Rounding::same(5.0))
            .min_size(Vec2::new(22.0, 20.0));
            if ui
                .add(min_btn)
                .on_hover_text(self.t("Свернуть", "Minimize"))
                .clicked()
            {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }

            let lang_label = match self.lang {
                Lang::Ru => "RU",
                Lang::En => "EN",
            };
            let lang_btn = pill_button(
                lang_label,
                false,
                Color32::from_rgb(56, 189, 248),
                self.scale_alpha(210),
                Vec2::new(26.0, 20.0),
            );
            if ui
                .add(lang_btn)
                .on_hover_text(self.t("Переключить язык", "Switch language"))
                .clicked()
            {
                self.lang = match self.lang {
                    Lang::Ru => Lang::En,
                    Lang::En => Lang::Ru,
                };
            }

            let mode_label = if self.compact {
                self.t("ПОЛН", "FULL")
            } else {
                self.t("МИНИ", "MINI")
            };
            let mode_btn = pill_button(
                mode_label,
                self.compact,
                Color32::from_rgb(245, 158, 11),
                self.scale_alpha(210),
                Vec2::new(38.0, 20.0),
            );
            if ui
                .add(mode_btn)
                .on_hover_text(self.t("Компактный режим HUD", "Compact HUD mode"))
                .clicked()
            {
                self.compact = !self.compact;
                let size = self.target_window_size();
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
            }

            let pin_btn = pill_button(
                "PIN",
                self.always_on_top,
                Color32::from_rgb(16, 185, 129),
                self.scale_alpha(210),
                Vec2::new(28.0, 20.0),
            );
            if ui
                .add(pin_btn)
                .on_hover_text(self.t("Поверх всех окон", "Always on top"))
                .clicked()
            {
                self.always_on_top = !self.always_on_top;
                let level = if self.always_on_top {
                    egui::WindowLevel::AlwaysOnTop
                } else {
                    egui::WindowLevel::Normal
                };
                ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            }

            // 1-click Hand Rankings Cheat Sheet toggle
            let sheet_btn = pill_button(
                self.t("Шпаргалка", "Hands"),
                self.cheatsheet_open,
                Color32::from_rgb(192, 132, 252),
                self.scale_alpha(210),
                Vec2::new(48.0, 20.0),
            );
            if ui
                .add(sheet_btn)
                .on_hover_text(self.t(
                    "Шпаргалка комбинаций (Роял-флеш → Старшая карта)",
                    "Hand rankings cheat sheet (Royal Flush → High Card)",
                ))
                .clicked()
            {
                self.cheatsheet_open = !self.cheatsheet_open;
                let size = self.target_window_size();
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
            }

            // Beginner Mode toggle (ON by default)
            let coach_btn = pill_button(
                self.t("Новичок", "Beginner"),
                self.beginner_mode,
                Color32::from_rgb(52, 211, 153),
                self.scale_alpha(210),
                Vec2::new(50.0, 20.0),
            );
            if ui
                .add(coach_btn)
                .on_hover_text(self.t(
                    "Режим новичка: простые советы (выкл. — режим Pro)",
                    "Beginner Mode: plain-language advice (off = Pro math)",
                ))
                .clicked()
            {
                self.beginner_mode = !self.beginner_mode;
                let size = self.target_window_size();
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
            }
        });
    }

    fn draw_cheatsheet_panel(&self, ui: &mut egui::Ui) {
        let active_cat = self.cached_category;
        egui::Frame::none()
            .fill(self.bg_panel())
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(126, 34, 206)))
            .rounding(Rounding::same(8.0))
            .inner_margin(Margin::symmetric(8.0, 6.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(self.t(
                            "Старшинство комбинаций (от лучшей к слабой)",
                            "Hand rankings (strongest to weakest)",
                        ))
                        .size(10.5)
                        .strong()
                        .color(Color32::from_rgb(216, 180, 254)),
                    );
                });
                ui.add_space(3.0);
                ScrollArea::vertical()
                    .id_salt("hand_cheatsheet_scroll")
                    .max_height(176.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        for (idx, info) in HAND_RANKINGS.iter().enumerate() {
                            let is_current = active_cat == Some(info.category);
                            let (rect, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 19.0),
                                egui::Sense::hover(),
                            );
                            let fill = if is_current {
                                Color32::from_rgba_unmultiplied(
                                    16,
                                    185,
                                    129,
                                    self.scale_alpha(58),
                                )
                            } else {
                                Color32::from_rgba_unmultiplied(
                                    26,
                                    34,
                                    48,
                                    self.scale_alpha(190),
                                )
                            };
                            let stroke = if is_current {
                                Stroke::new(1.2_f32, Color32::from_rgb(16, 185, 129))
                            } else {
                                Stroke::new(0.5_f32, self.border_subtle())
                            };
                            ui.painter().rect(rect, Rounding::same(4.0), fill, stroke);

                            let mut row = ui.new_child(
                                egui::UiBuilder::new()
                                    .max_rect(rect.shrink2(Vec2::new(6.0, 0.0)))
                                    .layout(Layout::left_to_right(Align::Center)),
                            );
                            row.label(
                                RichText::new(format!("{}.", idx + 1))
                                    .font(FontId::monospace(9.5))
                                    .color(if is_current {
                                        Color32::from_rgb(52, 211, 153)
                                    } else {
                                        Color32::from_rgb(100, 116, 139)
                                    }),
                            );
                            row.label(
                                RichText::new(info.category.name(self.lang))
                                    .size(10.0)
                                    .strong()
                                    .color(if is_current {
                                        Color32::from_rgb(236, 253, 245)
                                    } else {
                                        Color32::from_rgb(226, 232, 240)
                                    }),
                            );
                            let summary = match self.lang {
                                Lang::Ru => info.summary_ru,
                                Lang::En => info.summary_en,
                            };
                            row.label(
                                RichText::new(format!("— {}", summary))
                                    .size(9.0)
                                    .color(Color32::from_rgb(148, 163, 184)),
                            );
                            row.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if is_current {
                                    ui.label(
                                        RichText::new(self.t("ВЫ", "YOU"))
                                            .size(8.5)
                                            .strong()
                                            .color(Color32::from_rgb(52, 211, 153)),
                                    );
                                }
                                ui.label(
                                    RichText::new(info.example)
                                        .font(FontId::proportional(9.5))
                                        .color(if is_current {
                                            Color32::from_rgb(167, 243, 208)
                                        } else {
                                            Color32::from_rgb(203, 213, 225)
                                        }),
                                );
                            });
                        }
                    });
            });
    }

    fn draw_slots_bar(&mut self, ui: &mut egui::Ui) {
        let slot_labels = if self.lang == Lang::Ru {
            ["К1", "К2", "Ф1", "Ф2", "Ф3", "Т", "Р"]
        } else {
            ["H1", "H2", "F1", "F2", "F3", "T", "R"]
        };

        egui::Frame::none()
            .fill(self.bg_panel())
            .stroke(Stroke::new(1.0_f32, self.border_subtle()))
            .rounding(Rounding::same(8.0))
            .inner_margin(Margin::symmetric(8.0, 6.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for i in 0..7 {
                        if i == 2 {
                            ui.add_space(4.0);
                            let (sep_rect, _) =
                                ui.allocate_exact_size(Vec2::new(1.0, 32.0), egui::Sense::hover());
                            ui.painter().rect_filled(sep_rect, 0.0, self.border_subtle());
                            ui.add_space(4.0);
                        }
                        let is_active = self.active_slot == i;
                        let is_hole = i < 2;
                        let accent = if is_hole {
                            Color32::from_rgb(16, 185, 129)
                        } else {
                            Color32::from_rgb(56, 189, 248)
                        };
                        let slot_size = Vec2::new(44.0, 34.0);
                        let (rect, resp) =
                            ui.allocate_exact_size(slot_size, egui::Sense::click());
                        let fill = if self.slots[i].is_some() {
                            Color32::from_rgba_unmultiplied(30, 41, 59, self.scale_alpha(250))
                        } else if is_active {
                            Color32::from_rgba_unmultiplied(24, 38, 52, self.scale_alpha(245))
                        } else {
                            Color32::from_rgba_unmultiplied(15, 21, 31, self.scale_alpha(210))
                        };
                        let border = if is_active {
                            Stroke::new(1.6_f32, accent)
                        } else if self.slots[i].is_some() {
                            Stroke::new(1.0_f32, accent.linear_multiply(0.75))
                        } else {
                            Stroke::new(1.0_f32, self.border_subtle())
                        };
                        ui.painter().rect(rect, Rounding::same(6.0), fill, border);

                        if let Some(card) = self.slots[i] {
                            let rgb = card.suit().rgb();
                            let color = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                card.format_pretty(),
                                FontId::proportional(if card.rank() == Rank::Ten {
                                    13.0
                                } else {
                                    14.5
                                }),
                                color,
                            );
                        } else {
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                slot_labels[i],
                                FontId::proportional(11.0),
                                if is_active {
                                    accent
                                } else {
                                    Color32::from_rgb(100, 116, 139)
                                },
                            );
                        }

                        if resp.clicked() {
                            if self.slots[i].is_some() {
                                self.clear_slot(i);
                            } else {
                                self.active_slot = i;
                            }
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let btn_text = self.t("Новая\nраздача", "New\nHand");
                        let reset_btn = egui::Button::new(
                            RichText::new(btn_text)
                                .size(10.0)
                                .color(Color32::from_rgb(241, 245, 249)),
                        )
                        .fill(Color32::from_rgba_unmultiplied(
                            39,
                            51,
                            69,
                            self.scale_alpha(230),
                        ))
                        .stroke(Stroke::new(1.0_f32, self.border_subtle()))
                        .rounding(Rounding::same(6.0))
                        .min_size(Vec2::new(62.0, 34.0));
                        if ui
                            .add(reset_btn)
                            .on_hover_text(self.t(
                                "Esc / Ctrl+R — сохранить в историю и очистить",
                                "Esc / Ctrl+R — archive to history & clear",
                            ))
                            .clicked()
                        {
                            self.new_hand();
                        }
                    });
                });
            });
    }

    fn draw_quick_input(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let input_id = egui::Id::new(QUICK_INPUT_ID);
            let edit = egui::TextEdit::singleline(&mut self.quick_input)
                .id(input_id)
                .font(FontId::monospace(12.0))
                .hint_text("AsKh | 10dJsQh  (/)")
                .desired_width(ui.available_width() - 48.0);
            let resp = ui.add(edit);
            if self.focus_quick_input {
                resp.request_focus();
                self.focus_quick_input = false;
            }
            if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                self.apply_quick_input();
            }
            let ok_btn = egui::Button::new(
                RichText::new("OK")
                    .size(11.0)
                    .strong()
                    .color(Color32::from_rgb(16, 185, 129)),
            )
            .fill(Color32::from_rgba_unmultiplied(16, 65, 50, self.scale_alpha(190)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(16, 185, 129)))
            .rounding(Rounding::same(5.0))
            .min_size(Vec2::new(40.0, 22.0));
            if ui.add(ok_btn).clicked() {
                self.apply_quick_input();
            }
        });
        if let Some(ref err) = self.input_error {
            ui.label(
                RichText::new(err)
                    .size(10.5)
                    .color(Color32::from_rgb(248, 113, 113)),
            );
        }
    }

    fn draw_card_matrix(&mut self, ui: &mut egui::Ui) {
        egui::Frame::none()
            .fill(self.bg_panel())
            .stroke(Stroke::new(1.0_f32, self.border_subtle()))
            .rounding(Rounding::same(8.0))
            .inner_margin(Margin::symmetric(6.0, 6.0))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(2.5, 3.0);
                let cell_w = ((ui.available_width() - 12.0 * 2.5) / 13.0).floor().max(28.0);
                let cell_h = 26.0;

                for suit in Suit::ALL {
                    let rgb = suit.rgb();
                    let suit_color = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                    ui.horizontal(|ui| {
                        for rank in Rank::ALL_DESC {
                            let card = Card::new(rank, suit);
                            let slot_idx = self.slots.iter().position(|&c| c == Some(card));
                            let (rect, resp) = ui.allocate_exact_size(
                                Vec2::new(cell_w, cell_h),
                                egui::Sense::click(),
                            );

                            let (fill, stroke, text_col) = match slot_idx {
                                Some(idx) if idx < 2 => (
                                    Color32::from_rgba_unmultiplied(
                                        6,
                                        78,
                                        59,
                                        self.scale_alpha(230),
                                    ),
                                    Stroke::new(1.5_f32, Color32::from_rgb(16, 185, 129)),
                                    Color32::from_rgb(236, 253, 245),
                                ),
                                Some(_) => (
                                    Color32::from_rgba_unmultiplied(
                                        12,
                                        74,
                                        110,
                                        self.scale_alpha(230),
                                    ),
                                    Stroke::new(1.5_f32, Color32::from_rgb(56, 189, 248)),
                                    Color32::from_rgb(240, 249, 255),
                                ),
                                None => {
                                    let hovered = resp.hovered();
                                    (
                                        if hovered {
                                            Color32::from_rgba_unmultiplied(
                                                42,
                                                55,
                                                75,
                                                self.scale_alpha(250),
                                            )
                                        } else {
                                            Color32::from_rgba_unmultiplied(
                                                26,
                                                34,
                                                48,
                                                self.scale_alpha(235),
                                            )
                                        },
                                        Stroke::new(
                                            1.0_f32,
                                            if hovered {
                                                suit_color.linear_multiply(0.8)
                                            } else {
                                                Color32::from_rgba_unmultiplied(
                                                    45,
                                                    55,
                                                    72,
                                                    self.scale_alpha(210),
                                                )
                                            },
                                        ),
                                        suit_color,
                                    )
                                }
                            };

                            ui.painter().rect(rect, Rounding::same(4.0), fill, stroke);
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                card.format_pretty(),
                                FontId::proportional(if card.rank() == Rank::Ten {
                                    10.2
                                } else {
                                    11.5
                                }),
                                text_col,
                            );

                            if resp.clicked() {
                                self.toggle_card(card);
                            }
                        }
                    });
                }
            });
    }

    fn draw_beginner_coach(&self, ui: &mut egui::Ui, hole: [Card; 2], eq: EquityResult, odds: OddsResult) {
        let board = self.board();
        let advice: CoachAdvice = if board.is_empty() {
            coach_preflop(hole, eq.equity_pct, &odds, self.lang)
        } else {
            coach_postflop(
                hole,
                &board,
                eq.equity_pct,
                self.opponents,
                self.cached_outs.as_ref(),
                &odds,
                self.lang,
            )
        };

        let tone_rgb = advice.tone.rgb();
        let accent = Color32::from_rgb(tone_rgb[0], tone_rgb[1], tone_rgb[2]);
        let fill = Color32::from_rgba_unmultiplied(
            tone_rgb[0],
            tone_rgb[1],
            tone_rgb[2],
            self.scale_alpha(38),
        );

        egui::Frame::none()
            .fill(fill)
            .stroke(Stroke::new(1.6_f32, accent))
            .rounding(Rounding::same(9.0))
            .inner_margin(Margin::symmetric(12.0, 9.0))
            .show(ui, |ui| {
                // Traffic light verdict + tier/hand badge
                ui.horizontal(|ui| {
                    let (dot_rect, _) =
                        ui.allocate_exact_size(Vec2::new(14.0, 14.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 6.5, accent);
                    ui.label(
                        RichText::new(&advice.headline)
                            .size(18.0)
                            .strong()
                            .color(accent),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let badge_rgb = advice.tier.map(|t| t.rgb()).unwrap_or(tone_rgb);
                        badge_chip(
                            ui,
                            &advice.badge,
                            Color32::from_rgb(badge_rgb[0], badge_rgb[1], badge_rgb[2]),
                            self.scale_alpha(55),
                        );
                    });
                });

                ui.add_space(4.0);
                ui.label(
                    RichText::new(&advice.explanation)
                        .size(11.5)
                        .color(Color32::from_rgb(241, 245, 249)),
                );

                ui.add_space(7.0);
                // Simple win % bar (no jargon)
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(self.t("Шанс на победу", "Win chance"))
                            .size(10.5)
                            .color(Color32::from_rgb(203, 213, 225)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{:.0}%", eq.equity_pct))
                                .font(FontId::monospace(12.5))
                                .strong()
                                .color(accent),
                        );
                    });
                });
                let bar_w = ui.available_width();
                let (bar_rect, _) =
                    ui.allocate_exact_size(Vec2::new(bar_w, 9.0), egui::Sense::hover());
                ui.painter().rect_filled(
                    bar_rect,
                    Rounding::same(5.0),
                    Color32::from_rgba_unmultiplied(15, 23, 42, self.scale_alpha(220)),
                );
                let fill_w = ((eq.equity_pct / 100.0) as f32).clamp(0.0, 1.0) * bar_w;
                if fill_w > 0.5 {
                    let fr = egui::Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, 9.0));
                    ui.painter().rect_filled(fr, Rounding::same(5.0), accent);
                }
            });
    }

    fn draw_equity_and_hand(&self, ui: &mut egui::Ui, eq: EquityResult, hole: [Card; 2]) {
        egui::Frame::none()
            .fill(self.bg_panel())
            .stroke(Stroke::new(1.0_f32, self.border_subtle()))
            .rounding(Rounding::same(8.0))
            .inner_margin(Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                let board_len = self.board().len();

                ui.horizontal(|ui| {
                    let hand_text = match self.lang {
                        Lang::Ru => self.cached_hand_ru.as_deref().unwrap_or(""),
                        Lang::En => self.cached_hand_en.as_deref().unwrap_or(""),
                    };
                    badge_chip(
                        ui,
                        hand_text,
                        Color32::from_rgb(56, 189, 248),
                        self.scale_alpha(60),
                    );

                    if board_len == 0 {
                        let tier = preflop_tier(hole[0], hole[1]);
                        let notation = preflop_notation(hole[0], hole[1]);
                        let rgb = tier.rgb();
                        badge_chip(
                            ui,
                            &format!("{} · {}", notation, tier.label(self.lang)),
                            Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                            self.scale_alpha(60),
                        );
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{}k · {:.1} ms",
                                eq.iterations / 1000,
                                eq.elapsed_ms
                            ))
                            .font(FontId::monospace(10.0))
                            .color(Color32::from_rgb(100, 116, 139)),
                        );
                    });
                });

                ui.add_space(6.0);

                let bar_w = ui.available_width();
                let bar_h = 10.0;
                let (bar_rect, _) =
                    ui.allocate_exact_size(Vec2::new(bar_w, bar_h), egui::Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(
                    bar_rect,
                    Rounding::same(5.0),
                    Color32::from_rgba_unmultiplied(127, 29, 29, self.scale_alpha(190)),
                );
                let win_w = ((eq.win_pct / 100.0) as f32).clamp(0.0, 1.0) * bar_w;
                let tie_w = ((eq.tie_pct / 100.0) as f32).clamp(0.0, 1.0) * bar_w;
                if win_w > 0.5 {
                    let wr = egui::Rect::from_min_size(bar_rect.min, Vec2::new(win_w, bar_h));
                    painter.rect_filled(
                        wr,
                        Rounding::same(5.0),
                        Color32::from_rgb(16, 185, 129),
                    );
                }
                if tie_w > 0.5 {
                    let tr = egui::Rect::from_min_size(
                        egui::pos2(bar_rect.min.x + win_w, bar_rect.min.y),
                        Vec2::new(tie_w.min(bar_w - win_w), bar_h),
                    );
                    painter.rect_filled(tr, Rounding::same(2.0), Color32::from_rgb(245, 158, 11));
                }

                ui.add_space(5.0);

                ui.horizontal(|ui| {
                    stat_inline(
                        ui,
                        self.t("ПОБЕДА", "WIN"),
                        &format!("{:5.1}%", eq.win_pct),
                        Color32::from_rgb(52, 211, 153),
                    );
                    ui.add_space(10.0);
                    stat_inline(
                        ui,
                        self.t("ДЕЛЕЖ", "TIE"),
                        &format!("{:4.1}%", eq.tie_pct),
                        Color32::from_rgb(251, 191, 36),
                    );
                    ui.add_space(10.0);
                    stat_inline(
                        ui,
                        self.t("ПРОИГР.", "LOSE"),
                        &format!("{:5.1}%", eq.lose_pct),
                        Color32::from_rgb(248, 113, 113),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{:5.1}%", eq.equity_pct))
                                .font(FontId::monospace(15.5))
                                .strong()
                                .color(Color32::from_rgb(248, 250, 252)),
                        );
                        ui.label(
                            RichText::new(self.t("ЭКВИТИ", "EQ"))
                                .size(9.5)
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                    });
                });

                if let Some(ref outs) = self.cached_outs {
                    ui.add_space(6.0);
                    ui.painter().line_segment(
                        [
                            egui::pos2(ui.cursor().min.x, ui.cursor().min.y),
                            egui::pos2(ui.cursor().min.x + ui.available_width(), ui.cursor().min.y),
                        ],
                        Stroke::new(1.0_f32, self.border_subtle()),
                    );
                    ui.add_space(5.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 3.0);
                        ui.label(
                            RichText::new(format!(
                                "{}: {}",
                                self.t("Ауты", "Outs"),
                                outs.total_outs
                            ))
                            .font(FontId::monospace(11.5))
                            .strong()
                            .color(Color32::from_rgb(241, 245, 249)),
                        );
                        let prob_txt = if let Some(two) = outs.two_card_pct {
                            format!(
                                "{}: {:.1}% · {}: {:.1}%",
                                self.t("Терн", "Turn"),
                                outs.one_card_pct,
                                self.t("До рив.", "T+R"),
                                two
                            )
                        } else {
                            format!("{}: {:.1}%", self.t("Ривер", "River"), outs.one_card_pct)
                        };
                        ui.label(
                            RichText::new(prob_txt)
                                .font(FontId::monospace(10.5))
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                    });
                    if !outs.groups.is_empty() {
                        ui.add_space(3.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                            for g in &outs.groups {
                                badge_chip(
                                    ui,
                                    &format!("{}: {}", g.category.short_name(self.lang), g.count),
                                    Color32::from_rgb(251, 191, 36),
                                    self.scale_alpha(45),
                                );
                            }
                        });
                    }
                }
            });
    }

    fn draw_empty_prompt(&self, ui: &mut egui::Ui) {
        egui::Frame::none()
            .fill(self.bg_panel())
            .stroke(Stroke::new(1.0_f32, self.border_subtle()))
            .rounding(Rounding::same(8.0))
            .inner_margin(Margin::symmetric(10.0, 14.0))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(if self.beginner_mode {
                            self.t(
                                "Выберите 2 ваши карты — подскажу, играть или сбросить",
                                "Pick your 2 cards and I will advise raise, call, or fold",
                            )
                        } else {
                            self.t(
                                "Выберите 2 карманные карты для расчета эквити",
                                "Pick 2 hole cards to compute equity",
                            )
                        })
                        .size(12.0)
                        .color(Color32::from_rgb(148, 163, 184)),
                    );
                });
            });
    }

    fn draw_pot_inputs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(self.t("Банк", "Pot"))
                    .size(11.0)
                    .color(Color32::from_rgb(148, 163, 184)),
            );
            ui.add(
                egui::DragValue::new(&mut self.pot)
                    .range(0.0..=10_000_000.0)
                    .speed(5.0)
                    .max_decimals(1)
                    .prefix("$"),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(self.t("Колл", "Call"))
                    .size(11.0)
                    .color(Color32::from_rgb(148, 163, 184)),
            );
            ui.add(
                egui::DragValue::new(&mut self.call)
                    .range(0.0..=10_000_000.0)
                    .speed(2.0)
                    .max_decimals(1)
                    .prefix("$"),
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                let plus_btn = egui::Button::new("+")
                    .min_size(Vec2::new(20.0, 20.0))
                    .rounding(Rounding::same(4.0));
                if ui.add(plus_btn).clicked() && self.opponents < 8 {
                    self.opponents += 1;
                    self.invalidate_cache();
                }
                ui.label(
                    RichText::new(format!("{}", self.opponents))
                        .font(FontId::monospace(12.5))
                        .strong()
                        .color(Color32::from_rgb(248, 250, 252)),
                );
                let minus_btn = egui::Button::new("−")
                    .min_size(Vec2::new(20.0, 20.0))
                    .rounding(Rounding::same(4.0));
                if ui.add(minus_btn).clicked() && self.opponents > 1 {
                    self.opponents -= 1;
                    self.invalidate_cache();
                }
                ui.label(
                    RichText::new(self.t("Опп.", "Opp."))
                        .size(11.0)
                        .color(Color32::from_rgb(148, 163, 184)),
                );
            });
        });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            let pot_chips: [(&str, f64); 4] = [
                ("+100", 100.0),
                ("+500", 500.0),
                ("+1K", 1000.0),
                ("+5K", 5000.0),
            ];
            let alpha = self.scale_alpha(200);
            for (label, delta) in pot_chips {
                let btn = preset_chip_button(label, Color32::from_rgb(16, 185, 129), alpha);
                if ui.add(btn).clicked() {
                    self.pot = (self.pot + delta).clamp(0.0, 10_000_000.0);
                }
            }
            let zero_btn = preset_chip_button("0", Color32::from_rgb(148, 163, 184), alpha);
            if ui
                .add(zero_btn)
                .on_hover_text(self.t("Сбросить банк", "Reset pot to 0"))
                .clicked()
            {
                self.pot = 0.0;
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                let fracs: [(&str, f64, f64); 5] = [
                    ("2x", 2.0, 1.0),
                    ("Pot", 1.0, 1.0),
                    ("2/3", 2.0, 3.0),
                    ("1/2", 1.0, 2.0),
                    ("1/3", 1.0, 3.0),
                ];
                for (label, num, den) in fracs {
                    let btn = preset_chip_button(label, Color32::from_rgb(56, 189, 248), alpha);
                    if ui
                        .add(btn)
                        .on_hover_text(self.t("Доля от банка в Колл", "Set Call from Pot"))
                        .clicked()
                    {
                        self.call = pot_fraction_call(self.pot, num, den);
                    }
                }
            });
        });
    }

    fn draw_pro_ev_block(&self, ui: &mut egui::Ui, o: OddsResult) {
        ui.horizontal(|ui| {
            stat_inline(
                ui,
                self.t("ШАНСЫ", "POT ODDS"),
                &format!("{:4.1}%", o.pot_odds_pct),
                Color32::from_rgb(226, 232, 240),
            );
            ui.add_space(10.0);
            stat_inline(
                ui,
                self.t("ПЕРЕВЕС", "EDGE"),
                &format!("{:+5.1}%", o.edge_pct),
                if o.edge_pct >= 0.0 {
                    Color32::from_rgb(52, 211, 153)
                } else {
                    Color32::from_rgb(248, 113, 113)
                },
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let ev_col = if o.call_ev >= 0.0 {
                    Color32::from_rgb(52, 211, 153)
                } else {
                    Color32::from_rgb(248, 113, 113)
                };
                let ev_str = if o.call_ev >= 0.0 {
                    format!("+${:.2}", o.call_ev)
                } else {
                    format!("-${:.2}", o.call_ev.abs())
                };
                ui.label(
                    RichText::new(ev_str)
                        .font(FontId::monospace(14.0))
                        .strong()
                        .color(ev_col),
                );
                ui.label(
                    RichText::new("EV")
                        .size(9.5)
                        .color(Color32::from_rgb(148, 163, 184)),
                );
            });
        });

        ui.add_space(6.0);
        let rgb = o.action.rgb();
        let accent = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        let banner_fill =
            Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], self.scale_alpha(46));
        egui::Frame::none()
            .fill(banner_fill)
            .stroke(Stroke::new(1.2_f32, accent))
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::symmetric(10.0, 5.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(o.action.label(self.lang))
                            .size(13.0)
                            .strong()
                            .color(accent),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} {:4.1}% / {} {:4.1}%",
                                self.t("нужно", "req"),
                                o.required_equity_pct,
                                self.t("есть", "eq"),
                                o.equity_pct
                            ))
                            .font(FontId::monospace(10.5))
                            .color(Color32::from_rgb(226, 232, 240)),
                        );
                    });
                });
            });
    }

    fn draw_analysis_section(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(hole) = self.hole() else {
            self.draw_empty_prompt(ui);
            egui::Frame::none()
                .fill(self.bg_panel())
                .stroke(Stroke::new(1.0_f32, self.border_subtle()))
                .rounding(Rounding::same(8.0))
                .inner_margin(Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    self.draw_pot_inputs(ui);
                });
            return;
        };

        let eq = self.cached_equity.unwrap_or_default();
        let odds = compute_odds(eq.equity_pct, self.pot, self.call);

        if self.beginner_mode {
            self.draw_beginner_coach(ui, hole, eq, odds);
            egui::Frame::none()
                .fill(self.bg_panel())
                .stroke(Stroke::new(1.0_f32, self.border_subtle()))
                .rounding(Rounding::same(8.0))
                .inner_margin(Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    self.draw_pot_inputs(ui);
                    ui.add_space(4.0);
                    let arrow = if self.pro_details_open { "▾" } else { "▸" };
                    let lbl = format!(
                        "{} {}",
                        arrow,
                        self.t("Цифры Pro (EV / шансы банка)", "Pro math (EV / pot odds)")
                    );
                    let toggle = egui::Button::new(
                        RichText::new(lbl)
                            .size(10.0)
                            .color(Color32::from_rgb(148, 163, 184)),
                    )
                    .frame(false);
                    if ui.add(toggle).clicked() {
                        self.pro_details_open = !self.pro_details_open;
                        let size = self.target_window_size();
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
                    }
                    if self.pro_details_open {
                        ui.add_space(4.0);
                        self.draw_pro_ev_block(ui, odds);
                        if let Some(ref outs) = self.cached_outs {
                            ui.add_space(4.0);
                            let prob_txt = if let Some(two) = outs.two_card_pct {
                                format!(
                                    "{}: {} · {}: {:.1}% · {}: {:.1}%",
                                    self.t("Ауты", "Outs"),
                                    outs.total_outs,
                                    self.t("Терн", "Turn"),
                                    outs.one_card_pct,
                                    self.t("До рив.", "T+R"),
                                    two
                                )
                            } else {
                                format!(
                                    "{}: {} · {}: {:.1}%",
                                    self.t("Ауты", "Outs"),
                                    outs.total_outs,
                                    self.t("Ривер", "River"),
                                    outs.one_card_pct
                                )
                            };
                            ui.label(
                                RichText::new(prob_txt)
                                    .font(FontId::monospace(10.0))
                                    .color(Color32::from_rgb(203, 213, 225)),
                            );
                        }
                    }
                });
        } else {
            self.draw_equity_and_hand(ui, eq, hole);
            egui::Frame::none()
                .fill(self.bg_panel())
                .stroke(Stroke::new(1.0_f32, self.border_subtle()))
                .rounding(Rounding::same(8.0))
                .inner_margin(Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    self.draw_pot_inputs(ui);
                    ui.add_space(6.0);
                    self.draw_pro_ev_block(ui, odds);
                });
        }
    }

    fn draw_history_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut selected: Option<HistoryEntry> = None;
        let count = self.history.len();

        egui::Frame::none()
            .fill(self.bg_panel())
            .stroke(Stroke::new(1.0_f32, self.border_subtle()))
            .rounding(Rounding::same(8.0))
            .inner_margin(Margin::symmetric(8.0, 5.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let arrow = if self.history_open { "▾" } else { "▸" };
                    let title = format!("{} {} ({})", arrow, self.t("История", "History"), count);
                    let toggle_btn = egui::Button::new(
                        RichText::new(title)
                            .size(10.5)
                            .strong()
                            .color(Color32::from_rgb(203, 213, 225)),
                    )
                    .frame(false);
                    if ui.add(toggle_btn).clicked() {
                        self.history_open = !self.history_open;
                        let size = self.target_window_size();
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.history_open && !self.history.is_empty() {
                            let clear_btn = preset_chip_button(
                                self.t("Очистить", "Clear"),
                                Color32::from_rgb(248, 113, 113),
                                self.scale_alpha(190),
                            );
                            if ui.add(clear_btn).clicked() {
                                self.history.clear();
                            }
                        } else {
                            ui.label(
                                RichText::new(self.t(
                                    "Esc: новая · / ввод · Bksp: назад",
                                    "Esc: new · / input · Bksp: undo",
                                ))
                                .size(9.5)
                                .color(Color32::from_rgb(100, 116, 139)),
                            );
                        }
                    });
                });

                if self.history_open {
                    ui.add_space(4.0);
                    if self.history.is_empty() {
                        ui.label(
                            RichText::new(self.t(
                                "Архив пуст — завершенные раздачи появятся здесь",
                                "Empty — archived hands appear here after New Hand",
                            ))
                            .size(10.5)
                            .color(Color32::from_rgb(100, 116, 139)),
                        );
                    } else {
                        ScrollArea::vertical()
                            .id_salt("hand_history_scroll")
                            .max_height(118.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 3.0;
                                for entry in self.history.entries() {
                                    let board_txt = entry.board_summary();
                                    let board_disp = if board_txt.is_empty() {
                                        self.t("префлоп", "preflop").to_string()
                                    } else {
                                        board_txt
                                    };
                                    let rgb = entry.action.rgb();
                                    let accent = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                                    let ev_str = if entry.call_ev >= 0.0 {
                                        format!("+${:.1}", entry.call_ev)
                                    } else {
                                        format!("-${:.1}", entry.call_ev.abs())
                                    };
                                    let row_fill = Color32::from_rgba_unmultiplied(
                                        26,
                                        34,
                                        48,
                                        self.scale_alpha(220),
                                    );
                                    let (rect, resp) = ui.allocate_exact_size(
                                        Vec2::new(ui.available_width(), 24.0),
                                        egui::Sense::click(),
                                    );
                                    let stroke = if resp.hovered() {
                                        Stroke::new(1.0_f32, accent)
                                    } else {
                                        Stroke::new(1.0_f32, self.border_subtle())
                                    };
                                    ui.painter().rect(rect, Rounding::same(4.0), row_fill, stroke);

                                    let mut row_ui = ui.new_child(
                                        egui::UiBuilder::new()
                                            .max_rect(rect.shrink2(Vec2::new(6.0, 0.0)))
                                            .layout(Layout::left_to_right(Align::Center)),
                                    );
                                    row_ui.label(
                                        RichText::new(entry.hole_summary())
                                            .size(11.0)
                                            .strong()
                                            .color(Color32::from_rgb(241, 245, 249)),
                                    );
                                    row_ui.label(
                                        RichText::new(format!("| {}", board_disp))
                                            .size(10.0)
                                            .color(Color32::from_rgb(148, 163, 184)),
                                    );
                                    row_ui.with_layout(
                                        Layout::right_to_left(Align::Center),
                                        |ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} {}",
                                                    ev_str,
                                                    entry.action.label(self.lang)
                                                ))
                                                .font(FontId::monospace(9.5))
                                                .strong()
                                                .color(accent),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{:.0}% · ${}/${}",
                                                    entry.equity_pct,
                                                    format_chip_compact(entry.pot),
                                                    format_chip_compact(entry.call)
                                                ))
                                                .font(FontId::monospace(9.5))
                                                .color(Color32::from_rgb(203, 213, 225)),
                                            );
                                        },
                                    );

                                    if resp.clicked() {
                                        selected = Some(entry.clone());
                                    }
                                }
                            });
                    }
                }
            });

        if let Some(entry) = selected {
            self.load_history_entry(entry);
        }
    }

    fn draw_footer(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(self.t("Прозрачность", "Opacity"))
                    .size(10.5)
                    .color(Color32::from_rgb(148, 163, 184)),
            );
            let slider = egui::Slider::new(&mut self.opacity, 0.50..=1.00)
                .show_value(false)
                .trailing_fill(true);
            ui.add_sized(Vec2::new(110.0, 14.0), slider);
            ui.label(
                RichText::new(format!("{:.0}%", self.opacity * 100.0))
                    .font(FontId::monospace(10.5))
                    .color(Color32::from_rgb(203, 213, 225)),
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(self.t("Ручной ввод · без хуков", "Manual · standalone"))
                        .size(9.5)
                        .color(Color32::from_rgb(100, 116, 139)),
                );
            });
        });
    }
}

impl eframe::App for HoldemHudApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_hotkeys(ctx);
        self.ensure_computed();

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                let outer = ui.max_rect();
                ui.painter().rect(
                    outer.shrink(0.5),
                    Rounding::same(12.0),
                    self.bg_obsidian(),
                    Stroke::new(1.0_f32, self.border_subtle()),
                );

                ui.vertical(|ui| {
                    self.draw_header(ui, ctx);
                    egui::Frame::none()
                        .inner_margin(Margin::symmetric(10.0, 8.0))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 7.0;
                            self.draw_slots_bar(ui);
                            if self.cheatsheet_open {
                                self.draw_cheatsheet_panel(ui);
                            }
                            if !self.compact {
                                self.draw_quick_input(ui);
                                self.draw_card_matrix(ui);
                            }
                            self.draw_analysis_section(ui, ctx);
                            self.draw_history_panel(ui, ctx);
                            self.draw_footer(ui);
                        });
                });
            });
    }
}

fn pill_button(
    text: &str,
    active: bool,
    accent: Color32,
    alpha: u8,
    min_size: Vec2,
) -> egui::Button<'_> {
    let fill = if active {
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), (alpha / 4).max(40))
    } else {
        Color32::from_rgba_unmultiplied(30, 41, 59, alpha)
    };
    let border = if active {
        Stroke::new(1.0_f32, accent)
    } else {
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(51, 65, 85, alpha))
    };
    let text_col = if active {
        accent
    } else {
        Color32::from_rgb(203, 213, 225)
    };
    egui::Button::new(RichText::new(text).size(9.5).strong().color(text_col))
        .fill(fill)
        .stroke(border)
        .rounding(Rounding::same(5.0))
        .min_size(min_size)
}

fn preset_chip_button(text: &str, accent: Color32, alpha: u8) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).size(9.5).strong().color(accent))
        .fill(Color32::from_rgba_unmultiplied(
            accent.r(),
            accent.g(),
            accent.b(),
            (alpha / 7).max(20),
        ))
        .stroke(Stroke::new(1.0_f32, accent.linear_multiply(0.55)))
        .rounding(Rounding::same(4.0))
        .min_size(Vec2::new(28.0, 18.0))
}

fn badge_chip(ui: &mut egui::Ui, text: &str, accent: Color32, bg_alpha: u8) {
    let fill = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), bg_alpha);
    egui::Frame::none()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, accent.linear_multiply(0.85)))
        .rounding(Rounding::same(4.0))
        .inner_margin(Margin::symmetric(6.0, 2.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).strong().color(accent));
        });
}

fn stat_inline(ui: &mut egui::Ui, label: &str, value: &str, val_color: Color32) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(
            RichText::new(label)
                .size(9.0)
                .color(Color32::from_rgb(100, 116, 139)),
        );
        ui.label(
            RichText::new(value)
                .font(FontId::monospace(12.0))
                .strong()
                .color(val_color),
        );
    });
}
