use crate::{AppConfig, LtorError, LtorResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicySource {
    BuiltInDefault,
    FilePath(String),
    InlineJson,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyDocument {
    pub source: PolicySource,
    pub config: AppConfig,
}

impl PolicyDocument {
    pub fn from_default_policy() -> LtorResult<Self> {
        let document = Self {
            source: PolicySource::BuiltInDefault,
            config: AppConfig::privacy_defaults(),
        };

        document.validate()?;
        Ok(document)
    }

    pub fn from_config(source: PolicySource, config: AppConfig) -> LtorResult<Self> {
        let document = Self { source, config };
        document.validate()?;
        Ok(document)
    }

    pub fn validate(&self) -> LtorResult<()> {
        self.config.validate_privacy_baseline()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyLoadRequest {
    pub path: String,
}

impl PolicyLoadRequest {
    pub fn new(path: impl Into<String>) -> Self {
        Self { path: path.into() }
    }
}

pub fn load_default_policy() -> LtorResult<PolicyDocument> {
    PolicyDocument::from_default_policy()
}

pub fn load_policy_from_path_placeholder(
    request: &PolicyLoadRequest,
) -> LtorResult<PolicyDocument> {
    if request.path.trim().is_empty() {
        return Err(LtorError::Config(
            "policy path must not be empty".to_string(),
        ));
    }

    // Placeholder: wire this to a real JSON parser once policy parsing is in scope.
    Err(LtorError::Unsupported(format!(
        "loading policy JSON from '{}' is not implemented yet",
        request.path
    )))
}
