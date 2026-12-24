# Story 85-3 : Le pied de document — calcul

Status: done

*(Annoté le 2026-12-17, remédiation de la revue de code P1 de 85-8b, sur demande du coordinateur : en-tête passé de `review` à `done`, aligné sur `sprint-status.yaml` (l. 1674).)*

*(Annoté le 2026-12-16, validation P1 de 85-8b : l'en-tête dit `review` ; la story est **`done`** au registre `sprint-status.yaml` (fusionnée, revue d'intégration passée) ; l'en-tête n'a pas été remis à jour à la clôture.)*

Epic 85 « Les documents codés » (TVA-5). Aucune migration (colonnes posées par 85-2). Story de **calcul** : une
fonction pure, son miroir SQL, ses consommateurs. L'impression est 85-6, l'écran 85-4b.

## Story

En tant que **comptable**,
je veux **un pied de facture et d'avoir calculé en un seul endroit — net, TVA par taux, brut, arrondi, total —, selon
une règle d'arrondi figée sur la pièce**,
afin que **l'écran, le PDF, la QR-facture, le reste dû, la balance âgée, le rapprochement et l'écriture comptable
disent tous le même montant, et que la règle décidée (centime par taux) s'applique aux pièces neuves sans changer un
centime des pièces émises**.

## Contexte

- Aujourd'hui (`crates/kesh-core/src/accounting/vat.rs`) : `line_vat_amount` (l. 40), `invoice_total_ttc` (l. 106,
  TVA arrondie **par ligne**, interdit DC7 : « ne jamais arrondir une base agrégée »), `invoice_rounding` (l. 125,
  5 centimes, figé sur la pièce dans `rounding_amount`), `invoice_total_ttc_rounded` (l. 136),
  `vat_breakdown_by_rate` (l. 166, récapitulatif par taux, #151). Miroir SQL : `line_ttc_sql!`,
  `INVOICE_TTC_SUBQUERY_SQL`, `INVOICE_TTC_DERIVED_JOIN_SQL`, `INVOICE_TTC_DERIVED_SQL` (`invoices.rs:240-281`),
  tenu égal au helper par le test de parité `invoice_ttc_parity.rs` (quatre voies : helper Rust, deux formes SQL et
  **le débit créance de `generate_invoice_journal_lines`**). Inventaire des consommateurs, relevé au `grep` (hors tests) :
  - *Rust, calcul du total ou du récapitulatif* : `kesh-api` `routes/invoices.rs` (l. 392 total, l. 397 récapitulatif
    `vatBreakdown`, l. 329-334 aperçu de l'arrondi d'un brouillon), `routes/credit_notes.rs` (`credit_note_total_ttc`,
    l. 109 ; PDF, l. 355-359), `routes/invoice_pdf_service.rs` (`vat_lines_pdf` l. 69 ; `controler_la_capacite_du_pdf`
    l. 143-144 ; QR du PDF et des rappels l. 470), `routes/invoice_email.rs` (l. 173), `routes/email_test/specimen.rs`
    (l. 107) ; `kesh-db` `repositories/invoices.rs` (validation, l. 2323-2327 ; **écriture de vente**
    `generate_invoice_journal_lines`, l. 1959-2076, doc-comment dès l. 1912, enveloppée par
    `generate_invoice_journal_lines_rounded`, l. 2077), `repositories/credit_notes.rs` (**contre-passation**
    `credit_note_vat_by_rate`, `generate_credit_note_journal_lines`, l. 198-205 et 274), `repositories/invoice_settlements_write.rs`
    (solde du reste, l. 732-736 : `invoice_total_ttc_rounded` puis `write_off_vat_shares`, qui s'appuie sur
    `vat_breakdown_by_rate`, `vat.rs:234`) ; ⚠️ **état après 85-1** (à livrer avant cette story) : sa fonction
    partagée C-1-8 (« la TVA attendue par taux », `kesh-core/src/accounting/vat.rs`) remplace
    `credit_note_vat_by_rate` et la boucle de `generate_invoice_journal_lines`, et alimente le paramètre `expected` du
    lecteur `invoice_settlements::sale_vat_lines` (avoir et solde) ; c'est **ce site** que 85-3 porte au pied (AC-11) ; `kesh-report/src/vat_report.rs` (TVA due par taux, l. 152 et 408, recoupée au grand
    livre : *réconciliation TVA due*, l. 203-215) — ⚠️ **retiré par la story 83-6** (Epic 83, à livrer avant 85-3 : `ready-for-dev` à la passe P6, dépendance vérifiée à l'étape 0) :
    plus un consommateur, AC-12 sans objet (C-3-14) ;
  - *SQL, via les constantes* : `line_ttc_sql!`, `INVOICE_TTC_SUBQUERY_SQL`, `INVOICE_TTC_DERIVED_JOIN_SQL`,
    `INVOICE_TTC_DERIVED_SQL`, et, pour les avoirs, `INVOICE_CREDITED_SUBQUERY_SQL`, `credit_note_ttc_derived_sql!`,
    `credit_note_ttc_sql!`, `INVOICE_CREDITED_DERIVED_JOIN_SQL`, `LIST_CREDIT_NOTES_SQL` (`invoice_settlements.rs`,
    `credit_notes.rs`) ; leurs lecteurs (`amount_due*`, reconciliation, `reconciliation_group_candidates`,
    `letterings/open_items`, `kesh-report/src/aged_receivables.rs`, listes de `invoices.rs` l. 999 et 3150) n'ont rien à
    changer s'ils passent par elles ;
  - *sans calcul* : `kesh-qrbill/src/types.rs` (un **commentaire**, l. 149 : à mettre à jour, aucun code) ;
  - *hors périmètre* : `kesh-core/src/accounting/purchase.rs` (factures fournisseur, voir C-3-5 et C-3-7).
- Décision du 2026-12-06 : le pied montre le net, la TVA par taux et le brut ; TVA **ajoutée** au net pour une ligne
  HT, **extraite** du brut pour une ligne TTC ; arrondi au centime **par taux**, puis aux 5 centimes sur le total à
  payer. L'extraction et l'arrondi des prix TTC sont à la **story 8.3 de l'Epic 88** (interface au fichier d'epic).
- Registre : C-0-6 (règle `vat_rounding` figée, `per_line` pour les pièces existantes, `per_rate` pour les neuves ;
  un avoir prend celle de sa facture), C-0-7 (`gross` refusé en amont jusqu'à 8.3).

## Acceptance Criteria

### La fonction pure (kesh-core)

1. **AC-1** — Module `crates/kesh-core/src/accounting/pied.rs` (nom définitif au développement), sans I/O, en
   `Decimal` :

   ```rust
   pub struct LignePied { pub montant: Decimal, pub taux: Decimal, pub code_id: Option<i64>,
                          pub compte_id: Option<i64>, pub type_prix: PriceType }   // compte de produit effectif
   pub struct TauxPied { pub taux: Decimal, pub net: Decimal, pub tva: Decimal, pub brut: Decimal,
                         pub par_code: Vec<CodePied> }          // répartition, AC-4
   pub struct CodePied { pub code_id: Option<i64>, pub net: Decimal, pub tva: Decimal }
   pub struct Pied { pub net: Decimal, pub par_taux: Vec<TauxPied>, pub brut: Decimal,
                     pub arrondi: Decimal, pub total: Decimal }
   pub enum RefusPied { TypeNonServi,                           // une ligne `gross` sans la branche de 8.3
                        RepartitionIncoherente }                // AC-4 : total trop loin des parts exactes
   pub fn pied(lignes: &[LignePied], regle: VatRounding, arrondi_5ct: ArrondiPied) -> Result<Pied, RefusPied>;
   /// Branche TTC : déclarée ici, implémentée par la story 8.3 de l'Epic 88. Reçoit la règle de la pièce
   /// (l'extraction en dépend : `per_line` ligne par ligne, `per_rate` une fois par taux — C-3-12).
   pub fn pied_des_lignes_ttc(lignes: &[LignePied], regle: VatRounding) -> Result<Vec<TauxPied>, RefusPied>;
   /// Répartition au plus fort reste, générique en la clé (AC-4, C-3-13).
   pub fn repartir_au_plus_fort_reste<K: Ord + Clone>(total: Decimal, parts_exactes: &[(K, Decimal)])
       -> Result<Vec<(K, Decimal)>, RefusPied>;
   ```

   `ArrondiPied` : soit `Calcule { actif: bool }` (pièce en cours : `invoice_rounding` sur le brut), soit
   `Fige(Decimal)` (pièce émise : `rounding_amount` stocké). `PriceType` et `VatRounding` sont les enums de 85-2.
   **Contrat de la branche TTC, pour que 8.3 reprenne la signature telle quelle** (C-3-10, C-3-12) : `compte_id` (compte de
   produit effectif de la ligne, repli sur le compte par défaut déjà résolu par l'appelant ; `None` hors écriture,
   PDF par exemple) est porté dès 85-3, bien que la branche `net` ne s'en serve pas, parce que l'interface du fichier
   d'epic confie à 8.3 « la répartition sur les bases par (compte, code) » ; `pied` partage les lignes selon
   `type_prix`, passe à `pied_des_lignes_ttc(lignes_gross, regle)` **les seules lignes `gross`**, calcule les lignes
   `net` par sa propre branche (règle de la pièce), puis **fusionne par taux** les deux résultats : somme de `net`,
   `tva`, `brut`, et fusion des `par_code` par `code_id` (un code qui a des lignes des deux types additionne ses
   parts). **Deux sous-groupes par taux, chacun arrondi au centime, puis sommés** (C-3-12, décision de 88-3a, C-3a-2) :
   `tva(taux) = tva_net + tva_gross`, où `tva_net` est celle d'AC-2 ou d'AC-3 sur les seules lignes `net` ; `net +
   tva = brut` reste exact par taux et au total, et une pièce sans ligne `gross` donne exactement le pied d'AC-2 et
   d'AC-3 (aucun appel de la branche, AC-5). L'arrondi aux 5 centimes s'applique ensuite au `brut` fusionné. La
   règle n'a plus d'autre arrondi à trancher dans `pied` : la décision est prise ici, 8.3 implémente la seule branche
   `gross` (l'ex-Q-3-1 est tranchée par C-3-12).
   Les noms sont indicatifs ; **la signature retenue s'écrit au Dev Agent Record et à l'interface du fichier
   d'epic**, que la story 8.3 reprend telle quelle.
2. **AC-2** — Règle `PerLine` (pièces existantes) : résultat **identique au centime** à
   `invoice_total_ttc`/`vat_breakdown_by_rate` actuels (TVA arrondie par ligne puis sommée par taux) — prouvé par un
   test de propriété sur des lignes pseudo-aléatoires (même total, même ventilation). ⛔ **L'oracle du test n'est pas
   le code qu'on garde** : ces fonctions sont retirées ou changées par T4, et un test qui comparerait `pied` à
   `pied` serait vert par construction. L'oracle est une **copie figée de l'ancien calcul** (les formules de
   `invoice_total_ttc`, `invoice_rounding` et `vat_breakdown_by_rate` telles qu'à la livraison de 85-2, recopiées dans
   le fichier de test avec leur origine), complétée de **totaux d'or** relevés avant la livraison (AC-14). Générateur :
   **déterministe, sans dépendance neuve** (le dépôt n'a ni `proptest` ni `rand` dans `kesh-core` ni `kesh-db` ;
   congruentiel linéaire à graine fixe, au moins 2 000 pièces de 1 à 12 lignes, montants de 0,0000 à 100 000,0000
   **à quatre décimales** — `line_total` est `DECIMAL(19,4)`, `quantity × unit_price` arrondi à quatre décimales
   (`compute_line_total`, `invoices.rs:502`), si bien qu'une quantité fractionnaire donne des demi-centimes que
   l'arrondi par ligne et l'arrondi par taux ne traitent pas pareil ; au moins un tiers des montants tirés hors du
   centime —, taux de la liste suisse et 0, graine écrite au test pour rejouer un échec — C-3-6).
3. **AC-3** — Règle `PerRate` (pièces neuves) : par taux, sur le sous-groupe des lignes `net` du taux (toutes les
   lignes tant que 8.3 n'est pas livrée), `net = Σ montants`, `tva = arrondi_centime(net × taux / 100)`
   (demi vers le haut, comme `line_vat_amount`), `brut = net + tva` ; le sous-groupe `gross` d'un taux, quand 8.3 le
   sert, s'ajoute après (AC-1 : fusion par taux, chaque sous-groupe arrondi) ; `Pied.brut = Σ brut` ; `arrondi` aux
   5 centimes sur `Pied.brut` ; `total = brut + arrondi`. Exemples chiffrés au test (au moins un cas où `PerLine` et `PerRate`
   diffèrent d'un centime).
   **Forme de `par_taux` (les deux règles)** : une entrée **par taux distinct, taux 0 compris** (le taux est la clé,
   `8.1` et `8.10` ne font qu'un, normalisé à deux décimales), triée par taux **décroissant** (convention actuelle) ;
   pour le taux 0, `tva = 0` et `brut = net`. Ainsi `Pied.net = Σ par_taux.net`, `Pied.brut = Σ par_taux.brut` et chaque
   code de ligne, même à 0 %, figure dans un `par_code`. **Le récapitulatif imprimé et `footer.vatByRate` n'affichent que
   les taux strictement positifs** (comportement actuel de `vat_breakdown_by_rate`) : le filtre est celui du
   consommateur, `par_taux` reste complet (C-3-8). Une ligne non chiffrée (montant 0) ne crée pas d'entrée.
4. **AC-4** — Répartition par code (`par_code`) : deux codes au même taux (vente et option, par exemple) partagent la
   TVA du taux. `net` par code = Σ montants du code. **`PerLine`** : `tva` par code = Σ des TVA de ligne du code (aucun
   écart). **`PerRate`** : méthode du **plus fort reste** sur les centimes — la part exacte du code est
   `net_code × taux / 100` ; chaque code reçoit d'abord cette part **tronquée au centime**, puis les centimes qui
   manquent pour atteindre la TVA du taux (`tva_du_taux − Σ parts tronquées`, de 0 à n centimes pour n codes : la TVA du taux étant arrondie au centime, elle
   peut dépasser d'un demi-centime la somme des parts exactes — un seul code, net 0,20 à 8,1 % : part exacte 0,0162,
   tronquée 0,01, TVA du taux 0,02, un centime à donner) vont un
   à un aux codes de plus grand reste, départage par `code_id` croissant, `None` en dernier. La somme des TVA par code
   **égale exactement** la TVA du taux, et **aucune part n'est négative** (garantie que « tout l'écart au code de plus
   grand net » n'a pas : quatre codes de 0,05 à 10 % arrondis chacun à 0,01 donnent 0,04 contre 0,02 pour le taux, d'où
   −0,01 sur le premier, que `chk_jel_*_nonneg` refuserait en 500). Un code à `net` nul ne reçoit rien. C'est ce que
   85-4a écrit au journal (une ligne de TVA par code).
   **La répartition est une fonction exposée, générique en sa clé** (C-3-13 ; demandes de 88-3a, C-3a-4, et de 86-4a,
   AC-5, qui la réemploient — **une seule fonction pour toute la TVA des documents**, jamais réécrite) :
   `repartir_au_plus_fort_reste(total, parts_exactes) -> Result<Vec<(K, Decimal)>, RefusPied>`, dans `pied.rs`.
   Contrat : l'appelant fournit les **parts exactes** (non arrondies) — la fonction ne divise pas, car les trois
   appelants calculent la part exacte autrement (ici `net_code × taux / 100` ; 88-3a `brut_code × tva_gross ÷ B` ;
   86-4a un prorata de HT par (compte, code) ; multiplier avant de diviser, en `Decimal`) ; chaque part est **tronquée
   au centime** (vers zéro) ; **contrat sur `total`** : `|total − Σ parts exactes| < 0,01` (ici `total` est la TVA du
   taux arrondie, à au plus un demi-centime de `net × taux / 100` ; pour 88-3a et 86-4a il lui est égal, à la précision de `Decimal` près), sinon
   `Err(RepartitionIncoherente)` ; l'écart `total − Σ parts tronquées` s'exprime en centimes entiers ; son signe *s* (celui de l'écart, non
   celui de `total` : des parts de signes mêlés peuvent donner un écart de signe contraire à `total`, ou un `total` nul
   et un écart non nul — ex. 1,010 ; −0,009 ; −0,009 ; 0,008 pour un `total` de 1,00 : tronquées, 1,01 ; 0 ; 0 ; 0, écart
   −0,01) ; une part est *candidate* quand sa part exacte moins sa part tronquée est de signe *s* (reste non nul) ; la
   valeur absolue de l'écart est **au plus** le nombre *p* de candidates (l'écart vaut la somme des restes plus
   `total − Σ parts exactes` ; chaque reste est de valeur absolue inférieure à un centime, et le second terme aussi, si
   bien que |écart| < *p* + 1 centime, donc |écart| ≤ *p* en centimes entiers ; *p* = 0 impose un écart nul), faute de quoi `Err(RepartitionIncoherente)` (jamais un `unwrap` ni un `unreachable!`,
   § *Pattern batch*) ; ces centimes, de signe *s*, vont un à un aux candidates de plus grand reste (valeur absolue de la
   part exacte moins celle de la part tronquée, soit |reste|), **égalité départagée par la clé croissante**
   (`K: Ord`) ; une part exacte nulle ne reçoit rien ; le résultat garde l'ordre d'entrée. La clé d'un code est un
   type `CleCode(Option<i64>)` dont l'ordre place `None` en dernier (l'ordre de `Option` met `None` en premier : un
   `K = Option<i64>` brut renverserait le départage décidé ici) ; la clé d'un compte est `i64` ; une clé (compte,
   code) est le couple. Tests : Σ des parts rendues = `total` et |`total` − Σ parts exactes| < 0,01 (propriété, générateur d'AC-2 ; en `per_rate` la TVA du taux est arrondie, Σ exacte ≠ `total` en général), chaque part dans [tronquée,
   tronquée + 0,01] si *s* est positif, dans [tronquée − 0,01, tronquée] s'il est négatif, départage par clé et `None` en dernier, les quatre codes de 0,05 à 10 %, une clé composée,
   l'exemple à signes mêlés ci-dessus (écart de signe contraire à `total`), un `total` nul à écart non nul, un code seul dont la TVA du taux est arrondie vers le haut (net 0,20 à 8,1 % :
   écart d'un centime pour *p* = 1, rendu `Ok` à 0,02), `Err` si l'écart dépasse *p* centimes, et `Err` si
   `|total − Σ parts exactes|` atteint 0,01.
   **Écart d'un code à son attendu base × taux** (pour que 85-4a ne fasse pas naître `VAT_AMOUNT_DEVIATION` sur un
   pied juste) : en `per_rate`, `|tva_code − line_vat_amount(net_code, taux)| ≤ 0,01` (propriété) ; en `per_line`, la
   somme des TVA de ligne peut s'écarter de `line_vat_amount(net_code, taux)` de plus d'un centime pour un code à
   nombreuses lignes (jusqu'à 0,005 par ligne) — relevé pour 85-4a (tolérance `tolerance_base_par_taux`), non
   corrigé ici : le pied ne change aucun montant d'une pièce `per_line`.
5. **AC-5** — Une ligne `gross` : `pied` appelle `pied_des_lignes_ttc(lignes_gross, regle)` ; jusqu'à la story 8.3,
   celle-ci rend `Err(RefusPied::TypeNonServi)` (le test fixe aussi que la règle lui est transmise, tel quel). Un pied sans ligne `gross` n'appelle pas la branche. Test qui fixe ce contrat (et
   que 8.3 réécrira).

### Le miroir SQL (kesh-db)

6. **AC-6** — Les expressions SQL du TTC des **factures** (`INVOICE_TTC_SUBQUERY_SQL`, `INVOICE_TTC_DERIVED_JOIN_SQL`,
   `INVOICE_TTC_DERIVED_SQL`) **et des avoirs** (`INVOICE_CREDITED_SUBQUERY_SQL`, `credit_note_ttc_derived_sql!`,
   `credit_note_ttc_sql!`, donc `INVOICE_CREDITED_DERIVED_JOIN_SQL` et `LIST_CREDIT_NOTES_SQL`) se branchent sur la règle
   de la pièce (`i.vat_rounding`, `cn.vat_rounding`) : `per_line` → forme actuelle, même résultat ; `per_rate` → somme
   par (pièce, taux) des montants, TVA arrondie **au taux**, puis somme, plus `rounding_amount`.
   ⚠️ **Forme** : les tables dérivées (`lt`, `cl_ttc`) agrègent `invoice_lines` / `credit_note_lines` **sans voir l'alias
   `i` ou `cn`** ; elles joignent donc l'en-tête pour lire la règle (ou portent les deux sommes — par ligne et par taux
   — et laissent l'expression extérieure choisir). Le calcul par taux exige **deux niveaux d'agrégation** (somme par
   (pièce, taux), puis par pièce), donc, pour les formes **jointes**, une table dérivée imbriquée (les formes
   scalaires ont aussi la forme (c) ci-dessous, sans dérivée).
   ⛔ **MariaDB (10.11, la version de `docker-compose.yml` et de la CI) n'accepte pas de référence à la requête
   extérieure dans une table dérivée** (pas de `LATERAL`) : les deux **formes scalaires corrélées**
   (`INVOICE_TTC_SUBQUERY_SQL`, `INVOICE_CREDITED_SUBQUERY_SQL`, corrélées à `i.id`) ne peuvent pas recevoir une table
   dérivée qui contiendrait `WHERE l.invoice_id = i.id`. Formes admises, à précédent dans le dépôt (tables dérivées
   imbriquées **non corrélées** de `UNPAID_FEES_JOIN_SQL`, `invoice_reminders.rs:87`) : (a) pour les jointures, une
   dérivée non corrélée `GROUP BY invoice_id, vat_rate` imbriquée dans `GROUP BY invoice_id` ; (b) pour les formes
   scalaires, la même dérivée non corrélée, la corrélation n'étant portée que par le `WHERE` de la sous-requête qui
   l'enveloppe (`… FROM (…) r WHERE r.invoice_id = i.id`), ou une réécriture de la forme scalaire sur la forme
   jointe. Le coût de (b) dépend de la poussée de la condition dans la dérivée (`split_materialized`, comme le note
   `reconciliation.rs:154`) : l'`EXPLAIN` le montre. La forme retenue s'écrit au Dev Agent Record, avec l'`EXPLAIN`
   d'une liste de factures, de la balance âgée **et du reste dû scalaire** (`amount_due_scalar_sql`,
   `invoice_settlements.rs:620`) avant/après (aucune lecture entière neuve de `invoice_lines` par facture lue).
   ⚠️ **Les formes scalaires existent précisément pour éviter la dérivée** : le doc-comment d'`amount_due_scalar_sql`
   (l. 612-619) consigne un `EXPLAIN` mesuré où les dérivées lisaient `credit_note_lines` en entier. La forme (b)
   ramène une dérivée non corrélée dans la forme scalaire : elle n'est admise que si l'`EXPLAIN` montre la condition
   poussée. **Forme (c), sans table dérivée, à éprouver à l'`EXPLAIN`** : `SELECT SUM(CASE WHEN l.id = (SELECT
   MIN(m.id) FROM invoice_lines m WHERE m.invoice_id = l.invoice_id AND m.vat_rate = l.vat_rate) THEN
   ROUND((SELECT SUM(n.line_total) FROM invoice_lines n WHERE n.invoice_id = l.invoice_id AND n.vat_rate = l.vat_rate)
   * l.vat_rate / 100, 2) ELSE 0 END) FROM invoice_lines l WHERE l.invoice_id = i.id` (la TVA du taux comptée sur la
   première ligne de chaque taux ; chaque sous-requête est une recherche d'index sur `invoice_id`, la seule référence
   extérieure est le `WHERE`). Ce n'est que le **terme de TVA** : l'expression `per_rate` complète est
   `COALESCE(SUM(l.line_total + CASE … END), 0) + i.rounding_amount`, sous le `CASE` sur `i.vat_rounding` (le
   `COALESCE` de la forme actuelle tient la pièce sans ligne, que `SUM` rendrait `NULL`). Si aucune des formes ne tient (lecture entière), le développement s'arrête et
   le dit au Dev Agent Record : il n'accepte pas la lecture entière. Une macro
   commune (comme `line_ttc_sql!`) évite d'écrire le calcul par taux à six endroits (DRY). Le test de parité
   `invoice_ttc_parity.rs` (et `invoice_amount_due_parity.rs`) est étendu aux deux règles (cas pseudo-aléatoires du
   même générateur qu'AC-2, Rust contre SQL), **avoirs compris**. Aucune projection de total ne contourne ces
   expressions (`grep` des `SUM(` sur `invoice_lines` et `credit_note_lines` hors de ces constantes : inventaire clos
   au Dev Agent Record).
7. **AC-7** — Lignes `gross` en SQL : aucune n'existe tant que 8.3 n'est pas livrée (refus en amont) ; l'expression
   les traite comme `net`. Un `debug_assert` n'a pas de sens dans du SQL : le contrat se tient par (a) le commentaire
   des constantes, qui nomme la story 8.3 comme celle qui étend le miroir, (b) le test de `pied` qui fixe le refus
   (AC-5) et (c) l'interface au fichier d'epic. Écrit à l'interface. **Forme à prévoir pour l'extension** : le terme de
   TVA par taux (forme (c) ou dérivée) est écrit **à un seul endroit** de la macro commune, et ses sous-requêtes
   portent le prédicat de type de ligne à un seul point d'insertion, parce que 88-3a le restreint aux lignes `net`
   (sous-groupe arrondi, C-3-12) et fait valoir `line_total` pour une ligne `gross` : l'extension ne doit pas obliger
   à réécrire le calcul par taux.

### Les consommateurs

8. **AC-8** — Tous les consommateurs *Rust* du Contexte (hors `purchase.rs`) passent par `pied` avec la règle de la
   pièce, les consommateurs SQL par le miroir d'AC-6 : PDF et QR (`invoice_pdf_service.rs` : le montant de la QR est
   `Pied.total` ; le récapitulatif du PDF vient de `par_taux` filtré aux taux > 0 ; `controler_la_capacite_du_pdf`
   calcule le pied tel que la validation le figera ; `kesh-qrbill/src/types.rs` : commentaire mis à jour), e-mail
   (`{amount}`), détail et aperçu d'un brouillon (`with_rounding_preview`), avoir (`credit_note_total_ttc`, PDF), solde
   du reste (`write_off_vat_shares` : prorata calculé sur le pied, par taux ; la ventilation par code est 85-5),
   validation (`validate_invoice` : `rounding_amount` calculé depuis `Pied.brut` en `ArrondiPied::Calcule`, montant
   minimum comparé à `Pied.total`). `write_off_vat_shares` (`vat.rs:227`) perd sa dépendance à
   `vat_breakdown_by_rate` : il reçoit le `par_taux` du pied (taux > 0) et le total figé, même prorata, mêmes
   arrondis ; 85-5 le refond ensuite par code. **Anciens helpers** : `invoice_total_ttc_rounded` et
   `vat_breakdown_by_rate` sont retirés (`accounting/mod.rs` n'en réexporte aucun : `pub use vat::{line_vat_amount, vat_from_gross}`, l. 48 ; les
   appels sont qualifiés `kesh_core::accounting::vat::…`) ; `invoice_rounding` devient privé à `pied` ; `invoice_total_ttc` reste, **réservé au calcul par ligne des
   factures fournisseur** (`purchase.rs`, C-3-7) et renommé en conséquence (une seule définition du total des
   *documents clients*). **Aucun montant d'une pièce `per_line` ne change** : la suite existante reste verte sans
   modification de ses attentes (sauf les tests qui fixent les helpers retirés, réécrits sur `pied`).
9. **AC-9** — **Choix de la règle à la création** : toute facture créée après la livraison reçoit
   `vat_rounding = 'per_rate'` ; un brouillon existant (créé avant, `per_line`) le garde jusqu'à sa validation et
   au-delà, y compris après un retour en brouillon (C-3-2) ; un avoir prend la règle de sa facture (la **copie** est
   posée par 85-2 dans `create_credit_note`, les lectures par cette story ; 85-5 en bâtit les tests de diminution).
   **Site unique de choix** : la constante `VatRounding::POUR_UNE_PIECE_NEUVE` (kesh-core). `invoices::create`
   (`invoices.rs:777`, `INSERT` l. 843) reste l'**unique** chemin d'`INSERT INTO invoices` de production — relevé au
   `grep` : aucune duplication ni conversion de facture n'existe dans le code — et écrit, comme le fixe 85-2 (AC-9 :
   « les `INSERT` écrivent les colonnes neuves avec la valeur portée par les structures `New…` »), la valeur du champ
   `NewInvoice.vat_rounding`. 85-3 ne change pas ce contrat (C-3-9) : elle fait passer la constante par **tous les
   appelants de production** — la route `POST /api/v1/invoices` (`routes/invoices.rs:898`) et `kesh-seed`
   (`pieges.rs:571`) —, et le doc-comment de `NewInvoice.vat_rounding` dit qu'une création neuve (factures
   récurrentes, import de ventes par l'API) y passe la constante ; les fixtures qui attendent un total existant
   passent `VatRounding::PerLine` **explicitement**, les tests de `backup.rs` (l. 2626) gardent la valeur qu'ils
   relisent. Test : la route crée une facture `per_rate` ; un test de garde (lecture du source, comme les gardes de
   textes du dépôt) rougit si un fichier de production hors des deux appelants nommés construit `NewInvoice` avec
   `VatRounding::PerLine` ; il lit chaque fichier **jusqu'au premier `#[cfg(test)]` en colonne 0** (précédent :
   `backup.rs:2456-2461`, mais sans son `trim()` : un `#[cfg(test)]` indenté, méthode d'aide d'un `impl` comme
   `invoice_email.rs:1074`, couperait la lecture avant des centaines de lignes de production), porte une **sonde
   positive** (il retrouve `VatRounding::POUR_UNE_PIECE_NEUVE` chez les deux appelants nommés, sans quoi il échoue :
   un garde qui ne lit rien ne rougit jamais) et
   ignore `tests/` : les `mod tests` de `invoices.rs` et de `backup.rs` construisent `NewInvoice` en `PerLine`
   explicite, ce qui n'est pas du code de production. Aucune route ne modifie
   `vat_rounding` d'une pièce existante (`PUT` d'un brouillon compris) : test. L'audit de la création et de la
   validation porte `vatRounding` (instantané des champs, 85-2).
10. **AC-10** — Exposition en lecture : `footer` sur `GET /api/v1/invoices/{id}` et `GET /api/v1/credit-notes/{id}`
    (`net`, `vatByRate: [{rate, net, vat, gross}]`, `gross`, `rounding`, `total` — les noms partagés du fichier
    d'epic) et `vatRounding` **sur la pièce elle-même** (facture et avoir, à côté de `footer`, comme le fixe le fichier
    d'epic : « `vatRounding` … sur la facture (lecture) ») ; brouillon :
    arrondi calculé, pièce émise : arrondi figé. `docs/api-external.md` mis à jour (champ neuf, règle par pièce).
    Les totaux existants des réponses (`totalTtc`…) restent, égaux à `footer.total` ; le champ `vatBreakdown` (#151) reste
    aussi, **calculé depuis la même source** (`par_taux` filtré aux taux > 0), jamais par un second calcul. Aucune
    route neuve : RBAC et société inchangés (test : `footer` d'une pièce d'une autre société, 404 comme aujourd'hui).

### Les écritures et les rapports

11. **AC-11** — **Écriture de vente et contre-passation.** `generate_invoice_journal_lines` prend la TVA **par taux du
    pied** (`par_taux`, règle de la pièce — un paramètre de plus), non plus `Σ line_vat_amount` : le débit créance
    vaut `Pied.brut` et chaque ligne de TVA la TVA du taux, de sorte que l'écriture **s'équilibre et reste égale au
    pied** pour les deux règles. **L'avoir n'a pas de paramètre de plus** : après 85-1, `generate_credit_note_journal_lines`
    ne calcule plus la TVA, il contre-passe les `SaleVatLine` lues sur la vente (85-1 AC-3 : crédit de créance =
    `total_ht + total_vat`, `total_vat` = somme de `expected`) ; sa TVA vient donc du seul `expected`
    (projection ci-dessous, règle de la facture), et `credit_note_emits_vat` lit `expected` ou disparaît. **Site unique** : la fonction partagée du C-1-8 de 85-1 (« la TVA
    attendue par taux », qui remplace déjà `credit_note_vat_by_rate` et la boucle de `generate_invoice_journal_lines`)
    devient une **projection du pied** — `par_taux` de la règle de la pièce, **taux et TVA strictement positifs**,
    itéré par taux **croissant** (ordre de l'écriture et du lecteur positionnel de 85-1 ; `par_taux` est trié
    décroissant, AC-3) — ou disparaît au profit de cette projection ; aucune seconde agrégation ne subsiste. ⛔ **Le
    paramètre `expected` de `sale_vat_lines` (85-1, avoir et solde) vient de cette projection, avec la règle de la
    facture** (`invoices.vat_rounding`) : calculé par ligne sur une facture `per_rate`, il ne retrouverait pas la TVA
    de l'écriture de vente, et **tout avoir et tout solde d'une facture neuve** finirait en `409 SALE_VAT_NOT_FOUND`.
    Test : avoir et solde d'une facture `per_rate` dont la TVA par taux diffère d'un centime de la somme par ligne
    — émis sans refus (M6). La forme de l'écriture (une ligne de TVA par taux, ordre des taux, produits par compte, ligne
    d'arrondi en dernier) **ne change pas** : c'est l'écriture des années non servies (C-0-4) et des pièces non codées,
    que 85-4a laisse telle quelle, et celle de **tous** les documents entre 85-3 et 85-4a. Pour une pièce `per_line`,
    l'écriture est identique (test sur les totaux d'or). Le test de parité d'`invoice_ttc_parity.rs` garde sa quatrième
    voie (débit créance) sur les deux règles. 85-4a remplace la forme pour les années servies et lit `par_code` ; 85-3
    n'écrit aucune ligne codée.
12. **AC-12** — **Sans objet** (C-3-14 ; numéro gardé, d'autres fiches citent les AC suivants). Le rapport de TVA
    dérivé des factures (`kesh-report/src/vat_report.rs`, route `/api/v1/reports/vat`, sa *réconciliation TVA due*) est
    **retiré par la story 83-6** (Epic 83, à livrer avant 85-3 ; `ready-for-dev` à la passe P6) ; le décompte lit le grand livre codé et ne
    calcule rien depuis `invoice_lines`. Étape 0 du développement : `ls crates/kesh-report/src/vat_report.rs` ne
    trouve rien et `grep -rn "vat_report" crates/ --include=*.rs` ne rend que des commentaires historiques ; si le
    fichier existe encore, **la dépendance (83-6) n'est pas tenue : le développement s'arrête et le dit**, il ne
    réécrit pas l'ancienne règle d'AC-12 (une pièce `per_rate` y annoncerait un faux écart de quelques centimes).
13. **AC-13** — **Avoir** : `credit_notes.vat_rounding` (copié de la facture par 85-2) est lu par le total de l'avoir
    (Rust et SQL) ; un avoir total d'une facture `per_rate` éteint exactement son total (reste dû nul), test E2E et de
    parité.

### Tests prescrits (AC-14)

- **Totaux d'or** : une fixture peuplée **avant** la livraison (factures `per_line` validées, payées, avec avoir,
  arrondi à 5 centimes, deux taux, ligne à 0 %) dont les totaux, restes dus, QR et écritures sont relevés puis
  rejoués après : aucun écart (AC-2, AC-8, AC-11).
- **Table de vecteurs commune** : `crates/kesh-core/tests/fixtures/pied-vecteurs.json` (lignes, règle, arrondi →
  pied attendu ; **chaque ligne porte `type_prix`** — `net` par défaut — **et `compte_id`**, pour que 88-3a y ajoute
  ses vecteurs `gross` et mixtes sans changer le format que lit 85-4b), lue par un test Rust de `pied` et, dans 85-4b, par le test Vitest du miroir frontal ; au moins
  vingt cas (deux règles, plusieurs taux, deux codes au même taux, quatre codes au même taux (le cas du reste négatif
  de l'écart donné à un seul code), taux 0, arrondi à 5 centimes positif et négatif, au moins une ligne à
  demi-centime (`line_total` à quatre décimales, M7)).
- Propriété `per_line_identique_a_l_ancien_calcul` (AC-2, oracle figé), cas `per_rate` chiffrés (AC-3), répartition par code
  (AC-4 : somme des parts rendues = TVA du taux, départage), branche `gross` refusée (AC-5).
- Fonction de répartition générique (AC-4) : propriétés, départage par clé et `None` en dernier, clé composée,
  refus `RepartitionIncoherente`, écart du code à l'attendu en `per_rate`.
- Parité SQL deux règles, factures **et avoirs** (AC-6) ; écriture de vente et de contre-passation équilibrées et
  égales au pied (AC-11) ; total d'une facture `per_line` existante inchangé après livraison (totaux d'or).
- E2E : une facture neuve à deux lignes au même taux dont l'arrondi par taux diffère de l'arrondi par ligne —
  `footer`, QR, reste dû et balance âgée égaux.
- **Mutations** : (M1) arrondir par ligne en `per_rate` → les cas chiffrés rougissent ; (M2) arrondir par taux en
  `per_line` → la propriété AC-2 rougit ; (M3) oublier la règle dans le miroir SQL → la parité rougit ; (M4) donner
  l'écart de répartition à un seul code → tests de départage et de non-négativité rouges ; (M5) laisser
  `generate_invoice_journal_lines` sur `Σ line_vat_amount` → parité à quatre voies et équilibre rouges ; (M6) laisser
  la fonction C-1-8 (85-1) par ligne → l'avoir et le solde d'une facture `per_rate` rougissent en
  `409 SALE_VAT_NOT_FOUND` (AC-11) ; (M7) arrondir `line_total` au centime avant l'agrégation du pied → la propriété d'AC-2
  (quatre décimales) **et** un cas à demi-centime des vecteurs fixes (au moins un dans `pied-vecteurs.json`, pour
  que la protection ne dépende pas du générateur) rougissent.

## Tâches

- [x] T0 — Relever les totaux d'or (AC-14) **avant** tout changement de code.
- [x] T1 — Tests d'abord (AC-14).
- [x] T2 — `pied.rs`, types, branche `gross` déclarée (avec la règle), fusion par taux, fonction générique de
  répartition au plus fort reste (AC-4).
- [x] T3 — Miroir SQL (factures et avoirs) et parité.
- [x] T4 — Consommateurs Rust, générateurs d'écritures (AC-11), retrait des anciens helpers, choix de la règle à la
  création. Étape 0 : vérifier que 83-6 a retiré `vat_report.rs` (AC-12).
- [x] T5 — `footer` en lecture, `docs/api-external.md`, manuel FR (`.tex`, jamais le PDF : une phrase au chapitre de
  la facturation — la TVA d'une pièce neuve s'arrondit par taux, celle d'une pièce existante ne change pas).
- [x] T6 — Dev Agent Record : signature retenue (reportée à l'interface du fichier d'epic), inventaires clos
  (consommateurs, `SUM(`, sites de création), forme SQL retenue, `EXPLAIN`.

## Dépendances

- **85-2** : enums `PriceType`, `VatRounding` ; colonnes `invoices.vat_rounding`, `credit_notes.vat_rounding`,
  `price_type` des lignes.
- **85-1** (à livrer avant 85-3, `backlog` à la passe P6) : fonction partagée C-1-8 et lecteur `sale_vat_lines(expected)`, que l'AC-11 porte
  au pied.
- **83-6** (Epic 83, à livrer avant 85-3 ; `ready-for-dev` à la passe P6) : retire `vat_report.rs` et ses routes (AC-12 sans objet, C-3-14).
- Attendu par **85-4a** (montants des lignes codées : `par_code`), **88-3a** (réemploie `repartir_au_plus_fort_reste`,
  ajoute le paramètre `regle` déjà posé ici à `pied_des_lignes_ttc`), **86-4a** (`ventiler_tva_comprise` réemploie la
  même fonction), **85-4b** (le pied à l'écran, non recalculé à
  part — par une route de prévisualisation ou un miroir frontal tenu par des vecteurs de test communs, décision de
  85-4b), **85-5** (avoir : règle de la facture ; solde : prorata sur le pied), **85-6** (PDF), **8.3 de l'Epic 88**
  (implémente `pied_des_lignes_ttc` et étend le miroir SQL ; aucune migration).

## Dev Notes

- Modules : `kesh-core` (pied), `kesh-db` (miroir SQL, validation, générateurs d'écritures, avoir, solde,
  rapprochement), `kesh-api` (routes consommatrices, `footer`), `kesh-qrbill` (un commentaire), `kesh-report`
  (balance âgée par les constantes ; l'ancien rapport de TVA est retiré par 83-6). **Cinq modules** (`kesh-report` ne
  change que par ses tests de parité, via les constantes) : la dérogation ci-dessous s'applique.
- Aucun contrôle visible neuf : pas de capture d'écran (le pied à l'écran est 85-4b, le PDF 85-6). Pas de migration.
  Le calcul du total n'ajoute aucune route : RBAC et société inchangés.
- L'arrondi aux 5 centimes est un arrondi **commercial** du total à payer (écart porté au compte d'arrondi, existant) :
  il n'entre pas dans la TVA, qui reste celle des taux (art. 26 LTVA : taux et montant de l'impôt par taux, montrés
  au pied). L'arrondi de la TVA au centime par taux est celui de la décision du 2026-12-06.
- Le module `vat.rs` porte l'interdit DC7 : le doc-comment est réécrit (« par ligne pour `per_line` ; par taux pour
  `per_rate`, décision du 2026-12-06 ») ; ne jamais laisser une affirmation contraire au code.

### Dérogation à la règle de splitting

La story touche cinq modules, mais un seul changement : remplacer une définition (le TTC) par une autre (le pied) chez
tous ses lecteurs. La scinder laisserait deux définitions du montant dû coexister d'une story à l'autre — l'écran et la
QR divergeraient. Risque accepté ; la revue de code relit chaque consommateur contre la parité.

## Choix autonomes et questions produit

- **C-3-1** — Répartition par code au **plus fort reste** (AC-4) : déterministe, la TVA du taux (celle du pied,
  légale) reste exacte, aucune part n'est négative. *Révisé à la validation P1* : le premier choix — tout l'écart au
  code de plus grand net — pouvait rendre une part négative (quatre petits codes au même taux), donc une ligne de TVA
  refusée par la base. Réversible tant qu'aucune écriture codée (85-4a) n'est livrée.
- **C-3-2** — Un brouillon existant (`per_line`) garde sa règle à la validation, et après un retour en brouillon d'une
  pièce validée : la changer ferait bouger le total que l'utilisateur a vu ou celui d'une pièce émise ; toute création
  neuve (`invoices::create`) est `per_rate`. Aucune duplication de facture n'existe aujourd'hui.
- **C-3-3** — La règle s'expose (`vatRounding`) pour que les intégrations sachent recalculer.
- **C-3-4** — Arrondi « demi vers le haut » (`MidpointAwayFromZero`), comme `line_vat_amount` et `ROUND` de MariaDB.
- **C-3-5** — Les factures fournisseur ne passent pas par ce pied : leur TVA est **facturée** et saisie (85-7a), pas
  calculée par Kesh ; `purchase_invoice_totals` reste leur définition.
- **C-3-6** — Générateur pseudo-aléatoire déterministe écrit dans les tests (congruentiel linéaire, graine fixe
  affichée à l'échec), plutôt qu'une dépendance de test (`proptest`) : aucune n'existe dans les crates concernés, et une
  dépendance neuve se discute à part. Réversible (le test change de source de cas, pas d'assertion).
- **C-3-7** — `invoice_total_ttc` n'est pas retiré : `purchase.rs` s'en sert et sa règle (par ligne) est celle des
  factures fournisseur (C-3-5). Il est renommé pour dire ce qu'il est et son doc-comment cesse de se dire « LA
  définition du montant dû ». Alternative écartée : recopier trois lignes dans `purchase.rs` (deux définitions du même
  calcul).
- **C-3-8** — Les consommateurs qui n'affichent que les taux positifs (`footer.vatByRate`, PDF) filtrent eux-mêmes ;
  `par_taux` reste complet, taux 0 compris (AC-3), pour que 85-4a et 85-5 trouvent chaque code.
- **C-3-9** — *Validation P2.* Le choix de la règle passe par le champ `NewInvoice.vat_rounding` que 85-2 fait
  écrire par l'`INSERT`, les appelants de production y passant `VatRounding::POUR_UNE_PIECE_NEUVE` (AC-9). La P1
  disait la constante « lue dans `invoices::create` » tout en faisant passer les fixtures par le champ : deux sources
  pour une valeur. Alternative écartée : `Option<VatRounding>` (`None` = constante), qui change le type posé par 85-2
  et donne deux sémantiques au champ. Réversible (un appelant de plus à changer).
- **C-3-10** — *Validation P2.* `LignePied` porte `compte_id` dès 85-3 et `pied` fusionne par taux les résultats des
  branches `net` et `gross` (AC-1) : sans cela, la story 8.3, qui répartit la TVA extraite « sur les bases par
  (compte, code) » (interface du fichier d'epic), devrait changer la signature qu'elle doit reprendre telle quelle.
  Réversible tant que 8.3 n'est pas développée. *Complété à la validation P5 (C-3-12)* : le résultat des deux branches
  se fusionne en deux sous-groupes arrondis chacun, non en une TVA unique par taux.
- **C-3-11** — *Validation P3.* L'avoir ne reçoit pas de paramètre `par_taux` (AC-11) : depuis 85-1 son générateur
  contre-passe les lignes lues sur la vente et ne calcule plus de TVA ; le seul site de calcul est `expected`.
  Alternative écartée : un second calcul par le pied dans le générateur de l'avoir (deux sources de la TVA de
  l'avoir). Réversible.
- **C-3-12** — *Validation P5 (intégration de la reprise, point 6 : 88-3a C-3a-1, C-3a-2).* `pied_des_lignes_ttc` reçoit
  la règle de la pièce (`regle: VatRounding`), parce que l'extraction du TTC en dépend (par ligne ou une fois par
  taux) ; et la pièce mêlant des lignes HT et TTC au même taux se fusionne en **deux sous-groupes par taux, chacun
  arrondi au centime, puis sommés**. Alternative écartée : une seule TVA par taux sur l'ensemble
  (`round(Σ net × t/100 + Σ brut × t/(100+t))`), qui ne laisse pas écrire un brut au centime pour la part HT. Le motif
  « centime par taux » de la décision du 2026-12-06 reste tenu : chaque sous-groupe d'un taux est arrondi une fois.
  Tranche l'ex-Q-3-1 (la P2 la renvoyait à 8.3). Écart à l'interface du fichier d'epic (§ *Interface avec l'Epic 88*, ligne de la
  fonction pure) : à compléter par la mention de la règle et des deux sous-groupes ; l'orchestrateur le porte.
  Réversible tant que 8.3 n'est pas développée.
- **C-3-13** — *Validation P5 (point 10 : 88-3a P1, 86-4 P1).* La répartition au plus fort reste est une fonction
  exposée et générique (`repartir_au_plus_fort_reste`, AC-4), non un détail de `pied` : 88-3a (codes et comptes de la
  TVA extraite) et 86-4a (`ventiler_tva_comprise`, clé (compte, code)) la réemploient. Elle reçoit des **parts
  exactes** plutôt que des poids, parce que les trois appelants ne calculent pas la part exacte de la même façon ;
  `None` en dernier par un type de clé dédié, parce que l'ordre de `Option` fait le contraire. Alternative écartée :
  trois répartitions (une par appelant) — la divergence des départages ferait écrire des centimes différents pour la
  même pièce. Réversible tant qu'aucun appelant n'est développé.
- **C-3-14** — *Validation P5 (point 10, seconde moitié).* AC-12 (rapport de TVA dérivé des factures) est **sans
  objet** : la story 83-6 retire `vat_report.rs`, ses routes et ses tests, et le décompte (83-1a/1b) lit le grand
  livre. Le numéro est gardé, l'étape 0 vérifie le retrait ; si le fichier existe encore, le développement
  s'arrête. Alternative écartée : garder l'AC conditionnel (« si le rapport existe encore, le recoller aux pièces
  `per_rate` ») — du code écrit pour un rapport que la même release retire.
- **C-3-15** — *Développement, étape 0.* La story 85-1, dont l'AC-11 porte la fonction C-1-8 et le lecteur
  `sale_vat_lines(expected)`, n'était pas fusionnée dans `epic/tva-5-documents` (statut `review`, revue P2 sans rien
  au-dessus de LOW). Elle est fusionnée dans la branche de la story (f59084c28), sans conflit de texte, plutôt que
  d'arrêter le développement ou de réécrire sa fonction ici. Raccord : `tests/sale_vat_lines.rs` complété des champs
  de 85-2. La fusion de 85-1 dans l'epic, par l'orchestrateur, n'en sera pas gênée (mêmes commits). Réversible.
- **C-3-16** — *Développement.* Une ligne de montant nul ne crée pas d'entrée au pied (AC-3) : l'ancien
  récapitulatif montrait une ligne « TVA x % : 0.00 » pour un taux dont toutes les lignes chiffrées valent zéro ; le
  pied ne la montre plus. Seul écart visible au récapitulatif d'une pièce `per_line` (aucun montant ne change) ; la
  propriété d'AC-2 compare l'ancien récapitulatif privé de ces entrées à base nulle, et le dit. Alternative écartée :
  garder une entrée par taux même à base nulle (contraire à l'AC-3, et 85-4a trouverait des codes vides).
- **C-3-17** — *Développement.* `totalTtc` d'un **brouillon** reste le brut (`footer.gross`), comme le contrat de la
  25-4-c4-b (l'aperçu d'arrondi n'y entre pas, la fiche l'additionne en « estimé ») ; `footer.rounding` et
  `footer.total` portent l'aperçu. Pour une pièce émise, `totalTtc = footer.total` (AC-10). Alternative écartée :
  `totalTtc` d'un brouillon égal à `footer.total`, qui ferait compter l'arrondi deux fois à l'écran actuel.
- **C-3-18** — *Développement.* Les consommateurs `kesh-db` et `kesh-api` passent par trois fonctions de
  `repositories::invoices` : `pied_de_facture` (règle et arrondi figé de la facture), `pied_d_avoir` (règle et arrondi
  de l'avoir), `pied_des_lignes` (lignes converties, règle et arrondi donnés) ; un refus du pied y devient
  `DbError::Invariant` (500) — `gross` est refusé en amont et la répartition ne refuse pas sur des montants de base.
  `InvoiceResponse::from_parts`, `CreditNoteResponse::from_parts` et `build_invoice_vars` rendent donc un `Result`.
- **C-3-19** — *Développement.* La fonction C-1-8 (`vat::expected_vat_by_rate`) **disparaît** au profit de la
  projection `Pied::tva_attendue_par_taux` (option ouverte par l'AC-11) ; ses trois sites (générateur de la vente,
  avoir, solde) appellent le pied avec la règle de la facture.
- **C-3-20** — *Développement.* Miroir SQL : la **forme (c)** pour les six formes, par trois macros
  (`meme_groupe_tva_sql!` — point d'insertion unique du prédicat de type pour 88-3a —, `tva_par_taux_sql!`,
  `line_ttc_selon_regle_sql!`) ; les dérivées `lt` et `cl_ttc` joignent l'en-tête (`h`, `hc`) pour lire la règle et
  gardent une seule colonne `ttc`, si bien que `INVOICE_TTC_DERIVED_SQL`, `INVOICE_AMOUNT_DUE_DERIVED_SQL` et
  `credit_note_ttc_sql!` ne changent pas. `EXPLAIN` au Dev Agent Record.
- **C-3-21** — *Développement.* `Pied::avec_arrondi` recalcule l'arrondi d'un pied déjà calculé (aperçu d'un
  brouillon) : l'arrondi aux 5 centimes reste privé au module (`arrondi_5_centimes`, ex-`invoice_rounding`).
- **C-3-22** — *Développement.* Le générateur d'AC-2 vit dans `kesh-core/src/accounting/pied_generateur.rs`
  (`cfg(test)` ou fonctionnalité `test-support`), partagé par les tests de `kesh-core` et la parité SQL de `kesh-db`
  (« le même générateur qu'AC-2 ») ; `kesh-db` l'active en dépendance de développement (aucune dépendance neuve).
- **C-3-23** — *Développement.* Le garde d'AC-9 (`kesh-db/tests/pied_regle_des_pieces_neuves.rs`) est plus strict
  que la fiche : toute construction `NewInvoice {` de production doit porter `POUR_UNE_PIECE_NEUVE`, si bien qu'un
  `Default::default()` (règle `per_line` par défaut) rougit aussi, non seulement un `PerLine` explicite.
- **C-3-24** — *Développement.* Manuel : la règle s'écrit au § « Le total arrondi à 5 centimes », marqueur `% R469`
  (le plus grand marqueur du manuel FR était R468), ligne ajoutée à l'inventaire `77-1a-inventaire-regles.md`. Une
  autre story de l'epic qui prendrait R469 en parallèle se départagera à l'intégration.
- **C-3-25** — *Développement.* Le spécimen de l'e-mail d'essai (`email_test/specimen.rs`) calcule son total par le
  pied d'une pièce neuve (`POUR_UNE_PIECE_NEUVE`) ; ses deux lignes donnent le même total par ligne et par taux.
- **C-3-26** — *Développement.* `vat::invoice_total_ttc` devient `vat::total_ttc_par_ligne`, réservé aux factures
  fournisseur (C-3-7) ; `invoice_total_ttc_rounded`, `VatRateBreakdown`, `vat_breakdown_by_rate`, `invoice_rounding`
  et `expected_vat_by_rate` sont retirés ; `write_off_vat_shares` reçoit le `par_taux` du pied.

- **C-3-27** — *Développement (gate complet) ; corrigé à la revue de code P1 (L1).* Une ligne `gross` n'a pas de
  pied jusqu'à la story 8.3. **Aucun chemin de production ne l'écrit** : aucune route n'expose `priceType`
  (`routes/invoices.rs` et `routes/products.rs` posent `price_type: Default::default()`), `kesh-seed` non plus ; le
  refus nommé `PRICE_TYPE_NOT_SERVED` n'existe pas encore, il viendra avec le champ (story 85-4a, qui doit couvrir
  tout chemin d'entrée : ligne saisie et type copié de l'article). Si une telle ligne arrivait en base (dépôt
  appelé directement), la validation, l'avoir, mais aussi le détail de la pièce (`GET`), son PDF et l'e-mail
  répondraient en `DbError::Invariant` (500), sans rien écrire ; le 500 est accepté jusqu'à 85-4a et 8.3, l'état
  étant inatteignable. Le test de 85-2
  (`vat_documents_repositories.rs`) qui validait une facture `gross` au dépôt fixe désormais ce refus, puis repasse
  les lignes en `net` pour la validation et l'avoir ; la copie du type `gross` sur l'avoir se testera avec 8.3.
- **C-3-28** — *Développement (gate complet).* Les tests de montée (`migrations_upgrade_path.rs`) qui mesurent un
  total **avant** la migration de 85-2 le font par les formes SQL d'avant la règle par pièce, figées dans le test
  (`TTC_AVANT_85_3`, `AVOIR_AVANT_85_3`) : `vat_rounding` n'existe pas sur ce schéma. L'égalité « avant = après »
  reste la preuve qu'aucun montant d'une pièce existante ne change.
- **C-3-29** — *Revue de code P1 (M1), décision de l'orchestrateur.* La clé (compte, code) est portée dans le
  résultat dès 85-3 : `CodePied { compte_id, code_id, net, tva }` ; dans un taux, la répartition se fait par couple
  (compte, code) — somme des TVA de ligne du couple en `per_line`, plus fort reste sur les couples en `per_rate`
  (clé `ClePart = (CleCode, CleCode)`, compte puis code, `None` en dernier pour chacun) — et `pied` fusionne les
  sous-groupes HT et TTC sur le couple, non plus sur le code seul. Motif : 85-4a crédite une base par (compte, code)
  et 8.3 répartit la TVA extraite sur ces bases ; la signature que 8.3 reprend telle quelle doit donc déjà les
  exprimer. Interface à reporter au fichier d'epic (par l'orchestrateur) : « `TauxPied.par_code` : une part par
  (compte, code) — `CodePied { compte_id: Option<i64>, code_id: Option<i64>, net, tva }`, triée par compte puis code,
  `None` en dernier ; `pied` fusionne les deux sous-groupes d'un taux sur ce couple ». Le compte est celui de
  `LignePied::compte_id` : effectif (défaut résolu) dans le générateur d'écriture, tel que porté par la ligne
  ailleurs. Aucun montant de taux ni de total ne change ; seuls les `par_code` se découpent. Vecteurs communs
  régénérés (couple dans chaque part, cas `deux_comptes_meme_code` ajouté, 38 cas) ; générateur d'AC-2 étendu aux
  comptes 3000, 3200 et aucun. Alternative écartée : laisser 8.3 étendre `CodePied` (option b de la revue).

## Recontrôle à l'étape 0 du développement

Écrit à la passe P8, la dernière permise (plafond de huit) : la remédiation de la P8 n'a été relue par aucune passe.
Avant toute ligne de code, relire et citer au Change Log :

- **AC-4, contrat de `repartir_au_plus_fort_reste`** : `|total − Σ parts exactes| < 0,01`, borne |écart| ≤ *p* (et non
  « strictement inférieure »), refus au-delà. Recompter sur trois cas à la main avant d'écrire la fonction : un code
  seul arrondi vers le haut (net 0,20 à 8,1 % → 0,02, `Ok`), l'exemple à signes mêlés de l'AC-4 (écart −0,01, `Ok`),
  un `total` à 0,01 ou plus de la somme exacte (`Err`). La propriété « Σ des parts rendues = `total` » (et non « Σ exacte = `total` », fausse en `per_rate` : 0,0162 contre 0,02)
  sur le générateur d'AC-2 doit passer en `per_rate` sans aucun `Err`.
- **AC-4, premier paragraphe** : « de 0 à n centimes pour n codes » (la TVA du taux est arrondie).
- **Fiches 88-3a et 86-4a** (hors de cette fiche) : si elles recopient la borne « strictement inférieure » ou la règle
  « de même signe que `total` », les aligner sur l'AC-4 ; elles réemploient la fonction, non sa rédaction.
- Les mentions datées « à la passe P6 » (Contexte, AC-12, Dépendances) : statuts de 83-6 et 85-1 relus au registre.

## Dev Agent Record

### Signature retenue (reportée à l'interface du fichier d'epic)

`crates/kesh-core/src/accounting/pied.rs` : `pied(lignes: &[LignePied], regle: VatRounding, arrondi_5ct: ArrondiPied)
-> Result<Pied, RefusPied>` ; `pied_des_lignes_ttc(lignes: &[LignePied], regle: VatRounding) -> Result<Vec<TauxPied>,
RefusPied>` (rend `TypeNonServi`) ; `repartir_au_plus_fort_reste<K: Ord + Clone>(total, parts_exactes: &[(K, Decimal)])
-> Result<Vec<(K, Decimal)>, RefusPied>` ; types `LignePied { montant, taux, code_id, compte_id, type_prix }`
(constructeur `LignePied::net`), `TauxPied { taux, net, tva, brut, par_code }`, `CodePied { compte_id, code_id, net, tva }` (une part par (compte,
code), C-3-29, clé `ClePart`),
`Pied { net, par_taux, brut, arrondi, total }` (`taux_positifs`, `tva_attendue_par_taux`, `avec_arrondi`),
`ArrondiPied::{Calcule { actif }, Fige(Decimal)}`, `RefusPied::{TypeNonServi, RepartitionIncoherente}`, `CleCode`,
`VatRounding::POUR_UNE_PIECE_NEUVE`. Noms définitifs ceux de la fiche. Interface du fichier d'epic complétée
(§ *Interface avec l'Epic 88*, « Signature livrée par 85-3 »).

### Forme SQL retenue et `EXPLAIN`

Forme (c) pour les six formes (C-3-20) ; les deux dérivées (`lt`, `cl_ttc`) joignent l'en-tête de la pièce. `EXPLAIN`
relevé par `crates/kesh-db/tests/pied_explain.rs` (`#[ignore]`, 120 factures de 4 lignes, moitié `per_rate`) : voir
« Gates » ci-dessous.

### Inventaires clos

- **Consommateurs Rust du total** (grep `invoice_total_ttc|invoice_total_ttc_rounded|vat_breakdown_by_rate|
  invoice_rounding|expected_vat_by_rate` hors tests, rendu vide après la story) : `routes/invoices.rs` (`from_parts`,
  aperçu d'arrondi, contrôle de capacité à la validation), `routes/credit_notes.rs` (détail, `POST`, PDF),
  `routes/invoice_pdf_service.rs` (QR, récapitulatif, capacité), `routes/invoice_email.rs` (`{amount}`, rappels),
  `routes/email_test/specimen.rs`, `kesh-db` `invoices.rs` (validation, générateur de la vente), `credit_notes.rs`
  (TVA attendue de l'avoir), `invoice_settlements_write.rs` (solde : total et TVA attendue, prorata). Restent hors
  pied, par décision : `purchase.rs` (`total_ttc_par_ligne`, C-3-5, C-3-7).
- **`SUM(` sur `invoice_lines` / `credit_note_lines`** (relevé sur le code de production de tous les fichiers qui
  nomment ces tables, avant le premier `#[cfg(test)]`) : seules les constantes et macros du miroir
  (`invoices.rs` l. 300-370, `invoice_settlements.rs` l. 66-145). Aucune autre projection de total.
- **Sites de création de facture** (`NewInvoice {` en production) : `routes/invoices.rs` (route de création) et
  `kesh-seed/src/pieges.rs`, tous deux en `POUR_UNE_PIECE_NEUVE` ; tenu par le garde
  `kesh-db/tests/pied_regle_des_pieces_neuves.rs` (sonde positive sur les deux).
- **Chemins d'écriture** : la validation (`create_in_tx`), l'avoir et le solde passent toujours par
  `journal_entries::create_in_tx` ; la story ne change que les montants de TVA par taux, non le chemin (gels tenus).

### Tests ajoutés (de `5f855cad0` à la tête de la story)

`kesh-core` : `pied_tests.rs` (17 tests : propriété `per_line_identique_a_l_ancien_calcul` contre l'oracle figé,
2 000 pièces ; propriété `per_rate` des taux et des codes ; cas chiffrés ; forme de `par_taux` ; branche TTC ;
arrondi ; répartition — 9 tests dont la propriété sur le générateur ; table de vecteurs commune, 36 cas),
`pied-vecteurs.json` (attendus d'un oracle Python indépendant, script hors dépôt `kesh-gate-logs/…/tools/e853/
vecteurs.py`), tests de `vat.rs` réécrits sur le pied. `kesh-db` : `pied_totaux_d_or.rs` (totaux d'or relevés à T0,
avoir et solde `per_rate` sans refus), `invoice_ttc_parity.rs::parite_des_deux_regles_sur_le_generateur` (48 pièces,
deux règles, factures et avoirs, quatre voies, reste dû scalaire et joint), `pied_regle_des_pieces_neuves.rs` (garde de
source), `pied_explain.rs` (relevé), `invoices::tests::gen_lines_per_rate_takes_the_vat_of_the_rate`. `kesh-api` :
`invoice_ttc_e2e.rs` (`footer_and_per_rate_rule_on_a_new_invoice`, `an_existing_per_line_draft_keeps_its_rule`).
Playwright : `invoice-pied-par-taux.spec.ts`.

### Mutations (AC-14), chacune posée puis retirée

M1 (par ligne en `per_rate`) : 3 rouges (`per_rate_chiffre_differe_de_per_line`, propriété `per_rate`, vecteurs).
M2 (par taux en `per_line`) : 3 rouges (propriété `per_line_identique…`, cas chiffrés, vecteurs). M4 (tout l'écart à
un code) et M7 (`line_total` arrondi au centime avant agrégation), jouées ensemble, tests distincts : M4 → 7 tests de
répartition et la propriété `per_rate` ; M7 → propriété `per_line_identique…`, vecteurs, arrondi à 5 centimes (10.0050).
M3 (règle oubliée au miroir SQL) et M6 (TVA attendue par ligne pour l'avoir et le solde), jouées ensemble, tests
distincts : M3 → `parite_des_deux_regles…` (« brouillon (per_rate) : scalaire ») ; M6 →
`per_rate_avoir_et_solde_sans_refus` (`SaleVatNotFound`) et `footer_and_per_rate_rule…` (avoir en 409). M5 (générateur
de la vente sur la somme par ligne) : `gen_lines_per_rate_takes_the_vat_of_the_rate` rouge. Journaux
`e853/mut-*.log`. Le premier rouge des tests d'abord (« tests rouges, puis code ») n'a pas été relevé sur un code
bouchonné : les mutations en tiennent lieu, chaque test visé rougissant sur sa mutation.

### Écarts à la fiche

- 85-1 fusionnée dans la branche (C-3-15), puis `epic/tva-5-documents` fusionnée à la demande de l'orchestrateur
  (3bad8ac72), raccord de doublons de champs (5845ffe77).
- AC-3 / AC-2 : entrée à base nulle retirée du récapitulatif (C-3-16) ; la propriété le dit.
- AC-5 : que la règle soit « transmise telle quelle » à `pied_des_lignes_ttc` ne s'observe pas sur un bouchon qui
  refuse toujours ; le test fixe le refus pour les deux règles et l'appel par `pied` ; 8.3 réécrira le test.
- AC-10 : `totalTtc` d'un brouillon = `footer.gross` (C-3-17).
- AC-9 : garde plus strict (C-3-23).
- AC-6 : `invoice_amount_due_parity.rs` n'est pas étendu à part : la parité des deux règles des avoirs et du reste dû
  (scalaire contre joint) est dans `invoice_ttc_parity.rs::parite_des_deux_regles_sur_le_generateur`.
- Aucun contrôle visible neuf : pas de capture (Dev Notes).

### File List

`crates/kesh-core/src/accounting/{pied.rs, pied_tests.rs, pied_generateur.rs, mod.rs, vat.rs, purchase.rs}`,
`crates/kesh-core/tests/fixtures/pied-vecteurs.json`, `crates/kesh-db/Cargo.toml`,
`crates/kesh-db/src/entities/invoice.rs`, `crates/kesh-db/src/repositories/{invoices.rs, credit_notes.rs,
invoice_settlements.rs, invoice_settlements_write.rs}`, `crates/kesh-db/tests/{pied_totaux_d_or.rs,
pied_regle_des_pieces_neuves.rs, pied_explain.rs, invoice_ttc_parity.rs, invoice_amount_due_parity.rs,
invoice_write_off.rs, sale_vat_lines.rs}`, `crates/kesh-api/src/routes/{invoices.rs, credit_notes.rs, invoice_pdf.rs,
invoice_pdf_service.rs, invoice_email.rs, email_test/specimen.rs}`, `crates/kesh-api/tests/invoice_ttc_e2e.rs`,
`crates/kesh-qrbill/src/types.rs` (commentaire), `crates/kesh-report/src/aged_receivables.rs` (commentaire),
`crates/kesh-report/tests/aged_receivables.rs`, `crates/kesh-seed/src/pieges.rs`,
`frontend/tests/e2e/invoice-pied-par-taux.spec.ts`, `docs/api-external.md`,
`docs/manual/fr/chapitres/utilisateur/facturation.tex`, `_bmad-output/implementation-artifacts/77-1a-inventaire-regles.md`,
`_bmad-output/planning-artifacts/epic-85-documents-codes.md`, cette fiche.

### Gates

Journaux sous `kesh-gate-logs/epic-tva/epic-85/e853/` ; serveur dev4, scripts de l'epic.

- `cargo fmt --all -- --check` : vert à chaque commit.
- T0 : `t0-or.log` (relevé d'or sur le code de 85-2 + 85-1).
- Ciblé (`cible1.log`, avant le premier commit de code) : 234 tests, 233 passés, 1 échec (seuil du générateur à
  32,9 % hors centime, corrigé : un tirage sur deux ramené au centime) ; rejoué par la suite.
- Clippy `--workspace --all-targets -D warnings` : vert (`clippy2.log`, `clippy-final.log`, `clippy-final2.log` au
  dernier commit de code b3623d1ef).
- Nextest complète au commit b392a8a62 (`final.log`) : 8873 exécutés, 8868 passés, **5 échecs** — gardes et montées
  non accordées au pied (`arrondi_centime_garde::famille_2…`, `lexique_sondes::chaque_item…`,
  `migrations_upgrade_path::{line_types_migration_keeps_real_invoices, migration_vat_documents_base_peuplee}`,
  `vat_documents_repositories::factures_et_avoirs_aller_retour…`), corrigés au commit b3623d1ef (C-3-27, C-3-28) ;
  ciblé de ces cinq binaires et du relevé `EXPLAIN` (`cible2.log`) : 50 exécutés, 49 passés, puis le total de la
  garde de troncature (4 au lieu de 2) corrigé dans le même commit.
- **Nextest complète au dernier commit Rust b3623d1ef (`final2.log`) : 8873 exécutés, 8873 passés, 29 ignorés.**
  Le dernier commit de code (093c54fc0) ne touche que la spec Playwright.
- Frontend (`front.sh 3 final`, au commit b392a8a62 ; aucun fichier du frontend changé depuis) : `check`,
  `lint-i18n-ownership`, `test:unit` 8925/8925 (507 fichiers), `build` verts.
- E2E partiel (`e2e-final`, port 3853, au commit b3623d1ef) : `invoice-pied-par-taux` (neuve), `credit-notes`,
  `invoice-rounding-5-centimes`, `invoice-write-off` — 7 exécutés, 6 passés, 1 échec dans la spec neuve (le
  récapitulatif imprimé s'écrit « CHF 0.81 », la spec cherchait « 0.81 » seul) ; spec corrigée (093c54fc0, test seul)
  et rejouée (`e2e-final2`) : 1/1 passé.
- `EXPLAIN` (`cible2.log`, 120 factures) — liste de factures : **avant**, la dérivée lisait `invoice_lines` en entier
  (`DERIVED | invoice_lines | ALL | 480`) ; **après**, elle est poussée par facture (`LATERAL DERIVED | l | ref`,
  `h | eq_ref`) et les sous-requêtes du terme par taux sont des recherches d'index (`DEPENDENT SUBQUERY | m, n | ref
  | uq_invoice_lines_position`). Balance âgée (reste dû joint) : `lt` poussée par facture avant comme après ; la
  dérivée des avoirs (`cl_ttc`) reste `DERIVED … ALL` comme avant (base sans avoir : 1 ligne estimée), ses
  sous-requêtes `m`, `n` aussi en `ALL` sur une table vide — à relever sur une base peuplée d'avoirs (issue
  proposée). Reste dû scalaire : lignes de facture en `ref` avant et après ; termes par taux en `ref`. Aucune lecture
  entière neuve de `invoice_lines` par facture lue.
- Manuel : `scripts/langage-clair.py` `structure` (0 erreur, marqueurs 466), `mesure` (19 phrases au-dessus du seuil,
  autant qu'avant), `glossaire` (1 terme, déjà présent avant).
- Mutations M1 à M7 : voir ci-dessus (`mut-M1.log`, `mut-M2.log`, `mut-M4M7.log`, `mut-M3M6.log`, `mut-M5.log`).

## Notes de version

- Les factures et avoirs neufs arrondissent la TVA au centime **par taux** (puis aux 5 centimes) ; les pièces
  existantes gardent leur arrondi par ligne et leurs montants. ⚠️ Contrat : champ `footer` et `vatRounding` en
  lecture ; un total neuf peut différer d'un centime de l'ancienne règle.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff). Statut `drafted`.
- 2026-12-10 — Validation P1 : 0 CRITICAL, 1 HIGH, 7 MEDIUM, 6 LOW avant remédiation ; passe complète, modèle A.
  Remédié dans la fiche : écriture de vente et contre-passation portées au pied (AC-11, neuf) ; rapport de TVA
  existant (AC-12) ; avoir (AC-13) ; inventaire des consommateurs relevé au `grep` (Contexte, AC-8) et des sites de
  création (AC-9 : `invoices::create` seul) ; anciens helpers (`invoice_total_ttc` gardé pour les fournisseurs, C-3-7) ;
  forme du miroir SQL des factures et des avoirs (AC-6) ; forme de `par_taux` (taux 0, AC-3, C-3-8) ; répartition par
  code au plus fort reste (AC-4, C-3-1 révisé) ; oracle figé et générateur sans dépendance (AC-2, C-3-6) ; totaux d'or
  (AC-14) ; LOW : AC-7, `vatBreakdown` conservé, immutabilité de `vat_rounding`, commentaire de `kesh-qrbill`, audit,
  droit et manuel (Dev Notes, T5). Les AC-1 à AC-10 gardent leur numéro (85-2 cite l'AC-9) ; l'ex-AC-11 devient
  l'AC-14. Statut `drafted` (un HIGH et des MEDIUM : une passe de plus est requise).
- 2026-12-10 — Validation P2 : 0 CRITICAL, 1 HIGH, 4 MEDIUM, 3 LOW avant remédiation ; passe complète, modèle B.
  Remédié dans la fiche : AC-11 porté sur la fonction partagée C-1-8 de 85-1 et sur le paramètre `expected` de
  `sale_vat_lines` (sans quoi tout avoir et tout solde d'une facture `per_rate` serait refusé), ordre croissant et
  filtre > 0, mutation M6 (HIGH) ; AC-6 : formes SQL admises par MariaDB 10.11 (aucune référence extérieure dans une
  table dérivée), `EXPLAIN` du reste dû scalaire ; AC-9 aligné sur le contrat `NewInvoice.vat_rounding` de 85-2
  (C-3-9) ; AC-2 : générateur à quatre décimales (`line_total` `DECIMAL(19,4)`), mutation M7 ; AC-1 : `compte_id` et
  fusion par taux des branches `net` et `gross` pour l'interface de 8.3 (C-3-10, Q-3-1) ; LOW : lignes citées du
  Contexte, `write_off_vat_shares` et réexports (AC-8), `vatRounding` sur la pièce (AC-10). Statut `drafted` (un HIGH
  et des MEDIUM : une passe de plus est requise).
- 2026-12-10 — Validation P3 (ciblée sur la P2) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 3 LOW avant remédiation ; passe
  ciblée, modèle C. Remédié dans la fiche : AC-11, l'avoir sans paramètre de plus (85-1 AC-3 : son générateur lit les
  `SaleVatLine`, la TVA vient du seul `expected`, C-3-11) ; AC-6, la forme (b) ramenait la dérivée que les formes
  scalaires évitent (`EXPLAIN` mesuré, doc-comment d'`amount_due_scalar_sql`) : forme (c) sans dérivée et arrêt si
  aucune ne tient ; M7 réécrite en vraie mutation de production ; LOW : réexports de `mod.rs` inexistants (AC-8),
  citation `amount_due_scalar_sql` l. 620, garde d'AC-9 limitée au code hors `#[cfg(test)]`. Statut `drafted`
  (trois MEDIUM : une passe de plus est requise).
- 2026-12-10 — Validation P4 (ciblée sur la P3) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW avant remédiation ; passe
  ciblée, modèle B. Remédiations de la P3 recoupées au code et justes (AC-11 / 85-1 AC-3 et C-1-8 ; `amount_due_scalar_sql`
  l. 612-620 ; `accounting/mod.rs:48` ; `backup.rs:2456-2461` ; M7 rougit par la propriété, `invoice_total_ttc` gardant
  quatre décimales). Remédié dans la fiche (LOW) : AC-6, « une table dérivée imbriquée » restreinte aux formes jointes ;
  forme (c) complétée (terme de TVA seul, `COALESCE`, `rounding_amount`, `CASE` sur la règle) ; garde d'AC-9 lue
  jusqu'au premier `#[cfg(test)]` en colonne 0 (`invoice_email.rs:1074`) avec sonde positive ; AC-14, vecteur à
  demi-centime nommé (M7). Statut `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-10 — Validation P5 (intégration de la reprise : points 6 et 10 reçus de 88-3a et 86-4) : 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 4 LOW avant remédiation ; passe d'intégration, modèle B. Points intégrés : `pied_des_lignes_ttc` reçoit la
  règle et `pied` fusionne par taux deux sous-groupes arrondis chacun (AC-1, AC-3, AC-5, C-3-12, ex-Q-3-1 tranchée) ;
  répartition au plus fort reste exposée et générique (AC-4, C-3-13) ; AC-12 sans objet, 83-6 retirant `vat_report.rs`
  (C-3-14, Contexte, Dépendances, T4). Remédié : MEDIUM — la fonction générique doit prendre des parts exactes (trois
  appelants, trois formules) et ordonner `None` en dernier (l'ordre de `Option` fait le contraire), avec refus
  `RepartitionIncoherente` ; LOW — AC-7 (point d'insertion du prédicat de type, terme de TVA à un seul endroit),
  format de `pied-vecteurs.json` (`type_prix` et `compte_id` par ligne), écart du code à l'attendu base × taux
  (propriété en `per_rate`, relevé pour 85-4a en `per_line`), Dépendances et Dev Notes (83-6, 88-3a, 86-4a). Statut
  `drafted` (un MEDIUM : une passe ciblée suivra).
- 2026-12-10 — Validation P6 (ciblée sur la P5) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW avant remédiation ; passe
  ciblée, modèle C. Remédiations de la P5 recoupées : `repartir_au_plus_fort_reste` (parts exactes, `CleCode` avec
  `None` en dernier, `RepartitionIncoherente`), `pied_des_lignes_ttc(lignes, regle)` et la fusion par taux (AC-1,
  AC-3, AC-5), le point 15 de `a-reprendre-epic-85.md` (86-4a réemploie la même fonction) et l'interface du fichier
  d'epic (ligne « fonction pure du pied », sous-groupes et répartition) : justes au code (`vat_lines.rs`,
  `tolerance_base_par_taux`) et cohérents avec la fiche. MEDIUM — 83-6 et 85-1 étaient dites « développées avant
  l'Epic 85 » (Contexte, AC-12, Dépendances) alors que leurs statuts sont `ready-for-dev` et `backlog` ; AC-12
  « sans objet » repose sur le retrait de `vat_report.rs` par 83-6 : les trois mentions sont reformulées en « à livrer
  avant 85-3 », l'étape 0 restant le contrôle (grep de la valeur « développée avant » rendu vide). LOW — AC-4 : le
  centime d'écart allait au plus fort reste sans règle de signe, et une part de signe contraire pouvait le recevoir ;
  il ne va désormais qu'aux parts de même signe que `total`, et la borne devient *p*, le nombre de ces parts (écart
  strictement inférieur à *p*, donc toujours distribuable). Statut `drafted` (un MEDIUM : une passe de plus est requise).
- 2026-12-10 — Validation P7 (ciblée sur la P6) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 1 LOW avant remédiation ; passe
  ciblée, modèle B. Remédiations de la P6 recoupées : « à livrer avant 85-3 » juste (83-6 `ready-for-dev`, 85-1
  `backlog`, `vat_report.rs` encore présent ; grep de « développée avant » vide). MEDIUM — AC-4, la ligne des tests
  gardait « l'écart dépasse *n* centimes » alors que la borne est devenue *p* (résidu du patch P6) ; MEDIUM — la règle
  de signe de la P6 (« de même signe que `total` ») refusait à tort une entrée cohérente : des parts de signes mêlés
  (1,010 ; −0,009 ; −0,009 ; 0,008, `total` 1,00) donnent un écart de −0,01, de signe contraire à `total`, et un `total`
  nul peut avoir un écart non nul ; le signe est désormais celui de l'écart, les centimes vont aux parts « candidates »
  dont le reste est de ce signe, la borne est le nombre de candidates, et la plage testée suit le signe. LOW — « à la
  passe P6 » écrit en dur dans trois mentions de statut (Contexte, AC-12, Dépendances) : datées, à relire à l'étape 0.
  Statut `drafted` (deux MEDIUM : une passe de plus est requise).
- 2026-12-10 — Validation P8 (ciblée sur la P7) : 0 CRITICAL, 1 HIGH, 0 MEDIUM, 1 LOW avant remédiation ; passe
  ciblée, modèle B. Remédiations de la P7 recoupées : l'exemple à signes mêlés est juste (Σ exacte 1,000 = `total` ;
  tronquées 1,01 ; 0 ; 0 ; 0 ; écart −0,01 ; deux candidates ; résultat 1,01 ; −0,01 ; 0 ; 0), le signe de l'écart et
  les candidates sont justes, le résidu « *n* centimes » de la ligne des tests est corrigé (grep de « dépasse *n* » :
  Change Log seul). HIGH — la borne « strictement inférieure à *p* », posée en P6 et redite en P7, supposait
  `total = Σ parts exactes` ; en `per_rate`, `total` est la TVA du taux **arrondie** : un code seul, net 0,20 à 8,1 %,
  part exacte 0,0162, tronquée 0,01, TVA du taux 0,02, écart 1 pour *p* = 1 → `Err(RepartitionIncoherente)` sur une
  pièce ordinaire (toute facture à un code par taux dont la TVA s'arrondit vers le haut). Remédié : contrat
  `|total − Σ parts exactes| < 0,01` (refus sinon), borne |écart| ≤ *p* avec sa preuve, test du code seul arrondi vers
  le haut et du contrat ; même défaut au premier paragraphe de l'AC-4 (« de 0 à n−1 centimes », faux pour la même
  raison : corrigé en « de 0 à n ») et commentaire de `RefusPied`. Grep des valeurs « n−1 », « strictement inf »,
  « atteint ou dépasse » : Change Log seul. LOW — les mentions datées « à la passe P6 » restent (relevé P7), versées au
  recontrôle. Section « Recontrôle à l'étape 0 du développement » ajoutée. Statut `drafted` : la clôture au plafond
  sur findings corrigés (CLAUDE.md) ne vise que des MEDIUM ; un HIGH corrigé sans relecture se décide au-dessus de la passe.
- 2026-12-10 — Validation P9 (ciblée sur la P8) — dérogation au plafond de huit, décidée par l'orchestrateur : un HIGH corrigé à la P8 ne part pas au développement sans relecture : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW avant remédiation ; passe ciblée, modèle B. Correction du HIGH de la P8 recoupée : contrat `|total − Σ exactes| < 0,01`, borne |écart| ≤ *p* (preuve refaite : écart = δ + Σ restes, les restes de signe *s* sont < 0,01 chacun, les autres de signe contraire ou nuls, δ < 0,01 en valeur absolue, d'où |écart| < (*p*+1) centimes et |écart| ≤ *p* ; vraie aussi pour *s* négatif), « de 0 à n » (écart ≥ 0 en `per_rate` à nets positifs, Σ tronquées ≤ Σ exactes), `RefusPied`, code seul net 0,20 à 8,1 % (0,0162 ; 0,01 ; 0,02 ; une candidate, `Ok`), quatre codes de 0,05 à 10 % et exemple à signes mêlés encore justes ; aucune recopie de la borne dans les autres fiches présentes. MEDIUM — la propriété prescrite « Σ exacte = `total` » (Tests de l'AC-4) et le recontrôle de la P8 qui la répétait contredisaient le contrat corrigé : en `per_rate`, Σ exacte (0,0162) ≠ `total` (0,02), la propriété échouerait sur le générateur d'AC-2 ; remédié (« Σ des parts rendues = `total` » et `|total − Σ exactes| < 0,01`, ligne de test de l'AC-4, recontrôle, Tests prescrits). LOW — « il lui est égal » pour 88-3a et 86-4a : égal à la précision de `Decimal` près (divisions), précisé. Grep des valeurs « Σ exacte », « somme exacte », « n−1 », « strictement inf », « même signe que » : seuls restent des Change Log. Section « Recontrôle à l'étape 0 » complétée. Statut `drafted` (un MEDIUM : la règle exige une passe de plus ; la dérogation de la P9 ne la porte pas au-delà, le recontrôle à l'étape 0 la relaie).
- 2026-12-11 — **Étape 0 du développement** (statut `in-progress`). Chaque point relu au code ou au dépôt :
  - **Dépendance 85-1** : la branche de la story partait de `epic/tva-5-documents` (5f855cad0), où 85-1 n'était **pas**
    fusionnée (`git merge-base --is-ancestor 354827c48 HEAD` faux ; fiche 85-1 `review`, revue P2 ciblée sans rien
    au-dessus de LOW, `done/85-1-review-p2.md`). L'AC-11 porte sa fonction C-1-8 (`expected_vat_by_rate`,
    `vat.rs`) et le lecteur `sale_vat_lines(expected)` : `story/85-1-avoir-solde-compte-de-la-vente` fusionnée dans la
    branche de la story (f59084c28, sans conflit de texte ; `git merge-tree` vide). Raccord : `tests/sale_vat_lines.rs`
    (85-1) ne connaissait pas les champs de 85-2 (`vat_number`, `vat_rounding`, `vat_code_id`, `price_type`) — ajoutés
    à leur défaut. Choix C-3-15.
  - **AC-12 / 83-6** : `ls crates/kesh-report/src/vat_report.rs` → absent ; `grep -rn "vat_report" crates/ --include=*.rs`
    → rien ; `sprint-status.yaml:1651` `83-6-retrait-manuel-solde: done`. AC-12 sans objet, tenu.
  - **Mentions « à la passe P6 »** (Contexte, AC-12, Dépendances) : relues au registre — 83-6 `done`, 85-1 fusionnée
    ici (ci-dessus). Les mentions restent comme relevés datés.
  - **AC-4, contrat de `repartir_au_plus_fort_reste`**, recompté à la main sur trois cas : (1) code seul, net 0,20 à
    8,1 % : exacte 0,0162, tronquée 0,01, total 0,02, |0,02 − 0,0162| = 0,0038 < 0,01, écart +1 centime, une candidate
    (reste 0,0062), *p* = 1, `Ok` → 0,02 ; (2) signes mêlés 1,010 ; −0,009 ; −0,009 ; 0,008, total 1,00 : Σ exactes
    1,000, tronquées 1,01 ; 0 ; 0 ; 0, écart −0,01, candidates à reste négatif : deux (*p* = 2), égales, la première
    clé reçoit −0,01 → 1,01 ; −0,01 ; 0 ; 0, `Ok` ; (3) total 0,03 pour une part exacte 0,0162 : |écart au total exact|
    0,0138 ≥ 0,01 → `Err(RepartitionIncoherente)`. Borne |écart| ≤ *p* (non stricte) : retenue. Propriété « Σ des parts
    rendues = `total` » et `|total − Σ exactes| < 0,01` (non « Σ exacte = `total` ») : retenue au test.
  - **AC-4, premier paragraphe** : « de 0 à n centimes pour n codes » — juste (écart ≥ 0 en `per_rate` à nets positifs).
  - **Fiches 88-3a et 86-4a** : absentes de ce dépôt (`ls _bmad-output/implementation-artifacts/ | grep -E
    "^(88-3a|86-4a)"` vide) ; rien à aligner ici, la transmission « la répartition suit le signe de l'écart » est déjà
    au point « À transmettre » de `issues-a-ouvrir.md`.
  - **Fichier d'epic** (§ *Interface avec l'Epic 88*, l. 148) : signature `pied_des_lignes_ttc(lignes, regle)`,
    sous-groupes HT et TTC arrondis chacun, `repartir_au_plus_fort_reste` générique — conforme à la fiche ; noms
    partagés `footer` (`net`, `vatByRate[]`, `gross`, `rounding`, `total`) et `vatRounding` (l. 99-100) repris tels quels.
  - **Registre** : C-0-6 (règle figée, `per_line` existantes, `per_rate` neuves, avoir = règle de la facture), C-0-7
    (`gross` refusé en amont) — la fiche ne les contredit pas.
  - **`issues-a-ouvrir.md`, « À transmettre »** : seule la ligne « Epics 86 et 88 (88-3a, 86-4a) : la répartition au
    plus fort reste suit le signe de l'écart (85-3 AC-4) » touche la story ; la fonction l'implémente ainsi.
  - **T0, totaux d'or** : `crates/kesh-db/tests/pied_totaux_d_or.rs` relevé sur le code de 85-2 + 85-1, avant tout
    changement de production (constante `RELEVE_D_OR`).
- 2026-12-11 — **Développement** (statut `review`). Pied unique (`kesh-core/src/accounting/pied.rs`), répartition au
  plus fort reste, branche TTC déclarée ; miroir SQL des deux règles (forme (c), dérivées jointes à l'en-tête) ;
  écriture de vente, avoir et solde portés au pied (fonction C-1-8 remplacée par `Pied::tva_attendue_par_taux`) ;
  `footer` et `vatRounding` en lecture ; règle `per_rate` des pièces neuves (`POUR_UNE_PIECE_NEUVE`) ; anciens helpers
  retirés ; `docs/api-external.md`, manuel FR (R469), interface du fichier d'epic. Choix C-3-15 à C-3-28. Fusion de
  l'epic (85-1 terminée) à la demande de l'orchestrateur. Gates au Dev Agent Record : clippy vert, nextest complète
  8873/8873 au dernier commit Rust, frontend vert (8925 tests unitaires), E2E partiel vert, mutations M1 à M7 rouges.
  Totaux d'or rejoués sans écart.
- 2026-12-11 — **Revue de code P1** (passe complète, modèle A ; `85-3-review-p1.md`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM,
  8 LOW. Remédié au commit 8963aa391 (`fix(85-3) : revue de code P1`), chaque prémisse relue au code :
  - **M1** (décision de l'orchestrateur, option a) : `CodePied.compte_id`, répartition par (compte, code) dans un
    taux, fusion `pied` sur le couple (C-3-29) ; vecteurs communs régénérés (38 cas, dont `deux_comptes_meme_code`),
    générateur d'AC-2 étendu aux comptes. Interface à reporter au fichier d'epic par l'orchestrateur (texte en C-3-29 ;
    le paragraphe « Signature livrée par 85-3 » du fichier d'epic, écrit au développement, cite encore
    `CodePied { code_id, net, tva }`).
  - **L1** : prémisse vérifiée (`grep PRICE_TYPE_NOT_SERVED` hors tests : quatre commentaires ; `price_type:
    Default::default()` aux routes `invoices.rs:677,727`, `products.rs:426`) ; C-3-27 réécrit (garde réelle, portée :
    détail, PDF, e-mail aussi en 500, accepté jusqu'à 85-4a et 8.3) ; commentaires de `pied.rs` (deux),
    `invoices.rs` (deux) et du test `vat_documents_repositories.rs` corrigés.
  - **L2** : `invoice_settlements.rs` (`INVOICE_CREDITED_SUBQUERY_SQL`, `amount_due`), `invoices.rs` (`line_ttc_sql!`,
    `INVOICE_TTC_DERIVED_SQL`) réécrits selon la règle de la pièce.
  - **L3** : `docs/api-external.md` — un taux à lignes nulles n'a plus d'entrée, pièces existantes comprises.
  - **L4** : M5 rejouée sur `invoice_ttc_parity`, `pied_totaux_d_or` et le test du générateur (`mut-M5-parite.log`) :
    3 rouges (`gen_lines_per_rate…`, `per_rate_avoir_et_solde_sans_refus` — la vente écrit 0.80 —,
    `parite_des_deux_regles…` — débit créance ≠ total du pied) ; « équilibre rouge » est inatteignable (l'écriture
    reste équilibrée sous M5), l'énoncé d'AC-14 l'était donc aussi.
  - **L5** : hors périmètre, déjà proposée en issue (rapport `done/dev-3.md`).
  - **L6** : E2E — le montant seul de la QR compté deux fois (`tjDe('10.80')`, chaîne distincte de « CHF 10.80 »).
  - **L7** : garde d'AC-9 réécrit — motif `NewInvoice\s*\{`, bloc borné par les accolades, champ de profondeur 1,
    définitions et `impl` écartés ; test du balayeur sur des formes écrites à la main.
  - **L8** : hors périmètre, signal à l'orchestrateur (branche de l'epic 70).
  Gates au commit 8963aa391 : fmt vert ; clippy `-D warnings` vert (`clippy-rp1.log`) ; nextest complète
  (`review-p1.log`) 8874 exécutés, 8874 passés, 29 ignorés (un test de plus : le test du balayeur de la garde) ;
  E2E partiel `invoice-pied-par-taux` (`e2e-rp1`) 1/1. Frontend non rejoué (seule la spec Playwright a changé).
  Note : un commentaire de `pied_generateur.rs` a été retouché par `sed -i` au lieu de l'outil d'édition (doc
  seule, contrôlé au diff).
- **Revue de code P2** (2026-12-11, passe ciblée sur 8963aa391, modèle B) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW
  (rapport `85-3-review-p2.md`). Fusion par (compte, code) juste aux trois sites de `pied.rs`, aucun autre
  consommateur de `par_code` ; les 38 vecteurs recalculés par un oracle indépendant, identiques ; assertion QR et
  garde d'AC-9 discriminantes. **P2-L1** (périmètre) : la note de la remédiation P1 ci-dessus est inexacte — le
  `sed -i` a porté sur `pied_generateur.rs` au-delà d'un commentaire (tirage du compte, masquage de `taux`) ; ce
  code a été relu au diff par la passe P2 et le test de propriétés passe dans la nextest de 8963aa391 ; écart de méthode
  assumé (annotation de l'orchestrateur, le relevé P1 n'est pas réécrit). P2-L2 (balayeur textuel), P2-L3
  (partition par compte épinglée par quatre vecteurs seulement) et P2-L5 (montant imprimé de la QR, non la charge
  encodée) : issues proposées ; P2-L4 (`ligne_pied_de_facture` et `ligne_pied_d_avoir` portent le compte brut,
  l'écriture le compte effectif ; seul `par_code` diffère) transmis à 85-4a. Boucle close : la passe P2 ne rend rien
  au-dessus de LOW, et le seul LOW du périmètre se corrige par cette annotation, sans toucher la production.
