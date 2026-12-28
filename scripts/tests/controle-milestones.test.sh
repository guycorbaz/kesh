#!/usr/bin/env bash
# controle-milestones.test.sh — éprouve `scripts/controle-milestones.sh` sur un dépôt jetable et un
# `gh` factice en tête du PATH, sans réseau ni jeton. Le `gh` factice refuse et consigne toute
# commande qui n'est pas l'une des trois lectures attendues : le test échoue si ce journal n'est pas vide.
# Lancé par le job `backend` de la CI ; lançable seul : `bash scripts/tests/controle-milestones.test.sh`.

set -euo pipefail
export LC_ALL=C.UTF-8

SCRIPT="$(cd "$(dirname "$0")/.." && pwd)/controle-milestones.sh"
[ -f "$SCRIPT" ] || { echo "script introuvable : $SCRIPT" >&2; exit 2; }

WORK=$(mktemp -d "${TMPDIR:-/tmp}/controle-milestones-test.XXXXXX")
trap 'rm -rf "${WORK:?}"' EXIT

ECHECS=0
fail() { echo "    ✗ $*"; ECHECS=$((ECHECS + 1)); }
ok()   { echo "    ✓ $*"; }

# --- Le `gh` factice ---------------------------------------------------------------------------
# FAUX_ECHEC=<issues|milestones|pr> fait échouer cette lecture ; FAUX_REPONSE_<clé> remplace sa réponse.
mkdir "$WORK/bin" "$WORK/faux"
cat > "$WORK/bin/gh" <<'GH'
#!/usr/bin/env bash
refus() { echo "$*" >> "$FAUX/interdits"; echo "gh factice : commande interdite : $*" >&2; exit 64; }
case "$1 ${2:-}" in
  'issue list') cle=issues ;;
  'pr view') cle=pr ;;
  'api '*)
    cle=milestones
    for a in "$@"; do
      case "$a" in -X*|--method*|-f*|-F*|--field*|--raw-field*|--input*) refus "$@" ;; esac
    done
    [ "$*" = 'api --paginate repos/{owner}/{repo}/milestones?state=all&per_page=100' ] || refus "$@"
    ;;
  *) refus "$@" ;;
esac
if [ "${FAUX_ECHEC:-}" = "$cle" ]; then echo "HTTP 502" >&2; exit 1; fi
remplace="FAUX_REPONSE_$cle"
if [ -n "${!remplace+x}" ]; then printf '%s' "${!remplace}"; else cat "$FAUX/$cle.json"; fi
GH
chmod +x "$WORK/bin/gh"
export FAUX="$WORK/faux"
: > "$FAUX/interdits"

# --- Le dépôt jetable --------------------------------------------------------------------------
# La borne est à 12:00:00 heure d'été de Zurich, soit 10:00:00Z : une comparaison de textes se tromperait.
DEPOT="$WORK/depot"
git init -q -b main "$DEPOT"
commit() { # <date> <message>
  GIT_AUTHOR_DATE=$1 GIT_COMMITTER_DATE=$1 git -C "$DEPOT" \
    -c user.name=Test -c user.email=test@example.invalid -c commit.gpgsign=false \
    -c core.hooksPath=/dev/null commit -q --allow-empty -m "$2"
}
commit '2026-07-01T12:00:00+0200' 'Avant la borne (#90)

refs #60'
git -C "$DEPOT" tag v1.0.0
commit '2026-07-02T12:00:00+0200' 'Un correctif (#91)

refs #1 #13
refs #2, #14
refs #18'
commit '2026-07-03T12:00:00+0200' 'Un autre (#92)

Closes: #15
FIXED #16
REFS #3
refs #92
Voir aussi #17, sans mot-clé.'

# --- Les réponses de GitHub ----------------------------------------------------------------------
issue() { # <numéro> <OPEN|CLOSED> <closedAt|-> <milestone|->
  jq -nc --argjson n "$1" --arg s "$2" --arg c "$3" --arg m "$4" \
    '{number: $n, title: "Titre \($n)", state: $s,
      closedAt: (if $c == "-" then null else $c end),
      milestone: (if $m == "-" then null else {title: $m} end)}'
}
{
  issue 1 CLOSED 2026-07-02T10:00:00Z v1.1.0        # citée, au bon milestone : dans aucune liste
  issue 2 OPEN - v1.1.0                             # ouverte et citée : B
  issue 3 CLOSED 2026-07-03T10:00:00Z -             # fermée depuis la borne, sans milestone, citée : A, pas C
  issue 4 CLOSED 2026-06-01T10:00:00Z v1.1.0        # au milestone, non citée : B
  issue 5 OPEN - v1.2.0                             # citée par le seul corps de la PR : A avec --pr
  issue 13 OPEN - -                                 # deuxième d'une liste à espace : A
  issue 14 OPEN - v1.2.0                            # deuxième d'une liste à virgule : A
  issue 15 CLOSED 2026-07-03T10:00:00Z v1.2.0       # « Closes: » : A
  issue 16 CLOSED 2026-07-03T10:00:00Z v1.2.0       # majuscules : A
  issue 17 OPEN - v1.2.0                            # numéro sans mot-clé : dans aucune liste
  issue 20 CLOSED 2026-07-01T10:00:02Z -            # 2 secondes après la borne : C
  issue 21 CLOSED 2026-07-01T10:00:02Z 'Plus tard'  # la même, à « Plus tard » : C
  issue 22 CLOSED 2026-07-01T09:59:58Z -            # 2 secondes avant : absente
  issue 23 CLOSED 2026-07-01T10:00:02Z v1.2.0       # rattachée à une autre version : absente
  issue 60 OPEN - v1.2.0                            # citée avant la borne seulement : absente
  # Un titre à caractères de contrôle (ESC, BEL, saut de ligne, CSI sur un octet C1) : cité, donc en A.
  issue 18 OPEN - v1.2.0 | jq -c '.title = "Rouge\u001b[31m\u0007 suite\nligne\u009b2J"'
} | jq -s . > "$FAUX/issues.json"
# Le milestone demandé est à la seconde page : un tableau par page, à la suite.
printf '%s%s\n' '[{"title":"v1.2.0"},{"title":"Plus tard"}]' '[{"title":"v1.1.0"}]' > "$FAUX/milestones.json"
echo '{"body":"Livre la suite.\n\ncloses #5"}' > "$FAUX/pr.json"

# lancer <args…> : pose SORTIE (sortie standard), ERREUR et CODE.
lancer() {
  CODE=0
  SORTIE=$(cd "$DEPOT" && PATH="$WORK/bin:$PATH" bash "$SCRIPT" "$@" 2>"$WORK/err") || CODE=$?
  ERREUR=$(cat "$WORK/err")
}
# numeros <A|B|C> : les numéros d'une liste de SORTIE, dans l'ordre.
numeros() {
  awk -v l="$1" '/^[ABC]\. /{dans = ($1 == l ".")} /^$/{dans = 0} dans && /^  #/{printf "%s%s", s, substr($1, 2); s = " "}' <<<"$SORTIE"
}
egal() { # <nom> <attendu> <relevé>
  if [ "$2" = "$3" ]; then ok "$1"; else fail "$1 : attendu « $2 », relevé « $3 »"; fi
}
contient() { # <nom> <motif>
  if grep -qF -- "$2" <<<"$SORTIE"; then ok "$1"; else fail "$1 : « $2 » absent de :"; printf '%s\n' "$SORTIE"; fi
}

echo "controle-milestones.sh"
lancer v1.1.0 v1.0.0..HEAD
egal "sans --pr : code 0" 0 "$CODE"
egal "A : refs (espace, virgule), Closes:, majuscules" "3 13 14 15 16 18" "$(numeros A)"
egal "B : ouverte et citée, fermée et non citée" "2 4" "$(numeros B)"
egal "C : 2 s après la borne, sans milestone ou à « Plus tard »" "20 21" "$(numeros C)"
contient "nombre de la liste A" "ou à aucun : 6"
contient "une ligne : numéro, état, milestone, titre" "  #13  ouverte  [aucun]  Titre 13"
contient "une ligne à un autre milestone" "  #15  fermée  [v1.2.0]  Titre 15"
contient "les caractères de contrôle d'un titre deviennent des espaces" "  #18  ouverte  [v1.2.0]  Rouge [31m  suite ligne 2J"
contient "le numéro d'une PR se dit à part" "(PR ou numéros inconnus) : #92"
contient "la PR non lue est dite" "Corps de la PR non lu"

lancer v1.1.0 v1.0.0..HEAD --pr 91
egal "avec --pr : code 0" 0 "$CODE"
egal "A : citée par le seul corps de la PR" "3 5 13 14 15 16 18" "$(numeros A)"
contient "la PR lue est dite" "Corps de la PR #91 lu."

# panne <nom> <motif de l'erreur> <args…> : code 2, une erreur dite, rien sur la sortie standard.
panne() {
  local nom=$1 motif=$2
  shift 2
  lancer "$@"
  if [ "$CODE" = 2 ] && [ -z "$SORTIE" ] && grep -qF -- "$motif" <<<"$ERREUR"; then
    ok "panne, $nom"
  else
    fail "panne, $nom : code $CODE, sortie « $SORTIE », erreur « $ERREUR »"
  fi
}
panne "aucun argument" "milestone manquant"
panne "plage manquante" "plage manquante" v1.1.0
panne "plage sans .." "plage attendue" v1.1.0 v1.0.0
panne "plage à trois points" "plage attendue" v1.1.0 v1.0.0...HEAD
panne "borne vide" "borne ou tête vide" v1.1.0 ..HEAD
panne "--pr sans numéro" "--pr attend" v1.1.0 v1.0.0..HEAD --pr
panne "--pr non numérique" "--pr attend" v1.1.0 v1.0.0..HEAD --pr abc
panne "option inconnue" "option inconnue" v1.1.0 v1.0.0..HEAD --ecrire
panne "borne inconnue" "borne inconnue" v1.1.0 v9.9.9..HEAD
panne "tête inconnue" "tête inconnue" v1.1.0 v1.0.0..absente
panne "plage vide" "plage vide" v1.1.0 HEAD..HEAD
panne "milestone inconnu" "milestone inconnu" v7.7.7 v1.0.0..HEAD
for cle in issues milestones pr; do
  export FAUX_ECHEC=$cle
  panne "gh en échec ($cle)" "en échec" v1.1.0 v1.0.0..HEAD --pr 91
  unset FAUX_ECHEC
  for reponse in '' '<html>502</html>' '{}' '[{}]' '{"body":null}'; do
    export "FAUX_REPONSE_$cle=$reponse"
    panne "réponse illisible ($cle : « $reponse »)" "illisible" v1.1.0 v1.0.0..HEAD --pr 91
    unset "FAUX_REPONSE_$cle"
  done
done
nb=$(jq length "$FAUX/issues.json")
export CONTROLE_MILESTONES_LIMITE=$nb
panne "liste des issues à sa limite" "atteint sa limite" v1.1.0 v1.0.0..HEAD
export CONTROLE_MILESTONES_LIMITE=$((nb + 1))
lancer v1.1.0 v1.0.0..HEAD
egal "sous la limite : code 0 (témoin)" 0 "$CODE"
unset CONTROLE_MILESTONES_LIMITE

# Outils absents : un PATH réduit à ce que le script emploie, moins l'outil retiré.
for absent in gh jq; do
  mkdir "$WORK/sans-$absent"
  for o in bash git grep jq "$WORK/bin/gh"; do
    [ "$(basename "$o")" = "$absent" ] || ln -s "$(command -v "$o")" "$WORK/sans-$absent/$(basename "$o")"
  done
  CODE=0
  SORTIE=$(cd "$DEPOT" && PATH="$WORK/sans-$absent" bash "$SCRIPT" v1.1.0 v1.0.0..HEAD 2>"$WORK/err") || CODE=$?
  egal "panne, $absent absent" "2||contrôle des milestones : PANNE — $absent introuvable" "$CODE|$SORTIE|$(cat "$WORK/err")"
done

# Aucune écriture : le journal du `gh` factice est vide, et le factice refuse bien ce qu'il doit refuser.
egal "aucune commande gh hors des trois lectures" "" "$(cat "$FAUX/interdits")"
for interdite in 'issue edit 1' 'api -X POST repos/x' 'api --paginate repos/x -f state=all' 'pr merge 1'; do
  # shellcheck disable=SC2086 # les mots de la commande sont voulus séparés
  if "$WORK/bin/gh" $interdite >/dev/null 2>&1; then fail "témoin : « gh $interdite » accepté"; fi
done
egal "témoin : le gh factice consigne les commandes interdites" 4 "$(wc -l < "$FAUX/interdits" | tr -d ' ')"

if [ "$ECHECS" -gt 0 ]; then echo "ÉCHEC : $ECHECS cas"; exit 1; fi
echo "ok"
