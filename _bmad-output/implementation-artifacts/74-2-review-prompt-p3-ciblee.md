# Story 74-2 — revue de code, passe 3 (ciblée, une lentille)

Rédige en français. Passe **ciblée** au sens du `CLAUDE.md` (§ *La passe ciblée*), en contexte frais, lecture seule :
une seule lentille, braquée sur **le seul commit de la remédiation précédente**, `126c64996` (dans le worktree indiqué
par l'orchestrateur : `git show 126c64996`).

## Contexte

La passe 2 de revue a rendu un seul LOW (P2-1) : dans `crates/kesh-db/src/repositories/reconciliation_link.rs`
(module `tests`), le test neuf de la story, `the_posted_by_provider_query_is_the_matched_elsewhere_query_plus_the_provider_link`,
avait été inséré entre le commentaire de la Story 34-4 et le test qu'il documente,
`the_matched_elsewhere_query_is_the_list_query_plus_the_link`. Le commit `126c64996` rend ce commentaire à son test et
documente le test neuf. L'entrée « Revue de code P2 » du Change Log de la fiche
(`_bmad-output/implementation-artifacts/74-2-versement-stripe-ecrit-une-fois.md`) le décrit.

## Axes à exercer (déclare au rapport ceux exercés et ceux non exercés)

1. Le commentaire de la 34-4 est-il maintenant au-dessus du bon test, intact (aucun mot perdu), et le test neuf a-t-il
   une documentation **vraie** (relire `EntrySqlMode::PostedByProvider`, `PROVIDER_LINK`, et la colonne
   `provider_linked` de `page_entry_rows` pour vérifier « `providerPostedCount > 0` si et seulement si la garde
   refuse ») ?
2. Le commit ne touche-t-il **aucune ligne de production** (seulement `mod tests` et la fiche) ? Les assertions des
   deux tests sont-elles inchangées ?
3. L'entrée de Change Log du commit est-elle exacte (décomptes, noms, fichiers) ?

## Règles du rapport

Chaque finding : identifiant `P3-n`, sévérité, fichier et ligne, extrait `grep -nF` copié, remède. Tableau C/H/M/L.
Liste des axes exercés et non exercés. Un « 0 finding » sans cette liste ne compte pas.

## Interdits

Lecture seule. Aucune commande qui écrit, compile ou exécute : ni `cargo`, ni `npm`, ni `npx`, ni `python3`, ni
`docker`, ni `curl`, ni `scripts/*.sh` (`scripts/prepare-release.sh` compris), ni `git checkout|stash|commit|reset`.
Aucune redirection (`>`, `>>`, `tee`), aucun fichier temporaire. Seules commandes permises : `git diff`, `git show`,
`git log`, `grep`, `sed -n`, `cat`, `ls`, `wc`. Le seul fichier que tu écris est ton rapport, au chemin que te donne
l'orchestrateur, par l'outil d'écriture.
