#[cfg(target_os != "windows")]
compile_error!(
    "Fuck off you stinky non-Windows user. Don't fucking touch my project on your stinky operating system."
);

pub mod app;
pub mod argparse;
pub mod clash;
pub mod config_generators;
pub mod error;
pub mod template;
pub mod util;
