# Prompt — revue de code P1 de la story `95-2-validation-facture-immuable` (#1877), passe complète

Tu relis, **en lecture seule**, le développement de la story 95-2 de Kesh (comptabilité suisse ; Rust/Axum, MariaDB, SvelteKit 5
runes), Epic 95, visée v0.26.0 (provisoire). La story ne change que des **textes** : le dialogue de validation d'une facture client
cesse de promettre une facture « immuable ». Décision de Guy du 2026-12-08 (D2) : le dialogue dit « Une fois validée, la facture ne se
modifie qu'après dévalidation, si rien ne la retient (règlement, rappel, avoir, envoi, clôture…). » Aucune migration, aucun
changement d'API, de route ni de règle de dévalidation. Q2 (clé `invoice-validate-success-body` retirée), Q3 (refus de modification
non touché) et Q4 sont des choix de l'orchestrateur : tu les juges comme tels.

- **Modèle : Opus ou Sonnet, différent de celui qui a développé (Opus 5.5 ; donc Sonnet). Contexte frais. Passe complète** (jamais
  ciblée, jamais Haiku). Langue du rapport : français.
- Worktree : `/home/gcorbaz/devel/kesh-95-2`, branche `story/95-2-validation-facture-immuable`. Diff : `git diff origin/epic/95-tableau-de-bord...HEAD`
  (à aplatir). Fiche : `_bmad-output/implementation-artifacts/95-2-validation-facture-immuable.md` (Dev Agent Record, File List, Change Log).
- Lis d'abord le `CLAUDE.md` (Qualité du code, Recette visuelle, Review Iteration Rule, Propagation post-patch, Documentation à
  synchroniser, « Toute règle visible s'écrit au manuel », « Une promesse fausse dans la documentation ») et `docs/agents-orchestration.md`.
- Captures : `/home/gcorbaz/devel/kesh-gate-logs/e95/95-2/capture/dialogue-validation-{fr,de,it,en}.png` (à regarder avec l'outil de lecture d'images).

## Interdits

Tu n'écris **aucun fichier** hors de ton rapport. Tu ne lances **ni** `cargo`, **ni** `npm` / `npx`, **ni** `make`, **ni** aucun
`scripts/*` (dont `scripts/prepare-release.sh`, `scripts/test-fast.sh`, `scripts/gate-ci.sh`, `scripts/mem-guard.sh`,
`scripts/recette-montee.sh`), **ni** `docker` / `docker compose`, `mariadb`, `sqlx`, `curl`, `wget`, **ni** `git commit`, `git add`,
`git checkout`, `git stash`, `git restore`, `git reset`, `git push`, `git worktree`, **ni** `gh` en écriture, **ni** `sed -i`,
`perl -pi`, `tee`, `>`, `>>` ou toute redirection vers un fichier, **ni** `pkill`, `killall`, **ni** `python3` ou tout autre
interpréteur. Permis : `git log|show|diff|grep`, `grep`, `sed -n`, `cat`, `ls`, `wc`, `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`
(en tube), `gh … view|list`.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/s95-2/review-p1.md` (le seul fichier que tu écris).

## Axes (chacun exercé, ou déclaré non exercé avec sa raison ; un « 0 finding » sans cette liste ne compte pas)

1. **Textes** : les quatre valeurs de `invoice-validate-confirm-body` sont celles de la fiche (T2), mot pour mot ; le repli Svelte
   (`frontend/src/routes/(app)/invoices/[id]/+page.svelte`) égale le `fr-CH` ; la syntaxe Fluent reste valide (apostrophe, `…`).
2. **Clé retirée** : `invoice-validate-success-body` absente des quatre catalogues et de tout code ; grep de la valeur sur tout le dépôt.
3. **Garde** (`frontend/src/lib/shared/i18n-validation-facture-promesse.test.ts`) : périmètre `invoice-`, ensemble non vide, motifs
   propres à la dévalidation, éprouvés contre l'ancien texte ; garde réellement rouge sur l'ancien texte (journal `rouge-garde.log`) ;
   G13 (`REPLIS_A_SITE_UNIQUE`, compte « quatre-vingt-dix-sept » recompté depuis la liste).
4. **Manuel** (`docs/manual/fr/chapitres/utilisateur/{facturation,annexes}.tex`) **contre le code, PDF compris** (aplatir avant de greper) :
   chaque cause de refus de `invoices::unvalidate` est au tableau R404-R413 ; la phrase du dialogue est citée mot pour mot à
   *Valider une facture* ; aucune promesse d'immutabilité ne subsiste (grep de `ne se modifie plus`, `définitive`, `immuable`).
   Les PDF versionnés sont régénérés à la release : ne pas reprocher leur ancien contenu, mais le signaler s'il contredit le `.tex`.
5. **Glossaire** (`docs/i18n-glossaire.md`) : ligne « immuable » annotée et non retirée ; compte de la partie A inchangé.
6. **Propagation** : grep du symptôme (`immuable`, `immutable`, `unveränderlich`, `immutabile`, `ne se modifie plus`) sur code, tests, quatre
   locales, manuels, site, README ; chaque site restant est justifié par la fiche.
7. **AC6** : diff vide sur `crates/kesh-db/src` et `crates/kesh-api/src`.
8. **Recette visuelle** : les quatre captures montrent le texte attendu, sans débordement.
9. **Fiche** : Dev Agent Record, File List, Change Log et décomptes recomptés ; « n'affirme que ce qui a tourné » (gate complet et E2E non joués).
10. **E2E** (`frontend/tests/e2e/invoice-unvalidate.spec.ts`) : l'assertion lit bien la phrase de D2 (non rejoué par le développeur).
