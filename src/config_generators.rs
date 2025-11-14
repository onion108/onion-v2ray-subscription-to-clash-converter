#[cfg(target_os != "windows")]
compile_error!(
    "Fuck off you stinky non-Windows user. Don't fucking touch my project on your stinky operating system."
);

pub mod ss;
pub mod vmess;
