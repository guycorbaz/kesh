#!/usr/bin/env bash
# ci-npm-audit.sh — audit npm du frontend, avec exceptions motivées (job « Audit des
# dépendances » de `.github/workflows/ci.yml`, docs/ci.md § « Audit des dépendances »).
#
# Échoue sur tout avis de sévérité `high` ou `critical` que `frontend/npm-audit-exceptions.txt`
# ne liste pas, sur une ligne d'exception mal formée, et — fermé — sur une sortie de
# `npm audit` illisible (réseau, registre) : jamais de vert faute d'avoir pu auditer.
# Une exception sans objet (l'avis a disparu) est signalée, sans échec.
#
# `npm audit` lit `package-lock.json` seul : ni `npm ci` ni `node_modules` ne sont requis.
#
# Usage : scripts/ci-npm-audit.sh [répertoire du frontend]   (défaut : frontend)
# Test   : NPM_AUDIT_JSON=<fichier> remplace l'appel à `npm audit` (scripts/tests/ci-npm-audit.test.sh).

set -euo pipefail
export LC_ALL=C

DIR="${1:-frontend}"
EXCEPTIONS="${NPM_AUDIT_EXCEPTIONS:-$DIR/npm-audit-exceptions.txt}"
command -v jq >/dev/null || { echo "::error::jq requis" >&2; exit 2; }
[ -f "$EXCEPTIONS" ] || { echo "::error::fichier d'exceptions introuvable : $EXCEPTIONS" >&2; exit 2; }

if [ -n "${NPM_AUDIT_JSON:-}" ]; then
  rapport=$(cat "$NPM_AUDIT_JSON")
else
  # `npm audit` sort en 1 dès qu'il trouve un avis : le code ne dit rien, le JSON dit tout.
  rapport=$(cd "$DIR" && npm audit --json 2>/dev/null) || true
fi
if ! jq -e '.metadata.vulnerabilities | type == "object"' >/dev/null 2>&1 <<<"$rapport"; then
  echo "::error::sortie de npm audit illisible — audit non fait" >&2
  printf '%s\n' "$rapport" | head -20 >&2
  exit 2
fi

# Exceptions : `<GHSA> | <issue> | non atteint : <preuve>`, commentaires `#` et lignes vides ignorés.
erreurs=0
exceptees=()
while IFS= read -r ligne; do
  case "$ligne" in ''|'#'*) continue ;; esac
  id=$(awk -F' *\\| *' '{print $1}' <<<"$ligne")
  issue=$(awk -F' *\\| *' '{print $2}' <<<"$ligne")
  raison=$(awk -F' *\\| *' '{print $3}' <<<"$ligne")
  if [[ ! "$id" =~ ^GHSA-[0-9a-z]{4}-[0-9a-z]{4}-[0-9a-z]{4}$ ]] || [ -z "$issue" ] \
     || [[ "$raison" != "non atteint : "?* ]]; then
    echo "::error::exception mal formée (attendu « GHSA | issue | non atteint : … ») : $ligne" >&2
    erreurs=$((erreurs + 1))
    continue
  fi
  exceptees+=("$id")
done < "$EXCEPTIONS"

# Avis high/critical : identifiant GHSA tiré de l'URL de chaque avis (`via` objet).
mapfile -t trouves < <(jq -r '
  [.vulnerabilities[].via[] | objects
   | select(.severity == "high" or .severity == "critical")
   | (.url | split("/") | last) + "\t" + .severity + "\t" + .title]
  | unique[]' <<<"$rapport")

for avis in "${trouves[@]}"; do
  id=${avis%%$'\t'*}
  if printf '%s\n' "${exceptees[@]}" | grep -qxF "$id"; then
    echo "excepté : $avis"
  else
    echo "::error::avis npm non excepté : $avis" >&2
    erreurs=$((erreurs + 1))
  fi
done

for id in "${exceptees[@]}"; do
  if ! printf '%s\n' "${trouves[@]}" | cut -f1 | grep -qxF "$id"; then
    echo "::warning::exception sans objet, à retirer de $EXCEPTIONS : $id"
  fi
done

echo "npm audit : $(jq -c '.metadata.vulnerabilities' <<<"$rapport")"
if [ "$erreurs" -gt 0 ]; then
  echo "npm audit : ÉCHEC ($erreurs)" >&2
  exit 1
fi
echo "npm audit : ok"
