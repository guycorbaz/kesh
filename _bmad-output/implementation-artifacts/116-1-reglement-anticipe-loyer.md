# Story 116-1 : règlement anticipé d'un loyer

Status: draft (fiche rédigée ; validation à ouvrir)

*Rédigée le 2026-12-26, sans interaction, sur `epic/80-baux-loyers` à `aa1b9b50a`. Sources : `epic-116-reglement-loyers.md`,
la section « Epic 116 » de l'epic 80, les fiches 80-5a et 80-5b, le code relu à cette tête, et la branche des Epics 86
et 87 lue à `0eb6caf20`. Elle suppose la 80-5a fusionnée.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : **v0.30.0** (numéro provisoire). Branche :
`story/116-1-reglement-anticipe-loyer`, partie de la branche de l'epic. **Une migration**,
`<horodatage>_rent_early_settlement.sql`, non breaking. Dépend de : 80-5a. Bloque : 116-2a, 116-2b.

## Ce qui est déjà décidé

- **D1** — Une facture de loyer **validée** admet un règlement daté jusqu'à un mois avant sa date.
- **D2** — Toute autre facture garde la tolérance d'un jour ; une facture de décompte (`statement`) aussi.
- **D3** — L'écriture du règlement garde la **date du paiement**. Kesh ne la déplace pas, et ne passe aucune écriture
  transitoire (Q1).
- **D4** — Repli de TVA : un loyer imposable garde la tolérance d'un jour, jusqu'à la réponse du contributeur.

## Story

En tant que bailleur,
je veux enregistrer un loyer reçu dès le 25 du mois précédent,
afin de ne pas laisser de paiements en attente ni changer la date de mes factures.

## État des lieux (relu au code le 2026-12-26, `aa1b9b50a`)

- **Base** — `20260419000001_invoice_paid_at.sql` : `chk_invoices_paid_at_after_date`,
  `paid_at IS NULL OR DATE(paid_at) >= date - INTERVAL 1 DAY` ; copie dans `test-schema/0001_schema_squash.sql`.
  `paid_at` n'est posé que lorsque le reste dû tombe à zéro : un règlement **partiel** anticipé ne rencontre que les
  gardes du code.
- **Quatre gardes côté client**, à changer :
  1. `reconciliation.rs` : `InvoiceDateWindow` (`latest_invoice_date`, `check`), `PAYMENT_BEFORE_INVOICE_TOLERANCE_DAYS`,
     et la requête commune `unpaid_invoices_in_window_sql` (`i.date <= ?`), que lisent
     `find_unpaid_invoices_for_window` et `find_invoices_slightly_overpaid_for_window` ;
  2. `invoice_settlements_write.rs`, `settle_invoice` : refus `settledOnBeforeInvoiceDate` ;
  3. `grouped_settlements.rs`, `settle_client_inner` : `GroupRefusal::PaymentBeforeInvoiceDate` ;
  4. `reconciliation_group_candidates.rs`, `find_group_candidates` : `i.date <= latest_invoice_date`, fourni par
     `family_of` (`routes/reconciliation_group.rs`).
- **À ne pas toucher** — `write_off_invoice` (même refus, tolérance d'un jour) : une perte ne s'anticipe pas. Fenêtre
  fournisseur (`for_supplier_*`, sept jours).
- **Routes** — `accept_one_invoice` (`window.check`), `date_refusal_failed_proposal`, `payment_before_invoice_details`,
  `load_rule_mask`, `get_proposals`.
- **Écran** — `SettleInvoiceDialog.svelte` refuse toute date antérieure à `invoiceDate` (attribut `min` et message),
  plus strictement que le serveur ; deux pages l'emploient, `invoices/[id]` et `invoices/due-dates`.
  `failed-proposal-label.ts` lit `details.tolerance_days`.

### Ce que l'anticipation change aux livres

- **L'écriture** : débit banque, crédit débiteurs, datée du paiement. La vente reste datée de la facture. Entre les deux,
  le compte débiteurs et le solde courant du client sont **créditeurs** du loyer.
- **À cheval sur deux exercices** (payé le 27 décembre pour janvier) : le règlement est dans l'ancien exercice, la vente
  dans le nouveau. Le **résultat des deux années est juste**. Le bilan au 31 décembre montre un débiteur négatif, là où un
  comptable porterait un passif ; le nouvel exercice le reprend à l'ouverture et la vente l'annule.
- **Exercices** : celui du paiement doit être ouvert (`find_open_covering_date`, refus `FISCAL_YEAR_INVALID` ou
  `FiscalYearInvalid` inchangé) ; celui de la facture l'était à sa validation. Un relevé de décembre importé après la
  clôture de l'année se refuse donc, comme aujourd'hui.
- **Période verrouillée** : `books_locked_through` se juge à la date du paiement ; refus inchangé.
- **Lettrage** : `sync_invoice_in_tx` lettre règlement et vente même sur deux exercices, sous l'exercice ouvert du
  règlement. Dans les postes ouverts **au 31 décembre**, le règlement reste ouvert, puisque le groupe contient une ligne
  postérieure : la somme des postes ouverts égale le solde.
- **Balance âgée** : elle lit les factures, non le grand livre. Une facture soldée d'avance n'y figure plus ; au jour
  donné, elle s'écarte du compte débiteurs de ce montant, jusqu'à la date de la facture.
- **Rappels** : une facture soldée n'est pas candidate ; un loyer réglé en partie d'avance se relance selon son échéance.
- **Annulation** : `paid_at` redevient vide, l'écriture est contre-passée ; rien à changer.

## Modules touchés (règle de splitting préventif)

**Cinq** : `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/invoices`, `frontend/…/reconciliation` (un libellé). C'est la
borne. Au premier recyclage, le dialogue de la fiche sort en story à part : la proposition et le règlement groupé
suffisent à l'usage courant.

## Critères d'acceptation

### Base

1. **AC-1 — `CHECK` remplacé.** `DROP CONSTRAINT` puis `ADD CONSTRAINT` du même nom :

   ```sql
   CHECK (paid_at IS NULL
          OR DATE(paid_at) >= date - INTERVAL 1 DAY
          OR (lease_kind <=> 'rent' AND DATE(paid_at) >= date - INTERVAL 1 MONTH))
   ```

   ⚠️ `<=>`, jamais `=` : avec `lease_kind` vide, `=` rend `NULL`, et un `CHECK` inconnu **passe**. La contrainte ne
   protégerait plus aucune facture ordinaire. La base est plus large que le code sur un seul point, la TVA (AC-2).

### Règle

2. **AC-2 — Une seule condition d'anticipation.** `RENT_ADVANCE_ALLOWED_SQL`, dans `reconciliation.rs`, alias `i` : vraie
   si `i.lease_kind <=> 'rent'` et si **aucune ligne n'a `vat_rate > 0`**. Aucun équivalent en Rust : une fonction
   `rent_advance_allowed(executor, company_id, invoice_id)` exécute cette même expression. **C'est l'endroit à changer**
   après la réponse du contributeur ; son commentaire le dit.
3. **AC-3 — Une seule borne.** Un règlement daté `D` est admis pour une facture datée `F` si `F ≤ D + 1 jour`, ou si
   l'anticipation est permise et `F − 1 mois ≤ D`. Le mois est calendaire, ramené au dernier jour du mois court (31 mars
   → 28 février). L'expression part toujours de `F`, en SQL (`i.date - INTERVAL 1 MONTH`) comme en Rust
   (`checked_sub_months`) : `D + 1 mois` donnerait un autre jour aux fins de mois.
4. **AC-4 — `InvoiceDateWindow`** gagne la date du paiement et `check` reçoit la permission. Ses constructeurs et la
   fenêtre fournisseur ne changent pas de résultat. Les doc-comments « Pourquoi l'acceptation fait foi » et l'inventaire
   des sites non résolus sont récrits.

### Les quatre chemins

5. **AC-5 — Proposition.** Les deux lectures de factures client proposent un loyer daté jusqu'à un mois après le
   paiement. Le reste ne bouge pas : montant, ancre de 30 jours, ordre d'imputation, plafond de 50. Conséquence
   voulue : payé le 27 décembre, le loyer de décembre encore ouvert passe **avant** celui de janvier.
6. **AC-6 — Acceptation unitaire et règlement groupé.** Même règle. Un groupe peut réunir décembre et janvier. La
   recherche de factures du groupe trouve les loyers à venir.
7. **AC-7 — Règlement depuis la fiche** (`settle_invoice`) : même règle, sous le verrou de la facture.
   `write_off_invoice` garde un jour.
8. **AC-8 — Refus.** Une facture de loyer payée plus d'un mois trop tôt : code et raison inchangés
   (`payment_date_before_invoice_date`), avec `details.tolerance_months: 1` **en plus** de `tolerance_days`, qui reste un
   entier (`1`). Un loyer imposable, et toute autre facture : `tolerance_days` seul, comme aujourd'hui.
   `settledOnBeforeInvoiceDate` garde son code ; son message couvre le cas du loyer.
9. **AC-9 — Réponses de facture.** Champ additif `settlementAllowedFrom` (date ou `null`) : `F − 1 mois` quand
   l'anticipation est permise, `null` sinon ; dans le détail et dans la liste (que l'échéancier réemploie). Calculé avec
   l'expression de l'AC-2.
10. **AC-10 — Dialogue de règlement.** Sa borne basse devient `settlementAllowedFrom`, à défaut la date de la facture.
    Pour un loyer admis, une phrase sous la date dit jusqu'où l'on peut remonter ; l'erreur nomme ce jour. Pour une
    facture ordinaire, rien ne change.
11. **AC-11 — Manuel, guide de l'API, quatre langues** : T6 et § « Textes ».

## Textes

Apostrophe typographique. Dates déjà mises en forme par l'écran.

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `invoice-settle-rent-advance-hint` | Un loyer peut être réglé dès le { $date }, un mois avant la date de sa facture. | Ein Mietzins kann ab dem { $date } beglichen werden, einen Monat vor dem Rechnungsdatum. | Una pigione può essere saldata dal { $date }, un mese prima della data della fattura. | A rent can be settled from { $date }, one month before its invoice date. |
| `invoice-error-settled-on-before-rent-advance` | La date de règlement ne peut être antérieure au { $date }. | Das Zahlungsdatum darf nicht vor dem { $date } liegen. | La data del pagamento non può precedere il { $date }. | The settlement date cannot precede { $date }. |
| `reconciliation-failed-payment-before-rent` | Le paiement est daté de plus d’un mois avant la facture de loyer : il ne peut pas la régler. | Die Zahlung liegt mehr als einen Monat vor dem Datum der Mietzinsrechnung: Sie kann die Rechnung nicht begleichen. | Il pagamento è anteriore di più di un mese alla data della fattura della pigione: non può saldarla. | The payment is dated more than one month before the rent invoice: it cannot settle it. |

## Tests et mutations

Tests rouges d'abord.

- **`kesh-db`**, `tests/invoice_settlement.rs` : `check_admet_un_loyer_un_mois_avant` ;
  `check_refuse_une_facture_ordinaire_deux_jours_avant` (écriture SQL directe, `lease_kind` vide) ;
  `check_refuse_un_decompte_deux_jours_avant` ; `settle_loyer_un_mois_avant_puis_un_jour_de_trop` ;
  `settle_loyer_imposable_garde_un_jour` ; `perte_sur_loyer_garde_un_jour` ;
  `loyer_anticipe_a_cheval_sur_deux_exercices` (écritures, exercices, lettrage, postes ouverts au 31.12, soldes au 31.12
  et au 01.01) ; `loyer_anticipe_exercice_clos_refuse` ; `loyer_anticipe_periode_verrouillee_refuse` ;
  `partiel_anticipe_puis_solde_pose_paid_at` ; `annuler_un_reglement_anticipe`.
- **`kesh-db`**, `tests/reconciliation_repository.rs` : `loyer_a_un_mois_propose`, `loyer_a_un_mois_et_un_jour_ecarte`,
  `facture_ordinaire_a_deux_jours_ecartee`, `borne_mensuelle_sql_et_rust_d_accord` (F et D sur les fins de mois,
  29 février compris), `decembre_ouvert_passe_avant_janvier`.
- **`kesh-db`**, `tests/grouped_settlements.rs` et `tests/reconciliation_group_candidates.rs` :
  `groupe_decembre_et_janvier`, `candidats_du_groupe_portent_le_loyer_a_venir`, `fournisseur_inchange`.
- **Concurrence** : `deux_reglements_anticipes_du_meme_loyer` — fiche et rapprochement ensemble : un seul aboutit.
- **`kesh-api`**, `tests/reconciliation_e2e.rs`, `reconciliation_group_e2e.rs`, `invoice_echeancier_e2e.rs` :
  acceptation, `tolerance_months`, `settlementAllowedFrom` dans le détail et la liste. Les tests existants gardent leurs
  attentes.
- **Migration**, `tests/migrations_upgrade_path.rs` : une base peuplée d'une facture payée la veille de sa date passe ;
  SQL de retour exécuté.
- **Vitest** : `SettleInvoiceDialog.test.ts` (borne, phrase, facture ordinaire inchangée), `failed-proposal-label.test.ts`.
- **Playwright** : `reconciliation-rent-advance.spec.ts` — loyer du 1er proposé pour un paiement du 27, accepté.

| Mutation | Test qui rougit |
|---|---|
| M1 : `=` au lieu de `<=>` dans le `CHECK` | `check_refuse_une_facture_ordinaire_deux_jours_avant` |
| M2 : condition de TVA retirée | `settle_loyer_imposable_garde_un_jour` |
| M3 : genre de facture ignoré dans la requête | `facture_ordinaire_a_deux_jours_ecartee` |
| M4 : `D + 1 mois` au lieu de `F − 1 mois` | `borne_mensuelle_sql_et_rust_d_accord` |
| M5 : garde groupée inchangée | `groupe_decembre_et_janvier` |
| M6 : tolérance étendue à la perte | `perte_sur_loyer_garde_un_jour` |
| M7 : écriture datée de la facture | `loyer_anticipe_a_cheval_sur_deux_exercices` |

## Recette visuelle

Données inventées, thème clair, hors du dépôt : dialogue de règlement d'un loyer (phrase visible), date trop ancienne
refusée, facture ordinaire inchangée ; ligne de rapprochement d'un loyer à venir.

## Tâches

- [ ] **T0 — Départ** : relire la 80-5a livrée. Éprouver sur la MariaDB du dépôt que `INTERVAL 1 MONTH` et `<=>` sont
  admis dans un `CHECK`, et que `chrono` et MariaDB ramènent les fins de mois au même jour. Réponse du contributeur ?
- [ ] **T1 — Tests rouges** ; commit.
- [ ] **T2 — Migration** (AC-1) et ses suites : en-tête (non breaking, `min_required` inchangé), SQL de retour, qui
  échoue s'il existe un loyer payé plus d'un jour d'avance (à dire en en-tête), empreinte `migrations.sha384`, squash,
  `test_schema_guard.rs`, ligne d'audit et ses deux totaux (P5), sites positionnels relus (P6), DDL seul, rien au registre
  des rejeux (P7). La migration publiée de 2026-04 ne se touche pas (P8). Commit.
- [ ] **T3 — Règle et dépôt** (AC-2 à AC-7) ; commit.
- [ ] **T4 — Routes, refus, réponses, guide de l'API** (AC-8, AC-9) ; commit.
- [ ] **T5 — Écran et textes** (AC-10) ; compteur `sitesTotal` ; commit.
- [ ] **T6 — Manuel** (`.tex` seulement, marqueurs à la suite du plus grand). `reconciliation-bancaire.tex` : le
  § « Une facture datée de plus d'un jour après le paiement… » et l'algorithme ; `facturation.tex` : la règle marquée
  `R421` ; `faq-et-depannage-utilisateur.tex` : l'entrée des factures non proposées ; `factures-recurrentes.tex` : une
  sous-section « Un loyer payé d'avance ». Règles visibles :
  un mois d'avance, facture validée seulement ; les autres factures, un jour ; un loyer imposable, un jour ; la facture
  doit être validée **avant** le rapprochement ; décembre impayé passe avant janvier ; l'écriture porte la date du
  paiement ; le client et le compte débiteurs sont créditeurs dans l'intervalle ; au bouclement, le bilan montre un
  débiteur négatif, et l'écriture à passer si le montant compte ; relevé importé après la clôture : refus ; une perte ne
  s'anticipe pas ; une facture de loyer écrite à la main n'a pas cette tolérance.
- [ ] **T7 — Mutations** M1 à M7, recette visuelle.
- [ ] **T8 — Gates** : base remise à zéro, gate complet même en cours de boucle (`kesh-db`), E2E complet au dernier
  commit de code, Dev Agent Record, push de la branche `story/…`.

## Dev Notes

- **Sauvegarde, import, export, audit** : aucune table ni colonne ne change. Une sauvegarde plus ancienne respecte le
  nouveau `CHECK`, plus large. Une sauvegarde neuve est refusée par une version antérieure, comme toujours.
- **Angles morts assumés** : une facture de loyer saisie à la main n'a pas de `lease_kind` ; un bail trimestriel garde un
  mois d'avance, non trois ; un rappel annulé entre proposition et acceptation, comme aujourd'hui ; un taux ajouté par
  dévalidation puis revalidation est impossible une fois la facture réglée.
- **À la fusion avec les Epics 86 et 87** : jouer un loyer exonéré codé, payé d'avance, en contre-prestations reçues.
  `transfert_du_reglement_in_tx` écrit alors un transfert de base sans impôt à la date du paiement.
- **Périmètre exclu** : référence structurée, paiement partiel proposé (116-2a), choix entre loyers (116-2b), écriture
  transitoire, tolérance élargie aux factures ordinaires.

### Écarts entre l'epic et le code

1. L'epic 80 comptait un texte de rapprochement ; il faut aussi le dialogue de la fiche, plus strict que le serveur.
2. L'epic 80 parlait d'un seul `CHECK` ; quatre gardes du code portent la même règle.
3. Le `CHECK` décrit par le modèle (§ 4.2) laisserait passer toute facture ordinaire s'il s'écrivait avec `=`.

## Questions

- **Q1 (Project Lead)** — Écriture transitoire au bouclement ? **Recommandation : non**, une explication au manuel.
- **Q2 (contributeur de la TVA)** — Les trois questions du fichier d'epic. Repli : AC-2.

## Notes de version

- Un loyer peut être réglé, et proposé au rapprochement, jusqu'à un mois avant la date de sa facture, si celle-ci est
  validée et sans TVA. Les autres factures gardent leur tolérance d'un jour.
- API : champ `settlementAllowedFrom` dans les réponses de facture ; `tolerance_months` dans le refus d'un règlement trop
  précoce d'un loyer.
- ⚠️ Une migration : sauvegarde complète avant la mise à jour.

## Change Log

- 2026-12-26 — Fiche rédigée.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
