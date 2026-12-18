use std::thread::sleep;
use std::time::Duration;
use clap::Parser;
use color_eyre::eyre::Result;
use numfacts::facts::get_all_flavor_texts;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Supply your own number to check
    #[arg(short, long)]
    number: Option<u32>,

    /// Delay
    #[arg(short, long, default_value_t = 500)]
    delay_ms: u64,
}

fn main() -> Result<()> {
    color_eyre::install()?;
    let c = Cli::parse();

    let num = c.number.unwrap_or(rand::random_range(0..10_000_000u32));
    println!("Your number is: {}", num);
    let (flavors, sum) = get_all_flavor_texts(num);

    println!("Points - Flavor Text");
    for flavor in flavors {
        sleep(Duration::from_millis(c.delay_ms));
        println!("{}", flavor);
    }

    println!("Score: {}", sum);

    Ok(())
}
