//! Aceite da fatia 15 — ajustes pequenos (task
//! `ajustes-pequenos-do-freitask` do vault), itens 4, 5, 6 e 7. Saíram do
//! rascunho da fatia 14 porque só fecham com a mudança de aceites congelados
//! das fatias 2, 3, 5 e 6, que o dono aprovou em 26/12 e que passa pela
//! reavaliação do contrato (`docs/decisoes-da-reescrita.md`). O
//! comportamento anterior foi medido com o binário de `a99c19d` num HOME
//! temporário em 06/12; nenhum valor esperado aqui foi gerado do binário sob
//! teste.
//!
//! Módulos:
//! - `id_em_outro_projeto`: `new` recusa o id que já existe em outro projeto,
//!   ativo ou arquivado (item 4);
//! - `vault_ausente`: `list`, `projects`, `show` e `doctor` sem
//!   `$HOME/ObsidianVault` (item 5);
//! - `ajuda`: as flags do `set` no `set --help` e no `help`, e as linhas de
//!   `show` e `version` no `help` (item 6);
//! - `prioridade`: `set --prioridade alta|normal` (item 7).
//!
//! Decisões tomadas aqui, onde a spec não fecha:
//! - item 4: o projeto de destino que não existe e o que existe vazio;
//!   arquivada em `done` e em `dropped`. O id que só existe num projeto
//!   encerrado não se fixa ("projeto ativo" na spec);
//! - item 5: "nada criado no disco" é o HOME seguir sem entrada nenhuma
//!   (nem `.local/`) nas leituras; no `doctor --fix`, que toma o lock fora do
//!   vault, afirma-se só que o vault não foi criado. `show <caminho absoluto>`
//!   também recusa com o vault ausente;
//! - item 6: "aparece" é `--<flag>` como flag inteira no texto. No
//!   `freitask help`, dentro do parágrafo (entre linhas em branco) que tem a
//!   linha `freitask set …`. As flags são as de `help --json` (`value_flags` e
//!   `bool_flags`, menos `help`) mais as sete que a spec nomeia, com
//!   `--prioridade`. "Linha de uso" de `show`/`version` é uma linha que, sem
//!   o recuo, começa por `freitask show`/`freitask version`;
//! - item 7: o arranjo no frontmatter é o do `--prazo` medido (chave nova no
//!   fim; frontmatter criado antes do bloco com `---\n…\n---\n\n`; troca no
//!   lugar; tirar a única chave tira o frontmatter). O stdout de um `set` que
//!   deu certo é o caminho absoluto da task. `normal` também tira um valor
//!   desconhecido e `alta` troca `Alta` no lugar. "Já no valor" afirma bytes
//!   e mtime da task, não do `CURRENT.md`. Com `--prioridade` e `--prazo`
//!   novos num comando só, a ordem das duas chaves não se fixa. `ALTA` entra
//!   entre os valores desconhecidos.
//!
//! Já passa antes da implementação, por ser a parte do item 5 que não muda:
//! `new_sem_vault_cria_o_vault_e_grava_a_task`.
//!
//! Fica de fora: o resto do que a spec diz que fica como está e já passa hoje
//! (vault vazio dá `[]`, `statuses`/`kebab`/`help`/`version` sem vault).

mod ajuda;
mod id_em_outro_projeto;
mod prioridade;
mod util;
mod vault_ausente;
