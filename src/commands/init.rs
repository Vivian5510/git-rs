use crate::app::Handler;
use crate::context::AppContext;
use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct InitArgs {
    path: Option<PathBuf>,
}

impl Handler for InitArgs {
    fn run(self, _context: &AppContext) -> anyhow::Result<()> {
        let target = self.path.unwrap_or(std::env::current_dir()?);
        println!("init target: {}", target.display());
        Ok(())
    }
}
