pub mod poker_hands;
pub mod math_properties;

trait RarityPoints: Sized {
    fn rarity_points(&self) -> u32;
    fn flavor_text(&self) -> String;

    fn produce_rarities(num: u128) -> Vec<Self>;
}


