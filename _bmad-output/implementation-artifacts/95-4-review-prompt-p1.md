# Prompt — revue de code P1 de la story `95-4-solde-dette-epic` (#1955), passe complète

Tu relis, **en lecture seule**, le développement de la story 95-4 de Kesh (comptabilité suisse ; Rust/Axum, MariaDB, SvelteKit 5
runes), story de solde de l'Epic 95, visée v0.26.0 (provisoire). La story ne change que des **textes** : le refus d'ouvrir
l'écran *Modifier* d'une facture client validée cesse d'affirmer qu'elle « ne se modifie plus » et dit la sortie (la dévalidation, si
rien ne la retient), comme le dialogue de validation depuis la 95-2. Aucune migration, aucun changement d'API, de route ni de règle
de dévalidation. Les décisions D-a à D-d de la fiche (texte du refus, clé `invoice-error-illegal-state` retirée, site
`invoice-pdf-error-charset-invoice-number` jugé et laissé) sont à juger comme telles.

- **Modèle : Opus** (le développement est de Sonnet 5.5 / Opus 5.5 selon le commit ; la passe complète alterne : Opus). Contexte frais.
  **Passe complète** (jamais ciblée, jamais Haiku). Langue du rapport : français.
- Worktree : `/home/gcorbaz/devel/kesh-95-4`, branche `story/95-4-solde-dette-epic`. Diff : `git diff origin/epic/95-tableau-de-bord...HEAD`
  (à aplatir). Fiche : `_bmad-output/implementation-artifacts/95-4-solde-dette-epic.md` (Dev Agent Record, File List, Change Log).
- Lis d'abord le `CLAUDE.md` (Qualité du code, Recette visuelle, Review Iteration Rule, Propagation post-patch, Inventorier les sites
  NON RÉSOLUS, Documentation à synchroniser, « Toute règle visible s'écrit au manuel », « Une promesse fausse dans la documentation »,
  « Les cas rares s'écrivent ») et `docs/agents-orchestration.md`.
- Captures : `/home/gcorbaz/devel/kesh-gate-logs/s95-4/modifier-{validee,annulee}-{fr,de,it,en}.png` (à regarder avec l'outil de lecture d'images).

## Interdits

Tu n'écris **aucun fichier** hors de ton rapport. Tu ne lances **ni** `cargo`, **ni** `npm` / `npx`, **ni** `make`, **ni** aucun
`scripts/*` (dont `scripts/prepare-release.sh`, `scripts/test-fast.sh`, `scripts/gate-ci.sh`, `scripts/mem-guard.sh`,
`scripts/recette-montee.sh`), **ni** `docker` / `docker compose`, `mariadb`, `sqlx`, `curl`, `wget`, **ni** `git commit`, `git add`,
`git checkout`, `git stash`, `git restore`, `git reset`, `git push`, `git worktree`, **ni** `gh` en écriture, **ni** `sed -i`,
`perl -pi`, `tee`, `>`, `>>` ou toute redirection vers un fichier, **ni** `pkill`, `killall`, **ni** `python3` ou tout autre
interpréteur. Permis : `git log|show|diff|grep`, `grep`, `sed -n`, `cat`, `ls`, `wc`, `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`
(en tube), `gh … view|list`.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/s95-4/review-p1.md` (le seul fichier que tu écris).

## Axes (chacun exercé, ou déclaré non exercé avec sa raison ; un « 0 finding » sans cette liste ne compte pas)

1. **Textes** : les quatre valeurs de `invoice-edit-not-draft-validated` sont celles de D-b, mot pour mot ; le repli Svelte
   (`frontend/src/routes/(app)/invoices/[id]/edit/+page.svelte`) égale le `fr-CH` ; la syntaxe Fluent reste valide (apostrophe, deux-points) ;
   `invoice-edit-not-draft-cancelled` est inchangée dans les quatre catalogues et son repli.
2. **Clé retirée** : `invoice-error-illegal-state` absente des quatre catalogues et de tout code ; grep de la valeur et d'un accès
   dynamique par préfixe `invoice-error-` ; `sitesTotal` de `i18n-keys.test.ts` (4290) tient.
3. **Gardes** : `i18n-validation-facture-promesse.test.ts` (valeur lue, relevé non vide, motifs par langue éprouvés contre l'ancien texte,
   clé morte absente) ; G13 `REPLIS_A_SITE_UNIQUE` passée de 97 à 98, commentaire de tête compris, recomptée sur la liste ; le journal
   `kesh-gate-logs/e95/95-4/rouge.txt` prouve le rouge sur l'ancien texte (8 rouges de la garde, 2 de la page).
4. **Manuel** (`docs/manual/fr/chapitres/utilisateur/facturation.tex`, règle R004) **contre le code, PDF compris** (aplatir avant de greper) :
   la phrase décrit ce que fait l'écran ; le renvoi `\ref{sec:suppression-facture}` mène à *Dévalider une facture* ; le tableau R404-R413
   est complet au regard de `invoices::unvalidate` ; aucune phrase du manuel ne dit encore « ne se modifie plus » d'une facture validée.
   Les PDF versionnés se régénèrent à la release : ne pas reprocher leur ancien contenu, mais le signaler s'il contredit le `.tex`.
5. **Propagation** : grep de la valeur (`ne se modifie plus`, `no longer be edited`, `nicht mehr geändert werden`, `non può più essere
   modificata`, `ne se corrige pas`, `cannot be corrected`, `nicht korrigieren`, `non si corregge`) sur code, tests, quatre locales,
   manuels, site, README ; chaque site restant est justifié au Dev Agent Record ; le site `supplier-invoices-edit-not-draft-notice` et
   les textes d'autres objets sont bien hors périmètre.
6. **AC4** : diff vide sur `crates/kesh-db/src` et `crates/kesh-api/src`.
7. **Recette visuelle** : les captures montrent le texte attendu pour la facture validée, et le texte inchangé pour l'annulée, sans débordement ;
   la capture vient d'une page buildée avec API interceptée (déclaré au Dev Agent Record) : juger si cela suffit.
8. **E2E** (`frontend/tests/e2e/invoice-edit-guard.spec.ts`) : l'assertion lit bien « dévalidation » et refuse « ne se modifie plus »
   (non rejouée par le développeur si le Dev Agent Record le dit).
9. **Relevé de solde (AC7)** : lignes D1 à D8 reprises, chacune *faite*, *déjà tracée* ou *rien* avec preuve ; décomptes recomptés avec leur
   périmètre ; aucune issue ouverte en plus.
10. **Fiche** : Dev Agent Record, File List, Change Log ; « n'affirme que ce qui a tourné » (gate complet et E2E complet non joués ici).

## Rapport

Findings `R1-n`, sévérité (CRITICAL, HIGH, MEDIUM, LOW), avec `chemin:ligne` et extrait lu ; décompte recompté ; **axes exercés** et
**axes non exercés** (avec la raison) ; commandes lancées.
