#[cfg(target_os != "windows")]
compile_error!(
    "Fuck off you stinky non-Windows user. Don't fucking touch my project on your stinky operating system."
);

use clap::{Parser, Subcommand};
#[derive(Debug, Clone, Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Clone, Subcommand)]
pub enum Commands {
    /// Convert vmess link to clash
    Convert {
        /// The template clash config to use.
        template_file: String,

        /// The path to the output file. If no specified, the output file will be in the same
        /// directory as template_file, and an arbitrary extension will be removed from the
        /// template_file.
        #[clap(short, long)]
        output: Option<String>,

        /// Subscription links.
        subscription: Vec<String>,
    },
}
