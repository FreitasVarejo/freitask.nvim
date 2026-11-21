//! A borda da CLI que só o binário de verdade mostra: `kebab --help` e a
//! falha de gravação do `doctor --fix`. Roda o binário com um HOME temporário.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

fn freitask(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_freitask"))
        .args(args)
        .env_clear()
        .env("HOME", home)
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("FREITASK_TODAY", "2026-11-10")
        .current_dir(home)
        .output()
        .unwrap()
}

/// O começo do trecho do `kebab` no usage (`usage::trecho("kebab")`).
const TRECHO_DO_KEBAB: &str = "  freitask kebab \"<texto>\"\n";

/// `kebab --help` e `kebab -h` o clap já intercepta; o braço do `despachar`
/// só é alcançado quando o texto chega depois de `--` (que o clap entrega como
/// posicional), e a ajuda continua sendo ajuda (D8), não o kebab de "help".
#[test]
fn kebab_help_e_ajuda_e_nao_texto_para_kebab() {
    let home = tempfile::tempdir().unwrap();
    let formas: [&[&str]; 4] = [
        &["kebab", "--help"],
        &["kebab", "-h"],
        &["kebab", "--", "--help"],
        &["kebab", "--", "-h"],
    ];
    for argv in formas {
        let s = freitask(home.path(), argv);
        assert_eq!(s.status.code(), Some(0), "{argv:?}");
        let out = String::from_utf8(s.stdout).unwrap();
        assert!(
            out.starts_with(TRECHO_DO_KEBAB),
            "{argv:?} devia imprimir o trecho do usage, saiu: {out:?}"
        );
        assert!(s.stderr.is_empty(), "{argv:?}");
    }
}

/// Um HOME com `ObsidianVault/` sem escrita e sem `projects/`: o `--fix` toma
/// o lock (que mora no HOME, gravável) e falha em `garantir_raiz`.
#[test]
fn doctor_fix_que_nao_consegue_gravar_sai_diferente_de_zero_e_diz_por_que() {
    let home = tempfile::tempdir().unwrap();
    let vault = home.path().join("ObsidianVault");
    fs::create_dir(&vault).unwrap();
    fs::set_permissions(&vault, fs::Permissions::from_mode(0o555)).unwrap();

    let s = freitask(home.path(), &["doctor", "--fix"]);

    // Devolve a permissão antes de qualquer asserção, para o tempdir limpar.
    fs::set_permissions(&vault, fs::Permissions::from_mode(0o755)).unwrap();
    let err = String::from_utf8(s.stderr).unwrap();
    assert_eq!(s.status.code(), Some(1), "stderr: {err}");
    assert!(
        err.starts_with("freitask: ") && err.contains("não consegui gravar"),
        "stderr: {err:?}"
    );
    assert!(s.stdout.is_empty());
    assert!(!vault.join("projects").exists());
}
