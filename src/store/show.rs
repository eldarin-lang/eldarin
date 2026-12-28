//! Values as text.

use super::{Id, Node, Store};

impl Store {
    /// A value as text. Every kind of function shows as `<function>`, so none can be looked into.
    pub fn show(&self, id: Id) -> String {
        enum Part {
            Text(&'static str),
            Value(Id),
        }
        // A list of what's left to write, not recursion, so depth can't overflow the stack.
        let mut left = vec![Part::Value(id)];
        let mut text = String::new();
        while let Some(part) = left.pop() {
            let id = match part {
                Part::Text(fixed) => {
                    text.push_str(fixed);
                    continue;
                }
                Part::Value(id) => id,
            };
            match &self.nodes[id] {
                Node::Name(name) => text.push_str(name),
                Node::Empty => text.push_str("()"),
                Node::Pair(..) => {
                    let mut parts = vec![Part::Text("(")];
                    let mut list = id;
                    while let Some((item, rest)) = self.split(list) {
                        if list != id {
                            parts.push(Part::Text(" "));
                        }
                        parts.push(Part::Value(item));
                        list = rest;
                    }
                    if self.nodes[list] != Node::Empty {
                        parts.extend([Part::Text(" . "), Part::Value(list)]);
                    }
                    parts.push(Part::Text(")"));
                    left.extend(parts.into_iter().rev());
                }
                Node::Function { .. } | Node::Primitive(..) | Node::Stopped(..) => {
                    text.push_str("<function>");
                }
            }
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitive::Primitive;

    #[test]
    fn shows_lists_and_what_ends_an_improper_one() {
        let mut store = Store::default();
        let (a, b) = (store.name("a"), store.name("b"));
        let inner = store.pair(a, b);
        let end = store.empty();
        let list = store.list(&[a, inner, end]);
        assert_eq!(store.show(list), "(a (a . b) ())");
    }

    #[test]
    fn shows_no_part_of_a_function() {
        let mut store = Store::default();
        let secret = store.name("secret");
        let end = store.empty();
        for node in [
            Node::Function {
                param: secret,
                body: secret,
                env: secret,
            },
            Node::Primitive(Primitive::Pair, secret),
            Node::Stopped(end, secret),
        ] {
            let function = store.add(node);
            assert_eq!(store.show(function), "<function>");
        }
    }
}
