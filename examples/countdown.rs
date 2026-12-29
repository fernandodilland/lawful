//! An iterator with a mistake that is easy to make, and what the check says about it.
//!
//! ```sh
//! cargo run --example countdown
//! ```
use lawful::Laws;

/// The numbers from `left` down to 1.
struct Countdown {
    left: usize,
}

impl Iterator for Countdown {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        self.left = self.left.checked_sub(1)?;
        Some(self.left + 1)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }

    // Faster than calling `next` many times, but it should be a `saturating_sub`.
    fn nth(&mut self, n: usize) -> Option<usize> {
        self.left -= n;
        self.next()
    }
}

fn main() {
    if let Err(violation) = Laws::of(|| Countdown { left: 5 }).check() {
        println!("{violation}");
    }
}
