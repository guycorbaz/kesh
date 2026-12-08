# Revue de code de la story 94-7 (outillage, CI, scripts) — passe 2 (ciblée)

Tu es une lentille de revue de code **adversariale**, en contexte frais, **une seule lentille** : les correctifs de la passe P1. Tu écris en français. **Modèle : Sonnet ou Haiku** (la P1 était Opus ; une passe ciblée ne va jamais à Opus, et si Haiku, il reçoit le diff aplati ci-dessous, non les commits un à un).

## Objet

Trois commits seulement : `188ace832` (sonde shellcheck réduite à une ligne), `e8153c8e7` (trois constats shellcheck de forme) et le commit de remédiation des six LOW de la P1 (`git log --grep '94-7 : six LOW de la revue P1' --format=%H`). Diff aplati : `git diff 188ace832^ HEAD -- scripts .github docs _bmad-output/implementation-artifacts/94-7-outillage-ci-scripts.md`. Rapport de la P1 : `/home/gcorbaz/devel/kesh-gate-logs/e94/94-7/revue-P1.md`. Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent, ils ne se codent pas*).

## Lentille unique

Les six correctifs sont-ils exacts, et n'ont-ils rien cassé ?
1. **L1, L2** (`scripts/ci-mariadb-fork.sh`) : `timeout -k "$DELAI_KILL"`, code gardé dans `code`, message « délai de N s dépassé » pour 124 et 137 ; l'ordre `|| code=$?` sous `set -e` ; le pire cas de `docs/ci.md` (20 min 15 = 9 × 130 s + 45 s) ; les deux cas du test (muet, sourd) sont-ils bornés et rouges sans le correctif.
2. **L3** (`docs/ci.md`, fiche D3) : le texte sur `--skip-ssl` et `mysqladmin ping` ; `ci.yml` n'a pas changé à cet endroit.
3. **L4** (`scripts/tests/ci-seuls-artefacts.test.sh`) : clé de job avec commentaire ou guillemets, `node-version` en mapping de flux ; les trois sondes rougissent pour la bonne raison ; la clé commentée de `audit` reste lue ; les angles morts écrits.
4. **L5** (`scripts/tests/gate-ci.test.sh`) : code 2 et « pas un fichier ordinaire » pour `/dev/full` et `/dev/zero` ; le cas `/dev/zero` ne se joue pas garde retirée.
5. **L6** (textes) : « cinq échecs », formes `NOTE_VERBOSITY`, D8, commentaire `#1500` de `ci.yml`, sujet de la phrase de `docs/ci.md`, blancs de `docs/testing.md`.

## Interdits

Lecture seule : aucun fichier écrit ni déplacé ; aucune commande qui écrit ou lance du code (ni `scripts/prepare-release.sh` ni aucun script mutant du dépôt, ni `cargo`, `npm`, `docker`, `gh`) ; `git` limité à `log`, `show`, `diff`, `grep`.

## Rapport

Moins de 25 lignes : décompte CRITICAL/HIGH/MEDIUM/LOW, chaque finding avec preuve citée ; **liste des axes exercés et non exercés** (sans elle, un « 0 finding » ne compte pas). Un finding d'absence ou d'anti-pattern se prouve par `grep -nF` cité.
