//! O preview renderiza o markdown, numa fixture com tudo o que o desenho de
//! 20/11 cita. Em 100×30 o corpo do preview não cabe tudo numa task só, então
//! a fixture é um vault com duas: `renderiza-tudo` (projeto `alfa`, a que o
//! preview mostra ao abrir) e `blocos-crus` (projeto `beta`, a que o preview
//! mostra depois de um `j` no painel de projetos).

use crate::util::*;

pub const RICA: &str = "projects/alfa/tasks/renderiza-tudo.md";
pub const CRUA: &str = "projects/beta/tasks/blocos-crus.md";

/// Frontmatter, bloco com linha 4, wikilink com e sem alias (de caminho
/// completo), negrito, itálico, código, os três títulos e os dois itens.
pub const RICA_MD: &str = concat!(
    "---\n",
    "prioridade: alta\n",
    "tags: [tui, preview]\n",
    "prazo: 2026-12-01\n",
    "---\n",
    "\n",
    "> [!todo] Renderizar o preview\n",
    "> [[projects/alfa/tasks/renderiza-tudo|renderiza-tudo]]\n",
    "> _descrição curta_\n",
    "> parada pelo **lote** de ontem\n",
    "\n",
    "Ver [[projects/gama/tasks/archived/done/caminho-comprido-demais|apelido curto]] e [[projects/beta/tasks/destino-sem-alias]].\n",
    "\n",
    "Agora **forte**, _inclinado_ e `trecho` aqui.\n",
    "\n",
    "# Título um\n",
    "\n",
    "## Título dois\n",
    "\n",
    "### Título três\n",
    "\n",
    "- [ ] item aberto\n",
    "- [x] item fechado\n",
);

/// Lista numerada e aninhada, `[texto](url)`, parágrafo quebrado no meio,
/// bloco de código com `**x**` e um `#` no começo de linha dentro, e tabela.
pub const CRUA_MD: &str = concat!(
    "> [!example] Listas e blocos\n",
    "> [[projects/beta/tasks/blocos-crus|blocos-crus]]\n",
    "> _só o corpo_\n",
    "\n",
    "1. primeiro numerado\n",
    "2. segundo numerado\n",
    "   - aninhado dentro\n",
    "\n",
    "Veja [o site](https://exemplo.com/caminho) agora.\n",
    "\n",
    "primeira metade\n",
    "segunda metade\n",
    "\n",
    "```sh\n",
    "# não é título\n",
    "echo **x**\n",
    "```\n",
    "\n",
    "| coluna | outra |\n",
    "| --- | --- |\n",
    "| a | b |\n",
);

/// O conteúdo das linhas do bloco de código, que sai literal.
const CODIGO: [&str; 2] = ["# não é título", "echo **x**"];

/// O vault com as duas tasks.
fn home_rico() -> tempfile::TempDir {
    home_com(&[(RICA, RICA_MD), (CRUA, CRUA_MD)])
}

/// A tela ao abrir: o preview mostra `renderiza-tudo`.
fn tela_da_rica() -> Tela {
    let home = home_rico();
    let s = abre(home.path());
    let t = tela(&s);
    assert!(
        preview(&t).contains("Renderizar o preview"),
        "ao abrir, o preview devia mostrar renderiza-tudo:\n{}",
        t.texto()
    );
    t
}

/// A tela depois de `j` nos projetos: o preview mostra `blocos-crus`.
fn tela_da_crua() -> Tela {
    let home = home_rico();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('j'));
    let t = tela(&s);
    assert!(
        preview(&t).contains("Listas e blocos"),
        "depois de j nos projetos, o preview devia mostrar blocos-crus:\n{}",
        t.texto()
    );
    t
}

/// A linha é do bloco de código ou da tabela, que ficam crus.
fn codigo_ou_tabela(linha: &str) -> bool {
    let l = linha.trim();
    l.starts_with('|') || CODIGO.iter().any(|c| l.contains(c))
}

/// A primeira linha do preview que contém `agulha`.
fn linha_com(t: &Tela, agulha: &str) -> String {
    linhas_do_preview(t)
        .into_iter()
        .find(|l| l.contains(agulha))
        .unwrap_or_else(|| panic!("o preview não traz {agulha:?}:\n{}", t.texto()))
}

/// Quantas vezes `agulha` aparece no preview (linha a linha).
fn vezes(t: &Tela, agulha: &str) -> usize {
    linhas_do_preview(t)
        .iter()
        .map(|l| l.matches(agulha).count())
        .sum()
}

/// Afirma que `marca` vem antes de `texto` na mesma linha do preview.
fn marca_antes(t: &Tela, marca: &str, texto: &str) {
    let l = linha_com(t, texto);
    let i = l.find(texto).expect("texto");
    assert!(
        l[..i].contains(marca),
        "a linha de {texto:?} devia vir com {marca:?} antes, veio {l:?}; preview:\n{}",
        preview(t)
    );
}

/// O que o preview não mostra fora do bloco de código e da tabela.
const MARCAS: [&str; 5] = ["**", "`", "[[", "]]", "- [ ]"];

fn sem_marcas(t: &Tela) {
    for linha in linhas_do_preview(t) {
        if codigo_ou_tabela(&linha) {
            continue;
        }
        for m in MARCAS {
            assert!(
                !linha.contains(m),
                "o preview mostra {m:?} na linha {linha:?}:\n{}",
                preview(t)
            );
        }
        assert!(
            !linha.trim_start().starts_with('#'),
            "o preview mostra # no começo da linha {linha:?}:\n{}",
            preview(t)
        );
    }
}

#[test]
fn o_preview_nao_mostra_as_marcas_fora_do_codigo_e_da_tabela() {
    let rica = tela_da_rica();
    // O texto de cada marcação segue lá: sem isso, um preview vazio passaria.
    for texto in [
        "parada pelo lote de ontem",
        "apelido curto",
        "destino-sem-alias",
        "forte",
        "inclinado",
        "trecho",
        "Título um",
        "Título dois",
        "Título três",
        "item aberto",
        "item fechado",
        "prioridade: alta",
    ] {
        linha_com(&rica, texto);
    }
    sem_marcas(&rica);
    assert!(
        !preview(&rica).contains("- [x]"),
        "o item feito também perde a marca:\n{}",
        preview(&rica)
    );
    assert!(
        !preview(&rica).contains("_inclinado_"),
        "o itálico vira estilo, sem os sublinhados:\n{}",
        preview(&rica)
    );

    let crua = tela_da_crua();
    for texto in [
        "primeiro numerado",
        "segundo numerado",
        "aninhado dentro",
        "o site",
        "primeira metade",
        "echo **x**",
        "| coluna | outra |",
        "| a | b |",
    ] {
        linha_com(&crua, texto);
    }
    sem_marcas(&crua);
}

#[test]
fn no_bloco_de_codigo_nada_se_interpreta_e_as_crases_somem() {
    let t = tela_da_crua();
    let linhas = linhas_do_preview(&t);
    let echo = linhas
        .iter()
        .position(|l| l.contains("echo **x**"))
        .unwrap_or_else(|| {
            panic!(
                "o **x** do bloco de código não está literal:\n{}",
                preview(&t)
            )
        });
    let comentario = linhas
        .iter()
        .position(|l| l.contains("# não é título"))
        .unwrap_or_else(|| {
            panic!(
                "o # dentro do bloco de código não está literal:\n{}",
                preview(&t)
            )
        });
    assert_eq!(
        comentario + 1,
        echo,
        "as duas linhas do bloco de código seguem juntas, na ordem:\n{}",
        preview(&t)
    );
    assert!(
        !preview(&t).contains("```"),
        "as linhas de crases do bloco de código não aparecem:\n{}",
        preview(&t)
    );
}

#[test]
fn o_bloco_some_ate_a_linha_3_e_a_linha_4_vem_com_a_barra() {
    let t = tela_da_rica();
    // O cabeçalho do preview segue com o título, a fase, o id e a descrição;
    // o corpo não os repete, nem cru nem renderizado.
    for (texto, o_que) in [
        ("Renderizar o preview", "o título (linha 1)"),
        ("renderiza-tudo", "o id (alias do link da linha 2)"),
        ("descrição curta", "a descrição (linha 3)"),
    ] {
        assert_eq!(
            vezes(&t, texto),
            1,
            "{o_que} aparece só no cabeçalho do preview:\n{}",
            preview(&t)
        );
    }
    linha_com(&t, "Não iniciada");
    assert!(
        !preview(&t).contains("[!todo]"),
        "a linha 1 do bloco não aparece:\n{}",
        preview(&t)
    );
    marca_antes(&t, "▎", "parada pelo");
}

#[test]
fn o_frontmatter_aparece_inteiro_em_cinza() {
    let t = tela_da_rica();
    let p = t.preview();
    let linhas = linhas_do_preview(&t);
    let esperado = [
        "---",
        "prioridade: alta",
        "tags: [tui, preview]",
        "prazo: 2026-12-01",
        "---",
    ];
    let i = linhas
        .iter()
        .position(|l| l.trim() == "---")
        .unwrap_or_else(|| panic!("o preview não traz o frontmatter:\n{}", preview(&t)));
    let fm: Vec<&str> = linhas[i..]
        .iter()
        .take(esperado.len())
        .map(|l| l.trim())
        .collect();
    assert_eq!(fm, esperado, "o frontmatter inteiro:\n{}", preview(&t));
    for (k, linha) in esperado.iter().enumerate() {
        let y = p.y0 + (i + k) as u16;
        for (simbolo, cor) in t.cores_da_linha(p, y) {
            assert!(
                matches!(
                    cor,
                    ratatui::style::Color::Gray | ratatui::style::Color::DarkGray
                ),
                "o frontmatter sai todo em cinza; {simbolo:?} da linha {linha:?} saiu {cor:?}"
            );
        }
    }
}

#[test]
fn o_wikilink_mostra_o_alias_ou_o_ultimo_trecho_do_caminho() {
    let t = tela_da_rica();
    let l = linha_com(&t, "apelido curto");
    assert_eq!(
        l.trim(),
        "Ver apelido curto e destino-sem-alias.",
        "com alias, o alias; sem alias, o último trecho do caminho:\n{}",
        preview(&t)
    );
    for caminho in ["caminho-comprido-demais", "projects/gama", "projects/beta"] {
        assert!(
            !preview(&t).contains(caminho),
            "o caminho do wikilink ({caminho:?}) não aparece:\n{}",
            preview(&t)
        );
    }
}

#[test]
fn o_link_mostra_o_texto_e_nao_a_url() {
    let t = tela_da_crua();
    let l = linha_com(&t, "o site");
    assert_eq!(
        l.trim(),
        "Veja o site agora.",
        "o [texto](url) mostra só o texto:\n{}",
        preview(&t)
    );
    for url in ["exemplo.com", "https://", "]("] {
        assert!(
            !preview(&t).contains(url),
            "a url do link ({url:?}) não aparece:\n{}",
            preview(&t)
        );
    }
}

#[test]
fn os_itens_viram_caixa_vazia_e_caixa_marcada() {
    let t = tela_da_rica();
    marca_antes(&t, "☐", "item aberto");
    marca_antes(&t, "☑", "item fechado");
    for (texto, outra) in [("item aberto", "☑"), ("item fechado", "☐")] {
        let l = linha_com(&t, texto);
        assert!(
            !l.contains(outra) && !l.contains("[ ]") && !l.contains("[x]"),
            "a linha de {texto:?} traz só a sua caixa: {l:?}"
        );
    }
}

#[test]
fn o_paragrafo_quebrado_no_meio_reflui_numa_linha() {
    let t = tela_da_crua();
    linha_com(&t, "primeira metade segunda metade");
}
