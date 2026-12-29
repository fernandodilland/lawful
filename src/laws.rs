use crate::{
    call::{Call, Side},
    items::{Items, State},
    random::Random,
    run::{Back, Difference, Panic, Traits, catch, run},
    violation::{Rule, Violation},
};
use std::{any::type_name, fmt, fmt::Debug, iter::FusedIterator};

/// How many items an iterator can have, unless [`Laws::first`] says otherwise.
const LIMIT: usize = 1_000;

/// Up to so many items, every method is called at every point with every argument.
const THOROUGH: usize = 16;

/// With more items, how many of those points and arguments are tried.
const POINTS: usize = 2_000;

/// How many random sequences of calls are made.
const SEQUENCES: usize = 1_000;

/// The checks of an iterator.
///
/// ```
/// use lawful::Laws;
///
/// Laws::of(|| [1, 2, 3].iter())
///     .double_ended()
///     .exact_size()
///     .fused()
///     .assert();
/// ```
///
/// [`Iterator`] is always checked. The other traits only when you name them, because
/// a program cannot ask whether a type has them.
#[must_use = "nothing is checked until `assert` or `check` is called"]
pub struct Laws<I: Iterator, F> {
    make: F,
    traits: Traits<I>,
    first: Option<usize>,
}

impl<I, F> Laws<I, F>
where
    I: Iterator<Item: PartialEq + Debug>,
    F: Fn() -> I,
{
    /// The iterator to check. The closure is called thousands of times, and has to
    /// return a new iterator over the same items every time.
    pub fn of(make: F) -> Self {
        Self {
            make,
            traits: Traits {
                back: None,
                len: None,
                fused: false,
            },
            first: None,
        }
    }

    /// Also checks [`DoubleEndedIterator`]: `next_back`, `nth_back`, `rfind` and
    /// `rfold`, alone and mixed with the calls from the front.
    pub fn double_ended(mut self) -> Self
    where
        I: DoubleEndedIterator,
    {
        self.traits.back = Some(Back::new());
        self
    }

    /// Also checks [`ExactSizeIterator`]: `len`, and that `size_hint` is exact.
    pub fn exact_size(mut self) -> Self
    where
        I: ExactSizeIterator,
    {
        self.traits.len = Some(I::len);
        self
    }

    /// Also checks [`FusedIterator`]: that nothing comes out after the end. Without
    /// this, nothing is called after the end, because anything could happen.
    pub fn fused(mut self) -> Self
    where
        I: FusedIterator,
    {
        self.traits.fused = true;
        self
    }

    /// Checks only the first `count` items, and as many from the back. It is for
    /// iterators that never end, or that have more than 1,000 items.
    ///
    /// At least one item is checked, even if `count` is 0.
    ///
    /// If the iterator has no more items than these, it is checked as usual. If it has
    /// more, what depends on the end is not checked: the lower bound of `size_hint`,
    /// and `count`, `last`, `fold`, `for_each`, `reduce`, `collect` and `rfold`.
    pub fn first(mut self, count: usize) -> Self {
        self.first = Some(count.max(1));
        self
    }

    /// Checks the iterator and panics with the [`Violation`] if there is one.
    ///
    /// # Panics
    ///
    /// Panics if the iterator breaks a rule.
    #[track_caller]
    pub fn assert(&self) {
        if let Err(violation) = self.check() {
            panic!("{violation}");
        }
    }

    /// Checks the iterator.
    ///
    /// The result is always the same for the same iterator.
    ///
    /// # Errors
    ///
    /// Returns the first [`Violation`] found, with as few calls as possible.
    pub fn check(&self) -> Result<(), Violation> {
        let items = self.record()?;
        self.repeat(&items)?;
        let Err(difference) = self.search(&items) else {
            return Ok(());
        };
        let difference = self.shorten(&items, difference);
        // The culprit could be the closure, if its items only change sometimes.
        for _ in 0..32 {
            self.repeat(&items)?;
        }
        Err(Self::violation(&items, difference))
    }

    /// Takes the items of a new iterator, one by one.
    fn record(&self) -> Result<Items<I::Item>, Violation> {
        let mut items = Items {
            front: Vec::new(),
            back: Vec::new(),
            complete: false,
        };
        let count = self.first.unwrap_or(LIMIT);
        items.complete = self.take(I::next, Call::Next, count, &mut items.front)?;
        if items.complete {
            return Ok(items);
        }
        if self.first.is_none() {
            let difference = Difference {
                rule: Rule::Finite,
                calls: vec![Call::Next; LIMIT + 1],
                expected: "None".into(),
                found: "another item".into(),
            };
            return Err(Self::violation(&items, difference));
        }
        if let Some(back) = &self.traits.back {
            let mut last = Vec::new();
            let ended = self.take(back.next, Call::NextBack, count, &mut last)?;
            if ended {
                let difference = Difference {
                    rule: Rule::Backward,
                    calls: vec![Call::NextBack; last.len() + 1],
                    expected: "an item, as from the front".into(),
                    found: "None".into(),
                };
                return Err(Self::violation(&items, difference));
            }
            items.back = last;
        }
        Ok(items)
    }

    /// Takes up to `count` items and returns whether there are no more.
    fn take(
        &self,
        next: fn(&mut I) -> Option<I::Item>,
        call: Call,
        count: usize,
        items: &mut Vec<I::Item>,
    ) -> Result<bool, Violation> {
        let mut iter = (self.make)();
        let result = catch(|| {
            while let Some(item) = next(&mut iter) {
                if items.len() == count {
                    return false;
                }
                items.push(item);
            }
            true
        });
        result.map_err(|panic| {
            let difference = Difference {
                rule: Rule::Panic,
                calls: vec![call; items.len() + 1],
                expected: "no panic".into(),
                found: match panic {
                    Panic::Other(message) => message,
                    Panic::TooManyCalls((_, found)) => found,
                },
            };
            let items = Items {
                front: std::mem::take(items),
                back: Vec::new(),
                complete: false,
            };
            Self::violation(&items, difference)
        })
    }

    /// Checks that another iterator gives the same items.
    fn repeat(&self, items: &Items<I::Item>) -> Result<(), Violation> {
        let mut sides = vec![(I::next as fn(&mut I) -> _, Call::Next, &items.front)];
        if let Some(back) = &self.traits.back
            && !items.complete
        {
            sides.push((back.next, Call::NextBack, &items.back));
        }
        for (next, call, items_of_side) in sides {
            let mut again = Vec::new();
            let ended = self.take(next, call, items_of_side.len(), &mut again)?;
            let count = items_of_side.len();
            let different = (0..count).find(|i| again.get(*i) != items_of_side.get(*i));
            let i = match different {
                Some(i) => i,
                None if ended != items.complete => count,
                None => continue,
            };
            let write = |item: Option<&I::Item>, ended: bool| match item {
                None if !ended => "another item".into(),
                item => format!("{item:?}"),
            };
            let mut found = write(again.get(i), ended);
            #[allow(clippy::eq_op)]
            if again.get(i).is_some_and(|item| item != item) {
                found += ", which is not equal to itself";
            }
            let difference = Difference {
                rule: Rule::Repeatable,
                calls: vec![call; i + 1],
                expected: write(items_of_side.get(i), items.complete) + ", as the first time",
                found,
            };
            return Err(Self::violation(items, difference));
        }
        Ok(())
    }

    fn run(&self, items: &Items<I::Item>, calls: &[Call]) -> Result<(), Difference> {
        run((self.make)(), &self.traits, items, calls)
    }

    fn search(&self, items: &Items<I::Item>) -> Result<(), Difference> {
        // In this order, so that the first difference has the fewest calls.
        let most = if items.front.len() <= LIMIT { 2 } else { 1 };
        for moves in 0..=most {
            for ends in [false, true] {
                self.every(items, &mut Vec::new(), moves, ends)?;
            }
        }
        let mut random = Random(0);
        self.points(items, &mut random)?;
        for _ in 0..SEQUENCES {
            let calls = self.random_calls(items, &mut random);
            self.run(items, &calls)?;
        }
        Ok(())
    }

    /// Makes all the sequences that continue `calls` with so many moves and, if `ends`,
    /// with a call that consumes the iterator.
    fn every(
        &self,
        items: &Items<I::Item>,
        calls: &mut Vec<Call>,
        moves: usize,
        ends: bool,
    ) -> Result<(), Difference> {
        if moves == 0 && !ends {
            return self.run(items, calls);
        }
        let mut state = State::new(items);
        for call in &*calls {
            state.advance(*call);
        }
        let next = if moves == 0 {
            self.having(&Call::LAST)
        } else {
            Call::candidates(state.left(), self.traits.back.is_some())
        };
        for call in next {
            if !state.allows(call, self.traits.fused) {
                continue;
            }
            calls.push(call);
            if moves == 0 {
                self.run(items, calls)?;
            } else {
                self.every(items, calls, moves - 1, ends)?;
            }
            calls.pop();
        }
        Ok(())
    }

    /// Goes to a point with `next` and `next_back`, makes a call, and looks at the rest.
    fn points(&self, items: &Items<I::Item>, random: &mut Random) -> Result<(), Difference> {
        let count = items.front.len();
        let (moves, last) = (self.having(&Call::MOVES), self.having(&Call::LAST));
        let double = self.traits.back.is_some();
        // The most items worth asking for. With `nth`, one more than needed to find the
        // end is different, because that is when a subtraction overflows.
        let most = |method, left| match method {
            Call::Next | Call::NextBack => 1,
            Call::Nth(_) | Call::NthBack(_) => left + 2,
            _ => left + 1,
        };
        let point = |front: usize, back: usize, wanted: usize, method: Call| {
            let mut calls = vec![Call::Next; front];
            calls.resize(front + back, Call::NextBack);
            calls.extend([method.with_wanted(wanted), Call::Next, Call::Collect]);
            self.run(items, &calls)
        };
        if count > THOROUGH {
            for _ in 0..POINTS {
                let front = random.below(count + 1);
                let left = count - front;
                let back = if double { random.below(left + 1) } else { 0 };
                let method = random.pick(&moves);
                let most = most(method, left - back);
                point(front, back, 1 + random.below(most), method)?;
            }
            return Ok(());
        }
        for front in 0..=count {
            let left = count - front;
            for back in 0..=if double { left } else { 0 } {
                for method in &moves {
                    for wanted in 1..=most(*method, left - back) {
                        point(front, back, wanted, *method)?;
                    }
                }
                for method in &last {
                    point(front, back, 1, *method)?;
                }
            }
        }
        Ok(())
    }

    /// The methods that the iterator has, according to the declared traits.
    fn having(&self, methods: &[Call]) -> Vec<Call> {
        let has = |call: &Call| self.traits.back.is_some() || call.side() == Side::Front;
        methods.iter().copied().filter(has).collect()
    }

    fn random_calls(&self, items: &Items<I::Item>, random: &mut Random) -> Vec<Call> {
        let mut state = State::new(items);
        let methods = self.having(&Call::MOVES);
        let mut calls = Vec::new();
        for _ in 0..3 + random.below(10) {
            let left = state.left();
            let wanted = match random.below(10) {
                0..=5 => 1 + random.below(4),
                6..=8 => 1 + random.below(left + 1),
                _ => left.max(1) + random.below(2),
            };
            let call = random.pick(&methods).with_wanted(wanted);
            if !state.allows(call, self.traits.fused) {
                break;
            }
            state.advance(call);
            calls.push(call);
        }
        calls.push(random.pick(&self.having(&Call::LAST)));
        calls
    }

    /// Removes and simplifies calls while the same rule is still broken.
    fn shorten(&self, items: &Items<I::Item>, mut shortest: Difference) -> Difference {
        let size = |calls: &[Call]| {
            let wanted = calls.iter().filter_map(|call| call.wanted());
            let simple = |call: &&Call| matches!(call, Call::Next | Call::NextBack);
            let others = calls.len() - calls.iter().filter(simple).count();
            (calls.len(), wanted.fold(0, usize::saturating_add), others)
        };
        'again: loop {
            let mut calls = shortest.calls.clone();
            // The sizes are always checked, so they do not have to be called.
            calls.retain(|call| !matches!(call, Call::SizeHint | Call::Len));
            for i in 0..calls.len() {
                let call = calls[i];
                let mut simpler = vec![None];
                if call.wanted().is_some() {
                    simpler.push(Some(match call.side() {
                        Side::Front => Call::Next,
                        Side::Back => Call::NextBack,
                    }));
                }
                if let Some(wanted @ 2..) = call.wanted() {
                    let fewer = [1, wanted / 2, wanted - 1];
                    simpler.extend(fewer.map(|n| Some(call.with_wanted(n))));
                }
                for replacement in simpler {
                    let mut fewer = calls.clone();
                    fewer.splice(i..=i, replacement);
                    if let Err(difference) = self.run(items, &fewer)
                        && difference.rule == shortest.rule
                        && size(&difference.calls) < size(&shortest.calls)
                    {
                        shortest = difference;
                        continue 'again;
                    }
                }
            }
            return shortest;
        }
    }

    fn violation(items: &Items<I::Item>, difference: Difference) -> Violation {
        const SHOWN: usize = 10;
        let mut list: Vec<_> = items
            .front
            .iter()
            .take(SHOWN)
            .map(|i| format!("{i:?}"))
            .collect();
        if items.front.len() > SHOWN || !items.complete {
            list.push("…".into());
        }
        Violation {
            iterator: type_name::<I>(),
            items: list.join(", "),
            rule: difference.rule,
            calls: difference.calls,
            expected: difference.expected,
            found: difference.found,
        }
    }
}

impl<I: Iterator, F> fmt::Debug for Laws<I, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Laws")
            .field("iterator", &type_name::<I>())
            .field("double_ended", &self.traits.back.is_some())
            .field("exact_size", &self.traits.len.is_some())
            .field("fused", &self.traits.fused)
            .field("first", &self.first)
            .finish_non_exhaustive()
    }
}
