//! The main loop: hands a program's state to its own language, one line at a time.

use std::io::Write;

use crate::host::Host;
use crate::machine::{Machine, Outcome, primitives};
use crate::reader::read;
use crate::store::{Id, Res, Store};

/// A program between two lines, its source apart.
#[derive(Clone, Copy)]
pub struct State {
    pub language: Id,
    pub env: Id,
    /// What the program left to print at its end, newest first.
    pub output: Id,
}

impl State {
    /// Where a program starts when nothing came before it: the first language, and the primitives.
    pub fn first(store: &mut Store, host: &mut Host<impl Write>) -> Res<Self> {
        let env = primitives(store);
        let source = read(store, include_str!("first_language.lang"))?;
        let (code, _) = store.parts(source)?;
        let step = finish(Machine::evaluating(code, env), store, host)?;
        Ok(Self {
            language: store.list(&[step]),
            env,
            output: store.empty(),
        })
    }

    /// The value a snapshot keeps: the language and environment alone, with no output.
    pub fn to_saved(self, store: &mut Store) -> Id {
        let empty = store.empty();
        store.list(&[self.language, self.env, empty])
    }

    /// The state in a value that `to_saved` made, or in all but the source of a program's state.
    pub fn from_value(store: &Store, value: Id) -> Res<Self> {
        let (language, rest) = store.parts(value)?;
        let (env, rest) = store.parts(rest)?;
        let (output, _) = store.parts(rest)?;
        Ok(Self {
            language,
            env,
            output,
        })
    }

    /// Runs each line of `source` from here, and gives the state the last one leaves.
    pub fn run(self, store: &mut Store, host: &mut Host<impl Write>, source: Id) -> Res<Self> {
        let mut state = store.list(&[source, self.language, self.env, self.output]);
        loop {
            // A line may leave any value as the state, so its form is checked each time.
            let (source, rest) = store.parts(state)?;
            if store.split(source).is_none() {
                return Self::from_value(store, rest);
            }
            let (language, _) = store.parts(rest)?;
            let (step, _) = store.parts(language)?;
            state = finish(Machine::calling(step, state), store, host)?;
        }
    }
}

/// Runs a machine to its value, the host answering each request.
fn finish(mut machine: Machine, store: &mut Store, host: &mut Host<impl Write>) -> Res<Id> {
    loop {
        match machine.run(store)? {
            Outcome::Done(value) => return Ok(value),
            Outcome::Asked(request) => machine.answer(host.answer(store, request)?),
        }
    }
}
