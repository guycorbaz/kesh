# Story 86-5a2 — Dépôts TDFN, brouillon périmé, rectificatif, concordance annuelle et taux net changé après un dépôt, côté serveur

Status: review

<!-- Fiche née le 2026-12-10 du découpage de la fiche 86-5a (`86-5a-formulaire-tdfn-serveur.md`, statut `split`),
sur l'arbitrage C-0-18 du registre : 86-5a1 (calcul du formulaire TDFN, concordance de période, XML, instantané et sa
conversion) puis 86-5a2 (dépôts, brouillon périmé, rectificatif, concordance annuelle, avertissement du taux net changé après un dépôt). La fiche
d'origine avait été écrite par bmad-create-story le 2026-12-10, en autonomie, sur `epic/tva-6-tdfn` (tête e839c4990 ;
le code de `crates/`, `frontend/` et `docs/` y est celui de 75f6a73c5 : Epics 81, 82, la partie « gels » de l'Epic 88,
l'Epic 83 jusqu'à 83-5b, l'Epic 84 de 84-1 à 84-5). Les renvois visent la partie qui livre (86-1a/86-1b, 86-4a/86-4b ;
ex-86-6, ex-86-7, ex-86-8 sortis de l'epic — C-0-16, C-0-17, C-0-18). Ce que cette story attend est à la section
« Dépendances » et se recontrôle à la validation et à l'étape 0 (T0). Lignes citées : e839c4990. Les numéros d'AC
sont renumérotés (table de correspondance ci-dessous) ; les choix `C-5a-n` et les questions `Q-5a-n` gardent leur
numéro d'origine. -->

## Story

En tant qu'**assujetti qui décompte selon la méthode des taux de la dette fiscale nette (TDFN)**,
je veux que Kesh fasse **déposer, rouvrir, rectifier et concorder sur l'année** un décompte TDFN comme en méthode
effective, qu'il me dise par activité ce qui a changé depuis un brouillon, et qu'il **m'avertisse** quand je change le
taux net d'une année déjà déclarée,
afin que mes décomptes déposés se reproduisent depuis mes livres et que le taux net d'une année déjà déclarée ne
change pas en silence — sans jamais m'empêcher de le corriger.

- Epic **86** (« TDFN et taux forfaitaires », TVA-6 de la conception), story **86-5a2**, seconde partie de l'ex-86-5a
  (C-0-5, découpée par C-0-18). Fichier d'epic : `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`,
  ligne 86-5a.
- **Dépend de 86-5a1** (calcul du formulaire TDFN, `chiffres_de_la_methode`, `variante_simple`, `LigneParActivite`,
  `totaux_simples`, instantané `supplies_per_activity` et ses lignes, XML `simpleTaxRateMethod`, montages TDFN).
- **Serveur seul**, plus le libellé d'un avertissement à l'écran des activités (AC-14) ; l'écran du formulaire TDFN est
  la 86-5b.
- **Aucune migration** (celles de l'epic sont `20261218000001` de 86-1a et `20261218000002` de 86-3b ;
  `vat_returns.method` admet déjà `net_tax_rate`, Epic 84).
- **Contrat de l'API** : avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` dans les `warnings` du `PUT` d'un taux net
  (ajout ; **aucun refus** : décision du décideur TVA sur les périodes déposées, 2026-12-17) ; la concordance annuelle et le
  détail d'un dépôt portent `suppliesPerActivity` ; les `details` de `409 VAT_RETURN_STALE` portent des écarts `rates[]`
  de `list: "suppliesPerActivity"`. (Le service des dépôts et de la concordance annuelle pour une année TDFN — `200`
  au lieu de `method_not_served` — s'ouvre avec le motif levé par 86-5a1 ; cette story y fait entrer les activités.)
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.

### Correspondance des critères (ex-86-5a → 86-5a2)

| Ancien AC (86-5a) | Nouvel AC (86-5a2) |
|---|---|
| AC-C5 | AC-1 |
| AC-D1 (ses deux tests e2e : concordance annuelle sans taux, brouillon refusé ; la partie pure est 86-5a1 AC-18) | AC-2 |
| AC-D3 | AC-3 |
| AC-D4 | AC-4 (y compris le XML type 2 d'un rectificatif, ex-AC-E4) |
| AC-D5 | AC-5 |
| AC-D6 | AC-6 |
| AC-D7 | AC-7 |
| AC-F1 à AC-F4 | AC-8 à AC-11 |
| AC-G5 (dépôts, concordance annuelle, brouillon périmé, ex-`VAT_NET_RATE_FROZEN` devenu l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING`) | AC-12 |
| AC-G6 (ex-clé `vat-net-rate-frozen`, devenue la clé d'avertissement de l'écran) | AC-13 |
| AC-G7 | AC-14 |
| AC-H1 (`:641` et la conformité légale) | AC-15 |
| AC-A1, AC-B1 à AC-B12, AC-C1 à AC-C4, AC-D2, AC-E1 à AC-E4, AC-G1 à AC-G4 | → 86-5a1 (AC-1 à AC-17, AC-19 à AC-27) |

## Ce que la conception et le droit demandent (recopié, fait foi pour le développement)

- **Conception § 4** : rectificatif (`typeOfSubmission = 2`) et concordance annuelle (`= 3`, seul le delta) ; « ce qui
  distingue un ajustement d'une erreur, c'est la date de l'écriture ».
- **Conception § 6.1** : un décompte déposé fige ses lignes ; « les taux dont la validité couvre une ligne comptée ne
  se modifient plus ». **Pour le taux net, dépassé par la décision du décideur TVA sur les périodes déposées
  (2026-12-17, fichier d'epic et registre)** : un taux net modifié après un dépôt n'est jamais refusé pour ce motif ;
  Kesh avertit (`VAT_NET_RATE_CHANGED_AFTER_FILING`, noms partagés), le décompte déposé reste tel que déposé (son
  instantané ne se recalcule pas), et l'écart se reprend au rectificatif, à la concordance annuelle ou, à l'epic de
  suite, au décompte suivant de la même année. Le refus `VAT_NET_RATE_FROZEN` prévu jusque-là n'est pas posé.
- **Conception § 1.4** : `vat_net_rates` donne « le taux net de l'année, tel que l'AFC l'a accordé ».
- **Conception § 3.1 et § 5** (formulaire, XML) : appliqués par 86-5a1 ; le XML d'un dépôt se tire de son
  instantané.
- **Registre de l'epic** : C-0-1 (l'epic n'entre dans `main` que terminé), C-0-8 de l'Epic 84 (ordre des verrous),
  C-0-11 (TDFN + reçu reste `consideration_not_served`), **C-0-18** (le taux forfaitaire reste non servi à la sortie
  de l'Epic 86 ; écriture générique — l'avertissement du taux net vaut pour toute méthode de taux).
- **Consignes de l'epic** : ne pas refaire les Epics 81 à 84 (dépôt, gel, rectificatif, concordance annuelle : s'y
  brancher) ; signaler, jamais bloquer, sauf certitude (le changement d'un taux net après un dépôt n'est pas une
  certitude d'erreur : il avertit, décision du décideur TVA du 2026-12-17) ; multi-société, audit de chaque geste qui
  écrit.

## Contexte au code (relevé à e839c4990)

### État du code lu — ce qui existe et que la story **ne refait pas**

| Besoin | Où c'est fait (lignes lues) | Ce que la story fait |
|---|---|---|
| Instantané d'un dépôt, delta | `crates/kesh-core/src/accounting/vat_returns.rs:555` `InstantaneDecompte` (champs d'activités posés par 86-5a1), `:1183` `DeltaDecompte`, `:1192` `est_nul`, `:1262` `delta_entre_instantanes` (ordre des chiffres `:1273-1284`) | delta par activité (AC-3) |
| Brouillon périmé | `services/depots_tva.rs:452` `ecarts` (`:471-488`, `EcartParTaux` `:211-222`, `category: String`), `pour_audit_commun` `:332` | écarts par activité (AC-7) |
| Concordance annuelle | `crates/kesh-core/src/accounting/vat_annual.rs:412` `somme_des_instantanes` (itère `CHIFFRES_DU_FORMULAIRE` `:422`), `:346` `sommer_par_taux`, `:519` `chiffres_compares`, `:604` `instantane_de_la_concordance`, `:574` `par_taux_du_delta`, `:1077` `est_sans_difference` ; service `services/concordance_annuelle.rs:111` `instantane_de` (appelée `:168`), `:153` (motif), `:917` (JSON), `par_taux` `:720-735` | activités sommées et comparées ; chiffres par méthode (AC-1) |
| Dépôts, réouverture, rectificatif | `services/depots_tva.rs` (création par `formulaire_tva_et_entree_sur` puis `instantane_du_formulaire` ; XML par `produire_xml` ; XML d'essai refusé par `xml_de_l_instantane(None, …)?` de `enregistrer_brouillon_in_tx` `:1111` (doc `:1094-1102`) ; réglage changé → `settings_changed` `:1369-1382`) ; détail `:742`, `:868` | aucune règle neuve ; le détail rend les activités (AC-4, AC-6) |
| Gel des écritures | 84-2 : par `journal_entry_id` des lignes d'instantané (`409 VAT_RETURN_FROZEN`, `409 VAT_PERIOD_FILED`) | inchangé (AC-5) : refus existant traversé, ni retiré ni élargi ; il deviendra un avertissement à l'epic de suite des périodes déposées |
| Gel des taux légaux | `crates/kesh-db/src/repositories/vat_rates.rs:654` `refuser_si_ligne_comptee` ; `repositories/vat_returns.rs:1103` `counted_line_in_rate_range_in_tx` (statut `filed` seul, `LOCK IN SHARE MODE`, sentinelle de société) ; `DbError::VatRateFrozen` `kesh-db/src/errors.rs:2899`, code `:3534` ; `kesh-api/src/errors.rs:2870` `vat_freeze_details` (doc `:2865`), `:2958` message (`vat_freeze_message` `:2914`), `:8455` mappage `409` | **inchangé, et non réemployé** : aucun refus symétrique pour le taux net (décision du décideur TVA, 2026-12-17) ; l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` (AC-8 à AC-11) lit les instantanés déposés de l'année ; un taux légal n'est plus gelé par une ligne d'activité (`rate_category = NULL`, 86-5a1 AC-19), test AC-5 |
| Lecture d'un décompte et de son instantané | `kesh-db/src/entities/vat_return.rs:108` `VatReturnRecord::instantane()` (relit `figures_json`, erreur → `DbError::Invariant`) ; `repositories/vat_returns.rs:726` `list_by_year_on` (tous les statuts, sans verrou) ; `DbError::Invariant` `errors.rs:3183` | AC-9 réemploie `instantane()` et `COLONNES` : aucune seconde lecture de `figures` |
| Variantes de `DbError` énumérées sans `_` | `kesh-db/src/repositories/vat_recoding.rs:1184-1208` `refus_d_element` (`match` exhaustif, « une variante neuve doit y être classée », `VatRateFrozen` `:1208`) ; `kesh-api/tests/textes_coherents.rs:967-974` (table des clés de message à un site, `vat-rate-frozen` et ses variables) | **sans objet** depuis la décision du 2026-12-17 : aucune variante de `DbError` ni clé de message serveur neuve (AC-9, AC-13) |

### Reprise de l'Epic 85 (relevé à `4e93e7a1a`, 2026-12-17) — fait foi sur les lignes ci-dessus

Les lignes du tableau précédent valent à `e839c4990` (identique à `f769e472a` pour `crates/`, `frontend/`, `docs/`). La
fusion de l'Epic 85 (qui porte aussi 84-6a, 84-6b, 84-7 et la release des Epics 81 à 83) les a déplacées ; aucune
règle des dépôts, de la concordance annuelle ni du gel ne change pour la TDFN. T0 part de ce relevé :

- `vat_returns.rs` (kesh-core) : **inchangé** (`:555`, `:1183`, `:1191-1192`, `:1226`, `:1254-1258`, `:1262`,
  `:1273-1284`).
- `vat_annual.rs` : inchangé jusqu'à `:662` (`Blocage::CODES` `:171-177`, `sommer_par_taux` `:346`,
  `somme_des_instantanes` `:412`, `:422`, `:457`, `:516`, `:519`, `:574`, `:604`) ; `est_sans_difference` `:1093`,
  `supplies_per_rate` `:1096`.
- `services/concordance_annuelle.rs` : `instantane_de` `:111` (appelée `:168`), motif `:153` inchangés ; `par_taux`
  `:790-805`, `blocking` `:837-846`, `provisional` `:973`, JSON `:987`.
- `services/depots_tva.rs` (+4) : `EcartParTaux` `:215-226`, `pour_audit_commun` `:336` (`to_string()` `:347-351`),
  `ecarts` `:456` (boucle `:475-492`), détail `:746`, `:872`, XML d'essai `:1115` (doc `:1098-1106`),
  `settings_changed` `:1373-1386`. Neuf (84-7) : `refus_du_brouillon_orphelin_in_tx`, sans effet sur la TDFN.
- `kesh-db` (les sites de `VatRateFrozen` ne servent plus que de relevé : aucun n'est touché, décision du 2026-12-17) :
  `errors.rs` `VatRateFrozen` `:3105`, code `:3746`, `Invariant` `:3390` ;
  `repositories/vat_returns.rs` `list_by_year_on` `:727`, `counted_line_in_rate_range_in_tx` `:1104` ;
  `vat_recoding.rs` `refus_d_element` `:1185-1212` (`VatRateFrozen` `:1212`) ; `vat_rates.rs:654`, `:672` et
  `entities/vat_return.rs:108` inchangés.
- `kesh-api/src/errors.rs` : `vat_freeze_details` `:3220` (doc `:3215`, bras `VatRateFrozen` `:3242`),
  `vat_freeze_message` `:3264` (doc `:3259-3263`, bras `:3308`), mappage `:8977` (commentaire `:8971-8974`).
- `crates/kesh-api/tests/textes_coherents.rs` : table des clés à un site, `vat-rate-frozen` `:981-988`.
- `docs/api-external.md` (AC-12) : dépôts `:3014-3051` (`:3026`, `:3043`), brouillon périmé `:3077-3079`, delta
  `:3200-3205`, concordance annuelle `:3231-3246` (motifs `:3234`), `VAT_RATE_FROZEN` au tableau des erreurs `:3623`
  (inchangé ; aucune ligne neuve au tableau des erreurs : l'avertissement s'écrit à la section des taux nets de 86-1b).
- Manuel (AC-15) : `rapports-comptables.tex:646` ; `conformite-legale-suisse.tex:57` **n'existe plus** (chapitre
  récrit) — la phrase est celle de l'étiquette `% R235` (`:134`).

### Ce que les fiches sœurs posent (noms à recontrôler à T0)

- **86-5a1** : `chiffres_de_la_methode`, `variante_simple`, `CHIFFRE_PAR_ACTIVITE`, `LigneParActivite`,
  `FormulaireTva::supplies_per_activity`, `totaux_simples` ; `InstantaneDecompte::supplies_per_activity:
  Vec<ParActiviteInstantane>` (`rate`, `ownRate`, `tax` facultatifs, C-5a-27) ; lignes d'instantané d'activité
  `form_box = CHIFFRE_PAR_ACTIVITE`, `amount = 0`, `rate_category = None` ; `AvertissementInstantane::activity_id` ;
  XML `simpleTaxRateMethod` par `vers_vat_return` ; montages `crates/kesh-api/tests/common/tdfn.rs`.
- **86-1a** (domaine, dépôts) : `vat_net_rates::upsert_in_tx`, `delete_in_tx`, `vat_activities::delete_in_tx`, sous la
  sentinelle de société — inchangés par cette story (aucune garde dans les dépôts, AC-9) ; `VatNetRate` (`activity_id`,
  `year`, `method()`, `rate`, `own_rate`).
- **86-1b** (routes) : `PUT`/`DELETE /vat-activities/{id}/net-rates/{year}` (le `PUT` rend `{ netRate, warnings }`, la
  lecture « avant » par `find_for_activity_year` sous le verrou, l'audit `vat_net_rate.set` porte `warnings`), où
  l'avertissement AC-9 s'ajoute ; aucun mappage d'erreur neuf (AC-10).
- **86-2** : table `VAT_ACTIVITIES_WARNING_LABELS`, l'étape d'information du panneau du taux après un `PUT` qui rend un
  avertissement (AC-7 de 86-2) et le test `vat-activities-labels.test.ts` (AC-14).

## Le modèle (décisions structurantes)

Le formulaire, sa concordance de période, l'instantané et le XML sont ceux de 86-5a1 (§ « Le modèle », points 1 à 7
de sa fiche). Cette story y ajoute :

1. **Les dépôts TDFN sans règle neuve** : création par le formulaire courant, XML de l'instantané, recalcul au dépôt
   par `delta_entre_instantanes`, qui compare aussi les activités ; brouillon périmé listé par activité.
2. **La concordance annuelle TDFN** somme les chiffres de la méthode (`chiffres_de_la_methode`) et les activités par
   `(activity_id, rate)`, `rate` facultatif (C-5a-27).
3. **Le taux net changé après un dépôt avertit, il n'est jamais refusé** (décision du décideur TVA sur les périodes
   déposées, 2026-12-17) : quand un `PUT` change le `rate` ou la `method` d'un taux net (création comprise), ou qu'un
   `DELETE` le supprime, alors qu'un décompte **déposé** (`filed`) de la société pour cette année compte une ligne de
   l'activité — lu **par valeur** dans les `suppliesPerActivity` des instantanés déposés de l'année, sans relire
   `vat_codes` ni ajouter de colonne —, la route écrit le taux **et** rend l'avertissement
   `VAT_NET_RATE_CHANGED_AFTER_FILING` (`params` `{ year, vatReturnId, periodStart, periodEnd }`), retenu à l'audit. Le
   décompte déposé n'est **pas** recalculé : son instantané reste tel que déposé ; l'écart se reprendra au rectificatif,
   à la concordance annuelle ou, à l'epic de suite, au décompte suivant de la même année. `own_rate`, `granted_on`,
   `afc_reference` n'avertissent pas. Aucune dépendance aux refus de 84-2 (`VAT_RATE_FROZEN` n'est ni réemployé ni
   élargi). L'avertissement est générique (taux de toute méthode, `flat_rate` compris : l'epic de suite des taux
   forfaitaires, ex-86-6, le réemploiera).

## Critères d'acceptation

### A. La concordance annuelle

**AC-1** (ex-AC-C5) — Concordance annuelle (84-5) en TDFN : `somme_des_instantanes` (`vat_annual.rs:412`) itère
`chiffres_de_la_methode(modele.method)` (non plus `CHIFFRES_DU_FORMULAIRE`) et **pose explicitement**
`supplies_per_activity: sommer_par_activite(parties)` (sans quoi le `..modele.clone()` de la fin de la fonction y
laisserait les activités de `modele`, `vat_annual.rs:457`) : somme par `(activity_id, rate normalisé)`, `rate` étant un `Option` (fonction
`sommer_par_activite`, patron de `sommer_par_taux` `:346` ; une activité sans taux se somme à part, `rate = None`,
base seule, `tax = None` ; numéro et libellé de la **première** partie qui porte la clé, `own_rate` de même ; tri
`ordonner_par_activite`, AC-3), les totaux par somme des totaux (en TDFN `tax_due` = 399 et `input_tax` = 479 =
−415, 86-5a1 point 4 et AC-7 : `payable = tax_due − input_tax`, la formule de la fonction vaut telle quelle, et 500/510
viennent de `chiffres_de_solde`) ; `chiffres_compares` (`:519`)
ne change que par l'ordre et la liste des chiffres, qu'il tient de `delta_entre_instantanes` (AC-3), et son
doc-comment (`:516`, « tous les chiffres du formulaire ») dit « les chiffres de la méthode » ; la réponse
(`concordance_annuelle.rs:917`) porte `suppliesPerActivity` (une fonction `par_activite` sur le patron de `par_taux`,
`:720-735` : `box`, `activityId`, `activityNumber`, `label`, `rate`, `filedBase`, `ledgerBase`, `deltaBase`,
`filedTax`, `ledgerTax`, `deltaTax` — `rate` et les trois impôts `null` quand le taux manque —, la clé **omise en
méthode effective, présente (éventuellement `[]`) dès que la méthode est simple**, C-5a2-2) ;
`instantane_de_la_concordance` (`:604`) pose les activités du delta par `par_activite_du_delta` (patron de
`par_taux_du_delta` `:574` : lignes nulles retirées, `own_rate = None` — le delta ne le porte pas, le XML ne le lit
pas) ; `est_sans_difference` (`:1077` à `e839c4990`, `:1093` à `4e93e7a1a`) les lit (base et impôt, un impôt `None` valant zéro). Le XML type 3 d'une année
TDFN est `simpleTaxRateMethod` (86-5a1 AC-20). Test e2e : une année TDFN semestrielle, deux périodes déposées, une
correction datée dans la première, delta d'une activité ; avec une correction 415 déposée, les totaux de l'instantané de la concordance valent `taxDue` = 399 (impôt des activités et des acquisitions, sans le 415), `inputTax` = −415 et `payable = taxDue − inputTax`.

**AC-2** (ex-AC-D1, ses tests e2e ; la partie pure — champs facultatifs de l'instantané et aller-retour — est 86-5a1
AC-18) — Une activité sans taux net à la concordance annuelle et au brouillon : e2e — une année TDFN dont une vente
d'activité n'a pas de taux net → `GET /vat-returns/annual-reconciliation?year=` (concordance annuelle) répond `200`
avec la ligne sans taux de `suppliesPerActivity` (`rate`, `filedTax`, `ledgerTax`, `deltaTax` à `null` — les champs
de AC-1 ; la réponse ne porte ni `ownRate` ni `tax`), jamais `500` ; `blocking` reste la liste close de l'Epic 84
(`Blocage::CODES`, `vat_annual.rs:171-177` ; `concordance_annuelle.rs:767-776`) : aucun avertissement du formulaire n'y
entre, et la période qui porte la vente sans taux, qui n'a donc aucun décompte déposé, y paraît en `period_not_filed`
(`periods` la nomme, comme toute période sans décompte déposé ; `ready: false`, `provisional: true`) ; la création du brouillon de cette période (`POST /vat-returns { year, period }`) est refusée
`409 VAT_XML_FORM_NOT_FILEABLE` (XML d'essai refusé par `VAT_NET_RATE_MISSING`, `depots_tva.rs:1111`). Aucun code de
blocage neuf (Q-5a2-1).

### B. Le delta, le dépôt, le rectificatif

**AC-3** (ex-AC-D3) — `DeltaDecompte` gagne `supplies_per_activity: Vec<DeltaParActivite>`
(`#[serde(skip_serializing_if = "Vec::is_empty")]` : le JSON d'un delta effectif ne change pas d'un octet, test) ; clé
`(activity_id, rate normalisé)` (`rate.normalize()` comme `delta_par_taux` `:1226` : `7.80` et `7.8` sont la même
clé), `rate: Option<Decimal>` ; champs `box`, `activityId`, `activityNumber`, `label`, `rate`, `previousBase`,
`currentBase`, `deltaBase`, `previousTax`, `currentTax`, `deltaTax` (les trois impôts `Option`, `None` si et seulement
si `rate` l'est, la clé portant le taux des deux côtés ; sinon l'impôt figé de chaque instantané, sommé par clé, exact — la formule `base × rate / 100` n'est écrite qu'au formulaire, revue de code P1, T1-L1) ; numéro
et libellé de l'instantané courant, à défaut du précédent ; tri unique `ordonner_par_activite` (numéro d'activité à
l'octet, puis taux décroissant, sans taux en dernier, puis identifiant), réemployé par la somme de AC-1 — une seule
écriture de l'ordre. `delta_entre_instantanes` (`:1262`) le remplit ; `est_nul` (`:1192`) le lit (impôt `None` = 0).
Les chiffres du delta suivent l'ordre de `chiffres_de_la_methode(courant.method)` (`:1273-1284` : la liste et le
`rang` ne lisent plus `CHIFFRES_DU_FORMULAIRE` en dur ; les chiffres présents d'un côté seulement viennent ensuite,
croissants, comme aujourd'hui ; le doc-comment de la fonction (`:1254`, « dans l'ordre de `CHIFFRES_DU_FORMULAIRE` »)
est récrit de même, ainsi que sa ligne « `supplies_per_rate`, `acquisitions` : un élément par clé `(box, category,
rate)` » (`:1257-1258`, les activités s'y ajoutent) et le doc-comment d'`est_nul` (`:1191`) ; `courant` et `precedent` ont la même méthode, le réglage changé étant refusé avant,
`settings_changed`). Test : rectificatif TDFN dont une vente d'activité est corrigée → delta de l'activité et du 200 ;
delta TDFN sans aucun des chiffres propres à la méthode effective (400, 405, 410, 420 ; le 205, qui figure à la liste TDFN de 86-5a1, y paraît à zéro comme tout chiffre de la méthode — corrigé à la revue de code P1, T1-L4) ; une activité dont le
taux net change → deux lignes (l'ancien taux, le nouveau).

**AC-4** (ex-AC-D4) — Dépôt (84-3a), dépôt effectif (« J'ai déposé »), réouverture et rectificatif (84-4a) d'une
période TDFN : servis **sans règle neuve** — création par le formulaire courant, XML de l'instantané
(`simpleTaxRateMethod`, type 1 ou 2), `settings_changed` inchangé (`depots_tva.rs:1369-1382`), recalcul au dépôt par
`delta_entre_instantanes`. Test e2e : créer, déposer, rouvrir, rectifier une période TDFN ; l'instantané porte
`method: "net_tax_rate"` ; le XML du rectificatif est de type 2 en `simpleTaxRateMethod` (la route `…/xml` de 86-5a1
AC-23, type 2).

**AC-5** (ex-AC-D5) — **Gel des écritures** (84-2) inchangé : les écritures des lignes d'activité, d'acquisition et de
415 d'un décompte TDFN déposé sont figées (`409 VAT_RETURN_FROZEN`), la période close pour la TVA (`409
VAT_PERIOD_FILED`) — par `journal_entry_id` des lignes d'instantané, sans changement. Test e2e : `PUT` d'une écriture
de vente d'activité d'une période TDFN déposée → `409 VAT_RETURN_FROZEN`. Un taux légal changé à une date d'une ligne
d'activité comptée n'est **plus** refusé (`rate_category = NULL`, 86-5a1 AC-19) ; il l'est toujours pour une
acquisition TDFN comptée (test des deux). *Ces refus de l'Epic 84 sont traversés tels quels : cette story ne les
retire pas, ne les élargit pas et n'en tire aucune garantie neuve ; ils deviendront des avertissements à l'epic de
suite des périodes déposées (décision du décideur TVA du 2026-12-17). Les tests de cet AC constatent l'état de la
release ; l'epic de suite les convertira.*

**AC-6** (ex-AC-D6) — Détail d'un dépôt (`depots_tva.rs:742`, `:868`) et lignes de l'instantané :
`suppliesPerActivity` rendu depuis `figures` (`f["suppliesPerActivity"]`, à défaut `[]` quand la méthode du décompte
est simple — l'instantané omet la clé vide —, omis quand elle est effective, C-5a2-2) ; `delta` du détail d'un
rectificatif porte `suppliesPerActivity` (AC-3) ; aucun autre changement de forme.

**AC-7** (ex-AC-D7) — **Brouillon périmé** (`409 VAT_RETURN_STALE`, `ecarts`, `depots_tva.rs:452`) : la boucle des
listes (`:471-488`) parcourt aussi `delta.supplies_per_activity`, sous `list: "suppliesPerActivity"` ; `EcartParTaux`
(`:213-222`) gagne `activity_id`, `activity_number`, `label` (`Option`, omis quand `None`), `category` devient
`Option<String>` (omis quand `None`) et `rate`, `snapshot_tax`, `ledger_tax` deviennent `Option<Decimal>` (`null`
quand le taux d'une activité manque, C-5a-26 ; toujours `Some` pour les deux listes existantes) : JSON effectif
inchangé à l'octet, test ; `pour_audit_commun` (`:332`) écrit les mêmes champs en snake_case (`rate`, `snapshot_tax`,
`ledger_tax` en chaîne ou `null` — l'appel `to_string()` de `:343-347` passe par l'`Option` —, les champs d'activité et
`category` omis quand `None` : l'audit d'un écart effectif inchangé, test). `est_vide` lit `rates` comme
avant. Test e2e : brouillon TDFN, vente d'activité ajoutée dans la période → `409 VAT_RETURN_STALE`, un élément
`rates[]` de `list: "suppliesPerActivity"` portant l'activité ; un taux net changé avant dépôt → un élément par taux ;
un taux net supprimé avant dépôt → **deux** éléments (clé `(activité, taux)`, AC-3) : l'ancien taux (`ledgerBase`
à 0, impôts présents des deux côtés) et le taux `null` (`snapshotBase` à 0, `snapshotTax` et `ledgerTax` `null` tous
deux).

### C. Le taux net changé après un dépôt (avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING`)

*Récrite le 2026-12-17 (décision du décideur TVA sur les périodes déposées) : le refus `409 VAT_NET_RATE_FROZEN` de la
version précédente n'est pas posé ; un taux net se modifie et se supprime toujours, et la route avertit.*

**AC-8** (ex-AC-F1) — `kesh-core` : `pub fn decompte_qui_compte_l_activite(instantanes: &[(i64, NaiveDate, NaiveDate,
InstantaneDecompte)], activity_id: i64) -> Option<(i64, NaiveDate, NaiveDate)>` (dans `vat_returns.rs`) : le premier
décompte (plus petite `period_start`, puis plus petit identifiant) dont `supplies_per_activity` porte l'activité. Pur,
testé (aucun, un, deux décomptes ; activité absente ; concordance annuelle comprise). Et la règle pure de
l'avertissement, à côté : `pub fn avertissement_taux_net_apres_depot(avant: Option<(&str /* method */, Decimal)>,
apres: Option<(&str, Decimal)>, compte: Option<(i64, NaiveDate, NaiveDate)>, year: i32) -> Option<AvertissementTauxNet>`
(le type rendu est l'énumération `AvertissementTauxNet` de `vat_activities.rs` (86-1a, AC-10 : `Copy`, une variante
`MethodeDifferente`, `code()` par `match`), à laquelle cette story ajoute la variante `ChangeApresDepot { year,
vat_return_id, period_start, period_end }` et son bras `VAT_NET_RATE_CHANGED_AFTER_FILING` de `code()` — une seule
forme, le code écrit une seule fois ; la route en tire `{ code, params }` comme pour `MethodeDifferente` ; noms à
recontrôler à T0) : rend l'avertissement
`VAT_NET_RATE_CHANGED_AFTER_FILING` (`params` `{ year, vatReturnId, periodStart, periodEnd }`, dates ISO) si et
seulement si `compte` est `Some` **et** que le taux change — `avant` et `apres` diffèrent par la `method` ou par le
`rate` normalisé (`7.80` = `7.8`), l'un des deux pouvant manquer (création, suppression). Testé : rate changé, method
changée, création, suppression → avertit ; rate identique (`7.8` contre `7.80`) ou aucun décompte qui compte →
rien.

**AC-9** (ex-AC-F2) — `kesh-db` : `vat_returns::filed_snapshots_of_year_in_tx(tx, company_id, year)` (statut `filed`
seul, dans le SQL ; `company_id` filtré ; **lecture simple, sans `LOCK IN SHARE MODE`** — un avertissement n'a rien à
protéger, et la route tient déjà la sentinelle de société, C-5a2-6 ; mêmes `COLONNES` que `list_by_year_on` `:726`, qu'il
ne réemploie pas parce qu'elle ne filtre pas le statut) rend des `VatReturnRecord` dont l'instantané se relit par
`VatReturnRecord::instantane()` (`entities/vat_return.rs:108` ; erreur de lecture → `DbError::Invariant`, aucune
seconde lecture de `figures`). **Aucune variante de `DbError`, aucune garde dans les dépôts** `vat_net_rates` ni
`vat_activities` (ils restent ceux de 86-1a ; leur commentaire de module : AC-10). Branchement dans les routes de 86-1b (`routes/vat_activities.rs`), dans
la transaction, sous la sentinelle de société déjà prise :
- `PUT …/net-rates/{year}` : après la lecture « avant » (`find_for_activity_year`, déjà faite pour l'audit) et
  l'écriture (`upsert_in_tx`), si la `method` ou le `rate` changent (AC-8), lire `filed_snapshots_of_year_in_tx`, puis
  `decompte_qui_compte_l_activite` et `avertissement_taux_net_apres_depot` ; l'avertissement s'ajoute aux `warnings` de
  la réponse (après `VAT_NET_RATE_METHOD_MISMATCH` quand les deux sont rendus) et de l'audit `vat_net_rate.set`
  (86-1b AC-8, qui porte déjà `warnings`) ; réponse `200` ou `201` comme sans avertissement ;
- `DELETE …/net-rates/{year}` : même lecture ; le taux se supprime, la réponse reste `204` sans corps (contrat de 86-1b
  inchangé, C-5a2-5), l'avertissement va à l'audit `vat_net_rate.deleted` sous une clé `warnings` (ajoutée à la forme
  de 86-1b AC-8 ; absente quand il n'y a rien) ;
- `DELETE /vat-activities/{id}` : **aucune lecture** — une activité qu'un décompte déposé compte porte un code employé
  (un code employé ne change plus d'activité, 86-1b), donc sa suppression est déjà refusée `409 VAT_ACTIVITY_IN_USE`,
  refus d'emploi sans rapport avec les périodes déposées ;
- l'import d'installation de la sauvegarde remplace tout, hors avertissement (C-5a2-3).
Le décompte déposé n'est jamais touché : ni son statut, ni son instantané (`figures`, lignes), ni sa `version`.

**AC-10** (ex-AC-F3) — `kesh-api` : **aucun refus ni mappage neuf**. Le code `VAT_NET_RATE_CHANGED_AFTER_FILING` est
écrit une seule fois, au bras `ChangeApresDepot` de `AvertissementTauxNet::code()` (AC-8), à côté de celui de
`VAT_NET_RATE_METHOD_MISMATCH` (`kesh-core/src/accounting/vat_activities.rs:181` de 86-1a, un littéral du `match`, non
une constante ; aucun second littéral, la route le tire de `code()`) ;
`vat_freeze_details` (`errors.rs:3220`), `vat_freeze_message` (`:3264`) et le mappage des refus de 84-2 (`:8977`) **ne
changent pas** (les refus de 84-2 restent tels quels jusqu'à l'epic de suite ; lignes relevées à `4e93e7a1a`, section
« Reprise de l'Epic 85 »). Contrôle : `grep -rn 'VAT_NET_RATE_FROZEN\|VatNetRateFrozen\|vat-net-rate-frozen' crates
frontend docs` ne rend rien. Le doc-comment de module de 86-1a `crates/kesh-db/src/repositories/vat_net_rates.rs:14-15`
(« Story 86-5a2 y ajoutera la garde de gel (`VAT_NET_RATE_FROZEN`), et à rien d'autre »), que le grep rend aujourd'hui
dans le worktree de 86-1a, **est corrigé par la story 86-1a dans son lot** (décision du coordinateur) ; T0 recontrôle le
grep sur la branche, et T6 ne récrit ce commentaire (« aucune garde : un taux net modifié après un dépôt avertit depuis
les routes, 86-5a2 ») que s'il y demeure — une ligne de commentaire, aucun changement de code.

**AC-11** (ex-AC-F4) — Tests `kesh-db` (`filed_snapshots_of_year_in_tx` : un `mod` neuf dans le fichier de tests du
dépôt `vat_returns` de 84-1, relevé à T0 ; helpers de dépôt et de réouverture de 84-2 réemployés) : rend les décomptes
`filed` de l'année et de la société seulement — ni `reopened`, ni `superseded`, ni `draft`, ni une autre année, ni une
autre société. Tests e2e (fichier des routes des taux nets de 86-1b, relevé à T0 ; montage du décompte TDFN déposé de
`tests/common/tdfn.rs`), par HTTP :
- `PUT …/net-rates/{year}` qui change le `rate` d'une activité comptée par un décompte déposé → **`200`** (jamais
  `409`), `warnings` porte `VAT_NET_RATE_CHANGED_AFTER_FILING` avec `{ year, vatReturnId, periodStart, periodEnd }` ;
  `GET …/net-rates` rend le taux neuf ; le détail du décompte déposé (`GET /vat-returns/{id}`) est identique à
  l'octet avant et après (`figures`, `suppliesPerActivity`, `version`, statut) ; l'audit `vat_net_rate.set` porte
  l'avertissement ;
- de même pour un changement de `method`, et pour la recréation d'un taux supprimé (`201`) ;
- `DELETE …/net-rates/{year}` du même taux → `204`, taux supprimé, audit `vat_net_rate.deleted` avec `warnings` ;
- **aucun avertissement** : changement de `own_rate`, de `granted_on` ou d'`afc_reference` seul ; même taux renvoyé
  (`"7.8"` contre `"7.80"`) ; décompte `reopened`, `superseded` (sa version `filed` remplaçante ne compte plus
  l'activité) ou `draft` ; autre année ; autre société (multi-société) ;
- **aucun refus** dans aucun de ces cas (assertion explicite : aucun `409`).

### D. Le contrat, les textes, l'écran des activités

**AC-12** (ex-AC-G5, partie dépôts) — `docs/api-external.md` : les dépôts (`:3014-3051` dont `:3026`, `:3043` à `4e93e7a1a` ; `:2663-2700` à `e839c4990`),
le brouillon périmé (`:3077-3079` : `rates[]` de `list: "suppliesPerActivity"`, `category`, `rate` et impôts
facultatifs), le delta d'un rectificatif (`:3200-3205` : `suppliesPerActivity`), la concordance annuelle (`:3231-3246` :
liste des motifs `:3234`, TDFN servie, `suppliesPerActivity`) ; à la section des taux nets écrite par 86-1b,
l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` (quand il est rendu, ses `params`, le taux écrit quand même, le
décompte déposé non recalculé, l'audit du `DELETE`, et la phrase « jamais refusé pour ce motif ») ; **aucune ligne
neuve au tableau des erreurs** ; lignes recontrôlées à T0 par `grep -n
'method_not_served\|suppliesPerRate' docs/api-external.md` ; chaque changement marqué ⚠️ et « *depuis la release de l'Epic 86* » ; la partie dépôts, delta, brouillon périmé et
concordance annuelle s'écrit au temps 1 (T3, avec le code qu'elle décrit), celle de l'avertissement au temps 2
(T8). Le formulaire,
la concordance de période, le XML, `method_not_served` et les avertissements sont décrits par 86-5a1 AC-28.

**AC-13** (ex-AC-G6, partie gel, récrite le 2026-12-17) — **Aucune clé de message serveur** (l'avertissement n'a pas
de message serveur, comme `VAT_NET_RATE_METHOD_MISMATCH` : l'écran le rédige) ; `textes_coherents.rs` n'est pas
touché. Clé de l'écran `vat-activities-warning-net-rate-changed-after-filing` (quatre locales,
`crates/kesh-i18n/locales/*/messages.ftl`, bloc de la story ; variable `{ $year }` seule — celle que lit `warningText`
de 86-2 —, aucun taux ni date : C-0-21) ; texte fr : « Année { $year } : un décompte déposé compte déjà ce taux. Il
reste tel que déposé ; l'écart se reprend par un rectificatif ou à la concordance annuelle. » ; `lint-i18n-ownership`
vert ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` recompté. Les trois titres d'avertissement sont à
86-5a1 AC-29.

**AC-14** (ex-AC-G7, récrite le 2026-12-17) — **L'avis du taux net changé après un dépôt, à l'écran des activités**
(attente D-3 de 86-2, qui attendait un refus) : entrée `VAT_NET_RATE_CHANGED_AFTER_FILING` dans
`VAT_ACTIVITIES_WARNING_LABELS` (`frontend/src/lib/features/vat-activities/`, table de 86-2, **à la forme imposée de
G28** : une entrée par ligne, clé littérale, aucun commentaire dans le bloc ; clé `vat-activities-warning-net-rate-changed-after-filing`,
AC-13) ; **aucune entrée** à `VAT_ACTIVITIES_REFUSAL_LABELS`. L'avis passe par l'étape d'information du panneau du taux
que 86-2 montre après un `PUT` qui rend un avertissement (AC-7 de 86-2 : *Fermer*, l'enregistrement est déjà fait) ;
aucun bouton ni geste neuf. Le test des tables `vat-activities-labels.test.ts` fige le code et sa clé ; un Vitest du
panneau : réponse `PUT` qui porte l'avertissement → étape d'information avec le texte (année lue des `params`), taux
affiché dans la liste ; aucun message de refus. Le `DELETE` (`204`, sans corps) n'affiche rien de neuf (C-5a2-5).
Contrôle visible modifié (un avis du panneau du taux net, panneau de la page depuis la règle d'interface du 10.12,
C-0-22 ; à T0, relire la forme que 86-2 a livrée) : **une capture** du panneau montrant l'avis après un changement de
taux, sur une base de démonstration (décompte TDFN déposé par l'API), au Dev Agent Record et au prompt de revue.

### E. Le manuel (FR, `.tex` seulement)

**AC-15** (ex-AC-H1, partie dépôts) — `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:646` (`:641` à
`e839c4990` ; une année
TDFN se dépose ; le taux net d'une année déposée reste modifiable : Kesh avertit, le décompte déposé reste tel que
déposé, l'écart se reprend par un rectificatif ou à la concordance annuelle — jamais de refus pour ce motif ; avant
2025, le fichier n'est pas
produit, Q-5a-6 ; en TDFN, la ligne de base d'une correction porte le **montant** de la correction, compté au 415 —
un montant d'impôt qui augmente le montant à payer, établi par la recherche du 17.12 (Q-5a-1) ; le libellé du
formulaire vise la reprise dans la procédure de déclaration (art. 38), et Kesh y compte toute correction TDFN, le
formulaire n'ayant pas d'autre chiffre de correction — et ne se compte plus si l'année repasse en méthode effective,
Q-5a-8 ; le numéro des lignes « anciens taux (jusqu'au 31.12.2023) » du formulaire TDFN n'est pas établi : Kesh range
les prestations aux codes techniques `T0011` à `T0020` au chiffre 323 avec les autres activités, Q-5a-2).
`docs/manual/fr/chapitres/administration/conformite-legale-suisse.tex`, la puce d'étiquette `% R235` (`:134` à
`4e93e7a1a` ; la phrase « la méthode effective est seule supportée » de `:57`, citée jusqu'ici, a disparu à la
réécriture du chapitre) : « Kesh établit le décompte de l'AFC selon la méthode effective et les contre-prestations
convenues … Il ne gère ni le taux de la dette fiscale nette, ni les taux forfaitaires, ni les contre-prestations
reçues » → le décompte et ses dépôts sont établis en méthode effective et en TDFN, contre-prestations convenues ; le
taux forfaitaire (epic de suite, ex-86-6) et les contre-prestations reçues (Epic 87) ne sont pas servis ; l'étiquette
`% R235` est gardée. La puce `% R060` de `presentation-de-kesh.tex` et `mise-a-jour-de-kesh.tex:86` sont à 86-9
(AC-11), qui vérifie celle-ci. Les lignes du chapitre utilisateur `:532`, `:558`, `:560`, `:564` sont à 86-5a1 AC-30 ; la description de l'écran du formulaire TDFN est la
86-5b. PDF non régénéré.

## Tâches

- [ ] **T0 — Étape 0** : recontrôler chaque ligne citée ; lire les fiches 86-5a1 (dans son dernier état, et le code
  qu'elle a livré), 86-1a, 86-1b, 86-2, 86-5b (et, statut `moved`, ex-86-6, ex-86-7 et ex-86-8) et la tête des
  Epics 84 et 85 reprise par la branche (C-0-1) ; vérifier les noms de la section « Dépendances » ; écrire au Change
  Log les écarts et leur traitement.
Deux temps ordonnés (C-5a2-1, dérogation C-0-15), chacun avec son commit, sa revue de code complète et son gate ; le
second ne s'ouvre qu'une fois le premier relu.

- **Temps 1 — Les dépôts en TDFN** (AC-1 à AC-7 ; `kesh-core/accounting`, `kesh-api/services`) :
  - [ ] **T1 — Tests d'abord** (rougissent sans le code) : AC-1 (somme, comparaison, delta, sans différence), AC-3.
  - [ ] **T2 — `kesh-core`** : AC-3, AC-1 (`vat_returns.rs`, `vat_annual.rs`).
  - [ ] **T3 — `kesh-api`** : AC-1, AC-4, AC-6, AC-7 (`depots_tva.rs`, `concordance_annuelle.rs`) ; AC-12, partie
    dépôts (`docs/api-external.md`).
  - [ ] **T4 — e2e** : montage du décompte TDFN déposé (C-5a-24, dans `tests/common/tdfn.rs` de 86-5a1) ; AC-1, AC-2,
    AC-4, AC-5, AC-7 ; mutations M8, M12, M15, M17 ; gate du temps 1 (nextest complète, E2E partiel sans objet : aucun
    écran) ; commit, revue.
- **Temps 2 — Le taux net changé après un dépôt** (AC-8 à AC-15 ; `kesh-core`, `kesh-db`, `kesh-api/routes`,
  `kesh-i18n`, frontend) :
  - [ ] **T5 — Tests d'abord** : AC-8, AC-11.
  - [ ] **T6 — `kesh-core` et `kesh-db`** : AC-8 (`vat_returns.rs` et la variante de `vat_activities.rs` de `kesh-core`),
    AC-9 (`repositories/vat_returns.rs`), AC-10 (commentaire de `repositories/vat_net_rates.rs`, corrigé par 86-1a : récrit ici seulement s'il demeure) ;
    **gate complet** (règle `kesh-db`).
  - [ ] **T7 — `kesh-api`, e2e** : AC-9 (branchement dans `routes/vat_activities.rs`), AC-10, AC-11 ; mutation M7.
  - [ ] **T8 — textes et écran des activités** : AC-12 (avertissement à la section des taux nets), AC-13, AC-14
    (libellé, test des tables, Vitest du panneau, capture), AC-15 ; garde G33 verte.
  - [ ] **T9 — gates** (§ Dev Notes) ; Change Log, File List, notes de version.

## Dev Notes

### Ce que cette story ne fait pas

- Ni le calcul du formulaire TDFN, ni la concordance de période, ni le XML, ni l'instantané lui-même (86-5a1).
- Ni l'écran du formulaire TDFN, ni son PDF, ni son CSV (86-5b) ; ni le taux forfaitaire (non servi à la sortie de
  l'Epic 86 : ex-86-6, epic de suite) ; ni l'écriture de décompte (ex-86-7, epic « Comptabiliser et payer ») ; ni les
  transitions de méthode (ex-86-8, Epic 87).
- Ni migration, ni route neuve, ni action d'audit neuve.
- Ni la conversion en avertissements des refus de l'Epic 84 liés aux périodes déposées (`VAT_RETURN_FROZEN`,
  `VAT_PERIOD_FILED`, `VAT_RATE_FROZEN`), ni la reprise des écarts au décompte suivant de la même année : epic de suite
  des périodes déposées (décision du décideur TVA du 2026-12-17). Cette story ne les retire pas, ne les élargit pas et
  ne s'appuie sur eux pour aucune garantie neuve.
- Rien des chemins de documents de l'Epic 85 (`service_documents_codes`, diminutions codées, pied, PDF des factures,
  repli du rappel) : les dépôts lisent l'instantané du formulaire de 86-5a1, qui ne lit que les lignes codées.

### Pièges

- **`CHIFFRES_DU_FORMULAIRE` itéré en dur** : `somme_des_instantanes` (`vat_annual.rs:422`) rendrait dix-neuf chiffres
  pour une somme TDFN, et l'ordre du delta (`vat_returns.rs:1273-1284`) de même ; tous deux passent par
  `chiffres_de_la_methode` (86-5a1, inventaire classe 2).
- **JSON effectif du brouillon périmé** : `category`, `rate`, `snapshot_tax` et `ledger_tax` deviennent `Option`,
  toujours `Some` pour les listes existantes ; les champs neufs sont omis quand vides ; un test compare l'octet, de la
  réponse et de l'audit (AC-7).
- **Données jamais vues par l'Epic 84** (commun avec 86-5a1) : un instantané TDFN porte `rate_category = NULL` sur les
  lignes d'activité ; `counted_line_in_rate_range_in_tx` (`vat_returns.rs:1103`) filtre par égalité de catégorie et
  les ignore donc — voulu (AC-5).
- **Ordre des verrous** : l'avertissement du taux net lit `vat_returns` (lecture simple, sans verrou, C-5a2-6) sous la
  sentinelle de société que prennent déjà les routes de 86-1b et le dépôt (C-0-8 de l'Epic 84 : société → … →
  `vat_returns`) ; aucun verrou neuf.
- **Un avertissement, pas un refus** : la tentation est de réemployer `VatRateFrozen`, `vat_freeze_details` et
  `vat_freeze_message` par symétrie ; c'est exactement ce que la décision du 2026-12-17 écarte. Rien de 84-2 ne change,
  rien ne rend `409` (M7). *Relevé gardé pour mémoire (il servait à la variante `VatNetRateFrozen`, retirée) :* sites
  de `VatRateFrozen` par `grep -rn 'VatRateFrozen' crates` (relevé à la validation P2, hors
  tests : trois dans `kesh-api/src/errors.rs` — `:2892` détails, `:2958` message, `:8455` mappage —, deux dans
  `kesh-db/src/errors.rs` — `:2899` variante, `:3534` code —, un dans `vat_recoding.rs:1208`, et le site qui lève,
  `vat_rates.rs:672` ; **à `4e93e7a1a`** : `kesh-api/src/errors.rs:3242`, `:3308`, `:8977`, `kesh-db/src/errors.rs:3105`,
  `:3746`, `vat_recoding.rs:1212`, `vat_rates.rs:672`, sept sites, aucun neuf).
- **Delta et somme : l'ordre et la clé** : un seul tri `ordonner_par_activite` et une clé au taux **normalisé**
  (AC-3) ; deux écritures de l'ordre ou un taux non normalisé font rougir l'octet du JSON.
- **Instantané sans taux** : la concordance annuelle tire l'instantané du grand livre sans filtrer les avertissements
  bloquants ; les champs facultatifs (86-5a1 AC-18, C-5a-27) évitent le `500` (AC-2) ; un dépôt ne passe jamais
  l'instantané sans taux ; l'avertissement (AC-8) ne lit que la présence de l'activité, non son taux.
- **Le décompte déposé ne se recalcule pas** : un taux net changé après le dépôt ne touche ni `figures`, ni les lignes
  d'instantané, ni la `version` du décompte (test AC-11, octet du détail) ; un brouillon de la même année, lui, devient
  périmé comme pour toute écriture changée (`409 VAT_RETURN_STALE`, AC-7 — règle existante de 84-3a, inchangée).

### Tests prescrits

- **`kesh-core`** (`vat_returns_tests.rs`, `vat_annual_tests.rs`) : AC-1 (somme, comparaison, delta, sans
  différence), AC-3, AC-8.
- **`kesh-db`** : AC-11 (`filed_snapshots_of_year_in_tx`, `mod` neuf dans le fichier de tests du dépôt `vat_returns`).
- **`kesh-api`** : e2e `vat_returns_e2e.rs` et `vat_returns_corrections_e2e.rs` (AC-4, AC-6, XML type 2),
  `vat_annual_e2e.rs` (AC-1, AC-2), `vat_return_freezes_e2e.rs` (AC-5 seul), e2e des routes des taux nets de 86-1b
  (AC-11), brouillon périmé (AC-2 brouillon refusé, AC-7 ; fichier des écarts de 84-3a recontrôlé à T0) ; garde G33.
- **Frontend** (AC-14) : `vat-activities-labels.test.ts`, Vitest du panneau du taux ; `i18n-keys.test.ts` (AC-13).

### Mutations prescrites (chacune rougit au moins un test nommé au Change Log)

Numéros d'origine gardés ; les autres sont à 86-5a1 ; M12 et M17 sont **communes** (le test de 86-5a1 et celui de
cette story rougissent tous deux).

| # | Mutation | Doit rougir |
|---|---|---|
| M7 | avertissement retiré du `PUT` (ou du `DELETE`) ; ou lit aussi `reopened` ; ou avertit aussi sur `own_rate` seul ; ou rend un `409` au lieu d'écrire | AC-11 (et AC-8) |
| M8 | `somme_des_instantanes` ignore les activités | AC-1 |
| M12 | `rate_category` gardé sur les lignes d'activité de l'instantané (commune) | AC-5 ; et 86-5a1 AC-19 |
| M15 | `ecarts` ignore `delta.supplies_per_activity` | AC-7 |
| M17 | `instantane_du_formulaire` rejette une activité sans taux (taux obligatoire) (commune) | AC-2 (e2e de la concordance annuelle, `200`, non `500`) ; et 86-5a1 AC-18 |

### Inventaire des sites non résolus

**Classe 1 — un site qui traite les lignes par taux (`supplies_per_rate`) et oublie les activités** (inventaire
complet et clos à la fiche 86-5a1, 26 sites à e839c4990, `grep -rn 'supplies_per_rate' crates --include=*.rs` hors
tests). Sites résolus par cette story :

| Site | Résolution |
|---|---|
| `vat_returns.rs:1185, :1196, :1257, :1304` (delta) | AC-3 |
| `vat_annual.rs:352, :443, :662, :1080` | AC-1 |
| `depots_tva.rs:472` (brouillon périmé, `ecarts`) | AC-7 |
| `depots_tva.rs:742, :868` (détail) | AC-6 |
| `concordance_annuelle.rs:917` | AC-1 |

Les autres sites sont résolus par 86-5a1 ou y sont des angles morts assumés (86-5b).

**Classe 2 — un site qui itère `CHIFFRES_DU_FORMULAIRE`** : `vat_annual.rs:422` → `chiffres_de_la_methode` (AC-1) ;
`vat_returns.rs:1273-1284` (ordre du delta) → idem (AC-3) ; les autres sites : 86-5a1.

**Classe 5 — un chemin d'écriture d'un taux net qui échappe à l'avertissement** : ensemble clos de l'inventaire de
86-1a — `vat_net_rates::upsert_in_tx` (appelé par le `PUT …/net-rates/{year}` : avertit), `vat_net_rates::delete_in_tx`
(appelé par le `DELETE …/net-rates/{year}` : avertit à l'audit), `vat_activities::delete_in_tx` (appelé par le `DELETE`
d'une activité : sans objet, une activité comptée est employée et refusée `409 VAT_ACTIVITY_IN_USE`, AC-9) ;
inventaire recompté à T0 par `grep -rn 'vat_net_rates::\(upsert_in_tx\|delete_in_tx\)\|vat_activities::delete_in_tx'
crates/kesh-api/src` (tout appelant hors de ces trois routes est un finding), **hors** l'import d'installation
(`backup.rs`, remplacement complet de la base, exempté et écrit comme tel, C-5a2-3) et le vidage des bases de test.

### Dérogation à la règle de splitting (C-0-15, C-0-18)

**Dérogation rétablie** (validation P1 : la version précédente comptait cinq modules par crate ; le décompte se fait
**par module métier**, § *Règle de splitting préventif*). La story touche : `kesh-core/accounting` (`vat_returns.rs`,
`vat_annual.rs`), `kesh-db/repositories` (`vat_returns.rs`), `kesh-api/services` (`depots_tva.rs`,
`concordance_annuelle.rs`), `kesh-api/routes` (`vat_activities.rs`), `kesh-i18n`, `frontend/src/lib/features/vat-activities`
— **plus de cinq** (la décision du 2026-12-17 retire `vat_net_rates.rs`, `vat_activities.rs`, `vat_recoding.rs` et les
deux `errors.rs`, et ajoute la route). Motif : borne de dix
stories de l'epic (C-0-15), aucune story ne sortant plus (C-0-18). Contreparties : (1) développement en **deux temps
ordonnés** (T1–T4 puis T5–T9, § Tâches), chacun avec son commit, sa revue de code complète et son gate ; le temps 1
(dépôts en TDFN) ne touche ni `kesh-db` ni l'écran, le temps 2 (taux net changé après un dépôt) ne touche ni les services de dépôt ni
la concordance annuelle ; (2) découpage rétabli si une passe voit un défaut **recyclé** (signal déclaré au Project
Lead). *Signal de la validation P1* : déclaré, non recyclé (défaut de la fiche d'origine) ; aucune story ne sort.

### Audit, RBAC, multi-société, captures

- **Audit** : aucune action neuve ; les audits des dépôts (`vat_return.*`) inchangés (`pour_audit_commun` écrit les
  champs neufs du brouillon périmé, AC-7) ; l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` est retenu dans
  `warnings` de `vat_net_rate.set` (forme existante de 86-1b) et de `vat_net_rate.deleted` (clé ajoutée, AC-9 ; test
  AC-11).
- **RBAC** : aucune route neuve ; exigences existantes (`EXIGENCE_DEPOSER`, `EXIGENCE_LIRE_DEPOT`) ; écritures des
  taux nets : Administrateur (86-1b).
- **Multi-société** : instantanés lus pour `acces.company_id()` (et `company_id` filtré dans
  `filed_snapshots_of_year_in_tx`) ; test AC-11.
- **Captures** : une seule, l'avis `VAT_NET_RATE_CHANGED_AFTER_FILING` au panneau du taux net (AC-14).

### Gates prescrits (au développement, non lancés à la préparation)

- La story touche `crates/kesh-db/` (dépôts) : **nextest complète, sans ciblage**, au dernier commit de code (et
  pendant la boucle dès qu'un patch touche un dépôt) ; base de gate remise à zéro avant.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`.
- Gate frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`).
- **E2E partiel** : la spec de l'écran des activités de 86-2 si AC-14 la touche.
- `scripts/gate-ci.sh` et E2E complet : fin d'epic.

### Références

- Conception : § 1.4, § 4, § 6.1, § 12 *TVA-6*. Registre : C-0-1, C-0-5, C-0-11, C-0-15, C-0-18, C-0-19.
- Fiches : `84-1` (instantané, C-1-1, C-1-5), `84-2` (AC-9, `VAT_RATE_FROZEN`), `84-3a`, `84-4a`, `84-5` ; 86-1a,
  86-1b, 86-2, 86-5a1, 86-5b ; ex-86-6, ex-86-7 et ex-86-8 (sorties de l'epic, C-0-16, C-0-17, C-0-18).

## Dépendances (à recontrôler à la validation et à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| D-0 | **86-5a1** | Tout ce qu'elle livre : motif levé pour la TDFN ; `chiffres_de_la_methode`, `variante_simple`, `CHIFFRE_PAR_ACTIVITE`, `LigneParActivite`, `totaux_simples` ; instantané `supplies_per_activity` (`rate`, `ownRate`, `tax` facultatifs) et ses lignes (`amount = 0`, `rate_category = None`) ; XML `simpleTaxRateMethod` depuis l'instantané ; titres des avertissements ; montages `tests/common/tdfn.rs` ; conversions des tests `method_not_served` des dépôts et de la concordance annuelle (service seul). |
| D-1 | **86-1a** (domaine, dépôts) et **86-1b** (routes) | De 86-1a : `VatNetRate` (`activity_id`, `year`, `method()`, `rate`, `own_rate`) ; écritures `vat_net_rates::upsert_in_tx`, `delete_in_tx`, `vat_activities::delete_in_tx` sous la sentinelle de société (inchangées) ; la forme des avertissements de `avertissements_taux_net` (AC-10 de 86-1a). De **86-1b** : les routes `PUT`/`DELETE …/net-rates/{year}` (réponse `{ netRate, warnings }`, lecture « avant » sous le verrou, audit `vat_net_rate.set` avec `warnings`), où l'avertissement AC-9 se branche, et que les e2e d'AC-11 appellent ; `DELETE /vat-activities/{id}` et son refus `409 VAT_ACTIVITY_IN_USE`. Aucun mappage d'erreur. |
| D-4 | **86-5b** | Ce qu'elle attend des dépôts et de la concordance annuelle : `suppliesPerActivity` de la concordance annuelle et du delta (`box`, `label`, C-5a-26), écarts du brouillon périmé sous `list: "suppliesPerActivity"` (AC-7). Écarts de forme signalés à l'orchestrateur à la validation P1 de l'ex-86-5a. |
| D-5 | **ex-86-6** (epic de suite des taux forfaitaires, fiche `moved`) | L'avertissement du taux net changé après un dépôt vaut pour toute méthode de taux, `flat_rate` compris : l'epic de suite le réemploiera sans reprise. |
| D-6 | **ex-86-7** (epic « Comptabiliser et payer », fiche `moved`) | Montages TDFN réutilisables, dont le décompte déposé (C-5a-24, commun avec 86-5a1). |
| D-8 | **Epic 84** | 84-6a, 84-6b, 84-7 terminées quand la branche reprend la tête de l'Epic 84 : lignes citées recontrôlées (dépôts, pièces, concordance annuelle) ; aucune attente neuve. |
| D-10 | **Epic 87** | TDFN + reçu reste `consideration_not_served` (C-0-11) ; Q-5a-8 signalée à ex-86-8. |
| D-11 | **86-2** | Table `VAT_ACTIVITIES_WARNING_LABELS` et son test `vat-activities-labels.test.ts` (sa D-3 attend de cette story le libellé de l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING`, AC-14) ; panneau du taux net et son étape d'information après un `PUT` qui rend un avertissement (AC-7 de 86-2), qui affiche l'avis. |

(Les références D-2, D-3, D-7 et D-9 de l'ex-86-5a sont des attentes de 86-5a1 ; les numéros d'origine sont gardés.)

## Choix autonomes et questions produit

Numéros d'origine gardés (ex-86-5a). Propres à cette story : C-5a-14, C-5a-15, C-5a2-1 à C-5a2-4 (validation P1), Q-5a2-1 (validation P2) et C-5a2-5, C-5a2-6 (décision du décideur TVA du 2026-12-17), en fin de section. **Communs** avec 86-5a1 (recopiés,
dit ici et là) : C-5a-13, C-5a-24, C-5a-26, C-5a-27. Les autres choix et toutes les questions (Q-5a-1 à Q-5a-10) sont
dans 86-5a1 ; cette story en écrit l'effet au manuel (Q-5a-1, Q-5a-2, Q-5a-6, Q-5a-8 : AC-15). Q-5a-4 (acquisitions au
taux légal, net, sans déduction) est une décision du décideur TVA, non plus « à confirmer ».

- **C-5a-13** (commun avec 86-5a1) — `rate_category = NULL` sur les lignes d'instantané d'un code d'activité :
  `VAT_RATE_FROZEN` ne gèle pas un taux légal qui ne fait aucun chiffre TDFN (acquisitions TDFN gelées comme avant).
  Posé par 86-5a1 (AC-19), son effet sur le gel est testé ici (AC-5). Alternative : sur-gel accepté (contraire à
  « refuser seulement l'impossible »).
- **C-5a-14** — `VAT_NET_RATE_FROZEN` lu par valeur dans les instantanés déposés de l'année (aucune migration, aucune
  relecture de `vat_codes`, C-1-1 de l'Epic 84) ; gèlent `rate` et `method`, et la suppression ; `own_rate`,
  `granted_on`, `afc_reference` restent libres. *(Annoté le 2026-12-17, décision du décideur TVA sur les périodes
  déposées : le refus n'est plus posé ; la lecture par valeur, le déclencheur (`rate`, `method`, suppression) et la
  liberté d'`own_rate`, `granted_on`, `afc_reference` valent désormais pour l'avertissement
  `VAT_NET_RATE_CHANGED_AFTER_FILING`, AC-8, AC-9.)*
- **C-5a-15** — Aucun champ `edit_permission` ni « figé » sur les taux nets : non pertinent (ce ne sont pas des
  écritures ; le `409` suffit). Son libellé à l'écran des activités est ajouté ici (AC-14), comme 86-2 l'attend (D-3
  de 86-2). *(Amendé à la validation P1 de l'ex-86-5a : la fiche renvoyait au traitement générique de 86-2.)*
  *(Annoté le 2026-12-17 : aucun `409` ; le libellé ajouté ici est celui de l'avertissement, à
  `VAT_ACTIVITIES_WARNING_LABELS`, AC-14 ; toujours aucun champ « figé ».)*
- **C-5a-24** (commun avec 86-5a1) — Montages TDFN réutilisables par l'epic de suite des taux forfaitaires (ex-86-6)
  et par l'epic « Comptabiliser et payer » (ex-86-7) : `crates/kesh-api/tests/common/tdfn.rs` (année TDFN, activités,
  taux nets, ventes d'activité — 86-5a1 ; décompte déposé — ici), déclaré dans `tests/common/mod.rs`.
- **C-5a-26** (validation P1 ; commun avec 86-5a1) — Formes alignées sur ce que 86-5b attend quand c'est sans coût :
  `box` sur les lignes par activité du formulaire, de l'instantané (86-5a1), du delta et de la concordance annuelle
  (ici) ; `label` sur le delta ; `rate`, `ownRate`, `tax` à `null` quand le taux manque ; écarts du brouillon périmé
  sous `list: "suppliesPerActivity"` (AC-7). Non repris : le numéro et le libellé de l'activité recopiés sur chaque
  avertissement, les noms `year`/`rateMethod` ; `suppliesPerActivity` et `activityId` omis plutôt que `null`/vides en
  effective (JSON effectif identique à l'octet). Réversible avant développement.
- **C-5a-27** (validation P2 ; commun avec 86-5a1) — Dans l'instantané (86-5a1 AC-18), le delta (AC-3) et la
  concordance annuelle (AC-1), `rate`, `ownRate` et `tax` d'une activité sont **facultatifs** (`null` quand aucun taux
  net de l'année n'est de la méthode), comme au formulaire : l'instantané se tire aussi du grand livre par la
  concordance annuelle, qui ne filtre aucun avertissement bloquant ; un taux obligatoire y aurait rendu un `500` sur
  une lecture (test AC-2). Le dépôt, lui, ne passe jamais l'instantané sans taux (XML d'essai refusé). Alternative :
  refuser la concordance annuelle d'une année dont une activité n'a pas de taux (refus que ni la conception ni
  l'Epic 84 ne posent). Réversible avant développement. *(Précisé à la validation P2 de 86-5a2 : dans le delta et la
  réponse de la concordance annuelle, les champs facultatifs sont `rate` et les trois impôts — `previousTax`,
  `currentTax`, `deltaTax` ; `filedTax`, `ledgerTax`, `deltaTax` —, ni `ownRate` ni `tax`, AC-1, AC-3.)*

- **C-5a2-1** (validation P1) — **Dérogation de splitting rétablie**, deux temps ordonnés (T1–T4 : AC-1 à AC-7 ; T5–T9 :
  AC-8 à AC-15), motif C-0-15 ; le décompte par crate (cinq) était faux au regard de la règle par module métier.
  Alternative : découper maintenant (écartée par C-0-18). Réversible : oui.
- **C-5a2-2** (validation P1) — **Présence de `suppliesPerActivity`** : omise en méthode effective, présente (même `[]`)
  dès que la méthode est simple, pour le détail d'un dépôt et la concordance annuelle (la méthode est connue) ;
  omise quand vide dans l'instantané et dans `DeltaDecompte` (`skip_serializing_if`), le client lisant l'absence comme
  `[]` (86-5b la type facultative, AC-15). Motif : JSON effectif identique à l'octet (C-5a-26). Alternative : toujours
  présente (change le JSON effectif). Réversible avant développement.
- **C-5a2-3** (validation P1) — **L'import d'installation n'est pas un chemin gardé** de `vat_net_rates` : il remplace la
  base entière (comme pour les taux légaux de 84-2), l'inventaire de la classe 5 le nomme comme exemption. Alternative :
  refuser l'import — absurde. Réversible : oui.
- **C-5a2-4** (validation P1) — **Delta et somme par activité** : clé `(activity_id, rate normalisé)` ; impôts `Option`
  (`None` si et seulement si le taux l'est) ; `own_rate` absent du delta (`None` à la conversion en instantané) ; tri
  unique `ordonner_par_activite`. Alternative : clé sans taux (perdrait « un élément par taux » d'un taux net changé,
  AC-7). Réversible avant développement.
- **Q-5a2-1** (validation P2) — **La concordance annuelle ne bloque pas sur un avertissement du formulaire** : `blocking`
  reste la liste close de l'Epic 84 ; une activité sans taux net ne se voit à la lecture que par ses champs `null`
  (AC-2), et le refus vient à la création d'un brouillon (XML d'essai, `409 VAT_XML_FORM_NOT_FILEABLE`), comme un
  `BOX_UNRESOLVED` en méthode effective. Tranché comme la conception (« signaler, jamais bloquer », aucune règle neuve
  au dépôt) ; alternative : un code de blocage `net_rate_missing` (change le contrat de 84-5, écarté). Réversible avant
  développement.
- **C-5a2-5** (décision du décideur TVA du 2026-12-17) — **Le `DELETE` d'un taux net garde sa réponse `204` sans
  corps** : l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` d'une suppression va à l'audit `vat_net_rate.deleted`
  (clé `warnings`), non à la réponse. Motif : contrat de 86-1b et parcours de suppression de 86-2 inchangés ; la
  suppression d'un taux d'une année déposée reste rare et se lit au journal d'audit. Alternative : `200 { warnings }`
  au `DELETE` (change 86-1b et 86-2). Réversible avant publication.
- **C-5a2-6** (décision du décideur TVA du 2026-12-17) — **Lecture simple des décomptes déposés, sans
  `LOCK IN SHARE MODE`** : un avertissement ne protège rien ; un dépôt concurrent qui passerait entre la lecture et
  l'écriture du taux ne rendrait qu'un avertissement manqué, et ce dépôt-là lit le taux déjà écrit. La sentinelle de
  société (`SELECT … FOR UPDATE`, exclusive), déjà prise par la route et par le dépôt (`deposer`, `routes/vat_returns.rs:521`, la prend en première instruction
  par `lock_for_filing_in_tx` → `sentinelle_et_localisation`, `kesh-db/src/repositories/vat_returns.rs:136` ;
  `depots_tva.rs:1224` est celle de la création du brouillon), ordonne
  de toute façon les deux gestes ; sous `REPEATABLE READ` la lecture simple voit tout dépôt validé avant la sentinelle
  **si aucune lecture simple ne la précède dans la transaction** (ordre de 86-1b : sentinelle → activité → taux nets →
  `vat_years` → décomptes) — à recontrôler à T0. Alternative : garder le verrou de la
  version « refus » (sans objet). Réversible : oui.

## Notes de version (à assembler à la release)

- **Ajouté** — Les dépôts d'une année décomptée selon la **méthode des taux de la dette fiscale nette** (TDFN) :
  premier dépôt, réouverture, rectificatif et concordance annuelle, avec leurs chiffres par activité.
- ⚠️ **Changé (contrat de l'API)** — La concordance annuelle et `vat-returns` servent une année en TDFN, avec
  `suppliesPerActivity` ; les `details` de `409 VAT_RETURN_STALE` portent des écarts `rates[]` de `list:
  "suppliesPerActivity"`.
- **Ajouté (contrat de l'API)** — Avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` : modifier ou supprimer le taux
  net d'une année dont un décompte déposé compte une ligne de l'activité **reste permis** ; Kesh avertit (réponse du
  `PUT`, journal d'audit), le décompte déposé reste tel que déposé, et l'écart se reprend par un rectificatif ou à la
  concordance annuelle. Jamais de refus pour ce motif.
- **Changé** — Un taux légal n'est plus figé par une ligne de vente d'activité comptée en TDFN. Le brouillon périmé
  d'un décompte TDFN liste ses écarts par activité.
- **Limites** — voir 86-5a1 (numéro des lignes « anciens taux » non établi, pas de fichier XML avant 2025, correction
  TDFN non comptée si l'année repasse en méthode effective) ; le manuel les dit (AC-15).

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), mode non interactif, 2026-12-23.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-86/e865a2/` : `core.log`, `clippy.log`, `cible1.log`,
`m8.log`, `m7m15.log`, `m12.log`, `m17.log`, `final.log`, `final/front-*.log`, `e2e-final/`.

### Completion Notes List

**Étape 0 (T0), lignes lues et ce qui en est fait.**
- Branche : tête `b2f2422a7`, 114 migrations ; dernières `20261218000001` (86-1a) et `20261218000002` (86-3b).
  Aucune migration dans cette story (relu au dépôt : `ls crates/kesh-db/migrations | tail`). La l. 32 de la fiche
  disait « celle de l'epic est 86-1a » : corrigée (deux migrations ; demande de la revue d'intégration de 86-3b).
- 86-5a1 au code : `chiffres_de_la_methode` (`vat_form.rs:154`), `variante_simple` (`:165`),
  `CHIFFRES_DU_FORMULAIRE_SIMPLE` (`:145`, 15 chiffres dont 205), `LigneParActivite` (`:938`),
  `ParActiviteInstantane` (`vat_returns.rs:521`, `rate`/`ownRate`/`tax` facultatifs), `instantane_du_formulaire`
  (`:880`), `formulaire_de_l_instantane` (`:1091`, `Some([])` en méthode simple), `tests/common/tdfn.rs` — tous
  présents, noms tenus.
- `reprises-croisees.md` « Pour 86-5a2 » : (1) `..modele` de `somme_des_instantanes` recopiait les activités de
  l'instantané **recalculé de l'année** (`concordance_annuelle.rs:861`) → corrigé (AC-1, `sommer_par_activite`, test
  `la_somme_tdfn_porte_les_activites_des_parties…`, mutation M8) ; de même `instantane_de_la_concordance`, dont le
  `..f_annee.clone()` y laissait les activités de l'année entière → activités du delta (`par_activite_du_delta`).
  (2) Période à cheval : angle mort assumé, aucun e2e écrit (revue d'intégration de 86-5a1, MEDIUM-1). (3) État
  intermédiaire de l'année TDFN (dépôts ouverts, delta et concordance annuelle sans activités) : clos par cette
  story, côté serveur (l'écran est la 86-5b).
- Commentaires à corriger « à 86-9 ou à l'étape 0 de 86-5a2 » (revue d'intégration de 86-5a1) :
  `formulaire_tva.rs:163` et `vat_form.rs:1479` disent déjà « une période à cheval qu'aucun appelant ne produit » :
  rien à faire.
- AC-10 : `grep -rn 'VAT_NET_RATE_FROZEN\|VatNetRateFrozen\|vat-net-rate-frozen' crates frontend docs` ne rend rien ;
  le doc-comment `kesh-db/src/repositories/vat_net_rates.rs:14-16` a été récrit par 86-1a : T6 n'y touche pas.
- Ordre des verrous (C-5a2-6) : `put_net_rate` et `delete_net_rate` prennent la sentinelle en première instruction
  (`acquire_company_sentinel_lock`), puis l'activité, le taux, `vat_years` ; la lecture des décomptes déposés vient
  après : aucune lecture simple ne précède la sentinelle. Tenu.
- Classe 5 recomptée : `grep -rn 'vat_net_rates::\(upsert_in_tx\|delete_in_tx\)\|vat_activities::delete_in_tx'
  crates/kesh-api/src` rend trois sites, les trois routes (`vat_activities.rs:932`, `:1017`, `:1075`) ; ensemble clos.
- Registre (C-0-*) : la décision du décideur TVA du 2026-12-17 (avertir, jamais refuser) est celle que la fiche porte
  déjà ; aucune contradiction relevée. `issues-a-ouvrir.md` : aucune entrée visant 86-5a2. `REPRISE.md` : la ligne
  « 86-5a2 devient un avertissement (fiche à reprendre) » est déjà appliquée par la fiche.
- Audit (110-2) : aucun écrivain d'audit neuf ; les deux routes écrivent déjà `NewAuditLogEntry::par(current_user.acteur(), …)`.
  Lecture neuve `filed_snapshots_of_year_in_tx` : sur `&mut MySqlConnection` (forme admise par 110-5 ; ce n'est pas
  une lecture d'export).

**Ce qui est livré** : AC-1 à AC-15, tous temps confondus (voir écarts).

**Écarts à la fiche.**
1. *Les deux temps en un commit de code* (`728ee1803`) au lieu de deux : `vat_returns.rs` (delta, temps 1, et règles
   pures de l'avertissement, temps 2) et le fichier e2e sont communs, et l'interdit d'outils interactifs empêche un
   découpage par morceaux. Les revues restent séparables par AC et par fichier : temps 1 = `vat_returns.rs`
   (delta) + `vat_annual.rs` + `depots_tva.rs` + `concordance_annuelle.rs` ; temps 2 = `vat_activities.rs` (core et
   route), les trois fonctions de fin de `vat_returns.rs`, `kesh-db`, i18n, frontend.
2. *AC-3, le 205* : la fiche dit le 205 « omis du delta comme tout chiffre nul » ; le delta rend **tous** les chiffres
   de la méthode, nuls compris (comme en méthode effective depuis 84-3a) — le 205 y figure à zéro. Test : la liste
   des chiffres du delta TDFN égale `CHIFFRES_DU_FORMULAIRE_SIMPLE`, sans 400, 405, 410, 420.
3. *Impôts du delta par activité* : `base × rate / 100`, exact (fiche) ; l'échelle du texte peut dépasser quatre
   décimales (`"4.05790"`) — la valeur est exacte, le delta n'est pas persisté. *(Annoté le 2026-12-23, passe ciblée
   P2 : depuis `4e154f84c` (revue de code P1, T1-L1), l'impôt du delta n'est plus recalculé ; il est lu figé dans
   chaque instantané et garde son échelle.)*
4. *Variante `ChangeApresDepot`* : deux `match` existants sur `avertissements_taux_net` (`vat_form.rs:1910`,
   `vat_lines.rs:1135`) ont reçu un bras `ChangeApresDepot | None` (jamais rendu par cette fonction) pour rester
   exhaustifs.
5. *Tests e2e réunis* dans `vat_returns_tdfn_e2e.rs` (C-5a2-7) plutôt que répartis dans les fichiers de 84-x et des
   routes des taux nets.
6. *Multi-société des avertissements, par HTTP* : non écrit ; un identifiant d'activité est propre à une société
   (une activité d'une autre société rend `404` à la route, 86-1b), si bien qu'un tel e2e ne peut pas rougir ; le
   filtre `company_id` de la lecture est testé au dépôt (`decomptes_deposes_de_l_annee`).
7. *Retour de la revue d'intégration de 86-3b, point 2 (facultatif)* : la fixture « formulaire TDFN avec et sans
   activité posée sur une ligne d'exportation » n'est pas écrite ici (hors périmètre des dépôts) : à 86-9.

**Choix autonomes.**
- **C-5a2-7** — Tous les e2e de la story dans un fichier neuf `crates/kesh-api/tests/vat_returns_tdfn_e2e.rs`, sur le
  montage `common::tdfn` (aides de dépôt `creer_brouillon`, `deposer_brouillon`, `deposer_periode` ajoutées, C-5a-24),
  sur le patron de 86-5a1 (`vat_form_tdfn_e2e.rs`). Alternatives : un `mod` dans chaque fichier e2e de l'Epic 84 et dans
  `vat_activities_e2e.rs`. Réversible : oui.
- **C-5a2-8** — `taux_net_change` (pure, `vat_returns.rs`) est la seule écriture de la règle « le taux change » : la
  route la lit pour ne pas lire les dépôts quand rien ne change, `avertissement_taux_net_apres_depot` la lit aussi.
  Réversible : oui.
- **C-5a2-9** — L'audit d'un écart (`EcartParTaux::pour_audit`) se construit champ par champ (`serde_json::Map`),
  `category` et les champs d'activité posés seulement s'ils existent ; l'ordre des clés d'un écart par taux est celui
  d'avant. Réversible : oui.

**Questions produit** : aucune.

**Mutations** (prescrites ; chacune posée, rougie, retirée, contrôle de résidu `git diff | grep` vide) :

| # | Mutation posée | Rouge |
|---|---|---|
| M7 | avertissement retiré du `PUT` | `un_taux_net_change_apres_un_depot_avertit_sans_refuser` (e2e) |
| M8 | `somme_des_instantanes` reprend les activités de `modele` | `la_somme_tdfn_porte_les_activites_des_parties…`, `la_somme_tdfn_separe_une_activite_sans_taux`, `la_concordance_tdfn_rend_le_delta_d_une_activite_et_le_415` |
| M12 | `rate_category` gardée sur les lignes d'activité | `le_gel_des_ecritures_d_une_periode_tdfn_deposee` (e2e) |
| M15 | `ecarts` ignore les activités | `les_ecarts_par_activite_d_un_brouillon_tdfn` (service), `le_brouillon_perime_d_un_decompte_tdfn` (e2e) |
| M17 | instantané refusé pour une activité sans taux | `une_activite_sans_taux_a_la_concordance_annuelle_et_au_brouillon`, `le_brouillon_perime_d_un_decompte_tdfn` (e2e) |

M7 n'a été posé que sous sa première forme (retrait au `PUT`) ; ses autres formes (lecture de `reopened`, avertissement
sur `own_rate`, `409`) sont couvertes par les assertions du test `aucun_avertissement_sans_changement_ni_decompte_depose`,
sans mutation posée.

**Gates réellement exécutés.**
- `cargo fmt --all -- --check` (par `leger.sh`) : vert au dernier commit de code.
- `cargo clippy --workspace --all-targets -- -D warnings` (`lourd.sh`) : vert (après quatre corrections : type
  complexe, `unwrap` d'un `Some`, durée de vie d'une fermeture, déréférencement explicite, durée de vie inutile).
- nextest ciblée (`cible1`) : 2471/2471 (kesh-core, `vat_returns_repository`, neuf binaires e2e TVA,
  `textes_coherents`, la lib de kesh-api).
- **nextest complète** au dernier commit de code `728ee1803` (`final`, profil ci, dev4) : **10108/10108**, 40 ignorés.
- Gate frontend (`front.sh final`) : check, lint-i18n-ownership, test:unit **10977/10977** (617 fichiers), build — vert.
  Au premier passage (`front1`), `i18n-keys.test.ts` rougissait (cardinalité de `vat-activities-warning-`) : corrigé
  avant le commit. `sitesTotal` inchangé (aucun site `i18nMsg` neuf).
- E2E partiel (`e2e.sh`, port 3863, fr_CH) : `vat-activities.spec.ts` 1/1 vert (`e2e-final`) ; AC-14 ne touche pas
  la spec (aucun geste neuf, l'avis passe par l'étape d'information de 86-2, couverte par le Vitest du panneau).
- **Capture** (thème clair) : `kesh-gate-logs/epic-tva/epic-86/86-5a2/captures/86-5a2-01-avis-taux-change-apres-depot.png`
  — le panneau du taux net 2025 après un passage de 6,2 à 6,5 %, l'avis « Année 2025 : un décompte déposé compte déjà
  ce taux… », sur une base jetable (année 2025 TDFN annuelle, une vente de l'activité, le décompte déposé par l'API).
  Prise par une spec temporaire hors dépôt (`e2e-capture`, 1/1), retirée après la prise. Constat au passage : le
  tableau *Parts des activités* sous le panneau montre encore l'ancien taux (6,2 %) après l'enregistrement — il ne se
  relit pas ; hors périmètre (86-3), issue proposée.

### File List

- `crates/kesh-core/src/accounting/vat_returns.rs`, `vat_returns_tests.rs`, `vat_annual.rs`, `vat_annual_tests.rs`,
  `vat_activities.rs`, `vat_form.rs`, `vat_lines.rs`
- `crates/kesh-db/src/repositories/vat_returns.rs`, `crates/kesh-db/tests/vat_returns_repository.rs`
- `crates/kesh-api/src/services/depots_tva.rs`, `depots_tva_tests.rs`, `concordance_annuelle.rs`,
  `crates/kesh-api/src/routes/vat_activities.rs`, `crates/kesh-api/tests/common/tdfn.rs`,
  `crates/kesh-api/tests/vat_returns_tdfn_e2e.rs` (neuf)
- `crates/kesh-i18n/locales/{fr-CH,de-CH,en-CH,it-CH}/messages.ftl`
- `frontend/src/lib/features/vat-activities/vat-activities-labels.ts`, `vat-activities-labels.test.ts`,
  `VatActivitiesSection.test.ts`, `frontend/src/lib/shared/i18n-keys.test.ts`
- `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
  `docs/manual/fr/chapitres/administration/conformite-legale-suisse.tex`
- Cette fiche.

## Change Log

- 2026-12-10 — **Découpage (C-0-18)**. Historique de l'ex-86-5a (`86-5a-formulaire-tdfn-serveur.md`, dont le Change
  Log fait foi) : fiche créée le 2026-12-10 (`bmad-create-story`, mode non interactif) ; **validation P1** (passe
  complète) : 0 CRITICAL, 0 HIGH, 9 MEDIUM, 11 LOW, tous de la fiche d'origine, remédiés ; **validation P2** (ciblée
  sur la P1) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW, dont un MEDIUM **recyclé** (instantané à taux obligatoire, né de
  la remédiation P1), remédiés — ce défaut recyclé a fait appliquer C-0-15, d'où l'arbitrage C-0-18. Cette fiche
  reçoit les dépôts, le brouillon périmé, le rectificatif, la concordance annuelle et le gel du taux net (ex-AC-C5,
  les tests e2e d'AC-D1, AC-D3 à AC-D7, AC-F1 à AC-F4, AC-G7, et AC-G5, AC-G6, AC-H1 en partie), **15 AC** renumérotés
  (table de correspondance en tête) ; dépend de 86-5a1. Choix propres C-5a-14 et C-5a-15 ; communs C-5a-13, C-5a-24,
  C-5a-26, C-5a-27 ; mutations M7, M8, M15, et M12, M17 communes. Promesses « en 86-6 » retirées (ex-86-6, epic de
  suite ; la garde du taux net reste générique). Classe 5 de l'inventaire ajoutée (chemins d'écriture d'un taux net,
  repris de l'AC sur les trois chemins de 86-1a). Dérogation retirée : cinq modules. Statut `drafted` ; prochaine
  étape : une passe de validation complète.
- 2026-12-10 — **Validation P1** (passe complète ; première passe sur cette fiche). **0 CRITICAL, 0 HIGH, 5 MEDIUM,
  8 LOW** ; un MEDIUM **recyclé** (résidu de la remédiation P2 de l'ex-86-5a, C-5a-27 : `rate` facultatif non propagé
  aux écarts du brouillon périmé), les quatre autres de la fiche d'origine ou du découpage. Remédiés : (M1) dérogation de
  splitting rétablie, décompte par module métier, deux temps (C-5a2-1, tâches réécrites) ; (M2) `refus_d_element`
  (`vat_recoding.rs`, `match` exhaustif) à classer pour la variante `VatNetRateFrozen` (AC-9, Pièges) ; (M3)
  `EcartParTaux.rate`, `snapshot_tax`, `ledger_tax` en `Option` (AC-7, test du taux supprimé) ; (M4) clé
  `vat-net-rate-frozen` à inscrire à la table de `textes_coherents.rs` (AC-13), et non seulement la garde G33 ;
  (M5) AC-3 : méthode de l'ordre des chiffres, clé au taux normalisé, impôts facultatifs, `skip_serializing_if`
  (JSON effectif à l'octet), tri unique `ordonner_par_activite` (C-5a2-2, C-5a2-4). LOW remédiés : lignes citées
  (`depots_tva.rs:1111` au lieu de `:1094-1100`, `errors.rs:2870`, `vat_returns.rs:1273-1284`), lignes de
  `docs/api-external.md` oubliées (`:2726-2728`, `:2843-2848`, `:2874-2889`), `somme_des_instantanes` qui doit poser
  les activités (`..modele.clone()`), numéro/libellé/`own_rate` du delta et de la somme, AC-9 réemploie
  `VatReturnRecord::instantane()` (DRY), AC-11 (fichiers de 84-2 existants : `mod` neuf), AC-14 (forme G28, formulaire du
  taux net en panneau selon C-0-22), AC-2 (`ready: false`, `blocking`), exemption de l'import d'installation à la
  classe 5 (C-5a2-3). Reprises croisées de `reprises-croisees.md` visant 86-5a2 : libellé de `VAT_NET_RATE_FROZEN`
  (AC-14, déjà là), exemple de repli de 86-2 (déjà là) ; rien d'autre. Statut laissé `drafted` (MEDIUM rendus) ;
  prochaine étape : passe P2, ciblée sur cette remédiation.
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** (passe ciblée : la remédiation de la validation P1). **0 CRITICAL,
  0 HIGH, 3 MEDIUM, 9 LOW** avant remédiation ; deux MEDIUM **recyclés** de la P1, un de la fiche d'origine. Remédiés :
  (M1, recyclé du LOW « AC-2 `ready`, `blocking` » de la P1) AC-2 mettait `VAT_NET_RATE_MISSING` parmi `blocking`, liste
  close de l'Epic 84 (`vat_annual.rs:171-177`, `concordance_annuelle.rs:767-776`) où aucun avertissement du formulaire
  n'entre : `ready: false` vient de `period_not_filed`, le brouillon refusé est celui de la période (Q-5a2-1) ; (M2,
  origine, ligne pourtant reprise en P1) AC-2 attendait `ownRate` et `tax` dans la réponse de la concordance annuelle,
  qui porte `filedTax`, `ledgerTax`, `deltaTax` (AC-1) ; annotation de C-5a-27 ; (M3, recyclé de M3 et M5 de la P1)
  AC-7 : un taux net supprimé rend deux éléments, l'élément au taux `null` sans impôt des deux côtés (clé de AC-3).
  LOW remédiés : décompte des sites `VatRateFrozen` des Pièges (trois dans `kesh-api/src/errors.rs`, deux dans
  `kesh-db/src/errors.rs`, plus `vat_recoding.rs:1208` et `vat_rates.rs:672`) ; Pièges « JSON effectif » complétés
  (`rate`, impôts, audit) ; AC-1 « `..modele.clone()` » reformulé (`vat_annual.rs:457`) ; doc-comments de
  `chiffres_compares` (`:516`) et de `delta_entre_instantanes` (`:1254`) à récrire ; AC-10 : doc-comments de
  `vat_freeze_message` (`:2909-2913`) et du mappage (`:8449-8452`) ; AC-9 : la garde de la suppression d'une activité
  pour chaque année de ses taux ; AC-7 : forme de l'audit (`:343-347`) ; AC-13 : `year` en chaîne ; AC-12 réparti entre
  les deux temps (T3, T8). Reprises croisées visant 86-5a2 : rien de neuf. Statut laissé `drafted` (MEDIUM rendus) ;
  prochaine étape : passe P3, ciblée sur cette remédiation.
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** (passe ciblée : la remédiation de la validation P2). **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 3 LOW** avant remédiation, aucun recyclé au-dessus de LOW. Les remédiations P2 sont justes au code
  (`Blocage::CODES` `vat_annual.rs:171-177`, `blocking` et `period_not_filed` `concordance_annuelle.rs:767-776`, `:903`,
  `CreateVatReturnBody` `{ year, period }`, sites de `VatRateFrozen`, doc-comments `:516`, `:1254`, `:2865`, `:2909-2913`,
  `:8449-8452`). LOW remédiés : `pour_audit_commun` est à `:332` et non `:331` (deux sites) ; AC-2 : `period_not_filed`
  nomme toute période sans décompte déposé, dit comme tel ; AC-3 : doc-comment de `delta_entre_instantanes` (`:1257-1258`)
  et d'`est_nul` (`:1191`) à compléter des activités. Reprises croisées visant 86-5a2 : rien de neuf. Statut passé à
  `ready-for-dev` (rien au-dessus de LOW).
- 2026-12-17 — **Validation P5 pour 86-5a1, P4 pour 86-5a2, P9 pour 86-5b (reprise de l'Epic 85)** — ici la P4 de
  86-5a2 : passe de reprise, modèle A, contexte frais, contre le code de la branche après la fusion de l'Epic 85
  (`4e93e7a1a`). **0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW**, tous remédiés. MEDIUM : (M1) AC-15 prescrivait de récrire
  `conformite-legale-suisse.tex:57` (« la méthode effective est seule supportée »), phrase disparue à la réécriture du
  chapitre ; la phrase périmée est la puce `% R235` (`:134`) → AC-15 récrite sur R235 (TDFN servie, taux forfaitaire et
  reçu non servis), `rapports-comptables.tex:641` → `:646`, R060 et `mise-a-jour-de-kesh.tex:86` laissés à 86-9.
  LOW : (1) lignes déplacées (`depots_tva.rs` +4, `concordance_annuelle.rs` +70, `vat_annual.rs:1093`, `errors.rs` des
  deux crates, `vat_recoding.rs:1185-1212`, `textes_coherents.rs:981-988`, `docs/api-external.md` +350) → section
  « Reprise de l'Epic 85 » ; (2) Pièges : sites de `VatRateFrozen` relevés à `4e93e7a1a` (sept, aucun neuf) ; (3)
  « Ce que cette story ne fait pas » : les chemins de documents de l'Epic 85 nommés hors du périmètre. Rien de
  l'Epic 85 ne change une règle des dépôts, de la concordance annuelle ni du gel (84-6a, 84-6b, 84-7 ajoutent pièces
  et brouillon orphelin, sans effet en TDFN). Valeurs grepées : `:57`, `:641`, `2899`, `8455`, `1208` (ne restent
  que les entrées passées du Change Log et les relevés annotés). Statut `drafted` (une passe ciblée suivra).
- 2026-12-17 — **Validation P5 (passe ciblée, modèle B)** — sur la seule remédiation `41aa184bf` pour cette fiche, contre le
  code de la branche (`grep -nF`, lignes lues) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW**, remédié. Recontrôlé juste : les
  sept sites de `VatRateFrozen` (`kesh-api/src/errors.rs:3242`, `:3308`, `:8977` ; `kesh-db/src/errors.rs:3105`, `:3746` ;
  `vat_recoding.rs:1212` ; `vat_rates.rs:672`), `vat_freeze_details` `:3220`, `vat_freeze_message` `:3264`,
  `instantane()` `entities/vat_return.rs:108`, `list_by_year_on` `:727`, `counted_line_in_rate_range_in_tx` `:1104`,
  `textes_coherents.rs:981`, `delta_entre_instantanes` `:1262`, `est_nul` `:1192`, `est_sans_difference` `:1093`,
  `depots_tva.rs` (`:217`, `:336`, `:456`), la puce `% R235` (`conformite-legale-suisse.tex:134`, phrase `:57` absente) et
  `rapports-comptables.tex:646` (« Limites ») ; AC-15 cohérente avec 86-9 AC-11 (R060 et `mise-a-jour-de-kesh.tex:86` y sont).
  LOW : (1) AC-9 et AC-10 gardaient les anciennes lignes (`vat_recoding.rs:1184-1208`, `errors.rs:8455`, `:2870`, `:2914`,
  `:2865`, `:2909-2913`, `:8449-8452`) sans renvoi à la section « Reprise » → remplacées par les lignes de `4e93e7a1a` ;
  libellé « PP5 » du Change Log de la P4 corrigé en « P5 ». Valeurs grepées : `1184`, `8455`, `2870`, `2914`, `2865`,
  `2909` (ne restent que le tableau « relevé à `e839c4990` » et les entrées passées du Change Log). Statut `ready-for-dev`.
- 2026-12-17 — **Décision du décideur TVA sur les périodes déposées** (registre, entrée du 2026-12-17 ; fichier d'epic,
  « Décisions du mainteneur »). Le refus `409 VAT_NET_RATE_FROZEN` n'est pas posé : un taux net modifié ou supprimé après
  un dépôt n'est jamais refusé pour ce motif. Il devient l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` (nom
  inscrit aux noms partagés du fichier d'epic), rendu dans les `warnings` du `PUT …/net-rates/{year}` et retenu à
  l'audit (`vat_net_rate.set`, et `vat_net_rate.deleted` pour une suppression, dont la réponse reste `204`) ; le taux
  s'écrit, le décompte déposé n'est pas recalculé. Récrits : titre, récit, contrat de l'API, § conception 6.1, « Le
  modèle » point 3, section C (AC-8 règle pure de l'avertissement ; AC-9 lecture simple `filed_snapshots_of_year_in_tx`
  et branchement dans les routes de 86-1b, plus aucune garde dans les dépôts ni variante de `DbError` ; AC-10 aucun
  mappage ; AC-11 tests : `PUT` `200` avec l'avertissement, taux écrit, décompte déposé identique à l'octet, aucun
  `409`), AC-12 (section des taux nets, aucune ligne au tableau des erreurs), AC-13 (clé de l'écran
  `vat-activities-warning-net-rate-changed-after-filing`, aucune clé serveur), AC-14 (table des avertissements, étape
  d'information de 86-2, capture), AC-15 (manuel), tâches T5 à T8, Pièges, tests, M7, classe 5, dérogation (modules),
  audit, captures, D-1, D-5, D-11, notes de version ; annotés sans réécriture : C-5a-14, C-5a-15 ; ajoutés C-5a2-5
  (`DELETE` reste `204`), C-5a2-6 (lecture sans verrou). AC-5 (gel des écritures de 84-2) gardé tel quel, avec la
  mention qu'il deviendra un avertissement à l'epic de suite. Valeurs grepées : `VAT_NET_RATE_FROZEN`,
  `VatNetRateFrozen`, `vat-net-rate-frozen`, `refuser_si_taux_net_fige` (ne restent que les mentions « ex- », les
  annotations, le contrôle d'AC-10 et les entrées passées du Change Log). Statut `drafted` (une passe de validation
  suivra).
- 2026-12-17 — **Validation P6 (passe ciblée, modèle B)** — passe complète de la fiche, lentille sur la remédiation
  `8a376b085` (décision du décideur TVA sur les périodes déposées), contre le code (`grep -nF`, lignes lues) : **0
  CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW**, remédiés. MEDIUM : (M1) le contrôle d'AC-10 (`grep` de `VAT_NET_RATE_FROZEN`
  « ne rend rien ») rend déjà une ligne dans le code de 86-1a (`kesh-db/src/repositories/vat_net_rates.rs:15`, doc-comment
  « 86-5a2 y ajoutera la garde de gel ») : AC-10 prescrit désormais sa correction (T6, un commentaire, aucun code) ;
  copies signalées à l'orchestrateur : 86-1a `:40`, `:464-465`, `:537` (déjà relevées par le rapport du 2026-12-17).
  LOW : (1) AC-8 laissait « nom et type à aligner » : le type est l'énumération `AvertissementTauxNet` de
  `vat_activities.rs` (`Copy`, `code()` par `match`), variante `ChangeApresDepot` ajoutée par cette story (T6) ; (2) AC-12
  et AC-1 gardaient des lignes d'avant la reprise (`docs/api-external.md` `:2663-2889`, `est_sans_difference :1077`) :
  lignes de `4e93e7a1a` ajoutées ; (3) commentaire d'en-tête (« gel du taux net ») ; (4) C-5a2-6 : sentinelle exclusive
  et condition de lecture sous `REPEATABLE READ` écrites. Jugés justes : C-5a2-5 (`DELETE` `204`, avertissement à l'audit
  seul : contrat de 86-1b et parcours de 86-2 gardés ; avertissement invisible à l'écran, accepté, réversible avant
  publication) ; C-5a2-6 (le dépôt prend la même sentinelle, `depots_tva.rs:1224` ; `acquire_company_sentinel_lock`
  est un `FOR UPDATE`) ; l'absence d'avertissement à la suppression d'une activité (une activité comptée par un décompte
  déposé porte un code employé — `EMPLOIS` de `vat_codes.rs:51-65`, lignes d'écriture comprises —, donc `409
  VAT_ACTIVITY_IN_USE`). Valeurs grepées : `VAT_NET_RATE_FROZEN`, `VatNetRateFrozen`, `2663`, `2726`, `2843`, `2874`,
  `:1077`, « gel du taux net » (ne restent que les mentions « ex- », les annotations, le contrôle d'AC-10 et les
  entrées passées). Statut `drafted` (un MEDIUM rendu : une passe de plus suivra).
- 2026-12-17 — **Validation P7 (passe ciblée, modèle A)** — lentille sur la remédiation de P6 (`7debd38e7`), contre le
  code (`grep -nF`, lignes lues, Epic 85 compris à `4e93e7a1a`, code de 86-1a dans son worktree) : **0 CRITICAL, 0 HIGH,
  0 MEDIUM, 3 LOW**, remédiés. Justes : les lignes neuves d'AC-12 (`docs/api-external.md` `:3014-3051`, `:3026`,
  `:3043`, `:3077-3079`, `:3200-3205`, `:3231-3246`, `:3234` à `4e93e7a1a`, chacune le même texte qu'à `e839c4990`),
  `est_sans_difference` `:1093` (`vat_annual.rs`, lignes 412 à 1022 inchangées par la reprise), le type
  `AvertissementTauxNet` (`vat_activities.rs:165-184` de 86-1a : `Copy`, `MethodeDifferente`, `code()` par `match` ; la
  variante neuve reste `Copy`), l'ordre des verrous de 86-1b (sentinelle → activité → taux nets → `vat_years`). LOW :
  (1) AC-10 disait le code « une constante unique, à côté de celle de `VAT_NET_RATE_METHOD_MISMATCH` », contredisant
  AC-8 récrit en P6 : 86-1a n'a pas de constante (littéral du `match`, `vat_activities.rs:181`) — AC-10 dit désormais
  « écrit une seule fois, au bras de `code()` » ; (2) C-5a2-6 citait pour le dépôt `depots_tva.rs:1224`, qui est
  `creer_brouillon_in_tx` (création du brouillon) : le dépôt (`deposer`, `routes/vat_returns.rs:521`) prend la
  sentinelle par `lock_for_filing_in_tx` → `sentinelle_et_localisation` (`kesh-db vat_returns.rs:136`), conclusion
  inchangée ; (3) le doc-comment `vat_net_rates.rs:14-15` de 86-1a est corrigé par 86-1a dans son lot (décision du
  coordinateur) : AC-10, AC-9 et T6 le disent, T6 ne le récrit que s'il demeure. Valeurs grepées : `1224`, « constante
  unique », « T6 le récrit », « à un commentaire près » (ne reste que l'entrée P6, relevé daté). Copies hors fiche
  signalées : fiche 86-1a `:40`, `:465`, `:538` (« 86-5a2 ajoutera la garde `VAT_NET_RATE_FROZEN` »). Statut
  `ready-for-dev`.
- 2026-12-17 — **Formulaire TDFN établi par la recherche du 17.12** (registre, entrée du même jour ; 86-5a1, même
  jour). Appliqué : AC-1 — les totaux d'une concordance annuelle TDFN sont `tax_due` = 399 et `input_tax` = 479 = −415
  (86-5a1 AC-7), non plus `input_tax = 0` ; la formule de `somme_des_instantanes` ne change pas ; AC-15 — le 415 au
  manuel : montant d'impôt qui augmente le montant à payer, **établi** (Q-5a-1), libellé du formulaire (art. 38),
  « à confirmer » retiré ; limite neuve des lignes « anciens taux » (numéro non établi, Q-5a-2) ; notes de version
  (limites) alignées. `CHIFFRE_PAR_ACTIVITE` (nom gardé, valeur 323 à 86-5a1) : aucun site de cette fiche n'écrit la
  valeur. Instantané, delta, brouillon périmé : inchangés (lignes par activité `box` = `CHIFFRE_PAR_ACTIVITE`). Valeurs
  grepées dans la fiche : `322`, `CHIFFRE_PAR_ACTIVITE`, `input_tax = 0`, `332`, `333`, `470`, `471`, `399`, `415`,
  `479`, `activityId`/`activityID` (restent les champs JSON de l'API Kesh), `à confirmer` (restent les relevés passés
  du Change Log). Statut `drafted` (le corps change).
- 2026-12-17 — **Validation P8 (passe ciblée, modèle B)** sur la remédiation `a1c81e4b2`. Décompte : 0 CRITICAL, 0 HIGH,
  0 MEDIUM, 3 LOW, tous remédiés. Vérifié juste : AC-1 (`tax_due` = 399, `input_tax` = 479 = −415, `payable = tax_due −
  input_tax`), contre `vat_annual.rs:439` (`let payable = tax_due - input_tax`), `vat_form.rs:1079` et 86-5a1 point 4 et
  AC-7 (renvois exacts) ; exemple 399 = 766.00, 479 = −120.00, 500 = 886.00 cohérent ; AC-15 (415 établi, libellé art. 38,
  limite « anciens taux ») conforme à la recherche § 2 ; « dix-neuf chiffres » (ligne des pièges) vaut toujours
  `CHIFFRES_DU_FORMULAIRE` (`vat_form.rs:109`, 19). LOW remédiés : (1) AC-3, « chiffres propres à la méthode effective
  (205, …) » : le 205 est désormais à la liste TDFN de 86-5a1, nul et donc omis du delta — la liste ne cite plus que 400,
  405, 410, 420 et dit le 205 ; (2) AC-1, aucun test ne portait sur les totaux changés : un test de `taxDue`, `inputTax`
  et `payable` avec une correction 415 est ajouté ; (3) section « Choix autonomes » : « Q-5a-1 à Q-5a-8 » devenu « Q-5a-1
  à Q-5a-10 », Q-5a-2 ajoutée à l'effet au manuel (AC-15), Q-5a-4 dite décision du décideur TVA. Valeurs grepées :
  `205`, `399`, `479`, `415`, `322`, `323`, `input_tax = 0`, `Q-5a-`, `à confirmer` (aucune occurrence vivante). Copies
  signalées hors fiche : 86-5a1 `:1039`, `:1112`, `:1156` disent encore Q-5a-4 « à confirmer ». Statut `ready-for-dev`.
- 2026-12-23 — **Développement** (agent de développement, modèle A ; `bmad-dev-story`, mode non interactif), sur
  `story/86-5a2-depot-tdfn-serveur` partie de `b2f2422a7`. Étape 0 et lignes lues : Dev Agent Record, « Completion
  Notes ». AC-1 à AC-15 livrés, tests d'abord (kesh-core, kesh-db, services, e2e `vat_returns_tdfn_e2e.rs`, Vitest).
  Code : `728ee1803` (un seul commit pour les deux temps, écart 1) ; docs et fiche : commit suivant. Mutations M7, M8,
  M12, M15, M17 posées, rouges, retirées. Gates au dernier commit de code : fmt, clippy workspace, nextest **complète**
  10108/10108, front 10977/10977 + check, lint, build, E2E partiel `vat-activities.spec.ts` 1/1 ; une capture. Écarts
  1 à 7, choix C-5a2-7 à C-5a2-9 (Dev Agent Record). Ligne 32 corrigée (deux migrations dans l'epic). Statut
  `review` ; prochaine étape : la revue de code (les deux temps, séparables par fichier, écart 1).
- 2026-12-23 — **Remédiation des LOW de la revue de code P1** (temps 1 0/0/0/6, temps 2 0/0/0/2 ; lot fixé par
  l'orchestrateur). T1-L1 : le delta par activité lit l'impôt **figé** de chaque instantané, sommé par clé (patron de
  `delta_par_taux`) ; `impot_d_activite`, seconde écriture de la formule, est retirée ; test
  `delta_tdfn_lit_l_impot_fige` (rougirait sous un recalcul). T1-L2 : `docs/api-external.md` dit l'impôt par activité
  exact, à plus de deux décimales possibles, l'arrondi au seul solde (eCH-0217 § 6.2, TVA-0006), et le 205 à zéro, jamais
  au XML. T1-L3 : tests de la concordance annuelle après un taux net changé — `la_concordance_tdfn_apres_un_taux_net_change`
  (kesh-core) et `la_concordance_annuelle_reprend_un_taux_net_change_apres_les_depots` (e2e : deux lignes de l'activité,
  ±1500, impôts 97.5 et −93, brouillon et XML de type 3). T1-L4 : AC-3 corrigée (le 205 paraît à zéro ; impôt figé). Non
  traités sur décision de l'orchestrateur : T2-L1 (C-5a2-5), T1-L5, T1-L6 et les manuels qui disent la TDFN « à venir »
  (renvoyés à 86-9). Gates au commit : fmt et clippy workspace verts ; nextest ciblée 2441/2441 (kesh-core, lib
  kesh-api, `vat_returns_tdfn_e2e`, `vat_returns_e2e`, `vat_returns_corrections_e2e`, `vat_annual_e2e`,
  `textes_coherents`) ; XSD `binary(vat_xml_xsd)` `--run-ignored only` avec
  `KESH_ECH0217_DIR=…/epic-tva/xsd-ech0217/` 4/4 (premier gate XSD de la story ; aucun autre dossier employé).
- 2026-12-23 — **Passe ciblée P2 : 0/0/0/2, boucle close** ; LOW traités en documentation seule : l'invariant « une
  ligne à taux porte son impôt » écrit aux doc-comments de `ParActiviteInstantane` et de `sommer_par_activite` (L1),
  l'écart 3 du Dev Agent Record annoté (L2). Gate XSD de la remédiation P1, rappelé ici avec son dossier (le journal ne
  le montre pas) : `binary(vat_xml_xsd) --run-ignored only`, `KESH_ECH0217_DIR` = le dossier `kesh-gate-logs/epic-tva/xsd-ech0217/` (hors dépôt),
  4/4, au commit `4e154f84c`. Gates de ce lot : fmt, `cargo build -p kesh-core`.
