//! Item 7: `freitask set <id> --prioridade alta|normal`.
//!
//! O arranjo no arquivo é o do `--prazo`, medido em 06/12 e congelado na
//! fatia 10a: a chave nova vai no fim do frontmatter; numa task sem
//! frontmatter, ele nasce antes do bloco (`---\n<chave>\n---\n\n`); uma chave
//! que já existe troca no lugar; tirar a única chave tira o frontmatter.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Value, json};

use crate::util::*;

/// `x`: frontmatter com chaves alheias (inclusive uma lista em várias
/// linhas), bloco com descrição e nota, corpo com checklist e histórico (o
/// `X_MD` da fatia 10a).
const X_MD: &str = concat!(
    "---\n",
    "aliases: []\n",
    "id: x\n",
    "tags:\n",
    "  - foo\n",
    "criado: 2026-01-01\n",
    "---\n",
    "\n",
    "> [!todo] Xis\n",
    "> [[projects/alfa/tasks/x|x]]\n",
    "> _em curso_\n",
    "> nota um\n",
    "\n",
    "## Notas Soltas\n",
    "\n",
    "- [ ] item\n",
    "\n",
    "## Histórico\n",
    "\n",
    "- 2026-01-01 — desarquivada, de volta ao board\n",
);

/// `y`: só o bloco, sem descrição, sem frontmatter.
const Y_MD: &str = "> [!example] Ypsilon\n> [[projects/alfa/tasks/y|y]]\n";

const X: &str = "projects/alfa/tasks/x.md";
const Y: &str = "projects/alfa/tasks/y.md";

/// `alfa` com `x` e `y`; `status.json` default; sem `CURRENT.md`; tudo
/// envelhecido.
fn home_base() -> tempfile::TempDir {
    home_pequeno(&[(X, X_MD), (Y, Y_MD)])
}

/// O mesmo, com `x` e `y` trocados pelos conteúdos dados.
fn home_com_tasks(x: &str, y: &str) -> tempfile::TempDir {
    home_pequeno(&[(X, x), (Y, y)])
}

/// `X_MD` com a linha dada acrescentada no fim do frontmatter.
fn x_com(linha: &str) -> String {
    X_MD.replace(
        "criado: 2026-01-01\n---\n",
        &format!("criado: 2026-01-01\n{linha}\n---\n"),
    )
}

/// `X_MD` com a linha dada logo depois do `id: x`.
fn x_com_depois_do_id(linha: &str) -> String {
    X_MD.replace("id: x\n", &format!("id: x\n{linha}\n"))
}

fn msg(valor: &str) -> String {
    format!("prioridade desconhecida: \"{valor}\" (use alta ou normal)")
}

/// A linha do `list --json` com esse `id`.
fn linha_do_list(home: &Path, id: &str) -> Value {
    let saida = roda(home, &["list", "--json"]);
    ok(&saida);
    let v = json(&saida);
    valida("list", &v);
    let achadas: Vec<Value> = v
        .as_array()
        .unwrap_or_else(|| panic!("o list --json tem de ser array: {v}"))
        .iter()
        .filter(|l| l["id"] == json!(id))
        .cloned()
        .collect();
    assert_eq!(achadas.len(), 1, "linhas com id {id}: {v}");
    achadas.into_iter().next().expect("uma")
}

fn show_json(home: &Path, id: &str) -> Value {
    let saida = roda(home, &["show", id, "--json"]);
    ok(&saida);
    let v = json(&saida);
    valida("show", &v);
    v
}

// ===========================================================================
// Grava
// ===========================================================================

#[test]
fn set_prioridade_alta_acrescenta_a_chave_no_fim_do_frontmatter() {
    let home = home_base();
    let saida = roda(home.path(), &["set", "x", "--prioridade", "alta"]);
    ok(&saida);
    assert_eq!(saida.stdout, format!("{}\n", abs(home.path(), X)));
    assert_eq!(le(home.path(), X), x_com("prioridade: alta"));
}

#[test]
fn set_prioridade_alta_cria_o_frontmatter_quando_falta_como_o_prazo() {
    // Medido em 06/12: `set --prazo` numa task sem frontmatter (como as que o
    // `new` cria) grava `---\nprazo: …\n---\n\n` antes do bloco.
    let home = home_base();
    let saida = roda(home.path(), &["set", "y", "--prioridade", "alta"]);
    ok(&saida);
    assert_eq!(saida.stdout, format!("{}\n", abs(home.path(), Y)));
    assert_eq!(
        le(home.path(), Y),
        format!("---\nprioridade: alta\n---\n\n{Y_MD}")
    );
}

#[test]
fn set_prioridade_alta_numa_task_criada_pelo_new() {
    let home = home_base();
    ok(&roda(home.path(), &["new", "alfa", "nova", "Nova task"]));
    ok(&roda(home.path(), &["set", "nova", "--prioridade", "alta"]));
    assert_eq!(
        le(home.path(), "projects/alfa/tasks/nova.md"),
        "---\nprioridade: alta\n---\n\n> [!todo] Nova task\n> [[projects/alfa/tasks/nova|nova]]\n\n"
    );
}

#[test]
fn set_prioridade_alta_troca_um_valor_desconhecido_no_lugar() {
    // É o conserto do `prioridade-desconhecida` do `doctor`.
    let home = home_com_tasks(&x_com_depois_do_id("prioridade: Alta"), Y_MD);
    ok(&roda(home.path(), &["set", "x", "--prioridade", "alta"]));
    assert_eq!(le(home.path(), X), x_com_depois_do_id("prioridade: alta"));
}

#[test]
fn set_prioridade_normal_tira_a_linha_e_mantem_as_outras_chaves() {
    let home = home_com_tasks(&x_com_depois_do_id("prioridade: alta"), Y_MD);
    let saida = roda(home.path(), &["set", "x", "--prioridade", "normal"]);
    ok(&saida);
    assert_eq!(saida.stdout, format!("{}\n", abs(home.path(), X)));
    assert_eq!(le(home.path(), X), X_MD);
}

#[test]
fn set_prioridade_normal_tira_o_frontmatter_que_esvazia() {
    let home = home_com_tasks(X_MD, &format!("---\nprioridade: alta\n---\n\n{Y_MD}"));
    ok(&roda(home.path(), &["set", "y", "--prioridade", "normal"]));
    assert_eq!(le(home.path(), Y), Y_MD);
}

#[test]
fn set_prioridade_normal_tira_tambem_um_valor_desconhecido() {
    let home = home_com_tasks(&x_com_depois_do_id("prioridade: urgente"), Y_MD);
    ok(&roda(home.path(), &["set", "x", "--prioridade", "normal"]));
    assert_eq!(le(home.path(), X), X_MD);
}

// ===========================================================================
// Já no valor pedido: não grava
// ===========================================================================

#[test]
fn set_prioridade_ja_no_valor_pedido_nao_grava_a_task() {
    let home = home_com_tasks(&x_com("prioridade: alta"), Y_MD);
    let antes_x = le(home.path(), X);
    let antes_y = le(home.path(), Y);

    // `x` já é alta; `y` já é normal (sem a linha).
    ok(&roda(home.path(), &["set", "x", "--prioridade", "alta"]));
    ok(&roda(home.path(), &["set", "y", "--prioridade", "normal"]));

    assert_eq!(le(home.path(), X), antes_x, "x: bytes");
    assert_eq!(le(home.path(), Y), antes_y, "y: bytes");
    assert_eq!(mtime(home.path(), X), antigo(), "x: o mtime não pode mudar");
    assert_eq!(mtime(home.path(), Y), antigo(), "y: o mtime não pode mudar");
}

// ===========================================================================
// Valor desconhecido: saída 2, nada gravado
// ===========================================================================

#[test]
fn set_prioridade_com_valor_desconhecido_sai_2_e_nao_grava() {
    let home = home_base();
    let antes = fotografa(home.path());
    for valor in ["", "Alta", "ALTA", "baixa", "urgente"] {
        for id in ["x", "y"] {
            recusa(
                &roda(home.path(), &["set", id, "--prioridade", valor]),
                2,
                &msg(valor),
            );
        }
    }
    nada_mudou(&antes, &fotografa(home.path()));
}

#[test]
fn set_prioridade_desconhecida_nao_grava_nem_a_outra_flag_valida() {
    let home = home_base();
    let antes = fotografa(home.path());
    for (args, valor) in [
        (
            &["set", "y", "--status", "tip", "--prioridade", "baixa"][..],
            "baixa",
        ),
        (
            &[
                "set",
                "y",
                "--prioridade",
                "urgente",
                "--prazo",
                "2026-12-24",
            ][..],
            "urgente",
        ),
        (
            &["set", "x", "--title", "Outro", "--prioridade", ""][..],
            "",
        ),
        (
            &[
                "set",
                "x",
                "--prioridade",
                "Alta",
                "--volta-em",
                "2026-12-30",
            ][..],
            "Alta",
        ),
    ] {
        recusa(&roda(home.path(), args), 2, &msg(valor));
    }
    nada_mudou(&antes, &fotografa(home.path()));
}

// ===========================================================================
// Combina com as outras flags; leitura; gramática
// ===========================================================================

#[test]
fn set_prioridade_combina_com_as_outras_flags_num_comando_so() {
    let home = home_base();
    let saida = roda(
        home.path(),
        &[
            "set",
            "y",
            "--status",
            "tip",
            "--title",
            "Ypsilon novo",
            "--prioridade",
            "alta",
            "--prazo",
            "2026-12-24",
        ],
    );
    ok(&saida);
    let gravado = le(home.path(), Y);
    // A ordem entre as duas chaves novas não se fixa.
    let (fm, resto) = gravado
        .strip_prefix("---\n")
        .and_then(|s| s.split_once("---\n"))
        .unwrap_or_else(|| panic!("y tinha de ganhar frontmatter:\n{gravado}"));
    let chaves: BTreeSet<&str> = fm.lines().collect();
    assert_eq!(
        chaves,
        BTreeSet::from(["prazo: 2026-12-24", "prioridade: alta"]),
        "frontmatter:\n{gravado}"
    );
    assert_eq!(
        resto,
        "\n> [!tip] Ypsilon novo\n> [[projects/alfa/tasks/y|y]]\n"
    );
}

#[test]
fn list_json_e_show_json_mostram_a_prioridade_gravada() {
    let home = home_base();
    assert_eq!(linha_do_list(home.path(), "y")["prioridade"], Value::Null);

    ok(&roda(home.path(), &["set", "y", "--prioridade", "alta"]));
    assert_eq!(linha_do_list(home.path(), "y")["prioridade"], json!("alta"));
    assert_eq!(show_json(home.path(), "y")["prioridade"], json!("alta"));

    ok(&roda(home.path(), &["set", "y", "--prioridade", "normal"]));
    assert_eq!(linha_do_list(home.path(), "y")["prioridade"], Value::Null);
    assert_eq!(show_json(home.path(), "y")["prioridade"], Value::Null);
}

#[test]
fn help_json_lista_prioridade_entre_as_flags_de_valor_do_set() {
    let home = home_sem_vault();
    let saida = roda(home.path(), &["help", "--json"]);
    ok(&saida);
    let g = json(&saida);
    valida("help", &g);
    let set = &g["subcommands"]["set"];
    let de_valor: Vec<&str> = set["value_flags"]
        .as_array()
        .unwrap_or_else(|| panic!("set.value_flags tem de ser array: {set}"))
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        de_valor.contains(&"prioridade"),
        "set.value_flags: {de_valor:?}"
    );
    let booleanas: Vec<&str> = set["bool_flags"]
        .as_array()
        .unwrap_or_else(|| panic!("set.bool_flags tem de ser array: {set}"))
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        !booleanas.contains(&"prioridade"),
        "prioridade leva valor: {booleanas:?}"
    );
}
