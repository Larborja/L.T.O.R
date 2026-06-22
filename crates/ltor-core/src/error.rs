use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LtorError {
    Config(String),
    Policy(String),
    Tor(String),
    Session(String),
    Unsupported(String),
}

impl Display for LtorError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Config(message) => write!(formatter, "configuration error: {message}"),
            Self::Policy(message) => write!(formatter, "policy error: {message}"),
            Self::Tor(message) => write!(formatter, "tor error: {message}"),
            Self::Session(message) => write!(formatter, "session error: {message}"),
            Self::Unsupported(message) => write!(formatter, "unsupported feature: {message}"),
        }
    }
}

impl std::error::Error for LtorError {}

pub type LtorResult<T> = Result<T, LtorError>;
