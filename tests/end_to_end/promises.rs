//! The core's promises, in docs/spec.md, which every layer above relies on. None may ever fail.

use crate::support::{Run, printing, run_text};

#[test]
fn functions_cannot_be_opened() {
    let sealed = "((fn secret (fn x secret)) (quote pin))";
    let paused = "((fn secret (run (quote 1) (quote (x y)) (pair (pair (quote x) secret) ()))) \
                  (quote pin))";
    let source = [
        printing(sealed),
        printing("(pair (quote pin))"),
        printing(&format!("(split {sealed} (quote closed) (fn a (fn b a)))")),
        printing(paused),
    ];
    assert_eq!(
        run_text("functions_cannot_be_opened", &source.concat()),
        Run::printed("<function>\n<function>\nclosed\n(paused <function>)\n")
    );
}

#[test]
fn code_sees_only_the_names_it_was_given() {
    let code = |names: &str| printing(&format!("((fn secret (run () (quote secret) {names})) ())"));
    let source = code("()") + &code("(pair (pair (quote secret) (quote given)) ())");
    assert_eq!(
        run_text("code_sees_only_the_names_it_was_given", &source),
        Run::printed("(asked (error unknown name: secret) <function>)\n(done given)\n")
    );
}

#[test]
fn values_never_change() {
    // The later `x` hides the earlier one, and a function made before it still sees the old.
    let source = printing(
        "((fn x ((fn old ((fn x (pair (old ()) x)) (quote after))) (fn _ x))) (quote before))",
    );
    assert_eq!(
        run_text("values_never_change", &source),
        Run::printed("(before . after)\n")
    );
}

#[test]
fn nothing_outside_is_reached_but_through_ask() {
    // Given every primitive but `ask`, code can't so much as say it wants to print.
    let entry = |name: &str| format!("(pair (quote {name}) {name})");
    let names = ["pair", "split", "run", "parse"]
        .iter()
        .rfold("()".to_string(), |rest, name| {
            format!("(pair {} {rest})", entry(name))
        });
    let source = printing(&format!(
        "(run () (quote (ask (quote (print leaked)))) {names})"
    ));
    assert_eq!(
        run_text("nothing_outside_is_reached_but_through_ask", &source),
        Run::printed("(asked (error unknown name: ask) <function>)\n")
    );
}

#[test]
fn a_request_goes_no_further_than_the_run_around_it() {
    let source =
        printing("(run () (quote (ask (quote (print leaked)))) (pair (pair (quote ask) ask) ()))");
    assert_eq!(
        run_text("a_request_goes_no_further_than_the_run_around_it", &source),
        Run::printed("(asked (print leaked) <function>)\n")
    );
}

#[test]
fn run_contains_a_failure_too_long_to_write_out() {
    // Pairing `x` with itself 100 times takes few steps, but no memory could hold it as text.
    let doubled = "((fn x ".repeat(100) + "(x ())" + &") (pair x x))".repeat(100);
    let names = "(pair (pair (quote pair) pair) ())";
    let run = format!("(run (quote 5000) (quote ((fn x {doubled}) ())) {names})");
    let source = printing(&format!("(split {run} () (fn tag (fn _ tag)))"));
    assert_eq!(
        run_text("run_contains_a_failure_too_long_to_write_out", &source),
        Run::printed("asked\n")
    );
}

#[test]
fn run_contains_a_stopped_run_that_goes_on_inside_itself() {
    // Runs code that asks for `()`, and gives what goes on from there, or any other request.
    let stop = |code: &str, names: &str| {
        format!(
            "(split (run () (quote {code}) {names}) () (fn _ (fn rest (split rest () \
             (fn request (fn rest (split rest () (fn resume (fn _ \
             (split request resume (fn _ (fn _ request))))))))))))"
        )
    };
    let entry = |name: &str, rest: &str| format!("(pair (pair (quote {name}) {name}) {rest})");
    let ask = entry("ask", "()");
    // Goes on with `s` twice, and stops again. If what was waiting were copied, it would double.
    let grow = stop("(s (fn _ (s (fn _ ((ask ()) ())))))", &entry("s", &ask));
    let first = stop("((fn x x) ((ask ()) ()))", &ask);
    let grown = "(grow ".repeat(60) + &first + &")".repeat(60);
    let names = ["pair", "split", "run"]
        .iter()
        .fold(ask, |rest, name| entry(name, &rest));
    let source = printing(&format!(
        "(run (quote 10000) (quote ((fn grow {grown}) (fn s {grow}))) {names})"
    ));
    assert_eq!(
        run_text(
            "run_contains_a_stopped_run_that_goes_on_inside_itself",
            &source
        ),
        Run::printed("(done <function>)\n")
    );
}

#[test]
fn run_contains_endless_loops_and_failures() {
    let source = printing("(run (quote 5000) (quote ((fn x (x x)) (fn x (x x)))) ())")
        + &printing("(run (quote 5000) (quote (() ())) ())")
        + &printing("(quote (still running))");
    assert_eq!(
        run_text("run_contains_endless_loops_and_failures", &source),
        Run::printed(
            "(paused <function>)\n(asked (error not a function: ()) <function>)\n(still running)\n"
        )
    );
}
