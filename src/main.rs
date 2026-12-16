use clap::Parser;
use color_eyre::eyre::Result;
use numfacts::facts::get_all_flavor_texts;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Input number
    num: u32,
}

fn main() -> Result<()> {
    color_eyre::install()?;
    println!("Hello, world!");
    let c = Cli::parse();
    let (flavors, sum) = get_all_flavor_texts(c.num);
    println!("Sum: {sum}");
    println!("{:#?}", flavors);
    Ok(())
}
