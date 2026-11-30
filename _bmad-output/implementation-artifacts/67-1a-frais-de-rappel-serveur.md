# Story 67-1a : Frais de rappel encaissés, le serveur (#401)

Status: drafted

*Fiche fille de la [67-1](67-1-frais-de-rappel.md), découpée le 2026-11-29 (D8). Epic 67, priorité **P1** (#401). **Migration : oui, non breaking** (D2). Suite : [67-1b](67-1b-frais-de-rappel-ecran.md) (écran). Modules de production : `kesh-db`, `kesh-api`, `kesh-qrbill` (trois, sous la borne de cinq ; les manuels et le CHANGELOG vont à la 67-1b).*

## Story

En tant que comptable dont le client paie le montant d'un rappel, frais compris, je veux que Kesh **enregistre le paiement en entier** — le reste dû soldé, les frais en produit — afin que le produit encaissé ne reste ni refusé ni saisi à la main hors des règlements.

## Décisions en vigueur (Project Lead, 2026-11-29)

Numérotation unique ; D6 à D8 font foi sur toute formulation antérieure.

- **D1 — TVA** : frais de rappel hors du champ de la TVA (art. 18 al. 2 let. i LTVA) ; la ligne de produit n'a ni taux ni `vat_*`. Le manuel l'écrit et renvoie au comptable la déclaration éventuelle en non-contre-prestation (ch. 910 du décompte AFC), que Kesh ne produit pas. Le rapport TVA lit les lignes de facture et les seuls soldes `write_off` (`crates/kesh-report/src/vat_report.rs:1-27`, `:301-354`) : la ligne de frais n'y entre pas.
- **D2 — compte de produit désigné par la société** : colonne `company_dunning_settings.fee_income_account_id` (FK `accounts`, `NULL` = non désigné). Migration non breaking ; la release du 2026-12-04 est déjà `b` (migration de l'Epic 47).
- **D3 — écriture à l'encaissement** (jamais au rappel : produit non encaissé, créance hors `amount_due`, contre-passation à l'annulation). Une seule écriture : débit banque du montant **payé** ; crédit créance du reste **réglé** ; crédit compte de produit des frais.
- **D4 — frais partiels acceptés** : le montant reçu au-delà du reste dû, borné par les frais non annulés, va au produit ; le solde des frais est abandonné, sans créance.
- **D5 — priorité P1.**
- **D6 (H2)** : la proposition automatique du rapprochement n'accepte que le montant **exact**, reste dû avec ou sans les frais non annulés (à l'arrondi près). Un paiement partiel des frais ne passe que par le règlement manuel (« c'est à l'utilisateur de trancher en cas de doute ») ; D4 ne vaut qu'au règlement manuel ; au rapprochement, le montant intermédiaire reste dans la file à traiter.
- **D7 (D3 revue)** : aucune installation connue n'est touchée ; ni détection ni procédure de rattrapage. Une ligne dans les notes de version suffit.
- **D8 (M6)** : découpage en 67-1a (serveur) et 67-1b (écran, manuels, notes), la 67-1b dépendant de la 67-1a.

*D6 à D8 : décisions du Project Lead du 2026-11-29.*

## Constats au code (lus)

- **Frais** : `dunning_levels.fee_amount DECIMAL(7,2)` ; instantané `invoice_reminders.fee_amount` (`repositories/invoice_reminders.rs:14,142-149`). Cumul : `sum_fees_deduped_excluding` (`invoice_reminders.rs:65-83`) **exclut toujours un niveau** : la borne « tous niveaux » demande une variante `sum_fees_deduped`, non une valeur sentinelle (L2). Aucun compte de produit n'existe aujourd'hui. La QR ne porte jamais les frais (`crates/kesh-api/src/routes/invoice_pdf_service.rs:198-205,450-466` : `qr_amount = reminder_amount_due(a.amount_due)`, doc de `ReminderAmounts.fees` « ⛔ Jamais dans la QR » ; `crates/kesh-qrbill/src/types.rs:173-177`) : D10 la change (AC 9).
- **Réponses aux deux points vérifiés (fiche mère)** : (a) une facture « Partiellement payée » **entre** dans les candidates au rappel (`dunning_eligibility.rs:93-94` ne filtre que `paid_at IS NULL`) ; (b) le rapprochement ne propose une facture que si son reste dû est dans `[P − 0,005 ; P + 0,05]` (`repositories/reconciliation.rs:670-695`, `AMOUNT_TOLERANCE_HUNDREDTHS = 5`, `routes/reconciliation.rs:86`) : un paiement partiel plus bas, même avec la référence QR, **n'est pas proposé** et reste dans la file (règlement manuel). Avec la QR `R + F`, le paiement de `R` seul reste candidat exact (D11 (1)). Un test fixe chacun (AC 10).
- **Refus actuel** : `reconciliation.rs:2932` (`classify_payment`) → `RECONCILIATION_OVERPAYMENT` (`:2934`) ; `settle_invoice` refuse (`invoice_settlements_write.rs:311-322`). La proposition de rapprochement borne par `least_due_without_overpayment(paid) = paid − 0.005` (`invoice_settlements.rs:221`, `repositories/reconciliation.rs:686-695`).
- **Un chemin écrit faux aujourd'hui (H1)** : un paiement `reste dû + frais` n'est ni candidat ni « légèrement trop-perçu » (garde de la 29-6, 1 à 5 centimes, `repositories/reconciliation.rs:719-741`, lue seulement `if !active_rules.is_empty()`, `kesh-api/src/routes/reconciliation.rs:1291-1303`). Si une règle d'affectation active correspond au nom du client (`kesh-reconciliation/src/rules.rs:146-156`), **la règle devient la proposition** : *Accepter* porte le paiement entier au compte de la règle, la facture restant due.
- **Règlement groupé (M3)** : il **admet déjà** le trop-perçu, au compte choisi par l'utilisateur, sous le seul plafond de la société (`grouped_settlements.rs:20-23,224-233`, `group_difference` `:318-345`). Le trop-perçu d'un groupe existe donc ; l'affirmation « une facture n'a pas de trop-perçu possible » vaut pour le règlement par facture seulement.
- **Annulation** : `cancel_settlement_in_tx` (`invoice_settlements_write.rs:1028`) retourne l'écriture entière (`:1137-1146`, commentaire `:1162-1168`), datée de l'origine (63-1). `cancel_reminder` ne verrouille pas la facture (`dunning_reminders.rs:347-365`, `invoice_reminders.rs:170-186`).
- **Arrondi** : `classify_payment` (`invoice_settlements.rs:179-187`) compare au seul arrondi ; `settlement_journal_lines` (`:237-283`) n'a qu'un compte d'écart.

## Règles

**Classification complète** (`R` reste brut, `A = arrondi(R)`, `F` frais non annulés cumulés tous niveaux, `P` payé) — `classify_payment` gagne les frais en paramètre :
1. `P = A ≠ R` : règlement au brut + ligne d'arrondi (inchangé).
2. `P ≤ R` : ordinaire (inchangé).
3. `R < P ≤ A + F` hors cas 1 (`P − A` ≤ `F`, donc `P ≤ R + F` à l'arrondi près) : **règlement avec frais**, excédent = `P − règlement`, au produit (D4 ; manuel seulement, D6).
4. **Arrondi et frais ensemble** (M2) : `R = 10.0050`, `F = 20`, `P = 30.01` → règlement au brut `10.0050`, ligne d'arrondi `0.0050`, ligne de frais `20.00` : **quatre lignes**. `settlement_journal_lines` gagne une seconde ligne d'écart (compte d'arrondi et compte de produit, deux comptes distincts) ; elle reste équilibrée par construction, sans ligne à zéro.
5. `P > A + F` : `Overpayment`, refus inchangé.

**Rapprochement (D6, H2)** : borne de la proposition = `reste dû` ou `reste dû + F` **exactement** (à l'arrondi près : la bande « exacte » de `R + F` est celle de l'arrondi au centime seul ; la tolérance de 5 centimes sous le reste dû ne s'applique pas à `R + F`), `F` lu par sous-requête sur `invoice_reminders` (niveaux dédupliqués, non annulés). L'invariant « deux intervalles disjoints candidates / légèrement trop-perçues » (`repositories/reconciliation.rs:719-741`) et `least_due_without_overpayment_is_the_exact_overpayment_bound` (`invoice_settlements.rs:919`) se redéfinissent avec les frais. Un montant entre les deux borne reste dans la file ; hors `failed[]` si rattaché à aucune facture.

**Garde de la règle d'affectation (H1)** : la garde des « légèrement trop-perçues » s'étend aux factures où `reste dû < paiement ≤ reste dû + F` : tant que le montant n'est pas **exactement** `reste dû + F`, elles sont lues (si une règle existe) et, portant un indice, **empêchent la règle de s'appliquer** ; la ligne reste « Aucune correspondance ». Pour `reste dû + F` exact, la facture est candidate et passe devant la règle. **Deux sites** : `get_proposals` (`routes/reconciliation.rs:1291-1303`) et le rejeu `load_rule_mask` (`routes/reconciliation.rs:493-543`, `find_invoices_slightly_overpaid_for_window`, bande de 1 à 5 centimes `:536-543`) à l'acceptation d'une règle ; les deux s'élargissent. Le `LIMIT 50` de `unpaid_invoices_in_window_sql` ne doit pas tronquer la bande élargie avant l'indice : le filtre se pose dans la requête, ou se restreint aux factures portant un rappel.

**Règlement groupé (M3)** : ce chemin **ne change pas** ; le manuel l'écrit : l'excédent d'un groupe va au compte choisi par l'utilisateur, sans lien avec le rappel.

**Compte de produit (M4)** : contrôle à l'écriture du règlement avec frais — actif, imputable, CHF, différent de la créance (`GapAccountRole` n'a pas de rôle pour lui, `invoice_settlements.rs:704-711` : en ajouter un) ; non désigné → refus `DUNNING_FEE_ACCOUNT_NOT_CONFIGURED` (du seul règlement avec excédent). Le compte de D2 entre dans les gardes des comptes désignés : `DESIGNATED_ACCOUNT_COLUMNS` (`company_invoice_settings.rs:84-99`) ne lit que `company_invoice_settings` ; sa garde d'archivage (`accounts.rs:1941-1948`) et celle du passage en devise (`accounts.rs:3343-3350`) doivent aussi lire `company_dunning_settings.fee_income_account_id` ; export CSV (`exports/csv_tables.rs:1013-1041`, test `admin_full_export_e2e`) ; `.keshbackup` : colonne nullable, import d'une sauvegarde 0.21.0 testé ; place de la table dans `TABLES_TO_TRUNCATE` (`backup.rs:127-128`, après `accounts`) relue contre le commentaire d'ordre (`:63`).

**Trace de la part de frais (M5)** : colonne `invoice_settlements.fee_amount DECIMAL(19,2) NOT NULL DEFAULT 0` (même migration) : la part des frais encaissée, lue par l'historique, les rappels et le manuel. **Annuler un règlement** retire la part avec l'écriture (contre-passation entière). **Annuler un rappel après encaissement de ses frais** : refus `REMINDER_FEE_COLLECTED` (la part se défait par l'annulation du règlement) — **décision D12 du Project Lead du 2026-11-30 : refuser** ; sans décision, le développement ne livre pas ce refus. Ordre des verrous : facture, puis rappels `FOR UPDATE` ; `cancel_reminder` et le règlement les prennent dans cet ordre.

**Rattachement (L4)** : le rattachement d'une transaction à un règlement compare le mouvement de banque de l'écriture (`reconciliation_link.rs:152-197`) : un règlement à lignes de frais s'y rattache au montant payé ; un test le fixe. **Annulation d'un rapprochement** (`reconciliation_cancel.rs`) : contre-passe l'écriture entière ; test dédié.

**Pattern batch** : `accept_one_invoice` : compte non désigné, rappel annulé ou paiement hors des deux montants exacts vont dans `failed[]` (`error_code` constant, `bank_transaction_id`), 200.

## Migration

Une migration non breaking : `ALTER TABLE company_dunning_settings ADD COLUMN fee_income_account_id BIGINT NULL` + FK ; `ALTER TABLE invoice_settlements ADD COLUMN fee_amount …`. Contrôles : P1 à P4 (ajouts, pas de bump) ; **P5** (ligne et deux totaux de `docs/migrations-idempotence-audit.md`, recomptés) ; **P6** (`grep -rn "migrations.len()\|apply_migrations_up_to" crates/`, chaque site inspecté) ; **P7** (aucune donnée écrite : `every_data_backfill_migration_is_triaged`) ; **P8** (contrôle sur base persistante). `fee_amount NOT NULL DEFAULT 0` n'est pas « obligatoire » pour l'import (`ColumnConstraint::is_required`, `backup.rs:767`) : une sauvegarde 0.21.0 s'importe sans l'inscrire à `ABSENCES_ADMISES_EPIC_37` ; test d'import nommé `import_sauvegarde_0_21_0_sans_colonnes_frais` (à ajouter à `crates/kesh-api/tests/admin_full_import_e2e.rs`). Schéma de test `crates/kesh-db/test-schema/` et `test_schema_guard.rs` tenus. Release `b` : sauvegarde d'avant la mise à jour en tête des notes.

## Critères d'acceptation

1. Règlement manuel de `R + F` (avec `F` ≤ frais non annulés) : une écriture, banque au payé, créance au réglé, produit à l'excédent ; solde de la facture à zéro ; `invoice_settlements.fee_amount` posé. Un excédent partiel (D4) est accepté au règlement manuel.
2. Cas d'arrondi et de frais ensemble (4 lignes, grille au dix-millième) : équilibré, sans ligne à zéro.
3. Rapprochement : `R` ou `R + F` exact proposé ; un montant intermédiaire jamais ; **test A + B** : A de 100 (frais 20) et B de 15 payées par 115 ne donnent pas « A + 15 de frais » ; la ligne reste dans la file.
4. **Test H1** : avec une règle d'affectation active correspondant au client, un paiement `R < P < R + F` (non exact) n'est pas porté au compte de la règle ; la facture reste due ; la ligne reste « Aucune correspondance ».
5. Compte non désigné, inactif, non CHF, créance : refus ; archivage et passage en devise du compte désigné gardés ; export CSV et `.keshbackup` (import d'une 0.21.0 compris) corrects.
6. Annulation du règlement ou du rapprochement : écriture entière contre-passée, datée de l'origine ; annulation d'un rappel encaissé refusée (*décision en attente du Project Lead, recommandation : refuser*) ; verrous dans l'ordre.
7. Règlement groupé inchangé (test de non-régression) ; rattachement à un règlement à frais (L4).
8. Avertissements « non comptabilisés » de `crates/kesh-api/src/routes/invoice_pdf_service.rs:198-205` et `crates/kesh-qrbill/src/types.rs:175` retirés. Manuels et notes de version : dans la 67-1b (D8).
9. **QR du rappel (D10, HIGH)** : elle porte `reste dû + frais cumulés non annulés` (`R + F`), avec la **même référence** que la facture ; `reminder_amount_due`, `ReminderPdf` et le texte `{totalDue}` s'accordent. Tests : rendu golden et avant/après régénérés ; test de rapprochement du paiement `R + F` exact via cette QR (proposé, facture soldée par le règlement avec frais).
10. **Paiements partiels et abandon (D9, D11)** : `P ≤ R` portant la référence du rappel = paiement partiel ordinaire, facture « Partiellement payée », frais encore dus ; `P = F` seul = paiement partiel de la facture, non un règlement de frais ; abandon du solde des frais (D4, D11 (2)) sans créance ; ces cas après annulation du règlement ; facture partiellement payée candidate au rappel, et paiement partiel avec référence non proposé (Constats). Un test par cas.
11. **Garde H1, second site** : test d'acceptation directe d'une règle (`load_rule_mask`) sur `R < P < R + F` : le paiement n'est pas porté au compte de la règle ; test du `LIMIT 50` (bande élargie non tronquée).

## Tâches

- **T0** — Relire les constats au code ; `grep` du symptôme (`#401`, `frais de rappel`, `REMINDER_FEE`) sur code, i18n des quatre locales, manuels.
- **T1** — `kesh-db` : migration ; `sum_fees_deduped` ; `classify_payment` et `settlement_journal_lines` à deux écarts ; `settle_invoice` ; trace `fee_amount` ; tests unitaires (grille).
- **T2** — `kesh-api` : rapprochement (proposition, garde H1 aux deux sites `get_proposals` et `load_rule_mask`, `LIMIT 50`, `accept_one_invoice`, `FailedProposal`) ; tests e2e `reconciliation_*` dont A + B, H1 (proposition et acceptation de règle) et AC 10.
- **T3** — Annulations, verrous (M5), gardes des comptes désignés, export, `.keshbackup` (M4) ; API du réglage du compte (lecture et écriture, contrôle). Le refus `REMINDER_FEE_COLLECTED` est **conditionnel** à la décision du Project Lead.
- **T4** — Retrait des avertissements du PDF et de la QR (AC 8) ; **QR du rappel à `R + F`** (`invoice_pdf_service.rs:450-466`, `reminder_amount_due`, `{totalDue}`), tests golden et avant/après régénérés, test de rapprochement du paiement exact (AC 9).

## Change Log

- 2026-11-29 — Validation P1 (Opus) : 0/2/6/4, remédiée ; découpée (D8). H1, H2 (D6), M1 à M5, L1 à L4 portés ici ; M6 (frontend) dans la 67-1b. Une passe P2 (Sonnet) reste à faire.
- 2026-11-30 — Validation P2 (Sonnet) : 0/1/3/5, remédiée. H-P2-1 (D10 : AC 9, T4), M-P2-1 (AC 10), M-P2-2 (second site `load_rule_mask`, `LIMIT 50`, AC 11), M-P2-3 (`REMINDER_FEE_COLLECTED` en attente du Project Lead), L-P2-1 à L-P2-5 écrits. Une passe P3 (Opus) reste à faire.

## Validation P2

*Passe P2 du 2026-11-30 (Sonnet, contexte frais, lecture seule du code au commit `8d83f7815`) : **0 CRITICAL, 1 HIGH, 3 MEDIUM, 5 LOW**. Non remédiée ici : à reprendre avant la P3 (Opus).*

**Axes exercés** : remédiation P1 et découpage (H1, H2/D6, M2 à M5) ; D9, D10, D11 portées par des AC et des tests ; les deux points de la fiche mère, au code ; migration (colonnes, P5 à P7, `.keshbackup`, gardes) ; `REMINDER_FEE_COLLECTED` ; modules, tests, mutations (lecture de la fiche). **Non exercés** : PDF et manuels (67-1b) ; commande P6 et corps de `reverse_owned_in_tx` ; squash `test-schema/` ; `reconciliation_link.rs` et `reconciliation_cancel.rs` en détail.

### HIGH

- **H-P2-1 — D10 n'est portée ni par un AC ni par une tâche.** La fiche mère la dit « à traiter dans la 67-1a » (QR du rappel = reste dû + frais non annulés, même référence, tests golden et avant/après). La 67-1a la passe sous silence : le constat écrit « la QR ne porte jamais les frais » sans l'inscrire à corriger ; AC 8 et T4 ne font que **retirer les avertissements** (`routes/invoice_pdf_service.rs`, doc de `ReminderAmounts.fees` « ⛔ Jamais dans la QR », `qr_amount = reminder_amount_due(a.amount_due)`, lignes 198-205 et 450-466 ; `kesh-qrbill/src/types.rs:175`). Retirés sans changer le montant, ils laissent un code qui affirme faux et une QR qui ne fait jamais payer les frais — le but de la story. Remède : un AC (montant de la QR du rappel = `R + F`, référence inchangée, `reminder_amount_due` et le texte `{totalDue}` accordés), une tâche, le test golden avant/après, et le test de rapprochement du paiement `R + F` exact via cette QR.

### MEDIUM

- **M-P2-1 — D9 et D11 sans AC ni test.** AC 1 ne couvre que `R + F` et l'excédent partiel (D4). Manquent : `P ≤ R` portant la référence du rappel = paiement partiel ordinaire, la facture « Partiellement payée », frais encore dus (D9, D11 (1)) ; `P = F` seul = paiement partiel de la facture ; D11 (2) (frais abandonnés, aucune créance) ; ces cas après annulation du règlement. La règle 2 les porte en code mais aucun test ne les fixe. Remède : un AC et un test par cas.
- **M-P2-2 — Le garde de la règle d'affectation a un second lecteur oublié.** La fiche (H1) ne nomme que `get_proposals` (`routes/reconciliation.rs:1291-1303`). Or `load_rule_mask` (`routes/reconciliation.rs:493-543`) rejoue le masquage à l'acceptation d'une règle par `find_invoices_slightly_overpaid_for_window`, bande de 1 à 5 centimes (`:536-543`) : si seule la proposition s'élargit à `R < P ≤ R + F`, l'acceptation directe d'une règle porte encore le paiement au compte de la règle, la facture restant due. Remède : T2 et un AC nomment les deux sites, avec un test d'acceptation de règle sur `R < P < R + F`. Le `LIMIT 50` de la requête (`repositories/reconciliation.rs`, `unpaid_invoices_in_window_sql`) peut aussi tronquer la bande élargie avant l'indice : le garde ne doit pas être borné par le `LIMIT`, ou restreint aux factures portant un rappel.
- **M-P2-3 — `REMINDER_FEE_COLLECTED` écrit comme décision acquise.** La fiche mère le range en « À trancher » (recommandation : refuser) ; la 67-1a l'inscrit dans la règle M5 et l'AC 6 sans le dire. Le Project Lead n'a pas tranché. Remède : « décision D12 du Project Lead du 2026-11-30 : refuser » aux deux sites, et une tâche conditionnelle (T3) ; sans décision, le développement ne livre pas ce refus.

### LOW

- L-P2-1 : les deux points « à vérifier » restent sans réponse écrite. Réponses au code : (a) une facture « Partiellement payée » **entre** dans les candidates au rappel (`dunning_eligibility.rs:93-94` ne filtre que `paid_at IS NULL` ; `dunning_reminders.rs:301`) ; (b) le rapprochement ne propose une facture que si son reste dû est dans `[P − 0,005 ; P + 0,05]` (`repositories/reconciliation.rs:670-695`, `AMOUNT_TOLERANCE_HUNDREDTHS = 5`, `routes/reconciliation.rs:86`) : un paiement partiel plus bas, même portant la référence QR, **n'est pas proposé** et reste dans la file (règlement manuel). Avec la QR `R + F` (D10), le paiement de `R` seul reste candidat exact (D11 (1)). À écrire dans les Constats, avec un test.
- L-P2-2 : la bande « exacte à l'arrondi près » de `R + F` n'est pas définie face à la tolérance de 5 centimes sous le reste dû : dire qu'elle ne s'applique pas à `R + F`.
- L-P2-3 : « Modules de production : deux » est faux, `kesh-qrbill` (`types.rs:175`) est touché : trois, sous la borne de cinq.
- L-P2-4 : le chemin du service PDF est `crates/kesh-api/src/routes/invoice_pdf_service.rs`, non `services/`.
- L-P2-5 : migration : `fee_amount NOT NULL DEFAULT 0` n'est pas « obligatoire » pour l'import (`ColumnConstraint::is_required`, `backup.rs:767`), donc une sauvegarde 0.21.0 s'importe sans l'inscrire à `ABSENCES_ADMISES_EPIC_37` ; le dire, et nommer le test d'import. P5 à P7 : écrits, justes (aucune donnée écrite).

*Remédiations de la P1 (H1, H2/D6, M2 à M5) : relues, aucun défaut neuf de fond hors M-P2-2.*

## Validation P3

*Passe P3 du 2026-11-30 (Opus, contexte frais, lecture seule du code au commit `edf2f2f64`) : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 5 LOW**. Non remédiée ici : à reprendre avant la P4 (Sonnet).*

**Axes exercés** : remédiation de la P2 (`6c5cee1c0`, `edf2f2f64`) — AC 9 (D10) contre `invoice_pdf_service.rs:190-215,450-466`, `kesh-qrbill/src/types.rs:170-177`, `invoice_email.rs:212-260` ; AC 10 (D9, D11) contre les Règles 1 à 5 et `dunning_eligibility.rs:93-94` ; AC 11 contre `load_rule_mask` (`routes/reconciliation.rs:493-545`, appel `:4465`), `get_proposals` (`:1285-1310`), `find_unpaid_invoices_for_window` et `find_invoices_slightly_overpaid_for_window` (`repositories/reconciliation.rs:620-745`) ; D12 contre la fiche mère (`67-1-frais-de-rappel.md:52`) ; cohérence des AC entre eux et avec les Règles ; tests qui ne prouvent rien. **Non exercés** : axes de la P1 et de la P2 que la remédiation ne touche pas (migration P1 à P8, `.keshbackup`, gardes des comptes désignés, annulations, règlement groupé, rattachement) ; PDF, manuels et écran (67-1b) ; squash `test-schema/`.

### MEDIUM

- **M-P3-1 — D12 n'est portée qu'à moitié : la fiche se contredit.** La règle M5 dit « décision D12 … : refuser » mais garde « sans décision, le développement ne livre pas ce refus » ; l'AC 6 dit encore « *décision en attente du Project Lead, recommandation : refuser* » ; T3 dit le refus « **conditionnel** à la décision » ; le Change Log dit M-P2-3 « en attente ». La fiche mère (`:52`) dit que D12 « remplace la mention « décision en attente » de la 67-1a (règle M5, AC 6, T3) ». Remède : AC 6 et T3 réécrits en refus acquis (D12), la clause « sans décision » retirée.
- **M-P3-2 — D9 à D12 absentes des « Décisions en vigueur ».** La section s'arrête à D8 (« D6 à D8 font foi ») alors que les AC 9 à 11 et la règle M5 citent D9 à D12. Le développeur ne lit ni D9 (imputation sur la facture d'abord, art. 85 al. 1 CO non pratiqué), ni D11 (1) (« les frais réapparaissent au rappel suivant »), ni le constat « aucun rappel émis » qui clôt la question des PDF déjà émis (D10). Remède : D9 à D12 recopiées, et « D6 à D12 font foi ».
- **M-P3-3 — AC 10 : « `P ≤ R` … facture « Partiellement payée », frais encore dus » est faux à `P = R`.** À `P = R`, la facture est soldée (`Ordinary`, `paid_at` posé) ; `dunning_eligibility.rs:93-94` (`paid_at IS NULL`) l'écarte des rappels : les frais ne réapparaissent pas, ils sont **abandonnés sans trace** — et c'est le cas même que les Constats donnent pour normal (« le paiement de `R` seul reste candidat exact »). Remède : AC 10 écrit `P < R` pour le partiel ; un cas `P = R` distinct (facture soldée, frais abandonnés, aucune créance ni écriture), dit au manuel (67-1b) et, si le Project Lead le juge utile, à la D11.
- **M-P3-4 — AC 10 : « `P = F` seul = paiement partiel de la facture » contredit la règle 3 quand `F > R`.** Par exemple `R = 5` (après un partiel, D11 (1)), `F = 20`, `P = 20` : `R < P ≤ A + F`, règle 3, règlement avec frais (5 à la créance, 15 au produit), non un partiel. La phrase vient de D9 (fiche mère `:43`), qui suppose `F ≤ R`. Remède : AC 10 pose `F < R` pour ce cas et ajoute le cas `F > R` (règle 3), un test chacun.
- **M-P3-5 — AC 11 : le test du `LIMIT 50` n'est pas construit, il peut passer à vide.** « Bande élargie non tronquée » ne dit ni la population ni la mutation : un test sans 50 factures **devant** la cible dans l'ordre d'imputation (`repositories/reconciliation.rs:620-635`) passe que le filtre soit dans la requête ou après le `LIMIT`. Remède : 50 factures plus tôt exigibles dont le reste dû tombe dans une bande grossière `[P − F_max ; P[` mais hors de leur propre bande `R < P ≤ R + F` (sans rappel, ou `F` trop faible), la cible portant l'indice en 51ᵉ ; mutation déclarée : filtre déplacé après le `LIMIT` → rouge. Même construction pour `get_proposals` et `load_rule_mask`.

### LOW

- L-P3-1 : la QR d'un rappel antérieur (`R + F1`) payée après l'émission du niveau suivant (`F = F1 + F2`) tombe entre `R` et `R + F` : non proposée, masquée, règlement manuel (D6). Cas prévisible, non écrit ; à dire à l'AC 9 et au manuel (67-1b).
- L-P3-2 : AC 9 écrit `R + F` ; la QR porte `A + F` (`reminder_amount_due` arrondit `R`, `invoice_pdf_service.rs:208-215`). L'écrire, pour que le test golden fixe `A + F` et la grille de la règle 4.
- L-P3-3 : AC 9 « le texte `{totalDue}` s'accordent » : `{totalDue}` vaut déjà reste dû + frais depuis la 25-4-b2 (`invoice_email.rs:236-237`, test `invoice_send_email_e2e.rs:2219`) ; seule la QR change. Le dire, sinon le développeur cherche un changement d'e-mail.
- L-P3-4 : AC 10 « `P ≤ R` portant la référence du rappel » : le rapprochement lit le montant et la contenance du numéro, pas une référence propre au rappel (même référence, D10) : la référence ne distingue rien, le test équivaut à un partiel ordinaire. Le reformuler.
- L-P3-5 : la règle « Rapprochement » lit `F` « par sous-requête » ; le doc de `find_unpaid_invoices_for_window` (`repositories/reconciliation.rs:660-662`) impose la forme jointe (la corrélée est un N+1 déguisé). Le commit `edf2f2f64` a aussi réécrit le « Remède » de M-P2-3 dans le rapport de la P2, entrée d'une passe passée (`CLAUDE.md`, *Recompter*) : une annotation datée aurait suffi.

*Remédiations de la P2 : H-P2-1 (AC 9, T4) et M-P2-2 (deux sites, AC 11) portées au fond ; M-P2-1 portée avec les deux défauts M-P3-3 et M-P3-4 ; M-P2-3 portée à moitié (M-P3-1).*
