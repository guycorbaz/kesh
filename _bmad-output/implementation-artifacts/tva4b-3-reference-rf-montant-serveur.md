# Story tva4b-3 : Référence RF et montant à payer, côté serveur

Status: done

*Epic TVA-4b « Comptabiliser et payer le décompte de TVA » (clés provisoires `tva4b-…`, numéro d'epic à attribuer ;
issue #397, `refs` seulement). Fiche écrite le 2026-12-10 en mode non interactif, en même temps que les fiches
tva4b-1, tva4b-4 et tva4b-5, qui peuvent encore bouger : elle s'appuie sur les **noms partagés** du fichier d'epic
(`_bmad-output/planning-artifacts/epic-tva4b-comptabiliser-payer.md`) et écrit à la section « Dépendances » ce qu'elle
attend de chacune, pour que la validation le recontrôle. Story déjà découpée au kickoff (C-0-10) : elle ne se découpe
pas davantage (voir « Dérogation à la règle de splitting »). Elle se développe **après la fusion de 84-6a** dans
`epic/tva-4-depots`, reprise dans `epic/tva-4b-comptabiliser` (C-0-1) : elle lit les pièces `portal_pdf`. Les choix
sont sous « Choix autonomes et questions produit » (`C-3-k`, `Q-3-k`), à reporter au registre par l'orchestrateur.*

## Story

En tant que **Comptable ou Administrateur** d'une société assujettie,
je veux **enregistrer, pour chaque décompte TVA déposé, la référence de paiement RF et le montant que le portail de
l'AFC m'a donnés — Kesh me les proposant d'après le PDF du portail joint au dépôt, et me signalant tout écart avec le
montant qu'il a calculé**,
afin que **le paiement (ou le remboursement) de chaque décompte soit connu de Kesh, contrôlé contre le décompte
déposé, et puisse ensuite être proposé au rapprochement bancaire par sa référence et son montant (tva4b-4)**.

## Contexte

- **Conception § 6.2** : le PDF rendu par le portail est un seul PDF de trois pages — les données, une **partie
  paiement** avec l'IBAN de l'AFC et la référence SCOR « RF… », puis le formulaire. « Kesh demande à l'utilisateur la
  référence RF et le montant, qu'il confirme. Il peut les préremplir si la lecture du texte du PDF les trouve : c'est
  une proposition. » **§ 6.3** : le paiement passe par le rapprochement ordinaire, qui **propose** l'appariement par
  la référence RF et le montant (tva4b-4). **§ 0, principes 5 et 6** : refuser l'impossible, avertir sur le
  discutable ; un appariement propose, il ne crée jamais. `droit-tva.md` § 6 et § 8 : paiement dans les 60 jours
  (art. 86 al. 1 LTVA), à l'AFC « avec une référence SCOR (RF…) et non une QR-référence » ; la QR-facture est
  recommandée par l'Info TVA 15 (le PDF peut donc porter une QR-facture à référence SCOR).
- **Registre de l'Epic 84** : C-0-9 (`amount_due` reste NULL au dépôt, ne s'écrit qu'à la confirmation de
  l'utilisateur ; le montant calculé vit dans l'instantané, chiffres 500/510), **C-0-11** (référence RF, montant
  confirmé, `PUT …/payment`, contrôle ISO 11649 et proposition par la lecture du PDF sortis de 84-6a vers cet epic),
  C-3a-18 (montant calculé rendu à part : `computedAmountDue` = `totals.payableRounded` de l'instantané), C-0-8 et
  C-0-13 de l'Epic 84 (ordre unique des verrous ; à ne pas confondre avec C-0-13 du registre de cet epic, ci-dessous), C-0-10 (`404 VAT_RETURN_NOT_FOUND`), C-6a-3 (`409 VAT_RETURN_NOT_FILED` sur un
  brouillon ; pièces admises sur `filed`, `reopened`, `superseded`), C-5-2 (l'instantané d'une concordance porte le
  delta).
- **Registre de l'epic** : C-0-1 (développement après 84-6a), C-0-2 (`payment_entry_id`, migration de tva4b-1),
  **Q-0-2** (la référence et le montant d'un décompte **payé** ne se changent plus : `409 VAT_RETURN_PAID`), Q-0-3
  (paiement partiel ou groupé : le montant confirmé sert la proposition de tva4b-4), **C-0-13** (échéance, statut du
  paiement et date de départ de l'intérêt calculés au serveur et rendus par `GET /api/v1/vat-returns/{id}` :
  propriétaire tva4b-3 ; tva4b-5 les lit sans rien recalculer — AC-21 à AC-23).
- **Noms partagés** (fichier d'epic) : `PUT /api/v1/vat-returns/{id}/payment` (`{ version, rfReference, amountDue }`,
  nom réservé par l'Epic 84), `GET /api/v1/vat-returns/{id}/payment/proposal` ; refus `400 VAT_RF_REFERENCE_INVALID`,
  `409 VAT_RETURN_NOT_FILED`, `409 VAT_RETURN_PAID`, `404 VAT_RETURN_NOT_FOUND` ; audit `vat_return.payment_set`. Les
  colonnes `vat_returns.rf_reference VARCHAR(25)` (contrainte `chk_vat_returns_rf_reference`, **forme seule** :
  `^RF[0-9]{2}[0-9A-Z]{1,21}$`) et `amount_due DECIMAL(19,4)` (« dû positif, remboursement négatif ») existent depuis
  la migration de l'Epic 84 (`crates/kesh-db/migrations/20261211000001_vat_returns.sql:67-70`, `:113-114`) ;
  `payment_entry_id` naît dans la migration de tva4b-1. **Aucune migration ici.**
- **Écarts aux noms partagés, motivés** : (a) `rfReference` est **facultative** (`null` admis) — un remboursement
  n'a pas de référence de paiement (C-3-11, Q-3-3) ; (b) les avertissements de la réponse s'appellent `notices`,
  comme ceux de 84-4a (`avec_notices`, `routes/vat_returns.rs:346`), et non `warnings` ; (c) aucun code de refus
  neuf hors des noms partagés ; les montants mal formés sont des `400 VALIDATION_ERROR` qui nomment le champ.
- **Ce qui existe déjà, vérifié au code** (rien n'est à réinventer) :
  - **Aucun contrôle ISO 11649** dans le dépôt : `kesh-qrbill` tolère une référence `SCOR` sans la contrôler
    (`crates/kesh-qrbill/src/parser.rs:159`, `ScannedReference::Scor(ref_value.to_string())`) ; la réconciliation ne
    fait que normaliser (`crates/kesh-reconciliation/src/matching.rs:276`, `trim().to_lowercase()`). Le **calcul
    MOD-97** (ISO 7064, le même que celui d'ISO 11649) existe **deux fois**, privé : `Iban::validate_mod97`
    (`crates/kesh-core/src/types/iban.rs:238`) et `mod97_valid` (`crates/kesh-qrbill/src/validation.rs:100`).
  - **Aucune lecture de texte de PDF** : la seule lecture de PDF est le **décodage de la QR-facture** par rendu des
    pages (`crates/kesh-api/src/qr_decode.rs:328`, `decode_spc_from_pdf_bytes`, sous le verrou de processus
    `PDFIUM_LOCK`, `:29` ; pdfium n'est pas sûr entre threads). La bibliothèque liée, `pdfium-render 0.8.37`
    (`Cargo.lock`), offre la lecture du texte d'une page : `PdfPage::text()` (`src/pdf/document/page.rs:384` de la
    crate) puis `PdfPageText::all()` (`src/pdf/document/page/text.rs:251`).

## Acceptance Criteria

### La référence RF — ISO 11649, une seule règle (kesh-core)

1. **AC-1 — Le type `CreditorReference`.** `crates/kesh-core/src/types/creditor_reference.rs` (neuf, réexporté par
   `types/mod.rs` comme `Iban`) : `CreditorReference::parse(&str) -> Result<CreditorReference,
   RefusReferenceRf>`. Normalisation : tout blanc Unicode retiré (`char::is_whitespace` : espace, espace insécable
   U+00A0, U+202F, tabulation), puis majuscules ASCII. Contrôles, **dans cet ordre**, chacun avec sa raison stable
   (`RefusReferenceRf::as_str()`) :
   - `format` — ne commence pas par `RF`, caractère autre qu'ASCII alphanumérique, ou positions 3-4 non numériques ;
   - `length` — moins de 5 ou plus de 25 caractères normalisés (`RF` + 2 chiffres de contrôle + 1 à 21) ;
   - `check_digits` — chiffres de contrôle `00`, `01` ou `99` (ISO 11649 les calcule `98 − reste` : ils valent
     toujours 02 à 98 ; `00` et `01` passeraient le MOD-97 comme alias de 97 et 98) ;
   - `checksum` — les quatre premiers caractères déplacés à la fin, lettres converties (A = 10 … Z = 35), le reste
     modulo 97 ne vaut pas 1.
   `as_str()` rend la forme normalisée (celle que la contrainte de la base admet), `formatted()` la forme imprimée
   par groupes de quatre (`RF18 5390 0754 7034`), `Display` = `as_str()`. Un `FromStr` délègue à `parse`.
2. **AC-2 — Un seul MOD-97 (DRY).** Le calcul du reste ISO 7064 MOD 97-10 sur une chaîne réarrangée est extrait en
   **une** fonction de `kesh-core` (`types/mod97.rs`, `pub(crate) fn reste_mod97(&str) -> Option<u32>`, `None` sur un
   caractère non alphanumérique ASCII), appelée par `Iban::validate_mod97` (dont les tests restent verts, sans
   changement de comportement) et par `CreditorReference::parse`. La copie privée de `kesh-qrbill`
   (`validation.rs:100`) **reste** : la remplacer toucherait un sixième module (C-3-1) ; issue à ouvrir par
   l'orchestrateur (« on trace toujours »).
3. **AC-3 — Trouver des références RF dans un texte.** `CreditorReference::trouver_dans(texte: &str) ->
   Vec<CreditorReference>` (même module), **seule** règle de recherche d'une référence RF dans un texte, **publique** (la lecture du PDF
   l'emploie, et tva4b-4 aussi, pour lire la référence des champs d'une transaction : D-3.4 de sa fiche) ; elle rend des
   références **normalisées** (AC-1) : à chaque `RF` (casse ASCII indifférente) précédé du début du texte ou d'un caractère non
   alphanumérique, lire les **groupes** alphanumériques ASCII qui suivent (le premier commence par `RF`), séparés par
   **un seul** blanc autre qu'un saut de ligne, jusqu'au premier autre caractère, deux blancs, un saut de ligne ou
   le groupe qui porterait le total au-delà de 25 caractères alphanumériques (ce groupe-là n'est **pas** lu, ni
   coupé : la lecture s'arrête avant lui) ; essayer les concaténations des groupes 1..k (groupes **entiers** : jamais
   un groupe coupé) et rendre **toutes** celles que `parse` accepte, sans choisir la plus longue ni la plus courte
   (une référence suivie de chiffres peut valider une concaténation plus longue par hasard, une fois sur 97 : choisir
   ferait proposer un faux ; les candidats imbriqués sont rendus, la proposition les dit `ambiguous`, AC-15) ;
   reprendre la recherche après le dernier groupe lu. Résultat dédoublonné (forme normalisée), dans l'ordre
   d'apparition. Une référence invalide n'est jamais rendue.

### `PUT /api/v1/vat-returns/{id}/payment`

4. **AC-4 — Forme et rôle.** Corps `{ version: i32, rfReference?: string | null, amountDue: string }`
   (`impl_validation_extractor!`, comme `ReopenVatReturnBody`, `routes/vat_returns.rs:126`) ; JSON mal formé ou
   champ obligatoire absent → `400 VALIDATION_ERROR` de l'extracteur, dont le message (« corps JSON malformé ou champ
   requis manquant (…) », `crates/kesh-api/src/extractors.rs:39-42`) cite la documentation de champs de la macro,
   fixée à `"version, amountDue"` : il nomme donc `amountDue`. Route dans `comptable_routes`
   (`crates/kesh-api/src/lib.rs:678`, à côté de `POST /vat-returns/{id}/file`, `:774`) : Comptable et
   Administrateur, clé d'API `read-write` du même rang admise, clé `read` → `403 API_KEY_READ_ONLY` (middleware),
   Consultation → `403`. Première instruction du handler : `acces.exiger(EXIGENCE_DEPOSER)?`
   (`services/depots_tva.rs:78`). Aucun outil MCP.
5. **AC-5 — Ordre des refus.** (1) rôle (`403`) ; (2) décompte inconnu ou d'une autre société → `404
   VAT_RETURN_NOT_FOUND`, `details { vatReturnId }`, par une lecture préalable sans verrou (`vat_returns::find_by_id`,
   patron de `reopen_vat_return`, `routes/vat_returns.rs:874-886`) — **avant** tout contrôle du **contenu** du corps
   (montant, référence). L'extracteur (`impl_validation_extractor!`) juge la **forme** du JSON (champ obligatoire
   absent, type faux : `400 VALIDATION_ERROR`) **avant** le handler, donc avant le `404` : c'est le comportement de la
   réouverture, et un corps de forme valide est la condition du test du `404` (T12) ; (3) corps :
   `amountDue` est un **décimal** au sens suivant, jugé **sur le texte**, avant toute conversion en `Decimal` (même
   grammaire stricte que `parse_decimal` du relevé saisi à la main, `crates/kesh-core/src/bank_imports/manual.rs:756`,
   bornes propres à ce champ) : blancs de bord retirés (`str::trim`), puis signe `-` facultatif, **un ou plusieurs
   chiffres** (zéros de tête admis ; `-0` vaut zéro et s'écrit, se trace et se compare **sans signe**), puis
   facultativement un `.` **suivi d'un ou plusieurs chiffres** (`1.`, `.5`, `-` seul et le texte vide ne sont pas des
   décimaux ; ni le `,`, le `+`, les séparateurs de milliers, les blancs intérieurs). Les zéros de fin de la partie
   décimale sont ignorés pour compter les décimales (`1.2300` compte deux décimales) ; la colonne stocke quatre
   décimales, le détail rend donc `"1.2300"` (valeur à comparer en décimal, non en chaîne). Un texte qui n'est pas un
   décimal, plus de **deux décimales** après l'ignorance des zéros de fin, ou une valeur absolue ≥ 10¹⁵ (partie
   entière, zéros de tête ôtés, de plus de quinze chiffres) → `400 VALIDATION_ERROR` dont le message nomme
   `amountDue` (`error-vat-amount-due-invalid`, `-scale`, `-too-large`, AC-19) ; `rfReference` vide ou blanche = `null` (C-3-11) ;
   `rfReference` non vide refusée par `CreditorReference::parse` → `400 VAT_RF_REFERENCE_INVALID`, `details { reason }`
   (`format`, `length`, `check_digits`, `checksum`) ; (4) dans la transaction, **sous verrou** : brouillon → `409
   VAT_RETURN_NOT_FILED`, `details { status: "draft" }` ; paiement rapproché (`payment_entry_id` non NULL) → `409
   VAT_RETURN_PAID`, `details { paymentEntryId }` ; `version` périmée → `409 OPTIMISTIC_LOCK_CONFLICT`.
6. **AC-6 — Statuts admis.** `filed`, `reopened` et `superseded` (C-3-2, Q-3-2) : la référence et le montant sont un
   fait du dépôt envoyé à l'AFC, non un chiffre de l'instantané ; un dépôt rouvert ou remplacé a été envoyé et peut
   rester à payer. Les trois genres (`initial`, `correction`, `annual`) et toutes les périodicités, méthodes et modes,
   sans branche (aucun nom de code du jeu suisse).
7. **AC-7 — Verrous et rejeu.** Transaction unique, enveloppée de `retry_app_on_deadlock` (`crates/kesh-api/src/retry.rs:40`)
   sous l'opération nommée **`vat_returns::set_payment`** : `vat_returns::lock_for_update_in_tx(tx, company_id, id)`
   (84-1, `crates/kesh-db/src/repositories/vat_returns.rs:220` : rangs 1, 2 et 4 de C-0-13 **de l'Epic 84**, sentinelle comprise) —
   **aucun** appel séparé à la sentinelle ni lecture sans verrou avant lui —, contrôles de l'AC-5 (4) sur la ligne
   verrouillée, lecture de la version remplacée (`vat_returns::find_by_id(&mut *tx, company_id, supersedes_id)` : sa ligne est déjà
  verrouillée par le rang 4, même période) pour la comparaison (AC-9), écriture
   (AC-8), audit (AC-10), commit. Motif du rejeu : un écrivain du journal lit les lignes `vat_returns` en partagé puis
   prend le verrou partagé de clé étrangère sur `companies`, que la sentinelle tient — cycle réel (C-0-8, annotation
   de 84-2).
8. **AC-8 — L'écriture, un seul site.** `vat_returns::set_payment_in_tx(tx, company_id, id, expected_version,
   rf_reference: Option<&str>, amount_due: Decimal) -> Result<VatReturnRecord, DbError>` (neuf, `kesh-db`), appelé
   **après** `lock_for_update_in_tx` : `UPDATE vat_returns SET rf_reference = ?, amount_due = ?, version = version + 1
   WHERE id = ? AND company_id = ? AND version = ? AND status <> ? AND payment_entry_id IS NULL` (statut lié par
   `VatReturnStatus::Draft.as_str()`, jamais par un littéral) ; `rows_affected() != 1` →
   `DbError::OptimisticLockConflict` (défense : la route a jugé sous les mêmes verrous) ; rend la ligne relue
   (`relire_pour_maj`, `:235`). Il s'inscrit à l'**inventaire clos** du doc-comment du module (`:46-71`) : la
   puce « les colonnes `rf_reference`, `amount_due` et `settlement_entry_id`, écrites par la story « Comptabiliser et
   payer » » devient deux puces, dont « `rf_reference` et `amount_due` : [`set_payment_in_tx`] seule (tva4b-3) ». Le
   doc-comment de `VatReturnRecord` (`crates/kesh-db/src/entities/vat_return.rs:59-63` : « `None` dans tout l'epic »)
   est récrit. **Valeurs identiques** à celles de la ligne (référence normalisée et montant égaux) : aucune écriture,
   aucune trace, réponse `200` du décompte inchangé, `version` comprise (C-3-5) — les refus de l'AC-5 (4)
   (brouillon, payé, version) s'appliquent quand même, dans cet ordre : des valeurs identiques sur un décompte payé
   rendent `409 VAT_RETURN_PAID`.
9. **AC-9 — Le montant de comparaison, signalé jamais refusé.** Une fonction pure `montant_de_comparaison(kind,
   instantané, instantané de la version remplacée, acomptes_payes: Option<Decimal>) -> Comparaison { basis,
   computed_amount_due, period_total, instalments_paid }` (`kesh-core/src/accounting/vat_payment.rs`, neuf),
   **seule** définition. `acomptes_payes` est l'interface posée pour l'Epic 87 (87-5a AC-10, C-3-20) : **tous les
   appelants de cette story passent `None`** ; avec `None`, `instalments_paid = None` et les règles ci-dessous
   s'appliquent telles quelles ; avec `Some(total)` (genre `initial` seulement — `Some` sur `correction` ou `annual`
   est le même invariant qu'une correction sans version remplacée), `computed_amount_due` = `payable_rounded` de
   l'instantané **moins** `total` (signé : négatif, l'AFC rembourse le trop-versé), `instalments_paid = Some(total)`,
   `basis` reste `"return"` et `period_total` `None` :
   - `initial` et `annual` : `basis = "return"`, `computed_amount_due = totals.payable_rounded` de l'instantané (le
     montant de `montant_calcule`, `services/depots_tva.rs:104` : 500 positif, 510 négatif, **arrondi aux 5 centimes
     de l'instantané compris** ; pour une concordance, l'instantané porte déjà le delta, C-5-2), `period_total = None` ;
   - `correction` : `basis = "delta"`, `computed_amount_due` = `payable_rounded` de la version **moins** celui de la
     version qu'elle remplace (`supersedes_id` ; même valeur que `totals.payableRounded.delta` de
     `delta_entre_instantanes`, 84-4a, que la fonction réemploie), `period_total = Some(payable_rounded de la
     version)` (Q-3-1) ; une correction sans version remplacée est un `DbError::Invariant` (le schéma et 84-4a la
     posent toujours).
   Les avertissements (`notices`, liste close `NOTICES_DU_PAIEMENT`, forme `Notice { code, params, message }` de 84-4a,
   `services/depots_tva.rs:1458`, message par `notice()`, `:1474`), une seule fonction pure `notices_du_montant(montant,
   rf, comparaison)` pour le `PUT` et la proposition :
   - `VAT_AMOUNT_DUE_DIFFERS`, `params { amountDue, computedAmountDue, difference, basis }` — montant ≠
     `computed_amount_due` (égalité décimale, l'échelle ignorée ; un signe contraire est un écart) ;
   - `VAT_AMOUNT_DUE_EQUALS_PERIOD_TOTAL`, `params { amountDue, periodTotal, computedAmountDue }` — correction
     seulement, montant = `period_total` ≠ `computed_amount_due` (« le montant saisi est le total de la période ; si la
     version précédente est payée, seule la différence reste due ») ;
   - `VAT_RF_REFERENCE_MISSING`, `params { amountDue }` — montant > 0 sans référence (le rapprochement ne pourra le
     proposer que par le montant).
   Aucun de ces avertissements ne refuse : l'AFC peut accorder ce que Kesh ne connaît pas (principe 5).
10. **AC-10 — Audit.** `vat_return.payment_set` (entité `vat_return`, identifiant du décompte), dans la transaction,
    acteur par `NewAuditLogEntry::for_actor(user_id, api_key_id, …)` (clé d'API nommée), `details` =
    `details_communs` (`routes/vat_returns.rs:315`) plus `{ previous: { rf_reference, amount_due }, new: {
    rf_reference, amount_due }, computed_amount_due, comparison_basis, period_total, notices }` (montants en chaînes,
    `null` pour une absence ; `notices` par `codes_des_notices`, `:1492`). Action ajoutée à `ACTIONS` de
    `crates/kesh-api/src/audit_labels.rs` (triée, après `vat_return.filed`, `:266`) avec son libellé (clé de
    `message_key`, `:289`) dans les quatre locales ; route inscrite à `tests/audit_route_registry.rs` :
    `("put", "vat_returns::set_vat_return_payment", Traced, SansEcritureAuJournal)` après les lignes de 84-4a
    (`:571-572`), et le décompte des routes rejouées du point (vi) (`:173`, « quarante-cinq » aujourd'hui) **recompté**
    depuis le registre à l'étape 0 puis augmenté de un, avec la phrase « Story tva4b-3 : + 1,
    `vat_returns::set_vat_return_payment`, enveloppe `AppError`, opération `vat_returns::set_payment` ». La route
    neuve, tracée et classée `SansEcritureAuJournal` (non `Rejouee` : `rejouees` reste à 36, `exempt` à 4 et
    `no_matter` à 5), augmente aussi de un **chacun** des compteurs que la garde tient avec ce registre (relevés au
    2026-12-10, avant tva4b-1 et tva4b-4 qui y ajoutent aussi : **recomptés à la source** à l'étape 0, jamais
    incrémentés de confiance) : `assert_eq!(LIB_ROUTES.len(), …)` de `the_registry_partition_is_what_the_story_declares`
    (`audit_route_registry.rs:1325-1326`, 190 aujourd'hui, avec son message énumérant les ajouts : c'est le « M » du
    manuel d'administration) ; `assert_eq!(traced, …)` (`:1404-1405`, 181, avec sa ligne d'historique) ; le total
    `LIB_ROUTES.len() + TEST_ENDPOINT_ROUTES.len()` (`:1472-1474`, 195) ; `assert_eq!(sans_ecriture, …)` de
    `the_replay_partition_is_what_the_story_declares` (`:1888-1889`, 156, avec son message) ; l'inventaire
    `assert_eq!(tout.len(), …)` (`:1954`, 195) ; et les deux phrases du manuel d'administration que lit la garde
    `le_manuel_dit_le_compte_du_registre` (`:1484`) — `docs/manual/fr/chapitres/administration/securite.tex:107`,
    « N des M routes à verbe mutant » (N = `traced`, M = `LIB_ROUTES.len()`, non le total de 195) et
    « N + 4 + 5 = M » (C-3-12). La route `GET …/payment/proposal` n'y entre pas (verbe de lecture, point (v)).
    Le même chapitre, à l'item « Les décomptes de TVA déposés » (`securite.tex:113`), reçoit les deux routes et
    l'action d'audit : `PUT …/payment` réservé aux rôles Comptable et Administrateur (clé `read-write` du même rang ;
    clé `read` → `403 API_KEY_READ_ONLY`), `GET …/payment/proposal` réservé aux mêmes rôles, clés `read` admises,
    Consultation refusée (C-3-13), action `vat_return.payment_set` dans la transaction ; `.tex` seul, aucun PDF.
11. **AC-11 — Réponse.** `200`, le **détail du décompte** (`depots_tva::detail_de_l_enregistrement` sur la ligne
    relue, forme de `GET /vat-returns/{id}`) augmenté de `notices` par `avec_notices` (`routes/vat_returns.rs:346`) —
    `amountDue` et `rfReference` (normalisée) portent les valeurs écrites. Les avertissements sont calculés **après**
    l'écriture, sur les valeurs écrites.
12. **AC-12 — Aucun gel neuf, aucun gel contourné.** Le geste n'écrit aucune écriture ni ligne d'écriture : ni
    `edit_permission` (Epic 88, `crates/kesh-core/src/accounting/freezes.rs:441`, qui juge les gestes sur une
    écriture) ni le verrou de période ni l'exercice clos ne s'y appliquent (C-3-9) ; il ne touche aucune colonne de
    l'inventaire « jamais réécrite » d'un dépôt (instantané, période, dépôt, réouverture) : test de l'AC-18.

### `GET /api/v1/vat-returns/{id}/payment/proposal`

13. **AC-13 — Rôle, refus, lecture sans trace.** Route `GET` dans `comptable_routes` (précédent : `GET
    /accounts/vat-defaults/proposals`, `lib.rs:688-691`) ; première instruction du service
    `acces.exiger(EXIGENCE_DEPOSER)?` : Comptable et Administrateur, clés d'API `read` et `read-write` admises (lecture),
    Consultation → `403` (C-3-13) ; `404 VAT_RETURN_NOT_FOUND` ; brouillon → `409 VAT_RETURN_NOT_FILED`. Aucune
    écriture, aucune trace d'audit. Jamais `500` pour une pièce illisible (AC-15).
14. **AC-14 — Lecture des pièces.** Les pièces `portal_pdf` du décompte (lecture de 84-6a, filtrée `company_id` et
    `vat_return_id`), les **cinq** plus récentes au plus (`PROPOSITION_PIECES_MAX`, par `uploaded_at` puis `id`
    décroissants, C-3-7). Pour chacune, **toute la suite dans un seul `tokio::task::spawn_blocking`** (la lecture
    de fichier est synchrone — `std::fs::read`, jusqu'à 10 Mio — comme pdfium) : octets lus par
    `document_storage::read_document` (`crates/kesh-api/src/document_storage.rs:142`) et empreinte vérifiée contre
    `sha256` par `sha256_of(octets.as_slice())` (`:215`) — fichier absent (`ReadDocumentError::NotFound`) →
    `reason: "gone"`, empreinte différente → `reason: "altered"`, `InvalidPath` ou `Io` → `reason: "io"`, et une
    tâche bloquante qui panique (`JoinError` de `spawn_blocking`) → `reason: "pdf_unreadable"` pour cette pièce
    (jamais un `500`, jamais un `?` sur le `JoinError`) ; puis (a) le texte de chaque page, au plus **cinq** pages
    (`PROPOSITION_PAGES_MAX`), par une fonction neuve `qr_decode::extract_text_from_pdf_bytes(bytes, max_pages) ->
    Result<Vec<String>, DecodeError>` écrite **dans `qr_decode.rs`**, sous le **même** `PDFIUM_LOCK` (`:29`) et le même
    binding (`Pdfium::bind_to_system_library`), texte de chaque page borné à 64 Kio ; (b) la QR-facture par
    `decode_spc_from_pdf_bytes` (`:328`, `DecodeConfig { max_pages: PROPOSITION_PAGES_MAX, ..Default }`). Les deux
    lectures prennent le verrou **l'une après l'autre**, jamais l'une dans l'autre. Une erreur de (a) (`PdfRender`,
    binding absent compris) → `reason: "pdf_unreadable"` ; une erreur de (b) (aucune QR-facture, SPC invalide) n'est
    pas une erreur de la pièce : seule la lecture du texte compte alors.
15. **AC-15 — La proposition, pure et déterministe.** Une fonction pure de `kesh-core` (`vat_payment::proposer(lectures,
    comparaison) -> PropositionPaiement`) reçoit, par pièce, `{ document_id, qr: Option<{ reference_scor:
    Option<String>, amount: Option<Decimal> }>, pages: Vec<String> }`. Règles, dans cet ordre :
    1. **Références** : SCOR de chaque QR-facture passée par `CreditorReference::parse` (une SCOR invalide est
       écartée), plus `CreditorReference::trouver_dans` de chaque page ; ensemble dédoublonné : **un** élément →
       `status: "proposed"` (`source: "qr_bill"` s'il vient d'une QR-facture, sinon `"text"`, et `documentId`) ;
       plusieurs → `"ambiguous"`, aucune valeur proposée, tous listés en `candidates` ; aucun → `"not_found"`.
    2. **Montants** : le montant d'une QR-facture **en CHF** (s'il y en a un ; un montant d'une autre devise est
       écarté, le décompte étant en francs suisses ; l'API filtre par `ScannedQrBill.currency` avant d'alimenter
       `amount`) **prime** — proposé, `source: "qr_bill"` ; sinon, les
       montants du texte des seules **pages qui portent une référence RF trouvée** (la partie paiement ; les pages des
       chiffres en sont exclues), sur les lignes qui portent un des mots de `MOTS_DU_MONTANT` (constante nommée :
       `montant`, `betrag`, `importo`, `amount`, `total`, `chf`, comparés sans casse) ou la référence elle-même ;
       montants lus par `montants_du_texte` (AC-16) ; ensemble dédoublonné : un → proposé ; plusieurs → si
       **exactement un** égale la valeur absolue de `computed_amount_due`, il est proposé (`matchesComputed: true`),
       sinon `"ambiguous"` ; aucun → `"not_found"`.
    3. **Signe** (le PDF n'en porte pas) : une référence proposée → paiement (positif) ; sinon `computed_amount_due` < 0
       → remboursement (négatif) ; sinon positif. `direction: "payment" | "refund"` le dit.
    4. Les avertissements du montant proposé par `notices_du_montant` (AC-9), plus `VAT_PAYMENT_NO_PORTAL_PDF` (aucune
       pièce `portal_pdf`) et `VAT_PAYMENT_DOCUMENT_UNREADABLE` (`params { documentId, reason }`, par pièce illisible).
    La proposition **n'écrit rien** : la confirmer est un `PUT …/payment` (principe 6).
16. **AC-16 — Les montants d'un texte, forme fermée.** `montants_du_texte(ligne) -> Vec<Decimal>` (kesh-core, sans
    expression régulière ni dépendance neuve) : un nombre à **deux décimales exactement**, séparateur décimal `.` ou
    `,`, partie entière de 1 à 15 chiffres nus, ou groupée par milliers (`1` à `3` chiffres puis groupes de **trois**)
    au séparateur `'`, `’`, U+00A0, U+202F ou espace ; non précédé d'un chiffre, d'un `.`, d'une `,` ou d'une
    apostrophe collés à un chiffre, et non suivi d'un chiffre ni d'un `.`/`,` suivi d'un chiffre (une date
    `31.12.2026` n'est pas un montant) ; signe ignoré (valeur absolue). Le point des milliers (`1.234,55`) n'est **pas**
    lu (ambigu) : la proposition rend alors « aucun », jamais un montant faux.
    *(Annoté le 2026-12-11, revue de code P2, L1 — l'AC garde sa lettre, le code la précise : un montant groupé par
    des **espaces ordinaires** (`1 234,55`) rend **deux** candidats, le montant groupé et la lecture nue de son
    dernier groupe, parce que l'espace ordinaire sépare aussi un mot de son nombre (« Page 3 100.00 ») et qu'aucune
    règle lexicale ne tranche ; la proposition dit alors `ambiguous` et l'utilisateur choisit, sauf égalité du montant
    **complet** au montant calculé. U+00A0, U+202F et l'apostrophe restent univoques ; un dernier groupe qui commence
    par `0` n'est jamais lu seul — C-3-27, C-3-28.)*
17. **AC-17 — Réponse de la proposition.** `200 { vatReturnId, version, current: { rfReference, amountDue },
    comparison: { basis, computedAmountDue, periodTotal }, rfReference: { status, value, formatted, source, documentId,
    candidates: [{ value, source, documentId }] }, amountDue: { status, value, direction, source, documentId,
    matchesComputed, candidates: [{ value, source, documentId }] }, documents: [{ documentId, originalFilename, read,
    reason }], notices }` ; montants en chaînes ; `value` et `source` `null` hors de `"proposed"`. `version` est celle
    à renvoyer au `PUT`.

### Transverses

18. **AC-18 — Inventaire clos des écrivains du paiement.** Un test de `kesh-db` (`vat_returns_payment.rs`) parcourt
    les sources de production (`crates/*/src/**/*.rs`, hors `#[cfg(test)]` et `test_fixtures`) et relève toute chaîne
    SQL dont la cible est la table `vat_returns` (`UPDATE vat_returns`, `INSERT INTO vat_returns`) et qui **affecte**
    `rf_reference` ou `amount_due` dans sa clause `SET` ou sa liste de colonnes (`amount_due` désigne aussi, ailleurs,
    un alias de lecture et le reste dû des factures : ni un `SELECT`, ni la constante `COLONNES`, ni une autre table
    ne comptent)
    : l'ensemble attendu est **exactement** `set_payment_in_tx` et l'`INSERT` du brouillon de 84-1 (qui les pose NULL,
    s'il les nomme) — tout autre site rougit en se nommant. La restauration (`TABLES_TO_TRUNCATE`, import d'installation)
    reste l'angle mort assumé de la conception (§ 11, risque 5), écrit dans le test. Le test vérifie aussi que
    `set_payment_in_tx` ne nomme aucune colonne de l'inventaire « jamais réécrite » (`figures`, `status`, `kind`,
    `revision`, `filed_*`, `xml_sha256`, `supersedes_id`, `reopen*`).
19. **AC-19 — Erreurs et i18n.** `AppError::VatRfReferenceInvalid { reason: &'static str }` → `400
    VAT_RF_REFERENCE_INVALID`, message par raison (`error-vat-rf-reference-invalid-format`, `-length`,
    `-check-digits`, `-checksum`) ; `AppError::VatReturnPaid { payment_entry_id: i64 }` → `409 VAT_RETURN_PAID`
    (`error-vat-return-paid`) ; `409 VAT_RETURN_NOT_FILED` : la **définition de 84-6a**, réemployée, jamais doublée
    (C-6a-3 ; si tva4b-1 l'a déjà réemployée, idem) ; messages de validation `error-vat-amount-due-invalid`,
    `-scale`, `-too-large` ; les cinq notices `vat-return-notice-<code en kebab>` (`cle_de_la_notice`,
    `services/depots_tva.rs:1465`) — le message servi de `VAT_PAYMENT_NO_PORTAL_PDF` (clé
    `vat-return-notice-vat-payment-no-portal-pdf`), que l'écran de tva4b-5 affiche tel quel (C-5-14), dit en `fr-CH` :
    « Aucun PDF du portail n'est joint à ce décompte : Kesh ne peut rien proposer. Saisissez la référence RF et le
    montant depuis la partie paiement du PDF du portail, ou joignez-le au dépôt. » (C-3-21 ; les trois autres
    locales le traduisent) ; libellé d'audit. **Quatre locales** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH`).
    `sitesTotal` de `frontend/src/lib/i18n-keys.test.ts` : inchangé (aucun site frontend) — recompté par la garde, non
    estimé.
20. **AC-20 — `docs/api-external.md`.** Section « Les décomptes déposés » (`:2639`) : deux lignes au tableau des
    routes (`PUT /vat-returns/{id}/payment` — Comptable, Administrateur ; `GET /vat-returns/{id}/payment/proposal` —
    Comptable, Administrateur, clés `read` admises) ; un paragraphe « **Référence de paiement et montant** » (corps,
    normalisation, ISO 11649 et ses quatre raisons, convention de signe, statuts admis, refus dans l'ordre de l'AC-5,
    `notices`, valeurs identiques sans écriture, trace `vat_return.payment_set`) ; un paragraphe « **La proposition** »
    (lecture du PDF du portail, priorité de la QR-facture, page de la partie paiement, statuts `proposed` /
    `ambiguous` / `not_found`, signe, jamais d'écriture) ; la phrase « `amountDue` (toujours `null` dans cette
    release) » récrite (« le montant confirmé par `PUT …/payment`, `null` avant ») ; un paragraphe « **Échéance et
    statut du paiement** » (les trois champs de l'AC-23, leurs règles de l'AC-21 et de l'AC-22, la date du jour de
    Zurich, Kesh ne calcule aucun intérêt) ; ligne du tableau d'ensemble (`:247`) complétée ; à la table des codes
    du § 10 « Gestion des erreurs » (`:3030`, à côté des lignes `VAT_RETURN_*`, `:3077-3084`), deux lignes —
    `400 VAT_RF_REFERENCE_INVALID` (`PUT …/payment`, `details { reason }` et ses quatre valeurs) et `409
    VAT_RETURN_PAID` (`PUT …/payment`, `details { paymentEntryId }`), chacune « *(depuis la release de l'Epic
    TVA-4b.)* » — et les deux routes ajoutées à la cause de la ligne `409 VAT_RETURN_NOT_FILED` posée par 84-6a
    (si 84-6a ne l'a pas posée, la ligne est écrite ici, pour ses routes et celles-ci) ; tva4b-7 reste le filet
    (C-7-10).

### Échéance et statut du paiement (C-0-13 du registre de l'epic)

21. **AC-21 — L'échéance du paiement, une seule règle (kesh-core).** Fonction pure
    `vat_payment::echeance_du_paiement(kind, periode: &PeriodeCalendaire, periodicite: VatPeriodicity, montant:
    Decimal, depose_le: NaiveDate) -> Option<NaiveDate>` (même module que l'AC-9), **seule** définition — l'échéancier
    des acomptes (Epic 87) la réemploiera ; `montant` est le montant confirmé (`amount_due`) s'il est posé, sinon le
    montant calculé de l'AC-9 (`computed_amount_due`) (C-3-16) :
    - `annual` (concordance) → `None` (Q-5-1 de tva4b-5 : l'AFC fixe l'échéance du solde dans sa facture) ;
    - montant **nul** → `None` (rien à payer ni à recevoir : le statut est alors `nothing_due`, AC-22) ;
    - montant **positif** (dû à l'AFC), `initial` ou `correction` → `echeance_de_remise(periode, periodicite)`
      (`crates/kesh-core/src/accounting/vat_annual.rs:865`, réemployée, jamais recopiée : 60 jours après la fin de la
      période, `JOURS_DE_REMISE`, `:55` ; le **dernier jour de février** de l'année suivante en périodicité annuelle) —
      art. 86 al. 1 LTVA ; un rectificatif prend **l'échéance de sa période** (Q-5-2 de tva4b-5), et paraît donc
      d'emblée en retard s'il est déposé après elle ;
    - montant **négatif** (remboursement), `initial` ou `correction` → `depose_le` + `JOURS_DE_REMISE` jours (Q-3-5 :
      l'intérêt rémunératoire court dès le 61e jour suivant la réception du décompte, art. 88 al. 4 LTVA).
    `periode` est construite depuis la ligne (`period`, `period_start`, `period_end`) ; `periodicite` par
    `VatReturnRecord.periodicity.parse::<VatPeriodicity>()` (une valeur inconnue est un `DbError::Invariant`, jamais
    un repli silencieux) ; `depose_le` = `kesh_core::horloge::jour_suisse(filed_at.and_utc())` (`filed_at` est un instant UTC
    naïf ; le jour de Zurich du dépôt, `horloge.rs:65` ; un non-brouillon sans `filed_at` est un `DbError::Invariant`).
22. **AC-22 — Le statut et la date de départ de l'intérêt (kesh-core).** Fonction pure
    `vat_payment::statut_du_paiement(rapproche: bool, montant: Decimal, echeance: Option<NaiveDate>, aujourd_hui:
    NaiveDate) -> StatutDuPaiement { status, interest_from }` (`montant` : le même que celui de l'AC-21), `status`
    parmi la liste close `open`, `paid`, `overdue`, `nothing_due` (`as_str()`, valeurs attendues par tva4b-5) :
    `rapproche` (`payment_entry_id` posé par tva4b-4) → `paid`, `interest_from = None` (C-3-17 : Kesh ne sait pas si
    le paiement est venu tard ; l'AFC facture) ; sinon `montant` **nul** → `nothing_due`, `interest_from = None` (rien
    n'est à payer ni à recevoir : pas d'échéance, et le décompte ne reste pas `open` à perpétuité, C-3-19) ; sinon, échéance
    posée et `aujourd_hui` **strictement après** elle → `overdue`, `interest_from = Some(échéance + 1 jour)` (premier
    jour de retard : intérêt moratoire, art. 87 al. 1 LTVA, ou rémunératoire pour un remboursement) ; sinon → `open`,
    `interest_from = None` (le jour de l'échéance est encore « ouvert »). **Aucun montant d'intérêt n'est calculé**
    (seuil de 100 CHF et taux compris : l'AFC les applique).
23. **AC-23 — Les trois champs du détail.** `DetailDuDepot` (`crates/kesh-api/src/services/depots_tva.rs:727`) reçoit
    `payment_due_date: Option<NaiveDate>`, `payment_status: Option<&'static str>` et `interest_from:
    Option<NaiveDate>`, sérialisés `paymentDueDate`, `paymentStatus`, `interestFrom` ; **tous trois `null` pour un
    brouillon** (rien n'est déposé). Ils sont calculés dans `detail_de` (`:839`) par les AC-21 et AC-22, si bien que
    **toute** réponse de détail les porte — `GET /api/v1/vat-returns/{id}` (`get_vat_return`,
    `routes/vat_returns.rs:261-270`) et les réponses des gestes qui rendent le détail (`detail_de_l_enregistrement` :
    `:407`, `:464`, `:713`, `:894`, `:986`, et le `PUT …/payment` de l'AC-11). La date du jour vient de
    **`state.horloge.aujourd_hui()`** (le jour de Zurich, `crates/kesh-api/src/lib.rs:122-129`), passée en paramètre
    `aujourd_hui: NaiveDate` à `detail_du_depot` et à `detail_de_l_enregistrement` par chaque route — jamais d'horloge
    système (garde `crates/kesh-api/tests/date_du_jour_garde.rs`). Aucune écriture, aucune trace : ce sont des valeurs
    calculées à la lecture, jamais stockées (aucune colonne, aucune migration). La liste `GET /vat-returns` n'est pas
    touchée.

## Tasks / Subtasks

- [x] **T0 — Étape 0 (recontrôle, lignes lues citées au Change Log)** : 84-6a fusionnée et reprise (pièces, lecture
  des pièces d'un décompte, définition de `VAT_RETURN_NOT_FILED`) ; tva4b-1 fusionnée (colonne et champ
  `payment_entry_id` : sinon, attendre — AC-5 (4) et l'`UPDATE` de l'AC-8 en dépendent ; si tva4b-1 a posé la colonne
  sans le champ de `VatReturnRecord` ni de `COLONNES`, cette story ajoute ce champ seul et le dit au Change Log) ; recompter le point (vi) du registre d'audit ; relire
  `echeance_de_remise` (`vat_annual.rs:865`) et les sites qui rendent le détail (AC-23) ; relire les lignes citées ici
  (elles bougent).
- [x] **T1 — kesh-core, tests d'abord** (AC-1 à AC-3, AC-9, AC-15, AC-16, AC-21, AC-22) : `types/mod97.rs`, `types/creditor_reference.rs`
  (+ tests), `Iban::validate_mod97` branché sur `reste_mod97` ; `accounting/vat_payment.rs` + `vat_payment_tests.rs`
  (`Comparaison`, `montant_de_comparaison`, `NOTICES_DU_PAIEMENT` en **codes** seulement — les messages restent à
  l'API —, `notices_du_montant` rendant `(code, params)`, `montants_du_texte`, `MOTS_DU_MONTANT`, `proposer`,
  `echeance_du_paiement`, `StatutDuPaiement`, `statut_du_paiement`).
- [x] **T2 — kesh-db** (AC-8, AC-18) : `set_payment_in_tx`, inventaire du doc-comment, doc de `VatReturnRecord` ;
  tests `crates/kesh-db/tests/vat_returns_payment.rs`.
- [x] **T3 — kesh-api : lecture du PDF** (AC-14) : `extract_text_from_pdf_bytes` dans `qr_decode.rs` ; test
  `#[ignore]` pdfium (T17).
- [x] **T4 — kesh-api : service** `services/paiement_tva.rs` (neuf, `pub mod` dans `services/mod.rs`) :
  `comparaison_in_tx`, `notices` (messages par `depots_tva::notice`), `proposition_du_paiement(acces, lecture, id,
  documents_dir, lire)` où `lire: impl Fn(&[u8]) -> LecturePiece + Send + 'static` (production : pdfium ; tests :
  lecteur injecté) ; règles R1 à R3 de `services/mod.rs`.
- [x] **T5 — kesh-api : routes et erreurs** (AC-4 à AC-8, AC-10, AC-11, AC-13, AC-19) : `SetPaymentBody`,
  `set_vat_return_payment`, `get_vat_return_payment_proposal` dans `routes/vat_returns.rs` ; `lib.rs` ;
  `errors.rs` ; `audit_labels.rs` ; `tests/audit_route_registry.rs` (ligne, point (vi) et les cinq compteurs de
  l'AC-10, recomptés : `LIB_ROUTES.len()`, `traced`, le total avec les routes de test, `sans_ecriture`, `tout.len()`) ; `securite.tex:107` et `:113` (AC-10, C-3-12).
- [x] **T5b — kesh-api : échéance et statut au détail** (AC-23) : trois champs de `DetailDuDepot`, calcul dans
  `detail_de`, paramètre `aujourd_hui` de `detail_du_depot` et de `detail_de_l_enregistrement`, passé par chaque
  route depuis `state.horloge.aujourd_hui()`.
- [x] **T6 — i18n** (quatre locales) et **`docs/api-external.md`** (AC-19, AC-20).
- [x] **T7 — Tests HTTP** `crates/kesh-api/tests/vat_return_payment_e2e.rs` (T11 à T16, T20).
- [x] **T8 — Gates** : gate ciblé entre les passes ; gate complet (kesh-db est touché : gate complet même en cours de
  boucle, `CLAUDE.md` § exception `kesh-db`) ; le test pdfium `#[ignore]` joué en local, consigné au journal.

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

kesh-core (sans I/O) :

1. **T1** `parse` accepte `RF18539007547034`, `rf18 5390 0754 7034`, `RF18 5390\u{00A0}0754 7034` → `as_str()`
   `RF18539007547034`, `formatted()` `RF18 5390 0754 7034` ; une référence de longueur minimale et une de 25
   caractères, valides (calculées dans le test par `98 − reste`, jamais recopiées d'un document réel).
2. **T2** refus et raison : `RF19539007547034` → `checksum` ; `RF18` → `length` ; 26 caractères → `length` ;
   `RX18539007547034`, `RF1A539007547034`, `RF18É39007547034`, `RF18-5390` → `format` ; une référence de chiffres de
   contrôle `00`, `01`, `99` construite pour passer le MOD-97 quand c'est possible → `check_digits`.
3. **T3** les tests d'`Iban` existants restent verts (régression du MOD-97 partagé) ; un test de `reste_mod97` sur un
   IBAN et une référence RF connus, et `None` sur un caractère non ASCII.
4. **T4** `trouver_dans` : « Référence RF18 5390 0754 7034 Montant » → une ; deux références distinctes → deux, dans
   l'ordre ; la même deux fois → une ; « PERFRF18539007547034 » → aucune (pas de limite de mot) ; une référence coupée
   par un saut de ligne → aucune ; « rf18 5390… » → trouvée ; « RFC 1234 » → aucune ; une référence invalide → aucune ;
   référence collée à un mot qui la suit (« RF18539007547034CHF ») → **aucune** (groupe entier, jamais coupé) ;
   « RF18 5390 0754 7034 » suivie d'un groupe de chiffres qui, concaténé, valide aussi (construit dans le test par
   `98 − reste`) → **les deux** candidats rendus.
5. **T5** `montants_du_texte` : `CHF 1'234.55`, `1’234.55`, `1 234,55`, `1\u{202F}234.55`, `1234.55`, `-80.00` →
   lus (valeur absolue) ; `12.5`, `1.234,55`, `31.12.2026`, `2026`, `1'23.45` → non lus. *(Annoté le 2026-12-11,
   revue de code P2, L1 : `1 234,55`, espace ordinaire, rend deux candidats `1234.55` et `234.55` — voir AC-16 ; la
   forme univoque reste celle d'U+00A0 et d'U+202F.)*
6. **T6** `montant_de_comparaison` : initial (500 positif), initial à 510 (négatif), initial à l'arrondi de 5
   centimes (`payable` ≠ `payable_rounded` : c'est `payable_rounded` qui est rendu), annual (delta de l'instantané),
   correction (delta et `period_total`), correction sans version remplacée → invariant ; `acomptes_payes` : `None` →
   les valeurs ci-dessus, `instalments_paid` `None` ; `Some(total)` sur un initial → `payable_rounded − total`
   (`Some(0)` → l'impôt entier, un total supérieur → négatif), `instalments_paid = Some(total)`, `basis: "return"` ;
   `Some` sur une correction ou une concordance → invariant.
7. **T7** `notices_du_montant` : égalité → aucune ; écart → `VAT_AMOUNT_DUE_DIFFERS` avec `difference` signée ; signe
   contraire → écart ; correction au total de la période → `EQUALS_PERIOD_TOTAL` **et** `DIFFERS` ; montant > 0 sans
   référence → `VAT_RF_REFERENCE_MISSING` ; montant ≤ 0 sans référence → rien.
8. **T8** `proposer` : QR-facture SCOR + montant → les deux proposés `qr_bill` ; texte seul (référence et montant sur
   la page 2, chiffres sur les pages 1 et 3) → proposés `text`, les montants des pages 1 et 3 ignorés ; deux
   références distinctes → référence `ambiguous` (les deux en `candidates`), le montant restant jugé sur les pages qui
   portent l'une ou l'autre ; deux montants dont un égal à `|computed|` → celui-là, `matchesComputed` ; deux
   montants sans égalité → `ambiguous` ; aucune pièce → `not_found` + `VAT_PAYMENT_NO_PORTAL_PDF` ; signe : référence
   proposée → positif même si `computed` < 0 (avec `DIFFERS`), sans référence et `computed` < 0 → négatif ; QR à SCOR
   invalide → écartée, le texte décide.
8bis. **T19** `echeance_du_paiement` et `statut_du_paiement` (dates fictives) : trimestriel, T3 2026 dû →
   29.11.2026 (60 jours après le 30.9) ; mensuel et semestriel → fin + 60 jours ; annuel (période 1 d'une périodicité
   `Yearly`, exercice 2026) → 28.02.2027, exercice 2027 → 29.02.2028 (bissextile) ; `annual` → `None` (montant dû ou
   remboursement) ; montant nul → `None` ; remboursement déposé le 15.10.2026 → 14.12.2026 ; statut d'un montant nul → `nothing_due`, `interest_from` `None`, à toute date et quelle que soit l'échéance passée (`Some` ou `None`) ; `paid` prime sur `nothing_due` ; rectificatif dû déposé
   après l'échéance de sa période → l'échéance de la période ; statut : `aujourd_hui` = échéance → `open`, sans
   `interest_from` ; échéance + 1 → `overdue`, `interest_from` = échéance + 1 ; rapproché après l'échéance → `paid`,
   `interest_from` `None` ; échéance `None` pour un montant non nul (concordance `annual`) → `open` à toute date.

kesh-db (`crates/kesh-db/tests/vat_returns_payment.rs`, `#[sqlx::test]` sur le squash) :

9. **T9** `set_payment_in_tx` : écrit, `version + 1`, relit ; défense : brouillon, `payment_entry_id` posé (SQL direct
   sur une écriture de fixture), version périmée → `OptimisticLockConflict` ; autre société → `NotFound` (par
   `lock_for_update_in_tx`) ; `NULL` de la référence écrit `NULL`.
10. **T10** l'inventaire clos de l'AC-18 (rougit si un second site écrit l'une des deux colonnes ; sonde négative :
    une chaîne SQL fictive injectée dans le test est bien relevée).

kesh-api (`crates/kesh-api/tests/vat_return_payment_e2e.rs`, par HTTP) :

11. **T11** décompte `filed` initial → `PUT` `200` : `amountDue`, `rfReference` normalisée, `version + 1` ; trace
    `vat_return.payment_set` avec `previous` (nuls), `new`, `computed_amount_due`, `comparison_basis: "return"` ; un
    second `PUT` aux autres valeurs → `previous` = les premières.
12. **T12** refus dans l'ordre de l'AC-5 : autre société et identifiant inconnu → `404` **avec un corps de forme valide mais de contenu
    refusable** (`amountDue: "1.234"`, référence fausse : le `404` précède le contrôle du contenu) ; un corps de forme
    invalide (`amountDue` absent) → `400 VALIDATION_ERROR` nommant `amountDue`, même sur un identifiant inconnu
    (l'extracteur précède) ; sur un décompte existant, `amountDue` à trois décimales (`"1.234"`), non décimal
    (`"1e15"`, `"abc"`) et à la borne, positive et négative (`"1000000000000000"`, `"-1000000000000000"`, soit ±10¹⁵ : seuls cas qui exercent la borne de l'AC-5 (3),
    sans quoi la colonne `DECIMAL(19,4)` déborderait en `500`) → `400 VALIDATION_ERROR` nommant `amountDue`, et
    `"999999999999999.99"` → `200`, et `"1.2300"` → `200` avec `amountDue` égal à 1.23 **en décimal** (le détail rend la colonne, `"1.2300"` : AC-5 (3)) ; `"1."`, `".5"`, `"-"`, `""`, `"1,5"`, `"+5"`, `"1 5"` → `400 VALIDATION_ERROR` nommant `amountDue` ; `"007.5"` et `"-0"` → `200` (`"-0"` : `amountDue` égal à zéro et `new.amount_due` de la trace égal à zéro en décimal, sans signe : jamais `"-0"`) ; référence fausse → `400 VAT_RF_REFERENCE_INVALID` `{ reason: "checksum" }` ; brouillon → `409
    VAT_RETURN_NOT_FILED` ; `payment_entry_id` posé en SQL → `409 VAT_RETURN_PAID` `{ paymentEntryId }` ; version
    périmée → `409 OPTIMISTIC_LOCK_CONFLICT` ; aucun refus n'écrit ni ne trace.
13. **T13** `reopened` et `superseded` → `200` ; correction : montant égal au total de la période → `notices`
    `VAT_AMOUNT_DUE_EQUALS_PERIOD_TOTAL` et `VAT_AMOUNT_DUE_DIFFERS`, montant égal au delta → aucune ; concordance
    annuelle comparée à son delta ; montant > 0 sans référence → `VAT_RF_REFERENCE_MISSING`.
14. **T14** RBAC : Consultation → `403` ; clé `read` → `403 API_KEY_READ_ONLY` ; clé `read-write` → `200`, la trace
    nomme la clé (`actor_type = 'api_key'`).
15. **T15** mêmes valeurs renvoyées (référence écrite autrement : minuscules, blancs) → `200`, aucune trace neuve,
    `version` inchangée.
16. **T16** proposition : brouillon → `409` ; `404` ; Consultation → `403` ; clé `read` → `200` ; aucune pièce →
    `not_found` deux fois + `VAT_PAYMENT_NO_PORTAL_PDF` ; pièce aux octets `%PDF-` illisibles (ou pdfium absent) →
    `200`, `documents[0].read: false`, `reason: "pdf_unreadable"` ; fichier retiré du dossier → `reason: "gone"` ;
    service appelé avec un **lecteur injecté** (texte synthétique) → référence et montant proposés, `version` rendue ;
    aucune trace d'audit écrite par la route.
17. **T17** `#[ignore]` (libpdfium requise, joué en local et consigné) : un PDF synthétique de trois pages produit
    par `printpdf` (dev-dépendance existante, `crates/kesh-api/Cargo.toml:156`) — page 1 et 3 : des chiffres
    fictifs, page 2 : « Référence RF… » et « Montant CHF 1'234.55 » — lu par `extract_text_from_pdf_bytes` puis
    proposé de bout en bout. Aucune donnée réelle dans le dépôt.
17bis. **T20** échéance et statut au détail (HTTP, `AppState` à horloge arrêtée `HorlogeFixe`) : décompte `filed`
    trimestriel dû → `GET /vat-returns/{id}` rend `paymentDueDate` = fin + 60, `paymentStatus: "open"`,
    `interestFrom: null` la veille de l'échéance, puis, l'horloge passée au lendemain, `"overdue"` et `interestFrom` =
    échéance + 1 ; `payment_entry_id` posé en SQL → `"paid"` ; brouillon → les trois `null` ; concordance `annual` de
    montant calculé non nul → `paymentDueDate: null`, `"open"` ; décompte `filed` de montant calculé nul, sans montant confirmé → `paymentDueDate: null`, `paymentStatus: "nothing_due"`, `interestFrom: null`, et de même après confirmation d'un montant nul par le `PUT` (le montant confirmé fixe le statut, C-3-16) ; la réponse du `PUT …/payment` porte les mêmes trois champs ; un montant
    confirmé négatif fait passer l'échéance à `dépôt + 60`.
18. **T18** `errors.rs` : les deux variantes neuves rendent leur statut, leur code et leurs `details` (patron du test
    `vat_return_refused_rend_409_le_code_et_les_details`, `errors.rs:9536`) ; les clés i18n existent dans les quatre
    locales (garde existante des clés).

## Mutations prescrites (chacune doit faire rougir au moins un test, relevé au Change Log)

1. `reste == 1` remplacé par `reste != 0` dans `CreditorReference::parse` → T2.
2. Chiffres de contrôle `00`/`01`/`99` admis → T2.
3. Garde `payment_entry_id` retirée de la route **et** de l'`UPDATE` → T12 (`VAT_RETURN_PAID`) ; retirée de la route
   seule → T12 aussi (la défense rend `OPTIMISTIC_LOCK_CONFLICT`, le test attend `VAT_RETURN_PAID`).
4. Brouillon admis → T12.
5. Comparaison d'une correction au total de la période au lieu du delta → T6, T13.
6. `totals.payable` au lieu de `payable_rounded` → T6 (cas de l'arrondi).
7. Règle de signe inversée → T8.
8. Restriction aux pages de la référence retirée → T8.
9. Priorité de la QR-facture retirée → T8.
10. `previous` omis de l'audit → T11.
11. Écriture faite même aux valeurs identiques → T15.
12. Normalisation des blancs retirée → T1, T15.
13. Borne de 10¹⁵ de `amountDue` retirée → T12 (`"1000000000000000"` rend `500` au lieu de `400`).
14. `aujourd_hui > échéance` remplacé par `>=` → T19 (le jour de l'échéance reste `open`).
15. Périodicité annuelle traitée comme fin + 60 jours (recopie au lieu d'`echeance_de_remise`) → T19.
16. Une échéance rendue pour `annual` → T19, T20.
17. `paid` qui ne prime pas sur `overdue` → T19.
18. Date du jour lue de l'horloge système au lieu de `state.horloge` → T20 (horloge arrêtée) et garde
    `date_du_jour_garde.rs`.
19. Remboursement daté par l'échéance de la période au lieu du dépôt → T19, T20.
20. Montant nul laissé à `open` (le statut `nothing_due` retiré, ou le montant ignoré par `statut_du_paiement`) → T19, T20.

## Dev Notes

### État du code lu (worktree, branche `epic/tva-4b-comptabiliser`, tête `61cf2ecb7`)

- **Schéma** : `crates/kesh-db/migrations/20261211000001_vat_returns.sql:67-70` (`rf_reference VARCHAR(25) NULL`,
  `amount_due DECIMAL(19,4) NULL`, « dû positif, remboursement négatif »), `:113-114` (contrainte de forme). La forme
  normalisée de l'AC-1 est exactement celle que la contrainte admet.
- **Entité** : `crates/kesh-db/src/entities/vat_return.rs:40-77` (`VatReturnRecord`, `rf_reference`, `amount_due`
  lus ; doc « `None` dans tout l'epic », `:61-64`, à récrire).
- **Dépôt** : `crates/kesh-db/src/repositories/vat_returns.rs` — ordre des verrous `:17-44`, inventaire clos `:46-71`,
  `COLONNES` `:97` (lit déjà `rf_reference`, `amount_due`), `lock_for_update_in_tx` `:220`, `relire_pour_maj` `:235`
  (privée : `set_payment_in_tx` vit donc dans ce module), patron d'`UPDATE` gardé `mark_reopened_in_tx` `:583-625`,
  `find_by_id` `:690`.
- **Service des décomptes** : `crates/kesh-api/src/services/depots_tva.rs` — `EXIGENCE_LIRE_DEPOT` `:71`,
  `EXIGENCE_DEPOSER` `:78`, `montant_calcule` `:104`, `DetailDuDepot` `:727` (`computed_amount_due`, `amount_due`,
  `rf_reference` déjà rendus, `:745-748`), `detail_de_l_enregistrement` `:829`, `erreur_du_depot` `:1041`, `Notice`
  `:1458`, `cle_de_la_notice` `:1465`, `notice()` `:1474` (`pub(crate)`), `codes_des_notices` `:1492`,
  `delta_du_depot` `:1760`. `NOTICE_CODES` (`:1445`) est la liste close **de 84-4a** (un test en fixe la longueur,
  `depots_tva_tests.rs:427`) : ne pas l'étendre, poser `NOTICES_DU_PAIEMENT` à part.
- **Routes** : `crates/kesh-api/src/routes/vat_returns.rs` — corps et extracteurs `:82-150`, `auditer` `:306`,
  `details_communs` `:315`, `avec_notices` `:346`, patron complet d'un geste verrouillé et rejoué `rouvrir` `:780-870`
  et `reopen_vat_return` `:874-898`.
- **Enregistrement** : `crates/kesh-api/src/lib.rs` — `comptable_routes` `:678`, routes des décomptes `:770-785`,
  lectures `:1506-1526`. Les mêmes chemins en `GET` (lectures) et `PUT` se fusionnent sans conflit (méthodes
  disjointes, commentaire `:765-768`).
- **Erreurs** : `crates/kesh-api/src/errors.rs` — variantes de 84-3a `:1120-1192`, rendu `:5313-5465`,
  `OPTIMISTIC_LOCK_CONFLICT` `:6851`.
- **Delta** : `crates/kesh-core/src/accounting/vat_returns.rs:1150-1188` (`DeltaDuTotal`, `DeltaDesTotaux`,
  `payable_rounded`), `delta_entre_instantanes`.
- **PDF** : `crates/kesh-api/src/qr_decode.rs` — `PDFIUM_LOCK` `:29`, `DecodeConfig` `:55`, `DecodeError` `:73`,
  `decode_spc_from_pdf_bytes` `:328`, corps à suivre pour le binding et le chargement `:338-391`. Les tests pdfium
  existants sont `#[ignore]` (`:933`) : la CI n'a pas libpdfium (seule l'image Docker l'embarque, `Dockerfile:30-40`).
- **Échéance et date du jour** : `echeance_de_remise` (`crates/kesh-core/src/accounting/vat_annual.rs:865-872`),
  `JOURS_DE_REMISE` (`:55`), `PeriodeCalendaire` (`vat_form.rs:259`), `VatPeriodicity: FromStr`
  (`vat_settings.rs:46`, `:86`) ; `jour_suisse` (`crates/kesh-core/src/horloge.rs:65`) ; `AppState.horloge`
  (`crates/kesh-api/src/lib.rs:122-129`) ; `detail_du_depot` `:816`, `detail_de_l_enregistrement` `:829`,
  `detail_de` `:839` (`services/depots_tva.rs`) et leurs six appelants de `routes/vat_returns.rs` (`:269`, `:407`,
  `:464`, `:713`, `:894`, `:986`).
- **Stockage** : `document_storage::read_document` `:142`, `document_is_intact` `:233` (ou `sha256_of` `:215`).
- **Audit** : `crates/kesh-api/src/audit_labels.rs` — entité `vat_return` `:64`, actions `:264-268`, `message_key`
  `:289` ; `crates/kesh-api/tests/audit_route_registry.rs` point (vi) `:173`, lignes `:563-572`.
- **Sauvegarde et exports** : `vat_returns` est sauvegardée par table (`crates/kesh-db/src/backup.rs:69`) et
  l'export CSV porte déjà `rf_reference` et `amount_due` (`crates/kesh-api/src/exports/csv_tables.rs:1202-1235`) :
  rien de neuf à emporter ; à relire à l'étape 0.

### Ce qui doit être préservé

- Le comportement d'`Iban` (tous ses tests) après l'extraction du MOD-97.
- Le décodage QR de l'import (`inbox_import.rs:931`) : `extract_text_from_pdf_bytes` ne change ni `decode_spc_*` ni
  `DecodeConfig::default()`.
- L'inventaire « jamais réécrite » d'un dépôt et toutes les routes de 84-3a, 84-4a, 84-5 : le geste n'écrit que
  `rf_reference`, `amount_due`, `version` (et `updated_at`, technique).
- Le contrat des routes existantes : seuls changent le texte de `amountDue` dans la documentation, la valeur des
  colonnes après un `PUT`, et trois champs **ajoutés** au détail d'un décompte (AC-23 ; aucun champ retiré ni
  renommé).

### Sécurité

- La proposition lit des fichiers que l'utilisateur a joints : chemin jamais construit depuis un nom d'origine
  (`storage_path` contrôlé par `read_document`), empreinte vérifiée, taille déjà bornée à 10 Mio par 84-6a ; pdfium
  sérialisé par `PDFIUM_LOCK`, pages et pièces bornées (cinq et cinq), texte borné ; en `spawn_blocking`, hors du
  fil d'Axum. Aucun texte du PDF n'est renvoyé, seulement les candidats.
- Rien n'est écrit par la proposition ; la confirmation reste un geste de Comptable ou d'Administrateur, tracé.

### Inventaire des sites qui écrivent `rf_reference` et `amount_due` (AC-18, à recompter à l'étape 0)

| Site | Écrit | Garde |
|---|---|---|
| `set_payment_in_tx` (tva4b-3) | `rf_reference`, `amount_due`, `version` | statut ≠ `draft`, `payment_entry_id IS NULL`, version (route et `UPDATE`) |
| `create_draft_in_tx` (84-1) | rien (colonnes laissées NULL ou posées NULL) | inventaire du test |
| restauration (`TABLES_TO_TRUNCATE`, import d'installation) | tout | geste d'installation, angle mort assumé (conception § 11, risque 5) |

Aucun autre site : `settlement_entry_id` (tva4b-1) et `payment_entry_id` (tva4b-4) sont d'autres colonnes, hors de
cet inventaire.

### Dérogation à la règle de splitting

La story touche **cinq** crates ou dossiers (`kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `docs/`) ; à
l'intérieur de `kesh-api`, quatre modules (`routes/vat_returns.rs`, `services/paiement_tva.rs` neuf, `qr_decode.rs`,
et `services/depots_tva.rs` pour les trois champs du détail, AC-23, ajoutés par C-0-13 du registre de l'epic, qui
confirme aussi que la story reste unique).
Compté finement, le seuil de cinq est franchi. Elle reste unique : elle est **déjà découpée au kickoff** (C-0-10 ;
consigne de l'orchestrateur : ne pas la découper davantage), la confirmation (`PUT`) et la proposition (`GET`)
partagent la même règle de comparaison et d'avertissement (`notices_du_montant`) et la même règle RF, et la
proposition seule ne livrerait rien d'utilisable sans le `PUT`. Découpage possible si la validation le demande,
**non appliqué** : tva4b-3a (`CreditorReference`, `PUT`, comparaison, audit) puis tva4b-3b (lecture du texte du PDF,
`GET …/proposal`). Risque accepté : une revue plus large ; mitigé par les tests purs de `kesh-core` (T1 à T8).

### Dépendances (à recontrôler à la validation et à l'étape 0)

- **84-1** (livrée) : colonnes `rf_reference`, `amount_due`, contrainte de forme ; `VatReturnRecord` ;
  `lock_for_update_in_tx` (rangs 1, 2 et 4) ; `relire_pour_maj` ; `find_by_id` ; inventaire clos du module.
- **84-3a** (livrée) : `services/depots_tva.rs` (`EXIGENCE_DEPOSER`, `montant_calcule`, `detail_de_l_enregistrement`,
  `Notice`, `notice()`, `codes_des_notices`, `erreur_du_depot`) ; `avec_notices`, `details_communs`, `auditer` de la
  route ; `404 VAT_RETURN_NOT_FOUND` ; section « Les décomptes déposés » de `docs/api-external.md`.
- **84-4a** (livrée) : `supersedes_id` toujours posé sur une `correction` ; `delta_entre_instantanes` et
  `DeltaDesTotaux.payable_rounded` ; statuts `reopened` et `superseded`.
- **84-5** (livrée) : l'instantané d'une concordance porte le delta (C-5-2) : son `payable_rounded` est le montant
  de comparaison.
- **84-6a** (à développer, **avant** cette story) : la lecture des pièces d'un décompte filtrée par `company_id` et
  `vat_return_id`, rendant `VatReturnDocumentRecord` (`kind`, `storage_path`, `sha256`, `original_filename`,
  `uploaded_at`) ; les pièces `portal_pdf` contrôlées `%PDF-` et bornées à 10 Mio ; refus d'une pièce sur un
  brouillon ; **la définition unique** de `409 VAT_RETURN_NOT_FILED` (variante d'`AppError` et clé i18n), que cette
  story réemploie. Si 84-6a n'est pas fusionnée à l'étape 0 : la story attend (C-0-1).
- **tva4b-1** : la migration `20261215000001_vat_return_payment.sql` (nom au registre de l'epic, C-0-12 :
  `payment_entry_id BIGINT NULL`, FK, index), **et** le champ `payment_entry_id: Option<i64>` ajouté à
  `VatReturnRecord` et à `COLONNES` (sinon cette story n'ajoute que le champ, T0) ; la même définition de `VAT_RETURN_NOT_FILED` pour ses refus. Les deux
  stories écrivent l'inventaire clos du module `vat_returns.rs` (puces distinctes : à la fusion, garder les deux) ;
  toutes deux ajoutent des champs à `DetailDuDepot` (tva4b-1 `paymentEntryId`, celle-ci les trois de l'AC-23, qui
  lisent `payment_entry_id`) : à la fusion, garder les deux.
- **tva4b-4** : lit `rf_reference` (forme normalisée de l'AC-1) et `amount_due` (signé) pour proposer le paiement
  (il emploie `CreditorReference::trouver_dans` de l'AC-3, règle unique et publique, pour lire les références
  normalisées des champs d'une transaction : D-3.4 de sa fiche, sans seconde règle de texte) ; écrit `payment_entry_id`, ce qui ferme le `PUT` (`409 VAT_RETURN_PAID`) ; l'annulation
  du rapprochement le remet à NULL et rouvre le `PUT`. tva4b-4 peut réemployer `montant_de_comparaison` s'il a besoin
  du montant calculé.
- **Écarts que tva4b-5 doit reprendre (validation P1)** : sa fiche attend (D-2) `warnings[]` — cette story rend
  `notices` (`{ code, params, message }`, forme de 84-4a) — et une proposition plate `{ rfReference, amountDue,
  documentId, warnings[] }` — celle de l'AC-17 est structurée par statut ; tva4b-5 s'aligne sur la forme d'ici
  (C-0-13 du registre de l'epic). `paymentDueDate`, `paymentStatus` (`open` | `paid` | `overdue` | `nothing_due`) et `interestFrom`
  sur `GET /vat-returns/{id}` : **servis par cette story** (AC-21 à AC-23, C-0-13 du registre de l'epic, décision
  postérieure à la validation P1), `null` sur un brouillon ; l'échéance d'un remboursement est `dépôt + 60 jours`
  (Q-3-5), ce que les phrases de tva4b-5 (Q-5-3) doivent dire.
- **tva4b-5** : l'écran consomme la réponse du `PUT` (le détail plus `notices`), la forme de la proposition (AC-17)
  et `version` ; il traduit les notices par `code` et `params` ; il écrit au manuel FR (`rapports-comptables.tex`,
  dans la sous-section « Payer le décompte », `\label{sec:decompte-tva-payer}`, tva4b-5 AC-16) un paragraphe
  « Référence de paiement et montant » qui dit : la proposition lue
  du PDF du portail et qu'elle n'est jamais enregistrée d'office ; la référence RF contrôlée (ISO 11649) ; la
  convention de signe ; l'écart signalé, jamais refusé ; pour un rectificatif, la différence avec la version
  précédente et l'avertissement « total de la période » ; plus de changement une fois le paiement rapproché ; il
  fournit les captures (cette story n'a aucun contrôle visible).
- **Epic 83** : rien au-delà de ce que 84-3a réemploie.
- **Epic 86** (TDFN, taux forfaitaire) : aucune branche de méthode ici ; un décompte TDFN déposé (après l'Epic 86)
  passe par les mêmes routes, son montant de comparaison étant le `payable_rounded` de son instantané.
- **Epic 87** (acomptes) : `vat_instalments.rf_reference` réemploiera `CreditorReference`, et l'échéancier (87-4)
  `echeance_du_paiement` (AC-21) ; le « reste à payer »
  d'un décompte annuel avec acomptes (87-5a AC-10) passe par `montant_de_comparaison`, seule définition, dont cette
  story pose déjà l'argument `acomptes_payes: Option<Decimal>` et le champ `instalments_paid` (AC-9, C-3-20) : 87-5a
  n'en change pas la signature, il passe `Some(total)` pour la version retenue et expose `instalments_paid` (réponse,
  trace) ; cette story n'expose ce champ nulle part.
- **Epic 88** : `edit_permission` non consulté (AC-12) — aucun geste sur une écriture.

### Project Structure Notes

- Neufs : `crates/kesh-core/src/types/{mod97.rs, creditor_reference.rs}`,
  `crates/kesh-core/src/accounting/{vat_payment.rs, vat_payment_tests.rs}`,
  `crates/kesh-api/src/services/paiement_tva.rs`, `crates/kesh-db/tests/vat_returns_payment.rs`,
  `crates/kesh-api/tests/vat_return_payment_e2e.rs`.
- Modifiés : `kesh-core/src/types/{mod.rs, iban.rs}`, `kesh-core/src/accounting/mod.rs`,
  `kesh-db/src/repositories/vat_returns.rs`, `kesh-db/src/entities/vat_return.rs`,
  `kesh-api/src/{qr_decode.rs, errors.rs, lib.rs, audit_labels.rs}`, `kesh-api/src/routes/vat_returns.rs`,
  `kesh-api/src/services/{mod.rs, depots_tva.rs}` (AC-23), `kesh-api/tests/audit_route_registry.rs`, locales `kesh-i18n` (quatre),
  `docs/api-external.md`, `docs/manual/fr/chapitres/administration/securite.tex` (AC-10).
- Aucune migration ; aucun fichier frontend ; aucun `.tex` du manuel utilisateur, un seul `.tex` du manuel
  d'administration (`docs/manual/fr/chapitres/administration/securite.tex`, `:107` et `:113`, C-3-12) ; aucun PDF de
  manuel ; aucun `CHANGELOG.md`.

### References

- Conception finale § 0 (principes 5, 6), § 6.2, § 6.3, § 11 (risque 5) ; `droit-tva.md` § 6, § 8, § 9.3 (arrondi
  aux 5 centimes de 500/510).
- Fichier d'epic (noms partagés, ligne tva4b-3) ; registre de l'epic (C-0-1, C-0-2, C-0-13, Q-0-2, Q-0-3) ; registre de
  l'Epic 84 (C-0-8, C-0-9, C-0-10, C-0-11, C-0-13, C-3a-18, C-5-2, C-6a-3).
- `CLAUDE.md` § Review Iteration Rule (inventaire des sites non résolus), § Migration breaking policy (aucune
  migration), § Règle de splitting préventif, § « Un appariement automatique propose, il ne crée jamais ».

## Notes de version

- **Ajouté** — La référence de paiement RF et le montant d'un décompte de TVA déposé : `PUT
  /api/v1/vat-returns/{id}/payment` les enregistre (référence contrôlée selon ISO 11649, montant positif à payer ou
  négatif à rembourser) et signale, sans refuser, un écart avec le montant calculé par Kesh — pour un rectificatif,
  la différence avec la version précédente ; `GET /api/v1/vat-returns/{id}/payment/proposal` les propose d'après le
  PDF du portail joint au dépôt, sans rien enregistrer. Une fois le paiement rapproché, ils ne se changent plus.
- **Ajouté** — Le détail d'un décompte (`GET /api/v1/vat-returns/{id}`) rend l'échéance du paiement
  (`paymentDueDate` : 60 jours après la fin de la période, fin février en périodicité annuelle, aucune pour une
  concordance annuelle ; 60 jours après le dépôt pour un remboursement), son statut (`paymentStatus` : ouvert, payé,
  en retard, rien à payer) et le premier jour de retard (`interestFrom`) ; Kesh ne calcule aucun intérêt.
- **Changé** — `amountDue` et `rfReference` du décompte portent désormais les valeurs confirmées (`null` avant).
  Aucun autre changement de contrat d'une route existante (trois champs ajoutés au détail, aucun retiré).

## Choix autonomes et questions produit

### Choix

- **C-3-1** — `CreditorReference` dans `kesh-core/src/types` (à côté d'`Iban`), MOD-97 extrait en une fonction
  partagée avec `Iban` ; la copie de `kesh-qrbill` reste (sixième module), issue à ouvrir. Alternatives : type dans
  `kesh-qrbill` (que `kesh-db` et la réconciliation n'ont pas à importer) ; troisième copie (DRY). Réversible.
- **C-3-2** — `PUT` admis sur `filed`, `reopened`, `superseded` (même liste que les pièces, C-6a-3). Alternative :
  `filed` seul (un dépôt rouvert reste pourtant à payer).
- **C-3-3** — Refus jugés dans la route sur la ligne verrouillée, `UPDATE` gardé en défense, sans variante neuve de
  `RefusDecompte`. Alternative : deux variantes de `RefusDecompte` (exhaustivité de `errors.rs` à étendre).
- **C-3-4** — Avertissements par la forme `Notice` de 84-4a, liste close propre `NOTICES_DU_PAIEMENT` ; réponse =
  détail + `notices` (`avec_notices`). Alternative : `warnings` neuf (deux formes pour la même chose).
- **C-3-5** — Valeurs identiques : aucune écriture, aucune trace, `version` inchangée. Alternative : écrire quand
  même (trace sans changement).
- **C-3-6** — Rejeu `retry_app_on_deadlock`, opération `vat_returns::set_payment` (cycle réel sentinelle / écrivain
  du journal).
- **C-3-7** — Lecture du texte dans `qr_decode.rs` sous le même `PDFIUM_LOCK` (deux verrous permettraient deux appels
  pdfium simultanés), en `spawn_blocking`, cinq pages et cinq pièces au plus, texte borné à 64 Kio par page.
- **C-3-8** — Une pièce illisible, absente ou altérée ne fait jamais échouer la proposition (`200`, `documents[].read:
  false` et une notice).
- **C-3-9** — Aucun gel : le geste n'écrit aucune écriture ; `edit_permission`, verrou de période et exercice clos ne
  s'y appliquent pas.
- **C-3-10** — `amountDue` à deux décimales au plus, valeur absolue < 10¹⁵ (colonne `DECIMAL(19,4)`), zéro admis.
- **C-3-11** — `rfReference` vide ou blanche = `null`.
- **C-3-12** — Aucun `.tex` du **manuel utilisateur** dans cette story (aucun contrôle visible) ; le paragraphe du
  manuel et ses faits sont remis à tva4b-5 (Dépendances). Le **manuel d'administration** est en revanche touché
  (validation P7) : `securite.tex:107`, dont la garde `le_manuel_dit_le_compte_du_registre` exige le compte des
  routes tracées et le total de `LIB_ROUTES` (la route neuve fait rougir les deux phrases sinon : 181 → 182, 190 → 191 aujourd'hui, à recompter), et `securite.tex:113`, qui énumère les rangs et les actions
  d'audit des décomptes (reprise croisée depuis tva4b-7 P1, dont C-7-12 reste le filet) ; `.tex` seul, aucun PDF.
  Alternative : laisser `:113` à tva4b-7 (le gate de cette story rougirait quand même sur `:107`).
- **C-3-13** — Proposition réservée à Comptable et Administrateur (ceux qui confirment ; lecture pdfium coûteuse) ;
  clés `read` admises.
- **C-3-14** — `404` avant le contrôle du corps (patron de la réouverture).
- **C-3-15** — Heuristique de lecture : QR-facture prioritaire ; montants du texte cherchés sur la seule page de la
  référence, lignes aux mots de `MOTS_DU_MONTANT` ; égalité au montant calculé pour départager ; point des milliers
  non lu. Aucune mise en page du portail n'est connue du dépôt : la proposition rend « aucun » plutôt qu'un faux.
  La QR-facture prime pour le **montant** seulement : une SCOR valide et une référence du texte qui l'allonge par
  hasard (AC-3, une fois sur 97) rendent une référence `ambiguous`, sûre (jamais un faux) ; l'utilisateur tranche.
- **C-3-16** — Le sens qui fixe l'échéance (AC-21) : le montant confirmé s'il est posé, sinon le montant calculé ;
  montant nul → aucune échéance et statut `nothing_due` (jamais `open` à perpétuité, ni `overdue` : C-3-19). Alternative : le seul montant calculé (un
  remboursement confirmé contre un calcul dû serait daté faux). Réversible.
- **C-3-17** — `paid` prime toujours et ne porte aucune date d'intérêt (Kesh ignore la date de valeur du paiement
  face à l'échéance ; l'AFC facture l'intérêt) ; l'échéance et le statut sont calculés à la lecture, jamais
  stockés, sur toute réponse de détail (AC-23). Alternatives : colonne d'échéance (migration, valeur figée) ;
  champs sur la seule route `GET` (deux formes du même détail). Réversible.

- **C-3-19** — Un décompte dont le montant à payer est nul (confirmé s'il est posé, sinon calculé : C-3-16) n'a pas
  d'échéance (AC-21) et son statut est `nothing_due`, valeur de la liste close de l'AC-22 (alignée sur le refus
  `nothing_due` du règlement groupé, 43-2, et sur l'Epic 87-4) ; `paid` prime encore, et `interestFrom` reste `null`.
  Alternative : le laisser `open` sans échéance (jamais clos, bruit à l'écran). Décision de l'orchestrateur, relevée
  par la validation P2 de tva4b-5. Réversible (valeur calculée à la lecture, rien de stocké).

- **C-3-18** — Grammaire de `amountDue` (AC-5 (3)), jugée sur le texte avant toute conversion : un décimal avec `.`
  seul séparateur (chiffres de part et d'autre s'il y a un `.`), signe `-` facultatif, blancs de bord retirés
  (`str::trim`), `-0` ramené à zéro sans signe, zéros de
  fin de la partie décimale ignorés, au plus deux décimales ensuite, valeur absolue < 10¹⁵ ; le détail rend la colonne à
  quatre décimales, la « normalisation » ne change pas la forme rendue. Grammaire du relevé saisi à la main
  (`parse_decimal`, `kesh-core/src/bank_imports/manual.rs:756` : `+5`, `5.`, `.5`, `1e3` refusés, bornes jugées sur
  le texte, lecture par `Decimal::from_str_exact`), reprise plutôt qu'une neuve ; seules les bornes diffèrent (quinze
  chiffres entiers au lieu de treize) et le retrait des blancs de bord. Le développement factorise la fonction ou
  l'imite, au choix de l'étape 0 (sans effet sur le comportement) ; la lecture de `-0` par `parse_decimal` rend un zéro
  signé (`-value`) : la fiche exige le zéro sans signe, la normalisation (`Decimal::ZERO`) reste à faire après la lecture.
  Le `,`, le `+` et les séparateurs de milliers sont refusés (`400 VALIDATION_ERROR`, nomme `amountDue`) : l'API est
  appelée par l'écran, qui envoie la forme normalisée, et la lecture du texte (AC-16) est seule à accepter le `,` et
  le groupement. Alternative : accepter le `,` décimal dans le corps (deux grammaires pour un même champ, la lecture
  du texte et le corps ne s'accorderaient plus). Réversible par élargissement, non par resserrement.

- **C-3-20** — *(Validation P7, reprise croisée depuis 87-5a P1.)* `montant_de_comparaison` porte dès cette story
  l'argument `acomptes_payes: Option<Decimal>` et `Comparaison` le champ `instalments_paid` (AC-9) ; chaque appelant
  d'ici passe `None`, et la branche `Some` (initial seulement, `payable_rounded − total`) est éprouvée par T6. Ainsi
  l'Epic 87 ne change pas la signature d'une fonction déjà appelée par le `PUT` et la proposition, il passe `Some` pour la version
  retenue. Alternative : laisser 87-5a ajouter l'argument (une signature changée après coup, tous les appelants
  repris). Sans effet sur le comportement de cette story (toujours `None`). Réversible.
- **C-3-21** — *(Validation P7, reprise croisée depuis tva4b-5 P3.)* Message servi de `VAT_PAYMENT_NO_PORTAL_PDF`
  (AC-19). La phrase proposée par tva4b-5 (« Kesh n'a trouvé ni référence ni montant dans le PDF du portail :
  saisissez-les depuis sa partie paiement. ») suppose un PDF lu ; or cette notice dit l'**absence** de toute pièce
  `portal_pdf` (AC-15 règle 4) : la phrase retenue dit l'absence et les deux remèdes (saisir, ou joindre le PDF).
  Alternative : la phrase de tva4b-5 telle quelle (fausse pour ce cas). Réversible (texte du catalogue).

### Questions produit

- **Q-3-1** — **Quel montant porte une version `correction`** : le total de la période selon le portail, ou le
  delta ? Tranché comme la conception (§ 4 et § 6.3 : « seul le delta se comptabilise » ; § 6.2 : le PDF de **ce**
  dépôt porte la partie paiement de **ce** dépôt) : **le montant que le portail demande pour ce dépôt, attendu égal à
  la différence avec la version remplacée** ; la comparaison se fait au delta, et un montant égal au total de la
  période est signalé (`VAT_AMOUNT_DUE_EQUALS_PERIOD_TOTAL`), jamais refusé. Suivi : delta, signalé.
- **Q-3-2** — La référence et le montant d'une version **rouverte ou remplacée** se saisissent-ils ? Suivi : oui
  (C-3-2) — le dépôt a été envoyé et peut rester à payer.
- **Q-3-3** — La référence RF est-elle **obligatoire** ? Suivi : non — un remboursement n'en a pas ; un montant à
  payer sans référence est signalé (`VAT_RF_REFERENCE_MISSING`).
- **Q-3-4** — La proposition est-elle ouverte au rôle **Consultation** ? Suivi : non (C-3-13).
- **Q-3-5** — **Quelle échéance pour un remboursement** ? L'échéance de remise de la période (art. 86 al. 1) vaut
  pour un montant dû ; pour un remboursement, l'intérêt rémunératoire court dès le 61e jour suivant la réception
  du décompte (art. 88 al. 4 LTVA ; `droit-tva.md` § 6 n'en garde que « dès le 61e jour » : texte à relire à
  l'étape 0). Suivi : échéance = jour du dépôt + 60 jours, premier jour de retard le 61e ; un remboursement déposé
  tôt n'est donc pas dit « en retard » à l'échéance de la période (un faux signal serait du bruit, principe 5).
- **Q-3-6** — *(Validation P7.)* Une proposition dont les pièces ont été lues sans rien trouver (`not_found` pour la
  référence et le montant, aucune pièce illisible) porte-t-elle une notice servie, comme l'absence de PDF ? Suivi :
  **non** — le statut `not_found` de chaque champ est lui-même le signal, déjà fermé et stable ; l'écran le rend par
  son propre libellé de statut. Ajouter une sixième notice changerait la liste close (`NOTICES_DU_PAIEMENT`) pour dire
  ce que le statut dit déjà. La phrase « Kesh n'a trouvé ni référence ni montant dans le PDF du portail… » de
  tva4b-5 convient à ce cas-là, comme libellé de l'écran (à reprendre par tva4b-5, C-5-14).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (modèle A), skill `bmad-dev-story`, mode non interactif.

### Debug Log References

Journaux sous `kesh-gate-logs/epic-tva/epic-84b/e84b3/` (`core-rouge`, `core-1`, `core-2`, `mut-*`,
`clippy*`, nextest et frontend : voir « Gates réellement exécutés »).

### Completion Notes List

**Étape 0 — lignes relues au code (worktree, tête `a81238a12` de tva4b-1 développée)** :

- `crates/kesh-api/tests/audit_route_registry.rs` (recompte des cinq compteurs, condition de clôture de la
  validation) : `assert_eq!(LIB_ROUTES.len(), 194` (l. 1363), `traced, 185` (l. 1442), total
  `LIB_ROUTES.len() + TEST_ENDPOINT_ROUTES.len()` `199` (l. 1514), `sans_ecriture, 158` (l. 1930),
  `tout.len(), 199` (l. 2001) ; point (vi) « quarante-six » (l. 182). Les valeurs de la fiche (190, 181, 195,
  156, 195, « quarante-cinq ») étaient d'avant tva4b-1 et l'Epic 84 complet. Après la route tracée neuve :
  **195, 186, 200, 159, 200, « quarante-sept »** — chacun recompté par la garde au gate (voir plus bas).
  Recompte lexical du point (vi) (`retry_` dans le corps des handlers `SansEcritureAuJournal`, script jetable) :
  50 sites, contre 46 écrits — le motif compte aussi des faux positifs (`retry_after`…) ; le chiffre écrit est
  augmenté de un, l'écart est signalé comme issue au registre des issues de l'epic tenu par l'orchestrateur
  (point (vi) tenu par aucun test, à recompter par un détecteur ou à retirer), non corrigé ici. *(Phrase corrigée à
  la revue de code P1, L5 : elle renvoyait à une issue « ci-dessous » qui n'y figurait pas.)*
- `docs/manual/fr/chapitres/administration/securite.tex:107` : « 185 des 194 routes à verbe mutant » et
  « 185 + 4 + 5 = 194 » → **186 des 195** et **186 + 4 + 5 = 195** ; `:113` : item des décomptes déposés,
  complété (deux routes, rangs, `vat_return.payment_set`).
- Lignes qui ont bougé, corrigées dans le code écrit (la fiche n'est pas réécrite) : `read_document`
  `document_storage.rs:408` (fiche `:142`), `sha256_of` `:481` (fiche `:215`), test patron des refus
  `errors.rs:9753` (fiche `:9536`), `parse_decimal` `kesh-core/src/bank_imports/manual.rs:821` (fiche
  `:756`), `message_key` `audit_labels.rs:296`, actions `:264-277`, `DetailDuDepot`
  `services/depots_tva.rs:731`, `detail_de` `:846`, section « Les décomptes déposés »
  `docs/api-external.md:2678`, § 10 `:3283`, ligne `VAT_RETURN_NOT_FILED` `:3414`. Vérifiés justes :
  `echeance_de_remise` `vat_annual.rs:865`, `JOURS_DE_REMISE` `:55`, `jour_suisse` `horloge.rs:65`,
  `lock_for_update_in_tx` `repositories/vat_returns.rs:233`, `relire_pour_maj` `:248`.
- **tva4b-1** : `payment_entry_id` est dans `VatReturnRecord` et `COLONNES` (`vat_returns.rs:113`) — rien à
  ajouter ; ses noms (`erreur_du_depot`, `VatReturnNotFiled` élargie par C-1-26) réemployés ; les appelants de
  `detail_de_l_enregistrement` sont **huit** (tva4b-1 en ajoute deux : `settle_vat_return`,
  `cancel_vat_return_settlement`), non six.
- **84-6a** : `VAT_RETURN_NOT_FILED` (`errors.rs:1183`, une définition) réemployée, `details { vatReturnId,
  status: "draft" }` ; lecture des pièces par `vat_return_documents::list_by_return` (filtrée `company_id`,
  `vat_return_id`), filtrée ici au genre `portal_pdf` par `GenreDePiece::depuis`.
- **Reprises croisées** (`reprises-croisees.md`) : l. 2 (`trouver_dans` publique, références normalisées) —
  appliqué ; l. 10 (message servi de `VAT_PAYMENT_NO_PORTAL_PDF`, `nothing_due`) — appliqué, phrase de
  C-3-21 dans les quatre locales ; l. 11 (`acomptes_payes: Option<Decimal>`) — appliqué, `None` partout ;
  l. 18 (codes au § 10, routes et action à `securite.tex:113`) — appliqué ; l. 19 (paragraphe du manuel
  utilisateur dans `sec:decompte-tva-payer`) — tva4b-5, rien ici ; l. 31 (`instalments_paid` exposé par 87-5a
  seulement) — tenu : le champ n'est exposé ni dans la réponse ni dans la trace.
- Registre de l'epic : aucune contradiction avec C-0-1 à C-0-19 relevée.

**Choix de développement** (à reporter au registre) :

- **C-3-22** — La date du jour du détail (AC-23) est lue de la `Lecture` (`lecture.aujourd_hui()`, qui porte
  `state.horloge` : `AppState::lecture`, `lib.rs:221`), et non passée en paramètre `aujourd_hui` par chacun des
  huit appelants. Même horloge, même garde (aucune horloge système) ; la signature de `detail_du_depot` et de
  `detail_de_l_enregistrement` ne change pas (huit sites de moins à tenir). Alternative : le paramètre de la
  fiche. Sans effet sur le comportement. Réversible.
- **C-3-23** — La version remplacée est relue, dans la transaction du `PUT`, par `list_by_year_on` (patron de
  `rouvrir`), et non par `find_by_id(&mut *tx, …)` : la forme générique `Acquire` sur la connexion de la
  transaction rendait le futur du handler non `Send` (axum refusait le handler). Ligne déjà verrouillée
  (rang 4, même période). Sans effet sur le comportement.
- **C-3-24** — Le message de `409 VAT_RETURN_NOT_FILED` (C-1-26, « joindre une pièce ou comptabiliser ») n'est
  pas récrit pour nommer le paiement : il reste vrai (le décompte n'est pas déposé), et le fichier appartient
  à tva4b-1. Alternative : l'étendre (quatre locales). Réversible.
  *(Annoté le 2026-12-12 : remplacé par C-0-20 de l'epic TVA-4b, décidé à l'intégration de tva4b-3 — un message
  par route, dont `error-vat-return-not-filed-payment` pour le paiement ; le texte de C-1-26 cité ici n'existe
  plus.)*
- **C-3-25** — Les montants des `params` des notices, de la proposition et de la trace s'écrivent à deux
  décimales (`montant_en_texte`, zéro sans signe) ; le détail rend la colonne à quatre décimales (inchangé).
- **C-3-26** — Groupement des milliers de `montants_du_texte` : le **même** séparateur dans tout le nombre
  (« 1'234 567.00 » n'est pas lu). Sans effet hors d'un texte mêlé.
- **C-3-27** — Revue de code P2, L2 : la lecture nue du dernier groupe d'un montant groupé par des espaces
  ordinaires n'est émise que si ce groupe ne commence pas par `0` (« 10 000.00 », « 1 050.00 », « 5 000.00 » :
  un seul montant ; un groupe `050` ne s'écrit jamais `50.00` seul). Alternative : tout émettre (les montants
  ronds en milliers, les plus fréquents, devenaient `ambiguous` avec `0.00` en candidat). Réversible.
- **C-3-28** — Revue de code P2, L3 : l'égalité au montant calculé ne départage **pas** en faveur d'une valeur
  qui n'est lue que comme **queue** d'un montant groupé par des espaces ordinaires (« 1 234.55 » imprimé, calcul
  234.55 : la queue, proposée seule, n'aurait déclenché aucune notice d'écart — un faux montant muet) ; la
  proposition est `ambiguous`, les deux lectures restent aux `candidates`. La **forme la plus sûre** est retenue :
  signaler plutôt que départager. Une valeur lue aussi seule sur une autre ligne n'est pas une queue. Alternative :
  proposer la queue avec la notice d'écart (fausse : la valeur égale le calcul). Coût : « Page 3 100.00 » avec un
  calcul de 100.00 demande un choix à l'utilisateur. Réversible.
- **C-3-29** — Revue de code P2, L9 : un rectificatif dont la version remplacée manque (invariant rompu) :
  la proposition et le `PUT …/payment` rendent `409 VAT_RETURN_SUPERSEDED_MISSING` (`details { vatReturnId }`,
  `comparaison_de`, quatre locales, § 10 de `docs/api-external.md`) au lieu d'un `500` ; le détail se rend comme
  avant, et `paymentStatus` y vaut `paid` si `payment_entry_id` est posé (ni échéance ni intérêts). Alternative :
  champs nuls à la proposition (aucune comparaison sûre à rendre). Réversible.

**Écarts à la fiche** : compteurs et lignes ci-dessus ; C-3-22 (date par la `Lecture`) ; `proposer` reçoit
les pièces illisibles à part (`illisibles: &[(document_id, raison)]`) pour dire l'absence de PDF et une notice
par pièce ; `notices_du_montant` rend `(code, params)` (`Avis`) ; le test `tests/services_motif.rs` passe de 24
à 25 fichiers de `services/` (fichier non nommé par la fiche) ; un fichier frontend touché
(`vat-refusals.test.ts`, garde des codes `VAT_*` du § 10 : + `VAT_RF_REFERENCE_INVALID`, `VAT_RETURN_PAID`) ;
`common/tva.rs` reçoit `setup_sur` (un état au dossier des documents propre). Le test pdfium T17 est écrit
(`qr_decode.rs`, `#[ignore]`) mais **non joué** : aucune `libpdfium.so` sur la station. Gardes du dépôt mises à
jour au premier gate complet : `vat_returns_ecritures_closes.rs` (site `set_payment_in_tx`),
`kesh-db/tests/lexique_sondes.rs` (deux modules de test `#[path]`), exemple « 1234.55 » des messages de
`amountDue` remplacé par « 81.00 » (garde `textes_coherents`, qui le lisait comme un numéro de compte),
`montant_en_texte` passé par `format_two_decimals` (garde `arrondi_centime_garde`, liste close des précisions).
*(Annoté le 2026-12-11, revue de code P2, L5 : le « non joué » du test pdfium T17 vaut à la date de ces notes ; T17 a
été **joué à la remédiation de la revue P1, 1/1 vert** (`e84b3/t17.log`), puis étendu et rejoué à la remédiation P2.)*

**Gates réellement exécutés** (place 1, kesh-mariadb-dev2) :

- `cargo fmt --all -- --check` : vert (dernier commit de code).
- kesh-core : rouge d'abord (`core-rouge` : 3 erreurs de compilation, tests sans code) ; puis `core-1` et `core-2`
  : **966/966**.
- clippy workspace `-D warnings` : `clippy1` et `clippy2` rouges (handler non `Send` → C-3-23 ;
  `unnecessary_sort_by`), `clippy3` vert ; **`clippy-final` vert** sur l'arbre du dernier commit de code.
- nextest complète `complet1` : 8921 exécutés, **6 échecs** (quatre gardes du dépôt et deux tests neufs : décompte de
  traces de T12, identifiant de la pièce en T16) ; corrigés ; ciblée `cible1` (sept binaires, kesh-core compris) :
  1052/1052 ; **`final` : 8921 exécutés, 8921 passés, 29 ignorés** (arbre du dernier commit de code).
- Frontend `final` : check, lint-i18n-ownership, **test:unit 507 fichiers / 8925 tests**, build — **verts**
  (`front1`, lancé avant les derniers correctifs, interrompu après check et lint, verts aussi).
- E2E Playwright : non lancé (aucun écran ni spec changé).
- ⚠️ Constat de station : la cible cargo partagée de l'epic (`kesh-targets/e84b`) reprend pour « fraîches » les
  bibliothèques compilées depuis un **autre** worktree (dep-info relatif, mtimes plus anciens) : `mut-http-a` et
  `-a2` ont compilé kesh-db et kesh-api d'une autre story (`set_payment_in_tx` introuvable). Contourné par un
  `touch` des fichiers de la story avant chaque gate ; signalé à l'orchestrateur.

**Mutations jouées** (chacune rouge, puis code rétabli à l'octet, `git diff` vide) :

- kesh-core : M1 (`reste == 0` refusé seul) → T2, T8 ; M2 (`00/01/99` admis) → T2 ; M5 (correction comparée au
  total) → T6, T7 ; M6 (`payable` au lieu de `payable_rounded`) → T6 ; M7 (règle de signe) → T8 ; M8 (pages sans
  référence lues) → T8 ; M9 (priorité de la QR-facture retirée) → **survivait**, test T8 renforcé (QR-facture
  hors montant calculé, `ccc740e3b`), puis rouge ; M12 (blancs Unicode) → T1 ; M14 (`>=`) → T19 ; M16 (échéance
  d'une concordance) → T19 ; M19 (remboursement à l'échéance de la période) → T19 ; M20 (`nothing_due` retiré) → T19.
- HTTP (`mut-http-a3`, quatre mutations disjointes d'un même run, chacune sur son test) : M3 (garde « payé » de la
  route retirée) → T12 (`OPTIMISTIC_LOCK_CONFLICT` au lieu de `VAT_RETURN_PAID`) ; M10 (`previous` omis) → T11 ;
  M11 (écriture aux valeurs identiques) → T15 ; M18 (horloge système au détail) → T20 et sept tests de
  `date_du_jour_garde`. `mut-http-m13` : M13 (borne de 10¹⁵ retirée) → T12 (`DATA_LENGTH_OR_RANGE`).
- Non jouées : M4 (brouillon admis : la défense de l'`UPDATE` rend alors `OPTIMISTIC_LOCK_CONFLICT`, T12 attend
  `VAT_RETURN_NOT_FILED` — rouge par construction, non exécuté faute de place de gate), M15 et M17 (couvertes par
  les assertions directes de T19 : 28.02.2027, `paid` après l'échéance), M3 complète (route **et** `UPDATE`).

### File List

Neufs :
- `crates/kesh-core/src/types/mod97.rs`
- `crates/kesh-core/src/types/creditor_reference.rs`
- `crates/kesh-core/src/types/creditor_reference_tests.rs`
- `crates/kesh-core/src/accounting/vat_payment.rs`
- `crates/kesh-core/src/accounting/vat_payment_tests.rs`
- `crates/kesh-api/src/services/paiement_tva.rs`
- `crates/kesh-db/tests/vat_returns_payment.rs`
- `crates/kesh-api/tests/vat_return_payment_e2e.rs`

Modifiés :
- `crates/kesh-core/src/types/mod.rs`, `crates/kesh-core/src/types/iban.rs`, `crates/kesh-core/src/accounting/mod.rs`
- `crates/kesh-db/src/repositories/vat_returns.rs`, `crates/kesh-db/src/entities/vat_return.rs`
- `crates/kesh-db/tests/lexique_sondes.rs`
- `crates/kesh-api/src/qr_decode.rs`, `crates/kesh-api/src/errors.rs`, `crates/kesh-api/src/lib.rs`,
  `crates/kesh-api/src/audit_labels.rs`, `crates/kesh-api/src/routes/vat_returns.rs`,
  `crates/kesh-api/src/services/mod.rs`, `crates/kesh-api/src/services/depots_tva.rs`
- `crates/kesh-api/tests/audit_route_registry.rs`, `crates/kesh-api/tests/services_motif.rs`,
  `crates/kesh-api/tests/vat_returns_ecritures_closes.rs`, `crates/kesh-api/tests/common/tva.rs`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, `crates/kesh-i18n/src/loader.rs`
- `frontend/src/lib/features/journal-entries/vat-refusals.test.ts`
- `docs/api-external.md`, `docs/manual/fr/chapitres/administration/securite.tex`
- `_bmad-output/implementation-artifacts/tva4b-3-reference-rf-montant-serveur.md`

## Change Log

- 2026-12-10 — Fiche créée (mode non interactif), statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B) : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 4 LOW**, tous de
  la fiche d'origine (aucune passe précédente). MEDIUM : (M1) `trouver_dans` — la « plus longue concaténation » ne
  pouvait pas rendre le cas `RF…CHF` de T4 et aurait fait proposer un faux une fois sur 97 : tous les candidats
  valides sont rendus (AC-3, T4) ; (M2) `404` « avant le corps » intestable, l'extracteur juge la forme avant le
  handler (`routes/vat_returns.rs:874-886`) : AC-5 et T12 précisés ; (M3) lecture du fichier synchrone dans l'async
  et deux erreurs de `read_document` sans raison : tout en un `spawn_blocking`, raison `io` (AC-14) ; (M4) écarts
  avec tva4b-5 (`warnings`, forme de la proposition, `paymentDueDate`/`paymentStatus`/`interestFrom` sans
  propriétaire) : listés aux Dépendances, à reprendre ailleurs. LOW remédiés : réemploi de `trouver_dans` par
  tva4b-4 (faux, retiré) ; montant d'une QR-facture hors CHF écarté (AC-15) ; inventaire AC-18 borné à la table
  `vat_returns` ; lecture de la version remplacée nommée (AC-7), valeurs identiques sur un décompte payé (AC-8), T0
  sur `payment_entry_id`, nom de migration `20261215000001` (C-0-12). Signal de splitting jugé : voir le rapport.
  Statut laissé à `drafted` (MEDIUM > LOW).
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle A), lentille : la remédiation de la P1 et C-0-13 du
  registre de l'epic : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW** avant remédiation. MEDIUM : (M1) C-0-13 du registre
  (décidé après la P1) fait de cette story la propriétaire de `paymentDueDate`, `paymentStatus` et `interestFrom`,
  alors que les Dépendances, écrites par la remédiation M4 de la P1, disaient « cette story ne les sert pas »
  (recyclage d'une remédiation) : AC-21 (`echeance_du_paiement`, réemploi d'`echeance_de_remise`,
  `vat_annual.rs:865` ; concordance sans échéance, rectificatif à l'échéance de sa période, remboursement à dépôt +
  60 jours), AC-22 (`statut_du_paiement`, `open`/`paid`/`overdue`, `interestFrom` = échéance + 1), AC-23 (trois
  champs de `DetailDuDepot`, date du jour par `state.horloge`), T19, T20, mutations 14 à 19, C-3-16, C-3-17, Q-3-5,
  `docs/api-external.md`, notes de version, structure et dérogation mises à jour ; (M2) T12 éprouvait la borne de
  10¹⁵ avec `"1e15"`, qui n'est pas un décimal : la borne de l'AC-5 (3) restait sans test (fiche d'origine, conservé
  par la remédiation M2 de la P1) — valeur `"1000000000000000"`, contre-épreuve `"999999999999999.99"`, mutation 13.
  LOW remédiés : limite des 25 caractères qui coupait un groupe (AC-3) ; message de l'extracteur qui nomme
  `amountDue` par sa documentation de champs, « absent » dédoublé (AC-4, T12) ; `JoinError` de `spawn_blocking` →
  `pdf_unreadable` (AC-14) ; C-0-13 de l'Epic 84 distingué de celui de l'epic (Contexte, AC-7) ; SCOR d'une
  QR-facture et référence du texte qui l'allonge par hasard : ambiguïté sûre, écrite (C-3-15). Statut laissé à
  `drafted` (MEDIUM > LOW).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C), lentille : la remédiation de la P2 (commit `f2e97e716`) et
  les lignes qu'elle cite, relues au code. Avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW**. MEDIUM : (M1)
  grammaire de `amountDue` non fixée — « après normalisation » (AC-5 (3), de la fiche d'origine, `1b5358f18`) ne disait
  ni la forme admise (`,`, `+`, blancs, zéros de fin), ni ce que « normalisé » recouvrait, alors que la borne de 10¹⁵ et
  T12, ajoutées par la remédiation P2 M2, en dépendent : AC-5 (3) écrit la grammaire, C-3-18 la motive, T12 éprouve la
  borne négative (`"-1000000000000000"`) et la normalisation (`"1.2300"` → `1.23`). LOW : (L1) le point (vi) du registre
  d'audit est à `audit_route_registry.rs:173` (« quarante-cinq »), non `:174` (AC-10, Dev Notes) ; (L2) le champ
  `horloge` d'`AppState` est à `lib.rs:129`, sa documentation à `:123-128` (AC-23, Dev Notes). Vérifié juste au code :
  `echeance_de_remise` (`vat_annual.rs:865-872`), `JOURS_DE_REMISE` (`:55`), `jour_suisse` (`horloge.rs:65`),
  `DetailDuDepot` (`services/depots_tva.rs:727`), `detail_du_depot` (`:816`), `detail_de_l_enregistrement` (`:829`),
  `detail_de` (`:839`), les six appelants de `routes/vat_returns.rs` (`:269`, `:407`, `:464`, `:713`, `:894`, `:986`),
  `PeriodeCalendaire.au` (`vat_form.rs:265`), `VatPeriodicity::Yearly` (`vat_settings.rs:54`), les champs
  `periodicity`, `filed_at`, `kind` de `VatReturnRecord` ; C-0-13 du registre de l'epic (l. 59). Dates de T19 et T20
  recalculées (29.11.2026, 28.02.2027, 29.02.2028, 14.12.2026) : justes. Valeurs grepées dans la fiche (`C-0-13`,
  `25`, `10¹⁵`, `1e15`, `:174`, `123-128`) : aucune copie restante. Statut laissé à `drafted` (MEDIUM > LOW).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B), lentille : la remédiation de la P3 (commit `9d6971fdb`) et
  les lignes qu'elle cite, relues au code. Avant remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 2 LOW**, tous issus de la
  remédiation P3 (recyclage). MEDIUM : (M1) T12 et AC-5 (3) annonçaient `"1.2300"` → `amountDue` « rendu `1.23` », alors
  que `DetailDuDepot.amount_due` (`services/depots_tva.rs:746`) relit la colonne `DECIMAL(19,4)` et que `docs/api-external.md:1237`
  établit qu'un montant stocké se rend à quatre décimales (`"10.0000"`) : le test attendait une forme que rien ne produit ;
  AC-5 (3), T12 et C-3-18 disent que la normalisation ne sert qu'à compter les décimales, que le détail rend `"1.2300"`
  et que la comparaison se fait en décimal ; (M2) la grammaire écrite à la P3 laissait `1.`, `.5`, `-`, le texte vide,
  `-0`, les zéros de tête et la conversion en `Decimal` d'un texte très long sans réponse : AC-5 (3) exige un ou plusieurs
  chiffres de chaque côté d'un `.`, juge sur le texte avant toute conversion (partie entière sans zéros de tête de plus
  de quinze chiffres = trop grand), T12 éprouve ces formes (`"1."`, `".5"`, `"-"`, `""`, `"1,5"`, `"+5"`, `"1 5"` refusés ;
  `"007.5"`, `"-0"` admis), C-3-18 complétée. LOW : (L1) la documentation de `AppState.horloge` commence à `lib.rs:122`,
  non `:123` (`:122-129`, AC-23, Dev Notes) — la correction de la P3 était décalée d'une ligne ; (L2) `echeance_de_remise`
  occupe `vat_annual.rs:865-872`, non `:865-873` (Dev Notes). Vérifié juste au code : point (vi) `audit_route_registry.rs:173`,
  lignes `:564`, `:571-572`, `vat_annual.rs:865`, `horloge` `:129`, `HorlogeFixe` (`kesh-core/src/horloge.rs:45`) ; C-3-18 compatible
  avec tva4b-5 (montant envoyé en chaîne décimale signée, l. 316). Valeurs grepées dans la fiche (`123-129`, `865-873`,
  `1.23`, `1.2300`) : aucune copie restante hors les entrées passées du Change Log (non réécrites). Signal de splitting :
  deux MEDIUM après un MEDIUM, tous de la remédiation précédente et d'une même phrase (AC-5 (3)) : déclaré au rapport,
  non suivi (défauts d'une règle unique, dérogation écrite tenue). Statut laissé à `drafted` (MEDIUM > LOW).
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle A), lentille : la remédiation de la P4 (commit `26656a37e`),
  relue au code. Avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW**. Vérifié juste : grammaire de l'AC-5 (3)
  complète et cohérente avec T12 et C-3-18 (`1.`, `.5`, `-`, vide refusés ; zéros de tête et `-0` admis ; borne sur la
  partie entière sans zéros de tête équivalente à < 10¹⁵ ; `"999999999999999.99"` admis) ; rendu à quatre décimales
  (`DetailDuDepot.amount_due`, `services/depots_tva.rs:746`, `Option<Decimal>` relu de la colonne) ; doc d'`AppState.horloge`
  à `lib.rs:122-129` et `echeance_de_remise` à `vat_annual.rs:865-872`, justes ; formes de `docs/api-external.md`
  (chaînes décimales, bornes en chiffres entiers, l. 520, 622) compatibles. LOW remédiés : (L1) `-0` : `Decimal::from_str`
  garde le signe d'un zéro et son affichage rend `"-0"` (`rust_decimal` 1.43, `str.rs:49`), si bien que la trace pouvait
  porter `"-0"` face à une colonne nulle — AC-5 (3), T12 et C-3-18 disent zéro sans signe, écrit, tracé et comparé ;
  (L2) la grammaire existe déjà dans le dépôt (`parse_decimal`, `kesh-core/src/bank_imports/manual.rs:756`, mêmes
  refus, bornes jugées sur le texte, `from_str_exact`) : AC-5 (3) et C-3-18 y renvoient (règle DRY), seules les bornes et
  le retrait des blancs (`str::trim`) diffèrent. Valeurs grepées dans la fiche (`-0`, `blancs de bord`, `manual.rs`) :
  aucune copie restante hors les entrées passées du Change Log. Aucun signal de splitting. Statut passé à
  `ready-for-dev` (0 finding au-dessus de LOW).
- 2026-12-10 — **Validation P6** (passe ciblée (P6), modèle B), lentille : la remédiation de la P5 (commit `86698166c`) et
  la décision de l'orchestrateur sur le montant nul. Avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**. Vérifié
  juste : renvois de l'AC-5 (3) et de C-3-18 à `parse_decimal` (`kesh-core/src/bank_imports/manual.rs:756`, mêmes refus,
  bornes jugées sur le texte, `from_str_exact`) ; `-0` : aucune copie restante du symptôme. Remédié : (L1) décision de
  l'orchestrateur — un décompte au montant à payer nul n'a pas d'échéance (AC-21) et son statut est `nothing_due`, jamais
  `open` à perpétuité : AC-21, AC-22 (signature `statut_du_paiement(rapproche, montant, echeance, aujourd_hui)`, liste
  close à quatre valeurs, `paid` prime), T19, T20, mutation 20, Dépendances, notes de version, C-3-16, choix C-3-19 ; la
  valeur `open` regrepée : seul reste `open` pour la concordance `annual` non nulle, voulu ; (L2) `parse_decimal` rend un
  zéro signé pour `-0` (`-value`) : C-3-18 dit de normaliser après la lecture ; (L3) reprise croisée demandée par
  l'orchestrateur : AC-3 et Dépendances disaient `trouver_dans` non employée par tva4b-4, qui l'emploie (D-3.4 de sa
  fiche) — règle unique, publique, références normalisées. Aucun MEDIUM+ ; aucun signal de splitting. Statut passé à
  `ready-for-dev`.
- 2026-12-10 — **Validation P7** (passe ciblée (P7), modèle A), lentille : la remédiation de la P6 (commit `f4e6641e5`)
  et les reprises croisées de cette fiche. Avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW**. Vérifié juste :
  `nothing_due` cohérent entre AC-21, AC-22, T19, T20, mutation 20, Dépendances, notes de version, C-3-16 et C-3-19
  (valeur déjà au registre, C-0-13 l. 60 ; refus `nothing_due` du règlement groupé, `grouped_settlements.rs:141`) ;
  `-0` : `parse_decimal` rend `-value` (`kesh-core/src/bank_imports/manual.rs:790`), la normalisation exigée par
  C-3-18 est juste ; AC-3 et Dépendances, `trouver_dans` employée par tva4b-4 : appliqué. MEDIUM (fiche d'origine, non
  recyclé) : (M1) la route tracée neuve augmente les compteurs que tient `audit_route_registry.rs` avec le point (vi)
  — `traced` (`:1404-1405`), total (`:1472-1474`), `tout.len()` (`:1954`) — et les deux phrases de
  `securite.tex:107` que lit la garde `le_manuel_dit_le_compte_du_registre` (`:1484`), alors que l'AC-10 ne nommait
  que le point (vi) et que C-3-12 excluait tout `.tex` : le gate aurait rougi sur une story déclarée sans manuel —
  AC-10, T5, C-3-12 et Project Structure Notes récrits (manuel d'administration, `.tex` seul), avec l'item `:113`
  (routes, rangs, `vat_return.payment_set` : reprise croisée de tva4b-7, C-7-12 reste le filet). LOW remédiés : (L1)
  `montant_de_comparaison` prend `acomptes_payes: Option<Decimal>` et `Comparaison` le champ `instalments_paid`
  (interface pour 87-5a AC-10 ; `None` partout ici) — AC-9, T6, Dépendances, C-3-20 ; (L2) message servi de
  `VAT_PAYMENT_NO_PORTAL_PDF` rédigé (AC-19, C-3-21 : la phrase de tva4b-5 supposait un PDF lu, adaptée à l'absence
  de PDF) et Q-3-6 (aucune notice pour `not_found` avec PDF lu) ; (L3) table des codes du § 10 de
  `docs/api-external.md` (AC-20) ; (L4) paragraphe du manuel de tva4b-5 dans `sec:decompte-tva-payer`, non sous « Le
  décompte déposé » (Dépendances) ; (L5) le reste à payer avec acomptes est 87-5a AC-10, non 87-5b (Dépendances) ;
  (L6) T20 : concordance `annual` de montant non nul (un montant nul rendrait `nothing_due` depuis la P6 : résidu de
  la remédiation P6) ; (L7) item `securite.tex:113`, compris dans M1. Valeurs grepées dans la fiche (`87-5b`, `:629`,
  `.tex`, `acomptes_payes`, `instalments_paid`, `NO_PORTAL_PDF`, `non nul`) : aucune copie restante hors les entrées
  passées du Change Log. Taux en « 8,1 % » et règle d'interface : sans objet (aucun taux écrit, aucun écran). Aucun
  signal de splitting. Statut repassé à `drafted` (MEDIUM > LOW).
- 2026-12-10 — **Validation P8** (passe ciblée (P8), modèle B), lentille : la remédiation de la P7 (commit `215826ee5`), lignes
  relues au code. Avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW**. Vérifié juste : `audit_route_registry.rs`
  `:1404-1405` (181), `:1472-1474` (195), `:1954` (195), `:1484-1520` (regex de la garde du manuel), `securite.tex:107` et `:113` ;
  `NOTICES_DU_PAIEMENT` (cinq notices) ; `acomptes_payes` / `instalments_paid` cohérents entre AC-9, T6, C-3-20 et Dépendances ;
  message de `VAT_PAYMENT_NO_PORTAL_PDF` (AC-19, C-3-21), Q-3-6, § 10 de `docs/api-external.md` (`:3030`, `:3077-3084`), T20 ;
  `admin_pat_denied_e2e.rs` non touché (routes de `comptable_routes`, absentes de `ADMIN_COUPLES`). MEDIUM (recyclé, remédiation
  P7 incomplète) : (M1) AC-10 et T5 nommaient trois compteurs du registre d'audit, or la route neuve en fait bouger **cinq** :
  manquaient `assert_eq!(LIB_ROUTES.len(), 190)` (`:1325-1326`, c'est le « M » de `securite.tex:107`, que l'AC-10 confondait avec
  le total de 195) et `assert_eq!(sans_ecriture, 156)` (`:1888-1889`, la route étant `SansEcritureAuJournal`) — le gate de la story
  aurait rougi ; AC-10, T5 et C-3-12 récrits (`rejouees` 36, `exempt` 4, `no_matter` 5 restent). Valeurs grepées (`trois compteurs`, `190`, `181`, `195`, `156`) : aucune copie
  restante hors les entrées passées du Change Log. Aucun signal de splitting. Dernière passe permise : le MEDIUM remédié au plus
  juste, sans réécriture large ; **recontrôle à l'étape 0 du développement** (recompter chaque compteur à la source, ligne lue
  citée au Change Log). Statut laissé à `drafted` (MEDIUM > LOW).

- **Clôture au plafond (orchestrateur, 2026-12-10)** — Validation terminée au plafond de huit passes : la P8 a rendu
  un MEDIUM (compteurs du registre d'audit), remédié par la passe elle-même ; aucune remédiation de l'orchestrateur
  depuis la P6. Condition écrite (`CLAUDE.md`, § Review Iteration Rule) : **à l'étape 0 du développement, recompter les
  cinq compteurs de `crates/kesh-api/tests/audit_route_registry.rs` (`traced`, total, `LIB_ROUTES.len()`,
  `sans_ecriture`, `tout.len()`) et les deux phrases de `securite.tex:107`, ligne lue citée au Change Log.** Statut
  `ready-for-dev`.

- 2026-12-11 — **Développement** (agent de l'epic, modèle A, `bmad-dev-story`, mode non interactif). Étape 0 faite,
  lignes lues citées au Dev Agent Record (**condition de clôture tenue** : les cinq compteurs de
  `audit_route_registry.rs` recomptés à la source — 194/185/199/158/199 relus, 195/186/200/159/200 écrits, verts à
  la garde — et `securite.tex:107` à 186/195). Tests d'abord (kesh-core rouge à la compilation, puis vert),
  code, docs ; choix C-3-22 à C-3-26 ; mutations jouées (Completion Notes). Gates réels au Dev Agent Record.
  Statut `review`.

- 2026-12-11 — **Revue de code P1** (passe complète, modèle A ; remédiation par l'agent de l'epic). Rapport :
  **0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW** — rien de rejeté, rien renvoyé en issue par cette passe ; chaque
  prémisse vérifiée au code avant correction.
  - **M1** (T17 non joué, T8 cochée) : T17 joué avec la `libpdfium.so` extraite de l'image publiée
    (`LD_LIBRARY_PATH`, `--run-ignored only`, place 2) : **1/1 vert** (journal `e84b3/t17.log`) — le texte réel
    de pdfium donne la référence et le montant proposés. La case T8 est désormais vraie. La CI n'a toujours pas
    libpdfium (issue déjà au registre de l'orchestrateur).
  - **L1** : `proposer` n'émet plus `VAT_RF_REFERENCE_MISSING` quand la référence est `ambiguous` (seulement si
    elle est `not_found`) ; test T8 complété (`t8_deux_references_ambigues`) et `t8_reference_absente_signalee`.
  - **L2** : un montant groupé par des **espaces ordinaires** rend aussi la lecture nue de son dernier groupe
    (« Page 3 100.00 » → 3100.00 et 100.00), donc `ambiguous` sauf égalité au montant calculé ; les séparateurs
    `'`, `’`, U+00A0, U+202F restent univoques. Tests T5 (« 3 100.00 », « 1 234,55 », « 1 234 567.00 ») et
    `t8_espace_groupe_ambigu_sauf_egalite`. Écart à la lettre de T5 de la fiche (« 1 234,55 » → un seul
    montant) : assumé, la fiche n'est pas réécrite.
  - **L3** : `trouver_dans` reprend la recherche juste après chaque `RF` (et non après les groupes lus) : une
    seconde référence collée sur la ligne est rendue → `ambiguous`. Tests `t4_deux_references_collees_sur_une_ligne`
    et `t8_deux_references_sur_une_ligne_ambigues`.
  - **L4** : message de `VAT_PAYMENT_DOCUMENT_UNREADABLE` lisible par raison (sélecteur Fluent sur `$reason`, quatre
    locales ; défaut français `paiement_tva::raison_lisible`), jamais le code brut ; clé inscrite à
    `SELECTEURS_RESOLUS_COTE_SERVEUR` (`kesh-i18n/src/loader.rs`, le message est résolu côté serveur, aucun écran
    ne lit la clé) ; T16 vérifie le message pour `pdf_unreadable` et `gone`.
  - **L5** : phrase du Dev Agent Record qui renvoyait à une issue « ci-dessous » absente, corrigée (issue au
    registre de l'orchestrateur).
  - **L6** : détecteur d'écrivains de T10 normalisé (blancs réduits, continuation `\` + saut de ligne, accents
    graves retirés) ; sonde `t10_sonde_negative_blancs_et_accents_graves`.
  - **L7** : le détail d'un rectificatif dont la version remplacée manque rend l'échéance et le statut à `null`
    au lieu d'un `500` (tolérance de `delta_du_depot`) ; T13 complété. **Mutation jouée** : sans le correctif,
    T13 rougit (`500`, journal `e84b3/mut-L7.log`).
  - Propagation grepée : `docs/api-external.md` (deux références sur une ligne, groupement par espaces, notice
    absente si `ambiguous`, `null` du rectificatif sans remplacée) ; aucun manuel concerné.
  - **Gates réellement passés** (place 2, kesh-mariadb-dev4) : `cargo fmt --check` vert ; clippy workspace
    `-D warnings` vert (`clippy-p1`) ; kesh-core **970/970** (`core-p1`) ; nextest complète `review-p1` : 8926,
    **1 échec** (garde `no_new_select_expression_reaches_the_frontend_dictionary`, sélecteur neuf de L4 non
    inscrit) → inscrit, kesh-i18n 43/43 (`i18n-p1`), puis nextest complète **`review-p1-final` : 8926 exécutés,
    8926 passés, 29 ignorés** ; frontend `review-p1` : check (0 erreur), lint-i18n-ownership, test:unit
    **507 fichiers / 8925 tests**, build — verts. E2E : non lancé (aucun écran changé).
- 2026-12-12 — **Revue de code P2** (passe complète ; remédiation par l'agent de l'epic). Rapport :
  `e84b3`/`tva4b-3-review-p2.md` du dossier des journaux. **Décompte : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 10 LOW.**
  - **Corrigés dans la story (L1 à L9)** : L1 et L5 (annotations datées d'AC-16, T5 et des Completion Notes ; choix
    C-3-27, C-3-28, C-3-29) ; L2 (queue d'un groupe commençant par `0` non émise, `vat_payment.rs`) ; L3 (l'égalité
    au calcul ne départage pas en faveur d'une queue seule) ; L4 (T17 étendu : apostrophe, blanc, U+00A0, U+202F) ;
    L6 (test de résolution de la notice de pièce illisible, kesh-i18n) ; L7 (« gelesen » en de-CH, it-CH au
    « voi », cinq clés) ; L8 (détecteur T10 élargi : `INSERT IGNORE`, `REPLACE`, `UPDATE IGNORE/LOW_PRIORITY`,
    `UPDATE … JOIN`, `ON DUPLICATE KEY UPDATE`, avec sonde négative) ; L9 (`409 VAT_RETURN_SUPERSEDED_MISSING`
    à la proposition et au `PUT`, quatre locales, `docs/api-external.md`, `vat-refusals.test.ts`, test dans T13).
  - **L10** : au registre de l'orchestrateur (entrée 8), aucune issue nouvelle.
  - **Gates réellement passés** (commit `44816366c` pour le code ; place 2, kesh-mariadb-dev4) : `cargo fmt --check`
    vert ; clippy workspace `-D warnings` vert (`e84b3/clippy-p2.log`) ; **nextest complète 8928 exécutés, 8928
    passés, 29 ignorés** (`e84b3/review-p2.log`) ; **T17 rejoué (pdfium, `--run-ignored only`) : 1/1 vert, U+202F
    compris** (`e84b3/t17-p2.log`) ; frontend `review-p2` : check (0 erreur), lint-i18n-ownership, test:unit
    **507 fichiers / 8925 tests**, build — verts (`e84b3/review-p2/`). E2E : non lancé (aucun écran changé).
  - **Méthode** : quelques fichiers sources volumineux ont été édités par script Python ou `sed` plutôt que par
    l'outil d'édition ; la liste nominative n'a pas été consignée à l'époque. Fichiers de code touchés par le lot
    (donc à relire intégralement par la passe ciblée) : `crates/kesh-api/src/errors.rs`, `qr_decode.rs`,
    `services/depots_tva.rs`, `services/paiement_tva.rs`, `crates/kesh-db/tests/vat_returns_payment.rs`,
    `crates/kesh-api/tests/vat_return_payment_e2e.rs`, `crates/kesh-core/src/accounting/vat_payment.rs` et
    `vat_payment_tests.rs`, `crates/kesh-i18n/src/loader.rs` et les quatre `messages.ftl`.
- 2026-12-12 — **Revue de code P3** (passe complète, modèle A ; remédiation par l'agent de l'epic). Rapport :
  `tva4b-3-review-p3.md` à la racine du dossier des journaux de l'epic (le chemin de l'entrée P2 ci-dessus,
  `e84b3`/`tva4b-3-review-p2.md`, était inexact : le rapport P2 est lui aussi à la racine). **Décompte : 0 CRITICAL /
  0 HIGH / 2 MEDIUM / 5 LOW.**
  - **Corrigés** : M1 (T17 n'exerçait pas U+00A0 ni U+202F — la police intégrée les supprime à l'écriture ; variantes
    retirées, assertion que le texte extrait contient le séparateur de chaque variante gardée, doc-comment corrigé ;
    les blancs insécables restent couverts par `t5_montants_du_texte` et le test L4 de `vat_payment_tests.rs` ;
    **annotation de l'entrée P2 : « U+202F compris » n'était pas exercé, le L4 de la P2 n'était pas fermé pour les
    insécables par T17**) ; M2 (détecteur T10 : la clause `UPDATE` ne s'arrête plus au premier `"` — cible cherchée
    dans une fenêtre de 240 octets avant le mot `set`, clause jusqu'au `where` ; quatre sondes à littéraux multiples
    ajoutées, dont `QueryBuilder::new("UPDATE vat_returns SET ")` + `push("amount_due = ?")`, qui rougiraient avec la
    version de `44816366c`) ; L1 (doc-comments remis au-dessus de leur test, `loader.rs`) ; L2 (journaux `fmt-p3.log`
    et `clippy-p3.log` sur l'arbre final, chemin du rapport P2 corrigé ci-dessus) ; L3 (`loader.rs` ajouté à la File
    List) ; L4 (de-CH « ausgewertet »).
  - **Renvoyé** : L5 (report de C-3-29 et de `VAT_RETURN_SUPERSEDED_MISSING` au registre et au fichier d'epic : à
    l'orchestrateur, à la fusion). Aucun rejet ; aucune issue nouvelle.
  - **Gates réellement passés** : `cargo fmt --all -- --check` vert (`e84b3/fmt-p3.log`) ; clippy workspace
    `-D warnings` vert (`e84b3/clippy-p3.log`) ; nextest complète `review-p3` (place 2) : **8928 exécutés, 8928
    passés, 29 ignorés** ; T17 rejoué sous pdfium (`--run-ignored only`) : **1/1 vert** (`e84b3/t17-p3.log`) ;
    frontend `review-p3` : check, lint-i18n-ownership, test:unit, build — `rc=0`. E2E : non lancé (aucun écran changé).
  - **Méthode** : code édité par l'outil d'édition uniquement.
- 2026-12-12 — **Revue de code P4** (passe ciblée sur `04b71524a..1cd1c7754`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 3 LOW —
  **boucle close** (aucun finding au-dessus de LOW). L1 et L3 (bornes du détecteur T10 : 240 octets entre `UPDATE` et
  `SET` ; `ON DUPLICATE KEY UPDATE` dans un littéral distinct ; aucun site réel touché) renvoyés en issue
  (registre de l'orchestrateur, entrée 11, texte prêt, non ouvert). L2, annotation de l'orchestrateur sur l'entrée
  « Revue de code P2 » : « U+202F compris » y est inexact — T17 n'exerce pas les blancs insécables (police WinAnsi,
  revue P3, M1), couverts par `t5_montants_du_texte` ; et « le test L4 » désigne un bloc de ce même test. Tendance de la
  revue : P1 complète (modèle A) 0/0/1/7 → P2 complète (modèle B) 0/0/0/10 → P3 complète du diff de remédiation
  (modèle A) 0/0/2/5 → P4 ciblée 0/0/0/3. Statut `done`.
