# lawful

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/lawful?style=social&logo=rust)](https://crates.io/crates/lawful)
[![crates.io downloads](https://img.shields.io/crates/d/lawful?style=social&logo=rust)](https://crates.io/crates/lawful)
[![docs.rs](https://img.shields.io/docsrs/lawful?style=social&logo=docsdotrs)](https://docs.rs/lawful)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/lawful/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/lawful/actions/workflows/ci.yml)

测试你的迭代器是否遵守 `Iterator`、`DoubleEndedIterator`、`ExactSizeIterator` 和 `FusedIterator` 的约定，并给出违反约定的调用。

编译器不会检查你的 `size_hint`、`nth`、`fold` 或 `len` 是否与 `next` 一致。不一致时，故障会出现在很远的地方：缺少一个元素、`len` 出错、分配了巨大的内存。

## 用法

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

如果有人添加了一个以 `self.left -= n` 开头的 `nth`，测试会失败并显示：

```text
countdown::Countdown: no call may panic
     items: 5, 4, 3, 2, 1
     calls: nth(6)
  expected: no panic
     found: a panic: attempt to subtract with overflow
```

迭代器不必实现 `Clone`。`check` 会返回违规信息而不是 panic，例如可以在 `proptest` 中使用。

## 检查内容

以 `next` 给出的元素为基准。无论是在新的迭代器上，还是在之后的任何位置，其他方法都必须与它一致，并让迭代器停在应在的位置。

| Trait | 方法 | 声明方式 |
|---|---|---|
| `Iterator` | `size_hint`, `nth`, `find`, `position`, `any`, `all`, `count`, `last`, `fold`, `for_each`, `reduce`, `collect` | 始终检查 |
| `DoubleEndedIterator` | `next_back`, `nth_back`, `rfind`, `rfold` | `.double_ended()` |
| `ExactSizeIterator` | `len`, `size_hint` | `.exact_size()` |
| `FusedIterator` | 结束之后的所有方法 | `.fused()` |

不超过 16 个元素时，会在每个位置用每个参数调用每个方法，参数最大到首个能到达末尾的值再加一。更长的迭代器则检查两端，以及随机选取的位置和调用序列，每次选取的都相同。

## 使用之前

- **声明你实现的每个 trait。** 程序无法询问一个类型是否实现了它们，所以没有写明的不会被检查。
- **使用少量元素。** 五个元素比一千个检查得更充分，也更快：在未优化的情况下，5 个元素的测试约需 15 ms，16 个约 50 ms，1,000 个约 0.6 s。
- **永不结束的迭代器**需要 `.first(n)`，它只检查开头部分。
- **闭包每次都必须给出相同的元素。** 否则，消息会指出这一点。
- **元素需要 `PartialEq` 和 `Debug`。** 对于没有实现它们的元素，或者不等于自身的 `NaN`，请使用 `by_key(iter, |item| …)`。不要用 `map`：它不会调用你的 `nth`、`count` 等方法，会掩盖测试套件 34 个错误中的 20 个。
- **有些适配器是有意不遵守规则的。** `itertools` 的 `unique` 会保留从读取端看到的第一个重复元素，因此两端给出的元素不同。
- **永不返回的方法会让测试卡住**，除非它不断调用某个闭包。即使越过末尾仍要走 `n` 步的 `nth(n)` 也是如此，因为 `n` 可能是 `usize::MAX`。
- **它不检查元素本身是否正确**，也不检查你可能编写的其他方法，例如 `min` 或 `sum`，也不检查 `unsafe` 代码。对于后者，请用 [Miri](https://github.com/rust-lang/miri) 运行同样的测试。

## 替代方案

[`reltester`](https://crates.io/crates/reltester) 检查 `PartialEq`、`PartialOrd`、`Ord` 和 `Hash`，本 crate 不检查这些。它也有较简单的迭代器检查：新迭代器的 `size_hint`、`count`、`last` 和 `next_back`，以及 fused 迭代器是否保持结束状态。

## 它是如何测试的

- 一个带有 34 种不同错误的迭代器，每次只启用一种。全部都能找到，并给出所违反的规则和相应的调用。
- 一个只在单个位置、单个参数上出错的 `nth`，覆盖 8 个元素以内的全部 658 种情况。全部都能找到。
- 标准库的 64 个迭代器及其适配器。没有一个引起误报。
- 一个真实的错误：`itertools` 0.14.0 的 `pad_using`，[已在 0.15.0 中修复](https://github.com/rust-itertools/itertools/pull/1082)。

## 最低支持的 Rust 版本

Rust 1.88。本 crate 没有任何依赖。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/lawful/discussions) 提问。

## 许可证

[lawful](https://github.com/fernandodilland/lawful) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
