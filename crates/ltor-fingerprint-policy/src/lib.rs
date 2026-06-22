use ltor_core::{LtorError, LtorResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FeatureControl {
    Disabled,
    Reduced,
    Normalized,
    Allowed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FingerprintPolicy {
    pub webrtc: FeatureControl,
    pub webgl: FeatureControl,
    pub canvas: FeatureControl,
    pub audio: FeatureControl,
    pub fonts: FeatureControl,
    pub timezone: FeatureControl,
    pub language: FeatureControl,
    pub window_size: FeatureControl,
}

impl FingerprintPolicy {
    pub fn conservative_default() -> Self {
        Self {
            webrtc: FeatureControl::Disabled,
            webgl: FeatureControl::Reduced,
            canvas: FeatureControl::Reduced,
            audio: FeatureControl::Reduced,
            fonts: FeatureControl::Reduced,
            timezone: FeatureControl::Normalized,
            language: FeatureControl::Normalized,
            window_size: FeatureControl::Normalized,
        }
    }

    pub fn validate(&self) -> LtorResult<()> {
        if self.webrtc == FeatureControl::Allowed {
            return Err(LtorError::Policy(
                "WebRTC must not be allowed in the default fingerprint policy".to_string(),
            ));
        }

        Ok(())
    }
}

impl Default for FingerprintPolicy {
    fn default() -> Self {
        Self::conservative_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_policy_disables_webrtc() {
        let policy = FingerprintPolicy::default();

        assert_eq!(policy.webrtc, FeatureControl::Disabled);
        assert!(policy.validate().is_ok());
    }

    #[test]
    fn default_policy_tracks_planned_surfaces() {
        let policy = FingerprintPolicy::default();

        assert_eq!(policy.webgl, FeatureControl::Reduced);
        assert_eq!(policy.canvas, FeatureControl::Reduced);
        assert_eq!(policy.audio, FeatureControl::Reduced);
        assert_eq!(policy.fonts, FeatureControl::Reduced);
        assert_eq!(policy.timezone, FeatureControl::Normalized);
        assert_eq!(policy.language, FeatureControl::Normalized);
        assert_eq!(policy.window_size, FeatureControl::Normalized);
    }
}
