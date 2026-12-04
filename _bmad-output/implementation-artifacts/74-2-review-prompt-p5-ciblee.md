# Story 74-2 — revue de code, passe 5 (ciblée, une lentille)

Rédige en français. Passe **ciblée** au sens du `CLAUDE.md` (§ *La passe ciblée*), en contexte frais, lecture seule :
une seule lentille, braquée sur **le seul commit de la remédiation précédente**, `bf8dad934` (dans le worktree indiqué
par l'orchestrateur : `git show bf8dad934`).

## Contexte

La passe 4 a rendu un LOW (P4-1) : dans `docs/api-external.md` (paragraphe des routes `manual` et `split`), la phrase
de l'ordre des refus disait « compte analytique (pour `manual`) », alors que `split` juge les comptes analytiques de
ses lignes sous le verrou, à l'étape 0 de `journal_entries::create_in_tx`, après la garde de la story. Le commit
`bf8dad934` récrit la parenthèse et ajoute l'entrée de Change Log de la fiche
`_bmad-output/implementation-artifacts/74-2-versement-stripe-ecrit-une-fois.md`.

## Axes à exercer (déclare au rapport ceux exercés et ceux non exercés)

1. La phrase corrigée est-elle **vraie** contre le code, pour `manual` (`post_manual_once`) comme pour `split`
   (`post_split_once`, `create_in_tx` dans `crates/kesh-db/src/repositories/journal_entries.rs`) ? Chercher
   `refuse_if_posted_by_provider` dans `crates/kesh-api/src/routes/reconciliation.rs` et lire ce qui suit. Un compte
   analytique est-il jugé **avant** la garde, au pré-vol, pour l'une des deux routes (ce qui rendrait la phrase
   fausse) ?
2. Le mot employé passe-t-il les gardes de vocabulaire de `crates/kesh-api/tests/textes_coherents.rs` (G25 et
   voisines : lire leurs motifs) ?
3. L'entrée de Change Log du commit : chiffres et noms exacts.

## Règles du rapport

Chaque finding : identifiant `P5-n`, sévérité, fichier et ligne, extrait `grep -nF` copié, remède. Tableau C/H/M/L.
Liste des axes exercés et non exercés. Un « 0 finding » sans cette liste ne compte pas.

## Interdits

Lecture seule. Aucune commande qui écrit, compile ou exécute : ni `cargo`, ni `npm`, ni `npx`, ni `python3`, ni
`docker`, ni `curl`, ni `scripts/*.sh` (`scripts/prepare-release.sh` compris), ni `git checkout|stash|commit|reset`.
Aucune redirection (`>`, `>>`, `tee`), aucun fichier temporaire. Seules commandes permises : `git diff`, `git show`,
`git log`, `grep`, `sed -n`, `cat`, `ls`, `wc`. Le seul fichier que tu écris est ton rapport, au chemin que te donne
l'orchestrateur, par l'outil d'écriture.
