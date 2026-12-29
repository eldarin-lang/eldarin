//! Answers a program's requests: the only code that touches the world on a program's behalf.

use std::fs;
use std::io::Write;

use crate::reader::read;
use crate::store::{Id, Node, Res, Store};

pub struct Host<W> {
    readable: Vec<String>,
    out: W,
}

impl<W: Write> Host<W> {
    /// A host that prints to `out` and reads only the files `readable` names, each exactly as a
    /// program has to write it.
    pub fn new(readable: Vec<String>, out: W) -> Self {
        Self { readable, out }
    }

    /// The answer to a request, or why the program ends instead: it failed, or it asked for
    /// something the host doesn't do.
    pub fn answer(&mut self, store: &mut Store, request: Id) -> Res<Id> {
        let (what, rest) = store.parts(request)?;
        let (argument, _) = store.parts(rest)?;
        if store.is_name(what, "print-text") {
            let text = text(store, argument)?;
            return self.print(store, &text);
        }
        let argument = store.show(argument);
        if store.is_name(what, "error") {
            return Err(argument);
        }
        if store.is_name(what, "print") {
            return self.print(store, &(argument + "\n"));
        }
        let found = if store.is_name(what, "read-text") {
            self.file(&argument).map(|text| characters(store, &text))
        } else if store.is_name(what, "read-code") {
            self.file(&argument)
                .and_then(|text| read(store, &text).map_err(|_| "bad-code"))
        } else {
            return Err(format!("host refused: {}", store.show(request)));
        };
        let answer = match found {
            Ok(value) => [store.name("ok"), value],
            Err(reason) => [store.name("error"), store.name(reason)],
        };
        Ok(store.list(&answer))
    }

    /// Prints `text` at once, even when it doesn't end its line.
    fn print(&mut self, store: &mut Store, text: &str) -> Res<Id> {
        write!(self.out, "{text}")
            .and_then(|()| self.out.flush())
            .map_err(|e| format!("can't print: {e}"))?;
        Ok(store.empty())
    }

    fn file(&self, path: &str) -> Result<String, &'static str> {
        if !self.readable.iter().any(|allowed| allowed == path) {
            return Err("refused");
        }
        fs::read_to_string(path).map_err(|_| "unreadable")
    }
}

/// Text as a program holds it: the list of its characters' numbers.
fn characters(store: &mut Store, text: &str) -> Id {
    let characters: Vec<Id> = text
        .chars()
        .map(|character| store.name(&u32::from(character).to_string()))
        .collect();
    store.list(&characters)
}

/// The text a program holds as `characters`.
fn text(store: &Store, mut characters: Id) -> Res<String> {
    let mut text = String::new();
    while let Some((character, rest)) = store.split(characters) {
        let shown = store.show(character);
        let number = shown.parse().ok().and_then(char::from_u32);
        text.push(number.ok_or_else(|| format!("not a character: {shown}"))?);
        characters = rest;
    }
    match store.node(characters) {
        Node::Empty => Ok(text),
        _ => Err(format!("not text: {}", store.show(characters))),
    }
}

#[cfg(test)]
mod tests {
    use std::io::LineWriter;

    use super::*;

    const NOTES: &str = "tests/fixtures/notes.txt";

    /// The host's answer to a request, as text, and what it printed.
    fn answered(request: &str, readable: &[&str]) -> (Res<String>, String) {
        let mut store = Store::default();
        let source = read(&mut store, request).unwrap();
        let request = store.parts(source).unwrap().0;
        let mut out = vec![];
        let readable = readable.iter().map(ToString::to_string).collect();
        let answer = Host::new(readable, &mut out).answer(&mut store, request);
        (
            answer.map(|id| store.show(id)),
            String::from_utf8(out).unwrap(),
        )
    }

    #[test]
    fn prints_and_answers_with_nothing() {
        assert_eq!(
            answered("(print (hello world))", &[]),
            (Ok("()".into()), "(hello world)\n".into())
        );
    }

    #[test]
    fn prints_text_with_nothing_added() {
        assert_eq!(
            answered("(print-text (104 105 32 40 41 10 128578))", &[]),
            (Ok("()".into()), "hi ()\n\u{1F642}".into())
        );
        assert_eq!(
            answered("(print-text ())", &[]),
            (Ok("()".into()), String::new())
        );
    }

    #[test]
    fn prints_at_once_text_that_does_not_end_its_line() {
        let mut store = Store::default();
        let source = read(&mut store, "(print-text (104 105))").unwrap();
        let request = store.parts(source).unwrap().0;
        // Like standard output, it holds back an unfinished line until it's told to print.
        let mut host = Host::new(vec![], LineWriter::new(vec![]));
        host.answer(&mut store, request).unwrap();
        assert_eq!(host.out.get_ref(), b"hi");
    }

    #[test]
    fn prints_none_of_what_is_not_text() {
        for (text, reason) in [
            ("(104 i)", "not a character: i"),
            ("(104 ())", "not a character: ()"),
            // Half of a pair that stands for one character in UTF-16, and none by itself.
            ("(104 55357)", "not a character: 55357"),
            ("hi", "not text: hi"),
        ] {
            assert_eq!(
                answered(&format!("(print-text {text})"), &[]),
                (Err(reason.into()), String::new())
            );
        }
    }

    #[test]
    fn reads_only_the_files_it_was_given() {
        let request = format!("(read-text {NOTES})");
        let refused = Ok("(error refused)".to_string());
        assert_eq!(answered(&request, &[]).0, refused);
        assert_eq!(answered(&request, &[&format!("./{NOTES}")]).0, refused);
    }

    #[test]
    fn reads_a_file_as_characters_or_as_code() {
        assert_eq!(
            answered(&format!("(read-text {NOTES})"), &[NOTES]).0,
            Ok("(ok (104 105 32 40 116 104 101 114 101 41 10))".into())
        );
        assert_eq!(
            answered(&format!("(read-code {NOTES})"), &[NOTES]).0,
            Ok("(ok (hi (there)))".into())
        );
    }

    #[test]
    fn says_when_a_file_it_may_read_is_missing_or_is_not_code() {
        assert_eq!(
            answered("(read-text no-such-file)", &["no-such-file"]).0,
            Ok("(error unreadable)".into())
        );
        let unbalanced = "tests/fixtures/unbalanced.lang";
        assert_eq!(
            answered(&format!("(read-code {unbalanced})"), &[unbalanced]).0,
            Ok("(error bad-code)".into())
        );
    }

    #[test]
    fn ends_the_program_on_a_failure_or_an_unknown_request() {
        assert_eq!(answered("(error oops)", &[]).0, Err("oops".into()));
        assert_eq!(
            answered("(launch missiles)", &[]).0,
            Err("host refused: (launch missiles)".into())
        );
    }
}
