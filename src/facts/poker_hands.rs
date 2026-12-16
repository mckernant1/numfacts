use crate::facts::RarityPoints;
use crate::facts::poker_hands::PokerHand::{
    FourOfAKind, FullHouse, Pair, Straight, ThreeOfAKind, TwoPair,
};
use enum_map::{Enum, EnumMap, enum_map};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

#[derive(Eq, Hash, PartialEq, Debug, Clone, Ord, PartialOrd, Enum)]
enum PokerHand {
    Pair,
    TwoPair,
    ThreeOfAKind,
    Straight,
    FullHouse,
    FourOfAKind,
}

impl RarityPoints for PokerHand {
    fn rarity_map() -> EnumMap<Self, u32> {
        enum_map! {
            Pair => 10,
            TwoPair => 25,
            ThreeOfAKind => 50,
            Straight => 100,
            FullHouse => 250,
            FourOfAKind => 500,
        }
    }
}

impl Into<String> for PokerHand {
    fn into(self) -> String {
        match self {
            Pair => "Pair".to_string(),
            TwoPair => "Two Pair".to_string(),
            ThreeOfAKind => "Three Of A Kind".to_string(),
            Straight => "Straight".to_string(),
            FullHouse => "Full House".to_string(),
            FourOfAKind => "Four Of A Kind".to_string(),
        }
    }
}

fn get_all_poker_hands(num: u128) -> Vec<PokerHand> {
    let digit_list = num
        .to_string()
        .chars()
        .filter_map(|c| c.to_digit(10))
        .collect::<Vec<u32>>();

    let mut digit_count_map: HashMap<u32, u64> = HashMap::new();
    let mut hands: HashSet<PokerHand> = HashSet::new();

    let mut straight_builder: VecDeque<u32> = VecDeque::new();

    for (i, &digit) in digit_list.iter().enumerate() {
        digit_count_map
            .entry(digit)
            .and_modify(|e| *e += 1)
            .or_insert(1);

        if digit != 0 && straight_builder.front() == Some(&(digit - 1)) {
            straight_builder.push_front(digit);
        } else if straight_builder.back() == Some(&(digit + 1)) {
            straight_builder.push_back(digit);
        } else {
            straight_builder.clear();
            straight_builder.push_front(digit);
        }

        if straight_builder.len() == 5 {
            hands.insert(Straight);
        }
    }

    for (digit, count) in digit_count_map.iter() {
        let hand_to_add: Option<PokerHand> = match count {
            4.. => Some(FourOfAKind),
            3 => Some(ThreeOfAKind),
            2 if hands.contains(&Pair) || hands.contains(&TwoPair) => {
                hands.remove(&Pair);
                Some(TwoPair)
            },
            2 => Some(Pair),
            _ => None,
        };
        if let Some(hand_to_add) = hand_to_add {
            hands.insert(hand_to_add);
        }
    }

    if hands.contains(&Pair) && hands.contains(&ThreeOfAKind) {
        hands.insert(FullHouse);
        hands.remove(&Pair);
        hands.remove(&ThreeOfAKind);
    }

    hands.into_iter().collect()
}


#[cfg(test)]
mod tests {
    use super::*;


    /// Compares returned hands regardless of Vec ordering and prints the failing input.
    fn assert_hands(num: u128, mut expected: Vec<PokerHand>) {
        let mut actual = get_all_poker_hands(num);
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "Failed on input: {num}");
    }

    #[test]
    fn test_no_hand() {
        assert_hands(0, vec![]);
        assert_hands(1, vec![]);
        assert_hands(12, vec![]);
        assert_hands(13579, vec![]); // 5 distinct non-consecutive digits
        assert_hands(24680, vec![]); // Includes 0, no pairs, not consecutive
    }

    #[test]
    fn test_pair() {
        assert_hands(11, vec![Pair]);
        assert_hands(100, vec![Pair]); // Pair of zeros
        assert_hands(12341, vec![Pair]);
    }

    #[test]
    fn test_two_pair() {
        assert_hands(1122, vec![TwoPair]);
        assert_hands(12129, vec![TwoPair]);
        assert_hands(123132, vec![TwoPair]);
        assert_hands(90905, vec![TwoPair]); // Pairs of 9s and 0s
    }

    #[test]
    fn test_three_of_a_kind() {
        assert_hands(777, vec![ThreeOfAKind]);
        assert_hands(172737, vec![ThreeOfAKind]);
        assert_hands(10002, vec![ThreeOfAKind]);
    }

    #[test]
    fn test_straight() {
        assert_hands(12345, vec![Straight]); // Ascending
        assert_hands(98765, vec![Straight]); // Descending
        assert_hands(943210, vec![Straight]); // Contains 0-4 straight
    }

    #[test]
    fn test_full_house() {
        assert_hands(11122, vec![FullHouse]);
        assert_hands(23232, vec![FullHouse]); // Interleaved 3-of-a-kind + pair
        assert_hands(50505, vec![FullHouse]);
    }

    #[test]
    fn test_four_of_a_kind() {
        assert_hands(4444, vec![FourOfAKind]);
        assert_hands(199992, vec![FourOfAKind]);
        assert_hands(55555, vec![FourOfAKind]); // 5 of a kind falls back to FourOfAKind
    }

    #[test]
    fn test_multiple_hands_combined() {
        // Straight (1-5) + Pair (two 1s)
        assert_hands(112345, vec![Pair, Straight]);

        // Straight (1-5) + TwoPair (11 + 22)
        assert_hands(1123452, vec![TwoPair, Straight]);

        // Straight (1-5) + FullHouse (111 + 22)
        assert_hands(11123452, vec![FullHouse, Straight]);

        // FourOfAKind (3333) + Pair (88) — or FullHouse if 3333 + 88 also triggers FullHouse
        assert_hands(333388, vec![Pair, FourOfAKind]);
    }
}

