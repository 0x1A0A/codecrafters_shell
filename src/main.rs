#[allow(unused_imports)]
use std::io::{self, Write};
use std::process::exit;

enum BuiltinCommand {
    Exit,
    Echo(Vec<String>),
}

struct ExternalApp {
    program: String,
    args: Vec<String>,
}

enum Commands {
    Builtin(BuiltinCommand),
    User(ExternalApp),
}

fn parse(input: &str) -> Option<Commands> {
    let input_args = input.split_ascii_whitespace().collect::<Vec<_>>();

    match input_args.as_slice() {
        ["exit", ..] => Some(Commands::Builtin(BuiltinCommand::Exit)),
        ["echo", args @ ..] => Some(Commands::Builtin(BuiltinCommand::Echo(
            args.iter().map(|a| a.to_string()).collect(),
        ))),
        [cmd, ..] => Some(Commands::User(ExternalApp {
            program: cmd.to_string(),
            args: input_args.iter().map(|a| a.to_string()).collect(),
        })),
        [] => None,
    }
}

fn execute_builitin(cmd: &BuiltinCommand) {
    match cmd {
        BuiltinCommand::Exit => exit(0),
        BuiltinCommand::Echo(args) => {
            println!("{}", args.join(" "));
        }
    }
}

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut buf = Default::default();

        let _ = io::stdin().read_line(&mut buf);

        let cmd = match parse(&buf) {
            Some(result) => result,
            None => continue,
        };

        match cmd {
            Commands::Builtin(ref builtin_command) => execute_builitin(builtin_command),
            Commands::User(external_app) => println!("{}: command not found", external_app.program),
        }
    }
}
