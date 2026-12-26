# Story 86-5a1 — Formulaire, concordance de période et XML TDFN, côté serveur

Status: review

<!-- Fiche née le 2026-12-10 du découpage de la fiche 86-5a (`86-5a-formulaire-tdfn-serveur.md`, statut `split`),
sur l'arbitrage C-0-18 du registre : 86-5a1 (calcul du formulaire TDFN, concordance de période, XML, instantané et sa
conversion — le XML d'un brouillon se tire de l'instantané) puis 86-5a2 (dépôts, brouillon périmé, rectificatif,
concordance annuelle, gel du taux net). La fiche d'origine avait été écrite par bmad-create-story le 2026-12-10, en
autonomie, sur `epic/tva-6-tdfn` (tête e839c4990 ; le code de `crates/`, `frontend/` et `docs/` y est celui de
75f6a73c5 : Epics 81, 82, la partie « gels » de l'Epic 88, l'Epic 83 jusqu'à 83-5b, l'Epic 84 de 84-1 à 84-5). Fiches
sœurs lues alors : 86-1, 86-2, 86-3, 86-6, 86-7, 86-8 (depuis : 86-1 se découpe en 86-1a et 86-1b, 86-4 en 86-4a et
86-4b ; ex-86-6, ex-86-7 et ex-86-8 sortent de l'epic — C-0-16, C-0-17, C-0-18 ; les renvois ci-dessous visent la
partie qui livre). Ce que cette story attend de chacune est à la section « Dépendances » et se recontrôle à la
validation et à l'étape 0 (T0). Lignes citées : e839c4990. Les numéros d'AC sont renumérotés (table de
correspondance ci-dessous) ; les choix `C-5a-n` et les questions `Q-5a-n` gardent leur numéro d'origine. -->

## Story

En tant qu'**assujetti qui décompte selon la méthode des taux de la dette fiscale nette (TDFN)**,
je veux que Kesh calcule le **formulaire de décompte TDFN** depuis mes lignes codées — chiffre 200 TVA comprise,
déductions, **le chiffre 323 détaillé par activité** (chiffre d'affaires TVA comprise × taux net de l'année), impôt
sur les acquisitions (383), total 399, corrections 415 et leur total 479, 500/510 —, en contrôle la concordance sur la période, et en écrive le **XML
`simpleTaxRateMethod`** depuis le formulaire ou l'instantané d'un décompte,
afin de remettre à l'AFC un décompte qui se reproduit depuis mes livres.

- Epic **86** (« TDFN et taux forfaitaires », TVA-6 de la conception), story **86-5a1**, première partie de l'ex-86-5a
  (C-0-5, découpée par C-0-18). Fichier d'epic : `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`,
  ligne 86-5a1.
- **86-5a2** (dépôts, brouillon périmé, rectificatif, concordance annuelle, avertissement du taux net changé après un
  dépôt) **dépend de cette
  story**.
- **Serveur seul** ; l'écran, le PDF et le CSV du formulaire TDFN sont la 86-5b.
- **Aucune migration** (celle de l'epic est 86-1a ; `vat_returns.method` admet déjà `net_tax_rate`, Epic 84). Les
  migrations connues d'autres epics (`20261215000001`, Epic 84 bis ; `20261216000001`, Epic 87) ne touchent rien de ce
  que cette story lit ; celles de l'Epic 85, sur la branche depuis `4e93e7a1a` (`20261214000001_vat_documents`,
  `20261217000001_invoice_reverse_charge` : `vat_codes.reverse_charge`, `invoices.reverse_charge`), non plus — la case
  d'autoliquidation ne change aucun chiffre ; `20261218000001` (86-1a) reste la dernière de la branche de l'epic (109
  migrations au relevé du 2026-12-17, `ls crates/kesh-db/migrations/*.sql | wc -l`).
- **Contrat de l'API** : ⚠️ deux changements (`b`) — formulaire, concordance de période et XML servis pour une année
  en TDFN (`200` au lieu de `409 VAT_FORM_UNAVAILABLE` / `method_not_served`), export PDF/CSV compris (mise en page
  effective jusqu'à 86-5b, C-5a-11) ; réponse du formulaire augmentée (chiffres par activité, champs des contributions
  et des avertissements ; `method` y est déjà, `vat_form.rs:812-813`). Le motif levé ici ouvre du même coup les dépôts
  et la concordance annuelle d'une année TDFN, dont le traitement des activités est à **86-5a2** (§ Pièges, « État
  intermédiaire ») ; le troisième changement de contrat de l'ex-86-5a, `409 VAT_NET_RATE_FROZEN`, n'existe plus : 86-5a2
  le remplace par l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` (décision du décideur TVA du 2026-12-17).
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.

### Correspondance des critères (ex-86-5a → 86-5a1)

| Ancien AC (86-5a) | Nouvel AC (86-5a1) |
|---|---|
| AC-A1 | AC-1 |
| AC-B1 à AC-B12 | AC-2 à AC-13 (dans l'ordre : B1 → 2, B2 → 3, B3 → 4, B4 → 5, B5 → 6, B6 → 7, B7 → 8, B8 → 9, B9 → 10, B10 → 11, B11 → 12, B12 → 13) |
| AC-C1 à AC-C4 | AC-14 à AC-17 |
| AC-C5 | → 86-5a2 AC-1 |
| AC-D1 | AC-18 (instantané, tests purs) ; ses deux tests e2e (concordance annuelle sans taux, brouillon refusé) → 86-5a2 AC-2 |
| AC-D2 | AC-19 |
| AC-D3 à AC-D7 | → 86-5a2 AC-3 à AC-7 |
| AC-E1 à AC-E4 | AC-20 à AC-23 (le XML type 2 d'un rectificatif s'exerce par l'e2e de 86-5a2 AC-4) |
| AC-F1 à AC-F4 | → 86-5a2 AC-8 à AC-11 |
| AC-G1 à AC-G4 | AC-24 à AC-27 |
| AC-G5 | AC-28 (formulaire, concordance, XML, motifs, avertissements) ; dépôts, concordance annuelle, brouillon périmé et `VAT_NET_RATE_FROZEN` (devenu l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING`, 2026-12-17) → 86-5a2 AC-12 |
| AC-G6 | AC-29 (trois titres d'avertissement) ; `vat-net-rate-frozen` (devenue la clé de l'avis de l'écran, 2026-12-17) → 86-5a2 AC-13 |
| AC-G7 | → 86-5a2 AC-14 |
| AC-H1 | AC-30 (`:532`, `:558`, `:560`, `:564` à `4e93e7a1a`) ; `:646` et la conformité → 86-5a2 AC-15 |

## Ce que la conception et le droit demandent (recopié, fait foi pour le développement)

- **Conception § 3.1, « En TDFN et en taux forfaitaire »** (`simpleTaxRateMethod`, depuis 2025) : « 200 est le chiffre
  d'affaires **TVA comprise** (eCH-0217, ch. 3.2). Les chiffres par activité donnent la base TVA comprise × le taux net
  de l'année. Viennent ensuite 415 (corrections) et 500. *La liste exacte des chiffres TDFN depuis 2025 est à
  confirmer* (`droit-tva.md` § 11.5). » Les autres règles du § 3.1 valent : chaque chiffre est une somme de lignes
  codées datées de la période ; 500/510 arrondis aux 5 centimes en faveur de l'assujetti si `round_payable_to_5ct` ;
  rapports intermédiaires « provisoire ».
- **Conception § 1.4** : « la ligne de vente porte un code d'activité, en rôle `base`, pour le montant **TVA
  comprise**. Elle n'a **aucune ligne de TVA**. L'impôt se calcule au décompte et s'écrit une fois, à la
  comptabilisation (§ 6.3). » `vat_net_rates` donne « le taux net de l'année, tel que l'AFC l'a accordé ».
- **Conception § 3.2** (concordance) : elle compare « l'impôt du formulaire au **mouvement complet** des comptes de TVA
  due et d'impôt préalable », sans jointure aux documents, et liste chaque écart ligne à ligne. *En TDFN, aucun compte
  de TVA ne bouge pendant la période* : cette fiche définit ce que la concordance compare (§ « Le modèle », point 6).
- **Conception § 5** : `simpleTaxRateMethod` par activité (élément `activityID`, graphie du XSD, qui fait foi ; la
  spécification écrit `activityId`) (TDFN et taux forfaitaires dès 2025) ;
  `netTaxRateMethod` et `flatTaxRateMethod` (périodes jusqu'au 31.12.2024) hors périmètre ; arrondi à deux décimales,
  sans arrondi intermédiaire ; 5 centimes seulement pour 500/510.
- **Conception § 4 et § 6.1** (rectificatif, concordance annuelle, gel du taux net, devenu avertissement) : traitées par **86-5a2** ; cette story pose
  l'instantané qu'elles lisent. (§ 6.1 pour le taux net : dépassée par la décision du décideur TVA du 2026-12-17 — un
  taux net changé après un dépôt avertit, il n'est jamais refusé ; 86-5a2.)
- **Droit** (`droit-tva.md` § 1, 1.2, 9.1, 9.2, 9.3) : TDFN = contre-prestations imposables **TVA comprise** × taux
  autorisé, impôt préalable non déduit (art. 37 LTVA) ; eCH-0217 ch. 3.2 : « les montants des chiffres d'affaires
  doivent toujours être indiqués bruts pour la méthode des taux de la dette fiscale » ; éléments de la méthode simple :
  `suppliesPerTaxRate` par activité, `acquisitionTax`, `inputTaxCorrections` (415), `payableTax` ; TVA-0003 : semestre
  ou année en TDFN ; TVA-0005 : 299 = somme des chiffres d'affaires par taux (ici par activité). **§ 11.5** : les
  chiffres du formulaire TDFN depuis 2025 sont **à confirmer** (formulaires 550 et 0550 introuvables). *(Dépassé sur
  ce point par la recherche du 17.12, ci-dessous.)*
- **Recherche du 2026-12-17 sur le formulaire officiel** (`recherche-formulaire-tdfn.md`, hors dépôt ; fait foi sur
  les points qu'elle dit **établis**) — sources : spécimen AFC du décompte TDFN en ligne, « Prototype de décompte TVA
  en ligne – Méthode des taux de la dette fiscale nette » (`mwst-form-abr-muster-sss-fr.pdf`, et sa version allemande),
  **S1** ; spécimen de la méthode effective, **S2** ; **eCH-0217 v2.0.0** (2025-09-08), **S3** ; XSD
  `eCH-0217-2-0-0.xsd`, **S4** ; page AFC « Méthode des taux de la dette fiscale nette 2025 », **S5**. Le formulaire
  papier n'existe plus dès 2025 : le formulaire de référence est le formulaire en ligne (S1).
  - **Établi** — chiffres du formulaire TDFN : 200, 205, 220, 221, 225, 230, 235, 280, 289, 299, **323**, 379, **383**,
    **399**, **415**, 479, 500, 510, 900, 910 (S1, trois pages) ; **une seule ligne 323** (« Prestations » : somme des
    chiffres d'affaires bruts de toutes les activités, impôt, taux moyen), le détail par activité vivant dans l'écran
    « Calcul » du portail ; ni 332/333, ni 470/471 (formes d'avant 2025, S1, S5), ni 400 à 420 hors 415 (S2, S3).
  - **Établi** — 415 : un **montant d'impôt** (colonne « Impôt CHF »), saisi avec un « − » dans le bloc « Crédit
    d'impôt » dont le total est 479 ; 500/510 = 399 − 479 : une correction 415 **augmente** le montant à payer (S1 ; S3
    § 6.2.5, tableau 25, `payableTax = Σ suppliesPerTaxRate + Σ acquisitionTax + inputTaxCorrections`). Libellé du
    **formulaire** (S1, fait foi pour l'affichage) : « Corrections en cas de prise en charge dans le cadre de la
    procédure de déclaration (art. 38) » ; eCH-0217 écrit un autre libellé (S3 § 5.3.6, tableau 9), même champ XML.
  - **Établi** — 399 : « Total de l'impôt dû (ch. 323 à 383) » (S1) ; non transmis dans le XML (S3, note 8 : « non
    représenté dans XSD ») ; le portail recalcule `payableTax` (S3 § 6.2.2).
  - **Établi** — XML `simpleTaxRateMethod` (S3 § 5.3.6, S4) : `suppliesPerTaxRate` jusqu'à **100** entrées, une par
    activité, chacune `activityID` (5 caractères), `taxRate` (`percentType`, 2 décimales au plus), `turnover` brut ;
    `acquisitionTax` (taux légal, net) ; `inputTaxCorrections` (415) ; aucun 205 (`opted` n'existe que dans
    `effectiveReportingMethodType`) ; identifiants techniques `T0001`–`T0020` pour les prestations 2024 et 2023
    déclarées dans une période dès le 1.1.2025 (S3, tableau 15).
  - **Non établi** — le numéro des lignes « anciens taux (jusqu'au 31.12.2023) » repliées du formulaire (322 et 382
    probables, non vus au spécimen) : écrit comme **limite** (notes de version), jamais posé comme constante.
- **Registre de l'epic** : C-0-6 (constantes de droit dans `kesh_vat::droit`, un seul endroit, `kesh-core` les lit) ;
  C-0-11 (ordre des contrôles de service : méthode, mode, inscription ; TDFN + reçu reste `consideration_not_served`) ;
  **Q-0-2** (diminutions en TDFN : codées avec le code d'activité de la vente, au débit ; comptées au 235 et déduites du
  chiffre de l'activité ; **constante nommée de cette story**, à confirmer) ; **C-0-18** (le taux forfaitaire reste
  non servi au formulaire, `method_not_served`, à la sortie de l'Epic 86 ; écriture générique, méthode lue du réglage,
  variante passée en paramètre) ; **C-0-19** (parts et caducité : seule source `GET …/vat-activities/shares`).
- **Consignes de l'epic** : ne pas refaire les Epics 81 à 84 ; générique (aucun nom de code du jeu suisse en dur ;
  genre, chiffre, activité, catégorie, juridiction) ; signaler, jamais bloquer, sauf certitude ; filtre `CH` en TDFN
  (addendum du 2026-12-05) ; aucune ligne perdue en silence.

## Contexte au code (relevé à e839c4990)

### État du code lu — ce qui existe et que la story **ne refait pas**

| Besoin | Où c'est fait (lignes lues) | Ce que la story fait |
|---|---|---|
| Refus du formulaire hors effective | `crates/kesh-core/src/accounting/vat_form.rs:398-412` `motif_d_indisponibilite` : `method != Effective` → `MethodNotServed`, puis `consideration`, puis inscription | lève le refus pour `NetTaxRate` **dans ce seul site** ; `FlatRate` le garde (non servi à la sortie de l'Epic 86 ; ex-86-6, epic de suite) |
| Calcul effectif, pur | `vat_form.rs:949` `calculer_formulaire` (boucle `:972-1047`, figures `:1060-1074`, solde `:1049-1057`) ; `contributions_de_ligne` `:1660` ; `contributions_de_vente` `:1453` ; `effet_sur_les_totaux` `:542` ; `prealable` `:189` | **un seul calcul** : la boucle, les filtres (rôle différé, période, juridiction, inscription) et l'assemblage restent ; une branche par méthode pour les contributions et les totaux |
| Liste fermée des avertissements | `vat_form.rs:557-653` (`ALL` de neuf à `e839c4990`, dix à `4e93e7a1a` — `[_; 10]` `:619`, `est_bloquant` `:654-670` —, seule écriture du caractère bloquant) | trois variantes neuves (AC-10) |
| Lignes sans contribution admise | `vat_form.rs:726` `SANS_CONTRIBUTION_ADMISE` = (base, achat), (base, correction) | inchangée en effective ; la TDFN a sa propre table (AC-4) |
| Chiffres du formulaire | `vat_form.rs:109` `CHIFFRES_DU_FORMULAIRE` (19) ; chiffres datés 3xx/38x : `vat_chiffres.rs:29-46` | `chiffres_de_la_methode` (AC-3) ; liste TDFN lue de `kesh_vat::droit` |
| Ligne de TVA refusée en TDFN | `vat_lines.rs:551-558`, rang 5 (`TaxLineNotAllowed`) ; rang 4 `:548` (code non valide pour la méthode) | **rien** ; le formulaire ne suppose pas ces refus (une année peut changer de méthode : AC-4) |
| Avertissement base × taux hors effective | `vat_lines.rs:608` `avertissements_du_groupe`, rien hors effective (`:630-636`) | **rien** : la concordance TDFN n'a donc aucun écart base × taux (AC-16) |
| Lecture des lignes et des codes | `crates/kesh-db/src/repositories/vat_form.rs:59` `lignes_codees_suisses`, `:171` `codes_des_lignes` (qui construit chaque code par `vat_lines::code_du_formulaire`, `crates/kesh-db/src/repositories/vat_lines.rs:87`, seule construction de `CodeDuFormulaire` hors des tests) | `code_du_formulaire` recopie `VatCode::activity_id` (86-1a) ; lecture neuve des activités et taux nets (AC-25) |
| Boucle du calcul | `vat_form.rs:1022-1043` : toute contribution portant un taux va à `acquisitions` ou à `ventes` (d'où `supplies_per_rate`) ; `tax_due`/`input_tax` s'y cumulent par `effet_sur_les_totaux` | en TDFN, une contribution d'activité va aux activités, jamais à `ventes` ; les totaux viennent de `totaux_simples`, non du cumul (AC-6, AC-7) |
| Service du formulaire | `crates/kesh-api/src/services/formulaire_tva.rs:113` `formulaire_tva_et_entree_sur`, `:146` `entree_de_la_periode_sur`, `:75` `refus_du_motif` | `entree_de_la_periode_sur` lit activités et taux nets ; rien d'autre |
| Concordance | `crates/kesh-core/src/accounting/vat_concordance.rs:607` `concorder` ; `VueFormulaire::effet` `:394-401` ; `mouvement` `:414` ; `classer` `:461` ; `ecarts_base_fois_taux` `:514` ; service `services/concordance_tva.rs:33` | l'effet lu devient `effet_sur_les_comptes` ; réponse augmentée (AC-14 à AC-17) |
| Crate XML | `crates/kesh-vat/src/model.rs:218` `SimpleTaxRateMethod` (`variant`, `supplies_per_activity`, `acquisition_tax`, `input_tax_corrections`), `:240` `ActivityTurnover`, `:256` `ActivityId::parse` ; `tax.rs:210` `exact_tax` (simple : `+ 3xx + 38x + 415`) ; `checks.rs:55` `SIMPLE_METHOD_FIRST_DAY`, `:62` `PERIOD_MONTHS_NET_TAX_RATE`, TVA-0005 `:363-405`, codes techniques `:475-503` | **rien dans la crate** (prête) ; un module `droit.rs` neuf (86-1a) reçoit les constantes de cette story |
| Conversion formulaire → XML | `crates/kesh-api/src/services/vat_xml.rs:594` `vers_vat_return` (écrit toujours `ReportingMethod::Effective`, `:718`) ; table chiffre ↔ élément `:148` ; `produire_xml` `:1012` (refus d'un formulaire non déposable, crate, comparaison des 500) | `vers_vat_return` construit la méthode simple pour une année `net_tax_rate` (AC-20) |
| Instantané d'un dépôt | `crates/kesh-core/src/accounting/vat_returns.rs:555` `InstantaneDecompte` (format 1, champs additifs `#[serde(default)]` admis, doc `:548-554`), `:602` `LigneInstantanee`, `:735` `lignes_de`, `:840` `instantane_du_formulaire`, `:1023` `formulaire_de_l_instantane` | champs additifs (activités) (AC-18, AC-19) ; le delta (`:1183` `DeltaDecompte`, `:1262` `delta_entre_instantanes`) est à 86-5a2 |
| Export PDF/CSV du formulaire | `crates/kesh-api/src/routes/vat_periods.rs:130` `export_vat_period_form` (mise en page effective, `kesh-report` ; le PDF filtre `figures` par section, `pdf/vat_form.rs:451`, `:483`) | **aucune garde** : servi en TDFN par le même service, mise en page effective jusqu'à 86-5b, état intermédiaire jamais publié (C-5a-11, AC-27) |
| Générateur des propriétés | `vat_form_generateur.rs` (déterministe, briques publiques, feature `test-support`) ; `reglage_effectif` `:259` | **étendu** (activités, taux nets, réglage TDFN), non réécrit (AC-13) |
| Titres des avertissements | `services/formulaire_tva.rs` `cle_du_titre_d_avertissement` ; catalogue `crates/kesh-i18n/locales/fr-CH/messages.ftl:5594-5606` ; garde G33 (c), (f) `crates/kesh-api/tests/textes_coherents.rs:38`, `:5316` ; écran `frontend/src/lib/features/vat-form/vat-form-labels.ts:57` `VAT_FORM_WARNING_LABELS` | trois titres ×4 locales ; trois entrées de données dans `VAT_FORM_WARNING_LABELS` (G33 (f)) |

### Reprise de l'Epic 85 (relevé à `4e93e7a1a`, 2026-12-17) — fait foi sur les lignes ci-dessus

Les lignes du tableau précédent valent à `e839c4990` (identique à `f769e472a` pour `crates/`, `frontend/`, `docs/`). La
fusion de l'Epic 85 (`4e93e7a1a`) a déplacé ou changé ce qui suit ; T0 part de ce relevé.

- **`vat_form.rs` (kesh-core), Story 85-8a1** : une dixième variante `CodeAvertissementFormulaire::PurchaseCodeOnRevenue`
  (`VAT_FORM_PURCHASE_CODE_ON_REVENUE`, `:615`, **non bloquante**, `est_bloquant` `:654-670`) ; `ALL` est `[_; 10]`
  (`:619`) ; `LigneCodeeLue` gagne `account_type: AccountType` (`:436-438`) ; le contrôle est posé dans la boucle de
  `calculer_formulaire`, **après** l'inscription et **avant** les contributions (`:1021-1032`) : une ligne `base` d'un
  compte de produit (`AccountType::Revenue`) dont le code est d'achat ou d'acquisition (`vat_lines::est_code_d_achat`,
  `vat_lines.rs:183`) porte l'avertissement, sa contribution inchangée. Story 85-7a : `contributions_de_ligne` refuse
  la ligne de TVA d'un code **sans impôt préalable** (`vat_lines::est_sans_impot_prealable`,
  `vat_lines_documents.rs:307` ; code SANSIP du jeu suisse, valide pour les trois méthodes) par `sans_impot()`
  (`:1788-1791`). `tolerance_base_par_taux` est renommée `tolerance_tva`. Positions : `EntreeFormulaire` `:493`,
  `effet_sur_les_totaux` `:545`, `SANS_CONTRIBUTION_ADMISE` `:744`, doc de `TotauxDuFormulaire` `:785-786`,
  `FormulaireTva` `:828` (`figures` doc `:836`, `supplies_per_rate` `:839`), précondition `:956-966`,
  `calculer_formulaire` `:967` (boucle `:990-1077`, routage `:1052-1073`, solde `:1079-1087`, figures `:1090`,
  `supplies_per_rate` `:1128`, `:1150`), `corrections_des_lignes` `:1173`, `parts_non_deductibles` `:1230`,
  `contributions_de_vente` `:1483`, `ventes_anciennes_des_groupes` `:1549`, `contributions_de_ligne` `:1690`.
- **`CodeLu`** gagne `reverse_charge: bool` (`vat_lines.rs:145`, autoliquidation par le preneur, posée sur une vente
  sans taux aux chiffres 220 ou 221) : sans effet sur le comptage (la table du point 3 range ces ventes en « vente non
  imposable »). `vat_lines.rs` : rang 4 `:626`, rang 5 `:629-636`, `avertissements_du_groupe` `:686`, hors effective
  `:708-714`.
- **`kesh-db`** : `repositories/vat_form.rs` lit `a.account_type` ; `codes_des_lignes` `:179` ; `code_du_formulaire`
  construit `CodeDuFormulaire` à `repositories/vat_lines.rs:90`.
- **`kesh-api`** : `vat_xml.rs` gagne `taux_pour_le_message` (`:495-523`, taux des messages de constat par `taux_court`) ;
  `vers_vat_return` `:625` (écrit `Effective` `:749`, `supplies_per_rate` `:660`), `produire_xml` `:1043` (refus d'un
  formulaire bloqué `:1050-1054`, conversion `:1056`), `avertissements_bloquants` `:1127` ; `depots_tva.rs` +4 lignes
  (`ecarts` `:456`, `:476`, détail `:746`, `:872`, XML d'essai `:1115`, `VAT_RETURN_PERIOD_NOT_ENDED` `:1231-1236`) ;
  `concordance_annuelle.rs:987` (JSON) ; `formulaire_tva.rs`, `vat_concordance.rs`, `vat_returns.rs` (kesh-core),
  `routes/vat_periods.rs` : inchangés.
- **`kesh-report`** : `pdf/vat_form.rs` écrit ses taux par `taux_du_pdf` (`:697`, `taux_court` + « % », release des
  Epics 81 à 83 ; 86-5b AC-26 le remplace) ; `supplies_per_rate` `:485` ; `CHIFFRES_DU_FORMULAIRE` `:421` ; filtres par
  section `:461`, `:505` ; `csv.rs` : `rang_du_chiffre` `:1286-1291`, `supplies_per_rate` `:3314`, `fn fixture() ->
  FormulaireTva` `:3134` ; `pdf/vat_form/tests.rs:494` (`formulaire_avec_corrections`, signature).
- **Tests** : `vat_returns_e2e.rs` `INSTANT` `:42`, `monter` `:56`, `monter_a` `:60`,
  `un_formulaire_non_deposable_refuse_la_creation` `:456`, `une_annee_tdfn_est_refusee_comme_le_formulaire` (assertion
  `:554`), liste `:1840` ; `vat_concordance_e2e.rs` boucle `:770-787` (`2026/1` `:775`, `2027/2` `:776`, « même refus »
  `:782`, « aucune trace » `:788-792`) ; `vat_form_e2e.rs:381`, `:422-426` et `vat_annual_e2e.rs:437` inchangés ;
  `textes_coherents.rs` G33 `:39`, `:5705`. Constructions littérales d'`EntreeFormulaire` : **15** (AC-8).
- **Textes** : catalogue fr-CH des titres `vat-form-warning-*` dès `:5611` ; `docs/api-external.md` +308 lignes avant le
  décompte (AC-28) ; manuel (AC-30) récrit en partie.
- **Ce que l'Epic 85 ne change pas ici** : `service_documents_codes`, `offert_a_la_methode`, la décision de codage des
  diminutions (`repositories/diminutions_tva.rs`, étape 0 de 86-4a), le pied de document et
  `repartir_au_plus_fort_reste`, le PDF compact des factures (85-6) et le repli du rappel (85-8a2) sont des chemins
  d'écriture de documents (86-4a, 86-4b) : le formulaire ne lit que les lignes codées qu'ils produisent. Une
  diminution codée hérite du code de la vente, au débit (`diminutions_tva.rs:1-30`), ce que la table du point 3 compte
  déjà (`s < 0`).

Sites de l'ex-86-5a traités par **86-5a2** (pour mémoire) : brouillon périmé (`services/depots_tva.rs:452`), delta
(`vat_returns.rs:1183`, `:1262`), concordance annuelle (`vat_annual.rs`, `services/concordance_annuelle.rs`), détail
des dépôts (`depots_tva.rs:742`, `:868`), gel des taux légaux (`repositories/vat_rates.rs:654`,
`repositories/vat_returns.rs:1103`, erreurs ; refus existant de 84-2, traversé) et avertissement du taux net changé
après un dépôt (86-5a2, sans refus).

### Ce que les fiches sœurs posent (noms à recontrôler à T0)

- **86-1a** (domaine, migration, dépôts ; les routes et la proposition des codes sont à 86-1b) : `vat_activities`,
  `vat_net_rates` (`method`, `rate DECIMAL(5,2)`, `own_rate`, unique `(activity_id, year)`), `vat_codes.activity_id` ;
  `VatCode::activity_id` ; `VatNetRate::method() -> Option<VatMethod>` ;
  `vat_net_rates::list_for_company_year(executor, company_id, year)` ; module `kesh_vat::droit` et son registre
  `CONSTANTES_A_CONFIRMER: &[ConstanteAConfirmer]` ; un code employé ne change plus d'activité (`409 VAT_CODE_IN_USE`).
  Les écritures (`upsert_in_tx`, `delete_in_tx`, `vat_activities::delete_in_tx`) sont lues par 86-5a2.
- **86-3** : `CodeAvertissementTva::NetRateMissing` (`"VAT_NET_RATE_MISSING"`) et `NetRateMethodMismatch`
  (`"VAT_NET_RATE_METHOD_MISMATCH"`) dans `vat_lines.rs` ; aucune activité dans `CodeLu` (C-3-1) ; acquisitions et
  corrections 415 admises en rôle `base` seul en TDFN, « comptées par 86-5a » (Q-3-2) — par cette story.

## Le modèle du formulaire TDFN (décisions structurantes)

1. **Un seul calcul.** `calculer_formulaire` reste la seule fonction ; ses filtres (rôle différé, bornes calendaires,
   code absent, juridiction, jour inscrit) sont communs ; les contributions d'une ligne passent par
   `contributions_de_ligne` (effective) ou `contributions_de_ligne_simple` (méthode simple), selon
   `variante_simple(reglage.method)` ; l'écriture est générique — la variante est passée en paramètre — pour que le
   taux forfaitaire s'y branche sans reprise (ex-86-6, epic de suite ; C-0-18) ; l'assemblage (figures, 289, 299,
   500/510, arrondi, avertissements) est commun, la liste des chiffres venant de `chiffres_de_la_methode`.
2. **Les chiffres TDFN** — **établis par la recherche du 17.12** (S1 ; Q-5a-2). Le formulaire porte 200, 205, 220,
   221, 225, 230, 235, 280, 289, 299, 323, 379, 383, 399, 415, 479, 500, 510, 900, 910. Ils se partagent **comme en
   méthode effective** entre `figures` et les autres parties du formulaire :
   - `figures` (`kesh_vat::droit::CHIFFRES_FORMULAIRE_SIMPLE`, **confirmée**) : 200, 205, 220, 221, 225, 230, 235,
     280, 289, 299, 415, 500, 510, 900, 910 — les chiffres fixes, sans 400, 405, 410, 420 (aucun impôt préalable en
     TDFN). **205** y figure parce que le formulaire l'affiche (pour mémoire) ; il vaut toujours 0 en TDFN, aucune ligne
     n'y contribuant (point 3 : la vente imposable sans activité, chiffre 205 compris, n'est pas servie, Q-5a-5), et il
     n'est jamais écrit dans le XML (AC-20) ;
   - **323** (`CHIFFRE_PAR_ACTIVITE`, **confirmée**) : la ligne unique « Prestations » du formulaire ; Kesh la porte
     par `suppliesPerActivity`, une ligne par activité, chacune `box = 323` — le détail que le portail saisit dans son
     écran « Calcul » —, la ligne du formulaire étant leur somme (base, impôt) ;
   - **383** : les acquisitions (`acquisitions`, chiffre daté de `vat_chiffres.rs`, inchangé) ;
   - **379** (= 299), **399** (= `totals.taxDue`, « Total de l'impôt dû (ch. 323 à 383) ») et **479** (= `totals.inputTax`,
     total du bloc « Crédit d'impôt ») : des totaux calculés, hors de `figures` comme en effective (point 4) ; l'écran
     et le PDF rendent 399 et 479 (86-5b) ; 379, répétition du 299, n'est pas rendu (Kesh ne le rend pas non plus en
     effective ; 86-5b C-5b-25).
3. **Ce que compte chaque ligne `CH` d'un jour inscrit, en TDFN** — table close (rôle × genre du code) :

   | Rôle | Genre et code | Contribution | Avertissement |
   |---|---|---|---|
   | `tax` | tout code `CH` | aucune | `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, bloquant |
   | `base` | vente **d'activité** (`activity_id` posé, valide pour la méthode) | `s = crédit − débit` : `s > 0` → 200 ; `s < 0` → 235 (`−s`) si `DIMINUTIONS_SIMPLE_AU_235`, sinon 200 (`s`) ; et l'activité : base `s` au chiffre `CHIFFRE_PAR_ACTIVITE`, taux net de l'année, `activityId`. **Taux absent ou d'une autre méthode** : les mêmes contributions, la contribution d'activité **sans taux** (`rate = None`) ; l'activité figure dans `suppliesPerActivity` avec `rate` et `tax` nuls (AC-6) | `VAT_NET_RATE_MISSING` (bloquant) si aucun taux de l'année pour la méthode ; `VAT_NET_RATE_METHOD_MISMATCH` (non bloquant) en plus si le taux de l'année est d'une autre méthode |
   | `base` | vente d'activité dont le code n'est pas valide pour la méthode de l'année | aucune | `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, bloquant |
   | `base` | vente non imposable (chiffre 220, 221, 225, 230, 280, sans activité) | 200 et son chiffre, signés `s` (comme en effective) : **une diminution d'exportation reste codée en TDFN** (code non imposable, au débit) et réduit le chiffre 220 comme le 200 (`s < 0`) | — |
   | `base` | vente imposable **sans activité** (chiffre `None`, 205, 235) | aucune | `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, bloquant |
   | `base` | vente d'un autre chiffre | aucune | `VAT_FORM_BOX_UNRESOLVED`, bloquant (comme en effective) |
   | `base` | hors champ 900, 910 | son chiffre, `s` (comme en effective) ; autre chiffre → `BOX_UNRESOLVED` | — |
   | `base` | acquisition (catégorie posée) — la ligne d'acquisition s'écrit **en charge, base seule** (Q-4-5 de 86-4a) | base `débit − crédit` au 38x de la date, taux **légal** à la date ; aucune TVA d'importation (Q-4-5 : en charge non codée, hors du formulaire) | `VAT_RATE_MISSING_AT_DATE` / `BOX_UNRESOLVED` (comme en effective) |
   | `base` | correction de chiffre 415 | **le montant de la ligne**, `débit − crédit`, au 415 (aucun taux, Q-5a-1), contribution d'impôt **hors comptes de TVA** | — ; un 415 **négatif** sur la période porte `VAT_FORM_CORRECTION_NEGATIVE` (non bloquant), par le contrôle commun de l'assemblage (`CHIFFRES_DE_CORRECTION`, `vat_form.rs:1105-1122`, qui lit `fixes[415]` quelle que soit la méthode) — C-5a-29 |
   | `base` | correction d'un autre chiffre (410, 420) ou sans chiffre | aucune | `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, bloquant |
   | `base` | achat | aucune — sans contribution admise (liste de la TDFN : `SANS_CONTRIBUTION_ADMISE_SIMPLE`) | — |

   **S'y ajoute, commun aux deux méthodes (Story 85-8a1, Q-5a-9)** : une ligne `base` d'un compte de produit dont le
   code est d'achat ou d'acquisition porte `VAT_FORM_PURCHASE_CODE_ON_REVENUE` (non bloquant), en plus de ce que dit la
   table (achat : aucune contribution ; acquisition : sa base au 38x). Le contrôle reste où l'Epic 85 l'a posé, avant
   le choix des contributions par méthode (`vat_form.rs:1021-1032`) ; son texte (« ce montant ne sera pas pris en compte
   au chiffre 200 ; un code d'acquisition modifie en outre la base des acquisitions ») est juste en TDFN tel quel.

   **Une ligne sans code n'est jamais lue** (`lignes_codees_suisses`, `repositories/vat_form.rs:59` ne rend que les
   lignes codées ; la boucle `vat_form.rs:990-1077` à `4e93e7a1a` ne voit donc pas les autres) : une diminution non codée — une
   écriture que le recodage (82-3) n'a pas encore reprise (86-4a, Q-4-5 et son recodage) — ne réduit ni le 200 ni le
   chiffre de l'activité ; la concordance la montre comme toute ligne sans code sur un compte de TVA (AC-16), le
   recodage la reprend.

   Et, **en méthode effective**, une ligne dont le code porte une activité ne compte pas et porte
   `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, bloquant (aujourd'hui elle compterait comme une vente au taux légal sans
   impôt — une ligne fausse en silence, possible après un changement de méthode). Rien d'autre ne change en effective.

   **Une contribution d'activité (celle qui porte `activity_id`) ne va jamais à `ventes` ni à `fixes`**
   (`vat_form.rs:1022-1043`), qu'elle ait un taux ou non : elle va aux activités, si bien que `supplies_per_rate` est
   vide en TDFN et que le chiffre `CHIFFRE_PAR_ACTIVITE` (323) n'entre dans aucun chiffre fixe de `figures`. Ses contributions de
   vente se construisent par `contributions_de_vente` (`vat_form.rs:1453`), réemployée avec `chiffre_par_taux =
   CHIFFRE_PAR_ACTIVITE` et le taux net (DRY), le drapeau `DIMINUTIONS_SIMPLE_AU_235` décidant seulement du chiffre
   d'une base négative, puis `activity_id` posé (et, taux absent, `rate` remis à `None` sur la contribution d'activité ;
   la signature exacte se choisit au développement, sans copie du corps).
4. **L'impôt se calcule par activité, jamais par ligne** : `tax = base × taux / 100`, exact (`Decimal`), sur la base
   cumulée de l'activité ; de même pour chaque ligne d'acquisition `(38x, catégorie, taux)`. Motifs : un impôt par ligne
   aurait jusqu'à huit décimales et ne tiendrait pas dans `vat_return_lines.amount DECIMAL(19,4)` ; et la crate calcule
   l'impôt sur les chiffres d'affaires cumulés par taux (`tax.rs:210`) — Kesh rend le même montant exact. Les totaux
   TDFN suivent le formulaire (S1, établi) : `taxDue` = chiffre **399** = `Σ impôt des activités + Σ impôt des
   acquisitions` (« ch. 323 à 383 ») ; `inputTax` = chiffre **479** = total du bloc « Crédit d'impôt », qui ne porte
   que le 415, saisi avec un « − » : `inputTax = −415` ; `payable = taxDue − inputTax` = 399 + 415 (une activité sans
   taux n'y apporte rien ; le formulaire est alors bloqué par `VAT_NET_RATE_MISSING`). C'est la sémantique des deux
   totaux en méthode effective (`taxDue` au 399, `inputTax` au 479), où `prealable(415)` est aussi réducteur
   (`:194-197`). **Seule écriture** de ces sommes : `totaux_simples` (AC-7). Le cumul de la boucle par
   `effet_sur_les_totaux` (`vat_form.rs:1041-1043`) n'est pas lu en TDFN : les contributions d'activité ne portent
   aucun impôt par ligne, il manquerait l'impôt des activités et des acquisitions.
5. **Contribution hors comptes de TVA.** Une contribution porte `hors_comptes_de_tva: bool` (JSON
   `outsideVatAccounts`, omis quand faux) : vrai pour le 415 de la TDFN, la seule contribution d'impôt de la TDFN posée
   sur une ligne. `effet_sur_les_comptes(c)` = `(0, 0)` si vrai, sinon `effet_sur_les_totaux(c)` — seule écriture de
   la règle. En effective, aucune contribution n'est hors comptes : les deux effets y sont égaux (test).
6. **La concordance en TDFN** compare le **mouvement des comptes de TVA due et d'impôt préalable** à ce que le
   formulaire y attend : rien. Le membre « formulaire » devient `Σ effet_sur_les_comptes` des lignes (égal aux totaux
   du formulaire en effective, test d'invariant ; nul en TDFN) ; le membre « grand livre » et les genres d'écart sont
   inchangés. En TDFN, toute ligne qui touche un compte de TVA due ou d'impôt préalable dans la période est donc un
   écart (`UNCODED_LINE_ON_VAT_ACCOUNT`, ou `CODED_LINE_NOT_COUNTED` avec l'avertissement bloquant qui la nomme) — c'est
   ce que la concordance TDFN vérifie : l'impôt calculé n'est passé à aucun compte avant l'écriture de décompte
   (ex-86-7, epic « Comptabiliser et payer », au compte `VatSettlement`, que la concordance ne lit pas). La réponse
   porte `method` et, en TDFN, `computedTotals` (les totaux calculés du formulaire, pour information).
7. **L'instantané** d'un dépôt TDFN porte `method = net_tax_rate`, ses `figures` dans l'ordre TDFN, ses
   `suppliesPerActivity` (identifiant **et numéro** de l'activité, libellé, taux, `ownRate`, base, impôt — par valeur),
   ses acquisitions ; les lignes d'activité de `vat_return_lines` portent `form_box = CHIFFRE_PAR_ACTIVITE`, `rate` = le
   taux net, `base_amount` = la base, `amount = 0` (aucun impôt par ligne, point 4) et **`rate_category = NULL`** (le
   taux légal affiché ne fait aucun chiffre TDFN : `VAT_RATE_FROZEN` ne gèle pas un taux légal pour elles — effet
   testé par 86-5a2 AC-5). Format inchangé (`1`) : champs additifs à `#[serde(default)]`, comme 84-5 l'a fait
   (`vat_returns.rs:548-554`). Le delta entre instantanés, la concordance annuelle et l'avertissement du taux net changé
   après un dépôt, qui lisent
   cet instantané, sont à 86-5a2.

## Critères d'acceptation

### A. Droit (`kesh-vat`)

**AC-1** (ex-AC-A1) — Dans `kesh_vat::droit` (module de 86-1a), trois constantes, documentées (source, état lu,
unité) ; **une seule** est inscrite au registre `CONSTANTES_A_CONFIRMER`, les deux autres étant établies par la
recherche du 17.12 (§ « Ce que la conception et le droit demandent ») :
- `pub const CHIFFRES_FORMULAIRE_SIMPLE: [u16; 15] = [200, 205, 220, 221, 225, 230, 235, 280, 289, 299, 415, 500,
  510, 900, 910];` — les chiffres de `figures` en méthode simple depuis 2025 (§ « Le modèle », point 2) ; doc
  « **Confirmée** » : source le formulaire TDFN en ligne de l'AFC (spécimen `mwst-form-abr-muster-sss-fr.pdf`, S1) et
  eCH-0217 v2.0.0 (S3, S4), état lu le 2026-12-17 ; elle dit aussi que le formulaire porte en outre 323
  (`CHIFFRE_PAR_ACTIVITE`), 379, 383, 399 et 479, rendus hors de `figures` comme en méthode effective. **Hors du
  registre** (constante confirmée, AC-6 de 86-1a : « toute constante confirmée que 86-5a1 ajoutera n'y figure pas ») ;
- `pub const CHIFFRE_PAR_ACTIVITE: u16 = 323;` — le chiffre de la ligne « Prestations » du formulaire TDFN (une seule
  ligne : somme brute de toutes les activités, impôt, taux moyen), que porte chaque ligne par activité
  (contributions, `LigneParActivite.chiffre`, `vat_return_lines.form_box`) — le détail par activité est interne à
  Kesh, comme l'écran « Calcul » du portail ; jamais écrit dans le XML (qui porte `activityID`) ; doc « **Confirmée** »
  (S1, même état lu) ; hors du registre ; ne collide avec aucun chiffre daté (`vat_chiffres.rs:29-46` : 302, 303, 312,
  313, 342, 343, 382, 383) ni avec la liste ci-dessus. *(La fiche posait 322, interne et « à confirmer » : 322 est,
  probablement, le chiffre des lignes « anciens taux » repliées, non établi — limite des notes de version.)* ;
- `pub const DIMINUTIONS_SIMPLE_AU_235: bool = true;` — une diminution de la contre-prestation d'une activité est
  comptée au 235 et déduite du chiffre de l'activité (Q-0-2) ; **à confirmer** (§ 11.5 : le 235 figure au formulaire
  TDFN, S1, mais la recherche n'établit pas le report d'une diminution d'activité) ; inscrite au registre.

Tests (dans `droit.rs`) : une valeur attendue par constante ; registre et balayage du source selon le patron de 86-1a
(une seule entrée de cette story au registre, `DIMINUTIONS_SIMPLE_AU_235` ; les deux constantes confirmées n'y sont
pas et leur doc ne dit pas « à confirmer ») ; `CHIFFRE_PAR_ACTIVITE ∉ CHIFFRES_FORMULAIRE_SIMPLE` ; la liste est
strictement croissante ; **la liste du formulaire** : `CHIFFRES_FORMULAIRE_SIMPLE` ∪ {`CHIFFRE_PAR_ACTIVITE`, 379,
383, 399, 479}, triée, égale les vingt chiffres du spécimen S1 (littéral du test, source citée en commentaire).

### B. Le calcul (`kesh-core`, pur)

**AC-2** (ex-AC-B1) — `motif_d_indisponibilite` (`vat_form.rs:398`) : `FlatRate` → `MethodNotServed` ; puis
`consideration != Agreed` → `ConsiderationNotServed` ; puis inscription (C-0-11). `NetTaxRate` n'y est plus un motif.
Doc de `MethodNotServed` : « rendu pour le taux forfaitaire, que l'Epic 86 ne sert pas (ex-86-6, epic de suite) ».
Tests : effective et TDFN en convenu inscrits → `None` ; TDFN en reçu → `ConsiderationNotServed` ; taux forfaitaire
(convenu ou reçu) → `MethodNotServed`.

**AC-3** (ex-AC-B2) — `pub fn chiffres_de_la_methode(m: VatMethod) -> &'static [u16]` dans `vat_form.rs` : `Effective`
→ `&CHIFFRES_DU_FORMULAIRE` ; `NetTaxRate` et `FlatRate` → `&CHIFFRES_DU_FORMULAIRE_SIMPLE`, où `pub const
CHIFFRES_DU_FORMULAIRE_SIMPLE: [u16; 15] = kesh_vat::droit::CHIFFRES_FORMULAIRE_SIMPLE;` (lecture, aucun second
littéral). `pub const CHIFFRE_PAR_ACTIVITE: u16 = kesh_vat::droit::CHIFFRE_PAR_ACTIVITE;`. `match` exhaustif sans `_`.
**Seule** écriture « méthode → chiffres ». Tests : chaque chiffre de la liste simple appartient à
`CHIFFRES_DU_FORMULAIRE`, dans le même ordre relatif ; la liste simple contient 205 et aucun de 400, 405, 410, 420.

**AC-4** (ex-AC-B3) — `pub fn variante_simple(m: VatMethod) -> Option<SimpleVariant>` (`Effective` → `None`,
`NetTaxRate` → `Some(NetTaxRate)`, `FlatRate` → `Some(FlatTaxRate)`), seule correspondance méthode → variante (l'epic
de suite des taux forfaitaires, ex-86-6, la réemploiera). `calculer_formulaire` appelle `contributions_de_ligne_simple`
quand elle rend `Some`, et produit pour chaque ligne la contribution ou l'avertissement de la table du § « Le modèle »,
point 3 (avec l'avertissement commun de 85-8a1 qui la suit), **et rien d'autre** — le `VAT_FORM_CORRECTION_NEGATIVE` d'un
415 négatif n'est pas un avertissement de ligne : l'assemblage le pose sur la période, inchangé (C-5a-29) ; en effective, une ligne d'un code d'activité porte `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`
(bloquant, sans contribution). La précondition documentée de `calculer_formulaire` (`:956-966` à `4e93e7a1a`) est réécrite pour les
deux méthodes.

**AC-5** (ex-AC-B4) — **Aucune ligne perdue en silence** (même règle qu'en effective, AC-9 de 83-1a) : en TDFN, toute
ligne `CH` d'un jour inscrit contribue, ou est sans contribution admise (`SANS_CONTRIBUTION_ADMISE_SIMPLE = [(Base,
Purchase)]`, liste close), ou porte un avertissement **bloquant** qui la nomme. Propriété sur le générateur (AC-13),
1 000 tirages, et un test par case de la table.

**AC-6** (ex-AC-B5) — Les chiffres par activité : `pub struct LigneParActivite { chiffre: u16 (JSON "box"),
activity_id: i64, activity_number: String, label: String, rate: Option<Decimal>, own_rate: Option<bool>, base: Decimal,
tax: Option<Decimal> }` (JSON camelCase, `rate`, `ownRate` et `tax` à `null` quand aucun taux de l'année n'est de la
méthode — jamais omis), `chiffre = CHIFFRE_PAR_ACTIVITE`, une par activité qui a au moins une contribution dans la
période (base nulle comprise, taux absent compris), triées par `activity_number` à l'octet ; `base` = Σ des
contributions de l'activité ; `tax = base × rate / 100`, exact, `None` si `rate` l'est. `FormulaireTva` gagne `pub
supplies_per_activity: Option<Vec<LigneParActivite>>` (`None` en effective, omis du JSON ; `Some` en TDFN, liste
éventuellement vide). **En TDFN, `supplies_per_rate` est vide** (test : aucun élément, quelle que soit l'entrée tirée
par le générateur ; mutation M14). Les acquisitions TDFN gardent `LigneParTaux` (`acquisitions`), `tax = base × rate /
100` exact (calculé sur la base cumulée de `(38x, catégorie, taux)` : `lignes_par_taux` sommerait des impôts de ligne
qui n'existent pas en TDFN).

**AC-7** (ex-AC-B6) — `fn totaux_simples(...) -> TotauxDuFormulaire` (seule source des totaux en TDFN ; le cumul de la
boucle par `effet_sur_les_totaux` n'y est pas lu) : `tax_due` (chiffre 399) `= Σ tax des activités (celles qui ont
un taux) + Σ tax des acquisitions` ; `input_tax` (chiffre 479) `= −(chiffre 415)` ; `payable = tax_due − input_tax`
(= 399 + 415, § « Le modèle », point 4, établi par S1 et S3 tableau 25) ; `payable_rounded = arrondir_solde(payable,
…)` (`Overflow` → `BOX_UNRESOLVED`, comme `:1050-1057`) ; `acquisition_base`, `acquisition_tax` comme en effective.
500/510 par le même calcul que l'effective (`max(payable, 0)`, `max(−payable, 0)`). La doc de `TotauxDuFormulaire`
(`vat_form.rs:767-768`, « `taxDue` … au chiffre 399, `inputTax` … du chiffre 479 ») reste juste pour les deux méthodes
(en méthode simple, le 479 est le total du bloc « Crédit d'impôt », le 415 seul) et le dit ; celle de
`FormulaireTva.figures` (`:818`, « Dans l'ordre de `CHIFFRES_DU_FORMULAIRE` ») est récrite pour les deux méthodes (en
méthode simple : `figures` dans l'ordre de `chiffres_de_la_methode`, aucun 399 ni 479 dans la liste, comme en
effective ; l'écran et le PDF les rendent des totaux, 86-5b, Q-5b-5). 289 = 220 + 221 + 225 + 230 + 235 +
280 ; 299 = 200 − 289. **Invariant TVA-0005** (propriété, 1 000 tirages, et pour les deux valeurs de
`DIMINUTIONS_SIMPLE_AU_235` par une fonction de calcul qui reçoit le drapeau — la constante n'est lue qu'à l'appel) :
`299 = Σ base des activités`.

**AC-8** (ex-AC-B7) — `EntreeFormulaire` gagne `pub activites: HashMap<i64, ActiviteLue>` (`activity_number`,
`label`) et `pub taux_nets: HashMap<(i64, i32), TauxNetLu>` (`(activity_id, année)` → `method: VatMethod`, `rate`,
`own_rate`) ; `CodeDuFormulaire` gagne `pub activity_id: Option<i64>` (C-3-1 : `CodeLu` inchangé). Le taux d'une ligne
se lit pour `(activity_id, entry_date.year())`. Une activité absente de `activites` → `BOX_UNRESOLVED` bloquant
(invariant de lecture). Toutes les constructions littérales d'`EntreeFormulaire` reçoivent les champs — à e839c4990,
**12** (périmètre : `grep -rnE 'EntreeFormulaire *\{' crates --include=*.rs` rend 23 lignes, dont dix signatures
`-> EntreeFormulaire {` et la définition du type (`vat_form.rs:490`) écartées *(recompté à la validation P1 de
86-5a1 ; la fiche écrivait « 15 lignes, dont trois signatures », total de 12 juste)* ; trois hors des fichiers de test : `services/formulaire_tva.rs:159`,
`vat_form_generateur.rs:487`, `vat_annual.rs:129`, ce dernier par `..e.clone()` qui les recopie sans geste ; neuf en
tests : `vat_settings_e2e.rs:1206`, `vat_return_freezes_e2e.rs:140`, `vat_returns_tests.rs:463`,
`vat_concordance_tests.rs:223`, `vat_form_tests.rs:86`, `vat_annual_tests.rs:89`, `vat_returns_repository.rs:77` et
`:448`, `vat_return_freezes.rs:103`) ; **à `4e93e7a1a`, 15** (26 lignes, dix signatures et la définition `:493`
écartées) : l'Epic 85 en ajoute trois, en tests, `invoice_vat_codes_e2e.rs:1023`,
`supplier_invoice_vat_codes_e2e.rs:2001`, `diminutions_codees_e2e.rs:286`, à recevoir aussi au temps 1 — et `CodeDuFormulaire` les reçoit à sa seule construction de production,
`vat_lines::code_du_formulaire` (`kesh-db/src/repositories/vat_lines.rs:87`), au générateur et dans les tests ;
inventaire recompté à T0 par `grep -rnE '(EntreeFormulaire|CodeDuFormulaire) *\{' crates --include=*.rs`, signatures
`-> … {` écartées.

**AC-9** (ex-AC-B8) — `Contribution` gagne `pub activity_id: Option<i64>` (JSON `activityId`, omis si `None`) et `pub
hors_comptes_de_tva: bool` (JSON `outsideVatAccounts`, omis si faux) ; `pub fn effet_sur_les_comptes(c:
&Contribution) -> (Decimal, Decimal)` (§ « Le modèle », point 5). Toutes les constructions littérales de
`Contribution` reçoivent les champs (inventaire recompté à T0, `grep -rn 'Contribution {' crates`, signatures et
`PartContribution` écartés). Le JSON d'un formulaire effectif est **identique à l'octet** à celui d'avant (test sur une
fixture de 83-1a sérialisée avant et après).

**AC-10** (ex-AC-B9) — `CodeAvertissementFormulaire` gagne `LineNotServedByMethod`
(`"VAT_FORM_LINE_NOT_SERVED_BY_METHOD"`, bloquant), `NetRateMissing` (bloquant) et `NetRateMethodMismatch` (non
bloquant) — ces deux derniers rendent `CodeAvertissementTva::NetRateMissing.as_str()` et
`NetRateMethodMismatch.as_str()` de 86-3 (aucun second littéral) ; `ALL` passe de dix (neuf de l'Epic 83 et
`PurchaseCodeOnRevenue` de 85-8a1, `vat_form.rs:619`) à **treize**, les trois neuves en fin d'ordre ; `est_bloquant`
les range (bras exhaustifs, `:654-670`).
`AvertissementFormulaire` gagne `pub activity_id: Option<i64>` (JSON `activityId`, omis si `None`), posé par les deux
avertissements de taux net, avec `date` = date de la ligne et `expected` = la méthode de l'année (`as_str`), `found` =
la méthode du taux lu (mismatch seulement). **Le désaccord de méthode se juge par la fonction de 86-1a**,
`kesh_core::accounting::vat_activities::avertissements_taux_net(taux.method, Some(reglage.method))` (86-1a AC-10,
publique), appelée telle quelle comme le fait 86-3 (C-3-21) : elle rend un avertissement → `NetRateMethodMismatch`
**et** `NetRateMissing` (aucun taux de l'année n'est de la méthode, C-5a-8) ; aucune seconde comparaison de méthodes
dans `vat_form.rs` (mutation M19). Différence voulue avec la saisie : 86-3 ne pose dans ce cas que
`VAT_NET_RATE_METHOD_MISMATCH` (avertissement d'écriture, jamais bloquant) ; le formulaire, qui ne peut pas calculer
l'impôt de l'activité, pose en plus `VAT_NET_RATE_MISSING`, bloquant (C-5a-8). `LineNotServedByMethod` pose `expected` = la méthode de l'année. Le numéro
et le libellé de l'activité ne sont pas recopiés sur l'avertissement : l'activité nommée par `activityId` figure
toujours dans `suppliesPerActivity` (AC-6, taux absent compris), où l'écran les lit (C-5a-26). Les avertissements des
parts et de la caducité (86-3) ne sont **pas** des avertissements du formulaire : leur seule source est `GET
…/vat-activities/shares` (C-0-19, Q-5a-7).

**AC-11** (ex-AC-B10) — Avant 2025 : une période TDFN qui commence avant `kesh_vat::checks::SIMPLE_METHOD_FIRST_DAY`
se calcule comme les autres (aucun motif, aucun avertissement neuf) ; son XML est refusé par la crate
(`SIMPLE_METHOD_BEFORE_2025`, AC-22). Test : année 2024 TDFN, formulaire calculé.

**AC-12** (ex-AC-B11) — `corrections_des_lignes` (`:1173`) : en TDFN, la liste des corrections ne porte que le 415
(dérivée des contributions, sans changement de la fonction) ; `parts_non_deductibles` (`:1230`) rend une liste vide en
TDFN (aucun impôt préalable) ; l'avertissement du taux d'une autre période (`ventes_anciennes_des_groupes`, `:1549`) ne
se calcule pas en TDFN (aucune ligne de TVA) — test : aucun `VAT_FORM_RATE_OF_OTHER_PERIOD` en TDFN.

**AC-13** (ex-AC-B12) — Le générateur (`vat_form_generateur.rs`) gagne, **par ses briques** : `reglage_tdfn(year)`,
des codes d'activité dans `catalogue_de_codes` (genre `sale`, chiffre `None`, catégorie, méthodes `{net_tax_rate}`),
une table d'activités et de taux nets tirée (dont une activité sans taux pour l'année, une au taux d'une autre
méthode), des lignes de correction 415 et d'acquisition en rôle `base`, et — pour la propriété AC-5 — des lignes
interdites (ligne `tax`, vente sans activité, correction 410) que le formulaire doit nommer. Les propriétés effectives
existantes gardent leurs graines et leurs résultats (le catalogue étendu ne change pas leurs tirages : fonctions
neuves, non ajout aux listes tirées par les propriétés existantes).

### C. La concordance de la période

**AC-14** (ex-AC-C1) — `concorder` (`vat_concordance.rs:607`) lit l'effet d'une ligne par `effet_sur_les_comptes`
(dans `VueFormulaire::effet` `:394-401` et `cote_de_la_contribution` `:375`) ; le membre « formulaire » de la réponse
est `Σ effet_sur_les_comptes` des lignes du formulaire. Invariant : en effective, il égale `(totals.taxDue,
totals.inputTax)` — sinon `InvariantConcordance::ResiduNonNul` (test). En TDFN, il est nul.

**AC-15** (ex-AC-C2) — `ConcordanceTva` gagne `method: VatMethod` (JSON chaîne) et `computed_totals: Option<Totaux>`
(JSON `computedTotals`, omis en effective ; en TDFN `{ taxDue: totals.taxDue, inputTax: totals.inputTax }`, soit 399
et 479 = −415). Test : une période TDFN sans ligne sur un compte de TVA → `balanced`, `form` et `ledger` nuls,
`computedTotals.taxDue` = l'impôt calculé (399), `computedTotals.inputTax` = −415.

**AC-16** (ex-AC-C3) — Écarts en TDFN, sans genre neuf : une ligne sans code sur un compte de TVA due dans la période
→ `UNCODED_LINE_ON_VAT_ACCOUNT` ; une ligne de TVA d'un code `CH` (passée avant un changement de méthode) sur un compte
de TVA → `CODED_LINE_NOT_COUNTED`, motif `form_warning`, `formWarning = VAT_FORM_LINE_NOT_SERVED_BY_METHOD` ; aucun
écart pour les lignes de vente d'activité, d'acquisition et de 415 (mouvement nul, effet sur les comptes nul) ; aucun
écart base × taux (`vat_lines.rs:630-636`). Le statut suit les règles existantes.

**AC-17** (ex-AC-C4) — Le service (`services/concordance_tva.rs`) est inchangé hors du passage de la méthode. La
concordance d'une période TDFN est servie (`200`) ; en reçu, `409 consideration_not_served`.

*(La concordance annuelle, ex-AC-C5, est 86-5a2 AC-1.)*

### D. L'instantané

**AC-18** (ex-AC-D1, partie pure ; ses deux tests e2e sont 86-5a2 AC-2) — `InstantaneDecompte` gagne
`#[serde(default, skip_serializing_if = "Vec::is_empty")] pub supplies_per_activity: Vec<ParActiviteInstantane>`
(`box`, `activityId`, `activityNumber`, `label`, `rate`, `ownRate`, `base`, `tax` ; montants en chaînes comme les
autres ; `rate`, `ownRate` et `tax` **facultatifs** (`null`, comme au formulaire, AC-6 ; C-5a-27) : l'instantané se
tire aussi du grand livre par la concordance annuelle (`concordance_annuelle.rs:111` `instantane_de`, appelée à `:168`
pour l'année et dans la boucle des périodes), qui ne filtre aucun avertissement bloquant — une activité sans taux net
y est un état de lecture, non un invariant rompu (un taux obligatoire y rendrait `AppError::Internal`, un `500` sur une
lecture). Ce qui ne passe jamais l'instantané sans taux : un **brouillon** (il se crée après son XML d'essai, refusé
`409 VAT_XML_FORM_NOT_FILEABLE` par `VAT_NET_RATE_MISSING`, `xml_de_l_instantane(None, …)` à `depots_tva.rs:1111`) ; l'instantané d'un décompte
déposé porte donc toujours ses taux ; l'avertissement du taux net changé après un dépôt, 86-5a2 AC-8, ne lit que la
présence de l'activité) ; `AvertissementInstantane`
gagne `#[serde(default)] pub activity_id: Option<i64>`. `FORMAT_INSTANTANE` reste `1`. Tests : un instantané effectif
écrit avant la story se relit à l'identique et se réécrit à l'octet ; un instantané TDFN fait l'aller-retour
formulaire → instantané → formulaire sans perte (`instantane_du_formulaire` `:840`, `formulaire_de_l_instantane`
`:1023`), **y compris pour une activité sans taux net** (`rate`, `ownRate`, `tax` à `null`).

**AC-19** (ex-AC-D2) — `lignes_de` (`:735`) : une contribution d'activité donne une ligne d'instantané `form_box =
CHIFFRE_PAR_ACTIVITE`, `rate` = le taux, `base_amount` = sa base, `amount = 0` ; pour une ligne dont le code porte une
activité, `rate_category = None` sur toutes ses lignes d'instantané (§ « Le modèle », point 7) ; le 415 TDFN donne
`form_box = 415`, `rate = None`, `amount` = la contribution. `controler_coherence` passe (aucun montant à plus de
quatre décimales). Test : une ligne de vente d'activité de 1 234,55 à 6,2 % → ligne d'instantané `amount = 0`,
`base_amount = 1234.55`, `rate_category = None`. (L'effet sur le gel des taux légaux est testé par 86-5a2 AC-5 ; ce
gel est le refus existant `VAT_RATE_FROZEN` de 84-2, traversé sans être élargi, qui deviendra un avertissement à l'epic
de suite des périodes déposées.)

*(Le delta, les dépôts, le gel des écritures, le détail d'un dépôt et le brouillon périmé, ex-AC-D3 à AC-D7, sont
86-5a2 AC-3 à AC-7.)*

### E. Le XML

**AC-20** (ex-AC-E1) — `vers_vat_return` (`vat_xml.rs:594`) : pour `variante_simple(f.method) = Some(v)`, il écrit
`ReportingMethod::SimpleTaxRate(SimpleTaxRateMethod { variant: v, supplies_per_activity, acquisition_tax,
input_tax_corrections: lu(415) })` : une `ActivityTurnover` par ligne de `supplies_per_activity` (`ActivityId::parse`
du numéro — une erreur est un invariant rompu, le numéro étant contrôlé à l'écriture par 86-1a : `tracing::error!` puis
`AppError::Internal` ; **de même une ligne dont `rate` est `None`** (C-5a-26, C-5a-27) : elle ne passe jamais
`produire_xml`, qui refuse d'abord le formulaire porteur de `VAT_NET_RATE_MISSING` (`409 VAT_XML_FORM_NOT_FILEABLE`,
`vat_xml.rs:1019-1023`, avant la conversion `:1025`), mais `vers_vat_return` est publique et ne suppose pas cet ordre :
la ligne n'est jamais omise en silence ni écrite à un taux nul, c'est un invariant rompu traité comme le numéro
illisible ; comme `vers_vat_return` rend `Result<VatReturn, Vec<ConstatKesh>>` (`:594`), le développement
choisit entre un contrôle préalable dans `produire_xml` (`:1012`, qui rend `AppError`) et un type d'erreur élargi, et
l'écrit au Change Log ; jamais d'`unwrap` ni d'`expect`, jamais un `422` pour un invariant ; `tax_rate` par
`en_centiemes` ; `turnover` par `en_centimes`, refus `montant_hors_centimes` réunis comme pour les lignes par taux) ;
les acquisitions comme en effective ; `turnover` (200 à 280) comme en effective ; aucun `opted` (le 205 est dans
`figures` en TDFN, point 2, mais `simpleTaxRateMethodType` n'a pas d'`opted` — S4 ; il vaut 0 par construction, point
3 — : la conversion simple ne l'écrit jamais) ; aucun 399 (S3, note 8) ni 479 (totaux non transmis) ; `inputTaxCorrections`
= le chiffre 415, **positif** quand il augmente le montant dû (S3 tableau 25 : la crate l'ajoute, `tax.rs:210`), non
le 479. `TABLE_DES_CHIFFRES` (`vat_xml.rs:148`, quinze entrées) n'est pas dupliquée : la conversion simple lit les
chiffres de la table qui sont dans `chiffres_de_la_methode(f.method)`, **205 excepté**. Test d'inventaire : tout
chiffre de `CHIFFRES_DU_FORMULAIRE_SIMPLE` hors 205, 289, 299, 500, 510 a son élément dans la table ; le 205 a
l'élément `opted`, que la conversion simple n'écrit pas (test : un formulaire TDFN rend un `VatReturn` sans `opted`) ;
tout élément de la table absent de la liste simple est un impôt préalable (400, 405, 410, 420). **Points de la norme
relus au code de `kesh-vat`** (lignes à la tête `14210789f`, rien à y changer) : élément `activityID` (graphie du XSD,
`xml.rs:189`) ; au plus 100 `suppliesPerTaxRate` (`checks.rs:149-150` `MAX_SUPPLY_LINES`, contrôle `:326-340`, pour
les deux méthodes) ; `activityID` de cinq caractères (`model.rs:252-267`, `ActivityId::parse` : cinq chiffres, ou `T` et
quatre chiffres — plus étroit que le XSD, qui admet tout jeton de cinq caractères : écart signalé, Q-5a-10) ; `taxRate`
à deux décimales au plus (`TaxRate` en centièmes, `amount.rs:91-135` ; `en_centiemes` refuse au-delà) ; codes
techniques `T0001` à `T0020` et leurs taux (`checks.rs:28-51`, égaux au tableau 15 de S3), contrôlés à l'écriture
(`checks.rs:475-503`) ; pas d'`opted` dans `SimpleTaxRateMethod` (`model.rs:218-227`). Le XSD n'est pas versionné
(`crates/kesh-api/tests/vat_xml_xsd.rs:1-14`, répertoire local `KESH_ECH0217_DIR`) : AC-22 (a) le lit au gate local.
Test : un formulaire TDFN construit **sans** avertissement et dont une ligne de
`supplies_per_activity` a `rate = None` → `vers_vat_return` (ou le contrôle préalable retenu) rend l'erreur
d'invariant, jamais un fichier (mutation M18).

**AC-21** (ex-AC-E2) — Le 500 du fichier (calculé par la crate sur les chiffres d'affaires écrits) égale
`payable_rounded` du formulaire TDFN au même arrondi : aucun `VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER` sur les fixtures
TDFN (test, deux taux nets, une acquisition, un 415, arrondi au centime et aux 5 centimes).

**AC-22** (ex-AC-E3) — Tests XML : (a) XSD 2.0.0 valide d'un fichier TDFN (`crates/kesh-api/tests/vat_xml_xsd.rs`,
même régime que 83-5a : en CI si le XSD est versionné, sinon au gate local), avec sonde négative ; (b) une période
TDFN semestrielle sans avertissement TVA-0003 (e2e) ; une période trimestrielle en TDFN avec l'avertissement (la
variante est bien `NetTaxRate`) — **en test unitaire** (`vat_xml_tests.rs`, formulaire construit) : une année TDFN
trimestrielle ne se règle pas par l'API (`PERIODICITES_TDFN`, `crates/kesh-core/src/accounting/vat_settings.rs:217-218`) ;
(c) un code technique `T0005` au taux de la norme passe ; (d) une période 2024 TDFN → `422 VAT_XML_REJECTED` portant
`SIMPLE_METHOD_BEFORE_2025` ; (e) TVA-0005 vérifiée par la crate sans refus ; (f) **en test unitaire**
(`vat_xml_tests.rs`, formulaire construit) : 101 lignes par activité → refus de la crate (`max_lines`,
`checks.rs:326-340`), rendu en `422 VAT_XML_REJECTED` comme tout refus de la crate, jamais un fichier tronqué ;
100 lignes passent ; (g) le fichier d'un formulaire TDFN qui porte un 415 a `inputTaxCorrections` positif, aucun
`opted`, et son `payableTax` égale 399 − 479 du formulaire (AC-21).

**AC-23** (ex-AC-E4) — La route `…/xml` d'une période TDFN : `200` (type 1 ou 2), refus inchangés (`409
VAT_XML_FORM_NOT_FILEABLE` si `VAT_NET_RATE_MISSING` ou `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, avec leurs titres
traduits) ; trace `report.exported` inchangée. Le type 1 s'exerce ici ; le type 2, qui suppose un rectificatif, par
l'e2e de 86-5a2 AC-4.

### G. Le service et le contrat (`kesh-api`, `kesh-db`)

**AC-24** (ex-AC-G1) — `GET /vat-periods/{year}/{period}/form` d'une année TDFN convenue inscrite : `200`, `method:
"net_tax_rate"`, `figures` dans l'ordre TDFN, `suppliesPerActivity`, `acquisitions`, `lines` (contributions
`activityId` / `outsideVatAccounts`), `warnings`. `GET /vat-periods/{year}` : périodes `available: true`. Audit
`report.generated` inchangé.

**AC-25** (ex-AC-G2) — `kesh-db` : `vat_lines::code_du_formulaire` (`repositories/vat_lines.rs:87`, appelée par
`codes_des_lignes`, `repositories/vat_form.rs:171`) recopie `activity_id` du `VatCode` ; dans
`repositories/vat_form.rs`, fonction neuve `activites_et_taux_nets(conn, company_id, year)` (activités de la société,
actives ou non, par `vat_activities::list_by_company(executor, company_id, include_inactive = true)` de 86-1a AC-12 —
aucune requête de plus ; taux de `vat_net_rates::list_for_company_year`, 86-1a AC-13 ; un taux dont `method()` rend
`None` — chaîne hors de l'énumération — est un invariant de lecture, `DbError::Invariant`, jamais un taux ignoré en
silence), appelée par `entree_de_la_periode_sur`
(`formulaire_tva.rs:146`) pour l'année du réglage. Multi-société : filtre `company_id` ; test — les activités et taux
d'une autre société ne sont jamais lus.

**AC-26** (ex-AC-G3) — Tests existants qui attendaient `method_not_served` **pour une année TDFN** —
`vat_form_e2e.rs:381` (cas `2026/1`) et la liste `:422-426`, `vat_concordance_e2e.rs:771`, `vat_returns_e2e.rs:552` (son
année TDFN, posée en SQL, garde la périodicité trimestrielle : la conversion la passe en semestrielle), `:1724`,
`vat_annual_e2e.rs:437` — sont convertis : ils attendent **ce que le service rend désormais**. Ils sont convertis
**ici**, parce que le motif se lève ici et qu'ils rougiraient sinon. Ce que chacun attend (aucune année de ces tests ne
porte de code d'activité ni de taux net ; le service seul est exercé, le contenu par activité étant à 86-5a2) :
- `vat_form_e2e.rs` : le formulaire `2026/1` est servi (`200`, `method: "net_tax_rate"`), et la liste de l'année
  (`GET /vat-periods/2026`) porte `available: true` pour chaque période (`:422-426`) ; le cas sort de la table des refus (`:381`) ;
- `vat_concordance_e2e.rs:771` : la concordance de `2026/1` est servie (`200`) — le cas sort de la boucle des refus,
  dont l'assertion « même refus » compare le corps à celui du formulaire (`:778`), et s'affirme à part (formulaire et
  concordance `200`) ; **ce cas se place après** l'assertion finale « aucune trace attendue » de la boucle
  (`:784-788`) ou dans un test à part : servis, le formulaire et la concordance écrivent chacun une trace
  `report.generated` (`vat-form`, `vat-concordance`), que le décompte `avant` de la boucle n'admet pas ; le cas
  `2027/2` (`flat_rate`) reste dans la boucle ;
- `vat_returns_e2e.rs:1724` : la liste des dépôts de l'année porte `unavailableReason: null` pour chaque période (le champ est un
  `Option` sérialisé sans omission, `formulaire_tva.rs:220` : il est `null`, non absent) ;
- `vat_annual_e2e.rs:437` : la concordance annuelle est servie (`200`) ;
- `vat_returns_e2e.rs:552` : **ce n'est pas un `200` partout** — l'année y porte `ecritures_t1` (ventes et achats codés
  au jeu effectif, lignes de TVA comprises), que la TDFN ne sait pas compter. **Le test se monte après la fin du
  semestre** (`monter_a(&pool, "2025-07-15T10:00:00Z")` au lieu de `monter`, dont l'instant `INSTANT` du
  `2025-04-15` tombe dans le semestre 1 : la création y serait refusée `409 VAT_RETURN_PERIOD_NOT_ENDED`, contrôle
  qui précède le XML d'essai, `depots_tva.rs:1227-1232` puis `:1111`). Ainsi monté, le formulaire est servi (`200`)
  avec `VAT_FORM_LINE_NOT_SERVED_BY_METHOD` bloquant, et la création d'un brouillon (`POST /vat-returns`) est refusée
  **`409 VAT_XML_FORM_NOT_FILEABLE`** (`produire_xml` refuse d'abord un formulaire bloqué, `vat_xml.rs:1019-1023`,
  comme `un_formulaire_non_deposable_refuse_la_creation`, `vat_returns_e2e.rs:454`, l'attend en effective), sans
  décompte ni trace (le décompte des traces se relève après la lecture de `GET …/form`, qui en écrit une) ; le test
  garde sa forme — « le même refus » —, mais la référence devient `GET …/xml` de la période (`409
  VAT_XML_FORM_NOT_FILEABLE`, corps identique à celui du `POST`, comme `:454`) : `details.warnings` du refus est
  agrégé par code (`code`, `title`, `lineId`, `count`, `vat_xml.rs:1096`), alors que `warnings[]` de `GET …/form` est
  par ligne ; une comparaison directe des deux échouerait, et le test n'en fait pas.

Restent : les cas `flat_rate` (`vat_concordance_e2e.rs:772` : le taux forfaitaire reste non servi à la sortie de
l'Epic 86, ex-86-6, epic de suite) et `vat_form_tests.rs:268` (liste des chaînes des motifs, inchangée : le motif reste
dans la liste close). Liste recomptée à T0 par `grep -rn 'method_not_served' crates frontend`. *Relevé à `4e93e7a1a`
(reprise de l'Epic 85) : `vat_returns_e2e.rs:552` → `:554` (test `une_annee_tdfn_est_refusee_comme_le_formulaire`,
inchangé), `:1724` → `:1840` ; `vat_concordance_e2e.rs:771`, `:772`, `:778`, `:784-788` → `:775`, `:776`, `:782`,
`:788-792` ; les autres inchangés ; aucun site neuf côté Rust. Côté écran, les sites `method_not_served` (Vitest de
`VatFormScreen`, `vat-form-labels`, `VatAnnualReconciliation`, `VatFilingYearOverview`) emploient des réponses
fabriquées : aucun ne rougit.*

**AC-27** (ex-AC-G4) — **L'export d'une période TDFN, sans garde** : `export_vat_period_form`
(`routes/vat_periods.rs:130`) sert une année TDFN par le même service que `…/form` (86-5b, D-1 (a), l'attend « sans
geste ») ; le rendu est celui de la méthode effective jusqu'à 86-5b — état intermédiaire de la branche, jamais publié
(C-0-1), comme l'écran (§ Pièges) ; aucune capture. Test e2e de robustesse : PDF et CSV d'une période TDFN → `200`,
aucun `panic`, une trace `report.exported` ; il n'affirme rien de la mise en page (86-5b le remplace). (Le PDF et le
CSV du formulaire TDFN sont la 86-5b.)

**AC-28** (ex-AC-G5, partie formulaire) — `docs/api-external.md` : l'introduction du décompte (ligne 2376, « (méthode
effective) » : la TDFN y entre) ; le formulaire (§ vers la ligne 2397 : `method`,
`suppliesPerActivity`, contributions `activityId` et `outsideVatAccounts`, `warnings[].activityId`, figures par
méthode, liste des chiffres TDFN (celle du formulaire en ligne de l'AFC : `figures`, la ligne 323 portée par
`suppliesPerActivity`, chaque ligne `box = 323`), `totals.taxDue` en TDFN = chiffre 399 (impôt des activités et des
acquisitions), `totals.inputTax` = chiffre 479 (= −415), ni 399 ni 479 dans `figures` (comme en effective, Q-5b-5),
impôt sur les acquisitions au taux légal à la date, net et sans déduction (décision du décideur TVA, Q-5a-4), sens du 415 en TDFN (montant d'impôt de la ligne de
correction, qui augmente le montant à payer, Q-5a-1), le 205 toujours nul en TDFN et jamais écrit dans le XML, la
limite des lignes « anciens taux » (numéro non établi) ; la
phrase des lignes 2458-2466, « servi seulement en méthode effective »), la concordance (ligne 2577 : `method`,
`computedTotals`, ce qu'elle compare en TDFN), le XML (ligne 2511 : `simpleTaxRateMethod`, avant 2025 refusé), le
tableau des erreurs (ligne 3072 : `method_not_served` ne vaut plus que pour le taux forfaitaire), les trois codes
d'avertissement neufs ; l'export PDF/CSV d'une année TDFN, servi dans la mise en page effective, n'est pas décrit
(86-5b le décrit) ; chaque changement marqué ⚠️ et « *depuis la release de l'Epic 86* ». Les dépôts, la concordance
annuelle, le brouillon périmé et l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` sont décrits par 86-5a2 AC-12. *Lignes relevées à
`4e93e7a1a` (reprise de l'Epic 85, le fichier a gagné ~308 lignes avant ces sections) : introduction `:2684`,
formulaire `:2705`, phrase « servi seulement en méthode effective » `:2774-2782`, export `:2787`, XML `:2827`,
concordance `:2893`, tableau des erreurs (`VAT_FORM_UNAVAILABLE`) `:3527` ; à `:2702` la liste des périodes nomme
`method_not_served` ; les avertissements du formulaire de 85-8a1 sont décrits `:2761` — les trois neufs s'y ajoutent ;
recontrôle à T0 par `grep -n 'method_not_served\|méthode effective' docs/api-external.md`.*

**AC-29** (ex-AC-G6, partie formulaire) — Titres i18n (quatre locales, `crates/kesh-i18n/locales/*/messages.ftl`, bloc
de la story) : `vat-form-warning-line-not-served-by-method`, `vat-form-warning-net-rate-missing`,
`vat-form-warning-net-rate-method-mismatch` (sans variable, G33 (c)). **Et le titre existant**
`vat-form-warning-correction-negative` (`messages.ftl`, fr-CH `:5621` « Chiffre de correction de l’impôt préalable
négatif », de-CH `:5528`, it-CH `:5529`, en-CH `:5534`), qui s'applique aussi à un 415 TDFN négatif (C-5a-29) : son
complément « de l’impôt préalable » (« Vorsteuer- », « dell’imposta precedente », « Input-tax ») est retiré dans les
quatre locales (« Chiffre de correction négatif », « Korrekturziffer negativ », « Cifra di correzione negativa »,
« Correction box negative »), et de même l'entrée `VAT_FORM_CORRECTION_NEGATIVE` de `VAT_FORM_WARNING_LABELS`
(`vat-form-labels.ts:65`) et l'attente de `VatFormWarnings.test.ts:87` ; aucun autre texte ne cite ce titre
(`grep -rn 'impôt préalable négatif' docs frontend/src crates` à T0).
`frontend/src/lib/features/vat-form/vat-form-labels.ts:57` : trois entrées de données dans `VAT_FORM_WARNING_LABELS`
(dix entrées à `4e93e7a1a`, dont `VAT_FORM_PURCHASE_CODE_ON_REVENUE` `:67` ; treize après, ordre de `ALL`, G33 (f)) ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` recompté. Aucun changement
d'affichage du formulaire (86-5b). La clé de l'avis du taux net changé après un dépôt est à 86-5a2 AC-13 (aucune clé
serveur).

### H. Le manuel (FR, `.tex` seulement)

**AC-30** (ex-AC-H1, partie formulaire) — `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (lignes à
`4e93e7a1a`) : `:532` (« Les périodes indisponibles » : la TDFN n'est plus un motif ; le taux forfaitaire et le reçu
le restent ; la phrase « Les deux derniers ne sont pas encore produits (\emph{Ce que Kesh ne fait pas encore},
ci-dessous) », écrite depuis par la release, se récrit au singulier des motifs qui restent) ; `:558`, la légende de la
figure `tva-decompte-periode-indisponible.png` (« Une période d'une année en TDFN : option grisée… ») : récrite pour
une période indisponible quelconque, sans « TDFN » — **l'image** montre encore une année TDFN et se remplace par 86-5b
(AC-22) ; `:560` (« Ce que Kesh ne fait pas encore », paragraphe ajouté par la release : « Le décompte selon la méthode
des taux de la dette fiscale nette … n'est pas encore produit » → seuls le taux forfaitaire et les contre-prestations
reçues restent) ; `:564` (la concordance existe en TDFN ; ce qu'elle y compare, § « Le modèle », point 6). La
description de l'écran du formulaire TDFN est la 86-5b. `:646` (dépôt, taux net changé après un dépôt — avertissement,
jamais refus —, avant 2025, sens du 415, Q-5a-8) et la
conformité légale sont à 86-5a2 AC-15. Un taux écrit dans ces phrases s'écrit `6,2~\%` au `.tex` (virgule ; la
liaison `~` de LaTeX, C-9-12 du registre ; C-0-27 vise la chaîne des formateurs), jamais « 6.2 % ». PDF non régénéré.
Les phrases hors de ce chapitre (`presentation-de-kesh.tex` R060, `bienvenue-dans-kesh.tex:30`) sont à 86-9 (AC-11).

## Tâches

- [x] **T0 — Étape 0** : recontrôler chaque ligne citée ; lire les fiches 86-1a, 86-1b, 86-3, 86-4a, 86-4b, 86-5b,
  86-5a2 (et, statut `moved`, ex-86-6, ex-86-7 et ex-86-8) dans leur dernier état et la tête des Epics 84 et 85 reprise
  par la branche (C-0-1) ; vérifier les noms de la section « Dépendances » ; écrire au Change Log les écarts et leur
  traitement.
- [x] **T1 — Tests d'abord** (rougissent sans le code) : AC-1, AC-2 à AC-13, AC-14 à AC-16, AC-18, AC-19.
- [x] **T2 — `kesh-vat`** : constantes et registre (AC-1).
- [x] **T3 — `kesh-core`, formulaire** : AC-2 à AC-12 (`vat_form.rs`, tests dans un fichier neuf
  `vat_form_simple_tests.rs`, déclaré comme `vat_form_tests.rs`).
- [x] **T4 — générateur** : AC-13 et propriétés AC-5, AC-7.
- [x] **T5 — concordance** : AC-14 à AC-16 (`vat_concordance.rs`).
- [x] **T6 — instantané** : AC-18, AC-19 (`vat_returns.rs` : `InstantaneDecompte`, `lignes_de`,
  `instantane_du_formulaire`, `formulaire_de_l_instantane`).
- [x] **T7 — `kesh-db`** : AC-25 (`repositories/vat_form.rs`, `vat_lines.rs`) ; **gate complet** (règle `kesh-db`).
- [x] **T8 — `kesh-api`** : AC-20, AC-21, AC-24, AC-27, AC-17 (`vat_xml.rs`, `formulaire_tva.rs`,
  `concordance_tva.rs`, `routes/vat_periods.rs`) ; `kesh-report` : champs neufs des constructions de `FormulaireTva`
  (`vat_form_fixture.rs`, `csv.rs`, `pdf/vat_form/tests.rs`), mécanique — **posés au temps 1**, avec les autres
  constructions hors de `kesh-core` (§ « Dérogation », temps 1), pour que le workspace compile ; rien à refaire ici.
- [x] **T9 — tests e2e et conversions** : AC-26 et l'étape (7) de `vat-form.spec.ts` **au temps 1** (avec l'AC-2,
  § « Dérogation ») ; montages TDFN réutilisables (C-5a-24 : année TDFN, activités, taux
  nets, ventes d'activité ; le montage du décompte déposé est à 86-5a2) ; e2e AC-15, AC-22, AC-23, AC-24, AC-27 ; E2E
  Playwright `vat-form.spec.ts` étape (7) convertie (C-5a-18), au temps 1.
- [x] **T10 — textes** : AC-28, AC-29, AC-30 ; garde G33 verte.
- [x] **T11 — mutations** (§ Dev Notes), chacune nommée au Change Log avec le test qui rougit.
- [x] **T12 — gates** (§ Dev Notes) ; Change Log, File List, notes de version.

## Dev Notes

### Ce que cette story ne fait pas

- Ni les dépôts TDFN, le brouillon périmé, le rectificatif, la concordance annuelle, le delta, ni l'avertissement du
  taux net changé après un dépôt (86-5a2, qui dépend de cette story).
- Ni l'écran du formulaire TDFN, ni son PDF, ni son CSV (86-5b) ; ni le taux forfaitaire (non servi à la sortie de
  l'Epic 86 : ex-86-6, epic de suite, qui lèvera le dernier motif de méthode) ; ni l'écriture de décompte (ex-86-7,
  epic « Comptabiliser et payer ») ; ni les transitions de méthode (ex-86-8, Epic 87) ; ni les avertissements des
  parts et de la caducité au formulaire (86-3 les porte à la saisie et sur `…/shares`, seule source, C-0-19 ; le
  formulaire ne les répète pas, l'écran du formulaire de 86-5b les lit par cette route).
- Ni migration, ni route neuve, ni action d'audit neuve.
- Ni `netTaxRateMethod` (périodes avant 2025, hors conception).

### Pièges

- **Un impôt par ligne** paraît plus « traçable » : il casse `vat_return_lines.amount` (huit décimales) et
  `controler_coherence`. L'impôt TDFN vit dans `suppliesPerActivity` et les totaux (C-5a-3).
- **`effet_sur_les_totaux` dans la concordance** : laissé tel quel, chaque 415 TDFN deviendrait un écart
  `TAX_LINE_OFF_VAT_ACCOUNT` ; d'où `effet_sur_les_comptes` (mutation M5).
- **`CHIFFRES_DU_FORMULAIRE` itéré en dur** : tout site qui itère cette liste passe par `chiffres_de_la_methode`
  (inventaire ci-dessous) ; ceux du delta et de la concordance annuelle sont à 86-5a2.
- **JSON effectif** : les champs neufs sont omis quand vides ou faux ; un test compare l'octet (AC-9). Les tests
  existants de 83-1b, 83-3a, 84-3a ne changent pas.
- **Données jamais vues par l'Epic 84** (commun avec 86-5a2) : un instantané TDFN porte `rate_category = NULL` sur les
  lignes d'activité ; `counted_line_in_rate_range_in_tx` (`vat_returns.rs:1103`) filtre par égalité de catégorie et
  les ignore donc — voulu (testé par 86-5a2 AC-5).
- **Écran intermédiaire** : entre cette story et 86-5b, l'écran du formulaire (83-2b) recevrait un formulaire TDFN
  qu'il afficherait selon la mise en page effective. L'epic n'entre dans `main` que terminé (C-0-1) ; aucune capture
  de cet état n'est prise ; l'E2E converti ne visite pas d'année TDFN. **Même règle pour l'export PDF/CSV** (AC-27,
  C-5a-11) : servi dans la mise en page effective jusqu'à 86-5b, sans garde ni capture.
- **XML entre les deux temps** : tant que le temps 2 n'a pas posé l'AC-20, `vers_vat_return` écrit encore
  `ReportingMethod::Effective` pour une année TDFN ; un fichier tiré d'une période TDFN sans avertissement bloquant
  (exportations seules, par exemple) serait donc faux. État de la branche entre les deux commits, jamais publié
  (C-0-1) ; aucun test du temps 1 ne le tire (les conversions de l'AC-26 n'exercent que des périodes bloquées ou sans
  ligne).
- **État intermédiaire des dépôts** : le motif levé ici (AC-2) ouvre aussi, par `formulaire_tva_et_entree_sur` et
  `concordance_annuelle.rs:153`, les dépôts et la concordance annuelle d'une année TDFN. Entre cette story et 86-5a2,
  le recalcul d'un dépôt TDFN (`delta_entre_instantanes`), le brouillon périmé et la somme annuelle ignorent encore les
  activités : état de la branche, jamais publié (C-0-1) ; aucun e2e de cette story n'exerce leur contenu (les
  conversions d'AC-26 n'exercent que le service, sans contenu par activité).

### Tests prescrits

- **`kesh-vat`** : AC-1.
- **`kesh-core`** (`vat_form_simple_tests.rs`, neuf) : un test par case de la table du point 3 (dont effective +
  code d'activité) ; un test de l'avertissement commun de 85-8a1 en TDFN (Q-5a-9) : une ligne `base` d'un compte de
  produit portant un code d'achat, puis d'acquisition, porte `VAT_FORM_PURCHASE_CODE_ON_REVENUE` (non bloquant, le XML
  n'est pas refusé), l'achat sans contribution, l'acquisition à sa base du 38x ; exemple chiffré complet en centimes — deux activités (taux nets 6,2 % et 0,6 %, synthétiques), une
  vente de 10 000.00 et une de 2 500.00, une diminution de 500.00, une exportation de 1 000.00, une acquisition de
  2 000.00 au taux normal 8,1 %, un 415 de 120.00, un don de 300.00 : 200 = 13 500.00, 220 = 1 000.00, 235 = 500.00,
  289 = 1 500.00, 299 = 12 000.00 = Σ activités, activité 1 : 9 500.00 × 6,2 % = 589.00, activité 2 : 2 500.00 × 0,6 %
  = 15.00 (chaque ligne par activité `box = 323`), 205 = 0, acquisition 162.00, 399 = 766.00, 415 = 120.00,
  479 = −120.00, 500 = 399 − 479 = 886.00, 910 = 300.00 (vérifier l'exemple à T1, valeurs recalculées
  à la main au Change Log) ; un 415 négatif en TDFN : `VAT_FORM_CORRECTION_NEGATIVE`, non bloquant, XML non refusé
  (C-5a-29) ; propriétés AC-5, AC-7 (1 000 tirages, graine fixe) ; AC-2, AC-3, AC-4, AC-10 à AC-12 ;
  JSON effectif à l'octet (AC-9).
- **`kesh-core`** (`vat_concordance_tests.rs`, `vat_returns_tests.rs`) : AC-14 à AC-16, AC-18, AC-19.
- **`kesh-db`** : lecture AC-25 (deux sociétés).
- **`kesh-api`** : `vat_xml_tests.rs` (AC-20, AC-21, inventaire de la table ; AC-22 b, période trimestrielle ;
  AC-22 f, g) ;
  `vat_xml_xsd.rs` (AC-22 a) ; e2e `vat_form_e2e.rs` (AC-24, AC-11), `vat_concordance_e2e.rs` (AC-15, AC-16),
  `vat_xml_e2e.rs` (AC-22 b-e, AC-23), `vat_form_export_e2e.rs` (AC-27, robustesse) ; conversions AC-26 ; garde G33.
- **Frontend** : Vitest des libellés (`vat-form-labels.test.ts`, `i18n-keys.test.ts`) ; E2E `vat-form.spec.ts`.

### Mutations prescrites (chacune rougit au moins un test nommé au Change Log)

Numéros d'origine gardés ; M7, M8 et M15 sont à 86-5a2 ; M12 et M17 sont **communes** (le test de cette story et
celui de 86-5a2 rougissent tous deux) ; M18 et M19 sont neuves (validation P1 de 86-5a1) ; M20 et M21 viennent de la recherche du
17.12 sur le formulaire.

| # | Mutation | Doit rougir |
|---|---|---|
| M1 | l'impôt d'une activité au taux **légal** au lieu du taux net | exemple chiffré, AC-21 |
| M2 | diminution d'activité comptée au 200 alors que `DIMINUTIONS_SIMPLE_AU_235 = true` | exemple chiffré, TVA-0005 |
| M3 | `NetRateMissing` non bloquant | AC-10, AC-23 |
| M4 | `motif_d_indisponibilite` garde `NetTaxRate` | AC-2, AC-24 |
| M5 | la concordance lit `effet_sur_les_totaux` | AC-15, AC-16 |
| M6 | `vers_vat_return` écrit `Effective` pour une année TDFN | AC-20, AC-22 |
| M9 | acquisitions TDFN non comptées | exemple chiffré |
| M10 | ligne d'un code d'activité comptée en effective | AC-4 |
| M11 | signe du 415 TDFN inversé | exemple chiffré, AC-21 |
| M12 | `rate_category` gardé sur les lignes d'activité de l'instantané (commune) | AC-19 ; et 86-5a2 AC-5 |
| M13 | `effet_sur_les_comptes` = `effet_sur_les_totaux` pour toute contribution | AC-14 (invariant), AC-16 |
| M14 | une contribution d'activité routée vers `ventes` (`supplies_per_rate`) | AC-6 (`supplies_per_rate` vide en TDFN), exemple chiffré |
| M16 | totaux TDFN lus du cumul de la boucle (`effet_sur_les_totaux`) | exemple chiffré (500), AC-21 |
| M17 | `instantane_du_formulaire` rejette une activité sans taux (taux obligatoire) (commune) | AC-18 (aller-retour sans taux) ; et l'e2e de la concordance annuelle de 86-5a2 AC-2 (`200`, non `500`) |
| M18 | `vers_vat_return` omet une ligne d'activité sans taux (ou l'écrit au taux 0) | AC-20 (ligne sans taux : erreur d'invariant) |
| M19 | `vat_form.rs` compare lui-même la méthode du taux à celle de l'année, sans `avertissements_taux_net` (relecture : la fonction de 86-1a mutée pour ne rien rendre doit faire rougir le test du mismatch au formulaire) | AC-10 |
| M20 | le 415 compté dans `tax_due` (399) au lieu de `input_tax` (479 = −415) en TDFN | exemple chiffré (399 = 766.00, 479 = −120.00), AC-15 (`computedTotals`) |
| M21 | la conversion simple écrit `opted` (chiffre 205) | AC-20 (test d'inventaire, `VatReturn` sans `opted`), AC-22 g |

### Inventaire des sites non résolus

**Classe 1 — un site qui traite les lignes par taux (`supplies_per_rate`) et oublie les activités.** Ensemble clos,
`grep -rn 'supplies_per_rate' crates --include=*.rs` hors tests (26 sites à e839c4990 ; 27 lignes à `4e93e7a1a`, mêmes sites, positions décalées : `vat_form.rs:839, :1128, :1150`, `vat_xml.rs:660`, `depots_tva.rs:476, :746, :872`, `concordance_annuelle.rs:987`, `vat_annual.rs:1096`, `csv.rs:3314`, `pdf/vat_form.rs:485` ; les autres inchangés) ; inventaire commun aux deux
fiches, chaque site résolu par l'une d'elles :

| Site | Résolution |
|---|---|
| `vat_form.rs:821, :1098, :1120` | `supplies_per_activity` posé à côté (AC-6) |
| `vat_returns.rs:568, :851, :918, :1057` (instantané et retour) | AC-18 |
| `vat_returns.rs:1185, :1196, :1257, :1304` (delta) | 86-5a2 AC-3 |
| `vat_annual.rs:352, :443, :662, :1080` | 86-5a2 AC-1 |
| `vat_xml.rs:629` | AC-20 |
| `depots_tva.rs:472` (brouillon périmé, `ecarts`) | 86-5a2 AC-7 |
| `depots_tva.rs:742, :868` (détail) | 86-5a2 AC-6 |
| `concordance_annuelle.rs:917` | 86-5a2 AC-1 |
| `routes/vat_periods.rs:466` (libellés du PDF) | **angle mort assumé** : rendu effectif provisoire en TDFN (AC-27), 86-5b |
| `routes/vat_periods.rs:565` | test (`#[cfg(test)]` dès `:494`) : champ ajouté |
| `kesh-report/src/pdf/vat_form.rs:470`, `csv.rs:3493` | **angle mort assumé** : 86-5b (rendu effectif provisoire, `supplies_per_rate` vide en TDFN) |
| `kesh-report/src/pdf/vat_form/tests.rs:49` (sous `src/`, test) | champ ajouté si la fixture le demande |
| `kesh-report/src/vat_form_fixture.rs:165, :198` | champ ajouté (fixture) |

Les sites résolus par 86-5a2 restent, entre les deux stories, l'état intermédiaire du § Pièges.

**Classe 2 — un site qui itère `CHIFFRES_DU_FORMULAIRE` pour un formulaire de méthode quelconque** (`grep -rn
'CHIFFRES_DU_FORMULAIRE' crates frontend/src`) : `vat_form.rs:1060` → `chiffres_de_la_methode` (ici) ;
`vat_annual.rs:422` et `vat_returns.rs:1274-1279` (ordre du delta) → idem, par 86-5a2 ; `kesh-report` `csv.rs:1389`,
`pdf/vat_form.rs:411` → angle mort 86-5b ; `routes/vat_periods.rs:505-558`, `:691` (tests), `vat_form_fixture.rs`
(fixture effective), `vat-form-labels.test.ts:40` → inchangés (effectifs par nature). *(À `4e93e7a1a` : `vat_form.rs:1090`, `csv.rs:1287-1291`, `pdf/vat_form.rs:421-425`.)*

**Classe 3 — un site qui rend `method_not_served`** : `motif_d_indisponibilite` (seul calcul du motif ; ses appelants
`formulaire_tva.rs:125`, `:255`, `concordance_annuelle.rs:153` ; les dépôts et l'export le reçoivent par
`formulaire_tva_et_entree_sur`). Aucun autre site n'écrit la chaîne (`vat_form.rs:356`).

**Classe 4 — une ligne `CH` perdue en silence en TDFN** : la table du point 3 est close sur (rôle ∈ {base, tax}) ×
(genre ∈ {sale, purchase, acquisition, correction, outside}) ; les rôles différés ne sont jamais comptés (filtre
commun, `consideration_not_served` en reçu). Propriété AC-5.

### Dérogation à la règle de splitting (C-0-15, C-0-18)

Décompte des modules (même règle que la fiche d'origine : crates et frontend, la documentation à part) : `kesh-vat`
(trois constantes), `kesh-core` (formulaire, concordance, instantané, générateur), `kesh-db` (deux dépôts),
`kesh-api` (trois services, une route), `kesh-report` (constructions de structures, mécanique), `kesh-i18n` (trois
titres) et le frontend (données de libellés, E2E converti) — **sept modules**, plus de cinq : la règle de splitting
préventif (§ *Review Iteration Rule* du `CLAUDE.md`) demanderait de découper encore, et l'exception « cycle de
dépendance ou fusions intermédiaires intestables » ne s'applique pas.

**Motif de la dérogation : C-0-15 du registre**, prolongé par **C-0-18** (fin de la cascade : la borne de dix stories
est atteinte ; un nouveau signal de découpage se déclare au Project Lead et ne fait plus sortir de story). Ce n'est
pas un argument sur les modules. Contreparties, écrites ici :

1. **Développement en deux temps strictement séparés**, chacun avec son commit et **sa revue de code complète**
   (C-0-18) :
   - **Temps 1 — le calcul pur** (`kesh-vat`, `kesh-core`) : AC-1 à AC-16, AC-18, AC-19 ; tâches T0 à T6. Les champs
     neufs d'`EntreeFormulaire`, `CodeDuFormulaire`, `Contribution` et `FormulaireTva` sont posés dès ce temps dans
     toutes leurs constructions hors de `kesh-core` (mécanique : la recopie réelle d'`activity_id` à
     `code_du_formulaire` — une ligne —, vides ailleurs), pour que le workspace compile ; cela comprend celles
     d'`EntreeFormulaire` et de `CodeDuFormulaire` inventoriées à l'AC-8, et les
     constructions hors de `kesh-core` qui se lisent à `grep -rnE '(FormulaireTva|Contribution|AvertissementFormulaire|InstantaneDecompte|AvertissementInstantane) *\{' crates`, signatures et `kesh-core/src` écartés (à e839c4990 :
     `kesh-report/src/vat_form_fixture.rs:39, :159` — que `kesh-report/src/csv.rs` et
     `kesh-report/src/pdf/vat_form/tests.rs` emploient sans construction littérale (`csv.rs:3314` et `tests.rs:467` sont des
     signatures `-> FormulaireTva {`) —, `kesh-api/src/services/vat_xml_tests.rs:52, :431`, `kesh-api/src/services/depots_tva_tests.rs:23`,
     `kesh-api/src/routes/vat_periods.rs:553`) ; aucune lecture neuve hors de `kesh-core`. **Et, parce que l'AC-2 lève le motif dès ce temps**, les conversions de l'AC-26 et
     l'étape (7) de `vat-form.spec.ts` (C-5a-18) : sans elles, les tests qui attendent `method_not_served` pour une
     année TDFN rougiraient au commit du temps 1 (une conversion n'exerce que le service, que le temps 1 rend déjà :
     les années de ces tests ne portent aucun code d'activité ; ce que chacune attend est à l'AC-26 — le dépôt de
     `vat_returns_e2e.rs:552` y est refusé, non servi).
     Gates du temps 1 : la recopie touche un dépôt (`kesh-db/src/repositories/vat_lines.rs`) — **nextest complète,
     sans ciblage** (règle `kesh-db` du `CLAUDE.md`), `fmt`, `clippy`, et l'E2E partiel `vat-form.spec.ts`.
   - **Temps 2 — le service et le contrat** (`kesh-db`, `kesh-api`, `kesh-report`, `kesh-i18n`, frontend, documents) :
     AC-17, AC-20 à AC-25, AC-27 à AC-30 ; tâches T7, T8, T9 (hors AC-26 et l'étape (7)), T10 à T12 ; dépend du
     temps 1 ; gates du § « Gates prescrits ».
2. **Si une passe de validation ou de revue voit un défaut recyclé**, le signal se déclare au Project Lead (C-0-18) ;
   aucune story ne sort plus ; les deux temps restent strictement séparés, chacun avec sa revue complète.
   *Validation P1 de 86-5a1 : signaux déclarés au Project Lead par son rapport — sept modules (signal de la règle,
   non recyclé) ; et deux défauts recyclés (AC-20 non suivi quand le taux d'une activité est devenu facultatif à la
   P1 de l'ex-86-5a ; temps 1 rouge, né de la coupe en deux temps du découpage). Traitement C-0-18 : aucune sortie,
   deux temps stricts.*

Risque accepté : la revue de code relit le transport fichier par fichier (classe 1 de l'inventaire), et chaque temps
passe sa propre revue.

### Audit, RBAC, multi-société, captures

- **Audit** : aucune action neuve ; `report.generated` et `report.exported` inchangés.
- **RBAC** : aucune route neuve ; exigences existantes (`EXIGENCES_FORMULAIRE_TVA`).
- **Multi-société** : activités et taux nets lus pour `acces.company_id()` ; test AC-25.
- **Captures** : aucune (aucun contrôle visible modifié ; le formulaire TDFN à l'écran est la 86-5b).

### Gates prescrits (au développement, non lancés à la préparation)

- La story touche `crates/kesh-db/` (dépôts de lecture) : **nextest complète, sans ciblage**, au dernier commit de
  code (et pendant la boucle dès qu'un patch touche un dépôt) ; base de gate remise à zéro avant.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`.
- Gate frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`).
- **E2E partiel** : `vat-form.spec.ts` (converti) ; validation XSD consignée au journal si elle ne tourne pas en CI.
- `scripts/gate-ci.sh` et E2E complet : fin d'epic.

### Références

- Conception : § 1.4, § 3.1, § 3.2, § 5, § 12 *TVA-6* ; addendum du 2026-12-05. Droit : `droit-tva.md` § 1, 1.2,
  9.1-9.3, 11.5. Registre : C-0-1, C-0-5, C-0-6, C-0-11, C-0-15, C-0-18, C-0-19, Q-0-2.
- Fiches : `83-1a` (AC-9, C-1a-6, générateur), `83-3a` (concordance, C-3a-12), `83-5a`, `83-5b` (C-5b-21), `84-1`
  (instantané, C-1-1, C-1-5) ; 86-1a, 86-1b, 86-3, 86-4a, 86-5a2, 86-5b ; ex-86-6, ex-86-7 et ex-86-8 (sorties de
  l'epic, C-0-16, C-0-17, C-0-18).

## Dépendances (à recontrôler à la validation et à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| D-1 | **86-1a** (domaine, dépôts) | Tables et colonne de la migration ; `VatCode::activity_id` ; `VatActivity` (`id`, `activity_number`, `label`, `active`) ; `VatNetRate` (`activity_id`, `year`, `method()`, `rate`, `own_rate`) ; `vat_net_rates::list_for_company_year` ; `vat_activities::list_by_company(executor, company_id, include_inactive)` (AC-12 de 86-1a) ; la fonction pure `kesh_core::accounting::vat_activities::avertissements_taux_net(method, methode_de_l_annee)` (AC-10 de 86-1a, publique), seul juge du désaccord de méthode (AC-10) ; module `kesh_vat::droit` et `CONSTANTES_A_CONFIRMER: &[ConstanteAConfirmer]` (patron de tests) ; `activity_number` contrôlé à l'octet par `ActivityId::parse` à l'écriture ; un code employé ne change pas d'activité (`409 VAT_CODE_IN_USE`) ; règle du code d'activité (genre `sale`, chiffre `NULL`, catégorie posée, méthodes ⊆ {`net_tax_rate`, `flat_rate`}, juridiction `CH`). Les écritures des taux nets et les routes de 86-1b sont des attentes de 86-5a2. |
| D-2 | **86-3** | `CodeAvertissementTva::NetRateMissing` et `NetRateMethodMismatch` et leurs chaînes (réemployées, AC-10) ; aucune activité dans `CodeLu` (C-3-1) ; lignes de vente d'activité en rôle `base` au montant TVA comprise, diminutions au débit (Q-0-2) ; acquisitions et corrections 415 en rôle `base` seul (Q-3-2) — **la ligne de 415 porte le montant de la correction** (Q-5a-1) : si 86-3 ou son manuel disent « base × taux », l'un des deux se corrige à la validation. Recontrôlé à la validation P1 de l'ex-86-5a : 86-3 ne dit ni l'un ni l'autre (son AC-3, cas 5, admet la ligne ; son AC-16 dit « saisies en ligne de base ») ; son manuel gagnerait à dire « le montant de la correction » (signalé). Route `GET …/vat-activities/shares`, seule source des parts (C-0-19). |
| D-3 | **86-4a** (serveur) | Documents d'une année TDFN : lignes de vente d'activité en rôle `base`, TVA comprise, sans ligne de TVA ; avoirs au débit du même code ; rien d'autre. |
| D-4 | **86-5b** | Affichage du formulaire TDFN (`suppliesPerActivity`, avertissements neufs et leurs titres, `computedTotals` de la concordance) ; PDF/CSV TDFN (l'export est déjà servi, sans garde : AC-27, conforme à sa D-1 (a)) ; description de l'écran au manuel ; parts lues sur `…/shares` (C-0-19). Écarts de forme avec sa D-1 signalés à l'orchestrateur (validation P1 de l'ex-86-5a) : `suppliesPerActivity` omis en effective (sa lecture « absent ou vide » l'admet), `activityId` omis hors activité, champs d'avertissement (C-5a-26), avertissements des parts hors formulaire (Q-5a-7, C-0-19). Ce que 86-5b attend des dépôts et de la concordance annuelle est livré par 86-5a2. Recherche du 17.12 : 86-5b rend le 399 (`taxDue`) et le 479 (`inputTax` = −415, total du crédit d'impôt) en TDFN, le 415 sous le libellé du formulaire (art. 38), le chiffre 323 sur les lignes par activité, le 205 en section I ; aligné dans sa fiche le même jour. C-5a-29 (validation P8) : `VAT_FORM_CORRECTION_NEGATIVE` vaut aussi pour un 415 TDFN négatif ; son titre est neutralisé ici (AC-29), mais son message détaillé (`VatFormWarningDetail.svelte`) nomme le 415 par `formBoxLabel` — 86-5b le fait passer par `vatFormBoxLabelFor(box, method)` en TDFN. |
| D-5 | **ex-86-6** (epic de suite des taux forfaitaires, fiche `moved`) | Le taux forfaitaire n'est pas servi à la sortie de l'Epic 86 (`method_not_served`, C-0-18). Cette story écrit générique ce que l'epic de suite réemploiera sans reprise : `variante_simple`, `chiffres_de_la_methode`, `contributions_de_ligne_simple`, `totaux_simples`, la lecture des taux nets **paramétrée par `reglage.method`** ; l'epic de suite retirera `FlatRate` de `motif_d_indisponibilite` et convertira les cas `flat_rate` des tests. Le comportement avant 2025 (AC-11, AC-22 d) et les deux avertissements de taux sur une ligne dont le taux est d'une autre méthode (mismatch non bloquant + missing bloquant) répondent à ce que sa fiche attend (ses AC-13 et AC-8, à recontrôler à sa reprise). L'avertissement du taux net changé après un dépôt (jamais un refus), taux `flat_rate` compris, est à 86-5a2. |
| D-6 | **ex-86-7** (epic « Comptabiliser et payer », fiche `moved`) | Sa D-6 et son piège 1 attendent « impôt calculé dans `amount` » des lignes d'activité de `vat_return_lines` : **écart** — ici `amount = 0` (C-5a-3, AC-19). Recontrôlé à la validation P1 de l'ex-86-5a : sans effet fonctionnel — ex-86-7 tire le montant de `totals.payable_rounded` (son AC-3) et ne forme sa partie (a) que des lignes `vat_role = tax` (son piège 1) ; le 415 TDFN est en rôle `base`, son `amount` non nul n'y entre pas. Ses textes sont à corriger (signalé). Montages TDFN réutilisables (C-5a-24, commun avec 86-5a2) ; `vat_return_lines.amount` vaut 0 sur les lignes d'activité, à transmettre avec la fiche. |
| D-7 | **ex-86-8** (transitions de méthode, Epic 87, fiche `moved`) | Sa D-2 (sens du 410 et du 415 en effective inchangé) tient : `prealable` n'est pas modifié ; le 415 de la TDFN est un chemin propre. Q-5a-8 lui est signalée. |
| D-8 | **Epic 84** | 84-6a, 84-6b, 84-7 terminées quand la branche reprend la tête de l'Epic 84 : lignes citées recontrôlées (instantané) ; aucune attente neuve. |
| D-9 | **Epic 85** (sur la branche, `4e93e7a1a`) | Aucune attente neuve (documents codés : 86-4a). Ce qu'il a posé et que cette story garde : `PurchaseCodeOnRevenue` (dixième avertissement, non bloquant, commun aux méthodes, Q-5a-9) ; le refus de la ligne de TVA d'un code sans impôt préalable en effective (`sans_impot()`, sans effet en TDFN où toute ligne `tax` est non servie) ; `CodeLu.reverse_charge` (sans effet sur le comptage) ; le formateur serveur `kesh_core::accounting::vat_lines::format_vat_rate` (`vat_lines_documents.rs:239`), sans emploi ici. |
| D-10 | **Epic 87** | TDFN + reçu reste `consideration_not_served` (C-0-11). |

Ce qui attend cette story : **86-5a2** (tout : instantané, `chiffres_de_la_methode`, `variante_simple`,
`LigneParActivite`, `totaux_simples`, montages TDFN), 86-5b (formulaire, concordance, export).

## Choix autonomes et questions produit

Numéros d'origine gardés (ex-86-5a). Les choix C-5a-14 et C-5a-15 sont dans 86-5a2 ; C-5a-13, C-5a-24, C-5a-26 et
C-5a-27 sont **communs** aux deux fiches (recopiés dans chacune, dit ici et là).

- **C-5a-1** — **Un seul calcul**, une branche par méthode pour les contributions et les totaux (§ « Le modèle »,
  point 1). Alternative : `calculer_formulaire_simple` séparé (doublerait filtres et assemblage). Réversible.
- **C-5a-2** — Les contributions par activité portent le chiffre `CHIFFRE_PAR_ACTIVITE` et `activityId` ; le numéro
  n'est jamais écrit dans le XML. Alternative : un chiffre par activité (310 + rang : instable si une activité se
  désactive). Réversible tant qu'aucun décompte TDFN n'est déposé. *(Amendé le 2026-12-17, recherche sur le
  formulaire : la constante vaut **323**, chiffre de la ligne unique « Prestations » du formulaire TDFN, établi (S1),
  et non plus 322 « interne, à confirmer » ; le nom est gardé — il nomme le chiffre que porte chaque ligne par
  activité ; le détail par activité reste interne, comme l'écran « Calcul » du portail.)*
- **C-5a-3** — L'impôt TDFN (activités, acquisitions) se calcule **par agrégat**, jamais par ligne (DECIMAL(19,4) de
  `vat_return_lines`, identité avec la crate) ; `totaux_simples` est la seule somme. Alternative : impôt par ligne,
  arrondi (arrondi intermédiaire interdit, § 5).
- **C-5a-4** — Le 415 de la TDFN compte le **montant de la ligne** de correction (`débit − crédit`), sans taux
  (Q-5a-1). Alternative : base × taux légal (sous-centime → `422` au XML, qui exige le centime pour le 415).
- **C-5a-5** — Drapeau `hors_comptes_de_tva` sur la contribution et `effet_sur_les_comptes`, seule règle lue par la
  concordance. Alternative : passer le rôle de la ligne à la concordance (plus fragile, deux lectures).
- **C-5a-6** — Concordance TDFN : membre « formulaire » = effets sur les comptes (nul) ; `method` et `computedTotals`
  ajoutés ; aucun genre d'écart neuf. Alternative : ne pas servir la concordance en TDFN (contraire au tableau de
  l'epic).
- **C-5a-7** — Un seul avertissement bloquant neuf, `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, pour les lignes que la
  méthode de l'année ne sait pas compter (ligne `tax` en TDFN, vente imposable sans activité, correction 410/420, code
  d'activité non valide pour la méthode ; code d'activité en effective). Alternative : `BOX_UNRESOLVED` (moins
  parlant) ou un code par cas.
- **C-5a-8** — `VAT_NET_RATE_METHOD_MISMATCH` non bloquant **et** `VAT_NET_RATE_MISSING` bloquant quand le taux de
  l'année est d'une autre méthode (aligné sur ce qu'attendait la fiche des taux forfaitaires, AC-8 de l'ex-86-6) ;
  chaînes de 86-3 réemployées.
- **C-5a-9** — `activityId` sur l'avertissement du formulaire et sur l'avertissement d'instantané (additif).
- **C-5a-10** — Avant 2025 : formulaire servi, XML refusé par la crate (`SIMPLE_METHOD_BEFORE_2025`), donc aucun
  dépôt ; aucun motif neuf (Q-5a-6).
- **C-5a-11** — Export PDF/CSV d'une année TDFN : **servi sans garde** par le même service que le formulaire, dans la
  mise en page effective jusqu'à 86-5b ; état intermédiaire de la branche, jamais publié (C-0-1), traité comme l'écran.
  *(Amendé à la validation P1 de l'ex-86-5a : la fiche posait un `409 method_not_served` provisoire, que 86-5b ne
  prévoyait pas de lever — sa D-1 (a) attend l'export « servi du même coup, sans geste » — et que la conception ne pose
  pas.)* Alternatives : la garde provisoire (refus hors conception, à lever par une autre story) ; servir le CSV dès
  ici (scinderait l'export entre deux stories). Réversible.
- **C-5a-12** — Instantané : champs additifs à `#[serde(default)]`, format `1` gardé (patron 84-5).
- **C-5a-13** (commun avec 86-5a2) — `rate_category = NULL` sur les lignes d'instantané d'un code d'activité :
  `VAT_RATE_FROZEN` ne gèle pas un taux légal qui ne fait aucun chiffre TDFN (acquisitions TDFN gelées comme avant).
  Posé ici (AC-19), son effet sur le gel est testé par 86-5a2 (AC-5). Alternative : sur-gel accepté (contraire à
  « refuser seulement l'impossible »). *(Annoté le 2026-12-17, décision du décideur TVA sur les périodes déposées : le
  refus `VAT_RATE_FROZEN` de 84-2 reste tel quel ; ce choix ne l'élargit pas — il ne lui soumet pas de données
  neuves — et n'en tire aucune garantie ; le refus deviendra un avertissement à l'epic de suite.)*
- **C-5a-16** — `suppliesPerActivity` du formulaire est `Option` (absent en effective : JSON effectif inchangé).
- **C-5a-17** — `chiffres_de_la_methode` est la seule correspondance « méthode → chiffres » ; ordre TDFN = ordre
  relatif de `CHIFFRES_DU_FORMULAIRE`.
- **C-5a-18** — Tests qui attendaient `method_not_served` pour la TDFN : convertis en service ; cas `flat_rate`
  gardés (le taux forfaitaire reste non servi, ex-86-6, epic de suite) ; l'étape (7) de `vat-form.spec.ts` passe à une
  année en **contre-prestations reçues** (motif `consideration_not_served`, durable jusqu'à l'Epic 87) au lieu d'une
  année TDFN.
- **C-5a-19** — Frontend : trois entrées de données dans `VAT_FORM_WARNING_LABELS` pour la garde G33 (f), rien
  d'affiché ; état intermédiaire de l'écran accepté (l'epic entre dans `main` entier).
- **C-5a-20** — `variante_simple` écrite complète ici (le bras `FlatRate` est une correspondance pure) ; le service
  reste gardé par le motif.
- **C-5a-21** — Une activité figure dans `suppliesPerActivity` dès qu'une ligne y contribue, base nette nulle
  comprise (affichage, avertissement du taux net changé après un dépôt, 86-5a2 AC-8) ; tri par numéro à l'octet. Elle passe aussi au XML (`turnover` 0), que TVA-0005 et le
  XSD admettent (test AC-22).
- **C-5a-22** — Le taux net d'une ligne se lit pour l'année de sa date (égale à l'année du réglage pour toute période
  servie).
- **C-5a-23** — Rien d'autre ne change en méthode effective que l'avertissement des lignes de code d'activité ; test
  JSON à l'octet.
- **C-5a-24** (commun avec 86-5a2) — Montages TDFN réutilisables par l'epic de suite des taux forfaitaires (ex-86-6)
  et par l'epic « Comptabiliser et payer » (ex-86-7) : `crates/kesh-api/tests/common/tdfn.rs` (année TDFN, activités,
  taux nets, ventes d'activité — ici ; décompte déposé — 86-5a2), déclaré dans `tests/common/mod.rs`.
- **C-5a-25** (validation P1 de l'ex-86-5a ; amendé à la validation P1 de 86-5a1) — La `valeur` au registre
  `CONSTANTES_A_CONFIRMER` d'une constante tableau est la forme du patron de 86-1a (AC-6 de 86-1a) : ses éléments
  joints par `", "` (un tableau n'a pas de `to_string()`). *La fiche écrivait `format!("{:?}")` (crochets compris),
  forme que 86-1a n'admet pas depuis la reprise de 86-6 P1 : une seule forme pour toutes les constantes tableau.*
  Alternative : ne pas inscrire la liste au registre (contraire à C-0-6). Réversible.
- **C-5a-26** (validation P1 ; commun avec 86-5a2) — Formes alignées sur ce que 86-5b attend quand c'est sans coût :
  `box` sur les lignes par activité du formulaire, de l'instantané (ici), du delta et de la concordance annuelle
  (86-5a2) ; `label` sur le delta ; `rate`, `ownRate`, `tax` à `null` quand le taux manque (AC-6) ; écarts du
  brouillon périmé sous `list: "suppliesPerActivity"` (86-5a2 AC-7). Non repris : le numéro et le libellé de
  l'activité recopiés sur chaque avertissement (l'écran les lit par `activityId` dans `suppliesPerActivity`, où
  l'activité figure toujours), les noms `year`/`rateMethod` (le formulaire garde `date`, `expected`, `found` de
  83-1a) ; `suppliesPerActivity` et `activityId` omis plutôt que `null`/vides en effective (JSON effectif identique à
  l'octet, AC-9). Réversible avant développement.
- **C-5a-27** (validation P2 ; commun avec 86-5a2) — Dans l'instantané (AC-18 ici), le delta (86-5a2 AC-3) et la
  concordance annuelle (86-5a2 AC-1), `rate`, `ownRate` et `tax` d'une activité sont **facultatifs** (`null` quand
  aucun taux net de l'année n'est de la méthode), comme au formulaire (AC-6) : l'instantané se tire aussi du grand
  livre par la concordance annuelle, qui ne filtre aucun avertissement bloquant ; un taux obligatoire y aurait rendu
  un `500` sur une lecture. Le dépôt, lui, ne passe jamais l'instantané sans taux (XML d'essai refusé). Alternative :
  refuser la concordance annuelle d'une année dont une activité n'a pas de taux (refus que ni la conception ni
  l'Epic 84 ne posent). Réversible avant développement. *(Précisé à la validation P3 de 86-5a1, comme 86-5a2 l'a
  fait à sa P2 : dans le delta et la réponse de la concordance annuelle (86-5a2 AC-1, AC-3), les champs facultatifs
  sont `rate` et les trois impôts — `previousTax`, `currentTax`, `deltaTax` ; `filedTax`, `ledgerTax`, `deltaTax` —,
  ni `ownRate` ni `tax` ; `rate`, `ownRate` et `tax` valent pour l'instantané, AC-18.)*

- **Q-5a-1** — **Le 415 en TDFN** : la ligne de correction (rôle `base`, seul possible) porte-t-elle le montant de la
  correction ou une base à multiplier par le taux légal ? **Établi par la recherche du 17.12** (formulaire TDFN en
  ligne de l'AFC, S1 ; eCH-0217 v2.0.0, S3 § 5.3.6, tableaux 9 et 25 ; XSD, S4) : le 415 est un **montant d'impôt**
  (colonne « Impôt CHF »), non une base ; saisi avec un « − » dans le bloc « Crédit d'impôt » (total 479), il
  **augmente** le montant à payer (500 = 399 − 479) ; au XML, `inputTaxCorrections` positif, ajouté au montant dû. La
  réponse provisoire tient : la ligne porte le montant de la correction, `débit − crédit` (C-5a-4), compté au 479 par
  `inputTax = −415` (point 4). **Libellé** : celui du **formulaire** (S1, art. 38) — « Corrections en cas de prise en
  charge dans le cadre de la procédure de déclaration (art. 38) » —, non celui d'eCH-0217 (« corrections concernant des
  biens immobiliers, art. 82 al. 2 et 93 OTVA », article abrogé au 1.1.2025) ; même champ XML quelle que soit la
  cause. Certitude : établi sur le numéro, la nature et l'effet ; le signe saisi au portail (positif ou négatif dans le
  champ) n'est pas précisé (probable : positif). `docs/api-external.md` le dit (AC-28), le manuel aussi (86-5a2 AC-15),
  l'écran et le PDF portent le libellé (86-5b).
- **Q-5a-2** — **La liste des chiffres TDFN depuis 2025 et le numéro des chiffres par activité** (§ 11.5). **Établi
  par la recherche du 17.12** (S1, trois pages ; S1-de ; S5 pour les formes supprimées) : 200, 205, 220, 221, 225, 230,
  235, 280, 289, 299, 323, 379, 383, 399, 415, 479, 500, 510, 900, 910. Une **seule** ligne 323 (somme brute des
  activités, impôt, taux moyen) ; le détail par activité vit dans l'écran « Calcul » du portail — interne chez Kesh
  (`suppliesPerActivity`, `box = 323`). `CHIFFRE_PAR_ACTIVITE = 322` était **faux** : 323 (AC-1, C-5a-2). Ni 332/333
  (deuxième taux du formulaire papier, ≤ 2024), ni 470/471 (imputations supprimées au 1.1.2025, S5). Partage dans Kesh
  (point 2) : `figures` = `CHIFFRES_FORMULAIRE_SIMPLE` (quinze, 205 compris), 323 et 383 par leurs listes, 379, 399
  et 479 calculés. **Non établi** : le numéro des lignes « anciens taux (jusqu'au 31.12.2023) », repliées au spécimen
  (322 et 382 probables) — limite écrite (notes de version), aucune constante.
- **Q-5a-3** — **Diminutions au 235** (Q-0-2) : *réponse retenue* : oui (`DIMINUTIONS_SIMPLE_AU_235 = true`), le
  chiffre de l'activité net des diminutions ; TVA-0005 tient dans les deux cas.
- **Q-5a-4** — **Acquisitions en TDFN** : impôt au taux légal à la date, base nette, sans déduction (la TDFN ne déduit
  aucun impôt préalable, art. 37 LTVA). **Décision du décideur TVA du 2026-12-17** (registre, entrée « Décision du
  décideur TVA sur Q-5a-4 », `566f7b0f7` ; = Q-4-5 de 86-4a ; art. 45 et 37 LTVA, Info TVA 12), **confirmée par la
  recherche du 17.12** : taux légaux, non les taux nets, montant net, aucun terme négatif (S3 § 5.3.6 et tableau 25 ;
  S1 « Impôt sur les acquisitions (net, excl. TVA) » ; OTVA art. 91 d'après le synoptique non officiel S6). Définitive,
  plus « à confirmer » ; aucune constante n'en dépend (le chiffre 38x est celui de la date, `vat_chiffres.rs`) ;
  `docs/api-external.md` le dit (AC-28). `droit-tva.md` § 11 est à compléter (demande de 86-4a, Q-4-5).
- **Q-5a-5** — **Une vente imposable sans activité en TDFN** (code `OPTION`, chiffre 205, valide pour les trois
  méthodes au jeu suisse) : la méthode simple n'a pas d'`opted` ; *réponse retenue* : ligne non comptée, avertissement
  bloquant — une vente imposable en TDFN porte un code d'activité (cohérent avec Q-3-1).
- **Q-5a-6** — **Une année TDFN avant 2025** : *réponse retenue* : formulaire calculé, fichier refusé (la norme ne sert
  `simpleTaxRateMethod` qu'à partir de 2025 ; `netTaxRateMethod` hors conception) ; dit au manuel (86-5a2 AC-15).
- **Q-5a-7** (validation P1) — **Les avertissements des parts et de la caducité** (`VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`,
  `VAT_NET_RATE_LAPSED`, 86-3) **au formulaire** ? 86-5b (D-1 (d)) les attendait dans
  `CodeAvertissementFormulaire::ALL`. *Réponse retenue* : non — ils portent sur l'**année** (part du chiffre d'affaires
  annuel, trois années de suite), le formulaire sur une **période** ; ils ne bloquent rien ; leur seule source est la
  route `GET /vat-activities/shares?year=` (86-3), et l'écran du formulaire de 86-5b les lit par cette route (C-0-19 ;
  le tableau de l'epic place leur **affichage** à 86-5b, non leur calcul au formulaire). Les ajouter recalculerait les
  parts annuelles à chaque formulaire. `VAT_NET_RATE_MISSING` reste au formulaire, bloquant (C-0-19).
- **Q-5a-8** (validation P1) — **Une correction TDFN quand l'année change de méthode.** En TDFN, la ligne de base d'une
  correction porte le montant compté au 415 (Q-5a-1) ; en méthode effective, la même ligne est « sans contribution
  admise » (`SANS_CONTRIBUTION_ADMISE`, `vat_form.rs:726`), le 415 venant de la ligne de TVA. Le réglage d'une année
  sans décompte déposé peut changer de méthode (seul `VAT_YEAR_FILED` l'interdit, `vat_settings.rs:344`) : une
  correction saisie en TDFN ne se compte alors plus, **sans avertissement**, dans l'année repassée en effective ; à
  l'inverse, une correction saisie en effective porte une ligne de TVA, bloquante en TDFN (point 3), qui la signale.
  *Réponse retenue* : limite écrite (manuel, 86-5a2 AC-15 ; notes de version ci-dessous) ; aucun avertissement neuf en
  effective (C-5a-23) ; ex-86-8 (Epic 87), qui traitera le changement de méthode, est invitée à lister ces lignes au
  dialogue des transitions (signalé à l'orchestrateur). *(Annoté le 2026-12-17, recherche sur le formulaire : le sens
  du 415 en TDFN est établi — montant d'impôt, augmente le montant à payer, Q-5a-1 —, et son libellé au formulaire vise
  la reprise dans la procédure de déclaration (art. 38) ; les codes de correction du jeu suisse visent la double
  affectation et la part privée (art. 30, 31 LTVA, `codes-tva-final.md`) ; le formulaire TDFN n'a pas d'autre chiffre de
  correction (aucun trouvé dans les sources lues) et le champ XML est le même quelle que soit la cause : Kesh compte
  toute correction TDFN au 415. Limite écrite au manuel, 86-5a2 AC-15.)*

- **Q-5a-9** (reprise de l'Epic 85) — **L'avertissement `VAT_FORM_PURCHASE_CODE_ON_REVENUE` (85-8a1) en TDFN** :
  *réponse retenue* (comme la conception : « signaler, jamais bloquer ») — il se pose comme en méthode effective, non
  bloquant, par le même contrôle commun ; son texte reste juste (un achat n'est compté à aucun chiffre, une acquisition
  à la base du 38x). Alternative : le taire en TDFN (perdrait le signal d'une vente mal codée, qui manque alors au 200
  et au chiffre d'activité). Réversible.
- **Q-5a-10** (recherche du 17.12) — **La forme d'un `activityID`.** Le XSD (S4) admet un jeton de **cinq caractères**
  exactement (le code d'activité des « Modalités de décompte » du portail) ; `ActivityId::parse` (`kesh-vat`,
  `model.rs:252-267`) et la colonne `activity_number` de 86-1a n'admettent que **cinq chiffres** ou `T` et quatre
  chiffres. *Réponse retenue* : garder la forme plus étroite — la recherche n'établit pas que le portail attribue des
  codes non numériques, et la spécification (S3 § 5.3.11, tableau 15) ne montre que des chiffres et des `T…` ; un code
  à lettres serait refusé à l'écriture par 86-1a (`400`), jamais au XML. Signalé, rien à changer au code ;
  réversible (une fonction et un contrôle de 86-1a).
- **C-5a-28** (recherche du 17.12) — **Partage des chiffres du formulaire TDFN** dans Kesh, comme en méthode
  effective : `figures` porte les chiffres fixes (`CHIFFRES_FORMULAIRE_SIMPLE`, quinze, 205 compris) ; la ligne 323
  vit dans `suppliesPerActivity` (une ligne par activité, `box = 323`) et 383 dans `acquisitions` ; 379, 399 et 479 se
  calculent (299, `taxDue`, `inputTax`). Alternatives : mettre les vingt chiffres dans `figures` (doublerait les lignes
  par activité et par taux, et mêlerait base et impôt pour 323 et 383) ; une ligne 323 agrégée en plus des lignes par
  activité (redondante, le total se lit des lignes). Réversible avant développement.
- **C-5a-29** (validation P8) — **Un 415 négatif en TDFN** : le contrôle `CorrectionNegative` de l'assemblage
  (`vat_form.rs:1105-1122`) lit `fixes[415]` sans regarder la méthode ; il s'applique donc aussi en TDFN, où un 415
  négatif (un crédit : la recherche du 17.12 ne voit pas d'autre origine à un solde 510, Q-5a-1) est inhabituel sans
  être refusé. *Retenu* : l'avertissement reste commun, non bloquant (« signaler, jamais bloquer »), et son titre
  perd « de l'impôt préalable » dans les quatre locales (AC-29), faux en TDFN où aucun impôt préalable n'existe.
  Alternatives : le taire en TDFN (un crédit saisi par erreur ne se verrait plus) ; un second titre propre à la TDFN
  (un code d'avertissement de plus, sans gain). Réversible. Le **message détaillé** de l'avertissement nomme le chiffre
  par `formBoxLabel` (`VatFormWarningDetail.svelte:34-40`, clé `vat-form-corrections-negative-detail`, libellé
  `vat-codes-box-415` « Corrections de l'impôt préalable », fr-CH `:5306`) : en TDFN, il doit prendre le libellé du
  formulaire TDFN (`vatFormBoxLabelFor(box, method)`, `vat-form-box-415-simple`) — écran, donc **86-5b** (D-4) ; ce
  serveur n'en change rien (le titre seul est ici).

## Notes de version (à assembler à la release)

- **Ajouté** — Le formulaire de décompte de la TVA, sa concordance et son fichier XML pour une année décomptée selon
  la **méthode des taux de la dette fiscale nette** (TDFN), dès 2025, selon les chiffres du formulaire en ligne de
  l'AFC : chiffre 200 TVA comprise, chiffre 323 détaillé par activité au taux net de l'année, impôt sur les
  acquisitions (383), total 399, corrections 415 (procédure de déclaration, art. 38) et total 479, 500/510.
  (Les dépôts : 86-5a2.)
- ⚠️ **Changé (contrat de l'API)** — `GET /vat-periods/{year}/{period}/form`, `…/concordance` et `…/xml` servent une
  année en TDFN (`200` au lieu de `409 VAT_FORM_UNAVAILABLE`, `method_not_served`) ; la réponse du formulaire porte
  `suppliesPerActivity`, des contributions `activityId` et `outsideVatAccounts` ; la concordance porte `method` et
  `computedTotals` ; trois avertissements neufs (`VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, `VAT_NET_RATE_MISSING`,
  `VAT_NET_RATE_METHOD_MISMATCH`) ; en TDFN, `totals.taxDue` est le chiffre 399 (activités et acquisitions) et
  `totals.inputTax` le chiffre 479 (= −415). L'export `…/form/export` sert aussi une année TDFN (sa mise en page TDFN est
  celle de 86-5b, même release : à fusionner avec sa note à l'assemblage). `method_not_served` ne vaut plus que pour
  le taux forfaitaire.
- **Changé** — En méthode effective, une ligne d'un code d'activité n'est plus comptée comme une vente au taux légal :
  elle porte un avertissement bloquant. Le titre de l'avertissement d'un chiffre de correction négatif ne parle plus
  d'« impôt préalable » (il vaut aussi pour le 415 en TDFN).
- **Limites** — Le numéro des lignes « anciens taux (jusqu'au 31.12.2023) » du formulaire TDFN n'est pas établi
  (322 et 382 probables) : Kesh compte les prestations aux codes techniques `T0011` à `T0020` avec les autres
  activités au chiffre 323, et l'impôt sur les acquisitions au chiffre de sa date (`vat_chiffres`) ; le fichier XML
  n'en dépend pas (il porte l'activité et le taux) ; le 205 reste à zéro en TDFN (une vente imposable sans activité
  n'est pas servie) ; une année TDFN antérieure à 2025 n'a pas de fichier XML ; une correction saisie en TDFN ne se compte plus si l'année repasse en
  méthode effective (Q-5a-8) ; toute correction saisie en TDFN se compte au chiffre 415, dont le libellé au formulaire
  vise la reprise dans la procédure de déclaration (art. 38) — le formulaire n'a pas d'autre chiffre de correction
  (Q-5a-1, Q-5a-8) ; l'impôt sur les acquisitions en TDFN se calcule au taux légal à la date, sans déduction (décision
  du décideur TVA, Q-5a-4). Le taux forfaitaire n'est pas servi. *(Pour l'assemblage : la mise en page effective du PDF et du CSV d'une période
  TDFN est un état intermédiaire de la branche, que 86-5b remplace dans la même release — à ne pas écrire comme
  limite.)*

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 86 (modèle A), 2026-12-22/23, mode non interactif.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-86/e865a1/` : `core-t1b.log`, `mut-M*.log`,
`mut2-M*.log`, `t1-complet.log`, `t1-reprise.log`, `t2-cible.log`, `t2-xsd.log`, `final.log`, `final/front-*.log`,
`e2e-final/`. Scripts de mutation : `epic-86/86-5a1/mutations_t1.py`, `mutations_t2.py`, résultats `*.out`.

### Completion Notes List

**Deux temps, deux commits** (dérogation C-0-15/C-0-18) : temps 1 `48bcf9784` (calcul pur, concordance,
instantané, constructions mécaniques, conversions AC-26, étape (7) de `vat-form.spec.ts`), temps 2 `25aa342f1`
(lecture `kesh-db`, XML, e2e, documents). Chaque temps attend sa revue de code complète.

**Gates réellement exécutés** :
- temps 1 — `cargo fmt --check` vert ; clippy workspace `-D warnings` vert (`clippy-t1c`) ; nextest **complète**
  `t1-complet` : 10061 exécutés, 10058 passés, **3 rouges** (garde G33 de `textes_coherents` — une ligne de
  commentaire dans la table de `vat-form-labels.ts` ; `les_libelles_des_quatre_locales_tiennent_en_cp1252` — compte
  des bloquants passé de 4 à 6 ; `lexique_sondes` — le module `tests_simple` neuf hors de la liste close), corrigés
  dans le temps 1, puis nextest ciblée `t1-reprise` (`textes_coherents`, `lexique_sondes`, lib `kesh-api`) : 1136/1136 ;
  gate frontend `t1` : check, lint-i18n-ownership, build verts, test:unit 1 rouge (`i18n-keys.test.ts`,
  cardinalité du préfixe `vat-form-warning-`, 10 → 13), corrigé, Vitest ciblé 174/174.
- temps 2 — clippy workspace vert (`clippy-t2`) ; nextest ciblée `t2-cible` 1281/1281 ; XSD (AC-22 a) au gate local
  `t2-xsd`, `KESH_ECH0217_DIR` = copie locale des XSD eCH-0217 2.0.0 hors dépôt, `--run-ignored only` : 3/3 (dont le
  fichier TDFN et sa sonde négative).
- **dernier commit de code `25aa342f1`** : `cargo fmt --check` vert ; nextest **complète** `final` (la story touche
  des dépôts `kesh-db`) : **10074 exécutés, 10074 passés**, 39 ignorés ; gate frontend `final` : check,
  lint-i18n-ownership, test:unit **10956/10956** (617 fichiers), build verts ; E2E partiel `vat-form.spec.ts`
  (étape (7) convertie, port 3862, `fr_CH`) : **1/1 passé** (`e2e-final`). Aucune capture (aucun contrôle visible
  modifié, § Captures). `scripts/gate-ci.sh` et E2E complet : fin d'epic.

- remédiation de la revue P1, commit `74c2a89a4` : `cargo fmt --check` vert (`fmt-p1c`) ; clippy workspace vert
  (`clippy-p1`) ; nextest **complète** `p1` : **10075/10075**, 39 ignorés ; XSD `p1-xsd` : 3/3.

**Tests d'abord, vus rouges** : les tests de chaque AC ont été écrits avant le code de leur temps ; leur rougeur est
établie par les mutations (T11), chacune appliquée au code puis rétablie, nextest ciblée (`kesh-core`, lib
`kesh-api`, `vat_form_tdfn_e2e`) :

| # | Rougit |
|---|---|
| M1 taux légal au lieu du taux net | `exemple_chiffre_complet` (+7) |
| M2 diminution au 200 malgré le drapeau | `exemple_chiffre_complet` |
| M3 `NetRateMissing` non bloquant | `codes_d_avertissement_dans_les_deux_sens_et_bloquants`, `activite_sans_taux_net_avertie_et_sans_impot`, `taux_net_d_une_autre_methode_averti_deux_fois` |
| M4 motif gardé pour la TDFN | `la_tdfn_est_servie_le_taux_forfaitaire_ne_l_est_pas`, `une_annee_tdfn_d_avant_2025_se_calcule` |
| M5 concordance par `effet_sur_les_totaux` | `periode_tdfn_sans_ligne_de_tva_equilibree`, `ecarts_d_une_periode_tdfn` |
| M6 XML effectif pour la TDFN | `un_formulaire_tdfn_donne_la_methode_simple` (+5, dont deux e2e) |
| M9 acquisitions non comptées | `acquisition_base_seule_au_taux_legal`, `exemple_chiffre_complet` (+4) |
| M10 code d'activité compté en effective | `code_d_activite_non_servi_en_methode_effective` |
| M11 signe du 415 inversé | `exemple_chiffre_complet`, `periode_tdfn_sans_ligne_de_tva_equilibree` (+4) |
| M12 `rate_category` gardé | `lignes_d_instantane_d_une_vente_d_activite_et_du_415` |
| M13 effet sur les comptes = effet sur les totaux | `periode_tdfn_sans_ligne_de_tva_equilibree`, `ecarts_d_une_periode_tdfn` |
| M14 contribution d'activité routée vers `ventes` | `totaux_et_tva_0005_en_tdfn`, `exemple_chiffre_complet` (+8) |
| M16 totaux TDFN lus du cumul de la boucle | `exemple_chiffre_complet`, `totaux_et_tva_0005_en_tdfn` (+5) |
| M17 taux obligatoire à la relecture de l'instantané | `instantane_tdfn_aller_retour_sans_perte` |
| M18 ligne sans taux écrite à 0 | `une_activite_sans_taux_est_un_invariant_rompu` |
| M19 `avertissements_taux_net` muette | `taux_net_d_une_autre_methode_averti_deux_fois` (et le test de 86-1a) |
| M20 415 compté au 399 | `exemple_chiffre_complet`, `periode_tdfn_sans_ligne_de_tva_equilibree` (+2) |
| M21 la conversion simple écrit `opted` | **mutation équivalente** : `SimpleTaxRateMethod` (crate) n'a pas de champ `opted` ; la version jouée (lire le 205 dans la table) ne change rien au fichier. Gardes : `la_table_des_chiffres_couvre_la_methode_simple` et l'absence d'`opted` dans le XML (`un_formulaire_tdfn_donne_la_methode_simple`, `le_fichier_xml_d_un_semestre_tdfn`). |

**Exemple chiffré recalculé à la main** : 200 = 10 000 + 2 500 + 1 000 = 13 500 ; 235 = 500 ; 220 = 1 000 ; 289 =
1 500 ; 299 = 12 000 = 9 500 + 2 500 ; 9 500 × 6,2 % = 589 ; 2 500 × 0,6 % = 15 ; 2 000 × 8,1 % = 162 ; 399 = 766 ;
415 = 120 ; 479 = −120 ; 500 = 886 ; 910 = 300 ; 205 = 0. Test `exemple_chiffre_complet`, vert.

**Écarts à la fiche** (chacun motivé) :
1. **AC-29 au temps 1** : les titres i18n et les trois entrées de `VAT_FORM_WARNING_LABELS` sont posés au temps 1,
   non au temps 2 — la garde G33 et `i18n-keys.test.ts` rougissent dès que `ALL` passe à treize (constaté).
2. **`TauxNetDuFormulaire`** au lieu de `TauxNetLu` (AC-8) : `vat_lines::TauxNetLu` existe déjà (86-3, sans le taux) ;
   deux types de même nom dans la crate (C-5a1-1).
3. **AC-16, aucun écart base × taux en TDFN** : la comparaison de la saisie (`avertissements_du_groupe`) compare une
   ligne de TVA même en TDFN ; la fiche supposait le contraire (`vat_lines.rs:630-636`). `ecarts_base_fois_taux`
   rend vide en méthode simple (C-5a1-4) : une ligne de TVA y est déjà un écart `CODED_LINE_NOT_COUNTED`.
4. **AC-20, invariant** : `vers_vat_return` rend `Result<VatReturn, EchecDeConversion>` (`Refus(Vec<ConstatKesh>)`
   ou `Invariant(String)`), `produire_xml` traduit l'invariant en `AppError::Internal` après `tracing::error!`
   (C-5a1-5) — le type d'erreur élargi plutôt qu'un contrôle préalable seul, pour que la fonction publique ne
   suppose aucun ordre.
5. **AC-25** : les taux nets se lisent pour **chaque année** de la période calendaire (une seule pour une période ;
   deux pour une période à cheval, qu'aucun appelant ne produit aujourd'hui), non pour la seule année du réglage
   (C-5a1-6). *(Revue d'intégration de `7dfd43420`, MEDIUM-1 : aucun appelant ne produit aujourd'hui une période à cheval sur deux
   années civiles — la concordance annuelle est l'année civile, `concordance_annuelle.rs:152`, `vat_annual.rs:100-106` ;
   angle mort assumé, le code est plus général que ses appelants.)*
6. **Tests e2e TDFN réunis dans un fichier neuf** `vat_form_tdfn_e2e.rs` (formulaire, avant 2025, XML, taux
   manquant, concordance, export) au lieu de quatre fichiers (`vat_form_e2e`, `vat_concordance_e2e`, `vat_xml_e2e`,
   `vat_form_export_e2e`) : un seul montage TDFN (C-5a1-7). Les conversions de l'AC-26 sont, elles, dans leurs
   fichiers.
7. **AC-9, JSON à l'octet** : le JSON de référence (`vat_form_simple_tests_effectif.json`) a été capturé sur le code de
   la story, non sur celui d'avant ; il ne porte aucun champ neuf (vérifié, et un second test le vérifie sur 300
   tirages du générateur effectif) : il fige désormais la forme (C-5a1-3).
8. **`docs/api-external.md` § des dépôts** (« dont `method_not_served` pour une année en taux de la dette fiscale
   nette ») : phrase devenue fausse au motif levé, corrigée ici (la description des dépôts TDFN reste à 86-5a2).
9. Le manuel ne dit pas les totaux calculés de la concordance TDFN (l'écran les montrera à 86-5b).

**Choix autonomes** (à reporter au registre par l'orchestrateur) :
- **C-5a1-1** — nom `TauxNetDuFormulaire` (écart 2). Réversible.
- **C-5a1-2** — la table des activités est clée `(numéro, identifiant, taux)` : une activité dont les lignes de la
  période datent de deux années de taux différents donne une ligne par taux, plutôt qu'un taux faux. Réversible.
  *(Revue d'intégration de `7dfd43420`, MEDIUM-1 : aucun appelant ne produit aujourd'hui une période à cheval sur deux
  années civiles — la concordance annuelle est l'année civile, `concordance_annuelle.rs:152`, `vat_annual.rs:100-106` ;
  angle mort assumé, le code est plus général que ses appelants.)*
- **C-5a1-3** — JSON de référence capturé sur le code de la story (écart 7).
- **C-5a1-4** — aucun écart base × taux en méthode simple (écart 3). Alternative : garder la comparaison (bruit,
  la ligne étant déjà un écart). Réversible.
- **C-5a1-5** — `EchecDeConversion` (écart 4). Réversible.
- **C-5a1-6** — taux nets lus par année de la période (écart 5) ; *précisé à la revue P1 (T2-L2)* : `activites_et_taux_nets(conn, company_id, annees: RangeInclusive<i32>)` lit les activités **une fois** et les taux nets par année de la plage (une requête par année), au lieu d'un appel par année qui relisait les activités. Aujourd'hui la plage n'a qu'une année (angle mort assumé de C-5a1-2).
- **C-5a1-7** — un fichier e2e TDFN (écart 6) ; montages réutilisables `tests/common/tdfn.rs` (C-5a-24).
- **C-5a1-8** — `calculer_formulaire_avec(e, diminutions_au_235)` publique (propriété AC-7 sur les deux valeurs du
  drapeau ; réemployable par 86-5a2).
- **C-5a1-9** — un code d'activité qui porte un chiffre fixe (contraire à la règle de 86-1a) : `BOX_UNRESOLVED`
  (invariant), non `LINE_NOT_SERVED_BY_METHOD`.
- **C-5a1-10** — l'ordre des avertissements de taux net d'une ligne au taux d'une autre méthode : `MISMATCH` puis
  `MISSING`.

**Questions produit** : aucune neuve.

**Période à cheval sur deux années — angle mort assumé** (revue d'intégration de `7dfd43420`, MEDIUM-1 ; remplace le
renvoi à 86-5a2 de la passe ciblée P2, L1, qui demandait un e2e impossible) : aucun appelant ne produit une période à
cheval (concordance annuelle = année civile, `concordance_annuelle.rs:152`, `vat_annual.rs:100-106` ; formulaire = période
de l'année), si bien que la mutation `periode.du.year()..=periode.du.year()` de la plage (`formulaire_tva.rs:168`) est
équivalente. Le câblage reste couvert par le test du dépôt sur deux années (`vat_form_repository.rs`) et par la fixture
pure `entree_tdfn_a_cheval_sur_deux_annees` ; à reprendre le jour où une période fiscale à cheval existera (art. 34
al. 3 LTVA). Inscrit aux reprises croisées.

**État intermédiaire relevé** (86-5a2) : `vat_annual.rs` (instantané de la somme annuelle) recopie par `..modele`
les `supplies_per_activity` de l'instantané **recalculé de l'année** (`concordance_annuelle.rs:861`), ce qui masque
tout écart d'activité ; le delta et la concordance annuelle ignorent encore les
activités (§ Pièges, « État intermédiaire des dépôts »).

### File List

Modifiés : `crates/kesh-vat/src/droit.rs` ; `crates/kesh-core/src/accounting/{vat_form.rs, vat_form_generateur.rs,
vat_form_tests.rs, vat_concordance.rs, vat_concordance_tests.rs, vat_returns.rs, vat_returns_tests.rs, vat_annual.rs,
vat_annual_tests.rs, vat_payment_tests.rs, vat_settlement.rs, vat_settlement_tests.rs}` ;
`crates/kesh-db/src/repositories/{vat_form.rs, vat_lines.rs}` ; `crates/kesh-db/tests/{lexique_sondes.rs,
vat_form_repository.rs, vat_liabilities_repository.rs, vat_return_freezes.rs, vat_return_settlement.rs,
vat_returns_payment.rs, vat_returns_repository.rs}` ; `crates/kesh-api/src/routes/vat_periods.rs` ;
`crates/kesh-api/src/services/{formulaire_tva.rs, vat_xml.rs, vat_xml_tests.rs, depots_tva_tests.rs}` ;
`crates/kesh-api/tests/{common/mod.rs, diminutions_codees_e2e.rs, documents_tdfn_e2e.rs, invoice_vat_codes_e2e.rs,
supplier_invoice_vat_codes_e2e.rs, vat_annual_e2e.rs, vat_concordance_e2e.rs, vat_form_e2e.rs,
vat_return_freezes_e2e.rs, vat_returns_e2e.rs, vat_settings_e2e.rs, vat_xml_xsd.rs}` ;
`crates/kesh-report/src/vat_form_fixture.rs` ; `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ;
`frontend/src/lib/features/vat-form/{vat-form-labels.ts, vat-form-labels.test.ts, VatFormWarnings.test.ts}` ;
`frontend/src/lib/shared/i18n-keys.test.ts` ; `frontend/tests/e2e/vat-form.spec.ts` ; `docs/api-external.md` ;
`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` ; cette fiche.
Neufs : `crates/kesh-core/src/accounting/vat_form_simple_tests.rs`,
`crates/kesh-core/src/accounting/vat_form_simple_tests_effectif.json`, `crates/kesh-api/tests/common/tdfn.rs`,
`crates/kesh-api/tests/vat_form_tdfn_e2e.rs`.

## Change Log

- 2026-12-10 — **Découpage (C-0-18)**. Historique de l'ex-86-5a (`86-5a-formulaire-tdfn-serveur.md`, dont le Change
  Log fait foi) : fiche créée le 2026-12-10 (`bmad-create-story`, mode non interactif) ; **validation P1** (passe
  complète) : 0 CRITICAL, 0 HIGH, 9 MEDIUM, 11 LOW, tous de la fiche d'origine, remédiés ; **validation P2** (ciblée
  sur la P1) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW, dont un MEDIUM **recyclé** (instantané à taux obligatoire, né de
  la remédiation P1), remédiés — ce défaut recyclé a fait appliquer C-0-15, d'où l'arbitrage C-0-18. Cette fiche
  reçoit le calcul du formulaire, la concordance de période, le XML et l'instantané (ex-AC-A1, AC-B1 à AC-B12, AC-C1
  à AC-C4, AC-D1 partie pure, AC-D2, AC-E1 à AC-E4, AC-G1 à AC-G4, AC-G5, AC-G6 et AC-H1 en partie), **30 AC**
  renumérotés (table de correspondance en tête) ; choix et questions gardent leur numéro (C-5a-14 et C-5a-15 à
  86-5a2 ; C-5a-13, C-5a-24, C-5a-26, C-5a-27 communs) ; mutations M1 à M6, M9 à M14, M16, M17 (M12 et M17 communes).
  Promesses « en 86-6 » retirées : le taux forfaitaire reste `method_not_served` (ex-86-6, epic de suite). C-0-19
  appliqué (parts au seul `/shares`). Dérogation gardée : sept modules (C-0-15, C-0-18 : deux temps strictement
  séparés, chacun avec sa revue complète). Statut `drafted` ; prochaine étape : une passe de validation complète.
- 2026-12-10 — **Validation P1** (passe complète, première passe de la fiche née du découpage) : **0 CRITICAL, 0 HIGH,
  4 MEDIUM, 12 LOW**, tous remédiés. MEDIUM : (1) AC-20 ne disait rien d'une ligne de `supplies_per_activity` sans
  taux (`rate = None`) dans `vers_vat_return`, fonction publique — ligne omise ou écrite à 0 possible → invariant
  rompu, test et mutation M18 ; **recyclé** (le taux est devenu facultatif à la P1 de l'ex-86-5a, AC-E1 non suivi) ;
  (2) C-5a-25 et AC-1 rendaient la liste au registre par `format!("{:?}")`, contraire au patron de 86-1a (AC-6,
  éléments joints par `", "`) → alignés ; **né de la remédiation P1 de l'ex-86-5a**, devenu faux par l'évolution de
  86-1a ; (3) la coupe en deux temps laissait le temps 1 rouge (AC-2 y lève le motif, les conversions de l'AC-26 et
  l'étape (7) de `vat-form.spec.ts` étaient au temps 2) → conversions au temps 1, gates du temps 1 écrits (recopie
  dans un dépôt : nextest complète) ; **né du découpage** ; (4) DRY : le désaccord de méthode se jugeait dans
  `vat_form.rs` sans `vat_activities::avertissements_taux_net` de 86-1a (AC-10, que 86-3 réemploie, C-3-21) →
  réemploi imposé, mutation M19, D-1 complétée ; fiche d'origine. LOW : périmètre du grep de l'AC-8 (23 lignes, dix
  signatures et la définition ; total de 12 juste) ; ligne du fichier d'epic (86-5a1) ; `api-external.md:2376` à
  l'AC-28 ; docs de `TotauxDuFormulaire` (399/479) et de `FormulaireTva.figures` à récrire, Q-5b-5 citée ; C-0-21 au
  manuel (AC-30) ; Q-5a-4 marquée « à confirmer » (86-4a Q-4-5) ; `vat_activities::list_by_company` réemployé à
  l'AC-25 ; méthode d'un taux illisible = invariant de lecture ; différence voulue saisie/formulaire sur
  `VAT_NET_RATE_MISSING` écrite à l'AC-10 ; TVA-0005 `checks.rs:363-405` ; notes de version sans la limite
  intermédiaire du PDF/CSV (même release que 86-5b) ; signaux de découpage déclarés (sept modules ; deux défauts
  recyclés — C-0-18 : aucune sortie, deux temps stricts). Valeurs grepées dans la fiche après chaque patch
  (`{:?}`, `ligne 86-5a`, `372-405`, `15 lignes`, `M18`, `M19`, `avertissements_taux_net`, `list_by_company`,
  `2376`). Axes, lignes lues et reprises pour d'autres fiches : rapport de la passe (hors dépôt). Statut `drafted`
  (des MEDIUM ont été rendus) ; prochaine étape : une passe de plus (ciblée possible sur cette remédiation, qui ne
  touche que la fiche).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** : passe ciblée, une lentille (la remédiation de la P1) ; **0 CRITICAL,
  0 HIGH, 2 MEDIUM, 3 LOW**, tous remédiés. Les quatre remédiations de la P1 sont justes au code (AC-1 forme du registre
  et patron de 86-1a AC-6 ; AC-8 : 23 lignes, dix signatures et la définition, douze constructions relues une à une ;
  AC-10 : `avertissements_taux_net(method, Option<VatMethod>)` de 86-1a AC-10 ; AC-20 : `vers_vat_return` publique,
  appelée par `produire_xml` après le refus des formulaires bloqués, `vat_xml.rs:594`, `:1019-1025`) ; les lignes de
  `docs/api-external.md` (2376, 2397, 2458-2466, 2511, 2577, 3072) et du manuel (`:529`, `:561`, `:641`) sont celles
  que la fiche cite. MEDIUM : (1) AC-26 faisait de la conversion de `vat_returns_e2e.rs:552` un « service `200` » : le
  test pose `ecritures_t1` (ventes et achats codés au jeu effectif, lignes de TVA comprises) dans une année TDFN, que la
  TDFN ne compte pas ; le formulaire est servi avec `VAT_FORM_LINE_NOT_SERVED_BY_METHOD` bloquant et la création d'un
  brouillon est refusée `409 VAT_XML_FORM_NOT_FILEABLE` (`vat_xml.rs:1019-1023`) → attentes de chaque conversion écrites
  à l'AC-26 ; **recyclé** (la remédiation du MEDIUM 3 de la P1 posait « n'affirment que le service (`200`) ») ; (2) le
  temps 1 ne compilait pas : les constructions de `FormulaireTva`, `Contribution`, `InstantaneDecompte` hors de
  `kesh-core` (`kesh-report` : `vat_form_fixture.rs:39, :159`, `csv.rs:3314`, `pdf/vat_form/tests.rs` ; `kesh-api` :
  `vat_xml_tests.rs:52, :431`, `depots_tva_tests.rs:23`, `routes/vat_periods.rs:553`) étaient au T8 (temps 2) alors que
  la dérogation les veut au temps 1 → inventaire écrit à la dérogation, T8 renvoyé au temps 1 ; **né du découpage**, que
  la remédiation du MEDIUM 3 de la P1 n'avait traité qu'en partie (**recyclé** en ce sens). LOW : (1) AC-18 citait le
  refus du XML d'essai à `depots_tva.rs:1094-1100` → `xml_de_l_instantane(None, …)` à `:1111` (reprise croisée de
  86-5a2 P1) ; (2) Pièges : `vers_vat_return` écrit encore la méthode effective entre les deux temps (état
  intermédiaire, jamais publié) ; (3) formules « n'affirment que le service » (Pièges, dérogation) → « n'exercent ».
  Signal de découpage : les deux MEDIUM sont recyclés (même famille : la coupe en deux temps) ; C-0-18 : aucune sortie,
  deux temps stricts, déjà dits à la fiche. Valeurs grepées dans la fiche après chaque patch (`1094`, `vides ailleurs
  hors tests`, `n'affirm`, `affirment`, `method_not_served`, `T8`). Statut `drafted` (des MEDIUM ont été rendus) ;
  prochaine étape : une passe de plus (le patch ne touche que la fiche, mais une passe qui rend un MEDIUM appelle une
  passe de plus).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** : passe ciblée, une lentille (la remédiation de la P2) ; **0 CRITICAL,
  0 HIGH, 1 MEDIUM, 5 LOW**, tous remédiés. Justes au code : le refus du XML d'essai à `depots_tva.rs:1111`, le refus
  d'un formulaire bloqué avant la conversion (`vat_xml.rs:1019-1023`), l'état intermédiaire du XML entre les deux temps,
  les constructions de `kesh-report` et de `kesh-api` à poser au temps 1 (`vat_form_fixture.rs:39, :159`,
  `vat_xml_tests.rs:52, :431`, `depots_tva_tests.rs:23`, `routes/vat_periods.rs:553`). MEDIUM : (1) AC-26 attendait de
  `vat_returns_e2e.rs:552` un `409 VAT_XML_FORM_NOT_FILEABLE` à la création du brouillon ; le test se monte à
  `INSTANT` (`2025-04-15`) et la conversion passe l'année en semestrielle : le semestre 1 n'est pas fini, et
  `creer_brouillon_in_tx` refuse d'abord `409 VAT_RETURN_PERIOD_NOT_ENDED` (`depots_tva.rs:1227-1232`, avant le XML
  d'essai de `:1111`) → le test converti se monte par `monter_a(&pool, "2025-07-15T10:00:00Z")` ; **recyclé** (né de la
  remédiation du MEDIUM 1 de la P2). LOW : (1) AC-26 citait le « test voisin `:529` » (test du `422
  VAT_XML_REJECTED`) → `un_formulaire_non_deposable_refuse_la_creation`, `:454` ; (2) `vat_concordance_e2e.rs:771` :
  la boucle compare le corps de la concordance à celui du formulaire (`:778`) — le cas servi en sort et s'affirme à
  part ; (3) `vat_form_e2e.rs` : la table des refus est `:381` (non `:426`, la liste) ; (4) dérogation : `csv.rs:3314`
  et `pdf/vat_form/tests.rs` listés comme constructions alors que ce sont des signatures (`tests.rs:467`) sans
  construction littérale de `FormulaireTva` ; renvoi ajouté à l'inventaire d'AC-8 pour `EntreeFormulaire` et
  `CodeDuFormulaire` ; (5) reprise croisée (86-5a2 P2) : C-5a-27 précise que le delta et la concordance annuelle n'ont
  ni `ownRate` ni `tax`. Valeurs grepées dans la fiche après chaque patch (`:529`, `3314`, `INSTANT`,
  `VAT_RETURN_PERIOD_NOT_ENDED`, `:426`, `ownRate`) ; restent les entrées passées du Change Log et `:529` du manuel (autre fichier). Signal de
  découpage : un MEDIUM recyclé de plus (famille : conversions du temps 1) ; C-0-18 : déclaré, aucune sortie. Statut
  `drafted` (un MEDIUM a été rendu) ; prochaine étape : une passe de plus (ciblée possible, le patch ne touche que la
  fiche).
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** : passe ciblée, une lentille (la remédiation de la P3) ; **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 4 LOW**, tous remédiés. Justes au code : `monter_a` et `INSTANT` (`vat_returns_e2e.rs:40, :54-58`),
  le refus `409 VAT_RETURN_PERIOD_NOT_ENDED` avant le XML d'essai (`depots_tva.rs:1227-1232`, `:1111`), le refus d'un
  formulaire bloqué (`vat_xml.rs:1019-1023`), `un_formulaire_non_deposable_refuse_la_creation` à `:454`, la table des
  refus `vat_form_e2e.rs:381` et la liste `:422-426`, la boucle `vat_concordance_e2e.rs:766-783` (`:771`, `:778`),
  `csv.rs:3314` et `pdf/vat_form/tests.rs:467` (signatures), les reprises croisées visant 86-5a1 (toutes appliquées).
  LOW : (1) AC-26, `vat_concordance_e2e.rs:771` — le cas servi « s'affirme à part » sans dire où : la boucle se clôt sur
  « aucune trace attendue » (`:784-788`) et le formulaire comme la concordance servis écrivent une trace
  `report.generated` → placé après cette assertion ou en test à part ; (2) AC-26 citait encore `vat_form_e2e.rs:~384`
  (la table est `:381`) ; (3) `vat_returns_e2e.rs:1724` : `unavailableReason` est `null` (`Option` sans omission,
  `formulaire_tva.rs:220`), non absent ; (4) `vat_returns_e2e.rs:552` : « compare les avertissements bloquants du `POST`
  à ceux de `GET …/form` » — `details.warnings` du refus est agrégé par code (`vat_xml.rs:1096`), `warnings[]` du
  formulaire est par ligne : la référence devient `GET …/xml` (corps identique, comme `:454`) ; le décompte des traces se
  relève après la lecture du formulaire. Aucun MEDIUM : recyclage nul au-dessus de LOW. Valeurs grepées dans la fiche
  après chaque patch (`~384`, `ne porte plus de`, `:784`, `unavailableReason`, `avertissements bloquants`). Statut
  `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-17 — **Validation P5 pour 86-5a1, P4 pour 86-5a2, P9 pour 86-5b (reprise de l'Epic 85)** — ici la P5 de
  86-5a1 : passe de reprise, modèle A, contexte frais, contre le code de la branche après la fusion de l'Epic 85
  (`4e93e7a1a`, tête de l'Epic 85 `8a8c82df6`). **0 CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW**, tous remédiés. MEDIUM : (M1)
  l'Epic 85 a posé un dixième avertissement du formulaire, `PurchaseCodeOnRevenue` (85-8a1, non bloquant,
  `vat_form.rs:615`, `:619`, `:654-670`, contrôle commun `:1021-1032`) : l'AC-10 (« `ALL` passe à douze ») et la table du
  point 3 avec l'AC-4 (« et rien d'autre ») étaient faux → `ALL` à treize, l'avertissement commun ajouté à la table,
  AC-4 et AC-29 (dix entrées dans `VAT_FORM_WARNING_LABELS`, treize après), Q-5a-9 neuve ; (M2) le manuel a été récrit
  par la release : `:529` → `:532` (phrase neuve renvoyant à « Ce que Kesh ne fait pas encore »), paragraphe neuf `:560`
  qui dit la TDFN non produite, légende de figure `:558` « une année en TDFN : option grisée » — l'AC-30 ne les
  nommait pas → AC-30 récrite (`:532`, `:558`, `:560`, `:564`), l'image renvoyée à 86-5b AC-22. LOW : (1) lignes de code
  déplacées → section « Reprise de l'Epic 85 » (positions à `4e93e7a1a`, SANSIP, `reverse_charge`, `tolerance_tva`,
  `taux_du_pdf`) et positions des classes 1 et 2 ; (2) AC-8 : 15 constructions d'`EntreeFormulaire` (trois tests neufs de
  l'Epic 85) ; (3) migrations de l'Epic 85 nommées, 109 au relevé ; (4) AC-28 : lignes de `docs/api-external.md`
  (+308) ; (5) AC-26 : lignes des tests convertis (`vat_returns_e2e.rs:554`, `:1840`, `vat_concordance_e2e.rs:775-792`) ;
  (6) D-9 : ce que l'Epic 85 a posé et que la story garde ; (7) AC-30 : la forme `6,2~\%` au `.tex` se fonde sur
  C-9-12 (C-0-27), non plus sur C-0-21 et l'insécable. Valeurs grepées dans la fiche : `douze`, `neuf`, `:529`, `:561`,
  `:641`, `C-0-21`, `26 sites`, `1389`, `EntreeFormulaire` (ne restent que les entrées passées du Change Log et les
  lignes historiques annotées). Copies hors de ce lot : aucune (signalées au rapport pour 86-3). Statut `drafted`
  (une passe ciblée suivra).

- 2026-12-17 — **Validation P6 (passe ciblée, modèle B)** — lentille unique sur la remédiation `41aa184bf` (86-5a1
  seule). **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW**, remédiés. Relu au code : `vat_form.rs:615`, `:619` (`[_; 10]`),
  `:654-670` (`PurchaseCodeOnRevenue` non bloquant), contrôle `:1021-1032` (après l'inscription, avant les contributions,
  `base` d'un compte `Revenue` et `est_code_d_achat`, `vat_lines.rs:183`) ; `SANS_CONTRIBUTION_ADMISE` `:744` ; titres
  `messages.ftl:5611` (dix titres, celui de l'avertissement `:5624`) ; `vat-form-labels.ts:58-67` (dix entrées) ; G33
  `textes_coherents.rs:39`, `:5705` ; `vat_xml.rs:500`, `:625`, `:1043`, `:1127` ; 15 constructions d'`EntreeFormulaire`
  recomptées. **Dixième avertissement en TDFN et Q-5a-9 : justes** — le contrôle précède tout choix par méthode, son texte
  (`messages.ftl:5624`) vaut en TDFN (achat : aucune contribution ; acquisition : base au 38x), la liste close
  `SANS_CONTRIBUTION_ADMISE_SIMPLE` couvre l'achat, `ALL` passe bien de dix à treize. LOW : (1) tableau AC-H1 (`:529`,
  `:561`, `:641` périmés) → `:532`, `:558`, `:560`, `:564`, `:646` ; (2) tableau « Liste fermée » : « `ALL` de neuf » sans
  daté → daté `e839c4990` / `4e93e7a1a` ; (3) lignes `:972-1047` et `:938-948` du corps (point 3, AC-4) → `:990-1077`,
  `:956-966` ; (4) aucun test prescrit pour l'avertissement commun en TDFN → test ajouté aux Tests prescrits ; plus le
  libellé « PP5 » de l'entrée précédente corrigé en « P5 ». Valeurs grepées : `:529`, `:561`, `:641`, `:972`, `:938`,
  `de neuf`, `PP5`, `douze` (ne restent que les entrées passées du Change Log et les relevés datés). Copies hors de
  cette fiche : aucune nouvelle. Statut `ready-for-dev` (rien au-dessus de LOW).
- 2026-12-17 — **Décision du décideur TVA sur les périodes déposées** (registre, entrée du 2026-12-17). Cette story ne
  pose aucun refus lié aux périodes déposées. Sites relevés (`gel`, `VAT_RATE_FROZEN`, `VAT_NET_RATE_FROZEN`, `409`) :
  (a) renvois au refus `VAT_NET_RATE_FROZEN` de 86-5a2 — dépendances, contrat de l'API, conception § 6.1, contexte au
  code, instantané (AC-18, AC-19), `docs/api-external.md` (AC-28), i18n (AC-29), manuel (AC-30), « Ce que cette story
  ne fait pas », D-5 — récrits vers l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` ; (b) `VAT_RATE_FROZEN` de 84-2 que
  `rate_category = NULL` laisse sans prise sur les lignes d'activité (AC-19, C-5a-13) : gardé, annoté (ni élargi ni
  garantie neuve ; avertissement à l'epic de suite). Les `409` des refus de formulaire et de XML
  (`VAT_FORM_UNAVAILABLE`, `VAT_XML_FORM_NOT_FILEABLE`, `VAT_RETURN_PERIOD_NOT_ENDED`) ne relèvent pas de la décision.
  Tableau de correspondance (AC-G5, AC-G6) annoté (« devenu … ») ; commentaire d'origine laissé tel quel (relevé du
  découpage). Valeur
  grepée : `VAT_NET_RATE_FROZEN`, `vat-net-rate-frozen`, `gel du taux net`. Statut `drafted`.
- 2026-12-17 — **Validation P7 (passe ciblée, modèle B)**, lentille unique : la remédiation `8a376b085` sur cette fiche
  (quatorze fichiers dans le commit, seule cette fiche jugée). Axes exercés : justesse de chaque renvoi (86-5a2 AC-5,
  AC-8, AC-12, AC-13, AC-15 relus, fichier d'epic lignes 66, 115, 149, 182, 276) ; cohérence avec la décision (aucun
  refus neuf, `VAT_RATE_FROZEN` de 84-2 traversé) ; valeur grepée `VAT_NET_RATE_FROZEN`, `vat-net-rate-frozen`, `gel`,
  `gèle`, `refus`, `409` sur toute la fiche (ne restent que le commentaire d'origine `:8`, les tableaux et entrées passés
  annotés) ; nouveau défaut introduit : aucun. Non exercés : le code (aucune compilation), les quatorze fichiers autres.
  Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW. LOW remédiés : (1) C-5a-21 « (affichage, gel) » : valeur périmée, devenue
  « avertissement du taux net changé après un dépôt, 86-5a2 AC-8 » ; (2) référence conception « § 4 et § 6.1 (… gel) » :
  précisée « gel du taux net, devenu avertissement ». Copies dans d'autres fiches : aucune signalée. Statut
  `ready-for-dev` (rien au-dessus de LOW).
- 2026-12-17 — **Formulaire TDFN établi par la recherche du 17.12** (formulaire en ligne de l'AFC, eCH-0217 v2.0.0,
  XSD ; `recherche-formulaire-tdfn.md`, hors dépôt ; registre, entrée du même jour). Appliqué : (1) **Q-5a-2** — liste
  des chiffres du formulaire (vingt) ; `CHIFFRES_FORMULAIRE_SIMPLE` passe à quinze chiffres (`figures`, **205
  compris**), confirmée, hors du registre ; `CHIFFRE_PAR_ACTIVITE` passe de 322 à **323**, confirmée, hors du
  registre (nom gardé, C-5a-2 amendé) ; partage des chiffres comme en effective (point 2, C-5a-28) ; (2) **Q-5a-1** —
  le 415 est un montant d'impôt qui augmente le montant à payer ; **les totaux TDFN suivent le formulaire** :
  `taxDue` = 399 (activités et acquisitions, sans le 415), `inputTax` = 479 = −415, `payable = taxDue − inputTax`
  (point 4, AC-7, AC-15 `computedTotals`, AC-28, notes de version ; valeur du 500 inchangée) ; libellé du formulaire
  (art. 38) ; (3) **Q-5b-5** — 399 existe, hors de `figures` comme en effective, non transmis au XML ; (4) **XML**
  — relu au code de `kesh-vat` à `14210789f` : `activityID` (`xml.rs:189`), 100 lignes au plus (`checks.rs:149-150`,
  `:326-340`), deux décimales (`TaxRate`, `en_centiemes`), `T0001`–`T0020` égaux au tableau 15 (`checks.rs:28-51`), pas
  d'`opted` dans `SimpleTaxRateMethod` (`model.rs:218-227`) ; écart : `ActivityId::parse` plus étroit que le XSD (Q-5a-10,
  forme gardée) ; le XSD n'est pas versionné (AC-22 a au gate local) ; AC-20 (205 jamais écrit, inventaire de la table
  sans `opted`, `inputTaxCorrections` positif), AC-22 (f) et (g) neufs ; mutations M20, M21 ; exemple chiffré complété
  (205 = 0, 399 = 766.00, 479 = −120.00). Non établi, écrit comme limite : le numéro des lignes « anciens taux »
  (322/382 probables). Q-5a-8 annotée. Valeurs grepées dans la fiche : `322` (restent la limite, les relevés
  historiques et le Change Log), `CHIFFRE_PAR_ACTIVITE`, `[u16; 14]`, `inputTax: 0`, `input_tax = 0`, `332`, `333`,
  `470`, `471`, `399`, `415`, `479`, `activityId` (restent les champs JSON de l'API Kesh, distincts de l'élément XML
  `activityID`), `interne`, `à confirmer` (restent `DIMINUTIONS_SIMPLE_AU_235`, Q-5a-4 et les relevés). Copies alignées
  le même jour : 86-5a2, 86-5b, 86-9, 86-1a, fichier d'epic. Statut `drafted` (le corps change ; une passe de validation
  suivra).

- 2026-12-17 — **Validation P8 (passe ciblée, modèle B)** — passe complète de la fiche, lentille braquée sur la
  remédiation `a1c81e4b2` (formulaire TDFN établi par la recherche du 17.12). **0 CRITICAL, 0 HIGH, 2 MEDIUM, 3 LOW**,
  tous remédiés. Justes au code et à la recherche : les vingt chiffres (quinze de `figures`, 205 compris, plus 323, 379,
  383, 399, 479 ; tri et décompte) ; `CHIFFRES_DU_FORMULAIRE` `vat_form.rs:109` (dix-neuf, même ordre relatif) ;
  `payable = tax_due − input_tax` `:1079` ; formule de la crate `tax.rs:210`, `:231`, `:236` (415 ajouté au montant dû,
  en effective comme en simple) ; `prealable(415)` de poids −1 (`:189-200`) d'où `inputTax = −415` dans les deux
  méthodes ; exemple chiffré refait à la main (200 = 13 500, 289 = 1 500, 299 = 12 000 = Σ activités 9 500 + 2 500,
  589 + 15 + 162 = 399 = 766, 479 = −120, 500 = 886) ; `TABLE_DES_CHIFFRES` `vat_xml.rs:148` (quinze entrées : 205 et
  400, 405, 410, 420 hors de la liste simple, 415 dedans) ; `xml.rs:189` (`activityID`), `checks.rs:150` et `:330`
  (100 lignes), `:30-51` (T0001 à T0020 égaux au tableau 15, relus un à un), `:363-405` (TVA-0005, acquisitions non
  comptées), `:437-503` (avant 2025, doublon activité-taux, code technique), `model.rs:218-267` (pas d'`opted`,
  `ActivityId::parse`), `amount.rs:93-135` ; XSD non versionné (`vat_xml_xsd.rs:1-14`, ignoré sans
  `KESH_ECH0217_DIR`) ; `kesh-core` dépend déjà de `kesh-vat`. MEDIUM : (1) Q-5a-4 restait « à confirmer » à trois
  sites vivants (AC-28, Q-5a-4, notes de version) alors que la décision du décideur TVA du registre (`566f7b0f7`) la
  rend définitive et que la recherche la confirme → récrits, sources citées ; copie signalée par 86-5a2 (`:827`),
  reprise ; (2) un 415 TDFN négatif — que la recherche donne pour seule origine possible d'un solde 510 — lève
  `VAT_FORM_CORRECTION_NEGATIVE` (contrôle d'assemblage `:1105-1121`, qui lit `fixes[415]` sans regarder la méthode),
  dont le titre dit « de l'impôt préalable » : faux en TDFN, et absent de la table du point 3 (« rien d'autre », AC-4)
  → ligne 415 de la table, C-5a-29 neuf, titre neutralisé dans les quatre locales et dans `vat-form-labels.ts`
  (AC-29), test prescrit, note de version ; **né de la remédiation du 17.12** (le 415 devenait un montant d'impôt
  possiblement négatif sans que l'avertissement commun soit relu). LOW : (1) ligne « Crate XML » : codes techniques
  `:461-499` → `:475-503`, comme l'AC-20 ; (2) notes de version : « toute correction TDFN se compte au 415, libellé
  art. 38 » n'y figurait qu'au manuel (86-5a2 AC-15) → limite ajoutée ; (3) lignes de 86-5a1 citées par `Q-5a-4` au
  Change Log passé (`:1039`, `:1112`, `:1156`) laissées : relevés datés. Valeurs grepées dans la fiche : `à confirmer`
  (restent `DIMINUTIONS_SIMPLE_AU_235`, les relevés du Change Log et la conception recopiée, annotée), `Q-5a-4`,
  `461-499`, `1105-1119`, `322`, `14`, `inputTax: 0`. Axes exercés : justesse de chaque changement au code (kesh-core,
  kesh-vat, kesh-api `vat_xml.rs`) et à la recherche ; propagation des valeurs (399, 479, 323, 15, 20, 322) ; XML
  contre `kesh-vat` ; cohérence avec 86-1a (registre : une constante à confirmer, `AC-6`), 86-5a2 (AC-15, notes),
  registre (C-0-6, Q-5a-4). Non exercés : XSD (non versionné), compilation et tests (aucune), catalogues i18n du bloc
  de la story (pas encore écrits), 86-5b hors des renvois de D-4. Copies hors de cette fiche : 86-1a `:231`, `:714`
  (« ligne ajoutée par 86-5a1 » au registre pour `CHIFFRES_FORMULAIRE_SIMPLE`, périmée, déjà déclarée telle par son
  Change Log `:762`) ; 86-5b `:1304` (« 322 », entrée passée à relire) ; 86-5b doit lire C-5a-29 (titre de
  l'avertissement, écran des avertissements). Statut `drafted` (deux MEDIUM rendus ; une passe de plus).

- 2026-12-17 — **Validation P9 (passe ciblée, modèle A)** — lentille braquée sur la remédiation `ea41cfd98` (P8).
  **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW**, tous remédiés (plus une correction LOW prescrite hors de cette fiche).
  Justes au code : C-5a-29 — `CHIFFRES_DE_CORRECTION` (`vat_form.rs:154`, 415 compris), boucle de l'assemblage
  (`:1105-1122`) qui lit `fixe(b)` (`:1088`, table `fixes` `:985`, alimentée `:1070` par toute contribution sans taux),
  sans regarder la méthode ; la ligne de rattachement (`c.rate.is_none() && c.amount < 0`) trouve la contribution 415
  TDFN (sans taux, Q-5a-1) ; 415 bien dans les fixes TDFN (point 2, l. 232) ; titres fr-CH `:5621`, de-CH `:5528`,
  it-CH `:5529`, en-CH `:5534`, `vat-form-labels.ts:65`, `VatFormWarnings.test.ts:87` exacts ; aucun autre texte ne
  cite le titre (docs, `frontend/src`, `crates` : seuls les quatre catalogues, la table et le test ; `api-external.md:2759`
  dit « un chiffre de correction négatif », neutre ; PDF : titre lu au catalogue) ; Q-5a-4 (AC-28, Q-5a-4, notes)
  conforme au registre (`566f7b0f7`, entrée « Décision du décideur TVA sur Q-5a-4 ») ; ligne « Crate XML » `:475-503`.
  LOW : (1) le **message détaillé** de l'avertissement (`VatFormWarningDetail.svelte:34-40`) nomme le 415 par
  `formBoxLabel` (« Corrections de l'impôt préalable », fr-CH `:5306`) : le symptôme que C-5a-29 retire du titre
  survit dans le détail en TDFN → renvoi à 86-5b (`vatFormBoxLabelFor`) écrit dans C-5a-29 et D-4 ; (2) bornes
  `1105-1121` → `1105-1122` (la boucle ferme à `:1122`), table du point 3 et C-5a-29 ; (3) AC-4 « et rien d'autre »
  pouvait se lire contre l'avertissement de période de la table → précisé (posé par l'assemblage, non par ligne) ;
  (4) AC-12 citait des positions antérieures à 85-8a1 (`:1143`, `:1200`, `:1519`) → `:1173`, `:1230`, `:1549`, comme la
  section Reprise (hors de la remédiation, relevé en passant). Hors fiche : 86-4a Q-4-5 ne dit plus « à confirmer par
  le décideur TVA » mais renvoie à la décision (registre `566f7b0f7`), entrée au Change Log de 86-4a. Valeurs grepées
  dans la fiche : `1105-1121` (reste le relevé daté de P8), `:1143`, `:1200`, `:1519`, `à confirmer` (aucun site
  vivant pour Q-5a-4), `impôt préalable`. Axes exercés : justesse au code de chaque changement de `ea41cfd98` ;
  propagation par la valeur ; cohérence avec le registre (Q-5a-4, C-0-27), 86-4a (Q-4-5), 86-5b (D-4, `VatFormWarningDetail`).
  Non exercés : compilation et tests (aucun) ; XSD (non versionné) ; positions de code hors de la remédiation, sauf
  l'AC-12. Statut **`ready-for-dev`** (rien au-dessus de LOW).

- 2026-12-23 — **Développement** (deux temps, `48bcf9784` puis `25aa342f1`), statut `review`. **Étape 0** (tête
  `b31b387e6` : reprise de l'Epic 85 et de `main` 0.28.0, 86-1a, 86-1b, 86-2, 86-3, 86-4a, 86-4c fusionnées) — lu et
  traité : (1) `vat_form.rs` ne correspond plus aux positions de la section « Reprise de l'Epic 85 » : le correctif
  #2168 (`reporter_le_235_negatif`, `sommes_235_par_periode`, contre-passation au 235 dans `contributions_de_vente`)
  est entré par la reprise de `main` ; réemployé tel quel (le report du 235 négatif vaut en TDFN ; une
  contre-passation d'une vente d'activité suit `contributions_de_vente`) ; (2) `CodeAvertissementTva::NetRateMissing`
  / `NetRateMethodMismatch` (`vat_lines.rs:513-540`) et `vat_activities::avertissements_taux_net`
  (`vat_activities.rs:197`) présents, réemployés ; `vat_lines::TauxNetLu` existe déjà (sans taux) → C-5a1-1 ;
  (3) `vat_net_rates::list_for_company_year(executor, company_id, year: i16)` et
  `vat_activities::list_by_company(executor, company_id, include_inactive)` présents, réemployés ;
  `VatNetRate::method()` (entité) ; (4) `kesh_vat::droit` et son registre (patron des tests) présents ;
  (5) inventaires recomptés : `EntreeFormulaire` **22** constructions (plus que les 15 de la fiche : tests neufs de
  86-4a et de la reprise — `documents_tdfn_e2e.rs:1199`, `vat_liabilities_repository.rs:80`,
  `vat_return_settlement.rs:64`, `vat_returns_payment.rs:43`, `vat_payment_tests.rs:27`,
  `vat_settlement_tests.rs:295`), `CodeDuFormulaire` 2, `Contribution` 15 (dont `vat_settlement.rs:67`, neuf),
  `FormulaireTva`/`InstantaneDecompte`/`AvertissementInstantane` hors `kesh-core` comme listé ; tous reçoivent les
  champs ; (6) `method_not_served` (`grep -rn crates frontend`) : les sites de l'AC-26 aux lignes `vat_form_e2e.rs:381`
  et `:436`, `vat_concordance_e2e.rs:776-777`, `vat_returns_e2e.rs:554`, `:1840`, `vat_annual_e2e.rs:437` (le test
  s'appelait `la_lecture_d_une_annee_en_taux_forfaitaire_est_refusee` mais réglait une TDFN : renommé
  `la_lecture_d_une_annee_tdfn_est_servie`) ; écran : réponses fabriquées, inchangé ; (7) reprises croisées
  (`reprises-croisees.md`) : l. 113 (`depots_tva.rs:1111`, juste), l. 144 (`avertissements_taux_net`, appliqué),
  l. 171 (C-5a-27, déjà dans la fiche), l. 249-252 (montage `common/tva.rs::code` par SQL : les e2e TDFN de cette
  story créent leurs codes d'activité **par l'API**, `tests/common/tdfn.rs`) ; `issues-a-ouvrir.md` : aucune entrée
  pour cette story ; `REPRISE.md` : rien de plus ; rapport de reprise `done/86-5-reprise-p1.md` : M1 (`ALL` à 13) et
  M2 (manuel `:532`, `:558`, `:560`, `:564`) appliqués ; (8) fichier d'epic, noms partagés (l. 177, 209, 216) : `200`
  au lieu de `409`, `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, avertissement bloquant en effective — conformes ;
  (9) note C-0-27 : la fiche n'écrit aucun taux formaté hors du manuel (`6,2~\%` non employé, aucun taux dans les
  phrases écrites) ; aucun formateur neuf. **Règles du coordinateur** : aucun écrivain d'audit neuf (110-2 sans objet),
  aucune lecture d'export neuve (110-5 sans objet) ; taux des messages : aucun message neuf ne porte de taux ; périodes
  déposées : aucun refus neuf. Gates, mutations, écarts et choix : Dev Agent Record.

- 2026-12-23 — **Revue de code P1** (deux passes complètes, modèle B : temps 1 0/0/0/4, temps 2 0/0/0/3 ; rapports
  hors dépôt `86-5a1-review-p1t1.md`, `86-5a1-review-p1t2.md`). LOW du périmètre traités en un lot (règle « LOW
  corrigés dans la story ») : **T1-L1** — 500/510 de `figures` portent le solde exact, `payableRounded` l'arrondi, dans
  les deux méthodes (comportement de l'effective gardé, fiche l. 393) : dit dans la doc de `FormulaireTva.figures` et
  dans `docs/api-external.md` ; **T1-L2** — le code « effectif + activité » du générateur et des tests est documenté
  comme cas négatif volontaire (règle de 86-1a, défense du calcul) ; **T1-L4** — `method` de la concordance, dans les
  deux méthodes, et `computedTotals?` ajoutés à la forme de la réponse (`api-external.md`) ; **T2-L1** — tests d'une
  période à cheval sur deux années (`activites_et_taux_nets` sur 2025..=2026 ; formulaire du 1.7.2025 au 30.6.2026 :
  deux lignes par activité aux deux taux, fichier écrit) ; **T2-L2** — `activites_et_taux_nets` prend la plage des
  années et lit les activités **une fois** (C-5a1-6 précisé) ; **T2-L3** — capture
  `tva-decompte-periode-indisponible.png` reprise de l'E2E converti (année en contre-prestations reçues ; PDF non
  régénéré). T1-L3 (état intermédiaire du temps 1) : sans geste.
  **T1-L1, règle de l'arrondi cherchée** (précision du coordinateur) : la règle de l'AFC est **claire** et la même dans
  les deux méthodes — montants à deux décimales, **aucun arrondi intermédiaire**, seul le montant final 500/510 s'arrondit,
  au centime (arrondi commercial) ou, facultativement, aux 5 centimes en faveur de l'assujetti : eCH-0217 v2.0.0 § 6.2 et
  § 6.2.1, contrôle TVA-0006 (`crates/kesh-vat/src/tax.rs:1-9`, `:76-118` `Rounding`, `round`) ; note de droit
  `droit-tva.md` § 9.3 (« L'arrondi ») ; conception § 3.1 et § 5 (« deux décimales, sans arrondi intermédiaire ; 5 centimes
  seulement pour 500/510 ») ; fiche 83-1a AC-10 (`83-1a-*.md:287-296` : le solde **exact** dans `figures`, l'arrondi
  dans `payableRounded`). Kesh l'applique là où le décompte se **déclare** : le XML (`payableTax` recalculé et arrondi par
  la crate, TVA-0006), l'écran et le PDF — aux 5 centimes, la ligne du solde arrondi
  (`VatFormFigures.svelte:196`, `totals.payableRounded`, rendue sous `roundPayableTo5ct` ; `pdf/vat_form.rs:557-560`) ; au centime, le
  formateur d'affichage arrondit 500/510 de `figures` au centime, demi loin de zéro (`formatReportAmount` →
  `formatSwissAmount`, `toFixed(2)` de big.js, à l'écran, `VatFormFigures.svelte:63-64` ; `format_two_decimals` → `round_for_display` au PDF), ce qui donne le montant de
  TVA-0006 (arrondi commercial) *(phrase précisée à la passe ciblée P2, L3 c)* ; `figures` 500/510 est la valeur exacte avant cet arrondi final, par la décision AC-10 de
  83-1a, commune aux deux méthodes. Rien n'est donc changé au calcul ; la doc de `FormulaireTva.figures` et
  `docs/api-external.md` le disent (lot `74c2a89a4`). Règle claire : aucun choix provisoire au registre.

- 2026-12-23 — **Passe ciblée P2** (remédiation `74c2a89a4`, `e2a3435f3` ; rapport hors dépôt `86-5a1-review-p2.md`) :
  **0/0/0/3**, boucle close. Dernier lot, **tests et documentation seulement** (aucune ligne de production) : L1 — renvoi
  à 86-5a2 d'un e2e d'exercice à cheval (Dev Agent Record, reprises croisées) ; L2 — test du dépôt : la même activité
  lue sur deux années (`(a1, 2025)` et `(a1, 2026)`) ; fixture du formulaire à cheval partagée
  (`vat_form_generateur::entree_tdfn_a_cheval_sur_deux_annees`, test-support) par le test du XML et un scénario XSD neuf
  (`le_fichier_tdfn_a_cheval_sur_deux_annees_est_valide_contre_le_xsd`) ; L3 — C-5a1-6 précisé réellement, gates de la
  remédiation P1 inscrits au Dev Agent Record, phrase de l'arrondi à l'écran corrigée (au centime, le formateur
  d'affichage arrondit `figures`).

- 2026-12-23 — **Revue d'intégration** de la fusion `7dfd43420` (rapport hors dépôt `done/integ-5a1.md`) : 0/0/1/6.
  Branche avancée en avance rapide sur `7dfd43420` (registre de l'epic compris). Traités, **commentaires et
  documentation seulement** : MEDIUM-1 — la période à cheval sur deux années n'est produite par aucun appelant
  (concordance annuelle = année civile) : le renvoi d'un e2e à 86-5a2 devient un angle mort assumé (Dev Agent Record,
  reprises croisées) ; l'idée fausse « concordance annuelle d'un exercice à cheval » est retirée de l'écart 5, de
  C-5a1-2 et C-5a1-6 (fiche et registre) et des commentaires de `formulaire_tva.rs`, de `activites_et_taux_nets` et de
  `TableParActivite` ; LOW-1 — section 86-5a1 du registre : plage `b31b387e6..bfcd369cf`, choix confirmés par les revues,
  précision de C-5a1-6 ; LOW-2 — `..modele` recopie les activités de l'instantané **recalculé de l'année**
  (`concordance_annuelle.rs:861`), non de la première période (registre, reprises croisées, fiche) ; LOW-3 — le renvoi
  vise la plage à `formulaire_tva.rs:168`. LOW-4 à LOW-6 : renvoyés par l'orchestrateur.

### Note de l'orchestrateur — C-0-27 (décision du mainteneur, après la clôture de la validation), renvoyée à l'étape 0

Le formateur unique des taux est `formatSwissRate(rate, locale)` (`frontend/src/lib/shared/utils/amount-format.ts`) à
l'écran et `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a) au serveur ; forme « 8,1 % » (fr), « 8.1 % »
(de), espace **ordinaire**, « 8.1% » (it, en) ; aucune espace insécable. Partout où cette fiche écrit `formatVatRate`,
`tauxCourt`, U+00A0 ou une substitution de l'insécable, l'étape 0 du développement lit la règle C-0-27 (registre) et
corrige, ligne citée au Change Log ; le principe (un seul formateur, aucun « % » écrit ailleurs) ne change pas.
