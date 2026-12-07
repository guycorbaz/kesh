# Revue du code d'intégration de la release 0.25.0, P1 — prompt

Passe complète, contexte frais, rapport en français (`CLAUDE.md` § *Fusions et fichiers communs* : commits de fusion relus
en diff combiné, interactions sans conflit de texte). Worktree `/home/gcorbaz/devel/kesh-rel1208`, branche
`release/2026-12-08`, base `origin/main`. La release porte l'Epic 89 (stories 89-1, 89-7, 89-8), l'Epic 90 (90-1, 90-3),
une migration et trois dépendances montées (#1904).

## Ce que tu lis

1. `git log --oneline --graph origin/main..HEAD` ; chaque fusion par `git show --cc <fusion>`, celles de l'Epic 89
   comprises (89-1, 89-7, 89-8 dans l'epic, aucune n'a encore eu de relecture indépendante).
2. Les fichiers que plusieurs stories touchent (`git diff --name-only` par epic, puis l'intersection), dont
   `crates/kesh-api/src/errors.rs`, `crates/kesh-db/src/errors.rs`, les quatre catalogues, `InvoiceForm.svelte`,
   `docs/api-external.md`, `facturation.tex`, `factures-fournisseurs-et-paiements.tex`, `premier-demarrage.tex`.
3. Le CHANGELOG `[0.25.0]` contre les fiches et contre le code ; les deux sections de manuel neuves (« Passer à la
   0.25.0 », administration ; « Version 0.25.0 », annexe de l'utilisateur).

## Axes (déclare chacun exercé ou non exercé)

1. **Résolutions** : chaque conflit garde-t-il les deux intentions ? Compteurs (174 routes, 138 sans écriture, 4279 sites),
   `sprint-status.yaml` (aucune clé en double, statuts justes).
2. **Interactions sans conflit de texte** : deux stories qui changent la même règle dans deux fichiers ; la 89-8 et la 90-1
   sur le formulaire de facture ; la 89-7 et la 89-8 sur la fiche d'un article ; la 90-3 et les données de démonstration,
   l'installation neuve, une sauvegarde restaurée.
3. **Migration** : P1 à P8 de § *Migration breaking policy*, audit d'idempotence à 101, squash de test.
4. **Dépendances** : `Cargo.lock`, `package-lock.json` et `deny.toml` ne changent que ce que #1904 annonce.
5. **CHANGELOG et manuel contre code, PDF compris** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : chaque phrase est-elle
   vraie ? Chaque ⚠️ est-il justifié, en manque-t-il un ? Aucun epic ni story nommé dans un document pour l'utilisateur.
6. **Version** : crates, `\keshVersion`, date, URL au tag `v0.25.0`. `website/` n'est pas touché : la PR #1936 le refait.

## Interdits

Lecture seule, sauf ton rapport. Aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python3`, `docker`, `make`,
`sed -i`, ni `scripts/prepare-release.sh` ni aucun script. Permis : `git show/diff/log/grep`, `grep`, `sed -n`, `cat`, `ls`,
`wc`, `pdftotext … -`. Toute affirmation de présence ou d'absence s'appuie sur une sortie copiée au rapport.

## Rapport

`/home/gcorbaz/devel/kesh-gate-logs/rel0250/revue-integration-p1.md` : décompte `C/H/M/L`, findings (sévérité, fichier et
ligne, preuve, scénario, correctif), axes exercés et non exercés. Un cas rare qui ne fausse ni comptes ni données est au plus
LOW. Réponds par le décompte et les findings au-dessus de LOW, court.
