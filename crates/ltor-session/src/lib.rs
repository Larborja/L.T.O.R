use ltor_core::{LtorError, LtorResult};
use ltor_storage_policy::{StorageCategory, StoragePolicy, StorageScope, WipePlan, WipeResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionId(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionState {
    Created,
    WaitingForTor,
    Ready,
    Wiping,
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
    WipeSession(WipePlan),
    WipeOnClose(WipePlan),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserSession {
    pub id: SessionId,
    pub state: SessionState,
    pub storage_policy: StoragePolicy,
    pending_wipe: Option<WipePlan>,
}

impl BrowserSession {
    pub fn new_placeholder(id: impl Into<String>, storage_policy: StoragePolicy) -> Self {
        Self {
            id: SessionId(id.into()),
            state: SessionState::Created,
            storage_policy,
            pending_wipe: None,
        }
    }

    pub fn wipe_on_close_required(&self) -> bool {
        self.storage_policy.wipe_on_close
    }

    pub fn begin_wipe(&mut self, scope: StorageScope) -> LtorResult<WipePlan> {
        if self.state == SessionState::Closed {
            return Err(LtorError::Session(
                "cannot begin wipe after session is closed".to_string(),
            ));
        }

        let plan = self
            .storage_policy
            .plan_wipe_for_scope(scope)
            .map_err(|error| LtorError::Session(error.to_string()))?;

        self.state = SessionState::Wiping;
        self.pending_wipe = Some(plan.clone());

        Ok(plan)
    }

    pub fn complete_wipe(&mut self, result: WipeResult) -> LtorResult<()> {
        if self.state != SessionState::Wiping {
            return Err(LtorError::Session(
                "cannot complete wipe when session is not wiping".to_string(),
            ));
        }

        if self.pending_wipe.is_none() {
            return Err(LtorError::Session(
                "cannot complete wipe without a pending wipe plan".to_string(),
            ));
        }

        if !result.succeeded() {
            return Err(LtorError::Session(format!(
                "session wipe did not complete: {}",
                result.errors.join("; ")
            )));
        }

        self.pending_wipe = None;
        self.state = SessionState::Closed;
        Ok(())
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
                self.state = SessionState::Ready;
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
                self.state = SessionState::Wiping;
                Ok(SessionEffect::ClearActiveBrowserState)
            }
            SessionAction::Close => {
                if self.storage_policy.wipe_on_close {
                    self.state = SessionState::Wiping;
                } else {
                    self.state = SessionState::Closed;
                }
                Ok(SessionEffect::None)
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
    fn tor_ready_marks_session_ready() {
        let mut session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());
        session
            .handle_action_placeholder(SessionAction::Start)
            .expect("start should succeed");

        let effect = session
            .handle_action_placeholder(SessionAction::TorReady)
            .expect("tor ready should activate session");

        assert_eq!(effect, SessionEffect::AllowNavigation);
        assert_eq!(session.state, SessionState::Ready);
    }

    #[test]
    fn new_identity_enters_wiping_state_placeholder() {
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
        assert_eq!(session.state, SessionState::Wiping);
    }

    #[test]
    fn wipe_on_close_required_uses_storage_policy() {
        let session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());

        assert!(session.wipe_on_close_required());
    }

    #[test]
    fn session_can_transition_into_and_out_of_wiping_state() {
        let mut session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());
        let plan = session
            .begin_wipe(test_storage_scope())
            .expect("wipe planning should succeed");

        assert_eq!(session.state, SessionState::Wiping);
        assert!(plan.remove_profile_directory);
        assert!(plan.categories.contains(&StorageCategory::DownloadsMetadata));
        assert!(plan
            .categories
            .contains(&StorageCategory::PartialDownloadTracking));

        session
            .complete_wipe(plan.placeholder_success())
            .expect("placeholder wipe result should close session");

        assert_eq!(session.state, SessionState::Closed);
    }

    #[test]
    fn close_action_enters_wiping_when_wipe_on_close_is_required() {
        let mut session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());
        let effect = session
            .handle_action_placeholder(SessionAction::Close)
            .expect("close should enter wiping state");

        assert_eq!(effect, SessionEffect::None);
        assert_eq!(session.state, SessionState::Wiping);
    }

    fn test_storage_scope() -> StorageScope {
        StorageScope::new(
            "/tmp/ltor-session-storage-test",
            "/tmp/ltor-session-storage-test/profile",
        )
        .expect("test storage scope should be valid")
    }
}
