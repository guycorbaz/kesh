# Story 67-1c : Frais de rappel restés dus (#401) — retirée (D27)

Status: retired (**retirée par le Project Lead le 2026-12-01**, sous la D27 : ni créance des frais, ni abandon, ni état « frais dus » ; rien ne se développe ; texte gardé pour l'historique ; paiement des seuls frais après le solde : Epic 72, #1817)

*Fiche fille de la [67-1](67-1-frais-de-rappel.md). Epic 67, priorité **P1** (#401). Les versions antérieures restent lisibles : modèle « hors des livres » au commit `5f569f584` (validations P1 à P4), modèle D24 au commit `e2f9e31df`.*

## Proposition de retrait (D27, 2026-12-01)

**Décision D27 du Project Lead du 2026-12-01** : les frais de rappel se comptabilisent à l'encaissement seulement ; des frais non payés ne sont jamais comptabilisés ; la liste des frais impayés et la suggestion à la facture suivante sont **écartées par le Project Lead** le même jour.

**Proposition de l'orchestrateur : retirer la 67-1c**, car rien de son objet ne survit :
- la **créance ouverte des frais** (`open_fees`, champ `dunning_fees_due`) n'existe plus : sans écriture à l'envoi, il n'y a rien au grand livre à montrer ; l'afficher autrement serait la liste des frais impayés, écartée ;
- l'**abandon** total ou partiel, son retour par contre-passation, la table `dunning_fee_waivers`, les routes `waive` et `reverse`, `DocumentKind::DunningFeeWaiver` et les gardes croisées tombent (rien à abandonner : D27 ; D26 remplacée) ;
- **D21 et D22** sont sans objet (le passage en pertes n'a pas de frais comptabilisés à solder) ;
- le **paiement des seuls frais** après le solde de la facture est le seul reste possible ; la D27 ne le tranche pas. Il demanderait de relâcher `chk_invoice_settlements_amount_positive` (migration). Il est **signalé au Project Lead** dans la fiche mère, non retenu ici ; s'il le veut, il entre dans une story à créer (la règle d'encaissement à `R = 0`), non dans cette fiche.

Ce qui de la 67-1c serait encore utile sous la D27 — l'imputation d'un excédent aux frais, le refus d'annuler un rappel dont les frais sont encaissés — est déjà dans la [67-1a](67-1a-frais-de-rappel-serveur.md). **En attendant la décision de retrait**, la fiche reste `drafted` au `sprint-status.yaml` ; le texte ci-dessous, écrit selon la D24, est **caduc** (remplacé par D27) et gardé pour l'historique seulement.

---

## Story (caduque, D24)

En tant que comptable dont le client n'a pas payé tous les frais de rappel, je veux les voir comme une **créance ouverte** de la facture, pouvoir les **encaisser seuls**, les **abandonner** en tout ou en partie par une écriture, et revenir sur un abandon par contre-passation, afin que mes livres disent toujours ce qui reste dû et pourquoi il ne l'est plus.

## Décisions en vigueur (caduques, D24)

- **D24** (fiche mère) — **remplacée par D27 (2026-12-01)** : frais comptabilisés à l'envoi ; paiement partiel des frais et abandon : **une écriture** ; remplace le modèle « hors des livres » de D13 et l'abandon « sans écriture » de D14 a et D16.
- **D1 — TVA** : frais hors du champ ; l'écriture d'abandon n'a ni taux ni `vat_*`, et ne touche pas le décompte de TVA.
- **D13 (revu par D24)** : la facture payée dont les frais ne le sont pas montre « Payée, frais de rappel dus : F' » ; F' est désormais le **solde de la créance des frais**, lu dans les tables, sans aucune logique de date.
- **D14 a (revu)** : abandonner les frais est un geste **avec écriture** ; (b) rappel du solde des frais et (c) report sur une facture suivante : #1809.
- **D16 (revu)** : un abandon est réversible par **contre-passation** de son écriture (date de l'origine, exercice clos refusé, règle de la v0.21.0).
- **D21** : une facture soldée par un passage en pertes ou par un escompte vaut renonciation au reste, **frais compris** : le geste solde aussi la créance des frais, par la même forme d'écriture que l'abandon, dans la même transaction.
- **D22** : un solde par arrondi (`rounding`) ou par frais bancaires (`bank_fees`) n'est pas une renonciation : les frais restent dus.
- **Hors de la story** : **D19** (paiement croisé avec le rappel) → issue à ouvrir ; **D18** (imputation des frais encaissés par niveau, confirmée par l'utilisateur) → **#1810**. D23 tombe avec D19 (les frais encaissés sont acquis : c'est désormais le cas par construction).

## Choix de l'écriture d'abandon : réduction du produit des frais

**Écriture** : `D produit des frais de rappel (compte D2) / C créance (compte de la facture)`, du montant abandonné, journal OD, datée du jour du geste (date du jour lue une fois sur l'horloge de la requête ; inventaire `kesh-api/tests/date_du_jour_garde.rs`), description « Abandon des frais de rappel — facture X ».

**Pourquoi la réduction du produit, et non la perte sur débiteurs** :
- Les frais sont **hors du champ de la TVA** (D1) : la perte sur débiteurs n'apporte ici aucun correctif de TVA (contrairement au passage en pertes d'une facture, où `write_off_invoice` corrige la TVA due) ; la seule différence serait le compte de charge.
- Un abandon de frais est le plus souvent une **renonciation** (geste commercial, rappel parti à tort, paiement croisé), non une créance devenue irrécouvrable : le produit des frais net dit ce qui a réellement été réclamé et maintenu.
- **Un seul compte**, déjà désigné (D2) et déjà gardé (archivage, devise) : aucun réglage neuf, aucune migration de réglage, aucune garde de plus.
- La contre-passation (D16) rétablit exactement le produit et la créance.
- **Cas D21** (passage en pertes ou escompte de la facture) : la part des frais suit la même écriture (réduction du produit), non le compte de la nature de solde : les frais n'ayant pas de TVA, rien ne justifie deux traitements, et le passage en pertes de la facture garde sa ligne de TVA. *Variante écartée* : porter la part des frais au compte de la nature (`bad_debt`) — plus fidèle à l'intention « perte », au prix d'un second chemin d'écriture. Le manuel (67-1b) l'écrit et renvoie au comptable un reclassement éventuel.

## Constats au code (lus le 2026-11-30, `kesh-67-1` à `5f569f584`)

- **Paiement des seuls frais** : `chk_invoice_settlements_amount_positive CHECK (amount > 0)` (`crates/kesh-db/test-schema/0001_schema_squash.sql:869`) interdit une ligne de règlement à `amount = 0, fee_amount > 0`. `settle_invoice` (`invoice_settlements_write.rs:117`) n'a aucune garde « déjà payée » : avec `R = 0`, `classify_payment` de la 67-1a classe `P ≤ open_fees` en `SettlesWithFees { settled: 0, fee: P }`, que la contrainte refuse aujourd'hui.
- **Passage en pertes** : `write_off_invoice` (`invoice_settlements_write.rs:557`) solde le reste (`amount_due`, `:622`), nature `WriteOffNature` (`entities/invoice_settlement.rs:119-128` : `discount`, `bank_fees`, `bad_debt`, `rounding`) ; annulation par `cancel_settlement_in_tx` (`:1028`), contre-passation `:1138` (`reverse_owned_in_tx`, `ClientSettlement`), suppression de la ligne `:1150`, réouverture `:1171` ; annulation d'un règlement groupé `grouped_settlements.rs:1859`.
- **Contre-passation au titre d'un propriétaire** : `reverse_owned_in_tx` (`journal_entries.rs:3174`), `ReversalAuthority` (`:3121`), `CancellationDating::OriginDate` (`:3197-3209`) ; propriétaires : `DocumentKind` (`:2633`), `document_owners` (`:2798`).
- **Lettrage de la pièce** : `discover_invoice_document` (`letterings.rs:1553`), étendu par la 67-1a aux écritures des frais ; s'abstient sur une somme non nulle (`:1771-1773`).
- **Routes voisines** : `dunning-pause` et `dunning-resume`, `PUT` à corps `{version}` (`crates/kesh-api/src/lib.rs:893-900`, `routes/dunning_reminders.rs:200`) sous `comptable_routes`, ouvertes aux clés `read-write`, clé `read` refusée (`middleware/auth.rs:145-147`) ; libellés d'audit `audit_labels.rs:150-151`, garde `tests/audit_label_registry.rs`.
- **Annulation d'un rappel** : `cancel_guarded_in_tx` (67-1a) contre-passe l'écriture **entière** des frais du rappel.

## Règles

**Frais ouverts.** `open_fees(invoice) = F_posé − Σ invoice_settlements.fee_amount − Σ abandons non contre-passés` — la fonction unique de la 67-1a, à laquelle cette story ajoute le dernier terme ; jamais négatif (invariant garanti par les gardes ci-dessous, contrôlé par `DbError::Invariant`). Champ de réponse **`dunning_fees_due`** (liste et fiche des factures), absent à zéro ; en liste, une jointure agrégée, jamais une requête par ligne (`repositories/reconciliation.rs:660-662`).

**Créance ouverte ordinaire.** Une facture payée (`paid_at` posé) dont `open_fees > 0` reste hors des candidates au rappel (`dunning_eligibility.rs:93-94`), hors des factures ouvertes de la facturation ; la créance des frais **reste ouverte au grand livre** (le lettrage de la pièce s'abstient tant que la somme n'est pas nulle) et apparaît dans la vue des postes ouverts. Test de non-régression des rapports.

**Paiement des seuls frais** (règlement manuel). Sur une facture validée dont `R = 0` et `open_fees > 0`, `settle_invoice` accepte `0 < P ≤ open_fees` : ligne `amount = 0`, `fee_amount = P` ; écriture `D contrepartie P / C créance P` ; `paid_at` inchangé ; `version + 1`. La contrainte devient `CHECK (amount >= 0 AND amount + fee_amount > 0)`. `P > open_fees` : `Overpayment`. Proposition automatique par le rapprochement d'un paiement des seuls frais : **hors story**, avec #1809 (QR des seuls frais).

**Abandon (D14 a revu).** Table **`dunning_fee_waivers`** (`id`, `company_id`, `invoice_id`, `amount DECIMAL(19,2) CHECK > 0`, `journal_entry_id` FK, `settlement_id` NULL FK — posé pour un abandon de D21 —, `actor_user_id`, `created_at`). Route **`PUT /api/v1/invoices/{id}/dunning-fees/waive`**, corps `{version, amount?}` : `amount` absent = abandon **total** (`open_fees`), présent = **partiel** (`0 < amount ≤ open_fees`, sinon `DUNNING_FEES_WAIVE_AMOUNT_INVALID`) ; facture validée, `open_fees > 0`, sinon `DUNNING_FEES_NOT_DUE` ; `validate_version`, 409 `OptimisticLockConflict`, `invoices.version + 1` ; Comptable ou Administrateur ; clés comme `dunning-pause` ; verrous facture puis rappels (`lock_for_invoice_in_tx`) ; compte de produit relu et contrôlé (actif, CHF, différent de la créance ; non désigné → `DUNNING_FEE_ACCOUNT_NOT_CONFIGURED`) ; exercice ouvert couvrant le jour (`FISCAL_YEAR_INVALID`), verrou de période (`PERIOD_LOCKED`) ; écriture d'abandon (ci-dessus) ; audit `invoice.dunning_fees_waived` (montant, écriture) dans la même transaction. L'écriture appartient à l'abandon : `DocumentKind::DunningFeeWaiver`, motif `OwnedByDunningFeeWaiver`, `ReversalAuthority::DunningFeeWaiver { waiver_id }` ; le lettrage de la pièce l'inclut.

**Retour d'un abandon (D16 revu).** Route **`PUT /api/v1/invoices/{id}/dunning-fees/waivers/{waiver_id}/reverse`**, corps `{version}` : contre-passation de l'écriture d'abandon (`reverse_owned_in_tx`, `OriginDate` : exercice de l'origine clos → `FISCAL_YEAR_CLOSED`, période → `PERIOD_LOCKED`), suppression de la ligne (comme un règlement annulé), `version + 1`, audit `invoice.dunning_fees_waiver_reversed`. Un abandon de D21 (`settlement_id` posé) ne se retourne pas seul : `DUNNING_FEES_WAIVER_TIED_TO_SETTLEMENT` (on annule le passage en pertes, qui le retourne).

**Gardes croisées.** (a) Annuler un rappel tant qu'un abandon non contre-passé existe sur la facture : refus `REMINDER_FEES_WAIVED` (la contre-passation entière de ses frais rendrait `open_fees` négatif) — on retourne d'abord l'abandon ; ajouté à `cancel_guarded_in_tx`, après D12. (b) Annuler un règlement qui portait des frais (`fee_amount > 0`) quand un abandon postérieur laisserait `open_fees` négatif : le calcul reste positif par construction (l'annulation **augmente** `open_fees`) ; test qui le fixe.

**D21 — passage en pertes ou escompte.** `write_off_invoice` de nature `bad_debt` ou `discount` : dans la **même transaction**, si `open_fees > 0` (lu après le verrou des rappels), un abandon de `open_fees` avec `settlement_id` = le solde créé, écriture de réduction du produit ; audit du solde enrichi (`dunningFeesWaived`). Sur une facture **déjà payée** dont seuls les frais restent ouverts, le passage en pertes de la facture n'existe pas (reste nul) : l'utilisateur abandonne les frais (route ci-dessus). **Annulation du solde** (`cancel_settlement_in_tx`, branche `write_off`) : contre-passe aussi l'écriture d'abandon liée et supprime la ligne, dans la même transaction (ordre : abandon, puis solde).
**D22** : `rounding` et `bank_fees` ne créent aucun abandon ; les frais restent ouverts ; l'utilisateur peut les abandonner ensuite.

**Paiement croisé (D19)** : **hors story** (issue à ouvrir). Geste disponible en attendant : annuler le rappel (frais non encaissés, contre-passation, 67-1a) ou abandonner les frais.

## Migration

Une migration non breaking, fichier distinct de celui de la 67-1a (ordre des horodatages contrôlé à l'intégration ; une migration appliquée ne se modifie plus, P8) : `CREATE TABLE dunning_fee_waivers (…)` (FK `invoices`, `journal_entries`, `invoice_settlements` sans cascade sur les écritures) ; `ALTER TABLE invoice_settlements DROP CONSTRAINT chk_invoice_settlements_amount_positive, ADD CONSTRAINT chk_invoice_settlements_amount_or_fee CHECK (amount >= 0 AND amount + fee_amount > 0)` — **relâchement** d'une contrainte : un binaire antérieur lit toujours la table, mais une ligne `amount = 0` lui serait étrangère ; le retour en arrière passe par la sauvegarde (P1) ; à juger en revue (P3/P4 : pas de `MODIFY` de type, pas de bump attendu, `-- breaking-skip-bump` non requis ; écrire la justification en tête du fichier). Contrôles : **P5** (ligne et totaux de `docs/migrations-idempotence-audit.md`, recomptés après la 67-1a) ; **P6** (`grep -rn "migrations.len()\|apply_migrations_up_to" crates/`) ; **P7** (aucune donnée écrite) ; **P8**. Export CSV de la table neuve (garde de colonnes globale `csv_tables.rs:2875-2876`), `.keshbackup` (table dans `TABLES_TO_TRUNCATE`, après `invoice_settlements` et `journal_entries` ; import d'une 0.22.0 sans la table, test `import_sauvegarde_0_22_0_sans_abandons_de_frais`), schéma de test et `test_schema_guard.rs`.

## Critères d'acceptation

1. **Créance ouverte** : `P = R` après un rappel à frais `F` → facture payée, `dunning_fees_due = F`, aucune écriture de plus, la créance des frais ouverte au grand livre (solde du compte de créance = F pour ce client), facture hors des factures ouvertes et des rappels ; `P = R + F` → `dunning_fees_due` absent, pièce lettrée.
2. **Paiement des seuls frais** : facture payée, `open_fees = 20` : `P = 20` → ligne `amount = 0`, `fee_amount = 20`, écriture banque/créance, `dunning_fees_due` absent, pièce lettrée ; `P = 12` → `dunning_fees_due = 8` ; `P = 21` → refus ; annulation du règlement → `open_fees` revient ; ligne `amount = 0, fee_amount = 0` refusée par la contrainte (test de base).
3. **Abandon total et partiel** : écriture `D produit / C créance`, OD, datée du jour ; total → `dunning_fees_due` absent, pièce lettrée ; partiel `8` sur `20` → `dunning_fees_due = 12` ; `amount = 0`, négatif ou `> open_fees` → `DUNNING_FEES_WAIVE_AMOUNT_INVALID` ; sans frais ouverts → `DUNNING_FEES_NOT_DUE` ; compte non désigné → `DUNNING_FEE_ACCOUNT_NOT_CONFIGURED` ; exercice absent → `FISCAL_YEAR_INVALID` ; 409 sur version périmée, `version` incrémentée ; Consultation → 403 ; facture d'une autre société → 404 ; clé `read` refusée, `read-write` acceptée ; audit ; décompte de TVA inchangé (D1). Un test par cas.
4. **Retour d'un abandon** : contre-passation datée de l'écriture d'abandon ; `dunning_fees_due` rétabli ; exercice de l'origine clos → `FISCAL_YEAR_CLOSED`, rien ne change ; abandon lié à un passage en pertes → `DUNNING_FEES_WAIVER_TIED_TO_SETTLEMENT` ; audit ; l'écriture d'abandon refuse la modification et la contre-passation manuelles (`OwnedByDunningFeeWaiver`).
5. **Gardes croisées** : annulation d'un rappel avec un abandon actif → `REMINDER_FEES_WAIVED` ; après le retour de l'abandon, l'annulation passe et contre-passe les frais ; `open_fees` jamais négatif (mutation : retrait de la garde (a) → `DbError::Invariant` ou solde négatif, test rouge).
6. **D21** : (a) facture non payée avec rappel, passage en pertes → solde de la facture **et** abandon des frais dans la même transaction, `dunning_fees_due` absent ; (b) paiement partiel puis passage en pertes : idem ; (c) paiement partiel puis escompte : idem ; (d) annulation du passage en pertes → les deux écritures contre-passées, frais à nouveau ouverts. Mutation : abandon pour toute nature de `write_off` → (e) et (f) rouges.
7. **D22** : (e) paiement partiel puis solde par **arrondi** ; (f) paiement partiel puis solde par **frais bancaires** : aucun abandon, `dunning_fees_due = F`, abandon manuel accepté ensuite.
8. **Rapports** : une facture payée aux frais ouverts n'entre ni au journal des factures ouvertes ni aux balances âgées de la facturation (non-régression) ; la créance des frais figure au solde du compte de créance et dans la vue des postes ouverts.
9. **Export et sauvegarde** : table `dunning_fee_waivers` à l'export CSV et au `.keshbackup` ; import d'une 0.22.0.
10. **Avoir sur facture rappelée non payée** (comportement constaté, décision à confirmer par le Project Lead) : l'avoir annule le TTC, les frais restent ouverts (`dunning_fees_due = F`), abandon possible. Test qui fixe le comportement ; s'il est changé par décision, l'AC se réécrit.

## Tâches

- **T0** — Relire les constats ; vérifier la forme de `DROP CONSTRAINT` sous MariaDB (version de l'image) et la lecture de la contrainte par le squash ; `grep` du symptôme (`dunning_fees`, `frais dus`, `waive`, `dunning_fees_waived_amount` — nom de l'ancienne fiche, à ne plus employer) sur code, i18n, manuels.
- **T1** — `kesh-db` : migration ; table et repository des abandons ; `open_fees` complété ; paiement des seuls frais dans `settle_invoice` ; `DocumentKind::DunningFeeWaiver`, autorité, lettrage ; gardes croisées dans `cancel_guarded_in_tx` ; D21 dans `write_off_invoice` et `cancel_settlement_in_tx` ; tests (AC 1, 2, 5 à 7).
- **T2** — `kesh-api` : champ `dunning_fees_due` (liste, fiche) ; routes `waive` et `reverse` (AC 3, 4) ; guide `docs/api-external.md` (routes, champ, codes) ; garde de routes ; export, `.keshbackup` (AC 9) ; non-régression (AC 8, 10).
- **T3** — `kesh-i18n` : actions d'audit (`invoice.dunning_fees_waived`, `invoice.dunning_fees_waiver_reversed`) dans `audit_labels.rs` et les quatre locales ; messages de `DUNNING_FEES_NOT_DUE`, `DUNNING_FEES_WAIVE_AMOUNT_INVALID`, `DUNNING_FEES_WAIVER_TIED_TO_SETTLEMENT`, `REMINDER_FEES_WAIVED`, `OwnedByDunningFeeWaiver`.

## Hors périmètre

- **D19, paiement croisé** : issue à ouvrir (orchestrateur, sur accord du Project Lead).
- **D18, imputation par niveau** : #1810.
- Rappel du solde des frais (QR des seuls frais), report sur une facture suivante, proposition automatique d'un paiement des seuls frais : #1809.
- Écran (bouton d'abandon, montant partiel, retour), manuels, notes de version : 67-1b.

## Change Log

- 2026-11-30 — Création par le découpage D15 ; reprise de D13, D14 a, D16 ; validations P1 (Opus) 0/0/4/4, P2 (Sonnet) 0/1/2/4, P3 (Opus) 0/0/4/4, P4 (Sonnet) 0/0/1/4 sur le modèle « hors des livres », remédiées jusqu'à la P3 ; signal de splitting déclaré en P4 (paiement croisé). Rapports au commit `5f569f584`.
- 2026-11-30 — **Refonte D24** : frais restés dus = créance ouverte ordinaire (`open_fees`, champ `dunning_fees_due`) ; paiement des seuls frais (contrainte `amount >= 0 AND amount + fee_amount > 0`) ; abandon total ou partiel **par écriture de réduction du produit des frais** (choix justifié : TVA hors champ, renonciation plutôt que perte, un seul compte désigné), table `dunning_fee_waivers` ; retour par contre-passation datée de l'origine ; D21 en abandon automatique lié au solde, D22 sans abandon ; D19 (issue à ouvrir) et D18 (#1810) sortis ; la colonne `dunning_fees_waived_amount` et toute logique de date (D19, D23) retirées. Statut `drafted` ; validation à reprendre depuis une P1 complète.
- 2026-12-01 — **Décision D27 du Project Lead du 2026-12-01** (frais comptabilisés à l'encaissement seulement ; liste des frais impayés et suggestion à la facture suivante écartées le même jour) : la créance ouverte, l'abandon, `dunning_fee_waivers`, D21 et D22 tombent. **Retrait de la fiche proposé** au Project Lead, avec sa raison (§ *Proposition de retrait*) ; le paiement des seuls frais après le solde, seul reste possible, est signalé dans la fiche mère et non retenu ici. Le corps D24 est gardé, marqué caduc. Statut `drafted` en attendant la décision ; aucune migration ni aucun développement.
- 2026-12-01 — **Retrait décidé par le Project Lead** (proposition de l'orchestrateur acceptée) : statut `retired`, texte gardé. Raison : sous la D27 il n'y a ni créance des frais, ni abandon, ni D21 ni D22 ; le paiement des seuls frais après le solde de la facture relève du relevé de compte de l'Epic 72 (#1817).
