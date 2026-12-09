# Epic 67 — Écritures justes, suite

*Ouvert le 2026-11-28 par la réduction des Epics 53 et 63 (décision du Project Lead du 2026-11-28) ; fichier écrit le 2026-12-04, à la
clôture.* Release : **v0.24.0** (branche `release/2026-12-05`), numéro provisoire jusqu'au tag. **Une migration, non breaking.** Branche
d'epic : `epic/67-ecritures-justes-suite`. État : `ready-for-release` le 2026-12-04.

## Objet

Des écritures justes là où Kesh en passait de fausses ou n'en passait pas : les **frais de rappel** comptabilisés à l'encaissement
(#401, P1), et le **taux de TVA d'une facture fournisseur** refusé quand il n'est pas un taux suisse en vigueur (#826).

## Stories

| Story | Issues | État | Objet |
|---|---|---|---|
| 67-1a — Frais de rappel, le serveur | #401 (P1) | `done` | migration `20261130000001_dunning_fee_collection` (compte de produit des frais de rappel, part de frais de chaque règlement) ; frais encaissés avec le reste dû ; QR du rappel = reste dû + frais non encaissés ; D28, D29. Fiche `67-1a-frais-de-rappel-serveur.md`. |
| 67-1b — Frais de rappel, l'écran | #401 (P1) | `done` | dialogue de règlement, fiche de la facture, champ « frais » des rappels, annulation d'un rappel, réglage du compte, règlement groupé ; manuels FR ; notes de version. Fiche `67-1b-frais-de-rappel-ecran.md`. |
| 67-1c — Frais de rappel dus | — | `retired` | retirée par le Project Lead le 2026-12-01 (D27). |
| 76-5 — Taux de TVA fournisseur | #826 | `done` | venue de l'Epic 76 le 2026-12-03 (la story refuse ce qui était accepté : release `b`). Fiche `76-5-taux-tva-fournisseur.md`. |

**Gates** : revues de code closes ; gates de story et d'epic non joués, **un seul gate, celui de la release** (voie rapide, décision du
Project Lead du 2026-12-04).

## Périmètre réduit (décision du Project Lead du 2026-12-04)

L'epic se clôt sans deux stories prévues à son ouverture, qui gardent leur clé et leur fiche :

- **53-2 — TVA de l'avoir** (#525, #1198, P2) : sort vers les **epics TVA du contributeur** ; elle emporte sa migration probable.
- **53-6b — Détection des contre-passations dans un autre exercice** (#1674, suite) : sort vers un **epic ultérieur**.

La dette P3 de l'Epic 53 que sa story de solde n'a pas prise (#1580, #1590, #1591, dérogation du Project Lead du 2026-11-28) reste ouverte ;
l'epic n'a pas eu de story de solde propre.

## Migration

`20261130000001_dunning_fee_collection` : deux colonnes (`company_dunning_settings.fee_income_account_id`, nullable ;
`invoice_settlements.fee_amount`, `DEFAULT 0`), DDL seul, aucune ligne écrite (P7 sans objet), `tracked-by-sqlx` (P5), non breaking :
`kesh_version_min_required` reste à `0.17.6`. Elle est postérieure à `20261119000001_account_mirror` (v0.23.0) : l'ordre de `main` et
celui des releases coïncident.

## Modules touchés

`kesh-db`, `kesh-api`, `kesh-i18n` (quatre catalogues), `kesh-qrbill` (commentaire), frontend (`features/invoices`, `features/reminders`,
`features/reconciliation`, `routes/(app)/settings/dunning`), `docs/manual/fr/` (`user-manual.tex`, `admin-manual.tex`),
`docs/api-external.md`.
