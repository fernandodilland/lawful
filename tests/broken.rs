//! Iterators that are broken on purpose, one by one, in every way that is checked.
use lawful::{Laws, Rule, by_key};
use std::iter::FusedIterator;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bug {
    None,
    /// `size_hint` does not go down.
    SizeHintIsTheTotal,
    /// The upper bound is one less.
    SizeHintUpperIsLow,
    /// It subtracts one item too many when nothing is left.
    SizeHintOverflows,
    /// The bounds contain the number of items, but are not exact.
    SizeHintIsVague,
    LenIsTheTotal,
    NthSkipsOneLess,
    /// It returns the right item, but does not consume those before it.
    NthLeavesThePosition,
    /// Beyond the end it returns `None`, but consumes nothing.
    NthBeyondTheEndDoesNothing,
    NthOverflows,
    FindConsumesOneMore,
    FindStopsEarly,
    PositionIsFromTheStart,
    AnyConsumesAll,
    AllConsumesAll,
    AllIsInverted,
    CountIsTheTotal,
    LastIgnoresTheBack,
    LastOfTheEmptyIsSome,
    FoldIgnoresTheBack,
    FoldSkipsTheFirst,
    FoldSkipsTheLast,
    FoldNeverEnds,
    ForEachIsReversed,
    ReduceIgnoresTheLast,
    CollectIsTheWhole,
    /// Both ends give the item in the middle.
    EndsCross,
    NextBackIsTheFront,
    NthBackSkipsOneLess,
    NthBackIgnoresTheFront,
    RfindConsumesOneMore,
    RfoldIsNotReversed,
    ResumesAfterNone,
    /// Only the second call after the end returns an item.
    ResumesAfterNoneFromTheBack,
    /// It takes three calls to see it.
    NthIsWrongOnceBothEndsMove,
}

/// Goes over the items by hand, without using anything from `std::iter`.
#[derive(Debug, Clone)]
struct Slice {
    items: &'static [u8],
    front: usize,
    back: usize,
    ended: bool,
    bug: Bug,
}

const ITEMS: &[u8] = &[10, 20, 20, 30, 40];

fn broken(bug: Bug) -> impl Fn() -> Slice {
    move || Slice {
        items: ITEMS,
        front: 0,
        back: ITEMS.len(),
        ended: false,
        bug,
    }
}

impl Slice {
    fn is(&self, bug: Bug) -> bool {
        self.bug == bug
    }

    fn left(&self) -> &'static [u8] {
        self.items.get(self.front..self.back).unwrap_or_default()
    }

    fn finish(&mut self) {
        self.front = self.back;
    }
}

impl Iterator for Slice {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        let end = if self.is(Bug::EndsCross) {
            self.items.len().min(self.back + 1)
        } else {
            self.back
        };
        if self.front < end {
            self.front += 1;
            return Some(self.items[self.front - 1]);
        }
        if self.ended && self.is(Bug::ResumesAfterNone) {
            return Some(self.items[0]);
        }
        self.ended = true;
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.left().len();
        match self.bug {
            Bug::SizeHintIsTheTotal => (self.items.len(), Some(self.items.len())),
            Bug::SizeHintUpperIsLow => (0, Some(left.saturating_sub(1))),
            Bug::SizeHintOverflows => {
                assert!(left > 0, "attempt to subtract with overflow");
                (left, Some(left))
            }
            Bug::SizeHintIsVague => (left / 2, Some(left + 1)),
            _ => (left, Some(left)),
        }
    }

    fn nth(&mut self, n: usize) -> Option<u8> {
        let position = match self.bug {
            Bug::NthOverflows => self.front.wrapping_add(n),
            Bug::NthSkipsOneLess => self.front.saturating_add(n.saturating_sub(1)),
            Bug::NthIsWrongOnceBothEndsMove
                if n == 2 && self.front > 0 && self.back < self.items.len() =>
            {
                self.front
            }
            _ => self.front.saturating_add(n),
        };
        if position >= self.back {
            if !self.is(Bug::NthBeyondTheEndDoesNothing) {
                self.finish();
            }
            self.ended = true;
            return None;
        }
        if self.is(Bug::NthLeavesThePosition) {
            self.front += 1;
        } else {
            self.front = position + 1;
        }
        Some(self.items[position])
    }

    fn count(self) -> usize {
        if self.is(Bug::CountIsTheTotal) {
            return self.items.len();
        }
        self.left().len()
    }

    fn last(self) -> Option<u8> {
        if self.is(Bug::LastIgnoresTheBack) && !self.left().is_empty() {
            return self.items.last().copied();
        }
        if self.is(Bug::LastOfTheEmptyIsSome) {
            return self.left().last().copied().or(Some(0));
        }
        self.left().last().copied()
    }

    fn fold<B, F: FnMut(B, u8) -> B>(self, init: B, mut f: F) -> B {
        let items = match self.bug {
            Bug::FoldIgnoresTheBack if !self.left().is_empty() => &self.items[self.front..],
            Bug::FoldSkipsTheFirst => self.left().get(1..).unwrap_or_default(),
            Bug::FoldSkipsTheLast => self.left().split_last().map_or(&[][..], |(_, rest)| rest),
            _ => self.left(),
        };
        let mut result = init;
        loop {
            for item in items {
                result = f(result, *item);
            }
            if !self.is(Bug::FoldNeverEnds) || items.is_empty() {
                return result;
            }
        }
    }

    fn for_each<F: FnMut(u8)>(self, mut f: F) {
        let mut items = self.left().to_vec();
        if self.is(Bug::ForEachIsReversed) {
            items.reverse();
        }
        for item in items {
            f(item);
        }
    }

    fn reduce<F: FnMut(u8, u8) -> u8>(self, mut f: F) -> Option<u8> {
        let (first, mut rest) = self.left().split_first()?;
        if self.is(Bug::ReduceIgnoresTheLast) && rest.len() > 1 {
            rest = &rest[..rest.len() - 1];
        }
        let mut result = *first;
        for item in rest {
            result = f(result, *item);
        }
        Some(result)
    }

    fn collect<B: FromIterator<u8>>(self) -> B {
        let items = if self.is(Bug::CollectIsTheWhole) {
            self.items
        } else {
            self.left()
        };
        items.iter().copied().collect()
    }

    fn find<P: FnMut(&u8) -> bool>(&mut self, mut stop: P) -> Option<u8> {
        if self.is(Bug::FindStopsEarly) && self.left().len() == 1 {
            return None;
        }
        while let Some(item) = self.next() {
            if stop(&item) {
                if self.is(Bug::FindConsumesOneMore) {
                    self.next();
                }
                return Some(item);
            }
        }
        None
    }

    fn position<P: FnMut(u8) -> bool>(&mut self, mut stop: P) -> Option<usize> {
        let start = self.front;
        while let Some(item) = self.next() {
            if stop(item) {
                let from = if self.is(Bug::PositionIsFromTheStart) {
                    0
                } else {
                    start
                };
                return Some(self.front - 1 - from);
            }
        }
        None
    }

    fn any<P: FnMut(u8) -> bool>(&mut self, mut stop: P) -> bool {
        while let Some(item) = self.next() {
            if stop(item) {
                if self.is(Bug::AnyConsumesAll) {
                    self.finish();
                }
                return true;
            }
        }
        false
    }

    fn all<P: FnMut(u8) -> bool>(&mut self, mut keep: P) -> bool {
        while let Some(item) = self.next() {
            if !keep(item) {
                if self.is(Bug::AllConsumesAll) {
                    self.finish();
                }
                return self.is(Bug::AllIsInverted);
            }
        }
        !self.is(Bug::AllIsInverted)
    }
}

impl DoubleEndedIterator for Slice {
    fn next_back(&mut self) -> Option<u8> {
        if self.left().is_empty() {
            if self.ended && self.is(Bug::ResumesAfterNoneFromTheBack) {
                return Some(self.items[0]);
            }
            self.ended = true;
            return None;
        }
        if self.is(Bug::NextBackIsTheFront) {
            return self.next();
        }
        self.back -= 1;
        Some(self.items[self.back])
    }

    fn nth_back(&mut self, n: usize) -> Option<u8> {
        let n = if self.is(Bug::NthBackSkipsOneLess) {
            n.saturating_sub(1)
        } else {
            n
        };
        let start = if self.is(Bug::NthBackIgnoresTheFront) {
            0
        } else {
            self.front
        };
        if n >= self.back.saturating_sub(start) {
            self.finish();
            self.ended = true;
            return None;
        }
        self.back -= n + 1;
        Some(self.items[self.back])
    }

    fn rfind<P: FnMut(&u8) -> bool>(&mut self, mut stop: P) -> Option<u8> {
        while let Some(item) = self.next_back() {
            if stop(&item) {
                if self.is(Bug::RfindConsumesOneMore) {
                    self.next_back();
                }
                return Some(item);
            }
        }
        None
    }

    fn rfold<B, F: FnMut(B, u8) -> B>(self, init: B, mut f: F) -> B {
        let mut items = self.left().to_vec();
        if !self.is(Bug::RfoldIsNotReversed) {
            items.reverse();
        }
        let mut result = init;
        for item in items {
            result = f(result, item);
        }
        result
    }
}

impl ExactSizeIterator for Slice {
    fn len(&self) -> usize {
        if self.is(Bug::LenIsTheTotal) {
            return self.items.len();
        }
        self.left().len()
    }
}

impl FusedIterator for Slice {}

fn laws(bug: Bug) -> Laws<Slice, impl Fn() -> Slice> {
    Laws::of(broken(bug)).double_ended().exact_size().fused()
}

/// Every bug, the rule that it breaks and the calls that show it.
const BUGS: &[(Bug, Rule, &str)] = &[
    (Bug::SizeHintIsTheTotal, Rule::SizeHint, "next, size_hint"),
    (Bug::SizeHintUpperIsLow, Rule::SizeHint, "size_hint"),
    (Bug::SizeHintOverflows, Rule::Panic, "nth(4), size_hint"),
    (Bug::SizeHintIsVague, Rule::ExactSize, "size_hint"),
    (Bug::LenIsTheTotal, Rule::ExactSize, "next, len"),
    (Bug::NthSkipsOneLess, Rule::Forward, "nth(1)"),
    (Bug::NthLeavesThePosition, Rule::Forward, "nth(1), next ×2"),
    (Bug::NthBeyondTheEndDoesNothing, Rule::Fused, "nth(5), next"),
    (Bug::NthOverflows, Rule::Forward, "next, nth(usize::MAX)"),
    (
        Bug::FindConsumesOneMore,
        Rule::Forward,
        "find(true on call 1), next ×2",
    ),
    (
        Bug::FindStopsEarly,
        Rule::Forward,
        "nth(3), find(true on call 1)",
    ),
    (
        Bug::PositionIsFromTheStart,
        Rule::Forward,
        "next, position(true on call 1)",
    ),
    (
        Bug::AnyConsumesAll,
        Rule::Forward,
        "any(true on call 1), next",
    ),
    (
        Bug::AllConsumesAll,
        Rule::Forward,
        "all(false on call 1), next",
    ),
    (Bug::AllIsInverted, Rule::Forward, "all(false on call 1)"),
    (Bug::CountIsTheTotal, Rule::Forward, "next, count"),
    (Bug::LastIgnoresTheBack, Rule::Backward, "next_back, last"),
    (Bug::LastOfTheEmptyIsSome, Rule::Forward, "nth(4), last"),
    (Bug::FoldIgnoresTheBack, Rule::Backward, "next_back, fold"),
    (Bug::FoldSkipsTheFirst, Rule::Forward, "fold"),
    (Bug::FoldSkipsTheLast, Rule::Forward, "fold"),
    (Bug::FoldNeverEnds, Rule::Forward, "fold"),
    (Bug::ForEachIsReversed, Rule::Forward, "for_each"),
    (Bug::ReduceIgnoresTheLast, Rule::Forward, "reduce"),
    (Bug::CollectIsTheWhole, Rule::Forward, "next, collect"),
    (
        Bug::EndsCross,
        Rule::Backward,
        "next_back, find(true on call 5)",
    ),
    (Bug::NextBackIsTheFront, Rule::Backward, "next_back"),
    (Bug::NthBackSkipsOneLess, Rule::Backward, "nth_back(1)"),
    (
        Bug::NthBackIgnoresTheFront,
        Rule::Backward,
        "next, nth_back(4)",
    ),
    (
        Bug::RfindConsumesOneMore,
        Rule::Backward,
        "rfind(true on call 1), next_back",
    ),
    (Bug::RfoldIsNotReversed, Rule::Backward, "rfold"),
    (Bug::ResumesAfterNone, Rule::Fused, "nth(5), next"),
    (
        Bug::ResumesAfterNoneFromTheBack,
        Rule::Fused,
        "nth(5), next_back",
    ),
    (
        Bug::NthIsWrongOnceBothEndsMove,
        Rule::Backward,
        "next, next_back, nth(2)",
    ),
];

#[test]
fn every_bug_is_found_with_its_rule() {
    for (bug, rule, calls) in BUGS {
        let violation = laws(*bug).check().expect_err(&format!("{bug:?}"));
        println!("{bug:?}\n{violation}\n");
        assert_eq!(
            (violation.rule(), &*violation.calls()),
            (*rule, *calls),
            "{bug:?}"
        );
    }
}

#[test]
fn without_a_bug_nothing_is_found() {
    laws(Bug::None).assert();
}

/// What is not declared is not checked.
#[test]
fn only_the_declared_traits_are_checked() {
    let found = |laws: Laws<Slice, _>| laws.check().is_err();
    for (bug, rule, _) in BUGS {
        let only = || Laws::of(broken(*bug));
        match rule {
            Rule::ExactSize => {
                assert!(found(only().exact_size()), "{bug:?}");
                assert!(!found(only().double_ended().fused()), "{bug:?}");
            }
            Rule::Backward => {
                assert!(found(only().double_ended()), "{bug:?}");
                assert!(!found(only().exact_size().fused()), "{bug:?}");
            }
            Rule::Fused => {
                assert!(found(only().double_ended().fused()), "{bug:?}");
                assert!(!found(only().double_ended().exact_size()), "{bug:?}");
            }
            _ => assert!(found(only()), "{bug:?}"),
        }
    }
}

/// A key calls the same methods, except `reduce`, so it hides nothing else.
#[test]
fn every_bug_is_also_found_through_a_key() {
    for (bug, rule, _) in BUGS {
        let make = broken(*bug);
        let keys = Laws::of(|| by_key(make(), |item| u32::from(*item) + 1));
        let result = keys.double_ended().exact_size().fused().check();
        if *bug == Bug::ReduceIgnoresTheLast {
            assert_eq!(result, Ok(()));
            continue;
        }
        assert_eq!(result.unwrap_err().rule(), *rule, "{bug:?}");
    }
}
