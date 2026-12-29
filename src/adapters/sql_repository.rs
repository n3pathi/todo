use crate::application::ports::{PortResult, ToDoRepository, TodoFilter};
use crate::domain::todo::{NewToDo, ToDo};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::PathBuf;

pub(crate) struct SqliteTodoRepository {
    connection: Connection,
}

impl SqliteTodoRepository {
    pub fn new(path_buf: PathBuf) -> PortResult<Self> {
        let connection = Connection::open(path_buf)?;
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS todos (\
                id INTEGER PRIMARY KEY AUTOINCREMENT, \
                title TEXT NOT NULL, \
                done BOOL NOT NULL \
            )
            ",
        )?;
        Ok(Self { connection })
    }
}

impl ToDoRepository for SqliteTodoRepository {
    fn insert(&self, todo: NewToDo) -> PortResult<ToDo> {
        self.connection.execute(
            "INSERT INTO todos (title, done) VALUES (?, FALSE)",
            params![todo.title()],
        )?;
        Ok(todo.with_id(self.connection.last_insert_rowid()))
    }

    fn save(&self, todo: ToDo) -> PortResult<()> {
        let sql = "INSERT INTO todos (id, title, done) \
            VALUES (?, ?, ?) \
            ON CONFLICT(id) DO UPDATE SET title = excluded.title, done = excluded.done";
        self.connection
            .execute(sql, params![todo.id, todo.title, todo.done])?;
        Ok(())
    }

    fn find(&self, id: i64) -> PortResult<Option<ToDo>> {
        let mut statement = self
            .connection
            .prepare("SELECT id, title, done FROM todos WHERE id = ?")?;
        let todo = statement
            .query_one(params![id], |row| {
                Ok(ToDo {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    done: row.get(2)?,
                })
            })
            .optional()?;
        Ok(todo)
    }

    fn list(&self, filter: TodoFilter) -> PortResult<Vec<ToDo>> {
        let sql = match filter {
            TodoFilter::All => "SELECT id, title, done FROM todos ORDER BY id",
            TodoFilter::Pending => {
                "SELECT id, title, done FROM todos WHERE done = FALSE ORDER BY id"
            }
        };
        let todos = self
            .connection
            .prepare(sql)?
            .query_map(params![], |row| {
                Ok(ToDo {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    done: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(todos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repository() -> SqliteTodoRepository {
        SqliteTodoRepository::new(":memory:".into()).unwrap()
    }

    fn insert(repository: &SqliteTodoRepository, title: &str) -> ToDo {
        let todo = NewToDo::new(title.to_owned()).unwrap();
        repository.insert(todo).unwrap()
    }

    #[test]
    fn insert_assigns_increasing_ids() {
        let repository = repository();
        assert_eq!(
            insert(&repository, "milk"),
            ToDo {
                id: 1,
                title: "milk".to_owned(),
                done: false,
            }
        );
        assert_eq!(insert(&repository, "eggs").id, 2);
    }

    #[test]
    fn ids_of_deleted_todos_are_not_reused() {
        let repository = repository();
        let deleted = insert(&repository, "milk");
        repository
            .connection
            .execute("DELETE FROM todos WHERE id = ?", params![deleted.id])
            .unwrap();
        assert_eq!(insert(&repository, "eggs").id, deleted.id + 1);
    }

    #[test]
    fn find_returns_the_matching_todo() {
        let repository = repository();
        insert(&repository, "milk");
        let eggs = insert(&repository, "eggs");
        assert_eq!(repository.find(eggs.id).unwrap(), Some(eggs));
    }

    #[test]
    fn find_returns_none_for_an_unknown_id() {
        assert_eq!(repository().find(99).unwrap(), None);
    }

    #[test]
    fn save_updates_only_the_matching_todo() {
        let repository = repository();
        let mut milk = insert(&repository, "milk");
        let eggs = insert(&repository, "eggs");
        milk.title = "oat milk".to_owned();
        milk.done = true;
        repository.save(milk.clone()).unwrap();
        assert_eq!(repository.list(TodoFilter::All).unwrap(), [milk, eggs]);
    }

    #[test]
    fn list_is_empty_without_todos() {
        assert_eq!(repository().list(TodoFilter::All).unwrap(), []);
    }

    #[test]
    fn list_pending_leaves_out_done_todos() {
        let repository = repository();
        let [milk, mut eggs, bread] =
            ["milk", "eggs", "bread"].map(|title| insert(&repository, title));
        eggs.done = true;
        repository.save(eggs).unwrap();
        assert_eq!(
            repository.list(TodoFilter::Pending).unwrap(),
            [milk, bread]
        );
    }

    #[test]
    fn todos_are_kept_after_reopening_the_database() {
        let path = std::env::temp_dir().join(format!("todo-reopen-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let milk = insert(&SqliteTodoRepository::new(path.clone()).unwrap(), "milk");
        let todos = SqliteTodoRepository::new(path.clone())
            .unwrap()
            .list(TodoFilter::All);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(todos.unwrap(), [milk]);
    }

    #[test]
    fn list_returns_todos_in_insertion_order() {
        let repository = repository();
        let todos = ["milk", "eggs", "bread"].map(|title| insert(&repository, title));
        assert_eq!(repository.list(TodoFilter::All).unwrap(), todos);
    }
}
