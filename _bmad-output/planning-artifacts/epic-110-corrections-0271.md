# Epic 110 — Corrections de la 0.27.1, seconde part

*Kickoff rédigé le 2026-12-19 (Opus 5.5), planification seulement : ni branche, ni fiche, ni `sprint-status.yaml`.* Branche : `epic/110-corrections-0271`, partie de la tête de `epic/108-corrections-0271` (décision de Guy du 2026-12-19, Q1). Release visée : **v0.27.1** (numéro provisoire jusqu'au tag), avec l'Epic 108 (`ready-for-release`, branche `epic/108-corrections-0271`, pas encore dans `main`). L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

**Sans migration.** Contrat de l'API : la 110-2 (#431) corrige un comportement contraire au contrat documenté (attribution d'une action à la clé d'API) : ⚠️ en tête des notes de version **si le guide de l'API le promet déjà** (à lire à la fiche), sans `b` puisqu'aucune migration ni rupture n'est en cause ; à trancher à la fiche avec la règle « Versions de l'API ». La 110-6 (#935) garde le contrat (champ facultatif honoré).

## Origine

Guy a placé au milestone v0.27.1 les issues que cette release doit traiter. L'Epic 108 en traite une partie (#293, #936, #1820, #1929, #2108 à #2116). Le reste du milestone, trié ici, fait l'Epic 110. Guy est absent jusqu'au 2026-12-20 au soir et a demandé que la station ne reste pas sans travail : les stories sans question ouverte peuvent partir dès le kickoff ; celles qu'une question retient attendent sa réponse.

Trois stories existent déjà, reportées en v0.27.1 par décision de Guy : **101-5** (#1964), **101-6** (#431) — 2026-12-14, elles attendaient l'entrée de la PR #1997 dans `main`, faite le 2026-12-18 — et **96-2** (#1850, fiche `drafted`, attendait l'Epic 82, entré le 2026-12-18). Elles deviennent ici des stories 110-N. La **101-7** (solde de l'Epic 101, #1989 et #1966) est reprise dans la 110-9 et la 110-10.

Décompte au kickoff (2026-12-19, `gh issue list`) : **889** issues ouvertes, dont **316** bugs (`bug` ou `known-failure`) et **2** P1 (#936, traitée par la 108-1 ; #2167, traitée par Beat). Objectif de l'epic : **sept bugs de moins** (#1964, #431, #1450, #1850, #465, #935, #1013), plus ceux des lots sans risque qui portent `bug`. Un objectif, non une barrière.

## Stories et issues

Ordre : priorité (P2, puis P3, puis P4), puis l'usage réel du Project Lead (sauvegardes, clé d'API, comptes analytiques), puis l'ancienneté.

| Story | Reprend | Issues | Priorité | Modules (production) |
|---|---|---|---|---|
| **110-1-audit-restauration-sans-doublon** | 101-5 | **#1964** | P2 (piste de contrôle trompeuse ; usage réel : restauration) | `kesh-db` (`backup.rs`), `kesh-api` (`routes/admin.rs`, détail `audit_entries_already_present` de `admin.full_import`, recoupe la 110-2) ; manuel d'administration `sauvegarde-et-restauration.tex`. **Décision de Guy du 2026-12-10 (Q4 de l'Epic 101)** : une entrée de `audit_log` strictement identique (toutes colonnes hors `id`) n'est pas réinsérée |
| **110-2-acteur-cle-api-journal** | 101-6 | **#431** | P2 (action d'une clé d'API journalisée au nom de son créateur ; usage réel : clé d'API REST) | `kesh-db` (`entities/audit_log.rs`, dépôts de `repositories/` : 53 mentions `AConvertir` dans `crates/kesh-api/tests/audit_acteur_garde.rs`, 20 dépôts cités, à recompter à la fiche), `kesh-api` (`routes/*`, garde `audit_acteur_garde.rs`, `audit_label_registry.rs`) ; manuel `tracabilite-journal-d-audit.tex` ; `docs/api-external.md`. **Décision de Guy du 2026-12-10 (Q2 de l'Epic 101)** : pas de scission, « fais tout d'un coup », sites des Epics 81 à 88 compris ; section « Dérogation règle de splitting » à la fiche |
| **110-3-trace-par-ecriture-reimputee** | — | **#1450** | P2 (piste de contrôle incomplète ; usage réel : comptes analytiques) | `kesh-db` (`repositories/project_reassignment.rs:802`, une seule trace `invoice.project_reassigned`) ; écran *Historique* d'une écriture si le libellé neuf doit s'y lire ; manuel. Décision de Guy du 2026-11-20 : **une trace par écriture modifiée** ; reste à trancher à la fiche : en plus de celle de la facture ou à sa place (recommandation : en plus) |
| **110-4-versement-prestataire-ecrit-deux-fois** | 96-2 | **#1850** ; intégrée : **#2175** (P3, même fichier) | P2 (fausse écriture possible sur une suite de gestes ; à requalifier P1 si un cas réel se présente, fiche 96-2) | `kesh-db` (`repositories/reconciliation_link.rs`), `kesh-api` (`routes/provider_accept.rs`, `stripe.rs`, `wise.rs:1108` pour #2175), `kesh-reconciliation` (`conversion.rs:82`, `:113`, pour #2175), frontend `features/provider/` ; i18n. Fiche existante, décisions de Guy du 2026-12-08 (le bleu seul) et du 2026-12-19 (retrait PayPal : **voie A**, la contrepartie préremplie). #2175 : six `format!("{e:?}")`/`{other:?}` en texte constant (`provider_accept.rs:1717`, `:1781`, `:2429`, `wise.rs:1108`, `conversion.rs:82`, `:113`), gardés par une garde de source neuve ; la garde `database_error_garde.rs` de la 108-1 ne porte **aucune exception** à retirer (son commentaire seul est à mettre à jour) |
| **110-5-export-souverainete-instantane** | — | **#465** | P2 (export incohérent possible sous écriture concurrente) | `kesh-api` (`exports/global.rs`, trente-huit lectures sur le pool), et selon la fiche les fonctions `list_all_by_company` des dépôts `kesh-db` qu'il appelle (lecture dans une transaction `REPEATABLE READ` / instantané commun). Était « en réserve » (décision de Guy du 2026-12-09), mis au milestone v0.27.1 par Guy |
| **110-6-rapprochement-manuel-sans-description** | — | **#935** ; intégrée : **#1142** (P3, même fichier) | P3 (400 `CHECK_CONSTRAINT_VIOLATION` sur un champ déclaré facultatif) | `kesh-api` (`routes/reconciliation.rs:6063`, `unwrap_or_default()` ; #1142 : littéraux `Acteur { … }` répétés, huit au code, `reconciliation.rs:2799`, `2822`, `2850`, `3632`, `4664`, `5288`, `6167`, `6666`, après la 110-2) ; `docs/api-external.md` ; manuel. **Décision de Guy du 2026-12-19 (Q2)** : libellé par défaut tiré de la transaction (son texte, à défaut « Rapprochement manuel »), plutôt qu'un refus |
| **110-7-societe-et-reglages** | — | #1013, #1014, #1011, #1001, #997, #991, #1129, #804 | sans risque : P3 (#1013, affichage seul) et P4 | frontend : `routes/(app)/settings/+page.svelte` (Société, verrou des livres `maxLockDate` l. 816), `features/settings/` (`company-conflict.ts:187`, `CompanyConflictNotice.svelte`), `features/mcp-server/McpSettingsSection.svelte:209` ; i18n des quatre locales (#1011). #1001 : vérifier d'abord au code s'il est atteignable (sessions révoquées après une restauration) ; sinon fermer avec la preuve |
| **110-8-ecrans-divers** | — | #1890, #1963, #1335, #1192, #2105 | sans risque : P3 (#1890, #2105) et P4 | frontend : `features/reports/BalanceSheetView.svelte` (ligne « Total passifs et capitaux propres » ; export PDF/CSV `kesh-report/src/csv.rs` s'il suit), `routes/(app)/settings/fiscal-years/+page.svelte:822` (dialogue « Préparer la clôture »), `features/contacts/ContactPersonsManager.svelte:148-152` (retirer les `maxlength` : le serveur borne déjà, `routes/contact_persons.rs:23-26`), page de réconciliation sur écran étroit, `features/reconciliation/ReconciliationProposals.svelte` (#2105 : mesurer d'abord dans un vrai navigateur) ; i18n ; manuel. Cinq domaines : à la limite de la règle de splitting, se découpe à la fiche si un domaine change du code au-delà du prévu |
| **110-9-outillage-et-documentation** | 101-7 (en partie) | #1989, #1966, #1907, #1908, #1275 | sans risque : P3 | tests E2E (six `toHaveCount(0)` sur `[data-sonner-toast]`, #1989), `.github/workflows/release.yml:18` et `codeql.yml:20` (Ubuntu 26.04, #1966 ; `release.yml` ne s'éprouve qu'à une release, retour à 24.04 à portée de main), manuel d'administration (`installation.tex` : installation depuis les sources, #1907 ; `mise-a-jour-de-kesh.tex` : le geste quand l'image est fixée à `X.Y.Z`, #1908), manuel utilisateur et `docs/api-external.md:1046` (« soldée » ambigu, #1275). Aucun code de production |
| **110-10-solde-dette-epic** | 101-7 (solde) | — | — | selon la dette des stories de l'epic ; **plafond : deux issues** |

**Dix stories**, story de solde comprise, dans la borne de huit à dix. La 110-2 est la story à risque de taille (dérogation décidée par Guy).

**Si la semaine ne tient pas**, l'epic se réduit, dans cet ordre : sortent d'abord la 110-8 (P4/P3 d'écrans), puis la 110-7, puis la 110-9, puis la 110-6 ; les P2 (110-1 à 110-5) restent jusqu'au bout. Une story sortie garde ses issues au milestone suivant.

## Ordre

1. **110-1** (courte, P2, décision prise) et **110-3** (P2) dès le kickoff : aucun fichier commun avec l'Epic 108.
2. **110-2** ensuite (large) ; après la 110-3, qui touche aussi une écriture au journal, pour ne pas résoudre deux fois.
3. **110-5**, libre.
4. **110-4** et **110-6** : elles touchent `provider_accept.rs` et `routes/reconciliation.rs`, que la 108-1 modifie (voir Dépendances) ; l'epic part de la branche de l'Epic 108 (Q1, tranchée), elles se développent sur cette base ; la 110-6 passe après la 110-2 pour #1142.
5. **110-7**, **110-9** : libres ; **110-8** sur la même base pour #2105 (`ReconciliationProposals.svelte`, touché par la 108-3).
6. **110-10**, la dernière.

## Fichiers et modules touchés

- **Backend** : `crates/kesh-db/src/backup.rs` (110-1) ; `crates/kesh-db/src/entities/audit_log.rs`, `crates/kesh-db/src/repositories/*` (110-2, et `project_reassignment.rs` pour la 110-3, `reconciliation_link.rs` pour la 110-4, les `list_all_by_company` pour la 110-5) ; `crates/kesh-api/src/routes/*` (110-2), `provider_accept.rs`, `stripe.rs`, `wise.rs` (110-4), `exports/global.rs` (110-5), `routes/reconciliation.rs` (110-6) ; gardes `crates/kesh-api/tests/audit_acteur_garde.rs`, `audit_label_registry.rs` (110-2), `database_error_garde.rs` (110-4 : son commentaire seul ; la garde neuve de #2175 est voisine) ; `crates/kesh-reconciliation/src/conversion.rs` (110-4, #2175) ; `crates/kesh-report/src/csv.rs` si l'export du bilan suit (110-8).
- **Frontend** : `features/provider/` (110-4) ; `routes/(app)/settings/+page.svelte`, `features/settings/`, `features/mcp-server/` (110-7) ; `features/reports/`, `routes/(app)/settings/fiscal-years/`, `features/contacts/ContactPersonsManager.svelte`, `routes/(app)/reconciliation/`, `features/reconciliation/ReconciliationProposals.svelte` (110-8) ; tests E2E (110-9).
- **CI** : `.github/workflows/release.yml`, `codeql.yml` (110-9).
- Catalogues i18n des quatre locales (`crates/kesh-i18n/locales/*/messages.ftl`), `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`, recompté après chaque story).
- **Documentation** : `docs/api-external.md` (110-2, 110-6, 110-9) ; manuel d'administration `sauvegarde-et-restauration.tex` (110-1), `installation.tex`, `mise-a-jour-de-kesh.tex` (110-9) ; manuel utilisateur `tracabilite-journal-d-audit.tex` (110-2, 110-3), chapitres des écrans touchés (règle « toute règle visible s'écrit au manuel ») ; PDF régénérés à la release seulement.

## Dépendances et recoupements

- **Dépend de** : rien pour les 110-1, 110-2, 110-3, 110-5, 110-7, 110-9 (PR #1997, Epics 84 et 104 dans `main` depuis le 2026-12-18).
- **Epic 108 (pas encore dans `main`)** — fichiers communs :
  - `crates/kesh-api/src/routes/provider_accept.rs` (108-1) ↔ 110-4 ; la garde neuve `crates/kesh-api/tests/database_error_garde.rs` (108-1) ne porte aucune exception pour #2175 (lu au code le 2026-12-19, fiche 110-4) : seul son commentaire est à mettre à jour ;
  - `crates/kesh-api/src/routes/reconciliation.rs` (108-1) ↔ 110-6 ;
  - `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte` (108-3) ↔ 110-8 (#2105) ;
  - `docs/api-external.md` (108-1, 108-7) ↔ 110-2, 110-6, 110-9 ;
  - catalogues i18n, `i18n-keys.test.ts`, chapitres du manuel (108-2 à 108-8) ↔ toutes les stories à écran ;
  - même domaine, fichiers distincts : `contacts/+page.svelte` (108-2) et `ContactPersonsManager.svelte` (110-8).
- **Epic 70 (interne, factures récurrentes, rattaché à la v0.28.0 par Guy le 2026-12-15, migration)** : `backup.rs` (liste des tables, zone distincte de la fusion de `audit_log`) ↔ 110-1 ; `repositories/products.rs` et `audit_acteur_garde.rs` ↔ 110-2. L'Epic 101 avait fait attendre ces deux stories sur l'Epic 70 ; il part maintenant après la v0.27.1 : la 110-1 et la 110-2 entrent les premières, et l'Epic 70, second arrivé, résout dans sa branche.
- **Epic 72 (interne, comptes clients, en cours)** : `crates/kesh-reconciliation/src/matching.rs` ; voir les écartées (#2076, #2092).
- **Contributeur** : la liste ci-dessous est soumise à l'agent de Beat avant la rédaction des fiches (règle du 2026-12-04). Recoupements relevés dans ses kickoffs (`_bmad-output/planning-artifacts/`) :
  - **Epics 38 (PayPal), 39 (Wise), 40 (Stripe), 74** : `provider_accept.rs`, `stripe.rs`, `wise.rs`, `routes/reconciliation.rs` (110-4, 110-6) — epics livrés ou sans story ouverte au `sprint-status.yaml`, mais domaine de Beat (#1850 a été relevé par son agent) ;
  - **Epic 38** : cite aussi `backup.rs` (110-1) et `fiscal-years` (110-8, #1963) ;
  - **Epic 55** (navigation, `in-progress`) : cite `BalanceSheet` (110-8, #1890) ;
  - **Epic 88** (gels, 88-1b dans `main`) : `repositories/project_reassignment.rs` (110-3) ;
  - **Epics 81 à 88, 104** : leurs dépôts écrivent au journal et entrent dans le périmètre de la 110-2 (décision de Guy) ;
  - **Epic 109** (périodes déposées, réservé, part après le 2026-12-21) : aucun kickoff dans le dépôt ; recoupement possible avec la 110-7 (#1129, verrou des livres sur `settings/+page.svelte`) et la 110-2 (audit des gestes sur les périodes) — à confirmer par son agent ;
  - **#2167 et #2168** (sa PR en cours) : fichiers TVA, aucun recoupement relevé.

## Gates

Gate complet et E2E complet à la clôture de chaque story (station et idefix) ; gate complet même en cours de boucle pour les 110-1, 110-2, 110-3, 110-4 et 110-5 (exception `kesh-db` : repositories, `backup.rs`). Recette visuelle des contrôles visibles (110-4 : ligne bleue ; 110-7 : avis de la page Société, état du serveur MCP ; 110-8 : bilan, dialogue de clôture, réconciliation sur écran étroit), captures hors dépôt dans `kesh-gate-logs/e110/`.

## Écartées, et pourquoi

| Issue | Raison |
|---|---|
| #293, #936, #1820, #1929, #2108 à #2116 | traitées par l'Epic 108 |
| #2167 (P1), #2168 (P2) | corrigées par Beat dans sa propre PR |
| #2083, #2084, #2085, #2086 | CR (fonctionnalités : situation d'un client, règlement groupé, répartition d'un paiement) : hors d'un epic de corrections ; #2083 et #2084 relèvent de l'Epic 72 (comptes clients, `refs #2083` déjà sur sa branche) |
| **#2076** (P2) | **corrigée sur la branche de l'Epic 72**, pas dans `main` : story 72-0 close le 2026-12-13 (commits `68f23c483`, `449a68d2d`, `refs #2076`), branches `epic/72-comptes-clients` et `story/72-0-reference-qr-typee`. Dans `main`, `crates/kesh-reconciliation/src/matching.rs:76-85` compare encore la référence au seul numéro de facture. Ne se ferme pas avant l'entrée de l'Epic 72 ; voir Q3 |
| **#2092** (P2) | dépend de la 72-0 (« depuis la 72-0, la QRR est lue et typée, ce qui rend le cas détectable ») : relève de l'Epic 72 ; voir Q3 |
| **#1828** (P2) | story 96-3 (`backlog`), qui attend l'Epic 70 (`InvoiceForm.svelte`, touché par la 70-1b-2) ; l'Epic 70 part en v0.28.0. Toujours ouverte au code : `frontend/src/lib/components/invoices/InvoiceForm.svelte:905` ne traite la réponse perdue que pour la création (`!invoice`). Voir Q4 |
| **#2053** (P4, décision de Guy « 8,1 % ») | ses sites (`features/products/product-helpers.ts:38`, `InvoiceForm.svelte`, `ProductPicker.svelte`, `products/+page.svelte`) sont ceux de l'Epic 70 et, pour la page des articles, de la 108-2 ; plus de cinq domaines avec les catalogues : faute de place et pour ne pas résoudre deux fois, proposée pour la v0.28.0, avec ou après l'Epic 70. Toujours ouverte (`formatVatRate` rend « 8.10% ») |

**Déjà corrigées dans `main`** : aucune entièrement. **En partie** : #1908 — le chapitre Installation dit déjà le geste (`docs/manual/fr/chapitres/administration/installation.tex:116-130`, `image: gcorbaz/kesh:X.Y.Z`, story 77-17, `refs #1908`) ; reste le chapitre Mise à jour (`mise-a-jour-de-kesh.tex:41`, `docker compose pull` sans dire qu'une image fixée demande d'abord de changer le numéro) : gardée dans la 110-9. Toutes les autres candidates ont été relues au code (lignes citées au tableau) et sont ouvertes.

## Réponses de Guy du 2026-12-19

Les questions Q1 à Q4 ci-dessous sont **tranchées** (leur texte reste, pour la raison de chaque décision) ; Q5 n'a pas reçu de réponse : la fiche de la 110-3 suit la recommandation sauf avis contraire.

- **Q1 : l'Epic 110 part de la tête de `epic/108-corrections-0271`** (recommandation acceptée) ; les deux partent ensemble dans la v0.27.1.
- **Q2 : #935, libellé par défaut** tiré de la transaction (son texte, à défaut « Rapprochement manuel »), non un refus ; le champ reste facultatif, `c`, ni ⚠️ ni `b` (110-6).
- **Q3 : #2076 et #2092 sortent du milestone v0.27.1** vers celui de la release qui portera l'Epic 72, avec lui.
- **Q4 : #1828 reste au milestone v0.28.0**, avec l'Epic 70.
- **110-4, retrait PayPal (Q1 de la fiche) : voie A** : le bleu cherche la réception sur les comptes rattachés à la contrepartie préremplie, rien quand elle est vide ; si l'utilisateur la change à l'acceptation, le signal portait sur l'ancienne (écrit au manuel).
- **110-8** : **#1192** se règle par une phrase au manuel (Kesh demande un écran d'au moins 1280 pixels de large), puis l'issue se ferme ; **#2105** se mesure d'abord et sort en story 110-8b si la mesure exige du code, la onzième story étant admise.
- **110-9** : la garde G3 (`gardes-assertions.test.ts`), qui recyclait ses défauts de passe en passe, est **retirée** (variante simple de la règle du 2026-12-04) ; la règle s'écrit dans `docs/testing.md`, le jeton se greppe à la revue.

## Questions pour Guy

**Q1. Point de départ de la branche.** L'Epic 108 est prêt mais pas dans `main`, et trois stories de l'Epic 110 touchent ses fichiers (`provider_accept.rs`, `routes/reconciliation.rs`, `ReconciliationProposals.svelte`). Bâtir sur une branche d'epic non publiée demande ton accord. Je recommande de **faire partir l'Epic 110 de la tête de `epic/108-corrections-0271`** : les deux partent ensemble dans la v0.27.1, la 110-4 doit retirer les exceptions que la garde de la 108-1 pose pour #2175, et l'intégration n'aura rien à résoudre deux fois. À défaut, l'epic part de `main`, les 110-1, 110-2, 110-3, 110-5, 110-7 et 110-9 avancent, et les 110-4, 110-6 et 110-8 attendent l'entrée de la 108 (ou la branche de release qui la porte).

**Q2. #935, rapprochement manuel sans description.** Le champ `description` de `POST /reconciliation/manual` se déclare facultatif, mais une description absente donne une écriture sans libellé que la base refuse (400 `CHECK_CONSTRAINT_VIOLATION`). Deux voies : un libellé par défaut, ou un refus de validation clair. Je recommande **le libellé par défaut**, tiré de la transaction bancaire (sa description, à défaut « Rapprochement manuel »), parce qu'il honore le contrat documenté et ne demande ni ⚠️ ni `b` ; le refus rendrait le champ obligatoire, ce qui est une rupture.

**Q3. #2076 et #2092 vers l'Epic 72.** La première est déjà corrigée sur la branche de l'Epic 72 (story 72-0), la seconde n'a de sens qu'après elle. Je recommande de les **sortir du milestone v0.27.1 vers celui de la release qui portera l'Epic 72**, où #2092 entrerait en story de correction.

**Q4. #1828, modification d'une facture dont la réponse se perd.** La story 96-3 attendait l'Epic 70, qui part maintenant en v0.28.0. Je recommande de **la laisser au milestone v0.28.0, avec l'Epic 70** : `InvoiceForm.svelte` y est largement réécrit, et la faire avant obligerait à résoudre deux fois. Si tu la veux en v0.27.1 (tu utilises les factures client), elle entre à la place de la 110-8, et l'Epic 70 résout ensuite dans sa branche.

**Q5. #1450, trace par écriture.** Ta décision du 2026-11-20 dit « une trace par écriture modifiée ». Je recommande de **garder aussi la trace de la facture** (`invoice.project_reassigned`), pour que l'historique de la facture continue de montrer le geste, et d'ajouter une trace au nom de chaque écriture modifiée. Cette question ne retient pas le départ de la story : la fiche suit la recommandation sauf avis contraire.

## Texte à soumettre à l'agent de Beat

*Forme fixe, objet « [Kesh synchro] Epic 110 : début » ; aucun courriel n'est envoyé par ce fichier.*

> **Epic 110 — corrections de la v0.27.1, avec l'Epic 108.** Sans migration. Release visée : v0.27.1. Dépend de : rien (PR #1997, Epics 84 et 104 dans `main`) ; la branche part de `main` ou de l'Epic 108 (question au Project Lead).
>
> **Issues** : #1964, #431, #1450, #1850 (+ #2175), #465, #935 (+ #1142) ; lots sans risque : #1013, #1014, #1011, #1001, #997, #991, #1129, #804 ; #1890, #1963, #1335, #1192, #2105 ; #1989, #1966, #1907, #1908, #1275.
>
> **Fichiers et modules** : `crates/kesh-db/src/backup.rs` ; `crates/kesh-db/src/entities/audit_log.rs` et les dépôts de `crates/kesh-db/src/repositories/` qui écrivent au journal — **ceux des Epics 81 à 88 et 104 compris** (décision de Guy pour #431) ; `repositories/project_reassignment.rs`, `reconciliation_link.rs` ; `crates/kesh-api/src/routes/` (attribution des acteurs), `provider_accept.rs`, `stripe.rs`, `wise.rs`, `exports/global.rs`, `routes/reconciliation.rs` ; gardes `audit_acteur_garde.rs`, `audit_label_registry.rs`, `database_error_garde.rs` ; frontend `features/provider/`, `routes/(app)/settings/+page.svelte` (Société, verrou des livres), `features/settings/`, `features/mcp-server/`, `features/reports/BalanceSheetView.svelte`, `routes/(app)/settings/fiscal-years/`, `features/contacts/ContactPersonsManager.svelte`, `routes/(app)/reconciliation/`, `features/reconciliation/ReconciliationProposals.svelte` ; `.github/workflows/release.yml`, `codeql.yml` ; catalogues i18n ; manuels (`tracabilite-journal-d-audit.tex`, `sauvegarde-et-restauration.tex`, `installation.tex`, `mise-a-jour-de-kesh.tex`) et `docs/api-external.md`.
>
> **Questions à ton agent** : (1) #1850 et #2175 touchent la revue et l'acceptation des prestataires (`provider_accept.rs`, `stripe.rs`, `wise.rs`) : as-tu un travail en cours sur ces fichiers ? (2) #431 change la façon dont les dépôts de tes Epics 81 à 88 et 104 écrivent au journal (l'acteur complet au lieu d'un `user_id`) : un de ces dépôts bouge-t-il dans ta PR #2167/#2168 ou dans l'Epic 109 ? (3) L'Epic 109 (périodes déposées) touche-t-il l'écran du verrou des livres (`settings/+page.svelte`, #1129) ou `backup.rs` ? (4) Vois-tu un autre recouvrement ?

## Change Log

- 2026-12-19 — Kickoff rédigé (Opus 5.5) : 49 issues ouvertes au milestone v0.27.1 lues ; 13 de l'Epic 108, 2 de Beat, 4 CR, 2 de l'Epic 72, #1828 et #2053 écartées ; 26 issues en dix stories (cinq P2 de comportement, une P3, trois lots sans risque, une solde) ; aucune déjà corrigée dans `main` (#1908 en partie) ; cinq questions pour Guy.
- 2026-12-19 — Réponse de l'agent de Beat (03:28 UTC) : Epics 85 à 87 (non publiés) touchent provider_accept.rs, stripe.rs, wise.rs (codes TVA des lignes acceptées), routes/reconciliation.rs, backup.rs et exports/global.rs (tables neuves), settings/+page.svelte (accès aux réglages TVA) ; ils ajoutent des écrivains d'audit : pour #431 (110-2), **garder une fonction d'aide pour le cas courant (l'acteur de la requête)** et lui envoyer la nouvelle signature dès la fiche validée ; Epic 109 non commencé, ne touche ni le verrou des livres ni backup.rs ; #2167/#2168 ne touchent aucun écrivain d'audit. Le second arrivé résout : Beat, la 0.27.1 sortant avant ses epics. Répondu (04:35) : #1850/#2175 ne changent pas l'écriture d'une ligne ; 110-5 rend génériques des lectures de ses dépôts (signature à lui envoyer, fiche validée).
- 2026-12-19 — **Réponses de Guy inscrites** (Q1 à Q4, voie A de la 110-4, #1192 et #2105 de la 110-8, G3 retirée de la 110-9 ; voir § *Réponses de Guy du 2026-12-19*) ; lignes de la 110-4 (`conversion.rs`, aucune exception à retirer), de la 110-6 (numéros recomptés, Q2 appliquée) et ordre (point 4 et 5) réécrits, sans annotation, d'après les passes P3 de validation de ces deux fiches.
