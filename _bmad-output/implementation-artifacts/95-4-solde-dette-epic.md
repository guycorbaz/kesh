# Story 95-4-solde-dette-epic : solde de la dette de l'Epic 95 (le refus de modification d'une facture validée ne contredit plus le dialogue)

Status: drafted

*Fiche rédigée le 2026-12-08 (workflow `bmad-create-story`, sans développement). Worktree `kesh-95-4`, branche `story/95-4-solde-dette-epic` (partie de `epic/95-tableau-de-bord`, `origin/main` v0.25.1 fusionné). Fichier d'epic : `_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md`. Release visée : v0.26.0 (provisoire). Issue : **#1955** (P4, `enhancement`, aucun milestone au relevé du 2026-12-08, ouverte par la 95-2). **Plafond d'issues** (question Q1 de l'epic) : Guy a répondu le 2026-12-08 qu'il n'y a pas de plafond fixe, mais que la story reste petite, la release étant prévue le 18 décembre ; **une seule issue est retenue**. Cette story se ferme en dernier, après les 95-1, 95-2, 95-5 et 95-6 (toutes `done` dans `epic/95-tableau-de-bord`).*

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
| D5 | Angles morts écrits des quatre fiches : tous les exercices à venir (95-5), échec d'un changement d'exercice sans « Réessayer » (95-5), changement de jour à minuit (95-5), relevé sans soldes ni lignes, relevé déjà saisi à 0 et 0, un solde seul refusé (95-1), clavier sans mise en évidence, lecteur d'écran, échelles propres, fenêtres 1024-1439 px (95-6), facture remise à la main (95-2) | 95-1, 95-2, 95-5, 95-6 | Fiches, rubriques *Angles morts assumés* ; manuel `tableau-de-bord.tex`, `import-bancaire.tex` | Oui, tous déclarés | Aucun ne fausse comptes ni données (décision de Guy du 2026-12-04, *Les cas rares s'écrivent*) | **Rien** : déjà écrits, au manuel là où l'utilisateur les rencontre |
| D6 | Tests : rouge de l'écran de la 95-5 attesté par le journal seulement ; rouge E2E serveur de la 95-1 non joué ; entrée G13 de la 95-2 jamais rouge | 95-1, 95-2, 95-5 | Dev Agent Record de chacune | Oui, mais couverts par leur gate vert | Rejouer un rouge sur un commit passé n'a pas de sens ; les tests existent et sont verts | **Rien** : historique déclaré, non réparable |
| D7 | Choix de l'orchestrateur non confirmés par Guy (Q3 du fichier d'epic) ; écart de ligne de base du résumé annuel à juger sur capture (95-6) | 95-5, 95-6, 95-2 | fichier d'epic § *Choix de l'orchestrateur* ; 95-6 *Completion Notes* | Oui | Décisions, non dette de code | **Hors solde** : question à Guy, reprise au rapport de la story |
| D8 | Jeton de version provisoire « depuis la v0.26.0 » (`docs/api-external.md`, 95-1 et 95-5) à confirmer au tag | 95-1, 95-5 | `docs/api-external.md` (paramètres de `homepage-summary`, `POST /bank-imports/manual`) | Oui, attendu | Contrôle de release, pas de code | **Hors solde** : à la PR de release (`prepare-release.sh`, audit des docs) |

**Issues nées de l'epic, recomptées au 2026-12-08** : #1953 (bug, P4, vue sur les captures de la 95-5, défaut plus ancien), #1954 (enhancement, P4, de la 95-2), #1955 (enhancement, P4, de la 95-2). Aucune autre issue ne cite les stories 95-1, 95-2, 95-5 ou 95-6 (recherche `gh issue list --state all --search`, sans résultat hors les issues propres des stories : #1875, #1877, #1950, #1951, #1273, #1155). **Les LOW des passes de revue ont tous été corrigés dans leur story** (Change Log de chaque fiche) ; aucun n'a été reporté en issue ni en dette. Relevé de contrôle : `95-1` 0/0/0/0 (P2 ciblée), `95-2` 0/0/0/1 sans suite (marqueur R414, trou déjà dans `main`), `95-5` 0/0/0/0, `95-6` 0/0/0/1 corrigé.

**Conclusion** : il reste **un seul lot à solder** (D1). Le reste est déjà tracé (#1953, #1954), déclaré (angles morts) ou hors dette (décisions, contrôles de release).

## Décisions

- **D-a. Lot = D1 seulement** (#1955), texte seul. Choix de l'orchestrateur, soumis à Guy avec la fiche : la correction de #1955 se fait ici parce qu'elle est un LOW né de la 95-2, dans ses fichiers (`kesh-i18n`, page `invoices/[id]`, manuel), sans décision de produit (CLAUDE.md, § *Priorités des défauts*, « Un LOW se corrige dans la story »). #1954 et #1953 restent à leurs issues.
- **D-b. Texte du refus** (le refus dit la sortie, sans promettre qu'elle est toujours possible : même formule ouverte que le dialogue de la 95-2) :

  | Langue | `invoice-edit-not-draft-validated` |
  |---|---|
  | fr-CH | Cette facture est validée : elle ne se modifie qu'après dévalidation, si rien ne la retient. |
  | de-CH | Diese Rechnung ist validiert: Sie lässt sich erst ändern, nachdem ihre Freigabe aufgehoben wurde, sofern nichts sie zurückhält. |
  | it-CH | Questa fattura è convalidata: si modifica solo dopo l'annullamento della convalida, se nulla la trattiene. |
  | en-CH | This invoice is validated: it can only be edited after unvalidation, if nothing holds it back. |

  Les termes DE, IT et EN reprennent ceux du dialogue de la 95-2 (`invoice-validate-confirm-body`). Le texte proposé par #1955 (« dévalidez-la d'abord ») est écarté : il promet une sortie que la dévalidation refuse quand quelque chose retient la facture.
- **D-c. Ne sont pas touchés** : `invoice-edit-not-draft-cancelled` (une facture annulée ne se modifie vraiment plus) ; `invoice-error-illegal-state` (« ne peut plus être modifiée » : vrai tel quel, et le grep du relevé n'en trouve aucune lecture dans `frontend/src` ni `crates/*/src` : le développement le re-greppe avec l'accès dynamique par préfixe ; clé inutilisée = retrait des quatre catalogues comme la 95-2 l'a fait pour `invoice-validate-success-body`, sinon laissée).
- **D-d. Modules de production : deux** (`kesh-i18n`, frontend `invoices/[id]/edit`), sous la borne de cinq.

## Critères d'acceptation

1. **AC1** `invoice-edit-not-draft-validated` porte, dans les quatre catalogues, le texte de D-b ; le repli Svelte (`invoices/[id]/edit/+page.svelte:68`) est égal au `fr-CH` mot pour mot ; la clé entre dans `REPLIS_A_SITE_UNIQUE` de `frontend/src/lib/shared/i18n-repli-divergent-actif.test.ts` si la garde G13 le demande (recompter la liste par `awk`, ne pas supposer).
2. **AC2** Aucun texte de refus d'édition d'une facture client validée ne contredit plus le dialogue : ni « ne se modifie plus », ni `no longer be edited`, ni `nicht mehr geändert`, ni `non può più essere modificata` ne reste pour **une facture validée** (le cas *annulée* garde son texte : AC3). Une garde le teste dans les quatre catalogues, sur la seule clé `invoice-edit-not-draft-validated` (valeur lue, non le nom ; relevé non vide affirmé ; sonde positive : la garde rougit sur l'ancien texte tenu en constante).
3. **AC3** `invoice-edit-not-draft-cancelled` est inchangée dans les quatre catalogues et dans son repli ; le test `invoice-edit-page.test.ts:56` est scindé : validée → texte de D-b (contient « dévalidation ») ; annulée → `/ne se modifie plus/`.
4. **AC4** Aucune route, aucun refus du serveur, aucune règle de dévalidation ne change : diff vide sur `crates/kesh-db/src` et `crates/kesh-api/src` (`git diff origin/epic/95-tableau-de-bord...HEAD --stat`).
5. **AC5** **Manuel** (`docs/manual/fr/chapitres/utilisateur/facturation.tex`) : une phrase dit que l'écran *Modifier* d'une facture validée affiche le refus de D-b et renvoie à la dévalidation (section *Valider une facture* de la 95-2, tableau des refus R404-R413) ; le manuel ne dit nulle part « ne se modifie plus » pour une facture validée (grep du symptôme, PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` ; les PDF commités se régénèrent à la release, non commités ici).
6. **AC6** Grep du symptôme sur tout le dépôt (`ne se modifie plus`, `no longer be edited`, `nicht mehr geändert werden`, `non può più essere modificata`, `elle ne se modifie`), la valeur et non la formulation, **sonde positive d'abord** : chaque site restant est jugé et écrit au Dev Agent Record (restent attendus : facture annulée, facture fournisseur `supplier-invoices-edit-not-draft-notice`, produits archivés).
7. **AC7** **Preuve de solde** : au Dev Agent Record, le relevé D1 à D8 est repris, chaque ligne marquée *faite*, *déjà tracée* (n° d'issue) ou *rien* avec sa preuve ; `gh issue list --state open --search "95-"` et le Change Log des quatre fiches ne laissent aucune dette de l'epic sans traitement ni issue ; la story n'ouvre aucune issue de plus, sauf défaut réel trouvé en cours de route (une issue par problème, titre et preuve au Dev Agent Record).

## Tâches

**T1. Tests rouges d'abord** : la garde de l'AC2 (vue rouge sur l'ancien texte dans les quatre langues) ; le test scindé de l'AC3 (rouge sur « validée ») ; le journal du rouge dans `kesh-gate-logs/e95/95-4/` ; commit des tests avant les textes.

**T2. Textes** : D-b dans `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ; repli de la page ; re-grep de `invoice-error-illegal-state` (D-c) et décision écrite. `sitesTotal` de `i18n-keys.test.ts` : **recompté par la garde** (aucune clé neuve : doit rester 4290 ; si la clé inutilisée est retirée, il baisse, relever la valeur).

**T3. Manuel** : AC5 ; relire le tableau R404-R413 contre le code (rien à changer attendu).

**T4. Recette visuelle** (captures hors dépôt, `kesh-gate-logs/e95/95-4/`, base de démonstration, thème clair, quatre langues) : l'écran *Modifier* d'une facture validée (le refus et son lien de retour), et celui d'une facture annulée, inchangé.

**T5. Relevé de solde** : AC7 ; recompter les décomptes cités depuis la source (issues, sitesTotal, listes) avec leur périmètre.

**T6. Notes de version** ; Dev Agent Record ; gate ciblé entre deux passes (`cargo fmt`, `clippy`, `nextest` sur `kesh-i18n` et `textes_coherents`, vitest, `check`, `lint-i18n-ownership`, `build`) ; **gate complet et E2E complet avant `done`**, ou, pour la voie rapide, sur la tête de la branche de release si Guy la déclenche.

## Notes de version (pour le CHANGELOG, v0.26.0)

- **Facturation** : le message affiché quand on ouvre la modification d'une facture déjà validée dit comment la modifier (après dévalidation, si rien ne la retient), au lieu d'affirmer qu'elle ne se modifie plus. Aucun changement de l'API ; aucune migration.

## Angles morts assumés (cas rares écrits, non codés)

- **Le texte n'est pas conditionné à la possibilité réelle de dévalider** : la formule ouverte (« si rien ne la retient ») dit la règle sans la tester, comme le dialogue ; le manuel liste les causes (R404 à R413).
- **Un utilisateur sans droit de dévalider** (rôle) lit le même texte ; le bouton *Dévalider* ne s'affiche pas pour lui : même limite que le dialogue de la 95-2.
- **Les dettes D2 à D8** du relevé ci-dessus sont laissées à leurs issues ou à leurs fiches.

## Fichiers touchés (prévus)

- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ; `frontend/src/routes/(app)/invoices/[id]/edit/+page.svelte` et `invoice-edit-page.test.ts` ; une garde dans `frontend/src/lib/shared/` (ou `crates/kesh-api/tests/textes_coherents.rs`, au choix du développement, comme la 95-2) ; `frontend/src/lib/shared/i18n-repli-divergent-actif.test.ts` ; `frontend/tests/e2e/invoice-unvalidate.spec.ts` (ou la spec qui ouvre l'écran *Modifier*) si elle lit le texte.
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`.
- **Modules de production** : `kesh-i18n` et frontend (page `invoices/[id]/edit`) : **deux**.

## Questions au Project Lead

- **Q1.** Confirmer que #1955 se corrige ici (D-a) avec le texte de D-b ; et lui donner le milestone v0.26.0 (**décision du Project Lead** : l'issue n'en porte aucun ; #1954 non plus).
- **Q2.** Plus aucune question de plafond : réglée par la réponse de Guy du 2026-12-08.

## Change Log

- 2026-12-08 — Fiche créée (`drafted`) : relevé de la dette de l'epic (huit lignes), lot réduit à D1 (#1955), plafond réglé par la réponse de Guy (pas de plafond, story petite) ; aucun code, aucune écriture sur GitHub.

## Dev Agent Record

*(vide, à remplir par le développement)*
