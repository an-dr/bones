//! The `bones-ai` command: the library's operations for programs that do not
//! run the kernel. It prints one JSON object, the response the kernel's `ai`
//! module would send.

mod arguments;

use std::io::Read;
use std::process::ExitCode;

use arguments::{Arguments, SectionCommand};
use bones_engine_lib_ai::{remove_section, set_section, Response, Section};

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.is_empty() || arguments.iter().any(|argument| argument == "--help") {
        println!("{}", arguments::USAGE);
        return ExitCode::SUCCESS;
    }
    match Arguments::parse(&arguments) {
        Err(problem) => {
            eprintln!("bones-ai: {problem}\n\n{}", arguments::USAGE);
            ExitCode::from(2)
        }
        Ok(Arguments::Operation { setup, request }) => {
            let response = setup.perform(&request);
            println!("{}", response.to_json());
            exit_code(response.is_success())
        }
        Ok(Arguments::Section(command)) => match edit(command) {
            Ok(action) => {
                println!("{}", serde_json::json!({ "section": action }));
                ExitCode::SUCCESS
            }
            Err(problem) => {
                println!("{}", Response::Error(problem).to_json());
                ExitCode::FAILURE
            }
        },
    }
}

fn exit_code(success: bool) -> ExitCode {
    if success {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn edit(command: SectionCommand) -> Result<bones_engine_lib_ai::Action, String> {
    let edited = match command {
        SectionCommand::Remove { file, id } => remove_section(&file, &id),
        SectionCommand::Set { file, id, lifetime } => {
            let mut text = String::new();
            std::io::stdin()
                .read_to_string(&mut text)
                .map_err(|error| format!("reading the section from standard input: {error}"))?;
            if text.trim().is_empty() {
                return Err("the section on standard input is empty".to_string());
            }
            set_section(&file, &Section { id, lifetime, text })
        }
    };
    edited.map_err(|error| error.to_string())
}
