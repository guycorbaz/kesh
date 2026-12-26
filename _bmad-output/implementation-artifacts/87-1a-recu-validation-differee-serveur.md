# Story 87-1a : Reçu — validation en rôles différés, côté serveur

Status: done

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception, story 7.1, moitié serveur).
Fiche écrite le 2026-12-10 en mode non interactif, à la tête de `epic/tva-7-recu` (`061a2389e`) ; les choix sont
écrits sous « Choix autonomes et questions produit » (C-1a-k, Q-1a-k), à reporter au registre par l'orchestrateur.
Story déjà découpée au kickoff : l'écran est 87-1b, le transfert au règlement 87-2a et 87-2b. **Elle ne se
développe qu'après la reprise de l'Epic 85** (C-0-1) : les lignes codées des documents n'existent pas encore sur la
branche ; ce qu'elle en attend est écrit comme interface (§ Dépendances) et se recontrôle à l'étape 0.*
*Réalignée à l'étape 0 du développement (2026-12-17) sur le code des Epics 104 et 85 repris dans la branche (fusions
`8fc4dc290` et `a3e000764`, tête `ca6d3c0db`) : les lignes citées au § Contexte et aux AC sont celles de cette tête
(Change Log, entrée du 2026-12-17).*

## Story

En tant que **Comptable ou Administrateur** d'une société assujettie qui décompte selon les **contre-prestations
reçues** (art. 39 al. 2 LTVA, autorisation de l'AFC),
je veux que **la validation d'une facture client, d'un avoir et d'une facture fournisseur datés d'une telle année
écrive la base et la TVA en rôles différés, la TVA sur le compte de TVA différée**,
afin que **le grand livre reste la seule source du décompte** : la TVA d'une pièce ouverte reste hors du formulaire,
et ce sont les règlements (87-2a, 87-2b) qui la feront naître, au prorata, dans la période du paiement.

## Contexte

- **Conception § 1.5** : en reçu, « à la validation d'une facture datée d'une année en mode reçu, la base et la TVA
  s'écrivent en rôles **différés**, la TVA sur le compte différé. Le formulaire ne compte jamais les rôles
  différés » ; une écriture de caisse ou de banque reste en rôles ordinaires (principe 4 du fichier d'epic). § 9.2 :
  ⚠️ en mode reçu, l'écriture d'une facture validée change. § 11 risque 6 : les chemins de règlement (87-2a/2b).
- **Registre de l'epic** : **C-0-3** (choix du compte différé, refus `VAT_DEFERRED_ACCOUNT_MISSING` et
  `VAT_DEFERRED_ACCOUNT_AMBIGUOUS`), **C-0-6** (mode lu à la date de la pièce), C-0-2 (aucune migration : rôles et
  colonnes déclarés par l'Epic 81), Q-0-2 (pas de colonne de désignation).
- **Ce qui existe sur la branche** (lu au code, worktree `e87-epic`) :
  - les quatre rôles de ligne `VatLineRole` (`crates/kesh-core/src/accounting/vat_lines.rs:46-82`,
    `is_tax()` `:75`, `is_deferred()` `:80`) et les rôles de compte `VatPayableDeferred`,
    `VatRecoverableDeferred`, non singletons (`crates/kesh-core/src/chart_of_accounts/mod.rs:95-98`, `:174`,
    `is_vat_account()` `:190-200`) ; la colonne `accounts.role` est libre de plusieurs comptes par rôle différé ;
  - le réglage de l'année `ReglageAnnee.consideration` (`crates/kesh-core/src/accounting/vat_settings.rs:326-330`,
    `VatConsideration` `:166-175`), lu à une date par `vat_settings::status_at_on`
    (`crates/kesh-db/src/repositories/vat_settings.rs:107`) qui rend `StatutTva::Assujetti { reglage, .. }`
    (`vat_settings.rs:552` côté core) ;
  - **les contrôles de fond de l'Epic 81 (81-4b)** — `kesh_core::accounting::vat_lines::refus_de_ligne`
    (`vat_lines.rs:595`) : au **rang 6**, une ligne `is_tax()` d'un code `CH` n'est admise **que** sur `VatPayable`
    ou `VatRecoverable` (commentaire « les comptes différés restant à TVA-7 : rang 6 », `vat_lines.rs:642`) ;
    **aujourd'hui, une ligne `tax_deferred` sur un compte différé est donc refusée**
    (`VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`) ; le doc-comment de `est_cote_impot_prealable` (`:583`) écrit ses bras
    différés « inatteignables » pour cette raison ;
  - **le prédicat « année servie en documents codés » de l'Epic 85 existe** :
    `kesh_core::accounting::vat_lines::service_documents_codes` (`vat_lines_documents.rs:203`, verdict
    `ServiceDocumentsCodes { NonAssujetti, Servi, NonServi(RaisonNonServi) }`, `:159-195` ; raisons `NetTaxRate`,
    `FlatRate`, `Received`, `:135-156` ; accesseur `est_assujetti_en_methode_effective`, `:183-193`) : la méthode décide
    d'abord, puis le mode (convenu → `Servi`, reçu → `NonServi(Received)`). Il est lu, par `match` exhaustif sans bras
    `_`, par tous les sites de l'Epic 85 : contrôles de la validation client (`sale_documents_vat::controler_validation`,
    `sale_documents_vat.rs:614`, dont `VAT_CODE_REQUIRED` `:654-678`) et fournisseur
    (`supplier_documents_vat::controler_validation`, statut lu `supplier_documents_vat.rs:465`), choix du générateur
    (`invoices.rs:2985-3021`), (2 sexies) (`:2867-2888`), forme de l'écriture d'achat
    (`kesh_core::accounting::purchase::forme_ecriture_achat`, `purchase.rs:241`), étapes de la décision des diminutions
    (`diminutions_tva::etape_service`, `diminutions_tva.rs:164`, et `etape_origine` par l'accesseur, `:148-157`) ;
  - ces contrôles courent dans `journal_entries::create_in_tx_inner` pour toute écriture qui porte une ligne codée et
    n'est pas une contre-passation (`journal_entries.rs:925-950`, `controle_tva_requis`) — donc sur les écritures de
    validation des trois documents dès que l'Epic 85 les code ;
  - **le gel des périodes déposées** (Epic 84, 84-2) : `create_in_tx_inner` lit les décomptes déposés si
    `ligne_codee = new.lines.iter().any(|l| l.vat.is_some())` (`journal_entries.rs:718`) — une ligne différée **est**
    une ligne codée ;
  - **le formulaire (83-1)** ignore les rôles différés : `vat_form.rs:992`, `:1237`, `:1564`
    (`l.vat_role.is_deferred()` → non compté) ; et `motif_d_indisponibilite` (`vat_form.rs:398-412`) ne sert pas une
    année en reçu (`ConsiderationNotServed`, `:407`, jugé **après** la méthode : `MethodNotServed`, `:404`) ;
  - **la concordance (83-3a)** ne lit que les comptes de rôle `VatPayable` et `VatRecoverable`
    (`CoteTva::du_role`, `vat_concordance.rs:231-240`) ; une ligne différée sur un compte de TVA ordinaire y est
    rangée `CODED_LINE_NOT_COUNTED`, motif `deferred_role` (`:200-201`, `:485`) ; ses écarts base × taux ne prennent
    que les rôles `base` et `tax` (`ecarts_base_fois_taux`, `:510-520`) ;
  - la concordance annuelle (84-5) passe par le formulaire (aucune contribution d'une ligne différée,
    `vat_annual_tests.rs:874`) ;
  - **l'API refuse les rôles différés** à la saisie manuelle et au geste « attributs de ligne » :
    `parse_vat_line` (`crates/kesh-api/src/routes/journal_entries.rs:1025`, appelée `:950` et `:2122`) →
    `400 VAT_ROLE_DEFERRED_NOT_SUPPORTED` (`crates/kesh-api/src/errors.rs:1292-1294`, réponse `:6132`, clé
    `error-vat-role-deferred-not-supported`, `crates/kesh-i18n/locales/fr-CH/messages.ftl:5140`, « pas encore pris
    en charge ») ; le recodage de l'Epic 82 écarte les années en reçu (`kesh-core/src/accounting/vat_recoding.rs:183`).
- **Les trois points d'entrée, tels que l'Epic 85 les a livrés** (lus à la tête `ca6d3c0db`) :
  - facture client : `invoices::validate_invoice` (`crates/kesh-db/src/repositories/invoices.rs:2570`, doc-comment de
    l'ordre des verrous `:2463-2569`) ; (2 bis', suite) verrou partagé des comptes désignés (`:2715`) ; (2 taux)
    (`:2728`) ; (2 ter), (2 quater) comptes de produit (`:2746`, `:2793`) ; **(2 quinquies)**
    `sale_documents_vat::controler_validation` (`:2860`, lit le statut à la date, rend le verdict du prédicat) ;
    **(2 sexies)** `sale_documents_vat::controler_le_role_de_la_tva_due` (`:2867-2888` ; `sale_documents_vat.rs:688`) :
    `400 DESIGNATED_ACCOUNT_WRONG_TYPE` (à `expectedRole`/`actualRole`) si le compte de TVA due désigné ne porte pas le
    rôle `VatPayable`, avant l'exercice ; (3) exercice (`:2890`) ; numérotation ; puis le générateur **choisi par le
    verdict** (`:2985-3021`) : `generate_coded_invoice_journal_lines` (`:2383`, assemblé par
    `kesh_core::accounting::vat_lines::assembler_vente_codee`, `vat_lines_documents.rs:376`) pour une année servie,
    `generate_invoice_journal_lines_rounded` (`:2329`) sinon — `generate_invoice_journal_lines` (`:2201`) reste le
    générateur **sans code** des années non servies ; tous rendent `GeneratedLines` (créance **première** ligne au débit,
    arrondi **dernière** ligne — invariants relus par `invoice_settlements::sale_receivable_account` `:809` et
    `sale_rounding_account` `:854`) et `ConfigurationRequired("default_vat_payable_account_id")` quand la TVA est non
    nulle sans compte (`:2402` pour le codé) ; `designated.check_written` (`:3032`) ; `create_in_tx` ensuite ;
  - avoir : `credit_notes::create_credit_note` (`credit_notes.rs:519`, ordre des verrous `:486-497`) ; (2 bis) taux
    (`:617`) ; (3) réglages (`:632-645`, la TVA due n'en vient plus depuis 85-1) ; (3 bis) créance, arrondi, TVA de la
    vente par `sale_vat_lines` (`:647-702`), puis lignes de la vente lues **une fois** (`sale_entry_lines`, `:713`) et,
    si elle est codée, son **miroir** `miroir_de_la_vente` (`:374-447`, 85-5 : rôles recopiés tels que lus, recoupé par
    `RecoupementVente`) ; (3 ter) verrou partagé de tous les comptes écrits (`:740-820`, archivés →
    `CreditNoteAccountsArchived` `:819`) ; (4) exercice, (5) séquence ; **(6 quater)** la décision
    `diminutions_tva::decider_codage_diminution` (`:939-960`, statut lu `:944`) : `Coder(miroir)` ou le **repli**
    `generate_credit_note_journal_lines` (`:270`, lignes sans code, TVA sur les comptes de `sale_vat_lines`) ; écriture
    datée de l'avoir ; **un avoir n'est possible que pour une facture sans règlement ni `paid_at`** (statut `validated`,
    garde 25-4-a, `:488`) : en reçu, il contre-passe donc toujours une TVA encore entièrement différée ;
  - facture fournisseur : `supplier_invoices::validate_in_tx` (`supplier_invoices.rs:2444`, ordre des verrous
    `:2380-2443`) ; **(2 ter)** `supplier_documents_vat::controler_validation` (`:2651`, statut lu
    `supplier_documents_vat.rs:465`, rend `ValidationTvaAchat { service, codes }`, `:440-443`, codes lus avec leur
    juridiction) ; (2, désignés) verrou partagé (`:2670-2688`) ; **(2 quater)** `controler_achat` →
    `SUPPLIER_VAT_ACCOUNT_INVALID` (rôle des comptes de TVA que l'écriture codée écrira, `:2690-2705`) ; (3) exercice
    (`:2707`) ; (4) créanciers ; (5) l'écrivain `kesh_core::accounting::purchase::assembler_ecriture_achat` (`:2727`),
    dont l'absence d'un compte de TVA rend `ConfigurationRequired` par `refus_d_achat` (`:188-206`), converti par
    `generated_purchase_lines` (`:153`) qui rend **`(GeneratedLines, Decimal)`** ; `check_written` (`:2743`) ;
    `create_in_tx` ensuite. `generate_purchase_journal_lines` ne subsiste que dans un `mod tests` (`:4524`).
- **Ce qui n'en est pas** : le transfert au règlement (87-2a, 87-2b), la transition de l'art. 106 OTVA et la
  concordance des comptes différés (87-3a), les écrans (87-1b), le service du formulaire pour une année en reçu
  (Q-1a-1).

## Acceptance Criteria

### Le mode et le compte différé (kesh-core, pur)

1. **AC-1 — Module pur `kesh_core::accounting::vat_received`** (nouveau fichier `vat_received.rs`, déclaré dans
   `accounting/mod.rs` ; le pendant `kesh-db` porte le même nom). Ce module ne porte pas le calcul du transfert au
   règlement : 87-2a le loge dans le module distinct `vat_transfert` (C-2a-10, qui amende C-0-5 et C-1a-1). Il expose :
   - `est_recu(statut: &StatutTva) -> bool` : **`service_documents_codes(statut) == Servi`** (le prédicat unique,
     après l'AC-8, qui rend `Servi` en méthode effective reçue) **et** `reglage.consideration == Received` — la
     méthode ne se juge pas ici : elle reste jugée « dans cette seule fonction » (`vat_lines_documents.rs:196-203`,
     jusqu'à `VatMethod::impot_au_decompte` de 86-3). Résultat : vrai seulement en `Assujetti`, méthode effective,
     reçu ; `NonAssujetti` → `false` ; une année en **TDFN ou en taux forfaitaire**, reçue ou non, → `false` (non
     servie, la méthode décide d'abord, AC-8 ; la TDFN en reçu n'est pas servie par l'epic). Invariant, vrai par
     construction, écrit au doc-comment et prouvé par T-c1 : `est_recu(s)` implique `service_documents_codes(s) ==
     Servi` — **une seule règle** (DRY) garde la transformation, les candidats différés et le mode de l'avoir (AC-4 à
     AC-7) : aucun de ces sites ne teste le mode sans la méthode, ni la méthode hors du prédicat ;
   - `role_differe(r: VatLineRole) -> VatLineRole` : `Base → BaseDeferred`, `Tax → TaxDeferred`, un rôle déjà différé
     inchangé ;
   - `role_de_compte_differe(r: AccountRole) -> Option<AccountRole>` : `VatPayable → VatPayableDeferred`,
     `VatRecoverable → VatRecoverableDeferred`, tout autre rôle (étranger compris) → `None` ;
   - `role_ordinaire(r: VatLineRole) -> VatLineRole` (`BaseDeferred → Base`, `TaxDeferred → Tax`, un rôle ordinaire
     inchangé) et `role_de_compte_ordinaire(r: AccountRole) -> Option<AccountRole>` (`VatPayableDeferred → VatPayable`,
     `VatRecoverableDeferred → VatRecoverable`, tout autre rôle → `None`) : les inverses, qu'emploie l'avoir de mode
     changé (AC-7, C-1a-13) ;
   - `choisir_compte_differe(role: AccountRole, candidats: &[i64]) -> Result<i64, RefusCompteDiffere>` : un seul
     candidat → lui ; aucun → `RefusCompteDiffere::Manquant { role }` ; plusieurs →
     `RefusCompteDiffere::Ambigu { role, comptes }` (identifiants **triés croissants**, dédoublonnés) ;
   - `differer(lignes: &[LigneADifferer]) -> Vec<Differe>` : pour chaque ligne, sa transformation — une ligne sans
     TVA (`vat: None`) ou d'un code **non suisse** reste telle quelle ; une ligne codée d'un code `CH` prend
     `role_differe` ; une ligne `is_tax()` d'un code `CH` sur un compte de rôle `VatPayable`/`VatRecoverable`
     demande en plus le compte différé `role_de_compte_differe(rôle du compte)`. `LigneADifferer` porte
     `{ vat: Option<LineVat>, juridiction_du_code: Option<Juridiction>, role_du_compte: Option<AccountRole> }` ;
     `Differe` porte `{ role: Option<VatLineRole>, compte_differe: Option<AccountRole> }`. Le code, le groupe, la base
     déclarée (`vat_base_amount`), les montants, le côté et l'ordre des lignes ne changent pas.
   - Doc-comments `///` sur chaque fonction, avec le renvoi à la conception § 1.5 et à C-0-3, C-0-6.
2. **AC-2 — Contrôles de fond (81-4b), rang 6** (`vat_lines.rs`, `refus_de_ligne`) : pour un code `CH`,
   - une ligne `Tax` n'est admise que sur `VatPayable` ou `VatRecoverable` (inchangé) ;
   - une ligne **`TaxDeferred`** n'est admise que sur **`VatPayableDeferred` ou `VatRecoverableDeferred`** ;
   - toute autre combinaison rend `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT` (rang 6) — `tax` sur un compte différé, et
     `tax_deferred` sur un compte de TVA ordinaire ou hors compte de TVA ; une ligne de TVA sur un compte de TVA
     étrangère garde le rang 6 bis ;
   - pour un code **non suisse**, une ligne `TaxDeferred` est refusée (C-1a-4 : aucun compte différé étranger
     n'existe ; le reçu est un réglage du décompte suisse) : **rang 6 bis** (`VAT_TAX_LINE_JURISDICTION_MISMATCH`) si
     elle est sur un compte de TVA suisse, différé compris ; **rang 6** (`VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`) sur un
     compte de TVA étrangère ou hors compte de TVA ;
   - les rangs 7 (base sur un compte de TVA, différé compris) et suivants sont inchangés ;
   - le commentaire de `:642` et le doc-comment d'`est_cote_impot_prealable` (`:583`) sont mis à jour : les bras
     différés deviennent atteignables (l'avertissement base × taux compare un groupe différé comme un groupe
     ordinaire, côté impôt préalable pour `VatRecoverableDeferred`).
   - **Aucun contrôle « rôle différé seulement en année reçu »** (C-1a-5) : la transition de 87-3a écrira des lignes
     `tax_deferred` datées d'une année en convenu, et une contre-passation recopie les rôles de son origine.

### La validation des trois documents (kesh-db)

3. **AC-3 — Lecture des comptes différés** : `repositories::vat_received::deferred_account_candidates_in_tx(tx,
   company_id, role)` rend les identifiants des comptes **de la société**, `role = <rôle>`, `active = TRUE`,
   `postable = TRUE`, `currency IS NULL` (CHF), triés par `id`, lus **en verrou partagé** (`LOCK IN SHARE MODE` —
   pas `FOR SHARE`, refusé par MariaDB 10.11) ; un compte archivé, non imputable, en devise ou d'une autre société
   n'est pas candidat. Aucune lecture par numéro de compte. Une seconde fonction, sans verrou, sert la lecture de
   l'AC-11 (même requête, mêmes filtres — une seule chaîne SQL partagée, DRY).
   **`CandidatsDifferes`** (type du même module) : `{ tva_due: Option<Vec<i64>>, impot_prealable: Option<Vec<i64>> }`,
   un champ par rôle différé, `Some(candidats)` si le rôle a été lu à l'étape « (2 différé) », `None` sinon. Ce qui
   est lu dépend de ce que la pièce peut écrire : facture client et avoir à mode changé convenu → reçu → `tva_due`
   seul ; facture fournisseur → `impot_prealable`, plus `tva_due` si elle porte un code d'acquisition (art. 45 LTVA ;
   lu en (2 ter), `ValidationTvaAchat::codes`). `appliquer_mode_recu_aux_lignes` qui demande un rôle dont le champ
   vaut `None` rend `DbError::Invariant` (défaut de construction : l'étape n'a pas lu ce que la pièce écrit), **jamais**
   `VatDeferredAccountMissing`, réservé à une liste lue et vide.
4. **AC-4 — Point d'application unique** : `repositories::vat_received::appliquer_mode_recu_aux_lignes(tx, company_id,
   statut: &StatutTva, lignes: &mut [NewJournalEntryLine], candidats: &CandidatsDifferes) -> Result<Vec<AccountRole>,
   DbError>` est **la** fonction (C-1a-13 ; *amendé à la revue de code P1, L1* : elle rend les rôles de compte
   ordinaires — `VatPayable`, `VatRecoverable` — qu'une ligne de TVA a quittés et qui n'en portent plus, d'où
   l'enveloppe déduit les rôles désignés à retirer) ; `appliquer_mode_recu(tx, company_id, statut, generated: &mut GeneratedLines, candidats:
   &CandidatsDifferes)` n'en est que l'enveloppe des deux générateurs qui rendent `GeneratedLines` (facture client :
   `generated` de `invoices.rs:2985` ; facture fournisseur : le `GeneratedLines` du tuple que rend
   `generated_purchase_lines`, `supplier_invoices.rs:153` ; elle appelle la première puis retire les rôles désignés,
   ci-dessous) ; l'avoir, dont le miroir (`miroir_de_la_vente`, `credit_notes.rs:374`) est un
   `Vec<NewJournalEntryLine>`, appelle la première directement (AC-7). Le **statut est reçu en paramètre**, jamais relu
   (C-1a-17) : c'est celui que la validation a déjà lu à la date de la pièce pour son verdict
   (`sale_documents_vat::controler_validation`, `supplier_documents_vat::controler_validation`, qui le rendent désormais
   avec le verdict) ou celui de l'avoir (AC-7 (b)). Si `est_recu(statut)` est faux — convenu, date non assujettie,
   **ou année en TDFN ou en taux forfaitaire, même en reçu** (AC-1 : la méthode est dans la garde) —, elle ne fait
   **rien**, ne lit rien et ne retire aucun rôle de `generated.roles` (une écriture non codée de TDFN ou de forfait
   garde sa ligne de TVA sur le compte ordinaire, que `check_written` continue de juger) ; sinon, lit la juridiction
   des codes des lignes par `vat_lines::code_lu_de_la_societe`
   (`repositories/vat_lines.rs:395`, portée par société, non verrouillante ; seule lecture d'un code de l'Epic 85) —
   la facture fournisseur passe les codes déjà lus en (2 ter) (`ValidationTvaAchat::codes`) au lieu de les relire,
   si la forme s'y prête (choix du développement, écrit au Change Log) — et le rôle des comptes des lignes de TVA
   par `accounts::roles_types_by_ids(tx, company_id, ids, Lecture::Verrouillante)` (la lecture de
   `diminutions_tva::controler_sans_ecrire`), sous le verrou partagé que l'appelant tient déjà sur ces comptes —
   (2 bis', suite) pour la facture client, (2, désignés) pour la facture fournisseur, (3 ter) pour l'avoir —,
   applique `differer` (AC-1) et,
   pour chaque rôle de compte différé demandé, `choisir_compte_differe` sur les candidats lus à l'AC-3 ; remplace le
   rôle des lignes et le compte des lignes de TVA ; **retire de `generated.roles`** les rôles désignés
   `VatPayable`/`VatRecoverable` qui ne sont plus écrits (la garde `check_written` ne juge que ce qui est écrit,
   C-1a-6). Un refus de choix rend `DbError::VatDeferredAccountMissing { role }` ou
   `DbError::VatDeferredAccountAmbiguous { role, account_ids }`, **sans rien écrire** (la transaction de l'appelant
   est annulée : aucun numéro de pièce ni d'écriture consommé).
5. **AC-5 — Facture client** (`invoices::validate_invoice`) : la date lue est `invoice_before.date` (C-0-6) ; le statut
   est celui que (2 quinquies) a lu (`controler_validation`, qui le rend avec le verdict : C-1a-17) ; le verdict d'une
   année en reçu en méthode effective est `Servi` (AC-8), si bien que `VAT_CODE_REQUIRED`, (2 sexies) et le générateur
   codé courent comme en convenu. Les candidats différés (côté TVA due) sont verrouillés en partagé à une étape neuve
   **« (2 différé) »**, **après** (2 sexies) et **avant** l'exercice (3), écrite au doc-comment de l'ordre des verrous
   (`invoices.rs:2463-2499`), exécutée **seulement** si `est_recu(statut)` (méthode effective et reçu, AC-1 : jamais pour
   une année en TDFN ou en taux forfaitaire) ; elle ne refuse rien. `appliquer_mode_recu`
   s'applique au `GeneratedLines` du générateur codé (`:2985-3021`) **avant** `designated.check_written` (`:3032`) et
   `create_in_tx` ; c'est là que le choix du compte différé peut refuser. **Ordre des refus en reçu**, de bout en bout
   (doc-comment « Ordre des refus » `:2554-2569` réécrit en conséquence, prouvé par T-d14) : (2 quinquies)
   `VAT_SALE_CODE_EXPECTED`, rangs 1 à 7 en pré-passe, `VAT_CODE_REQUIRED` ; (2 sexies) `DESIGNATED_ACCOUNT_WRONG_TYPE`
   par le **rôle** du compte de TVA due ordinaire (il continue de courir en reçu : le compte n'est pas écrit à la
   validation, mais le règlement y transférera la TVA, 87-2a) ; (3) `FISCAL_YEAR_INVALID` ; numérotation ;
   `ConfigurationRequired("default_vat_payable_account_id")` du générateur codé (`:2402`, TVA non nulle sans compte ;
   C-1a-6 : le compte ordinaire reste exigé en reçu) ; **puis** `VatDeferredAccountMissing` /
   `VatDeferredAccountAmbiguous` (`appliquer_mode_recu`) ; puis les refus de `check_written` sur les seuls rôles encore
   écrits (le rôle `VatPayable` retiré, C-1a-6) ; un refus après la numérotation n'en consomme aucune (transaction
   annulée). Les invariants positionnels sont gardés : créance **première** ligne au débit, arrondi **dernière** ligne (aucune
   ligne ajoutée ni déplacée). Une facture d'une année en reçu **sans ligne de TVA** (tout exonéré, exclu, hors champ,
   exportation) ne demande aucun compte différé : ses bases passent en `base_deferred`, sans refus.
6. **AC-6 — Facture fournisseur** (`supplier_invoices::validate_in_tx`) : même règle à `invoice_date` — statut rendu
   par (2 ter) (`supplier_documents_vat::controler_validation`, rendu avec `ValidationTvaAchat`, C-1a-17) ; verdict
   `Servi` en reçu en méthode effective, donc forme d'écriture `Codee` (`forme_ecriture_achat`) ; candidats différés
   (côté impôt préalable, et côté TVA due pour une acquisition) lus en partagé à l'étape « (2 différé) », **après**
   (2 quater) et **avant** l'exercice (3), seulement si `est_recu(statut)` (méthode effective et reçu, AC-1) (doc-comment de l'ordre des verrous,
   `supplier_invoices.rs:2380-2443`) ; `appliquer_mode_recu` s'applique au `GeneratedLines` du tuple de
   `generated_purchase_lines` avant `check_written` (`:2743`). **Ordre des refus en reçu** : (2 ter)
   `VAT_CODE_REQUIRED` et contrôles de code ; (2 quater) `SUPPLIER_VAT_ACCOUNT_INVALID` (rôle des comptes de TVA
   ordinaires que l'écriture codée **aurait** écrits — il continue de courir en reçu, même motif qu'en (2 sexies) client)
   ; (3) exercice ; (4) `ConfigurationRequired("default_payable_account_id")` ; (5)
   `ConfigurationRequired("default_vat_recoverable_account_id")` (ou `default_vat_payable_account_id` pour une
   acquisition) par `refus_d_achat` (`:188-206`) ; **puis** les refus du compte différé ; puis `check_written`. Côté impôt
   préalable (`VatRecoverableDeferred`) pour les lignes de TVA sur `VatRecoverable` ; pour un code `acquisition`
   (art. 45 LTVA), la ligne de dette (sur `VatPayable`) va au `VatPayableDeferred` et la déduction au
   `VatRecoverableDeferred` (Q-1a-2) ; la part non déductible (scission de l'Epic 81, portée sur la charge) suit le
   rôle de sa ligne (`base` → `base_deferred`), sans compte différé ; la ligne de TVA seule à base déclarée (TVA
   d'importation, 85-7a) **reste en rôle ordinaire** (`tax`, sur le compte d'impôt préalable des réglages) :
   *amendé à la remédiation P2 (2026-12-18), décision du décideur TVA **C-0-23*** — la TVA d'importation n'est
   jamais différée, elle se déduit dans la période de la décision de taxation quel que soit le mode ; `differer`
   exempte **toute ligne de TVA seule à base déclarée**, forme de la TVA d'importation, que 85-7a admet sous tout code
   `purchase` suisse. **Angle mort assumé** (revue P3, L2) : une TVA seule saisie pour un autre motif que
   l'importation resterait elle aussi en rôle ordinaire ; Kesh ne distingue pas l'importation autrement que par
   cette forme (C-7a-3). `create_validated_in_tx` est couvert par
   construction (il appelle `validate_in_tx`).
7. **AC-7 — Avoir** (`credit_notes::create_credit_note`, `credit_notes.rs:519`). L'avoir codé **est déjà** le miroir
   ligne par ligne de l'écriture de vente (`miroir_de_la_vente`, `:374-447`, 85-5 : comptes, codes, groupes, bases
   déclarées et **rôles recopiés tels que lus**, test `le_miroir_recopie_le_role_lu_meme_inconnu_de_85_5`), recoupé
   contre la vente (`RecoupementVente`), puis **décidé** par `diminutions_tva::decider_codage_diminution` en (6 quater)
   (`:939-960`) : `Coder(miroir)`, ou le **repli** `generate_credit_note_journal_lines` (`:270`, sans code). 87-1a se
   branche **sur ce chemin**, par l'interface que 85-5 lui a ménagée (fiche 85-5, AC-3 « Interface avec le mode reçu »,
   C-5-12 : liste modifiable jusqu'au jugement de l'étape 4, point d'appel et verrous écrits par 87-1a, recoupement
   avant ce point) ; ni `sale_vat_lines` seul ni le générateur de repli ne portent la règle.
   - **(a) Le rôle différé lu** : `TaxDeferred` s'ajoute à `invoice_settlements::SALE_VAT_LINE_ROLES`
     (`invoice_settlements.rs:899`, `[VatLineRole; 1]` → `[Tax, TaxDeferred]`, ajout annoncé par son doc-comment
     `:893-898`) : `sale_vat_lines`, le critère `est_tva` du miroir (`credit_notes.rs:402-406`) et `RecoupementVente`
     reconnaissent alors la TVA d'une vente différée, sans autre changement ; le test
     `lecteur_roles_lus_par_une_seule_constante` suit la constante : son assertion
     `assert_eq!(SALE_VAT_LINE_ROLES, [VatLineRole::Tax])` (`crates/kesh-db/tests/sale_vat_lines.rs:339`) devient
     `[VatLineRole::Tax, VatLineRole::TaxDeferred]`, le type `[VatLineRole; 1]` devient `[VatLineRole; 2]`, et le
     doc-comment `invoice_settlements.rs:892-898` (« une seule constante », « y ajoute … en une ligne ») est réécrit au
     présent.
   - **(b) Le statut de l'avoir, lu une fois** (C-1a-17) : le statut de la **date de l'avoir** (C-0-6, C-1a-7) se lit
     par `vat_settings::status_at_on` **une seule fois**, sans verrou, en (2 bis) avec les taux (C-1a-14) ; la lecture de
     (6 quater) (`:944`) est retirée et `ContexteDecision::statut` reçoit ce même statut (C-5-15 de 85-5 : « reçu en
     paramètre, non relu »). Le doc-comment de l'ordre des verrous (`credit_notes.rs:484-497`) gagne la ligne
     `(2 bis) vat_years lu SANS verrou (statut de la date de l'avoir)`.
     **Le mode de l'avoir n'est défini que si sa date est servie** (`service_documents_codes(statut) == Servi`,
     méthode effective) : alors **reçu** si `est_recu(statut)`, **convenu** sinon. À une date **non assujettie** ou
     d'une année en **TDFN ou en taux forfaitaire** (reçue ou non), l'avoir n'a pas de mode : aucune transformation (d),
     aucune lecture des réglages ni des candidats différés, aucun refus neuf — la décision replie à l'étape 2-3
     (`etape_service`) et l'écriture de repli suit (e). De même, une vente **non codée** n'a pas de miroir (`miroir` vaut
     `None`, `credit_notes.rs:715`) : ni transformation ni lecture neuve, repli `origin_not_coded` ou sans avertissement
     (`etape_origine`), écrit selon (e).
   - **(c) Même mode que la vente** (écriture de vente en rôles différés et avoir en reçu, ou les deux ordinaires) :
     **aucun code neuf** au-delà de (a) — le miroir contre-passe la TVA **sur le compte et avec le rôle de chaque ligne
     de la vente** (`tax_deferred` sur son compte différé, `base_deferred` sur les comptes de produit) ; un compte
     différé changé ou multiplié depuis la vente ne change rien (aucun `choisir_compte_differe`) ; le compte relu
     **archivé** depuis refuse comme les autres comptes relus (`CreditNoteAccountsArchived`, `:801-820` — les comptes
     de `sale_vat_lines` en font partie).
   - **(d) Mode changé entre la vente et l'avoir** (vente codée, date de l'avoir servie — son mode défini, (b) —, et
     vente ordinaire avec avoir en reçu ; une vente différée avec avoir en convenu n'en est un qu'après sa transition,
     cas de 87-3a — C-0-21, amendement ci-dessous ; le mode de la vente se lit sur **son
     écriture** — au moins une ligne `tax_deferred` ou `base_deferred` lue par `sale_entry_lines` → différée —, jamais
     sur le réglage actuel de l'année de la facture) : la liste du miroir, **recoupée contre la vente**, est
     **transformée avant** l'appel de `decider_codage_diminution` — la transformation, asynchrone (lectures, refus),
     se fait avant l'appel ; la fermeture `version_codee`, synchrone (`FnOnce() -> Result<Vec<…>, DbError>`,
     `diminutions_tva.rs`), ne fait que rendre la liste transformée ; les contrôles de l'Epic 81 et le gel de l'étape 4
     jugent donc la version du **mode de l'avoir** (85-5 AC-3 (b) et (c)) :
     - ⚠️ ***Amendé à la remédiation de la revue de code P2 (2026-12-18), décision du décideur TVA C-0-21, choix
       C-1a-20*** : **une vente écrite en reçu, non transitionnée, n'est pas un cas de mode changé** — l'avoir, quelle
       que soit sa date, contre-passe le miroir de la vente en rôles différés, sur ses comptes (règle de (c)) : la TVA
       de la vente n'a jamais été déclarée, l'avoir la solde sur le compte différé et le formulaire ne compte ni
       l'une ni l'autre. Après une transition de l'art. 106 OTVA passée pour la pièce (87-3a), l'avoir prend le compte
       de TVA due ordinaire : c'est le cas que décrit la puce suivante, **inatteignable dans 87-1a** (aucune
       transition n'existe avant 87-3a, et 87-3a AC-11 refuse l'avoir d'une pièce transitionnée) ; sa branche est
       retirée du code et décrite au point d'accroche de `changement_de_mode` (`credit_notes.rs`), que 87-3a remplit
       si elle admet cet avoir. Le texte suivant reste pour ce cas.
     - **vente en reçu transitionnée, avoir en convenu** *(cas de 87-3a)* : les rôles repassent à l'ordinaire (`role_ordinaire`, base comprise) et
       **chaque ligne de TVA passe du compte différé de la vente au compte de TVA due désigné aux réglages**
       (`role_de_compte_ordinaire` ; `default_vat_payable_account_id`), comme le ferait la validation d'une facture
       datée de l'avoir. ⚠️ **C'est la seule lecture de ce réglage que l'avoir garde** (85-1 l'a retirée,
       `credit_notes.rs:632-638` ; une vente en rôles différés n'existe qu'à partir de 87-1a, qui la rétablit pour ce
       seul cas). Ordre (C-1a-15) : statut de l'avoir en (2 bis) ; mode de la vente connu en (3 bis, suite)
       (`sale_entry_lines`, `:713`) ; **réglage absent et TVA non nulle → `ConfigurationRequired
       ("default_vat_payable_account_id")`**, puis **rôle** du compte jugé par
       `sale_documents_vat::controler_le_role_de_la_tva_due` (`sale_documents_vat.rs:688`, même refus
       `400 DESIGNATED_ACCOUNT_WRONG_TYPE` à `expectedRole`/`actualRole` que (2 sexies) de la validation), **les deux en
       (3 bis), avant le verrou partagé de (3 ter)** — sans ce contrôle de rôle, une ligne `tax` sur un compte sans rôle
       `VatPayable` serait refusée au rang 6 par les contrôles de l'étape 4, et la décision **replierait en silence sur
       le compte différé** (`ReplierSignale`, `code_unusable`, `details.refusal` de rang 6) au lieu de refuser ; le
       compte des réglages remplace, dans le verrou partagé de (3 ter) (un seul appel, identifiants croissants), les
       comptes différés de la vente, qui ne sont plus écrits ; **archivé → `CreditNoteAccountsArchived`** (il rejoint
       la liste nommée des comptes de l'avoir, `:801-820` : même code `ACCOUNT_ARCHIVED`, refus avant l'exercice) ;
       **type et imputabilité** jugés ensuite par `DesignatedAccountsSnapshot::check_written`
       (`company_invoice_settings.rs:1270`) appelé sur le seul rôle `VatPayable` — l'avoir n'a pas de `GeneratedLines`
       et `credit_notes.rs` n'appelle pas `check_written` aujourd'hui : cet appel est neuf, limité à ce cas
       (`DesignatedAccountsWrongType`, `DesignatedAccountsNotPostable`) ;
     - **vente en convenu, avoir en reçu** : rôles et compte différés par `appliquer_mode_recu_aux_lignes` (AC-4, refus
       compris) appliquée à la liste du miroir ; candidats différés lus en partagé juste après (3 ter) et avant
       l'exercice (4), seulement dans ce cas ; le compte de TVA due de la vente n'est plus écrit ;
     - une vente **sans ligne de TVA** (exonérée) ne demande aucun compte, dans les deux sens ;
     - **miroir en erreur** : le miroir est gardé en `Option<Result<Vec<…>, DbError>>` (`credit_notes.rs:705-720` : « le
       refus éventuel ne remonte que si l'étape 4 est atteinte : un repli décidé n'en dépend pas ») ; la transformation
       ne s'applique qu'au **`Ok`** — un `Err` de recoupement reste tel quel, paresseux, rendu seulement par
       `version_codee` si l'étape 4 est atteinte. Les lectures et refus de (d) (réglage et rôle en (3 bis), candidats
       différés après (3 ter)) dépendent du **mode de la vente** (lu sur `sale_entry_lines`, non sur le miroir) et de
       celui de l'avoir, **non** du succès du recoupement : ils ont lieu même quand le miroir est en erreur — ce qui rend
       vraie, en tout cas, la phrase de (e) « aucune lecture de plus (elles ont eu lieu pour (d)) ».

     Motif : la transition de l'art. 106 OTVA (87-3a) a transféré au 1er janvier la TVA des créances ouvertes ;
     contre-passer le rôle d'origine laisserait le compte différé en négatif. Sans transition confirmée, l'écart se
     verra à la concordance des comptes différés (87-3a, limite écrite au manuel par 87-1b).
   - **(e) Le compte de TVA du repli** (C-1a-18) : quand la décision replie (`ReplierSignale` ou
     `ReplierSansAvertissement`), l'avoir écrit l'écriture de repli **sans code** (`generate_credit_note_journal_lines`,
     sur les `vat_lines` de `sale_vat_lines`). Son compte de TVA se fonde sur **l'écriture de vente lue**, transformée
     seulement là où la version codée l'a été :
     - **la version codée a été transformée** (vente codée, date de l'avoir servie, mode changé, (d)) — le repli vient
       alors de l'étape 4 : code désactivé ou devenu inutilisable depuis la vente (`code_unusable`), code d'achat
       (`purchase_code_on_sale`) → la TVA va au compte de la transformation (d), par **la même** correspondance « compte
       de TVA de la vente → compte du mode de l'avoir » que la version codée (DRY) ; aucune lecture de plus (elles ont eu
       lieu pour (d)) ;
     - **sinon** — même mode (repli de l'étape 4), date de l'avoir non assujettie, année de l'avoir en TDFN ou en taux
       forfaitaire (repli de l'étape 2-3), vente **non codée** (repli de l'étape 1, `origin_not_coded` ou sans
       avertissement) → les comptes de `sale_vat_lines` **tels que lus** : le compte différé d'une vente différée (rôle
       rendu après (a)), le compte ordinaire d'une vente ordinaire ou non codée ; **aucune** lecture des réglages ni des
       candidats différés, aucun `VatDeferredAccountMissing` possible.
     Le repli est **écrit, non refusé** (signaler, jamais bloquer) : le reste de la pièce revient à zéro sur le compte
     où sa TVA se trouve, aucune ligne codée ne compte au formulaire, et l'avertissement de la décision le dit (absent
     à une date non assujettie, comme aujourd'hui). T-d7 bis.
   - **Doc-comments** : l'en-tête de `credit_notes.rs` (`:10-18`) a déjà été réécrit par 85-1 (plus de clause « TVA due
     non configurés ») — la branche conditionnelle d'avant est réglée ; 87-1a y **ajoute** les refus du seul avoir à mode
     changé (compte de TVA due des réglages absent, sans rôle `VatPayable`, archivé, retypé ou non imputable) ; même
     ajout au doc-comment de `create_credit_note` (sections « L'avoir codé », `:460-472`, et « Les comptes de
     l'avoir », `:473-483`) et à la puce de l'avoir de `company_invoice_settings.rs:1152-1157` (« jamais `postable` »,
     faux dans ce cas). La puce du solde du reste (`:1158-1160`) ne change pas ; aucune occurrence neuve de `#525` ni
     d'« angle mort tracé » (sonde de 85-1 AC-5 : l'exception s'écrit sans ces mots).
8. **AC-8 — Ce qui ne change pas** : une pièce datée d'une année en **convenu**, d'une date **non assujettie** ou
   sans réglage écrit exactement l'écriture que livre l'Epic 85 (aucune lecture des comptes différés : l'étape
   « (2 différé) » ne s'exécute pas — test qui compte les requêtes ou sonde par un compte différé archivé qui ne
   refuse rien) ; l'**annulation** d'une facture fournisseur (`cancel_in_tx`, `reverse_owned_in_tx`
   `supplier_invoices.rs:3754`) est une contre-passation qui **recopie** les rôles différés sans contrôle (C-4-10,
   inchangé) ; la **dévalidation** d'une facture fournisseur (`unvalidate_in_tx`) et celle d'une facture client
   (`invoices.rs:2056`) **suppriment** les écritures (`delete_in_tx`, `supplier_invoices.rs:2295` et `:2297` : l'écriture
   d'achat et, s'il y en a une, sa contre-passation) : inchangé, gels de 84-2 et de l'Epic 88 compris — une ligne
   différée est une ligne codée pour eux (AC-9). **Le prédicat « année servie en documents codés » existe** (Epic 85,
   `service_documents_codes`, § Contexte) : 87-1a le **réemploie** (C-1a-16) et n'y change **qu'une règle** — méthode
   effective **et reçu** → `Servi` (au lieu de `NonServi(Received)`). Aucun site appelant ne change de code (tous
   lisent le verdict par `match` exhaustif) : une pièce d'une année en reçu en méthode effective est donc codée par la
   génération de l'Epic 85 — `VAT_CODE_REQUIRED` (2 quinquies et 2 ter), (2 sexies) et (2 quater), générateur codé,
   assembleur `Codee`, étape 4 des diminutions —, puis différée ici. Le reçu se distingue du convenu par le **statut**
   que les contrôles rendent avec le verdict (`est_recu`, C-1a-17), non par une variante neuve du verdict. L'étape 0
   refait le recensement (`grep -rn "service_documents_codes\|ServiceDocumentsCodes\|RaisonNonServi" crates/`), liste
   collée au Change Log, chaque site lu.
   **La variante `RaisonNonServi::Received` n'est pas retirée** (décision de l'epic du 2026-12-17 : l'Epic 87 s'aligne
   sur 86-4a) : après 87-1a seule, aucun statut ne la construit plus (la TDFN et le forfait en reçu rendent
   `NetTaxRate` / `FlatRate`, la méthode décidant d'abord) ; son `code()` (`"received"`), son bras de
   `est_assujetti_en_methode_effective` et le libellé de l'écran (87-1b, AC-7) restent. **Forme après l'intégration de
   86-4a** (qui la remplace par `Received { au_taux_net }` et range la TDFN et le forfait **en reçu** sous
   `NonServi(Received { au_taux_net: true })`, `code()` = `"received"`) : non assujetti → `NonAssujetti` ; méthode
   effective, convenu **ou reçu** → `Servi` (règle de 87-1a, qui prévaut) ; TDFN ou forfait en convenu → la forme de
   86-4a ; TDFN ou forfait **en reçu** → `NonServi(Received { au_taux_net: true })` (règle de 86-4a) ; la forme
   `au_taux_net: false` n'est plus construite ; `est_assujetti_en_methode_effective` rend `!au_taux_net` pour
   `Received` (donc faux). Le second des deux epics à rejoindre la branche d'intégration écrit cette forme et ses
   tests (§ *Travailler à plusieurs développeurs* : les deux intentions gardées).
   **Précédence, et TDFN en reçu** : la méthode décide d'abord — une année en **TDFN ou en taux forfaitaire**, reçue ou
   non, garde la branche non servie (lignes sans code : `appliquer_mode_recu` n'est pas appelé, aucun compte différé
   n'est lu) ; cette précédence est portée par **la garde elle-même** : `est_recu` est faux pour une telle année (AC-1),
   si bien que AC-4 à AC-7 n'y lisent ni n'écrivent rien de différé (T-c1, T-d14 : client, fournisseur, avoir). La
   **TDFN en reçu n'est pas servie par l'Epic 87** (décision du 2026-12-17 : les transitions de méthode, art. 79, 81 et
   107 OTVA, et la TDFN en reçu vont à un petit epic dédié, après les Epics 86 et 87 ; le formulaire la refuse
   aujourd'hui par `MethodNotServed`, la méthode étant jugée avant le mode — `motif_d_indisponibilite`,
   `vat_form.rs:398-412` —, et par `ConsiderationNotServed` **après l'Epic 86**, qui sert la TDFN en convenu) : ses pièces
   restent non codées, **sans** `base_deferred`. **`VAT_CODE_REQUIRED`** (85-4a AC-7, 85-7a AC-6) s'applique aux pièces
   d'une année en reçu en méthode effective, comme en convenu (elles sont codées) — T-d14.
9. **AC-9 — Gel** (C-1a-8) : une écriture de validation, d'avoir ou de facture fournisseur en rôles différés datée
   d'une période de TVA **déposée** non rouverte est refusée `409 VAT_PERIOD_FILED` comme toute écriture codée
   (règle de 84-2 inchangée : `ligne_codee` compte les rôles différés). Les gels de l'Epic 88 (`ACCOUNT_FROZEN`, y
   compris sur un compte différé gelé), le verrou de période et l'exercice clos s'appliquent tels quels. Aucun chemin
   neuf ne contourne `journal_entries::create_in_tx`.
10. **AC-10 — Audit** (C-1a-19) : les entrées `invoice.validated`, `credit_note.created` et
    `supplier_invoice.validated` gardent leur action et portent **toutes trois** l'objet `journalEntry` de leurs
    détails (fichier d'epic, § Audit : « le détail des lignes différées y figure »). **État du code** : seul
    `invoice.validated` le porte (`invoices.rs:3166-3180` : `id`, `entryNumber`, `journal`, `entryDate`, `description`,
    `lines` à `accountId`, `lineOrder`, `debit`, `credit`, **sans** attribut TVA) ; `credit_note.created`
    (`credit_notes.rs:1160-1163`) et `supplier_invoice.validated` (`supplier_invoices.rs:2864-2867`) ne portent que
    `journalEntryId`. Règle : **aucune sérialisation neuve** — les trois audits portent
    `"journalEntry": journal_entries::entry_snapshot_json(&je.entry, &je.lines)`, la fonction **existante**
    (`repositories/journal_entries.rs:1739-1752`, `pub(crate)`, déjà employée par `journal_entry.created`/`updated` et
    par l'audit des attributs de ligne, `line_attributes.rs:780-781`), dont la ligne (`line_snapshot_json`, `:1758-1790`)
    pose, **sur une ligne codée seulement**, l'objet imbriqué `"vat": { "codeId", "role", "group", "baseAmount"? }`
    (la forme que documente `docs/api-external.md:524` pour `journal_entry.created`) : une ligne sans code n'a pas de
    clé `vat`. `invoice.validated` l'emploie **à la place de son littéral** (`invoices.rs:3168-3179`) — ⚠️ changement
    **additif** de la forme de ses détails, à déclarer (AC-15, Notes de version) : l'en-tête gagne `version`, chaque
    ligne `projectId`, `foreign` (ligne en devise seulement) et `vat` (ligne codée seulement), aucune clé retirée ni
    renommée ; `credit_note.created` et `supplier_invoice.validated` **ajoutent** la clé `journalEntry` (ajout
    seulement : `journalEntryId` reste, les autres clés aussi). Une ligne différée se lit ainsi à l'audit des trois
    gestes sous la même forme qu'à `journal_entry.created`. Tests T-d13, T-d13 bis, T-d13 ter.

### Lecture pour l'écran (kesh-api)

11. **AC-11 — `GET /api/v1/vat-settings`** porte un champ neuf `deferredAccounts` :
    `{ "payable": { "status": "ok"|"missing"|"ambiguous", "accountIds": [..] }, "recoverable": { … } }` — le
    résultat de `choisir_compte_differe` sur les candidats de l'AC-3 (lecture sans verrou), pour la société de
    l'utilisateur, **quel que soit le réglage des années** (87-1b décide quand l'afficher). Ajout seulement ; tous
    rôles (route existante, `lib.rs:1515`). 87-1b s'en sert pour montrer les comptes retenus et avertir.

### Refus, i18n, contrat, manuel

12. **AC-12 — Refus** : `DbError::VatDeferredAccountMissing { role }` → `400 VAT_DEFERRED_ACCOUNT_MISSING`,
    `details: { "accountRole": "VatPayableDeferred"|"VatRecoverableDeferred" }` ;
    `DbError::VatDeferredAccountAmbiguous { role, account_ids }` → `400 VAT_DEFERRED_ACCOUNT_AMBIGUOUS`,
    `details: { "accountRole": …, "accountIds": [..] }` (triés). Les deux sur `POST /api/v1/invoices/{id}/validate`,
    `POST /api/v1/credit-notes`, `POST /api/v1/supplier-invoices/{id}/validate` (et toute route qui valide par ces
    dépôts) ; mappés dans `kesh-api/src/errors.rs` (bras `From<DbError>` et réponse codée `coded_response`, clés
    `error-vat-deferred-account-missing`, `error-vat-deferred-account-ambiguous`). Le message dit quel rôle manque ou
    est porté par plusieurs comptes, et renvoie au plan comptable (*Plan comptable*, rôle du compte).
13. **AC-13 — `VAT_ROLE_DEFERRED_NOT_SUPPORTED`** reste le refus de la saisie manuelle et du geste « attributs de
    ligne » (C-1a-9) ; son message et sa documentation ne disent plus « pas encore pris en charge » mais que les rôles
    différés sont écrits par Kesh seul, à la validation des pièces d'une année en contre-prestations reçues (FR, DE,
    IT, EN ; réponse `errors.rs:~6134` et les quatre `messages.ftl`).
14. **AC-14 — i18n** : les deux clés neuves et la clé modifiée dans les **quatre** locales de `kesh-i18n`
    (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), parité contrôlée par les tests existants du
    crate ; aucune clé du frontend dans cette story (87-1b), donc `sitesTotal` de `i18n-keys.test.ts` inchangé —
    vérifié au gate.
15. **AC-15 — `docs/api-external.md`** : ⚠️ section « Lignes codées TVA » (`:520` : le rôle différé, le rang 6
    élargi) ; « Valider une facture », « Émettre un avoir », « Le cycle d'une facture fournisseur » : en année reçue,
    base et TVA en rôles différés, TVA sur le compte différé, les deux refus neufs ; « Émettre un avoir » : la règle du
    mode à la date de l'avoir ; `GET /api/v1/vat-settings` : `deferredAccounts` ; table des codes (`:3772`, ligne `:3847`) :
    texte de `VAT_ROLE_DEFERRED_NOT_SUPPORTED` et deux lignes neuves ; la raison `received` de
    `VAT_DOCUMENT_NOT_CODED` (`:913`, validation ; `:1245`, solde ; `:1292`, avoir) : n'est plus rendue pour une année
    en reçu en méthode effective (codée et différée), réservée (AC-8 : reprise par 86-4a pour la TDFN et le forfait en
    reçu) — texte réécrit sans retirer la valeur ; « Le solde codé » et « L'avoir codé » : une vente différée se
    contre-passe sur son compte différé (AC-7 (c)), l'avoir à mode changé et son repli (AC-7 (d), (e)) ; l'audit
    (`invoice.validated`, `credit_note.created`, `supplier_invoice.validated`) : la clé `journalEntry`, **même forme
    que l'audit de `journal_entry.created`** (`vat` imbriqué sur les lignes codées seulement, `:524`), ajoutée aux deux
    dernières, et, pour `invoice.validated`, les clés neuves (`version`, `projectId`, `foreign`, `vat`) écrites comme
    ajout (AC-10) ; chaque ajout
    marqué *(depuis la release de l'Epic 87)*.
16. **AC-16 — Manuel FR** (`.tex` seulement, aucun PDF) : `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex`
    § « Les rôles des contre-prestations reçues » (`:371-376`, phrase `:374`, « dont l'emploi viendra dans une version
    ultérieure ») réécrit : les rôles servent à la validation des pièces d'une année en reçu ; **un seul** compte
    actif, imputable, en CHF par rôle ; aucun ou plusieurs → la validation est refusée (les deux refus nommés) ; les
    comptes de TVA due et d'impôt préalable restent exigés (le règlement y transférera la TVA). Le reste du manuel
    (chapitre TVA, écrans, mention sur les pièces, phrase de `ecritures-comptables.tex:71-73`) est à 87-1b ; `grep -n
    "version ultérieure\|pas encore pris en charge" docs/manual/fr/` relevé au Dev Agent Record, chaque site attribué
    à 87-1a ou 87-1b.
17. **AC-17 — Multi-société, RBAC** : aucune route neuve ; les routes de validation gardent leurs rôles ; toute
    lecture neuve (candidats, codes, statut) est portée par `company_id` ; un compte différé d'une autre société
    n'est jamais candidat (test).

## Tasks / Subtasks

- [x] T0 — Étape 0 (avant toute ligne) : reprise de l'Epic 85 dans la branche ; recontrôle **au code** de chaque
  point du § Dépendances (noms, signatures, lignes), écart écrit au Change Log avec la ligne lue ; recompte de
  l'inventaire des sites (§ Inventaire) ; état de 87-2a/87-2b/87-3a (noms des modules `vat_received` — ce fichier — et `vat_transfert` — 87-2a).
- [x] T1 — Tests d'abord (§ Tests prescrits), rouges sur la branche reprise (AC-1 à AC-12).
- [x] T2 — `kesh-core` : `accounting/vat_received.rs` (AC-1) ; rang 6 et doc-comments (AC-2).
- [x] T3 — `kesh-db` : `repositories/vat_received.rs` (AC-3, AC-4), `DbError` neufs (`errors.rs`) ; branchement dans
  `validate_invoice` (AC-5), `validate_in_tx` (AC-6), `create_credit_note` (AC-7) ; `TaxDeferred` ajouté à
  `SALE_VAT_LINE_ROLES` (AC-7 (a)) ; statut rendu avec le verdict par les deux `controler_validation` et lu une fois par
  l'avoir (C-1a-17) ; prédicat `service_documents_codes` : reçu en méthode effective → `Servi`, variante `Received`
  gardée (AC-8, C-1a-16) ; avoir à mode changé, transformation du miroir avant la décision et contrôle de rôle
  (AC-7 (d), C-1a-15) ; repli d'une vente différée (AC-7 (e), C-1a-18) ; audit (AC-10).
- [x] T4 — `kesh-api` : mappage des refus (AC-12), texte d'AC-13, `deferredAccounts` (AC-11).
- [x] T5 — `kesh-i18n` : clés (AC-14).
- [x] T6 — `docs/api-external.md` (AC-15), manuel `.tex` (AC-16) ; grep du symptôme (« pas encore pris en charge »,
  « version ultérieure », « VAT_ROLE_DEFERRED_NOT_SUPPORTED ») sur tout le dépôt, sites traités ou attribués à 87-1b.
- [x] T7 — Mutations (§ Mutations), relevé au Change Log ; gate de story (nextest, front, E2E partiel — consignes de
  la station) ; Dev Agent Record (décomptes recomptés à la source, périmètre déclaré).

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**kesh-core (unitaires, `vat_received.rs` et `vat_lines.rs`)**

- T-c1 `est_recu` : `Assujetti` + `Effective` + `Received` → vrai ; `Effective` + `Agreed` → faux ; **`NetTaxRate` +
  `Received` → faux ; `FlatRate` + `Received` → faux** ; `NonAssujetti` (chaque motif) → faux ; invariant, sur toutes
  les combinaisons méthode × mode × assujettissement : `est_recu(s)` ⇒ `service_documents_codes(s) == Servi`
  (*étape 0 du développement, L-2 de la passe ciblée P3* : invariant vrai par construction, gardé pour sa seule valeur
  de documentation ; la garde réelle est portée par les cas nominaux — TDFN et forfait en reçu faux — et par M18).
- T-c2 `role_differe` et `role_ordinaire` sur les quatre rôles (aller-retour identité sur les rôles de leur
  domaine) ; `role_de_compte_differe` et `role_de_compte_ordinaire` sur **tous** les `AccountRole::ALL` (seuls les
  deux bras attendus de chacune rendent `Some`).
- T-c3 `choisir_compte_differe` : `[]` → `Manquant` ; `[7]` → `7` ; `[9, 4, 9]` → `Ambigu { comptes: [4, 9] }`.
- T-c4 `differer` : ligne sans TVA inchangée ; code étranger inchangé ; base `CH` → `base_deferred` sans compte ;
  `tax` `CH` sur `VatPayable` → `tax_deferred` + `VatPayableDeferred` ; sur `VatRecoverable` →
  `VatRecoverableDeferred` ; base déclarée, groupe, code conservés.
- T-c5 rang 6 : `tax_deferred` `CH` sur `VatPayableDeferred` et sur `VatRecoverableDeferred` → admis ;
  `tax_deferred` sur `VatPayable` → `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT` ; `tax` sur `VatPayableDeferred` → idem ;
  `tax_deferred` hors compte de TVA → idem ; `tax_deferred` d'un code étranger sur `ForeignVatPayable` → idem ;
  `tax_deferred` `CH` sur `ForeignVatPayable` → rang 6 bis ; `base_deferred` sur un compte différé → rang 7.
- T-c6 avertissement base × taux sur un groupe différé (base `base_deferred` 100, TVA `tax_deferred` 8,20 au taux
  8,1 %) → `VAT_AMOUNT_DEVIATION` ; côté impôt préalable pour `VatRecoverableDeferred`.

**kesh-db (`#[sqlx::test]` sur le squash, nouveau binaire `crates/kesh-db/tests/vat_received_validation.rs`)**

- T-d1 facture client, année en reçu, deux codes imposables et un exonéré : bases `base_deferred` avec code et
  groupe ; une ligne `tax_deferred` par code sur l'unique compte `VatPayableDeferred` ; créance première ligne au
  débit ; arrondi dernière ligne (facture arrondie) ; totaux inchangés par rapport à la même facture en convenu.
- T-d2 frontière C-0-6 : réglage 2026 convenu, 2027 reçu — facture du 31.12.2026 ordinaire, du 01.01.2027 différée,
  **validées le même jour** (l'horloge n'entre pas en jeu).
- T-d3 aucun compte `VatPayableDeferred` → `VatDeferredAccountMissing`, et ni écriture, ni numéro de facture, ni
  numéro d'écriture consommés (compteurs relus) ; deux comptes → `Ambiguous` avec les deux identifiants triés.
- T-d4 non-candidats : compte différé archivé, non imputable, en devise, d'une autre société → `Missing` (chacun
  seul) ; un candidat valide plus un archivé → le valide.
- T-d5 facture d'une année en reçu toute exonérée, sans aucun compte différé : validée, bases `base_deferred`, aucun
  refus.
- T-d6 convenu inchangé : la même facture en convenu, **avec deux comptes `VatPayableDeferred`** (qui refuseraient en
  reçu) → validée, rôles ordinaires ; idem pour une date non assujettie.
- T-d7 avoir, même mode (vente et avoir en reçu) : contre-passation sur le compte différé **de la vente**, même après
  que le rôle a été déplacé sur un autre compte et qu'un second compte le porte (pas de refus d'ambiguïté) ; solde du
  compte différé de la pièce à zéro après l'avoir ; compte relu archivé → `CreditNoteAccountsArchived` ; la décision
  rend `Coder` (aucun avertissement) et le miroir recopie `tax_deferred` et `base_deferred` (AC-7 (a), (c)).
- T-d7 bis repli d'une vente différée (AC-7 (e)) : vente 2026 en reçu, code désactivé depuis, avoir 2026 → repli
  signalé (`VAT_DOCUMENT_NOT_CODED`, `code_unusable`), écriture sans code, TVA au débit du compte différé **de la
  vente**, différé de la pièce à zéro ; même vente, avoir daté d'une date non assujettie → repli sans avertissement,
  même compte (le compte différé de la vente, sans lecture des réglages : réglage de TVA due vidé, aucun refus) ;
  même vente, avoir daté d'une année en TDFN (reçue ou non) → repli signalé (raison de la méthode), même compte, aucun
  compte des réglages ni candidat différé lu ; vente 2026 en reçu, avoir 2027 en convenu et code désactivé → repli
  sur le compte de TVA due des réglages (la correspondance de AC-7 (d)) ; **vente non codée** (lignes sans code, compte
  de TVA due ordinaire), avoir daté d'une année en reçu en méthode effective, **aucun compte différé dans la
  société** → repli `origin_not_coded`, TVA au débit du compte ordinaire de la vente, aucun
  `VatDeferredAccountMissing`.
- T-d8 *(amendé à la remédiation P2, C-0-21)* : vente en reçu **non transitionnée**, avoir daté d'une année en convenu
  → miroir en rôles différés sur les comptes de la vente, compte différé de la pièce à zéro, formulaire de la période de
  l'avoir inchangé, aucun compte des réglages lu (réglage vidé : aucun refus), gel commun ; vente en convenu, avoir en
  reçu → `tax_deferred` sur le compte différé (et `Missing` sans compte différé). **Mémoire pour 87-3a seulement,
  non testée ici** (vente transitionnée) :
  avoir, mode changé : vente 2026 en reçu, avoir 2027 en convenu → ligne de TVA `tax` sur **le compte de TVA due des
  réglages** (non celui de la vente), bases `base`, réglage vidé → `ConfigurationRequired` (refus rendu avant (3 ter) : rien écrit, aucun numéro d'avoir consommé),
  compte désigné archivé → `CreditNoteAccountsArchived` (le compte nommé), compte désigné non imputable →
  `DesignatedAccountsNotPostable`, retypé → `DesignatedAccountsWrongType` ; compte désigné **sans le rôle
  `VatPayable`** (passif imputable sans rôle) → `DesignatedAccountsWrongType` à `expectedRole = "VatPayable"`,
  `actualRole = null`, rien écrit — **jamais** un repli `code_unusable` (AC-7 (d)) ; la décision juge la liste
  transformée (un compte de TVA des réglages gelé → `ACCOUNT_FROZEN` ou période déposée → `VAT_PERIOD_FILED`, non le
  compte différé de la vente) ;
  vente 2026 convenu, avoir 2027 reçu → `tax_deferred` sur le compte différé (et `Missing` sans compte différé).
- T-d9 facture fournisseur, année en reçu : bases `base_deferred` au débit de la charge, `tax_deferred` au débit du
  `VatRecoverableDeferred` ; part non déductible sur la charge ; acquisition (dette et déduction différées, deux
  comptes différés, C-0-22) ; TVA d'importation à base déclarée **restée `tax`** sur le compte d'impôt préalable des
  réglages, avec sa base déclarée (C-0-23 ; mutation M22) ; `Missing` côté impôt préalable.
- T-d10 gel : facture d'une année en reçu datée d'une période déposée → `VatPeriodFiled` ; rouverte → validée.
- T-d11 contre-passation : facture fournisseur reçue validée puis annulée (`cancel_in_tx`) → les lignes inverses
  portent les rôles différés et les comptes différés d'origine ; aucun contrôle de fond (un compte différé ajouté
  entre-temps ne refuse rien). **Dévalidation** (`unvalidate_in_tx`) d'une facture fournisseur reçue validée puis
  annulée : les deux écritures sont supprimées, aucune ligne différée ne reste ; datée d'une période déposée →
  `VatPeriodFiled` (le gel tient sur la suppression, comme pour une facture client).
- T-d12 formulaire et concordance inchangés (relecture des dépôts 83-1b, 83-3a) : une écriture différée (contre-
  passation de T-d11 datée d'une période d'une année en convenu, ou écriture posée par le dépôt dans le test) ne
  change aucun chiffre du formulaire de la période ni la concordance (aucun écart nommé), comparé à la même période
  sans elle.
- T-d14 ordre des refus (AC-5, AC-6) : facture d'une année en reçu avec TVA non nulle, **sans compte de TVA due aux
  réglages** et sans compte différé → `ConfigurationRequired("default_vat_payable_account_id")` (le générateur
  d'abord) ; avec le réglage et sans compte différé → `VatDeferredAccountMissing` ; compte de TVA due **sans le rôle
  `VatPayable`** et sans compte différé → `DesignatedAccountsWrongType` de (2 sexies) (avant l'exercice, avant le
  compte différé) ; réglage renseigné, rôle juste, compte archivé ou non imputable en reçu : validée (non jugé à la
  validation, C-1a-6) ; sans exercice et sans compte différé → `FiscalYearInvalid` (avant le compte différé). Aucune
  réponse d'une pièce en reçu en méthode effective ne porte `VAT_DOCUMENT_NOT_CODED` de raison `received` ; une année
  en TDFN **et** en reçu garde des lignes sans code et la raison `net_tax_rate` (avant l'intégration de 86-4a ;
  `received` après, AC-8), sans aucun compte différé lu (précédence de l'AC-8, portée par `est_recu`) : sonde par
  **deux** comptes `VatPayableDeferred` (qui refuseraient en ambiguïté) et un compte de TVA due des réglages **non
  imputable** (que `check_written` refuse, `generated.roles` intact) → `DesignatedAccountsNotPostable`, aucun
  `VatDeferredAccountAmbiguous` ; de même pour une **facture fournisseur** et un **avoir** d'une année en TDFN, puis en
  taux forfaitaire, en reçu (aucun candidat lu, aucun refus du compte différé, écriture sans code ; l'avoir d'une vente
  différée replie sur le compte différé de la vente, AC-7 (e)). Une facture d'une année en reçu avec une
  ligne chiffrée **sans code** → `VAT_CODE_REQUIRED` (comme en convenu). Côté fournisseur : facture d'une année en reçu
  avec TVA non nulle, sans compte d'impôt préalable aux réglages →
  `ConfigurationRequired("default_vat_recoverable_account_id")` ; avec le réglage, sans `VatRecoverableDeferred` →
  `VatDeferredAccountMissing` ; compte d'impôt préalable sans son rôle → `SUPPLIER_VAT_ACCOUNT_INVALID` (2 quater,
  avant le compte différé) ; une ligne sans code → `VAT_CODE_REQUIRED`. Aucune réponse d'avoir ni de facture
  fournisseur en reçu en méthode effective ne porte la raison `received`.
- T-c7 prédicat (`vat_lines_documents` ; test existant étendu) : méthode effective et reçu → `Servi` ; TDFN et
  forfait en reçu → `NonServi(NetTaxRate)` / `NonServi(FlatRate)` ; `RaisonNonServi::Received.code()` reste
  `"received"` (variante gardée, AC-8). **Tests existants qui changent de sens** (à réécrire, non à supprimer) :
  `diminutions_tva.rs`, `etapes_2_et_3_lisent_le_verdict` (`:500-526` : le cas `assujetti(Effective, Received)` y
  attend la raison `received` ; il attend désormais l'étape 4, `None`, comme le convenu ; ajouter TDFN et forfait
  **en reçu** → `net_tax_rate` / `flat_rate`) ; `etape_1_vente_non_codee_signalee_seulement_en_effective`
  (`:465-490`) garde son assertion (`origin_not_coded` en reçu effectif, `Servi` désormais) mais son commentaire
  (« l'accesseur de 85-4a ») se réécrit, et il gagne TDFN et forfait en reçu → repli sans avertissement ; le
  recensement de l'étape 0 complète la liste.
- T-d13 audit : les détails de `invoice.validated` d'une facture reçue portent, dans `journalEntry.lines[i]`,
  `vat.role == "tax_deferred"`, `vat.codeId`, `vat.group` (et `base_deferred` sur les lignes de produit) ; la ligne
  sans code (créance) n'a **pas** de clé `vat` ; une facture en convenu garde les clés d'avant (`id`, `entryNumber`,
  `journal`, `entryDate`, `description`, lignes à `accountId`, `lineOrder`, `debit`, `credit`) plus les ajouts
  d'AC-10 ; `journalEntry` est égal aux `details` de l'audit `journal_entry.created` de la même écriture, **hors
  `vatWarnings`** (même instantané, écrit par `create_in_tx` ; *étape 0 du développement, L-1 de la passe ciblée P3* :
  `entry_snapshot_json` est `pub(crate)`, invisible d'un binaire de test d'intégration).
- T-d13 bis : `credit_note.created` d'un avoir d'une vente reçue porte `journalEntry` (lignes à `vat.role`
  `tax_deferred` et `base_deferred`), et `journalEntryId` toujours (ajout seulement).
- T-d13 ter : `supplier_invoice.validated` d'une facture fournisseur reçue porte `journalEntry` (ligne à
  `vat.role == "tax_deferred"` sur `VatRecoverableDeferred`), et `journalEntryId` toujours.

**kesh-api (e2e, binaire existant des factures, avoirs et factures fournisseur, ou `vat_received_e2e.rs`)**

- T-a1 `POST /api/v1/invoices/{id}/validate` en reçu : 200, écriture rendue avec les rôles différés ; sans compte
  différé → `400 VAT_DEFERRED_ACCOUNT_MISSING`, `details.accountRole` ; deux comptes → `…_AMBIGUOUS`,
  `details.accountIds`. Même paire pour `POST /api/v1/credit-notes` et `POST /api/v1/supplier-invoices/{id}/validate`.
- T-a2 `GET /api/v1/vat-settings` : `deferredAccounts` à `missing`, `ok` (`accountIds: [id]`), `ambiguous` ; scopé
  par société (un compte d'une autre société n'apparaît pas).
- T-a3 `VAT_ROLE_DEFERRED_NOT_SUPPORTED` toujours rendu par `POST /journal-entries` et par le geste « attributs de
  ligne », message neuf (FR).
- T-a5 le formulaire d'une année en reçu reste indisponible après cette story (la levée est à 87-3a, C-0-10) :
  `GET /api/v1/vat-periods/{year}/{period}/form` → `409 VAT_FORM_UNAVAILABLE`, `details.reason =
  "consideration_not_served"`, et `GET /api/v1/vat-periods/{year}` → `unavailableReason` de même — le test existant
  (`crates/kesh-api/tests/vat_form_e2e.rs`, cas `2028`) n'est pas touché.
- T-a4 parité des clés i18n des quatre locales (test existant du crate, recompté).

## Mutations prescrites (règles critiques ; chacune doit faire rougir au moins un test, relevé au Change Log)

- M1 `role_differe` rend le rôle inchangé → T-c2, T-d1 rouges.
- M2 `choisir_compte_differe` prend le premier candidat au lieu de refuser l'ambiguïté → T-c3, T-d3 rouges.
- M3 le mode lu à la date du jour au lieu de la date de la pièce → T-d2 rouge.
- M4 rang 6 admet `tax_deferred` sur `VatPayable` → T-c5 rouge.
- M5 l'avoir recopie toujours le rôle de la vente (sans règle du mode) → T-d8 rouge (cas convenu → reçu).
- M21 *(remédiation P2)* l'avoir en convenu d'une vente reçue non transitionnée passe la TVA au compte ordinaire (branche
  « reçu → convenu » rétablie) → T-d8 rouge. M10, M14 : sans objet depuis C-1a-20 (branche retirée).
- M22 *(remédiation P2, C-0-23)* l'exemption de la TVA d'importation retirée de `differer` → T-c4 et T-d9 rouges.
- M13 la transformation du mode changé appliquée **après** la décision (au lieu de la liste passée à
  `decider_codage_diminution`) → T-d8 rouge (gel jugé sur le compte différé de la vente).
- M14 le contrôle de rôle du compte des réglages retiré de l'avoir à mode changé → T-d8 rouge (repli `code_unusable`
  au lieu du refus).
- M15 `TaxDeferred` absent de `SALE_VAT_LINE_ROLES` → T-d7 rouge (`SALE_VAT_NOT_FOUND` au recoupement).
- M16 le repli d'une vente différée écrit sur le compte de TVA due des réglages en même mode → T-d7 bis rouge.
- M18 `est_recu` sans la méthode (mode seul) → T-c1 et T-d14 rouges (TDFN en reçu : `VatDeferredAccountAmbiguous`
  au lieu de `DesignatedAccountsNotPostable`).
- M19 l'avoir daté d'une date non assujettie (ou d'une année en TDFN) traité comme « convenu » (transformation (d)) →
  T-d7 bis rouge (`ConfigurationRequired` sur réglage vidé, ou TVA sur le compte des réglages).
- M20 `credit_note.created` sans la clé `journalEntry` → T-d13 bis rouge.
- M6 le filtre `active` (ou `postable`, ou `currency IS NULL`, ou `company_id`) retiré des candidats → T-d4 rouge.
- M7 le compte différé exigé même sans ligne de TVA → T-d5 rouge.
- M8 l'étape « (2 différé) » lue aussi en convenu (refus d'ambiguïté en convenu) → T-d6 rouge.
- M17 le choix du compte différé (et son refus) avancé à l'étape « (2 différé) » → T-d14 rouge (`VatDeferredAccountMissing`
  rendu avant `FiscalYearInvalid` et avant `ConfigurationRequired`).
- M10 l'avoir de mode changé recopie le compte de TVA de la vente au lieu de celui des réglages (ou l'inverse) → T-d8 rouge.
- M11 `ConfigurationRequired` supprimé en reçu → T-d14 rouge.
- M12 la condition de `VAT_CODE_REQUIRED` laissée à « convenu » (prédicat de C-1a-16 non employé par ce site) →
  T-d14 rouge (ligne sans code d'une année en reçu).
- M9 `appliquer_mode_recu` ne retire pas `VatPayable` de `generated.roles` → un test où le compte de TVA due est
  **non imputable** et la facture en reçu (validée) rougit (à ajouter à T-d1 comme cas).

## Inventaire des sites — chemins qui écrivent l'écriture d'une pièce validée (ensemble clos, recompté à l'étape 0)

Commande : `grep -rn "journal_entries::create_in_tx\|create_in_tx_with_policy(\|reverse_owned_in_tx(" crates/kesh-db/src crates/kesh-api/src --include=*.rs`
(relevé à la fiche : 21 appels de production hors commentaires et définitions), trié :

| # | Site | Classe | Sort dans 87-1a |
|---|---|---|---|
| 1 | `invoices.rs:3035` (`validate_invoice`) | validation facture client | **résolu** (AC-5) |
| 2 | `credit_notes.rs:1019` (`create_credit_note`) | avoir | **résolu** (AC-7) |
| 3 | `supplier_invoices.rs:2768` (`validate_in_tx` ; `create_validated_in_tx` par lui) | validation facture fournisseur | **résolu** (AC-6) |
| 4 | `supplier_invoices.rs:3754` (`cancel_in_tx`, `reverse_owned_in_tx`) | contre-passation | **résolu par construction** : recopie (C-4-10), T-d11 |
| 4 bis | dévalidation fournisseur (`unvalidate_in_tx`, `supplier_invoices.rs:2295`, `:2297`, `delete_in_tx` ×2) | suppression | inchangé (gels de 84-2 et 88 sur la suppression), T-d11 |
| 5 | dévalidation d'une facture client (`invoices.rs:2056`, `delete_in_tx`) | suppression | inchangé (gels de 84-2 et 88 sur la suppression) |
| 6 | `invoice_settlements_write.rs:421`, `:805`, `:1202` (annulation, `reverse_owned_in_tx`) ; `supplier_invoices.rs:2719`, `:3550` (annulation du règlement) ; `routes/reconciliation.rs:3447`, `:4500`, `:5025`, `:5972`, `:6471` ; règlements groupés ; annulations (`settlement_cancellation.rs`) | règlements, soldes, paiements | **hors story** → 87-2a (client), 87-2b (fournisseur) ; d'ici là, un solde d'une facture reçue lit les lignes différées par le lecteur de 85-1 : comportement transitoire interne à la branche, jamais publié seul (l'epic sort entier) |
| 7 | `journal_entries.rs:467` (saisie), `journal_entry_conversions.rs:618`, `:628`, `:751`, `fx_revaluation.rs:943`, `routes/wise.rs:1202`, `routes/provider_accept.rs:1892`, assistant de TVA | écritures manuelles, de caisse, de banque, de prestataire, conversions | **non concernés** (principe 4 : datées du paiement, rôles ordinaires) ; la saisie refuse les rôles différés (AC-13) |
| 8 | geste « attributs de ligne » (`routes/journal_entries.rs:2122`), recodage et appariement (Epic 82, années reçues écartées `vat_recoding.rs:183`) | modification d'attributs | **angle mort assumé** : le code d'une ligne différée ne se corrige pas par le geste (rôle différé refusé) — dévalider puis revalider la pièce ; issue à ouvrir au développement (Q-1a-3) |
| 9 | restauration d'un `.keshbackup` (`backup.rs`) | copie brute des colonnes | non concerné (aucune règle à appliquer à une copie) |
| 10 | `kesh-seed` (`pieges.rs:592`, `:616`) | données de démonstration | passent par les sites 1 et 3 ; rien à faire |

Un site trouvé à l'étape 0 hors de ce tableau (par exemple une route de ventes externes, une validation par lot) est
résolu dans la story s'il valide un des trois documents par un autre chemin que les dépôts 1 à 3, sinon écrit ici
avec son sort.

### Lecteurs des comptes de TVA — ce que le mode reçu change pour eux (ensemble clos, recompté à l'étape 0)

Commande, **les deux côtés** (TVA due et impôt préalable) :
`grep -rln "default_vat_payable_account_id\|default_vat_recoverable_account_id\|VatPayable\b\|VatRecoverable\b" crates/kesh-db/src crates/kesh-report/src crates/kesh-api/src --include=*.rs`
(relevé à la validation P2 — à l'étape 0 du 2026-12-17, `vat_report` n'existe plus et s'ajoutent `sale_documents_vat`,
`supplier_documents_vat`, `diminutions_tva` —, hors `test_fixtures.rs` et définitions — `entities/account.rs`,
`entities/company_invoice_settings.rs`, `errors.rs` des deux crates — : kesh-db `invoices`, `credit_notes`,
`supplier_invoices`, `invoice_settlements`, `invoice_settlements_write`, `company_invoice_settings`, `vat_concordance`,
`vat_recoding`, `accounts` ; kesh-report `vat_report`, `balance_sheet` ; kesh-api `vat_tax_account`,
`routes/company_invoice_settings`, `routes/contrepartie_tva`, `routes/journal_entries`, `exports/csv_tables`).

| Lecteur | Ce que la validation en rôles différés lui fait | Sort |
|---|---|---|
| `kesh-report/src/vat_report.rs` (`GET /api/v1/reports/vat`, rapport « par taux » de la 11-2) | — | **sans objet, vérifié à l'étape 0 du 2026-12-17** : le fichier n'existe plus à la tête `ca6d3c0db` (`test -e crates/kesh-report/src/vat_report.rs` faux ; supprimé par 83-6) ; Q-1a-5 close |
| `kesh-api/src/vat_tax_account.rs` (`compte_tva_designe`, assistant de TVA 82-1a, codage 82-5a) | choisit le compte **ordinaire** désigné d'un rôle ; écrit des rôles ordinaires (principe 4) | non concernés |
| `kesh-api/src/exports/csv_tables.rs:1486-1514` | exporte les deux colonnes de réglage des comptes de TVA (copie brute) | non concerné |
| `kesh-api/src/routes/company_invoice_settings.rs` | lit et écrit les réglages de compte de TVA (due et impôt préalable) ; ne lit ni n'écrit aucun rôle de compte | non concerné |
| validations (`invoices`, `supplier_invoices`) et `accounts` | sites 1 et 3 de l'inventaire ; `accounts` lit et écrit le rôle d'un compte | AC-5, AC-6 ; `accounts` non concerné |
| formulaire (83-1) et concordance (83-3a), 84-5 | ignorent les rôles différés ; la concordance ne lit que les comptes `VatPayable`/`VatRecoverable` | **vérifié** (§ Contexte), T-d12 |
| `kesh-report/src/balance_sheet.rs:512` | classe déjà les deux comptes différés au bilan | rien à faire |
| avoir, solde, règlement (`credit_notes`, `invoice_settlements*`, `sale_vat_lines`, `sale_entry_lines`) | lisent la TVA de la vente sur son écriture (rôles de `SALE_VAT_LINE_ROLES`) | avoir : AC-7 ; solde et règlement : 87-2a |
| lecteurs neufs de l'Epic 85 : `sale_documents_vat.rs` (rôle du compte de TVA due désigné, `controler_le_role_de_la_tva_due` `:688`), `supplier_documents_vat.rs` et `purchase::controler_achat` (rôle des comptes de TVA d'un achat), `diminutions_tva.rs` (lignes de la vente, décision) | jugent le **rôle** des comptes ordinaires désignés | continuent de courir en reçu (AC-5, AC-6) ; l'avoir à mode changé réemploie le premier (AC-7 (d)) ; la décision reçoit le statut sans le relire (AC-7 (b)) |
| Epic 104 : écritures du décompte et de son paiement (`routes/vat_returns.rs`, `routes/reconciliation_vat.rs`) | lisent les rôles `tax` seulement (`kesh-core/src/accounting/vat_settlement.rs:54`, « Les rôles différés ne sont jamais comptés ») | non concernés |
| assistant de TVA et saisie manuelle (`contrepartie_tva`, `routes/journal_entries.rs`) | écrivent des rôles ordinaires (principe 4) | non concernés |
| recodage et appariement (`vat_recoding`) | écartent les années en reçu (`vat_recoding.rs:183`) | non concernés (angle mort n° 8) |

**Gels** (classe fermée « une écriture différée échappe-t-elle à un gel ? ») : tout site 1 à 4 passe par
`create_in_tx_inner` (gel de période déposée sur `ligne_codee`, gels de compte et d'exercice, verrou de période) ou
par `reverse_owned_in_tx` (qui passe par le socle de la contre-passation et ses gels — à relire au code à l'étape 0, ligne citée au Change Log) — aucun non résolu à la date de la fiche.

## Dev Notes

### État du code lu (worktree `e87-epic`, `061a2389e` ; réaligné à la tête `ca6d3c0db` le 2026-12-17)

Voir § Contexte (chemins et lignes). À retenir pour l'implémentation :

- Le générateur codé de la facture client est `generate_coded_invoice_journal_lines` (`invoices.rs:2383`, sur
  `kesh_core::accounting::vat_lines::assembler_vente_codee`) ; `generate_invoice_journal_lines` (`:2201`) et
  `…_rounded` (`:2329`) restent ceux des années non servies, **sans code**. L'écrivain de l'achat est
  `kesh_core::accounting::purchase::assembler_ecriture_achat`, converti par `generated_purchase_lines`
  (`supplier_invoices.rs:153`, rend `(GeneratedLines, Decimal)`). **87-1a ne réécrit aucun générateur** : elle
  transforme leurs lignes après coup (C-1a-2), au seul point `appliquer_mode_recu_aux_lignes` (C-1a-13), appelé par les
  trois dépôts (par son enveloppe `appliquer_mode_recu` pour les deux à `GeneratedLines` ; l'avoir, sur la liste du
  miroir).
- `GeneratedLines { lines, roles }` (rôles désignés écrits) est défini `company_invoice_settings.rs:1024`,
  `check_written` `:1270`.
- `create_in_tx` contrôle les lignes codées (rang 6 compris) **après** la transformation : un oubli de compte différé
  ou de rôle se verrait au rang 6, pas au grand livre ; pour l'avoir, c'est l'étape 4 de la décision qui le voit (d'où
  le contrôle de rôle de l'AC-7 (d), sans lequel elle replierait).
- Ordre des verrous : les candidats différés en partagé à « (2 différé) », après (2 sexies) côté client et (2 quater)
  côté fournisseur, avant l'exercice — compatible avec les verrous partagés de `fk_jel_account` (doc-comment de
  `validate_invoice`, `invoices.rs:2499-2530`).
- Lecture des codes : `vat_lines::code_lu_de_la_societe` (`repositories/vat_lines.rs:395`, portée par société, sur
  `code_lu` `:54`, seule construction de `CodeLu`) pour la juridiction ; ne pas relire la juridiction autrement. Statut :
  jamais relu par 87-1a (C-1a-17).
- Audit (AC-10) : les lignes de `journalEntry.lines` des détails n'ont toujours pas d'attributs TVA à la tête relue
  (`invoices.rs:3174-3179`), et `credit_note.created` et `supplier_invoice.validated` n'ont pas d'objet
  `journalEntry` du tout. La sérialisation existe déjà : `journal_entries::entry_snapshot_json`/`line_snapshot_json`
  (`journal_entries.rs:1739-1790`, `vat` imbriqué sur les lignes codées) ; les trois audits la réemploient (C-1a-19),
  aucune fonction neuve.

- **Reprise vers 87-3a** (*revue de code P1, M1 ; réécrite à la remédiation P2, décision du décideur TVA C-0-21*) : le
  défaut relevé n'était pas un double comptage mais une **TVA perdue** — l'avoir en convenu d'une vente écrite en
  reçu débitait la TVA due ordinaire (diminution déclarée) pendant que le crédit de la vente restait sur le compte
  différé, jamais déclaré, et l'avoir passant la facture en `cancelled`, la transition de 87-3a l'aurait exclue.
  **Remède appliqué ici** (C-1a-20) : tant que la vente n'a pas été transitionnée, l'avoir la contre-passe en rôles
  différés sur ses comptes, quelle que soit sa date. **À 87-3a** : vérifier qu'une pièce créditée n'a plus de reste
  différé (la concordance des comptes différés le montre) ; si 87-3a admet l'avoir d'une pièce transitionnée (au lieu
  du refus de son AC-11), brancher sa condition au point d'accroche de `changement_de_mode` et rétablir pour ce seul
  cas le compte de TVA due ordinaire (branche du commit `f80a27163`).

### Ce qui doit être préservé

- Créance première ligne au débit et arrondi dernière ligne de l'écriture de vente (règlement, solde, rapprochement
  et avoir les relisent positionnellement).
- Les écritures en convenu, octet pour octet (T-d6).
- L'exclusion de la contre-passation des contrôles de fond (C-4-10).
- `VAT_ROLE_DEFERRED_NOT_SUPPORTED` aux routes manuelles (code et `details` inchangés ; seul le texte change).

### Sécurité, multi-société, RBAC

Aucune route neuve ; `deferredAccounts` lu sous la société de l'utilisateur ; candidats scopés `company_id` ; aucun
identifiant d'une autre société ne peut entrer dans `details.accountIds`.

### Périmètre et découpage

Modules touchés : `kesh-core` (`accounting/vat_received.rs` neuf, `vat_lines.rs`, `vat_lines_documents.rs` — une
règle du prédicat —), `kesh-db` (`repositories/vat_received.rs` neuf, `invoices.rs`, `credit_notes.rs`,
`supplier_invoices.rs`, `sale_documents_vat.rs` et `supplier_documents_vat.rs` — le statut rendu avec le verdict —,
`diminutions_tva.rs` si le contexte de la décision change de forme, `invoice_settlements.rs` — `SALE_VAT_LINE_ROLES` —,
`errors.rs`), `kesh-api` (`errors.rs`, `routes/vat_settings.rs`),
`kesh-i18n`, `docs/`. Quatre crates et la documentation : sous la borne de cinq modules, **aucune dérogation**.
Story non redécoupée (consigne du kickoff).

### Dépendances (à recontrôler à la validation et à l'étape 0)

- **Epic 85 (documents codés) — livré, repris dans la branche (`a3e000764`), recontrôlé à l'étape 0 du 2026-12-17** :
  - **85-4a** : livré tel qu'attendu — lignes codées sur le compte de TVA due désigné (rôle `VatPayable`, contrôlé en
    (2 sexies)), générateur codé `generate_coded_invoice_journal_lines` qui rend `GeneratedLines` avant
    `create_in_tx`, invariants positionnels gardés ; prédicat unique `service_documents_codes` lu par
    `VAT_CODE_REQUIRED`, le choix du générateur et l'avertissement (C-4a-20 de l'Epic 85) : 87-1a le réemploie
    (AC-8, C-1a-16) ;
  - **85-7a** : livré — assembleur `assembler_ecriture_achat`, forme `Codee` sur le verdict, `controler_achat` (2 quater),
    conversion `generated_purchase_lines` ;
  - **85-5** : l'avoir codé est le **miroir** de la vente, décidé par `decider_codage_diminution` (AC-7 : 87-1a s'y
    branche par l'interface ménagée, C-5-12, C-5-15) ; le solde codé (`VentilationDuSolde`, bases C-5-21) relève de
    87-2a pour une pièce différée ;
  - **85-1** : `sale_vat_lines` lit les rôles de `SALE_VAT_LINE_ROLES` (une constante) : 87-1a y ajoute `TaxDeferred`
    (AC-7 (a)) ;
  - la sérialisation des lignes codées pour l'audit existe (`journal_entries::entry_snapshot_json`, `vat` imbriqué,
    Story tva1-4a) mais les trois audits de validation ne l'emploient pas : AC-10 la réemploie.
- **Epic 104** (repris, `8fc4dc290`) : ses écritures de décompte et de paiement ne lisent que les rôles `tax` ; rien
  d'attendu.
- **Epic 86 (TDFN, `epic/tva-6-tdfn`, non repris)** : 86-4a donne à la raison la forme `Received { au_taux_net }` et
  range la TDFN et le forfait **en reçu** sous `NonServi(Received { au_taux_net: true })` ; 87-1a garde la variante et
  sert en `Servi` la seule méthode effective en reçu ; la forme commune du prédicat est écrite à l'AC-8, posée par le
  second arrivé à l'intégration. La **TDFN en reçu** n'est servie ni par 86 ni par 87 (décision du 2026-12-17 : petit
  epic des transitions de méthode, après les Epics 86 et 87) : aucune pièce TDFN n'est différée par 87-1a.
- **Epic 81** (sur la branche) : rang 6 de `refus_de_ligne` modifié par AC-2 (comportement nouveau sur des lignes
  que seul Kesh écrit ; l'API manuelle refuse toujours les rôles différés en forme).
- **Epic 83** (sur la branche) : le formulaire et la concordance ignorent les rôles différés — vérifié au code
  (§ Contexte), rien à changer ; **le service du formulaire pour une année en reçu (`ConsiderationNotServed`) n'est
  pas levé par 87-1a** (Q-1a-1, C-0-10) ; **83-6** a retiré l'ancien rapport `GET /api/v1/reports/vat`
  (Q-1a-5 sans objet, vérifié à l'étape 0 du 2026-12-17).
- **Epic 84** (sur la branche) : gel `VAT_PERIOD_FILED` sur `ligne_codee` (différée comprise), inchangé (C-1a-8).
- **87-1b** : affiche `deferredAccounts` (AC-11) et les messages des deux refus (localisés par le serveur, AC-12, AC-14 ;
  aucune clé frontend pour leur texte) ; garde le libellé de la raison `received` (AC-8) ; écrit le chapitre
  TVA du manuel et la phrase `ecritures-comptables.tex:71-73` ; mention « TVA due au paiement » à partir de
  `GET /vat-settings/status` (`setting.consideration`, existant).
- **87-2a** : loge le calcul du transfert dans `kesh_core::accounting::vat_transfert` (module distinct, C-2a-10) ; lit le mode de
  la pièce **sur son écriture** (rôles différés présents), comme l'avoir de l'AC-7 ; reprend le lecteur étendu au
  rôle `tax_deferred` pour trouver le compte différé de chaque code.
- **87-2b** : même chose pour les factures fournisseur (deux comptes différés pour une acquisition).
- **87-3a** : la transition écrit des lignes `tax_deferred` datées d'une année en convenu (admises : AC-2, C-1a-5) ;
  son écriture est le présupposé de l'AC-7 « mode changé » ; la concordance des comptes différés (conception § 3.2)
  emploie `deferred_account_candidates` (AC-3) ou lit les rôles, à son choix.

### Project Structure Notes

- Neuf : `crates/kesh-core/src/accounting/vat_received.rs` (+ `vat_received_tests.rs` si le patron du dossier sépare
  les tests, comme `vat_form_tests.rs`), `crates/kesh-db/src/repositories/vat_received.rs`,
  `crates/kesh-db/tests/vat_received_validation.rs`.
- Modifiés : listés au § Périmètre. Aucune migration ; aucun fichier de `migrations/`, `test-schema/`,
  `migrations.sha384` ne change (vérifié au diff).

### References

- Conception finale de la TVA opposable (hors dépôt) : § 1.3, **§ 1.5**, § 1.6, § 3.2, § 9.2, § 11 (6), § 12 TVA-7.
- `droit-tva.md` § 2 (art. 39 LTVA ; art. 106-107 OTVA).
- Fichier d'epic `_bmad-output/planning-artifacts/epic-87-recu-periodes-acomptes.md` (noms partagés, interfaces) ;
  registre `epic-87-choix-autonomes.md` (C-0-3, C-0-6) ; fichier d'epic 85 (branche `epic/tva-5-documents`, C-0-4) ;
  fiche 85-1 (commitée sur `epic/tva-5-documents`, relue à la tête `2db787e31`) ; fiche 83-6 (retrait de l'ancien
  rapport de TVA).

## Notes de version

- ⚠️ **Changement du contrat de l'API, pour les années réglées en contre-prestations reçues seulement** : la
  validation d'une facture client, d'un avoir et d'une facture fournisseur écrit la base en `base_deferred` et la TVA
  en `tax_deferred` sur le compte de **TVA due sur créances ouvertes** (ou d'**impôt préalable sur dettes ouvertes**) ;
  refus neufs `400 VAT_DEFERRED_ACCOUNT_MISSING` et `400 VAT_DEFERRED_ACCOUNT_AMBIGUOUS` (un seul compte actif,
  imputable, en CHF par rôle). Rien ne change pour une année en contre-prestations convenues.
- Un avoir d'une vente écrite en convenu s'écrit dans le mode de **sa** date ; l'avoir d'une vente écrite en reçu la
  contre-passe en rôles différés, quelle que soit sa date (tant que la vente n'a pas été transitionnée).
- `GET /api/v1/vat-settings` : champ `deferredAccounts` (ajout).
- Le texte de `VAT_ROLE_DEFERRED_NOT_SUPPORTED` change (le code non).
- Journal d'audit (ajout, toutes années) : `credit_note.created` et `supplier_invoice.validated` portent l'objet
  `journalEntry` ; celui d'`invoice.validated` prend la forme de `journal_entry.created` (clés ajoutées : `version`,
  `projectId`, `foreign`, `vat` sur les lignes codées ; aucune retirée).

## Choix autonomes et questions produit

### Choix

- **C-1a-1** — Module pur nommé `kesh_core::accounting::vat_received` (fichier neuf) : mode de l'année, rôles différés,
  choix du compte différé, validation. Le calcul du transfert n'y entre pas : 87-2a le loge dans `vat_transfert`
  (C-2a-10, qui amende C-0-5 — deux modules purs au lieu d'un). Le pendant `kesh-db` porte le même nom. Motif : un
  module par responsabilité du reçu (réalignement sur 87-2a, validation P6).
- **C-1a-2** — **Transformation après génération**, non paramètre du générateur de l'Epic 85 : les lignes codées
  ordinaires sont générées, puis `appliquer_mode_recu` change rôles et comptes en un seul point appelé par les trois
  dépôts. Motif : ne pas dépendre de la forme interne des générateurs de l'Epic 85 (et de l'Epic 86), un seul site à
  tester, et la parité convenu/reçu des montants vraie par construction. Alternative écartée : un paramètre de mode
  dans chaque générateur (trois sites, couplage à leur signature).
- **C-1a-3** — Le compte différé se déduit du **rôle du compte d'origine** de la ligne de TVA (`VatPayable →
  VatPayableDeferred`, `VatRecoverable → VatRecoverableDeferred`), non du sens ni du genre du document : une
  acquisition (dette et déduction) et un avoir (TVA au débit) tombent juste sans cas particulier.
- **C-1a-4** — Seules les lignes d'un code de juridiction `CH` sont différées ; un code étranger (aujourd'hui en
  fixture seulement) garde ses rôles ordinaires et ses comptes `Foreign*`, et le rang 6 refuse une ligne
  `tax_deferred` d'un code étranger. Motif : `vat_years` est le réglage du décompte suisse (addendum du 2026-12-05).
- **C-1a-5** — Pas de refus « rôle différé hors année en reçu » : la transition (87-3a) et les contre-passations en
  écrivent légitimement dans une année en convenu ; le rang 6 suffit à garder le compte.
- **C-1a-6** — En reçu, le compte de TVA due (ou d'impôt préalable) des réglages reste **exigé** par la génération
  (`ConfigurationRequired` inchangé : le règlement y transférera la TVA), et son **rôle** reste jugé à la validation
  par les contrôles de l'Epic 85, qui courent en reçu comme en convenu ((2 sexies) `controler_le_role_de_la_tva_due`
  côté client, (2 quater) `controler_achat` côté fournisseur) ; mais il n'est plus « écrit » à la validation : retiré
  de `generated.roles`, il n'est plus jugé par `check_written` (archivé, type, imputabilité) à ce moment — il le sera
  au règlement (87-2a/2b). *(Réécrit à l'étape 0 du 2026-12-17 : la phrase d'avant disait le compte « plus jugé » à
  la validation, faux pour son rôle depuis l'Epic 85.)*
- **C-1a-7** — Avoir : le mode se lit à la date de l'avoir (C-0-6 appliqué à la pièce « avoir ») ; même mode que la
  vente → relecture des comptes et rôles de la vente (doctrine de 85-1) ; mode changé → écriture dans le mode de
  l'avoir. Motif : après la transition du 1er janvier (art. 106 OTVA), la TVA de la créance ouverte n'est plus sur
  le compte de la vente.
- **C-1a-8** — Gel : une ligne différée est une ligne codée pour `VAT_PERIOD_FILED` (règle de 84-2 inchangée), bien
  qu'elle ne compte pas au formulaire. Motif : ne pas refaire les gels (consigne de l'epic) ; le plus strict
  l'emporte ; une pièce tardive se date dans une période ouverte, comme en convenu. Alternative écartée : exempter les
  écritures entièrement différées (elles changeraient la concordance des comptes différés d'une période déposée).
- **C-1a-9** — `VAT_ROLE_DEFERRED_NOT_SUPPORTED` reste aux routes manuelles et au geste « attributs de ligne » : les
  rôles différés ne sont écrits que par Kesh (validation, transfert, transition). Seul son texte change.
- **C-1a-10** — Numéros de l'Epic 85 : 85-4a (factures client codées), 85-5 (avoirs et soldes codés, `write_off_vat` par
  code), 85-7a (factures fournisseur codées), 85-1 (lecteur de la TVA de la vente) ; le fichier d'epic 87 les porte
  depuis son réalignement du 2026-12-10 (`8cf008c06`), rien à reporter. Fiches de l'Epic 85 lues à la validation P1
  à la tête `fbd5167b1` de `epic/tva-5-documents`, relues à la validation P2 à la tête `2db787e31` (85-1 validée P2 :
  `sale_vat_lines`, AC-3 et AC-4 de 85-1 inchangés pour ce qu'en attend 87-1a ; forme codée limitée à `tax`, d'où
  l'extension au rôle `tax_deferred` par 87-1a).
- **C-1a-11** — `deferredAccounts` sur `GET /api/v1/vat-settings` (ajout), calculé par la même règle que la
  validation : l'écran (87-1b) n'a pas à reproduire la règle C-0-3 (DRY).
- **C-1a-13** — **Une seule fonction sur des lignes** : `appliquer_mode_recu_aux_lignes(&mut [NewJournalEntryLine])`
  porte toute la règle (AC-4) ; `appliquer_mode_recu` n'est que l'enveloppe des deux générateurs à `GeneratedLines`.
  Motif : l'avoir n'a pas de `GeneratedLines` (son miroir est un `Vec<NewJournalEntryLine>`, `credit_notes.rs:374`), et
  trois points d'appel doivent rester un seul site à tester (DRY, C-1a-2).
- **C-1a-14** — Le statut du réglage de l'année se lit **sans verrou** — par les contrôles de l'Epic 85 pour une
  facture (2 quinquies, 2 ter), en (2 bis) avec les taux pour l'avoir (C-1a-17) —, comme les taux
  (doc-comment de `validate_invoice`, « fenêtre de la milliseconde ») : un changement de mode commité entre cette
  lecture et le commit de la validation peut passer ; écrit comme angle mort assumé, la transition (87-3a) étant le
  seul geste qui change le mode d'une année en cours.
- **C-1a-15** — *(depuis C-1a-20, ne vaut que pour une vente transitionnée, cas de 87-3a)* **Avoir à mode changé, convenu à la date de l'avoir** : le refus `ConfigurationRequired` du réglage
  de TVA due se rend en (3 bis), avant le verrou partagé de (3 ter), et le compte des réglages est jugé comme les autres comptes de
  l'avoir — archivé → `CreditNoteAccountsArchived` (convention de l'avoir, `credit_notes.rs:801-820`), type et
  imputabilité par `check_written` sur le seul rôle `VatPayable` ; **rôle** `VatPayable` jugé en (3 bis) par
  `controler_le_role_de_la_tva_due` de 85-4a (étape 0 du 2026-12-17), faute de quoi le rang 6 de l'étape 4 de la
  décision replierait l'avoir en silence. Motif : une seule table de refus par geste (l'avoir nomme ses comptes
  archivés) ; `InactiveOrInvalidAccounts`, refus de la validation d'une facture, n'a pas cours ici.
- **C-1a-16** — **Un seul prédicat « année servie en documents codés »** (méthode effective, convenu ou reçu,
  assujettie) pour les sites de l'Epic 85 qui jugent aujourd'hui « convenu » (85-4a AC-7, AC-8, AC-9 ; 85-7a AC-6,
  AC-7, AC-10 ; 85-5) : il existe (`service_documents_codes`, `vat_lines_documents.rs:203`), il est réemployé, et
  87-1a n'y change que la règle du reçu en méthode effective (→ `Servi`). Motif : l'exigence du code et le codage
  s'étendent au reçu ensemble, sans qu'un site oublié laisse une pièce en reçu non codée. *(Amendé à l'étape 0 du
  2026-12-17, décision de l'epic : la variante `RaisonNonServi::Received` est **gardée**, non retirée — l'Epic 87
  s'aligne sur 86-4a, qui la porte pour la TDFN et le forfait en reçu ; forme commune à l'AC-8.)*
- **C-1a-17** *(étape 0 du 2026-12-17)* — **Le statut se lit une fois par geste et se passe** : les deux
  `controler_validation` de l'Epic 85 rendent le statut qu'ils ont lu avec le verdict, l'avoir lit le sien en (2 bis)
  et le passe à la décision (la lecture de (6 quater) est retirée), et `appliquer_mode_recu_aux_lignes` le reçoit en
  paramètre. Le reçu se distingue du convenu par `est_recu(statut)`, non par une variante neuve du verdict
  (`ServiceDocumentsCodes::Servi` vaut pour les deux). Motif : DRY (aucune seconde lecture de `vat_years` dans la même
  transaction), et C-5-15 de 85-5 (« reçu en paramètre, non relu »). Alternative écartée : une variante `ServiEnRecu`
  du verdict — tous les `match` exhaustifs de l'Epic 85 devraient la traiter comme `Servi`, sans gain.
- **C-1a-20** *(remédiation de la revue de code P2, 2026-12-18 ; applique la décision du décideur TVA **C-0-21**)* —
  **L'avoir d'une vente écrite en reçu, non transitionnée, solde le compte différé** : quelle que soit sa date, il
  contre-passe le miroir de la vente en rôles différés, sur ses comptes ; après une transition passée pour la pièce,
  il prend le compte de TVA due ordinaire (C-0-21). Dans 87-1a, aucune transition n'existe : la branche « compte
  ordinaire » est retirée du code (aucun code mort, aucun test qui ne pourrait l'atteindre) et le point d'accroche
  est écrit au doc-comment de `changement_de_mode` (`credit_notes.rs`) pour 87-3a. Le repli d'une telle vente suit
  (C-1a-18) : comptes de la vente tels que lus.
- **C-1a-18** *(étape 0 du 2026-12-17 ; précisé à la remédiation de la passe ciblée P1, même jour)* — **Repli d'un
  avoir : écrit, non refusé**, sans code ; son compte de TVA se fonde sur **l'écriture de vente lue** : les comptes de
  `sale_vat_lines` tels que lus (compte différé d'une vente différée, ordinaire d'une vente ordinaire ou non codée),
  sauf quand la version codée a été transformée (vente codée, date de l'avoir servie, mode changé) — alors le compte de
  la transformation, par la même correspondance (DRY). Le mode de l'avoir n'est défini qu'à une date servie (méthode
  effective) : date non assujettie, TDFN, forfait, vente non codée → aucune transformation, aucune lecture des
  réglages ni des candidats (AC-7 (b), (e)). Motif : signaler, jamais bloquer — le reste revient à zéro sur le compte
  où sa TVA se trouve, et rien n'est compté à tort ; une transformation n'a de sens que là où le mode de l'avoir
  existe. Alternatives écartées : refuser l'avoir (aucune certitude d'erreur ; l'utilisateur ne pourrait plus annuler
  une facture dont un code a été désactivé) ; tenir une date non assujettie pour « convenu » (elle lirait les réglages
  et pourrait refuser un avoir qui se replie de toute façon, contre T-d7 bis).
- **C-1a-19** *(remédiation de la passe ciblée P1, 2026-12-17)* — **Audit : l'objet `journalEntry` ajouté** à
  `credit_note.created` et `supplier_invoice.validated`, plutôt que limiter l'AC-10 à la facture client ; les trois
  audits (`invoice.validated` compris, dont le littéral est retiré) le sérialisent par la fonction **existante**
  `journal_entries::entry_snapshot_json` (`vat` imbriqué sur les lignes codées, forme de `journal_entry.created`,
  `docs/api-external.md:524`) — *précisé à la remédiation de la passe ciblée P2* : aucune sérialisation neuve, une
  seule forme d'une ligne codée dans tout le journal d'audit (DRY). Motif : le fichier d'epic veut « le détail des
  lignes différées » à l'audit de la validation des trois documents ; un `journalEntryId` seul renverrait à une
  écriture qu'une contre-passation ou une dévalidation (suppression) peut faire disparaître. Changement additif de la
  forme des détails (aucune clé retirée ni renommée ; `invoice.validated` gagne `version`, `projectId`, `foreign`,
  `vat`). Alternative écartée : des clés à plat (`vatCodeId`, `vatRole`…) par une fonction neuve — deux formes de la
  même ligne dans le même journal.
- **C-1a-12** — Aucune capture d'écran : la story n'ajoute aucun contrôle visible (87-1b les prend).

### Questions produit

- **Q-1a-1** — **Tranchée (validation P1), reportée au registre en C-0-10** : le formulaire ne sert pas encore une année en reçu
  (`ConsiderationNotServed`, `vat_form.rs:407` dans `motif_d_indisponibilite`, `:398-412`). **87-1a ne la lève pas** : sans
  le transfert des deux côtés (87-2a, 87-2b) le formulaire d'une année en reçu compterait zéro. **La levée est à 87-3a**
  (dernière story serveur avant l'écran, avec la concordance des comptes différés) : elle retire la branche
  `ConsiderationNotServed` de `motif_d_indisponibilite`, adapte les tests qui l'attendent et ajoute le formulaire d'une
  année en reçu aux E2E ; 87-2a et 87-2b prouvent leurs chiffres par le calcul pur `calculer_formulaire`, sans passer par
  la route. T-a5 garde la route inchangée ici. Le registre la porte (C-0-10 : formulaire, concordance, XML
  `formOfReporting = 2` et dépôt servis au reçu par 87-3a) ; la ligne de 87-3a du fichier d'epic la nomme depuis `db59a10e8`
  (constat de la validation P2, levé à la P3).
- **Q-1a-2** — **Tranchée : C-0-22** (le décideur TVA garde la règle : dette et déduction différées ensemble).
  Impôt sur les acquisitions en reçu : différé comme le reste (la créance naît au paiement, art. 48
  LTVA, **non relu dans `droit-tva.md`** ni, à la validation P1, sur le texte officiel — la page n'était pas lisible
  par l'outil —, à confirmer par le décideur TVA) ; tranché ainsi en attendant. **Portée de l'incertitude** : dette et
  déduction sont différées ensemble et s'annulent (partie `VatPayableDeferred` au crédit, partie `VatRecoverableDeferred`
  au débit), donc l'écart ne porte que sur la **période** de l'impôt sur les acquisitions, jamais sur son montant net ;
  si l'article exige la période de la facture, 87-2b ne transfère pas ces deux lignes et AC-6 écrit l'acquisition en
  rôles ordinaires.
- **Q-1a-5** — **Close à l'étape 0 du 2026-12-17** : `crates/kesh-report/src/vat_report.rs` n'existe plus (83-6
  livrée) ; le paragraphe qui suit est l'historique. Le rapport « par taux » (`GET /api/v1/reports/vat`, `vat_report.rs`) lit les factures et non les rôles :
  pour une période d'une année en reçu, sa réconciliation annoncerait `delta` à tort (inventaire des lecteurs).
  **Sans objet** dès que la story **83-6** est livrée : elle retire ce rapport (routes, calcul, rendus, écran ; rupture
  de contrat décidée par le mainteneur le 2026-12-06), et elle se développe avant l'Epic 85, donc avant 87-1a. L'étape
  0 le vérifie ; si le rapport existait encore à la release de l'Epic 87, l'angle mort serait réel : une issue
  s'ouvrirait (« on trace toujours »), sans correctif dans 87-1a (`kesh-report` hors de ses modules).
- **Q-1a-6** — **Tranchée : C-0-23** (2026-12-18) : la TVA d'importation n'est jamais différée ; elle se déduit dans
  la période de la décision de taxation, quel que soit le mode — `differer` l'exempte (AC-6, T-d9, M22). Historique :
  **TVA d'importation en reçu** : la ligne de TVA seule à base déclarée (85-7a) est différée comme tout
  impôt préalable de l'année en reçu (AC-6, T-d9) ; le texte de loi sur le moment de la déduction de l'impôt sur
  l'importation (payé à l'administration, non à un fournisseur) n'est pas relu : à confirmer. Si elle se déduit à la
  décision de taxation quel que soit le mode, la ligne d'importation reste en rôle ordinaire (un cas d'exemption dans
  `differer`).
- **Q-1a-3** — Le code d'une ligne différée ne se corrige pas par le geste « attributs de ligne » (angle mort,
  inventaire n° 8) : dévalider puis revalider la pièce. Une issue s'ouvre au développement (« on trace toujours ») ;
  l'admettre (rôle différé accepté s'il est déjà celui de la ligne) serait une story suivante.
- **Q-1a-4** — Avoir à mode changé sans transition confirmée : Kesh écrit dans le mode de l'avoir sans avertir à la
  validation ; l'écart se lit à la concordance des comptes différés (87-3a). Un avertissement à l'émission de l'avoir
  pourrait venir de 87-3a si le mainteneur le souhaite.

### Garde de release

87-1a seule, sans 87-2a et 87-2b, ne se publie jamais : une pièce en reçu validée y garderait sa TVA sur les comptes
différés **sans que rien ne la transfère à son règlement** (le formulaire ne la compterait jamais). L'epic sort entier
(fichier d'epic) ; la branche d'intégration n'est jamais taguée entre 87-1a et 87-2b. Un règlement ou un solde passé
entre-temps sur une pièce en reçu est un état de développement, sans valeur de test.

## Dev Agent Record

### Agent Model Used

Modèle A (agent de développement, mode non interactif), 2026-12-17/18.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-87/e871a/` : `core-rouge.log` (tests rouges), `clippy*.log`,
`cible1.log`, `cible2.log` (nextest ciblées), `final.log` puis `final2.log` (nextest complètes), `final/`, `final2/`
(front), `e2e-final/`, `e2e-final2/` (E2E partiel), `mut/` (mutations, script `mutations.py`, un journal par mutation).

### Completion Notes List

**Gates réellement exécutés** (tous par les scripts de l'epic, place 1, port 3867) :

- **Tests rouges d'abord** : `leger.sh 1a core-rouge` — `cargo nextest run -p kesh-core -E 'test(s87_1a) |
  test(service_documents_codes_par_statut)'` avant toute ligne de `kesh-core` : **3 exécutés, 0 passé, 3 rouges**
  (T-c5, T-c6, T-c7). Les tests `kesh-db`/`kesh-api` ont été écrits avant le branchement mais n'ont pas tourné
  rouges isolément (le module `vat_received` du dépôt était écrit dans la même étape) ; leur pouvoir de détection est
  établi par les mutations ci-dessous (toutes tuées).
- `cargo fmt --all -- --check` : vert (dernier passage après le commit `a98717f7d`).
- `cargo clippy --workspace --all-targets -- -D warnings` : vert après le correctif du `match` exhaustif de
  `vat_recoding::refus_d_element` (premier passage rouge, E0004) ; relancé au dernier commit (`clippy-final`).
- nextest ciblée `cible1` : 2919 exécutés, 2915 passés, 4 rouges (tests de la story à corriger : tri de T-d3, T-d7
  sur un rôle retiré, deux tests existants qui changeaient de sens — `s8a1_l_avertissement_du_code_d_achat_sur_un_produit`
  et `lecteur_roles_lus_par_une_seule_constante`) ; `cible2` après correction : **1090/1090**.
- nextest complète `final` (commit `19b7bdacb`) : 9344 exécutés, 9343 passés, 1 rouge (`lexique_sondes`, ensemble clos
  des `mod tests` `#[path]` : le module neuf y manquait) ; front `final` : `test:unit` rouge (2, `vat-refusals.test.ts` :
  les deux codes neufs du tableau de la § 10). Corrigés au commit `a98717f7d`.
- **nextest complète `final2`** (commit `a98717f7d`, dernier commit de code) : **9344 exécutés, 9344 passés, 32
  ignorés**.
- **`front.sh 1a final2`** : check, lint-i18n-ownership, test:unit (**533 fichiers, 9529 tests**), build — verts.
  `sitesTotal` de `i18n-keys.test.ts` inchangé (aucune clé frontend).
- **E2E partiel `e2e-final2`** (port 3867) : `credit-notes`, `invoice-vat-codes`, `supplier-invoice-vat-codes`,
  `journal-entry-vat-codes`, `invoices` — **39 passés**. Aucune spec neuve (aucun écran dans la story).

**Mutations jouées** (`mut/mutations.py`, chacune appliquée seule, binaire ciblé, source restaurée) — toutes **tuées** :
M1 (T-c2, T-d1), M2 (T-c3, T-d3), M3 (T-d2), M4 (T-c5), M5 (T-d8), M6 (filtre `active` : vat_received_validation,
T-d4), M6 bis (filtre `currency` : vat_received_validation), M7 (T-d5), M8 (garde `est_recu` retirée de la lecture et
de l'application : T-d6), M9 (T-d14), M10 (T-d8), M11 (T-d14), M12 (T-d14), M14 (T-d8), M15 (T-d7), M16 (T-d7 bis),
M17 (T-d14), M18 (T-c1 ; T-d14 ne la voit pas : en TDFN reçue la génération est non codée et rien n'est différé, la
garde ne change donc rien au bout de la chaîne), M19 (T-d7 bis), M20 (T-d7). Trois premières exécutions (M19, M20, M6)
avaient échoué sur l'outillage (« creating test list failed ») : rejouées, tuées. **M13 non jouée** : la
transformation appliquée après la décision écrirait la même liste (la décision code la liste non transformée, dont les
lignes `tax_deferred` sur le compte différé passent le rang 6, puis la transformation s'appliquerait au résultat) ;
le gel de l'étape 4 ne lit que la date et la présence d'un code (`refuser_si_periode_tva_deposee`), non les comptes —
aucune différence observable par un test ; écrit comme limite.

**Choix du développement** (sans effet sur le produit) :
- Les tests de bout en bout (T-d1 à T-d14, T-a1 à T-a5) sont dans `crates/kesh-api/tests/vat_received_e2e.rs`
  (montage HTTP commun `common::tva`, déjà celui des tests des Epics 83 et 85), le binaire `kesh-db`
  `vat_received_validation.rs` ne portant que la lecture des candidats (AC-3, T-d4, AC-17).
- La facture fournisseur relit la juridiction des codes par `code_lu_de_la_societe` dans
  `appliquer_mode_recu_aux_lignes` (un seul chemin pour les trois documents), au lieu de passer
  `ValidationTvaAchat::codes` (l'AC-4 le laissait au développement).
- `appliquer_mode_recu_aux_lignes` rend les rôles de compte ordinaires quittés et qui ne portent plus de ligne de TVA ;
  l'enveloppe en déduit les rôles désignés à retirer (calculé, jamais supposé).
- Avoir à mode changé : la transformation porte sur les lignes de la **vente** recopiées (indépendante du recoupement
  du miroir), puis le miroir recoupé en reprend comptes et attributs ligne pour ligne ; le repli suit la même
  correspondance (DRY, AC-7 (d), (e)). Elle a lieu juste après les candidats, avant l'exercice (4).
- *(Retiré à la remédiation de la revue P2, C-0-21, C-1a-20 :)* `appliquer_mode_convenu_aux_lignes` portait le sens
  reçu → convenu de l'avoir ; la fonction n'existe plus.

**Écarts à la lettre de la fiche** :
- **T-d7** : « même après que le rôle a été déplacé sur un autre compte … la décision rend `Coder` » n'est pas tenable
  avec AC-2 et l'étape 4 de 85-5 : un compte de la vente qui a **perdu** le rôle `VatPayableDeferred` fait refuser sa
  ligne `tax_deferred` au rang 6, et la décision **replie**, signalé (`code_unusable`, refus
  `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`), sur le même compte — doctrine de 85-5 pour un compte ordinaire retiré de son
  rôle. Testé ainsi (`t_d7_le_role_retire_replie_sur_le_compte_de_la_vente`) ; le cas « rôle multiplié depuis »
  (le compte de la vente le garde, deux autres le prennent) rend bien `Coder`, sans refus d'ambiguïté.
- `frontend/.../vat-refusals.test.ts` touché (liste de garde des codes `VAT_*` de la § 10, aucune clé i18n) : la fiche
  annonçait aucun changement frontend.
- `kesh-db/src/repositories/vat_recoding.rs` touché (bras du `match` exhaustif de `refus_d_element`) et
  `crates/kesh-db/tests/lexique_sondes.rs` (ensemble clos des `mod tests` `#[path]`) : hors du § Périmètre, imposés par
  les gardes.
- T-d12 posé par SQL (écriture différée datée de 2026, convenu) ; T-d10 et le gel de T-d8 par un dépôt T1 posé par le
  dépôt (`vat_returns`), comme dans les tests de 85-5.

**Consigne du décideur TVA (reçue en cours de développement)** : `VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED` et
`VAT_RATE_FROZEN` deviendront des avertissements non bloquants dans un epic de suite. 87-1a **n'ajoute aucun site** qui
lève ces refus ni ne s'appuie sur eux : la validation en rôles différés passe par `journal_entries::create_in_tx`
(gel commun sur `ligne_codee`) et la décision de 85-5 (`juger_gel_version_codee`), sans garde propre. Deux tests
s'appuient sur le refus d'aujourd'hui (`t_d10_…`, et l'étape « gel » de `t_d8_…`) : ils vérifient que la pièce différée
suit la règle commune et changeront avec elle. `docs/api-external.md` écrit « suit la règle commune des écritures
codées (aujourd'hui `409 VAT_PERIOD_FILED`) », juste après le changement.

**Grep du symptôme** (T6, AC-16) — `grep -rn "version ultérieure\|pas encore pris en charge" docs/manual/fr/` :
`plan-comptable.tex:374` réécrit (87-1a) ; `ecritures-comptables.tex:575`, `:650`, `:655` (mode reçu de l'assistant,
compte de TVA différée de l'appariement, recodage) → **87-1b** (chapitre TVA, écrans) et angle mort n° 8 ;
`facturation.tex:247` (prix TTC), `tableau-de-bord.tex:193`, `le-serveur-mcp.tex:94` → hors sujet.
`VAT_ROLE_DEFERRED_NOT_SUPPORTED` : texte réécrit dans `kesh-api/src/errors.rs` (repli et doc-comment), les quatre
`messages.ftl` et `docs/api-external.md` ; les autres « pas encore pris en charge » du catalogue (recodage, appariement,
formulaire `consideration_not_served`) restent à 87-1b et 87-3a.

**Issue à ouvrir (on trace toujours, Q-1a-3)** — texte proposé au coordinateur (aucune commande `gh` jouée) :
« [TVA-7] Le code d'une ligne en rôle différé ne se corrige pas par le geste "attributs de ligne". Depuis la validation
en contre-prestations reçues (Epic 87, 87-1a), les écritures de validation d'une année en reçu portent des lignes
`base_deferred` / `tax_deferred`. Le geste `PATCH /journal-entries/{id}/line-attributes` refuse les rôles différés
(`VAT_ROLE_DEFERRED_NOT_SUPPORTED`) : une erreur de code sur une telle ligne ne se corrige qu'en dévalidant puis
revalidant la pièce. Proposition : admettre un rôle différé s'il est déjà celui de la ligne. Labels : enhancement, P3. »

### File List

Neufs :
- `crates/kesh-core/src/accounting/vat_received.rs`
- `crates/kesh-core/src/accounting/vat_received_tests.rs`
- `crates/kesh-db/src/repositories/vat_received.rs`
- `crates/kesh-db/tests/vat_received_validation.rs`
- `crates/kesh-api/tests/vat_received_e2e.rs`

Modifiés :
- `crates/kesh-core/src/accounting/mod.rs`, `vat_lines.rs`, `vat_lines_documents.rs`, `vat_lines_tests.rs`,
  `vat_lines_documents_tests.rs`
- `crates/kesh-db/src/errors.rs`
- `crates/kesh-db/src/repositories/mod.rs`, `invoices.rs`, `credit_notes.rs`, `supplier_invoices.rs`,
  `sale_documents_vat.rs`, `supplier_documents_vat.rs`, `invoice_settlements.rs`, `company_invoice_settings.rs`,
  `diminutions_tva.rs`, `vat_recoding.rs`
- `crates/kesh-db/tests/sale_vat_lines.rs`, `crates/kesh-db/tests/lexique_sondes.rs`
- `crates/kesh-api/src/errors.rs`, `crates/kesh-api/src/routes/vat_settings.rs`
- `crates/kesh-api/tests/invoice_vat_codes_e2e.rs`, `diminutions_codees_e2e.rs`, `supplier_invoice_vat_codes_e2e.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/src/lib/features/journal-entries/vat-refusals.test.ts`
- `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex`
- `_bmad-output/implementation-artifacts/87-1a-recu-validation-differee-serveur.md`

Aucune migration ; `migrations/`, `test-schema/`, `migrations.sha384` inchangés (vérifié au diff).

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), mode non interactif, à la tête de `epic/tva-7-recu` (`061a2389e`).
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B) : 0 CRITICAL, 0 HIGH, 5 MEDIUM, 8 LOW avant remédiation (rapport
  `87-1a-validate-p1`, hors dépôt). Tous issus de la fiche d'origine, aucun recyclage. MEDIUM remédiés : (1) AC-5 et C-1a-6
  se contredisaient sur `ConfigurationRequired` — l'ordre des refus est écrit (générateur d'abord, compte différé ensuite),
  T-d14, M11 ; (2) AC-7, avoir de mode changé : la « règle de l'Epic 85 pour une ligne de TVA neuve » n'existe pas (85-1
  AC-4 retire la lecture du réglage de l'avoir) — règle écrite (compte des réglages, inverses `role_ordinaire` et
  `role_de_compte_ordinaire`, `ConfigurationRequired`, verrou, `check_written`), fonction unique sur lignes (C-1a-13), T-d8
  étendu, M10 ; (3) Q-1a-1 tranchée, la levée de `ConsiderationNotServed` est à 87-3a, T-a5 ; (4) inventaire des sites :
  la dévalidation fournisseur **supprime** les écritures (`delete_in_tx`, `supplier_invoices.rs:1926`, `:1928`), elle ne les
  contre-passe pas — AC-8, site 4 bis, T-d11 ; (5) lecteurs des comptes de TVA non inventoriés : le rapport `GET
  /reports/vat` annoncerait `delta` en reçu — table des lecteurs, Q-1a-5. LOW remédiés : précédence méthode / reçu et raison
  `received` de `VAT_DOCUMENT_NOT_CODED` (AC-8, T-d14), rang 6 / 6 bis d'une ligne `tax_deferred` étrangère (AC-2),
  numéros de l'Epic 85 périmés (C-1a-10, Dépendances), fonction d'audit des lignes nommée (AC-10), lecture du statut sans
  verrou (C-1a-14), portée de Q-1a-2 et Q-1a-6 (importation), garde de release, emplacement de `GeneratedLines`. Statut laissé
  à `drafted` (MEDIUM présents).
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle A, sur la remédiation de la P1, `c4ee1b8a6`) : 0 CRITICAL,
  0 HIGH, 3 MEDIUM, 8 LOW avant remédiation (rapport `87-1a-validate-p2`, hors dépôt). Les trois MEDIUM viennent de la
  remédiation de la P1 (recyclage). MEDIUM remédiés : (1) avoir à mode changé — le compte des réglages archivé rendait
  `InactiveOrInvalidAccounts` par `check_written` « rejoignant les rôles écrits de l'avoir », alors que l'avoir n'a pas
  de rôles écrits ni d'appel à `check_written` et nomme ses comptes archivés (`CreditNoteAccountsArchived`,
  `credit_notes.rs:619-633`), et le `ConfigurationRequired` n'avait plus de site après 85-1 (AC-3 de 85-1) : refus en
  (3 bis), archivé → `CreditNoteAccountsArchived`, type et imputabilité par `check_written` sur `VatPayable` seul
  (C-1a-15), T-d8 corrigé ; (2) table des lecteurs : la commande ne cherchait que le côté TVA due et manquait
  `vat_tax_account.rs`, `exports/csv_tables.rs`, `supplier_invoices` — commande des deux côtés, lignes ajoutées ;
  (3) « retire la raison `received` en un seul endroit » : l'Epic 85 juge « convenu » à plusieurs sites (85-4a AC-7,
  AC-8, AC-9 ; 85-7a AC-6, AC-7, AC-10 ; 85-5), `VAT_CODE_REQUIRED` cité à AC-6 au lieu d'AC-7 — prédicat unique
  (C-1a-16), recensement à l'étape 0, T-d14 étendu, M12. LOW remédiés : Q-1a-1 renvoie au registre C-0-10 ; Q-1a-5 et
  la ligne du rapport `/reports/vat` sans objet une fois 83-6 livrée (vérifié à l'étape 0) ; T-a5 nomme les vraies
  routes et le test existant ; T-c2 couvre `role_ordinaire` et `role_de_compte_ordinaire` ; T-d14 couvre la facture
  fournisseur ; étape de verrou des candidats différés nommée pour la facture fournisseur et l'avoir (AC-6, AC-7) ;
  listes Markdown réindentées (AC-1, AC-2, AC-5, AC-7) ; tête de l'Epic 85 relue (`2db787e31`, C-1a-10, References).
  Statut laissé à `drafted` (MEDIUM présents).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C, sur la remédiation de la P2, `77168c506`) : 0 CRITICAL,
  0 HIGH, 3 MEDIUM, 3 LOW avant remédiation (rapport `87-1a-validate-p3`, hors dépôt). Les trois MEDIUM viennent de la
  remédiation de la P2 (recyclage). MEDIUM remédiés : (1) « avant tout verrou » (C-1a-15, AC-7) et « aucun verrou pris »
  (T-d8) : l'étape (3) de l'avoir prend déjà `FOR UPDATE` sur la configuration (`credit_notes.rs`, doc-comment des
  étapes) — la règle devient « avant le verrou partagé de (3 ter) », T-d8 ne vise plus « aucun verrou » ; (2) table des
  lecteurs : `routes/company_invoice_settings.rs`, listé par la commande, n'avait pas de ligne — ajoutée ; (3) la
  restriction « n'exige plus de réglage » au seul même mode, écrite comme citation de l'AC-4 de 85-1, n'y figure pas :
  85-1 AC-4 est sans restriction — la fiche écrit l'exception (avoir à mode changé) et la signale à reprendre dans 85-1
  (rapport de la P3, non éditée). LOW remédiés : Q-1a-1 disait que la ligne de 87-3a du fichier d'epic ne nomme pas la
  levée de `ConsiderationNotServed` — elle la nomme depuis `db59a10e8` (constat de la P2 levé) ; chemin de
  `balance_sheet.rs:512` précisé (`kesh-report`). LOW non remédiés, cosmétiques : ordre d'énumération des mutations (M9
  après M12), des tests (T-a4/T-a5, T-d13 après T-d14), C-1a-12 après C-1a-16. Statut laissé à `drafted` (MEDIUM présents).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B, sur la remédiation de la P3, `4d022bedd`) : 0 CRITICAL,
  0 HIGH, 1 MEDIUM, 2 LOW avant remédiation (rapport `87-1a-validate-p4`, hors dépôt). Le MEDIUM vient de la remédiation de
  la P3 (recyclage). MEDIUM remédié : l'exception de l'avoir à mode changé était écrite « à porter dans 85-1 AC-4, signalé au
  rapport de la validation P3 » — demande inutile à 85-1 (une vente en rôles différés n'existe qu'à partir de 87-1a ; 85-1
  vaut tel quel à sa livraison, C-1a-10 le dit déjà) et renvoi d'une fiche à un rapport hors dépôt : 87-1a rétablit elle-même
  la lecture du réglage pour ce seul cas, et nomme les doc-comments de 85-1 (AC-5) qu'elle ré-écrit (« sauf à mode changé »,
  sonde `#525` / « angle mort tracé » non réintroduite). LOW remédiés : le pas où l'avoir lit le mode de son année n'était pas
  écrit alors que le refus de (3 bis) en dépend — sans verrou en (2 bis), avec les taux (AC-7, C-1a-14) ; T-d8 « aucun compte
  verrouillé en (3 ter) » n'était pas observable — « refus rendu avant (3 ter) : rien écrit, aucun numéro d'avoir consommé ».
  Statut laissé à `drafted` (MEDIUM présent).
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle A, sur la remédiation de la P4, `7075ddbd4`) : 0 CRITICAL,
  0 HIGH, 1 MEDIUM, 1 LOW avant remédiation (rapport `87-1a-validate-p5`, hors dépôt). Le MEDIUM vient de la remédiation de
  la P4 (recyclage). MEDIUM remédié : la clause des doc-comments de 85-1 AC-5 visait « les doc-comments que 85-1 a
  réécrits », ce qui embrassait ceux du solde du reste (où « sauf à mode changé » serait faux) et la plage
  `company_invoice_settings.rs:1194-1204`, qui comprend la puce du solde ; elle omettait `credit_notes.rs:350-362` et
  `:510-517`, et « jamais `postable` » (`company_invoice_settings.rs:1198`), que le nouvel appel à `check_written` rend faux ;
  la citation « plus aucun angle mort tracé », lue comme texte de doc-comment, invitait à réintroduire les mots que la sonde
  de 85-1 AC-5 interdit. Liste fermée des sites de l'avoir écrite, ceux du solde déclarés inchangés. LOW remédié : la lecture
  du mode de l'avoir en (2 bis) n'était écrite que dans la branche « vente en reçu, avoir en convenu » ; elle passe en tête
  d'AC-7 (tous les cas) avec la ligne neuve du doc-comment de l'ordre des verrous. Statut laissé à `drafted` (MEDIUM présent).
- 2026-12-10 — **Validation P6** (passe ciblée (P6), modèle C, sur la remédiation de la P5, `179859822`) : 0 CRITICAL,
  0 HIGH, 2 MEDIUM, 1 LOW avant remédiation (rapport `87-1a-validate-p6`, hors dépôt). Le MEDIUM n° 2 vient de la
  remédiation de la P5 (recyclage), le n° 1 de la fiche d'origine (reprise de 87-2a, C-2a-10). MEDIUM remédiés : (1) le
  calcul du transfert était dit logé dans `vat_received` (AC-1, Dépendances « 87-2a », C-1a-1, qui le disait partagé
  « avec 87-2a » et citait C-0-5) — la fiche 87-2a (C-2a-10, AC-1) le loge dans le module distinct `vat_transfert` ;
  réalignement de ces trois sites et de T0 ; (2) la liste fermée des sites de l'avoir (AC-7) omettait l'en-tête de
  `credit_notes.rs` aux lignes `:12-13` (« TVA due non configurés dans les réglages »), que l'exception « sauf à mode
  changé » rend fausse hors mode changé ; `:12-14` est désormais visé, pour la seule clause « TVA due ». LOW remédié :
  taux écrits « 8,1 % » et « 8,20 » en français (T-c6), décision du mainteneur du 2026-12-10 (C-0-15). Décision d'interface
  (C-0-16) : sans objet, la fiche ne décrit aucun écran ni formulaire (C-1a-12). Statut laissé à `drafted` (deux MEDIUM
  avant remédiation : une passe de plus requise).
- 2026-12-10 — **Validation P7** (passe ciblée (P7), modèle B, sur la remédiation de la P6, `a5ab6cdf0`) : 0 CRITICAL,
  0 HIGH, 0 MEDIUM, 1 LOW avant remédiation (rapport `87-1a-validate-p7`, hors dépôt). Relus au code et aux fiches liées :
  `vat_transfert` (AC-1, T0, Dépendances, C-1a-1 alignés sur C-2a-10 de 87-2a et sur le fichier d'epic), en-tête de
  `credit_notes.rs:12-14` (clause « TVA due non configurés » vraie aujourd'hui, fausse hors mode changé après 85-1), taux
  « 8,1 % » (aucune copie restante). LOW remédié : AC-7 disait que 85-1 AC-5 réécrit les doc-comments de l'avoir, or
  85-1 AC-5 ne vise que `:14` ; la réécriture de `:12-13` est précisée (à la charge de 87-1a si 85-1 ne l'a pas faite).
  Statut passé à `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-17 — **Étape 0 du développement : réalignement sur les Epics 104 et 85** (reprises `8fc4dc290`, `a3e000764`,
  tête `ca6d3c0db`), sur le rapport de relecture de l'étape 0 (hors dépôt) ; chaque point vérifié au code avant d'être
  appliqué, lignes citées dans la fiche. **Appliqués** : (H1) l'avoir codé est le miroir de 85-5
  (`miroir_de_la_vente`, `credit_notes.rs:374`) décidé par `decider_codage_diminution` en (6 quater) (`:939-960`) —
  AC-7 réécrit : `TaxDeferred` ajouté à `SALE_VAT_LINE_ROLES` (`invoice_settlements.rs:899`), statut de l'avoir lu une
  fois en (2 bis) et passé à la décision (C-1a-17), liste du miroir transformée **avant** la décision en mode changé,
  repli d'une vente différée tranché (écrit, sans code, sur les comptes de la version codée de son mode : C-1a-18,
  T-d7 bis, M15, M16) ; (M1) place de « (2 différé) » après (2 sexies) côté client et (2 quater) côté fournisseur,
  avant l'exercice, et ordre complet des refus (`VAT_CODE_REQUIRED`, (2 sexies) / (2 quater), exercice,
  `ConfigurationRequired` de `refus_d_achat` à l'étape (5) côté fournisseur, puis compte différé) — AC-5, AC-6, T-d14,
  M17 ; C-1a-6 réécrit (le **rôle** du compte ordinaire reste jugé à la validation) ; (M2) raison `received` :
  décision de l'epic appliquée — variante gardée, effective en reçu → `Servi`, forme du prédicat après 87-1a et après
  86-4a écrite (AC-8, C-1a-16, T-c7), TDFN en reçu hors epic (petit epic des transitions de méthode) : la phrase « les
  bases TDFN passent en `base_deferred` une fois l'Epic 86 livré » est retirée ; (M3) générateurs nommés
  (`generate_coded_invoice_journal_lines`, `assembler_ecriture_achat`, `generated_purchase_lines` → `(GeneratedLines,
  Decimal)`) — Contexte, AC-4, Dev Notes ; (M4) avoir reçu → convenu : contrôle de **rôle** du compte des réglages par
  `controler_le_role_de_la_tva_due` en (3 bis), sinon repli silencieux `code_unusable` (AC-7 (d), C-1a-15, T-d8, M14) ;
  (L1) lignes recitées à la tête `ca6d3c0db` ; (L2) `vat_report.rs` supprimé : Q-1a-5 close, ligne de la table des
  lecteurs ; (L3) lecteurs neufs (`sale_documents_vat`, `supplier_documents_vat`, `diminutions_tva`) et écritures de
  l'Epic 104 ajoutés à la table des lecteurs ; (L4) table des codes `api-external.md:3772`, raison `received` aux
  `:913`, `:1245`, `:1292` (texte réécrit, valeur gardée), en-tête de `credit_notes.rs` déjà réécrit par 85-1 (branche
  conditionnelle réglée, l'exception du mode changé s'y ajoute) ; (L5) `vat_lines::code_lu_de_la_societe` réemployé,
  AC-10 confirmé (`invoices.rs:3174-3179`). Reprise croisée « messages des deux refus localisés par le serveur »
  appliquée aux Dépendances (87-1b). **Écartés** : aucun. **Choix neufs** : C-1a-17 (statut lu une fois et passé),
  C-1a-18 (repli d'une vente différée écrit, non refusé). Recensement des sites du prédicat refait au code (§ Contexte) :
  `controler_validation` ×2, choix du générateur, (2 sexies), `forme_ecriture_achat`, `etape_service`, `etape_origine`.
  Statut inchangé : `ready-for-dev`.
- 2026-12-17 — **Étape 0 : remédiation de la passe ciblée P1** (rapport `87-1a-etape0-ciblee-p1`, hors dépôt : 0
  CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW), chaque point vérifié au code de la tête du worktree avant d'être appliqué.
  **Appliqués** : (M-1) `est_recu` porte la méthode — vrai seulement en méthode effective et reçu
  (`service_documents_codes`, `vat_lines_documents.rs:203-216`, range TDFN et forfait en reçu hors de `Servi`) ;
  invariant `est_recu ⇒ Servi` ; AC-1, AC-4 (rien lu, `generated.roles` intact hors `est_recu`), AC-5, AC-6, AC-7
  (mode de l'avoir), AC-8 (précédence portée par la garde) ; T-c1 étendu (TDFN, forfait en reçu, invariant), T-d14
  étendu au fournisseur et à l'avoir en TDFN et forfait reçus (sonde : deux comptes différés, compte des réglages non
  imputable), M18 ; (M-2) compte du repli de l'avoir fondé sur l'écriture de vente lue (`generate_credit_note_journal_lines`
  sur `sale_vat_lines`, `credit_notes.rs:270`, `:960-1000`), transformé seulement si la version codée l'a été ; le mode
  de l'avoir n'est défini qu'à une date servie — date non assujettie, TDFN, forfait, vente non codée (`miroir` `None`,
  `:715` ; `origin_not_coded`, `diminutions_tva.rs:148-157`) : aucune transformation, aucune lecture des réglages ni
  des candidats ; AC-7 (b), (d), (e), C-1a-18 précisé, T-d7 bis aligné (date non assujettie : compte différé de la vente,
  comme il le disait ; cas TDFN et `origin_not_coded` ajoutés), M19 ; la transformation de (d) se fait avant l'appel,
  la fermeture synchrone `version_codee` ne fait que la rendre ; (M-3) audit : option « ajout » retenue (C-1a-19) —
  `journalEntry` (seul `invoice.validated` le porte, `invoices.rs:3166-3180` ; `credit_notes.rs:1160-1163` et
  `supplier_invoices.rs:2864-2867` n'ont que `journalEntryId`) ajouté aux deux autres audits par une fonction unique,
  lignes à attributs TVA ; AC-10, AC-15, Dev Notes, T-d13 précisé, T-d13 bis et ter, M20 ; (L-1) lignes du Contexte
  recitées (`kesh-api/src/errors.rs:1292-1294`, réponse `:6132` ; `messages.ftl:5140` ; `parse_vat_line` `:1025`,
  appels `:950`, `:2122` ; `vat_form.rs:992`, `:1237`, `:1564`) et inventaire n° 8 — l'entrée précédente annonçait ces
  lignes recitées, à tort pour celles-là ; (L-2) `CandidatsDifferes` défini (un champ `Option<Vec<i64>>` par rôle,
  rôle non lu → `DbError::Invariant`) ; (L-3) rôle des comptes lu par `accounts::roles_types_by_ids(…,
  Lecture::Verrouillante)` sous le verrou partagé déjà pris ((2 bis', suite), (2, désignés), (3 ter)) ; (L-4)
  `sale_vat_lines.rs:339` et le type `[VatLineRole; 1]`, doc-comment `invoice_settlements.rs:892-898` nommés (AC-7
  (a)) ; (L-5) tests existants nommés (T-c7 : `etapes_2_et_3_lisent_le_verdict` change d'attendu,
  `etape_1_vente_non_codee_signalee_seulement_en_effective` garde le sien — la lentille les disait tous deux changer de
  sens, le second ne change que de commentaire, `diminutions_tva.rs:465-490` lu) ; (L-6) AC-8 : `MethodNotServed`
  aujourd'hui (`vat_form.rs:404`), `ConsiderationNotServed` après l'Epic 86. **Écartés** : aucun. **Choix neuf** :
  C-1a-19 ; C-1a-18 précisé. Statut inchangé : `ready-for-dev`.
- **2026-12-17 — Étape 0 : remédiation de la passe ciblée P2** (rapport `87-1a-etape0-ciblee-p2.md` : 0 CRITICAL,
  0 HIGH, 1 MEDIUM, 3 LOW). **Appliqués** : (M-1) l'audit réemploie la sérialisation existante
  `journal_entries::entry_snapshot_json`/`line_snapshot_json` (`journal_entries.rs:1739-1790` lu : `vat` imbriqué
  `{ codeId, role, group, baseAmount? }` sur les lignes codées seulement ; forme documentée `docs/api-external.md:524`)
  pour les trois audits ; `journal_entry_audit_json` et les clés à plat retirés. `invoice.validated` a aujourd'hui une
  **autre** forme (littéral `invoices.rs:3168-3179` : en-tête sans `version`, lignes à `accountId`, `lineOrder`,
  `debit`, `credit` seulement) : alignée, changement **additif** du contrat d'audit (`version`, `projectId`, `foreign`,
  `vat`) déclaré à AC-10, AC-15 et aux Notes de version ; aucun lecteur de `journalEntry` dans `crates/*/tests`, les
  sources ni le frontend (grep). AC-10, AC-15, T-d13 (`journalEntry.lines[i].vat.role`, absence de `vat` sur la créance,
  égalité avec `entry_snapshot_json`), T-d13 bis et ter, C-1a-19 (précisé, alternative écartée), Dev Notes (état du
  code, Dépendances) ; M20 inchangée. (L-1) `est_recu` = `service_documents_codes(s) == Servi` et reçu : la méthode
  n'est plus jugée hors du prédicat (`vat_lines_documents.rs:196-203` lu, « dans cette seule fonction ») ; invariant
  vrai par construction, comportement identique. (L-2) AC-7 (d) : miroir en erreur — transformation sur le seul `Ok`,
  `Err` paresseux (`credit_notes.rs:705-720` lu) ; lectures et refus de (d) indépendants du recoupement. (L-3) écart
  de méthode de la remédiation précédente (script) : rien à corriger dans la fiche, n'appelle rien. **Écartés** :
  aucun. Grep du symptôme (`journal_entry_audit_json`, `vatRole`, `vatCodeId`, `reglage.method`) : plus de site hors
  de l'alternative écartée de C-1a-19 et des entrées passées du Change Log ; fiches voisines 87-* : aucun site d'audit
  `journalEntry`. Statut inchangé : `ready-for-dev`.
- **2026-12-17 — Étape 0 du développement : LOW des passes ciblées** (rapports `87-1a-etape0-ciblee-p3.md` et `-p2.md`,
  hors dépôt). (L-1 de P3) T-d13 : « égal, à l'octet, à `entry_snapshot_json` » n'est pas écrivable depuis un binaire
  d'intégration (`journal_entries.rs:1739`, `pub(crate) fn entry_snapshot_json`, lu) — réécrit « égal aux `details` de
  l'audit `journal_entry.created` de la même écriture, hors `vatWarnings` » (`journal_entries.rs:1092-1093` lu :
  `let mut snapshot = entry_snapshot_json(&entry, &lines); with_vat_warnings(&mut snapshot, &vat_warnings);`). (L-2 de
  P3) l'invariant de T-c1 est tautologique : gardé pour sa seule valeur de documentation, la garde réelle étant les cas
  nominaux TDFN/forfait reçus et M18 (`vat_lines_documents.rs:202-216` lu). LOW de P2 : L-1 et L-2 appliqués à la
  remédiation P2 (`68d5c57ff`), L-3 sans objet — rien de restant. Recensement des sites du prédicat refait
  (`grep -rn "service_documents_codes\|ServiceDocumentsCodes\|RaisonNonServi" crates/`) : `sale_documents_vat.rs`
  (`controler_validation`, avertissement), `supplier_documents_vat.rs` (`controler_validation`, `ValidationTvaAchat`),
  `diminutions_tva.rs` (`etape_origine`, `etape_service`, `avertissement_annee_non_servie`), `invoices.rs` ((2 sexies),
  choix du générateur), `supplier_invoices.rs:4258` (test), `purchase.rs` (`forme_ecriture_achat`), tests
  `achat_vecteurs.rs`, `vat_lines_documents_tests.rs`, `supplier_invoice_vat_codes_e2e.rs:2494-2496` (garde lexicale) —
  aucun ne change de code, tous lisent le verdict par `match` exhaustif. Gels (§ Inventaire) : `reverse_owned_in_tx`
  (`journal_entries.rs:4119`) appelle `reverse_in_tx_inner` (`:4700`), qui écrit par `create_in_tx_inner` (`:4997`,
  gels communs) — inchangé, aucun non résolu.
- **2026-12-18 — Développement** (modèle A) : AC-1 à AC-17 implémentés, tests d'abord (rouges `kesh-core` 3/3 avant le
  code), mutations M1 à M20 tuées sauf M13 (non jouée, sans différence observable : Dev Agent Record), gates verts au
  dernier commit de code `a98717f7d` (nextest 9344/9344, front 9529, E2E partiel 39). Écarts : T-d7 (rôle retiré →
  repli signalé, non `Coder`), `vat-refusals.test.ts`, `vat_recoding.rs`, `lexique_sondes.rs`. Consigne du décideur TVA
  sur les gels (avertissements à venir) appliquée : aucun site neuf, doc écrite pour le rester juste. Statut : `review`.

- **2026-12-18 — Remédiation de la revue de code P1** (rapport `87-1a-review-p1.md`, hors dépôt : 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 5 LOW). (M1) reclassé hors périmètre par le coordinateur : reprise vers 87-3a écrite aux Dev Notes (avoir
  en convenu d'une vente en reçu, transition art. 106, ventes créditées). (L1) AC-4 amendé : la fonction rend
  `Result<Vec<AccountRole>, DbError>`. (L2) `CandidatsDifferes::lire_in_tx` lit les rôles demandés en **une** requête
  `role IN (…) … ORDER BY id LOCK IN SHARE MODE` (chaîne unique `CANDIDATS_SQL`, partagée avec la lecture de l'écran) :
  ordre de verrou unique par identifiant, comme `lock_designated_accounts_in_tx` ; les verrous des candidats restent
  partagés et pris à « (2 différé) », après les comptes désignés et avant l'exercice — même place que pour les autres
  chemins. (L3) commentaires dans `t_d10_…` et l'étape « gel » de `t_d8_…`. (L4, L5) notés par le coordinateur. Commit
  de code `9d7f0c3de`. Gates : fmt vert, clippy `-D warnings` vert, nextest ciblée (`vat_received_validation`,
  `vat_received_e2e`, lib `kesh-db`) 597/597 (sur dev4 : le script de place prend la première place libre), nextest
  complète 9344/9344 (32 ignorés, dev2). Statut inchangé : `review`.
- **2026-12-18 — Remédiation de la revue de code P2 ciblée** (rapport `87-1a-review-p2.md`, hors dépôt : 0 CRITICAL,
  0 HIGH, 1 MEDIUM, 2 LOW) **et décisions du décideur TVA C-0-21, C-0-22, C-0-23**. (P2-M1) défaut comptable réel —
  l'avoir en convenu d'une vente écrite en reçu déclarait une diminution sur la TVA due ordinaire alors que la TVA de la
  vente, restée sur le compte différé, n'avait jamais été déclarée (TVA perdue) ; **C-0-21** : tant que la vente n'a
  pas été transitionnée, l'avoir la contre-passe en rôles différés sur ses comptes, quelle que soit sa date ; choix
  **C-1a-20** (branche « reçu → convenu » retirée du code, point d'accroche pour 87-3a au doc-comment de
  `changement_de_mode`) ; AC-7 (d), C-1a-15, T-d8, M21, Notes de version, note des Dev Notes réécrites ;
  `docs/api-external.md` aligné (le manuel ne décrit pas ce cas). (P2-L1) doc-comment de
  `deferred_account_candidates_in_tx`. (P2-L2) `debug_assert!` sur une liste de rôles non vide. **C-0-23** (Q-1a-6
  tranchée) : la TVA d'importation (ligne de TVA à base déclarée) n'est jamais différée — `differer` l'exempte ; AC-6,
  T-c4, T-d9, M22, `docs/api-external.md`. **C-0-22** (Q-1a-2 tranchée) : acquisitions différées, inchangé. Commits
  de code `7413ad9dc` (P2) et `b8b8a6dcc` (C-0-23). Gates : fmt vert ; clippy `-D warnings` vert (deux passages) ;
  nextest ciblées 85/85 (avoirs, dev4) et 1110/1110 (kesh-core, `vat_received_e2e`, `supplier_invoice_vat_codes_e2e`,
  dev4) ; mutations M5, M21, M22 tuées ; **nextest complète 9344/9344, 32 ignorés** (dev2, commit `b8b8a6dcc`) ; E2E
  partiel (`credit-notes`, `credit-note-unknown-outcome`, `supplier-invoice-vat-codes`, `invoice-vat-codes`) : 16
  passés, 1 ignoré. Statut inchangé : `review`.
- **2026-12-18 — Passe ciblée P3 et clôture de la boucle de revue de code** (rapport `87-1a-review-p3.md`, hors dépôt :
  0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW). LOW corrigés **sans changement de comportement** (fiche, doc-comments,
  `docs/api-external.md`) : (P3-L1) traces de l'ancien comportement — entrée `appliquer_mode_convenu_aux_lignes` du
  Dev Agent Record datée « retirée à la P2 », chapeau de l'AC-7 (d) aligné sur C-0-21, T-d8 réécrit (la mémoire du cas
  transitionné balisée « pour 87-3a seulement ») ; (P3-L2) l'exemption de `differer` couvre toute ligne de TVA seule à
  base déclarée (forme de l'importation, admise sous tout code `purchase` suisse), écrit au doc-comment, à l'AC-6 et à
  `docs/api-external.md`, angle mort assumé avec C-0-23 ; (P3-L3) doc-comment de `role_ordinaire` : gardée pour la
  branche d'après la transition (87-3a). Gates : `cargo fmt --check` vert, clippy `-D warnings` vert ; nextest complète
  (9344/9344) et E2E partiel (16 passés) du commit `b8b8a6dcc` restent valables (aucun code exécutable changé).
  **Synthèse de la boucle de revue de code** : P1 (passe complète, modèle B) 0/0/1/5 → P2 (passe ciblée, modèle A)
  0/0/1/2 → P3 (passe ciblée, modèle B) 0/0/0/3 ; le MEDIUM de P1 (avoir à mode changé) reclassé vers 87-3a, puis
  requalifié en défaut comptable à la P2 et corrigé ici par la décision du décideur TVA C-0-21 ; décisions C-0-22
  (acquisitions) et C-0-23 (importation) appliquées à la remédiation P2 ; boucle close sur une passe sans finding
  au-dessus de LOW. Statut : `done`.
