//! Aceite da fatia 13 — seleção múltipla na TUI (task
//! `selecao-multipla-de-tasks` do vault: "A TUI Rust hoje", o checklist,
//! "Pronto quando" e as Q2 a Q5, respondidas pelo dono em 21/11; entrada 78
//! de `docs/decisoes-da-reescrita.md` e o veredito dela).
//!
//! Fala com o contrato em processo da fatia 7, `freitask::tui::{Sessao,
//! Pedido}` (decisão f7.1): `Sessao::abrir(home, hoje)`, `tecla(KeyEvent) ->
//! Pedido` e `tela(largura, altura) -> Buffer`; e com o binário num
//! pseudoterminal, com um Neovim de verdade como pai e um `$EDITOR` falso.
//! Afirma o que a pessoa vê (a grade e, onde a cor é o significado, a da
//! barra), o que o vault guarda e o que o Neovim pai fica tendo; nunca o
//! estado interno. Nenhum valor esperado aqui foi gerado do binário sob
//! teste: o conteúdo gravado pelo `s` é o que a fatia 7 fixou (só o callout
//! muda).
//!
//! Módulos: `marcas` (`Tab`/`S-Tab`, a `●`, a contagem, a ajuda e a vida das
//! marcas), `abrir` (o pedido de abrir várias, em processo), `fase` (o `s` em
//! lote) e `pty` (o efeito de abrir várias, de ponta a ponta).
//!
//! Decisões do briefing que fecham o que a task deixa aberto:
//! - `Tab` no painel de tasks marca ou desmarca a do cursor e desce; `S-Tab`
//!   marca ou desmarca e sobe. Nos projetos, os dois vão às tasks; a volta é
//!   por `h`/`←`;
//! - a marcada leva `●` na linha, depois da coluna do `!` e antes do ícone;
//!   só ela;
//! - o título das tasks só conta com alguma marca visível, `N marcadas` para
//!   N ≥ 2; sem marca, é o de hoje. O singular não se fixa;
//! - a ajuda: `h/l ←/→  trocar de painel` e logo depois `Tab / S-Tab  marcar
//!   e descer / subir`;
//! - com marcas, `Enter`/`e` pedem `Pedido::AbrirVarios(Vec<PathBuf>)`, com as
//!   marcadas visíveis na ordem da lista;
//! - com marcas, `s` aplica a fase a todas as marcadas visíveis, segue depois
//!   de uma recusa; a barra diz `fase: <Fase>: K de N` e, com recusa, `fase:
//!   <Fase>: K de N · <id>: <motivo>` em vermelho. A que já estava na fase
//!   conta como feita, sem gravar;
//! - trocar de projeto e `Esc` limpam as marcas; elas são por id e
//!   sobrevivem ao reler e ao `s` em lote; a escondida pelo `/`, `A` ou `S`
//!   segue marcada, mas `Enter`, `e`, `s` e a contagem só olham as visíveis.
//!
//! Decisões tomadas aqui:
//! - `Pedido::AbrirVarios` ainda não existe no crate, e o teste não a pode
//!   nomear sem deixar de compilar. O pedido se confere pelo `Debug`
//!   derivado do `Pedido`: `format!("{p:?}") ==
//!   format!("AbrirVarios({:?})", caminhos)`, que é o que o `#[derive(Debug)]`
//!   dá para `AbrirVarios(Vec<PathBuf>)`. Fixa o nome, a forma (uma tupla com
//!   um `Vec<PathBuf>`) e os caminhos absolutos, na ordem;
//! - o cursor nas pontas da lista não se fixa: nenhum teste lê onde o cursor
//!   fica depois de um `Tab` na última linha ou de um `S-Tab` na primeira;
//! - "a barra conta" sem recusa é o texto exato e qualquer cor que não o
//!   vermelho; com recusa, o prefixo até `<id>: ` e um motivo não vazio, em
//!   vermelho. O motivo é do motor e não se fixa. A recusa se provoca
//!   apagando do disco o arquivo da marcada do meio depois de marcá-la (o
//!   `set` dela não acha a task); as marcadas são as que estavam visíveis
//!   quando o `s` foi confirmado;
//! - o pick do lote se acha pela moldura em volta das fases que ele
//!   oferece, não pelo título, que o lote não fixa; a fase se escolhe pelo
//!   nome, andando com `j`/`k` a partir da que vier em destaque;
//! - o cursor se lê, como na fatia 7, pela única linha com fundo (ou
//!   inversão) diferente do resto do painel: a `●` e a linha marcada não
//!   podem ganhar fundo próprio;
//! - "sem gravar" é bytes e mtime iguais (a foto da fatia 7);
//! - "sem coluna fixa" é: as linhas sem marca não mudam quando outra é
//!   marcada;
//! - ir aos projetos e voltar sem trocar de projeto não limpa as marcas (só
//!   a troca e o `Esc` limpam);
//! - só com marcas escondidas, `e` é o de sem marca: o `Pedido::Abrir` da
//!   task do cursor;
//! - dentro do Neovim, o pai é um `nvim --headless --clean --listen` de
//!   verdade (o `nvim` do `PATH` do teste), com um float em foco; "fecha o
//!   float" é não sobrar janela flutuante, "abre como buffers" é os dois
//!   arquivos (e só eles) entre os buffers listados com nome, e "foca a
//!   primeira" é o buffer atual. A TUI sai com 0, como no abrir de uma da
//!   fatia 7. Fora do Neovim, o `$EDITOR` recebe os caminhos absolutos, um
//!   argumento por arquivo, na ordem da lista.
//!
//! Fica de fora: o que não muda sem marca (`Enter`, `e`, `s` da fatia 7, que
//! os aceites de lá provam); a forma do singular da contagem; o título e o
//! destaque inicial do pick do lote; a cor da barra sem recusa além de "não
//! vermelho"; a marca em 60×15; o estudo dos outros atalhos do picker do
//! LazyVim, que a task tira; a entrada nas decisões e os snapshots, que são
//! do implementador.

mod abrir;
mod fase;
mod marcas;
mod pty;
mod util;
