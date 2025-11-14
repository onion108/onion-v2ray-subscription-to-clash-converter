#[cfg(target_os != "windows")]
compile_error!(
    "Fuck off you stinky non-Windows user. Don't fucking touch my project on your stinky operating system."
);

use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),
    #[error(transparent)]
    IO(#[from] std::io::Error),

    #[error(transparent)]
    Base64Decode(#[from] base64::DecodeError),

    #[error(transparent)]
    ParseIntError(#[from] std::num::ParseIntError),

    #[error("Cannot find template variables: {0:?}")]
    TemplateVariableNotFound(Vec<String>),

    #[error("Failed to deserialize JSON: {0}")]
    JsonDeserializationError(#[from] serde_json::Error),

    #[error("Failed to serialize YAML: {0}")]
    YamlError(#[from] serde_yaml::Error),

    #[error("Invalid SS link")]
    InvalidSSLink,

    #[error("Fuck off non-utf8")]
    Utf8Error(#[from] std::string::FromUtf8Error),
}
