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
