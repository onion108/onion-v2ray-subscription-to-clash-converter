#[cfg(target_os != "windows")]
compile_error!(
    "Fuck off you stinky non-Windows user. Don't fucking touch my project on your stinky operating system."
);

use std::collections::HashMap;

use serde::Serialize;
use serde_with::skip_serializing_none;

#[skip_serializing_none]
#[derive(Serialize, Clone, Debug)]
pub struct ClashProxyConfig {
    #[serde(flatten)]
    pub config_type: ClashProxyConfigType,
    pub name: String,
    pub server: String,
    pub port: u16,
}

#[skip_serializing_none]
#[derive(Serialize, Clone, Debug)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ClashProxyConfigType {
    #[serde(rename_all = "camelCase")]
    Vmess {
        uuid: String,
        alter_id: i32,
        cipher: String,

        servername: Option<String>,
        #[serde(flatten)]
        network: Option<ClashProxyConfigVmessNetwork>,
        udp: Option<bool>,
        tls: Option<bool>,
        #[serde(rename = "skip-cert-verify")]
        skip_cert_verify: Option<bool>,
    },

    Ss {
        cipher: String,
        password: String,
        udp: Option<bool>,
    },
}

#[skip_serializing_none]
#[derive(Serialize, Clone, Debug)]
#[serde(tag = "network", rename_all = "lowercase")]
pub enum ClashProxyConfigVmessNetwork {
    #[serde(rename_all = "kebab-case")]
    Ws {
        ws_opts: ClashProxyConfigVmessNetworkWebSocketOptions,
    },
}

#[skip_serializing_none]
#[derive(Serialize, Clone, Debug)]
pub struct ClashProxyConfigVmessNetworkWebSocketOptions {
    pub path: String,
    pub headers: HashMap<String, String>,
}

#[allow(unused)]
mod test {
    use super::*;
    #[test]
    fn test() {
        let conf = vec![
            ClashProxyConfig {
                config_type: ClashProxyConfigType::Vmess {
                    uuid: "sjdl;akjs;ldkj".into(),
                    cipher: "auto".into(),
                    network: Some(ClashProxyConfigVmessNetwork::Ws {
                        ws_opts: ClashProxyConfigVmessNetworkWebSocketOptions {
                            path: "/lakjdlsjk".into(),
                            headers: HashMap::new(),
                        },
                    }),
                    udp: Some(true),
                    tls: Some(true),
                    alter_id: 42,
                    servername: Some("blah".into()),
                    skip_cert_verify: Some(true),
                },
                name: "random".into(),
                port: 1145,
                server: "random".into(),
            },
            ClashProxyConfig {
                config_type: ClashProxyConfigType::Ss {
                    password: "kdjhalkfjdsjk".into(),
                    udp: None,
                    cipher: "aes-256-gcm".into(),
                },
                name: "random".into(),
                port: 6099,
                server: "random".into(),
            },
        ];
        assert_eq!(
            r#"- type: vmess
  uuid: sjdl;akjs;ldkj
  alterId: 42
  cipher: auto
  servername: blah
  network: ws
  ws-opts:
    path: /lakjdlsjk
    headers: {}
  udp: true
  tls: true
  skip-cert-verify: true
  name: random
  server: random
  port: 1145
- type: ss
  cipher: aes-256-gcm
  password: kdjhalkfjdsjk
  name: random
  server: random
  port: 6099
"#,
            serde_yaml::to_string(&conf).unwrap()
        );
        let conf = vec![
            ClashProxyConfig {
                config_type: ClashProxyConfigType::Vmess {
                    uuid: "sjdl;akjs;ldkj".into(),
                    cipher: "auto".into(),
                    network: None,
                    udp: None,
                    tls: None,
                    alter_id: 42,
                    servername: Some("blah".into()),
                    skip_cert_verify: Some(true),
                },
                name: "random".into(),
                port: 1145,
                server: "random".into(),
            },
            ClashProxyConfig {
                config_type: ClashProxyConfigType::Ss {
                    password: "kdjhalkfjdsjk".into(),
                    udp: None,
                    cipher: "aes-256-gcm".into(),
                },
                name: "random".into(),
                port: 6099,
                server: "random".into(),
            },
        ];
        assert_eq!(
            r#"- type: vmess
  uuid: sjdl;akjs;ldkj
  alterId: 42
  cipher: auto
  servername: blah
  skip-cert-verify: true
  name: random
  server: random
  port: 1145
- type: ss
  cipher: aes-256-gcm
  password: kdjhalkfjdsjk
  name: random
  server: random
  port: 6099
"#,
            serde_yaml::to_string(&conf).unwrap()
        );
    }
}
