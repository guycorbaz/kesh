#!/usr/bin/env bash
# manuel-identite.sh — preuve que les manuels de l'arbre de travail rendent le même texte
# et le même PDF qu'une référence git (story 77-0, #1507, D5).
#
# Usage, depuis la racine d'un dépôt : bash scripts/manuel-identite.sh <réf-git>
#   ex. bash scripts/manuel-identite.sh v0.24.0
#
# Côté référence : `git archive <réf> docs/manual`. Côté candidat : l'ARBRE DE TRAVAIL
# (fichiers suivis et non suivis non ignorés), pour voir une modification non commitée ou un
# chapitre neuf non suivi. Les deux côtés sont copiés dans un dossier temporaire hors du dépôt
# (`shared/` et `screenshots/` compris) et assemblés par `scripts/manuel-decoupe.py assembler`
# (une référence monolithique se rend telle quelle ; une référence déjà coupée aussi).
#
# Pour chacun des deux manuels (user-manual, admin-manual) présents des deux côtés :
#   1. texte source assemblé identique octet pour octet ;
#   2. PDF compilé avec les passes du Makefile (jusqu'à stabilisation) : `pdftotext -layout`
#      brut et aplati (`tr '\n' ' ' | tr -s ' '`) sans écart, même nombre de pages ;
#   3. `.toc` et `.out` identiques, mêmes paires `\newlabel` de `.aux`, et aucune ligne du
#      `.log` final candidat ne porte `Rerun to get|Rerun LaTeX|Please rerun|Label(s) may
#      have changed`, `There were undefined references` ni `multiply defined`.
#
# Codes : 0 identique, 1 écart (le diff est affiché), 2 emploi, outil manquant ou aucun
# manuel comparé. Jamais vert à vide : un manuel absent d'un seul côté est un écart, et au
# moins un manuel doit être comparé.
#
# Variables : XELATEX, PDFTOTEXT (outils, défaut xelatex et pdftotext) ;
# MANUEL_IDENTITE_GARDER=<dossier> garde les deux arbres compilés (sinon effacés) ;
# MANUEL_IDENTITE_MANUELS="user-manual admin-manual" restreint les manuels comparés.
#
# Ne tourne ni en CI (`ci.yml`) ni dans `scripts/gate-ci.sh` : la CI ne compile pas de LaTeX.
# La garde permanente est G29 (crates/kesh-api/tests/textes_coherents.rs).
set -uo pipefail
export LC_ALL=C.UTF-8

SCRIPTS_DIR=$(cd "$(dirname "$0")" && pwd -P)
DECOUPE=$SCRIPTS_DIR/manuel-decoupe.py
XELATEX=${XELATEX:-xelatex}
PDFTOTEXT=${PDFTOTEXT:-pdftotext}
MIN_PASSES=2
MAX_PASSES=6

usage() { echo "usage : $0 <réf-git>" >&2; exit 2; }
[ $# -eq 1 ] || usage
REF=$1
for outil in git python3 "$XELATEX" "$PDFTOTEXT" tar cmp diff md5sum; do
    command -v "$outil" >/dev/null 2>&1 || { echo "outil manquant : $outil" >&2; exit 2; }
done
[ -f "$DECOUPE" ] || { echo "script d'assemblage introuvable : $DECOUPE" >&2; exit 2; }
DEPOT=$(git rev-parse --show-toplevel 2>/dev/null) || { echo "pas dans un dépôt git" >&2; exit 2; }
git -C "$DEPOT" rev-parse --verify -q "$REF^{commit}" >/dev/null || { echo "référence inconnue : $REF" >&2; exit 2; }

W=$(mktemp -d "${TMPDIR:-/tmp}/manuel-identite.XXXXXX")
nettoyer() {
    if [ -n "${MANUEL_IDENTITE_GARDER:-}" ]; then
        mkdir -p "$MANUEL_IDENTITE_GARDER" && cp -a "$W/." "$MANUEL_IDENTITE_GARDER/"
    fi
    rm -rf "$W"
}
trap nettoyer EXIT

# Référence : l'arbre du commit.
mkdir -p "$W/ref" "$W/cand"
git -C "$DEPOT" archive "$REF" docs/manual | tar -x -C "$W/ref" \
    || { echo "extraction de $REF impossible" >&2; exit 2; }
# Candidat : l'arbre de travail (suivis existants + non suivis non ignorés).
( cd "$DEPOT" && git ls-files -z -co --exclude-standard docs/manual \
    | while IFS= read -r -d '' f; do [ -f "$f" ] && printf '%s\0' "$f"; done \
    | tar -c --null -T - ) | tar -x -C "$W/cand" \
    || { echo "copie de l'arbre de travail impossible" >&2; exit 2; }

ECARTS=0
ecart() { echo "  ÉCART  $*"; ECARTS=$((ECARTS + 1)); }
ok() { echo "  OK     $*"; }

# Compile <dossier fr> <base> avec les passes du Makefile ; rend 0 si stable.
compiler() {
    local dir=$1 b=$2 n=0 prev='' cur
    while :; do
        n=$((n + 1))
        ( cd "$dir" && "$XELATEX" -interaction=nonstopmode -halt-on-error -file-line-error \
            -output-directory=. "$b.tex" >/dev/null 2>&1 ) \
            || { echo "  xelatex a échoué ($dir/$b.tex, passe $n) :" >&2; tail -20 "$dir/$b.log" >&2; return 1; }
        cur=$(cat "$dir/$b.aux" "$dir/$b.toc" "$dir/$b.out" 2>/dev/null | md5sum)
        if [ "$n" -ge "$MIN_PASSES" ] && [ "$cur" = "$prev" ] \
            && ! grep -qE 'Rerun to get|Rerun LaTeX|Please rerun|Label\(s\) may have changed' "$dir/$b.log"; then
            echo "    $dir/$b.pdf : $n passes, stable"
            return 0
        fi
        [ "$n" -ge "$MAX_PASSES" ] && { echo "  $b instable après $n passes" >&2; return 1; }
        prev=$cur
    done
}

comparer() {  # <nom> <fichier a> <fichier b> : diff affiché si écart
    if [ ! -e "$2" ] && [ ! -e "$3" ]; then ok "$1 (absent des deux côtés)"; return; fi
    if cmp -s "$2" "$3"; then ok "$1"; return; fi
    ecart "$1"
    # Diff borné en lignes et en largeur ; le texte aplati tenant sur une seule ligne, on
    # montre aussi les deux côtés autour du premier octet qui diffère.
    diff "$2" "$3" | head -40 | cut -c1-300
    local o
    o=$(cmp "$2" "$3" 2>/dev/null | grep -oE 'byte [0-9]+' | grep -oE '[0-9]+')
    if [ -n "$o" ]; then
        local d=$((o > 120 ? o - 120 : 1))
        echo "    premier écart à l'octet $o :"
        echo "    référence : …$(tail -c +"$d" "$2" | head -c 240 | tr '\n' ' ')…"
        echo "    candidat  : …$(tail -c +"$d" "$3" | head -c 240 | tr '\n' ' ')…"
    fi
}

COMPARES=0
for m in ${MANUEL_IDENTITE_MANUELS:-user-manual admin-manual}; do
    R=$W/ref/docs/manual/fr C=$W/cand/docs/manual/fr
    if [ ! -f "$R/$m.tex" ] && [ ! -f "$C/$m.tex" ]; then
        continue
    fi
    echo "== $m"
    if [ ! -f "$R/$m.tex" ] || [ ! -f "$C/$m.tex" ]; then
        ecart "$m.tex présent d'un seul côté"; continue
    fi
    COMPARES=$((COMPARES + 1))
    # 1. Texte source assemblé.
    python3 -I "$DECOUPE" assembler "$R/$m.tex" > "$W/$m.ref.assemble.tex" || { ecart "assemblage de la référence"; continue; }
    python3 -I "$DECOUPE" assembler "$C/$m.tex" > "$W/$m.cand.assemble.tex" || { ecart "assemblage du candidat"; continue; }
    comparer "1. texte source assemblé ($(wc -c < "$W/$m.cand.assemble.tex") octets)" "$W/$m.ref.assemble.tex" "$W/$m.cand.assemble.tex"
    # 2. PDF.
    compiler "$R" "$m" || { ecart "compilation de la référence"; continue; }
    compiler "$C" "$m" || { ecart "compilation du candidat"; continue; }
    for c in R C; do
        d=${!c}
        "$PDFTOTEXT" -layout "$d/$m.pdf" "$W/$m.$c.brut.txt"
        tr '\n' ' ' < "$W/$m.$c.brut.txt" | tr -s ' ' > "$W/$m.$c.aplati.txt"
        grep -o $'\f' "$W/$m.$c.brut.txt" | wc -l > "$W/$m.$c.pages"
        grep -E '^\\newlabel' "$d/$m.aux" | sort -u > "$W/$m.$c.newlabel"
    done
    comparer "2. pdftotext -layout aplati" "$W/$m.R.aplati.txt" "$W/$m.C.aplati.txt"
    comparer "2. pdftotext -layout brut" "$W/$m.R.brut.txt" "$W/$m.C.brut.txt"
    comparer "2. nombre de pages ($(cat "$W/$m.C.pages"))" "$W/$m.R.pages" "$W/$m.C.pages"
    # 3. Références.
    comparer "3. .toc" "$R/$m.toc" "$C/$m.toc"
    comparer "3. .out" "$R/$m.out" "$C/$m.out"
    comparer "3. \\newlabel ($(wc -l < "$W/$m.C.newlabel") paires)" "$W/$m.R.newlabel" "$W/$m.C.newlabel"
    if grep -nE 'Rerun to get|Rerun LaTeX|Please rerun|Label\(s\) may have changed|There were undefined references|multiply defined' "$C/$m.log"; then
        ecart "3. motifs au .log final du candidat"
    else
        ok "3. .log final sans motif de reprise, de référence indéfinie ni de doublon"
    fi
done

echo
if [ "$COMPARES" -eq 0 ] && [ "$ECARTS" -eq 0 ]; then
    echo "VERDICT : aucun manuel comparé (rien à prouver) — emploi" >&2
    exit 2
fi
if [ "$ECARTS" -eq 0 ]; then
    echo "VERDICT : IDENTIQUE à $REF ($COMPARES manuel(s) : texte assemblé, PDF, références)"
    exit 0
fi
echo "VERDICT : ÉCART avec $REF ($ECARTS écart(s) sur $COMPARES manuel(s))"
exit 1
