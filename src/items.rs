//! What the iterator should do, according to the items that `next` gave.
use crate::call::{Call, Side};

/// The items of a new iterator.
#[derive(Debug)]
pub(crate) struct Items<T> {
    /// In the order of `next`.
    pub(crate) front: Vec<T>,
    /// In the order of `next_back`, only if there are more items than those in `front`.
    pub(crate) back: Vec<T>,
    /// Whether `front` has all of them.
    pub(crate) complete: bool,
}

/// How much of the iterator has been consumed.
#[derive(Debug)]
pub(crate) struct State<'a, T> {
    items: &'a Items<T>,
    front: usize,
    back: usize,
    /// Whether a call has already found the end.
    pub(crate) ended: bool,
}

/// What a call should do.
#[derive(Debug)]
pub(crate) struct Expected<'a, T> {
    /// The item that it returns, if it returns one.
    pub(crate) item: Option<&'a T>,
    /// How many items it takes.
    pub(crate) taken: usize,
}

impl<'a, T> State<'a, T> {
    pub(crate) fn new(items: &'a Items<T>) -> Self {
        Self {
            items,
            front: 0,
            back: 0,
            ended: false,
        }
    }

    pub(crate) fn complete(&self) -> bool {
        self.items.complete
    }

    /// How many items are left. If the items are not complete, how many are known.
    pub(crate) fn left(&self) -> usize {
        self.items.front.len() - self.front - self.back
    }

    /// The item at a distance from one end, among those left.
    pub(crate) fn peek(&self, side: Side, distance: usize) -> Option<&'a T> {
        if distance >= self.left() {
            return None;
        }
        let Items { front, back, .. } = self.items;
        match side {
            Side::Front => front.get(self.front + distance),
            Side::Back if self.items.complete => front.iter().rev().nth(self.back + distance),
            Side::Back => back.get(self.back + distance),
        }
    }

    /// Whether the documentation says what the call does at this point.
    pub(crate) fn allows(&self, call: Call, fused: bool) -> bool {
        match call.wanted() {
            _ if self.ended && !fused => false,
            _ if self.items.complete => true,
            Some(wanted) => wanted <= self.left(),
            None => false,
        }
    }

    pub(crate) fn expect(&self, call: Call) -> Expected<'a, T> {
        let left = self.left();
        let wanted = call.wanted().unwrap_or(left);
        Expected {
            item: wanted
                .checked_sub(1)
                .and_then(|distance| self.peek(call.side(), distance)),
            taken: wanted.min(left),
        }
    }

    pub(crate) fn advance(&mut self, call: Call) {
        let left = self.left();
        let taken = call.wanted().map_or(left, |wanted| wanted.min(left));
        match call.side() {
            Side::Front => self.front += taken,
            Side::Back => self.back += taken,
        }
        self.ended |= call.wanted().is_none_or(|wanted| wanted > left);
    }
}
