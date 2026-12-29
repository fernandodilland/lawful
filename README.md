# lawful

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/lawful?style=social&logo=rust)](https://crates.io/crates/lawful)
[![crates.io downloads](https://img.shields.io/crates/d/lawful?style=social&logo=rust)](https://crates.io/crates/lawful)
[![docs.rs](https://img.shields.io/docsrs/lawful?style=social&logo=docsdotrs)](https://docs.rs/lawful)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/lawful/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/lawful/actions/workflows/ci.yml)

Tests that your iterator keeps the promises of `Iterator`, `DoubleEndedIterator`,
`ExactSizeIterator` and `FusedIterator`, and shows the calls that break them.

The compiler does not check that your `size_hint`, `nth`, `fold` or `len` agree with
`next`. When they do not, the failure appears far away: a missing item, a wrong `len`, a
huge allocation.

## Usage

```sh
cargo add --dev lawful
```

```rust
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
}

impl ExactSizeIterator for Countdown {}

#[test]
fn countdown_keeps_its_promises() {
    Laws::of(|| Countdown { left: 5 }).exact_size().assert();
}
```

If someone adds an `nth` that starts with `self.left -= n`, the test fails with:

```text
countdown::Countdown: no call may panic
     items: 5, 4, 3, 2, 1
     calls: nth(6)
  expected: no panic
     found: a panic: attempt to subtract with overflow
```

The iterator does not have to be `Clone`. `check` returns the violation instead of
panicking, for example to use it inside `proptest`.

## What it checks

The items that `next` gives are the reference. The other methods have to agree with them
on a new iterator and at any later point, and leave the iterator where they should.

| Trait | Methods | Declared with |
|---|---|---|
| `Iterator` | `size_hint`, `nth`, `find`, `position`, `any`, `all`, `count`, `last`, `fold`, `for_each`, `reduce`, `collect` | always |
| `DoubleEndedIterator` | `next_back`, `nth_back`, `rfind`, `rfold` | `.double_ended()` |
| `ExactSizeIterator` | `len`, `size_hint` | `.exact_size()` |
| `FusedIterator` | all of them, after the end | `.fused()` |

Up to 16 items, each method is called at every point with every argument, up to one beyond
the first that finds the end. Longer iterators are checked at the edges, and at points and
with sequences of calls chosen at random, always the same ones.

## Before you use it

- **Declare every trait that you implement.** A program cannot ask whether a type has
  them, so the ones you do not name are not checked.
- **Use a few items.** Five are checked better than a thousand, and faster: a test takes
  about 15 ms with 5 items, 50 ms with 16 and 0.6 s with 1,000, without optimisations.
- **Iterators that never end** need `.first(n)`, which checks only the beginning.
- **The closure has to give the same items every time.** If it does not, the message says
  so.
- **Items need `PartialEq` and `Debug`.** For those that do not have them, or for `NaN`,
  which is not equal to itself, use `by_key(iter, |item| …)`. Do not use `map`: it does
  not call your `nth`, `count` and others, and hides 20 of the 34 mistakes of the test
  suite.
- **Some adapters do not follow the rules on purpose.** The `unique` of `itertools` keeps
  the first of the repeated items from the end that it is read from, so both ends give
  different items.
- **A method that never returns hangs the test**, unless it keeps calling a closure. So
  does an `nth(n)` that takes `n` steps even beyond the end, because `n` can be
  `usize::MAX`.
- **It does not check whether the items are the right ones**, nor other methods that you
  may write, such as `min` or `sum`, nor `unsafe` code. For the latter, run these tests
  with [Miri](https://github.com/rust-lang/miri).

## Alternatives

[`reltester`](https://crates.io/crates/reltester) checks `PartialEq`, `PartialOrd`, `Ord`
and `Hash`, which this crate does not. It also has a simpler check of iterators:
`size_hint`, `count`, `last` and `next_back` of a new iterator, and that a fused one stays
finished.

## How it is tested

- An iterator with 34 different mistakes, one at a time. All are found, with the rule
  that they break and the calls that show it.
- An `nth` that is wrong for a single argument at a single point, in the 658 possible
  ways with up to 8 items. All are found.
- 64 iterators of the standard library and their adapters. None causes a false alarm.
- A real mistake: the `pad_using` of `itertools` 0.14.0,
  [fixed in 0.15.0](https://github.com/rust-itertools/itertools/pull/1082).

## Minimum supported Rust version

Rust 1.88. The crate has no dependencies.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/lawful/discussions) for questions.

## License

[lawful](https://github.com/fernandodilland/lawful) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
