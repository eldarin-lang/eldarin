//! Answers a program's requests: the only code that touches the world on a program's behalf.

use std::fs;
use std::io::Write;

use crate::reader::read;
use crate::store::{Id, Res, Store};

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
        let argument = store.show(argument);
        if store.is_name(what, "error") {
            return Err(argument);
        }
        if store.is_name(what, "print") {
            writeln!(self.out, "{argument}").map_err(|e| format!("can't print: {e}"))?;
            return Ok(store.empty());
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

    fn file(&self, path: &str) -> Result<String, &'static str> {
        if !self.readable.iter().any(|allowed| allowed == path) {
            return Err("refused");
        }
        fs::read_to_string(path).map_err(|_| "unreadable")
    }
}

fn characters(store: &mut Store, text: &str) -> Id {
    let characters: Vec<Id> = text
        .chars()
        .map(|character| store.name(character.encode_utf8(&mut [0; 4])))
        .collect();
    store.list(&characters)
}

#[cfg(test)]
mod tests {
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
            Ok("(ok (h i   ( t h e r e ) \n))".into())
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
