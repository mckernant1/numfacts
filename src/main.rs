

use clap::Parser;
use color_eyre::eyre::Result;



#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Input number
    num: u128
}

fn main() -> Result<()> {
    color_eyre::install()?;
    println!("Hello, world!");
    Cli::parse();
    Ok(())
}
