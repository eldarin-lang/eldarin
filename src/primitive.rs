//! The five operations a program can't define for itself.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Primitive {
    Pair,
    Split,
    Same,
    Run,
    Ask,
}

impl Primitive {
    /// Every primitive, each at the index its discriminant gives.
    pub const ALL: [Self; 5] = [Self::Pair, Self::Split, Self::Same, Self::Run, Self::Ask];

    /// The name a program calls it by.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pair => "pair",
            Self::Split => "split",
            Self::Same => "same",
            Self::Run => "run",
            Self::Ask => "ask",
        }
    }

    /// How many arguments it waits for before it acts.
    pub const fn arity(self) -> usize {
        match self {
            Self::Pair => 2,
            Self::Split | Self::Run => 3,
            Self::Same => 4,
            Self::Ask => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_is_listed_at_its_discriminant() {
        for (index, primitive) in Primitive::ALL.into_iter().enumerate() {
            assert_eq!(primitive as usize, index);
        }
    }
}
