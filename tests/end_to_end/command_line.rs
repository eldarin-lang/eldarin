//! The options, and how a program that can't go on ends.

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
    // The second file uses `define`, which the first ends by leaving in the environment.
    let second = scratch("files_run_as_one_program_in_order.lang");
    fs::write(&second, "(print (quote (and then)))").unwrap();
    assert_eq!(
        eldarin(["examples/define.lang", &second]),
        Run::printed("(cat cat)\n(and then)\n")
    );
}

#[test]
fn a_program_reads_only_the_files_named() {
    let program = scratch("a_program_reads_only_the_files_named.lang");
    let notes = "tests/fixtures/notes.txt";
    fs::write(
        &program,
        printing(&format!("(ask (quote (read-code {notes})))")),
    )
    .unwrap();
    assert_eq!(eldarin([&program]), Run::printed("(error refused)\n"));
    assert_eq!(
        eldarin(["--read", notes, &program]),
        Run::printed("(ok (hi (there)))\n")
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
        ("(fn state state", "missing )"),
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
fn deep_nesting_does_not_overflow_the_stack() {
    let depth = 300_000;
    let deep = "(".repeat(depth) + &")".repeat(depth);
    let run = run_text(
        "deep_nesting_does_not_overflow_the_stack",
        &printing(&format!("(quote {deep})")),
    );
    // The innermost brackets are the empty value, which shows as it's written.
    assert_eq!(run, Run::printed(&(deep + "\n")));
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
