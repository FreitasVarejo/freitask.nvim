# Por que o caminho diz se a tarefa está arquivada

O freitask considera arquivada toda tarefa cujo arquivo mora em
`tasks/archived/`. Nada do que está escrito dentro do arquivo muda isso. Esta
página explica essa escolha, o preço dela e por que só existem três tipos de
arquivamento.

## Um estado, um lugar

A alternativa seria um campo no arquivo, como `archived: true`. O freitask já
funcionou assim e abandonou o campo quando passou a mover o arquivo.

Manter o campo e a pasta criaria duas respostas para a mesma pergunta. O freitask
não escreve sozinho no vault: o Obsidian, o celular e agentes de inteligência
artificial também editam os arquivos. Bastaria um deles mudar o campo sem mover o
arquivo para os dois discordarem, e o freitask teria de adivinhar qual vale. Como
só o caminho decide, ele não adivinha: `freitask doctor --fix` corrige a partir
da pasta o link dentro do arquivo e, numa tarefa arquivada como `done`, também a
fase.

## O preço: o endereço muda

Arquivar muda o caminho do arquivo, e um link que traz o caminho antigo
quebraria. Por isso, `freitask archive` reescreve esses links no mesmo comando
que move o arquivo. As notas de `daily/` ficam como estavam, porque registram
o passado. Quem move o arquivo por fora do freitask pode deixar links quebrados.

## Por que só três tipos

Cada tipo diz algo que os outros não dizem:

- `done` acompanha a fase: a tarefa terminou.
- `dropped` registra uma decisão que nenhuma fase mostra: você desistiu.
- `failed` registra um resultado que nenhuma fase mostra: você tentou e não deu
  certo.

Um quarto tipo, genérico, receberia tudo o que se arquiva com pressa e não
distinguiria nada. Criar uma pasta depois é fácil; esvaziar uma cheia, não.

## Por que só `done` mexe na fase

O freitask tem uma fase para tarefa concluída, mas nenhuma para desistência ou
fracasso. Ao arquivar como `done`, ele grava também essa fase, para a pasta e a
fase contarem a mesma história.

Ao desarquivar, ele faz o inverso: a tarefa volta como Pronta, a fase ativa mais
próxima de concluída. Sem essa troca, uma tarefa ativa apareceria no painel como
arquivada.

## Veja também

- [Como arquivar uma tarefa](arquivar-tarefas.md).
- [Arquivar / desarquivar / deletar](freitask.md#arquivar--desarquivar--deletar):
  a referência.
