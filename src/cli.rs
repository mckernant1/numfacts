use clap::{Parser, ValueEnum};
use strum::IntoStaticStr;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Supply your own number to check
    #[arg(short, long)]
    pub number: Option<u32>,

    /// Category's to include. Defaults to all categories
    #[arg(short, long)]
    pub category: Vec<Category>,

    /// The maximum value for the number generated
    #[arg(short, long, default_value_t = 10_000_000u32)]
    pub max: u32,
}

#[derive(ValueEnum, Clone, Debug, PartialEq, IntoStaticStr)]
pub enum Category {
    Math,
    Poker,
    Memes,
    Strings,
    Chemistry,
}
