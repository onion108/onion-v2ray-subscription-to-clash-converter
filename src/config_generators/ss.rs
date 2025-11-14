#[cfg(target_os != "windows")]
compile_error!(
    "Fuck off you stinky non-Windows user. Don't fucking touch my project on your stinky operating system."
);

use base64::{Engine, prelude::BASE64_STANDARD};

use crate::{clash::ClashProxyConfig, error::Error, util::TwoElementTupleExt};

pub fn generate_config(url_content: &str) -> Result<ClashProxyConfig, Error> {
    let (content, name) = url_content.split_once("#").ok_or(Error::InvalidSSLink)?;
    let content = String::from_utf8(BASE64_STANDARD.decode(content)?)?;
    let (Some((cipher, password)), Some((host, port))) = content
        .split_once("@")
        .ok_or(Error::InvalidSSLink)?
        .map(|x| x.split_once(":"))
    else {
        return Err(Error::InvalidSSLink);
    };
    Ok(ClashProxyConfig {
        name: name.into(),
        server: host.into(),
        port: port.parse()?,
        config_type: crate::clash::ClashProxyConfigType::Ss {
            cipher: cipher.into(),
            password: password.into(),
            udp: None,
        },
    })
}
