//! Helper da fatia 13 (seleção múltipla na TUI). Copiado do helper da fatia 7
//! (`tests/aceite/f7-tui/util.rs`) e da 9b (`f9b-dependencias-tui/util.rs`)
//! e adaptado: sai o que só elas usavam, entram os dois vaults desta fatia, a
//! marca `●` na linha, o andar do cursor até uma task pelo id, a escolha de
//! uma fase no pick pelo nome e o `Pedido` de abrir várias, conferido pelo
//! `Debug` (o crate ainda não tem a variante; ver o cabeçalho de `main.rs`).
//!
//! Regras de `docs/agents/aceite.md`. Os testes em processo correm em threads
//! paralelas do mesmo processo: nada aqui mexe em variável de ambiente, e o dia
//! vai explícito em `Sessao::abrir(home, HOJE)`.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use freitask::tui::{Pedido, Sessao};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::style::{Color, Modifier};
use tempfile::TempDir;

/// O dia fixo dos testes desta fatia.
pub const HOJE: &str = "2026-11-21";

/// O tamanho de tela padrão (spec §3.5).
pub const LARGURA: u16 = 100;
pub const ALTURA: u16 = 30;

/// A marca da task selecionada para o lote (decisão do briefing: `●` só na
/// linha marcada, depois da coluna do `!` e antes do ícone).
pub const BOLINHA: &str = "●";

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

// ---------------------------------------------------------------------------
// Arquivos do vault (cópia da fatia 7)
// ---------------------------------------------------------------------------

/// `<HOME>/ObsidianVault`.
pub fn vault(home: &Path) -> PathBuf {
    home.join("ObsidianVault")
}

/// O caminho absoluto de `<HOME>/ObsidianVault/<rel>`.
pub fn abs(home: &Path, rel: &str) -> PathBuf {
    vault(home).join(rel)
}

/// Grava um arquivo em `<HOME>/ObsidianVault/<rel>`, criando as pastas.
pub fn arquivo(home: &Path, rel: &str, conteudo: &str) {
    let caminho = abs(home, rel);
    fs::create_dir_all(caminho.parent().expect("pai")).expect("criar pastas");
    fs::write(&caminho, conteudo).expect("gravar arquivo");
}

/// Lê `<HOME>/ObsidianVault/<rel>` como texto.
pub fn le(home: &Path, rel: &str) -> String {
    let caminho = abs(home, rel);
    fs::read_to_string(&caminho)
        .unwrap_or_else(|e| panic!("não consegui ler {}: {e}", caminho.display()))
}

/// Verdadeiro se `<HOME>/ObsidianVault/<rel>` existe.
pub fn existe(home: &Path, rel: &str) -> bool {
    abs(home, rel).exists()
}

/// Um instante bem no passado (2020-09-13).
pub fn antigo() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000)
}

/// Põe o mtime de todo ARQUIVO sob `<HOME>/ObsidianVault` em `antigo()`. Só
/// se usa ANTES de abrir a sessão.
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

// ---------------------------------------------------------------------------
// Fotografia da árvore (cópia da fatia 7)
// ---------------------------------------------------------------------------

/// Uma entrada da foto: pasta, ou arquivo com bytes e mtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entrada {
    Pasta,
    Arquivo(Vec<u8>, SystemTime),
}

/// Foto de uma árvore: caminho relativo (com `/`) → entrada.
pub type Foto = BTreeMap<String, Entrada>;

/// Fotografa a árvore sob `<HOME>/ObsidianVault` (vazia se não existe).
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

/// Só os ARQUIVOS que diferem entre duas fotos (bytes, mtime, apareceu,
/// sumiu); pastas ficam de fora.
pub fn arquivos_mudados(antes: &Foto, depois: &Foto) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (k, v) in antes {
        if matches!(v, Entrada::Pasta) {
            continue;
        }
        if depois.get(k) != Some(v) {
            out.insert(k.clone());
        }
    }
    for (k, v) in depois {
        if !matches!(v, Entrada::Pasta) && !antes.contains_key(k) {
            out.insert(k.clone());
        }
    }
    out
}

/// Um conjunto de caminhos a partir de literais.
pub fn conjunto(itens: &[&str]) -> BTreeSet<String> {
    itens.iter().map(|s| s.to_string()).collect()
}

/// Afirma que nada mudou sob o vault entre as duas fotos.
pub fn nada_mudou(antes: &Foto, depois: &Foto) {
    let m = arquivos_mudados(antes, depois);
    assert!(
        m.is_empty(),
        "nada devia ter sido gravado, mas mudou: {m:?}"
    );
}

// ---------------------------------------------------------------------------
// Os vaults
// ---------------------------------------------------------------------------

pub const CURRENT: &str = "CURRENT.md";

// `home_tres`: o projeto `alfa` com exatamente três tasks (o "Pronto quando"
// da task), com o conteúdo do vault de base da fatia 7, e `beta` com a de
// prioridade alta.
pub const ESCREVER: &str = "projects/alfa/tasks/escrever-spec.md";
pub const MEDIR: &str = "projects/alfa/tasks/medir-tempo.md";
pub const FECHAR: &str = "projects/alfa/tasks/fechar-ciclo.md";
pub const BETA_UM: &str = "projects/beta/tasks/beta-um.md";
pub const BETA_URGENTE: &str = "projects/beta/tasks/beta-urgente.md";

pub const ESCREVER_MD: &str = "> [!todo] Escrever a spec\n> [[projects/alfa/tasks/escrever-spec|escrever-spec]]\n> _em curso_\n> nota um\n";
pub const MEDIR_MD: &str =
    "> [!example] Medir o tempo\n> [[projects/alfa/tasks/medir-tempo|medir-tempo]]\n";
pub const FECHAR_MD: &str =
    "> [!check] Fechar o ciclo\n> [[projects/alfa/tasks/fechar-ciclo|fechar-ciclo]]\n";
pub const BETA_UM_MD: &str = "> [!todo] Bê um\n> [[projects/beta/tasks/beta-um|beta-um]]\n";
pub const BETA_URGENTE_MD: &str = "---\nprioridade: alta\n---\n\n> [!example] Bê urgente\n> [[projects/beta/tasks/beta-urgente|beta-urgente]]\n";

/// `alfa` mostra, nesta ordem (a das fases, medida na fatia 7):
/// `escrever-spec` (Não iniciada, com descrição e nota), `medir-tempo` (Em
/// implementação), `fechar-ciclo` (Pronta). `beta` mostra `beta-urgente` (Em
/// implementação, `prioridade: alta`) antes de `beta-um` (Não iniciada).
/// `status.json` default, sem `CURRENT.md`, tudo envelhecido.
pub fn home_tres() -> TempDir {
    let home = tempfile::tempdir().expect("tempdir");
    let h = home.path();
    arquivo(h, ".freitask/status.json", gerador::STATUS_JSON);
    for (rel, md) in [
        (ESCREVER, ESCREVER_MD),
        (MEDIR, MEDIR_MD),
        (FECHAR, FECHAR_MD),
        (BETA_UM, BETA_UM_MD),
        (BETA_URGENTE, BETA_URGENTE_MD),
    ] {
        arquivo(h, rel, md);
    }
    envelhece(h);
    home
}

// `home_doc`: as marcas escondidas. Os dois primeiros ids começam por `doc-`
// e nenhum outro id ou título traz `doc`, para o filtro `/doc` esconder o
// resto.
pub const DOC_ESCREVER: &str = "projects/alfa/tasks/doc-escrever.md";
pub const DOC_REVISAR: &str = "projects/alfa/tasks/doc-revisar.md";
pub const D_MEDIR: &str = "projects/alfa/tasks/medir.md";
pub const D_FECHAR: &str = "projects/alfa/tasks/fechar.md";
pub const D_SONHO: &str = "projects/alfa/tasks/sonho.md";
pub const D_VELHA: &str = "projects/alfa/tasks/archived/done/velha.md";

pub const DOC_ESCREVER_MD: &str =
    "> [!todo] Escrever o texto\n> [[projects/alfa/tasks/doc-escrever|doc-escrever]]\n";
pub const DOC_REVISAR_MD: &str =
    "> [!tip] Revisar o texto\n> [[projects/alfa/tasks/doc-revisar|doc-revisar]]\n";
pub const D_MEDIR_MD: &str = "> [!example] Medir o tempo\n> [[projects/alfa/tasks/medir|medir]]\n";
pub const D_FECHAR_MD: &str =
    "> [!check] Fechar o ciclo\n> [[projects/alfa/tasks/fechar|fechar]]\n";
pub const D_SONHO_MD: &str = "> [!quote] Sonho distante\n> [[projects/alfa/tasks/sonho|sonho]]\n";
pub const D_VELHA_MD: &str = "> [!done] Velha feita\n> [[projects/alfa/tasks/archived/done/velha|velha]]\n\n## Histórico\n\n- 2026-01-05 — arquivada em `archived/done` (feito)\n";

/// `alfa` mostra, nesta ordem (a das fases): `doc-escrever` (Não iniciada),
/// `doc-revisar` (Refinada), `medir` (Em implementação), `fechar` (Pronta);
/// com `S`, também `sonho` (Algum dia); com `A`, também `velha` (arquivada
/// em `done`). `status.json` default, sem `CURRENT.md`, tudo envelhecido.
pub fn home_doc() -> TempDir {
    let home = tempfile::tempdir().expect("tempdir");
    let h = home.path();
    arquivo(h, ".freitask/status.json", gerador::STATUS_JSON);
    for (rel, md) in [
        (DOC_ESCREVER, DOC_ESCREVER_MD),
        (DOC_REVISAR, DOC_REVISAR_MD),
        (D_MEDIR, D_MEDIR_MD),
        (D_FECHAR, D_FECHAR_MD),
        (D_SONHO, D_SONHO_MD),
        (D_VELHA, D_VELHA_MD),
    ] {
        arquivo(h, rel, md);
    }
    envelhece(h);
    home
}

// ---------------------------------------------------------------------------
// A sessão e as teclas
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

/// Uma tecla especial (Enter, Esc, setas…); o `BackTab` (Shift+Tab) vem com
/// `SHIFT`, como a crossterm o entrega.
pub fn especial(k: KeyCode) -> KeyEvent {
    let m = if k == KeyCode::BackTab {
        KeyModifiers::SHIFT
    } else {
        KeyModifiers::NONE
    };
    KeyEvent::new(k, m)
}

/// Aperta uma tecla e afirma que ela não pediu nada ao laço.
pub fn aperta(s: &mut Sessao, k: KeyEvent) {
    assert_eq!(s.tecla(k), Pedido::Nada, "a tecla {k:?} pediu algo ao laço");
}

/// Aperta cada caractere de `teclas` e afirma que nenhum pediu nada ao laço.
pub fn aperta_todas(s: &mut Sessao, teclas: &str) {
    for c in teclas.chars() {
        aperta(s, tecla(c));
    }
}

pub fn enter(s: &mut Sessao) {
    aperta(s, especial(KeyCode::Enter));
}

pub fn esc(s: &mut Sessao) {
    aperta(s, especial(KeyCode::Esc));
}

/// `Tab`.
pub fn tab(s: &mut Sessao) {
    aperta(s, especial(KeyCode::Tab));
}

/// `S-Tab` (Shift+Tab, o `BackTab` da crossterm).
pub fn stab(s: &mut Sessao) {
    aperta(s, especial(KeyCode::BackTab));
}

/// Apaga um campo com Backspace (mais vezes que o texto mais longo daqui).
pub fn apaga(s: &mut Sessao) {
    for _ in 0..40 {
        aperta(s, especial(KeyCode::Backspace));
    }
}

/// Com o foco nas tasks, anda com `j`/`k` até a task `id` ficar em destaque.
pub fn vai_a(s: &mut Sessao, id: &str) {
    for _ in 0..30 {
        let t = tela(s);
        let itens = itens_das_tasks(&t);
        let alvo = itens
            .iter()
            .position(|l| tem_o_id(l, id))
            .unwrap_or_else(|| panic!("{id:?} não está na lista: {itens:#?}"));
        let atual = t.destacada(t.tasks());
        let aqui = itens
            .iter()
            .position(|l| *l == atual)
            .unwrap_or_else(|| panic!("a linha em destaque não está na lista:\n{}", t.texto()));
        if aqui == alvo {
            return;
        }
        aperta(s, tecla(if aqui < alvo { 'j' } else { 'k' }));
    }
    panic!(
        "não consegui chegar a {id:?} com j/k (o foco tinha de estar nas tasks):\n{}",
        tela(s).texto()
    );
}

/// Com o foco nas tasks, leva o cursor a `id` e aperta `Tab`.
pub fn marca(s: &mut Sessao, id: &str) {
    vai_a(s, id);
    tab(s);
}

/// Aperta `s`, anda no pick até a fase `nome` ficar em destaque e confirma
/// com `Enter`. O pick se acha pela moldura em volta de `Refinando` (uma das
/// fases que ele oferece), e não pelo título, que o lote não fixa; nenhuma
/// task dos testes que usam isto está em Refinando, para o preview não ter a
/// palavra.
pub fn escolhe_fase(s: &mut Sessao, nome: &str) {
    aperta(s, tecla('s'));
    for _ in 0..20 {
        let t = tela(s);
        let modal = t.painel_em_volta("Refinando");
        let itens = t.itens_do(modal);
        let alvo = itens
            .iter()
            .position(|l| l.contains(nome))
            .unwrap_or_else(|| panic!("o pick não oferece {nome:?}: {itens:#?}"));
        let atual = t.destacada(modal);
        let aqui = itens
            .iter()
            .position(|l| *l == atual)
            .unwrap_or_else(|| panic!("a fase em destaque não está no pick:\n{}", t.texto()));
        if aqui == alvo {
            enter(s);
            return;
        }
        aperta(s, tecla(if aqui < alvo { 'j' } else { 'k' }));
    }
    panic!("não consegui escolher {nome:?}:\n{}", tela(s).texto());
}

/// Afirma que o pedido é o de abrir vários arquivos, estes, nesta ordem:
/// `Pedido::AbrirVarios(Vec<PathBuf>)`, conferido pelo `Debug` derivado do
/// `Pedido` (o teste não nomeia a variante; ver `main.rs`).
pub fn pede_abrir_varias(p: &Pedido, caminhos: &[PathBuf]) {
    let esperado = format!("AbrirVarios({:?})", caminhos.to_vec());
    assert_eq!(
        format!("{p:?}"),
        esperado,
        "o pedido tinha de ser abrir estes arquivos, nesta ordem"
    );
}

// ---------------------------------------------------------------------------
// A tela (cópia da fatia 7, com o `titulo_do` da 9b)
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
const VERTICAL: [&str; 3] = ["│", "┃", "║"];

/// A tela de `s` em `LARGURA` × `ALTURA`.
pub fn tela(s: &Sessao) -> Tela {
    tela_de(s, LARGURA, ALTURA)
}

/// A tela de `s` em `largura` × `altura`.
pub fn tela_de(s: &Sessao, largura: u16, altura: u16) -> Tela {
    let buf = s.tela(largura, altura);
    assert_eq!(
        (buf.area.width, buf.area.height),
        (largura, altura),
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

    pub fn contem(&self, agulha: &str) -> bool {
        self.linhas().iter().any(|l| l.contains(agulha))
    }

    /// Onde `agulha` começa na tela (coluna, linha), procurando célula a
    /// célula.
    pub fn acha(&self, agulha: &str) -> Option<(u16, u16)> {
        let alvo: Vec<char> = agulha.chars().collect();
        for y in 0..self.altura() {
            for x in 0..self.largura() {
                let mut ok = true;
                let mut i = 0;
                let mut cx = x;
                while i < alvo.len() {
                    if cx >= self.largura() {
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

    /// O painel (a moldura mais de dentro) em volta da primeira ocorrência de
    /// `agulha`: a borda à esquerda dela na mesma linha, o canto de cima
    /// dessa borda e, dali, o canto da direita e o de baixo.
    pub fn painel_em_volta(&self, agulha: &str) -> Painel {
        let (x, y) = self
            .acha(agulha)
            .unwrap_or_else(|| panic!("não achei {agulha:?} na tela:\n{}", self.texto()));
        let esq = (0..x)
            .rev()
            .find(|&c| VERTICAL.contains(&self.simbolo(c, y)))
            .unwrap_or_else(|| panic!("{agulha:?} sem borda à esquerda:\n{}", self.texto()));
        let topo = (0..y)
            .rev()
            .find(|&r| CANTO_ESQ_CIMA.contains(&self.simbolo(esq, r)))
            .unwrap_or_else(|| panic!("{agulha:?} sem canto de cima:\n{}", self.texto()));
        let dir = (esq + 1..self.largura())
            .find(|&c| CANTO_DIR_CIMA.contains(&self.simbolo(c, topo)))
            .unwrap_or_else(|| panic!("{agulha:?} sem canto direito:\n{}", self.texto()));
        let baixo = (y + 1..self.altura())
            .find(|&r| CANTO_ESQ_BAIXO.contains(&self.simbolo(esq, r)))
            .unwrap_or(self.altura());
        Painel {
            x0: esq + 1,
            x1: dir,
            y0: topo + 1,
            y1: baixo,
        }
    }

    /// O título de um painel: a linha de cima da moldura, de canto a canto.
    pub fn titulo_do(&self, p: Painel) -> String {
        self.trecho(p.y0 - 1, p.x0 - 1, p.x1 + 1)
    }

    /// O texto de cada linha de dentro do painel.
    pub fn linhas_do(&self, p: Painel) -> Vec<String> {
        (p.y0..p.y1).map(|y| self.trecho(y, p.x0, p.x1)).collect()
    }

    /// O texto de dentro do painel, aparado, sem as linhas em branco.
    pub fn itens_do(&self, p: Painel) -> Vec<String> {
        self.linhas_do(p)
            .into_iter()
            .map(|l| l.trim().to_owned())
            .filter(|l| !l.is_empty())
            .collect()
    }

    /// O "estilo de destaque" de uma linha do painel: fundo e inversão da
    /// primeira célula com texto. `None` se a linha está em branco.
    fn marca_de_destaque(&self, p: Painel, y: u16) -> Option<(Color, bool)> {
        (p.x0..p.x1)
            .find(|&x| !self.simbolo(x, y).trim().is_empty())
            .map(|x| {
                let c = &self.buf[(x, y)];
                (c.bg, c.modifier.contains(Modifier::REVERSED))
            })
    }

    /// As linhas do painel desenhadas em destaque: as que têm fundo (ou
    /// inversão) diferente do resto do painel.
    pub fn destacadas(&self, p: Painel) -> Vec<String> {
        let mut fundo: Option<(Color, bool)> = None;
        let mut marcas: Vec<(u16, (Color, bool))> = Vec::new();
        for y in p.y0..p.y1 {
            match self.marca_de_destaque(p, y) {
                Some(m) => marcas.push((y, m)),
                None => {
                    if fundo.is_none() {
                        let c = &self.buf[(p.x0, y)];
                        fundo = Some((c.bg, c.modifier.contains(Modifier::REVERSED)));
                    }
                }
            }
        }
        let fundo = fundo.unwrap_or_else(|| {
            let mut conta: Vec<((Color, bool), usize)> = Vec::new();
            for (_, m) in &marcas {
                match conta.iter_mut().find(|(k, _)| k == m) {
                    Some((_, n)) => *n += 1,
                    None => conta.push((*m, 1)),
                }
            }
            conta
                .into_iter()
                .max_by_key(|(_, n)| *n)
                .map(|(k, _)| k)
                .unwrap_or((Color::Reset, false))
        });
        marcas
            .into_iter()
            .filter(|(_, m)| *m != fundo)
            .map(|(y, _)| self.trecho(y, p.x0, p.x1).trim().to_owned())
            .collect()
    }

    /// A única linha em destaque do painel.
    pub fn destacada(&self, p: Painel) -> String {
        let d = self.destacadas(p);
        assert_eq!(
            d.len(),
            1,
            "o painel tinha de ter exatamente uma linha em destaque, tem {d:?}; tela:\n{}",
            self.texto()
        );
        d.into_iter().next().expect("uma")
    }

    /// O painel das tasks (título `Tasks…`).
    pub fn tasks(&self) -> Painel {
        self.painel("Tasks")
    }

    /// O painel dos projetos.
    pub fn projetos(&self) -> Painel {
        self.painel("Projetos")
    }

    /// O título do painel das tasks, de canto a canto.
    pub fn titulo_das_tasks(&self) -> String {
        self.titulo_do(self.tasks())
    }

    /// A barra de baixo (a última linha), aparada.
    pub fn barra(&self) -> String {
        self.trecho(self.altura() - 1, 0, self.largura())
            .trim()
            .to_owned()
    }

    /// A cor do texto da barra: a da primeira célula com texto.
    pub fn cor_da_barra(&self) -> Color {
        let y = self.altura() - 1;
        let x = (0..self.largura())
            .find(|&x| !self.simbolo(x, y).trim().is_empty())
            .unwrap_or_else(|| panic!("a barra está vazia:\n{}", self.texto()));
        self.buf[(x, y)].fg
    }
}

/// Os itens (linhas com texto) do painel das tasks.
pub fn itens_das_tasks(t: &Tela) -> Vec<String> {
    t.itens_do(t.tasks())
}

/// Afirma a ordem dos ids na lista de tasks (cada item traz o seu id, e são
/// só estes).
pub fn ids_na_lista(t: &Tela, ids: &[&str]) {
    let itens = itens_das_tasks(t);
    assert_eq!(
        itens.len(),
        ids.len(),
        "itens da lista: {itens:#?}; esperava {ids:?}"
    );
    for (item, id) in itens.iter().zip(ids) {
        assert!(
            tem_o_id(item, id),
            "esperava {id:?} nesta posição, veio {item:?}; lista: {itens:#?}"
        );
    }
}

/// A task em destaque na lista traz `id`.
pub fn selecionada(t: &Tela, id: &str) {
    let d = t.destacada(t.tasks());
    assert!(
        tem_o_id(&d, id),
        "a task em destaque devia ser {id:?}, é {d:?}; tela:\n{}",
        t.texto()
    );
}

/// O projeto em destaque contém `nome`.
pub fn projeto_selecionado(t: &Tela, nome: &str) {
    let d = t.destacada(t.projetos());
    assert!(
        d.contains(nome),
        "o projeto em destaque devia ser {nome:?}, é {d:?}; tela:\n{}",
        t.texto()
    );
}

/// Verdadeiro se o item traz `id` como palavra inteira (o que vem antes e
/// depois não é letra, dígito nem `-`).
pub fn tem_o_id(item: &str, id: &str) -> bool {
    posicao_do_id(item, id).is_some()
}

/// A posição (em bytes) do id como palavra inteira no item.
pub fn posicao_do_id(item: &str, id: &str) -> Option<usize> {
    let de_id = |c: char| c.is_alphanumeric() || c == '-';
    let mut desde = 0;
    while let Some(i) = item[desde..].find(id) {
        let i = desde + i;
        let antes = item[..i].chars().next_back();
        let depois = item[i + id.len()..].chars().next();
        if !antes.is_some_and(de_id) && !depois.is_some_and(de_id) {
            return Some(i);
        }
        desde = i + id.len();
    }
    None
}

/// O item da lista de tasks que traz `id` (tem de haver exatamente um).
pub fn item_de(t: &Tela, id: &str) -> String {
    let itens: Vec<String> = itens_das_tasks(t)
        .into_iter()
        .filter(|l| tem_o_id(l, id))
        .collect();
    assert_eq!(
        itens.len(),
        1,
        "esperava um item com {id:?} na lista, há {itens:?}; tela:\n{}",
        t.texto()
    );
    itens.into_iter().next().expect("um")
}

/// Os ids, entre `ids`, cuja linha na lista traz a `●`, na ordem da lista.
pub fn marcadas(t: &Tela, ids: &[&str]) -> Vec<String> {
    itens_das_tasks(t)
        .into_iter()
        .filter_map(|item| {
            let id = ids.iter().find(|id| tem_o_id(&item, id))?;
            item.contains(BOLINHA).then(|| id.to_string())
        })
        .collect()
}

/// Afirma que, na lista visível, levam a `●` exatamente as tasks `com` (uma
/// `●` por linha marcada) e nenhuma outra linha a leva.
pub fn so_estas_marcadas(t: &Tela, com: &[&str]) {
    let itens = itens_das_tasks(t);
    for item in &itens {
        let marcada = com.iter().any(|id| tem_o_id(item, id));
        let n = item.matches(BOLINHA).count();
        assert_eq!(
            n,
            usize::from(marcada),
            "a linha {item:?} tinha de ter {} `{BOLINHA}`; marcadas esperadas {com:?}; tela:\n{}",
            usize::from(marcada),
            t.texto()
        );
    }
    for id in com {
        assert!(
            itens.iter().any(|l| tem_o_id(l, id)),
            "a marcada {id:?} tinha de estar na lista: {itens:#?}"
        );
    }
}

/// A largura em que o título das tasks se lê: larga o bastante para o
/// título com `+arquivadas`, o filtro e a contagem não ser cortado pela
/// moldura.
pub const LARGURA_DO_TITULO: u16 = 200;

/// Afirma que o título do painel das tasks traz `N marcadas`.
pub fn titulo_conta(s: &Sessao, n: usize) {
    let titulo = tela_de(s, LARGURA_DO_TITULO, ALTURA).titulo_das_tasks();
    assert!(
        titulo.contains(&format!("{n} marcadas")),
        "o título das tasks tinha de contar {n} marcadas: {titulo:?}"
    );
}

/// Afirma que o título do painel das tasks não traz contagem nenhuma.
pub fn titulo_sem_contagem(s: &Sessao) {
    let titulo = tela_de(s, LARGURA_DO_TITULO, ALTURA).titulo_das_tasks();
    assert!(
        !titulo.contains("marcad"),
        "sem marca visível, o título não conta nada: {titulo:?}"
    );
}
