use clap::Parser;
use color_eyre::eyre::Result;
use indicatif::{ProgressBar, ProgressStyle};
use numfacts::facts::{NumberFact, RarityPoints};
use numfacts::get_table;
use owo_colors::OwoColorize;
use std::collections::HashSet;
use std::thread;
use std::time::Duration;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Supply your own number to check
    #[arg(short, long)]
    number: Option<u32>,

    /// Category's to include. Defaults to all categories
    #[arg(short, long)]
    category: Vec<String>,

    /// The maximum value for the number generated
    #[arg(short, long, default_value_t = 10_000_000u32)]
    max: u32,
}

fn main() -> Result<()> {
    color_eyre::install()?;
    let cli = Cli::parse();

    let num = cli.number.unwrap_or(rand::random_range(0..=cli.max));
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

    if cli.number.is_none() {
        roll_number_header(num, total_points);
    } else {
        println!(
            "🎲{} {}",
            format!("Number: {num}").bright_green().bold(),
            format!("(Total Score: {total_points} pts)")
                .bright_yellow()
                .bold()
        )
    }
    println!("{table}\n");

    Ok(())
}

fn roll_number_header(num: u32, total_points: u32) {
    let digits: Vec<char> = num.to_string().chars().collect();
    let total_steps = (digits.len() * 4 + 8) as u64;

    let pb = ProgressBar::new(total_steps);
    pb.set_style(
        ProgressStyle::default_spinner()
            .tick_chars("🎰🎯✨🎲")
            .template("{spinner} {msg}")
            .unwrap(),
    );

    for step in 0..total_steps {
        let display: String = digits
            .iter()
            .enumerate()
            .map(|(i, &real_char)| {
                let lock_step = ((i + 1) * 4) as u64;
                if step >= lock_step {
                    real_char.bright_green().bold().to_string()
                } else {
                    let fake = ((step as usize * 7 + i * 3) % 10).to_string();
                    fake.bright_black().to_string()
                }
            })
            .collect();

        pb.set_message(format!("Rolling: {display}"));
        pb.inc(1);
        thread::sleep(Duration::from_millis(45));
    }

    pb.finish_with_message(format!(
        "{} {}",
        format!("Number: {num}").bright_green().bold(),
        format!("(Total Score: {total_points} pts)")
            .bright_yellow()
            .bold()
    ));
}
