//! O markdown do preview, renderizado à mão (task `preview-renderiza-markdown`,
//! "Desenho fechado em 20/11"): `renderiza` é uma função pura, do conteúdo do
//! arquivo para as linhas que o `tela::preview` desenha.
//!
//! O que muda de cara: as linhas 1 a 3 do bloco somem (o cabeçalho do preview
//! já as mostra) e da 4 em diante vêm com `▎` na cor da fase; o frontmatter
//! sai inteiro, em cinza; títulos, `[[wikilink]]`, `[texto](url)`, negrito,
//! itálico e código viram estilo, sem as marcas; `- [ ]` e `- [x]` viram `☐` e
//! `☑`; linhas em branco seguidas viram uma. Ficam cruas a tabela, o bloco de
//! código (em amarelo, sem as linhas de crases), `~~`, `==`, HTML e URL solta.
//!
//! O parágrafo reflui (Q6 da task): as linhas do arquivo viram um texto só,
//! quebrado em `largura` colunas à mão, porque a lista leva recuo na
//! continuação e o `Wrap` do ratatui não sabe fazer isso. Os wikilinks saem do
//! `freitask_core::links::scan`, rodado sobre o texto de cada parágrafo já
//! juntado: não há uma segunda regra de wikilink aqui, e o que o scanner pula
//! (bloco cercado e code span) fica como está.

use std::collections::HashMap;

use freitask_core::links::{self, Link};
use freitask_core::md;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

/// A barra do bloco, na cor da fase.
const BARRA: &str = "▎ ";

/// Quantas linhas do bloco o cabeçalho do preview já mostra (título, link e a
/// linha 3).
const LINHAS_DO_CABECALHO: usize = 3;

/// As linhas do preview de `conteudo` em `largura` colunas, com a barra na
/// `cor_da_fase`. `largura` é a de dentro da moldura.
pub fn renderiza(conteudo: &str, largura: usize, cor_da_fase: Color) -> Vec<Line<'static>> {
    let mut linhas: Vec<Ln> = Vec::new();
    for pedaco in conteudo.split_inclusive('\n') {
        // Como o `links::scan` vê a linha: sem o `\n` nem o `\r` do CRLF.
        let texto = pedaco
            .strip_suffix('\n')
            .map(|l| l.strip_suffix('\r').unwrap_or(l))
            .unwrap_or(pedaco);
        linhas.push(Ln { texto });
    }

    let ctx = Ctx {
        largura,
        cor: cor_da_fase,
    };

    let inteiras: Vec<String> = linhas.iter().map(|l| l.texto.to_string()).collect();
    let inicio = md::content_start(&inteiras);
    // As linhas do bloco que o cabeçalho já mostra.
    let oculta =
        md::first_block_range(&inteiras).map(|(s, f)| s..=f.min(s + LINHAS_DO_CABECALHO - 1));

    let mut acum = Acum::default();
    for l in &linhas[..inicio] {
        acum.cru(l.texto, cinza(), &[], largura);
    }
    let corpo: Vec<Ln> = (inicio..linhas.len())
        .filter(|i| !oculta.as_ref().is_some_and(|o| o.contains(i)))
        .map(|i| linhas[i])
        .collect();
    blocos(&ctx, &corpo, &[], &mut acum);
    if acum.ultimo_branco {
        acum.linhas.pop();
    }
    acum.linhas
}

// ---------------------------------------------------------------------------
// Estilos
// ---------------------------------------------------------------------------

/// O frontmatter e a régua `---`.
fn cinza() -> Style {
    Style::default().fg(Color::DarkGray)
}

fn codigo() -> Style {
    Style::default().fg(Color::Yellow)
}

fn titulo() -> Style {
    Style::default()
        .fg(Color::Magenta)
        .add_modifier(Modifier::BOLD)
}

// ---------------------------------------------------------------------------
// Contexto e acumulador
// ---------------------------------------------------------------------------

/// Uma linha do arquivo.
#[derive(Clone, Copy)]
struct Ln<'a> {
    texto: &'a str,
}

struct Ctx {
    largura: usize,
    cor: Color,
}

/// As linhas prontas. Uma linha em branco nunca vem depois de outra, nem no
/// começo: é o "linhas em branco seguidas viram uma só".
#[derive(Default)]
struct Acum {
    linhas: Vec<Line<'static>>,
    ultimo_branco: bool,
}

impl Acum {
    fn linha(&mut self, spans: Vec<Span<'static>>) {
        self.linhas.push(Line::from(spans));
        self.ultimo_branco = false;
    }

    fn branco(&mut self, pre: &[Span<'static>]) {
        if self.linhas.is_empty() || self.ultimo_branco {
            return;
        }
        self.linhas.push(Line::from(pre.to_vec()));
        self.ultimo_branco = true;
    }

    /// Uma linha que fica como está (código, tabela, frontmatter, régua): sem
    /// interpretar nada, quebrada em `largura` entre palavras (o recuo e os
    /// espaços de dentro ficam) e, só quando a palavra não cabe sozinha, no
    /// meio dela. Nunca sobra espaço no fim de uma linha: o `Wrap` do ratatui
    /// transforma uma linha de espaços em duas, e o corpo não pode entregar
    /// uma.
    fn cru(&mut self, texto: &str, estilo: Style, pre: &[Span<'static>], largura: usize) {
        let disponivel = largura.saturating_sub(larg_spans(pre)).max(1);
        let texto = texto.replace('\t', "    ");
        let texto = texto.trim_end();
        let mut cru = Cru {
            acum: self,
            pre,
            estilo,
            disponivel,
            atual: String::new(),
            w: 0,
            tem_palavra: false,
        };
        let mut pendente = String::new();
        let mut inicio = true;
        for (espaco, trecho) in corridas(texto) {
            if espaco {
                if inicio {
                    // O recuo da linha.
                    cru.atual.push_str(trecho);
                    cru.w = larg_texto(trecho);
                } else {
                    pendente = trecho.to_string();
                }
                continue;
            }
            inicio = false;
            cru.palavra(trecho, &pendente);
            pendente.clear();
        }
        cru.fim();
    }

    fn linha_crua(&mut self, pre: &[Span<'static>], texto: String, estilo: Style) {
        let mut spans = pre.to_vec();
        spans.push(Span::styled(texto, estilo));
        self.linha(spans);
    }
}

fn larg_char(c: char) -> usize {
    let mut b = [0u8; 4];
    Span::raw(&*c.encode_utf8(&mut b)).width()
}

fn larg_texto(t: &str) -> usize {
    Span::raw(t).width()
}

/// O texto em corridas de espaço e de não espaço: `(é_espaço, trecho)`.
fn corridas(texto: &str) -> Vec<(bool, &str)> {
    let mut out = Vec::new();
    let mut ini = 0;
    let mut espaco = None;
    for (i, c) in texto.char_indices() {
        let e = c.is_whitespace();
        if espaco.is_some_and(|antes| antes != e) {
            out.push((espaco.unwrap_or(false), &texto[ini..i]));
            ini = i;
        }
        espaco = Some(e);
    }
    if let Some(e) = espaco {
        out.push((e, &texto[ini..]));
    }
    out
}

/// A linha crua que se monta, palavra a palavra.
struct Cru<'a> {
    acum: &'a mut Acum,
    pre: &'a [Span<'static>],
    estilo: Style,
    disponivel: usize,
    atual: String,
    w: usize,
    tem_palavra: bool,
}

impl Cru<'_> {
    fn quebra(&mut self) {
        let pronta = std::mem::take(&mut self.atual);
        self.acum.linha_crua(self.pre, pronta, self.estilo);
        self.w = 0;
        self.tem_palavra = false;
    }

    fn palavra(&mut self, palavra: &str, antes: &str) {
        let ww = larg_texto(palavra);
        let sw = if self.tem_palavra {
            larg_texto(antes)
        } else {
            0
        };
        if self.w + sw + ww <= self.disponivel {
            if self.tem_palavra {
                self.atual.push_str(antes);
            }
            self.atual.push_str(palavra);
            self.w += sw + ww;
            self.tem_palavra = true;
            return;
        }
        // Não cabe: a palavra abre a linha seguinte, sem o recuo nem o espaço.
        if self.tem_palavra {
            self.quebra();
        } else {
            self.atual.clear();
            self.w = 0;
        }
        if ww <= self.disponivel {
            self.atual.push_str(palavra);
            self.w = ww;
            self.tem_palavra = true;
            return;
        }
        // Mais larga que a linha: quebra no meio.
        for c in palavra.chars() {
            let cw = larg_char(c);
            if self.w + cw > self.disponivel && !self.atual.is_empty() {
                self.quebra();
            }
            self.atual.push(c);
            self.w += cw;
        }
        self.tem_palavra = true;
    }

    fn fim(&mut self) {
        // Uma linha só de espaços sai vazia: sem espaço nenhum.
        if !self.tem_palavra {
            self.atual.clear();
        }
        self.quebra();
    }
}

fn larg_spans(spans: &[Span<'_>]) -> usize {
    spans.iter().map(Span::width).sum()
}

// ---------------------------------------------------------------------------
// Blocos
// ---------------------------------------------------------------------------

/// O que uma linha é, pelo começo dela.
enum Tipo {
    Branco,
    Cerca,
    Citacao,
    Tabela,
    Regua,
    /// O byte em que o texto do título começa.
    Titulo(usize),
    Item(Item),
    Texto,
}

struct Item {
    /// Colunas de recuo no arquivo.
    recuo: usize,
    /// O que sai antes do texto: `- `, `1. `, `☐ `, `☑ `.
    marcador: String,
    /// O byte em que o texto do item começa.
    corpo: usize,
}

fn tipo(l: &str) -> Tipo {
    let aparada = l.trim();
    if aparada.is_empty() {
        return Tipo::Branco;
    }
    if aparada.starts_with("```") {
        return Tipo::Cerca;
    }
    if md::eh_quote(l) {
        return Tipo::Citacao;
    }
    if aparada.starts_with('|') {
        return Tipo::Tabela;
    }
    if eh_regua(aparada) {
        return Tipo::Regua;
    }
    if let Some(corpo) = titulo_a_partir_de(l) {
        return Tipo::Titulo(corpo);
    }
    match item(l) {
        Some(i) => Tipo::Item(i),
        None => Tipo::Texto,
    }
}

/// `---`, `***` ou `___` (três ou mais, com espaços entre).
fn eh_regua(aparada: &str) -> bool {
    let Some(c) = aparada.chars().next().filter(|c| "-*_".contains(*c)) else {
        return false;
    };
    aparada.chars().all(|x| x == c || x == ' ') && aparada.chars().filter(|x| *x == c).count() >= 3
}

/// De `#` a `######` seguidos de espaço (ou do fim da linha): o byte em que o
/// texto começa.
fn titulo_a_partir_de(l: &str) -> Option<usize> {
    let sem_recuo = l.trim_start_matches(' ');
    let recuo = l.len() - sem_recuo.len();
    if recuo > 3 {
        return None;
    }
    let hashes = sem_recuo.chars().take_while(|c| *c == '#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let resto = &sem_recuo[hashes..];
    if !resto.is_empty() && !resto.starts_with([' ', '\t']) {
        return None;
    }
    let espacos = resto.len() - resto.trim_start().len();
    Some(recuo + hashes + espacos)
}

fn item(l: &str) -> Option<Item> {
    let mut recuo = 0;
    let mut lead = 0;
    for c in l.chars() {
        match c {
            ' ' => recuo += 1,
            '\t' => recuo += 4,
            _ => break,
        }
        lead += 1;
    }
    let resto = &l[lead..];
    let (mut marcador, mut apos) =
        if let Some(c) = resto.chars().next().filter(|c| "-*+".contains(*c)) {
            let depois = &resto[1..];
            if !(depois.is_empty() || depois.starts_with([' ', '\t'])) {
                return None;
            }
            (format!("{c} "), 1)
        } else {
            let digitos = resto.chars().take_while(char::is_ascii_digit).count();
            if !(1..=9).contains(&digitos) {
                return None;
            }
            let sep = resto[digitos..]
                .chars()
                .next()
                .filter(|c| ".)".contains(*c))?;
            let depois = &resto[digitos + 1..];
            if !(depois.is_empty() || depois.starts_with([' ', '\t'])) {
                return None;
            }
            (format!("{}{sep} ", &resto[..digitos]), digitos + 1)
        };
    let depois = &resto[apos..];
    let espacos = depois.len() - depois.trim_start().len();
    apos += espacos;
    let corpo = &resto[apos..];
    for (caixa, glifo) in [("[ ]", '☐'), ("[x]", '☑'), ("[X]", '☑')] {
        if let Some(r) = corpo.strip_prefix(caixa)
            && (r.is_empty() || r.starts_with([' ', '\t']))
        {
            let r_esp = r.len() - r.trim_start().len();
            if marcador.starts_with(|c: char| c.is_ascii_digit()) {
                marcador.push(glifo);
                marcador.push(' ');
            } else {
                marcador = format!("{glifo} ");
            }
            apos += caixa.len() + r_esp;
            break;
        }
    }
    Some(Item {
        recuo,
        marcador,
        corpo: lead + apos,
    })
}

/// As colunas de recuo no começo da linha (o tab vale quatro).
fn recuo_de(l: &str) -> usize {
    l.chars()
        .map_while(|c| match c {
            ' ' => Some(1),
            '\t' => Some(4),
            _ => None,
        })
        .sum()
}

fn blocos(ctx: &Ctx, linhas: &[Ln], pre: &[Span<'static>], acum: &mut Acum) {
    let n = linhas.len();
    let mut i = 0;
    while i < n {
        let l = linhas[i];
        match tipo(l.texto) {
            Tipo::Branco => {
                acum.branco(pre);
                i += 1;
            }
            Tipo::Cerca => {
                i += 1;
                while i < n {
                    let t = linhas[i].texto;
                    i += 1;
                    if t.trim().starts_with("```") {
                        break;
                    }
                    acum.cru(t, codigo(), pre, ctx.largura);
                }
            }
            Tipo::Citacao => {
                let mut dentro = Vec::new();
                while i < n && md::eh_quote(linhas[i].texto) {
                    let t = linhas[i].texto;
                    let resto = md::strip_quote(t);
                    let corte = t.len() - resto.len();
                    dentro.push(Ln { texto: &t[corte..] });
                    i += 1;
                }
                let mut com_barra = pre.to_vec();
                com_barra.push(Span::styled(BARRA, Style::default().fg(ctx.cor)));
                let (antes_n, antes_branco) = (acum.linhas.len(), acum.ultimo_branco);
                blocos(ctx, &dentro, &com_barra, acum);
                // Uma `>` vazia no fim da citação não deixa uma barra solta.
                if acum.ultimo_branco && acum.linhas.len() > antes_n {
                    acum.linhas.pop();
                    acum.ultimo_branco = acum.linhas.len() == antes_n && antes_branco;
                }
            }
            Tipo::Tabela => {
                acum.cru(l.texto, Style::default(), pre, ctx.largura);
                i += 1;
            }
            Tipo::Regua => {
                acum.cru(l.texto.trim(), cinza(), pre, ctx.largura);
                i += 1;
            }
            Tipo::Titulo(corpo) => {
                let texto = Texto::de(&[Ln {
                    texto: &l.texto[corpo..],
                }]);
                let segs = texto.inline(titulo());
                acum.envolve(segs, ctx.largura, pre.to_vec(), pre.to_vec());
                i += 1;
            }
            Tipo::Item(it) => {
                let mut partes = vec![Ln {
                    texto: &l.texto[it.corpo..],
                }];
                i += 1;
                while i < n && matches!(tipo(linhas[i].texto), Tipo::Texto) {
                    partes.push(linhas[i]);
                    i += 1;
                }
                // Parágrafos do mesmo item depois de uma linha em branco: os
                // que vêm mais recuados que o marcador.
                let mut seguintes: Vec<Vec<Ln>> = Vec::new();
                loop {
                    let mut j = i;
                    while j < n && matches!(tipo(linhas[j].texto), Tipo::Branco) {
                        j += 1;
                    }
                    if j == i
                        || j >= n
                        || !matches!(tipo(linhas[j].texto), Tipo::Texto)
                        || recuo_de(linhas[j].texto) <= it.recuo
                    {
                        break;
                    }
                    let mut paragrafo = Vec::new();
                    while j < n && matches!(tipo(linhas[j].texto), Tipo::Texto) {
                        paragrafo.push(linhas[j]);
                        j += 1;
                    }
                    seguintes.push(paragrafo);
                    i = j;
                }
                let mut primeiro = pre.to_vec();
                primeiro.push(Span::raw(format!(
                    "{}{}",
                    " ".repeat(it.recuo),
                    it.marcador
                )));
                let largura_do_marcador = it.recuo + Span::raw(&*it.marcador).width();
                let mut resto = pre.to_vec();
                resto.push(Span::raw(" ".repeat(largura_do_marcador)));
                let segs = Texto::de(&partes).inline(Style::default());
                acum.envolve(segs, ctx.largura, primeiro, resto.clone());
                for paragrafo in seguintes {
                    acum.branco(pre);
                    let segs = Texto::de(&paragrafo).inline(Style::default());
                    acum.envolve(segs, ctx.largura, resto.clone(), resto.clone());
                }
            }
            Tipo::Texto => {
                let mut partes = vec![l];
                i += 1;
                while i < n && matches!(tipo(linhas[i].texto), Tipo::Texto) {
                    partes.push(linhas[i]);
                    i += 1;
                }
                let segs = Texto::de(&partes).inline(Style::default());
                acum.envolve(segs, ctx.largura, pre.to_vec(), pre.to_vec());
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Inline
// ---------------------------------------------------------------------------

/// Um trecho de texto com um estilo só.
struct Seg(String, Style);

/// As linhas de um parágrafo juntas por espaço. Os wikilinks e os pares de
/// crases são os do parágrafo, não os de cada linha do arquivo: o parágrafo
/// reflui, e um código ou um negrito que começa numa linha e acaba na seguinte
/// é um só, como no CommonMark. Por isso o `links::scan` roda sobre o texto
/// juntado, e não sobre o arquivo.
struct Texto {
    s: String,
    /// Os wikilinks, pelo byte em que o `[[` começa.
    links: HashMap<usize, Link>,
}

impl Texto {
    fn de(partes: &[Ln]) -> Self {
        let aparadas: Vec<&str> = partes.iter().map(|p| p.texto.trim()).collect();
        let s = aparadas.join(" ");
        let links = links::scan(&s)
            .into_iter()
            .map(|l| (l.inner.start - 2, l))
            .collect();
        Self { s, links }
    }

    fn inline(&self, base: Style) -> Vec<Seg> {
        let mut out = Vec::new();
        self.trecho(0, self.s.len(), base, &mut out);
        out
    }

    fn trecho(&self, a: usize, b: usize, estilo: Style, out: &mut Vec<Seg>) {
        let s = self.s.as_str();
        let bytes = s.as_bytes();
        let mut lit = String::new();
        let mut i = a;
        while i < b {
            let achou: Option<usize> = match bytes[i] {
                b'`' => self.codigo(i, b).map(|(ini, fim, prox)| {
                    solta(&mut lit, estilo, out);
                    out.push(Seg(s[ini..fim].to_string(), estilo.patch(codigo())));
                    prox
                }),
                b'[' if i + 1 < b && bytes[i + 1] == b'[' => {
                    self.wikilink(i, b).map(|(texto, prox)| {
                        solta(&mut lit, estilo, out);
                        out.push(Seg(texto, estilo.add_modifier(Modifier::UNDERLINED)));
                        prox
                    })
                }
                b'[' => link_md(s, i, b).map(|(ini, fim, prox)| {
                    solta(&mut lit, estilo, out);
                    self.trecho(ini, fim, estilo.add_modifier(Modifier::UNDERLINED), out);
                    prox
                }),
                b'*' if i + 1 < b && bytes[i + 1] == b'*' => fecho_negrito(s, i, b).map(|j| {
                    solta(&mut lit, estilo, out);
                    self.trecho(i + 2, j, estilo.add_modifier(Modifier::BOLD), out);
                    j + 2
                }),
                b'_' => fecho_italico(s, i, b).map(|j| {
                    solta(&mut lit, estilo, out);
                    self.trecho(i + 1, j, estilo.add_modifier(Modifier::ITALIC), out);
                    j + 1
                }),
                _ => None,
            };
            if let Some(prox) = achou {
                i = prox;
                continue;
            }
            let Some(c) = s[i..].chars().next() else {
                break;
            };
            lit.push(c);
            i += c.len_utf8();
        }
        solta(&mut lit, estilo, out);
    }

    /// O par de crases que abre em `i`: o miolo (`ini..fim`) e o byte depois
    /// da crase que fecha. O par é do parágrafo, não da linha do arquivo: o
    /// parágrafo reflui, e um código que começa numa linha e acaba na seguinte
    /// é um código só, como no CommonMark.
    fn codigo(&self, i: usize, b: usize) -> Option<(usize, usize, usize)> {
        let rel = self.s[i + 1..b].find('`')?;
        Some((i + 1, i + 1 + rel, i + rel + 2))
    }

    /// O wikilink que o `scan` achou começando em `i`: o que se mostra e o
    /// byte depois do `]]`.
    fn wikilink(&self, i: usize, b: usize) -> Option<(String, usize)> {
        let l = self.links.get(&i)?;
        let prox = l.inner.end + 2;
        if prox > b {
            return None;
        }
        Some((rotulo(&self.s, l), prox))
    }
}

fn solta(lit: &mut String, estilo: Style, out: &mut Vec<Seg>) {
    if !lit.is_empty() {
        out.push(Seg(std::mem::take(lit), estilo));
    }
}

/// O que o wikilink mostra: o alias; sem alias, o último trecho do caminho
/// (com o `#seção` ou `^bloco`, se houver).
fn rotulo(conteudo: &str, l: &Link) -> String {
    let alias = conteudo[l.alias.clone()].trim();
    if !alias.is_empty() {
        return alias.to_string();
    }
    let alvo = &conteudo[l.target.clone()];
    let ultimo = alvo.rsplit('/').next().unwrap_or(alvo);
    let texto = format!("{ultimo}{}", &conteudo[l.sub.clone()]);
    if texto.is_empty() {
        conteudo[l.inner.clone()].to_string()
    } else {
        texto
    }
}

/// A primeira ocorrência de `agulha` em `s[de..b]` fora de um par de crases: o
/// code span tem precedência sobre o resto (`**ver `a**b`**` é um negrito com
/// um código dentro), como no CommonMark.
fn acha_fora_de_codigo(s: &str, de: usize, b: usize, agulha: &str) -> Option<usize> {
    let mut i = de;
    while i < b {
        if s.as_bytes()[i] == b'`'
            && let Some(rel) = s[i + 1..b].find('`')
        {
            i += rel + 2;
            continue;
        }
        if s[i..b].starts_with(agulha) {
            return Some(i);
        }
        i += s[i..].chars().next()?.len_utf8();
    }
    None
}

/// `[texto](url)` que abre em `i`: o miolo do texto (`ini..fim`) e o byte
/// depois do `)`.
fn link_md(s: &str, i: usize, b: usize) -> Option<(usize, usize, usize)> {
    let fecha = acha_fora_de_codigo(s, i + 1, b, "]")?;
    if fecha == i + 1 || !s[fecha + 1..b].starts_with('(') {
        return None;
    }
    let url = s[fecha + 2..b].find(')')?;
    Some((i + 1, fecha, fecha + 2 + url + 1))
}

/// O `**` que fecha o que abre em `i`: o texto não começa nem termina em
/// espaço.
fn fecho_negrito(s: &str, i: usize, b: usize) -> Option<usize> {
    if s[i + 2..b].chars().next()?.is_whitespace() {
        return None;
    }
    let mut de = i + 2;
    while de <= b {
        let j = acha_fora_de_codigo(s, de, b, "**")?;
        if j > i + 2 && !s[..j].ends_with(char::is_whitespace) {
            return Some(j);
        }
        de = j + 2;
    }
    None
}

/// O `_` que fecha o que abre em `i`. Como no CommonMark, o `_` de dentro de
/// palavra (`bloqueada_por`) não abre nem fecha.
fn fecho_italico(s: &str, i: usize, b: usize) -> Option<usize> {
    if s[..i]
        .chars()
        .next_back()
        .is_some_and(char::is_alphanumeric)
    {
        return None;
    }
    let primeiro = s[i + 1..b].chars().next()?;
    if primeiro.is_whitespace() || primeiro == '_' {
        return None;
    }
    let mut de = i + 1;
    while de <= b {
        let j = acha_fora_de_codigo(s, de, b, "_")?;
        let antes = s[..j].chars().next_back();
        let depois = s[j + 1..b].chars().next();
        if j > i + 1
            && antes.is_some_and(|c| !c.is_whitespace() && c != '_')
            && depois.is_none_or(|c| !c.is_alphanumeric())
        {
            return Some(j);
        }
        de = j + 1;
    }
    None
}

// ---------------------------------------------------------------------------
// Quebra de linha
// ---------------------------------------------------------------------------

/// Uma palavra: pedaços sem espaço, cada um com o seu estilo.
struct Palavra {
    partes: Vec<(String, Style)>,
    larg: usize,
}

fn palavras(segs: &[Seg]) -> Vec<Palavra> {
    let mut out = Vec::new();
    let mut atual: Option<Palavra> = None;
    for Seg(texto, estilo) in segs {
        for c in texto.chars() {
            if c.is_whitespace() {
                out.extend(atual.take());
                continue;
            }
            let p = atual.get_or_insert_with(|| Palavra {
                partes: Vec::new(),
                larg: 0,
            });
            match p.partes.last_mut() {
                Some((s, e)) if e == estilo => s.push(c),
                _ => p.partes.push((c.to_string(), *estilo)),
            }
            p.larg += larg_char(c);
        }
    }
    out.extend(atual);
    out
}

/// Monta as linhas de um parágrafo: a primeira leva `primeiro` na frente, e as
/// outras, `resto` (o recuo da lista).
struct Montador<'a> {
    acum: &'a mut Acum,
    largura: usize,
    resto: Vec<Span<'static>>,
    linha: Vec<Span<'static>>,
    w: usize,
    vazia: bool,
    ultimo: Option<Style>,
}

impl Montador<'_> {
    fn quebra(&mut self) {
        let nova = self.resto.clone();
        let pronta = std::mem::replace(&mut self.linha, nova);
        self.acum.linha(pronta);
        self.w = larg_spans(&self.linha);
        self.vazia = true;
        self.ultimo = None;
    }

    fn palavra(&mut self, p: &Palavra) {
        if !self.vazia && self.w + 1 + p.larg > self.largura {
            self.quebra();
        }
        if self.vazia && self.w + p.larg > self.largura {
            // Mais larga que a linha: quebra no meio, como o `Wrap` faria.
            for (texto, estilo) in &p.partes {
                for c in texto.chars() {
                    let cw = larg_char(c);
                    if !self.vazia && self.w + cw > self.largura {
                        self.quebra();
                    }
                    self.linha.push(Span::styled(c.to_string(), *estilo));
                    self.w += cw;
                    self.vazia = false;
                }
            }
            self.ultimo = p.partes.last().map(|(_, e)| *e);
            return;
        }
        if !self.vazia {
            // O espaço leva o estilo dos dois lados quando é o mesmo: o
            // sublinhado de um link com várias palavras não tem buracos.
            let entre = match (self.ultimo, p.partes.first()) {
                (Some(a), Some((_, b))) if a == *b => a,
                _ => Style::default(),
            };
            self.linha.push(Span::styled(" ", entre));
            self.w += 1;
        }
        for (texto, estilo) in &p.partes {
            self.linha.push(Span::styled(texto.clone(), *estilo));
        }
        self.w += p.larg;
        self.vazia = false;
        self.ultimo = p.partes.last().map(|(_, e)| *e);
    }
}

impl Acum {
    fn envolve(
        &mut self,
        segs: Vec<Seg>,
        largura: usize,
        primeiro: Vec<Span<'static>>,
        resto: Vec<Span<'static>>,
    ) {
        let w = larg_spans(&primeiro);
        let mut m = Montador {
            acum: self,
            largura: largura.max(1),
            resto,
            linha: primeiro,
            w,
            vazia: true,
            ultimo: None,
        };
        for p in palavras(&segs) {
            m.palavra(&p);
        }
        // Um item ou título sem texto ainda mostra o marcador.
        let pronta = std::mem::take(&mut m.linha);
        self.linha(pronta);
    }
}

#[cfg(test)]
mod testes {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use proptest::collection::vec;
    use proptest::prelude::*;
    use proptest::sample::select;

    use super::*;

    const FASE: Color = Color::Blue;

    fn texto(l: &Line) -> String {
        l.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    fn textos(ls: &[Line]) -> Vec<String> {
        ls.iter().map(texto).collect()
    }

    fn render(md: &str, largura: usize) -> Vec<String> {
        textos(&renderiza(md, largura, FASE))
    }

    /// O estilo da primeira célula que começa por `agulha`.
    fn estilo_de(ls: &[Line], agulha: &str) -> Style {
        for l in ls {
            if let Some(s) = l.spans.iter().find(|s| s.content.contains(agulha)) {
                return s.style;
            }
        }
        panic!("{agulha:?} não está em {:?}", textos(ls));
    }

    #[test]
    fn o_bloco_perde_as_tres_primeiras_linhas_e_a_quarta_leva_a_barra() {
        let md = "> [!todo] Título\n> [[projects/a/tasks/x|x]]\n> _descrição_\n> porque **sim**\n> e mais\n\ncorpo\n";
        let ls = renderiza(md, 40, FASE);
        assert_eq!(textos(&ls), ["▎ porque sim e mais", "", "corpo"]);
        assert_eq!(ls[0].spans[0].content, "▎ ");
        assert_eq!(ls[0].spans[0].style.fg, Some(FASE));
    }

    #[test]
    fn o_bloco_de_tres_linhas_some_inteiro_e_o_de_duas_tambem() {
        assert_eq!(
            render("> [!todo] T\n> [[a|a]]\n> d\n\ncorpo\n", 40),
            ["corpo"]
        );
        assert_eq!(render("> [!todo] T\n> [[a|a]]\n\ncorpo\n", 40), ["corpo"]);
    }

    #[test]
    fn so_o_primeiro_bloco_perde_linhas() {
        let md = "> [!todo] T\n> a\n> b\n\ntexto\n\n> citação\n> de novo\n";
        assert_eq!(render(md, 40), ["texto", "", "▎ citação de novo"]);
    }

    #[test]
    fn o_frontmatter_sai_inteiro_e_cinza() {
        let md = "---\nprioridade: alta\ntags: [a, b]\n---\n\n> [!todo] T\n> l\n> d\n> quatro\n";
        let ls = renderiza(md, 40, FASE);
        assert_eq!(
            textos(&ls),
            [
                "---",
                "prioridade: alta",
                "tags: [a, b]",
                "---",
                "",
                "▎ quatro"
            ]
        );
        for l in &ls[..4] {
            assert_eq!(l.spans.last().unwrap().style.fg, Some(Color::DarkGray));
        }
    }

    #[test]
    fn linhas_em_branco_seguidas_viram_uma_e_nao_ha_branco_no_comeco_nem_no_fim() {
        assert_eq!(render("\n\na\n\n\n\nb\n\n\n", 40), ["a", "", "b"]);
    }

    #[test]
    fn titulos_perdem_as_marcas_e_ficam_magenta_e_negrito() {
        let ls = renderiza("# Um\n\n## Dois\n\n### Três\n\n#sem-espaco\n", 40, FASE);
        assert_eq!(
            textos(&ls),
            ["Um", "", "Dois", "", "Três", "", "#sem-espaco"]
        );
        for t in ["Um", "Dois", "Três"] {
            let e = estilo_de(&ls, t);
            assert_eq!(e.fg, Some(Color::Magenta));
            assert!(e.add_modifier.contains(Modifier::BOLD));
        }
    }

    #[test]
    fn wikilink_mostra_o_alias_ou_o_ultimo_trecho_do_caminho() {
        let md = "Ver [[projects/a/tasks/arq/caminho-longo|apelido]], [[projects/b/tasks/sem-alias]] e [[nota#seção]] e [[x\\|alias de tabela]].\n";
        let ls = renderiza(md, 100, FASE);
        assert_eq!(
            textos(&ls),
            ["Ver apelido, sem-alias e nota#seção e alias de tabela."]
        );
        assert!(
            estilo_de(&ls, "apelido")
                .add_modifier
                .contains(Modifier::UNDERLINED)
        );
        assert!(
            estilo_de(&ls, "sem-alias")
                .add_modifier
                .contains(Modifier::UNDERLINED)
        );
    }

    #[test]
    fn wikilink_em_codigo_fica_como_esta() {
        let md = "uma `[[a/b|c]]` e\n\n```\n[[a/b|c]]\n```\n";
        assert_eq!(render(md, 40), ["uma [[a/b|c]] e", "", "[[a/b|c]]"]);
    }

    #[test]
    fn link_de_markdown_mostra_o_texto_sublinhado() {
        let ls = renderiza(
            "Veja [o site](https://exemplo.com/x) agora, [vazio]() e [sem fecho(x).\n",
            100,
            FASE,
        );
        assert_eq!(textos(&ls), ["Veja o site agora, vazio e [sem fecho(x)."]);
        assert!(
            estilo_de(&ls, "site")
                .add_modifier
                .contains(Modifier::UNDERLINED)
        );
    }

    #[test]
    fn negrito_italico_e_codigo_viram_estilo() {
        let ls = renderiza(
            "a **forte** _inclinado_ `trecho` e bloqueada_por e _ solto\n",
            100,
            FASE,
        );
        assert_eq!(
            textos(&ls),
            ["a forte inclinado trecho e bloqueada_por e _ solto"]
        );
        assert!(
            estilo_de(&ls, "forte")
                .add_modifier
                .contains(Modifier::BOLD)
        );
        assert!(
            estilo_de(&ls, "inclinado")
                .add_modifier
                .contains(Modifier::ITALIC)
        );
        assert_eq!(estilo_de(&ls, "trecho").fg, Some(Color::Yellow));
    }

    #[test]
    fn marcas_se_aninham_e_atravessam_a_quebra_de_linha_do_arquivo() {
        let ls = renderiza(
            "um **negrito que\nquebra** e **[[a/b|link]] junto**\n",
            100,
            FASE,
        );
        assert_eq!(textos(&ls), ["um negrito que quebra e link junto"]);
        let e = estilo_de(&ls, "link");
        assert!(e.add_modifier.contains(Modifier::BOLD));
        assert!(e.add_modifier.contains(Modifier::UNDERLINED));
    }

    #[test]
    fn bloco_de_codigo_sai_literal_em_amarelo_sem_as_crases() {
        let md =
            "antes\n\n```sh\n# não é título\necho **x** `y` [[a|b]]\n\n  recuado\n```\n\ndepois\n";
        let ls = renderiza(md, 40, FASE);
        assert_eq!(
            textos(&ls),
            [
                "antes",
                "",
                "# não é título",
                "echo **x** `y` [[a|b]]",
                "",
                "  recuado",
                "",
                "depois"
            ]
        );
        assert_eq!(estilo_de(&ls, "echo").fg, Some(Color::Yellow));
    }

    #[test]
    fn tabela_e_regua_ficam_cruas() {
        let md = "| a | **b** |\n| --- | --- |\n\n---\n\ntexto ~~riscado~~ ==marcado== <b>x</b> https://a.b/c\n";
        assert_eq!(
            render(md, 60),
            [
                "| a | **b** |",
                "| --- | --- |",
                "",
                "---",
                "",
                "texto ~~riscado~~ ==marcado== <b>x</b> https://a.b/c"
            ]
        );
    }

    #[test]
    fn itens_caixas_e_listas_numerada_e_aninhada() {
        let md = "- [ ] aberto\n- [x] feito\n- [X] feito também\n- simples\n1. primeiro\n2) segundo\n   - aninhado\n";
        assert_eq!(
            render(md, 40),
            [
                "☐ aberto",
                "☑ feito",
                "☑ feito também",
                "- simples",
                "1. primeiro",
                "2) segundo",
                "   - aninhado",
            ]
        );
    }

    #[test]
    fn item_que_nao_cabe_quebra_com_o_recuo_do_marcador() {
        let md = "  - um item bem comprido que passa da largura\n1. numerado também comprido demais aqui\n";
        assert_eq!(
            render(md, 20),
            [
                "  - um item bem",
                "    comprido que",
                "    passa da largura",
                "1. numerado também",
                "   comprido demais",
                "   aqui",
            ]
        );
    }

    #[test]
    fn a_continuacao_do_item_reflui_no_mesmo_item() {
        let md = "1. Feito em 21/11:\n   ([[a/b|link]]).\n2. Outro\n";
        assert_eq!(render(md, 40), ["1. Feito em 21/11: (link).", "2. Outro"]);
    }

    #[test]
    fn o_paragrafo_reflui_e_a_barra_do_bloco_acompanha_a_quebra() {
        assert_eq!(
            render("primeira metade\nsegunda metade\n", 43),
            ["primeira metade segunda metade"]
        );
        assert_eq!(
            render("a b c d e f g h i j k l\n", 10),
            ["a b c d e", "f g h i j", "k l"]
        );
        let md = "> t\n> l\n> d\n> um texto comprido de bloco\n";
        assert_eq!(render(md, 14), ["▎ um texto", "▎ comprido de", "▎ bloco"]);
    }

    #[test]
    fn linha_de_codigo_e_palavra_mais_larga_que_o_painel_quebram_no_meio() {
        assert_eq!(render("abcdefghij\n", 4), ["abcd", "efgh", "ij"]);
        assert_eq!(render("```\nabcdefghij\n```\n", 4), ["abcd", "efgh", "ij"]);
    }

    #[test]
    fn largura_minuscula_nao_trava_nem_entra_em_panico() {
        for largura in 0..6 {
            let _ = render(
                "> a\n> b\n> c\n> d e\n- [ ] item longo\n   - x\n# t\n`c` **n**\n",
                largura,
            );
        }
    }

    #[test]
    fn crlf_e_arquivo_vazio() {
        assert_eq!(render("a\r\nb\r\n\r\n- c\r\n", 40), ["a b", "", "- c"]);
        assert!(render("", 40).is_empty());
        assert!(render("\n\n", 40).is_empty());
    }

    #[test]
    fn a_task_real_mostra_o_item_na_primeira_tela() {
        let md = "> [!tip] t\n> [[a/b|b]]\n> _d_\n\n\nSobra da\n[[projects/x/tasks/archived/done/dep|dep]],\nfechada em 18/11.\n\n- [ ] O `lote` lê `bloqueada` e `checklist` do `freitask list --json`.\n";
        assert_eq!(
            render(md, 43),
            [
                "Sobra da dep, fechada em 18/11.",
                "",
                "☐ O lote lê bloqueada e checklist do",
                "  freitask list --json.",
            ]
        );
    }

    // --- Achados da auditoria ---------------------------------------------

    #[test]
    fn o_codigo_que_atravessa_a_quebra_de_linha_e_um_codigo_so() {
        let ls = renderiza(
            "um `código que\ncomeça aqui` e `outro\nque também` fim\n",
            100,
            FASE,
        );
        assert_eq!(
            textos(&ls),
            ["um código que começa aqui e outro que também fim"]
        );
        assert_eq!(estilo_de(&ls, "começa").fg, Some(Color::Yellow));
        assert_eq!(estilo_de(&ls, "também").fg, Some(Color::Yellow));
    }

    #[test]
    fn o_wikilink_depois_de_um_codigo_que_atravessa_a_quebra_segue_link() {
        // O `scan` de uma linha só pareia as crases de `a` com as de `[[`; o do
        // parágrafo acha o código certo e o link.
        let ls = renderiza("`a\na` [[projects/p/tasks/x|ver]] `b`\n", 100, FASE);
        assert_eq!(textos(&ls), ["a a ver b"]);
        assert!(
            estilo_de(&ls, "ver")
                .add_modifier
                .contains(Modifier::UNDERLINED)
        );
    }

    #[test]
    fn linha_de_tabela_quebra_entre_palavras_e_so_corta_a_que_nao_cabe() {
        assert_eq!(
            render("| aaaa | bbbb | cccc |\n", 12),
            ["| aaaa |", "bbbb | cccc", "|"]
        );
        assert_eq!(render("| abcdefghijkl |\n", 8), ["|", "abcdefgh", "ijkl |"]);
        // O código também quebra entre palavras, e o recuo e os espaços de
        // dentro ficam.
        assert_eq!(
            render("```\n  um  dois tres quatro\n```\n", 12),
            ["  um  dois", "tres quatro"]
        );
    }

    #[test]
    fn a_sobra_de_uma_quebra_crua_nao_vira_linha_de_espaco() {
        let a = "a".repeat(43);
        assert_eq!(render(&format!("{a} \n"), 43), std::slice::from_ref(&a));
        assert_eq!(
            render(&format!("```\n{a} \n```\n"), 43),
            std::slice::from_ref(&a)
        );
        assert_eq!(
            render(&format!("| {} \n", &a[..40]), 43),
            [format!("| {}", &a[..40])]
        );
        assert_eq!(
            render(&format!("{a} b\n"), 43),
            [a.clone(), "b".to_string()]
        );
        let ls = renderiza(&format!("{a}   \n"), 43, FASE);
        assert!(textos(&ls).iter().all(|l| l == l.trim_end()));
    }

    #[test]
    fn o_wrap_do_ratatui_nao_toca_o_corpo() {
        let md = "```\n   \n\t\n  x  \n```\n\n| a | b |\n\ntexto **forte** `c`\n\n- item\n\n  outro\n\n> t\n> l\n> d\n> quatro\n>\n> cinco\n";
        let ls = renderiza(md, 43, FASE);
        assert_eq!(wrap_nao_toca(&ls, 43), Ok(()));
        // As linhas só de espaços do código saem vazias.
        assert_eq!(textos(&ls)[..3], ["", "", "  x"]);
    }

    #[test]
    fn o_codigo_tem_precedencia_sobre_o_negrito_e_o_italico() {
        let ls = renderiza("**ver `a**b`** fim e _ver `a_b`_ fim\n", 100, FASE);
        assert_eq!(textos(&ls), ["ver a**b fim e ver a_b fim"]);
        let ver = estilo_de(&ls, "ver");
        assert!(ver.add_modifier.contains(Modifier::BOLD));
        let cod = estilo_de(&ls, "a**b");
        assert_eq!(cod.fg, Some(Color::Yellow));
        assert!(cod.add_modifier.contains(Modifier::BOLD));
        assert_eq!(estilo_de(&ls, "a_b").fg, Some(Color::Yellow));
        // E o `]` de dentro de um código não fecha o link.
        assert_eq!(
            render("[ver `a]b` aqui](https://x.y) fim\n", 100),
            ["ver a]b aqui fim"]
        );
    }

    #[test]
    fn o_paragrafo_do_item_depois_de_linha_em_branco_leva_o_recuo() {
        assert_eq!(
            render("- item\n\n  continuação\n", 40),
            ["- item", "", "  continuação"]
        );
        assert_eq!(
            render(
                "1. item\n\n   segundo parágrafo bem comprido do item\n\n- outro\n",
                20
            ),
            [
                "1. item",
                "",
                "   segundo parágrafo",
                "   bem comprido do",
                "   item",
                "",
                "- outro",
            ]
        );
        // Sem recuo, é outro parágrafo, fora do item.
        assert_eq!(render("- item\n\ntexto\n", 40), ["- item", "", "texto"]);
    }

    // --- Propriedade: toda palavra do arquivo segue no preview ---------------

    /// Uma palavra do arquivo e o que o desenho faz com ela.
    fn palavra() -> impl Strategy<Value = String> {
        "[a-z]{1,8}"
    }

    fn palavras_de(n: usize) -> impl Strategy<Value = Vec<String>> {
        vec(palavra(), 1..=n)
    }

    /// Um pedaço de texto corrido: as "átomos" em que o markdown dele pode
    /// quebrar a linha (cada um sem espaço, ou o wikilink inteiro, que não
    /// atravessa a quebra) e as palavras que ele mostra.
    fn trecho_corrido() -> impl Strategy<Value = (Vec<String>, Vec<String>)> {
        let pontuacao = select(vec!["", "", ",", "."]);
        (0u8..11, palavras_de(3), palavra(), pontuacao).prop_map(|(k, ws, alvo, p)| {
            let junto = ws.join(" ");
            let mut vis: Vec<String> = ws;
            let mut wiki = false;
            let marcado = match k {
                1 => format!("**{junto}**"),
                2 => format!("_{junto}_"),
                3 | 10 => format!("`{junto}`"),
                4 => {
                    wiki = true;
                    format!("[[projects/p/tasks/{alvo}|{junto}]]")
                }
                5 => {
                    wiki = true;
                    vis = vec![alvo.clone()];
                    format!("[[projects/p/tasks/{alvo}]]")
                }
                6 => format!("[{junto}](https://x.y/{alvo})"),
                7 => format!("**_{junto}_**"),
                8 => {
                    wiki = true;
                    vis = vec![format!("{alvo}#sec")];
                    format!("[[projects/p/tasks/{alvo}#sec]]")
                }
                9 => {
                    wiki = true;
                    format!("[[projects/p/tasks/{alvo}#sec|{junto}]]")
                }
                _ => junto,
            };
            if let Some(u) = vis.last_mut() {
                u.push_str(p);
            }
            let texto = format!("{marcado}{p}");
            let atomos = if wiki {
                vec![texto]
            } else {
                texto.split(' ').map(String::from).collect()
            };
            (atomos, vis)
        })
    }

    /// Um parágrafo: os trechos e, para cada espaço entre dois átomos, se ali
    /// a linha do arquivo quebra. Devolve as linhas e as palavras visíveis.
    fn paragrafo() -> impl Strategy<Value = (Vec<String>, Vec<String>)> {
        (vec(trecho_corrido(), 1..=6), vec(any::<bool>(), 64)).prop_map(|(trechos, quebras)| {
            let mut linhas = vec![String::new()];
            let mut vis = Vec::new();
            let mut k = 0;
            for (atomos, v) in trechos {
                vis.extend(v);
                for a in atomos {
                    let ultima = linhas.last_mut().unwrap();
                    if ultima.is_empty() {
                        ultima.push_str(&a);
                        continue;
                    }
                    if quebras[k % quebras.len()] {
                        linhas.push(a);
                    } else {
                        ultima.push(' ');
                        ultima.push_str(&a);
                    }
                    k += 1;
                }
            }
            (linhas, vis)
        })
    }

    #[derive(Debug, Clone)]
    enum Bloco {
        Paragrafo((Vec<String>, Vec<String>)),
        Titulo(usize, Vec<String>),
        /// Recuo, marcador, o texto, o recuo da continuação (0 é a preguiçosa) e
        /// um parágrafo depois de uma linha em branco.
        Item(
            usize,
            u8,
            (Vec<String>, Vec<String>),
            usize,
            Option<Vec<String>>,
        ),
        Citacao(Vec<Vec<String>>),
        Codigo(Vec<Vec<String>>),
        Tabela(Vec<Vec<String>>),
    }

    fn bloco() -> impl Strategy<Value = Bloco> {
        prop_oneof![
            4 => paragrafo().prop_map(Bloco::Paragrafo),
            1 => (1usize..=3, palavras_de(4)).prop_map(|(n, w)| Bloco::Titulo(n, w)),
            3 => (0usize..=3, 0u8..4, paragrafo(), 0usize..=4, proptest::option::of(palavras_de(12)))
                .prop_map(|(r, k, p, c, d)| Bloco::Item(r, k, p, c, d)),
            1 => vec(palavras_de(5), 1..=3).prop_map(Bloco::Citacao),
            1 => vec(vec(select(vec!["**x**", "`y`", "[[a|b]]", "#", "-", "[]", "abc", "_z_"]).prop_map(String::from), 1..=7), 1..=3).prop_map(Bloco::Codigo),
            2 => vec(palavras_de(8), 1..=3).prop_map(Bloco::Tabela),
        ]
    }

    /// O arquivo e as palavras que o preview tem de trazer, na ordem.
    fn documento() -> impl Strategy<Value = (String, Vec<String>)> {
        (
            any::<bool>(),
            proptest::option::of(vec(palavras_de(3), 0..=3)),
            vec(bloco(), 1..=8),
        )
            .prop_map(|(fm, bl, blocos)| {
                let mut md = String::new();
                let mut vis: Vec<String> = Vec::new();
                if fm {
                    md.push_str("---\nchave: valor\ntags: [um, dois]\n---\n\n");
                    vis.extend(["---", "chave:", "valor", "tags:", "[um,", "dois]", "---"].map(String::from));
                }
                if let Some(linhas) = bl {
                    md.push_str("> [!todo] OCULTAUM\n> [[projects/p/tasks/ocultadois|ocultadois]]\n> ocultatres\n");
                    for l in &linhas {
                        md.push_str(&format!("> {}\n", l.join(" ")));
                        vis.extend(l.clone());
                    }
                    md.push('\n');
                }
                for b in blocos {
                    match b {
                        Bloco::Paragrafo((ls, v)) => {
                            md.push_str(&ls.join("\n"));
                            md.push('\n');
                            vis.extend(v);
                        }
                        Bloco::Titulo(n, w) => {
                            md.push_str(&format!("{} {}\n", "#".repeat(n), w.join(" ")));
                            vis.extend(w);
                        }
                        Bloco::Item(r, k, (ls, v), c, depois) => {
                            let marca = ["- ", "1. ", "- [ ] ", "- [x] "][k as usize];
                            md.push_str(&" ".repeat(r));
                            md.push_str(marca);
                            md.push_str(&ls.join(&format!("\n{}", " ".repeat(c))));
                            md.push('\n');
                            vis.extend(v);
                            if let Some(w) = depois {
                                md.push_str(&format!("\n{}{}\n", " ".repeat(r + 2), w.join(" ")));
                                vis.extend(w);
                            }
                        }
                        Bloco::Citacao(ls) => {
                            // A citação solta (não é o bloco do topo) leva a barra.
                            md.push_str("texto antes\n\n");
                            vis.extend(["texto", "antes"].map(String::from));
                            for l in ls {
                                md.push_str(&format!("> {}\n", l.join(" ")));
                                vis.extend(l);
                            }
                        }
                        Bloco::Codigo(ls) => {
                            md.push_str("```\n");
                            for l in ls {
                                md.push_str(&l.join(" "));
                                md.push('\n');
                                vis.extend(l);
                            }
                            md.push_str("```\n");
                        }
                        Bloco::Tabela(ls) => {
                            for l in ls {
                                md.push_str(&format!("| {} |\n", l.join(" | ")));
                                vis.push("|".into());
                                for (i, w) in l.into_iter().enumerate() {
                                    if i > 0 {
                                        vis.push("|".into());
                                    }
                                    vis.push(w);
                                }
                                vis.push("|".into());
                            }
                        }
                    }
                    md.push('\n');
                }
                (md, vis)
            })
    }

    /// As palavras do preview, na ordem do arquivo.
    fn fluxo(ls: &[Line]) -> Vec<String> {
        ls.iter()
            .flat_map(|l| {
                texto(l)
                    .split_whitespace()
                    .map(String::from)
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// `esperado` é subsequência de `real`: cada palavra do arquivo segue lá,
    /// na ordem, e o que sobra (marcador de lista, caixa, barra) é do desenho.
    fn contem_na_ordem(real: &[String], esperado: &[String]) -> Result<(), String> {
        let mut r = real.iter();
        for e in esperado {
            if !r.any(|x| x == e) {
                return Err(format!("falta {e:?} (ou fora de ordem)"));
            }
        }
        Ok(())
    }

    /// O que o `Wrap { trim: false }` do ratatui faria com as linhas: nada, se
    /// o corpo cabe e não traz linha de espaços.
    fn wrap_nao_toca(ls: &[Line<'static>], largura: usize) -> Result<(), String> {
        use ratatui::buffer::Buffer;
        use ratatui::layout::Rect;
        use ratatui::widgets::{Paragraph, Widget, Wrap};

        let area = Rect::new(0, 0, largura as u16, ls.len() as u16 + 8);
        let mut buf = Buffer::empty(area);
        Paragraph::new(ls.to_vec())
            .wrap(Wrap { trim: false })
            .render(area, &mut buf);
        for (y, l) in ls.iter().enumerate() {
            let tela: String = (0..largura)
                .map(|x| buf[(x as u16, y as u16)].symbol())
                .collect();
            if tela.trim_end() != texto(l).trim_end() {
                return Err(format!(
                    "o Wrap mexeu na linha {y}: {:?} virou {:?}",
                    texto(l),
                    tela
                ));
            }
        }
        Ok(())
    }

    proptest! {
        /// Toda palavra do arquivo segue no preview, tirando as marcas e o que
        /// o desenho esconde (as linhas 1 a 3 do bloco, o alvo do wikilink
        /// com alias, o caminho do wikilink sem alias e a url do
        /// `[texto](url)`), e nenhuma linha passa da largura.
        #[test]
        fn toda_palavra_do_arquivo_segue_no_preview(
            (md, esperado) in documento(),
            largura in 40usize..=120,
        ) {
            let ls = renderiza(&md, largura, FASE);
            let real = fluxo(&ls);
            if let Err(e) = contem_na_ordem(&real, &esperado) {
                return Err(TestCaseError::fail(format!("{e}\narquivo:\n{md}\npreview:\n{}", textos(&ls).join("\n"))));
            }
            for oculta in ["OCULTAUM", "ocultadois", "ocultatres"] {
                prop_assert!(!real.iter().any(|w| w == oculta), "{oculta} apareceu:\n{}", textos(&ls).join("\n"));
            }
            for l in textos(&ls) {
                prop_assert!(Span::raw(l.as_str()).width() <= largura, "linha larga demais ({largura}): {l:?}");
            }
            // As marcas só sobram onde o desenho as deixa: no código e na tabela
            // (o esperado traz `**` e crase só lá).
            for marca in ["**", "`", "[[", "]]"] {
                prop_assert_eq!(
                    real.join(" ").matches(marca).count(),
                    esperado.join(" ").matches(marca).count(),
                    "a marca {:?} sobrou ou faltou:\narquivo:\n{}\npreview:\n{}", marca, md, textos(&ls).join("\n")
                );
            }
            if let Err(e) = wrap_nao_toca(&ls, largura) {
                return Err(TestCaseError::fail(format!("{e}\narquivo:\n{md}")));
            }
        }

        /// Texto qualquer, de qualquer largura: sem pânico, e o preview não
        /// cresce sem medida (no máximo uma linha por caractere, e o `\t` do
        /// código vale quatro).
        #[test]
        fn texto_qualquer_nao_entra_em_panico(
            md in "[a-z*_`\\[\\]()|>#\\- \n\t:~áç]{0,200}",
            largura in 0usize..=60,
        ) {
            let ls = renderiza(&md, largura, FASE);
            prop_assert!(ls.len() <= md.chars().count() * 4 + 1);
        }
    }
}
