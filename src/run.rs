//! Makes the calls and compares what they do with what they should.
use crate::{
    call::{Call, Side},
    items::{Items, State},
    violation::Rule,
};
use std::{
    fmt::Debug,
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
};

/// Calls `rfind`.
type Find<I, T> = fn(&mut I, &mut dyn FnMut(&T) -> bool) -> Option<T>;

/// The methods of [`DoubleEndedIterator`], for when the iterator has them.
pub(crate) struct Back<I: Iterator> {
    pub(crate) next: fn(&mut I) -> Option<I::Item>,
    pub(crate) nth: fn(&mut I, usize) -> Option<I::Item>,
    pub(crate) find: Find<I, I::Item>,
    pub(crate) fold: fn(I, &mut dyn FnMut(I::Item)),
}

impl<I: DoubleEndedIterator> Back<I> {
    pub(crate) fn new() -> Self {
        Self {
            next: I::next_back,
            nth: I::nth_back,
            find: |iter, stop| iter.rfind(stop),
            fold: |iter, see| iter.rfold((), |(), item| see(item)),
        }
    }
}

/// The traits that the iterator says it has.
pub(crate) struct Traits<I: Iterator> {
    pub(crate) back: Option<Back<I>>,
    pub(crate) len: Option<fn(&I) -> usize>,
    pub(crate) fused: bool,
}

/// A difference with what the last of the calls should have done.
#[derive(Debug)]
pub(crate) struct Difference {
    pub(crate) rule: Rule,
    pub(crate) calls: Vec<Call>,
    pub(crate) expected: String,
    pub(crate) found: String,
}

/// What a call should have given, and what it gave.
type Mismatch = (String, String);

/// Makes the calls to the iterator, up to the first difference or to the first call that
/// the documentation leaves open.
pub(crate) fn run<I>(
    iter: I,
    traits: &Traits<I>,
    items: &Items<I::Item>,
    calls: &[Call],
) -> Result<(), Difference>
where
    I: Iterator<Item: PartialEq + Debug>,
{
    let mut made = Vec::with_capacity(calls.len() + 1);
    let mut state = State::new(items);
    let result = catch(|| make(iter, traits, &mut state, calls, &mut made));
    let (rule, (expected, found)) = match result {
        Ok(Ok(())) => return Ok(()),
        Ok(Err((Some(rule), mismatch))) => (rule, mismatch),
        Ok(Err((None, mismatch))) | Err(Panic::TooManyCalls(mismatch)) => {
            (blame(&made, state.ended), mismatch)
        }
        Err(Panic::Other(message)) => (Rule::Panic, ("no panic".into(), message)),
    };
    Err(Difference {
        rule,
        calls: made,
        expected,
        found,
    })
}

/// The rule that a wrong item breaks.
fn blame(made: &[Call], ended: bool) -> Rule {
    if ended {
        Rule::Fused
    } else if made.iter().any(|call| call.side() == Side::Back) {
        Rule::Backward
    } else {
        Rule::Forward
    }
}

/// Why a call did not return.
pub(crate) enum Panic {
    /// It did not stop calling the closure, so the closure stopped it.
    TooManyCalls(Mismatch),
    /// The message of any other panic.
    Other(String),
}

pub(crate) fn catch<T>(run: impl FnOnce() -> T) -> Result<T, Panic> {
    catch_unwind(AssertUnwindSafe(run)).map_err(|payload| {
        let payload = match payload.downcast::<TooManyCalls>() {
            Ok(calls) => return Panic::TooManyCalls(calls.0),
            Err(payload) => payload,
        };
        let text = payload.downcast_ref::<String>().map(String::as_str);
        let text = text.or_else(|| payload.downcast_ref::<&str>().copied());
        Panic::Other(text.map_or("a panic".into(), |text| format!("a panic: {text}")))
    })
}

struct TooManyCalls(Mismatch);

/// The rule is `None` if it depends on the calls.
fn make<I>(
    iter: I,
    traits: &Traits<I>,
    state: &mut State<'_, I::Item>,
    calls: &[Call],
    made: &mut Vec<Call>,
) -> Result<(), (Option<Rule>, Mismatch)>
where
    I: Iterator<Item: PartialEq + Debug>,
{
    let mut iter = Some(iter);
    let mut calls = calls.iter();
    loop {
        if let Some(open) = &iter
            && (traits.fused || !state.ended)
            && let Err((rule, mismatch)) = check_size(open, traits, state, made)
        {
            // The size could be right, if the last call left the iterator elsewhere.
            let calls = made.clone();
            made.pop();
            let next = match made.last().map(|call| call.side()) {
                Some(Side::Back) => Call::NextBack,
                _ => Call::Next,
            };
            for _ in 0..=state.left() {
                if state.allows(next, traits.fused) {
                    made.push(next);
                    compare(&mut iter, traits, state, next).map_err(|m| (None, m))?;
                    state.advance(next);
                }
            }
            *made = calls;
            return Err((Some(rule), mismatch));
        }
        let Some(&call) = calls.next() else {
            return Ok(());
        };
        if iter.is_none() || !state.allows(call, traits.fused) {
            return Ok(());
        }
        made.push(call);
        compare(&mut iter, traits, state, call).map_err(|mismatch| (None, mismatch))?;
        state.advance(call);
    }
}

fn check_size<I: Iterator>(
    iter: &I,
    traits: &Traits<I>,
    state: &State<'_, I::Item>,
    made: &mut Vec<Call>,
) -> Result<(), (Rule, Mismatch)> {
    let (left, complete) = (state.left(), state.complete());
    made.push(Call::SizeHint);
    let hint @ (lower, upper) = iter.size_hint();
    let too_low = upper.is_some_and(|upper| upper < left);
    if too_low || (complete && lower > left) {
        let expected = if complete {
            format!("bounds that contain {left}")
        } else {
            format!("an upper bound of at least {left}, or none")
        };
        return Err((Rule::SizeHint, (expected, format!("{hint:?}"))));
    }
    if let Some(len) = traits.len {
        let exact = if complete { left } else { lower };
        let expected = (exact, Some(exact));
        if hint != expected {
            let expected = if complete {
                format!("{expected:?}")
            } else {
                "two equal bounds".into()
            };
            return Err((Rule::ExactSize, (expected, format!("{hint:?}"))));
        }
        made.pop();
        made.push(Call::Len);
        same(&len(iter), &exact).map_err(|mismatch| (Rule::ExactSize, mismatch))?;
    }
    made.pop();
    Ok(())
}

/// Makes a call. It takes the iterator if the call consumes it.
fn compare<I>(
    iterator: &mut Option<I>,
    traits: &Traits<I>,
    state: &State<'_, I::Item>,
    call: Call,
) -> Result<(), Mismatch>
where
    I: Iterator<Item: PartialEq + Debug>,
{
    let expected = state.expect(call);
    let item = |found: Option<&I::Item>| same(&found, &expected.item);
    let mut closure = Closure::new(state, call.side(), expected.taken);
    let stop = call.wanted().unwrap_or(usize::MAX);

    if call.wanted().is_some() {
        let Some(iter) = iterator else { return Ok(()) };
        match (call, &traits.back) {
            (Call::Next, _) => item(iter.next().as_ref()),
            (Call::Nth(n), _) => item(iter.nth(n).as_ref()),
            (Call::Find(_), _) => {
                let found = iter.find(|item| closure.see(item) == stop);
                item(found.as_ref()).and(closure.finish())
            }
            (Call::Position(_), _) => {
                let found = iter.position(|item| closure.see(&item) == stop);
                same(&found, &expected.item.map(|_| stop - 1)).and(closure.finish())
            }
            (Call::Any(_), _) => {
                let found = iter.any(|item| closure.see(&item) == stop);
                same(&found, &expected.item.is_some()).and(closure.finish())
            }
            (Call::All(_), _) => {
                let found = iter.all(|item| closure.see(&item) != stop);
                same(&found, &expected.item.is_none()).and(closure.finish())
            }
            (Call::NextBack, Some(back)) => item((back.next)(iter).as_ref()),
            (Call::NthBack(n), Some(back)) => item((back.nth)(iter, n).as_ref()),
            (Call::Rfind(_), Some(back)) => {
                let found = (back.find)(iter, &mut |item| closure.see(item) == stop);
                item(found.as_ref()).and(closure.finish())
            }
            _ => Ok(()),
        }
    } else {
        let Some(iter) = iterator.take() else {
            return Ok(());
        };
        match (call, &traits.back) {
            (Call::Count, _) => same(&iter.count(), &expected.taken),
            (Call::Last, _) => item(iter.last().as_ref()),
            (Call::Fold, _) => {
                iter.fold((), |(), item| {
                    closure.see(&item);
                });
                closure.finish()
            }
            (Call::ForEach, _) => {
                iter.for_each(|item| {
                    closure.see(&item);
                });
                closure.finish()
            }
            (Call::Reduce, _) => {
                // It gives the closure all but the last item, which it returns.
                closure.expected = expected.taken.saturating_sub(1);
                let last = iter.reduce(|item, next| {
                    closure.see(&item);
                    next
                });
                item(last.as_ref()).and(closure.finish())
            }
            (Call::Collect, _) => {
                let found: Vec<_> = iter.collect();
                let left: Vec<_> = (0..expected.taken)
                    .filter_map(|i| state.peek(Side::Front, i))
                    .collect();
                same(&found.iter().collect(), &left)
            }
            (Call::Rfold, Some(back)) => {
                (back.fold)(iter, &mut |item| {
                    closure.see(&item);
                });
                closure.finish()
            }
            _ => Ok(()),
        }
    }
}

fn same<T: PartialEq + Debug>(found: &T, expected: &T) -> Result<(), Mismatch> {
    if found == expected {
        Ok(())
    } else {
        Err((format!("{expected:?}"), format!("{found:?}")))
    }
}

/// Compares the items that a method gives to its closure.
struct Closure<'a, T> {
    state: &'a State<'a, T>,
    side: Side,
    expected: usize,
    seen: usize,
    wrong: Option<Mismatch>,
}

impl<'a, T: PartialEq + Debug> Closure<'a, T> {
    fn new(state: &'a State<'a, T>, side: Side, expected: usize) -> Self {
        Self {
            state,
            side,
            expected,
            seen: 0,
            wrong: None,
        }
    }

    /// Returns how many items it has seen.
    fn see(&mut self, item: &T) -> usize {
        if self.seen >= self.expected {
            // Otherwise, a method that never ends would hang the test.
            let expected = format!("closure calls: {}", self.expected);
            resume_unwind(Box::new(TooManyCalls((expected, "more calls".into()))));
        }
        let expected = self.state.peek(self.side, self.seen);
        self.seen += 1;
        if self.wrong.is_none() && expected != Some(item) {
            let call = self.seen;
            let expected = expected.map_or("nothing".into(), |item| format!("{item:?}"));
            self.wrong = Some((
                format!("closure call {call} with {expected}"),
                format!("closure call {call} with {item:?}"),
            ));
        }
        self.seen
    }

    fn finish(self) -> Result<(), Mismatch> {
        if let Some(mismatch) = self.wrong {
            return Err(mismatch);
        }
        if self.seen == self.expected {
            return Ok(());
        }
        Err((
            format!("closure calls: {}", self.expected),
            format!("closure calls: {}", self.seen),
        ))
    }
}
