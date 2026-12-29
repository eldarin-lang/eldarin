//! The main loop: hands a program's state to its own language, one line at a time.

use std::io::Write;

use crate::host::Host;
use crate::machine::{Machine, Outcome, primitives};
use crate::reader::read;
use crate::store::{Id, Res, Store};

/// Runs each line of `source`, and gives what the program left to print at its end, newest first.
pub fn run(store: &mut Store, host: &mut Host<impl Write>, source: Id) -> Res<Id> {
    let mut state = first_state(store, host, source)?;
    loop {
        // A line may leave any value as the state, so its form is checked each time.
        let (source, rest) = store.parts(state)?;
        let (language, rest) = store.parts(rest)?;
        if store.split(source).is_none() {
            let (_, rest) = store.parts(rest)?;
            let (output, _) = store.parts(rest)?;
            return Ok(output);
        }
        let (step, _) = store.parts(language)?;
        state = finish(Machine::calling(step, state), store, host)?;
    }
}

/// The source, the first language, the primitives, and no output.
fn first_state(store: &mut Store, host: &mut Host<impl Write>, source: Id) -> Res<Id> {
    let env = primitives(store);
    let first_language = read(store, include_str!("first_language.lang"))?;
    let (code, _) = store.parts(first_language)?;
    let step = finish(Machine::evaluating(code, env), store, host)?;
    let language = store.list(&[step]);
    let output = store.empty();
    Ok(store.list(&[source, language, env, output]))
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
