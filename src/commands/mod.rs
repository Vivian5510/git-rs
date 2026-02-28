mod add;
mod init;

use crate::app::Handler;
use crate::context::AppContext;
use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum Command {
    Init(init::InitArgs),
    Add(add::AddArgs),
}

impl Handler for Command {
    fn run(self, ctx: &AppContext) -> anyhow::Result<()> {
        match self {
            Command::Init(args) => args.run(ctx),
            Command::Add(args) => args.run(ctx),
        }
    }
}
