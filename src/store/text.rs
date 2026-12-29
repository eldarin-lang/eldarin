//! Text as a program holds it: a list of names, each the number of a character.

use super::{Id, Node, Res, Store};

impl Store {
    pub fn text(&mut self, text: &str) -> Id {
        let characters: Vec<Id> = text
            .chars()
            .map(|character| self.name(&number(character)))
            .collect();
        self.list(&characters)
    }

    /// The first character of a value that has to be text, and the text after it, or `None` at
    /// its end.
    pub fn next_character(&self, text: Id) -> Res<Option<(char, Id)>> {
        match *self.node(text) {
            Node::Empty => Ok(None),
            Node::Pair(first, after) if let Some(character) = self.character(first) => {
                Ok(Some((character, after)))
            }
            // The value isn't in the message: writing out one with shared parts could take forever.
            _ => Err("not text".into()),
        }
    }

    fn character(&self, id: Id) -> Option<char> {
        let Node::Name(name) = self.node(id) else {
            return None;
        };
        let character = name.parse().ok().and_then(char::from_u32)?;
        // Only one name is each character, so `0123` can't pass for `123`.
        (number(character) == *name).then_some(character)
    }
}

fn number(character: char) -> String {
    u32::from(character).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_gives_back_its_characters() {
        let mut store = Store::default();
        let mut left = store.text("a \n\u{1F642}");
        let mut characters = String::new();
        while let Some((character, after)) = store.next_character(left).unwrap() {
            characters.push(character);
            left = after;
        }
        assert_eq!(characters, "a \n\u{1F642}");
    }

    #[test]
    fn only_a_list_of_character_numbers_is_text() {
        let mut store = Store::default();
        let refused = Err("not text".to_string());
        // 55357 is half of a pair that stands for one character in UTF-16, and none by itself.
        for name in ["i", "55357", "097", "+97"] {
            let name = store.name(name);
            assert_eq!(store.next_character(name), refused);
            let list = store.list(&[name]);
            assert_eq!(store.next_character(list), refused);
        }
        let empty = store.empty();
        let list = store.list(&[empty]);
        assert_eq!(store.next_character(list), refused);
    }

    #[test]
    fn a_value_too_long_to_write_out_is_refused_at_once() {
        let mut store = Store::default();
        let mut value = store.empty();
        for _ in 0..100 {
            value = store.pair(value, value);
        }
        assert_eq!(store.next_character(value), Err("not text".into()));
    }
}
