# lawful

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/lawful?style=social&logo=rust)](https://crates.io/crates/lawful)
[![crates.io downloads](https://img.shields.io/crates/d/lawful?style=social&logo=rust)](https://crates.io/crates/lawful)
[![docs.rs](https://img.shields.io/docsrs/lawful?style=social&logo=docsdotrs)](https://docs.rs/lawful)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/lawful/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/lawful/actions/workflows/ci.yml)

Prueba que tu iterador cumple lo que prometen `Iterator`, `DoubleEndedIterator`,
`ExactSizeIterator` y `FusedIterator`, y muestra las llamadas que lo rompen.

El compilador no revisa que tus `size_hint`, `nth`, `fold` o `len` coincidan con `next`.
Cuando no coinciden, la falla aparece lejos: un elemento que falta, un `len` equivocado,
una reserva de memoria enorme.

## Uso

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

Si alguien agrega un `nth` que empieza con `self.left -= n`, la prueba falla con:

```text
countdown::Countdown: no call may panic
     items: 5, 4, 3, 2, 1
     calls: nth(6)
  expected: no panic
     found: a panic: attempt to subtract with overflow
```

El iterador no tiene que ser `Clone`. `check` devuelve la falla en vez de entrar en
pánico, por ejemplo para usarlo dentro de `proptest`.

## Qué revisa

Los elementos que da `next` son la referencia. Los demás métodos tienen que coincidir con
ellos en un iterador nuevo y en cualquier punto posterior, y dejar el iterador donde deben.

| Trait | Métodos | Se declara con |
|---|---|---|
| `Iterator` | `size_hint`, `nth`, `find`, `position`, `any`, `all`, `count`, `last`, `fold`, `for_each`, `reduce`, `collect` | siempre |
| `DoubleEndedIterator` | `next_back`, `nth_back`, `rfind`, `rfold` | `.double_ended()` |
| `ExactSizeIterator` | `len`, `size_hint` | `.exact_size()` |
| `FusedIterator` | todos, después del final | `.fused()` |

Hasta 16 elementos, cada método se llama en cada punto con cada argumento, hasta uno más
allá del primero que encuentra el final. Los iteradores más largos se revisan en los
bordes, y en puntos y con secuencias de llamadas elegidos al azar, siempre los mismos.

## Antes de usarla

- **Declara cada trait que implementes.** Un programa no puede preguntar si un tipo los
  tiene, así que los que no nombres no se revisan.
- **Usa pocos elementos.** Cinco se revisan mejor que mil, y más rápido: una prueba tarda
  unos 15 ms con 5 elementos, 50 ms con 16 y 0.6 s con 1,000, sin optimizaciones.
- **Los iteradores que nunca terminan** necesitan `.first(n)`, que revisa solo el
  principio.
- **La función tiene que dar siempre los mismos elementos.** Si no, el mensaje lo dice.
- **Los elementos necesitan `PartialEq` y `Debug`.** Para los que no los tienen, o para
  `NaN`, que no es igual a sí mismo, usa `by_key(iter, |item| …)`. No uses `map`: no llama
  a tus `nth`, `count` y otros, y esconde 20 de los 34 errores de las pruebas.
- **Algunos adaptadores no siguen las reglas a propósito.** El `unique` de `itertools`
  conserva el primero de los repetidos según el extremo por el que se lee, así que cada
  extremo da elementos distintos.
- **Un método que nunca termina cuelga la prueba**, salvo que siga llamando a una función
  tuya. También lo hace un `nth(n)` que da `n` pasos aunque ya no haya elementos, porque
  `n` puede ser `usize::MAX`.
- **No revisa si los elementos son los correctos**, ni otros métodos que puedas escribir,
  como `min` o `sum`, ni el código `unsafe`. Para esto último, corre estas mismas pruebas
  con [Miri](https://github.com/rust-lang/miri).

## Alternativas

[`reltester`](https://crates.io/crates/reltester) revisa `PartialEq`, `PartialOrd`, `Ord` y
`Hash`, que esta biblioteca no revisa. También tiene una revisión más sencilla de
iteradores: `size_hint`, `count`, `last` y `next_back` de un iterador nuevo, y que uno
que es «fused» siga terminado.

## Cómo se prueba

- Un iterador con 34 errores distintos, uno a la vez. Se encuentran todos, con la
  regla que rompen y las llamadas que lo muestran.
- Un `nth` que falla con un solo argumento en un solo punto, en las 658 formas posibles
  con hasta 8 elementos. Se encuentran todas.
- 64 iteradores de la biblioteca estándar y sus adaptadores. Ninguno causa una falsa
  alarma.
- Un error real: el `pad_using` de `itertools` 0.14.0,
  [corregido en 0.15.0](https://github.com/rust-itertools/itertools/pull/1082).

## Versión mínima de Rust

Rust 1.88. La biblioteca no tiene dependencias.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/lawful/discussions) para las preguntas.

## Licencia

[lawful](https://github.com/fernandodilland/lawful) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
