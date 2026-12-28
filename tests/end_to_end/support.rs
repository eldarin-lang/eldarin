//! Running the program.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// What one run did.
#[derive(Debug, PartialEq, Eq)]
pub struct Run {
    pub code: Option<i32>,
    pub out: String,
    pub err: String,
}

impl Run {
    pub fn printed(out: &str) -> Self {
        Self {
            code: Some(0),
            out: out.into(),
            err: String::new(),
        }
    }

    pub fn failed(reason: &str) -> Self {
        Self {
            code: Some(1),
            out: String::new(),
            err: format!("error: {reason}\n"),
        }
    }
}

/// Runs the program from the repo's root.
pub fn eldarin<const N: usize>(arguments: [&str; N]) -> Run {
    let output = Command::new(env!("CARGO_BIN_EXE_eldarin"))
        .args(arguments)
        .output()
        .unwrap();
    Run {
        code: output.status.code(),
        out: String::from_utf8(output.stdout).unwrap(),
        err: String::from_utf8(output.stderr).unwrap(),
    }
}

/// A path for a file only the test that names it uses.
pub fn scratch(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_TARGET_TMPDIR"), name].iter().collect();
    path.into_os_string().into_string().unwrap()
}

/// Runs a program given as text. `test` names its file, so no two tests share one.
pub fn run_text(test: &str, source: &str) -> Run {
    let path = scratch(&format!("{test}.lang"));
    fs::write(&path, source).unwrap();
    eldarin([&path])
}

/// A line that prints what `code` comes to, evaluated with the primitives in scope.
pub fn printing(code: &str) -> String {
    format!("(fn state ((fn _ state) (ask (pair (quote print) (pair {code} ())))))\n")
}
