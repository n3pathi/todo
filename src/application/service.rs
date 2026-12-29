use crate::application::ports::ToDoRepository;
use crate::domain::todo::{DomainError, NewToDo, ToDo};
use std::fmt::Display;

#[derive(Debug)]
pub(crate) enum AppError {
    InvalidToDo(DomainError),
    NotFound,
    Port(Box<dyn std::error::Error + Send + Sync>),
}

impl Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidToDo(error) => write!(f, "Invalid todo: {error}"),
            Self::NotFound => write!(f, "Todo not found"),
            Self::Port(error) => write!(f, "Storage error: {error}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<DomainError> for AppError {
    fn from(value: DomainError) -> Self {
        Self::InvalidToDo(value)
    }
}

pub(crate) struct ToDoService {
    repository: Box<dyn ToDoRepository>,
}

impl ToDoService {
    pub(crate) fn new(repository: Box<dyn ToDoRepository>) -> Self {
        Self { repository }
    }

    pub(crate) fn create(&self, title: String) -> Result<ToDo, AppError> {
        let todo = NewToDo::new(title)?;
        self.repository.insert(todo).map_err(AppError::Port)
    }

    pub(crate) fn list(&self) -> Result<Vec<ToDo>, AppError> {
        self.repository.list().map_err(AppError::Port)
    }

    pub(crate) fn complete(&self, id: i64) -> Result<ToDo, AppError> {
        let mut todo = self
            .repository
            .find(id)
            .map_err(AppError::Port)?
            .ok_or(AppError::NotFound)?;
        todo.mark_done();
        self.repository.save(todo.clone()).map_err(AppError::Port)?;
        Ok(todo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::sql_repository::SqliteTodoRepository;

    fn service() -> ToDoService {
        let repository = SqliteTodoRepository::new(":memory:".into()).unwrap();
        ToDoService::new(Box::new(repository))
    }

    #[test]
    fn complete_stores_the_todo_as_done() {
        let service = service();
        let milk = service.create("milk".to_owned()).unwrap();
        let eggs = service.create("eggs".to_owned()).unwrap();

        let completed = service.complete(milk.id).unwrap();

        assert_eq!(completed, ToDo { done: true, ..milk });
        assert_eq!(service.list().unwrap(), [completed, eggs]);
    }

    #[test]
    fn completing_twice_keeps_the_todo_done() {
        let service = service();
        let id = service.create("milk".to_owned()).unwrap().id;
        service.complete(id).unwrap();
        assert!(service.complete(id).unwrap().done);
    }

    #[test]
    fn complete_rejects_an_unknown_id() {
        let service = service();
        assert!(matches!(service.complete(99), Err(AppError::NotFound)));
        assert_eq!(service.list().unwrap(), []);
    }
}
