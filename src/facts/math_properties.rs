use crate::facts::RarityPoints;
use crate::facts::math_properties::MathProperties::{HarshadNumber, NthPower};
use std::cmp::min;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
enum MathProperties {
    NthPower { base: u32, n: u32 },
    HarshadNumber { sum: u32 },
}

impl RarityPoints for MathProperties {
    fn rarity_points(&self) -> u32 {
        match self {
            NthPower { n, .. } => n * 100,
            HarshadNumber { .. } => 100,
        }
    }

    fn flavor_text(&self) -> String {
        match self {
            NthPower { base, n } => "".to_string(),
            _ => "".to_string(),
        }
    }

    fn produce_rarities(num: u128) -> Vec<Self> {
        let mut rarities: Vec<MathProperties> = vec![];
        let s = num.isqrt();
        for i in 2..min(num, 63) {

        }

        rarities
    }




}
