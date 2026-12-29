//! Turns text into the values it writes, as docs/spec.md says under `parse`.

use super::{Machine, Stop};
use crate::store::{Id, Store};

impl Machine {
    /// The first item `text` writes, paired with the text after it, or `()` when no item is left.
    pub(super) fn parse(&mut self, store: &mut Store, mut text: Id) -> Result<Id, Stop> {
        // The lists not closed yet, innermost last, kept here so depth can't overflow the stack.
        let mut open: Vec<Vec<Id>> = vec![];
        while let Some((character, after)) = store.next_character(text)? {
            self.take_step()?;
            text = after;
            let item = match character {
                '(' => {
                    open.push(vec![]);
                    continue;
                }
                ')' => {
                    let items = open.pop().ok_or_else(|| "too many )".to_string())?;
                    store.list(&items)
                }
                ';' => {
                    self.take_while(store, &mut text, |character| character != '\n')?;
                    continue;
                }
                space if space.is_whitespace() => continue,
                first => {
                    let rest = self.take_while(store, &mut text, |character| {
                        !character.is_whitespace() && !"();".contains(character)
                    })?;
                    store.name(&format!("{first}{rest}"))
                }
            };
            match open.last_mut() {
                Some(list) => list.push(item),
                None => return Ok(store.pair(item, text)),
            }
        }
        if open.is_empty() {
            Ok(store.empty())
        } else {
            Err("missing )".to_string().into())
        }
    }

    /// Takes the characters `text` starts with, for as long as each `belongs`.
    fn take_while(
        &mut self,
        store: &Store,
        text: &mut Id,
        belongs: impl Fn(char) -> bool,
    ) -> Result<String, Stop> {
        let mut taken = String::new();
        while let Some((character, after)) = store.next_character(*text)?
            && belongs(character)
        {
            self.take_step()?;
            taken.push(character);
            *text = after;
        }
        Ok(taken)
    }
}
