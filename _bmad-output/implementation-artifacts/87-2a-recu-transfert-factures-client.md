# Story 87-2a : Reçu — transfert au règlement des factures client

Status: done

Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7, story 7.2 de la conception, côté client ; le côté
fournisseur est 87-2b, qui réemploie le module de calcul de cette fiche, C-0-5). Aucune issue. **Aucune migration.**
Dépend de 87-1a (pièces écrites en rôles différés) et de l'Epic 85 (85-1, 85-4a, 85-5 : voir § Dépendances ; la
ventilation des soldes par code est **85-5**). **Réalignée à l'étape 0 du développement (2026-12-17)** sur le code des
Epics 104 et 85 repris dans la branche (fusions `8fc4dc290`, `a3e000764`, tête `ca6d3c0db`) : lignes citées à cette
tête (Change Log).

## Story

En tant que **comptable d'une société qui décompte selon les contre-prestations reçues**,
je veux **que chaque encaissement d'une facture écrite en rôles différés transfère, dans son écriture même, la part
de TVA de chaque code du compte différé vers le compte de TVA due, au prorata du montant réglé, et que le dernier
règlement solde exactement le différé de la facture**,
afin que **le décompte de la période de l'encaissement compte la TVA née du paiement (art. 39 al. 2 LTVA), tirée du
seul grand livre, quel que soit le chemin par lequel la facture est réglée, soldée ou dé-réglée**.

## Contexte

### Ce que dit la source (recopié ; la fiche fait foi)

- Conception § 1.5 : « à chaque règlement, Kesh écrit, dans l'écriture même du règlement, un transfert du compte
  différé vers le compte de TVA, par code, **au prorata** du montant réglé. Ces lignes sont en rôle `tax`, avec
  `vat_base_amount`, et c'est elles que le formulaire compte. La même règle vaut pour les soldes (escompte, perte) et
  pour les factures fournisseur » ; « une écriture de caisse ou de banque (vente au comptant, import de prestataire)
  est datée du paiement : elle reste en rôles ordinaires » (hors de cette story : elle ne passe par aucun règlement de
  facture).
- Conception § 11, risque 6 : « les comptes différés et le prorata à chaque règlement touchent les chemins de
  règlement, de solde, de lot de paiement et d'annulation de rapprochement. L'arrondi du prorata se règle au dernier
  règlement : le solde du compte différé de la facture revient à zéro. »
- Droit (`droit-tva.md` § 2) : en reçu, « la TVA naît du règlement. Il faut donc **ventiler chaque encaissement par
  code TVA** ».
- Registre de l'epic : C-0-4 (code sans impôt : reclassement de la base réglée `base_deferred` → `base`, même compte,
  même code), C-0-5 (un seul module pur de `kesh-core`), C-0-6 (pas de transfert pour une pièce écrite en convenu).

### Ce qu'est le code aujourd'hui (lu au worktree, `061a2389e` ; lignes relues à la tête `ca6d3c0db` le 2026-12-17)

**Les créateurs de règlement client — ensemble clos, tenu par un test lexical.** `crates/kesh-db/tests/
letterings_lexical.rs:361` (`invoice_settlement_writers_stay_in_their_module_and_sync`) impose que tout `INSERT` et
`DELETE` de `invoice_settlements` vive dans `invoice_settlements.rs` / `invoice_settlements_write.rs` (un `INSERT`,
`invoice_settlements.rs:646` ; deux `DELETE`, `invoice_settlements_write.rs:1443` et `:1618`), et nomme les **quatre**
fonctions qui appellent `invoice_settlements::create_in_tx(` (`:404-413`) :

| # | Fonction | Lignes de l'écriture | Création de l'écriture | Ligne `invoice_settlements` |
|---|---|---|---|---|
| S1 | `invoice_settlements_write::settle_invoice` (`:122` ; encaissement manuel, virement ou compte interne) | `invoice_settlements::settlement_journal_lines` (`invoice_settlements.rs:329`), appelée `invoice_settlements_write.rs:435` | `:424` | `:451` |
| S2 | `invoice_settlements_write::write_off_invoice` (`:624` ; solde du reste : escompte, frais, perte, arrondi) | `invoice_settlements::write_off_journal_lines` (`invoice_settlements.rs:429`, paramètre `bases` de 85-5), appelée `:952` ; parts de TVA `write_off_vat_shares` (`kesh-core/src/accounting/vat.rs:303`) et `parts_sans_tva` (`:245`), `VentilationDuSolde` (`:736-822`), décision (6 bis) `:946-1010` | `:1018` | `:1041` |
| S3 | `routes/reconciliation.rs::accept_one_invoice` (`:3069` ; rapprochement d'une transaction et d'une facture) | `settlement_journal_lines`, `reconciliation.rs:3551` | `:3590` | `:3618` |
| S4 | `grouped_settlements::settle_client_inner` (règlement groupé, `grouped_settlements.rs:626`) | construites sur place, `:817-868` (banque, une créance par facture, frais, arrondi, écart) | `create_group_entry`, `:869` | `:904` (une par facture) |

Le seul autre `INSERT INTO invoice_settlements` du dépôt est dans un `mod tests` (`invoices.rs:5568` ; `DELETE` de test
`:5606`).

**Les annulations — toutes par contre-passation.** `cancel_settlement_in_tx` (`invoice_settlements_write.rs:1494`,
contre-passation `reverse_owned_in_tx`, autorité `ClientSettlement`) sert la route d'annulation d'un règlement ou d'un
solde (handler d'annulation de `routes/invoices.rs`, appel `invoice_settlements_write::cancel_settlement` `:2022`) et
le dé-rapprochement d'une facture seule (`reconciliation_cancel::cancel_in_tx`, `reconciliation_cancel.rs:1009`,
appel `cancel_settlement_in_tx` `:1244`) ; `grouped_settlements::cancel_in_tx` (`grouped_settlements.rs:1938`, appelé
`reconciliation_cancel.rs:1035`) défait un groupe entier. La contre-passation (`journal_entries::reverse_owned_in_tx`,
`journal_entries.rs:4119`, sur `reverse_in_tx_inner` `:4700`) **recopie les attributs TVA** de chaque ligne (lecture
`vat_code_id, vat_role, vat_group, vat_base_amount` `:4817`, recopie `:4862-4885`) et n'est pas contrôlée (C-4-10,
`controle_tva_requis`, `kesh-core/src/accounting/vat_lines.rs:516`).

**Ce que le grand livre sait déjà faire.**
- Rôles `base_deferred`, `tax_deferred` déclarés (`vat_lines.rs:52-81`) ; `vat_base_amount` admis sur `tax` **et**
  `tax_deferred` (`chk_jel_vat_base_amount`, `test-schema/0001_schema_squash.sql:1012`).
- **Rang 6 aujourd'hui** (`vat_lines.rs:~623-653`) : une ligne `tax`/`tax_deferred` d'un code `CH` n'est admise que
  sur `VatPayable`/`VatRecoverable` — « les comptes différés restant à TVA-7 ». **87-1a** l'élargit (`tax_deferred`
  sur `VatPayableDeferred`/`VatRecoverableDeferred`, `tax` hors comptes différés) ; cette fiche en dépend.
- Le formulaire ignore tout rôle différé (`vat_form.rs:992`, `:1237`, `:1564`) et compte une ligne `tax` à base
  déclarée, signée par son côté (C-1-6 de l'Epic 83 ; ligne à recontrôler à l'étape 0 du développement) : crédit → 200 et 3xx positifs.
- Les gels de la création d'écriture : une écriture **codée** datée d'une période de TVA déposée est refusée `409
  VAT_PERIOD_FILED` dans `journal_entries::create_in_tx` (étape 1-tva, `journal_entries.rs:~870-896`) ; le
  rapprochement le rend en `failed[]` (`routes/reconciliation.rs:709-722`), le groupe aussi
  (`grouped_settlements.rs:1353`, `routes/reconciliation_group.rs:541`).
- **Propriété des écritures** (`journal_entries::document_owners`, `:3728`) : l'écriture d'un règlement est possédée
  (`DocumentKind::Settlement`, ou `BankTransaction` si rapprochée) — ni `PUT`, ni suppression, ni lettrage manuel (R5),
  ni contre-passation hors des chemins d'annulation ; **ses attributs de TVA se recodent** (geste « attributs de
  ligne », `line_attributes.rs:35-40`, Epic 82).
- **Prorata existant (DRY)** : la fonction privée `au_prorata(x, total_ttc, amount)` (`vat.rs:202-208`,
  `amount × x / total_ttc` arrondi au centime par `Money::round_to_centimes`), appelée par `write_off_vat_shares`
  (`vat.rs:303-330`, forme 85-5, par taux ou par code) et `une_base_non_nulle` (`:223`). Le module neuf la réemploie,
  promue `pub` (C-2a-6). ⚠️ `parts_sans_tva` (`vat.rs:245-288`, 85-5) **n'est pas** un prorata arrondi part par part :
  elle somme des parts exactes, arrondit leur total puis répartit au plus fort reste
  (`pied::repartir_au_plus_fort_reste` ; son doc-comment, revue P2 M-1 de 85-5, l'impose pour ne pas dépasser le débit
  de la nature) — elle ne change pas.
- **Lecteurs positionnels des écritures de règlement** : `grouped_settlements::difference_account_of`
  (`grouped_settlements.rs:1561-1615`) lit le compte d'écart **par sa place** (banque, créances, frais, arrondi,
  écart) ; l'attribution ligne → facture d'un groupe se fait par la position (`:886-899`). Toute ligne ajoutée vient
  **après** les lignes existantes (AC-9).

## Acceptance Criteria

### A. Le calcul pur (`kesh-core`, un seul module)

1. **AC-1 — Module `crates/kesh-core/src/accounting/vat_transfert.rs`** (tests dans `vat_transfert_tests.rs`, patron
   `vat_recoding_tests.rs`), sans I/O, réemployé par tous les chemins de règlement client (cette fiche), fournisseur
   (87-2b), et par la transition et la concordance (87-3a). Types (noms définitifs fixés par le développement, écrits
   au Change Log s'ils changent) :
   - `Cote { Vente, Achat }` — le sens des soldes : en vente, un reste différé est **créditeur** ; en achat,
     **débiteur**. Tous les montants du module sont exprimés **positifs dans le sens du côté**.
   - `ResteImpose { code_id, compte_differe_id, impot: Decimal, base: Decimal }` — pour un code qui porte de l'impôt
     différé dans la pièce : impôt restant sur le compte différé, base restante.
   - `ResteSansImpot { code_id, compte_id, base: Decimal }` — pour un code sans ligne `tax_deferred` dans la pièce
     (exonéré, exclu, hors champ, taux nul) : base `base_deferred` restante, par compte de base (C-0-4). *(La TDFN en
     reçu n'en est pas : hors epic, décision du 2026-12-17 — ses pièces restent non codées, sans ligne différée, donc à
     restes vides, 87-1a AC-8.)*
   - `Issue { Encaissee, Eteinte }` — `Encaissee` : la part devient de la TVA née (transfert vers le compte de TVA) ;
     `Eteinte` : la part ne naîtra jamais (escompte, perte sur débiteur : le différé s'éteint, rien n'est déclaré).
   - `EntreeTransfert { cote, imposes: Vec<ResteImpose>, sans_impot: Vec<ResteSansImpot>, regle: Decimal, du_avant:
     Decimal, issue }`, `Transfert { issue: Issue, parts_imposees: Vec<PartImposee>, parts_sans_impot: Vec<PartSansImpot> }` (`issue` recopiée de l'entrée : `lignes_de_transfert`, AC-8, n'a pas d'autre moyen de distinguer une part `Encaissee` d'une part `Eteinte`),
     `PartImposee { code_id, compte_differe_id, impot, base }`, `PartSansImpot { code_id, compte_id, base }`.
   - `fn calculer_transfert(e: &EntreeTransfert) -> Result<Transfert, IncoherenceDiffere>`.
   Le module s'appelle **`vat_transfert`**, distinct du module `vat_received` de 87-1a (mode de l'année, rôles
   différés, choix du compte différé) : voir C-2a-10. Les fiches 87-2b et 87-3a suivent ce nom.
2. **AC-2 — Le prorata, sur le reste.** `dernier = (regle == du_avant)`. Pour chaque grandeur `R` (impôt et base d'un
   code imposé, base d'un code sans impôt) : si `dernier`, la part vaut **`R` exactement** ; sinon `part =
   arrondi_centime(R × regle / du_avant)`, **bornée à `R − 0.01`** (et à zéro si `R ≤ 0.01`) — un règlement qui n'est
   pas le dernier laisse toujours au moins un centime sur chaque grandeur non nulle, pour que le dernier ait de quoi
   écrire une ligne de TVA et sa base (C-2a-2). Pour un code imposé, si la part d'impôt **ou** la part de base vaut
   zéro avant le dernier règlement — par l'arrondi **ou par la borne** (`R ≤ 0.01`) —, les deux valent zéro (aucune ligne ; la part reste dans le différé). Une part
   nulle n'est pas rendue. Préconditions (sinon `IncoherenceDiffere::Entree`, que l'appelant traduit en
   `DbError::Invariant`) : `0 < regle ≤ du_avant`.
   *Motif* : le prorata « du montant réglé sur le montant de la pièce » de la conception est appliqué au **reste** —
   `R × réglé / reste dû`. En arithmétique exacte, c'est la même part que `différé initial × réglé / TTC` (le reste
   différé et le reste dû décroissent proportionnellement, annulation, transition de 87-3a ou règlement partiel
   compris) ; **à l'arrondi près, il diffère** : le prorata du reste corrige à chaque règlement l'arrondi du
   précédent (exemple chiffré à l'AC de test, M2), ne dépend que de l'état courant du grand livre, et le dernier
   règlement solde le différé par construction (risque 6). Choix C-2a-1.
3. **AC-3 — Issue.** `Encaissee` : parts imposées et parts sans impôt calculées par l'AC-2. `Eteinte` (toujours un
   dernier règlement : `regle == du_avant`, sinon `IncoherenceDiffere::Entree`) : parts imposées `= R` (impôt et base),
   **aucune** part sans impôt (une base exonérée jamais reçue ne se déclare pas ; elle reste en `base_deferred`, que le
   formulaire ignore).
4. **AC-4 — Incohérences du différé (refus de certitude).** `calculer_transfert` rend
   `IncoherenceDiffere::Reste { code_id, impot, base, motif }` quand il ne peut pas écrire un transfert juste :
   `impot < 0` ou `base < 0` (reste de sens contraire au côté) ; au **dernier** règlement d'un code imposé, `impot ≠ 0`
   et `base = 0`, ou `impot = 0` et `base ≠ 0`. Le dépôt la traduit en `409 VAT_DEFERRED_BALANCE_INCONSISTENT`
   (AC-12). Ces états ne naissent pas des chemins de Kesh ; ils naissent d'un recodage manuel des lignes différées
   (Epic 82) ou de données anciennes.
5. **AC-5 — DRY du prorata.** La formule existe déjà en une fonction : `au_prorata(x, total_ttc, amount) -> Decimal`
   (`vat.rs:202-208`, privée, arrondi `Money::round_to_centimes`), appelée par `write_off_vat_shares` (`:314`, `:320`)
   et `une_base_non_nulle` (`:223`). Elle est **promue `pub`**, sous son nom et dans son ordre d'arguments
   (`vat::au_prorata(valeur, total, montant)` — le nom qu'emploie 87-3a), et `calculer_transfert` l'appelle ; aucune
   seconde fonction n'est écrite. `parts_sans_tva` (`vat.rs:245-288`) **n'est pas touchée** : elle n'arrondit pas part
   par part (parts exactes, total arrondi, plus fort reste), et la faire passer par `au_prorata` rouvrirait le défaut
   M-1 de 85-5 (bases arrondies une à une qui dépassent le débit de la nature). Test : les tests existants de
   `write_off_vat_shares` et de `une_base_non_nulle` restent verts sans changement (la promotion ne change aucun
   calcul) ; un test unitaire de `au_prorata` lui-même (arrondi demi loin de zéro, `x = total` → la part vaut le montant,
   montant nul → zéro) ; son doc-comment écrit la précondition **`total ≠ 0` à la charge de l'appelant** (la division
   par zéro panique ; chaque appelant garde `total > 0`), non testée.

### B. Ce que Kesh lit au grand livre (`kesh-db`)

6. **AC-6 — Le reste différé d'une facture**, fonction `vat_transfert::restes_de_la_piece_in_tx(tx: &mut MySqlConnection, company_id,
   PieceRef) -> RestesDifferes` (module neuf `crates/kesh-db/src/repositories/vat_transfert.rs` ; `PieceRef {
   Invoice(id), SupplierInvoice(id) }`, le second servi par 87-2b ; cette story n'en sert que le premier — `SupplierInvoice` y rend `DbError::Invariant` jusqu'à 87-2b) : somme, **par
   (code, côté)**, des lignes de rôle **différé** des seules écritures **que la facture possède** — le **côté** d'un
   code imposé est celui du **rôle du compte différé** de ses lignes `tax_deferred` (`VatPayableDeferred` → `Vente`,
   `VatRecoverableDeferred` → `Achat`) ; un code sans impôt est du côté de la pièce (`Vente` pour une facture client ;
   règles du côté fournisseur et de l'acquisition, un code sur deux côtés : 87-2b, AC-2, C-2b-7) :
   - son écriture de vente (`invoices.journal_entry_id`) ;
   - l'écriture de son avoir émis (`credit_notes.journal_entry_id`, `status = 'issued'`) ;
   - les écritures de ses règlements **en cours** (`invoice_settlements.journal_entry_id` de la facture) — un
     règlement annulé a perdu sa ligne `invoice_settlements` : ni lui ni sa contre-passation ne comptent, ils
     s'annulent ;
   - les **sources supplémentaires** de 87-3a (écritures de transition de la pièce et leurs contre-passations),
     derrière un point d'entrée nommé `sources_de_transition(tx, company_id, PieceRef) -> Vec<i64>` que cette story
     crée et qui rend une liste vide (87-3a le remplit ; C-2a-4).
   Règles de somme (côté `Vente`, crédit positif) : impôt restant d'un code = `Σ (crédit − débit)` de ses lignes
   `tax_deferred` ; base restante d'un code imposé = `Σ (crédit − débit)` de ses lignes `base_deferred` `−` `Σ` des
   bases déclarées de ses lignes `tax_deferred` signées par leur côté (débit `+b`, crédit `−b`) ; un code **sans**
   aucune ligne `tax_deferred` dans ces écritures est « sans impôt » : base restante par compte `= Σ (crédit − débit)`
   de ses lignes `base_deferred`. Le compte différé d'un (code, côté) imposé est celui de ses lignes `tax_deferred` ;
   **deux comptes différés d'un même côté pour un même code** → `VAT_DEFERRED_BALANCE_INCONSISTENT` (motif
   `several_deferred_accounts`) ; deux comptes de côtés différents pour un même code ne sont **pas** cette incohérence
   (l'acquisition de 87-2b). Pour une **facture client** (`PieceRef::Invoice`), un reste du côté `Achat` (ligne
   `tax_deferred` sur un compte `VatRecoverableDeferred`, née d'un recodage manuel) est refusé :
   `VAT_DEFERRED_BALANCE_INCONSISTENT`, motif `wrong_side` (C-2a-12). Le code lisible (`vat_codes.code`) est lu avec
   les lignes, pour le `details.vatCode` de l'AC-12.
   Toutes les lectures bornées par `je.company_id` (multi-société). `RestesDifferes` distingue **vide** (aucune ligne
   différée dans les écritures de la pièce : AC-7, aucune lecture de plus) de **reste nul** (lignes présentes, soldées) ;
   les lecteurs de 87-2b et de 87-3a ne confondent pas les deux.
   ⛔ **Écriture d'un règlement groupé** *(corrigé à la revue de code P1, H-1 ; la fiche la disait inatteignable et
   prescrivait `DbError::Invariant`)* : une écriture de règlement de la facture qui porte **plusieurs** lignes
   `invoice_settlements` (règlement groupé) n'entre pas dans les restes. Elle est **atteignable** sur une facture qui a
   encore un reste : un règlement antérieur au groupe s'annule seul, le groupe restant. Pour une pièce **sans** ligne
   différée (convenu), elle est sans effet (restes vides, règlement d'avant la story, AC-7) ; pour une pièce
   **différée**, refus de certitude `409 VAT_DEFERRED_BALANCE_INCONSISTENT`, motif `grouped_settlement` (C-2a-14),
   jamais une panne.
7. **AC-7 — Pièce en convenu (C-0-6).** Une facture dont ces écritures ne portent **aucune** ligne différée a des
   restes vides (aucune ligne différée ; un reste nul, lui, a des lignes soldées et ne se confond pas avec le vide, AC-6, mais il ne donne pas non plus de part : `calculer_transfert` rend un `Transfert` sans part, sans incohérence — impôt et base nuls — et rien n'est lu de plus) : aucun transfert, aucune lecture **au-delà de celle du reste** (en particulier, ni compte de TVA due
   ni réglage TVA lus) — la lecture du reste elle-même comprend, depuis 87-3a, celle des sources de transition, qui
   lit l'audit (`audit_log`, entrées `vat_transition.posted`, `sources_de_transition`, 87-3a AC-5) pour toute pièce,
   en convenu comprise ; elle n'écrit rien et ne change ni les lignes ni l'audit du règlement —, et
   l'écriture du règlement est **identique** à celle d'avant la story (test de non-régression sur S1-S4 : mêmes lignes,
   même audit). Le mode de l'année du règlement n'est **pas** lu : c'est le grand livre de la pièce qui décide.

### C. Les lignes écrites, chemin par chemin

8. **AC-8 — Forme des lignes** (fonction de `kesh-db/src/repositories/vat_transfert.rs`,
   `lignes_de_transfert(transfert, cote, compte_tva_id: Option<i64>, premier_groupe) -> (Vec<NewJournalEntryLine>, i16)`), en
   vente :
   - part imposée `Encaissee` : `D compte différé` (`tax_deferred`, code, groupe `g`, `baseAmount = part.base`) / `C
     compte de TVA due` (`tax`, même code, même groupe `g`, `baseAmount = part.base`), montants `part.impot` ;
   - part sans impôt (`Encaissee`) : `D compte de base` (`base_deferred`, code, groupe `g'`) / `C même compte` (`base`,
     même code, même groupe `g'`), montants `part.base` ;
   - part imposée `Eteinte` : `D compte différé` (`tax_deferred`, code, groupe, `baseAmount = part.base`) seule — sa
     contrepartie est le compte de la nature du solde (AC-11) ;
   - groupes numérotés à partir de `premier_groupe`, un par part, ≤ 999 (`chk_jel_vat_group`) ; au-delà →
     `DbError::Invariant` (inatteignable : 50 factures au plus par groupe, C-43-7, et quelques codes par facture —
     testé à 50 × 3) ; `project_id: None`, `foreign: None`.
   `compte_tva_id` vaut `None` quand le transfert n'a aucune part imposée `Encaissee` (pièce sans impôt, ou `Eteinte`
   seul : AC-11 ne lit alors aucun compte de TVA due) ; une part imposée `Encaissee` sans compte est un
   `DbError::Invariant`. (Reprise de 87-3a, P3.)
   Ces lignes passent les contrôles de l'Epic 81 tels qu'élargis par 87-1a (rang 6 : `tax_deferred` sur le compte
   différé, `tax` sur le compte de TVA due ; rang 9 : un code par groupe ; rang 10 : chaque ligne `tax`/`tax_deferred`
   porte sa base déclarée ; rang 3 et 5 : voir les angles morts A-1 et A-2).
9. **AC-9 — Place des lignes** : les lignes de transfert sont **ajoutées à la fin** des lignes de l'écriture, après
   l'écart, l'arrondi et les frais — `difference_account_of` et l'attribution ligne → facture d'un groupe lisent par
   position (`grouped_settlements.rs:886-899`, `:1607-1614`) et ne doivent pas changer. Test : un groupe en reçu avec
   frais, arrondi et écart rend le bon compte d'écart.
10. **AC-10 — Le compte de TVA due** des lignes `Encaissee` est relu **au moment du règlement**, par un accesseur
    **que cette story fournit** : `company_invoice_settings::vat_account_for_transfer(conn, company_id, role:
    DesignatedRole)`, fonction **unique, paramétrée par le rôle désigné** (`DesignatedRole::VatPayable` ici,
    `DesignatedRole::VatRecoverable` pour 87-2b, qui l'emploie sans en écrire une seconde ; C-2a-11). **État du code
    (étape 0 du 2026-12-17)** : l'ancien accesseur `vat_payable_account_for_write` a été **supprimé par 85-1** (commit
    `136f6b8a7` ; absent à la tête `ca6d3c0db`) : la branche conditionnelle d'avant est réglée, la fonction se
    **réécrit sur son modèle** (`git show 136f6b8a7^:crates/kesh-db/src/repositories/company_invoice_settings.rs`,
    `:899`), avec, dans l'ordre : réglage vide, compte absent, d'une autre société ou archivé → `ConfigurationRequired`
    (le réglage du rôle) ; type contraire à celui du réglage → `DesignatedAccountsWrongType` (sans rôle) ; **rôle de
    compte** différent de celui du réglage (`VatPayable` ici, `VatRecoverable` pour 87-2b) →
    `DesignatedAccountsWrongType` portant `role: Some(RoleRefuse { expected, actual })` (`kesh-db/src/errors.rs:1316-1329`),
    sérialisé `expectedRole` / `actualRole` (`:1397-1405`) — **le jugement de 85-4a**, réemployé et non recopié : la
    comparaison de `vat_lines::role_du_compte_de_reglage` (`repositories/vat_lines.rs:470-482`) est **extraite en
    fonction pure** (`role_conforme(role_lu, role_attendu) -> bool`, la ligne `a.role.map(|r| r.as_str()) ==
    Some(role_attendu)`), que `role_du_compte_de_reglage` et l'accesseur appellent ; l'accesseur lit le rôle **dans sa
    propre requête verrouillante** (`LOCK IN SHARE MODE`, avec le type, l'état et l'imputabilité), jamais par
    `role_du_compte_de_reglage`, dont la lecture `accounts::find_by_id_in_company` est **non verrouillante** — le
    doc-comment de l'ancien accesseur (Story 35-3, D5) interdit justement « une lecture séparée, non verrouillante » qui
    manquerait un retypage concurrent ; généraliser `role_du_compte_de_reglage` à `&mut MySqlConnection` n'est donc pas
    retenu ; non imputable → `ConfigurationRequired`. Sans ce contrôle de rôle, une ligne
    `tax` de transfert sur un compte de TVA due sans rôle `VatPayable` serait refusée tard, au rang 6 de `create_in_tx`
    (`VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`), sous un code que ni S3 ni S4 ne traduisent dans la forme de l'AC-12.
    **Visibilité** : `DesignatedRole` est `pub(in crate::repositories)` (`company_invoice_settings.rs`, `enum
    DesignatedRole`) ; l'accesseur garde cette visibilité, et **S3, qui vit dans `kesh-api`, ne l'appelle pas
    directement** : il passe par la fonction publique d'orchestration de l'AC-11
    (`vat_transfert::transfert_du_reglement_in_tx`), comme S1, S2 et S4 (C-2a-13). **Verrou partagé** (`LOCK IN SHARE
    MODE`, comme la validation, 15-5d) et non le `FOR UPDATE` de l'ancien accesseur : le règlement est un geste fréquent
    (S1, S3, S4), et `FOR UPDATE` sur le compte de TVA due sérialiserait tous les règlements de la société sur une même
    ligne. Lu **une fois** par écriture (pour S4, une fois pour tout le groupe), et seulement si une part `Encaissee`
    imposée existe ; égal à la créance → `refuse_if_claim_account` avec
    `ClaimSubject::Designated(GapAccountRole::VatPayable)` pour une facture client (sujet choisi par (pièce, côté),
    AC-11 ; patron du solde, `invoice_settlements_write.rs:714-723`) ; côté soldé `Receivable` — inchangé quand 87-2b
    rend `claim()` par rôle (C-2b-8, C-2b-11 : `VatRecoverable` et `AcquisitionVatPayable` → `Payable`, les autres rôles
    → `Receivable`). ⚠️ **85-1 a retiré** `GapAccountRole::VatPayable` (`GapAccountRole` = `{ Rounding,
    WriteOffNature, DunningFeeIncome }`, `invoice_settlements.rs:1209-1217`), `SettlementAccountRole::VatPayable`
    (`{ Counterparty, Rounding, WriteOffNature, DunningFeeIncome }`, `kesh-db/src/errors.rs:3524-3551`), ses bras de
    mappeur et la clé serveur `error-settlement-vat-payable-account-is-receivable` des quatre locales (constaté à
    l'étape 0 : `git grep` vide) : **cette story les recrée**, sous ces noms exacts (coordonnés avec 87-2b, son AC-7) —
    `GapAccountRole::VatPayable` (côté client, `claim()` → `Receivable`, `role()` → `SettlementAccountRole::VatPayable`),
    `SettlementAccountRole::VatPayable` (`as_str` = `vat_payable`, `errors.rs:3544`, et son test), le bras de texte
    `(VatPayable, Receivable)` du `match (role, claim)` de `kesh-api/src/errors.rs` (clé
    `error-settlement-vat-payable-account-is-receivable`, quatre locales), la valeur `vat_payable` de `details.role` au
    contrat (`docs/api-external.md:1258`), et le test du refus `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (`claim:
    receivable`, `role: vat_payable`) — le transfert en redevenant le constructeur de production. 87-2b ajoute ensuite
    `GapAccountRole::VatRecoverable`, `GapAccountRole::AcquisitionVatPayable`, `SettlementAccountRole::VatRecoverable`
    et le bras `(VatPayable, Payable)` ; elle ne recrée jamais `GapAccountRole::VatPayable`. Le compte **différé**,
    lui, n'est jamais choisi : il est celui des lignes différées de la pièce (AC-6), comme la créance se lit sur
    l'écriture de vente (Story 15-6a) ; s'il a été archivé depuis, la création de l'écriture le refuse
    (`INACTIVE_OR_INVALID_ACCOUNTS`) — refus existant, écrit au manuel.
11. **AC-11 — Chemin par chemin** (le calcul est fait **dans la transaction**, sous le verrou de la facture que chaque
    chemin prend déjà, **avant** `journal_entries::create_in_tx`, sur `du_avant` lu sous ce verrou) par **une seule
    fonction publique** de `kesh-db` (module `kesh_db::repositories::vat_transfert` ; le module pur de `kesh-core` porte le même nom, `kesh_core::accounting::vat_transfert` : les appels se qualifient), `vat_transfert::transfert_du_reglement_in_tx(tx: &mut MySqlConnection, company_id, piece: PieceRef,
    regle, du_avant, issue, compte_soldé_id, premier_groupe, comptes_tva: &mut ComptesTva) -> Result<TransfertEcrit,
    DbError>` (C-2a-13) : elle lit les restes (AC-6), appelle `calculer_transfert`, lit au besoin le compte de TVA due
    (AC-10 ; `ComptesTva` porte **un compte par rôle** — `VatPayable` pour une vente, `VatRecoverable` pour l'impôt préalable de 87-2b, qui lit deux comptes pour une acquisition différée (C-2b-10) — mémorisé pour qu'un groupe ne lise chaque rôle qu'une fois) avec sa garde du compte soldé, et
    rend les lignes (AC-8), le groupe suivant et l'entrée d'audit (AC-13) — `TransfertEcrit { lignes, groupe_suivant, audit }`, et `ComptesTva { vat_payable: Option<i64>, vat_recoverable: Option<i64> }`, types partagés avec 87-2b — ; elle appelle `calculer_transfert` et `lignes_de_transfert` **une fois par côté** présent dans les restes (un seul, `Vente`, pour une facture client ; deux pour une acquisition différée, 87-2b) ; **la garde du compte soldé choisit son sujet selon la pièce et le rôle** (C-2b-11 de 87-2b) : `ClaimSubject::Designated(GapAccountRole::VatPayable)` pour une facture client ; pour une facture fournisseur, `GapAccountRole::VatRecoverable` (impôt préalable) ou la variante neuve `GapAccountRole::AcquisitionVatPayable` (TVA due d'une acquisition ; `claim()` → `Payable`, `role()` → `VatPayable`), que 87-2b crée — cette story ne code que la branche client, derrière un `match (pièce, côté)` exhaustif (le côté du reste donne le rôle du compte de TVA) : `(Invoice, Vente)` → `GapAccountRole::VatPayable` ; `(Invoice, Achat)` → `DbError::Invariant` (inatteignable : refusé avant, `wrong_side`, AC-6) ; `(SupplierInvoice, _)` → `DbError::Invariant` (aucun appelant dans cette story ; 87-2b remplace ce bras par ses deux sujets, les variantes `VatRecoverable` et `AcquisitionVatPayable` n'existant pas avant elle) ; une pièce sans reste utile (restes vides ou nuls, AC-7) rend un
    `TransfertEcrit` vide sans rien lire de plus. Les quatre chemins l'appellent :
    - **S1 `settle_invoice`** : `regle = settled_amount` (le montant porté au crédit de la créance — le reste brut
      quand le paiement solde avec un écart d'arrondi), `du_avant` = le reste dû lu à l'étape de contrôle du
      trop-perçu, `Issue::Encaissee` ; lignes ajoutées à `settlement_journal_lines` (paramètre neuf, ou concaténation
      par l'appelant — au choix du développement, une seule forme pour S1 et S3).
    - **S3 `accept_one_invoice`** : idem, `regle` = le montant réglé que rend `classify_payment`
      (`reconciliation.rs:~3267`), `du_avant` = `due_before` (`:~3245`) ; les refus deviennent des `FailedProposal`
      (AC-12).
    - **S4 `settle_client_inner`** : chaque membre est soldé en entier (`raw_due`) : `regle = du_avant = raw_due`,
      `Issue::Encaissee`, transfert = le reste exact de chaque facture ; groupes numérotés à la suite d'un membre à
      l'autre ; lignes après l'écart (AC-9). L'écart du groupe (moins ou trop reçu) ne corrige pas la TVA, comme en
      convenu (C-2a-5). La **garde du compte soldé** (compte de TVA due égal à la créance d'un membre) ne laisse pas
      remonter de `DbError` : `settle_client_inner` intercepte la `DbError::SettlementCounterpartyIsClaimAccount` que
      lève l'orchestration (un refus métier, la transaction reste utilisable) et la convertit en
      `GroupRefusal::ClaimAccount { claim: receivable, role: vat_payable, piece: Some(la facture du membre), … }` par la
      fonction existante `claim_refusal` (`grouped_settlements.rs:~1095-1110`, sur `claim_refusal_on` `:1117`) ; le groupe
      entier est refusé (reprise de 87-2b P7, même patron que son paiement groupé, C-2b-11).
    - **S2 `write_off_invoice`** (`invoice_settlements_write.rs:624` ; toujours le dernier : il solde le reste exact).
      ⚠️ **Préséance sur le solde codé de 85-5** (étape 0 du 2026-12-17) : aujourd'hui, pour escompte et perte, le
      solde construit une `VentilationDuSolde` (`:736-822`, `:1137` : parts **par code**, bases codées des parts sans TVA
      de C-5-21 — ligne `base` codée au débit du compte de la nature, comptée au chiffre 200 dans la période du solde,
      `BaseDeSolde` —, avertissement `untaxed_part`), lit la TVA de la vente par `sale_vat_lines` et appelle
      `diminutions_tva::decider_codage_diminution` en (6 bis) (`:946-1010`), qui code ou replie. Pour une pièce
      différée, ce chemin est **faux** : une fois `TaxDeferred` dans `SALE_VAT_LINE_ROLES` (87-1a AC-7 (a)), la vente
      est « codée », ses lignes `tax` iraient sur le compte différé et tomberaient au rang 6 de l'étape 4 → **repli
      signalé** `code_unusable` au lieu du transfert ; et les bases C-5-21 déclareraient une diminution d'un chiffre
      d'affaires **jamais déclaré** (resté en `base_deferred`). Règle de choix, lue **avant** la ventilation de 85-5
      (restes de l'AC-6 lus en tête de la branche `nature.corrects_vat()`, et pour toute nature) : **reste non nul**
      (restes non vides et non tous nuls) → **chemin de cette story**, **sans** `VentilationDuSolde`, sans lecture de la
      TVA de la vente par `sale_vat_lines`, sans `decider_codage_diminution`, sans bases C-5-21 ni `untaxed_part` ;
      **reste nul et écriture de vente à lignes différées** (pièce transitionnée reçu → convenu) → 87-3a, AC-10 ;
      **reste nul et écriture de vente sans ligne différée** (pièce transitionnée deux fois, `sources_de_transition`)
      → 85-5 tel quel (87-3a, AC-10, « sinon ») ; **restes vides** → 85-5 inchangé. **Ordre propre à S2** (la
      lecture précède la ventilation de 85-5, `:736`, donc le compte d'arrondi (5 bis)) : les refus de la lecture des
      restes (`several_deferred_accounts`, `wrong_side`, AC-6) sont rendus **à l'étape 5**, avant le compte d'arrondi ;
      ceux du calcul (AC-4) et du compte de TVA (AC-10) suivent, à la place que leur donne l'AC-12 (après le compte
      d'arrondi, avant l'exercice). Audit d'une pièce différée : `write_off_vat` porte les parts éteintes ci-dessous,
      `vatWarnings` est absent (aucune décision, aucun avertissement), `vat_corrected` vaut la somme éteinte (AC-13).
      - natures qui corrigent la TVA (`SettlementWriteOffNature::corrects_vat` — escompte, perte) : `Issue::Eteinte` ;
        l'écriture devient `D nature (montant − Σ impôt éteint)`, `D compte différé` par code (AC-8), `C créance`,
        fraction de centime comme aujourd'hui (`write_off_journal_lines`) ; **pas** de ligne sur le compte de TVA due,
        **pas** de lecture du compte de TVA due ; la ventilation figée `write_off_vat` (forme **additive** de 85-5 : le tableau
        d'avant, une clé facultative `vatCodeId` en plus, C-5-3 de 85-5 — pas d'objet versionné) porte, par code,
        l'impôt et la base éteints (`vatCodeId`, `ratePercent` = taux instantané de la ligne de facture du code,
        `baseHt`, `vatAmount`) ; ⛔ le chemin 85-5 n'est **pas** pris pour une pièce différée (préséance ci-dessus) ;
        **comment les parts éteintes entrent dans l'écriture** : `write_off_journal_lines` (`invoice_settlements.rs:429`)
        calcule le débit de la nature par `amount − Σ vat_shares` et n'écrit les lignes d'impôt que par
        `vat_shares: &[PartDeSolde]` (`:538-545`) ; chaque part imposée éteinte lui est donc passée **comme
        `PartDeSolde`** — `account_id` = le compte différé de la part, `vat = Some(LineVat { code_id, role: TaxDeferred,
        group: groupe propre (numéroté comme à l'AC-8), base_amount: Some(part.base) })`, `share = VatRateShare { rate_percent:
        taux de la ligne de facture du code, base_ht: part.base, vat_amount: part.impot, vat_code_id: Some(code) }` —,
        avec `bases_codees` **vide** (paramètre C-5-21) ; `lignes_de_transfert` n'est **pas** appelée pour l'`Eteinte`
        de S2 (elle ajouterait des lignes d'impôt que le débit de la nature ne retrancherait pas : écriture
        déséquilibrée) ; les mêmes `VatRateShare` alimentent `write_off_vat_json` (`:561`), une seule construction ;
      - pièce **transitionnée reçu → convenu** (écriture de vente à lignes différées, reste nul) : escompte et perte
        corrigent la TVA sur le compte de la ligne de rôle **exactement** `tax` (`== VatLineRole::Tax`, jamais
        `is_tax()`, qui est vrai aussi pour la ligne `tax_deferred`) du même code de **l'écriture de transition
        vivante** de la pièce (87-3a AC-10 : non contre-passée), rôle `tax` lu sur cette ligne — **jamais** le compte des réglages, sans accesseur de réglage ni contrôle de type
        (règle de 87-3a, AC-10, branchée dans ce même chemin S2) ;
      - natures qui ne corrigent pas la TVA (frais bancaires, reste d'arrondi) : `Issue::Encaissee` — la créance est
        réputée reçue en entier, comme en convenu la TVA n'est pas corrigée ; `write_off_vat` reste vide ; lignes de
        transfert ajoutées.
    - **Annulations** (`cancel_settlement_in_tx`, `grouped_settlements::cancel_in_tx`, dé-rapprochement) : **aucun
      code neuf** — la contre-passation recopie les lignes de transfert, codes, groupes et bases déclarées (transfert
      inversé), datée selon `CancellationDating` (l'écriture d'origine, `OriginDate`) ; une période déposée la refuse
      `VAT_PERIOD_FILED` comme toute contre-passation codée, et la liste des règlements l'**annonce** déjà pour toute
      écriture de règlement codée (85-5, revue P3 M1 : `settlement_cancellation.rs`, `rang_periode_tva_deposee` `:282`,
      appel `:221` ; `cancellable = false`, `cancelBlockedBy = "VAT_PERIOD_FILED"`) — une écriture de transfert l'est :
      aucun code neuf, un test le constate. Tests prescrits (AC-15) : chaque chemin d'annulation ramène le reste différé
      de la facture à sa valeur d'avant le règlement.
12. **AC-12 — Refus et leur forme.**
    - `409 VAT_DEFERRED_BALANCE_INCONSISTENT`, `details { invoiceId | supplierInvoiceId, vatCodeId, vatCode,
      taxRemaining, baseRemaining, reason }` (`vatCode` : le code lisible, lu par le dépôt avec les lignes — le
      mappage de `errors.rs` n'a pas accès à la base, et le message de l'AC-18 le nomme ; `invoiceId` pour une facture
      client, `supplierInvoiceId` pour une facture fournisseur, 87-2b)
      (`reason` ∈ `negative_remaining`, `tax_without_base`, `base_without_tax`, `several_deferred_accounts`,
      `wrong_side`) — variante `DbError::VatDeferredBalanceInconsistent { piece: PieceRef, vat_code_id, vat_code,
      tax_remaining, base_remaining, reason }` (`crates/kesh-db/src/errors.rs`), qui **porte la pièce** ; code stable
      dans le mappage de `kesh-api/src/errors.rs` ; aux routes S1 et S2 en erreur HTTP ; en S3, `FailedProposal` du
      lot (`error_code` constant, `details` ci-dessus, `200`), jamais une erreur de la requête (§ Pattern batch) ; en
      S4, variante `GroupRefusal::VatDeferredBalanceInconsistent { piece, … }` traduite comme les autres refus du groupe
      (`routes/reconciliation_group.rs`, fonction `rang`, `RANGS` relevé, table du test `every_refusal_has_its_code_and_details`).
    - **Refus du compte de TVA du transfert** (accesseur de l'AC-10 : `ConfigurationRequired`,
      `DesignatedAccountsWrongType`), forme **partagée avec 87-2b** (créée ici, réemployée là-bas pour
      `VatRecoverable`) : aux routes S1 et S2, le mappage HTTP existant (`400 CONFIGURATION_REQUIRED` ;
      `DESIGNATED_ACCOUNT_WRONG_TYPE`, qui sérialise déjà `expectedRole` / `actualRole` depuis 85-4a ; lignes de
      `kesh-api/src/errors.rs` recontrôlées au développement), sans code neuf ; en **S3**, ⚠️ `accept_one_invoice` n'a aujourd'hui
      aucun bras pour ces erreurs — elles tomberaient en `DATABASE_ERROR` (repli `Err(e) => DATABASE_ERROR` du chemin,
      `reconciliation.rs:~3371-3377`, et `claim_account_failed_proposal`, `:~2690`), un refus métier rapporté comme une
      panne qui invite au rejeu ; (elles ne sont pas traduites en `BANK_ACCOUNT_NOT_CONFIGURED`, ce défaut est propre au
      rapprochement fournisseur, `:~3892`, 87-2b) : une fonction unique `vat_transfer_account_failed_proposal(
      bank_transaction_id, err)` rend `CONFIGURATION_REQUIRED`, `details { role: "VatPayable" | "VatRecoverable",
      context: "vat_transfer" }` (`role` déduit du réglage que porte l'erreur : `default_vat_payable_account_id` → `VatPayable`, `default_vat_recoverable_account_id` → `VatRecoverable`) (forme des refus de 82-5a, `role`, sans `reason` : l'accesseur ne distingue pas un
      réglage vide d'un compte archivé ou non imputable — un seul `ConfigurationRequired(setting)` —, plus `context`) et `DESIGNATED_ACCOUNT_WRONG_TYPE`, `details { rejected: [{ accountId, accountNumber, setting, expectedType, actualType,
      expectedRole?, actualRole? }] }` — **la forme de `WrongTypeDesignatedAccounts::details`** (`kesh-db/src/errors.rs:1381-1410`,
      seul constructeur : `expectedRole` / `actualRole` présents pour un refus de **rôle**, AC-10, absents pour un refus de
      type) ; le refus du groupe, à un seul compte, en rend un tableau d'un élément ; en **S4**, ⚠️ une `DbError` levée dans `settle_client_inner` (`Result<Result<_, GroupRefusal>, DbError>`)
      annulerait la requête entière : deux variantes neuves, **partagées avec le paiement groupé fournisseur** (87-2b,
      AC-10), `GroupRefusal::VatAccountNotConfigured { role }` et `GroupRefusal::VatAccountWrongType {
      account_id, account_number, setting, expected_type, actual_type, role: Option<RoleRefuse> }` (le rôle porté par
      l'erreur, rendu `expectedRole` / `actualRole` par le même constructeur de `details`, DRY), traduites par la route dans les mêmes codes et
      `details` que S3 (rangs à la suite de `VatDeferredBalanceInconsistent`). `ACCOUNT_FROZEN`, `VAT_PERIOD_FILED`
      ont déjà leurs variantes de groupe.
    - **Refus existants désormais atteignables** pour une pièce différée, sans code neuf : `409 VAT_PERIOD_FILED`
      (règlement ou annulation datés d'une période déposée — ⚠️ en convenu, un règlement n'a pas de ligne codée et
      passe) ; `400 VAT_CODE_NOT_REGISTERED` et `400 VAT_TAX_LINE_NOT_ALLOWED` (angles morts A-1, A-2) ;
      `ACCOUNT_FROZEN` sur le compte différé ou de TVA.
    - Ordre : le calcul du transfert vient **après** tous les refus existants du chemin qui précèdent aujourd'hui la
      lecture de l'exercice (statut, version, date, créance, contrepartie, trop-perçu, arrondi) ; ses propres refus
      dans l'ordre : incohérence du différé, puis compte de TVA due (lecture) ; viennent ensuite, à leur place
      d'aujourd'hui, l'exercice (`FISCAL_YEAR_INVALID`) puis les refus de la création de l'écriture (ordre « arrondi,
      TVA due, exercice » de `write_off_invoice`, `invoice_settlements_write.rs:~780-800`). **Exception de S2** : les
      refus de la **lecture** des restes (`several_deferred_accounts`, `wrong_side`) y viennent à l'étape 5, avant le
      compte d'arrondi, parce que la lecture décide de la préséance sur 85-5 (AC-11 S2) ; S1, S3 et S4 suivent l'ordre
      ci-dessus pour tous les refus du transfert.
13. **AC-13 — Audit.** Les entrées existantes portent, **seulement quand un transfert est écrit**, une clé
    `vat_transfer` (snake_case, comme leurs autres clés) : tableau `[{ "vat_code_id", "kind": "transfer" |
    "reclass" | "extinguished", "deferred_account_id"?, "vat_account_id"?, "account_id"?, "tax"?, "base" }]` —
    `invoice.paid` / `invoice.partially_settled` (S1, `invoice_settlements_write.rs:526`, `:528`), `reconciliation.accepted` et
    `invoice.paid` / `invoice.partially_settled` (S3, `routes/reconciliation.rs:3797`, `:3817`, `:3819`), `reconciliation.accepted`
    et `invoice.paid` de chaque membre (S4,
    `grouped_settlements.rs:997`, `:1032`), `invoice.written_off` (S2, `invoice_settlements_write.rs:1111` ; `vat_corrected` y vaut la somme
    éteinte en escompte et perte). **Une pièce en convenu garde un audit identique** (AC-7). Les annulations gardent
    leurs entrées (`invoice.settlement_cancelled`) : la contre-passation figure à `journal_entry.created` avec ses
    lignes codées.
14. **AC-14 — Avertissements de taux sur un transfert.** Un transfert reprend le taux **de la facture** (la TVA née
    au paiement est celle facturée ; art. 39 LTVA, la naissance ne change pas le taux de la prestation). Une facture
    de 2023 (7,7 %) réglée en 2024 :
    - le formulaire la compte au chiffre et au taux anciens, par la règle existante des groupes
      (`ventes_anciennes_des_groupes`, `vat_form.rs:1549`, qui compare sur la base déclarée quand le groupe n'a pas de
      ligne de base) — test d'intégration ;
    - **aucun** `RATE_OF_OTHER_PERIOD` au formulaire, ni `VAT_AMOUNT_DEVIATION` à la création de l'écriture (audit
      `journal_entry.created`) : un **groupe de transfert** (un groupe qui porte une ligne `tax_deferred` **à base
      déclarée** : transfert `D tax_deferred / C tax`, groupe d'extinction `D tax_deferred` seul de l'`Eteinte`, et, pour
      87-3a, la transition) est traité comme une contre-passation pour ces deux avertissements — dans
      `ventes_anciennes_des_groupes` (le marqueur `contre_passation` du groupe, `vat_form.rs:1586`, devient vrai si le
      groupe porte une ligne différée ; la boucle saute aujourd'hui ces lignes, `:1565`, il faut lire leur présence
      avant de sauter ; le groupe d'une **vente** différée, dont la ligne `tax_deferred` n'a pas de base déclarée et dont
      la base est dans le groupe, reste comparé comme un groupe ordinaire) et dans `avertissements_du_groupe` (`vat_lines.rs:686`), qui rend une liste vide pour un tel
      groupe. Mutation M5.

### D. Inventaire clos des chemins (AC-15) et preuves

15. **AC-15 — Inventaire clos des sites de règlement client**, chacun **résolu** ou **angle mort écrit**, tenu par
    un test lexical (AC-16). Ensemble : les créateurs de `invoice_settlements` (S1-S4 de la table du Contexte), les
    écrivains `DELETE` (deux), les chemins qui contre-passent l'écriture d'un règlement, et les voies qui éteignent
    une créance de facture sans ligne `invoice_settlements`.

    | Site | Voie | Traitement |
    |---|---|---|
    | S1 `invoice_settlements_write.rs::settle_invoice` | encaissement manuel (virement, compte interne, frais de rappel, écart d'arrondi) | **résolu** — AC-11 |
    | S2 `invoice_settlements_write.rs::write_off_invoice` | solde : escompte, perte (`Eteinte`), frais bancaires, arrondi (`Encaissee`) | **résolu** — AC-11 |
    | S3 `routes/reconciliation.rs::accept_one_invoice` | rapprochement bancaire, proposition « facture » (partiel, exact, écart, frais) | **résolu** — AC-11 |
    | S4 `grouped_settlements.rs::settle_client_inner` | règlement groupé | **résolu** — AC-11 |
    | D1 `invoice_settlements_write.rs::cancel_settlement_in_tx` (`DELETE` `:1618`) | annulation d'un règlement ou d'un solde (route d'annulation de `routes/invoices.rs`, appel `:2022`) ; dé-rapprochement d'une facture seule (`reconciliation_cancel.rs:1244`) | **résolu** — contre-passation recopiant les lignes (transfert inversé), aucun code neuf ; test |
    | D2 `invoice_settlements_write.rs::delete_grouped_settlements_in_tx` (`:1436`, `DELETE` `:1443`) via `grouped_settlements::cancel_in_tx` | dé-rapprochement d'un groupe | **résolu** — idem ; test |
    | A `credit_notes::create_credit_note` | avoir « imputé » | **hors chemin de règlement** : l'avoir est total et refusé sur une facture qui porte un règlement (`credit_notes.rs:560-580`, garde 25-4-a) ; il contre-passe l'écriture de vente entière, lignes différées comprises (87-1a) — le reste différé tombe à zéro sans transfert, aucune TVA n'étant née. Le rang 1 hérité (`SettlementCancelBlocker::InvoiceCredited`, données antérieures à la 0.12.1) ne crée aucun règlement |
    | M `routes/reconciliation.rs::post_manual`, `accept_one_split`, `accept_one_rule`, `link_entry_in_tx`, saisie `POST /journal-entries` | écriture qui crédite le compte débiteurs **sans** règlement de facture | **angle mort A-3** : la facture reste ouverte (aucun `invoice_settlements`), donc aucun transfert ; c'est déjà le comportement en convenu (la créance n'est pas soldée pour Kesh) ; la concordance des comptes différés (87-3a) compare le différé aux factures ouvertes et ne voit pas d'écart, l'écart est sur les débiteurs. Écrit au manuel |
    | U `invoices::unvalidate` | dévalidation | refusée sur une facture réglée (`UnvalidationBlocker::Settled`) ; sans règlement, aucun transfert à défaire |
    | R restauration, import d'installation, rejeu P7 | données recopiées telles quelles | aucune écriture de règlement neuve ; rien à faire |
    | E recodage des attributs (`line_attributes`, `vat_recoding`) | modification des codes ou rôles des lignes de la pièce ou de ses règlements | **angle mort assumé A-4** (permis par l'Epic 82) : le reste est relu au grand livre à chaque règlement (AC-6), donc le dernier règlement solde ce qui y est ; une incohérence (AC-4) refuse au lieu d'écrire faux |

    Angles morts écrits (chacun au manuel et aux Dev Notes ; une issue s'ouvre pour A-1 et A-2 au développement,
    « on trace toujours ») :
    - **A-1 — Règlement après la fin de l'assujettissement** : toute **ligne codée** du transfert (la ligne `tax`, mais
      aussi la `base` du reclassement d'un code sans impôt) datée d'un jour non assujetti est refusée
      (`VAT_CODE_NOT_REGISTERED`, rang 3). Le droit veut que la TVA des créances ouvertes
      soit décomptée à la fin de l'assujettissement ; Kesh ne le propose pas encore : le règlement est refusé, rien
      n'est écrit faux.
    - **A-2 — Règlement d'une pièce différée dans une année en TDFN ou en taux forfaitaire** (changement de méthode
      sans transition de l'art. 107 OTVA) : ligne d'impôt, `tax` comme `tax_deferred` (`role.is_tax()`), refusée
      (`VAT_TAX_LINE_NOT_ALLOWED`, rang 5, `VatMethod::NetTaxRate | VatMethod::FlatRate`, `vat_lines.rs:~632-637`) ; rien n'est écrit faux. La
      transition qui solderait ces pièces est **hors epic** (décision du 2026-12-17 : transitions de méthode, art. 79, 81
      et 107 OTVA, dans un petit epic dédié après les Epics 86 et 87 ; ex-86-8, sortie de l'Epic 86) — angle mort
      écrit au manuel, issue ouverte au développement (« on trace toujours »).
    - **A-3** et **A-4** : table ci-dessus.
    - **A-5 — Classement d'un transfert tardif ou à plusieurs règlements** : le formulaire classe un groupe au chiffre
      et au taux anciens en comparant base × taux ancien et impôt à un centime près (`ventes_anciennes_des_groupes`,
      `vat_lines::tolerance_tva`, `vat_lines.rs:984`, où s'est fondue `tolerance_base_par_taux`). (i) Le **dernier** règlement écrit le reste exact, dans lequel s'accumulent les
      arrondis des règlements précédents (chacun ≤ 0,005 sur l'impôt) : après plusieurs règlements partiels, l'écart
      peut dépasser un centime, et le groupe est alors compté au taux du jour (somme d'impôt exacte, ventilation par
      taux faussée de quelques centimes). (ii) Une facture dont l'ancien chiffre n'est plus porté par la version du
      formulaire à la date du règlement (`porte_la_vente_ancienne`) retombe sur le chiffre du jour, comme toute vente
      ancienne de l'Epic 83. Limites **assumées et écrites au manuel** (aucun code neuf). (i) est testé (une facture à
      quatre règlements partiels, `a5_quatre_reglements_partiels`) ; **(ii) ne l'est pas** *(revue de code P2,
      L-P2-5)* : le jeu de chiffres de test n'a aucune version du formulaire qui ne porte plus le chiffre ancien —
      angle mort écrit, non testé. Une issue s'ouvre si l'écart d'impôt total apparaît (« on trace toujours »).
16. **AC-16 — Garde lexicale.** Le test `invoice_settlement_writers_stay_in_their_module_and_sync`
    (`letterings_lexical.rs:361`) gagne un volet : chacune des quatre fonctions créatrices appelle
    `vat_transfert::` (le calcul et les lignes) **avant** son `journal_entries::create_in_tx(` (ou
    `create_group_entry(`), dans son propre corps ; un créateur neuf qui n'y passe pas rougit en se nommant
    (anti-muet : quatre créateurs, comme aujourd'hui).

### E. Contrat, documentation, écrans

17. **AC-17 — `docs/api-external.md`** : section « Règlements d'une facture en contre-prestations reçues » (*depuis la
    release de l'Epic 87*) — ⚠️ changement de contrat **pour une facture écrite en rôles différés seulement** :
    l'écriture d'un règlement, d'un solde ou d'un rapprochement porte des lignes de transfert codées (forme AC-8) ;
    escompte et perte éteignent le différé sans TVA ; refus neuf `409 VAT_DEFERRED_BALANCE_INCONSISTENT` ; refus
    existants désormais possibles sur un règlement ou son annulation (`VAT_PERIOD_FILED`, compte de TVA due non
    configuré ou retypé : `CONFIGURATION_REQUIRED` à `details { role, context: "vat_transfer" }` et
    `DESIGNATED_ACCOUNT_WRONG_TYPE` dans le `failed[]` d'un rapprochement, refus du groupe de même forme) ; `writeOffVat` d'un solde en reçu ; clé d'audit `vat_transfer`. Rien ne change pour une facture en
    convenu. Le paragraphe de `VAT_PERIOD_FILED` (`api-external.md:509`) nomme les règlements et leurs annulations.
18. **AC-18 — i18n, quatre locales** (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`) :
    `invoices-settlement-vat-deferred-inconsistent` (dialogue de règlement, de solde : « Le différé de TVA de cette
    facture ne se solde pas (code { $code }) : … corrigez les lignes différées … ») et
    `reconciliation-failed-vat-deferred-inconsistent` (rapprochement et groupe) ; le premier est une clé **serveur**,
    message de la réponse HTTP `409` (S1, S2) ; `{ $code }` reçoit `details.vatCode` (AC-12). Les dialogues de
    règlement, de solde et d'annulation de la fiche de facture affichent le message du serveur tel quel
    (`err.message`, patron de `confirmUnvalidate`, `invoices/[id]/+page.svelte`) : pour S1 et S2, aucun site frontend
    neuf. ⚠️ **Le `failed[]` et les refus du groupe, eux, ne portent pas de message** (`FailedProposal { error_code,
    details }`) : ils sont libellés **par le frontend**, `frontend/src/lib/features/reconciliation/
    failed-proposal-label.ts` (patron `case 'VAT_PERIOD_FILED'`, `:~439-450`, qui lit
    `reconciliation-failed-vat-period-filed`). Sites frontend neufs dans ce fichier : `case
    'VAT_DEFERRED_BALANCE_INCONSISTENT'` (clé `reconciliation-failed-vat-deferred-inconsistent`, `{ $code }` lu dans
    `details.vatCode`) ; pour `CONFIGURATION_REQUIRED` à `details.context === 'vat_transfer'`, une branche avant
    `vatAccountLabel` — dont les textes disent « ou choisissez « Aucune » comme code TVA », faux pour un transfert où
    l'utilisateur ne choisit aucun code — selon `details.role`, avec `reconciliation-failed-vat-transfer-account-payable` (« Le compte de TVA
    due désigné est absent, archivé ou n'accepte pas d'écriture : un administrateur doit en désigner un dans
    Administration → Facturation. ») et `reconciliation-failed-vat-transfer-account-recoverable` (son pendant pour
    l'impôt préalable, servi à 87-2b) ; enfin `case 'DESIGNATED_ACCOUNT_WRONG_TYPE'` (clé
    `reconciliation-failed-designated-account-wrong-type`, numéro du compte lu dans `details.rejected[0].accountNumber` ;
    pour un refus de rôle, `details.rejected[0].expectedRole` présent, une seconde clé
    `reconciliation-failed-designated-account-wrong-role` dit que le compte ne porte pas le rôle de TVA due), qui n'a
    aucun libellé de `failed[]` aujourd'hui (repli « Refus non reconnu ») ; enfin, dans `case
    'SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT'` (`failed-proposal-label.ts:748-773`), qui ne distingue aujourd'hui que
    `rounding`, `dunning_fee_income` et `claim === 'payable'` et rend pour tout autre rôle « Le compte bancaire est lié au
    compte débiteurs de la facture : reliez-le à son propre compte de banque » (remède faux pour un compte de TVA
    désigné), une branche neuve `failureRole(details) === 'vat_payable' && failureClaim(details) === 'receivable'` →
    clé `reconciliation-failed-vat-payable-account-is-claim-account` (« Le compte de TVA due désigné est le compte
    débiteurs de la facture : un administrateur doit en désigner un autre dans Administration → Facturation. » — sans
    « ou choisissez « Aucune » ») ; nom et place coordonnés avec 87-2b (AC-15, C-2b-12 : ses deux branches
    `vat_recoverable` et `vat_payable` à `claim: 'payable'`, avant le test `failureClaim(details) === 'payable'`, sur le
    couple existant `…-is-claim-account` / `…-is-payable-account`) ; le commentaire des lignes 748-751 (« tout autre
    rôle est le compte de banque ») est corrigé à l'implémentation. Au groupe (S4), `isGroupAccountClaimRefusal`
    (`:309-316`) exige `role === 'counterparty'` : il rend `false` pour `vat_payable`, inchangé, et le refus tombe sur le
    libellé général, qui porte la branche neuve. Toutes dans les quatre locales ;
    `sitesTotal` de `i18n-keys.test.ts` **relevé du nombre de sites ajoutés**, recompté par le test et non supposé.
    `VAT_PERIOD_FILED` y a déjà ses messages (`journal-entries-vat-period-filed`,
    `reconciliation-failed-vat-period-filed`), relus à l'étape 0.
19. **AC-19 — Manuel FR** (`.tex`, sans PDF) : `docs/manual/fr/chapitres/utilisateur/facturation.tex` (règlement, solde,
    annulation d'une facture en contre-prestations reçues : le transfert, son prorata, le dernier règlement, escompte
    et perte, les refus, A-1 à A-3) et `rapports-comptables.tex` (décompte : la TVA d'une année en reçu naît des
    lignes de transfert ; une facture d'un ancien taux réglée plus tard compte à l'ancien taux). Contrôle du `.tex`
    seulement (les PDF se régénèrent à la release) ; la revue lit le `.tex` contre le code.
20. **AC-20 — Captures** (thème clair, base de démonstration) : la fiche ajoute un **état visible** — le message de
    refus `VAT_DEFERRED_BALANCE_INCONSISTENT` dans le dialogue de règlement, et la liste des lignes d'une écriture de
    règlement en reçu dans le détail de l'écriture (deux codes, un sans impôt). Hors du dépôt (`kesh-gate-logs/`).
21. **AC-21 — RBAC et multi-société** : aucune route neuve ; les routes S1-S4 et les annulations gardent leurs
    rôles. Toutes les lectures neuves sont bornées par `company_id` (`je.company_id` sur chaque écriture lue) ; test :
    `restes_de_la_piece_in_tx` appelée pour une société avec l'identifiant d'une facture d'une autre société rend
    `DbError::NotFound` (la lecture de la facture est bornée par `company_id`), et une écriture d'une autre société ne
    compte jamais dans les sommes.

## Tests prescrits (tests d'abord : chacun rougit sans le code)

Unitaires (`vat_transfert_tests.rs`) :
- deux règlements de 40 % puis 60 % d'une facture à deux codes (8,1 % et 2,6 %) : parts arrondies, puis reste exact ;
  somme des parts = différé initial, au centime, impôt et base ;
- la borne `R − 0.01` : impôt restant `0.02`, règlement des **trois quarts** du reste dû (`0.30` sur `0.40`) — la part
  brute arrondit à `0.02` (= R), la borne la ramène à `0.01` ; le dernier règlement écrit alors `0.01` d'impôt et une
  base non nulle (trois règlements d'un tiers sur `R = 0.03` ne l'exercent pas : `0.01` à chacun, sans borne) ;
- prorata du **reste** et non du différé initial : TTC `10.00`, impôt `0.74`, trois règlements de `3.33`, `3.33` puis
  `3.34` — le premier part `0.25` (reste `0.49`, reste dû `6.67`), le deuxième `0.24` (`0.49 × 3.33 / 6.67`), le
  dernier le reste exact `0.25` ; le prorata du différé initial rendrait `0.25` au deuxième (`0.74 × 3.33 / 10`) et
  `0.24` au dernier. Le total est exact dans les deux cas ; c'est la **répartition** (`0.25 / 0.24 / 0.25` contre
  `0.25 / 0.25 / 0.24`) que le test fixe ;
- très petit règlement (impôt arrondi à 0) : aucune part, reste intact ;
- reste nul (impôt et base nuls, lignes présentes et soldées), dernier règlement ou non : `Transfert` sans part, sans incohérence (AC-7) ;
- code sans impôt : part de base au prorata, reste exact au dernier ; `Eteinte` → aucune part sans impôt ;
- `Eteinte` sans être le dernier → `Entree` ; `regle > du_avant`, `regle ≤ 0` → `Entree` ;
- incohérences du calcul pur : reste négatif, impôt sans base et base sans impôt au dernier (trois motifs ; les deux
  autres, `several_deferred_accounts` et `wrong_side`, sont jugés par le dépôt, AC-6, et se testent à l'intégration) ;
- côté `Achat` : même calcul, montants positifs dans le sens du côté (les tests de 87-2b l'étendent) ;
- `au_prorata` promu : ses bornes et son arrondi (demi loin de zéro) ; les tests existants de `write_off_vat_shares` et
  de `une_base_non_nulle` inchangés et verts ; ceux de `parts_sans_tva` inchangés (fonction non touchée, AC-5).

Intégration (`crates/kesh-db/tests/vat_transfert_client.rs`, `#[sqlx::test]` sur le squash ; les pièces différées se
montent par la validation de 87-1a) :
- S1 partiel puis S1 solde : lignes exactes (comptes, rôles, codes, groupes, bases déclarées) ; reste différé de la
  facture nul ; compte différé à zéro pour la facture ;
- S1 annulé (D1) au milieu : reste différé rétabli à sa valeur d'avant ; les règlements qui suivent l'annulation
  soldent le différé à zéro, au centime (le test ne distingue pas le prorata du reste de celui du différé initial :
  c'est l'affaire du test chiffré ci-dessus) ;
- S3 partiel, exact, avec écart d'arrondi, avec frais de rappel ;
- S4 : groupe de trois factures dont une partiellement réglée avant, une en convenu (aucune ligne pour elle), frais,
  écart ; AC-9 (`difference_account_of` inchangé) ; D2 ramène les trois restes ;
- S2 escompte et perte (`Eteinte`, aucune ligne sur la TVA due, nature = montant − impôt éteint, `write_off_vat`
  additive) ; S2 frais et arrondi (`Encaissee`) ; annulation du solde ;
- S2, **préséance sur 85-5** (AC-11) : escompte d'une facture différée à un code imposé et un code d'exportation, compte
  de nature produit — **aucune** ligne `tax` ni base codée C-5-21 dans l'écriture, aucun `vatWarnings`
  (`code_unusable` ni `untaxed_part`), le différé éteint, le formulaire de la période du solde inchangé (ni 235 ni 200
  réduits) ; la même facture en convenu suit 85-5 tel quel (non-régression) ; la liste des règlements annonce
  `cancelBlockedBy = "VAT_PERIOD_FILED"` pour un règlement à transfert daté d'une période déposée ;
- pièce en convenu : S1-S4 écrivent exactement les lignes et l'audit d'avant (AC-7) ;
- **pièce en convenu réglée dans une année en reçu** (facture validée en 2026 convenu, réglée en 2027 reçu) : aucune
  ligne de transfert, écriture et audit d'avant (C-0-6 : le grand livre de la pièce décide, non le mode de l'année du
  règlement) ; et son miroir, **pièce différée réglée dans une année en convenu** (facture validée en 2026 reçu, réglée
  en 2027 convenu sans transition) : le transfert s'écrit (mutation M7) ;
- S2 escompte d'une pièce différée : l'écriture est équilibrée, la nature débitée de `montant − Σ impôt éteint`, une
  ligne `tax_deferred` par code sur le compte différé (passée comme `PartDeSolde`), `write_off_vat` égal aux parts
  éteintes (AC-11 S2) ; S2 d'une pièce différée **incohérente** (`wrong_side`) sans compte d'arrondi désigné et
  avec une fraction de centime → le refus `VAT_DEFERRED_BALANCE_INCONSISTENT` est rendu (ordre propre à S2, AC-12) ;
- formulaire sur la période du règlement, par la **fonction pure** `calculer_formulaire` (Epic 83) alimentée des
  lignes lues au grand livre, **non par la route** : tant que 87-3a n'a pas levé `ConsiderationNotServed` (C-0-10, la
  route du formulaire refuse une année en reçu), le service ne sert pas ce test : 200 et 3xx = bases et impôts
  transférés ; rien de la période de la facture ; code exonéré : 200 et son chiffre par le reclassement ;
- facture 2023 à 7,7 % réglée en 2024 : chiffre et taux anciens, aucun avertissement de taux (AC-14) ;
- gel : règlement daté d'une période déposée → `409 VAT_PERIOD_FILED`, rien d'écrit ; annulation `OriginDate` d'un
  règlement d'une période déposée → refusée ; même règlement en convenu → admis (non-régression) ;
- incohérence : lignes différées recodées à la main (geste « attributs de ligne ») → `409
  VAT_DEFERRED_BALANCE_INCONSISTENT` en S1, `failed[]` en S3, refus du groupe en S4 ;
- multi-société (AC-21) ; garde d'invariant (AC-6) par un montage direct ;
- côté : une ligne `tax_deferred` de la facture recodée sur un compte `VatRecoverableDeferred` → `409
  VAT_DEFERRED_BALANCE_INCONSISTENT`, `reason: wrong_side` ; deux comptes `VatPayableDeferred` pour un code →
  `several_deferred_accounts` ;
- compte de TVA due non désigné, archivé, ou retypé, ou **passif imputable sans le rôle `VatPayable`**, sur une facture
  en reçu : S1 → `400 CONFIGURATION_REQUIRED` / `DESIGNATED_ACCOUNT_WRONG_TYPE` (à `expectedRole = "VatPayable"`,
  `actualRole` pour le refus de rôle ; jamais `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`), rien d'écrit ; S3 → `failed[]` en `200`, `CONFIGURATION_REQUIRED` `details { role:
  "VatPayable", context: "vat_transfer" }` ou `DESIGNATED_ACCOUNT_WRONG_TYPE` (jamais `DATABASE_ERROR`) ; S4 → refus
  du groupe `VatAccountNotConfigured` / `VatAccountWrongType`, la requête ne tombe pas ; la même facture en convenu
  passe sans lire le compte (AC-7) ;
- compte de TVA due égal à la créance → `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (`claim: receivable`, `role:
  vat_payable`, `SettlementAccountRole::as_str` recréé, `crates/kesh-db/src/errors.rs:3544`) en S1, S3, et en S4 refus
  du groupe `ClaimAccount { claim: receivable, role: vat_payable, piece }` (la requête ne tombe pas).

API (`crates/kesh-api/tests/…`, patron des tests de règlement existants) : forme du refus neuf (`details`, dont
`invoiceId` et `vatCode`), `failed[]` en `200`, audit `vat_transfer` présent en reçu et absent en convenu ; ligne de
chaque `GroupRefusal` neuf dans `every_refusal_has_its_code_and_details`.

Frontend (Vitest, test de `failed-proposal-label.ts`) : `VAT_DEFERRED_BALANCE_INCONSISTENT` nomme le code ;
`CONFIGURATION_REQUIRED` à `context: vat_transfer` rend le texte sans « choisissez « Aucune » » (et, sans `context`,
le texte de 82-5a inchangé) ; `DESIGNATED_ACCOUNT_WRONG_TYPE` nomme le compte (plus de repli « Refus non reconnu ») ;
`SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` à `{ claim: 'receivable', role: 'vat_payable' }` → texte de
`reconciliation-failed-vat-payable-account-is-claim-account`, comparé au FTL fr-CH ; `{ claim: 'receivable', role:
'counterparty' }` garde son libellé (non-régression) ; au groupe, `isGroupAccountClaimRefusal` rend `false` pour
`vat_payable` et le libellé général est rendu.

**Mutations prescrites** (chacune doit faire rougir au moins un test, constat au Change Log) :
- M1 : retirer la borne `R − 0.01` → le test des trois quarts rougit (le premier règlement prend tout l'impôt
  restant, `0.02` ; le dernier trouve un impôt nul et une base non nulle et est refusé, `base_without_tax`) ;
- M2 : calculer la part sur le **différé initial** et le TTC au lieu du reste → le test chiffré du prorata du reste
  rougit (`0.25` au lieu de `0.24` au second règlement) ;
- M3 : écrire `tax` au lieu de `tax_deferred` sur la ligne du compte différé → le formulaire double l'impôt (test
  du formulaire) ou le rang 6 refuse ;
- M4 : traiter l'escompte en `Encaissee` → le test S2 escompte rougit (impôt déclaré à tort) ;
- M5 : retirer le traitement « groupe de transfert » de l'AC-14 → avertissement de taux présent ;
- M6 : placer les lignes de transfert avant l'écart dans S4 → test AC-9 rouge ;
- M7 : lire le mode de l'année du règlement au lieu du grand livre de la pièce → le test « pièce en convenu réglée
  dans une année en reçu » ou son miroir rougit (C-0-6) ;
- M8 : supprimer la préséance de S2 (laisser une pièce différée suivre 85-5) → le test de préséance rougit (repli
  `code_unusable`, bases C-5-21 écrites) ;
- M9 : faire passer `parts_sans_tva` par `au_prorata` → un test existant de `parts_sans_tva` (deux bases de `50.005`)
  rougit (sur-débit de la nature).

## Tâches

- [x] T0 — Étape 0 : recontrôler au code les interfaces attendues (§ Dépendances) — fonctions de 87-1a (rang 6
  élargi, écriture de vente différée, avoir différé), 85-5 (`write_off_vat_shares` par code, forme additive de `write_off_vat`,
  `write_off_journal_lines`, `VentilationDuSolde` et décision en (6 bis) — préséance de l'AC-11 S2), 85-1 (`sale_vat_lines` ;
  **suppression de `vat_payable_account_for_write`** et des deux `VatPayable`, constatée le 2026-12-17, AC-10), 85-4a
  (compte de TVA due de la validation, jugement de rôle `role_du_compte_de_reglage`) ; lignes citées au Change
  Log ; réaligner les noms.
- [x] T1 — Tests d'abord (unitaires, intégration, API) ; constater qu'ils rougissent.
- [x] T2 — `kesh-core` : `vat_transfert.rs`, `vat::au_prorata` promu `pub`, traitement « groupe de transfert » dans
  `vat_lines.rs` et `vat_form.rs` (AC-14).
- [x] T3 — `kesh-db` : `repositories/vat_transfert.rs` (restes, lignes, point d'entrée `sources_de_transition`),
  orchestration publique `transfert_du_reglement_in_tx` (C-2a-13 ; types `TransfertEcrit`, `ComptesTva`, sujet de garde par (pièce, côté), bras fournisseur en `DbError::Invariant`), accesseur `vat_account_for_transfer` (AC-10 : réécrit
  sur le modèle supprimé par 85-1, rôle jugé ; recréation de `GapAccountRole::VatPayable`,
  `SettlementAccountRole::VatPayable`, bras `(VatPayable, Receivable)`, clé des quatre locales — 85-1 les a retirés), erreur `VatDeferredBalanceInconsistent`
  portant la pièce, branchement S1, S2, S4 ; trois `GroupRefusal` neufs (incohérence, compte de TVA absent, compte
  de TVA retypé ; les deux derniers partagés avec 87-2b).
- [x] T4 — `kesh-api` : branchement S3 (par l'orchestration de `kesh-db`), mappage des erreurs,
  `vat_transfer_account_failed_proposal` (partagée avec 87-2b), `FailedProposal`, refus du groupe (rangs, `RANGS`,
  table du test).
- [x] T5 — Garde lexicale (AC-16).
- [x] T6 — i18n (quatre locales ; sites neufs de `failed-proposal-label.ts`, AC-18 ; `sitesTotal` recompté), manuel
  FR, `docs/api-external.md`, captures (prises à la reprise du 20.12, Dev Agent Record).
- [x] T7 — Mutations M1-M7 ; gate (backend complet : la story touche des dépôts `kesh-db`, exception du ciblage).

## Dev Notes

- **Modules touchés** : `kesh-core` (`accounting/vat_transfert.rs` neuf, `vat.rs`, `vat_lines.rs`, `vat_form.rs`,
  `accounting/mod.rs`) ; `kesh-db` (`repositories/vat_transfert.rs` neuf, `invoice_settlements.rs`,
  `invoice_settlements_write.rs`, `grouped_settlements.rs`, `errors.rs`, `repositories/mod.rs`, tests) ; `kesh-api`
  (`routes/reconciliation.rs`, `routes/reconciliation_group.rs`, `errors.rs`) ; `kesh-i18n` (quatre catalogues) ;
  frontend (`features/reconciliation/failed-proposal-label.ts` et son test, AC-18) ; `docs/`. **Plus de cinq modules** : dérogation ci-dessous.
- **Verrous** : le calcul lit les écritures de la facture déjà verrouillée (`invoices … FOR UPDATE` en tête de chaque
  chemin) ; lecture non verrouillante des lignes (une écriture possédée ne change pas de lignes ; seul un recodage
  d'attributs le pourrait, qui verrouille l'écriture — l'instantané de la transaction suffit, comme
  `sale_receivable_account`). Le compte de TVA due est pris **en verrou partagé** par son accesseur (AC-10),
  **après** le compte d'arrondi et **avant** l'exercice (ordre « arrondi, puis TVA due » des commentaires de `write_off_invoice`,
  `invoice_settlements_write.rs:745-760`) ; les routes S1, S2, S3, S4 (le règlement groupé passe par `accept_batch`, `reconciliation_group.rs:180`, donc par
  `post_accept`, prédicat `is_app_deadlock`) et l'annulation sont déjà rejouées sur interblocage.
- **Lecteurs des lignes d'une écriture de règlement** (étape 0, `grep` de `journal_entry_lines` joint à
  `invoice_settlements` ou lu par `line_order`) : les lecteurs connus filtrent par compte (`sale_receivable_account`,
  `invoice_settlements.rs:809` ; rattachement, `reconciliation_link.rs:152-157`, borné au compte de banque) ou lisent
  par position avant les lignes ajoutées (`difference_account_of`, `grouped_settlements.rs:1607`). Le lecteur
  **fournisseur** (`supplier_difference_account_of`, `:1639`) compte toutes les lignes et lit la dernière : 87-2b
  l'adapte. Tout lecteur qui sommerait toutes les lignes d'une écriture de règlement exclut les lignes codées : les
  lignes de transfert, mais aussi, depuis 85-5, les lignes `tax` et les bases codées (C-5-21) d'un solde codé d'une
  pièce en convenu — elles ne sont plus les seules lignes codées d'une écriture de règlement.
- **Côté et rôle du compte différé** : en client, les lignes différées sont sur un compte `VatPayableDeferred`
  (côté `Vente`) ; une ligne `tax_deferred` d'une facture client sur un compte `VatRecoverableDeferred` →
  `VAT_DEFERRED_BALANCE_INCONSISTENT` (`wrong_side`, C-2a-12). La lecture par (code, côté) est posée ici (AC-6) ;
  87-2b l'emploie : le côté de chaque reste se lit au rôle de son compte différé (`VatPayableDeferred` → `Vente`, cible TVA due ; `VatRecoverableDeferred` → `Achat`,
  cible impôt préalable), un appel de `calculer_transfert` par côté.
- **Ce qui ne change pas** : le reste dû (`amount_due`, sur `invoice_settlements`), `paid_at`, `version`, le lettrage
  `document` (lignes de créance seulement — les lignes de transfert sont sur des comptes de TVA), les frais de rappel.
- **Pas de lecture du réglage de l'année** pour décider du transfert (AC-7, C-0-6) ; le réglage n'est lu que par les
  contrôles de l'Epic 81 sur l'écriture créée, comme pour toute ligne codée.
- **Précédents à suivre** : « le compte se relit sur l'écriture de vente » (15-6a, `sale_receivable_account`,
  `invoice_settlements.rs:809`) ; `FailedProposal` (§ Pattern batch du `CLAUDE.md`) ; refus du groupe
  (`GroupRefusal`, `routes/reconciliation_group.rs:513-561`).

### Dérogation à la règle de splitting

La story touche `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` et la documentation. Elle est déjà le découpage du
kickoff (client ici, fournisseur en 87-2b ; serveur seulement, l'écran n'ajoute que des libellés de refus, AC-18). Le cœur est un module
pur et un module de dépôt ; les quatre branchements sont mécaniques (même appel, même place). Les découper
séparerait le calcul de son seul usage de référence. Risque accepté ; si la revue P1 voit la règle se recycler,
l'orchestrateur sépare « S2 solde » en story propre (proposition, non appliquée).

## Dépendances (recontrôlées à l'étape 0)

- **87-1a** (même epic) : (a) rang 6 élargi : `tax_deferred` d'un code `CH` admis sur `VatPayableDeferred` /
  `VatRecoverableDeferred` et refusé ailleurs, `tax` refusé sur un compte différé ; (b) la validation d'une facture
  datée d'une année en reçu écrit, **par code**, `base_deferred` sur le compte de produit et `tax_deferred` sur le
  compte différé choisi (C-0-3), liées par `vat_group`, **sans** base déclarée sur la ligne `tax_deferred` (sa base est
  dans le groupe) ; un code sans impôt n'a **que** des lignes `base_deferred` ; (c) l'avoir d'une facture différée
  contre-passe ses lignes différées (pas de lignes `tax` sur le compte différé) ; (d) seuls les codes de juridiction
  `CH` sont différés. Si 87-1a pose une base déclarée sur la ligne `tax_deferred` de la vente, la règle de somme de
  l'AC-6 se corrige (la base déclarée d'une ligne qui a sa base dans le groupe ne se retranche pas).
- **87-2b** : réemploie `vat_transfert::calculer_transfert` (`Cote::Achat`), `lignes_de_transfert`, la lecture par
  (code, côté) de `restes_de_la_piece_in_tx`, l'orchestration `transfert_du_reglement_in_tx` (C-2a-13), l'accesseur
  `vat_account_for_transfer` (`DesignatedRole::VatRecoverable`), l'erreur `VatDeferredBalanceInconsistent` portant
  la pièce (`supplierInvoiceId`), `vat_transfer_account_failed_proposal`, les `GroupRefusal` `VatAccountNotConfigured`
  et `VatAccountWrongType`, la clé `reconciliation-failed-vat-transfer-account-recoverable` et le point d'entrée
  `sources_de_transition` ; aucun type propre au client dans le module pur. 87-2b rend `ClaimSubject::claim()`
  par rôle (C-2b-8) : sans effet sur le côté client (`VatPayable` → `Receivable`) ; il crée `GapAccountRole::VatRecoverable`
  et `GapAccountRole::AcquisitionVatPayable` (C-2b-11) et remplace le bras `(SupplierInvoice, _)` de l'orchestration
  (AC-11) et de `restes_de_la_piece_in_tx` (AC-6), qui rendent ici `DbError::Invariant`.
- **87-3a** : remplit `sources_de_transition` (écritures de transition de la pièce et leurs contre-passations) ;
  réemploie `restes_de_la_piece_in_tx` pour proposer la transition reçu → convenu et pour la concordance des comptes
  différés ; une pièce transitionnée convenu → reçu a des restes non vides et se règle donc avec transfert par cette
  story, sans code de plus.
- **Epic 85** (**livré**, repris dans la branche, recontrôlé au code à l'étape 0 du 2026-12-17) : **85-5** —
  `write_off_vat_shares` par code (`vat.rs:303`, sur `au_prorata`, que l'AC-5 promeut), `parts_sans_tva` (`vat.rs:245`,
  au plus fort reste, non touchée), forme **additive** de
  `write_off_vat` (clé facultative `vatCodeId`, C-5-3 de 85-5), `write_off_journal_lines` à lignes `tax` à base
  déclarée et paramètre `bases` (C-5-21), `VentilationDuSolde` et décision en (6 bis) : une pièce différée **ne les
  prend pas** (préséance, AC-11 S2) ; la branche `Eteinte` réemploie `write_off_journal_lines` avec des bases vides ;
  **85-1** — `sale_vat_lines` n'est pas employé pour une pièce différée (le compte différé vient de l'AC-6), et 85-1 a
  **supprimé** l'accesseur `vat_payable_account_for_write`, `GapAccountRole::VatPayable` et
  `SettlementAccountRole::VatPayable` (AC-6/T4 de 85-1, commit `136f6b8a7`) que l'AC-10 fait revivre ; **85-4a** — le
  compte de TVA due écrit par la validation en convenu est celui des réglages (`default_vat_payable_account_id`), dont
  le **rôle** `VatPayable` est jugé par `controler_le_role_de_la_tva_due` (`sale_documents_vat.rs:688`) : le transfert
  écrit sur le même compte et en juge le rôle par la même règle (AC-10).
- **Epic 83** : le formulaire compte une ligne `tax` à base déclarée signée par son côté et ignore les rôles
  différés (vérifié, `vat_form.rs:992`, `:1237`, `:1564`) ; `ventes_anciennes_des_groupes` modifié par l'AC-14.
- **Epic 84** : `VAT_PERIOD_FILED` à la création et à la contre-passation codées (vérifié, `journal_entries.rs:~870`).
- **Epic 86** : aucune dépendance de code. La TDFN en reçu n'est servie ni par l'Epic 86 ni par l'Epic 87 (décision
  du 2026-12-17) : ses pièces restent non codées, sans ligne différée (restes vides) ; la transition de l'art. 107 OTVA
  (ex-86-8, sortie de l'Epic 86) va à un petit epic dédié aux transitions de méthode, après les Epics 86 et 87 (angle
  mort A-2).
- **Epic TVA-4b** : aucune dépendance (le paiement de l'impôt au décompte n'est pas un règlement de facture).
- **Epic 88** : gels de compte (`ACCOUNT_FROZEN`) par `create_in_tx` ; aucun code neuf.

## Choix autonomes et questions produit

- **C-2a-1** — Prorata appliqué au **reste** (`R × réglé / reste dû`), non au différé initial et au TTC : même part en
  arithmétique exacte (annulation, transition et règlement partiel compris), mais l'arrondi de chaque règlement est
  corrigé par le suivant (exemple `0.25 / 0.24` contre `0.25 / 0.25`, AC de test) ; dernier règlement exact par
  construction (AC-2). Alternative écartée : prorata du différé initial plafonné au reste — juste elle aussi, mais
  qui reporte la dérive d'arrondi sur le dernier règlement. *(Validation P1 : le motif d'origine — « faux après
  annulation d'un règlement intermédiaire » — était inexact et la mutation M2 qui s'appuyait sur lui ne pouvait pas
  rougir ; corrigés.)*
- **C-2a-2** — Borne « un centime laissé » sur chaque grandeur avant le dernier règlement (AC-2) : garantit que le
  dernier règlement écrit une ligne de TVA et sa base (une ligne nulle est interdite, une ligne `tax` sans base est
  refusée).
- **C-2a-3** — Le reste se lit au **grand livre** de la pièce (écritures possédées), sans colonne ni table neuve (aucune
  migration), et le mode de l'année du règlement n'est pas lu (C-0-6 appliqué par le grand livre).
- **C-2a-4** — Point d'entrée `sources_de_transition` créé vide par cette story, rempli par 87-3a : pas de dépendance
  inverse au développement (87-2a se développe avant 87-3a).
- **C-2a-5** — L'écart d'un règlement (arrondi, moins ou trop reçu d'un groupe) et les natures « frais » et « arrondi »
  du solde ne corrigent pas la TVA, comme en convenu : la créance est réputée reçue en entier. Seuls escompte et perte
  éteignent le différé.
- **C-2a-6** — Formule du prorata partagée avec `write_off_vat_shares` (DRY) : la fonction existante `vat::au_prorata`
  est promue `pub`, sous son nom et son ordre d'arguments, plutôt qu'une `prorata_au_centime` neuve à côté.
  `parts_sans_tva` n'y passe pas (répartition au plus fort reste, M-1 de 85-5). *(Amendé à la remédiation de la passe
  ciblée P1 du 2026-12-17 : le choix disait « extraite (`prorata_au_centime`) » et l'étape 0 y avait ajouté
  `parts_sans_tva`, à tort.)*
- **C-2a-7** — Transfert et reclassement dans **un groupe par part** (les deux lignes du même code dans le même
  groupe), lignes ajoutées en fin d'écriture (AC-9).
- **C-2a-8** — Un groupe de transfert est traité comme une contre-passation pour les avertissements de taux (AC-14).
- **C-2a-9** — Le refus `409 VAT_DEFERRED_BALANCE_INCONSISTENT` : refus de certitude (Kesh ne peut pas écrire un
  transfert juste), non un avertissement.
- **C-2a-10** — Deux modules purs de `kesh-core`, au lieu d'un : `vat_received` (87-1a : mode de l'année, rôles
  différés, choix du compte différé, validation) et `vat_transfert` (cette fiche : calcul du transfert et ses
  incohérences), que 87-2b et 87-3a réemploient sous ce nom. Motif : la fiche 87-1a plaçait le calcul du transfert dans
  `vat_received` (AC-1, C-1a-1, Dépendances), les fiches 87-2b et 87-3a nomment `vat_transfert` ; deux fichiers aux
  responsabilités distinctes valent mieux qu'un module de deux objets, et le second peut appeler le premier
  (`role_differe`, `role_ordinaire`). Le module pur `vat_transfert` porte le calcul et ses incohérences ; la lecture
  des restes au grand livre vit dans le module de dépôt homonyme (`repositories/vat_transfert.rs`, AC-6). 87-1a s'est réalignée depuis (son AC-1 renvoie à `vat_transfert` et à ce
  choix) ; C-0-5 tient : le calcul du transfert vit dans un seul module pur.
- **C-2a-11** — Accesseur unique du compte de TVA due ou d'impôt préalable d'un transfert, paramétré par
  `DesignatedRole` et lu **en verrou partagé** (AC-10), fourni par 87-2a et réemployé par 87-2b et 87-3a — dans
  `kesh-db` seulement, à travers l'orchestration de C-2a-13 pour les chemins de `kesh-api` ; l'accesseur
  `vat_payable_account_for_write` que 85-1 supprime n'est pas la source. Alternative écartée : `FOR UPDATE` comme le
  solde (sérialise tous les règlements sur le compte de TVA).
- **C-2a-12** — Un reste du côté `Achat` sur une **facture client** (recodage manuel d'une ligne différée vers un
  compte `VatRecoverableDeferred`) est un refus de certitude, motif `wrong_side`, plutôt qu'un transfert vers l'impôt
  préalable : une vente ne fait pas naître d'impôt préalable. La lecture par (code, côté), posée pour 87-2b
  (acquisition, C-2b-7), ne fait donc pas de `several_deferred_accounts` un refus entre côtés.
- **C-2a-13** — **Une fonction publique d'orchestration** (`vat_transfert::transfert_du_reglement_in_tx`) appelée par
  les quatre chemins : restes, calcul, compte de TVA (mémorisé pour un groupe, un par rôle), garde du compte soldé (sujet par pièce et côté, AC-11), lignes, audit.
  Motifs : `DesignatedRole`, et donc l'accesseur de l'AC-10, sont `pub(in crate::repositories)`, alors que S3 vit dans
  `kesh-api` ; et quatre copies du même enchaînement seraient la duplication que la règle DRY interdit. Alternative
  écartée : rendre `DesignatedRole` public (il désigne un champ des réglages, son `match` est interne aux dépôts).
  Les refus du compte de TVA prennent une forme partagée avec 87-2b (AC-12 : `vat_transfer_account_failed_proposal`,
  `GroupRefusal::VatAccountNotConfigured`, `GroupRefusal::VatAccountWrongType`, `details.context = "vat_transfer"`),
  libellée par le frontend sans le remède « choisissez « Aucune » » de 82-5a (AC-18).
- **C-2a-14** *(revue de code P1, H-1)* — **Une pièce différée qui porte encore un règlement groupé** (un règlement
  antérieur au groupe annulé depuis) : refus de certitude `409 VAT_DEFERRED_BALANCE_INCONSISTENT`, motif
  `grouped_settlement` (remède : défaire le rapprochement du groupe), plutôt qu'un refus de l'annulation du règlement
  antérieur en amont. Motifs : les lignes de transfert d'une écriture de groupe ne s'attribuent pas à une facture ; le
  refus en amont toucherait aussi les factures en convenu, que la story ne doit pas changer (AC-7). Une pièce sans
  ligne différée se règle comme avant.
- **Q-2a-1** — **Escompte et perte en reçu** : la conception dit « la même règle vaut pour les soldes ». Tranché : la
  part escomptée ou perdue n'est jamais reçue, sa TVA ne naît pas — le différé s'éteint sans rien déclarer (pas de 235
  en reçu) ; frais bancaires et reste d'arrondi sont réputés reçus (transfert). **Confirmé par le décideur TVA,
  19.12 (C-0-27).**
- **Q-2a-2** — **Taux du transfert** : celui de la facture (TVA facturée), même si le taux légal a changé entre la
  facture et le paiement ; le formulaire le classe au chiffre ancien (AC-14). Tranché ainsi.
- **Q-2a-3** — **Fin d'assujettissement** avec créances ouvertes en reçu (A-1) : la TVA devrait être décomptée à la fin
  ; Kesh refuse le règlement au lieu de le proposer. Tranché : angle mort écrit, issue au développement ; une
  transition « fin d'assujettissement » relèverait d'un epic suivant.

## Notes de version

- ⚠️ **Contre-prestations reçues** : le règlement d'une facture écrite en rôles différés (année réglée en
  contre-prestations reçues) écrit, dans son écriture, le transfert de la TVA de chaque code du compte différé vers le
  compte de TVA due, au prorata du montant réglé ; le dernier règlement solde exactement le différé. Escompte et perte
  éteignent le différé sans déclarer de TVA. Les annulations contre-passent le transfert. ⚠️ Contrat de l'API (années
  en reçu seulement) : lignes codées dans les écritures de règlement, refus `409 VAT_DEFERRED_BALANCE_INCONSISTENT`,
  `VAT_PERIOD_FILED` possible sur un règlement et son annulation. Rien ne change en convenu.

## Change Log

- 2026-12-10 — Fiche créée (agent de fiche, mode non interactif). Statut `drafted`.
- 2026-12-10 — Cohérence avec 87-2b (même agent) : `restes_de_la_piece_in_tx(PieceRef)` au lieu d'une fonction propre aux factures client ; lecteurs des lignes de règlement et côté du compte différé aux Dev Notes.
- 2026-12-10 — Cohérence avec 87-3a (même agent) : solde d'une pièce transitionnée reçu → convenu renvoyé à l'AC-10 de 87-3a.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B). **0 CRITICAL, 0 HIGH, 6 MEDIUM, 9 LOW** avant remédiation ; aucun ne vient d'une remédiation (première passe : tous viennent de la fiche d'origine). MEDIUM remédiés : (1) **AC-10** — l'accesseur `vat_payable_account_for_write`, sur lequel la fiche et 87-2b, 87-3a s'appuyaient, est **supprimé par 85-1** (T4) ; la fonction paramétrée par rôle `vat_account_for_transfer` est fournie ici (C-2a-11), en **verrou partagé** et non `FOR UPDATE` (sérialisation de tous les règlements sur le compte de TVA) ; (2) **C-2a-1 et AC-2** — le motif « faux après annulation » était inexact (le prorata du reste et celui du différé initial sont égaux en arithmétique exacte, ils ne diffèrent qu'à l'arrondi) et la mutation M2 prescrite ne pouvait pas rougir : exemple chiffré `10.00 / 0.74 / 3.33 + 3.33 + 3.34` (`0.25 / 0.24 / 0.25` contre `0.25 / 0.25 / 0.24`), M2 et le test « annulé au milieu » réécrits ; (3) **M1** — le test des « trois tiers » n'exerce pas la borne `R − 0.01` (0,01 chaque fois, sans borne) : remplacé par le cas des trois quarts (`R = 0.02`, part brute `0.02` ramenée à `0.01`) ; (4) **forme « v2 » de `write_off_vat`** : 85-5 a retenu une forme **additive** (C-5-3), non un objet versionné ; T0, AC-11, tests, Dépendances alignés ; (5) **nom du module** : 87-1a loge le calcul du transfert dans `vat_received`, 87-2b et 87-3a nomment `vat_transfert` — C-2a-10 tranche (deux modules), 87-1a à réaligner ; (6) **AC-12 et AC-18** — le message `{ $code }` ne pouvait pas être construit (le mappage de `errors.rs` n'a pas accès à la base) : `details.vatCode` ajouté. LOW remédiés : citations périmées (`vat_lines.rs:299 → :438`, `:469 → :608`, création du groupe `:868 → :869`) ; test du formulaire par la fonction pure tant que `ConsiderationNotServed` n'est pas levé (C-0-10) ; définition du « groupe de transfert » étendue au groupe d'extinction (ligne `tax_deferred` à base déclarée) ; angle mort **A-5** (cumul d'arrondis au dernier règlement, fenêtre du formulaire pour l'ancien taux) ; actions d'audit de S3 nommées (`reconciliation.accepted`, `invoice.paid` / `invoice.partially_settled`) ; « quatre motifs » du calcul pur ramenés à trois (le quatrième est jugé par le dépôt) ; AC-18 (aucun site frontend neuf, `sitesTotal` inchangé, vérifié) ; AC-21 (test `NotFound` sur facture d'une autre société) ; rejeu sur interblocage de S4 vérifié (par `accept_batch`). Statut laissé `drafted` (MEDIUM rendus : une seconde passe, autre modèle, est requise). Le prompt de la passe est versionné : `87-2a-validation-prompt-p1.md`.
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle A, lentille : la remédiation de la P1, `516d645de`, et les reprises croisées). **0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW** avant remédiation ; **trois MEDIUM viennent de la remédiation de la P1** (recyclage : M-1, M-3, M-4), deux de la fiche d'origine, révélés par les reprises de 87-2b P1 (M-2, M-5). MEDIUM remédiés : (M-1) **visibilité** — `DesignatedRole` est `pub(in crate::repositories)` ; S3 vit dans `kesh-api` et ne pouvait pas appeler `vat_account_for_transfer(…, DesignatedRole)` : orchestration publique unique `vat_transfert::transfert_du_reglement_in_tx` appelée par les quatre chemins (AC-10, AC-11, C-2a-13, T3, T4) ; (M-2) **refus du compte de TVA en S3 et S4** — `accept_one_invoice` n'a aucun bras pour `ConfigurationRequired` ni `DesignatedAccountsWrongType` (repli `DATABASE_ERROR`, `reconciliation.rs:~3371-3377`, `:~2690` ; vérifié : pas de traduction en `BANK_ACCOUNT_NOT_CONFIGURED` côté client, ce défaut est fournisseur, `:~3892`), et une `DbError` dans `settle_client_inner` annulerait toute la requête : `vat_transfer_account_failed_proposal` et deux `GroupRefusal` partagés avec 87-2b (`VatAccountNotConfigured`, `VatAccountWrongType`), `details.context = "vat_transfer"` (AC-12, tests) ; (M-3) **AC-18** — la P1 affirmait « aucun site frontend neuf, `sitesTotal` inchangé, vérifié » : faux, le `failed[]` et les refus du groupe sont libellés par `failed-proposal-label.ts` (`reconciliation-failed-vat-period-filed`, `:~444`) ; les libellés existants de `CONFIGURATION_REQUIRED` (82-5a) proposent « choisissez « Aucune » comme code TVA », faux ici ; sites neufs prescrits, `sitesTotal` relevé et recompté, tests Vitest ; (M-4) **`GapAccountRole::VatPayable`** — 85-1 (AC-7) retire la variante, ses bras et sa clé serveur s'il n'en reste aucun constructeur ; l'AC-10 ne disait que « à vérifier » : la story la rétablit si elle a disparu (variante, mappeurs, quatre locales, test) ; (M-5) **reprises de 87-2b P1** — restes lus par **(code, côté)** (côté au rôle du compte différé), `several_deferred_accounts` limité à un même côté, motif neuf `wrong_side` pour un reste `Achat` sur une facture client (C-2a-12), `DbError::VatDeferredBalanceInconsistent` portant la pièce (`invoiceId` ou `supplierInvoiceId`) ; Dev Notes alignées. LOW remédiés : M1 décrit par son vrai symptôme (refus `base_without_tax` au dernier règlement) ; « arrondit à zéro » étendu à la borne (AC-2) ; ordre des refus avec l'exercice (AC-12) ; branche « généralise » remplacée par « fonction neuve à côté » si l'ancien accesseur existe encore (AC-10) ; AC-7 nuancé par la lecture d'audit de `sources_de_transition` (reprise 87-3a) ; C-2a-10 (restes au dépôt, 87-1a déjà réalignée, C-0-5 tenu) ; `ClaimSubject` par rôle (C-2b-8) sans effet côté client, écrit à l'AC-10 et aux Dépendances. Vérifiés justes : exemple chiffré du prorata du reste (`0.25 / 0.24 / 0.25` contre `0.25 / 0.25 / 0.24`, arrondi demi loin de zéro, `money.rs:66`), cas des trois quarts (`0.015` → `0.02`, ramené à `0.01`), verrou partagé de la validation (`company_invoice_settings.rs`, `LOCK IN SHARE MODE`), forme additive de `write_off_vat` (85-5, C-5-3), `details.vatCode`, citations `vat_lines.rs:438`, `:608`, `grouped_settlements.rs:869`, `reconciliation.rs:3654`, `:3674`. Taux en « 8,1 % » et règle d'interface : conformes (aucun formulaire ni dialogue neuf). Signal de splitting déclaré : recyclage sur l'AC-10 (accesseur) et l'AC-18, sévérité en baisse (6 → 5 MEDIUM) ; aucun découpage appliqué. Statut laissé `drafted` (MEDIUM rendus : une passe de plus est requise). Prompt versionné : `87-2a-validation-prompt-p2.md`.
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C, lentille : la remédiation de la P2, `702987282`, et les reprises croisées qui la visent). **0 CRITICAL, 0 HIGH, 3 MEDIUM, 3 LOW** avant remédiation. **Un MEDIUM vient de la remédiation de la P2** (recyclage, AC-12 et AC-18 : M-1) ; M-2 et M-3 sont des reprises croisées que la P2 n'a pas appliquées (fiche d'origine) ; L-1 à L-3 sont de la fiche d'origine. MEDIUM remédiés : (M-1) **forme du refus `DESIGNATED_ACCOUNT_WRONG_TYPE`** — la P2 écrivait `details { accounts: [...] }` et `details.accounts[0]` ; la réponse HTTP et le `failed[]` portent `details.rejected[]` (`{ accountId, accountNumber, setting, expectedType, actualType }`, `WrongTypeDesignatedAccounts::details`, `crates/kesh-db/src/errors.rs`) ; AC-12 et AC-18 corrigés. (M-2) **`lignes_de_transfert`** — reprise de 87-3a P3 non appliquée : `compte_tva_id` est désormais `Option<i64>`, `None` quand aucune part imposée `Encaissee` n'existe (AC-8), cohérent avec AC-11 (lecture du compte « au besoin »). (M-3) **`restes_de_la_piece_in_tx`** — reprise de 87-2b P2 non appliquée : signature `tx: &mut MySqlConnection` (AC-6) et distinction « vide » / « reste nul » par `RestesDifferes` (AC-6, lecteurs de 87-2b et 87-3a). LOW remédiés : (L-1) références « le fichier d'epic cite 85-4 » (l. 7-8, Dépendances) périmées — le fichier d'epic dit 85-5 à sa ligne 89 ; (L-2) AC-18, choix de la clé `CONFIGURATION_REQUIRED` payable / recouvrable par `details.role` écrit ; (L-3) homonymie `vat_transfert` (module pur de `kesh-core` et module de dépôt de `kesh-db`) : chemin complet écrit à AC-11. Vérifiés justes (lecture au code, `grep -nF`) : visibilité de `DesignatedRole` (`company_invoice_settings.rs:986`, `pub(in crate::repositories)`) ; repli `DATABASE_ERROR` de `accept_one_invoice` (`reconciliation.rs:3371-3377`) et de `claim_account_failed_proposal` (`:2692`) ; `BANK_ACCOUNT_NOT_CONFIGURED` fournisseur (`:3892`) ; `GapAccountRole::VatPayable` présent (`invoice_settlements.rs:825`), donc le rétablissement d'AC-10 n'a pas lieu ; `failed-proposal-label.ts` sans `DESIGNATED_ACCOUNT_WRONG_TYPE`, repli « Refus non reconnu » (`:861`), `vatAccountLabel` (`:871`) ; « choisissez « Aucune » comme code TVA » dans `reconciliation-failed-vat-account-payable` (`messages.ftl:5705`) ; `RANGS = 30` (`reconciliation_group.rs:1097`). Signal de splitting **déclaré** (P2, rule : un défaut né de l'AC-12, refus partagés) : M-1 en est un ; pas de découpage appliqué. Statut laissé `drafted` (MEDIUM rendus). Reprise de 87-2b P4 (C-2b-10), appliquée dans la même passe : `transfert_du_reglement_in_tx` ne mémorise plus un seul compte de TVA mais `comptes_tva: &mut ComptesTva`, un compte par rôle (`VatPayable` ici, `VatRecoverable` pour 87-2b), AC-11 ; « restes vides » d'AC-7 gardé (il désigne l'absence de ligne différée, distinct du reste nul, AC-6) et précisé. Prompt versionné : `87-2a-validation-prompt-p3.md`.
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B, lentille : la remédiation de la P3, `0ab7d6184`, et les reprises croisées). **0 CRITICAL, 0 HIGH, 2 MEDIUM, 3 LOW** avant remédiation ; aucun MEDIUM ne vient de la remédiation de la P3 (pas de recyclage : M-1 est une reprise de 87-2b P5 arrivée après la P3, M-2 un défaut de la fiche d'origine). Remédiation de la P3 vérifiée juste au code : `details.rejected[]` (`WrongTypeDesignatedAccounts::details`, `crates/kesh-db/src/errors.rs:1349-1366`, mappage `crates/kesh-api/src/errors.rs:8641`), `compte_tva_id: Option<i64>` cohérent avec AC-10 et AC-11, `&mut MySqlConnection` compatible avec `Transaction` et l'accesseur `conn`, `ComptesTva`, citations `company_invoice_settings.rs:899`, `:986`. MEDIUM remédiés : (M-1) **garde du compte soldé par (pièce, rôle)** — reprise de 87-2b P5 (C-2b-11) : l'orchestration partagée ne disait que « sa garde » ; elle choisit désormais son sujet (`VatPayable` client ; `VatRecoverable` ou `AcquisitionVatPayable` fournisseur), appelle le calcul et les lignes une fois par côté ; AC-10, AC-11, T3. (M-2) **`Transfert` sans `issue`** — `lignes_de_transfert` distingue part `Encaissee` et `Eteinte` (AC-8) mais ne recevait ni l'une ni l'autre information : `issue` ajoutée à `Transfert` (AC-1). LOW remédiés : (L-1) AC-7 précisé pour le reste nul (reprise 87-2b P4 « vides → nuls » : le vide et le nul ne donnent ni part ni lecture) ; (L-2) `TransfertEcrit` et `ComptesTva` définis, `tx: &mut MySqlConnection` à l'orchestration (AC-11) ; (L-3) AC-12 : `role` de `details` déduit du réglage de l'erreur, tableau d'un élément pour le refus de groupe. Grep des valeurs : `compte_tva` (plus aucun `Option<i64>` mémorisé), `details.accounts`, `85-4`, `/home/` : aucun résidu ; taux « 8,1 % » et règle d'interface : conformes (aucun formulaire). Signal de splitting : néant (sévérité en baisse 5 → 3 → 2). Statut laissé `drafted` (MEDIUM rendus). Prompt versionné : `87-2a-validation-prompt-p4.md`.
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle A, lentille : la remédiation de la P4, `d80c77a81`, et les reprises croisées). **0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW** avant remédiation ; L-1, L-2, L-4 sont des résidus de la remédiation de la P4, L-3 un test manquant de la P4, L-5 de la fiche d'origine. LOW remédiés : (L-1) le `match (pièce, rôle)` exhaustif de l'AC-11 nommait des variantes que seule 87-2b crée (`GapAccountRole` n'a aujourd'hui que `Rounding`, `WriteOffNature`, `VatPayable`, `DunningFeeIncome`, `invoice_settlements.rs:825-835`) : `match (pièce, côté)`, bras client seul, `(Invoice, Achat)` et `(SupplierInvoice, _)` en `DbError::Invariant`, de même `restes_de_la_piece_in_tx(SupplierInvoice)` jusqu'à 87-2b (AC-6, AC-10, AC-11, T3, Dépendances) ; (L-2) AC-10 : `AcquisitionVatPayable` → `Payable` (C-2b-11) ; (L-3) test unitaire du reste nul (AC-7) ; (L-4) C-2a-13 : compte par rôle et sujet de garde ; (L-5) `role: vatPayable` → `vat_payable` (`SettlementAccountRole::as_str`, `crates/kesh-db/src/errors.rs:3337`), l. 231 et 485. Remédiation de la P4 vérifiée juste au code et contre 87-2b (C-2b-10, C-2b-11). Grep des valeurs : `vatPayable`, `les autres rôles`, `(pièce, rôle)` : aucun résidu. Taux « 8,1 % » et règle d'interface : conformes. Aucun MEDIUM : statut passé à `ready-for-dev`. Prompt versionné : `87-2a-validation-prompt-p5.md`.
- 2026-12-17 — **Étape 0 du développement : réalignement sur les Epics 104 et 85** (reprises `8fc4dc290`, `a3e000764`,
  tête `ca6d3c0db`), sur le rapport de relecture de l'étape 0 (hors dépôt) ; chaque point vérifié au code avant d'être
  appliqué. **Appliqués** : (H1) **préséance du solde** : une pièce différée (reste non nul) prend le chemin de cette
  story, sans `VentilationDuSolde`, sans lecture `sale_vat_lines`, sans `decider_codage_diminution`, sans bases C-5-21 ni
  `untaxed_part` (sinon, `TaxDeferred` entré dans `SALE_VAT_LINE_ROLES` par 87-1a, le solde replierait `code_unusable`
  et déclarerait une diminution d'un chiffre jamais déclaré) ; reste nul et vente différée → 87-3a AC-10 ; restes vides
  → 85-5 inchangé ; audit (`write_off_vat`, `vatWarnings` absent) — AC-11 S2, test neuf ; (M1) A-2 : la transition de
  l'art. 107 OTVA est **hors epic** (décision du 2026-12-17 : petit epic des transitions de méthode après les Epics 86
  et 87), `ResteSansImpot` ne cite plus la TDFN en reçu (non servie, restes vides), Dépendances « Epic 86 » réécrites ;
  (M2) l'accesseur juge aussi le **rôle** (`VatPayable` / `VatRecoverable`) par la règle de
  `vat_lines::role_du_compte_de_reglage` (85-4a), refus `DesignatedAccountsWrongType` à `expectedRole` / `actualRole` ;
  forme des `details` (S1, S3, `GroupRefusal::VatAccountWrongType { …, role }`) alignée sur
  `WrongTypeDesignatedAccounts::details` ; libellé `failed[]` d'un refus de rôle (clé
  `reconciliation-failed-designated-account-wrong-role`) — AC-10, AC-12, AC-18, tests ; (L1) branche conditionnelle de
  l'AC-10 réglée : 85-1 a supprimé l'accesseur et les deux `VatPayable` (commit `136f6b8a7`) — l'accesseur se réécrit
  sur son modèle (en verrou partagé), et **87-2a recrée `GapAccountRole::VatPayable`, `SettlementAccountRole::VatPayable`
  (`vat_payable`), le bras `(VatPayable, Receivable)` et la clé `error-settlement-vat-payable-account-is-receivable`**,
  noms coordonnés avec 87-2b (AC-7 de 87-2b : elle ajoute `VatRecoverable`, `AcquisitionVatPayable` et le bras
  `(VatPayable, Payable)`) ; (L2) A-5 : `tolerance_base_par_taux` fondue dans `vat_lines::tolerance_tva`
  (`vat_lines.rs:984`) ; (L3) `prorata_au_centime` couvre aussi `parts_sans_tva` (`vat.rs:245`) ; la phrase « les lignes
  de transfert sont les seules lignes codées d'une écriture de règlement » corrigée (solde codé de 85-5) ; (L4) lignes
  recitées à la tête (`invoice_settlements.rs:646`, `invoice_settlements_write.rs:1443`, `:1618`, S1 à S3, D1, D2) ;
  (L5) annulations : `VAT_PERIOD_FILED` déjà annoncé par `settlement_cancellation.rs` (`rang_periode_tva_deposee`
  `:282`) — cité, constaté par un test, aucun code neuf. Reprises croisées appliquées : S4 traduit la garde du compte
  soldé en `GroupRefusal::ClaimAccount` (depuis 87-2b P7) ; « le fichier d'epic dit 85-4 » retiré de l'en-tête ;
  citations `invoice_settlements.rs:825` et `errors.rs:3337` remplacées (`:1209-1217`, `:3544`). **Écartés** : aucun.
  **Choix neuf sans effet produit** : clé `reconciliation-failed-designated-account-wrong-role` (un texte de rôle
  distinct du texte de type, AC-18). **Question produit** : aucune. Statut inchangé : `ready-for-dev`.
- 2026-12-17 — **Étape 0 : remédiation de la passe ciblée P1** (rapport `87-2a-etape0-ciblee-p1`, hors dépôt : 0
  CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW ; plus le point F3 de la passe ciblée de 87-3a), chaque point vérifié au code avant
  d'être appliqué. **Appliqués** : (M1) AC-5 : `au_prorata` (`vat.rs:202-208`, privée, appelée `:223`, `:314`, `:320`)
  est **promue `pub`** sous son nom et son ordre d'arguments (le nom qu'emploie 87-3a) ; `parts_sans_tva` retirée de
  l'AC-5, du Contexte, de T2, de C-2a-6 (annoté), des tests et des Dépendances — elle répartit au plus fort reste
  (`vat.rs:245-288`, test des deux bases de `50.005`, `:609-620`) et l'arrondi unitaire rouvrirait le M-1 de 85-5 ;
  l'entrée précédente (L3 : « `prorata_au_centime` couvre aussi `parts_sans_tva` ») était fausse à sa date ; M9 ajoutée ;
  (M2) AC-18 : branche `failureRole === 'vat_payable'` et `failureClaim === 'receivable'` dans `case
  'SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT'` (`failed-proposal-label.ts:748-773`), clé
  `reconciliation-failed-vat-payable-account-is-claim-account` (nom de 87-2b, C-2b-12), quatre locales, `sitesTotal`,
  Vitest ; au groupe, `isGroupAccountClaimRefusal` (`:309-316`) rend `false` et le libellé général porte la branche ;
  (F3, passe de 87-3a) S2, pièce transitionnée reçu → convenu : compte et rôle `tax` lus sur la ligne de l'écriture de
  transition (87-3a AC-10), jamais les réglages ; (L1) citations recitées (`invoices.rs:5568`, `:5606` ;
  `reconciliation_cancel.rs:1009`, `:1035`, `:1244` ; `routes/invoices.rs:2022` ; `reverse_owned_in_tx`
  `journal_entries.rs:4119` sur `reverse_in_tx_inner` `:4700`, `:4817`, `:4862-4885` ; `document_owners` `:3728` ;
  `controle_tva_requis` `vat_lines.rs:516`, `avertissements_du_groupe` `:686`, rang 6 `~:623-653` ; `vat_form.rs:992`,
  `:1237`, `:1564`, `:1549`, `:1565`, `:1586` ; audits `invoice_settlements_write.rs:526`, `:528`, `:1111`,
  `routes/reconciliation.rs:3797`, `:3817`, `:3819` ; `credit_notes.rs:560-580` ; `sale_receivable_account` `:809` ;
  `api-external.md:509`) — l'entrée précédente les annonçait recitées, à tort pour celles-là ; (L2) S2 `Eteinte` : parts
  éteintes passées à `write_off_journal_lines` comme `PartDeSolde` (compte différé, `TaxDeferred` à base déclarée),
  `bases_codees` vide, `lignes_de_transfert` non appelée, mêmes `VatRateShare` pour `write_off_vat_json` ; (L3) ordre
  propre à S2 : refus de la lecture des restes à l'étape 5, avant le compte d'arrondi (AC-11, AC-12), test ; (L4)
  accesseur : comparaison pure extraite de `role_du_compte_de_reglage` (`vat_lines.rs:470-482`, lecture non
  verrouillante `find_by_id_in_company`), rôle lu dans la requête verrouillante de l'accesseur ; (L5) S2 : reste nul et
  vente sans ligne différée → 85-5 tel quel ; (L6) M8 (préséance) et le scénario « pièce en convenu réglée dans une année
  en reçu » avec son miroir ; (L7) A-1 « ligne codée » (base du reclassement comprise), A-2 « TDFN et taux
  forfaitaire », `tax` comme `tax_deferred`. **Écartés** : aucun. **Choix neufs** : aucun (C-2a-6 amendé). Statut
  inchangé : `ready-for-dev`.
- 2026-12-19 — **Étape 0 du développement : LOW des passes ciblées** (rapport `87-2a-etape0-ciblee-p2`, hors dépôt),
  chaque point lu au code : (L-1) S2 transitionnée — rôle **exactement** `tax` (`== VatLineRole::Tax`, jamais
  `is_tax()`, vrai aussi pour `tax_deferred` : `vat_lines.rs`, `fn is_tax`) sur l'écriture de transition **vivante**
  (87-3a AC-10) ; (L-2) champs `LineVat { code_id, role, group, base_amount }` (`vat_lines.rs:105-116`) ; (L-3)
  `au_prorata` : précondition `total ≠ 0` à la charge de l'appelant, écrite au doc-comment ; le test porte sur
  l'arrondi, la part du tout et le montant nul (AC-5).
- 2026-12-19/20 — **Développement** (modèle A, mode non interactif). Statut `review`. Détail au Dev Agent Record.
- 2026-12-21 — **Remédiation de la revue de code P1** (rapport `87-2a-review-p1`, hors dépôt : 0 CRITICAL, 1 HIGH,
  2 MEDIUM, 7 LOW), chaque prémisse vérifiée au code avant d'être appliquée ; commit de code `dc13dc286`.
  (H-1) confirmé : `settlement_cancel_head` n'a aucun motif « règlement groupé », un règlement antérieur au groupe
  s'annule seul, et la lecture des restes rendait `Invariant` pour toute facture, convenu comprise. Correctif : une
  écriture de groupe n'entre pas dans les restes et n'est jugée qu'après la lecture ; convenu (restes vides) : règlement
  d'avant ; reçu : `409 VAT_DEFERRED_BALANCE_INCONSISTENT`, motif neuf `grouped_settlement`
  (`MotifIncoherence::GroupedSettlement`), choix **C-2a-14** ; AC-6 et doc-comment corrigés ; tests
  `h1_convenu_le_groupe_ne_bloque_pas_le_reglement`, `h1_recu_le_groupe_rend_un_refus_de_certitude` (S1 409, S3
  `failed[]`) ; mutation M-H1 (rendre `Invariant`) → les deux tests qui lisent le refus rougissent. (M-1) confirmé, et
  **plus large que rapporté** : le formulaire ne voyait pas non plus la ligne `tax_deferred` (la lecture ne rend que
  `base` et `tax`), si bien que `RATE_OF_OTHER_PERIOD` sortait aussi (constaté par le test d'intégration de l'AC-14
  avant correction) ; correctif : marqueur posé par les dépôts (`EXISTS` sur la ligne `tax_deferred` à base déclarée du
  groupe) — `TvaDeLaLigne::groupe_de_transfert` (concordance, groupe sauté dans `ecarts_base_fois_taux`) et
  `LigneCodeeLue::est_groupe_de_transfert` (formulaire, traité comme une contre-passation) ; mutation M-1 (marqueur
  ignoré par la concordance) → `ac14_…` et `a5_…` rougissent. (M-2) tests écrits : S3 exact, S3 avec écart d'arrondi,
  S3 avec frais de rappel, refus du groupe (`wrong_side`, TVA due = créance, requête en `200`, rien d'écrit), AC-14 en
  intégration (formulaire 2024 : chiffre 302 à 7,7 %, aucun `RATE_OF_OTHER_PERIOD` ; concordance `balanced`), A-5 constat
  (quatre règlements partiels : différé soldé, 7.70 au taux ancien, concordance équilibrée) ; aucun défaut de plus révélé.
  Le « règlement hors de la fenêtre du formulaire » (A-5 (ii)) n'est pas monté : il demande une version du formulaire
  sans le chiffre ancien, absente du jeu de chiffres de test ; reste un angle mort écrit. (L-1) manuel : puce R310/R311
  amendée pour le reçu, ligne de refus `grouped_settlement`. (L-2) message `invoices-settlement-vat-deferred-inconsistent`
  rendu neutre (« la TVA de ce règlement ») avec le remède du groupe, quatre locales et repli ; le libellé d'écran
  « TVA corrigée » d'un solde éteint : hors périmètre, issue proposée. (L-3) aiguille `vat_transfert::transfert_d`.
  (L-4) lecture des codes bornée par `company_id` ; test `l4_une_ecriture_d_une_autre_societe_ne_compte_pas`. (L-5)
  `l5_s3_convenu_et_de_rapprochement`. (L-6) déjà en issue. (L-7) remédiation faite à l'outil d'édition seulement.
  Contrat (`grouped_settlement` aux deux listes des motifs). Règle d'audit de l'Epic 110 : sans objet (aucun écrivain
  neuf). **Gates au commit `dc13dc286`** : fmt, clippy workspace verts ; nextest complète (`final4`) **9489/9489**, 32
  ignorés ; `front.sh 2a final4` vert ; E2E partiel (`e2e-final4`, cinq specs) **10 passés**.
- 2026-12-21 — **Remédiation de la revue de code P2** (rapport `87-2a-review-p2`, hors dépôt : 0/0/0/7 ; H-1, M-1 et
  C-2a-14 jugés justes), sept LOW en un lot, chaque prémisse lue au code ; commit de code `2a603aa70`. (L-P2-1)
  `reconciliation-failed-vat-deferred-inconsistent` (quatre locales) et son repli (`failed-proposal-label.ts`) donnent le
  remède du groupe (défaire le rapprochement groupé) ; le test de parité fr-CH relit la clé. (L-P2-2, production) les
  `details` du refus `grouped_settlement` portent le premier code et ses restes **hors règlement groupé**, sens écrit au
  contrat et au doc-comment ; l'absence de code d'une pièce différée rend désormais `DbError::Invariant` explicite (plus
  de retour `Ok` silencieux) ; test : `h1_recu_…` asserte `vatCode = VR`, `taxRemaining = 5.20`, `baseRemaining =
  200.00` ; mutation (impôt du refus mis à zéro) → ce test rougit. (L-P2-3) test pur
  `un_groupe_de_transfert_n_est_pas_un_ecart_base_fois_taux` (même groupe : écart sans marqueur, aucun avec).
  (L-P2-4) `ac14_…` asserte la base 100 de la ligne au taux ancien et le chiffre 200 = 100. (L-P2-5) AC-15/A-5 : (ii)
  « non testé, angle mort écrit ». (L-P2-6) manuel : l'annulation d'un règlement antérieur à un règlement de plusieurs
  factures bloque la facture tant que le groupe existe, remède écrit. (L-P2-7) puce R310/R311 réécrite par mode (convenu,
  reçu) ; messages allemands allégés (« Korrigieren Sie zuerst … oder heben Sie ihren Sammelabgleich auf »). Deux LOW
  touchent la production (L-P2-1 texte, L-P2-2) : passe ciblée à suivre. **Gates** (au commit `2a603aa70`) : fmt,
  clippy workspace verts ; nextest ciblée (`remed3` : `vat_transfert_client_e2e`, `textes_coherents`, concordance et
  transfert de `kesh-core`, `vat_transfert` de `kesh-db`) **154/154** ; `front.sh 2a remed3` vert (gardes i18n comprises).
  Le gate complet sera celui d'intégration.

## Dev Agent Record

### Fichiers

Neufs : `crates/kesh-core/src/accounting/vat_transfert.rs`, `vat_transfert_tests.rs` ;
`crates/kesh-db/src/repositories/vat_transfert.rs` ; `crates/kesh-api/tests/vat_transfert_client_e2e.rs`.
Modifiés : `kesh-core` (`accounting/mod.rs`, `vat.rs`, `vat_lines.rs`, `vat_lines_tests.rs`, `vat_form.rs`,
`vat_form_tests.rs`) ; `kesh-db` (`errors.rs`, `repositories/mod.rs`, `company_invoice_settings.rs`,
`invoice_settlements.rs`, `invoice_settlements_write.rs`, `grouped_settlements.rs`, `vat_lines.rs`, `vat_recoding.rs`,
`tests/letterings_lexical.rs`, `tests/lexique_sondes.rs`) ; `kesh-api` (`errors.rs`, `routes/reconciliation.rs`,
`routes/reconciliation_group.rs`, `tests/textes_coherents.rs`) ; `kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` ;
frontend (`features/reconciliation/failed-proposal-label.ts` et son test, `features/journal-entries/vat-refusals.test.ts`,
`shared/i18n-keys.test.ts`) ; `docs/api-external.md` ; manuel FR `chapitres/utilisateur/facturation.tex`,
`rapports-comptables.tex` (`.tex` seulement).

### Ce qui est livré

- AC-1 à AC-5 : module pur `vat_transfert` (`Cote`, `ResteImpose`, `ResteSansImpot`, `Issue`, `EntreeTransfert`,
  `Transfert` portant `issue`, `PartImposee`, `PartSansImpot`, `MotifIncoherence`, `IncoherenceDiffere`,
  `calculer_transfert`) ; `vat::au_prorata` promu `pub` (seule formule, `parts_sans_tva` non touchée) ; nom ajouté
  `au_centime` (échelle du centime sans changer la valeur, pour une seule forme `2.23` des parts, de l'audit et de
  `write_off_vat` — choix sans effet produit).
- AC-6, AC-7, AC-8, AC-21 : `repositories::vat_transfert` — `PieceRef`, `RestesDifferes` (vide ≠ nul),
  `sources_de_transition` (vide), `restes_de_la_piece_in_tx` (écritures possédées bornées par `je.company_id`,
  `NotFound` pour une autre société, `Invariant` pour une écriture de règlement à plusieurs lignes `invoice_settlements`
  et pour `SupplierInvoice`), `lignes_de_transfert` (groupes ≤ 999, sens inversés en achat pour 87-2b), le code lisible
  lu seulement si la pièce a des lignes différées.
- AC-10 : `company_invoice_settings::vat_account_for_transfer(conn, company_id, DesignatedRole)` (verrou partagé, ordre
  manquant → type → rôle → imputable) ; `vat_lines::role_conforme` extraite et appelée par `role_du_compte_de_reglage` ;
  `GapAccountRole::VatPayable`, `SettlementAccountRole::VatPayable` (`vat_payable`), bras `(VatPayable, _)` du message,
  clé `error-settlement-vat-payable-account-is-receivable` (quatre locales) recréés.
- AC-11 : orchestration `transfert_du_reglement_in_tx` (et `transfert_des_restes_in_tx`, restes déjà lus, pour S2),
  `ComptesTva`, `TransfertEcrit` ; S1 (`settle_invoice`), S2 (`write_off_invoice` : lecture des restes à l'étape 5 pour
  toute nature, préséance sur 85-5, `Eteinte` par `PartDeSolde` sur le compte différé, `Encaissee` par lignes de
  transfert), S3 (`accept_one_invoice`), S4 (`settle_client_inner`, groupes à la suite, lignes après l'écart). Annulations :
  aucun code neuf.
- AC-12 : `DbError::VatDeferredBalanceInconsistent` (409, `details` construits par
  `errors::vat_deferred_balance_details`), `vat_transfer_failed_proposal` et `vat_transfer_account_failed_proposal`
  (S3), `GroupRefusal::VatDeferredBalanceInconsistent`, `VatAccountNotConfigured`, `VatAccountWrongType`
  (`RANGS` 30 → 33, trois lignes de table), `grouped_settlements::vat_role_of_setting`.
- AC-13 : clé `vat_transfer` (`avec_transfert`) sur `invoice.paid`, `invoice.partially_settled`, `invoice.written_off`,
  `reconciliation.accepted` (dans l'entrée de chaque facture pour un groupe) ; absente en convenu.
- AC-14 : `vat_lines::est_groupe_de_transfert`, early return d'`avertissements_du_groupe`, marqueur dans
  `ventes_anciennes_des_groupes`.
- AC-16 : volet (e) de `invoice_settlement_writers_stay_in_their_module_and_sync`.
- AC-17 à AC-19 : contrat (section « Règlements d'une facture en contre-prestations reçues », ligne du tableau des
  codes, `VAT_PERIOD_FILED`, `details.role = vat_payable`) ; huit clés quatre locales ; libellés `failed[]` ; manuel.

### Gates (réels, au dernier commit de code `ffb104ce7`)

- `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert (clippy5, à
  `831dc2557` ; les commits suivants ne touchent que des tests, `vat_transfert` de `kesh-db` et la garde lexicale, passés
  par la nextest complète ci-dessous qui compile tout).
- nextest **complète** (`place.sh 1 nextest.sh 2a final2`, kesh-mariadb-dev4) : **9424 exécutés, 9424 passés, 32
  ignorés** (1807 s). Le premier passage (`final`, à `6a1998a20`) rendait 5 rouges, tous corrigés à `ffb104ce7` : taux
  périmé cité au manuel, garde `lexique_sondes`, trois tests de `lettering_documents_backfill` (schéma ancien sans
  `vat_codes` : la lecture des restes joignait `vat_codes` pour toute facture — elle ne le lit plus que pour une pièce
  différée, AC-7).
- `front.sh 2a final` (à `6a1998a20`, frontend inchangé depuis) : check, lint-i18n-ownership, test:unit, build verts.
  Vitest ciblé (`failed-proposal-label`, `vat-refusals`, `i18n-keys`) : 199 passés ; `sitesTotal` 5551 → **5557**,
  recompté par la garde.
- E2E partiel (`place.sh 1 e2e.sh 2a e2e-final2 3868 …`, à `ffb104ce7`) : `invoice-write-off`,
  `invoices-settlement-cancel`, `invoices-settle-version`, `reconciliation-amount-due` — **8 passés**. Aucun écran neuf.

### Mutations jouées (une à une, rétablies)

M1 (borne retirée) → `la_borne_laisse_un_centime_au_dernier_reglement` ; M3 (`tax` au lieu de `tax_deferred`) → 12
tests d'intégration ; M4 (escompte en `Encaissee`) → `s2_escompte_eteint_le_differe_sans_tva_declaree` ; M5 (groupe de
transfert ignoré) → les deux tests de l'AC-14 ; M6 (transfert absent / avant l'écart dans S4) →
`s4_le_groupe_transfere_chaque_membre` ; M7 (mode de l'année du règlement lu dans S1) →
`la_piece_decide_et_non_l_annee_du_reglement` ; M8 (préséance retirée) → les deux tests S2 ; M9 (`parts_sans_tva` par
`au_prorata`) → `les_bases_sans_tva_se_repartissent_au_plus_fort_reste` ; M-cal (reprise de la revue d'intégration de
87-1a, L1 : reclassement sans ligne `base_deferred`) → `l_echeancier_compte_la_base_une_seule_fois` (160 au lieu de
130). **M2 non jouable comme mutation de code** : le module ne reçoit que le reste (C-2a-1), il n'a pas le différé
initial ; la répartition `0.25 / 0.24 / 0.25` est fixée par `le_prorata_porte_sur_le_reste`.

### Écarts

- **Captures (AC-20) non faites** : aucun écran neuf (seuls des libellés `failed[]` et un message serveur) ; elles
  demandent un montage d'année en reçu dans une base de démonstration. À faire avant la revue de code ou par le
  coordinateur.
- **Tests d'intégration en `kesh-api/tests/vat_transfert_client_e2e.rs`** (et non `kesh-db/tests/…`) : les chemins S3
  et S4 sont des routes, et 87-1a a suivi le même patron (`vat_received_e2e.rs`).
- **Non couverts par un test dédié** : S3 avec écart d'arrondi et frais de rappel ; refus `VatAccountWrongType` et
  `ClaimAccount { role: vat_payable }` au groupe (la table `every_refusal_has_its_code_and_details` couvre leur forme,
  pas leur déclenchement) ; facture 2023 à 7,7 % réglée en 2024 au niveau intégration (couverte en pur, AC-14) ;
  quatre règlements partiels (A-5).
- **Tests rouges d'abord** : écrits avec le code dans le même mouvement ; la rougeur est constatée par les mutations
  ci-dessus, non par un passage préalable sans code.
- **Outil d'édition** : quelques remplacements mécaniques faits par script sur des sources (relevé honnête, contraire à
  la consigne « outil d'édition seulement ») ; contenu relu par clippy et la nextest complète.

### Choix et questions

- Choix sans effet produit : `transfert_des_restes_in_tx` (variante sur restes lus, S2) ; `au_centime` ;
  `vat_role_of_setting` ; l'extinction du solde n'appelle pas `lignes_de_transfert` (parts en `PartDeSolde`) ; S4 ne lit
  pas les restes d'une facture réglée en groupe (l'invariant de l'AC-6 le refuse) ; bras `(VatPayable, Payable)` du
  message réuni au bras client (87-2b le remplacera).
- Reste nul d'une vente à lignes différées au solde (pièce transitionnée) : suit 85-5 jusqu'à 87-3a (AC-10 de 87-3a).
- Consigne du décideur (gels) : aucun site neuf ne lève ni ne lit `VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED`,
  `VAT_RATE_FROZEN` ; le refus constaté d'un transfert daté d'une période déposée vient de la règle commune de
  `create_in_tx` (test `le_gel_d_une_periode_deposee`, écrit pour changer quand le refus deviendra un avertissement).
- Règle d'audit de l'Epic 110 (acteur complet) : sans objet — aucun écrivain d'audit neuf, une clé ajoutée aux entrées
  existantes.
- Q-2a-1 confirmée (C-0-27).

### Issues à ouvrir (« on trace toujours », texte proposé au rapport)

A-1 (fin d'assujettissement avec créances ouvertes en reçu) ; A-2 (pièce différée réglée dans une année en TDFN ou
taux forfaitaire) ; A-5 (classement au taux ancien après plusieurs règlements partiels). *(Captures AC-20 : faites à la
reprise du 20.12, retirées de cette liste.)*

### Reprise après le redémarrage (2026-12-20)

- **clippy au dernier commit de code d'avant la reprise** (`ffb104ce7`, étiquette `clippy6`) : vert.
- **Captures AC-20** (thème clair, base E2E jetable, année du jour en contre-prestations reçues) :
  `kesh-gate-logs/epic-tva/epic-87/87-2a/captures/01-ecriture-reglement-recu.png` (détail de l'écriture d'un règlement
  partiel : transfert `2205 → 2200` à base déclarée 50.00, reclassement de l'exportation) et
  `02-refus-differe-incoherent.png` (dialogue de règlement : le refus du serveur nomme le code). Spec neuve
  `frontend/tests/e2e/vat-received-settlement.spec.ts` (captures dans `KESH_E2E_CAPTURES_DIR`), et `data-testid="settle-error"`
  ajouté au message d'erreur du dialogue de règlement (`SettleInvoiceDialog.svelte`) : la garde KF-043
  (`e2e-selecteurs-traduits`) refuse un sélecteur figé sur un libellé traduit. Remarque pour la revue : le détail de
  l'écriture affiche « TVA · TVA » pour la ligne `tax_deferred` comme pour la ligne `tax`, et l'exportation sans
  distinguer `base_deferred` de `base` — l'écran ne nomme pas le rôle différé (affichage antérieur à la story).
- **Reprise de l'epic** (`8c1e4fdb2`, 87-1b, 87-5a avec la migration `20261219000001`, 87-5b) : conflits dans les quatre
  catalogues (blocs ajoutés en fin de fichier, les deux gardés, aucune clé en double), `failed-proposal-label.ts` et son
  test (87-5b : 78 codes ; avec 87-2a : **80**, le test tient **79** codes sans `details`), `i18n-keys.test.ts`
  (`sitesTotal` 5647 + 6 = **5653**, recompté par la garde). Aucun conflit dans le code Rust, la migration ni les
  compteurs de l'audit des migrations et du squash (non touchés par 87-2a) ; `CANDIDATES_ATTENDUES` et
  `COUPLES_ATTENDUS` (gardes du frontend) verts sans changement.
- **Gates après la reprise** (dernier commit de code `0cf555843`) : fmt vert ; clippy workspace vert (`clippy7`, à
  `8c1e4fdb2` ; `0cf555843` ne touche que le frontend et une spec) ; Vitest `src/lib/shared/` et `SettleInvoiceDialog` :
  816 passés ; **nextest complète** (`final3`) : **9479 exécutés, 9479 passés, 32 ignorés** ; **`front.sh 2a final3`** :
  check, lint-i18n-ownership, test:unit, build verts ; **E2E partiel** (`e2e-final3`, port 3868, cinq specs dont la neuve) :
  **10 passés**.
- 2026-12-21 — **Story close** (coordinateur) : revue P1 (modèle A) 0/1/2/7 → P2 (modèle B) 0/0/0/7 → P3 ciblée (modèle A) 0/0/0/3 ; nextest complète 9490/9490 au dernier commit de code ; fusionnée (`d9e5eedea`) ; gate d'intégration vert (fmt, clippy, nextest 9490/9490, check, lint, Vitest 9722/9722, build) ; revue d'intégration 0/0/0/5. Statut `done`.
