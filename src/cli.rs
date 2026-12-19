use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Supply your own number to check
    #[arg(short, long)]
    pub(crate) number: Option<u32>,

    /// Category's to include. Defaults to all categories
    #[arg(short, long)]
    pub(crate) category: Vec<String>,

    /// The maximum value for the number generated
    #[arg(short, long, default_value_t = 10_000_000u32)]
    pub(crate) max: u32,
}
