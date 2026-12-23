use crate::facts::RarityPoints;
use crate::facts::math_properties::MathProperties as M;
use itertools::Itertools;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum MathProperties {
    NthPower { base: u32, n: u32 },
    HarshadNumber { sum: u32 },
    PronicNumber { a: u32, b: u32 },
    Prime,
    ArmstrongNumber { digits: Vec<u32>, len: u32 },
    Fibonacci,
}

impl RarityPoints for MathProperties {
    fn category_name(&self) -> &'static str {
        "Math"
    }

    fn rarity_points(&self) -> u32 {
        match self {
            M::NthPower { n, .. } => n * 100,
            M::HarshadNumber { .. } => 100,
            M::Prime => 500,
            M::PronicNumber { a, b } => a + b * 10,
            M::ArmstrongNumber { .. } => 500,
            M::Fibonacci => 200,
        }
    }

    fn flavor_text(&self, num: u32) -> String {
        match self {
            M::NthPower { base, n } => format!("Power: {base}^{n} = {num}"),
            M::HarshadNumber { sum } => format!("Harshad Number: {num} / {sum} = {}", num / sum),
            M::Prime => format!("Prime Number: {num}"),
            M::PronicNumber { a, b } => format!("Pronic Number: {a} x {b} = {num}"),
            M::ArmstrongNumber { digits, len } => format!(
                "Armstrong Number: {} = {num}",
                digits
                    .iter()
                    .map(|it| format!("{it}^{len}").to_string())
                    .join(" + "),
            ),
            M::Fibonacci => "Fibonacci!".to_string(),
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
            rarities.push(M::Prime);
        }

        if is_fibonacci(num) {
            rarities.push(M::Fibonacci);
        }

        if let Some(armstrong) = get_armstrong_number(num) {
            rarities.push(armstrong);
        }

        rarities
    }
}

fn is_fibonacci(num: u32) -> bool {
    if num == 0 {
        return true;
    }

    let num = num as u128;
    let sq_check_1 = 5 * num.pow(2) + 4;
    let sq_check_2 = 5 * num.pow(2) - 4;

    sq_check_1.isqrt().pow(2) == sq_check_1 || sq_check_2.isqrt().pow(2) == sq_check_2
}

fn get_armstrong_number(num: u32) -> Option<MathProperties> {
    let num_str = num.to_string();
    let len = num_str.len() as u32;

    let digits: Vec<u32> = num_str.chars().map(|it| it.to_digit(10).unwrap()).collect();

    let possible_armstrong = digits.iter().fold(0, |acc, it| acc + it.pow(len));

    if possible_armstrong == num {
        Some(M::ArmstrongNumber { digits, len })
    } else {
        None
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

    for i in 2..=limit {
        if num.is_multiple_of(i) {
            return false;
        }
    }

    true
}

fn get_pronic_number(num: u32) -> Option<MathProperties> {
    for i in 0..=num.isqrt() {
        if i * (i + 1) == num {
            return Some(MathProperties::PronicNumber { a: i, b: i + 1 });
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
        Some(M::HarshadNumber { sum: sum_of_digits })
    } else {
        None
    }
}

fn get_nth_powers(num: u32) -> BTreeSet<MathProperties> {
    let mut powers: BTreeSet<MathProperties> = BTreeSet::new();

    for base in 2..=num.isqrt() {
        for n in 2..=num.ilog(base) {
            if base.checked_pow(n) == Some(num) {
                powers.insert(M::NthPower { base, n });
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
            assert_harshad(1, Some(M::HarshadNumber { sum: 1 }));
            assert_harshad(5, Some(M::HarshadNumber { sum: 5 }));
            assert_harshad(9, Some(M::HarshadNumber { sum: 9 }));
        }

        #[test]
        fn test_valid_harshad_numbers() {
            assert_harshad(10, Some(M::HarshadNumber { sum: 1 })); // 10 % 1 == 0
            assert_harshad(12, Some(M::HarshadNumber { sum: 3 })); // 12 % 3 == 0
            assert_harshad(18, Some(M::HarshadNumber { sum: 9 })); // 18 % 9 == 0
            assert_harshad(21, Some(M::HarshadNumber { sum: 3 })); // 21 % 3 == 0
            assert_harshad(1729, Some(M::HarshadNumber { sum: 19 })); // Hardy-Ramanujan number: 1729 % 19 == 0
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
            assert_harshad(1_000_000_000, Some(M::HarshadNumber { sum: 1 }));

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
            assert_nth_powers(4, vec![M::NthPower { base: 2, n: 2 }]);
            assert_nth_powers(9, vec![M::NthPower { base: 3, n: 2 }]);
            assert_nth_powers(27, vec![M::NthPower { base: 3, n: 3 }]);
            assert_nth_powers(32, vec![M::NthPower { base: 2, n: 5 }]);
            assert_nth_powers(125, vec![M::NthPower { base: 5, n: 3 }]);
            assert_nth_powers(243, vec![M::NthPower { base: 3, n: 5 }]);
            assert_nth_powers(1000, vec![M::NthPower { base: 10, n: 3 }]);
        }

        #[test]
        fn test_multiple_powers() {
            // 2^4 = 4^2 = 16
            assert_nth_powers(
                16,
                vec![M::NthPower { base: 4, n: 2 }, M::NthPower { base: 2, n: 4 }],
            );

            // 2^6 = 4^3 = 8^2 = 64
            assert_nth_powers(
                64,
                vec![
                    M::NthPower { base: 8, n: 2 },
                    M::NthPower { base: 4, n: 3 },
                    M::NthPower { base: 2, n: 6 },
                ],
            );

            // 3^6 = 9^3 = 27^2 = 729
            assert_nth_powers(
                729,
                vec![
                    M::NthPower { base: 27, n: 2 },
                    M::NthPower { base: 9, n: 3 },
                    M::NthPower { base: 3, n: 6 },
                ],
            );

            // 2^16 = 4^8 = 16^4 = 256^2 = 65536
            assert_nth_powers(
                65_536,
                vec![
                    M::NthPower { base: 256, n: 2 },
                    M::NthPower { base: 16, n: 4 },
                    M::NthPower { base: 4, n: 8 },
                    M::NthPower { base: 2, n: 16 },
                ],
            );
        }

        #[test]
        fn test_zero_and_one() {
            assert_nth_powers(0, vec![]);
            assert_nth_powers(1, vec![]);
        }
    }

    #[test]
    fn test_prime_detection() {
        for num in [0, 1, 4, 9, 25, u32::MAX] {
            assert!(!is_prime(num), "{num} should not be prime");
        }
        for num in [2, 3, 5, 97] {
            assert!(is_prime(num), "{num} should be prime");
        }
    }

    #[test]
    fn test_pronic_detection() {
        assert_eq!(get_pronic_number(0), Some(M::PronicNumber { a: 0, b: 1 }));
        assert_eq!(get_pronic_number(2), Some(M::PronicNumber { a: 1, b: 2 }));
        assert_eq!(get_pronic_number(12), Some(M::PronicNumber { a: 3, b: 4 }));
        assert_eq!(get_pronic_number(14), None);
        assert_eq!(get_pronic_number(u32::MAX), None);
    }

    #[test]
    fn test_armstrong_detection() {
        assert_eq!(
            get_armstrong_number(0),
            Some(M::ArmstrongNumber {
                digits: vec![0],
                len: 1,
            })
        );
        assert_eq!(
            get_armstrong_number(153),
            Some(M::ArmstrongNumber {
                digits: vec![1, 5, 3],
                len: 3,
            })
        );
        assert_eq!(
            get_armstrong_number(9474),
            Some(M::ArmstrongNumber {
                digits: vec![9, 4, 7, 4],
                len: 4,
            })
        );
        assert_eq!(get_armstrong_number(154), None);
    }

    #[test]
    fn test_fibonacci_detection() {
        for num in [0, 1, 2, 3, 5, 13, 144] {
            assert!(is_fibonacci(num), "{num} should be Fibonacci");
        }
        for num in [4, 6, 14, 145] {
            assert!(!is_fibonacci(num), "{num} should not be Fibonacci");
        }
    }

    #[test]
    fn test_produce_rarities_combines_math_properties() {
        assert_eq!(
            MathProperties::produce_rarities(153),
            vec![
                M::HarshadNumber { sum: 9 },
                M::ArmstrongNumber {
                    digits: vec![1, 5, 3],
                    len: 3,
                },
            ]
        );
        assert!(MathProperties::produce_rarities(1).contains(&M::Fibonacci));
        assert!(MathProperties::produce_rarities(7).contains(&M::Prime));
    }

    #[test]
    fn test_rarity_points_and_flavor_text() {
        let cases = [
            (M::NthPower { base: 2, n: 3 }, 300, 8, "Power: 2^3 = 8"),
            (
                M::HarshadNumber { sum: 3 },
                100,
                12,
                "Harshad Number: 12 / 3 = 4",
            ),
            (
                M::PronicNumber { a: 3, b: 4 },
                43,
                12,
                "Pronic Number: 3 x 4 = 12",
            ),
            (M::Prime, 500, 7, "Prime Number: 7"),
            (
                M::ArmstrongNumber {
                    digits: vec![1, 5, 3],
                    len: 3,
                },
                500,
                153,
                "Armstrong Number: 1^3 + 5^3 + 3^3 = 153",
            ),
            (M::Fibonacci, 200, 13, "Fibonacci!"),
        ];

        for (fact, points, num, text) in cases {
            assert_eq!(fact.category_name(), "Math");
            assert_eq!(fact.rarity_points(), points);
            assert_eq!(fact.flavor_text(num), text);
        }
    }
}
