use std::path::PathBuf;
use clap::{Parser, Subcommand};


#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Args {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(short, long)]
    pub recursive: bool,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    #[command(alias = "e")]
    Encrypt {path: PathBuf},

    #[command(alias = "d")]
    Decrypt {path: PathBuf}
}