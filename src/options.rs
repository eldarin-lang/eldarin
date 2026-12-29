//! The command line.

pub const USAGE: &str = "\
Usage: eldarin [options] <file>...

Runs the files as one program, in the order given.

Options:
  --read <file>  let the program read this file, named exactly as the program names it
  --version      print the version
  --help         print this help
";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub files: Vec<String>,
    pub readable: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Run(Options),
    Version,
    Help,
}

/// What the arguments, without the program's own name, ask for, or what's wrong with them.
pub fn parse(arguments: impl IntoIterator<Item = String>) -> Result<Command, String> {
    let mut options = Options::default();
    let mut arguments = arguments.into_iter();
    while let Some(argument) = arguments.next() {
        let mut value = || {
            arguments
                .next()
                .ok_or_else(|| format!("{argument} needs a file"))
        };
        match argument.as_str() {
            "--help" => return Ok(Command::Help),
            "--version" => return Ok(Command::Version),
            "--read" => options.readable.push(value()?),
            unknown if unknown.starts_with("--") => {
                return Err(format!("unknown option {unknown}"));
            }
            _ => options.files.push(argument),
        }
    }
    if options.files.is_empty() {
        return Err("no file to run".into());
    }
    Ok(Command::Run(options))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(arguments: &str) -> Result<Command, String> {
        parse(arguments.split_whitespace().map(String::from))
    }

    #[test]
    fn takes_options_anywhere_among_the_files() {
        let options = Options {
            files: vec!["a".into(), "b".into()],
            readable: vec!["x".into(), "y".into()],
        };
        assert_eq!(parsed("--read x a --read y b"), Ok(Command::Run(options)));
    }

    #[test]
    fn refuses_what_it_cannot_follow() {
        assert_eq!(parsed("a --read"), Err("--read needs a file".into()));
        assert_eq!(parsed("a --raed b"), Err("unknown option --raed".into()));
        assert_eq!(parsed(""), Err("no file to run".into()));
        assert_eq!(parsed("--read a"), Err("no file to run".into()));
    }
}
