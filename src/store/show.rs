//! Values as text.

use super::{Id, Node, Store};

/// The most bytes of a value that `Store::brief` writes.
const BRIEF: usize = 200;

impl Store {
    /// A value as text. Every kind of function shows as `<function>`, so none can be looked into.
    pub fn show(&self, id: Id) -> String {
        self.show_up_to(usize::MAX, id)
    }

    /// A value as text, cut short if it's long, so it's safe for any value: one with shared parts
    /// can be far longer written out than the steps it took to make.
    pub fn brief(&self, id: Id) -> String {
        self.show_up_to(BRIEF, id)
    }

    fn show_up_to(&self, limit: usize, id: Id) -> String {
        // What's left to write, and whether it's the rest of a list. It's kept as data, not by
        // recursion, so depth can't overflow the stack.
        let mut left = vec![(id, false)];
        let mut text = String::new();
        while text.len() <= limit
            && let Some((id, is_rest)) = left.pop()
        {
            let whole = match &self.nodes[id] {
                Node::Pair(first, rest) => {
                    text += if is_rest { " " } else { "(" };
                    left.extend([(*rest, true), (*first, false)]);
                    continue;
                }
                Node::Empty if is_rest => {
                    text += ")";
                    continue;
                }
                Node::Empty => "()",
                Node::Name(name) => name,
                Node::Function { .. } | Node::Primitive(..) | Node::Stopped(..) => "<function>",
            };
            // One byte past the limit is enough of a long name to show that it was cut.
            let end = whole.ceil_char_boundary(limit.saturating_add(1));
            let (before, after) = if is_rest { (" . ", ")") } else { ("", "") };
            text.extend([before, &whole[..end], after]);
        }
        if text.len() > limit {
            text.truncate(text.floor_char_boundary(limit));
            text += "...";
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
    fn brief_cuts_a_long_value_short() {
        let mut store = Store::default();
        let name = store.name("\u{E9}");
        assert_eq!(store.brief(name), "\u{E9}");
        let long_name = store.name(&"\u{E9}".repeat(BRIEF));
        let mut shared = name;
        for _ in 0..100 {
            shared = store.pair(shared, shared);
        }
        for long in [long_name, shared] {
            let brief = store.brief(long);
            assert!(brief.ends_with("..."), "{brief}");
            assert!(brief.len() <= BRIEF + "...".len(), "{brief}");
        }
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
