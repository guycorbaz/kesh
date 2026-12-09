# Prompt — validation P1 de la fiche `95-2-validation-facture-immuable` (#1877), passe complète

Tu valides, **en lecture seule**, la fiche de story `95-2-validation-facture-immuable` de Kesh (comptabilité suisse ; Rust/Axum,
MariaDB, SvelteKit 5 runes), Epic 95, visée **v0.26.0** (provisoire). Kesh tient les livres réels du Project Lead (Guy). La story ne
change que des **textes** : le dialogue de validation d'une facture client cesse de promettre une facture « immuable » ; **aucune
migration, aucun changement d'API, de route ni de règle de dévalidation**. Décision de Guy du 2026-12-08 (D2) : le dialogue dit
« Une fois validée, la facture ne se modifie qu'après dévalidation, si rien ne la retient (règlement, rappel, avoir, envoi, clôture…). »
Q2, Q3 et Q4 sont des **choix de l'orchestrateur**, non décidés par Guy : tu les juges comme tels.

- **Modèle : Opus** (ou Sonnet si Opus manque ; la passe suivante change de modèle). **Contexte frais. Passe complète** (première
  passe : jamais ciblée, jamais Haiku). Langue du rapport : français.
- Worktree : `/home/gcorbaz/devel/kesh-e95`, branche `epic/95-tableau-de-bord`. Fiche :
  `/home/gcorbaz/devel/kesh-e95/_bmad-output/implementation-artifacts/95-2-validation-facture-immuable.md`. Fichier d'epic :
  `/home/gcorbaz/devel/kesh-e95/_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md`.
- Lis d'abord : le `CLAUDE.md` du worktree (Qualité du code, Recette visuelle, Review Iteration Rule, Inventorier les sites NON
  RÉSOLUS, Propagation post-patch, Priorités des défauts, Issue Tracking Rule, Règle de splitting préventif, Documentation à
  synchroniser, « Toute règle visible s'écrit au manuel », « Une promesse fausse dans la documentation ») ;
  `docs/agents-orchestration.md` ; l'issue (`gh issue view 1877 --json number,title,body,comments`, lecture seule).

## Interdits

Tu n'écris **aucun fichier** hors de ton rapport. En particulier, tu ne lances **ni** `cargo` (build, test, nextest, clippy, fmt),
**ni** `npm` / `npx` (check, test, build, lint), **ni** `make`, **ni** aucun `scripts/*` (dont `scripts/prepare-release.sh`,
`scripts/test-fast.sh`, `scripts/gate-ci.sh`, `scripts/mem-guard.sh`, `scripts/recette-montee.sh`, `scripts/install-hooks.sh`),
**ni** `docker` / `docker compose`, **ni** `mariadb` / `sqlx`, **ni** `curl` / `wget`, **ni** `git commit`, `git add`, `git checkout`,
`git stash`, `git restore`, `git reset`, `git push`, `git worktree`, **ni** `gh` en écriture (`issue create|edit|comment|close`,
`pr …`, `label`, `api -X`), **ni** `sed -i`, `perl -pi`, `tee`, `>`, `>>` ou toute autre redirection vers un fichier (même « jetable »,
même dans le scratchpad), **ni** `pkill`, `killall` ni `kill` par motif, **ni** `python3` ou tout autre interpréteur (lire avec
`grep`, `sed -n`, `cat`). Rien sous `~/kesh/`. Permis : `git log`, `git show`, `git diff`, `git grep`, `grep`, `sed -n`, `cat`, `ls`,
`wc`, `pdftotext … -` (vers la sortie standard, **en tube**, jamais vers un fichier), `gh … view|list`.

Rapport : **`/home/gcorbaz/devel/kesh-gate-logs/s95-2/validation-p1.md`** (le seul fichier que tu écris, par l'outil d'écriture).

## Axes (chacun exercé, ou déclaré non exercé avec sa raison)

1. **Prémisses au code.** Chaque ligne citée par la fiche est relue : `invoices::unvalidate` (`crates/kesh-db/src/repositories/invoices.rs:1647`,
   doc l. 1608-1612, refus l. 1697-1762 et suite), `unvalidate_invoice_handler` (`crates/kesh-api/src/routes/invoices.rs:1049`),
   `fr-CH/messages.ftl:761-763` et `4118-4123`, `de-CH:3108-3112`, `it-CH:3109-3113`, `en-CH:3115-3119`, repli
   `frontend/src/routes/(app)/invoices/[id]/+page.svelte:2102-2105`. Une ligne fausse, une prémisse démentie, une cause plus profonde
   manquée est un finding.
2. **Inventaire des causes de refus de la dévalidation.** Relis `unvalidate` et `journal_entries::delete_in_tx` en entier : le tableau
   du point 1 de la fiche est-il **complet** (clés `error-invoice-unvalidate-blocked-*` et toute autre erreur renvoyée) ? Inventorie
   l'ensemble clos des sites qui **refusent** et, pour chacun, dis s'il est dit par la phrase de D2, couvert par sa formule ouverte, ou
   contredit par elle. Le lettrage est-il bien inatteignable ?
3. **Exactitude de la phrase de D2.** Chaque mot nommé (règlement, rappel, avoir, envoi, clôture) correspond-il à une cause réelle ?
   « si rien ne la retient » est-il vrai pour les trois causes non nommées (rapprochement bancaire, contre-passation, verrou de période) ?
   La phrase promet-elle encore, de façon plus étroite, une dévalidation que Kesh refuse ? « ne se modifie qu'après dévalidation » est-il
   vrai pour toute facture validée (y compris : droits Admin/Comptable seulement, facture remise à la main, R415) ?
4. **Textes DE, IT, EN** (tâche T2 de la fiche). Justesse de la traduction, concordance des termes avec `invoice-unvalidate-button`,
   `invoice-unvalidate-confirm-*` et les `error-invoice-unvalidate-blocked-*` des trois catalogues (relis-les), syntaxe Fluent valide
   (une entrée cassée tue toute la locale : `crates/kesh-i18n/src/loader.rs`), ponctuation, placeables absents, radicaux de la garde AC3
   (`dévalid`, `Freigabe`, `convalida`, `unvalidat`) présents dans chaque texte proposé.
5. **Sites de la promesse « immuable ».** Refais le grep sur tout le dépôt (code, fiches, tests, quatre locales, `docs/`, `README.md`,
   `website/`, `crates/*/tests`, `frontend/tests`), **la valeur et non la formulation** : `immuable`, `immutable`, `unveränderlich`,
   `immutabile`, `ne se modifie plus`, `rend la facture définitive`, `définitive`, `non modifiable`, `figée`. Sonde positive avant toute
   assertion d'absence. La fiche en oublie-t-elle un (messages de facture fournisseur, avoirs, brochure, site, aide, info-bulles) ?
6. **Q2, Q3, Q4 (choix de l'orchestrateur).** Retrait de `invoice-validate-success-body` : est-elle vraiment lue par aucun code (cherche
   `invoice-validate-success`, `validate-success-body`, les accès dynamiques par préfixe, les fixtures, `i18n-keys.test.ts`,
   `textes_coherents.rs`, tout compteur de clés) ? Le retrait casse-t-il une garde de parité ou un décompte ? Garder « Elle recevra un
   numéro définitif… » est-il vrai (le numéro survit-il à la dévalidation) ? Ne pas toucher `invoice-edit-not-draft-validated` laisse-t-il
   une promesse fausse ? Donne ton avis sur chacune.
7. **Manuel, PDF compris.** `docs/manual/fr/chapitres/utilisateur/facturation.tex` (l. 16, 229, 1147-1182), `annexes.tex:68` **et** les PDF
   publiés, aplatis avant de greper : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '` (motifs : « ne se modifie
   plus », « rend la facture définitive », « Dévalider »). Le tableau des refus R404-R413 liste-t-il **toutes** les causes du point 2, avec
   le bon motif et la bonne issue ? La règle visible du dialogue (ce qu'il dit, formule ouverte, renvoi au tableau) a-t-elle sa tâche et
   son critère (AC4) ? Le manuel contredit-il le code ailleurs (`grep -n "dévalid\|dévalide" docs/manual/fr/chapitres/**/*.tex`) ? Les
   manuels DE/IT/EN existent-ils et sont-ils hors périmètre à bon droit ? Le guide de l'API (`docs/api-external.md`), le site et le
   `README.md` décrivent-ils la validation ?
8. **Critères et tests.** Chaque AC est testable et rougit pour la bonne raison ; la garde de l'AC3 rougit sur `main` (sonde positive) ;
   aucun test vrai par construction (les deux côtés du même extracteur) ; le test du repli Svelte égale bien `fr-CH` ; E2E nommé ;
   AC6 (aucune règle de dévalidation ne change) vérifiable. Les gardes existantes à ne pas casser : `i18n-keys.test.ts`,
   `i18n-repli-divergent-actif.test.ts`, `i18n-un-repli-par-cle.test.ts`, `lint-i18n-ownership`, `textes_coherents.rs`.
9. **Glossaire.** `docs/i18n-glossaire.md` l. 141 et 232 : le terme « immuable » sort-il bien de la partie A, et les recomptes du
   glossaire (partie A, partie B) restent-ils justes ?
10. **DRY et réutilisation.** Le repli Svelte duplique le texte français : est-ce la convention du dépôt (`i18n-repli-catalogue.ts`) ?
    Une garde ou un module existant fait-il déjà ce que l'AC3 demande ?
11. **Règle de splitting et périmètre.** Recompte les modules (crate ou domaine du frontend) : deux annoncés. La fiche élargit-elle
    #1877 au-delà de ce que Guy a décidé (retrait de la clé, glossaire, manuel) ? La règle « une issue par story » et le recyclage des
    défauts : cette fiche a déjà été révisée une fois (D2 remplacée) ; le dis-tu recyclée, au sens de la règle de splitting ?
12. **Notes de version et documentation.** Une puce, numéro de release seulement, sans epic ; aucun mot-clé de fermeture (`closes`,
    `fixes`, `resolves` et variantes) dans la fiche ni dans les messages de commit (`git log origin/main..HEAD --format=%B`) ;
    cohérence de `sprint-status.yaml` (clé `95-2-validation-facture-immuable`) et du fichier d'epic avec la fiche.
13. **Fichiers communs et coordination.** Recoupement avec les Epics 91 (menus), 96 et ceux de la TVA (catalogues i18n, manuel,
    `invoices/[id]/+page.svelte`) ; `gh pr list --state open`.
14. **Recette visuelle.** La tâche T5 couvre-t-elle chaque état touché (dialogue, quatre langues) ; le message de succès retiré n'a
    plus d'état à capturer : est-ce juste ?

## Rapport

Pour chaque finding : identifiant `V1-n`, sévérité (CRITICAL, HIGH, MEDIUM, LOW), axe, constat **avec la ligne lue citée**
(`chemin:ligne` et l'extrait), conséquence, remède proposé. Pour tout CRITICAL ou HIGH qui affirme l'absence d'un code ou la présence
d'un anti-pattern, la commande `grep -nF` qui le prouve et sa sortie.
En fin de rapport : décompte **CRITICAL / HIGH / MEDIUM / LOW**, recompté depuis tes findings ; la liste des **axes exercés** et des
**axes non exercés** (avec la raison) ; les commandes lancées ; et ton avis sur Q2, Q3 et Q4. Un « 0 finding » sans cette liste ne
compte pas comme passe.
