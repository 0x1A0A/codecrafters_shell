#[allow(unused_imports)]
use std::io::{self, Write};
use std::{env, fs, os::unix::fs::PermissionsExt, path::PathBuf, process::exit};

enum BuiltinCommand {
    Exit,
    Echo(Vec<String>),
    Type(Vec<String>),
    Pwd,
    Cd(String),
}

struct ExternalApp {
    program: String,
    args: Vec<String>,
}

enum Commands {
    Builtin(BuiltinCommand),
    User(ExternalApp),
}

struct State {
    location: PathBuf,
}

impl State {
    fn new() -> Self {
        Self {
            location: env::current_dir().unwrap(),
        }
    }

    fn parse(input: &str) -> Option<Commands> {
        let input_args = input.split_ascii_whitespace().collect::<Vec<_>>();

        match input_args.as_slice() {
            ["exit", ..] => Some(Commands::Builtin(BuiltinCommand::Exit)),
            ["cd", target, ..] => Some(Commands::Builtin(BuiltinCommand::Cd(target.to_string()))),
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

    fn execute_builitin(&mut self, cmd: &BuiltinCommand) {
        match cmd {
            BuiltinCommand::Exit => exit(0),
            BuiltinCommand::Pwd => {
                println!("{}", self.location.display());
            }
            BuiltinCommand::Echo(args) => {
                println!("{}", args.join(" "));
            }
            BuiltinCommand::Cd(target) => {
                if target.eq("~") {
                    self.location = self.location.join(env::var_os("HOME").unwrap());
                }

                let temp = self.location.join(target);

                let Ok(temp) = temp.canonicalize() else {
                    println!("{}: No such file or directory", temp.display());
                    return;
                };

                if temp.is_dir() {
                    self.location = temp;
                } else {
                    println!("{}: No such file or directory", temp.display());
                }
            }
            BuiltinCommand::Type(args) => {
                if let Some(target) = args.first() {
                    match Self::parse(target) {
                        Some(Commands::Builtin(_)) => println!("{target} is a shell builtin"),
                        Some(Commands::User(ExternalApp { program, .. })) => {
                            match Self::find_user_command(&program) {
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
}

fn main() {
    let mut state = State::new();

    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut buf = Default::default();

        let _ = io::stdin().read_line(&mut buf);

        let cmd = match State::parse(&buf) {
            Some(result) => result,
            None => continue,
        };

        match cmd {
            Commands::Builtin(ref builtin_command) => state.execute_builitin(builtin_command),
            Commands::User(ExternalApp { program, args }) => {
                match State::find_user_command(&program) {
                    Some(_) => {
                        if let Ok(mut child) = std::process::Command::new(program)
                            .args(&args[1..args.len()])
                            .spawn()
                        {
                            let _ = child.wait();
                        }
                    }
                    None => println!("{program}: not found"),
                }
            }
        }
    }
}
