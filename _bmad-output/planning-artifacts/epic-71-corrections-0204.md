# Epic 71 — Corrections de la release du vendredi 2026-12-04

*Créé le 2026-11-29, sur demande du Project Lead : ajouter un maximum d'issues faciles pour diminuer le stock.* Branche `epic/71-corrections-0204`. Release visée : **vendredi 2026-12-04** (coupure jeudi 2026-12-03 au soir). L'epic n'entre dans `main` que terminé. Sans migration, sans changement d'API, sans règle métier changée ; boucle de revue et gates propres à chaque story ; pas de CHANGELOG écrit dans les stories ; aucun PDF commité. Les stories sont indépendantes.

Sélection : issues ouvertes `bug`/`known-failure` P2, P3 ou P4, les P2 d'abord, correction locale vérifiable par un test ou un `grep`. Sélection faite le 2026-11-29 sur le titre et le début du corps ; **les fiches font foi** et rejettent toute issue dont la lecture complète révèle une règle métier ou un changement d'API.

## Stories

| Story | Module | Issues | Fichiers probables |
|---|---|---|---|
| 71-1-correction (story de correction) | transverse (courriel, rappels, assistant, i18n, paramètres) | #1784 **P2** ; #949, #1761, #1223 **P3** ; #1769, #1789 **P4** (6) | `kesh-api` envoi d'e-mail (délai sur la lecture des réponses SMTP) ; `kesh-db/repositories/dunning_eligibility.rs` et `routes/dunning_levels.rs` (borne haute du délai) ; `frontend/.../settings/dunning/+page.svelte` ; `routes/onboarding.rs:1159` et `onboarding/+page.svelte` ; `kesh-i18n/locales/*/messages.ftl` (`invoices-format-error-rendered-too-long`) ; `settings/+page.svelte:1137-1160` (date au format suisse) |
| 71-2-textes-titres-champs-frontend (mère, statut `split`, découpée le 2026-12-01 en 71-2a et 71-2b : six modules, règle de splitting préventif ; la 71-2 reste dans la release du 2026-12-04, décision du Project Lead du 2026-12-01 ; #1232 sortie vers la 71-4) | Frontend : coque, titres, libellés, `maxlength` | #1788, #1585, #1196, #1108, #1337, #1338, #1339, #1020 (8, tous P4) | voir les deux lignes suivantes |
| 71-2a-textes-titres-coque | Frontend : coque, titres d'onglet, aperçu de numérotation, rappels | #1788, #1585, #1196, #1108 (4, tous P4) ; cinq modules : coque `(app)/+layout`, `settings`, `reminders`, `bank-import`, `admin/mcp` | `(app)/+layout.svelte` ; `<svelte:head>` des onze pages sans titre ; `settings/invoicing/+page.svelte:215,229,236` ; `reminders/reminder-error-label.ts` ; catalogues des quatre locales |
| 71-2b-champs-coupes-montants | Frontend : champs coupés et montants de la réconciliation | #1337, #1338, #1339, #1020 (4, tous P4) ; trois modules : `settings` (projets), `reconciliation`, `bank-import` (profil) | `settings/projects/+page.svelte` ; `RuleFormModal`, `ManualMatchModal`, `TransactionSplitModal`, `LinkSettlementModal`, `GroupSettlementModal`, `ReconciliationProposals`, `already-booked.ts` ; `bank-import/BankProfileForm.svelte` |
| 71-3-pdf-rapports-refus-qrbill | `kesh-report` (PDF) et refus du PDF de facture | #1101, #1102 **P3** ; #1103, #1212, #1421, #1424, #1425 **P4** (7) | `kesh-report/src/pdf.rs` (titres tronqués, en-tête de colonnes répété, symboles hors WinAnsi : lignes 720, 2153, 2308) ; `kesh-api/src/routes/invoice_pdf_service.rs` (`map_qrbill_error`, `PaysDeLaPartie`) |
| 71-4-formulaires-frontend | Frontend : saisie d'écriture et de facture, réconciliation | #1183, #1191, #1419, #1048, #1072 (5, tous P4) | `JournalEntryForm.svelte:1062` ; `InvoiceForm.svelte` ; `GroupSettlementModal.svelte` ; solde d'ouverture des comptes bancaires |

71-1 est la story de correction de la règle (P2, P3 et P4) ; elle part en premier. 71-2 et 71-4 exigent la recette visuelle ; 71-3 exige un gate Rust ciblé sur `kesh-report`.

## Dérogation à la borne de six stories

Accordée par le Project Lead le 2026-12-01. L'epic compte **huit stories** (71-1a, 71-1b, 71-1c, 71-2a, 71-2b, 71-3,
71-4, 71-5) au lieu de six : la 71-1 et la 71-2 ont été découpées par la règle de splitting (plus de cinq modules,
signal déclaré au Project Lead), sans rien ajouter au périmètre du kickoff. Release visée inchangée : 2026-12-04.

## Exclusions

- Milestones « Lundi 2026-11-30 » et « Mardi 2026-12-01 » ; issues déjà retenues par les Epics 65, 66, 68, 70 et la release 0.20.2 (801 numéros relevés dans leurs fichiers d'epic et `sprint-status.yaml`) ; Epic 67 : #401, #1580, #1590, #1591 ; #996.
- Epics réservés aux contributeurs : tout le bloc Rapports et justificatifs (#1711 à #1727, dont #1727 « Close » des dialogues, Epic 55), les relevés des Epics 46, 47, 56, et les #1469 à #1650 environ (Epics 46/47/56) n'ont pas été retenus.
- Autres P2 écartées (pas faciles) : #1606, #1605, #1450, #1441 (arrondi : règle métier), #1366, #1357, #1356, #1354 (idempotence : conception), #957 (PDF figés : données réelles), #393 à #396 (TVA : règle métier).
- P3 écartées : les known-failure E2E/Rust (#498, #989, #994, #1021, #1126, #1189, #1488, #1489, #1791 : diagnostic de tests instables, coût incertain), les dépendances #790, #791, les « réponse perdue / second clic » (#1358 à #1373 : conception), les gardes de verrou et de transaction (#555, #1002, #1039, #1703, #1476, #1484).

## Issues déjà corrigées

Aucune relevée : les symptômes de #1232, #1196, #1788, #1424, #1585, #1212, #1183, #1769, #949 et #1789 ont été relus au code de `main` et sont tous présents (preuves ci-dessus). Rien à fermer.

## Décompte

**27 issues** : 1 P2, 5 P3, 21 P4. Par story : 6 + 9 + 7 + 5. Tous `bug` ou `known-failure` ; aucune `enhancement`.
