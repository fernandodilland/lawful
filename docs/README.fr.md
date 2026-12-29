# lawful

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/lawful?style=social&logo=rust)](https://crates.io/crates/lawful)
[![crates.io downloads](https://img.shields.io/crates/d/lawful?style=social&logo=rust)](https://crates.io/crates/lawful)
[![docs.rs](https://img.shields.io/docsrs/lawful?style=social&logo=docsdotrs)](https://docs.rs/lawful)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/lawful/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/lawful/actions/workflows/ci.yml)

Teste que votre itérateur tient les promesses de `Iterator`, `DoubleEndedIterator`,
`ExactSizeIterator` et `FusedIterator`, et montre les appels qui les rompent.

Le compilateur ne vérifie pas que vos `size_hint`, `nth`, `fold` ou `len` concordent avec
`next`. Quand ce n'est pas le cas, la panne apparaît bien plus loin : un élément manquant,
un `len` faux, une allocation énorme.

## Utilisation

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

Si quelqu'un ajoute un `nth` qui commence par `self.left -= n`, le test échoue avec :

```text
countdown::Countdown: no call may panic
     items: 5, 4, 3, 2, 1
     calls: nth(6)
  expected: no panic
     found: a panic: attempt to subtract with overflow
```

L'itérateur n'a pas besoin d'être `Clone`. `check` renvoie la violation au lieu de paniquer,
par exemple pour l'utiliser dans `proptest`.

## Ce qui est vérifié

Les éléments que donne `next` servent de référence. Les autres méthodes doivent concorder
avec eux sur un itérateur neuf et à tout moment ultérieur, et laisser l'itérateur là où
elles le doivent.

| Trait | Méthodes | Déclaré avec |
|---|---|---|
| `Iterator` | `size_hint`, `nth`, `find`, `position`, `any`, `all`, `count`, `last`, `fold`, `for_each`, `reduce`, `collect` | toujours |
| `DoubleEndedIterator` | `next_back`, `nth_back`, `rfind`, `rfold` | `.double_ended()` |
| `ExactSizeIterator` | `len`, `size_hint` | `.exact_size()` |
| `FusedIterator` | toutes, après la fin | `.fused()` |

Jusqu'à 16 éléments, chaque méthode est appelée à chaque position avec chaque argument,
jusqu'à un de plus que le premier qui atteint la fin. Les itérateurs plus longs sont
vérifiés aux extrémités, ainsi qu'à des positions et avec des suites d'appels tirées au
hasard, toujours les mêmes.

## Avant de l'utiliser

- **Déclarez chaque trait que vous implémentez.** Un programme ne peut pas demander si un
  type les possède ; ceux que vous ne nommez pas ne sont donc pas vérifiés.
- **Utilisez peu d'éléments.** Cinq sont mieux vérifiés que mille, et plus vite : un test
  prend environ 15 ms avec 5 éléments, 50 ms avec 16 et 0,6 s avec 1 000, sans optimisation.
- **Les itérateurs qui ne finissent jamais** ont besoin de `.first(n)`, qui ne vérifie que
  le début.
- **La closure doit donner les mêmes éléments à chaque fois.** Sinon, le message le dit.
- **Les éléments ont besoin de `PartialEq` et de `Debug`.** Pour ceux qui ne les ont pas, ou
  pour `NaN`, qui n'est pas égal à lui-même, utilisez `by_key(iter, |item| …)`. N'utilisez
  pas `map` : il n'appelle pas vos `nth`, `count` et autres, et cache 20 des 34 erreurs de
  la suite de tests.
- **Certains adaptateurs enfreignent les règles à dessein.** Le `unique` de `itertools`
  garde le premier des éléments répétés depuis l'extrémité par laquelle on le lit ; les deux
  extrémités donnent donc des éléments différents.
- **Une méthode qui ne rend jamais la main bloque le test**, sauf si elle continue d'appeler
  une closure. De même pour un `nth(n)` qui fait `n` pas même après la fin, car `n` peut
  valoir `usize::MAX`.
- **Il ne vérifie pas si les éléments sont les bons**, ni les autres méthodes que vous
  pourriez écrire, comme `min` ou `sum`, ni le code `unsafe`. Pour ce dernier, lancez ces
  mêmes tests avec [Miri](https://github.com/rust-lang/miri).

## Alternatives

[`reltester`](https://crates.io/crates/reltester) vérifie `PartialEq`, `PartialOrd`, `Ord` et `Hash`, ce que ce crate ne fait pas. Il
propose aussi une vérification plus simple des itérateurs : `size_hint`, `count`, `last` et
`next_back` d'un itérateur neuf, et qu'un itérateur « fused » reste terminé.

## Comment il est testé

- Un itérateur avec 34 erreurs différentes, une à la fois. Toutes sont trouvées, avec la
  règle qu'elles enfreignent et les appels qui le montrent.
- Un `nth` faux pour un seul argument à une seule position, des 658 façons possibles jusqu'à
  8 éléments. Toutes sont trouvées.
- 64 itérateurs de la bibliothèque standard et leurs adaptateurs. Aucun ne provoque de
  fausse alerte.
- Une erreur réelle : le `pad_using` de `itertools` 0.14.0, [corrigé dans la 0.15.0](https://github.com/rust-itertools/itertools/pull/1082).

## Version minimale de Rust prise en charge

Rust 1.88. Le crate n'a aucune dépendance.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/lawful/discussions) pour
vos questions.

## Licence

[lawful](https://github.com/fernandodilland/lawful) est distribué
sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
