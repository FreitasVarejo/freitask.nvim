# PORTOES.md — gerado por `make portoes` em 2026-11-20T19:24:42-03:00 no commit d976ef5

| portão | estado | tempo | comando |
| --- | --- | --- | --- |
| check | verde | 1s | `make check` |
| test | verde | 34s | `make test` |
| hash-aceite | verde | 0s | `scripts/hash-aceite.sh --conferir` |
| aceite | verde | 28s | `make aceite` |
| diff | verde | 97s | `make diff` |
| mutantes | verde | 2275s | `make mutantes` |
| catraca | verde | 1s | `scripts/catraca.sh` |

## Aceite congelado

- hash: 96c0c2933320af0e595a979f6c8109b9bdb81f7383e2da0818f8d2fe9f0c0165
- `git diff --stat aceite/f0-fundacao..HEAD -- tests/aceite`:  45 files changed, 25003 insertions(+), 24 deletions(-)

## Catraca

```
catraca: testes=1294 asserts=2839
catraca: delta testes=76 asserts=199
```

## Mutação

```
mutantes: caught=0 missed=8 (core=0, resto=8) timeout=12 unviable=0
sobreviventes:
  crates/freitask/src/cli.rs:740:82: replace > with >= in gramatica
  crates/freitask/src/usage.rs:156:19: replace < with <= in trecho
  crates/freitask/src/usage.rs:152:15: replace > with >= in trecho
  crates/freitask/src/usage.rs:156:15: replace + with - in trecho
  crates/freitask/src/usage.rs:156:15: replace + with * in trecho
  crates/freitask/src/tui/laco.rs:36:13: delete match arm Event::Resize(largura, altura) in laco
  crates/freitask/src/tui/laco.rs:27:34: replace match guard tecla.kind == KeyEventKind::Press with true in laco
  crates/freitask/src/tui/sessao.rs:115:9: replace Sessao::redimensionou with ()
```

## Diferencial

```
diferencial: oráculo vs binário; relatório em target/diferencial/relatorio.md
cenários: 290 rodados, 12 pulados
divergências: 65186 no total, 65186 cobertas, 0 fora da lista
entradas: exercitadas [D1, D2, D3, D4, D5, D7, D10, D8], não exercitadas []
```

Relatório completo: `target/diferencial/relatorio.md`.

## Testes

```
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
test result: ok. 116 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.14s
test result: ok. 101 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.05s
test result: ok. 103 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.05s
test result: ok. 118 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.09s
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.04s
test result: ok. 64 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 57 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.03s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 125 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.34s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 247 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
test result: ok. 35 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.55s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.59s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.80s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
