#!/usr/bin/env bash
# ci-npm-audit.test.sh — éprouve `scripts/ci-npm-audit.sh` sur des rapports `npm audit`
# factices (NPM_AUDIT_JSON) et des fichiers d'exceptions sous `mktemp -d`, sans réseau.
# Lancé par le job `audit` de la CI avant l'audit réel ; lançable seul :
# `bash scripts/tests/ci-npm-audit.test.sh`.

set -euo pipefail
export LC_ALL=C

SCRIPT="$(cd "$(dirname "$0")/.." && pwd)/ci-npm-audit.sh"
[ -f "$SCRIPT" ] || { echo "script introuvable : $SCRIPT" >&2; exit 2; }

WORK=$(mktemp -d "${TMPDIR:-/tmp}/ci-npm-audit-test.XXXXXX")
trap 'rm -rf "$WORK"' EXIT

ECHECS=0
fail() { echo "    ✗ $*"; ECHECS=$((ECHECS + 1)); }
ok()   { echo "    ✓ $*"; }

# Un rapport : un avis `high` (GHSA-aaaa-bbbb-cccc) et un `moderate` (GHSA-dddd-eeee-ffff).
cat > "$WORK/rapport.json" <<'EOF'
{"vulnerabilities":{"pkg":{"name":"pkg","severity":"high","via":[
  {"source":1,"severity":"high","title":"Haute","url":"https://github.com/advisories/GHSA-aaaa-bbbb-cccc"},
  {"source":2,"severity":"moderate","title":"Moyenne","url":"https://github.com/advisories/GHSA-dddd-eeee-ffff"},
  "autre"]}},
 "metadata":{"vulnerabilities":{"info":0,"low":0,"moderate":1,"high":1,"critical":0,"total":2}}}
EOF

# cas <nom> <code attendu> <motif attendu dans la sortie> <contenu des exceptions> [rapport]
cas() {
  local nom=$1 attendu=$2 motif=$3 exc=$4 rapport=${5:-$WORK/rapport.json} code=0 sortie
  printf '%s\n' "$exc" > "$WORK/exc.txt"
  sortie=$(NPM_AUDIT_JSON="$rapport" NPM_AUDIT_EXCEPTIONS="$WORK/exc.txt" bash "$SCRIPT" "$WORK" 2>&1) || code=$?
  if [ "$code" = "$attendu" ] && grep -qF -- "$motif" <<<"$sortie"; then
    ok "$nom (code $code)"
  else
    fail "$nom : code $code (attendu $attendu), sortie :"; printf '%s\n' "$sortie" | sed 's/^/        /'
  fi
}

echo "ci-npm-audit.sh"
cas "avis high excepté → vert" 0 "excepté : GHSA-aaaa-bbbb-cccc" \
  "GHSA-aaaa-bbbb-cccc | #1 | non atteint : preuve"
cas "avis high non excepté → rouge" 1 "avis npm non excepté : GHSA-aaaa-bbbb-cccc" \
  "# aucune exception"
cas "un avis moderate n'exige pas d'exception" 0 "npm audit : ok" \
  "GHSA-aaaa-bbbb-cccc | #1 | non atteint : preuve"
cas "raison sans « non atteint : » → rouge" 1 "exception mal formée" \
  "GHSA-aaaa-bbbb-cccc | #1 | on verra"
cas "issue absente → rouge" 1 "exception mal formée" \
  "GHSA-aaaa-bbbb-cccc |  | non atteint : preuve"
cas "exception sans objet → avertissement, vert" 0 "exception sans objet, à retirer" \
  "$(printf '%s\n' 'GHSA-aaaa-bbbb-cccc | #1 | non atteint : preuve' 'GHSA-zzzz-zzzz-zzzz | #2 | non atteint : preuve')"
printf 'npm ERR! network\n' > "$WORK/illisible.json"
cas "sortie de npm audit illisible → rouge (fermé)" 2 "audit non fait" \
  "GHSA-aaaa-bbbb-cccc | #1 | non atteint : preuve" "$WORK/illisible.json"

if [ "$ECHECS" -gt 0 ]; then echo "ÉCHEC : $ECHECS cas"; exit 1; fi
echo "ok"
