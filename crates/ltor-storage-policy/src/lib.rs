use ltor_core::LtorResult;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoragePolicy {
    pub persist_history: bool,
    pub persist_cookies: bool,
    pub persist_cache: bool,
    pub save_passwords: bool,
    pub autofill_enabled: bool,
    pub wipe_on_close: bool,
}

impl StoragePolicy {
    pub fn ephemeral_default() -> Self {
        Self {
            persist_history: false,
            persist_cookies: false,
            persist_cache: false,
            save_passwords: false,
            autofill_enabled: false,
            wipe_on_close: true,
        }
    }

    pub fn plan_wipe(&self) -> WipePlan {
        WipePlan {
            remove_profile_directory: self.wipe_on_close,
            items: vec![
                StorageItem::History,
                StorageItem::Cookies,
                StorageItem::HttpCache,
                StorageItem::IndexedDb,
                StorageItem::ServiceWorkers,
                StorageItem::LocalStorage,
                StorageItem::SavedPasswords,
                StorageItem::Autofill,
            ],
        }
    }
}

impl Default for StoragePolicy {
    fn default() -> Self {
        Self::ephemeral_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageItem {
    History,
    Cookies,
    HttpCache,
    IndexedDb,
    ServiceWorkers,
    LocalStorage,
    SavedPasswords,
    Autofill,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WipePlan {
    pub remove_profile_directory: bool,
    pub items: Vec<StorageItem>,
}

pub trait SessionWiper {
    fn wipe_session_placeholder(&self, profile_path: &str, plan: &WipePlan) -> LtorResult<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_storage_policy_is_ephemeral() {
        let policy = StoragePolicy::default();

        assert!(!policy.persist_history);
        assert!(!policy.persist_cookies);
        assert!(!policy.persist_cache);
        assert!(!policy.save_passwords);
        assert!(!policy.autofill_enabled);
        assert!(policy.wipe_on_close);
    }

    #[test]
    fn wipe_plan_covers_common_browser_storage() {
        let plan = StoragePolicy::default().plan_wipe();

        assert!(plan.remove_profile_directory);
        assert!(plan.items.contains(&StorageItem::History));
        assert!(plan.items.contains(&StorageItem::Cookies));
        assert!(plan.items.contains(&StorageItem::HttpCache));
        assert!(plan.items.contains(&StorageItem::IndexedDb));
        assert!(plan.items.contains(&StorageItem::ServiceWorkers));
    }
}
