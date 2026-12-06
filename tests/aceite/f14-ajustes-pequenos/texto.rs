//! Itens 1 e 2: título e descrição com quebra de linha (`new` e `set`) e
//! título vazio no `new`.

use crate::util::*;

const X: &str = "projects/alfa/tasks/x.md";
const X_MD: &str = "> [!todo] Xis\n> [[projects/alfa/tasks/x|x]]\n> _em curso_\n";

/// `alfa` com `x` (todo, com descrição); `beta` vazio; nenhum `gama`;
/// `status.json` default; sem `CURRENT.md`; tudo envelhecido.
fn home_base() -> tempfile::TempDir {
    let home = home_pequeno(&[(X, X_MD)]);
    pasta(home.path(), "projects/beta/tasks");
    home
}

const MSG_TITULO: &str = "o título não pode ter quebra de linha";
const MSG_DESC: &str = "a descrição não pode ter quebra de linha";
const MSG_VAZIO: &str = "o título não pode ficar vazio";

/// Os textos com quebra: `\n`, `\r`, `\r\n` no meio, e `\n` no fim.
const QUEBRADOS: [&str; 4] = [
    "linha1\nlinha2",
    "linha1\rlinha2",
    "linha1\r\nlinha2",
    "fim\n",
];

// ===========================================================================
// Item 1: quebra de linha
// ===========================================================================

#[test]
fn new_recusa_titulo_com_quebra_de_linha_com_saida_2_e_nao_cria_nada() {
    let home = home_base();
    let antes = fotografa(home.path());
    for titulo in QUEBRADOS {
        // Em projeto que existe e em projeto que ainda não existe.
        for projeto in ["beta", "gama"] {
            let saida = roda(home.path(), &["new", projeto, "nova", titulo]);
            recusa(&saida, 2, MSG_TITULO);
        }
    }
    nada_mudou(&antes, &fotografa(home.path()));
    assert!(!existe(home.path(), "projects/gama"));
    assert!(!existe(home.path(), "CURRENT.md"));
}

#[test]
fn new_recusa_descricao_com_quebra_de_linha_com_saida_2_e_nao_cria_nada() {
    let home = home_base();
    let antes = fotografa(home.path());
    for desc in QUEBRADOS {
        for projeto in ["beta", "gama"] {
            let saida = roda(
                home.path(),
                &["new", projeto, "nova", "Nova task", "--desc", desc],
            );
            recusa(&saida, 2, MSG_DESC);
        }
    }
    nada_mudou(&antes, &fotografa(home.path()));
    assert!(!existe(home.path(), "projects/gama"));
    assert!(!existe(home.path(), "CURRENT.md"));
}

#[test]
fn set_recusa_titulo_com_quebra_de_linha_com_saida_2_e_nao_grava() {
    let home = home_base();
    let antes = fotografa(home.path());
    for titulo in QUEBRADOS {
        recusa(
            &roda(home.path(), &["set", "x", "--title", titulo]),
            2,
            MSG_TITULO,
        );
        // Nem a outra flag, válida, se grava.
        recusa(
            &roda(
                home.path(),
                &["set", "x", "--status", "example", "--title", titulo],
            ),
            2,
            MSG_TITULO,
        );
    }
    nada_mudou(&antes, &fotografa(home.path()));
    assert_eq!(le(home.path(), X), X_MD);
}

#[test]
fn set_recusa_descricao_com_quebra_de_linha_com_saida_2_e_nao_grava() {
    let home = home_base();
    let antes = fotografa(home.path());
    for desc in QUEBRADOS {
        recusa(
            &roda(home.path(), &["set", "x", "--desc", desc]),
            2,
            MSG_DESC,
        );
        recusa(
            &roda(
                home.path(),
                &["set", "x", "--title", "Outro título", "--desc", desc],
            ),
            2,
            MSG_DESC,
        );
    }
    nada_mudou(&antes, &fotografa(home.path()));
    assert_eq!(le(home.path(), X), X_MD);
}

// ===========================================================================
// Item 2: título vazio no `new`
// ===========================================================================

#[test]
fn new_recusa_titulo_vazio_como_o_set_e_nao_cria_nada() {
    let home = home_base();
    let antes = fotografa(home.path());
    for projeto in ["beta", "gama"] {
        let saida = roda(home.path(), &["new", projeto, "nova", ""]);
        recusa(&saida, 2, MSG_VAZIO);
    }
    nada_mudou(&antes, &fotografa(home.path()));
    assert!(!existe(home.path(), "projects/gama"));
    assert!(!existe(home.path(), "projects/beta/tasks/nova.md"));
    assert!(!existe(home.path(), "CURRENT.md"));
}

#[test]
fn new_recusa_titulo_so_de_espacos_como_o_set_e_nao_cria_nada() {
    // O critério de "vazio" é o do `set --title`, medido em 06/12: `'   '` e
    // `'\t'` também são recusados lá, com a mesma mensagem.
    let home = home_base();
    let antes = fotografa(home.path());
    for titulo in ["   ", "\t", " \t "] {
        recusa(
            &roda(home.path(), &["set", "x", "--title", titulo]),
            2,
            MSG_VAZIO,
        );
        for projeto in ["beta", "gama"] {
            let saida = roda(home.path(), &["new", projeto, "nova", titulo]);
            recusa(&saida, 2, MSG_VAZIO);
        }
    }
    nada_mudou(&antes, &fotografa(home.path()));
    assert!(!existe(home.path(), "projects/gama"));
    assert!(!existe(home.path(), "CURRENT.md"));
}
