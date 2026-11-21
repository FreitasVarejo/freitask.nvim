#!/usr/bin/env bash
# Garante o worktree destacado da tag `oraculo-lua` em que o diferencial roda
# o Lua (spec, §3.4): o `lua/` saiu do `main` no cutover, e a tag é a única
# cópia do oráculo que sobra. Cria o worktree se não existir; se existir,
# confere que está na tag e sem alteração. Nunca cai em silêncio no `lua/` do
# repo: tag faltando, worktree em outro commit ou sujo é erro (saída 1).
#
# Uso: scripts/oraculo.sh [DIR]   (DIR padrão: target/oraculo)

set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
dir=${1:-target/oraculo}
tag=oraculo-lua

if ! alvo=$(git rev-parse --verify --quiet "refs/tags/$tag^{commit}"); then
  echo "oraculo: a tag $tag não existe neste clone; sem ela o diferencial não tem oráculo (git fetch --tags?)" >&2
  exit 1
fi

# Registro de um worktree cuja pasta foi apagada (rm -rf target) bloquearia o `add`.
git worktree prune

if [[ ! -e "$dir" ]]; then
  git worktree add --detach --quiet "$dir" "$tag"
fi

atual=$(git -C "$dir" rev-parse HEAD 2>/dev/null || true)
if [[ "$atual" != "$alvo" ]]; then
  echo "oraculo: $dir não está na tag $tag (HEAD ${atual:-desconhecido}, tag $alvo); apague com: git worktree remove --force $dir" >&2
  exit 1
fi
if [[ -n "$(git -C "$dir" status --porcelain)" ]]; then
  echo "oraculo: $dir tem alteração em relação à tag $tag; apague com: git worktree remove --force $dir" >&2
  exit 1
fi
if [[ ! -f "$dir/lua/freitask/cli.lua" ]]; then
  echo "oraculo: $dir não tem lua/freitask/cli.lua; a tag $tag devia ter" >&2
  exit 1
fi
