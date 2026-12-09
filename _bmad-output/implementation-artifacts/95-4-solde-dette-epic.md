# Story 95-4-solde-dette-epic : solde de la dette de l'Epic 95 (le refus de modification d'une facture validée ne contredit plus le dialogue)

Status: done

*Fiche rédigée le 2026-12-08 (workflow `bmad-create-story`, sans développement). Worktree `kesh-95-4`, branche `story/95-4-solde-dette-epic` (partie de `epic/95-tableau-de-bord`, `origin/main` v0.25.1 fusionné). Fichier d'epic : `_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md`. Release visée : v0.26.0 (provisoire). Issue : **#1955** (P4, `enhancement`, milestone v0.26.0, ouverte par la 95-2). **Plafond d'issues** : Guy a répondu le 2026-12-08 qu'il n'y a pas de plafond fixe, mais que la story reste petite, la release étant prévue le 18 décembre ; **une seule issue est retenue**. Cette story se ferme en dernier, après les 95-1, 95-2, 95-5 et 95-6 (toutes `done` dans `epic/95-tableau-de-bord`).*

## Story

En tant que personne qui modifie une facture client, je veux que le refus d'une facture validée dise **la sortie** (la dévalidation), comme le dialogue de validation depuis la 95-2, au lieu d'affirmer qu'elle « ne se modifie plus », pour que Kesh ne se contredise pas d'un écran à l'autre.

## Relevé de la dette de l'epic

Périmètre : la dette **née des stories 95-1, 95-2, 95-5 et 95-6**, et elle seule. Relevé au code de la tête de `epic/95-tableau-de-bord` fusionnée avec `origin/main` (`5876f60d3`), le 2026-12-08. Issues relevées en lecture seule : `gh issue list --state all`, recherche par numéro de story, `Epic 95` et les numéros des issues de l'epic ; `gh issue view` de chacune.

| # | Dette | Origine | Preuve au code | Encore vrai ? | Coût / risque | Recommandation |
|---|---|---|---|---|---|---|
| D1 | Le refus de modification d'une facture validée dit « elle ne se modifie plus », le dialogue dit « ne se modifie qu'après dévalidation, si rien ne la retient » (#1955) | 95-2 (angle mort écrit, issue ouverte par la story) | `frontend/src/routes/(app)/invoices/[id]/edit/+page.svelte:68` (repli) ; `invoice-edit-not-draft-validated` : `fr-CH/messages.ftl:678`, `de-CH:684`, `it-CH:684`, `en-CH:684` ; test `invoice-edit-page.test.ts:56` (`/ne se modifie plus/`) | Oui, relu aujourd'hui | Quatre textes, un repli, un test, une phrase de manuel ; aucune règle changée, aucune migration, aucune API ; deux modules (`kesh-i18n`, frontend) ; risque nul sur les comptes | **Corriger ici** (texte seul, périmètre de la 95-2, aucune décision de produit) |
| D2 | Le bouton *Dévalider* reste rouge et en vue (#1954, menu « Plus ») | 95-2 (angle mort écrit, issue ouverte) | page `invoices/[id]/+page.svelte` (bouton `invoice-unvalidate-*`), inchangée | Oui | Décision d'interface non prise, quatre langues, captures, manuel | **Issue déjà ouverte (#1954)**, pas ici : ce n'est pas une promesse fausse mais une demande d'audit ; aucune nouvelle issue |
| D3 | Soldes des comptes bancaires : espace comme séparateur de milliers, apostrophe ailleurs (#1953) | vue sur les captures de la 95-5, mais **défaut plus ancien**, non né de l'epic | `frontend/src/lib/features/bank-accounts/format.ts` (`formatChfBalance`, `Intl.NumberFormat('fr-CH')`), appelée par `BankAccountsCard.svelte:48,68,84,110`, `closing-checks-labels.ts:122`, `FiscalYearChecks.svelte:100`, `RevaluationPanel.svelte:236`, `bank-accounts/+page.svelte:539,2109` | Oui | Quatre écrans, tests et manuel qui citent la forme avec espace, lié à #1031 (même fonction) ; changement de format visible partout | **Pas ici** (issue #1953 déjà ouverte, milestone v0.26.0, P4) : à l'epic de nettoyage ou à une story de correction |
| D4 | `generate` (sans paramètre) de `kesh-report::homepage_summary` n'est plus appelée par le code de production, seulement par `homepage_summary_e2e.rs:958` | 95-5 (choix écrit : « `generate` est conservée ») | `crates/kesh-report/src/homepage_summary.rs:252` ; aucun appel dans `crates/kesh-api/src` | Oui | Fonction publique d'un crate, documentée ; la retirer change un test, sans gain pour l'utilisateur | **Rien** : API publique du crate, choix déclaré, aucun défaut visible |
| D5 | Angles morts écrits des quatre fiches : tous les exercices à venir (95-5), échec d'un changement d'exercice sans « Réessayer » (95-5), changement de jour à minuit (95-5), relevé sans soldes ni lignes, relevé déjà saisi à 0 et 0, un solde seul refusé (95-1), clavier sans mise en évidence, lecteur d'écran, échelles propres, fenêtres 1024-1439 px (95-6), facture remise à la main (95-2) | 95-1, 95-2, 95-5, 95-6 | Fiches, rubriques *Angles morts assumés* ; manuel `tableau-de-bord.tex`, `import-bancaire.tex` | Oui, tous déclarés | Aucun ne fausse comptes ni données (décision de Guy du 2026-12-04, *Les cas rares s'écrivent*) | **Rien** : déjà écrits, au manuel là où l'utilisateur les rencontre. Deux restes de la 95-6 s'y ajoutent, classés **rien** : le titre racine de l'anneau (`<title id="homepage-pie-title">`, `ExpensePieCard.svelte:103`), que la 95-6 a laissé hors périmètre en retirant celui des autres graphiques (l'anneau garde le sien, `axe` reste vert), sans effet sur les comptes ni les données ; et la graphie « Geschäftsjahrs » de `error-fiscal-year-name-too-long` (`de-CH/messages.ftl:1292`), génitif correct, là où la 95-6 écrit « Geschäftsjahres » : variante orthographique, cosmétique P4, aucun refus ni donnée touchés |
| D6 | Tests : rouge de l'écran de la 95-5 attesté par le journal seulement ; rouge E2E serveur de la 95-1 non joué ; entrée G13 de la 95-2 jamais rouge | 95-1, 95-2, 95-5 | Dev Agent Record de chacune | Oui, mais couverts par leur gate vert | Rejouer un rouge sur un commit passé n'a pas de sens ; les tests existent et sont verts | **Rien** : historique déclaré, non réparable |
| D7 | Choix de l'orchestrateur non confirmés par Guy (Q3 du fichier d'epic) ; écart de ligne de base du résumé annuel à juger sur capture (95-6) | 95-5, 95-6, 95-2 | fichier d'epic § *Choix de l'orchestrateur* ; 95-6 *Completion Notes* | Oui | Décisions, non dette de code | **Hors solde** : question à Guy, reprise au rapport de la story |
| D8 | Jeton de version provisoire « depuis la v0.26.0 » (`docs/api-external.md`, 95-1 et 95-5) à confirmer au tag | 95-1, 95-5 | `docs/api-external.md` (paramètres de `homepage-summary`, `POST /bank-imports/manual`) | Oui, attendu | Contrôle de release, pas de code | **Hors solde** : à la PR de release (`prepare-release.sh`, audit des docs) |

**Issues nées de l'epic, recomptées au 2026-12-08** : #1953 (bug, P4, vue sur les captures de la 95-5, défaut plus ancien), #1954 (enhancement, P4, de la 95-2), #1955 (enhancement, P4, de la 95-2). Aucune autre issue ne cite les stories 95-1, 95-2, 95-5 ou 95-6 (recherche `gh issue list --state all --search`, sans résultat hors les issues propres des stories : #1875, #1877, #1950, #1951, #1273, #1155). **Les LOW des passes de revue ont tous été corrigés dans leur story** (Change Log de chaque fiche) ; aucun n'a été reporté en issue ni en dette. Relevé de contrôle : `95-1` 0/0/0/0 (P2 ciblée), `95-2` 0/0/0/1 sans suite (marqueur R414, trou déjà dans `main`), `95-5` 0/0/0/0, `95-6` 0/0/0/1 corrigé.

**Conclusion** : il reste **un seul lot à solder** (D1). Le reste est déjà tracé (#1953, #1954), déclaré (angles morts) ou hors dette (décisions, contrôles de release).

## Décisions

- **D-a. Lot = D1 seulement** (#1955), texte seul. Lot confirmé comme suite de la décision de Guy du 2026-12-08 sur #1877 : la correction de #1955 se fait ici parce qu'elle est un LOW né de la 95-2, dans ses fichiers (`kesh-i18n`, page `invoices/[id]`, manuel), sans décision de produit (CLAUDE.md, § *Priorités des défauts*, « Un LOW se corrige dans la story »). #1954 et #1953 restent à leurs issues.
- **D-b. Texte du refus** (le refus dit la sortie, sans promettre qu'elle est toujours possible : même formule ouverte que le dialogue de la 95-2) :

  | Langue | `invoice-edit-not-draft-validated` |
  |---|---|
  | fr-CH | Cette facture est validée : elle ne se modifie qu'après dévalidation, si rien ne la retient. |
  | de-CH | Diese Rechnung ist validiert: Sie lässt sich erst ändern, nachdem ihre Freigabe aufgehoben wurde, sofern nichts sie zurückhält. |
  | it-CH | Questa fattura è convalidata: si modifica solo dopo l'annullamento della convalida, se nulla la trattiene. |
  | en-CH | This invoice is validated: it can only be edited after unvalidation, if nothing holds it back. |

  Les termes DE, IT et EN reprennent ceux du dialogue de la 95-2 (`invoice-validate-confirm-body`). Le texte proposé par #1955 (« dévalidez-la d'abord ») est écarté : il promet une sortie que la dévalidation refuse quand quelque chose retient la facture.
- **D-c. Sites jugés.**
  - **Non touchée** : `invoice-edit-not-draft-cancelled` (une facture annulée ne se modifie vraiment plus).
  - **Retirée** : `invoice-error-illegal-state` (fr-CH:749, de/it/en:753) est **morte** : `grep -rn "invoice-error-illegal-state" crates/*/src frontend/src` ne rend aucune lecture, et aucun accès dynamique par préfixe `invoice-error-` n'existe (le seul `error-illegal-state` du code, `errors.rs:7016`, est une autre clé). Son texte (« ne peut plus être modifiée ») serait en outre faux pour une facture validée. Retrait des quatre catalogues, comme la 95-2 l'a fait pour `invoice-validate-success-body`. `sitesTotal` de `i18n-keys.test.ts` reste à **4290**, à confirmer par la garde qui le recompte.
  - **Réécrite** (revue P1, décision de l'orchestrateur du 2026-12-08) : `invoice-pdf-error-charset-invoice-number` (fr-CH:1091, de/it/en:1022 ; repli `invoice_pdf_service.rs:868`) disait « Une facture validée ne se corrige pas », ce qui se lit comme l'immutabilité que la dévalidation défait. Elle dit désormais « Le numéro d'une facture validée ne se corrige pas… » (de, it, en au même sens), texte seul. Ses motifs restent au grep de l'AC6.
- **D-d. Modules de production : deux** (`kesh-i18n`, frontend `invoices/[id]/edit`), sous la borne de cinq.

## Critères d'acceptation

1. **AC1** `invoice-edit-not-draft-validated` porte, dans les quatre catalogues, le texte de D-b ; le repli Svelte (`invoices/[id]/edit/+page.svelte:68`) est égal au `fr-CH` mot pour mot ; la clé entre **obligatoirement** dans `REPLIS_A_SITE_UNIQUE` de `frontend/src/lib/shared/i18n-repli-divergent-actif.test.ts` : son repli n'a qu'un site d'appel, et la garde par clés à replis multiples ne la voit pas (en-tête de G13, `parTexte.size > 1`). La liste passe de 97 à **98**, commentaire de tête compris (« quatre-vingt-dix-sept » devient « quatre-vingt-dix-huit », et la parenthèse des recomptes ajoute « 98 à la Story 95-4, avec `invoice-edit-not-draft-validated` »), recomptée par `awk` sur la liste.

2. **AC2** Aucun texte de refus d'édition d'une facture client validée ne contredit plus le dialogue : ni « ne se modifie plus », ni `no longer be edited`, ni `nicht mehr geändert`, ni `non può più essere modificata` ne reste pour **une facture validée** (le cas *annulée* garde son texte : AC3). Une garde le teste dans les quatre catalogues, sur la seule clé `invoice-edit-not-draft-validated` (valeur lue, non le nom ; relevé non vide affirmé ; sonde positive : la garde rougit sur l'ancien texte tenu en constante). Elle étend `frontend/src/lib/shared/i18n-validation-facture-promesse.test.ts` : la valeur de `invoice-edit-not-draft-validated` doit aussi correspondre à `MOTIF_DEVALIDATION` de chaque langue (`dévalidation`, `Freigabe`, `annullamento della convalida`, `unvalidation`), et l'ancien texte de chaque langue ne doit pas y correspondre. Le retrait de `invoice-error-illegal-state` (D-c) est vérifié par la même garde : la clé est absente des quatre catalogues.
3. **AC3** `invoice-edit-not-draft-cancelled` est inchangée dans les quatre catalogues et dans son repli ; le test `invoice-edit-page.test.ts:56` est scindé : validée → texte de D-b (contient « dévalidation ») ; annulée → `/ne se modifie plus/`.
4. **AC4** Aucune route, aucun refus du serveur, aucune règle de dévalidation ne change : diff vide sur `crates/kesh-db/src` et `crates/kesh-api/src` (`git diff origin/epic/95-tableau-de-bord...HEAD --stat`), à **une exception, texte seul** (décision de l'orchestrateur du 2026-12-08, remédiation de la revue P1) : le repli de `invoice-pdf-error-charset-invoice-number` dans `crates/kesh-api/src/routes/invoice_pdf_service.rs`.
5. **AC5** **Manuel** (`docs/manual/fr/chapitres/utilisateur/facturation.tex`) : une phrase dit que l'écran *Modifier* d'une facture validée affiche le refus de D-b et renvoie à la dévalidation (section *Valider une facture* de la 95-2, tableau des refus R404-R413) ; le manuel ne dit nulle part « ne se modifie plus » pour une facture validée (placement : à la règle **R004** de `facturation.tex:30`, « Kesh refuse toute modification d'une facture validée », qui devient la phrase de la 95-4 en gardant son marqueur `% R004` ; grep du symptôme, PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` ; les PDF commités se régénèrent à la release, non commités ici).
6. **AC6** Grep du symptôme sur tout le dépôt (`ne se modifie plus`, `no longer be edited`, `nicht mehr geändert werden`, `non può più essere modificata`, `elle ne se modifie`), la valeur et non la formulation, **sonde positive d'abord** : chaque site restant est jugé et écrit au Dev Agent Record (restent attendus : facture annulée ; facture fournisseur `supplier-invoices-edit-not-draft-notice` ; produits archivés ; et, jugés un par un, les textes d'autres objets qui disent « ne peut plus être modifié » à bon droit : `de-CH:255` `accounts-edit-description`, `de-CH:511` `journal-entries-modify-blocked-fiscal-year-closed`, `de-CH:1253` `error-account-currency-locked`, `de-CH:4280` `accounts-currency-locked`, `de-CH:4438` `exchange-rates-kinds-next-closed`, `it-CH:508` `journal-entries-delete-blocked-reversed`). Les motifs comptent aussi `ne se corrige pas`, `cannot be corrected`, `nicht korrigieren`, `non si corregge`, qui ramènent `invoice-pdf-error-charset-invoice-number` (D-c, réécrite : « Le numéro d'une facture validée… »).
7. **AC7** **Preuve de solde** : au Dev Agent Record, le relevé D1 à D8 est repris, chaque ligne marquée *faite*, *déjà tracée* (n° d'issue) ou *rien* avec sa preuve ; `gh issue list --state open --search "95-"` et le Change Log des quatre fiches ne laissent aucune dette de l'epic sans traitement ni issue ; la story n'ouvre aucune issue de plus, sauf défaut réel trouvé en cours de route (une issue par problème, titre et preuve au Dev Agent Record).

## Tâches

**T1. Tests rouges d'abord** : la garde de l'AC2 (vue rouge sur l'ancien texte dans les quatre langues) ; le test scindé de l'AC3 (rouge sur « validée ») ; le journal du rouge dans `kesh-gate-logs/e95/95-4/` ; commit des tests avant les textes.

**T2. Textes** : D-b dans `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ; repli de la page ; retrait de `invoice-error-illegal-state` des quatre catalogues (D-c ; re-grep des lectures avant le retrait, sonde positive d'abord). `sitesTotal` de `i18n-keys.test.ts` : **reste 4290** (aucune clé neuve ; la garde le recompte).

**T3. Manuel** : AC5 ; relire le tableau R404-R413 contre le code (rien à changer attendu).

**T4. Recette visuelle** (captures hors dépôt, `kesh-gate-logs/e95/95-4/`, base de démonstration, thème clair, quatre langues) : l'écran *Modifier* d'une facture validée (le refus et son lien de retour), et celui d'une facture annulée, inchangé.

**T5. Relevé de solde** : AC7 ; recompter les décomptes cités depuis la source (issues, sitesTotal, listes) avec leur périmètre.

**T6. Notes de version** ; Dev Agent Record ; gate ciblé entre deux passes (`cargo fmt`, `clippy`, `nextest` sur `kesh-i18n` et `textes_coherents`, vitest, `check`, `lint-i18n-ownership`, `build`) ; **gate complet et E2E complet avant `done`**, ou, pour la voie rapide, sur la tête de la branche de release si Guy la déclenche.

## Notes de version (pour le CHANGELOG, v0.26.0)

- **Facturation** : le message affiché quand on ouvre la modification d'une facture déjà validée dit comment la modifier (après dévalidation, si rien ne la retient), au lieu d'affirmer qu'elle ne se modifie plus. Aucun changement de l'API ; aucune migration.

## Angles morts assumés (cas rares écrits, non codés)

- **Le texte n'est pas conditionné à la possibilité réelle de dévalider** : la formule ouverte (« si rien ne la retient ») dit la règle sans la tester, comme le dialogue ; le manuel liste les causes (R404 à R413).
- **Les dettes D2 à D8** du relevé ci-dessus sont laissées à leurs issues ou à leurs fiches.

## Fichiers touchés (prévus)

- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ; `frontend/src/routes/(app)/invoices/[id]/edit/+page.svelte` et `invoice-edit-page.test.ts` ; une garde dans `frontend/src/lib/shared/` (ou `crates/kesh-api/tests/textes_coherents.rs`, au choix du développement, comme la 95-2) ; `frontend/src/lib/shared/i18n-repli-divergent-actif.test.ts` ; `frontend/src/lib/shared/i18n-validation-facture-promesse.test.ts` (motifs par langue) ; `frontend/src/lib/shared/i18n-keys.test.ts` (relevé de `sitesTotal`) ; `frontend/tests/e2e/invoice-edit-guard.spec.ts:81` (la spec qui ouvre l'écran *Modifier* d'une facture validée : elle ne vérifie que la présence de `invoice-edit-not-draft`) : à compléter pour lire le texte (contient « dévalidation »), l'E2E complet portant la preuve.
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`.
- **Modules de production** : `kesh-i18n` et frontend (page `invoices/[id]/edit`) : **deux**.

## Questions au Project Lead

Aucune question ouverte : le lot et le texte de D-b sont confirmés comme suite de la décision de Guy du 2026-12-08 sur #1877 ; #1955 porte déjà le milestone v0.26.0 (relevé du 2026-12-08).

## Change Log

- 2026-12-08 — Fiche créée (`drafted`) : relevé de la dette de l'epic (huit lignes), lot réduit à D1 (#1955), plafond réglé par la réponse de Guy (pas de plafond, story petite) ; aucun code, aucune écriture sur GitHub.
- 2026-12-08 — **Validation P1 (Opus, tête `a5ce10d50`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 7 LOW ; remédiation.** V1-1 : `invoice-pdf-error-charset-invoice-number` inscrite en D-c comme site jugé et laissé, ses motifs ajoutés à l'AC6. V1-2 : `invoice-error-illegal-state` morte (grep relu : aucune lecture, aucun accès par préfixe), retrait des quatre catalogues décidé (D-c, AC2, T2), `sitesTotal` reste 4290. V1-3 : `REPLIS_A_SITE_UNIQUE` 97 vers 98 obligatoire (AC1), `MOTIF_DEVALIDATION` par langue exigé en AC2. V1-4 : l'angle mort sur l'utilisateur sans droit retiré (faux : la page affiche `invoice-edit-forbidden`, `+page.svelte:48`). V1-5 : deux restes de la 95-6 ajoutés en D5, classés *rien*. V1-6 : #1955 au milestone v0.26.0, questions périmées retirées (fiche et fichier d'epic). V1-7 : spec E2E `invoice-edit-guard.spec.ts:81` nommée, sites attendus de l'AC6 complétés, AC5 placé à R004 (`facturation.tex:30`). Tendance : première passe. Prochaine : passe ciblée P2 sur ce seul commit (`95-4-validation-prompt-p2-ciblee.md`, Sonnet ou Haiku).

- 2026-12-08 — **Validation P2 ciblée (Sonnet, sur `d26acb4b4`, remédiation de la P1) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW ; validation terminée.** Statut `ready-for-dev`, puis `in-progress` au démarrage du développement.
- 2026-12-08 — **Développement (Opus 5.5)** : tests rouges (garde 8 rouges, page 2 rouges), textes des quatre catalogues et repli, clé morte retirée, G13 98, spec E2E, manuel R004, captures, relevé de solde ; statut `review`. Ni gate complet ni E2E complet. Prochaine : revue de code P1 (Opus, `95-4-review-prompt-p1.md`).
- 2026-12-08 — **Revue P1 (Opus, tête `d6db3c69f`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW ; remédiation.** R1-1 : R035 renvoie à la dévalidation, puis à l'avoir si quelque chose retient la facture. R1-2 : R004 dit le refus de l'enregistrement quand la facture a été validée ailleurs (« Transition d'état interdite », `crates/kesh-db/src/repositories/invoices.rs:1277-1282`) : rechargez-la. R1-3 : « Chaque refus nomme son motif » excepte la première ligne (R404) et le conflit de version. R1-4 : `invoice-pdf-error-charset-invoice-number` réécrite dans les quatre catalogues et son repli (« Le numéro d'une facture validée ne se corrige pas… »), AC4, D-c et AC6 corrigés ; seule exception à l'AC4, texte seul. R1-5 : bandeau des six captures déclaré au Dev Agent Record. Décompte : 5 LOW traités, 0 écarté, 0 issue. Contrôles de la remédiation (gate ciblé, journaux `kesh-gate-logs/e95/95-4/`) : `cargo fmt --check` et `clippy -p kesh-i18n -p kesh-api` verts ; `kesh-api` lib 892, `textes_coherents` 44, `kesh-i18n` 43 passés ; Vitest `i18n` 22 fichiers, 281 tests passés ; `langage-clair.py` : 4 phrases au-dessus du seuil, toutes préexistantes (5 avant, la ligne 30 est coupée). Gate complet et E2E complet : à l'orchestrateur. Tendance : première passe. Prochaine : passe ciblée P2 sur ce seul commit (`95-4-review-prompt-p2-ciblee.md`, Sonnet).
- 2026-12-08 — **Revue P2 ciblée (Sonnet, sur la remédiation de la P1) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW ; revue terminée.**
- 2026-12-08 — **Story terminée.** Gate complet sur le serveur d'exécution, tête `e98c6e5ac`, qui contient tout l'epic : 7505 tests Rust passés, 0 échec ; 7110 tests Vitest ; E2E 671 passés, 23 ignorés, 7 échecs, tous de la KF-029 (#97), relus fichier par fichier. Ce gate vaut pour l'Epic 95, qui passe `ready-for-release`.

## Dev Agent Record

*Développement du 2026-12-08 (Opus 5.5), worktree `kesh-95-4`, partant de `d26acb4b4`.*

### Ce qui a été fait

- **T1 tests rouges** (commit `5edf1bfe0`) : garde étendue dans `i18n-validation-facture-promesse.test.ts` (valeur de `invoice-edit-not-draft-validated` contre `MOTIF_DEVALIDATION`, motif éprouvé contre l'ancien texte de chaque langue, clé `invoice-error-illegal-state` absente) ; `invoice-edit-page.test.ts` scindé (validée : `/dévalidation/` ; annulée : `/ne se modifie plus/`) plus une sonde. **Rouge prouvé sur l'ancien texte** : garde 8 rouges sur 28 (4 langues x 2), page 2 rouges sur 7 (`kesh-gate-logs/e95/95-4/rouge.txt`).
- **T2 textes** : D-b dans les quatre catalogues et le repli Svelte (égal au fr-CH) ; `invoice-error-illegal-state` retirée des quatre catalogues (re-grep avant retrait : aucune lecture ni accès par préfixe ; sonde positive : `invoice-error-total-zero` est bien relevée, `grep` des lectures `crates/*/src` et `frontend/src`) ; `invoice-edit-not-draft-validated` ajoutée à `REPLIS_A_SITE_UNIQUE` : **97 vers 98**, recompté par `awk` sur la liste (98), commentaire de tête et parenthèse des recomptes mis à jour. `sitesTotal` reste **4290** : `i18n-keys.test.ts` vert dans le vitest complet.
- **E2E** : `invoice-edit-guard.spec.ts` lit « dévalidation » et refuse « ne se modifie plus » sur la facture validée.
- **T3 manuel** : `facturation.tex`, règle R004, remplacée par la phrase de la 95-4 (renvoi `\ref{sec:suppression-facture}` = *Dévalider une facture*, tableau R404-R413 non modifié ; relu contre `invoices::unvalidate` (`invoices.rs:1647`) : refus d'état, de version et cinq `InvoiceNotUnvalidatable` répondent aux lignes R404 à R409, les gardes d'écriture aux R410 à R413 ; relecture de survol, non ligne à ligne). **`.tex` seulement, aucun PDF, manuel non compilé** : le grep du PDF aplati n'a pas été joué (PDF régénérés à la release).
- **T4 captures** (hors dépôt, `kesh-gate-logs/s95-4/modifier-{validee,annulee}-{fr,de,it,en}.png`, thème clair) : page buildée servie en statique, **API interceptée par Playwright, données inventées**, catalogues lus dans les `.ftl` du worktree (script `capture.mjs`). Textes lus sur les captures : validée = D-b dans les quatre langues ; annulée = ancien texte inchangé. Une base `kesh_95_4` a été créée pour la spec E2E, supprimée à la fin. **Déclaré (revue P1, R1-5)** : six captures sur huit montrent, au-dessus du texte, le bandeau « Base de données temporairement indisponible » : l'API est interceptée, et l'appel de santé n'a pas de réponse simulée. Le bandeau est étranger au texte recette ; les captures prouvent le texte de l'écran, non l'état de santé de l'application.
- **T6** : notes de version de la fiche inchangées ; gate ciblé ci-dessous.

### Grep du symptôme (AC6), site par site

Motifs : `ne se modifie plus`, `no longer be edited`, `nicht mehr geändert werden`, `non può più essere modificata`, `elle ne se modifie`, `ne se corrige pas`, `cannot be corrected`, `nicht korrigieren`, `non si corregge`, relevé sur tout le dépôt hors `node_modules`, `target`, `build`, `_bmad-output`. Sonde positive : le grep rend l'ancien texte dans les tests (sites ajoutés par cette story) et les catalogues. Sites restants, jugés :

- **facture annulée** : `invoice-edit-not-draft-cancelled` (fr-CH:679, de/it/en-CH:685) et son repli (`+page.svelte:67`) : vrai, inchangé (AC3) ;
- **facture fournisseur** `supplier-invoices-edit-not-draft-notice` (fr-CH:3474, en-CH:3437 ; repli `SupplierInvoiceForm.svelte:1373` ; manuel `factures-fournisseurs-et-paiements.tex:209`) : autre objet, hors périmètre ;
- **produit archivé** : `products/+page.svelte:364` (commentaire) et `carnet-d-adresses.tex:100,104` : autre objet ;
- **écriture** : `journal-entries-modify-blocked-fx-revaluation` et `reconciliation-failed-fx-revaluation` (« ne se modifie pas » : motif voisin), `journal-entries-delete-blocked-reversed` (fr-CH:502, it-CH:508), `lettrage-et-postes-ouverts.tex:180`, `api-external.md:1853`, `journal-entries-modify-blocked-fiscal-year-closed` (de-CH:511), `accounts-edit-description` (de-CH:255), `error-account-currency-locked` (de-CH:1252), `accounts-currency-locked` (de-CH:4279), `exchange-rates-kinds-next-closed` (de-CH:4437) : autres objets, vrais ; **les numéros de ligne de de-CH sont ceux relus aujourd'hui (la fiche citait 1253 et 4280 : décalage d'une ligne dû au retrait de `invoice-error-illegal-state`, qui précède dans le fichier)** ;
- **`invoice-pdf-error-charset-invoice-number`** (fr-CH:1091, de/it/en-CH:1022 ; repli `invoice_pdf_service.rs:868`) : réécrite (D-c, revue P1) : « Le numéro d'une facture validée ne se corrige pas », au lieu de « Une facture validée ne se corrige pas », que la dévalidation contredit ;
- **migrations, `post_restore.rs`, `migrations.sha384`, `CLAUDE.md`, `CHANGELOG.md:1218`, `invoice_settlements.rs:706`, premiers-pas, tests** : « une migration appliquée ne se modifie plus », « écriture lettrée figée » : sans rapport avec une facture client validée ;
- **tests de cette story** : citent l'ancien texte pour l'éprouver.

Aucune autre formulation de l'immutabilité d'une facture client validée (`ne peut plus être modifiée`, `can no longer be edited` hors annulée et fournisseur) ne subsiste dans le code, les catalogues, le manuel, le site ni le README (grep séparés, sonde positive rendue par le même motif sur les sites ci-dessus).

### Gate ciblé (rien d'autre n'a tourné ; gate complet et E2E complet à l'orchestrateur)

- `cargo fmt --all -- --check` : vert ; `cargo clippy -p kesh-i18n -p kesh-api --all-targets -- -D warnings` : vert.
- `cargo test -p kesh-i18n -p kesh-api --test textes_coherents --lib` : `kesh-api` lib 892 passés, `textes_coherents` 44 passés, `kesh-i18n` 43 passés, 0 échec (`kesh-gate-logs/e95/95-4/rust-tests.log`).
- `npm run test:unit` complet : 396 fichiers, 7110 tests, 0 échec (dont `i18n-keys` : `sitesTotal` 4290 ; `i18n-validation-facture-promesse`, G13 à 98 clés, `invoice-edit-page`).
- `npm run check` : 0 erreur, 30 avertissements (déjà présents, hors fichiers touchés) ; `npm run lint-i18n-ownership` : PASS ; `npm run build` : réussi (`kesh-gate-logs/e95/95-4/front-build.log`).
- **E2E `invoice-edit-guard.spec.ts`** : **1 passé, 0 échec** (spec jouée seule, backend de la branche sur la base `kesh_95_4`, port 3195, `kesh-gate-logs/s95-4/e2e.log`) ; backend arrêté par PID. La suite E2E complète n'a pas tourné. Les contrôles sans journal (gate complet, E2E complet) s'en remettent au gate complet de l'orchestrateur..

### AC4

`git diff d26acb4b4..HEAD --stat -- crates/kesh-db/src crates/kesh-api/src` : vide (le diff contre `origin/epic/95-tableau-de-bord` rend l'ensemble de ce qu'a apporté la fusion de `main`, donc n'a pas été utilisé).

### Relevé de solde (AC7)

| # | Dette | Statut | Preuve |
|---|---|---|---|
| D1 | refus d'édition « ne se modifie plus » (#1955) | **faite** | commits `5edf1bfe0` (rouge) et `448113d95` (textes, repli, retrait de la clé morte, G13, spec E2E, R004) ; tests verts ci-dessus |
| D2 | bouton *Dévalider* rouge et en vue | **déjà tracée** | #1954 ouverte (relu `gh issue list`, 2026-12-08) |
| D3 | séparateurs des soldes bancaires | **déjà tracée** | #1953 ouverte |
| D4 | `homepage_summary::generate` sans paramètre | **rien** | API publique du crate, choix déclaré, aucun défaut visible |
| D5 | angles morts écrits des quatre fiches, restes de la 95-6 | **rien** | déjà écrits dans leurs fiches et au manuel ; aucun ne fausse comptes ni données |
| D6 | rouges attestés par le journal seulement | **rien** | historique déclaré, non réparable |
| D7 | choix de l'orchestrateur non confirmés | **hors solde** | question à Guy, reprise au rapport |
| D8 | jeton de version provisoire `depuis la v0.26.0` | **hors solde** | contrôle de la PR de release |

Issues ouvertes, recomptées le 2026-12-08 (`gh issue list --state open --limit 1000`, toutes issues) : **831**. `gh issue list --state open --search "95-"` rend #1955, #1954, #1953 pour l'epic (les cinq autres résultats, #1742, #1210, #848, #1786, #76, ne sont pas de l'epic). #1955 est au milestone v0.26.0, ouverte jusqu'à la fusion. **Aucune issue ouverte par cette story.**

### Écarts à la fiche

- Captures prises sur une page buildée à API interceptée plutôt que sur une base de démonstration (donnée inventée, même texte des catalogues) ; la base `kesh_95_4` ne sert qu'à la spec E2E.
- La fiche cite `de-CH:1253` et `de-CH:4280` pour deux sites jugés ; après le retrait de `invoice-error-illegal-state`, ils sont aux lignes 1252 et 4279 (relu).
- **Push** : voir le rapport (un push a été refusé par le classifieur après les trois premiers).

### Prompt de revue

`95-4-review-prompt-p1.md` : passe complète P1, Opus, manuel nommé parmi les axes, axes exercés et non exercés exigés.

### File List

`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ; `frontend/src/routes/(app)/invoices/[id]/edit/+page.svelte` et `invoice-edit-page.test.ts` ; `frontend/src/lib/shared/i18n-validation-facture-promesse.test.ts`, `i18n-repli-divergent-actif.test.ts` ; `frontend/tests/e2e/invoice-edit-guard.spec.ts` ; `docs/manual/fr/chapitres/utilisateur/facturation.tex` ; la fiche, `sprint-status.yaml`, `95-4-review-prompt-p1.md`.
