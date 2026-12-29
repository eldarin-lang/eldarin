//! Answers a program's requests: the only code that touches the world on a program's behalf.

use std::fs;
use std::io::Write;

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
        if store.is_name(what, "print-text") {
            let (mut text, mut left) = (String::new(), argument);
            while let Some((character, after)) = store.next_character(left)? {
                text.push(character);
                left = after;
            }
            return self.print(store, &text);
        }
        if store.is_name(what, "error") {
            return Err(store.brief(argument));
        }
        if store.is_name(what, "print") {
            return self.print(store, &(store.show(argument) + "\n"));
        }
        if store.is_name(what, "read-text") {
            let answer = match self.file(store, argument) {
                Ok(text) => [store.name("ok"), store.text(&text)],
                Err(reason) => [store.name("error"), store.name(reason)],
            };
            return Ok(store.list(&answer));
        }
        Err(format!("host refused: {}", store.brief(request)))
    }

    /// Prints `text` at once, even when it doesn't end its line.
    fn print(&mut self, store: &mut Store, text: &str) -> Res<Id> {
        write!(self.out, "{text}")
            .and_then(|()| self.out.flush())
            .map_err(|e| format!("can't print: {e}"))?;
        Ok(store.empty())
    }

    fn file(&self, store: &Store, name: Id) -> Result<String, &'static str> {
        let is_named = |path: &&String| store.is_name(name, path);
        let path = self.readable.iter().find(is_named).ok_or("refused")?;
        fs::read_to_string(path).map_err(|_| "unreadable")
    }
}

#[cfg(test)]
mod tests {
    use std::io::LineWriter;

    use super::*;
    use crate::machine::tests::read;

    const NOTES: &str = "tests/fixtures/notes.txt";

    /// The host's answer to a request, as text, and what it printed.
    fn answered(request: &str, readable: &[&str]) -> (Res<String>, String) {
        let mut store = Store::default();
        let request = read(&mut store, request);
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
        let request = read(&mut store, "(print-text (104 105))");
        // Like standard output, it holds back an unfinished line until it's told to print.
        let mut host = Host::new(vec![], LineWriter::new(vec![]));
        host.answer(&mut store, request).unwrap();
        assert_eq!(host.out.get_ref(), b"hi");
    }

    #[test]
    fn prints_none_of_what_is_not_all_text() {
        assert_eq!(
            answered("(print-text (104 i))", &[]),
            (Err("not text".into()), String::new())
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
    fn reads_a_file_as_text() {
        assert_eq!(
            answered(&format!("(read-text {NOTES})"), &[NOTES]).0,
            Ok("(ok (104 105 32 40 116 104 101 114 101 41 10))".into())
        );
    }

    #[test]
    fn says_when_a_file_it_may_read_is_missing() {
        assert_eq!(
            answered("(read-text no-such-file)", &["no-such-file"]).0,
            Ok("(error unreadable)".into())
        );
    }

    #[test]
    fn ends_the_program_on_a_failure_or_an_unknown_request() {
        assert_eq!(answered("(error oops)", &[]).0, Err("oops".into()));
        let long = "a".repeat(1000);
        for request in [format!("(error {long})"), format!("(launch {long})")] {
            let reason = answered(&request, &[]).0.unwrap_err();
            assert!(reason.ends_with("..."), "{reason}");
        }
        assert_eq!(
            answered("(launch missiles)", &[]).0,
            Err("host refused: (launch missiles)".into())
        );
    }
}
