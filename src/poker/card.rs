use std::fmt;

use super::Lang;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Suit {
    Spades = 0,
    Hearts = 1,
    Diamonds = 2,
    Clubs = 3,
}

impl Suit {
    pub const ALL: [Suit; 4] = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs];

    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Suit::Spades),
            1 => Some(Suit::Hearts),
            2 => Some(Suit::Diamonds),
            3 => Some(Suit::Clubs),
            _ => None,
        }
    }

    pub const fn symbol(self) -> &'static str {
        match self {
            Suit::Spades => "♠",
            Suit::Hearts => "♥",
            Suit::Diamonds => "♦",
            Suit::Clubs => "♣",
        }
    }

    pub const fn char(self) -> char {
        match self {
            Suit::Spades => 's',
            Suit::Hearts => 'h',
            Suit::Diamonds => 'd',
            Suit::Clubs => 'c',
        }
    }

    /// RGB accent color (4-color deck style for quick readability on dark surfaces).
    pub const fn rgb(self) -> [u8; 3] {
        match self {
            Suit::Spades => [226, 232, 240],   // crisp silver-white
            Suit::Hearts => [244, 63, 94],     // rose crimson
            Suit::Diamonds => [56, 189, 248],  // sky blue
            Suit::Clubs => [52, 211, 153],     // emerald
        }
    }

    pub fn from_char(c: char) -> Option<Self> {
        match c {
            's' | 'S' | '♠' => Some(Suit::Spades),
            'h' | 'H' | '♥' => Some(Suit::Hearts),
            'd' | 'D' | '♦' => Some(Suit::Diamonds),
            'c' | 'C' | '♣' => Some(Suit::Clubs),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Rank {
    Two = 0,
    Three = 1,
    Four = 2,
    Five = 3,
    Six = 4,
    Seven = 5,
    Eight = 6,
    Nine = 7,
    Ten = 8,
    Jack = 9,
    Queen = 10,
    King = 11,
    Ace = 12,
}

impl Rank {
    #[cfg(test)]
    pub const ALL: [Rank; 13] = [
        Rank::Two,
        Rank::Three,
        Rank::Four,
        Rank::Five,
        Rank::Six,
        Rank::Seven,
        Rank::Eight,
        Rank::Nine,
        Rank::Ten,
        Rank::Jack,
        Rank::Queen,
        Rank::King,
        Rank::Ace,
    ];

    pub const ALL_DESC: [Rank; 13] = [
        Rank::Ace,
        Rank::King,
        Rank::Queen,
        Rank::Jack,
        Rank::Ten,
        Rank::Nine,
        Rank::Eight,
        Rank::Seven,
        Rank::Six,
        Rank::Five,
        Rank::Four,
        Rank::Three,
        Rank::Two,
    ];

    pub const fn value(self) -> u8 {
        self as u8 + 2
    }

    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Rank::Two),
            1 => Some(Rank::Three),
            2 => Some(Rank::Four),
            3 => Some(Rank::Five),
            4 => Some(Rank::Six),
            5 => Some(Rank::Seven),
            6 => Some(Rank::Eight),
            7 => Some(Rank::Nine),
            8 => Some(Rank::Ten),
            9 => Some(Rank::Jack),
            10 => Some(Rank::Queen),
            11 => Some(Rank::King),
            12 => Some(Rank::Ace),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Rank::Two => "2",
            Rank::Three => "3",
            Rank::Four => "4",
            Rank::Five => "5",
            Rank::Six => "6",
            Rank::Seven => "7",
            Rank::Eight => "8",
            Rank::Nine => "9",
            Rank::Ten => "10",
            Rank::Jack => "J",
            Rank::Queen => "Q",
            Rank::King => "K",
            Rank::Ace => "A",
        }
    }

    pub fn from_char(c: char) -> Option<Self> {
        match c {
            '2' => Some(Rank::Two),
            '3' => Some(Rank::Three),
            '4' => Some(Rank::Four),
            '5' => Some(Rank::Five),
            '6' => Some(Rank::Six),
            '7' => Some(Rank::Seven),
            '8' => Some(Rank::Eight),
            '9' => Some(Rank::Nine),
            't' | 'T' => Some(Rank::Ten),
            'j' | 'J' => Some(Rank::Jack),
            'q' | 'Q' => Some(Rank::Queen),
            'k' | 'K' => Some(Rank::King),
            'a' | 'A' => Some(Rank::Ace),
            _ => None,
        }
    }
}

/// Compact 0..51 card encoding: `suit * 13 + rank`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Card(pub u8);

impl Card {
    pub const fn new(rank: Rank, suit: Suit) -> Self {
        Self((suit as u8) * 13 + (rank as u8))
    }

    #[cfg(test)]
    pub const fn index(self) -> usize {
        self.0 as usize
    }

    pub const fn raw(self) -> u8 {
        self.0
    }

    pub const fn rank(self) -> Rank {
        match Rank::from_u8(self.0 % 13) {
            Some(r) => r,
            None => Rank::Two,
        }
    }

    pub const fn suit(self) -> Suit {
        match Suit::from_u8(self.0 / 13) {
            Some(s) => s,
            None => Suit::Spades,
        }
    }

    pub const fn bit(self) -> u64 {
        1u64 << self.0
    }

    pub fn parse(s: &str) -> Option<Self> {
        let trimmed = s.trim();
        let mut chars = trimmed.chars();
        let first = chars.next()?;
        let rank = if first == '1' {
            if chars.next()? != '0' {
                return None;
            }
            Rank::Ten
        } else {
            Rank::from_char(first)?
        };
        let suit_ch = chars.next()?;
        if chars.next().is_some() {
            return None;
        }
        let suit = Suit::from_char(suit_ch)?;
        Some(Card::new(rank, suit))
    }

    pub fn format_short(self) -> String {
        format!("{}{}", self.rank().label(), self.suit().char())
    }

    pub fn format_pretty(self) -> String {
        format!("{}{}", self.rank().label(), self.suit().symbol())
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.rank().label(), self.suit().symbol())
    }
}

fn parse_card_segment(segment: &str, lang: Lang) -> Result<Vec<Card>, String> {
    let mut cards = Vec::new();
    for raw_token in segment.split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '-') {
        let tok = raw_token.trim();
        if tok.is_empty() {
            continue;
        }
        if let Some(c) = Card::parse(tok) {
            cards.push(c);
            continue;
        }
        // Fallback: parse packed tokens like "AsKh", "askh", "tdjsqh", or "10hJs"
        let chars: Vec<char> = tok.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let (rank, next_i) = if chars[i] == '1' && i + 1 < chars.len() && chars[i + 1] == '0' {
                (Rank::Ten, i + 2)
            } else if let Some(r) = Rank::from_char(chars[i]) {
                (r, i + 1)
            } else {
                let msg = match lang {
                    Lang::Ru => format!("Неверная карта: «{}»", tok),
                    Lang::En => format!("Invalid card: '{}'", tok),
                };
                return Err(msg);
            };
            if next_i >= chars.len() {
                let msg = match lang {
                    Lang::Ru => format!("Неверная карта: «{}»", tok),
                    Lang::En => format!("Invalid card: '{}'", tok),
                };
                return Err(msg);
            }
            let Some(suit) = Suit::from_char(chars[next_i]) else {
                let msg = match lang {
                    Lang::Ru => format!("Неверная масть в «{}»", tok),
                    Lang::En => format!("Invalid suit in '{}'", tok),
                };
                return Err(msg);
            };
            cards.push(Card::new(rank, suit));
            i = next_i + 1;
        }
    }
    Ok(cards)
}

/// Parses quick hand input such as `"As Kh | 10d Js Qh"`, `"as kh td js qh"`,
/// `"As10h"`, `"as10h10d"`, `"As10hTd"`, or `"AsKh|10dJsQh"`. Both `10` and `T` are accepted.
pub fn parse_hand_input(input: &str, lang: Lang) -> Result<(Vec<Card>, Vec<Card>), String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }

    let (hole, board) = if trimmed.contains('|') || trimmed.contains('/') {
        let mut parts = trimmed.splitn(2, ['|', '/']);
        let hole_str = parts.next().unwrap_or("");
        let board_str = parts.next().unwrap_or("");
        let h = parse_card_segment(hole_str, lang)?;
        let b = parse_card_segment(board_str, lang)?;
        if h.len() > 2 {
            return Err(match lang {
                Lang::Ru => "Максимум 2 карманные карты".to_string(),
                Lang::En => "Maximum 2 hole cards".to_string(),
            });
        }
        if b.len() > 5 {
            return Err(match lang {
                Lang::Ru => "Максимум 5 карт на столе".to_string(),
                Lang::En => "Maximum 5 board cards".to_string(),
            });
        }
        (h, b)
    } else {
        let all = parse_card_segment(trimmed, lang)?;
        if all.len() > 7 {
            return Err(match lang {
                Lang::Ru => "Максимум 7 карт (2 в руке + 5 на столе)".to_string(),
                Lang::En => "Maximum 7 cards (2 hole + 5 board)".to_string(),
            });
        }
        let split = all.len().min(2);
        (all[..split].to_vec(), all[split..].to_vec())
    };

    let mut seen: u64 = 0;
    for c in hole.iter().chain(board.iter()) {
        if (seen & c.bit()) != 0 {
            return Err(match lang {
                Lang::Ru => format!("Дубликат карты: {}", c.format_pretty()),
                Lang::En => format!("Duplicate card: {}", c.format_pretty()),
            });
        }
        seen |= c.bit();
    }

    Ok((hole, board))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all_52_cards() {
        let mut seen = [false; 52];
        for suit in Suit::ALL {
            for rank in Rank::ALL {
                let c = Card::new(rank, suit);
                assert!(c.raw() < 52);
                assert!(!seen[c.index()]);
                seen[c.index()] = true;
                assert_eq!(c.rank(), rank);
                assert_eq!(c.suit(), suit);
                assert_eq!(Card::parse(&c.format_short()), Some(c));
                assert_eq!(Card::parse(&c.format_pretty()), Some(c));
            }
        }
        assert!(seen.iter().all(|&x| x));
    }

    #[test]
    fn parse_variants_and_errors() {
        assert_eq!(Card::parse("As"), Some(Card::new(Rank::Ace, Suit::Spades)));
        assert_eq!(Card::parse("10h"), Some(Card::new(Rank::Ten, Suit::Hearts)));
        assert_eq!(Card::parse("td"), Some(Card::new(Rank::Ten, Suit::Diamonds)));
        assert_eq!(Card::parse("Q♣"), Some(Card::new(Rank::Queen, Suit::Clubs)));
        assert_eq!(Card::parse("Xx"), None);
        assert_eq!(Card::parse("Asd"), None);
        assert_eq!(Card::parse("1h"), None);

        let (h, b) = parse_hand_input("As Kh | Td Js Qh", Lang::En).unwrap();
        assert_eq!(h.len(), 2);
        assert_eq!(b.len(), 3);

        let (h2, b2) = parse_hand_input("AsKh|10dJsQh2c", Lang::Ru).unwrap();
        assert_eq!(h2, h);
        assert_eq!(b2.len(), 4);

        assert!(parse_hand_input("As As | Td Js Qh", Lang::En).is_err());
        assert!(parse_hand_input("As Kh | 2c 3c 4c 5c 6c 7c", Lang::En).is_err());
        assert!(parse_hand_input("As Kh Qd | 2c 3d", Lang::En).is_err());
    }

    #[test]
    fn parse_compact_and_unseparated_inputs() {
        let (h1, b1) = parse_hand_input("AsKh", Lang::En).unwrap();
        assert_eq!(
            h1,
            vec![
                Card::new(Rank::Ace, Suit::Spades),
                Card::new(Rank::King, Suit::Hearts)
            ]
        );
        assert!(b1.is_empty());

        let (h2, b2) = parse_hand_input("askh tdjsqh", Lang::Ru).unwrap();
        assert_eq!(h2, h1);
        assert_eq!(
            b2,
            vec![
                Card::new(Rank::Ten, Suit::Diamonds),
                Card::new(Rank::Jack, Suit::Spades),
                Card::new(Rank::Queen, Suit::Hearts)
            ]
        );

        let (h3, b3) = parse_hand_input("as kh td js qh", Lang::En).unwrap();
        assert_eq!(h3, h1);
        assert_eq!(b3, b2);

        let (h4, b4) = parse_hand_input("AsKh10dJsQh2c9s", Lang::En).unwrap();
        assert_eq!(h4.len(), 2);
        assert_eq!(b4.len(), 5);

        let (h5, b5) = parse_hand_input("As,Kh - Td;Js Qh", Lang::En).unwrap();
        assert_eq!(h5, h1);
        assert_eq!(b5, b2);

        // Errors: duplicate in compact string, too many cards, invalid rank/suit
        assert!(parse_hand_input("AsKhAs", Lang::En).is_err());
        assert!(parse_hand_input("askh tdjsqh 2c 3d 4h", Lang::En).is_err());
        assert!(parse_hand_input("AsK", Lang::En).is_err());
        assert!(parse_hand_input("AsKx", Lang::En).is_err());
        assert!(parse_hand_input("ZzKh", Lang::Ru).is_err());
    }

    #[test]
    fn ten_displays_as_10_and_parses_both_10_and_t() {
        let ts = Card::new(Rank::Ten, Suit::Spades);
        let th = Card::new(Rank::Ten, Suit::Hearts);
        let td = Card::new(Rank::Ten, Suit::Diamonds);
        let tc = Card::new(Rank::Ten, Suit::Clubs);

        assert_eq!(ts.format_pretty(), "10♠");
        assert_eq!(th.format_pretty(), "10♥");
        assert_eq!(td.format_pretty(), "10♦");
        assert_eq!(tc.format_pretty(), "10♣");
        assert_eq!(ts.format_short(), "10s");
        assert_eq!(format!("{}", ts), "10♠");

        for (ten_s, expected) in [
            ("10s", ts),
            ("10S", ts),
            ("Ts", ts),
            ("ts", ts),
            ("10h", th),
            ("Th", th),
            ("10d", td),
            ("td", td),
            ("10c", tc),
            ("Tc", tc),
        ] {
            assert_eq!(Card::parse(ten_s), Some(expected), "failed for {ten_s}");
        }

        let (h1, b1) = parse_hand_input("As 10h", Lang::En).unwrap();
        let (h2, b2) = parse_hand_input("As Th", Lang::En).unwrap();
        assert_eq!(h1, h2);
        assert_eq!(b1, b2);
        assert_eq!(h1, vec![Card::new(Rank::Ace, Suit::Spades), th]);

        let (h3, b3) = parse_hand_input("As10h", Lang::En).unwrap();
        assert_eq!(h3, h1);
        assert!(b3.is_empty());

        let (h4, b4) = parse_hand_input("as10h10d", Lang::Ru).unwrap();
        assert_eq!(h4, h1);
        assert_eq!(b4, vec![td]);

        let (h5, b5) = parse_hand_input("As10hTd", Lang::En).unwrap();
        assert_eq!(h5, h1);
        assert_eq!(b5, vec![td]);

        let (h6, b6) = parse_hand_input("AsTh", Lang::En).unwrap();
        assert_eq!(h6, h1);
        assert!(b6.is_empty());

        assert!(parse_hand_input("As 10", Lang::En).is_err());
        assert!(parse_hand_input("10x", Lang::En).is_err());
        assert!(parse_hand_input("10s Ts", Lang::En).is_err());
    }
}
