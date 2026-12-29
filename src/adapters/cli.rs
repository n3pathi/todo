use crate::application::ports::TodoFilter;
use crate::application::service::{AppError, ToDoService};
use crate::domain::todo::ToDo;
use std::error::Error;
use std::fmt::Display;

pub(crate) const USAGE: &str = "\
Usage:
  todo add <title>    Add a todo
  todo list [--all]   List pending todos, or all with --all
  todo done <id>      Mark a todo as done";

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Add { title: String },
    List(TodoFilter),
    Done { id: i64 },
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ParseError {
    MissingCommand,
    UnknownCommand(String),
    MissingTitle,
    InvalidId(String),
    ExpectedOneId,
    UnexpectedArguments,
}

impl Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingCommand => write!(f, "missing command"),
            Self::UnknownCommand(name) => write!(f, "unknown command: {name}"),
            Self::MissingTitle => write!(f, "add needs a title"),
            Self::InvalidId(id) => write!(f, "invalid id: {id}"),
            Self::ExpectedOneId => write!(f, "done needs exactly one id"),
            Self::UnexpectedArguments => write!(f, "list only accepts --all"),
        }
    }
}

impl Error for ParseError {}

impl Command {
    pub(crate) fn parse(args: &[String]) -> Result<Self, ParseError> {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        match args.as_slice() {
            ["add"] => Err(ParseError::MissingTitle),
            // Joining the words lets the title be given without quotes.
            ["add", words @ ..] => Ok(Self::Add {
                title: words.join(" "),
            }),
            ["list"] => Ok(Self::List(TodoFilter::Pending)),
            ["list", "--all"] => Ok(Self::List(TodoFilter::All)),
            ["done", id] => id
                .parse()
                .map(|id| Self::Done { id })
                .map_err(|_| ParseError::InvalidId((*id).to_owned())),
            ["done", ..] => Err(ParseError::ExpectedOneId),
            ["list", ..] => Err(ParseError::UnexpectedArguments),
            [] => Err(ParseError::MissingCommand),
            [other, ..] => Err(ParseError::UnknownCommand((*other).to_owned())),
        }
    }

    pub(crate) fn run(self, service: &ToDoService) -> Result<(), AppError> {
        match self {
            Self::Add { title } => println!("Added {}", format_todo(&service.create(title)?)),
            Self::List(filter) => {
                let todos = service.list(filter)?;
                if todos.is_empty() {
                    let message = match filter {
                        TodoFilter::All => "No todos",
                        TodoFilter::Pending => "No pending todos",
                    };
                    println!("{message}");
                }
                for todo in &todos {
                    println!("{}", format_todo(todo));
                }
            }
            Self::Done { id } => println!("Completed {}", format_todo(&service.complete(id)?)),
        }
        Ok(())
    }
}

fn format_todo(todo: &ToDo) -> String {
    let mark = if todo.done { 'x' } else { ' ' };
    format!("{} [{mark}] {}", todo.id, todo.title)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Command, ParseError> {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        Command::parse(&args)
    }

    fn add(title: &str) -> Result<Command, ParseError> {
        Ok(Command::Add {
            title: title.to_owned(),
        })
    }

    #[test]
    fn add_accepts_quoted_and_unquoted_titles() {
        assert_eq!(parse(&["add", "buy milk"]), add("buy milk"));
        assert_eq!(parse(&["add", "buy", "milk"]), add("buy milk"));
    }

    #[test]
    fn add_treats_command_names_as_title_words() {
        assert_eq!(parse(&["add", "list"]), add("list"));
    }

    #[test]
    fn add_requires_a_title() {
        assert_eq!(parse(&["add"]), Err(ParseError::MissingTitle));
    }

    #[test]
    fn list_shows_pending_todos_unless_all_is_given() {
        assert_eq!(parse(&["list"]), Ok(Command::List(TodoFilter::Pending)));
        assert_eq!(
            parse(&["list", "--all"]),
            Ok(Command::List(TodoFilter::All))
        );
    }

    #[test]
    fn list_rejects_other_arguments() {
        for args in [&["list", "all"][..], &["list", "--all", "x"]] {
            assert_eq!(parse(args), Err(ParseError::UnexpectedArguments));
        }
    }

    #[test]
    fn done_parses_the_id() {
        assert_eq!(parse(&["done", "3"]), Ok(Command::Done { id: 3 }));
    }

    #[test]
    fn done_rejects_invalid_ids() {
        // The last value is one more than i64::MAX.
        for id in ["abc", "", "1.5", "9223372036854775808"] {
            assert_eq!(
                parse(&["done", id]),
                Err(ParseError::InvalidId(id.to_owned()))
            );
        }
    }

    #[test]
    fn done_requires_exactly_one_id() {
        assert_eq!(parse(&["done"]), Err(ParseError::ExpectedOneId));
        assert_eq!(parse(&["done", "1", "2"]), Err(ParseError::ExpectedOneId));
    }

    #[test]
    fn rejects_missing_and_unknown_commands() {
        assert_eq!(parse(&[]), Err(ParseError::MissingCommand));
        assert_eq!(
            parse(&["remove", "1"]),
            Err(ParseError::UnknownCommand("remove".to_owned()))
        );
    }
}
