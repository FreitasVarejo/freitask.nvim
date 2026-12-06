//! Item 9: a TUI limpa a tela ao abrir e ao voltar do editor.
//!
//! O binário roda num pseudoterminal (a técnica de
//! `tests/aceite/f7-tui/pty.rs`), e o terminal que o lê imita o tmux do dono
//! com `alternate-screen off`: as sequências de tela alternativa
//! (`ESC[?1049h/l`, `ESC[?1047h/l`, `ESC[?47h/l`) são ignoradas, então o que
//! já estava na tela continua lá quando a TUI entra. A tela se recompõe a
//! cada sondagem a partir de tudo o que o binário escreveu até ali, sem essas
//! sequências, num `vt100::Parser` que começa com o lixo.
//!
//! O lixo é uma letra que a TUI nunca desenha (`Ж`), em linhas largas: se
//! alguma célula fica com o que estava antes, o `Ж` aparece na tela.
//!
//! Espera-se pela tela com prazo, sondando; nunca `sleep` como
//! sincronização. Ambiente: `env_clear()` e só `HOME`, `PATH`, `LANG`,
//! `LC_ALL`, `FREITASK_TODAY` (mais `EDITOR` onde o teste o põe).

use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};

use crate::util::*;

const LINHAS: u16 = 30;
const COLUNAS: u16 = 100;
const PRAZO: Duration = Duration::from_secs(20);

/// A letra do lixo: nenhum texto da TUI nem das tasks daqui a tem.
const LIXO: char = 'Ж';

/// Quem escreve script e quem lança processo tomam esta trava (`ETXTBSY`;
/// a técnica de `crates/freitask/tests/current.rs`).
static TRAVA: Mutex<()> = Mutex::new(());

/// As sequências que um terminal com a tela alternativa desligada ignora.
const TELA_ALTERNATIVA: [&[u8]; 6] = [
    b"\x1b[?1049h",
    b"\x1b[?1049l",
    b"\x1b[?1047h",
    b"\x1b[?1047l",
    b"\x1b[?47h",
    b"\x1b[?47l",
];

/// `bytes` sem as sequências de tela alternativa.
fn sem_tela_alternativa(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    'fora: while i < bytes.len() {
        for seq in TELA_ALTERNATIVA {
            if bytes[i..].starts_with(seq) {
                i += seq.len();
                continue 'fora;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

/// Quarenta linhas de lixo, cada uma quase da largura da tela, terminadas
/// em `\r\n`: rolam a tela e a deixam cheia.
fn linhas_de_lixo() -> String {
    let linha: String = std::iter::repeat_n(LIXO, usize::from(COLUNAS) - 1).collect();
    (0..40).map(|_| format!("{linha}\r\n")).collect()
}

/// A task de teste: `alfa` com duas tasks curtas, para o interior dos painéis
/// ter muita célula que a TUI não pinta.
fn home_tui() -> tempfile::TempDir {
    home_pequeno(&[
        (
            "projects/alfa/tasks/escrever-spec.md",
            "> [!todo] Escrever a spec\n> [[projects/alfa/tasks/escrever-spec|escrever-spec]]\n",
        ),
        (
            "projects/alfa/tasks/medir-tempo.md",
            "> [!example] Medir o tempo\n> [[projects/alfa/tasks/medir-tempo|medir-tempo]]\n",
        ),
    ])
}

/// A TUI num pseudoterminal; a saída crua fica guardada inteira.
struct Tui {
    saida: Arc<Mutex<Vec<u8>>>,
    antes: Vec<u8>,
    filho: Box<dyn Child + Send + Sync>,
    escritor: Box<dyn Write + Send>,
    _mestre: Box<dyn MasterPty + Send>,
}

impl Tui {
    /// Lança `freitask` (sem argumentos) com o terminal já mostrando `antes`.
    fn abre(home: &Path, antes: &str, extra: &[(&str, String)], prepara: impl FnOnce()) -> Tui {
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
        cmd.env("PATH", std::env::var("PATH").unwrap_or_default());
        cmd.env("LANG", "C.UTF-8");
        cmd.env("LC_ALL", "C.UTF-8");
        cmd.env("FREITASK_TODAY", HOJE);
        for (k, v) in extra {
            cmd.env(k, v);
        }
        cmd.cwd(home);
        let filho = {
            let _trava = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
            prepara();
            par.slave
                .spawn_command(cmd)
                .expect("lançar o freitask no pty")
        };
        drop(par.slave);
        let mut leitor = par.master.try_clone_reader().expect("leitor do pty");
        let escritor = par.master.take_writer().expect("escritor do pty");
        let saida = Arc::new(Mutex::new(Vec::new()));
        {
            let saida = Arc::clone(&saida);
            std::thread::spawn(move || {
                let mut b = [0u8; 8192];
                loop {
                    match leitor.read(&mut b) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => saida
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .extend_from_slice(&b[..n]),
                    }
                }
            });
        }
        Tui {
            saida,
            antes: antes.as_bytes().to_vec(),
            filho,
            escritor,
            _mestre: par.master,
        }
    }

    /// A tela de um terminal que já mostrava `antes` e ignora a tela
    /// alternativa, depois de tudo o que o binário escreveu até agora.
    fn conteudo(&self) -> String {
        let crua = self.saida.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let mut p = vt100::Parser::new(LINHAS, COLUNAS, 0);
        p.process(&self.antes);
        p.process(&sem_tela_alternativa(&crua));
        p.screen().contents()
    }

    /// Espera até a tela satisfazer `cond`; devolve a tela.
    fn espera_que(&mut self, o_que: &str, cond: impl Fn(&str) -> bool) -> String {
        let limite = Instant::now() + PRAZO;
        loop {
            let c = self.conteudo();
            if cond(&c) {
                return c;
            }
            if let Ok(Some(st)) = self.filho.try_wait() {
                panic!("o freitask saiu ({st:?}) antes de {o_que}; tela:\n{c}");
            }
            if Instant::now() >= limite {
                let _ = self.filho.kill();
                panic!("a tela não chegou a {o_que} em {PRAZO:?}; tela:\n{c}");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn envia(&mut self, bytes: &[u8]) {
        self.escritor.write_all(bytes).expect("escrever no pty");
        self.escritor.flush().expect("flush do pty");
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

/// Os três painéis à mostra.
fn paineis(c: &str) -> bool {
    [
        "Projetos",
        "Tasks",
        "Preview",
        "escrever-spec",
        "medir-tempo",
    ]
    .iter()
    .all(|t| c.contains(t))
}

#[test]
fn pty_ao_abrir_sem_tela_alternativa_nenhuma_celula_guarda_o_que_estava_na_tela() {
    let home = home_tui();
    let mut t = Tui::abre(home.path(), &linhas_de_lixo(), &[], || {});
    t.espera_que(
        "desenhar os três painéis sobre uma tela limpa (sem o lixo de antes)",
        |c| paineis(c) && !c.contains(LIXO),
    );
    t.envia(b"q");
}

#[test]
fn pty_na_volta_do_editor_sem_tela_alternativa_nada_da_tela_do_editor_fica() {
    let home = home_tui();
    let bin = tempfile::tempdir().expect("tempdir");
    let editor = bin.path().join("editor-falso");
    let marca = home.path().join("editor-rodou");
    let linha: String = std::iter::repeat_n(LIXO, usize::from(COLUNAS) - 1).collect();
    // O editor enche a tela de lixo, deixa a marca e sai.
    let corpo = format!(
        "#!/bin/sh\ni=0\nwhile [ $i -lt 40 ]; do printf '%s\\r\\n' '{linha}'; i=$((i+1)); done\n: > '{m}'\nexit 0\n",
        m = marca.display()
    );
    let mut t = Tui::abre(
        home.path(),
        "",
        &[("EDITOR", editor.display().to_string())],
        || {
            fs::write(&editor, &corpo).expect("gravar o editor falso");
            fs::set_permissions(&editor, fs::Permissions::from_mode(0o755)).expect("chmod");
        },
    );
    t.espera_que("desenhar os três painéis", paineis);
    // `l`: foco nas tasks; `Enter`: abre a do cursor no `$EDITOR`.
    t.envia(b"l\r");
    let limite = Instant::now() + PRAZO;
    while !marca.exists() {
        assert!(
            Instant::now() < limite,
            "o editor não foi chamado em {PRAZO:?}; tela:\n{}",
            t.conteudo()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    t.espera_que(
        "redesenhar os três painéis sobre uma tela limpa (sem o lixo do editor)",
        |c| paineis(c) && !c.contains(LIXO),
    );
    t.envia(b"q");
}
