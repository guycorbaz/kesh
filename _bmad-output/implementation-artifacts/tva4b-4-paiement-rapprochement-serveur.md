# Story tva4b-4 : Le paiement du décompte de TVA proposé au rapprochement bancaire, côté serveur

Status: done

*Epic TVA-4b (clés provisoires `tva4b-…`, numéro d'epic à attribuer ; issue #397). Fiche écrite le 2026-12-10 en mode
non interactif, en même temps que les fiches tva4b-1, tva4b-3 et tva4b-6, qui peuvent encore bouger : elle s'appuie
sur les **noms partagés** du fichier d'epic (`_bmad-output/planning-artifacts/epic-tva4b-comptabiliser-payer.md`) et
écrit à la section « Dépendances » ce qu'elle attend de chacune et des Epics 83, 84, 86, 87 et 88, pour que la
validation le recontrôle. Story déjà découpée au kickoff (C-0-10) : elle ne se découpe pas davantage (voir
« Dérogation à la règle de splitting »). Aucune migration : la colonne `vat_returns.payment_entry_id` vient de
tva4b-1. Les choix sont sous « Choix autonomes et questions produit » (`C-4-k`, `Q-4-k`), à reporter au registre par
l'orchestrateur. Développement **après** la fusion de tva4b-1 et de tva4b-3 dans `epic/tva-4b-comptabiliser`.*

## Story

En tant que **comptable ou administrateur d'une société assujettie qui a déposé son décompte de TVA**,
je veux que **le rapprochement bancaire me propose, pour le débit qui paie l'AFC ou le crédit qui rembourse un
décompte, le décompte visé — reconnu par son montant confirmé et sa référence RF quand il en porte une —, et qu'en l'acceptant Kesh passe
l'écriture banque ↔ compte de décompte et marque le décompte payé, ce que l'annulation du rapprochement défait**,
afin que **le paiement de la TVA suive le chemin ordinaire du rapprochement, sans route propre ni saisie à part, que
le décompte sache s'il est payé sans le déduire du solde du compte de décompte, et que rien ne soit jamais rapproché
d'office**.

## Contexte

- **Ligne du fichier d'epic** : « proposition `vat_liability` (référence RF dans la référence structurée ou le texte
  de la transaction, montant, sens : paiement ou remboursement) ; acceptation : écriture banque ↔ compte de décompte,
  `payment_entry_id` posé ; annulation du rapprochement qui le retire ; lots en `failed[]` ; audit ; cible générique
  pour les acomptes (Epic 87) ». Dépend de tva4b-1 (colonne, compte de décompte) et de tva4b-3 (montant confirmé ;
  référence RF, facultative).
- **Conception** (§ 6.3) : « Le paiement passe par le rapprochement bancaire ordinaire, qui **propose** l'appariement
  par la référence RF et le montant. » Principe 6 (§ 0) : un appariement propose, il ne crée jamais. `CLAUDE.md`,
  § « Un appariement automatique propose, il ne crée jamais » : le faux rattachement est muet ; Kesh propose, jamais
  ne tranche seul.
- **Registre** : C-0-2 (la colonne `payment_entry_id`, symétrique de `vat_instalments.payment_entry_id` de l'Epic 87),
  C-0-9 (sorte de proposition générique `vat_liability`, pas de route propre), Q-0-2 (référence et montant d'un
  décompte payé gelés : `409 VAT_RETURN_PAID`, porté par tva4b-3), Q-0-3 (un seul décompte par paiement ; montant
  différent proposé avec un score plus bas et l'écart signalé ; complément par une écriture ordinaire).
- **Droit** (`droit-tva.md` § 6) : paiement dans les 60 jours (art. 86 al. 1 LTVA), intérêt moratoire sans sommation
  (art. 87), intérêt rémunératoire d'un remboursement dès le 61e jour (art. 88 al. 4). Cette story ne calcule ni
  échéance ni intérêt (Q-0-4 : affaire de l'écran tva4b-5 et de l'Epic 87) ; elle n'utilise la date que pour
  départager deux décomptes (C-4-6).
- **Ce qui existe et se réemploie (DRY)**, lu au code du worktree (branche `epic/tva-4b-comptabiliser`, tête
  `dcdc94494`) :
  - la note pure des propositions, `kesh_reconciliation::matching::propose_matches`
    (`crates/kesh-reconciliation/src/matching.rs:166`), le trait `MatchableDocument`, `MatchScore` (sous-scores
    `amountScore`, `referenceScore`, `contactScore`) — la normalisation fournisseur `supplier_normalize` (ligne 115) et
    le seuil `SUPPLIER_DESIGNATION_MIN_ALNUM` (ligne 110) restent **privés** à `matching.rs` : la référence RF se cherche
    par `CreditorReference::trouver_dans` (tva4b-3), non par une seconde règle de texte (C-4-3) ;
  - la proposition `GET /api/v1/reconciliation/proposals` (`crates/kesh-api/src/routes/reconciliation.rs:1216`), qui
    charge par sens les documents candidats (`TxDocuments`, ligne 363 : un débit reçoit les factures fournisseur, un
    crédit les factures client) et ordonne les candidates par `order_candidates` (ligne 353 ; rang écrit
    `candidate_rank`, ligne 301, `match` exhaustif sans bras `_`) ;
  - l'acceptation par lot `POST /api/v1/reconciliation/accept` (`post_accept`, ligne 1945 ; `accept_batch`, ligne
    2397, un point de sauvegarde par proposition ; `accept_one`, ligne 2531, aiguillage exhaustif sur
    `AcceptProposalInput`, ligne 1028 ; liste `ACCEPT_PROPOSAL_TYPES`, ligne 1138) ;
  - la garde de sens commune `refuse_wrong_direction` (ligne 2818, `SettlementDirection::{Credit, Debit}`) ;
  - le chemin d'écriture ordinaire d'une acceptation sans pièce, celui de la règle d'affectation (`accept_one_rule`,
    ligne 4648) : compte du grand livre de la banque (`bank_accounts.journal_account_id`, actif), contrepartie ≠
    compte de banque (`is_bank_ledger`, `counterparty_is_bank_ledger_failed_proposal`), exercice ouvert
    (`fiscal_years::find_open_covering_date`), écriture par
    `kesh_reconciliation::build_journal_entry_for_counterparty` (`crates/kesh-reconciliation/src/manual.rs`) et
    `journal_entries::create_in_tx`, mappage de ses refus métier (`PERIOD_LOCKED`, `LATER_FISCAL_YEAR_CLOSED`,
    `ACCOUNT_FROZEN`, `VAT_PERIOD_FILED`/`VAT_RETURN_FROZEN`, refus en devise) en `FailedProposal`, lien par
    `reconciliation::mark_reconciled_in_tx` (`crates/kesh-db/src/repositories/reconciliation.rs`, avant les tests) ;
  - l'annulation d'un rapprochement `POST /api/v1/reconciliation/transactions/{id}/cancel`
    (`post_cancel_reconciliation`, `routes/reconciliation.rs:6825`) → `reconciliation_cancel::cancel_in_tx`
    (`crates/kesh-db/src/repositories/reconciliation_cancel.rs:739`), qui classe l'écriture liée
    (`ReconciliationKind`, ligne 79 ; `classify`, ligne 167) et, pour une écriture **propre** (`Entry`), la
    contre-passe par `journal_entries::reverse_in_tx` (ligne 970) ; sa lecture `GET
    /api/v1/reconciliation/transactions/{id}` (`get_view`, ligne 543 ; route ligne 6705) ;
  - le dépôt des décomptes (`crates/kesh-db/src/repositories/vat_returns.rs`) et son **ordre unique des verrous**
    (doc-comment de tête : sentinelle `companies` → `vat_years` → exercices → versions `vat_returns` → écritures ; « un
    geste saute les rangs qui ne le concernent pas, il ne les inverse jamais »), ses aides privées
    `sentinelle_et_localisation` et `verrouiller_rangs_2_a_4` (lignes 130 et 159), et son **inventaire clos des
    écritures** d'une ligne non brouillon (C-1-18, doc-comment de tête), qui réserve aux stories de cet epic les
    colonnes `rf_reference`, `amount_due`, `settlement_entry_id` (et `payment_entry_id`, ajoutée par tva4b-1).
- **Ce qui manque** : aucune sorte de proposition ne vise un décompte ; rien n'écrit `payment_entry_id` ; l'annulation
  d'un rapprochement ne sait pas qu'une écriture propre peut payer un décompte.

## Acceptance Criteria

### La cible générique (interface pour l'Epic 87)

**AC-1 — Une cible énumérée, un module.** Un module neuf `crates/kesh-db/src/repositories/vat_liabilities.rs` porte
l'interface de la dette ou de la créance envers l'AFC :

```rust
/// Ce qu'un paiement à l'AFC (ou un remboursement) peut solder. Epic 87 :
/// ajoute `Instalment { vat_instalment_id: i64 }` (table `vat_instalments`,
/// colonne `payment_entry_id`) — aucune route neuve, aucun autre site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VatLiabilityTarget {
    Return { vat_return_id: i64 },
}
```

et cinq fonctions. **Les trois qui reçoivent une cible** (`lock_payable_in_tx`, `mark_paid_in_tx`,
`clear_payment_in_tx`) font un `match` **exhaustif, sans bras `_`**, sur elle. **Les deux qui n'en reçoivent pas**
(`find_payable`, `find_by_payment_entry`) parcourent `VatLiabilityKind::ALL` — l'énumération des **sortes** de cible
(`Return` ; l'Epic 87 ajoute `Instalment`), `pub const ALL: [VatLiabilityKind; 1]` sur le patron d'`AccountRole::ALL`
(`entities/account.rs:126`) — et y font, **par sorte**, un `match` exhaustif sans bras `_` : une variante ajoutée à la
sorte ne compile pas sans bras ; qu'elle figure aussi dans `ALL`, le compilateur ne le voit pas (aucune dérivation
d'énumération dans le workspace) : un test de **lecture des sources** (T-33) compare les variantes déclarées
d'`enum VatLiabilityKind` aux éléments de `ALL`, dans les deux sens (une sorte absente de `ALL` rougit). Sans cela,
l'Epic 87 pourrait ajouter sa cible sans que `find_payable` ne la propose ni que `find_by_payment_entry` ne la reconnaisse :
un paiement d'acompte accepté dont l'annulation du rapprochement ne retirerait pas `payment_entry_id` — **le paiement
orphelin** que l'AC-16 ferme :

| Fonction | Rôle |
|---|---|
| `find_payable(conn, company_id) -> Vec<PayableVatLiability>` | lecture ordinaire des cibles payables de la société (AC-3), bornée (C-4-9) |
| `lock_payable_in_tx(tx, company_id, target, payment_date) -> Result<Result<PayableVatLiability, VatLiabilityRefusal>, DbError>` | verrous dans l'ordre du dépôt des décomptes (AC-8), puis éligibilité |
| `mark_paid_in_tx(tx, company_id, target, payment_entry_id) -> Result<(), DbError>` | pose `payment_entry_id`, `version + 1` ; `UPDATE … WHERE id = ? AND company_id = ? AND payment_entry_id IS NULL AND status <> 'draft'` (statut lié par `VatReturnStatus::Draft.as_str()`, patron de tva4b-3 AC-8), une ligne attendue, sinon `DbError::Invariant` |
| `find_by_payment_entry(conn, company_id, entry_id, lecture: Lecture) -> Option<VatLiabilityTarget>` | la cible que paie une écriture (lecture ordinaire ou verrouillante, `Lecture` de `journal_entries.rs:2047`) |
| `clear_payment_in_tx(tx, company_id, target, payment_entry_id) -> Result<(), DbError>` | retire `payment_entry_id`, `version + 1` ; `UPDATE … WHERE payment_entry_id = ?` vérifié (sinon `DbError::Invariant`) |

`PayableVatLiability` porte la cible, `rf_reference: Option<String>` (normalisée, telle que tva4b-3 la stocke ; **facultative** : un remboursement n'en porte pas, tva4b-3 Q-3-3),
`amount_due: Decimal` (signé : dû positif, remboursement négatif), et les faits d'affichage d'un décompte (`year`,
`period`, `periodicity` — `VatPeriodicity`, lue par `VatReturnRecord::periodicity()`, une valeur inconnue étant un
`DbError::Invariant` —, `kind`, `revision`, `period_start`, `period_end`, `status`) sous une variante d'affichage propre
à la cible (`PayableFacts::Return { … }` ; l'Epic 87 ajoute la sienne). `PayableVatLiability::cle_de_tri(&self) ->
(NaiveDate, i32, i64)` rend la **clé de départage** de la note (AC-4 (5)), par `match` exhaustif sur `PayableFacts` :
pour un décompte `(period_end, revision, vat_return_id)` ; l'Epic 87 y ajoute le bras de l'acompte (`due_date`, `0`,
son identifiant ; 87-5a AC-12) sans toucher la note. La cible porte aussi ses noms d'audit
(`entity_type()` → `"vat_return"`, `paid_action()` → `"vat_return.paid"`, `payment_cancelled_action()` →
`"vat_return.payment_cancelled"`), par `match` exhaustif, et les **deux constructeurs de ses traces**,
`paid_audit_entry(self, user_id, api_key_id, details) -> NewAuditLogEntry` et `payment_cancelled_audit_entry(…)`, qui
appellent `NewAuditLogEntry::for_actor(user_id, api_key_id, self.paid_action() | self.payment_cancelled_action(),
self.entity_type(), <id de la cible>, Some(details))` : **seul** site de construction de ces traces (l'acceptation,
AC-11, et l'annulation, AC-14, les appellent et n'appellent pas `for_actor` elles-mêmes), placé dans le fichier même où
les codes sont écrits en littéraux — condition de la garde des libellés (AC-19, C-4-16).

**AC-2 — Le contrat JSON générique.** Côté API, la cible s'écrit `{ "kind": "vat_return", "id": <i64> }` — en entrée
(acceptation) comme en sortie (proposition, acceptation, vue d'annulation). L'Epic 87 n'ajoute qu'une valeur de
`kind` (`vat_instalment`). Une valeur de `kind` inconnue est un corps invalide (`400 VALIDATION_ERROR`, message de
l'extracteur `AcceptBodyExtractor`, comme un `type` inconnu).

### La proposition — `GET /api/v1/reconciliation/proposals`

**AC-3 — Les cibles payables.** Est payable un décompte de la société dont `status` ∈ {`filed`, `reopened`,
`superseded`} (un décompte **déposé**, quelle qu'en soit la suite ; C-4-1), `amount_due` non NULL (le montant est
**confirmé** ; la référence RF, elle, est **facultative** — un remboursement n'en porte pas, tva4b-3 Q-3-3 ; C-4-14),
`amount_due ≠ 0` et `payment_entry_id` NULL. Un brouillon, un décompte sans montant confirmé, un décompte payé, un
décompte d'une autre société ne sont **jamais** proposés. `find_payable` les lit **une fois par
requête** (une seule lecture, non une par transaction), au plus `VAT_PAYABLE_LIMIT` = 200 lignes par `period_end`
décroissant puis `id` décroissant (C-4-9).

**AC-4 — La note, pure.** Un module neuf `crates/kesh-reconciliation/src/vat_liability.rs` expose
`propose_vat_liabilities(tx: &BankTransaction, targets: &[PayableVatLiability]) -> Vec<VatLiabilityProposal>`
(zéro I/O), où `VatLiabilityProposal { bank_transaction_id, target, score: MatchScore, amount_gap: Option<Decimal>,
reference_matched: bool }` :

1. **Sens** (certitude) : une cible de `amount_due > 0` (paiement à l'AFC) n'est notée que contre un **débit**
   (`tx.amount < 0`) ; une cible de `amount_due < 0` (remboursement) que contre un **crédit** (`tx.amount > 0`) ; un
   montant nul ne reçoit rien. Comparaison **au zéro** (jamais `is_sign_negative`, C-28-6-12).
2. **Référence** (`referenceScore` ∈ {0, 1}, binaire, jamais de demi-score ni de préfixe) : sans référence RF
   stockée, 0 (C-4-14). Sinon, pour chaque champ de la transaction — `reference`, `end_to_end_id`, `transaction_id`,
   `details` —, `kesh_core::types::CreditorReference::trouver_dans(champ)` (tva4b-3, AC-3 : **la** règle de recherche
   d'une référence RF dans un texte, réemployée, non recopiée) ; la note vaut 1 si l'une des références trouvées, sous
   sa forme normalisée (`as_str()`), **égale** la référence stockée ; 0 sinon (C-4-3). Les bornes de mot, les groupes
   de quatre séparés d'un seul blanc et le contrôle ISO 11649 sont ceux de `trouver_dans` : une référence qui n'est
   qu'un fragment d'une suite alphanumérique plus longue n'est pas trouvée.
3. **Montant** (`amountScore` ∈ {0, 1}) : 1 si `|tx.amount|` égale `|amount_due|` (`Decimal::normalize`, comme
   `amount_score`, `matching.rs:219`) ; sinon 0 et `amount_gap = Some(|tx.amount| − |amount_due|)` (signé : positif
   si la transaction dépasse le montant confirmé).
4. **Total** = `0.60 × referenceScore + 0.40 × amountScore` ; `contactScore` vaut toujours 0 (l'AFC n'est pas un
   contact ; C-4-2). Une cible de total nul n'est pas proposée. Résultat : référence et montant 1,00 ; référence
   seule (montant différent, Q-0-3) 0,60 ; montant seul 0,40.
5. **Tri** : total décroissant, puis `PayableVatLiability::cle_de_tri()` croissante (AC-1) — pour un décompte
   `period_end` croissant, `revision` croissante, identifiant croissant (ordre total, déterministe ; C-4-6). La note ne
   lit aucun champ de `PayableFacts` pour trier : seulement la clé.

**AC-5 — La candidate `vat_liability`.** `CandidateType` (`routes/reconciliation.rs:211`) gagne `VatLiability`,
sérialisé `"vat_liability"`. Chaque proposition de l'AC-4 devient une `ReconciliationCandidate` de ce type, dont les
champs de facture et de règle sont `null`, `score` la note de l'AC-4, et un champ **additif** `vatLiability` (omis
pour les autres types, `skip_serializing_if`) :

```json
{ "target": { "kind": "vat_return", "id": 12 },
  "direction": "payment",        // "payment" (dû) ou "refund" (remboursement), lu au signe de amountDue
  "rfReference": "RF18539007547034",   // null si le décompte n'en porte pas
  "amountDue": "1234.55",
  "amountGap": "-0.55",          // null si le montant égale
  "referenceMatched": true,
  "vatReturn": { "year": 2026, "period": 3, "periodicity": "quarterly", "kind": "initial", "revision": 1,
                 "status": "filed", "periodStart": "2026-07-01", "periodEnd": "2026-09-30" } }
```

Montants en chaînes au centime, `normalize`, comme `invoiceAmount`. `periodicity` est `VatPeriodicity::as_str()`
(`monthly`, `quarterly`, `half_yearly`, `yearly` — la forme de `settledVatReturn` de tva4b-2) : l'écran (tva4b-6
AC-14) la lit pour libeller la période, sans repli « année / n » ; elle figure aussi dans les deux autres objets
`vatReturn` de la story (vue et réponse d'annulation, AC-15). Les candidates `vat_liability` s'ajoutent à
celles du sens de la transaction (factures fournisseur pour un débit, factures client pour un crédit) ; une
transaction non CHF, de montant nul, ou d'un compte de prestataire n'en reçoit aucune (gardes existantes de
`get_proposals`, inchangées). *(Précisé à la revue de code P1 : un compte de prestataire n'a pas de propositions du
tout, `409 BANK_ACCOUNT_IS_PROVIDER` ; une ligne qui porte une `notice` n'en reçoit pas non plus, C-4-20.)*

**AC-6 — Rang et ordre.** `candidate_rank` classe `VatLiability` comme une facture (`invoice_rank` : rang 0 avec un
indice — montant égal ou référence —, toujours le cas d'une candidate proposée). `order_candidates` trie désormais par
**(rang, score total décroissant)**, tri **stable** : sur les listes que produisait `get_proposals` avant la story
(factures déjà triées par score décroissant par `propose_matches`, règle en dernier), l'ordre est **inchangé au bit
près** — test de non-régression prescrit (T-11). Une candidate `vat_liability` à 1,00 passe devant une facture
fournisseur au seul montant (0,50) ; une `vat_liability` au seul montant (0,40) passe derrière. La règle d'affectation
reste au rang 1, derrière ; **aucun masquage neuf** de la règle (la candidate passe devant par son rang : l'écran
affiche et accepte `candidates[0]`) — le rejeu du masquage à l'acceptation d'une règle (`load_rule_mask`) est
**inchangé** (C-4-5).

### L'acceptation — `POST /api/v1/reconciliation/accept`, `type: "vat_liability"`

**AC-7 — L'entrée.** `AcceptProposalInput` gagne la variante
`#[serde(rename = "vat_liability", rename_all = "camelCase")] VatLiability { bank_transaction_id: i64, target:
VatLiabilityTargetInput }` (`{ kind, id }`, AC-2). `bank_transaction_id()` la couvre ; `ACCEPT_PROPOSAL_TYPES` passe
à sept valeurs (`…, "vat_liability"`) et les tests qui lisent ce message suivent. Le pré-vol de `post_accept` refuse
en `400` un `target.id ≤ 0` (« target.id doit être strictement positif (type='vat_liability') »), comme
`invoiceId`. `accept_one` aiguille vers `accept_one_vat_liability`, écrite dans un module neuf
`crates/kesh-api/src/routes/reconciliation_vat.rs` (patron de `reconciliation_group.rs`).

**AC-8 — L'ordre du geste, et ses refus par proposition** (§ *Pattern batch* du `CLAUDE.md` : chaque refus en
`FailedProposal` dans `failed[]`, `200` ; jamais d'`AppError` de lot pour une cause propre à la proposition). Dans le
point de sauvegarde de la proposition, sous le verrou nommé du compte (`with_account_lock`, inchangé) :

1. la transaction relue (`find_pending_by_id_for_account`), introuvable → `BANK_TRANSACTION_NOT_FOUND`, non `pending`
   → `RECONCILIATION_ALREADY_RECONCILED` (formes d'`accept_one_supplier_invoice`, ligne 3981) ; devise ≠ CHF →
   `RECONCILIATION_CURRENCY_MISMATCH` (forme d'`accept_one_rule`) ;
2. le compte du grand livre de la banque, actif (`BANK_ACCOUNT_NOT_CONFIGURED` / `BANK_ACCOUNT_NOT_FOUND`, formes de
   la règle — **une** aide partagée avec `accept_one_rule`, extraite, non recopiée ; C-4-8) ;
3. **les verrous de la cible**, par `lock_payable_in_tx` à la date du paiement `payment_date(&tx)` (date de valeur, à
   défaut de comptabilisation, `reconciliation.rs:303`) — pour un décompte : sentinelle `companies`, `vat_years` de
   l'année, **exercice couvrant la date du paiement** (rang 3), puis versions de la période (rang 4), par une
   fonction neuve de `vat_returns.rs`, `pub async fn lock_for_payment_in_tx(tx, company_id, id, payment_date)` (`pub`,
   comme `lock_for_filing_in_tx` : le test d'intégration T-12 l'appelle), qui réemploie
   `sentinelle_et_localisation` et `verrouiller_rangs_2_a_4(…, exercices: Some((payment_date, payment_date)))` ; le
   rang 3 de `verrouiller_rangs_2_a_4` est **extrait** dans une fonction `pub async fn
   verrouiller_exercices_du_paiement(tx, company_id, du: NaiveDate, au: NaiveDate) -> Result<(), DbError>` (**`pub`**, non
   `pub(crate)` : T-12, un test d'intégration de `crates/kesh-db/tests/`, l'appelle seule, et un item `pub(crate)` lui est
   invisible ; son doc-comment pose la **précondition** que la visibilité publique n'impose plus : l'appelant a pris
   les rangs 1 et 2 (ou les saute) et n'a pris aucun rang 4 — l'appeler après une ligne `vat_returns` inverserait
   l'ordre ; la requête
   `fiscal_years … FOR UPDATE` actuelle, déplacée sans changement ; `verrouiller_rangs_2_a_4` l'appelle quand
   `exercices` est posé, comportement du dépôt inchangé) — interface de l'Epic 87, qui la réemploie pour l'acompte sans
   le rang 4 de l'année (87-5a AC-12, C-4-17) ; **toutes ses lectures sont verrouillantes** (le lot a déjà ouvert sa vue : une lecture ordinaire de
   `vat_returns` y lirait un état périmé). Puis l'éligibilité, sur la ligne verrouillée, dans cet ordre :
   - introuvable ou d'une autre société (indiscernables) → `VAT_RETURN_NOT_FOUND` (`details: null`) ;
   - `draft` → `VAT_RETURN_NOT_FILED` ;
   - `amount_due` NULL → **`VAT_PAYMENT_NOT_CONFIRMED`** (code neuf, C-4-10 ; la référence RF absente n'est **pas**
     un refus, C-4-14) ;
   - `amount_due = 0` → **`VAT_RETURN_NOTHING_DUE`** (code neuf, C-4-10) ;
   - `payment_entry_id` posé → `VAT_RETURN_PAID` (`details: { vatReturnId, paymentEntryId }`) ;
4. le sens, par `refuse_wrong_direction` (`Debit` si `amount_due > 0`, `Credit` sinon) :
   `RECONCILIATION_TRANSACTION_NOT_DEBIT` / `…_NOT_CREDIT`, `details.reason` et `transactionAmount` inchangés ;
5. la note **recalculée** sous verrou par `propose_vat_liabilities` (la référence ou le montant confirmé ont pu
   changer depuis la proposition, tva4b-3) ; total nul → **`VAT_LIABILITY_NO_LONGER_MATCHES`** (code neuf,
   `details: { target, rfReference, amountDue }` ; patron de `RECONCILIATION_RULE_NO_LONGER_MATCHES`) — Kesh
   n'accepte que ce qu'il aurait proposé ;
6. le compte de rôle `VatSettlement`, par l'aide de tva4b-1 `company_invoice_settings::usable_settlement_account(&mut
   **tx, company_id, AccountLock::Share)` (Dépendances, D-1.3), lu **après** les verrous de l'étape 3, en
   `LOCK IN SHARE MODE` (jamais `FOR UPDATE` : l'ordre des verrous des décomptes ne range pas les comptes en exclusif,
   tva4b-1 C-1-6) : `Ok(None)` (absent ou inutilisable) → `VAT_SETTLEMENT_ACCOUNT_MISSING` ; égal au compte de banque →
   `counterparty_is_bank_ledger_failed_proposal` ;
7. l'exercice ouvert couvrant la date (`find_open_covering_date`, déjà tenu au rang 3) → sinon
   `RECONCILIATION_FISCAL_YEAR_CLOSED` (forme de la règle) ;
8. l'écriture : `build_journal_entry_for_counterparty(&tx, bank_ledger, settlement_account, description,
   payment_date, None)` — un débit crédite la banque et débite le compte de décompte (la dette diminue), un crédit
   l'inverse —, puis `journal_entries::create_in_tx(…, Acteur { user_id, api_key_id }, …, false)` ; ses refus
   métier passent par **le même mappage** que la règle (`PERIOD_LOCKED`, `LATER_FISCAL_YEAR_CLOSED`,
   `ACCOUNT_FROZEN`, `VAT_PERIOD_FILED`/`VAT_RETURN_FROZEN`, refus en devise), extrait en **une** fonction partagée
   avec `accept_one_rule` (C-4-8), jamais recopié ; aucune ligne n'est codée TVA (l'écriture ne porte que la banque
   et le compte de décompte : les gels d'un décompte déposé, qui ne visent que les lignes codées et les écritures
   comptées, ne la refusent pas — le dire au test T-21) ;
9. le lien, par `reconciliation::mark_reconciled_in_tx` (course → `RECONCILIATION_ALREADY_RECONCILED`,
   `details.reason = "race_during_update"`) ;
10. `mark_paid_in_tx` **dans la même transaction** (aucune écriture de `payment_entry_id` hors de ce point
    de sauvegarde) ;
11. l'audit (AC-11).

Une erreur de base (`DbError::Sqlx`) reste rendue de façon que le rejeu de `post_accept` sur interblocage (1213,
1305) fonctionne comme pour les autres types (`DATABASE_ERROR` dans `failed[]` pour le reste, forme existante).

**AC-9 — Montant différent : accepté, signalé.** Une transaction dont le montant diffère du montant confirmé mais dont
la référence correspond est acceptée (Q-0-3) : l'écriture porte le montant **de la transaction** ; l'élément
d'`accepted[]` porte un champ additif `vatLiability: { target, direction, amountGap, referenceMatched }` (`amountGap`
`null` si égal) ; l'audit porte l'écart. De même, une acceptation au montant seul porte `referenceMatched: false`. Aucun champ
existant d'`AcceptedProposal` ne change (`invoiceId` vaut la sentinelle `0`, `supplierInvoiceId` `null`, `warnings`
omis — il reste réservé aux avertissements de TVA des lignes codées).

**AC-10 — Un décompte, un paiement accepté.** Deux propositions d'un même lot (ou deux lots concurrents, sur deux
comptes bancaires) visant le même décompte : la première l'emporte, la seconde rend `VAT_RETURN_PAID` sans rien
écrire (la ligne `vat_returns` est tenue `FOR UPDATE` au rang 4 ; `mark_paid_in_tx` le revérifie par son `WHERE`).
Un second paiement (complément) passe par le rapprochement ordinaire — manuel, ventilé ou règle — contre le compte de
décompte, sans proposition ni `payment_entry_id` (Q-0-3).

**AC-11 — Audit de l'acceptation.** Dans la transaction, sous l'acteur de la requête (clé d'API comprise) :
- `vat_return.paid` (construite par `target.paid_audit_entry(…)`, AC-1), `entity_type = "vat_return"`, `entity_id` = le décompte, `details` : `{ bank_transaction_id,
  bank_account_id, payment_entry_id, direction: "payment" | "refund", transaction_amount, amount_due, amount_gap,
  rf_reference, reference_matched, score }` (clés en `snake_case`, comme les traces `vat_return.*` existantes,
  `routes/vat_returns.rs:334-341`, et celles de l'acompte, 87-5a C-5a-17 ; C-4-19) ;
- `reconciliation.accepted`, `entity_type = "bank_transaction"`, `details` : `{ type: "vat_liability",
  bank_transaction_id, target: { kind, id }, journal_entry_id, score, batch_size, transaction_amount }` (clés en
  `snake_case` comme les autres types de cette trace) ;
- `journal_entry.created` de l'écriture, écrit par `create_in_tx` (inchangé).

### L'annulation du rapprochement — `POST /api/v1/reconciliation/transactions/{id}/cancel`

**AC-12 — Un genre neuf, `vat_liability`.** `ReconciliationKind` gagne `VatLiability { target: VatLiabilityTarget }`
(`Copy`), `code()` → `"vat_liability"`. Tous les `match` sur `ReconciliationKind` le traitent explicitement (pas de
`_`) : `entry_cancel_chain` (mêmes motifs qu'une écriture propre : `settlement_entry_cancel_blocker`, exemption
étroite du rang 3 inchangée), `cancel_in_tx` étape (6), `get_view`, `get_reconciliation_transaction`
(`routes/reconciliation.rs:6721`).

**AC-13 — Le classement, après le verrou de l'exercice.** `classify` (ligne 167) **ne lit pas** `vat_returns` : il
rend `Entry` pour l'écriture d'un paiement. La précision se fait par une aide unique
`refine_vat_liability(conn, company_id, entry_id, kind, lecture)` qui, pour `Entry` seulement, lit
`find_by_payment_entry` et rend `VatLiability { target }` s'il y a lieu :
- dans `cancel_in_tx`, **après l'étape (3)** (verrou de l'écriture et de son exercice) — lecture **verrouillante**
  (`FOR UPDATE` par l'index de `payment_entry_id`) : l'exercice est tenu avant la ligne `vat_returns`, dans l'ordre du
  dépôt des décomptes (rang 3 avant rang 4), jamais l'inverse ; et avant `cancel_blocker` (3 bis), qui doit voir le
  genre précisé ;
- dans `entry_cancel_outlook` et `get_view` — lecture **ordinaire** (instantané de la vue).

*(Corrigé à la revue de code P1, M1 et L5 — ce que l'ordre ci-dessus ne garantissait pas.)* Tous les gestes de décompte
qui reçoivent un identifiant prennent la **sentinelle**, puis localisent la ligne `vat_returns` en **partagé**, avant
l'exercice ; une annulation qui tenait l'exercice sans la sentinelle puis demandait la ligne en exclusif formait avec
eux un interblocage. Désormais, pour une écriture propre (`Entry`) **qui paie une cible de TVA**, `cancel_in_tx` prend
la **sentinelle de la société avant l'étape (3)** (étape 3 zéro, C-4-27) ; la précision suit l'exercice, par une lecture
ordinaire puis le verrou de la seule ligne trouvée (C-4-29).

*(Corrigé à la revue de code P2, M1.)* Le fait « cette écriture paie une cible » se lit **hors de la transaction
d'annulation**, avant elle (`read_payment_outside_tx`, sur une connexion du pool, en lecture ordinaire) : une
annulation **ordinaire** ne prend pas la sentinelle et garde l'ordre d'avant la story. Sous le verrou de la transaction
bancaire, le geste revoit la lecture : si l'écriture tenue n'est plus celle qu'elle nommait, il prend la sentinelle ; si
la précision trouve une cible sans sentinelle, il s'arrête (`DbError::Invariant`). Ce que les tests prouvent (deux
connexions, gestes réels) :
- contre un geste de décompte (`lock_for_payment_in_tx`), l'annulation d'un paiement de TVA et le geste aboutissent
  l'un après l'autre, **sans 1213**, que l'annulation arrive la première à l'exercice (T-31 a) ou le geste le premier à
  la sentinelle (T-31 b) ;
- contre une **création d'écriture** du même exercice (`create_in_tx` réel), une annulation **ordinaire** aboutit sans
  1213 même si la création tient déjà l'exercice (T-34 a) ; une annulation de **paiement de TVA** aboutit la première,
  sans rejeu, si elle prend l'exercice avant la création (T-34 b) ; si la création le tient déjà, le cycle exercice ↔
  sentinelle est réel (la création insère une ligne de la société : verrou partagé sur `companies` par la clé
  étrangère, que l'annulation tient en exclusif) — une victime 1213, qui, rejouée, aboutit (T-34 c) ;
- la lecture hors transaction est revue sous verrou (T-34 d : l'arrêt `Invariant` sur une lecture fausse, et la sentinelle
  prise sur une lecture qui nomme une autre écriture, une assertion chacune ; la lecture exacte d'une cible et celle d'une
  écriture ordinaire sont prouvées par T-34 a et b).

*(Revue de code P3, L1.)* Le cycle exercice ↔ sentinelle n'est pas propre au paiement de TVA : il joue entre tout
geste qui tient l'exercice puis insère et tout geste qui tient la sentinelle puis demande l'exercice. L'annulation
**ordinaire** (étape 3 : exercice, puis contre-passation) y est donc exposée contre un dépôt, une comptabilisation, un
`lock_for_payment_in_tx` ou un lot `vat_liability`, comme l'annulation d'un paiement de TVA l'est contre une création ;
rejoué des deux côtés (`retry_app_on_deadlock`), sans test pour l'annulation ordinaire.

Ce qu'ils ne prouvent pas : l'absence des cycles qui passent par les verrous d'intervalle du classement (étape 2, sur
`invoice_settlements` et sur `supplier_invoices.settlement_journal_entry_id`) — non testés, rejoués par les routes (doc
de `cancel_in_tx`) ; ni l'absence du cycle **antérieur à la story** qu'observe la revue P2 quand l'écriture annulée est
la dernière de son exercice (le plancher de la numérotation d'une création concurrente, `MAX(entry_number) … FOR UPDATE`,
verrouille sa ligne, que l'annulation tient avant l'exercice) — rejoué, hors périmètre (texte d'issue au Change Log).

Le SQL de `find_by_payment_entry` est une constante publique (`VAT_RETURN_BY_PAYMENT_ENTRY_SQL`, patron de
`SUPPLIER_SETTLEMENT_CLASSIFY_SQL`, `reconciliation_cancel.rs:125`) lue par une seule fonction, avec ou sans
` FOR UPDATE`, et **son plan est asserté** (`EXPLAIN`, T-32) : en forme verrouillante, un parcours par
`idx_vat_returns_company_status_period` verrouillerait tous les décomptes déposés de la société à **chaque**
annulation d'une écriture propre — pas seulement d'un paiement de TVA (angle d'attaque du doc-comment de
`classify`).

**AC-14 — L'annulation défait le paiement.** Pour `VatLiability`, hors retrait seul (`unlink_only`, inatteignable
pour une écriture banque ↔ compte de décompte, mais gardé) : étape (5) inchangée (le lien défait d'abord), étape (6)
la contre-passation par `journal_entries::reverse_in_tx(…, acteur, CancellationDating::OriginDate)` — **la même** que
pour `Entry` —, puis `clear_payment_in_tx` (6 ter, avant la revérification du compte clos 6 bis, qui reste la
dernière acquisition de verrou ; aucun verrou neuf : la ligne est déjà tenue), puis l'audit, à l'étape (7), **après**
la revérification (6 bis) — la règle `EnDernier` exige aussi que le premier appel d'audit du corps la suive :
- `vat_return.payment_cancelled` (`entity_type = "vat_return"`, construite par `target.payment_cancelled_audit_entry(…)`,
  AC-1) : `{ bank_transaction_id, payment_entry_id,
  reversal_journal_entry_id }` (`snake_case`, comme à l'AC-11 ; C-4-19) ;
- `reconciliation.cancelled` : `kind: "vat_liability"` et une clé additive `vatLiabilityTarget: { kind, id }`
  (`null` pour les autres genres ; en `camelCase`, comme les clés existantes de cette trace, `matchedEntryId`,
  `reversalJournalEntryId`, `reconciliation_cancel.rs:1041-1050`) — les autres clés inchangées.

**Inventaire de la fenêtre du compte clos.** `cancel_in_tx` reste régi par la règle « en dernière acquisition de
verrou » de `crates/kesh-api/tests/bank_account_closed_inventory.rs` (`Position::EnDernier`). Les deux appels neufs qui
prennent des verrous dans son corps — `refine_vat_liability(` et `clear_payment_in_tx(` (jetons nus, comme les sept
entrées existantes) — sont **ajoutés
à `GESTES_VERROUILLANTS_CODE`** (le tableau passe de 7 à 9 entrées, sa longueur déclarée aussi) : sans cela, la règle ne
verrait pas ces gestes et une réécriture qui les placerait après la revérification (6 bis) ne ferait rougir rien
(« angle mort : un geste verrouillant appelé sous un nom absent de cette liste n'est pas suivi », doc de la constante).
Le test `the_last_acquisition_rule_sees_each_locking_token` (sa liste locale `appels`, 7 entrées, doublon de la constante)
reçoit un cas par appel : sans cas, son contrôle de couverture rougit ; son décompte anti-muet `assert_eq!(joues, 12, …)`
passe à 14, et son doc-comment (« chacune des douze entrées ») à quatorze.

L'annulation d'un paiement n'écrit **jamais** `vat_return_settlement_cancellations` (C-0-11 : cette table ne trace que
l'annulation d'une écriture de **décompte**, tva4b-1 AC-13) ; la contre-passation d'une écriture de paiement n'est
l'objet d'aucune clause de la concordance (tva4b-2, AC-5 : l'écriture de paiement n'est lue par aucune clause) — T-22
l'asserte (aucune ligne ajoutée à la table d'historique).

Tout refus existant (exercice clos, verrou de période, compte gelé, décompte déposé, compte bancaire clos,
`RECONCILIATION_CANCEL_CHANGED`) rend l'erreur actuelle **sans rien écrire** : `payment_entry_id` reste posé (le
rollback de l'appelant le garantit ; test T-27).

**AC-15 — Les réponses.** `GET /api/v1/reconciliation/transactions/{id}` et la réponse de `POST …/cancel` portent
`kind: "vat_liability"` et un champ additif `vatLiability: { target: { kind, id }, direction, vatReturn: { year, period,
periodicity, kind, revision } }` (`null` hors de ce genre ; `periodicity` comme à l'AC-5). Le décompte relu après acceptation ou annulation (`GET
/api/v1/vat-returns/{id}`) expose `paymentEntryId` (Dépendances, D-1.4 : ajouté ici si tva4b-1 ou tva4b-3 ne l'a pas
fait — un seul site).

### Inventaires (fermer la classe « un paiement orphelin »)

**AC-16 — Invariant tenu : `payment_entry_id` posé ⇒ écriture rapprochée d'une transaction bancaire.** Inventaire
clos, par un test de lecture des sources (patron `crates/kesh-api/tests/bank_account_closed_inventory.rs`, lexique
`crates/kesh-db/tests/lexique/mod.rs`), diff dans les deux sens :
- (a) les écrivains de `payment_entry_id` (tout littéral `UPDATE vat_returns` qui nomme la colonne, hors tests) :
  exactement `vat_liabilities::mark_paid_in_tx` et `vat_liabilities::clear_payment_in_tx` (chacun avec sa raison) ;
- (b) les sites qui défont un lien de transaction rapprochée (littéraux `UPDATE bank_transactions` qui portent
  `matched_entry_id = NULL`, hors tests) : `reconciliation_cancel::cancel_in_tx` (deux littéraux — le lien et les
  lignes sœurs d'un paiement de prestataire ; statut « défait le paiement de TVA (AC-14) » pour le premier,
  « inatteignable : compte de prestataire, aucune proposition `vat_liability` (AC-5) » pour le second) et
  `grouped_settlements::unlink_group_transaction_in_tx` (statut « inatteignable : l'écriture d'un groupe porte des
  règlements, jamais un paiement de TVA (`classify` la classe `GroupedSettlement` avant toute précision) ») ; un site
  neuf rougit en se nommant.

Inventaire des sites non résolus (à recompter à l'étape 0, Dev Notes) : la suppression d'une écriture rapprochée
(`delete_in_tx`, refusée par `MatchedBankTransaction` avant la clé `RESTRICT` de `payment_entry_id`), sa
contre-passation directe (refusée par `MatchedBankTransaction`), la suppression d'un import (refusée s'il porte une
transaction rapprochée, `bank_imports::delete_unreconciled_in_tx`) sont **résolus par garde existante** ; la
restauration d'installation (`backup.rs`, noms de tables non littéraux) et la remise à zéro de la démo (`kesh-seed`)
sont des **angles morts assumés** (elles remplacent tout l'état par un état cohérent).

### Transverses

**AC-17 — Multi-société.** Toute lecture et toute écriture de cette story porte `company_id` ; une cible d'une autre
société est indiscernable d'une cible absente (`VAT_RETURN_NOT_FOUND` dans `failed[]`) ; `find_payable` ne lit que la
société de l'utilisateur. Test à deux sociétés (T-24).

**AC-18 — RBAC et clés.** Aucune route neuve : `GET …/proposals`, `POST …/accept` et `POST …/cancel` gardent leurs
droits (Comptable et Administrateur, `lib.rs:1235` ; clés `read-write` admises comme aujourd'hui). Un Lecteur reste
refusé en `403` sur l'acceptation (test de non-régression, une ligne). L'audit nomme la clé quand c'en est une (T-25).

**AC-19 — i18n, quatre locales** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`) :
- `audit-log-action-vat-return-paid`, `audit-log-action-vat-return-payment-cancelled` (dérivées par
  `audit_labels::message_key`), et les deux codes ajoutés à `ACTIONS` de `crates/kesh-api/src/audit_labels.rs`
  (à leur place triée, entre `vat_return.filed` et `vat_return.reopened` : `paid` puis `payment_cancelled` ; la liste est triée par code et un test le contrôle) ;
- **la ligne de `SITES_INDIRECTS`** (`crates/kesh-api/tests/audit_label_registry.rs:97`) : l'appel
  `NewAuditLogEntry::for_actor(…, self.paid_action() | self.payment_cancelled_action(), self.entity_type(), …)` des deux
  constructeurs de l'AC-1 n'a ni action ni type d'entité littéraux, donc `vat_liabilities.rs` devient un site non
  résolu : sans ligne, `tout_site_dont_l_action_n_est_pas_litterale_est_inventorie` rougit. Ligne ajoutée :
  fichier `crates/kesh-db/src/repositories/vat_liabilities.rs`, motif « les constructeurs de trace de la cible relaient
  paid_action() / payment_cancelled_action(), match exhaustif sur VatLiabilityTarget (tva4b-4) ; l'Epic 87 y ajoute
  ses deux codes », codes `&["vat_return.paid", "vat_return.payment_cancelled"]`. Le contrôle
  `les_codes_de_l_inventaire_sont_verifies_dans_le_fichier_de_leur_site` exige que ces deux littéraux figurent **dans
  ce fichier** (sens 1) — d'où les constructeurs placés dans `vat_liabilities.rs`, à côté des `match` qui écrivent les
  codes, et non dans `reconciliation_vat.rs` ou `reconciliation_cancel.rs` (C-4-16) — et qu'aucun autre littéral de
  forme `entité.acte` ne s'y trouve sans être déclaré ou dans `ACTIONS` (sens 2 : les SQL, à espaces, n'en sont pas ;
  un message d'invariant de forme `table.colonne` sans espace s'écrirait autrement, jamais par une entrée de
  `PAS_DES_CODES`). L'Epic 87 complète cette ligne (87-5a AC-11) sans en créer une autre ;
- le libellé de l'écriture, dans la **langue comptable** de la société (patron `opening_entry_description`,
  `routes/bank_accounts.rs:1194`, marques BiDi retirées) : `reconciliation-vat-payment-entry-description = Paiement
  TVA { $start } – { $end }` et `reconciliation-vat-refund-entry-description = Remboursement TVA { $start } –
  { $end }` (dates suisses `JJ.MM.AAAA` ; une concordance annuelle porte l'année entière), tronqué à
  `ENTRY_DESCRIPTION_MAX_CHARS`. La langue est lue **une fois par requête**, seulement si le lot contient une
  proposition `vat_liability` (C-4-7).
- `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** si la garde compte ces clés.
- Les libellés des **codes neufs** de `failed[]` à l'écran (`failed-proposal-label.ts`) sont de tva4b-6
  (Dépendances, D-6.1).

**AC-20 — `docs/api-external.md`.** Une section « Payer un décompte de TVA par le rapprochement » sous « Accepter des
propositions de rapprochement » : la candidate `vat_liability` et son objet, la note (pondérations, sens, référence),
l'entrée `{ type: "vat_liability", bankTransactionId, target: { kind, id } }`, les refus et leur ordre (AC-8),
l'écart signalé (AC-9), `vatLiability` d'`accepted[]`, l'annulation (`kind: "vat_liability"`, `vatLiability` des
réponses, `vatLiabilityTarget` de la trace), la mention « *depuis la release de l'Epic TVA-4b* », et une phrase de
générique : la cible porte un `kind` qui s'étendra (acomptes). Le tableau des droits (ligne 247) n'a pas de route
neuve à ajouter. Le § « Annuler un rapprochement bancaire » cite le genre neuf. **Phrase périmée, partie paiement** (reprise croisée ; tva4b-1 ne
réécrit que la comptabilisation) : à `docs/api-external.md:2972-2973` (« …la comptabilisation et le paiement de la
différence (motif « J<année> ») ne sont pas faits par Kesh »), le paiement de la différence d'une concordance annuelle
déposée, dont le montant est confirmé (tva4b-3), se fait désormais par le rapprochement bancaire (candidate
`vat_liability`) : la phrase est récrite pour cette moitié (tva4b-7, C-7-11, reste le filet) ; ce n'est pas une fonction
de paiement de Kesh hors rapprochement. **Table du § 10 « Gestion des
erreurs »** : les trois codes neufs y sont inscrits en `200` (`failed[]`) — `VAT_PAYMENT_NOT_CONFIRMED`,
`VAT_RETURN_NOTHING_DUE`, `VAT_LIABILITY_NO_LONGER_MATCHES` (route `POST /reconciliation/accept`, proposition
`vat_liability`, `details`, « *depuis la release de l'Epic TVA-4b* ») ; les lignes des codes de l'epic que
l'acceptation réemploie dans `failed[]` (`VAT_RETURN_NOT_FOUND`, `VAT_RETURN_NOT_FILED`, `VAT_RETURN_PAID`,
`VAT_SETTLEMENT_ACCOUNT_MISSING`) nomment aussi `POST /reconciliation/accept`, élément de `failed[]` — ligne complétée
si son propriétaire (Epic 84, tva4b-1, tva4b-3) l'a écrite, créée sinon (un seul site par code) ; tva4b-7 reste le
filet (C-7-10).

**AC-21 — Manuel et captures.** Aucun contrôle visible : **ni capture, ni manuel utilisateur** dans cette story ;
la sous-section du manuel FR « Payer le décompte » (`sec:decompte-tva-payer`) est de **tva4b-5** (D-5.1) ; le
paragraphe du rapprochement « Le paiement d'un décompte de TVA » (`sec:matching-tva`, qui y renvoie) et les captures du
rapprochement sont de tva4b-6 (AC-16, D-6.2). Le manuel d'administration
n'est pas touché (aucun réglage, aucune variable).

**AC-22 — Aucune migration, aucun changement de contrat existant.** Champs et valeurs **ajoutés** seulement
(`candidateType`, `vatLiability`, `type` d'acceptation, `kind` d'annulation, clé d'audit). ⚠️ Un client qui
énumérait exhaustivement `candidateType` ou `kind` rencontrera une valeur neuve : le dire à l'API externe (AC-20) et
aux notes de version.

## Tasks / Subtasks

- [x] **T0 — Étape 0 (recontrôle, cité au Change Log)** : relire au code de la branche, fusionnées tva4b-1 et tva4b-3,
  les points D-1.1 à D-3.3 des Dépendances (colonne, index, aide du compte de décompte, inventaire C-1-18, référence
  normalisée, `VAT_RETURN_PAID`) ; recompter l'inventaire de l'AC-16 (`grep -rn "matched_entry_id = NULL"
  crates/kesh-db/src crates/kesh-api/src`, `grep -rn "payment_entry_id" crates/*/src`) ; relever les lignes citées ici
  si elles ont bougé. (AC-1, AC-16)
- [x] **T1 — Tests d'abord** (section « Tests prescrits ») : écrire T-1 à T-33 ; constater qu'ils rougissent (ou ne
  compilent pas) sans le code. (tous)
- [x] **T2 — kesh-db, la cible** (AC-1, AC-3, AC-8 rang 3-4, AC-13) :
  - [x] `vat_returns::lock_for_payment_in_tx` (réemploi des deux aides privées ; doc de l'ordre des verrous) ;
    inscrire `vat_liabilities::mark_paid_in_tx` et `clear_payment_in_tx` à l'inventaire clos C-1-18 du doc-comment
    de `vat_returns.rs` ; extraire le rang 3 de `verrouiller_rangs_2_a_4` en `verrouiller_exercices_du_paiement`
    (AC-8.3 ; dépôt inchangé, ses tests en sont la preuve) ;
  - [x] module `vat_liabilities.rs` (`VatLiabilityTarget`, `VatLiabilityKind` et sa constante `ALL`,
    `PayableVatLiability` et sa `cle_de_tri()`, `PayableFacts` (avec `periodicity`), `VatLiabilityRefusal`, cinq
    fonctions, noms d'audit et les deux constructeurs de trace), déclaré dans
    `repositories/mod.rs` ; `VAT_RETURN_BY_PAYMENT_ENTRY_SQL` publique (AC-13).
- [x] **T3 — kesh-reconciliation, la note** (AC-4) : module `vat_liability.rs`, référence cherchée par
  `CreditorReference::trouver_dans` (tva4b-3, déjà fusionnée à l'étape 0 ; `matching.rs` n'est pas touché),
  constantes nommées des poids, tests unitaires ; export dans `lib.rs` et doc de module.
- [x] **T4 — kesh-api, la proposition** (AC-5, AC-6) : `CandidateType::VatLiability`, champ `vat_liability` de
  `ReconciliationCandidate`, lecture `find_payable` une fois avant la boucle, ajout des candidates dans les deux
  branches de sens, `candidate_rank` et `order_candidates` (rang, score).
- [x] **T5 — kesh-api, l'acceptation** (AC-7 à AC-11) : variante d'entrée, pré-vol, module `reconciliation_vat.rs`
  (`accept_one_vat_liability`), aides extraites et partagées avec `accept_one_rule` (compte de banque ; mappage des
  refus de `create_in_tx`) sans changer un seul code ni `details` de la règle, libellé dans la langue comptable,
  `vatLiability` d'`AcceptedProposal`, audit ; raison du registre `mark_reconciled_in_tx` de
  `bank_account_closed_inventory.rs` complétée (nouvel appelant) ; le commentaire de `accept_batch` (« pour les six
  genres », avant l'aiguillage) et la doc d'`AcceptedProposal` (« `invoice_id` : `0` pour `split`, `rule` et
  `supplier_invoice` ») suivent (sept genres ; `0` aussi pour `vat_liability`).
- [x] **T6 — kesh-db, l'annulation** (AC-12 à AC-14) : variante `VatLiability`, `refine_vat_liability`, place après
  l'étape (3), étape 6 ter, audit, `ReconciliationCancellation` et `ReconciliationView` portent la cible ; la doc de
  tête du module (genres) suit ; `GESTES_VERROUILLANTS_CODE` et la liste locale du test de
  `bank_account_closed_inventory.rs` reçoivent les deux appels neufs (AC-14).
- [x] **T7 — kesh-api, les réponses** (AC-15) : `vatLiability` des deux réponses ; `paymentEntryId` du décompte si
  absent.
- [x] **T8 — Inventaires** (AC-16) : test de lecture des sources ; y ajouter le test « seul site » des deux codes
  d'audit du paiement (T-30, AC-1).
- [x] **T9 — i18n, audit, docs** (AC-19, AC-20) : quatre locales, `ACTIONS`, ligne `vat_liabilities.rs` de
  `SITES_INDIRECTS`, `sitesTotal` recompté, `docs/api-external.md` (section et table du § 10).
- [x] **T10 — Mutations** (section « Mutations prescrites ») : chacune jouée, rougeur relevée au Change Log, code
  rétabli.
- [x] **T11 — Gates** (au dernier commit de code, `CLAUDE.md` § *Test Locally First*) : `cargo fmt`, `clippy -D
  warnings`, nextest complet (la story touche des dépôts `kesh-db` : **gate complet même en cours de boucle**),
  Vitest (`i18n-keys`, `failed-proposal-label` inchangé ici), E2E Playwright partiel du rapprochement (aucun écran
  touché ; `gate-ci` et E2E complet à la fin de l'epic).

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**Unitaires, `crates/kesh-reconciliation/src/vat_liability.rs` (`mod tests`)**

- **T-1** débit de 1234.55, référence structurée `RF18 5390 0754 7034` (espacée, minuscules mêlées), cible dû 1234.55
  de référence `RF18539007547034` → total 1,00, `referenceMatched`, `amountGap` `None`.
- **T-2** même référence, débit de 1235.10 → 0,60, `amountGap = 0.55`.
- **T-3** sans référence, débit de 1234.55 → 0,40, `referenceMatched = false`.
- **T-4** **sens** : cible de remboursement (−300.00) contre un débit de 300.00 → aucune proposition ; contre un
  crédit de 300.00 → 1,00 avec la référence. Cible due contre un crédit → aucune. Montant nul → aucune ; `-0.00` →
  aucune.
- **T-5** référence trouvée dans `details` (texte libre « Paiement TVA RF18539007547034 T3 », et « RF18 5390 0754 7034
  T3 » en groupes de quatre) → 1 ; la même référence collée à un mot (« XRF18539007547034 », « RF185390075470345 » :
  une suite alphanumérique plus longue) → 0 ; une référence de 5 caractères valide (`RF741` : ISO 11649 réussi ; `RF181`, écrit par la rédaction d'origine, échoue
  au MOD-97 et ne peut être stockée) présente à l'égalité dans `reference` → 1, précédée d'une lettre dans `details`
  (« XRF741 ») → 0 (C-4-3 : les bornes sont celles de `trouver_dans`, qui doit
  rendre exactement ces résultats — le test appelle le vrai `trouver_dans`, non un double).
- **T-6** préfixe commun seulement (`RF185390075470` contre `RF18539007547034`) → référence 0 (jamais de demi-score) ;
  référence stockée **absente** (remboursement sans RF) → référence 0 quel que soit le texte, total au plus 0,40
  (C-4-14).
- **T-7** tri : deux cibles au seul montant → `period_end` croissant, puis `revision`, puis `id` (par `cle_de_tri()`,
  dont un test unitaire asserte la valeur pour un décompte) ; une cible à 0,60 et une à 0,40 → celle à 0,60 d'abord.
- **T-8** `contactScore` toujours 0 ; total jamais > 1.

**Dépôt, `crates/kesh-db/tests/vat_liabilities_repository.rs` (`#[sqlx::test]` sur le squash)**

- **T-9** `find_payable` : rend un `filed`, un `reopened`, un `superseded` au montant confirmé et non payés — **dont
  un sans `rf_reference`** (remboursement, `amount_due < 0`) ; n'inclut pas un brouillon, un décompte sans
  `amount_due`, à `amount_due = 0`, payé, ni ceux d'une autre société ; borne de 200 et ordre.
- **T-10** `mark_paid_in_tx` pose la colonne et incrémente `version` ; un second appel rend une erreur sans écrire ;
  `clear_payment_in_tx` la retire, `version + 1` ; avec un autre `payment_entry_id` → `DbError::Invariant`, rien
  d'écrit ; `mark_paid_in_tx` sur un brouillon forgé en SQL → `DbError::Invariant`, rien d'écrit ;
  `find_by_payment_entry` (deux lectures) ; tout scopé par société.
- **T-12** `lock_for_payment_in_tx` : prend l'exercice de la date (une transaction concurrente qui tient cet exercice
  `FOR UPDATE` fait attendre le geste — patron `attendre_une_requete_en_cours`) ; `NotFound` pour une autre société.
  `verrouiller_exercices_du_paiement` appelée seule (sans rang 4) prend le même exercice : même entrelacement ;
  les tests du dépôt existants (`vat_returns`) restent verts sans retouche.
- **T-31** ordre des verrous de l'**annulation** (mutation M7) : une transaction qui tient l'exercice de l'écriture de
  paiement puis demande la ligne `vat_returns` (un geste de décompte, dans l'ordre du dépôt) et l'annulation du
  rapprochement du même paiement s'entrelacent (`attendre_une_requete_en_cours`) : l'une attend l'autre, **aucun
  interblocage** (1213) ; avec la précision faite **avant** le verrou de l'exercice (M7), le cycle se produit et le test
  rougit. *(Remplacé à la revue de code P1, M1 : ce test tenait l'exercice puis demandait la ligne en exclusif, un
  ordre qu'aucun geste réel n'emploie — vert par construction. Il devient trois tests à deux connexions contre un vrai
  geste de décompte, `lock_for_payment_in_tx` : **(a)** `t31a_…` — un tiers tient l'exercice, l'annulation l'attend la
  première, le geste arrive ; sans la sentinelle de l'étape 3 zéro, 1213 ; **(b)** `t31b_…` — un tiers tient la
  sentinelle, le geste l'attend le premier, l'annulation arrive ; avec la précision avant la sentinelle (M7), 1213 ;
  **(c)** `t31c_…` (`kesh-api`) — un lot « éclatement puis `vat_liability` » attend l'exercice, le geste arrive ; sans la
  sentinelle en tête de lot, 1213. Chacun exige que les deux aboutissent.)*
- **T-32** plan de `find_by_payment_entry` en forme **verrouillante** (`EXPLAIN` de `VAT_RETURN_BY_PAYMENT_ENTRY_SQL`
  avec ` FOR UPDATE`) : passe par l'index de `payment_entry_id` (`idx_vat_returns_payment_entry`), non par un
  parcours de la société (patron du test de plan T-a12 de la 30-1a) ; le test échoue si l'index est retiré. Volet (b),
  la lecture est bien **verrouillante** au geste : une transaction tient la ligne `vat_returns` du décompte payé
  (`SELECT … FOR UPDATE`) ; l'annulation du rapprochement de son paiement est observée **en attente sur la lecture de
  la précision** (`attendre_une_requete_en_cours` avec les motifs `payment_entry_id` et `FOR UPDATE` : le texte de l'`UPDATE` de `clear_payment_in_tx` ne porte pas `FOR UPDATE`).
  Le volet (a) ne le voit pas (il construit lui-même la forme verrouillante), ni T-31 : sans le verrou de la précision,
  `clear_payment_in_tx` prend la même ligne plus tard (étape 6 ter), toujours après l'exercice — l'annulation
  attendrait alors sur l'`UPDATE vat_returns`, et le volet (b) rougit. *(Revue de code P1, L5 : la lecture est
  désormais toujours ordinaire, le `FOR UPDATE` porte sur la seule ligne trouvée, par sa clé primaire — le volet (a)
  asserte le plan de la lecture ordinaire ; le volet (b) reste juste, le verrou de la ligne portant les motifs
  `payment_entry_id` et `FOR UPDATE` ; volet **(c)** neuf, `t32c_…` : l'annulation d'une écriture propre ordinaire,
  tenue ouverte, ne fait pas attendre un tiers qui pose le paiement d'une écriture plus récente.)*
- **T-34** *(revue de code P2, M1)* l'annulation contre une **vraie création d'écriture** du même exercice
  (`create_in_tx`, deux connexions, un tiers qui tient l'exercice ordonne la file d'attente ; une écriture plus
  récente est posée d'abord, pour que l'écriture annulée ne soit pas la dernière de l'exercice — sinon le cycle
  antérieur du plancher de numérotation se mêlerait à la mesure) : **(a)** `t34a_…` — annulation ordinaire, la création
  tient l'exercice la première : les deux aboutissent sans 1213 ; sous M20 (sentinelle pour toute écriture propre),
  1213 ; **(b)** `t34b_…` — paiement de TVA, l'annulation prend l'exercice la première : les deux aboutissent sans
  rejeu ; **(c)** `t34c_…` — paiement de TVA, la création tient l'exercice la première : **exactement une victime
  1213** (le cycle déclaré), qui, rejouée, aboutit — une contre-passation, une saisie ; **(d)** `t34d_…` — la lecture
  hors transaction revue sous verrou : une lecture qui dit « ne paie rien » sur l'écriture tenue → `Invariant`, rien
  d'écrit ; une lecture qui nomme une autre écriture → sentinelle prise, le geste aboutit.
- **T-33** `VatLiabilityKind::ALL` épuisée, par **lecture des sources** de `vat_liabilities.rs` (patron des inventaires
  clos, lexique `crates/kesh-db/tests/lexique/mod.rs`) : (a) les variantes déclarées d'`enum VatLiabilityKind` et les
  éléments de `pub const ALL` forment le même ensemble, sans doublon, diff dans les deux sens — un `match` qui rendrait
  l'index de chaque variante ne le prouve pas : une variante ajoutée au `match` et oubliée dans `ALL` y passerait ; (b)
  les variantes de `VatLiabilityTarget` et celles de `VatLiabilityKind` portent les mêmes noms (l'Epic 87 ajoute les
  deux) ; (c) `find_payable` et `find_by_payment_entry` parcourent `ALL` (un corps qui ne le nomme pas rougit en se
  nommant). Chaque volet a son cas construit qui rougit (sorte retirée de `ALL`, cible sans sorte, fonction hors `ALL`).

**Route, `crates/kesh-api/src/routes/reconciliation.rs` (`candidate_order_tests`)**

- **T-11** non-régression : sur les listes des tests existants de `candidate_order_tests` (factures triées par
  `propose_matches`, règle en dernier), l'ordre après le nouveau `order_candidates` est identique ; une
  `vat_liability` à 1,00 passe devant une facture fournisseur à 0,50 ; une `vat_liability` à 0,40 derrière une facture
  à 0,50 ; la règle reste derrière toute `vat_liability`.

**API, `crates/kesh-api/tests/reconciliation_vat_liability_e2e.rs`** (décompte déposé, référence et montant posés
par `PUT …/payment` de tva4b-3 — ou, à défaut au moment du développement, par un appui de test documenté)

- **T-13** proposition : un débit au montant et à la référence d'un décompte payable reçoit `candidates[0]` de type
  `vat_liability` avec l'objet de l'AC-5 (`direction: "payment"`, `vatReturn.periodicity: "quarterly"` pour un
  décompte trimestriel) ; un crédit de remboursement aussi
  (`direction: "refund"`), **y compris un décompte sans référence RF** (`rfReference: null`, `referenceMatched:
  false`, score 0,40) ; un brouillon et un décompte payé ne sont jamais proposés.
- **T-14** acceptation d'un paiement : `accepted[0].journalEntryId`, l'écriture (date de valeur, deux lignes : banque
  au crédit, compte `VatSettlement` au débit, montant de la transaction, libellé dans la langue comptable, journal
  Banque), transaction `reconciled`, `vat_returns.payment_entry_id` = l'écriture, `version + 1`, trois traces
  (AC-11) sous le même acteur, dont les clés de `details` de `vat_return.paid` (`bank_transaction_id`, `bank_account_id`,
  `payment_entry_id`, `direction`, `transaction_amount`, `amount_due`, `amount_gap`, `rf_reference`, `reference_matched`,
  `score`) et de `reconciliation.accepted` sont lues une à une, en `snake_case` (AC-11 ; C-4-19).
- **T-15** acceptation d'un remboursement (crédit), **sans référence RF** : accepté, sens des lignes inversé (banque au
  débit, compte de décompte au crédit) ; `direction: "refund"` ; `payment_entry_id` posé.
- **T-16** montant différent avec référence : accepté, `vatLiability.amountGap`, écriture au montant de la
  transaction, écart à l'audit.
- **T-17** refus, chacun dans `failed[]` en `200` avec son code exact, **rien d'écrit** (ni écriture, ni lien, ni
  colonne, ni trace) : `VAT_RETURN_NOT_FOUND` (id inconnu ; id d'une autre société — mêmes `details`),
  `VAT_RETURN_NOT_FILED`, `VAT_PAYMENT_NOT_CONFIRMED`, `VAT_RETURN_NOTHING_DUE`, `VAT_RETURN_PAID`,
  `RECONCILIATION_TRANSACTION_NOT_DEBIT` (crédit pour un dû), `…_NOT_CREDIT`, `VAT_LIABILITY_NO_LONGER_MATCHES`
  (référence et montant changés entre-temps), `VAT_SETTLEMENT_ACCOUNT_MISSING` (rôle retiré), `PERIOD_LOCKED`
  (borne du verrou après la date de valeur), `ACCOUNT_FROZEN` (compte de décompte gelé à la date).
- **T-18** ordre des refus : un brouillon visé par un débit dans le mauvais sens rend `VAT_RETURN_NOT_FILED` (rang
  3 avant 4).
- **T-19** lot : deux propositions du même lot visent le même décompte → une acceptée, l'autre `VAT_RETURN_PAID` ; une
  troisième proposition `rule` du même lot est acceptée (succès partiel, `200`).
- **T-20** deux lots concurrents sur deux comptes bancaires, même décompte : un seul paiement, l'autre
  `VAT_RETURN_PAID` (entrelacement par `attendre_une_requete_en_cours`) ; aucun 500.
- **T-21** une date de valeur dans une période de TVA **déposée** : acceptée (aucune ligne codée) — l'écriture n'est
  ni refusée `VAT_PERIOD_FILED`, ni comptée.
- **T-22** annulation : `POST …/cancel` → `kind: "vat_liability"`, `reversalJournalEntryId`, `payment_entry_id` NULL,
  `version + 1`, traces `vat_return.payment_cancelled` et `reconciliation.cancelled` (`vatLiabilityTarget`), dont les clés
  de `details` sont lues une à une : `bank_transaction_id`, `payment_entry_id`, `reversal_journal_entry_id` (AC-14, en
  `snake_case`) ; `matchedEntryId`, `reversalJournalEntryId`, `vatLiabilityTarget` (en `camelCase`, C-4-19) ; la vue
  `GET …/transactions/{id}` avant annulation et la réponse d'annulation portent `vatLiability` (avec
  `vatReturn.periodicity`) ; `GET /api/v1/vat-returns/{id}` porte
  `paymentEntryId` avant l'annulation, `null` après (D-1.4) ; aucune ligne ajoutée à
  `vat_return_settlement_cancellations` (C-0-11).
- **T-23** après annulation, la transaction revient en proposition avec le décompte ; nouvelle acceptation possible.
- **T-24** deux sociétés : la proposition de B ne voit jamais le décompte de A ; l'acceptation par B d'une cible de A
  rend `VAT_RETURN_NOT_FOUND`.
- **T-25** clé d'API `read-write` : acceptation et annulation, l'acteur des traces est la clé (`actor_type =
  'api_key'`) ; Lecteur → `403` sur l'acceptation.
- **T-26** décompte payé : `PUT /vat-returns/{id}/payment` → `409 VAT_RETURN_PAID` (tva4b-3) et `DELETE …/settlement`
  → `409 VAT_SETTLEMENT_PAID` (tva4b-1) ; après annulation du rapprochement, les deux redeviennent possibles.
- **T-27** annulation refusée (exercice de l'écriture de paiement clos ; ou verrou de période) : erreur actuelle,
  `payment_entry_id` **reste** posé, aucune trace.
- **T-28** corps : `target.kind` inconnu → `400` de tout le lot (message de l'extracteur) ; `target.id = 0` → `400`
  du pré-vol ; le message de `type` inconnu liste sept valeurs.

**Inventaire, `crates/kesh-api/tests/vat_payment_inventory.rs`** (lexique)

- **T-29** AC-16 (a) et (b), diff dans les deux sens ; un site neuf rougit en se nommant, une entrée sans site rougit.

**i18n**

- **T-30** `audit_label_registry` (existant) vert avec les deux actions neuves et la ligne `vat_liabilities.rs` de
  `SITES_INDIRECTS` (ses deux tests d'inventaire : site déclaré, codes lus dans le fichier) ; `i18n-keys.test.ts`
  recompté. **Et « seul site »** (AC-1), que les tests existants ne gardent pas — un littéral `"vat_return.paid"` écrit
  dans un `for_actor` de `reconciliation_vat.rs` serait résolu par l'extracteur, déjà dans `ACTIONS`, et ne ferait rien
  rougir —, par un test de lecture des sources (patron `bank_account_closed_inventory.rs`, source assainie — commentaires et
  `mod tests` masqués) ajouté à `vat_payment_inventory.rs` : parmi les sources Rust de production (`crates/*/src/**/*.rs`),
  les littéraux `"vat_return.paid"` et `"vat_return.payment_cancelled"` n'apparaissent que dans `vat_liabilities.rs` (et
  dans le tableau `ACTIONS` d'`audit_labels.rs`) — catalogues `.ftl`, frontend et documentation hors périmètre ; un cas
  construit (littéral posé dans `reconciliation_vat.rs`) rougit en nommant le fichier (mutation M16, forme littérale).

## Mutations prescrites (règles critiques ; chacune doit faire rougir au moins un test, relevé au Change Log)

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | retirer la garde de sens de `propose_vat_liabilities` | T-4 |
| M2 | retirer `refuse_wrong_direction` de l'acceptation | T-17 (`…_NOT_DEBIT`) |
| M3 | remplacer `trouver_dans` par une recherche de la référence **comme sous-chaîne** du champ (sans borne de mot) | T-5 |
| M4 | retirer le contrôle `payment_entry_id` posé (`VAT_RETURN_PAID`) **et** le `WHERE payment_entry_id IS NULL` | T-19, T-20 |
| M5 | lire la cible par une lecture ordinaire au lieu de `lock_for_payment_in_tx` | T-20 (ou T-17 `NO_LONGER_MATCHES` sous course) |
| M6 | traiter `VatLiability` comme `Entry` dans `cancel_in_tx` (pas de `clear_payment_in_tx`) | T-22, T-23 |
| M7 | faire la précision `refine_vat_liability` **avant** l'étape (3) | T-31 |
| M8 | `order_candidates` par rang seul | T-11 |
| M9 | `find_payable` sans filtre `company_id` | T-24 |
| M10 | ne pas recalculer la note sous verrou (étape 5) | T-17 (`VAT_LIABILITY_NO_LONGER_MATCHES`) |
| M11 | supprimer `grouped_settlements::unlink_group_transaction_in_tx` du registre de l'inventaire | T-29 |
| M12 | retirer `VatLiabilityKind::Return` de `ALL` (ou faire passer `find_payable` hors de `ALL`) | T-33 |
| M13 | ôter l'index `idx_vat_returns_payment_entry` du schéma de test ; **ou** faire lire la précision de `cancel_in_tx` sans ` FOR UPDATE` | T-32 (a) pour l'index, T-32 (b) pour le verrou |
| M14 | retirer `clear_payment_in_tx(` de `GESTES_VERROUILLANTS_CODE` et le placer après la revérification (6 bis) | `the_last_acquisition_rule_sees_each_locking_token` |
| M15 | exiger `rf_reference` non NULL dans `find_payable` ou à l'étape 3 de l'AC-8 | T-9, T-13, T-15 |
| M16 | retirer la ligne `vat_liabilities.rs` de `SITES_INDIRECTS` ; **ou** construire la trace `vat_return.paid` par `for_actor` dans `reconciliation_vat.rs` — avec `cible.paid_action()` (non littéral) ou avec le littéral `"vat_return.paid"` | ligne retirée, ou forme non littérale sans ligne pour `reconciliation_vat.rs` : `tout_site_dont_l_action_n_est_pas_litterale_est_inventorie` (T-30) ; forme non littérale accompagnée d'une ligne nommant `reconciliation_vat.rs` : `les_codes_de_l_inventaire_sont_verifies_dans_le_fichier_de_leur_site` (les littéraux n'y sont pas) ; forme littérale, que rien d'existant ne voit : le test « seul site » de T-30 |
| M17 | *(revue de code P1)* retirer la sentinelle de l'étape 3 zéro de `cancel_in_tx` | T-31 (a) |
| M18 | *(revue de code P1)* retirer la sentinelle de tête de lot d'`accept_batch` | T-31 (c) |
| M19 | *(revue de code P1)* rendre à la précision verrouillante son `FOR UPDATE` par l'index (sans lecture préalable) | T-32 (c) |
| M20 | *(revue de code P2)* prendre la sentinelle pour toute écriture propre (ignorer la lecture hors transaction) | T-34 (a), T-34 (d) |

*(Revue de code P1 : M7 se mesure désormais par T-31 (b) — précision faite avant la sentinelle.)*
*(Revue de code P2 : M17 — la sentinelle retirée — rougit T-31 (a), T-31 (b) et T-34 (c), joués seuls ; M18 seule
rougit T-31 (c) ; M19 seule rougit T-32 (c).)*

## Dev Notes

### État du code lu (worktree, tête `dcdc94494`)

- **Proposition** (`routes/reconciliation.rs:1216-1782`) : passe 1 transactions `pending` (`limit + 1`) ; passe 2 par
  transaction, selon le signe, `TxDocuments::Supplier` (débit) ou `::Client` (crédit) ; passe 3 contacts ; passe 4
  note et règle ; `order_candidates` en **dernier geste** sur `candidates`. Les candidates `vat_liability` se calculent
  en passe 4, depuis la liste lue **une fois** avant la boucle (après le contrôle du compte, `ba_check`), pour chaque
  transaction CHF non nulle. Ne pas lire `find_payable` pour une page sans transaction.
- **Acceptation** : `accept_once` ouvre une transaction, prend `with_account_lock`, appelle `accept_batch` (lecture du
  lot — vue ouverte —, puis une proposition par point de sauvegarde), puis `recheck_not_provider_locked_in_tx`. Le
  rejeu sur interblocage est dans `post_accept`. ⚠️ La vue du lot est ouverte avant toute proposition : **toute**
  lecture de `vat_returns` du geste est verrouillante (AC-8.3).
- **Règle** (`accept_one_rule`, 4648-5265) : les étapes 1, 1 bis (compte de banque) et le bloc de mappage des refus de
  `create_in_tx` (≈ 5040-5110) sont les deux aides à extraire (C-4-8). Leurs codes et `details` ne changent pas d'un
  octet : les tests de la règle (`reconciliation_rules_e2e.rs`, `reconciliation_e2e.rs`) en sont la preuve.
- **Annulation** (`reconciliation_cancel.rs`) : étapes (1) verrou de la transaction, (2) `classify` verrouillant,
  (3) écriture et exercice `FOR UPDATE` (ligne 793), `ensure_open_in_tx`, (3 bis) `cancel_blocker`, (3 ter)
  attente confirmée, (4) motifs, (5) lien défait (ligne 864), (5 bis) lignes sœurs de prestataire, (6) règlement ou
  contre-passation (ligne 920 ; `Entry` ligne 970), (6 bis) compte clos verrouillé (ligne 985), (7) audit (ligne
  1021). La précision `refine_vat_liability` se place entre (3) et (3 bis) ; `clear_payment_in_tx` entre (6) et
  (6 bis).
- **Ordre des verrous des décomptes** : `vat_returns.rs`, doc de tête. Acceptation : rangs 1, 2, 3 (exercice de la
  date du paiement), 4 ; l'écriture créée ensuite reprend l'exercice déjà tenu et lit `vat_returns` en partagé
  (lignes déjà tenues). Annulation : rangs 3 (étape 3) puis 4 (précision) ; rangs 1 et 2 sautés, jamais inversés.
  Cycles résiduels avec d'autres gestes du lot (une règle du même lot tient un exercice avant la sentinelle d'une
  proposition `vat_liability` suivante) : détectés par InnoDB (1213) et **rejoués** par `post_accept` — même
  traitement que le cycle déjà documenté de `validate_taggable_in_tx` (« Global Lock Order », Pattern 5).
- **Compte de décompte** : `company_invoice_settings::lock_usable_role_account` (`company_invoice_settings.rs:2098`,
  privée, `FOR UPDATE`) sait lire un rôle imputable du bon type ; tva4b-1 en factorise la requête et le contrôle dans
  une fonction paramétrée par le verrou (sa fiche, § « Le compte de décompte et l'arrondi ») : `pub
  usable_role_account(conn, company_id, role, expected, lock: AccountLock) -> Result<Option<i64>, DbError>` et son
  enrobage `pub usable_settlement_account(conn, company_id, lock)`, **publics**, donc visibles de `kesh-api`, où vit
  l'étape 6 (D-1.3). Ne pas en écrire une seconde.

### Ce qui doit être préservé

- Tous les types d'acceptation existants, leurs codes, leurs `details`, l'ordre de `candidates` (AC-6, T-11), le
  masquage de la règle et son rejeu, le contrat de `warnings`.
- Le classement de l'annulation pour les quatre genres existants (codes `invoice_settlement`, `supplier_settlement`,
  `grouped_settlement`, `entry`) et leurs refus ; l'exemption étroite du rang 3 ; le retrait seul d'un virement.
- L'inventaire C-1-18 : aucune autre colonne d'un décompte non brouillon n'est écrite ; aucune ligne de
  `vat_return_lines`.
- La table `vat_return_settlement_cancellations` (C-0-11) : jamais écrite ni lue par cette story ; l'écriture de
  décompte, sa comptabilisation et son annulation (tva4b-1) ne changent pas.
- **Entre la fusion de cette story et celle de tva4b-6**, l'écran de rapprochement existant n'a pas de branche
  `vat_liability` (`ReconciliationProposals.svelte` : le bras par défaut afficherait la candidate comme une facture aux
  champs `null`, et l'acceptation ne la prendrait pas). Sans effet hors epic — il sort entier, une seule release —,
  mais **aucune fixture d'E2E de cette story ne dépose un décompte confirmé sur la base du rapprochement existant** :
  l'E2E partiel de T11 ne le rencontre pas, ceux de tva4b-6 le couvrent.
- `journal_frozen_inventory.rs` : aucun littéral SQL neuf n'écrit `journal_entries` / `journal_entry_lines` (le geste
  passe par `create_in_tx` et `reverse_in_tx`) — le registre ne change pas ; s'il rougit, c'est un écart de la
  story.

### Inventaire de l'AC-16 (relevé au code, à recompter à l'étape 0)

`grep -rn "matched_entry_id = NULL" crates/kesh-db/src crates/kesh-api/src` (hors tests) : trois littéraux —
`reconciliation_cancel.rs:867` (`cancel_in_tx`, étape 5), `reconciliation_cancel.rs:908` (`cancel_in_tx`, étape 5 bis),
`grouped_settlements.rs:2325` (`unlink_group_transaction_in_tx`). `DELETE FROM bank_transactions` : aucun site de
production (un seul, dans un test d'`invoices.rs:5109`) ; la suppression d'un import refuse une transaction
rapprochée (`bank_imports.rs:702`, `is_reconciled`). Clé `bank_transactions.matched_entry_id … ON DELETE SET NULL` :
la suppression de l'écriture est refusée avant (`MatchedBankTransaction`), et la clé `RESTRICT` de `payment_entry_id`
(tva4b-1) la refuserait de toute façon.

### Sécurité

- Multi-société partout (AC-17) ; aucune donnée d'une autre société ne transparaît par un code ou un `details`.
- « Propose, ne crée jamais » : aucune acceptation sans proposition équivalente (étape 5 de l'AC-8) ; aucune
  acceptation automatique ; aucun décompte créé ni modifié hors de `payment_entry_id` et `version`.
- Aucune route neuve, aucun droit neuf.

### Dérogation à la règle de splitting

Modules touchés : `kesh-db` (`vat_liabilities.rs` neuf, `vat_returns.rs` une fonction, `reconciliation_cancel.rs`),
`kesh-reconciliation` (`vat_liability.rs` neuf), `kesh-api` (`reconciliation.rs`, `reconciliation_vat.rs` neuf,
`audit_labels.rs`), `kesh-i18n` (catalogues), `docs/api-external.md` : quatre crates, **un seul domaine métier** (le
rapprochement bancaire, avec sa cible TVA). La story est déjà découpée au kickoff (serveur ici, écran en tva4b-6) et ne
se découpe pas davantage (consigne de l'orchestrateur). Risque accepté : une revue sur un périmètre de trois
dépôts ; atténuation : modules neufs pour l'essentiel, gestes existants appelés et non réécrits. **Découpage
proposé à l'orchestrateur, non appliqué** : tva4b-4a (cible, note et proposition, AC-1 à AC-6) et tva4b-4b
(acceptation, annulation, inventaires, AC-7 à AC-16).

**Jugement de la validation P1 (le signal est levé, la dérogation tient sous condition).** Au sens de la règle, cette
story satisfait le premier critère : par modules de premier niveau elle en touche **plus de cinq**
(`kesh-db/repositories/{vat_liabilities, vat_returns, reconciliation_cancel}`, `kesh-reconciliation/vat_liability`,
`kesh-api/routes/{reconciliation, reconciliation_vat}`, `audit_labels`, `kesh-i18n`, deux registres de tests d'inventaire) ;
« un seul domaine métier » ne l'en dispense pas. Le second critère (non-convergence) ne se mesure pas à la première
passe. Décision : **garder une seule story à P1**, et **appliquer le découpage 4a/4b si P2 rend un MEDIUM ou plus qui
ne vient pas d'une remédiation de P1 (défaut d'origine neuf), ou si une passe ultérieure rend un finding qui naît d'un
correctif** — la couture est propre (4a : lecture seule, aucune écriture, aucun verrou de décompte ; 4b : tout ce qui
écrit, prend des verrous ou défait), 4b dépendant de 4a par `VatLiabilityTarget`, `PayableVatLiability` et
`propose_vat_liabilities`. Les ACs se répartissent sans reprise : 4a AC-1 (types, `find_payable`) à AC-6 et AC-17
(lecture), T-1 à T-11, T-13, T-33 ; 4b le reste.

### Dépendances (à recontrôler à la validation et à l'étape 0)

**tva4b-1 — L'écriture de décompte, côté serveur**
- D-1.1 La migration `20261215000001_vat_return_payment.sql` déclare `vat_returns.payment_entry_id BIGINT NULL`,
  clé étrangère vers `journal_entries(id)` `ON DELETE RESTRICT`, **avec un index** utilisable par
  `WHERE company_id = ? AND payment_entry_id = ?` (la clé crée un index sur la colonne ; l'index retenu est composé
  `(payment_entry_id, company_id)`, voir l'annotation ci-dessous — le plan se vérifie par `EXPLAIN`, T-32). *(tva4b-1 AC-1 et C-1-16,
  depuis sa validation P2, écrivent l'index composé `idx_vat_returns_payment_entry (payment_entry_id, company_id)` :
  `payment_entry_id` en tête sert la clé étrangère, `company_id` ensuite couvre les deux égalités de la lecture ; T-32
  asserte que c'est lui que le plan emploie. Annoté à la validation P2 : cette parenthèse disait « à une colonne ».)*
- D-1.2 La migration trie la colonne au garde `journal_entries_modification.rs` (`REFERENCES_TRIEES`) comme possédée
  par la transaction bancaire (« `MatchedBankTransaction` — l'écriture de paiement appartient à sa transaction ;
  `payment_entry_id` la désigne ») et l'ajoute à l'inventaire C-1-18 du doc-comment de `vat_returns.rs` comme colonne
  réservée à tva4b-4 ; l'entité `VatReturnRecord` et `COLONNES` la lisent.
- D-1.3 Une aide **publique** (`pub`, non `pub(crate)` : l'étape 6 vit dans `kesh-api`) unique qui rend le compte de
  rôle `VatSettlement` utilisable (actif, imputable, type attendu par `VAT_SETTING_ACCOUNT_TYPES`) en
  `LOCK IN SHARE MODE` sous la transaction de l'appelant, ou `None` ; tva4b-4 en tire `VAT_SETTLEMENT_ACCOUNT_MISSING`
  et n'en écrit pas une seconde. **La fiche de tva4b-1 la nomme et la déclare publique** (§ « Le compte de décompte et
  l'arrondi », depuis sa validation P1) : `pub usable_settlement_account(conn, company_id, lock: AccountLock) ->
  Result<Option<i64>, DbError>`, `AccountLock::Share` pour ce geste ; `None` porte « absent ou inutilisable », le refus
  nommé est de l'appelant (ici `VAT_SETTLEMENT_ACCOUNT_MISSING` dans `failed[]`). Repli à l'étape 0 seulement si le code
  fusionné s'en écarte (visibilité ou nom) : rendre publique la fonction déjà factorisée et suivre son nom, jamais une
  troisième requête. *(Annoté à la validation P2 : ce point affirmait, à tort dès la date de la P1, que tva4b-1 écrivait
  `pub(crate)` sans nom.)*
- D-1.4 `DELETE …/settlement` refuse un décompte dont `payment_entry_id` est posé (`409 VAT_SETTLEMENT_PAID`) ; la
  réponse de `GET /vat-returns/{id}` expose `paymentEntryId` (sinon tva4b-4 l'ajoute, AC-15).
- D-1.5 Le `.keshbackup` et l'import emportent la colonne (tables entières) ; une sauvegarde antérieure la laisse NULL.

**tva4b-3 — Référence RF et montant à payer, côté serveur**
- D-3.1 `rf_reference` est stockée **normalisée** (sans espaces, majuscules, contrôle ISO 11649 réussi) et
  `amount_due` signée (dû positif, remboursement négatif), au centime.
- D-3.2 `PUT …/payment` est admis sur un décompte non brouillon (au moins `filed` ; `reopened` et `superseded` selon
  sa fiche — la proposition ne voit que ce qui a été confirmé) et prend la ligne `vat_returns` `FOR UPDATE` dans
  l'ordre du dépôt (sentinelle, `vat_years`, versions) : l'acceptation et la confirmation se sérialisent sur elle.
- D-3.3 `PUT …/payment` refuse un décompte payé (`409 VAT_RETURN_PAID`, Q-0-2) et incrémente `version`.
- D-3.4 `kesh_core::types::CreditorReference::trouver_dans` (tva4b-3, AC-3) est publique et rend les références valides
  trouvées dans un texte, sous forme normalisée (`as_str()`) ; la note de cette story (AC-4.2) l'appelle sur quatre
  champs de la transaction et ne recopie aucune règle de recherche. *(Annoté à la validation P4 : l'écart signalé à la
  P1 — tva4b-3 disait sa règle « seule » et non employée par tva4b-4 — est repris là-bas : son AC-3 et sa liste de
  dépendances nomment désormais l'emploi par tva4b-4.)*
- D-3.5 `rf_reference` est **facultative** (tva4b-3, Q-3-3 et C-3-11 : un remboursement n'en a pas) ; `amount_due` est
  la seule donnée dont la confirmation fait un décompte payable (C-4-14).

**tva4b-6 — Le rapprochement et l'écriture de décompte à l'écran**
- D-6.1 Affiche la candidate `vat_liability` (libellé du décompte visé, référence, montant, écart, `referenceMatched`),
  l'accepte par `{ type: "vat_liability", bankTransactionId, target }`, libelle les **codes neufs** de `failed[]`
  (`VAT_PAYMENT_NOT_CONFIRMED`, `VAT_RETURN_NOTHING_DUE`, `VAT_LIABILITY_NO_LONGER_MATCHES`, et ceux de l'epic :
  `VAT_RETURN_NOT_FOUND`, `VAT_RETURN_NOT_FILED`, `VAT_RETURN_PAID`, `VAT_SETTLEMENT_ACCOUNT_MISSING`) dans
  `failed-proposal-label.ts` et son test (décompte des codes recompté), et la confirmation d'annulation du genre
  `vat_liability`.
- D-6.2 Écrit le paragraphe du rapprochement du manuel FR (`sec:matching-tva`, tva4b-6 AC-16, qui renvoie à
  `sec:decompte-tva-payer` de tva4b-5) et prend les captures du rapprochement. Lit `vatLiability.vatReturn.periodicity`
  (AC-5, AC-15) pour le libellé de période (tva4b-6 AC-14). *(Annoté à la validation P4 : ce point disait « le
  chapitre du manuel FR ».)*

**tva4b-5 — L'écran du décompte**
- D-5.1 Lit `paymentEntryId` pour l'état « payé » ; écrit la sous-section du manuel FR « Payer le décompte »
  (`sec:decompte-tva-payer`, tva4b-5 AC « manuel ») — aucune attente de tva4b-4 au-delà. *(Annoté à la validation
  P4 : AC-21 et D-6.2 attribuaient ce chapitre à tva4b-6.)*

**Epic 84** (fait foi) : tables et statuts (84-1), ordre des verrous et inventaire C-1-18 (`vat_returns.rs`), gel
(84-2 : `VAT_PERIOD_FILED` ne vise que les lignes codées — à recontrôler au code, T-21), `404 VAT_RETURN_NOT_FOUND`
(C-0-10), rectificatif et concordance (84-4a, 84-5 : versions `superseded` et `annual`, période 0).

**Epic 83** : aucune interaction ; l'écriture de paiement ne touche aucun compte de TVA due ni d'impôt préalable (la
concordance ne la voit pas).

**Epic 86** (TDFN, forfait) : aucune ; le paiement ne dépend pas de la méthode (un décompte TDFN déposé et confirmé se
paie de même ; C-4-11).

**Epic 87** (acomptes) : ajoute `VatLiabilityTarget::Instalment { vat_instalment_id }`, la valeur JSON
`"vat_instalment"`, ses faits d'affichage (`PayableFacts::Instalment`), ses noms d'audit, et un bras dans chacune des
cinq fonctions de l'AC-1 (table `vat_instalments`, colonnes `rf_reference`, `amount`, `payment_entry_id`) ; son
inventaire d'écrivains s'ajoute à l'AC-16 (a). Aucune route, aucun type d'acceptation, aucun genre d'annulation neuf :
`VatLiability { target }` couvre l'acompte. Son verrou suit l'ordre que l'Epic 87 fixera pour `vat_instalments`
(`lock_payable_in_tx` le porte). **Interfaces posées ici pour 87-5a** (AC-11, AC-12 de sa fiche) : le bras de
l'acompte de `PayableVatLiability::cle_de_tri()` (AC-1, AC-4 (5)) ; `vat_returns::verrouiller_exercices_du_paiement`,
extraite de `verrouiller_rangs_2_a_4` (AC-8.3), pour le rang 3 sans le rang 4 de l'année ; ses deux codes d'audit
ajoutés à la ligne `vat_liabilities.rs` de `SITES_INDIRECTS` (AC-19) et aux deux constructeurs de trace (AC-1).

**Epic 88** (gels) : l'écriture passe par `create_in_tx`, sa contre-passation par `reverse_in_tx` — les deux
appliquent les gels (`edit_permission` et gardes du dépôt) ; aucun geste ne les contourne.

### Project Structure Notes

- Fichiers neufs : `crates/kesh-db/src/repositories/vat_liabilities.rs`,
  `crates/kesh-reconciliation/src/vat_liability.rs`, `crates/kesh-api/src/routes/reconciliation_vat.rs`,
  `crates/kesh-db/tests/vat_liabilities_repository.rs`, `crates/kesh-api/tests/reconciliation_vat_liability_e2e.rs`,
  `crates/kesh-api/tests/vat_payment_inventory.rs`.
- Fichiers modifiés : `crates/kesh-db/src/repositories/{mod.rs, vat_returns.rs, reconciliation_cancel.rs}`,
  `crates/kesh-reconciliation/src/lib.rs`,
  `crates/kesh-api/src/routes/{mod.rs, reconciliation.rs}`, `crates/kesh-api/src/audit_labels.rs`,
  `crates/kesh-api/tests/bank_account_closed_inventory.rs` (raison d'une entrée ; `GESTES_VERROUILLANTS_CODE`, 7 → 9 ;
  liste locale `appels` du test `the_last_acquisition_rule_sees_each_locking_token`),
  `crates/kesh-api/tests/audit_label_registry.rs` (une ligne de `SITES_INDIRECTS`, AC-19),
  `crates/kesh-i18n/locales/*/messages.ftl`, `frontend/src/lib/shared/i18n-keys.test.ts` (compteur, si concerné),
  `docs/api-external.md`.
- Aucun fichier de migration, aucun PDF, pas de `CHANGELOG.md` (notes ci-dessous).

### References

- Conception : `conception-finale.md` § 0 (principes 5, 6), § 6.1, § 6.2, **§ 6.3**, § 7.2 ; `droit-tva.md` § 6.
- Fichier d'epic : noms partagés (routes, refus, audit, propriété), ligne tva4b-4, interfaces Epic 87.
- Registre : C-0-2, C-0-9, Q-0-2, Q-0-3, Q-0-4 ; registre de l'Epic 84 : C-0-3, C-0-9, C-0-10, C-0-11, C-1-18.
- Code : `crates/kesh-reconciliation/src/{matching.rs, manual.rs}` ; `crates/kesh-core/src/types/creditor_reference.rs` (tva4b-3) ; `crates/kesh-api/src/routes/reconciliation.rs`
  (lignes citées) ; `crates/kesh-db/src/repositories/{reconciliation.rs, reconciliation_cancel.rs, vat_returns.rs,
  company_invoice_settings.rs, grouped_settlements.rs, bank_imports.rs}` ; `crates/kesh-api/tests/
  {bank_account_closed_inventory.rs, journal_frozen_inventory.rs}` ; `crates/kesh-db/tests/
  journal_entries_modification.rs`.
- `CLAUDE.md` : § Pattern batch — FailedProposal per-proposal ; § Un appariement automatique propose, il ne crée
  jamais ; § Migration breaking policy (aucune migration ici) ; § Test Locally First (exception `kesh-db`) ;
  § Inventorier les sites non résolus.

## Notes de version

- **Payer le décompte de TVA par le rapprochement bancaire.** Le débit qui paie l'AFC — ou le crédit qui rembourse un
  décompte — est désormais **proposé** au rapprochement avec le décompte déposé qu'il vise, reconnu par le montant
  confirmé et la référence RF quand le décompte en porte une. L'accepter passe l'écriture banque ↔ compte de décompte TVA et marque le décompte payé ;
  annuler le rapprochement défait les deux. Un montant différent est proposé avec un score plus bas et l'écart est
  signalé ; rien n'est jamais rapproché d'office.
- La référence RF d'un décompte est **facultative** pour être proposé : un remboursement, qui n'en porte pas, se
  propose par son montant.
- **API** : candidate `candidateType: "vat_liability"` (objet `vatLiability`), proposition d'acceptation `type:
  "vat_liability"` avec `target: { kind: "vat_return", id }`, genre d'annulation `kind: "vat_liability"`, refus neufs
  dans `failed[]` (`VAT_PAYMENT_NOT_CONFIRMED`, `VAT_RETURN_NOTHING_DUE`, `VAT_LIABILITY_NO_LONGER_MATCHES`, et ceux de
  l'epic). Valeurs ajoutées seulement ; un client qui énumérait ces champs rencontrera une valeur neuve. Audit
  `vat_return.paid` et `vat_return.payment_cancelled`.

## Choix autonomes et questions produit

### Choix

- **C-4-1** — **Statuts payables** : `filed`, `reopened` et `superseded` (tout décompte déposé), pourvu que le
  montant soit confirmé (la référence est facultative, C-4-14) et le décompte non payé. Motif : le paiement d'une version peut arriver
  après sa réouverture ou après le dépôt de son rectificatif ; sa référence reste celle de l'AFC. Alternative :
  `filed` seul (un paiement tardif d'une version remplacée ne serait plus proposé). Réversible (un filtre). Voir Q-4-1.
- **C-4-2** — **Pondérations propres** : référence 0,60, montant 0,40, contact 0 (au lieu de 0,40 / 0,50 / 0,10 des
  factures). Motif : la référence RF désigne le décompte bien mieux que le montant, et Q-0-3 veut qu'un montant
  différent garde un score plus bas que la paire complète ; un montant seul doit peser moins qu'une référence seule.
  `MatchScore` réemployé tel quel (mêmes champs). Alternative : poids des factures (le montant seul 0,50 passerait
  devant la référence seule 0,40). Réversible (constantes nommées).
- **C-4-3** — **Référence binaire, cherchée par `CreditorReference::trouver_dans`** sur les quatre champs de la
  transaction : 1 si l'une des références valides trouvées égale la référence stockée, 0 sinon. Motif : **une seule
  règle** de recherche d'une référence RF dans un texte (tva4b-3 AC-3 : bornes de mot, groupes de quatre, ISO 11649) ;
  la contenance brute de la rédaction d'origine (sous-chaîne après retrait des blancs, seuil de 9 caractères) était une
  seconde règle, sans borne de mot — une référence collée au début ou à la fin d'une suite plus longue y comptait, et
  l'écart avec la règle du PDF aurait fait diverger deux lectures de la même référence. Jamais de préfixe (comme
  C-30-1-12). Alternatives : contenance avec seuil (écartée, faux rattachement muet possible : « propose », jamais
  « tranche ») ; égalité seule (manque la référence écrite dans le texte). Réversible. *(Remplace, à la validation P1,
  « contenance à partir de `VAT_RF_CONTAINMENT_MIN_LEN` = 9 » ; la constante et `supplier_normalize` rendue `pub(crate)`
  disparaissent.)*
- **C-4-4** — **Montant seul proposé** (score 0,40, `referenceMatched: false`). Motif : un paiement saisi sans
  référence reste le plus souvent le paiement de la TVA ; l'utilisateur confirme. Alternative : exiger la référence
  (le paiement sans référence ne serait proposé nulle part). Réversible. Voir Q-4-2.
- **C-4-5** — **Aucun masquage neuf de la règle** : la candidate `vat_liability` passe devant la règle par son rang ;
  le rejeu du masquage à l'acceptation d'une règle reste inchangé. Motif : ne pas changer le contrat de l'acceptation
  d'une règle (une acceptation qui réussit aujourd'hui serait refusée). Alternative : masquer la règle comme une
  facture candidate (changement de contrat). Réversible.
- **C-4-6** — **Départage** : à score égal, `period_end` croissant, `revision`, identifiant — le décompte le plus
  ancien d'abord (patron de l'ordre d'imputation, art. 87 CO, sans en reprendre le fondement). Sans effet légal.
  Porté par `PayableVatLiability::cle_de_tri()` depuis la validation P4 (C-4-17).
- **C-4-7** — **Libellé dans la langue comptable**, lue une fois par requête et seulement si le lot contient une
  proposition `vat_liability` (patron C-e341-11). Alternative : libellé français en dur comme celui de la règle.
- **C-4-8** — **Aides extraites de `accept_one_rule`** (compte de banque actif ; mappage des refus de
  `create_in_tx`), appelées par la règle et par le paiement de TVA, sans changer un code ni un `details` de la règle.
  Motif : DRY ; le bloc de mappage est déjà dupliqué à trois sites (doc des constructeurs). Alternative : recopier
  (deux copies divergent).
- **C-4-9** — **Borne de lecture** de `find_payable` : 200 cibles, les plus récentes. Angle mort : une cible plus
  ancienne au-delà de la borne n'est pas proposée (acceptation directe possible par l'API ; complément par écriture
  ordinaire). Réversible.
- **C-4-10** — **Trois codes neufs**, non prévus par le fichier d'epic, qui le permet en le disant :
  `VAT_PAYMENT_NOT_CONFIRMED` (montant à payer non confirmé), `VAT_RETURN_NOTHING_DUE` (montant confirmé nul),
  `VAT_LIABILITY_NO_LONGER_MATCHES` (la note recalculée sous verrou est nulle). Codes de `failed[]` seulement (aucun
  refus HTTP neuf).
- **C-4-11** — **La méthode n'entre pas en jeu** : un décompte TDFN ou forfaitaire déposé et confirmé se paie comme un
  décompte effectif ; `VAT_SETTLEMENT_METHOD_NOT_SERVED` ne vise que l'écriture de décompte (tva4b-1).
- **C-4-12** — **Genre d'annulation neuf** `VatLiability { target }` plutôt qu'un drapeau sur `Entry` : le `match`
  exhaustif force chaque site à décider ; code `vat_liability` additif. Alternative : `Entry` et une lecture à part
  (un site oublié laisserait un paiement orphelin, en silence).
- **C-4-13** — **Précision du genre après le verrou de l'exercice** (AC-13), non dans `classify` : tient l'ordre des
  verrous des décomptes (exercice avant `vat_returns`). Coût : un verrou d'intervalle sur l'index de
  `payment_entry_id` lors de l'annulation d'une écriture propre récente. *(Amendé à la revue de code P1 : la sentinelle
  est prise avant l'exercice, C-4-27, et le verrou d'intervalle n'existe plus, C-4-29.)*
- **C-4-14** — **Référence RF facultative, montant confirmé obligatoire** : un décompte est payable dès que
  `amount_due` est confirmé ; sans référence, la note de référence vaut 0 et le total plafonne à 0,40 (montant seul,
  `referenceMatched: false`). Motif : tva4b-3 (Q-3-3, C-3-11) laisse la référence vide pour un remboursement, et le
  remboursement est précisément un cas d'usage de cette story (sens, T-15) ; exiger la référence rendrait un
  remboursement impossible à proposer. Alternative : exiger la référence (le remboursement ne se rapprocherait que par
  une écriture ordinaire). Réversible (un filtre).
- **C-4-15** — **`VatLiabilityKind::ALL`** (sortes de cible) en plus de l'énumération des cibles : seule façon de rendre
  l'exhaustivité vérifiable par le compilateur pour les deux fonctions sans paramètre de cible (`find_payable`,
  `find_by_payment_entry`), que l'Epic 87 doit étendre. Alternative : un `match` sur la cible pour trois fonctions
  seulement (les deux autres s'écriraient en dur par table, et l'oubli d'un site serait muet). Réversible.
- **C-4-16** — *(Validation P4.)* **Constructeurs de trace dans `vat_liabilities.rs`** (`paid_audit_entry`,
  `payment_cancelled_audit_entry`), seul site d'audit indirect de la cible, inscrit à `SITES_INDIRECTS`. Contexte : la
  garde `audit_label_registry.rs` exige qu'un site dont l'action n'est pas littérale soit inventorié **et** que les codes
  déclarés figurent en littéraux dans le fichier du site (sens 1) ; un `for_actor(…, cible.paid_action(), …)` écrit dans
  `reconciliation_vat.rs` et `reconciliation_cancel.rs` ne pourrait satisfaire ce contrôle (les littéraux vivent dans
  `vat_liabilities.rs`). Alternatives : écrire les codes en littéraux aux deux sites d'appel (un `match` par site,
  recopié, que l'Epic 87 devrait étendre deux fois) ; une ligne par site d'appel (sens 1 rouge). Sans effet sur le
  comportement (mêmes traces) ; réversible.
- **C-4-17** — *(Validation P4, reprise de 87-5a.)* **`verrouiller_exercices_du_paiement`** extraite de
  `verrouiller_rangs_2_a_4` (rang 3 seul, `pub`, T-12 l'appelant depuis un test d'intégration) et **`PayableVatLiability::cle_de_tri()`** : interfaces dont
  l'Epic 87 a besoin pour l'acompte (rang 3 sans le rang 4 de l'année ; départage par `due_date`), posées ici pour qu'il
  n'ait qu'un bras à ajouter. Nom de la fonction repris de la fiche 87-5a (bien qu'elle serve aussi au dépôt, par
  `verrouiller_rangs_2_a_4`). Sans effet sur le comportement ; réversible.
- **C-4-18** — *(Validation P4, reprise de tva4b-6.)* **`periodicity` dans les trois objets `vatReturn`** (candidate,
  vue, réponse d'annulation), valeur `VatPeriodicity::as_str()`, forme de `settledVatReturn` (tva4b-2) : le libellé de
  période de l'écran ne se replie plus sur « année / n ». Champ additif ; réversible.
- **C-4-19** — *(Validation P6, arbitrage de l'orchestrateur.)* **Clés des traces `vat_return.paid` et
  `vat_return.payment_cancelled` en `snake_case`** (AC-11, AC-14), comme toutes les traces `vat_return.*` existantes
  (`routes/vat_returns.rs:334-341`) et celles de l'acompte (87-5a C-5a-17) ; `reconciliation.accepted` reste en
  `snake_case` et `reconciliation.cancelled` en `camelCase`, chacune selon sa forme existante. Alternative écartée :
  `camelCase` partout (deux formes dans la même famille de traces). Sans effet sur l'API ; réversible tant que rien
  n'est écrit en base.

- **C-4-20** — *(Développement.)* **Aucune candidate `vat_liability` sur une ligne qui porte une `notice`** (facture
  fournisseur du montant exact engagée dans un lot de paiement du compte) : la `notice` va de pair avec `candidates` vide
  (Story 30-1b, AC-b5) ; l'écran n'aurait rien à afficher de cohérent. Alternative : ajouter la candidate malgré la
  notice (contrat de la notice changé). Sans effet hors de ce cas rare ; réversible.
- **C-4-21** — *(Développement.)* **`direction` de la vue et de la réponse d'annulation lue au sens de la
  transaction** (débit → `payment`, crédit → `refund`), non au signe de `amountDue` : c'est le sens que l'acceptation a
  exigé, et la vue ne dépend pas d'un montant que l'utilisateur pourrait reconfirmer après l'annulation. La candidate et
  `accepted[]` lisent, eux, le signe de `amountDue` (AC-5). Réversible.
- **C-4-22** — *(Développement.)* **`details` des refus d'éligibilité** que la fiche ne fixait pas :
  `VAT_RETURN_NOT_FILED`, `VAT_PAYMENT_NOT_CONFIRMED`, `VAT_RETURN_NOTHING_DUE` → `{ vatReturnId }` ;
  `VAT_SETTLEMENT_ACCOUNT_MISSING` → `null` (comme `VAT_RETURN_NOT_FOUND`). Écrits à `docs/api-external.md`. Réversible.
- **C-4-23** — *(Développement.)* **`find_payable` filtre `status <> 'draft'`** (statut lié par
  `VatReturnStatus::Draft.as_str()`) plutôt qu'une liste `IN ('filed', 'reopened', 'superseded')` : même ensemble
  aujourd'hui (liste close de la base), et un statut ajouté demain serait payable comme tout non-brouillon — même règle
  que `set_payment_in_tx` (tva4b-3). Réversible.
- **C-4-24** — *(Développement.)* **Les faits d'affichage de la vue et de l'annulation** se lisent par une sixième
  fonction de `vat_liabilities.rs`, `facts_of(conn, company_id, target)` (lecture ordinaire, `match` exhaustif sur la
  cible), dans l'instantané de la vue (`get_view`) ou dans la transaction du geste (`cancel_in_tx`, après l'audit).
  `ReconciliationView` et `ReconciliationCancellation` portent `vat_liability_facts: Option<PayableFacts>`. Alternative :
  relire le décompte dans la route (seconde lecture hors instantané). Réversible.
- **C-4-25** — *(Développement.)* **L'inventaire (a) de l'AC-16 compte les littéraux dont la clause `SET` nomme
  `payment_entry_id`**, non tout littéral qui la nomme : `set_payment_in_tx` et `clear_settlement_in_tx` la portent en
  garde (`WHERE … payment_entry_id IS NULL`) sans l'écrire. Les deux écrivains sont aussi inscrits au registre existant
  des écritures d'un décompte (`vat_returns_ecritures_closes.rs`, rencontré au gate complet). Réversible.
- **C-4-26** — *(Développement.)* **`mark_paid_in_tx` et `clear_payment_in_tx` rendent `()`** (la fiche ne fixait que
  la forme du refus) : l'appelant n'a besoin d'aucune relecture ; `version + 1` reste dans le même `UPDATE`.
- **C-4-27** — *(Revue de code P1, M1 — remède retenu par l'orchestrateur ; **corrigé à la revue de code P2, M1**,
  remède (b) retenu par l'orchestrateur.)* **L'annulation d'une écriture propre qui paie une cible de TVA prend la
  sentinelle de la société avant l'exercice** (`cancel_in_tx`, étape 3 zéro), dans l'ordre de tous les gestes de
  décompte (sentinelle → exercice → `vat_returns` → écritures) ; **une annulation ordinaire ne la prend pas** et garde
  l'ordre d'avant la story. Le fait se lit **hors de la transaction d'annulation, avant elle**
  (`read_payment_outside_tx`, connexion du pool, lecture ordinaire en autocommit) : une lecture ordinaire dans la
  transaction figerait la vue avant l'attente des verrous, et une lecture verrouillante de `vat_returns` avant la
  sentinelle inverserait l'ordre des décomptes. La route la fait avant `pool.begin()` (aucune seconde connexion tenue
  pendant la transaction) ; `cancel` (tests) de même ; `PaymentReadOutsideTx::NOT_READ` et `fabrique`, qui font prendre
  la sentinelle pour toute écriture propre (ordre prudent de la P1) ou fabriquent une lecture fausse, n'existent que
  sous la feature `test-support` (revue de code P3, L3) : un appelant de production ne compile pas avec.
  **Sans course** : `payment_entry_id = E` n'est posé que dans la transaction qui crée E (`mark_paid_in_tx` après
  `create_in_tx`, `reconciliation_vat.rs`), retiré seulement par `cancel_in_tx` sous le verrou nommé du compte ; ce qui
  peut changer entre la lecture et le verrou de la transaction bancaire est l'écriture liée elle-même, revue sous verrou
  (écriture différente → sentinelle prise) ; une cible trouvée sans sentinelle arrête le geste (`DbError::Invariant`,
  T-34 d). **Coût, pour le seul paiement de TVA** : l'annulation tient la sentinelle (exclusive) jusqu'à son commit ;
  elle fait attendre les gestes qui la prennent et **toute insertion d'une ligne de la société** (verrou partagé de la
  clé étrangère `company_id → companies`), attend elle-même toute transaction qui en a inséré une, en gardant le verrou
  nommé du compte à la route ; contre une création d'écriture qui tient déjà l'exercice, cycle réel, une victime 1213
  rejouée (T-34 c). *(Revue de code P3, L1 : ce cycle exercice ↔ sentinelle vaut aussi pour l'annulation **ordinaire**,
  qui tient l'exercice puis insère la contre-passation, contre tout détenteur de la sentinelle qui demande ensuite
  l'exercice ; rejoué des deux côtés, sans test.)* Cycles du classement (étape 2, `invoice_settlements` et `supplier_invoices`), rejoués, non testés.
  Alternatives : la sentinelle pour toute écriture propre (P1 : cycle neuf contre toute saisie, T-34 a sous M20) ;
  assumer le rejeu sans sentinelle (remède (a)). Réversible.
- **C-4-28** — *(Revue de code P1, M1.)* **Un lot qui porte une proposition `vat_liability` prend la sentinelle en
  tête** (`accept_batch`), avant toute proposition : sans elle, une proposition acceptée avant tenait déjà l'exercice
  quand la proposition `vat_liability` demandait la sentinelle (test `t31c_…`). Coût : le lot tient la sentinelle
  jusqu'à son commit ; un lot sans proposition `vat_liability` n'est pas touché. Réversible. *(Revue de code P2 :
  coût précisé — tenir la sentinelle fait aussi attendre toute insertion d'une ligne de la société, par le verrou
  partagé de la clé étrangère `company_id`, jusqu'au commit du lot ; même mécanisme que C-4-27, réservé aux lots qui
  portent une proposition `vat_liability`.)*
- **C-4-29** — *(Revue de code P1, L5.)* **La précision verrouillante lit d'abord sans verrou, puis verrouille la
  seule ligne trouvée** par sa clé primaire (`find_by_payment_entry`, `Lecture::Verrouillante`) : une écriture propre
  ordinaire ne pose plus de verrou d'intervalle sur l'index de `payment_entry_id`. Sans course : la lecture est faite
  sous la sentinelle, que tiennent les deux seuls écrivains de la colonne, et c'est la première lecture ordinaire du
  geste. Réversible. *(Revue de code P2, M1 : la lecture n'est faite sous la sentinelle que pour un paiement de TVA
  lu hors transaction ; pour une annulation ordinaire, sans sentinelle, elle ne peut rien trouver — un paiement ne se
  pose que dans la transaction qui crée son écriture — et une cible trouvée sans sentinelle arrête le geste, C-4-27.)*
- **C-4-30** — *(Revue de code P1, L4.)* **Langue comptable absente : erreur de lot** (`DbError::Invariant`, `500`),
  non `FailedProposal INTERNAL_ERROR` : `accept_one` rend une erreur de lot par un `Result` extérieur (seul cas
  aujourd'hui), `accept_one_vat_liability` reçoit `&LibellesTva`. C-4-7 inchangé (lue une fois, seulement si le lot
  porte une proposition `vat_liability`).

### Questions produit

- **Q-4-1** — Un décompte **remplacé** (`superseded`) reste-t-il proposable au paiement ? Tranché **oui** (C-4-1) :
  Kesh propose, l'utilisateur confirme ; la suite (complément, remboursement) passe par les écritures ordinaires. À
  confirmer par le décideur TVA. **Cohérence avec tva4b-3** (Q-3-1, Q-3-2) : chaque version porte **sa** part — une
  correction, le montant que le portail demande pour **ce** dépôt, attendu égal au delta — et la référence comme le
  montant d'une version rouverte ou remplacée se saisissent (Q-3-2) ; la version remplacée reste donc à payer tant que
  son propre paiement n'est pas rapproché, et la correction se paie pour son delta, sans double compte. Si
  l'utilisateur a confirmé sur la correction le **total** de la période (écart signalé `VAT_AMOUNT_DUE_EQUALS_PERIOD_TOTAL`,
  jamais refusé), les deux versions sont proposables : l'écran dit lequel (`vatReturn.kind`, `revision`, `status`) et le
  départage de C-4-6 propose la plus ancienne d'abord ; l'utilisateur choisit — aucun rapprochement d'office.
- **Q-4-2** — Le **montant seul**, sans référence, suffit-il à proposer ? Tranché **oui**, au score le plus bas et
  signalé `referenceMatched: false` (C-4-4).
- **Q-4-3** — **Paiement groupé** de plusieurs décomptes (ou d'un décompte et d'un acompte) par un seul débit : non
  proposé (Q-0-3) ; issue à ouvrir si le besoin se présente. L'interface générique (AC-1) ne l'interdit pas : un
  « groupe » de cibles serait une sorte de proposition à part, sur le patron `invoice_group`.

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (modèle non nommé, consigne de l'epic).

### Debug Log References

Journaux sous `kesh-gate-logs/epic-tva/epic-84b/e84b4/` : `clippy1.log` à `clippy3.log`, `cible1.log` à `cible3.log`,
`mutA.log` à `mutE.log`, `final.log`, `final-closes.log`, `final/front-*.log`.

### Completion Notes List

**Gates réellement exécutés** (place 1, serveur dev2) :

- `cargo fmt --all -- --check` : vert (après `cargo fmt --all`).
- `clippy --workspace --all-targets -D warnings` : `clippy1` rouge (`explicit_auto_deref`, `reconciliation_vat.rs`),
  `clippy2` rouge (`too_many_arguments`, fixture d'E2E), `clippy3` **vert** (rc=0), sur l'arbre du commit de code
  `edc2d8726` (les commits suivants ne touchent que des tests et la documentation : `cargo fmt --check` repassé vert).
- nextest ciblée (8 binaires/filtres de la story) : `cible1` 85/86 (fail-fast, contrainte `chk_vat_returns_filed`
  d'une fixture), `cible2` **113/114** (anti-doublon d'une fixture du dépôt), `cible3` 10/10 sur le binaire corrigé.
- **nextest complète** (`final`, profil ci) au commit `5d5334413` (code `edc2d8726` + fixtures + docs) : **9006
  exécutés, 9005 passés, 1 échec, 29 ignorés** — l'échec, `vat_returns_ecritures_closes::les_ecritures_d_un_decompte_et_de_ses_pieces_sont_closes`
  (deux fois), est le registre des écritures d'un décompte (Story 84-6a), qui ne connaissait pas les deux écrivains de
  `payment_entry_id` : registre complété (commit test seul `176cdf80a`), binaire rejoué **2/2** (`final-closes`). La
  suite complète n'a **pas** été rejouée après ce commit de test.
- **Gate frontend** (`front.sh 4 final`, `.ftl` changés) : `check` rc=0, `lint-i18n-ownership` rc=0, `test:unit`
  **508 fichiers, 8928 tests passés**, `build` rc=0. `sitesTotal` de `i18n-keys.test.ts` inchangé (la garde ne compte
  que les sites du frontend ; aucun fichier `frontend/` touché).
- **E2E** : aucun (aucun écran ni spec touchés ; consigne de l'orchestrateur).

**Mutations jouées** (code rétabli après chaque lot par `git checkout -- crates`, arbre propre vérifié) :

| Lot | Mutation | Rougit |
|---|---|---|
| A | M1 garde de sens de la note retirée | `vat_liability::tests::t4_sens` |
| A | M3 recherche de la référence par sous-chaîne | `t5_reference_dans_le_texte` |
| A | M8 `order_candidates` par rang seul | `candidate_order_tests::t11_vat_liability_ordering` |
| A | M11 `unlink_group_transaction_in_tx` retiré du registre (b) | `vat_payment_inventory::t29b_…` |
| A | M12 `ALL = []` | `t33_les_sortes_de_cible_sont_toutes_dans_all` (et le test des cas construits, dont la source ne correspond plus) |
| A | M14 `clear_payment_in_tx(` retiré de `GESTES_VERROUILLANTS_CODE` | `the_last_acquisition_rule_sees_each_locking_token` |
| A | M16 ligne `vat_liabilities.rs` retirée de `SITES_INDIRECTS` | `tout_site_dont_l_action_n_est_pas_litterale_est_inventorie`, `les_actions_de_la_liste_…`, `l_inventaire_compte_…` |
| B | M2 `refuse_wrong_direction` neutralisé | `t17` — rend `VAT_LIABILITY_NO_LONGER_MATCHES` au lieu de `…_NOT_DEBIT` : la note recalculée (étape 5) porte elle aussi le sens, défense en profondeur |
| B | M6 `VatLiability` traité comme `Entry` (pas de `clear_payment_in_tx`) | `t22_t23_…` (`payment_entry_id` reste posé) |
| B | M9 `find_payable` sans filtre de société | `t24_deux_societes`, `t9_find_payable_rend_…` |
| C | M4 contrôle `Paid` et `WHERE payment_entry_id IS NULL` retirés | `t19` (trois acceptées), `t20` (deux paiements) |
| C | M10 note non recalculée sous verrou | `t17` (acceptation au score nul) |
| D | M15 référence RF exigée (`find_payable` et éligibilité) | `t9_…`, `t13_…`, `t15_…` |
| D | M7 précision avant le verrou de l'exercice | `t31_…` : **interblocage 1213** observé |
| E | M5 lecture ordinaire de la cible | `t20` (aucune attente sur la ligne du décompte) |
| E | M13 (a) index retiré du squash | `t32a_…` (le plan prend `fk_vat_returns_payment_entry`) |
| E | M13 (b) précision sans ` FOR UPDATE` | `t32b_…` (aucune lecture verrouillante en attente) |

**Écarts à la fiche** :

- **Tests d'abord** : les tests ont été écrits avec le code, non avant lui (fichiers neufs du même mouvement) ; leur
  rougeur sans le code est établie par les seize mutations prescrites (tableau ci-dessus), non par un run « tests sans
  code ». Le commit des tests (`bf221bebf`) précède celui du code (`edc2d8726`) dans l'historique, mais il porte aussi
  le module pur `vat_liability.rs` (la note et ses tests unitaires vivent dans le même fichier).
- `accept_one_rule` : seules ses étapes 1/1 bis et le mappage des refus de `create_in_tx` sont extraits
  (`active_bank_ledger_for_proposal`, `counterparty_entry_refusal`), sans changer un code ni un `details` ; les tests de
  la règle sont verts au gate complet.
- AC-16 (a) précisé (C-4-25) ; registre `vat_returns_ecritures_closes.rs` complété (non nommé par la fiche).
- `audit_label_registry.rs` : le compteur `SITES_INDIRECTS.len()` passe de 10 à 11 et ses mentions en toutes lettres
  (« Dix », « dixième », « DIX », « dix vrais ») suivent.
- `reconciliation_group_e2e.rs` lisait le message des six `type` : il lit les sept.
- T-26 : la comptabilisation passe par `GET`/`POST …/settlement` de tva4b-1 (montage de `vat_return_settlement_e2e.rs`) ;
  le `DELETE …/settlement` rend `409 VAT_SETTLEMENT_PAID` tant que le paiement est posé, `200` après l'annulation du
  rapprochement.
- T-20 : l'entrelacement est forcé en tenant la ligne du décompte dans le test (le premier lot attend sur la
  localisation `LOCK IN SHARE MODE`, le second sur la sentinelle).

**Questions produit** : aucune nouvelle (Q-4-1 à Q-4-3 tranchées par la fiche).

**Revue de code P2 — démonstration de l'absence de course (M1, remède (b))** :

- *Écrivains de `payment_entry_id`* (inventaire T-29 (a), relu au code) : `mark_paid_in_tx`, appelé seulement par
  `accept_one_vat_liability` (`reconciliation_vat.rs`) avec l'identifiant de l'écriture que **la même transaction** vient
  de créer par `create_in_tx` ; `clear_payment_in_tx`, appelé seulement par `cancel_in_tx` (étape 6 ter), que la route
  exécute sous le verrou nommé du compte (`with_account_lock`). Une écriture qui existe déjà ne se met donc jamais à
  payer une cible, et son paiement ne se retire que par l'annulation de son rapprochement.
- *La lecture hors transaction* (`read_payment_outside_tx`) se fait avant `pool.begin()`, donc avant le verrou nommé :
  entre elle et l'étape 1, un autre geste du compte peut dé-rapprocher la transaction puis la rapprocher d'une autre
  écriture. L'étape 1 relit la transaction bancaire en `FOR UPDATE` (dernier état validé) : si l'écriture liée n'est plus
  celle qu'a nommée la lecture, la sentinelle est prise comme si une cible avait été lue (T-34 d, « lecture qui nomme une
  autre écriture »). Si c'est la même écriture, la lecture reste vraie : « ne paie rien » ne peut pas devenir « paie »
  (premier point), et « paie » ne devient « ne paie rien » que par l'annulation de ce même rapprochement, qui aurait
  rendu la transaction non rapprochée (refus au rang 0) ou liée à une autre écriture (cas précédent).
- *Garde finale* : si la précision, sous l'exercice, trouve une cible alors que la sentinelle n'a pas été prise, le
  geste s'arrête (`DbError::Invariant`, rien d'écrit, T-34 d) — jamais poursuivi hors de l'ordre des décomptes. Rejouer
  n'y servirait à rien : le cas contredit les deux points ci-dessus ; la revue sous verrou, elle, prend la sentinelle
  plutôt que de rejouer quand l'écriture a changé (même effet qu'un rejeu, sans aller-retour).
- *Pourquoi pas une lecture verrouillante dans la transaction* : elle ne figerait pas l'instantané, mais le fait vit dans
  `vat_returns.payment_entry_id` ; le lire en verrouillant avant la sentinelle tiendrait `vat_returns` avant elle, l'ordre
  inverse des décomptes.
- *Constat de la P2* : le premier run de `t34a_…` a rendu 1213 **sans** sentinelle ; `SHOW ENGINE INNODB STATUS` a
  montré un cycle antérieur à la story — l'annulation tient la ligne de l'écriture (étape 3 : écriture puis exercice) et
  la création concurrente, qui tient l'exercice, verrouille par son plancher de numérotation (`SELECT
  COALESCE(MAX(entry_number), 0) + 1 … FOR UPDATE`, `next_number_for`) la ligne de la dernière écriture de l'exercice,
  qui était celle qu'on annulait. Les tests T-34 posent donc une écriture plus récente avant de mesurer ; le cycle
  observé par `t34c_…` est alors bien celui de la sentinelle (relevé : l'`INSERT INTO journal_entries` attend le partagé
  sur `companies`, l'annulation tient l'exclusif et attend l'exercice). Le cycle du plancher est renvoyé en issue.

**Mutations de la revue P2** (une à une, dans le worktree, code rétabli par l'outil d'édition et vérifié par `grep`
avant le run suivant ; filtre `t31*`, `t32*`, `t34*`, `s34_11b_ac4*`) :

| Mutation | Rougit | Journal (`e84b4/`) |
|---|---|---|
| M20 — sentinelle pour toute écriture propre | `t34a_…` (1213), `s34_11b_ac4_…` (une seule attente sur l'écriture), `t34d_…` (aucun `Invariant`) | `mutP2-M20.log` (arrêt au premier échec, 9/11), `mutP2-M20-bis-no-fail-fast.log` |
| M17 — sentinelle de l'étape 3 zéro retirée | `t31a_…`, `t31b_…`, `t34c_…` (aucune victime) | `mutP2-M17.log` |
| M18 — sentinelle de tête de lot retirée | `t31c_…` seul | `mutP2-M18.log` |
| M19 — précision `FOR UPDATE` par l'index | `t32c_…` seul | `mutP2-M19.log` |
| M5 (34-11b) — lecture ordinaire des autres liens juste avant l'étape 3 | `s34_11b_ac4_…` (deux retraits seuls, aucune contre-passation) | `mutP2-M5.log` |
| L3a — branche « insertion positionnelle » neutralisée | `t29_les_cas_construits_rougissent` (`INSERT INTO vat_returns VALUES …`) | `mutP2-L3a.log` |
| L3b — qualification par la base non retirée | `t29_les_cas_construits_rougissent` (`INSERT INTO kesh.vat_returns …`) | `mutP2-L3b.log` |

M5 : sans sentinelle pour une écriture ordinaire, il n'y a plus qu'une place « avant le verrou de l'écriture » ; les
deux places de la remarque P2-L2 (avant et après la sentinelle) coïncident. *(Attribution P1 rectifiée : M17, M18 et M19
avaient été jouées ensemble, `mutP1a.log` ; jouées seules ci-dessus, M17 rougit aussi `t31b_…`.)*

### File List

Neufs :
- `crates/kesh-db/src/repositories/vat_liabilities.rs`
- `crates/kesh-reconciliation/src/vat_liability.rs`
- `crates/kesh-api/src/routes/reconciliation_vat.rs`
- `crates/kesh-db/tests/vat_liabilities_repository.rs`
- `crates/kesh-api/tests/reconciliation_vat_liability_e2e.rs`
- `crates/kesh-api/tests/vat_payment_inventory.rs`

Modifiés :
- `crates/kesh-db/src/repositories/mod.rs`, `vat_returns.rs`, `reconciliation_cancel.rs`
- `crates/kesh-reconciliation/src/lib.rs`
- `crates/kesh-api/src/routes/mod.rs`, `reconciliation.rs`, `reconciliation_group.rs`
- `crates/kesh-api/src/audit_labels.rs`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `crates/kesh-api/tests/audit_label_registry.rs`, `bank_account_closed_inventory.rs`, `reconciliation_group_e2e.rs`,
  `vat_returns_ecritures_closes.rs`
- *(revues de code P1 et P2)* `crates/kesh-api/tests/reconciliation_link_entry_e2e.rs`, `bank_accounts_closed_e2e.rs` ;
  `crates/kesh-db/tests/grouped_settlements.rs`, `grouped_settlements_supplier.rs` (argument `NOT_READ` de
  `cancel_in_tx`)
- `docs/api-external.md`
- `_bmad-output/implementation-artifacts/tva4b-4-paiement-rapprochement-serveur.md`

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), mode non interactif.
- 2026-12-10 — **Validation P1** — passe complète (P1), modèle B. Résultat avant remédiation : **0 CRITICAL, 1 HIGH,
  6 MEDIUM, 7 LOW** — tous de la fiche d'origine (aucune passe précédente : pas de recyclage). Statut : `drafted`
  (un HIGH et six MEDIUM ; nouvelle passe requise). Remédié :
  - **H1** — la référence RF était exigée (`rf_reference` non NULL) à l'éligibilité, alors que tva4b-3 la laisse vide
    pour un remboursement (Q-3-3, C-3-11) : le remboursement, cas d'usage de la story (T-15), ne pouvait jamais être
    proposé. `rf_reference` devient facultative (AC-1, AC-3, AC-4.2, AC-5, AC-8.3), C-4-14, T-6, T-9, T-13, T-15, M15.
  - **M1** — « chaque fonction un `match` exhaustif sur la cible » ne valait que pour trois des cinq fonctions de
    l'AC-1 (`find_payable` et `find_by_payment_entry` ne reçoivent pas de cible) : l'Epic 87 pouvait ajouter sa cible
    sans que rien ne rougisse, jusqu'au paiement d'acompte orphelin. `VatLiabilityKind::ALL`, T-33, C-4-15, M12.
  - **M2** — la note cherchait la référence par contenance brute (seuil de 9 caractères, sans borne de mot), seconde
    règle de recherche d'une RF dans un texte, contre `CreditorReference::trouver_dans` de tva4b-3 (« seule règle »).
    Remplacée par cette règle (AC-4.2, C-4-3, T-5, M3, D-3.4) ; `supplier_normalize` reste privée, `matching.rs` n'est
    plus touché.
  - **M3** — D-1.3 attendait de tva4b-1 une aide « publique » que sa fiche déclare `pub(crate)` (invisible de
    `kesh-api`) et ne nomme pas ; AC-8.6 ne disait pas le mode de verrou de la lecture du compte. `LOCK IN SHARE MODE`
    après les verrous, repli à l'étape 0 (rendre publique l'aide déjà factorisée), D-1.3.
  - **M4** — la lecture verrouillante de `payment_entry_id` à chaque annulation d'une écriture propre n'avait aucun
    test de plan (D-1.1 renvoyait à un T-12 qui ne le porte pas) : SQL en constante publique, T-32, M13.
  - **M5** — `bank_account_closed_inventory.rs` (`GESTES_VERROUILLANTS_CODE`, règle « en dernière acquisition ») ne
    connaissait pas les deux appels verrouillants neufs de `cancel_in_tx` : AC-14, T6, structure, M14.
  - **M6** — la mutation M7 renvoyait à « un test d'ordre des verrous écrit pour elle » qui n'existait pas : T-31.
  - **LOW** — `direction` ajoutée à la candidate, à `accepted[]` et à la vue (attendue par tva4b-6, AC-5, AC-9, AC-15) ;
    `mark_paid_in_tx` gardé contre le brouillon (AC-1, T-10) ; état intermédiaire de l'écran avant tva4b-6 et fixtures
    d'E2E (Dev Notes) ; absence d'écriture dans `vat_return_settlement_cancellations` (C-0-11 : « préservé », T-22) ;
    commentaires périmés (« six genres », `invoice_id` sentinelle : T5) et doc de tête de `reconciliation_cancel.rs`
    (T6) ; dérogation de splitting jugée (signal levé, couture 4a/4b écrite, condition d'application) ; C-4-10
    (« référence ou montant »). Symptômes grepés sur toute la fiche : `rf_reference`/« confirmés »/« non NULL »,
    `supplier_normalize`, `VAT_RF_CONTAINMENT_MIN_LEN`, `pub(crate)`, `T-12`, `T-30`/`T-1 à T-`, « sept ».
  - **Signalé hors fiche** (rapport) : tva4b-3 (sa règle « seule » et « tva4b-4 ne l'emploie pas »), tva4b-1 (aide de
    compte `pub(crate)` sans nom ni refus), tva4b-6 (`vatReturnId` plat, `gap`, annulation par `vatReturnId` : la
    forme de cette fiche est `target { kind, id }`, `amountGap`, `vatLiability.target`).
- 2026-12-10 — **Validation P2** — passe ciblée (P2), modèle A, sur la seule remédiation de la P1 (`e58368312`).
  Résultat avant remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 3 LOW**. Les trois MEDIUM **naissent des correctifs de
  la P1** (recyclage) : la condition de découpage 4a/4b écrite sous « Dérogation à la règle de splitting » (« une passe
  ultérieure rend un finding qui naît d'un correctif ») est **remplie** — signalée à l'orchestrateur, qui décide ; non
  appliquée ici. Statut : `drafted` (trois MEDIUM ; nouvelle passe requise). Remédié :
  - **M1** (né de P1-M1) — T-33 prouvait l'exhaustivité de `VatLiabilityKind::ALL` par un `match` rendant l'index de
    chaque variante : une variante ajoutée au `match` et oubliée dans `ALL` y passait (aucune dérivation d'énumération
    dans le workspace, `Cargo.lock` sans `strum`). T-33 devient une lecture des sources (variantes ↔ `ALL`, cibles ↔
    sortes, fonctions qui parcourent `ALL`), AC-1 suit.
  - **M2** (né de P1-M3 et P1-M4, prémisse fausse) — D-1.3 et les Dev Notes affirmaient que tva4b-1 écrit l'aide du
    compte de décompte `pub(crate)` et sans nom ; sa fiche la déclare `pub usable_settlement_account(conn, company_id,
    lock: AccountLock) -> Result<Option<i64>, DbError>` depuis sa validation P1 (`51d9e3a99`, antérieure à la P1 d'ici).
    D-1.1 disait l'index à une colonne ; tva4b-1 C-1-16 (sa P2) l'a fait composé `(payment_entry_id, company_id)`.
    AC-8.6 nomme l'appel (`AccountLock::Share`, `Ok(None)` → `VAT_SETTLEMENT_ACCOUNT_MISSING`) ; D-1.1, D-1.3 et les Dev
    Notes alignés, le repli d'étape 0 gardé.
  - **M3** (né de P1-M4) — M13 « ôter le ` FOR UPDATE` » n'avait aucun test rouge : T-32 construit lui-même la forme
    verrouillante, et T-31 ne dépend pas de ce verrou (`clear_payment_in_tx` prend la même ligne plus tard, toujours
    après l'exercice). T-32 (b) : l'annulation observée en attente sur la lecture verrouillante de la précision ; M13
    réécrite.
  - **LOW** — T-5 : `RF181` échoue au MOD-97 (ne peut être stockée) → `RF741` ; AC-14 : l'audit du paiement annulé se
    place à l'étape (7), après la revérification (règle du premier appel d'audit de `EnDernier`) ; AC-14 : jetons nus
    (`clear_payment_in_tx(`), décompte anti-muet `joues` 12 → 14 et doc « douze » → quatorze du test de couverture.
  - Symptômes grepés sur toute la fiche : `pub(crate)`, « à une colonne », `usable_`, `RF181`, `douze`/`joues`,
    `clear_payment_in_tx(`, « ôter le », « match sans bras » (les occurrences restantes sont des annotations datées ou
    des entrées de passes passées, laissées telles quelles).
  - **Signalé hors fiche** (rapport) : le fichier d'epic range `matching.rs` parmi les fichiers de tva4b-4 (plus touché
    depuis la P1) et ne nomme pas `bank_account_closed_inventory.rs`.
- 2026-12-10 — **Validation P3** — passe ciblée (P3), modèle C, sur la seule remédiation de la P2 (`dabbc9053`). Lentille
  unique, en contexte frais. Résultat avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW**. Aucun finding ne
  naît d'une remédiation de la P2 : les trois corrections (T-33 en lecture des sources, `usable_settlement_account`
  avec `AccountLock::Share` et l'index `(payment_entry_id, company_id)`, T-32 (b) sur la lecture verrouillante de la
  précision) ont été lues contre le code du dépôt (`reconciliation_cancel.rs:739`, `bank_account_closed_inventory.rs:1180`
  — `GESTES_VERROUILLANTS_CODE` à sept entrées, `test_fixtures.rs:663`) et contre `tva4b-1` (`usable_settlement_account`
  et `usable_role_account` déclarés `pub`, `AccountLock::{None, Share, Update}`, index composé, C-1-16 ; commits
  `51d9e3a99`, `9f3c2524e`). Le RF `RF741` (ISO 11649 : reste 1 au calcul) et le rejet de `RF181` (reste 42) sont
  recalculés ; `trouver_dans` accepte de cinq caractères (tva4b-3, longueur minimale). Le décompte anti-muet et le
  nombre d'entrées sont cohérents avec le code (sept entrées nues à `GESTES_VERROUILLANTS_CODE`, plus deux, soit
  neuf ; douze cas joués devenant quatorze, cinq SQL et neuf appels).
  - **LOW 1** — AC-13, ligne « lue par une seule fonction, sans ni avec ` FOR UPDATE` » : formulation inintelligible
    (fiche d'origine). Remédiée en « avec ou sans ` FOR UPDATE` ».
  - **LOW 2** — D-1.1 disait encore préférable l'index `(company_id, payment_entry_id)`, alors que l'annotation
    de la même entrée et tva4b-1 retiennent `(payment_entry_id, company_id)` : deux consignes contradictoires dans une
    section normative (reste de la P1, non grepé par la P2). Remédiée : l'index retenu est nommé, renvoi à l'annotation.
  - Symptômes grepés sur toute la fiche : `préférable`, `sans ni avec`, `company_id, payment_entry_id`, `index composé`,
    `pub(crate)`, `usable_`, `RF181`, `joues`, `douze`. Les occurrences restantes sont des annotations datées ou des
    entrées de passes passées, laissées telles quelles, ou des textes de tva4b-1 / tva4b-3 citées en contexte.
  - **Axes exercés** : les trois points de la P2 (M1, M2, M3) et les trois LOW de la P2 (RF741, place de l'audit en
    étape (7), jetons nus et décompte anti-muet) contre le code et les fiches citées ; propagation par grep des valeurs
    corrigées ; la règle `EnDernier` (étapes du corps de `cancel_in_tx`) ; l'ordre des verrous de la précision (rang 4
    après le rang 3) et la lecture verrouillante de T-32 (b) ; le recalcul ISO 11649 à la main.
  - **Axes non exercés** : tout le reste de la fiche (AC-2 à AC-12 hors points touchés, AC-15 à AC-20, pattern batch,
    i18n, tests T-1 à T-30 hors T-5, T-31, T-32, T-33) ; aucune exécution (consignes : pas de test, pas d'EXPLAIN, pas de
    mutation) ; les fiches tva4b-5 et tva4b-6 non relues.
  - **Signal de découpage** : aucun finding au-dessus de LOW, la condition 4a/4b de la P2 n'est pas réactivée ; le
    découpage reste à la décision de l'orchestrateur, comme signalé à la P2.
  - **À reprendre ailleurs** (non édité, non rechecké à cette passe) : tva4b-3 (AC-3, dépendances, « tva4b-4 n'emploie
    pas `trouver_dans` ») ; fichier d'epic (tableau des fichiers communs : `matching.rs`, `bank_account_closed_inventory.rs`).
  - Statut : **`ready-for-dev`** (aucun finding au-dessus de LOW ; corrections LOW appliquées dans la même entrée).
- 2026-12-10 — **Validation P4** — passe ciblée (P4), modèle A, sur la remédiation de la P3 (`9ff609152`) et les
  reprises croisées qui visent cette fiche. Résultat avant remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 3 LOW**. La
  remédiation de la P3 est juste (AC-13 « avec ou sans ` FOR UPDATE` », D-1.1 index `(payment_entry_id, company_id)`
  conforme à tva4b-1 C-1-16 ; `préférable` et `sans ni avec` ne subsistent qu'au Change Log) : **aucun finding ne naît
  d'une remédiation** (pas de recyclage) ; les trois MEDIUM viennent de la fiche d'origine, révélés par les fiches
  sœurs. Statut : **`drafted`** (repassé depuis `ready-for-dev` : trois MEDIUM, nouvelle passe requise). Remédié :
  - **M1** — `vatReturn` des trois objets (candidate AC-5, vue et réponse d'annulation AC-15) sans `periodicity` :
    l'écran de tva4b-6 (AC-14) se replie sur « année / n ». Ajoutée (`VatPeriodicity::as_str()`, forme de
    `settledVatReturn` de tva4b-2), portée par `PayableFacts::Return` ; T-13, T-22 ; C-4-18.
  - **M2** — l'audit `vat_return.paid` / `vat_return.payment_cancelled` passe par `cible.paid_action()` (AC-1) : site
    d'action non littérale, absent de `SITES_INDIRECTS` (`audit_label_registry.rs:97`) — le test
    `tout_site_dont_l_action_n_est_pas_litterale_est_inventorie` rougissait au développement ; et, appelé depuis
    `reconciliation_vat.rs` et `reconciliation_cancel.rs`, aucune ligne n'aurait passé le sens 1 de
    `les_codes_de_l_inventaire_sont_verifies_dans_le_fichier_de_leur_site` (les littéraux vivent dans
    `vat_liabilities.rs`). Deux constructeurs de trace dans `vat_liabilities.rs` (AC-1), une ligne de `SITES_INDIRECTS`
    (AC-19) que l'Epic 87 complète ; AC-11, AC-14, T9, T-30, M16, structure ; C-4-16.
  - **M3** — interfaces attendues par 87-5a (AC-11, AC-12 de sa fiche) absentes : `PayableVatLiability::cle_de_tri()`
    (le départage de la note lisait `period_end` et `revision` en dur) et `verrouiller_exercices_du_paiement`, extraite
    de `verrouiller_rangs_2_a_4` (`vat_returns.rs:159`, rang 3 lu au code). AC-1, AC-4 (5), AC-8.3, T2, T-7, T-12,
    dépendance « Epic 87 » ; C-4-6 annoté, C-4-17.
  - **LOW** — AC-21 et D-6.2 attribuaient « Payer le décompte » à tva4b-6 : c'est `sec:decompte-tva-payer` de tva4b-5
    (D-5.1 neuf ; tva4b-6 AC-16 écrit `sec:matching-tva`) ; AC-20 n'inscrivait pas ses codes à la table du § 10 de
    `docs/api-external.md` (tva4b-7 C-7-10 en filet) : trois codes neufs en `200` (`failed[]`), lignes réemployées
    complétées ; D-3.4 disait périmé l'emploi de `trouver_dans` par tva4b-4 côté tva4b-3, repris là-bas depuis
    (tva4b-3 l. 93, 598) : annoté.
  - Reprises croisées vérifiées : index `(payment_entry_id, company_id)` (déjà appliqué, D-1.1) ; `periodicity`,
    `cle_de_tri()`, `SITES_INDIRECTS`, `verrouiller_exercices_du_paiement`, AC-21, § 10 appliqués ici. Décisions du
    mainteneur du 2026-12-10 : aucun taux écrit dans la fiche, aucun écran (règle d'interface sans objet).
  - Symptômes grepés sur toute la fiche : `periodicity`, `year, period, kind`, `period_end` croissant, `cle_de_tri`,
    `verrouiller_`, `for_actor`, `SITES_INDIRECTS`, `D-6.2`, « chapitre du manuel », `§ 10`, « ne l'emploie pas ». Restent
    des annotations datées, des entrées de passes passées et le jugement de splitting de la P1 (« deux registres de tests
    d'inventaire » : relevé daté, laissé tel quel).
  - **Axes exercés** : la remédiation de la P3 (les deux LOW) contre tva4b-1 et le code ; les sept reprises croisées
    contre `audit_label_registry.rs` (structure de `SITES_INDIRECTS`, sens 1 et 2), `vat_returns.rs` (rangs 2 à 4),
    `entities/vat_return.rs` (`periodicity`, `revision: i32`), `vat_settings.rs` (`VatPeriodicity::as_str`),
    `docs/api-external.md` § 10 (codes `200 (failed[])`), fiches 87-5a (AC-11, AC-12), tva4b-6 (§ A, AC-14, AC-16,
    D-4), tva4b-5 (`sec:decompte-tva-payer`), tva4b-3 (AC-3, dépendances), tva4b-7 (C-7-10), registre (C-0-15 à C-0-18).
  - **Axes non exercés** : le reste de la fiche hors points touchés (AC-2, AC-6 à AC-10 hors AC-8.3, AC-12, AC-16 à
    AC-18, pattern batch au-delà de sa citation, i18n hors AC-19) ; `audit_acteur_garde.rs` (garde des acteurs, non
    relue pour les constructeurs déplacés) ; aucune exécution (consignes) ; registre de l'Epic 87 non relu.
  - **Signal de découpage** : trois MEDIUM d'origine neufs, distincts de ceux des passes précédentes et sans recyclage
    (`CLAUDE.md`, amendement D5 : ne découpe pas) ; la condition 4a/4b écrite à la P1 visait un MEDIUM d'origine neuf à la
    P2 ; un tel MEDIUM paraît ici à la P4 — déclaré à l'orchestrateur (C-0-15 a écarté le découpage).
- 2026-12-10 — **Validation P5** — passe ciblée (P5), modèle B, sur la remédiation de la P4 (`3b5625302`) et les reprises
  croisées qui visent cette fiche. Résultat avant remédiation : **0 CRITICAL, 1 HIGH, 0 MEDIUM, 3 LOW**. Le HIGH **naît
  d'une remédiation de la P4** (recyclage : C-4-17) ; les trois LOW viennent de la P4 (deux) et d'une reprise croisée non
  appliquée. Statut : **`drafted`** (un HIGH ; nouvelle passe requise). Remédié :
  - **H1** (né de la P4, C-4-17) — `verrouiller_exercices_du_paiement` écrite `pub(crate)` alors que T-12, un test
    d'intégration de `crates/kesh-db/tests/`, l'appelle seule : un item `pub(crate)` est invisible d'un test d'intégration
    (le test ne compile pas ; même famille que la P6 de la validation de la 31-1). Rendue `pub` (AC-8.3, C-4-17), ainsi que
    `lock_for_payment_in_tx` (que T-12 appelle aussi ; `lock_for_filing_in_tx`, sa voisine, est `pub`). Lu :
    `vat_returns.rs:220`, `:433` (`pub async fn`), `:130`, `:159` (privées aujourd'hui).
  - **LOW 1** — reprise croisée non appliquée (`reprises-croisées`, « partie paiement de `api-external.md:2972-2973` ») :
    AC-20 la porte (la phrase « …le paiement de la différence … ne sont pas faits par Kesh » est fausse pour une
    concordance annuelle confirmée, payable par le rapprochement ; lu `api-external.md:2972-2973`, tva4b-1 AC-18 qui laisse
    cette moitié à la fiche, tva4b-3 AC-3 sur les décomptes `annual`).
  - **LOW 2** — AC-1 déclare les constructeurs « seul site de construction » des deux traces, qu'aucun test ne garde : un
    littéral `"vat_return.paid"` dans un `for_actor` de `reconciliation_vat.rs` est résolu par l'extracteur de
    `audit_label_registry.rs` (déjà dans `ACTIONS`) et ne fait rien rougir ; la forme non littérale de M16 est seule vue.
    T-30 gagne un test de lecture des sources (`vat_payment_inventory.rs`), M16 une seconde forme, T8 suit.
  - **LOW 3** — AC-19 plaçait les deux actions « après `filed` / `reopened` » : `ACTIONS` est triée par code
    (`audit_labels.rs:264-268`), elles vont entre les deux ; reformulé.
  - Symptômes grepés sur toute la fiche : `pub(crate)` (restent les annotations datées et les entrées de passes passées),
    `lock_for_payment_in_tx`, `verrouiller_exercices_du_paiement`, `2972`, `seul site`/`seul` appliqué aux constructeurs,
    `après filed`, `T-12`, `M16`.
  - Reprises croisées vérifiées (appliquées par la P4, relues) : `periodicity` (`VatPeriodicity::as_str`,
    `vat_settings.rs:67` ; `revision: i32`, `entities/vat_return.rs:52`), constructeurs de trace et ligne de
    `SITES_INDIRECTS` (`audit_label_registry.rs:97`, `FORMES:49-59`, sens 1 et 2 ; `audit_acteur_garde.rs` motifs 1 à 5 : les
    constructeurs passent une clé en variable, non `None`, aucun site neuf), `cle_de_tri` `(NaiveDate, i32, i64)` (87-5a
    AC-12), AC-21 (`sec:decompte-tva-payer` dans tva4b-5), § 10, D-3.4 (`trouver_dans`, tva4b-3 AC-3 l. 91). Décisions du
    mainteneur du 2026-12-10 : aucun taux, aucun écran (règle d'interface sans objet).
  - **Axes exercés** : chaque remédiation de la P4 (C-4-16, C-4-17, C-4-18, AC-21, § 10, D-3.4, M16) contre le code
    (`audit_label_registry.rs` entier, `audit_acteur_garde.rs` en-tête, `vat_returns.rs`, `audit_labels.rs`,
    `kesh-reconciliation/Cargo.toml`, `BankTransaction`, `VatPeriodicity`) ; les fiches 87-5a (AC-11, AC-12), tva4b-1
    (C-1-18), tva4b-3 (AC-3) ; visibilité des items posés par rapport aux tests qui les appellent ; propagation par grep.
  - **Axes non exercés** : le reste de la fiche (AC-2 à AC-10, AC-12 à AC-18, T-1 à T-11, T-13 à T-29 hors points
    touchés) ; `REFERENCES` de `audit_acteur_garde.rs` ; `audit_route_registry.rs` (aucune route neuve) ; aucune exécution
    (consignes).
  - **Signal de découpage** : un HIGH qui naît d'un correctif de la passe précédente remplit la condition 4a/4b écrite à la
    P1 (« une passe ultérieure rend un finding qui naît d'un correctif ») ; il touche une visibilité de fonction, non une
    règle métier ; déclaré à l'orchestrateur (C-0-15 a écarté le découpage).
  - **À reprendre ailleurs** (non édité) : 87-5a AC-11 attend que les deux codes d'audit de l'acompte s'ajoutent « à la
    ligne de leur site » dans les fichiers de l'acceptation et de l'annulation ; ici les constructeurs vivent dans
    `vat_liabilities.rs` (C-4-16) : une seule ligne, deux codes de plus ; fichier d'epic : `bank_account_closed_inventory.rs`
    est sous `crates/kesh-api/tests/` (le tableau des fichiers communs dit `crates/kesh-db/tests/`), et `audit_label_registry.rs`
    n'y figure pas ; `audit_route_registry.rs` et `dates_recues_garde.rs` y sont rangés pour tva4b-4, qui n'ajoute aucune
    route ni date reçue.
- 2026-12-10 — **Validation P6** — passe ciblée (P6), modèle A, sur la remédiation de la P5 (`f6501bbde`) et les reprises
  croisées qui visent cette fiche. Résultat avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**. Statut passé à
  **`ready-for-dev`** (aucun finding au-dessus de LOW). Remédié :
  - **LOW 1** (né de la P5) — la cellule de M16 attribuait la forme non littérale à
    `les_codes_de_l_inventaire_sont_verifies_dans_le_fichier_de_leur_site` seule, alors que, sans ligne pour
    `reconciliation_vat.rs`, c'est `tout_site_dont_l_action_n_est_pas_litterale_est_inventorie` qui rougit ; et T-30 nommait
    « seconde forme » ce que M16 range en troisième. Cellule récrite cas par cas ; T-30 dit « forme littérale ».
  - **LOW 2** (né de la P5) — `verrouiller_exercices_du_paiement`, devenue `pub`, peut être appelée hors de l'ordre des
    verrous : AC-8.3 exige un doc-comment de précondition (rangs 1 et 2 pris ou sautés, aucun rang 4 pris). Lu :
    `vat_returns.rs:159-192` (rang 3 entre l'année et les versions).
  - **LOW 3** (né de la P5) — le test « seul site » de T-30 disait « en production » sans périmètre : précisé (sources Rust
    `crates/*/src/**/*.rs`, commentaires et `mod tests` masqués ; `.ftl`, frontend et documentation hors périmètre). Lu :
    `grep -rln '"vat_return.filed"' crates/*/src` → `audit_labels.rs`, `repositories/vat_returns.rs`, `routes/vat_returns.rs`.
  - **Reprise croisée appliquée** (arbitrage de l'orchestrateur, non comptée comme finding de la passe) : clés des traces
    `vat_return.paid` (AC-11) et `vat_return.payment_cancelled` (AC-14) en `snake_case`, comme `routes/vat_returns.rs:334-341`
    et 87-5a C-5a-17 ; `reconciliation.cancelled` reste en `camelCase` (`reconciliation_cancel.rs:1041-1050`), précisé ;
    C-4-19 ajouté.
  - **Vérifié juste (P5)** : `pub` de `lock_for_payment_in_tx` et `verrouiller_exercices_du_paiement` (T-12,
    `crates/kesh-db/tests/`) ; chaque fonction appelée par un test de `crates/kesh-db/tests/` est publique — les cinq de
    l'AC-1 (appelées aussi de `kesh-api`), `VAT_RETURN_BY_PAYMENT_ENTRY_SQL` (« constante publique », AC-13), `Lecture`
    (`journal_entries.rs:2047`, `pub enum`), `attendre_une_requete_en_cours` (`test_fixtures.rs`), modules de
    `repositories/mod.rs` tous `pub mod` ; AC-20, partie paiement de `api-external.md:2972-2973` (lue), cohérente avec
    tva4b-1 l. 396-398 et tva4b-7 l. 221-222 ; ordre d'`ACTIONS` (`audit_labels.rs:264-268`, test
    `les_trois_listes_sont_triees_et_sans_doublon` ; `paid` < `payment_cancelled` en octets) ; T-30 placé dans
    `crates/kesh-api/tests/vat_payment_inventory.rs` (T-29, T8, l. 832), lexique accessible par `#[path]` comme
    `bank_account_closed_inventory.rs:64`.
  - Symptômes grepés sur toute la fiche : `bankTransactionId`, `bankAccountId`, `transactionAmount`,
    `reversalJournalEntryId` (restent les formes JSON de l'API, justes en `camelCase`), `seconde forme`, `en production`,
    `M16`, `pub(crate)`.
  - Reprises croisées vérifiées : index `(payment_entry_id, company_id)`, `cle_de_tri`, `SITES_INDIRECTS`,
    `verrouiller_exercices_du_paiement`, `periodicity` (trois objets), AC-21, partie paiement de `:2972-2973`, snake_case
    (appliquée). Les compteurs d'`audit_route_registry.rs` (reprise de tva4b-3 P8) sont sans objet : aucune route neuve.
    Décisions du mainteneur du 2026-12-10 : aucun taux, aucun écran.
  - **Axes exercés** : chaque remédiation de la P5 contre le code ; visibilité de tout item appelé depuis
    `crates/kesh-db/tests/` ; ordre d'`ACTIONS` ; AC-20 contre `api-external.md` et tva4b-1, tva4b-7 ; M16 contre les deux
    tests d'`audit_label_registry.rs` ; reprises croisées ; propagation par grep.
  - **Axes non exercés** : le reste de la fiche (AC-2 à AC-7, AC-9, AC-10, AC-12, AC-13, AC-15 à AC-18, T-1 à T-11, T-13
    à T-29 hors points touchés) ; `REFERENCES` d'`audit_acteur_garde.rs` ; aucune exécution (consignes).
  - **Signal de découpage** : aucun (LOW seulement).
- 2026-12-10 — **Validation P7** — passe ciblée (P7), modèle C, sur la remédiation de la P6 (`4d936eca6`). Résultat avant
  remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW**, aucun né d'une reprise de P6 au-dessus de LOW. Statut maintenu à
  **`ready-for-dev`** (aucun finding au-dessus de LOW). Remédié :
  - **LOW 1** (né de la P6, C-4-19) — les clés `snake_case` de `vat_return.paid` et `vat_return.payment_cancelled`, et les
    clés `camelCase` de `reconciliation.cancelled`, n'étaient épinglées par aucun test ; T-14 et T-22 les lisent une à une.
  - **LOW 2** (reprise croisée de tva4b-6, non appliquée en P6) — la phrase « sans elle, l'écran ne libelle … » (l. 190)
    est mise au présent : l'écran lit `periodicity`, sans repli « année / n ».
  - **Vérifié juste (P6)** : M16 contre `audit_label_registry.rs:272-301` (les deux tests nommés) ; précondition de
    `verrouiller_exercices_du_paiement` contre `vat_returns.rs:159-192` (rangs 2, 3, 4) ; C-4-19 contre `routes/vat_returns.rs:334-341`,
    `:651-665`, `:850-866` (snake pour tout `vat_return.*`), `reconciliation_cancel.rs:1041-1050` (camel), `grouped_settlements.rs`
    (`reconciliation.accepted` snake) ; ordre d'`ACTIONS` (`audit_labels.rs:264-268`).
  - **Symptômes grepés sur toute la fiche** : clés camelCase restantes (`bankTransactionId`, `paymentEntryId`, `amountDue`,
    `rfReference`, `transactionAmount`, `reversalJournalEntryId`) — toutes des formes JSON de l'API ; `periodicity`,
    `vatLiabilityTarget`, `repli`. Reprises croisées de tva4b-4 relues (`reprises-croisees.md`) : toutes appliquées.
    Décisions du mainteneur du 2026-12-10 : sans objet (la fiche ne porte ni taux ni écran).
  - **Axes exercés** : chaque remédiation de la P6 contre le code ; casse des clés des traces ; rangs de verrou ; ordre
    d'`ACTIONS` ; tests nommés de `audit_label_registry.rs` ; reprises croisées ; décisions du 2026-12-10 ; grep des valeurs.
  - **Axes non exercés** : le reste de la fiche (AC-1 à AC-7, AC-9, AC-10, AC-12, AC-13, AC-15 à AC-18 ; T-1 à T-13,
    T-15 à T-21, T-23 à T-29 hors points touchés) ; `REFERENCES` d'`audit_acteur_garde.rs` ; aucune exécution (consignes).
  - **Signal de découpage** : aucun.
- 2026-12-12 — **Développement** (`bmad-dev-story`, mode non interactif), branche `story/tva4b-4-paiement-rapprochement`
  partie de `a87775b91` (Epic 84 complet, tva4b-1 à tva4b-3, `main` v0.26.1). Statut : **`review`**.
  - **Étape 0 — lignes relues au code, et ce qui en est fait** (la fiche citait la tête `dcdc94494`) :
    `routes/reconciliation.rs` — `CandidateType` l. 210 (fiche 211), `candidate_rank` l. 300 (301),
    `order_candidates` l. 352, `TxDocuments` l. 362 (363), `AcceptProposalInput` l. 1027 (1028),
    `ACCEPT_PROPOSAL_TYPES` l. 1137 (1138), `get_proposals` l. 1201 (1216), `post_accept` l. 1930 (1945),
    `accept_batch` l. 2382 (2397), `accept_one` l. 2516 (2531), `refuse_wrong_direction` l. 2803 (2818),
    `accept_one_supplier_invoice` l. 3966 (3981), `accept_one_rule` l. 4633 (4648), `get_reconciliation_transaction`
    l. 6690 (6721), `post_cancel_reconciliation` l. 6810 (6825) : décalage de 1 à 31 lignes, sens inchangé, rien à
    corriger d'autre ; `reconciliation_cancel.rs` — `ReconciliationKind` l. 79, `SUPPLIER_SETTLEMENT_CLASSIFY_SQL`
    l. 125, `classify` l. 167, `cancel_in_tx` l. 739, `matched_entry_id = NULL` l. 867 et 908, `reverse_in_tx` l. 973
    (fiche 970) ; `grouped_settlements.rs:2325` (`unlink_group_transaction_in_tx`, l. 2318) ; `vat_returns.rs` —
    `sentinelle_et_localisation` l. 145 (fiche 130), `verrouiller_rangs_2_a_4` l. 174 (159), `lock_for_filing_in_tx`
    l. 448 ; `matching.rs` — `SUPPLIER_DESIGNATION_MIN_ALNUM` l. 110, `supplier_normalize` l. 115, `propose_matches`
    l. 166, `amount_score` l. 219 (inchangés, non touchés) ; `entities/account.rs:126` (`AccountRole::ALL`) ;
    `journal_entries.rs:2047` (`Lecture`, `pub enum`) ; `bank_accounts.rs:1194` (`opening_entry_description`).
  - **Points renvoyés à l'étape 0** : D-1.1 index `idx_vat_returns_payment_entry (payment_entry_id, company_id)` lu au
    squash (l. 1704) et à la migration (l. 50), conforme à C-1-16 ; D-1.2 colonne lue par `COLONNES` et
    `VatReturnRecord.payment_entry_id` ; D-1.3 `usable_settlement_account(conn, company_id, lock)` **publique**
    (`company_invoice_settings.rs:2163`, `AccountLock::{None, Share, Update}` l. 2110) — employée telle quelle, aucune
    seconde requête ; D-1.4 `paymentEntryId` déjà exposé par la vue d'un décompte (`services/depots_tva.rs:762`) et
    `VAT_SETTLEMENT_PAID` rendu par `blocage_d_annulation` (`services/decompte_ecriture.rs`) — rien à ajouter ;
    D-3.1/D-3.5 `rf_reference` normalisée et facultative, `amount_due` signée (`entities/vat_return.rs`) ; D-3.3
    `409 VAT_RETURN_PAID` (`errors.rs:5606`) ; D-3.4 `CreditorReference::trouver_dans` publique
    (`creditor_reference.rs:118`), employée sans recopie. Inventaire C-1-18 du doc-comment de `vat_returns.rs` récrit
    (les deux écrivains nommés). Reprises croisées qui citent tva4b-4 : `trouver_dans` (appliquée) ; index composé
    (vérifié) ; `cle_de_tri()`, ligne de `SITES_INDIRECTS`, `verrouiller_exercices_du_paiement` extraite (appliquées) ;
    `periodicity` dans les trois objets `vatReturn` (appliquée, AC-5 et AC-15) ; AC-21 « Payer le décompte » = tva4b-5
    (aucun manuel touché ici) ; partie paiement de `api-external.md` (l. 3062 au code, la fiche disait 2972-2973 :
    récrite) ; clés d'audit en `snake_case` (C-0-19, appliquées) ; l. 190 de la fiche (déjà au présent depuis la P7).
    Aucune décision C-0-* contredite ; les compteurs d'`audit_route_registry.rs` sont sans objet (aucune route neuve).
  - **Fait** : T0 à T11 (voir Dev Agent Record : gates, mutations M1 à M16, écarts). Choix C-4-20 à C-4-26.
  - **Commits** : `bf221bebf` (tests), `edc2d8726` (code, dernier commit de code de production), `bcdf68c1f`
    (fixtures de test), `5d5334413` (docs), `176cdf80a` (registre `vat_returns_ecritures_closes.rs`), puis la fiche.
- 2026-12-13 — **Revue de code P1** — passe complète, modèle A (périmètre `a87775b91...866314150`). Résultat : **0
  CRITICAL, 0 HIGH, 1 MEDIUM, 8 LOW**. Remédiation (toutes les prémisses relues au code avant correction) :
  - **M1 corrigé** (remède retenu par l'orchestrateur) — prémisse confirmée : `sentinelle_et_localisation`
    (`vat_returns.rs`, `LOCK IN SHARE MODE` après la sentinelle) contre la lecture `FOR UPDATE` de la précision
    prise après l'exercice sans sentinelle (`reconciliation_cancel.rs`, ancienne étape 3 suite). `cancel_in_tx` prend la
    sentinelle de la société avant l'étape (3) pour toute écriture propre (étape 3 zéro, C-4-27) ; un lot qui porte une
    proposition `vat_liability` la prend en tête (`accept_batch`, C-4-28). T-31 remplacé par trois tests à deux
    connexions contre un vrai geste de décompte (`lock_for_payment_in_tx`), qui exigent que les deux aboutissent sans
    1213 : `t31a_…` et `t31b_…` (`kesh-db`), `t31c_…` (lot mixte éclatement + `vat_liability`, `kesh-api`). AC-13,
    T-31, doc-comments de `refine_vat_liability` et de `cancel_in_tx` corrigés pour ne dire que ce que les tests
    prouvent, et le cycle restant (verrou d'intervalle du classement contre un lot qui tient la sentinelle) écrit comme
    rejoué. **Mutations jouées** (code rétabli par l'outil d'édition, diff relu) : lot P1a — sentinelle de l'annulation
    retirée (M17), sentinelle de lot retirée (M18), précision rendue à `FOR UPDATE` par l'index (M19) → rougissent
    `t31a_…` (1213 du geste), `t31c_…` (1213 du geste), `t32c_…` (1205), et `t31b_…` (l'annulation n'attend plus la
    sentinelle) ; lot P1b — précision faite avant la sentinelle (M7) → `t31b_…` seul rougit (1213 du geste). Journaux
    `e84b4/mutP1a.log`, `mutP1b.log`. Effet sur un test existant : `s34_11b_ac4_deux_annulations_simultanees`
    (`reconciliation_link_entry_e2e.rs`) sondait deux attentes sur le verrou de l'écriture ; la seconde annulation
    attend désormais la sentinelle — sonde adaptée (une attente sur chacun des deux verrous), propriété inchangée.
  - **L1** — clippy et nextest complète rejoués sur l'arbre final (ci-dessous).
  - **L2 corrigé** — `refusal_failed_proposal` choisit codes et clé de `details` par un `match` exhaustif sur la cible
    (valeurs inchangées ; T-17 vert).
  - **L3 corrigé** — `VatLiabilityTarget::kind()` retirée (aucun appelant, `grep` sur le dépôt).
  - **L4 corrigé** — langue comptable absente : erreur de lot (`DbError::Invariant`, `500`) par un `Result` extérieur
    d'`accept_one` ; `accept_one_vat_liability` reçoit `&LibellesTva` (C-4-30). Bras inatteignable, non testé à
    l'exécution (la route lit toujours la langue quand le lot porte une proposition `vat_liability`).
  - **L5 corrigé** — `find_by_payment_entry` en forme verrouillante lit sans verrou puis verrouille la seule ligne
    trouvée par sa clé primaire (C-4-29) ; sans course, la lecture étant faite sous la sentinelle que tiennent les deux
    écrivains de la colonne. Test neuf `t32c_…` (rougit sous M19) ; `t32a_…` asserte le plan de la lecture ordinaire.
  - **L6 corrigé** — l'inventaire (a) de T-29 voit aussi `INSERT`/`REPLACE` (toutes formes) dans `vat_returns` qui
    nomment `payment_entry_id` (colonnes ou `ON DUPLICATE KEY UPDATE`), avec six cas construits qui rougissent et trois
    neutres ; aucun site neuf en production.
  - **L7 corrigé** — `docs/api-external.md` : exclusion de la ligne à `notice` écrite ; compte de prestataire = `409
    BANK_ACCOUNT_IS_PROVIDER`, pas de propositions. AC-5 de la fiche annoté de même.
  - **L8 corrigé** — `propose_vat_liabilities` extrait les références RF une fois par transaction (ensemble), puis
    compare par cible ; tests unitaires de la note verts.
  - **Rejeté** : aucun. **Renvoyé en issue** : aucun.
  - **Gates réellement passés** (place 1, dev2) : `cargo fmt --check` vert ; `clippy --workspace --all-targets -D
    warnings` **vert** sur l'arbre final (`clippy-p1-final2.log`) ; nextest ciblée intermédiaire (`cible-p1` : 170/172,
    les deux nouveaux tests mal montés, corrigés ; `cible-p1b`, `cible-p1c` verts) ; **nextest complète finale**
    (`review-p1-final.log`, profil ci) : **9009 exécutés, 9009 passés, 29 ignorés**. Une première complète
    (`review-p1.log`) rendait 9008/9009, l'échec étant la sonde de `s34_11b_ac4_…` (ci-dessus). Aucun frontend ni E2E :
    aucun fichier `frontend/` touché.
- 2026-12-13 — **Revue de code P2** — passe complète, modèle A (périmètre : la remédiation P1, `866314150..9abb46b40`).
  Résultat : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW**. Remédiation (prémisses relues au code avant correction) :
  - **M1 corrigé** (remède (b) retenu par l'orchestrateur) — prémisse confirmée au code (`acquire_company_sentinel_lock` :
    `SELECT id FROM companies WHERE id = ? FOR UPDATE` ; clés étrangères `company_id → companies` du squash) **et à
    l'exécution** : relevé `SHOW ENGINE INNODB STATUS` de `t34c_…`, l'`INSERT INTO journal_entries` d'une création
    attend « lock mode S » sur `companies` que l'annulation tient en X en attendant `fiscal_years`. L'annulation lit
    l'écriture liée et sa cible **hors de la transaction, avant elle** (`read_payment_outside_tx`, connexion du pool,
    autocommit — et non une lecture verrouillante dans la transaction, qui tiendrait `vat_returns` avant la sentinelle) ;
    `cancel_in_tx` reçoit cette lecture (`lu`) et **ne prend la sentinelle que pour un paiement de TVA** (ou si
    l'écriture tenue n'est plus celle lue) ; une cible trouvée sans sentinelle arrête le geste (`Invariant`). Une
    annulation ordinaire retrouve l'ordre d'avant la story. Démonstration de l'absence de course au Dev Agent Record.
    Tests neufs T-34 (a) à (d), contre un vrai `create_in_tx` du même exercice. AC-13, C-4-27, C-4-28 (coût), C-4-29
    (annotée), doc de `refine_vat_liability`, de `cancel_in_tx` (étape 3 zéro) et de `find_by_payment_entry` corrigées
    pour ne dire que ce que les tests prouvent. Constat en cours de route : un cycle **antérieur à la story** (plancher
    de numérotation contre l'écriture annulée quand elle est la dernière de l'exercice), écarté des mesures T-34 et
    renvoyé en issue (texte ci-dessous).
  - **L1 corrigé** — le cycle du classement sur `supplier_invoices.settlement_journal_entry_id` nommé à côté de celui
    d'`invoice_settlements` (doc de `cancel_in_tx`, C-4-27, AC-13) ; écrits comme rejoués, non testés, non fermés.
  - **L2 corrigé** — M5 (34-11b) rejouée : `s34_11b_ac4_…` rougit (deux retraits seuls). Sa sonde revient à la forme
    d'origine (deux attentes sur le verrou de l'écriture), la sentinelle n'étant plus prise pour une écriture ordinaire ;
    doc-comment mis à jour.
  - **L3 corrigé** — l'inventaire (a) voit les insertions positionnelles (`VALUES`, `SELECT` sans liste de colonnes),
    `INSERT … SET`, et les noms de table qualifiés ou entre guillemets obliques, pour l'`UPDATE` comme pour l'insertion ;
    huit cas construits neufs qui rougissent, quatre neutres ; sondes L3a et L3b rouges ; aucun site neuf en production.
  - **L4 corrigé** — M17, M18, M19 rejouées une à une (tableau du Dev Agent Record) ; attribution P1 rectifiée (M17
    rougit aussi `t31b_…`).
  - **Rejeté** : aucun. **Renvoyé en issue** : aucun finding ; un constat hors périmètre (texte proposé à
    l'orchestrateur, aucune issue ouverte) — « Dé-rapprochement d'une écriture propre : interblocage avec toute création
    d'écriture du même exercice quand l'écriture annulée est la dernière de l'exercice » (`cancel_in_tx` verrouille
    l'écriture puis l'exercice ; `next_number_for` verrouille, sous l'exercice, la ligne de numéro maximal par `MAX
    (entry_number) … FOR UPDATE` ; rejoué des deux côtés, aucune donnée fausse ; P3, `technical-debt`).
  - **Signal de découpage** : sévérité stable (MEDIUM en P1 et P2) sur l'ordre des verrous, MEDIUM de P2 né de la
    remédiation P1 ; décision de l'orchestrateur (C-0-21) : pas de découpage.
  - **Gates réellement passés** (place 1, dev2) : `cargo fmt --check` vert ; `clippy --workspace --all-targets -D
    warnings` vert (`clippy-p2.log`, puis `clippy-p2-final.log` sur l'arbre final) ; nextest ciblées (`p2-cible` :
    42/43, `t34a_…` rouge sur le cycle du plancher, écarté ; `p2-t34` 4/4 ; `p2-reference-sans-mutation` 11/11) ;
    mutations ci-dessus ; **nextest complète finale** (`review-p2.log`, profil ci) : **9013 exécutés, 9013 passés, 29
    ignorés**. Aucun frontend ni E2E : aucun fichier `frontend/`, aucun écran touché.
- 2026-12-13 — **Revue de code P3** — passe complète, modèle B (périmètre : la remédiation P2, `9abb46b40..a1e1f54a8`).
  Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW. Aucun finding au-dessus de LOW : C-0-21 ne se déclenche pas.
  Prémisses relues au code : L1 (`reconciliation_cancel.rs`, doc de `refine_vat_liability` « réservé au paiement de
  TVA » ; étape 3 : exercice puis contre-passation), L2 (gardes `lu.entry_id != Some(entry_id)` et arrêt `Invariant`),
  L3 (`grep -rnF NOT_READ crates` : définition et quatre sites de tests), L4 (précondition de `find_by_payment_entry`,
  en-tête de `vat_payment_inventory.rs`) — toutes exactes.
  - **L1 corrigé** — le cycle exercice ↔ sentinelle écrit comme valant aussi pour l'annulation **ordinaire**, rejoué des
    deux côtés, sans test (doc de `refine_vat_liability` et de `cancel_in_tx`, doc de `t34c_…`, AC-13, C-4-27).
  - **L2 corrigé** — deux mutations propres, jouées une à une et restaurées aussitôt : (A) arrêt `Invariant` neutralisé
    (`&& false`) : `t34d_…` rouge, `t34a`, `t34b`, `t34c` verts ; (B) branche `lu.entry_id != Some(entry_id)` retirée :
    `t34d_…` rouge, les trois autres verts. Aucune ne survit, aucun test neuf. Doc-comment de `t34d` aligné sur ce
    qu'il affirme (deux assertions ; les lectures exacte et ordinaire renvoyées à T-34 a et b). Journaux
    `p3-reference.log`, `p3-mutA.log`, `p3-mutB.log`.
  - **L3 corrigé** — champs de `PaymentReadOutsideTx` privés ; `NOT_READ` et la nouvelle `fabrique(entry_id, pays)` sous
    `#[cfg(any(test, feature = "test-support"))]` : feature `test-support` de `kesh-db` (auto-dev-dépendance, et
    dev-dépendance de `kesh-api`, résolveur 3), inscrite au registre `FEATURES_DE_TEST` de `configuration_transmise.rs`
    (garde existante, rouge sans cette inscription). Un appelant de production ne compile plus avec. Tests migrés sur
    `fabrique` (`vat_liabilities_repository.rs`). `Cargo.lock` : une ligne.
  - **L4 corrigé** — précondition de `find_by_payment_entry` reformulée (« si une cible existe ») ; en-tête de
    `vat_payment_inventory.rs` mis à jour (`{COLONNES}` hors parenthèses signalé, entre parenthèses non vu).
  - **Rejeté** : aucun. **Renvoyé en issue** : aucun.
  - **Gates réellement passés** (place 1, dev2) : `cargo fmt --check` vert ; `clippy --workspace --all-targets -D
    warnings` vert (`clippy-p3b.log`, avant l'inscription au registre `FEATURES_DE_TEST`, seul changement ensuite, dans
    un fichier de test) ; **nextest complète finale** (`review-p3.log`, profil ci, arbre final) : **9013 exécutés, 9013
    passés, 29 ignorés** (un premier passage : 1 échec, la garde `la_feature_de_test_n_entre_pas_en_production`,
    corrigé par l'inscription). Aucun frontend ni E2E : aucun écran touché.
- 2026-12-13 — **Revue de code P4** (passe ciblée sur `a1e1f54a8..323b3d984`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 2 LOW —
  **boucle close**. Clippy `--workspace --all-targets -D warnings` rejoué sur l'arbre final par l'orchestrateur : vert
  (`e84b4/clippy-p4.log`). LOW-1, annotation de l'orchestrateur : « un appelant de production qui passe `NOT_READ` ne
  compile pas » vaut pour le binaire de production (`cargo build --release -p kesh-api`, Dockerfile), non pour le build
  `--workspace --all-targets` de la CI, qui unifie les dev-dépendances ; le filet réel est l'image publiée. LOW-2
  (cycle exercice ↔ sentinelle de l'annulation ordinaire, sans test) : texte d'issue prêt, non ouvert (registre de
  l'orchestrateur, entrée 18). Tendance de la revue : P1 complète (A) 0/0/1/8 → P2 complète (A) 0/0/1/4 → P3 complète
  (B) 0/0/0/4 → P4 ciblée 0/0/0/2. Signal de découpage déclaré en P2, non suivi (C-0-21), non redéclenché en P3.
  Statut `done`.
