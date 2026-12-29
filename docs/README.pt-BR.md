# lawful

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/lawful?style=social&logo=rust)](https://crates.io/crates/lawful)
[![crates.io downloads](https://img.shields.io/crates/d/lawful?style=social&logo=rust)](https://crates.io/crates/lawful)
[![docs.rs](https://img.shields.io/docsrs/lawful?style=social&logo=docsdotrs)](https://docs.rs/lawful)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/lawful/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/lawful/actions/workflows/ci.yml)

Testa se o seu iterador cumpre as promessas de `Iterator`, `DoubleEndedIterator`,
`ExactSizeIterator` e `FusedIterator`, e mostra as chamadas que as quebram.

O compilador não verifica se os seus `size_hint`, `nth`, `fold` ou `len` concordam com
`next`. Quando não concordam, a falha aparece longe dali: um item que falta, um `len`
errado, uma alocação enorme.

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

Se alguém adicionar um `nth` que começa com `self.left -= n`, o teste falha com:

```text
countdown::Countdown: no call may panic
     items: 5, 4, 3, 2, 1
     calls: nth(6)
  expected: no panic
     found: a panic: attempt to subtract with overflow
```

O iterador não precisa ser `Clone`. `check` devolve a violação em vez de entrar em pânico,
por exemplo para usá-lo dentro do `proptest`.

## O que verifica

Os itens que `next` dá são a referência. Os outros métodos têm de concordar com eles em um
iterador novo e em qualquer ponto posterior, e deixar o iterador onde devem.

| Trait | Métodos | Declarado com |
|---|---|---|
| `Iterator` | `size_hint`, `nth`, `find`, `position`, `any`, `all`, `count`, `last`, `fold`, `for_each`, `reduce`, `collect` | sempre |
| `DoubleEndedIterator` | `next_back`, `nth_back`, `rfind`, `rfold` | `.double_ended()` |
| `ExactSizeIterator` | `len`, `size_hint` | `.exact_size()` |
| `FusedIterator` | todos, depois do fim | `.fused()` |

Até 16 itens, cada método é chamado em cada ponto com cada argumento, até um além do
primeiro que encontra o fim. Iteradores mais longos são verificados nas bordas, e em pontos
e com sequências de chamadas escolhidos ao acaso, sempre os mesmos.

## Antes de usar

- **Declare cada trait que você implementa.** Um programa não pode perguntar se um tipo os
  tem, então os que você não nomear não são verificados.
- **Use poucos itens.** Cinco são verificados melhor do que mil, e mais rápido: um teste
  leva cerca de 15 ms com 5 itens, 50 ms com 16 e 0,6 s com 1.000, sem otimizações.
- **Iteradores que nunca terminam** precisam de `.first(n)`, que verifica só o começo.
- **A closure tem de dar sempre os mesmos itens.** Se não der, a mensagem avisa.
- **Os itens precisam de `PartialEq` e `Debug`.** Para os que não os têm, ou para `NaN`, que
  não é igual a si mesmo, use `by_key(iter, |item| …)`. Não use `map`: ele não chama os seus
  `nth`, `count` e outros, e esconde 20 dos 34 erros da suíte de testes.
- **Alguns adaptadores não seguem as regras de propósito.** O `unique` do `itertools` mantém
  o primeiro dos itens repetidos a partir da ponta por onde é lido, então cada ponta dá
  itens diferentes.
- **Um método que nunca retorna trava o teste**, a menos que continue chamando uma closure.
  O mesmo faz um `nth(n)` que dá `n` passos mesmo depois do fim, porque `n` pode ser
  `usize::MAX`.
- **Não verifica se os itens são os corretos**, nem outros métodos que você possa escrever,
  como `min` ou `sum`, nem código `unsafe`. Para este último, rode estes mesmos testes com
  [Miri](https://github.com/rust-lang/miri).

## Alternativas

[`reltester`](https://crates.io/crates/reltester) verifica `PartialEq`, `PartialOrd`, `Ord` e `Hash`, o que este crate não faz. Também
tem uma verificação mais simples de iteradores: `size_hint`, `count`, `last` e `next_back`
de um iterador novo, e que um que é fused continue terminado.

## Como é testado

- Um iterador com 34 erros diferentes, um de cada vez. Todos são encontrados, com a regra
  que quebram e as chamadas que o mostram.
- Um `nth` que erra com um único argumento em um único ponto, nas 658 formas possíveis com
  até 8 itens. Todas são encontradas.
- 64 iteradores da biblioteca padrão e seus adaptadores. Nenhum causa um falso alarme.
- Um erro real: o `pad_using` do `itertools` 0.14.0, [corrigido na 0.15.0](https://github.com/rust-itertools/itertools/pull/1082).

## Versão mínima de Rust suportada

Rust 1.88. O crate não tem dependências.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/lawful/discussions) para
perguntas.

## Licença

O [lawful](https://github.com/fernandodilland/lawful) é distribuído
sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
