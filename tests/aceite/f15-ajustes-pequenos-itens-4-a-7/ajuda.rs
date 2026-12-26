//! Item 6: o `freitask set --help` e o `freitask help` listam as flags que o
//! `set` aceita, e o `freitask help` tem uma linha de uso para `show` e para
//! `version`. O texto em volta é livre; afirma-se a presença.

use std::collections::BTreeSet;

use crate::util::*;

/// As flags do `set` que a spec nomeia: as de hoje e a `--prioridade` do
/// item 7.
const FLAGS_DO_SET: [&str; 7] = [
    "status",
    "title",
    "desc",
    "volta-em",
    "prazo",
    "bloqueada-por",
    "prioridade",
];

/// As flags do `set` segundo o `help --json` (`value_flags` e `bool_flags`,
/// sem o `help`, que o aceite da fatia 6 deixa constar ou não) mais as que a
/// spec nomeia.
fn flags_do_set(home: &std::path::Path) -> BTreeSet<String> {
    let saida = roda(home, &["help", "--json"]);
    ok(&saida);
    let g = json(&saida);
    let set = &g["subcommands"]["set"];
    let mut out: BTreeSet<String> = FLAGS_DO_SET.iter().map(|s| s.to_string()).collect();
    for chave in ["value_flags", "bool_flags"] {
        for f in set[chave]
            .as_array()
            .unwrap_or_else(|| panic!("set.{chave} tem de ser array: {set}"))
        {
            let f = f
                .as_str()
                .unwrap_or_else(|| panic!("set.{chave}: item não é string: {f}"));
            if f != "help" {
                out.insert(f.to_owned());
            }
        }
    }
    out
}

/// Verdadeiro se `--<flag>` aparece no texto como flag inteira (o que vem
/// depois não continua o nome: nem letra, nem dígito, nem `-`).
fn cita_a_flag(texto: &str, flag: &str) -> bool {
    let agulha = format!("--{flag}");
    texto.match_indices(&agulha).any(|(i, _)| {
        !texto[i + agulha.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_alphanumeric() || c == '-')
    })
}

/// O parágrafo do `freitask help` que documenta o `set`: o trecho entre
/// linhas em branco que tem uma linha começando (depois do recuo) por
/// `freitask set`.
fn paragrafo_do_set(help: &str) -> String {
    let achados: Vec<&str> = help
        .split("\n\n")
        .filter(|p| {
            p.lines()
                .any(|l| l.trim_start().starts_with("freitask set "))
        })
        .collect();
    assert_eq!(
        achados.len(),
        1,
        "o `freitask help` tinha de ter um parágrafo do `set`; achei {}:\n{help}",
        achados.len()
    );
    achados[0].to_owned()
}

#[test]
fn set_help_lista_toda_flag_do_set() {
    let home = home_sem_vault();
    let flags = flags_do_set(home.path());
    for args in [&["set", "--help"][..], &["set", "-h"][..]] {
        let saida = roda(home.path(), args);
        ok(&saida);
        let faltam: Vec<&String> = flags
            .iter()
            .filter(|f| !cita_a_flag(&saida.stdout, f))
            .collect();
        assert!(
            faltam.is_empty(),
            "freitask {args:?} não lista {faltam:?}; stdout:\n{}",
            saida.stdout
        );
    }
}

#[test]
fn help_lista_toda_flag_do_set_no_trecho_do_set() {
    let home = home_sem_vault();
    let flags = flags_do_set(home.path());
    let saida = roda(home.path(), &["help"]);
    ok(&saida);
    let trecho = paragrafo_do_set(&saida.stdout);
    let faltam: Vec<&String> = flags.iter().filter(|f| !cita_a_flag(&trecho, f)).collect();
    assert!(
        faltam.is_empty(),
        "o trecho do `set` no `freitask help` não lista {faltam:?}:\n{trecho}"
    );
}

#[test]
fn help_tem_linha_de_uso_de_show_e_de_version() {
    let home = home_sem_vault();
    let saida = roda(home.path(), &["help"]);
    ok(&saida);
    for sub in ["show", "version"] {
        let prefixo = format!("freitask {sub}");
        let tem = saida.stdout.lines().any(|l| {
            let l = l.trim_start();
            l == prefixo || l.starts_with(&format!("{prefixo} "))
        });
        assert!(
            tem,
            "o `freitask help` não tem linha de uso de `freitask {sub}`:\n{}",
            saida.stdout
        );
    }
}
