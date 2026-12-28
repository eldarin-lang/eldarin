//! Writes a value as text and reads it back, in the format docs/spec.md gives.

use crate::primitive::Primitive;
use crate::store::{Function, Id, Node, Res, Store};

/// Every node `root` reaches, one a line, each pointing only at earlier lines. `root` is the last.
pub fn save(store: &Store, root: Id) -> String {
    let mut reached = vec![false; root + 1];
    reached[root] = true;
    // A node points only at older ones, so one pass from the newest finds them all.
    for id in (0..=root).rev() {
        if reached[id] {
            for part in points_at(store.node(id)) {
                reached[part] = true;
            }
        }
    }
    let mut text = String::new();
    let mut line_of = vec![0; root + 1];
    let ids = (0..=root).filter(|&id| reached[id]);
    for (line, id) in ids.enumerate() {
        line_of[id] = line;
        text += &written(store.node(id), &line_of);
        text.push('\n');
    }
    text
}

/// The value a snapshot holds. Refuses one that isn't well formed, but can't tell who made it.
pub fn load(store: &mut Store, text: &str) -> Res<Id> {
    let mut ids = vec![];
    for (index, line) in text.lines().enumerate() {
        let node = node(line, &ids).ok_or_else(|| format!("bad snapshot, line {}", index + 1))?;
        ids.push(store.add(node));
    }
    ids.last().copied().ok_or_else(|| "empty snapshot".into())
}

fn points_at(node: &Node) -> Vec<Id> {
    match *node {
        Node::Name(_) | Node::Empty => vec![],
        Node::Pair(a, b) | Node::Stopped(a, b) => vec![a, b],
        Node::Function(Function { param, body, env }) => vec![param, body, env],
        Node::Primitive(_, arguments) => vec![arguments],
    }
}

fn written(node: &Node, line_of: &[usize]) -> String {
    match *node {
        Node::Name(ref name) => {
            let codes: Vec<String> = name.chars().map(|c| u32::from(c).to_string()).collect();
            format!("name {}", codes.join(","))
        }
        Node::Empty => "empty".into(),
        Node::Pair(a, b) => format!("pair {} {}", line_of[a], line_of[b]),
        Node::Function(Function { param, body, env }) => {
            format!("fn {} {} {}", line_of[param], line_of[body], line_of[env])
        }
        Node::Stopped(a, b) => format!("rest {} {}", line_of[a], line_of[b]),
        Node::Primitive(primitive, arguments) => {
            format!("prim {} {}", primitive as usize, line_of[arguments])
        }
    }
}

/// The node a line writes, or `None` for a line `written` wouldn't write. `earlier` holds the
/// value of each line before it, the only ones it may point at.
fn node(line: &str, earlier: &[Id]) -> Option<Node> {
    let at = |word: &str| earlier.get(word.parse::<usize>().ok()?).copied();
    let words: Vec<&str> = line.split(' ').collect();
    Some(match words[..] {
        ["name", codes] => Node::Name(
            codes
                .split(',')
                .map(|code| char::from_u32(code.parse().ok()?))
                .collect::<Option<_>>()?,
        ),
        ["empty"] => Node::Empty,
        ["pair", a, b] => Node::Pair(at(a)?, at(b)?),
        ["fn", param, body, env] => Node::Function(Function {
            param: at(param)?,
            body: at(body)?,
            env: at(env)?,
        }),
        ["rest", a, b] => Node::Stopped(at(a)?, at(b)?),
        ["prim", index, arguments] => {
            let index: usize = index.parse().ok()?;
            Node::Primitive(*Primitive::ALL.get(index)?, at(arguments)?)
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_value_comes_back_as_it_was() {
        let mut store = Store::default();
        let (name, empty) = (store.name("naïve;("), store.empty());
        let pair = store.pair(name, empty);
        let function = store.add(Node::Function(Function {
            param: name,
            body: pair,
            env: empty,
        }));
        let primitive = store.add(Node::Primitive(Primitive::Ask, pair));
        let stopped = store.add(Node::Stopped(function, primitive));
        let text = save(&store, stopped);

        // The same store holds equal values as one node, so an equal value has the same id.
        assert_eq!(load(&mut store, &text), Ok(stopped));
        let mut other = Store::default();
        let loaded = load(&mut other, &text).unwrap();
        assert_eq!(save(&other, loaded), text);
    }

    #[test]
    fn leaves_out_what_the_value_does_not_reach() {
        let mut store = Store::default();
        store.name("unused");
        let kept = store.name("kept");
        assert_eq!(save(&store, kept), "name 107,101,112,116\n");
    }

    #[test]
    fn refuses_a_malformed_line_by_its_number() {
        for bad in [
            "pair 5 5",
            "pair 1 0", // a line can't point at itself
            "pair 0",
            "pair 0 0 0",
            "name x",
            "prim 5 0",
            "",
            "nonsense",
        ] {
            let text = format!("empty\n{bad}\n");
            let loaded = load(&mut Store::default(), &text);
            assert_eq!(loaded, Err("bad snapshot, line 2".into()), "{bad:?}");
        }
    }

    #[test]
    fn refuses_an_empty_one() {
        assert_eq!(
            load(&mut Store::default(), ""),
            Err("empty snapshot".into())
        );
    }
}
