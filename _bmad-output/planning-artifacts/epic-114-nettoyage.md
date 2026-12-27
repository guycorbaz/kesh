# Epic 114 — Nettoyage : issues sans risque (v0.30.0)

*Kickoff du 2026-12-24.* Branche : `epic/114-nettoyage`, partie de `origin/main` (`ba0cf653e`, après la v0.29.0).

**Release visée** : v0.29.1, publiée sous le numéro 0.30.0 (release `c`, sécurité ; échéance du milestone : 2026-12-29), avec la 113-3 et la 113-6. **Sans migration, sans rupture du contrat de l'API** : aucune story ne change une règle métier, un code d'erreur, une route ou un schéma. L'epic n'entre dans `main` que terminé. Ni CHANGELOG ni PDF dans les stories.

**Origine** : décision de Guy du 2026-12-24 (un epic de nettoyage joint à chaque release, quand c'est possible). Tri du 2026-12-24, sur le code de `main` : 136 issues candidates lues au code en neuf lots, notes dans `kesh-gate-logs/e114/verif-A.md` à `verif-I.md`.

**Décompte au kickoff** (2026-12-24, `gh issue list`) : **788** issues ouvertes, dont **255** bugs (`bug` ou `known-failure`) et 1 P1 (#958, story 113-3).

## Objectif

**56 issues listées** (19 P3, 37 P4 ; 26 portent `bug`) :

- **44 fermes** (15 P3, 29 P4 ; 19 bugs) : encore vraies au code (fichier et ligne relevés), sans risque, correction bornée ;
- **12 conditionnelles** (4 P3, 8 P4 ; 7 bugs) : chacune nomme sa condition ci-dessous ; celle qui ne la remplit pas sort du lot, reste ouverte et se dit à la clôture.

**Objectif : 44 issues fermées**, sur les seules fermes (leçon de l'Epic 112 : un objectif qui comptait ses conditionnelles a été manqué de peu). Chaque conditionnelle qui tient s'ajoute au compte. Le nombre de bugs fermés se recompte par `gh` à la clôture.

**Une issue qui révèle un vrai défaut de comportement sort du lot** et suit son propre chemin (story de correction, une issue chacune). Un test intermittent dont la cause ne s'établit pas sort aussi ; on ne ferme jamais au jugé.

## Stories

Six stories, chacune sur ses propres fichiers, **développables en parallèle** par des agents distincts (recoupements : § suivant). « (c) » marque une conditionnelle.

### 114-1-documentation-et-ci — Documentation du dépôt, manuels, fiches, CI (13 issues : 10 fermes, 3 conditionnelles)

- #1042 (P3) Annulation d'un rapprochement : le 413 texte d'Axum au-delà de 2 MiB, à documenter (`docs/api-external.md`) ; le rendre en JSON changerait l'API : non
- #1675 (P3) Rapports par l'API : paramètres de période à documenter (`docs/api-external.md`)
- #1201 (P3) `docs/MULTI-TENANT-SCOPING-PATTERNS.md` : ordre global des verrous contraire au code
- #1743 (P3) Manuel, chapitre des rapports : « à l'arrivée sur la page » (`rapports-comptables.tex`)
- #1857 (P3) Manuel d'administration : « la rapatrier pour la restaurer demande un accès SSH » (`sauvegarde-et-restauration.tex`, encore vrai à la ligne 733)
- #1068 (P4) Fiche 35-6 : « 1'234.567 » citée comme borne groupée
- #1069 (P4) Fixture du solde d'ouverture : « 1,5e2 » porte `serverAccepts 150` (`frontend/src/lib/features/bank-accounts/opening-amount-cases.json` et fiche 35-6)
- #1145 (P4) Fiche 35-6, AC3 : glyphe dépendant de l'ICU (annotation datée)
- #1698 (P3) CI : `codeql-action` en v3
- #1699 (P4) CI : `actions/checkout@v4` (neuf occurrences dans quatre workflows, non huit)
- #2207 (P4, c) Manuels : contraste des titres — la prémisse est fausse (`\subsubsection` est déjà en `keshText`) ; condition : décider quelles occurrences de `keshPrimaryLight` passent à 4,5:1
- #2106 (P3, c) API : PUT de contact sans `isClient`/`isSupplier` — condition : la seule phrase du guide (« remplacement complet », `isSupplier`) ; le passage à `Option<bool>` est une rupture, exclue
- #1670 (P4, c) CI : filtre des artefacts étendu au `CLAUDE.md` — condition : accord de Guy, la phrase du `CLAUDE.md` § CI changeant avec le filtre

### 114-2-rust-dette-et-tests — Commentaires, code mort et tests Rust (10 issues : 9 fermes, 1 conditionnelle)

- #867 (P4) Commentaires : l'état `open` d'une facture fournisseur dit « ouverte » (`routes/reconciliation.rs`, `routes/supplier_invoices.rs`, commentaires de tests ; liste exacte par grep)
- #1629 (P4) `bank_transactions::existing_transaction_ids` sans appelant (fonction et son test)
- #1512 (P3) Duplication : `normalize_iban` — réduit à `routes/bank_imports.rs` et `routes/reconciliation_rules.rs`, sur `kesh_qrbill` (le remède de l'issue nomme un module qui n'existe pas)
- #1429 (P4) PDF de rapports : « rapport vide » non centré (`kesh-report/src/pdf.rs`)
- #2068 (P4) Exports : tiret initial du nom de fichier (`kesh-api/src/util.rs`, `trim_matches`)
- #1043 (P3) Test `the_settlement_exclusion_matches_the_classification` textuel (`kesh-db/.../reconciliation_link.rs`)
- #1059 (P3) `WrongTypeDesignatedAccounts::new` : tri et dédoublonnage sans test (`kesh-db/src/errors.rs`, `mod tests`)
- #1111 (P3) Test `document_storage` : répertoire temporaire à chemin fixe
- #1133 (P4) Garde `audit_acteur` : deux formes d'appel non comptées (`audit_acteur_garde.rs` ; variante simple : angle mort écrit)
- #1580 (P3, c) Tests de course : sonde PROCESSLIST recopiée dans cinq fichiers — condition : deux fichiers (`reconciliation_compte_prestataire_e2e.rs`, `reconciliation_versement_deja_passe_e2e.rs`) relèvent des prestataires ; liste soumise à l'agent du contributeur ; l'assistant partagé n'impose pas l'ordre des motifs

### 114-3-messages-et-fiche-de-facture — Messages de refus et fiche d'une facture client (10 issues : 5 fermes, 5 conditionnelles)

- #1003 (P4) Assistant, compte bancaire : le refus `BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT` renvoie à des réglages qui n'existent pas encore (`routes/onboarding.rs`, `kesh-api/src/errors.rs`, catalogues ; même code d'erreur)
- #1065 (P4) Refus d'un compte désigné de mauvais type : le conseil (`kesh-api/src/errors.rs`, catalogues, `facturation.tex`, `factures-fournisseurs-et-paiements.tex`)
- #875 (P3) v017-4b : R3-1 (manuel des factures fournisseur) et R3-2 (catalogues, quatre locales) ; R3-3 déjà réglé
- #1845 (P4) Dévalidation d'une facture d'exercice clos : le message ne propose pas l'avoir (`invoices/[id]/+page.svelte`, selon `err.code` ; `routes/invoices.rs` intact)
- #2201 (P3) Fiche d'une facture : prix unitaire à deux décimales (`invoices/[id]/+page.svelte`, `formatExactAmount`)
- #2203 (P4, c) Règlement : compte des frais archivé « #id » — condition : prémisse à rejouer (`receivableIds` ne filtre pas `active`) ; une liste de libellés à part, sinon sortie
- #1104 (P4, c) Refus du PDF : bornes du montant au format suisse (catalogues) — condition : aucun test ni manuel ne cite l'ancienne forme
- #1414 (P4, c) Bandeau « base indisponible » : « réessai automatique en cours » (`DegradedBanner.svelte`, catalogues) — condition : établir qu'aucune requête n'est rejouée, puis le libellé
- #1965 (P4, c) Journal d'audit, export d'une période inversée (`audit-log/+page.svelte`) — condition : le contrôle côté écran avant l'envoi, sans changer le refus du serveur
- #1223 (P3, c) Assistant : motif d'échec en français — le manuel le dit déjà (`onboarding.tex:172`) ; condition : Guy accepte de fermer sur ce texte (traduire le motif est hors lot)

### 114-4-libelles-en-dur — Libellés en dur et commentaires du frontend (9 issues fermes)

- #1776 (P4) `BankProfileForm.svelte` : libellés en dur (dix sites)
- #2210 (P4) Profil d'import bancaire : légendes des colonnes en dur (même fichier, avec #1776)
- #1777 (P4) Page Utilisateurs : libellés en dur (`routes/(app)/users/+page.svelte`, non touchée par la 113-3 — vérifié sur sa branche)
- #1531 (P4) « Précédent / Suivant » en dur — réduit aux pages Contacts et Utilisateurs (les factures sont déjà sur le composant `Pagination`)
- #1779 (P4) Contacts : libellés en dur — réduit aux deux « Non » réels (`EndToEndId`, terme ISO, et « Kesh », nom propre, restent)
- #1092 (P4) En-tête d'`already-booked.ts` (commentaire)
- #1128 (P4) `shared/utils/local-date-guard.test.ts` : commentaire de la borne
- #1451 (P4) Commentaires de `GroupSettlementModal.svelte`
- #2206 (P4) Aides du profil CSV : un nom de banque dans les quatre locales (en-CH comprise) — la seule correction des aides (décision de Guy du 2026-12-24, D2 de la fiche) ; la garde des noms de trois lettres sort vers #2222, ouverte par l'orchestrateur

### 114-5-listes-de-choix — Champ de compte, choix d'un contact, pagination (7 issues : 5 fermes, 2 conditionnelles)

- #1935 (P3) `AccountAutocomplete` : `aria-expanded` sans `role="combobox"` (et l'exclusion axe de `products-vat-disabled.spec.ts` à retirer)
- #1168 (P4) `AccountAutocomplete` : `aria-activedescendant` absent (modèle : `ContactPicker.svelte`)
- #1238 (P4) `ContactPicker` et `AccountAutocomplete` : l'option désignée peut sortir de la vue (`scrollIntoView`)
- #1186 (P4) `AccountAutocomplete` : « aucun compte ne correspond » ne relit pas la liste proposable
- #1240 (P4) `ContactPicker` : une flèche maintenue sur une liste vide relance la recherche
- #1170 (P4, c) `AccountAutocomplete` : compte retenu vide pendant le chargement — condition : le texte de chargement (décision de Guy)
- #2063 (P3, c) `ui/pagination` : focus perdu quand « Suivant » s'éteint — condition : Guy dit où va le focus

### 114-6-pages-et-accessibilite — Paramètres, postes ouverts, fiche d'écriture, comptes bancaires (7 issues, toutes fermes)

- #1945 (P4) Paramètres, section Organisation : paragraphe hors `dt`/`dd` (et l'exception de `account-links-k9.spec.ts`)
- #2194 (P4) Champs de la société : nom accessible relié à l'intitulé (même page)
- #1946 (P4) `OpenItemsTable.svelte` : paragraphe dans une liste de définitions (et les exclusions axe d'`account-links.spec.ts`)
- #1848 (P3) Page d'une écriture : dialogues de contre-passation et de suppression sans piège du focus (passage au composant `ui/dialog`)
- #1778 (P4) Fiche d'écriture : en-têtes du tableau des lignes en dur (même page que #1848)
- #1860 (P4) Comptes bancaires : un compte archivé lié repasse « (compte introuvable) » si la lecture échoue
- #1199 (P3) `DemoBanner.svelte` : navigation vers l'assistant ni attendue ni traitée en échec

## Fichiers et modules déclarés

| Story | Modules | Fichiers principaux | Gate |
|---|---|---|---|
| 114-1 | documentation, manuels FR, CI | `docs/api-external.md`, `docs/MULTI-TENANT-SCOPING-PATTERNS.md`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`, `docs/manual/shared/kesh-style.sty` (c), fiche 35-6, `opening-amount-cases.json`, `.github/workflows/{ci,codeql,release,deploy-pages}.yml`, `scripts/ci-seuls-artefacts.sh` et `docs/ci.md` (c) | `textes_coherents` ; front `test:unit` et test de parité de kesh-api (#1069) ; CI de la PR |
| 114-2 | kesh-api (routes, tests), kesh-db, kesh-report | `routes/{reconciliation,supplier_invoices,bank_imports,reconciliation_rules}.rs` (commentaires et normalisation), `kesh-api/src/{util,document_storage}.rs`, `kesh-db/src/repositories/{bank_transactions,reconciliation_link}.rs`, `kesh-db/src/errors.rs` (`mod tests`), `kesh-report/src/pdf.rs`, `kesh-api/tests/audit_acteur_garde.rs`, tests de course (c) | Rust complet (kesh-db touché) ; E2E complet |
| 114-3 | kesh-api (refus), i18n, écran des factures | `routes/onboarding.rs`, `kesh-api/src/errors.rs`, catalogues (quatre locales), `frontend/src/routes/(app)/invoices/[id]/+page.svelte`, `SettleInvoiceDialog.svelte` (c), `DegradedBanner.svelte` (c), `audit-log/+page.svelte` (c), `facturation.tex`, `factures-fournisseurs-et-paiements.tex` | Rust, front, E2E, `textes_coherents` ; recette visuelle (#2201, #1845) |
| 114-4 | frontend (bank-import, users, contacts, reconciliation, shared) | `BankProfileForm.svelte`, `routes/(app)/users/+page.svelte`, `routes/(app)/contacts/+page.svelte`, `already-booked.ts`, `local-date-guard.test.ts`, `GroupSettlementModal.svelte` et son test, catalogues, `i18n-keys.test.ts` ; tests retouchés `users-roles-page.test.ts`, `company-name-header.spec.ts` ; manuel `premier-demarrage.tex` | front, E2E ; `textes_coherents` ; recette visuelle |
| 114-5 | frontend (listes de choix, pagination) | `features/journal-entries/AccountAutocomplete.svelte`, `components/invoices/ContactPicker.svelte`, `components/ui/pagination/pagination.svelte` (c), `products-vat-disabled.spec.ts` | front, E2E complet (composants partagés) ; recette visuelle |
| 114-6 | frontend (paramètres, postes ouverts, écritures, comptes bancaires, bannière) | `routes/(app)/settings/+page.svelte`, `features/open-items/OpenItemsTable.svelte`, `routes/(app)/journal-entries/[id]/+page.svelte`, `routes/(app)/bank-accounts/+page.svelte`, `shared/components/DemoBanner.svelte`, `account-links-k9.spec.ts`, `account-links.spec.ts`, catalogues | front, E2E ; recette visuelle |

*Règle de splitting* : la 114-4 et la 114-6 nomment chacune cinq domaines du frontend ; la 114-4 n'en change le code de production que par des libellés et des commentaires, la 114-6 par du balisage et un dialogue. Pas de découpage au kickoff ; à réexaminer à la validation de chaque fiche.

## Recoupements à surveiller

- **Entre stories de l'epic** : seuls les catalogues i18n (114-3, 114-4, 114-6, et 114-5 si #1170 tient) et le compteur `sitesTotal` d'`i18n-keys.test.ts` se partagent ; chaque story garde son bloc, et le compteur se recompte après chaque fusion. Aucun autre fichier n'est nommé par deux stories.
- **Epic 70** (factures récurrentes) : `kesh-api/src/errors.rs` (114-3), `kesh-db/src/errors.rs` (114-2, module de tests seulement), `audit_acteur_garde.rs` (114-2), `facturation.tex` (114-3), `docs/api-external.md` (114-1).
- **Epic 80** (baux) : `kesh-api/src/errors.rs`, `kesh-db/src/errors.rs`, `docs/api-external.md`.
- **Story 113-3** (même release) : `docs/api-external.md` et `sauvegarde-et-restauration.tex` (114-1) ; elle ne touche aucun fichier frontend de l'epic (vérifié sur sa branche).
- **Places de gate** (chantier séparé) : #699, #2211, #1968, #1447 restent hors de l'epic, pour ne pas toucher `docker-compose.dev.yml` ni `docs/testing.md` en même temps.
- **Contributeur** : aucune issue retenue n'est réservée ni ouverte par lui ; seule #1580 touche des tests des prestataires (Epics 38 à 40).

## Dépendances

- **Dépend de** : rien (part de `main` après la v0.29.0). **Ne bloque rien.**
- Part en v0.29.1 avec la 113-3 et la 113-6. Si l'epic n'est pas prêt à la coupure, il est réduit (stories non closes sorties vers l'epic de nettoyage suivant), non retardé.

## Hors du lot

**À fermer sur preuve** (déjà corrigées, sans story) :

- #1504 (P4) : crochet de la recette de la 0.20.0 corrigé par `d2416c596` (`docs/testing.md:752`).

**Stories de correction** (défauts de comportement, une issue chacune) :

- #1213 (P4) : rogner les espaces d'un montant ferait accepter une saisie aujourd'hui refusée (variante textuelle possible : nommer le blanc dans le message) ;
- #2006 (P3) : `span.enter()` tenu à travers des `.await` (paniques de `tracing-subscriber` relevées) ; reclassement en P2 déjà soumis ;
- #579, points B-2 et B-6 : `bankAccountId` aux `details` de l'API (contrat) et refactor ; l'issue est à scinder avant toute prise en charge (B-1 et B-4 sont du texte seul).

**Lues et écartées** (trop larges, fichier tenu par un autre epic, TVA, devises, prestataires, rapports groupés, ou décision attendue) : détail et preuves dans `kesh-gate-logs/e114/verif-*.md`. Parmi elles, les anciennes issues qui regroupent des LOW de revue (740 à 923, et celles du serveur MCP) : aucune n'est sûre en entier ; plusieurs ont un sous-lot sans risque (#788, #806, #834, #862, #864, #761, #768, #770, #786, #794, #865, #892), candidat à un prochain epic de nettoyage.

## Gates

Gate complet et E2E complet à la clôture de chaque story (CLAUDE.md § *Test Locally First*) ; `textes_coherents` pour toute story qui touche manuels, catalogues ou guide de l'API (leçon de la v0.29.0 : le gate ciblé ne la lance pas) ; recette visuelle pour 114-3 à 114-6 (`kesh-gate-logs/e114/`).
