use crate::facts::RarityPoints;
use crate::facts::poker_hands::PokerHand as P;
use crate::util::UnorderedPair;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Eq, Hash, PartialEq, Debug, Clone, Ord, PartialOrd)]
pub enum PokerHand {
    Pair { val: u32 },
    TwoPair(UnorderedPair<u32>),
    ThreeOfAKind { val: u32 },
    Straight { v: Vec<u32> },
    FullHouse { two: u32, three: u32 },
    FourOfAKind { val: u32 },
}

impl RarityPoints for PokerHand {
    fn category_name(&self) -> &'static str {
        "Poker"
    }

    fn rarity_points(&self) -> u32 {
        match self {
            P::Pair { .. } => 10,
            P::TwoPair { .. } => 25,
            P::ThreeOfAKind { .. } => 50,
            P::Straight { .. } => 100,
            P::FullHouse { .. } => 250,
            P::FourOfAKind { .. } => 500,
        }
    }

    fn flavor_text(&self, _: u32) -> String {
        match self {
            P::Pair { val } => format!("Pair of {val}s!"),
            P::TwoPair(UnorderedPair(a, b)) => format!("Two pair of {a}s and {b}s!"),
            P::ThreeOfAKind { val } => format!("Three of a kind {val}!"),
            P::Straight { v } => format!(
                "Straight of {}!",
                v.iter().map(|it| it.to_string()).collect::<String>()
            ),
            P::FullHouse { two, three } => format!("Full house of {two} and {three}!"),
            P::FourOfAKind { val } => format!("Four of a kind {val}!"),
        }
    }

    fn produce_rarities(num: u32) -> Vec<Self> {
        get_all_poker_hands(num)
    }
}

fn get_all_poker_hands(num: u32) -> Vec<PokerHand> {
    let digit_list = num
        .to_string()
        .chars()
        .filter_map(|c| c.to_digit(10))
        .collect::<Vec<u32>>();

    let mut digit_count_map: BTreeMap<u32, u64> = BTreeMap::new();
    let mut hands: BTreeSet<PokerHand> = BTreeSet::new();

    let mut straight_builder: VecDeque<u32> = VecDeque::new();
    let mut descending = true;

    for &digit in digit_list.iter() {
        digit_count_map
            .entry(digit)
            .and_modify(|e| *e += 1)
            .or_insert(1);

        if digit != 0
            && straight_builder.front() == Some(&(digit - 1))
            && ((straight_builder.len() >= 2 && !descending) || straight_builder.len() < 2)
        {
            descending = false;
            straight_builder.push_front(digit);
        } else if straight_builder.back() == Some(&(digit + 1))
            && ((straight_builder.len() >= 2 && descending) || straight_builder.len() < 2)
        {
            descending = true;
            straight_builder.push_back(digit);
        } else {
            straight_builder.clear();
            straight_builder.push_front(digit);
        }

        if straight_builder.len() == 5 {
            hands.insert(P::Straight {
                v: if descending {
                    straight_builder.iter().cloned().collect()
                } else {
                    straight_builder.iter().cloned().rev().collect()
                },
            });
        }
    }

    for (&digit, count) in digit_count_map.iter() {
        let hand_to_add: Option<PokerHand> = match count {
            4.. => Some(P::FourOfAKind { val: digit }),
            3 => Some(P::ThreeOfAKind { val: digit }),
            2 if hands
                .iter()
                .any(|it| matches!(it, P::TwoPair { .. } | P::Pair { .. })) =>
            {
                hands
                    .extract_if(.., |it| matches!(it, P::TwoPair { .. } | P::Pair { .. }))
                    .find_map(|it| match it {
                        P::Pair { val: num } => Some(P::TwoPair(UnorderedPair::new(num, digit))),
                        P::TwoPair(pair) => Some(P::TwoPair(pair)),
                        _ => None,
                    })
            }
            2 => Some(P::Pair { val: digit }),
            _ => None,
        };
        if let Some(hand_to_add) = hand_to_add {
            hands.insert(hand_to_add);
        }
    }

    let full_house_found = hands
        .iter()
        .find_map(|it| match it {
            P::ThreeOfAKind { val: num } => Some((it.clone(), *num)),
            _ => None,
        })
        .zip(hands.iter().find_map(|it| match it {
            P::Pair { val: num } => Some((it.clone(), *num)),
            _ => None,
        }));

    if let Some(((three, three_digit), (pair, pair_digit))) = full_house_found {
        hands.remove(&three);
        hands.remove(&pair);
        hands.insert(P::FullHouse {
            three: three_digit,
            two: pair_digit,
        });
    }

    hands.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compares returned hands regardless of Vec ordering and prints the failing input.
    fn assert_hands(num: u32, mut expected: Vec<PokerHand>) {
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
        assert_hands(11, vec![P::Pair { val: 1 }]);
        assert_hands(100, vec![P::Pair { val: 0 }]); // Pair of zeros
        assert_hands(12341, vec![P::Pair { val: 1 }]);
    }

    #[test]
    fn test_two_pair() {
        assert_hands(1122, vec![P::TwoPair(UnorderedPair::new(1, 2))]);
        assert_hands(12129, vec![P::TwoPair(UnorderedPair::new(1, 2))]);
        assert_hands(123132, vec![P::TwoPair(UnorderedPair::new(1, 2))]);
        assert_hands(90905, vec![P::TwoPair(UnorderedPair::new(9, 0))]);
    }

    #[test]
    fn test_three_of_a_kind() {
        assert_hands(777, vec![P::ThreeOfAKind { val: 7 }]);
        assert_hands(172737, vec![P::ThreeOfAKind { val: 7 }]);
        assert_hands(10002, vec![P::ThreeOfAKind { val: 0 }]);
    }

    #[test]
    fn test_straight() {
        assert_hands(
            12345,
            vec![P::Straight {
                v: vec![1, 2, 3, 4, 5],
            }],
        ); // Ascending
        assert_hands(
            98765,
            vec![P::Straight {
                v: vec![9, 8, 7, 6, 5],
            }],
        ); // Descending
        assert_hands(
            943210,
            vec![P::Straight {
                v: vec![4, 3, 2, 1, 0],
            }],
        );
        assert_hands(8543261, vec![]);
    }

    #[test]
    fn test_full_house() {
        assert_hands(11122, vec![P::FullHouse { two: 2, three: 1 }]);
        assert_hands(23232, vec![P::FullHouse { two: 3, three: 2 }]); // Interleaved 3-of-a-kind + pair
        assert_hands(50505, vec![P::FullHouse { two: 0, three: 5 }]);
    }

    #[test]
    fn test_four_of_a_kind() {
        assert_hands(4444, vec![P::FourOfAKind { val: 4 }]);
        assert_hands(199992, vec![P::FourOfAKind { val: 9 }]);
        assert_hands(55555, vec![P::FourOfAKind { val: 5 }]); // 5 of a kind falls back to FourOfAKind
    }

    #[test]
    fn test_multiple_hands_combined() {
        // Straight (1-5) + Pair (two 1s)
        assert_hands(
            112345,
            vec![
                P::Pair { val: 1 },
                P::Straight {
                    v: vec![1, 2, 3, 4, 5],
                },
            ],
        );

        // Straight (1-5) + TwoPair (11 + 22)
        assert_hands(
            1123452,
            vec![
                P::TwoPair(UnorderedPair::new(1, 2)),
                P::Straight {
                    v: vec![1, 2, 3, 4, 5],
                },
            ],
        );

        // Straight (1-5) + FullHouse (111 + 22)
        assert_hands(
            11123452,
            vec![
                P::FullHouse { three: 1, two: 2 },
                P::Straight {
                    v: vec![1, 2, 3, 4, 5],
                },
            ],
        );

        // FourOfAKind (3333) + Pair (88) — or FullHouse if 3333 + 88 also triggers FullHouse
        assert_hands(333388, vec![P::Pair { val: 8 }, P::FourOfAKind { val: 3 }]);
    }

    #[test]
    fn test_rarity_points_and_flavor_text() {
        let cases = [
            (P::Pair { val: 4 }, 10, "Pair of 4s!"),
            (
                P::TwoPair(UnorderedPair::new(2, 7)),
                25,
                "Two pair of 2s and 7s!",
            ),
            (P::ThreeOfAKind { val: 3 }, 50, "Three of a kind 3!"),
            (
                P::Straight {
                    v: vec![1, 2, 3, 4, 5],
                },
                100,
                "Straight of 12345!",
            ),
            (
                P::FullHouse { two: 2, three: 3 },
                250,
                "Full house of 2 and 3!",
            ),
            (P::FourOfAKind { val: 9 }, 500, "Four of a kind 9!"),
        ];

        for (hand, points, text) in cases {
            assert_eq!(hand.category_name(), "Poker");
            assert_eq!(hand.rarity_points(), points);
            assert_eq!(hand.flavor_text(12345), text);
        }
    }
}
