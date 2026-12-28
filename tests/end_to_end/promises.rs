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
        printing(&format!(
            "((fn f (same f f (quote known) (quote closed))) {sealed})"
        )),
        printing(paused),
    ];
    assert_eq!(
        run_text("functions_cannot_be_opened", &source.concat()),
        Run::printed("<function>\n<function>\nclosed\nclosed\n(paused <function>)\n")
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
    let names = ["pair", "split", "same", "run"]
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
