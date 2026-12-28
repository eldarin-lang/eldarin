//! Evaluates code: the four rules and the five primitives of docs/spec.md.
//!
//! A machine never touches the world. When code asks for something and no `run` around it takes the
//! request, the machine stops and hands the request back, to go on once it's answered.

use crate::primitive::Primitive;
use crate::store::{Function, Id, Node, Res, Store};

/// Evaluation steps one machine may take, all its nested runs included.
const FUEL: u64 = 50_000_000;

/// What the machine does next.
#[derive(Clone, Copy)]
enum Focus {
    Evaluate { code: Id, env: Id },
    HandOn(Id),
}

/// Something waiting for a value.
#[derive(Clone, Copy)]
enum Frame {
    /// The value is a function: call it with these arguments, evaluated in `env`.
    Arguments { rest: Id, env: Id },
    /// The value is the argument of this function.
    Call(Id),
    /// The value is a function: call it with this argument, already evaluated.
    Give(Id),
    /// The value is a nested run's result. Holds the fuel its caller kept back.
    Run { held: u64 },
}

/// Why evaluation stopped before it had a value.
enum Stop {
    Failed(String),
    Asked(Id),
    OutOfFuel,
}

impl From<String> for Stop {
    fn from(reason: String) -> Self {
        Self::Failed(reason)
    }
}

pub enum Outcome {
    Done(Id),
    /// A request nothing in the program answered. A failure is the request `(error reason)`.
    Asked(Id),
}

pub struct Machine {
    focus: Focus,
    waiting: Vec<Frame>,
    fuel: u64,
}

impl Machine {
    /// Ready to evaluate `code` in `env`.
    pub fn evaluating(code: Id, env: Id) -> Self {
        Self {
            focus: Focus::Evaluate { code, env },
            waiting: vec![],
            fuel: FUEL,
        }
    }

    /// Ready to call `function` with `argument`.
    pub fn calling(function: Id, argument: Id) -> Self {
        Self {
            focus: Focus::HandOn(function),
            waiting: vec![Frame::Give(argument)],
            fuel: FUEL,
        }
    }

    /// Answers the request `run` stopped at, so the next `run` goes on from there.
    pub fn answer(&mut self, value: Id) {
        self.focus = Focus::HandOn(value);
    }

    /// Runs to a value or to a request for the outside. Fails only when the fuel is gone.
    pub fn run(&mut self, store: &mut Store) -> Res<Outcome> {
        loop {
            let request = match self.advance(store) {
                Ok(value) => return Ok(Outcome::Done(value)),
                Err(Stop::Asked(request)) => Some(request),
                Err(Stop::Failed(reason)) => {
                    let request = [store.name("error"), store.name(&reason)];
                    Some(store.list(&request))
                }
                Err(Stop::OutOfFuel) => None,
            };
            let nearest_run = self
                .waiting
                .iter()
                .rposition(|frame| matches!(frame, Frame::Run { .. }));
            match (nearest_run, request) {
                (Some(at), _) => {
                    let report = self.leave_run(store, at, request);
                    self.focus = Focus::HandOn(report);
                }
                (None, Some(request)) => return Ok(Outcome::Asked(request)),
                (None, None) => return Err("out of fuel (endless loop?)".into()),
            }
        }
    }

    /// Ends the nested run whose frame is at `at`, and gives the report its caller gets:
    /// `(asked request resume)` for a request, `(paused resume)` without one.
    fn leave_run(&mut self, store: &mut Store, at: usize, request: Option<Id>) -> Id {
        let inside = self.waiting.split_off(at + 1);
        if let Some(Frame::Run { held }) = self.waiting.pop() {
            self.fuel += held;
        }
        let empty = store.empty();
        if let Some(request) = request {
            let report = [store.name("asked"), request, freeze(store, empty, &inside)];
            return store.list(&report);
        }
        let first = match self.focus {
            Focus::Evaluate { code, env } => store.pair(code, env),
            Focus::HandOn(value) => {
                let quoted = [store.name("quote"), value];
                let quoted = store.list(&quoted);
                store.pair(quoted, empty)
            }
        };
        let report = [store.name("paused"), freeze(store, first, &inside)];
        store.list(&report)
    }

    fn advance(&mut self, store: &mut Store) -> Result<Id, Stop> {
        loop {
            // Checked before the focus changes, so a paused run resumes at the step it didn't take.
            self.fuel = self.fuel.checked_sub(1).ok_or(Stop::OutOfFuel)?;
            self.focus = match self.focus {
                Focus::Evaluate { code, env } => self.evaluate(store, code, env)?,
                Focus::HandOn(value) => match self.waiting.pop() {
                    None => return Ok(value),
                    Some(frame) => self.hand_on(store, value, frame)?,
                },
            };
        }
    }

    fn evaluate(&mut self, store: &mut Store, code: Id, env: Id) -> Res<Focus> {
        let value = match *store.node(code) {
            Node::Name(_) => look_up(store, code, env)?,
            Node::Pair(head, rest) if store.is_name(head, "quote") => store.parts(rest)?.0,
            Node::Pair(head, rest) if store.is_name(head, "fn") => {
                let (param, rest) = store.parts(rest)?;
                let (body, _) = store.parts(rest)?;
                store.add(Node::Function(Function { param, body, env }))
            }
            Node::Pair(head, rest) => {
                self.waiting.push(Frame::Arguments { rest, env });
                return Ok(Focus::Evaluate { code: head, env });
            }
            _ => code,
        };
        Ok(Focus::HandOn(value))
    }

    fn hand_on(&mut self, store: &mut Store, value: Id, frame: Frame) -> Result<Focus, Stop> {
        match frame {
            Frame::Run { held } => {
                self.fuel += held;
                let report = [store.name("done"), value];
                Ok(Focus::HandOn(store.list(&report)))
            }
            Frame::Arguments { rest, env } => {
                let Some((argument, rest)) = store.split(rest) else {
                    return Ok(Focus::HandOn(value));
                };
                if store.split(rest).is_some() {
                    self.waiting.push(Frame::Arguments { rest, env });
                }
                self.waiting.push(Frame::Call(value));
                Ok(Focus::Evaluate {
                    code: argument,
                    env,
                })
            }
            Frame::Call(function) => self.call(store, function, value),
            Frame::Give(argument) => self.call(store, value, argument),
        }
    }

    fn call(&mut self, store: &mut Store, function: Id, argument: Id) -> Result<Focus, Stop> {
        match *store.node(function) {
            Node::Function(Function { param, body, env }) => {
                let entry = store.pair(param, argument);
                let env = store.pair(entry, env);
                Ok(Focus::Evaluate { code: body, env })
            }
            Node::Primitive(primitive, earlier) => {
                let newest_first = store.pair(argument, earlier);
                let mut arguments = store.items(newest_first);
                if arguments.len() < primitive.arity() {
                    let partial = store.add(Node::Primitive(primitive, newest_first));
                    return Ok(Focus::HandOn(partial));
                }
                arguments.reverse();
                self.apply(store, primitive, &arguments)
            }
            Node::Stopped(first, waiting) => Ok(self.resume(store, first, waiting, argument)?),
            _ => Err(format!("not a function: {}", store.show(function)).into()),
        }
    }

    /// Runs a primitive on all its arguments, as many as its arity.
    fn apply(
        &mut self,
        store: &mut Store,
        primitive: Primitive,
        arguments: &[Id],
    ) -> Result<Focus, Stop> {
        let value = match primitive {
            Primitive::Pair => store.pair(arguments[0], arguments[1]),
            Primitive::Split => match store.split(arguments[0]) {
                None => arguments[1],
                Some((first, second)) => {
                    self.waiting
                        .extend([Frame::Give(second), Frame::Give(first)]);
                    arguments[2]
                }
            },
            Primitive::Same => {
                let comparable = matches!(store.node(arguments[0]), Node::Name(_) | Node::Empty);
                if comparable && arguments[0] == arguments[1] {
                    arguments[2]
                } else {
                    arguments[3]
                }
            }
            Primitive::Run => {
                let budget = match store.node(arguments[0]) {
                    Node::Name(number) => number.parse().ok(),
                    Node::Empty => Some(self.fuel),
                    _ => None,
                };
                let budget = budget
                    .ok_or_else(|| "run needs a number or ()".to_string())?
                    .min(self.fuel);
                self.waiting.push(Frame::Run {
                    held: self.fuel - budget,
                });
                self.fuel = budget;
                return Ok(Focus::Evaluate {
                    code: arguments[1],
                    env: arguments[2],
                });
            }
            Primitive::Ask => return Err(Stop::Asked(arguments[0])),
        };
        Ok(Focus::HandOn(value))
    }

    /// Goes on with a computation `freeze` kept, on top of what's waiting now. One stopped at a
    /// request takes `answer` as its answer; one paused by its budget has no use for it.
    fn resume(&mut self, store: &Store, first: Id, waiting: Id, answer: Id) -> Res<Focus> {
        for frame in store.items(waiting) {
            let (tag, held) = store.parts(frame)?;
            self.waiting.push(if store.is_name(tag, "args") {
                let (rest, env) = store.parts(held)?;
                Frame::Arguments { rest, env }
            } else if store.is_name(tag, "call") {
                Frame::Call(held)
            } else {
                Frame::Give(held)
            });
        }
        Ok(match store.split(first) {
            None => Focus::HandOn(answer),
            Some((code, env)) => Focus::Evaluate { code, env },
        })
    }
}

/// The environment that holds the primitives and nothing else.
pub fn primitives(store: &mut Store) -> Id {
    let none_yet = store.empty();
    let entries = Primitive::ALL.map(|primitive| {
        let name = store.name(primitive.name());
        let value = store.add(Node::Primitive(primitive, none_yet));
        store.pair(name, value)
    });
    store.list(&entries)
}

fn look_up(store: &Store, name: Id, mut env: Id) -> Res<Id> {
    while let Some((entry, older)) = store.split(env) {
        let (key, value) = store.parts(entry)?;
        if key == name {
            return Ok(value);
        }
        env = older;
    }
    Err(format!("unknown name: {}", store.show(name)))
}

/// Keeps a stopped computation as a value a program can call: `first`, a pair of code and its
/// environment or `()` where an answer goes, then the frames waiting for it, outermost first.
fn freeze(store: &mut Store, first: Id, waiting: &[Frame]) -> Id {
    let mut frames = vec![];
    for frame in waiting {
        let (tag, held) = match *frame {
            Frame::Arguments { rest, env } => ("args", store.pair(rest, env)),
            Frame::Call(function) => ("call", function),
            Frame::Give(argument) => ("give", argument),
            Frame::Run { .. } => unreachable!("a run is left at its nearest frame"),
        };
        let tag = store.name(tag);
        frames.push(store.pair(tag, held));
    }
    let frames = store.list(&frames);
    store.add(Node::Stopped(first, frames))
}

#[cfg(test)]
mod tests {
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
}
