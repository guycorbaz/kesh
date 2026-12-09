# Story 82-4a : Recodage — appariement des lignes de TVA (serveur)

Status: done

<!-- Fille de `82-4-recodage-appariement-tva.md` (mère `split`, 2026-12-05, choix C-82-4-1). Fiche écrite le
     2026-12-05 par l'agent de fiche de l'Epic 82 (bmad-create-story, mode non interactif), sur `epic/82-saisie-recodage`
     à `6ae7fbb3d`. Les lignes citées valent à `6ae7fbb3d` pour la branche de l'epic, à `816e77980` pour
     `epic/tva-8-gels` et à `d8b50bd2a` pour `story/tva1-4a-ligne-codee-schema` ; elles se relisent à T0. Statut
     `drafted` jusqu'à la clôture de la boucle de validation. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 ; fichier `_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Conception** : § 0 (principes 5 et 6), § 1.3, § 1.4, § 1.5, § 3.1 (déductibilité), § 7.2, § 7.3, § 8 (point 3), § 9.2
(ligne TVA-2 : « route de recodage »), § 11 (risques 8, 9, 11), § 12 ligne TVA-2.4. **Branche** :
`story/82-4a-appariement-tva-serveur`, partie de `epic/82-saisie-recodage`. **Issues** : aucune (`refs` seulement ; aucun
mot-clé de fermeture). **Migration** : **aucune**. **Type** : ajout au contrat de l'API (deux routes neuves), release `c`.

**Modules touchés (crates Rust et paquets npm) : quatre, cinq si la garde de 81-5a est au code à T0** — `kesh-core`
(règle d'appariement pure, attendu de TVA partagé avec 81-4b), `kesh-db` (lecture paginée des écritures à apparier,
application par écriture), `kesh-api` (deux routes, registres, documentation), `kesh-i18n` (un message serveur), et,
*validation P3*, `frontend` pour **une ligne d'un test** (le code neuf classé à `AUTRES_CODES_VAT` de la garde de 81-5a,
AC-5, C-82-4a-14). L'écran est la fille 82-4b. Au plus à la borne (cinq), non au-delà : pas de découpage de plus.

## Dépendances

⛔ **Aucun développement ne commence avant que les stories marquées « exigée » soient fusionnées dans
`epic/82-saisie-recodage`** (directement, ou par la fusion de leur branche d'epic). T0 relit au code ce que la fiche en
attend ; tout écart s'écrit au Change Log avant la première ligne de code.

| Story | Exigée pour | Ce que la fiche en attend | État au 2026-12-05 |
|---|---|---|---|
| **82-2a** (geste « attributs de ligne », serveur) | l'application (AC-4) | `crates/kesh-db/src/repositories/line_attributes.rs` : `apply_in_tx(tx, &Ctx { company_id, acteur, may_acknowledge, acknowledge, books_locked_through }, &[EntryAttributesChange]) -> Result<Vec<AppliedEntry>, LineAttributesError>` (AC-9 de sa fiche) ; **contrat par appel C-82-2-18** : rien d'écrit sur un refus, le sort du refus (point de sauvegarde par écriture) au choix de l'appelant, écritures passées par `id` croissant, sentinelle prise une fois par l'appelant (`lock_company_sentinel_in_tx`) ; **C-82-2-19** : rôle et type des comptes lus sans refus de validité (un compte archivé depuis se recode) ; gels par `edit_permission` sur `Gesture::VatAttributes` (AC-4), accusé `LINE_ATTRIBUTES_CLOSED_PERIOD(_ADMIN_ONLY)` (AC-5), contrôles de 81-4b sur l'écriture après modification (AC-6 ; la contre-passation se contrôle quand on la recode), écriture en place et `version` + 1 (AC-7), audit `journal_entry.line_attributes_changed` (AC-8) ; `Change<LineVat>` à trois états ; `lire_roles_types_in_tx` (AC-6 de sa fiche ; paramètre `Lecture` ajouté par 82-3b, AC-3) | fiche **`ready-for-dev`** (validation P8 faite) |
| **82-3b** (recodage, serveur) | tout | module `crates/kesh-core/src/accounting/vat_recoding.rs` : `attribuer_groupes` (AC-1 de sa fiche : groupe par code, numéro libre compté sur toutes les lignes, jamais le groupe d'une `tax` seule), `raison_d_ecriture` et les valeurs `RECEIVED_MODE`, `NET_RATE_VAT_LINE`, `ENTRY_PARTLY_CODED` ; `vat_settings::premiere_annee_assujettie_reglee` ; module `crates/kesh-db/src/repositories/vat_recoding.rs` : lecture de page (transaction de lecture unique, curseur opaque, `COUNT`), `screen_freeze_facts_many` (AC-3), contrôles à blanc (codes, réglages, taux mémorisés), boucle d'application (sentinelle une fois, `SAVEPOINT sp_<entryId>`, `refus_d_element(&DbError) -> bool` à `match` exhaustif, interblocage rejoué par `retry_app_on_deadlock`, 1305 → erreur globale), variante `DbError::VatRecodingRefused(RefusRecodage)` (AC-4 de sa fiche), `MAX_RECODING_ENTRIES` = 200, `MAX_RECODING_LINES` = 1000, `MAX_RECODING_PAGE_LINES` = 5000, `FailedRecoding` et la fonction de détails partagée avec les réponses unitaires, ensemble clos des `errorCode` d'un élément refusé (AC-4) ; projection d'une écriture (`entries[]` : `entryId` … `vatAttributes`, `fxRevaluation`, `lines[]`, `check`) (AC-2) ; raison `VAT_LINE_TO_PAIR` (C-82-3b-15 : 82-3 ne propose rien dans une écriture qui porte une ligne de TVA sans code) ; registres et `docs/api-external.md` (AC-5) | fiche **`drafted`** (validation P4 faite ; C-82-3b-17, C-82-3b-18, C-82-3b-19). Le réemploi est écrit à sa fiche (AC-1, dernier point ; C-82-3b-16) : Q-82-4a-1 a sa réponse |
| **81-4a** (ligne codée, schéma) | tout | colonnes `journal_entry_lines.vat_code_id`, `vat_role`, `vat_group`, `vat_base_amount` (contraintes `chk_jel_vat_all_or_none`, `chk_jel_vat_group` 1-999) ; `kesh_core::accounting::vat_lines::{LineVat, VatLineRole}` (`vat_lines.rs:22`, `:77` sur sa branche) ; `kesh_db::entities::account::AccountRole::is_vat_account` (`crates/kesh-db/src/entities/account.rs:158`, quatre rôles, différés compris) ; rôles différés refusés par l'API (`VAT_ROLE_DEFERRED_NOT_SUPPORTED`) | code **en revue** sur `story/tva1-4a-ligne-codee-schema` (statut `review`, revue de code P1 à `b04abf6e2`), non fusionnée ; la copie de kesh-core porte les rôles différés (`chart_of_accounts/mod.rs:78`, `:81` sur sa branche) mais pas `is_vat_account` |
| **81-4b** (proposition, contrôles) | tout | `vat_lines::proposer_code(EntreeProposition) -> Proposition` (AC-2 de sa fiche) ; `controler_lignes(lignes, statut, codes, codes_avant, taux)` (AC-2, AC-4) ; `CodeLu { kind, rate_category, methods, active, deductible_pct }` ; `scinder_tva` (AC-2) ; **le calcul de l'attendu de l'avertissement** (AC-5 : base `B` = Σ des lignes `base` du groupe en valeur absolue, attendu = `line_vat_amount(B, taux)`, part déductible de `scinder_tva` sur `VatRecoverable` quand `deductible_pct` < 100, tolérance 0,01 × max(1, lignes `base` du groupe)) — ⚠️ sa fiche ne le nomme pas comme fonction : cette story l'**extrait** en fonction pure partagée (AC-1, C-82-4a-3 ; Q-82-4a-2 à l'Epic 81) | fiche **`drafted`** |
| **81-3** (réglages par année) | tout | `vat_settings::load_for_company` (`crates/kesh-db/src/repositories/vat_settings.rs:31`) ; `statut_a_la_date` (`crates/kesh-core/src/accounting/vat_settings.rs:469`) ; `VatConsideration::Received` (`:100`) ; `VatMethod::{NetTaxRate, FlatRate}` (`crates/kesh-core/src/accounting/vat_codes.rs:101`) | **fusionnée** |
| **81-2a** (taux à la date) | tout | `vat_rates::find_for_category_at_date` (`crates/kesh-db/src/repositories/vat_rates.rs:226`), seul accès daté | **fusionnée** |
| **81-1a** (codes) | tout | `VatCodeKind` (`crates/kesh-core/src/accounting/vat_codes.rs:31`), `deductible_pct` (`:217`), `vat_codes::list_by_company`, `list_equivalences_by_company` | **fusionnée** |
| **88-2** (le plus strict l'emporte) | verdicts d'écran (AC-2), par 82-3b | `freezes::{edit_permission, gels_from_facts, Gesture::VatAttributes}` (`crates/kesh-core/src/accounting/freezes.rs:406`, `:488`, `:164` sur `epic/tva-8-gels`) ; `screen_freeze_facts` (`crates/kesh-db/src/repositories/journal_entries.rs:1926`, même branche) ; `GestureVerdictResponse` | **done** sur `epic/tva-8-gels`, ni dans `main` ni dans la branche de l'epic |
| **81-5a** (formulaire codé) | **non exigée** ; la garde, si elle est au code | la garde Vitest du tableau des codes `VAT_*` de la § 10 de `docs/api-external.md` et sa liste en dur `AUTRES_CODES_VAT` (fiche `81-5a-ligne-codee-formulaire.md`, ~:398-418 : égalité exacte entre le tableau et `vat-refusals.ts` ∪ `AUTRES_CODES_VAT`) — *validation P3* : le code neuf de cette story la ferait rougir (AC-5) | fiche **`drafted`** ; garde absente du code au 2026-12-05 |

**Si 82-2a, 82-3b ou l'Epic 88 manquent au démarrage** : on **attend** — la story ne réécrit ni le geste, ni la décision
des gels, ni la mécanique de page et de lot (C-82-0-1 du registre ; DRY).

## Story

En tant qu'**Administrateur ou Comptable d'une société assujettie**, je veux que Kesh **liste les écritures d'une période
qui portent une ligne sans code sur un compte de TVA**, avec, pour chacune, **le lien base ↔ TVA qu'il propose** quand le
montant le prouve sans ambiguïté et **la raison** quand il ne peut pas décider, puis que ma confirmation **pose ces liens
par lots** par le geste « attributs de ligne », afin que la TVA de ces écritures compte au décompte tiré du grand livre
sans qu'aucun lien ne soit deviné ni posé sans moi.

## Contexte

- **Conception § 8, point 3** : « dans une écriture qui porte déjà une ligne sur un compte de TVA, Kesh propose le groupe
  base ↔ TVA quand la TVA vaut base × taux à un centime près par ligne. Sinon, il la laisse “à rattacher”. » **§ 0,
  principe 6** et `CLAUDE.md` § *Un appariement automatique propose, il ne crée jamais* : le danger n'est pas le
  doublon, c'est le **faux rattachement, muet** ; donc aucune heuristique de similarité, aucun « meilleur candidat » :
  une proposition n'existe que si **une seule** lecture de l'écriture concorde.
- **« À un centime près par ligne »** = la tolérance de l'avertissement de 81-4b (AC-5 de sa fiche : 0,01 × max(1, lignes
  `base` du groupe)). Les deux règles sont **la même fonction** (AC-1) : un lien proposé ne fait jamais naître
  `VAT_AMOUNT_DEVIATION`, et un lien que l'avertissement accepterait est le seul qu'on propose.
- **Déductibilité** (§ 3.1, #393) : sur un compte d'impôt préalable, la TVA d'un code à `deductible_pct` < 100 n'est que la
  **part déductible** ; la part non déductible est une ligne ordinaire sur la charge (81-4b, C-4-18). L'attendu suit
  81-4b (part déductible de `scinder_tva`). Une écriture historique où la part non déductible a été saisie sur le compte
  de charge **sans code** gonfle la base proposée (deux lignes du même compte, même code proposé) : pas de concordance,
  « à rattacher » (`NO_MATCH`) — jamais un lien faux.
- **TDFN et taux forfaitaire** (§ 1.4) : la vente s'écrit TVA comprise, **sans** ligne de TVA ; 81-4b refuse une ligne `tax`
  dans ces méthodes (rang 5, `VAT_TAX_LINE_NOT_ALLOWED`). Une telle écriture a été tenue « en effective » : rien n'est
  proposé (`NET_RATE_VAT_LINE`) ; saisie à la main, elle se corrige par `PUT` (les montants changent : hors du geste, qui
  ne touche aucun montant), puis se recode par 82-3 (C-82-4a-6). ⚠️ **Le `PUT` n'est pas toujours ouvert** : la garde
  d'écriture du `PUT` refuse une écriture **d'une pièce** (facture, avoir, facture fournisseur, règlement) ou une
  contre-passation (`crates/kesh-db/src/repositories/journal_entries.rs:1981-1983`, « garde d'écriture (409 :
  `ENTRY_IS_REVERSED`, `IS_A_REVERSAL`, code de la pièce, … ) »). Une facture validée dans une année en TDFN porte
  aujourd'hui une ligne de TVA (la validation l'écrit quelle que soit la méthode) : elle reste `NET_RATE_VAT_LINE`
  jusqu'à TVA-6, sans correction possible par la route d'écriture ; aucune raison ne promet donc un `PUT`.
- **Non assujetti à la date** : un code de vente ou d'impôt préalable y est refusé (rang 3) ; une ligne sur un compte de
  TVA à une telle date est une erreur de saisie ou de réglage : `NOT_ASSESSED`, rien n'est proposé. *(Validation P3)*
  Le statut `NonAssujetti` porte deux motifs (`MotifNonAssujetti::HorsInscription` et `AnneeNonReglee`,
  `crates/kesh-core/src/accounting/vat_settings.rs:479`, `:488`) : une écriture d'une année **non réglée** postérieure à
  la première année assujettie réglée (une année sautée) rend aussi `NOT_ASSESSED` — régler l'année la rend appariable.
  Écrit à `docs/api-external.md`.
- **Le montant n'est jamais recalculé** *(validation P3, droit)* : « Kesh ne recalcule pas : la TVA déductible est celle
  qui a été facturée » (conception § 1.3, art. 28 al. 1 LTVA). L'appariement ne touche aucun montant ; il ne propose
  un lien que si la TVA comptabilisée concorde. Une ligne qui ne concorde pas garde son montant tel que facturé ; elle se
  rattache à la main par le geste (l'avertissement de 81-4b accepté), et la concordance de TVA-3 la liste tant qu'elle
  reste sans code (conception § 3.2) — aucun écart n'est donc ni corrigé ni caché par cette story.
- **Contre-prestations reçues** (§ 1.5) : la TVA se tient en rôles différés, que l'API refuse jusqu'à TVA-7 : une année en
  `received` → `RECEIVED_MODE` ; une ligne sur un compte différé, quelle que soit l'année → `DEFERRED_VAT_ACCOUNT`.
  Limite écrite : une vente au comptant d'une année en reçu reste en rôles ordinaires (§ 1.5, dernier point) et serait
  appariable ; elle attend TVA-7 avec le reste de l'année, comme au recodage (C-82-3b-11), faute de la distinguer sûrement
  d'une facture validée, dont l'écriture de TVA due au moment de la validation est fausse en reçu.
- **Factures validées** (`crates/kesh-db/src/repositories/invoices.rs:1964-2040`) : l'écriture agrège le produit **par
  compte** (`ht_by_account`) et la TVA **par taux** (`vat_by_rate`, une ligne de TVA due par taux), la TVA étant la somme
  des TVA arrondies par ligne de document. Deux conséquences, écrites et non contournées : une facture à deux taux sur le
  même compte de produit n'a qu'une ligne de produit pour deux lignes de TVA → aucune concordance unique → à rattacher ;
  une facture de nombreuses lignes au même taux peut s'écarter de plus d'un centime de base × taux → à rattacher
  (Q-82-4a-3). Les lignes de document (TVA-5) ne sont pas lues.
- **Factures fournisseur validées** (`generate_purchase_journal_lines`, `crates/kesh-db/src/repositories/supplier_invoices.rs:146`,
  doc-comment `:135-142`) : une ligne de charge **par ligne de facture** (sans agrégation) et **une seule** ligne d'impôt
  préalable agrégée (Σ TVA, `:175-186`), quels que soient les taux. Conséquences : une facture à un seul taux et des
  charges au même code s'apparie (tolérance 0,01 × nombre de lignes de charge, qui couvre l'arrondi par ligne) ; une
  facture à deux taux, ou dont les charges portent deux codes (matériel et investissements, chiffres 400 et 405), n'a
  qu'une ligne de TVA pour deux ensembles → `SEVERAL_CODES` ou `NO_MATCH`. Le `PUT` de cette écriture est refusé (garde
  d'écriture) : le recours dans TVA-2 est le geste à la main (Q-82-4a-4).
- **Plusieurs lignes de TVA pour un même ensemble** (TVA saisie en deux lignes) : chaque ligne se compare **seule** à
  l'ensemble ; aucune ne concorde → `NO_MATCH`. L'avertissement de 81-4b compare leur somme ; l'appariement ne compose pas
  de sommes (il poserait deux lignes `tax` dans un groupe sur une lecture non unique). Limite écrite, recours à la main.
- **Impôt sur les acquisitions** (art. 45 LTVA, codes `acquisition`) : la TVA due s'y écrit sans base dans l'écriture
  (base déclarée, `vat_base_amount`) ; aucun genre n'apparie un code `acquisition` (pas 5) : la ligne de TVA due reste
  `NO_BASE`, et sa base se déclare à la main par le geste (AC-3). La ligne d'impôt préalable de la même écriture, si la
  charge porte un code d'achat proposé qui concorde, s'apparie comme un achat (elle compte au chiffre 400 ou 405, ce que
  l'impôt préalable sur les acquisitions est).
- **Ce qui reste sans proposition après la pose** : une écriture appariée devient « codée en partie ». Ses autres lignes
  sans code (une vente exonérée sur un autre compte, un ensemble `AMBIGUOUS`) ne sont alors plus proposées, ni ici
  (pas 4 : seuls les groupes existants), ni par 82-3 (`VAT_LINE_TO_PAIR` tant qu'une ligne de TVA reste sans code, puis
  `ENTRY_PARTLY_CODED`) ; elles se codent à la main (82-3c, code choisi, que 82-3b n'y refuse pas, C-82-3b-13 et
  C-82-3b-15). Question Q-82-4a-5.
- **Paire contre-passée** (82-2, Q-82-2-3) : la contre-passation inverse les sens ; la règle, à sens égal entre TVA et
  base, rend la même proposition des deux côtés ; la liste nomme le partenaire (projection de 82-3b), l'écran les
  sélectionne ensemble (82-4b).

## Acceptance Criteria

**AC-1 — La règle, pure (`kesh-core`).** Dans `crates/kesh-core/src/accounting/vat_recoding.rs` (module de 82-3b, complété) :

- **Attendu partagé** — `vat_lines::tva_attendue(base: Decimal, taux: Decimal, deductible_pct: Option<Decimal>) -> Decimal`
  et `vat_lines::tolerance_tva(lignes_base: usize) -> Decimal` (`crates/kesh-core/src/accounting/vat_lines.rs`, module de
  81-4a / 81-4b) : `line_vat_amount(|base|, taux)` (`crates/kesh-core/src/accounting/vat.rs:40`), puis, si
  `deductible_pct` est posé et < 100, la part déductible de `scinder_tva` ; tolérance `0,01 × max(1, n)`. **L'avertissement
  de 81-4b est réécrit sur elles**, sans changement de comportement (ses tests verts sans retouche d'assertion) ; si 81-4b
  les a déjà livrées sous un autre nom, T0 les réemploie (C-82-4a-3).
- **Entrée** — `EntreeAppariement { statut: StatutTva, lignes: Vec<LigneEcriture>, codes: HashMap<i64, CodeLu>, taux:
  HashMap<String, Option<Decimal>> }` ; `LigneEcriture { line_id, rang, debit, credit, role_compte: Option<AccountRole>,
  vat: Option<LineVat>, proposition: Option<i64> }` — `proposition` = le `code_id` de `proposer_code` pour une ligne sans
  code hors compte de TVA (calculée par le dépôt, AC-2), `None` ailleurs. `AccountRole` de kesh-core
  (`chart_of_accounts/mod.rs`), le prédicat de compte de TVA étant celui de 81-4a (une seule liste : si
  `is_vat_account` n'existe que côté kesh-db, la story l'ajoute à la copie de kesh-core et un test compare les deux).
- **Sortie** — `Appariement { raison_ecriture: Option<RaisonARattacher>, paires: Vec<Paire>, a_rattacher: Vec<(line_id,
  RaisonARattacher)> }` ; `Paire { tax_line_id, code_id, groupe: i16, bases: Vec<line_id>, bases_a_coder: Vec<line_id> }`.
- **Fonction** — `apparier(entree: &EntreeAppariement) -> Appariement`, dans cet ordre :
  1. **Lignes de TVA à apparier** `T` : lignes **sans** `vat`, sur un compte de rôle `VatPayable`, `VatRecoverable`,
     `VatPayableDeferred` ou `VatRecoverableDeferred`. Aucune → `Appariement` vide (l'écriture n'est pas listée, AC-2).
  2. **Raison d'écriture** (toutes les `T` à rattacher avec elle, aucune paire) : `NOT_ASSESSED` (`StatutTva::NonAssujetti`),
     sinon `raison_d_ecriture(statut, faits)` **de 82-3b réemployée, non réécrite** (DRY ; `FaitsEcriture` avec
     `porte_une_ligne_de_compte_de_tva` vrai) dont **seuls** `ReceivedMode` → `RECEIVED_MODE` et `NetRateVatLine` →
     `NET_RATE_VAT_LINE` sont retenus : `VatLineToPair` et `EntryPartlyCoded` ne retiennent ici rien (ils décrivent
     l'écriture vue du recodage ; l'appariement est ce qui les lève). Mêmes valeurs JSON que 82-3b. Test : écriture
     partiellement codée ou à ligne de TVA sans code → pas de raison d'écriture.
  3. **Compte différé** : une `T` sur `VatPayableDeferred` / `VatRecoverableDeferred` → `DEFERRED_VAT_ACCOUNT`.
  4. **Ensembles de bases** `S` (code `C`, lignes, groupe) :
     - l'écriture porte **au moins une ligne codée** → les **groupes existants** dont au moins une ligne est `base`, aucune
       n'est `tax` / `tax_deferred`, de code `C` ; les lignes sans code n'y entrent pas (partage de 82-3b,
       `ENTRY_PARTLY_CODED`) ;
     - l'écriture n'en porte **aucune** → les lignes hors comptes de TVA dont `proposition` = `Some(C)`, **un ensemble par
       code** ; groupe attribué par `attribuer_groupes` de 82-3b (même règle que la saisie et 82-3b), seulement pour les
       ensembles appariés ; son `Err(DepassementGroupes)` est inatteignable (au plus `MAX_LINES_PER_ENTRY` = 500 lignes
       pour 999 numéros) et se traite comme au pas 5 de l'AC-4 de 82-3b : `DbError::Invariant` dans le dépôt, erreur du
       lot ou de la page, sans code public *(validation P3)* ;
     - dans les deux cas, `C` a une `rate_category` (sinon pas de TVA : l'ensemble est ignoré).
  5. **Concordance** de `T` (montant signé `t` = débit − crédit, `t ≠ 0`) et de `S` (`b` = Σ (débit − crédit) de ses lignes) :
     genre de `C` compatible (`Sale` ↔ `VatPayable`, `Purchase` ↔ `VatRecoverable` ; tout autre genre, dont `Acquisition`
     et `Correction`, n'apparie rien) ; **même signe** de `t` et `b` ; taux de la catégorie de `C` à la date connu ;
     `| |t| − tva_attendue(b, taux, pct) | ≤ tolerance_tva(lignes de S)`, `pct` = `deductible_pct` de `C` si `T` est sur
     `VatRecoverable`, `None` sinon.
  6. **Certitude (bijection)** : `T` s'apparie à `S` si `S` est le **seul** ensemble qui concorde avec `T` **et** si `T` est
     la **seule** ligne de TVA de l'écriture qui concorde avec `S`. Sinon `T` est à rattacher, raison **dans cet ordre** :
     `AMBIGUOUS` (plusieurs ensembles concordent avec `T`, ou l'ensemble qui concorde concorde aussi avec une autre `T`) ;
     `RATE_MISSING` (aucun ensemble ne concorde et un ensemble compatible a été écarté faute de taux à la date) ;
     `SEVERAL_CODES` (aucun ensemble seul ne concorde, mais la **somme** des attendus d'**au moins deux** ensembles
     compatibles — genre compatible, même signe que `t`, taux connu : tous ceux-là, non un choix parmi eux — concorde
     avec `t`, tolérance sur toutes leurs lignes : une ligne de TVA pour deux codes, que la conception sépare — « deux
     codes en ont deux » — et que seule une correction des montants scinderait, hors du geste) ; `NO_BASE` (aucun ensemble
     de genre compatible) ; `NO_MATCH` (sinon).
  7. **Paire** : `code_id` = `C` ; `groupe` = celui de `S` (existant) ou attribué ; `bases` = les lignes de `S` ;
     `bases_a_coder` = celles de `S` sans `vat` (ensemble proposé ; vide pour un groupe existant).
- **Jamais deviné** (`CLAUDE.md` § *Un appariement propose*) : aucun code autre que celui posé ou proposé par
  `proposer_code` n'est essayé ; une base déjà codée garde son code ; une ligne de TVA déjà codée n'est jamais touchée.
- `RaisonARattacher` et sa représentation JSON (`RECEIVED_MODE`, `NET_RATE_VAT_LINE`, `NOT_ASSESSED`,
  `DEFERRED_VAT_ACCOUNT`, `AMBIGUOUS`, `RATE_MISSING`, `SEVERAL_CODES`, `NO_BASE`, `NO_MATCH`) : **une** énumération lue
  par la liste et par l'application ; les trois premières valeurs sont les chaînes de `RaisonSansProposition` de 82-3b.
- **Tests (table de cas)** : achat simple (une charge, impôt préalable exact) ; vente à un centime ; deux bases au même code
  (tolérance 0,02) ; deux codes, deux lignes de TVA (deux paires) ; deux codes au même taux et **deux** TVA égales
  (`AMBIGUOUS` pour les deux) ; une TVA pour deux codes (`SEVERAL_CODES`) ; TVA à deux centimes (`NO_MATCH`) ; sens
  contraire (`NO_MATCH`) ; genre incompatible (vente sur `VatRecoverable` : `NO_BASE`) ; aucune base (TVA à l'importation :
  `NO_BASE`) ; code `deductible_pct` 50 (part déductible concorde ; TVA entière ne concorde pas) ; base au code exonéré
  (ignorée) ; écriture partiellement codée (groupe existant apparié, ligne sans code ignorée) ; groupe existant déjà muni
  d'une `tax` (ignoré) ; écriture sans code (ensemble proposé, `bases_a_coder`, groupe de `attribuer_groupes`) ; base
  proposée et part non déductible sans code sur le même compte (`NO_MATCH`) ; taux absent (`RATE_MISSING`) ; année en
  reçu, TDFN, taux forfaitaire, non assujettie (raison d'écriture) ; compte différé ; taux 7,7 pour une écriture de 2023
  et 8,1 pour 2024 ; contre-passation (même proposition, sens inversés) ; avoir au débit d'un compte de produit et de la
  TVA due (code de vente, même signe : paire) ; TVA saisie en deux lignes pour un ensemble (`NO_MATCH` pour les deux) ;
  impôt sur les acquisitions (TVA due sans base : `NO_BASE` ; impôt préalable sur une charge au code d'achat proposé :
  paire) ; facture fournisseur à un taux et trois charges (tolérance 0,03, paire) et à deux codes pour une seule ligne
  d'impôt préalable (`SEVERAL_CODES`). **Test de parité** : pour chaque paire proposée
  d'une table de cas, `controler_lignes` sur l'écriture appariée ne rend **aucun** `VAT_AMOUNT_DEVIATION` sur la ligne de TVA
  appariée.

**AC-2 — La lecture : `GET /api/v1/vat-recoding/pairings`.** Rôles, clés et garde de dates de `GET
/api/v1/vat-recoding/lines` (82-3b, AC-2 : Administrateur et Comptable, clés `read` de ces rôles admises, Consultation →
`403`). Paramètres `from`, `to` (exigés, bornes incluses, `dates_recues::date`, `crates/kesh-api/src/dates_recues.rs`),
`cursor`, `limit` (1-200, défaut 50) — mêmes refus `400`, **lus comme ceux de 82-3b** (P3 de sa fiche : champs
`NaiveDate` d'une structure de requête `Deserialize` portant `#[serde(deserialize_with = "crate::dates_recues::date")]`,
lue par `routes::vat::requete`, `crates/kesh-api/src/routes/vat.rs:53`, plage 1000-9999 comprise — non une analyse à la
main ni un appel direct à `borner`) ; **borne basse** `firstAssessedYear` de 82-3b (même fonction, **même réponse**
*(validation P3, alignée sur la P3 de 82-3b, C-82-3b-18)* : `from` antérieur au 1er janvier de cette année → `400
VAT_RECODING_BEFORE_FIRST_YEAR`, `details: { "firstAssessedYear": n }`, message `error-vat-recoding-before-first-year`, par
`DbError::VatRecodingRefused(BeforeFirstYear { year: Some(n) })` et le bras d'`AppError::into_response` de 82-3b — non un
`400 VALIDATION_ERROR` ; aucune année réglée → `200` vide). Pas de `accountIds` (C-82-4a-5).

- **Réponse** *(validation P3 : l'enveloppe n'était pas écrite, et 82-4b l'attend)* — celle de 82-3b, `totals` près :

```json
{
  "firstAssessedYear": 2024,
  "totals": { "vatLinesToPair": 312 },
  "entries": [ { "entryId": 812, "…": "projection de 82-3b", "pairing": { "…": "ci-dessous" }, "check": { "warnings": [] } } ],
  "nextCursor": null
}
```

  Sans année réglée : `firstAssessedYear: null`, `totals.vatLinesToPair: 0`, `entries: []`, `nextCursor: null`.

- **Écritures listées** : celles de la société, datées dans `[from, to]`, qui portent **au moins une ligne sans code sur un
  compte de TVA** (quatre rôles, `is_vat_account`), triées par (`entry_date`, `id`), paginées par le curseur de 82-3b et
  bornées comme ses pages (`MAX_RECODING_PAGE_LINES` = 5000 lignes par page, la page s'arrêtant avant l'écriture qui la
  dépasserait, la première toujours rendue ; constante partagée, non recopiée) ;
  `totals.vatLinesToPair` = `COUNT` de ces lignes sur le filtre entier. Plan des requêtes relevé à l'`EXPLAIN` au
  développement (base synthétique de quelques dizaines de milliers de lignes, risque 11), écrit au Dev Agent Record.
- **Par écriture** : la **projection de 82-3b** (identité, `version`, paire contre-passée et numéros, `vatAttributes`,
  `fxRevaluation`, toutes les `lines[]` avec `vat`) **réemployée**, non recopiée (C-82-4a-2), sans `candidate` ni
  `proposal` de 82-3b ; s'y ajoute :

```json
"pairing": {
  "reason": null,
  "pairs": [ { "taxLineId": 2303, "vatCodeId": 14, "group": 1,
               "baseLineIds": [2301], "newBaseLineIds": [2301] } ],
  "toAttach": [ { "lineId": 2305, "reason": "AMBIGUOUS" } ]
},
"check": { "warnings": [] }
```

  `reason` = la raison d'écriture (toutes les lignes de TVA sont alors dans `toAttach` avec elle) ; `pairs` et `toAttach`
  de `apparier` (AC-1), `proposition` de chaque ligne calculée par `proposer_code` comme 82-3b (défaut du compte,
  équivalences, statut à la date ; réglages, codes, équivalences et défauts lus **une fois** par page) ; taux par
  catégorie à la date **mémorisés** par couple dans la page (`find_for_category_at_date`) ; rôle et type des comptes de
  toutes les lignes de la page (le `role_compte` de l'AC-1 et l'entrée des contrôles à blanc) lus **en une requête, sans
  verrou** (`lire_roles_types_in_tx` avec `Lecture::Conseil`, la lecture de 82-3b réemployée).
- **Aperçu** (patron de 82-3b, AC-3, réemployé) : verdict `VatAttributes` des gels par `screen_freeze_facts_many` ; pour une
  écriture **non refusée** qui porte au moins une paire, **contrôle à blanc** de l'écriture après pose de **toutes** ses
  paires (bases à coder en `base`, lignes de TVA en `tax`, groupes) par `controler_lignes` → `check.refusal` (code de 81-4b,
  rang) ou `check.warnings`. Aucune écriture, aucun audit ; la page se lit dans **une** transaction de lecture.
  *(Validation P3)* Une écriture **sans paire**, ou refusée par les gels, ou de réévaluation, ne passe par aucun contrôle
  à blanc : `check` = `{ "warnings": [] }` (rien n'y serait posé ; ses avertissements actuels ne sont pas ceux d'un
  appariement). Test.
  **Avertissements du groupe sans ligne `tax`** (81-4b, AC-5, C-4b-v1-4 : méthode effective, code imposable, attendu non
  nul → `VAT_AMOUNT_DEVIATION`, `found` `"0.00"`) : la ligne de TVA étant posée dans le groupe, **aucune** paire
  proposée n'en rend un (le test de parité l'établit) ; en revanche `check.warnings` rend **tous** les avertissements de
  81-4b pour l'écriture après pose, donc aussi celui d'un **groupe existant resté sans ligne `tax`** (ambigu, non
  concordant : il préexistait, il n'est ni filtré ni attribué à la paire) — conseil, comme 82-3b (C-82-4a-13). Test.
- **Tests e2e** (`crates/kesh-api/tests/vat_pairing_e2e.rs`) : filtre et pagination ; écriture sans ligne de TVA absente ;
  ligne de TVA déjà codée absente ; écriture d'achat sans code (paire proposée, `newBaseLineIds`) ; écriture dont la base a
  été codée par le geste (groupe existant repris, `newBaseLineIds` vide) ; facture validée à un taux (paire) et à deux taux
  sur un même compte de produit (`toAttach`) ; facture fournisseur validée à un taux (paire) et à deux taux (`SEVERAL_CODES`
  ou `NO_MATCH`) ; chaque raison d'écriture (année en reçu, TDFN, non assujettie, **année non réglée** entre deux années réglées : `NOT_ASSESSED`, puis appariable une fois l'année réglée) ; compte
  différé ; `AMBIGUOUS` ; borne basse ; société sans année ; gels (exercice clos → `refused`, verrou → `needsAcknowledgement`)
  ; refus à blanc ; paire contre-passée nommée ; multi-société (aucune écriture ni ligne d'une autre société) ; Consultation
  → `403`.

**AC-3 — Ce que la lecture ne fait pas.** Elle ne propose **aucun** `vat_base_amount` (TVA à l'importation, acquisitions :
la base déclarée se saisit par le geste de 82-2, à la main), ne scinde aucune ligne, ne touche aucune ligne de TVA déjà
codée, ne lit aucune ligne de document. Écrit à `docs/api-external.md`.

**AC-4 — L'application : `POST /api/v1/vat-recoding/pairings/apply`.** Mêmes rôles que l'AC-2 ; clés d'API d'un
Administrateur ou d'un Comptable de portée **`read-write` seulement** — une clé `read`, admise à la lecture, est refusée en
`403` par la garde de portée (`crates/kesh-api/src/middleware/auth.rs:145`, méthode mutante), comme au `POST …/apply` de
82-3b *(validation P3 : « mêmes clés que l'AC-2 » contredisait le test `403` ci-dessous)*. Corps :

```json
{
  "entries": [
    { "entryId": 812, "version": 2,
      "pairs": [ { "taxLineId": 2303, "vatCodeId": 14, "baseLineIds": [2301] } ] }
  ],
  "acknowledgeClosedPeriods": false
}
```

- Le client **confirme** des paires telles que la lecture les a proposées (code et bases) ; il n'envoie ni rôle ni groupe :
  le serveur les **recalcule**. Refus de forme avant toute lecture, `400 VALIDATION_ERROR` : `entries` absent ou vide ;
  plus de `MAX_RECODING_ENTRIES` écritures ou plus de `MAX_RECODING_LINES` lignes **citées** au total (chaque `taxLineId`
  et chaque élément de `baseLineIds` : le seul compte décidable avant toute lecture — les bases déjà codées d'un groupe
  existant, citées mais non posées, y entrent, ce qui ne fait que resserrer la borne) — **mêmes constantes** que 82-3b ;
  `entryId` en double dans le lot ; une même ligne citée deux fois dans le lot (comme `taxLineId`, comme base, ou l'une
  et l'autre) ; écriture sans paire ; paire sans base ; champ absent ou non entier.
- **Traitement** : la **boucle de lot de 82-3b** (C-82-4a-2) — une transaction, sentinelle une fois, écritures par
  `entryId` croissant, `SAVEPOINT sp_<entryId>` — avec, par écriture, une fonction de dépôt
  `vat_recoding::apply_pairing_in_tx` :
  1. écriture et lignes `FOR UPDATE` (la lecture verrouillée de 82-2a / 82-3b, réemployée) ; absente ou d'une autre société
     → `NOT_FOUND` ; `version` différente → `OPTIMISTIC_LOCK_CONFLICT` (même variante `DbError` que celle de `apply_in_tx` ;
     jugée **ici, avant le recalcul**, à la différence de 82-3b qui la laisse à `apply_in_tx` : sans elle, une écriture
     modifiée depuis l'aperçu rendrait `VAT_PAIRING_NO_LONGER_MATCHES` au lieu du conflit de version, qui dit mieux la
     cause) ; date avant la borne → `VAT_RECODING_BEFORE_FIRST_YEAR` (la variante de 82-3b), et, comme au pas 2 de 82-3b
     *(validation P3)*, société **sans** année assujettie réglée → chaque écriture refusée de même, `BeforeFirstYear {
     year: None }`, `details.firstAssessedYear: null` ;
  2. **recalcul** : `apparier` sur l'état verrouillé (statut, codes, équivalences, défauts, taux relus dans la
     transaction) ; chaque paire confirmée doit figurer **à l'identique** (même `taxLineId`, même `vatCodeId`, même
     ensemble de bases) dans `paires`, sinon l'élément est refusé `VAT_PAIRING_NO_LONGER_MATCHES` (`details.taxLineId` =
     la première paire confirmée, par `taxLineId` croissant, qui n'y figure pas) — un défaut de compte, un code, un taux
     ou un réglage changés depuis l'aperçu ne posent jamais un lien que Kesh ne proposerait plus (patron
     `RECONCILIATION_RULE_NO_LONGER_MATCHES`, `crates/kesh-api/src/routes/reconciliation.rs:4643`). **Lectures du
     recalcul sans verrou** : réglages (lus une fois sous la sentinelle, comme 82-3b), codes, équivalences et taux par des
     lectures ordinaires ; défauts, rôles et types des comptes par `lire_roles_types_in_tx` avec `Lecture::Conseil` (et
     la lecture des défauts, ordinaire) — **jamais** une lecture partagée avant les exercices que `apply_in_tx` verrouille,
     qui romprait l'ordre des verrous de 82-2a (écriture, exercices, comptes ; même raison qu'au pas 3 de 82-3b). Un
     changement concurrent d'un compte n'a pas d'effet de gel : les contrôles de 81-4b, dans `apply_in_tx`, rejugent
     sous verrou. **Transport du refus** : une variante de plus de `RefusRecodage` (82-3b, AC-4), `PairingNoLongerMatches
     { tax_line_id }`, portée par `DbError::VatRecodingRefused`, avec ses bras de `DbError::error_code` et
     d'`AppError::into_response` (statut `409` au tableau du § 10, jamais rendu par la route, qui répond `200`) ; classée
     **refus d'élément** par `refus_d_element` sans retouche — elle y range `VatRecodingRefused(_)` en bloc (82-3b, AC-4,
     validation P3) ; ce sont les bras exhaustifs d'`error_code` et d'`into_response` que le compilateur impose
     *(validation P3 : la fiche l'attribuait à `refus_d_element`)* ; ajoutée à l'ensemble clos
     des `errorCode` d'un élément refusé de 82-3b (doc-comment de `refus_d_element`, § 10), que le test de 82-3b relie à
     `refus_d_element` ; `details` par la fonction de détails partagée (`{ "taxLineId": n }`) ;
  3. `line_attributes::apply_in_tx(tx, &ctx, &[EntryAttributesChange { entry_id, version, description: None, lines }])`
     — **une** écriture par appel ; `lines` = pour chaque paire confirmée, chaque ligne de `bases_a_coder` →
     `Change::Set(LineVat { code_id, role: Base, group, base_amount: None })`, la ligne de TVA →
     `Change::Set(LineVat { code_id, role: Tax, group, base_amount: None })`, `project_id: Change::Unchanged` : gels,
     accusé, contrôles de 81-4b, `UPDATE` en place, audit, tout y est jugé ; son refus devient l'élément refusé.
  Une ligne citée (`taxLineId`, `baseLineIds`) qui n'appartient pas à l'écriture verrouillée ne figure dans aucune paire
  recalculée : `VAT_PAIRING_NO_LONGER_MATCHES`, rien d'écrit, aucune fuite (la ligne d'une autre société n'est jamais
  lue hors de l'écriture verrouillée de la société ; test multi-société).
  **Où vit chaque pièce** (C-82-3b-17) : `apply_pairing_in_tx` et la variante `RefusRecodage::PairingNoLongerMatches`
  dans `kesh-db` (`repositories/vat_recoding.rs`, boucle `appliquer_lot` de 82-3b) ; `FailedRecoding`, sa fonction de
  détails, le bras d'`into_response` et la route dans `kesh-api`.
  Une paire **non confirmée** d'une écriture n'est pas posée (sélection partielle admise) ; ses lignes restent sans code
  et **ne sont plus proposées** ensuite : l'écriture, codée en partie, n'offre plus que ses groupes existants (AC-1,
  pas 4) — ne pas cocher une paire vaut la rejeter, et elle se rattache alors à la main (C-82-4a-9). Les groupes de la
  sélection sont attribués par `attribuer_groupes` sur les **seuls** ensembles confirmés : ils peuvent différer de ceux de
  l'aperçu, et la réponse rend ceux posés.
- **Accusé**, **erreurs globales**, **interblocage** (`retry_app_on_deadlock`, `crates/kesh-api/src/retry.rs:40`), **1305 →
  `500`**, **réponse** `{ accepted, failed }` (`accepted[]` : `entryId`, `version`, `pairs[{ taxLineId, vatCodeId,
  group, baseLineIds }]`, `warnings` omis quand vides ; `failed[]` : `FailedRecoding { entry_id, error_code, details }`) :
  **ceux de 82-3b (AC-4), à l'identique** — mêmes fonctions, mêmes formes.
- **Audit** : celui du geste, une entrée `journal_entry.line_attributes_changed` par écriture appariée ; aucune action
  neuve (C-82-4a-7).
- **Tests e2e** : lot de trois écritures dont la deuxième dans un exercice clos (deux appariées : codes, rôles, groupes,
  `version` + 1, audit ; la deuxième dans `failed`, intacte) ; société sans année réglée (`failed`
  `VAT_RECODING_BEFORE_FIRST_YEAR`, `details.firstAssessedYear: null`) ; paire confirmée devenue fausse (défaut du compte changé
  entre la lecture et l'envoi → `VAT_PAIRING_NO_LONGER_MATCHES`, `details.taxLineId`, rien d'écrit) ; taux modifié → idem ;
  version périmée → `OPTIMISTIC_LOCK_CONFLICT` (et non `VAT_PAIRING_NO_LONGER_MATCHES`, même quand la modification change
  la proposition) ; sélection partielle (une paire sur deux ; relue ensuite, l'écriture n'offre plus la seconde) ; borne
  de 1000 lignes **citées** (bases d'un groupe existant comprises) → `400` ; test de dépôt : `refus_d_element` classe
  `PairingNoLongerMatches` en refus d'élément ; le recalcul ne prend aucun verrou partagé sur `accounts` (test, ou revue
  nommée au prompt) ; groupe existant (seule la TVA est posée) ; facture validée appariée (montants,
  lettrage, identifiants de ligne inchangés) ; paire contre-passée dans le même lot ; période verrouillée (Administrateur
  en session sans accusé → `LINE_ATTRIBUTES_CLOSED_PERIOD`, avec accusé → appariée ; Comptable et Administrateur par clé
  → `…_ADMIN_ONLY`) ; gel complet → `ACCOUNT_FROZEN` ; gel des montants → appariée ; refus de forme et bornes → `400` ;
  Consultation → `403` ; clé de portée `read` → `403 API_KEY_READ_ONLY` (`POST` seulement) ; multi-société (`failed` `NOT_FOUND`, aucune fuite) ; **rien d'écrit** pour un
  élément refusé (version, `updated_at`, lignes, audit).

**AC-5 — Inventaires, registres, documentation.**
- **Inventaire clos des écrivains** (`crates/kesh-api/tests/journal_frozen_inventory.rs`, Epic 88) : aucun `UPDATE` de
  `journal_entry_lines` ni de `journal_entries` écrit par la story ; elle appelle `apply_in_tx`. L'inventaire par appelant (d) de
  82-2a (AC-10) ne liste que `apply_in_tx` comme appelant de la fonction d'écriture : **rien n'y change** (la story ne
  l'appelle pas, elle appelle `apply_in_tx`) ; le décompte de ses sites (`sites.len()`) ne bouge pas (T0 le vérifie). Test de dépôt : gel complet → `failed` `ACCOUNT_FROZEN`,
  rien d'écrit.
- **Registre des routes** (`crates/kesh-api/tests/audit_route_registry.rs`) : `("post", "vat_recoding::apply_pairings",
  Traced, Rejouee)` (nom à confirmer, patron de la ligne de 82-3b). Le registre ne porte que les routes **mutantes**
  (`LIB_ROUTES`, « Les routes mutantes de `crates/kesh-api/src/lib.rs` », `:495-498`) : la lecture n'y entre pas.
  *(Validation P3)* Volet (c) du registre, comme 82-3b (AC-5) : `retry_app_on_deadlock` figure dans le **corps du
  handler**, non dans une fonction auxiliaire ; preuve dynamique : un test de `rejeu_interblocage_e2e.rs` (interblocage
  provoqué sur la deuxième écriture du lot : lot entier rejoué, aucun `500`, rien dans `failed` pour lui).
- **Garde de 81-5a sur la § 10 de `docs/api-external.md`** *(validation P3, C-82-4a-14)* : si elle est au code à T0
  (fiche 81-5a, ~:398-418 : un test Vitest exige l'égalité exacte entre les codes `VAT_*` du tableau de la § 10 et
  `vat-refusals.ts` ∪ `AUTRES_CODES_VAT`), la ligne de `VAT_PAIRING_NO_LONGER_MATCHES` que cette story ajoute au tableau
  la ferait rougir au gate de la story (T5 lance `test:unit`) : la story **classe le code dans `AUTRES_CODES_VAT`**
  elle-même (ce n'est pas un refus de ligne du formulaire ; une ligne du test, forme relue à T0), au lieu de l'attendre
  de 82-4b. Garde absente : rien à faire, écrit au Change Log.
- **`dates_recues_garde.rs`** : **aucune** entrée `EXCEPTIONS` (une entrée sans cible la fait rougir) — `from` et `to`
  sont des champs `NaiveDate` d'une structure `Deserialize` portant `dates_recues::date`, que la garde voit et accepte
  (patron de 82-3b, AC-5, P3) ; deux tests dans `dates_bornes_e2e.rs` (date hors 1000-9999 → `400` nommant le
  paramètre). `admin_pat_denied_e2e.rs` : aucune entrée (routes du Comptable).
- **Pattern 5** (`docs/MULTI-TENANT-SCOPING-PATTERNS.md`, table « Where This Applies ») : la ligne de 82-3b couvre la séquence ;
  la route s'y nomme.
- **`docs/api-external.md`** : section « Apparier les lignes de TVA — `GET /api/v1/vat-recoding/pairings`,
  `POST /api/v1/vat-recoding/pairings/apply` », sous celle du recodage de 82-3b : la règle (bases candidates, concordance
  = l'avertissement de 81-4b, part déductible, bijection), les raisons « à rattacher » et ce qu'elles demandent (en TDFN,
  correction par `PUT` d'une écriture saisie à la main, refusé pour l'écriture d'une pièce ou une contre-passation ;
  base déclarée par le geste ; TVA-7 pour le reçu ; `SEVERAL_CODES` des factures fournisseur à plusieurs taux : le geste
  à la main ; `NOT_ASSESSED` aussi pour une année non réglée, que son réglage rend appariable), le recalcul à l'application, la sélection partielle et son effet (les paires non confirmées ne sont plus
  proposées), ce que la route ne fait pas (AC-3) ; tableau des codes d'erreur (§ 10) : `VAT_PAIRING_NO_LONGER_MATCHES`
  (`409`, par élément, `details.taxLineId`), et l'ensemble clos des codes d'un élément refusé de 82-3b, complété ;
  paragraphe « Interblocages » : la route s'ajoute aux routes rejouées.
- **Manuel, captures, E2E Playwright** : aucun contrôle visible dans cette story — ils sont à 82-4b.
- **Serveur MCP** : inchangé (lecture seule, aucun outil d'écriture ; C-82-2-12).

**AC-6 — i18n serveur.** `error-vat-pairing-no-longer-matches` dans les quatre catalogues
(`crates/kesh-i18n/locales/*/messages.ftl`), bloc propre à la story ; gardes de parité, G9 (`textes_coherents.rs`) et
variables (`i18n-entrees-a-variables.test.ts`) vertes. Le message sert le bras d'`AppError::into_response` de la variante
(§ 10) ; dans `failed[]`, seul le code et `details` sortent, jamais un message (C-82-3b-14). Les raisons « à rattacher »
et le code se traduisent à l'écran (82-4b).

## Tasks / Subtasks

- [x] **T0 — Relire au code les dépendances avant de commencer** (aucune ligne de code avant) : 82-2a fusionnée
  (`apply_in_tx`, `Ctx`, `EntryAttributesChange`, `Change`, contrat par appel, inventaire de son écrivain) ; 82-3b
  fusionnée (module `vat_recoding.rs` des deux crates, `attribuer_groupes`, `premiere_annee_assujettie_reglee`, projection
  des écritures, `screen_freeze_facts_many`, contrôles à blanc, boucle de lot, `refus_d_element`, `RefusRecodage` et
  `DbError::VatRecodingRefused`, ensemble clos des codes d'élément, `FailedRecoding`, détails partagés, bornes
  `MAX_RECODING_*`, curseur, `lire_roles_types_in_tx` et son paramètre `Lecture`, `VAT_LINE_TO_PAIR`) — et vérifier qu'elles sont **réemployables** telles quelles (sinon les rendre génériques dans cette story,
  sans changer le comportement de 82-3b, ses tests verts sans retouche ; écart au Change Log) ; 81-4a et 81-4b fusionnées
  (`LineVat`, `is_vat_account`, `proposer_code`, `controler_lignes`, `CodeLu`, le calcul de l'avertissement de l'AC-5 et
  s'il existe déjà comme fonction) ; Epic 88 fusionné ; 81-3, 81-2a, 81-1a ; la garde de 81-5a sur la § 10 de
  `docs/api-external.md` et sa liste `AUTRES_CODES_VAT`, présente ou non (AC-5, C-82-4a-14). Écarts au Change Log, ligne lue citée. Si 82-2a,
  82-3b ou l'Epic 88 manquent : **attendre**.
- [x] **T1 — Règle pure** (AC-1) : `tva_attendue`, `tolerance_tva` et la réécriture de l'avertissement de 81-4b sur elles
  (tests 81-4b verts sans retouche) ; `apparier`, `RaisonARattacher` ; table de cas et test de parité, rouges d'abord.
- [x] **T2 — Lecture** (AC-2, AC-3) : requête des écritures à apparier, `COUNT`, curseur, projection réemployée,
  propositions, aperçu ; tests e2e.
- [x] **T3 — Application** (AC-4) : `apply_pairing_in_tx` dans la boucle de 82-3b, recalcul (lectures sans verrou),
  variante `RefusRecodage::PairingNoLongerMatches` (bras d'`error_code`, d'`into_response`, de `refus_d_element`, ensemble
  clos des codes) ; tests e2e (dont « rien d'écrit » par refus).
- [x] **T4 — Registres, i18n, documentation** (AC-5, AC-6), volet (c) et test de rejeu, et le classement du code neuf à
  `AUTRES_CODES_VAT` si la garde de 81-5a est au code (C-82-4a-14).
- [x] **T5 — Gates** : par story, nextest (gate complet : dépôts de `kesh-db` touchés, ciblage interdit en boucle), frontend
  `lint-i18n-ownership` et `test:unit` (catalogue touché) ; `gate-ci` et E2E complet à la fin de l'epic. Base de gate remise
  à zéro avant tout gate complet. Propagation après chaque correctif : greper `pairing`, `VAT_PAIRING_`, `tva_attendue`,
  `tolerance_tva`, les noms des raisons, et les valeurs `0.01`, `200`, `1000` dans les fichiers de la story, la fiche, les
  quatre catalogues et `docs/api-external.md`.

## Dev Notes

### L'existant, lu au code

- **Taux et arrondi** : `line_vat_amount` `crates/kesh-core/src/accounting/vat.rs:40` ; `find_for_category_at_date`
  `crates/kesh-db/src/repositories/vat_rates.rs:226`.
- **Réglages** : `load_for_company` `crates/kesh-db/src/repositories/vat_settings.rs:31` ; `statut_a_la_date`
  `crates/kesh-core/src/accounting/vat_settings.rs:469` ; `VatConsideration::Received` `:100` ; `VatMethod::NetTaxRate`
  `crates/kesh-core/src/accounting/vat_codes.rs:101`.
- **Codes** : `VatCodeKind` `crates/kesh-core/src/accounting/vat_codes.rs:31` (`Acquisition`, `Correction` : `:37`, `:41`) ;
  `deductible_pct` `:217`.
- **Rôles de compte** : `AccountRole` de kesh-core `crates/kesh-core/src/chart_of_accounts/mod.rs` (`VatRecoverable` `:59`) ;
  rôles différés et `is_vat_account` sur la branche de 81-4a (`crates/kesh-db/src/entities/account.rs:158`).
- **Factures** : écriture de validation `crates/kesh-db/src/repositories/invoices.rs:1964-2040` (`ht_by_account`,
  `vat_by_rate`, TVA due par taux, somme des TVA arrondies par ligne) ; factures fournisseur
  `crates/kesh-db/src/repositories/supplier_invoices.rs:146` (`generate_purchase_journal_lines` : une charge par ligne,
  une seule ligne d'impôt préalable agrégée, `:175-186`), TVA par ligne arrondie puis sommée
  (`purchase_invoice_totals`, `crates/kesh-core/src/accounting/purchase.rs:96`).
- **Garde d'écriture du `PUT`** : `crates/kesh-db/src/repositories/journal_entries.rs:1981-1983` (écriture d'une pièce ou
  contre-passation refusée en `409`) — d'où l'absence de recours par `PUT` pour les écritures de pièces.
- **Patron « ne correspond plus »** : `RECONCILIATION_RULE_NO_LONGER_MATCHES` `crates/kesh-api/src/routes/reconciliation.rs:4643`.
- **Sentinelle et rejeu** : `lock_company_sentinel_in_tx` `crates/kesh-db/src/repositories/project_reassignment.rs:93` ;
  `retry_app_on_deadlock` `crates/kesh-api/src/retry.rs:40` ; `dates_recues::date` `crates/kesh-api/src/dates_recues.rs:43`
  (désérialiseur, plage contrôlée par `dans_la_plage`, `:34` — *validation P3* : la fiche disait `borner`, `:55`, appelée
  par `date`, ce qu'elle n'est pas ; `borner` est l'outil des handlers de la classe B, que cette story n'emploie pas).
- **Epic 88** (`epic/tva-8-gels`, `816e77980`) : `edit_permission` `crates/kesh-core/src/accounting/freezes.rs:406`,
  `gels_from_facts` `:488`, `Gesture::VatAttributes` `:164` ; `screen_freeze_facts`
  `crates/kesh-db/src/repositories/journal_entries.rs:1926`.

### Pièges

- **Ne rien juger deux fois** : gels = `edit_permission` ; contrôles = 81-4b ; écriture = `apply_in_tx` ; page, aperçu et
  lot = 82-3b ; attendu = `tva_attendue` (une fonction, deux appelants : l'avertissement et l'appariement).
- **Ne jamais compléter une bijection par un choix** : deux candidats égaux ne se départagent ni par l'ordre des lignes, ni
  par le compte, ni par le libellé (`AMBIGUOUS`). Un test le fixe.
- **Recalcul à l'application** : la `version` ne protège que l'écriture ; les défauts de compte, codes, équivalences, taux
  et réglages vivent ailleurs. D'où le recalcul et `VAT_PAIRING_NO_LONGER_MATCHES`.
- **Partiellement codée** : n'y proposer aucun code de base (partage de 82-3b, `ENTRY_PARTLY_CODED`) — une ligne sans code
  peut être la part non déductible d'une scission.
- **N+1 requêtes** : réglages, codes, équivalences, défauts une fois ; taux mémorisés ; faits de gel en lot.
- **Signe** : `line_vat_amount` reçoit une base positive ; la comparaison des signes se fait avant, sur `t` et `b`.

### Fichiers communs

- `crates/kesh-core/src/accounting/vat_lines.rs` (81-4a / 81-4b, propriétaire l'Epic 81) : deux fonctions extraites, le
  contrôle de 81-4b réécrit sur elles — à dire au responsable de l'Epic 81 s'il y travaille encore (Q-82-4a-2).
- `crates/kesh-core/src/accounting/vat_recoding.rs`, `crates/kesh-db/src/repositories/vat_recoding.rs` (82-3b) : fonctions
  ajoutées ; la boucle et la projection réemployées, rendues génériques si besoin.
- Registres, catalogues, `docs/api-external.md` : un bloc par story, compteurs recomptés après la fusion.

### References

- Conception § 0, § 1.3, § 1.4, § 1.5, § 3.1, § 7.2, § 7.3, § 8 point 3, § 11, § 12 TVA-2.4.
- Fiches : mère 82-4 ; 82-2a (AC-4 à AC-9, C-82-2-18, C-82-2-19) ; 82-2 (Q-82-2-3) ; 82-3b (AC-1 à AC-5) ; 81-4a (AC-1 à
  AC-5) ; 81-4b (AC-2, AC-4, AC-5) ; 88-2 (AC-4 à AC-6).
- `CLAUDE.md` § *Un appariement automatique propose, il ne crée jamais*, § *Pattern batch*, § *Migration breaking policy*
  (aucune migration).

## Notes de version

*Ajout, sans migration.* **Apparier les lignes de TVA des écritures existantes** : dans les écritures d'une période qui
portent la TVA sur un compte de TVA sans code, Kesh propose de lier chaque ligne de TVA à sa base — code, rôle et groupe —
quand le montant le prouve (la TVA vaut base × taux à un centime près par ligne de base, part déductible comprise, d'une
seule façon possible), et laisse « à rattacher », avec la raison, ce qu'il ne peut pas décider seul. Vous confirmez par
lots ; Kesh recalcule au moment d'appliquer, chaque écriture est tracée à l'audit, et les montants ne changent pas. Une
paire que vous ne confirmez pas n'est plus proposée ensuite : elle se rattache à la main. Une facture fournisseur à
plusieurs taux n'a qu'une ligne d'impôt préalable : elle reste « à rattacher ». API :
`GET /api/v1/vat-recoding/pairings`, `POST /api/v1/vat-recoding/pairings/apply` (mêmes bornes et même forme
`{ accepted, failed }` que le recodage, clés `read-write`), code neuf `VAT_PAIRING_NO_LONGER_MATCHES` par élément.

## Choix autonomes et questions produit

### Choix

- **C-82-4a-1** — **Concordance = la règle de l'avertissement de 81-4b**, y compris la part déductible et la tolérance par
  ligne de base. Contexte : « à un centime près par ligne » (conception § 8) et l'avertissement (§ 1.3) disent la même
  chose. Alternative : une tolérance propre (p. ex. par ligne de document pour les factures) — un lien proposé ferait
  alors naître un avertissement. Réversible : une seule fonction.
- **C-82-4a-2** — **Réemploi de la mécanique de 82-3b** (projection d'écriture, faits de gel en lot, contrôles à blanc,
  boucle de lot, `FailedRecoding`, bornes, curseur) ; si 82-3b les a écrites en ligne dans ses handlers, T0 les extrait
  en fonctions communes sans changer son comportement. Alternative : recopier — refusé (DRY).
- **C-82-4a-3** — **Extraction** de `tva_attendue` et `tolerance_tva` dans `vat_lines.rs`, l'avertissement de 81-4b réécrit
  sur elles (patron de C-82-2-15). Alternative : recopier le calcul — refusé (deux règles qui divergeraient).
- **C-82-4a-4** — **Bijection stricte** ; aucune paire sur une ambiguïté, même si l'une des lectures « paraît » meilleure.
  Conforme à `CLAUDE.md` § *Un appariement propose*. Alternative : proposer le candidat le plus proche — écartée (faux
  rattachement muet).
- **C-82-4a-5** — **Pas de filtre de comptes** : les lignes à apparier sont celles des comptes de TVA, peu nombreux ; le
  filtre est la période. Réversible : un `accountIds` s'ajouterait sans rupture.
- **C-82-4a-6** — **TDFN, taux forfaitaire, non assujetti, reçu, comptes différés : rien n'est proposé**, la raison le dit ;
  aucune écriture de correction n'est proposée (elle changerait des montants : hors du geste ; la correction d'une écriture
  TDFN tenue en effective est un `PUT` quand elle est saisie à la main — refusé pour l'écriture d'une pièce ou une
  contre-passation, garde d'écriture du `PUT` ; la base déclarée d'une TVA sans base, et la TVA d'une écriture de pièce
  qui ne concorde pas, un geste à la main, qui accepte l'avertissement). Réversible.
- **C-82-4a-7** — Aucune action d'audit neuve (entrée du geste par écriture), comme C-82-3b-7.
- **C-82-4a-8** — **Le serveur recalcule et compare** à l'application (`VAT_PAIRING_NO_LONGER_MATCHES`) au lieu de poser ce
  que le client envoie : le lien posé est toujours un lien que Kesh propose à l'instant de l'écrire. Alternative : poser
  les attributs reçus (le geste unitaire de 82-2 le permet déjà, à la main).
- **C-82-4a-9** — **Sélection partielle par paire** admise dans une écriture : une paire confirmée se pose, les autres
  restent sans code — et ne sont plus proposées (l'écriture, codée en partie, n'offre plus que ses groupes existants ;
  ne pas cocher une paire vaut la rejeter). *(Validation P1 : la conséquence n'était pas écrite.)* Alternative : une
  écriture confirmée entière ou pas du tout (l'écran de 82-4b sélectionnerait par écriture) — écartée : une paire jugée
  fausse doit pouvoir être laissée sans bloquer les autres de l'écriture. Réversible.
- **C-82-4a-10** *(validation P1)* — **La borne du lot compte les lignes citées** (`taxLineId` et `baseLineIds`), non les
  lignes posées : le refus de forme se juge avant toute lecture, et le serveur ne sait pas encore quelles bases sont déjà
  codées. Alternative : compter après lecture — le refus deviendrait un refus d'élément ou une erreur tardive, contraire
  à la forme des bornes de 82-3b. L'écran (82-4b) compte de même.
- **C-82-4a-11** *(validation P1)* — **`version` jugée avant le recalcul**, à la différence de 82-3b (qui la laisse à
  `apply_in_tx`) : une écriture modifiée depuis l'aperçu rend `OPTIMISTIC_LOCK_CONFLICT`, non
  `VAT_PAIRING_NO_LONGER_MATCHES`. Même variante `DbError`, aucune règle neuve. Réversible.
- **C-82-4a-12** *(validation P1)* — **Lectures du recalcul sans verrou** (`Lecture::Conseil`), comme le pas 3 de 82-3b :
  l'ordre des verrous de 82-2a (écriture, exercices, comptes) reste celui du geste ; `apply_in_tx` rejuge sous verrou.
- **C-82-4a-13** *(validation P2)* — **L'aperçu rend tous les avertissements de 81-4b**, y compris celui d'un groupe
  existant resté sans ligne `tax` ; aucun n'est filtré par paire. Alternative : ne rendre que ceux des groupes posés —
  écartée (une seconde règle de tri, et l'écriture reste telle quelle). Réversible.
- **C-82-4a-14** *(validation P3)* — **Le code neuf se classe à `AUTRES_CODES_VAT` dans cette story**, non dans 82-4b :
  la garde de 81-5a exige l'égalité exacte entre le tableau de la § 10 et ses deux listes, si bien que la story qui ajoute
  la ligne au tableau doit classer le code, ou son propre gate rougit. Contexte : 82-4b (son AC, ~:144) le classait.
  Coût : une ligne d'un test du paquet `frontend` (cinq modules, à la borne, pas au-delà). Alternatives : ajouter la ligne
  du § 10 dans 82-4b (la documentation de l'API quitterait la story de la route) ; laisser le gate de 82-4a rouge
  jusqu'à 82-4b (contraire à la règle du gate par story). Réversible. *(Validation P4)* Décision C-82-0-8 de
  l'orchestrateur (aucune fusion ne laisse la garde rouge) ; les quatre `VAT_RECODING_*` de 82-3b sont classés par
  **82-3b** elle-même (sa fiche, C-82-3b-19), non par 82-3c comme écrit en P3 : T0 relit qu'ils figurent à
  `AUTRES_CODES_VAT` avant d'ajouter la ligne de cette story, et, s'ils manquent (écart de 82-3b), les y classe dans la
  même ligne de test, écart au Change Log. 82-4b (son AC, ~:144) classe encore le code : sa fiche est à aligner (il
  vérifie seulement le classement), signalé à l'orchestrateur.

### Questions produit

- **Q-82-4a-1** *(pour 82-3b, à porter par l'orchestrateur)* — 82-3b peut-elle écrire **réemployables** dès son
  développement sa projection d'écriture (`entries[]`), son aperçu (faits de gel en lot, contrôles à blanc) et sa boucle
  de lot (fonction générique sur l'élément, p. ex. `apply_batch_in_tx(tx, ctx, elements, |tx, element| …)`) ? Proposé :
  oui, écrit à sa fiche ; sinon 82-4a les extrait (C-82-4a-2). **Réponse** *(validation P1)* : oui — 82-3b l'écrit à sa
  validation P2 (AC-1, dernier point ; C-82-3b-16), et ajoute `VAT_LINE_TO_PAIR` (C-82-3b-15).
- **Q-82-4a-2** *(pour l'Epic 81)* — 81-4b peut-elle livrer elle-même l'attendu de son avertissement en fonctions pures
  (`tva_attendue`, `tolerance_tva`) ? Proposé : oui si sa fiche s'amende avant son développement ; sinon 82-4a l'extrait.
- **Q-82-4a-3** — **Factures de nombreuses lignes** : la TVA d'une facture est la somme des TVA arrondies par ligne de
  document, et peut s'écarter de plus d'un centime de base × taux sur l'unique ligne de produit de l'écriture ; ces
  écritures restent « à rattacher », et l'avertissement de 81-4b les signalerait de même. Proposé : s'en tenir là pour
  TVA-2 ; TVA-5 (documents codés) pose le code depuis les lignes de document, et pourra apparier ces écritures depuis
  elles. Le `PUT` d'une écriture de facture étant refusé (garde d'écriture), le seul recours dans TVA-2 est le geste
  « attributs de ligne » à la main, qui pose la TVA sur un groupe en acceptant l'avertissement (C-82-4a-6).
- **Q-82-4a-4** — **Une TVA pour deux codes** (`SEVERAL_CODES`), **facture à deux taux sur un même compte de produit** et
  **facture fournisseur à plusieurs taux ou codes** (une seule ligne d'impôt préalable) : seule une correction des
  montants scinderait la ligne. Pour une écriture saisie à la main, c'est un `PUT` ; pour l'écriture d'une pièce, le `PUT`
  est refusé *(validation P1 : la fiche le promettait)* — le recours est le geste à la main (la TVA posée sur un groupe,
  l'avertissement accepté ; le chiffre 400 ou 405 compte la ligne de TVA entière), puis TVA-5 depuis les lignes de
  document. Proposé : la raison le dit, aucune aide de plus dans cette story.
- **Q-82-4a-5** *(validation P1)* — **Lignes sans TVA d'une écriture appariée** (vente exonérée sur un autre compte,
  ensemble ambigu) : après la pose, plus aucune proposition (Contexte). Proposé : codage à la main par 82-3c (code choisi,
  admis par 82-3b) ; une extension possible serait que l'application pose aussi, sur confirmation, les codes proposés
  sans catégorie de taux d'une écriture sans code — écartée ici (elle ajouterait un objet au contrat).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 82 (bmad-dev-story, mode non interactif), 2026-12-06.

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/epic-82/e824a/` : `cible1.log` à `cible3.log` (gates ciblés),
`clippy1.log`, `explain.log` (et ses scripts `explain-donnees.sql`, `explain-requetes.sql`, `explain.sh`),
`final.log` (nextest complète), `final/front-*.log`, `e2e-final/e2e.log`.

### Completion Notes List

- **Branche** reprise d'`epic/82-saisie-recodage` à `12544a0b1` (82-2b comprise) **avant** la première ligne de code
  (avance rapide), puis inchangée jusqu'aux gates finaux (relu avant eux : `epic/82-saisie-recodage` toujours à
  `12544a0b1`).
- **T0** (lignes relues, à `12544a0b1`) : 82-2a fusionnée — `line_attributes::apply_in_tx`
  (`crates/kesh-db/src/repositories/line_attributes.rs:464`), `lock_full_in_tx` (`:362`, `pub(crate)`),
  `lire_roles_types_in_tx` et `Lecture` (`:326`), `lignes_a_coder` (`:295`) ; 82-3b fusionnée — `appliquer_lot`,
  `GesteDeLot`, `refus_d_element` (`repositories/vat_recoding.rs:813`, `VatRecodingRefused(_)` rangé en bloc),
  `lire_page` (`:364`) et `projeter` (`:467`) — **la projection n'était pas réemployable telle quelle** (elle calcule
  les candidates du recodage dans la même boucle) : extraite (C-82-4a-18), comportement et tests de 82-3b inchangés ;
  `attribuer_groupes` et `raison_d_ecriture` (`kesh-core/src/accounting/vat_recoding.rs:70`, `:178`) ; 81-4a/81-4b —
  `tva_attendue` **existait déjà** (`kesh-core/src/accounting/vat_lines.rs:734`) : réemployée, seule `tolerance_tva`
  extraite (C-82-4a-21) ; `AccountRole::is_vat_account` existe côté kesh-core (`chart_of_accounts/mod.rs:190`) et
  porte **six** rôles depuis 81-1c (TVA étrangère) : C-82-4a-15 ; garde de 81-5a **présente**
  (`frontend/src/lib/features/journal-entries/vat-refusals.test.ts:13`), les quatre `VAT_RECODING_*` déjà classés
  par 82-3b (`:24-28`) : `VAT_PAIRING_NO_LONGER_MATCHES` y est classé (C-82-4a-14) ; Epic 88 fusionné
  (`freezes::edit_permission`, `screen_freeze_facts_many`) ; dates de 82-3b lues par `dates_recues::date_opt`
  (`routes/vat_recoding.rs`, `RecodingLinesQuery`), non `date` : C-82-4a-16.
- **T1** : table de cas (31 tests, `vat_recoding_appariement_tests.rs`) et test de parité écrits **d'abord**, constatés
  **rouges** (`apparier` court-circuité : 4 échecs au premier arrêt de nextest), puis la règle ; `kesh-core` 717/717
  verts, les tests de 81-4b (`vat_lines`) sans retouche après la réécriture de l'avertissement sur `tolerance_tva`.
- **T2, T3** : ⚠️ **écart à la consigne « tests d'abord »** — pour la lecture et l'application, les tests de dépôt et
  e2e ont été écrits **dans la même passe** que le code de dépôt et de route, non constatés rouges avant lui ; ils
  ont rougi au premier gate ciblé pour des défauts du montage (un doublon de produit, des compteurs), non pour le
  code. Lecture : `lire_page_appariement` (sélection commune sur `comptes_de_tva`, projection commune,
  `apparier`, contrôles à blanc après pose de toutes les paires) ; application : `apply_pairing_in_tx` (verrou,
  `version` d'abord, borne, `recalculer_appariement` sans verrou sur les comptes, paires confirmées à l'identique,
  groupes des seules paires confirmées, `apply_in_tx`), `RefusRecodage::PairingNoLongerMatches` (bras de
  `RefusRecodage::code`, de `vat_recoding_db_refusal` — `409`, `details.taxLineId`, message i18n).
- **EXPLAIN** (AC-2, risque 11) : serveur de la place 1 (MariaDB 10.11.19), base jetable `kesh_e824a_explain`, jeu
  dérivé de celui de 82-3b — deux sociétés, **30 000 écritures, 90 000 lignes**, une ligne sur un compte de TVA due par
  écriture, sans code une fois sur trois. `comptes_de_tva` : parcours de `accounts` par la clé primaire (10 lignes,
  la table des comptes). `COUNT` (2024) : `je` en `range` sur `idx_journal_entries_company_date` (1352 lues), `jel`
  en `ref` sur `idx_jel_entry` (3 par écriture). Page : même accès, semi-jointure sur `idx_jel_entry`, sous-requête
  du nombre de lignes sur `uq_jel_entry_order` (`Using index`) ; 601 écritures lues pour 201 rendues ; avec curseur,
  `range` `key_len` 19, 677 estimées. **Même plan que 82-3b** : aucun parcours de table, rien à indexer.
- **Captures, manuel utilisateur, E2E Playwright** : aucun contrôle visible (AC-5 ; écran à 82-4b).
- **Gates réellement exécutés** (serveur de la place 1, `kesh-mariadb-dev2`) :
  - en cours : `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert
    (`clippy1.log`, sur l'arbre de `3b302bd0b` ; non rejoué à `524ea8570`, qui ne change qu'une constante et un
    commentaire d'un test, compilé par la nextest complète) ; `kesh-core` 717/717 ; gates ciblés
    `cible1` (272 tests : 266 verts, 6 rouges — compteurs du registre, exemption AC10, doublon de produit du
    montage), `cible2` (67 : 66, 1 rouge — total du registre), `cible3` (39/39), `cible4` (`dates_recues_garde`,
    10/10) ; Vitest ciblé `vat-refusals.test.ts` 4/4 ;
  - **nextest complète** à `3b302bd0b` (`final.log`) : 8150 exécutés, **8149 verts, 1 rouge**
    (`dates_recues_garde::l_inventaire_n_est_pas_vide` : compteur `COMPTE_CHAMPS`, 86 → 88), corrigé par `524ea8570` ;
  - **nextest complète au dernier commit de code `524ea8570`** (`final2.log`, base remise à zéro par `nextest.sh`) :
    **8150 exécutés, 8150 verts** (1 instable, `mcp_transport_e2e::abandon_au_delai_le_permis_reste_pris`, vert au
    second essai, hors périmètre), 21 ignorés ;
  - **gate frontend** (`front.sh 4a final`, lancé à `3b302bd0b` ; `524ea8570` ne touche qu'un test Rust) : `check`
    0 erreur (31 avertissements préexistants), `lint-i18n-ownership` vert, `test:unit` **7660/7660** (427 fichiers),
    `build` vert ;
  - **E2E partiel** : aucune spec touchée ni neuve (aucun contrôle visible) ; joués en sanité à `524ea8570`,
    `smoke.spec.ts` et `journal-entry-line-attributes.spec.ts` (le geste réemployé) : **3/3 verts**.
- **Écart de procédure** : un remplacement des `use` de `kesh-core/src/accounting/vat_recoding.rs` a été fait par un
  court script au lieu de l'outil d'édition (interdit des consignes) ; le résultat est relu et couvert par les gates,
  aucune autre édition de source par script. `cargo fmt` a reformaté les fichiers de la story.

### File List

- `crates/kesh-core/src/accounting/vat_recoding.rs` — `RaisonARattacher`, `LigneEcriture`, `EntreeAppariement`,
  `Paire`, `Appariement`, `apparier`, `grouper_paires`.
- `crates/kesh-core/src/accounting/vat_recoding_appariement_tests.rs` (neuf) — table de cas, parité.
- `crates/kesh-core/src/accounting/vat_lines.rs` — `tolerance_tva`, l'avertissement réécrit sur elle.
- `crates/kesh-db/src/errors.rs` — `RefusRecodage::PairingNoLongerMatches`.
- `crates/kesh-db/src/repositories/vat_recoding.rs` — `selectionner`, `ContextePage`, `lire_contexte`,
  `entree_du_compte`, `taux_de_codes`, `poser_role`, `comptes_de_tva`, `FiltreAppariement`, `EcritureAppariee`,
  `PageAppariement`, `lire_page_appariement`, `PaireConfirmee`, `ElementAppariement`, `recalculer_appariement`,
  `apply_pairing_in_tx`, trois tests de dépôt.
- `crates/kesh-api/src/routes/vat_recoding.rs` — `EnteteEcritureResponse`, `LigneEcritureResponse` (aplaties dans le
  recodage), `list_pairings`, `apply_pairings`, formes JSON.
- `crates/kesh-api/src/lib.rs` — deux routes.
- `crates/kesh-api/src/errors.rs` — bras de `PairingNoLongerMatches`.
- `crates/kesh-api/tests/vat_pairing_e2e.rs` (neuf) — 25 tests.
- `crates/kesh-api/tests/audit_route_registry.rs` — ligne de la route, compteurs (183 routes, 174 tracées, 36
  rejouées, 187 avec les routes de test).
- `crates/kesh-api/tests/dates_bornes_e2e.rs` — deux tests (`from`, `to`).
- `crates/kesh-api/tests/services_motif.rs` — exemption de la seconde transaction `READ COMMITTED` du fichier.
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` — `error-vat-pairing-no-longer-matches`.
- `frontend/src/lib/features/journal-entries/vat-refusals.test.ts` — `VAT_PAIRING_NO_LONGER_MATCHES` dans
  `AUTRES_CODES_VAT`.
- `docs/api-external.md` — section « Apparier les lignes de TVA », ligne du tableau des routes, § 10, interblocages.
- `docs/MULTI-TENANT-SCOPING-PATTERNS.md` — Pattern 5, ligne de la route.
- `docs/manual/fr/chapitres/administration/securite.tex` — « 174 des 183 routes », « 174 + 4 + 5 = 183 ».
- `_bmad-output/implementation-artifacts/epic-82-choix-autonomes.md` — C-82-4a-15 à C-82-4a-21.
- `_bmad-output/implementation-artifacts/sprint-status.yaml`, cette fiche.

## Change Log

- 2026-12-05 — Fiche créée (agent de fiche, mode non interactif), fille de 82-4 : six AC, quatre modules (pas de découpage
  de plus), dépendances 82-2a et 82-3b (fiches), 81-4a (en revue), 81-4b (fiche), 81-3, 81-2a, 81-1a (fusionnées), 88-2
  (done sur sa branche, non fusionnée). Choix C-82-4a-1 à C-82-4a-9, questions Q-82-4a-1 à Q-82-4a-4. Statut `drafted`,
  validation à lancer.
- 2026-12-05 — **Validation P1** (revue adversariale, passe complète, contexte frais ; rapport `82-4a-validate-p1.md`) :
  **0 CRITICAL, 0 HIGH, 5 MEDIUM, 9 LOW** avant remédiation, tous d'origine (première passe, aucun recyclage).
  MEDIUM : (M1) transport de `VAT_PAIRING_NO_LONGER_MATCHES` non défini (aucune variante `DbError`, absent de
  `refus_d_element` à `match` exhaustif et de l'ensemble clos des codes d'élément de 82-3b) → variante
  `RefusRecodage::PairingNoLongerMatches { tax_line_id }` de `DbError::VatRecodingRefused`, `409` au § 10, classée refus
  d'élément, test ; (M2) borne du lot en « lignes posées » indécidable avant toute lecture (le client envoie
  `baseLineIds`, non les bases à coder) → lignes **citées** (C-82-4a-10) ; (M3) recours par `PUT` promis pour des
  écritures de pièces, que la garde d'écriture du `PUT` refuse (`journal_entries.rs:1981-1983`), et factures fournisseur
  (une seule ligne d'impôt préalable agrégée, `supplier_invoices.rs:146`, `:175-186`) non traitées → Contexte, C-82-4a-6,
  Q-82-4a-3, Q-82-4a-4, `docs/api-external.md`, tests ; (M4) mode de lecture du recalcul non dit, alors qu'une lecture
  partagée des comptes avant `apply_in_tx` romprait l'ordre des verrous de 82-2a → lectures sans verrou
  (`Lecture::Conseil`, C-82-4a-12) ; (M5) la lecture inscrite au registre des routes, qui ne porte que les routes
  mutantes (`audit_route_registry.rs:495-498`) → retirée. LOW remédiés : conséquence de la sélection partielle (C-82-4a-9) ;
  borne de page `MAX_RECODING_PAGE_LINES` ; cas non écrits (TVA en deux lignes, acquisitions, avoir, vente au comptant
  d'une année en reçu, lignes sans TVA restées sans proposition, Q-82-4a-5) et tests ; définition des ensembles
  « compatibles » de `SEVERAL_CODES` ; `version` jugée avant le recalcul, justifiée (C-82-4a-11) ; manuel et captures
  renvoyés à 82-4b ; doublon de ligne citée précisé ; états des dépendances et réponse à Q-82-4a-1 (C-82-3b-15,
  C-82-3b-16) ; rôle du message i18n. Mère mise à jour (états, réponse à Q-82-4-1). Statut `drafted` (passe P2 à lancer).
  À signaler hors de cette fiche : 82-4b compte les lignes du lot par `newBaseLineIds` (AC-4) et sa phrase de remède de
  `SEVERAL_CODES` et `NET_RATE_VAT_LINE` promet une correction de l'écriture que le `PUT` refuse pour une pièce ; 82-3b
  doit accueillir la variante `PairingNoLongerMatches` dans `RefusRecodage` (ou 82-4a l'ajoute à T0).
- 2026-12-05 — **Validation P2** (revue adversariale, contexte frais ; rapport `82-4a-validate-p2.md`) : **0 CRITICAL,
  0 HIGH, 3 MEDIUM, 3 LOW** avant remédiation. Les remédiations de la P1 relues au code (citations vérifiées au
  `sed`/`grep` : `vat.rs:40`, `journal_entries.rs:1981-1983`, `supplier_invoices.rs:146`, `:175-186`,
  `reconciliation.rs:4643`, `audit_route_registry.rs:495-498`, `is_vat_account` de 81-4a) : justes ; aucun MEDIUM n'en
  vient (les trois viennent de l'évolution de 82-3b après la P1, ou d'un oubli d'origine). MEDIUM : (M1) lecture des dates
  décrite autrement que 82-3b après sa P3 (structure `Deserialize` + `dates_recues::date` + `routes::vat::requete`,
  aucune entrée de `dates_recues_garde.rs`) → alignée ; (M2) raisons d'écriture réécrites au lieu de réemployer
  `raison_d_ecriture` de 82-3b (DRY ; `VAT_LINE_TO_PAIR` et `ENTRY_PARTLY_CODED` non retenus ici) → AC-1 pas 2 ;
  (M3) avertissement `VAT_AMOUNT_DEVIATION` (`found` 0.00) du groupe sans ligne `tax` non traité dans l'aperçu →
  C-82-4a-13, test. LOW : lignes citées étrangères à l'écriture (`NO_LONGER_MATCHES`, aucune fuite) ; place de chaque
  pièce (C-82-3b-17) ; inventaire des écrivains (d) de 82-2a précisé. Pas de signal de splitting (quatre modules, pas de
  recyclage). Statut `drafted` (passe P3 à lancer).
- 2026-12-05 — **Validation P3** (revue adversariale, passe complète, contexte frais ; rapport `82-4a-validate-p3.md`) :
  **0 CRITICAL, 0 HIGH, 1 MEDIUM, 11 LOW** avant remédiation. Remédiations de la P2 relues au code (lecture des dates :
  `dates_recues::date` `:43`, `routes::vat::requete` `vat.rs:53` ; réemploi de `raison_d_ecriture` contre l'AC-1 de 82-3b ;
  C-82-4a-13 contre l'AC-5 de 81-4b ; ligne citée étrangère ; place des pièces contre C-82-3b-17 ; inventaire (d) et
  `sites.len()` contre l'AC-10 de 82-2a) : justes, sauf une citation des Dev Notes (`borner` « appelée par `date` », L3) ;
  le MEDIUM n'en vient pas (oubli d'origine, révélé par la ligne de la § 10). MEDIUM : (M1) la garde Vitest de 81-5a
  (égalité exacte entre les codes `VAT_*` de la § 10 et `vat-refusals.ts` ∪ `AUTRES_CODES_VAT`) rougissait au gate de la
  story dès la ligne de `VAT_PAIRING_NO_LONGER_MATCHES`, le classement étant promis à 82-4b → classé ici (AC-5, T0, T4,
  C-82-4a-14 ; dépendance 81-5a non exigée ; modules : cinq au plus). LOW remédiés : (L1) « mêmes clés que l'AC-2 » au
  `POST` contredisait le `403` d'une clé `read` ; (L2) borne basse nommée `400 VAT_RECODING_BEFORE_FIRST_YEAR` (82-3b P3,
  C-82-3b-18) et société sans année à l'application (`year: None`), test ; (L3) citation `dates_recues` corrigée
  (`date` `:43` par `dans_la_plage` `:34`) ; (L4) le `match` exhaustif imposé par `error_code` et `into_response`, non par
  `refus_d_element`, qui range `VatRecodingRefused(_)` en bloc ; (L5) volet (c) du registre et test de
  `rejeu_interblocage_e2e.rs` ; (L6) `check` d'une écriture sans paire ou refusée ; (L7) états des dépendances (82-2a
  P6, 82-3b P3), ici et dans la mère, et phrase « se corrige par `PUT` » de la mère alignée sur la fille ; (L8) enveloppe
  de la réponse de lecture ; (L9) le montant jamais recalculé (art. 28 al. 1 LTVA, conception § 1.3), écrit au Contexte ;
  (L10) `NOT_ASSESSED` d'une année non réglée (`AnneeNonReglee`, `vat_settings.rs:488`) ; (L11) dépassement de
  `attribuer_groupes` traité comme 82-3b. Droit (axe 4) : aucune erreur — la règle ne fait que proposer un lien quand la
  TVA comptabilisée concorde, sans toucher au montant facturé. Pas de signal de splitting (cinq modules au plus, aucun
  recyclage). Signalé hors de cette fiche : 82-4b ne classe plus le code (C-82-4a-14) ; 82-3b ajoute quatre codes à la § 10
  que 82-3c classe, même rougeur au gate de 82-3b. Statut `drafted` (passe P4 à lancer).
- 2026-12-05 — **Validation P4** (revue adversariale, passe ciblée sur le seul commit de la P3, contexte frais ; rapport
  `82-4a-validate-p4.md`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW** avant remédiation. Remédiations de la P3 relues au code
  et dans la fiche 81-5a (garde de la § 10, ~:398-418, lue sur son worktree) : justes — `auth.rs:145` (`ApiKeyReadOnly`
  sur méthode mutante), `dates_recues.rs:34` et `:43`, `vat.rs:53`, `vat_settings.rs:479` et `:488`, `retry.rs:40`,
  `rejeu_interblocage_e2e.rs` ; enveloppe de la lecture comparée à celle de 82-3b (mêmes clés, `totals` près) ;
  `BeforeFirstYear { year: None }` et `Some(n)` alignés sur 82-3b P3 ; un seul MEDIUM de la P3 (garde de 81-5a) : sa
  remédiation tient (classement par 82-4a, cinquième module, décision C-82-0-8), aucun recyclage. LOW remédiés : (L1)
  C-82-4a-14 disait les quatre `VAT_RECODING_*` classés par 82-3c : 82-3b les classe elle-même (sa validation P4,
  C-82-3b-19) — T0 le relit ; décision C-82-0-8 citée ; (L2) états des dépendances (82-2a `ready-for-dev` P8, 82-3b P4),
  ici et dans la mère (82-3c P4) ; (L3) « clé `read-only` » → portée `read`, `403 API_KEY_READ_ONLY` ; (L4) test de l'année
  non réglée (`AnneeNonReglee`) entre deux années réglées. Signalé hors de cette fiche : 82-4b (~:144) classe encore
  `VAT_PAIRING_NO_LONGER_MATCHES` à `AUTRES_CODES_VAT`, alors que 82-4a le fait (à aligner : il vérifie seulement). Pas de
  signal de splitting (cinq modules au plus, aucun recyclage). Statut `ready-for-dev`.
- 2026-12-06 — **Développement** (agent de développement, bmad-dev-story, mode non interactif), sur
  `story/82-4a-appariement-tva-serveur`, branche de l'epic reprise à `12544a0b1` (82-2b comprise) avant tout code.
  T0 (lignes lues au Dev Agent Record) : 82-2a, 82-3b, 81-4a, 81-4b, Epic 88 fusionnés ; **écarts** — `tva_attendue`
  déjà livrée par 81-4b (réemployée, `tolerance_tva` seule extraite, C-82-4a-21) ; la projection de 82-3b non
  réemployable telle quelle, extraite sans changement de comportement (C-82-4a-18) ; six rôles de compte de TVA depuis
  81-1c (C-82-4a-15) ; dates de 82-3b par `date_opt` (C-82-4a-16) ; garde de 81-5a présente, les `VAT_RECODING_*` déjà
  classés, le code neuf classé ici (C-82-4a-14). Livré : règle pure `apparier` (31 tests, parité), lecture
  `GET /vat-recoding/pairings`, lot `POST /vat-recoding/pairings/apply` (recalcul sous verrou,
  `VAT_PAIRING_NO_LONGER_MATCHES`), 3 tests de dépôt, 25 tests e2e, 2 tests de dates, registres et compteurs recomptés
  (183 routes, 174 tracées, 36 rejouées, 187 ; `COMPTE_CHAMPS` 88 ; AC10), i18n quatre locales, `docs/api-external.md`,
  Pattern 5, `securite.tex` ; `EXPLAIN` relevé (même plan que 82-3b). Aucune migration. Écart de méthode : tests de
  T2-T3 écrits dans la passe du code, non constatés rouges avant lui (Dev Agent Record). Gates au dernier commit de
  code `524ea8570` : nextest complète 8150/8150, frontend vert (7660/7660), E2E de sanité 3/3. Choix C-82-4a-15 à
  C-82-4a-21 au registre. Statut `review`.
- 2026-12-07 — **Revue de code P1** (passe complète, modèle A, contexte frais ; rapport `82-4a-review-p1.md`) :
  **0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW**. Prémisses relues au code avant tout correctif. Corrigés en un lot :
  (M1) la juridiction (C-82-4a-15) sans test — prémisse vraie (toute la table en `Juridiction::CH`) ; trois tests
  neufs dans `vat_recoding_appariement_tests.rs` (codes de vente et d'achat à 50 % d'une juridiction étrangère d'essai,
  comptes `ForeignVatPayable`/`ForeignVatRecoverable`) : paire étrangère, juridiction croisée `NO_BASE` dans les quatre
  sens, part déductible sur l'impôt préalable étranger (paire à la part, `NO_MATCH` à la TVA entière) ; deux cas
  étrangers ajoutés au test de parité. Rougeur constatée par mutation, puis retirée : juridiction ignorée dans
  `genre_compatible` → 4 tests rouges ; `ForeignVatRecoverable` retiré du côté de l'impôt préalable → 2 rouges.
  (L1) `cote_impot_prealable` retirée : `est_cote_impot_prealable` de `vat_lines.rs` passe `pub(crate)` et sert seule
  (parité sur un classement unique ; le rôle différé de plus est écarté au pas 3). (L2) `apparier_une_fois` et
  `appliquer_une_fois` fondues en une tentative générique `lot_une_fois` (sur `E` avec `GesteRecodage: GesteDeLot<E>`,
  identifiant et forme acceptée en paramètres) ; la seconde exemption identique de `services_motif.rs` (`EXCEPTIONS_V1`)
  retirée, la garde comparant à l'égalité ; le premier pas d'`apply_entry_in_tx` et d'`apply_pairing_in_tx` extrait
  en `ecriture_du_lot_in_tx` (verrou, `NotFound`, `version` facultative jugée avant les réglages pour l'appariement
  seul — ordre inchangé —, réglages relus, borne, statut à la date). (L4) `docs/api-external.md`, ligne `NO_BASE` :
  ajoute l'écriture codée en partie dont la base est restée sans code. (L5) doc-comment de `lire_page_appariement` :
  `selectionner`. Questions produit : (L3) `RATE_MISSING` quand un autre ensemble concorde → Q-82-4a-6 au registre,
  proposition suivie (la lettre de l'AC-1), limite écrite sous C-82-4a-20. Sans suite : (L6) constat des écarts de
  procédure, aucun test muet. Rejeté : aucun. Renvoyé en issue : aucun. Symptômes grepés (`cote_impot_prealable`,
  `appliquer_une_fois`/`apparier_une_fois`, exemption « seconde occurrence », `NO_BASE`, `[`lire_page`]`) : aucune autre
  copie. Gates : `cargo fmt --check` vert ; `cargo clippy --workspace --all-targets -D warnings` vert ; nextest ciblée
  kesh-core (appariement, `vat_lines`) 96/96 ; **nextest complète** (place 1, base remise à zéro) **8153/8153**, 21
  ignorés. Frontend et E2E non relancés (aucun fichier du frontend ni de l'écran touché).
- 2026-12-07 — **Revue de code P2** (passe complète braquée sur `b21269381`, modèle B). Décompte : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 1 LOW**. (L1) aucun test n'épingle l'ordre « `version` avant la borne basse » de l'appariement
  (`version_perimee_avant_le_recalcul` ne teste que « avant le recalcul ») : **limite assumée**, ajoutée à C-82-4a-11
  ci-dessous — l'ordre entre ces deux refus n'a d'effet que sur le code d'erreur rendu, jamais sur les livres.
  Remédiation hors code de production (cette entrée). **Boucle de revue close** : P1 0/0/1/6 → P2 0/0/0/1. Gates du
  dernier commit de code (`b21269381`) : nextest complète 8153/8153, clippy workspace vert. Statut : **`done`**.
  *Complément à C-82-4a-11 (2026-12-07)* : l'ordre « `version` avant la borne basse » n'est épinglé par aucun test ;
  le permuter changerait le seul code rendu pour une écriture à la fois périmée et antérieure à la borne.
