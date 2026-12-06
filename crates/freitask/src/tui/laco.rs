//! O terminal de verdade em volta da `Sessao`: lê tecla, entrega à sessão,
//! redesenha, e executa o que ela pede (sair, abrir no editor).

use std::io;
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Output};

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyEventKind};

use crate::tui::sessao::{Pedido, Sessao};

/// Roda a TUI até `q`/`Ctrl-C` (ou até abrir um arquivo no Neovim pai).
/// Devolve o terminal como estava, inclusive em erro.
pub fn rodar(sessao: &mut Sessao) -> io::Result<()> {
    // `try_init`, e não `init`: terminal que não abre é erro (saída 1,
    // decisão f7.3), não pânico.
    let resultado = iniciar().and_then(|mut terminal| laco(&mut terminal, sessao));
    ratatui::restore();
    resultado
}

/// Abre o terminal da TUI com a tela inteira limpa. Sem tela alternativa (o
/// tmux do dono liga `alternate-screen off`), o `try_init` desenha por cima do
/// que já estava lá, e o ratatui só repinta as células que mudam em relação ao
/// seu buffer vazio: o interior dos painéis ficava com o texto do shell, ou da
/// tela do editor ao voltar dele. `clear` apaga a tela e zera o buffer, então
/// o primeiro desenho pinta tudo.
fn iniciar() -> io::Result<DefaultTerminal> {
    let mut terminal = ratatui::try_init()?;
    terminal.clear()?;
    Ok(terminal)
}

fn laco(terminal: &mut DefaultTerminal, sessao: &mut Sessao) -> io::Result<()> {
    loop {
        terminal.draw(|f| sessao.desenhar(f))?;
        match event::read()? {
            Event::Key(tecla) if tecla.kind == KeyEventKind::Press => match sessao.tecla(tecla) {
                Pedido::Nada => {}
                Pedido::Sair => return Ok(()),
                Pedido::Abrir(caminho) => {
                    if abrir(terminal, sessao, &[caminho])? {
                        return Ok(());
                    }
                }
                Pedido::AbrirVarios(caminhos) => {
                    if abrir(terminal, sessao, &caminhos)? {
                        return Ok(());
                    }
                }
            },
            Event::Resize(largura, altura) => sessao.redimensionou(largura, altura),
            _ => {}
        }
    }
}

/// Abre os arquivos (um, ou as tasks marcadas na ordem da lista). Devolve
/// verdadeiro quando a TUI deve sair.
///
/// Dentro de um terminal do Neovim (`$NVIM` é o socket do Neovim pai), abrir
/// outro Neovim aqui dentro empilharia um editor dentro do outro. Então os
/// arquivos são abertos NO PAI, o primeiro em foco, e a TUI sai — é o que o
/// lazygit faz no LazyVim. Fora do Neovim, o `$VISUAL`/`$EDITOR` roda em
/// primeiro plano, com um argumento por arquivo, e a TUI volta depois.
fn abrir(
    terminal: &mut DefaultTerminal,
    sessao: &mut Sessao,
    caminhos: &[PathBuf],
) -> io::Result<bool> {
    let caminhos: Vec<String> = caminhos
        .iter()
        .map(|c| c.to_string_lossy().into_owned())
        .collect();
    if let Some(socket) = std::env::var("NVIM").ok().filter(|s| !s.is_empty()) {
        let saida = Command::new("nvim")
            .args([
                "--server",
                &socket,
                "--remote-expr",
                &expressao_de_abrir(&caminhos),
            ])
            .output();
        return Ok(match desfecho_do_remote_expr(saida) {
            Desfecho::Sair => true,
            Desfecho::Avisar(mensagem) => {
                sessao.avisar_erro(mensagem);
                false
            }
        });
    }

    let editor = ["VISUAL", "EDITOR"]
        .iter()
        .filter_map(|v| std::env::var(v).ok())
        .find(|e| !e.trim().is_empty())
        .unwrap_or_else(|| "nvim".to_string());
    let mut partes = editor.split_whitespace();
    let programa = partes.next().unwrap_or("nvim").to_string();

    ratatui::restore();
    let estado = Command::new(&programa)
        .args(partes)
        .args(&caminhos)
        .status();
    *terminal = iniciar()?;

    let erro = erro_do_editor(&programa, estado);
    sessao.voltou_do_editor(erro);
    Ok(false)
}

/// O que a TUI faz depois do `nvim --remote-expr`.
#[derive(Debug, PartialEq, Eq)]
enum Desfecho {
    /// O Neovim pai abriu o arquivo: a TUI sai.
    Sair,
    /// Não abriu: a TUI fica, e a mensagem vai para a barra.
    Avisar(String),
}

fn desfecho_do_remote_expr(saida: io::Result<Output>) -> Desfecho {
    match saida {
        Ok(o) if o.status.success() => Desfecho::Sair,
        Ok(o) => Desfecho::Avisar(format!(
            "nvim --remote-expr falhou: {}",
            String::from_utf8_lossy(&o.stderr).trim()
        )),
        Err(e) => Desfecho::Avisar(format!("não consegui rodar nvim: {e}")),
    }
}

/// O erro que a barra mostra depois do editor em primeiro plano: nenhum se ele
/// saiu 0.
fn erro_do_editor(programa: &str, estado: io::Result<ExitStatus>) -> Option<String> {
    match estado {
        Ok(s) if s.success() => None,
        Ok(s) => Some(format!("{programa} saiu com {s}")),
        Err(e) => Some(format!("não consegui rodar {programa}: {e}")),
    }
}

/// A expressão Vim que o Neovim pai avalia para abrir `caminhos`.
///
/// `--remote-expr` e não `--remote-send`: teclas mandadas a um buffer de
/// terminal iriam para o processo dentro dele, não para o Neovim. O código
/// roda agendado (vim.schedule) para não fechar janela no meio da chamada RPC:
/// se a janela atual é flutuante (o Snacks.terminal do atalho), ela é fechada
/// e o primeiro arquivo abre na de baixo; senão, abre na janela anterior. Os
/// outros entram como buffers listados (`badd`) sem trocar de buffer, para o
/// primeiro ficar em foco e nenhum deles disparar a leitura de arquivo que
/// ninguém está vendo.
fn expressao_de_abrir(caminhos: &[String]) -> String {
    let lista = caminhos
        .iter()
        .map(|c| string_lua(c))
        .collect::<Vec<_>>()
        .join(", ");
    let lua = format!(
        "(function(ps) vim.schedule(function() \
           local w = vim.api.nvim_get_current_win() \
           if vim.api.nvim_win_get_config(w).relative ~= \"\" then pcall(vim.api.nvim_win_close, w, true) \
           else vim.cmd(\"wincmd p\") end \
           for i, p in ipairs(ps) do \
             if i == 1 then vim.cmd.edit(vim.fn.fnameescape(p)) else vim.cmd.badd(vim.fn.fnameescape(p)) end \
           end \
         end) end)({{{lista}}})"
    );
    // String Vim entre aspas simples: a única coisa a escapar é a própria aspa.
    format!("luaeval('{}')", lua.replace('\'', "''"))
}

fn string_lua(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use std::os::unix::process::ExitStatusExt;

    use super::*;

    #[test]
    fn string_lua_escapa_aspas_e_barra() {
        assert_eq!(string_lua(r#"/a/"b"\c.md"#), r#""/a/\"b\"\\c.md""#);
    }

    #[test]
    fn string_lua_escapa_a_quebra_de_linha() {
        assert_eq!(string_lua("a\nb"), "\"a\\nb\"");
    }

    #[test]
    fn aspa_simples_no_caminho_e_dobrada_para_o_vim() {
        let e = expressao_de_abrir(&["/v/it's.md".into()]);
        assert!(e.starts_with("luaeval('"));
        assert!(e.contains("it''s.md"));
    }

    #[test]
    fn a_expressao_leva_o_caminho_como_string_lua() {
        let e = expressao_de_abrir(&["/v/a.md".into()]);
        assert!(e.contains("({\"/v/a.md\"})"), "{e}");
        assert!(e.ends_with("')"));
    }

    #[test]
    fn varios_caminhos_vao_na_ordem_numa_tabela_lua() {
        let e = expressao_de_abrir(&["/v/a.md".into(), "/v/b c.md".into(), "/v/d.md".into()]);
        assert!(
            e.contains("({\"/v/a.md\", \"/v/b c.md\", \"/v/d.md\"})"),
            "{e}"
        );
    }

    fn saida(codigo: i32, stderr: &str) -> Output {
        Output {
            status: ExitStatus::from_raw(codigo),
            stdout: vec![],
            stderr: stderr.as_bytes().to_vec(),
        }
    }

    #[test]
    fn remote_expr_que_saiu_0_faz_a_tui_sair() {
        assert_eq!(desfecho_do_remote_expr(Ok(saida(0, ""))), Desfecho::Sair);
    }

    #[test]
    fn remote_expr_que_falhou_avisa_com_o_stderr_aparado_e_a_tui_fica() {
        assert_eq!(
            desfecho_do_remote_expr(Ok(saida(256, "E5108: boom\n"))),
            Desfecho::Avisar("nvim --remote-expr falhou: E5108: boom".into())
        );
    }

    #[test]
    fn remote_expr_que_nem_rodou_avisa_e_a_tui_fica() {
        let e = io::Error::new(io::ErrorKind::NotFound, "sem nvim");
        assert_eq!(
            desfecho_do_remote_expr(Err(e)),
            Desfecho::Avisar("não consegui rodar nvim: sem nvim".into())
        );
    }

    #[test]
    fn editor_que_saiu_0_nao_deixa_erro() {
        assert_eq!(erro_do_editor("vim", Ok(ExitStatus::from_raw(0))), None);
    }

    #[test]
    fn editor_que_saiu_diferente_de_0_deixa_o_erro_com_o_status() {
        assert_eq!(
            erro_do_editor("vim", Ok(ExitStatus::from_raw(256))),
            Some("vim saiu com exit status: 1".into())
        );
    }

    #[test]
    fn editor_que_nao_rodou_deixa_o_erro_com_o_motivo() {
        let e = io::Error::new(io::ErrorKind::NotFound, "sem vim");
        assert_eq!(
            erro_do_editor("vim", Err(e)),
            Some("não consegui rodar vim: sem vim".into())
        );
    }
}
