use crate::domain::todo::{NewToDo, ToDo};
use std::error::Error;

pub(crate) type PortResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

pub(crate) trait ToDoRepository {
    /// Stores a new todo, assigning its id.
    fn insert(&self, todo: NewToDo) -> PortResult<ToDo>;
    fn save(&self, todo: ToDo) -> PortResult<()>;
    fn find(&self, id: i64) -> PortResult<Option<ToDo>>;
    fn list(&self) -> PortResult<Vec<ToDo>>;
}
