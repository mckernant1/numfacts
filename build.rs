use clap::CommandFactory;
use clap_complete::Shell::{Bash, Fish, Zsh};
use clap_complete::generate_to;
use std::path::PathBuf;
use std::{env, fs};

include!("src/cli.rs");

fn main() {
    let mut command = Cli::command();
    println!("cargo:rerun-if-changed=src/cli.rs");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let completions_dir = out_dir.join("completions");
    fs::create_dir_all(&completions_dir).unwrap();

    for shell in [Bash, Zsh, Fish] {
        generate_to(shell, &mut command, "numfacts", &completions_dir).unwrap();
    }
}
