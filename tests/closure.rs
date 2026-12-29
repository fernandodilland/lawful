//! Iterators that never end, closures that do not always return the same, and panics.
use lawful::{Laws, Rule, Violation, by_key};
use std::{
    cell::Cell,
    iter::{self, from_fn},
};

fn summary(result: Result<(), Violation>) -> (Rule, String, String, String) {
    let violation = result.unwrap_err();
    println!("{violation}\n");
    (
        violation.rule(),
        violation.calls(),
        violation.expected().into(),
        violation.found().into(),
    )
}

fn row(rule: Rule, calls: &str, expected: &str, found: &str) -> (Rule, String, String, String) {
    (rule, calls.into(), expected.into(), found.into())
}

#[test]
fn an_endless_iterator_has_to_be_declared() {
    let expected = row(Rule::Finite, "next ×1001", "None", "another item");
    assert_eq!(summary(Laws::of(|| 0_u64..).check()), expected);
    assert_eq!(summary(Laws::of(|| 0..1001).check()), expected);
    Laws::of(|| 0..1000).double_ended().exact_size().assert();
    Laws::of(|| 0_u64..).first(1000).assert();
}

#[test]
fn a_different_iterator_every_time_is_not_blamed_on_the_iterator() {
    let calls = Cell::new(0);
    let next = || calls.replace(calls.get() + 1);
    assert_eq!(
        summary(Laws::of(|| iter::once(next())).check()),
        row(
            Rule::Repeatable,
            "next",
            "Some(0), as the first time",
            "Some(1)"
        )
    );
    // It has another length.
    calls.set(3);
    assert_eq!(
        summary(Laws::of(|| 0..next()).check()),
        row(
            Rule::Repeatable,
            "next ×4",
            "None, as the first time",
            "another item"
        )
    );
    // It changes much later, when the calls are already being compared.
    calls.set(0);
    let late = Laws::of(|| iter::once(next() / 500)).check();
    assert_eq!(late.unwrap_err().rule(), Rule::Repeatable);
}

#[test]
fn items_that_are_not_equal_to_themselves() {
    let (rule, _, _, found) = summary(Laws::of(|| [1.0, f64::NAN].into_iter()).check());
    assert_eq!(rule, Rule::Repeatable);
    assert_eq!(found, "Some(NaN), which is not equal to itself");
    Laws::of(|| by_key([1.0, f64::NAN].into_iter(), |n| n.to_bits())).assert();
}

#[test]
fn a_panic_shows_the_calls() {
    let panics = || {
        let mut left = 3;
        from_fn(move || {
            left -= 1;
            assert!(left > 0, "nothing left");
            Some(left)
        })
    };
    assert_eq!(
        summary(Laws::of(panics).check()),
        row(Rule::Panic, "next ×3", "no panic", "a panic: nothing left")
    );
    Laws::of(panics).first(1).assert();
}

/// Like `repeat`, with a mistake that can only be seen before the end.
struct Endless {
    given: usize,
    upper: Option<usize>,
    skip: usize,
}

impl Iterator for Endless {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        self.given += 1;
        Some(self.given)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, self.upper)
    }

    fn nth(&mut self, n: usize) -> Option<usize> {
        self.given += n + self.skip;
        self.next()
    }
}

impl DoubleEndedIterator for Endless {
    fn next_back(&mut self) -> Option<usize> {
        (self.given < 4).then_some(0)
    }
}

impl ExactSizeIterator for Endless {}

#[test]
fn the_beginning_of_an_endless_iterator_is_checked() {
    let endless = |upper, skip| {
        move || Endless {
            given: 0,
            upper,
            skip,
        }
    };
    Laws::of(endless(None, 0)).first(10).assert();
    Laws::of(endless(Some(10), 0)).first(10).assert();
    assert_eq!(
        summary(Laws::of(endless(Some(9), 0)).first(10).check()),
        row(
            Rule::SizeHint,
            "size_hint",
            "an upper bound of at least 10, or none",
            "(0, Some(9))"
        )
    );
    assert_eq!(
        summary(Laws::of(endless(None, 1)).first(10).check()),
        row(Rule::Forward, "nth(0)", "Some(1)", "Some(2)")
    );
    let one = Laws::of(endless(None, 1)).first(1).check();
    assert_eq!(one.unwrap_err().rule(), Rule::Forward);
    assert_eq!(
        summary(Laws::of(endless(None, 0)).exact_size().first(10).check()),
        row(
            Rule::ExactSize,
            "size_hint",
            "two equal bounds",
            "(0, None)"
        )
    );
    let (rule, calls, ..) = summary(Laws::of(endless(None, 0)).double_ended().first(10).check());
    assert_eq!((rule, &*calls), (Rule::Backward, "nth(3), next_back"));
}

#[test]
fn the_edges() {
    Laws::of(iter::empty::<u8>)
        .double_ended()
        .exact_size()
        .fused()
        .assert();
    Laws::of(iter::empty::<u8>).first(0).assert();
    // Asking for nothing does not approve everything.
    let broken = || Endless {
        given: 0,
        upper: None,
        skip: 1,
    };
    assert!(Laws::of(broken).first(0).check().is_err());
    Laws::of(|| 0..5)
        .first(5)
        .double_ended()
        .exact_size()
        .assert();
    Laws::of(|| 0..5).first(usize::MAX).assert();
    Laws::of(|| vec![(); 5].into_iter())
        .double_ended()
        .exact_size()
        .assert();
    // More than what is checked thoroughly.
    Laws::of(|| 0..3000)
        .first(3000)
        .double_ended()
        .exact_size()
        .fused()
        .assert();
}

#[test]
#[should_panic(expected = "the number of items left must be within `size_hint`")]
fn assert_panics_with_the_violation() {
    Laws::of(|| Endless {
        given: 0,
        upper: Some(0),
        skip: 0,
    })
    .first(1)
    .assert();
}
