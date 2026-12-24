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

echo "== sans --label : premier \\section du fichier (étiqueté ou non)"
printf '%s\n' '%%── import' '\section{Import}\label{sec:import}' '' \
    'Le fichier arrive.' 'Il est lu.' '' > "$FR/chapitres/utilisateur/import.tex"
printf '%s\n' '%%── carnet' '\section{Carnet}' '' \
    'Le contact est créé.' 'Il est classé.' 'Il est cherché.' '' > "$FR/chapitres/utilisateur/carnet.tex"
printf '%s\n' '%%── vide' 'Pas de section ici.' > "$FR/chapitres/utilisateur/sans-section.tex"
c=$(lc mesure "$FR/chapitres/utilisateur/import.tex")
[ "$c" = 0 ] && grep -q '^phrases *: 2$' "$WORK/sortie" && ok "chapitre étiqueté autre que sec:facturation : 2 phrases (code 0)" \
    || { fail "import sans --label : code $c"; sed 's/^/      /' "$WORK/sortie"; }
c=$(lc mesure "$FR/chapitres/utilisateur/carnet.tex")
[ "$c" = 0 ] && grep -q '^phrases *: 3$' "$WORK/sortie" && ok "chapitre sans étiquette : 3 phrases (code 0)" \
    || { fail "carnet sans --label : code $c"; sed 's/^/      /' "$WORK/sortie"; }
c=$(lc mesure "$FR/chapitres/utilisateur/facturation.tex")
[ "$c" = 0 ] && grep -q '^phrases *: 1$' "$WORK/sortie" && ok "le pilote sans --label : 1 phrase, comme avec --label" \
    || { fail "facturation sans --label : code $c"; sed 's/^/      /' "$WORK/sortie"; }
for cmd in glossaire structure; do
    c=$(lc "$cmd" "$FR/chapitres/utilisateur/carnet.tex")
    grep -q "^\(entrées du glossaire\|sous-sections\)" "$WORK/sortie" && ok "$cmd sans --label sur un chapitre sans étiquette : bilan imprimé" \
        || { fail "$cmd sans --label : code $c"; sed 's/^/      /' "$WORK/sortie"; }
done
printf '%s\n' '% \section{Fantôme}' 'Une phrase hors chapitre.' '' '\section{Réel}' '' \
    'Le réel compte.' 'Il compte deux fois.' '' > "$FR/chapitres/utilisateur/commente.tex"
printf '%s\n' '\section*{Annexe}' '' 'Une seule phrase ici.' '' > "$FR/chapitres/utilisateur/etoile.tex"
c=$(lc mesure "$FR/chapitres/utilisateur/commente.tex")
[ "$c" = 0 ] && grep -q '^phrases *: 2$' "$WORK/sortie" && ok "un \\section commenté ne compte pas : le chapitre part du vrai (2 phrases)" \
    || { fail "section commentée : code $c"; sed 's/^/      /' "$WORK/sortie"; }
c=$(lc mesure "$FR/chapitres/utilisateur/etoile.tex")
[ "$c" = 0 ] && grep -q '^phrases *: 1$' "$WORK/sortie" && ok "\\section* ouvre un chapitre (1 phrase)" \
    || { fail "section étoilée : code $c"; sed 's/^/      /' "$WORK/sortie"; }
c=$(lc mesure "$FR/chapitres/utilisateur/sans-section.tex")
[ "$c" = 2 ] && grep -q 'aucun .section' "$WORK/sortie" && ok "fichier sans \\section : code 2, message clair" \
    || { fail "sans \\section : code $c"; sed 's/^/      /' "$WORK/sortie"; }
c=$(lc mesure "$FR/user-manual.tex")
[ "$c" = 2 ] && grep -q "$FR/chapitres" "$WORK/sortie" && ok "le maître sans --label reste refusé (code 2)" \
    || { fail "maître sans --label : code $c"; sed 's/^/      /' "$WORK/sortie"; }

echo "== structure : tous les marqueurs d'une ligne"
printf '%s\n' '\section{Marques}' '\subsection{A}' 'Texte. % R910 R1009' 'Autre. % R1610b' '' > "$FR/chapitres/utilisateur/marques.tex"
c=$(lc structure "$FR/chapitres/utilisateur/marques.tex")
grep -q 'marqueurs de règle distincts : 3$' "$WORK/sortie" && ok "trois marqueurs lus sur deux lignes (dont quatre chiffres et suffixe)" \
    || { fail "marqueurs : code $c"; sed 's/^/      /' "$WORK/sortie"; }

echo
if [ "$ECHECS" -eq 0 ]; then echo "langage-clair.test.sh : VERT"; exit 0; fi
echo "langage-clair.test.sh : ROUGE ($ECHECS échec(s))"; exit 1
