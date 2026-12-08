#!/usr/bin/env bash
# shellcheck-sonde.test.sh — la garde `shellcheck` voit : un script jetable qui porte `$@` sans
# guillemets (SC2068, niveau « error ») est refusé aux seuils `error` et `warning`, un script
# propre passe (#1500). SC2086 ne convient pas : shellcheck l'émet au niveau « info », que les
# deux seuils ignorent. Lancé par le job `backend` de la CI, avant l'analyse des scripts.
# Sans `shellcheck`, le test s'arrête en code 2 : il n'a rien éprouvé.

set -euo pipefail

command -v shellcheck >/dev/null || { echo "shellcheck introuvable : test non éprouvé" >&2; exit 2; }
WORK=$(mktemp -d "${TMPDIR:-/tmp}/shellcheck-sonde.XXXXXX")
trap 'rm -rf "$WORK"' EXIT

ECHECS=0
fail() { echo "    ✗ $*"; ECHECS=$((ECHECS + 1)); }
ok()   { echo "    ✓ $*"; }

printf '%s\n' '#!/usr/bin/env bash' 'f() { g $@; }' 'f' > "$WORK/mauvais.sh"
printf '%s\n' '#!/usr/bin/env bash' 'f() { g "$@"; }' 'f' > "$WORK/propre.sh"

for seuil in error warning; do
  if shellcheck --severity="$seuil" "$WORK/mauvais.sh" >/dev/null 2>&1; then fail "seuil $seuil : \$@ sans guillemets accepté"; else ok "seuil $seuil : \$@ sans guillemets refusé"; fi
  if shellcheck --severity="$seuil" "$WORK/propre.sh" >/dev/null 2>&1; then ok "seuil $seuil : script propre accepté"; else fail "seuil $seuil : script propre refusé"; fi
done

echo
if [ "$ECHECS" -eq 0 ]; then echo "✅ aucune assertion en échec"; else echo "❌ $ECHECS assertion(s) en échec"; exit 1; fi
