use std::iter::FusedIterator;

/// An iterator over a key of each item, made by [`by_key`].
#[derive(Debug, Clone)]
#[must_use = "iterators do nothing unless they are consumed"]
pub struct ByKey<I, K> {
    iter: I,
    key: K,
}

/// Replaces each item by a key, for items that cannot be compared or printed.
///
/// Do not use [`map`](Iterator::map) for this: it calls only some methods of your
/// iterator, such as `next` and `fold`, and the mistakes of the others would be hidden.
/// This one calls each of the methods that are checked, except `reduce`.
///
/// ```
/// use lawful::{Laws, by_key};
/// use std::io::{BufRead, Error};
///
/// // `io::Error` does not implement `PartialEq`.
/// let lines = || "one\ntwo".as_bytes().lines();
/// let text = |line: &Result<String, Error>| line.as_ref().ok().cloned();
/// Laws::of(|| by_key(lines(), text)).assert();
/// ```
pub fn by_key<I, K, T>(iter: I, key: K) -> ByKey<I, K>
where
    I: Iterator,
    K: Fn(&I::Item) -> T,
{
    ByKey { iter, key }
}

impl<I, K, T> Iterator for ByKey<I, K>
where
    I: Iterator,
    K: Fn(&I::Item) -> T,
{
    type Item = T;

    fn next(&mut self) -> Option<T> {
        self.iter.next().as_ref().map(&self.key)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }

    fn nth(&mut self, n: usize) -> Option<T> {
        self.iter.nth(n).as_ref().map(&self.key)
    }

    fn find<P: FnMut(&T) -> bool>(&mut self, mut predicate: P) -> Option<T> {
        let key = &self.key;
        let found = self.iter.find(|item| predicate(&key(item)));
        found.as_ref().map(key)
    }

    fn position<P: FnMut(T) -> bool>(&mut self, mut predicate: P) -> Option<usize> {
        self.iter.position(|item| predicate((self.key)(&item)))
    }

    fn any<P: FnMut(T) -> bool>(&mut self, mut predicate: P) -> bool {
        self.iter.any(|item| predicate((self.key)(&item)))
    }

    fn all<P: FnMut(T) -> bool>(&mut self, mut predicate: P) -> bool {
        self.iter.all(|item| predicate((self.key)(&item)))
    }

    fn count(self) -> usize {
        self.iter.count()
    }

    fn last(self) -> Option<T> {
        self.iter.last().as_ref().map(self.key)
    }

    fn fold<B, F: FnMut(B, T) -> B>(self, init: B, mut f: F) -> B {
        let key = self.key;
        self.iter.fold(init, |all, item| f(all, key(&item)))
    }

    fn for_each<F: FnMut(T)>(self, mut f: F) {
        let key = self.key;
        self.iter.for_each(|item| f(key(&item)));
    }

    fn collect<B: FromIterator<T>>(self) -> B {
        let items: Vec<_> = self.iter.collect();
        items.iter().map(self.key).collect()
    }
}

impl<I, K, T> DoubleEndedIterator for ByKey<I, K>
where
    I: DoubleEndedIterator,
    K: Fn(&I::Item) -> T,
{
    fn next_back(&mut self) -> Option<T> {
        self.iter.next_back().as_ref().map(&self.key)
    }

    fn nth_back(&mut self, n: usize) -> Option<T> {
        self.iter.nth_back(n).as_ref().map(&self.key)
    }

    fn rfind<P: FnMut(&T) -> bool>(&mut self, mut predicate: P) -> Option<T> {
        let key = &self.key;
        let found = self.iter.rfind(|item| predicate(&key(item)));
        found.as_ref().map(key)
    }

    fn rfold<B, F: FnMut(B, T) -> B>(self, init: B, mut f: F) -> B {
        let key = self.key;
        self.iter.rfold(init, |all, item| f(all, key(&item)))
    }
}

impl<I, K, T> ExactSizeIterator for ByKey<I, K>
where
    I: ExactSizeIterator,
    K: Fn(&I::Item) -> T,
{
    fn len(&self) -> usize {
        self.iter.len()
    }
}

impl<I, K, T> FusedIterator for ByKey<I, K>
where
    I: FusedIterator,
    K: Fn(&I::Item) -> T,
{
}
