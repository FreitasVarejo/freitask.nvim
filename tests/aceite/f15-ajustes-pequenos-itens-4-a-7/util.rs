//! Helper da fatia 15 (ajustes pequenos, itens 4 a 7). Copiado do helper da fatia 6
//! (`tests/aceite/f6-acabamento-da-cli/util.rs`) e enxugado: sai o que só
//! ela usava (o lock de fora, o `nvim` falso, o texto do `doctor` com
//! achados) e fica o que a CLI daqui precisa: rodar o binário com HOME num
//! diretório temporário, montar vaults à mão, fotografar a árvore e validar o
//! JSON contra `schema/<comando>.json`.
//!
//! Regras de `docs/agents/aceite.md`: `env_clear()`, depois `HOME`, `PATH`,
//! `LANG=C.UTF-8`, `LC_ALL=C.UTF-8`, `FREITASK_TODAY`; `current_dir` no HOME.
//! Sem `XDG_RUNTIME_DIR` no ambiente, o lock mora em
//! `<HOME>/.local/state/freitask/lock`: cada teste tem o seu.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use tempfile::TempDir;

/// O dia fixo dos testes desta fatia (um domingo).
pub const HOJE: &str = "2026-12-06";

/// Raiz do repo: `FREITASK_REPO_RAIZ` no rascunho; congelado, dois níveis
/// acima do manifesto do pacote `aceite`.
pub fn raiz_do_repo() -> String {
    std::env::var("FREITASK_REPO_RAIZ")
        .unwrap_or_else(|_| format!("{}/../..", env!("CARGO_MANIFEST_DIR")))
}

/// O binário sob teste, compilado antes por `make aceite`/`rascunho.sh`.
pub fn binario() -> PathBuf {
    PathBuf::from(format!("{}/target/debug/freitask", raiz_do_repo()))
}

/// Um HOME temporário sem `ObsidianVault/`.
pub fn home_sem_vault() -> TempDir {
    tempfile::tempdir().expect("tempdir")
}

/// Um HOME temporário com `ObsidianVault/` vazio.
pub fn home_com_vault_vazio() -> TempDir {
    let home = home_sem_vault();
    fs::create_dir_all(vault(home.path())).expect("criar ObsidianVault");
    home
}

/// Grava `ObsidianVault/.freitask/status.json`.
pub fn escreve_status_json(home: &Path, conteudo: &str) {
    let dir = vault(home).join(".freitask");
    fs::create_dir_all(&dir).expect("criar .freitask");
    fs::write(dir.join("status.json"), conteudo).expect("gravar status.json");
}

/// `<HOME>/ObsidianVault`.
pub fn vault(home: &Path) -> PathBuf {
    home.join("ObsidianVault")
}

/// Grava um arquivo em `<HOME>/ObsidianVault/<rel>`, criando as pastas.
pub fn arquivo(home: &Path, rel: &str, conteudo: &str) {
    let caminho = vault(home).join(rel);
    fs::create_dir_all(caminho.parent().expect("pai")).expect("criar pastas");
    fs::write(&caminho, conteudo).expect("gravar arquivo");
}

/// Cria a pasta `<HOME>/ObsidianVault/<rel>`.
pub fn pasta(home: &Path, rel: &str) {
    fs::create_dir_all(vault(home).join(rel)).expect("criar pasta");
}

/// Lê `<HOME>/ObsidianVault/<rel>` como texto.
pub fn le(home: &Path, rel: &str) -> String {
    let caminho = vault(home).join(rel);
    fs::read_to_string(&caminho)
        .unwrap_or_else(|e| panic!("não consegui ler {}: {e}", caminho.display()))
}

/// Verdadeiro se `<HOME>/ObsidianVault/<rel>` existe.
pub fn existe(home: &Path, rel: &str) -> bool {
    vault(home).join(rel).exists()
}

/// O caminho absoluto de `<HOME>/ObsidianVault/<rel>`, como string.
pub fn abs(home: &Path, rel: &str) -> String {
    vault(home).join(rel).to_str().expect("utf-8").to_owned()
}

/// Um HOME com `ObsidianVault/` e os arquivos dados (`rel` → conteúdo).
pub fn home_com(arquivos: &[(&str, &str)]) -> TempDir {
    let home = home_com_vault_vazio();
    for (rel, conteudo) in arquivos {
        arquivo(home.path(), rel, conteudo);
    }
    home
}

/// Um vault com `status.json` default, `projects/` e os arquivos dados,
/// envelhecido, sem `CURRENT.md`.
pub fn home_pequeno(arquivos: &[(&str, &str)]) -> TempDir {
    let home = home_com(arquivos);
    escreve_status_json(home.path(), gerador::STATUS_JSON);
    pasta(home.path(), "projects");
    envelhece(home.path());
    home
}

/// O mtime de `<HOME>/ObsidianVault/<rel>`.
pub fn mtime(home: &Path, rel: &str) -> SystemTime {
    fs::metadata(vault(home).join(rel))
        .expect("metadata")
        .modified()
        .expect("mtime")
}

/// Um instante bem no passado (2020-09-13).
pub fn antigo() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000)
}

/// Põe o mtime de todo ARQUIVO sob `<HOME>/ObsidianVault` em `antigo()`.
pub fn envelhece(home: &Path) {
    let raiz = vault(home);
    if !raiz.exists() {
        return;
    }
    let mut pilha = vec![raiz];
    while let Some(dir) = pilha.pop() {
        for entrada in fs::read_dir(&dir).expect("read_dir") {
            let caminho = entrada.expect("entrada").path();
            let meta = fs::symlink_metadata(&caminho).expect("metadata");
            if meta.is_dir() {
                pilha.push(caminho);
            } else {
                let f = fs::OpenOptions::new()
                    .write(true)
                    .open(&caminho)
                    .expect("abrir para mudar o mtime");
                f.set_modified(antigo()).expect("set_modified");
            }
        }
    }
}

/// Afirma saída 0 e stderr vazio.
pub fn ok(saida: &Saida) {
    assert_eq!(
        saida.codigo,
        Some(0),
        "código de saída; stderr: {:?}",
        saida.stderr
    );
    assert_eq!(
        saida.stderr, "",
        "stderr tem de estar vazio num comando que deu certo"
    );
}

/// Afirma uma recusa: código dado, stdout vazio e stderr exatamente
/// `freitask: <msg>\n`.
pub fn recusa(saida: &Saida, codigo: i32, msg: &str) {
    assert_eq!(
        saida.codigo,
        Some(codigo),
        "código de saída; stderr: {:?}",
        saida.stderr
    );
    assert_eq!(saida.stderr, format!("freitask: {msg}\n"), "stderr");
    assert_eq!(saida.stdout, "", "stdout tem de ficar vazio numa recusa");
}

/// Afirma um comando que deu certo: saída 0, stdout e stderr exatamente os
/// dados.
pub fn sucesso(saida: &Saida, stdout: &str, stderr: &str) {
    assert_eq!(
        saida.codigo,
        Some(0),
        "código de saída; stderr: {:?}",
        saida.stderr
    );
    assert_eq!(saida.stderr, stderr, "stderr");
    assert_eq!(saida.stdout, stdout, "stdout");
}

/// O aviso de stderr de uma reescrita de referências (texto congelado na
/// fatia 4).
pub fn aviso_refs(refs: usize, arquivos: usize) -> String {
    format!("freitask: {refs} referência(s) atualizada(s) em {arquivos} arquivo(s)\n")
}

/// O que o `doctor` imprime num vault sem achado (congelado na fatia 5).
pub const CONSISTENTE: &str = "freitask: vault consistente.\n";

/// O que um comando devolveu, já em texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saida {
    pub codigo: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// Monta o comando com o ambiente limpo que o doc manda.
pub fn comando(home: &Path) -> Command {
    let mut cmd = Command::new(binario());
    cmd.env_clear()
        .env("HOME", home)
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("LANG", "C.UTF-8")
        .env("LC_ALL", "C.UTF-8")
        .env("FREITASK_TODAY", HOJE)
        .current_dir(home);
    cmd
}

/// Roda `freitask <args>` com HOME em `home`.
pub fn roda(home: &Path, args: &[&str]) -> Saida {
    let o = comando(home)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("não consegui rodar {}: {e}", binario().display()));
    Saida {
        codigo: o.status.code(),
        stdout: String::from_utf8(o.stdout).expect("stdout não é UTF-8"),
        stderr: String::from_utf8(o.stderr).expect("stderr não é UTF-8"),
    }
}

/// Decodifica o stdout como JSON; o teste compara o valor, nunca o texto.
pub fn json(saida: &Saida) -> serde_json::Value {
    serde_json::from_str(&saida.stdout)
        .unwrap_or_else(|e| panic!("stdout não é JSON ({e}):\n{}", saida.stdout))
}

// ---------------------------------------------------------------------------
// Fotografia da árvore
// ---------------------------------------------------------------------------

/// Uma entrada da foto: pasta, ou arquivo com bytes e mtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entrada {
    Pasta,
    Arquivo(Vec<u8>, SystemTime),
}

/// Foto de uma árvore: caminho relativo (com `/`) → entrada.
pub type Foto = BTreeMap<String, Entrada>;

/// Fotografa `<HOME>/ObsidianVault` (vazia se o vault não existe).
pub fn fotografa(home: &Path) -> Foto {
    let raiz = vault(home);
    let mut foto = Foto::new();
    if !raiz.exists() {
        return foto;
    }
    let mut pilha = vec![raiz.clone()];
    while let Some(dir) = pilha.pop() {
        for entrada in fs::read_dir(&dir).expect("read_dir") {
            let caminho = entrada.expect("entrada").path();
            let meta = fs::symlink_metadata(&caminho).expect("metadata");
            let rel = caminho
                .strip_prefix(&raiz)
                .expect("prefixo")
                .to_str()
                .expect("utf-8")
                .to_owned();
            if meta.is_dir() {
                foto.insert(rel, Entrada::Pasta);
                pilha.push(caminho);
            } else {
                let bytes = fs::read(&caminho).expect("ler arquivo");
                foto.insert(
                    rel,
                    Entrada::Arquivo(bytes, meta.modified().expect("mtime")),
                );
            }
        }
    }
    foto
}

/// Os caminhos (relativos ao vault) que diferem entre duas fotos: arquivo com
/// bytes ou mtime diferentes, e entrada (pasta ou arquivo) que apareceu ou
/// sumiu.
pub fn mudancas(antes: &Foto, depois: &Foto) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (k, v) in antes {
        match depois.get(k) {
            Some(w) if w == v => {}
            _ => {
                out.insert(k.clone());
            }
        }
    }
    for k in depois.keys() {
        if !antes.contains_key(k) {
            out.insert(k.clone());
        }
    }
    out
}

/// Afirma que nada mudou sob o vault entre as duas fotos (nem pasta nova).
pub fn nada_mudou(antes: &Foto, depois: &Foto) {
    let m = mudancas(antes, depois);
    assert!(
        m.is_empty(),
        "nada devia ter sido gravado nem criado, mas mudou: {m:?}"
    );
}

/// Os nomes das entradas diretas de um diretório, em ordem.
pub fn entradas(dir: &Path) -> Vec<String> {
    if !dir.exists() {
        return Vec::new();
    }
    let mut nomes: Vec<String> = fs::read_dir(dir)
        .expect("read_dir")
        .map(|e| {
            e.expect("entrada")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    nomes.sort();
    nomes
}

// ---------------------------------------------------------------------------
// Schemas
// ---------------------------------------------------------------------------

/// Diretório dos arquivos da raiz de `tests/aceite/` (`schema/`):
/// `FREITASK_ACEITE_RAIZ` no rascunho; congelado, `<raiz>/tests/aceite`.
pub fn aceite_raiz() -> String {
    std::env::var("FREITASK_ACEITE_RAIZ")
        .unwrap_or_else(|_| format!("{}/tests/aceite", raiz_do_repo()))
}

/// Valida `instancia` contra `schema/<comando>.json` (draft 2020-12).
pub fn valida(comando: &str, instancia: &serde_json::Value) {
    let caminho = format!("{}/schema/{comando}.json", aceite_raiz());
    let texto = fs::read_to_string(&caminho)
        .unwrap_or_else(|e| panic!("não consegui ler o schema {caminho}: {e}"));
    let esquema: serde_json::Value =
        serde_json::from_str(&texto).unwrap_or_else(|e| panic!("schema {caminho} não é JSON: {e}"));
    let validador = jsonschema::validator_for(&esquema)
        .unwrap_or_else(|e| panic!("schema/{comando}.json inválido: {e}"));
    let erros: Vec<String> = validador
        .iter_errors(instancia)
        .map(|e| format!("{} em {}", e, e.instance_path()))
        .collect();
    assert!(
        erros.is_empty(),
        "a saída de `{comando}` não passa em schema/{comando}.json:\n{}\n\nsaída:\n{instancia}",
        erros.join("\n")
    );
}
