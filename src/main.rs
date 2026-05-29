#[allow(unused_imports)]
use std::io::{self, Write};
use std::{env, fs, os::unix::fs::PermissionsExt, path::PathBuf, process::exit};

enum BuiltinCommand {
    Exit,
    Echo(Vec<String>),
    Type(Vec<String>),
    Pwd,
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
        ["pwd", ..] => Some(Commands::Builtin(BuiltinCommand::Pwd)),
        ["echo", args @ ..] => Some(Commands::Builtin(BuiltinCommand::Echo(
            args.iter().map(|a| a.to_string()).collect(),
        ))),
        ["type", args @ ..] => Some(Commands::Builtin(BuiltinCommand::Type(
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
        BuiltinCommand::Pwd => {
            if let Ok(pwd) = env::current_dir() {
                println!("{}", pwd.display());
            }
        }
        BuiltinCommand::Echo(args) => {
            println!("{}", args.join(" "));
        }
        BuiltinCommand::Type(args) => {
            if let Some(target) = args.first() {
                match parse(target) {
                    Some(Commands::Builtin(_)) => println!("{target} is a shell builtin"),
                    Some(Commands::User(ExternalApp { program, .. })) => {
                        match find_user_command(&program) {
                            Some(full_path) => {
                                println!("{program} is {}", full_path.to_str().unwrap());
                            }
                            None => println!("{program}: not found"),
                        }
                    }
                    None => {}
                };
            } else {
                println!("missing argument");
            }
        }
    }
}

fn find_user_command(program: &str) -> Option<PathBuf> {
    if let Some(paths) = std::env::var_os("PATH") {
        for path in env::split_paths(&paths) {
            let target = path.join(program);
            if let Ok(metadata) = fs::metadata(&target) {
                let exeutable = (metadata.permissions().mode() & 0o111) != 0;
                if metadata.is_file() && exeutable {
                    return Some(target);
                }
            }
        }
    }
    None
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
            Commands::User(ExternalApp { program, args }) => match find_user_command(&program) {
                Some(_) => {
                    if let Ok(mut child) = std::process::Command::new(program)
                        .args(&args[1..args.len()])
                        .spawn()
                    {
                        let _ = child.wait();
                    }
                }
                None => println!("{program}: not found"),
            },
        }
    }
}
