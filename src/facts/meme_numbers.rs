use crate::facts::meme_numbers::MemeNumbers::{ExactMeaningOfLife, ExactSexNumber, ExactSixSeven, MeaningOfLife, SexNumber, SixSeven};
use crate::facts::RarityPoints;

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
            MeaningOfLife => 42,
            SexNumber => 69,
            SixSeven => 67,
            ExactMeaningOfLife => 420,
            ExactSexNumber => 690,
            ExactSixSeven => 670
        }
    }

    fn flavor_text(&self, _num: u32) -> String {
        match self {
            MeaningOfLife => "Contains 42!".to_string(),
            SexNumber => "Contains 69!".to_string(),
            SixSeven => "Contains 67!".to_string(),
            ExactMeaningOfLife => "Exactly 42!".to_string(),
            ExactSexNumber => "Exactly 69!".to_string(),
            ExactSixSeven => "Exactly 67!".to_string(),
        }
    }

    fn produce_rarities(num: u32) -> Vec<Self> {
        match num.to_string().as_str() {
            "42" => vec![ExactMeaningOfLife],
            "69" => vec![ExactSexNumber],
            "67" => vec![ExactSixSeven],
            s if s.contains("42") => vec![MeaningOfLife],
            s if s.contains("69") => vec![SexNumber],
            s if s.contains("67") => vec![SixSeven],
            _ => vec![]
        }
    }
}
