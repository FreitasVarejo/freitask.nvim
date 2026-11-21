//! A task real que motivou o desenho: a `lote-le-bloqueada-por` de antes da
//! reconferência de 21/11, copiada byte a byte de
//! `vaultgit show e5a19b0:projects/workflow-ia/tasks/lote-le-bloqueada-por.md`.
//! Hoje, em 100×30, o texto só começa na 16ª linha do painel e o primeiro item
//! fica fora da primeira tela; renderizada, a tela já o mostra.

use crate::util::*;

pub const LOTE: &str = "projects/workflow-ia/tasks/lote-le-bloqueada-por.md";

pub const LOTE_MD: &str = r#"> [!tip] implementar: o lote lê o bloqueada-por em vez do texto da task
> [[projects/workflow-ia/tasks/lote-le-bloqueada-por|lote-le-bloqueada-por]]
> _21/11: desbloqueada pelo cutover; reconferir o refino contra o freitask Rust_


Sobra da
[[projects/workflow-ia/tasks/archived/done/dependencias-entre-tasks-no-freitask|dependencias-entre-tasks-no-freitask]],
fechada em 18/11 porque o resto entrou na reescrita
([[reescrita-do-freitask-spec]], §10.1).

Hoje a triagem da `/implementar` descobre "esta depende daquela" lendo o texto
da task (`~/dotfiles/agents/skills/implementar/SKILL.md`, classe **espera**), e
o `~/dotfiles/agents/skills/implementar/scripts/lote` conta os `- [ ]` com regex
(`checklist`, linha 85). Com o freitask reescrito, o `list --json` traz
`bloqueada_por`, `bloqueada`, `bloqueia` e `checklist`, e a spec já previu que o
`lote` passa a usar esses campos.

- [ ] O `lote` lê `bloqueada`, `bloqueada_por` e `checklist` do `freitask list --json`, sem regex sobre o arquivo.
- [ ] A triagem da `/implementar` classifica como **espera** a task com `bloqueada: true`, citando a bloqueadora e a fase dela.
- [ ] O teste do `lote` cobre task bloqueada por ativa, por arquivada (não bloqueia) e por id que não existe.

## Pronto quando

- Uma task com `bloqueada-por: [x]`, com `x` ativa, sai do `lote` como espera, sem nenhuma menção a `x` no texto dela.

## Para retomar

1. Feito em 21/11: a troca para o freitask reescrito
   ([[projects/workflow-ia/tasks/archived/done/reescrever-o-freitask|reescrever-o-freitask]]).
2. Reconferir o refino contra o `freitask list --json` do binário Rust.
3. Depois: `/implementar lote-le-bloqueada-por`.

Aberta em 18/11 numa sessão em `~/dotfiles`, branch `main`, no refino das tasks do workflow-ia.
"#;

/// O primeiro item, como o arquivo o escreve depois do `- [ ]`, sem as
/// crases do código.
const PRIMEIRO_ITEM: &str = "O lote lê bloqueada, bloqueada_por e checklist do freitask list --json, sem regex sobre o arquivo.";

#[test]
fn na_task_real_a_primeira_tela_ja_mostra_o_primeiro_item() {
    let home = home_com(&[(LOTE, LOTE_MD)]);
    let s = abre(home.path());
    let t = tela(&s);
    let linhas = linhas_do_preview(&t);
    assert!(
        linhas.iter().any(|l| l.contains("lote-le-bloqueada-por")),
        "o preview devia mostrar a lote-le-bloqueada-por:\n{}",
        t.texto()
    );
    let i = linhas
        .iter()
        .position(|l| l.contains('☐'))
        .unwrap_or_else(|| panic!("a primeira tela não mostra item nenhum:\n{}", preview(&t)));
    // O item, da caixa até a linha em branco, a próxima caixa ou o fim do
    // painel, com as quebras de linha do painel trocadas por espaço.
    let mut item = String::new();
    let (_, depois_da_caixa) = linhas[i].split_once('☐').expect("caixa");
    item.push_str(depois_da_caixa);
    for l in &linhas[i + 1..] {
        if l.trim().is_empty() || l.contains('☐') || l.contains('☑') {
            break;
        }
        item.push(' ');
        item.push_str(l);
    }
    let item = item.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(
        item,
        PRIMEIRO_ITEM,
        "a primeira tela mostra o primeiro item inteiro:\n{}",
        preview(&t)
    );
}
