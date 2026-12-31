---
name: documentar
description: "Documentação de repo para uma pessoa ler: escreve, corrige ou divide uma página e decide o tipo (Diátaxis) e a casa dela. Use quando o dono pedir para documentar algo, dividir ou reorganizar uma página de docs/ ou um README, ou perguntar onde um texto deve morar."
metadata:
  surfaces: "code"
---

# Documentar

Cada texto tem **uma casa**, e cada página, **um tipo**. Texto que agente lê
(skill, `AGENTS.md`, `CLAUDE.md`, `docs/agents/`) segue a `writing-for-agents`.

O dono decide na conversa; quem edita arquivo é você.

## 1. Leitor

Escreva numa frase quem lê e o que essa pessoa quer resolver. Sem leitor, diga
isso ao dono e pare: não há página.

## 2. Casa

Procure o assunto no `--help`, em `docs/`, no README, nas skills e no vault. Se
ele já tem casa, edite lá; os outros lugares ganham ponteiro.

| O texto é | Casa |
|---|---|
| sintaxe ou comportamento que o programa já descreve | `--help` |
| procedimento que só o agente executa | skill |
| procedimento que uma pessoa executa, sozinha ou com o agente | `docs/`, e a skill aponta para lá |
| referência que uma pessoa consulta | `docs/` |
| decisão, pesquisa, task, estudo | vault |
| porquê do sistema, repo público | página curta em `docs/`; a decisão completa fica no vault |
| porquê do sistema, repo privado | vault, com o caminho escrito só em `docs/agents/domain.md` |

## 3. Tipo

Marque cada trecho, também os do texto antigo, com duas perguntas: ação ou
conhecimento? Estudo ou trabalho?

| | Trabalho | Estudo |
|---|---|---|
| **Ação** | passo a passo, "Como …" | tutorial, só quando outra pessoa for aprender |
| **Conhecimento** | referência, com o nome da coisa | explicação, "Por que …" |

Trecho de outro tipo vai para a página dele, e uma aponta para a outra. A página
nasce solta em `docs/`, quando alguém precisa dela; pasta por tipo, só se o dono
pedir.

## 4. Fatos

Cada afirmação sai de uma fonte conferida **agora**: o código, o `--help`, o
comando rodado em dado descartável ou o dono.

- **Texto antigo** é afirmação como outra qualquer: confira antes de levar.
- **Motivo** vem de commit, de ADR ou do dono, e pode ter vencido: confira se
  ainda vale no código de hoje.
- **Frase absoluta** ("só", "nunca", "sempre", "todos"): procure a exceção.

O que ficou sem fonte sai do texto e entra na entrega.

## 5. Citações

Antes de mover, renomear ou dividir página ou título, procure quem os cita no
repo inteiro, com código e testes, nas skills e no vault. Corrija cada citação;
título citado por arquivo que não se edita fica como está.

## 6. Repo público

`gh repo view --json visibility` diz se é. Se for, ou se o repo privado vai
abrir, confira as páginas que uma pessoa lê:

- o motivo está escrito na página, e não numa nota do vault que o leitor não
  abre (o caminho onde o programa guarda dados não conta);
- nenhum dado interno: máquina, endereço, cliente. Isto vale também para o
  texto de agente;
- o README diz o que é e como instalar a quem nunca viu o projeto.

## 7. Revisão

Aplique a `escrita-tecnica` e corrija cada achado. Revisão por subagente, só
quando o dono pedir.

## 8. Entrega

Mostre ao dono o texto inteiro e diga:

- o tipo e a casa de cada página;
- o que você conferiu e como;
- o que ficou sem fonte e o que é inferência sua;
- o que mudou de sentido em relação ao texto antigo.

O commit espera o OK. Se a página resume uma decisão do vault, anote nela o
caminho da página, para quem mudar a decisão achar o resumo.
