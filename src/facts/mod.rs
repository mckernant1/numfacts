use crate::facts::chemistry::ChemistryProperties;
use crate::facts::math_properties::MathProperties;
use crate::facts::meme_numbers::MemeNumbers;
use crate::facts::poker_hands::PokerHand;
use crate::facts::string_things::StringThings;

mod chemistry;
mod math_properties;
mod meme_numbers;
mod poker_hands;
mod string_things;

pub trait RarityPoints: Sized {
    fn category_name(&self) -> &'static str;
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
    fn category_name(&self) -> &'static str {
        match self {
            NumberFact::Chemistry(c) => c.category_name(),
            NumberFact::PokerHand(p) => p.category_name(),
            NumberFact::MathProperties(m) => m.category_name(),
            NumberFact::MemeNumbers(m) => m.category_name(),
            NumberFact::StringThings(s) => s.category_name(),
        }
    }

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
            Self::StringThings(s) => s.flavor_text(num),
        }
    }

    fn produce_rarities(num: u32) -> Vec<Self> {
        let mut facts = vec![];
        facts.extend(
            ChemistryProperties::produce_rarities(num)
                .into_iter()
                .map(Self::Chemistry),
        );
        facts.extend(
            PokerHand::produce_rarities(num)
                .into_iter()
                .map(Self::PokerHand),
        );
        facts.extend(
            MathProperties::produce_rarities(num)
                .into_iter()
                .map(Self::MathProperties),
        );
        facts.extend(
            MemeNumbers::produce_rarities(num)
                .into_iter()
                .map(Self::MemeNumbers),
        );
        facts.extend(
            StringThings::produce_rarities(num)
                .into_iter()
                .map(Self::StringThings),
        );
        facts
    }
}

pub fn get_all_num_facts(num: u32) -> Vec<NumberFact> {
    NumberFact::produce_rarities(num)
}
