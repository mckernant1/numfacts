use crate::facts::RarityPoints;
use crate::facts::chemistry::ChemistryProperties as C;
use periodic_table_on_an_enum::Element;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum ChemistryProperties {
    EqualsElement { element: Element },
    ContainsElement { element: Element },
}

impl RarityPoints for ChemistryProperties {
    fn category_name(&self) -> &'static str {
        "Chemistry"
    }

    fn rarity_points(&self) -> u32 {
        match self {
            C::EqualsElement { element } => 10 * element.get_atomic_number() as u32,
            C::ContainsElement { element } => element.get_atomic_number() as u32,
        }
    }

    fn flavor_text(&self, num: u32) -> String {
        match self {
            C::EqualsElement { element } => {
                format!("Number Equals Element: {} {num}", element.get_name())
            }
            C::ContainsElement { element } => format!(
                "Number Contains Element: {} {}",
                element.get_atomic_number(),
                element.get_name()
            ),
        }
    }

    fn produce_rarities(num: u32) -> Vec<Self> {
        let mut results = vec![];

        let mut contained_elements = get_all_sub_number_elements(num);

        if let Some(e) = Element::from_atomic_number(num as usize) {
            results.push(C::EqualsElement { element: e });
            contained_elements.remove(&e);
        }

        for element in contained_elements {
            results.push(C::ContainsElement { element });
        }

        results.sort_by_key(|it| it.rarity_points());
        results
    }
}

fn get_all_substrs_from_str(num_str: String) -> BTreeSet<String> {
    let mut sub_elements: BTreeSet<String> = BTreeSet::new();

    let (mut l, mut r) = (0, 1);

    while l < r {
        let substr = num_str[l..r].to_string();
        sub_elements.insert(substr.chars().next().unwrap().to_string());
        sub_elements.insert(substr);

        if r == num_str.len() || r - l > 2 {
            l += 1;
        } else {
            r += 1;
        }
    }

    sub_elements.iter().map(|it| it.to_string()).collect()
}

fn get_all_sub_number_elements(num: u32) -> BTreeSet<Element> {
    let num_str = num.to_string();

    let sub_elements = get_all_substrs_from_str(num_str);

    sub_elements
        .into_iter()
        .filter_map(|it| it.parse::<usize>().ok())
        .filter_map(Element::from_atomic_number)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    mod all_substrs {
        use super::*;

        fn assert_substrs(input: &str, expected: &[&str]) {
            let actual = get_all_substrs_from_str(input.to_string());
            let expected: BTreeSet<String> = expected.iter().map(|s| s.to_string()).collect();
            assert_eq!(actual, expected, "Failed on input: \"{input}\"");
        }

        #[test]
        fn test_empty_and_short_strings() {
            assert_substrs("7", &["7"]);
            assert_substrs("12", &["1", "2", "12"]);
            assert_substrs("123", &["1", "2", "3", "12", "23", "123"]);
        }

        #[test]
        fn test_longer_strings_cap_at_len_3() {
            // Length 4: no 4-char substrings ("1234") should be included
            assert_substrs(
                "1234",
                &["1", "2", "3", "4", "12", "23", "34", "123", "234"],
            );

            // Length 5
            assert_substrs(
                "12345",
                &[
                    "1", "2", "3", "4", "5", "12", "23", "34", "45", "123", "234", "345",
                ],
            );
        }

        #[test]
        fn test_deduplication_with_repeated_digits() {
            assert_substrs("111", &["1", "11", "111"]);
            assert_substrs("1212", &["1", "2", "12", "21", "121", "212"]);
        }

        #[test]
        fn test_leading_zeros_preserved() {
            // Ensures substrings like "0", "00", "01" aren't dropped or stripped
            assert_substrs("1002", &["0", "1", "2", "00", "02", "10", "002", "100"]);
        }
    }

    #[test]
    fn test_produce_rarities_finds_contained_and_exact_elements() {
        let helium = Element::from_atomic_number(2).unwrap();
        let carbon = Element::from_atomic_number(6).unwrap();
        let iron = Element::from_atomic_number(26).unwrap();

        assert_eq!(
            ChemistryProperties::produce_rarities(26),
            vec![
                C::ContainsElement { element: helium },
                C::ContainsElement { element: carbon },
                C::EqualsElement { element: iron },
            ]
        );
        assert!(ChemistryProperties::produce_rarities(0).is_empty());
    }

    #[test]
    fn test_rarity_points_and_text() {
        let hydrogen = C::ContainsElement {
            element: Element::from_atomic_number(1).unwrap(),
        };
        let iron = C::EqualsElement {
            element: Element::from_atomic_number(26).unwrap(),
        };

        assert_eq!(hydrogen.category_name(), "Chemistry");
        assert_eq!(hydrogen.rarity_points(), 1);
        assert_eq!(
            hydrogen.flavor_text(26),
            format!(
                "Number Contains Element: 1 {}",
                Element::from_atomic_number(1).unwrap().get_name()
            )
        );
        assert_eq!(iron.rarity_points(), 260);
        assert_eq!(
            iron.flavor_text(26),
            format!(
                "Number Equals Element: {} 26",
                Element::from_atomic_number(26).unwrap().get_name()
            )
        );
        assert_eq!(
            iron.get_full_text(26),
            format!("260 - {}", iron.flavor_text(26))
        );
    }
}
