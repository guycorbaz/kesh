# Story 86-6 — Taux forfaitaires

Status: moved

> **Sortie de l'Epic 86** (registre, C-0-18) : cette story passe à un epic de suite (« Taux forfaitaires »,
> proposé au mainteneur), qui reprend la fiche, la renumérote et termine sa validation (P1 faite dans l'Epic 86 :
> 0/2/5/3, remédiée ; P2 non faite). Les renvois « 86-x » sont ceux de l'Epic 86 au départ (86-1 → 86-1a et 86-1b,
> 86-4 → 86-4a et 86-4b, 86-5a → 86-5a1 et 86-5a2).

<!-- Fiche écrite par bmad-create-story le 2026-12-10, en autonomie (mode non interactif), sur `epic/tva-6-tdfn`
(tête 403b05fe3 ; le code de `crates/`, `frontend/` et `docs/` y est identique à 75f6a73c5 : Epics 81, 82, la partie
« gels » de l'Epic 88, l'Epic 83 jusqu'à 83-5b, stories 84-1 à 84-5). Fiches sœurs : **aucune n'existait** à
l'écriture (86-1, 86-2, 86-3, 86-4, 86-5a, 86-5b, 86-7, 86-8 non écrites) ; ce que cette story attend de chacune est à
la section « Dépendances », écrit d'après les noms partagés du fichier d'epic, et se recontrôle à la validation et à
l'étape 0 (T0). Lignes citées : ce commit. -->

## Story

En tant qu'**association assujettie à la TVA qui décompte selon la méthode des taux forfaitaires**,
je veux régler une année en taux forfaitaire (Kesh avertit des périodicités que le droit n'a pas confirmées, sans les refuser), saisir mes ventes
TVA comprise sous le code de chaque activité, puis obtenir le formulaire, le XML `simpleTaxRateMethod` et le dépôt de
chaque période exactement comme en TDFN,
afin de remettre mon décompte à l'AFC depuis Kesh, en sachant ce que Kesh ne couvre pas (collectivités publiques et
fondations, acomptes du décompte annuel).

- Epic **86** (« TDFN et taux forfaitaires », TVA-6 de la conception), story **86-6** du découpage du kickoff (C-0-5).
  Fichier d'epic : `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`, ligne 86-6.
- **Serveur et écran** dans la même story (petite story, découpage du kickoff : **ne se découpe pas davantage**).
- **Aucune migration** (celle de l'epic est 86-1 ; `vat_net_rates.method` y déclare déjà `flat_rate`, C-0-2).
- **Contrat de l'API** : ⚠️ un changement de comportement (formulaire, concordance, XML, concordance annuelle et
  dépôts servis pour une année en taux forfaitaire : `200` au lieu de `409 VAT_FORM_UNAVAILABLE`). **Aucune
  périodicité n'est refusée** au taux forfaitaire (Q-6-5) : `rules.periodicitiesByMethod.flat_rate` garde ses quatre
  valeurs — § « Notes de version ».
- **Issue** : la story **ouvre** au développement l'issue de la limite des collectivités publiques et des fondations
  (C-6-7) et ne la ferme pas ; commits en `refs #N` seulement. Aucune autre issue rattachée.

## Ce que la conception et le droit demandent (recopié, fait foi pour le développement)

- **Conception § 1.4, dernier point** : « **Le taux forfaitaire** (art. 37 al. 5 LTVA, art. 97-100 OTVA) emploie la
  même mécanique. Il n'est proposé qu'aux sociétés de type `Association` (`companies.org_type`). Les collectivités
  publiques et les fondations ne sont pas modélisées par `org_type` : c'est une limite écrite, avec une issue. »
- **Conception § 2.2, ligne « Taux forfaitaire »** : « société `Association` ; une période complète au moins — refusé
  hors `Association` ; avertit sur la durée. *Périodicité du taux forfaitaire à confirmer* (non couverte par
  `droit-tva.md`) » (art. 37 al. 5 LTVA ; art. 98 al. 2 et 4 OTVA). Ligne « Périodicité compatible avec la méthode » :
  « **refusé** (le XML le refuserait) » (art. 35 al. 1 LTVA ; eCH-0217 TVA-0003).
- **Conception § 3.1** : « En TDFN et en taux forfaitaire (`simpleTaxRateMethod`, depuis 2025) : 200 est le chiffre
  d'affaires **TVA comprise** (eCH-0217, ch. 3.2). Les chiffres par activité donnent la base TVA comprise × le taux net
  de l'année. Viennent ensuite 415 (corrections) et 500. *La liste exacte des chiffres TDFN depuis 2025 est à
  confirmer*. »
- **Conception § 5** : `simpleTaxRateMethod` par `activityId` (TDFN et taux forfaitaires depuis 2025) ;
  `flatTaxRateMethod` (périodes jusqu'au 31.12.2024) hors périmètre.
- **Conception § 11, risque 3** : « la périodicité du taux forfaitaire […] est une constante de `kesh-vat`, nommée et
  testée, qu'on corrige en un seul endroit ». **§ 12 TVA-6, 6.4** : « méthode réservée aux associations ; mêmes chiffres
  et XML par activité ; limite de `org_type` écrite ».
- **Droit** (`droit-tva.md`) : § 1 — taux forfaitaires : « contre-prestation TVA comprise ; impôt préalable : aucun ;
  collectivités publiques, associations et fondations, sans limite de montant » (art. 37 al. 5 LTVA ; art. 97-100
  OTVA). § 3.2 — trimestrielle : « règle générale » (art. 35 al. 1 LTVA) ; semestrielle : « TDFN » ; mensuelle : « sur
  demande, en cas d'excédent régulier d'impôt préalable » ; annuelle : admise « dans les trois méthodes » (art. 35a
  LTVA) ; acomptes du décompte annuel au taux forfaitaire : un quart, trois échéances (art. 86a LTVA) — **Epic 87**.
  § 4.1 — taux forfaitaires : « au moins une période fiscale complète », annonce 60 jours (art. 98 al. 2 et 4 OTVA).
  § 9.1 — `simpleTaxRateMethod` sert aux deux méthodes dès 2025. § 9.3 — TVA-0003 ne nomme que l'effective et la TDFN.
  § 11 — la périodicité du taux forfaitaire n'y est pas couverte.

## Contexte au code (relevé à 403b05fe3)

### État du code lu

- **Trois énoncés divergents de la périodicité du taux forfaitaire** (C-0-6) :
  1. `crates/kesh-core/src/accounting/vat_settings.rs:224` — `pub const PERIODICITES_TAUX_FORFAITAIRE:
     &[VatPeriodicity] = &VatPeriodicity::ALL;` (doc 220-223 : « l'annuel est confirmé ; à confirmer pour le mensuel,
     le trimestriel et le semestriel ») ; lue par `periodicites_admises` (`:299-305`, bras `FlatRate` `:303`), donc par
     le refus `VAT_PERIODICITY_INCOMPATIBLE` (`controler_annee`, `:1219-1227`) et par `rules.periodicitiesByMethod`
     (`crates/kesh-api/src/routes/vat_settings.rs:580-588`) ; listée dans `CONSTANTES_A_CONFIRMER` (`:289-296`).
  2. `crates/kesh-vat/src/checks.rs:65` — `pub const PERIOD_MONTHS_FLAT_TAX_RATE: [i32; 2] = [3, 12];` (« point non
     confirmé »), lue par le contrôle TVA-0003 en **avertissement** (`:555-559`, `warnings.push` `:567`).
  3. `crates/kesh-core/src/accounting/vat_settings.rs:1063-1069` — avertissement `FLAT_RATE_PERIODICITY_UNCONFIRMED`
     pour `r.periodicity != VatPeriodicity::Yearly` (troisième énoncé : « seul l'annuel est sûr »).
  Tests qui figent l'état actuel : `vat_settings_tests.rs:96-99` (`[M, Q, S, Y]`), `:156-166` (registre), `:607-626`
  (avertissement) ; `crates/kesh-api/tests/vat_settings_e2e.rs:855-870` (`periodicitiesByMethod.flat_rate` = quatre
  valeurs, année `quarterly` acceptée avec l'avertissement).
- **Refus hors `Association`** : déjà posé — `Refus::TauxForfaitaireRefuse` (`vat_settings.rs:771-776`, message
  `:813-817`), à la création ou au passage à la méthode (`:1208-1217`) ; `est_association` lu sous verrou
  (`routes/vat_settings.rs:388`, `:402`, `:422`) ; `rules.flatRateAllowed` (`:597`) ; l'écran n'offre le taux
  forfaitaire qu'à une association et garde celui d'une année déjà réglée
  (`frontend/src/lib/features/vat-settings/vat-settings.validate.ts:21-28`), avec l'explication
  `vat-settings-flat-rate-hint` (`VatSettingsScreen.svelte:556-562`). **Rien à refaire.**
- **Durée minimale** : `FLAT_RATE_TOO_SHORT` (`vat_settings.rs:983-987`, `PERIODES_MIN_TAUX_FORFAITAIRE` `:237`).
  **Rien à refaire.**
- **Ligne codée** : en `FlatRate`, la ligne `tax` d'un code `CH` est refusée (`vat_lines.rs:553-559`) et la validité
  du code par méthode est générique (`c.methods.contains(m)`, `:548-550`, `VAT_CODE_NOT_VALID_FOR_METHOD`) ;
  `VatMethods::contains` (`vat_codes.rs:186-193`) connaît `flat_rate`. Recodage : `vat_recoding.rs:186` traite déjà
  `NetTaxRate | FlatRate`. Assistant : règle 2 (fichier d'epic, « Ce qui existe déjà »).
- **Formulaire** : `motif_d_indisponibilite` (`crates/kesh-core/src/accounting/vat_form.rs:398-412`) refuse toute
  méthode autre qu'effective (`MethodNotServed`, `:403-405`) ; `details.method` posé par
  `crates/kesh-api/src/services/formulaire_tva.rs:84-85` ; la liste des périodes le répète (`:255`). Tests : 
  `vat_form_tests.rs:286-310` ; `crates/kesh-api/tests/vat_form_e2e.rs:382-426` (année 2027 `flat_rate`, attend
  `method_not_served` et `details.method = "flat_rate"`), `vat_concordance_e2e.rs:771-772`, `vat_returns_e2e.rs:552`,
  `:1724`, `vat_annual_e2e.rs:437`. 86-5a lève la TDFN ; cette story lève le taux forfaitaire.
- **XML** : la crate porte déjà `SimpleVariant::FlatTaxRate` (`crates/kesh-vat/src/model.rs:209-214` : « ne s'écrit pas
  dans le XML, mais règle les durées de période admises ») et le contrôle des codes techniques indépendant de la
  variante (`checks.rs:476`) ; la route ne construit qu'`effectiveReportingMethod`
  (`crates/kesh-api/src/services/vat_xml.rs:718`) — 86-5a y ajoute la méthode simple.
- **Nombre de mois d'une périodicité** : `fn mois_par_periode` privée (`vat_form.rs:269-276`) — le symétrique à
  réemployer (DRY, C-6-2).
- **Écran du formulaire** : motif `method_not_served` traduit (`vat-form-labels.ts:73`, `VatFormScreen.svelte:598`).
- **Manuel** : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:502-503` (« les quatre pour le taux
  forfaitaire »), `:509`, `:529`, `:561`, `:641` (« ne se dépose pas encore »). **API** : `docs/api-external.md:2330`
  (`rules`), `:2457-2465` (motifs du formulaire), `:2692-2693` (dépôt), `:3108` (`VAT_PERIODICITY_INCOMPATIBLE` ne
  nomme pas le taux forfaitaire), `:3109`.
- **Refus de périodicité, tel que le code le pose** : `controler_annee` (`vat_settings.rs:1219-1227`) refuse
  `VAT_PERIODICITY_INCOMPATIBLE` à **toute** création et **toute** modification dont la paire (méthode, périodicité)
  n'est pas admise — sans exception pour une paire inchangée. Refuser le mensuel et le semestriel au taux forfaitaire
  aurait donc piégé toute année déjà enregistrée ainsi (plus aucune modification, même sans rapport) et exigé une
  règle neuve, générique à toutes les méthodes (validation P1, finding H2). Rien de tel n'est posé : Q-6-5.

## Le modèle (décisions structurantes)

1. **Une seule source des durées du taux forfaitaire** (C-6-1) : `kesh_vat::droit::PERIODICITES_TAUX_FORFAITAIRE` =
   `[3, 12]` (les durées, en mois, que le contrôle TVA-0003 de la crate tient pour régulières : trimestre et année),
   au registre `CONSTANTES_A_CONFIRMER` de `kesh_vat::droit` ; et `kesh_vat::droit::PERIODICITES_TAUX_FORFAITAIRE_CONFIRMEES`
   = `[12]` (l'annuel, art. 35a LTVA), sous-ensemble testé de la première. `kesh-core` ne déclare **aucune liste** : il
   convertit (`VatPeriodicity::mois`) et lit ; le contrôle TVA-0003 de `kesh-vat` lit la première ; l'avertissement
   `FLAT_RATE_PERIODICITY_UNCONFIRMED` se déclenche pour toute périodicité hors de la seconde.
2. **Aucune périodicité n'est refusée au taux forfaitaire** (Q-6-5, qui remplace Q-6-1) : `periodicites_admises(FlatRate)`
   reste les quatre ; le mensuel, le trimestriel et le semestriel **avertissent** (`to_verify`), l'annuel non. Ni le droit
   lu (`droit-tva.md` § 3.2, § 9.3 : TVA-0003 ne nomme que l'effective et la TDFN, § 11 : non couvert) ni la conception
   (§ 2.2 : « périodicité du taux forfaitaire à confirmer ») n'établissent un refus : « signaler, jamais bloquer, sauf
   certitude ».
3. **Le taux forfaitaire suit le chemin de la TDFN** posé par 86-5a, paramétré par la méthode de l'année : taux lus
   dans `vat_net_rates` pour `method = flat_rate` ; variante `SimpleVariant::FlatTaxRate` ; un seul site de
   correspondance méthode → variante (C-6-4).
4. **Les avertissements de dépassement régulier et de caducité ne visent pas le taux forfaitaire** (Q-6-2) : l'art. 86
   OTVA est une règle de la TDFN (confirmé par la décision Q-3-1 du décideur TVA, point 5).
5. **`method_not_served` n'est plus rendu** par aucune route ; le motif reste dans la liste close (contrat).

## Critères d'acceptation

### A. La constante de droit (kesh-vat)

**AC-1** — `crates/kesh-vat/src/droit.rs` (module de 86-1) déclare :
- `pub const PERIODICITES_TAUX_FORFAITAIRE: [i32; 2] = [3, 12];` — documentée : ce sont les durées que le contrôle
  TVA-0003 attend pour le taux forfaitaire (art. 35 al. 1 let. a LTVA, règle générale trimestrielle ; art. 35a, l'annuel
  admis dans les trois méthodes ; `droit-tva.md` § 3.2), état lu (« déduit, non lu pour le taux forfaitaire :
  `droit-tva.md` § 9.3 ne nomme que l'effective et la TDFN, § 11 ; conception § 2.2 et § 11 risque 3 »), **à confirmer**.
  Elle ne refuse rien : elle règle un avertissement ;
- `pub const PERIODICITES_TAUX_FORFAITAIRE_CONFIRMEES: [i32; 1] = [12];` — documentée (art. 35a LTVA), « Confirmée » ;
  ⚠️ sa doc **ne contient pas** la chaîne « à confirmer » (le balayage du source de 86-1, AC-6, exige que toute constante
  ainsi documentée soit au registre, et celle-ci n'y est pas) ;
- `PERIODICITES_TAUX_FORFAITAIRE` entre au registre `CONSTANTES_A_CONFIRMER` de `kesh_vat::droit`, au format que 86-1 a
  fixé (`ConstanteAConfirmer { nom, valeur, source, etat }`, `valeur: &'static str`) ; sa `valeur` s'écrit `"3, 12"`,
  et la table de correspondance du test de 86-1 (une ligne par entrée : un nom sans ligne fait rougir) reçoit la ligne
  `PERIODICITES_TAUX_FORFAITAIRE` → `[3, 12]` rendu en `"3, 12"` (un tableau n'a pas de `to_string()`).
- Test (kesh-vat, `droit.rs`, `mod tests`) : valeurs exactes ; chaque valeur de `…_CONFIRMEES` appartient à
  `PERIODICITES_TAUX_FORFAITAIRE` ; valeurs dans `{1, 3, 6, 12}`, triées, sans doublon ; le nom figure au registre.

**AC-2** — `crates/kesh-vat/src/checks.rs` : `PERIOD_MONTHS_FLAT_TAX_RATE` (`:65`) est **retirée** ; le bras
`SimpleVariant::FlatTaxRate` du contrôle TVA-0003 (`:555-559`) lit `droit::PERIODICITES_TAUX_FORFAITAIRE`. Sa doc
renvoie à `droit`. Le contrôle reste un **avertissement** (inchangé). Test existant de la crate adapté (aucune
occurrence de `PERIOD_MONTHS_FLAT_TAX_RATE` ne reste : `grep -rn PERIOD_MONTHS_FLAT_TAX_RATE crates/` vide).

### B. Les réglages (kesh-core, kesh-api)

**AC-3** — `kesh-core` ne déclare plus de liste de périodicités du taux forfaitaire :
- `fn mois_par_periode` (`vat_form.rs:269`) devient la méthode publique `VatPeriodicity::mois(&self) -> u32` dans
  `vat_settings.rs` (où vit l'énumération) ; `vat_form.rs` l'appelle (DRY, aucune seconde table) ;
- la constante `PERIODICITES_TAUX_FORFAITAIRE` de `kesh-core` (`:224`) est **retirée** ; `periodicites_admises(FlatRate)`
  rend `&VatPeriodicity::ALL` — comme avant, signature inchangée, aucun appelant ne bouge, aucun `LazyLock` ; la doc de
  la fonction dit pourquoi aucune périodicité n'est refusée (Q-6-5) ;
- le registre `CONSTANTES_A_CONFIRMER` de `kesh-core` (`:289-296`) ne nomme plus `PERIODICITES_TAUX_FORFAITAIRE` et
  renvoie à `kesh_vat::droit` (forme fixée par 86-1, C-0-6) ; le test `les_constantes_a_confirmer_sont_listees_par_leur_nom`
  (`vat_settings_tests.rs:156`) suit ; le test `constante_periodicites_taux_forfaitaire` (`:96-99`) devient
  `periodicites_admises(FlatRate) == [M, Q, S, Y]` (même valeur, plus de constante) ;
- **test de concordance** (`vat_settings_tests.rs`) : pour l'effective et la TDFN, les mois de `periodicites_admises(m)`
  égalent la liste de TVA-0003 (`PERIOD_MONTHS_EFFECTIVE`, `PERIOD_MONTHS_NET_TAX_RATE`) — le refus des réglages et le
  contrôle du XML ne peuvent plus diverger, car ils sont **certains** ; pour le taux forfaitaire : toute périodicité dont
  les mois sont hors de `droit::PERIODICITES_TAUX_FORFAITAIRE` (celle que TVA-0003 avertirait) déclenche
  `FLAT_RATE_PERIODICITY_UNCONFIRMED` aux réglages — **un avertissement du XML est toujours annoncé d'avance** — et
  `…_CONFIRMEES ⊆ PERIODICITES_TAUX_FORFAITAIRE`.

**AC-4** — **Aucun refus de périodicité au taux forfaitaire, aucune année piégée** (Q-6-5) :
- création d'une année `flat_rate` en `monthly` ou `half_yearly` (association) → admise (`201`), avec
  `FLAT_RATE_PERIODICITY_UNCONFIRMED` (`to_verify`) ; passage d'une année existante à ces périodicités de même ;
- `VAT_PERIODICITY_INCOMPATIBLE` reste rendu pour l'effective et la TDFN, inchangé (`controler_annee`, `:1219-1227`) ;
  son message et `docs/api-external.md:3108` ne nomment toujours pas le taux forfaitaire (rien à refuser) ;
- `rules.periodicitiesByMethod.flat_rate` vaut `["monthly", "quarterly", "half_yearly", "yearly"]` (`vat_settings_e2e.rs:855-870`,
  inchangé) ;
- une année `flat_rate` mensuelle ou semestrielle est servie : formulaire (périodes de `periodes_de_l_annee`), XML qui
  porte l'avertissement TVA-0003 non bloquant, dépôt possible. Test e2e : `PUT` `monthly` → `201` averti.

**AC-5** — `FLAT_RATE_PERIODICITY_UNCONFIRMED` (`vat_settings.rs:1063`) se déclenche pour `r.method == FlatRate` et
`!PERIODICITES_TAUX_FORFAITAIRE_CONFIRMEES.contains(r.periodicity.mois())` — plus de « hors annuel » en dur. Code,
nature (`to_verify`) et liste close (`CodeAvertissement::ALL`, dix-neuf) inchangés ; le texte i18n (« autre
qu'annuelle ») reste vrai. Tests : annuel → non ; trimestriel, mensuel, semestriel → averti.

### C. Le formulaire, la concordance, le XML et les dépôts (kesh-core, kesh-api)

**AC-6** — `motif_d_indisponibilite` (`vat_form.rs:398`) sert le taux forfaitaire : après 86-5a (qui lève
`NetTaxRate`), plus aucune méthode n'y est un motif ; l'ordre « méthode, mode, inscription » de 83-1a (C-0-11) reste
pour ce qui demeure (mode, puis inscription). `MotifFormulaireIndisponible::MethodNotServed` reste déclaré (liste close,
`ALL` de quatre, `as_str`, `FromStr`) avec la doc « n'est plus rendu depuis l'Epic 86 ; gardé au contrat ». Test
unitaire : pour toute méthode et tout mode, `motif_d_indisponibilite` ne rend jamais `MethodNotServed` ; une année
`flat_rate` en contre-prestations reçues rend `ConsiderationNotServed` (C-0-11).

**AC-7** — Correspondance méthode → variante : **aucune fonction neuve**. `variante_simple` est écrite complète par 86-5a
(AC-B3, C-5a-20 : `FlatRate` → `Some(FlatTaxRate)`, `match` exhaustif sans `_`, test de la table) ; cette story la
réemploie et le **vérifie à T0** (ligne lue citée). Un second site de correspondance (`if method == FlatRate`) est un
finding. La preuve que la bonne variante est choisie au XML est AC-11 (b).

**AC-8** — Calcul du formulaire en taux forfaitaire (chemin de 86-5a, sans second calcul) : 200 TVA comprise ; une
ligne par activité (`activity_number`, taux de `vat_net_rates` de l'année **pour `method = flat_rate`**, chiffre
d'affaires TVA comprise, impôt = base × taux) ; acquisitions 38x ; 415 ; 500/510 ; diminutions comme en TDFN
(Q-0-2). Un taux de la même activité et de la même année enregistré en `net_tax_rate` **n'est pas lu** : la ligne
d'activité rend `VAT_NET_RATE_METHOD_MISMATCH` et, faute de taux `flat_rate`, `VAT_NET_RATE_MISSING` (bloquant au
formulaire, noms partagés). Test `kesh-core` : deux activités, taux forfaitaires 0,6 % et 4,4 % (synthétiques), une
acquisition, une correction 415, une diminution ; chiffres attendus écrits en centimes.

**AC-9** — `GET /api/v1/vat-periods/{year}/{period}/form` d'une année `flat_rate` (association, convenu, inscrite) →
`200`, `method: "flat_rate"` et les chiffres par activité dans la forme que 86-5a a fixée ; `GET /vat-periods/{year}`
→ périodes `available: true` ; l'export `…/form/export` (PDF et CSV) est servi de même — à T0, relire la garde
provisoire de 86-5a (AC-G4, `export_vat_period_form`) : si 86-5b ne l'a pas levée pour `flat_rate`, cette story la lève,
et un test e2e le garde. Audit `report.generated` inchangé. Les tests e2e qui attendaient `method_not_served` pour
2027 `flat_rate` (`vat_form_e2e.rs:386-391`, `:420-427`, `vat_concordance_e2e.rs:772`, `vat_returns_e2e.rs:552`,
`:1724`, `vat_annual_e2e.rs:437` si son année est `flat_rate`) sont convertis : ils attendent le service, et la
vérification « sens route → variante » (`vat_form_e2e.rs`, `vus`) exclut `MethodNotServed` avec un commentaire qui
renvoie à AC-6.

**AC-10** — Concordance de la période (`…/concordance`) et concordance annuelle (84-5) en taux forfaitaire : servies
comme en TDFN (86-5a), sans changement de règle. Test e2e : une période et l'année.

**AC-11** — XML (`…/xml` et XML d'un décompte déposé) d'une période `flat_rate` : `simpleTaxRateMethod`, une
`suppliesPerTaxRate` par activité (`activityID`, `taxRate` = taux forfaitaire, `turnover` TVA comprise),
construit avec `SimpleVariant::FlatTaxRate` (AC-7). Tests : (a) XSD valide (test XSD réemployé de 83-5a/86-5a) ;
(b) une période **trimestrielle** en taux forfaitaire ne porte **aucun** avertissement TVA-0003 (elle en porterait un
avec la variante `NetTaxRate` : c'est ce qui prouve que la variante est bien choisie, l'élément XML étant le même) ;
(c) une période annuelle de même ; (d) un code technique `T…` au taux de la norme passe, comme en TDFN.

**AC-12** — Dépôts (84-3a), rectificatif (84-4a), concordance annuelle déposée (84-5) en taux forfaitaire : l'instantané
porte `method: "flat_rate"` ; dépôt, gel et rectificatif suivent le chemin de 86-5a ; l'avertissement
`VAT_NET_RATE_CHANGED_AFTER_FILING` (86-5a2) s'applique à un taux `flat_rate` d'une année dont un décompte déposé compte
une ligne de l'activité — jamais un refus (décision du décideur TVA du 2026-12-17, qui remplace le `409
VAT_NET_RATE_FROZEN` d'abord prévu). Test e2e : créer, déposer, modifier le taux → `200` avec l'avertissement, le
décompte déposé inchangé ; rouvrir, rectificatif.

**AC-13** — Années antérieures à 2025 en taux forfaitaire : même comportement que 86-5a pour la TDFN avant 2025
(`flatTaxRateMethod` hors périmètre, constat `SIMPLE_METHOD_BEFORE_2025` de la crate) — un test le vérifie pour
`flat_rate` avec la même attente que celle de 86-5a.

### D. Codes, saisie et parts (kesh-core, kesh-api)

**AC-14** — Codes valides en taux forfaitaire : dans une année `flat_rate`, une ligne au code d'activité valide pour
`flat_rate` est admise (rôle `base`, TVA comprise, sans ligne de TVA) ; un code d'activité valide pour la seule TDFN
est refusé `VAT_CODE_NOT_VALID_FOR_METHOD` (rang 4 existant) ; la ligne `tax` d'un code `CH` reste refusée
(`VAT_TAX_LINE_NOT_ALLOWED`). Tests e2e (`journal_lines_vat_e2e.rs` ou fichier de 86-3), sans code neuf de production.

**AC-15** — Proposition du code à la saisie et recodage (86-3) en taux forfaitaire : la proposition par équivalence lit
l'équivalence de méthode `flat_rate` ; le recodage (82-3) aussi. Tests e2e en `flat_rate` ; code neuf seulement si 86-3
a écrit `NetTaxRate` en dur (alors : le site passe à `NetTaxRate | FlatRate` ou à la méthode de l'année, et
l'inventaire le classe).

**AC-16** — Codes proposés à la création d'une activité (86-1, C-0-9) : pour une société dont `flatRateAllowed` est
vrai, l'équivalence du code de vente suisse de même catégorie vers le code d'activité est proposée **aussi pour
`flat_rate`** (et l'inverse vers `effective`), comme pour `net_tax_rate` ; pour une autre société, aucune équivalence
`flat_rate` n'est proposée. Proposée, jamais créée d'office (« un appariement propose »). Si 86-1 le fait déjà, AC-16 se
réduit à ses tests.

**AC-17** — Parts des activités (`GET /api/v1/vat-activities/shares?year=`, 86-3) d'une année `flat_rate` : les parts
sont rendues, **sans** `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` (dépassement régulier) ni `VAT_NET_RATE_LAPSED` (caducité),
qui portent chacun sur trois années civiles closes de suite (décision Q-3-1) (Q-6-2, tranchée par C-0-13 du
registre) ; `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH` restent. **Le filtre et son test e2e sont de 86-3**
(C-0-13 ; son test « année `FlatRate`, activité à 30 % sans taux propre **trois années** → parts, aucun avertissement »
avec la sonde positive en `NetTaxRate`, 86-3 AC-9 et AC-11) : cette story ne les écrit pas une seconde fois ; elle les **vérifie à T0** (ligne lue citée)
et n'ajoute un test que s'il manque.

### E. L'écran (frontend)

**AC-18** — *Paramètres → TVA* : **aucun changement de code** (rien n'est refusé, Q-6-5). Pour une association, la méthode
« Taux forfaitaire » offre les périodicités que `rules.periodicitiesByMethod.flat_rate` rend (les quatre), lues par
`periodicitiesFor`, sans liste recopiée ; l'avertissement du serveur s'affiche comme les autres. Vitest : un test de
non-régression dans `vat-settings.validate.test.ts` (la liste offerte égale celle de `rules`, quelle qu'elle soit :
fixture à deux valeurs et fixture à quatre).

**AC-19** — *Écran des activités* (86-2), taux par année : la méthode d'un taux neuf vaut par défaut la méthode de
l'année si elle est réglée en TDFN ou en taux forfaitaire (déjà posé par 86-2, C-2-9) ; « Taux forfaitaire » n'est offert
que si `rules.flatRateAllowed` ou si l'année (ou le taux édité) est déjà en taux forfaitaire (même règle que les
réglages, `methodsOffered`). **La section des activités ne reçoit aujourd'hui que `years`** (reprise croisée de 86-2) :
cette story lui ajoute `flatRateAllowed`, passé par `VatSettingsScreen` depuis `rules` (une seule lecture de `rules`,
aucun second appel). Le serveur ne refuse pas (Q-6-3). Vitest : composant avec `flatRateAllowed` faux et vrai ; taux
déjà en `flat_rate` d'une société qui n'est plus association → option conservée.

**AC-20** — *Formulaire de décompte* (86-5b) d'une période en taux forfaitaire : l'écran par activité de 86-5b, avec
l'en-tête de méthode « Taux forfaitaire » (le `vatMethodLabel` existant, `VatFormScreen.svelte:556-557`) et la colonne
du taux intitulée **« Taux forfaitaire »** (au lieu de « Taux net », `vat-form-column-net-rate` de 86-5b), choisie au
**même site** que celle de 86-5b par un `match` exhaustif sur la méthode simple ; PDF et CSV de même (le titre
`vat-form-pdf-title-flat-rate` existe déjà, C-5b-8) ; détail des lignes comptées, avertissements, dépôt depuis l'écran sans changement. Le
motif `method_not_served` garde sa traduction (contrat) mais n'est plus montré. Vitest (`VatFormScreen.test.ts` : les
cas `method_not_served` avec `flat_rate` deviennent un formulaire servi ; un test garde le libellé du motif).

**AC-21** — E2E : `vat-settings.spec.ts` (association : année en taux forfaitaire trimestrielle enregistrée avec
l'avertissement « à confirmer » ; année mensuelle admise par l'API, averte) ; `vat-form.spec.ts` (période en taux forfaitaire
servie, une ligne d'activité, XML téléchargé qui contient `simpleTaxRateMethod`) ; `vat-returns.spec.ts` (dépôt d'une
période en taux forfaitaire). Données par l'API (aides de 86-5b, `vat-form-fixtures.ts`), société de type
`Association` créée par l'aide existante.

### F. Textes, documentation, limite

**AC-22** — i18n, quatre locales (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), bloc de la story : **deux**
clés neuves — `vat-form-column-flat-rate` (« Taux forfaitaire », nom aligné sur `vat-form-column-net-rate` de 86-5b) et
`vat-activities-rate-flat-rate-not-offered` (aide de AC-19 : « Le taux forfaitaire est réservé aux associations dans
Kesh ») — avec leurs replis dans les `*-labels.ts`. **Pas** de clé d'en-tête de méthode : `vatMethodLabel` (clé
existante `vat-method-flat-rate`) la rend déjà. La clé `vat-settings-warning-flat-rate-periodicity-unconfirmed` reste
inchangée (« autre qu'annuelle » est exact). `sitesTotal` de `i18n-keys.test.ts` **recompté** depuis la source. Les noms
définitifs des clés de 86-5b sont repris s'ils existent déjà (une clé, pas deux).

**AC-23** — Manuel FR (`.tex` seulement, sans PDF) : `rapports-comptables.tex` — `:503` (« les quatre pour le taux
forfaitaire (seul l'annuel y est confirmé…) ») reste exact et se **vérifie** ; `:509` (« Ce que Kesh refuse : une
périodicité que la méthode n'admet pas ») précise que cela vise l'effective et la TDFN, et que le taux forfaitaire
**avertit** ; `:529`, `:561`, `:641` : le taux forfaitaire est servi (formulaire, concordance, dépôt) ; un paragraphe
« Le taux forfaitaire » : même saisie et même formulaire qu'en TDFN, taux saisis par activité et par année avec la
méthode « taux forfaitaire », **limites** : (1) les collectivités publiques et les fondations, que la loi admet, ne sont
pas modélisées (Kesh ne l'offre qu'au type *Association*) — issue citée par son numéro ; (2) les acomptes du décompte
annuel ne sont pas tenus (Epic 87) ; (3) les périodicités du taux forfaitaire autres qu'annuelle sont un point de droit à
confirmer (Kesh avertit, ne refuse pas). Le manuel est vérifié contre le code par la revue (PDF régénéré à la release
seulement).

**AC-24** — `docs/api-external.md` : `:2330` (`periodicitiesByMethod.flat_rate`) **inchangé** (les quatre), vérifié ;
`:2457-2465` et `:2692-2693` (le taux forfaitaire est servi ; `method_not_served` n'est plus rendu, gardé au contrat) ;
`:3108` (`VAT_PERIODICITY_INCOMPATIBLE` : « effective, TDFN » — ajouter « le taux forfaitaire n'en refuse aucune, il
avertit par `FLAT_RATE_PERIODICITY_UNCONFIRMED` ») ; la réponse du formulaire en `flat_rate` documentée par renvoi à la
section TDFN de 86-5a ; mention « *(depuis la release de l'Epic 86)* ».

**AC-25** — Issue de la limite (C-6-7), ouverte au développement par le gabarit `feature_request.yml` (labels
`enhancement`, `triage`, priorité P3), titre « Taux forfaitaires : collectivités publiques et fondations non
modélisées par le type de société » ; son numéro est écrit au manuel (AC-23), au Dev Agent Record et dans les commits
(`refs #N`) ; **non fermée** par l'epic.

## Tâches

- [ ] **T0 — Étape 0** : relire au code les lignes citées ici (elles ont pu bouger avec les Epics 84, 85 et les
  stories 86-1 à 86-5b) et chaque ligne du tableau « Dépendances » ; écrire au Change Log les écarts et les lignes
  lues. Arrêt si D-1 (`kesh_vat::droit`) ou D-5 (chemin TDFN de 86-5a) manque.
- [ ] **T1 — Tests d'abord** (AC-1 à AC-6, AC-8) : écrire les tests rouges (AC-7 et AC-17 : vérifications à T0).
- [ ] **T2 — `kesh-vat`** (AC-1, AC-2) : constantes, registre, retrait de `PERIOD_MONTHS_FLAT_TAX_RATE`.
- [ ] **T3 — `kesh-core` réglages** (AC-3, AC-4, AC-5) : `VatPeriodicity::mois`, retrait de la constante, registre,
  avertissement lu de `droit`.
- [ ] **T4 — `kesh-core` formulaire** (AC-6, AC-8) : motif ; vérification de `variante_simple` et du filtre de méthode des taux (86-5a).
- [ ] **T5 — `kesh-api`** (AC-9 à AC-13, AC-16) : services du formulaire, du XML, des dépôts ; conversion
  des tests e2e existants ; tests neufs.
- [ ] **T6 — Codes et saisie** (AC-14, AC-15) : tests e2e ; correctifs seulement si l'inventaire trouve un site.
- [ ] **T7 — Écran** (AC-18 à AC-20, AC-18 sans code) et Vitest ; **E2E** (AC-21) ; **captures** (§ Captures).
- [ ] **T8 — Textes** (AC-22 à AC-24) ; **issue** (AC-25) ; inventaire des sites non résolus au Dev Agent Record.
- [ ] **T9 — Gates** (§ Gates) au dernier commit de code ; Dev Agent Record (décomptes recomptés, périmètre déclaré).

## Dev Notes

### Ce que cette story ne fait pas

- Ni le refus hors `Association` ni `FLAT_RATE_TOO_SHORT` (posés par 81-3) ; ni la migration (86-1).
- Ni les **acomptes** du décompte annuel au taux forfaitaire (art. 86a LTVA) : Epic 87.
- Ni l'écriture de décompte (86-7, C-0-4, qui couvre les deux méthodes) ; ni les transitions de méthode (86-8 : le
  passage effective ↔ taux forfaitaire suit les règles de 86-8 ; cette story n'y ajoute rien).
- Ni `flatTaxRateMethod` (avant 2025).
- Ni la modélisation des collectivités publiques et des fondations (issue, C-6-7).

### Pièges

- **Ne pas recopier la liste** des périodicités dans l'écran : `rules.periodicitiesByMethod` fait foi (C-3-15 de 81-3).
- **Ne pas refuser ce que le droit lu n'interdit pas** : un refus de périodicité au taux forfaitaire est un finding
  (Q-6-5) ; la constante `droit` règle un **avertissement**.
- **Ne pas dupliquer le calcul TDFN** : AC-8 passe par la fonction de 86-5a, paramétrée par la méthode ; un `if
  method == FlatRate` qui recopie un calcul est un finding.
- Conversion de types : `droit` est en `i32` (comme `checks.rs`), `mois()` en `u32` ; une seule conversion, dans AC-5.
- L'avertissement TVA-0003 de la crate est **non bloquant** : une année mensuelle (AC-4) dépose avec l'avertissement ;
  ne pas en faire un refus.
- Aucun test existant ne rougit pour la périodicité : `vat_settings_e2e.rs:855-870` et `vat_settings_schema.rs:87`
  restent tels quels.

### Tests prescrits (tests d'abord ; chacun rougit sans le code)

| Test | Fichier | Rougit sans |
|---|---|---|
| valeurs et sous-ensemble des deux constantes, registre | `kesh-vat` `droit.rs` | AC-1 |
| `periodicites_admises(FlatRate) == [M, Q, S, Y]` (remplace `:96-99`) | `vat_settings_tests.rs` | AC-3 |
| concordance : effective et TDFN = TVA-0003 ; taux forfaitaire = tout avertissement du XML annoncé d'avance | `vat_settings_tests.rs` | AC-3 |
| avertissement : annuel non ; trimestriel, mensuel, semestriel oui | `vat_settings_tests.rs` (`:607`) | AC-5 |
| `PUT` `monthly` / `half_yearly` → `201` averti ; `periodicitiesByMethod.flat_rate` = quatre valeurs | `vat_settings_e2e.rs` (`:855`) | AC-4 |
| motif jamais `MethodNotServed` | `vat_form_tests.rs` (`:286`) | AC-6 |
| `variante_simple` (vérifiée, test de 86-5a) | module de 86-5a | AC-7 |
| calcul en taux forfaitaire, taux d'une autre méthode non lu | `vat_form_tests.rs` | AC-8 |
| formulaire, export PDF/CSV, concordance, XML (XSD, sans TVA-0003 en trimestre), dépôt, gel du taux | `vat_form_e2e.rs`, `vat_concordance_e2e.rs`, `vat_returns_e2e.rs`, `vat_annual_e2e.rs`, `vat_xml` | AC-9 à AC-13 |
| codes valides, proposition, recodage en taux forfaitaire | e2e de 86-3 | AC-14, AC-15 |
| équivalence `flat_rate` proposée à une association seulement | e2e de 86-1 | AC-16 |
| parts sans avertissement de dépassement régulier en taux forfaitaire, avec en TDFN (test de 86-3, vérifié) | e2e de 86-3 | AC-17 |
| **multi-société** : la société A (association, `flat_rate`) ne lit pas les taux de B | `vat_form_e2e.rs` | AC-8, AC-9 |
| Vitest réglages (non-régression), activités (`flatRateAllowed`), formulaire | `vat-settings.validate.test.ts`, écran de 86-2, `VatFormScreen.test.ts` | AC-18 à AC-20 |

### Mutations prescrites (chacune rougit au moins un test nommé au Change Log)

- **M1** — `PERIODICITES_TAUX_FORFAITAIRE = [1, 3, 12]` → la constante (AC-1) rougit, et la concordance (AC-3) avec elle si le XML cesse d'être annoncé d'avance.
- **M2** — `periodicites_admises(FlatRate)` restreint à `[Quarterly, Yearly]` (un refus rétabli) → AC-3 et AC-4 rougissent.
- **M3** — `variante_simple(FlatRate) = Some(NetTaxRate)` → AC-11 (b) rougit (TVA-0003 en trimestre).
- **M4** — rétablir `FlatRate` comme motif dans `motif_d_indisponibilite` → AC-6 et AC-9 rougissent.
- **M5** — lire le taux de l'activité sans filtre de méthode → AC-8 (taux `net_tax_rate` dans une année `flat_rate`)
  rougit.
- **M6** — l'avertissement ne se déclenche plus pour le mensuel (ex. : `!= Quarterly`) → AC-5 rougit.
- **M7** — `…_CONFIRMEES = [3, 12]` (sans toucher au reste) → AC-5 (le trimestriel ne doit plus avertir) et le
  sous-ensemble de AC-1 rougissent ; et l'avertissement redevient `periodicity != Yearly` en dur → le test qui lit la
  constante rougit.
- **M8** — avertissement de dépassement régulier levé en taux forfaitaire → le test de 86-3 rougit (la vérification de T0 nomme ce
  test) ; M8 se joue dans la story 86-3.

### Inventaire des sites non résolus

Classe : « un site qui traite la TDFN sans le taux forfaitaire, ou qui énonce une périodicité du taux forfaitaire ».
À inventorier à l'étape 0 et au Dev Agent Record, chaque site classé **résolu** (les deux méthodes simples, ou lu de la
constante), **propre à la TDFN par le droit** (motif écrit), ou **angle mort assumé** :

```sh
grep -rn 'VatMethod::NetTaxRate\|SimpleVariant::NetTaxRate\|"net_tax_rate"' crates/ --include=*.rs | grep -v '/tests/\|_tests.rs'
grep -rn "net_tax_rate\|'flat_rate'" frontend/src --include=*.ts --include=*.svelte | grep -v '\.test\.ts'
grep -rn 'PERIODICITES_TAUX_FORFAITAIRE\|PERIOD_MONTHS_FLAT\|FLAT_RATE_PERIODICITY' crates/ frontend/src docs/
```

Sites connus à 403b05fe3, classés d'avance :
1. `vat_codes.rs:190`, `:199` — validité par méthode, générique : résolu.
2. `vat_recoding.rs:186`, `vat_lines.rs:556` — les deux méthodes : résolu.
3. `vat_settings.rs:302` (`PERIODICITES_TDFN`), `:969`, `:976-980` (`NET_TAX_RATE_TOO_EARLY`, `EFFECTIVE_TOO_EARLY`),
   `:1041` (seuils et nouvel assujetti) — propres à la TDFN par le droit (art. 37 al. 1 et 4 LTVA, art. 78-81 OTVA).
4. `vat_settings.rs:224`, `:1063`, `checks.rs:65` — les trois énoncés : résolus par AC-1 à AC-5.
5. `kesh-db/src/repositories/vat_recoding.rs:1862` — donnée de test du dépôt (`NetTaxRate`) : sans effet, noté.
6. Les sites écrits par 86-1 à 86-5b (calcul par activité, XML, parts, propositions, écran) : classés à T0.
Un site non classé est un finding de revue.

### Modules et taille (règle de splitting)

La story touche **cinq modules** : `kesh-vat` (constantes, TVA-0003), `kesh-core` (réglages, formulaire),
`kesh-api` (services, tests e2e), `kesh-i18n` (quatre catalogues), `frontend` (réglages, activités, formulaire, E2E) ;
`docs/` n'est pas un module. C'est la borne (« plus de cinq » déclenche) : **pas de dérogation**. La lecture des taux
par méthode est déjà de 86-5a (« lecture paramétrée par `reglage.method` », D-5) : cette story n'ajoute rien à
`kesh-db` (si T0 montre le contraire, **signal de splitting à déclarer** à l'orchestrateur avant d'écrire une ligne ;
la nextest complète s'applique de toute façon).

### Captures d'écran (recette visuelle, thème clair, hors dépôt : `kesh-gate-logs/epic-tva/epic-86/captures/86-6/`)

1. *Paramètres → TVA*, association, édition d'une année en taux forfaitaire : liste des quatre périodicités et
   l'avertissement « à confirmer » d'une périodicité autre qu'annuelle (trimestriel choisi).
2. *Paramètres → TVA*, société non association : méthode non offerte et son explication (existant, pour contrôle).
3. Écran des activités : taux d'une année en taux forfaitaire (méthode par défaut).
4. Formulaire d'une période en taux forfaitaire (en-tête de méthode, colonne « Taux forfaitaire »).
5. Dépôt d'une période en taux forfaitaire (étape de confirmation).
Jointes au Dev Agent Record et au prompt de la revue de code.

### Gates (au dernier commit de code)

- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` ;
- **nextest complète** (`scripts/test-fast.sh --ci`), base remise à zéro avant ;
- gate frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`) ;
- **E2E partiel** : `vat-settings.spec.ts`, `vat-form.spec.ts`, `vat-returns.spec.ts`, et `vat-concordance.spec.ts`,
  `vat-annual-reconciliation.spec.ts` s'ils touchent une année `flat_rate` ;
- `gate-ci` et E2E complet : fin d'epic (86-9).
Le Dev Agent Record n'affirme que ce qui a tourné.

### Audit, RBAC, multi-société

- **Aucune route neuve, aucun événement d'audit neuf** : les réglages restent tracés par `vat_settings.changed`, la
  consultation par `report.generated`, les dépôts par les événements de l'Epic 84, les taux par `vat_net_rate.set`
  (86-1).
- **RBAC** inchangé (routes existantes).
- **Multi-société** : taux et activités lus par `company_id` (86-1) ; test AC-8/AC-9 avec deux sociétés.

### Références

- Conception `conception-finale.md` (hors dépôt) § 1.4, § 2.2, § 3.1, § 5, § 11 (risque 3), § 12 TVA-6 (6.4).
- `droit-tva.md` (hors dépôt) § 1, § 3.2, § 4.1, § 9.1, § 9.3, § 11.
- `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md` (noms partagés ; ligne 86-6 ; hors de l'epic) ;
  `epic-86-choix-autonomes.md` (C-0-2, C-0-4, C-0-5, C-0-6, C-0-9, C-0-11, Q-0-2).
- Fiche `81-3-reglages-tva-par-annee.md` (C-3-15, Q-3-1) ; `83-1a`, `83-5a`, `83-5b` ; `84-3a`, `84-4a`, `84-5`.
- CLAUDE.md § Review Iteration Rule, § Règle de splitting préventif, § Test Locally First, § Issue Tracking Rule,
  § Priorités des défauts, § Travailler à plusieurs développeurs, § « Un appariement automatique propose ».

## Dépendances (à recontrôler à la validation et à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 86-1 | Module `crates/kesh-vat/src/droit.rs` (`kesh_vat::droit`, public depuis `lib.rs`) avec le registre `CONSTANTES_A_CONFIRMER` (`ConstanteAConfirmer { nom, valeur: &str, source, etat }`) et son test (table de correspondance nom → valeur rendue, balayage du source des docs « à confirmer ») ; les constantes TDFN de `kesh-core` (`SEUIL_TDFN_*`, `PERIODES_MIN_*`, dont `PERIODES_MIN_TAUX_FORFAITAIRE`) passées dans `droit` et lues par `kesh-core` ; le registre de `kesh-core` réduit à un renvoi. **`PERIODICITES_TAUX_FORFAITAIRE` laissée à 86-6** (noms partagés). Si 86-1 l'a déjà déplacée, AC-1 se réduit à fixer la valeur. |
| **D-2** | 86-1 | `vat_net_rates.method` ∈ {`net_tax_rate`, `flat_rate`}, unique `(activity_id, year)` ; codes d'activité aux méthodes de validité ⊆ {`net_tax_rate`, `flat_rate`} ; codes proposés `ACT<numéro>` valides pour les deux méthodes ; équivalences proposées par méthode (AC-16 : la méthode `flat_rate` pour une association) ; avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` générique en méthode (86-5a2 ; ex-`409 VAT_NET_RATE_FROZEN`, jamais posé). |
| **D-3** | 86-2 | Écran des activités avec la saisie d'un taux par année et son sélecteur de méthode (C-2-9) ; la section ne reçoit que `years` : AC-19 lui ajoute `flatRateAllowed` (D-3 de 86-2 le prévoit). |
| **D-4** | 86-3 | Proposition du code et recodage par l'équivalence de **la méthode de l'année** (pas `net_tax_rate` en dur) ; route `…/shares` qui rend les avertissements **par méthode de l'année** (C-0-13 : ni dépassement régulier ni caducité au taux forfaitaire, avec son test) ; `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH` jugés contre la méthode de l'année. Si 86-3 ne filtre pas ainsi à T0, l'écart se signale à l'orchestrateur (finding de 86-3), il ne se corrige pas ici en double. |
| **D-5** | 86-5a | Le calcul par activité **paramétré par la méthode de l'année** (taux lus pour `method = reglage.method`) ; la levée de `method_not_served` en **un seul site** (`motif_d_indisponibilite`, dont 86-5a laisse `FlatRate` au refus) ; la garde provisoire de l'export (AC-G4) ; la construction de `simpleTaxRateMethod` dans `vat_xml.rs` par une fonction qui reçoit la variante (ou `variante_simple`, AC-7) ; formulaire, concordance, concordance annuelle, dépôt et rectificatif servis en TDFN ; forme de la réponse du formulaire (`method`, chiffres par activité) ; comportement avant 2025 (AC-13) ; constantes des chiffres TDFN (Q-0-2). |
| **D-6** | 86-5b | Écran du formulaire par activité, PDF et CSV ; clés i18n de la colonne du taux et de l'en-tête de méthode (AC-22 en ajoute la variante forfaitaire) ; aides E2E de création d'activité, de taux et de période TDFN (`vat-form-fixtures.ts`), réemployables avec `method: 'flat_rate'`. |
| **D-7** | 86-7, 86-8 | Rien n'est attendu par cette story ; 86-7 couvre le taux forfaitaire (C-0-4) ; 86-8 traite les passages vers et depuis le taux forfaitaire s'il y a lieu. |
| **D-8** | Epic 85 | Rien (documents en taux forfaitaire : 86-4, comme en TDFN). |
| **D-9** | Epic 87 | Acomptes du décompte annuel (y compris au taux forfaitaire) ; formulaire en contre-prestations reçues (C-0-11). |
| **D-10** | Epics 81, 83, 84 | Lignes citées au § « Contexte au code » (81-3 : refus, avertissements, `rules` ; 83-1a : `motif_d_indisponibilite` ; 83-5a : `SimpleVariant`, TVA-0003 ; 84-3a, 84-4a, 84-5 : instantané par méthode). |

## Choix autonomes et questions produit

- **C-6-1** — **Source unique des durées du taux forfaitaire** : `kesh_vat::droit::PERIODICITES_TAUX_FORFAITAIRE = [3, 12]`
  (les durées que TVA-0003 attend, à confirmer ; elle règle un avertissement et ne refuse rien) et `…_CONFIRMEES = [12]`.
  *Motif* : `kesh-vat` avait déjà retenu [3, 12] ; `droit-tva.md` § 3.2 donne le trimestre comme règle générale
  (art. 35 al. 1 let. a) et l'annuel aux trois méthodes (art. 35a). Alternatives : une seule constante `[12]` (le XML
  avertirait pour le trimestre avec « attend 12 mois », faux) ; les quatre sans constante (rien ne règle le XML). Réversible :
  une constante.
- **C-6-2** — **`VatPeriodicity::mois()`** public, remplaçant `mois_par_periode` privée de `vat_form.rs` (DRY) ;
  `periodicites_admises` garde sa signature `&'static` (aucune liste filtrée à construire depuis que rien n'est refusé,
  Q-6-5). Réversible.
- **C-6-3** — **Test de concordance** entre `periodicites_admises` et TVA-0003 : égalité pour l'effective et la TDFN
  (refus certains), « un avertissement du XML est annoncé d'avance » pour le taux forfaitaire ; sans déplacer dans
  `droit` les périodicités confirmées de l'effective et de la TDFN (C-0-6 les laisse où elles sont).
- **C-6-4** — **`variante_simple`** dans `kesh-core` (qui dépend déjà de `kesh-vat`), seul site de correspondance
  méthode → variante. Réversible.
- **C-6-5** — **Retiré** (validation P1) : l'exception de la paire inchangée supposait un refus de périodicité au taux
  forfaitaire (Q-6-1, remplacée par Q-6-5) et reposait sur une lecture fausse de `controler_annee` (le refus vaut à toute
  modification, sans exception pour une paire inchangée). Sans refus, il n'y a rien à excepter.
- **C-6-6** — **`method_not_served` gardé** dans la liste close et au contrat, documenté « n'est plus rendu ».
  Alternative : le retirer (changement de contrat sans gain).
- **C-6-7** — **Issue de la limite** (collectivités publiques, fondations) ouverte au développement, P3, `enhancement`,
  hors plafond du solde (fichier d'epic). Titre fixé en AC-25.
- **C-6-8** — Clés i18n neuves limitées à deux (AC-22) ; libellés de méthode existants (`vat-method-flat-rate`,
  `vatMethodLabel`) réemployés.
- **Q-6-1** — **Remplacée par Q-6-5** (validation P1). Elle refusait le mensuel et le semestriel au taux forfaitaire
  (`VAT_PERIODICITY_INCOMPATIBLE`) sur une déduction que le droit lu ne confirme pas.
- **Q-6-2** — **Avertissements de dépassement régulier et de caducité en taux forfaitaire** : *réponse retenue* — non levés (arbitrage
  confirmé par C-0-13 du registre, appliqué par 86-3) ; la
  règle lue (art. 86 al. 1 et 4 OTVA, `droit-tva.md` § 1.1) est celle de la TDFN, et les art. 97-100 OTVA ne sont pas
  relus sur ce point. Les parts restent affichées. Réversible par un filtre.
- **Q-6-3** — **Taux de méthode `flat_rate` saisi pour une société qui n'est pas une association** : *réponse
  retenue* — l'écran ne l'offre pas, le serveur ne refuse pas (rien de certain : la société peut changer de type) ;
  `VAT_NET_RATE_METHOD_MISMATCH` avertit dès qu'il ne correspond pas à l'année.
- **Q-6-5** — **Périodicités du taux forfaitaire : avertir, jamais refuser** (remplace Q-6-1). *Réponse retenue* : les
  quatre périodicités restent admises ; toute autre qu'annuelle avertit aux réglages (`FLAT_RATE_PERIODICITY_UNCONFIRMED`)
  et, hors [3, 12], au XML (TVA-0003). *Motif* : « signaler, jamais bloquer, sauf certitude » ; la conception § 2.2 range
  « périodicité compatible avec la méthode » parmi les refus parce que le XML la refuse, mais dit la périodicité du taux
  forfaitaire « à confirmer (non couverte par `droit-tva.md`) », et `droit-tva.md` § 9.3 ne nomme que l'effective et la
  TDFN ; refuser sur une déduction pourrait interdire une périodicité légale à une association, sans recours, et piégerait
  toute année déjà enregistrée (81-3 les acceptait avec avertissement). Quand le point sera confirmé, la confirmation
  fait passer la valeur concernée de l'avertissement au refus **en un seul endroit** (`droit` + `periodicites_admises`).
  Réversible.
- **C-6-9** — **`variante_simple` réemployée** de 86-5a (C-5a-20) : AC-7 ne crée rien (DRY).
- **C-6-10** — **AC-17 sans test neuf** : le filtre et son test appartiennent à 86-3 (C-0-13) ; vérifiés à T0.
- **Q-6-4** — **Équivalences `flat_rate` proposées** à la création d'une activité : *réponse retenue* — seulement pour
  une société à qui la méthode est offerte (`flatRateAllowed`) ; toujours proposées, jamais créées d'office.

## Notes de version (à assembler à la release)

- **Taux forfaitaires** : une association qui décompte selon la méthode des taux forfaitaires obtient le formulaire par
  activité, la concordance, le XML eCH-0217 (`simpleTaxRateMethod`) et le dépôt de ses périodes, comme en TDFN.
- ⚠️ **Changement de contrat de l'API** : le formulaire, son export PDF et CSV, la concordance, le XML, la concordance
  annuelle et les dépôts d'une année en taux forfaitaire répondent `200` au lieu de `409 VAT_FORM_UNAVAILABLE`
  (`method_not_served`, qui n'est plus rendu). Les périodicités du taux forfaitaire ne changent pas : aucune n'est
  refusée, les autres que l'annuelle avertissent comme avant.
- **Limites** : les collectivités publiques et les fondations ne sont pas modélisées (issue #N) ; les acomptes du
  décompte annuel arriveront avec l'Epic 87 ; les périodicités du taux forfaitaire autres qu'annuelle restent un point
  de droit à confirmer (Kesh avertit, ne refuse pas).

## Reprises transmises par l'Epic 86

*Écrites par la story de solde 86-9 le 2026-12-24 (son AC-17), depuis les reprises croisées et le registre de l'epic. Un
point par ligne, avec son origine. Les renvois « 86-1 », « 86-4 », « 86-5a » du reste de la fiche ne sont pas réécrits :
l'encadré de sortie donne la correspondance. À recontrôler au code à la validation.*

- La section des activités ne reçoit que `years` : lui ajouter `rules.flatRateAllowed` (86-2, P1).
- L'AC-16 (équivalences `flat_rate` réservées aux associations) est tenue par 86-1b (C-1-13) : elle se réduit à ses tests
  (86-1, P1).
- La clé de colonne `vat-form-column-flat-rate` est posée par 86-5b ; les AC-20 et AC-21 renvoient à
  `vatFormRateColumnLabels` et aux aides E2E `creerActiviteAvecTaux` et `reglerAnneeSimple` (paramètre `method`)
  (86-5b, P1).
- La garde `409` de l'export a été retirée par 86-5a1 (86-5a, P1) : l'AC-9 est à relire.
- Les avertissements de dépassement régulier et de caducité (trois années civiles closes de suite, décision Q-3-1) ne
  valent pas pour le taux forfaitaire (C-0-13).
- Un seul formateur de taux, espace avant « % » dans les quatre langues (C-0-30, qui révise C-0-27 et C-0-24) ; règle
  d'interface du 10.12 (C-0-22).
- `PERIODICITES_TAUX_FORFAITAIRE` (`kesh-core`) et `PERIOD_MONTHS_FLAT_TAX_RATE` (`kesh-vat`, `checks.rs`) : à ramener à une
  seule constante de `kesh_vat::droit` (86-1a, C-1-1).
- Réemployer sans reprise ce que 86-5a1, 86-5a2 et 86-5b écrivent générique pour `flat_rate` (leurs D-5) :
  `variante_simple`, `isSimpleVatMethod`, `vatFormRateColumnLabels`, l'avertissement du taux net changé après un dépôt
  (jugé contre le taux déposé depuis 86-9, R-16a), la doc de `MethodNotServed`.
- L'option (chiffre 205) est refusée au taux forfaitaire aussi, en contre-prestations convenues ou reçues (art. 97 al. 3
  OTVA ; 86-4c, 86-9) : la règle est à trois endroits du code, à rassembler (issue proposée par 86-4c, revue P2, L-4).
- Une ligne que la méthode ne compte pas porte sa raison et son geste, et se confirme au dépôt faute de geste (86-9,
  C-9-19 et C-9-20) : les textes nomment déjà le taux forfaitaire (`activity_code_not_valid_for_method`).
- Validation : P1 faite dans l'Epic 86, P2 non faite.
- Issues à citer, à ouvrir par qui a l'accès (numéros à reporter ici) : « Taux forfaitaires : collectivités publiques et
  fondations non modélisées » (86-9 AC-14) ; « Taux forfaitaires : formulaire, fichier XML et dépôt non servis » (86-9
  AC-14 bis, a).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (bmad-create-story, mode non interactif), statut `drafted`. Aucune fiche sœur n'existait :
  dépendances écrites d'après les noms partagés du fichier d'epic.
- 2026-12-10 — **Validation P1** — passe complète. Décompte avant remédiation : 0 CRITICAL, 2 HIGH, 5 MEDIUM, 3 LOW.
  Origine : la fiche d'origine (aucun recyclage). HIGH : (H1) le refus du mensuel et du semestriel au taux forfaitaire
  contredisait « signaler, jamais bloquer, sauf certitude » (conception § 2.2 : périodicité à confirmer ; `droit-tva.md`
  § 9.3 : TVA-0003 ne nomme que l'effective et la TDFN) — retiré, Q-6-5 remplace Q-6-1 ; (H2) la prémisse de AC-4
  (« `controler_annee` ne contrôle la périodicité que si la paire change ») était fausse, `vat_settings.rs:1219-1227`
  refuse à toute modification — l'exception C-6-5 est retirée avec le refus. MEDIUM : AC-7 refaisait `variante_simple`
  de 86-5a (C-5a-20) ; AC-17 et D-4 refaisaient le filtre et le test de 86-3 (C-0-13) ; clé `vat-form-simple-method-flat-rate`
  redondante avec `vatMethodLabel` et nom de la clé de colonne non aligné sur 86-5b ; AC-19 sans la reprise croisée
  (`flatRateAllowed` à la section des activités) ; AC-1 sans la forme de la valeur au registre de 86-1 ni la garde du
  balayage « à confirmer ». LOW : export PDF/CSV non nommé à AC-9 ; paragraphe de dérogation caduc (la lecture par
  méthode est de 86-5a) ; mutations et tableau de tests à rejouer. Remédié : AC-1, AC-3 à AC-5, AC-7, AC-9, AC-17 à
  AC-19, AC-20 à AC-24, tâches, tests prescrits, mutations, splitting, notes de version, C-6-1, C-6-3, C-6-5, Q-6-1,
  C-6-8, nouveaux C-6-9, C-6-10, Q-6-5. Valeurs greppées après patch : « refus », « quatre », « deux valeurs »,
  `LazyLock`, `PERIODICITES_TAUX_FORFAITAIRE`. Statut : reste `drafted` (la passe a rendu deux HIGH ; une passe ciblée sur la remédiation — AC-1, AC-3 à AC-5, Q-6-5 — suit).
- 2026-12-17 — **Alignement sur la décision Q-3-1** (décision du décideur TVA, registre, entrée datée du 2026-12-17 ; 86-3
  telle qu'intégrée, `8629d0cb8`). L'avertissement `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` (nom gardé) dit désormais le
  dépassement régulier, trois années civiles closes de suite, comme `VAT_NET_RATE_LAPSED` ; Q-6-2 confirmée par la
  décision (point 5). Sites : principe 4 ; AC-17 (test de 86-3 sur trois années) ; table des tests ; M8 ; Q-6-2 (titre) ;
  D-4. Noms de codes inchangés. Valeurs grepées : « 10 % », « 30 % », « au-delà », « second taux », « deux taux »,
  « 50 % », « sharePct », « à confirmer », « vous avez le droit » — restent : « à confirmer » de la périodicité du taux
  forfaitaire et du registre des constantes (sans rapport), « 30 % » du test de 86-3 (juste), les entrées passées du
  Change Log. Statut `moved` gardé.
- 2026-12-17 — **Décision du décideur TVA sur les périodes déposées** (registre, entrée du 2026-12-17). AC-12 : le
  `409 VAT_NET_RATE_FROZEN` attendu sur un taux `flat_rate` devient l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING`
  de 86-5a2 (le `PUT` réussit, le décompte déposé ne change pas) ; D-2 de même. Les mentions du « gel » des dépôts de l'Epic 84
  (AC-12, tableau des tests) sont des refus existants traversés ; ils deviendront des avertissements à l'epic de suite
  des périodes déposées. (fiche `moved`, statut gardé : elle a quitté l'epic, C-0-16 à C-0-18 ; l'epic qui la reprendra relira ce point).
