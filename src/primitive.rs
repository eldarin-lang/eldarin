//! The operations a program can't define for itself.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Primitive {
    Pair,
    Split,
    Run,
    Ask,
    Parse,
}

impl Primitive {
    /// Every primitive and the name programs call it by.
    pub const ALL: [(&str, Self); 5] = [
        ("pair", Self::Pair),
        ("split", Self::Split),
        ("run", Self::Run),
        ("ask", Self::Ask),
        ("parse", Self::Parse),
    ];
}
