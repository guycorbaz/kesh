# Story 85-1 : Avoir et solde — la TVA revient sur le compte de la vente

Status: done

Epic 85 « Les documents codés » (TVA-5, story 5.1 de la conception). Issues : **closes #525**, **closes #1198** (P2,
conformité légale ; sorties de la story 53-2 vers les epics TVA, décision du mainteneur du 2026-12-04). Aucune
migration. Indépendante des autres stories de l'epic : elle vaut pour les factures non codées (toutes celles
d'aujourd'hui) comme pour les factures codées (après 85-4a).

## Story

En tant que **comptable**,
je veux que **l'avoir et le solde d'une facture (escompte, perte sur débiteur) corrigent la TVA sur le compte de TVA
due que la facture a crédité**,
afin que **le compte de TVA de la vente revienne à zéro et que le décompte et la concordance tombent juste, même si
le réglage *TVA due* a changé entre la facture et la correction**.

## Contexte

- L'avoir (`credit_notes::create_credit_note`, `crates/kesh-db/src/repositories/credit_notes.rs:396`) contre-passe la
  facture entière. Il relit déjà la **créance** et l'**arrondi** sur l'écriture de vente
  (`invoice_settlements::sale_receivable_account`, `invoice_settlements.rs:723` ;
  `sale_rounding_account`, `:768` ; Story 15-6a, #473, #523), mais la **TVA due** vient des réglages du moment :
  doc-comment `credit_notes.rs:360` (« la TVA due (#525, angle mort tracé) viennent encore des réglages du
  moment ») et `:516` ; `vat_payable_to_lock = settings.default_vat_payable_account_id` (`:587-591`) ; générateur
  `generate_credit_note_journal_lines` (`:274`, paramètre `vat_payable_account_id`, refus `ConfigurationRequired`
  `:330-332`) appelé en `:763-767`.
- Le solde du reste (`invoice_settlements_write::write_off_invoice`, `invoice_settlements_write.rs:618`) corrige la TVA
  d'un escompte ou d'une perte « sur le compte de TVA due **courant** » (doc-comment `:591`), lu par
  `company_invoice_settings::vat_payable_account_for_write` (`invoice_settlements_write.rs:784`, seul appelant ; définition
  `company_invoice_settings.rs:899`) — c'est #1198.
- Conséquence : si le réglage *TVA due* change entre la facture et la correction, l'ancien compte garde le crédit de
  la vente et le nouveau reçoit un débit sans vis-à-vis. Depuis l'Epic 83, le décompte se lit au grand livre par
  lignes codées : une telle écriture fausse la concordance (`conception § 3.2`). La concordance (`vat_concordance.rs:190`)
  et le rapport (`kesh-report/src/vat_report.rs:186`, limite DC5 L-1 `:262`) lisent eux-mêmes le compte désigné ou le
  rôle d'aujourd'hui : cette story fait revenir à zéro **le compte de la vente** ; ce que ces deux lecteurs disent
  d'une reconfiguration reste de l'Epic 83 (« À reprendre ailleurs » du rapport de validation).
- **La forme exacte de l'écriture de vente actuelle** (`invoices::generate_invoice_journal_lines`, `invoices.rs:1959`,
  puis `generate_invoice_journal_lines_rounded`, `:2077`), dans l'ordre de `jel.id` : (0) débit de la créance ;
  (1..M) crédits de produit, un par compte effectif au montant > 0, `account_id` croissant ; (2..K) crédits de TVA due,
  **un par taux dont la TVA agrégée est > 0**, **par taux croissant** (`BTreeMap`), tous sur le seul compte de TVA due
  du moment, les `vat_rate` à TVA nulle n'écrivant aucune ligne ; (dernière) l'arrondi à 5 centimes **si non nul**,
  au crédit s'il est positif, au débit s'il est négatif. Après 85-4a, les lignes de TVA porteront `vat_role = 'tax'`,
  leur code et leur groupe, **une par code** et non par taux.
- ⚠️ **Les lignes d'une écriture de vente sont gelées pour leurs comptes et leurs montants, non pour leurs attributs
  de TVA** : le geste « attributs de ligne » de l'Epic 82 (`line_attributes.rs:809`, recodage) pose en place
  `vat_code_id`, `vat_role`, `vat_group` sur une écriture de pièce (« une écriture de pièce se recode »,
  `line_attributes.rs`, pas 5 de l'en-tête). Une écriture de vente de la forme ci-dessus peut donc **porter** des
  attributs de TVA sans avoir été écrite codée : le lecteur ne doit pas prendre « une ligne `tax` existe » pour la
  preuve d'une forme par code.
- ⚠️ **Une écriture d'avoir ou de solde n'est pas une contre-passation au sens du contrôle de TVA** : `create_in_tx`
  passe `reverses_entry_id = None` (`journal_entries.rs:549`), si bien que `controle_tva_requis(…, false)` ouvre
  `controler_lignes` dès qu'une ligne porte `vat` (`journal_entries.rs:934-945`), et qu'un groupe qui ne contient que
  des lignes `tax` sans `base_amount` est refusé `TaxLineWithoutBase` (`kesh-core/src/accounting/vat_lines.rs:845`).
  Une ligne de TVA d'avoir ou de solde ne peut donc porter code et groupe **que si sa base est codée dans la même
  écriture** — c'est le travail de 85-5, non de cette story (C-1-7).

## Acceptance Criteria

### Le lecteur de la TVA de la vente (kesh-db)

1. **AC-1** — Une fonction `invoice_settlements::sale_vat_lines(conn, company_id, sale_entry_id, expected,
   rounding_amount)` (nom définitif au développement, à côté de `sale_receivable_account` et `sale_rounding_account`,
   mêmes conventions : portée par `je.company_id`, aucun verrou, lecture dans l'ordre de `jel.id`) rend les lignes de
   TVA de l'écriture de vente, chacune `SaleVatLine { account_id, amount, rate_percent: Option<Decimal>,
   vat_code_id: Option<i64>, vat_group: Option<i16>, vat_role: Option<VatLineRole> }` (`amount` = le crédit de la
   ligne ; `vat_role` = le rôle porté par la ligne en forme codée, `None` en forme positionnelle — C-1-10).
   - `expected` : la TVA attendue **par taux, montants strictement positifs seulement**, par la fonction partagée du
     C-1-8 (`BTreeMap<Decimal, Decimal>` : taux → TVA, itération croissante) ; **`rounding_amount`** : l'arrondi figé
     de la facture (`invoices.rounding_amount`). Sans lui, le lecteur ne saurait pas si la dernière ligne est
     l'arrondi — et lirait l'arrondi comme une ligne de TVA sur toute facture arrondie, c'est-à-dire presque toutes
     (arrondi à 5 centimes actif par défaut).
   - Facture sans TVA (`expected` vide) : liste vide, **aucune lecture**.
   - **Rôles lus : une liste, non un littéral** (C-1-10) : la forme codée se reconnaît aux lignes dont le rôle
     appartient à **une seule constante** du module (`SALE_VAT_LINE_ROLES: [VatLineRole; 1] = [VatLineRole::Tax]`,
     `VatLineRole` de `kesh-core/src/accounting/vat_lines.rs:46`), passée à la requête comme liste de valeurs
     (chacune liée par `as_str()` : MariaDB ne lie pas de tableau, la clause `IN (?, …)` se construit au
     développement), jamais écrite `'tax'` dans la requête ni dans un `if`. L'Epic 87 (87-1a) y ajoute `TaxDeferred` en
     une ligne ; le lecteur rend alors le rôle de chaque ligne (`vat_role`), sans autre changement ici.
   - **Forme codée** : si l'écriture porte des lignes dont le rôle est l'un des **rôles lus** (aujourd'hui `tax`)
     **dont la somme au crédit égale la somme de
     `expected`** (aucune au débit), ce sont ces lignes, telles quelles, avec `vat_code_id`, `vat_group` et
     `vat_role`, et `rate_percent = None` (une ligne par code : pas de taux à lire). La comparaison est une **somme**, non un taux par
     ligne : tant que 85-5 n'a pas ventilé par code, ce que la forme codée peut garantir, c'est le total.
   - **Forme positionnelle** (toute écriture non codée, et toute écriture dont les lignes de rôle lu ne passent pas le test
     précédent — recodage partiel) : soit `n` le nombre de lignes, `r = 1` si `rounding_amount ≠ 0` sinon `0`, `K` le
     nombre d'entrées de `expected` ; il faut `n ≥ 2 + K + r` (créance, au moins une ligne de produit, la TVA, l'arrondi
     éventuel) ; les `K` lignes qui précèdent l'arrondi éventuel (indices `n−r−K` à `n−r−1`) doivent avoir chacune
     `debit = 0` et `credit` égal au montant de l'entrée correspondante de `expected`, dans l'ordre des taux
     croissants ; elles reçoivent `rate_percent = Some(taux)` et `vat_role = None`, même une ligne qui porte un
     rôle en base (recodage partiel : ce rôle n'a pas servi à la lecture). Même doctrine que `sale_rounding_account` : un lecteur
     positionnel **recoupe** ce qu'il lit.
2. **AC-2** — Refus : si ni la forme codée ni la forme positionnelle ne se retrouvent (nombre de lignes, montants,
   sens), l'appelant rend **`409 SALE_VAT_NOT_FOUND`** (`DbError::SaleVatNotFound`, `details: { saleEntryId,
   expected: [{rate, amount}] }`), sans rien écrire — et non `DbError::Invariant` : une écriture de vente retouchée
   à la main est atteignable (import, données anciennes) et doit se dire à l'utilisateur. Clé i18n dans les quatre
   locales ; le message dit que la TVA de la facture ne se retrouve pas sur son écriture et propose de corriger par
   une écriture manuelle. Le code HTTP, le `error_code()` et le bras du mappeur sont écrits ensemble (T2).

### L'avoir

3. **AC-3** — `create_credit_note` contre-passe **chaque ligne** rendue par AC-1 **sur son compte et pour son
   montant** (un débit par ligne, dans l'ordre rendu), au lieu du compte des réglages :
   `generate_credit_note_journal_lines` (`credit_notes.rs:274`) prend `&[SaleVatLine]` à la place de
   `vat_payable_account_id: Option<i64>` ; son refus `ConfigurationRequired("default_vat_payable_account_id")`
   (`:330-332`) disparaît. Le crédit de créance reste `total_ht + total_vat` ; `total_vat` est la somme de `expected`,
   égale par AC-1 à la somme des lignes lues : l'écriture s'équilibre par construction. **Les lignes de TVA de l'avoir
   n'écrivent aucun attribut `vat`** (`vat: None`), même contre-passant une vente codée : voir C-1-7. Le codage de
   l'avoir (bases et TVA codées ensemble, code et groupe d'origine) est à 85-5, qui reprend les `vat_code_id` et
   `vat_group` du lecteur.
4. **AC-4** — L'avoir **n'exige plus** de réglage *TVA due* : un réglage vidé ou changé depuis la facture n'empêche
   pas d'émettre l'avoir (même doctrine que la créance, 15-6a). Dans l'ordre de l'étape (3 ter), le verrou partagé
   (`lock_designated_accounts_in_tx`, par identifiant croissant, un seul appel) porte sur les comptes des lignes lues
   (remplace `vat_payable_to_lock`) ; un de ces comptes **archivé** refuse comme aujourd'hui
   (`CreditNoteAccountsArchived`, même liste nommée, même code `ACCOUNT_ARCHIVED`). **Ordre dans la fonction** : la
   TVA attendue se calcule depuis les lignes **chiffrées** de `invoice_lines` (déjà lues en (2) ; même filtre
   `is_priced()` que `triplets`, `credit_notes.rs:582-586`) et la lecture de la vente se fait en (3 bis), à côté de la
   créance et de l'arrondi ; `triplets` se construit donc **avant** (3 ter) comme aujourd'hui, mais
   `expected` est établi dès (3 bis). Aucun verrou neuf, aucun rang changé : l'ordre des locks du doc-comment
   (`:366-379`) ne bouge que par la ligne « comptes de TVA lus sur la vente ». Un compte lu absent du résultat du verrou
   reste `DbError::Invariant` (`:610-616`, comme aujourd'hui).
   - **Point d'accroche de 87-1a (C-1-11, interface seulement)** : l'avoir dont le mode (convenu ou reçu) change entre
     la vente et l'avoir écrit la TVA sur un compte que 87-1a choisit (compte des réglages, compte différé) et appelle
     `DesignatedAccountsSnapshot::check_written` (`company_invoice_settings.rs:1314`) **sur le seul rôle `VatPayable`**
     (C-1a-15 de 87-1a). 85-1 **n'écrit pas** cette règle (ni lecture du réglage *TVA due*, ni `check_written`, ni
     bras de refus neuf) ; elle écrit la **jointure** pour que 87-1a n'ait ni signature ni ordre à changer :
     (i) `create_credit_note` tient, après (3 bis), **une seule liste** `Vec<SaleVatLine>` d'où se tirent à la fois les
     comptes du verrou de (3 ter) et les lignes que reçoit le générateur ; (ii) entre (3 bis) et (3 ter) rien ne
     verrouille ni n'écrit (le refus de configuration de 87-1a s'y rend « avant le verrou partagé ») ; (iii) le
     générateur écrit **le compte que porte chaque ligne reçue**, sans le relire ni le comparer à la vente ;
     (iv) la liste des comptes archivés nommés (`CreditNoteAccountsArchived`, `:619-633`) se bâtit sur l'ensemble des
     comptes du verrou issus de cette liste, non sur un identifiant de réglage.
5. **AC-5** — Doc-comments mis à jour, **tous** : `credit_notes.rs` en-tête de module (`:12-14`, **deux clauses** :
   `:12-13`, « produit de repli ou TVA due non configurés dans les réglages », où la TVA due sort des refus de
   configuration — il ne reste que le produit de repli, C-1-12 — ; et `:14`, « TVA due » parmi les comptes archivés,
   qui devient « TVA de la vente »), `:350-362` et `:510-517` (plus aucun « angle mort tracé » ; la liste des comptes relus sur la
   vente comprend la TVA) ; `company_invoice_settings.rs:1194-1204` (l'avoir « relit la TVA due dans les réglages
   (#525) », le solde « garde son refus `ConfigurationRequired` … son type est contrôlé comme ici (#1044) ») ;
   `invoice_settlements_write.rs:591-610` et le commentaire d'ordre `:736-749` ; `invoice_settlements.rs:830`
   (`GapAccountRole::VatPayable`, « `default_vat_payable_account_id` (solde du reste) ») ; `errors.rs:2062` (kesh-db :
   la variante `DesignatedAccountsWrongType` cite `vat_payable_account_for_write`) ; le doc-comment de
   `write_off_journal_lines` (`invoice_settlements.rs:380-381`, « toutes sur `vat_account_id` »). Contrôle, **en
   `-E`** (un `-F` prendrait `\|` à la lettre et ne rendrait jamais rien) :
   `grep -rnE "vat_payable_account_for_write|#525|angle mort tracé" crates/` ne rend plus, pour `#525` et « angle mort tracé », que des occurrences datées
   d'historique, et plus rien pour l'accesseur (ci-dessous) (au kickoff de la validation P2 : six sites pour l'accesseur, trois pour `#525`, tous à traiter).
   **Pour l'accesseur, aucune occurrence ne reste, même datée** : `grep -rnF "vat_payable_account_for_write" crates/`
   ne rend rien (les six sites, relevés au 2026-12-10, sont au § *Inventaire* : l'appel de production
   `invoice_settlements_write.rs:784` et la définition `company_invoice_settings.rs:899` se suppriment, les trois
   doc-comments `invoice_settlements_write.rs:609`, `company_invoice_settings.rs:1201`, `errors.rs:2062` se
   réécrivent, le doc-comment du test `invoice_write_off.rs:1498` meurt avec le module `tva_due_type`) ;
   l'Epic 87 (87-2a, 87-6) emploie `vat_account_for_transfer` à la place et attend ce zéro. **L'exception « sauf à mode
   changé »** que 87-1a (AC-7) ajoute après coup aux doc-comments de l'avoir s'écrit sans les mots `#525` ni « angle
   mort tracé » : la clause de `:12-13` que 85-1 vient de réécrire ne redevient vraie qu'à ce mode (la TVA due des
   réglages y est lue, type et imputabilité contrôlés), et 87-1a la complète, sans que 85-1 la prévoie.

### Le solde du reste

6. **AC-6** — `write_off_invoice` corrige la TVA d'un escompte ou d'une perte **sur les comptes de TVA de la vente**.
   Source : `expected` calculé comme à AC-1 depuis les lignes **chiffrées** de la facture (la requête `line_total,
   vat_rate … line_type = 'priced'` de l'étape (5) sert aux deux) et `invoices.rounding_amount` (déjà lu, étape (1)).
   - **Lecture seulement s'il y a une part** : la vente ne se lit (et ses comptes ne se verrouillent) **que si
     `write_off_vat_shares` rend au moins une part** — la condition exacte sous laquelle l'accesseur est lu
     aujourd'hui (`shares.is_empty()`, `invoice_settlements_write.rs:780`). Frais bancaires, reste d'arrondi, et
     escompte ou perte dont la part de TVA s'arrondit à zéro ne lisent pas la vente : une écriture de vente retouchée
     n'y fait pas refuser un solde qui ne corrige aucune TVA (C-1-9).
   - Chaque part de `write_off_vat_shares` va au compte de la ligne de TVA de la vente **de son taux**, retrouvée par
     **taux** (`rate_percent`), non par position : `write_off_vat_shares` rend ses parts par taux **décroissant**
     (`vat_breakdown_by_rate`, `.rev()`), la vente est écrite par taux **croissant**. Une part dont le taux n'a pas de
     ligne lue → `SALE_VAT_NOT_FOUND`.
   - **Vente codée** (lignes à `rate_percent = None`) : toutes les lignes de TVA de la vente doivent être sur **un
     seul compte** ; toutes les parts vont à ce compte. Plusieurs comptes → `SALE_VAT_NOT_FOUND` (cas qu'ouvre
     seulement une seconde juridiction ; la ventilation par code est à 85-5).
   - L'écriture du solde est écrite **comme aujourd'hui** : mêmes lignes, même ordre, mêmes montants ; seul le
     `account_id` de chaque ligne de TVA change. `write_off_journal_lines` (`invoice_settlements.rs:396`) prend le
     compte **par part** (`&[(VatRateShare, i64)]` ou équivalent) à la place du `vat_account_id: Option<i64>` unique ;
     ses sept appels de test (`invoice_write_off.rs:858`, `:869`, `:884`, `:896`, `:912`, `:916`, `:1217`)
     suivent. **Aucun attribut `vat`** sur ces lignes (C-1-7). Le réglage *TVA due* n'est plus lu par ce flux : **l'appel
     de production** `company_invoice_settings::vat_payable_account_for_write(&mut tx, company_id)` d'`invoice_settlements_write.rs:784`
     (dans le bloc `if shares.is_empty() { None } else { … }`, `:780`) est retiré avec la comparaison à la créance qui le
     suit ; l'accesseur n'a plus aucun appelant et **se supprime** (définition `company_invoice_settings.rs:899`) avec ses
     tests (T4, C-1-13).
7. **AC-7** — Gardes du flux, adaptées à la source :
   - **verrou et compte archivé** : les comptes de TVA de la vente se verrouillent **à la place** de l'ancien
     accesseur — après le compte d'arrondi (5 bis), avant l'exercice (6), même rang qu'aujourd'hui —, en partagé,
     par identifiant croissant, par `lock_designated_accounts_in_tx` (le patron de l'avoir : S contre S ne bloque
     pas, l'insertion reprend de toute façon un S de clé étrangère, et le verrou exclusif de l'ancien accesseur
     n'apportait rien à une contre-passation sans état à relire). Un de ces comptes **archivé**, ou absent du
     résultat du verrou, refuse `DbError::InactiveOrInvalidAccounts` (400 `INACTIVE_OR_INVALID_ACCOUNTS`) — le refus
     que `create_in_tx` rend déjà pour une créance archivée (`journal_entries.rs:371`) et que ce flux a déjà pour
     elle, non `ConfigurationRequired` (le remède « désignez un compte » n'aurait plus de sens) ;
   - **TVA due ≠ créance** : une ligne de TVA de la vente dont le compte est **la créance** n'est pas une ligne de
     TVA de la vente (écriture retouchée) : `SALE_VAT_NOT_FOUND` (C-1-4). `refuse_if_claim_account` avec
     `GapAccountRole::VatPayable` ne s'appelle plus dans ce flux (son remède dit « désignez un autre compte dans
     Administration → Facturation », faux ici) ; la variante, si plus aucun site de production ne la construit
     (`grep`), se retire avec ses bras de mappeur (`SettlementAccountRole::VatPayable`, `invoice_settlements.rs:866`,
     `kesh-api/src/errors.rs:3532`), sa clé serveur `error-settlement-vat-payable-account-is-receivable` des quatre
     locales (`messages.ftl:39` en fr-CH) et le test qui la construit (`invoice_settlements.rs:1408`), sinon se
     laisse ;
   - **type du compte (#1044)** : le contrôle de type de la TVA due (`DesignatedAccountsWrongType`) **ne s'applique
     plus** au solde : la doctrine de la contre-passation est « mêmes comptes que l'origine, seule l'inactivité
     bloque » (15-6a, 6 ter ; `ac10_credit_note_stays_possible_on_a_retyped_receivable_and_vat_payable` en est le
     précédent côté avoir). Écrire ce changement de contrat (⚠️, notes de version et `docs/api-external.md` :
     `write-off` ne rend plus `DESIGNATED_ACCOUNT_WRONG_TYPE` ni `CONFIGURATION_REQUIRED` pour la TVA due). Il
     **remplace** celui de la 36-9, publié au CHANGELOG (« Le solde du reste d'une facture refuse un compte de TVA due
     changé de type », refs #1044) et daté « depuis la v0.18.0 » à `docs/api-external.md` : l'entrée publiée
     n'est pas réécrite, la note de version dit qu'elle est levée.
8. **AC-8** — L'annulation d'un solde (`cancel_settlement_in_tx`) contre-passe l'écriture du solde elle-même :
   inchangée (elle relit déjà ses lignes) ; un test le confirme sur un solde écrit sur l'ancien compte, réglage
   changé entre-temps.

### Contrat, i18n, manuel

9. **AC-9** — `docs/api-external.md`, **tous** les sites (relevés au kickoff de la validation P2) :
   - solde, `:990` (« elle débite aussi la **TVA due au prorata des taux** de la facture » → « sur le compte de TVA
     que la vente a crédité ») ; tableau des refus du solde : `:999` (`CONFIGURATION_REQUIRED` pour une TVA due
     absente, archivée ou non imputable : la ligne perd la TVA due — un compte de TVA de la vente archivé rend
     `INACTIVE_OR_INVALID_ACCOUNTS`, un compte non imputable **passe**, aucun réglage n'est plus lu) ; `:1000` (refus
     de type, `DESIGNATED_ACCOUNT_WRONG_TYPE` : la ligne est levée, « depuis la release de l'Epic 85 », celle de la
     v0.18.0 restant comme historique) ; `:1001` (`SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` : `vat_payable` sort de
     `details.role` ; la TVA de la vente sur la créance rend `SALE_VAT_NOT_FOUND`) ; une ligne neuve
     `409 SALE_VAT_NOT_FOUND` (`details`) ;
   - avoir, `:1033` (« Le compte de TVA due, lui, reste celui des réglages » → il est celui que la vente a crédité) ;
     `:1038` (« compte de TVA due des réglages archivé » → « compte de TVA de la vente archivé ») ; `:1040` (la TVA due
     non désignée n'est plus exigée ; seul le produit par défaut reste) ; une ligne neuve `409 SALE_VAT_NOT_FOUND` ;
   - tableau des codes d'erreur : `:3055` (`write-off` sort du périmètre de `DESIGNATED_ACCOUNT_WRONG_TYPE`) et une
     entrée `SALE_VAT_NOT_FOUND`.
   Contrôle : `grep -nE "TVA due|vat_payable|vatPayable" docs/api-external.md` relu ligne à ligne autour de `:990-1045`.
10. **AC-10** — Manuel FR, `docs/manual/fr/chapitres/utilisateur/facturation.tex` (`.tex` seul, jamais de PDF) :
    la règle R374 (`:1074`, « Limite connue : la TVA se contre-passe sur le compte de TVA due désigné aujourd'hui »)
    est retirée ou remplacée par « la TVA se contre-passe sur le compte que la facture a crédité » ; la
    sous-section « Un avoir refusé pour un compte archivé » (`:1105-1130`) : le concept (`:1109`, « Pour la TVA, il
    prend le compte de TVA due désigné aujourd'hui »), la phrase du remède (`:1120`, « un administrateur peut plutôt
    désigner un autre compte actif… » : changer le réglage n'aide plus) et R388 (`:1128`, « celui désigné au jour de
    l'avoir ») ; la table des refus du solde (`:843-844`, R300 à R303 : la ligne du compte de TVA retypé disparaît ;
    dans celle des comptes qui sont la créance, la TVA due sort — la nature et l'arrondi y restent) ; un refus
    `SALE_VAT_NOT_FOUND` y est ajouté (« TVA de la vente introuvable »). **Hors de `facturation.tex`** (relevés à la
    validation P2) : `chapitres/utilisateur/plan-comptable.tex:288` (« compte de TVA due désigné dans les réglages ---
    celui du moment, non celui que la facture a crédité » → celui que la facture a crédité) et `:390` (« Deux
    exceptions » : l'avoir « relit la TVA due dans les réglages au moment de l'avoir » ; le solde « corrige la TVA sur
    le compte TVA due des réglages, en contrôle lui aussi le type (depuis la 0.18.0) ») ; manuel
    d'administration, `chapitres/administration/conformite-legale-suisse.tex:67` (le refus du solde pour une TVA due
    qui n'est plus un passif, « depuis la 0.18.0 ») et `:75` (TVA due égale à la créance ; refus de type du solde,
    `DESIGNATED_ACCOUNT_WRONG_TYPE`) ; `chapitres/administration/mise-a-jour-de-kesh.tex` : un paragraphe « Pour les
    intégrations » de la release de l'Epic 85 dit les changements de contrat (patron du paragraphe de la 0.18.0,
    `:286`, qui n'est pas réécrit). Les numéros R (`% R374`, `% R388`, `% R302 % R303`, `% R300 % R301`) sont ceux de l'inventaire
    `77-1a-inventaire-regles.md` : une règle retirée ou réécrite s'y note. `grep -rnE "désigné aujourd'hui|désigné au
    jour de l'avoir|TVA due.*a changé de type|celui du moment|n'est plus un passif fait refuser|TVA due dans les
    réglages au moment|TVA due} des réglages" docs/manual/fr/` ne rend plus rien (au kickoff de la validation P2 : sept
    lignes, `facturation.tex:844, 1074, 1109, 1128`, `plan-comptable.tex:288, 390`, `conformite-legale-suisse.tex:67`) ; `CHANGELOG.md` n'est pas réécrit
    (les entrées publiées gardent leur texte). *(Les chaînes « TVA due désigné au moment » et « #525 » que cherchait la
    première rédaction n'existent pas dans le manuel.)*
11. **AC-11** — i18n : la clé du refus (`SALE_VAT_NOT_FOUND`, clé FTL en kebab, par exemple
    `error-sale-vat-not-found`) est une clé **du serveur** (`crates/kesh-i18n/locales/*/
    messages.ftl`, comme `credit-note-account-archived`), dans les **quatre** locales, avec son repli français au
    mappeur ; l'écran n'en consomme que le `message` du refus, déjà affiché par le dialogue de l'avoir et celui du
    solde (`err.message`) : **aucun site neuf côté frontend, `sitesTotal` de `i18n-keys.test.ts` ne change pas**
    (à recompter malgré tout au développement). Les tests de parité des locales servent de garde.

## Tâches

- [x] T1 — Tests d'abord (AC-12) : rouges sur le code actuel.
- [x] T2 — Fonction partagée de la TVA attendue (C-1-8), `sale_vat_lines` et `SaleVatLine`, refus typé
      (`DbError::SaleVatNotFound`, `error_code()` exhaustif, bras du mappeur `kesh-api/src/errors.rs`, clés des
      quatre locales).
- [x] T3 — Avoir : lecture en (3 bis), verrou partagé, générateur, doc-comments (AC-5) ; la jointure de l'AC-4
      (liste unique `Vec<SaleVatLine>`, comptes du verrou et des archivés tirés d'elle).
- [x] T4 — Solde : lecture, comptes par part, verrou, gardes ; suppression de `vat_payable_account_for_write` et de
      ses tests ; réécriture des tests qui changent d'attente (§ *Tests qui changent d'attente*).
- [x] T5 — `docs/api-external.md`, manuels FR (utilisateur et administration, AC-10), inventaire des règles du
      manuel ; E2E Playwright `invoice-write-off.spec.ts` réécrit (§ *Tests qui changent d'attente*) ; captures
      d'écran (thème clair, base de démonstration) du refus `SALE_VAT_NOT_FOUND` dans le dialogue de l'avoir et dans
      celui du solde, jointes au Dev Agent Record. *(Annoté à la revue P1 : les captures ne sont pas produites —
      aucun contrôle visible neuf, voir le Dev Agent Record, § Écarts ; la case ne vaut que pour le reste de T5.)*

## Tests prescrits (AC-12)

Dans `crates/kesh-db` (`#[sqlx::test]`, squash) et `crates/kesh-api/tests/` (E2E HTTP) :

- `avoir_tva_sur_le_compte_de_la_vente_apres_changement_de_reglage` — facture validée (TVA due = A), réglage passé à
  B, avoir : la ligne de TVA de l'avoir est au débit de **A**, B n'est pas mouvementé ; solde de A nul.
- `avoir_sans_reglage_tva_due` — réglage vidé après la facture : l'avoir s'émet.
- `avoir_facture_deux_taux` — deux taux : deux lignes contre-passées, montants exacts.
- `avoir_facture_arrondie_positive_et_negative` — arrondi à 5 centimes positif (dernière ligne au crédit) puis négatif
  (au débit) : la TVA se lit sur les bonnes lignes, l'arrondi reste contre-passé sur son compte (garde de AC-1 : sans
  `rounding_amount`, ce test rougit).
- `avoir_un_taux_dont_la_tva_arrondit_a_zero` — deux taux, l'un dont la TVA agrégée est nulle (aucune ligne écrite) :
  `expected` ne porte que l'autre, la lecture passe.
- `avoir_facture_sans_tva` — aucune ligne de TVA lue ni écrite, aucun refus si l'écriture n'a pas de ligne de TVA.
- `avoir_ecriture_de_vente_retouchee_refuse` — ligne de TVA modifiée en base : `409 SALE_VAT_NOT_FOUND`,
  rien écrit (ni avoir, ni numéro, ni écriture).
- `avoir_compte_tva_archive_refuse` — compte A archivé : refus existant, nommé (`ACCOUNT_ARCHIVED`).
- `avoir_vente_recodee_en_partie` — des attributs `tax` posés par recodage sur une seule des deux lignes de TVA
  (somme ≠ `expected`) : lecture positionnelle, l'avoir passe.
- `avoir_vente_codee_sans_attribut` — fixture : écriture de vente avec lignes `tax` codées, **construite à la main**
  jusqu'à 85-4a : l'avoir s'émet, contre-passe chaque ligne `tax` sur son compte, **sans attribut `vat`** (aucun
  `TAX_LINE_WITHOUT_BASE`) ; `rate_percent = None`.
- `lecteur_rend_le_role_de_chaque_ligne` — forme codée : `vat_role = Some(Tax)` sur chaque ligne, lu sur la ligne ;
  forme positionnelle, recodage partiel compris (une ligne y porte `tax` sans que la lecture s'en serve) : `None`
  (garde de C-1-10 : le rôle se lit sur la ligne en forme codée, il n'est jamais supposé d'après la constante).
- `lecteur_roles_lus_par_une_seule_constante` — test de source : `invoice_settlements.rs` ne contient le littéral
  `'tax'` ni dans la requête de `sale_vat_lines` ni dans une comparaison (la requête reçoit `SALE_VAT_LINE_ROLES`) ;
  pendant : `sale_vat_lines` appelle une fonction interne qui prend les rôles en paramètre (la constante en est l'unique source) ; appelée avec `[Tax, TaxDeferred]` par le test, une vente à ligne `tax_deferred`
  construite à la main se lit en forme codée, `vat_role = Some(TaxDeferred)`.
- `generateur_avoir_ecrit_le_compte_de_chaque_ligne_recue` (unitaire, `credit_notes.rs`) — des `SaleVatLine` à comptes
  quelconques : l'écriture porte exactement ces comptes, dans l'ordre reçu (jointure de l'AC-4, iii).
- `avoir_verrou_et_archives_tires_des_lignes_lues` — le réglage *TVA due* pointe un compte B archivé, la vente est sur
  A actif : l'avoir passe ; A archivé et B actif : `ACCOUNT_ARCHIVED` nomme A (jointure de l'AC-4, i et iv).
- `solde_escompte_tva_sur_le_compte_de_la_vente` et `solde_perte_…` — même scénario de changement de réglage.
- `solde_deux_taux_chaque_part_sur_le_compte_de_son_taux` — deux taux dont les lignes de TVA de la vente sont, par
  retouche SQL du montage, sur deux comptes différents : chaque part va au compte de **son** taux (garde de l'ordre
  décroissant des parts contre l'ordre croissant de la vente ; M5).
- `solde_tva_due_retypee_n_est_plus_refusee` — le compte de la vente retypé n'empêche plus le solde (doctrine 15-6a) ;
  la TVA de la vente sur la créance est `SALE_VAT_NOT_FOUND`.
- `solde_annule_contre_passe_l_ancien_compte` (AC-8).
- `solde_vente_codee_deux_comptes_refuse` — lignes `tax` sur deux comptes : `SALE_VAT_NOT_FOUND` (limite de la forme
  codée jusqu'à 85-5).

**Mutations prescrites** : (M1) remettre la lecture du réglage pour l'avoir → le premier test rougit ; (M2) retirer
le recoupement des montants du lecteur → `avoir_ecriture_de_vente_retouchee_refuse` rougit ; (M3) idem pour le solde ;
(M4) retirer `rounding_amount` du lecteur → `avoir_facture_arrondie_positive_et_negative` rougit ; (M5) apparier les
parts du solde aux lignes par position → `solde_deux_taux_chaque_part_sur_le_compte_de_son_taux` rougit ; (M6) écrire
`'tax'` en dur dans la requête du lecteur → `lecteur_roles_lus_par_une_seule_constante` rougit ; (M7) bâtir la liste
des comptes archivés de l'avoir sur `settings.default_vat_payable_account_id` → `avoir_verrou_et_archives_tires_des_lignes_lues`
rougit.

### Tests qui changent d'attente (à réécrire, non à supprimer en silence)

- `kesh-db/tests/invoice_write_off.rs` : `:588-596` (réglage TVA absent → `ConfigurationRequired` : le solde passe) ;
  `an_archived_vat_payable_account_is_refused` (`:1057-1078`, archivé et non imputable : archivé →
  `InactiveOrInvalidAccounts`, non imputable → passe) ; `a_nature_on_the_receivable_is_refused_before_a_missing_vat_payable` (renommé à la P2 en `a_nature_on_the_receivable_is_refused_before_a_sale_vat_not_found`)
  (`:1417`) et `a_vat_payable_account_that_is_the_receivable_is_refused` (`:1451`) (la TVA qui est la créance se
  monte sur l'écriture de vente, refus `SALE_VAT_NOT_FOUND`) ; **tout le module `tva_due_type`** (`:1482-` : AC1 à AC4
  retypages actif, charge, produit ; `the_type_comes_after_archived_and_before_non_postable_and_claim` ;
  `a_nature_on_the_receivable_precedes_a_retyped_vat_payable` ; `the_vat_payable_type_is_read_fresh_under_the_lock`
  et sa sonde de motifs de la requête verrouillante, qui meurt avec l'accesseur) ; seul
  `what_does_not_correct_vat_passes_with_a_retyped_vat_payable` (`:1687`) garde son sens ; les appels de
  `write_off_journal_lines` (`:858-896`).
- `kesh-api/tests/designated_account_type_e2e.rs` : `ac7_write_off_names_the_retyped_vat_payable` (`:527`) devient
  « le solde passe en 200 sur le compte retypé de la vente ».
- **E2E Playwright** `frontend/tests/e2e/invoice-write-off.spec.ts` : le second scénario (`:111-` , test
  « un compte de TVA due changé de type fait refuser le solde en escompte », `:119`) devient « le solde passe sur le
  compte retypé de la vente » ; son en-tête (`:11`) suit.
- `kesh-db/src/repositories/credit_notes.rs` (tests unitaires) : `contre_passation_requires_vat_account_when_vat_positive`
  (`:1081`) disparaît ; `contre_passation_cancels_invoice_entry_account_by_account` (`:1190`, appelle le générateur
  avec `Some(2200)`) suit la nouvelle signature ; les autres appels de `generate_credit_note_journal_lines` aussi.
- `kesh-db/tests/credit_notes_repository.rs` : `credit_note_refused_when_vat_payable_archived` (`:992`) : le compte
  est maintenant celui de la **vente** (même résultat quand le réglage n'a pas changé ; ajouter la variante réglage
  changé).
- À vérifier au développement (grep) : `rejeu_interblocage_e2e.rs:1268-1301` (rejeu du `POST /credit-notes`) et
  `accounts_designated_archive_e2e.rs:423` (archivage de la TVA due désignée) ne dépendent pas du compte lu ; et
  chaque test qui émet un avoir ou un solde sur une **écriture de vente construite ou retouchée à la main** (le
  lecteur la recoupe désormais) : relevé à la validation P2 par
  `grep -rlE "create_credit_note|write_off_invoice|/credit-notes|write-off" crates/*/tests | xargs grep -lE
  "INSERT INTO journal_entry_lines|UPDATE journal_entry_lines"` — `migrations_upgrade_path.rs` (F6, `:3668-3866` :
  écriture brute de la forme positionnelle, TVA sur le compte qu'elle porte, l'attente reste juste),
  `admin_full_import_e2e.rs`, `grouped_settlements.rs` (`:2362`, compte d'une ligne repointé), `invoice_settlement.rs`,
  `project_reassignment_e2e.rs`, `homepage_summary_e2e.rs`, `letterings_lexical.rs`, `support/lettering_documents.rs` ; `kesh-db/tests/invoice_write_off.rs` y apparaît aussi (déjà aux
  tests qui changent d'attente ci-dessus).

## Dépendances

- **Aucune story préalable.** 85-5 reprend `sale_vat_lines` pour la ventilation par code et le codage des lignes de
  base **et de TVA ensemble** (C-1-7) ; 85-3 fournit plus tard la TVA attendue par la règle de la facture
  (`vat_rounding`) : jusqu'à 85-2/85-3, la TVA attendue se calcule par la règle `per_line` actuelle
  (`line_vat_amount` par ligne, sommée par taux, C-1-8) ; après 85-3, par le pied (`per_line` ou `per_rate` selon la
  facture) — la fonction partagée du C-1-8 est alors le seul site à changer. Le lecteur prend `expected` en
  paramètre pour ne pas dépendre de l'ordre de développement.
- La forme codée ne reconnaît que les rôles de `SALE_VAT_LINE_ROLES` (aujourd'hui `tax`, AC-1, C-1-10) : les ventes
  des années en contre-prestations reçues (`tax_deferred`, Epic 87) et en TDFN (Epic 86) gardent l'écriture actuelle
  tant que leurs epics ne les codent pas (fichier d'epic, § « Hors de l'epic » et C-0-4) ; 87-1a étend la constante
  au rôle `tax_deferred` (une ligne) et lit sur la vente le rôle de chaque ligne ; l'avoir à mode changé s'accroche
  au point décrit à l'AC-4 (C-1-11).
- Gels (Epics 88, 84) : l'avoir et le solde écrivent par `journal_entries::create_in_tx` ; inchangé. Leurs lignes de
  TVA, sans attribut `vat` (C-1-7), ne sont pas des lignes codées pour le gel `VAT_PERIOD_FILED` (qui ne vise que
  des lignes codées) : ce que ces écritures doivent aux décomptes déposés est le sujet de 85-5.

## Inventaire des chemins qui lisent le compte de TVA due des réglages (relevé au kickoff de la validation)

`grep -rnF "default_vat_payable_account_id" crates/ --include=*.rs` (hors tests) et `vat_payable_account_for_write` :

- (a) **écritures d'origine**, restent sur les réglages : `invoices.rs:2038` (générateur), `:2584` (appel de
  `validate_invoice`) ; garde à l'usage `company_invoice_settings.rs:1015` (`DesignatedRole::VatPayable`).
- (b) **corrections d'une vente**, corrigées ici : `credit_notes.rs:331`, `:590`, `:766` ; `invoice_settlements_write.rs:784`
  → `company_invoice_settings.rs:899-940` (supprimé). **`grep -rnF "vat_payable_account_for_write" crates/` rend six
  sites** (relevé au code le 2026-12-10, validation P6) : `invoice_settlements_write.rs:784` (**appel de production**,
  retiré) et `:609` (doc-comment) ; `company_invoice_settings.rs:899` (définition, supprimée) et `:1201` (doc-comment) ;
  `errors.rs:2062` (doc-comment de `DesignatedAccountsWrongType`) ; `tests/invoice_write_off.rs:1498` (doc-comment d'une
  sonde du module `tva_due_type`, qui meurt). Zéro occurrence après la story (AC-5).
- (c) **autres, non touchés** : réglages et leur route (`company_invoice_settings.rs` :43, :91, :194, :413, :452, :617,
  :632, :1541, :1973, :2137 ; `routes/company_invoice_settings.rs`), export CSV (`exports/csv_tables.rs:1486`),
  proposition du compte de TVA par rôle (`kesh-api/src/vat_tax_account.rs:42`), concordance
  (`vat_concordance.rs:190`) et rapport (`kesh-report/src/vat_report.rs:186`) — ces deux derniers lisent le compte
  désigné ou celui du rôle d'aujourd'hui (Epic 83) : **angle mort assumé de cette story, à ouvrir en issue au
  développement si l'Epic 83 ne le tient pas** (« on trace toujours »). L'inventaire clos va au Dev Agent Record.

## Dev Notes

- Patron : `sale_rounding_account` (`invoice_settlements.rs:768-800`) pour le recoupement positionnel et son refus.
- Modules : `kesh-db` (`invoice_settlements.rs`, `credit_notes.rs`, `invoice_settlements_write.rs`,
  `company_invoice_settings.rs`, `errors.rs`), `kesh-core` (`accounting/vat.rs` : la fonction partagée du C-1-8),
  `kesh-api` (`errors.rs`, tests), `kesh-i18n`, `docs/` : cinq modules, sous le seuil de dérogation.
- RBAC et multi-société : routes existantes (`POST /api/v1/credit-notes`, `POST /api/v1/invoices/{id}/write-off`),
  rôles inchangés ; le lecteur est porté par la société (`je.company_id`), le verrou ne prend que les comptes de la
  société (`lock_designated_accounts_in_tx` ignore un identifiant étranger) ; l'écart se refuse `Invariant` à
  l'avoir (comme aujourd'hui, AC-4) et `InactiveOrInvalidAccounts` au solde (AC-7, le refus que `create_in_tx` rend
  pour un compte absent).
- Audit : entrées existantes de l'avoir et du solde ; elles portent déjà l'écriture (`write_off_vat`, par taux,
  inchangé).
- Concurrence : aucun verrou nouveau ni rang déplacé ; l'avoir garde (1) → (3) réglages → (3 ter) comptes en
  partagé → (4) exercice ; le solde garde nature → arrondi → comptes de TVA de la vente (en partagé, à la place du
  verrou exclusif de l'ancien accesseur) → exercice. La défense reste le rejeu des routes.

## Choix autonomes et questions produit

- **C-1-1** — Refus nommé `409 SALE_VAT_NOT_FOUND` (et non `DbError::Invariant`, qui rend un 500) : une
  écriture de vente modifiée est atteignable et l'utilisateur doit savoir quoi faire. Le même code sert au solde
  (une seule cause : la TVA de la vente introuvable). Alternative : deux codes. Réversible avant la release.
- **C-1-2** — Le solde ne contrôle plus le **type** du compte de TVA de la vente (#1044) : il le contre-passe, comme
  l'avoir et le règlement contre-passent la créance (« seule l'inactivité bloque »). Le refus #1044 reste à la
  validation d'une facture (compte désigné pour l'avenir, `check_written`, 35-3). Ce que #1044 protégeait — écrire de
  la TVA sur un compte désigné qui n'est plus un passif — n'existe plus : le compte n'est plus désigné, il est lu
  sur la vente. ⚠️ Changement de contrat écrit (AC-7).
- **C-1-3** — Lecteur positionnel recoupé pour les écritures non codées (pas de rôle de compte), lecture par
  `vat_role` pour les écritures codées dont la somme égale l'attendu. Alternative écartée : lire « les lignes sur un
  compte de rôle `VatPayable` » — un compte dont le rôle a été retiré depuis serait manqué.
- **C-1-4** — Une ligne de TVA de la vente sur le compte de la créance est une écriture retouchée : refus
  `SALE_VAT_NOT_FOUND`, non `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (dont le remède, « désignez un autre compte dans
  les réglages », ne répare rien quand le compte vient de la vente). Alternative : garder la comparaison existante et
  son refus. Réversible.
- **C-1-5** — Archivé, le compte de TVA de la vente refuse le solde par `InactiveOrInvalidAccounts` (générique, comme
  la créance), non par un refus nommé neuf : le solde n'en avait pas pour la créance, et créer un code pour la TVA
  seule désorienterait. L'avoir, lui, garde le refus nommé qu'il a déjà. Alternative : nommer aussi les comptes du
  solde (`ACCOUNT_ARCHIVED`) — une amélioration qui vaudrait pour la créance, hors périmètre ; à ouvrir en issue si
  le mainteneur la veut.
- **C-1-6** — Vente codée au solde : un seul compte de TVA (`SALE_VAT_NOT_FOUND` sinon), sans taux à lire. Motif : la
  ligne d'écriture n'a pas de colonne de taux (`journal_entry_lines` : `vat_code_id`, `vat_role`, `vat_group`,
  `vat_base_amount`) ; la ventilation par code (code → catégorie → taux à la date) est le travail de 85-5, qui lève
  cette limite. Aucune vente codée n'existe avant 85-4a ; le cas ne se rencontre qu'entre 85-4a et 85-5 de la même
  release.
- **C-1-7** — **L'avoir et le solde n'écrivent aucun attribut `vat` à cette story**, même sur une vente codée : une
  ligne `tax` sans sa base codée dans la même écriture est refusée par le contrôle de fond
  (`TaxLineWithoutBase`, `vat_lines.rs:845`), et l'avoir comme le solde passent ce contrôle (`reverses_entry_id`
  absent). Le code et le groupe d'origine, lus par `sale_vat_lines`, sont pour 85-5, qui code bases et TVA ensemble.
  Cet écart avec le fichier d'epic (« l'avoir relit le compte de TVA due *et, quand l'écriture en porte, le code* »)
  est signalé à l'orchestrateur. Alternative écartée : recopier `base_amount` sur la ligne `tax` (base déclarée) —
  elle faussait le décompte, la base étant déjà portée par la ligne de produit.
- **C-1-8** — **Une seule fonction pour « la TVA attendue par taux, arrondie par ligne »** (`kesh-core/src/accounting/vat.rs`,
  `BTreeMap<Decimal, Decimal>`, taux > 0 et montant > 0) : elle remplace `credit_note_vat_by_rate`
  (`credit_notes.rs:198`), la boucle inline de `generate_invoice_journal_lines` (`invoices.rs:1983-2008`) — le test
  d'annulation compte par compte (`credit_notes.rs:1190`) garde la parité — et sert au solde. Trois copies de la même
  agrégation, dont dépend l'équilibre de l'écriture, étaient une dette (DRY) ; 85-3 la remplacera par le pied. Elle
  se **construit sur** `vat_breakdown_by_rate` (`vat.rs:166`, même agrégation, taux > 0, ordre décroissant) en ne
  gardant que les montants > 0 et en les rangeant par taux croissant, plutôt que d'en écrire une quatrième copie.
- **C-1-9** — Au solde, la vente ne se lit **que s'il y a une part de TVA** (AC-6) : le seul cas qui écrit de la
  TVA. Lire toujours aurait fait refuser `SALE_VAT_NOT_FOUND` un solde en frais bancaires, en reste d'arrondi, ou un
  escompte à part de TVA nulle, sur une écriture de vente retouchée — un refus neuf là où aucune TVA ne s'écrit.
  Même condition que la lecture de l'accesseur aujourd'hui. Alternative : lire dès que la nature corrige la TVA.
  Réversible.
- **C-1-10** — (point 2 de 87-1a, intégré à la validation P4) **Les rôles que le lecteur reconnaît sont une liste**
  (`SALE_VAT_LINE_ROLES`), et la ligne rendue porte son `vat_role`. Motif : 87-1a étend le lecteur au rôle
  `tax_deferred` ; avec un littéral `'tax'` répété, un site oublié lirait une vente reçue comme positionnelle et
  refuserait à tort `SALE_VAT_NOT_FOUND`. Aucun effet à cette release (la liste n'a qu'un rôle). Alternative écartée :
  laisser 87-1a réécrire la requête — le coût d'oubli tombe sur un refus muet. Réversible.
- **C-1-11** — (point 8 de 87-1a, intégré à la validation P4) **Interface sans règle** : 85-1 pose la jointure de
  l'AC-4 (liste unique de lignes, verrou et archivés tirés d'elle, générateur qui écrit le compte reçu) et **laisse à
  87-1a** l'avoir à mode changé, son `check_written` sur le seul rôle `VatPayable` et son refus de configuration
  (C-1a-15). Motif : une vente en rôles différés n'existe qu'à partir de 87-1a ; écrire la règle ici serait écrire du
  code que nul test de 85-1 n'atteint. Alternative écartée : lire le réglage dès 85-1 « au cas où » (contredit AC-4).
- **C-1-12** — (point 12 de la reprise, validation P6) **La clause « TVA due non configurés dans les réglages » de
  `credit_notes.rs:12-13` est fausse dès cette story** (l'avoir ne lit plus le réglage, AC-4) : AC-5 la réécrit ; elle ne
  redevient vraie qu'au mode changé, que 87-1a (AC-7) écrit, sans `#525` ni « angle mort tracé ». Motif : 87-1a constate
  que 85-1 ne visait que `:14` ; une clause laissée fausse entre les deux releases de l'epic trompe le lecteur du module.
  Alternative écartée : laisser 87-1a réécrire `:12-13` seule (elle le ferait, mais après une période de doc fausse).
  Réversible.
- **C-1-13** — (point 16 de la reprise, validation P6) **L'inventaire de l'accesseur est de six sites, dont un appel de
  production** (`invoice_settlements_write.rs:784`), non seulement des doc-comments : le retirer fait de 85-1 la story
  qui libère le nom pour `vat_account_for_transfer` (87-2a, C-2a-11) ; un site oublié rend un chemin de règlement
  compilable sur l'ancien nom ou un grep de 87-6 rouge. Alternative : garder l'accesseur pour 87-2a — écartée,
  il lit le réglage du moment, que cette story retire du flux.
- **Q-1-1** — Faut-il proposer une écriture corrective quand la TVA de la vente est introuvable ? Tranché : non,
  le refus le dit et renvoie à l'écriture manuelle (aucun appariement automatique qui crée).

## Notes de version

- La TVA d'un avoir et celle d'un escompte ou d'une perte sur débiteur se corrigent sur le compte de TVA due **de la
  facture**, même si le réglage a changé depuis (#525, #1198).
- ⚠️ Contrat : refus `409 SALE_VAT_NOT_FOUND` (avoir et solde) quand la TVA de la facture ne se retrouve pas sur son
  écriture ; le solde ne rend plus `DESIGNATED_ACCOUNT_WRONG_TYPE` ni `CONFIGURATION_REQUIRED` pour la TVA due (il
  lève le refus ajouté pour #1044 : le compte n'est plus celui des réglages, c'est celui de la vente), ni
  `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` avec `role: vat_payable` (la TVA de la vente sur la créance rend
  `SALE_VAT_NOT_FOUND`) ; un compte de TVA de la vente archivé y rend `INACTIVE_OR_INVALID_ACCOUNTS`, un compte non
  imputable n'y est plus refusé ; l'avoir n'exige plus de réglage *TVA due*.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff). Statut `drafted`.
- 2026-12-10 — Validation P1 : 3 HIGH, 5 MEDIUM, 5 LOW avant remédiation (passe complète, modèle A). Remédié : lecteur
  réécrit (arrondi en paramètre, fenêtre positionnelle, forme codée recoupée sur la somme, taux rendu, C-1-3, C-1-6) ;
  plus aucun attribut `vat` sur l'avoir et le solde (C-1-7, `TaxLineWithoutBase`) ; parts du solde appariées par taux
  (C-1-6) ; verrou, refus d'archivé, garde « TVA = créance » (C-1-4, C-1-5, AC-7) ; inventaire des tests qui changent
  d'attente ; sites des doc-comments, du contrat et du manuel relevés au code ; clé i18n du serveur (AC-11) ;
  fonction partagée de la TVA attendue (C-1-8) ; inventaire des lecteurs du réglage rempli. Statut `drafted` (au-dessus
  de LOW : passe suivante).
- 2026-12-10 — Validation P2 : 0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW avant remédiation (passe complète, modèle B).
  Remédié : sites du contrat complétés (AC-9 : `api-external.md:999, 1000, 1001, 1033, 1038, 1040`, notes de version :
  `role: vat_payable`, compte non imputable) ; sites des manuels complétés (AC-10 : `plan-comptable.tex:288, 390`,
  manuel d'administration `conformite-legale-suisse.tex:67, 75`, paragraphe de mise à jour ; grep de contrôle
  étendu) ; E2E Playwright `invoice-write-off.spec.ts:119` ajouté à l'inventaire, avec la liste des tests sur
  écriture de vente construite à la main ; grep de contrôle d'AC-5 réécrit en `-E` (le `-F` avec `\|` ne rendait
  jamais rien, « angle mort » seul rendait 86 lignes) ; lecture de la vente au solde seulement s'il y a une part
  (AC-6, C-1-9) ; LOW : écart `Invariant`/`InactiveOrInvalidAccounts` des Dev Notes aligné, sept appels de
  `write_off_journal_lines`, lignes chiffrées seules pour l'attendu de l'avoir, `:1117` → `:1120`, C-1-8 bâti sur
  `vat_breakdown_by_rate`, clé FTL et sa variante retirée, limite `tax_deferred`, captures du refus. Statut `drafted`
  (au-dessus de LOW : passe suivante).
- 2026-12-10 — Validation P3 (ciblée sur la P2) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW avant remédiation (passe ciblée,
  modèle C). Axes exercés : chaque remédiation de la P2 relue au code et à la doc — M1 (`api-external.md` :999, :1000,
  :1001, :1033, :1038, :1040), M2 (`plan-comptable.tex` :288, :390 ; `conformite-legale-suisse.tex` :67, :75 ; paragraphe
  « Pour les intégrations » de `mise-a-jour-de-kesh.tex`), M3 (`invoice-write-off.spec.ts` :119), M4 (grep en `-E` : neuf
  lignes, six pour l'accesseur, trois pour #525, conforme au décompte d'AC-5), M5 (`invoice_settlements_write.rs` :780),
  L2 (sept appels), L3 (`credit_notes.rs` :582-586 ; `facturation.tex` :1120), L4 (`vat.rs` :166), L7 (quatre locales,
  `kesh-api/src/errors.rs` :9331) : justes, sans défaut introduit par la P2. LOW remédiés : l'inventaire des tests
  (T5) omettait `kesh-db/tests/invoice_write_off.rs`, que le grep relève ; la variante `GapAccountRole::VatPayable`
  est encore construite en production (`invoice_settlements_write.rs` :794, appel de `refuse_if_claim_account` par le
  solde) : son retrait reste conditionnel (AC-7), non acquis comme le laisse entendre le Change Log P2. Non exercés :
  fiches 85-3 et 85-5 non relues (hors périmètre de la P2) ; captures et tests listés « à vérifier » non ouverts un à
  un ; `api-external.md` :1001, `details.role` non vérifié à la ligne. Statut `ready-for-dev` (aucun finding au-dessus
  de LOW).
- 2026-12-10 — Validation P4 (intégration de la reprise) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW avant remédiation
  (passe d'intégration, modèle B). Points intégrés : lecteur extensible au rôle `tax_deferred` (AC-1, Dépendances,
  C-1-10, `SaleVatLine.vat_role`, tests, M6) ; interface de l'avoir à mode changé sans la règle (AC-4, T3, C-1-11,
  tests, M7). LOW remédiés : la référence « fichier d'epic, l. 128 » ne désignait plus la phrase visée (le fichier
  a bougé) — citée par son intitulé ; la jointure de l'avoir (liste unique pour verrou, archivés et générateur) n'était
  qu'implicite, donc non testable — écrite et testée. Rapport hors dépôt. Statut `drafted` (une passe ciblée suivra).
- 2026-12-10 — Validation P5 (ciblée sur la P4) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW avant remédiation (passe
  ciblée, modèle C). Axes exercés : chaque remédiation de la P4 relue au code — `VatLineRole` (`vat_lines.rs:46`,
  quatre rôles déjà déclarés, `TaxDeferred` compris, `from_str` présent, contrainte `chk_jel_vat_role` qui admet
  `tax_deferred`), `SALE_VAT_LINE_ROLES` (aucun littéral `'tax'` dans `invoice_settlements.rs`, donc M6 testable),
  jointure de l'avoir (`credit_notes.rs` :274, :330-331, :366-379, :587-591, :610-616, :619-633, :625 ; `:1209`,
  `:1314`, `company_invoice_settings.rs` :899 : justes), point 13 de `a-reprendre-epic-85.md` (expected vide, aucune
  lecture : tenu par AC-1 et AC-6), section « Partage avec l'Epic 86 » et « Hors de l'epic » (`epic-85` l. 128 à 131,
  C-0-3, C-0-4), renvois à 87-1a (C-1a-15, étapes de 85-1, branche `tva-7-recu`) : cohérents. Symptôme `'tax'` et
  `vat_role` grepés sur la fiche : aucune forme positionnelle restante. LOW remédiés : (1) la forme positionnelle
  pose `vat_role = None` même quand la ligne porte `tax` (recodage partiel), ce que le test
  `lecteur_rend_le_role_de_chaque_ligne` disait mal (« le rôle est rendu, pas supposé ») — précisé à AC-1 et au test ;
  (2) « passée à la requête comme liste de valeurs » ne disait pas comment MariaDB lie une liste — précisé (une
  liaison par valeur). Non exercés : fiches 85-3, 85-5 (une incohérence relevée au rapport, hors de cette fiche :
  `vat_role = 'tax'` littéral en 85-5 l. 199), captures et tests « à vérifier » non rouverts. Statut `ready-for-dev`
  (aucun finding au-dessus de LOW).
- 2026-12-10 — Validation P6 (intégration de la reprise) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW avant remédiation
  (passe d'intégration, modèle A ; hors plafond si la fiche a déjà eu huit passes (décision du coordinateur)). Points
  intégrés : (87, n° 12) la clause `credit_notes.rs:12-13` réécrite à l'AC-5, avec l'exception du mode changé laissée à
  87-1a (C-1-12) ; (87, n° 16) l'appel de production `invoice_settlements_write.rs:784` retiré, six sites de l'accesseur
  inventoriés, zéro occurrence exigée (AC-5, AC-6, inventaire, C-1-13). Les deux points vérifiés au code
  (`grep -rnF`, lignes lues) et contre la fiche 87-1a (AC-7, l. 196-205) et la fiche 87-6 (relevé, six occurrences). LOW remédiés :
  (1) AC-5 ne visait que `credit_notes.rs:14` : `:12-13` ajouté ; (2) AC-5 admettait des occurrences « d'historique »
  de l'accesseur, contredit par 87-6 qui attend zéro : le zéro est écrit pour l'accesseur seul ; (3) l'inventaire (b)
  citait `:784` sans dire que les six sites comprennent un doc-comment de test. Statut `drafted` (une passe ciblée
  suivra).
- 2026-12-10 — Validation P7 (ciblée sur la P6), passe ciblée, modèle C : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW dans la
  fiche, remédié (le `:784` du contexte du solde (§ *Contexte*) nomme désormais son fichier, `invoice_settlements_write.rs:784`,
  comme les autres sites). Les trois remédiations de la P6 vérifiées au code : `grep -rnF "vat_payable_account_for_write" crates/`
  rend les six sites annoncés (`errors.rs:2062`, `invoice_settlements_write.rs:609` et `:784`, `company_invoice_settings.rs:899`
  et `:1201`, `tests/invoice_write_off.rs:1498`) ; `credit_notes.rs:12-14` et `:350-362`, `:510-517` correspondent à la fiche ;
  `invoice_settlements_write.rs:780` est bien l'ouverture du `if shares.is_empty()`. Symptômes grepés dans la fiche (valeur
  `vat_payable_account_for_write`, `:12-13`, `:14`, `#525`) : cohérents. Hors fiche, à reprendre ailleurs (non modifiés
  ici) : la fiche 87-2a cite « 85-1, AC-10 » pour la suppression de l'accesseur (c'est l'AC-6 et la tâche T4 de 85-1 ;
  l'AC-10 de 85-1 est le manuel) ; la fiche 87-1a (branche `epic/tva-7-recu`) dit encore que 85-1 AC-5 ne vise que `:14`,
  ce que la P6 corrige ; le registre `epic-85-choix-autonomes.md` (ligne 97) ne liste pas C-1-12 ni C-1-13. Axes exercés :
  les remédiations P6 au code et contre 87-1a, 87-2a, 87-6 ; greps de valeur ; cohérence AC-4 / AC-5 / AC-6 / inventaire /
  T4. Non exercés : fiches 85-3 à 85-8, E86-n, points 1 à 11 de la reprise (hors mission). Statut `ready-for-dev`
  (aucun finding au-dessus de LOW).

## Dev Agent Record

### Étape 0 (recontrôles lus)
- Fiche, Change Log P1 à P7 : lus en entier ; aucun point renvoyé « à l'étape 0 » hors ceux de l'AC-5 (grep de contrôle refait en fin de story).
- `issues-a-ouvrir.md` : point 2 (concordance et rapport qui lisent le compte désigné) concerne la story ; **non traité ici** (angle mort assumé, inventaire (c)) — issue à ouvrir par le mainteneur ; transmission « 87-1a reprend `SALE_VAT_LINE_ROLES` » : la constante existe (`invoice_settlements.rs`).
- Registre `epic-85-choix-autonomes.md` : C-1-1 à C-1-13 appliqués ; aucune contradiction avec les C-0-*.

### Fichiers
- `kesh-core/src/accounting/vat.rs` : `expected_vat_by_rate` (C-1-8) + test unitaire.
- `kesh-db/src/repositories/invoice_settlements.rs` : `SaleVatLine`, `SALE_VAT_LINE_ROLES`, `sale_vat_lines`, `sale_vat_lines_with_roles` ; `write_off_journal_lines` prend `&[(VatRateShare, i64)]` ; `GapAccountRole::VatPayable` retiré.
- `credit_notes.rs` (lecture en 3 bis, liste unique `Vec<SaleVatLine>`, verrou et archivés tirés d'elle, générateur), `invoice_settlements_write.rs` (solde : lecture seulement s'il y a une part, appariement par taux, forme codée sur un seul compte, verrou partagé, `InactiveOrInvalidAccounts`), `company_invoice_settings.rs` (accesseur supprimé), `invoices.rs` (générateur de vente sur la fonction partagée), `errors.rs` (`SaleVatNotFound`, `SettlementAccountRole::VatPayable` retiré), `vat_recoding.rs` (bras exhaustif).
- `kesh-api/src/errors.rs` (bras 409 `SALE_VAT_NOT_FOUND`) ; `kesh-i18n` quatre locales (`error-sale-vat-not-found` ajouté, `error-settlement-vat-payable-account-is-receivable` retiré).
- Tests : `kesh-db/tests/sale_vat_lines.rs` (neuf), `credit_notes_repository.rs`, `invoice_write_off.rs`, `kesh-api/tests/designated_account_type_e2e.rs`, E2E `frontend/tests/e2e/invoice-write-off.spec.ts`.
- Docs : `docs/api-external.md`, manuels FR (`facturation.tex`, `plan-comptable.tex`, `conformite-legale-suisse.tex`, `mise-a-jour-de-kesh.tex`), `77-1a-inventaire-regles.md` (R302, R374, R388 annotées).

### Gates réellement exécutés (worktree e85-1)
- Tests rouges (commit `6b24d2061`) : `nextest -E 'binary(credit_notes_repository) | binary(invoice_write_off)'` sur le code d'avant : fail-fast, 8/64 exécutés, 7 échecs (tous des tests d'avoir de la story) ; les tests de solde et `sale_vat_lines` n'ont pas tourné rouges (fail-fast ; le binaire `sale_vat_lines` ne compile pas sans le code).
- `cargo fmt --all -- --check` ; `clippy --workspace --all-targets -D warnings` : vert (journal `clippy-2`).
- nextest complète (`final`, au commit `136f6b8a7`) : 8841 exécutés, 8839 passés, 2 échecs (deux tests de la story : code TVA inséré deux fois dans le montage, défaut de test corrigé au commit `b7908f27d`) ; relance ciblée des trois binaires touchés (`sale_vat_lines`, `invoice_write_off`, `credit_notes_repository`) : 71/71 verts. La suite complète n'a pas été rejouée après ce seul correctif de test. *(Annoté à la revue de code P2 : rejouée à la revue P1, `review-p1b`, 8841/8841 — voir le Change Log.)*
- Frontend (`front.sh 1 final`) : check, lint-i18n-ownership, test:unit (8925 tests, 507 fichiers), build : verts. `sitesTotal` inchangé (aucun site neuf).
- E2E partiel `invoice-write-off.spec.ts` : 2 passés.

### Écarts à la fiche et choix
- **Mutations M1 à M7 non jouées** (coût de gate) ; les tests qu'elles visent existent. *(Annoté à la revue de code P2 : jouées à la revue P1, puis M2 à M6 rejouées une à une à la P2 — voir le Change Log.)*
- **Captures d'écran du refus `SALE_VAT_NOT_FOUND` non produites** : l'E2E n'a pas d'accès SQL pour retoucher une écriture de vente ; aucun nouveau contrôle visible (le dialogue affiche `err.message`). La spec E2E peut capturer l'état « solde passé sur compte retypé » si `KESH_E2E_CAPTURES_DIR` est posé (non utilisé).
- `write_off_journal_lines` : l'erreur « parts sans compte » est irreprésentable ; son test est retiré.
- Manuel d'administration : les sections par version sont numérotées ; un sous-titre « Passer à la release de l'Epic 85 » a été ajouté (numéro à poser à la release). Le tableau des refus de `api-external.md` garde une ligne barrée pour le refus de type levé.
- Inventaire clos des lecteurs du réglage : voir § *Inventaire* (b) ; `grep -rnF "vat_payable_account_for_write" crates/` : aucune occurrence ; `#525` ne reste qu'en mentions datées.

## Change Log (développement)
- 2026-12-11 — Développement : code, tests, docs, gates ci-dessus ; statut `review`.
- 2026-12-11 — **Revue de code P1** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW.
  - **Corrigés** : M-3 (quatre doc-comments « TVA due des réglages » : `kesh-db/src/errors.rs` ×2, `kesh-api/src/errors.rs`, `credit_notes_repository.rs`) ; L-3 (manuel `facturation.tex` : message de refus réel, « compte de TVA que la facture a crédité », ligne du compte de TVA de la vente archivé) ; L-4 (message `SALE_VAT_NOT_FOUND` neutre, quatre locales et repli Rust : « sous la forme attendue (écriture retouchée, ou TVA répartie autrement) ») ; L-5 (`sale_vat_lines_with_roles` en `#[doc(hidden)]`, « réservée aux tests », et garde de source : deux occurrences dans `invoice_settlements.rs`, aucune dans un autre fichier des crates) ; L-6 (`a_nature_on_the_receivable_is_refused_before_a_missing_vat_payable` monte maintenant sur une vente retouchée : la nature doit être nommée avant `SALE_VAT_NOT_FOUND`) ; M-1 et M-2 (gates et mutations ci-dessous) ; L-1 (T5 annotée : captures non produites) ; L-2 (voir ci-dessous).
  - **Rejetés** : L-7 — la prémisse « une ligne de produit portant `tax` passe » est contredite par `CodeRefusTva::TaxLineNotOnVatAccount` (`kesh-core/src/accounting/vat_lines.rs:586`), qui refuse une ligne de TVA hors d'un compte de TVA de la juridiction de son code ; limite assumée par la fiche (AC-1, C-1-3), à rouvrir à la 85-5 si la ventilation par code la rend atteignable.
  - **L-2** : le grep de contrôle de l'AC-10 rend deux occurrences légitimes, `mise-a-jour-de-kesh.tex:79` (paragraphe qui décrit l'ancien comportement) et `plan-comptable.tex:390` (faux positif : « TVA due … a changé de type depuis ») ; aucune n'est à corriger.
  - **Renvoyé en issue** : L-8 (angle mort de la concordance et du rapport, inventaire (c)) : texte proposé au rapport de remédiation, issue à ouvrir par le mainteneur.
  - **Mutations M1 à M7 jouées** (journaux `e851/mut1.log`, `mut2b.log`, `mut7.log`), chacune défaite après le run : M1 rouge (8 tests, dont `avoir_tva_sur_le_compte_de_la_vente_apres_changement_de_reglage`) ; M2 et M3 rouges (`avoir_ecriture_de_vente_retouchee_refuse`, `solde_vente_retouchee_refuse_sauf_sans_tva`) ; M4 rouge (`avoir_facture_arrondie_positive_et_negative`) ; M5 rouge (`solde_deux_taux_chaque_part_sur_le_compte_de_son_taux`) ; M6 rouge (`lecteur_roles_lus_par_une_seule_constante`) ; M7 rouge (`avoir_verrou_et_archives_tires_des_lignes_lues`). M2 à M6 ont été jouées **ensemble** dans un seul run (71 tests, 9 rouges, chaque test visé rouge) ; M7 a d'abord été posée sans ajouter le compte des réglages au verrou et le test visé restait vert (la mutation était inopérante : le filtre des archivés lit le résultat du verrou), puis rejouée seule, complète, et rouge.
  - **Gates** : `cargo fmt --all -- --check` vert ; `clippy --workspace --all-targets -D warnings` vert (`clippy-p1`) ; nextest **complète** au dernier commit de code (`f5cd5c1df`, `review-p1b`, après la correction des scripts de cible cargo) : 8841 exécutés, 8841 passés, 28 ignorés. Frontend et E2E non rejoués : aucun fichier du frontend ni écran touché (les locales modifiées sont celles du backend).
- 2026-12-11 — **Revue de code P2** (passe ciblée sur la remédiation de la P1, modèle B) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, tous dans le périmètre.
  - **Corrigés** : L-1 (le Dev Agent Record annoté, sans réécriture : § *Gates réellement exécutés* et § *Écarts* renvoient au Change Log) ; L-2 (nouveau test `the_sale_vat_account_activity_is_read_fresh_under_the_lock` : une transaction archive `2000` sans conclure, le solde est vu en attente sur le verrou partagé des comptes de la vente, puis refuse `InactiveOrInvalidAccounts` une fois l'archivage validé ; le test d'ordre est renommé `a_nature_on_the_receivable_is_refused_before_a_sale_vat_not_found`, son ancien nom ne désignant plus que le réglage) ; L-3 (mutations M2 à M6 rejouées **une par une**, ci-dessous). Prémisses lues au code : `invoice_settlements_write.rs:842` (`any(|a| !a.active)` sur le résultat du verrou), `company_invoice_settings.rs:1196` (`LOCK IN SHARE MODE`), `invoice_write_off.rs` (nom du test d'ordre) ; le grep de l'ancien nom du test ne rend que `85-1-…md:330` (liste des tests « à réécrire », état avant la story, laissée) et `:605` (Change Log P1, historique) ; `36-9-…md:177` cite l'ancien test de la 36-9, historique.
  - **Mutations rejouées une par une** (production restaurée après chacune, `git status` ne montre que la fiche et le fichier de test) : L-2 (retirer `LOCK IN SHARE MODE` du verrou des comptes) : 1 rouge, le test neuf (`p2-mut-L2`) ; M2 et M3 (même lecteur : retirer la recoupe `credit != amount` de la forme positionnelle) : 4 rouges, dont `avoir_ecriture_de_vente_retouchee_refuse` et `solde_vente_retouchee_refuse_sauf_sans_tva` (`p2-mut-M23`) ; M4 (`r = 0`, l'arrondi n'est plus compté) : 3 rouges, dont `avoir_facture_arrondie_positive_et_negative` (`p2-mut-M4`) ; M5 (parts du solde appariées par position) : 1 rouge, `solde_deux_taux_chaque_part_sur_le_compte_de_son_taux`, seul (`p2-mut-M5`) ; M6 (`'tax'` en dur dans la requête du lecteur) : 1 rouge, `lecteur_roles_lus_par_une_seule_constante`, seul (`p2-mut-M6`). Chaque test visé rougit donc par sa mutation propre ; l'attribution de la P1 est établie. M2 et M3 n'ont qu'une mutation : le lecteur est partagé, les deux tests rougissent ensemble.
  - **Rejetés** : aucun. **Renvoyés en issue** : aucun.
  - **Gates** : `cargo fmt --all -- --check` vert ; `clippy --workspace --all-targets -D warnings` vert (`clippy-p2`) ; nextest **complète** au dernier commit de code (`review-p2`) : 8842 exécutés, 8842 passés (8 lents), 28 ignorés (un test de plus qu'à la P1 : le test de L-2). Fichiers de production : aucun touché. Frontend et E2E non rejoués : rien du frontend ni d'un écran touché.
- 2026-12-11 — Revue de code P3 ciblée (modèle C) : 0/0/0/2 LOW (nom du test d'ordre annoté ci-dessus ; fmt de la P2 déclaré, non journalisé). Boucle close. Statut `done`.
