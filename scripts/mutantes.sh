#!/usr/bin/env bash
# Placar de mutação (spec §3.6): lê target/mutants/ (saída do cargo-mutants),
# exige zero `missed` em crates/core e, no resto, que o número de `missed` não
# suba em relação a tests/aceite/mutantes.baseline. Cada sobrevivente novo ou
# ganha um teste em tests/staging/ ou uma linha de justificativa no baseline
# (prefixo `justificado:`), que o auditor lê.
#
# Timeout (timeout.txt) também entra na catraca, no core inclusive: cada mutante
# tem que ter no baseline uma linha que comece com `timeout: <mutante> -- <porquê>`.
# Um missed nunca casa com linha `timeout:` (senão o mesmo texto serviria aos dois).
#
# O baseline é tests/aceite/mutantes.baseline; MUTANTES_BASELINE o sobrescreve
# (para testar o portão sem tocar em tests/aceite/).
#
# Uso: scripts/mutantes.sh --conferir | --gravar | --placar

set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

dir=target/mutants/mutants.out
baseline=${MUTANTES_BASELINE:-tests/aceite/mutantes.baseline}
timeouts="$dir/timeout.txt"
missed="$dir/missed.txt"

[[ -f "$missed" ]] || { echo "mutantes: não há $missed; rode make mutantes" >&2; exit 1; }

total_missed=$(grep -c . "$missed" || true)
core_missed=$(grep -c '^crates/core/' "$missed" || true)
resto_missed=$(grep -vc '^crates/core/' "$missed" || true)
caught=$(grep -c . "$dir/caught.txt" 2>/dev/null || true)
timeout=$(grep -c . "$dir/timeout.txt" 2>/dev/null || true)
unviable=$(grep -c . "$dir/unviable.txt" 2>/dev/null || true)

placar() {
  echo "mutantes: caught=$caught missed=$total_missed (core=$core_missed, resto=$resto_missed) timeout=$timeout unviable=$unviable"
  if (( total_missed > 0 )); then
    echo "sobreviventes:"
    sed 's/^/  /' "$missed"
  fi
  if (( timeout > 0 )); then
    echo "timeouts:"
    sed 's/^/  /' "$timeouts"
  fi
}

case "${1:-}" in
  --placar) placar ;;
  --conferir)
    placar
    falhas=0
    # Um teste que falha contra todo mutante faz todo mutante sair `caught`:
    # foi o que a cópia sem bit de execução fez (decisão 70). Se algum log de
    # mutante tem o erro de permissão, o placar inteiro não vale.
    if [[ -d "$dir/log" ]] && grep -lqs 'Permission denied (os error 13)' "$dir"/log/*.log; then
      echo "mutantes: há log de mutante com 'Permission denied (os error 13)'; a cópia de trabalho perdeu permissões e os 'caught' não valem (decisão 70)" >&2
      falhas=1
    fi
    if (( core_missed > 0 )); then
      echo "mutantes: $core_missed sobrevivente(s) em crates/core; o limiar é zero" >&2; falhas=1
    fi
    if [[ -f "$baseline" ]]; then
      base=$(awk '/^resto_missed/ {print $2}' "$baseline")
      if (( resto_missed > base )); then
        echo "mutantes: missed fora do core subiu de $base para $resto_missed" >&2; falhas=1
      fi
      # Sobrevivente que não está no baseline (nem como justificado) é novo.
      # Linha `timeout:` não conta: o missed casa só com linha crua ou `justificado:`.
      sem_timeout=$(grep -v '^timeout: ' "$baseline" || true)
      while IFS= read -r linha; do
        [[ -z "$linha" ]] && continue
        if ! grep -qF -- "$linha" <<<"$sem_timeout"; then
          echo "mutantes: sobrevivente novo sem registro no baseline: $linha" >&2; falhas=1
        fi
      done < <(grep -v '^crates/core/' "$missed")
      # Timeout (core inclusive) tem que ter linha `timeout: <mutante> -- ...` no
      # começo da linha do baseline.
      mapfile -t base_linhas <"$baseline"
      tem_timeout() {
        local l
        for l in "${base_linhas[@]}"; do
          [[ $l == "timeout: $1 -- "* ]] && return 0
        done
        return 1
      }
      if [[ -f "$timeouts" ]]; then
        while IFS= read -r linha; do
          [[ -z "$linha" ]] && continue
          if ! tem_timeout "$linha"; then
            echo "mutantes: timeout novo sem registro no baseline: $linha" >&2; falhas=1
          fi
        done <"$timeouts"
      fi
    fi
    exit $falhas
    ;;
  --gravar)
    # Não emite linhas `timeout:`: quem regrava vê os timeouts como novos e o portão falha (lado seguro).
    {
      echo "# Catraca de mutação (spec §3.6). Gravado por scripts/mutantes.sh --gravar."
      echo "# Cada sobrevivente fora do core fica listado; linhas 'justificado: <mutante> -- <porquê>'"
      echo "# explicam os que não valem um teste. O auditor lê as justificativas."
      echo "resto_missed $resto_missed"
      echo "core_missed $core_missed"
      grep -v '^crates/core/' "$missed" || true
    } >"$baseline"
    echo "mutantes: baseline gravado ($resto_missed fora do core)"
    ;;
  *) echo "uso: mutantes.sh --conferir|--gravar|--placar" >&2; exit 2 ;;
esac
