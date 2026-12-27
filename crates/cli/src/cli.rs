use clap::Parser;

use crate::command::Command;

#[derive(Debug, Parser)]
#[command(
    name = "bnk",
    version,
    about = "Manage Cargo crate versions and releases"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
    #[arg(long, global = true)]
    pub dry_run: bool,
}
