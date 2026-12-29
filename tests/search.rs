//! How hidden a mistake can be, and data at random.
use lawful::Laws;
use proptest::prelude::*;

/// A range where `nth` is wrong with a single argument, and only at a single point. It
/// returns another item or, if there is none, it panics.
#[derive(Debug, Clone)]
struct Hidden {
    start: usize,
    end: usize,
    mistake: (usize, usize, usize),
}

impl Iterator for Hidden {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        (self.start < self.end).then(|| {
            self.start += 1;
            self.start - 1
        })
    }

    fn nth(&mut self, n: usize) -> Option<usize> {
        let wrong = (self.start, self.end, n) == self.mistake;
        for _ in 0..n {
            if self.next().is_none() {
                break;
            }
        }
        let item = self.next();
        assert!(item.is_some() || !wrong, "beyond the end");
        item.map(|item| item + usize::from(wrong))
    }
}

impl DoubleEndedIterator for Hidden {
    fn next_back(&mut self) -> Option<usize> {
        (self.start < self.end).then(|| {
            self.end -= 1;
            self.end
        })
    }
}

fn is_found(items: usize, mistake: (usize, usize, usize)) -> bool {
    let hidden = Hidden {
        start: 0,
        end: items,
        mistake,
    };
    Laws::of(|| hidden.clone()).double_ended().check().is_err()
}

#[test]
fn a_mistake_at_a_single_point_is_always_found() {
    let mut count = 0;
    for items in 1..=8 {
        for start in 0..=items {
            for end in start..=items {
                // Up to one more than what is needed to find the end.
                for n in 0..=end - start + 1 {
                    let mistake = (start, end, n);
                    assert!(is_found(items, mistake), "{items} items, {mistake:?}");
                    count += 1;
                }
            }
        }
    }
    assert_eq!(count, 658);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 64, failure_persistence: None, ..ProptestConfig::default() })]

    /// The same with the most items that are checked at every point.
    #[test]
    fn a_mistake_among_16_items_is_always_found(
        (start, end, n) in (0..=16_usize)
            .prop_flat_map(|start| (Just(start), start..=16))
            .prop_flat_map(|(start, end)| (Just(start), Just(end), 0..=end - start + 1))
    ) {
        prop_assert!(is_found(16, (start, end, n)));
    }

    #[test]
    fn correct_iterators_cause_no_false_alarms(
        numbers in prop::collection::vec(0..4_u8, 0..24),
        other in prop::collection::vec(any::<u8>(), 0..24),
        step in 1..5_usize,
    ) {
        Laws::of(|| numbers.iter().chain(&other).step_by(step)).fused().check()?;
        Laws::of(|| numbers.iter().zip(&other).skip(step).rev())
            .double_ended().exact_size().fused().check()?;
        Laws::of(|| numbers.iter().flat_map(|n| &other[..usize::from(*n).min(other.len())]))
            .double_ended().fused().check()?;
        Laws::of(|| numbers.chunk_by(|a, b| a <= b).map(<[u8]>::len))
            .double_ended().fused().check()?;
    }
}
