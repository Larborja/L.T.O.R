use std::fs;
use std::path::Path;

use crate::config::AppConfig;
use crate::policy_config::{
    default_policy_path, safe_path_label, PolicyConfigError, PolicyConfigLoader,
    PolicyOverridePlaceholder,
};
use crate::{LtorError, LtorResult};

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

pub fn load_default_policy() -> Result<PolicyDocument, PolicyConfigError> {
    load_policy_from_path(default_policy_path())
}

pub fn load_policy_from_path(path: impl AsRef<Path>) -> Result<PolicyDocument, PolicyConfigError> {
    let path = path.as_ref();
    if path.as_os_str().is_empty() {
        return Err(PolicyConfigError::EmptyPath);
    }

    let contents = fs::read_to_string(path)
        .map_err(|error| PolicyConfigError::read_path_failed(path, error.to_string()))?;

    let config = PolicyConfigLoader::parse_json(&contents)?;
    config.validate_privacy_baseline()?;

    let source = PolicySource::FilePath(safe_path_label(path));
    PolicyDocument::from_config(source, config.to_app_config())
        .map_err(PolicyConfigError::from_policy_validation)
}

impl PolicyConfigLoader {
    pub fn load_from_path(path: impl AsRef<Path>) -> Result<PolicyDocument, PolicyConfigError> {
        load_policy_from_path(path)
    }

    pub fn load_default() -> Result<PolicyDocument, PolicyConfigError> {
        load_default_policy()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::DEFAULT_SECURITY_LEVEL;

    #[test]
    fn default_policy_loads_successfully() {
        let document = load_default_policy().expect("default policy should load");

        assert!(matches!(
            document.source,
            PolicySource::FilePath(ref label) if label == "default-policy.json"
        ));
        assert!(document.config.tor_required);
        assert_eq!(document.config.security_level, DEFAULT_SECURITY_LEVEL);
    }
}
