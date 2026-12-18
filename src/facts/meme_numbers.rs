use crate::facts::RarityPoints;
use crate::facts::meme_numbers::MemeNumbers as M;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum MemeNumbers {
    MeaningOfLife,
    SexNumber,
    SixSeven,
    ExactMeaningOfLife,
    ExactSexNumber,
    ExactSixSeven,
}

impl RarityPoints for MemeNumbers {
    fn rarity_points(&self) -> u32 {
        match self {
            M::MeaningOfLife => 42,
            M::SexNumber => 69,
            M::SixSeven => 67,
            M::ExactMeaningOfLife => 420,
            M::ExactSexNumber => 690,
            M::ExactSixSeven => 670,
        }
    }

    fn flavor_text(&self, _num: u32) -> String {
        match self {
            M::MeaningOfLife => "Contains 42!".to_string(),
            M::SexNumber => "Contains 69!".to_string(),
            M::SixSeven => "Contains 67!".to_string(),
            M::ExactMeaningOfLife => "Exactly 42!".to_string(),
            M::ExactSexNumber => "Exactly 69!".to_string(),
            M::ExactSixSeven => "Exactly 67!".to_string(),
        }
    }

    fn produce_rarities(num: u32) -> Vec<Self> {
        match num.to_string().as_str() {
            "42" => vec![M::ExactMeaningOfLife],
            "69" => vec![M::ExactSexNumber],
            "67" => vec![M::ExactSixSeven],
            s if s.contains("42") => vec![M::MeaningOfLife],
            s if s.contains("69") => vec![M::SexNumber],
            s if s.contains("67") => vec![M::SixSeven],
            _ => vec![],
        }
    }
}
