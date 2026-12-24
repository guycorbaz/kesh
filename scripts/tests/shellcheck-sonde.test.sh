#!/usr/bin/env bash
# Test shellcheck-sonde.test.sh — la garde `shellcheck` voit : un script jetable qui porte `$@` sans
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

printf '%s\n' '#!/usr/bin/env bash' 'echo $@' > "$WORK/mauvais.sh"
printf '%s\n' '#!/usr/bin/env bash' 'echo "$@"' > "$WORK/propre.sh"

for seuil in error warning; do
  if shellcheck --severity="$seuil" "$WORK/mauvais.sh" >/dev/null 2>&1; then fail "seuil $seuil : \$@ sans guillemets accepté"; else ok "seuil $seuil : \$@ sans guillemets refusé"; fi
  if shellcheck --severity="$seuil" "$WORK/propre.sh" >/dev/null 2>&1; then ok "seuil $seuil : script propre accepté"; else fail "seuil $seuil : script propre refusé"; fi
done

# #1969 : la CI lance `scripts/shellcheck-scripts.sh` sans variable ; son seuil réel est donc sa valeur par défaut,
# qui doit rester `warning`. Sonde positive : la même vérification refuse une copie qui reviendrait à `error`.
SCRIPT="$(cd "$(dirname "$0")/.." && pwd)/shellcheck-scripts.sh"
DEFAUT='SEVERITE=${KESH_SHELLCHECK_SEVERITE:-warning}'
if /usr/bin/grep -qxF "$DEFAUT" "$SCRIPT"; then ok "seuil par défaut du script : warning"; else fail "seuil par défaut du script : plus warning"; fi
sed 's/:-warning}/:-error}/' "$SCRIPT" > "$WORK/copie.sh"
if /usr/bin/grep -qxF "$DEFAUT" "$WORK/copie.sh"; then fail "sonde : une copie au seuil error passe pour warning"; else ok "sonde : une copie au seuil error est refusée"; fi

echo
if [ "$ECHECS" -eq 0 ]; then echo "✅ aucune assertion en échec"; else echo "❌ $ECHECS assertion(s) en échec"; exit 1; fi
