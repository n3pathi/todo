//! Runs the built program the way a user would.

use std::path::{Path, PathBuf};
use std::process::Command;

const USAGE_START: &str = "Usage:\n  todo add <title>";

/// A temporary home folder, so the tests never touch the user's own todos.
struct Home(PathBuf);

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Home {
    /// `name` must be unique to each test, because tests run in parallel.
    fn new(name: &str) -> Self {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        if path.exists() {
            std::fs::remove_dir_all(&path).unwrap();
        }
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn default_database(&self) -> PathBuf {
        self.0.join(".local/share/todo/todo.db")
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_todo"));
        command
            .args(args)
            .current_dir(&self.0)
            .env("HOME", &self.0)
            .env_remove("TODO_DB")
            .env_remove("XDG_DATA_HOME");
        command
    }

    fn todo(&self, args: &[&str]) -> Outcome {
        run(&mut self.command(args))
    }
}

fn run(command: &mut Command) -> Outcome {
    let output = command.output().unwrap();
    Outcome {
        code: output.status.code(),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

fn success(stdout: &str) -> Outcome {
    Outcome {
        code: Some(0),
        stdout: stdout.to_owned(),
        stderr: String::new(),
    }
}

fn failure(stderr: &str) -> Outcome {
    Outcome {
        code: Some(1),
        stdout: String::new(),
        stderr: stderr.to_owned(),
    }
}

#[test]
fn todos_are_kept_between_runs() {
    let home = Home::new("kept_between_runs");
    assert_eq!(home.todo(&["list"]), success("No pending todos\n"));
    assert_eq!(home.todo(&["list", "--all"]), success("No todos\n"));
    assert_eq!(
        home.todo(&["add", "buy", "milk"]),
        success("Added 1 [ ] buy milk\n")
    );
    assert_eq!(
        home.todo(&["add", "call mum"]),
        success("Added 2 [ ] call mum\n")
    );
    assert_eq!(
        home.todo(&["done", "1"]),
        success("Completed 1 [x] buy milk\n")
    );
    assert_eq!(home.todo(&["list"]), success("2 [ ] call mum\n"));
    assert_eq!(
        home.todo(&["list", "--all"]),
        success("1 [x] buy milk\n2 [ ] call mum\n")
    );
    assert!(home.default_database().exists());
}

#[test]
fn help_prints_usage_without_creating_a_database() {
    let home = Home::new("help");
    for flag in ["help", "--help", "-h"] {
        let outcome = home.todo(&[flag]);
        assert_eq!(outcome.code, Some(0));
        assert!(outcome.stdout.starts_with(USAGE_START), "{outcome:?}");
        assert_eq!(outcome.stderr, "");
    }
    assert!(!home.default_database().exists());
}

#[test]
fn usage_errors_exit_with_2_without_creating_a_database() {
    let home = Home::new("usage_errors");
    let cases: [(&[&str], &str); 6] = [
        (&[], "missing command"),
        (&["remove"], "unknown command: remove"),
        (&["add"], "add needs a title"),
        (&["done"], "done needs exactly one id"),
        (&["done", "abc"], "invalid id: abc"),
        (&["list", "all"], "list only accepts --all"),
    ];
    for (args, message) in cases {
        let outcome = home.todo(args);
        assert_eq!(outcome.code, Some(2), "{args:?}");
        assert_eq!(outcome.stdout, "", "{args:?}");
        let expected = format!("Error: {message}\n\n{USAGE_START}");
        assert!(outcome.stderr.starts_with(&expected), "{outcome:?}");
    }
    assert!(!home.default_database().exists());
}

#[test]
fn failed_commands_exit_with_1() {
    let home = Home::new("failed_commands");
    assert_eq!(
        home.todo(&["done", "99"]),
        failure("Error: Todo not found\n")
    );
    assert_eq!(
        home.todo(&["add", "  "]),
        failure("Error: Invalid todo: Empty title\n")
    );
    assert_eq!(home.todo(&["list", "--all"]), success("No todos\n"));
}

#[test]
fn todo_db_comes_before_xdg_data_home() {
    let home = Home::new("lookup_order");
    let custom = home.0.join("custom.db");
    let xdg = home.0.join("xdg");

    let outcome = run(home
        .command(&["list"])
        .env("TODO_DB", &custom)
        .env("XDG_DATA_HOME", &xdg));
    assert_eq!(outcome, success("No pending todos\n"));
    assert!(custom.exists());
    assert!(!xdg.exists());

    let outcome = run(home.command(&["list"]).env("XDG_DATA_HOME", &xdg));
    assert_eq!(outcome, success("No pending todos\n"));
    assert!(xdg.join("todo/todo.db").exists());
    assert!(!home.default_database().exists());
}

#[test]
fn a_mistyped_todo_db_folder_is_an_error() {
    let home = Home::new("mistyped_folder");
    let folder = home.0.join("typo");
    let outcome = run(home
        .command(&["list"])
        .env("TODO_DB", folder.join("todo.db")));
    assert_eq!(outcome.code, Some(1));
    assert!(
        outcome
            .stderr
            .starts_with("Error: unable to open database file"),
        "{outcome:?}"
    );
    assert!(!folder.exists());
}

#[test]
fn a_default_folder_that_cannot_be_created_is_an_error() {
    let home = Home::new("blocked_folder");
    let file = home.0.join("file");
    std::fs::write(&file, "").unwrap();
    let outcome = run(home.command(&["list"]).env("XDG_DATA_HOME", &file));
    assert_eq!(outcome.code, Some(1));
    let expected = format!("Error: cannot create {}", file.join("todo").display());
    assert!(outcome.stderr.starts_with(&expected), "{outcome:?}");
}
