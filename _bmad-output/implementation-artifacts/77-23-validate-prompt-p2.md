# Prompt de la passe de validation P2 (ciblée) — fiche 77-23

Passe **ciblée**, **modèle Sonnet** (la P1 était Opus), **contexte frais**, **une seule lentille** : le commit de remédiation de la P1, rien d'autre. Lentille : *les corrections sont-elles vraies au code, complètes et cohérentes entre la fiche et l'inventaire ?*

## Mission

Relis le seul diff de remédiation (`git diff 29a87c869..HEAD -- _bmad-output/implementation-artifacts/77-23-*.md`) de la fiche `77-23-admin-monitoring-conformite.md` et de `77-23-inventaire-regles.md`. La P1 (Opus, `29a87c869`) rendait 0/0/5/6 : M1 compte *Décompte TVA* employé par aucune écriture ; M2 F32 est une garde ; M3 aucun `\ref` vers le manuel utilisateur ; M4 garde G18 ; M5 suppression d'une écriture et d'un brouillon ; L1 à L6. Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule*, § *La passe ciblée*) et `docs/manual/guide-de-redaction.md`. **Rien ne se réécrit**, aucun `.tex`, aucun code.

## Axes (déclare chacun : exercé ou non exercé, avec la preuve de ce que tu as lu)

1. **Les dix lignes relevées** (F09, F10, F14, F20, F22, F23, F26, F27, F29, F32) : ouvre chaque fichier et ligne cités et juge que la preuve dit ce qu'on lui fait dire ; en particulier F20 (désignation « à la fin de l'assistant, si les réglages sont vierges »), F10 (l'avoir refuse un compte archivé : `credit_notes.rs:576-605`) et F32.
2. **Les lignes rouvertes** : C03 à C05, C15, C19 (`backup.rs:122`), C23, C30 (le grep rend-il bien seulement des tests ?), M33 et C11 (les suppressions de `journal_entries.rs:2316, 2557` et `invoices.rs:1487, 1553` sont-elles bien bornées comme l'écrit la fiche ?).
3. **Le compte *Décompte TVA*** : `grep -rn default_vat_decompte_account_id crates/*/src` — aucune écriture ne l'emploie ? La règle écrite en C5 est-elle exacte ?
4. **Renvois** : plus aucun `\ref` vers une étiquette du manuel utilisateur dans la fiche et l'inventaire ; les `\ref` restants visent une étiquette du manuel d'administration qui existe.
5. **G18** : le fragment « Avec plusieurs sociétés activées, chaque requête écrit » est-il imposé à M4 ; la fiche écrit-elle une tournure de `MULTI_SOCIETE` (`textes_coherents.rs:1536`) ?
6. **Décomptes** : 112 lignes (43/36/33), classes (Facturation 31 + 2), 22 mentions (20 + 2), treize sections (4 + 9) ; recompte depuis la source, avec le périmètre. Propagation : greper `Douze|douze|huit sections|dix-huit` sur tout `77-23-*` et `sprint-status.yaml`.
7. **Cohérence** : C9 est-elle présente au plan, aux AC, aux tâches et à l'inventaire (F24, F25) ? Le Change Log dit-il la vérité ?

## Interdits

Aucun `.tex`, code, PDF modifié. Ni `cargo`, `npm`, `make`, `docker`, ni `scripts/prepare-release.sh`, ni script qui écrit ; aucune écriture GitHub ; pas de sous-agent ; aucun fichier écrit hors de ce rapport. Lecture seule : `grep`, `git log/diff/show`, `gh ... list/view`, `python3 -I scripts/langage-clair.py`.

## Rendu

Findings par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chacun avec fichier et ligne, preuve citée, correction proposée ; le **compte C/H/M/L** ; la **liste des axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas). Un finding CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rendu.
