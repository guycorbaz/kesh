# Story 87-3a : Transition convenu ↔ reçu et concordance des comptes différés — côté serveur

Status: done

Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7, story 7.3 de la conception ; l'écran est 87-3b).
Aucune issue. **Aucune migration.** Dépend de 87-2a et 87-2b (module du transfert, reste différé d'une pièce lu au
grand livre), de 87-1a (compte différé, C-0-3), de l'Epic 83 (formulaire 83-1, concordance 83-3a), de l'Epic 84 (gels,
dépôt) ; laisse un point d'entrée nommé, sans numéro d'epic, pour les transitions de **méthode** (art. 79, 81 et
107 OTVA), qui vont à un petit epic dédié après les Epics 86 et 87 (fichier d'epic, « Hors epic », 2026-12-17).
**Lève `ConsiderationNotServed` pour la méthode effective seulement** (C-0-10) : le formulaire, le XML et le dépôt
servent désormais une année en contre-prestations reçues en méthode effective (volet F) ; la TDFN en reçu reste
refusée.

## Story

En tant que **comptable d'une société qui change de mode de décompte d'une année à la suivante**,
je veux **que Kesh calcule, sur les créances et les dettes ouvertes, les corrections de l'art. 106 OTVA, me les
propose, et les écrive une seule fois quand je les confirme ; que la concordance de la TVA rapproche le solde des
comptes différés des pièces ouvertes ; et que le formulaire, le XML et le dépôt servent une année en contre-prestations
reçues**,
afin que **la TVA des pièces ouvertes au changement ne soit ni imposée deux fois ni perdue, et que tout écart du
différé se voie ligne à ligne**.

## Contexte

### Ce que dit la source (recopié ; la fiche fait foi)

- Conception § 2.2 : « Convenu ↔ reçu : une période au moins ; autorisation de l'AFC pour le reçu — avertit sans date
  d'autorisation ; **propose les corrections de transition** (§ 2.3) » ; tout changement prend effet au 1er janvier ;
  « reçu et TDFN combinés — admis » (art. 82 OTVA).
- Conception § 2.3 : « Convenu → reçu, ou reçu → convenu : sur les créances et dettes ouvertes au 31 décembre, le
  transfert entre comptes différés et comptes de TVA » (art. 106 OTVA ; art. 107 OTVA en TDFN) ; principe 6 : « les
  transitions de méthode sont des propositions, que l'utilisateur confirme ».
- Droit (`droit-tva.md` § 2, paraphrase de l'art. 106 OTVA) : « du reçu au convenu : la période suivante **impose les
  créances ouvertes** et **déduit l'impôt préalable des dettes ouvertes** ; du convenu au reçu : la période suivante
  en fait **l'inverse** ; en TDFN, l'art. 107 OTVA s'applique ».
- Conception § 3.2 : la concordance liste, « en reçu, le solde des comptes différés rapproché des créances et dettes
  ouvertes ».
- Registre : **C-0-7** (écriture datée du 1er janvier de la première année du nouveau mode ; proposée une fois par
  année ; confirmée, elle se rattache à l'année, `vat_transition.posted`, et ne se repropose plus, `409
  VAT_TRANSITION_ALREADY_POSTED` ; annulation par contre-passation ordinaire ; la fiche dit comment l'écriture est
  retrouvée sans colonne neuve), **C-0-6** (mode lu à la date de la pièce ; la transition règle les pièces ouvertes),
  C-0-3 (compte différé), **C-0-10** (le formulaire, la concordance, le XML `formOfReporting = 2` et le dépôt servent
  le reçu : **cette story lève `ConsiderationNotServed`**, une fois la validation différée (87-1a) et les transferts
  (87-2a, 87-2b) en place ; elle restreint aussi `TRANSITION_ENTRIES_NOT_PROPOSED`, AC-14).

### Le sens exact de chaque correction (établi ici, C-3a-1)

Soit `N` la première année du nouveau mode, `N − 1` la dernière de l'ancien. La correction est écrite **par pièce**,
datée du **1.1.N**, sur l'état des pièces **au moment de la confirmation** (C-3a-3).

| Changement | Ventes (créances ouvertes) | Achats (dettes ouvertes) | Suite de la pièce |
|---|---|---|---|
| **convenu → reçu** | La TVA de la part encore due, déjà déclarée à la facturation en convenu, est **retirée** de la TVA due et portée au compte différé : `D TVA due` (`tax`, code, base déclarée) / `C compte différé` (`tax_deferred`, même code, base déclarée) ; code sans impôt : `D compte de produit` (`base`) / `C même compte` (`base_deferred`). Au formulaire de la première période de `N` : diminution (235 et 3xx réduits, règle existante d'une base au débit). | L'impôt préalable de la dette ouverte, déjà déduit, est **repris** et porté au différé : `D compte différé` (`tax_deferred`) / `C impôt préalable` (`tax`, base déclarée) — 400/405 réduits. | La pièce a désormais un **reste différé** (les lignes de transition) : son règlement en `N` transfère la TVA (87-2a, 87-2b), qui est alors déclarée **une seconde fois, après avoir été retirée une fois** : déclarée une seule fois au total, au paiement. |
| **reçu → convenu** | La TVA encore différée de la créance ouverte est **imposée** : transfert du reste entier, `D compte différé` (`tax_deferred`) / `C TVA due` (`tax`, base déclarée) — la forme exacte d'un transfert de 87-2a ; reclassement `base_deferred → base` pour un code sans impôt. Formulaire de la première période de `N` : 200 et 3xx. | L'impôt préalable différé de la dette ouverte est **déduit** : `D impôt préalable` (`tax`) / `C compte différé` (`tax_deferred`). | Le reste différé de la pièce tombe à zéro : son règlement en `N` n'écrit **aucun** transfert (87-2a, AC-7, par le grand livre), la TVA ayant été déclarée au 1.1.N. |

*Sans double imposition ni perte* (§ Tests prescrits, premiers cas d'intégration) : sur la vie de chaque pièce, la somme des lignes `tax`
comptées au formulaire égale la TVA de la part réellement encaissée (ventes) ou payée (achats), plus — pour une pièce
de `N − 1` en convenu — la TVA déclarée en `N − 1` sur la part payée avant le changement. Une perte ou un escompte en
`N` après convenu → reçu s'éteint sans rien déclarer (`Eteinte`, 87-2a) : retirée au 1.1.N, la TVA de la part perdue
n'est déclarée qu'une fois, en `N − 1`, puis retirée — net nul, comme il se doit.

### Ce qu'est le code aujourd'hui (lu au worktree, `7704d5079` ; recontrôlé à l'étape 0 du 2026-12-17 sur la branche de l'epic après les fusions des Epics 104 et 85, `a3e000764` — seuls les noms font foi)

- **Réglages par année** : `vat_years.consideration` (`VatConsideration { Agreed, Received }`,
  `kesh-core/src/accounting/vat_settings.rs:166`) ; lecture `vat_settings::load_for_company` /
  `find_year_for_company` (`kesh-db/src/repositories/vat_settings.rs:54`, `:340`). À l'enregistrement d'un réglage
  qui change de méthode ou de mode, l'avertissement **`TRANSITION_ENTRIES_NOT_PROPOSED`** (Information) est émis
  (`vat_settings.rs:1057-1059` du cœur, à la branche fusionnée). *(Étape 0, 2026-12-17 : la story 86-8 qui devait le
  resserrer au seul changement de mode est **sortie** de l'Epic 86 (`moved`, registre 86 C-0-17) ; les transitions de
  méthode vont à un petit epic dédié après les Epics 86 et 87 : la branche « méthode » de l'avertissement reste donc
  telle quelle jusqu'à lui, AC-14.)*
- **Le module des transitions de méthode** (ex-86-8, `vat_transitions.rs`, route
  `GET /api/v1/vat-settings/years/{year}/transitions`) viendra avec le petit epic dédié ; le préfixe i18n
  `vat-transitions-` lui sera partagé avec les messages serveur de cette story (AC-16 ; la règle de propriété du lint
  `lint-i18n-ownership` est à vérifier à sa reprise). Cette fiche **ne prend pas ce nom de module** :
  `vat_mode_transition.rs` (C-3a-6), pour qu'aucune fusion ne crée deux fois le même fichier.
- **Le reçu est aujourd'hui refusé au formulaire** (C-0-10) : `MotifFormulaireIndisponible::ConsiderationNotServed`
  (`kesh-core/src/accounting/vat_form.rs:337`, `ALL` `:346`, `as_str` `:357`), rendu par `motif_d_indisponibilite`
  (`:398-412`, branche `:406-408`, après la méthode et avant l'inscription) ; consommé par le formulaire
  (`kesh-api/src/services/formulaire_tva.rs:125`), la liste des périodes (`:255`) et la concordance annuelle
  (`services/concordance_annuelle.rs:153`) ; message `kesh-api/src/errors.rs:3235` (clé `error-vat-form-unavailable-consideration-not-served`) ;
  front `vat-form.types.ts:22`, `VatFormScreen.svelte:601` (87-3b). **Le reste est déjà prêt** : le formulaire ignore les
  rôles différés (`vat_role.is_deferred()`, `vat_form.rs:992`, `:1237`, `:1564`) et compte une ligne `tax` à base
  déclarée (`contributions_de_ligne`, `:1690`) ; le XML
  mappe `Received` sur `formOfReporting = 2` (`kesh-api/src/services/vat_xml.rs:716-718`, `kesh-vat/src/model.rs:85-100`,
  test « inatteignable aujourd'hui » `services/vat_xml_tests.rs:238-244`) ; le dépôt recopie le mode dans l'instantané
  (`kesh-db/src/repositories/vat_returns.rs:~366-380`, `bind(consideration)` `:380` ; `services/depots_tva.rs:915`,
  `consideration: v.consideration.clone()`). Tests qui attendent le refus :
  `vat_form_tests.rs:300-320` (cœur), `kesh-api/tests/vat_form_e2e.rs:380-400`, `:428-432`, `:434-436`,
  `kesh-api/tests/vat_concordance_e2e.rs:773` (AC-19).
- **Le reste différé d'une pièce** : `vat_transfert::restes_de_la_piece_in_tx(PieceRef)` et le point d'entrée vide
  `sources_de_transition(tx, company_id, PieceRef) -> Vec<i64>` (87-2a, AC-6 ; 87-2b, AC-2), que cette story remplit.
- **La concordance** (83-3a) : calcul pur `vat_concordance::concorder` (`kesh-core/src/accounting/vat_concordance.rs:
  739`), réponse `ConcordanceTva { period, status, form, ledger, difference, discrepancies,
  designated_account_mismatches }` (`:457-469`, avec `settlement_entries` depuis 104-2, ci-dessous), lecture `kesh-db/src/repositories/vat_concordance.rs:62`
  (`lignes_de_concordance`, comptes `VatPayable`/`VatRecoverable` seulement — les comptes différés n'y sont **pas**),
  service `kesh-api/src/services/concordance_tva.rs:44` (`concordance_tva`, un seul instantané de lecture, appelé par
  `concordance_tva_rapport`, appel `services/rapports.rs:1034`), route `GET /api/v1/vat-periods/{year}/
  {period}/concordance` (`kesh-api/src/lib.rs:1535`, `routes/vat_periods.rs:99`). `StatutConcordance` est une liste
  fermée de trois valeurs (`vat_concordance.rs:209-219`) : on ne l'élargit pas (C-3a-9).
- **Retrouver une écriture par l'audit** : précédent `grouped_settlements::group_size_at_payment` et
  `detached_debt_lines` (`grouped_settlements.rs:~1705-1760`), qui lisent `audit_log.details_json` par `JSON_VALUE`
  pour retrouver ce que le grand livre ne relie pas (« la seule trace qui en reste »).
- **Routes d'écriture comptable** : montées dans le bloc « Admin + Comptable ; clé `read-write` »
  (p. ex. `/api/v1/vat-returns`, `lib.rs:776`) ; lectures dans `authenticated_routes` (concordances, `lib.rs:1532-1557`).
  Registre des routes mutantes : `kesh-api/tests/audit_route_registry.rs` ; bloc des refus aux clés d'administration :
  `admin_pat_denied_e2e.rs` ; garde des dates reçues : `dates_recues_garde.rs`. Libellés d'audit :
  `kesh-api/src/audit_labels.rs:~264-270` et `audit-log-action-…` des catalogues (famille `audit-log-action-vat-return-*`, `messages.ftl:6003`).

## Acceptance Criteria

### A. Le calcul pur (`kesh-core`)

1. **AC-1 — Module `crates/kesh-core/src/accounting/vat_mode_transition.rs`** (tests `vat_mode_transition_tests.rs`),
   sans I/O. Types (noms fixés au développement) :
   - `SensTransition { ConvenuVersRecu, RecuVersConvenu }` ; `fn sens_de_la_transition(n_moins_1: Option<&ReglageAnnee>,
     n: Option<&ReglageAnnee>) -> Result<SensTransition, NonApplicable>` avec `NonApplicable { AnneeNonReglee(i32),
     MemeMode, MethodeNonServie }` — `MethodeNonServie` dès que l'une des deux années n'est pas en méthode
     effective (TDFN, taux forfaitaire, changement de méthode ; art. 79, 81 et 107 OTVA : petit epic dédié ; AC-3),
     rendue au contrat par `reason = method_not_served` (C-3a-18) ; *(annoté le 2026-12-24, revue de code P1 de 87-3b,
     M-3 : deux années à la **même méthode et au même mode** rendent désormais `MemeMode` (`same_consideration`), quelle
     que soit la méthode — `MethodeNonServie` ne vaut plus que si la méthode ou le mode change ; correctif dans
     `sens_de_la_transition`, tests `meme_methode_et_meme_mode_hors_methode_effective` et `sens_six_cas`)* ;
   - `PieceOuverte { piece: PieceRef, label, du: Decimal, ttc: Decimal, codee: bool, ventes: Vec<LigneDeLaPiece>,
     restes: RestesDifferes }` — `codee` : au moins une ligne de l'écriture d'origine porte un `vat_role`, **rôles
     différés compris** (lu au dépôt, AC-5) ; `ventes` : les lignes de rôle `tax` et `base` de l'écriture d'origine, par
     code et compte — non vide pour une pièce codée en **convenu** seulement (une pièce codée en reçu porte des rôles
     `tax_deferred` et `base_deferred`, et rend `ventes` vide comme une pièce non codée : `codee` seul les sépare) ;
     `restes` : le reste différé lu par 87-2a ;
   - `fn proposer(sens, pieces: &[PieceOuverte], comptes: ComptesCibles) -> Proposition`, `Proposition { pieces:
     Vec<CorrectionDePiece>, ignorees: Vec<PieceIgnoree> }`, `CorrectionDePiece { piece, lots: Vec<LotDeParts> }`,
     `LotDeParts { compte_tva_origine: Option<i64>, parts_imposees, parts_sans_impot }` (parts : types de 87-2a) — **un
     lot = un appel de `lignes_de_transfert`** (C-3a-20) : en `ConvenuVersRecu`, un lot par compte de la ligne `tax`
     d'origine (lu sur `ventes`), les parts sans impôt dans le premier, et une pièce sans part imposée a un seul lot à
     `compte_tva_origine = None` ; en `RecuVersConvenu`, un seul lot à `compte_tva_origine = None` (le compte de TVA est
     le compte désigné, AC-2) ; `PieceIgnoree { piece, motif: MotifIgnore }` ;
   - `ComptesCibles { tva_due, impot_prealable, differe_vente, differe_achat: Option<i64> }` — les comptes **résolus**
     par `kesh-db` (AC-6), `None` quand la résolution refuse ; `fn comptes_requis(sens, &Proposition) -> ComptesRequis {
     tva_due, impot_prealable, differe_vente, differe_achat: bool }` dit lesquels la proposition exige (par côté et par
     part imposée, AC-6). Les **montants** des parts ne dépendent d'aucun compte cible : `proposer` les calcule toujours ;
     un compte cible non résolu laisse seulement sans compte les lignes qui l'emploient (C-3a-16).
2. **AC-2 — Les parts, par sens** :
   - `RecuVersConvenu` : pour chaque pièce dont le reste est non nul, `vat_transfert::calculer_transfert` avec
     `regle = du_avant = du`, `Issue::Encaissee` — le reste **entier** (réemploi, aucune formule neuve) ; le compte de
     TVA due ou d'impôt préalable désigné n'est lu que pour une pièce qui porte une **part imposée** (87-2a, AC-10) :
     une pièce aux seuls codes sans impôt appelle `lignes_de_transfert` sans compte de TVA ; reste vide →
     pièce absente, sauf pièce non codée (ci-dessous) ; incohérence (AC-4 de 87-2a) → `PieceIgnoree { motif: ResteIncoherent }` (la proposition se fait
     quand même pour les autres pièces ; l'écart se voit à la concordance, AC-12). **Reste vide d'une pièce non
     codée** : une pièce de `N − 1` (année en reçu) écrite **sans code** — avant que 87-1a ne lève l'exception de
     l'Epic 85 (registre 85 C-0-4 et C-0-13 : écriture d'avant, avertissement `VAT_DOCUMENT_NOT_CODED`) — n'a aucune
     ligne différée, alors que sa TVA est sur un compte de TVA, sans code : elle n'est **pas** absente de la
     proposition mais rendue `PieceIgnoree { motif: NonCodee }` (`ignored: not_coded`, remède : la recoder, Epic 82),
     comme en `ConvenuVersRecu` ; une pièce à reste vide **et** codée (`codee` vrai, aucune ligne différée : cas
     inattendu en reçu) reste absente. Le discriminant est `PieceOuverte.codee` (AC-1), jamais `ventes` (vide dans les
     deux cas en reçu).
   - `ConvenuVersRecu` : pour chaque pièce sans reste différé (`restes` vide ou nul, 87-2a AC-6 : aucune ligne différée non soldée), à lignes codées : par code, impôt `=
     vat::au_prorata(impôt du code, ttc, du)` et base `= vat::au_prorata(base du code, ttc, du)` (arrondi au centime
     **un à un**, `amount × x / total_ttc` ; fonction aujourd'hui privée, `vat.rs:204`, que 87-2a promeut — jamais une
     répartition au plus fort reste) (la part
     **encore due**, AC-2 de 87-2a ; facture fournisseur ouverte : `du = ttc`, parts entières) ; code sans ligne `tax`
     : part de base par compte, même formule. Les lignes sont **l'inverse** d'un transfert (C-3a-2) : celles de
     `lignes_de_transfert` (87-2a, AC-8) dont le **débit et le crédit sont échangés**, rôles, codes, groupes et bases
     déclarées inchangés (aide `inverser_lignes`, `kesh-db`, un seul site) ; la TVA est retirée **du compte de la ligne
     `tax` d'origine** (`ventes` porte le compte de chaque ligne), non du compte désigné d'aujourd'hui, pour que le
     solde de chaque compte de TVA reste juste si la désignation a changé depuis (un compte de rôle `VatPayable` ou
     `VatRecoverable` par le rang 6). `lignes_de_transfert(transfert, cote, compte_tva_id, premier_groupe)` ne prend
     qu'**un** compte de TVA : `proposer` rend les parts imposées de la pièce regroupées en lots par le compte de leur
     ligne `tax` d'origine (`LotDeParts.compte_tva_origine`, AC-1) et la fonction est appelée **une fois par lot** (le
     plus souvent un seul), le `premier_groupe` de
     chaque appel étant le groupe suivant rendu par le précédent ; les parts sans impôt passent dans le premier appel ;
     une pièce **sans aucune part imposée** n'appelle la fonction qu'une fois, **sans compte de TVA** (`compte_tva_id`
     absent : ses parts sans impôt n'en lisent aucun) (C-3a-15). Pièce non codée (`codee` faux : antérieure à
     l'Epic 85, ou année non servie) → `PieceIgnoree { motif: NonCodee }` (à recoder d'abord,
     Epic 82) ; pièce qui a déjà un reste différé non nul (transition déjà passée, ou pièce écrite en différé) →
     `PieceIgnoree { motif: DejaDifferee }`.
   - Une part dont l'impôt ou la base arrondit à zéro n'est pas rendue (même règle que 87-2a) ; une pièce sans aucune
     part non nulle n'est pas proposée.
3. **AC-3 — Transitions de méthode (art. 79, 81 et 107 OTVA), point d'entrée nommé sans numéro d'epic.**
   `fn transition_de_methode(n_moins_1: Option<&ReglageAnnee>, n: Option<&ReglageAnnee>) -> Result<Proposition,
   NonApplicable>`, qui rend toujours `Err(NonApplicable::MethodeNonServie)` (paramètres fixés au développement si
   l'epic dédié en demande d'autres), déclarée dans le module, documentée « transitions de méthode et TDFN en
   reçu : non servies, petit epic dédié après les Epics 86 et 87 » (fichier d'epic, « Hors epic ») ; aucun nom de
   fonction ni valeur de contrat ne porte un numéro d'epic. `sens_de_la_transition` rend `MethodeNonServie` quand
   `N − 1` ou `N` n'est pas en méthode effective : aucune proposition, la route le dit (AC-6, `reason =
   method_not_served`). L'epic dédié branche son calcul derrière ce nom (C-3a-18).
4. **AC-4 — Empreinte de la proposition.** `kesh-core` n'a pas `sha2` (vérifié : `sha2` figure aux `Cargo.toml` de
   `kesh-db`, `kesh-api`, `kesh-qrbill`) : le module pur rend `fn forme_canonique(sens: SensTransition, date: NaiveDate, proposition: &Proposition, comptes:
   &ComptesCibles) -> String` (la `Proposition` ne porte ni le sens, ni la date, ni les comptes : ils sont des paramètres ; pièces
   triées (genre, id), parts triées (code, compte), montants à quatre décimales, sens et date ; parmi les `comptes`, ceux
   que `comptes_requis(sens, proposition)` exige seulement, un compte exigé non résolu écrit `-`) ; **l'empreinte est le
   SHA-256 hexadécimal de cette chaîne**, calculé dans `kesh-api` (service de la route, un seul site pour la `GET` et la
   `POST`). Une proposition identique rend la même empreinte ; tout montant, pièce, compte de part, compte exigé, sens ou
   date changé la change ; un compte non exigé changé ne la change pas (tests unitaires).

### B. La lecture et l'écriture (`kesh-db`)

5. **AC-5 — Dépôt `crates/kesh-db/src/repositories/vat_mode_transitions.rs`** :
   - `pieces_ouvertes_in_tx(tx, company_id, n_moins_1) -> Vec<PieceOuverte>` : factures client `validated` datées au
     plus du 31.12.`N − 1` dont le reste dû **actuel** (`invoice_settlements::amount_due`) est positif ; factures
     fournisseur `open` datées au plus du 31.12.`N − 1` ; lignes de l'écriture d'origine lues bornées par
     `je.company_id` (d'où `codee` : au moins une ligne à `vat_role` non nul, et `ventes`) ; `restes` par `restes_de_la_piece_in_tx` (87-2a), **appelée seulement pour une pièce dont le
     reste dû est positif** (les candidates filtrées d'abord ; aucune lecture de reste pour une pièce soldée).
     **Sous `FOR UPDATE`** quand l'appelant est la
     `POST` (paramètre `verrouiller: bool`, AC-7 étape 3) : les factures client puis les factures fournisseur, **par id
     croissant** dans chaque famille. Lecture en lot (pas de N+1 : une requête par
     famille et une pour les lignes, découpées par 500 comme `document_owners`).
   - `transition_active_in_tx(tx, company_id, n) -> Option<TransitionPassee>` : la dernière entrée d'audit
     `vat_transition.posted` de la société pour l'année `n` (`entity_type = 'vat_year'`, `entity_id = n`,
     filtre sur la paire, `audit_log.rs:89-97`), avec la liste `entries[]` de ses détails ; **active** si au moins une
     de ses écritures existe encore et n'est pas contre-passée (`journal_entries.reverses_entry_id`), C-3a-5.
   - `sources_de_transition(tx, company_id, piece)` (le point d'entrée de 87-2a, **rempli ici**) : les écritures
     `entries[].journalEntryId` de toutes les entrées `vat_transition.posted` de la société dont `pieceKind`/`pieceId`
     désignent la pièce, plus leurs contre-passations (écritures dont `reverses_entry_id` est l'une d'elles) ; une
     écriture supprimée disparaît d'elle-même. Lecture par `JSON_TABLE` ou `JSON_SEARCH` bornée par `company_id` et
     `action`, patron `group_size_at_payment` (C-3a-4).
6. **AC-6 — `GET /api/v1/vat-transitions/{year}`** (`crates/kesh-api/src/routes/vat_mode_transitions.rs`, neuf,
   C-3a-19 ; `year` =
   `N`, lu par `annee_du_chemin`). Tout rôle, clés d'API comprises (lecture). Aucune écriture, aucune trace. `200` :
   ```json
   {
     "year": 2027, "direction": "agreed_to_received" | "received_to_agreed" | null,
     "reason": null | "year_not_set" | "previous_year_not_set" | "same_consideration" | "method_not_served",
     "entryDate": "2027-01-01",
     "posted": null | { "postedAt", "postedBy", "entries": [{ "journalEntryId", "entryNumber", "pieceKind", "pieceId" }] },
     "proposal": {
       "fingerprint": "…",
       "pieces": [{ "kind": "invoice" | "supplierInvoice", "id", "label", "due",
                    "lines": [{ "accountId", "accountNumber", "debit", "credit",
                                "vat": { "codeId", "role", "group", "baseAmount" } }] }],
       "ignored": [{ "kind", "id", "label", "reason": "not_coded" | "already_deferred" | "inconsistent_remaining" }],
       "totals": { "taxDue": "…", "inputTax": "…" }   // signés, voir ci-dessous
     },
     "blockers": [ … ]
   }
   ```
   `proposal` est `null` quand `reason` ou `posted` n'est pas `null` ; `entryDate` est servi dans tous les cas. **`posted` est servi dès qu'une transition est
   active pour l'année (AC-5), quel que soit `reason`** : une transition passée reste visible quand le mode a changé de
   nouveau depuis (`direction` est alors `null`, `reason` dit pourquoi aucune proposition n'est faite). **Signe des
   `totals`** (chaînes à deux décimales) : `taxDue` = Σ (crédit − débit) des lignes `tax` des factures client de la
   proposition, `inputTax` = Σ (débit − crédit) des lignes `tax` des factures fournisseur — **positifs** pour
   `received_to_agreed` (TVA imposée, impôt préalable déduit), **négatifs** pour `agreed_to_received` (TVA retirée,
   impôt préalable repris) ; `"0.00"` pour un côté sans pièce. Une ligne dont le compte cible n'est pas résolu (blocker
   de compte ci-dessous) est servie avec `accountId` et `accountNumber` à `null` : l'aperçu reste lisible (C-3a-16).
   `blockers` (liste close, ordre fixe, calculés à
   la lecture, chacun = un refus que le `POST` rendrait ; d'autres refus de la création d'écriture — compte d'une pièce
   gelé ou archivé depuis, compte de TVA désigné d'un type contraire (`400 DESIGNATED_ACCOUNT_WRONG_TYPE`),
   `VAT_DEFERRED_BALANCE_INCONSISTENT` — ne se voient qu'au `POST`) :
   `year_not_started` (la date du jour, de Zurich, précède le 1.1.N : voir C-3a-12 ; lue sur l'horloge de l'état,
   trait `Horloge` de `kesh-core/src/horloge.rs`, par `aujourd_hui()` de la poignée, `services/poignees.rs:62` ; le test
   monte une `HorlogeFixe`), `vat_payable_account_missing` et
   `vat_recoverable_account_missing` (les comptes de TVA due et d'impôt préalable désignés, relus par
   `vat_account_for_transfer` de 87-2a, **pour `RecuVersConvenu` seulement**, et chacun **seulement si la proposition
   porte une pièce de son côté qui a une part imposée** — factures client pour le premier, fournisseur pour le second :
   `ConvenuVersRecu` retire la TVA du compte de la ligne d'origine, AC-2, et une pièce aux seuls codes sans impôt
   n'en lit aucun, AC-2), `deferred_account_missing`,
   `deferred_account_ambiguous` (le choix de C-0-3, par `choisir_compte_differe` de 87-1a, pour `ConvenuVersRecu`,
   **par côté** — rôle `VatPayableDeferred` pour les factures client, `VatRecoverableDeferred` pour les factures
   fournisseur — et **seulement si la proposition porte, de ce côté, une part imposée** : une part sans impôt reste sur
   son compte de base, C-0-4, sans compte différé),
   `fiscal_year_unavailable` (aucun exercice ouvert au 1.1.N), `period_filed` (la période qui contient le 1.1.N est
   déposée et non rouverte, `vat_returns::find_current_for_period`) — ces deux-là **seulement quand la proposition porte au
   moins une pièce** : une proposition vide n'écrit rien, la `POST` rend `200` (AC-7 étape 4) —, `not_registered_at_date`
   (toujours, même proposition vide : la `POST` le refuse avant tout calcul, AC-7 étape 2).
7. **AC-7 — `POST /api/v1/vat-transitions/{year}`**, corps `{ "proposalFingerprint": "…" }`. Administrateur et
   Comptable ; clé `read-write` (bloc des routes d'écriture comptable). Dans **une** transaction :
   1. verrous de tête, dans l'ordre unique de `vat_returns.rs:17-35` (C-0-8 de l'Epic 84, étendu par l'Epic 104 au
      comptabiliser et au paiement du décompte) : la **sentinelle de la société** (`bank_accounts::
      acquire_company_sentinel_lock`, rang 1 — elle sérialise la confirmation avec la comptabilisation du décompte de la
      période du 1.1.N), puis `vat_years` de `(company_id, N)` `FOR UPDATE` (rang 2 : sérialise deux confirmations et
      un changement de réglage concurrent) ; les factures (étape 3) et l'exercice du 1.1.N (étape 5) viennent ensuite,
      hors de la liste de `vat_returns.rs` (qui ne connaît pas les factures) : le rejeu sur interblocage couvre le
      croisement avec un chemin qui prendrait l'exercice avant la facture ;
   2. `reason` non nul → `400 VAT_TRANSITION_NOT_APPLICABLE`, `details { reason }` ; puis le blocker `not_registered_at_date` (sans `reason` de la `GET`) → même refus, `details { reason: "not_registered_at_date" }` (C-3a-17) ; puis `year_not_started` →
      `409 VAT_TRANSITION_NOT_YET_DUE`, `details { year, entryDate }` (C-3a-12) ; transition active (AC-5) → `409
      VAT_TRANSITION_ALREADY_POSTED`, `details { year, entries }` ;
   3. **verrou des pièces** : les pièces de la proposition lues `FOR UPDATE` (AC-5, `verrouiller`), les factures client
      puis fournisseur, par id croissant — le verrou que chaque chemin de règlement prend déjà sur sa facture (87-2a,
      AC-11 ; 87-2b) : un règlement concurrent **attend** la fin de la confirmation et lit alors la transition
      (`sources_de_transition`), au lieu de s'écrire sur un reste sans elle (TVA retirée au 1.1.N et jamais redéclarée, ou
      déclarée deux fois) ; un règlement qui a commité avant le verrou change l'empreinte (étape 4) ;
   4. proposition recalculée sous les verrous ; empreinte différente → `409 VAT_TRANSITION_PROPOSAL_CHANGED`, `details {
      year }` (l'écran relit, C-3a-7) ; proposition vide → `409 VAT_TRANSITION_PROPOSAL_CHANGED` aussi si l'empreinte
      reçue n'est pas celle du vide, sinon `200` sans écriture ni trace ;
   4-bis. **comptes cibles** : un compte que `comptes_requis` exige et qui n'est pas résolu rend le refus de sa
      résolution, rien d'écrit — compte différé : `400 VAT_DEFERRED_ACCOUNT_MISSING` / `400
      VAT_DEFERRED_ACCOUNT_AMBIGUOUS` (87-1a, AC-12, `details.accountRole`) ; compte de TVA due ou d'impôt préalable
      (accesseur `vat_account_for_transfer` de 87-2a) : `400 CONFIGURATION_REQUIRED` ou `400
      DESIGNATED_ACCOUNT_WRONG_TYPE` (`details { rejected: [{ accountId, accountNumber, setting, expectedType, actualType }] }`, 87-2a AC-12) ; un compte non exigé n'est pas lu (C-3a-15, C-3a-16) ;
   5. **une écriture par pièce** (C-3a-4), datée du 1.1.N, journal OD, exercice du 1.1.N, acteur de la requête (clé
      d'API comprise : la trace `journal_entry.created` de chacune la nomme), libellé normalisé « Transition TVA {N}
      (art. 106 OTVA) — {pièce} », lignes de la proposition (forme de 87-2a, `lignes_de_transfert`, inversées pour
      `ConvenuVersRecu`), par `journal_entries::create_in_tx` (tous les gels : exercice, verrou de période, `409
      VAT_PERIOD_FILED`, `ACCOUNT_FROZEN` ; contrôles de l'Epic 81) ; l'exercice du 1.1.N est cherché **une fois, avant la première écriture**, par `fiscal_years::find_open_covering_date(...).ok_or(DbError::FiscalYearInvalid)` (le patron de `credit_notes.rs:826-828` : `create_in_tx` reçoit l'identifiant de l'exercice, il ne le cherche pas) : aucun exercice ouvert au 1.1.N rend `400 FISCAL_YEAR_INVALID` (blocker `fiscal_year_unavailable`) ; une période déposée `409 VAT_PERIOD_FILED` (blocker `period_filed`) — le premier refus annule **tout** (C-3a-8 : une
      transition à moitié écrite laisserait l'année à moitié corrigée) ;
   6. audit `vat_transition.posted` (une entrée, `entity_type = 'vat_year'`, `entity_id = N`, acteur clé comprise) :
      `{ year, direction, fingerprint, entries: [{ journalEntryId, pieceKind, pieceId }], totals, ignored }` ;
   7. réponse `201` : la vue de l'AC-6 relue dans la transaction (`posted` rempli).
   Rejouée sur interblocage (`retry_app_on_deadlock`, patron des routes de décompte ; l'ordre des verrous est celui de
   l'étape 3, suivi de l'exercice du 1.1.N, lu `FOR UPDATE` par `find_open_covering_date` à l'étape 5
   (`fiscal_years.rs:1016`) : un chemin qui prend l'exercice avant la facture peut s'interbloquer avec la `POST`, d'où le rejeu) ; ajoutée au registre des routes
   mutantes (`audit_route_registry.rs`, statut « tracée », rejeu déclaré), au bloc de `admin_pat_denied_e2e.rs` si la
   route y relève, et à `dates_recues_garde.rs` si elle reçoit une date (elle n'en reçoit pas : l'année est dans le
   chemin ; le dire au test si la garde l'exige).
8. **AC-8 — Annulation** (C-0-7) : par la contre-passation ordinaire de chaque écriture
   (`POST /journal-entries/{id}/reverse`, datée du jour ou de l'origine selon la route existante). Une transition dont
   toutes les écritures sont contre-passées ou supprimées n'est plus active : la `GET` la propose de nouveau, la `POST`
   l'accepte (C-3a-5). Une écriture de transition n'appartient à aucune pièce (`document_owners` ne la voit pas) : elle
   se modifie et se supprime comme une écriture saisie, sous les gels ; le reste des pièces suit le grand livre (87-2a,
   AC-6) — angle mort assumé A-5. *(Amendé au développement, D-18 et revue P5 M-1 : elle ne se modifie ni ne se supprime plus, et ses
   attributs de TVA ne se recodent pas, ni ceux de sa contre-passation, `409 VAT_TRANSITION_ENTRY`.)* ⚠️ **Contre-passer la transition d'une pièce que des règlements ont suivie** (convenu
   → reçu : un transfert a été écrit ; reçu → convenu : le règlement n'a rien transféré) fausse la TVA — double
   imposition dans le premier cas, TVA perdue dans le second : angle mort assumé **A-7**, que le manuel écrit (« annuler
   la transition avant tout règlement des pièces ») et que la concordance montre (`negative_remaining`,
   `closed_piece_remaining`, AC-13) ; le chemin que prescrit l'AC-11 ne s'y expose pas, les gestes qu'il couvre
   exigeant une pièce sans règlement en cours — gardes existantes, lues : l'avoir refuse une facture encaissée même
   en partie (25-4-a, `credit_notes.rs:561-570`) ; la dévalidation client, une facture réglée même en partie
   (`UnvalidationBlocker::Settled`, `kesh-db/src/errors.rs:796`) ; le repassage en brouillon fournisseur, une facture
   payée (`SupplierUnvalidationBlocker::Paid` / `PaidReconciled`, `:861` / `:867`) ; l'annulation d'une facture
   fournisseur **ouverte** n'a, par définition, aucun paiement (T0 recontrôle ces gardes).

### C. La suite d'une pièce transitionnée — inventaire clos des gestes

9. **AC-9 — Règlement et paiement** : aucun code neuf — 87-2a et 87-2b lisent le reste au grand livre, transition
   comprise (`sources_de_transition`). Tests : convenu → reçu, règlement partiel puis total en `N` (transfert, différé
   à zéro) ; reçu → convenu, règlement en `N` (aucun transfert).
10. **AC-10 — Solde d'une pièce transitionnée** (`write_off_invoice`, chemin S2 de 87-2a) :
    - convenu → reçu (reste non nul) : escompte et perte → `Issue::Eteinte` (87-2a, inchangé) ;
    - **reçu → convenu** (écriture de vente en rôles différés, reste nul) : escompte et perte corrigent la TVA **sur le
      compte de TVA due** où la transition l'a portée — la forme de 85-5 (lignes `tax` au débit, base déclarée, 235).
      **Le compte se lit au grand livre, jamais dans les réglages** (85-1, 85-5 : `write_off_invoice` lit les comptes de
      TVA sur l'écriture de vente, `invoice_settlements_write.rs:614-623`, « le type du compte n'est plus contrôlé »,
      refus `DesignatedAccountsWrongType` de la 36-9 levé) : pour une pièce transitionnée reçu → convenu, c'est le
      compte de la ligne `tax` **du même code** de **l'écriture de transition** de la pièce — parmi les écritures que
      rend `sources_de_transition` (transitions **et** contre-passations), celle dont `reverses_entry_id IS NULL`
      **et** qu'aucune autre écriture ne contre-passe ; sélection vide ou de plus d'une écriture → `409
      SALE_VAT_NOT_FOUND`, rien d'écrit —, non celui de l'écriture de vente (le compte différé, où une ligne `tax` est
      refusée), ni le compte désigné d'aujourd'hui — même principe que l'AC-2 (« la TVA est retirée du compte de la ligne
      `tax` d'origine ») ; aucun accesseur de réglage, aucun contrôle de type ni verrou de compte de plus. **Où
      s'insère le choix** : `sale_vat_lines` (`invoice_settlements.rs:933`, rôles `SALE_VAT_LINE_ROLES`, auxquels 87-1a
      ajoute le rôle différé) rend les lignes de la vente ; quand elles sont différées et le reste nul, les lignes `tax`
      de l'écriture de transition remplacent, code par code, le **compte et le rôle** de chaque ligne rendue
      (`SaleVatLine.account_id` et `SaleVatLine.vat_role`, lus sur la ligne de transition — le rôle `tax`, jamais écrit
      en littéral ; montants, taux, codes et groupes restent ceux de la vente) **avant** les deux appariements de 85-5
      (`apparier_par_taux`, `invoice_settlements_write.rs:1230` ; `apparier_par_code`, `:1279`), qui ne changent pas.
      Le rôle compte autant que le compte : `apparier_par_code` écrit le rôle de la ligne rendue dans la `LineVat` de
      la ligne de solde (`let role = premiere.vat_role.ok_or(())?`, `:1309`) ; laissé `tax_deferred`, il écrirait
      `D tax_deferred` sur le compte de TVA due, que le rang 6 admet (`v.role.is_tax()`, vrai pour `Tax` et
      `TaxDeferred`, `kesh-core/src/accounting/vat_lines.rs:79-81`, rang 6 `:639-668`, avant l'élargissement de 87-1a) et que
      le formulaire ignore (`is_deferred()`, `vat_form.rs:992`, `:1237`, `:1564`) : pas de 235, et un écart à la
      concordance ; un code de la vente sans ligne `tax` dans la transition
      (transition retouchée) rend le refus existant `409 SALE_VAT_NOT_FOUND`. Règle de choix dans S2 : reste non nul →
      `Eteinte` ; reste nul **et** écriture de vente à lignes différées → 85-5 avec les comptes de la transition ;
      sinon → 85-5 tel quel. Tests : escompte en `N` d'une facture de `N − 1` en reçu transitionnée (débit sur le
      compte de la transition, **rôle écrit `tax`**, la ligne comptée au 235 du formulaire de la période du solde) ;
      même cas après changement de la désignation du compte de TVA due (c'est encore le compte de la transition qui
      est débité) ; transition contre-passée puis reconfirmée, puis escompte (c'est la nouvelle écriture qui est lue) ;
      transition retouchée sans ligne `tax` d'un code → `SALE_VAT_NOT_FOUND`, rien d'écrit.
11. **AC-11 — Gestes qui contre-passent l'écriture d'origine d'une pièce transitionnée** : l'avoir
    (`credit_notes::create_credit_note`), la dévalidation d'une facture (`invoices::unvalidate`, `:1874`),
    l'annulation d'une facture fournisseur ouverte (`supplier_invoices::cancel_in_tx`) et son repassage en brouillon
    (`unvalidate_in_tx_with_policy`). Chacun défait l'écriture d'origine dans **son** mode : sur une pièce dont la
    transition est passée, il laisserait la TVA corrigée deux fois (convenu → reçu : TVA due débitée par la
    contre-passation **et** par la transition) ou jamais (reçu → convenu : différé contre-passé, TVA due imposée au
    1.1.N gardée). *(Revue P5, repli décidé par le coordinateur : la règle provisoire D-16 — l'avoir d'une année en reçu admis
    sous une transition convenu → reçu vivante — est retirée ; l'avoir est refusé dans les deux sens, comme les
    trois autres gestes, et admis après la contre-passation. Sans transition vivante, l'avoir contre-passe la
    vente sur ses comptes, quelle que soit sa date — correctif H-1 de la revue P2, gardé. La règle de l'avoir sous
    transition vivante est reportée à la story 87-7, en backlog — Q-3a-4.)* **Refus de certitude** :
    `409 VAT_TRANSITION_POSTED_FOR_PIECE`, `details { pieceKind, pieceId,
    journalEntryIds }`, quand la contribution de la transition au reste de la pièce est non nulle
    (`sources_de_transition` non vide et de somme non nulle). Le chemin : contre-passer d'abord l'écriture de
    transition de la pièce (AC-8), puis le geste. Motifs ajoutés aux fonctions de motifs existantes (une seule
    fonction pour lire et refuser) : `UnvalidationBlocker` (client), `SupplierUnvalidationBlocker`,
    `SettlementCancelBlocker` (annulation fournisseur, `supplier_invoice_cancel_blocker`), garde de l'avoir
    (`credit_notes.rs:~561`, à côté de la garde 25-4-a). C-3a-10. **Consommateurs frontend des motifs** (inventaire
    de l'étape 0 ; le motif rendu **par code** dans une vue de lecture est traduit à l'écran par un `switch` ou une
    liste fermée, et serait muet sans cas — précédent : 85-5, revue de code P3 M1, `VAT_PERIOD_FILED` ajouté à
    `invoice-cancel.ts`) : `frontend/src/lib/features/supplier-invoices/invoice-cancel.ts` (`SupplierInvoiceCancelCode`,
    `switch` exhaustif, `never` `:117`, appelé par `routes/(app)/supplier-invoices/[id]/+page.svelte:1567`, `cancelBlockedBy`
    de la vue de lecture) ; `supplier-invoices/supplier-invoice-unvalidate.ts` (`SUPPLIER_INVOICE_UNVALIDATE_CODES`, repassage
    en brouillon) ; les miroirs TypeScript de `SettlementCancelBlocker` — `features/invoices/settlement-cancel.ts`,
    `features/supplier-invoices/settlement-cancel.ts`, `shared/utils/settlement-cancel-blocked.ts` (`never` `:155`) — si
    leur liste fermée suit l'enum entier (sinon motivé au Change Log : le motif ne vise pas l'annulation d'un
    règlement). La dévalidation d'une facture client et l'avoir affichent le message du serveur (`err.message`,
    aucune table de codes à l'écran, `grep` de l'étape 0) : leurs clés serveur de l'AC-16
    (`error-invoice-unvalidate-blocked-vat-transition-posted-for-piece` et `error-credit-note-blocked-vat-transition-posted-for-piece`) suffisent. **Ces
    sites frontend sont traités par 87-3b** (son inventaire de l'AC-5, sites 7 à 9), qui les nomme ; cette story n'y
    écrit rien. **Report explicite à 87-3b (revue P5, M-2)** : la fiche d'une écriture de transition, et celle de
    sa contre-passation, servent `modificationBlockedBy = "VAT_TRANSITION_ENTRY"` (garde D-18) ; ses consommateurs —
    `frontend/src/lib/features/journal-entries/blocker-messages.ts` (`switch`, `default` rend `''` : verrou sans
    texte), `form-helpers.ts` et le type `ModificationBlocker` de `journal-entries.types.ts` — ne le connaissent pas
    et sont à ajouter à l'inventaire de l'AC-5 de 87-3b ; le `409 VAT_TRANSITION_ENTRY` des lots du recodage et de
    l'appariement (`failed[].errorCode`) aussi, si leurs écrans traduisent les codes.
12. **AC-12 — Inventaire des gestes sur une pièce transitionnée** (fermé ; chacun résolu ou angle mort) :

    | Geste | Traitement |
    |---|---|
    | règlement client S1-S4, paiement fournisseur P1-P2 | résolu par 87-2a/87-2b (reste au grand livre) |
    | annulation d'un règlement ou paiement, dé-rapprochement | résolu (contre-passation recopiée) |
    | solde : escompte, perte, frais, arrondi | résolu — AC-10 |
    | avoir, dévalidation, annulation fournisseur ouverte, repassage en brouillon | refusés dans les deux sens — AC-11 (D-16, D-17 retirées en revue P5 ; règle de l'avoir sous transition vivante reportée à 87-7) |
    | annulation fournisseur payée | refusée par 87-2b (AC-9 de 87-2b) si le paiement porte un transfert ; reçu → convenu : le paiement n'en porte pas, l'annulation contre-passe l'achat différé → refusée ici par AC-11 (contribution de transition non nulle) |
    | modification, suppression, recodage de l'écriture de transition | ~~angle mort A-5 : permis sous les gels~~ *amendé (D-18, revue P5 M-1) : refusés, `409 VAT_TRANSITION_ENTRY` — `PUT`, `DELETE`, `PATCH …/line-attributes` (libellé, compte analytique, attributs de TVA), lots du recodage et de l'appariement ; les attributs de TVA de sa contre-passation de même* |
    | contre-passation de la transition d'une pièce que des règlements ont suivie | angle mort A-7 : permis ; double imposition (convenu → reçu) ou TVA perdue (reçu → convenu) ; la concordance le montre (AC-13), le manuel l'écrit |
    | règlement daté de `N − 1` créé ou annulé **après** la confirmation | angle mort A-6 : la transition reste celle de la confirmation ; le reste de la pièce suit le grand livre et le dernier règlement solde le différé ; l'écart éventuel au 1.1.N se voit à la concordance |
    | pièce datée de `N − 1` **validée après** la confirmation (facture de décembre validée en janvier) | angle mort **A-10** : hors transition, qui ne se repropose pas tant qu'elle est active (C-3a-5) ; aucune double imposition ni perte — sa TVA est déclarée une fois, selon le mode de sa date (en `N − 1` en convenu ; au règlement en reçu, par le transfert de 87-2a) — mais à une autre période que celle de l'art. 106 OTVA ; invisible à la concordance (la pièce ouverte explique ses lignes) ; le manuel recommande de valider les pièces de `N − 1` avant de confirmer, ou, tant qu'aucune pièce transitionnée n'est réglée (A-7), de contre-passer la transition et de la reconfirmer |
    | pièces réglées entre le 1.1.N et la confirmation | ~~résolu par construction (C-3a-3) : reçu → convenu, le règlement a transféré le reste (87-2a) et la pièce n'est plus proposée ; convenu → reçu, la part réglée n'est pas retirée (seule la part encore due l'est), déclarée une fois en `N − 1`~~ *amendé le 2026-12-27 (revue d'intégration) : la somme de l'année était juste, non celle de chaque période quand la confirmation suit la première. La correction du 1.1.N se calcule sur l'état à la **fin de la première période** de `N` ; chaque règlement, solde ou avoir postérieur reçoit une **régularisation** inverse à sa date, liée à lui par l'audit (`entries[].regularizes`) et contre-passée avec lui s'il est annulé* |

### D. La concordance des comptes différés

13. **AC-13 — Bloc `deferredAccounts` de la concordance d'une période** (`GET /api/v1/vat-periods/{year}/{period}/
    concordance`) : **ajouté** à `ConcordanceTva` (champ facultatif, sérialisé seulement quand il est présent : la
    réponse d'une société sans compte différé ne change pas), présent quand l'année de la période est en reçu **ou**
    qu'un compte de rôle `VatPayableDeferred`/`VatRecoverableDeferred` a un solde non nul à la fin de la période.
    Calcul pur `vat_concordance::concorder_les_differes(e: &EntreeDifferes) -> Result<ConcordanceDifferes,
    InvariantConcordance>` (même module que 83-3a, la même liste fermée d'invariants élargie d'une variante si besoin) :
    - `asOf` = fin de la période ; `accounts[]` : par compte différé, `{ accountId, number, name, balance, openPieces,
      difference }` (`balance` : solde des lignes datées au plus `asOf`, sens du côté ; `openPieces` et `difference`
      définis ci-dessous, **par compte**, dans cet objet) ;
    - `openPieces` : `Σ` des restes **positifs**, par compte différé, des **unités** ouvertes — une unité est une
      pièce, ou plusieurs pièces qui partagent une écriture de règlement (groupe) ; ouverte = reste dû à `asOf` positif
      (règlements datés au plus `asOf`) ; restes calculés par la règle de 87-2a sur les seules lignes datées au plus
      `asOf` ; **la partie négative d'un reste d'unité ouverte n'entre pas dans `openPieces`** : elle est l'écart
      `negative_remaining` (C-3a-14) ;
    - `discrepancies[]` (liste fermée de genres, `kind`) : `unattributed_line` (ligne d'un compte différé dans une
      écriture d'aucune pièce ni transition — saisie, écriture modifiée), `closed_piece_remaining` (unité soldée à
      `asOf` dont le reste n'est pas nul), `negative_remaining` (unité ouverte dont un reste est de sens contraire : `amount` = la partie négative, signée comme
      le solde du compte),
      `reversed_after_date` (écriture d'une pièce dont la contre-passation est postérieure à `asOf` — le règlement a
      été annulé après la période) ; chacune `{ kind, accountId, amount, entryId?, lineId?, pieces?: [{kind, id}] }` ;
      une paire écriture/contre-passation sans pièce, toutes deux au plus `asOf`, s'annule et n'est pas listée ;
    - `difference = Σ balance − Σ openPieces` par compte ; **invariant exact** : `difference = Σ amount` des écarts
      du compte (les quatre genres, `negative_remaining` compris, par l'exclusion ci-dessus) — sinon
      `InvariantConcordance`, un bug, jamais un écart ;
    - **Nature du rapprochement** (C-3a-14) : le bloc vérifie que **chaque ligne d'un compte différé s'explique par une
      pièce ouverte, une transition ou un règlement**, que **toute pièce soldée a un reste nul** et qu'**aucun reste
      n'est de sens contraire** ; il ne recalcule pas la TVA différée attendue d'une pièce ouverte à partir de son
      reste dû (le prorata `du / ttc` ne rend pas, à l'arrondi près, le reste qu'ont écrit des règlements au centime) —
      angle mort assumé **A-8**, dit au manuel ; la concordance **annuelle** (84-5) ne gagne pas ce bloc (angle mort
      **A-9** : la concordance de la dernière période de l'année le porte) ;
    - `status` propre au bloc : `balanced` | `discrepancies` (le `status` de la concordance, liste fermée, ne change
      pas, C-3a-9).
    Lecture neuve dans `kesh-db/src/repositories/vat_concordance.rs` (lignes des comptes différés datées au plus
    `asOf`, propriété de leurs écritures par `document_owners`, sources de transition), bornée par `company_id`, dans le
    même instantané que la concordance (même transaction de lecture du service `concordance_tva`,
    `services/concordance_tva.rs:44`, `ReadSnapshot` de `:52`). **Forme d'aujourd'hui (Epic 104, 104-2)** : le service
    lit déjà dans cet instantané les écritures de décompte (`vat_concordance::ecritures_de_decompte`, `:70`) et les
    marque (`marquer_les_ecritures_de_decompte`, `:77`) ; `ConcordanceTva` porte `settlement_entries`
    (`kesh-core/src/accounting/vat_concordance.rs:468`), chaque `LigneDeConcordance` une marque `decompte`, et
    `GenreEcartConcordance` a six valeurs (`SETTLEMENT_ENTRY_OF_OTHER_PERIOD` comprise). La lecture des différés
    rejoint **ce même** `ReadSnapshot`, après `ecritures_de_decompte` et avant le calcul ; `deferred_accounts:
    Option<ConcordanceDifferes>` s'ajoute à `ConcordanceTva` après `settlement_entries`, sérialisé `deferredAccounts`
    (`skip_serializing_if = "Option::is_none"`). `lignes_de_concordance` ne lit toujours que `ROLES_LUS` =
    `[VatPayable, VatRecoverable]` (`kesh-db/src/repositories/vat_concordance.rs:50`) et `CoteTva::du_role` ignore les
    rôles différés (`vat_concordance.rs:280` du cœur) : la comparaison formulaire / grand livre ne change pas. Les
    écritures de décompte et de paiement du décompte (104) ne touchent aucun compte différé (propriétaire
    `DocumentKind::VatReturn`) : elles ne produisent aucun `unattributed_line`.
    **Pièces fournisseur** : `restes_de_la_piece_in_tx` ne compte jamais le paiement d'une facture fournisseur (87-2b,
    AC-2, C-2b-9) ; la concordance, elle, **rattache à chaque facture fournisseur son écriture de paiement**
    (`settlement_journal_entry_id`, partagée entre les membres d'un paiement groupé, qui forment une unité) **et sa
    contre-passation** lorsqu'elles sont datées au plus `asOf`, et calcule le reste de l'unité sur l'ensemble : une
    facture payée à `asOf` a un reste nul et n'est pas un écart ; payée après `asOf` ou annulée après, son paiement
    n'entre pas (ou sort, `reversed_after_date`) et l'unité est ouverte. Sans ce rattachement, chaque facture
    fournisseur payée en reçu sortirait en écart `closed_piece_remaining`. Test : facture fournisseur payée en reçu,
    seule puis dans un paiement groupé → concordance équilibrée.
14. **AC-14 — Avertissement des réglages** (C-0-10) : `TRANSITION_ENTRIES_NOT_PROPOSED` (`vat_settings.rs:1057-1059` du
    cœur) n'est plus émis pour un changement de **mode** — Kesh propose ces écritures. La story 86-8 qui devait le
    resserrer est **sortie** de l'Epic 86 (`moved`, registre 86 C-0-17 ; transitions de méthode : petit epic dédié
    après les Epics 86 et 87) : il n'y a donc plus qu'un état de la branche — la condition `r.method != p.method ||
    r.consideration != p.consideration` devient `r.method != p.method` (le changement de méthode reste sans
    proposition jusqu'à l'epic dédié, seul cas que la C-0-10 laisse à l'avertissement). Le code reste dans la liste
    fermée (`:644`, `:692`), documenté « émis seulement pour un changement de méthode », pour ne pas changer le
    contrat ; les tests `transition_entries_not_proposed` et voisins (`vat_settings_tests.rs:~558`, `:~896-912`, lignes
    relues à l'étape 0) sont réécrits en conséquence (cas mode → absent ; cas méthode → présent). **L'epic dédié aux
    transitions de méthode** retirera la branche restante. Le texte du libellé suit à 87-3b (AC-8 de 87-3b).

### E. Contrat, documentation, droits

15. **AC-15 — `docs/api-external.md`** : section « Transition convenu ↔ reçu — `GET|POST /api/v1/vat-transitions/
    {year}` » (*depuis la release de l'Epic 87*) : forme, sens des corrections (table du Contexte), refus
    (`VAT_TRANSITION_NOT_APPLICABLE`, `VAT_TRANSITION_NOT_YET_DUE`, `VAT_TRANSITION_ALREADY_POSTED`,
    `VAT_TRANSITION_PROPOSAL_CHANGED`, ceux de la
    création d'écriture), annulation par contre-passation, audit ; ⚠️ refus neuf `409 VAT_TRANSITION_POSTED_FOR_PIECE`
    sur l'avoir, la dévalidation, l'annulation et le repassage en brouillon d'une pièce transitionnée ; bloc
    `deferredAccounts` de la concordance (ajout) ; l'avertissement de réglage qui n'est plus émis ; ⚠️ **le formulaire,
    la liste des périodes, le XML et le dépôt d'une année en reçu en méthode effective ne sont plus refusés** (`409 VAT_FORM_UNAVAILABLE` avec
    `reason = consideration_not_served` n'est plus rendu en méthode effective ; la TDFN en reçu reste refusée ; `formOfReporting = 2` au XML) ; table des routes.
16. **AC-16 — i18n, quatre locales** : `audit-log-action-vat-transition-posted` ; messages des refus neufs
    (`vat-transitions-not-applicable` : **cinq** messages serveur, un par valeur de `details.reason` — `year_not_set`,
    `previous_year_not_set`, `same_consideration`, `method_not_served` et `not_registered_at_date` —, tous de cette
    story ; l'écran de 87-3b traduit lui-même les quatre premiers, rendus par la `GET` (son AC-2), et affiche le message
    serveur du cinquième, que seule la `POST` rend), `vat-transitions-not-yet-due`, `vat-transitions-already-posted`,
    `vat-transitions-proposal-changed`) ; **le motif `VAT_TRANSITION_POSTED_FOR_PIECE` : un texte par geste, une clé
    chacun, nommée ici et partagée avec l'écran** (règle du dépôt « un seul texte par motif, mêmes clés que l'écran »,
    `supplier_invoice_cancel_blocked_text`, `kesh-api/src/errors.rs:9744-9747`, précédent
    `supplier-invoices-cancel-blocked-vat-period-filed`, `:9796`, lu aussi par `invoice-cancel.ts`) ; chaque clé suit la
    famille du serveur de son geste :
    - annulation d'une facture fournisseur : `supplier-invoices-cancel-blocked-vat-transition-posted-for-piece`
      (famille de `supplier_invoice_cancel_blocked_text`) — « Une écriture de transition TVA (art. 106 OTVA) porte sur
      cette facture : contre-passez-la d'abord, puis annulez la facture. » ;
    - repassage en brouillon d'une facture fournisseur :
      `error-supplier-invoice-unvalidate-blocked-vat-transition-posted-for-piece` (famille
      `error-supplier-invoice-unvalidate-blocked-*`, lue par `supplier-invoice-unvalidate.ts`) — « Une écriture de
      transition TVA (art. 106 OTVA) porte sur cette facture : contre-passez-la d'abord, puis repassez la facture en
      brouillon. » ;
    - dévalidation d'une facture client : `error-invoice-unvalidate-blocked-vat-transition-posted-for-piece` (famille
      `error-invoice-unvalidate-blocked-*`) — « Une écriture de transition TVA (art. 106 OTVA) porte sur cette
      facture : contre-passez-la d'abord, puis dévalidez la facture. » ;
    - avoir : `error-credit-note-blocked-vat-transition-posted-for-piece` (famille `error-credit-note-blocked-*`) —
      « Une écriture de transition TVA (art. 106 OTVA) porte sur cette facture : contre-passez-la d'abord pour pouvoir
      émettre un avoir. » ;
    ces quatre clés et leurs textes **font foi** ici ; 87-3b réemploie les deux premières à ses sites 7 et 8 (cas
    TypeScript, repli = le FTL fr-CH mot pour mot) et n'en crée aucune ; les deux dernières ne sont lues que par le
    serveur (l'écran affiche `err.message`, sites 10 de 87-3b) ; les **autres** libellés par code des écrans (sites
    frontend nommés à l'AC-11) sont de 87-3b ; libellé de l'écriture
    (« Transition TVA { $year } (art. 106 OTVA) — { $piece } », dans la langue de la société) ; libellés des genres
    d'écart du bloc différé (servis à 87-3b, déclarés ici si le serveur les rend traduits, sinon par 87-3b) ;
    `sitesTotal` recompté ; texte de l'avertissement de l'AC-14 relu.
17. **AC-17 — Manuel FR** (`.tex`) : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (TVA : changement
    de mode, la table des corrections, confirmation, annulation, pièces non codées, concordance des comptes différés),
    sous un `\subsubsection{Changer de mode de décompte}\label{sec:recu-transition}` que **cette story pose** dans le
    même niveau que le `\subsubsection{Les contre-prestations reçues}` de 87-1b (`sec:recu-tva`), juste après lui — 87-3b y ajoute l'écran (son AC-13) ; la
    concordance des différés étant de cette story, elle réécrit aussi `:564` (« ni contre-prestations reçues » : la
    concordance est servie en reçu, avec le bloc des comptes différés) et `:585` (« Ce que la concordance ne lit pas » :
    les comptes de TVA différée sont désormais lus, par leur bloc) ; `facturation.tex` et
    `factures-fournisseurs-et-paiements.tex` (refus AC-11 et le chemin) ; le paragraphe « le décompte d'une année en reçu
    n'est pas encore produit » (s'il existe, lu à l'étape 0 : `grep -n 'contre-prestations reçues'` dans le chapitre
    TVA) est réécrit — le formulaire, le XML et le dépôt servent le reçu ; angle mort A-7 (annuler une transition après
    des règlements), A-8 (nature du rapprochement) et A-10 (valider les pièces de `N − 1` avant de confirmer). L'écran est 87-3b ; captures avec elle.
18. **AC-18 — RBAC et multi-société** : `GET` tout rôle et clés ; `POST` Administrateur et Comptable, clé `read-write`
    (Consultation `403`, clé `read` `403`, sans jeton `401`) ; toutes les lectures par `company_id` ; test à deux
    sociétés (réglages, pièces, audit de l'autre invisibles ; une transition de l'une n'est pas active pour l'autre).
    Non exposée par le serveur MCP.

### F. Le reçu servi au formulaire, au XML et au dépôt (C-0-10)

19. **AC-19 — Levée de `ConsiderationNotServed` pour la méthode effective seulement.** `motif_d_indisponibilite`
    (`vat_form.rs:398-412`) ne rend plus ce motif pour une année en **méthode effective** ; **la TDFN en reçu garde son
    refus** (décision du 2026-12-17, fichier d'epic « Hors epic » ; la TDFN en reçu, art. 82 OTVA, et les transitions
    de méthode vont au petit epic dédié). La branche `:406-408` n'est donc **pas retirée mais resserrée** :
    `reglage.consideration != Agreed && reglage.method != Effective` → `ConsiderationNotServed`, placée après le test
    de la méthode et avant l'inscription — juste **dans les deux ordres de fusion avec l'Epic 86** : (a) code de la
    branche aujourd'hui (méthode testée d'abord, toute méthode non effective → `MethodNotServed`) : la branche resserrée
    est inatteignable, la TDFN en reçu rend `MethodNotServed` ; (b) après 86-5a1 (AC-2 : `FlatRate` →
    `MethodNotServed`, `NetTaxRate` n'y est plus un motif) : la TDFN en reçu atteint la branche resserrée et rend
    `ConsiderationNotServed`, comme 86-5a1 le teste et comme son registre l'attend (86 C-0-11, D-10 : « TDFN + reçu
    reste `consideration_not_served` jusqu'à l'Epic 87 » — lire : jusqu'à l'epic dédié). Dans aucun ordre la TDFN en
    reçu n'est servie sans avoir été décidée ni testée (formulaire TDFN, XML, dépôt, concordance). La variante reste
    dans l'enum, dans `ALL` (`:346`) et dans `as_str` (`:357`), documentée « rendue seulement pour une méthode non
    effective en reçu » ; son message (`kesh-api/src/errors.rs:3235`) et sa clé i18n restent. **À l'intégration avec
    l'Epic 86**, l'intégrateur garde la branche resserrée (non la branche large de 86-5a1, ni son retrait) et aligne le
    test unitaire de la TDFN en reçu sur l'état (b). Le formulaire, la liste des périodes (`formulaire_tva.rs:255` : `available` vrai pour une année en
    reçu inscrite), la concordance d'une période (`services/concordance_tva.rs:53`, par
    `formulaire_tva_et_entree_sur`, qui rend les refus du formulaire tels quels) et la concordance annuelle
    (`concordance_annuelle.rs:153`) servent donc l'année ; le XML exporte
    `formOfReporting = 2` (déjà converti, `vat_xml.rs:716-718`) ; le dépôt (`POST /vat-returns`, `…/file`) recopie
    `consideration = 'received'` à l'instantané (`vat_returns.rs:~366-380`). **Aucun code de plus** pour le XML et le dépôt :
    ils sont prouvés par les E2E de l'AC-20. Tests existants réécrits : `vat_form_tests.rs:300-320` (reçu inscrit → `None`,
    reçu non inscrit → `NotRegistered`, TDFN en reçu → `MethodNotServed` dans l'état (a) — le test prescrit reste juste
    tant que l'Epic 86 n'est pas fusionné ; `ConsiderationNotServed` dans l'état (b), aligné à l'intégration ; et un cas
    de plus : effective en reçu inscrite → `None`, mutation M9), `kesh-api/tests/vat_form_e2e.rs:380-400` (le
    cas de l'année 2028, `/vat-periods/2028/1/form`, devient un cas servi ; les cas de la TDFN gardent leur refus),
    **le même fichier `:428-432`** (la liste de 2028 ne rend plus `unavailableReason = consideration_not_served` :
    `available` vrai) **et `:434-436`** (la boucle « chaque motif de `ALL` est rendu par une route » : dans l'état (a) la
    variante n'est rendue par aucune route, elle y est ajoutée à la main comme `NotRegistered` à `:433`, avec le
    commentaire « rendue seulement pour une méthode non effective en reçu, après l'Epic 86 (86-5a1) » ; dans l'état (b)
    elle est rendue par la TDFN en reçu et l'ajout à la main tombe — elle reste dans `ALL` pour la garde G33 de `textes_coherents.rs`, qui exige
    `VAT_FORM_UNAVAILABLE_LABELS` = `ALL` ; C-3a-11), `kesh-api/tests/vat_concordance_e2e.rs:773` (la concordance de
    `2028/1` n'est plus refusée : le cas sort de la table des refus, ou devient un cas servi `200`),
    `kesh-api/src/services/vat_xml_tests.rs:238-244` (le commentaire « inatteignable aujourd'hui : 83-1b le refuse »
    tombe), `kesh-core/src/accounting/vat_form_tests.rs:262-272` (`motifs_dans_les_deux_sens` : la variante reste dans `ALL`, le test reste juste). Inventaire de l'étape 0 : `grep -rn 'consideration_not_served\|ConsiderationNotServed' crates frontend/src`
    — chaque site de test qui attend le refus est réécrit ou motivé au Change Log ; les sites frontend
    (`vat-form-labels.ts:74`, `VatFormScreen.svelte:601`, `VatFormScreen.test.ts:447-458`) sont ceux de 87-3b.
20. **AC-20 — Le cycle d'une année en reçu, de bout en bout** (`kesh-api/tests/vat_received_e2e.rs`, `#[sqlx::test]`) :
    année réglée en reçu (autorisation de l'AFC datée), facture client de 1 081 (TVA 81 à 8,1 %) validée en T1, encaissée
    en deux fois (T1 et T2), puis facture fournisseur payée en T2 : formulaire de T1 (200, 3xx et 400 sans la TVA du
    deuxième encaissement) et de T2 (la TVA des deux règlements au prorata, somme = 81, impôt préalable déduit au
    paiement) ; XML de T2 : `formOfReporting = 2` valide contre le schéma (`vat_xml_xsd.rs`) ; concordance de chaque
    période : équilibrée, bloc `deferredAccounts` à zéro ; décompte déposé (`POST /vat-returns` puis `file`) :
    instantané `consideration = received`, gel `VAT_PERIOD_FILED` sur un règlement daté de T1 ensuite ; concordance annuelle
    (84-5) servie. Le cas de la transition (convenu → reçu et reçu → convenu sur deux années, formulaires des deux années,
    somme déclarée = la TVA de la part réellement encaissée) est celui des tests prescrits ci-dessous.

## Tests prescrits (tests d'abord)

Unitaires (`vat_mode_transition_tests.rs`) : `sens_de_la_transition` (six cas : non réglée × 2, même mode, deux sens,
TDFN) ; `ConvenuVersRecu` : facture à deux codes réglée à 40 % en `N − 1` → parts à 60 %, lignes inversées ; facture
fournisseur ouverte → parts entières ; pièce non codée et pièce déjà différée ignorées ; pièce dont les lignes `tax`
d'origine sont sur deux comptes de TVA → deux appels de `lignes_de_transfert`, chaque retrait sur son compte, groupes
continus et uniques (C-3a-15) ; pièce aux seuls codes sans impôt → un appel sans compte de TVA, ses lignes `base`/`base_deferred` seules ; `RecuVersConvenu` : reste
entier par `calculer_transfert` (une seule formule) ; pièce non codée (`codee` faux) → `PieceIgnoree { motif: NonCodee }` ;
pièce codée (`codee` vrai) à reste vide → absente de la proposition et des ignorées ; empreinte stable et sensible (`forme_canonique` : même chaîne pour
deux appels identiques ; chaîne changée par un montant, une pièce, un compte exigé, le sens ou la date ; **même chaîne**
quand seul un compte non exigé par `comptes_requis` diffère ; `-` pour un compte exigé non résolu).

Intégration (`kesh-api/tests/vat_mode_transitions_e2e.rs`, `#[sqlx::test]` sur le squash ; nom distinct de
`vat_transitions_e2e.rs`, réservé à l'epic dédié aux transitions de méthode, C-3a-19) :
- **reçu → convenu, pièce non codée** (facture de `N − 1` en reçu écrite sans code, montée par l'écriture d'avant
  87-1a) : la `GET` la rend dans `ignored[]` avec `reason = not_coded`, rien dans `pieces` ;
- **sans double imposition ni perte** — convenu (2026) → reçu (2027) : facture 1 081 (base 1 000, TVA 81 à 8,1 %), 400
  encaissés en 2026, transition au 1.1.2027 sur le reste 681 (TVA retirée 51,03 = 81 × 681 / 1 081, base 629,97),
  reste encaissé en 2027 (transfert 51,03) ; formulaires : 2026 = 81 ; 2027 T1 = −51,03 (235) puis +51,03 (200) ;
  total 81 ; facture fournisseur symétrique (400/405) ;
- reçu (2026) → convenu (2027) : facture différée de 1 081 réglée de 540,50 en 2026 (transfert 40,50) ; transition
  (transfert du reste 40,50 au 1.1.2027) ; règlement 2027 sans transfert ; total déclaré 81 ;
- perte en 2027 après convenu → reçu (`Eteinte`) : TVA déclarée au total = celle de la part encaissée ;
  escompte en 2027 après reçu → convenu (AC-10) : 235 sur le compte de TVA due ;
- `POST` deux fois → `409 VAT_TRANSITION_ALREADY_POSTED` ; empreinte périmée (un règlement entre `GET` et `POST`) →
  `409 VAT_TRANSITION_PROPOSAL_CHANGED` ; contre-passation de toutes les écritures → proposée de nouveau ;
- période T1 2027 déposée → `409 VAT_PERIOD_FILED`, **rien** d'écrit (atomicité) ; rouverte → admise ;
- AC-11 : avoir, dévalidation, annulation et repassage en brouillon d'une pièce transitionnée → `409
  VAT_TRANSITION_POSTED_FOR_PIECE` ; après contre-passation de sa transition → admis ; motifs rendus aussi par les
  vues de lecture ;
- TDFN en `N` → `reason = method_not_served` (de même un taux forfaitaire, et un changement de méthode entre `N − 1` et `N`), `POST` → `400` ; **société non inscrite au 1.1.N** : `GET` rend le blocker `not_registered_at_date`, `POST` → `400 VAT_TRANSITION_NOT_APPLICABLE`, `details.reason = not_registered_at_date`, rien d'écrit ; **aucun exercice ouvert au 1.1.N** (pièce ouverte proposée) : blocker `fiscal_year_unavailable`, `POST` → `400 FISCAL_YEAR_INVALID`, rien d'écrit ; même cas à proposition vide : la `GET` ne rend pas le blocker `fiscal_year_unavailable`, `POST` → `200`, rien d'écrit ;
- **avant le 1.1.N** (horloge injectée au 15.12.N−1) : `GET` rend la proposition et `year_not_started`, `POST` → `409
  VAT_TRANSITION_NOT_YET_DUE`, rien d'écrit ; après le 1.1.N (horloge au 2.1.N) : admis ;
- **concurrence** : deux connexions, un règlement partiel d'une pièce proposée tenu ouvert pendant que la `POST` démarre :
  la `POST` attend le verrou de la facture, relit la proposition et rend soit `409 VAT_TRANSITION_PROPOSAL_CHANGED`
  (règlement commité avant le verrou), soit une transition qui **inclut** le règlement ; jamais une transition calculée
  sans lui (convenu → reçu : TVA retirée sur le TTC entier, déclarée une fois de trop ; M7) ; deux `POST` simultanées :
  une seule écrit, l'autre `409 …ALREADY_POSTED` ;
- **formulaire, XML et dépôt d'une année en reçu** : AC-20 ;
- **pièces aux seuls codes sans impôt** (aucune part imposée), dans les deux sens, **société sans compte de TVA
  désigné de leur côté ni compte différé** : la `GET` ne rend aucun blocker de compte, la `POST` écrit les lignes
  `base`/`base_deferred` seules (M12) ;
- **compte cible manquant** (compte différé de vente non désigné, convenu → reçu, une facture client imposée) : la `GET`
  rend `deferred_account_missing` et la proposition, ses lignes `tax_deferred` à `accountId`/`accountNumber` `null` ;
  la `POST` → `400 VAT_DEFERRED_ACCOUNT_MISSING`, rien d'écrit ; compte désigné → l'empreinte change (C-3a-16) ;
- **vue** : `totals` négatifs en convenu → reçu, positifs en reçu → convenu (exemples chiffrés ci-dessus : `taxDue`
  `-51.03`, puis `40.50`) ; transition passée puis mode de `N` changé de nouveau : `reason = same_consideration` (ou
  autre) **et** `posted` servi, `proposal` `null` ;
- concordance : quatre genres d'écart, chacun seul ; `negative_remaining` : l'invariant tient (partie négative exclue
  d'`openPieces`, comptée aux écarts) ; invariant ; facture fournisseur payée en reçu, seule puis dans un paiement
  groupé : équilibrée, et `reversed_after_date` si le paiement est annulé après `asOf` ; bloc absent pour une société
  sans compte différé (réponse identique à 83-3a, octet pour octet) ;
- RBAC et multi-société (AC-18) ; audit (`vat_transition.posted`, acteur clé).

**Mutations prescrites** : M1 calculer la part `ConvenuVersRecu` sur le TTC entier au lieu de la part due → test
« 400 encaissés » rouge (double retrait) ; M2 écrire la transition `ConvenuVersRecu` dans le sens d'un transfert →
double imposition constatée ; M3 ne pas inclure les contre-passations dans `sources_de_transition` → test
« contre-passée puis réglée » rouge ; M4 lire l'empreinte hors du verrou → test de course (deux `POST`) rouge ou
documenté ; M5 retirer le refus AC-11 de l'avoir → test « sans double » de l'avoir rouge ; M6 omettre
`reversed_after_date` → invariant de la concordance rompu sur le cas monté ; M7 lire les pièces sans `FOR UPDATE` →
test de concurrence rouge ; M8 retirer `year_not_started` → test « avant le 1.1.N » rouge ; M9 remettre la branche
`ConsiderationNotServed` large (toute année en reçu) → les E2E de l'AC-20 rouges, et M9b retirer la branche resserrée → test « TDFN en reçu » rouge dans l'état (b) de l'AC-19 (sans objet dans l'état (a), où la méthode est testée d'abord : écrit au Change Log) ; M10 compter la partie négative d'un reste dans `openPieces` →
invariant rompu sur le cas `negative_remaining` ; M11 retirer la TVA du seul compte désigné (un appel unique) → test
« deux comptes de TVA d'origine » rouge ; M12 exiger un compte de TVA ou un compte différé pour une pièce sans part
imposée (blocker ou erreur à l'écriture) → test « seuls codes sans impôt » rouge ; M13 en `RecuVersConvenu`, traiter
tout reste vide comme absent sans lire `codee` → tests « pièce non codée » (unitaire et intégration) rouges ; M14
remplacer seulement le compte de la ligne rendue à l'AC-10 (rôle `tax_deferred` gardé) → test « rôle écrit `tax`,
235 » rouge.

## Tâches

- [x] T0 — Étape 0 : recontrôler 87-2a et 87-2b livrés (noms, `sources_de_transition`), 87-1a (choix du compte
  différé), l'absence de 86-8 (sortie de l'Epic 86) et l'ordre de `motif_d_indisponibilite` (86-5a1 fusionnée ou non, AC-19), 85-1 et 85-5 (comptes de TVA lus sur la vente, `sale_vat_lines`, appariements, AC-10), 104-2 (forme de la concordance, AC-13) ; lignes citées au Change Log.
- [x] T1 — Tests d'abord.
- [x] T2 — `kesh-core` : `vat_mode_transition.rs`, bloc différé de `vat_concordance.rs`, avertissement (AC-14), levée
  de `ConsiderationNotServed` (AC-19).
- [x] T3 — `kesh-db` : `vat_mode_transitions.rs` (pièces, transition active, `sources_de_transition`), écriture
  atomique, audit ; motifs AC-11 ; branche S2 (AC-10) ; lecture du bloc différé.
- [x] T4 — `kesh-api` : routes, montage (`lib.rs`), erreurs, `audit_labels.rs`, registres de test, service de la
  concordance.
- [x] T5 — i18n, manuel FR, `docs/api-external.md`.
- [x] T5b — E2E du cycle d'une année en reçu (AC-20), tests réécrits de l'AC-19.
- [x] T6 — Mutations ; gate complet (dépôts `kesh-db`).

## Dev Notes

- **Modules touchés** : `kesh-core` (`vat_mode_transition.rs` neuf, `vat_concordance.rs`, `vat_settings.rs`,
  `vat.rs` si `au_prorata` n'y est pas encore promu par 87-2a) ; `kesh-db` (`vat_mode_transitions.rs` neuf,
  `vat_transfert.rs`, `vat_concordance.rs`, `credit_notes.rs`, `invoices.rs`, `supplier_invoices.rs`,
  `invoice_settlements_write.rs`, `errors.rs`) ; `kesh-core` encore : `vat_form.rs` (levée, AC-19) ; `kesh-api`
  (`routes/vat_mode_transitions.rs` neuf, `lib.rs`, `errors.rs`, `audit_labels.rs`, `services/concordance_tva.rs`,
  `services/formulaire_tva.rs` et `vat_xml.rs` seulement par leurs tests, tests de registres) ; `kesh-i18n` ; `docs/`.
  **Plus de cinq modules** : dérogation ci-dessous.
- **Verrous** (AC-7, étapes 1 à 3) : sentinelle de la société puis `vat_years (company, N) FOR UPDATE` en tête de la `POST` (ordre de `vat_returns.rs:17-35`) ; puis les pièces
  de la proposition lues `FOR UPDATE` (client puis fournisseur, id croissant, comme le groupe de 43-1a), puis les
  écritures. Un règlement concurrent qui passe avant le verrou des pièces change l'empreinte → `409
  …PROPOSAL_CHANGED` ; celui qui arrive après attend et lit la transition. Les chemins de règlement prennent le verrou
  de leur facture **avant** de lire le reste différé (`sources_de_transition` y comprise) : l'ordre est le même des deux
  côtés.
- **Coût de `sources_de_transition`** : une requête sur `audit_log` (`action = 'vat_transition.posted'`, société
  bornée, index `idx_audit_log_entity` / `idx_audit_log_company_date`, quelques lignes par société) à **chaque**
  lecture de reste d'une pièce, y comprise une pièce en convenu : l'AC-7 de 87-2a (« aucune lecture de plus ») est
  nuancé d'**une** lecture, gratuite à l'échelle (signalé à 87-2a, § À reprendre ailleurs du rapport).
- **Ce qui ne change pas** : les réglages par année et leurs contrôles (hors AC-14), les gels, la concordance de
  83-3a quand le bloc est absent.

### Dérogation à la règle de splitting

La story réunit trois volets qui partagent un seul calcul (le reste différé d'une pièce, 87-2a) : la transition
(route, écriture), les gestes qui la respectent (AC-10, AC-11) et la concordance du différé. Les séparer ferait
écrire la règle du reste trois fois en recontrôle. Depuis C-0-10, un quatrième volet (F, le reçu servi) s'y ajoute.
Le découpage proposé par la validation P1 — 87-3a-i transition et gestes (AC-1 à AC-12, AC-14, AC-15 à AC-18 pour ce
qui les concerne), 87-3a-ii concordance des comptes différés et reçu servi (AC-13, AC-19, AC-20) — porterait l'epic à
onze stories, au-delà de la borne de dix (C-0-9). **Tranché par le mainteneur le 2026-12-10 (registre, C-0-13) :
87-3a reste une seule story**, avec cette dérogation écrite. Risque accepté : plus de cinq modules, quatre volets ; il
est tenu par l'ordre des tâches (T2 à T5b, le volet F en dernier, après la transition) et par les mutations M1 à M14,
une au moins par volet.

## Dépendances (recontrôlées à l'étape 0)

- **87-2a** : `calculer_transfert`, `lignes_de_transfert` (compte de TVA **facultatif** : absent pour une pièce sans part imposée, C-3a-15 ; à reprendre dans 87-2a, AC-8), `ComptesTva` (un compte par rôle, 87-2a AC-11) n'est pas employé ici : la transition appelle `lignes_de_transfert` compte par compte, avec les comptes de `ComptesCibles` (AC-1) ; `RestesDifferes` (vide ≠ reste nul, 87-2a AC-6), `restes_de_la_piece_in_tx`, le point d'entrée
  `sources_de_transition` (créé vide, rempli ici), `vat::au_prorata` (promu par 87-2a), l'accesseur `vat_account_for_transfer` (rôle `VatPayable`), la
  branche S2 du solde (AC-10 s'y ajoute), le traitement « groupe de transfert » des avertissements de taux (les
  lignes de transition `RecuVersConvenu` en sont ; celles de `ConvenuVersRecu` aussi — un groupe à une ligne
  `tax_deferred` et une ligne `tax` du même code).
- **87-2b** : `PieceRef::SupplierInvoice`, `vat_account_for_transfer` en rôle `VatRecoverable` (même fonction, C-2a-11), côté par rôle du compte différé, motif
  d'annulation `SupplierInvoicePaidWithVatTransfer` (AC-12 s'y adosse).
- **87-1a** : choix du compte différé (C-0-3) et ses refus, réemployés pour `ConvenuVersRecu` (blockers
  `deferred_account_missing`, `deferred_account_ambiguous`) ; rang 6 élargi.
- **87-3b** : l'écran (proposition au changement de mode et depuis le décompte, confirmation, bloc différé de la
  concordance) consomme exactement les formes des AC-6, AC-7 et AC-13.
- **Epic 85** : 85-4a (écritures de vente codées : les lignes que lit `ConvenuVersRecu`) ; 85-5 (forme du solde codé,
  réemployée par l'AC-10) ; 85-7a (achats codés).
- **Epic 83** : 83-3a (concordance, étendue) ; formulaire (83-1 : 235 d'une base au débit, 400/405, 200 par base
  déclarée ; `motif_d_indisponibilite`, levée AC-19) ; export XML (`kesh-vat`, `formOfReporting`) ; **83-6** retire
  l'ancien rapport `GET /api/v1/reports/vat` (sinon sa réconciliation annoncerait `delta` en reçu : Q-1a-5 de 87-1a,
  vérifié à l'étape 0).
- **Epic 84** : `VAT_PERIOD_FILED`, `find_current_for_period`, réouverture (84-4a) ; dépôt (`POST /vat-returns`,
  `…/file`, instantané du mode `vat_returns.rs:~366-380`) et concordance annuelle (84-5) que l'AC-19 et l'AC-20 exercent en
  reçu.
- **Epic 86** : 86-5a1 (AC-2) réordonne `motif_d_indisponibilite` (`FlatRate` → `MethodNotServed`, puis
  `consideration != Agreed` → `ConsiderationNotServed`, `NetTaxRate` n'y est plus un motif) : l'AC-19 garde la TDFN en
  reçu refusée dans les deux ordres de fusion ; 86-8 est **sortie** de l'Epic 86 (`moved`, registre 86 C-0-17) et ses
  transitions de méthode vont, avec l'art. 107 OTVA, à un petit epic dédié après les Epics 86 et 87, qui se branche
  sur `transition_de_methode` (AC-3) et prendra le module `vat_transitions.rs` (nom évité ici).
- **Epic 104** (ex-TVA-4b) : aucune dépendance de code ; **constaté à l'étape 0** : l'écriture de décompte et le
  paiement (104-3, 104-4) passent par `formulaire_tva_et_entree_sur` et ne lisent que les comptes
  `VatPayable`/`VatRecoverable` — les différés restent hors décompte ; leurs écritures n'ont aucune ligne sur un
  compte différé (propriétaire `DocumentKind::VatReturn`, `journal_entries.rs:~3566-3571`, code
  `OWNED_BY_VAT_RETURN` : aucun `unattributed_line` n'en naît, AC-13) ; la concordance porte `settlement_entries` (104-2, AC-13) ; l'ordre
  des verrous de `vat_returns.rs:17-35` commence par la sentinelle de la société (AC-7).

## Choix autonomes et questions produit

- **C-3a-1** — Sens des corrections de l'art. 106 OTVA : table du Contexte (convenu → reçu : TVA de la part due
  retirée et portée au différé, puis transférée au paiement ; reçu → convenu : reste différé transféré au 1.1.N).
- **C-3a-2** — `ConvenuVersRecu` écrit l'**inverse** d'un transfert (même forme de lignes) ; `RecuVersConvenu` est un
  transfert (même fonction) : un seul module, aucune forme neuve.
- **C-3a-3** — *(Amendé le 2026-12-27, revue d'intégration : l'état lu est celui de la fin de la première période de `N`, complété des régularisations des gestes postérieurs — AC-12. Deux transitions qui concernent une même pièce se confirment dans l'ordre des années, `409 VAT_TRANSITION_OUT_OF_ORDER` ; sans pièce commune, l'ordre est libre.)* La transition porte sur l'état **à la confirmation** (reste dû actuel, reste différé actuel) des pièces
  datées au plus du 31.12.`N − 1` : les pièces réglées entre le 1.1.N et la confirmation sont traitées juste par
  construction, sans date de coupure à reconstituer.
- **C-3a-4** — **Une écriture par pièce**, retrouvée par l'audit `vat_transition.posted` (`entries[]`), sans colonne
  neuve (C-0-7) : une écriture modifiée par l'utilisateur reste attribuée en entier à sa pièce (le reste suit le grand
  livre) ; une seule écriture à groupes par pièce se désattribuerait au premier `PUT`. Précédent : la relecture par
  l'audit des paiements groupés détachés (43-1b).
- **C-3a-5** — « Une seule fois » = une seule transition **active** par année : contre-passée ou supprimée en entier,
  elle se propose de nouveau.
- **C-3a-6** — Module `vat_mode_transition.rs` (le module `vat_transitions.rs` est laissé à l'epic dédié aux transitions de méthode, ex-86-8).
- **C-3a-7** — Confirmation par empreinte de la proposition (`409 VAT_TRANSITION_PROPOSAL_CHANGED`) : l'utilisateur
  confirme ce qu'il a vu.
- **C-3a-8** — Écriture atomique (toutes les pièces ou aucune) : la confirmation est un seul geste, pas un lot de
  propositions indépendantes (le patron `{ accepted, failed }` ne s'applique pas).
- **C-3a-9** — Bloc `deferredAccounts` à statut propre ; la liste fermée `StatutConcordance` ne change pas.
- **C-3a-10** — Refus `VAT_TRANSITION_POSTED_FOR_PIECE` (AC-11) plutôt qu'une correction automatique dans l'avoir, la
  dévalidation ou l'annulation : le chemin « contre-passer la transition de la pièce, puis le geste » donne un grand
  livre exact par les gestes existants ; le solde (AC-10), fréquent, est servi.
- **C-3a-11** — Levée de `ConsiderationNotServed` (C-0-10) : la branche est resserrée à une méthode non effective en reçu (AC-19 : TDFN en reçu refusée dans les deux ordres de fusion avec l'Epic 86), la variante, `ALL`, `as_str`
  et le message restent (contrat de `reason`, comme l'avertissement de l'AC-14 ; la garde G33 de `textes_coherents.rs`
  exige `VAT_FORM_UNAVAILABLE_LABELS` = `ALL`, et le retrait de la variante obligerait 87-3b à retirer un libellé) ; le
  test qui exige que chaque motif de `ALL` soit rendu par une route (`vat_form_e2e.rs:434-436`) l'admet, tant qu'aucune route ne la rend, comme « rendue seulement pour une méthode non effective en reçu » ; XML et dépôt n'ont aucun code à écrire, ils sont prouvés (AC-20).
- **C-3a-12** — **Pas de confirmation avant le 1.1.N** (`year_not_started`, `409 VAT_TRANSITION_NOT_YET_DUE`) : la
  transition lit l'état à la confirmation (C-3a-3) et date l'écriture du 1.1.N ; confirmée en décembre, elle ferait
  lire à un règlement de décembre un reste différé non nul sur une pièce encore en convenu et transférerait la TVA une
  seconde fois. Refus de certitude (date du jour de Zurich, horloge injectable) ; la `GET` montre la proposition en
  avance, sans écriture.
- **C-3a-13** — **Les pièces proposées se verrouillent à la confirmation** (AC-7 étape 3) : le calcul de la transition
  et les chemins de règlement lisent le même état sous le même verrou ; sans lui, un règlement qui s'écrit pendant la
  confirmation laisse la TVA retirée jamais redéclarée.
- **C-3a-14** — **Nature du bloc de concordance des comptes différés** : structurelle (chaque ligne a sa pièce, toute
  pièce soldée a un reste nul, aucun reste de sens contraire), non un recalcul de la TVA différée d'une pièce depuis son
  reste dû ; `openPieces` ne compte que les restes positifs, la partie négative est l'écart `negative_remaining`
  (l'invariant `difference = Σ écarts` tient). Un recalcul par `du / ttc` serait faux à l'arrondi des règlements.
- **C-3a-15** — **Un appel de `lignes_de_transfert` par compte de TVA d'origine** (`ConvenuVersRecu`, AC-2) : la
  fonction de 87-2a ne prend qu'un compte de TVA ; le retrait sur le compte de la ligne d'origine se fait en
  regroupant les parts par ce compte ; les groupes se suivent par le `premier_groupe` rendu. Le cas usuel (un seul
  compte) fait un seul appel. Une pièce sans part imposée (codes sans impôt seuls) fait un appel **sans compte de TVA** :
  sans cet appel, ses parts sans impôt ne seraient écrites nulle part. Le compte de TVA y est facultatif, exigence
  faite à 87-2a (Dépendances). Un tel appel ne lit ni compte de TVA ni compte différé : les blockers de comptes (AC-6)
  ne visent que les pièces à part imposée.
- **C-3a-16** — **Proposition servie malgré un compte cible manquant** : les montants des parts ne dépendent d'aucun
  compte cible ; un compte exigé (`comptes_requis`) et non résolu devient un blocker de la `GET` (l'aperçu reste lisible,
  ses lignes sans compte à `accountId`/`accountNumber` `null`, l'empreinte écrit `-`) et, à la `POST`, le refus de sa
  résolution (AC-7, étape 4-bis), par les codes existants de 87-1a et de 87-2a — aucun code neuf. Désigner le compte
  change l'empreinte : l'écran relit avant de confirmer.
- **C-3a-17** — **Blockers sans refus propre de la `POST`** (`not_registered_at_date`, `fiscal_year_unavailable`) : chacun
  rend, à la `POST`, le refus qu'un blocker doit rendre (comme les comptes, C-3a-16). `not_registered_at_date` (aucune
  inscription ne couvre le 1.1.N) → `400 VAT_TRANSITION_NOT_APPLICABLE`, `details { reason: "not_registered_at_date" }` :
  pas de confirmation d'une transition hors assujettissement, sans code neuf ; `fiscal_year_unavailable` → `400
  FISCAL_YEAR_INVALID` (la recherche de l'exercice du 1.1.N, étape 5, `DbError::FiscalYearInvalid`, code existant) ;
  `period_filed` → `409 VAT_PERIOD_FILED` (gels de `create_in_tx`) — ces deux refus **seulement si la proposition porte une
  pièce** (proposition vide : `200`, rien à écrire ; AC-6). Tranché ainsi : un blocker de date ou d'exercice se refuse à la confirmation comme un blocker de compte.
- **C-3a-18** — **Aucun numéro d'epic dans un nom** (étape 0, 2026-12-17, décision de l'orchestrateur : transitions de
  méthode hors epic) : le point d'entrée s'appelle `transition_de_methode` (ex-`transition_art_107`) et la valeur de
  `reason` `method_not_served` (ex-`net_tax_rate_epic_86`, qui nommait un epic ne la livrant pas et ne couvrait pas le
  taux forfaitaire) ; elle couvre toute année `N − 1` ou `N` hors méthode effective (TDFN, taux forfaitaire,
  changement de méthode). Valeur neuve du contrat (aucune n'était publiée). L'issue de suivi « transitions de méthode
  et TDFN en reçu » (« on trace toujours ») est à ouvrir par l'orchestrateur avec l'epic dédié.
- **C-3a-19** — **Fichiers propres à cette story, distincts de l'epic dédié aux transitions de méthode** : tests
  d'intégration `kesh-api/tests/vat_mode_transitions_e2e.rs` et route `kesh-api/src/routes/vat_mode_transitions.rs`
  (au lieu de `vat_transitions_e2e.rs`, que l'ex-86-8 prévoyait — T5 de sa fiche — et que l'epic dédié reprendra, et
  de `routes/vat_transitions.rs`), comme le module du cœur (C-3a-6). L'adresse publique
  `/api/v1/vat-transitions/{year}` et le préfixe i18n `vat-transitions-` restent (contrat consommé par 87-3b, préfixe
  partagé à dessein, AC-16).
- **C-3a-20** — **Les parts d'une correction sont rangées en lots, un par compte de TVA d'origine**
  (`CorrectionDePiece { piece, lots }`, `LotDeParts { compte_tva_origine, … }`, AC-1) : `PartImposee` de 87-2a ne
  porte pas le compte de la ligne `tax` d'origine, et le regroupement que demande C-3a-15 doit vivre quelque part ;
  `proposer` le fait, dans le cœur, une fois.
- **Q-3a-1** — **Confirmé par le décideur TVA, 19.12 (C-0-28)** : convenu → reçu, TVA des créances ouvertes au chiffre 235 dans la première période qui suit le changement ; reçu → convenu, chiffres 200 et 3xx. Texte d'origine : **Chiffre de la correction convenu → reçu** : au formulaire, la TVA retirée sur les créances ouvertes
  tombe au 235 (diminution) par la règle existante d'une base au débit (`contributions_de_vente`, `vat_form.rs:1483`,
  appelée par `contributions_de_ligne`, `:1690`) ; pour un code sans impôt, la base retirée diminue le 200 et la case
  du code (même fonction ; lignes relevées le 2026-12-17, seuls les noms font foi). Tranché ainsi : c'est
  le sens de l'art. 106 OTVA (déduction dans la première période suivant le changement de mode) tel que
  `droit-tva.md` § 2 le paraphrase, et la seule case que le formulaire rend à la base au débit d'un code de vente ;
  *(la réserve qui suit est levée par la confirmation du 19.12)* à confirmer sur le formulaire de l'AFC (aucune case dédiée relue dans `droit-tva.md`) : si l'AFC prescrivait le
  280 ou une mention, la correction se déplacerait par un code de TVA dédié sans changer ce calcul. Sens inverse
  (reçu → convenu) : 200 et 3xx, aucun doute de case.
- **Q-3a-2** — **Pièces non codées** (antérieures à l'Epic 85) ouvertes au changement : non proposées, listées
  « à recoder » ; Kesh n'écrit pas de correction sans code. Tranché ainsi.
- **Q-3a-3** — **Fin et début d'assujettissement** (pas de changement de mode, mais même problème des pièces
  ouvertes) : hors de cette story (angle mort A-1 de 87-2a).

## Dev Agent Record

### Agent Model Used

Modèle A (agent de développement, mode non interactif).

### Étape 0 (2026-12-23, branche à `eee06901d`)

Points relus au code, lignes lues : les passes ciblées de l'étape 0 et leurs LOW — rôle `== VatLineRole::Tax` à l'AC-10
(`tva_de_la_transition_in` lit `jel.vat_role = 'tax'`, jamais `is_tax()`) ; `forme_canonique` des lots (lots triés par
côté puis compte d'origine, `None` d'abord, le compte d'origine écrit, L3) ; lot → `Transfert { issue: Encaissee }`
(`LotDeParts::transfert`, L4) ; pièce reçu → convenu → reçu à reste nul → `already_deferred` (L5) ; `SALE_VAT_NOT_FOUND`
réemployé tel quel (L6). Reprises croisées 87-3a appliquées : (a) C-0-21 — une pièce créditée avant la transition n'a
plus de reste différé et n'est pas proposée (test `piece_creditee_avant_la_transition_sans_reste`) ; l'avoir d'une
pièce transitionnée est refusé (AC-11), la branche « reçu → convenu » de l'avoir n'est donc pas à rétablir
(commentaire posé à la garde de `credit_notes.rs`) ; (b) marqueur « groupe de transfert » — la transition écrit la
même forme (ligne `tax_deferred` à base déclarée et ligne `tax` du même groupe ; convenu → reçu, l'inverse), testé par
`convenu_vers_recu_ecrit_l_inverse_d_un_transfert` (`est_groupe_de_transfert`) ; (c) `Transfert.issue` employé ; (d)
`parts_de_solde_eteintes` prend le taux du code à la date de la facture quand la facture n'a pas de ligne codée de ce
code (`vat_lines::taux_du_code`) ; (e) `rapports-comptables.tex` : le paragraphe « Tant que le décompte d'une année en
contre-prestations reçues n'est pas produit… » est réécrit, `:526` et la section du décompte disent désormais la même
chose. Consigne du décideur : aucune dépendance nouvelle à `VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED` (le refus de
période déposée vient de `create_in_tx`, comme prescrit), `VAT_RATE_FROZEN`. Règles de l'Epic 110 : l'écrivain d'audit
neuf prend `acteur: Acteur` (`NewAuditLogEntry::par`) ; aucune lecture ajoutée à l'export global ; aucun lot
`failed[]` (C-3a-8). Epic 86 non fusionnée : état (a) de l'AC-19. 86-8 absente.

### Implémentation

- **Cœur** : `vat_mode_transition.rs` (sens, `proposer`, lots, `comptes_requis`, `forme_canonique`,
  `transition_de_methode`) ; `vat_concordance_differes.rs` (bloc `deferredAccounts`, réexporté par
  `vat_concordance`, variante `InvariantConcordance::DiffereNonExplique`) ; `RestesDuCote` remonté de `kesh-db` dans
  `vat_transfert` (réexporté, DRY) ; AC-14 (`vat_settings.rs`) ; AC-19 (`vat_form.rs`, branche resserrée).
- **Dépôt** : `vat_mode_transitions.rs` (pièces ouvertes, verrou des pièces, comptes cibles de l'aperçu et de la
  confirmation, lignes inversées, écriture et audit, relecture par l'audit, AC-10 et AC-11, entrée du bloc des
  différés) ; `vat_transfert::sources_de_transition` délègue ; refus AC-11 aux quatre gestes ; AC-10 dans
  `write_off_invoice`.
- **API** : `services/transition_tva.rs` (un calcul pour la `GET` et la `POST`, empreinte SHA-256),
  `routes/vat_mode_transitions.rs`, montage, cinq erreurs (`AppError` ×4, `DbError` ×1), libellés d'audit, bloc des
  différés dans `services/concordance_tva.rs`.
- i18n : quatorze clés par locale (quatre locales ; compte rectifié à la revue P2, L-4) *(annoté en revue P6, L-11 : quinze au commit `d633ec295` — `git diff eee06901d..d633ec295 -- crates/kesh-i18n`, 15 × 4 ; dix-sept après la revue P6, deux clés D-19)* ; `docs/api-external.md` ; manuel FR (`.tex`, sans PDF).

### Choix de développement (sans effet sur le contrat écrit par la fiche, sauf mention)

- **D-1** — `LotDeParts` porte aussi son **côté** (`cote`) : une acquisition a deux côtés (TVA due et impôt
  préalable) ; reçu → convenu rend un lot par côté (ordre : achat puis vente pour une facture fournisseur, comme
  87-2b).
- **D-2** — Le cœur a ses propres `PieceTransition`/`GenrePiece` (il ne dépend pas de `kesh-db`) ;
  `PieceOuverte.restes_incoherents` dit une lecture du reste refusée (→ `inconsistent_remaining`, dans les deux sens).
- **D-3** — Un compte différé non résolu s'écrit `COMPTE_NON_RESOLU = 0` dans la part de l'aperçu, servi `null`,
  jamais écrit (la `POST` refuse avant ; garde `Invariant` à l'écriture).
- **D-4** — `sources_de_transition` relit toutes les entrées `vat_transition.posted` de la société (quelques lignes) et
  filtre en Rust, plutôt que `JSON_TABLE` ; bornée par `company_id`, `action` et `entity_type`.
- **D-5** — Le verrou des pièces est une requête **verrouillante seule** (`verrouiller_les_pieces_in`), prise en tête
  de la `POST` après la sentinelle et le réglage de l'année, **avant toute lecture non verrouillante** ; le calcul de
  la `GET` est ensuite rejoué tel quel sous les verrous. Un compte cible relu sous verrou autre que celui de l'aperçu
  rend `VAT_TRANSITION_PROPOSAL_CHANGED`.
- **D-6** — La forme canonique écrit aussi le reste dû de chaque pièce et les pièces ignorées.
- **D-7** — L'entrée du bloc des différés vit dans `vat_mode_transitions.rs`, non dans `vat_concordance.rs` (que la
  garde `aucune_jointure_a_un_document` tient sans table de document) — écart à la lettre de l'AC-13.
- **D-8** — Écarts du bloc : la paire écriture / contre-passation sans pièce, toutes deux au plus `asOf`, s'annule (son
  reste net, s'il n'est pas nul, est un `unattributed_line`) ; la contre-passation d'une écriture de transition et
  celle de l'achat d'une facture fournisseur annulée appartiennent à la pièce ; une unité est ouverte si l'une de ses
  pièces l'est (facture client : TTC − règlements datés au plus `asOf`, non créditée à `asOf` ; fournisseur : ni payée
  ni annulée à `asOf`).
- **D-9** — Annulation fournisseur : le motif est une variante de `SettlementCancelBlocker`
  (`VAT_TRANSITION_POSTED_FOR_PIECE`, lu par `cancelBlockedBy`) ; le geste rend le refus détaillé. Avoir, dévalidation
  et repassage en brouillon : le refus `DbError::VatTransitionPostedForPiece { geste }` (un message par geste), sans
  variante ajoutée à `UnvalidationBlocker` ni à `SupplierUnvalidationBlocker` (leurs `details` n'ont pas la forme
  prescrite ; aucune vue de lecture ne les annonce aujourd'hui) — écart à la lettre de l'AC-11, signalé à 87-3b.
- **D-10** — Le refus du repassage en brouillon se lit **après** la règle anti-doublon (tous les verrous du geste) :
  placé avant, il figeait l'instantané et le test `concurrent_unvalidation_waits_for_the_supplier_then_refuses`
  rougissait (trouvé par la nextest complète, corrigé, `80ff14de9`).
- **D-11** — Le test du cycle de l'AC-20 est dans `vat_mode_transitions_e2e.rs` (même montage), non dans
  `vat_received_e2e.rs` (dont seul le test « reste indisponible » est réécrit en « servi »). **Validation XSD**
  (revue P1, M-2) : scénario `une_annee_en_recu_est_valide_contre_le_xsd` ajouté à `vat_xml_xsd.rs` (année 2027 en
  reçu, facture différée encaissée en T1, XML de T1 en `formOfReporting = 2`), `#[ignore]` comme les autres (XSD hors
  dépôt), **joué** avec une copie locale des schémas eCH publics, hors dépôt : les trois tests du binaire passent
  (journal `e873a/xsd2.log`).
- **D-12** — Concurrence : le changement concurrent est un arrondi figé posé sur la facture verrouillée (TTC, donc
  reste dû, changé) plutôt qu'un règlement complet ; la `POST` attend le verrou puis rend
  `VAT_TRANSITION_PROPOSAL_CHANGED`.
- **D-14** (revue P1, M-1) — La confirmation incrémente la `version` de chaque pièce écrite (facture client et
  fournisseur) : le règlement groupé et le rapprochement d'une facture client, et le paiement groupé fournisseur,
  lisent la pièce sur l'instantané et ne se gardent que par `UPDATE … AND version = <lue>` ; sans le changement de
  version, un tel règlement préparé avant la transition s'écrivait après elle, sur un reste sans la transition. Les
  autres chemins (règlement manuel, solde, paiement par la fiche, lot de paiement par `pay_in_tx_as`, dé-rapprochement)
  verrouillent la facture en tête. Test `la_confirmation_change_la_version_des_pieces` ; l'entrelacement exact du
  règlement groupé n'est pas rejouable sans point d'arrêt dans le dépôt (la garde éprouvée est la version).
- **D-15** (revue P1, L-4) — Le verrou de la confirmation prend toutes les factures client `validated` (payées
  comprises) et fournisseur `open` datées au plus du 31.12.`N − 1`, et non les seules pièces proposées : le reste dû
  et l'état d'une pièce ne se lisent sûrement qu'après son verrou (une annulation de règlement concurrente rouvre une
  facture payée), et ce verrou, court et une fois par an, sérialise la confirmation avec tout geste sur ces pièces.
- **D-16 — retiré en revue P5** (repli décidé par le coordinateur ; historique ci-après). (revue P2, H-1 ; **changement de règle**, réponse provisoire soumise au décideur TVA) — **L'avoir
  corrige le compte où se trouve la TVA de la facture au moment de l'avoir.** Sans transition vivante : le compte de
  la vente, quelle que soit la date de l'avoir (vente en convenu : TVA due, rôles ordinaires ; vente en reçu : compte
  différé, C-0-21). Transition convenu → reçu vivante et avoir daté d'une année servie en reçu : rôles et compte
  différés (il solde le différé ouvert par la transition) — **admis**, alors que la fiche le refusait (AC-11).
  Autres transitions vivantes (reçu → convenu ; convenu → reçu avec un avoir daté d'une année en convenu) : refus
  `VAT_TRANSITION_POSTED_FOR_PIECE` maintenu, son message (« contre-passez-la d'abord pour pouvoir émettre un avoir »)
  reste exact pour ces seuls cas, inchangé dans les quatre locales. Écart à 87-1a : un avoir daté d'une année en reçu
  d'une vente écrite en convenu **sans** transition (avant la confirmation, ou transition contre-passée) s'écrivait en
  différé, ce qui déclarait la TVA d'une vente annulée et laissait le différé négatif (`changement_de_mode`,
  `credit_notes.rs`, commentaire faux de 87-1a corrigé ; test `t_d8_l_avoir_a_mode_change` de 87-1a réécrit). Tests
  aux totaux du formulaire et au solde des différés, dans les deux sens : `convenu_vers_recu_avoir_sans_transition_vivante`
  (avoir avant la confirmation, avoir après contre-passation), `convenu_vers_recu_gestes_sur_une_piece_transitionnee`,
  `convenu_vers_recu_avoir_date_de_l_annee_convenue`, `recu_vers_convenu_gestes_sur_une_piece_transitionnee` (avoir
  entre le 1.1.2028 et la confirmation compris). Manuel et `docs/api-external.md` alignés.
- **Sites voisins relus** (consigne du coordinateur) *(revue P2 ; la correction de l'avoir qu'il cite, D-16, est retirée en revue P5)* — gestes qui écrivent de la TVA sur une pièce créditée ou
  transitionnée : **avoir** (`credit_notes::create_credit_note`) — faux, corrigé (D-16) ; **dévalidation client**
  (`invoices::unvalidate`) — supprime l'écriture de vente, ne choisit aucun compte : juste (refus AC-11 tant que la
  transition contribue) ; **annulation fournisseur** (`supplier_invoices::cancel_in_tx`) — contre-passation recopiée
  à la date de l'achat, sur ses comptes et rôles : juste (refus AC-11 tant que la transition contribue, sinon la TVA
  est à son compte d'origine) ; **repassage en brouillon** — suppression : juste ; **solde du reste**
  (`write_off_invoice`, C-0-27) — lit les restes au grand livre (transfert, extinction) et, pour une pièce
  transitionnée reçu → convenu, le compte de la transition (AC-10) : juste ; **règlements et paiements** (87-2a,
  87-2b) — par le grand livre, jamais par le mode de l'année : justes ; **annulation de règlement, dé-rapprochement**
  — contre-passation recopiée : justes. Un seul site choisissait le compte par le mode de l'année : l'avoir.
- **AC-11, les deux sens** (revue P2, L-6) *(« le seul cas de D-16 » : retiré en revue P5 ; depuis, l'avoir est refusé sous toute transition vivante)* — refus et admission après contre-passation testés pour les quatre gestes
  dans les deux sens (tests ci-dessus) ; l'avoir est admis sans contre-passation dans le seul cas de D-16.
- **AC-14** (revue P2, L-2) — l'avertissement `TRANSITION_ENTRIES_NOT_PROPOSED` reste émis pour un changement de mode
  entre deux années dont l'une n'est pas en méthode effective (aucune transition proposée, `method_not_served`) ; test
  dans `vat_settings_tests.rs`.
- **Garde de la concordance** (revue P2, L-3) — `sources_de_la_concordance` couvre `vat_concordance_differes.rs` et
  `vat_mode_transitions.rs` ; ce dernier est l'exception déclarée de `aucune_jointure_a_un_document` (il lit les
  pièces par spécification), avec la vérification qu'il ne lit pas le grand livre de la comparaison.
- **D-17** (revue P3, M-1 et L-7) — **La contre-passation d'une écriture de transition dont la facture porte un
  avoir émis est refusée — retiré en revue P5 avec D-16 (code, clés i18n et refus supprimés ; historique ci-après)** (`409 VAT_TRANSITION_REVERSAL_BLOCKED_BY_CREDIT_NOTE`, `details { pieceKind, pieceId,
  creditNoteId, creditNoteNumber, journalEntryId }`, quatre locales) : sous D-16, l'avoir solde le différé ouvert par
  la transition ; la contre-passer déclarerait la TVA d'une vente annulée et laisserait le différé débiteur. Aucun
  chemin d'écriture juste plus simple trouvé au code (il faudrait contre-passer aussi l'avoir, qui appartient à la
  facture et ne se contre-passe pas seul). Garde dans `journal_entries::reverse_in_tx_inner` (étape 1-ter, toutes les
  contre-passations, celle du début de l'exercice suivant comprise), par
  `vat_mode_transitions::refuser_contre_passation_in` : facture `FOR UPDATE`, puis lecture verrouillante de ses avoirs
  (un avoir concurrent attend ou a commité avant ; ordre des verrous inverse de celui de l'avoir, interblocage possible
  et rejoué — revue P4, L-2). Son écriture ne compte plus pour une transition active (D-18). Test : `convenu_vers_recu_gestes_sur_une_piece_transitionnee` (refus, rien d'écrit, puis bilan nul et
  concordance sans solde différé ; le saut commenté est retiré). **Test de concurrence non écrit** (L-7) : il faudrait
  tenir un avoir à moitié écrit pendant la contre-passation, que l'API ne permet pas de suspendre.
- **AC-8, AC-11, AC-12 amendés** (revue P3, L-3) dans leur texte, marqués « amendé au développement » ; commentaires
  périmés corrigés (en-tête de `credit_notes.rs`, `vat_received::role_ordinaire`, en-tête de `vat_received_e2e.rs`).
- **L-4** : test `convenu_vers_recu_avoir_sous_transition_et_compte_differe` (compte différé désactivé → `MISSING`,
  doublé → `AMBIGUOUS`, rien d'écrit). *(Retiré en revue P5 avec D-16 : le chemin n'existe plus.)*
- **D-18** (revue P4, M-1 et M-2) — (a) **Une écriture de transition ne se modifie ni ne se supprime** (sa
  contre-passation l'était déjà, `IS_A_REVERSAL`, motif qui parle d'abord) : `409 VAT_TRANSITION_ENTRY` (garde d'écriture `modification_guard`,
  donc `PUT`, `DELETE`, attributs de ligne et lots du recodage, et l'annonce `modificationBlockedBy`), quatre locales ;
  aucun flux légitime ne le fait (table ci-dessous). L'angle mort A-5 de l'AC-8 (« elle se modifie et se supprime comme
  une écriture saisie ») est levé. (b) **L'écriture d'une facture créditée ne compte plus pour une transition « active »**
  (`transition_active_in`) : la transition se défait et se reconfirme ; la nouvelle proposition n'inclut pas la facture
  annulée, et l'avoir de D-16 reste juste. (c) La contre-passation d'une écriture déjà contre-passée rend le refus
  ordinaire avant D-17 (L-1) ; l'ordre des verrous de D-17 est l'inverse de celui de l'avoir, interblocage rejoué (L-2,
  doc corrigée). *(Revue P5 : (a) gardé et complété — D-18 vaut aussi pour le recodage des attributs de TVA de
  l'écriture et de sa contre-passation, M-1, ci-dessous ; (b) retiré avec D-16 — sans avoir sous transition vivante,
  aucune facture créditée ne porte d'écriture de transition vivante ; (c) sans objet, D-17 retiré, le test
  `contre_passation_d_une_ecriture_deja_contre_passee` gardé pour le refus ordinaire.)*
- **Repli de la revue P5** (décision du coordinateur, la série recyclant toujours : chaque MEDIUM des revues P2 à P5
  naît du correctif précédent de la règle de l'avoir) — (1) **l'avoir revient au refus simple de l'AC-11** sous une
  transition vivante, dans les deux sens (`refuser_si_transition_in`, `GesteSurPiece::Avoir`, à sa place d'avant
  D-16 dans `create_credit_note`) ; le correctif H-1 est gardé : sans transition vivante (aucune, ou contre-passée ;
  avoir avant la confirmation ou après la contre-passation), l'avoir contre-passe la vente sur ses comptes, quelle que
  soit sa date — `ChangementDeMode`, `changement_de_mode`, `lignes_de_la_vente` et la transformation en rôles
  différés de l'avoir (87-1a) sont retirés de `credit_notes.rs`, devenus sans cas. Le message et les `details`
  (`pieceKind`, `pieceId`, `journalEntryIds`) du refus décrivent cet état, inchangés. (2) **D-17 retiré** :
  `VatTransitionReversalBlockedByCreditNote`, `refuser_contre_passation_in`, son appel dans `reverse_in_tx_inner`, sa
  traduction et la clé `journal-entries-reverse-blocked-vat-transition-credited` des quatre locales ; la règle de
  `transition_active_in` qui ignorait les pièces créditées aussi. (3) **D-18 gardé et complété (M-1 de la P5)** : la
  boucle 5 bis de `line_attributes::apply_in_tx` (attributs de TVA qui changent) refuse l'écriture de transition et sa
  contre-passation (`annee_de_l_ecriture_de_transition_in`, `VAT_TRANSITION_ENTRY`), avant la garde du décompte ;
  `PATCH lines[].vat` (un rôle différé y est refusé avant, par la forme : `VAT_ROLE_DEFERRED_NOT_SUPPORTED`), recodage en lot et appariement passent tous par elle (grep des écritures de `vat_code_id`,
  `vat_role` : seul `write_attributes_in_tx` les réécrit sur une ligne existante) ; la branche « contre-passation »
  de `annee_de_l_ecriture_de_transition_in`, morte pour la garde d'écriture (`IS_A_REVERSAL` répond avant), sert ici
  (L-2 de la P5). (4) La règle de l'avoir sous transition vivante est **reportée à la story 87-7, en backlog**
  (Q-3a-4). Tests : `convenu_vers_recu_gestes_sur_une_piece_transitionnee` (l'avoir refusé, rien d'écrit, puis admis
  après la contre-passation, bilan nul, concordance sans solde différé), `recu_vers_convenu_gestes_sur_une_piece_transitionnee`
  et `convenu_vers_recu_avoir_date_de_l_annee_convenue` (refus dans l'autre sens et en année convenue),
  `convenu_vers_recu_avoir_sans_transition_vivante` (chemins H-1, formulaire et différés à zéro), `t_d8_l_avoir_a_mode_change`
  (87-1a : vente en convenu, avoir en reçu sans transition → TVA due, état juste), `ecriture_de_transition_ni_modifiee_ni_supprimee`
  (`PATCH lines[].vat` retiré et groupe changé, sur l'écriture et sa contre-passation), `ecriture_de_transition_ni_recodee_ni_appariee`
  (recodage en lot, `failed[].errorCode = VAT_TRANSITION_ENTRY`, rien d'écrit ; l'appariement, qui passe par le même
  geste, ne propose aucune paire pour une écriture de transition — elle ne porte que des lignes de TVA, sans base sur
  un compte hors TVA —, ce que le test constate) ; retirés :
  `convenu_vers_recu_avoir_sous_transition_et_compte_differe`, `reconfirmation_apres_un_avoir`. LOW de la P5 traités :
  L-1 (table : la ligne « confirmée × créditée avant » est inatteignable — l'avoir annule la facture, qui n'est plus
  proposée ; écrite), L-2 (ci-dessus), L-4 (sans objet, D-17 retiré), L-6 (sans objet pour `posted`, la règle de M-2 retirée ;
  la réaffectation d'un projet reste écrite à la table). Hors périmètre, listés au rapport : L-3 (exception de
  `aucune_jointure_a_un_document` sur tout `vat_mode_transitions.rs`), L-5 (relecture de l'audit à chaque garde).

- **D-13** — `reversed_after_date` n'est pas atteignable par l'annulation d'un paiement fournisseur (contre-passation
  datée du paiement : la paire s'annule) ; il est éprouvé par le calcul pur (`contre_passe_apres_la_date`).

- **Revue P6 — M-1 (décision du coordinateur)** — le refus de l'AC-11 vaut **dès qu'une écriture de transition de
  la pièce est vivante**, et non plus selon la somme des contributions : deux transitions vivantes qui s'annulent
  (convenu → reçu → convenu) corrigent chacune la TVA dans sa propre période ; un avoir daté de l'année du milieu
  déclarait −16,20 puis +8,10 au lieu de −8,10 puis 0 (relu au code : `transition_de_la_piece_in` rendait `None` par
  `a_un_reste()` faux). `transition_de_la_piece_in` rend les écritures vivantes dès qu'il y en a ; sans écriture
  vivante, les sources si leur contribution est non nulle (transition retouchée). Test sur trois années, totaux par
  période : `deux_transitions_vivantes_qui_s_annulent`.
- **D-19** (revue P6, M-2 ; décision du coordinateur) — **après la contre-passation, l'avoir se date au plus tôt du
  jour de la dernière contre-passation d'une écriture de transition de la facture, et la facture ne se dévalide
  plus** : `409 VAT_TRANSITION_REVERSED_FOR_PIECE`, `details { pieceKind, pieceId, reversedOn, journalEntryIds }`,
  message par geste (deux clés, quatre locales). La contre-passation est datée du jour (`CancellationDating::Today`),
  la transition du 1.1.N : un avoir daté d'avant corrigerait la TVA dans une autre période que celle où la
  contre-passation l'a rendue (relu : 2027 −16,20 et 2028 +8,10 au lieu de −8,10 et 0) ; la dévalidation supprime la
  vente à sa date, toujours antérieure, et laisserait la transition et sa contre-passation dans deux périodes. Les
  messages de `VAT_TRANSITION_POSTED_FOR_PIECE` pour l'avoir et la dévalidation disent ce chemin (avoir daté au plus
  tôt du jour de la contre-passation). `vat_mode_transitions::contre_passation_de_la_piece_in`,
  `refuser_si_contre_passee_apres_in`, appelés par `create_credit_note` (après les verrous de la facture, des
  règlements et des avoirs — L-6) et `invoices::unvalidate`. Tests au centime, période par période :
  `avoir_et_devalidation_dates_avant_la_contre_passation`, `deux_transitions_vivantes_qui_s_annulent` ; les tests des
  gestes après contre-passation datent l'avoir du jour (`AUJOURD_HUI`) et remplacent la dévalidation par un avoir.
  ⚠️ **Limite signalée en P6, traitée en remédiation P7 (D-19 étendue)** : l'**annulation d'une facture fournisseur**
  (contre-passation datée de l'achat, `CancellationDating::OriginDate`) et son **repassage en brouillon** (suppression)
  après la contre-passation d'une transition ont le même effet de période : refusés de même (`409
  VAT_TRANSITION_REVERSED_FOR_PIECE`, motif `SettlementCancelBlocker::VatTransitionReversedForPiece` annoncé par
  `cancelBlockedBy`, trois clés neuves, quatre locales) ; datés de l'achat, toujours antérieurs à la contre-passation,
  ils n'ont pas de cas admis daté du jour : le chemin est une écriture de correction datée au plus tôt de la
  contre-passation *(revue P7, M-2 : chemin complété — règlement par compte interne sur le compte de charge, qui
  clôt la facture, puis écriture codée qui corrige l'impôt préalable, tous deux datés au plus tôt de la
  contre-passation et faits avant de reconfirmer ; joué par `fournisseur_le_chemin_apres_contre_passation`)*. **D-19 restreinte aux pièces écrites en convenu** (remédiation P7, prémisse relue au code) :
  une pièce écrite en reçu (écriture d'origine à rôles différés, transition reçu → convenu) ne voit ses gestes toucher
  que des lignes différées, que le formulaire ne compte pas *(et au besoin une TVA d'importation, jamais différée, que
  la transition n'a pas touchée — précision de la revue P7, L-2)*, quelle que soit leur date ; ils ne déplacent aucune TVA
  (vérifié par période dans `recu_vers_convenu_gestes_sur_une_piece_transitionnee` : seules la transition et sa
  contre-passation y paraissent, angle mort A-7) — ils restent admis
  (`vat_mode_transitions::contre_passation_qui_deplace_in`, `origine_differee_in`). Les messages de
  `VAT_TRANSITION_POSTED_FOR_PIECE` des quatre gestes disent ce chemin. Tests :
  `fournisseur_annulation_et_brouillon_apres_contre_passation` (refus, rien d'écrit, `cancelBlockedBy`, `inputTax` au
  centime par période ; cas admis : un achat écrit en reçu, transition reçu → convenu contre-passée, annulé),
  `convenu_vers_recu_gestes_sur_une_piece_transitionnee` (`taxDue` et `inputTax` par période). ⚠️ **Question au
  coordinateur** : une facture fournisseur écrite en convenu et transitionnée ne s'annule plus jamais (même après la
  contre-passation) ; l'alternative serait de dater, pour elle seule, l'annulation du jour (`CancellationDating::Today`)
  au lieu de l'achat — exception à la Story 63-1.

 (revue P4, consigne du coordinateur ; amendée à l'état livré, revue P5)

> **Renvoi** : la règle de l'avoir sous transition vivante (D-16) est reportée à la story 87-7, en backlog. La table
> ci-dessous décrit l'état livré après le repli de la revue P5 : l'avoir est refusé sous toute transition vivante.

Pièce : facture client (l'avoir n'existe que pour elle ; une facture fournisseur suit les mêmes lignes sans la colonne
« avoir »). « Avant » / « après » : avoir émis avant ou après la confirmation de la transition. Une transition
« proposée » n'est pas écrite : elle ne change aucun compte, et se comporte comme « absente » pour les gestes.
« Écriture » : l'écriture de transition de la pièce ; « CP » : contre-passation.

**Sites qui suppriment ou modifient une écriture** (grep `DELETE FROM journal_entries`, `UPDATE journal_entry_lines`,
`delete_in_tx`, `update`, `apply_in_tx`) : `PUT /journal-entries/{id}` (`update`, garde d'écriture), `DELETE
/journal-entries/{id}` (`delete_by_id` → `delete_in_tx(…, true)`, garde), attributs de ligne — `PATCH
…/line-attributes`, recodage et appariement en lots (`line_attributes::apply_in_tx`) : le libellé et le compte
analytique passent par `modification_guard`, qui porte la garde D-18 ; les attributs de TVA par l'étape 5 bis, qui la
porte aussi depuis la revue P5 (M-1), pour l'écriture et pour sa contre-passation. Seul `write_attributes_in_tx`
réécrit les colonnes de TVA d'une ligne existante. Autres effaceurs : dévalidation, repassage en brouillon, solde
annulé, bilan d'ouverture régénéré (`delete_in_tx(…, false)` : écritures de leur pièce seulement, jamais une écriture
de transition, OD sans propriétaire) ; remise à zéro d'une installation et import d'une sauvegarde (toutes les tables,
audit compris : la transition part ou revient en entier) ; rejeu des backfills (`post_restore`, données d'avant les
migrations, aucune écriture de transition) ; réaffectation d'un projet (`project_id` seul, sans effet sur la TVA) ;
lettrage (marque seule). Clôture d'exercice : n'efface ni ne modifie rien ; début d'exercice : la contre-passation au
début de l'exercice suivant passe par `reverse_in_tx_inner`, comme toute contre-passation. **Aucun flux légitime ne
supprime ni ne modifie une écriture de transition** : la garde est inconditionnelle.

| Sens | Transition | Pièce | Avoir | CP de l'écriture | Suppression / modification / recodage TVA de l'écriture | Reconfirmation |
|---|---|---|---|---|---|---|
| convenu → reçu | absente ou proposée | non créditée | admis : TVA due de la vente (rôles ordinaires), quelle que soit sa date (H-1) ; facture annulée | — | — | — |
| convenu → reçu | absente ou proposée | créditée avant | — (un seul avoir) | — | — | la facture annulée n'est pas proposée |
| convenu → reçu | confirmée (une écriture vivante au moins, M-1 de la P6) | non créditée | refus `VAT_TRANSITION_POSTED_FOR_PIECE`, quelle que soit sa date (AC-11) | admise : TVA rendue à la TVA due, solde du différé de la pièce ramené à zéro → « CP » | refus `VAT_TRANSITION_ENTRY` (D-18) | refus `VAT_TRANSITION_ALREADY_POSTED` |
| convenu → reçu | confirmée | créditée (avant ou après) | inatteignable : créditée avant, la facture annulée n'est pas proposée ; après, l'avoir est refusé | — | — | — |
| convenu → reçu | CP entière | non créditée (ses écritures contre-passées) | admis daté au plus tôt du jour de la dernière CP : TVA due de la vente (H-1) ; daté d'avant : refus `VAT_TRANSITION_REVERSED_FOR_PIECE` (D-19) ; dévalidation, et côté fournisseur annulation et repassage en brouillon : refus D-19 (remédiation P7) | refus `ALREADY_REVERSED` (L-1 de la P4) | refus : `ENTRY_IS_REVERSED` pour l'écriture contre-passée, `IS_A_REVERSAL` pour sa CP ; recodage TVA de l'une ou de l'autre : `VAT_TRANSITION_ENTRY` | proposée de nouveau quand toutes les écritures sont contre-passées |
| reçu → convenu | absente ou proposée | non créditée | admis : compte différé de la vente (C-0-21) | — | — | — |
| reçu → convenu | absente ou proposée | créditée avant | — (un seul avoir) | — | — | non proposée |
| convenu → reçu → convenu | deux confirmées (2027, 2028) | non créditée | refus `VAT_TRANSITION_POSTED_FOR_PIECE` tant qu'une écriture est vivante, même si leur somme est nulle (M-1 de la P6) | admises | refus `VAT_TRANSITION_ENTRY` | refus `ALREADY_POSTED` |
| reçu → convenu | confirmée | non créditée | refus `VAT_TRANSITION_POSTED_FOR_PIECE` (TVA imposée sur la TVA due) | admise : différé rouvert, TVA due rendue | refus `VAT_TRANSITION_ENTRY` | refus `ALREADY_POSTED` |
| reçu → convenu | CP | non créditée | admis, quelle que soit sa date : compte différé de la vente (pièce écrite en reçu, D-19 ne s'applique pas, remédiation P7) ; dévalidation, annulation et repassage fournisseur : admis | refus `ALREADY_REVERSED` | comme ci-dessus | proposée de nouveau |
| reçu → convenu | CP, puis pièce dévalidée (ou repassée en brouillon) et revalidée, au besoin à une date en convenu | non créditée | admis : la nouvelle écriture d'origine est postérieure aux écritures de transition, qui ne la concernent pas (revue P7, L-1 ; `piece_revalidee_apres_une_transition_contre_passee`) ; dévalidation, annulation et repassage : admis | — (la transition et sa CP restent, A-7) | refus `VAT_TRANSITION_ENTRY` | selon la pièce revalidée |
| reçu → convenu | confirmée | créditée après | inatteignable (l'avoir est refusé sous la transition vivante) | — | — | — |

**Pièce réglée** (L-1 de la P5) : l'avoir refuse une facture encaissée même en partie (25-4-a), la dévalidation une
facture réglée, le repassage en brouillon une facture fournisseur payée : une pièce réglée n'atteint aucune case
« avoir » ou « dévalidation » ; sa contre-passation de transition reste permise et fausse la TVA (angle mort A-7,
AC-8). Les autres gestes sur la pièce (dévalidation, annulation et repassage fournisseur) suivent l'AC-11 dans les
deux sens : refusés tant que la transition contribue, admis après la contre-passation. La clôture et le début
d'exercice ne changent aucune case : ils n'effacent rien, et la contre-passation au début de l'exercice suivant suit la
colonne « CP ». **Tests** (chaque case qui écrit ou refuse ; formulaires et différés contrôlés) :
`convenu_vers_recu_avoir_sans_transition_vivante`, `convenu_vers_recu_gestes_sur_une_piece_transitionnee`,
`convenu_vers_recu_avoir_date_de_l_annee_convenue`, `recu_vers_convenu_gestes_sur_une_piece_transitionnee`,
`piece_creditee_avant_la_transition_sans_reste`, `ecriture_de_transition_ni_modifiee_ni_supprimee`,
`ecriture_de_transition_ni_recodee_ni_appariee`, `contre_passation_d_une_ecriture_deja_contre_passee`,
`une_seule_fois_et_empreinte_perimee`.

*(Historique : la table de la revue P4 admettait l'avoir d'une année en reçu sous une transition convenu → reçu
vivante (D-16), refusait la contre-passation de l'écriture d'une facture créditée (D-17) et ne comptait plus cette
écriture pour une transition active (D-18 b) ; retirés en revue P5.)*

### Questions produit

- **Q-3a-4** (revue P2, H-1 ; revue P3, L-5 ; revue P5) — **Compte corrigé par un avoir sous une transition
  vivante**, question au décideur TVA pour la story 87-7 (en backlog). État livré : l'avoir est **refusé** sous toute
  transition convenu ↔ reçu vivante (contre-passer d'abord la transition) ; sans transition vivante, il contre-passe la
  vente sur ses comptes (H-1). Question : l'avoir doit-il, sous une transition vivante, corriger le compte où se trouve
  la TVA de la facture au moment de l'avoir (réponse provisoire D-16 des revues P2 à P4, retirée en P5 : compte
  différé pour une transition convenu → reçu et un avoir de l'année en reçu), et alors que deviennent la contre-passation
  de l'écriture de transition d'une facture créditée (D-17, retiré) et le calcul de la transition active (D-18 b,
  retiré) ? D-16, D-17 et D-18 b se soumettent ensemble ; la garde D-18 a (écritures de transition ni modifiables, ni
  supprimables, ni recodées) est livrée.
  Soumise au décideur TVA par le coordinateur (registre). Q-3a-1 confirmée par C-0-28, Q-3a-2 et Q-3a-3 tranchées par la
  fiche.
  **Complément (décision de l'orchestrateur, 2026-12-24)** : l'annulation d'une facture fournisseur écrite en convenu
  et transitionnée, datée du jour (`CancellationDating::Today`, exception à la Story 63-1) au lieu de l'achat, est une
  alternative versée à 87-7 avec Q-3a-4 ; 87-3a garde le refus D-19, avec l'écriture de correction comme chemin.
- **Décisions de l'orchestrateur du 2026-12-24 (remédiation P7)** — (a) **D-19 restreinte aux pièces écrites en
  convenu** : acceptée sous réserve de la revue P7, qui en refait la preuve au code geste par geste (une pièce écrite en
  reçu n'a que des lignes différées, que le formulaire ne compte pas ; aucun geste ne doit pouvoir y déplacer de TVA,
  y compris après un paiement partiel qui a transféré une part vers la TVA due). (b) **Pas d'annulation datée du jour**
  dans 87-3a (voir le complément de Q-3a-4).

### Gates exécutés (relevés aux journaux `kesh-gate-logs/epic-tva/epic-87/e873a/`)

- `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -D warnings` vert (`clippy5`, au
  dernier commit de code `80ff14de9`).
- nextest ciblées : `cible1` (3087 tests, 11 rouges : compteurs de registres et tests montés, corrigés), `cible2`
  (776, 3 rouges, corrigés), `cible3` (53, 1 rouge, corrigé), `cible4` (vert), `cible5` (1208 passés).
- **nextest complète** (dépôts `kesh-db` touchés) au dernier commit de code `80ff14de9` : **10075 passés, 38
  ignorés** (`final2`, profil ci) ; la première (`final`, au commit `210abb73d`) avait rendu 4 rouges (gardes
  `arrondi_centime_garde`, `services_motif`, `lexique_sondes`, et D-10), corrigés par `80ff14de9`.
- Vitest ciblé des gardes i18n et des écrans concernés (`i18n-keys`, `i18n-repli-divergent-actif`,
  `i18n-entrees-a-variables`, `invoice-cancel`, `supplier-invoice-unvalidate`, `vat-settings-labels`,
  `VatFormScreen`) : vert, sept fichiers (`vitest3`). Aucun fichier du frontend touché : ni `front.sh`, ni E2E, ni
  capture (story serveur, aucun contrôle visible).

### Mutations jouées (script `kesh-gate-logs/epic-tva/epic-87/87-3a/mutations.py`)

M1 (part sur le TTC entier) → 2 rouges ; M2 (transition non inversée) → 4 rouges ; M5 (refus de l'avoir retiré) →
`gestes_refuses_sur_une_piece_transitionnee` *(annoté en revue P6, L-13 : nom de test erroné, aucun `fn` de ce nom ; le test rouge était `convenu_vers_recu_gestes_sur_une_piece_transitionnee`, rejoué rouge en revue P5)* ; M8 (`year_not_started` retiré) → `pas_de_confirmation_avant_le_premier_janvier` ;
M9 (branche large) → `motif_d_indisponibilite_dans_l_ordre` ; M10 (reste négatif dans `openPieces`) → `reste_negatif` ;
M11 (un seul compte de TVA) → `convenu_vers_recu_deux_comptes_de_tva_d_origine` ; M13 (`codee` non lu) →
`recu_vers_convenu_non_codee_et_codee_a_reste_vide` ; M14 (rôle `tax_deferred` gardé) →
`recu_vers_convenu_escompte_sur_le_compte_de_la_transition`. Revue P1 : M7 (`FOR UPDATE` des factures client retiré)
→ `concurrence`, `concurrence_fournisseur` ; M7b (celui des factures fournisseur) → `concurrence_fournisseur` ; M4
(empreinte calculée avant le verrou des pièces) → `concurrence`, `concurrence_fournisseur` (les tests de concurrence
attendent désormais la `POST` par une sonde `PROCESSLIST`, non par un délai). Revue P2 : M12 (compte exigé pour un lot
sans part imposée) → `convenu_vers_recu_seuls_codes_sans_impot`, `recu_vers_convenu_seuls_codes_sans_impot_n_exige_aucun_compte`
et, en intégration, `seuls_codes_sans_impot` ; M7 rejouée : rouge par l'assertion (`201` au lieu du `409`), la sonde ne
panique plus. Revue P3 : M3 (contre-passations retirées des sources) → cinq tests rouges ; M6 (`reversed_after_date`
retiré) → `contre_passe_apres_la_date` ; M5 de 87-1a (l'avoir recopie toujours la vente) → quatre tests rouges ; M21 de
87-1a, rejouée sous sa forme la plus proche (la branche d'origine n'existe plus : l'avoir d'une vente reçue sans
transition refusé) → sept tests rouges, `t_d8_l_avoir_a_mode_change` compris ; MP3 (refus de la contre-passation
retiré) → `convenu_vers_recu_gestes_sur_une_piece_transitionnee`. Revue P4 : MD18a (garde D-18 retirée) →
`ecriture_de_transition_ni_modifiee_ni_supprimee` ; MD18b (facture créditée recomptée active) →
`reconfirmation_apres_un_avoir` ; ML1 (refus D-17 avant « déjà contre-passée ») →
`contre_passation_d_une_ecriture_deja_contre_passee`. M9b sans objet dans l'état (a) de l'AC-19. Revue P5 (repli) : M5-1a, M21-1a, MP3, MD18b et ML1
retirées avec le code qu'elles mutaient (D-16, D-17, D-18 b) ; M5 rejouée (refus de l'avoir neutralisé) →
`convenu_vers_recu_gestes_sur_une_piece_transitionnee`, `convenu_vers_recu_avoir_date_de_l_annee_convenue`,
`recu_vers_convenu_gestes_sur_une_piece_transitionnee` ; MD18a rejouée → `ecriture_de_transition_ni_modifiee_ni_supprimee` ;
MD18v (garde D-18 du recodage de la TVA neutralisée) → `ecriture_de_transition_ni_modifiee_ni_supprimee`,
`ecriture_de_transition_ni_recodee_ni_appariee`. Revue P6 : MP6a (critère de la somme rétabli) →
`deux_transitions_vivantes_qui_s_annulent` ; MP6b (D-19 neutralisé) → cinq tests rouges, dont
`avoir_et_devalidation_dates_avant_la_contre_passation` ; MP6c (D-19 pour l'avoir seul, la dévalidation admise) →
trois tests rouges ; M5 et MD18v rejouées, rouges. Remédiation P7 (consignées en revue P7, L-6) : MP7a (annonce et
refus de l'annulation fournisseur retirés), MP7b (refus du repassage en brouillon retiré), MP7c (critère « écrite en
reçu » retiré), chacune deux tests rouges (`87-3a/mutations-remed7.out`). Revue P7 : MP8a (base déclarée réincluse
dans les parts de la transition) et MP8b (écriture d'origine postérieure non écartée) — relevé à
`87-3a/mutations-remed8.out` ; l'outil remet désormais au présent la date de modification du fichier restauré
(`os.utime`), pour que cargo ne garde pas le binaire muté.

### File List

Neufs : `crates/kesh-core/src/accounting/vat_mode_transition.rs`, `vat_mode_transition_tests.rs`,
`vat_concordance_differes.rs`, `vat_concordance_differes_tests.rs` ; `crates/kesh-db/src/repositories/vat_mode_transitions.rs` ;
`crates/kesh-api/src/services/transition_tva.rs`, `crates/kesh-api/src/routes/vat_mode_transitions.rs`,
`crates/kesh-api/tests/vat_mode_transitions_e2e.rs`.
Modifiés : `kesh-core` (`accounting/mod.rs`, `vat_concordance.rs`, `vat_form.rs`, `vat_form_tests.rs`,
`vat_settings.rs`, `vat_settings_tests.rs`, `vat_transfert.rs`) ; `kesh-db` (`errors.rs`, `repositories/mod.rs`,
`credit_notes.rs`, `invoices.rs`, `supplier_invoices.rs`, `invoice_settlements_write.rs`, `vat_transfert.rs`,
`vat_recoding.rs`, `tests/invoice_settlement.rs`, `tests/lexique_sondes.rs`) ; `kesh-api` (`errors.rs`, `lib.rs`,
`audit_labels.rs`, `routes/mod.rs`, `services/mod.rs`, `services/concordance_tva.rs`, `services/vat_xml_tests.rs`,
`tests/audit_route_registry.rs`, `tests/vat_concordance_e2e.rs`, `tests/vat_form_e2e.rs`, `tests/vat_received_e2e.rs`,
`tests/services_motif.rs`) ; `kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` ; `docs/api-external.md` ;
`docs/manual/fr/chapitres/utilisateur/{rapports-comptables,facturation,factures-fournisseurs-et-paiements}.tex`,
`docs/manual/fr/chapitres/administration/securite.tex` (compte du registre des routes : 191 des 199) ; cette fiche.

## Notes de version

- **Changement de mode convenu ↔ reçu** : Kesh propose, pour l'année du changement, les corrections de l'art. 106 OTVA
  sur les créances et dettes ouvertes (`GET /api/v1/vat-transitions/{year}`) et les écrit une fois confirmées (une
  écriture par pièce, datée du 1er janvier, `POST`) ; la concordance de la TVA rapproche le solde des comptes différés
  des pièces ouvertes. ⚠️ Refus neuf `409 VAT_TRANSITION_POSTED_FOR_PIECE` sur la dévalidation, l'annulation et
  le repassage en brouillon d'une pièce transitionnée, et sur son avoir, dans les deux sens, dès qu'une écriture de
  transition de la pièce est vivante (contre-passer d'abord sa transition) ; ⚠️ refus neuf `409
  VAT_TRANSITION_REVERSED_FOR_PIECE` : après la contre-passation, l'avoir se date au plus tôt du jour de la
  contre-passation, et la facture ne se dévalide plus (émettre un avoir) ; une pièce
  de l'ancienne année validée après la confirmation reste hors de la transition (valider les pièces de l'ancienne
  année avant de confirmer) ; l'avertissement
  `TRANSITION_ENTRIES_NOT_PROPOSED` n'est plus émis pour un changement de mode entre deux années en méthode effective
  (il l'est toujours pour un changement de méthode, et de mode hors méthode effective). ⚠️ **Le formulaire, la liste des
  périodes, le XML (`formOfReporting = 2`) et le dépôt servent désormais une année en contre-prestations reçues en méthode effective** :
  `409 VAT_FORM_UNAVAILABLE` avec `reason = consideration_not_served` n'est plus rendu pour elle (la TDFN et le taux forfaitaire en reçu restent refusés) ; la confirmation d'une
  transition est refusée avant le 1er janvier de l'année (`409 VAT_TRANSITION_NOT_YET_DUE`). La confirmation incrémente la
  `version` de chaque pièce corrigée : un client de l'API qui détient l'ancienne version reçoit `409
  OPTIMISTIC_LOCK_CONFLICT` et relit. ⚠️ **L'avoir d'une vente écrite en convenu, daté d'une année en
  contre-prestations reçues, sans transition, corrige la TVA due**. Une écriture de
  transition ne se modifie ni ne se supprime, et son code TVA ne se change pas, ni celui de sa contre-passation (`409
  VAT_TRANSITION_ENTRY`, aussi par élément dans les lots du recodage et de l'appariement) : elle se contre-passe.

## Change Log

- 2026-12-10 — Fiche créée (agent de fiche, mode non interactif ; même agent que 87-2a et 87-2b, fiches tenues
  cohérentes). Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B). Décompte avant remédiation : **0 CRITICAL, 1 HIGH, 3
  MEDIUM, 8 LOW** ; les MEDIUM+ viennent de la **fiche d'origine** (aucun recyclage : c'est la première passe).
  HIGH : la levée de `ConsiderationNotServed` (C-0-10, formulaire, XML, dépôt) n'était nulle part — ni AC, ni test, ni
  note de version — alors que 87-1a, 87-1b et 87-3b la renvoient à cette story (volet F ajouté : AC-19, AC-20, C-3a-11,
  mutation M9). MEDIUM : (1) le verrou des pièces n'était qu'aux Dev Notes, hors AC et sans test : un règlement
  concurrent pouvait laisser la TVA retirée au 1.1.N jamais redéclarée (AC-7 étape 3, AC-5 `verrouiller`, test de
  concurrence, M7, C-3a-13) ; (2) confirmation possible avant le 1.1.N, d'où un règlement de décembre qui transférait la
  TVA une seconde fois (blocker `year_not_started`, `409 VAT_TRANSITION_NOT_YET_DUE`, test à horloge injectée, M8,
  C-3a-12) ; (3) AC-13 : `openPieces` comptait les restes négatifs alors que `negative_remaining` les listait en écart,
  d'où un invariant `difference = Σ écarts` faux sur un état légitime (partie négative exclue d'`openPieces`, test, M10,
  C-3a-14). LOW remédiés : retrait de la TVA du compte de la ligne d'origine et aide d'inversion nommée (AC-2) ;
  empreinte : forme canonique dans le cœur, SHA-256 dans `kesh-api` (le cœur n'a pas `sha2`, AC-4) ; AC-14 réécrit pour
  les deux états de 86-8 (absente : restreint à la méthode, C-0-10 ; fusionnée : jamais émis) ; angle mort A-7
  (contre-passer une transition après des règlements), A-8 (nature structurelle du rapprochement), A-9 (concordance
  annuelle sans bloc) ; `blockers` non exhaustifs écrit ; renvoi « AC-17 » devenu « § Tests prescrits » ; coût
  d'une lecture d'audit par reste de pièce nommé ; dérogation de splitting : non couverte par C-0-13, onzième story si
  découpée (arbitrage de l'orchestrateur). Q-3a-1 (chiffre 235) : motivée au code et à l'art. 106 OTVA, reste à
  confirmer sur le formulaire de l'AFC. Statut laissé `drafted` (une passe de plus : HIGH et MEDIUM rendus).
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle A), sur la remédiation de la P1 (`21bae58b8`). Décompte
  avant remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW** ; les deux MEDIUM viennent d'une **remédiation de la P1**
  (recyclage). MEDIUM : (1) AC-2 — le retrait de la TVA « du compte de la ligne `tax` d'origine » (LOW de la P1) ne se
  réalisait pas avec `lignes_de_transfert(transfert, cote, compte_tva_id, premier_groupe)` de 87-2a, qui ne prend
  qu'un compte : un appel par compte d'origine, groupes continus (C-3a-15, test, M11) ; (2) AC-19 (HIGH de la P1) —
  inventaire incomplet des tests qui attendent le refus : `vat_form_e2e.rs:428-432` (liste de 2028), `:434-436` (chaque
  motif de `ALL` rendu par une route, contraire au maintien de la variante dans `ALL` sans règle écrite) et
  `vat_concordance_e2e.rs:773` (concordance d'une période), et la concordance d'une période absente des consommateurs
  (`services/concordance_tva.rs:45`) : ajoutés, maintien dans `ALL` motivé par la garde G33 (C-3a-11), grep
  d'inventaire à l'étape 0. LOW remédiés : dérogation de splitting mise au fait de la décision du mainteneur (C-0-13 :
  une seule story) ; reprises croisées appliquées (accesseur `vat_account_for_transfer` nommé à l'AC-10 et aux
  blockers ; `restes_de_la_piece_in_tx` appelée seulement pour un reste dû positif, AC-5) ; blockers des comptes de TVA
  conditionnés au côté des pièces proposées ; horloge de `year_not_started` citée (`kesh-core/src/horloge.rs`,
  `poignees.rs:62`) ; chemin et lignes de `services/vat_xml_tests.rs:238-244` unifiés ; service de la concordance cité
  à son vrai site (`services/concordance_tva.rs:36`, non `rapports.rs`) ; angle mort **A-10** (pièce de `N − 1` validée
  après la confirmation : hors transition, sans double ni perte, période décalée) à l'AC-12, au manuel (AC-17) et aux
  notes de version. Vérifiés au code et justes : `vat_form.rs:337,346,357,398-412,406-408`, `formulaire_tva.rs:125,255`,
  `concordance_annuelle.rs:153`, `errors.rs:2772`, `vat_xml.rs:685-688`, `vat_returns.rs:339`, `depots_tva.rs:865`,
  `vat_settings.rs:1010-1016,644,692`, `sha2` absent de `kesh-core`, rang 6 par le rôle du compte
  (`vat_lines.rs:560-575`) ; `openPieces` restes positifs : invariant recalculé sur les quatre genres, juste. Statut
  laissé `drafted` (MEDIUM rendus : une passe de plus).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C), sur la remédiation de la P2 (`04c09914b`). Décompte
  avant remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 2 LOW**. MEDIUM : (1) recyclage de la P2 — AC-2 et C-3a-15
  écrivaient « un appel par compte d'origine » et « les parts sans impôt passent dans le premier appel », qui ne rend
  rien pour une pièce sans aucune part imposée (codes sans impôt seuls) : ses parts sans impôt n'étaient écrites nulle
  part, `lignes_de_transfert` de 87-2a (AC-8) prenant un compte de TVA sans le rendre facultatif. Remédié : un appel
  sans compte de TVA pour une telle pièce (AC-2, C-3a-15), exigence faite à 87-2a (Dépendances), test unitaire ajouté
  aux tests prescrits ; (2) reprise croisée de 87-2b (P2) non appliquée à AC-13 : la concordance doit ajouter elle-même
  les écritures de paiement fournisseur, sinon chaque facture fournisseur payée en reçu sort en
  `closed_piece_remaining` ; appliquée. LOW remédiés : le qualificatif « pour `RecuVersConvenu` seulement » ne portait
  que sur `vat_recoverable_account_missing` (AC-6), `vat_payable_account_missing` est désormais dans la même phrase ;
  inventaire de l'AC-19 complété par `vat_form_tests.rs:262-272` (liste des quatre motifs, juste sans changement).
  Vérifiés au code et justes : `vat_form_e2e.rs:428-436`, `vat_concordance_e2e.rs:773`, `concordance_tva.rs:36,45`,
  `vat_form.rs:337,346,357,398-412` (branche `:406-408`), `services/vat_xml_tests.rs:238-244`, `errors.rs:2772`,
  `VatFormScreen.svelte:601`, `vat-form-labels.ts:74`, `textes_coherents.rs:5565` (G33), « 8,1 % » dans les deux
  exemples. Statut laissé `drafted` (MEDIUM rendus : une passe de plus).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B), sur la remédiation de la P3 (`aea2cdc53`). Décompte
  avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW**. MEDIUM (recyclage : suite de la remédiation de la P3, qui
  rend le compte de TVA facultatif pour une pièce sans part imposée sans en tirer les conséquences aux blockers) : les
  blockers de comptes de l'AC-6 exigeaient un compte de TVA dès qu'une pièce « de son côté » était proposée, et les deux
  blockers du compte différé n'avaient ni condition de côté ni condition de part imposée — une société dont les pièces
  ouvertes n'ont que des codes sans impôt (ou n'ont qu'un côté) se voyait refuser la transition pour un compte que 87-2a
  ne lit pas (AC-10 : « seulement si une part `Encaissee` imposée existe ») ni que `ConvenuVersRecu` n'écrit (la base
  sans impôt reste sur son compte, C-0-4). Remédié : conditions « pièce à part imposée » et « par côté » à l'AC-6, au
  bras `RecuVersConvenu` de l'AC-2 et à C-3a-15 ; test d'intégration « seuls codes sans impôt », mutation M12 (la
  dérogation de splitting passe à M1 à M12). LOW remédiés : phrase de l'AC-13 coupée par l'insertion de la P3 (« bornée
  par `company_id`. La concordance ajoute… dans le même instantané ») rétablie ; rattachement des paiements fournisseur
  précisé (`settlement_journal_entry_id`, unité d'un paiement groupé, contre-passation, `reversed_after_date`) avec son
  test ; ligne de l'AC-2 renvoyée à la ligne ; notes de version : retrait du « repassage en brouillon » omis (liste de
  l'AC-15), indentation, « pièces de l'ancienne année ». Vérifiés au code et justes : `vat_form.rs:337,346,357,
  398-412` (branche `:406-408`), `vat_form_tests.rs:262-272,300-320`, `vat_form_e2e.rs:428-436`,
  `vat_concordance_e2e.rs:773`, `concordance_tva.rs:36,45`, `vat_xml_tests.rs:238-244`, `errors.rs:2772` ; inventaire
  `grep` de `ConsiderationNotServed` : aucun site de test Rust hors ceux de l'AC-19 ; chiffres des deux exemples
  (51,03 ; 629,97 ; 40,50 ; total 81) recalculés, justes ; « 8,1 % » partout, aucun formulaire ni dialogue (fiche
  serveur). Reprises croisées de 87-3a : toutes appliquées. Statut laissé `drafted` (MEDIUM rendu : une passe de plus).
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle A), sur la remédiation de la P4 (`6c6b3c3bb`) et les reprises
  croisées. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 2 LOW**. MEDIUM (1) — fiche d'origine, rendu
  visible par la remédiation de la P4 (qui conditionne les blockers de comptes au **contenu** de la proposition) :
  `ComptesCibles` n'était défini nulle part, et rien ne disait ce que la `GET` sert quand un compte exigé manque (les
  lignes en ont besoin) ni quel refus rend la `POST` (l'AC-7 n'en citait aucun pour les blockers de comptes). Remédié :
  `ComptesCibles` à comptes résolus facultatifs et `comptes_requis` (AC-1), empreinte à compte absent `-` (AC-4), lignes
  sans compte à `null` (AC-6), étape 4-bis de la `POST` par les codes existants de 87-1a et 87-2a (aucun code neuf),
  C-3a-16, test. MEDIUM (2) — fiche d'origine (reprises de 87-3b P1 et arbitrage de l'orchestrateur, déclarées
  « toutes appliquées » par la P4 sans l'être) : `posted` servi quel que soit `reason`, signe des `totals` écrit,
  `openPieces` et `difference` placés dans `accounts[]`, renvoi « AC-7 de 87-3b » devenu « AC-8 » (AC-14), sous-section
  `\label{sec:recu-transition}` posée et lignes `:561` et `:579` du chapitre revendiquées, chemin complet du chapitre
  (AC-17) ; tests de la vue. LOW remédiés : `DESIGNATED_ACCOUNT_WRONG_TYPE` ajouté aux refus vus seulement au `POST`
  (AC-6). LOW non remédié (hors fiche) : 87-3b doit afficher une ligne à compte `null` (À reprendre ailleurs). Vérifiés
  justes : remédiation de la P4 (blockers conditionnés à la part imposée et au côté, bras `RecuVersConvenu`, C-3a-15,
  test « seuls codes sans impôt », M12) contre 87-2a AC-8 (`compte_tva_id: Option<i64>`, l. 186-199) et 87-1a AC-4
  (choix du compte différé « pour chaque rôle demandé », l. 144) ; rattachement fournisseur de l'AC-13
  (`supplier_invoices.settlement_journal_entry_id`, migration `20260628000001`, l. 47) ; codes
  `CONFIGURATION_REQUIRED` (`errors.rs:8820-8829`) et `DesignatedAccountsWrongType` (`:8641`) ; « 8,1 % » partout,
  aucun formulaire ni dialogue (fiche serveur). Statut laissé `drafted` (MEDIUM rendus : une passe de plus).
- 2026-12-10 — **Validation P6** (passe ciblée (P6), modèle C), sur la remédiation de la P5 (`abc60119a`) et les reprises
  croisées. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW**. MEDIUM — fiche d'origine, non recyclage de
  la P5 (la P5 n'a fixé la forme des refus de la `POST` que pour les blockers de comptes) : `not_registered_at_date` et
  `fiscal_year_unavailable` n'avaient aucun refus de la `POST`, alors que « chacun = un refus que le POST rendrait »
  (AC-6). Remédié : étape 2 (`not_registered_at_date` → `400 VAT_TRANSITION_NOT_APPLICABLE`, `details { reason }`),
  étape 5 (`400 FISCAL_YEAR_INVALID`, `409 VAT_PERIOD_FILED`), C-3a-17. LOW — recyclage de la P5 : empreinte (AC-4) sur
  les comptes que `comptes_requis` exige, et non sur tous les `ComptesCibles` (une empreinte sensible à un compte jamais
  lu) ; AC-17 : la sous-section est posée au même niveau que `sec:recu-tva` de 87-1b, et non « dans le sous-chapitre ».
  LOW — reprises croisées appliquées : Dépendances 87-2a (`ComptesTva` non employé, `RestesDifferes` vide ≠ reste nul) ;
  AC-2 (pièce « sans reste différé » = `restes` vide ou nul) ; forme `details { rejected: [...] }` du refus
  `DESIGNATED_ACCOUNT_WRONG_TYPE` (87-2a AC-12, AC-7 étape 4-bis) ; `entryDate` servi dans tous les cas (AC-6, reprise de
  87-3b P2). Vérifiés au code et justes (`grep -nF`) : `DESIGNATED_ACCOUNT_WRONG_TYPE` (`crates/kesh-db/src/errors.rs:3467`,
  variante `DesignatedAccountsWrongType` `:2080`, mappage `crates/kesh-api/src/errors.rs:8641`) ; `CONFIGURATION_REQUIRED`
  (`crates/kesh-api/src/errors.rs:8824`) ; `FiscalYearInvalid` (`crates/kesh-db/src/repositories/journal_entries.rs:4846`) ;
  `VatPeriodFiled` (`crates/kesh-db/src/errors.rs:2886`) ; `VAT_DEFERRED_ACCOUNT_MISSING` et `…_AMBIGUOUS` (87-1a AC-12) ;
  `sec:recu-tva` (87-1b) ; `:561` et `:579` de `rapports-comptables.tex` (texte lu) ; AC-8 de 87-3b (l. 211). Reprises
  87-3a relues contre la fiche : appliquées après cette passe. Statut laissé `drafted` (MEDIUM rendu : une passe de plus).
- 2026-12-10 — **Validation P7** (passe ciblée (P7), modèle B), sur la remédiation de la P6 (`5d3c080a1`) et les reprises
  croisées. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW**. MEDIUM — recyclage des P5 et P6 :
  `forme_canonique(&Proposition)` (AC-4) devait écrire le sens, la date et les comptes exigés, que la `Proposition` ne porte
  pas ; la signature prend désormais `sens`, `date` et `&ComptesCibles`, et n'écrit que les comptes que `comptes_requis`
  exige (test : un compte non exigé ne change pas la chaîne). LOW — recyclage de la P6 : `fiscal_year_unavailable` et
  `period_filed` annoncés comme refus de la `POST` alors qu'une proposition vide rend `200` (AC-7 étape 4) : ces deux
  blockers ne sont rendus que pour une proposition qui porte une pièce, `not_registered_at_date` toujours (AC-6, C-3a-17) ;
  ordre des refus de l'étape 2 écrit (`reason`, puis `not_registered_at_date`, puis `year_not_started`) ; recherche de
  l'exercice du 1.1.N nommée (`find_open_covering_date` puis `FiscalYearInvalid`, patron de `credit_notes.rs:643` : la
  ligne `journal_entries.rs:4846` citée en P6 est celle de la contre-passation, non de la création) ; tests des refus de la
  `POST` pour les trois blockers ajoutés ; message de `vat-transitions-not-applicable` par valeur de `details.reason`
  (AC-16). Vérifiés au code (`grep -nF`) : `create_in_tx` reçoit `fiscal_year_id` (`journal_entries.rs:535-541`),
  `FISCAL_YEAR_INVALID` (`kesh-api/src/errors.rs:8812-8816`), `DbError::FiscalYearInvalid` (`kesh-db/src/errors.rs:3083`,
  `:3560`) ; `sec:recu-tva` sous `\subsection{Paramètres TVA}` (87-1b AC-11, `rapports-comptables.tex:494`) : niveau
  `\subsubsection` juste. Reprises croisées de 87-3a : toutes déjà appliquées. Statut laissé `drafted` (MEDIUM rendu).

- 2026-12-10 — **Validation P8** (passe ciblée (P8), modèle A), sur la remédiation de la P7 (`021757350`) et les reprises
  croisées. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**. Remédiations de la P7 vérifiées justes
  au code (`grep -nF`) : `fiscal_years::find_open_covering_date(tx, company_id, date)` (`fiscal_years.rs:1016`, lecture
  `FOR UPDATE` l. 1021) suivi de `.ok_or(DbError::FiscalYearInvalid)` (`credit_notes.rs:641-643`) ; `create_in_tx(tx,
  fiscal_year_id, …)` (`journal_entries.rs:535-541`) ; `VatPeriodFiled` rendu par `create_in_tx` pour une écriture à
  ligne codée (`journal_entries.rs:3139-3142`), ce que sont toutes les lignes d'une transition ;
  `find_current_for_period` (`vat_returns.rs:744`) ; signature de `forme_canonique` cohérente avec `ComptesCibles` et
  `comptes_requis(sens, &Proposition)` (AC-1) ; blockers `fiscal_year_unavailable`/`period_filed` à pièce seulement, en
  accord avec l'étape 4 (proposition vide → `200` avant l'étape 5) et C-3a-17 ; ordre de l'étape 2. LOW remédiés : (1)
  AC-4 disait encore « tout … compte … changé la change », contraire au compte non exigé sans effet — écrit « compte de
  part, compte exigé », et un compte non exigé ne la change pas ; (2) l'ordre des verrous (rejeu, AC-7) omettait
  l'exercice du 1.1.N, désormais lu `FOR UPDATE` à l'étape 5 — ajouté, avec le risque d'interblocage couvert par le
  rejeu ; (3) le test de `forme_canonique` (fonction pure de `kesh-core`) était rangé dans les tests d'intégration de
  `kesh-api` — déplacé aux tests unitaires et précisé ; le cas « aucun exercice, proposition vide » vérifie aussi que la
  `GET` ne rend pas `fiscal_year_unavailable`. Valeurs grepées dans la fiche (`compte non exigé`, `fiscal_year_unavailable`,
  `forme_canonique`, `find_open_covering_date`) : aucune copie contraire. Reprises croisées de 87-3a : toutes appliquées ;
  « 8,1 % » conforme ; fiche serveur, sans formulaire ni dialogue. **Aucun finding au-dessus de LOW : statut passé à
  `ready-for-dev`.**
- 2026-12-17 — **Étape 0 du développement : réalignement sur les Epics 104 et 85** (branche de l'epic après les fusions
  `8fc4dc290` et `a3e000764` ; rapport de relecture `etape0-relecture-2b-3a-3b`, hors dépôt ; chaque point vérifié au
  code, ligne lue). Décisions de l'orchestrateur du 2026-12-17 appliquées sans être reposées (transitions de méthode
  hors epic, TDFN en reçu refusée, aucun numéro d'epic dans un nom). Points appliqués : **3a-H1 (HIGH)** — AC-19 : la
  branche `ConsiderationNotServed` (`vat_form.rs:406-408`, lue) est **resserrée** à une méthode non effective en reçu,
  non retirée ; la TDFN en reçu rend `MethodNotServed` tant que l'Epic 86 n'est pas fusionné (le test prescrit reste
  juste) et `ConsiderationNotServed` après 86-5a1 (AC-2 de sa fiche) ; consigne d'intégration, tests, M9/M9b, AC-15,
  C-3a-11, notes de version, en-tête. **3a-M1 (MEDIUM)** — art. 107 OTVA : `transition_art_107` → `transition_de_methode`,
  `net_tax_rate_epic_86` → `method_not_served` (C-3a-18 neuf ; issue de suivi à ouvrir par l'orchestrateur) ; AC-1,
  AC-3, AC-6, tests, Dépendances. **3a-M2 (MEDIUM)** — AC-10 : le compte de TVA due du solde après reçu → convenu se lit
  sur la ligne `tax` du code de l'écriture de transition (`sources_de_transition`), non dans les réglages
  (`write_off_invoice` lit sur la vente depuis 85-1, `invoice_settlements_write.rs:614-623`, lus) ; place du choix entre
  `sale_vat_lines` et `apparier_par_taux` / `apparier_par_code` ; tests. **3a-M3 (MEDIUM)** — AC-2 reçu → convenu : pièce
  non codée (registre 85 C-0-4) rendue `ignored: not_coded`, non absente. **3a-M4 (MEDIUM)** — AC-11, AC-16 :
  consommateurs frontend des motifs inventoriés (`invoice-cancel.ts` `never` `:117`, `+page.svelte:1567`,
  `supplier-invoice-unvalidate.ts`, miroirs de `SettlementCancelBlocker`), traités par 87-3b. **3a-L1 (LOW)** — AC-13 :
  `settlement_entries` (104-2, `vat_concordance.rs:468`), même `ReadSnapshot`, place de `deferredAccounts`,
  `ROLES_LUS`, écritures de décompte sans ligne différée (`DocumentKind::VatReturn`). **3a-L2 (LOW)** — AC-7 étape 1 et
  Dev Notes : sentinelle de la société en tête (`vat_returns.rs:17-35`, lu). **3a-L3 (LOW)** — lignes citées
  réalignées (`errors.rs:3235`, `concordance_tva.rs:44`/`:53`, `vat_settings.rs:1057-1059`, `credit_notes.rs:~561`,
  `invoices.rs:1874`, `vat_xml.rs:716-718`, `fiscal_years.rs:1016`, manuel `:564`/`:585`). **3a-L4 (LOW)** — 86-8 sortie :
  AC-14 réduite à un état (condition `r.method != p.method`), Contexte, Dépendances, T0. Point écarté : aucun. Report
  hors fiche : le fichier d'epic nomme encore « (et 86-8) » parmi les porteurs de fichiers communs (l. ~155). Grep du
  symptôme (`net_tax_rate_epic_86`, `transition_art_107`, `86-8`, `n'est plus rendu`, `vat_account_for_transfer` à
  l'AC-10) dans la fiche et dans 87-2b, 87-3b : seules restent les entrées historiques du Change Log et les mentions
  réécrites ; 87-3b aligné dans le même commit. Statut inchangé : `ready-for-dev`.
- 2026-12-17 — **Étape 0 : remédiation de la passe ciblée P1** (rapport `87-3a-etape0-ciblee-p1`, hors dépôt : 0
  CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW ; chaque point vérifié au code, ligne lue). Points appliqués : **F1 (MEDIUM)** —
  AC-10 : la transition remplace le **compte et le rôle** de chaque ligne rendue par `sale_vat_lines`
  (`apparier_par_code` écrit `premiere.vat_role`, `invoice_settlements_write.rs:1309` ; `is_tax()` vrai pour
  `TaxDeferred`, `vat_lines.rs:79-81` ; formulaire `is_deferred()`, `vat_form.rs:992`, `:1237`, `:1564`) ; test « rôle
  écrit `tax`, 235 », mutation M14. **F2 (MEDIUM)** — AC-1 : `PieceOuverte.codee` (rôles différés compris), `ventes`
  non vide en convenu seulement ; AC-2 et AC-5 lisent `codee` ; cas unitaire et d'intégration (`ignored: not_coded`
  en reçu → convenu), mutation M13. **F3 (MEDIUM)** — porte sur 87-2a (AC S2, l. 304-306, « compte de TVA due des
  réglages ») : non touchée ici, signalée au coordinateur. **F4** — AC-10 : écriture retenue = `reverses_entry_id IS
  NULL` et contre-passée par aucune autre ; vide ou ambiguë → `SALE_VAT_NOT_FOUND` ; test « contre-passée puis
  reconfirmée ». **F5** — lignes réalignées (`concorder` `:739`, `rapports.rs:1034`, `lib.rs:1535`, `:776`,
  `:1532-1557`, `credit_notes.rs:826-828`, `vat_form.rs:992`/`:1237`/`:1564`/`:1690`/`:1483`, `messages.ftl:6003`,
  `depots_tva.rs:915`). **F6** — `MethodeForfaitaire` → `MethodeNonServie`. **F7** — signature de
  `transition_de_methode` écrite (`-> Result<Proposition, NonApplicable>`, toujours `Err(MethodeNonServie)`).
  **F8** — tests renommés `vat_mode_transitions_e2e.rs`, route `routes/vat_mode_transitions.rs` (C-3a-19 neuf) ;
  C-3a-18 (et C-3a-19, C-3a-20) à reporter au registre par le coordinateur. **F9** — `CorrectionDePiece { piece, lots }`,
  `LotDeParts { compte_tva_origine, … }` (C-3a-20 neuf). **F10** — AC-16 : les cinq messages de
  `vat-transitions-not-applicable` sont de cette story, 87-3b traduit les quatre premiers. **F11** — AC-8 : gardes
  citées (`credit_notes.rs:561-570`, `UnvalidationBlocker::Settled` `errors.rs:796`,
  `SupplierUnvalidationBlocker::Paid`/`PaidReconciled` `:861`/`:867`). Reprise de 87-3b (sa P1 d'étape 0, M2) : les
  quatre clés du motif `VAT_TRANSITION_POSTED_FOR_PIECE` nommées et écrites ici, une par geste dans la famille serveur
  du geste (`supplier-invoices-cancel-blocked-…`, `error-supplier-invoice-unvalidate-blocked-…`,
  `error-invoice-unvalidate-blocked-…`, `error-credit-note-blocked-…`, suffixe `-vat-transition-posted-for-piece`),
  réemployées par 87-3b (règle « un seul texte par motif, mêmes clés que l'écran », `errors.rs:9744-9748`,
  précédent `:9796`). Point écarté : aucun. Grep (`MethodeForfaitaire`, `NonServi`, `vat_transitions_e2e`,
  `routes/vat_transitions.rs`, `posted-for-piece`, `M1 à M12`) dans la fiche, 87-3b et 87-6 : restent les mentions de
  l'epic dédié et les entrées historiques. Reprise de 87-2a (sa passe ciblée P1, M1) : le prorata de `ConvenuVersRecu`
  (AC-2), les Dev Notes et les Dépendances nomment `vat::au_prorata` (`vat.rs:204`, arrondi unitaire, promu par
  87-2a), non plus `prorata_au_centime` ; aucune mention de `parts_sans_tva` (grep vide). Statut inchangé :
  `ready-for-dev`.
- 2026-12-23 — **Développement** (agent de développement, modèle A ; tests d'abord). Implémentation des AC-1 à AC-20 ;
  étape 0, choix D-1 à D-13 et écarts (D-7, D-9, D-11) au Dev Agent Record. Gates : fmt, clippy, nextest ciblées, puis
  **nextest complète 10075 passés, 38 ignorés** au dernier commit de code `80ff14de9` ; Vitest ciblé des gardes vert.
  Mutations M1, M2, M5, M8, M9, M10, M11, M13, M14 jouées, toutes rouges. Statut passé à `review`.
- 2026-12-23 — **Revue de code P1** (passe complète) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW (trend P1 0/0/2/5).
  Remédiés : M-1 (version des pièces écrites incrémentée, D-14, test), M-2 (scénario reçu validé contre le XSD,
  D-11), L-1 (manuel et `docs/api-external.md` : le bloc des différés lit les pièces), L-3 (test de concurrence
  fournisseur, sondes `PROCESSLIST` au lieu d'un délai), L-4 (motivé, D-15) ; L-2 et L-5 hors fiche (87-3b, issue).
  Mutations M7, M7b, M4 jouées, rouges. Garde `bank_account_closed_inventory` : l'écrivain de la transition classé
  (49 → 50 sites). Nextest complète au dernier commit de code `d01b067ea` : **10077 passés, 39 ignorés** ; XSD : 3
  tests de `vat_xml_xsd` passés (joués à part, `--run-ignored only`, copie locale des schémas eCH publics, hors
  dépôt).
- 2026-12-23 — **Revue de code P2** (passe complète) : 0 CRITICAL, 1 HIGH, 1 MEDIUM, 7 LOW (trend P1 0/0/2/5 → P2
  0/1/1/7). Remédiés : H-1 (l'avoir corrige le compte où se trouve la TVA de la facture, **changement de règle** D-16,
  soumis au décideur TVA ; sites voisins relus, seul l'avoir était faux), M-1 (`seuls_codes_sans_impot` sans compte de
  TVA désigné, rôles écrits contrôlés, cas unitaire de `comptes_requis`, M12 jouée), L-1 (notes de version : version
  des pièces, règle de l'avoir), L-2 (avertissement hors méthode effective), L-3 (garde de la concordance), L-4
  (quatorze clés), L-5 (sonde sans panique, M7 rejouée), L-6 (AC-11 dans les deux sens, quatre gestes admis après
  contre-passation) ; L-7 hors fiche (87-3b). Nextest complète au dernier commit de code `0f58aef57` : **10081 passés,
  39 ignorés**.
- 2026-12-23 — **Revue de code P3** (passe complète) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW (trend P1 0/0/2/5 → P2
  0/1/1/7 → P3 0/0/1/6). Remédiés : M-1 et L-7 (refus de la contre-passation d'une écriture de transition dont la
  facture porte un avoir, D-17), L-1 (« ↔ » remplacé au manuel), L-2 (avertissement des réglages au contrat et aux
  notes de version), L-3 (AC-8, AC-11, AC-12 amendés, commentaires), L-4 (test du compte différé de l'avoir sous
  transition), L-5 (Q-3a-4) ; L-6 hors fiche (87-3b). Mutations M3, M6, M5 et M21 de 87-1a, MP3 jouées, rouges. Nextest complète au dernier commit
  de code `b8584eac6` : **10082 passés, 39 ignorés**.
- 2026-12-23 — **Revue de code P4** (passe ciblée) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 3 LOW (trend P1 0/0/2/5 → P2 0/1/1/7
  → P3 0/0/1/6 → P4 0/0/2/3). ⚠️ **Signal de recyclage** (règle de splitting préventif) : depuis la P2, chaque MEDIUM
  naît du correctif précédent de la règle de l'avoir (D-16, puis D-17, puis D-18). Remédiation par la « Table des
  états d'une pièce et des gestes », écrite avant le code ; correctif D-18 (écritures de transition ni modifiables ni
  supprimables ; écriture d'une facture créditée hors du calcul de la transition active ; L-1, L-2) ; L-3 hors fiche
  (87-6). Mutations MD18a, MD18b, ML1 rouges. Nextest complète au dernier commit de code `457c1e970` : **10085
  passés, 39 ignorés**.
- 2026-12-23 — **Revue de code P5** (passe complète) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW. Trend complet : P1 0/0/2/5
  → P2 0/1/1/7 → P3 0/0/1/6 → P4 0/0/2/3 → P5 0/0/2/6 ; depuis la P2, chaque MEDIUM naît du correctif précédent de
  la règle de l'avoir (recyclage). **Décision de repli du coordinateur** : l'avoir revient au refus simple de l'AC-11
  sous une transition vivante, dans les deux sens (correctif H-1 gardé : sans transition vivante, il contre-passe la
  vente sur ses comptes) ; D-16, D-17 (`VAT_TRANSITION_REVERSAL_BLOCKED_BY_CREDIT_NOTE`, sa clé des quatre locales)
  et D-18 b retirés ; D-18 a gardé et complété — M-1 de la P5 : le recodage des attributs de TVA d'une écriture de
  transition et de sa contre-passation est refusé (`line_attributes`, étape 5 bis) ; M-2 de la P5 : consommateurs
  frontend de `VAT_TRANSITION_ENTRY` reportés explicitement à 87-3b (AC-11). Règle de l'avoir sous transition vivante
  reportée à la story 87-7, en backlog (Q-3a-4, question au décideur TVA). AC-8, AC-11, AC-12, table des états,
  manuel, `docs/api-external.md` et notes de version décrivent l'état livré. LOW : L-1, L-2 traités ; L-4, L-6 sans
  objet après le repli ; L-3, L-5 hors périmètre (rapport). Mutations M5, MD18a, MD18v rouges. Nextest complète au
  dernier commit de code `d633ec295` : **10084 passés, 39 ignorés**.
- 2026-12-23 — **Revue de code P6** (passe complète) : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 15 LOW. Trend complet : P1 0/0/2/5
  → P2 0/1/1/7 → P3 0/0/1/6 → P4 0/0/2/3 → P5 0/0/2/6 → P6 0/0/4/15. Décisions du coordinateur appliquées : M-1
  (refus dès qu'une écriture de transition de la pièce est vivante ; test sur trois années, totaux par période), M-2
  (D-19 : avoir daté au plus tôt du jour de la contre-passation, dévalidation refusée après elle, `409
  VAT_TRANSITION_REVERSED_FOR_PIECE` ; totaux 2027 et 2028 au centime par période). M-3 (`VAT_DEFERRED_ACCOUNT_*`
  retirés de l'avoir au contrat et au manuel ; PDF régénéré dans le worktree pour contrôle, non commité), M-4 (AC-18 :
  administrateur de l'autre société `200` sans rien voir, clé `read` `GET 200` / `POST 403 API_KEY_READ_ONLY`). LOW
  du périmètre traités : L-1, L-3, L-4 (moitié : `details` non objet refusé ; les littéraux d'audit restent, la garde
  `audit_label_registry` exige le code en toutes lettres au site d'écriture, commentaire posé), L-6, L-7, L-8, L-9,
  L-10, L-11, L-12, L-13, L-14 ; L-5 motivé (une seule fonction pour lire et refuser, même instantané) ; hors story : L-2 (Epic 86), D-9 (87-3b), L-15 (squash). Limite
  signalée : l'annulation et le repassage en brouillon fournisseur après contre-passation (même effet de période).
  Mutations MP6a, MP6b, MP6c, M5, MD18v rouges. fmt et clippy verts ; nextest complète au dernier commit de code
  `602239bad` : **10086 passés, 39 ignorés**.
- 2026-12-24 — **Remédiation P7** (avant la revue P7, consigne du coordinateur) : D-19 étendue au fournisseur —
  annulation et repassage en brouillon d'une facture fournisseur écrite en convenu refusés après la contre-passation
  de sa transition (`409 VAT_TRANSITION_REVERSED_FOR_PIECE`, `cancelBlockedBy`), trois clés neuves et quatre textes
  revus, quatre locales ; D-19 restreinte aux pièces écrites en convenu (prémisse relue : une pièce écrite en reçu ne
  touche que des lignes différées). Tests au centime par période (`taxDue`, `inputTax`). Question au coordinateur :
  dater l'annulation du jour pour une facture fournisseur transitionnée. Mutations MP7a (annonce et refus de
  l'annulation retirés), MP7b (refus du repassage en brouillon retiré), MP7c (critère « écrite en reçu » retiré)
  rouges. fmt et clippy verts ; nextest complète au dernier commit de code `0a1bd3378`, base recréée : **10087
  passés, 39 ignorés**.
- 2026-12-24 — **Revue de code P7** (passe complète) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW. Trend complet : P1 0/0/2/5
  → P2 0/1/1/7 → P3 0/0/1/6 → P4 0/0/2/3 → P5 0/0/2/6 → P6 0/0/4/15 → P7 0/0/2/6. Remédiés : **M-1** (conception
  d'origine) — `pieces_ouvertes_in` écarte la TVA d'importation (ligne de TVA à base déclarée, C-0-23) des parts de
  la transition, par le prédicat partagé `vat_received::est_tva_d_importation` (aussi celui de `differer`) ; test vu
  rouge d'abord (impôt préalable −89,10 au lieu de −8,10), `convenu_vers_recu_tva_d_importation_jamais_differee`
  (pièce mixte, TVA d'importation seule non proposée, `inputTax` par période, concordance) ; sites relus, justes :
  restes et transferts (87-1a, 87-2a, 87-2b : lignes différées seules, la TVA d'importation n'en a jamais), concordance
  des différés (`entree_des_differes`, mêmes restes), solde AC-10 (lignes de l'écriture de transition), le sens reçu →
  convenu (restes différés). **M-2** — les refus fournisseur, le manuel et le contrat disent le chemin complet
  (règlement par compte interne sur le compte de charge, puis écriture codée de l'impôt préalable), joué par
  `fournisseur_le_chemin_apres_contre_passation` : facture réglée, non reprise par la transition, `inputTax` par
  période juste. LOW : L-1 (pièce revalidée après la contre-passation : D-19 ne lit que les transitions antérieures à
  l'écriture d'origine actuelle, test), L-2 (phrase sur la TVA d'importation), L-5 (texte du refus
  `SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER` exact : impôt préalable déduit ou encore en attente ; repli de l'écran
  aligné), L-6 (mutations consignées) ; L-3 et L-4 renvoyés à 87-6 par le coordinateur. Mutations MP8a →
  `convenu_vers_recu_tva_d_importation_jamais_differee`, MP8b → `piece_revalidee_apres_une_transition_contre_passee`,
  rouges. fmt et clippy verts ; nextest complète au dernier commit de code `9dbf338fe` : **10090 passés, 39
  ignorés** ; Vitest `shared` et `supplier-invoices` verts (79 fichiers).
- 2026-12-24 — **Intégration** : fusion dans `epic/tva-7-recu` (`ae2bd38e9`, sans conflit). Gate d'intégration complet
  vert (nextest 10090/10090, Vitest 10973/10973, check, lint, build ; XSD 3/3 en `--run-ignored only`). Revue du code
  d'intégration : 0 C, 0 H, 1 M, 3 L ; M-1 (fiches 87-3b et 87-6 sans `VAT_TRANSITION_REVERSED_FOR_PIECE` ni
  `VAT_TRANSITION_ENTRY`) traité par l'étape 0 de 87-3b et les reprises de 87-6 ; LOW renvoyés à 87-6. Statut passé à
  `done`.
- 2026-12-27 — **Correctif des transitions tardives** (AC-12 amendé) et remédiation de ses deux revues P1. *Intégrité*
  (0/0/4/7) : M-1, une pièce réglée depuis à une date sans TVA par écriture est écartée avec son motif, les autres
  passent (`Proposition::ecarter`) ; M-2, l'audit porte le numéro et la date de chaque écriture, et une entrée qui ne
  concorde pas ne compte plus (`transitions_lues`) ; le format sans ces deux champs, écrit par les versions de
  développement d'avant la 0.32.0, n'est admis qu'au
  1er janvier de l'année ; M-3 (titre du manuel d'administration), à contrôler à la fusion ; M-4, l'ordre des années
  ne retient que des transitions à pièce commune (aucun contre-exemple chiffré trouvé). *Calcul* (0/0/3/5) : M-1, la
  régularisation se retire du chiffre même de son geste (`marquer_les_regularisations`), aucune autre ligne ne change ;
  M-2, un règlement groupé daté d'avant un partiel saisi avant lui (`restes_avec_un_groupe_in`) ; M-3, l'annulation
  d'un règlement que la transition ne régularisait pas avertit (`VAT_TRANSITION_TO_RECONFIRM`). LOW des deux revues
  traités. Ce qui a tourné est au compte rendu du commit.
- 2026-12-27 — **Correctif des transitions tardives, passe ciblée d'intégrité P2** : 0/0/0/8, les huit LOW traités —
  l'ancien format d'audit exige la forme d'une correction (journal OD, aucune contre-passation, une ligne au différé) ;
  une régularisation nommée deux fois ne se contre-passe qu'une ; l'annulation d'un règlement d'une année sans TVA par
  écriture avertit aussi (`VAT_TRANSITION_TO_RECONFIRM`) ; motif et textes.
- 2026-12-27 — **Même correctif, passe ciblée des calculs P2** : 0/0/4/4. M-1 et M-2 — les chiffres 200 et 235 d'un
  geste régularisé suivent une seule règle, la somme nette des écritures d'avant par geste et par code, contre-passations
  comprises (`suivre_les_gestes`) ; M-3 et L-2 — trois motifs hors méthode au lieu de deux, avec le montant ; M-4 (part
  sans impôt soldée en perte) et L-1 (geste replié sans code) : écrits au manuel, non corrigés ; L-3, L-4 en tests.
- 2026-12-27 — **Même correctif, passes ciblées P3** : calculs 0/0/0/5, intégrité 0/0/0/3, sans rien au-dessus de LOW.
  Une seule règle pour une pièce écartée : la TVA est due sur ce qui a été encaissé, et sur cela seulement ; sans montant
  à corriger (perte du reçu au convenu, pièce sans impôt), le motif n'en annonce aucun. L'avis de reconfirmation ne sort
  plus tant qu'un autre geste écarte encore la facture. `suivre_les_gestes` a ses tests unitaires. Un geste passé sous une
  transition contre-passée depuis, avant un geste hors méthode, et l'effet admis aux chiffres 200 et 235 : au manuel.
- 2026-12-27 — **Relecture externe du correctif** : 0/0/0/13. Traités ici : l'origine de l'ancien format d'audit (LOW 1),
  le verrou de période au manuel (2), un attendu chiffré à la main d'un règlement de la première période saisi après la
  confirmation (3), les notes de version (4), la fenêtre de confirmation (10), « date sans TVA par écriture » et le
  paragraphe de la transition en retard (11). Les autres sont traités ailleurs ou à l'intégration.
