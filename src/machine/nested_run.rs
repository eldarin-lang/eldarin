//! Code run inside other code: its budget, the report its caller gets, and stopping it in a form
//! that can go on later.

use super::{Focus, Frame, Machine};
use crate::store::{Id, Node, Res, Store};

impl Machine {
    /// Starts `code` on part of the fuel, and holds the rest back until it ends.
    pub(super) fn start_run(&mut self, store: &Store, budget: Id, code: Id, env: Id) -> Res<Focus> {
        let budget = match store.node(budget) {
            Node::Name(number) => number.parse().ok(),
            Node::Empty => Some(self.fuel),
            _ => None,
        };
        let budget = budget.ok_or("run needs a number or ()")?.min(self.fuel);
        self.waiting.push(Frame::Run {
            held: self.fuel - budget,
        });
        self.fuel = budget;
        Ok(Focus::Evaluate { code, env })
    }

    /// Ends a run that came to `value`, with the report `(done value)`.
    pub(super) fn finish_run(&mut self, store: &mut Store, held: u64, value: Id) -> Focus {
        self.fuel += held;
        let report = [store.name("done"), value];
        Focus::HandOn(store.list(&report))
    }

    /// Ends the run whose frame is at `at` before it has a value, with the report
    /// `(asked request resume)`, or `(paused resume)` when there's no request.
    pub(super) fn stop_run(&mut self, store: &mut Store, at: usize, request: Option<Id>) -> Focus {
        let inside = self.waiting.split_off(at + 1);
        if let Some(Frame::Run { held }) = self.waiting.pop() {
            self.fuel += held;
        }
        let report = if let Some(request) = request {
            let answer_goes_here = store.empty();
            let resume = freeze(store, answer_goes_here, &inside);
            vec![store.name("asked"), request, resume]
        } else {
            let (code, env) = self.focus_as_code(store);
            let next = store.pair(code, env);
            let resume = freeze(store, next, &inside);
            vec![store.name("paused"), resume]
        };
        Focus::HandOn(store.list(&report))
    }

    /// Code, and its environment, that comes to what the machine is doing now.
    fn focus_as_code(&self, store: &mut Store) -> (Id, Id) {
        match self.focus {
            Focus::Evaluate { code, env } => (code, env),
            Focus::HandOn(value) => {
                let quoted = [store.name("quote"), value];
                (store.list(&quoted), store.empty())
            }
        }
    }

    /// Goes on with a computation `freeze` kept, on top of what's waiting now. One stopped at a
    /// request takes `answer` as its answer; one paused by its budget has no use for it.
    pub(super) fn resume(
        &mut self,
        store: &Store,
        first: Id,
        waiting: Id,
        answer: Id,
    ) -> Res<Focus> {
        self.take_kept(store, waiting)?;
        Ok(match store.split(first) {
            None => Focus::HandOn(answer),
            Some((code, env)) => Focus::Evaluate { code, env },
        })
    }

    /// Puts back the innermost of the frames `freeze` kept, if there are any. The rest stay shared
    /// with whatever else goes on from there, since copies of copies could double without end.
    pub(super) fn take_kept(&mut self, store: &Store, frames: Id) -> Res<()> {
        let Some((frame, rest)) = store.split(frames) else {
            return Ok(());
        };
        // An empty rest would pile up in code that goes on again and again as its last act.
        if store.split(rest).is_some() {
            self.waiting.push(Frame::Kept(rest));
        }
        let (tag, held) = store.parts(frame)?;
        self.waiting.push(if store.is_name(tag, "args") {
            let (rest, env) = store.parts(held)?;
            Frame::Arguments { rest, env }
        } else if store.is_name(tag, "call") {
            Frame::Call(held)
        } else if store.is_name(tag, "give") {
            Frame::Give(held)
        } else {
            Frame::Kept(held)
        });
        Ok(())
    }
}

/// Keeps a stopped computation as a value a program can call: `first`, a pair of code and its
/// environment or `()` where an answer goes, then the frames waiting for it, innermost first.
fn freeze(store: &mut Store, first: Id, waiting: &[Frame]) -> Id {
    // Kept frames at the bottom end the new list as they are, so stopping again adds no layer.
    let (mut frames, inside) = match waiting {
        [Frame::Kept(outermost), inside @ ..] => (*outermost, inside),
        _ => (store.empty(), waiting),
    };
    for frame in inside {
        let (tag, held) = match *frame {
            Frame::Kept(others) => ("kept", others),
            Frame::Arguments { rest, env } => ("args", store.pair(rest, env)),
            Frame::Call(function) => ("call", function),
            Frame::Give(argument) => ("give", argument),
            Frame::Run { .. } => unreachable!("a run is left at its nearest frame"),
        };
        let tag = store.name(tag);
        let frame = store.pair(tag, held);
        frames = store.pair(frame, frames);
    }
    store.add(Node::Stopped(first, frames))
}
