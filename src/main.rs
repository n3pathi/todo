use crate::adapters::cli::{Command, USAGE};
use crate::adapters::database_path::database_path;
use crate::adapters::sql_repository::SqliteTodoRepository;
use crate::application::ports::PortResult;
use crate::application::service::ToDoService;
use std::process::ExitCode;

mod adapters;
mod application;
mod domain;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();

    if matches!(args.as_slice(), [arg] if ["help", "--help", "-h"].contains(&arg.as_str())) {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }

    let command = match Command::parse(&args) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("Error: {message}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    match run(command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> PortResult<()> {
    let service = ToDoService::new(Box::new(SqliteTodoRepository::new(database_path()?)?));

    Ok(command.run(&service)?)
}
