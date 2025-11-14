//! I hate writing this.
//! VMESS IS A FUCKING MESS

#[cfg(target_os != "windows")]
compile_error!(
    "Fuck off you stinky non-Windows user. Don't fucking touch my project on your stinky operating system."
);

use std::collections::HashMap;

use crate::{
    clash::{
        ClashProxyConfigType, ClashProxyConfigVmessNetwork,
        ClashProxyConfigVmessNetworkWebSocketOptions,
    },
    util::deserialize_number_from_string,
};
use base64::{
    Engine,
    prelude::{BASE64_STANDARD, BASE64_STANDARD_NO_PAD},
};
use serde::Deserialize;

use crate::{clash::ClashProxyConfig, error::Error};

#[derive(Debug, Clone, Deserialize)]
#[allow(unused)]
struct VmessLinkContent {
    /// The alter ID.
    #[serde(deserialize_with = "deserialize_number_from_string")]
    aid: i32,

    /// Address.
    add: String,
    #[serde(deserialize_with = "deserialize_number_from_string")]
    port: u16,
    #[serde(flatten)]
    net: VmessNetType,

    /// The UUID thingy, y'know.
    id: String,

    // I don't know how this work. It's always "none" in my case.
    r#type: String,

    cipher: Option<String>,

    /// The name.
    ps: String,

    udp: Option<bool>,

    verify_cert: Option<bool>,

    #[serde(rename = "skip-cert-verify")]
    skip_cert_verify: Option<bool>,

    #[serde(flatten)]
    tls: VmessTlsType,
}

fn vmess_net_type_default_value() -> String {
    "/".into()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "net", rename_all = "lowercase")]
enum VmessNetType {
    Tcp,
    Ws {
        host: String,
        #[serde(default = "vmess_net_type_default_value")]
        path: String,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "tls", rename_all = "lowercase")]
enum VmessTlsType {
    Tls,
    #[allow(unused)]
    #[serde(untagged)]
    None(serde_json::Value),
}

pub fn generate_config(url_content: &str) -> Result<ClashProxyConfig, Error> {
    let text = String::from_utf8(
        BASE64_STANDARD
            .decode(url_content)
            .or_else(|_| BASE64_STANDARD_NO_PAD.decode(url_content))?,
    )?;
    let config: VmessLinkContent = serde_json::from_str(&text)?;
    Ok(ClashProxyConfig {
        name: config.ps,
        server: config.add,
        port: config.port,
        config_type: ClashProxyConfigType::Vmess {
            uuid: config.id,
            alter_id: config.aid,
            cipher: config.cipher.unwrap_or("auto".into()),
            servername: if let VmessNetType::Ws { host, .. } = &config.net {
                Some(host.clone())
            } else {
                None
            },
            network: match config.net {
                VmessNetType::Tcp => None,
                VmessNetType::Ws { host, path } => Some(ClashProxyConfigVmessNetwork::Ws {
                    ws_opts: ClashProxyConfigVmessNetworkWebSocketOptions {
                        headers: HashMap::from([("Host".to_string(), host)]),
                        path,
                    },
                }),
            },
            udp: config.udp,
            tls: match config.tls {
                VmessTlsType::Tls => Some(true),
                VmessTlsType::None(_) => None,
            },
            skip_cert_verify: config.skip_cert_verify,
        },
    })
}
