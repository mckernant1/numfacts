use crate::facts::RarityPoints;
use crate::facts::poker_hands::PokerHand::{
    FourOfAKind, FullHouse, Pair, Straight, ThreeOfAKind, TwoPair,
};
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
    fn rarity_points(&self) -> u32 {
        match self {
            Pair { .. } => 10,
            TwoPair { .. } => 25,
            ThreeOfAKind { .. } => 50,
            Straight { .. } => 100,
            FullHouse { .. } => 250,
            FourOfAKind { .. } => 500,
        }
    }

    fn flavor_text(&self, _: u32) -> String {
        match self {
            Pair { val } => format!("Pair of {val}s!"),
            TwoPair(UnorderedPair(a, b)) => format!("Two pair of {a}s and {b}s!"),
            ThreeOfAKind { val } => format!("Three of a kind {val}!"),
            Straight { v } => format!(
                "Straight of {}!",
                v.iter().map(|it| it.to_string()).collect::<String>()
            ),
            FullHouse { two, three } => format!("Full house of {two} and {three}!"),
            FourOfAKind { val } => format!("Four of a kind {val}!"),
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

    for &digit in digit_list.iter() {
        digit_count_map
            .entry(digit)
            .and_modify(|e| *e += 1)
            .or_insert(1);

        let mut descending = true;

        if digit != 0 && straight_builder.front() == Some(&(digit - 1)) {
            descending = false;
            straight_builder.push_front(digit);
        } else if straight_builder.back() == Some(&(digit + 1)) {
            descending = true;
            straight_builder.push_back(digit);
        } else {
            straight_builder.clear();
            straight_builder.push_front(digit);
        }

        if straight_builder.len() == 5 {
            hands.insert(Straight {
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
            4.. => Some(FourOfAKind { val: digit }),
            3 => Some(ThreeOfAKind { val: digit }),
            2 if hands
                .iter()
                .any(|it| matches!(it, TwoPair { .. } | Pair { .. })) =>
            {
                hands
                    .extract_if(.., |it| matches!(it, TwoPair { .. } | Pair { .. }))
                    .find_map(|it| match it {
                        Pair { val: num } => Some(TwoPair(UnorderedPair::new(num, digit))),
                        TwoPair(pair) => Some(TwoPair(pair)),
                        _ => None,
                    })
            }
            2 => Some(Pair { val: digit }),
            _ => None,
        };
        if let Some(hand_to_add) = hand_to_add {
            hands.insert(hand_to_add);
        }
    }

    let full_house_found = hands
        .iter()
        .find_map(|it| match it {
            ThreeOfAKind { val: num } => Some((it.clone(), *num)),
            _ => None,
        })
        .zip(hands.iter().find_map(|it| match it {
            Pair { val: num } => Some((it.clone(), *num)),
            _ => None,
        }));

    if let Some(((three, three_digit), (pair, pair_digit))) = full_house_found {
        hands.remove(&three);
        hands.remove(&pair);
        hands.insert(FullHouse {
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
        assert_hands(11, vec![Pair { val: 1 }]);
        assert_hands(100, vec![Pair { val: 0 }]); // Pair of zeros
        assert_hands(12341, vec![Pair { val: 1 }]);
    }

    #[test]
    fn test_two_pair() {
        assert_hands(1122, vec![TwoPair(UnorderedPair::new(1, 2))]);
        assert_hands(12129, vec![TwoPair(UnorderedPair::new(1, 2))]);
        assert_hands(123132, vec![TwoPair(UnorderedPair::new(1, 2))]);
        assert_hands(90905, vec![TwoPair(UnorderedPair::new(9, 0))]);
    }

    #[test]
    fn test_three_of_a_kind() {
        assert_hands(777, vec![ThreeOfAKind { val: 7 }]);
        assert_hands(172737, vec![ThreeOfAKind { val: 7 }]);
        assert_hands(10002, vec![ThreeOfAKind { val: 0 }]);
    }

    #[test]
    fn test_straight() {
        assert_hands(
            12345,
            vec![Straight {
                v: vec![1, 2, 3, 4, 5],
            }],
        ); // Ascending
        assert_hands(
            98765,
            vec![Straight {
                v: vec![9, 8, 7, 6, 5],
            }],
        ); // Descending
        assert_hands(
            943210,
            vec![Straight {
                v: vec![4, 3, 2, 1, 0],
            }],
        );
    }

    #[test]
    fn test_full_house() {
        assert_hands(11122, vec![FullHouse { two: 2, three: 1 }]);
        assert_hands(23232, vec![FullHouse { two: 3, three: 2 }]); // Interleaved 3-of-a-kind + pair
        assert_hands(50505, vec![FullHouse { two: 0, three: 5 }]);
    }

    #[test]
    fn test_four_of_a_kind() {
        assert_hands(4444, vec![FourOfAKind { val: 4 }]);
        assert_hands(199992, vec![FourOfAKind { val: 9 }]);
        assert_hands(55555, vec![FourOfAKind { val: 5 }]); // 5 of a kind falls back to FourOfAKind
    }

    #[test]
    fn test_multiple_hands_combined() {
        // Straight (1-5) + Pair (two 1s)
        assert_hands(
            112345,
            vec![
                Pair { val: 1 },
                Straight {
                    v: vec![1, 2, 3, 4, 5],
                },
            ],
        );

        // Straight (1-5) + TwoPair (11 + 22)
        assert_hands(
            1123452,
            vec![
                TwoPair(UnorderedPair::new(1, 2)),
                Straight {
                    v: vec![1, 2, 3, 4, 5],
                },
            ],
        );

        // Straight (1-5) + FullHouse (111 + 22)
        assert_hands(
            11123452,
            vec![
                FullHouse { three: 1, two: 2 },
                Straight {
                    v: vec![1, 2, 3, 4, 5],
                },
            ],
        );

        // FourOfAKind (3333) + Pair (88) — or FullHouse if 3333 + 88 also triggers FullHouse
        assert_hands(333388, vec![Pair { val: 8 }, FourOfAKind { val: 3 }]);
    }
}
