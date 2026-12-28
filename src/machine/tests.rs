//! The machine as a whole: what code comes to.

use super::*;
use crate::reader::read;

/// What `code` comes to with only the primitives in scope, as text: a value, or the request it
/// stopped at after `asked`.
fn outcome(code: &str) -> String {
    let mut store = Store::default();
    let env = primitives(&mut store);
    let source = read(&mut store, code).unwrap();
    let code = store.parts(source).unwrap().0;
    match Machine::evaluating(code, env).run(&mut store) {
        Ok(Outcome::Done(value)) => store.show(value),
        Ok(Outcome::Asked(request)) => format!("asked {}", store.show(request)),
        Err(reason) => format!("stopped: {reason}"),
    }
}

#[track_caller]
fn assert_outcomes(cases: &[(&str, &str)]) {
    for (code, expected) in cases {
        assert_eq!(outcome(code), *expected, "{code}");
    }
}

#[test]
fn a_name_is_looked_up_newest_first() {
    assert_outcomes(&[
        ("((fn x x) (quote a))", "a"),
        ("((fn x ((fn x x) (quote new))) (quote old))", "new"),
        ("cat", "asked (error unknown name: cat)"),
    ]);
}

#[test]
fn quote_gives_its_form_unevaluated() {
    assert_outcomes(&[
        ("(quote cat)", "cat"),
        ("(quote (pair a b))", "(pair a b)"),
        ("(quote)", "asked (error expected a list, got ())"),
    ]);
}

#[test]
fn quote_and_fn_cannot_be_redefined() {
    assert_outcomes(&[
        ("((fn quote (quote a)) pair)", "a"),
        ("((fn fn ((fn x x) (quote a))) pair)", "a"),
    ]);
}

#[test]
fn a_function_remembers_where_it_was_made() {
    assert_outcomes(&[(
        "((fn x ((fn f ((fn x (f ())) (quote caller))) (fn _ x))) (quote maker))",
        "maker",
    )]);
}

#[test]
fn a_call_takes_its_arguments_one_at_a_time() {
    assert_outcomes(&[
        ("((fn a (fn b (pair a b))) (quote 1) (quote 2))", "(1 . 2)"),
        ("((fn x x))", "<function>"),
        ("((pair (quote 1)) (quote 2))", "(1 . 2)"),
        ("((quote cat) ())", "asked (error not a function: cat)"),
    ]);
}

#[test]
fn an_argument_is_evaluated_before_the_call() {
    assert_outcomes(&[("((fn _ (quote unused)) (ask (quote first)))", "asked first")]);
}

#[test]
fn the_empty_value_and_functions_evaluate_to_themselves() {
    assert_outcomes(&[
        ("()", "()"),
        ("(run () (fn x x) ())", "(done <function>)"),
        ("((fn f (run () f ())) (fn x x))", "(done <function>)"),
    ]);
}

#[test]
fn split_gives_a_pairs_parts_or_the_other_value() {
    assert_outcomes(&[
        (
            "(split (quote (1 2)) () (fn h (fn t (pair t h))))",
            "((2) . 1)",
        ),
        ("(split () (quote other) pair)", "other"),
        ("(split (quote cat) (quote other) pair)", "other"),
        ("(split pair (quote other) pair)", "other"),
    ]);
}

#[test]
fn same_holds_for_equal_names_and_empties_only() {
    assert_outcomes(&[
        ("(same (quote a) (quote a) (quote yes) (quote no))", "yes"),
        ("(same (quote a) (quote b) (quote yes) (quote no))", "no"),
        ("(same () () (quote yes) (quote no))", "yes"),
        (
            "(same (quote (a)) (quote (a)) (quote yes) (quote no))",
            "no",
        ),
        ("(same pair pair (quote yes) (quote no))", "no"),
    ]);
}

#[test]
fn run_reports_a_value() {
    assert_outcomes(&[
        ("(run () (quote (quote cat)) ())", "(done cat)"),
        (
            "(run (quote 9) (quote x) (quote ((x . 1))))",
            "(done (. 1))",
        ),
    ]);
}

/// Code that runs `code` with `pair` and `ask` in scope, then `then` with the report's parts:
/// its first word as `tag`, what follows that as `found`, and the rest as `more`.
fn on_report(budget: &str, code: &str, then: &str) -> String {
    let env = "(pair (pair (quote pair) pair) (pair (pair (quote ask) ask) ()))";
    format!(
        "((fn report (split report () (fn tag (fn rest \
         (split rest () (fn found (fn more {then}))))))) \
         (run {budget} (quote {code}) {env}))"
    )
}

#[test]
fn run_reports_a_request_that_its_resume_goes_on_from() {
    let code = "(pair (quote got) (ask (quote more)))";
    let resumed = "(split more () (fn resume (fn _ (resume (quote it)))))";
    assert_outcomes(&[
        (&on_report("()", code, "tag"), "asked"),
        (&on_report("()", code, "found"), "more"),
        (&on_report("()", code, resumed), "(got . it)"),
    ]);
}

#[test]
fn run_reports_a_failure_as_a_request_that_can_be_repaired() {
    let code = "(pair (quote color) missing)";
    let repaired = "(split more () (fn resume (fn _ (resume (quote blue)))))";
    assert_outcomes(&[
        (&on_report("()", code, "tag"), "asked"),
        (
            &on_report("()", code, "found"),
            "(error unknown name: missing)",
        ),
        (&on_report("()", code, repaired), "(color . blue)"),
    ]);
}

#[test]
fn a_run_paused_at_any_step_goes_on_to_the_same_value() {
    let code = "((fn x (pair x (pair x ()))) (quote a))";
    let result = "((same tag (quote paused) (fn _ (found ())) (fn _ found)) ())";
    let mut tags = vec![];
    for budget in 0..40 {
        let budget = format!("(quote {budget})");
        assert_eq!(outcome(&on_report(&budget, code, result)), "(a a)");
        tags.push(outcome(&on_report(&budget, code, "tag")));
    }
    tags.dedup();
    assert_eq!(tags, ["paused", "done"]);
}

#[test]
fn a_nested_run_is_capped_by_what_its_parent_has_left() {
    assert_outcomes(&[(
        "(run (quote 1000) (quote (run (quote 999999999) \
         (quote ((fn x (x x)) (fn x (x x)))) ())) (pair (pair (quote run) run) ()))",
        "(paused <function>)",
    )]);
}

#[test]
fn run_refuses_a_budget_that_is_not_a_number() {
    assert_outcomes(&[
        (
            "(run (quote many) () ())",
            "asked (error run needs a number or ())",
        ),
        (
            "(run (quote (1)) () ())",
            "asked (error run needs a number or ())",
        ),
    ]);
}

#[test]
fn a_loop_with_nothing_around_it_ends_when_the_fuel_is_gone() {
    assert_outcomes(&[(
        "((fn x (x x)) (fn x (x x)))",
        "stopped: out of fuel (endless loop?)",
    )]);
}
