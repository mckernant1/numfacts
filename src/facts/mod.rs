use crate::facts::chemistry::ChemistryProperties;
use crate::facts::math_properties::MathProperties;
use crate::facts::meme_numbers::MemeNumbers;
use crate::facts::poker_hands::PokerHand;
use crate::facts::string_things::StringThings;

pub mod chemistry;
pub mod math_properties;
pub mod poker_hands;
pub mod meme_numbers;
pub mod string_things;

trait RarityPoints: Sized {
    fn rarity_points(&self) -> u32;
    fn flavor_text(&self, num: u32) -> String;

    fn get_full_text(&self, num: u32) -> String {
        format!("{} - {}", self.rarity_points(), self.flavor_text(num))
    }

    fn produce_rarities(num: u32) -> Vec<Self>;
}

pub enum NumberFact {
    Chemistry(ChemistryProperties),
    PokerHand(PokerHand),
    MathProperties(MathProperties),
    MemeNumbers(MemeNumbers),
    StringThings(StringThings),
}

impl RarityPoints for NumberFact {
    fn rarity_points(&self) -> u32 {
        match self {
            NumberFact::Chemistry(c) => c.rarity_points(),
            NumberFact::PokerHand(p) => p.rarity_points(),
            NumberFact::MathProperties(m) => m.rarity_points(),
            NumberFact::MemeNumbers(m) => m.rarity_points(),
            NumberFact::StringThings(s) => s.rarity_points(),
        }
    }

    fn flavor_text(&self, num: u32) -> String {
        match self {
            Self::Chemistry(c) => c.flavor_text(num),
            Self::PokerHand(p) => p.flavor_text(num),
            Self::MathProperties(m) => m.flavor_text(num),
            Self::MemeNumbers(m) => m.flavor_text(num),
            Self::StringThings(s) => s.flavor_text(num)
        }
    }

    fn produce_rarities(num: u32) -> Vec<Self> {
        let mut facts = vec![];
        facts.extend(ChemistryProperties::produce_rarities(num).into_iter().map(Self::Chemistry));
        facts.extend(PokerHand::produce_rarities(num).into_iter().map(Self::PokerHand));
        facts.extend(MathProperties::produce_rarities(num).into_iter().map(Self::MathProperties));
        facts.extend(MemeNumbers::produce_rarities(num).into_iter().map(Self::MemeNumbers));
        facts.extend(StringThings::produce_rarities(num).into_iter().map(Self::StringThings));
        facts
    }
}

pub fn get_all_flavor_texts(num: u32) -> (Vec<String>, u32) {
    let facts = NumberFact::produce_rarities(num);

    let sum = facts.iter().map(|f| f.rarity_points()).sum();
    let flavors = facts.into_iter().map(|f| f.get_full_text(num)).collect();

    (flavors, sum)
}
