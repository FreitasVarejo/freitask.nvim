# Como arquivar uma tarefa

Arquive uma tarefa quando ela sair do seu trabalho ativo: você a concluiu,
desistiu dela ou tentou e não deu certo. O freitask move o arquivo, corrige os
links do vault que apontam para ele e registra a data na própria tarefa.

## Arquivar

Na interface do terminal, que o comando `freitask` abre:

1. Leve o cursor até a tarefa e tecle `a`.
2. Escolha o tipo com `j` e `k`. O cursor já começa no tipo que a fase sugere.
   - `done`: você concluiu a tarefa.
   - `dropped`: você desistiu dela.
   - `failed`: você tentou e não deu certo.
3. Tecle `Enter`.

Se você desistiu da tarefa, use o atalho: tecle `d` e confirme com `y`.

As teclas `a` e `d` agem só na tarefa do cursor, mesmo que você tenha marcado
outras com `Tab`.

Na linha de comando, informe o id (o nome do arquivo, sem o `.md`) e o tipo:

```bash
freitask archive minha-task done
```

## Ver as tarefas arquivadas

- Na interface, tecle `A` para mostrar ou esconder as arquivadas.
- Na linha de comando, rode `freitask list --archived`. A lista traz as ativas e
  as arquivadas, estas com o tipo entre colchetes.

## Desarquivar

- Na interface, tecle `A`, leve o cursor até a tarefa, tecle `a` e confirme com
  `y`.
- Na linha de comando, rode `freitask unarchive minha-task`.

Uma tarefa que você arquivou como `done` volta na fase Pronta.

## Trocar o tipo de uma tarefa arquivada

Desarquive a tarefa e arquive de novo com o outro tipo.

## Veja também

- [Arquivar / desarquivar / deletar](freitask.md#arquivar--desarquivar--deletar):
  a referência, com o que cada comando grava.
- [Por que o caminho diz se a tarefa está arquivada](por-que-o-caminho-e-o-estado.md).
