# Story 74-2 — revue de code, passe 4 (ciblée, une lentille)

Rédige en français. Passe **ciblée** au sens du `CLAUDE.md` (§ *La passe ciblée*), en contexte frais, lecture seule :
une seule lentille, braquée sur **le seul commit de la remédiation précédente**, `99a5dbb3a` (dans le worktree indiqué
par l'orchestrateur : `git show 99a5dbb3a`).

## Contexte

La remédiation P1-2 de la revue avait récrit, dans `docs/api-external.md` (paragraphe des routes `manual` et `split`),
l'ordre des refus de la story ; elle y employait « projet analytique », mot que le produit a remplacé par « compte
analytique » (garde G25 de `crates/kesh-api/tests/textes_coherents.rs`, rouge au gate complet). Le commit `99a5dbb3a`
remplace le mot et ajoute l'entrée de Change Log correspondante à la fiche
`_bmad-output/implementation-artifacts/74-2-versement-stripe-ecrit-une-fois.md`.

## Axes à exercer (déclare au rapport ceux exercés et ceux non exercés)

1. La phrase corrigée est-elle **vraie** contre le code ? Relire `post_manual_once` et `post_split_once`
   (`crates/kesh-api/src/routes/reconciliation.rs`, chercher `refuse_if_posted_by_provider`) : les refus qui viennent
   après la garde (exercice, compte analytique pour `manual` seulement, conflit de version, compte de prestataire
   rejugé) et ceux d'avant. Le compte analytique d'un `split` est-il bien jugé avant (au pré-vol) ?
2. Le reste du fichier `docs/api-external.md` et le manuel FR `docs/manual/fr/user-manual.tex` : la story y a-t-elle
   laissé ailleurs « projet analytique » ou un autre mot que la garde G25 (lire ses motifs dans `textes_coherents.rs`)
   refuserait ?
3. L'entrée de Change Log du commit : chiffres et noms exacts (comparer avec ce que dit le commit).

## Règles du rapport

Chaque finding : identifiant `P4-n`, sévérité, fichier et ligne, extrait `grep -nF` copié, remède. Tableau C/H/M/L.
Liste des axes exercés et non exercés. Un « 0 finding » sans cette liste ne compte pas.

## Interdits

Lecture seule. Aucune commande qui écrit, compile ou exécute : ni `cargo`, ni `npm`, ni `npx`, ni `python3`, ni
`docker`, ni `curl`, ni `scripts/*.sh` (`scripts/prepare-release.sh` compris), ni `git checkout|stash|commit|reset`.
Aucune redirection (`>`, `>>`, `tee`), aucun fichier temporaire. Seules commandes permises : `git diff`, `git show`,
`git log`, `grep`, `sed -n`, `cat`, `ls`, `wc`. Le seul fichier que tu écris est ton rapport, au chemin que te donne
l'orchestrateur, par l'outil d'écriture.
