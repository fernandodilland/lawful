# lawful

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/lawful?style=social&logo=rust)](https://crates.io/crates/lawful)
[![crates.io downloads](https://img.shields.io/crates/d/lawful?style=social&logo=rust)](https://crates.io/crates/lawful)
[![docs.rs](https://img.shields.io/docsrs/lawful?style=social&logo=docsdotrs)](https://docs.rs/lawful)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/lawful/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/lawful/actions/workflows/ci.yml)

Testet, ob dein Iterator die Versprechen von `Iterator`, `DoubleEndedIterator`,
`ExactSizeIterator` und `FusedIterator` hält, und zeigt die Aufrufe, die sie brechen.

Der Compiler prüft nicht, ob dein `size_hint`, `nth`, `fold` oder `len` mit `next`
übereinstimmt. Wenn nicht, zeigt sich der Fehler weit entfernt: ein fehlendes Element, ein
falsches `len`, eine riesige Speicherreservierung.

## Verwendung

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

Fügt jemand ein `nth` hinzu, das mit `self.left -= n` beginnt, schlägt der Test fehl mit:

```text
countdown::Countdown: no call may panic
     items: 5, 4, 3, 2, 1
     calls: nth(6)
  expected: no panic
     found: a panic: attempt to subtract with overflow
```

Der Iterator muss nicht `Clone` sein. `check` gibt die Verletzung zurück, statt eine Panic
auszulösen, zum Beispiel zur Verwendung in `proptest`.

## Was geprüft wird

Die Elemente, die `next` liefert, sind die Referenz. Die anderen Methoden müssen bei einem
neuen Iterator und an jeder späteren Stelle mit ihnen übereinstimmen und den Iterator dort
zurücklassen, wo er sein soll.

| Trait | Methoden | Angegeben mit |
|---|---|---|
| `Iterator` | `size_hint`, `nth`, `find`, `position`, `any`, `all`, `count`, `last`, `fold`, `for_each`, `reduce`, `collect` | immer |
| `DoubleEndedIterator` | `next_back`, `nth_back`, `rfind`, `rfold` | `.double_ended()` |
| `ExactSizeIterator` | `len`, `size_hint` | `.exact_size()` |
| `FusedIterator` | alle, nach dem Ende | `.fused()` |

Bis zu 16 Elementen wird jede Methode an jeder Stelle mit jedem Argument aufgerufen, bis zu
einem über das erste hinaus, das das Ende erreicht. Längere Iteratoren werden an den Rändern
geprüft sowie an zufällig gewählten Stellen und mit zufällig gewählten Aufruffolgen, immer
denselben.

## Bevor du es verwendest

- **Gib jedes Trait an, das du implementierst.** Ein Programm kann nicht fragen, ob ein Typ
  sie hat; was du nicht nennst, wird also nicht geprüft.
- **Nimm wenige Elemente.** Fünf werden besser geprüft als tausend, und schneller: Ein Test
  dauert etwa 15 ms mit 5 Elementen, 50 ms mit 16 und 0,6 s mit 1.000, ohne Optimierungen.
- **Iteratoren, die nie enden,** brauchen `.first(n)`, das nur den Anfang prüft.
- **Die Closure muss jedes Mal dieselben Elemente liefern.** Tut sie es nicht, sagt es die
  Meldung.
- **Elemente brauchen `PartialEq` und `Debug`.** Für solche, die sie nicht haben, oder für
  `NaN`, das sich selbst nicht gleich ist, nimm `by_key(iter, |item| …)`. Nimm nicht `map`:
  Es ruft deine `nth`, `count` und andere nicht auf und verdeckt 20 der 34 Fehler der
  Testsuite.
- **Manche Adapter halten sich absichtlich nicht an die Regeln.** Das `unique` von
  `itertools` behält das erste der wiederholten Elemente von dem Ende aus, von dem gelesen
  wird; beide Enden liefern also verschiedene Elemente.
- **Eine Methode, die nie zurückkehrt, lässt den Test hängen**, außer sie ruft weiter eine
  Closure auf. Das gilt auch für ein `nth(n)`, das selbst hinter dem Ende `n` Schritte macht,
  denn `n` kann `usize::MAX` sein.
- **Es prüft nicht, ob die Elemente die richtigen sind**, auch nicht andere Methoden, die du
  vielleicht schreibst, wie `min` oder `sum`, und keinen `unsafe`-Code. Für Letzteren lass
  dieselben Tests mit [Miri](https://github.com/rust-lang/miri) laufen.

## Alternativen

[`reltester`](https://crates.io/crates/reltester) prüft `PartialEq`, `PartialOrd`, `Ord` und `Hash`, was dieses Crate nicht tut. Es hat
auch eine einfachere Prüfung von Iteratoren: `size_hint`, `count`, `last` und `next_back`
eines neuen Iterators, und dass ein „fused“ Iterator beendet bleibt.

## Wie es getestet wird

- Ein Iterator mit 34 verschiedenen Fehlern, jeweils einem auf einmal. Alle werden gefunden,
  mit der Regel, die sie brechen, und den Aufrufen, die es zeigen.
- Ein `nth`, das für ein einziges Argument an einer einzigen Stelle falsch ist, auf alle 658
  möglichen Arten mit bis zu 8 Elementen. Alle werden gefunden.
- 64 Iteratoren der Standardbibliothek und ihre Adapter. Keiner löst einen Fehlalarm aus.
- Ein echter Fehler: das `pad_using` von `itertools` 0.14.0, [behoben in 0.15.0](https://github.com/rust-itertools/itertools/pull/1082).

## Minimal unterstützte Rust-Version

Rust 1.88. Das Crate hat keine Abhängigkeiten.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/lawful/discussions) für
Fragen.

## Lizenz

[lawful](https://github.com/fernandodilland/lawful) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
