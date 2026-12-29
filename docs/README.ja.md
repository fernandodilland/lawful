# lawful

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/lawful?style=social&logo=rust)](https://crates.io/crates/lawful)
[![crates.io downloads](https://img.shields.io/crates/d/lawful?style=social&logo=rust)](https://crates.io/crates/lawful)
[![docs.rs](https://img.shields.io/docsrs/lawful?style=social&logo=docsdotrs)](https://docs.rs/lawful)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/lawful/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/lawful/actions/workflows/ci.yml)

あなたのイテレータが `Iterator`、`DoubleEndedIterator`、`ExactSizeIterator`、`FusedIterator` の約束を守っているかをテストし、約束を破る呼び出しを示します。

コンパイラは、`size_hint`、`nth`、`fold`、`len` が `next` と一致するかを検査しません。一致しない場合、不具合は離れた場所に現れます。要素の欠落、誤った `len`、巨大なメモリ確保などです。

## 使い方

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

誰かが `self.left -= n` で始まる `nth` を追加すると、テストは次のように失敗します。

```text
countdown::Countdown: no call may panic
     items: 5, 4, 3, 2, 1
     calls: nth(6)
  expected: no panic
     found: a panic: attempt to subtract with overflow
```

イテレータが `Clone` である必要はありません。`check` はパニックせずに違反を返すので、たとえば `proptest` の中で使えます。

## 検査する内容

`next` が返す要素が基準です。ほかのメソッドは、新しいイテレータでも、その後のどの時点でも基準と一致し、イテレータを正しい位置に残さなければなりません。

| トレイト | メソッド | 宣言方法 |
|---|---|---|
| `Iterator` | `size_hint`, `nth`, `find`, `position`, `any`, `all`, `count`, `last`, `fold`, `for_each`, `reduce`, `collect` | 常に |
| `DoubleEndedIterator` | `next_back`, `nth_back`, `rfind`, `rfold` | `.double_ended()` |
| `ExactSizeIterator` | `len`, `size_hint` | `.exact_size()` |
| `FusedIterator` | 終端の後のすべて | `.fused()` |

16 要素までは、すべてのメソッドを、すべての位置で、終端に達する最初の引数より 1 つ大きい値までのすべての引数で呼び出します。それより長いイテレータは、両端と、無作為に選んだ位置および呼び出し列で検査します。選ばれるものは毎回同じです。

## 使う前に

- **実装したトレイトはすべて宣言してください。** 型がトレイトを持つかどうかをプログラムから問い合わせることはできないため、指定しなかったものは検査されません。
- **要素は少なくしてください。** 千個より 5 個のほうがよく検査でき、しかも高速です。最適化なしのテストは、5 要素で約 15 ms、16 要素で 50 ms、1,000 要素で 0.6 s かかります。
- **終わりのないイテレータ**には `.first(n)` が必要です。先頭部分だけを検査します。
- **クロージャは毎回同じ要素を返す必要があります。** そうでない場合は、メッセージで知らせます。
- **要素には `PartialEq` と `Debug` が必要です。** これらを持たない要素や、自分自身と等しくない `NaN` には、`by_key(iter, |item| …)` を使ってください。`map` は使わないでください。あなたの `nth` や `count` などを呼び出さないため、テストスイートの 34 個の誤りのうち 20 個を隠してしまいます。
- **意図的に規則に従わないアダプタもあります。** `itertools` の `unique` は、読み出す側の端から見て最初の重複要素を残すため、両端で異なる要素を返します。
- **戻ってこないメソッドがあると、テストは停止したままになります**。ただし、クロージャを呼び続ける場合は除きます。終端を過ぎても `n` 回進む `nth(n)` も同様です。`n` は `usize::MAX` になりうるからです。
- **要素そのものが正しいかは検査しません**。`min` や `sum` など、自分で書いたほかのメソッドや、`unsafe` コードも検査しません。後者については、同じテストを [Miri](https://github.com/rust-lang/miri) で実行してください。

## 代替手段

[`reltester`](https://crates.io/crates/reltester) は、このクレートが扱わない `PartialEq`、`PartialOrd`、`Ord`、`Hash` を検査します。イテレータについても、より簡単な検査があります。新しいイテレータの `size_hint`、`count`、`last`、`next_back` と、fused なイテレータが終了したままであることを調べます。

## テスト方法

- 34 種類の誤りを 1 つずつ入れたイテレータ。すべて、破った規則とそれを示す呼び出しとともに検出されます。
- 1 つの位置の 1 つの引数でだけ誤る `nth`。8 要素までの 658 通りすべてを検出します。
- 標準ライブラリのイテレータとアダプタ 64 個。誤検出はありません。
- 実際にあった誤り：`itertools` 0.14.0 の `pad_using`（[0.15.0 で修正済み](https://github.com/rust-itertools/itertools/pull/1082)）。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートはありません。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/lawful/discussions) をご利用ください。

## ライセンス

[lawful](https://github.com/fernandodilland/lawful) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
