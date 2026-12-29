//! Evaluates code, one step at a time, as docs/spec.md says.
//!
//! A machine never touches the world. When code asks for something and no `run` around it takes the
//! request, the machine stops and hands the request back, to go on once it's answered.

mod nested_run;
mod parse;
mod primitives;
mod rules;

use primitives::primitive;
pub use primitives::primitives;

use crate::primitive::Primitive;
use crate::store::{Id, Res, Store};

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
    /// The value is for the first of these frames, which a stopped run left.
    Kept(Id),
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

    /// Ready to parse `text`, as `parse` does.
    pub fn parsing(store: &mut Store, text: Id) -> Self {
        let parse = primitive(store, Primitive::Parse);
        Self::calling(parse, text)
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
                (Some(at), _) => self.focus = self.stop_run(store, at, request),
                (None, Some(request)) => return Ok(Outcome::Asked(request)),
                (None, None) => return Err("out of fuel (endless loop?)".into()),
            }
        }
    }

    fn advance(&mut self, store: &mut Store) -> Result<Id, Stop> {
        loop {
            // Checked before the focus changes, so a paused run resumes at the step it didn't take.
            self.take_step()?;
            self.focus = match self.focus {
                Focus::Evaluate { code, env } => self.evaluate(store, code, env)?,
                Focus::HandOn(value) => match self.waiting.pop() {
                    None => return Ok(value),
                    Some(frame) => {
                        let next = self.hand_on(store, value, frame);
                        if matches!(next, Err(Stop::OutOfFuel)) {
                            // The fuel ran out inside the call, so a resumed run makes it again.
                            self.waiting.push(frame);
                        }
                        next?
                    }
                },
            };
        }
    }

    fn take_step(&mut self) -> Result<(), Stop> {
        self.fuel = self.fuel.checked_sub(1).ok_or(Stop::OutOfFuel)?;
        Ok(())
    }
}

#[cfg(test)]
pub mod tests;
