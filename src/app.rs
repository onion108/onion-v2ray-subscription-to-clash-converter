#[cfg(target_os != "windows")]
compile_error!(
    "Fuck off you stinky non-Windows user. Don't fucking touch my project on your stinky operating system."
);

use std::{
    collections::HashMap,
    fs::OpenOptions,
    io::{Read, Write},
    path::{Path, PathBuf},
};

use base64::{Engine, prelude::BASE64_STANDARD};
use log::{info, warn};
use reqwest::blocking::Response;

use crate::{
    argparse::Cli,
    config_generators::{ss, vmess},
    error::Error,
    template::template_instantiate,
};

fn generate_inst_name<P: AsRef<Path>>(template_name: P) -> PathBuf {
    let mut p = PathBuf::from(template_name.as_ref());
    if let Some(_) = p.extension() {
        p.set_extension("");
    } else {
        p.add_extension("yaml");
    }
    p
}

pub fn run(cli: Cli) -> Result<(), Error> {
    match cli.command {
        crate::argparse::Commands::Convert {
            template_file,
            subscription,
            output,
        } => {
            let all_configs = subscription
                .iter()
                .map(|sub| {
                    info!("Processing subscription: {sub}");
                    let content = reqwest::blocking::get(sub)
                        .and_then(Response::text)
                        .map_err(Error::from)
                        .and_then(|x| Ok(BASE64_STANDARD.decode(x)?))
                        .and_then(|x| Ok(String::from_utf8(x)?));
                    let Ok(content) = content else {
                        warn!(
                            "Failed to obtain content, skipping: {}",
                            content.unwrap_err()
                        );
                        return None;
                    };
                    Some(
                        content
                            .lines()
                            .map(|x| x.split_once("://"))
                            .filter_map(std::convert::identity)
                            .map(|(scheme, content)| match scheme {
                                "ss" => ss::generate_config(content)
                                    .map_err(|e| {
                                        warn!("Failed to generate ss:// config: {e}");
                                        e
                                    })
                                    .ok(),
                                "vmess" => vmess::generate_config(content)
                                    .map_err(|e| {
                                        warn!("Failed to generate vmess:// config: {e}");
                                        e
                                    })
                                    .ok(),
                                _ => {
                                    warn!("Unsupported scheme ignored: {scheme}");
                                    None
                                }
                            })
                            .filter_map(std::convert::identity)
                            .collect::<Vec<_>>(),
                    )
                })
                .filter_map(std::convert::identity)
                .collect::<Vec<_>>()
                .concat();

            let mut template = String::new();
            {
                let mut template_file = OpenOptions::new().read(true).open(&template_file)?;
                template_file.read_to_string(&mut template)?;
            }

            let mut keys = HashMap::new();
            keys.insert(
                "proxy_configs".to_string(),
                serde_yaml::to_string(&all_configs)?,
            );
            keys.insert(
                "proxy_names".to_string(),
                serde_yaml::to_string(&all_configs.iter().map(|x| &x.name).collect::<Vec<_>>())?,
            );

            let output_path = output
                .map(PathBuf::from)
                .unwrap_or_else(|| generate_inst_name(&template_file));
            {
                info!(
                    "Writing config to {:?} with template from {}...",
                    output_path, template_file
                );
                let mut output_file = OpenOptions::new()
                    .write(true)
                    .create(true)
                    .open(output_path)?;
                output_file.write_all(template_instantiate(&template, keys)?.as_bytes())?;
            }
        }
    }
    Ok(())
}
