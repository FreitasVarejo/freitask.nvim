//! Item 3: nome de projeto que começa por hífen, no `new`.

use crate::util::*;

const A_DOIS: &str = "projects/p/tasks/a-dois.md";
const A_DOIS_MD: &str = "> [!todo] Dois\n> [[projects/p/tasks/a-dois|a-dois]]\n";
const A_UM: &str = "projects/p/tasks/archived/done/a-um.md";
const A_UM_MD: &str = concat!(
    "> [!done] Um\n",
    "> [[projects/p/tasks/archived/done/a-um|a-um]]\n",
    "\n",
    "## Histórico\n",
    "\n",
    "- 2026-11-01 — arquivada em `archived/done` (feito)\n",
);
const A_TRES: &str = "projects/p/tasks/archived/dropped/a-tres.md";
const A_TRES_MD: &str = "> [!todo] Três\n> [[projects/p/tasks/archived/dropped/a-tres|a-tres]]\n";

/// `p` com `a-dois` ativa, `a-um` arquivada em `done` e `a-tres` em
/// `dropped`; `r` existe e está vazio. `status.json`
/// default, sem `CURRENT.md`, tudo envelhecido.
fn home_ids() -> tempfile::TempDir {
    let home = home_pequeno(&[(A_DOIS, A_DOIS_MD), (A_UM, A_UM_MD), (A_TRES, A_TRES_MD)]);
    pasta(home.path(), "projects/r/tasks");
    home
}

// ===========================================================================
// Item 3: projeto que começa por hífen
// ===========================================================================

#[test]
fn new_recusa_projeto_que_comeca_por_hifen_com_saida_1_e_nao_cria_nada() {
    let home = home_ids();
    let antes = fotografa(home.path());
    for projeto in ["--desc", "-x", "-", "--"] {
        let saida = roda(home.path(), &["new", "--", projeto, "a-xx", "t"]);
        recusa(
            &saida,
            1,
            &format!("nome de projeto não pode começar com hífen: \"{projeto}\""),
        );
    }
    nada_mudou(&antes, &fotografa(home.path()));
    assert_eq!(
        entradas(&vault(home.path()).join("projects")),
        vec!["p".to_string(), "r".to_string()],
        "nenhuma pasta de projeto nova"
    );
}

#[test]
fn new_recusa_projeto_com_hifen_que_ja_existe_como_pasta() {
    // A pasta `projects/--desc/tasks/` (o que o `new` de hoje cria) não abre
    // a porta: o nome segue recusado, e nada é gravado nela.
    let home = home_ids();
    pasta(home.path(), "projects/--desc/tasks");
    let antes = fotografa(home.path());
    let saida = roda(home.path(), &["new", "--", "--desc", "a-xx", "t"]);
    recusa(
        &saida,
        1,
        "nome de projeto não pode começar com hífen: \"--desc\"",
    );
    nada_mudou(&antes, &fotografa(home.path()));
    assert!(!existe(home.path(), "projects/--desc/tasks/a-xx.md"));
}
