//! A bug that a widely used crate had: in itertools 0.14.0, the back of `pad_using`
//! ignored what had already been taken from the front. It was fixed in 0.15.0:
//! <https://github.com/rust-itertools/itertools/pull/1082>
use itertools::Itertools;
use lawful::{Laws, Rule};

#[test]
fn it_finds_the_bug_of_pad_using() {
    let violation = Laws::of(|| (0..2).pad_using(4, |i| i * 10))
        .double_ended()
        .check()
        .unwrap_err();
    println!("{violation}");
    assert_eq!(violation.rule(), Rule::Backward);
    assert_eq!(violation.calls(), "next, rfold");
}
