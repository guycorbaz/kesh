#!/usr/bin/env bash
# controle-milestones.sh — montre les écarts entre un milestone GitHub et les issues que citent les
# commits d'une plage (et le corps d'une PR). Sert avant chaque release et à la rétrospective.
#
# Il MONTRE, il ne juge pas : le milestone et l'état affichés suffisent au lecteur. Il ne fait que
# LIRE GitHub (`gh issue list`, `gh api` en GET, `gh pr view`) : aucune option n'écrit.
#
# Usage : scripts/controle-milestones.sh <milestone> <borne>..<tête> [--pr <N>]
#         scripts/controle-milestones.sh v0.30.0 v0.29.0..HEAD --pr 2300
#
# Trois listes, chacune avec son nombre :
#   A  issues citées, dont le milestone n'est pas celui demandé ;
#   B  issues au milestone demandé, ouvertes ou que rien ne cite ;
#   C  issues fermées depuis la borne, que rien ne cite, sans milestone ou à « Plus tard ».
#
# Une issue est citée si son numéro suit `refs` ou un mot-clé de fermeture (CLAUDE.md § « Issue
# Tracking Rule »), listes comprises (« refs #1, #2 », « refs #1 #2 »). Un numéro cité sans mot-clé
# n'est pas vu ; « (#2250) » en fin de titre est la PR.
#
# Codes de sortie : 0, toutes les lectures ont abouti, quel que soit le contenu des listes ;
#   2, panne (argument, outil, lecture, milestone ou plage inconnus, plage vide, liste tronquée) — et
#   AUCUNE liste : un résultat partiel passerait pour un contrôle.
#
# Test : scripts/tests/controle-milestones.test.sh (`gh` factice, sans réseau).
#   CONTROLE_MILESTONES_LIMITE règle le plafond de la liste des issues (défaut 10000).

set -euo pipefail
export LC_ALL=C.UTF-8

panne() { echo "contrôle des milestones : PANNE — $*" >&2; exit 2; }
usage() { panne "$1 (usage : $0 <milestone> <borne>..<tête> [--pr <N>])"; }

MILESTONE='' PLAGE='' PR=''
while [ $# -gt 0 ]; do
  case "$1" in
    --pr)
      [ $# -ge 2 ] || usage "--pr attend un numéro"
      [[ "$2" =~ ^[1-9][0-9]*$ ]] || usage "--pr attend un numéro, reçu « $2 »"
      PR=$2
      shift 2
      ;;
    -*) usage "option inconnue : $1" ;;
    *)
      if [ -z "$MILESTONE" ]; then MILESTONE=$1
      elif [ -z "$PLAGE" ]; then PLAGE=$1
      else usage "argument en trop : $1"; fi
      shift
      ;;
  esac
done
[ -n "$MILESTONE" ] || usage "milestone manquant"
[ -n "$PLAGE" ] || usage "plage manquante"
[[ "$PLAGE" == *..* && "$PLAGE" != *...* ]] || usage "plage attendue sous la forme <borne>..<tête> : $PLAGE"
BORNE=${PLAGE%%..*}
TETE=${PLAGE#*..}
[ -n "$BORNE" ] && [ -n "$TETE" ] || usage "borne ou tête vide : $PLAGE"

LIMITE=${CONTROLE_MILESTONES_LIMITE:-10000}
[[ "$LIMITE" =~ ^[1-9][0-9]*$ ]] || panne "CONTROLE_MILESTONES_LIMITE n'est pas un nombre : $LIMITE"
for outil in git gh jq; do
  command -v "$outil" >/dev/null || panne "$outil introuvable"
done

# --- La plage ---------------------------------------------------------------------------------
borne_sha=$(git rev-parse --verify --quiet --end-of-options "$BORNE^{commit}") || panne "borne inconnue : $BORNE"
tete_sha=$(git rev-parse --verify --quiet --end-of-options "$TETE^{commit}") || panne "tête inconnue : $TETE"
nb_commits=$(git rev-list --count "$borne_sha..$tete_sha") || panne "plage illisible : $PLAGE"
[ "$nb_commits" -gt 0 ] || panne "plage vide : $PLAGE"
borne_s=$(git log -1 --format=%ct "$borne_sha") || panne "date de la borne illisible : $BORNE"
textes=$(git log "$borne_sha..$tete_sha" --format=%B) || panne "messages de commit illisibles : $PLAGE"

# --- GitHub, en lecture seule -----------------------------------------------------------------
# `state=all` va dans l'adresse : passé par `-f`, il ferait un POST. Les pages arrivent à la suite, un
# tableau chacune : `jq -s` les lit toutes.
pages=$(gh api --paginate 'repos/{owner}/{repo}/milestones?state=all&per_page=100') \
  || panne "lecture des milestones en échec"
titres=$(jq -es 'if length > 0 and all(.[]; type == "array") and all(.[][]; .title | type == "string")
    then [.[][].title] else error("forme") end' <<<"$pages" 2>/dev/null) \
  || panne "réponse illisible : milestones"
jq -e --arg m "$MILESTONE" 'index([$m]) != null' >/dev/null <<<"$titres" \
  || panne "milestone inconnu : $MILESTONE"

issues=$(gh issue list --state all --limit "$LIMITE" --json number,title,state,closedAt,milestone) \
  || panne "lecture des issues en échec"
# Contrôle de forme : un champ manquant ferait passer une issue pour non rattachée ou jamais fermée.
nb_issues=$(jq -es 'if length == 1 and (.[0] | type == "array") and all(.[0][];
      (.number | type == "number") and (.title | type == "string")
      and (.state == "OPEN" or .state == "CLOSED")
      and has("closedAt") and (.state == "OPEN" or (.closedAt | fromdateiso8601 | type == "number"))
      and has("milestone") and (.milestone == null or (.milestone.title | type == "string")))
    then .[0] | length else error("forme") end' <<<"$issues" 2>/dev/null) \
  || panne "réponse illisible : issues"
[ "$nb_issues" -lt "$LIMITE" ] || panne "la liste des issues atteint sa limite ($LIMITE) : elle est peut-être tronquée"

if [ -n "$PR" ]; then
  pr_json=$(gh pr view "$PR" --json body) || panne "lecture de la PR #$PR en échec"
  corps=$(jq -ers 'if length == 1 and (.[0].body | type == "string") then .[0].body else error("forme") end' \
    <<<"$pr_json" 2>/dev/null) || panne "réponse illisible : PR #$PR"
  textes+=$'\n'"$corps"
fi

# --- Les numéros cités ------------------------------------------------------------------------
# Le mot-clé, deux-points facultatif, puis une suite de numéros séparés par une virgule ou une espace.
# `grep` rend 1 quand rien ne répond : aucune issue citée n'est pas une panne.
citations=$(grep -oiE '\b(refs|close[sd]?|fix(e[sd])?|resolve[sd]?):?[[:space:]]+#[0-9]+([[:space:]]*,?[[:space:]]*#[0-9]+)*' \
  <<<"$textes") || [ $? -eq 1 ] || panne "extraction des numéros en échec"
cites=$(grep -oE '#[0-9]+' <<<"$citations") || [ $? -eq 1 ] || panne "extraction des numéros en échec"
cites=$(jq -Rn '[inputs | ltrimstr("#") | select(length > 0) | tonumber] | unique' <<<"$cites") \
  || panne "numéros cités illisibles"

# --- Les listes, composées en entier avant d'être écrites ----------------------------------------
rapport=$(jq -r --argjson cites "$cites" --argjson borne "$borne_s" --arg m "$MILESTONE" '
  def titre_m: .milestone.title // null;
  # Les titres viennent de GitHub : un caractère de contrôle agirait sur le terminal.
  def ligne: "  #\(.number)  \(if .state == "OPEN" then "ouverte" else "fermée" end)  [\(titre_m // "aucun")]  \(.title)" | gsub("[[:cntrl:]]"; " ");
  def liste($nom): "\($nom) : \(length)", (sort_by(.number)[] | ligne), "";
  ($cites | map({key: tostring, value: true}) | from_entries) as $c
  | def citee: $c[.number | tostring] == true;
  . as $toutes
  | ([$toutes[] | select(citee and titre_m != $m)]
      | liste("A. Citées, à un autre milestone que \($m), ou à aucun")),
    ([$toutes[] | select(titre_m == $m and (.state == "OPEN" or (citee | not)))]
      | liste("B. Au milestone \($m), ouvertes ou que rien ne cite")),
    ([$toutes[] | select(.state == "CLOSED" and (.closedAt | fromdateiso8601) > $borne
        and (citee | not) and (titre_m == null or titre_m == "Plus tard"))]
      | liste("C. Fermées depuis la borne, que rien ne cite, sans milestone ou à « Plus tard »")),
    (($cites - [$toutes[].number]) as $inconnus
      | "Numéros cités qui ne sont pas des issues (PR ou numéros inconnus) : "
        + (if $inconnus == [] then "aucun" else ($inconnus | map("#\(.)") | join(", ")) end))
' <<<"$issues") || panne "composition des listes en échec"

echo "Milestone $MILESTONE, plage $PLAGE ($nb_commits commits), $nb_issues issues lues, $(jq length <<<"$cites") numéros cités."
if [ -n "$PR" ]; then echo "Corps de la PR #$PR lu."; else echo "Corps de la PR non lu (option --pr)."; fi
echo
printf '%s\n' "$rapport"
