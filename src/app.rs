use crate::cli::Cli;
use crate::context::AppContext;
use clap::Parser;
use std::ffi::OsString;

pub fn run<I, T>(args: I) -> anyhow::Result<()>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cli = Cli::parse_from(args);
    let context = AppContext::new(cli.global)?;
    cli.command.run(&context)
}

pub trait Handler {
    fn run(self, context: &AppContext) -> anyhow::Result<()>;
}
