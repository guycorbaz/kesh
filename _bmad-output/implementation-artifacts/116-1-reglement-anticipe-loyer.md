# Story 116-1 : règlement anticipé d'un loyer

Status: review (développée le 2026-12-29 ; revue de code, passe 1 faite, LOW corrigés ; second lot serveur et gates à jouer)

*Rédigée le 2026-12-26, sans interaction, sur `epic/80-baux-loyers` à `aa1b9b50a`. Sources : `epic-116-reglement-loyers.md`,
la section « Epic 116 » de l'epic 80, les fiches 80-5a et 80-5b, le code relu à cette tête, et la branche des Epics 86
et 87 lue à `0eb6caf20`. Elle suppose la 80-5a fusionnée.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : **v0.34.0** (numéro provisoire ; v0.31.0 à la rédaction). Branche :
`story/116-1-reglement-anticipe-loyer`, partie de la branche de l'epic. **Une migration**,
`<horodatage>_rent_early_settlement.sql`, non breaking. Dépend de : 80-5a, et de la reprise de `main` après la 0.30.0
(Epics 86 et 87, TVA). Bloque : 116-2a, 116-2b.

## Ce qui est déjà décidé

- **D1** — Une facture de loyer **validée** admet un règlement daté jusqu'à un mois avant sa date.
- **D2** — Toute autre facture garde la tolérance d'un jour ; une facture de décompte (`statement`) aussi.
- **D3** — L'écriture du règlement garde la **date du paiement**. Kesh ne la déplace pas, et ne passe aucune écriture
  transitoire (Q1, tranchée le 2026-12-26) ; le manuel l'explique.
- **D4** — Un loyer imposable garde la tolérance d'un jour. Repli à la rédaction, **règle définitive** depuis la réponse
  du contributeur (relevée au T0, 2026-12-28) : l'avance d'un mois reste réservée aux loyers sans taxe, jugés sur le code
  de la ligne et non sur le montant.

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
- **À ne pas toucher** — `write_off_invoice` (même refus, tolérance d'un jour) et `WriteOffDialog.svelte`, dont la borne
  reste la date de la facture : une perte ne s'anticipe pas. Côté fournisseur : `for_supplier_*` (sept jours),
  `find_supplier_invoices_masking`, la branche fournisseur de `find_group_candidates`.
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
- **Période verrouillée** : `books_locked_through` se juge à la date du paiement ; refus inchangé. Un **compte gelé**
  (`account_freezes`) à cette date se refuse de même (`ACCOUNT_FROZEN`).
- **Lettrage** : `sync_invoice_in_tx` lettre règlement et vente même sur deux exercices, sous l'exercice ouvert du
  règlement. Dans les postes ouverts **au 31 décembre**, le règlement reste ouvert, puisque le groupe contient une ligne
  postérieure : la somme des postes ouverts égale le solde.
- **Balance âgée** : elle lit les factures, non le grand livre. Une facture soldée d'avance n'y figure plus ; au jour
  donné, elle s'écarte du compte débiteurs de ce montant, jusqu'à la date de la facture.
- **Rappels** : une facture soldée n'est pas candidate ; un loyer réglé en partie d'avance se relance selon son échéance.
- **Annulation** : `paid_at` redevient vide, l'écriture est contre-passée ; rien à changer.

## Écarts laissés (charte d'interface, § 14)

La story change la borne d'un champ et deux phrases ; elle ne met pas le dialogue en entier sur la charte. Règles exercées :
ME6 (aucun code technique), VO3 (ni anglais ni jargon). Écarts de `SettleInvoiceDialog.svelte`, **relus au code** le
2026-12-26 :

| Règle | Écart | Issue |
|---|---|---|
| FO6 | champ de date natif | #1897 (ouverte) |
| FO1, FO3, FO4, ME3 | pas de `FormField` ; erreur calculée à la frappe, en bandeau au pied, non sous le champ | #2277 (ouverte) |
| FO8 | trois `<select>` bruts | #2277 (ouverte) |
| FO7 | montant saisi non aligné à droite ; une saisie libre n'est pas complétée à deux décimales (le montant proposé l'est) | #2277 (ouverte) |
| TE5 | quatre champs dans une fenêtre, non dans un panneau | #2277 (ouverte) |
| BO6 | pendant l'envoi, le bouton ne dit pas ce qui se passe | #2277 (ouverte) |

La nouvelle erreur de l'AC-10 suit l'affichage existant du dialogue. Les deux pages qui l'ouvrent, l'échéancier et la fiche de
la facture, ne changent que d'un paramètre : leurs écarts ne sont pas ceux de cette story ; ils
sont tenus au registre `charte-interface-ecarts.md`, dont NA4 est déjà corrigé (vérifié au code le 2026-12-26).

**Pourquoi le champ natif reste.** `DateInput` n'est pas un remplacement simple ici. Il ne lit la date qu'à la sortie du champ
ou à Entrée, et garde l'ancienne quand le texte est illisible : sans refus neuf dans le dialogue, le règlement partirait à la
date précédente. Il faut aussi reprendre l'ordre des messages et leurs tests Vitest. La date
native relève de #1897, par la ligne 57 du registre, qui nomme ce dialogue ; l'ordre des messages et les tests se reprendront avec elle.

## Modules touchés (règle de splitting préventif)

**Cinq** : `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/invoices`, `frontend/…/reconciliation` (un libellé). C'est la
borne. Au premier recyclage, le dialogue de la fiche sort en story à part : la proposition et le règlement groupé
suffisent à l'usage courant.

## Critères d'acceptation

### Base

1. **AC-1 — `CHECK` remplacé**, en **un seul** `ALTER TABLE invoices DROP CONSTRAINT …, ADD CONSTRAINT …`, du même nom,
   pour ne jamais laisser la table sans contrainte (à défaut, au T0 : deux instructions rejouables, `IF EXISTS` et
   `IF NOT EXISTS`) :

   ```sql
   CHECK (paid_at IS NULL
          OR DATE(paid_at) >= date - INTERVAL 1 DAY
          OR (lease_kind <=> 'rent' AND DATE(paid_at) >= date - INTERVAL 1 MONTH))
   ```

   ⚠️ `<=>`, jamais `=` : avec `lease_kind` vide, `=` rend `NULL`, et un `CHECK` inconnu **passe**. La contrainte ne
   protégerait plus aucune facture ordinaire. La base est plus large que le code sur un seul point, la TVA (AC-2).

### Règle

2. **AC-2 — Une seule condition d'anticipation.** `RENT_ADVANCE_ALLOWED_SQL`, dans `reconciliation.rs`, alias `i` : vraie
   si `i.lease_kind <=> 'rent'` et si **aucune ligne n'est soumise à la TVA** (`NOT EXISTS`) : ni taux `vat_rate > 0`, ni
   code TVA qui porte une catégorie de taux (`vat_codes.rate_category`), même à zéro franc d'impôt (D4). La requête commune proscrit les formes
   corrélées ; celle-ci est admise, car elle lit une clé indexée et ne s'évalue que pour les loyers. Le doc-comment le dit. Aucun équivalent en Rust : une fonction
   `rent_advance_allowed(executor, company_id, invoice_id)` exécute cette même expression. **C'est l'endroit à changer**
   après la réponse du contributeur ; son commentaire le dit.
3. **AC-3 — Une seule borne.** Un règlement daté `D` est admis pour une facture datée `F` si `F ≤ D + 1 jour`, ou si
   l'anticipation est permise et `F − 1 mois ≤ D`. Le mois est calendaire, ramené au dernier jour du mois court (31 mars
   → 28 février). L'expression part toujours de `F`, en SQL (`i.date - INTERVAL 1 MONTH`) comme en Rust
   (`checked_sub_months`) : `D + 1 mois` donnerait un autre jour aux fins de mois.
4. **AC-4 — `InvoiceDateWindow`** gagne la date du paiement et `check` reçoit la permission dans une petite
   structure, à un champ ici ; la 116-2b y ajoute le second (l'ancienneté levée) sans booléen voisin. Ses constructeurs et la
   fenêtre fournisseur ne changent pas de résultat. Les doc-comments « Pourquoi l'acceptation fait foi » et l'inventaire
   des sites non résolus sont récrits, avec les sites inchangés de l'état des lieux.

### Les quatre chemins

5. **AC-5 — Proposition.** Les deux lectures de factures client proposent un loyer daté jusqu'à un mois après le
   paiement. Le reste ne bouge pas : montant, ancre de 30 jours, ordre d'imputation, plafond de 50. Conséquence
   voulue : à note égale, payé le 27 décembre, le loyer de décembre encore ouvert passe **avant** celui de janvier. La
   116-2b l'affiche sur la ligne (mois réglé, mois restant dus) et laisse choisir l'autre ; quand le payeur n'est pas
   reconnu avec certitude, elle peut imposer un choix.
6. **AC-6 — Acceptation unitaire et règlement groupé.** Même règle. Un groupe peut réunir décembre et janvier. La
   recherche de factures du groupe trouve les loyers à venir.
7. **AC-7 — Règlement depuis la fiche** (`settle_invoice`) : même règle, sous le verrou de la facture.
   `write_off_invoice` garde un jour.
8. **AC-8 — Refus, sans champ neuf.** Code, raison et `details` inchangés (`payment_date_before_invoice_date`,
   `tolerance_days: 1`) ; le guide de l'API dit que, pour un loyer, la borne est d'un mois. Deux libellés deviennent
   **neutres**, vrais dans les deux cas (§ « Textes ») : `reconciliation-failed-payment-before-invoice`, et le message du
   serveur pour `settledOnBeforeInvoiceDate`, sous une clé neuve, car le dialogue garde l'ancienne pour une facture
   ordinaire. Ce message sert aussi le refus de `write_off_invoice` : il parle de « la date », non de la date de règlement. Ce refus ne s'atteint presque plus que par un appel direct.
   Seul le dialogue de la fiche nomme le premier jour admis ; l'API et le rapprochement rendent `tolerance_days: 1` même
   pour un loyer, ce que le guide de l'API explique (relevé L1 de la revue de code, conforme, rien à changer).
9. **AC-9 — Réponses de facture.** Champ additif `settlementAllowedFrom` (date ou `null`) : `F − 1 mois` quand
   l'anticipation est permise, `null` sinon, et `null` hors d'une facture validée et non soldée ; dans le détail et dans
   la liste (que l'échéancier réemploie). Calculé avec l'expression de l'AC-2, sur les seules factures de la page rendue.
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
| `invoice-error-settled-on-too-early` | La date précède de trop celle de la facture. | Das Datum liegt zu weit vor dem Rechnungsdatum. | La data è troppo anteriore a quella della fattura. | The date is too far before the invoice date. |
| `reconciliation-failed-payment-before-invoice` (récrite) | Le paiement est daté trop tôt avant la facture : il ne peut pas la régler. | Die Zahlung liegt zu weit vor dem Rechnungsdatum: Sie kann die Rechnung nicht begleichen. | Il pagamento è troppo anteriore alla data della fattura: non può saldarla. | The payment is dated too long before the invoice: it cannot settle it. |

## Tests et mutations

Tests rouges d'abord.

- **`kesh-db`**, `tests/invoice_settlement.rs` : `check_admet_un_loyer_un_mois_avant` ;
  `check_refuse_une_facture_ordinaire_deux_jours_avant` (écriture SQL directe, `lease_kind` vide) ;
  `check_refuse_un_decompte_deux_jours_avant` ; `settle_loyer_un_mois_avant_puis_un_jour_de_trop` ;
  `settle_loyer_imposable_garde_un_jour` ; `perte_sur_loyer_garde_un_jour` ;
  `loyer_anticipe_a_cheval_sur_deux_exercices` (écritures, exercices, lettrage, postes ouverts au 31.12, soldes au 31.12
  et au 01.01) ; `loyer_anticipe_exercice_clos_refuse` ; `loyer_anticipe_periode_verrouillee_refuse` ; `loyer_anticipe_compte_gele_refuse` ;
  `partiel_anticipe_puis_solde_pose_paid_at` ;
  `loyer_exonere_code_anticipe_en_contre_prestations_recues` (transfert de TVA de base, sans impôt, à la date du paiement) ; `annuler_un_reglement_anticipe`.
- **`kesh-db`**, `tests/reconciliation_repository.rs` : `loyer_a_un_mois_propose`, `loyer_a_un_mois_et_un_jour_ecarte`,
  `facture_ordinaire_a_deux_jours_ecartee`, `borne_mensuelle_sql_et_rust_d_accord` (F et D sur les fins de mois,
  29 février compris), `decembre_ouvert_passe_avant_janvier`, `loyer_imposable_a_dix_jours_non_propose`,
  `loyer_anticipe_trop_paye_de_trois_centimes_lu`.
- **`kesh-db`**, `tests/grouped_settlements.rs` et `tests/reconciliation_group_candidates.rs` :
  `groupe_decembre_et_janvier`, `candidats_du_groupe_portent_le_loyer_a_venir`, `groupe_refuse_un_loyer_imposable`,
  `candidats_du_groupe_sans_loyer_imposable`, `fournisseur_inchange`.
- **Concurrence** : `deux_reglements_anticipes_du_meme_loyer` — fiche et rapprochement ensemble : un seul aboutit.
- **`kesh-api`**, `tests/reconciliation_e2e.rs`, `reconciliation_group_e2e.rs`, `invoice_echeancier_e2e.rs` :
  acceptation, `accepter_un_loyer_imposable_a_dix_jours_refuse`,
  `loyer_anticipe_trop_paye_retient_la_regle` (proposition et acceptation de la règle), `settlementAllowedFrom` dans le détail et la liste (`null`
  pour un brouillon, une facture soldée et **un loyer imposable**) ;
  `refus_trop_tot_porte_le_libelle_neutre`, pour un règlement et pour un solde du reste : l'assertion porte sur le **message rendu**, non sur le code,
  et attend « La date précède de trop celle de la facture. » (`invoice-error-settled-on-too-early`) ; l'ancien texte la fait rougir. Les tests existants gardent leurs attentes, hors les deux libellés neutres.
- **Migration**, `tests/migrations_upgrade_path.rs` : une base peuplée d'une facture payée la veille de sa date passe ;
  SQL de retour exécuté, et refusé quand un loyer a été payé plus d'un jour d'avance.
- **Vitest** : `SettleInvoiceDialog.test.ts` (borne, phrase, facture ordinaire inchangée), `failed-proposal-label.test.ts`.
- **Playwright** : `reconciliation-rent-advance.spec.ts` — loyer du 1er proposé pour un paiement du 27, accepté.

| Mutation | Test qui rougit |
|---|---|
| M1 : `=` au lieu de `<=>` dans le `CHECK` | `check_refuse_une_facture_ordinaire_deux_jours_avant` |
| M2a : condition de TVA ignorée, règlement depuis la fiche | `settle_loyer_imposable_garde_un_jour` |
| M2b : idem, proposition | `loyer_imposable_a_dix_jours_non_propose` |
| M2c : idem, acceptation | `accepter_un_loyer_imposable_a_dix_jours_refuse` |
| M2d : idem, règlement groupé | `groupe_refuse_un_loyer_imposable` |
| M2e : idem, recherche du groupe | `candidats_du_groupe_sans_loyer_imposable` |
| M2f : idem, `settlementAllowedFrom` | `settlementAllowedFrom` d'un loyer imposable |
| M3 : genre de facture ignoré dans la requête | `facture_ordinaire_a_deux_jours_ecartee` |
| M4 : `D + 1 mois` au lieu de `F − 1 mois` | `borne_mensuelle_sql_et_rust_d_accord` |
| M5 : garde groupée inchangée | `groupe_decembre_et_janvier` |
| M6 : tolérance étendue à la perte | `perte_sur_loyer_garde_un_jour` |
| M7 : écriture datée de la facture | `loyer_anticipe_a_cheval_sur_deux_exercices` |

## Recette visuelle

Données inventées, thème clair, hors du dépôt : dialogue de règlement d'un loyer (phrase visible), date trop ancienne
refusée, facture ordinaire inchangée ; ligne de rapprochement d'un loyer à venir.

## Tâches

- [x] **T0 — Départ** : relire la 80-5a livrée, puis, sur la base qui porte la 0.30.0, les quatre gardes,
  `accept_one_invoice` et `vat_transfert.rs` : l'état des lieux les a lus avant elle. Éprouver sur la MariaDB du dépôt que `INTERVAL 1 MONTH` et `<=>` sont
  admis dans un `CHECK`, que l'`ALTER TABLE` unique passe avec le même nom de contrainte, et que `chrono` et MariaDB ramènent les fins de mois au même jour. Réponse du contributeur ?
- [x] **T1 — Tests rouges** ; commit.
- [x] **T2 — Migration** (AC-1) et ses suites : en-tête (non breaking, `min_required` inchangé), SQL de retour, qui
  échoue s'il existe un loyer payé plus d'un jour d'avance et se joue **avant** celui d'`invoice_lease_link`, dont il lit la
  colonne (à dire en en-tête), empreinte `migrations.sha384`, squash,
  `test_schema_guard.rs`, ligne d'audit et ses deux totaux (P5), sites positionnels relus (P6), DDL seul, rien au registre
  des rejeux (P7). La migration publiée de 2026-04 ne se touche pas (P8). Commit.
- [x] **T3 — Règle et dépôt** (AC-2 à AC-7) ; commit.
- [x] **T4 — Routes, refus, réponses, guide de l'API** (AC-8, AC-9) : dans `docs/api-external.md`, le refus d'un règlement
  antérieur, le § « Dates » de l'acceptation, la recherche de factures du groupe et les refus du règlement groupé ; commit.
- [x] **T5 — Écran et textes** (AC-10) ; compteur `sitesTotal` ; commit.
- [x] **T6 — Manuel** (`.tex` seulement, marqueurs à la suite du plus grand).
  - **Utilisateur** — `reconciliation-bancaire.tex` : le § « Une facture datée de plus d'un jour après le paiement… », qui
    cite l'ancien libellé, l'algorithme, et le § « À score égal, la facture échue la première », qui parle de la seule facture
    du lendemain ; `facturation.tex` : la règle marquée `R421` et le refus
    marqué `R422`, qui vaut aussi pour un loyer (liste close ci-dessous) ;
    `faq-et-depannage-utilisateur.tex` : l'entrée des factures non proposées ; `factures-recurrentes.tex` : une sous-section
    « Un loyer payé d'avance » ; `rapports-comptables.tex` : la balance âgée, dont la règle « le total général réconcilie avec
    le compte débiteurs » gagne son exception, un loyer réglé avant la date de sa facture, jusqu'à cette date. Règles visibles : un mois d'avance, facture validée seulement ; les autres factures, un
    jour ; un loyer imposable, un jour ; la facture doit être validée **avant** le rapprochement ; à défaut d'indication du
    locataire, décembre impayé passe avant janvier ; l'écriture porte la date du paiement ; le client et le compte débiteurs sont créditeurs dans
    l'intervalle ; au bouclement, le bilan montre un débiteur négatif, le résultat des deux années est juste, et la
    régularisation éventuelle suit § « Les transitoires de fin d'exercice » (renvoi, sans répéter l'écriture) ; relevé
    importé après la clôture, période verrouillée ou compte gelé : refus ; une perte ne s'anticipe pas ; une facture de
    loyer écrite à la main n'a pas cette tolérance.
  - **Administrateur** — `mise-a-jour-de-kesh.tex` : un paragraphe pour la migration, le total recompté, l'ordre et la
    condition du SQL de retour.
- [ ] **T7 — Mutations** M1 à M7 (M2 en six sites), recette visuelle. *Partiel* : M2c, M2f, M6, M7 et deux captures restent.
- [ ] **T8 — Gates** : base remise à zéro, gate complet même en cours de boucle (`kesh-db`), E2E complet au dernier
  commit de code, Dev Agent Record, push de la branche `story/…`.

### Liste close des passages (relevée le 2026-12-26, à refaire au T0)

`grep`, sans tenir compte de la casse, de « d'un jour », « lendemain », « veille de sa », « antérieur à », « postérieur »,
« précède », « tolérer », « datée au plus », « daté d'avance », « avant la facture », « date de règlement », « date du solde »,
« réconcilie » et `tolerance_days`, sur les `.tex` des deux manuels, le guide de l'API, `website/`, `README.md`, les brochures et
les fiches techniques.

| Document | Passage | À écrire |
|---|---|---|
| `reconciliation-bancaire.tex` | l'algorithme : « au plus un jour avant la date de la facture » | un mois pour un loyer |
| idem | « Une facture datée de plus d'un jour après le paiement n'est pas proposée », ancien libellé et phrase sur la fiche compris | **la règle, une fois** ; les autres y renvoient |
| idem | « À score égal » : la facture « du lendemain » | un loyer à venir n'est pas échu non plus |
| idem, § du règlement groupé | la recherche, « avec la même tolérance » ; le refus d'une facture « datée après le paiement » | l'exception, par renvoi |
| `facturation.tex` | `R421` | l'exception du loyer, à l'écran comme au rapprochement |
| idem | `R422`, solde du reste | **la règle ne change pas** : ajouter « loyer compris » |
| `faq-et-depannage-utilisateur.tex` | facture datée de plus d'un jour après le paiement | l'exception, par renvoi |
| `rapports-comptables.tex` | balance âgée, « le total général réconcilie » | un loyer réglé d'avance |
| `factures-recurrentes.tex` | passage neuf | « Un loyer payé d'avance » |
| `docs/api-external.md` | refus d'un règlement antérieur ; § « Dates » de l'acceptation ; recherche de factures du groupe ; refus du règlement groupé ; « daté de la veille de sa facture » (relevé du client) | un mois pour un loyer ; `settlementAllowedFrom` |

**Relus, rien à changer** : `ecritures-comptables.tex` (les transitoires, et la fenêtre de 30 jours, qui va à la 116-2b) ; le
refus de date du solde du reste au guide de l'API ; les passages sur les factures fournisseur et sur l'échéance ; le site, le
README, les brochures et les fiches techniques, sans occurrence.

## Dev Notes

- **Sauvegarde, import, export, audit** : aucune table ni colonne ne change. Une sauvegarde plus ancienne respecte le
  nouveau `CHECK`, plus large. Une sauvegarde neuve est refusée par une version antérieure, comme toujours.
- **Angles morts assumés** : une facture de loyer saisie à la main n'a pas de `lease_kind` ; un bail trimestriel garde un
  mois d'avance, non trois ; un rappel annulé entre proposition et acceptation, comme aujourd'hui ; un taux ajouté par
  dévalidation puis revalidation est impossible une fois la facture réglée.
- **TVA** : le code des Epics 86 et 87 est dans `main` avant cette story. `transfert_du_reglement_in_tx` écrit, pour un loyer
  exonéré codé payé d'avance, un transfert de base sans impôt à la date du paiement : un test ordinaire de la story le joue.
- **La borne de 30 jours après l'échéance ne change pas ici** : les passages du manuel qui la disent, dont celui
  d'`ecritures-comptables.tex`, vont à la 116-2b, qui la lève.
- **Périmètre exclu** : référence structurée, paiement partiel proposé (116-2a), choix entre loyers (116-2b), écriture
  transitoire, tolérance élargie aux factures ordinaires.

### Écarts entre l'epic et le code

1. L'epic 80 comptait un texte de rapprochement ; il faut aussi le dialogue de la fiche, plus strict que le serveur.
2. L'epic 80 parlait d'un seul `CHECK` ; quatre gardes du code portent la même règle.
3. Le `CHECK` décrit par le modèle (§ 4.2) laisserait passer toute facture ordinaire s'il s'écrivait avec `=`.

## Questions

- **Q1 (Project Lead)** — Tranchée le 2026-12-26 : pas d'écriture transitoire automatique.
- **Contributeur de la TVA** — Répondu, `epic-charges-projet.md` (commit `3d2d2f266`) : « **Loyer payé avant la date de sa
  facture** : l'avance d'un mois reste réservée aux loyers sans taxe, jugés sur le code de la ligne et non sur le montant. »
  AC-2 devient la règle, sans changement de code.

## Notes de version

- Un loyer peut être réglé, et proposé au rapprochement, jusqu'à un mois avant la date de sa facture, si celle-ci est
  validée et sans TVA. Les autres factures gardent leur tolérance d'un jour.
- API : champ `settlementAllowedFrom` dans les réponses de facture.
- ⚠️ Une migration : sauvegarde complète avant la mise à jour.

## Change Log

- 2026-12-26 — Fiche rédigée.
- 2026-12-26 — **Réponse du Project Lead** : Q1, pas de régularisation automatique. L'affichage des mois réglés et restant
  dus est repris de la 116-2b, par renvoi.
- 2026-12-26 — **Validation, passe 1** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt, `kesh-gate-logs/e116/validation-116-1-2a-3-p1.md`). CRITICAL 0, HIGH 0, MEDIUM 2,
  LOW 9, aucun réfuté, tous corrigés. **MEDIUM** : M1, manuel d'administration, ordre et condition du retour ; M2, un test
  négatif de loyer imposable et une mutation par chemin. **LOW** : `ALTER` unique (L1) ; `tolerance_months` retiré,
  libellés neutres (L2, L3) ; compte gelé (L4) ; renvoi aux transitoires (L5) ; `settlementAllowedFrom` borné (L6) ; sites
  inchangés écrits (L7) ; test du retour refusé (L8) ; accord avec la 116-2b (L9). Après la passe : 11 critères, 9
  tâches (T0 à T8), 11 mutations.

- 2026-12-26 — **Validation, passe 2** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-1-2a-3-p2.md`).
  CRITICAL 0, HIGH 0, MEDIUM 1, LOW 3, prémisses relues au code, aucun réfuté, tous corrigés. **MEDIUM** : M1, exception de
  la balance âgée au manuel. **LOW** : `settlementAllowedFrom` d'un loyer imposable, M2f (L1) ; loyer anticipé trop payé
  (L2) ; structure passée à `check` (L3). Même jour, décision du Project Lead : release 0.31.0, après la 0.30.0 de TVA, dont
  le code sera présent. Après la passe : 11 critères, 9 tâches (T0 à T8), 12 mutations.
- 2026-12-26 — **Validation, passe 3** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-1-2a-3-p3.md`). CRITICAL 0,
  HIGH 0, MEDIUM 1, LOW 3, prémisses relues au code, aucun réfuté, tous corrigés. **MEDIUM** : M1, section « Écarts laissés » ;
  le champ de date natif reste, avec son motif. **LOW** : promesse sur les mois restant dus retirée du manuel, elle va à la
  116-2b (L1) ; forme corrélée admise et dite (L2) ; message commun à la perte, « La date » (L3). Sites du guide de l'API et du
  § de l'imputation nommés.
  Après la passe : 11 critères, 9 tâches (T0 à T8), 12 mutations.
- 2026-12-26 — **Validation, passe 4** (ciblée sur `3610cc297`, contexte frais, Sonnet ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-1-p4-ciblee.md`). CRITICAL 0, HIGH 0, MEDIUM 2, LOW 2. **Recyclage déclaré** : M1 est né du
  correctif de la passe 3, qui recopiait un registre d'écarts périmé. Remède plus simple : la section se réduit au dialogue,
  relu au code. M2 : `R422` nommé et liste close des passages. **Prémisse en partie réfutée** : le refus `R422` porte sur le
  solde du reste, que `write_off_invoice` garde à un jour (AC-7) ; il reste vrai pour un loyer. **LOW** corrigés : motif E2E
  faux retiré (L1) ; test du message rendu (L2). Aucune règle ne change. Après la passe : 11 critères, 9 tâches (T0 à T8), 12 mutations.
- 2026-12-26 — « Écarts laissés » : l'issue #2277, ouverte ce jour, remplace « à tracer ». Aucune règle ne change.
- 2026-12-26 — **Validation, passe 5** (ciblée sur `19b90d0cd` et `a5ab99069`, contexte frais, Haiku ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-1-p5-ciblee.md`). CRITICAL 0, HIGH 0, MEDIUM 1, LOW 4. **M1 reclassé LOW par
  l'orchestrateur** : la passe 4 demandait une phrase pour les deux pages, elle y était, seul le renvoi au registre manquait ; il
  est ajouté. **LOW** : FO7 précisé (L1) ; #1897 par la ligne 57 du registre (L2) ; message français attendu et objet de
  l'assertion écrits (L3) ; L4 sans objet ici, il vise le rapport de la passe 4. Texte seul, contrôlé par `grep` ; aucune règle
  ne change.
- 2026-12-26 — **Validation terminée, cinq passes.** Findings (CRITICAL/HIGH/MEDIUM/LOW) : 0/0/2/9 (Fable 5.2), 0/0/1/3
  (Opus 5.6), 0/0/1/3 (Fable 5.2), 0/0/2/2 (Sonnet, ciblée), 0/0/1/4 (Haiku, ciblée), soit 0/0/0/5 après le reclassement de M1.
  Un recyclage, déclaré à la passe 4. 11 critères, 9 tâches (T0 à T8), 12 mutations.

- 2026-12-29 — **Revue de code, passe 1** (complète, contexte frais, Fable, sur `6e51752a6` ; rapport hors dépôt,
  `kesh-gate-logs/e116/revue-116-1-p1.md`). CRITICAL 0, HIGH 0, MEDIUM 0, LOW 7. **L1** : conforme à l'AC-8, dit à la
  fiche. **L2** : trois commentaires récrits. **L3** : ligne d'audit complétée. **L4** : état, tâches, AC-2. **L5** : la
  permission d'un loyer n'est lue que si la borne d'un jour est dépassée (règlement groupé, acceptation unitaire).
  **L6** : prémisse écartée au code, la catégorie d'un code employé ne change pas ; test de cloisonnement ajouté pour les
  deux lectures. **L7** : le test de concurrence dit ce qu'il garde. Aucune règle ne change.
- 2026-12-29 : **revue de code, passe 2** (ciblée sur 6e51752a6..8d6f5f88c, Sonnet) 0/0/0/3 : règle de la période de TVA déposée mise sur sa propre
  ligne ; repères du manuel renumérotés R3300 à R3312 (R2270 à R2273 et R2282 pris ailleurs) ; la borne redite chez deux appelants est laissée, la condition reste
  lisible. **Revue terminée** : P1 Fable 0/0/0/7, P2 Sonnet ciblée 0/0/0/3. Restent le second lot au serveur, le gate complet et l'E2E complet.
- 2026-12-29 — **Spec E2E adaptée à la 116-2a** : au premier passage du poste, `reconciliation-rent-advance.spec.ts` a rougi. Son paiement de
  1480 francs, du même locataire, est proposé depuis la 116-2a pour le loyer de 1500 francs payé en moins ; elle n'attendait aucune
  proposition. Le code est juste, l'assertion change : le loyer est la seule candidate, la facture ordinaire n'y figure pas.
  Le reste du poste de la 116-2a est vert ; la spec accordée n'a pas encore été rejouée. Ses 33 mutations d'écran sont prouvées, rejugées
  depuis les journaux par l'orchestrateur : les couleurs du terminal cachaient « FAIL » au script, corrigé depuis.

## Dev Agent Record

### Agent Model Used

Claude Opus 5.6.

### Debug Log References

- **Premier lot au serveur** (`poste-116-1-a`, tête `14987dcb2`, 2026-12-29), coupé par le plafond de 90 minutes pendant
  les mutations :
  - rouge, au commit des tests `058a1d85c`, six binaires de `kesh-db` : 198 tests, 183 verts, 15 rouges, tous
    d'anticipation ; les tests du `CHECK` et la montée et le retour de la migration y sont déjà verts ;
  - vert, mêmes binaires et tests unitaires de `reconciliation` : 225 sur 225 ; `cargo fmt` vert ;
  - `kesh-api` et clippy : **non établis**. Un test unitaire de `invoices.rs` appelait `reponse_echeancier` sans son
    argument neuf ; rien n'a compilé. Corrigé ;
  - `npm run check` vert ; Vitest ciblé 5989 sur 5989 (300 fichiers) ;
  - `lint-i18n-ownership` **rouge**, deux clés neuves du dialogue absentes de sa liste (dette #30, comme les autres clés
    du dialogue). Ajoutées ; rejoué vert sur la station ;
  - spec E2E de la story : 1 verte (rapprochement), 1 **rouge** (fiche). La spec visait `settle-error`, bandeau du refus
    du serveur, au lieu de `#settle-client-error`. Spec corrigée, non rejouée ;
  - mutations rouges, chacune sur son test : M1, M2a, M2b, M2d, M2e, M3, M4, M5. M2c et M2f n'ont rien prouvé : le binaire
    de test de `kesh-api` ne compilait pas, mutation ou non. M6 et M7 non jouées.
- Après correction, sur la station : `cargo check -p kesh-api --tests` vert ; M2c, M2f, M6 et M7 compilent
  (`cargo check` du crate).
- **Reste à jouer** — second lot `poste-116-1-b`, prêt, non lancé : `kesh-api` (tests unitaires et sept binaires), trois
  binaires de `kesh-db` touchés par la correction des LOW, clippy, lint, spec E2E et ses captures, mutations M2c, M2f, M6,
  M7, M2d et M5 (rejouées, leur ligne a changé), M8 et M9 (cloisonnement par société des deux lectures). Puis gate complet et E2E complet, à l'orchestrateur.
- Recette visuelle : deux captures sur quatre (règlement d'un loyer, rapprochement) ; les deux autres suivent la spec.
- Migration, sur la base de la story : les 122 premières puis la 123e (base montée, sans données), et le squash régénéré
  depuis une base neuve, 123 migrations, rejeu vérifié par `scripts/regen-test-schema.sh`.

### Completion Notes List

- **T0** — Prémisses relues à `ec2554520` : les quatre gardes sont celles de l'état des lieux, aucun autre site n'admet un
  jour. `INTERVAL 1 MONTH` et `<=>` passent dans un `CHECK` de la MariaDB du dépôt, l'`ALTER TABLE` unique garde le nom,
  et `chrono` et MariaDB ramènent les fins de mois au même jour.
- **D4 confirmée** par le contributeur ; elle se juge sur le **code**. `RENT_ADVANCE_ALLOWED_SQL` écarte donc aussi une ligne
  à zéro franc d'impôt dont le code porte une catégorie de taux, et non le seul `vat_rate > 0` de l'AC-2.
- **P6** : seul `migrations_upgrade_path.rs` compte par position (total 123, garde bruyante) ; les autres sites résolvent
  par version. **P7** sans objet, DDL seul. **P5** : 123 lignes, 15 `yes`, 108 `tracked-by-sqlx`.

- **Catégorie de taux d'un code employé** (L6) : `PUT /vat-codes/{id}` la refuse (`409 VAT_CODE_IN_USE`,
  `routes/vat_codes.rs`), `invoice_lines.vat_code_id` figurant aux `EMPLOIS` ; la réinstallation du jeu suisse ne l'écrit
  jamais. Angle mort assumé : le décompte des emplois est lu sans verrou, une ligne codée dans le même instant peut y échapper.
- **Concurrence** (L7) : `deux_reglements_anticipes_du_meme_loyer` garde le verrou existant de la facture, que la story ne
  touche pas. Sans l'anticipation, il rougit sur son montage, non sur un double encaissement.

### Écarts à la fiche

1. AC-2 : condition sur le code de la ligne en plus du taux (ci-dessus) ; l'AC-2 a été alignée après la revue de code.
2. AC-9 : `settlementAllowedFrom` est **absent** de la réponse d'un geste, qui ne le calcule pas, comme les champs `sale*` ;
   l'écran garde la valeur lue.
3. `find_group_candidates` reçoit la fenêtre entière, non plus sa seule borne haute.
4. Le test `loyer_exonere_code_anticipe_en_contre_prestations_recues` est dans `vat_transfert_client_e2e.rs`
   (`kesh-api`), dont il emploie le montage.

### File List

Voir `git diff --stat ec2554520`.
