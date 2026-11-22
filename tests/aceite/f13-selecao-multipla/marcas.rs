//! A marca: `Tab`/`S-Tab` no painel de tasks e nos projetos, a `●` na linha,
//! a contagem no título, a linha nova da ajuda e a vida das marcas (troca de
//! projeto, `Esc`, reler, `/`, `A` e `S`). Os pedidos de abrir que aparecem
//! aqui provam o que está marcado; o abrir em si é `abrir.rs`.

use crate::util::*;
use freitask::tui::Pedido;
use ratatui::crossterm::event::KeyCode;

const TRES: [&str; 3] = ["escrever-spec", "medir-tempo", "fechar-ciclo"];

/// Os ícones das fases no `status.json` default (`gerador::STATUS_JSON`).
const ICONE_TODO: &str = "󰗡";
const ICONE_EXAMPLE: &str = "󰉹";

/// A posição (em bytes) de `agulha` no item, com pânico se não está.
fn pos(item: &str, agulha: &str) -> usize {
    item.find(agulha)
        .unwrap_or_else(|| panic!("{agulha:?} não está em {item:?}"))
}

// ===========================================================================
// `Tab` e `S-Tab`
// ===========================================================================

#[test]
fn tab_marca_e_desce_e_s_tab_marca_e_sobe_no_painel_de_tasks() {
    let home = home_tres();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));

    tab(&mut s);
    let t = tela(&s);
    so_estas_marcadas(&t, &["escrever-spec"]);
    selecionada(&t, "medir-tempo");
    projeto_selecionado(&t, "alfa");

    stab(&mut s);
    let t = tela(&s);
    so_estas_marcadas(&t, &["escrever-spec", "medir-tempo"]);
    selecionada(&t, "escrever-spec");
    projeto_selecionado(&t, "alfa");
}

#[test]
fn tab_e_s_tab_desmarcam_a_task_que_ja_estava_marcada() {
    let home = home_tres();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));

    // `Tab` em `escrever-spec` marca e desce; de volta a ela, desmarca e desce.
    tab(&mut s);
    so_estas_marcadas(&tela(&s), &["escrever-spec"]);
    aperta(&mut s, tecla('k'));
    tab(&mut s);
    let t = tela(&s);
    so_estas_marcadas(&t, &[]);
    selecionada(&t, "medir-tempo");

    // `S-Tab` em `fechar-ciclo` marca e sobe; de volta a ela, desmarca e sobe.
    aperta(&mut s, tecla('G'));
    stab(&mut s);
    so_estas_marcadas(&tela(&s), &["fechar-ciclo"]);
    aperta(&mut s, tecla('j'));
    stab(&mut s);
    let t = tela(&s);
    so_estas_marcadas(&t, &[]);
    selecionada(&t, "medir-tempo");
}

#[test]
fn tab_nos_projetos_vai_as_tasks_sem_marcar_e_la_o_tab_marca() {
    // Ao abrir, o foco está nos projetos (fatia 7).
    let home = home_tres();
    let mut s = abre(home.path());
    tab(&mut s);
    so_estas_marcadas(&tela(&s), &[]);
    // O foco está nas tasks: `j` anda nelas.
    aperta(&mut s, tecla('j'));
    let t = tela(&s);
    projeto_selecionado(&t, "alfa");
    selecionada(&t, "medir-tempo");
    // E nas tasks o `Tab` marca e desce, em vez de voltar aos projetos.
    tab(&mut s);
    let t = tela(&s);
    so_estas_marcadas(&t, &["medir-tempo"]);
    selecionada(&t, "fechar-ciclo");
    projeto_selecionado(&t, "alfa");
}

#[test]
fn s_tab_nos_projetos_vai_as_tasks_sem_marcar_e_la_o_s_tab_marca() {
    let home = home_tres();
    let mut s = abre(home.path());
    stab(&mut s);
    so_estas_marcadas(&tela(&s), &[]);
    aperta(&mut s, tecla('j'));
    let t = tela(&s);
    projeto_selecionado(&t, "alfa");
    selecionada(&t, "medir-tempo");
    stab(&mut s);
    let t = tela(&s);
    so_estas_marcadas(&t, &["medir-tempo"]);
    selecionada(&t, "escrever-spec");
    projeto_selecionado(&t, "alfa");
}

// ===========================================================================
// A `●` na linha
// ===========================================================================

#[test]
fn a_bolinha_so_na_linha_marcada_antes_do_icone_e_as_outras_linhas_nao_andam() {
    let home = home_tres();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    let antes = tela(&s);
    let medir_antes = item_de(&antes, "medir-tempo");
    let fechar_antes = item_de(&antes, "fechar-ciclo");

    tab(&mut s);
    let t = tela(&s);
    // A linha em destaque (`medir-tempo`) não está marcada e não leva a `●`.
    selecionada(&t, "medir-tempo");
    so_estas_marcadas(&t, &["escrever-spec"]);
    let item = item_de(&t, "escrever-spec");
    assert!(
        pos(&item, BOLINHA) < pos(&item, ICONE_TODO),
        "a `●` vem antes do ícone da fase: {item:?}"
    );
    assert!(
        pos(&item, ICONE_TODO) < posicao_do_id(&item, "escrever-spec").expect("id"),
        "o ícone continua antes do id: {item:?}"
    );
    // Sem coluna fixa: as linhas sem marca ficam como estavam.
    assert_eq!(item_de(&t, "medir-tempo"), medir_antes);
    assert_eq!(item_de(&t, "fechar-ciclo"), fechar_antes);
}

#[test]
fn a_bolinha_vem_depois_da_coluna_do_exclamacao() {
    // `beta-urgente` tem `prioridade: alta`: a coluna `! ` fica na frente.
    let home = home_tres();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('j'));
    aperta(&mut s, tecla('l'));
    selecionada(&tela(&s), "beta-urgente");
    tab(&mut s);
    let t = tela(&s);
    so_estas_marcadas(&t, &["beta-urgente"]);
    let item = item_de(&t, "beta-urgente");
    assert!(
        item.starts_with('!'),
        "a coluna `! ` da prioridade continua na frente: {item:?}"
    );
    assert!(
        pos(&item, "!") < pos(&item, BOLINHA) && pos(&item, BOLINHA) < pos(&item, ICONE_EXAMPLE),
        "`!`, depois a `●`, depois o ícone: {item:?}"
    );
}

// ===========================================================================
// A contagem no título
// ===========================================================================

#[test]
fn o_titulo_conta_as_marcadas_e_sem_marca_volta_ao_de_antes() {
    let home = home_tres();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    let t = tela(&s);
    let titulo_antes = t.titulo_das_tasks();
    titulo_sem_contagem(&s);

    tab(&mut s);
    tab(&mut s);
    let t = tela(&s);
    so_estas_marcadas(&t, &["escrever-spec", "medir-tempo"]);
    titulo_conta(&s, 2);
    assert!(
        t.titulo_das_tasks().contains("Tasks: alfa"),
        "o título segue dizendo o projeto: {}",
        t.titulo_das_tasks()
    );

    // `fechar-ciclo` em destaque: `S-Tab` a marca e sobe.
    stab(&mut s);
    let t = tela(&s);
    so_estas_marcadas(&t, &TRES);
    titulo_conta(&s, 3);

    // Em `medir-tempo`, `S-Tab` desmarca.
    stab(&mut s);
    let t = tela(&s);
    so_estas_marcadas(&t, &["escrever-spec", "fechar-ciclo"]);
    titulo_conta(&s, 2);

    // Desmarcadas todas, o título é o de antes.
    aperta(&mut s, tecla('g'));
    tab(&mut s);
    aperta(&mut s, tecla('G'));
    tab(&mut s);
    let t = tela(&s);
    so_estas_marcadas(&t, &[]);
    assert_eq!(t.titulo_das_tasks(), titulo_antes);
}

// ===========================================================================
// A ajuda
// ===========================================================================

#[test]
fn a_ajuda_diz_trocar_de_painel_sem_o_tab_e_logo_depois_a_linha_do_tab() {
    let home = home_tres();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('?'));
    let t = tela(&s);
    let ajuda = t.painel("Teclas");
    let linhas = t.linhas_do(ajuda);

    let i = linhas
        .iter()
        .position(|l| l.contains("trocar de painel"))
        .unwrap_or_else(|| panic!("a ajuda não traz \"trocar de painel\":\n{}", t.texto()));
    let linha = &linhas[i];
    let rotulo = &linha[..linha.find("trocar de painel").expect("descrição")];
    assert_eq!(
        rotulo.trim(),
        "h/l ←/→",
        "o `Tab` sai da linha de trocar de painel: {linha:?}"
    );

    let seguinte = linhas
        .get(i + 1)
        .unwrap_or_else(|| panic!("nada depois de trocar de painel:\n{}", t.texto()));
    assert!(
        seguinte.contains("Tab / S-Tab  marcar e descer / subir"),
        "logo depois vem a linha do `Tab`: {seguinte:?}; tela:\n{}",
        t.texto()
    );
    let rotulo = &seguinte[..seguinte.find("marcar e descer / subir").expect("descrição")];
    assert_eq!(rotulo.trim(), "Tab / S-Tab", "{seguinte:?}");

    // E a ajuda continua cabendo inteira em 100×30: a última linha está lá.
    assert!(
        linhas
            .iter()
            .any(|l| l.contains("q / C-c") && l.contains("sair")),
        "a ajuda não cabe mais em 100×30:\n{}",
        t.texto()
    );
}

// ===========================================================================
// A vida das marcas
// ===========================================================================

#[test]
fn trocar_de_projeto_limpa_as_marcas_e_so_voltar_ao_painel_nao() {
    let home = home_tres();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    tab(&mut s);
    tab(&mut s);
    so_estas_marcadas(&tela(&s), &["escrever-spec", "medir-tempo"]);

    // Ir aos projetos e voltar sem trocar de projeto não limpa.
    aperta(&mut s, tecla('h'));
    aperta(&mut s, tecla('l'));
    let t = tela(&s);
    so_estas_marcadas(&t, &["escrever-spec", "medir-tempo"]);
    titulo_conta(&s, 2);

    // Trocar de projeto e voltar limpa.
    aperta(&mut s, tecla('h'));
    aperta(&mut s, tecla('j'));
    let t = tela(&s);
    projeto_selecionado(&t, "beta");
    so_estas_marcadas(&t, &[]);
    titulo_sem_contagem(&s);
    aperta(&mut s, tecla('k'));
    aperta(&mut s, tecla('l'));
    let t = tela(&s);
    projeto_selecionado(&t, "alfa");
    ids_na_lista(&t, &TRES);
    so_estas_marcadas(&t, &[]);
    titulo_sem_contagem(&s);
    // Sem marca, `e` abre só a task do cursor (o pedido da fatia 7).
    aperta(&mut s, tecla('G'));
    assert_eq!(s.tecla(tecla('e')), Pedido::Abrir(abs(home.path(), FECHAR)));
}

#[test]
fn esc_limpa_as_marcas() {
    let home = home_tres();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    let titulo_antes = tela(&s).titulo_das_tasks();
    tab(&mut s);
    tab(&mut s);
    so_estas_marcadas(&tela(&s), &["escrever-spec", "medir-tempo"]);

    esc(&mut s);
    let t = tela(&s);
    ids_na_lista(&t, &TRES);
    so_estas_marcadas(&t, &[]);
    assert_eq!(t.titulo_das_tasks(), titulo_antes);
    aperta(&mut s, tecla('g'));
    assert_eq!(
        s.tecla(tecla('e')),
        Pedido::Abrir(abs(home.path(), ESCREVER))
    );
    assert_eq!(
        s.tecla(especial(KeyCode::Enter)),
        Pedido::Abrir(abs(home.path(), ESCREVER))
    );
}

#[test]
fn esc_limpa_as_marcas_junto_com_o_filtro() {
    let home = home_doc();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    marca(&mut s, "doc-escrever");
    marca(&mut s, "doc-revisar");
    aperta(&mut s, tecla('/'));
    aperta_todas(&mut s, "doc");
    enter(&mut s);
    let t = tela(&s);
    ids_na_lista(&t, &["doc-escrever", "doc-revisar"]);
    so_estas_marcadas(&t, &["doc-escrever", "doc-revisar"]);

    esc(&mut s);
    let t = tela(&s);
    ids_na_lista(&t, &["doc-escrever", "doc-revisar", "medir", "fechar"]);
    so_estas_marcadas(&t, &[]);
    titulo_sem_contagem(&s);
}

#[test]
fn as_marcas_sao_por_id_e_sobrevivem_ao_reler() {
    let home = home_tres();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    aperta(&mut s, tecla('j'));
    tab(&mut s);
    tab(&mut s);
    so_estas_marcadas(&tela(&s), &["medir-tempo", "fechar-ciclo"]);

    // Uma task nova (Refinando) entra entre `escrever-spec` e `medir-tempo`:
    // as posições das marcadas andam uma linha.
    arquivo(
        home.path(),
        "projects/alfa/tasks/nova.md",
        "> [!abstract] Nova\n> [[projects/alfa/tasks/nova|nova]]\n",
    );
    aperta(&mut s, tecla('R'));
    let t = tela(&s);
    ids_na_lista(
        &t,
        &["escrever-spec", "nova", "medir-tempo", "fechar-ciclo"],
    );
    so_estas_marcadas(&t, &["medir-tempo", "fechar-ciclo"]);
    titulo_conta(&s, 2);
    let pedido = s.tecla(tecla('e'));
    pede_abrir_varias(
        &pedido,
        &[abs(home.path(), MEDIR), abs(home.path(), FECHAR)],
    );
}

#[test]
fn marca_escondida_pelo_filtro_segue_marcada_mas_nao_conta_nem_abre() {
    let home = home_doc();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    marca(&mut s, "doc-escrever");
    marca(&mut s, "doc-revisar");
    marca(&mut s, "medir");
    titulo_conta(&s, 3);

    aperta(&mut s, tecla('/'));
    aperta_todas(&mut s, "doc");
    enter(&mut s);
    let t = tela(&s);
    ids_na_lista(&t, &["doc-escrever", "doc-revisar"]);
    titulo_conta(&s, 2);
    let caminhos = [
        abs(home.path(), DOC_ESCREVER),
        abs(home.path(), DOC_REVISAR),
    ];
    pede_abrir_varias(&s.tecla(tecla('e')), &caminhos);
    pede_abrir_varias(&s.tecla(especial(KeyCode::Enter)), &caminhos);

    // Sem o filtro, a escondida aparece marcada de novo.
    aperta(&mut s, tecla('/'));
    apaga(&mut s);
    enter(&mut s);
    let t = tela(&s);
    ids_na_lista(&t, &["doc-escrever", "doc-revisar", "medir", "fechar"]);
    so_estas_marcadas(&t, &["doc-escrever", "doc-revisar", "medir"]);
    titulo_conta(&s, 3);
}

#[test]
fn marca_escondida_pelo_a_segue_marcada_mas_nao_conta_nem_abre() {
    let home = home_doc();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    aperta(&mut s, tecla('A'));
    marca(&mut s, "velha");
    marca(&mut s, "doc-escrever");
    marca(&mut s, "medir");
    let t = tela(&s);
    so_estas_marcadas(&t, &["velha", "doc-escrever", "medir"]);
    titulo_conta(&s, 3);

    aperta(&mut s, tecla('A'));
    let t = tela(&s);
    ids_na_lista(&t, &["doc-escrever", "doc-revisar", "medir", "fechar"]);
    so_estas_marcadas(&t, &["doc-escrever", "medir"]);
    titulo_conta(&s, 2);
    pede_abrir_varias(
        &s.tecla(tecla('e')),
        &[abs(home.path(), DOC_ESCREVER), abs(home.path(), D_MEDIR)],
    );

    aperta(&mut s, tecla('A'));
    let t = tela(&s);
    so_estas_marcadas(&t, &["velha", "doc-escrever", "medir"]);
    titulo_conta(&s, 3);
}

#[test]
fn so_com_marcas_escondidas_pelo_s_e_como_sem_marca() {
    let home = home_doc();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    aperta(&mut s, tecla('S'));
    marca(&mut s, "sonho");
    so_estas_marcadas(&tela(&s), &["sonho"]);

    aperta(&mut s, tecla('S'));
    let t = tela(&s);
    ids_na_lista(&t, &["doc-escrever", "doc-revisar", "medir", "fechar"]);
    so_estas_marcadas(&t, &[]);
    titulo_sem_contagem(&s);
    aperta(&mut s, tecla('g'));
    assert_eq!(
        s.tecla(tecla('e')),
        Pedido::Abrir(abs(home.path(), DOC_ESCREVER))
    );

    aperta(&mut s, tecla('S'));
    so_estas_marcadas(&tela(&s), &["sonho"]);
}
