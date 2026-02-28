use crate::commands::Command;
use clap::{Args, Parser};

#[derive(Debug, Parser)]
#[command(
    name = "git-rs",
    version,
    about = "a lightweight rusty Git implementation",
    long_about = None,
)]
pub struct Cli {
    #[command(flatten)]
    pub global: GlobalArgs,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Args, Default)]
pub struct GlobalArgs {}
