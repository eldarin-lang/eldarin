//! The options, when output is printed, and how a program that can't go on ends.

use std::fs;

use crate::support::{Run, eldarin, printing, run_text, scratch};

/// A line that adds `text` to what the program prints at its end.
fn output_at_end(text: &str) -> String {
    format!(
        "(fn state (split state () (fn source (fn state (split state () (fn language (fn state \
         (split state () (fn env (fn state (split state () (fn output (fn _ \
         (pair source (pair language (pair env \
         (pair (pair (quote {text}) output) ())))))))))))))))))\n"
    )
}

#[test]
fn files_run_as_one_program_in_order() {
    let [first, second] =
        ["first", "second"].map(|name| scratch(&format!("files_run_as_one_program_{name}.lang")));
    let add_word = "(fn state (split state () (fn source (fn state (split state () (fn language \
                    (fn state (split state () (fn env (fn output \
                    (pair source (pair language (pair \
                    (pair (pair (quote word) (quote hello)) env) output))))))))))))) ; no line break";
    fs::write(&first, add_word).unwrap();
    fs::write(&second, printing("word")).unwrap();
    assert_eq!(eldarin([&first, &second]), Run::printed("hello\n"));
}

#[test]
fn a_program_reads_only_the_files_named() {
    let program = scratch("a_program_reads_only_the_files_named.lang");
    let notes = "tests/fixtures/notes.txt";
    fs::write(
        &program,
        printing(&format!("(ask (quote (read-text {notes})))")),
    )
    .unwrap();
    assert_eq!(eldarin([&program]), Run::printed("(error refused)\n"));
    assert_eq!(
        eldarin(["--read", notes, &program]),
        Run::printed("(ok (104 105 32 40 116 104 101 114 101 41 10))\n")
    );
}

#[test]
fn output_is_printed_at_the_end_in_order() {
    let source = output_at_end("first") + &output_at_end("second") + &printing("(quote now)");
    assert_eq!(
        run_text("output_is_printed_at_the_end_in_order", &source),
        Run::printed("now\nfirst\nsecond\n")
    );
}

#[test]
fn a_line_runs_before_the_text_after_it_is_read() {
    let source = printing("(quote first)") + "(never closed";
    assert_eq!(
        run_text("a_line_runs_before_the_text_after_it_is_read", &source),
        Run {
            out: "first\n".into(),
            ..Run::failed("missing )")
        }
    );
}

#[test]
fn a_program_that_cannot_go_on_says_why() {
    let cases = [
        ("(fn state missing)", "unknown name: missing"),
        // The first language calls the report of a failed line, so the reason is wrapped.
        ("missing", "not a function: (error unknown name: missing)"),
        (
            "(fn state (ask (quote (launch missiles))))",
            "host refused: (launch missiles)",
        ),
        ("(fn state (quote junk))", "expected a list, got junk"),
        (
            "(fn state ((fn x (x x)) (fn x (x x))))",
            "out of fuel (endless loop?)",
        ),
    ];
    for (index, (source, reason)) in cases.into_iter().enumerate() {
        let run = run_text(&format!("cannot_go_on_{index}"), source);
        assert_eq!(run, Run::failed(reason), "{source}");
    }
}

#[test]
fn a_command_line_it_cannot_follow_shows_the_usage() {
    let run = eldarin(["--read"]);
    assert_eq!(run.code, Some(2));
    assert!(
        run.err
            .starts_with("error: --read needs a file\n\nUsage: eldarin")
    );
}

#[test]
fn says_its_version() {
    let version = concat!("eldarin ", env!("CARGO_PKG_VERSION"), "\n");
    assert_eq!(eldarin(["--version"]), Run::printed(version));
}
