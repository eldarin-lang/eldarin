//! Every value a program makes, in one append-only list.
//!
//! A node only points at older nodes, so no value holds itself, and equal values are one node.

mod show;
mod text;

use std::collections::HashMap;

use crate::primitive::Primitive;

/// A value: its node's place in the store.
pub type Id = usize;

/// A result, or the reason there is none.
pub type Res<T> = Result<T, String>;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Node {
    Name(String),
    Empty,
    Pair(Id, Id),
    Function {
        param: Id,
        body: Id,
        env: Id,
    },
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
            .ok_or_else(|| format!("expected a list, got {}", self.brief(id)))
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
}
