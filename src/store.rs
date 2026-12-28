//! Every value a program makes, in one append-only list.
//!
//! A node only points at older nodes, so no value holds itself, and equal values are one node.

use std::collections::HashMap;

use crate::primitive::Primitive;

/// A value: its node's place in the store.
pub type Id = usize;

/// A result, or the reason there is none.
pub type Res<T> = Result<T, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Function {
    pub param: Id,
    pub body: Id,
    pub env: Id,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Node {
    Name(String),
    Empty,
    Pair(Id, Id),
    Function(Function),
    /// A primitive and the arguments it has so far, newest first.
    Primitive(Primitive, Id),
    /// A stopped computation: what to do first, then the list of what was waiting for it.
    Stopped(Id, Id),
}

#[derive(Default)]
pub struct Store {
    nodes: Vec<Node>,
    index: HashMap<Node, Id>,
}

impl Store {
    pub fn add(&mut self, node: Node) -> Id {
        if let Some(&id) = self.index.get(&node) {
            return id;
        }
        let id = self.nodes.len();
        self.nodes.push(node.clone());
        self.index.insert(node, id);
        id
    }

    pub fn empty(&mut self) -> Id {
        self.add(Node::Empty)
    }

    pub fn name(&mut self, name: &str) -> Id {
        self.add(Node::Name(name.into()))
    }

    pub fn pair(&mut self, first: Id, second: Id) -> Id {
        self.add(Node::Pair(first, second))
    }

    pub fn list(&mut self, items: &[Id]) -> Id {
        let end = self.empty();
        items
            .iter()
            .rev()
            .fold(end, |rest, &item| self.pair(item, rest))
    }

    pub fn node(&self, id: Id) -> &Node {
        &self.nodes[id]
    }

    /// The two parts of a pair, or `None` for any other value.
    pub fn split(&self, id: Id) -> Option<(Id, Id)> {
        match self.nodes[id] {
            Node::Pair(first, second) => Some((first, second)),
            _ => None,
        }
    }

    /// The two parts of a value that has to be a pair.
    pub fn parts(&self, id: Id) -> Res<(Id, Id)> {
        self.split(id)
            .ok_or_else(|| format!("expected a list, got {}", self.show(id)))
    }

    /// The items of a list. Whatever ends it, `()` or not, is left out.
    pub fn items(&self, mut list: Id) -> Vec<Id> {
        let mut items = vec![];
        while let Some((item, rest)) = self.split(list) {
            items.push(item);
            list = rest;
        }
        items
    }

    pub fn is_name(&self, id: Id, name: &str) -> bool {
        matches!(&self.nodes[id], Node::Name(found) if found == name)
    }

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
                Node::Function(_) | Node::Primitive(..) | Node::Stopped(..) => {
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

    #[test]
    fn equal_values_are_one_node() {
        let mut store = Store::default();
        let cat = store.name("cat");
        let first = store.list(&[cat, cat]);
        let second = store.list(&[cat, cat]);
        assert_eq!(first, second);
    }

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
            Node::Function(Function {
                param: secret,
                body: secret,
                env: secret,
            }),
            Node::Primitive(Primitive::Pair, secret),
            Node::Stopped(end, secret),
        ] {
            let function = store.add(node);
            assert_eq!(store.show(function), "<function>");
        }
    }
}
