# Epic 108 — Corrections de la 0.27.1

*Kickoff rédigé le 2026-12-18 (Opus 5.5), planification seulement.* Branche `epic/108-corrections-0271`, **partie de `origin/main` à `7bbe9e61a`** (Release 0.27.0). Release visée : **v0.27.1** (numéro provisoire jusqu'au tag). L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

**Sans migration. Sans changement du contrat de l'API** (la 108-1 change le texte d'un champ `details.message` de `failed[]` : voir la story).

## Origine et décision

Décision de Guy du 2026-12-17 : à la coupure de la v0.27.0, les stories non closes des Epics 105 et 106 sortent vers un Epic 108, visé en v0.27.1, sans migration ; « enchaîner sur la release suivante dès la 0.27.0 finie », les P1 d'abord. Les fiches d'origine n'ont pas été rédigées : chaque story du tableau ci-dessous a sa propre fiche, sa validation et sa boucle de revue. Le détail des issues (lignes citées, ordre, contraintes) est aux kickoffs `epic-105-deploiement-motifs-101.md` (§ *Stories et issues*, *Ordre*) et `epic-106-corrections-bugs.md` ; il ne se recopie pas ici.

## Stories et issues

| Story | Reprend | Issues | Priorité | Modules (production) |
|---|---|---|---|---|
| **108-1-reconciliation-lot-texte-sqlx** | 106-10 | **#936** | **P1** (sécurité : texte SQLx dans `failed[].details.message`) | `kesh-api` (`routes/reconciliation.rs`, `reconciliation_vat.rs`, `reconciliation_group.rs`, `provider_accept.rs`) |
| **108-2-consultation-echeancier-contacts-articles** | 105-6 | #2108, #2109, #2110 | P2 | frontend : `invoices/due-dates`, `contacts`, `products` |
| **108-3-consultation-regles-profils-comptes-rapprochement** | 105-7 | #2111, #2112, #2113, #2114 | P2 | frontend : `reconciliation/rules`, `bank-import/profiles` (+ `new/+page.ts` à créer), `bank-accounts`, `reconciliation` |
| **108-4-consultation-renvoi-liste-cinq-pages** | 105-8 | #2115, #2116 | P3 | frontend : trois `+page.ts` (factures fournisseurs, rappels), saisie bancaire manuelle, import de factures fournisseurs ; clés i18n retirées des quatre locales |
| **108-5-compte-bancaire-409-cloture-relecture** | 106-7 | #1820 | P3 | frontend : `bank-accounts` |
| **108-6-pdf-schema-numerotation-long** | 106-8 | #293 | P3 | `kesh-qrbill` (`pdf.rs`) ; épreuve avant/après sur pièces de démonstration |
| **108-7-export-csv-echeancier-tri-affiche** | 105-9 | #1929 | P4 (fonctionnalité) | frontend : `invoices/due-dates` et son export ; `crates/kesh-db/src/repositories/invoices.rs` (tri partagé liste/export), tests `kesh-db` et `kesh-api` de l'export, `docs/api-external.md` (ajouts de la validation P1) |
| **108-8-solde-dette-epic** | 105-10 + 106-9 | — | — | selon la dette ; **plafond : deux issues** |

**Huit stories**, dans la borne de huit à dix. Les deux stories de solde d'origine (105-10, 106-9) n'en font qu'une : les deux epics d'origine sont livrés, leur dette se solde ensemble.

## Ordre

1. **108-1** (#936, P1) d'abord : la PR #1997, dont elle dépendait (`routes/reconciliation.rs`), est entrée dans `main` avec la 0.27.0.
2. **108-2**, puis **108-7** (même page de l'échéancier).
3. **108-3**, puis **108-5** (même page des comptes bancaires).
4. **108-4**, libre.
5. **108-6**, libre (la 106-2, qui touchait le même `pdf.rs`, est livrée).
6. **108-8**, la dernière.

Si l'échéance ne tient pas, l'epic se réduit : sortent d'abord la 108-7 (fonctionnalité), puis la 108-4 ; la 108-1 ne sort jamais (P1 : release dédiée si besoin).

## Fichiers et modules touchés

- **Backend** : `crates/kesh-api/src/routes/reconciliation.rs`, `reconciliation_vat.rs`, `reconciliation_group.rs`, `provider_accept.rs` et leurs tests, une garde neuve `crates/kesh-api/tests/database_error_garde.rs`, `docs/api-external.md` (108-1) ; `crates/kesh-qrbill/src/pdf.rs` et ses tests (108-6).
- **Frontend** (sous `frontend/src/routes/(app)/`) : `invoices/due-dates/+page.svelte` (108-2, 108-7) ; `contacts/+page.svelte`, `products/+page.svelte` (108-2) ; `reconciliation/rules/+page.svelte`, `bank-import/profiles/+page.svelte`, `bank-import/profiles/new/+page.ts`, et sous `frontend/src/lib/features/` `RulesList.svelte`, `BankProfileList.svelte`, `ReconciliationProposals.svelte` (108-3 ; la fiche fait foi) ; `bank-accounts/+page.svelte` (108-3, 108-5) ; pages de 108-4.
- Catalogues i18n des quatre locales, `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`, recompté après chaque story).
- Manuel utilisateur : les chapitres des écrans touchés (règle « toute règle visible s'écrit au manuel ») ; PDF régénérés à la release seulement.

## Dépendances et recoupements

- **Dépend de** : rien (part de `main` à la 0.27.0).
- **Contributeur** : la liste des issues et des fichiers est soumise à l'agent de Beat avant la rédaction des fiches (règle du 2026-12-04). Ses travaux connus pour la v0.27.1 : #2167 (escompte) et #2168 (chiffres 200/235 à l'annulation d'une diminution codée) ; l'Epic 109 (périodes déposées) est réservé et part après le 2026-12-21. Recoupement à confirmer par son agent.

## Gates

Gate complet et E2E complet à la clôture de chaque story (station et idefix), recette visuelle des contrôles visibles (rôle Consultation : chaque bouton masqué et chaque renvoi), captures hors dépôt dans `kesh-gate-logs/e108/`.

## Issues ouvertes après la clôture de l'epic (2026-12-19)

- #2178 (P4) et #2179 (P4) : PDF, numéro de client et nom très long (relevés de la 108-6).
- #2180 (P2) : tuile Comptes bancaires de l'accueil au rôle Consultation (relevé de la 108-3).
- #2181 (P3) : Préparer la clôture, « Ouvrir le rapprochement » au rôle Consultation (relevé de la 108-3).
- #2182 (P2) : zone de dépôt de l'import bancaire au rôle Consultation (relevé de la 108-4).
- #2183 (P3) : solde d'ouverture d'un compte clos ailleurs (D4 de la 108-5).
- Doublons non rouverts : #2152 (recette_montee_script, commenté avec la mesure de 529 s), #940 (bandeau de base indisponible sur échec réseau).
