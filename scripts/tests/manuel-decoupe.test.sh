#!/usr/bin/env bash
# manuel-decoupe.test.sh — éprouve `scripts/manuel-decoupe.py` (story 77-0, #1507, D4) sur un
# dossier fabriqué sous `mktemp -d` : coupe puis assemblage = identité octet pour octet,
# fichier sans saut de ligne final, refus de `recouper` (marqueur de conflit, nombre de
# `\section` changé, `\section` sans bannière), assemblage d'un chapitre absent.
#
# Lançable seul : `bash scripts/tests/manuel-decoupe.test.sh` (python3 seul ; ni LaTeX ni git).
# Ne tourne pas en CI : la garde permanente est G29.

set -uo pipefail
export LC_ALL=C.UTF-8

SCRIPTS_DIR="$(cd "$(dirname "$0")/.." && pwd)"
DECOUPE="$SCRIPTS_DIR/manuel-decoupe.py"
WORK=$(mktemp -d "${TMPDIR:-/tmp}/manuel-decoupe-test.XXXXXX")
trap 'rm -rf "$WORK"' EXIT

ECHECS=0
fail() { echo "    ✗ $*"; ECHECS=$((ECHECS + 1)); }
ok() { echo "    ✓ $*"; }
dp() { python3 -I "$DECOUPE" "$@"; }

D=$WORK/r
mkdir -p "$D/docs/manual/fr"
printf '# essai\nadministration/un\nadministration/deux\nadministration/trois\n' > "$D/docs/manual/chapitres.txt"
M=$D/docs/manual/fr/admin-manual.tex
# Le deuxième chapitre finit sans ligne vide (comme utilisateur/facturation), espaces de fin
# de ligne conservés.
printf '%s\n' '\documentclass{article}' '\begin{document}' '\clearpage' '' \
    '%%── un' '\section{Un}' 'texte un  ' '' \
    '%%── deux' '  \section{Deux}' 'texte deux' \
    '%%── trois' '\section{Trois}' 'texte trois' '' '\clearpage' '' '\end{document}' > "$M"
cp "$M" "$WORK/monolithe.tex"

echo "== couper puis assembler"
dp couper administration --racine "$D" >/dev/null; c=$?
[ "$c" = 0 ] && ok "couper : code 0" || fail "couper : code $c"
[ "$(ls "$D/docs/manual/fr/chapitres/administration")" = "$(printf 'deux.tex\ntrois.tex\nun.tex')" ] \
    && ok "trois fichiers nommés par la liste" || fail "noms des fichiers"
! grep -q '\\section' "$M" && ok "le maître ne porte plus de \\section" || fail "\\section restant au maître"
[ "$(grep -c '^\\input{chapitres/administration/' "$M")" = 3 ] && ok "trois lignes \\input" || fail "lignes \\input"
dp assembler "$M" > "$WORK/assemble.tex"
cmp -s "$WORK/assemble.tex" "$WORK/monolithe.tex" && ok "assemblage = monolithe, octet pour octet" || fail "assemblage différent"
[ "$(tail -c 11 "$D/docs/manual/fr/chapitres/administration/deux.tex")" = "texte deux" ] \
    && ok "deux.tex finit par le saut de ligne de sa dernière ligne, sans ligne vide" || fail "fin de deux.tex"
dp assembler "$WORK/monolithe.tex" | cmp -s - "$WORK/monolithe.tex" && ok "un monolithe s'assemble tel quel" || fail "monolithe"

echo "== recouper"
dp recouper administration "$WORK/monolithe.tex" --racine "$D" >/dev/null && dp assembler "$M" | cmp -s - "$WORK/monolithe.tex" \
    && ok "recouper redonne le même découpage" || fail "recouper"
sed 's/^texte deux$/texte deux modifié/' "$WORK/monolithe.tex" > "$WORK/fusion.tex"
dp recouper administration "$WORK/fusion.tex" --racine "$D" >/dev/null && dp assembler "$M" | cmp -s - "$WORK/fusion.tex" \
    && grep -q 'modifié' "$D/docs/manual/fr/chapitres/administration/deux.tex" \
    && ok "recouper redistribue un changement dans son chapitre" || fail "redistribution"
for cas in conflit section banniere; do
    case $cas in
        conflit) sed 's/^texte deux$/<<<<<<< HEAD\ntexte deux\n=======\ntexte 2\n>>>>>>> b/' "$WORK/monolithe.tex" > "$WORK/x.tex" ;;
        section) sed 's/^texte trois$/texte trois\n%%── quatre\n\\section{Quatre}/' "$WORK/monolithe.tex" > "$WORK/x.tex" ;;
        banniere) sed '/^%%── deux$/d' "$WORK/monolithe.tex" > "$WORK/x.tex" ;;
    esac
    cp "$M" "$WORK/maitre.avant"
    dp recouper administration "$WORK/x.tex" --racine "$D" >/dev/null 2>"$WORK/err"; c=$?
    [ "$c" = 2 ] && cmp -s "$M" "$WORK/maitre.avant" && ok "refus ($cas) : code 2, rien d'écrit ($(head -c 70 "$WORK/err"))" \
        || fail "refus ($cas) : code $c"
done
printf 'administration/un\r\nadministration/deux\r\nadministration/trois\r\n' > "$WORK/crlf"
cp "$D/docs/manual/chapitres.txt" "$WORK/liste.sauve" && cp "$WORK/crlf" "$D/docs/manual/chapitres.txt"
dp recouper administration "$WORK/monolithe.tex" --racine "$D" >/dev/null 2>&1; c=$?
[ "$c" = 2 ] && ok "liste en CRLF refusée" || fail "liste CRLF : code $c"
cp "$WORK/liste.sauve" "$D/docs/manual/chapitres.txt"

echo "== une ligne \\input en CRLF n'est pas reconnue (même règle que l'assembleur Rust)"
sed 's#^\\input{chapitres/administration/deux}$#\\input{chapitres/administration/deux}\r#' "$M" > "$WORK/maitre-crlf.tex"
cp "$WORK/maitre-crlf.tex" "$D/docs/manual/fr/maitre-crlf.tex"
dp assembler "$D/docs/manual/fr/maitre-crlf.tex" > "$WORK/crlf-assemble.tex"
grep -q $'^\\\\input{chapitres/administration/deux}\r$' "$WORK/crlf-assemble.tex" && ! grep -q '^texte deux$' "$WORK/crlf-assemble.tex" \
    && ok "ligne \\input en CRLF laissée telle quelle, non remplacée" || fail "ligne \\input en CRLF remplacée"
rm "$D/docs/manual/fr/maitre-crlf.tex"

echo "== monolithe absent : refus, code 2"
dp recouper administration "$WORK/absent.tex" --racine "$D" >/dev/null 2>"$WORK/err"; c=$?
[ "$c" = 2 ] && grep -q 'lecture impossible' "$WORK/err" && ok "recouper sur un fichier absent : code 2" || fail "fichier absent : code $c"
dp couper administration --racine "$WORK/nulle-part" >/dev/null 2>&1; c=$?
[ "$c" = 2 ] && ok "couper sans maître : code 2" || fail "couper sans maître : code $c"

echo "== assembler un chapitre absent"
rm "$D/docs/manual/fr/chapitres/administration/trois.tex"
dp assembler "$M" >/dev/null 2>&1; c=$?
[ "$c" = 2 ] && ok "chapitre absent : code 2" || fail "chapitre absent : code $c"
mkdir "$D/docs/manual/fr/chapitres/administration/trois.tex"
dp assembler "$M" >/dev/null 2>"$WORK/err"; c=$?
[ "$c" = 2 ] && grep -q 'illisible' "$WORK/err" && ok "chapitre illisible (un dossier) : code 2" || fail "chapitre illisible : code $c"
rmdir "$D/docs/manual/fr/chapitres/administration/trois.tex"
dp assembler "$WORK/maitre-absent.tex" >/dev/null 2>"$WORK/err"; c=$?
[ "$c" = 2 ] && grep -q 'lecture impossible' "$WORK/err" && ok "maître absent : code 2" || fail "maître absent : code $c"

echo "== découpe sur \\n seul (comme le Rust) : un \\r isolé ne coupe pas la ligne"
# bytes.splitlines couperait après le \r et prendrait la suite pour une ligne \input.
printf 'x\r\\input{chapitres/administration/un}\nfin\n' > "$D/docs/manual/fr/maitre-cr.tex"
dp assembler "$D/docs/manual/fr/maitre-cr.tex" | cmp -s - "$D/docs/manual/fr/maitre-cr.tex" \
    && ok "ligne qui porte un \\r isolé laissée telle quelle (non prise pour un \\input)" || fail "ligne à \\r coupée"
rm "$D/docs/manual/fr/maitre-cr.tex"

echo
if [ "$ECHECS" -eq 0 ]; then echo "manuel-decoupe.test.sh : VERT"; exit 0; fi
echo "manuel-decoupe.test.sh : ROUGE ($ECHECS échec(s))"; exit 1
