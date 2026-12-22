#[derive(Clone, Debug, Default)]
pub enum RequestState<I = ()> {
    #[default]
    Idle,
    Pending(I),
    Complete(I),
    Failed {
        id: I,
        error: String,
    },
}

impl<I: Copy> RequestState<I> {
    pub fn id(&self) -> Option<I> {
        match self {
            Self::Idle => None,
            Self::Pending(id) | Self::Complete(id) | Self::Failed { id, .. } => Some(*id),
        }
    }

    pub fn is_pending(&self) -> bool {
        matches!(self, Self::Pending(_))
    }

    pub fn is_idle(&self) -> bool {
        matches!(self, Self::Idle)
    }

    pub fn is_failed(&self) -> bool {
        matches!(self, Self::Failed { .. })
    }
}
