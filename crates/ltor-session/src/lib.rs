use ltor_core::{LtorError, LtorResult};
use ltor_storage_policy::{StoragePolicy, WipePlan};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionId(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionState {
    Created,
    WaitingForTor,
    Active,
    IdentityRotationPending,
    Closing,
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionAction {
    Start,
    TorReady,
    NewIdentity,
    Close,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionEffect {
    None,
    WaitForTor,
    AllowNavigation,
    ClearActiveBrowserState,
    WipeOnClose(WipePlan),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserSession {
    pub id: SessionId,
    pub state: SessionState,
    pub storage_policy: StoragePolicy,
}

impl BrowserSession {
    pub fn new_placeholder(id: impl Into<String>, storage_policy: StoragePolicy) -> Self {
        Self {
            id: SessionId(id.into()),
            state: SessionState::Created,
            storage_policy,
        }
    }

    pub fn handle_action_placeholder(
        &mut self,
        action: SessionAction,
    ) -> LtorResult<SessionEffect> {
        match action {
            SessionAction::Start => {
                self.state = SessionState::WaitingForTor;
                Ok(SessionEffect::WaitForTor)
            }
            SessionAction::TorReady => {
                self.state = SessionState::Active;
                Ok(SessionEffect::AllowNavigation)
            }
            SessionAction::NewIdentity => {
                if self.state == SessionState::Closed {
                    return Err(LtorError::Session(
                        "cannot rotate identity after session is closed".to_string(),
                    ));
                }

                // Placeholder: future work must clear CEF state and request a new
                // Tor circuit through the control port when available.
                self.state = SessionState::IdentityRotationPending;
                Ok(SessionEffect::ClearActiveBrowserState)
            }
            SessionAction::Close => {
                self.state = SessionState::Closing;
                let plan = self.storage_policy.plan_wipe();
                self.state = SessionState::Closed;
                Ok(SessionEffect::WipeOnClose(plan))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_waits_for_tor_before_navigation() {
        let mut session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());

        let effect = session
            .handle_action_placeholder(SessionAction::Start)
            .expect("start should move to waiting state");

        assert_eq!(session.state, SessionState::WaitingForTor);
        assert_eq!(effect, SessionEffect::WaitForTor);
    }

    #[test]
    fn new_identity_clears_active_state_placeholder() {
        let mut session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());
        session
            .handle_action_placeholder(SessionAction::Start)
            .expect("start should succeed");
        session
            .handle_action_placeholder(SessionAction::TorReady)
            .expect("tor ready should activate session");

        let effect = session
            .handle_action_placeholder(SessionAction::NewIdentity)
            .expect("placeholder identity rotation should be representable");

        assert_eq!(effect, SessionEffect::ClearActiveBrowserState);
        assert_eq!(session.state, SessionState::IdentityRotationPending);
    }

    #[test]
    fn close_returns_wipe_plan() {
        let mut session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());
        let effect = session
            .handle_action_placeholder(SessionAction::Close)
            .expect("close should produce a wipe plan");

        match effect {
            SessionEffect::WipeOnClose(plan) => assert!(plan.remove_profile_directory),
            other => panic!("unexpected effect: {other:?}"),
        }

        assert_eq!(session.state, SessionState::Closed);
    }
}
