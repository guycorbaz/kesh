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

## Validation P1

*Passe P1 du 2026-11-29 (Opus, contexte frais, lecture seule du code au commit `399a9291f`). Décompte : **0 CRITICAL, 2 HIGH, 6 MEDIUM, 4 LOW**. Verdict : **non prête** ; une passe P2 (Sonnet) après remédiation. Deux findings (H1, H2) touchent des décisions du Project Lead : la fiche les lui soumet, elle ne les tranche pas.*

### Axes

- **Exercés** : 1 (rapprochement, règle d'affectation, règlement manuel, règlement groupé, rattachement à un règlement, avoir, acompte partiel, devise) ; 2 (équilibre, arrondi, borne, contre-passation de l'écriture entière) ; 3 (nullabilité au `.keshbackup`, ordre de `TABLES_TO_TRUNCATE`, gardes des comptes désignés, export CSV) ; 4 (source du rapport TVA) ; 5 ; 6 (manuels FR, `.tex`) ; 7 (modules, tests nommés).
- **Non exercés** : PDF des manuels (non aplatis) et manuels DE/IT/EN ; commande P6 (`grep -rn "migrations.len()\|apply_migrations_up_to" crates/`) non lancée ; contenu du squash `crates/kesh-db/test-schema/` ; datation de `reverse_owned_in_tx` (63-1) lue au seul appel (`invoice_settlements_write.rs:1138-1146`), pas au corps ; `reconciliation_cancel.rs` non lu en détail.

### HIGH

**H1 — Un chemin écrit faux aujourd'hui : la règle d'affectation (prémisse de C2.4 et de la décision D3).** Un paiement `reste dû + frais` n'est ni candidat (borne basse `least_due_without_overpayment`, `kesh-db/src/repositories/reconciliation.rs:686-695`) ni « légèrement trop-perçu » (garde de la 29-6 limitée à 1-5 centimes, `reconciliation.rs:719-741`, lue seulement `if !active_rules.is_empty()`, `kesh-api/src/routes/reconciliation.rs:1291-1303`). Si une règle active correspond au nom du client (`kesh-reconciliation/src/rules.rs:146-156`), **la règle devient la proposition** : *Accepter* porte le paiement entier au compte de la règle, la facture restant due — le faux rattachement muet que la 29-6 a fermé pour 5 centimes et pas pour les frais. « Kesh n'a rien écrit à tort » et D3 (« aucune écriture fausse n'est possible ») sont donc faux dans ce cas. **À faire** : (a) étendre la garde aux factures dont `reste dû < paiement ≤ reste dû + frais non annulés` (T2, avec test) ; (b) **soumettre à nouveau D3 au Project Lead** : la procédure du manuel d'administration doit au moins couvrir l'acceptation d'une règle sur un tel paiement (contre-passation, puis règlement), et la question d'un rapport de détection se repose.

**H2 — D4 (frais partiels acceptés) et « un appariement propose, ne tranche jamais un cas douteux ».** Le texte de D1 (proposé) dit « tout paiement entre les deux reste `RECONCILIATION_OVERPAYMENT` », D4 du Project Lead dit l'inverse ; la fiche ne dit pas lequel vaut **au rapprochement**. Appliquée à la proposition, D4 range en produit tout excédent ≤ frais : une facture A de 100 (frais 20) et une B de 15 payées par un virement de 115 deviendraient « A + 15 de frais », B restant due — faux rattachement muet. **Proposition à soumettre** : la proposition automatique ne charge la facture que pour `reste dû` ou `reste dû + frais non annulés` exactement (à l'arrondi près, M2) ; l'excédent partiel n'entre qu'au **règlement manuel** (geste explicite) ; au rapprochement, il reste dans la file à traiter. Écrire la règle, et un test du cas A + B.

### MEDIUM

**M1 — La fiche n'est pas consolidée après les décisions.** En-tête « Non validée… D1 à D6 sont des propositions ; Q1 à Q4 attendent » ; numérotation en collision (D1 à D6 proposées ≠ D1 à D5 du Project Lead : « D4 (i) » de la section Migration = D2 du Project Lead ; D3 proposée = D1 décidée) ; D1 proposée contredit D4 décidée (H2) ; D6 et T5 survivent à D3 ; Q1 à Q4 restent ouvertes. Réécrire les sections au décidé, avec une numérotation unique, avant le développement.

**M2 — Arrondi et frais ensemble : ni « trois lignes » ni « trois issues ».** Un reste brut à quatre décimales (`10.0050`, arrondi `10.01`, `invoice_settlements.rs:140-185`) plus 20 de frais payé 30.01 exige : règlement au brut (`10.0050`), ligne d'arrondi (`0.0050`) **et** ligne de frais (`20.00`) — quatre lignes. `settlement_journal_lines` n'a qu'un compte d'écart (`invoice_settlements.rs:237-283`), `classify_payment` compare `paid` au seul arrondi exact (`:179-187`) : la combinaison demande une issue de plus et une fonction de lignes à deux écarts. De même, la proposition lie une borne calculée en Rust (`least_due_without_overpayment`, `:221`) et les deux intervalles disjoints candidates/légèrement trop-perçues (`reconciliation.rs:719-741`) : y ajouter les frais (sous-requête sur `invoice_reminders`) redéfinit cet invariant, et le test `least_due_without_overpayment_is_the_exact_overpayment_bound` (`invoice_settlements.rs:919`) doit le suivre. Écrire la classification complète et ses tests (dont la grille au dix-millième).

**M3 — C2.5 est faux, et le règlement groupé est hors du périmètre sans le dire.** Le règlement d'un groupe (43-1a) **admet** le trop-perçu, au compte que choisit l'utilisateur, sous le seul plafond de la société (`grouped_settlements.rs:20-23`, `:224-233`, `group_difference` `:318-345`). Un client qui paie deux factures et des frais passe donc déjà, l'excédent allant au compte choisi (juste si c'est le compte des frais, sans lien au rappel sinon). La fiche doit dire si ce chemin change (apport brut incluant les frais, compte des frais proposé par défaut) ou reste tel quel, et l'écrire au manuel.

**M4 — D2 place la désignation hors des gardes des comptes désignés.** Les gardes lisent `DESIGNATED_ACCOUNT_COLUMNS` de `company_invoice_settings` seulement (`company_invoice_settings.rs:84-99`) : archivage sans confirmation (`accounts.rs:1941-1948`), passage du compte en devise (`accounts.rs:3343-3350`). Un `company_dunning_settings.fee_income_account_id` y échapperait. Écrire : contrôle au moment d'écrire (actif, imputable, CHF, pas la créance — `GapAccountRole` n'a pas de rôle pour lui, `invoice_settlements.rs:704-711`), inscription aux gardes d'archivage et de devise, export CSV (`exports/csv_tables.rs:1013-1041`, test `admin_full_export_e2e`). `.keshbackup` 0.21.0 : colonne nullable, donc non exigée (`backup.rs:767`), import accepté — à tester ; la place de la table dans `TABLES_TO_TRUNCATE` (`backup.rs:127-128`, après `accounts`) se relit contre le commentaire d'ordre (`:63`).

**M5 — Les frais encaissés ne laissent aucune trace exploitable, et l'annulation d'un rappel n'est pas décidée.** Le règlement s'enregistre au montant **réglé** (`invoice_settlements_write.rs:389-401`) : la part des frais ne vit que dans une ligne d'écriture. Sans colonne (ex. `invoice_settlements.fee_amount`) ni règle de lecture, ni le refus `REMINDER_FEE_COLLECTED` (D5 proposée, non décidée par le Project Lead), ni l'historique des rappels, ni le manuel ne savent ce qui a été encaissé. Par ailleurs `cancel_reminder` ne verrouille pas la facture (`dunning_reminders.rs:347-365`, `invoice_reminders.rs:170-186`) : un règlement qui lit les frais et une annulation concurrente se croisent. Décider (Project Lead) le sort d'un rappel annulé après encaissement, et fixer l'ordre des verrous (facture, puis rappels `FOR UPDATE`).

**M6 — Périmètre du frontend absent, et règle de splitting non évaluée.** Le dialogue de règlement refuse côté client tout montant supérieur au reste dû (`frontend/src/lib/features/invoices/SettleInvoiceDialog.svelte:211`) : aucune tâche ne le cite. Modules de production touchés : `kesh-db`, `kesh-api`, `kesh-i18n` (catalogues), `frontend/…/invoices`, `frontend/…/dunning` (réglage du compte), `frontend/…/reconciliation` (libellés des `FailedProposal` neufs, `failed-proposal-label.ts`) — six, plus de cinq : signal à déclarer au Project Lead, découpage (story zéro dépôt + migration, puis rapprochement, puis écran) ou section « Dérogation règle de splitting ».

### LOW

- **L1 — TVA (D1) : le code voit juste.** Le rapport TVA lit les lignes de facture et les seuls soldes `write_off` (`kesh-report/src/vat_report.rs:1-27`, `:301-354`) : la ligne de frais n'y entre pas. Le manuel doit le dire, et renvoyer au comptable la déclaration éventuelle en non-contre-prestation (ch. 910 du décompte AFC), que Kesh ne produit pas.
- **L2** — `sum_fees_deduped_excluding` exclut toujours un niveau (`invoice_reminders.rs:71-90`) : la borne « tous niveaux » demande une variante, pas une valeur sentinelle.
- **L3** — Sites du manuel à reprendre, en plus de ceux de C2.4 : `user-manual.tex:2068` (« de lui seul »), `admin-manual.tex:1492` et `:1532`.
- **L4** — Le rattachement d'une transaction à un règlement compare le mouvement de banque de l'écriture (`reconciliation_link.rs:152-197`) : un règlement à lignes de frais s'y rattachera au montant payé ; un test le fixe.

### Contrôlé sans finding

Contre-passation d'un règlement : l'écriture entière est retournée (`invoice_settlements_write.rs:1137-1146`, commentaire `:1162-1168`) ; un avoir est refusé dès un règlement (`credit_notes.rs:414-430`) ; les factures clientes et les chemins automatiques sont en CHF (`invoice_settlements.rs:248`) ; le rapprochement par facture suit déjà le pattern batch (`reconciliation.rs:2930-2943`).
