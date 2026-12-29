//! Turns text into the values it writes: names, and lists in brackets.

use crate::store::{Id, Res, Store};

/// The list of everything `text` writes. A `;` starts a comment that runs to the end of its line.
pub fn read(store: &mut Store, text: &str) -> Res<Id> {
    let mut open: Vec<Vec<Id>> = vec![vec![]];
    for line in text.lines() {
        let code = line.split(';').next().unwrap_or_default();
        let spaced = code.replace('(', " ( ").replace(')', " ) ");
        for word in spaced.split_whitespace() {
            let item = match word {
                "(" => {
                    open.push(vec![]);
                    continue;
                }
                ")" => store.list(&open.pop().unwrap_or_default()),
                name => store.name(name),
            };
            open.last_mut().ok_or("too many )")?.push(item);
        }
    }
    match open.as_slice() {
        [items] => Ok(store.list(items)),
        _ => Err("missing )".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_back(text: &str) -> Res<String> {
        let mut store = Store::default();
        read(&mut store, text).map(|id| store.show(id))
    }

    #[test]
    fn reads_names_and_nested_lists() {
        assert_eq!(read_back("a(b (c))\n()"), Ok("(a (b (c)) ())".into()));
    }

    #[test]
    fn leaves_out_comments() {
        assert_eq!(read_back("a ; b (\nc"), Ok("(a c)".into()));
    }

    #[test]
    fn refuses_unbalanced_brackets() {
        assert_eq!(read_back("(a"), Err("missing )".into()));
        assert_eq!(read_back("a))"), Err("too many )".into()));
    }

    #[test]
    fn deep_nesting_does_not_overflow_the_stack() {
        let depth = 300_000;
        let deep = "(".repeat(depth) + &")".repeat(depth);
        assert_eq!(read_back(&deep), Ok(format!("({deep})")));
    }
}
