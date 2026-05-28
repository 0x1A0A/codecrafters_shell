#[allow(unused_imports)]
use std::io::{self, Write};
use std::process::exit;

fn echo(args: &[&str]) {
    println!("{}", args.join(" "));
}

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut buf = Default::default();

        let _ = io::stdin().read_line(&mut buf);

        let input = buf.trim_end();

        let splitted = input.split_ascii_whitespace().collect::<Vec<_>>();

        match splitted.as_slice() {
            [] => continue,
            ["exit", ..] => exit(0),
            ["echo", args @ ..] => echo(args),
            _ => println!("{input}: command not found"),
        }
    }
}
