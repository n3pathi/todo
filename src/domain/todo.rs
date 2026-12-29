use std::error::Error;
use std::fmt::Display;

#[derive(Debug)]
pub(crate) enum DomainError {
    EmptyTitle,
}
impl Display for DomainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match DomainError::EmptyTitle {
            DomainError::EmptyTitle => write!(f, "Empty title"),
        }
    }
}
impl Error for DomainError {}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ToDo {
    pub(crate) id: i64,
    pub(crate) title: String,
    pub(crate) done: bool,
}

/// A validated todo that has not been stored yet, so it has no id.
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct NewToDo {
    title: String,
}

impl NewToDo {
    pub(crate) fn new(title: String) -> Result<Self, DomainError> {
        let title = title.trim().to_owned();
        if title.is_empty() {
            return Err(DomainError::EmptyTitle);
        }
        Ok(Self { title })
    }

    pub(crate) fn title(&self) -> &str {
        &self.title
    }

    pub(crate) fn with_id(self, id: i64) -> ToDo {
        ToDo {
            id,
            title: self.title,
            done: false,
        }
    }
}

impl ToDo {
    pub(crate) fn mark_done(&mut self) {
        self.done = true;
    }
}
