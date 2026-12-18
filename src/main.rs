use std::collections::HashSet;
use clap::Parser;
use color_eyre::eyre::Result;
use numfacts::facts::{NumberFact, RarityPoints};
use numfacts::get_table;
use owo_colors::OwoColorize;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Supply your own number to check
    #[arg(short, long)]
    number: Option<u32>,

    /// Delay
    #[arg(short, long, default_value_t = 500)]
    delay_ms: u64,

    /// Category's to include. Defaults to all categories
    #[arg(short, long)]
    category: Vec<String>,
}

fn main() -> Result<()> {
    color_eyre::install()?;
    let cli = Cli::parse();

    let num = cli.number.unwrap_or(rand::random_range(0..10_000_000u32));
    let facts = NumberFact::produce_rarities(num);

    let categories_to_apply = if cli.category.is_empty() {
        facts
            .iter()
            .map(|it| it.category_name().to_lowercase())
            .collect::<HashSet<String>>()
    } else {
        HashSet::from_iter(cli.category)
    };

    let facts: Vec<NumberFact> = facts
        .into_iter()
        .filter(|it| categories_to_apply.contains(&it.category_name().to_lowercase()))
        .collect();

    let total_points: u32 = facts.iter().map(|f| f.rarity_points()).sum();
    let table = get_table(num, facts);

    println!(
        "🎲 {}  {}",
        format!("Number: {num}").bright_green().bold(),
        format!("(Total Score: {total_points} pts)")
            .bright_yellow()
            .bold()
    );
    println!("{table}\n");

    Ok(())
}
