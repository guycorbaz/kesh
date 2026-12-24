#!/usr/bin/env bash
# prepare-release.sh — Bump version + finaliser CHANGELOG date pour une release Kesh.
#
# Évite les 2 RCs manuels observés v0.1.1 (cf. retrospective Epic Hotfix v0.1.1
# §C2) en faisant en UN SEUL commit ce que les 2 PRs #129 + #130 ont fait
# séparément :
#   1. Bump de tous les crates `crates/*/Cargo.toml` à la version cible, quelle
#      que soit leur version de départ (un crate en retard est rattrapé, un crate
#      en avance sur la cible est refusé avant toute écriture), puis contrôle
#      qu'aucun n'est resté en arrière. Ce rattrapage vaut quand `kesh-api` est
#      encore en dessous de la cible. Quand `kesh-api` porte DÉJÀ la cible — cas
#      courant d'une release `b`, dont la migration a bumpé les crates (P2-bis) —,
#      un crate en retard n'est pas rattrapé : il est REFUSÉ (« Bump partiel »),
#      avant toute écriture.
#   2. Régénération `Cargo.lock` (via `cargo check`).
#   3. CHANGELOG.md : remplacer `## [X.Y.Z] — Non publié` par
#      `## [X.Y.Z] — YYYY-MM-DD` (date du jour).
#
# Si les crates portent DÉJÀ la version cible (bump fait avec la migration qui
# l'impose, CLAUDE.md P2-bis), l'étape 1 est sautée et tout le reste tourne —
# pré-vol compris. Relancé après un premier passage commité, le script ne redate
# pas le CHANGELOG et refait le pré-vol (#566). Il refuse, avant toute écriture,
# une version cible inférieure à l'actuelle ou dont le tag `vX.Y.Z` existe déjà.
#
# **N'automatise PAS** la vérification du README (« Ce que fait Kesh » et les
# captures) : elle dépend de ce que la release change. Le script affiche un rappel.
#
# **N'automatise PAS** le tag git ni le push. L'auteur fait `git tag vX.Y.Z` +
# `git push --tags` manuellement après inspection du commit produit.
#
# Usage : `scripts/prepare-release.sh 0.1.2`

set -euo pipefail

# --- Version d'un crate : lue et écrite dans la SEULE section [package] ---
#
# Une ligne `version = "…"` d'une autre section (`[dependencies.x]`, …) n'est
# jamais lue ni réécrite. Un crate dont le `[package]` n'a pas de version
# littérale (`version.workspace = true`) est illisible : refusé, non deviné.
# Deux cas rares, écrits et non codés : un commentaire en fin de ligne `version`
# est supprimé à la réécriture (la valeur écrite reste juste) ; une fin de ligne
# CRLF est perdue sur la seule ligne réécrite (Cargo l'accepte).
# Cas rare écrit, non codé : une pré-version (`0.13.0-rc1`) classée par `sort -V`
# au-dessus de `0.13.0` serait refusée comme « en avance » ; le refus échoue
# fermé et Kesh ne met pas de pré-version dans Cargo.

# crate_version <Cargo.toml> : imprime la version du [package], vide si illisible.
crate_version() {
    awk '
        /^\[/ { dans = ($0 ~ /^\[package\][[:space:]]*(#.*)?$/) }
        dans && /^version[[:space:]]*=[[:space:]]*"/ {
            s = $0; sub(/^version[[:space:]]*=[[:space:]]*"/, "", s); sub(/".*$/, "", s)
            print s; exit
        }
    ' "$1"
}

# set_crate_version <Cargo.toml> <version> : réécrit la 1re version du [package].
set_crate_version() {
    local tmp
    # Écriture atomique : fichier temporaire à côté de la cible (même système de
    # fichiers), mêmes droits, puis `mv`. Si `awk` échoue, le temporaire est retiré
    # et la cible reste intacte (l'échec arrête le script, `set -e`).
    # Cas rares écrits, non codés : si `chmod` ou `mv` échouent, le script
    # s'arrête et laisse un `Cargo.toml.XXXXXX` à côté de la cible, intacte, à
    # retirer à la main ; `mv` remplace l'inode, donc le propriétaire du fichier
    # devient celui qui lance le script (les droits, eux, sont recopiés). Le
    # chemin d'échec d'`awk` n'a pas de test.
    tmp=$(mktemp "$1.XXXXXX")
    chmod --reference="$1" "$tmp"
    awk -v nv="$2" '
        /^\[/ { dans = ($0 ~ /^\[package\][[:space:]]*(#.*)?$/) }
        dans && !fait && /^version[[:space:]]*=[[:space:]]*"/ {
            print "version = \"" nv "\""; fait = 1; next
        }
        { print }
    ' "$1" > "$tmp" || { rm -f "$tmp"; return 1; }
    mv -f "$tmp" "$1"
}

# --- Validation argument ---

if [ $# -ne 1 ]; then
    echo "Usage: $0 <version>" >&2
    echo "Exemple: $0 0.1.2" >&2
    exit 1
fi

NEW_VERSION="$1"

# Format X.Y.Z (semver simple, pas de pré-release v0.1).
if ! echo "$NEW_VERSION" | grep -qE '^[0-9]+\.[0-9]+\.[0-9]+$'; then
    echo "ERREUR: version '$NEW_VERSION' invalide (attendu X.Y.Z, ex. 0.1.2)." >&2
    exit 1
fi

# --- Pré-flight ---

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

if [ ! -d crates ] || [ ! -f CHANGELOG.md ]; then
    echo "ERREUR: ce script doit être lancé depuis la racine du repo Kesh." >&2
    exit 1
fi

# Working tree clean (sinon le commit risque de capturer des changements parasites).
if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
    echo "ERREUR: working tree non clean. Commit ou stash les modifications en cours :" >&2
    git status --short
    exit 1
fi

# Brancher pas sur main (cohérent §"Règle de branchement avant commit").
CURRENT_BRANCH=$(git rev-parse --abbrev-ref HEAD)
if [ "$CURRENT_BRANCH" = "main" ] || [ "$CURRENT_BRANCH" = "master" ]; then
    echo "ERREUR: tu es sur la branche '$CURRENT_BRANCH'. Crée d'abord une branche release :" >&2
    echo "  git checkout -b chore/release-v$NEW_VERSION" >&2
    exit 1
fi

echo "Branche courante : $CURRENT_BRANCH"
echo "Version cible    : $NEW_VERSION"
echo

# --- Détection version actuelle ---

CURRENT_VERSION=$(crate_version crates/kesh-api/Cargo.toml)
if [ -z "$CURRENT_VERSION" ]; then
    echo "ERREUR: aucune ligne 'version = \"…\"' lisible dans crates/kesh-api/Cargo.toml." >&2
    exit 1
fi
echo "Version actuelle (crates/kesh-api/Cargo.toml) : $CURRENT_VERSION"

# ⛔ « Déjà à la version cible » N'EST PAS un motif d'arrêt (#566).
# La règle P2-bis du CLAUDE.md impose de bumper les crates DANS LE COMMIT de la
# migration qui relève `kesh_version_min_required` — donc AVANT la release. Ce
# script s'arrêtait alors sur « version cible identique », et sautait avec le
# bump le pré-vol (seul contrôle des exemptions périssables) et la datation du
# CHANGELOG : un filet qu'on peut sauter sans le savoir n'en est pas un. Le cas
# s'est produit à la v0.10.0 (`a80a36c1`, étapes refaites à la main) et se
# reproduisait à la v0.13.0. Seule l'étape (1) est sautée ; tout le reste tourne.
ALREADY_BUMPED=0
if [ "$CURRENT_VERSION" = "$NEW_VERSION" ]; then
    # Déjà bumpé, mais ENTIÈREMENT ? Un bump partiel laisserait un crate plus
    # ancien que la base qu'il sert (P2-bis) : refusé, rien ne le répare ici.
    RETARDATAIRES=""
    for f in crates/*/Cargo.toml; do
        v=$(crate_version "$f")
        [ "$v" = "$NEW_VERSION" ] || RETARDATAIRES="$RETARDATAIRES $f(${v:-illisible})"
    done
    if [ -n "$RETARDATAIRES" ]; then
        echo "ERREUR: kesh-api porte déjà $NEW_VERSION, mais pas ces crates :$RETARDATAIRES" >&2
        echo "Bump partiel : aligner tous les crates/*/Cargo.toml sur $NEW_VERSION, puis relancer." >&2
        echo "⇒ Refusé AVANT toute modification : le dépôt est intact." >&2
        exit 1
    fi
    ALREADY_BUMPED=1
    echo "Les crates sont déjà à $NEW_VERSION : bump sauté, pré-vol exécuté (ci-dessous)."
elif [ "$(printf '%s\n%s\n' "$CURRENT_VERSION" "$NEW_VERSION" | sort -V | head -1)" = "$NEW_VERSION" ]; then
    echo "ERREUR: version cible $NEW_VERSION INFÉRIEURE à la version actuelle $CURRENT_VERSION." >&2
    echo "Une release ne fait pas reculer le workspace. Refusé, le dépôt est intact." >&2
    exit 1
fi

# ⛔ Un crate EN AVANCE sur la cible : le bump le ferait reculer. Refusé avant
# toute écriture (il ne serait pas rattrapé, mais écrasé à la baisse). Seul le cas
# « kesh-api déjà à la cible » a son propre refus ci-dessus (bump partiel).
if [ "$ALREADY_BUMPED" -eq 0 ]; then
    EN_AVANCE=""
    for f in crates/*/Cargo.toml; do
        v=$(crate_version "$f")
        if [ -z "$v" ]; then
            echo "ERREUR: aucune ligne 'version = \"…\"' lisible dans la section [package] de $f. Refusé, le dépôt est intact." >&2
            exit 1
        fi
        if [ "$v" != "$NEW_VERSION" ] \
           && [ "$(printf '%s\n%s\n' "$v" "$NEW_VERSION" | sort -V | head -1)" = "$NEW_VERSION" ]; then
            EN_AVANCE="$EN_AVANCE $f($v)"
        fi
    done
    if [ -n "$EN_AVANCE" ]; then
        echo "ERREUR: ces crates sont EN AVANCE sur la version cible $NEW_VERSION :$EN_AVANCE" >&2
        echo "Le bump les ferait reculer. Refusé AVANT toute modification : le dépôt est intact." >&2
        exit 1
    fi
fi

# ⛔ Une version déjà TAGUÉE est publiée : la repréparer n'a pas de sens. L'ancien
# refus « version cible identique » faisait aussi, sans le dire, office de cette
# garde ; l'avoir levé pour le cas « déjà bumpé » (#566) imposait de l'écrire
# (revue P1, finding P1-E-1).
if git rev-parse -q --verify "refs/tags/v$NEW_VERSION" >/dev/null; then
    echo "ERREUR: le tag v$NEW_VERSION existe déjà — cette version est publiée." >&2
    echo "Préparer la suivante (ex. un correctif). Refusé, le dépôt est intact." >&2
    exit 1
fi

check_perishable_exemptions() {
  # --- Exemptions du registre de rejeu dont le fondement SE PÉRIME ---
  #
  # Certaines entrées de `EXEMPT_MIGRATIONS` (crates/kesh-db/src/post_restore.rs)
  # ne s'appuient ni sur la fenêtre d'importabilité ni sur une propriété du schéma,
  # mais sur un FAIT DATÉ : « aucune version publiée ne se situe dans
  # [borne .. la migration exemptée) ». Publier une version dans cet intervalle
  # rend la justification fausse, et désactive le rejeu du backfill définitivement
  # et en silence. Le test `exemptions_claiming_out_of_window_really_are_out_of_window`
  # ne les couvre PAS : il ne contrôle que le fondement « Hors fenêtre ».
  #
  # ⛔ CE BLOC NE GREPE RIEN. Le registre est lu par du Rust, qui le connaît comme
  # une donnée (`ExemptionBasis::PerishableSince`). Sa version précédente cherchait
  # un marqueur textuel accentué dans le source et en déduisait la version par awk :
  # quatre modes d'échec en deux passes de revue, tous muets. Story 24-5 (#375),
  # findings P2-3 puis P3-2 / P3-3.

  # ⛔ L'ÉCHEC DE CETTE LECTURE EST FATAL, IL N'EST PAS « PAS D'EXEMPTION ».
  # Avec un `|| true`, un crate qui ne compile pas rendait la variable vide et le
  # rappel DISPARAISSAIT en silence — exactement le mode d'échec que tout ce
  # dispositif combat, pour la cinquième fois sur le même artefact. Éprouvé :
  # `cargo` neutralisé ⇒ 0 octet de sortie et `exit 0`. Relevé après la passe 4,
  # qui l'avait déclaré « robuste » sans l'exécuter.
  # stderr va dans un fichier À PART : le mêler à stdout (`2>&1`) ferait passer un
  # warning de compilation pour une ligne d'inventaire, que la boucle plus bas
  # lirait comme une exemption.
  ERR_PERISSABLES=$(mktemp)
  # `trap` RETURN : une interruption entre le mktemp et le rm -f laisserait
  # traîner le fichier. C'est le seul cas restant, aucune autre sortie n'existe
  # entre les deux (P5-9).
  trap 'rm -f "$ERR_PERISSABLES"' RETURN
  if ! PERISSABLES=$(cargo run -q -p kesh-db --example perishable_exemptions 2>"$ERR_PERISSABLES"); then
    echo
    echo "⛔ Impossible de lire l'inventaire des exemptions périssables :"
    sed 's/^/     /' "$ERR_PERISSABLES"
    echo "   Ce rappel est le SEUL contrôle de ces justifications. Ne pas poser de tag"
    echo "   tant qu'il n'a pas pu s'exécuter."
    rm -f "$ERR_PERISSABLES"
    exit 1
  fi
  rm -f "$ERR_PERISSABLES"

  if [ -z "$PERISSABLES" ]; then
    # ⛔ Le cas nominal PARLE, lui aussi. Tout le passif de cet artefact est
    # d'avoir été muet : un silence ne doit plus jamais valoir « rien à
    # signaler » (P5-9).
    echo "  ✓ aucune exemption à fondement périssable au registre."
    return 0
  fi
  {
    echo
    echo "⚠️  Exemption(s) de rejeu à fondement PÉRISSABLE dans post_restore.rs."
    echo "    Chacune repose sur « aucune version publiée dans tel intervalle » — un fait"
    echo "    que CETTE release peut rendre faux, silencieusement et définitivement."
    echo

    # La question décidable n'est pas « quel est le dernier tag ? » — celui-là
    # désigne la release précédente et ne dit rien de l'intervalle. Elle est :
    # UN TAG DÉJÀ PUBLIÉ SE SITUE-T-IL DANS L'INTERVALLE ? Un tag y est si son
    # arbre porte la migration de la borne basse mais PAS la migration exemptée.
    FAUTIVES=0
    while read -r version borne; do
      [ -z "$version" ] && continue
      echo "    Exemption $version — intervalle déclaré vide : [$borne .. $version)"
      trouve=0
      for tag in $(git tag --sort=-creatordate); do
        a_borne=$(git ls-tree -r --name-only "$tag" -- crates/kesh-db/migrations/ 2>/dev/null \
                  | grep -c "/${borne}_" || true)
        a_version=$(git ls-tree -r --name-only "$tag" -- crates/kesh-db/migrations/ 2>/dev/null \
                    | grep -c "/${version}_" || true)
        if [ "$a_borne" -gt 0 ] && [ "$a_version" -eq 0 ]; then
          echo "      ⛔ $tag ($(git log -1 --format=%cs "$tag" 2>/dev/null || echo '?')) EST DANS"
          echo "         L'INTERVALLE : la justification est FAUSSE. Le backfill ne sera jamais"
          echo "         rejoué chez qui a installé cette version puis restaure un backup."
          echo "         ⇒ inscrire la migration au registre POST_RESTORE_BACKFILLS, ou"
          echo "           re-motiver l'exemption — AVANT de poser le tag."
          trouve=1
          FAUTIVES=1
        fi
      done
      [ "$trouve" -eq 0 ] && echo "      ✓ aucun tag publié dans l'intervalle — la justification tient."
    done <<< "$PERISSABLES"

    if [ "$FAUTIVES" -eq 1 ]; then
      echo
      echo "⛔ Au moins une justification périssable est DÉMENTIE par un tag publié."
      exit 1
    fi
    echo
  }
}

# --- (0) PRÉ-VOL : tout ce qui peut refuser la release se vérifie AVANT de muter ---
#
# ⛔ Ce script MUTE PUIS VALIDE, et cela a un coût réel : à l'abandon il laisse
# tous les `Cargo.toml` bumpés et le dépôt sale, dans un état d'où il n'est même
# pas rejouable — la garde « working tree clean » refuse, et si on la contourne,
# `CURRENT_VERSION` relu depuis un Cargo.toml déjà bumpé déclenchait (avant #566)
# « version cible identique ». C'est exactement ce qui est arrivé le 2026-09-09 : dix
# crates bumpés `0.11.1 → 0.12.0`, `CHANGELOG.md` intact, parce que l'étape 3
# ne trouvait pas son motif.
#
# D'où ce pré-vol. Les deux contrôles ci-dessous étaient à l'étape 3 et à la fin ;
# ils ne mutent rien et peuvent donc parler AVANT.
#
# *(Relevé en passe 5 de revue de code de la Story 24-5, #375, finding P5-6.)*

echo
echo "[0/3] Pré-vol"

# (0a) La section du CHANGELOG que l'étape 3 finalisera doit exister — ou être
# DÉJÀ datée : relancé après un premier passage commité, le script ne date pas
# deux fois et ne refuse pas pour autant ; il refait le pré-vol (#566).
PATTERN="## [$NEW_VERSION] — Non publié"
# Toute section de cette version, quelle que soit sa date : une seule admise.
# Version échappée pour `grep -E` (les `.` y sont des métacaractères).
ESC_VERSION=$(printf '%s' "$NEW_VERSION" | sed 's/\./\\./g')
NB_SECTIONS=$(grep -cE "^## \[$ESC_VERSION\] — " CHANGELOG.md || true)
ALREADY_DATED=0
if [ "$NB_SECTIONS" -gt 1 ]; then
    echo "ERREUR: CHANGELOG.md porte $NB_SECTIONS sections '## [$NEW_VERSION] — …' ; une seule est admise :" >&2
    grep -nE "^## \[$ESC_VERSION\] — " CHANGELOG.md >&2
    echo "⇒ Refusé AVANT toute modification : le dépôt est intact." >&2
    exit 1
elif grep -qE "^## \[$ESC_VERSION\] — Non publié" CHANGELOG.md; then
    echo "  ✓ CHANGELOG.md porte la section à finaliser."
# Daté = une date en tête, quel que soit ce qui la suit (« (hotfix) », espace…).
elif grep -qE "^## \[$ESC_VERSION\] — [0-9]{4}-[0-9]{2}-[0-9]{2}" CHANGELOG.md; then
    ALREADY_DATED=1
    echo "  ✓ CHANGELOG.md : la section [$NEW_VERSION] est déjà datée ($(grep -m1 -E "^## \[$ESC_VERSION\] — " CHANGELOG.md | sed 's/^## //')) — datation sautée."
elif [ "$NB_SECTIONS" -eq 1 ]; then
    echo "ERREUR: la section [$NEW_VERSION] du CHANGELOG n'est ni « Non publié » ni datée (AAAA-MM-JJ) :" >&2
    grep -nE "^## \[$ESC_VERSION\] — " CHANGELOG.md >&2
    echo "⇒ Refusé AVANT toute modification : le dépôt est intact." >&2
    exit 1
else
    echo "ERREUR: pattern '$PATTERN' introuvable dans CHANGELOG.md." >&2
    echo "Le CHANGELOG doit contenir une section '$PATTERN' à finaliser." >&2
    echo "Vérifie que la section existe et que le texte exact match (espaces, tirets longs, etc.)." >&2
    echo "⇒ Refusé AVANT toute modification : le dépôt est intact." >&2
    exit 1
fi

# (0b) Exemptions du registre de rejeu dont le fondement SE PÉRIME.
check_perishable_exemptions
echo

# --- (1) Bump de tous les crates Cargo.toml ---

echo
if [ "$ALREADY_BUMPED" -eq 1 ]; then
    echo "[1/3] Bump sauté : les crates portent déjà $NEW_VERSION (vérifié pour chacun)."
else
    echo "[1/3] Bump des Cargo.toml workspace : $CURRENT_VERSION → $NEW_VERSION"

    BUMPED=0
    for f in crates/*/Cargo.toml; do
        # Tous les crates, quelle que soit leur version de départ : un crate resté
        # en retard (ex. `kesh-vat`) serait sinon muet au bump. Seule la version du
        # `[package]` est écrite (`set_crate_version`). On ne compte que les crates
        # réellement modifiés.
        if [ "$(crate_version "$f")" != "$NEW_VERSION" ]; then
            set_crate_version "$f" "$NEW_VERSION"
            echo "  ✓ $f"
            BUMPED=$((BUMPED + 1))
        fi
    done

    # Au moins `kesh-api` (version courante ≠ cible) a dû changer : zéro est une anomalie.
    if [ "$BUMPED" -eq 0 ]; then
        echo "ERREUR: aucun Cargo.toml modifié alors que $CURRENT_VERSION ≠ $NEW_VERSION. Anomalie." >&2
        exit 1
    fi

    # Contrôle APRÈS bump : chaque crate est EXACTEMENT à la version cible (P2-bis).
    NON_ALIGNES=""
    for f in crates/*/Cargo.toml; do
        v=$(crate_version "$f")
        [ "$v" = "$NEW_VERSION" ] || NON_ALIGNES="$NON_ALIGNES $f($v)"
    done
    if [ -n "$NON_ALIGNES" ]; then
        echo "ERREUR: après bump, ces crates ne sont pas à $NEW_VERSION :$NON_ALIGNES" >&2
        echo "Anomalie du bump : ne rien commiter, inspecter les Cargo.toml (git diff)." >&2
        exit 1
    fi

    echo "  $BUMPED crates bumpés, tous à $NEW_VERSION."
fi

# --- (2) Régénérer Cargo.lock ---

echo
echo "[2/3] Régénération de Cargo.lock"

# Exécutée même quand le bump est sauté : idempotente, elle rattrape un
# Cargo.lock que le commit du bump aurait laissé en arrière.
# `cargo check --workspace` est le moyen le plus rapide de mettre à jour
# Cargo.lock avec les nouvelles versions. `--offline` évite tout download
# inattendu — la résolution doit se faire en local uniquement (workspace deps).
if ! cargo check --workspace --offline 2>&1 | tail -5; then
    echo "  cargo check --offline a échoué — retry sans --offline (peut nécessiter network)..."
    cargo check --workspace 2>&1 | tail -5
fi

# --- (3) CHANGELOG date ---

echo
echo "[3/3] CHANGELOG.md : finaliser la date pour [$NEW_VERSION]"

if [ "$ALREADY_DATED" -eq 1 ]; then
    echo "  ✓ déjà datée en pré-vol : rien à écrire."
else
    TODAY=$(date +%Y-%m-%d)
    # La section « Non publié » a été vérifiée en pré-vol (0a), ancrée en début de
    # ligne sur `$ESC_VERSION` : rien à revalider ici, et
    # surtout rien qui puisse encore refuser après que les Cargo.toml ont bougé.
    REPLACEMENT="## [$NEW_VERSION] — $TODAY"

    # Pour sed BRE, échapper les `[` `]` (signification regex caractère class).
    # Ancré en début de ligne : une citation du titre dans le texte reste intacte.
    sed -i "s|^## \\[$ESC_VERSION\\] — Non publié|$REPLACEMENT|" CHANGELOG.md
    echo "  ✓ CHANGELOG.md : '$PATTERN' → '$REPLACEMENT'"
fi

# --- Récap + invite commit ---

echo
echo "════════════════════════════════════════════════════════════════════════"
echo "✅ Release prep terminée."
if [ "$ALREADY_BUMPED" -eq 1 ]; then
    echo "   (crates déjà à $NEW_VERSION : bump sauté, pré-vol exécuté)"
fi
echo
if [ -z "$(git status --porcelain --untracked-files=no)" ]; then
    echo "Aucun fichier modifié : bump et datation étaient déjà faits, seul le pré-vol a tourné."
else
    echo "Fichiers modifiés :"
    git diff --stat | tail -15
fi
echo
echo "Étapes restantes (manuelles) :"
echo "  1. Vérifier le README (« Ce que fait Kesh », les captures et les deux URL d'installation au tag v$NEW_VERSION)"
echo "  2. git add -A && git commit -m \"chore(release): prepare v$NEW_VERSION — bump + CHANGELOG date\""
echo "  3. git push (PR + merge sur main)"
echo "  4. git tag v$NEW_VERSION + git push --tags → déclenche release.yml"
echo
echo "Si la CI release.yml échoue sur le smoke test /health, c'est qu'un Cargo.toml"
echo "a été oublié. Le script bumpe tous les crates/*/Cargo.toml et vérifie qu'aucun n'est"
echo "resté en arrière : un crate hors de crates/ serait à vérifier manuellement."
echo "════════════════════════════════════════════════════════════════════════"
