use clap::Subcommand;

use crate::bump_level::BumpLevel;

#[derive(Debug, Subcommand)]
pub enum Command {
    Bump {
        #[arg(value_enum, required_unless_present = "version")]
        level: Option<BumpLevel>,
        #[arg(long, conflicts_with = "level")]
        version: Option<String>,
    },
    Publish,
    Release {
        #[arg(value_enum, required_unless_present = "version")]
        level: Option<BumpLevel>,
        #[arg(long, conflicts_with = "level")]
        version: Option<String>,
    },
}
