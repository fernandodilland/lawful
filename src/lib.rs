//! Tests that your iterator keeps the promises of the traits of [`std::iter`].
//!
//! If you write your own [`size_hint`](Iterator::size_hint), [`nth`](Iterator::nth) or
//! [`fold`](Iterator::fold), or implement [`ExactSizeIterator`], the compiler does not
//! check that they agree with [`next`](Iterator::next). This does it, in a test:
//!
//! ```
//! use lawful::Laws;
//!
//! /// The numbers from `left` down to 1.
//! struct Countdown {
//!     left: usize,
//! }
//!
//! impl Iterator for Countdown {
//!     type Item = usize;
//!
//!     fn next(&mut self) -> Option<usize> {
//!         self.left = self.left.checked_sub(1)?;
//!         Some(self.left + 1)
//!     }
//!
//!     fn size_hint(&self) -> (usize, Option<usize>) {
//!         (self.left, Some(self.left))
//!     }
//! }
//!
//! impl ExactSizeIterator for Countdown {}
//!
//! Laws::of(|| Countdown { left: 5 }).exact_size().assert();
//! ```
//!
//! # What is checked
//!
//! The items that `next` gives are the reference. The other methods have to agree with
//! them on a new iterator and at any later point, and leave the iterator where they
//! should.
//!
//! | Trait | Methods | Declared with |
//! |---|---|---|
//! | [`Iterator`] | `size_hint`, `nth`, `find`, `position`, `any`, `all`, `count`, `last`, `fold`, `for_each`, `reduce`, `collect` | always |
//! | [`DoubleEndedIterator`] | `next_back`, `nth_back`, `rfind`, `rfold` | [`Laws::double_ended`] |
//! | [`ExactSizeIterator`] | `len`, `size_hint` | [`Laws::exact_size`] |
//! | [`FusedIterator`](std::iter::FusedIterator) | all of them, after the end | [`Laws::fused`] |
//!
//! Up to 16 items, each method is called at every point with every argument, up to one
//! beyond the first that finds the end. Longer iterators are checked at the edges, and at
//! points and with sequences of calls chosen at random, always the same ones. So **use a
//! few items**: a short iterator is checked better than a long one, and faster.
//!
//! Items need [`PartialEq`] and [`Debug`]. For those that do not have them, or for `NaN`,
//! which is not equal to itself, there is [`by_key`].
//!
//! # What is not checked
//!
//! - Other methods that you may have written yourself, such as `min`, `sum` or
//!   `partition`, and those that stable Rust does not let you write, such as `try_fold`.
//! - Whether the items are the right ones. Compare them with what you expect.
//! - Methods that never return: they hang the test, unless they keep calling a closure.
//!   So does an `nth(n)` that takes `n` steps even beyond the end, because `n` can be
//!   [`usize::MAX`].
//! - `unsafe` code. [Miri](https://github.com/rust-lang/miri) can do that while it runs
//!   these same tests.

mod by_key;
mod call;
mod items;
mod laws;
mod random;
mod run;
mod violation;

pub use by_key::{ByKey, by_key};
pub use laws::Laws;
pub use violation::{Rule, Violation};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
