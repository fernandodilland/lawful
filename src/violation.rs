use crate::call::{Call, list};
use std::fmt;

/// What an iterator has to comply with.
///
/// All but the last three come from the documentation of [`std::iter`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Rule {
    /// [`size_hint`](Iterator::size_hint): the number of items left is within the bounds.
    SizeHint,
    /// [`ExactSizeIterator`]: `len` and both bounds of `size_hint` are the number of
    /// items left.
    ExactSize,
    /// The methods of [`Iterator`] do the same as calling `next` again and again, and
    /// leave the iterator at the same point.
    Forward,
    /// [`DoubleEndedIterator`]: from the back come the same items as from the front, in
    /// the opposite order, and none comes twice.
    Backward,
    /// [`FusedIterator`](std::iter::FusedIterator): once it ends, it has ended for good.
    Fused,
    /// No call panics.
    Panic,
    /// The closure given to [`Laws::of`](crate::Laws::of) always returns an iterator
    /// over the same items, and each item is equal to itself. Without this nothing can
    /// be checked. If the items cannot be compared, use [`by_key`](crate::by_key).
    Repeatable,
    /// The iterator ends, unless [`Laws::first`](crate::Laws::first) is used.
    Finite,
}

impl fmt::Display for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SizeHint => "the number of items left must be within `size_hint`",
            Self::ExactSize => "`len` and `size_hint` must be the exact number of items left",
            Self::Forward => "every method must do the same as repeated calls to `next`",
            Self::Backward => "both ends must give the same items, and each only once",
            Self::Fused => "a fused iterator that has ended must stay so",
            Self::Panic => "no call may panic",
            Self::Repeatable => "the closure must always give the same, comparable items",
            Self::Finite => "it must end, or be checked with `Laws::first`",
        })
    }
}

/// A rule that the iterator breaks, and the calls that show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub(crate) iterator: &'static str,
    pub(crate) items: String,
    pub(crate) rule: Rule,
    pub(crate) calls: Vec<Call>,
    pub(crate) expected: String,
    pub(crate) found: String,
}

impl Violation {
    /// The broken rule.
    #[must_use]
    pub fn rule(&self) -> Rule {
        self.rule
    }

    /// The calls made to a new iterator, such as `next, nth(2), size_hint`. The last
    /// one is where the difference is seen.
    #[must_use]
    pub fn calls(&self) -> String {
        list(&self.calls)
    }

    /// What the last call should have given.
    #[must_use]
    pub fn expected(&self) -> &str {
        &self.expected
    }

    /// What the last call gave.
    #[must_use]
    pub fn found(&self) -> &str {
        &self.found
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}: {}", self.iterator, self.rule)?;
        writeln!(f, "     items: {}", self.items)?;
        writeln!(f, "     calls: {}", self.calls())?;
        writeln!(f, "  expected: {}", self.expected)?;
        write!(f, "     found: {}", self.found)
    }
}

impl std::error::Error for Violation {}
