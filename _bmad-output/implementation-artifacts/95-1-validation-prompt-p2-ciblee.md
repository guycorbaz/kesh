# Prompt — validation P2 ciblée de la fiche `95-1-accueil-ecart-releve-manuel` (#1875)

Tu relis, **en lecture seule**, le **seul commit de la remédiation de la passe P1** de la fiche 95-1 de Kesh (comptabilité suisse ;
Rust/Axum, MariaDB, SvelteKit 5 runes), Epic 95, v0.26.0 provisoire. Story : les soldes d'un relevé saisi à la main deviennent
facultatifs (les deux ou aucun) ; un relevé sans soldes est ignoré par la tuile, par K3 et par le relevé précédent. Décisions de Guy :
D1 (2026-12-07) et D2 (2026-12-08, voie A), non rejugées. Aucune migration.

- **Modèle : Haiku** (la passe P1 était Opus 5.5, la remédiation Sonnet 5.5). **Contexte frais. Passe ciblée** : une seule lentille, la
  **fidélité de la remédiation**, sur le seul commit qui ajoute ce fichier : `git log -1 --format=%h -- _bmad-output/implementation-artifacts/95-1-validation-prompt-p2-ciblee.md`
  puis `git show <hash>` (donne-toi un diff unique aplati). Langue du rapport : français.
- Worktree : `/home/gcorbaz/devel/kesh-e95`, branche `epic/95-tableau-de-bord`. Fiche :
  `/home/gcorbaz/devel/kesh-e95/_bmad-output/implementation-artifacts/95-1-accueil-ecart-releve-manuel.md`. Rapport P1 (M1, M2, L1 à L8) :
  `/home/gcorbaz/devel/kesh-gate-logs/e95/95-1-validation-p1.md`.
- Lis d'abord le `CLAUDE.md` du worktree (Review Iteration Rule, passe ciblée, Propagation post-patch, Inventorier les sites NON RÉSOLUS,
  « Toute règle visible s'écrit au manuel », « Les cas rares s'écrivent, ils ne se codent pas », Haiku : grep ground-truth).

## Interdits

Tu n'écris **aucun fichier** hors de ton rapport. Tu ne lances **ni** `cargo`, **ni** `npm` / `npx`, **ni** `make`, **ni** aucun `scripts/*`
(dont `scripts/prepare-release.sh`, `scripts/test-fast.sh`, `scripts/gate-ci.sh`, `scripts/mem-guard.sh`, `scripts/recette-montee.sh`,
`scripts/install-hooks.sh`), **ni** `docker`, **ni** `mariadb` / `sqlx`, **ni** `curl` / `wget`, **ni** `git commit`, `git add`, `git checkout`,
`git stash`, `git restore`, `git reset`, `git push`, `git worktree`, **ni** `gh` en écriture (`issue create|edit|comment|close`, `pr …`,
`label`, `api -X`), **ni** `sed -i`, `perl -pi`, `tee`, `>`, `>>` ou toute redirection vers un fichier, **ni** `pkill`, `killall`, `kill`
par motif, **ni** `python3` ou tout interpréteur. Rien sous `~/kesh/`. Permis : `git log`, `git show`, `git diff`, `git grep`, `grep -nF`,
`sed -n`, `cat`, `ls`, `wc`, `pdftotext … -` (en tube), `gh … view|list`.

Rapport : **`/home/gcorbaz/devel/kesh-gate-logs/e95/95-1-validation-p2.md`** (le seul fichier que tu écris, par l'outil d'écriture).

## Axes (chacun exercé, ou déclaré non exercé avec sa raison)

1. **Prémisses du texte ajouté, lues au code.** Pour chaque fait neuf de la fiche, cite la ligne lue : `ManualStatementReason` (`COUNT = 11`,
   `ALL`, `index`, `crates/kesh-core/src/bank_imports/manual.rs`) et les sites du motif neuf `balances_incomplete` (AC1 : `manual_tests.rs`,
   `manual-statement-reason-label.ts`, `MOTIFS_DYNAMIQUES` de `i18n-keys.test.ts`, garde G24 de `textes_coherents.rs`, `docs/api-external.md:1238`) ;
   `routes/bank_imports.rs:272-273, 307-308` (soldes déjà nullables, AC9) ; `manual_tests.rs:252` et `:701` (AC6, AC7) ; `closing_checks.rs:784-790`
   et `:885` (AC5) ; `closing_checks.rs:88` et `:309` ; `bank_imports.rs:368` (`previous_statement_closing`, L3) ; `DeleteBankImportOutcome::HasReconciled`
   (`bank_imports.rs:550, 736`) ; `bank_statements_manual_e2e.rs:398` (relevé vide). L'angle mort du relevé vide (sans effet sur les comptes,
   supprimable) est-il vrai au code ?
2. **Manuel, PDF compris.** Inventaire d'AC8 contre `docs/manual/fr/chapitres/utilisateur/{import-bancaire,tableau-de-bord,exercices-comptables,faq-et-depannage-utilisateur}.tex`
   **et** `docs/manual/fr/user-manual.pdf` et `admin-manual.pdf`, aplatis avant de greper : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`. Les numéros de ligne
   cités existent-ils ? Reste-t-il une phrase du manuel que la story rend fausse et qu'AC8 omet ? Cherche la valeur : `solde de clôture`, `portent un solde`,
   `un CAMT`, `CSV seulement`, `inactif tant`, `Solde de départ attendu`, `se confronte`, `saisis`.
3. **Cohérence AC, tâches et fichiers touchés.** Chaque AC (1 à 9) a-t-il sa tâche de test (T1) et sa tâche de mise en œuvre (T2 à T5) ? Chaque fichier
   nommé en T1 à T5 figure-t-il aux *Fichiers touchés* et inversement ? Le décompte des modules de production (cinq, borne « plus de cinq » ; doute Q2 sur
   `kesh-db`) se **recompte** depuis la liste des fichiers. Le fichier d'epic (`_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md`) dit-il la même chose
   que la fiche (modules, contrat de l'API, ordre) ? Y reste-t-il « `features/homepage` », « attend la réponse de Guy » ou « Q1 » comme état courant ?
4. **Propagation post-patch.** Greper le symptôme, la valeur et non la formulation, sur la fiche, l'epic, `sprint-status.yaml`, les catalogues i18n et les manuels :
   `required` (afficherait « valeur requise »), `quatre` modules, `import CSV seulement`, `portée à établir`, `tests existants inchangés`, `computedClosingBalance`.
5. **Recyclage.** Un défaut de ce commit naît-il du correctif précédent (mêmes sites, autre forme) ? Si oui, dis-le : la règle prévoit alors de proposer à Guy la
   variante la plus simple, sans enchaîner d'autres passes.
6. **Documents de suivi.** Change Log de la fiche : une seule entrée, décompte 0/0/2/8 recompté depuis le rapport P1, modèles (Opus 5.5 / Sonnet 5.5) ;
   `sprint-status.yaml` (clé `95-1-accueil-ecart-releve-manuel`) cohérent et chargé par un parseur YAML ; aucun mot-clé de fermeture dans le message du commit
   (`git log -1 --format=%B | grep -niE '\b(close[sd]?|fix(e[sd])?|resolve[sd]?) #[0-9]'` doit être vide).

## Format du rapport

Findings classés CRITICAL / HIGH / MEDIUM / LOW, chacun avec sa preuve (fichier:ligne, extrait). Tout CRITICAL ou HIGH qui affirme une absence se vérifie par
`grep -nF` avant d'être rendu. Termine par la liste des **axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas).
