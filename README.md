# todo

A small command-line todo list, written in Rust and stored in SQLite.

```console
$ todo add buy milk
Added 1 [ ] buy milk
$ todo add "call mum"
Added 2 [ ] call mum
$ todo done 1
Completed 1 [x] buy milk
$ todo list
2 [ ] call mum
$ todo list --all
1 [x] buy milk
2 [ ] call mum
```

## Install

You need Rust 1.89 or later and a C compiler. SQLite is built in, so you don't need to install it.

From the project folder:

```sh
cargo install --path .
```

## Commands

| Command | What it does |
| --- | --- |
| `todo add <title>` | Add a todo. The title doesn't need quotes unless it contains characters your shell treats specially. |
| `todo list` | List pending todos. |
| `todo list --all` | List all todos, including done ones. |
| `todo done <id>` | Mark a todo as done. |
| `todo --help` | Show the usage. |

The exit code is 0 on success, 1 if a command fails and 2 if the command is mistyped.

## Where todos are stored

The database is the first of these that applies:

1. The file named by `TODO_DB`, if it is set and not empty. Its folder must already exist.
2. `$XDG_DATA_HOME/todo/todo.db`, if `XDG_DATA_HOME` is an absolute path.
3. `~/.local/share/todo/todo.db`

For example, to keep a separate list for work:

```sh
TODO_DB="$HOME/work.db" todo list
```

## Development

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

The tests use in-memory and temporary databases, so they never touch your own todos.

### Architecture

The code follows a [hexagonal architecture](https://en.wikipedia.org/wiki/Hexagonal_architecture_(software)), also called ports and adapters. The core defines what it needs from storage as a trait (a port), and the SQLite repository implements it (an adapter). Dependencies point inwards to the domain, so storage or the command line can be replaced without changing the core.

| Path | Contents |
| --- | --- |
| `src/domain` | The todo types and their rules |
| `src/application` | The service, and the `ToDoRepository` port it depends on |
| `src/adapters` | Adapters for the command line and SQLite, and the database location |
| `src/main.rs` | Connects the layers |
| `tests/cli.rs` | Tests that run the built program |
