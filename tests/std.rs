//! The iterators of the standard library keep their promises.
use lawful::Laws;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, LinkedList, VecDeque},
    iter,
};

const NUMBERS: [i32; 7] = [3, 1, 4, 1, 5, 9, 2];

/// Checks an iterator with the traits that it has.
macro_rules! check {
    ($($iter:expr $(, $law:ident)*;)*) => {
        $(
            println!("{}", stringify!($iter));
            Laws::of(|| $iter)$(.$law())*.assert();
        )*
    };
}

#[test]
fn collections() {
    let deque: VecDeque<_> = (0..5).chain(5..9).collect();
    let mut wrapped = deque.clone();
    wrapped.rotate_left(3);
    let map: BTreeMap<_, _> = (0..9).map(|n| (n, n * n)).collect();
    let set: BTreeSet<_> = NUMBERS.into_iter().collect();
    let other: BTreeSet<_> = (2..7).collect();
    let hash: HashMap<_, _> = (0..9).map(|n| (n, n * n)).collect();
    let list: LinkedList<_> = (0..4).collect();
    let size = list.len() - 1;
    check! {
        NUMBERS.iter(), double_ended, exact_size, fused;
        NUMBERS.into_iter(), double_ended, exact_size, fused;
        NUMBERS.to_vec().into_iter(), double_ended, exact_size, fused;
        [(); 4].iter(), double_ended, exact_size, fused;
        NUMBERS.chunks(3), double_ended, exact_size, fused;
        NUMBERS.rchunks(3), double_ended, exact_size, fused;
        NUMBERS.chunks_exact(size), double_ended, exact_size, fused;
        NUMBERS.rchunks_exact(size), double_ended, exact_size, fused;
        NUMBERS.windows(3), double_ended, exact_size, fused;
        NUMBERS.split(|n| *n == 1), double_ended, fused;
        NUMBERS.splitn(2, |n| *n == 1), fused;
        NUMBERS.chunk_by(|a, b| a < b), double_ended, fused;
        deque.iter(), double_ended, exact_size, fused;
        wrapped.iter(), double_ended, exact_size, fused;
        wrapped.clone().into_iter(), double_ended, exact_size, fused;
        map.iter(), double_ended, exact_size, fused;
        map.range(2..7), double_ended, fused;
        map.clone().into_values(), double_ended, exact_size, fused;
        set.iter(), double_ended, exact_size, fused;
        set.union(&other), fused;
        set.difference(&other), fused;
        hash.iter(), exact_size, fused;
        list.iter(), double_ended, exact_size, fused;
    }
}

#[test]
fn text() {
    let text = "¿qué tal?\n\nbien, ñ\r\n";
    check! {
        text.chars(), double_ended, fused;
        text.char_indices(), double_ended, fused;
        text.bytes(), double_ended, exact_size, fused;
        text.lines(), double_ended, fused;
        text.split(' '), double_ended, fused;
        text.split_terminator('\n'), double_ended, fused;
        text.split_inclusive('\n'), double_ended, fused;
        text.rsplitn(3, 'i'), fused;
        text.split_whitespace(), double_ended, fused;
        text.matches('n'), double_ended, fused;
        text.encode_utf16(), fused;
        'ß'.to_uppercase(), double_ended, exact_size, fused;
        '\n'.escape_unicode(), exact_size, fused;
    }
}

#[test]
fn adapters() {
    check! {
        0..9_u8, double_ended, exact_size, fused;
        250..=255_u8, double_ended, exact_size, fused;
        (0..20).step_by(3), double_ended, exact_size, fused;
        (0..9).rev(), double_ended, exact_size, fused;
        (0..9).map(|n| n * 2), double_ended, exact_size, fused;
        (0..9).filter(|n| n % 3 > 0), double_ended, fused;
        (0..9).filter_map(|n| (n % 3 > 0).then_some(n * 2)), double_ended, fused;
        (0..4).flat_map(|n| 0..n), double_ended, fused;
        [vec![1, 2], vec![], vec![3]].into_iter().flatten(), double_ended, fused;
        (0..4).chain(7..9), double_ended, fused;
        (0..4).zip(NUMBERS), double_ended, exact_size, fused;
        (0..9).skip(2), double_ended, exact_size, fused;
        (0..9).take(4), double_ended, exact_size, fused;
        (0..9).skip_while(|n| *n < 4), fused;
        (0..9).take_while(|n| *n < 4), fused;
        (0..9).map_while(|n| (n < 4).then_some(n));
        (0..9).scan(0, |sum, n| { *sum += n; Some(*sum) });
        (0..9).peekable(), double_ended, exact_size, fused;
        (0..9).enumerate(), double_ended, exact_size, fused;
        (0..9).inspect(|_| ()), double_ended, exact_size, fused;
        iter::empty::<u8>(), double_ended, exact_size, fused;
        iter::once(5), double_ended, exact_size, fused;
        iter::repeat_n(5, 4), double_ended, exact_size, fused;
        iter::successors(Some(1_u8), |n| n.checked_mul(3)), fused;
    }
}

#[test]
fn iterators_that_never_end() {
    Laws::of(|| iter::repeat(5))
        .double_ended()
        .fused()
        .first(50)
        .assert();
    Laws::of(|| NUMBERS.iter().cycle())
        .fused()
        .first(50)
        .assert();
    Laws::of(|| (0_u64..).step_by(7)).fused().first(50).assert();
    Laws::of(|| (0..u64::MAX).rev())
        .double_ended()
        .fused()
        .first(50)
        .assert();
}
