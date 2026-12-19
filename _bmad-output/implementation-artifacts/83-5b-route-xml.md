# Story 83-5b — La route `…/xml` : le décompte de TVA au format eCH-0217 2.0.0

Status: done

<!-- Fiche écrite par bmad-create-story le 2026-12-06, en autonomie, sur `epic/tva-3-xml` (tête 40f1fe303 ; 83-1a,
83-1b, 83-2a, 83-2b, 83-4a en fiches non validées, non développées ; 83-5a done). Lignes citées : ce commit. Les
types et fonctions des fiches sœurs sont cités par leur nom de fiche ; ce que cette story en attend est à la section
« Dépendances », et se recontrôle à l'étape 0 du développement. -->

## Story

En tant qu'**assujetti à la TVA en méthode effective qui tient ses livres dans Kesh**,
je veux **télécharger, pour une période, le fichier XML de mon décompte que le portail de l'AFC importe
(eCH-0217 2.0.0), rempli depuis le formulaire que Kesh tire du grand livre**,
afin de **déposer le décompte sans ressaisir les chiffres, en sachant avant le dépôt ce que l'AFC refuserait et ce
que son portail signalera à tort**.

- Epic **83** (« Le décompte tiré du grand livre, et son XML », TVA-3 de la conception), seconde moitié de la story
  **3.5** de la conception (découpage C-0-1 : 83-5a la crate pure, done ; 83-5b la route). Fichier d'epic :
  `_bmad-output/planning-artifacts/epic-83-decompte-tva.md`.
- **Crates et modules touchés** (règle de splitting préventif, au plus cinq) : `kesh-api` (service, route, erreurs,
  tests), `kesh-i18n` (catalogues des quatre locales), `frontend/src/lib/features/vat-form/` (un bouton et ce qu'il
  affiche), `docs/` (`api-external.md`, `manual/fr/chapitres/utilisateur/rapports-comptables.tex`). **Quatre modules**
  (cinq si l'on compte les deux documents à part) : sous le seuil ou au seuil, sans découpage. `kesh-vat`, `kesh-core` et `kesh-db` ne sont
  **pas** modifiées (C-5b-1).
- **Aucune issue rattachée** (C-0-2) : les commits portent `refs` des seules issues qu'ils touchent, s'il y en a.
- **Aucune migration.** **Contrat de l'API** : une route neuve, en lecture (aucun changement d'une route existante).
- **Écran** : dans cette story, mais **réduit à son minimum** (un bouton *XML*, une case « rectificatif », l'affichage
  du compte rendu) dans l'écran du décompte de 83-2b, à la place réservée par son AC-10 (C-5b-2). Le chapitre du
  manuel est achevé par 83-6 ; cette story y écrit la sous-section du fichier XML.

## Ce que la conception demande (recopié, fait foi pour le développement)

Conception finale de la TVA opposable (hors dépôt), § 4, § 5, § 9.2, § 12 (TVA-3, ligne 3.5) ; fiche 83-5a.

1. **Le XML se remplit depuis le formulaire calculé** (§ 3.1, § 5) : aucun recalcul d'un chiffre hors du calcul de
   83-1a (`calculer_formulaire`), lu par le service non tracé de 83-1b (`formulaire_tva_et_entree`).
2. **`generalInformation`** (§ 5) : période, `typeOfSubmission` 1, 2 ou 3, `formOfReporting`, `businessReferenceId`,
   `sendingApplication`, `generationTime` ; `effectiveReportingMethod` seule dans cet epic (TDFN : Epic 86).
3. **Les types de dépôt** (§ 4) : 1 premier dépôt ; 2 décompte rectificatif de la période **entière**, qui remplace
   le précédent ; 3 concordance annuelle, **delta** de la dernière version déposée de chaque période contre le grand
   livre de l'année — elle exige les dépôts figés (Epic 84, TVA-4).
4. **L'arrondi** (§ 5) : deux décimales sans arrondi intermédiaire ; arrondi aux 5 centimes de 500/510 seulement,
   **facultatif** (`round_payable_to_5ct`, « confirmé au dépôt »).
5. **Les remarques du portail** (§ 5) : une seule ligne 383 (agrégée, avertissement si des taux différents sont
   réunis) ; le **faux avertissement d'écart sur 500/510**, que « l'écran de dépôt et le manuel disent » ; l'import
   des types 2 et 3 n'est confirmé par aucune page de l'AFC (le PDF de Kesh sert alors de modèle à une saisie
   manuelle).
6. **Validation XSD** (§ 5, décision du mainteneur du 2026-12-06) : licence des XSD ouverte — un **test de forme**
   tourne en CI, la **validation XSD** (tests `#[ignore]`, `KESH_ECH0217_DIR`) au gate local, consignée au journal,
   avec une sonde négative. Aucun XSD ni exemple officiel dans le dépôt.
7. **Contrat** (§ 9.2) : `GET /api/v1/vat-periods/:year/:period/xml` ; `docs/api-external.md` suit.

## Décisions de la fiche (C-5b-k : registre tenu par l'orchestrateur, recopié ici)

- **C-5b-1 — Ni `kesh-vat`, ni `kesh-core`, ni `kesh-db` ne changent.** La conversion du formulaire en
  `kesh_vat::VatReturn` est une fonction pure de `kesh-api` (`services/vat_xml.rs`, testée sans base). Motif : la
  crate est done et revue ; `kesh-core` porte le calcul (83-1a), pas la mise en forme d'un fichier ; une sixième
  crate franchirait le seuil de splitting. Réversible : la fonction se déplace sans changer son contrat.
- **C-5b-2 — L'écran est dans la story, réduit au minimum** : bouton *XML*, case *Décompte rectificatif* (type 2),
  compte rendu (avertissements, remarques, refus) sous les boutons d'export. Pas de sélecteur d'arrondi à l'écran (le
  réglage de l'année gouverne ; l'API admet un paramètre). Alternative : renvoyer l'écran à 83-6 ; écartée — l'epic
  n'ajoute plus de story et 83-6 est une story de manuel et de solde ; un fichier XML sans bouton n'atteint pas
  l'utilisateur. Réversible.
- **C-5b-3 — Q-1-6 tranchée : 500/510 du XML calculé par la crate** (`payable_tax: None`), jamais le 500 du grand
  livre. Motif : le XML ne porte que bases et taux ; l'AFC recalcule l'impôt (base × taux) et TVA-0006 refuse un 500
  qui s'en écarte de plus que l'arrondi — passer le 500 du grand livre ferait refuser tout décompte dont une ligne de
  TVA s'écarte d'un centime de base × taux. Kesh **compare** les deux et, s'ils diffèrent, rend l'avertissement non
  bloquant `VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER` (`ledger`, `xml`, `difference`), que l'écran affiche et le manuel
  explique (l'écart se lit à la concordance, 83-3). Les deux montants sont comparés **au même arrondi** (AC-8), par
  la conversion publique de 83-1a (son AC-10), sans seconde écriture.
  Alternative : refuser au-delà d'un seuil ; écartée (aucune source pour un seuil ; l'écart est réel et se corrige
  par écriture). Question Q-5b-1, **tranchée par le décideur TVA le 2026-12-06** : l'écart est signalé (avertissement
  non bloquant), limite acceptée et écrite aux notes de version.
- **C-5b-4 — Types servis : 1 et 2 ; le type 3 refusé jusqu'à l'Epic 84.** Le type 2 est un décompte **entier** de
  la période (conception § 4) : son contenu est celui du type 1, seul `typeOfSubmission` change ; Kesh ne sait pas
  encore si un premier dépôt a eu lieu (TVA-0004 renvoyé, 83-5a) et ne le contrôle pas. Le type 3 est un **delta**
  contre les versions déposées, que Kesh ne conserve pas avant l'Epic 84 : `409 VAT_XML_SUBMISSION_TYPE_NOT_SERVED`
  (`reason: needs_filed_returns`). Alternative : servir le type 3 comme le grand livre de l'année entière ; écartée
  (ce ne serait pas un delta : le portail le compterait deux fois). Question Q-5b-2, **tranchée par le décideur TVA le
  2026-12-06** : type 3 refusé jusqu'à l'Epic 84, limite acceptée et écrite aux notes de version.
- **C-5b-5 — Période du fichier : les bornes assujetties** (`period.from`/`period.till` de 83-1a, son AC-14 : noms
  exacts, `Option<NaiveDate>`). Elles sont toujours renseignées pour un formulaire servi (83-1b refuse
  `not_registered` avant, précondition de `calculer_formulaire`) ; un `None` est un invariant rompu → `AppError::Internal`
  (500, journalisé), jamais un repli silencieux sur les bornes calendaires. Une inscription commencée le 15 avril donne
  `reportingPeriodFrom` 15.04 : TVA-0003 avertit,
  ce qui est voulu (l'AFC admet la dérogation, 83-5a AC-6). Alternative : bornes calendaires ; écartée (le fichier
  déclarerait des jours non assujettis). Question Q-5b-3.
- **C-5b-6 — Période provisoire : servie, avec l'avertissement `VAT_XML_PERIOD_PROVISIONAL`** et le suffixe
  `-provisoire` du nom de fichier (clé de 83-2a). Alternative : refus ; écartée pour l'essai et la démonstration,
  question Q-5b-4.
- **C-5b-7 — UID : `vat_registrations.vat_number` de l'inscription suisse qui couvre le dernier jour assujetti de la
  période** (`period.till`), choisi par les fonctions **partagées** de 83-2a (C-2-7, C-2-19) :
  `inscriptions_suisses(acces, lecture)` puis `numero_tva_a_la_date(&inscriptions, period.till)`
  (`services/formulaire_tva.rs`) — aucune seconde lecture ni second prédicat de couverture ; un `None` (aucune
  inscription ne couvre `till`, que 83-1a définit comme un jour couvert) est un invariant rompu → `AppError::Internal`.
  `organisationName` : `companies.name`. `companies.ide_number` n'est pas lu (Q-5b-5). **Limites assumées** *(validation
  P2)* : (a) si deux inscriptions de numéros différents couvrent la période (changement de numéro en cours de période),
  le fichier porte le numéro du dernier jour assujetti, un seul UID par fichier ; (b) la société et les inscriptions se
  lisent après le formulaire, sur une autre connexion (la lecture de 83-1b est une seule connexion, son AC-6) : une
  modification des réglages entre les deux lectures peut rendre `None` — le `500` d'invariant rompu est alors rejouable
  sans dommage, aucun fichier n'est servi ni tracé. Les deux se disent au manuel (AC-15) et au Dev Agent Record.
- **C-5b-8 — `sendingApplication`** : `manufacturer` et `product` = `Kesh` (constantes nommées), `productVersion` =
  `env!("CARGO_PKG_VERSION")` de `kesh-api` (même source que `/health`, `main.rs:153`). Un test garde la longueur
  (≤ 10, XSD).
- **C-5b-9 — `businessReferenceId` déterministe** : `kesh-<from>_<till>-<type>` (bornes de C-5b-5, `AAAA-MM-JJ`,
  type 1 ou 2), 28 caractères ; deux téléchargements de la même demande portent la même référence. L'Epic 84 pourra
  y mettre l'identifiant du dépôt. Réversible.
- **C-5b-10 — Chiffres facultatifs nuls omis** : 205, 220, 221, 225, 230, 235, 280, 400, 405, 410, 415, 420, 900,
  910 s'écrivent si non nuls (D13 de 83-5a : `Some(0)` s'écrirait `0.00`). 200 s'écrit toujours (obligatoire).
  Alternative : tout écrire ; écartée (le formulaire papier laisse les cases vides). Réversible.
- **C-5b-11 — Texte du chiffre 280** : les **libellés** (`vat_codes.label`) distincts des codes des lignes qui
  contribuent au 280, triés, joints par `; `, réduits à 50 caractères (coupe sur une frontière de caractère ;
  si le texte dépasse, **49 caractères puis `…`**, soit 50 en tout : la crate compte le `…` et réduit les blancs avant
  de compter, `bounded_token`, `checks.rs:253`) ; aucune description d'écriture (elles peuvent nommer des clients). Vide si 280 = 0 (élément omis, C-5b-10).
  Le libellé se lit dans l'entrée que rend `formulaire_tva_et_entree` (83-1b) : `EntreeFormulaire.codes[vatCodeId]
  .label` (`CodeDuFormulaire`, 83-1a C-1a-11) — le formulaire ne porte que le code court (`vatCode`). Les caractères
  que XML 1.0 n'admet pas (contrôle de la crate, règle `xml_char`, `checks.rs:276`) sont retirés du texte composé, pour qu'un libellé
  saisi ne fasse pas refuser le fichier.
- **C-5b-12 — Lignes 3xx de même taux cumulées** avant l'appel à la crate (la norme veut une ligne par taux, § 3.2 ;
  le formulaire de 83-1a groupe par (chiffre, taux)) ; les acquisitions passent **non agrégées** :
  `generate` les agrège elle-même (83-5a D8) et rend `PORTAL_383_MIXED_RATES`.
- **C-5b-13 — Le compte rendu d'un téléchargement réussi voyage dans un en-tête** `Kesh-Vat-Xml-Report` (JSON
  encodé en pourcent, UTF-8) : le corps reste le fichier, nu. Alternative : corps JSON portant le XML en chaîne ;
  écartée (le fichier ne se télécharge plus tel quel par une clé d'API, et le corps n'est plus le document).
  Réversible.
- **C-5b-14 — Messages traduits côté serveur** (`kesh-i18n`, langue de l'installation, `errors::t_args`), une clé
  par code de constatation de la crate et de Kesh ; l'écran affiche le message rendu, sans seconde table de
  traduction. Le repli français de la crate (`Finding::message`) ne sert qu'à défaut de clé.
- **C-5b-15 — Trace : `report.exported`**, `details_json` `{ "report_type": "vat-form", "format": "xml", "year",
  "period", "period_start", "period_end", "submission_type", "rounding", "payable_tax" }` (snake_case, mêmes clés
  que l'export de 83-2a plus trois, **au même sens** : `period_start`/`period_end` sont les bornes **calendaires**,
  `calendarFrom`/`calendarTill`, comme 83-1b AC-7 et 83-2a AC-3 — non les bornes du fichier), écrite **après** une
  génération réussie ; aucun refus tracé. Pas d'action
  d'audit neuve (ni libellé, ni compteur de `securite.tex`). `FormatExport` n'est **pas** étendu (C-5b-16).
- **C-5b-16 — `FormatExport` reste `Pdf | Csv`** : un variant `Xml` imposerait un bras à huit `match` d'export de
  rapports qui ne savent pas écrire de XML. La trace passe par une fonction d'audit dédiée, dans le module des
  traces de rapport (`services/rapports.rs`, à côté de `emit_report_audit`, `:1347`), appelée par le service XML
  après le rendu — même règle que `Rapport::exporter` (`:573`) : la trace suit un rendu réussi.
- **C-5b-17 — Exigences** : celles de l'export du formulaire (`EXIGENCES_FORMULAIRE_TVA.export`, 83-1b et 83-2a :
  tous rôles, clés d'API admises, jamais servi au MCP). Générer un fichier ne dépose rien ni ne change aucun état ;
  le dépôt (Epic 84) aura ses propres exigences. Question Q-5b-6.
- **C-5b-18** *(validation P1)* — **Nom du fichier aux bornes du fichier** (assujetties, C-5b-5), alors que le PDF et
  le CSV de 83-2a prennent les bornes calendaires (C-2-5) : le nom dit la période que le fichier déclare. Pour une
  période entièrement couverte, les deux coïncident. Alternative : bornes calendaires comme 83-2a ; écartée (un fichier
  `…2025-04-01_2025-06-30.xml` qui déclare du 15.04 au 30.06 tromperait au dépôt). Réversible.
- **C-5b-19** *(validation P1)* — **Clé de message par (code, règle)** : la crate rend sous un même code des
  constatations aux paramètres différents (`FORM` : règles `length`, `xml_char`, `period_order`, `amount_bound`,
  `max_lines` ; `TVA-0003` : `month_bounds`, `duration` ; `ACTIVITY_ID` : sans règle, `unknown_technical_id`,
  `technical_rate` ; relevé `grep -n '"rule"' crates/kesh-vat/src/checks.rs crates/kesh-vat/src/lib.rs`, dix sites
  à la tête). La clé est `vat-xml-finding-<code>` sans paramètre
  `rule`, `vat-xml-finding-<code>-<rule>` sinon (kebab), et une clé de repli `vat-xml-finding-<code>` existe pour
  chaque code (règle inconnue → repli, puis `Finding::message`). Alternative : une clé par code avec `select` Fluent
  sur `$rule` ; écartée (la garde des variables ne se vérifie plus clé par clé). Réversible.
- **C-5b-20** *(validation P1, bornes revues en P2)* — **En-tête borné à 3 072 octets, réponse entière à 4 096** : un
  mandataire inverse refuse couramment une réponse dont les en-têtes dépassent 4 ou 8 Kio (réponse 502 — la mémoire
  tampon de l'amont de nginx, 4 ou 8 Kio par défaut, porte la ligne d'état et **tous** les en-têtes). Borner la seule
  valeur de `Kesh-Vat-Xml-Report` à 4 096 ne protégeait donc pas le cas à 4 Kio (P1 : borne incohérente avec son
  propre motif). La valeur encodée dans le pire cas (tous les avertissements possibles réunis, locale la plus longue)
  est mesurée par un test et bornée à **3 072 octets** ; le test asserte aussi que la **taille totale des en-têtes** de
  la réponse du pire cas (noms et valeurs : type, disposition au nom le plus long, longueur, compte rendu) ne dépasse
  pas **4 096 octets**. Au-delà de 3 072, les `message` des avertissements (non des remarques) sont omis de l'en-tête et
  l'écran affiche le code avec un message générique — le fichier n'est jamais refusé pour la taille de son compte
  rendu. Alternative : corps JSON portant le XML ; écartée par C-5b-13. Réversible.
- **C-5b-21** *(validation P2)* — **Une seule table chiffre ↔ élément XML**, dans `services/vat_xml.rs` : 200, 205,
  220, 221, 225, 230, 235, 280, 400, 405, 410, 415, 420, 900, 910. 83-1a n'expose des constantes `CHIFFRE_*` que pour
  200, 205, 235, 289, 299, 400 à 420, 500, 510, 900 et 910 (son AC-8) : la table les **importe** et nomme localement
  (constantes de `vat_xml.rs`) 220, 221, 225, 230 et 280, que ni 83-1a ni la crate ne nomment — C-5b-1 interdit de
  toucher `kesh-core`. Aucun littéral de chiffre hors de cette table (et aucun 3xx ni 38x : les lignes par taux
  viennent de `suppliesPerRate` et `acquisitions`). Un test lit `CHIFFRES_DU_FORMULAIRE` : chaque chiffre de la table
  y figure, et les chiffres de la liste **hors table** sont exactement 289, 299, 500 et 510 (ceux que le XML recalcule
  ou ne porte pas) — inventaire clos : un chiffre ajouté à la liste sans sa ligne rougit. Si 83-1a livre des
  constantes pour 220, 221, 225, 230 et 280, T0 les importe et retire les locales. Alternative : demander ces
  constantes à 83-1a (prête au développement) ; écartée, signalée au rapport de validation. Réversible.
- **C-5b-22** *(validation P2)* — **Le suffixe `-rectificatif` passe par la fonction de nom de 83-2a**, élargie si elle
  ne l'accepte pas déjà d'un paramètre de suffixes supplémentaires (`&[…]`, insérés après `-provisoire`, avant
  l'extension) ; les appelants PDF et CSV passent une liste vide (les noms des exports existants et les tests
  `build_filename_*` ne changent pas). Alternative : composer le nom dans 83-5b en coupant l'extension ; écartée (une
  seconde écriture du nom, que 83-2a dit unique). À signaler à 83-2a (rapport de validation) ; T0 suit la signature
  livrée. Réversible.

## Critères d'acceptation

### La route

**AC-1 — `GET /api/v1/vat-periods/{year}/{period}/xml`.** Montée à côté des routes de 83-1b et 83-2a
(`routes/vat_periods.rs`, routes authentifiées de `lib.rs`, au voisinage de `/api/v1/vat-settings`, `lib.rs:1366`) ;
société de `current_user.company_id` (aucun identifiant de société dans la requête). Paramètres de requête
(camelCase), tous facultatifs, extraits en **chaînes** et jugés à la main comme `validate_format` de 83-2a (un
`Query<…>` typé ferait refuser `submissionType=x` par l'extracteur d'Axum, dans un corps qui n'est pas celui de
l'API) :
- `submissionType` : `1` (défaut) ou `2` ; `3` → `409 VAT_XML_SUBMISSION_TYPE_NOT_SERVED`, `details:
  { submissionType: 3, reason: "needs_filed_returns" }` (C-5b-4) ; toute autre valeur → `400 VALIDATION_ERROR` qui
  nomme `submissionType` ;
- `rounding` : `cent` ou `fiveCents` ; absent → réglage de l'année (`round_payable_to_5ct` : `fiveCents` si vrai,
  sinon `cent`) ; autre valeur → `400 VALIDATION_ERROR` qui nomme `rounding`.

**Ordre des contrôles** : forme des paramètres (`400`) ; type 3 (`409`) ; puis **exactement** les refus de
`…/form` (83-1b AC-2 : `400` sur `year`, `409 VAT_FORM_UNAVAILABLE` et sa `reason`, `404 VAT_PERIOD_NOT_FOUND`),
obtenus en appelant le service **non tracé** `formulaire_tva_et_entree` de 83-1b — aucun contrôle recopié ; avertissement
bloquant du formulaire (AC-3) ; refus de la conversion et de la crate (AC-5) ; succès (AC-4). Aucun refus n'écrit de
trace. Tests e2e : chaque refus ; `submissionType=3` sur une année non réglée → `409
VAT_XML_SUBMISSION_TYPE_NOT_SERVED` (le paramètre passe d'abord, comme le format de 83-2a) ; `submissionType=x` →
`400`.

**AC-2 — Le service, autour d'un seul calcul.** `kesh-api/src/services/vat_xml.rs` (neuf) :
`xml_tva(acces, lecture, trace, demande) -> Result<XmlTva, AppError>`. Il **exige** `EXIGENCES_FORMULAIRE_TVA.export`
(C-5b-17), appelle **`formulaire_tva_et_entree`** (83-1b : il rend l'entrée, dont les libellés des codes du texte du
280, C-5b-11, et le formulaire ; `formulaire_tva`, qui jette l'entrée, ne suffit pas) et lit, dans la couche de
services (jamais dans le handler, règle de la 32-3) : la société (`companies::find_by_id`,
`kesh-db/src/repositories/companies.rs:110`), les inscriptions suisses par `inscriptions_suisses` de 83-2a (C-5b-7),
et l'instant de l'horloge (`lecture.horloge().maintenant()`, `services/poignees.rs:67` ;
`kesh-core/src/horloge.rs:35`). **Le réglage de l'année n'est pas relu** : la forme (`consideration`) et l'arrondi
de l'année (`roundPayableTo5ct`) sont ceux que porte le `FormulaireTva` rendu (83-1a AC-14), c'est-à-dire ceux sous
lesquels il a été calculé — une seconde lecture, sur une autre connexion, pourrait les contredire. **Aucun
chiffre n'est recalculé** : tout montant du XML est un champ de `FormulaireTva` (AC-6). `XmlTva` porte le fichier,
son nom, et le compte rendu (AC-4). Le handler n'assemble que la réponse.

### Ce qui bloque, ce qui avertit

**AC-3 — Refus d'un formulaire non déposable.** Si `FormulaireTva.warnings` porte **au moins un** avertissement
`blocking: true` (83-1a AC-9 : `VAT_FORM_BOX_UNRESOLVED`, `VAT_RATE_MISSING_AT_DATE`, `VAT_TAX_ON_UNTAXED_CODE`,
`VAT_FORM_LINE_OUTSIDE_REGISTRATION`) : **`409 VAT_XML_FORM_NOT_FILEABLE`**, `details: { warnings: [{ code, title,
lineId, count }] }` — une entrée par code, avec son titre traduit (`cle_du_titre_d_avertissement` et les titres de
83-2a, réemployés : aucune seconde table), le premier `lineId` **renseigné** (ordre des `lines`) ou `null` si aucun
avertissement de ce code n'en porte (`lineId` est facultatif : `VAT_FORM_BOX_UNRESOLVED` sans `lineId` quand le solde
déborde, 83-1a C-1a-7) et le nombre d'avertissements de ce code —, message traduit qui renvoie au détail de l'écran
du décompte. Les avertissements **non bloquants** (dont ceux de 83-4a, `VAT_FORM_CORRECTION_NEGATIVE` et
`VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT`, Q-4-2) ne bloquent pas : ils sont comptés au compte rendu (AC-4,
`formWarnings`). Le test lit le drapeau `blocking`, jamais une liste de codes recopiée (une liste close qui s'allonge
reste couverte). Tests : e2e, une ligne `tax` hors des jours inscrits → `409` qui la nomme ; une écriture d'un code
`DE` à côté d'écritures `CH` → `200`, sans avertissement (la lecture de 83-1b filtre `CH` ; l'avertissement
`VAT_FORM_FOREIGN_LINE_IGNORED` ne naît que d'un appelant fautif de la fonction pure) ; unitaire, un avertissement bloquant sans `lineId` → entrée à `lineId: null`.

**AC-4 — Succès : le fichier et son compte rendu.** `200`, corps = `Declaration::xml` (octets UTF-8 sans BOM, tels
que la crate les écrit) ; `Content-Type: application/xml; charset=utf-8` ; `Content-Disposition` par
`crate::util::build_content_disposition` (`util.rs:120`) ; nom par la fonction à deux dates de 83-2a (AC-2 de 83-2a :
`kesh-<slug>-<société>-<from>_<till>[-provisoire].<ext>`), extension `xml`, bornes de C-5b-5 (choix C-5b-18 : le
PDF et le CSV prennent les bornes calendaires), et pour le type 2 le
suffixe `-rectificatif` (clé neuve `vat-xml-filename-corrective`, traduite et slugifiée comme le suffixe provisoire ;
ordre : `…[-provisoire][-rectificatif].xml` ; mécanisme : C-5b-22). En-tête **`Kesh-Vat-Xml-Report`** (C-5b-13) : JSON encodé en pourcent (RFC 3986, UTF-8), objet
`{ submissionType, rounding, payableTax, ledgerPayable, warnings: [{ code, message, params }], notices: [{ code,
message, params }], formWarnings: { <code>: <nombre> } }` — `payableTax` celui du XML (`Declaration::payable_tax`),
`ledgerPayable` celui du formulaire au même arrondi (AC-8), montants en chaînes à deux décimales ; `params` en objet
(`Finding::params`, paires nommées) ; `message` traduit (AC-9). `notices` porte **toujours**
`PORTAL_500_510_FALSE_DIFFERENCE` (83-5a D9). `warnings` réunit, dans cet ordre, ceux de la crate
(`Declaration::warnings` : `TVA-0003`, `PORTAL_383_MIXED_RATES`) et ceux de Kesh (`VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER`,
`VAT_XML_PERIOD_PROVISIONAL`). Test unitaire : codage et décodage de l'en-tête aller-retour, caractères non ASCII
compris ; aucun octet hors de l'ASCII visible dans la valeur. L'en-tête reste borné : `formWarnings` est un
décompte par code, jamais la liste des lignes ; et sa valeur encodée tient en **3 072 octets**, la réponse entière
(tous les en-têtes) en **4 096** (C-5b-20) — test unitaire du pire cas (tous les avertissements de la crate et de
Kesh réunis, deux lignes TVA-0003, la remarque, `formWarnings` à tous les codes de `CodeAvertissementFormulaire::ALL`,
messages de la locale la plus longue des quatre, nom de fichier le plus long), les deux longueurs assertées, et test du
repli (messages omis au-delà de la borne). L'appel du client passe `{ retry: false }` (AC-13) : un `GET` idempotent est
rejoué par le client sur une coupure, et chaque succès écrit une trace.

**AC-5 — Refus de la conversion et de la crate : tous réunis.** La conversion (AC-6) ne s'arrête pas à la première
erreur ; ses refus et ceux de `kesh_vat::generate` (`crates/kesh-vat/src/lib.rs:165`, qui les réunit déjà) forment
**une** réponse **`422 VAT_XML_REJECTED`**, `details: { errors: [{ code, message, params }], warnings: [...] }`. Si la
conversion refuse, `generate` n'est pas appelée (elle n'aurait pas d'entrée), mais **toutes** les erreurs de
conversion sont rendues ; les refus de la crate ne s'y ajoutent donc que lorsque la conversion réussit (un fichier qui
cumule un chiffre à fractions de centime et un chiffre de contrôle d'UID faux rend d'abord le premier — limite dite au
manuel, AC-15). Codes de Kesh (préfixe `KESH_`, pour ne jamais se confondre avec un code de la crate) :
`KESH_AMOUNT_NOT_IN_CENTS` (`element`, `value` : un chiffre du formulaire porte des fractions de centime, que le
XML ne peut pas écrire — **cas atteignable** : une écriture manuelle admet quatre décimales
(`kesh-core/src/accounting/balance.rs:406`, `valid_four_decimal_places`) et la base déclarée aussi
(`routes/journal_entries.rs:895`, refus au-delà de quatre) ; #687 ne vaut que pour les lignes de facture fournisseur.
Le chiffre n'est **jamais arrondi** : arrondir les bases 3xx séparément du 200 et du 289 ferait rougir TVA-0005
(`checks.rs:397`, comparaison au centime de 200 − 289 et de Σ bases) ou déclarerait un montant que le grand livre ne
porte pas. Le refus est jugé sur les **chiffres agrégés** (deux lignes à 0,005 font un chiffre au centime, admis) ; son
message renvoie au détail des lignes de l'écran du décompte, où se lisent les montants à quatre décimales ; Q-1-6 de
83-1a), `KESH_RATE_NOT_IN_HUNDREDTHS` (`rate`), `KESH_UID_FORMAT` (`value`). Codes de la crate : tous ceux de
`FindingCode` (`crates/kesh-vat/src/checks.rs:159`). Tests e2e : (1) une inscription dont le numéro a un chiffre de
contrôle faux (posé par SQL direct, l'API le refusant — `CheNumber`, `kesh-core/src/types/che_number.rs:1` ; patron
C-3a-3) **et** une ligne d'**acquisition** d'une catégorie de test à un taux non publié (le chiffre 38x d'une
acquisition ne dépend pas de la catégorie, `vat_chiffres.rs:159` ; une **vente** d'une catégorie hors table ne se
résout pas, `VAT_FORM_BOX_UNRESOLVED` bloquant, et rendrait le `409` de l'AC-3, non ce refus) rendent **les deux**
refus (`UID_CHECK_DIGIT`, `TVA-0007`) dans la même réponse, messages traduits ; aucune trace ; (2) une vente saisie par
l'API avec une base déclarée `100.0050` (ligne `tax` sans ligne `base`) → `422` dont les refus
`KESH_AMOUNT_NOT_IN_CENTS` nomment `totalConsideration` (200) et la base du taux, tous rendus, sans appel de la crate.

### Le remplissage

**AC-6 — Du formulaire à `VatReturn`, sans recalcul.** Fonction pure `vers_vat_return(&FormulaireTva, &Entete) ->
Result<VatReturn, Vec<ConstatKesh>>` (noms au choix du développement, au Dev Agent Record), `Entete` portant UID,
nom, instant, type, forme, application, référence, texte du 280. Correspondance (les chiffres se lisent dans
`figures` par la **table unique** de C-5b-21, jamais par un littéral répété) :

| XML (`kesh-vat`) | Source |
|---|---|
| `uid` | C-5b-7, `Uid::parse` (`uid.rs:22`) ; échec → `KESH_UID_FORMAT` |
| `organisation_name` | `companies.name` (`entities/company.rs:139`) |
| `generation_time` | horloge injectable, `Timestamp::from_unix_seconds` (`date.rs:104`, `Err` → `AppError::Internal`) ; jamais `Utc::now()` (garde `date_du_jour_garde.rs`) |
| `reporting_period_from/till` | C-5b-5 |
| `type_of_submission` | paramètre (AC-1) |
| `form_of_reporting` | `FormulaireTva.consideration` (83-1a AC-14, type `VatConsideration` de `kesh-core/src/accounting/vat_settings.rs:166` ; jamais une seconde lecture de `vat_years.consideration`, chaîne en base, `entities/vat_settings.rs:69`) : `agreed` → `Agreed` ; `received` → `Received`, `match` exhaustif (inatteignable aujourd'hui : 83-1b refuse le mode reçu, Epic 87) |
| `business_reference_id`, `sending_application` | C-5b-9, C-5b-8 |
| `total_consideration` (200) et 220, 221, 225, 230, 235 | `figures` (C-5b-10) |
| `various_deduction` (280) | `figures` 280 et le texte de C-5b-11 |
| `gross_or_net` | `Net` (les bases de Kesh sont hors taxe ; méthode effective seule) |
| `opted` (205) | `figures` 205 |
| `supplies_per_tax_rate` | `suppliesPerRate` : `(rate, base)`, cumulées par taux (C-5b-12), taux décroissant |
| `acquisition_tax` | `acquisitions` : `(rate, base)`, **non agrégées** (C-5b-12) |
| 400, 405, 410, 415, 420 | `figures` (sens de 83-1a AC-8 et 83-4a, C-4-6 ; un chiffre négatif passe tel quel, Q-4-3) |
| `payable_tax` | `None` (C-5b-3) |
| `other_flows` (900, 910) | `figures` |

Conversion des montants : `Decimal` → `Amount` **exacte** (centimes ; un reste sous le centime → `KESH_AMOUNT_NOT_IN_
CENTS`) ; taux `Decimal` → `TaxRate::from_hundredths` (`amount.rs:100`) exacte (`KESH_RATE_NOT_IN_HUNDREDTHS`
sinon). `corrections` et `nonDeductible` de 83-4a ne sont **pas** lus (absents d'eCH-0217). Tests unitaires (sans
base) : chaque ligne du tableau ; zéros omis et 200 à zéro écrit ; deux lignes 3xx de même taux cumulées ;
acquisitions passées une à une ; millièmes refusés, et deux millièmes rendent deux refus ; taux à trois décimales
refusé ; 280 : libellés distincts, tri, coupe à 50 caractères sur un caractère multioctet, `…` ; `productVersion`
(`env!("CARGO_PKG_VERSION")`) ≤ 10 caractères ; `businessReferenceId` ≤ 50. **Invariant** : pour un formulaire sans
avertissement bloquant dont la conversion réussit, `TurnoverComputation::taxable_turnover_cents` (`model.rs:141`)
égale la somme des bases `supplies_per_tax_rate` (TVA-0005 ne refuse donc jamais un formulaire juste : les chiffres
convertis sont **exactement** ceux du formulaire, sans arrondi, et 83-1a garantit 299 = Σ bases 3xx en exact) —
test de propriété sur les formulaires du **générateur de 83-1a** (`kesh_core::accounting::vat_form_generateur`, sous
la feature `test-support`, activée dans les `[dev-dependencies]` de `kesh-api` : `kesh-core = { path =
"../kesh-core", features = ["test-support"] }`, patron `crates/kesh-api/Cargo.toml:157`), au moins 2000 jeux,
graine et jeu fautif imprimés à l'échec ; les jeux que la conversion refuse (`KESH_AMOUNT_NOT_IN_CENTS`) sont comptés
et le test asserte qu'il en reste au moins la moitié de convertis (sans quoi la propriété passerait à vide).

**AC-7 — Options de la crate.** `Options { rounding, business_checks: true }` (`lib.rs:106`) — `business_checks`
n'est **jamais** faux dans le code de production (garde : `grep -n "business_checks: false" crates/kesh-api/src`
vide, au Dev Agent Record). `rounding` : AC-1 (`Rounding::Cent` ou `FiveCentsInFavour`, `tax.rs:78`). **Garde de
source** *(validation P2 : une règle de l'epic ne se tient pas par un `grep` consigné au journal)* : un test de
`kesh-api` lit `services/vat_xml.rs` (et le module de conversion s'il est à part) **par `source_assainie`**
(`crates/kesh-api/tests/common/source_assainie.rs`, patron de la garde de 83-3a : commentaires retirés, blocs
`#[cfg(test)]` masqués par appariement d'accolades) et échoue sur `business_checks: false`, sur un littéral exact de
nom de code du jeu suisse (`"TVA"`, `"IPM"`, `"DIMCP"`…) et sur un littéral de chiffre 3xx ou 38x, avec un témoin qui la
fait rougir sur un texte fautif ; le `grep` au Dev Agent Record reste, en plus.

**AC-8 — 500 du XML contre 500 du grand livre (Q-1-6, C-5b-3).** `ledgerPayable` = `kesh_vat::tax::round`
(`tax.rs:92`) de l'impôt exact du formulaire (`totals.payable`, quatre décimales) **avec l'arrondi de la demande** (il
peut différer de `totals.payableRounded`, calculé à l'arrondi de l'année, si `rounding` est passé). La conversion
`Decimal` → `ExactAmount` → `round` → `Decimal` est **celle de 83-1a** (son AC-10 : `mantisse × 10^(12 − échelle)`,
bras `Overflow`), appelée comme fonction publique de `vat_form.rs` (nom au choix de 83-1a, par exemple
`arrondir_solde(Decimal, Rounding) -> Result<Decimal, Overflow>`) — **aucune seconde écriture** de la conversion ;
83-1a la publie et la nomme à son étape 0 (reprise croisée de la validation : son AC-10 la rend « publique et
nommée », réemployée par 83-5b), et le nom livré fait foi ; si elle l'a livrée privée, l'étape 0 (T0) l'écrit au Change
Log et la rend publique sans changer son comportement. Les montants de `ledgerPayable` et de `difference` s'écrivent
par `Amount` (`Display`, deux décimales) ou `kesh_core::types::format_two_decimals`, **jamais** par `{:.2}` : la garde
`arrondi_centime_garde.rs` tient une liste close de précisions de format par fichier et rougit sur un fichier neuf. Un
`Overflow` ici est inatteignable pour un formulaire sans avertissement bloquant (83-1a l'a déjà rendu bloquant) :
`AppError::Internal`. Si `ledgerPayable ≠ payableTax` : avertissement
`VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER` (`ledger`, `xml`, `difference = xml − ledger`, chaînes signées à deux
décimales), non bloquant. Tests e2e : une vente dont la ligne de TVA est passée un centime au-dessus de base × taux →
avertissement, `difference` = −0.01 ; ligne juste → aucun avertissement ; même écart sous `fiveCents` → comparaison
au même arrondi. Le cas de Q-1-8 (diminution datée de 2024 ou après d'une vente de 2023), **tranchée par le décideur TVA
le 2026-12-06** : une diminution hérite du code de la ligne diminuée, et une diminution d'une vente ancienne va au
chiffre et au taux anciens tant que le formulaire les porte (calcul de 83-1a) — la ligne de `suppliesPerRate` est alors
au taux ancien et base × taux retrouve sa TVA passée. Test qui le constate : la diminution paraît dans le XML au taux
ancien et **ne produit pas** l'avertissement d'écart ; si le formulaire de la période ne porte plus le chiffre ancien
(83-1a la met alors au chiffre courant), l'avertissement la signale — le test suit le cas que 83-1a livre, écrit au Dev
Agent Record. De même, une exportation diminuée (code d'exportation négatif) réduit le 220 et le 200, jamais le 235
(Q-1-3, même décision).

**AC-9 — Messages traduits.** Une clé par code, dans les **quatre** catalogues (`crates/kesh-i18n/locales/{fr,de,it,
en}-CH/messages.ftl`), bloc `# Story 83-5b` : `vat-xml-finding-<code en kebab>` (repli) pour chaque `FindingCode`
de la crate (douze) et chaque code de Kesh (`KESH_*`, `VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER`,
`VAT_XML_PERIOD_PROVISIONAL`), plus `vat-xml-finding-<code>-<règle>` pour chaque valeur du paramètre `rule` que la
crate émet (C-5b-19 : dix sites, neuf couples (code, règle) distincts à la tête), aux variables de ses `params` ;
messages d'erreur des trois variantes neuves d'`AppError` (`error-vat-xml-*`) ; `vat-xml-filename-corrective`. La clé
de repli d'un code de la crate se choisit par un `match` **exhaustif sans joker** sur `FindingCode` (un code ajouté à
la crate ne compile pas sans sa clé) ; une règle inconnue retombe sur le repli du code (jamais d'erreur) ; les
paramètres passent par `t_args` (`errors.rs:86`). **La clé de repli d'un code qui porte des règles** (`FORM`,
`TVA-0003`, `ACTIVITY_ID`) n'emploie que les variables **communes à toutes ses règles** (intersection calculée,
éventuellement vide) : sinon une règle inconnue rendrait un message à variable non remplie ; la garde calcule cette
intersection depuis les (code, règle) provoqués. Garde neuve au tableau d'en-tête de
`crates/kesh-api/tests/textes_coherents.rs` (numéro suivant le dernier, G33 étant les libellés du formulaire de
83-2a) — chaque clé dans les quatre catalogues ; pour chaque (code, règle) **provoqué**, les variables de la clé sont
un sous-ensemble des `params` rendus ; aucune clé `vat-xml-finding-*` orpheline. Les constatations se provoquent par
des appels **directs** à `kesh_vat::generate` sur des `VatReturn` construits (test unitaire de `services/vat_xml.rs`),
non par la route : `DUPLICATE_RATE` (Kesh cumule par taux, C-5b-12), `TVA-0006` (`payable_tax: None`, C-5b-3),
`ACTIVITY_ID` et `SIMPLE_METHOD_BEFORE_2025` (méthode simple, Epic 86) ne s'atteignent pas par la route ; le test
asserte que chaque variante de `FindingCode` et chaque couple (code, règle) du relevé a été provoqué (inventaire clos,
sans quoi la garde passerait à vide). `CALCULATION_OVERFLOW` est exempté de l'inventaire si aucune entrée construite ne l'atteint (les calculs de la crate
sont en `i128`) : le Dev Agent Record le dit, ligne lue citée. Le texte français
de `PORTAL_500_510_FALSE_DIFFERENCE` reprend le sens de `PORTAL_500_510_NOTICE` (`checks.rs:153`).

**AC-10 — Trace et exigences** (C-5b-15, C-5b-16, C-5b-17). Un téléchargement réussi écrit **une** trace
`report.exported` aux détails de C-5b-15 ; une clé d'API écrit `actor_type = 'api_key'` ; le rôle Consultation est
admis ; aucun refus n'écrit de trace ; jamais servi au MCP (aucun outil). Tests e2e : session et clé d'API ;
Consultation ; refus `409`, `422`, `400` sans trace. `tests/services_motif.rs` : une ligne neuve
`formulaire_tva_export_xml` à `TABLE_DES_TRACES` (83-2a y inscrit les exports PDF et CSV, ses lignes 21 et 22, son
AC-3), service `Svc::FormulaireTva`, usage neuf `Usg::Xml` (`format` → `"xml"`), demande sans paramètre (type 1, arrondi
de l'année), `details` de C-5b-15. **Le banc ne joue pas ce service tel quel** *(validation P2)* : `jouer`, la macro
`servir!` et `format_de` (`services_motif.rs`) ne connaissent que des `Rapport` rendus par `Export(FormatExport)`, et le
XML n'en est pas un (C-5b-16 : `FormatExport` reste `Pdf | Csv`, `Usg::Xml` n'a donc pas de `FormatExport` et
`format_de` n'est pas appelé pour lui — `Usg::format()` rend `Some("xml")`). La ligne est jouée par **un bras neuf de
`jouer`**, pour `(Svc::FormulaireTva, Usg::Xml)`, qui appelle `vat_xml::xml_tva` (service et route à l'identique) :
`Fin::Tracer` laisse le service tracer sur la `Trace` donnée ; `Fin::Aucune` et `Fin::RenduEnEchec` n'ont pas de sens
pour lui (le service trace lui-même sur succès, et `Fin` ne porte qu'une `Trace`, non une demande : elle ne peut pas
faire refuser la crate) et sont une **panique de test nommée** *(validation P3)* — aucune boucle ne les joue avec
`Usg::Xml` : les boucles d'export passent par `usage_export` (`Some(Usg::Pdf)` pour le formulaire, C-3a-10 de 83-3a,
compatible), et seule la table (`ac9_b`, `Fin::Tracer`, et la route) joue cette ligne ; les refus de la crate sont
testés par `vat_xml_e2e.rs` (AC-5). Le bras rend un `Releve` aux bornes **calendaires** de la période (symboles
`$debut`/`$fin` des `details` de C-5b-15), comme les lignes du formulaire de 83-1b et de 83-2a. Le variant `Usg::Xml`
impose aussi un bras explicite (panique nommée, aucun `_`) aux `match` exhaustifs sur `Usg` qui ne le servent pas —
`format_de` (`:1052`), la macro `servir!` (`:1065`, bras `Usg::Pdf | Usg::Csv`), le bras `Svc::BalanceAgee` de `jouer`
(`:1155`) — sans quoi rien ne compile ; et `requete` (`:707`) construit `…/vat-periods/{year}/{period}/xml` **sans**
`format=` (que `ligne.usage.format()` ajoute à toute ligne, `:753` : `requete` l'omet pour `Usg::Xml`). Le contrôle d'effectifs de la table compte la ligne et son couple ; numéro et effectifs **recomptés à la source** à l'étape 0 (`grep -cE '^        num:
[0-9]+,' crates/kesh-api/tests/services_motif.rs`, l'assertion de `table_des_traces_par_la_route` et son message, le
commentaire de tête) — l'ordre de développement de 83-2a, 83-5b et 83-6 (qui retire les lignes de l'ancien rapport)
décide du numéro ; rien ne s'additionne de confiance.

**AC-11 — Ce que le fichier contient : test de forme en CI** (`crates/kesh-api/tests/vat_xml_e2e.rs`). Le XML rendu
par la route, lu par `quick-xml` (dev-dépendance de `kesh-api`, `"0.42"` comme `crates/kesh-core/Cargo.toml:17` — le
workspace ne la déclare pas —, déjà au `Cargo.lock`) : bien formé ; déclaration UTF-8 ; racine `VATDeclaration`, espace de noms
`http://www.ech.ch/xmlns/eCH-0217/2` (`kesh_vat::xml::NAMESPACE`, `xml.rs:13`) ; `uid` = numéro de l'inscription ;
`organisationName` = nom de la société ; bornes ; `typeOfSubmission` 1 puis 2 ; `formOfReporting` 1 ;
`generationTime` = l'instant d'une horloge arrêtée posée par `common::horloge::avec_horloge(state, instant)`
(`crates/kesh-api/tests/common/horloge.rs:15`, comme 83-1b AC-1 — **jamais** la variable `KESH_TEST_INSTANT`, dont la
garde `date_du_jour_garde.rs:349` tient le littéral à ses sites, ni `Utc::now()`) ; `productVersion` = version
du workspace ; **au plus un** `acquisitionTax` ; montants à deux décimales ; chiffres nuls absents (C-5b-10) ; un
code `DE` de fixture ne change pas un octet du XML hors `generationTime` (comparaison avec et sans). Et **500/510
recalculé depuis le XML relu** (formules de la norme, § 6.2.3, sans appeler le code de calcul de la crate — patron du
test de D9 de 83-5a) égale `payableTax` de l'en-tête. Et, pour la ligne 383 — **contrat que 83-2a laisse à cette story** (C-2-23, Q-2-6
tranchée : « 83-5b le vérifie par un test qui compare la ligne du PDF à l'élément écrit ») : le taux (`taxRate`) et la
base (`turnover`) de l'unique `acquisitionTax` relu — l'élément ne porte rien d'autre (`kesh-vat/src/xml.rs:163-167`) ;
l'impôt imprimé, `merged_tax`, est le test de 83-2a — **égalent la ligne `line` que rend** la fonction pure de
`kesh-report` qu'emploie le PDF (`acquisition_fusionnee`, 83-2a AC-4, qui appelle
`kesh_vat::tax::merge_acquisitions`), appliquée aux `acquisitions` du formulaire (le test asserte `Some` : un `None`
signifie une base hors centimes, que le XML refuse) — le test **appelle** cette fonction
et ne recalcule pas la règle (une seule écriture) ; à **un seul taux**, c'est la ligne de ce taux (base = somme de ses
bases, aucune base arrondie) ; à **plusieurs taux**, c'est la ligne au taux le plus élevé, base = impôt exact total ÷
ce taux arrondi au centime, l'en-tête porte `PORTAL_383_MIXED_RATES`, et cette base est **différente** de
`totals.acquisitionBase` (la somme des bases par taux, que le PDF n'imprime nulle part : 83-2a, tableau des
dépendances) — écart à dire au manuel (AC-15). Si T0 constate que 83-2a livre la fonction sous un autre nom ou privée,
le nom livré fait foi (ou elle est rendue `pub`, sans changer son comportement, et l'écart est écrit au Change Log).
Scénarios : ventes à deux taux ; diminution (235) ; **base d'un taux négative** (diminution supérieure aux ventes de ce
taux) ; 205 ; exportation (220) ; acquisitions à deux taux (une ligne 383, `PORTAL_383_MIXED_RATES`) ; 410/415 ;
**impôt préalable supérieur à l'impôt dû (510, `payableTax` négatif), au centime et en `fiveCents`** ; **période sans
écriture** (décompte à zéro : 200 écrit à `0.00`, aucune ligne de taux) ; 900 ; arrondi `fiveCents` (année et
paramètre) ; type 2 ; période provisoire ; inscription commencée en cours de période (TVA-0003 à l'en-tête). Ces
scénarios sont aussi ceux de l'AC-12 (le XSD dit si une base négative ou un décompte à zéro est admis). *(Validation
P3)* Si le XSD refuse l'un d'eux, le scénario n'est **pas retiré** du jeu : le refus du validateur est consigné au Dev
Agent Record, écrit comme question produit au Change Log (Q-5b-8, à reporter au registre : refuser ce cas par un
contrôle `KESH_` neuf, ou l'écrire autrement), et le développement suit la conception sans attendre.

**AC-12 — Validation XSD au gate local** (`crates/kesh-api/tests/vat_xml_xsd.rs`, tests `#[ignore]`, base de test
comme les autres e2e). Chaque XML des scénarios de l'AC-11, **produit par la route**, est écrit dans
`CARGO_TARGET_TMPDIR` et validé contre le XSD de `KESH_ECH0217_DIR` par le script de 83-5a
(`crates/kesh-vat/tests/xsd/validate.py`, lancé par `python3 -I`, chemin relatif à `CARGO_MANIFEST_DIR` : **aucune
copie** du script) ; le test **asserte le nombre** de fichiers validés. **Sonde négative** : un XML de la route
altéré (un montant à trois décimales) est refusé, et la sortie du validateur nomme l'élément. Sans la variable, ou
sans `python3` avec lxml, le test **échoue** en le disant (un test ignoré qu'on lance ne passe jamais à vide). Joué au
gate local : `KESH_ECH0217_DIR=<copie locale> cargo nextest run -E 'binary(vat_xml_xsd)' --run-ignored only`
(ou `cargo test --test vat_xml_xsd -- --ignored`), sortie au journal de gate et au Dev Agent Record.

### L'écran (minimal, C-5b-2)

**AC-13 — Bouton *XML* et case *Décompte rectificatif*.** Dans `VatFormScreen.svelte` (83-2b), à la place réservée
par son AC-10 (commentaire repère), à côté de *PDF* et *CSV* : un bouton *XML* (`vat-form-export-xml`) et une case
*Décompte rectificatif* (`vat-form-xml-corrective`, aide `vat-form-xml-corrective-help` : « Remplace un décompte déjà
déposé pour cette période ; le fichier porte la période entière. »). Le bouton appelle
`…/xml?submissionType=1|2` par `apiClient.getBlob(url, { retry: false })` (`frontend/src/lib/shared/utils/api-client.ts:655`,
`CallOptions` : un `GET` est sinon rejoué sur une coupure, et chaque succès écrit une trace), enregistre
le fichier sous le nom du serveur (`parseContentDispositionFilename`, `triggerDownload`,
`lib/shared/utils/download.ts:26`, `:65`), puis lit `Kesh-Vat-Xml-Report` et affiche, sous les boutons, un compte rendu
(`role="status"`) : les avertissements (messages rendus par le serveur), puis **toujours** la remarque du portail
sur 500/510 ; un écart `VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER` s'affiche en tête. Refus : `409 VAT_XML_FORM_NOT_FILEABLE`
→ message et renvoi aux lignes non comptées de l'écran (section de 83-2b) ; `422 VAT_XML_REJECTED` → la liste
**entière** des refus (`role="alert"`) ; autres erreurs → message commun (`lib/shared/utils/error-message.ts`).
Bouton désactivé pendant le chargement et quand le formulaire porte un avertissement bloquant (avec la raison en
infobulle accessible). Clés neuves `vat-form-export-xml`, `vat-form-xml-corrective`, `vat-form-xml-corrective-help`,
`vat-form-xml-report-title`, `vat-form-xml-not-fileable` (bloc `# Story 83-5b`) ; `sitesTotal` de
`i18n-keys.test.ts` **recompté** depuis la source par le test lui-même, commentaire daté. Tests Vitest
(`VatFormScreen.test.ts`) : URL et paramètre selon la case ; nom du serveur ; compte rendu décodé (non ASCII
compris) ; remarque toujours présente ; 422 à deux refus listés ; 409 ; bouton désactivé (chargement, bloquant).
**E2E Playwright** : la spec de l'écran du décompte (83-2b AC-14, `frontend/tests/e2e/vat-form.spec.ts`, au gate par
`e2e.sh 5b final <port> vat-form.spec.ts`) reçoit un cas *XML* — téléchargement
(`page.waitForEvent('download')`), nom en `.xml`, remarque du portail visible. **Captures** (règle de la recette
visuelle) : bouton au repos, compte rendu après téléchargement, refus `422`, refus « non déposable » — thème clair,
base de démonstration, hors dépôt (`kesh-gate-logs/`), jointes au Dev Agent Record et au prompt de revue.

### Documentation

**AC-14 — `docs/api-external.md`.** Dans la section des routes du décompte (posée par 83-1b, complétée par 83-2a) :
la route, ses paramètres, l'ordre des contrôles, les refus (`400`, `404`, `409 VAT_FORM_UNAVAILABLE`, `409
VAT_XML_SUBMISSION_TYPE_NOT_SERVED`, `409 VAT_XML_FORM_NOT_FILEABLE`, `422 VAT_XML_REJECTED` et la liste des codes),
l'en-tête `Kesh-Vat-Xml-Report` (forme, codage), le nom du fichier, la trace, ce que le type 2 signifie et pourquoi
le type 3 attend l'Epic 84, le faux écart 500/510 du portail, l'écart possible entre 500 du grand livre et 500 du
XML (C-5b-3). La ligne du tableau des ressources lisibles (posée par 83-1b, à côté de `:243`) cite la route. Aucune
garde de textes ne rougit (G25, G26 et la garde de l'AC-9).

**AC-15 — Manuel utilisateur FR** (`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, § `sec:decompte-tva`
(`:521`), réécrit par 83-2b, C-2-16 ; `user-manual.tex` ne fait qu'inclure les chapitres) : sous-section « Le fichier XML pour le portail de l'AFC » — télécharger, rectificatif,
ce que Kesh refuse et pourquoi (dont un chiffre à fractions de centime, et comment retrouver ses lignes), **le faux
avertissement d'écart du portail sur 500/510** (texte de la remarque), la ligne 383 unique (le PDF imprime la même ligne que le fichier, C-2-23 ; à plusieurs taux, sa base est l'impôt
rapporté au taux le plus élevé, non la somme des bases par taux de l'écran), l'écart possible entre le grand livre et le
fichier et où le lire (concordance), les deux limites de l'UID (C-5b-7) et celle des refus (une conversion qui refuse
masque ceux de la crate, AC-5), le type 3 renvoyé
à une version ultérieure, la période provisoire, et que l'import des types 2 et 3 n'est confirmé par aucune page de
l'AFC (le PDF sert alors de modèle de saisie). Le `.tex` seul change : **aucun PDF commité** (régénérés à la
release). `pdftotext` du PDF régénéré localement, aplati, grepé sur trois phrases de la sous-section, au Dev Agent
Record (sans commiter le PDF). 83-6 achève le chapitre (le manuel n'existe qu'en français : aucune autre langue).

### Gates

**AC-16 — Gates.** `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings` ;
**nextest complète** (profil `ci`, base remise à zéro, `nextest.sh`) au dernier commit de code ; tests ignorés de
l'AC-12 joués avec la copie locale des XSD, sortie au journal ; gate frontend (`front.sh`) ; E2E partiel de la spec
touchée (`e2e.sh`) ; garde `date_du_jour_garde.rs` verte (aucun `Utc::now()` neuf) ; `textes_coherents` vert. Ne
déclarer que ce qui a tourné, avec ses chiffres.

## Tâches

- [x] T0 — Étape 0 : relire les types **livrés** par 83-1a, 83-1b, 83-2a, 83-2b et 83-4a contre la section
  « Dépendances » ; tout écart au Change Log, ligne lue citée (noms de champs de `FormulaireTva`, bornes assujetties,
  service non tracé, exigences, fonction de nom de fichier, variante de trace, place réservée de l'écran,
  `inscriptions_suisses`/`numero_tva_a_la_date`/`cle_du_titre_d_avertissement`, conversion publique du solde de 83-1a,
  feature `test-support`, numéro de la ligne de `TABLE_DES_TRACES`, constantes `CHIFFRE_*` de 83-1a pour 220, 221,
  225, 230 et 280 (C-5b-21), `acquisition_fusionnee` de `kesh-report` (visibilité, nom : AC-11), paramètre de suffixes
  de la fonction de nom (C-5b-22), banc `jouer` de `services_motif.rs` (AC-10)).
- [x] T1 — Tests d'abord : unitaires de la conversion (AC-6) et de l'en-tête (AC-4) ; e2e de l'AC-1 à l'AC-11
  (rouges) ; tests ignorés de l'AC-12.
- [x] T2 — `kesh-api` : `kesh-vat` aux dépendances de `crates/kesh-api/Cargo.toml` (sans modifier `kesh-vat`),
  `quick-xml` en dev-dépendance, `kesh-core` avec la feature `test-support` en dev-dépendance (générateur, AC-6) ; `services/vat_xml.rs` (service, conversion, compte rendu, comparaison 500) ;
  fonction d'audit (C-5b-16) ; variantes d'`AppError` (`VatXmlSubmissionTypeNotServed`, `VatXmlFormNotFileable`,
  `VatXmlRejected`) avec leur statut et `details` ; handler `export_vat_xml` dans `routes/vat_periods.rs` ; montage
  dans `lib.rs`.
- [x] T3 — `kesh-i18n` : clés de l'AC-9 et de l'AC-13, quatre catalogues ; garde de textes (AC-9).
- [x] T4 — Frontend : bouton, case, compte rendu (AC-13), tests Vitest, cas E2E, captures.
- [x] T5 — `docs/api-external.md` (AC-14), manuel FR (AC-15).
- [x] T6 — Gates (AC-16), tests XSD au gate local, journal.

## Dev Notes

### Ce que la crate offre (83-5a, done)

- `generate(&VatReturn, &Options) -> Result<Declaration, Rejection>` (`crates/kesh-vat/src/lib.rs:165`) : contrôles de
  forme, contrôles métier, agrégation 383, 500/510 ; **réunit tous** les refus. `Declaration { xml, payable_tax,
  warnings, notices }` (`:127`), `Rejection { errors, warnings }` (`:140`).
- Modèle : `VatReturn` (`model.rs:15`), `GeneralInformation` (`:31`), `SendingApplication` (`:54`),
  `SubmissionType` (`:65`), `FormOfReporting` (`:87`), `TurnoverComputation` (`:106`), `VariousDeduction` (`:148`),
  `EffectiveMethod` (`:185`), `RatedTurnover` (`:231`), `OtherFlowsOfFunds` (`:288`).
- `Finding { code: FindingCode, message, params: Vec<(&'static str, String)> }` (`checks.rs:217`) ; `FindingCode`
  (`:159`, douze codes, `as_str` `:188`) ; `PORTAL_500_510_NOTICE` (`:153`).
- `tax::round`, `Rounding`, `UNITS_PER_CENT`, `ExactAmount::from_units` (`tax.rs:92`, `:78`, `:19`, `:35`).
- `Uid::parse` (`uid.rs:22`), `Timestamp::from_unix_seconds` (`date.rs:104`), `Date::new` (`date.rs:31`).
- Les points non confirmés sont des constantes de la crate ; cette story n'en ajoute aucun.

### Code existant à réemployer, sans dupliquer

- Horloge : `Lecture::horloge()` (`services/poignees.rs:67`), `Horloge::maintenant` (`kesh-core/src/horloge.rs:35`) ;
  `state.horloge` (`lib.rs:128`). Garde de la date du jour : `tests/date_du_jour_garde.rs`.
- Export : `build_content_disposition` (`util.rs:120`), `slugify` (`util.rs:39`), `slugify_max` (`:53`) ; la
  fonction de nom à deux dates de 83-2a (issue de `build_filename`, `routes/reports.rs:1186`) ; patron de handler
  `export_vat_report` (`routes/reports.rs:1031-1080`, span `report_export`, `report_type = "vat-form"`,
  `format = "xml"`).
- Trace : `emit_report_audit` (`services/rapports.rs:1347`, snake_case), `Auteur` (`:479` et suivantes : `cle_api`,
  `detail`), règle « la trace suit le rendu » (`Rapport::exporter`, `:573`). `DetailsTrace` (`:438`) n'est pas
  étendu par cette story si la fonction d'audit dédiée suffit (C-5b-16).
- Erreurs traduites : `errors::t` (`errors.rs:78`), `t_args` (`:86`, marques d'isolation BiDi retirées).
- Numéro TVA et titres des avertissements : `inscriptions_suisses`, `numero_tva_a_la_date`,
  `cle_du_titre_d_avertissement` (`services/formulaire_tva.rs`, posés par 83-2a, C-2-19) — aucune seconde écriture.
- Entités : `VatRegistration.vat_number` (`kesh-db/src/entities/vat_settings.rs:29`, forme normalisée `CHE` + 9
  chiffres, juridiction `:34`) ; `VatYear.consideration` et `round_payable_to_5ct` (`:69`, `:73`) ne sont **pas** lus
  ici (ceux du `FormulaireTva` font foi, AC-2) ; `Company.name`
  (`entities/company.rs:139`), `VatCode.label` (`entities/vat_code.rs:32`).
- Montants en base : `DECIMAL(19,4)` (`20260412000001_journal_entries.sql:42`, `vat_base_amount`
  `20261204000001_journal_lines_vat.sql:75`), quatre décimales admises à la saisie manuelle et à la base déclarée
  (AC-5) — d'où le refus `KESH_AMOUNT_NOT_IN_CENTS` plutôt qu'un arrondi muet.
- Validateur XSD : `crates/kesh-vat/tests/xsd/validate.py` (lxml, réseau coupé, codes de sortie 0/1/2). La branche
  `xmllint` de 83-5a n'a jamais tourné sur la station ; cette story n'emploie que lxml.
- Frontend : `apiClient.getBlob` rend la `Response` brute (en-têtes lisibles) ; `download.ts`.

### Pièges

- **Ne rien recalculer** : un chiffre qui ne vient pas de `FormulaireTva` est un défaut (principe 1 de l'epic). Le
  seul calcul de cette story est la comparaison de l'AC-8, qui ne change pas le fichier.
- **Jamais `business_checks: false`** hors des tests de la crate.
- **Codes par nom** : aucun nom de code du jeu suisse (`TVA`, `IPM`…) dans le code de production ; les tests créent
  leurs codes par genre, chiffre, catégorie, juridiction (consignes de l'epic).
- **Pas de seconde agrégation 383** : la crate agrège ; agréger avant ferait disparaître son avertissement.
- **En-tête HTTP** : valeur ASCII seulement — encoder en pourcent, jamais du JSON brut (des libellés accentués
  casseraient la réponse) ; borner sa taille (`formWarnings` décompté).
- **Mot-clé de fermeture** : aucun dans les commits (consignes) ; aucune issue rattachée.
- **Données réelles** : aucun UID, nom ou montant tiré de données réelles ou du prototype dans les tests ; UID
  fictifs de la plage `CHE10000…` à chiffre de contrôle calculé (comme 83-5a AC-9).

### Splitting préventif

Quatre modules (`kesh-api`, `kesh-i18n`, `frontend/…/vat-form`, `docs/`), sous le seuil ; la règle métier est
celle de 83-1a et de 83-5a, cette story les relie. Pas de découpage ; l'écran est réduit au minimum (C-5b-2) pour
tenir la story.

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `kesh-api` `services/vat_xml.rs` (`#[cfg(test)]`) | conversion ligne à ligne (AC-6) ; zéros omis, 200 écrit ; cumul par taux ; acquisitions non agrégées ; millièmes et taux à trois décimales refusés, refus réunis ; 280 (tri, coupe multioctet) ; longueurs de `productVersion` et de la référence ; invariant TVA-0005 (générateur de 83-1a) ; en-tête aller-retour, bornes de 3 072 et 4 096 octets (pire cas, repli) ; table chiffre ↔ élément close (C-5b-21) ; avertissement bloquant sans `lineId` ; clé de chaque `FindingCode` et de chaque (code, règle), provoqués par `generate` directement (inventaire clos) |
| `kesh-api/tests/vat_xml_e2e.rs` | refus et ordre (AC-1, AC-3, AC-5 : UID et taux d'acquisition non publié réunis ; base déclarée à quatre décimales) ; l'élément 383 à un et à plusieurs taux contre la ligne du PDF (`acquisition_fusionnee` de 83-2a, AC-11) ; scénarios 510, période sans écriture, base négative ; en-têtes, nom (provisoire, rectificatif) ; forme du XML et 500 relu (AC-11) ; `DE` sans effet ; écart grand livre (AC-8) ; arrondi année et paramètre ; type 3 refusé ; trace (session, clé d'API), Consultation, refus non tracés (AC-10) ; messages traduits (deux sens : chaque code provoqué a sa clé) |
| `kesh-api/tests/vat_xml_xsd.rs` (`#[ignore]`) | scénarios de l'AC-11 valides contre le XSD, nombre asserté ; sonde négative nommée ; échec sans variable ou sans lxml |
| `textes_coherents.rs` | garde des clés `vat-xml-finding-*` (AC-9) |
| `kesh-api/tests/` (garde de source, `source_assainie`) | `business_checks: false`, noms de codes du jeu suisse, littéraux 3xx/38x absents de `services/vat_xml.rs`, avec témoin (AC-7) |
| `kesh-api/tests/services_motif.rs` | ligne `formulaire_tva_export_xml` (bras neuf de `jouer`, `requete` sans `format=`), effectifs recomptés (AC-10) |
| `VatFormScreen.test.ts` | AC-13 |
| E2E Playwright (spec du décompte, 83-2b) | téléchargement XML, remarque du portail |

### References

- Conception (hors dépôt) § 4, § 5, § 9.2, § 12 (3.5) ; fiche `83-5a-crate-kesh-vat.md` (API publique, D8 à D10, D13
  à D15) ; fiches `83-1a-…` (AC-9, AC-10, AC-14), `83-1b-…` (AC-2, AC-6, AC-7), `83-2a-…` (AC-1 à AC-3), `83-2b-…`
  (AC-10), `83-4a-…` (AC-6, « Dépendances ») ; registre `epic-83-choix-autonomes.md` (C-0-1, C-1-7, C-1-10, C-1-19,
  Q-1-6, Q-1-8, Q-4-2, Q-4-3).

## Dépendances

| Story | Ce que cette fiche en attend exactement | État |
|---|---|---|
| 83-5a | l'API publique décrite ci-dessus, inchangée | done |
| 83-1a | `FormulaireTva` (`kesh-core/src/accounting/vat_form.rs`), sérialisable, avec : `period { year, number, periodicity, calendarFrom, calendarTill, from, till, provisional }` (`from`/`till` les bornes assujetties, `Option`), `consideration` (`VatConsideration`), `roundPayableTo5ct`, `figures` (liste fixe `CHIFFRES_DU_FORMULAIRE`, 200 … 910, `Decimal`), `suppliesPerRate` (`box`, `category`, `rate: Decimal`, `base`, `tax`), `acquisitions` (une ligne par (chiffre, taux), **non agrégée**), `totals.payable` (exact signé, quatre décimales), `payableRounded` et `acquisitionBase`, `lines` (avec `contributions` par chiffre et `vatCodeId`), `warnings` (`code`, `lineId` **facultatif**, `blocking`) ; `EntreeFormulaire.codes` (`CodeDuFormulaire.label`, C-1a-11) ; invariant 299 = Σ bases 3xx ; la conversion du solde de son AC-10, **publique** (AC-8) ; le générateur `vat_form_generateur` sous la feature `test-support` (C-1a-9) ; constantes `CHIFFRE_*` (200, 205, 235, 289, 299, 400 à 420, 500, 510, 900, 910 ; **pas** 220, 221, 225, 230, 280 : C-5b-21) ; `kesh-core` dépend de `kesh-vat` | ready-for-dev |
| 83-1b | service **non tracé** `formulaire_tva_et_entree(acces, lecture, year: i32, period: &str) -> Result<(EntreeFormulaire, FormulaireTva), AppError>` (et son enveloppe `formulaire_tva`), qui porte les refus `400`/`404`/`409 VAT_FORM_UNAVAILABLE` et exige lui-même l'affichage ; `EXIGENCES_FORMULAIRE_TVA` (affichage, export) ; `routes/vat_periods.rs` et son montage ; année du chemin (`annee_du_chemin`) ; section de `api-external.md` | ready-for-dev |
| 83-2a | fonction de nom de fichier à deux dates (slug `vat-form-filename`, suffixe provisoire), réemployable avec l'extension `xml` (et, C-5b-22, un paramètre de suffixes supplémentaires qu'elle n'a peut-être pas : l'élargir sans changer les noms existants) ; `inscriptions_suisses`, `numero_tva_a_la_date`, `cle_du_titre_d_avertissement` et les titres traduits (C-2-19) ; aides d'export partagées (`validate_format` non employée ici) ; trace d'export du formulaire (clés snake_case, bornes calendaires) et ses lignes 21 et 22 de `TABLE_DES_TRACES` ; la fonction pure `kesh_report::acquisition_fusionnee` (la ligne 383 du PDF, C-2-23, que le test de l'AC-11 compare à l'élément du XML) | ready-for-dev |
| 83-2b | `VatFormScreen.svelte` et sa place réservée *XML* (AC-10) ; section des lignes non comptées ; spec E2E de l'écran ; section `sec:decompte-tva` du manuel | drafted |
| 83-4a | `figures` 410, 415, 420 au sens confirmé (C-4-6) ; avertissements neufs **non bloquants** (`VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT`, `VAT_FORM_CORRECTION_NEGATIVE`, `blocking: false`) ; `corrections` et `nonDeductible` présents mais ignorés ici ; partie B (décision du décideur TVA du 2026-12-06) : le 405 de `figures` porte aussi l'impôt préalable des acquisitions de la famille « investissements » — lu tel quel, rien à coder | ready-for-dev |
| 83-3 | aucune dépendance de code ; le manuel renvoie à la concordance pour l'écart de C-5b-3 | drafted |
| 83-6 | achève le chapitre du manuel (français seul) | drafted |

Si une fiche livrée diverge (noms, champs), le développement suit le code livré et l'écrit au Change Log (T0).

## Notes de version

*(à assembler à la release)*

- **Ajouté** — Le décompte de TVA se télécharge au format XML que le portail de l'AFC importe (eCH-0217 2.0.0) :
  `GET /api/v1/vat-periods/{year}/{period}/xml` et bouton *XML* de l'écran du décompte. Le fichier se remplit depuis
  le formulaire tiré du grand livre ; Kesh refuse un formulaire qui laisse des lignes non comptées, réunit tous les
  refus de l'AFC qu'il sait contrôler (TVA-0005 à TVA-0007, chiffre de contrôle de l'UID) et dit les avertissements
  (période inhabituelle, ligne 383 unique, écart entre l'impôt du grand livre et celui du fichier, période en cours).
  Décompte rectificatif (type 2) servi ; concordance annuelle (type 3) à venir avec les décomptes déposés.
- **À savoir** — Le portail de l'AFC affiche à l'import un avertissement d'écart sur le chiffre 500 ou 510 : il est
  connu et faux ; le manuel l'explique.
- **À savoir — limites acceptées** (décisions du décideur TVA du 2026-12-06) : le décompte de concordance annuelle
  (type 3) est refusé jusqu'aux décomptes déposés (Epic 84) ; quand l'impôt calculé par le fichier (base × taux)
  diffère de celui du grand livre (lignes de TVA passées), Kesh le signale par un avertissement, sans refuser le fichier
  ni proposer d'écriture d'ajustement : l'écart se lit et se corrige à la concordance.

## Questions produit (au registre par l'orchestrateur)

- **Q-5b-1** — 500 du XML (base × taux) et 500 du grand livre (lignes passées) : la fiche passe celui de la crate et
  avertit de l'écart (C-5b-3). Le mainteneur veut-il un seuil au-delà duquel le fichier est refusé, ou une écriture
  d'ajustement proposée ? **Tranchée par le décideur TVA le 2026-12-06** : écart signalé, ni seuil ni écriture ;
  limite acceptée, aux notes de version.
- **Q-5b-2** — Types servis : 1 et 2 ; 3 refusé jusqu'à l'Epic 84 (C-5b-4). Le type 2 sans contrôle qu'un premier
  dépôt existe convient-il ? **Tranchée par le décideur TVA le 2026-12-06** : type 3 refusé jusqu'à l'Epic 84 ; limite
  acceptée, aux notes de version.
- **Q-5b-3** — Bornes du fichier : assujetties (C-5b-5), d'où un TVA-0003 quand l'inscription commence en cours de
  période. Bornes calendaires préférées ?
- **Q-5b-4** — Période en cours : fichier servi avec avertissement (C-5b-6), ou refus ?
- **Q-5b-5** — UID tiré de l'inscription TVA ; `companies.ide_number` ignoré. Faut-il avertir quand les deux
  diffèrent ?
- **Q-5b-6** — Tous rôles (C-5b-17), comme les autres exports du décompte ; restreindre le XML au Comptable ?
- **Q-5b-7** — *(Sans objet depuis le 2026-12-06 : Q-1-8 est tranchée par le décideur TVA — diminution au chiffre et au
  taux anciens tant que le formulaire les porte, calcul de 83-1a ; AC-8. Texte d'origine :)* Q-1-8 (diminution
  post-2024 d'une vente de 2023) reste ouverte : la fiche la rend visible par
  l'avertissement d'écart, sans la trancher. **Non bloquante pour le développement** *(validation P2 : la règle de
  l'epic est de ne jamais attendre une question produit ; le registre disait « avant 83-5b »)* : la route sert le
  formulaire de 83-1a quelle que soit la réponse (c'est 83-1a qui déciderait du chiffre et du taux d'une diminution),
  et l'avertissement d'écart reste juste dans les deux cas. Registre : à reporter par l'orchestrateur.
- **Q-5b-8** *(validation P3)* — Si le XSD refuse un décompte sans ligne de taux (période sans écriture) ou une base
  de taux négative (AC-11, AC-12) : Kesh refuse-t-il ce cas par un contrôle `KESH_` neuf, ou l'écrit-il autrement ?
  Non bloquante : la question ne naît que si le validateur refuse, et le scénario reste au jeu (AC-11).

## Dev Agent Record

### Agent Model Used

Agent de développement (bmad-dev-story, mode non interactif), 2026-12-07 et 2026-12-08.

### Debug Log References

Journaux sous `kesh-gate-logs/epic-tva/epic-83/e835b/` (hors dépôt) : `cible1` à `cible4` (nextest ciblées), `xsd`
(tests ignorés de l'AC-12), `final` puis `final2` (nextest complète), `final/` puis `final2/` (gate frontend),
`e2e-final/` (Playwright), `clippy-ws.log`, `manuel-user.log`, captures sous `captures/`.

### Completion Notes List

**Étape 0 (T0), lignes lues** — écarts à la section « Dépendances » :
- `formulaire_tva_et_entree(acces, lecture, year: i32, period: &str)` livré (`services/formulaire_tva.rs:150`) ;
  `inscriptions_suisses` (`:262`), `numero_tva_a_la_date` (`:277`), `cle_du_titre_d_avertissement` (`:291`) livrés.
- `PeriodeDuFormulaire { from, till: Option<NaiveDate> }` (`kesh-core/src/accounting/vat_form.rs:742-743`).
- La conversion du solde est publique sous le nom `arrondir_solde(solde: Decimal, cinq_centimes: bool)`
  (`vat_form.rs:924`) : un booléen, non un `Rounding` ; employée telle quelle.
- **83-1a livre des constantes pour 220, 221, 225, 230 et 280** (`vat_form.rs:66-76` : `CHIFFRE_EXONEREES`,
  `CHIFFRE_A_L_ETRANGER`, `CHIFFRE_PROCEDURE_DE_DECLARATION`, `CHIFFRE_EXCLUES`, `CHIFFRE_DIVERS`) : importées, aucune
  constante locale (clause de T0 de C-5b-21).
- `acquisition_fusionnee` est publique et réexportée (`kesh-report/src/lib.rs:124`), rend `Option<MergedAcquisition>`.
- La fonction de nom de 83-2a n'acceptait qu'un suffixe (`routes/reports.rs:1235`, `suffixe: Option<String>`) : élargie
  en `suffixes: Vec<String>` (C-5b-22, C-5b-25) ; les noms du PDF et du CSV ne changent pas (tests de 83-2a verts).
- `kesh-vat` n'était qu'une dev-dépendance (`crates/kesh-api/Cargo.toml:165`) : passée en dépendance normale ;
  `kesh-core` avec `test-support` était déjà en dev-dépendance (`:162`).
- `TABLE_DES_TRACES` : 23 lignes, la dernière `num: 23` (`tests/services_motif.rs:661`) → ligne neuve `num: 24`.
- `EXIGENCES_FORMULAIRE_TVA = EXIGENCES_TVA` (`services/rapports.rs:173`) : export tous rôles, sans MCP.
- Repère de l'écran : `VatFormScreen.svelte:543` ; `usage_export(Svc::FormulaireTva) = Some(Usg::Pdf)`
  (`services_motif.rs:1061`), compatible avec le bras neuf de `jouer`.

**Reprises croisées appliquées** (`reprises-croisees.md`) :
- Manuel = `chapitres/utilisateur/rapports-comptables.tex` ; repère `<!-- 83-5b : bouton XML -->` ; « autres langues »
  sans objet — suivis.
- « La ligne du taux au PDF » pour un seul taux, réemploi de `acquisition_fusionnee` : `les_scenarios_par_la_route`
  (deux taux) et `l_element_383_a_un_seul_taux` appellent la fonction, sans recalcul.
- Fonction de nom avec paramètre de suffixes : faite ici (C-5b-25).
- L6 (220 ou 302 négatif) : scénarios « base d'un taux négative » et « exportation négative », **valides contre le
  XSD** — Q-5b-8 ne naît pas.
- Q-5b-1, Q-5b-2 : limites déjà aux notes de version de la fiche.
- Q-4a-1 : le neuvième code (`VAT_FORM_RATE_OF_OTHER_PERIOD`) est non bloquant, compté à `formWarnings`, sans effet
  sur le XML.
- 83-6 AC-5 (codes `KESH_*` et `FindingCode`) : documentation laissée à 83-6 ; voir l'écart 6.

**Livré** : route `GET /api/v1/vat-periods/{year}/{period}/xml` (`export_vat_xml`) ; service `services/vat_xml.rs`
(`xml_tva`, conversion pure `vers_vat_return`, `TABLE_DES_CHIFFRES`, texte du 280, clés par (code, règle), compte
rendu encodé, comparaison du 500) ; trace `tracer_export_xml_tva` ; trois variantes d'`AppError` ; messages des quatre
catalogues ; garde G34 ; `VatFormXmlExport.svelte` et `vat-xml.api.ts` ; `api-external.md` ; manuel FR
(§ `sec:decompte-tva-xml`).

**Écarts à la fiche** :
1. Le nom du fichier est composé par le handler, depuis les éléments que porte `XmlTva` (C-5b-23).
2. Les provocations de l'AC-9 vivent dans `tests/common/constats_xml.rs`, lu par G34 (C-5b-27).
3. Vitest de l'AC-13 dans `VatFormXmlExport.test.ts` et `vat-xml.api.test.ts`, deux cas dans `VatFormScreen.test.ts` ;
   une ligne d'import hors du repère de `VatFormScreen.svelte` (C-5b-28).
4. Encodage de l'en-tête réduit aux contrôles, à l'espace, à `%` et au non-ASCII (C-5b-26) : avec l'ensemble
   d'`encodeURI`, le pire cas dépassait 3 072 octets (constaté par le test).
5. Clé neuve `vat-form-xml-warning-generic` ; `sitesTotal` 4517 → 4524.
6. Gardes existantes complétées : `configuration_transmise.rs` (les codes `KESH_*` ne sont pas des variables
   fantômes ; liste lue de `CodeKesh::ALL`), `vat-refusals.test.ts` (trois refus `VAT_XML_*` au tableau des codes),
   `services_motif.rs` (vingt fichiers sous `services/`).
7. Numéro TVA de la fixture de `services_motif.rs` → UID fictif valide (C-5b-30).
8. Méthode : deux modifications faites par script (`services/mod.rs`, un bloc de `vat_xml_e2e.rs`) avant le rappel de
   la consigne ; tout le reste par l'outil d'édition. Les tests Rust ont été écrits avec le code, non constatés rouges
   avant lui ; les tests Vitest et e2e ont, eux, rougi puis été corrigés au fil du développement.

**`CALCULATION_OVERFLOW` exempté de l'inventaire de G34** : aucune entrée construite ne l'atteint
(`crates/kesh-vat/src/tax.rs`, `tax_of` : base `i64` × taux ≤ 10 000 × 10⁶ en `i128` ; entrées bornées par
`MAX_ABS_CENTS`, `checks.rs:71`).

**Garde de l'AC-7** : `grep -rn "business_checks: false" crates/kesh-api/src` → 0 ligne ; garde de source et témoin
verts.

**Q-1-8 (AC-8)** : la diminution 2024 d'une vente 2023 paraît au taux ancien (7.7, −100.00) et ne produit **pas**
l'avertissement d'écart.

**Gates réellement exécutés** (place 1, serveur dev2) :
- `cargo fmt --all -- --check` : vert.
- `cargo clippy --workspace --all-targets -- -D warnings` : vert à `9930a79ea` (les deux commits suivants ne touchent
  que des tests, recompilés par la nextest complète).
- nextest complète (profil `ci`, base remise à zéro) au dernier commit de code `038db7919` : **8033 exécutés, 8033
  passés, 26 ignorés**. Passage précédent à `9930a79ea` : 8032/8033, rouge `configuration_transmise::fantomes`,
  corrigé en `7501ef95f` (binaire rejoué 35/35).
- Tests XSD (`--run-ignored only`, `KESH_ECH0217_DIR`, lxml) : 2/2 — onze scénarios « valide : » et la sonde négative
  refusée, sortie nommant `totalConsideration`.
- `front.sh` : check, lint-i18n-ownership, test:unit **427 fichiers, 7525 tests**, build — verts.
- E2E `vat-form.spec.ts` (port 3838) : 1/1 passé, cas XML compris.
- Manuel : PDF régénéré hors dépôt, `pdftotext` aplati : « Le fichier XML pour le portail de l’AFC », « Cet
  avertissement est connu et faux », « Cochez Décompte rectificatif pour remplacer » trouvés.

**Captures (thème clair)**, `kesh-gate-logs/epic-tva/epic-83/e835b/captures/` : `09-xml-bouton-au-repos.png`,
`10-xml-compte-rendu.png`, `11-xml-refus-422.png`, `12-xml-non-deposable.png`.

### File List

- `Cargo.lock`, `crates/kesh-api/Cargo.toml`
- `crates/kesh-api/src/errors.rs`, `src/lib.rs`, `src/routes/reports.rs`, `src/routes/vat_periods.rs`,
  `src/services/mod.rs`, `src/services/rapports.rs`, `src/services/vat_xml.rs` (neuf), `src/services/vat_xml_tests.rs`
  (neuf)
- `crates/kesh-api/tests/common/mod.rs`, `tests/common/xml_tva.rs` (neuf), `tests/common/constats_xml.rs` (neuf),
  `tests/vat_xml_e2e.rs` (neuf), `tests/vat_xml_xsd.rs` (neuf), `tests/services_motif.rs`, `tests/textes_coherents.rs`,
  `tests/configuration_transmise.rs`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `frontend/src/lib/features/vat-form/VatFormXmlExport.svelte` (neuf), `VatFormXmlExport.test.ts` (neuf),
  `vat-xml.api.ts` (neuf), `vat-xml.api.test.ts` (neuf), `VatFormScreen.svelte`, `VatFormScreen.test.ts`
- `frontend/src/lib/features/journal-entries/vat-refusals.test.ts`, `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/tests/e2e/vat-form.spec.ts`
- `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`
- `_bmad-output/implementation-artifacts/epic-83-choix-autonomes.md`, cette fiche

## Change Log

- 2026-12-06 — Fiche créée (`drafted`, bmad-create-story en autonomie) : 16 AC, choix C-5b-1 à C-5b-17, questions
  Q-5b-1 à Q-5b-7 ; Q-1-6 tranchée par C-5b-3 ; écran minimal dans la story (C-5b-2) ; quatre modules, sans
  découpage. Validation à lancer.
- 2026-12-06 — **Validation P1** (passe complète, modèle A ; fiche relue contre la conception, les fiches 83-1a,
  83-1b, 83-2a, 83-2b, 83-4a et le code de la tête `8b9957951`) : **0 CRITICAL, 0 HIGH, 12 MEDIUM, 10 LOW** avant
  remédiation, tous remédiés dans la fiche ; aucun recyclage (première passe ; cinq MEDIUM sont des reprises des
  remédiations de 83-1 P4/P5 et de 83-2a P1, les autres de la conception d'origine). MEDIUM : (1) `period.registeredFrom/Till`
  → `period.from`/`period.till` (83-1a AC-14), `None` = invariant rompu (C-5b-5) ; (2) `formulaire_tva` →
  `formulaire_tva_et_entree`, le libellé du 280 vivant dans l'entrée (C-5b-11, AC-2) ; (3) refus 409 : `lineId`
  facultatif (`null`), titre traduit par `cle_du_titre_d_avertissement` de 83-2a (AC-3) ; (4) UID par
  `inscriptions_suisses`/`numero_tva_a_la_date` de 83-2a, non par une seconde lecture (C-5b-7) ; (5) forme et arrondi
  de l'année lus au `FormulaireTva`, non relus (`vat_years.consideration` est une chaîne) (AC-2, AC-6) ; (6)
  `KESH_AMOUNT_NOT_IN_CENTS` : la prémisse « lignes au centime depuis #687 » était fausse (quatre décimales admises à
  la saisie manuelle et à la base déclarée) — cas atteignable, test e2e ajouté, aucun arrondi (TVA-0005 compare au
  centime) (AC-5) ; (7) arrondi du 500 du grand livre par la conversion publique de 83-1a AC-10, sans seconde écriture
  (AC-8) ; (8) `generationTime` par `avec_horloge`, jamais `KESH_TEST_INSTANT` (AC-11) ; (9) test TVA-0007 par une
  **acquisition** de catégorie de test (une vente hors table rend le 409 bloquant) (AC-5) ; (10) clés de message par
  (code, règle), constatations provoquées par `generate` directement, inventaire clos (C-5b-19, AC-9) ; (11) en-tête
  borné à 4 096 octets, test du pire cas et repli (C-5b-20, AC-4) ; (12) générateur de 83-1a employé par la feature
  `test-support` en dev-dépendance (AC-6, T2). LOW : `quick-xml` non déclaré au workspace ; `period_start`/`period_end`
  calendaires dans la trace ; ligne de `TABLE_DES_TRACES` rendue certaine (`Usg::Xml`, recompte) ; nom du fichier aux
  bornes du fichier déclaré (C-5b-18) ; test de la ligne 383 contre `totals.acquisitionBase` (un taux : égal ;
  plusieurs : différent, Q-2-6) et manuel ; nom `VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` ; caractères non XML retirés du
  texte du 280 ; test `DE` sans avertissement par la route ; garde neuve plutôt qu'extension de G33 ; T0 complété.
  Choix neufs C-5b-18 à C-5b-20 (à reporter au registre). Incohérences des fiches sœurs au rapport
  (`kesh-gate-logs/epic-tva/epic-83/83-5b-validate-p1.md`). Statut laissé à `drafted` (MEDIUM rendus : une passe de
  plus est nécessaire).
- 2026-12-06 — **Validation P2** (passe complète, modèle A ; fiche relue contre la conception, `droit-tva.md`, les
  fiches 83-1a, 83-1b, 83-4a (prêtes au développement), 83-2a (après ses P2 à P4), 83-2b, 83-3a, 83-6, les reprises
  croisées de l'epic et le code de la tête `307d92058`) : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 16 LOW** avant remédiation,
  tous remédiés dans la fiche. **Recyclage : trois des quatre MEDIUM viennent de remédiations de la P1 ou de prémisses
  qu'une fiche sœur a changées depuis** (1, 2, 3) ; le quatrième vient de la conception d'origine (4). MEDIUM : (1) le
  test de la ligne 383 (LOW 5 de la P1) comparait l'élément du XML à `totals.acquisitionBase` « total des acquisitions
  du PDF » ; 83-2a (P2, C-2-23, Q-2-6 tranchée) imprime au PDF **la ligne que la crate écrit**, `acquisitionBase`
  n'étant imprimée nulle part, et laisse à 83-5b le test qui compare la ligne du PDF à l'élément (AC-11 : comparaison à
  `kesh_report::acquisition_fusionnee`, sans recalcul ; AC-15 et tableau des tests suivent) ; (2) la ligne
  `formulaire_tva_export_xml` de `TABLE_DES_TRACES` (LOW 3 de la P1, « rendue certaine ») n'était pas jouable : `jouer`,
  `servir!` et `format_de` ne jouent que des `Rapport` par `Export(FormatExport)`, et le XML n'en est pas un (C-5b-16)
  — bras neuf de `jouer` pour `(Svc::FormulaireTva, Usg::Xml)`, `Fin` applicables dites (AC-10) ; (3) C-5b-20 (M11 de la
  P1) bornait la **seule** valeur de l'en-tête à 4 096 octets en citant des mandataires qui refusent 4 Kio **par
  réponse entière** : borne portée à 3 072 pour la valeur et 4 096 pour tous les en-têtes, assertée au pire cas (AC-4,
  C-5b-20) ; (4) AC-6 lisait 220, 221, 225, 230 et 280 par numéro sans qu'aucune constante n'existe (83-1a n'en nomme que
  pour 200, 205, 235, 289, 299, 400 à 420, 500, 510, 900, 910) et C-5b-1 interdit de toucher `kesh-core` : table unique
  chiffre ↔ élément, inventaire clos contre `CHIFFRES_DU_FORMULAIRE`, constantes locales (C-5b-21). LOW : clé de repli
  des codes à règles aux seules variables communes (AC-9) ; `-rectificatif` sans mécanisme dans la fonction de nom de
  83-2a (C-5b-22) ; `Query` typé d'Axum refuserait `submissionType=x` hors du corps de l'API (AC-1 : chaînes jugées à la
  main) ; `{:.2}` et `arrondi_centime_garde.rs` (AC-8) ; `checks.rs:363` → `:397` (AC-5) ; manuel : fichier réel
  `chapitres/utilisateur/rapports-comptables.tex`, « autres langues » sans objet (AC-15, tableau des dépendances) ;
  spec E2E nommée `vat-form.spec.ts` (AC-13) ; `getBlob` rejoue un `GET` sur coupure, d'où `{ retry: false }` (AC-4,
  AC-13) ; scénarios manquants : 510, période sans écriture, base d'un taux négative (AC-11, AC-12) ; garde de source par
  `source_assainie` pour `business_checks: false`, noms de codes et chiffres 3xx (AC-7, patron de 83-3a) ; limites de
  l'UID (deux numéros, deux lectures) assumées (C-5b-7) ; texte du 280 à 49 caractères + `…` (C-5b-11) ; échec de
  `from_unix_seconds` → `Internal` (AC-6) ; refus de la crate masqués par ceux de la conversion, dit (AC-5, AC-15) ;
  Q-5b-7 non bloquante (règle « ne jamais attendre ») ; état des fiches sœurs du tableau des dépendances. Choix neufs
  C-5b-21 et C-5b-22 (à reporter au registre). Incohérences des fiches sœurs au rapport
  (`kesh-gate-logs/epic-tva/epic-83/83-5b-validate-p2.md`). Valeurs grepées dans la fiche (`4 096`, `acquisitionBase`,
  `user-manual`, `autres langues`, `363`, `les langues`) : ne restent que les entrées historiques du Change Log et les
  emplois voulus. Statut laissé à `drafted` (MEDIUM rendus : une passe de plus est nécessaire).
- 2026-12-06 — **Validation P3 (ciblée sur la P2)** (passe ciblée, modèle A ; une seule lentille : les remédiations du
  commit `4dcbe05c6`, relues au code de la tête et contre 83-1a, 83-1b, 83-2a et 83-3a, prêtes au développement) :
  **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW** avant remédiation, tous remédiés. Justes au code : test 383 contre
  `acquisition_fusionnee` (83-2a AC-4 et C-2-23 : fonction pure de `kesh-report`, `Option<MergedAcquisition>` ;
  `kesh-report` déjà dépendance de `kesh-api`, `Cargo.toml:14`) ; bras neuf de `jouer` (compatible avec C-3a-10 :
  `usage_export` en `Option<Usg>` rend `Some(Usg::Pdf)` pour le formulaire, aucune boucle d'export ne joue `Usg::Xml`) ;
  bornes 3 072/4 096 (slug de société borné à 20 caractères, `util.rs:39`, CSP posée sur le seul HTML) ; table de
  C-5b-21 (19 = 15 + 289, 299, 500, 510 ; éléments 220 à 280 du modèle de la crate, `model.rs:107-119`) ; C-5b-22
  cohérent avec 83-2a AC-2 ; paramètres en chaînes (patron `validate_format(&Option<String>)`, `reports.rs:273`) ;
  `{:.2}` (garde à liste close par fichier, `Amount::Display` `amount.rs:82`, `format_two_decimals` réexporté
  `types/mod.rs:13`) ; `{ retry: false }` (`api-client.ts:431`, `:654`) ; `bounded_token` (`checks.rs:253`) ;
  TVA-0005 `:397` ; montants négatifs admis par la crate. LOW : (1) AC-10 : `Fin::RenduEnEchec` « une demande que la
  crate refuse » impossible (`Fin` ne porte qu'une `Trace`) → panique nommée pour `Aucune` et `RenduEnEchec` ; `Usg::Xml`
  impose un bras aux `match` exhaustifs `format_de`, `servir!`, bras `BalanceAgee` ; `requete` sans `format=` ; `Releve`
  aux bornes calendaires ; (2) AC-11 : l'élément `acquisitionTax` ne porte que taux et base (`xml.rs:163-167`), « l'impôt
  relu » n'existe pas → taux et base comparés à `line`, `Some` asserté ; (3) AC-11/AC-12 : aucune conduite si le XSD
  refuse un scénario neuf → scénario gardé, Q-5b-8 ; (4) récapitulatif des tests sans la garde de source (AC-7) ni la
  ligne de `services_motif.rs` (AC-10). Valeurs grepées (`RenduEnEchec`, `l'impôt de l'unique`, `format=`) : seules
  restent les phrases neuves. Question neuve Q-5b-8 (à reporter au registre). Rapport :
  `kesh-gate-logs/epic-tva/epic-83/83-5b-validate-p3.md`. Aucun finding au-dessus de LOW : validation terminée,
  statut `ready-for-dev`.
- 2026-12-06 — **Décisions du décideur TVA (2026-12-06)** appliquées : **Q-5b-1 tranchée** (écart entre le 500 du XML et
  celui du grand livre signalé, ni seuil ni écriture d'ajustement) et **Q-5b-2 tranchée** (type 3 refusé jusqu'à
  l'Epic 84) — C-5b-3, C-5b-4 et les questions annotés, **limites acceptées** ajoutées aux notes de version ;
  **Q-1-8 et Q-1-3 tranchées** (calcul de 83-1a : diminution au code de la ligne diminuée, exportation négative au 220
  et jamais au 235, vente ancienne au chiffre et au taux anciens tant que le formulaire les porte) — AC-8 modifié : le
  test du cas Q-1-8 constate désormais l'**absence** d'avertissement d'écart quand la diminution est au taux ancien
  (et sa présence si le formulaire ne porte plus le chiffre ancien), au cas livré par 83-1a ; Q-5b-7 sans objet.
  Dépendance 83-4a complétée (partie B : le 405 porte aussi la déduction des acquisitions « investissements »).
  Statut inchangé.
- 2026-12-08 — **Développement** (bmad-dev-story) : route, service, conversion, compte rendu, messages, garde G34,
  écran minimal, documentation et manuel ; commits `9930a79ea` (code et tests), `b1dcf30d4` (docs), `7501ef95f` et
  `038db7919` (deux gardes existantes complétées). Étape 0 et reprises croisées au Dev Agent Record, lignes lues
  citées (constantes 220 à 280 livrées par 83-1a : importées ; `arrondir_solde` à booléen ; fonction de nom élargie
  à une liste de suffixes). Choix neufs C-5b-23 à C-5b-30 au registre. Gates : nextest complète 8033/8033, XSD 11
  scénarios valides et sonde négative, gate frontend 7525/7525, E2E `vat-form.spec.ts` 1/1, clippy du workspace
  vert. Q-5b-8 ne naît pas (base négative et exportation négative acceptées par le XSD). Statut `review`.
- 2026-12-08 — **Revue de code P1** (passe complète, modèle A ; rapport `kesh-gate-logs/epic-tva/epic-83/83-5b-review-p1.md`) :
  **0 CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW**. Prémisses relues au code avant correction. **Corrigés** : M1 (le détail du
  chiffre affiche à quatre décimales un montant à reste sous le centime, à deux sinon — `VatFormLinesTable.svelte`,
  test Vitest `100.0050`) ; M2 (le refus `KESH_AMOUNT_NOT_IN_CENTS` porte `box` et `rate` en plus de `element` et
  `value`, `none` quand sans objet ; quatre messages à sélecteur sur `box` ; clé inscrite à
  `SELECTEURS_RESOLUS_COTE_SERVEUR` de `kesh-i18n` — premier gate nextest rouge sur ce garde, le seul échec de 8033 ;
  `api-external.md`, tests unitaire et e2e) ; L1 (ligne `axum` de `Cargo.toml` rétablie) ; L2 (G34 compare les
  valeurs de `rule` lues au source de `kesh-vat` au relevé) ; L3 (pire cas mesuré avec l'en-tête `date` et un nom de
  société au slug de 20 caractères ; `api-external.md` ne promet plus l'absolu) ; L4 (paramètre répété : `400
  VALIDATION_ERROR` au corps de l'API, test e2e) ; L5 (manuel : seconde limite de l'UID ; `api-external.md` : « une
  fois les refus de Kesh corrigés ») ; L6 (écran : `details.warnings` d'un `422` affichés, test Vitest) ; L7
  (doc-commentaire aligné sur l'ordre des `lines`). **Rejetés** : aucun. **Renvoyé en issue** : le doublon
  `caractere_xml` de la règle `xml_char` privée de `kesh-vat` (la crate n'est pas modifiée, C-5b-1) — texte proposé
  au rapport de remédiation. Valeurs grepées (`quatre décimales`, `params.element`, `element`) : manuel et
  `api-external.md` traités. Gates au dernier commit de code : fmt ; clippy du workspace vert ; nextest complète
  **8033/8033** (26 ignorés) ; gate frontend 427 fichiers, **7527/7527**, check, lint-i18n-ownership et build verts ;
  E2E `vat-form.spec.ts` 1/1. Journaux `e835b/final4*`.

- **Revue de code P2** (2026-12-08, passe ciblée sur `64bd342d9`, modèle A) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW —
  boucle de revue terminée. Lot des LOW par l'orchestrateur : L1 (AC-5 : paramètres `box, element, rate, value`) et
  L4 (manuel : « première limite », « seconde limite ») corrigés en texte ; L2 (G34 compare des noms de règle, non des
  couples) et L3 (refus d'une ligne par taux sans chiffre nommé pour une acquisition) proposés en issues P3. Trend :
  P1 complète 0/0/2/7 → P2 ciblée 0/0/0/4. Gate final au dernier commit de code `64bd342d9` : nextest complète
  8033/8033, clippy vert, front.sh vert (Vitest 7527), E2E vat-form 1/1, XSD local 2/2. Statut : done.
