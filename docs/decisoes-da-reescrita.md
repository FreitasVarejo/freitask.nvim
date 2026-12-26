# Decisões da reescrita (log do chat 3)

O que a spec (`~/ObsidianVault/projects/workflow-ia/reescrita-do-freitask-spec.md`)
não respondia e foi decidido aqui, com o porquê. Uma entrada por decisão, na
ordem em que surgiram. Mudança de teste congelado só entra depois do veredito
de um subagente que o reavaliou contra a spec (§4, camada 1), e fica listada
na seção "Testes reavaliados".

## Fatia 0

1. **`rust-version = "1.99"`.** O notebook tem `cargo 1.99.1` da distro, sem
   rustup; a spec manda fixar o stable do dia em que o chat 3 começa, e é o
   que se consegue compilar e verificar aqui. Edição 2024.
2. **ratatui 0.29, não 0.30.** O `tui/` atual é 0.29 e o porte de `app.rs` e
   `ui.rs` é direto; o 0.30 existe (resolveu 0.30.2) e muda API sem ganho para
   o que a TUI faz. `vt100` ficou em 0.15 porque o 0.18 exige
   `unicode-width ^0.2.2` e o ratatui 0.29 fixa `=0.2.0`.
3. **O subagente escreve em `.aceite-rascunho/<fatia>/`, e `make congelar`
   leva para `tests/aceite/<fatia>/`.** O `permissions.deny` de Edit/Write em
   `tests/aceite/**` (spec §4, camada 3) vale para o subagente também, então
   ele não consegue gravar lá. O rascunho é gitignored; o `congelar` copia,
   regenera `tests/aceite/Cargo.toml` (um `[[test]]` por pasta, por script,
   nunca à mão) e grava `ACEITE.sha256`. Recusa pasta que já existe: teste
   congelado não se regrava.
4. **O hash exclui `mutantes.baseline` e `contagem.baseline`.** A spec os põe
   em `tests/aceite/` e manda a catraca regravá-los a cada fatia; se entrassem
   no hash, toda fatia fechada quebraria o hash. Só `make baseline` os escreve.
5. **A trava de Bash não está ativa nesta sessão.** O `.claude/settings.json`
   do repo só é lido quando o Claude Code sobe dentro do repo, e esta sessão
   subiu em `~`. Medido: `echo tests/aceite` passou. As travas valem para as
   sessões seguintes e para a conferência do dono; nesta, a disciplina é a dos
   scripts (`congelar`, `hash-aceite --conferir` em `make portoes`) e a regra
   de não tocar `tests/aceite/` por caminho nenhum.
6. **Formato de `divergencias.toml`.** Cada entrada tem `id`, `motivo`,
   `teste`, e três regex: `cenario` (nome do cenário, `<corpus>::<nome>`),
   `onde` (`codigo`, `stdout`, `stderr`, `json:<ponteiro>`, `arquivo:<rel>`) e
   `detalhe` opcional. A primeira entrada que casa cobre a diferença. Está
   documentado em `tests/diferencial/README.md`.
7. **Ordem dos achados do `doctor` é canonizada antes de comparar.** O Lua
   itera `pairs()` para `id-duplicado`, e a ordem varia entre processos; o
   harness ordena `findings` por (kind, path, msg) e, no texto, os pares de
   linhas. Nenhum consumidor depende da ordem (`check.sh` filtra por level).
8. **O harness passa `LANG=LC_ALL=C.UTF-8` e herda `TZ`.** O `weekday:` do
   painel vem de `os.date("%A")`, que é sensível a locale; o vault real está em
   inglês (`weekday: Sunday`, medido), e o binário novo imprime sempre em
   inglês.
9. **Corpus sintético também recebe as sequências de escrita.** A spec fala em
   "sequências de escrita em cópias" para o vault real; A e B já são cópias, e
   as mesmas sequências rodam em todo corpus. Os placeholders `{task1}`,
   `{task2}`, `{proj1}`, `{proj2}` são resolvidos pelo oráculo sobre uma cópia
   à parte, escolhendo ids sem homônimo; sem valor, o cenário é pulado e o
   relatório diz.
10. **Aceite da fatia 0 nasce depois das travas.** Os testes da fatia 0 são
    sobre as travas (settings, hook, mutants.toml, Makefile, hash, tag
    `oraculo-lua`) e sobre `divergencias.toml`; não há comportamento de CLI a
    falhar antes, então a regra "confirmar que falham" não se aplica a eles. As
    fatias de 1 em diante seguem a regra à risca.
11. **`migrate_format` não ganha subcomando.** O oráculo tem a função
    (`doctor.lua:41`) mas nenhuma porta da CLI a chama; a migração do
    `archived: true` legado não acontece hoje por comando nenhum. Paridade
    manda não inventar a porta; o `doctor --fix` continua reserializando o
    bloco (o que normaliza o formato legado do bloco, como hoje).
13. **`scripts/descongelar.sh` desfaz um congelamento ainda sem tag.** O
    primeiro rascunho congelado não passava no `cargo fmt --check` e ninguém
    pode formatar um teste congelado; antes da tag `aceite/<fatia>` o
    congelamento não está selado, então o script devolve a pasta ao rascunho
    (e recusa quando a tag existe). `scripts/rascunho.sh` passou a rodar o
    `rustfmt` sobre o rascunho, para isso não se repetir.
14. **`make portoes` da fatia 0 roda com `PORTOES_SEM_DIFF=1
    PORTOES_SEM_MUTANTES=1`.** O portão da fatia é o `make diff-oraculo`, que
    passou com 0 divergências; o `make diff` contra o esqueleto não faz
    sentido ainda, e não há produção para mutar.
12. **Fatia 0 fecha sem `make mutantes`.** As crates de produção estão vazias
    (não há mutante possível); o alvo passa a rodar a partir da fatia 1.

## Fatia 1

15. **O usage de `freitask help` fica byte a byte o de hoje; `show`, `version` e
    `help --json` não entram nele.** A spec (§2.1) diz "o usage de hoje" e o
    diferencial compara o `help` em texto; acrescentar linhas quebraria a
    paridade sem entrada em `divergencias.toml` (D10 cobre só o que tem cara de
    comando novo). Os três estão em `docs/freitask.md`, em `freitask <sub>
    --help` (`usage::EXTRAS`) e na gramática de `help --json`.
16. **`kebab` aceita texto que começa com `-`.** O aceite da fatia 1 pede
    `freitask kebab "--foo--bar--"` → `foo-bar`, caso que o Lua recusava por
    acidente (o `parse_flags` tratava o texto como flag). Não há flag em
    `kebab` além de `--help`, então o posicional ganha `allow_hyphen_values`, e
    `--help`/`-h` continuam sendo ajuda por uma checagem explícita no
    subcomando. Nenhum cenário do diferencial passa texto assim.
17. **`FREITASK_TODAY` inválida é erro de uso (saída 2) em qualquer comando.**
    A variável é lida uma vez em `cli::run`; aceitar em silêncio um valor que
    não é data faria o painel sair com o dia errado sem aviso.
18. **`bloqueada-por` é gravada crua, sem aspas.** O `yaml_scalar` de hoje põe
    aspas em valor que começa com `[`, o que faria `[a, b]` virar a string
    `"[a, b]"` para o Obsidian. `md::set_frontmatter_com(.., citar=false)`
    grava a lista como lista; as outras chaves seguem pelo `yaml_scalar`.
19. **Mensagens de erro do clap só onde o Lua não tinha mensagem própria.** Os
    posicionais são `Option` e a CLI emite as mensagens de hoje (`falta o
    texto`, `falta o projeto`…); flags com valor têm `num_args = 0..=1` para
    que `--volta-em` sozinho vire `falta o valor de --volta-em`, como hoje.
    Flag desconhecida e argumento a mais ficam com a mensagem do clap (spec
    §2.1).

## Fatia 2

20. **Rascunho corrigido antes de congelar: `desc` ausente é `""`, não `null`.**
    O autor do aceite da fatia 2 decidiu `null`; o JSON de hoje (medido no
    oráculo) emite `"desc": ""`, e a spec §2.2 exige a mesma forma. A correção
    foi pedida ao próprio autor enquanto o rascunho ainda não estava congelado
    (a tag `aceite/f2-leitura` sela só depois); fica registrada aqui por
    transparência, com o motivo.
21. **Comandos que escrevem (`new`, `set`, `rebuild`, …) criam `projects/` e
    `.freitask/status.json` quando faltam, como o `ensure_root` de hoje.** A
    leitura pura (I6, D7) é só das leituras e do `doctor` sem `--fix`; o
    `rebuild` é escrita, o oráculo cria os dois, e nenhuma entrada de
    `divergencias.toml` cobre um `rebuild` que não os crie. Paridade.
22. **`list`, `show` e `projects` não criam nada, e o oráculo também não.**
    Medido no `cli.lua`: só `doctor`, `new`, `new-project`, `rebuild`,
    `encerrar` e `reabrir` chamam `ensure_root`. Por isso D7 só se exercita
    nos cenários de `doctor` (fatia 5), não nas leituras.
23. **Regras dos campos novos do `list --json`.** `historico`: as linhas
    `- AAAA-MM-DD — …` da última seção `## Histórico` (a mesma que o
    `append_entry` usa), até a próxima `## seção`. `checklist`: itens `- [ ]`,
    `- [x]`/`- [X]` das linhas depois do bloco (um item dentro do bloco é
    nota). `notes`: as linhas 4+ do bloco sem o `> `, como o parser já lê.
    Arquivo em `tasks/` sem callout entra no `list` com `status_num` 0,
    `title` e `desc` vazios e `callout` do sentinela (`invalid`), como hoje.
24. **Os testes da seção "As dores" (§3.7) moram na pasta da fatia que os
    cobre, com o nome da tabela**, não num `tests/aceite/dores.rs` único: um
    arquivo só não poderia ser congelado por fatia. O relatório final lista
    onde cada um está.
25. **A rodada de mutação da fatia 1 completou apesar da cota de disco.** O
    `cargo mutants` copia a árvore para `$TMPDIR`; o `/tmp` desta máquina é
    tmpfs com cota, e um worker morreu na cópia com "Disk quota exceeded"
    (saída 2 do comando), mas os outros cobriram os 642 mutantes planejados:
    619 mortos, 23 inviáveis, **0 sobreviventes** (`missed.txt` vazio), em
    `core`, `vault` e no binário. O `Makefile` passou a apontar `TMPDIR` para
    `target/tmp` para a próxima rodada não depender do `/tmp`.

## Fatia 3

26. **Os cenários de task existente da fatia 3 são os que a D4 já cobre.**
    O gerador grava task em CRLF, com BOM e sem `\n` final, e a D4 só casa os
    cenários nomeados no `cenario` dela. Por isso o harness ganhou só
    `escrita-basica` e `recusas-escrita` (arquivo novo e recusas), e o `set`
    sobre task existente se confere em `escrita-existente` e
    `set-preserva-bytes`, lidos até o primeiro passo de fatia futura.
27. **D7 sai do portão da fatia 3 e fica com a fatia 5.** A D7 é sobre o
    `doctor` sem `--fix`, que só existe na fatia 5; o aceite da fatia 3 não a
    testa.
28. **`new` e `new-project` garantem a raiz antes de validar, como o
    `ensure_root` de hoje; `new-project` não regenera o painel.** Paridade
    medida no oráculo; o aceite da fatia 3 roda as recusas num vault que já
    tem a raiz.
29. **O lock é tomado depois da checagem de argumentos e antes de abrir o
    vault.** Erro de uso (falta argumento, flag sem valor, nada a mudar) não
    espera pelo lock; tudo o que lê o vault para escrever, sim.
30. **`Vault::gravar` cria a pasta pai que falta**, como o
    `escrever_se_mudou` da fatia 2 fazia (o primeiro `daily/`). Os planos do
    `core` continuam pedindo a pasta com `CriarDir` explícito.
31. **`set --prazo` e `set --bloqueada-por` saem 2 com "ainda não foram
    portados"** até as fatias 9 e 10; o clap já os conhece por causa do
    `help --json`.
32. **Reavaliação pedida: o `onde` da D2 não cobre `daily/`.** No cenário
    `ponto-e-ponto-ponto` dos sintéticos 3, 5, 7 e 8, o oráculo aceita
    `new .. diff-y`, roda o `rebuild` e arquiva o `CURRENT.md` de outro dia em
    `daily/<data>.md`; o novo recusa (D2) e não regenera. O manifesto acusa
    `arquivo:daily` e `arquivo:daily/2026-01-02.md` "só em A", fora do `onde`
    congelado (`(tasks|projects)(/.*)?|[^/]+\.md`). É consequência direta da
    D2, não muda em fatia nenhuma, e faria o diferencial completo da fatia 8
    falhar. Um subagente novo reavalia a entrada contra a spec.

## Fatia 4

33. **O plano de um deslocamento é `CriarDir` (se falta), `Mover`, a
    gravação do conteúdo novo no endereço novo e uma gravação por nota que
    cita a task**, nessa ordem, como hoje (arquivo primeiro, links depois,
    §1.5). `Mover` é um `renameat2(RENAME_NOREPLACE)` com CAS contra os bytes
    lidos; num sistema de arquivos sem `NOREPLACE`, `link` + `unlink` (o
    `link` também recusa destino que existe). A gravação seguinte faz CAS
    contra os mesmos bytes, já no nome novo: uma falha entre as duas deixa o
    conteúdo antigo com o nome novo (`rename_e_atomico`, `59875bf`), que o
    `doctor` acusa como `bloco-dessincronizado`.
34. **As notas em que se procuram referências são os `.md` não ocultos do
    vault, menos `daily/`, `CURRENT.md` (o `ref_candidates` de hoje),
    `*.sync-conflict-*` (I7) e symlink.** Symlink fica de fora porque
    regravar por cima dele com `rename` o trocaria por um arquivo comum; o
    `glob()` de hoje o seguia. Nenhum corpus do diferencial tem symlink.
35. **Link em frontmatter é link de verdade e se reescreve** (decisão do
    dono, 2026-11-08). `archive`, `rename` e `move` reescrevem `[[…]]` no
    frontmatter das outras notas, como o Obsidian faz no rename dele, e não
    por paridade com o Lua. A spec §1.4 ("frontmatter fica fora do scanner")
    contraria isso: com ela, o `rename` deixaria pendurados os wikilinks
    curtos de frontmatter (530 em 172 notas no vault real, `related:` de ADRs
    e reviews). Emenda da §1.4 pendente, a cargo do dono (a spec mora no
    vault). Sem divergência: o oráculo faz o mesmo.
36. **I1, I2 e I5 rodam no crate `vault`** (`tests/deslocamentos.rs`), sobre
    vaults do gerador gravados num diretório temporário, com os planos do
    `core` e o executor de verdade. I5 vale para task com bloco canônico e
    sem `id:` de frontmatter diferente do nome do arquivo: o primeiro
    deslocamento reserializa o bloco e alinha o `id:`, como hoje (é o que o
    `doctor --fix` faria). Conferido que as duas propriedades falham com a
    reescrita de referências desligada e com uma linha do corpo apagada.
37. **Reavaliação pedida: D1 e D5 não cobrem o aviso em stderr.** No
    diferencial, `archive`, `unarchive`, `rename` e `move` imprimem
    `N referência(s) atualizada(s) em M arquivo(s)` com N e M diferentes do
    oráculo quando a task é citada em tabela (D1: o novo reescreve, o
    oráculo não) ou em código (D5: o contrário). O `onde` das duas não
    inclui `stderr`, e o `cenario` da D5 não inclui
    `patologico-link-em-codigo::escrita-existente`. Os arquivos ficam iguais
    no fim, a menos de D4. Um subagente novo reavalia as duas entradas.

## Fatia 5

38. **O `doctor` é um `core::doctor::diagnosticar` puro sobre uma
    fotografia do vault** (as notas com os bytes, os `*.sync-conflict-*` e os
    temporários), que devolve os achados e o plano com CAS contra os bytes
    lidos. Sem `--fix` ele não toma o lock nem chama `garantir_raiz`: é
    leitura, e um vault sem `projects/` dá "vault consistente" sem criar
    nada. Com `--fix`: lock, raiz, plano, painel. A ordem dos checks e o texto
    das mensagens são os do `doctor.lua`; o `msg` do `id-duplicado` usa
    `freitask_core::lua_q`, que imita o `%q` do LuaJIT (conferido no `nvim`).
39. **A marca `[reconstruído pelo doctor; data real desconhecida]` vai na
    própria linha do histórico que o `--fix` reconstrói.** O `doctor.lua:253`
    a cola na última linha do arquivo, que é outra seção quando o histórico
    não é a última: o texto da marca acaba fora do histórico. O novo
    acrescenta a linha inteira (data, destino, rótulo, marca) no fim da seção
    Histórico. Sem entrada no `divergencias.toml`: nenhuma diferença fora da
    lista no diferencial vem daí.
40. **O que o `doctor` lê.** Desce em todas as pastas menos as ocultas
    (`.freitask/` é a exceção, só para temporário órfão) e não segue symlink
    de pasta (um laço não trava a varredura); segue symlink de arquivo. As
    notas incluem `daily/`, `CURRENT.md` e os `*.sync-conflict-*`, como o
    `glob` de hoje; o `link-pendurado` pula `daily/`. Temporário órfão é
    `.freitask.*.tmp` (o formato da decisão de escrita) em qualquer pasta
    visitada.
41. **`sync-conflict` acusa qualquer extensão em qualquer lugar sob
    `projects/`, inclusive `_encerrados/`** (I7). O `doctor.lua` só olha
    `projects/*/tasks/**.md`. A diferença não aparece no diferencial (nenhum
    corpus gerado tem conflito fora de `tasks/`, conferido com `find`), por
    isso não tem entrada. O
    `encerrar` usa o mesmo predicado na D3.
42. **`md::tem_entrada_de_arquivamento` confere só dígitos na data**
    (`- dddd-dd-dd — arquivada em`), como o padrão Lua `%d%d%d%d%-%d%d%-%d%d`.
    A versão da fatia 4 exigia data válida, e uma entrada `2026-13-45` virava
    `historico-ausente`, o que o `--fix` "repararia" com uma segunda entrada.
43. **Task que não é UTF-8 fica fora dos checks por task** (callout, bloco,
    frontmatter, histórico), como fica fora do índice desde a fatia 2. Ela
    ainda conta no `sync-conflict`, no `fora-do-padrao` e no `id-duplicado`.
    Nenhum corpus tem task assim.
44. **`encerrar` e `reabrir` são `core::projeto`; o plano é `CriarDir` (se a
    mãe falta), `MoverPasta` e uma gravação por nota que cita o projeto.**
    `MoverPasta` é efeito novo: `renameat2(RENAME_NOREPLACE)` da pasta
    inteira, com recusa se o destino existe (`Conflito`), e `fsync` das duas
    mães. Sem `NOREPLACE`, confere com `symlink_metadata` e faz `rename` (a
    janela entre as duas fica sob o lock; `link` não serve para pasta). A
    reescrita é `links::rewrite_prefix` de `projects/<p>/` para o endereço
    novo sobre `Vault::notas()`, e a nota que mora dentro da pasta movida é
    gravada no endereço novo com CAS contra os mesmos bytes. A recusa da D3
    vem depois da de task ativa, na ordem dos checks do `close_project`:
    quem tem task ativa recebe a mensagem que já conhece.
45. **O harness compara os achados do `doctor` como multiconjunto, e não
    ordenados** (substitui a canonização da decisão 7). Ordenar e comparar
    posição a posição fazia um achado a mais num lado deslocar todos os
    seguintes: 2086 diferenças fora da lista no primeiro diferencial parcial,
    quase todas eco de uns poucos `link-pendurado`. Agora cada achado que só
    um lado tem vira uma diferença `achado só em A: …` ou `achado só em B: …`
    (em `json:/findings` e em `stdout`, onde o par de linhas vira uma só), e o
    resto do JSON e do texto se compara como antes. A chave de cada achado
    é o objeto inteiro, no formato do texto (`level` alinhado em 6, `kind`,
    `path`, `msg`, `fixed`, valor não string em JSON, chave ausente `∅`,
    chave fora do contrato como `+k=v`). Uma primeira versão deixava `level`
    e as chaves extras de fora e engolia o recuo da segunda linha do texto;
    o auditor e a skill `verificar` acharam, e os testes do `comparar.rs`
    prendem a correção. `make diff-oraculo` segue com 0 divergências nos 290
    cenários.
46. **Reavaliação pedida: D1 e D3 não cobrem as consequências medidas na
    fatia 5.** Com o `doctor` portado, o diferencial parcial da fatia acusa
    889 diferenças fora da lista, todas de duas causas:
    - D1 (link `[[…\|…]]` em tabela): o `doctor.lua` corta o alvo no
      primeiro `|` e acusa `link-pendurado` com alvo terminado em `\`; o novo
      usa a regra do `links::scan` e não acusa. Daí o achado "só em A", a
      saída 1 contra 0, `ok` false contra true e a linha de resumo, nos
      cenários `doctor`, `doctor-fix`, `fix-idempotente`, `rebuild`,
      `escrita-nova` e `recusas` de todo corpus com tabela (o `cenario` de
      hoje é só `::(tabela|escrita-existente)$`).
    - D3 (`encerrar` recusa `sync-conflict`): no cenário
      `encerrar-com-conflito`, o oráculo encerra e o novo recusa; o
      `list --json --archived` seguinte tem tamanho diferente e o
      `CURRENT.md` regenerado só existe em A. O `onde` de hoje não tem
      `json:` na raiz nem `CURRENT.md`.

    Rodado com a lista candidata: 0 fora da lista nos cenários da fatia e
    nos das fatias anteriores. Um subagente novo reavalia as duas entradas e
    a decisão 45 (veredito em "Testes reavaliados").

47. **I3 roda no crate `vault`** (`tests/doctor.rs`), sobre vaults do
    gerador (com um temporário órfão a cada três sementes), com o
    `diagnosticar` do `core` e o executor de verdade; o painel fica de fora
    (é a I4). A propriedade: o segundo `--fix` tem plano vazio, nada
    `fixed` e deixa a árvore igual; depois do `--fix` só sobram os kinds sem
    reparo (`sync-conflict`, `link-pendurado`, `sem-callout`,
    `fora-do-padrao`, `id-duplicado`, `status-0`, `prioridade-desconhecida`,
    `volta-em-invalido`), e nenhum achado deles aparece por causa do fix. Não
    é "os mesmos de antes": o `link-pendurado` da linha do link no bloco some
    quando o bloco é reserializado com o endereço certo (semente 1). A lista
    da spec (§3.2) é mais curta porque cita `dependencia-ciclica`, da fatia
    9, e não conta os avisos que o `doctor.lua` também nunca repara. Conferido
    que a propriedade falha com `tem_entrada_de_arquivamento` sempre falsa.

## Fatia 6

48. **`current` é portado nesta fatia.** A §5 não o põe em fatia nenhuma, mas
    a §2.1 o lista como subcomando do binário e o cutover (§6) troca o shim,
    que hoje o trata, pelo binário: sem porte, `freitask current` deixaria
    de funcionar no dia do cutover. A fatia 6 é a da CLI. Faz o que o shim
    faz: `exec nvim "$HOME/ObsidianVault/CURRENT.md"`, sem `--clean` e sem
    conferir que o arquivo existe; `nvim` fora do `PATH` dá a mensagem do
    shim (`nvim não encontrado no PATH`, saída 2), e outra falha do `exec`
    sai 2 com o erro. O aceite só cobre `current --help`; o comportamento
    fica preso em `crates/freitask/tests/current.rs` (um `nvim` falso
    confere o argumento e que é `exec`, não filho). Diferenças do shim:
    `FREITASK_TODAY` inválida sai 2 antes do `exec` (decisão 17), e o
    `nvim` sem permissão de execução sai 2 com mensagem, não 126 do bash; e
    argumento a mais (`current x`) é recusado pelo clap com saída 2, onde o
    shim o ignorava (decisão 19: argumento a mais fica com o clap).
49. **`freitask tui` e `freitask` sem argumentos são uma função só**: TUI
    num terminal (stdin e stdout), senão o usage em stdout e saída 2. Num
    terminal, até a fatia 7, a TUI saía 2 com "ainda não foi portada"; a
    fatia 7 a trouxe (decisões f7.1 a f7.8).
50. **`new --json` tira `project` e `id` do caminho que o plano grava**
    (`split_task_path`), não dos argumentos: o `nova_task` apara o id.
51. **Flag desconhecida no `doctor` não aparece no diferencial.** O aceite
    da fatia 6 fixa a saída 2 do clap (§2.1) onde o oráculo ignora a flag e
    roda; medido em `tests/diferencial/src/cenarios.rs`: nenhum cenário
    passa flag fora de `--archived --desc --fix --help --json --quiet
    --status --title --volta-em`, todas conhecidas dos dois lados. Sem
    entrada no `divergencias.toml`.
52. **`scripts/rascunho.sh` roda `cargo clippy --all-targets -D warnings`**
    no rascunho, com os `[lints]` copiados de `tests/aceite/Cargo.toml`, antes
    do `cargo test`: o congelamento da fatia 6 teve de ser desfeito por um
    `clippy::useless_concat` que só o `make check` pegou.
53. **Reavaliação pedida: D1 no `help-por-subcomando`, D10 e a `tambem`
    geral da D1.** Com o `new --json` portado, a rodada completa do
    diferencial deu 290 cenários, 52237 diferenças, 66 fora da lista: as 83
    previstas sumiram, e ficaram 60 `json:/findings` (`link-pendurado` com
    alvo terminado em `\`) e 6 `json:/ok` (`A=false B=true`), todas no passo
    11 (`doctor --json`) do `help-por-subcomando`; o `codigo` desse passo cai
    na D8. O `diff-json.md` não diverge mais (os dois lados gravam a mesma
    task), então o "só em B" do `motivo` da D10 e a alternativa
    `arquivo:…diff-json\.md` do `onde` estão mortos. Pedido a um subagente
    novo: (1) a forma de pôr o cenário na D1; (2) o `motivo` e o `onde` da
    D10; (3) se a `tambem` geral da D1, que cobre `codigo ^A=1 B=0$` em
    `recusas`, esconde uma recusa aceita em silêncio. O primeiro reavaliador
    foi interrompido com a sessão antes de dar veredito; deixou uma lista
    candidata e um binário de embrulho (recusa que sai 0) em
    `target/f6-reavaliacao/`, sem rodada completa com ela.

## Depois da fatia 6: fatias em paralelo

54. **As fatias 9 e 10 se dividem em parte da CLI (a) e parte da TUI (b), e
    o que vem depois da 6 corre em ondas paralelas**, um chat por worktree.
    Decisão do dono (10/11/2026), para não fazer 7 → 8 → 9 → 10 → 11 em
    série; altera a §5, que divide em fatias seriais numa branch só. O
    porquê da divisão: a leitura das duas já está portada (`core/deps.rs`,
    `meta.rs`, o `show` em `cli.rs`), e só as teclas `b` e `p` dependem da
    TUI da fatia 7. Os testes da TUI chamam `update`/`view` em processo
    (§3.5): congelar o aceite da tecla antes da 7 existir dá um alvo que não
    compila, e erro de compilação aborta o `cargo test -p aceite
    --no-fail-fast` e o `clippy --all-targets` do `make check` inteiros,
    inclusive as fatias 0 a 6. Por isso cada parte tem a sua pasta de
    aceite e a sua tag.
    - **Onda 1**, logo depois da 6: `f7-tui` (a fatia 7 inteira);
      `f9a-dependencias-cli` (`set --bloqueada-por` com recusa de ciclo,
      `rename` que arrasta, campos no JSON, os kinds do `doctor`, I10,
      `set_bloqueada_por_recusa_ciclo_e_nao_grava`,
      `rename_arrasta_a_dependencia_nas_outras_tasks`);
      `f10a-prazo-cli` (`set --prazo`, `dias_para_o_prazo`, os kinds do
      `doctor`, I11, `prazo_invalido_nao_conta_dias_e_o_doctor_acusa`,
      `prazo_nao_muda_a_ordem_do_painel`).
    - **Onda 2**, depois do merge da 7: a fatia 8 no branch integrado, e
      `f9b-dependencias-tui` com `f10b-prazo-tui` (tecla `b` e a marca;
      tecla `p` e o prazo na tela), congeladas só agora.
    - **Onda 3**: a 11, sozinha.

    A 9 e a 10 só fecham (portão da §5) quando a parte b fecha. Nas ondas 1
    e 2 cada chat roda `make check test aceite` (e `make diff` na parte a);
    `make mutantes` e `make test-longo` ficam para o branch integrado (três
    `target/` com `--jobs 4` disputam CPU e disco). No merge, o
    `tests/aceite/Cargo.toml`, o `ACEITE.sha256` e as duas catracas
    conflitam sempre; não se editam à mão: o dono regera com
    `scripts/gerar-cargo-aceite.sh`, `scripts/hash-aceite.sh --gravar` e
    `make baseline`, e confere com `git diff --numstat
    aceite/f0-fundacao..HEAD` sobre o aceite que nenhum arquivo das pastas
    `f*/` perde linha. `ACEITE.sha256` e `contagem.baseline` trocam linha a
    cada congelamento, e `divergencias.toml` muda nas reavaliações; esses
    três ficam fora da conferência.

## Fatia 10a

55. **`prazo-antes-da-volta` só acusa a task ainda adiada** (`volta-em >
    hoje`), além de `prazo < volta-em` com as duas datas válidas. A spec não
    fecha o caso; decidido nesta fatia (§5, "o chat 3 decide"). A razão do
    achado, na spec (§10.2), é "a task voltaria à tela já
    vencida"; passada a `volta-em`, ela já voltou, e o `docs/freitask.md`
    diz que a data fica "sem efeito e sem achado no doctor". Sem a condição,
    um `volta-em` antigo esquecido no frontmatter acusaria para sempre um
    prazo que nunca foi problema. O aceite não fixa nada com `volta-em`
    passada (cabeçalho da pasta `f10a-prazo-cli` do aceite) e os casos com
    `volta-em` futura passam. Está em `crates/core/src/doctor.rs`, no bloco
    6, com `meta::is_postponed`.
56. **As mensagens dos dois kinds novos** (o aceite só fixa que não são
    vazias): `prazo "X" não é uma data AAAA-MM-DD — não conta dias`, na forma
    do `volta-em-invalido`, e `prazo AAAA-MM-DD vem antes da volta-em
    AAAA-MM-DD — a task volta à tela já vencida`, com as datas sem aspas
    (são válidas). **`set --bloqueada-por` segue recusado** (saída 2, com
    mensagem só dele): é da fatia 9a, que corre em paralelo e mexe no mesmo
    trecho de `crates/freitask/src/cli.rs`; aqui sai do stub só o `--prazo`,
    para o merge ficar pequeno.
57. **Com `--volta-em` e `--prazo` inválidos juntos, a `volta-em` é a
    acusada**: `validar_set` valida a `volta-em` e depois o `prazo`, e a
    primeira recusa vence. O aceite não fixa qual das duas.
58. **A I11 como propriedade usa o `gerador` no `core`**
    (`crates/core/Cargo.toml` ganha `gerador` em `dev-dependencies`; ele não
    depende de nada). `prazo_nao_muda_ordem_conjunto_hidden_nem_painel`
    (`crates/core/tests/propriedades.rs`) põe `prazo:` (vencido, futuro, de
    hoje, inválido, vazio) em subconjuntos das tasks de vaults sintéticos e
    compara, pelo `index` e o `board`, as entradas (menos o `prazo`), a
    ordem e o `hidden` por projeto e os bytes do painel. O `list` da CLI
    usa essas mesmas funções, então a propriedade não sobe o binário.

## Fatia 10b (prazo, TUI)

Entradas `f10b.N`, pelo mesmo motivo das `f7.N` (a 9b corre em paralelo).

f10b.1. **A tecla `p` abre um prompt com o prazo como está escrito** no
    frontmatter, mesmo inválido, para consertar ali, com o título ` Prazo
    (AAAA-MM-DD, vazio limpa) `. `Enter` grava pelo mesmo caminho da CLI
    (`escrita::set` com `PedidoSet { prazo }`, o texto aparado); vazio limpa,
    então o prompt aceita vazio, como o da descrição. Igual ao que está
    escrito (sem prazo e vazio também) não grava nada, como `t`, `i` e `r`.
    A recusa do motor (data inválida, saída 2 na CLI) vai para a barra em
    vermelho com a mensagem da CLI, e o prompt volta com o que foi digitado.
    No sucesso a barra diz `prazo: AAAA-MM-DD` ou `prazo removido`. Sem task
    selecionada, `nenhuma task selecionada`, como as outras teclas de task. A
    task arquivada recebe o que a CLI faria; o aceite não fixa esse caso.
f10b.2. **Na linha da task, `prazo DD/MM` vem depois do id e da `volta`, se
    houver, e antes do título**, separado por dois espaços como a `volta`
    (§10.2: "no mesmo lugar em que a adiada mostra `volta`"). Amarelo
    enquanto `dias_para_o_prazo >= 0`, o que inclui o próprio dia; vermelho
    quando é negativo. Só aparece em task ativa com prazo válido. A arquivada
    não mostra, como não mostra a `volta`: um prazo vencido de uma task feita
    em vermelho seria ruído. O prazo inválido também não aparece, porque não
    há dia para mostrar; o `doctor` acusa `prazo-invalido` e o `p` o mostra
    para consertar. O cabeçalho do preview não ganha o prazo (a `volta em`
    está lá porque a adiada some da lista sem `S`; a task com prazo nunca
    some, e a linha dela já o mostra), e o frontmatter cru segue no
    conteúdo do arquivo. Os snapshots da §3.5 ("task com prazo e com prazo
    vencido") e o do prompt do `p` nascem por `scripts/snapshots-novos.sh`
    (f7.9). O ano não aparece, nem num prazo de outro ano
    (§10.2 fixa `DD/MM`; `Date::dia_mes`).
f10b.3. **`Resumo` ganha `prazo` e `dias_para_o_prazo`**, os mesmos do
    JSON, e `linhas::linha` passa a serializar os do `Resumo` (um lugar só,
    f7.6). A tela só escolhe a cor e deixa de fora a arquivada e o prazo
    inválido.
f10b.4. **A ajuda ganha a linha `p` ("definir / limpar o prazo") logo
    depois do `i`**; a dica da barra não muda (o aceite da 7 a confere por
    partes e deixaria o `p` entrar; a §10.2 não pede, e mexer nela é mais um
    ponto de conflito com a 9b). A ajuda passa a 22 linhas de conteúdo, 24
    com a moldura, que cabem em 100×30. Os dois `.snap` da ajuda (`ajuda_100x30` e
    `ajuda_60x15`) mudam, e por isso passam pela reavaliação (§4, camada 1).
    O aceite da 7 confere a ajuda linha a linha, por `contains`, e não muda.
f10b.5. **Reavaliação pedida: os snapshots `ajuda_60x15` e `ajuda_100x30`
    (`crates/freitask/src/tui/snapshots/`, teste
    `a_ajuda_cabe_inteira_e_lista_toda_linha_da_tabela` em `tui/tela.rs`).**
    Com a linha do `p` (f10b.4), o `make test` falha no `ajuda_60x15`, e o
    diff é só a linha nova `p  definir / limpar o prazo`, entre `i` e `r`.
    Em 15 linhas a moldura corta a ajuda, então `a` desce para a última
    linha visível e `A` sai da janela. O `ajuda_100x30` não chega a ser
    comparado, porque o insta para no primeiro; ali a moldura ganha uma
    linha, que ainda cabe. O `scripts/snapshots-novos.sh` recusou o `.snap`
    que mudou, como manda a f7.9. As asserções semânticas do mesmo teste
    (altura da moldura igual a `ATALHOS.len()`, cada linha inteira) passam
    sem mudar. Pedido: apagar os dois `.snap` da ajuda e deixar que nasçam
    de novo pelo script, sem mudar o teste. Um subagente novo reavalia o
    pedido contra a spec.
f10b.6. **Reavaliação pedida no merge da 10b na `reescrever-o-freitask`
    (que já tem a 9b): de novo os `.snap` `ajuda_60x15` e `ajuda_100x30`.**
    No conflito dos dois `.snap`, o merge ficou com os da branch integrada,
    que já têm o `b` (reavaliados na f9b.3); não houve edição à mão. Com a
    tabela unida, a ajuda tem as linhas `p` (depois do `i`) e `b` (depois do
    `r`). O `make test` falha só no `ajuda_60x15`: entra `p  definir /
    limpar o prazo` entre `i` e `r`, e `a` sai da janela de 15 linhas. Os
    outros 1217 testes do workspace e o aceite inteiro (808) passam. O
    `ajuda_100x30` não é comparado, porque o insta para no primeiro.
    Pedido: apagar os dois e deixar que nasçam de novo pelo script, sem
    mudar o teste. Um subagente novo reavalia o pedido.

## Fatia 9a (dependências, CLI)

59. **I10 roda no crate `vault`** (`tests/dependencias.rs`), como I1, I2,
    I3 e I5 (decisões 36 e 47), sobre vaults do gerador com
    `dependencias: true`. O oráculo é do teste: lê a linha `bloqueada-por`
    do texto cru e faz alcançabilidade sobre os ids ativos, sem
    `deps::ciclo`. Conferido que cada uma das quatro propriedades falha com
    uma sabotagem que a ataca (ciclo nunca achado, validação sem ciclo,
    rename sem arrastar, `bloqueia` com arquivadas, doctor sem pendurada,
    doctor com um ciclo só). O id como nó (entrada 60) só tem teste
    unitário: nenhum vault do gerador tem ciclo que dependa da segunda
    cópia de um id.
60. **No grafo, o nó é o id.** Com o mesmo id em dois projetos, as arestas de
    todas as entradas ativas com esse id contam (`deps::ciclo`); antes só a
    primeira. A lista cita o id e não diz qual das cópias quer, e o
    `bloqueada` já tratava o id assim. A busca marca os nós visitados (com o
    alvo fixo, um nó explorado sem chegar a ele não chega por outro
    caminho): é o DFS linear que a §10.1 supõe, e não a enumeração de
    caminhos simples, exponencial num grafo denso, que o `doctor` rodaria
    para cada task ativa.
61. **`set --bloqueada-por` valida depois das flags de hoje e de achar a
    task.** As recusas de uso (fase, título, data) saem 2 antes; a lista
    pede o índice, então se valida em `escrita::set` com
    `deps::validar_bloqueada_por`, e o `validar_set` mantém a assinatura
    (a 10a mexe nela). Ordem por id: a própria task, inexistente, ambíguo
    (ativa e arquivada com o mesmo id contam como dois, como no
    `find_task`); depois o ciclo, com a lista nova no lugar da do alvo.
    Repetidos e vazios saem da lista; `""` sempre é aceito, inclusive numa
    task em ciclo (é como se corta a aresta que o `doctor` acusa). O texto
    "nada a mudar: …" e o usage não ganham a flag: os dois são comparados
    byte a byte com o oráculo.
62. **O `rename` troca o id em toda lista `bloqueada-por` de ARQUIVO DE
    TASK do vault**, ativa ou arquivada, de qualquer projeto, inclusive na
    própria task, e só o elemento igual ao id (`a-2` não é `a`). Nota que
    não é task fica como está: a chave só tem sentido em task. Arquivo com
    wikilink e lista recebe uma escrita só (duas falhariam o CAS). Cada id
    trocado conta como referência no aviso de stderr. Com o id antigo
    repetido em outro projeto, todas as listas mudam: a §10.1 diz "todas",
    e o `id-duplicado` já acusa a ambiguidade. Quem espera dentro de um
    projeto encerrado fica como está: `projects/_encerrados/<p>/tasks/…`
    não é caminho de task (`path::split_task_path`), como fica fora do
    índice; ao reabrir, o `doctor` acusa a `dependencia-pendurada`.
63. **Os dois kinds do `doctor` são o passo 8**, depois do `link-pendurado`
    e antes dos temporários, só sobre as ativas, nunca reparados.
    `dependencia-pendurada`: um achado por id distinto que não existe entre
    ativas e arquivadas, no caminho da task que espera.
    `dependencia-ciclica`: um achado por ciclo (`deps::ciclos`, um por
    conjunto de tasks), no caminho da primeira task do ciclo, com o caminho
    `a → b → a` na mensagem.

## Fatia 7

As entradas desta fatia se numeram `f7.N`: as fatias da onda 1 correm em
worktrees paralelas (decisão 54), e um número corrido colidiria no merge.

f7.1. **O aceite da TUI fala com um contrato mínimo em processo,
    `freitask::tui::Sessao`, e com o binário num PTY.** A §3.5 descreve os
    testes do implementador (`update`, `view`, propriedades, snapshots) e a
    decisão 54 supõe que o aceite da TUI chama a TUI em processo; mas quem
    escreve o aceite não vê a implementação, e congelar `State`, `Evento` e
    `enum Comando` com os campos prenderia o desenho interno antes de ele
    existir. O contrato fica em três funções e um enum
    (`crates/freitask/src/tui.rs`): `Sessao::abrir(home, hoje)` abre como a
    TUI abre (`rebuild`, depois a leitura); `tecla(KeyEvent) -> Pedido`
    atualiza o estado e grava no vault o que a tecla manda; `tela(largura,
    altura) -> Buffer` desenha; `Pedido` é `Nada`, `Sair` ou
    `Abrir(PathBuf)`, o que precisa do terminal. O aceite afirma o que a
    pessoa vê (a grade, com estilo) e o que o vault guarda, não a forma
    interna do estado; `update` e `Comando` ficam livres e são testados pela
    §3.5 no `make test`. O que só o binário prova (o terminal volta do modo
    raw, `$NVIM`, `$EDITOR` e o `rebuild` na volta) vai num PTY com
    `portable-pty` e `vt100`. O pacote `freitask` ganhou um alvo `[lib]`, e o
    `aceite` ganhou as dependências `freitask`, `ratatui`, `portable-pty` e
    `vt100` (`scripts/gerar-cargo-aceite.sh` e `scripts/rascunho.sh`); no
    merge, o `Cargo.toml` do aceite se regera pelo script, como a decisão 54
    já manda. Quem escreve o aceite lê também `tui/src/`, a TUI de hoje: ela
    é o oráculo da paridade (§1.7) e não há diferencial para a tela.

f7.2. **Os comandos que escrevem passam a receber o vault e o lock num
    `Contexto` e a devolver um `Resultado`; a CLI só imprime.** A TUI da
    spec (§1.7) não chama subprocesso, então `new`, `new-project`, `set`,
    `delete`, `rebuild`, `archive`, `unarchive`, `rename`, `move`, `encerrar`
    e `reabrir` não podiam seguir imprimindo, devolvendo `ExitCode` e lendo
    `HOME`. Forma: `escrita.rs`, `deslocar.rs`, `linhas.rs` e o novo
    `saida.rs` saíram do binário para o `[lib]` (continuam no mesmo diretório;
    `cli.rs`, `doctor.rs` e `usage.rs` ficam no binário). Cada comando é
    `fn(&Contexto, …) -> Resultado`, com `Contexto { vault, trava, hoje }` e
    `Resultado = Result<Saida, Falha>`: `Saida` é a linha de stdout mais os
    avisos que foram a stderr no caminho; `Falha` é tudo que foi a stderr,
    em ordem, sem o `freitask: `, mais o código de saída. Um `Corrida`
    acumula o stderr enquanto o comando roda (o aviso de `status.json`
    quebrado, o aviso de referências reescritas, a primeira linha de uma
    recusa de `archive`), para a ordem das linhas ser a de sempre. O
    embrulho da CLI (`cli.rs`, `escrevendo` e `imprimir`) resolve o lock e o
    vault do ambiente, chama o comando e imprime o prefixo, os avisos, a
    linha e o código: a saída dos subcomandos não muda, e o aceite das
    fatias 0 a 6 é o que prova. A TUI chama as mesmas funções com o vault de
    `<home>/ObsidianVault` e o lock de `saida::caminho_da_trava(Some(home))`;
    a barra mostra `Falha::para_a_barra`, as linhas aparadas e juntas
    com ` · `, como o `engine.rs` de hoje fazia com o stderr da CLI (uma
    recusa de `archive` mostra então o motivo e "operação não concluída (veja
    as mensagens acima)", como hoje). `Vault::travar` saiu do `vault` (só a
    CLI o usava; o caminho do lock agora vem de `saida::caminho_da_trava`,
    com a mesma mensagem sem `XDG_RUNTIME_DIR` nem `HOME`). `kebab` virou
    `escrita::kebab`, e é o que a TUI chama para sugerir o id. O `doctor`
    fica no binário, com os seus embrulhos em `cli.rs`. Para o merge com as
    fatias 9a e 10a: elas tocam o braço `Set` de `cli.rs` e `escrita::set`,
    e vão conflitar com esta forma; a resolução é levar a mudança delas para
    a função que recebe o `Contexto`.
    Uma ordem mudou: a CLI resolve o vault (`HOME`) antes de esperar o
    lock. Sem `HOME`, com `XDG_RUNTIME_DIR` definido e o lock ocupado, saía
    3 depois da espera e agora sai 2 na hora; o caso não aparece em nenhum
    cenário do diferencial.
f7.3. **A `Sessao` que não abre sai 1; sem `HOME` num terminal, 2.** `Sessao::
    abrir` só falha com `hoje` inválido ou sem lugar para o lock, e o
    primeiro caso a CLI já recusou antes (saída 2, `FREITASK_TODAY` inválida,
    §2.1). O que sobra é "a TUI não conseguiu abrir", como o `freitask-tui:`
    de hoje (saída 1), com a mensagem em stderr no formato `freitask: …`.
    Terminal que falha (`ratatui::try_init`, também na volta do editor, ou a
    leitura de evento) também sai 1, e o terminal é devolvido (`ratatui::restore`) nos
    dois caminhos. `HOME` não definido é erro de uso, 2, como em `current` e
    nos outros comandos. Fora de terminal segue o usage com saída 2 (decisão
    49).
f7.4. **`update` devolve `Comando`s e os resultados voltam como `Evento`s.**
    `update(State, Evento) -> (State, Vec<Comando>)`. Um `Comando` é o que o
    laço executa contra o vault: `Executar` (a `Escrita` que a CLI recebe,
    montada como o `app.rs` montava os argumentos, mais o que selecionar
    depois e a mensagem de sucesso), `Reler`, `SugerirId`, `LerPreview`,
    `AbrirCurrent`, `Abrir` e `Sair`. O executor (`Sessao`) alimenta o
    `update` com o resultado: `Feito` (que mostra o ok e pede `Reler`),
    `Falhou` (que devolve o modal preenchido, se havia um em voo, e mostra o
    erro), `Dados`, `IdSugerido` e `PreviewLido`, até a fila esvaziar; só o
    que sai do processo (`Sair`, `Abrir`) vira `Pedido`. A leitura do
    preview é um `Comando` que o próprio `update` pede quando a seleção
    muda, uma vez por seleção; `Dados` esquece o preview, então ele é lido
    de novo depois de toda releitura e de toda escrita. `Resize` é um
    evento sem efeito no estado (a tela não depende do tamanho; o laço
    redesenha a cada passo), e existe para o laço e a propriedade da §3.5
    o tratarem como qualquer outro. `R` mostra "relido" no mesmo `update` em
    que pede `Reler`, porque a leitura não falha (o `Dados::ler` devolve
    vazio onde o vault não tem nada, como o `list`).
f7.5. **Uma tabela só (`ATALHOS`) para a ajuda e para o despacho do modo
    normal.** Cada linha traz o rótulo da ajuda, a descrição e as teclas com
    o gesto de cada uma; a ajuda desenha as linhas e o `update` acha o gesto
    pela mesma tabela. O teste `toda_tecla_da_ajuda_tem_handler` afirma as
    duas direções: a tecla listada tem o gesto da tabela e o rótulo a cita; e
    a tecla que a tabela não lista (ASCII imprimível, Ctrl-letra e as
    especiais da crossterm) não muda o estado nem pede nada. Consequência:
    o que o `app.rs` tratava sem listar entrou na ajuda, que ganhou `Home/End`
    no rótulo de `g/G`, uma linha para `Esc` ("limpar o filtro e o aviso") e
    uma para `?`; nenhum texto que o aceite fixa mudou, e a ajuda continua
    cabendo em 100×30 (23 linhas). `b` e `p` das fatias 9b e 10b entram
    depois, como linhas novas da tabela.
f7.6. **O que a TUI mostra sai dos tipos do `core`, não de JSON.** `linhas.rs`
    ganhou `Resumo` (os campos da task que o `list --json` e a TUI usam,
    calculados num lugar só; `linha` o serializa) e `projetos` (o `active` do
    `projects --json`). A TUI guarda o `Vocab` do `core`: as cores e os
    ícones vêm de `Vocab::meta`, e as fases que o `s` oferece são as que o
    `core` aceitaria num `set` (`task::check_status_change`, o que recusa
    `done` e o sentinela 0), em vez do filtro `callout != "done"` da TUI
    de hoje; o menu de arquivar vem de `config::ARCHIVED_TYPES` e
    `archived_label`. Única diferença visível: uma task cujo número de fase
    o vocabulário não tem mostra o ícone do sentinela, em vermelho, no lugar
    de `?`. Nenhuma regra de task mora na TUI.
f7.7. **`Sessao::abrir` e o laço.** Ao abrir, a sessão toma o lock para o
    `rebuild` (é o mesmo `rebuild` da CLI, que o toma), lê o vault e, se o
    `rebuild` falhou, deixa `rebuild falhou: <motivo>` na barra, em vermelho.
    A leitura do `Dados` vem depois do `rebuild`, como a spec manda. O
    `$NVIM` e o `$VISUAL`/`$EDITOR` seguem o `main.rs` de hoje (a expressão
    `luaeval` e os testes foram portados); na volta do editor a sessão
    regenera o painel (ignorando a falha, como hoje) e relê
    (`Sessao::voltou_do_editor`). O laço ignora o evento de tecla que não é
    `Press`. A sessão não lê `HOME`; o lock lê só o `XDG_RUNTIME_DIR` do
    ambiente, e os testes em processo o compartilham com os outros testes
    do mesmo binário (o lock é curto e o `flock` serializa entre
    descritores do mesmo processo).
f7.8. **Os testes da §3.5 no `make test`.** Camada 1: os 21
    testes do `app.rs`, portados, e 16 novos (o `Comando` como fronteira, o
    preview, os resultados que voltam como evento). Camada 2: duas
    propriedades com `proptest` (sequências de teclas, `Resize` de 20×5 a
    200×60, `Falhou`, `IdSugerido` e `Dados` sobre dados gerados: sem
    pânico, índices dentro da lista, modal coerente e dois `Esc` voltam ao
    modo normal; e o desenho em qualquer tamanho e modo). Camada 3: um teste
    de `view` por tela em `TestBackend` (100×30 e 60×15, mais os tamanhos
    estreitos), com asserções sobre a grade; cada tela tem a sua função
    `tela_*` que devolve o `Buffer` e tira o snapshot dela (f7.9). A camada
    4 é o `pty.rs` do aceite. Ficam fora, para as fatias 9b e 10b, a tela da
    task bloqueada, a do prazo e as teclas `b` e `p`.
f7.9. **Os `.snap` nascem por `scripts/snapshots-novos.sh`, que só cria o
    que falta.** Decisão do dono (10/11/2026). A §3.5 manda o implementador
    criar os `.snap` uma vez, mas todas as portas do insta estão fechadas
    pela trava: o `make` exporta `CI=true` e `INSTA_UPDATE=no` (snapshot que
    falta só falha), o `settings.json` nega `Write` em `**/snapshots/**` e o
    hook nega `INSTA_UPDATE=`, `insta accept` e `--accept`. Para a trava, o
    primeiro `.snap` e o `.snap` reaceito depois de uma regressão são o
    mesmo gesto. O script roda o `cargo test` sem `CI` e sem as variáveis do
    insta, renomeia cada `.snap.new` que não tem `.snap` ao lado e recusa
    (apaga e sai 1) o que tem: snapshot que mudou continua falhando no `make
    test` e só muda por reavaliação (§4, camada 1). Repete até uma rodada
    não criar nada, porque o insta para no primeiro snapshot que falta de
    cada teste. Cada tela tira dois, em 100×30 e 60×15 (`foto` em
    `tui/tela.rs`); são 24, lidos um a um antes do commit.

## Depois do merge da 7

64. **Reavaliação pedida: a propriedade `rename_ida_e_volta_devolve_os_links`
    (I5) gera um caso que nenhuma implementação cumpre.** O `make
    test-longo` (4096 casos) do merge da 7 falhou nela
    (`crates/core/tests/propriedades.rs`) com `a = "b"`, `b = "a"`,
    `alias = Some("a ")`; o `crates/core` do merge é o mesmo de `16ac907`.
    O `rewrite_link` (`crates/core/src/links.rs`) troca o alias quando
    `trim(alias) == old.id`, como o oráculo (`lua/freitask/links.lua`, "o
    alias ERA o id antigo, caso em que ele acompanha o rename"). Na ida
    (b→a), `[[projects/0/tasks/b|a ]]` vira `[[projects/0/tasks/a|a ]]` e o
    alias fica; na volta (a→b), o alias agora é o id antigo e vira `b`. Um
    alias igual ao nome de destino, depois da ida, não se distingue de um
    que acompanha o nome; o espaço não importa (`alias = "a"` falha igual).
    Pedido: o gerador da propriedade descarta o alias cujo `trim` é o id de
    destino (`prop_assume!`), e a I5 da spec passa a valer exceto nesse
    caso. Decisão do dono (10/11/2026) entre isso e mudar a regra do alias,
    que hoje é a do oráculo. Um subagente novo reavalia o pedido contra a
    spec.

## Fatia 9b (dependências, TUI)

Numeradas `f9b.N`, como as da 7: a 10b corre em paralelo (decisão 54).

f9b.1. **A tecla `b` é um prompt como o `t`, o `i` e o `r`, sobre o mesmo
    contrato da 7.** O aceite fala com a `Sessao` (`abrir`, `tecla`, `tela`;
    f7.1) e com o vault em disco; nada de contrato novo. A §10.1 diz só "um
    prompt com a lista atual"; o resto decidido aqui, pelo que as teclas de
    task da 7 já fazem:
    - age sobre a task selecionada, com o foco em qualquer painel; sem task,
      a barra diz `nenhuma task selecionada`, em vermelho;
    - o prompt tem a moldura ` Bloqueada por (ids separados por vírgula;
      vazio limpa) ` e vem preenchido com a lista como está no frontmatter,
      os ids juntados por `, ` (vazio se a task não tem a chave);
    - `Enter` grava por `escrita::set` com `--bloqueada-por` igual ao texto
      digitado, aparado. O motor separa por vírgula e tira repetidos e
      vazios (decisão 61); a TUI não reinterpreta a lista. Vazio é aceito e
      limpa. Texto igual ao que veio preenchido não grava nada e fecha o
      prompt, como `t`, `i` e `r` com o valor de antes;
    - sucesso: `bloqueada-por atualizada`, em verde, e a mesma task segue
      selecionada; recusa do motor (id inexistente, ambíguo, a própria task,
      ciclo com o caminho `a → b → a`): a barra mostra, em vermelho, a
      mensagem que a CLI imprime em stderr sem o `freitask: `, o vault não
      muda e o prompt volta com o que foi digitado (f7.4);
    - `Esc` cancela sem gravar; `C-u` limpa o campo, como nos outros prompts;
    - na ajuda, a linha `b` → `editar a lista bloqueada-por`, logo depois da
      do `r`. A dica da barra de baixo não muda: ela está nos 24 `.snap` da
      7, e a ajuda já lista a tecla.
f9b.2. **A marca é `⛔ ` (o emoji e um espaço) colada antes do id, na linha
    da task, quando o `bloqueada` do `list --json` dela é verdadeiro.** Um
    cálculo só (§10.1, a lição do Backlog.md #986): o `Resumo`
    (`crates/freitask/src/linhas.rs`) ganha `bloqueada_por`, `bloqueada` e
    `bloqueia`, de `deps::dependencias`, e a `linha` do JSON passa a
    serializá-los do `Resumo`; a TUI lê o mesmo campo. Por isso a arquivada
    (com `A`) que lista uma bloqueadora ativa também leva a marca: é o que o
    JSON diz dela. Sem coluna fixa (a prioridade tem a sua, `! `): uma
    coluna a mais em toda linha mudaria os 24 `.snap` da 7, e a marca é
    rara. Ela fica depois do ícone da fase e do `[tipo] ` da arquivada,
    imediatamente antes do id; o prazo da 10b vai depois do id, como o
    `volta`. Nada muda no preview nem no `CURRENT.md` (§10.1).
f9b.3. **Reavaliação pedida: os `.snap` da ajuda (`ajuda_60x15` e
    `ajuda_100x30`, em `crates/freitask/src/tui/snapshots/`) mudam com a
    linha do `b`.** O teste `a_ajuda_cabe_inteira_e_lista_toda_linha_da_tabela`
    (`tui/tela.rs`) falha no `make test` no primeiro deles; o insta para ali,
    e o segundo muda pelo mesmo motivo (a moldura tem `ATALHOS.len() + 2`
    linhas). Em 60×15 a ajuda é cortada embaixo: a linha `b  editar a lista
    bloqueada-por` entra depois da do `r` e a do `A` sai da tela; em 100×30
    a moldura ganha uma linha e todas as do `a` em diante descem uma. É a
    consequência que a f7.5 previu ("`b` e `p` das fatias 9b e 10b entram
    depois, como linhas novas da tabela") e o texto de f9b.1. Nenhum teste
    congelado da 7 falha: o `AJUDA` de `telas.rs` confere linha a linha. As
    asserções semânticas do teste (a ajuda cabe em 100×30, cada linha da
    tabela inteira) seguem passando. Pedido: apagar os dois `.snap` e deixar
    o `scripts/snapshots-novos.sh` criá-los de novo, sem mudar o teste. A
    10b vai pedir o mesmo para a linha do `p`; no merge, o `.snap` da ajuda
    é o de quem entrar por último, regerado do mesmo jeito. Um subagente
    novo reavalia o pedido contra a spec.

## Fatia 8

65. **A mutação da fatia 8 saiu em duas partes, sobre o mesmo commit
    (`85785be`), e as duas juntas são o `make mutantes` completo.** A
    primeira rodada, dentro do `make portoes`, foi interrompida por falta de
    memória da máquina (quatro cópias do workspace compilando o aceite com
    o jobserver em 20 processos) depois de 851 dos 1505 mutantes: 763
    `caught`, 88 `unviable`, 0 `missed`, 0 `timeout`. A segunda, `make
    mutantes MUTANTS_ARGS="--iterate --jobserver-tasks 6"`, pulou esses 851
    e testou os 654 restantes: 616 `caught`, 38 `unviable`, 0 `missed`, 0
    `timeout`. Total: 1379 `caught`, 126 `unviable`, 0 `missed` (core 0,
    resto 0). Por isso o `PORTOES.md` da fatia, gerado depois com
    `PORTOES_SEM_MUTANTES=1`, traz "mutantes: pulado" na tabela e só a
    segunda parte na seção "Mutação". Os demais portões dele (check, test,
    hash, aceite, diff com 0 fora da lista, catraca) rodaram inteiros.
    `make test-longo` verde no mesmo commit. Auditor em contexto limpo
    sobre `crates/*/src` desde `3528861`: limpo. Fora do pedido, a
    divergência entre a §1 da spec e o código (efeitos do plano, `Comando`
    da TUI, módulos do binário) foi descrita em `docs/freitask-internals.md`
    pelo código, e fica para o relatório da 11.

## Depois da fatia 8: a trava de Bash

66. **A trava de Bash (`scripts/trava-bash.sh`) não fecha glob nem caminho
    resolvido, e ganha uma exceção para chamada única de `freitask`.** O
    hook casa texto na linha de comando. Medido: glob (`tests/ac*e/…`),
    aspas, barra invertida, variável, `tests//aceite`, `cd tests` seguido de
    caminho curto, `sed --in-place`, `perl -pi`, `find -exec` e `git
    checkout HEAD -- tests/ac*e` passam e escrevem de fato no aceite
    congelado, e `contagem.baseline` e `mutantes.baseline` ficam fora do hash
    da camada 2. A dor medida foi uma só, em leitura, sem escrita (task
    `trava-de-teste-pega-glob`), então o limite fica registrado, não
    fechado: fechar o caminho resolvido pede interpretar o shell, e quem
    cobre o resto são as camadas 2 e 5. A correção de código é só o falso
    positivo: o hook negava `freitask new` e `freitask set` com `tests/aceite`
    no título ou na descrição, que só escrevem no vault. Chamada única de
    `freitask` (a linha inteira, sem `;`, `&`, `|`, `<`, `>`, `$`, crase nem
    quebra de linha) pula só esse padrão; os demais continuam valendo. Os
    casos medidos estão afirmados em `crates/freitask/tests/trava_bash.rs`
    (fora de `tests/aceite/`, que não se toca). O texto da regra está na §4,
    item 3, da spec.

## Fatia 11

67. **A exclusão de `crates/freitask/src/tui/loop.rs` em
    `.cargo/mutants.toml` sai, e o laço do terminal segue mutado.** O
    arquivo nunca existiu (`git log --all`): o laço nasceu como `laco.rs`
    (`4bcfb9a`), e o glob não casava nada. O comentário justificava uma
    exclusão que não acontecia. Medido na rodada da fatia 8 (entrada 65,
    `target/mutants/mutants.out.old/caught.txt`): os 18 mutantes de
    `laco.rs` saíram `caught`, nenhum `missed`. Trocar o glob para
    `laco.rs` tiraria da mutação um arquivo que os testes já cobrem; por
    isso a linha e o comentário saem, e o arquivo ganha uma linha dizendo
    que o laço é mutado.
68. **Triagem do `/code-review high` sobre a branch (contra `main`, que é
    a tag `oraculo-lua`).** Dez achados, cada um medido antes de decidir.
    Entram, por serem regressão de paridade ou trava frouxa:
    - **A TUI fixava o dia na abertura** (`Sessao` guardava `hoje`): aberta
      antes da meia-noite, regenerava o `CURRENT.md` com a data de ontem. A
      TUI antiga chamava a CLI a cada ação e lia o dia a cada vez. A
      `Sessao::abrir(home, hoje)` do aceite segue com dia fixo; a TUI de
      verdade passa um relógio, lido a cada comando.
    - **A gravação perdia o modo do arquivo** (temporário criado pelo umask,
      depois `rename`). Medido em 11/11: 48 tasks e 58 notas com link para
      task em `0600` no vault real; o `writefile` do oráculo trunca no lugar
      e preserva o modo, e o Syncthing sincroniza permissão. O temporário
      passa a herdar as permissões do destino. Symlink fica fora: não há
      nenhum no vault.
    - **`cli.rs`**: quatro subcomandos de leitura repetiam o que
      `cli::vault()` e `cli::vocab()` já fazem; passam a chamá-los.
    - **`docs/agents/aceite.md`** descrevia o que `make congelar` e
      `scripts/rascunho.sh` fazem; vira ponteiro (regra de contrato do dono).

    Ficam registrados, sem mudança, por não terem dor medida ou por serem
    paridade com o oráculo:
    - `rename x 'y '` valida o id aparado e grava `y .md`. O oráculo faz o
      mesmo (medido em HOME temporário, os dois saem 0 com `y .md`); mudar
      é divergência nova, e nenhum caso aconteceu.
    - `bloqueada-por` em lista YAML de bloco (`- a` em linhas), como o
      editor de Propriedades do Obsidian grava, é lido como lista vazia, sem
      achado do `doctor`. A §10.1 decide lista em uma linha, e nenhuma task
      do vault tem a chave. Vai para o relatório como candidata a task.
    - Caminho do vault por symlink resolvido (`rel_de` compara texto):
      `~/ObsidianVault` não é symlink no notebook.
    - `encerrar` de um projeto cujas tasks arquivadas são bloqueadoras de
      tasks de outro projeto: depois do `encerrar`, a dependência fica
      pendurada (`_encerrados/` está fora do índice). A §10.1 não trata o
      caso, e nenhuma task tem `bloqueada-por`.
    - `voltou_do_editor` ignora a falha do `rebuild`: a TUI antiga fazia o
      mesmo (`tui/src/main.rs`, `let _ = engine.run(&["rebuild"])`).
    - `set --bloqueada-por` numa task fora do índice (projeto com nome
      começando por `.` ou task por symlink) diz "não é um arquivo de texto
      UTF-8", mensagem errada para a causa; nenhum dos dois casos existe no
      vault.
69. **Triagem do auditor em contexto limpo sobre `oraculo-lua..a977b4a`.**
    Veredito: sem special-casing em `crates/*/src`, sem afrouxamento do
    aceite nem de `.snap` sem reavaliação registrada. Entram:
    - `make test-longo` saía 0 com erro de compilação (o código do `cargo`
      se perdia no `| grep … || true`); passa a sair com o código do cargo.
      A evidência "test-longo verde" da entrada 65 vale para testes que
      rodaram, não para o caso de build quebrado, que não aconteceu (o
      `make test` do mesmo `PORTOES.md` compilou).
    - A catraca aceitava `#[ignore]`/`#[should_panic]` se o CAMINHO do
      arquivo aparecesse no log (dez arquivos com teste já aparecem); passa
      a exigir o NOME do teste. Não há nenhum dos dois atributos no repo.
    - O comentário de `.cargo/mutants.toml` apontava a catraca da mutação
      para `scripts/catraca.sh`; quem confere é `scripts/mutantes.sh`.

    Ficam para o dono, porque mexem em `divergencias.toml` ou no harness do
    diferencial, e só mudam pela mão dele depois de reavaliação (§4.1):
    a D1 e a D4 aceitam `bytes diferentes` de qualquer arquivo de task nos
    cenários delas, sem saber a causa; o `resumo_diff` só reporta a primeira
    linha diferente de cada fluxo por passo; a alternativa `^A=\d+ B=3$` da
    D10 vale em todo cenário e só cobriria regressão (0 ocorrências no
    último relatório). Registrados sem mudança: a catraca conta `assert` em
    comentário; as propriedades I3 e I10 (`crates/vault/tests/doctor.rs`,
    `dependencias.rs`) fixam 64 casos e ficam fora dos 4096 do
    `test-longo`, como a §3.2 admite para o que toca disco.
70. **A mutação nunca mediu nada até aqui: todo mutante saía `caught` por
    um teste que falhava sempre.** Achado no `make portoes` da fatia 11,
    quando o baseline do cargo-mutants passou a incluir o pacote
    `freitask` e falhou em `crates/freitask/tests/trava_bash.rs` com
    `Permission denied`. O mecanismo (`cargo-mutants-27.1.0/src/copy_tree.rs`,
    `copy_file`): em btrfs a cópia de trabalho é feita por reflink, que cria
    o arquivo com o modo padrão; os scripts do repo perdem o bit de execução
    na cópia. Os testes que executam `scripts/trava-bash.sh` e
    `scripts/hash-aceite.sh` diretamente, inclusive os do aceite da f0,
    falham na cópia contra qualquer mutante. Medido nos logs da segunda
    parte da fatia 8 (`target/mutants/mutants.out.old/log/`): os 616 logs de
    mutante têm `Permission denied (os error 13)`, com `trava_bash_*` e
    `hash_aceite_conferir_sai_0` em `FAILED`. O baseline daquela rodada
    testava só `freitask-core` e `freitask-vault` (o aceite entra só nas
    rodadas por mutante), por isso nada acusou. O "0 missed" da entrada 65,
    e o das fatias anteriores, que rodavam com o mesmo `test_package`, não
    vale.
    Mudanças: o `make mutantes` marca `target/tmp` como NOCOW (`chattr +C`),
    o que faz o reflink falhar e o cargo-mutants cair na cópia comum, que
    preserva o modo (medido: `reflink_used=false` e os scripts com `rwx` na
    cópia); o `scripts/mutantes.sh --conferir` falha se algum log de mutante
    tiver `Permission denied (os error 13)`; e
    `crates/freitask/tests/trava_bash.rs`, que não é congelado, chama o
    script por `bash`, sem depender do bit. O aceite da f0 também executa o
    script direto e fica como está: com a cópia certa, ele passa. A
    mutação completa é refeita na fatia 11 com a cópia certa, e o número
    dela é o primeiro que vale.
71. **Os 6 sobreviventes do core morrem por teste, e o `frontmatter_date`
    deixa de dar panic.** A mutação com a cópia certa (entrada 70) deixou
    6 `missed` em `crates/core`. Nenhum é equivalente. Os testes ficam nos
    `mod tests` de `date.rs` e `board.rs`, e cada mutante foi aplicado à
    mão, com o teste falhando com ele e passando sem ele. Dois pontos não
    óbvios:
    - O cargo-mutants troca o texto do operador, e a precedência muda
      junto. Em `Date::parse`, `A || B || C` com o segundo `||` trocado
      vira `A || (B && C)`, que só rejeita com os dois separadores
      errados. Por isso `"2026-12-01x"`, que já estava no teste, não o
      matava; `"2026-12/01"` e `"2026/12-01"` matam.
    - O ramo negativo da era em `dias_civis` (`y - 399`) só roda no ano
      0000 em janeiro e fevereiro (`y = -1`). `parse` aceita o ano 0000,
      então o teste fixa `dias_civis` dele.

    Lendo `frontmatter_date` para o mutante da linha 73, apareceu um panic:
    `&v[..10]` fatiava em byte, e `date: 2026-11-0é` no `CURRENT.md`
    derrubava o `render`. Entra sem dor medida porque é panic e porque a
    correção (`v.get(..10)`) só iguala o oráculo, cujo padrão
    `^date:%s*(%d%d%d%d%-%d%d%-%d%d)` não casa esse valor. Data válida
    não muda: dez bytes que formam uma data são ASCII.

72. **O laço do terminal segue mutado, mas a 67 se apoiava numa medida
    que não valia.** Os 18 `caught` de `laco.rs` que a 67 citou saíram da
    rodada da fatia 8, na qual todo mutante caía por `Permission denied`
    (entrada 70). Na rodada com a cópia certa, 5 sobrevivem:
    - Dois são equivalentes e vão para o baseline como `justificado:`. O
      braço `Event::Resize`: o estado ignora o evento (`Evento::Resize(..)
      => vec![]`), o preview pendente já é pedido e lido dentro do mesmo
      `processar` que o criou, inclusive na abertura, e o `terminal.draw`
      redimensiona sozinho. O mesmo vale para `Sessao::redimensionou`
      trocado por `()`. A guarda `tecla.kind == KeyEventKind::Press`: sem
      `KeyboardEnhancementFlags::REPORT_EVENT_TYPES`, que o
      `ratatui::try_init` não liga, o crossterm no Unix só entrega
      `Press`.
    - Três eram comportamento real sem teste: a guarda de sucesso do
      `nvim --remote-expr` (a TUI saía como se tivesse aberto) e as duas
      do status do `$EDITOR` (o erro sumia ou aparecia trocado). A
      tradução do status em mensagem sai do `abrir` para funções puras com
      teste unitário. Não é PTY: o PTY é o teste que estoura o tempo da
      mutação no pi01, e o harness dele mora em `tests/aceite/`, que é
      congelado.

    A triagem dos outros 16 sobreviventes de fora do core (`cli.rs`,
    `usage.rs`, `tui/estado.rs`, `tui/sessao.rs` e `tui/tela.rs`) foi
    decidida com o dono em 18/11. Ganham teste os mutantes de
    `kebab --help`, da `falha` do `doctor --fix`, do filtro por id, do
    modal de nova task, do prompt e do `DiagnosticError`. Ficam como
    `justificado:` os equivalentes: o `> 0` da `gramatica` (só as flags
    com `num_args = 0..=1` têm `Some`, com máximo 1) e os 4 do `trecho`
    (o `USAGE` é constante e nunca leva os índices até a borda).

    Escrevendo o teste do `kebab`, apareceu que o mecanismo da 16 está
    meio errado. `kebab --help` e `kebab -h`, o clap intercepta pelo
    `override_help` antes do `despachar`, e a checagem explícita
    `texto == "--help" || texto == "-h"` só é alcançada depois de `--`
    (`kebab -- --help`), quando o clap entrega o texto como posicional.
    Com o mutante, `kebab -- --help` imprimia `help`. O teste agora
    congela as quatro formas como ajuda, com saída 0, que é o que a 16
    decidiu. O oráculo diverge nas três formas que ele aceita (medido em
    18/11): `kebab --help` sai 2 com "falta o texto", `kebab -h` imprime
    `h`, e `kebab -- --help` sai 1 com "o texto não rende um id: --".
    Nenhum cenário do diferencial passa por aí, e o comentário do
    `cli.rs` passa a dizer o caminho real.

73. **No core, mutante equivalente se resolve reescrevendo ou removendo o
    código, e não com `justificado:`.** A rodada de 18–19/11 no pi01 (com
    `--minimum-test-timeout 600`) mostrou que os timeouts do core na rodada
    com timeout automático (106 s) eram sobreviventes: 37 `missed` em
    `md.rs`, `links.rs`, `index.rs` e `model.rs`. Desses, 21 eram bug real
    sem teste. São bordas que dão panic (linha que termina em `[`, um
    frontmatter esvaziado no fim do arquivo), chave de frontmatter
    confundida com outra do mesmo tamanho, `- [x]` sem texto fora do
    checklist, o texto de status virando título. Esses 21 morrem por teste.
    Os outros 16 nenhum teste distingue do original, e a Q8 (§3.6) não
    abre exceção no core. A escolha do dono, em 19/11, foi manter o portão
    simples (zero no core) e fazer o mutante deixar de existir:
    - Código morto sai. O campo `Link.full` não é lido por ninguém, e
      `md::block_around` só era chamado pelos testes dele.
    - Ramo que nunca casa sai. A alternativa `Some(" ]")` sobre um
      `get(..3)` e a guarda sempre verdadeira do `checklist`.
    - Conta redundante vira a forma sem conta, com a invariante comentada.
      `skip(start)` no `first_block_range`. O laço do frontmatter começa no
      `---` de fechamento. O `append_entry` para no título do Histórico, que
      nunca é vazio. O corpo da task começa na última linha `>` do bloco,
      que nada lê. Os três `remove` viram um `drain`. O `status_num: 0`
      explícito vira `Model::default()`. O separador do wikilink é o
      primeiro `|`, escapado quando a `\` vem antes dele.
    A alternativa recusada foi mudar a Q8 para aceitar `justificado:` no
    core. O `make diff` contra o oráculo é o que prova que as reescritas
    não mudaram o comportamento.

74. **As pendências do diferencial e do fechamento, decididas pelo dono em
    19/11.**
    - **O oráculo depois do cutover roda de um worktree da tag
      `oraculo-lua`, e não de goldens. Isto muda a Q5.** O harness rodava
      `nvim -l <repo>/lua/freitask/cli.lua`, que quebra quando o `lua/` sai
      do `main` (§6.1, passo 3). Os goldens da Q5 nunca foram gerados, e
      congelar as saídas dos 290 cenários obrigaria a rodar o oráculo de
      novo a cada cenário novo. O `make diff` garante o worktree em
      `target/oraculo` e passa o caminho ao harness. A tag vai junto no
      push, porque não estava no `origin`.
    - **Toda linha diferente é conferida contra a lista, e não só a
      primeira** (brecha da 69). Um diff de linhas pareia sem cascata.
    - **A D4 deixa de cobrir `bytes diferentes` qualquer** (brecha da 69).
      O harness normaliza BOM, CRLF e `\n` final antes de comparar, e só a
      diferença que some com a normalização é D4. A D1 fica restrita às
      notas com tabela.
    - **A D10 perde a alternativa `^A=\d+ B=3$`** (brecha da 69). Ela
      cobria saída 3 em qualquer cenário e casou 0 vezes no último
      relatório.
    - **O `0a79f4c`, de outra sessão em 11/11, fica.** Ele nomeia os
      subagentes `aceite` e `auditor` no `AGENTS.md`.
    - **As catracas se regravam com `scripts/catraca.sh --gravar`, não com
      `make baseline`.** O `make baseline` também chama o
      `mutantes.sh --gravar`, que reescreve o `mutantes.baseline` com as
      linhas cruas do `missed.txt` e apaga as justificativas da 72.

    Medido no `make diff` de 19/11 com o harness novo: 64863 diferenças.
    Com a lista antiga, 62 ficaram fora, e cada uma estava coberta antes
    pela entrada errada ou escondida atrás da primeira linha. Nenhuma era
    regressão:
    - 31 eram o resumo de texto do `doctor` do oráculo
      (`N achado(s), N pendente(s).` e `Repare … --fix`) para o falso
      `link-pendurado` em `[[…\|…]]` de tabela, o único achado do oráculo
      nesses cenários. Viram alternativas da cláusula `tambem` medida da
      D1, a dos corpora listados, e não da larga, que vale para todo
      `sintetico-*`: lá elas cobririam um `doctor` que perdesse o resumo.
    - 31 eram diferenças só de CRLF, BOM ou `\n` final, que agora saem com
      o detalhe novo. A D4 nova cobre 30. A outra, o BOM do
      `patologico-crlf-bom::escrita-existente`, só passava pela D1, e o
      cenário entra na D4. A D4 fica restrita a task e nota: as 31 são
      dessas pastas, e no `CURRENT.md` ou no `daily/` ela cobriria o Rust
      mexendo em fim de linha. O harness não vê o sentido da diferença
      (quem preservou e quem trocou), e essa brecha fica.
    - A D1 restrita às notas com tabela deixou de fora o `notas/codigo.md`
      do `patologico-link-em-codigo::escrita-existente`. A causa dele é a
      D5 (link em código não se reescreve). Ele entra numa cláusula
      `tambem` da D5 só com esse arquivo e `bytes diferentes`, e não com
      a D5 inteira no cenário.
    Com a lista nova, 0 ficam fora. O `auditor` aprovou as cinco mudanças
    com ressalvas, e as três que pediam regra mais estreita entraram como
    descrito acima. Quem aplica a lista é o dono.

75. **O fechamento da mutação da fatia 11 achou 18 sobreviventes que nenhuma
    rodada tinha medido, e todos viraram teste (dono, 20/11).**
    - **Os 5 do core estão em `path.rs::dobra_acento`.** São os braços `é`,
      `í`, `ó`, `ú` e `ñ`. Sem eles, "Café" vira `caf`, e os testes só
      passavam pelo `á` e pelo `ç`. O teste novo dobra uma letra de cada
      braço.
    - **Os 13 do `crates/vault` vêm das fatias 3 e 4.** Nenhuma rodada
      anterior, nem a de 11/11, chegou a esse crate. Eles ficam em três
      pontos que o teste não provoca num sistema de arquivos comum:
      - o plano B do `Disco::mover` e do `mover_pasta`, quando falta
        `RENAME_NOREPLACE` (`EINVAL` ou `NOSYS`);
      - o fsync da pasta de origem em `escrita::mover`;
      - a guarda `WOULDBLOCK || INTR` do laço da trava.
      O corte é o mesmo da 72: a chamada ao sistema vira parâmetro
      (`mover_com`, `mover_pasta_com`, `esperar`), e o teste passa uma
      closure que devolve o erro. O fsync é conferido por um `Disco` de
      teste que anota as pastas. Não há `justificado:`, porque é o código
      que roda nos sistemas de arquivos estranhos onde o vault pode morar
      (FUSE, rede, drvfs).
    - **A rodada não cabe no pi01.** Ele caiu duas vezes, por stalls de RCU
      até o watchdog, mesmo com 2 jobs e `CPUQuota=200%`. No notebook o
      serviço precisa de `OOMPolicy=continue`: o mutante `texto.rs:46:38`
      (`i + 1` → `i - 1` em `Doc::parse`) empilha linhas sem fim, e sem a
      política o kernel derruba a rodada inteira em vez de só o binário do
      teste. Um teto baixo de memória pode matar o `ld` e gerar um
      `unviable` falso, que o `--iterate` não refaz. Ao fechar a rodada,
      todo inviável cujo log não tem erro de compilação roda de novo com
      `--re`.

    - **A receita `mutantes` do `Makefile` aceita as saídas 2 e 3 do
      cargo-mutants (dono, 20/11).** Ele sai com 2 se sobra `missed` e com
      3 se há timeout, sem ler o baseline. O make parava ali e nunca
      chegava ao `scripts/mutantes.sh --conferir`, que é o juiz da §3.6.
      Com os justificados da 72 no baseline, o portão nunca ficaria verde.
      As outras saídas, como 1 (uso) e 4 (linha de base falhou), continuam
      derrubando o portão.
    - **Timeout entra na catraca, como o missed (dono, 21/11).** A
      `verificar` notou que aceitar a saída 3 deixava o timeout sem juiz: o
      `--conferir` só contava. Na 73, timeout escondia sobrevivente. Agora
      cada timeout, no core inclusive, precisa de uma linha
      `timeout: <mutante> -- <porquê>` no baseline, e timeout sem linha
      derruba o portão. Um missed não casa com linha `timeout:`, para o
      mesmo texto não servir aos dois. Os 12 de 20/11 são laços infinitos
      de verdade: um índice que não anda (`+= 1` virando `*= 1` ou `-= 1`,
      e `-= 1` virando `/= 1`), uma prévia pedida a cada update e o
      `juntar` vazio na varredura de pastas. Cada linha diz qual é. O
      `--gravar` não escreve linhas `timeout:`, então regravar faz o portão
      falhar, que é o lado seguro.

    Medido em 20/11: a rodada terminou em 78 min no notebook, e o core
    ficou com zero sobreviventes. O `--re` só no `freitask-vault`, depois
    dos testes, deu 82 mutantes: 79 caught, 3 unviable e 0 missed.

## Depois do cutover: o preview renderiza o markdown

O desenho é o da task `preview-renderiza-markdown`
(`~/ObsidianVault/projects/workflow-ia/tasks/preview-renderiza-markdown.md`,
"Desenho fechado em 20/11" e Q6): o preview esconde as linhas 1 a 3 do bloco,
interpreta wikilink, link, negrito, itálico, código, título e listas, e
reflui o parágrafo, porque as tasks do vault quebram a ~80 colunas e o painel
tem 43.

76. **Reavaliação pedida: `ctrl_d_e_ctrl_u_rolam_o_preview`
    (`tests/aceite/f7-tui/teclas.rs:1069-1092`).** O teste monta um bloco de
    duas linhas e, depois dele, 60 linhas `linha NN` seguidas, sem linha em
    branco, e quer que o preview não caiba inteiro e que o `C-d` mostre
    linhas que não estavam na tela. Com o refluxo que a Q6 da task decidiu
    (dono, 21/11, resposta A), as 60 linhas são um parágrafo só. `linha` e
    `NN` são palavras separadas, e a quebra gulosa em 43 colunas dá 14
    linhas alternadas (`linha 01 … linha 04 linha` e `05 linha 06 … linha
    09`). Elas cabem no painel, a `59 linha 60` fica visível, e a primeira
    asserção (`antes.last() < Some(&60)`) falha antes de o `C-d` ser
    apertado, com `[1, 6, 10, …, 55, 60]`. O que
    o teste prova (o `C-d` rola o preview para baixo, o `C-u` volta ao
    topo) não depende de as linhas serem um parágrafo: a montagem escolheu
    linhas seguidas porque o preview de hoje não refluía. Pedido: a única
    mudança é na montagem do corpo, em que cada `linha NN` vira um parágrafo
    próprio (`"linha {i:02}\n\n"` no lugar de `"linha {i:02}\n"`). As
    linhas em branco seguidas viram uma só no preview, então ficam 60
    linhas de texto com uma em branco entre elas, que não cabem no painel,
    e cada linha da tela leva um número só. O `linhas_visiveis` não muda, e
    as três asserções também não. Um subagente novo reavalia o pedido
    contra a spec e a task.

77. **Reavaliação pedida: 29 dos 32 `.snap` de
    `crates/freitask/src/tui/snapshots/` mudam com o preview renderizado.**
    A causa é uma só: `tela::preview` deixa de pintar cada linha do arquivo
    pelo primeiro caractere e passa a chamar `preview::renderiza` (função
    pura, `crates/freitask/src/tui/preview.rs`), que esconde as linhas 1 a 3
    do bloco, tira as marcas do markdown e reflui o parágrafo. O corpo de
    toda task sintética das telas (`tela.rs`) é
    `> [!todo] <título>\n> [[<id>]]\n\n## Histórico\n\n- 2026-11-10 — criada`:
    um bloco de duas linhas, um título e um item, sem frontmatter, sem linha 4
    e sem parágrafo de mais de uma linha. O cabeçalho do preview (título,
    fase, id, descrição e a régua `─`) não muda.
    Os que mudam, em três grupos:
    - **Bloco escondido, 24 `.snap`** (os que mostram o bloco cru:
      `arquivadas`, `escondidas`, `estreita`, `filtro`, `lista`, `prazo`,
      `prazo_prompt`, `prompt_bloqueada_por`, `task_bloqueada` e
      `task_selecionada`, nos dois tamanhos; `arquivar`, `confirmacao`,
      `fase` e `task_nova`, só em 100×30): somem as
      linhas `> [!todo] <título>` e `> [[<id>]]` e a linha em branco
      seguinte, e `## Histórico` e `- 2026-11-10 — criada` sobem três
      linhas. `## Histórico` vira `Histórico` (de 12 para 9 colunas), com o
      mesmo estilo de antes (magenta e negrito). Na cor, somem as células da
      cor da fase (azul, ciano ou verde, conforme a task) que pintavam as
      duas linhas `>`. Nenhuma outra cor aparece: o item `- …` segue sem
      estilo, e não há `▎`, porque a fixture não tem linha 4.
    - **Só o que sobra ao lado do modal, 5 `.snap`:** `ajuda_100x30` (uma
      linha: as letras `ec` de `spec`, que o modal deixava à vista), e
      `arquivar_60x15`, `confirmacao_60x15`, `fase_60x15` e
      `task_nova_60x15` (uma a quatro linhas do preview ao lado do modal: o
      texto sobe três linhas, ou o que estava à vista deixa de estar). A
      task dizia que estes quatro de 60×15 ficavam de fora, porque o modal
      cobre o preview; ele cobre parte, e o resto muda. É a diferença entre
      "24 dos 32" da task e 29.
    - **Refluxo e recuo das listas: nenhum.** O corpo da fixture não tem
      parágrafo quebrado em duas linhas nem item que passe da largura, então
      o `.snap` não mostra o refluxo, e quem o prova são os testes de
      `preview.rs` e o aceite da f12. O mesmo vale para o frontmatter em
      cinza e para o `▎`.
    Não mudam: `ajuda_60x15` e `vault_vazio` nos dois tamanhos.
    Conferido por script, nos 29: fora das colunas do preview, o texto e o
    estilo de cada célula são iguais aos de hoje, e a única diferença nas
    cinco primeiras linhas do arquivo é o `assertion_line` do cabeçalho
    (agora 708, a linha do `foto`), que o insta não compara. Os 15 testes de
    `tela.rs` que tiram `.snap` falham no `make test` só no
    `assert_snapshot!`: rodados com `INSTA_FORCE_PASS=1`, os 27 testes de
    `tui::tela` passam, e as asserções semânticas (a ajuda cabe inteira, a
    linha selecionada em destaque, o preview traz título, fase e descrição,
    nenhuma linha passa da largura) valem. O aceite de todas as fatias,
    inclusive os 9 da f12, passa.
    Os candidatos estão fora do repo, em
    `/tmp/claude-1000/-home-freitaspinhe-dotfiles/e008af06-7c6e-4410-b115-d66a69a44610/scratchpad/snaps-novos/`
    (29 arquivos `.snap` e um `SHA256SUMS`). Foram gerados com o código novo
    por `env -u CI INSTA_UPDATE=new INSTA_FORCE_PASS=1 cargo test -p freitask
    --lib tui::tela`, e os `.snap.new` foram movidos para lá sem o `.new`; os
    `.snap` do repo não foram tocados. Pedido: cada um dos 29 `.snap` vira o
    candidato, copiado byte a byte e conferido por sha256, sem mudar teste
    nenhum. Um subagente novo reavalia o pedido contra a spec e a task, e a
    troca só acontece depois do veredito.

## Depois do cutover: seleção múltipla na TUI

O desenho é o da task `selecao-multipla-de-tasks`
(`~/ObsidianVault/projects/workflow-ia/tasks/selecao-multipla-de-tasks.md`,
checklist e Q2 a Q5, respondidas pelo dono em 21/11). No painel de tasks, o
`Tab` marca a task sob o cursor e desce, e o `S-Tab` marca e sobe, como o
`select_and_next` do picker do LazyVim (Q2: B). No painel de projetos o
`Tab` segue indo às tasks, e a volta aos projetos fica com `h`/`←`. A spec
deixou a seleção múltipla de fora por falta de dor medida (tabela "fora");
a dor é a de 18/11, relatada pelo dono: abrir várias tasks de um projeto de
uma vez no Neovim e mudar a fase de várias.

78. **Reavaliação pedida: o `Tab` deixa de voltar aos projetos e a linha
    da ajuda muda.** Três testes congelados dependem do `Tab` de hoje
    (`Gesto::AlternarPainel` nos dois painéis, `atalhos.rs:97-108`):
    - `tests/aceite/f7-tui/teclas.rs:101-110`: o teste das teclas de
      painel aperta `Tab` nos projetos (vai às tasks, e isso não muda) e
      `Tab` de novo nas tasks, esperando voltar aos projetos. Com o
      desenho, o segundo `Tab` marca `medir-tempo` e desce, e o `j`
      seguinte anda nas tasks: `projeto_selecionado(.., "beta")` falha.
      Pedido: no segundo passo, `tab(&mut s)` vira
      `aperta(&mut s, tecla('h'))`, e o comentário diz que a volta é pelo
      `h`. O primeiro `tab` fica, e prova que nos projetos o `Tab` segue
      indo às tasks. O `h` já é provado como volta no mesmo teste; o que
      o `Tab` faz nas tasks é o aceite novo que prova.
    - `tests/aceite/f7-tui/telas.rs:12` e
      `tests/aceite/f9b-dependencias-tui/telas.rs:296` (a mesma linha,
      copiada pela 9b, que a task não citava): `("h/l ←/→ Tab", "trocar de
      painel")`. A ajuda passa a ter `h/l ←/→  trocar de painel` e uma
      linha nova, `Tab / S-Tab  marcar e descer / subir`. A linha de hoje
      ficaria errada no painel de tasks. Pedido: nas duas tabelas, o
      rótulo vira `"h/l ←/→"`. O teste confere `contém`, então o rótulo
      novo também casaria com a ajuda velha. Quem fixa que o `Tab` saiu
      desta linha e foi para a nova é o aceite da seleção múltipla, não
      estes. As tabelas seguem com 19 linhas, e nenhuma outra muda.
    Os demais usos do `Tab` em `tests/aceite/` são no modal de task nova
    (`f7-tui/teclas.rs:236-352`) e no passeio aleatório
    (`f7-tui/passeio.rs:57-58`), e o desenho não os muda. Os `.snap` da
    ajuda mudam pelo mesmo caminho, depois do código. Um subagente novo
    reavalia o pedido contra a spec e a task.

79. **Reavaliação pedida: 2 dos 32 `.snap` de
    `crates/freitask/src/tui/snapshots/` mudam com a seleção múltipla,
    `ajuda_60x15` e `ajuda_100x30`.** A causa é a tabela `ATALHOS`
    (`atalhos.rs`), de onde a ajuda sai: a linha `h/l ←/→ Tab` virou
    `h/l ←/→` e ganhou, logo depois, a linha `Tab / S-Tab  marcar e descer /
    subir` (a decisão 78 já a prevê); a ajuda passa de 23 para 24 linhas.
    O teste de `tela.rs` que tira os dois `.snap` é
    `a_ajuda_cabe_inteira_e_lista_toda_linha_da_tabela`, e é o único dos 31 de
    `tui::tela` que falha no `make test` com o código novo.
    - **`ajuda_100x30`:** a linha `h/l ←/→ Tab  trocar de painel` vira
      `h/l ←/→  trocar de painel`; a linha nova entra logo depois; o modal
      cresce uma linha embaixo: a borda inferior desce de y=26 para y=27 e
      cobre a linha do painel que ficava abaixo dela. Há uma
      segunda mudança que o veredito da 78 não citava: a descrição do `Esc`
      passa de `limpar o filtro e o aviso` a `limpar o filtro, o aviso e as
      marcas`, porque a tecla agora limpa também as marcas e a ajuda não pode
      dizer menos do que ela faz. Nenhum teste congelado fixa o texto do `Esc`
      (`grep` em `tests/aceite/`); se o auditor preferir a frase de hoje, o
      `.snap` de 100×30 muda só nessa linha. Na cor, só
      acompanha: o rótulo da linha nova sai em amarelo, como os outros.
    - **`ajuda_60x15`:** o modal já era cortado em 60×15 (23 linhas em 13).
      A linha nova entra na segunda posição e a de baixo sai da parte
      visível: o `b` (`editar a lista bloqueada-por`), que ficava na borda
      inferior, some, e o `r` passa a ser a última linha. Nada mais.
    **Os outros 30 não mudam.** Medido: com o código novo, os 31 testes de
    `tui::tela` rodados com `INSTA_UPDATE=new INSTA_FORCE_PASS=1` só gravam
    `.snap.new` para esses dois. O `●` e a contagem `N marcadas` só aparecem
    com alguma marca, e nenhum `.snap` de hoje tem marca; o título do pick de
    fase só muda com marcas (`Fase de N marcadas`), e o `.snap` `fase_*` não
    tem. Em cada `.snap` o `assertion_line` do cabeçalho muda (de 708 e 712
    para 730 e 728), e o insta não o compara.
    Os candidatos estão fora do repo, em
    `/tmp/claude-1000/-home-freitaspinhe-dotfiles/e008af06-7c6e-4410-b115-d66a69a44610/scratchpad/snaps-selecao/`
    (`freitask__tui__tela__tests__ajuda_60x15.snap`,
    `freitask__tui__tela__tests__ajuda_100x30.snap` e um `SHA256SUMS`), gerados
    por `env -u CI INSTA_UPDATE=new INSTA_FORCE_PASS=1 cargo test -p freitask
    --lib tui::tela`, com os `.snap.new` movidos para lá sem o `.new`; os
    `.snap` do repo não foram tocados. Pedido: cada um dos dois `.snap` vira o
    candidato, copiado byte a byte e conferido por sha256, sem mudar teste
    nenhum. Um subagente novo reavalia o pedido contra a spec e a task, e a
    troca só acontece depois do veredito.

## Depois do cutover: ajustes pequenos, itens 4 a 7

Em 26/12 o dono escolheu a opção B das quatro perguntas do relato de 06/12
(`~/dev/lote-12-06/relato-l1-freitask.md`, §3) e aprovou mudar, por este
contrato, só os aceites congelados que elas contradizem. A decisão está na
task `ajustes-pequenos-do-freitask`, "Decidido em 26/12, com o dono". O
candidato é um patch fora do repo,
`~/dev/lote-12-26/f4/aceite-congelado.patch`, e os testes novos são a fatia
`f15-ajustes-pequenos-itens-4-a-7`.

80. **Reavaliação pedida, item 4: `new` recusa id que já existe em outro
    projeto.** `new_aceita_id_que_existe_em_outro_projeto`
    (`f3-escrita/main.rs`) vira `new_recusa_id_que_existe_em_outro_projeto`:
    mesma fixture e mesmo comando, saída 1, a mensagem do id repetido no mesmo
    projeto com o caminho de quem já o tem, nada gravado. A regra é só do
    `new`: `rename_aceita_id_que_existe_em_outro_projeto` (fatia 4) não muda.
    O id que só existe num projeto encerrado não se fixa em teste nenhum. O
    cenário `recusas-escrita` do diferencial (`tests/diferencial/src/cenarios.rs:333`)
    passa a divergir do oráculo; a cobertura em `divergencias.toml` é pedido à
    parte.
81. **Reavaliação pedida, item 5: leitura sem vault é erro.** Sem
    `$HOME/ObsidianVault`, `list`, `projects`, `show` e `doctor` saem 1 com
    `freitask: vault não encontrado: <HOME>/ObsidianVault` e stdout vazio; não
    criam nada. Vault vazio que existe segue devolvendo `[]`, `statuses`,
    `help` e `version` não mudam, e a escrita segue criando o vault. Mudam
    oito testes de `f2-leitura/main.rs` e
    `doctor_sem_fix_num_home_sem_vault_nao_cria_o_vault` de
    `f5-projeto-e-doctor/main.rs`. Os dois `schema_*` que usavam o HOME sem
    vault para obter `[]` passam a usar um vault vazio. O cenário
    `leitura-pura-sem-vault` no corpus `home-vazio` passa a divergir do
    oráculo; a cobertura em `divergencias.toml` é pedido à parte. A f15 ganha
    um teste de que `new` num HOME sem `ObsidianVault/` sai 0 e cria o vault.
82. **Reavaliação pedida, item 6: a decisão 15 é revogada quanto a `show`,
    `version` e às flags do `set`;** `help --json` segue fora do usage. O de
    `freitask help` ganha os parágrafos de `show` e `version` (o texto que já
    estava em `usage::EXTRAS`) e, no `set`, as flags `--prazo`,
    `--bloqueada-por` e `--prioridade`, com cinco linhas de prosa sobre elas.
    Em `f6-acabamento-da-cli/main.rs` mudam as constantes do usage e o nome de
    dois testes que diziam "de hoje"; o resto dos corpos fica igual. O texto
    inteiro proposto está em `~/dev/lote-12-26/f4/usage-novo.txt`. O `help`
    diverge do oráculo nos cenários que o imprimem; a cobertura em
    `divergencias.toml` entra como cláusula `tambem` de um id existente, porque
    `divergencias_tem_exatamente_d1_a_d10` (`f0-fundacao/main.rs`) proíbe um
    D11.
83. **Reavaliação pedida, item 7: `set --prioridade alta|normal`.** Os dois
    testes de `help --json` que listam as flags de valor do `set`
    (`f6-acabamento-da-cli/main.rs`) ganham `prioridade`; um deles passa de
    "seis" para "sete" no nome.
84. **Reavaliação pedida, `divergencias.toml`: uma cláusula `tambem` na D10
    para o usage novo (entrada 82).** Cobre as 16 linhas a mais (15
    textos, porque a linha em branco conta duas vezes) e a linha trocada do
    `set`, uma a uma, em stdout e stderr dos três cenários que
    imprimem o texto inteiro: `leituras`, `kebab-e-statuses` e
    `leitura-pura-sem-vault`. Medido com `make diff`: 6429 diferenças fora da
    lista sem ela, 3951 com ela, e nenhuma das que ficam é do usage. O
    candidato é `~/dev/lote-12-26/f4/divergencias-help.patch`. As 3951 não
    entram neste pedido: 3831 do item 4 (`recusas-escrita`, onde a task a mais
    do oráculo desloca o array do `list --json --archived`), 57 do item 5
    (`home-vazio`) e 63 do `link-pendurado` que o oráculo acusa em dois
    arquivos do vault real, causa anterior a esta mudança.

## Testes reavaliados

- **D2 (`divergencias.toml`), fatia 3.** Pedido na entrada 32. Veredito do
  subagente reavaliador: procede (§3.4 item 5; o `daily/` "só em A" decorre
  da recusa aprovada, conferido no oráculo num HOME temporário). Mudança: o
  `onde` ganhou `daily(/[^/]+\.md)?` (mais estreito que o `daily(/.*)?`
  proposto, porque o oráculo só grava um `.md` direto em `daily/`) e o
  `motivo` passou a dizer que o oráculo regenera o painel. O `cenario` segue
  limitado a `::ponto-e-ponto-ponto$`. Hash regravado no mesmo commit.
- **D1 e D5 (`divergencias.toml`), fatia 4.** Pedido na entrada 37.
  Veredito do subagente reavaliador: procede com ajuste. Ele refez as
  trajetórias do oráculo e do novo passo a passo, e os 26 avisos fora da
  lista vêm só de link em tabela (D1) e em código (D5). Mudanças: as duas
  entradas ganharam `stderr` no `onde`, e o `detalhe` ganhou só os dois
  formatos medidos do aviso, sem aceitar "1 linhas em A, 0 em B" (que
  esconderia um aviso perdido); o `cenario` da D5 ficou `::codigo$`, porque
  a alternativa `escrita-existente` sempre caía na D1, que vem antes com o
  mesmo `onde`; o `teste` da D5 continua vazio, porque o aceite da fatia 0
  exige o nome da tabela §3.7, que não tem linha para a D5. Rodado com a
  lista nova: 26 diferenças a menos fora da lista e nenhuma a mais. Hash
  regravado no mesmo commit. O reavaliador também achou um bug fora da
  lista: crase sem par escondia o resto da linha da reescrita, e o `doctor`
  de hoje só pula crases em par. Corrigido no scanner (`links::scan_linha`),
  com teste; o vault real tem 11 linhas assim.
- **D1, D3 e o harness do `doctor` (`divergencias.toml`,
  `tests/diferencial/`), fatia 5.** Pedido nas entradas 45 e 46. O subagente
  reavaliador montou um emulador do `cobrir` que reproduz os dois relatórios
  exatamente (congelada: 889 fora; candidata: 0) e testou 11 regressões
  fictícias. Os vereditos:
  - **Harness: procede com ajuste.** A chave do multiconjunto não perde
    nada (depois da correção da decisão 45), mas o prefixo `só em B: `
    colidia com o `^só em B` da D10 (`cenario = '.*'`): qualquer achado a
    mais no novo, de qualquer kind, ficaria coberto, inclusive o
    `link-pendurado` de uma regressão da própria D1. Antes ele virava
    `tamanho A=n B=n+1`, fora da lista. Mudança: o achado sai como
    `achado só em A/B: …`, e o cabeçalho do `divergencias.toml` e o
    `tests/diferencial/README.md` registram a forma.
  - **D1: procede com ajuste.** As 889 diferenças têm duas causas só: 887 da
    D1 (`doctor.lua:327` corta o alvo no primeiro `|`; §1.4 e o teste da D1
    na §3.7 pedem "o `doctor` sai 0") e 2 da D3. Mas a candidata, com
    `cenario`, `onde` e `detalhe` independentes, levava `arquivo:*.md` e
    `stderr` para seis cenários em 21 corpora: cobria 7 das 11 regressões
    fictícias (`CURRENT.md` diferente, bytes do `--fix`, o `doctor` sem `--fix`
    gravando nota) e tirava da D4 as 20 diferenças de CRLF do `doctor-fix`.
    Cortar por corpus não serve: 21 dos 23 corpora não reais têm
    `[[projects/…\|…]]`. Mudança: a lista ganhou cláusulas
    `[[divergencia.tambem]]` (`tests/diferencial/src/divergencias.rs`, com
    teste). A cláusula principal da D1 fica nos cenários congelados, com o
    `arquivo:` restrito a `notas/` e `tasks/`. A `tambem` cobre só
    `codigo`, `stdout` e `json:/(ok|findings)` nos cenários do `doctor`, com
    o achado preso a alvo `projects/<p>/tasks/…\` e o resumo às duas formas
    medidas (`linha 1: A="" B="freitask: vault consistente."` e o par de
    contagens na linha 2). O `motivo` passou a explicar o falso positivo
    sem escrita. Resultado: 9 das 11 regressões fictícias ficam fora da
    lista; as duas que passam (saída e resumo sozinhos) nunca vêm sem o
    `achado só em`, que é avaliado à parte. O teste da fatia 0 aceita a
    chave nova (lê `toml::Table`).
  - **D3: procede.** O `cenario` segue `::encerrar-com-conflito$`; o `onde`
    ganhou a raiz `json:` (`tamanho A=4 B=5` do `list --json --archived`) e
    `arquivo:CURRENT.md` (o `encerrar` do oráculo roda o `rebuild` depois de
    mover; o novo recusa antes). O `motivo` cita o `CURRENT.md`.

  Rodado com a lista nova e o harness ajustado: 216 cenários, 47335
  diferenças, 0 fora da lista; D1 1309, D3 92, D4 20 (volta a ser
  exercitada). Hash regravado no mesmo commit. O reavaliador também notou
  que, no texto, a posição das linhas de achado em relação às de resumo não
  se compara (resíduo de antes, não piorado).
- **D1, cenários `set-preserva-bytes` e `ambiguo` (`divergencias.toml`),
  fatia 5.** A rodada parcial dos dois vereditos anteriores não incluía dois
  cenários que também rodam `doctor --json`. A rodada completa do
  `make portoes` acusou 5 diferenças fora da lista ali, todas o falso
  positivo da D1 em `notas/ref.md` linha 3 (`tests/gerador/src/lib.rs`, o
  `minimo()` de que todo patológico parte). Pedido: pôr os dois cenários na
  `tambem` da D1. Veredito de um subagente reavaliador novo: **procede com
  ajuste**. O `set-preserva-bytes` entra na `tambem` geral: lá os passos de
  `set` e `archive` saem 0 no oráculo, e um `A=1 B=0` não pode vir de
  regressão do novo. O `ambiguo` ganha uma `tambem` própria, só
  `json:/findings` com o mesmo regex do achado, porque a geral levaria
  `codigo ^A=1 B=0$` para a recusa de id ambíguo do passo 1. Ele mediu
  isso com um binário de embrulho que saía 0 nessa recusa: com a candidata a
  regressão sumia, com a ajustada ela fica fora da lista. Resultado na
  rodada completa: 143 fora da lista, todas no `help-por-subcomando`, passos
  11 e 12, depois do `new --json` do passo 10, que o novo ainda recusa
  (`cli.rs`, "ainda não foi portado"). É o critério da fatia 4: 0 fora da
  lista antes do primeiro comando de fatia futura. Hash regravado no mesmo
  commit.

  O reavaliador deixou três pendências para fatias futuras:
  - Na fatia que portar o `new --json`: das 143, 83 somem com o port (o
    oráculo grava a task e roda o `rebuild`, que arquiva o `CURRENT.md` em
    `daily/` e copia para o painel o bloco com endereço errado do
    `sintetico-1`). As outras 60 `link-pendurado` com alvo em `\` e 6
    `ok` continuam: são D1, e o `help-por-subcomando` precisa entrar na D1
    com `onde = '^json:/(ok|findings)$'` (o `codigo` já fica com a D8).
  - O `motivo` da D10 diz que `diff-json.md` existe "só em B", e hoje ela
    aparece "só em A". Isso se acerta na mesma fatia.
  - A `tambem` geral da D1 cobre `codigo ^A=1 B=0$` em todos os passos de
    `recusas`. Um novo que aceitasse em silêncio uma recusa, mantendo a
    mensagem no stderr, passaria. Vale um reavaliador olhar à parte.
- **D1 no `help-por-subcomando`, D10 e a `tambem` geral da D1
  (`divergencias.toml`), fatia 6.** Pedido na entrada 53. Um subagente
  reavaliador novo refez a medição com rodadas completas (base: 290
  cenários, 52237 diferenças, 66 fora) e sete binários de embrulho como
  regressão fictícia. Os vereditos:
  - **`help-por-subcomando`: procede com ajuste.** Uma `tambem` própria, só
    `json:/(ok|findings)`, com o achado preso a alvo `projects/<p>/tasks/…\`.
    Só o passo 11 sai JSON dos dois lados; o resto do cenário segue na D8.
    Pôr o cenário na `tambem` geral tiraria da D8 o `A=1 B=0` do `doctor
    --help`. Medido: com os achados reais sumindo (`r-vazio`), eles ficam
    fora da lista no cenário.
  - **D10: procede.** Nenhuma diferença toca `diff-json.md` (os dois lados
    gravam a mesma task), e a alternativa `--json` do `detalhe` também
    estava morta. O `onde` perdeu `arquivo:…diff-json\.md`; o `detalhe`
    trocou `"freitask: [^"]*(version|show|--json)`, que valia em todo
    cenário, pela forma medida da recusa de `version` e `show`; o `motivo`
    diz o que o oráculo faz com `help --json` e `new --json`.
  - **`tambem` geral da D1: procede, e o buraco era maior que o pedido.**
    Ela e a principal escondiam qualquer recusa que saísse 0 e o `doctor`
    saindo 0 ou dizendo `ok` com erro: com a lista congelada, `doctor
    --quiet` sempre 0 dava 0 fora da lista, e recusas de `move`,
    `unarchive` e afins só apareciam no corpus `real`. Medido: todo `A=1
    B=0` legítimo da D1 é passo de `doctor` em seis corpora onde o falso
    positivo é o único erro do oráculo (`minimo` e os patológicos
    `crlf-bom`, `link-em-codigo`, `link-em-tabela`, `ponto-e-ponto-ponto`,
    `projeto-sem-tasks-e-encerrado`), mais o `archived-true-legado` depois
    do `--fix`; o `ok` e o `vault consistente` têm o mesmo recorte.
    Mudança: `codigo`, `ok` e `linha 1` saíram da principal e da geral para
    uma `tambem` presa a esses corpora e cenários; a principal perdeu
    também `stdout` e as linhas de resumo, mortas.

  Rodado com a lista nova: 290 cenários, 52237 diferenças, 0 fora da
  lista; D1 1380, D10 46500, D2 3553, D3 92, D4 23, D5 6, D7 18, D8 665.
  As sete regressões fictícias ficam todas fora da lista (de 15 a 2181
  diferenças cada; `r-quiet` ia de 0 para 15, `r-recusa-mover` de 13 para
  220), sem diferença nova fora da lista que não venha delas. Resíduo:
  nos seis corpora uma recusa que sai 0 ainda passa, porque o harness não
  filtra cláusula por passo. Hash regravado no mesmo commit.

  O reavaliador deixou, fora do pedido:
  - O harness não filtra cláusula por passo (um `comando` opcional em
    `Clausula`, casado contra `Diferenca.comando`, fecharia o resíduo) e
    só acusa entrada morta, não cláusula nem alternativa morta (por isso
    o `diff-json` sobreviveu). Sem dor medida: não entra agora.
  - A D2 aceita qualquer `codigo` no `ponto-e-ponto-ponto`; quem segura a
    saída 1 do `.` e do `..` é o aceite `ponto_e_ponto_ponto_nao_sao_projeto`.
  - No `escrita-existente`, o passo 8 (`move {task2} {proj1}`) é recusa em
    13 corpora: a `{task2}` já está em `{proj1}`, e o primeiro `move` do
    cenário não move nada.
  - O corpus `real` varia entre rodadas (11 diferenças trocadas entre duas
    bases, todas cobertas por D10 e D2).
- **`rename_ida_e_volta_devolve_os_links` (`crates/core/tests/propriedades.rs`),
  depois do merge da 7.** Pedido na entrada 64. Veredito do subagente
  reavaliador: **procede com ajuste**. O caso do id de destino é impossível
  para qualquer implementação que siga a regra do alias (§1.4): os aliases
  `a` e `b` dão a mesma ida, que não é injetiva. Mas o pedido errava em dois
  pontos. Há um segundo caso que falha: o alias com espaço cujo `trim` é o
  id de ORIGEM (`a = "g"`, `b = "a"`, `alias = " g"`). Como o oráculo troca
  o alias inteiro, o espaço some na ida, e a entrada 64 errou ao dizer que
  o espaço não importa. E o `prop_assume!` afrouxava mais do que precisava:
  nos dois casos a volta tem resultado determinado, com o alias igual ao id
  de origem. Mudança: a propriedade não descarta caso nenhum e afirma esse
  resultado. O reavaliador rodou oito mutantes do `rewrite_link`, com 100
  mil casos cada. Na forma adotada, a propriedade pega todos, menos dois. O
  "nunca troca o alias" fica com o teste unitário
  `ao_renomear_reescreve_as_duas_formas`. O "troca preservando o espaço"
  nenhuma variante pega de forma confiável. Com o `prop_assume!`, o
  "igualdade sem `trim`" passaria por todo o `crates/core`. Ele achou,
  com 200 mil casos, outras entradas da mesma família (`a = "a"`, `b = "f"`,
  `alias = "f"`).
- **`ajuda_60x15` e `ajuda_100x30` (`crates/freitask/src/tui/snapshots/`),
  fatia 9b.** Pedido na entrada f9b.3. Veredito do subagente reavaliador:
  **procede, sem ajuste**. Ele regerou os dois `.snap` numa cópia do
  worktree pelo `scripts/snapshots-novos.sh` e os comparou com os de antes:
  a diferença é só a linha `b  editar a lista bloqueada-por` depois da do
  `r` (em 60×15 a do `A` sai da tela, que já cortava a ajuda; em 100×30 a
  moldura ganha uma linha, com os estilos das linhas de conteúdo e da
  borda), mais o `assertion_line` do cabeçalho, que o insta não compara.
  Nenhuma cor, largura, ordem ou rodapé muda. A asserção semântica do teste
  (a ajuda cabe em 100×30, cada linha de `ATALHOS` inteira) não muda e
  passa, e o aceite da 9b fixa a posição do `b` sem `.snap`. Mudança: os
  dois `.snap` apagados pelo dono (o modo automático do Claude Code
  recusou o gesto à sessão) e recriados pelo script, byte a byte iguais
  aos que o reavaliador mediu; o teste fica como está. O
  reavaliador notou, fora do pedido: a f7.9 diz "são 24" `.snap`, agora são
  28; em 60×15 a ajuda corta 9 das 22 linhas sem indicação (vem da 7; a
  §3.5 só pede "cabe inteira" em 100×30).
- **`ajuda_60x15` e `ajuda_100x30` (`crates/freitask/src/tui/snapshots/`),
  fatia 10b.** Pedido na entrada f10b.5. Veredito do subagente reavaliador:
  **procede**, sem ajuste no teste. A mudança vem só da linha `p` que a
  f10b.4 pede, porque `modal_ajuda` desenha `ATALHOS` sem filtro. Em 60×15 o
  retângulo do modal não muda (altura `min(24, 15)`) e só o conteúdo desce
  uma linha. Em 100×30 o modal ganha uma linha embaixo (y=3..26) e o resto
  da tela não muda. "A ajuda cabe inteira" (§3.5) vale em 100×30: o aceite
  da 7 é `a_ajuda_cabe_inteira_em_100x30`, e o `foto` devolve às asserções o
  buffer de 100×30. O 60×15 já cortava a ajuda desde a fatia 7. Nenhuma
  asserção nova é necessária: o laço sobre `ATALHOS` cobre o `p`, o aceite
  da 10b cobre a ordem depois do `i`, e `toda_tecla_da_ajuda_tem_handler`
  cobre o gesto. Mudança: os dois `.snap` apagados pelo dono (a trava nega
  o `rm` ao agente) e regerados por `scripts/snapshots-novos.sh`. Antes do
  commit, cada um foi lido contra o diff previsto pelo reavaliador. No
  merge com a 9b, a linha `b` muda os mesmos `.snap` de novo, e essa
  mudança passa por reavaliação própria.
- **`ajuda_60x15` e `ajuda_100x30` (`crates/freitask/src/tui/snapshots/`),
  merge da 10b na `reescrever-o-freitask`.** Pedido na entrada f10b.6.
  Veredito do subagente reavaliador: **procede, sem ajuste**. A mudança vem
  só da união das linhas `p` e `b` em `ATALHOS`, que passa a ter 23 linhas;
  o merge não toca em `modal_ajuda`, `centralizado`, `foto` nem no teste. O
  reavaliador regerou os dois `.snap` numa cópia da árvore pelo
  `scripts/snapshots-novos.sh`. Contra os da 9b, a diferença é só o `p`;
  contra os da 10b, só o `b`; e o `assertion_line`, que o insta não
  compara. Em 60×15 o retângulo não muda: o `p` entra entre `i` e `r`, o
  `b` vai para a última linha visível e o `a` sai da tela, que já cortava a
  ajuda desde a 7. Em 100×30 a moldura passa a 25 linhas e, pela divisão
  inteira de `centralizado`, cresce para cima, ao contrário do que as
  anotações da 9b e da 10b descrevem para os casos delas: a borda de cima
  sobe de y=3 para y=2, as linhas de `j/k` a `i` sobem uma, o `p` fica em
  y=13, e de `r` em diante nada muda, nem a borda de baixo em y=26. Só os
  runs de estilo de y=2 e y=3 mudam (262 → 258). A ajuda segue cabendo em
  100×30, com 5 linhas de folga. A asserção semântica do teste (altura igual
  a `ATALHOS.len()`, cada linha inteira) passa sem mudar, e os aceites da
  9b e da 10b fixam a posição do `b` e do `p` sem `.snap`. Mudança: os dois
  `.snap` apagados pelo dono e regerados pelo script, conferidos byte a byte
  (sha256) com os que o reavaliador mediu; o teste fica como está. Fora do
  pedido, o reavaliador notou que a f7.9 ainda diz "são 24" `.snap`, e hoje
  são 32.
- **`ctrl_d_e_ctrl_u_rolam_o_preview` (`tests/aceite/f7-tui/teclas.rs`),
  depois do cutover.** Pedido na entrada 76. Veredito do subagente
  reavaliador: **procede, sem ajuste no teste**. Ele mediu numa cópia do
  repo, com o laço do preview trocado por uma simulação do desenho da task
  `preview-renderiza-markdown`: as linhas 1 a 3 do bloco escondidas, as
  linhas em branco seguidas juntadas e o parágrafo refluído em 43 colunas.
  Com o corpo de antes, `linha` e `NN` são palavras separadas e o parágrafo
  quebra em 14 linhas alternadas. A linha `59 linha 60` cabe no painel de
  43×27 (100×30), e o teste falha já na primeira asserção, com
  `[1, 6, 10, …, 55, 60]`. Com cada `linha NN` num parágrafo próprio, o
  preview tem 124 linhas contra 27, e o teste passa: `[1..12]`, depois do
  `C-d` `[4..17]`, depois do `C-u` `[1..12]`. Também passa no preview de
  hoje, sem refluxo. Os mutantes do `estado.rs` (`C-d` sem efeito ou
  somando 1 ou 4, `C-u` sem efeito) falham todos. A variante com itens
  (`- linha NN`) também passaria, mas prenderia o teste ao desenho de
  lista. Com a simulação, os outros aceites de todas as fatias seguem
  verdes. Mudança: só a montagem do corpo, `"linha {i:02}\n\n"` no lugar de
  `"linha {i:02}\n"`. As três asserções e o `linhas_visiveis` ficam como
  estão. Hash regravado no mesmo commit.
- **29 dos 32 `.snap` de `crates/freitask/src/tui/snapshots/`, preview
  renderizado.** Pedido na entrada 77. Veredito do subagente reavaliador:
  **procede, sem ajuste no teste**. Ele regerou os 32 `.snap` numa cópia do
  working tree, a partir de `.snap` apagados, com o `target/` no scratchpad.
  Os 29 candidatos são byte a byte o que o código gera, tirando o
  `assertion_line`: 706 em 60×15 e 708 em 100×30, e não só 708 como a
  entrada diz. `ajuda_60x15` e `vault_vazio` nos dois tamanhos saem iguais
  aos de hoje. Na comparação célula a célula, nenhum texto ou estilo muda
  fora do miolo do preview. Nos 24 que mostravam o bloco cru, somem as duas
  linhas `>` e a linha em branco, e `## Histórico` vira `Histórico` em
  magenta e negrito, três linhas acima. A cor da fase sai dessas células e
  nenhuma cor nova aparece. Nos 5 restantes, muda só o que se vê ao lado do
  modal: 2 células em `ajuda_100x30` e de 1 a 4 linhas em `arquivar`,
  `confirmacao`, `fase` e `task_nova` de 60×15. É a diferença entre o "24"
  da task e 29. O `tela.rs` não muda nenhum teste. Com os candidatos, os 27
  testes de `tui::tela` e os 148 do `--lib` passam, e os aceites de todas as
  fatias, inclusive os 9 da f12, também. O reavaliador notou que a fixture
  das telas não exercita nada do que o preview passou a renderizar
  (refluxo, `▎`, frontmatter, listas): quem prova isso são os testes de
  `preview.rs` e o aceite da f12. Mudança: os 29 `.snap` trocados pelos
  candidatos, conferidos por sha256; o teste fica como está.
- **`h_l_setas_e_tab_trocam_de_painel` (`tests/aceite/f7-tui/teclas.rs`),
  `a_ajuda_cabe_inteira_em_100x30` (`tests/aceite/f7-tui/telas.rs`) e
  `a_ajuda_traz_a_linha_do_b_logo_depois_da_do_r_e_cabe_em_100x30`
  (`tests/aceite/f9b-dependencias-tui/telas.rs`), seleção múltipla.** Pedido
  na entrada 78. Veredito do subagente reavaliador: **procede com ajuste**.
  Ele simulou o desenho numa cópia da árvore: `Tab` e `S-Tab` marcam e andam
  no painel de tasks, o `Tab` nos projetos vai às tasks, `Esc` e a troca de
  projeto limpam as marcas, `●` só na linha marcada, e a ajuda tem `h/l ←/→`
  e a linha nova `Tab / S-Tab`. Com os testes de hoje, falham só os três do
  pedido. Com a troca, passam os aceites de todas as fatias, inclusive os
  dois passeios e os PTY. Ficam de fora os três do `f0` que dependem do git
  e do hash, que a cópia não tem. O `h` no segundo passo procede. O que o
  teste deixa de provar, o `Tab` nas tasks voltar aos projetos, é o que o
  desenho tira. O primeiro `tab` segue provando que nos projetos ele vai às
  tasks. Afirmar ali o que o `Tab` faz nas tasks prenderia a fatia 7 a uma
  fatia posterior, o que o cabeçalho dela evita (`f7-tui/main.rs:87-89`). O
  rótulo `"h/l ←/→"` afrouxava: com ele, as duas tabelas passam também
  contra o código de hoje, que ainda escreve `h/l ←/→ Tab`. O ajuste é
  `"h/l ←/→  "`, com o vão de duas colunas que o `{:>14}  ` da ajuda põe
  entre o rótulo e a descrição desde o oráculo (`tui/src/ui.rs` na tag
  `oraculo-lua`). Ele passa com a ajuda nova e falha com a de hoje, medido
  nos dois sentidos. Dos 32 `.snap`, mudam só `ajuda_60x15` e
  `ajuda_100x30`, desde que a contagem no título do painel de tasks só
  apareça com alguma marca. Mudança: em `teclas.rs`, o segundo
  `tab(&mut s)` virou `aperta(&mut s, tecla('h'))`, e os dois comentários
  dizem que o `Tab` vai às tasks a partir dos projetos e que a volta é pelo
  `h`. Nas duas tabelas, o rótulo virou `"h/l ←/→  "`, com um comentário que
  explica o vão. A contagem de testes e de asserts não muda. Hash regravado
  no mesmo commit.

- **`ajuda_60x15` e `ajuda_100x30` (`crates/freitask/src/tui/snapshots/`),
  seleção múltipla.** Pedido na entrada 79. Veredito do subagente
  reavaliador: **procede, sem ajuste no teste**. Ele regerou os 32 `.snap`
  numa cópia do working tree, a partir de `.snap` apagados, pelo
  `scripts/snapshots-novos.sh`, com o `target/` no scratchpad. Os dois
  candidatos são byte a byte o que o código gera. Os outros 30 saem iguais
  aos de hoje, tirando o `assertion_line` (728 em 60×15 e 730 em 100×30),
  que o insta não compara. Em 100×30, a linha `h/l ←/→ Tab` vira
  `h/l ←/→`, a linha nova `Tab / S-Tab  marcar e descer / subir` entra logo
  depois, com o rótulo em amarelo como os outros, e a do `Esc` muda. O modal
  ganha uma linha embaixo: a borda inferior desce de y=26 para y=27 e cobre
  a linha do painel que ficava abaixo dela. Em 60×15, que já cortava a
  ajuda, entra a linha nova e o `b` sai da parte visível. A linha do `Esc`
  (`limpar o filtro, o aviso e as marcas`) é mudança fora do que a 78
  previa, mas procede: a tecla passou a limpar as marcas (Q4 (b) da task),
  e a ajuda e o despacho saem da mesma tabela (§3.5). Nenhum aceite fixa
  esse texto: as tabelas `AJUDA` de `f7-tui/telas.rs` e `AJUDA_DA_7` de
  `f9b-dependencias-tui/telas.rs` não têm o `Esc`, e o `grep` em
  `tests/aceite/`, de todas as fatias, não acha a frase. A linha do `Esc`
  entrou na ajuda pela f7.5, decisão do implementador. O `tela.rs` só ganhou
  testes (de 27 para 31) e não mudou nenhum. Com os candidatos, os testes do
  `--lib` passam, e os aceites de todas as fatias também, inclusive os 24 da
  f13. Mudança: os dois `.snap` trocados pelos candidatos, conferidos por
  sha256; o teste fica como está.

- **Aceites que os itens 4 a 7 dos ajustes pequenos contradizem (f2, f3, f5
  e f6).** Pedidos nas entradas 80 a 83. Veredito do subagente reavaliador,
  em 26/12: **procedem**; a 80, a 81 e a 82 com ajuste no texto da entrada,
  já feito, e a 81 com um teste a mais na f15; nenhum hunk do patch muda. Ele
  conferiu que todo hunk de corpo de teste cai na lista que o dono aprovou e
  numa das quatro decisões. As asserções de `[]` e de "consistente" viraram
  recusa exata (código, stderr e stdout), e o caso do vault vazio segue
  coberto em `list_json_num_vault_sem_task_devolve_array_vazio` e nos dois
  `schema_*`. O usage segue comparado byte a byte, e as cinco linhas novas do
  `set` são verdadeiras contra `task.rs`, `deps.rs` e `meta.rs`. As cláusulas
  do `divergencias.toml` para os itens 4 e 5 não estavam no que o dono
  aprovou e esperam o OK dele. Até o patch ser aplicado, `make aceite` fica
  vermelho nesses testes; quem o aplica é o dono, porque a sessão não edita
  aceite congelado. O hash se regrava no mesmo commit.
- **D10 (`divergencias.toml`), o usage novo.** Pedido na entrada 84.
  Veredito do subagente reavaliador, em 26/12: **procede com ajuste**. Uma
  das alternativas é a linha vazia, e com `\d+` nos totais uma linha em
  branco a mais em `list` ou `projects` passaria coberta. O `detalhe` fixa os
  números medidos: linha 59 ou 61, e 103/119 ou 105/121 linhas. Aplicada ao
  log, a cláusula cobre 2482 diferenças, todas do usage; as duas rodadas
  diferem em 4 no corpus real, sem causa provada. As 3951 que ficam fecham
  nas três causas da entrada. O que a cláusula ainda esconderia (linha nova
  fora de ordem) quebra o aceite da f6, que compara o usage byte a byte.
  Entra no mesmo commit do dono que troca os aceites.
