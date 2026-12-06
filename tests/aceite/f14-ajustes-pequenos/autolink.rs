//! Item 8: deslocar a task (`archive`, `unarchive`, `move`, `rename`)
//! reescreve os wikilinks do corpo dela que apontam para o endereço antigo
//! dela, como reescreve os de outro arquivo do vault: a mesma forma, o mesmo
//! alias. Os links para outras tasks ficam; o link curto fica em `archive`,
//! `unarchive` e `move` e, no `rename`, é reescrito como o curto de outro
//! arquivo. O aviso conta os auto-links e a própria task como arquivo.
//! Depois, o `doctor` não acusa link pendurado.
//!
//! O esperado de cada auto-link é o que o deslocamento de hoje já grava nos
//! links de OUTRO arquivo (medido em 06/12 e congelado na fatia 4): o alvo
//! troca, o alias livre e o sufixo `#heading` ficam; no `rename`, o alias que
//! era o id antigo acompanha. A linha 2 do bloco não conta no aviso, como
//! hoje.

use crate::util::*;

const OUTRA: &str = "projects/p/tasks/outra.md";
const OUTRA_MD: &str = "> [!todo] Outra\n> [[projects/p/tasks/outra|outra]]\n";

/// O corpo com os três auto-links path-qualificados (com alias que é o id,
/// sem alias, embed com heading e alias livre), um link curto e um link para
/// outra task, no endereço `<base>` (`projects/p/tasks/auto-link`, ou outro).
fn corpo(base: &str) -> String {
    format!(
        "Ver [[{base}|auto-link]], [[{base}]], ![[{base}#Notas|apelido]], [[auto-link]] e [[projects/p/tasks/outra|outra]].\n"
    )
}

const ATIVA: &str = "projects/p/tasks/auto-link";
const ARQUIVADA: &str = "projects/p/tasks/archived/done/auto-link";

fn auto_ativa_md() -> String {
    format!(
        "> [!todo] Auto\n> [[{ATIVA}|auto-link]]\n\n{}",
        corpo(ATIVA)
    )
}

/// O vault: `p` com `auto-link` e `outra`; `q` vazio; os arquivos dados a
/// mais. `status.json` default, sem `CURRENT.md`, tudo envelhecido.
fn home_auto(auto_rel: &str, auto_md: &str, mais: &[(&str, &str)]) -> tempfile::TempDir {
    let mut arquivos: Vec<(&str, &str)> = vec![(auto_rel, auto_md), (OUTRA, OUTRA_MD)];
    arquivos.extend_from_slice(mais);
    let home = home_pequeno(&arquivos);
    pasta(home.path(), "projects/q/tasks");
    home
}

/// Afirma que o `doctor` não acha nada (nem link pendurado).
fn doctor_consistente(home: &std::path::Path) {
    let saida = roda(home, &["doctor"]);
    assert_eq!(
        (saida.codigo, saida.stdout.as_str(), saida.stderr.as_str()),
        (Some(0), CONSISTENTE, ""),
        "o doctor tinha de achar o vault consistente depois do deslocamento"
    );
}

#[test]
fn archive_reescreve_os_links_da_task_para_ela_mesma() {
    let home = home_auto(&format!("{ATIVA}.md"), &auto_ativa_md(), &[]);
    let saida = roda(home.path(), &["archive", "auto-link", "done"]);
    sucesso(
        &saida,
        &format!("{}\n", abs(home.path(), &format!("{ARQUIVADA}.md"))),
        &aviso_refs(3, 1),
    );
    assert_eq!(
        le(home.path(), &format!("{ARQUIVADA}.md")),
        format!(
            "> [!done] Auto\n> [[{ARQUIVADA}|auto-link]]\n\n{}\n## Histórico\n\n- 2026-12-06 — arquivada em `archived/done` (feito)\n",
            corpo(ARQUIVADA)
        )
    );
    assert_eq!(
        le(home.path(), OUTRA),
        OUTRA_MD,
        "link para outra task fica"
    );
    doctor_consistente(home.path());
}

#[test]
fn archive_reescreve_o_auto_link_como_o_link_de_outro_arquivo() {
    // Uma nota de fora com os mesmos três links: os dois arquivos acabam com
    // a mesma forma, e o aviso conta os seis links em dois arquivos.
    const NOTA: &str = "projects/p/notas.md";
    let nota_md = corpo(ATIVA);
    let home = home_auto(
        &format!("{ATIVA}.md"),
        &auto_ativa_md(),
        &[(NOTA, &nota_md)],
    );
    let saida = roda(home.path(), &["archive", "auto-link", "done"]);
    sucesso(
        &saida,
        &format!("{}\n", abs(home.path(), &format!("{ARQUIVADA}.md"))),
        &aviso_refs(6, 2),
    );
    let esperado = corpo(ARQUIVADA);
    assert_eq!(le(home.path(), NOTA), esperado, "a nota de fora");
    assert!(
        le(home.path(), &format!("{ARQUIVADA}.md")).contains(&format!("\n\n{esperado}\n")),
        "o corpo da própria task, igual à nota de fora:\n{}",
        le(home.path(), &format!("{ARQUIVADA}.md"))
    );
    doctor_consistente(home.path());
}

#[test]
fn unarchive_reescreve_os_links_da_task_para_ela_mesma() {
    let arquivada_md = format!(
        "> [!done] Auto\n> [[{ARQUIVADA}|auto-link]]\n\n{}\n## Histórico\n\n- 2026-11-01 — arquivada em `archived/done` (feito)\n",
        corpo(ARQUIVADA)
    );
    let home = home_auto(&format!("{ARQUIVADA}.md"), &arquivada_md, &[]);
    let saida = roda(home.path(), &["unarchive", "auto-link"]);
    sucesso(
        &saida,
        &format!("{}\n", abs(home.path(), &format!("{ATIVA}.md"))),
        &aviso_refs(3, 1),
    );
    assert_eq!(
        le(home.path(), &format!("{ATIVA}.md")),
        format!(
            "> [!check] Auto\n> [[{ATIVA}|auto-link]]\n\n{}\n## Histórico\n\n- 2026-11-01 — arquivada em `archived/done` (feito)\n- 2026-12-06 — desarquivada, de volta ao board\n",
            corpo(ATIVA)
        )
    );
    doctor_consistente(home.path());
}

#[test]
fn move_reescreve_os_links_da_task_para_ela_mesma() {
    const NO_Q: &str = "projects/q/tasks/auto-link";
    let home = home_auto(&format!("{ATIVA}.md"), &auto_ativa_md(), &[]);
    let saida = roda(home.path(), &["move", "auto-link", "q"]);
    sucesso(
        &saida,
        &format!("{}\n", abs(home.path(), &format!("{NO_Q}.md"))),
        &aviso_refs(3, 1),
    );
    assert_eq!(
        le(home.path(), &format!("{NO_Q}.md")),
        format!(
            "> [!todo] Auto\n> [[{NO_Q}|auto-link]]\n\n{}\n## Histórico\n\n- 2026-12-06 — movida de `p` para `q`\n",
            corpo(NO_Q)
        )
    );
    doctor_consistente(home.path());
}

#[test]
fn rename_reescreve_os_links_da_task_para_ela_mesma_e_o_alias_que_era_o_id() {
    // O auto-link é reescrito exatamente como o link de outro arquivo: no
    // `rename`, o curto `[[auto-link]]` de outro arquivo vira `[[auto-nova]]`
    // e conta no aviso (medido em 06/12), então o da própria task também.
    let home = home_auto(&format!("{ATIVA}.md"), &auto_ativa_md(), &[]);
    let saida = roda(home.path(), &["rename", "auto-link", "auto-nova"]);
    sucesso(
        &saida,
        &format!("{}\n", abs(home.path(), "projects/p/tasks/auto-nova.md")),
        &aviso_refs(4, 1),
    );
    assert_eq!(
        le(home.path(), "projects/p/tasks/auto-nova.md"),
        concat!(
            "> [!todo] Auto\n",
            "> [[projects/p/tasks/auto-nova|auto-nova]]\n",
            "\n",
            "Ver [[projects/p/tasks/auto-nova|auto-nova]], [[projects/p/tasks/auto-nova]], ",
            "![[projects/p/tasks/auto-nova#Notas|apelido]], [[auto-nova]] e ",
            "[[projects/p/tasks/outra|outra]].\n",
            "\n",
            "## Histórico\n",
            "\n",
            "- 2026-12-06 — renomeada de `auto-link` para `auto-nova`\n",
        )
    );
    doctor_consistente(home.path());
}
