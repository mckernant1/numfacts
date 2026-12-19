use crate::facts::RarityPoints;
use crate::facts::meme_numbers::MemeNumbers as M;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum MemeNumbers {
    MeaningOfLife,
    SexNumber,
    SixSeven,
    HellNumber,
    Jackpot,
    ExactMeaningOfLife,
    ExactSexNumber,
    ExactSixSeven,
    ExactHellNumber,
    ExactJackpot,
}

impl RarityPoints for MemeNumbers {
    fn category_name(&self) -> &'static str {
        "Memes"
    }

    fn rarity_points(&self) -> u32 {
        match self {
            M::MeaningOfLife => 42,
            M::SexNumber => 69,
            M::SixSeven => 67,
            M::ExactMeaningOfLife => 420,
            M::ExactSexNumber => 690,
            M::ExactSixSeven => 670,
            M::HellNumber => 50,
            M::Jackpot => 50,
            M::ExactHellNumber => 200,
            M::ExactJackpot => 200,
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
            M::HellNumber => "Contains 666!".to_string(),
            M::Jackpot => "Contains 777!".to_string(),
            M::ExactHellNumber => "Exactly 666!".to_string(),
            M::ExactJackpot => "Exactly 777!".to_string(),
        }
    }

    fn produce_rarities(num: u32) -> Vec<Self> {
        match num.to_string().as_str() {
            "42" => vec![M::ExactMeaningOfLife],
            "69" => vec![M::ExactSexNumber],
            "67" => vec![M::ExactSixSeven],
            "666" => vec![M::ExactHellNumber],
            "777" => vec![M::ExactJackpot],
            s if s.contains("42") => vec![M::MeaningOfLife],
            s if s.contains("69") => vec![M::SexNumber],
            s if s.contains("67") => vec![M::SixSeven],
            s if s.contains("777") => vec![M::Jackpot],
            s if s.contains("666") => vec![M::HellNumber],
            _ => vec![],
        }
    }
}
