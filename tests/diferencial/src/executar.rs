//! Rodar um passo num lado (A ou B) e tirar o manifesto da árvore.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use chrono::NaiveDate;
use sha2::{Digest, Sha256};

#[derive(Debug, Clone)]
pub enum Runner {
    /// O freitask Lua, da árvore da tag `oraculo-lua` em `dir`:
    /// `nvim --clean --cmd "set runtimepath+=<dir>" -l <dir>/lua/freitask/cli.lua …`.
    Oraculo { dir: PathBuf },
    /// O binário novo.
    Binario(PathBuf),
}

pub struct Lado {
    pub nome: &'static str,
    pub home: PathBuf,
    pub runner: Runner,
    pub hoje: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saida {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub codigo: i32,
}

impl Lado {
    pub fn rodar(&self, args: &[String]) -> Saida {
        let mut cmd = match &self.runner {
            Runner::Oraculo { dir } => {
                let mut c = Command::new("nvim");
                c.arg("--clean")
                    .arg("--cmd")
                    .arg(format!("set runtimepath+={}", dir.display()))
                    .arg("-l")
                    .arg(dir.join("lua/freitask/cli.lua"));
                c
            }
            Runner::Binario(bin) => Command::new(bin),
        };
        cmd.args(args);
        cmd.current_dir(&self.home);
        // O mesmo ambiente dos dois lados: só HOME muda entre A e B. TZ é
        // herdado (igual para ambos); LANG fixo para o `%A` do painel sair em
        // inglês nos dois; FREITASK_TODAY fixa o dia no binário novo (o oráculo
        // o ignora e lê o relógio, que o harness confere não ter virado).
        cmd.env_clear();
        cmd.env("HOME", &self.home);
        cmd.env("PATH", std::env::var_os("PATH").unwrap_or_default());
        if let Some(tz) = std::env::var_os("TZ") {
            cmd.env("TZ", tz);
        }
        cmd.env("LANG", "C.UTF-8");
        cmd.env("LC_ALL", "C.UTF-8");
        cmd.env("FREITASK_TODAY", self.hoje.format("%Y-%m-%d").to_string());
        cmd.env("XDG_RUNTIME_DIR", self.home.join(".runtime"));
        let _ = std::fs::create_dir_all(self.home.join(".runtime"));
        cmd.stdin(std::process::Stdio::null());
        let out = cmd
            .output()
            .unwrap_or_else(|e| panic!("rodar {:?} no lado {}: {e}", self.runner, self.nome));
        Saida {
            stdout: out.stdout,
            stderr: out.stderr,
            codigo: out.status.code().unwrap_or(-1),
        }
    }
}

/// O que o manifesto guarda de um arquivo: o sha256 dos bytes e o sha256 dos
/// bytes normalizados (sem BOM, com LF e com `\n` final). Os dois lados
/// iguais no primeiro é igualdade; só no segundo, a diferença é de forma
/// (D4), não de conteúdo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assinatura {
    pub bytes: String,
    pub normalizado: String,
}

impl Assinatura {
    pub fn de_bytes(bytes: &[u8]) -> Self {
        Assinatura {
            bytes: format!("{:x}", Sha256::digest(bytes)),
            normalizado: format!("{:x}", Sha256::digest(normalizar_arquivo(bytes))),
        }
    }

    /// Diretório: sem bytes, os dois campos são `"dir"`.
    pub fn dir() -> Self {
        Assinatura {
            bytes: "dir".into(),
            normalizado: "dir".into(),
        }
    }
}

/// Tira o BOM do começo, troca CRLF por LF e garante um `\n` final (arquivo
/// vazio continua vazio: acrescentar `\n` apagaria a diferença entre vazio e
/// uma linha em branco). Só a forma muda; qualquer outro byte diferente
/// continua diferente depois disto.
pub fn normalizar_arquivo(bytes: &[u8]) -> Vec<u8> {
    let sem_bom = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let mut out = Vec::with_capacity(sem_bom.len() + 1);
    let mut i = 0;
    while i < sem_bom.len() {
        if sem_bom[i] == b'\r' && sem_bom.get(i + 1) == Some(&b'\n') {
            i += 1;
            continue;
        }
        out.push(sem_bom[i]);
        i += 1;
    }
    if !out.is_empty() && out.last() != Some(&b'\n') {
        out.push(b'\n');
    }
    out
}

/// `caminho relativo → Assinatura` da árvore inteira; diretórios entram como
/// `"dir"` para que uma pasta criada vazia (D7) apareça na comparação. Sem o
/// vault, o manifesto é vazio.
pub fn manifesto(vault: &Path) -> BTreeMap<String, Assinatura> {
    let mut out = BTreeMap::new();
    if !vault.exists() {
        return out;
    }
    andar(vault, vault, &mut out);
    out
}

fn andar(raiz: &Path, dir: &Path, out: &mut BTreeMap<String, Assinatura>) {
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entradas.flatten() {
        let p = e.path();
        let rel = p
            .strip_prefix(raiz)
            .expect("rel")
            .to_string_lossy()
            .to_string();
        let Ok(tipo) = e.file_type() else { continue };
        if tipo.is_dir() {
            out.insert(rel, Assinatura::dir());
            andar(raiz, &p, out);
        } else if tipo.is_file() {
            let bytes = std::fs::read(&p).unwrap_or_default();
            out.insert(rel, Assinatura::de_bytes(&bytes));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizar_tira_bom_crlf_e_garante_o_lf_final() {
        assert_eq!(normalizar_arquivo(b"\xEF\xBB\xBFa\r\nb"), b"a\nb\n");
        assert_eq!(normalizar_arquivo(b"a\r\nb\r\n"), b"a\nb\n");
        assert_eq!(normalizar_arquivo(b"a\nb"), b"a\nb\n");
        assert_eq!(normalizar_arquivo(b"a\nb\n"), b"a\nb\n");
    }

    #[test]
    fn normalizar_deixa_o_resto_como_esta() {
        // CR sozinho, BOM fora do começo, vazio e linha em branco não somem.
        assert_eq!(normalizar_arquivo(b"a\rb\n"), b"a\rb\n");
        assert_eq!(normalizar_arquivo(b"a\xEF\xBB\xBFb\n"), b"a\xEF\xBB\xBFb\n");
        assert_eq!(normalizar_arquivo(b""), b"");
        assert_eq!(normalizar_arquivo(b"\n"), b"\n");
        assert_ne!(normalizar_arquivo(b""), normalizar_arquivo(b"\n"));
    }

    #[test]
    fn assinatura_separa_forma_de_conteudo() {
        let a = Assinatura::de_bytes(b"x\r\ny");
        let b = Assinatura::de_bytes(b"x\ny\n");
        assert_ne!(a.bytes, b.bytes);
        assert_eq!(a.normalizado, b.normalizado);
        let c = Assinatura::de_bytes(b"x\nz\n");
        assert_ne!(b.normalizado, c.normalizado);
    }
}
