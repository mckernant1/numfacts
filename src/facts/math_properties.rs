use crate::facts::RarityPoints;
use crate::facts::math_properties::MathProperties::{HarshadNumber, NthPower, Prime, PronicNumber};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum MathProperties {
    NthPower { base: u32, n: u32 },
    HarshadNumber { sum: u32 },
    PronicNumber { a: u32, b: u32 },
    Prime,
}

impl RarityPoints for MathProperties {
    fn rarity_points(&self) -> u32 {
        match self {
            NthPower { n, .. } => n * 100,
            HarshadNumber { .. } => 100,
            Prime => 500,
            PronicNumber { a, b } => a+b*10
        }
    }

    fn flavor_text(&self, num: u32) -> String {
        match self {
            NthPower { base, n } => format!("Power: {base}^{n} = {num}"),
            HarshadNumber { sum } => format!("Harshad Number: {num} / {sum} = {}", num / sum),
            Prime => format!("Prime Number: {num}"),
            PronicNumber { a, b } => format!("Pronic Number: {a} x {b} = {num}")
        }
    }

    fn produce_rarities(num: u32) -> Vec<Self> {
        let mut rarities: Vec<MathProperties> = vec![];

        let powers = get_nth_powers(num);
        rarities.extend(powers);

        if let Some(harshad) = get_harshad_number(num) {
            rarities.push(harshad);
        }

        if let Some(pronic) = get_pronic_number(num) {
            rarities.push(pronic);
        }

        if is_prime(num) {
            rarities.push(Prime);
        }

        rarities
    }
}

fn is_prime(num: u32) -> bool {
    if num < 2 {
        return false;
    }

    if num == 2 || num == 3 {
        return true;
    }

    let limit = num.isqrt();

    for i in 3..=limit {
        if num.is_multiple_of(i) {
            return false;
        }
    }

    true
}

fn get_pronic_number(num: u32) -> Option<MathProperties> {


    for i in 0..=num.isqrt() {
        if i*(i+1) == num {
            return Some(PronicNumber { a: i, b: i + 1 });
        }
    }

    None
}

fn get_harshad_number(num: u32) -> Option<MathProperties> {
    if num == 0 {
        return None;
    }

    let sum_of_digits = num
        .to_string()
        .chars()
        .filter_map(|it| it.to_digit(10))
        .sum::<u32>();

    if num.is_multiple_of(sum_of_digits) {
        Some(HarshadNumber { sum: sum_of_digits })
    } else {
        None
    }
}

fn get_nth_powers(num: u32) -> BTreeSet<MathProperties> {
    let mut powers: BTreeSet<MathProperties> = BTreeSet::new();

    for base in 2..=num.isqrt() {
        for n in 2..=num.ilog(base) {
            if base.checked_pow(n) == Some(num) {
                powers.insert(NthPower { base, n });
            }
        }
    }

    powers
}

#[cfg(test)]
mod tests {
    use super::*;

    mod harshad_numbers {
        use super::*;

        fn assert_harshad(num: u32, expected: Option<MathProperties>) {
            assert_eq!(get_harshad_number(num), expected, "Failed on input: {num}");
        }

        #[test]
        fn test_single_digit_numbers() {
            // Every positive single-digit number is divisible by itself
            assert_harshad(1, Some(HarshadNumber { sum: 1 }));
            assert_harshad(5, Some(HarshadNumber { sum: 5 }));
            assert_harshad(9, Some(HarshadNumber { sum: 9 }));
        }

        #[test]
        fn test_valid_harshad_numbers() {
            assert_harshad(10, Some(HarshadNumber { sum: 1 })); // 10 % 1 == 0
            assert_harshad(12, Some(HarshadNumber { sum: 3 })); // 12 % 3 == 0
            assert_harshad(18, Some(HarshadNumber { sum: 9 })); // 18 % 9 == 0
            assert_harshad(21, Some(HarshadNumber { sum: 3 })); // 21 % 3 == 0
            assert_harshad(1729, Some(HarshadNumber { sum: 19 })); // Hardy-Ramanujan number: 1729 % 19 == 0
        }

        #[test]
        fn test_non_harshad_numbers() {
            assert_harshad(11, None); // 11 % 2 != 0
            assert_harshad(13, None); // 13 % 4 != 0
            assert_harshad(19, None); // 19 % 10 != 0
            assert_harshad(101, None); // 101 % 2 != 0
        }

        #[test]
        fn test_edge_cases() {
            // 0 has digit sum 0 (avoid division by zero)
            assert_harshad(0, None);

            // Large u32 Harshad number: 1,000,000,000 (sum = 1)
            assert_harshad(1_000_000_000, Some(HarshadNumber { sum: 1 }));

            // u32::MAX (4_294_967_295 -> digit sum = 46; 4294967295 % 46 == 25 != 0)
            assert_harshad(u32::MAX, None);
        }
    }

    mod n_powers {
        use super::*;
        fn assert_nth_powers(num: u32, mut expected: Vec<MathProperties>) {
            let actual = get_nth_powers(num);
            let actual = actual.iter().cloned().collect::<Vec<_>>();
            expected.sort();
            assert_eq!(actual, expected, "Failed on input: {num}");
        }

        #[test]
        fn test_non_powers() {
            assert_nth_powers(2, vec![]);
            assert_nth_powers(3, vec![]);
            assert_nth_powers(10, vec![]);
            assert_nth_powers(12, vec![]);
            assert_nth_powers(99, vec![]);
            assert_nth_powers(1_000_000_007, vec![]); // Large prime
        }

        #[test]
        fn test_single_powers() {
            assert_nth_powers(4, vec![NthPower { base: 2, n: 2 }]);
            assert_nth_powers(9, vec![NthPower { base: 3, n: 2 }]);
            assert_nth_powers(27, vec![NthPower { base: 3, n: 3 }]);
            assert_nth_powers(32, vec![NthPower { base: 2, n: 5 }]);
            assert_nth_powers(125, vec![NthPower { base: 5, n: 3 }]);
            assert_nth_powers(243, vec![NthPower { base: 3, n: 5 }]);
            assert_nth_powers(1000, vec![NthPower { base: 10, n: 3 }]);
        }

        #[test]
        fn test_multiple_powers() {
            // 2^4 = 4^2 = 16
            assert_nth_powers(
                16,
                vec![NthPower { base: 4, n: 2 }, NthPower { base: 2, n: 4 }],
            );

            // 2^6 = 4^3 = 8^2 = 64
            assert_nth_powers(
                64,
                vec![
                    NthPower { base: 8, n: 2 },
                    NthPower { base: 4, n: 3 },
                    NthPower { base: 2, n: 6 },
                ],
            );

            // 3^6 = 9^3 = 27^2 = 729
            assert_nth_powers(
                729,
                vec![
                    NthPower { base: 27, n: 2 },
                    NthPower { base: 9, n: 3 },
                    NthPower { base: 3, n: 6 },
                ],
            );

            // 2^16 = 4^8 = 16^4 = 256^2 = 65536
            assert_nth_powers(
                65_536,
                vec![
                    NthPower { base: 256, n: 2 },
                    NthPower { base: 16, n: 4 },
                    NthPower { base: 4, n: 8 },
                    NthPower { base: 2, n: 16 },
                ],
            );
        }

        #[test]
        fn test_zero_and_one() {
            assert_nth_powers(0, vec![]);
            assert_nth_powers(1, vec![]);
        }
    }
}
