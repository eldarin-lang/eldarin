//! What each primitive does.

use super::{Focus, Frame, Machine, Stop};
use crate::primitive::Primitive;
use crate::store::{Id, Node, Store};

/// The environment that holds the primitives and nothing else.
pub fn primitives(store: &mut Store) -> Id {
    let entries = Primitive::ALL.map(|(name, value)| {
        let name = store.name(name);
        let value = primitive(store, value);
        store.pair(name, value)
    });
    store.list(&entries)
}

/// A primitive as a value, with no arguments yet.
pub(super) fn primitive(store: &mut Store, primitive: Primitive) -> Id {
    let none_yet = store.empty();
    store.add(Node::Primitive(primitive, none_yet))
}

impl Machine {
    /// Gives a primitive one more argument. It acts once it has all it takes, and until then the
    /// result is the primitive with its arguments so far.
    pub(super) fn apply(
        &mut self,
        store: &mut Store,
        primitive: Primitive,
        earlier: Id,
        argument: Id,
    ) -> Result<Focus, Stop> {
        let newest_first = store.pair(argument, earlier);
        let mut arguments = store.items(newest_first);
        arguments.reverse();
        let value = match (primitive, arguments.as_slice()) {
            (Primitive::Pair, &[first, second]) => store.pair(first, second),
            (Primitive::Split, &[value, other, function]) => match store.split(value) {
                None => other,
                Some((first, second)) => {
                    self.waiting
                        .extend([Frame::Give(second), Frame::Give(first)]);
                    function
                }
            },
            (Primitive::Run, &[budget, code, env]) => {
                return Ok(self.start_run(store, budget, code, env)?);
            }
            (Primitive::Parse, &[text]) => self.parse(store, text)?,
            (Primitive::Ask, &[request]) => return Err(Stop::Asked(request)),
            _ => store.add(Node::Primitive(primitive, newest_first)),
        };
        Ok(Focus::HandOn(value))
    }
}
