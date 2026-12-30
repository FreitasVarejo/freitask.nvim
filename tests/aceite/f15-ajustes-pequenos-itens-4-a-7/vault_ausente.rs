//! Item 5: com `$HOME/ObsidianVault` ausente, as leituras do vault (`list`,
//! `projects`, `show`, `doctor`) saem 1 e dizem que o vault não existe, em vez
//! de parecer um vault vazio. Quem escreve não muda: o `new` segue criando o
//! vault que falta.

use std::path::Path;

use crate::util::*;

/// A recusa esperada: saída 1, stdout vazio e a mensagem com o caminho
/// absoluto do vault que falta.
fn vault_nao_encontrado(home: &Path, args: &[&str]) {
    let saida = roda(home, args);
    let esperado = format!(
        "freitask: vault não encontrado: {}\n",
        vault(home).display()
    );
    assert_eq!(
        saida.codigo,
        Some(1),
        "freitask {args:?}: código; stdout: {:?}; stderr: {:?}",
        saida.stdout,
        saida.stderr
    );
    assert_eq!(saida.stdout, "", "freitask {args:?}: stdout");
    assert_eq!(saida.stderr, esperado, "freitask {args:?}: stderr");
}

/// Afirma que o HOME segue sem entrada nenhuma (nem `ObsidianVault/`, nem
/// `.local/`).
fn home_intocado(home: &Path) {
    assert!(!vault(home).exists(), "ObsidianVault/ foi criado");
    assert_eq!(
        entradas(home),
        Vec::<String>::new(),
        "nada pode ser criado no HOME"
    );
}

#[test]
fn list_sem_vault_sai_1_e_diz_que_o_vault_nao_existe() {
    let home = home_sem_vault();
    for args in [
        &["list"][..],
        &["list", "--json"][..],
        &["list", "--archived"][..],
        &["list", "--json", "--archived"][..],
    ] {
        vault_nao_encontrado(home.path(), args);
    }
    home_intocado(home.path());
}

#[test]
fn projects_sem_vault_sai_1_e_diz_que_o_vault_nao_existe() {
    let home = home_sem_vault();
    for args in [&["projects"][..], &["projects", "--json"][..]] {
        vault_nao_encontrado(home.path(), args);
    }
    home_intocado(home.path());
}

#[test]
fn show_sem_vault_sai_1_e_diz_que_o_vault_nao_existe_e_nao_que_a_task_falta() {
    let home = home_sem_vault();
    let caminho = format!("{}/projects/p/tasks/x.md", vault(home.path()).display());
    for args in [
        &["show", "x"][..],
        &["show", "x", "--json"][..],
        &["show", caminho.as_str()][..],
    ] {
        vault_nao_encontrado(home.path(), args);
    }
    home_intocado(home.path());
}

#[test]
fn doctor_sem_vault_sai_1_e_diz_que_o_vault_nao_existe() {
    let home = home_sem_vault();
    for args in [
        &["doctor"][..],
        &["doctor", "--json"][..],
        &["doctor", "--quiet"][..],
        &["doctor", "--json", "--quiet"][..],
    ] {
        vault_nao_encontrado(home.path(), args);
    }
    home_intocado(home.path());
}

#[test]
fn doctor_fix_sem_vault_sai_1_e_nao_cria_o_vault() {
    // "com qualquer flag": o `--fix` também. O lock (fora do vault) não se
    // afirma aqui; o vault, sim.
    let home = home_sem_vault();
    for args in [
        &["doctor", "--fix"][..],
        &["doctor", "--fix", "--json"][..],
        &["doctor", "--fix", "--quiet"][..],
    ] {
        vault_nao_encontrado(home.path(), args);
        assert!(
            !vault(home.path()).exists(),
            "freitask {args:?} criou ObsidianVault/"
        );
    }
}

#[test]
fn new_sem_vault_cria_o_vault_e_grava_a_task() {
    const T: &str = "projects/alfa/tasks/t.md";
    let home = home_sem_vault();
    assert!(!vault(home.path()).exists(), "o HOME começa sem vault");
    let saida = roda(home.path(), &["new", "alfa", "t", "Primeira task"]);
    sucesso(&saida, &format!("{}\n", abs(home.path(), T)), "");
    assert!(vault(home.path()).is_dir(), "ObsidianVault/ foi criado");
    assert_eq!(
        le(home.path(), T),
        "> [!todo] Primeira task\n> [[projects/alfa/tasks/t|t]]\n\n"
    );
}
