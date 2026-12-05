#!/usr/bin/env bash
# langage-clair.test.sh — éprouve `scripts/langage-clair.py` sur un manuel fabriqué coupé en
# chapitres (story 77-0, #1507, D8) : le glossaire se lit dans
# `chapitres/utilisateur/annexes.tex` (et non dans le fichier mesuré), `--glossaire` le
# remplace, et un fichier maître est refusé en code 2 avec le dossier des chapitres.
#
# Lançable seul : `bash scripts/tests/langage-clair.test.sh` (python3 seul). Ne tourne pas
# en CI. `LANGAGE_CLAIR=<script>` éprouve une autre version du script (preuve du rouge).

set -uo pipefail
export LC_ALL=C.UTF-8

SCRIPTS_DIR="$(cd "$(dirname "$0")/.." && pwd)"
SCRIPT="${LANGAGE_CLAIR:-$SCRIPTS_DIR/langage-clair.py}"
WORK=$(mktemp -d "${TMPDIR:-/tmp}/langage-clair-test.XXXXXX")
trap 'rm -rf "$WORK"' EXIT

ECHECS=0
fail() { echo "    ✗ $*"; ECHECS=$((ECHECS + 1)); }
ok() { echo "    ✓ $*"; }
lc() { python3 -I "$SCRIPT" "$@" >"$WORK/sortie" 2>&1; echo $?; }

FR=$WORK/fr
mkdir -p "$FR/chapitres/utilisateur" "$FR/chapitres/administration"
printf '%s\n' '\begin{document}' '\input{chapitres/utilisateur/facturation}' \
    '\input{chapitres/utilisateur/annexes}' '\clearpage' '\end{document}' > "$FR/user-manual.tex"
printf '%s\n' '%%── facturation' '\section{Facturation}\label{sec:facturation}' '' \
    'Le client douteux paie sa facture.' '' > "$FR/chapitres/utilisateur/facturation.tex"
printf '%s\n' '%%── annexes' '\section{Annexes}' \
    '\subsection{Glossaire comptable}\label{sec:glossaire-comptable}' \
    '\keshterme{débiteur}{qui doit}{client douteux}' > "$FR/chapitres/utilisateur/annexes.tex"
cp "$FR/chapitres/utilisateur/annexes.tex" "$WORK/autre-annexe.tex"
printf '%s\n' '%%── annexes' '\section{Annexes}' 'Aucun glossaire ici.' > "$FR/chapitres/administration/annexes.tex"

echo "== glossaire sur un chapitre"
c=$(lc glossaire "$FR/chapitres/utilisateur/facturation.tex" --label sec:facturation)
[ "$c" = 1 ] && grep -q 'entrées du glossaire : 1 ; termes à éviter trouvés : 1' "$WORK/sortie" \
    && ok "glossaire lu dans utilisateur/annexes.tex, terme à éviter trouvé (code 1)" \
    || { fail "glossaire : code $c"; sed 's/^/      /' "$WORK/sortie"; }
rm "$FR/chapitres/utilisateur/annexes.tex"
c=$(lc glossaire "$FR/chapitres/utilisateur/facturation.tex" --label sec:facturation --glossaire "$WORK/autre-annexe.tex")
[ "$c" = 1 ] && grep -q 'entrées du glossaire : 1' "$WORK/sortie" && ok "--glossaire désigne le fichier" \
    || { fail "--glossaire : code $c"; sed 's/^/      /' "$WORK/sortie"; }
cp "$WORK/autre-annexe.tex" "$FR/chapitres/utilisateur/annexes.tex"

echo "== mesure et structure sur un chapitre"
c=$(lc mesure "$FR/chapitres/utilisateur/facturation.tex" --label sec:facturation)
[ "$c" = 0 ] && grep -q '^phrases *: 1$' "$WORK/sortie" && ok "mesure : une phrase (code 0)" \
    || { fail "mesure : code $c"; sed 's/^/      /' "$WORK/sortie"; }

echo "== un maître est refusé"
for cmd in mesure glossaire structure; do
    c=$(lc "$cmd" "$FR/user-manual.tex" --label sec:facturation)
    [ "$c" = 2 ] && grep -q "$FR/chapitres" "$WORK/sortie" && ok "$cmd sur le maître : code 2, dossier des chapitres nommé" \
        || { fail "$cmd sur le maître : code $c"; sed 's/^/      /' "$WORK/sortie"; }
done

echo
if [ "$ECHECS" -eq 0 ]; then echo "langage-clair.test.sh : VERT"; exit 0; fi
echo "langage-clair.test.sh : ROUGE ($ECHECS échec(s))"; exit 1
