# Story 67-1a : Frais de rappel comptabilisés à l'envoi, le serveur (#401)

Status: drafted (refonte D24 du 2026-11-30 ; validation à reprendre depuis la P1)

*Fiche fille de la [67-1](67-1-frais-de-rappel.md). Epic 67, priorité **P1** (#401). **Réécrite le 2026-11-30 selon D24** (frais comptabilisés dès l'envoi du rappel) : la version précédente (comptabilisation à l'encaissement, validation close le 2026-11-30) est au commit `ecae65e7a` et ses rapports de validation P1 à P7 y restent lisibles ; ils ne portent plus sur ce texte. **Migration : oui, non breaking.** Suites : [67-1c](67-1c-frais-de-rappel-dus.md) (frais restés dus : abandon, paiement des frais seuls, D21, D22), [67-1b](67-1b-frais-de-rappel-ecran.md) (écran, manuels, notes de version). Modules de production : `kesh-db`, `kesh-api`, `kesh-qrbill`, `kesh-i18n` (**quatre**, sous la borne de cinq : pas de découpage, voir § *Splitting*).*

## Story

En tant que comptable qui envoie un rappel avec des frais, je veux que Kesh **passe les frais en écriture le jour de l'envoi** — créance du client au débit, produit des frais au crédit — et que le paiement du client, facture puis frais, **solde cette créance**, afin que mes livres portent ce que j'ai réclamé, et que l'encaissement ne crée plus de produit à lui seul.

## Décisions en vigueur

D24 fait foi et remplace ce qu'elle désigne (fiche mère). Pour cette story :

- **D1 — TVA** : frais hors du champ de la TVA (art. 18 al. 2 let. i LTVA) ; l'écriture des frais n'a ni taux ni `vat_*`. Le rapport TVA lit les lignes de facture et les seuls soldes `write_off` (`crates/kesh-report/src/vat_report.rs:1-27`, `:301-354`) : l'écriture des frais n'y entre pas. Le manuel (67-1b) renvoie au comptable la déclaration éventuelle en non-contre-prestation (ch. 910 du décompte AFC).
- **D2 — compte de produit désigné par la société** : `company_dunning_settings.fee_income_account_id`. Il sert désormais **à l'envoi** (crédit de l'écriture des frais), plus à l'encaissement.
- **D24 — écriture à l'envoi** : à l'envoi d'un rappel portant des frais, une écriture **D créance du client / C produit des frais**, datée du jour de l'envoi ; **une écriture par rappel portant des frais**. À l'encaissement, le paiement solde **d'abord la facture (D9), puis la créance des frais** ; aucun produit à l'encaissement. Annulation d'un rappel dont les frais ne sont pas encaissés : contre-passation de l'écriture des frais, **datée de l'écriture d'origine, exercice clos refusé** (règle de la v0.21.0, `CancellationDating::OriginDate`, `crates/kesh-db/src/repositories/journal_entries.rs:3197-3209`). Remplace D3 (écriture à l'encaissement) et la ligne de produit du règlement.
- **D4 (revu par D24)** : un paiement au-delà du reste dû, borné par les **frais ouverts**, solde la créance des frais à concurrence ; le solde des frais reste une **créance ouverte** (67-1c), jamais une perte d'office.
- **D6 (H2)** : la proposition automatique du rapprochement n'accepte que le montant **exact** : reste dû, ou reste dû plus les frais ouverts (à l'arrondi près). Un paiement intermédiaire ne passe que par le règlement manuel.
- **D9 — imputation** : tout paiement ≤ reste dû s'impute d'abord sur la facture ; seul l'excédent va à la créance des frais, borné par les frais ouverts. Le manuel (67-1b) cite l'art. 85 al. 1 CO comme faculté du créancier que Kesh ne pratique pas.
- **D10 — QR du rappel** : reste dû arrondi **plus les frais ouverts**, même référence que la facture.
- **D12 — refus d'annuler un rappel dont les frais sont encaissés** (`REMINDER_FEE_COLLECTED`), version prudente confirmée le 2026-11-30 : tant que `Σ invoice_settlements.fee_amount > 0` sur la facture, aucun de ses rappels non annulés ne s'annule ; on annule d'abord l'encaissement.
- **D17 — message libre de la QR du rappel** : « Rappel N de la facture X », référence inchangée.
- **D25 — remise en brouillon refusée** (Project Lead, 2026-11-30) : une facture qui a un rappel non annulé portant des frais comptabilisés ne peut pas être remise en brouillon ; on annule d'abord ses rappels (contre-passation des frais). Code constant, AC 13.
- **D7** : aucune installation connue n'a émis de rappel (constat du Project Lead) ; aucun rattrapage des rappels antérieurs (voir *Rappels antérieurs à la migration*).
- **Hors de cette story** : frais restés dus, abandon, paiement des frais seuls, D21, D22 → [67-1c](67-1c-frais-de-rappel-dus.md) ; D18 (imputation par niveau confirmée) → #1810 ; D19 (paiement croisé) → issue à ouvrir (§ *Hors périmètre*).

## Ce que devient le travail déjà fait (branche `story/67-1a-frais-de-rappel-serveur`, tête `c4b822627`)

Le worktree `kesh-67-1a` n'est pas modifié par cette refonte ; le développement repart de cette branche.

| Élément | Sort | Ce qui change |
|---|---|---|
| Migration `20261130000001_dunning_fee_collection.sql` (`fee_income_account_id`, `invoice_settlements.fee_amount`) | **se change** | Non appliquée hors des bases jetables : elle se **réécrit** (P8 ne vaut que pour une migration appliquée ; vérifier au T0 qu'aucune base persistante, E2E compris, ne l'a vue, sinon nouvelle migration). Elle gagne `invoice_reminders.fee_journal_entry_id BIGINT NULL` (FK `journal_entries`, index) ; commentaire d'en-tête réécrit (le compte sert à l'envoi). |
| `classify_payment` avec les frais | **se garde** | Le paramètre `fees` devient les **frais ouverts** (`open_fees`), non plus `sum_fees_deduped` ; `SettlesWithFees { settled, fee }` inchangé. |
| `settlement_journal_lines` à quatre lignes | **se change** | La quatrième ligne crédite la **créance** (compte de la facture), non plus le produit ; l'arrondi garde son compte. Plus de `FeeLine.account_id` vers le produit. |
| `sum_fees_deduped` | **se change** | Même forme (dédoublonnage par niveau, `cancelled_at IS NULL`, exécuteur générique), plus le filtre `fee_journal_entry_id IS NOT NULL` : ne compte que les frais **comptabilisés**. Il donne `F_posé` ; `open_fees = F_posé − Σ fee_amount` (67-1c retranche les abandons). |
| Garde H1 aux deux sites (`get_proposals`, `load_rule_mask`) | **se garde** | La borne haute lit `open_fees` au lieu de `F` ; tests e2e de `c4b822627` (non exécutés) à relire avec ce `F`. |
| `cancel_guarded_in_tx` | **se change** | Garde D12 et ordre des verrous gardés ; il gagne la **contre-passation** de l'écriture des frais (rappel non encaissé) et le refus de la réémission (règle *Réémission*). |
| Réglage du compte (lecture, écriture, contrôle), gardes des comptes désignés, export CSV, `.keshbackup` | **se garde** | Le contrôle du compte s'applique aussi au moment de l'envoi. |
| `GapAccountRole::DunningFeeIncome`, refus `DUNNING_FEE_ACCOUNT_NOT_CONFIGURED` dans `settle_invoice` | **se retire** de l'encaissement | Le contrôle du compte de produit migre vers l'envoi ; `settle_invoice` ne lit plus ce compte. Le code d'erreur se garde (envoi). |
| `invoice_settlements.fee_amount` | **se garde** | Sens précisé : la part du paiement qui solde la **créance des frais** (non plus un produit). |

## Constats au code (lus le 2026-11-30, `kesh-67-1` à `5f569f584`)

- **Trois chemins d'envoi créent un rappel**, tous par `invoice_reminders::insert_in_tx` (`crates/kesh-db/src/repositories/invoice_reminders.rs:136`) :
  1. **E-mail unitaire** `send_reminder` (`crates/kesh-api/src/routes/invoice_email.rs:467`) : verrou bref et gardes pré-SMTP (`:503-532`), rendu, **SMTP** (`:590`), puis enregistrement **best-effort** `record_reminder_email` (`:593`, fonction `:640`, transaction propre, `sent_at = Utc::now()` `:667`, commit `:692`) ; un échec après l'envoi rend `ReminderSentButNotRecorded` ou `ReminderSentButInvoiceGone`.
  2. **E-mail par lot** `send_reminder_batch` (`:1112`) → `send_one_batch_reminder` (`:1195`) : mêmes étapes (SMTP `:1357`, `record_reminder_email` `:1363`), erreurs par facture dans `failed[]` (pattern batch) ; date du jour lue une fois par le lot (`state.horloge.aujourd_hui()`, `:1160`).
  3. **Rappel manuel** `record_manual_reminder` (`crates/kesh-api/src/routes/dunning_reminders.rs:255`) : `sent_at` fourni par le client (passé seulement, borné `:267-272`), verrou facture `:295`, insertion `:305`, une seule transaction, sans SMTP.
- **Créer une écriture** : `journal_entries::create_in_tx` (`crates/kesh-db/src/repositories/journal_entries.rs:424`), dans la transaction de l'appelant ; `enforce_postable = false` pour les flux automatiques (doc `:409-418`), exercice pré-validé par l'appelant (`fiscal_years::find_open_covering_date`, `fiscal_years.rs:1016`), modèle : `settle_invoice` (`invoice_settlements_write.rs:363-385`).
- **Compte de créance** : `invoice_settlements::sale_receivable_account` (`invoice_settlements.rs:602`), lu sur l'écriture de vente ; c'est le compte que le lettrage de la pièce regroupe (`letterings.rs:1576-1579`).
- **Contre-passer au titre d'un propriétaire** : `reverse_owned_in_tx` (`journal_entries.rs:3174`) avec une `ReversalAuthority` (`:3121`, une variante par geste) et `CancellationDating::OriginDate` (`:3197-3209`, exercice clos → refus). **Propriété des écritures** : `DocumentKind` (`:2633`) et `document_owners` (`:2798`) ; une écriture sans propriétaire se modifie et se contre-passe à la main.
- **Lettrage de la pièce** : `discover_invoice_document` (`letterings.rs:1553`) réunit l'écriture de vente, les règlements et les avoirs, sur le compte de créance ; la synchronisation s'abstient si la somme n'est pas nulle (`:1771-1773`). Sans l'écriture des frais, une facture payée `R + F` laisserait un groupe déséquilibré (crédit des frais sans débit).
- **Annulation d'un rappel** : `cancel_reminder` (`dunning_reminders.rs:347`, Administrateur) ne verrouille pas la facture sur `main` ; `cancel_guarded_in_tx` (branche) le fait.
- **QR du rappel** : `reminder_amounts` (`invoice_pdf_service.rs:228`) lit `amount_due`, `amount_settled` et `sum_fees_deduped_excluding` (`:242`) ; `ReminderAmounts.fees` « ⛔ Jamais dans la QR » (`:198-201`) ; QR au reste dû (`:455-466`) ; message `format!("{qr_message_prefix} {n}")`, `take(140)` (`:479-482`) ; avertissement jumeau `crates/kesh-qrbill/src/types.rs:174-177`. `{totalDue}` du texte vaut déjà reste dû + frais (`invoice_email.rs:238`).
- **Remise en brouillon** : `invoices::unvalidate` (`invoices.rs:1637`) refuse **toute** facture qui a un rappel, annulé compris (`SELECT id FROM invoice_reminders WHERE invoice_id = ? LIMIT 1`, `:1710-1723`, motif #260 : preuve du recouvrement), code `INVOICE_HAS_REMINDERS` (`kesh-db/src/errors.rs:509,535`) ; test de dépôt `invoices.rs:5104-5135` ; `crates/kesh-api/tests/invoice_unvalidate_e2e.rs` n'a aucun cas de rappel.
- **Avoir** : refusé dès qu'un règlement existe (`credit_notes.rs:414-430`) ; possible sur une facture rappelée non payée.
- **Contrainte** : `chk_invoice_settlements_amount_positive CHECK (amount > 0)` (squash `test-schema/0001_schema_squash.sql:869`) : un paiement des seuls frais sur une facture soldée ne s'écrit pas sans la changer (67-1c).

## Règles

**Écriture des frais à l'envoi (D24).** Dans la transaction qui insère le rappel, si le rappel **porte des frais à comptabiliser** (`fee_amount > 0` et pas de réémission, voir plus bas) :
- `NewJournalEntry { journal: Journal::Ventes, entry_date: jour de l'envoi, description: "Frais de rappel N — facture X", project_id: celui de la facture, lignes: D créance (sale_receivable_account) fee / C produit (fee_income_account_id) fee }`, par `journal_entries::create_in_tx(…, enforce_postable = false)` ; `invoice_reminders.fee_journal_entry_id` reçoit l'id ; audit `invoice.reminder_sent` enrichi de `feeJournalEntryId`.
- **Jour de l'envoi** : e-mail, `kesh_core::horloge::jour_suisse` de l'instant écrit dans `sent_at`, ou la date du jour lue une fois par la route (`state.horloge.aujourd_hui()`, inventaire de `kesh-api/tests/date_du_jour_garde.rs` à tenir) — **une seule** des deux, au choix du T0, écrite ; manuel : `body.sent_at.date()`, la date que la garde `borner` contrôle déjà.
- **Contrôles avant tout envoi** (pré-SMTP pour l'e-mail, sous le verrou bref de `:503-532` et de `send_one_batch_reminder`) : compte de produit désigné (`DUNNING_FEE_ACCOUNT_NOT_CONFIGURED`), actif, imputable, CHF, différent de la créance (`refuse_if_claim_account`) ; exercice **ouvert** couvrant le jour de l'envoi (`FISCAL_YEAR_INVALID`) ; verrou de période (`PERIOD_LOCKED`). Lot : chaque refus va dans `failed[]` (`error_code` constant, `invoice_id`), 200. *Motif : un e-mail parti ne se rappelle pas ; tout refus de l'écriture doit tomber avant le SMTP.*
- **Après le SMTP**, l'écriture s'écrit dans la transaction de `record_reminder_email`, avec le rappel : les deux ou rien. Un refus à ce stade (exercice clos entre-temps) retombe dans `ReminderSentButNotRecorded` (chemin existant) ; l'utilisateur enregistre alors un rappel manuel, qui porte l'écriture.
- Rappel **sans frais** (`fee_amount = 0`) : aucune écriture, aucun compte exigé.
- **Propriétaire** : l'écriture des frais appartient au rappel — `DocumentKind::Reminder` (`invoice_reminders.fee_journal_entry_id`), motif `OwnedByReminder`, ni modification ni contre-passation manuelle ; `ReversalAuthority::Reminder { reminder_id }` pour la seule annulation du rappel. La liste des propriétaires (`document_owners`) et sa garde se tiennent ; R5 : la ligne de créance est une ligne de pièce (`blocks_manual_lettering = true`).
- **Lettrage** : `discover_invoice_document` ajoute les écritures des frais des rappels **non annulés** ; une facture et ses frais entièrement réglés se lettrent ensemble ; frais ouverts → pas de lettrage de la pièce (poste ouvert, ce qui est vrai). Une écriture contre-passée et son inverse se lettrent par la contre-passation (`reversal`), comme aujourd'hui.

**Réémission d'un niveau.** Une réémission (même niveau, rappel non annulé existant, autorisée aujourd'hui) **ne porte pas d'écriture** : le niveau est déjà réclamé ; son instantané `fee_amount` reprend celui du rappel qui porte l'écriture (le montant annoncé au client ne change pas avec la configuration). Invariant : **au plus un rappel non annulé porteur d'écriture par niveau**. Annuler le porteur tant qu'une réémission non annulée du niveau existe est refusé (`REMINDER_FEE_CARRIED_BY_LEVEL`) : on annule d'abord les réémissions (sans écriture). Un niveau réémis après l'annulation de son porteur reçoit une nouvelle écriture.

**Frais posés et ouverts.** `F_posé` = `sum_fees_deduped` filtré (`fee_journal_entry_id IS NOT NULL`, `cancelled_at IS NULL`) ; `open_fees = F_posé − Σ invoice_settlements.fee_amount` (jamais négatif ; la 67-1c retranche les abandons dans la **même** fonction, seule lecture partagée par la QR, le règlement et le rapprochement).

**Rappels antérieurs à la migration (D7).** Un rappel non annulé à frais sans écriture (`fee_journal_entry_id IS NULL`) n'entre pas dans `F_posé` : ses frais restent hors des livres, hors de la QR et hors de l'encaissement, comme avant. Aucun rattrapage ; une ligne des notes de version (67-1b). Test : un tel rappel ne gonfle ni la QR ni la borne du règlement.

**Encaissement (D9, D24).** `classify_payment(P, R, open_fees)` (`R` brut, `A = arrondi(R)`) :
1. `P = A ≠ R` : règlement au brut + ligne d'arrondi (inchangé).
2. `P ≤ R` : ordinaire (inchangé) ; frais toujours ouverts.
3. `R < P ≤ A + open_fees` hors cas 1 : `SettlesWithFees { settled = R, fee = P − A }` (manuel seulement au-delà de l'exact, D6).
4. Arrondi et frais ensemble : quatre lignes — D contrepartie `P` ; C créance `R` brut ; ± arrondi ; **C créance `fee`**. Équilibrée, sans ligne à zéro.
5. `P > A + open_fees` : `Overpayment`, refus inchangé.
`invoice_settlements.fee_amount = fee` ; `amount = R` ; `paid_at` reste la projection du reste dû de la **facture** à zéro (une facture « payée » peut garder des frais ouverts : 67-1c). Le règlement verrouille la facture puis ses rappels (`lock_for_invoice_in_tx`) et lit `open_fees` sous ce verrou. **Aucune ligne de produit** ; `settle_invoice` ne lit plus `fee_income_account_id`.

**Rapprochement (D6, H1).** Candidat exact : `R` ou `R + open_fees` (bande de l'arrondi au centime seul pour `R + open_fees` ; la tolérance de 5 centimes ne s'y applique pas) ; `open_fees` lu par **jointure** (`repositories/reconciliation.rs:660-662`). Garde H1 aux deux sites (`get_proposals`, `routes/reconciliation.rs:1291-1303` ; `load_rule_mask`, `:493-543`) pour `R < P < R + open_fees` ; filtre **dans** la requête, avant le `LIMIT 50`. `accept_one_invoice` : montant hors des deux exacts → `failed[]`, 200. Règlement groupé (`grouped_settlements.rs`) : **inchangé**, il ne touche pas aux frais (son excédent va au compte choisi). Rattachement (`reconciliation_link.rs:152-197`) et annulation de rapprochement (`reconciliation_cancel.rs`) : contre-passation entière du règlement, frais compris (la créance des frais redevient ouverte).

**Annulation d'un rappel (D24, D12).** `cancel_guarded_in_tx` : verrou facture puis rappels ; rappel déjà annulé → idempotent ; `Σ fee_amount > 0` → `REMINDER_FEE_COLLECTED` (D12) ; porteur avec réémission non annulée → `REMINDER_FEE_CARRIED_BY_LEVEL` ; sinon, si `fee_journal_entry_id` est posé : `reverse_owned_in_tx(…, ReversalAuthority::Reminder { reminder_id }, CancellationDating::OriginDate)` — exercice de l'origine clos → `FISCAL_YEAR_CLOSED`, période verrouillée → `PERIOD_LOCKED`, rien n'est annulé ; puis `cancelled_at`, `invoices.version + 1`, audit `invoice.reminder_cancelled` avec `reversalEntryId`. Le tout dans une transaction.

**Remise en brouillon (D25, décidée le 2026-11-30).** Refus tant que la facture a un rappel **non annulé** portant des frais comptabilisés ; on annule d'abord les rappels, ce qui contre-passe leurs frais. **Au code, ce refus est déjà tenu, par une garde plus large** : `unvalidate` refuse toute facture qui a **un rappel, même annulé ou sans frais** (`INVOICE_HAS_REMINDERS`, code constant, `invoices.rs:1710-1723`, motif #260 : la cascade effacerait la preuve du recouvrement). D25 est donc satisfaite sans code neuf : la story livre le test (AC 13), et la garde #260 reste en place (elle n'est pas assouplie aux rappels annulés : D25 ne le demande pas). **Point signalé au Project Lead** : la fin de D25 (« puis la facture ») ne vaut, avec la garde #260, que pour l'annulation par avoir (possible tant qu'aucun règlement n'existe, `credit_notes.rs:414-430`), non pour la remise en brouillon, refusée même après l'annulation des rappels. Assouplir #260 serait un changement de règle à part, hors de cette story.

**Avoir sur une facture rappelée non payée** : l'avoir annule le TTC ; les frais posés restent une créance ouverte (abandon : 67-1c). Point signalé au Project Lead (le comportement attendu n'est pas décidé ; aucun code neuf ici).

**QR du rappel (D10, D17).** `ReminderAmounts.fees` = `open_fees` **après** l'envoi (frais ouverts + frais que cet envoi comptabilise, 0 pour une réémission) ; QR = `A + fees` ; même référence ; message « Rappel N de la facture X » (niveau porté dans `ReminderAmounts`, préfixe traduit dans les quatre locales, 140 caractères sans couper le numéro). Avertissements « ⛔ Jamais dans la QR » retirés (`invoice_pdf_service.rs:198-201`, `kesh-qrbill/src/types.rs:175-178`). `check_amounts_unchanged` (`invoice_email.rs:1078`) compare les frais de l'aperçu à ceux de l'envoi : inchangé.

**Pattern batch** : `send_one_batch_reminder` et `accept_one_invoice` rendent chaque refus propre à une facture dans `failed[]`, 200 ; aucun `unreachable!()`.

## Migration

Une migration non breaking (réécriture de `20261130000001_dunning_fee_collection.sql` si elle n'a touché aucune base persistante, sinon une nouvelle) :
- `company_dunning_settings.fee_income_account_id BIGINT NULL` + FK (gardé) ;
- `invoice_settlements.fee_amount DECIMAL(19,2) NOT NULL DEFAULT 0` + `CHECK (fee_amount >= 0)` (gardé) ;
- **`invoice_reminders.fee_journal_entry_id BIGINT NULL`** + FK `journal_entries(id)` (sans cascade) + index.
DDL seul. Contrôles : P1 à P4 (ajouts, pas de bump) ; **P5** (ligne et deux totaux de `docs/migrations-idempotence-audit.md`, recomptés) ; **P6** (`grep -rn "migrations.len()\|apply_migrations_up_to" crates/`, chaque site inspecté) ; **P7** (aucune donnée écrite) ; **P8** (contrôle sur base persistante). Export CSV (`serialize_company_dunning_settings_csv` `csv_tables.rs:1013`, `serialize_invoice_settlements_csv` `:1544`, et l'export des rappels, à localiser au T0), `.keshbackup` : colonnes nullables ou à défaut, import d'une sauvegarde 0.22.0 sans elles (`import_sauvegarde_0_22_0_sans_colonnes_frais`, `crates/kesh-api/tests/admin_full_import_e2e.rs`) ; ordre de `TABLES_TO_TRUNCATE` (`backup.rs:127-128`) relu : `invoice_reminders` référence désormais `journal_entries`. Schéma de test `crates/kesh-db/test-schema/` et `test_schema_guard.rs` tenus. Release `b` : sauvegarde d'avant la mise à jour en tête des notes.

## Critères d'acceptation

1. **Écriture à l'envoi, trois chemins** (e-mail unitaire, lot, manuel) : rappel à frais `f` → une écriture `D créance f / C produit f`, journal Ventes, datée du jour de l'envoi (manuel : date fournie), `fee_journal_entry_id` posé, même transaction que le rappel ; rappel sans frais → aucune écriture. Un test par chemin.
2. **Refus avant envoi** : compte non désigné, inactif, non imputable, en devise, égal à la créance ; exercice absent ou clos ; période verrouillée → refus **avant le SMTP** (le faux mailer n'a rien envoyé), aucun rappel, aucune écriture ; lot : `failed[]` par facture, 200, les autres factures du lot passent.
3. **Propriété** : l'écriture des frais refuse modification, suppression et contre-passation manuelles (`OwnedByReminder`) ; sa ligne de créance n'est pas lettrable à la main.
4. **Réémission** : sans écriture ; instantané égal au porteur ; `F_posé` inchangé ; annulation du porteur avec réémission non annulée → `REMINDER_FEE_CARRIED_BY_LEVEL` ; après annulation des réémissions puis du porteur, nouvel envoi du niveau → nouvelle écriture.
5. **`sum_fees_deduped` filtré** : niveau réémis compté une fois ; rappel annulé écarté ; rappel antérieur sans écriture écarté. Mutations déclarées : (m1) retrait du `GROUP BY level_number` ; (m2) retrait de `cancelled_at IS NULL` ; (m3) retrait de `fee_journal_entry_id IS NOT NULL` → test rouge.
6. **Encaissement** : (i) `P < R` ordinaire, frais ouverts inchangés ; (ii) `F < R`, `P = F` : paiement partiel de la facture ; (iii) `P = R` : facture payée, frais ouverts (créance), aucune écriture de plus ; (iv) `P = R + open_fees` : écriture D banque `P` / C créance `R` / C créance `open_fees`, `fee_amount` posé, **aucune ligne de produit**, facture et frais lettrés ensemble ; (v) `R < P < R + open_fees` (manuel) : `fee_amount = P − A`, solde des frais ouvert ; (vi) `F > R` (`R = 5`, `F = 20`, `P = 20`) : 5 à la facture, 15 aux frais ; (vii) arrondi et frais ensemble : quatre lignes, équilibrée, sans ligne à zéro ; (viii) `P > A + open_fees` : refus. Produit des frais au grand livre = somme des rappels, **jamais** augmenté par un encaissement.
7. **Annulation du règlement** (fiche et rapprochement) : contre-passation entière datée de l'origine ; `open_fees` remonte ; le rappel redevient annulable.
8. **Annulation d'un rappel non encaissé** : contre-passation de l'écriture des frais datée de l'écriture d'origine ; exercice de l'origine clos → `FISCAL_YEAR_CLOSED`, rien n'est annulé ; `invoices.version` monte ; audit avec l'écriture inverse ; la QR suivante ne porte plus ces frais.
9. **D12** : `Σ fee_amount > 0` → tout rappel non annulé de la facture refusé (`REMINDER_FEE_COLLECTED`), un test par niveau ; verrous facture puis rappels.
10. **Rapprochement** : `R` et `R + open_fees` exacts proposés ; intermédiaire jamais ; test A + B (A de 100, frais 20 ; B de 15 ; paiement de 115 : pas « A + 15 de frais ») ; **H1** aux deux sites, test du `LIMIT 50` construit (50 factures plus tôt exigibles hors de leur propre bande, cible en 51ᵉ ; mutation : filtre après le `LIMIT` → rouge) ; règlement groupé inchangé ; rattachement à un règlement à frais (L4).
11. **QR du rappel** : `A + open_fees` après l'envoi, même référence, message « Rappel N de la facture X » (quatre langues, numéro long, 140 caractères) ; golden avant/après ; paiement exact via cette QR proposé et soldant facture et frais ; QR d'un rappel antérieur (`R + F1`) payée après le niveau 2 : non proposée (D6).
12. **Réglages, export, sauvegarde** : compte désigné gardé à l'archivage et au passage en devise ; export CSV des trois colonnes ; import d'une 0.22.0.
13. **Remise en brouillon (D25)** : facture avec un rappel non annulé à frais comptabilisés → refus `INVOICE_HAS_REMINDERS` (409, code constant), facture, rappel et écriture des frais inchangés ; après l'annulation du rappel (frais contre-passés), le refus demeure (garde #260, non assouplie). Test e2e dans `crates/kesh-api/tests/invoice_unvalidate_e2e.rs` ; mutation déclarée : retrait de la garde (3) de `unvalidate` → test rouge.
14. **TVA** : le décompte de TVA d'une période avec rappels à frais est inchangé (D1).

## Tâches

- **T0** — Relire les constats ; vérifier qu'aucune base persistante n'a appliqué `20261130000001` (sinon nouvelle migration) ; choisir et écrire la source du jour de l'envoi (e-mail) ; localiser l'export des rappels ; `grep` du symptôme (`#401`, `frais de rappel`, `REMINDER_FEE`, `Jamais dans la QR`, `fee_income`) sur code, i18n des quatre locales, manuels.
- **T1** — `kesh-db` : migration ; `fee_journal_entry_id` (entité, insertion) ; `sum_fees_deduped` filtré et `open_fees` ; `DocumentKind::Reminder`, `OwnedByReminder`, `ReversalAuthority::Reminder` ; lettrage (`discover_invoice_document`) ; `classify_payment`/`settlement_journal_lines` (ligne de frais à la créance) ; `settle_invoice` sans compte de produit ; `cancel_guarded_in_tx` (contre-passation, réémission) ; tests (AC 3 à 9, mutations).
- **T2** — `kesh-api` : contrôles pré-SMTP et écriture dans `record_reminder_email` et `record_manual_reminder` ; lot (`failed[]`) ; rapprochement (`open_fees`, H1, `accept_one_invoice`) ; tests e2e (AC 1, 2, 10, 13) ; export, `.keshbackup` (AC 12).
- **T3** — `kesh-api` + `kesh-qrbill` : QR à `A + open_fees`, message D17, avertissements retirés, golden (AC 11).
- **T4** — `kesh-i18n` : messages de `DUNNING_FEE_ACCOUNT_NOT_CONFIGURED`, `REMINDER_FEE_COLLECTED`, `REMINDER_FEE_CARRIED_BY_LEVEL`, `OwnedByReminder`, préfixe « Rappel N de la facture X », quatre locales.

## Splitting

Quatre modules de production (`kesh-db`, `kesh-api`, `kesh-qrbill`, `kesh-i18n`) : sous la borne de cinq, **pas de découpage**. Si la validation recycle ses défauts (signal de la règle), le seul découpage livrable est : (a) écriture à l'envoi, annulation, propriété, lettrage (seule, elle laisse la QR au reste dû et l'encaissement inchangé : frais au bilan, payables plus tard ; livrable) ; (b) encaissement, QR, rapprochement (dépend de (a), jamais livrée sans elle : une QR à `R + F` sans encaissement des frais renverrait les paiements à la règle d'affectation, H1). **Vendredi 2026-12-04** : la story n'est sortable que si elle est close et fusionnée à la coupure ; sinon, release dédiée la semaine suivante (P1, D24).

## Hors périmètre

- Frais restés dus, abandon (écriture), paiement des frais seuls, D21, D22 : [67-1c](67-1c-frais-de-rappel-dus.md).
- D18, imputation des frais par niveau confirmée par l'utilisateur : #1810.
- D19, paiement croisé avec le rappel : **issue à ouvrir** (par l'orchestrateur, sur accord du Project Lead). En attendant, le geste existe : annuler le rappel (frais non encaissés), ce qui contre-passe ses frais, ou les abandonner (67-1c).
- Écran, réglage du compte à l'écran, manuels, notes de version : [67-1b](67-1b-frais-de-rappel-ecran.md).

## Change Log

- 2026-11-29 — Validation P1 (Opus) : 0/2/6/4, remédiée ; découpée (D8).
- 2026-11-30 — Validations P2 à P7 sur le modèle de l'encaissement ; découpage D15 ; validation close (`ecae65e7a`). Tendance : P1 0/2/6/4 → P2 0/1/3/5 → P3 0/0/5/5 → P4 0/0/5/4 → P5 0/0/2/3 → P6 ciblée 0/0/1/0 → P7 ciblée 0/0/0/0. Rapports au commit `ecae65e7a`.
- 2026-11-30 — **Refonte D24** : frais comptabilisés à l'envoi (trois chemins d'envoi, contrôles pré-SMTP, écriture propriété du rappel, lettrage), encaissement qui solde la créance des frais sans produit, annulation d'un rappel par contre-passation datée de l'origine, réémission sans écriture (`REMINDER_FEE_CARRIED_BY_LEVEL`), `sum_fees_deduped` filtré sur les frais comptabilisés, colonne `invoice_reminders.fee_journal_entry_id`, remise en brouillon (D25, décidée le 2026-11-30 : refus déjà tenu par la garde #260, plus large ; AC 13 et test). Tableau de ce qui se garde, se change et se retire de la branche `c4b822627`. Statut `drafted` ; validation à reprendre depuis une P1 complète.
