#!/usr/bin/env bash
# manuel-identite.test.sh — éprouve `scripts/manuel-identite.sh` (story 77-0, #1507, D5) sur
# un mini-dépôt git RÉEL sous `mktemp -d` : un maître monolithique de deux chapitres, coupé
# par `scripts/manuel-decoupe.py`, compilé par xelatex.
#
# Lançable seul : `bash scripts/tests/manuel-identite.test.sh`. Exige xelatex et pdftotext.
# Ne tourne pas en CI (la CI ne compile pas de LaTeX) : c'est dit dans l'en-tête du script.
#
# Cas : référence = arbre (0, non un témoin : vrai par construction) ; après la coupe, non
# commitée (0) ; un mot changé dans un chapitre, sans commit (1) ; un `\input` retiré du
# maître (1) ; xelatex absent (2) ; référence inconnue (2).

set -uo pipefail
export LC_ALL=C.UTF-8

SCRIPTS_DIR="$(cd "$(dirname "$0")/.." && pwd)"
SCRIPT="$SCRIPTS_DIR/manuel-identite.sh"
DECOUPE="$SCRIPTS_DIR/manuel-decoupe.py"
WORK=$(mktemp -d "${TMPDIR:-/tmp}/manuel-identite-test.XXXXXX")
trap 'rm -rf "$WORK"' EXIT

ECHECS=0
fail() { echo "    ✗ $*"; ECHECS=$((ECHECS + 1)); }
ok() { echo "    ✓ $*"; }
g() { git -c user.name=Test -c user.email=test@example.invalid -c init.defaultBranch=main -c commit.gpgsign=false "$@"; }

D=$WORK/depot
mkdir -p "$D/docs/manual/fr"
cat > "$D/docs/manual/chapitres.txt" <<'EOF'
# liste d'essai
utilisateur/alpha
utilisateur/beta
EOF
cat > "$D/docs/manual/fr/user-manual.tex" <<'EOF'
\documentclass{article}
\usepackage{hyperref}
\begin{document}
\tableofcontents
\clearpage

%%─────────────────────────────
\section{Alpha}\label{sec:alpha}
Texte du premier chapitre, qui renvoie au second (\ref{sec:beta}).

%%─────────────────────────────
\section{Beta}\label{sec:beta}
Texte du second chapitre, qui renvoie au premier (\ref{sec:alpha}).

\clearpage

\end{document}
EOF
g -C "$D" init -q && g -C "$D" add -A && g -C "$D" commit -qm base && g -C "$D" tag ref

lancer() { (cd "$D" && bash "$SCRIPT" "$@" >"$WORK/sortie" 2>&1); echo $?; }
attendre() {  # <libellé> <code attendu> <code obtenu>
    if [ "$2" = "$3" ]; then ok "$1 : code $3"; else fail "$1 : code $3, attendu $2"; sed 's/^/      /' "$WORK/sortie" | tail -30; fi
}

echo "== manuel-identite.sh"
attendre "référence = arbre non coupé (vrai par construction, pas un témoin)" 0 "$(lancer ref)"
python3 -I "$DECOUPE" couper utilisateur --racine "$D" >/dev/null || fail "coupe du dépôt d'essai"
[ "$(ls "$D/docs/manual/fr/chapitres/utilisateur" | wc -l)" = 2 ] && ok "deux chapitres écrits" || fail "chapitres écrits"
attendre "coupe non commitée (chapitres non suivis)" 0 "$(lancer ref)"
grep -q 'VERDICT : IDENTIQUE' "$WORK/sortie" && ok "ligne de verdict IDENTIQUE" || fail "ligne de verdict"

cp "$D/docs/manual/fr/chapitres/utilisateur/beta.tex" "$WORK/beta.sauve"
sed -i 's/second chapitre/deuxième chapitre/' "$D/docs/manual/fr/chapitres/utilisateur/beta.tex"
attendre "un mot changé dans un chapitre, non commité" 1 "$(lancer ref)"
grep -q '1. texte source assemblé' "$WORK/sortie" && grep -q 'ÉCART  2. pdftotext' "$WORK/sortie" \
    && ok "écart vu au texte assemblé et au PDF" || fail "écart du texte et du PDF"
cp "$WORK/beta.sauve" "$D/docs/manual/fr/chapitres/utilisateur/beta.tex"
touch "$D/docs/manual/fr/chapitres/utilisateur/beta.tex"
attendre "chapitre restauré" 0 "$(lancer ref)"

cp "$D/docs/manual/fr/user-manual.tex" "$WORK/maitre.sauve"
sed -i '/^\\input{chapitres\/utilisateur\/beta}$/d' "$D/docs/manual/fr/user-manual.tex"
attendre "un \\input retiré du maître" 1 "$(lancer ref)"
cp "$WORK/maitre.sauve" "$D/docs/manual/fr/user-manual.tex"
touch "$D/docs/manual/fr/user-manual.tex"

attendu_absent=$(cd "$D" && XELATEX=xelatex-absent-pour-test bash "$SCRIPT" ref >"$WORK/sortie" 2>&1; echo $?)
attendre "xelatex absent" 2 "$attendu_absent"
attendre "référence inconnue" 2 "$(lancer pas-de-telle-ref)"

echo
if [ "$ECHECS" -eq 0 ]; then echo "manuel-identite.test.sh : VERT"; exit 0; fi
echo "manuel-identite.test.sh : ROUGE ($ECHECS échec(s))"; exit 1
