#[allow(unused_imports)]
use std::io::{self, Write};
use std::process::exit;

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut buf = Default::default();
        let _ = io::stdin().read_line(&mut buf);

        let input = buf.trim_end();

        let (cmd, args) = match input.split_once(" ") {
            Some((cmd, args)) => (cmd, Some(args)),
            None => (input, None),
        };

        match (cmd, args) {
            ("exit", _) => exit(0),
            ("echo", Some(value)) => println!("{value}"),
            _ => println!("{cmd}: command not found"),
        }
    }
}
