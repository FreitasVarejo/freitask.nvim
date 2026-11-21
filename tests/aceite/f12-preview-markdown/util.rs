//! Helper da fatia 12 (o preview renderiza o markdown). A base é cópia do
//! helper da fatia 7 (`f7-tui/util.rs`) e da 10b (`f10b-prazo-tui/util.rs`):
//! gravar arquivos no vault, abrir a sessão em processo e ler a tela como a
//! pessoa a lê (texto da grade, painéis achados pela moldura e pelo título,
//! a cor de um trecho). O que é novo: as linhas do painel do preview com a
//! cor de cada célula, para afirmar o que é cinza.
//!
//! Regras de `docs/agents/aceite.md`. Os testes em processo correm em threads
//! paralelas do mesmo processo: nada aqui mexe em variável de ambiente, e o dia
//! vai explícito em `Sessao::abrir(home, HOJE)`.

#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

use freitask::tui::{Pedido, Sessao};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::style::Color;
use tempfile::TempDir;

/// O dia fixo dos testes desta fatia.
pub const HOJE: &str = "2026-11-21";

/// O tamanho de tela da task (o "Pronto quando" fala em 100×30).
pub const LARGURA: u16 = 100;
pub const ALTURA: u16 = 30;

// ---------------------------------------------------------------------------
// Arquivos do vault (cópia da fatia 7)
// ---------------------------------------------------------------------------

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

/// Um HOME com o `status.json` default e estes arquivos (caminho relativo ao
/// vault, conteúdo).
pub fn home_com(arquivos: &[(&str, &str)]) -> TempDir {
    let home = tempfile::tempdir().expect("tempdir");
    arquivo(home.path(), ".freitask/status.json", gerador::STATUS_JSON);
    for (rel, conteudo) in arquivos {
        arquivo(home.path(), rel, conteudo);
    }
    home
}

// ---------------------------------------------------------------------------
// A sessão
// ---------------------------------------------------------------------------

/// Abre a TUI em processo sobre o HOME, no dia `HOJE`.
pub fn abre(home: &Path) -> Sessao {
    Sessao::abrir(home, HOJE).unwrap_or_else(|e| panic!("Sessao::abrir falhou: {e}"))
}

/// Uma tecla de caractere como a crossterm a entrega: maiúscula vem com
/// `SHIFT`, o resto sem modificador.
pub fn tecla(c: char) -> KeyEvent {
    let m = if c.is_uppercase() {
        KeyModifiers::SHIFT
    } else {
        KeyModifiers::NONE
    };
    KeyEvent::new(KeyCode::Char(c), m)
}

/// Aperta uma tecla e afirma que ela não pediu nada ao laço.
pub fn aperta(s: &mut Sessao, k: KeyEvent) {
    assert_eq!(s.tecla(k), Pedido::Nada, "a tecla {k:?} pediu algo ao laço");
}

// ---------------------------------------------------------------------------
// A tela (cópia da fatia 7, com o `acha_no` e o `cores_de` da 10b)
// ---------------------------------------------------------------------------

/// A tela desenhada, lida como a pessoa a lê.
pub struct Tela {
    pub buf: Buffer,
}

/// Um painel achado na tela: a área de dentro da moldura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Painel {
    pub x0: u16,
    pub x1: u16,
    pub y0: u16,
    pub y1: u16,
}

const CANTO_ESQ_CIMA: [&str; 4] = ["╭", "┌", "╔", "┏"];
const CANTO_DIR_CIMA: [&str; 4] = ["╮", "┐", "╗", "┓"];
const CANTO_ESQ_BAIXO: [&str; 4] = ["╰", "└", "╚", "┗"];

/// A tela de `s` em `LARGURA` × `ALTURA`; afirma que o buffer tem o tamanho
/// pedido.
pub fn tela(s: &Sessao) -> Tela {
    let buf = s.tela(LARGURA, ALTURA);
    assert_eq!(
        (buf.area.width, buf.area.height),
        (LARGURA, ALTURA),
        "a tela tem de ter o tamanho pedido"
    );
    Tela { buf }
}

impl Tela {
    pub fn largura(&self) -> u16 {
        self.buf.area.width
    }

    pub fn altura(&self) -> u16 {
        self.buf.area.height
    }

    fn simbolo(&self, x: u16, y: u16) -> &str {
        self.buf[(x, y)].symbol()
    }

    /// O texto da linha `y` entre as colunas `x0..x1`.
    pub fn trecho(&self, y: u16, x0: u16, x1: u16) -> String {
        (x0..x1).map(|x| self.simbolo(x, y)).collect()
    }

    /// O texto de cada linha da tela.
    pub fn linhas(&self) -> Vec<String> {
        (0..self.altura())
            .map(|y| self.trecho(y, 0, self.largura()))
            .collect()
    }

    /// A tela inteira, uma linha por linha, para as mensagens de falha.
    pub fn texto(&self) -> String {
        self.linhas().join("\n")
    }

    /// Onde `agulha` começa na tela (coluna, linha).
    pub fn acha(&self, agulha: &str) -> Option<(u16, u16)> {
        self.acha_entre(agulha, 0, self.largura(), 0, self.altura())
    }

    /// Onde `agulha` começa dentro do painel (coluna, linha).
    pub fn acha_no(&self, p: Painel, agulha: &str) -> Option<(u16, u16)> {
        self.acha_entre(agulha, p.x0, p.x1, p.y0, p.y1)
    }

    /// Procura célula a célula (cada célula tem um símbolo) dentro do
    /// retângulo `x0..x1` × `y0..y1`.
    fn acha_entre(&self, agulha: &str, x0: u16, x1: u16, y0: u16, y1: u16) -> Option<(u16, u16)> {
        let alvo: Vec<char> = agulha.chars().collect();
        for y in y0..y1 {
            for x in x0..x1 {
                let mut ok = true;
                let mut i = 0;
                let mut cx = x;
                while i < alvo.len() {
                    if cx >= x1 {
                        ok = false;
                        break;
                    }
                    let sim: Vec<char> = self.simbolo(cx, y).chars().collect();
                    if sim.is_empty()
                        || alvo.len() < i + sim.len()
                        || alvo[i..i + sim.len()] != sim[..]
                    {
                        ok = false;
                        break;
                    }
                    i += sim.len();
                    cx += 1;
                }
                if ok {
                    return Some((x, y));
                }
            }
        }
        None
    }

    /// A cor do texto (fg) de cada célula não branca da linha `y` do painel.
    pub fn cores_da_linha(&self, p: Painel, y: u16) -> Vec<(String, Color)> {
        (p.x0..p.x1)
            .filter(|&x| !self.simbolo(x, y).trim().is_empty())
            .map(|x| (self.simbolo(x, y).to_owned(), self.buf[(x, y)].fg))
            .collect()
    }

    /// O painel cujo título (na moldura de cima) contém `titulo`.
    pub fn painel(&self, titulo: &str) -> Painel {
        let (tx, ty) = self
            .acha(titulo)
            .unwrap_or_else(|| panic!("não achei o painel {titulo:?} na tela:\n{}", self.texto()));
        let esq = (0..=tx)
            .rev()
            .find(|&x| CANTO_ESQ_CIMA.contains(&self.simbolo(x, ty)))
            .unwrap_or_else(|| panic!("painel {titulo:?} sem canto esquerdo:\n{}", self.texto()));
        let dir = (tx..self.largura())
            .find(|&x| CANTO_DIR_CIMA.contains(&self.simbolo(x, ty)))
            .unwrap_or_else(|| panic!("painel {titulo:?} sem canto direito:\n{}", self.texto()));
        let baixo = (ty + 1..self.altura())
            .find(|&y| CANTO_ESQ_BAIXO.contains(&self.simbolo(esq, y)))
            .unwrap_or(self.altura());
        Painel {
            x0: esq + 1,
            x1: dir,
            y0: ty + 1,
            y1: baixo,
        }
    }

    /// O texto de cada linha de dentro do painel.
    pub fn linhas_do(&self, p: Painel) -> Vec<String> {
        (p.y0..p.y1).map(|y| self.trecho(y, p.x0, p.x1)).collect()
    }

    /// O texto de dentro do painel, uma linha por linha.
    pub fn texto_do(&self, p: Painel) -> String {
        self.linhas_do(p).join("\n")
    }

    /// O painel do preview.
    pub fn preview(&self) -> Painel {
        self.painel("Preview")
    }
}

/// As linhas do painel do preview, como a pessoa as lê.
pub fn linhas_do_preview(t: &Tela) -> Vec<String> {
    t.linhas_do(t.preview())
}

/// O preview inteiro como um texto só, para as mensagens de falha.
pub fn preview(t: &Tela) -> String {
    t.texto_do(t.preview())
}
