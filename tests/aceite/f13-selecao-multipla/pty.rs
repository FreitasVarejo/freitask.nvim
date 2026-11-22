//! O efeito de abrir várias, de ponta a ponta: o binário num pseudoterminal
//! (a técnica de `tests/aceite/f7-tui/pty.rs`).
//!
//! Dentro do Neovim, o pai é um Neovim de verdade (`nvim --headless --clean
//! --listen <sock>`), com uma janela flutuante em foco, como o float do
//! atalho que roda a TUI; o `$NVIM` da TUI aponta para ele. Depois do
//! `Enter`, pergunta-se ao próprio Neovim (`--remote-expr`) o que ele tem:
//! as marcadas como buffers listados, a primeira no buffer atual e nenhuma
//! janela flutuante. A forma da expressão que a TUI manda não se fixa.
//!
//! Fora do Neovim, o `$EDITOR` é um script que anota os argumentos, um por
//! linha.
//!
//! Espera-se por texto na tela, pelo fim do processo ou pelo estado do
//! Neovim com prazo, sondando; nunca `sleep` como sincronização. Ambiente:
//! `env_clear()` e só `HOME`, `PATH`, `LANG`, `LC_ALL`, `FREITASK_TODAY`
//! (mais `NVIM`/`EDITOR` onde o teste os põe).

use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use portable_pty::{Child, CommandBuilder, ExitStatus, MasterPty, PtySize, native_pty_system};

use crate::util::*;

const LINHAS: u16 = 30;
const COLUNAS: u16 = 100;
const PRAZO: Duration = Duration::from_secs(20);

/// Quem escreve script e quem lança processo tomam esta trava (`ETXTBSY`;
/// a técnica de `crates/freitask/tests/current.rs`).
static TRAVA: Mutex<()> = Mutex::new(());

/// Grava um script executável (sob a trava, por quem o chama).
fn script(caminho: &Path, corpo: &str) {
    fs::write(caminho, corpo).expect("gravar script");
    fs::set_permissions(caminho, fs::Permissions::from_mode(0o755)).expect("chmod");
}

fn path_do_sistema() -> String {
    std::env::var("PATH").unwrap_or_default()
}

/// A TUI rodando num pseudoterminal (cópia da fatia 7).
struct Tui {
    tela: Arc<Mutex<vt100::Parser>>,
    fim_da_saida: Arc<AtomicBool>,
    filho: Box<dyn Child + Send + Sync>,
    escritor: Box<dyn Write + Send>,
    _mestre: Box<dyn MasterPty + Send>,
}

impl Tui {
    fn abre(home: &Path, path: &str, extra: &[(&str, String)], antes: impl FnOnce()) -> Tui {
        let par = native_pty_system()
            .openpty(PtySize {
                rows: LINHAS,
                cols: COLUNAS,
                pixel_width: 0,
                pixel_height: 0,
            })
            .expect("openpty");
        let mut cmd = CommandBuilder::new(binario());
        cmd.env_clear();
        cmd.env("HOME", home);
        cmd.env("PATH", path);
        cmd.env("LANG", "C.UTF-8");
        cmd.env("LC_ALL", "C.UTF-8");
        cmd.env("FREITASK_TODAY", HOJE);
        for (k, v) in extra {
            cmd.env(k, v);
        }
        cmd.cwd(home);
        let filho = {
            let _trava = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
            antes();
            par.slave
                .spawn_command(cmd)
                .expect("lançar o freitask no pty")
        };
        drop(par.slave);
        let mut leitor = par.master.try_clone_reader().expect("leitor do pty");
        let escritor = par.master.take_writer().expect("escritor do pty");
        let tela = Arc::new(Mutex::new(vt100::Parser::new(LINHAS, COLUNAS, 0)));
        let fim_da_saida = Arc::new(AtomicBool::new(false));
        {
            let tela = Arc::clone(&tela);
            let fim = Arc::clone(&fim_da_saida);
            std::thread::spawn(move || {
                let mut b = [0u8; 8192];
                loop {
                    match leitor.read(&mut b) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => tela
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .process(&b[..n]),
                    }
                }
                fim.store(true, Ordering::SeqCst);
            });
        }
        Tui {
            tela,
            fim_da_saida,
            filho,
            escritor,
            _mestre: par.master,
        }
    }

    fn conteudo(&self) -> String {
        self.tela
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .screen()
            .contents()
    }

    /// Espera até a tela conter todos os textos; devolve a tela.
    fn espera(&mut self, textos: &[&str]) -> String {
        let limite = Instant::now() + PRAZO;
        loop {
            let c = self.conteudo();
            if textos.iter().all(|t| c.contains(t)) {
                return c;
            }
            if let Ok(Some(st)) = self.filho.try_wait() {
                panic!("o freitask saiu ({st:?}) antes de mostrar {textos:?}; tela:\n{c}");
            }
            if Instant::now() >= limite {
                let _ = self.filho.kill();
                panic!("a tela não chegou a mostrar {textos:?} em {PRAZO:?}; tela:\n{c}");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn envia(&mut self, bytes: &[u8]) {
        self.escritor.write_all(bytes).expect("escrever no pty");
        self.escritor.flush().expect("flush do pty");
    }

    /// Espera o processo sair e a saída dele acabar de chegar.
    fn espera_sair(&mut self) -> ExitStatus {
        let limite = Instant::now() + PRAZO;
        let st = loop {
            if let Some(st) = self.filho.try_wait().expect("try_wait") {
                break st;
            }
            if Instant::now() >= limite {
                let _ = self.filho.kill();
                panic!(
                    "o freitask não saiu em {PRAZO:?}; tela:\n{}",
                    self.conteudo()
                );
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let limite = Instant::now() + PRAZO;
        while !self.fim_da_saida.load(Ordering::SeqCst) {
            assert!(
                Instant::now() < limite,
                "a saída do pty não terminou depois do fim do processo"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        st
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        if let Ok(None) = self.filho.try_wait() {
            let _ = self.filho.kill();
            let _ = self.filho.wait();
        }
    }
}

// ---------------------------------------------------------------------------
// O Neovim pai, de verdade
// ---------------------------------------------------------------------------

/// O `nvim` do `PATH` do teste (o mesmo que o diferencial usa).
fn nvim_do_sistema() -> PathBuf {
    std::env::split_paths(&path_do_sistema())
        .map(|d| d.join("nvim"))
        .find(|p| p.is_file())
        .expect("este aceite precisa de um nvim no PATH (o Neovim pai de verdade)")
}

/// Um Neovim headless ouvindo num socket, sem config do usuário.
struct Neovim {
    nvim: PathBuf,
    sock: PathBuf,
    home: PathBuf,
    filho: std::process::Child,
}

impl Neovim {
    fn sobe(nvim: &Path, home: &Path) -> Neovim {
        let sock = home.join("pai.sock");
        let filho = {
            let _trava = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
            Command::new(nvim)
                .args(["--headless", "--clean", "--listen"])
                .arg(&sock)
                .env_clear()
                .env("HOME", home)
                .env("PATH", path_do_sistema())
                .env("LANG", "C.UTF-8")
                .env("LC_ALL", "C.UTF-8")
                .current_dir(home)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("subir o nvim headless")
        };
        let n = Neovim {
            nvim: nvim.to_path_buf(),
            sock,
            home: home.to_path_buf(),
            filho,
        };
        let limite = Instant::now() + PRAZO;
        while n.expr("1").as_deref() != Ok("1") {
            assert!(
                Instant::now() < limite,
                "o nvim headless não respondeu em {PRAZO:?}"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        n
    }

    /// Avalia uma expressão Vim no Neovim (`--remote-expr`).
    fn expr(&self, e: &str) -> Result<String, String> {
        let saida = {
            let _trava = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
            Command::new(&self.nvim)
                .arg("--server")
                .arg(&self.sock)
                .args(["--remote-expr", e])
                .env_clear()
                .env("HOME", &self.home)
                .env("PATH", path_do_sistema())
                .env("LANG", "C.UTF-8")
                .env("LC_ALL", "C.UTF-8")
                .current_dir(&self.home)
                .stdin(Stdio::null())
                .output()
                .map_err(|e| e.to_string())?
        };
        if saida.status.success() {
            Ok(String::from_utf8_lossy(&saida.stdout).trim().to_owned())
        } else {
            Err(String::from_utf8_lossy(&saida.stderr).into_owned())
        }
    }

    /// O que o Neovim tem: quantas janelas flutuantes, o nome do buffer
    /// atual e os buffers listados com nome, em ordem alfabética.
    fn estado(&self) -> String {
        let lua = concat!(
            "(function() ",
            "local f = 0 ",
            "for _, w in ipairs(vim.api.nvim_list_wins()) do ",
            "if vim.api.nvim_win_get_config(w).relative ~= \"\" then f = f + 1 end ",
            "end ",
            "local b = {} ",
            "for _, n in ipairs(vim.api.nvim_list_bufs()) do ",
            "local nome = vim.api.nvim_buf_get_name(n) ",
            "if vim.bo[n].buflisted and nome ~= \"\" then table.insert(b, nome) end ",
            "end ",
            "table.sort(b) ",
            "return \"floats=\" .. f .. \"\\ncur=\" .. vim.api.nvim_buf_get_name(0) .. \"\\nbufs=\" .. table.concat(b, \";\") ",
            "end)()",
        );
        self.expr(&format!("luaeval('{lua}')"))
            .unwrap_or_else(|e| panic!("não consegui perguntar ao nvim: {e}"))
    }

    /// Abre uma janela flutuante com um buffer de rascunho e põe o foco nela.
    fn abre_float(&self) {
        let lua = "vim.api.nvim_open_win(vim.api.nvim_create_buf(false, true), true, {relative = \"editor\", row = 1, col = 1, width = 40, height = 10})";
        self.expr(&format!("luaeval('{lua}')"))
            .unwrap_or_else(|e| panic!("não consegui abrir o float: {e}"));
    }
}

impl Drop for Neovim {
    fn drop(&mut self) {
        let _ = self.filho.kill();
        let _ = self.filho.wait();
    }
}

#[test]
fn pty_dentro_do_neovim_enter_com_duas_marcadas_abre_as_duas_foca_a_primeira_e_fecha_o_float() {
    let home = home_tres();
    let nvim = nvim_do_sistema();
    let pai = Neovim::sobe(&nvim, home.path());
    pai.abre_float();
    assert_eq!(
        pai.estado(),
        "floats=1\ncur=\nbufs=",
        "antes da TUI, o foco está num float vazio"
    );

    let dir_do_nvim = nvim.parent().expect("pasta do nvim").display().to_string();
    let path = format!("{dir_do_nvim}:{}", path_do_sistema());
    let mut t = Tui::abre(
        home.path(),
        &path,
        &[("NVIM", pai.sock.display().to_string())],
        || {},
    );
    t.espera(&["Projetos", "Tasks: alfa", "medir-tempo"]);
    // `l`: foco nas tasks; `Tab` `Tab`: marca `escrever-spec` e `medir-tempo`.
    t.envia(b"l\t\t\r");
    let st = t.espera_sair();
    assert!(st.success(), "o freitask tinha de sair com 0: {st:?}");

    let escrever = abs(home.path(), ESCREVER).display().to_string();
    let medir = abs(home.path(), MEDIR).display().to_string();
    let esperado = format!("floats=0\ncur={escrever}\nbufs={escrever};{medir}");
    let limite = Instant::now() + PRAZO;
    loop {
        let agora = pai.estado();
        if agora == esperado {
            break;
        }
        assert!(
            Instant::now() < limite,
            "o Neovim pai tinha de ficar com as duas marcadas como buffers, a primeira em foco e sem float:\nesperado:\n{esperado}\nveio:\n{agora}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(le(home.path(), ESCREVER), ESCREVER_MD, "abrir não grava");
    assert_eq!(le(home.path(), MEDIR), MEDIR_MD, "abrir não grava");
}

#[test]
fn pty_fora_do_neovim_enter_com_duas_marcadas_passa_as_duas_ao_editor() {
    let home = home_tres();
    let bin = tempfile::tempdir().expect("tempdir");
    let editor = bin.path().join("editor-falso");
    let args = home.path().join("editor-args");
    // Grava ao lado e renomeia: o arquivo só aparece inteiro.
    let corpo = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{a}.tmp' && mv '{a}.tmp' '{a}'\nexit 0\n",
        a = args.display()
    );
    let mut t = Tui::abre(
        home.path(),
        &path_do_sistema(),
        &[("EDITOR", editor.display().to_string())],
        || script(&editor, &corpo),
    );
    t.espera(&["Projetos", "Tasks: alfa", "medir-tempo"]);
    t.envia(b"l\t\t\r");

    let limite = Instant::now() + PRAZO;
    while !args.exists() {
        assert!(
            Instant::now() < limite,
            "o editor não foi chamado em {PRAZO:?}; tela:\n{}",
            t.conteudo()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // A TUI volta do editor e redesenha.
    t.espera(&["Projetos", "Preview", "fechar-ciclo"]);
    assert_eq!(
        fs::read_to_string(&args).expect("ler os argumentos do editor"),
        format!(
            "{}\n{}\n",
            abs(home.path(), ESCREVER).display(),
            abs(home.path(), MEDIR).display()
        ),
        "o editor recebe as marcadas, na ordem da lista, e só elas"
    );
    t.envia(b"q");
    let st = t.espera_sair();
    assert!(st.success(), "o freitask tinha de sair com 0: {st:?}");
}
