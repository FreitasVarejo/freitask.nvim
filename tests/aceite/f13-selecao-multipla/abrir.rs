//! `Enter`/`e` com tasks marcadas, em processo: o pedido de abrir várias, com
//! os caminhos das marcadas visíveis na ordem da lista. O efeito no Neovim e
//! no `$EDITOR` é `pty.rs`. Sem marca, o pedido é o da fatia 7, que já o
//! prova (`enter_e_e_pedem_para_abrir_a_task_selecionada_sem_gravar`).

use crate::util::*;
use ratatui::crossterm::event::KeyCode;

#[test]
fn enter_com_duas_marcadas_pede_para_abrir_as_duas_sem_gravar() {
    // O "Pronto quando": num projeto com três tasks, marcar duas e `Enter`.
    let home = home_tres();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    tab(&mut s);
    tab(&mut s);
    selecionada(&tela(&s), "fechar-ciclo");
    let antes = fotografa(home.path());
    let pedido = s.tecla(especial(KeyCode::Enter));
    pede_abrir_varias(
        &pedido,
        &[abs(home.path(), ESCREVER), abs(home.path(), MEDIR)],
    );
    nada_mudou(&antes, &fotografa(home.path()));
}

#[test]
fn e_com_marcadas_pede_para_abrir_as_marcadas_na_ordem_da_lista() {
    // Marcadas de baixo para cima; o pedido segue a ordem da lista, e a task
    // do cursor, sem marca, fica de fora.
    let home = home_tres();
    let mut s = abre(home.path());
    aperta(&mut s, tecla('l'));
    aperta(&mut s, tecla('G'));
    stab(&mut s);
    aperta(&mut s, tecla('k'));
    tab(&mut s);
    let t = tela(&s);
    so_estas_marcadas(&t, &["escrever-spec", "fechar-ciclo"]);
    selecionada(&t, "medir-tempo");
    let antes = fotografa(home.path());
    let pedido = s.tecla(tecla('e'));
    pede_abrir_varias(
        &pedido,
        &[abs(home.path(), ESCREVER), abs(home.path(), FECHAR)],
    );
    nada_mudou(&antes, &fotografa(home.path()));
}
