# Story 83-5a — La crate pure `kesh-vat` : le décompte AFC au format eCH-0217 2.0.0

Status: done (2026-12-03 ; validation P1-P4 8 → 4 → 2 → 0 MEDIUM ; revue P1-P3 4 → 0 → 0 MEDIUM ; gate complet vert à b51a8e830)

<!-- Fiche écrite par bmad-create-story le 2026-12-03, en autonomie, sur `epic/tva-3-xml` (partie de `main` à fb291efc2). Validations : voir le Change Log. -->

## Story

En tant qu'**assujetti à la TVA qui tient ses livres dans Kesh**,
je veux **que Kesh écrive mon décompte de TVA au format XML que le portail de l'AFC importe (eCH-0217 2.0.0)**,
afin de **déposer le décompte sans le ressaisir chiffre par chiffre, avec les mêmes contrôles que ceux que l'AFC
refait à l'import**.

- Epic **TVA-3** (numéro provisoire), ébauche `_bmad-output/planning-artifacts/epic-83-decompte-tva.md`. Story **3.5** de la
  conception, découpée (registre, C-0-1) : la **3.5a** est la crate pure, la **3.5b** la route `…/xml` (dépend de la
  3.1, backlog).
- **Aucune issue rattachée** (C-0-2). **Aucune migration, aucune route, aucun écran, aucune clé i18n, aucun manuel** :
  la crate n'est appelée par rien dans cette story ; la 3.5b la branchera. Le manuel et les notes de version suivront
  la 3.5b, qui rend la fonction visible.
- **Type de release** : aucun effet sur une installation (crate neuve non appelée).

## Ce que la conception demande (recopié, fait foi pour le développement)

Conception finale de la TVA opposable, § 5 et § 12 (story 3.5), et § 11 point 3 :

1. **Une crate neuve, `kesh-vat`**, pure et sans I/O, comme `kesh-core`. Elle porte la logique du prototype local
   autonome : le modèle du formulaire aux noms des éléments XML, les montants en centimes entiers (jamais de
   flottant), les contrôles TVA-0003 à TVA-0007, le chiffre de contrôle de l'UID, et un écrivain XML. **Seule la logique se porte** ;
   aucune donnée d'entrée du prototype n'entre dans le dépôt. Les tests partent de l'exemple officiel de la norme,
   régénéré à l'identique, et de cas synthétiques.
2. **Ce que la crate couvre** : espace de noms `http://www.ech.ch/xmlns/eCH-0217/2`, racine `VATDeclaration` ;
   `generalInformation` (période, `typeOfSubmission` 1, 2 ou 3, `formOfReporting`, `businessReferenceId`,
   `sendingApplication`, `generationTime`) ; `effectiveReportingMethod` ; `simpleTaxRateMethod` par `activityId`
   (TDFN et taux forfaitaires depuis 2025). `netTaxRateMethod` et `flatTaxRateMethod` (périodes jusqu'au 31.12.2024)
   sont **hors périmètre**.
3. **L'arrondi** : deux décimales, sans arrondi intermédiaire. L'arrondi aux 5 centimes ne s'applique qu'à 500 et
   510, et il est **facultatif** (réglage `round_payable_to_5ct`, confirmé au dépôt).

Écarts voulus à ce texte (validation P2, L2) : TVA-0004 est renvoyé (Dev Notes : il exige le registre des dépôts,
TVA-4) ; l'élément s'écrit `activityID`, casse du XSD (Dev Notes) ; `round_payable_to_5ct` est faux par défaut
(réglage de la conception § 2, « modifiable au dépôt ») — la crate reçoit le choix fait.
4. **Les remarques du portail** : le portail ne garde qu'**une ligne 383** — Kesh n'écrit jamais deux éléments pour
   ce chiffre, il les agrège et avertit quand l'agrégation réunit des taux différents ; le portail affiche un **faux
   avertissement d'écart sur 500/510** — l'écran de dépôt et le manuel le disent, et un test vérifie que 500/510
   égale bien la somme des chiffres, pour que l'avertissement ne puisse pas cacher un défaut réel du fichier.
5. **Validation XSD** : un test valide chaque XML produit contre le XSD 2.0.0 et ses imports, réseau coupé, avec une
   sonde négative. Il tourne en CI si la licence permet de versionner les XSD ; **sinon un test de forme sans XSD
   tourne en CI, et la validation XSD se joue au gate local, consignée au journal** (question au mainteneur, non
   tranchée : D7).
6. **Points de droit non confirmés** (§ 11, point 3) : chacun est une **constante nommée et testée** de `kesh-vat`,
   qu'on corrige en un seul endroit.

## Décisions

- **D1 — Zéro dépendance.** Ni interne ni externe (le prototype n'en avait aucune). Dates, horodatage, montants et
  écriture XML sont écrits à la main. `[dependencies]` vide ; `[dev-dependencies]` vide aussi.
- **D2 — Non publiable.** La conception dit « comme `kesh-core` », qui n'est pas publié ; `publish = false`, aucun
  `cargo publish --dry-run`, `ci.yml` inchangé (C-5a-1). Réversible : la crate n'a aucune dépendance.
- **D3 — Identifiants en anglais, documentation en français**, comme le reste du workspace. Les champs portent le nom
  de l'élément XML en `snake_case` et leur doc-comment le **chiffre** du formulaire (200, 220, …).
- **D4 — Aucune horloge.** La crate ne lit pas l'heure : `generationTime` est une entrée (`Timestamp`), fournie par
  l'horloge injectable de Kesh à la 3.5b. Le prototype appelait `SystemTime::now()` ; c'est une I/O, écartée.
- **D5 — L'UID se valide en deux temps.** `Uid::parse` vérifie le motif d'eCH-0108 (`CHE[1-9][0-9]{8}`, séparateurs
  `-`, `.`, espaces et suffixe `MWST`/`TVA`/`IVA` acceptés puis retirés) ; le **chiffre de contrôle** (modulo 11,
  poids 5 4 3 2 7 6 5 4) est un **contrôle métier** (code `UID_CHECK_DIGIT`). Motif : l'exemple officiel porte
  `CHE123456789`, dont le chiffre de contrôle est faux, et doit se régénérer. Un préfixe dont le contrôle vaudrait 10
  (jamais attribué) est refusé par `UID_CHECK_DIGIT` (P2, L3 ; test `uid_check_digit`).
- **D6 — Deux niveaux de contrôle.** Les **contrôles de forme** (ce que le XSD exige : longueurs, nombre de lignes,
  motif de l'UID, dates) se font **toujours** et refusent. Les **contrôles métier** (TVA-0003, -0005, -0006, -0007,
  chiffre de contrôle de l'UID, codes d'activité techniques, méthode simple avant 2025, taux en double) se font si
  `Options::business_checks` est vrai (**défaut : vrai**) ; seule la régénération de l'exemple officiel les coupe
  (ses chiffres, `1.12` partout, violent TVA-0005, -0006 et -0007).
- **D7 — Les XSD et l'exemple officiel ne sont pas versionnés** tant que le mainteneur n'a pas répondu sur la licence
  (conception § 13, question 4). Les tests qui en ont besoin sont **`#[ignore]`** et lisent le répertoire local
  donné par la variable **`KESH_ECH0217_DIR`** (XSD eCH-0217 2.0.0 et ses imports, plus
  `eCH-0217_V2.0.0_example_effectiveReportingMethod.xml`). Lancés sans elle, ils **échouent** avec un message qui la
  nomme (un test ignoré qu'on lance ne doit pas passer à vide). Commande :
  `KESH_ECH0217_DIR=<copie locale> cargo test -p kesh-vat -- --ignored`. Validateur : `xmllint` s'il est installé
  (catalogue XML local écrit dans `CARGO_TARGET_TMPDIR`, `--nonet`), sinon `python3 -I` avec lxml
  (`crates/kesh-vat/tests/xsd/validate.py`, réseau coupé, imports résolus sur le répertoire local). Le résultat de
  ce passage s'écrit au Dev Agent Record et au journal de gate.
- **D8 — Ligne 383 : agréger, jamais refuser.** Plusieurs lignes `acquisitionTax` deviennent **une seule** :
  - même taux partout → somme exacte des bases, **sans** avertissement ;
  - taux différents → une ligne au **taux le plus élevé** des lignes (TVA-0007 contrôlé sur les lignes d'origine),
    dont la base vaut l'impôt total exact divisé par ce taux, arrondie au centime ; avertissement
    `PORTAL_383_MIXED_RATES`, qui nomme les taux réunis et l'écart d'impôt introduit (inférieur au centime). Le
    prototype refusait ; la conception demande d'agréger. Alternative écartée : garder le taux de la plus grosse
    base (l'écart d'impôt serait le même, mais le choix moins prévisible).
  - L'impôt de 500/510 se calcule **sur les lignes écrites** (après agrégation) : c'est ce que l'AFC reçoit (D10 : hypothèse).
- **D9 — Le faux écart 500/510** (L5 : constaté sur un import en méthode effective ; la remarque est rendue pour les
  deux méthodes, par prudence). `Declaration::notices` porte **toujours** la remarque
  `PORTAL_500_510_FALSE_DIFFERENCE` (texte constant, en français, à reprendre à l'écran de dépôt par la 3.5b). Un
  test **relit le XML produit**, recalcule 500/510 par les formules de la norme (§ 6.2.3 et § 6.2.5) **sans passer
  par le code de calcul de la crate**, et vérifie l'égalité.
- **D10 — 500/510 calculé ou contrôlé** (révisé aux validations P1 — M2, M3, L4 — et P2 — M1). `VatReturn::payable_tax`
  vaut `None` : la crate le calcule avec `Options::rounding` (`Cent` par défaut, `FiveCentsInFavour` si
  `round_payable_to_5ct`). `Some(m)` : TVA-0006 contrôle que `m` est l'arrondi commercial au centime (demi loin de
  zéro : glossaire de la norme, « 5 à 9 au chiffre supérieur ») **ou** l'arrondi aux 5 centimes inférieurs, de
  l'impôt exact calculé **sur les lignes écrites** (après l'agrégation 383, D8), qui sont ce que l'AFC reçoit.
  Un `m` juste seulement sur les lignes d'origine, ou, à un demi-centime exact, le voisin **le plus proche de zéro**
  (950,54 pour 950,545 ; −950,54 pour −950,545), est **refusé** : on suppose que l'AFC le refuserait aussi
  (hypothèse tirée de la norme § 6.2.2 et § 7.5, non constatée au portail). L'appelant qui fournit `m` le calcule donc sur les lignes écrites (`tax::merge_acquisitions`,
  public) ; l'écran de la 3.2 affiche `Declaration::payable_tax`, celui du XML (P2, L5). `Options::rounding` est
  ignoré quand `payable_tax` est fourni.
- **D11 — Calcul exact** (révisé à la validation P1, M1). L'impôt se calcule en entiers, en 10⁻¹² franc (`i128`),
  **groupé par taux** : les bases d'un même taux s'additionnent d'abord exactement, une seule division par taux
  distinct. Les divisions nettes et de la méthode simple sont exactes à cette échelle ; les divisions brutes
  (`÷ (10 000 + t)`) gardent leur **reste**, et les restes se somment **exactement** sur le dénominateur commun des
  taux bruts distincts (arithmétique contrôlée). `ExactAmount` est donc **exact** : partie entière (plancher, en
  10⁻¹² franc) et un drapeau « reste non nul », qui suffit à arrondir juste au centime comme aux 5 centimes, en
  positif et en négatif (une frontière d'arrondi est un entier à cette échelle). Si le dénominateur commun déborde
  (plus de taux bruts distincts que l'`i128` ne permet, impossible avec les six taux publiés), refus
  `CALCULATION_OVERFLOW`. Net :
  `base × t / 100` ; brut (`grossOrNet = 2`) : `base × t / (100 + t)` ; acquisitions toujours nettes ; méthode
  simple : `base × t / 100` (base TVA comprise, taux net). Arrondi final seulement : au centime, demi loin de zéro ;
  ou aux 5 centimes **vers le bas** (`div_euclid`), ce qui est en faveur de l'assujetti qu'il paie ou reçoive (norme
  § 6.2.1 : 950,54 → 950,50 ; −950,51 → −950,55).
- **D12 — Signes de 500/510** : effective : `+ 3xx + 38x − 400 − 405 − 410 + 415 + 420` ; simple :
  `+ 3xx + 38x + 415` (norme, tableaux 22 et 25).
- **D13 — Éléments facultatifs.** `None` → élément omis ; `Some(0)` → élément écrit (`0.00` n'est pas vide). Le
  choix d'omettre un chiffre nul revient à l'appelant (la 3.1). `otherFlowsOfFunds` s'omet si ses deux montants
  sont `None`.
- **D14 — Le « contact ».** eCH-0217 2.0.0 ne porte **aucun** contact (ni personne, ni téléphone, ni adresse) :
  `generalInformation` n'a que l'UID et `organisationName` (nom inscrit au registre IDE). La crate prend donc
  `organisation_name` ; le contact reste dans Kesh, hors du fichier (C-5a-2).
- **D15 — Constatations traduisibles** (validation P1, M7). `Finding { code, message, params }` : `code` stable,
  `params` les valeurs nommées (`("rates", "2.6 %, 8.1 %")`…), `message` un **repli en français**. La 3.5b traduit
  par code et paramètres (clés i18n des quatre locales) ; elle n'affiche le repli qu'à défaut.
- **D16 — Bornes des montants** (validation P1, M5). Tout montant d'entrée est borné à ±(10¹⁷ − 1) centimes (quinze
  chiffres entiers, comme le prototype) : contrôle de forme `FORM`. Les sommes se font en `i128` ; la conversion du
  résultat en `i64` est contrôlée (`CALCULATION_OVERFLOW`).
- **D17 — TVA-0005 ne compte pas les acquisitions** (validation P1, M4). Le chiffre 299 se compare aux seules lignes
  `suppliesPerTaxRate` (3xx), dans les deux méthodes : le texte du contrôle (§ 7.5) dit « chiffres 300 – 34x », le
  prototype ne comptait pas 38x et son XML a été importé par le portail sans refus. Le tableau 27, qui liste aussi
  `acquisitionTax`, **diverge** du texte du contrôle (§ 7.5 renvoie pourtant au § 6.4) : Kesh suit le texte du
  contrôle. **Point non confirmé**, constante `TVA_0005_COUNTS_ACQUISITIONS = false` (P2, L1). Un test vérifie qu'une
  ligne 383 ne compte pas.

## Critères d'acceptation

1. **AC1 — Crate au workspace.** `crates/kesh-vat` membre du workspace, `version` = celle des autres crates
   (0.23.0), `edition.workspace`, `license.workspace`, `publish = false`, **aucune** dépendance ; `#![forbid(unsafe_code)]`,
   `#![deny(missing_docs)]` ; doc de module qui dit ce que la crate fait et ne fait pas. Aucune I/O dans `src/`
   (`grep -nE "std::(fs|net|process|env|time)" crates/kesh-vat/src` vide).
2. **AC2 — Modèle typé** (API ci-dessous) : montants en centimes `i64`, taux en centièmes de pour cent, dates et
   horodatage validés à la construction, `SubmissionType` (1, 2, 3), `FormOfReporting` (1 convenu, 2 reçu),
   `GrossOrNet` (1 net, 2 brut), `ReportingMethod::{Effective, SimpleTaxRate}`, `SimpleVariant::{NetTaxRate,
   FlatTaxRate}`.
3. **AC3 — Écrivain.** UTF-8 sans BOM, déclaration `<?xml version="1.0" encoding="UTF-8"?>`, racine et
   déclarations d'espaces de noms **identiques à l'exemple officiel**, indentation par tabulations, fins de ligne
   LF, une fin de ligne finale ; les cinq échappements de la norme (§ 4.1) ; textes réduits en `xs:token` ; montants
   toujours à deux décimales (`-1234.50`), taux sous leur forme la plus courte (`8.1`, `0`, `3.75`) ; ordre des
   éléments du XSD.
4. **AC4 — Exemple officiel.** Avec les valeurs de l'exemple officiel (méthode effective, tout facultatif présent,
   `business_checks = false`), le XML produit est identique au fichier officiel **à trois écarts près, documentés et
   seuls admis** : le commentaire d'outil de la première ligne n'est pas reproduit, la déclaration XML est écrite, et
   les fins de ligne sont LF (fin de ligne finale comprise). Test `#[ignore]` (D7) ; en CI, un test vérifie l'**ordre
   des éléments du XSD** sur un cas **synthétique** où tout facultatif est présent, sans les valeurs de l'exemple
   (P2, L4 : ne pas versionner le contenu de l'exemple tant que la licence est en suspens).
5. **AC5 — Contrôles de forme (toujours, refus)** : longueurs après réduction en `xs:token` (`organisationName`
   1-255, `businessReferenceId` 1-50, `manufacturer` et `product` 1-30, `productVersion` 1-10,
   `descriptionVariousDeduction` 0-50 ; réduction ASCII seule — espace, tabulation, LF, CR —, L1) ; caractères
   interdits en XML 1.0 refusés dans tous les textes (U+0000 à U+001F hors blancs, U+FFFE, U+FFFF) ; montants
   bornés (D16) ; au plus 100 lignes `suppliesPerTaxRate`, **dans les deux méthodes** (P2, L7) ; `activityID` de 5 caractères exactement ; `reportingPeriodFrom` ≤ `reportingPeriodTill`.
6. **AC6 — Contrôles métier (refus, sauf TVA-0003 qui avertit)** :
   - **TVA-0005** : `200 − (220 + 221 + 225 + 230 + 235 + 280)` = somme des bases `suppliesPerTaxRate`, au centime,
     dans les deux méthodes ; les acquisitions n'y comptent pas (D17) ;
   - **TVA-0006** : D10 ;
   - **TVA-0007** : taux de `suppliesPerTaxRate` (effective) et de `acquisitionTax` (les deux méthodes) parmi
     `PUBLISHED_RATES` (8.1, 2.6, 3.8, 7.7, 2.5, 3.7 : taux en vigueur depuis 2024 et de 2018 à 2023, une prestation
     antérieure pouvant se déclarer plus tard) ; les taux nets de la méthode simple ne sont pas contrôlés ici
     (TVA-0008 : seuls ceux accordés par l'AFC, que la 3.5b connaîtra par les réglages) ;
   - **UID_CHECK_DIGIT** : D5 ;
   - **ACTIVITY_ID** : un `activityID` est cinq chiffres, ou un code technique `T0001` à `T0020` dont le taux est
     **celui du tableau 15 de la norme** (constante `TECHNICAL_ACTIVITY_IDS`) ;
   - **SIMPLE_METHOD_BEFORE_2025** : `simpleTaxRateMethod` refusé pour une période qui commence avant le 01.01.2025 ;
   - **DUPLICATE_RATE** : deux lignes `suppliesPerTaxRate` au même taux (effective) — la norme veut un cumul par
     taux (§ 3.2) ; idem deux lignes au même couple (`activityID`, taux) en méthode simple ;
   - **TVA-0003 (avertissement)** : période qui ne commence pas un 1er ou ne finit pas le dernier jour d'un mois ;
     durée hors {1, 3, 12} mois (effective), {6, 12} (TDFN), {3, 12} (taux forfaitaire) ; type 3 sur une durée autre
     que 12 mois. Avertir et non refuser : l'AFC admet des dérogations (début ou fin d'assujettissement, exercice
     annuel), que Kesh ne connaît pas (principe 5 de la conception).
   - **Limite connue (L8)** : TVA-0007 accepte les six taux quelle que soit la période (7,7 % sur 2025 passe, une
     prestation de 2023 pouvant s'y déclarer) ; la 3.5b peut avertir par la date des lignes.
7. **AC7 — Ligne 383** : D8. Jamais plus d'un élément `acquisitionTax` écrit, quelle que soit la méthode.
8. **AC8 — 500/510** : D9, D10, D11, D12. Exemples de la norme : arrondi aux 5 centimes de 950,54 → 950,50 et de
   −950,51 → −950,55. Le test de D9 tourne aussi avec `payable_tax` **fourni** (P2, M1). Deux tests de valeur brute
   négative sur la même partie entière, avec et sans reste, rendent deux arrondis différents (P2, L6). Un
   demi-centime exact, positif et négatif, s'arrondit loin de zéro, et le voisin le plus proche de zéro est refusé
   (P2, M1 ; P3, M1).
9. **AC9 — Tests en CI (sans fichier externe)** : un test **par méthode** (effective nette, effective brute, TDFN,
   taux forfaitaire) et **par type** (1, 2, 3 — le type 3 avec des montants négatifs, un delta) ; refus et
   avertissements de chaque contrôle d'AC5 et d'AC6 nommés par leur code ; pour un refus de **forme**, le test
   asserte aussi les paramètres `element` et `rule` (`length`, `xml_char`, `period_order`, `amount_bound`,
   `max_lines`), et un cas voisin admis passe (P2, M3) ; le test de D9 (relecture du XML) ; les
   tests (unitaires et d'intégration) et la documentation de `src/` n'empruntent **aucune** donnée du prototype
   (noms, UID, montants, y compris ceux de ses propres tests unitaires) : sociétés fictives, UID fictifs de la plage
   `CHE10000…` **calculés** (chiffre de contrôle juste), montants inventés. Contrôle **hors dépôt** au Dev Agent
   Record : `grep` des chaînes sensibles du prototype contre `crates/kesh-vat`, résultat vide consigné, sans recopier
   les chaînes (M6). Les fixtures vivent dans `tests/common/mod.rs`, partagé par AC9 et AC10 (M8).
10. **AC10 — Tests XSD (`#[ignore]`, D7)** : chaque XML produit par les tests d'AC9 (les quatre méthodes, les trois
    types, un nom à échapper) est **valide** contre le XSD, et le test **asserte le nombre** de fichiers validés ; sans
    validateur (ni `xmllint` ni lxml), le test **échoue** ; le catalogue mappe **tous** les XSD du répertoire
    (imports transitifs d'eCH-0108 compris, L6) ; une **sonde négative** (montant à trois décimales) est **refusée**
    et la sortie du validateur **nomme l'élément fautif** (pour qu'un import non résolu ne passe pas pour un refus) ; l'exemple officiel est régénéré à l'identique (AC4). Ces tests ont tourné au moins
    une fois, et leur sortie est au journal de gate.
11. **AC11 — Gates** : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
    `cargo test -p kesh-vat` verts ; nextest complet du workspace une fois (le workspace change) ;
    `RUSTDOCFLAGS="-D warnings" cargo doc -p kesh-vat --no-deps` vert.
12. **AC12 — Points non confirmés, en constantes nommées et testées** (conception § 11 point 3 ; P2, M4) : chacun a
    sa constante, une doc « point non confirmé » ou « source », et un test qui l'exerce (par le comportement) :
    `PUBLISHED_RATES` (TVA-0007), `TECHNICAL_ACTIVITY_IDS` (tableau 15), `SIMPLE_METHOD_FIRST_DAY` (01.01.2025),
    `PERIOD_MONTHS_EFFECTIVE`, `PERIOD_MONTHS_NET_TAX_RATE`, `PERIOD_MONTHS_FLAT_TAX_RATE` (non confirmé),
    `PERIOD_MONTHS_ANNUAL_RECONCILIATION` (TVA-0003), `TVA_0005_COUNTS_ACQUISITIONS` (non confirmé, D17),
    `MAX_ABS_CENTS` (D16). L'arrondi commercial au centime n'est plus un point ouvert (glossaire de la norme, D10).

## API publique (contrat de la 3.5b)

```rust
// amount
pub struct Amount(i64);            // centimes ; from_cents, cents, parse("-1234.5"), Display "-1234.50"
pub struct TaxRate(u32);           // centièmes de % (0..=10_000) ; from_hundredths, parse("8.1"), Display "8.1"
// date
pub struct Date { .. }             // new(y, m, d) / parse("AAAA-MM-JJ"), années 1 à 9999 ; year(), month(), day()
pub struct Timestamp { .. }        // UTC ; from_unix_seconds(i64) -> Result / parse("AAAA-MM-JJThh:mm:ssZ")
// uid
pub struct Uid(String);            // parse (motif, normalisé "CHE123456789") ; has_valid_check_digit()
// model
pub struct VatReturn { pub general: GeneralInformation, pub turnover: TurnoverComputation,
                       pub method: ReportingMethod, pub payable_tax: Option<Amount>,
                       pub other_flows: OtherFlowsOfFunds }
pub struct GeneralInformation { uid, organisation_name, generation_time, reporting_period_from,
                       reporting_period_till, type_of_submission: SubmissionType,
                       form_of_reporting: FormOfReporting, business_reference_id,
                       sending_application: SendingApplication }
pub struct TurnoverComputation { total_consideration /*200*/, supplies_to_foreign_countries /*220*/,
                       supplies_abroad /*221*/, transfer_notification_procedure /*225*/,
                       supplies_exempt_from_tax /*230*/, reduction_of_consideration /*235*/,
                       various_deduction: Option<VariousDeduction> /*280*/ }
pub enum ReportingMethod { Effective(EffectiveMethod), SimpleTaxRate(SimpleTaxRateMethod) }
pub struct EffectiveMethod { gross_or_net, opted /*205*/, supplies_per_tax_rate: Vec<RatedTurnover> /*3xx*/,
                       acquisition_tax: Vec<RatedTurnover> /*38x*/, input_tax_material_and_services /*400*/,
                       input_tax_investments /*405*/, subsequent_input_tax_deduction /*410*/,
                       input_tax_corrections /*415*/, input_tax_reductions /*420*/ }
pub struct SimpleTaxRateMethod { variant: SimpleVariant, supplies_per_activity: Vec<ActivityTurnover>,
                       acquisition_tax: Vec<RatedTurnover>, input_tax_corrections /*415*/ }
pub struct ActivityTurnover { activity_id: ActivityId, tax_rate, turnover }  // ActivityId::parse : 5 chiffres ou T + 4
pub struct OtherFlowsOfFunds { subsidies /*900*/, donations /*910*/ }
// generate
pub struct Options { pub rounding: Rounding, pub business_checks: bool }   // Default : Cent, true
pub enum Rounding { Cent, FiveCentsInFavour }
pub fn generate(ret: &VatReturn, opts: &Options) -> Result<Declaration, Rejection>;
pub struct Declaration { pub xml: String, pub payable_tax: Amount,      // payable_tax : celui du XML
                         pub warnings: Vec<Finding>, pub notices: Vec<Finding> }
pub struct Rejection { pub errors: Vec<Finding>, pub warnings: Vec<Finding> }
pub struct Finding { pub code: FindingCode, pub message: String,        // message : repli français (D15)
                     pub params: Vec<(&'static str, String)> }
// tax (public, pour le formulaire de la 3.1/3.2)
pub struct ExactAmount { .. }      // plancher en 10⁻¹² fr. + drapeau « reste non nul » (D11)
pub struct Overflow;               // débordement : CALCULATION_OVERFLOW
pub fn exact_tax(method: &ReportingMethod) -> Result<ExactAmount, Overflow>;   // sur les lignes passées
pub fn merge_acquisitions(lines: &[RatedTurnover]) -> Result<Option<MergedAcquisition>, Overflow>;
pub struct MergedAcquisition { pub line, pub rates, pub original_tax, pub merged_tax }
// TaxRate::from_hundredths et Timestamp::from_unix_seconds rendent un Result (ParseError).
pub fn round(exact: ExactAmount, rounding: Rounding) -> Result<Amount, Overflow>;
pub fn admissible_roundings(exact: ExactAmount) -> Result<[Amount; 2], Overflow>;   // TVA-0006
// (bloc non exhaustif : accesseurs d'ExactAmount, UNITS_PER_CENT, constantes de checks)
```

`generate` **réunit tous** les refus (il ne s'arrête pas au premier), pour que l'écran de la 3.5b les montre en une
fois.

## Tâches

- [x] T1 — Crate, workspace, docs de module (AC1).
- [x] T2 — Tests d'abord : unitaires des types (montants, taux, dates, horodatage, UID, échappement, `xs:token`),
  puis tests d'intégration `tests/` d'AC9 (rouges), puis tests `#[ignore]` d'AC10 et le script
  `tests/xsd/validate.py`.
- [x] T3 — `amount`, `date`, `uid` (AC2).
- [x] T4 — `model`, `tax` (D11, D12), agrégation 383 (D8).
- [x] T5 — `checks` (AC5, AC6), `generate`, `xml` (AC3).
- [ ] T6 — Gates (AC11) ; passage des tests `--ignored` avec la copie locale (AC10), journal.

## Dev Notes

- **Prototype** (lecture seule, hors dépôt, jamais copié : ni ses entrées JSON, ni ses UID, montants ou noms) : la
  logique de `Montant`, `Taux`, `normaliser_uid`, `impot_exact`, `arrondir`, `controler`, `ecrire_xml`, `horodatage`
  se porte ; son lecteur JSON **ne se porte pas** (l'entrée est une structure typée).
- **Norme** : eCH-0217 2.0.0 (2025-09-08), § 4.1 (forme), § 5.3 (types), tableau 15 (codes techniques), § 6.2 à
  6.4 (calculs), § 7 (contrôles). XSD : `eCH-0217-2-0-0.xsd` importe eCH-0108 v7 (`uidType` : token de 12,
  `CHE[1-9][0-9]{8}` ; `unitNameType` : token 1-255) et eCH-0058 v5 (`businessReferenceIdType` : token 1-50 ;
  `sendingApplicationType`).
- **Coquilles de la norme** (L7) : tableau 25 écrit `netTaxRateMethod.acquisitionTax` (lire
  `simpleTaxRateMethod`) ; tableau 14 type `activityId` en `amountType` (le XSD : token de 5) ; § 4.1 écrit `&quot`
  sans point-virgule. Une `descriptionVariousDeduction` vide s'écrit `<…></…>` (minLength 0 : chaîne vide explicite).
- **`Options::business_checks`** (L2) : public pour la seule régénération de l'exemple officiel ; la doc dit que le
  code de production le laisse à vrai.
- **Notes de version** : aucune pour cette story (rien d'appelé) ; la 3.5b les écrira.
- **Écarts au XSD à connaître** : l'élément est `activityID` (D majuscule) au XSD, `activityId` dans le texte de la
  norme ; le XSD fait foi.
- **Non couvert, renvoyé** : TVA-0001 (le XSD, couvert par AC10 hors CI), TVA-0002 (méthode enregistrée à l'AFC),
  TVA-0004 (un seul premier dépôt : le registre des dépôts est en TVA-4), TVA-0008 (taux nets accordés : la 3.5b,
  par les réglages), TVA-0009 (UID enregistré).
- **Fichiers** : `Cargo.toml` (membre), `Cargo.lock` (régénéré), `crates/kesh-vat/**`. Rien d'autre.

## Change Log

- 2026-12-03 — Fiche créée (bmad-create-story).
- 2026-12-03 — **Validation P1** (modèle A, passe complète, prompt `83-5a-crate-kesh-vat-validation-prompt-p1.md`) :
  0 CRITICAL, 0 HIGH, **8 MEDIUM**, 9 LOW, six axes déclarés exercés (compilation non exercée, interdite). Tous
  remédiés dans la fiche : M1 → D11 exact (restes sommés) ; M2, M3, L4 → D10 ; M4 → D17 ; M5 → D16 ; M6 → AC9 ;
  M7 → D15 ; M8 → AC9, AC10 ; L1 → AC5 ; L2, L7 → Dev Notes ; L3 (déjà au brouillon : années 1 à 9999) ; L5 → D9 ;
  L6 → AC10 ; L8 → AC6 ; L9 → AC11, Dev Notes. Le validateur a signalé un brouillon de code non suivi dans
  `crates/kesh-vat/` : écrit pendant la passe, **avant** la fin de la validation ; il sera repris contre la fiche
  remédiée au développement, et la boucle de validation continue.
- 2026-12-03 — **Validation P2** (modèle B, passe complète, prompt `83-5a-crate-kesh-vat-validation-prompt-p2.md`) :
  0 CRITICAL, 0 HIGH, **4 MEDIUM**, 8 LOW ; axes 1 à 4 exercés, conformité au `CLAUDE.md` partiellement (rien
  d'exécuté), tests du prototype survolés. Remédiés : M1 → D10 (TVA-0006 sur les seules lignes écrites, arrondi
  commercial seul, test de D9 avec 500 fourni) ; M2 → bloc API aligné sur D11, D15, D16 ; M3 → AC9 (paramètres
  `element` et `rule`) ; M4 → AC12 ; L1 → D17 ; L2 → écarts voulus écrits sous la recopie ; L3 → D5 ; L4 → AC4 ;
  L5 → D10 ; L6 → AC8 ; L7 → AC5 ; L8 → statut, D14 replacée. Le brouillon de code a suivi (TVA-0006, paramètres de
  forme, constante de D17, ordre du XSD sur un cas synthétique). Signal de découpage : sévérité P1 → P2 en baisse
  (8 → 4 MEDIUM), défauts distincts, aucun recyclage : pas de découpage.
- 2026-12-03 — **Validation P3 ciblée** (modèle C, une lentille sur le commit de la remédiation P2, prompt
  `83-5a-crate-kesh-vat-validation-prompt-p3-ciblee.md`) : 0 CRITICAL, 0 HIGH, **2 MEDIUM**, 5 LOW ; vérifié : fiche,
  `src/`, constantes d'AC12, bloc API ; non vérifié : valeurs de la norme, conception, exécution. Remédiés : M1 →
  D10 et AC8 (« voisin le plus proche de zéro », non « inférieur », faux en négatif) ; M2 → doc de
  `Rounding::Cent` (gardait « les deux voisins », résidu de la règle de la P1 : symptôme grepé, « deux voisins »
  n'apparaît plus ni dans `crates/kesh-vat` ni dans la fiche hors Change Log) ; L1 → sources des deux constantes
  de durée (couvertes par `tva_0003_period_warnings` : TDFN au trimestre, concordance au trimestre) ; L2 → recopie ;
  L3 → D10 dit l'hypothèse ; L4 → bloc API ; L5 → ordre AC11, AC12. Un MEDIUM appelle une passe de plus (P4).
- 2026-12-03 — **Validation P4 ciblée** (modèle A, une lentille sur le commit de la remédiation P3, prompt
  `83-5a-crate-kesh-vat-validation-prompt-p4-ciblee.md`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM**, 4 LOW ; vérifié :
  diff, fiche, signatures et tests du demi-centime ; non vérifié : norme, exécution. LOW remédiés : D8 (hypothèse),
  bloc API (`admissible_roundings`, noms des paramètres), AC12 (test par le comportement), doc de `PUBLISHED_RATES`
  (source). **Validation terminée** : tendance 8 → 4 → 2 → 0 MEDIUM, modèles modèle A, modèle B, modèle C (ciblée), modèle A
  (ciblée) ; les LOW de la P4 ne touchent que la fiche et un doc-comment.
- 2026-12-03 — **Développement** (bmad-dev-story) : crate `kesh-vat` et ses tests ; gates : `cargo fmt --check`
  vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert (journal `kesh-gate-logs/tva-3-xml/
  clippy-workspace.log`) ; `cargo test -p kesh-vat` 49 passés, 3 ignorés ; tests ignorés joués avec la copie locale,
  3 passés ; `RUSTDOCFLAGS="-D warnings" cargo doc -p kesh-vat --no-deps` vert. Nextest complet du workspace : à la
  fin de la boucle de revue, au dernier commit de code.
- 2026-12-03 — **Revue de code P1** (modèle B, passe complète, trois lentilles — chasseur aveugle, cas limites, auditeur
  d'acceptation —, prompt `83-5a-crate-kesh-vat-review-prompt-p1.md`) : 0 CRITICAL, 0 HIGH, **4 MEDIUM**, 6 LOW ;
  non exercés : exécution (interdite), catalogue `xmllint`, glossaire de la norme, contrôle des données du
  prototype (hors de portée de la lentille ; fait par le développement, ci-dessous). Remédiés, LOW compris (correctifs
  dans le périmètre) :
  - M1 — aucun test ne distinguait 500 « lignes écrites » de « lignes d'origine » : fixture `effective_mixed_383`
    (5 280,16 écrit, 5 280,17 sur l'origine) et test `tva_0006_is_checked_on_the_written_383_line_not_the_original_lines` ;
    **mutation** jouée (`exact_tax(&ret.method)` dans `generate`) : le test rougit, puis code restauré ;
  - M2 — le test de D9 ne voyait que des montants multiples de 5 centimes : cas inexact et cas 383 agrégé ajoutés
    (21 vérifications), montant écrit multiple de 5 centimes sous `FiveCentsInFavour` ;
  - M3 — doc de `tax::exact_tax` qui gardait « lignes d'origine » (résidu de la P1 de validation) : corrigée ; symptôme
    grepé (`lignes d'origine` : restent TVA-0007 et `MergedAcquisition::original_tax`, justes) ;
  - M4 — les valeurs de l'exemple officiel tournaient en CI : `official_example()` déplacée dans `tests/xsd.rs` (tests
    ignorés seulement) ; les deux tests de CI qui l'employaient passent sur des cas synthétiques ;
  - L1 — `round` et `merge_acquisitions` en arithmétique contrôlée (test aux extrêmes `i128`), doc de
    `TaxRate::new_const` (panique hors constante) ; L2 — montants **calculés** (500, base 383) bornés comme les
    entrées (D16), test ; L3 — paramètres `rule` et `method` pour TVA-0003 et `ACTIVITY_ID` ; L4 — éléments et voisins
    admis des refus de forme ; L5 — commentaire de test ; L6 — catalogue `xmllint` par processus, chemin encodé ;
    **la branche `xmllint` n'a jamais tourné** (absent de la station), seule la branche lxml est éprouvée.
  Gates ciblés : `cargo test -p kesh-vat` 52 passés (21 + 19 + 11 + 1), 3 ignorés ; tests ignorés avec la copie
  locale : 3 passés, 8 XML valides (journal `xsd-ignored-r1.log`) ; clippy `-p kesh-vat` et `cargo doc` verts.
- 2026-12-03 — **Revue de code P2** (modèle A, passe complète, trois lentilles, prompt
  `83-5a-crate-kesh-vat-review-prompt-p2.md`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM**, 8 LOW ; non exercés : exécution,
  `validate.py`, glossaire. Les huit LOW sont dans le périmètre et corrigés dans la story (règle des LOW de revue),
  ce qui touche la production : la boucle se rouvre sur une passe ciblée (P3).
  - L1 — `round` près de `i128::MIN` : soustraction et addition contrôlées, test à `i128::MIN + 1` ;
  - L2 — un montant d'entrée hors borne n'est plus signalé deux fois : D16 ne contrôle que 500 calculé par la crate
    et une ligne 383 issue d'une agrégation ;
  - L3 — test de la borne sur 500 calculé (`computed_payable_tax_stays_within_the_bound`) ;
  - L4 — test `calculation_overflow_is_a_refusal` (cent taux bruts distincts), `debug_assert` sur un refus vide ;
  - L5 — paramètres `rule`, `expected_rate`, `method`, `months`, `allowed` assertés ;
  - L6 — ligne 383 à signes mélangés et à impôt total nul (`merge_mixed_signs_and_a_zero_total`) ;
  - L7 — l'UID et l'horodatage de l'exemple officiel retirés des tests de CI et des doc-comments (valeurs inventées) ;
    ils ne vivent plus que dans `tests/xsd.rs` ;
  - L8 — doc de module de `xml.rs` : l'exception de la chaîne vide explicite.
  Gates ciblés : `cargo test -p kesh-vat` 55 passés (22 + 21 + 11 + 1), 3 ignorés ; tests ignorés : 3 passés, 8 XML
  valides (`xsd-ignored-r2.log`) ; clippy `-p kesh-vat`, `cargo doc` verts.
- 2026-12-03 — **Revue de code P3 ciblée** (modèle C, une lentille sur le commit `7bab5af51`, prompt
  `83-5a-crate-kesh-vat-review-prompt-p3-ciblee.md`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM**, 3 LOW, tous trois sur des
  commentaires ; vérifié : `round` (−10,025 avec et sans reste, −999,945, extrêmes), `unreachable!` et
  `debug_assert!` inatteignables, montants des tests, UID et horodatage remplacés, mutations pensées ; non vérifié :
  exécution, XSD pour la chaîne vide. Remédiés **sans changer le comportement** : commentaire de la borne D16 (il
  promettait « pas de double signalement » ; limite écrite : une ligne 383 d'entrée hors borne agrégée avec une autre
  au même taux est signalée deux fois, sans effet sur l'acceptation), commentaire du test de borne de 500, doc de
  module de `xml.rs`. **Boucle de revue close** : tendance 4 → 0 → 0 MEDIUM (P1 modèle B, P2 modèle A, P3 ciblée modèle C).
- 2026-12-03 — **Gate complet** (nextest, profil `ci`, base `kesh_tva3x_gate` remise à zéro sur dev4, place 2) au
  commit `7bab5af51` : 7356 exécutés, **7355 passés, 1 échec**, 23 ignorés — `textes_coherents::
  aucun_chemin_de_station_dans_les_fichiers_versionnes` : les six prompts de passe de cette story citaient des
  chemins absolus de la station. Corrigé (chemins remplacés par `<worktree>`, `<copie locale des XSD>`…), binaire
  `textes_coherents` rejoué : 40/40. Gate complet rejoué au commit final (ci-dessous, Dev Agent Record).

## Dev Agent Record

### Agent Model Used

Agent de développement en autonomie (orchestrateur de l'epic), 2026-12-03.

### Completion Notes List

- **Ordre de travail, déclaré** : un brouillon de `amount`, `date`, `uid`, `model`, `tax`, `xml` a été écrit pendant
  la validation P1 (le validateur l'a signalé) ; il a été repris contre la fiche remédiée (P1 à P4). Les tests
  d'intégration (`tests/methods.rs`, `tests/checks.rs`, `tests/xsd.rs`) ont été écrits avant `checks` et
  `generate` dans leur forme finale ; leurs montants attendus sont calculés à la main dans les doc-comments des
  fixtures (`tests/common/mod.rs`), non relus depuis le code.
- **Tests** (`cargo test -p kesh-vat`, au commit de développement) : unitaires 20 ; `tests/checks.rs` 17 ;
  `tests/methods.rs` 11 ; doctest 1 ; `tests/xsd.rs` 3 ignorés. Total 49 exécutés, 0 échec. *(Après la revue P1 :
  21, 19, 11, 1 = 52 ; voir le Change Log.)*
- **Tests XSD (AC10, AC4)**, joués au gate local avec la copie locale des XSD et de l'exemple (lxml, `xmllint`
  absent de la station) : `KESH_ECH0217_DIR=<copie locale> cargo test -p kesh-vat --test xsd -- --ignored` → **3
  passés** : huit XML valides (effective nette type 1, brute type 2, type 3 négatif, TDFN, forfait, nom à échapper,
  383 agrégée, exemple), sonde négative refusée sur `totalConsideration` (« fractionDigits »), exemple officiel
  régénéré à l'identique aux trois écarts près. Journal : `kesh-gate-logs/tva-3-xml/xsd-ignored.log`. Sans la
  variable, les trois tests échouent en la nommant (constaté).
- **Données réelles (AC9, M6)** : `grep` hors dépôt des chaînes sensibles du prototype (UID, nom, montants de ses
  entrées et de ses tests) contre `crates/kesh-vat` : **deux** occurrences trouvées au premier passage — deux
  montants recopiés des tests unitaires du prototype dans `amount.rs` —, remplacées par des montants inventés ;
  second passage **vide**. Aucun chemin `/home/` dans la crate.
- **AC1** : `grep -rnE "std::(fs|net|process|env|time)" crates/kesh-vat/src` vide.
- **Gate complet final** au commit `b51a8e830` (dernier commit de code) : `cargo nextest run --profile ci`, base
  `kesh_tva3x_gate` remise à zéro sur dev4 (3309), place 2 de la station : **7356 exécutés, 7356 passés, 23
  ignorés** (journal `kesh-gate-logs/tva-3-xml/full-nextest-final.log`) ; `cargo fmt --check` et
  `cargo clippy -p kesh-vat --all-targets -D warnings` verts au même commit ; `cargo clippy --workspace --all-targets
  -D warnings` vert au commit de développement (`clippy-workspace.log` ; depuis, seule `kesh-vat` a changé). Pas
  d'E2E : aucun frontend ni route touchés, la crate n'est appelée par rien.
- **Branche `xmllint` des tests XSD** : jamais exécutée (outil absent de la station) ; seule la branche lxml est
  éprouvée.
- **Écart au prototype** : `xs:token` réduit les seuls blancs XML (le prototype réduisait aussi les blancs Unicode,
  comme l'espace insécable) ; test `escaping_and_tokens`.

### File List

- `Cargo.toml` (membre `crates/kesh-vat`), `Cargo.lock`
- `crates/kesh-vat/Cargo.toml`
- `crates/kesh-vat/src/{lib,amount,date,uid,model,tax,checks,xml}.rs`
- `crates/kesh-vat/tests/{methods,checks,xsd}.rs`, `crates/kesh-vat/tests/common/mod.rs`,
  `crates/kesh-vat/tests/xsd/validate.py`
