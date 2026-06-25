#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TorBootstrapStatus {
    NotStarted,
    Starting,
    Bootstrapping { progress: u8, summary: String },
    Ready,
    Failed { reason: String },
}

impl TorBootstrapStatus {
    pub fn is_ready(&self) -> bool {
        matches!(self, Self::Ready)
    }

    pub fn failed(reason: impl Into<String>) -> Self {
        Self::Failed {
            reason: reason.into(),
        }
    }
}
