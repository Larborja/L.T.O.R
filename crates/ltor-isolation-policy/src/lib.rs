use std::fmt::{Display, Formatter};

use ltor_core::{
    AppConfig, DEFAULT_CROSS_SITE_COOKIES_ALLOWED, DEFAULT_FIRST_PARTY_ISOLATION_ENABLED,
    DEFAULT_ISOLATION_LEVEL, DEFAULT_NEW_IDENTITY_CLEARS_SITE_CONTEXTS,
    DEFAULT_SITE_ISOLATION_ENABLED, DEFAULT_SITE_PERMISSIONS_PERSIST,
    DEFAULT_STORAGE_PARTITIONS_PERSIST, DEFAULT_THIRD_PARTY_STORAGE_POLICY,
    DEFAULT_TOR_CIRCUIT_ISOLATION_ENABLED,
};

/// How aggressively L.T.O.R separates site storage, identity, and network context.
///
/// Higher levels are stricter. Policy code verifies that Strict and Maximum never
/// relax isolation below Standard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IsolationLevel {
    Standard,
    Strict,
    Maximum,
}

impl IsolationLevel {
    pub fn parse(value: &str) -> Result<Self, IsolationPolicyError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "standard" => Ok(Self::Standard),
            "strict" => Ok(Self::Strict),
            "maximum" => Ok(Self::Maximum),
            other => Err(IsolationPolicyError::InvalidIsolationLevel {
                value: other.to_string(),
            }),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Strict => "strict",
            Self::Maximum => "maximum",
        }
    }
}

/// Where an isolation decision applies in the browser model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum IsolationScope {
    FirstPartySite,
    ThirdPartyStorage,
    PerSiteCookieJar,
    PerSiteLocalStorage,
    PerSiteIndexedDb,
    PerSiteCache,
    PerSitePermissions,
    PerTabTemporaryIdentity,
    SessionOnly,
    NewIdentityReset,
    CrossSiteTrackingPrevention,
    TorCircuitIsolation,
}

impl IsolationScope {
    pub fn all() -> &'static [Self] {
        &[
            Self::FirstPartySite,
            Self::ThirdPartyStorage,
            Self::PerSiteCookieJar,
            Self::PerSiteLocalStorage,
            Self::PerSiteIndexedDb,
            Self::PerSiteCache,
            Self::PerSitePermissions,
            Self::PerTabTemporaryIdentity,
            Self::SessionOnly,
            Self::NewIdentityReset,
            Self::CrossSiteTrackingPrevention,
            Self::TorCircuitIsolation,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::FirstPartySite => "first_party_site",
            Self::ThirdPartyStorage => "third_party_storage",
            Self::PerSiteCookieJar => "per_site_cookie_jar",
            Self::PerSiteLocalStorage => "per_site_local_storage",
            Self::PerSiteIndexedDb => "per_site_indexed_db",
            Self::PerSiteCache => "per_site_cache",
            Self::PerSitePermissions => "per_site_permissions",
            Self::PerTabTemporaryIdentity => "per_tab_temporary_identity",
            Self::SessionOnly => "session_only",
            Self::NewIdentityReset => "new_identity_reset",
            Self::CrossSiteTrackingPrevention => "cross_site_tracking_prevention",
            Self::TorCircuitIsolation => "tor_circuit_isolation",
        }
    }

    pub fn is_future_placeholder(self) -> bool {
        matches!(self, Self::TorCircuitIsolation)
    }
}

/// How third-party storage should be handled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ThirdPartyStoragePolicy {
    Block,
    Isolate,
    Allow,
}

impl ThirdPartyStoragePolicy {
    pub fn parse(value: &str) -> Result<Self, IsolationPolicyError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "block" => Ok(Self::Block),
            "isolate" => Ok(Self::Isolate),
            "allow" => Ok(Self::Allow),
            other => Err(IsolationPolicyError::InvalidThirdPartyStoragePolicy {
                value: other.to_string(),
            }),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Block => "block",
            Self::Isolate => "isolate",
            Self::Allow => "allow",
        }
    }
}

/// Whether a modeled isolation feature is represented in policy or still future work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsolationImplementationStatus {
    Modeled,
    Planned,
}

/// Placeholder site identity for session-only isolation modeling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteIdentity {
    pub site_key: String,
    pub origin: String,
    pub session_id: String,
    pub persistent: bool,
}

/// First-party browsing context derived from a placeholder URL model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstPartyContext {
    pub site_identity: SiteIdentity,
    pub isolation_level: IsolationLevel,
    pub first_party_isolation_enabled: bool,
    pub cross_site_tracking_prevention: bool,
}

/// Planned storage partition behavior for a single storage surface.
///
/// Lower values are stricter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PartitionPersistence {
    Blocked,
    PerSiteIsolated,
    SessionOnly,
    Persistent,
}

/// Storage partition policy for cookies, web storage, cache, and permissions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoragePartitionPolicy {
    pub scope: IsolationScope,
    pub persistence: PartitionPersistence,
    pub implementation_status: IsolationImplementationStatus,
    pub description: &'static str,
}

/// Network and session identity isolation policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkIsolationPolicy {
    pub cross_site_cookies_allowed: bool,
    pub tor_circuit_isolation_enabled: bool,
    pub tor_circuit_isolation_status: IsolationImplementationStatus,
    pub cross_site_tracking_prevention: bool,
    pub per_tab_temporary_identity: bool,
}

/// Planned isolation context wipe for the New Identity action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewIdentityIsolationPlan {
    pub clear_first_party_contexts: bool,
    pub clear_site_identities: bool,
    pub scopes_to_clear: Vec<IsolationScope>,
    pub reset_storage_partitions_placeholder: bool,
    pub reset_network_isolation_placeholder: bool,
    pub reset_tor_circuit_isolation_placeholder: bool,
    pub placeholder_only: bool,
}

/// CEF/Chromium integration surface for site isolation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsolationIntegrationSurface {
    StoragePartition,
    CookieJar,
    SiteInstance,
    PermissionStore,
    HttpCachePartition,
    NetworkContext,
    TorCircuitMapping,
}

impl IsolationIntegrationSurface {
    pub fn all() -> &'static [Self] {
        &[
            Self::StoragePartition,
            Self::CookieJar,
            Self::SiteInstance,
            Self::PermissionStore,
            Self::HttpCachePartition,
            Self::NetworkContext,
            Self::TorCircuitMapping,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::StoragePartition => "storage_partition",
            Self::CookieJar => "cookie_jar",
            Self::SiteInstance => "site_instance",
            Self::PermissionStore => "permission_store",
            Self::HttpCachePartition => "http_cache_partition",
            Self::NetworkContext => "network_context",
            Self::TorCircuitMapping => "tor_circuit_mapping",
        }
    }
}

/// Per-level isolation settings used by `isolation_for_level`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelIsolationSettings {
    pub level: IsolationLevel,
    pub first_party_isolation_enabled: bool,
    pub third_party_storage_policy: ThirdPartyStoragePolicy,
    pub cross_site_cookies_allowed: bool,
    pub site_permissions_persist: bool,
    pub storage_partitions_persist: bool,
    pub per_tab_temporary_identity: bool,
    pub cross_site_tracking_prevention: bool,
}

/// Policy model for site isolation and session identity separation.
///
/// This crate describes intended controls only. It does not partition CEF storage yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IsolationPolicy {
    pub enabled: bool,
    pub level: IsolationLevel,
    pub first_party_isolation_enabled: bool,
    pub third_party_storage_policy: ThirdPartyStoragePolicy,
    pub cross_site_cookies_allowed: bool,
    pub site_permissions_persist: bool,
    pub storage_partitions_persist: bool,
    pub tor_circuit_isolation_enabled: bool,
    pub new_identity_clears_site_contexts: bool,
    pub settings: LevelIsolationSettings,
}

impl IsolationPolicy {
    pub fn default_standard() -> Self {
        Self::for_level(IsolationLevel::Standard)
    }

    pub fn for_level(level: IsolationLevel) -> Self {
        let settings = isolation_for_level(level);

        Self {
            enabled: DEFAULT_SITE_ISOLATION_ENABLED,
            level,
            first_party_isolation_enabled: settings.first_party_isolation_enabled,
            third_party_storage_policy: settings.third_party_storage_policy,
            cross_site_cookies_allowed: settings.cross_site_cookies_allowed,
            site_permissions_persist: settings.site_permissions_persist,
            storage_partitions_persist: settings.storage_partitions_persist,
            tor_circuit_isolation_enabled: DEFAULT_TOR_CIRCUIT_ISOLATION_ENABLED,
            new_identity_clears_site_contexts: DEFAULT_NEW_IDENTITY_CLEARS_SITE_CONTEXTS,
            settings,
        }
    }

    pub fn from_app_config(config: &AppConfig) -> Result<Self, IsolationPolicyError> {
        let level = IsolationLevel::parse(&config.isolation_level)?;
        let mut policy = Self {
            enabled: config.site_isolation_enabled,
            level,
            first_party_isolation_enabled: config.first_party_isolation_enabled,
            third_party_storage_policy: ThirdPartyStoragePolicy::parse(
                &config.third_party_storage_policy,
            )?,
            cross_site_cookies_allowed: config.cross_site_cookies_allowed,
            site_permissions_persist: config.site_permissions_persist,
            storage_partitions_persist: config.storage_partitions_persist,
            tor_circuit_isolation_enabled: config.tor_circuit_isolation_enabled,
            new_identity_clears_site_contexts: config.new_identity_clears_site_contexts,
            settings: isolation_for_level(level),
        };

        policy.validate()?;
        Ok(policy)
    }

    pub fn context_for_url_placeholder(
        &self,
        url: &str,
        session_id: &str,
    ) -> Result<FirstPartyContext, IsolationPolicyError> {
        if !self.enabled {
            return Err(IsolationPolicyError::SiteIsolationDisabled);
        }

        let origin = extract_origin_placeholder(url)?;
        let site_key = extract_site_key_placeholder(url)?;

        Ok(FirstPartyContext {
            site_identity: SiteIdentity {
                site_key,
                origin,
                session_id: session_id.to_string(),
                persistent: self.storage_partitions_persist,
            },
            isolation_level: self.level,
            first_party_isolation_enabled: self.first_party_isolation_enabled,
            cross_site_tracking_prevention: self.settings.cross_site_tracking_prevention,
        })
    }

    pub fn planned_storage_partitions(&self) -> Vec<StoragePartitionPolicy> {
        let cookie_persistence =
            partition_persistence_for_scope(IsolationScope::PerSiteCookieJar, self);
        let local_storage_persistence =
            partition_persistence_for_scope(IsolationScope::PerSiteLocalStorage, self);
        let indexed_db_persistence =
            partition_persistence_for_scope(IsolationScope::PerSiteIndexedDb, self);
        let cache_persistence = partition_persistence_for_scope(IsolationScope::PerSiteCache, self);
        let permissions_persistence =
            partition_persistence_for_scope(IsolationScope::PerSitePermissions, self);

        vec![
            StoragePartitionPolicy {
                scope: IsolationScope::PerSiteCookieJar,
                persistence: cookie_persistence,
                implementation_status: IsolationImplementationStatus::Modeled,
                description: "Per-site cookie jar partitioned for the active session.",
            },
            StoragePartitionPolicy {
                scope: IsolationScope::PerSiteLocalStorage,
                persistence: local_storage_persistence,
                implementation_status: IsolationImplementationStatus::Modeled,
                description: "Per-site localStorage partition scoped to the active session.",
            },
            StoragePartitionPolicy {
                scope: IsolationScope::PerSiteIndexedDb,
                persistence: indexed_db_persistence,
                implementation_status: IsolationImplementationStatus::Modeled,
                description: "Per-site IndexedDB partition scoped to the active session.",
            },
            StoragePartitionPolicy {
                scope: IsolationScope::PerSiteCache,
                persistence: cache_persistence,
                implementation_status: IsolationImplementationStatus::Modeled,
                description: "Per-site HTTP cache partition scoped to the active session.",
            },
            StoragePartitionPolicy {
                scope: IsolationScope::PerSitePermissions,
                persistence: permissions_persistence,
                implementation_status: IsolationImplementationStatus::Modeled,
                description: "Per-site permissions reset with the active session.",
            },
            StoragePartitionPolicy {
                scope: IsolationScope::ThirdPartyStorage,
                persistence: third_party_partition_persistence(self.third_party_storage_policy),
                implementation_status: IsolationImplementationStatus::Modeled,
                description: "Third-party storage isolated or blocked according to policy level.",
            },
        ]
    }

    pub fn planned_network_isolation(&self) -> NetworkIsolationPolicy {
        NetworkIsolationPolicy {
            cross_site_cookies_allowed: self.cross_site_cookies_allowed,
            tor_circuit_isolation_enabled: self.tor_circuit_isolation_enabled,
            tor_circuit_isolation_status: IsolationImplementationStatus::Planned,
            cross_site_tracking_prevention: self.settings.cross_site_tracking_prevention,
            per_tab_temporary_identity: self.settings.per_tab_temporary_identity,
        }
    }

    pub fn surfaces_requiring_cef_integration(&self) -> Vec<IsolationIntegrationSurface> {
        IsolationIntegrationSurface::all().to_vec()
    }

    pub fn new_identity_reset_scopes(&self) -> Vec<IsolationScope> {
        if !self.new_identity_clears_site_contexts {
            return Vec::new();
        }

        vec![
            IsolationScope::FirstPartySite,
            IsolationScope::NewIdentityReset,
            IsolationScope::PerSiteCookieJar,
            IsolationScope::PerSiteLocalStorage,
            IsolationScope::PerSiteIndexedDb,
            IsolationScope::PerSiteCache,
            IsolationScope::PerSitePermissions,
            IsolationScope::PerTabTemporaryIdentity,
            IsolationScope::SessionOnly,
            IsolationScope::TorCircuitIsolation,
        ]
    }

    /// Planned site-context wipe for the New Identity action.
    pub fn plan_new_identity_context_wipe(
        &self,
    ) -> Result<NewIdentityIsolationPlan, IsolationPolicyError> {
        self.validate()?;

        Ok(NewIdentityIsolationPlan {
            clear_first_party_contexts: true,
            clear_site_identities: true,
            scopes_to_clear: self.new_identity_reset_scopes(),
            reset_storage_partitions_placeholder: true,
            reset_network_isolation_placeholder: true,
            reset_tor_circuit_isolation_placeholder: true,
            placeholder_only: true,
        })
    }

    pub fn validate(&self) -> Result<(), IsolationPolicyError> {
        if self.tor_circuit_isolation_enabled {
            return Err(IsolationPolicyError::TorCircuitIsolationDisabledByDefault);
        }

        if !self.enabled {
            return Ok(());
        }

        if !self.first_party_isolation_enabled {
            return Err(IsolationPolicyError::UniquelyIdentifyingConfiguration {
                reason: "first-party isolation must stay enabled in the default cohort policy",
            });
        }

        if self.cross_site_cookies_allowed {
            return Err(IsolationPolicyError::CrossSiteCookiesDisabledByDefault);
        }

        if self.site_permissions_persist || self.storage_partitions_persist {
            return Err(IsolationPolicyError::PersistentSiteIdentityDisabledByDefault);
        }

        if self.third_party_storage_policy == ThirdPartyStoragePolicy::Allow {
            return Err(IsolationPolicyError::UniquelyIdentifyingConfiguration {
                reason: "allowing third-party storage weakens the common cohort isolation baseline",
            });
        }

        if !self.new_identity_clears_site_contexts {
            return Err(IsolationPolicyError::NewIdentityMustClearSiteContexts);
        }

        validate_level_monotonicity()?;
        Ok(())
    }

    /// Site isolation reduces cross-site tracking but does not guarantee anonymity.
    pub fn privacy_claim_disclaimer(&self) -> &'static str {
        "Site isolation reduces cross-site tracking and session linkage but does not guarantee anonymity against all adversaries."
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        true
    }
}

impl Default for IsolationPolicy {
    fn default() -> Self {
        Self::default_standard()
    }
}

pub fn isolation_for_level(level: IsolationLevel) -> LevelIsolationSettings {
    match level {
        IsolationLevel::Standard => LevelIsolationSettings {
            level,
            first_party_isolation_enabled: true,
            third_party_storage_policy: ThirdPartyStoragePolicy::Isolate,
            cross_site_cookies_allowed: false,
            site_permissions_persist: false,
            storage_partitions_persist: false,
            per_tab_temporary_identity: false,
            cross_site_tracking_prevention: true,
        },
        IsolationLevel::Strict => LevelIsolationSettings {
            level,
            first_party_isolation_enabled: true,
            third_party_storage_policy: ThirdPartyStoragePolicy::Block,
            cross_site_cookies_allowed: false,
            site_permissions_persist: false,
            storage_partitions_persist: false,
            per_tab_temporary_identity: true,
            cross_site_tracking_prevention: true,
        },
        IsolationLevel::Maximum => LevelIsolationSettings {
            level,
            first_party_isolation_enabled: true,
            third_party_storage_policy: ThirdPartyStoragePolicy::Block,
            cross_site_cookies_allowed: false,
            site_permissions_persist: false,
            storage_partitions_persist: false,
            per_tab_temporary_identity: true,
            cross_site_tracking_prevention: true,
        },
    }
}

fn partition_persistence_for_scope(
    scope: IsolationScope,
    policy: &IsolationPolicy,
) -> PartitionPersistence {
    if policy.storage_partitions_persist {
        return PartitionPersistence::Persistent;
    }

    if policy.site_permissions_persist && scope == IsolationScope::PerSitePermissions {
        return PartitionPersistence::Persistent;
    }

    match scope {
        IsolationScope::PerSiteCookieJar
        | IsolationScope::PerSiteLocalStorage
        | IsolationScope::PerSiteIndexedDb
        | IsolationScope::PerSitePermissions => {
            if policy.level >= IsolationLevel::Strict {
                PartitionPersistence::PerSiteIsolated
            } else {
                PartitionPersistence::SessionOnly
            }
        }
        IsolationScope::PerSiteCache => {
            if policy.level >= IsolationLevel::Maximum {
                PartitionPersistence::Blocked
            } else if policy.level >= IsolationLevel::Strict {
                PartitionPersistence::PerSiteIsolated
            } else {
                PartitionPersistence::SessionOnly
            }
        }
        _ => PartitionPersistence::SessionOnly,
    }
}

fn third_party_partition_persistence(policy: ThirdPartyStoragePolicy) -> PartitionPersistence {
    match policy {
        ThirdPartyStoragePolicy::Block => PartitionPersistence::Blocked,
        ThirdPartyStoragePolicy::Isolate => PartitionPersistence::PerSiteIsolated,
        ThirdPartyStoragePolicy::Allow => PartitionPersistence::Persistent,
    }
}

fn validate_level_monotonicity() -> Result<(), IsolationPolicyError> {
    let standard = isolation_for_level(IsolationLevel::Standard);
    let strict = isolation_for_level(IsolationLevel::Strict);
    let maximum = isolation_for_level(IsolationLevel::Maximum);

    if strict.third_party_storage_policy > standard.third_party_storage_policy {
        return Err(IsolationPolicyError::LevelOrderingViolation {
            scope: IsolationScope::ThirdPartyStorage,
            stricter_level: "strict",
        });
    }

    if maximum.third_party_storage_policy > strict.third_party_storage_policy {
        return Err(IsolationPolicyError::LevelOrderingViolation {
            scope: IsolationScope::ThirdPartyStorage,
            stricter_level: "maximum",
        });
    }

    if !strict.per_tab_temporary_identity {
        return Err(IsolationPolicyError::LevelOrderingViolation {
            scope: IsolationScope::PerTabTemporaryIdentity,
            stricter_level: "strict",
        });
    }

    if !maximum.per_tab_temporary_identity {
        return Err(IsolationPolicyError::LevelOrderingViolation {
            scope: IsolationScope::PerTabTemporaryIdentity,
            stricter_level: "maximum",
        });
    }

    let strict_policy = IsolationPolicy::for_level(IsolationLevel::Strict);
    let maximum_policy = IsolationPolicy::for_level(IsolationLevel::Maximum);
    let strict_cache = strict_policy
        .planned_storage_partitions()
        .iter()
        .find(|partition| partition.scope == IsolationScope::PerSiteCache)
        .expect("cache partition should exist")
        .persistence;
    let maximum_cache = maximum_policy
        .planned_storage_partitions()
        .iter()
        .find(|partition| partition.scope == IsolationScope::PerSiteCache)
        .expect("cache partition should exist")
        .persistence;

    if maximum_cache > strict_cache {
        return Err(IsolationPolicyError::LevelOrderingViolation {
            scope: IsolationScope::PerSiteCache,
            stricter_level: "maximum",
        });
    }

    Ok(())
}

fn extract_origin_placeholder(url: &str) -> Result<String, IsolationPolicyError> {
    let without_fragment = url.split('#').next().unwrap_or(url);
    let scheme_split: Vec<&str> = without_fragment.split("://").collect();
    if scheme_split.len() != 2 {
        return Err(IsolationPolicyError::InvalidUrlPlaceholder {
            url: url.to_string(),
        });
    }

    let remainder = scheme_split[1];
    let host = remainder
        .split(&['/', '?', '#'][..])
        .next()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| IsolationPolicyError::InvalidUrlPlaceholder {
            url: url.to_string(),
        })?;

    Ok(format!("{}://{}", scheme_split[0], host))
}

fn extract_site_key_placeholder(url: &str) -> Result<String, IsolationPolicyError> {
    let origin = extract_origin_placeholder(url)?;
    let host =
        origin
            .split("://")
            .nth(1)
            .ok_or_else(|| IsolationPolicyError::InvalidUrlPlaceholder {
                url: url.to_string(),
            })?;

    Ok(host.to_ascii_lowercase())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IsolationPolicyError {
    InvalidIsolationLevel {
        value: String,
    },
    InvalidThirdPartyStoragePolicy {
        value: String,
    },
    InvalidUrlPlaceholder {
        url: String,
    },
    SiteIsolationDisabled,
    TorCircuitIsolationDisabledByDefault,
    CrossSiteCookiesDisabledByDefault,
    PersistentSiteIdentityDisabledByDefault,
    NewIdentityMustClearSiteContexts,
    UniquelyIdentifyingConfiguration {
        reason: &'static str,
    },
    LevelOrderingViolation {
        scope: IsolationScope,
        stricter_level: &'static str,
    },
}

impl Display for IsolationPolicyError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidIsolationLevel { value } => {
                write!(formatter, "invalid isolation level: {value}")
            }
            Self::InvalidThirdPartyStoragePolicy { value } => {
                write!(formatter, "invalid third-party storage policy: {value}")
            }
            Self::InvalidUrlPlaceholder { url } => {
                write!(formatter, "invalid URL placeholder: {url}")
            }
            Self::SiteIsolationDisabled => write!(formatter, "site isolation is disabled"),
            Self::TorCircuitIsolationDisabledByDefault => write!(
                formatter,
                "Tor circuit isolation is disabled by default and remains a future placeholder"
            ),
            Self::CrossSiteCookiesDisabledByDefault => {
                write!(formatter, "cross-site cookies are disabled by default")
            }
            Self::PersistentSiteIdentityDisabledByDefault => write!(
                formatter,
                "persistent site identity and storage partitions are disabled by default"
            ),
            Self::NewIdentityMustClearSiteContexts => write!(
                formatter,
                "New Identity must clear site contexts in the default isolation policy"
            ),
            Self::UniquelyIdentifyingConfiguration { reason } => write!(
                formatter,
                "isolation policy would create a uniquely identifying configuration: {reason}"
            ),
            Self::LevelOrderingViolation {
                scope,
                stricter_level,
            } => write!(
                formatter,
                "{stricter_level} must be at least as strict as lower isolation levels for {}",
                scope.label()
            ),
        }
    }
}

impl std::error::Error for IsolationPolicyError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_site_isolation_is_enabled() {
        let policy = IsolationPolicy::default();

        assert!(policy.enabled);
        assert_eq!(policy.level, IsolationLevel::Standard);
        assert!(policy.validate().is_ok());
    }

    #[test]
    fn first_party_isolation_enabled_by_default() {
        let policy = IsolationPolicy::default();

        assert!(policy.first_party_isolation_enabled);
    }

    #[test]
    fn cross_site_cookies_disabled_by_default() {
        let policy = IsolationPolicy::default();

        assert!(!policy.cross_site_cookies_allowed);
        assert!(
            !policy
                .planned_network_isolation()
                .cross_site_cookies_allowed
        );
    }

    #[test]
    fn site_permissions_are_session_only_by_default() {
        let policy = IsolationPolicy::default();
        let permissions = policy
            .planned_storage_partitions()
            .into_iter()
            .find(|partition| partition.scope == IsolationScope::PerSitePermissions)
            .expect("permissions partition should exist");

        assert!(!policy.site_permissions_persist);
        assert_eq!(permissions.persistence, PartitionPersistence::SessionOnly);
    }

    #[test]
    fn storage_partitions_are_session_only_by_default() {
        let policy = IsolationPolicy::default();

        assert!(!policy.storage_partitions_persist);
        assert!(policy
            .planned_storage_partitions()
            .iter()
            .filter(|partition| {
                matches!(
                    partition.scope,
                    IsolationScope::PerSiteLocalStorage
                        | IsolationScope::PerSiteIndexedDb
                        | IsolationScope::PerSiteCache
                )
            })
            .all(|partition| partition.persistence == PartitionPersistence::SessionOnly));
    }

    #[test]
    fn new_identity_clears_site_contexts_by_default() {
        let policy = IsolationPolicy::default();

        assert!(policy.new_identity_clears_site_contexts);
        assert!(policy
            .new_identity_reset_scopes()
            .contains(&IsolationScope::NewIdentityReset));
        assert!(policy
            .new_identity_reset_scopes()
            .contains(&IsolationScope::PerSiteCookieJar));
    }

    #[test]
    fn new_identity_isolation_plan_clears_site_contexts() {
        let policy = IsolationPolicy::default();
        let plan = policy
            .plan_new_identity_context_wipe()
            .expect("new identity isolation plan should be valid");

        assert!(plan.clear_first_party_contexts);
        assert!(plan.clear_site_identities);
        assert!(plan.reset_storage_partitions_placeholder);
        assert!(plan.reset_network_isolation_placeholder);
        assert!(plan.reset_tor_circuit_isolation_placeholder);
        assert!(plan.placeholder_only);
        assert!(plan
            .scopes_to_clear
            .contains(&IsolationScope::FirstPartySite));
    }

    #[test]
    fn strict_is_stricter_than_standard() {
        let standard = isolation_for_level(IsolationLevel::Standard);
        let strict = isolation_for_level(IsolationLevel::Strict);

        assert_eq!(
            standard.third_party_storage_policy,
            ThirdPartyStoragePolicy::Isolate
        );
        assert_eq!(
            strict.third_party_storage_policy,
            ThirdPartyStoragePolicy::Block
        );
        assert!(!standard.per_tab_temporary_identity);
        assert!(strict.per_tab_temporary_identity);
    }

    #[test]
    fn maximum_is_stricter_than_strict() {
        let strict = isolation_for_level(IsolationLevel::Strict);
        let maximum = isolation_for_level(IsolationLevel::Maximum);

        assert!(maximum.per_tab_temporary_identity);
        assert!(strict.per_tab_temporary_identity);
        assert_eq!(
            maximum.third_party_storage_policy,
            ThirdPartyStoragePolicy::Block
        );
        assert_eq!(
            strict.third_party_storage_policy,
            ThirdPartyStoragePolicy::Block
        );

        let strict_policy = IsolationPolicy::for_level(IsolationLevel::Strict);
        let maximum_policy = IsolationPolicy::for_level(IsolationLevel::Maximum);
        let strict_cache = strict_policy
            .planned_storage_partitions()
            .into_iter()
            .find(|partition| partition.scope == IsolationScope::PerSiteCache)
            .expect("cache partition should exist");
        let maximum_cache = maximum_policy
            .planned_storage_partitions()
            .into_iter()
            .find(|partition| partition.scope == IsolationScope::PerSiteCache)
            .expect("cache partition should exist");

        assert_eq!(
            strict_cache.persistence,
            PartitionPersistence::PerSiteIsolated
        );
        assert_eq!(maximum_cache.persistence, PartitionPersistence::Blocked);
    }

    #[test]
    fn policy_does_not_claim_guaranteed_anonymity() {
        let policy = IsolationPolicy::default();

        assert!(policy.does_not_claim_guaranteed_anonymity());
        assert!(policy
            .privacy_claim_disclaimer()
            .contains("does not guarantee anonymity"));
    }

    #[test]
    fn context_for_url_placeholder_uses_session_only_identity() {
        let policy = IsolationPolicy::default();
        let context = policy
            .context_for_url_placeholder("https://news.example.test/article", "session-1")
            .expect("placeholder URL should parse");

        assert_eq!(context.site_identity.site_key, "news.example.test");
        assert_eq!(context.site_identity.origin, "https://news.example.test");
        assert_eq!(context.site_identity.session_id, "session-1");
        assert!(!context.site_identity.persistent);
    }

    #[test]
    fn tor_circuit_isolation_stays_disabled_by_default() {
        let policy = IsolationPolicy::default();
        let network = policy.planned_network_isolation();

        assert!(!policy.tor_circuit_isolation_enabled);
        assert!(!network.tor_circuit_isolation_enabled);
        assert_eq!(
            network.tor_circuit_isolation_status,
            IsolationImplementationStatus::Planned
        );
    }

    #[test]
    fn policy_can_be_built_from_app_config() {
        let config = AppConfig::default();
        let policy = IsolationPolicy::from_app_config(&config)
            .expect("default app config should map cleanly");

        assert_eq!(policy, IsolationPolicy::default());
    }

    #[test]
    fn surfaces_requiring_cef_integration_are_documented() {
        let policy = IsolationPolicy::default();

        assert_eq!(
            policy.surfaces_requiring_cef_integration().len(),
            IsolationIntegrationSurface::all().len()
        );
    }
}
