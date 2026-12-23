use crate::facts::RarityPoints;
use crate::facts::string_things::StringThings as S;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum StringThings {
    Palindrome,
}

impl RarityPoints for StringThings {
    fn category_name(&self) -> &'static str {
        "String"
    }

    fn rarity_points(&self) -> u32 {
        match self {
            S::Palindrome => 200,
        }
    }

    fn flavor_text(&self, _num: u32) -> String {
        match self {
            S::Palindrome => "Palindrome!".to_string(),
        }
    }

    fn produce_rarities(num: u32) -> Vec<Self> {
        let mut rarities = vec![];
        let num_str = num.to_string();

        if num_str == num_str.chars().rev().collect::<String>() {
            rarities.push(S::Palindrome);
        }

        rarities
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_palindrome_detection() {
        assert_eq!(StringThings::produce_rarities(0), vec![S::Palindrome]);
        assert_eq!(StringThings::produce_rarities(7), vec![S::Palindrome]);
        assert_eq!(StringThings::produce_rarities(1221), vec![S::Palindrome]);
        assert!(StringThings::produce_rarities(1234).is_empty());
    }

    #[test]
    fn test_palindrome_metadata_and_text() {
        let fact = S::Palindrome;

        assert_eq!(fact.category_name(), "String");
        assert_eq!(fact.rarity_points(), 200);
        assert_eq!(fact.flavor_text(1221), "Palindrome!");
        assert_eq!(fact.get_full_text(1221), "200 - Palindrome!");
    }
}
