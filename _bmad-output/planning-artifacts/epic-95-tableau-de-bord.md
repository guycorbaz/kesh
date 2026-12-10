# Epic 95 — Tableau de bord et corrections d'écran : graphiques d'abord, choix de l'exercice, total annuel, survol

*Créé le 2026-12-05 par la réduction de l'Epic 90 ; kickoff ouvert le 2026-12-07 (rédigé par l'agent d'orchestration, workflow `bmad-create-story`, sans développement).* Branche `epic/95-tableau-de-bord`, partie de `origin/main` (v0.25.0, puis la refonte du site `19a1a43ed`). Release visée : **v0.26.0** (milestone v0.26.0 : #1875, #1877, #1950, #1951, #1273 et #1155 le portent déjà, relevé en lecture le 2026-12-07), numéro **provisoire** jusqu'au tag. L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

**Aucune migration.** La release est `c` : l'API de la 95-5 n'est qu'un ajout (paramètres facultatifs `fiscalYearId` et `defaultFiscalYear=true`), sans changer aucune réponse existante.

## Stories

Règle « une issue de comportement par story » (§ *Cadence*). Deux stories portent **deux issues chacune**, sur décision de la demande de Guy du 2026-12-07 : les deux issues d'une même story touchent le même composant (l'accueil pour la 95-5, la carte `MonthlyBarsCard` pour la 95-6) et se valident ensemble. Si la validation d'une de ces deux fiches recycle ses défauts, elle se découpe aussitôt (95-5 : API puis écran ; 95-6 : total annuel puis survol).

| Story | Issue(s) | Priorité | Modules (production) | Fiche |
|---|---|---|---|---|
| 95-1-accueil-ecart-releve-manuel | #1875 | P2 | `kesh-core` (`bank_imports/manual.rs`), `kesh-api` (`routes/bank_statements_manual.rs`), `kesh-i18n`, `features/bank-import`, `features/fiscal-years` (textes de K3), manuel, guide de l'API ; `features/homepage` testé seulement | `95-1-accueil-ecart-releve-manuel.md` ; D1 et D2 tranchées (voie A : soldes facultatifs) |
| 95-2-validation-facture-immuable | #1877 | P2 | `kesh-i18n` (`invoice-validate-confirm-body`, `invoice-validate-success-body`), page `invoices/[id]` (repli), manuel | `95-2-validation-facture-immuable.md` ; D2 tranchée le 2026-12-08 |
| 95-4-solde-dette-epic | #1955 | P4 | dette des stories de l'epic ; **se ferme en dernier**, bien que numérotée avant les deux suivantes | `95-4-solde-dette-epic.md` (`drafted`) ; plafond réglé par Guy le 2026-12-08 ; lot : #1955 (milestone v0.26.0) (`kesh-i18n`, page `invoices/[id]/edit`, manuel) |
| 95-5-accueil-graphiques-et-exercice | #1950 (P3), #1951 (P3) | P3 | `kesh-report` (`homepage_summary`), `kesh-api` (`routes/reports.rs`, `services/rapports.rs`), `kesh-i18n`, `features/homepage` + page d'accueil, manuel, guide de l'API | `95-5-accueil-graphiques-et-exercice.md` |
| 95-6-graphique-mensuel-total-et-survol | #1273 (P4), #1155 (P4) | P4 | `features/homepage` (`MonthlyBarsCard`, `homepage-charts.ts`), `kesh-i18n`, manuel | `95-6-graphique-mensuel-total-et-survol.md`, **après la 95-5** |

La 95-3 (`article-taux-tva-inactif`, #1854) n'est plus de cet epic : elle est devenue la 89-7, story dédiée P1 (décision de Guy du 2026-12-05).

Cinq stories, solde comprise : sous la borne de huit à dix (§ *Numérotation des versions*), l'epic se termine dans la semaine. **Ordre** : la 95-5 d'abord (elle pose l'exercice affiché et l'ordre de la page), puis la 95-6 (qui lit l'exercice affiché) ; la 95-1 et la 95-2 sont indépendantes. L'état de chaque story se lit dans `sprint-status.yaml`.

## Lancement (synchro)

*Forme fixe du CLAUDE.md § Fusions et fichiers communs, objet « [Kesh synchro] Epic 95 : début » ; aucun courriel n'est écrit par cette fiche.*

- **Périmètre et issues** : #1875, #1877, #1950, #1951, #1273, #1155 (toutes au milestone v0.26.0).
- **Fichiers et modules touchés** :
  - 95-5 : `crates/kesh-report/src/homepage_summary.rs` ; `crates/kesh-api/src/routes/reports.rs` (`homepage_summary`), `crates/kesh-api/src/services/rapports.rs` (`synthese_accueil`) ; `frontend/src/routes/(app)/+page.svelte`, `frontend/src/lib/features/homepage/{HomepageCharts.svelte,homepage-summary.api.ts}` + un sélecteur neuf ; catalogues i18n ; `docs/api-external.md` ; manuel (chapitre *Tableau de bord*).
  - 95-6 : `frontend/src/lib/features/homepage/{MonthlyBarsCard.svelte,homepage-charts.ts}` ; catalogues i18n ; manuel (même chapitre).
  - 95-1 (voie A, D2) : `crates/kesh-core/src/bank_imports/manual.rs` ; `crates/kesh-api/src/routes/bank_statements_manual.rs` ; `frontend/src/lib/features/bank-import/{manual-statement.ts,ManualStatementForm.svelte,bank-import.types.ts,manual-statement-reason-label.ts}` ; `frontend/src/lib/features/fiscal-years/closing-checks-labels.ts` ; catalogues i18n ; manuel (*Import bancaire*, *Tableau de bord*, *Exercices comptables*, FAQ) ; `docs/api-external.md`. `features/homepage` : tests seulement.
  - 95-2 : catalogues i18n (`invoice-validate-*`), `frontend/src/routes/(app)/invoices/[id]/+page.svelte`, manuel (chapitre *Facturation*).
- **Migration** : aucune.
- **Contrat de l'API** : la 95-1 rend facultatifs `openingBalance` et `closingBalance` de `POST /bank-imports/manual`, rend `computedClosingBalance` nullable à l'aperçu et ajoute le motif `balances_incomplete` (ajouts, sans rupture) ; la 95-5 ajoute deux paramètres facultatifs, `fiscalYearId` et `defaultFiscalYear=true` (ajouts, sans rupture, exclusifs l'un de l'autre) ; la règle de l'exercice par défaut vit au serveur, à la date de Zurich, en un seul appel ; voir sa fiche.
- **Release visée** : v0.26.0, avec les epics prêts à la coupure (les Epics 91 et 96 visent la même release).
- **Dépendances** : ne dépend d'aucun autre epic ; ne bloque rien. La 95-6 dépend de la 95-5 (même carte, même page).
- **Recoupements de fichiers** (relevé sur le code de `main`, à refaire sur les branches poussées avant d'envoyer la synchro) :
  - **Epic 96** : la 96-4 touche la page `bank-accounts`, la 95-1 la tuile `BankAccountsCard` de l'accueil : fichiers distincts. Catalogues i18n et manuels : un bloc chacun.
  - **Epic 91** (menus, même release) : la 91-1 touche la mise en page `(app)/+layout.svelte`, pas `(app)/+page.svelte` ; à confirmer sur sa branche avant le développement de la 95-5, la page d'accueil changeant d'ordre.
  - **Epics 81 à 88 (TVA, contributeur)** : aucun fichier d'accueil dans leur liste, au relevé du 2026-12-07.
  - **Epic 77** (manuels) : le chapitre `tableau-de-bord.tex` est écrit par les 95-1, 95-5 et 95-6 : partir de `main` après la 77-0 (faite) ; le second arrivé résout.
- **Issues peu coûteuses des modules touchés** (§ *Cadence*) : aucune retenue au kickoff, pour qu'aucune ne soit traitée deux fois avec l'epic de nettoyage. **Question Q2.**
- **Story de solde** : 95-4, sans plafond fixe (décision de Guy du 2026-12-08, à la place de Q1), mais petite, la release étant prévue le 18 décembre ; relevé de la dette et lot dans sa fiche : une seule issue, #1955.

## Décisions prises

- **Décisions de Guy du 2026-12-07** (issues #1950 et #1951), reprises par la fiche 95-5 : les graphiques avant les trois tuiles, sur écran étroit aussi ; une seule liste d'exercices, au-dessus des deux graphiques, qui propose tous les exercices, clos compris ; par défaut l'exercice en cours, choix non mémorisé d'une ouverture à l'autre ; **si l'exercice en cours n'est pas encore créé, l'exercice précédent s'affiche** ; les trois tuiles ne dépendent pas du choix.
- **Décisions de Guy du 2026-11-18** (issue #1273), reprises par la fiche 95-6 : totaux de l'exercice affiché ; échelle propre au résumé, trait de séparation, montant au-dessus de chaque colonne ; seulement les deux montants ; sous le graphique sur écran étroit.
- **Réduction de l'Epic 90 du 2026-12-05** (Guy) : les stories 90-2, 90-4 et 90-5 sortent vers cet epic ; la 90-5 est devenue la 89-7.

## Décisions de Guy du 2026-12-07 sur les stories sorties de l'Epic 90

- **D1 (95-1, #1875)** : ne plus afficher d'écart quand le relevé a été saisi à la main sans ses soldes. **Constat de la fiche** : la saisie manuelle exige les deux soldes ; le relevé « sans soldes » de l'issue est un relevé saisi à 0 et 0, que Kesh ne distingue pas d'un vrai zéro. **D2 de la fiche 95-1 (Guy, 2026-12-08, réponse à la Q1 de la fiche) : voie A**, soldes facultatifs, les deux ou aucun.
- **D2 (95-2, #1877), décision de Guy du 2026-12-08** (elle remplace celle du 2026-12-07, dont la phrase, inexacte au code, ne nommait que le règlement et le rappel) : le dialogue de validation dit « Une fois validée, la facture ne se modifie qu'après dévalidation, si rien ne la retient (règlement, rappel, avoir, envoi, clôture…). » Formule ouverte ; la fiche inventorie les autres sites de la promesse « immuable ».

## Choix de l'orchestrateur du 2026-12-07 (soumis à Guy, non décidés par lui)

- **95-5** : l'exercice qui couvre le jour s'affiche clos ou non ; défaut en deux étapes (couvrant, sinon dernier terminé, sinon message) ; le cas « tous les exercices à venir » n'est pas codé (message vrai, liste active, une phrase au manuel) ; pas de ligne d'explication ; API en ajout seul, en un seul appel : paramètre `defaultFiscalYear=true`, règle de défaut au serveur (Zurich), liste d'exercices pour choisir seulement.
- **95-6** : « colonne » = une barre (montant et mise en évidence de la barre) ; le toucher ne change pas ; pas de mise en évidence au clavier (le tableau « Détail par mois » porte les montants ; angle mort assumé) ; pas de pied de tableau « Total de l'exercice ».

## Choix de l'orchestrateur du 2026-12-08 (fiche 95-2, non posés à Guy)

- **95-2** : la clé inutilisée `invoice-validate-success-body` est retirée des quatre catalogues (sauf garde découverte au développement) ; le refus de modification « Cette facture est validée : elle ne se modifie plus. » n'est pas touché ; seule la première partie du dialogue change, « Elle recevra un numéro définitif et générera une écriture comptable. Continuer ? » reste.

## Questions au Project Lead

- **Q1 (tranchée).** Plafond d'issues de la story de solde 95-4 : **décision de Guy du 2026-12-08**, pas de plafond fixe, la story reste petite (release prévue le 18 décembre). La fiche retient une issue (#1955).
- **Q2.** Faut-il adjoindre à l'epic des issues P3 ou P4 sans risque des modules touchés, ou les laisser toutes à l'epic de nettoyage ? Aucune n'est retenue.
- **Q3.** Les choix de l'orchestrateur ci-dessus (2026-12-07 et 2026-12-08) sont à confirmer par Guy avec les fiches ; aucune question propre ne reste ouverte dans les fiches 95-2, 95-5 et 95-6.

## Change Log

- 2026-12-07 — Fichier d'epic créé au kickoff ; fiches 95-5 et 95-6 rédigées (`drafted`) ; 95-1 et 95-2 en attente de D1 et D2 ; aucun code, aucune écriture sur GitHub.
- 2026-12-07 — Fiches 95-1 et 95-2 rédigées (`drafted`) après les décisions D1 et D2 de Guy ; constats : D1 ne s'applique pas telle quelle, la phrase de D2 est inexacte ; modules : 95-1 quatre (selon A), 95-2 deux.
- 2026-12-07 — Fiches 95-5 et 95-6 révisées sur les choix de l'orchestrateur (soumis à Guy) : API en ajout seul sans champ serveur, cas « tous à venir » non codé, ligne d'explication, double toucher et pied de tableau retirés ; modules inchangés (95-5 : quatre, 95-6 : deux).
- 2026-12-07 — Validation P1 des fiches 95-5 (0/0/3/7) et 95-6 (0/0/2/6), Opus 5.5 : remédiées (voir leurs Change Log) ; 95-5 passe à la forme à un seul appel, 95-6 à une disposition à deux tiers et un tiers dès 1440 px et à la zone de survol en demi-mois.
- 2026-12-08 — Réponse de Guy à la question de la 95-2 : D2 remplacée (« … si rien ne la retient (règlement, rappel, avoir, envoi, clôture…) ») ; fiche 95-2 révisée (`drafted`, validation P1 à lancer, prompt versionné) ; choix de l'orchestrateur sur la clé inutilisée, le refus de modification et le reste du dialogue ; module : 95-2 deux, inchangé.
- 2026-12-08 (soir) — Validation P1 de la fiche 95-2 (Opus, 0/0/1/9) remédiée en un lot ; V1-8 (bouton *Dévalider* dans un menu « Plus », refus de modification) reste hors périmètre, deux issues proposées dans la fiche (§ *Suites proposées*), rien d'ouvert ; passe ciblée (Sonnet) à lancer.
- 2026-12-08 (soir) — Validation P1 de la fiche 95-1 (Opus 5.5, 0/0/2/8) remédiée en un lot (Sonnet 5.5) ; périmètre de la 95-1 aligné sur la voie A (cinq modules de production, borne tenue ; doute sur deux commentaires de `kesh-db`, voir la fiche) ; contrat de l'API : ajouts seulement ; passe ciblée (Haiku) à lancer.
- 2026-12-08 — Fiche 95-4 (solde) rédigée (`drafted`) : huit lignes de dette relevées, lot réduit à #1955 (texte du refus de modification d'une facture validée, deux modules) ; #1953 et #1954 restent à leurs issues ; Q1 tranchée par Guy (pas de plafond fixe, story petite) ; validation P1 à lancer.
- 2026-12-08 — Validation P1 de la fiche 95-4 (Opus, 0/0/0/7) : remédiation ; #1955 au milestone v0.26.0, Q4 retirée ; passe ciblée P2 à lancer.
