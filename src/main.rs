//! The seed of Eldarin: everything the language can't do for itself. docs/architecture.md has the
//! map of these modules, and docs/spec.md the language they implement.

mod host;
mod machine;
mod options;
mod primitive;
mod program;
mod reader;
mod store;

use std::process::ExitCode;
use std::{env, fs, io};

use host::Host;
use options::{Command, Options, USAGE};
use store::{Res, Store};

fn main() -> ExitCode {
    let result = match options::parse(env::args().skip(1)) {
        Ok(Command::Run(options)) => run(options),
        Ok(Command::Version) => {
            println!("eldarin {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Ok(Command::Help) => {
            print!("{USAGE}");
            Ok(())
        }
        Err(problem) => {
            eprint!("error: {problem}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if let Err(reason) = result {
        eprintln!("error: {reason}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run(options: Options) -> Res<()> {
    let mut store = Store::default();
    let mut host = Host::new(options.readable, io::stdout());
    let mut text = String::new();
    for path in &options.files {
        text += &file(path)?;
        text.push('\n');
    }
    let source = reader::read(&mut store, &text)?;
    let output = program::run(&mut store, &mut host, source)?;
    for line in store.items(output).into_iter().rev() {
        println!("{}", store.show(line));
    }
    Ok(())
}

fn file(path: &str) -> Res<String> {
    fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}
