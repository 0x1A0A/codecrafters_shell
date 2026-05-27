#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut buf = Default::default();
        let _ = io::stdin().read_line(&mut buf);

        let command = buf.trim_end();

        println!("{command}: command not found");
    }
}
