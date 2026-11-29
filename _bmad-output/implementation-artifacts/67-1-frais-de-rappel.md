# Story 67-1 : Comptabiliser les frais de rappel encaissés (#401)

Status: ready-for-dev

*Fiche créée le 2026-11-29, Epic 67 « Écritures justes, suite ». Priorité **P1** (#401, reclassée par le Project Lead le 2026-11-26). **Non validée** : elle doit passer la validation (P1 à P-n) avant tout développement. Migration : **probable** (voir D4), à confirmer par le Project Lead. Les décisions D1 à D6 sont des **propositions** ; les questions Q1 à Q4 attendent le Project Lead.*

## Story

En tant que comptable dont le client paie le montant d'un rappel, frais compris, je veux que Kesh **enregistre le paiement en entier** — le reste dû soldé, les frais en produit — afin que le produit encaissé ne reste ni refusé ni saisi à la main hors des règlements.

## Constats au code (lus, non supposés)

**C1 — Où naissent les frais.**
- Le montant est configuré par niveau : `dunning_levels.fee_amount DECIMAL(7,2)`, borné 0..10'000 (`20260714000001_dunning_config.sql`, table `dunning_levels`). **Aucun compte de produit** n'existe dans `dunning_levels`, `company_dunning_settings` (seulement `grace_period_days`, `seeded_at`) ni `company_invoice_settings` (seuls `default_bank_fees_account_id` et le compte d'arrondi existent).
- Trace en base : un **instantané** `invoice_reminders.fee_amount` à chaque rappel (`repositories/invoice_reminders.rs:14,142-149`), écrit à l'envoi par e-mail (`routes/invoice_email.rs:646-666`) et au rappel manuel (`routes/dunning_reminders.rs:275,311`). Aucun appel à `journal_entries::` dans ces deux fichiers.
- Cumul : `invoice_reminders::sum_fees_deduped_excluding` (`invoice_reminders.rs:65-83`, `MAX(fee_amount)` par niveau, rappels annulés exclus), assemblé par `reminder_amounts` (`invoice_pdf_service.rs:229-257`) : `fees = autres niveaux + niveau envoyé`.
- Sur le courrier : `total_due = amount_due + fees` (`invoice_email.rs:386`), `fee_notice` (`:220`).
- Sur la QR : **jamais** — la QR porte `amount_due` seul (`invoice_pdf_service.rs:198-200,456-466` ; `kesh-qrbill/src/types.rs:175`), les frais sont une ligne à part du PDF (`ReminderPdf.fees`).

**C2 — L'encaissement : le chemin qui fausse les livres.**
1. Le client lit le courrier (« total dû » = reste + frais) et paie ce total.
2. Rapprochement : `reconciliation.rs:2932` classe le paiement avec `classify_payment(amount, due_before)` ; `paid > brut` → `PaymentAgainstDue::Overpayment` → `FailedProposal` `RECONCILIATION_OVERPAYMENT` (`:2934`). La proposition ne charge même pas la facture (`least_due_without_overpayment`, `invoice_settlements.rs:221`).
3. Règlement manuel : `settle_invoice` refuse pareil (`invoice_settlements_write.rs:311-322`, `DbError::InvalidInput("overpayment…")`).
4. Résultat : **rien n'est écrit à tort par Kesh** ; la transaction bancaire reste en attente (et bloque la clôture du compte bancaire, manuel utilisateur § relances) ; si le comptable la contourne (écriture manuelle, ou règlement au seul reste dû puis OD pour l'excédent), le produit n'entre dans les livres que par une saisie à la main, sans lien avec la facture ni le rappel. S'il solde la facture au seul reste dû et laisse l'excédent en attente, **la banque du grand livre est juste mais le relevé ne l'est pas, et le produit manque**. Le manuel décrit déjà ce défaut (`docs/manual/fr/user-manual.tex:2071,3965,4053`, renvoi à #401).
5. Une facture n'a pas de trop-perçu possible dans Kesh : il n'y a aucune écriture ni compte de trop-perçu.

## Décisions proposées

**D1 — Option recommandée : (b) l'écriture à l'encaissement, avec ventilation.** Un règlement peut dépasser le reste dû **d'un excédent borné par les frais cumulés non annulés** (`sum_fees_deduped_excluding` sur tous les niveaux). Une seule écriture : débit contrepartie (banque) du montant **payé** ; crédit créance du reste **réglé** ; crédit **compte de produit des frais** de l'excédent. S'appuie sur le patron existant de `settlement_journal_lines` (`invoice_settlements.rs:237`, ligne d'écart sur un compte désigné) et sur `settle_invoice`. Au rapprochement, la proposition accepte `reste dû` **ou** `reste dû + frais` (borne haute de `least_due_without_overpayment` élargie) ; tout paiement entre les deux ou au-delà reste `RECONCILIATION_OVERPAYMENT`.

**D2 — Pourquoi pas (a), l'écriture au moment du rappel (créance contre produit).** Elle comptabilise un produit **non encaissé** que le client peut ne jamais payer ; elle ajoute une créance hors de `amount_due` (dérivé des règlements, `invoice_settlements.rs:108,521`) donc hors de la QR et du rappel suivant ; elle exige de contre-passer à l'annulation d'un rappel (`cancel_reminder`, `dunning_reminders.rs:~360`) et de passer en perte à l'abandon. Elle déplace le défaut sans le fermer. **(c)** (écrire la différence en « trop-perçu » sur un compte de passage) laisse le produit à la main : écartée.

**D3 — TVA.** Aucune : les frais de rappel et intérêts moratoires ne sont pas une contre-prestation, art. 18 al. 2 let. i LTVA (note fiscale de #401). La ligne de produit n'a ni taux ni `vat_*`. À confirmer au code (T0) : `journal_entry_lines` d'un règlement ne porte pas de TVA. **Q1.**

**D4 — Compte de produit : désigné par la société.** Deux voies : (i) **colonne neuve** `company_dunning_settings.fee_income_account_id` (FK `accounts`, `NULL` = non désigné → refus `DUNNING_FEE_ACCOUNT_NOT_CONFIGURED` du seul règlement avec excédent), patron `resolve_designated_account` (`company_invoice_settings.rs:493`) : **migration** ; (ii) **compte choisi à chaque règlement** (patron des comptes d'écart de `write_off_invoice`) : **aucune migration**, mais saisie répétée. **Recommandation : (i)**, la défaut fait revenir la même saisie à chaque encaissement ; **Q2**.

**D5 — Annulation.**
- *Annuler un règlement* (`cancel_settlement_in_tx`, `invoice_settlements_write.rs:1028`) : l'écriture est unique, sa contre-passation (datée de l'origine, 63-1) retire créance, produit et banque ensemble. À contrôler au code : la contre-passation inverse toutes les lignes, pas seulement la créance (T3).
- *Annuler un rappel après encaissement de ses frais* : refusé (`REMINDER_FEE_COLLECTED`) — le frais encaissé ne se défait que par l'annulation du règlement. Un rappel non encaissé s'annule comme aujourd'hui.
- *Annuler un rapprochement* (`reconciliation_cancel.rs`) : doit contre-passer l'écriture à trois lignes ; test dédié.

**D6 — Données déjà fausses : un rapport en lecture seule, facultatif.** Ce que le code permet de dire : **Kesh n'a rien écrit à tort** (C2.4), il y a des transactions bancaires en attente et des écritures manuelles. Détection proposée (modèle 53-6b, GET Comptable+, une transaction de lecture, aucun verrou) : les **crédits bancaires en attente** dont le montant égale `reste dû + frais cumulés` d'une facture ayant un rappel non annulé à frais > 0. Le Project Lead n'a encaissé aucun frais (aucune donnée à corriger chez lui). **Recommandation : l'inclure seulement si une installation est touchée ; sinon issue séparée, procédure au manuel d'administration.** **Q3.**

## Migration (si D4 (i))

Une migration **non breaking** (`ALTER TABLE company_dunning_settings ADD COLUMN fee_income_account_id BIGINT NULL` + FK) : P1 (non breaking, ajout), P2 (pas de bump `kesh_version_min_required`), P3 (aucune opération destructrice), **P5** (ligne au tableau et deux totaux de `docs/migrations-idempotence-audit.md`, recomptés), **P6** (`grep -rn "migrations.len()\|apply_migrations_up_to" crates/`, chaque site inspecté), **P7** (aucune donnée écrite : pas d'entrée au registre de `post_restore.rs`, à confirmer par `every_data_backfill_migration_is_triaged`), **P8** (aucune migration appliquée modifiée ; contrôle sur base persistante). **Numérotation : une release à migration monte `b`** (CLAUDE.md § Numérotation) ; la sauvegarde d'avant la mise à jour s'écrit en tête des notes (Kesh en production). Schéma de test `crates/kesh-db/test-schema/` à tenir ; liste de `test_schema_guard.rs`.

## Pattern batch

Le rapprochement par lot reste `accept_one_invoice` : un excédent hors frais, un compte non désigné ou un rappel annulé vont dans `failed[]` (`error_code` constant, `bank_transaction_id`), jamais en `AppError` globale, 200.

## Questions au Project Lead

- **Q1** — Confirmer : frais de rappel hors champ de la TVA, aucune TVA sur la ligne de produit.
- **Q2** — Compte de produit : colonne désignée par la société (migration, release `b`) ou compte choisi à chaque règlement (aucune migration, release `c`) ?
- **Q3** — Rapport de détection des encaissements passés : dans la story, en issue, ou procédure seule au manuel d'administration ?
- **Q4** — Un excédent **inférieur** aux frais cumulés (client qui ne paie qu'une partie des frais) : accepté (produit = excédent) ou refusé hors du total exact ?

## Tâches

- **T0** — Relire C1 et C2 au code ; confirmer l'absence de TVA sur la ligne ; `grep` du symptôme (`#401`, `frais de rappel`, `REMINDER_FEE`) sur code, i18n des quatre locales, manuels (PDF aplatis) ; **retirer** les avertissements « non comptabilisés » de `invoice_pdf_service.rs:198-200`, `types.rs:175` et des manuels une fois le correctif livré.
- **T1** — Dépôt : `settle_invoice` accepte l'excédent borné par les frais cumulés ; trois lignes ; compte de produit ; tests unitaires de `settlement_journal_lines` et du classement (`classify_payment` à trois issues).
- **T2** — Rapprochement : proposition et acceptation (`reconciliation.rs:2932`, `least_due_without_overpayment`) ; `FailedProposal` ; tests e2e `reconciliation_*`.
- **T3** — Annulations (D5) ; test de contre-passation à trois lignes, datée de l'origine.
- **T4** — Migration et réglage du compte (D4), écran *Rappels*, quatre locales.
- **T5** — Rapport de détection (D6) si Q3 le retient.
- **T6** — Manuels utilisateur et administrateur (FR/DE/IT/EN), CHANGELOG (notes de version), recette visuelle des états touchés, E2E.

## Décisions du Project Lead (2026-11-29)

- **D1 — TVA** : les frais de rappel sont hors du champ de la TVA (dommages-intérêts, art. 18 al. 2 let. i LTVA) ; Kesh l'applique par défaut et le manuel l'écrit (confirmation par un comptable, conformité légale = comptable).
- **D2 — compte de produit désigné par la société** (paramètres des rappels, colonne `fee_income_account_id`) : migration non breaking, P1 à P8 ; la release du 2026-12-04 est déjà `b` (migration de l'Epic 47).
- **D3 — pas de rapport de détection** : aucune écriture fausse n'est possible ; une procédure au manuel d'administration (régler un paiement resté en attente) suffit.
- **D4 — paiement partiel des frais accepté** : le montant reçu au-delà du reste dû, borné par les frais non annulés, va au produit ; le solde des frais est abandonné, sans créance (jamais comptabilisé).
- **D5 — priorité gardée en P1** : « les rappels ne sont pas les opérations les plus courantes, et on oublie vite une procédure » — le paiement refusé laisse un produit encaissé hors des livres tant que personne ne s'en occupe.
