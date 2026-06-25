use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TorError {
    MissingBinaryPath,
    InvalidSocksProxy(String),
    StartNotImplemented(String),
}

impl Display for TorError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingBinaryPath => write!(
                formatter,
                "app-managed Tor requires a tor binary path before startup can be attempted"
            ),
            Self::InvalidSocksProxy(message) => write!(formatter, "invalid SOCKS proxy: {message}"),
            Self::StartNotImplemented(message) => {
                write!(formatter, "Tor startup is not implemented: {message}")
            }
        }
    }
}

impl std::error::Error for TorError {}

pub type TorResult<T> = Result<T, TorError>;
