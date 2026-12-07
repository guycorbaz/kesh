# Epic 95 — Tableau de bord et corrections d'écran : graphiques d'abord, choix de l'exercice, total annuel, survol

*Créé le 2026-12-05 par la réduction de l'Epic 90 ; kickoff ouvert le 2026-12-07 (rédigé par l'agent d'orchestration, workflow `bmad-create-story`, sans développement).* Branche `epic/95-tableau-de-bord`, partie de `origin/main` (v0.25.0, puis la refonte du site `19a1a43ed`). Release visée : **v0.26.0** (milestone v0.26.0 : #1875, #1877, #1950, #1951, #1273 et #1155 le portent déjà, relevé en lecture le 2026-12-07), numéro **provisoire** jusqu'au tag. L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

**Aucune migration.** La release est `c` si l'API garde la forme additive de la 95-5 (§ *Contrat de l'API* de sa fiche) ; elle devient `b`, avec ⚠️ en tête des notes, si Guy retient la variante qui change la réponse par défaut (question Q4 de la 95-5).

## Stories

Règle « une issue de comportement par story » (§ *Cadence*). Deux stories portent **deux issues chacune**, sur décision de la demande de Guy du 2026-12-07 : les deux issues d'une même story touchent le même composant (l'accueil pour la 95-5, la carte `MonthlyBarsCard` pour la 95-6) et se valident ensemble. Si la validation d'une de ces deux fiches recycle ses défauts, elle se découpe aussitôt (95-5 : API puis écran ; 95-6 : total annuel puis survol).

| Story | Issue(s) | Priorité | Modules (production) | Fiche |
|---|---|---|---|---|
| 95-1-accueil-ecart-releve-manuel | #1875 | P2 | `features/homepage` (`statementGap`, `BankAccountsCard`), au besoin `kesh-api`/`kesh-db` (données du relevé), `kesh-i18n`, manuel | à écrire ; **D1 ouverte** |
| 95-2-validation-facture-immuable | #1877 | P2 | `kesh-i18n` (`invoice-validate-confirm-body`, `invoice-validate-success-body`), page `invoices/[id]` (repli), manuel | à écrire ; **D2 ouverte** |
| 95-4-solde-dette-epic | — | — | dette des stories de l'epic ; **se ferme en dernier**, bien que numérotée avant les deux suivantes | plafond à fixer par le Project Lead (Q1) |
| 95-5-accueil-graphiques-et-exercice | #1950 (P3), #1951 (P3) | P3 | `kesh-report` (`homepage_summary`), `kesh-api` (`routes/reports.rs`, `services/rapports.rs`), `kesh-i18n`, `features/homepage` + page d'accueil, manuel, guide de l'API | `95-5-accueil-graphiques-et-exercice.md`, `drafted` |
| 95-6-graphique-mensuel-total-et-survol | #1273 (P4), #1155 (P4) | P4 | `features/homepage` (`MonthlyBarsCard`, `homepage-charts.ts`), `kesh-i18n`, manuel | `95-6-graphique-mensuel-total-et-survol.md`, `drafted`, **après la 95-5** |

La 95-3 (`article-taux-tva-inactif`, #1854) n'est plus de cet epic : elle est devenue la 89-7, story dédiée P1 (décision de Guy du 2026-12-05).

Cinq stories, solde comprise : sous la borne de huit à dix (§ *Numérotation des versions*), l'epic se termine dans la semaine. **Ordre** : la 95-5 d'abord (elle pose l'exercice affiché et l'ordre de la page), puis la 95-6 (qui lit l'exercice affiché) ; les 95-1 et 95-2 sont indépendantes, mais attendent chacune la réponse de Guy à sa décision (D1, D2) : le travail passe aux 95-5 et 95-6 pendant l'attente (§ *Communication*), sans trancher à la place de Guy.

## Lancement (synchro)

*Forme fixe du CLAUDE.md § Fusions et fichiers communs, objet « [Kesh synchro] Epic 95 : début » ; aucun courriel n'est écrit par cette fiche.*

- **Périmètre et issues** : #1875, #1877, #1950, #1951, #1273, #1155 (toutes au milestone v0.26.0).
- **Fichiers et modules touchés** :
  - 95-5 : `crates/kesh-report/src/homepage_summary.rs` ; `crates/kesh-api/src/routes/reports.rs` (`homepage_summary`), `crates/kesh-api/src/services/rapports.rs` (`synthese_accueil`) ; `frontend/src/routes/(app)/+page.svelte`, `frontend/src/lib/features/homepage/{HomepageCharts.svelte,homepage-summary.api.ts}` + un sélecteur neuf ; catalogues i18n ; `docs/api-external.md` ; manuel (chapitre *Tableau de bord*).
  - 95-6 : `frontend/src/lib/features/homepage/{MonthlyBarsCard.svelte,homepage-charts.ts}` ; catalogues i18n ; manuel (même chapitre).
  - 95-1 : `frontend/src/lib/features/homepage/{homepage.ts,BankAccountsCard.svelte}`, manuel (sections *Solde comptable, relevé et écart*).
  - 95-2 : catalogues i18n (`invoice-validate-*`), `frontend/src/routes/(app)/invoices/[id]/+page.svelte`, manuel (chapitre *Facturation*).
- **Migration** : aucune.
- **Contrat de l'API** : la 95-5 ajoute un paramètre facultatif et un champ ; voir sa fiche (Q4 pour la variante qui rompt).
- **Release visée** : v0.26.0, avec les epics prêts à la coupure (les Epics 91 et 96 visent la même release).
- **Dépendances** : ne dépend d'aucun autre epic ; ne bloque rien. La 95-6 dépend de la 95-5 (même carte, même page).
- **Recoupements de fichiers** (relevé sur le code de `main`, à refaire sur les branches poussées avant d'envoyer la synchro) :
  - **Epic 96** : la 96-4 touche la page `bank-accounts`, la 95-1 la tuile `BankAccountsCard` de l'accueil : fichiers distincts. Catalogues i18n et manuels : un bloc chacun.
  - **Epic 91** (menus, même release) : la 91-1 touche la mise en page `(app)/+layout.svelte`, pas `(app)/+page.svelte` ; à confirmer sur sa branche avant le développement de la 95-5, la page d'accueil changeant d'ordre.
  - **Epics 81 à 88 (TVA, contributeur)** : aucun fichier d'accueil dans leur liste, au relevé du 2026-12-07.
  - **Epic 77** (manuels) : le chapitre `tableau-de-bord.tex` est écrit par les 95-1, 95-5 et 95-6 : partir de `main` après la 77-0 (faite) ; le second arrivé résout.
- **Issues peu coûteuses des modules touchés** (§ *Cadence*) : aucune retenue au kickoff, pour qu'aucune ne soit traitée deux fois avec l'epic de nettoyage. **Question Q2.**
- **Story de solde** : 95-4, plafond d'issues fixé par le Project Lead (Q1).

## Décisions prises

- **Décisions de Guy du 2026-12-07** (issues #1950 et #1951), reprises par la fiche 95-5 : les graphiques avant les trois tuiles, sur écran étroit aussi ; une seule liste d'exercices, au-dessus des deux graphiques, qui propose tous les exercices, clos compris ; par défaut l'exercice en cours, choix non mémorisé d'une ouverture à l'autre ; **si l'exercice en cours n'est pas encore créé, l'exercice précédent s'affiche** ; les trois tuiles ne dépendent pas du choix.
- **Décisions de Guy du 2026-11-18** (issue #1273), reprises par la fiche 95-6 : totaux de l'exercice affiché ; échelle propre au résumé, trait de séparation, montant au-dessus de chaque colonne ; seulement les deux montants ; sous le graphique sur écran étroit.
- **Réduction de l'Epic 90 du 2026-12-05** (Guy) : les stories 90-2, 90-4 et 90-5 sortent vers cet epic ; la 90-5 est devenue la 89-7.

## Décisions ouvertes (attendent Guy)

- **D1 (95-1, #1875)** : ne plus calculer d'écart contre un relevé saisi sans soldes (règle proposée par l'audit, C6), ou afficher autre chose qu'un écart rouge (par exemple une phrase qui dit quoi faire, avec un lien vers le relevé). Tant qu'elle n'est pas tranchée, la fiche 95-1 ne s'écrit pas.
- **D2 (95-2, #1877)** : le mot qui remplace « immuable » dans le dialogue de validation d'une facture. Proposition de l'audit : « validée ; elle se modifie seulement après dévalidation, tant qu'aucun règlement ni rappel ne la retient », à aligner sur le glossaire de l'Epic 77. Tant qu'elle n'est pas tranchée, la fiche 95-2 ne s'écrit pas.

## Questions au Project Lead

- **Q1.** Plafond d'issues de la story de solde 95-4 (décision de Guy du 2026-11-14 : fixé au kickoff).
- **Q2.** Faut-il adjoindre à l'epic des issues P3 ou P4 sans risque des modules touchés, ou les laisser toutes à l'epic de nettoyage ? Aucune n'est retenue.
- **Q3.** Les questions propres aux fiches (Q1 à Q4 de la 95-5, Q1 et Q2 de la 95-6) sont écrites dans les fiches, en termes simples ; aucune n'a été posée à Guy ailleurs.

## Change Log

- 2026-12-07 — Fichier d'epic créé au kickoff ; fiches 95-5 et 95-6 rédigées (`drafted`) ; 95-1 et 95-2 en attente de D1 et D2 ; aucun code, aucune écriture sur GitHub.
