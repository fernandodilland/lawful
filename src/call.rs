//! The methods that are called on the iterator.
use std::fmt;

/// One call. In those that take a closure, the number is the call of the closure that
/// makes the method stop, counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Call {
    Next,
    Nth(usize),
    Find(usize),
    Position(usize),
    Any(usize),
    All(usize),
    NextBack,
    NthBack(usize),
    Rfind(usize),
    SizeHint,
    Len,
    Count,
    Last,
    Fold,
    ForEach,
    Reduce,
    Collect,
    Rfold,
}

/// The end of the iterator that a call takes items from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Front,
    Back,
}

impl Call {
    /// The calls that consume the iterator.
    pub(crate) const LAST: [Self; 7] = [
        Self::Count,
        Self::Last,
        Self::Fold,
        Self::ForEach,
        Self::Reduce,
        Self::Collect,
        Self::Rfold,
    ];

    /// The calls that take some items.
    pub(crate) const MOVES: [Self; 9] = [
        Self::Next,
        Self::Nth(0),
        Self::Find(1),
        Self::Position(1),
        Self::Any(1),
        Self::All(1),
        Self::NextBack,
        Self::NthBack(0),
        Self::Rfind(1),
    ];

    pub(crate) fn side(self) -> Side {
        match self {
            Self::NextBack | Self::NthBack(_) | Self::Rfind(_) | Self::Rfold => Side::Back,
            _ => Side::Front,
        }
    }

    /// How many items it asks for, or `None` if it consumes the iterator.
    pub(crate) fn wanted(self) -> Option<usize> {
        match self {
            Self::Next | Self::NextBack => Some(1),
            Self::Nth(n) | Self::NthBack(n) => Some(n.saturating_add(1)),
            Self::Find(n) | Self::Position(n) | Self::Any(n) | Self::All(n) | Self::Rfind(n) => {
                Some(n)
            }
            Self::SizeHint | Self::Len => Some(0),
            _ => None,
        }
    }

    /// The same method, asking for another number of items, at least one.
    pub(crate) fn with_wanted(self, wanted: usize) -> Self {
        match self {
            Self::Nth(_) => Self::Nth(wanted - 1),
            Self::NthBack(_) => Self::NthBack(wanted - 1),
            Self::Find(_) => Self::Find(wanted),
            Self::Position(_) => Self::Position(wanted),
            Self::Any(_) => Self::Any(wanted),
            Self::All(_) => Self::All(wanted),
            Self::Rfind(_) => Self::Rfind(wanted),
            other => other,
        }
    }

    /// The calls worth making when there are `left` items, the simplest first.
    pub(crate) fn candidates(left: usize, back: bool) -> Vec<Self> {
        let mut near = vec![1, 2, left, left + 1];
        let mut far = vec![1, 2, 3, left / 2, left.saturating_sub(1)];
        far.extend([left, left + 1, left + 2]);
        for wanted in [&mut near, &mut far] {
            wanted.retain(|n| *n > 0);
            wanted.sort_unstable();
            wanted.dedup();
        }
        let mut calls = vec![Self::Next];
        if back {
            calls.push(Self::NextBack);
        }
        let mut add = |method: Self, wanted: &[usize]| {
            calls.extend(wanted.iter().map(|n| method.with_wanted(*n)));
        };
        add(Self::Nth(0), &far);
        for method in [Self::Find(1), Self::Position(1), Self::Any(1), Self::All(1)] {
            add(method, &near);
        }
        if back {
            add(Self::NthBack(0), &far);
            add(Self::Rfind(1), &near);
        }
        // Adding this to a position overflows.
        calls.push(Self::Nth(usize::MAX));
        if back {
            calls.push(Self::NthBack(usize::MAX));
        }
        calls
    }
}

impl fmt::Display for Call {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Next => f.write_str("next"),
            Self::Nth(usize::MAX) => f.write_str("nth(usize::MAX)"),
            Self::Nth(n) => write!(f, "nth({n})"),
            Self::Find(n) => write!(f, "find(true on call {n})"),
            Self::Position(n) => write!(f, "position(true on call {n})"),
            Self::Any(n) => write!(f, "any(true on call {n})"),
            Self::All(n) => write!(f, "all(false on call {n})"),
            Self::NextBack => f.write_str("next_back"),
            Self::NthBack(usize::MAX) => f.write_str("nth_back(usize::MAX)"),
            Self::NthBack(n) => write!(f, "nth_back({n})"),
            Self::Rfind(n) => write!(f, "rfind(true on call {n})"),
            Self::SizeHint => f.write_str("size_hint"),
            Self::Len => f.write_str("len"),
            Self::Count => f.write_str("count"),
            Self::Last => f.write_str("last"),
            Self::Fold => f.write_str("fold"),
            Self::ForEach => f.write_str("for_each"),
            Self::Reduce => f.write_str("reduce"),
            Self::Collect => f.write_str("collect"),
            Self::Rfold => f.write_str("rfold"),
        }
    }
}

/// Writes the calls in order, and the repeated ones as `next ×3`.
pub(crate) fn list(calls: &[Call]) -> String {
    let groups = calls.chunk_by(PartialEq::eq).map(|same| match same.len() {
        1 => same[0].to_string(),
        n => format!("{} ×{n}", same[0]),
    });
    groups.collect::<Vec<_>>().join(", ")
}
