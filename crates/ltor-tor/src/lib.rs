pub mod bootstrap;
pub mod process;
pub mod proxy;

pub use bootstrap::TorBootstrapStatus;
pub use process::{TorLaunchMode, TorProcessConfig, TorProcessManager};
pub use proxy::SocksProxyConfig;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_socks_proxy_is_loopback() {
        let proxy = SocksProxyConfig::default();

        assert_eq!(proxy.endpoint(), "127.0.0.1:9050");
        assert!(proxy.validate_loopback().is_ok());
    }

    #[test]
    fn process_manager_start_is_only_a_placeholder() {
        let mut manager = TorProcessManager::new(TorProcessConfig::system_default());
        let status = manager.start_placeholder().expect("placeholder can plan start");

        assert_eq!(status, TorBootstrapStatus::Starting);
    }
}
