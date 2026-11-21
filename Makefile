# Alvos de verificação do freitask (spec da reescrita, §3). O agente roda estes
# alvos, nunca `cargo test` à mão: o runner não acusa seleção vazia e a sintaxe
# de filtro do cargo é fácil de errar.
#
# Todos exportam CI=true INSTA_UPDATE=no INSTA_FORCE_PASS=0: nenhum snapshot é
# aceito por acidente. HOME só é trocado pelos próprios testes.

export CI := true
export INSTA_UPDATE := no
export INSTA_FORCE_PASS := 0
export CARGO_TERM_COLOR := never

PROPTEST_CASES ?= 256
export PROPTEST_CASES

BIN := target/debug/freitask
# Jobs do cargo-mutants: 4 no notebook; menos onde a máquina engasga (pi01, 19/11).
MUTANTS_JOBS ?= 4
ORACULO := target/oraculo

.PHONY: check test test-longo aceite oraculo diff diff-oraculo mutantes portoes congelar baseline build help

help:
	@sed -n 's/^## //p' Makefile

## check       fmt + clippy (-D warnings; unwrap/expect negados fora de teste)
check:
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets -- -D warnings

## build       compila o binário freitask (target/debug/freitask)
build:
	cargo build -p freitask

## test        cargo test --workspace (unitários, propriedades, TUI); PROPTEST_CASES=256
test: build
	cargo test --workspace

## test-longo  o mesmo com PROPTEST_CASES=4096 e a semente impressa
test-longo: PROPTEST_CASES := 4096
test-longo: build
	@echo "PROPTEST_CASES=$(PROPTEST_CASES)"
	@# O código de saída é o do `cargo test`: um erro de compilação não tem
	@# `FAILED` nem `panicked` no log, e o grep sozinho o deixaria passar.
	@cargo test --workspace -- --nocapture >target/test-longo.log 2>&1; status=$$?; \
	  grep -E 'seed|test result|FAILED|panicked|^error' target/test-longo.log; \
	  if [ $$status -ne 0 ]; then echo "test-longo: cargo test saiu com $$status (log em target/test-longo.log)" >&2; fi; \
	  exit $$status

## aceite      os testes congelados de tests/aceite (crate aceite), inclusive schemas
aceite: build
	cargo test -p aceite --no-fail-fast

## oraculo     garante target/oraculo: worktree destacado da tag oraculo-lua (falha se a tag faltar)
oraculo:
	scripts/oraculo.sh $(ORACULO)

## diff        diferencial contra o oráculo Lua (precisa de nvim); DIFF_ARGS passa flags ao harness
diff: build oraculo
	cargo run -q -p diferencial -- --oraculo $(ORACULO) --novo $(BIN) $(DIFF_ARGS)

## diff-oraculo  o oráculo contra ele mesmo (prova o harness): A e B rodam o Lua
diff-oraculo: oraculo
	cargo run -q -p diferencial -- --oraculo $(ORACULO) --oraculo-vs-oraculo $(DIFF_ARGS)

## mutantes    cargo mutants no workspace (limiar: 0 missed em core; catraca no resto)
# TMPDIR em target/: o cargo-mutants copia a árvore para um temporário, e o
# /tmp desta máquina tem cota pequena (medido: "Disk quota exceeded").
mutantes: build
	mkdir -p target/tmp
	@# NOCOW: em btrfs o cargo-mutants copia a árvore por reflink, que não
	@# preserva o bit de execução, e os testes que rodam scripts/*.sh falhavam
	@# contra todo mutante (decisão 70). Com +C o reflink falha e ele cai na
	@# cópia comum. Fora de btrfs o chattr não se aplica.
	-@chattr +C target/tmp 2>/dev/null
	@# O cargo-mutants sai com 2 se sobra missed e 3 se há timeout, sem ler o
	@# baseline; quem julga é o --conferir, que confere missed e timeouts contra
	@# o baseline (decisão 75). Outras saídas derrubam.
	TMPDIR=$(CURDIR)/target/tmp cargo mutants --workspace --jobs $(MUTANTS_JOBS) --output target/mutants $(MUTANTS_ARGS); \
		s=$$?; [ $$s -eq 0 ] || [ $$s -eq 2 ] || [ $$s -eq 3 ] || exit $$s
	scripts/mutantes.sh --conferir

## portoes     tudo acima + hash de tests/aceite + catraca; grava PORTOES.md
portoes:
	scripts/portoes.sh

## congelar    FATIA=<nome>: leva .aceite-rascunho/<FATIA>/ para tests/aceite/<FATIA>/ e grava o hash
congelar:
	scripts/congelar.sh $(FATIA)

## baseline    regrava as catracas (contagem e mutantes) com os números atuais
baseline:
	scripts/catraca.sh --gravar
	scripts/mutantes.sh --gravar
