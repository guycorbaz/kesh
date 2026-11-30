# Story 67-1c : Frais de rappel dus, abandon et rétablissement (#401)

Status: drafted

*Fiche fille de la [67-1](67-1-frais-de-rappel.md), créée le 2026-11-30 par le découpage D15 de la [67-1a](67-1a-frais-de-rappel-serveur.md). Epic 67, priorité **P1** (#401). **Dépend de la 67-1a** (colonne `invoice_settlements.fee_amount`, `sum_fees_deduped`, règlement avec frais) : elle part après sa fusion. **Migration : oui, non breaking** (une colonne). Modules de production : `kesh-db`, `kesh-api` (deux, sous la borne de cinq) ; l'affichage, les manuels et les notes de version iront à la 67-1b ou à une suite (écran). Livraison : le 2026-12-04 si close à temps, sinon avec #1809.*

## Story

En tant que comptable dont le client ne paie que le reste dû d'une facture rappelée, je veux que Kesh **dise que des frais de rappel restent dus** (hors des livres), et me laisse les **abandonner** puis, si je me suis trompé, les **rétablir**, afin que ni l'oubli ni une erreur de clic ne fassent perdre ces frais.

## Décisions en vigueur (Project Lead, 2026-11-30)

- **D13 — frais dus** : après un paiement du seul reste dû (`P = R`), comme pour tout `R ≤ P < R + F` non entièrement couvert, la facture passe à l'état **« Payée, frais de rappel dus : F' »**, visible en liste et en fiche (l'affichage n'est pas de cette story) ; les frais restent **hors des livres** (aucune créance, aucune écriture) tant que l'utilisateur n'a pas décidé. « Si un rappel pour une facture de 100 est envoyé avec 20 de frais, cela devient une facture de 120 ; si le client ne paye que 100, il reste 20 à payer. »
- **D14 — gestes** : (a) **abandonner les frais** (sans écriture), dans cette story ; (b) rappel du solde des frais et (c) report sur une facture suivante : hors story, **#1809**.
- **D16 — un abandon est réversible** : geste « rétablir les frais », sans écriture, tracé au journal d'audit.
- **D18 — imputation des frais aux rappels, confirmée par l'utilisateur** (Project Lead, 2026-11-30) : **hors de cette story, issue à ouvrir** (voir *Avis sur D18*). D12 garde en attendant son critère de la 67-1a (tout rappel non annulé, tant que `Σ fee_amount > 0`).
- **D19 — paiement croisé avec le rappel** (Project Lead, 2026-11-30) : si la date de valeur du règlement qui solde la facture (`invoice_settlements.settled_on`, `kesh-db/src/entities/invoice_settlement.rs:32`) est **antérieure ou égale** à la date d'envoi d'un rappel (`invoice_reminders.sent_at`, `entities/invoice_reminder.rs:58`, comparée par sa date), les frais de **ce rappel ne sont pas dus** : ils sortent de `F` pour l'état D13 ; la facture est payée, Kesh le dit par une **mention** (champ `dunning_fees_crossed` : niveaux concernés), **sans écriture**.
- **D20 — priorité** : la 67-1c passe **juste après la 67-1a** pour sortir avec elle le 2026-12-04 si possible (sinon, entre-temps, un paiement du reste dû solde la facture sans trace des frais : aucune erreur dans les livres).
- **D15** : découpage de la 67-1a ; cette fiche reprend les MEDIUM de la P4 qui concernent D13, D14 a et D16.

## Avis sur D18 (sans issue ouverte)

D18 **ne tient pas dans la 67-1c** : elle exige une imputation par rappel (stockage neuf, donc seconde migration et colonne ou table de lien), un geste de confirmation à l'écran (frontend, i18n des quatre locales), la lecture de « Rappel N » dans le rapprochement (`kesh-reconciliation`/`kesh-api`) et une révision du critère de D12. Soit au moins `kesh-db`, `kesh-api`, `kesh-reconciliation`, `kesh-i18n` et `frontend`, plus les manuels : **au-delà de cinq modules**, et une règle métier changée (splitting préventif). **Il faut une issue** (à ouvrir par le Project Lead ou sur son accord, § *Priorités des défauts*), à rattacher à la suite de l'Epic 67 ; en attendant, la proposition d'imputation n'existe pas et D12 reste « tout rappel ».

## Constats au code (lus)

- **Facture soldée, non candidate** : `dunning_eligibility.rs:93-94` ne filtre que `paid_at IS NULL` ; une facture « Payée, frais dus » n'est donc plus candidate au rappel.
- **`paid_at` n'est pas une preuve de paiement** : `write_off_invoice` (`crates/kesh-db/src/repositories/invoice_settlements_write.rs:557`) pose `paid_at` sans paiement (solde `write_off`) ; une facture réglée avant `invoice_settlements` porte `paid_at` sans aucune ligne (`:606-608`, commentaire) ; une facture `cancelled` (avoir) peut garder `paid_at`.
- **Routes voisines** : `dunning-pause` et `dunning-resume` sont des **`PUT`** à corps `{version, …}` (`crates/kesh-api/src/lib.rs:893-900`, handlers `pause_dunning`, `resume_dunning` : `validate_version`, `set_dunning_pause`, `routes/dunning_reminders.rs:200`).
- **Clés d'API** : aucune mention de `dunning` dans `docs/api-external.md` ni dans les modules d'authentification (grep vide au 2026-11-30) ; la portée exacte des routes `dunning-*` pour une clé est à lire au T0.
- **Export** : `serialize_invoices_csv` (`crates/kesh-api/src/exports/csv_tables.rs:572`, test d'en-tête exhaustif `:2180`) porte la colonne d'abandon.

## Règles

**État « frais dus » (D13, M-P4-1)** : dérivé, sans colonne propre. Une facture est en état « frais dus » ssi **`status = 'validated'`**, `paid_at` posé, **au moins un règlement non annulé de nature paiement** (hors `write_off`) et `F − Σ invoice_settlements.fee_amount (règlements non annulés) − dunning_fees_waived_amount > 0`, avec `F` = frais non annulés cumulés tous niveaux (`sum_fees_deduped`, 67-1a). Sont donc exclues : une facture passée en pertes (write-off), une facture ancienne réglée sans ligne de règlement, une facture annulée par avoir. Champ de réponse unique, **`dunning_fees_due`** (liste et fiche), absent à zéro (L-P4-1 : un seul nom au contrat d'API).

**Abandon (D14 a, M-P4-2)** : colonne `invoices.dunning_fees_waived_amount DECIMAL(19,2) NULL` (migration propre à cette story, non breaking : la 67-1a pouvant partir seule, D15, les deux ne partagent pas de fichier), qui porte le montant abandonné ; l'annulation du règlement qui rouvre la facture la remet à `NULL`. Route **`PUT /api/v1/invoices/{id}/dunning-fees/waive`**, à corps **`{version}`**, alignée sur `dunning-pause` (`lib.rs:893-900`) : `validate_version`, **409 `OptimisticLockConflict`** si la version a changé, `invoices.version` incrémentée ; Comptable ou Administrateur ; verrou facture puis rappels `FOR UPDATE` (même ordre que la 67-1a) ; refus **`DUNNING_FEES_NOT_DUE`** hors de l'état ci-dessus ; **aucune écriture comptable** ; trace au journal d'audit (`audit_log::insert_in_tx`, facture et montant) dans la même transaction. **Clés d'API** : décision à écrire au T0 *sur le modèle des routes `dunning-*`* : la route suit leur traitement (ouverte ou fermée aux clés comme `dunning-pause`) ; si elles sont ouvertes, le guide `docs/api-external.md` et la garde de routes la déclarent.

**Rétablissement (D16, M-P4-4)** : route **`PUT /api/v1/invoices/{id}/dunning-fees/restore`**, même forme (corps `{version}`, 409, Comptable ou Administrateur, verrous), remet `dunning_fees_waived_amount` à `NULL`, sans écriture, avec trace d'audit ; refus **`DUNNING_FEES_NOT_WAIVED`** si aucun abandon. Le rétablissement ne vaut que tant que la facture est dans l'état « validée, payée » (si le règlement a été annulé, la colonne est déjà `NULL`).

**Paiement croisé (D19)** : pour l'état D13, `F` ne compte que les rappels non annulés dont la date d'envoi est **strictement postérieure** à la date de valeur du règlement qui solde la facture ; les autres sont écartés de `F` et listés dans `dunning_fees_crossed` (niveaux), mention seule, absente si vide. Si le règlement qui solde est annulé, l'état est recalculé avec la nouvelle date.

## Migration

Une migration non breaking : `ALTER TABLE invoices ADD COLUMN dunning_fees_waived_amount DECIMAL(19,2) NULL` (nullable, sans backfill). Export CSV : `serialize_invoices_csv` (`csv_tables.rs:572`) et son test `header_exhaustif` (`:2180`). `.keshbackup` : colonne nullable, import d'une sauvegarde 0.21.0 sans la colonne, test `import_sauvegarde_0_21_0_sans_colonne_abandon` (à ajouter à `crates/kesh-api/tests/admin_full_import_e2e.rs`) ; absente de `ABSENCES_ADMISES_EPIC_37` (colonne nullable non obligatoire, `ColumnConstraint::is_required`, `backup.rs:767`). Schéma de test `crates/kesh-db/test-schema/` et `test_schema_guard.rs` tenus. Contrôles : P1 à P4 (ajout, pas de bump) ; **P5** (ligne et deux totaux de `docs/migrations-idempotence-audit.md`, recomptés après celle de la 67-1a) ; **P6** (`grep -rn "migrations.len()\|apply_migrations_up_to" crates/`, chaque site inspecté) ; **P7** (aucune donnée écrite : `every_data_backfill_migration_is_triaged`) ; **P8** (contrôle sur base persistante). Release `b` : sauvegarde d'avant la mise à jour en tête des notes. Cette migration reste un fichier distinct de celui de la 67-1a, même si les deux partent dans la même release (une migration appliquée ne se modifie plus, P8) ; l'ordre des horodatages se contrôle à l'intégration.

## Critères d'acceptation

1. **État « frais dus » (D13)** : `P = R`, et tout `R ≤ P < R + F` non entièrement couvert : facture soldée, **aucune écriture, aucune créance**, `dunning_fees_due = F'` (frais restants) aux réponses de liste et de fiche ; non candidate au rappel ; `P = R + F` : aucun frais dû. Tests : `P = R`, `R < P < R + F`, `P = R + F` ; annulation du règlement : l'état suit.
2. **Faux positifs écartés (M-P4-1)** : trois tests : (a) facture passée en pertes (write-off) avec un rappel : pas de frais dus, abandon refusé (`DUNNING_FEES_NOT_DUE`) ; (b) facture ancienne réglée sans ligne de règlement : pas de frais dus ; (c) facture annulée par avoir : pas de frais dus.
3. **Abandon (D14 a)** : route `PUT` à corps `{version}` ; Comptable ou Administrateur, Consultation refusée en **403** (code d'erreur constant, celui des routes voisines) ; aucune écriture comptable (comptes et journal inchangés) ; trace d'audit ; l'état disparaît ; refus `DUNNING_FEES_NOT_DUE` sans frais dus ; double abandon refusé ; **409 de verrou** sur version périmée, `invoices.version` incrémentée ; **404** d'une facture d'une autre société. Un test par cas.
4. **Rétablissement (D16)** : après abandon, `restore` remet l'état « frais dus » ; sans écriture ; trace d'audit ; refus `DUNNING_FEES_NOT_WAIVED` ; 409 et 403 comme l'abandon ; l'annulation du règlement après abandon laisse la colonne à `NULL`.
5. **Clés d'API** : la décision écrite (T0) est testée (accès accepté ou refusé selon le modèle des routes `dunning-*`).
6. **Non-régression (L-P4-3)** : une facture « frais dus » (`paid_at` posé) n'entre ni au journal des factures ouvertes, ni aux balances âgées, ni aux rapports ; un test le fixe.
7. Export CSV des factures et `.keshbackup` (import d'une 0.21.0 compris) corrects pour la colonne d'abandon.

8. **Paiement croisé (D19)** : (a) règlement soldant daté du jour de l'envoi du rappel, ou avant : frais de ce rappel non dus, pas d'état « frais dus » pour lui, `dunning_fees_crossed` = [niveau] ; (b) règlement daté du lendemain de l'envoi : frais dus ; (c) deux rappels, un seul croisé : seuls les frais de l'autre restent dus ; (d) aucune écriture ni créance dans les trois cas ; (e) annulation du règlement : état recalculé. Mutations déclarées : comparaison `<` au lieu de `<=` (cas a) et comparaison de la date d'envoi avec `paid_at` au lieu de `settled_on` → test rouge.

## Tâches

- **T0** — Relire les constats au code ; lire la portée des routes `dunning-*` pour les clés d'API et écrire la décision ; `grep` du symptôme (`dunning_fees`, `frais dus`) sur code, i18n des quatre locales, manuels.
- **T1** — `kesh-db` : migration ; colonne d'abandon ; état dérivé (formule de M-P4-1, croisement D19) ; remise à `NULL` à l'annulation du règlement ; tests unitaires (AC 1, 2).
- **T2** — `kesh-api` : champs `dunning_fees_due` et `dunning_fees_crossed` (D19, AC 8) aux réponses de liste et de fiche ; routes `waive` et `restore` (AC 3, 4, 5) ; audit ; export CSV ; `.keshbackup` ; test de non-régression (AC 6, 7).

## Change Log

- 2026-11-30 — Création par le découpage D15 (2026-11-30) ; P4 0/0/5/4 répartie. Reprend D13, D14 a et D16 de la 67-1a, avec M-P4-1 (formule : `status = 'validated'`, règlement de nature paiement ; trois tests), M-P4-2 (`PUT` à corps `{version}`, 409, clés d'API), M-P4-4 (D16, rétablissement) et L-P4-1, L-P4-2 (`serialize_invoices_csv`), L-P4-3, L-P4-4. Dépend de la 67-1a. Passes de validation à faire (P1 complète, contexte frais).
- 2026-11-30 — Remédiation de la validation P5 (de la 67-1a) : D19 portée (AC 8, règle « Paiement croisé », T1, T2), D20 notée, D18 : avis écrit (hors 67-1c, plus de cinq modules, issue à ouvrir), L-P5-3 corrigée (migration propre, deux endroits). Passes de validation à faire.
