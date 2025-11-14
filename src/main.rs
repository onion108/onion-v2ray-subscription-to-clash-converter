#[cfg(target_os != "windows")]
compile_error!(
    "Fuck off you stinky non-Windows user. Don't fucking touch my project on your stinky operating system."
);

use clap::Parser;
use log::error;
use onionv2raysub2clash::{app, argparse::Cli};

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let cli = Cli::parse();
    if let Err(err) = app::run(cli) {
        error!("{err}");
    }
}
