# Prompt — validation P1 de la fiche `95-4-solde-dette-epic` (story de solde de l'Epic 95), passe complète

Tu valides, **en lecture seule**, la fiche de story `95-4-solde-dette-epic` de Kesh (comptabilité suisse ; Rust/Axum, MariaDB,
SvelteKit 5 runes), Epic 95, visée **v0.26.0** (provisoire, release prévue le 18 décembre). Kesh tient les livres réels du Project
Lead (Guy). La story solde la dette née des stories 95-1, 95-2, 95-5 et 95-6 : elle ne corrige qu'un texte (le refus de modification
d'une facture client validée, #1955) ; **aucune migration, aucun changement d'API, de route ni de règle de dévalidation**. Décision de
Guy du 2026-12-08 : pas de plafond fixe d'issues, mais la story reste petite. Le choix du lot (D-a) et du texte (D-b) est de
l'orchestrateur, non décidé par Guy : tu les juges comme tels.

- **Modèle : Opus** (première passe : jamais ciblée, jamais Haiku ; la passe suivante change de modèle). **Contexte frais. Passe
  complète.** Langue du rapport : français.
- Worktree : `le worktree `kesh-95-4``, branche `story/95-4-solde-dette-epic`. Fiche :
  `./_bmad-output/implementation-artifacts/95-4-solde-dette-epic.md`. Fichier d'epic :
  `./_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md`. Fiches sources : `95-1-accueil-ecart-releve-manuel.md`,
  `95-2-validation-facture-immuable.md`, `95-5-accueil-graphiques-et-exercice.md`, `95-6-graphique-mensuel-total-et-survol.md` (même dossier).
- Lis d'abord : le `CLAUDE.md` du worktree (story de solde, LOW corrigés dans la story, une issue par problème, Les cas rares
  s'écrivent, Inventorier les sites NON RÉSOLUS, Propagation post-patch, Toute règle visible s'écrit au manuel, Recette visuelle,
  Priorités des défauts, Issue Tracking Rule) ; `docs/agents-orchestration.md` ; les issues #1953, #1954, #1955 (`gh issue view`,
  lecture seule).

## Interdits

Tu n'écris **aucun fichier** hors de ton rapport. Tu ne lances **ni** `cargo`, **ni** `npm` / `npx`, **ni** `make`, **ni** aucun
`scripts/*` (dont `scripts/prepare-release.sh`, `scripts/test-fast.sh`, `scripts/gate-ci.sh`, `scripts/mem-guard.sh`,
`scripts/recette-montee.sh`, `scripts/install-hooks.sh`), **ni** `docker`, `mariadb`, `sqlx`, `curl`, `wget`, **ni** `git commit`,
`add`, `checkout`, `stash`, `restore`, `reset`, `push`, `worktree`, **ni** `gh` en écriture (`issue create|edit|comment|close`, `pr …`,
`label`, `api -X`), **ni** `sed -i`, `perl -pi`, `tee`, `>`, `>>` ou toute redirection vers un fichier, **ni** `pkill`, `killall`,
`kill` par motif, **ni** aucun interpréteur (`python3`…). Rien sous `~/kesh/`. Permis : `git log|show|diff|grep`, `grep`, `sed -n`,
`cat`, `ls`, `wc`, `pdftotext … -` (en tube, jamais vers un fichier), `gh … view|list`.

Rapport : **`kesh-gate-logs/e95/95-4/validation-p1.md`** (le seul fichier que tu écris, par l'outil d'écriture).

## Axes (chacun exercé, ou déclaré non exercé avec sa raison)

1. **Prémisses au code.** Chaque ligne citée par la fiche est relue (`invoices/[id]/edit/+page.svelte:68`, `fr-CH/messages.ftl:678` et
   `de/it/en:684`, `invoice-edit-page.test.ts:56`, `format.ts`, `BankAccountsCard.svelte`, `homepage_summary.rs:252`, `homepage_summary_e2e.rs:958`).
   Une ligne fausse ou une prémisse démentie est un finding.
2. **Complétude du relevé de dette (sites NON RÉSOLUS).** Relis les quatre fiches (Change Log, angles morts, Dev Agent Record,
   « doutes », « écarts ») et `git log origin/main..HEAD` : le tableau D1 à D8 oublie-t-il une dette née de l'epic (un LOW laissé, un
   défaut vu en chemin, un test manquant, une promesse fausse de documentation, un site de manuel) ? Inventorie **l'ensemble clos** des
   issues ouvertes qui citent ces stories (`gh issue list --state all --search`, par numéro de story, `95-`, `Epic 95`, `refs #1875`,
   `#1877`, `#1950`, `#1951`, `#1273`, `#1155`) et dis si #1953, #1954, #1955 sont bien les seules. Une dette classée « rien » est-elle
   vraiment sans effet sur les comptes ou les données ?
3. **Classement de chaque ligne.** Pour D1 à D8 : « faire ici », « déjà tracée », « rien » est-il juste ? #1953 (P4, format des
   milliers) est-il réellement hors de la dette de l'epic et trop large pour la story ? `generate` (D4) doit-elle être retirée ?
4. **Le correctif D1 : exactitude et traduction.** Le texte de D-b est-il vrai pour toute facture validée (droits, remise à la main,
   causes R404-R413) ? La formule ouverte est-elle cohérente avec le dialogue de la 95-2 (`invoice-validate-confirm-body`, quatre
   catalogues) ? Termes DE, IT, EN concordants avec `invoice-unvalidate-*` et les refus `error-invoice-unvalidate-blocked-*` ; syntaxe
   Fluent valide (une entrée cassée tue la locale : `crates/kesh-i18n/src/loader.rs`). Le rejet du texte de #1955 (« dévalidez-la d'abord ») est-il fondé ?
5. **Sites du symptôme.** Refais le grep sur tout le dépôt (code, fiches, tests, quatre locales, manuel, `docs/`, `README.md`,
   `website/`), **la valeur et non la formulation** : `ne se modifie plus`, `no longer be edited`, `nicht mehr geändert`, `non può più
   essere modificata`, `invoice-edit-not-draft`, `invoice-error-illegal-state`, avec sonde positive avant toute assertion d'absence. La
   fiche en oublie-t-elle un ? `invoice-error-illegal-state` est-elle lue (accès dynamique par préfixe compris) ?
6. **Critères et tâches testables.** Chaque AC est-il testable et rouge pour la bonne raison ? La garde de l'AC2 est-elle fausse par
   construction (les deux côtés du même extracteur) ? Les tests existants à scinder (AC3) et les gardes à ne pas casser
   (`i18n-keys.test.ts` `sitesTotal` 4290, `i18n-repli-divergent-actif.test.ts`, `i18n-un-repli-par-cle.test.ts`, `lint-i18n-ownership`,
   `textes_coherents.rs`) sont-ils nommés ? L'AC7 (preuve de solde) est-il vérifiable ?
7. **Manuel, PDF compris.** `docs/manual/fr/chapitres/utilisateur/facturation.tex` et le PDF publié, aplati avant de greper :
   `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`. Le manuel dit-il le refus de modification d'une facture
   validée ? La règle visible a-t-elle sa tâche (AC5, T3) ? Le manuel contredit-il le code ailleurs sur ce point ?
8. **Périmètre, splitting, recyclage.** Deux modules annoncés : recompte-les. Le lot dépasse-t-il « petit » ? La story élargit-elle
   #1955 au-delà de ce qui est décidé ? Une issue par problème : #1953 et #1954 ne sont-elles pas traitées à moitié ?
9. **Documentation et traçabilité.** Notes de version (une puce, numéro de release, sans epic) ; aucun mot-clé de fermeture dans la
   fiche ni dans `git log origin/main..HEAD --format=%B` ; cohérence de `sprint-status.yaml` (`95-4-solde-dette-epic`) et du fichier
   d'epic avec la fiche (Q1 tranchée, Q4 milestone de #1955) ; aucun chemin personnel ni donnée réelle ; décomptes recomptés depuis la
   source avec leur périmètre.
10. **Recette visuelle et fichiers communs.** T4 couvre-t-elle chaque état touché (refus validée, quatre langues ; annulée inchangée) ?
    Recoupement avec les Epics 91, 96 et la TVA (`invoices/[id]/edit`, catalogues i18n, `facturation.tex`) ; `gh pr list --state open`.

## Rapport

Pour chaque finding : identifiant `V1-n`, sévérité (CRITICAL, HIGH, MEDIUM, LOW), axe, constat **avec la ligne lue citée**
(`chemin:ligne` et extrait), conséquence, remède proposé. Pour tout CRITICAL ou HIGH qui affirme une absence ou un anti-pattern, la
commande `grep -nF` qui le prouve et sa sortie. En fin de rapport : décompte **CRITICAL / HIGH / MEDIUM / LOW** recompté depuis tes
findings ; la liste des **axes exercés** et des **axes non exercés** (avec la raison) ; les commandes lancées ; ton avis sur D-a (le
lot) et sur D-b (le texte). Un « 0 finding » sans cette liste ne compte pas comme passe.
