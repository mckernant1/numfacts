use crate::facts::math_properties::MathProperties;
use crate::facts::poker_hands::PokerHand;

pub mod math_properties;
pub mod poker_hands;

trait RarityPoints: Sized {
    fn rarity_points(&self) -> u32;
    fn flavor_text(&self, num: u32) -> String;

    fn produce_rarities(num: u32) -> Vec<Self>;
}

pub fn get_all_flavor_texts(num: u32) -> (Vec<String>, u32) {
    let mut flavors = vec![];
    let mut sum = 0;

    for p in MathProperties::produce_rarities(num) {
        flavors.push(p.flavor_text(num));
        sum += p.rarity_points();
    }

    for p in PokerHand::produce_rarities(num) {
        flavors.push(p.flavor_text(num));
        sum += p.rarity_points();
    }

    (flavors, sum)
}
