# Validation de la fiche 94-10 (soldes, séparateur de milliers) — passe 2 (ciblée)

Tu es une lentille de validation **adversariale**, en contexte frais. Tu écris en français. **Modèle : Sonnet ou Haiku** (la P1 était Opus ; si Haiku, un diff unique aplati, et tout finding CRITICAL ou HIGH se prouve par `grep -nF` cité). **Passe ciblée : une seule lentille**, sur **le seul commit de la remédiation de la P1**.

## Objet et périmètre

Fiche `_bmad-output/implementation-artifacts/94-10-soldes-separateur-milliers.md`, branche `story/94-10-soldes-separateur-milliers` (worktree `/home/gcorbaz/devel/kesh-94-10`). Le diff à relire est celui du **dernier commit** (`git show HEAD`, hors le commit de fusion de la tête de l'Epic 94 qui le précède : ne relis pas la fusion). Il touche la fiche, ce prompt, `sprint-status.yaml` et `_bmad-output/planning-artifacts/epic-94-nettoyage-issues-simples.md`. Le rapport de la P1 : `/home/gcorbaz/devel/kesh-gate-logs/e94/94-10/validation-P1.md` (M1, L1 à L7). Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule*, § *La passe ciblée*, § *Le prompt d'une passe doit NOMMER le manuel*, § *Une passe déclare ses axes exercés*, § *Les cas rares s'écrivent*).

## Lentille unique : la remédiation est-elle vraie au code et complète ?

Axes à exercer, tous bornés au diff de la remédiation :

1. **M1 et manuel.** La phrase prévue (tâche 7, D6, AC-8, Story, note de version) est-elle vraie des écrans qu'elle nomme (tuile de l'accueil, liste des comptes, contrôles de clôture, réévaluation) et ne promet-elle rien des autres ? Vérifie le manuel (`docs/manual/fr/`) contre le code, **PDF compris**, aplati avant de greper : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`. La liste des montants sans séparateur (relevé et angle mort) : chaque `fichier:ligne` existe-t-il et affiche-t-il bien un montant brut ou sans apostrophe (`sed -n` cité) ? Un site manque-t-il (`grep -rnE "\.toFixed\(2\)|\{[a-z.]*amount\} \{" frontend/src`) ?
2. **L1.** Le compte « quatre instanciations de production, deux de montant, deux hors montant, plus le commentaire de `product-helpers.ts:9` » : recompte (`grep -rn "NumberFormat(" frontend/src`, `grep -rn toLocaleString frontend/src`). La garde décrite par D4 (source sans commentaires, `NumberFormat(` et `toLocaleString(`, deux exemptions, sondes positive et négative, plancher) tient-elle, y compris sur un commentaire de bloc `/** … */` et une ligne `//` dans un `.svelte` ? AC-5 et AC-6 sont-ils alignés avec D4 ?
3. **L2, L3, L4.** AC-1 à AC-4 : les valeurs rouges ont-elles des milliers, les cas sans milliers sont-ils classés en non-régression ? L'écart `1250.30` de la tuile est-il cohérent (17200.00 → 18450.30) ? `bank-account-opening-balance.spec.ts:110` est-il bien cité ? La phrase sur Node 22.22.1 / 22.23 est-elle fidèle à `format.test.ts:254-256` et à la fiche 94-7 (D4 de la 94-7) ?
4. **L5, L6, L7 et cohérence.** #1031 dite ouverte partout et à fermer à la release (aucun « reste close ») ; la prémisse « identique à `origin/main` » retirée ; Q1 retirée de la fiche, du fichier d'epic et de `sprint-status.yaml`, la décision de Guy écrite ; 84 issues et objectif 714 cohérents (`grep -nE "\b83\b|\b84\b|715|714"` sur les trois fichiers) ; `sprint-status.yaml` relu par un parseur YAML (lecture : cite le résultat attendu, tu n'exécutes rien d'autre) ; aucune annotation empilée ni contradiction entre le Change Log et le corps.
5. **Propagation du symptôme.** Greper dans la fiche, le fichier d'epic et `sprint-status.yaml` : `Q1`, `tous les montants`, `trois, plus`, `reste close`, `onzième`, `U+202F`, `83`.

## Interdits

Lecture seule. N'écris, ne déplace, ne supprime **aucun** fichier (pas de `>`, `>>`, `tee`). N'exécute **aucune** commande qui écrit ou lance du code : ni `npm`, `npx`, `node`, `python`, `cargo`, `make`, `docker`, `mariadb`, `gh`, `curl`, `sed -i`, ni `git` autre que `git log`, `git show`, `git diff`, `git grep`, `git ls-tree`, ni aucun script du dépôt (**`scripts/prepare-release.sh`, `scripts/langage-clair.py`, `scripts/regen-test-schema.sh`, `scripts/*.sh`** et tout script mutant compris). Permis : `grep`, `sed -n`, `cat`, `ls`, `find`, `pdftotext … -`.

## Rapport

Moins de 30 lignes : décompte CRITICAL/HIGH/MEDIUM/LOW, chaque finding avec sa preuve citée (`grep -nF` ou `sed -n`), puis **la liste des axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas comme passe). Indique le modèle employé.
