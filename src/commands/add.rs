use crate::app::Handler;
use crate::context::AppContext;
use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct AddArgs {
    path: Option<PathBuf>,
}

impl Handler for AddArgs {
    fn run(self, _context: &AppContext) -> anyhow::Result<()> {
        if let Some(path) = self.path {
            println!("add path: {}", path.display());
        } else {
            println!("add: no path provided");
        }
        Ok(())
    }
}
