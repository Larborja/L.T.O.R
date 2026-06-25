use crate::sanitize_user_message;

/// Placeholder request to obtain a new Tor circuit through the control port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewCircuitRequest {
    pub reason: String,
}

impl NewCircuitRequest {
    pub fn new_identity() -> Self {
        Self {
            reason: "new_identity".to_string(),
        }
    }
}

/// Result of a placeholder new-circuit request. Does not perform real rotation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewCircuitResult {
    pub requested: bool,
    pub succeeded: bool,
    pub user_safe_message: String,
    pub placeholder_only: bool,
}

impl NewCircuitResult {
    pub fn placeholder_not_implemented() -> Self {
        Self {
            requested: true,
            succeeded: false,
            user_safe_message: sanitize_user_message(
                "New Tor circuit request is not implemented yet. Control port integration is required.",
            ),
            placeholder_only: true,
        }
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        let lower = self.user_safe_message.to_ascii_lowercase();
        !lower.contains("guaranteed anonymous")
            && !lower.contains("untraceable")
            && !lower.contains("guarantee anonymity")
    }
}
