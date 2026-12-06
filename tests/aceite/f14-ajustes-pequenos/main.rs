//! Aceite da fatia 14 — ajustes pequenos (task `ajustes-pequenos-do-freitask`
//! do vault, uma seção por item, e as decisões da orquestradora de 06/12).
//! Entram os itens 1, 2, 3, 8 e 9; os itens 4, 5, 6 e 7 só fecham mudando
//! aceites congelados das fatias 2, 3, 5 e 6 e ficam para o dono decidir.
//! O comportamento de hoje foi medido com o binário de `a99c19d` num HOME
//! temporário em 06/12; nenhum valor esperado aqui foi gerado do binário sob
//! teste.
//!
//! Módulos, um por grupo de itens:
//! - `texto`: título e descrição com quebra de linha em `new` e `set` (item
//!   1) e título vazio no `new` (item 2);
//! - `projeto`: projeto que começa por hífen, no `new` (item 3);
//! - `autolink`: os links da task para ela mesma num deslocamento (item 8);
//! - `pty`: a TUI limpa a tela ao abrir e ao voltar do editor (item 9).
//!
//! Convenções que já valiam e se afirmam aqui: erro em stderr com o prefixo
//! `freitask: `, stdout vazio numa recusa; saída 1 = recusa, 2 = uso
//! inválido; recusa não grava nada (nem pasta nova, nem o `CURRENT.md`),
//! mesmo com outra flag válida no mesmo comando.
//!
//! Decisões tomadas aqui, onde a spec não fecha:
//! - item 1: quebra é `\n` ou `\r`, em qualquer posição (inclusive no fim);
//!   com o campo quebrado E outra flag válida, a recusa é a do campo. Só um
//!   campo quebrado por comando: qual mensagem vence quando os dois quebram
//!   não se fixa;
//! - item 2: o critério de "vazio" é o do `set --title` medido em 06/12 —
//!   `''`, `'   '`, `'\t'` e `' \t '` são vazios;
//! - item 3: só o `new` se afirma (os "outros comandos que validam projeto
//!   pelo mesmo caminho" a spec não nomeia). Nomes `--desc`, `-x`, `-` e `--`,
//!   passados depois de `--`; a pasta `projects/--desc/tasks/` já existente
//!   (o que o `new` de hoje cria) também é recusada;
//! - item 8: o auto-link é reescrito exatamente como o link de outro arquivo
//!   (regra da orquestradora): no `rename`, o curto `[[auto-link]]` vira
//!   `[[auto-nova]]` e conta no aviso, como o de outro arquivo (medido). O
//!   aviso conta só os links do corpo (a linha 2 do bloco não conta, como
//!   hoje) e a própria task como arquivo;
//! - item 9: o terminal do teste imita o tmux com `alternate-screen off`
//!   tirando da saída as sequências de tela alternativa antes de dá-la ao
//!   `vt100`; "limpa" é nenhuma célula guardar o lixo depois que os três
//!   painéis aparecem.
//!
//! Fica de fora: `move`, `encerrar`, `reabrir` e `new-project` com nome que
//! começa por hífen (a spec não diz quais validam "pelo mesmo caminho").

mod autolink;
mod projeto;
mod pty;
mod texto;
mod util;
