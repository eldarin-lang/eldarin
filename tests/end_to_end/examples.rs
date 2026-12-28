//! Each program in `examples/` prints what the file of its name in `examples/expected/` holds.

use std::fs;
use std::path::Path;

use crate::support::{Run, eldarin};

#[test]
fn each_prints_what_is_expected() {
    let mut ran = 0;
    for entry in fs::read_dir("examples").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "lang") {
            continue;
        }
        let name = path.file_stem().unwrap();
        let expected = Path::new("examples/expected")
            .join(name)
            .with_extension("txt");
        let expected =
            fs::read_to_string(&expected).unwrap_or_else(|e| panic!("{}: {e}", expected.display()));
        let path = path.to_str().unwrap();
        assert_eq!(eldarin([path]), Run::printed(&expected), "{path}");
        ran += 1;
    }
    let expected = fs::read_dir("examples/expected").unwrap().count();
    assert_eq!(ran, expected, "an expected output has no example");
}
