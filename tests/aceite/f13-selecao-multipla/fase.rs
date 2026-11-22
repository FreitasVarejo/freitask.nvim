//! `s` com tasks marcadas: a fase escolhida vai para todas as marcadas
//! visíveis, cada uma pelo `set` de sempre, e a barra conta. O conteúdo
//! gravado é o que a fatia 7 fixou para o `s` (só o callout muda; o resto do
//! arquivo fica). Sem marca, o `s` é o da fatia 7.

use crate::util::*;
use ratatui::style::Color;

const TRES: [&str; 3] = ["escrever-spec", "medir-tempo", "fechar-ciclo"];

const ESCREVER_TIP: &str = "> [!tip] Escrever a spec\n> [[projects/alfa/tasks/escrever-spec|escrever-spec]]\n> _em curso_\n> nota um\n";
const MEDIR_TIP: &str =
    "> [!tip] Medir o tempo\n> [[projects/alfa/tasks/medir-tempo|medir-tempo]]\n";
const FECHAR_TIP: &str =
    "> [!tip] Fechar o ciclo\n> [[projects/alfa/tasks/fechar-ciclo|fechar-ciclo]]\n";

/// Afirma a barra de um lote sem recusa: o texto exato, fora do vermelho.
fn barra_do_lote(t: &Tela, msg: &str) {
    assert_eq!(t.barra(), msg, "barra; tela:\n{}", t.texto());
    assert_ne!(
        t.cor_da_barra(),
        Color::Red,
        "sem recusa, a barra não sai em vermelho"
    );
}

#[test]
fn s_refinada_com_duas_marcadas_grava_as_duas_e_a_barra_diz_2_de_2() {
    // O "Pronto quando": marcar duas e `s` → Refinada.
    let home = home_tres();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    tab(&mut s);
    tab(&mut s);
    let antes = fotografa(home.path());
    escolhe_fase(&mut s, "Refinada");

    assert_eq!(le(home.path(), ESCREVER), ESCREVER_TIP);
    assert_eq!(le(home.path(), MEDIR), MEDIR_TIP);
    assert_eq!(
        le(home.path(), FECHAR),
        FECHAR_MD,
        "a terceira fica intacta"
    );
    assert_eq!(
        arquivos_mudados(&antes, &fotografa(home.path())),
        conjunto(&[ESCREVER, MEDIR, CURRENT])
    );
    let painel = le(home.path(), CURRENT);
    assert!(painel.contains("> [!tip] Escrever a spec\n"), "{painel}");
    assert!(painel.contains("> [!tip] Medir o tempo\n"), "{painel}");
    let t = tela(&s);
    barra_do_lote(&t, "fase: Refinada: 2 de 2");
    assert!(!t.contem("Refinando"), "o pick fechou:\n{}", t.texto());
}

#[test]
fn as_marcas_sobrevivem_ao_s_em_lote_pelo_id() {
    // `escrever-spec` (Não iniciada) e `fechar-ciclo` (Pronta) vão para Em
    // homologação e passam para depois de `medir-tempo`: as marcas seguem os
    // ids, não as posições.
    let home = home_tres();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    tab(&mut s);
    aperta(&mut s, tecla('G'));
    stab(&mut s);
    so_estas_marcadas(&tela(&s), &["escrever-spec", "fechar-ciclo"]);
    escolhe_fase(&mut s, "Em homologação");

    let t = tela(&s);
    barra_do_lote(&t, "fase: Em homologação: 2 de 2");
    let itens = itens_das_tasks(&t);
    assert_eq!(itens.len(), 3, "{itens:#?}");
    assert!(
        tem_o_id(&itens[0], "medir-tempo"),
        "Em implementação vem antes de Em homologação: {itens:#?}"
    );
    so_estas_marcadas(&t, &["escrever-spec", "fechar-ciclo"]);
    titulo_conta(&s, 2);

    // `e` abre as mesmas, na ordem nova da lista.
    let ordem: Vec<_> = itens
        .iter()
        .filter_map(|l| {
            if tem_o_id(l, "escrever-spec") {
                Some(abs(home.path(), ESCREVER))
            } else if tem_o_id(l, "fechar-ciclo") {
                Some(abs(home.path(), FECHAR))
            } else {
                None
            }
        })
        .collect();
    pede_abrir_varias(&s.tecla(tecla('e')), &ordem);
}

#[test]
fn s_em_lote_segue_depois_de_uma_recusa_e_conta_em_vermelho() {
    // As três marcadas; o arquivo da do meio some do disco depois de
    // marcado, e o `set` dela é recusado. As outras duas gravam.
    let home = home_tres();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    aperta(&mut s, tecla('G'));
    stab(&mut s);
    stab(&mut s);
    aperta(&mut s, tecla('g'));
    tab(&mut s);
    so_estas_marcadas(&tela(&s), &TRES);

    std::fs::remove_file(abs(home.path(), MEDIR)).expect("apagar medir-tempo");
    escolhe_fase(&mut s, "Refinada");

    assert_eq!(le(home.path(), ESCREVER), ESCREVER_TIP);
    assert_eq!(
        le(home.path(), FECHAR),
        FECHAR_TIP,
        "a que vem depois da recusa também grava"
    );
    assert!(!existe(home.path(), MEDIR), "a recusada não reaparece");

    let t = tela_de(&s, 300, 30);
    let barra = t.barra();
    let prefixo = "fase: Refinada: 2 de 3 · medir-tempo: ";
    assert!(
        barra.starts_with(prefixo) && barra.len() > prefixo.len(),
        "a barra conta e diz a recusada com o motivo: {barra:?}"
    );
    assert_eq!(
        t.cor_da_barra(),
        Color::Red,
        "com recusa, a barra sai em vermelho"
    );
}

#[test]
fn a_que_ja_estava_na_fase_conta_como_feita_sem_gravar() {
    let revisar = "projects/alfa/tasks/revisar.md";
    let revisar_md = "> [!tip] Revisar o texto\n> [[projects/alfa/tasks/revisar|revisar]]\n";
    let home = home_tres();
    arquivo(home.path(), revisar, revisar_md);
    envelhece(home.path());
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    // A lista: `escrever-spec` (Não iniciada), `revisar` (Refinada),
    // `medir-tempo`, `fechar-ciclo`.
    ids_na_lista(
        &tela(&s),
        &["escrever-spec", "revisar", "medir-tempo", "fechar-ciclo"],
    );
    tab(&mut s);
    tab(&mut s);
    so_estas_marcadas(&tela(&s), &["escrever-spec", "revisar"]);
    let antes = fotografa(home.path());
    escolhe_fase(&mut s, "Refinada");

    barra_do_lote(&tela(&s), "fase: Refinada: 2 de 2");
    assert_eq!(le(home.path(), ESCREVER), ESCREVER_TIP);
    assert_eq!(
        std::fs::read(abs(home.path(), revisar)).expect("ler revisar"),
        revisar_md.as_bytes(),
        "a que já estava em Refinada fica byte a byte"
    );
    assert_eq!(
        arquivos_mudados(&antes, &fotografa(home.path())),
        conjunto(&[ESCREVER, CURRENT]),
        "a que já estava na fase não é gravada (nem o mtime muda)"
    );
}

#[test]
fn s_em_lote_so_age_nas_marcadas_visiveis() {
    // `sonho` marcada com `S` e escondida de novo; o filtro esconde `medir`.
    let home = home_doc();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    aperta(&mut s, tecla('S'));
    marca(&mut s, "sonho");
    marca(&mut s, "doc-escrever");
    marca(&mut s, "doc-revisar");
    marca(&mut s, "medir");
    aperta(&mut s, tecla('S'));
    aperta(&mut s, tecla('/'));
    aperta_todas(&mut s, "doc");
    enter(&mut s);
    let t = tela(&s);
    ids_na_lista(&t, &["doc-escrever", "doc-revisar"]);
    titulo_conta(&s, 2);

    let antes = fotografa(home.path());
    escolhe_fase(&mut s, "Em homologação");
    barra_do_lote(&tela(&s), "fase: Em homologação: 2 de 2");
    assert_eq!(
        le(home.path(), DOC_ESCREVER),
        "> [!question] Escrever o texto\n> [[projects/alfa/tasks/doc-escrever|doc-escrever]]\n"
    );
    assert_eq!(
        le(home.path(), DOC_REVISAR),
        "> [!question] Revisar o texto\n> [[projects/alfa/tasks/doc-revisar|doc-revisar]]\n"
    );
    assert_eq!(
        arquivos_mudados(&antes, &fotografa(home.path())),
        conjunto(&[DOC_ESCREVER, DOC_REVISAR, CURRENT]),
        "as escondidas (`sonho` e `medir`) não são gravadas"
    );
}
