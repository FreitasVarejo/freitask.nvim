//! Item 4: id que já existe em outro projeto, no `new`.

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
/// `dropped`; `r` existe e está vazio; `q` não existe. `status.json`
/// default, sem `CURRENT.md`, tudo envelhecido.
fn home_ids() -> tempfile::TempDir {
    let home = home_pequeno(&[(A_DOIS, A_DOIS_MD), (A_UM, A_UM_MD), (A_TRES, A_TRES_MD)]);
    pasta(home.path(), "projects/r/tasks");
    home
}

fn ja_existe(home: &std::path::Path, rel: &str) -> String {
    format!("já existe uma task com esse id: {}", abs(home, rel))
}

// ===========================================================================
// Item 4: id que já existe em outro projeto
// ===========================================================================

#[test]
fn new_recusa_id_ativo_em_outro_projeto_com_a_mensagem_do_mesmo_projeto() {
    let home = home_ids();
    let antes = fotografa(home.path());
    // `q` não existe (o `new` o criaria); `r` existe e está vazio.
    for projeto in ["q", "r"] {
        let saida = roda(home.path(), &["new", projeto, "a-dois", "t"]);
        recusa(&saida, 1, &ja_existe(home.path(), A_DOIS));
    }
    nada_mudou(&antes, &fotografa(home.path()));
    assert!(!existe(home.path(), "projects/q"));
    assert!(!existe(home.path(), "projects/r/tasks/a-dois.md"));
    assert!(!existe(home.path(), "CURRENT.md"));
}

#[test]
fn new_recusa_id_arquivado_em_outro_projeto_com_o_caminho_do_arquivado() {
    let home = home_ids();
    let antes = fotografa(home.path());
    for projeto in ["q", "r"] {
        recusa(
            &roda(home.path(), &["new", projeto, "a-um", "X"]),
            1,
            &ja_existe(home.path(), A_UM),
        );
        recusa(
            &roda(home.path(), &["new", projeto, "a-tres", "X"]),
            1,
            &ja_existe(home.path(), A_TRES),
        );
    }
    nada_mudou(&antes, &fotografa(home.path()));
    assert!(!existe(home.path(), "projects/q"));
    assert!(!existe(home.path(), "CURRENT.md"));
}
