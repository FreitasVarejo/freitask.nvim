//! Aceite da fatia 12 — o preview da TUI renderiza o markdown em vez de
//! mostrar as marcas cruas (task `preview-renderiza-markdown` do vault:
//! "Desenho fechado em 20/11", "Reconferido contra a TUI Rust em 21/11",
//! "Pronto quando" e a Q6, respondida A: o parágrafo reflui).
//!
//! Fala com o contrato em processo da fatia 7, `freitask::tui::{Sessao,
//! Pedido}` (decisão f7.1 de `docs/decisoes-da-reescrita.md`):
//! `Sessao::abrir(home, hoje)`, `tecla(KeyEvent) -> Pedido` e `tela(largura,
//! altura) -> Buffer`, e nada mais. Afirma o que a pessoa vê no painel do
//! preview em 100×30 (o texto da grade e, onde o estilo é o significado, o
//! cinza do frontmatter); nunca o estado interno nem a função de render.
//! Nenhum valor esperado aqui foi gerado do binário sob teste.
//!
//! Módulos: `preview` (a fixture com tudo o que o desenho cita, em duas
//! tasks, e um teste por critério do "Pronto quando") e `lote` (a cópia da
//! `lote-le-bloqueada-por` de antes da reconferência de 21/11).
//!
//! Decisões tomadas aqui, onde a task não fecha:
//! - o corpo do preview com tudo o que o desenho cita não cabe nas 27 linhas
//!   do painel, então a fixture é um vault com duas tasks em projetos
//!   diferentes; a segunda se mostra com `j` no painel de projetos (o foco
//!   começa nele e trocar de projeto seleciona a primeira task, fatia 7);
//! - "fora do bloco de código e da tabela" é: a linha do preview não traz o
//!   conteúdo de uma linha do bloco de código da fixture e, aparada, não
//!   começa por `|`. Fora delas, nenhuma linha traz `**`, crase, `[[`, `]]`
//!   ou `- [ ]`, nem começa (aparada) por `#`;
//! - "o cabeçalho continua mostrando título, fase e id" e "as linhas 1 a 3
//!   não aparecem" se afirmam juntos: o título, o id (alias do link da linha
//!   2) e a descrição (linha 3) aparecem uma vez só no preview, a do
//!   cabeçalho, e a fase está lá. A linha 4 vem com `▎` antes, na mesma linha;
//!   a cor do `▎` não se fixa;
//! - "cinza" é `Color::Gray` ou `Color::DarkGray`, em toda célula não branca
//!   das cinco linhas do frontmatter, inclusive as dos `---`;
//! - na task real, "a primeira tela já mostra o primeiro item" é o item
//!   inteiro, do `☐` à linha em branco ou à próxima caixa, com as quebras do
//!   painel trocadas por espaço. A linha em que ele cai não se fixa;
//! - o refluxo se prova por duas linhas curtas do mesmo parágrafo que, juntas,
//!   cabem nas 43 colunas: aparecem numa linha só, separadas por espaço.
//!
//! Fica de fora: o teste de propriedade "toda palavra segue no preview" (usa
//! a função pura, é da crate); os snapshots; a reavaliação do
//! `ctrl_d_e_ctrl_u_rolam_o_preview` (entrada 76 das decisões); as cores e
//! os estilos que o "Pronto quando" não pede (títulos em magenta e negrito,
//! código em amarelo, sublinhado dos links, negrito e itálico como estilo, a
//! cor da fase no `▎`); o recuo das listas; as linhas em branco seguidas
//! virando uma só.

mod lote;
mod preview;
mod util;
