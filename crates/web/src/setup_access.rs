#[derive(Clone)]
pub enum SetupAccess {
    Local,
    Remote,
}

impl SetupAccess {
    pub fn local() -> Self {
        Self::Local
    }

    pub(super) fn is_remote(&self) -> bool {
        matches!(self, Self::Remote)
    }
}
