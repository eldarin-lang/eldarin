//! The four evaluation rules, as docs/spec.md numbers them.

use super::{Focus, Frame, Machine, Stop};
use crate::store::{Id, Node, Res, Store};

impl Machine {
    /// Takes one step into `code`.
    pub(super) fn evaluate(&mut self, store: &mut Store, code: Id, env: Id) -> Res<Focus> {
        let value = match *store.node(code) {
            Node::Name(_) => look_up(store, code, env)?,
            Node::Pair(head, rest) if store.is_name(head, "quote") => store.parts(rest)?.0,
            Node::Pair(head, rest) if store.is_name(head, "fn") => {
                let (param, rest) = store.parts(rest)?;
                let (body, _) = store.parts(rest)?;
                store.add(Node::Function { param, body, env })
            }
            Node::Pair(head, rest) => {
                self.waiting.push(Frame::Arguments { rest, env });
                return Ok(Focus::Evaluate { code: head, env });
            }
            _ => code,
        };
        Ok(Focus::HandOn(value))
    }

    /// Gives a value to the frame that was waiting for it.
    pub(super) fn hand_on(
        &mut self,
        store: &mut Store,
        value: Id,
        frame: Frame,
    ) -> Result<Focus, Stop> {
        match frame {
            Frame::Run { held } => Ok(self.finish_run(store, held, value)),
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
            Frame::Kept(frames) => {
                self.take_kept(store, frames)?;
                Ok(Focus::HandOn(value))
            }
            Frame::Call(function) => self.call(store, function, value),
            Frame::Give(argument) => self.call(store, value, argument),
        }
    }

    fn call(&mut self, store: &mut Store, function: Id, argument: Id) -> Result<Focus, Stop> {
        match *store.node(function) {
            Node::Function { param, body, env } => {
                let entry = store.pair(param, argument);
                let env = store.pair(entry, env);
                Ok(Focus::Evaluate { code: body, env })
            }
            Node::Primitive(primitive, earlier) => self.apply(store, primitive, earlier, argument),
            Node::Stopped(first, waiting) => Ok(self.resume(store, first, waiting, argument)?),
            _ => Err(format!("not a function: {}", store.brief(function)).into()),
        }
    }
}

fn look_up(store: &Store, name: Id, mut env: Id) -> Res<Id> {
    while let Some((entry, older)) = store.split(env) {
        let (key, value) = store.parts(entry)?;
        if key == name {
            return Ok(value);
        }
        env = older;
    }
    Err(format!("unknown name: {}", store.brief(name)))
}
