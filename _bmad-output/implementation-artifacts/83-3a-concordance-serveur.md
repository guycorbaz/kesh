# Story 83-3a — La concordance réelle : calcul et route

Status: done

<!-- Fiche écrite par bmad-create-story le 2026-12-06, en autonomie, sur `epic/tva-3-xml` (tête 7e80b426e ; 83-1 en
validation, non développée). Fille de 83-3 (`83-3-concordance.md`, `split`), qui porte les choix C-3-1 à C-3-11 et
les questions Q-3-1 à Q-3-4 ; cette fiche les applique et en ajoute (C-3a-k). Validation à lancer. -->

## Story

En tant qu'**assujetti à la TVA qui tient ses livres dans Kesh, ou que son outil interroge par l'API**,
je veux **obtenir, pour une période de décompte, l'impôt du formulaire en regard du mouvement complet de mes comptes
de TVA due et d'impôt préalable, et chaque ligne d'écriture qui explique la différence**,
afin qu'**aucune TVA ne passe d'un membre à l'autre sans être nommée** (#392).

- Epic **83**, story **3.3** de la conception, partie serveur. Fiche mère : `83-3-concordance.md`.
- **Issues** : la PR de l'epic portera `closes #392` ; les commits de la story portent `refs #392`.
- **Aucune migration**, aucun écran, aucune clé i18n (l'écran est 83-3b, `83-3b-concordance-corrections-ecran.md`).
- **Contrat de l'API** : une route **neuve** en lecture, `GET /api/v1/vat-periods/{year}/{period}/concordance`.

## Critères d'acceptation

### Ce que l'on compare

**AC-1 — Les deux membres, lus séparément.**
- **Membre « formulaire »** : le `FormulaireTva` de la période, rendu par le service de 83-1b
  (`formulaire_tva_et_entree`, appelé tel quel — aucun chiffre recalculé — dans l'instantané de lecture de l'AC-10).
  Ses deux totaux : `taxDue` (impôt dû : impôts 3xx et 38x côté TVA due) et `inputTax` (impôt préalable : 400 + 405 +
  410 − 415 − 420, acquisitions côté impôt préalable comprises).
- **Membre « grand livre »** : une **requête propre** de `kesh-db` (AC-8), qui ne partage **aucun filtre** avec celle
  du formulaire (C-3-2), réunion de **deux** clauses : (i) toutes les lignes, **codées ou non, quels que soient leur
  code, leur rôle de ligne et leur journal**, des comptes de rôle `VatPayable` ou `VatRecoverable` (rôles de compte
  **suisses**, comptes archivés compris) ; (ii) les lignes de code `CH` de rôle `base` ou `tax` posées sur **tout
  autre compte**, quel que soit son rôle — **toutes** les écritures de la société datées de la **période calendaire**,
  qu'elles touchent ou non un compte de TVA. Ses deux totaux : `ledger.taxDue = Σ (crédit − débit)` des lignes sur un
  compte `VatPayable`, `ledger.inputTax = Σ (débit − crédit)` des lignes sur un compte `VatRecoverable`.
- **Jamais lus par leur rôle de compte** (clause (i)) : les comptes `VatPayableDeferred`, `VatRecoverableDeferred`
  (C-3-6 ; mode reçu à l'Epic 87), `ForeignVatPayable`, `ForeignVatRecoverable` (C-3-7), `VatSettlement` (C-3-5) :
  leurs lignes **sans code**, ou d'un code étranger, ou de rôle différé, ne sont pas lues et n'entrent dans aucun
  total. Une ligne de code `CH` de rôle `base` ou `tax` posée sur l'un d'eux (refusée par l'API, possible par un
  changement de rôle du compte ou par SQL) **est** lue par la clause (ii) : si le formulaire la compte en impôt, elle
  est un écart `TAX_LINE_OFF_VAT_ACCOUNT` (AC-4) — l'exclure ferait d'une contribution du formulaire un invariant
  rompu (`500`). **Aucune table de document** n'est lue (`invoices`, `credit_notes`, `supplier_invoices`,
  règlements : aucune jointure, garde AC-12).

**AC-2 — L'explication ligne par ligne (C-3-3).** La fonction pure `concorder` (AC-9) calcule, pour **chaque** ligne
lue par le membre grand livre :
- `mouvementDue(l) = crédit − débit` si le compte est `VatPayable`, sinon 0 ;
  `mouvementPrealable(l) = débit − crédit` si le compte est `VatRecoverable`, sinon 0 ;
- `formuleDue(l)` et `formulePrealable(l)` : l'effet de **ses** contributions au formulaire (`form.lines[*].contributions`,
  appariées par `lineId`) sur les deux totaux, par la **même** fonction que les totaux de 83-1a (`effet_sur_les_totaux`, AC-3) ; 0 pour une
  ligne sans contribution ;
- la ligne est un **écart** si `mouvementDue(l) ≠ formuleDue(l)` ou `mouvementPrealable(l) ≠ formulePrealable(l)` ;
  ses effets : `effectTaxDue = mouvementDue − formuleDue`, `effectInputTax = mouvementPrealable − formulePrealable`.

**Invariant** (exact, `Decimal`, sans arrondi) : `difference.taxDue = ledger.taxDue − form.taxDue = Σ effectTaxDue` et
`difference.inputTax = ledger.inputTax − form.inputTax = Σ effectInputTax` sur les écarts. Il tient par
construction si — et seulement si — toute contribution « impôt » du formulaire vient d'une ligne lue par le membre
grand livre ; c'est vrai (toute ligne codée `CH` de rôle `base` ou `tax` des écritures de la période est lue, clause
(ii), **et** les deux membres sont lus dans le **même instantané**, AC-10) et c'est **vérifié** : une
contribution d'impôt dont le `lineId` est absent de la lecture, une ligne du grand livre de code `CH` et de rôle
`base` ou `tax` (clause (ii)) **absente de `form.lines`** ou dont le `vat_code_id` est **absent de `codes`** (les deux
membres lisent le même ensemble de lignes dans le même instantané : l'écart des deux lectures est un bug, non une
donnée ; sans cette garde, le groupe base × taux de l'AC-6 chercherait un code introuvable), ou un résidu non nul,
est un **invariant rompu** : `concorder` rend `Err(InvariantConcordance)` — une variante par cas, `ContributionSansLigne`,
`LigneCodeeAbsenteDuFormulaire`, `CodeAbsent`, `ResiduNonNul`, jamais de panique, ni d'`unwrap` — puis le service
fait `tracing::error!` et `AppError::Internal` (règle du `match` exhaustif de `CLAUDE.md`, § *Pattern batch* :
un bug structurel n'est pas un écart). Test de propriété (AC-13) sur la fonction pure **réelle de 83-1a**
(`calculer_formulaire`) et `concorder`.

**AC-3 — Un seul calcul de l'effet d'une contribution.** L'effet d'une contribution sur les totaux (impôt 3xx ou 38x
→ `taxDue` += montant ; 400, 405, 410 → `inputTax` += montant ; 415, 420 → `inputTax` −= montant ; base → aucun
effet) est **la** fonction pure publique de 83-1a, `effet_sur_les_totaux(&Contribution) -> (Decimal, Decimal)`
(`vat_form.rs`, 83-1a AC-10), dont les totaux du formulaire se servent eux-mêmes ; `concorder` l'appelle, **sans
seconde écriture** du « quel chiffre va dans quel total ». Étape 0 : vérifier au code qu'elle existe sous ce nom et
que `calculer_formulaire` s'en sert (sinon, l'y ramener par extraction, sans changer aucun chiffre ; tests de 83-1a
verts, inchangés ; consigné au Change Log). Aucun numéro de chiffre écrit en dur dans `vat_concordance.rs` : seules
les constantes `CHIFFRE_*` de 83-1a (AC-8 : `CHIFFRE_PREALABLE_CHARGES`, `CHIFFRE_PREALABLE_INVESTISSEMENTS`,
`CHIFFRE_DEGREVEMENT_ULTERIEUR`, `CHIFFRE_CORRECTION_PREALABLE`, `CHIFFRE_REDUCTION_DEDUCTION`,
`CHIFFRE_PREALABLE_DES_ACQUISITIONS`, ou les noms que son Dev Agent Record aura retenus) peuvent y paraître. **Garde
mécanique**, comme celle de 83-1a (son AC-5) : les tests de `vat_concordance.rs` vivent dans
`crates/kesh-core/src/accounting/vat_concordance_tests.rs` (patron `vat_form_tests.rs`, C-1a-8), si bien que
`vat_concordance.rs` ne porte aucun test ; un test lit `include_str!("vat_concordance.rs")`, retire les commentaires
`//` et rend rouge toute occurrence d'un nombre de 100 à 999 — la garde de 83-1a se généralise à une liste de fichiers
(une seule fonction), sans seconde écriture de l'expression.

### Les genres d'écart (liste fermée, C-3-4)

**AC-4 — Classement d'une ligne en écart.** Chaque écart porte un `kind`, **un seul**, pris dans la liste fermée
`GenreEcartConcordance::ALL` (testée dans les deux sens contre sa forme JSON), dans cet ordre de décision :

| `kind` | Condition | Effets |
|---|---|---|
| `UNCODED_LINE_ON_VAT_ACCOUNT` | ligne **sans code** sur un compte `VatPayable` ou `VatRecoverable` | mouvement entier |
| `CODED_LINE_NOT_COUNTED` | ligne **codée** sur un compte `VatPayable` ou `VatRecoverable` (non un différé : ses lignes ne sont pas lues par leur rôle, AC-1), **sans** contribution d'impôt au formulaire ; `reason` (liste fermée, AC-5) | mouvement entier |
| `TAX_LINE_OFF_VAT_ACCOUNT` | ligne comptée en impôt au formulaire, sur un compte qui n'est ni `VatPayable` ni `VatRecoverable` (rôle retiré ou changé après coup, contre-passation d'une écriture dont le compte a changé de rôle, SQL direct) | − effet au formulaire |
| `TAX_LINE_ON_OTHER_SIDE` | ligne comptée en impôt au formulaire sur le compte de TVA **de l'autre côté** (TVA d'achat au crédit de la TVA due, TVA de vente sur l'impôt préalable — le rang 6 admet `VatPayable` **et** `VatRecoverable` pour tout code `CH`, `vat_lines.rs:494`) | les deux côtés |
| `TAX_AMOUNT_DEVIATION` | groupe dont la TVA s'écarte de base × taux (AC-6) | aucun (0, 0) |

**Vocabulaire des conditions** : une ligne est « **comptée en impôt** » si elle porte au moins une contribution de
`part: tax` au formulaire (`form.lines[*].contributions`) ; le **côté** où elle est comptée est le total sur lequel
tombe son effet (`taxDue` ou `inputTax`, par `effet_sur_les_totaux`), jamais un chiffre lu par son numéro ; le côté
d'un compte est celui de son rôle (`VatPayable` → `taxDue`, `VatRecoverable` → `inputTax`). Algorithme, **par ligne
lue, dans cet ordre** : (1) si `mouvement = effet` sur les deux côtés, ce n'est pas un écart ; (2) compte de rôle
`VatPayable` ou `VatRecoverable` : sans code → `UNCODED_LINE_ON_VAT_ACCOUNT`, codée et non comptée en impôt →
`CODED_LINE_NOT_COUNTED`, codée et comptée en impôt **dont l'effet tombe sur l'autre total que celui de son compte**
→ `TAX_LINE_ON_OTHER_SIDE` ; (3) tout autre compte (la ligne est
alors lue par la clause (ii) seulement) comptée en impôt → `TAX_LINE_OFF_VAT_ACCOUNT` ; (4) tout autre cas est un
invariant rompu. Une ligne comptée du bon côté a, par la définition des chiffres (83-1a AC-6 à AC-8, AC-10),
`mouvement = effet au formulaire` : elle n'est jamais un écart (étape 1). Le cas (4) est inatteignable avec la vraie
`effet_sur_les_totaux` ; il est testé par un test pur qui **construit à la main** un `FormulaireTva` incohérent
(contribution d'impôt d'effet `(0, 0)` posée sur une ligne d'un compte de TVA : ni du bon côté, ni de l'autre) et
attend `Err` (AC-2).
**Aucun** genre « écriture de décompte d'une autre période » (C-3-5 : Epic 84).

**AC-5 — Les motifs d'une ligne codée non comptée.** `reason` (liste fermée `MotifNonCompte::ALL`, testée dans les
deux sens), dans cet ordre : `foreign_code` (code d'une autre juridiction que `CH`) ; `deferred_role` (rôle de ligne
`base_deferred` ou `tax_deferred`) ; `base_role` (rôle `base` sur un compte de TVA, refusé par l'API, `VAT_BASE_LINE_ON_VAT_ACCOUNT`, `vat_lines.rs:524` ;
possible par un changement de rôle du compte) ; `form_warning` (ligne `tax` que le formulaire nomme dans un
avertissement **bloquant** — `formWarning` porte alors son code, lu par `CodeAvertissementFormulaire` de 83-1a, jamais
par une chaîne recopiée : `VAT_FORM_BOX_UNRESOLVED`, `VAT_RATE_MISSING_AT_DATE`, `VAT_TAX_ON_UNTAXED_CODE`,
`VAT_FORM_LINE_OUTSIDE_REGISTRATION`, 83-1a AC-9 et AC-13 ; un avertissement non bloquant, qui laisse sa contribution
à la ligne, n'est jamais un motif ; si plusieurs avertissements bloquants nomment la ligne, le premier dans l'ordre de
`form.warnings`). Une ligne `tax` `CH` sans contribution et sans avertissement bloquant est un invariant rompu (83-1a
AC-9 et AC-13 garantissent l'une ou l'autre ; la ligne datée d'un jour non inscrit est ainsi un `form_warning` de
code `VAT_FORM_LINE_OUTSIDE_REGISTRATION` — c'est la forme que prend ici le motif `outside_registration` de la fiche
mère, C-3-8 ; C-3a-4).

**AC-6 — L'écart base × taux, réemployé de la saisie (C-3-9).** `kesh-core` rend publique la fonction
`avertissements_du_groupe` (`vat_lines.rs:534`, aujourd'hui privée ; ou un enveloppe publique de même nom de module,
au choix du développement — **une seule** comparaison base × taux dans le dépôt). Pour chaque groupe
`(entry_id, vat_group)` des lignes de code `CH` et de rôle `base` ou `tax` lues (membre grand livre), la concordance
construit les `LigneACoder` (débit, crédit, rôle et type du compte, `vat`), le `CodeLu` du code (`CodeDuFormulaire`
de 83-1a), le `StatutTva` de la date de l'écriture (`statut_a_la_date(inscriptions, [réglage de l'année], date)`,
`vat_settings.rs:541`) et le taux à la date (`TauxParDate`, converti en `TauxALaDate` de cette date, clé
`(Juridiction::CH, catégorie)`).
**Les taux des codes d'achat et de correction** : `avertissements_du_groupe` compare **tout** code à catégorie
(`IPM`, `COR`… en portent une) ; sans le taux d'un code d'achat, un groupe d'achat rendrait
`VAT_RATE_MISSING_AT_DATE` (ignoré ici) et **aucun** écart base × taux d'achat — ni celui de la part déductible
faussée ci-dessous, ni celui de 83-4a (son AC-7) — ne se verrait jamais. **83-1b livre ce taux** : son
`taux_des_lignes` lit une entrée par (catégorie, date d'écriture) des lignes dont le code porte une catégorie, **de
tout genre** (83-1b AC-6, D-1b-4, avec son test `kesh-db` « un code d'achat à catégorie a son taux dans le
`TauxParDate` rendu »). 83-3a **ne lit donc aucun taux elle-même** : elle consomme le `TauxParDate` de l'entrée
rendue par `formulaire_tva_et_entree` — les lignes lues par le membre grand livre pour ses groupes sont les lignes
de code `CH` de rôle `base` ou `tax`, les mêmes que celles du formulaire, si bien que chaque couple (catégorie,
date) dont elle a besoin y figure (C-3a-5, annoté). Étape 0 : vérifier au code que `taux_des_lignes` lit bien tous
les genres ; si ce n'est pas le cas, **la correction se fait dans la lecture de 83-1b** (une seule lecture datée des
taux), jamais par une seconde lecture ici. Le test qui prouve la chaîne est l'e2e ci-dessous (part déductible faussée →
écart). Chaque avertissement `VAT_AMOUNT_DEVIATION` rendu devient un écart `TAX_AMOUNT_DEVIATION` sur la ligne qu'il
nomme, avec `expected` et `found` ; `VAT_RATE_MISSING_AT_DATE` est ignoré ici (le formulaire l'avertit déjà, et la
ligne de TVA est alors un écart `CODED_LINE_NOT_COUNTED`, motif `form_warning`). **Limite connue (Q-3-2, C-4-13)** :
la part déductible d'un code d'achat est celle **du code aujourd'hui** (`vat_codes.deductible_pct`, lue par
`avertissements_du_groupe` comme à la saisie) : la changer après coup fait apparaître des écarts base × taux sur les
écritures passées, sans qu'aucun chiffre ne change ; elle est fixée par un test (AC-12) et dite à `docs/api-external.md`
(AC-14). Tests (purs et e2e) :
- une vente à **une base et deux lignes `tax`** du même côté dont la somme vaut base × taux → aucun écart ;
- un achat à **part déductible 60 %** (scission de 81-4b : part déductible codée sur `VatRecoverable`, part non
  déductible **sans code** sur la charge) → aucun écart (la part portée à la charge n'est ni sur un compte de TVA, ni
  codée) ; la même écriture dont la part déductible est faussée de 0,05 → un écart `TAX_AMOUNT_DEVIATION` ;
- deux lignes de base et une ligne `tax` : tolérance de deux centimes (un par ligne de base) ;
- une acquisition aux deux côtés de sens opposés → aucun écart ;
- une contre-passation d'une écriture codée (attributs recopiés par `reverse_in_tx`, `journal_entries.rs:3307`, lecture
  des attributs `:3937`) → aucun écart ;
- un groupe de vente **sans ligne de TVA** en méthode effective, un jour inscrit (la TVA oubliée : seule la ligne de
  base est codée) → un écart `TAX_AMOUNT_DEVIATION` sur la ligne de base, d'`expected` base × taux et de `found` 0, de
  statut `amount_deviations_only` (aucune ligne de TVA, donc aucun mouvement à expliquer) ; le même groupe daté d'un
  jour non inscrit → aucun écart de ce genre (la saisie fait de même, ci-dessous, « Pièges »).

**AC-7 — Statut, comptes désignés, période.**
- `status` : `balanced` (aucun écart) ; `amount_deviations_only` (seulement des `TAX_AMOUNT_DEVIATION`) ;
  `discrepancies` (au moins un écart d'un autre genre). Liste fermée testée.
- `designatedAccountMismatches` (C-3-10) : pour la TVA due et l'impôt préalable, si
  `company_invoice_settings.default_vat_payable_account_id` (resp. `default_vat_recoverable_account_id`) est posé et
  n'est pas le compte **actif** qui porte le rôle `VatPayable` (resp. `VatRecoverable`), une entrée
  `{ side: "taxDue"|"inputTax", designatedAccountId, roleAccountId }` (`roleAccountId` `null` si aucun compte ne porte
  le rôle). Sans effet sur le statut ni les chiffres. L'entrée ne porte que des identifiants : les numéros de compte
  de l'avis se résolvent à l'écran (83-3b, C-3b-5) ; les y ajouter serait un enrichissement du contrat, non exigé
  ici. Test e2e : compte désigné différent du compte de rôle → entrée ;
  identiques → liste vide.
- `period` : celui du formulaire, recopié (`provisional` compris).

### Lecture, calcul, route

**AC-8 — La lecture du grand livre (`kesh-db`).** `kesh-db/src/repositories/vat_concordance.rs` (neuf) :
`lignes_de_concordance(executor, company_id, du, au) -> Vec<LigneDeConcordance>` — **une** requête :
`journal_entry_lines` ⋈ `journal_entries` (`company_id` lié, `entry_date BETWEEN ? AND ?`) ⋈ `accounts` (numéro, nom,
type, rôle ; `company_id` lié aussi, défense en profondeur comme celui des codes) ⟕ `vat_codes` (`company_id` lié à celui de l'écriture ; **aucun** filtre `active`), `WHERE accounts.role IN
(?, ?) OR (jel.vat_code_id IS NOT NULL AND vc.jurisdiction = ? AND jel.vat_role IN (?, ?))` — les deux rôles de
compte liés depuis `AccountRole::VatPayable.as_str()` et `AccountRole::VatRecoverable.as_str()`, la juridiction depuis
`Juridiction::CH`, les deux rôles de ligne depuis `VatLineRole::Base.as_str()` et `VatLineRole::Tax.as_str()` (comme
la lecture de 83-1b ; constantes, jamais de littéral dans le SQL : patron `FILTRE_SUISSE`,
`repositories/vat_settings.rs:41`) ; tri (date, numéro d'écriture, `entry_id`, `line_order`). Colonnes : `lineId`,
`entryId`, `entryNumber`, `entryDate`, `journal`, `description`, `accountId`, numéro, nom, type et rôle du compte,
`debit`, `credit`, `vat_code_id`, code court et juridiction du code, `vat_role`, `vat_group`, `vat_base_amount`. **Aucune
jointure** à une table de document. Et `comptes_designes_et_roles(executor, company_id)` (AC-7). Tests d'intégration
`kesh-db/tests/vat_concordance_repository.rs` : ligne sans code sur `VatPayable` **et sur `VatRecoverable`** lues ; ligne **sans code** sur
`ForeignVatPayable`, `VatPayableDeferred`, `VatSettlement` non lue ; ligne `CH` `tax` sur `VatPayableDeferred` (SQL
direct) **lue** (clause (ii)) ; ligne `CH` `base` sur un compte de produit lue ; ligne `CH` `base` d'une écriture qui
ne touche aucun compte de TVA lue ; ligne `DE` sur un compte de produit non lue ; ligne `DE` sur `VatPayable` lue
(rôle de compte) ; ligne `CH` de rôle `tax_deferred` sur un compte de produit non lue ; compte de rôle `VatPayable`
archivé lu ; autre société non lue ; bornes incluses ; ordre (deux exercices, même période).

**AC-9 — Le calcul pur (`kesh-core`).** `kesh-core/src/accounting/vat_concordance.rs` (neuf, sans I/O) : types
`LigneDeConcordance`, `EntreeConcordance` (le `FormulaireTva`, les lignes du grand livre, l'`EntreeFormulaire` de 83-1a — codes, taux de
tout genre de 83-1b, réglage, inscriptions —, les comptes désignés),
`ConcordanceTva`
(sérialisable, `camelCase`, montants en chaînes comme le formulaire) et
`concorder(&EntreeConcordance) -> Result<ConcordanceTva, InvariantConcordance>`. Ce que rend la route :
`{ period, status, form: { taxDue, inputTax }, ledger: { taxDue, inputTax, accounts: [{ side, accountId,
accountNumber, accountName, debit, credit }] }, difference: { taxDue, inputTax }, discrepancies: [{ kind, reason?,
formWarning?, lineId, entryId, entryNumber, entryDate, journal, description, accountId, accountNumber, accountName,
accountRole, vatCodeId?, vatCode?, vatJurisdiction?, vatRole?, vatGroup?, debit, credit, effectTaxDue,
effectInputTax, expected?, found? }], designatedAccountMismatches }` — `discrepancies` dans l'ordre de la lecture
(une ligne peut porter un écart de mouvement **et** un `TAX_AMOUNT_DEVIATION` : deux entrées, l'écart de mouvement
d'abord).
**`ledger.accounts`** (contrat lu par 83-3b, qui en fait la ligne « comptes lus » de l'écran) : **une entrée par
(côté, compte) ayant au moins une ligne lue par la clause (i)** — `side` `taxDue` pour un compte de rôle
`VatPayable`, `inputTax` pour `VatRecoverable` ; `debit` et `credit` sont les **sommes** de ses lignes de la période
(CHF, `Decimal`) ; les comptes que la seule clause (ii) fait lire (lignes `CH` posées hors des deux rôles) n'y
figurent **jamais** (ils ne sont pas des comptes de TVA : ils paraissent aux écarts, `accountRole` compris) ; un compte
de rôle sans ligne dans la période n'y figure pas. Ordre : côté (`taxDue` puis `inputTax`), numéro de compte, `accountId`.
Invariant, testé en propriété (AC-13) et dans chaque e2e : pour chaque côté, `Σ (credit − debit)` des comptes de
`taxDue`, resp. `Σ (debit − credit)` de `inputTax`, égale `ledger.taxDue`, resp. `ledger.inputTax`.

**AC-10 — Le service et la route.** `kesh-api` :
- service **non tracé** `concordance_tva(acces, lecture, year, period) -> Result<ConcordanceTva, AppError>` dans
  `services/` (fichier neuf `services/concordance_tva.rs`, ou à côté de `formulaire_tva` dans
  `services/formulaire_tva.rs` de 83-1b, au choix du développement) : exige `EXIGENCES_FORMULAIRE_TVA.affichage`
  (83-1b), puis **ouvre un seul instantané de lecture** par **`kesh_db::snapshot::ReadSnapshot::begin(lecture.pool())`**
  (Story 28-3, `crates/kesh-db/src/snapshot.rs` : `REPEATABLE READ` posé pour cette transaction, `START TRANSACTION WITH
  CONSISTENT SNAPSHOT, READ ONLY` — la vue est prise à l'ouverture, et ne dépend pas du niveau d'isolation de la
  session ; refermé par `finish()`, qui rend l'erreur du `ROLLBACK`) et y lit **tout** par `snap.conn()` : le
  formulaire **et** son entrée par le service de 83-1b, le grand livre (AC-8) sur les bornes **calendaires** de la
  période, les comptes désignés (AC-7) ; puis appelle `concorder`. Les taux sont ceux de l'entrée (83-1b, D-1b-4 :
  aucune lecture de taux ici). Sans cet instantané, une écriture passée entre la lecture du formulaire et celle du
  grand livre ferait un faux écart, ou un invariant rompu (`500`) si une ligne comptée au formulaire avait disparu
  entre les deux. *(Le `lecture.pool().begin()` de `services/ecritures.rs:258` n'est pas repris : il prend sa vue à
  la première lecture et la tient pour un niveau `REPEATABLE READ` qu'il ne pose pas ; `ReadSnapshot` est l'outil
  du dépôt pour « plusieurs lectures, un seul instant », C-3a-7.)* `formulaire_tva_et_entree` de 83-1b lit « sur une
  seule connexion, prise une fois au pool » : si elle n'admet pas une connexion fournie, 83-3a en extrait le corps en
  `formulaire_tva_et_entree_sur(conn: &mut MySqlConnection, …)` (nom au choix), dont les deux fonctions de 83-1b
  deviennent les enveloppes, **sans changer leur comportement** (tests de 83-1b verts, inchangés). La société se
  résout **avant** l'ouverture, comme `detail` (`ecritures.rs:250`) — seule lecture hors instantané, sans effet sur lui.
  Garde de source (patron `get_journal_entry_reads_in_one_transaction`, `services/ecritures.rs`, `mod tests`) : le
  corps de `concordance_tva` contient **une** ouverture, `ReadSnapshot::begin(`, aucun `pool().begin()` ni
  `acquire()`, et aucune lecture de `lecture.pool()` autre que cette ouverture et la résolution de la société ; si
  83-3a extrait `formulaire_tva_et_entree_sur`, la même garde lit son corps, qui ne touche **aucun** pool (il ne lit
  que par la connexion reçue) ; la garde passe par `source_assainie` (AC-12) et non par une troncature. Les refus du formulaire passent tels quels (C-3-8 :
  `409 VAT_FORM_UNAVAILABLE` et ses `reason`, `404 VAT_PERIOD_NOT_FOUND`, `400 VALIDATION_ERROR`) ; aucun code
  d'erreur neuf ;
- service tracé `concordance_tva_rapport(acces, lecture, year, period, usage)` dans `services/rapports.rs` (les types
  `DetailsTrace`, `Rapport::nouveau` et `tracer` y sont privés ; patron `formulaire_tva_rapport` de 83-1b, usage
  `Affichage` seul — la concordance n'a pas d'export) et route `GET /api/v1/vat-periods/{year}/{period}/concordance`
  dans `routes/vat_periods.rs` de 83-1b, montée à côté de `…/form` (routes authentifiées, tous rôles, clés d'API
  comprises ; société de `current_user.company_id` ; le handler passe par le service, jamais par `state.pool`) ;
  trace `report.generated`, `details_json` `{ "report_type": "vat-concordance", "year", "period", "period_start",
  "period_end" }` (bornes calendaires), par la variante de `DetailsTrace` de 83-1b dont le `report_type` est porté par
  la variante (83-1b, AC-6 et choix de sa validation P3) ; aucun outil MCP (C-1-13, C-3-11). `crates/kesh-api/tests/services_motif.rs` : une ligne neuve
  à `TABLE_DES_TRACES` (`concordance_tva_affichage`, service `Svc::ConcordanceTva` neuf) et l'assertion des effectifs
  relevée d'une ligne et d'un couple — **recomptée à la source** après les lignes de 83-1b et de 83-2a
  (`grep -cE '^        num: [0-9]+,' crates/kesh-api/tests/services_motif.rs` : `grep -c 'num:'` compte aussi le
  champ de `Ligne` et la ligne hors table `num: 0`, 21 pour 19 lignes), jamais additionnée de confiance. **« Une
  ligne » n'est pas tout** : ce fichier fait tourner la table par la route (`table_des_traces_par_la_route`, qui
  exige `200`) et par le service (`ac9_b`), et huit boucles sur `SERVICES` (refus MCP, canal API, société) ; la
  variante `Svc::ConcordanceTva` appelle donc ses `match` (`requete` — chemin `…/vat-periods/{year}/{period}/
  concordance` et `report_type` `vat-concordance`, `jouer`, `portee_exigee`, `dem_defaut`, `usage_export`), une
  demande par année et période (`Dem` neuve **ou celle que 83-1b a posée pour le formulaire**, réemployée), des
  symboles de détails aux bornes **calendaires** de la période (`period_start`, `period_end`, non ceux d'un exercice)
  et des livres de `poser_livres` dotés d'une année réglée (méthode effective, périodicité, contre-prestations
  convenues, inscription couvrant la période) — sans quoi la route rend `409` et la table rougit. **La concordance
  n'a pas d'export**, et le fichier en prête un à tout service par des bras `_` : `usage_export` (`_ => Usg::Pdf`,
  `services_motif.rs:921-926`), que jouent pour **chaque** service de `SERVICES` les boucles d'export — AC8 (d)
  (`:1471-1475`, exports jamais servis au MCP), AC8 (e) (`:1531-1540`, qui n'écarte que `Svc::BalanceAgee`), AC9 (a)
  (`:1640-1645`, `[Usg::Affichage, usage_export(svc)]`) et AC9 (c) (`:1882-1887`, rendu en échec) ; et les cas (c)
  prêtent un exercice à tout service à période (`_ => Params { fy: 0, .. }` `:1334`, `_ => Params { fy: INEXISTANT,
  .. }` `:1359`), que la concordance, lue par année et période, ignore — son contrôle « avec la portée, la demande
  doit échouer » rougirait. D'où, **sans aucun bras `_` pour la variante neuve** (un bras explicite à chaque `match`,
  `SERVICES` porté de neuf à dix éléments par la concordance, onze si 83-3a y pose aussi le formulaire, ci-dessous) :
  `usage_export` rend `Option<Usg>` (`None` pour `Svc::ConcordanceTva`) et chaque
  boucle d'export **saute** un service sans export (le refus d'export d'un service qui n'en a pas n'a pas de sens : il
  n'existe aucun usage `Export` à refuser) ; `jouer` sert la concordance en `Usg::Affichage` seul (un autre usage est
  une panique de test nommée, comme les `panic!` de `requete`, `:732`, `:753`) ; cas (c-val) : **sans objet** (bras
  explicite `continue` : le service ne juge rien avant de lire — l'année est un `i32` déjà contrôlée par le handler,
  la période se juge après `year_not_set`, 83-1b AC-6) ; cas (c-lec) : numéro de période hors de `1..=n` (`9`)
  sur une année réglée → refus avant la lecture sans la portée, `404 VAT_PERIOD_NOT_FOUND` avec elle ; `cas_c` joue
  la `Dem` par défaut du service et ne fait varier que `Params` : le numéro absent est donc un champ neuf de `Params`
  sur le patron de `gl_inverse` (`periode_inexistante: bool`), que lit la fonction de demande de la concordance. 83-3a
  suit le choix de 83-1b pour le formulaire (étendre `SERVICES` et ses boucles, ou tenir les deux services de TVA-3
  dans une table à côté) et le consigne au Dev Agent Record. 83-1b (AC-7) ajoute `Svc::FormulaireTva` et sa ligne de
  table, mais ne dit rien de `SERVICES` : si son Dev Agent Record n'a rien posé, 83-3a le pose pour **les deux**
  services, d'où **onze** éléments (`[Svc; 11]`), `Svc::FormulaireTva` avec ses bras explicites, les mêmes cas (c) que
  la concordance (même lecture par année et période) et un `usage_export` à `Some(Usg::Pdf)` si son service sert
  l'export (il est générique sur l'usage, 83-1b AC-6), `None` sinon ; si 83-1b a déjà étendu `SERVICES`, 83-3a n'y
  ajoute que la concordance. Le nombre se **recompte à la source** (les lignes `Svc::` de la constante) et les phrases
  de dénombrement du fichier (« les neuf services », « les dix services ») suivent. **Garde de comptage** :
  `ac10_vi_services_sans_axum_ni_app_state` (`:2891`) exige `services.len() == 16` fichiers sous `services/`
  (`:2898-2899`, et son message) ; chaque fichier neuf (`services/formulaire_tva.rs` de 83-1b ; `services/
  concordance_tva.rs` si 83-3a le crée) relève ce nombre et ce message, recomptés à la source (`ls
  crates/kesh-api/src/services/*.rs | wc -l`), et ne nomme ni `axum`, ni `AppState`, ni `CurrentUser` (`RESIDUS_VI`).
- Tests e2e : chaque refus hérité — `400 VALIDATION_ERROR`, `404 VAT_PERIOD_NOT_FOUND`, et `409 VAT_FORM_UNAVAILABLE`
  pour **chacune** de ses `reason` (`year_not_set` ; `not_registered` ; `method_not_served` en TDFN **et** en taux
  forfaitaire ; `consideration_not_served` en contre-prestations reçues) — rend le même corps que la route `…/form`
  et **n'écrit aucune trace** ; trace `report.generated` de ces détails (session, et clé d'API → `actor_type =
  'api_key'`) ; rôle Consultation admis.

### Les tests qui ferment #392

**AC-11 — Le test réécrit : `credit_note_vat_seen_by_concordance`** (`crates/kesh-api/tests/vat_concordance_e2e.rs` ;
commentaire de tête : « réécriture de `credit_note_excludes_vat_from_report`, `kesh-report/tests/vat_report_reconciliation.rs`,
qui gravait #392 »). Année 2026 réglée, trimestrielle, effective, convenue, inscription au 1.1.2026 ; comptes `2200`
(rôle `VatPayable`) désigné pour la TVA due. Une facture validée le 15.6.2026 (TVA 81,00 sans code, au crédit de
`2200`), puis son avoir daté du 1.7.2026 (`create_credit_note`, `credit_notes.rs:381` : 81,00 sans code, au débit de
`2200`). Assertions :
1. concordance du **T3** : `ledger.taxDue = −81.00`, `form.taxDue = 0.00`, `difference.taxDue = −81.00`, **un** écart
   `UNCODED_LINE_ON_VAT_ACCOUNT` dont le `lineId` est la ligne de TVA de l'écriture de l'avoir (`effectTaxDue =
   −81.00`), `status = discrepancies` — l'avoir est **vu** par le membre grand livre ;
2. concordance du **T2** : un écart `UNCODED_LINE_ON_VAT_ACCOUNT` de `+81.00` (la facture), statut `discrepancies` ;
   l'émission de l'avoir ne change pas la concordance du T2 (même JSON avant et après, hors trace) ;
3. **variante codée** — test **distinct**, sur une **autre société** (sans la facture ni l'avoir des assertions 1
   et 2, dont la ligne non codée rendrait le T2 `discrepancies`) : la même vente passée par une écriture codée (code
   de vente au taux normal, groupe base + TVA sur `2200`, journal Ventes, sans document) en juin, et sa
   contre-passation (`POST /journal-entries/{id}/reverse`) datée du 1.7.2026 — `/reverse` date l'écriture inverse du
   **jour** de l'horloge (`CancellationDating::Today`, `journal_entries.rs:3405`) : l'état du test porte une
   horloge arrêtée au 1.7.2026 par `common::horloge::avec_horloge(state, instant)`
   (`crates/kesh-api/tests/common/horloge.rs`, comme 83-1b AC-1 : aucun montage de `HorlogeFixe` recopié, jamais
   `KESH_TEST_INSTANT`) → T2 et T3 `balanced`,
   `difference` nulle ; au T3, `form.taxDue = −81.00 = ledger.taxDue` (les deux membres voient la diminution, chacun
   par sa propre lecture).

**Preuve qu'il rougit sur l'ancien comportement** — l'ancien rapport **existe encore** quand 83-3a se développe : il
n'est retiré que par 83-6 (partie A, l'ex-83-2c, développée en dernier ; C-0-8) ; mais sa route ne rend pas la forme
de la concordance, si bien que la preuve passe par une **sonde de mutation**, jouée au développement, consignée au
Dev Agent Record et **non commitée** : restreindre
la lecture `lignes_de_concordance` aux écritures liées à une facture validée (le filtre de l'ancien rapport,
`INNER JOIN invoices i ON i.journal_entry_id = jel.entry_id … i.status = 'validated'`, `vat_report.rs:266-280` à la
tête de la fiche, `due_account_balance_sales_scope`) → les assertions 1 rougissent (l'avoir redevient invisible) ; la remise en état les ramène au vert.
**L'ancien test** : à l'étape 0, `credit_note_excludes_vat_from_report` existe encore
(`crates/kesh-report/tests/vat_report_reconciliation.rs:539`) ; 83-3a retire **cette seule fonction** (elle grave
le défaut ; C-3-1, et 83-6 le prévoit, sa table des dépendances) et le consigne au Change Log ; le reste du fichier,
et l'ancien rapport, restent à 83-6.
Seconde sonde : faire relire au membre grand livre `form.lines` au lieu de sa requête → l'assertion 1 rougit
(l'écriture non codée n'est plus vue).

**AC-12 — Les autres genres, un test chacun, et les gardes.** `vat_concordance_e2e.rs` :
- `TAX_LINE_OFF_VAT_ACCOUNT` : écriture codée de vente (TVA sur `2200`), puis rôle `VatPayable` **retiré** de `2200`
  et posé sur un autre compte (SQL direct, comme un changement de rôle après coup) → écart sur la ligne, effets
  `(−81.00, 0)` ; et la ligne n'est pas lue en « sans code » ;
- `TAX_LINE_ON_OTHER_SIDE` : TVA d'un code d'achat au **crédit** de `2200` (admis par le rang 6) → un écart, effets
  sur les deux côtés, et `difference` = somme des effets ;
- `CODED_LINE_NOT_COUNTED` : un code de vente sans catégorie (chiffre 220) portant une ligne `tax` sur `2200` → motif
  `form_warning`, `formWarning = VAT_TAX_ON_UNTAXED_CODE` ; une ligne `tax` d'un code de vente **imposable** sur
  `2200` datée d'avant l'inscription (période où l'inscription commence au 15 du mois ; posée par SQL direct, le
  rang 3 de la saisie la refusant — C-3a-3) → `VAT_FORM_LINE_OUTSIDE_REGISTRATION` ; une ligne de code `DE` posée par
  SQL sur `2200` → `foreign_code` ; une ligne `CH` de rôle `tax_deferred` posée par SQL sur `2200` → `deferred_role` ;
- **juridiction** (C-3-7, note § 5.2) : une vente et un achat `DE` sur `ForeignVatPayable` / `ForeignVatRecoverable`
  → la concordance est **identique** (JSON comparé) à celle de la même période sans elles ; et l'**écriture mixte** de
  la note internationale § 7 (exportation dont la base porte un code `CH` de chiffre 220 et dont la TVA étrangère
  porte un code `DE` sur `ForeignVatPayable`, dans la même écriture, montage de 83-1b AC-4) → aucun écart, la ligne
  `DE` n'est pas lue ;
- **#1605** : une écriture codée du journal Banque (vente au taux normal, TVA sur `2200`) → aucun écart ;
- **invariant** dans **chaque** test e2e : `difference = Σ effets`, côté par côté ;
- **garde « aucune jointure aux documents »** : un test de source qui lit `repositories/vat_concordance.rs` et
  le fichier de service de la concordance **par `source_assainie`**
  (`crates/kesh-api/tests/common/source_assainie.rs`, inclus par `#[path = "common/source_assainie.rs"] mod
  assainissement;` comme `audit_acteur_garde.rs:124` — commentaires de ligne retirés et blocs `#[cfg(test)]` **masqués
  par appariement d'accolades** ; **pas** de troncature au premier `#[cfg(test)]`, qui a perdu jusqu'à 686 lignes de
  production dans d'autres gardes, d'après le doc-comment de ce module, et pas de nouveau parseur : « D2 », Story
  35-8a1) — un doc-comment qui dit « aucune jointure à `invoices` » ne doit pas la faire rougir —, et échoue
  s'ils nomment `invoices`, `credit_notes`, `supplier_invoices`, `invoice_settlements` ou `journal_entry_id` (patron
  des gardes de source du dépôt, ex. `vat_rates_acces_garde.rs`), avec un témoin qui la fait rougir sur un texte
  fautif ;
- **garde « noms de codes »** : aucun littéral exact `"TVA"`, `"IPM"`, `"DIMCP"` dans le code de production neuf
  (consignes de l'epic), lu par la même `source_assainie` ; les tests créent leurs codes ou les retrouvent par genre,
  chiffre, catégorie, juridiction ;
- **jours non inscrits (C-3a-9)** : année réglée, inscription au 15 du mois, une ligne **sans code** sur `2200` datée
  d'avant l'inscription, dans la même période → un écart `UNCODED_LINE_ON_VAT_ACCOUNT` (le mouvement se lit sur la
  période calendaire entière) ;
- **limite de la part déductible du jour (Q-3-2, C-4-13)** : un achat codé à 50 % passé **scindé** (aucun écart), puis
  `PUT /vat-codes/{id}` portant la part à 80 % → la concordance de la **même** période rend un `TAX_AMOUNT_DEVIATION`
  (la scission juste d'hier s'écarte de la part d'aujourd'hui), sans qu'aucun chiffre du formulaire ne bouge — test
  qui fixe la limite (réversible : 83-4a, Q-4-6) ;
- **montage commun** : l'année réglée, l'inscription, les comptes de rôle (`2200`, `1171`) et la recherche des codes
  par genre, chiffre, catégorie et juridiction se réemploient du montage de `vat_form_e2e.rs` (83-1b) ; s'il n'est
  pas déjà sous `crates/kesh-api/tests/common/`, 83-3a l'y met en commun — **aucun helper recopié** (83-4a et 83-5b
  le trouvent).

**AC-13 — Propriétés (`kesh-core`).** Générateur : celui de 83-1a, **sa seule définition** — le module
`crates/kesh-core/src/accounting/vat_form_generateur.rs` (83-1a AC-6, C-1a-9), public sous `#[cfg(any(test, feature =
"test-support"))]`, qui expose le tirage d'une `EntreeFormulaire` par graine et ses briques (code, ligne, groupe) —
que les tests de `vat_concordance_tests.rs` (même crate) appellent **sans le recopier ni modifier un fichier de
83-1a** (lignes codées tirées au hasard, tous genres et chiffres, deux côtés, bases déclarées, deux versions du
formulaire, jours inscrits ou non) ; si le Dev Agent Record de 83-1a déclare une autre forme (module de test privé),
l'écart se reporte ici avant le développement, et 83-3a ne copie jamais le générateur. Le tirage est **étendu**, dans
`vat_concordance_tests.rs`, de lignes du grand livre : lignes sans code sur `VatPayable` / `VatRecoverable`, lignes
`tax` posées sur le compte de l'autre côté ou hors compte de TVA (compte différé, étranger ou de décompte compris),
lignes de rôle différé, lignes `DE` sur un compte suisse. **Règle de reprise des lignes du tirage au grand livre** :
une ligne du tirage (celles de `EntreeFormulaire.lignes` comme celles qu'ajoute l'extension) figure au grand livre
**si et seulement si** la lecture de l'AC-1 la lirait : son compte porte le rôle `VatPayable` ou `VatRecoverable`
(quels que soient son code, sa juridiction et son rôle de ligne — clause (i)), **ou** elle porte un code `CH` de rôle
`base` ou `tax` (clause (ii)) ; une ligne `DE`, ou de rôle différé, posée sur un compte qui n'a pas l'un de ces deux
rôles n'y figure pas — même si le générateur de 83-1a en met dans `lignes` (sa fonction pure les tolère : 83-1a
AC-3, `VAT_FORM_FOREIGN_LINE_IGNORED`, et « différés ignorés »). La règle est **une** fonction du test, qui reprend
le prédicat de l'AC-1, non deux listes. Pour tout
tirage : `calculer_formulaire` (83-1a) puis `concorder` ; (a) `difference = Σ effets`
exactement, sur chaque côté ; (a bis) `ledger.accounts` somme, côté par côté, à `ledger.taxDue` et `ledger.inputTax` (AC-9) ; (b) toute ligne lue dont le mouvement n'est pas égal à son effet au formulaire, sur
l'un des deux côtés — qu'elle soit sur un compte `VatPayable`/`VatRecoverable` ou non —, est listée **exactement une
fois** en écart de mouvement ; (c) aucune ligne comptée du bon côté n'est listée en écart de
mouvement ; (d) `concorder` ne rend jamais `Err` sur un tirage cohérent. Tests purs nommés de l'invariant rompu,
**un par variante d'`InvariantConcordance`** (AC-2) : contribution d'impôt dont la ligne manque à la lecture ; ligne
du grand livre de code `CH` absente de `form.lines` ; code absent de `codes` ; résidu non nul — plus le cas (4) de
l'AC-4 (formulaire construit à la main).

**AC-14 — Documentation.** `docs/api-external.md` : la route ajoutée à la ligne du tableau des routes lisibles qu'a
écrite 83-1b (son AC-8 : `GET /vat-periods/{year}`, `…/form`), et sa section : paramètres, forme du résultat, genres d'écart et
motifs (listes fermées), invariant « différence = somme des effets », statut, refus hérités du formulaire, phrase
« la concordance lit tout le mouvement des comptes de rôle `VatPayable` et `VatRecoverable`, et les lignes codées
d'un code suisse posées sur tout autre compte ; les comptes différés (mode reçu) et de TVA étrangère n'entrent pas
dans ses totaux ; elle ne lit aucun document » ; la forme de `ledger.accounts` (une entrée par compte de rôle lu,
sommes de ses lignes) ; la lecture de la période **calendaire** entière, jours non inscrits compris (C-3a-9) ; et la
**limite de la part déductible** : « la part déductible d'un code d'achat est celle du code au jour de la lecture ;
la modifier fait apparaître des écarts base × taux sur les écritures passées » (Q-3-2). Aucun outil MCP n'expose la
route (C-3-11). Le manuel utilisateur n'est pas touché ici : la concordance y entre avec son écran (83-3b) et la
réécriture du chapitre par 83-6. Aucune garde de textes ne rougit (`textes_coherents.rs`).

## Tâches

- [x] T0 — Étape 0 : relire au code ce que 83-1a et 83-1b ont livré (Dépendances, chaque ligne vérifiée et citée
  au Change Log) ; `grep -rn credit_note_excludes_vat_from_report crates/` (l'ancien rapport n'est retiré que par
  83-6, développée après : la fonction existe encore ; retirer **cette seule fonction**, et une aide du fichier
  qu'elle laisserait inutilisée, C-3-1 ; consigné au Change Log).
- [x] T1 — `kesh-core` : réemploi d'`effet_sur_les_totaux` de 83-1a (AC-3) ; `avertissements_du_groupe` publique (AC-6) ;
  `vat_concordance.rs` : types, listes fermées (genres, motifs, statuts), `concorder` (AC-2, AC-4 à AC-7, AC-9) ;
  tests purs et propriétés (AC-13).
- [x] T2 — `kesh-db` : `repositories/vat_concordance.rs` (AC-8), tests d'intégration (aucune lecture de taux : celle
  de 83-1b, tous genres, AC-6, C-3a-5).
- [x] T3 — `kesh-api` : service `concordance_tva` en **un instantané** `ReadSnapshot` (et l'extraction de
  `formulaire_tva_et_entree` sur une connexion fournie si 83-1b ne l'offre pas), service tracé dans
  `services/rapports.rs`, handler (dans `routes/vat_periods.rs` de 83-1b), montage dans `lib.rs`, ligne de
  `TABLE_DES_TRACES` et ce qu'elle entraîne dans `tests/services_motif.rs` (variante `Svc` sans bras `_`, `match`,
  `usage_export` en `Option` et boucles d'export qui sautent la concordance, cas (c) explicites avec leur champ de `Params`,
  garde de comptage des fichiers de `services/` (`ac10_vi`), livres dotés d'une année réglée : AC-10).
- [x] T4 — Tests e2e `crates/kesh-api/tests/vat_concordance_e2e.rs` (AC-10 à AC-12), sondes de mutation de l'AC-11
  jouées et consignées.
- [x] T5 — `docs/api-external.md` (AC-14).
- [x] T6 — Gates : nextest **complète** (touche `kesh-db`), gate frontend inchangé (pour la forme), pas d'E2E
  Playwright (aucun écran) ; compteurs recomptés (aucune migration : audit des migrations et squash inchangés,
  vérifiés).

## Dev Notes

### L'existant, lu au code (tête `7e80b426e`)

- **#392, l'ancien rapport** : `crates/kesh-report/src/vat_report.rs` — la « réconciliation » (`:211-242`,
  `due_account_balance_sales_scope` `:266`) relit le grand livre **avec le filtre du rapport** (lignes liées à une
  facture validée) ; un avoir, lié par `credit_notes.journal_entry_id`, est invisible des deux côtés. Le test qui le
  grave : `crates/kesh-report/tests/vat_report_reconciliation.rs:539` (`credit_note_excludes_vat_from_report`). Tout
  ceci est retiré par 83-6 (partie A, ex-83-2c, développée **après** 83-3a ; C-0-8) ; 83-3a n'en retire que la
  fonction `credit_note_excludes_vat_from_report` (C-3-1, AC-11).
- **Rôles de compte** : `AccountRole` (`kesh-core/src/chart_of_accounts/mod.rs:68`, quatorze rôles ; `VatPayable`,
  `VatRecoverable`, `VatSettlement` singletons, `:157-178` ; différés et étrangers non singletons). Côté base :
  `kesh_db::entities::account::AccountRole` (`entities/account.rs:90`, texte PascalCase dans `accounts.role`). La
  colonne générée `singleton_role` est `active`-aware : un compte archivé garde `role`, d'où la lecture
  `accounts.role IN (…)` (archivés compris) et le compte **actif** pour l'AC-7.
- **Contrôles de la saisie** (`kesh-core/src/accounting/vat_lines.rs`) : `est_compte_de_tva_suisse` (`:407`, différés
  compris), `est_cote_impot_prealable` (`:437`, rendue publique par 83-1a), `refus_de_ligne` (`:449` ; rang 6 `:494-525`
  : une ligne `tax` d'un code `CH` sur `VatPayable` **ou** `VatRecoverable`, quel que soit le genre — d'où le genre
  `TAX_LINE_ON_OTHER_SIDE`), `avertissements_du_groupe` (`:534-650` : côté par côté, tolérance `centime × n` bases,
  base déclarée comparée seule, part déductible du côté préalable via `tva_attendue` `:732`), `TauxALaDate` (`:652`,
  clé `(Juridiction, catégorie)`), `CodeLu` (`:119`). Les contre-passations recopient les attributs sans contrôle
  (`controle_tva_requis` `:384`).
- **Lecture des codes** : `code_lu` (`repositories/vat_lines.rs:44`).
- **Réglages** : `statut_a_la_date` (`kesh-core/.../vat_settings.rs:541`), `StatutTva` (`:528`), `ReglageAnnee`
  (`:326`) ; `vat_settings::load_for_company` (`kesh-db/.../vat_settings.rs:54`, inscriptions `CH`/`domestic`).
- **Comptes désignés** : `company_invoice_settings.default_vat_payable_account_id` /
  `default_vat_recoverable_account_id` (`entities/company_invoice_settings.rs:27`), lus par la validation d'une
  facture (`invoices.rs:2574`) et d'un avoir (`credit_notes.rs:575`, `:751`) ; colonnes **distinctes** du rôle du
  compte (à l'installation, les comptes de rôle sont verrouillés par `lock_vat_role_accounts_in_tx`,
  `company_invoice_settings.rs:2049`, qui ne lit ni n'écrit les réglages ; la fixture de test désigne un compte sans
  rôle, ci-dessous) et modifiables séparément : d'où l'AC-7.
- **Factures et avoirs non codés** jusqu'à l'Epic 85 (`kesh-db/tests/invoices_validate_vat.rs`) : leur TVA est une
  ligne sans code sur le compte désigné — l'AC-11 s'en sert.
- **Patron de rapport tracé** : `Rapport::afficher` (`services/rapports.rs:564`), `DetailsTrace` (`:438`), lecture sans
  trace qui rend directement (`:1119`) ; exigences `EXIGENCES_TVA` (`:170`) — 83-1b ajoute `EXIGENCES_FORMULAIRE_TVA`.
- **Routes** : `GET /vat-settings` montée `lib.rs:1366` (authentifiées, tous rôles) ; l'ancienne `GET /reports/vat`
  `lib.rs:1625` (retirée par 83-6) ; `POST /journal-entries/{id}/reverse` `lib.rs:723`.
- **Fixture** : `seed_accounting_company` (`kesh-db/src/test_fixtures.rs:104`) désigne le compte `2000` pour la TVA
  due **sans lui poser de rôle** : les tests e2e de 83-3a créent ou désignent un compte `2200` de rôle `VatPayable`
  (et `1171` `VatRecoverable`), ou suivent la fixture qu'emploient les tests e2e de 83-1b.

### Pièges

- **Aucun filtre partagé** (C-3-2) : relire `form.lines`, ou lire le grand livre avec la clause du formulaire
  (rôles de ligne `base` et `tax` seuls, filtre `CH` seul), referait #392. La sonde de mutation de l'AC-11 le prouve.
- **Un seul instantané** (AC-10) : formulaire, taux, grand livre et comptes désignés lus dans le **même**
  `ReadSnapshot` ; deux lectures sur deux connexions feraient d'une écriture concurrente un faux écart ou un `500`.
- **Les taux d'achat** (AC-6) : l'entrée du formulaire les porte (83-1b, D-1b-4) ; la concordance n'en lit aucun
  elle-même, et ne les relit pas — sans eux la part déductible ne se contrôlerait jamais.
- **Les chiffres et les noms de codes** : aucun nombre de 100 à 999 dans `vat_concordance.rs` (garde mécanique, AC-3),
  aucun nom de code du jeu suisse (garde, AC-12).
- **Les avertissements de la saisie ont un rang** (`ligne`, 1-based dans l'écriture) : la concordance doit renuméroter
  les lignes d'un groupe et revenir au `lineId` (table rang → `lineId` par écriture).
- **`avertissements_du_groupe` lit le statut** : hors méthode effective ou à une date non assujettie, un groupe sans
  ligne de TVA ne s'avertit pas ; c'est voulu (la saisie fait de même).
- **Une ligne, deux écarts possibles** : mouvement et base × taux (AC-9) ; ne pas fusionner.
- **Montants** : `Decimal` exacts ; aucun arrondi ; une ligne en devise compte par ses `debit`/`credit` (CHF).
- **Date du jour** : la concordance n'en lit pas (le `provisional` vient du formulaire) ; garde
  `date_du_jour_garde.rs` inchangée.
- **Ne pas confondre** `TauxALaDate` (saisie, une date) et `TauxParDate` (83-1a, par catégorie et date).

### Choix propres à 83-3a (à reporter au registre par union)

- **C-3a-1** — Les écarts se rangent dans l'ordre de la lecture (date, numéro, `entry_id`, `line_order`), l'écart de
  mouvement d'une ligne avant son écart base × taux. Réversible : un tri.
- **C-3a-2** — Le nom du test réécrit change (`credit_note_vat_seen_by_concordance`) : l'ancien nom décrit le défaut.
  Le commentaire de tête cite l'ancien nom et l'issue, pour la recherche. Alternative : garder le nom (il affirmerait
  le contraire de ce que le test vérifie).
- **C-3a-3** — Les e2e de l'AC-12 posent par SQL direct les états que l'API refuse (rôle de compte changé après coup,
  code `DE` sur `2200`, ligne de rôle différé sur `2200`, ligne `tax` d'un code imposable avant l'inscription, ligne
  `CH` sur un compte différé) : ce sont les chemins réels d'un tel état (changement de rôle ou de réglage après coup,
  restauration, contre-passation) que l'API ne peut pas fabriquer d'un geste.
- **C-3a-4** (validation P1) — Le motif `outside_registration` de la fiche mère (C-3-8) prend ici la forme
  `reason = form_warning`, `formWarning = VAT_FORM_LINE_OUTSIDE_REGISTRATION` : le formulaire (83-1a AC-13) nomme
  déjà la ligne par cet avertissement, et un motif propre en serait une seconde écriture. Seul un avertissement
  **bloquant** fait un motif. Réversible : un motif de plus à la liste fermée.
- **C-3a-5** (validation P1) — La concordance lit les taux de **tout** code `CH` à catégorie de ses groupes (achats et
  corrections compris), par la lecture datée de 83-1b élargie (paramètre de genres, ou lecture sœur sur le même
  lecteur mémoïsé) : sans eux, `avertissements_du_groupe` ne contrôle jamais un groupe d'achat. Le formulaire garde
  sa lecture (aucun chiffre ne change). Alternative : laisser 83-4a élargir (elle se développe après 83-3a : l'AC-6
  de 83-3a ne pourrait pas être vert). Réversible. *(Annoté en validation P2 : cet élargissement est **fait par
  83-1b** (D-1b-4, validation P4 de 83-1a et 83-1b, son AC-6 : tous genres, avec son test `kesh-db`) ; 83-3a ne le
  réécrit pas — ce serait une seconde lecture du même taux — et consomme le `TauxParDate` de l'entrée ; le choix ne
  reste que comme l'exigence « tous genres » que 83-3a pose à 83-1b, vérifiée à l'étape 0.)*
- **C-3a-6** (validation P1) — Les lectures de la concordance (formulaire et son entrée, taux, grand livre, comptes
  désignés) se font dans **une** transaction de lecture, refermée par `rollback` (patron `services/ecritures.rs:258`,
  *remplacé en validation P2 par `ReadSnapshot`, C-3a-7*) ;
  si `formulaire_tva_et_entree` de 83-1b ne prend pas de connexion, son corps s'extrait sur une connexion fournie,
  sans changement de comportement. Alternative : deux lectures, et un « invariant rompu » qui deviendrait un écart
  (masquerait les vrais bugs structurels : écartée). Réversible.
- **C-3a-7** (validation P2) — L'instantané de la concordance est un **`kesh_db::snapshot::ReadSnapshot`** (Story 28-3 :
  `REPEATABLE READ` posé pour la transaction, vue prise à l'ouverture, lecture seule), non un `lecture.pool().begin()`
  nu. Motif : « plusieurs lectures, un seul instant » a son outil au dépôt, dont le doc-comment dit pourquoi un `begin`
  ordinaire ne suffit pas sous `READ COMMITTED` ; un invariant rompu (`500`) ne doit pas dépendre du niveau
  d'isolation de la session. Alternative : le patron de `ecritures.rs:258` (suffisant sous le défaut `REPEATABLE
  READ` du serveur ; écartée : la dépendance au défaut n'est écrite nulle part). Sans effet sur le contrat. Réversible.
- **C-3a-8** (validation P2) — `ledger.accounts` : une entrée par (côté, compte de rôle) ayant au moins une ligne lue
  par la clause (i), sommes `debit` et `credit` ; jamais un compte lu par la seule clause (ii) ; ordre côté, numéro,
  `accountId` (AC-9). Motif : 83-3b en fait la ligne « comptes lus » et le contrat n'était dit nulle part. Alternative :
  lister tous les comptes de rôle, mouvement nul compris (écartée : bruit d'écran). Réversible.
- **C-3a-9** (validation P2) — Le mouvement des comptes de TVA se lit sur la **période calendaire** entière, jours non
  inscrits compris (C-3-8 de la mère) : une ligne sans code d'avant l'inscription est un `UNCODED_LINE_ON_VAT_ACCOUNT`,
  une ligne `tax` codée de ce jour une `CODED_LINE_NOT_COUNTED` (`form_warning`, C-3a-4). Alternative : borner le
  membre grand livre aux bornes assujetties (écartée : deux définitions de la période pour une seule route, et un
  mouvement réel qu'on ne verrait plus). Test : une ligne sans code sur `2200` d'avant l'inscription (AC-12). Réversible.
- **C-3a-10** (validation P3) — Dans `tests/services_motif.rs`, la concordance, sans export, entre dans `SERVICES`
  avec un `usage_export` devenu `Option<Usg>` (`None` pour elle) : les boucles d'export la sautent, et chaque `match`
  lui donne un bras explicite (aucun `_`) ; cas (c-val) sans objet, (c-lec) par un numéro de période absent (champ neuf de `Params`). Le nombre d'éléments de `SERVICES` dépend du choix de
  83-1b (AC-10). Motif : les
  bras `_` lui prêtaient un export PDF et un exercice, et les boucles d'export auraient joué un usage qu'elle n'a pas.
  Alternative : une table et des boucles à part pour les services de TVA-3 (écartée si 83-1b a étendu `SERVICES` :
  deux jeux de boucles pour un même contrat ; à suivre si 83-1b l'a choisie). Sans effet sur le produit. Réversible.

### Splitting préventif

Modules : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-report` (retrait de la seule fonction `credit_note_excludes_vat_from_report`
de ses tests, T0) et `docs/` — **cinq**, au seuil de la règle (« plus de cinq » : non dépassé). Aucun paquet npm.

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `kesh-core` (`vat_concordance_tests.rs`, déclaré `#[cfg(test)] mod` de `vat_concordance.rs`, patron C-1a-8 ; générateur : `vat_form_generateur.rs` de 83-1a) | `concorder` appelle `effet_sur_les_totaux` (les effets par chiffre sont testés par 83-1a, pas ici : un cas par côté suffit) ; chaque genre et chaque motif ; algorithme de l'AC-4 ; ordre de décision ; listes fermées ↔ JSON ; base × taux (une base deux TVA, deux bases une TVA, scission 60 %, acquisition, contre-passation, TVA oubliée) ; statut ×3 ; `ledger.accounts` ; comptes désignés ; invariant rompu (quatre variantes et le cas (4)) ; garde des nombres 100 à 999 ; **propriétés** (a), (a bis), (b) à (d) |
| `kesh-db/tests/vat_concordance_repository.rs` | AC-8 (douze cas) ; comptes désignés et rôles (actif, archivé, aucun) — aucun test de taux : celui de 83-1b |
| `kesh-api/tests/vat_concordance_e2e.rs` | AC-11 (assertions 1 et 2 ; variante codée en test distinct, horloge fixe ; sondes consignées) ; AC-12 (chaque genre et chaque motif, `DE`, écriture mixte, #1605, invariant partout) ; AC-10 (chaque refus hérité, chaque `reason` comprise, sans trace ; trace session et clé d'API, Consultation) ; AC-7 (comptes désignés) ; jours non inscrits (C-3a-9) ; limite de la part déductible du jour (Q-3-2) ; `ledger.accounts` et invariant partout ; gardes de source, par `source_assainie` (documents, noms de codes, un seul `ReadSnapshot`) |
| `kesh-api/tests/services_motif.rs` | une ligne de `TABLE_DES_TRACES` (concordance, affichage), effectifs recomptés à `grep -cE '^        num: [0-9]+,'` ; variante `Svc` (bras explicites, aucun `_`), ses `match`, demande par année et période, livres à année réglée ; boucles d'export sans la concordance (`usage_export` → `None`), c-val sans objet, c-lec par période inexistante (AC-10) |

## Dépendances

| Story | Ce que la fiche en attend exactement (à recontrôler à la validation et à l'étape 0) | État |
|---|---|---|
| **83-1a** (`83-1a-formulaire-effectif-calcul-pur.md`, fille de 83-1, `split`) | `kesh-core/src/accounting/vat_form.rs` (son AC-14) : `FormulaireTva` avec `totals.taxDue`, `totals.inputTax`, `lines[*]` (`lineId`, `contributions: [{ box, rate, part, amount }]`), `warnings[*]` (`code`, `lineId?`, `blocking`), `period` (bornes calendaires, `provisional`) ; `Contribution`, `PartContribution` ; `EntreeFormulaire` (`reglage`, `periode`, `inscriptions`, `lignes`, `codes: HashMap<i64, CodeDuFormulaire>` dont se tire un `CodeLu`, `taux: TauxParDate` par (catégorie, date), `aujourd_hui`) ; `calculer_formulaire` pure ; **`effet_sur_les_totaux`** (son AC-10) ; constantes `CHIFFRE_*` (son AC-8) ; `CodeAvertissementFormulaire::ALL` et `est_bloquant` (son AC-9) ; son AC-9 (toute ligne `tax` `CH` d'un jour inscrit a une contribution ou un avertissement bloquant) et son AC-13 (jour non inscrit → `VAT_FORM_LINE_OUTSIDE_REGISTRATION`) ; son AC-12 (Σ contributions = chiffre) ; `est_cote_impot_prealable` publique ; le générateur de propriétés `vat_form_generateur.rs` (public sous `cfg(any(test, feature = "test-support"))`, ses briques extensibles, C-1a-9) | drafted, en validation |
| **83-1b** (`83-1b-formulaire-effectif-lecture-routes.md`) | `kesh-api` : `services/formulaire_tva.rs` avec **`formulaire_tva_et_entree(acces, lecture, year, period) -> Result<(EntreeFormulaire, FormulaireTva), AppError>`** et son enveloppe `formulaire_tva` (son AC-6, livrés : 83-3a ne les recrée pas ; elle n'en extrait que le corps sur une connexion fournie s'il n'y est pas, AC-10, C-3a-6) ; `formulaire_tva_rapport` dans `services/rapports.rs` (patron du service tracé) ; `EXIGENCES_FORMULAIRE_TVA` ; la variante de `DetailsTrace` qui **porte son `report_type`** (`vat-form` ; 83-3a y met `vat-concordance`) ; `routes/vat_periods.rs` et le montage des routes `vat-periods` ; les refus `VAT_FORM_UNAVAILABLE` (quatre `reason`) et `VAT_PERIOD_NOT_FOUND` ; `kesh-db` : `repositories/vat_form.rs` (`taux_des_lignes`, lecture des taux de **tout** genre à catégorie, 83-1b AC-6 et D-1b-4 : 83-3a la consomme sans la réécrire, AC-6, C-3a-5) et `find_for_category_at_date_historique` (`vat_rates.rs`) ; la ligne `TABLE_DES_TRACES` du formulaire (`tests/services_motif.rs`) ; la ligne du tableau des routes lisibles de `docs/api-external.md` (son AC-8) ; la fixture e2e d'une année réglée et d'une inscription (`vat_form_e2e.rs`) | drafted, en validation |
| **83-6** (partie A, ex-83-2c) | retire `GET /api/v1/reports/vat`, son export, `kesh-report/src/vat_report.rs` et le reste de `tests/vat_report_reconciliation.rs` — **après** 83-3a (développée en dernier, C-0-8) ; 83-3a en retire seulement `credit_note_excludes_vat_from_report` (AC-11) ; aucune story de l'epic ne dessine la concordance hors de 83-3b (C-3-1) | drafted |
| **83-4a** | ajoutera motifs et part déductible aux 410/415/420 ; la concordance lit leurs contributions par `effet_sur_les_totaux` sans changement ; son AC-7 (scission juste : aucun écart) s'écrit dans `vat_concordance_e2e.rs` et suppose la lecture des taux de tout genre de 83-1b (D-1b-4), que 83-3a consomme (C-3a-5) ; la part déductible datée (Q-3-2) est son affaire | drafted |
| **83-3b** (`83-3b-concordance-corrections-ecran.md`, regroupée avec l'écran de 83-4, C-0-7) | lira `ConcordanceTva` telle que l'AC-9 la décrit (noms de champs et listes fermées = contrat) | drafted |
| 81-4b | `avertissements_du_groupe`, `tva_attendue`, rang 6, scission | done, fusionnée |
| 81-3, 81-1c | réglages, inscriptions, juridiction, rôles `Foreign*` | done, fusionnées |
| Epic 84 | ajoutera le genre « écriture de décompte d'une autre période » (C-3-5, Q-3-1) | à venir |
| Epic 87 | rapprochement des comptes différés (C-3-6) | à venir |

## Notes de version

- **Ajouté** — La concordance de la TVA : `GET /api/v1/vat-periods/{year}/{period}/concordance` compare l'impôt du
  formulaire au mouvement complet des comptes de TVA due et d'impôt préalable, et liste chaque ligne d'écriture qui
  explique la différence : TVA sans code sur un compte de TVA, TVA comptée hors d'un compte de TVA ou sur le compte de
  l'autre côté, ligne codée que le formulaire ne compte pas, TVA qui s'écarte de base × taux. La différence est
  toujours égale à la somme des écarts listés. Un avoir y est vu comme toute autre écriture (#392).
- **À savoir** — Tant que les factures et les avoirs ne sont pas codés (documents codés : à venir), leur TVA apparaît
  à la concordance comme « TVA sans code sur un compte de TVA » : elle n'entre pas au formulaire avant d'être
  recodée. La TVA reportée par l'écriture d'ouverture y figure aussi (Q-3-3). La part déductible d'un code d'achat est
  celle du code **aujourd'hui** : la changer après coup fait apparaître des écarts base × taux sur les périodes
  passées, sans changer aucun chiffre du formulaire.
- **À savoir — limites acceptées** (décisions du décideur TVA du 2026-12-06) : jusqu'aux documents codés (Epic 85),
  la concordance montre des écarts « sans code » qui ne sont pas des erreurs — la TVA des factures et des avoirs, que
  leur validation écrit sans code, et la TVA reportée par l'écriture d'ouverture ; ils disparaissent quand ces
  écritures sont codées.

## Questions produit (registre, numéros de la mère inchangés)

Suivies ici (fiche mère `83-3-concordance.md`) : **Q-3-1** (écriture de décompte de la même période : rien à faire
avant l'Epic 84), **Q-3-2** (part déductible du code aujourd'hui : fixée par un test, dite à `api-external.md` et aux
notes de version ; sa datation est 83-4a, Q-4-6), **Q-3-3** (écriture d'ouverture : listée comme tout mouvement sans
code ; le même genre `UNCODED_LINE_ON_VAT_ACCOUNT`, sans cas à part), **Q-3-4** (factures et avoirs non codés : l'avoir
du test de l'AC-11 en est l'exemple, l'« À savoir » ci-dessus le dit ; la phrase d'écran est 83-3b). **Q-3-3 et Q-3-4
sont tranchées par le décideur TVA le 2026-12-06** : ces écarts de concordance (écriture d'ouverture, TVA non codée des
factures et avoirs) sont des limites acceptées jusqu'à l'Epic 85, écrites aux notes de version ; rien ne change au
calcul.

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (modèle A), skill `bmad-dev-story`, mode non interactif, 2026-12-07.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-83/e833a/` : `core-rouge.log` (tests de `kesh-core` rouges sur un
`concorder` neutralisé), `core-vert.log`, `clippy.log`, `cible.log`, `sonde1.log`, `sonde2.log`, `final.log`,
`final/front-*.log`.

### Étape 0 — lignes relues au code (tête `e01e7419b`, branche partie de `b98f13f9b`)

- `effet_sur_les_totaux` existe sous ce nom, publique (`kesh-core/src/accounting/vat_form.rs:542`) et
  `calculer_formulaire` s'en sert (`vat_form.rs:1042`, `let (du, prealable) = effet_sur_les_totaux(c);`) : aucune
  extraction à faire.
- `taux_des_lignes` lit **tous** les genres (`kesh-db/src/repositories/vat_form.rs`, la boucle ne filtre que sur
  `c.lu.rate_category`, doc-comment « de tout genre (codes d'achat et de correction compris) ») : aucune seconde
  lecture de taux ici.
- `formulaire_tva_et_entree_sur(conn, acces, aujourd_hui, year, period)` existe (`kesh-api/src/services/
  formulaire_tva.rs`, livrée par 83-1b) : 83-3a l'appelle telle quelle, sans extraction.
- `DetailsTrace::PeriodeTva { report_type, year, period, period_start, period_end }` porte son `report_type`
  (`services/rapports.rs:463`) ; 83-3a y met `vat-concordance`.
- `services_motif.rs` : 83-1b avait porté `SERVICES` à dix éléments avec `Svc::FormulaireTva`, `usage_export` déjà en
  `Option<Usg>`, `Params::periode_inexistante` déjà posé, `ac10_vi` à 17 : 83-3a n'ajoute que la concordance (onze
  éléments, `ac10_vi` 18).
- Générateur : `vat_form_generateur.rs`, public sous `cfg(any(test, feature = "test-support"))` ; réemployé sans copie
  ni modification (`tirer_entree`, `Lcg`, `catalogue_de_codes`, `ligne_de_fixture`, `tirer_montant`…).
- `grep -rn credit_note_excludes_vat_from_report crates/` : une seule occurrence, `kesh-report/tests/
  vat_report_reconciliation.rs:539` ; **la seule fonction** est retirée (commentaire à sa place), et l'import
  `credit_notes` qu'elle laissait inutilisé ; le reste du fichier et l'ancien rapport restent à 83-6.

### Reprises croisées appliquées (`reprises-croisees.md`)

- « `taux_des_lignes` déjà élargi par 83-1b ; générateur = `vat_form_generateur.rs` » : vérifié ci-dessus, consommé.
- « numéros des comptes désignés (option, 83-3b C-3b-5) » : non ajoutés ; `designatedAccountMismatches` ne porte que
  des identifiants (AC-7).
- « nommer la liste fermée des statuts » / « AC-7 : type fermé des statuts, constante `ALL`, forme JSON, à côté de
  `GenreEcartConcordance::ALL` » : `StatutConcordance` (`balanced`, `amount_deviations_only`, `discrepancies`) avec
  `ALL`, `as_str`, `FromStr`, `Serialize`, testée dans les deux sens.
- « 83-3a (de 83-4a, AC-7 reporté) : code d'achat à 50 %, base 1000 au taux normal, TVA non scindée → écart
  `TAX_AMOUNT_DEVIATION` dont `expected` est la part déductible ; la même écriture scindée → aucun écart » : écrit dans
  `vat_concordance_e2e.rs::la_part_deductible_du_jour` (`expected` 40.50, `found` 81).
- Décisions du décideur TVA, Q-3-3 et Q-3-4 (limites acceptées) : déjà aux notes de version de la fiche ; dites aussi
  à `api-external.md` ; aucun calcul changé.

### Completion Notes List

- **Calcul pur** (`kesh-core/src/accounting/vat_concordance.rs`) : `concorder` compare, ligne par ligne, le mouvement
  sur les comptes `VatPayable`/`VatRecoverable` à l'effet des contributions du formulaire par `effet_sur_les_totaux`
  (seule écriture du « quel chiffre va dans quel total ») ; listes fermées `GenreEcartConcordance` (5),
  `MotifNonCompte` (4), `StatutConcordance` (3), `CoteTva` (2), écrites par une macro unique ; base × taux par
  `avertissements_du_groupe` rendue publique (`vat_lines.rs`, une seule comparaison dans le dépôt) ;
  `ledger.accounts` ; comptes désignés ; invariants rompus en `Err(InvariantConcordance)` (cinq variantes, C-3a-12),
  jamais de panique. Aucun nombre de 100 à 999 dans le fichier : la garde de 83-1a est généralisée en
  `litteraux_ecrits(fichiers, plage)` (`vat_form_tests.rs`, une fonction, `pub(crate)`), appelée par les deux gardes.
- **Lecture** (`kesh-db/src/repositories/vat_concordance.rs`) : une requête, deux clauses, rôles, juridiction et rôles
  de ligne liés depuis leurs constantes, `accounts.company_id` et `vat_codes.company_id` liés, aucun filtre `active`,
  aucune jointure à un document ; `comptes_designes_et_roles` (compte **actif** du rôle).
- **Service et route** : `services/concordance_tva.rs` (fichier neuf, C-3a-11) en **un** `ReadSnapshot` ;
  `rapports::concordance_tva_rapport` (affichage seul, `report.generated`, `vat-concordance`, bornes calendaires) ;
  `GET /api/v1/vat-periods/{year}/{period}/concordance` (`routes/vat_periods.rs`, montée à côté de `…/form`) ;
  aucun code d'erreur neuf, aucun outil MCP.
- **`services_motif.rs`** : `Svc::ConcordanceTva` avec un bras explicite dans chaque `match` (`requete`, `jouer`,
  `portee_exigee`, `dem_defaut`, `usage_export` → `None`, cas c-val `continue`, c-lec `periode_inexistante`), ligne 23
  de `TABLE_DES_TRACES` (effectifs recomptés : `grep -cE '^        num: [0-9]+,'` → 23 lignes, 22 couples),
  `SERVICES: [Svc; 11]`, phrases de dénombrement suivies (« onze services », « vingt-trois lignes »), `ac10_vi` 18,
  handler ajouté à `HANDLERS_MIGRES`.
- **Montage commun** : `tests/common/tva.rs` extrait de `vat_form_e2e.rs` (qui l'importe désormais) ; aucun helper
  recopié (C-3a-15).
- **Sondes de mutation de l'AC-11** (jouées, **non commitées**, remises en état vérifiées par `git status`) :
  (1) `INNER JOIN invoices i ON i.journal_entry_id = l.entry_id AND i.status = 'validated'` ajouté à
  `lignes_de_concordance` → `credit_note_vat_seen_by_concordance` rouge à l'assertion 1 (`vat_concordance_e2e.rs:300`,
  `ledger.taxDue` du T3 : 0 au lieu de −81), 10 tests sur 15 rouges (`sonde1.log`) ; (2) la clause (i) neutralisée
  (`FALSE AND a.role IN (?, ?)`), le membre grand livre ne lisant plus que l'ensemble des lignes du formulaire →
  `credit_note_vat_seen_by_concordance` rouge dès la ligne non codée de la facture du T2 (`:271`, aucun écart au lieu
  d'un `UNCODED_LINE_ON_VAT_ACCOUNT`), 3 tests rouges (`sonde2.log`) — forme retenue de la seconde sonde : relire
  l'ensemble que lit le formulaire plutôt que l'objet `form.lines`, qui n'est pas accessible à la requête. Remise en
  état : ciblé vert (`cible.log`), puis gate complet.
- **Tests d'abord** : les tests de `kesh-core` ont été écrits avant le calcul et constatés rouges (25 sur 29) sur un
  `concorder` neutralisé (`core-rouge.log`), puis verts. Les tests `kesh-db` ont été écrits avant la lecture (ébauche
  rendant des listes vides) ; leur exécution rouge n'a pas été constatée, le run ayant été tué par un `timeout` posé
  sur l'attente du verrou partagé (écart, ci-dessous) ; la rougeur de la lecture est prouvée par les deux sondes.
- Aucun contrôle visible : aucune capture d'écran (aucun écran ; l'écran est 83-3b).

### Gates réellement exécutés

- `cargo fmt --all -- --check` : vert (au dernier commit de code).
- `lourd.sh 3a clippy cargo clippy --keep-going --workspace --all-targets -- -D warnings` : vert, 0 warning
  (après correction d'un `clone_on_copy` dans `vat_concordance_tests.rs`).
- `leger.sh` nextest `-p kesh-core` : 702 tests, 702 passés.
- `place.sh 1 nextest.sh 3a cible` (binaires `vat_concordance_repository`, `vat_concordance_e2e`, `vat_form_e2e`,
  `services_motif`, `vat_report_reconciliation`, `vat_form_repository`) : 93 tests, 93 passés.
- **Au dernier commit de code (`33065160b`)** : `place.sh 1 nextest.sh 3a final` (base remise à zéro, profil `ci`,
  serveur dev2) : **7992 tests, 7992 passés** (5 lents), 24 ignorés (`final.log`) ; `front.sh 3a final` : `check`
  0 erreur (31 avertissements préexistants, 5 fichiers), `lint-i18n-ownership` vert, `test:unit` **7418 tests, 417
  fichiers, tous passés**, `build` vert. E2E Playwright : sans objet (aucune spec touchée ni neuve, aucun écran).
- Compteurs : aucune migration (104 fichiers, squash et audit des migrations non touchés depuis `b98f13f9b`), aucune
  clé i18n (`sitesTotal` inchangé) ; `TABLE_DES_TRACES` recomptée (23 lignes), fichiers de `services/` recomptés (18).

### Écarts à la fiche

- La seconde sonde de l'AC-11 neutralise la clause (i) de la requête (relecture de l'ensemble du formulaire) au lieu
  de brancher le membre grand livre sur `form.lines` (même effet observable, voir ci-dessus).
- `InvariantConcordance` a une cinquième variante, `LigneInclassable` (C-3a-12).
- Rougeur des tests `kesh-db` non constatée séparément (voir Completion Notes).
- `vat_concordance_e2e.rs::une_ligne_comptee_sur_le_compte_de_l_autre_cote` pose l'écriture par SQL (C-3a-16).
- Une ligne de `mod.rs` de `kesh-core` (`pub mod vat_concordance;`) a été insérée par un court script au lieu de l'outil
  d'édition (contraire à la consigne ; contenu identique à ce que l'outil aurait écrit) ; tout le reste par l'outil
  d'édition et `cargo fmt`.
- Pas d'E2E Playwright : aucune spec touchée ni neuve (aucun écran), conformément à T6.

### Choix (registre, par union)

C-3a-11 à C-3a-16 (`epic-83-choix-autonomes.md`).

### Questions produit

Aucune nouvelle.

### File List

- `crates/kesh-core/src/accounting/mod.rs` (modifié)
- `crates/kesh-core/src/accounting/vat_concordance.rs` (neuf)
- `crates/kesh-core/src/accounting/vat_concordance_tests.rs` (neuf)
- `crates/kesh-core/src/accounting/vat_lines.rs` (modifié : `avertissements_du_groupe` publique)
- `crates/kesh-core/src/accounting/vat_form.rs` (modifié : module de tests `pub(crate)`)
- `crates/kesh-core/src/accounting/vat_form_tests.rs` (modifié : garde des numéros généralisée)
- `crates/kesh-db/src/repositories/mod.rs` (modifié)
- `crates/kesh-db/src/repositories/vat_concordance.rs` (neuf)
- `crates/kesh-db/tests/vat_concordance_repository.rs` (neuf)
- `crates/kesh-api/src/services/concordance_tva.rs` (neuf)
- `crates/kesh-api/src/services/mod.rs` (modifié)
- `crates/kesh-api/src/services/rapports.rs` (modifié)
- `crates/kesh-api/src/routes/vat_periods.rs` (modifié)
- `crates/kesh-api/src/lib.rs` (modifié)
- `crates/kesh-api/tests/common/mod.rs` (modifié)
- `crates/kesh-api/tests/common/tva.rs` (neuf)
- `crates/kesh-api/tests/vat_form_e2e.rs` (modifié : montage importé de `common::tva`)
- `crates/kesh-api/tests/vat_concordance_e2e.rs` (neuf)
- `crates/kesh-api/tests/services_motif.rs` (modifié)
- `crates/kesh-report/tests/vat_report_reconciliation.rs` (modifié : `credit_note_excludes_vat_from_report` retirée)
- `docs/api-external.md` (modifié)
- `_bmad-output/implementation-artifacts/epic-83-choix-autonomes.md` (C-3a-11 à C-3a-16)
- `_bmad-output/implementation-artifacts/83-3a-concordance-serveur.md` (cette fiche)

## Change Log

- 2026-12-06 — Fiche créée (`drafted`) : 14 AC, choix C-3a-1 à C-3a-3 (et C-3-1 à C-3-11 de la mère) ; quatre
  modules, pas de découpage supplémentaire.
- 2026-12-06 — **Validation P1** (passe complète, modèle A) : **0 CRITICAL, 1 HIGH, 6 MEDIUM, 12 LOW** avant
  remédiation, tous de la conception d'origine de la fiche ou de la dérive des fiches voisines (aucun recyclage :
  première passe). Rapport : `kesh-gate-logs/epic-tva/epic-83/83-3a-validate-p1.md`. Remédié dans la fiche :
  HIGH — taux des codes d'achat et de correction absents de l'entrée du formulaire (83-1b les restreint à `sale` et
  `acquisition`) : la part déductible ne se contrôlait jamais (AC-6 élargit la lecture, C-3a-5) ; MEDIUM — lectures
  du formulaire et du grand livre hors d'un même instantané (AC-10, une transaction, C-3a-6) ; dépendances sur la
  fiche 83-1 découpée et ses numéros d'AC (83-1a, 83-1b ; `effet_sur_les_totaux`, `formulaire_tva_et_entree` et le
  `report_type` sont livrés par elles) ; retrait de l'ancien rapport passé à 83-6, développée après (T0, AC-11, Dev
  Notes, Dépendances) ; lecture du grand livre ambiguë (« des mêmes écritures », « jamais lus » : clauses (i) et (ii),
  ligne `CH` sur un compte différé lue) ; AC-11 contradictoire (variante codée sur une autre société, horloge fixe
  pour `/reverse`) ; service tracé sans place ni ligne de `TABLE_DES_TRACES`. LOW — lignes citées (`:41`, `:90`),
  rôles de ligne liés et non littéraux, `lock_vat_role_accounts_in_tx`, refus hérités par `reason` (TDFN, taux
  forfaitaire, reçu) et sans trace, avertissement **bloquant** seul motif, chemin SQL de la ligne avant inscription,
  écriture mixte § 7, propriété (b) étendue, générateur partagé, motif `outside_registration` (C-3a-4), garde de
  source sans commentaires, « compte de TVA suisse » précisé. Choix nouveaux C-3a-4 à C-3a-6. Incohérences
  signalées hors de cette fiche (83-1b, 83-4a, 83-6, fiche mère) : au rapport. Statut laissé `drafted`.
- 2026-12-06 — **Validation P2** (passe complète, modèle B ; code relu à la tête `96052ba54`, aucun changement de
  `crates/` depuis la P1 hors ce qui est cité) : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 15 LOW** avant remédiation, tous
  remédiés. Trois des quatre MEDIUM viennent d'une remédiation de la P1 (recyclage : deux rendues périmées par les
  fiches sœurs 83-1a et 83-1b après leur validation P4, une incomplète), un de la conception d'origine. MEDIUM :
  (1) la lecture élargie des taux (C-3a-5, remédiation du HIGH de la P1) était **déjà faite par 83-1b** (D-1b-4, son
  AC-6, avec son test `kesh-db`) : AC-6, T2, tests prescrits, Dépendances et Pièges la faisaient encore écrire par
  83-3a, soit une seconde lecture du même taux — 83-3a consomme le `TauxParDate` de l'entrée et vérifie « tous genres »
  à l'étape 0 ; (2) la ligne de `TABLE_DES_TRACES` (remédiation du MEDIUM 6 de la P1) cachait le travail réel de
  `services_motif.rs` — variante `Svc`, `match` de `requete`, `jouer`, `portee_exigee`, `dem_defaut`, `usage_export`,
  huit boucles sur `SERVICES`, symboles aux bornes calendaires, livres de `poser_livres` sans année réglée (la route
  rend alors `409` et la table, qui exige `200`, rougit) — AC-10, T3 ; (3) `ledger.accounts`, lu par 83-3b, n'avait ni
  définition ni test — AC-9, AC-13 (a bis), C-3a-8 ; (4) le générateur de propriétés était cité comme un module privé
  `pub(crate)` de `vat_form_tests.rs`, alors que 83-1a le livre dans `vat_form_generateur.rs` sous la feature
  `test-support` (C-1a-9) — AC-13, Dépendances, règle de reprise des lignes du tirage au grand livre. LOW : instantané
  par `ReadSnapshot` (Story 28-3) et non un `begin` nu (C-3a-7) ; gardes de source par `source_assainie` (commentaires
  retirés, blocs `#[cfg(test)]` masqués par appariement d'accolades), non par une troncature au premier
  `#[cfg(test)]` ; commande de recompte `grep -c 'num:'` fausse (21 pour 19) ; invariant rompu étendu (ligne `CH` du
  grand livre absente de `form.lines`, code absent de `codes`) et variantes d'`InvariantConcordance` ; « comptée en
  impôt » et « côté » définis, algorithme de classement par ligne, cas (4) testé par un formulaire construit à la main ;
  limite de la part déductible du jour (Q-3-2) fixée par un test, dite à `api-external.md` et aux notes de version ;
  cas « TVA oubliée » testé ; garde mécanique des nombres de 100 à 999 et tests dans `vat_concordance_tests.rs` ;
  `accounts.company_id` lié et ligne sans code sur `VatRecoverable` ; lecture sur la période calendaire, jours non
  inscrits compris (C-3a-9, test) ; recompte des modules (cinq, `kesh-report` compris, au seuil) ; horloge arrêtée par
  `common::horloge::avec_horloge` ; montage e2e mis en commun ; section « Questions produit » (Q-3-1 à Q-3-4), aucun
  outil MCP, manuel renvoyé à 83-3b et 83-6 ; citation `journal_entries.rs:3937`. Valeurs grepées après patch :
  `élargi`, `C-3a-5`, `transaction de lecture`, `pool().begin`, `vat_form_tests`, `grep -c 'num:'`, `deux cas`.
  Choix nouveaux C-3a-7 à C-3a-9 (à reporter au registre par l'orchestrateur) ; C-3a-5 et C-3a-6 annotés, non
  réécrits. Incohérences hors de cette fiche (83-1b : tâche et AC-7 muets sur l'infrastructure de `services_motif.rs` ;
  83-4a : T4 et AC-3 disent encore que `taux_des_lignes` ne lit que `sale` et `acquisition`) : au rapport
  `83-3a-validate-p2.md`. Signal de recyclage : trois MEDIUM sur quatre viennent de remédiations de la P1, mais ce sont
  des dérives de fiches sœurs, non le retour d'un même défaut ; pas de découpage (cinq modules, au seuil). Statut laissé
  `drafted` : des MEDIUM ont été rendus, une passe de plus est nécessaire.
- 2026-12-06 — **Validation P3 (ciblée sur la P2)** (passe ciblée, modèle A ; une seule lentille : les remédiations
  du commit `b9d4236bf`, relues au code de la tête et contre 83-1a et 83-1b `ready-for-dev`) : **0 CRITICAL, 0 HIGH,
  1 MEDIUM, 3 LOW** avant remédiation, tous remédiés. Remédiations de la P2 justes : taux consommés depuis
  `TauxParDate` (83-1b AC-6 « de tout genre », D-1b-4) ; `ReadSnapshot` (`snapshot.rs`, `begin(&MySqlPool)`,
  `conn()`, `finish()`) ; `ledger.accounts` (cohérent avec 83-3b AC-3) ; générateur `vat_form_generateur.rs` (83-1a
  C-1a-9) ; gardes par `source_assainie` (`audit_acteur_garde.rs:124`) ; algorithme de classement (cas (4) bien
  inatteignable ; `form.lines` liste toute ligne `CH` base/tax, 83-1a AC-12, d'où l'invariant de l'AC-2 tenable) ;
  C-3a-9 ; recompte `grep -cE` (19). MEDIUM : la liste du travail dans `services_motif.rs` (remédiation du M2 de la
  P2) faisait passer la concordance par `usage_export`, alors que l'AC-10 dit qu'elle n'a pas d'export : les bras `_`
  de `usage_export` (`:921-926`) et des cas (c) (`:1334`, `:1359`) lui prêtaient un export PDF et un exercice, et
  quatre boucles d'export (AC8 (d), AC8 (e), AC9 (a), AC9 (c)) l'auraient jouée — recyclage incomplet de la P2 ;
  AC-10, T3, tests prescrits, C-3a-10. LOW : la garde « un seul instantané » couvre le corps extrait
  `formulaire_tva_et_entree_sur` ; règle de reprise des lignes du tirage énoncée par le prédicat de l'AC-1 (le
  générateur de 83-1a peut tirer des lignes `DE` et différées, que sa fonction pure tolère) ; `designatedAccountMismatches`
  sans numéros, résolus à l'écran (83-3b C-3b-5, reprise croisée). Valeurs grepées : `usage_export`, `export`,
  `vat_form_tests`, `élarg`, `pool().begin`, `num:'` — seules restent les entrées historiques et les annotations. À
  signaler à 83-1b : mêmes bras `_` des cas (c) pour le formulaire, lu lui aussi par année et période. Rapport :
  `kesh-gate-logs/epic-tva/epic-83/83-3a-validate-p3.md`. Statut laissé `drafted` : un MEDIUM a été rendu (sa
  remédiation ne touche que la fiche ; une passe de plus est nécessaire).
- 2026-12-06 — **Validation P4 (ciblée sur la P3)** (passe ciblée, modèle A ; une seule lentille : les remédiations du
  commit `b831f2ef4`, relues au code de la tête, `services_motif.rs` lu en entier, et contre 83-1a et 83-1b
  `ready-for-dev`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW** avant remédiation, tous remédiés. Remédiations de la P3
  justes au code : `usage_export` (`:921-926`), ses quatre appelants (`:1474`, `:1534`, `:1641`, `:1886`), les huit
  boucles sur `SERVICES`, les deux `_` des cas (c) (`:1334`, `:1359`), `panic!` de `requete` (`:732`, `:753`), `jouer`
  sans `_` (un bras par service), garde « un seul instantané » (`ReadSnapshot`, `kesh-db/src/snapshot.rs`, lisible sur un
  pool en lecture seule), règle de reprise des lignes du tirage (conforme aux clauses (i) et (ii) de l'AC-1 ; le
  générateur de 83-1a tire bien des lignes `DE` et différées, son AC-6), c-val sans objet (83-1b AC-2 : le `400` est au
  handler, la période se juge après `year_not_set`), identifiants seuls des comptes désignés (83-3b C-3b-5). LOW : (1)
  « `SERVICES` porté à dix éléments » contredisait la règle voisine « 83-3a le pose pour les deux services » (83-1b AC-7
  ajoute `Svc::FormulaireTva` mais ne touche pas `SERVICES`) : neuf, dix ou onze selon le choix, nombre à recompter,
  phrases de dénombrement du fichier à suivre ; (2) le cas c-lec disait « `T9` » sans dire où le numéro se porte (`cas_c`
  ne varie que `Params`) : champ neuf `periode_inexistante` sur le patron de `gl_inverse`, numéro `9` ; (3) l'énumération
  de ce que la ligne de table entraîne omettait la garde de comptage `ac10_vi` (`services.len() == 16`, `:2898-2899`) que
  tout fichier neuf de `services/` fait rougir. AC-10, T3, C-3a-10. Valeurs grepées : `dix`, `T9`, `période inexistante`,
  `neuf services` — seules restent les entrées historiques du Change Log. À signaler à 83-1b : son `services/
  formulaire_tva.rs` relève le même `ac10_vi` (16 à 17), et son AC-7 ne dit pas si `Svc::FormulaireTva` entre dans
  `SERVICES` ni quels bras explicites il y a. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-3a-validate-p4.md`. Aucun
  finding au-dessus de LOW : validation terminée, statut `ready-for-dev`.
- 2026-12-06 — **Décisions du décideur TVA (2026-12-06)** appliquées : **Q-3-3 et Q-3-4 tranchées** — les écarts de
  concordance de l'écriture d'ouverture et de la TVA non codée des factures et avoirs sont des limites acceptées jusqu'à
  l'Epic 85 ; notes de version (« À savoir — limites acceptées ») et section des questions produit complétées. Aucun AC
  changé, aucun calcul changé. Statut inchangé.
- 2026-12-07 — **Développement** (`bmad-dev-story`, non interactif). Étape 0 : lignes relues et citées au Dev Agent
  Record (`effet_sur_les_totaux` `vat_form.rs:542`, employée `:1042` ; `taux_des_lignes` sans filtre de genre ;
  `formulaire_tva_et_entree_sur` livrée par 83-1b ; `DetailsTrace::PeriodeTva` porte son `report_type`
  `rapports.rs:463` ; `SERVICES` à dix et `usage_export` en `Option` déjà posés par 83-1b ;
  `credit_note_excludes_vat_from_report` à `vat_report_reconciliation.rs:539`, seule fonction retirée avec l'import
  qu'elle laissait inutilisé). Calcul pur, lecture, service en un `ReadSnapshot`, service tracé, route,
  `services_motif.rs` (onzième service sans export), montage e2e mis en commun, tests (purs, propriétés, dépôt, e2e,
  gardes de source), `api-external.md`. Sondes de mutation de l'AC-11 jouées (rouges), non commitées. Choix C-3a-11 à
  C-3a-16. Gates au dernier commit de code : nextest complète 7992/7992, front vert (Vitest 7418). Statut `review`.

- **Revue de code P1** (2026-12-07, passe complète, modèle B) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW — boucle de
  revue terminée sur sa première passe. Lot des LOW par l'orchestrateur : LOW-2 (commentaire de `services_motif.rs` :
  onze émetteurs, la concordance a son propre handler) corrigé ; LOW-1 (500 `LigneInclassable` sur une donnée
  corrompue d'une autre société) proposé en issue P3 ; LOW-3 (test pur vrai d'avance, cas `VatRecoverableDeferred`)
  renvoyé au solde 83-6 ; LOW-4 sans objet (écarts déjà déclarés). Gates : nextest complète 7992/7992 et front.sh
  vert à `33065160b` (dernier commit de code ; le lot ne touche qu'un commentaire de test). Statut : done.
