use enum_map::{enum_map, EnumMap, Enum};
use crate::facts::RarityPoints;
use crate::facts::math_properties::MathProperties::{SecondPower};

#[derive(Debug, Clone, Copy, Enum)]
enum MathProperties {
    SecondPower
}

impl Into<String> for MathProperties {
    fn into(self) -> String {
        match self {
            SecondPower => "".to_string()
        }
    }
}


impl RarityPoints for MathProperties {
    fn rarity_map() -> EnumMap<Self, u32> {
        enum_map! {
            SecondPower => 100,
        }
    }
}
