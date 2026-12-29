//! The four operations a program can't define for itself.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Primitive {
    Pair,
    Split,
    Run,
    Ask,
}

impl Primitive {
    /// Every primitive and the name programs call it by, each at the index its discriminant gives.
    pub const ALL: [(&str, Self); 4] = [
        ("pair", Self::Pair),
        ("split", Self::Split),
        ("run", Self::Run),
        ("ask", Self::Ask),
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_is_listed_at_its_discriminant() {
        for (index, (_, primitive)) in Primitive::ALL.into_iter().enumerate() {
            assert_eq!(primitive as usize, index);
        }
    }
}
