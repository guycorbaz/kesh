#!/usr/bin/env bash
# Script shellcheck-scripts.sh — lance `shellcheck` sur les scripts de Kesh (#1500) : `scripts/*.sh`,
# `scripts/tests/*.sh`, `scripts/hooks/pre-commit` et `scripts/synology/*.sh`. Lancé par le job
# `backend` de la CI ; lançable seul. `scripts/test-fast.sh` ne l'appelle pas.
#
# Seuil : KESH_SHELLCHECK_SEVERITE (`warning` par défaut ; `error`, plus tolérant, ne retient que les erreurs).
# La version de `shellcheck` n'est pas figée : l'image du runner la choisit.

set -euo pipefail

cd "$(dirname "$0")/.."
command -v shellcheck >/dev/null || { echo "shellcheck introuvable (sudo apt install shellcheck)" >&2; exit 2; }
SEVERITE=${KESH_SHELLCHECK_SEVERITE:-warning}
shopt -s nullglob
FICHIERS=(scripts/*.sh scripts/tests/*.sh scripts/hooks/pre-commit scripts/synology/*.sh)
[ "${#FICHIERS[@]}" -gt 0 ] || { echo "aucun script trouvé" >&2; exit 2; }
exec shellcheck --severity="$SEVERITE" "${FICHIERS[@]}"
