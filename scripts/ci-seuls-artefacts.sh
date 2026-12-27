#!/usr/bin/env bash
# ci-seuls-artefacts.sh — dit à la CI si une pull request ne porte que des
# fiches de travail (`_bmad-output/implementation-artifacts/`), auquel cas ses jobs lourds se sautent
# (Story 33-11, #928). Toute la décision vit ici ; le YAML n'est que de la plomberie.
#
# Usage : ci-seuls-artefacts.sh <événement> <base> <tête>
#
# Écrit UNE SEULE ligne sur sa sortie, en dernier : `code=true` ou `code=false`.
# Le motif va sur la sortie d'erreur. ⛔ Le filtre échoue vers la CI complète :
# `code=false` ne sort que si l'événement est `pull_request`, que le diff, non
# vide et lu sans erreur, ne nomme que des fichiers sous `_bmad-output/implementation-artifacts/`,
# et qu'aucune garde de `textes_coherents.rs` n'a de quoi rougir (#2221) :
#
# - le reste de `_bmad-output/`, fichiers d'epic compris : la garde des noms
#   d'entreprise le lit, par empreintes qu'on ne recopie pas ici. Un seul de ces
#   fichiers au diff rend `code=true`.
# - le chemin de la station d'un contributeur, sous `_bmad-output/`, dans l'arbre
#   de la tête, même déjà présent à la base : `code=true`. Une recherche en échec
#   rend aussi `code=true`.
#
# Les options de `git diff` :
#
# - `--no-renames` : un renommage rend ses deux noms ; sans lui, le déplacement de
#   `crates/x.rs` vers `_bmad-output/implementation-artifacts/x.rs` ne rendrait que le nom d'arrivée.
# - `-z` : les noms bruts ; sans lui, git cite un nom accentué, qui commencerait
#   alors par un guillemet.
# - `base...tête` (trois points) : ce que la PR apporte, comparé à la base de
#   fusion, même après une fusion de `main` dans sa branche.
#
# Testé par `scripts/tests/ci-seuls-artefacts.test.sh`, que le job `changes` lance
# avant lui.

set -uo pipefail
export LC_ALL=C

conclure() {
  echo "ci-seuls-artefacts : $2" >&2
  printf 'code=%s\n' "$1"
  exit 0
}

[ "$#" -eq 3 ] || conclure true "trois arguments attendus, $# reçus"
evenement=$1
base=$2
tete=$3

[ "$evenement" = pull_request ] || conclure true "événement « $evenement » : jamais filtré"
[ -n "$base" ] && [ -n "$tete" ] || conclure true "base ou tête vide"

liste=$(mktemp) || conclure true "fichier temporaire impossible"
trap 'rm -f "$liste"' EXIT

if ! git diff --name-only --no-renames -z "$base...$tete" -- > "$liste"; then
  conclure true "git diff en échec"
fi

[ -s "$liste" ] || conclure true "diff vide"

# Ouvert sous contrôle : une lecture impossible ne laisse pas la boucle retomber sur `false`.
exec 3< "$liste" || conclure true "liste des fichiers illisible"
lus=0
while IFS= read -r -d '' nom <&3 || [ -n "$nom" ]; do
  lus=$((lus + 1))
  case "$nom" in
    _bmad-output/implementation-artifacts/?*) ;;
    *) conclure true "hors du périmètre : $nom" ;;
  esac
done
exec 3<&-

# Chaque nom lu doit avoir eu son NUL : sinon la sortie de `git` est incomplète.
termines=$(tr -cd '\0' < "$liste" | wc -c) || conclure true "liste des fichiers illisible"
[ "$lus" -gt 0 ] && [ "$lus" -eq "$termines" ] || conclure true "sortie de git incomplète"

# Le motif est assemblé : ce fichier ne le porte pas, la garde le lit aussi.
# ⛔ Seul le code 1 (« absent ») laisse la suite : un `if git grep` prendrait une
# erreur (code 2 ou plus) pour une absence.
motif="/ho""me/b"
git grep -qF -e "$motif" "$tete" -- _bmad-output/
absent=$?
[ "$absent" -ne 0 ] || conclure true "chemin de station sous _bmad-output/"
[ "$absent" -eq 1 ] || conclure true "git grep en échec (code $absent)"

conclure false "seulement des artefacts de travail"
