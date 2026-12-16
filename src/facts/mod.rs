use enum_map::{Enum, EnumMap};

pub mod poker_hands;
pub mod math_properties;

trait RarityPoints: Enum + Sized + Into<String> {
    fn rarity_map() -> EnumMap<Self, u32>;
}


