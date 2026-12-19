# Story 83-1b — Le formulaire effectif : la lecture et les routes

Status: done

<!-- Fiche fille, née le 2026-12-06 du découpage de la fiche 83-1 (`83-1-formulaire-effectif-calcul.md`, statut
`split`), validée en P1 et P2 avant découpage ; décision de l'orchestrateur au registre (C-0-6). Contexte relu au code
de la tête `9af776002` de `epic/tva-3-xml` (aucun changement de `crates/` ni de `docs/` depuis : les numéros de ligne
cités valent toujours). Sœur : 83-1a (`83-1a-formulaire-effectif-calcul-pur.md`), dont celle-ci dépend. Les AC sont
renumérotés ; le numéro de la mère est donné en regard. Le tableau de correspondance complet (mère → filles) est à la
fin de cette fiche. -->

## Story

En tant qu'**assujetti à la TVA en méthode effective qui tient ses livres dans Kesh**,
je veux **que Kesh lise les lignes codées de mon grand livre pour une période et me serve, par l'API, la liste des
périodes de l'année et le formulaire de décompte de l'AFC de chacune, chiffre par chiffre avec les lignes comptées**,
afin que **le décompte se reproduise depuis les livres (art. 70 al. 1 LTVA), quels que soient les documents, le
journal ou la provenance des écritures, et qu'un avoir compte dans la période où il est passé**.

- Epic **83** (« Le décompte tiré du grand livre, et son XML », TVA-3 de la conception), seconde moitié de la story
  **3.1** de la conception. Fichier d'epic : `_bmad-output/planning-artifacts/epic-83-decompte-tva.md`.
- **Crates** : `kesh-db` (lecture des lignes codées, lecture historique des taux), `kesh-api` (services, routes,
  trace, erreurs), `kesh-i18n` (clés des messages d'erreur, quatre locales), `docs/api-external.md`. `kesh-core` n'est pas modifiée : le calcul est celui de 83-1a.
- **Issues** : la PR de l'epic portera `closes #390`, `closes #391`, `closes #1605` (c'est cette fille qui rend le
  formulaire lisible et porte les tests des trois issues) ; les commits portent `refs #390 #391 #1605` seulement.
- **Aucune migration.** Aucun écran, aucune clé i18n d'écran (l'écran, le PDF et le CSV sont la story 83-2) ; en revanche les **messages
  d'erreur de l'API** ont leurs clés Fluent dans les quatre locales de `kesh-i18n` (AC-2).
- **Contrat de l'API** : deux routes **neuves** en lecture. L'ancienne route `GET /api/v1/reports/vat` et son export
  **restent servis** dans cette story ; leur retrait (⚠️ de tête des notes de version) est la story 83-2.

## Ce que la conception demande (recopié de la mère, fait foi pour le développement)

Conception finale de la TVA opposable (hors dépôt), § 0, § 3.1, § 9.2, § 12 (TVA-3, ligne 3.1), addendum du
2026-12-05 ; note sur la TVA étrangère § 5.2 (ligne TVA-3.1) et § 7. Les règles de calcul (tableau des chiffres,
corrections, chiffres datés) sont recopiées dans 83-1a et y font foi.

1. **Le décompte se reproduit depuis le grand livre** : chaque chiffre est une somme de lignes d'écriture **datées de
   la période** ; Kesh ne lit plus ni le statut ni le type des documents (§ 0, principe 1 ; #390).
2. **Rapports intermédiaires** : une période en cours affiche « provisoire » (§ 3.1).
3. **Juridiction** (note § 5.2, TVA-3.1 ; § 7) : le calcul filtre **explicitement** `vat_codes.jurisdiction = 'CH'` ;
   le lien entre une ligne de base et ses lignes de TVA ne doit pas supposer une seule ligne de TVA par base.
4. **API** (§ 9.2) : `GET /api/v1/vat-periods/:year/:period/form`.

## Exigences de l'orchestrateur (consignes de l'epic) tenues par cette fille

Filtre `CH` explicite dans la requête et test d'un code `DE` (AC-4) ; aucune jointure base ↔ TVA dans la lecture
(AC-6) ; taux lus par `(juridiction, catégorie, date)`, historiques (AC-5) ; rôles différés exclus par la lecture
(AC-6) ; années non servies (AC-2) ; période en cours provisoire, à l'horloge (AC-1) ; lignes lues par `kesh-db`, un
seul calcul (celui de 83-1a), aucune story aval qui recalcule (AC-6).

## Critères d'acceptation

### Périodes servies

**AC-1 (mère AC-2) — Provisoire, à l'horloge.** Une période est **provisoire** si son dernier jour (borne assujettie)
est **postérieur ou égal à aujourd'hui** — la règle est la fonction pure de 83-1a (`est_provisoire`, son AC-14) ;
cette fille lui passe le jour de Zurich lu par l'horloge injectable : `state.horloge.aujourd_hui()` /
`Lecture::aujourd_hui()` (`crates/kesh-api/src/services/poignees.rs:62`) — jamais `Utc::now()`, garde
`date_du_jour_garde.rs`. Une période entièrement future est servie, provisoire et vide (C-1-11). Test e2e à
**horloge arrêtée** : l'état de test passe par `common::horloge::avec_horloge(state, instant)`
(`crates/kesh-api/tests/common/horloge.rs`, patron `horloge_routes_e2e.rs:173`, `HorlogeFixe`), **jamais** par la
variable `KESH_TEST_INSTANT` (la garde `date_du_jour_garde.rs` en tient le littéral à deux sites) ni par `Utc::now()` :
la veille du dernier jour → `provisional: true` ; le jour même → `true` ; le lendemain → `false`, sur la route du
formulaire et sur la liste. **Toute** assertion de `provisional` du fichier de tests passe par cette horloge arrêtée
(les autres tests posent leurs écritures à des dates fixes et n'assertent pas `provisional`), afin que la suite reste
verte sous le gate rejoué avec `KESH_TEST_INSTANT` de nuit et à J−3 (`CLAUDE.md`, gate de la 0.17.7). Les
instants de test sont choisis loin du changement de jour de Zurich, sauf le test de la nuit (`23:30Z` d'un 31
décembre = 1er janvier à Zurich), qui vérifie que le jour est celui de Zurich.

**AC-2 (mère AC-3, partie routes) — Ce que les routes servent, et le refus nommé.** Le formulaire n'est servi que
pour une période d'une année **réglée** (`vat_years`) en méthode `effective` et en contre-prestations `agreed`, dont
au moins un jour est couvert par une inscription suisse (`CH`/`domestic`, lue par `vat_settings::load_for_company`,
`crates/kesh-db/src/repositories/vat_settings.rs:54`). Sinon : **`409 VAT_FORM_UNAVAILABLE`**, `details: { reason,
year, period }` avec `reason` ∈ `year_not_set` (aucune ligne `vat_years`), `not_registered` (aucun jour couvert,
`bornes_assujetties` rend `None`), `method_not_served` (`net_tax_rate`, `flat_rate` : Epic 86 ; `details.method` en
plus), `consideration_not_served` (`received` : Epic 87). Les `reason` sont les chaînes de
`MotifFormulaireIndisponible` (83-1a, son AC-2), sans autre graphie. **Messages** : un message par `reason`, **en quatre locales**
(Fluent, `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, clés `error-vat-form-unavailable-<reason
avec tirets>` ×4 raisons, et `error-vat-period-not-found`), lus par `t(clé, repli français)` comme `error-vat-code-in-use`
(`crates/kesh-api/src/errors.rs:4387`) ; le chargeur du catalogue refuse une clé absente d'une locale
(`crates/kesh-i18n/src/loader.rs:149`). Test : chaque variante de `MotifFormulaireIndisponible::ALL` a sa clé dans les
quatre locales **et** son message rendu par l'erreur, et chaque `reason` rendue par la route est une variante (deux
sens). Le texte des quatre messages ne nomme aucun tiers ni « projet » (`textes_coherents.rs`, G25, G26). **Pas de formulaire vide** : un formulaire vide se lirait comme « rien à déclarer » (C-1-3). Refus de
forme : `year` hors de 1000 à 9999 ou non entier → `400 VALIDATION_ERROR` qui nomme `year` (réemploi de
`annee_du_chemin`, `crates/kesh-api/src/routes/vat_settings.rs:320`, rendu `pub(crate)` et déplacé si besoin) ;
`period` qui n'est pas une suite de chiffres ASCII seulement (ni signe, ni blanc : `+1` et ` 1` sont refusés ; `01` est
admis et vaut 1), ou hors de `1..=n` pour la périodicité de l'année (un entier trop grand est hors de `1..=n`) → `404
VAT_PERIOD_NOT_FOUND`, `details: { year,
period, periodicity, count }` (`period` rendu tel qu'écrit dans le chemin, en chaîne). Ordre des contrôles : forme de
`year` (`400`), réglage de l'année (`year_not_set`), numéro de période (`404`, un `period` non entier compris : il ne
se juge qu'avec la périodicité de l'année, d'où le `409 year_not_set` d'abord), méthode, mode, couverture. Les
contrôles de méthode, de mode et de couverture sont **la fonction pure `motif_d_indisponibilite(&ReglageAnnee,
&PeriodeCalendaire, &[Inscription])` de 83-1a** (son AC-2, C-1a-1), qui les rend dans cet ordre ; la route du
formulaire et la liste (AC-3) l'appellent, et **aucun** de ces trois contrôles ne s'écrit dans le service ni dans un
handler (`year_not_set`, qui précède l'existence d'un `ReglageAnnee`, reste au service). Le service passe à
`calculer_formulaire` une entrée pour laquelle elle a rendu `None` (précondition de 83-1a, son AC-14).

**AC-3 (mère AC-4) — La liste des périodes : `GET /api/v1/vat-periods/{year}`.** Pour une année réglée (sinon `409
VAT_FORM_UNAVAILABLE`, `reason: year_not_set`, `period: null`) : `{ year, method, periodicity, consideration,
roundPayableTo5ct, periods: [{ number, calendarFrom, calendarTill, from, till, provisional, available,
unavailableReason }] }` — `from`/`till` sont les bornes assujetties (`null` si aucune), `available` faux avec
`unavailableReason` (`not_registered`, `method_not_served`, `consideration_not_served`) dans les cas de l'AC-2 ;
`provisional` se juge sur `till`, et sur `calendarTill` quand `till` est `null`. `from`/`till` sont calculés
**toujours**, même quand l'année n'est pas servie (information, `null` si aucun jour n'est couvert). Quand plusieurs
motifs valent pour une période, `unavailableReason` est celui que rendrait la route du formulaire, **dans l'ordre
des contrôles de l'AC-2** (méthode, puis mode, puis couverture) : la liste et la route appellent la même fonction,
`motif_d_indisponibilite`, elles ne se contredisent jamais. La liste est calculée par les seules
fonctions de 83-1a (`periodes_de_l_annee`, `bornes_assujetties`, `est_provisoire`, `motif_d_indisponibilite`) (aucun
calcul de période ailleurs : 83-2 lira cette route). Pas de trace d'audit (lecture de réglage, comme
`GET /vat-settings`). Tests e2e : liste ×4 périodicités ; une inscription en cours d'année (bornes ramenées,
période antérieure `not_registered`).

### La lecture

**AC-4 (mère AC-5, lecture et e2e) — Juridiction suisse seulement, explicitement, dans la requête.** La lecture
`kesh-db` (AC-6) porte la clause `vat_codes.jurisdiction = ?` liée à `Juridiction::CH` (constante, jamais un littéral
dans le SQL — patron de `FILTRE_SUISSE`, `crates/kesh-db/src/repositories/vat_settings.rs:41`) ; la lecture **ne
filtre pas `vat_codes.active`** (un code désactivé après coup garde ses lignes passées dans le décompte) et lie
`vat_codes.company_id` à celui de l'écriture (défense en profondeur) ; la fonction pure de 83-1a ignore en plus toute
ligne non `CH` (son AC-3). Tests `kesh-db` : ligne `DE` non lue ; code désactivé lu ; autre société non lue. **Test
e2e** : un code de fixture `DE` (genre `sale`, catégorie `normal`, taux `DE` posé) et un code `DE` d'achat ; une
écriture de vente `DE` (base au crédit d'un produit, TVA au crédit d'un compte `ForeignVatPayable`) et une d'achat
(TVA au débit d'un compte `ForeignVatRecoverable`), dans la période, à côté d'écritures `CH` ; le formulaire est
**identique, chiffre par chiffre, ligne par ligne**, à celui de la même période sans les écritures `DE` (comparaison
du JSON entier, hors `lines` des écritures `DE` qui n'y figurent pas) ; et un code désactivé après passation compte
toujours. **Écriture mixte** (note internationale § 7 : « le code de la ligne reste la classification suisse »,
l'opération concerne deux juridictions) : une vente à l'exportation dont la base porte un code `CH` de chiffre 220 et
dont la ligne de TVA étrangère porte le code `DE` (compte `ForeignVatPayable`), dans **la même écriture**, en **deux groupes** (un groupe ne porte qu'un code : rang 9, `VAT_GROUP_MIXED_CODES`), la ligne de TVA `DE`, seule
de son groupe, portant sa **base déclarée** (sans quoi le rang 10, `VAT_TAX_LINE_WITHOUT_BASE`, la refuse) — la base
compte au 200 et au 220, la ligne `DE` ne figure ni aux chiffres ni à `lines`, aucun avertissement n'est rendu ;
test `kesh-db` jumeau (la lecture rend la seule ligne `CH` de l'écriture mixte). Si les contrôles de l'API refusent
ce montage (rangs 6 et 6 bis de 81-1c, ou 10), l'écriture se pose par le dépôt ou par SQL direct, comme les rôles différés.

**AC-5 (mère AC-7, lecture historique des taux et e2e) — Le taux tel qu'il était à la date.** Le taux d'une ligne de
catégorie `c` à la date `d` est lu **tel qu'il était à `d`, taux désactivé compris** : `find_for_category_at_date`
(`crates/kesh-db/src/repositories/vat_rates.rs:255`, prédicat `active = TRUE`, `:77`) sert la validation d'un
document, non le décompte — `deactivate_for_company` (`:486`) est un soft-delete « jamais de hard-delete (un taux a pu
servir à des écritures) » : avec lui, désactiver après coup le taux de 2024 retirerait du formulaire toutes les lignes
de 2024 (`VAT_RATE_MISSING_AT_DATE`, comptées nulle part). La story ajoute donc, **dans `vat_rates.rs`** (seul fichier
qui lit la table, garde `crates/kesh-api/tests/vat_rates_acces_garde.rs`, `jurisdiction = ?` lié),
`find_for_category_at_date_historique(executor, company, juridiction, catégorie, date)`, **sans second prédicat écrit
à la main** : le module dit que le prédicat daté est « écrit une seule fois, ici ([`PorteeTaux`]) »
(`vat_rates.rs:15-24`, constantes `:78`, `:82`). La story ajoute donc à `PorteeTaux` une variante
`Historique(NaiveDate)` dont le fragment est le **même fragment de dates** que `ALaDate` sans `active = TRUE` (le
fragment n'est écrit qu'une fois : `PREDICAT_A_LA_DATE` se compose de `active = TRUE AND ` et de lui, par `concat!`
d'une macro ou équivalent ; un test pur vérifie que `ALaDate` = `active = TRUE AND ` + `Historique`), et les deux
fonctions partagent un seul corps privé (requête, liaisons, `jurisdiction = ?`) qui ne diffère que par la portée et
l'ordre : `ORDER BY active DESC, id DESC LIMIT 1` en historique (un taux actif l'emporte sur un désactivé qui le
chevauche — le non-chevauchement ne se contrôle qu'entre taux actifs, `has_overlap_in_category`, `vat_rates.rs:387` —,
déterministe). Le commentaire de module (« [`find_for_category_at_date`] (le seul accès à un taux de catégorie,
#395) », `vat_rates.rs:41`) est réécrit : deux accès datés, le document (actif) et le décompte (historique), un seul
prédicat (C-1-17, C-1-21). Mémoïsé par `(c, d)` (C-1-9) dans `taux_des_lignes` (AC-6), qui rend le `TauxParDate` de
83-1a. Tests `kesh-db` : taux désactivé relu ; deux taux chevauchants dont un désactivé → l'actif ;
`ALaDate` = `active = TRUE AND ` + `Historique` ; taux mémoïsés (deux catégories, deux dates). **`Historique` ne
sert qu'au décompte** : le doc-comment de la variante le dit, `jour()` et `predicat()` la traitent (match exhaustif),
et `list_valid_for_company` / `rates_not_valid` (qui prennent une `PorteeTaux`) n'en sont pas appelées — un test
`kesh-db` vérifie que `rates_not_valid` d'un taux désactivé, jugé à une date, le refuse toujours (la validation d'un
document ne dérive pas vers l'historique). Tests e2e : une année
trimestrielle 2023 rend 302/312, une année 2025 rend 303/313, et le changement de taux en cours d'année (deux taux
`normal` jointifs posés en fixture) rend deux lignes 303 ; un taux désactivé après passation laisse ses lignes au
formulaire. Les règles de calcul (chiffre à la date, regroupement par (chiffre, taux), taux requis seulement pour 3xx
et 38x, aucun 3xx en dur) sont 83-1a (son AC-5).

**AC-6 (mère AC-14, puces 2 et 3) — La lecture `kesh-db` et le service, autour d'un seul calcul.**
- `kesh-db/src/repositories/vat_form.rs` (neuf, déclaré dans `repositories/mod.rs`) :
  `lignes_codees_suisses(executor, company_id, du, au) -> Vec<LigneCodeeLue>` (une requête **sur la période
  calendaire** — 83-1a, son AC-13 ; `vat_role IN (?, ?)` liés à `VatLineRole::Base.as_str()` et `VatLineRole::Tax.as_str()` (aucun littéral de rôle dans
le SQL) : les rôles différés ne sont pas lus ; la requête part des lignes codées (jointure interne à `vat_codes`
sur `vat_code_id`, donc aucune ligne sans code n'est lue) ; tri date,
  numéro d'écriture, `entry_id`, `line_order` — le numéro d'écriture est propre à l'exercice, deux exercices peuvent
  partager une période ; `vat_codes.company_id` lié et aucun filtre `active`, AC-4 ; jointures `journal_entries` —
  `company_id`, `entry_date BETWEEN` —, `vat_codes` — `jurisdiction` lié —, `accounts` — numéro, nom, rôle ; **aucune
  jointure d'une ligne à une autre ligne** et aucun `SUM` : la lecture rend des lignes, le calcul somme ; la période
  est lue sur l'index `idx_journal_entries_company_date`, aucun index neuf, aucune migration ; le rôle de ligne, le
  rôle de compte et le journal se lisent en types de `kesh-core` — `VatLineRole` par `str::parse` comme
  `journal_entries.rs:3999`, `AccountRole`, `Journal` — et une valeur illisible est un `DbError::Invariant`, jamais
  une ligne ignorée), la lecture
  des codes en `CodeDuFormulaire` — `codes_des_lignes(executor, company_id, &lignes) -> HashMap<i64,
  CodeDuFormulaire>`, un code par `vat_code_id` des lignes, sans filtre `active` (AC-4) — par la construction unique
  choisie par 83-1a (par `code_lu`, `crates/kesh-db/src/repositories/vat_lines.rs:44`, puis complément, ou
  `form_box` dans `CodeLu`), faite par une fonction **pure et publique** du dépôt, à côté de `code_lu` —
  `code_du_formulaire(&VatCode) -> Result<CodeDuFormulaire, DbError>`, ou `code_lu` lui-même si `form_box` entre dans
  `CodeLu` — que `codes_des_lignes` appelle pour chaque code ; le chiffre fixe se convertit par `VatCode::form_box_u16`
  (`crates/kesh-db/src/entities/vat_code.rs:72`), **sans seconde conversion** (C-1a-12) : `form_box` `Some` dont
  `form_box_u16()` rend `None` est un `DbError::Invariant`, jamais un code sans chiffre fixe (la colonne est bornée de
  100 à 999 par `chk_vat_codes_form_box` : le cas ne s'atteint pas par insertion, il se teste sur un `VatCode`
  construit en mémoire) ; et
  `taux_des_lignes(executor, company_id, &lignes, &codes) -> TauxParDate` (mémoïsé, lu par
  `find_for_category_at_date_historique`, AC-5 ; une entrée par (catégorie, date d'écriture) des lignes dont le code
  porte une catégorie, **de tout genre** (codes d'achat et de correction compris : `IPM`, `COR` portent une
  catégorie) ; sur-ensemble sans risque — la fonction pure n'en consulte que ce qui sert (83-1a, son AC-5 : seules
  les contributions 3xx et 38x lisent un taux) —, **exigé** par les stories qui lisent l'entrée rendue par
  `formulaire_tva_et_entree` : 83-3a compare base × taux des groupes d'achat (`avertissements_du_groupe`,
  `kesh-core/src/accounting/vat_lines.rs:534`, lit le taux de tout code à catégorie, `:567`) et 83-4a calcule la TVA
  attendue d'un code d'achat partiellement déductible ; le nombre de lectures reste borné par (catégories × jours de
  la période). Test `kesh-db` : un code d'achat à catégorie a son taux dans le `TauxParDate` rendu. *(La mère écrivait
  `taux_des_lignes(executor, company_id, &lignes)` : la catégorie d'une ligne est celle de son code, d'où `&codes` ;
  sans effet sur le comportement.)*
- `kesh-api` — **les services, tranchés ici une fois pour toutes** (les fiches 83-2a, 83-3a et 83-5b les attendent
  de cette fille ; aucune d'elles ne les recrée) :
  1. `services/formulaire_tva.rs` (neuf, déclaré dans `services/mod.rs` ; le pool de `Lecture` n'est visible que de la
     couche de services, `poignees.rs:51`) porte **`formulaire_tva_et_entree(acces, lecture, year, period) ->
     Result<(EntreeFormulaire, FormulaireTva), AppError>`** — la seule fonction qui lit — et son enveloppe
     **`formulaire_tva(acces, lecture, year, period) -> Result<FormulaireTva, AppError>`** (comportement identique,
     l'entrée jetée). Types des paramètres, communs à tous les appelants (83-2a, 83-3a, 83-5b) : `acces:
     &ContexteAcces`, `lecture: &Lecture`, `year: i32` (déjà contrôlé par `annee_du_chemin` dans le handler : le `400`
     précède tout), `period: &str` (le segment du chemin **brut** : c'est le service qui le juge, après
     `year_not_set`, et le rend tel quel dans `details.period` du `404`). Elles **exigent elles-mêmes** `EXIGENCES_FORMULAIRE_TVA.affichage` (un appelant plus strict,
     l'export XML de 83-5b, exige le sien avant), puis : contrôles de l'AC-2, lecture (réglage et inscriptions par
     `vat_settings::load_for_company`, lignes, codes, taux — **sur une seule connexion**, prise une fois au pool de
     `Lecture`, sans quoi une écriture concurrente pourrait glisser entre le réglage et les lignes), assemblage de
     l'`EntreeFormulaire`, appel de `calculer_formulaire` (83-1a), rendu tel quel. Lecture sans trace qui rend
     directement (règle R5, patron `services/rapports.rs:1119`) : 83-3 (concordance) et 83-5b (XML) l'appellent
     **telle quelle**. Les inscriptions de l'entrée (`Inscription`, `kesh-core`) ne portent pas le numéro d'IDE : si
     83-5b en a besoin, elle le lit par `vat_settings::load_for_company` ou étend le type, ce n'est pas l'affaire de
     cette fille (choix D-1b-3).
  2. Le **service tracé**, dans `services/rapports.rs` (les types privés `DetailsTrace`, `Rapport::nouveau` et
     `tracer` n'en sortent pas) : **`formulaire_tva_rapport<U: Usage>(acces, lecture, year, period, usage) ->
     Result<Rapport<FormulaireTva, U>, AppError>`** (patron `rapports::tva`, `rapports.rs:929` : `acces.exiger(
     EXIGENCES_FORMULAIRE_TVA.pour(&usage))?`, puis `formulaire_tva`, puis `Rapport::nouveau`). Il est **générique sur
     l'usage dès cette story** (83-2a ne le change pas) : la variante neuve de `DetailsTrace` (AC-7) a ses **deux**
     bras, affichage (`report.generated`) et export (`report.exported`, clé `format` en plus) ; le bras export est
     exercé par un test d'intégration qui appelle le service en `Export(FormatExport::Pdf)` et `Export(Csv)` puis
     `exporter` avec un rendu factice, sans route. La variante porte son `report_type` (`"vat-form"` ici ; 83-3a y
     met `"vat-concordance"` sans toucher au reste).
  83-2 (écran, PDF, CSV) lit le `FormulaireTva` rendu ; aucune de ces stories ne recalcule un chiffre, et cette fille
  non plus.
- Tests `kesh-db` (`crates/kesh-db/tests/vat_form_repository.rs`) : bornes `BETWEEN` incluses ; différés non lus
  (insérés par SQL direct si l'API les refuse) ; ordre (deux exercices, même période) ; plus ceux des AC-4 et AC-5.

**AC-7 (mère AC-15) — La route du formulaire : `GET /api/v1/vat-periods/{year}/{period}/form`.** Montée dans les
routes authentifiées (tous rôles, clés d'API comprises), comme `GET /vat-settings` (`crates/kesh-api/src/lib.rs:1366`) ;
société de `current_user.company_id` (aucun identifiant de société dans la requête) ; exigence du service = celle du
rapport de TVA (`EXIGENCES_TVA`, `services/rapports.rs:170`) sous un nom neuf `EXIGENCES_FORMULAIRE_TVA`. Elle écrit
la trace `report.generated` par le motif `Rapport::afficher` (`rapports.rs:564`) : variante neuve de `DetailsTrace` et
fonction d'audit neuve, `details_json` en snake_case `{ "report_type": "vat-form", "year", "period", "period_start",
"period_end" }` (`period_start` et `period_end` sont les **bornes calendaires** de la période, `calendarFrom` et
`calendarTill`, non les bornes assujetties ; pas de `fiscal_year_id` : la période de TVA n'est pas un exercice ;
C-1-12) ; en export (usage `Export`, service seulement dans cette story, AC-6) l'action est `report.exported` et la clé
`format` s'ajoute. L'**ancienne** route de TVA garde sa trace `report_type: "vat"` (inchangée). Test : une consultation
écrit une trace `report.generated` de ces détails ; une clé d'API écrit `actor_type = 'api_key'` ; le rôle
Consultation est admis ; un refus (400, 404, 409) n'écrit aucune trace. `tests/services_motif.rs` : une ligne neuve à
`TABLE_DES_TRACES` (`formulaire_tva_affichage`, numéro 20, service `Svc::FormulaireTva` neuf), si bien que l'assertion
des effectifs passe de dix-neuf lignes et dix-huit couples à **vingt lignes et dix-neuf couples** (à recompter à la
source : `grep -cE '^        num: [0-9]+,' crates/kesh-api/tests/services_motif.rs`, 19 aujourd'hui — `grep -c 'num:'`
en rend 21, il compte aussi le champ de `Ligne` et la ligne hors table `num: 0` de `GRAND_LIVRE_EXPORT_CSV` —, l'effectif de l'assertion `:795` et son
message, et la phrase « dix-huit handlers » du commentaire de tête `:4`) ; 83-2a y ajoute les lignes d'export. Aucun serveur MCP (C-1-13). La route de liste (AC-3) a les mêmes exigences, sans trace.

**AC-8 (mère AC-16) — Documentation.** `docs/api-external.md` : une ligne neuve au tableau des routes lisibles (à côté
de « Paramètres TVA », `:243` : `GET /vat-periods/{year}`, `GET /vat-periods/{year}/{period}/form`, tous rôles, sans
route d'écriture), marquée « *depuis la release de l'Epic 83* » comme les lignes voisines, et la section des deux routes (paramètres,
forme du résultat, refus `409 VAT_FORM_UNAVAILABLE` et ses `reason`, `404 VAT_PERIOD_NOT_FOUND`, `400
VALIDATION_ERROR`), plus **deux lignes au tableau des codes d'erreur** (`docs/api-external.md:2010`, patron de
`VAT_CODE_IN_USE`), avec la phrase « l'ancien rapport
`GET /reports/vat` reste servi jusqu'à la story qui le remplace » **retirée par 83-2** (repère pour elle). Aucun
manuel utilisateur dans cette story (l'écran est 83-2) ; aucune garde de textes ne doit rougir (`textes_coherents.rs`
G25, G26 : ni « projet », ni nom tiers dans le texte ajouté).

### Les tests de bout en bout du calcul

**AC-9 (mères AC-6, AC-8, AC-9, AC-12, AC-13, AC-13 bis : parties e2e et `kesh-db`) — Le calcul de 83-1a vérifié à
travers la lecture et la route.** Dans `crates/kesh-api/tests/vat_form_e2e.rs`, chaque test e2e affirme en plus
l'**invariant de TVA-0005** (299 = Σ des bases 3xx, 83-1a AC-6) et « **la somme des contributions de chaque chiffre
égale le chiffre** » (83-1a AC-12) sur le formulaire rendu. Tests :
- (mère AC-6) un groupe de vente à une base et **plusieurs lignes `tax`**, saisi par l'API puis lu par la route →
  base comptée une fois, impôt = somme ;
- (mère AC-8, #391) une vente codée en mars et sa diminution (code de chiffre 235, ou contre-passation de l'écriture
  de mars datée d'août, qui recopie les codes, `crates/kesh-db/src/repositories/journal_entries.rs:3307`) → le
  formulaire du T1 garde la vente entière, celui du T3 porte la diminution au 235 et réduit le 3xx du T3 ; le T1 ne
  change pas après la passation de l'avoir ;
- (mère AC-9) deux lignes d'acquisition de catégories `normal` et `reduced` → deux lignes 383 de taux distincts, et la
  conversion de ces lignes en `RatedTurnover` (fonction de test de la story) passée à
  `kesh_vat::tax::merge_acquisitions` (`crates/kesh-vat/src/tax.rs:264`) rend `rates` de longueur 2 ;
- (mère AC-12) une ligne en devise codée (patron `crates/kesh-db/tests/journal_lines_vat_repository.rs:299`) compte
  pour son montant CHF (`amount_currency` non lu) — test `kesh-db` ou e2e, au choix du développement ;
- (mère AC-13, #1605) une écriture du journal Banque, sans document, codée (vente au taux normal sur un produit, TVA
  due), compte au 200 et au 3xx ; (#390) une facture validée dont l'écriture **n'est pas codée** ne compte à aucun
  chiffre, et changer le statut d'une facture ne change pas le formulaire ;
- (mère AC-13 bis) inscription du 15 avril : une exportation du 10 avril est absente du 200 du T2 et listée sans
  contribution, une ligne `tax` du 10 avril rend l'avertissement bloquant `VAT_FORM_LINE_OUTSIDE_REGISTRATION`.

## Tâches

- [x] T1 (mère T2) — `kesh-db` : `PorteeTaux::Historique` et `vat_rates::find_for_category_at_date_historique` sur le
  corps partagé de `find_for_category_at_date`, commentaire de module réécrit (AC-5, C-1-21) ;
  `repositories/vat_form.rs` (AC-6) ; tests d'intégration `tests/vat_form_repository.rs` (filtre `CH`, rôles différés
  insérés par SQL direct si l'API les refuse, ordre, bornes de dates, taux historiques et mémoïsés).
- [x] T2 (mère T3) — `kesh-api` : erreurs `VatFormUnavailable`, `VatPeriodNotFound` (`errors.rs`, patron
  `VatCodeInUse` `:1047`/`:4382`) et leurs clés Fluent dans les quatre locales (AC-2) ; services
  `formulaire_tva_et_entree` / `formulaire_tva` (`services/formulaire_tva.rs`) et service tracé générique sur l'usage
  (`services/rapports.rs`, AC-6) ; routes et handlers (`routes/vat_periods.rs` neuf) ; montage dans `lib.rs` (routes
  authentifiées) ; audit (AC-7) ; ligne de `services_motif.rs` (AC-7) ; test d'intégration du bras export.
- [x] T3 (mère T4) — Tests e2e `crates/kesh-api/tests/vat_form_e2e.rs` (AC-1 à AC-5, AC-7, AC-9), horloge arrêtée par
  `common::horloge::avec_horloge` (AC-1).
- [x] T4 (mère T5) — `docs/api-external.md` (AC-8).
- [x] T5 (mère T6, partie 1b) — Gates : nextest complète (touche `kesh-db`), gate frontend (inchangé, pour la forme),
  pas d'E2E Playwright (aucun écran) ; recompte des compteurs depuis la source (aucune migration : `sitesTotal`,
  audit des migrations, registres de routes inchangés — `audit_route_registry.rs` ne compte que les routes mutantes ; compteurs d'audit
inchangés ; effectifs de `services_motif.rs` recomptés, AC-7 ; clés Fluent : parité des quatre locales) ; garde
  `grep -nE "\b3[0-9]{2}\b"` sur les fichiers neufs de production, hors tests et commentaires.

## Dev Notes

### L'existant, lu au code (tête `9af776002`, inchangée dans `crates/` et `docs/` à la tête de découpage)

- **Ancien rapport** : `crates/kesh-report/src/vat_report.rs` lit `invoice_lines` des factures `validated`
  (`:130-137`) et le solde du compte d'impôt préalable (`:373-395`) — c'est #390, #391, #1605. Service
  `services/rapports.rs:928-941` (`tva`, trace `details_periode("vat", …)`), routes `routes/reports.rs:1017-1080`,
  montage `lib.rs:1625-1628`. **Inchangés ici** (83-2 les retire). Les tests `tests/vat_report_e2e.rs` restent verts.
- **Patron de service de rapport** : `Rapport<T, U>` (`rapports.rs:470`), `afficher` (`:564`), `tracer` (`:586`,
  match exhaustif sur `DetailsTrace` : la variante neuve y entre), `emit_report_audit` (`:1347`, clés snake_case).
  `DetailsTrace::Periode` porte un `ReportPeriod` d'exercice (`kesh-report/src/period.rs:16`) : ne pas le
  détourner, ajouter une variante.
- **Entité** `VatCode` (`kesh-db/src/entities/vat_code.rs:28`, `form_box: Option<i16>`, `jurisdiction: String`,
  `kind()`, `juridiction()`) ; `code_lu` (`repositories/vat_lines.rs:44`).
- **Taux** : `vat_rates::find_for_category_at_date` (`repositories/vat_rates.rs:255`, prédicat `active = TRUE AND
  valid_from <= d AND (valid_to IS NULL OR d < valid_to)`, `:77` — **pas pour le décompte** : AC-5 ajoute la lecture
  historique) ; mémoïsation comme `repositories/vat_lines.rs:104` (clé `(juridiction, catégorie)` à une seule date :
  le décompte a sa propre table `TauxParDate`, par catégorie **et** date, définie par 83-1a).
- **Réglages** : `vat_settings::load_for_company` (`kesh-db/src/repositories/vat_settings.rs:54`, inscriptions
  `CH`/`domestic` seulement, `FILTRE_SUISSE` `:41`) ; `year_has_filed_period` (`:161`, rend `false` jusqu'à l'Epic 84 :
  non lu ici).
- **Lignes codées** : colonnes `vat_code_id`, `vat_role`, `vat_group`, `vat_base_amount` (positive, `tax`
  seulement) — `20261204000001_journal_lines_vat.sql` ; index `idx_jel_vat_code (vat_code_id, entry_id)`. Les rôles
  différés sont refusés par l'API (`VAT_ROLE_DEFERRED_NOT_SUPPORTED`, `errors.rs:1054`) : les tests les insèrent par
  SQL direct.
- **Année du chemin** : `annee_du_chemin` (`routes/vat_settings.rs:320`).
- **Horloge** : `Lecture::aujourd_hui` (`services/poignees.rs:62`), `state.horloge.aujourd_hui()`.

### Choix propres à cette fille (registre `epic-83-choix-autonomes.md`, numéros inchangés)

C-1-1 (période entière 1-based dans la périodicité, route de liste), C-1-3 (refus nommé plutôt qu'un formulaire
vide), C-1-9 (taux mémoïsés par (catégorie, date) ; annoté : lecture historique), C-1-11 (provisoire, horloge de
Zurich ; la règle pure est écrite par 83-1a), C-1-12 (trace `report.generated`, `vat-form`), C-1-13 (exigences du
rapport de TVA, pas d'outil MCP), C-1-14 (« pas de découpage », annoté puis remplacé par C-0-6), C-1-16 (ancienne
route servie jusqu'à 83-2), C-1-17 (taux sans filtre `active`), C-1-21 (`PorteeTaux::Historique`, prédicat écrit
une fois), C-1-23 (rapports intermédiaires par période de la périodicité seulement). Le découpage : C-0-6.

### Choix de la validation P3 (à reporter au registre par l'orchestrateur)

- **D-1b-1** — *Contrat des services pour les stories aval.* Cette fille livre `formulaire_tva_et_entree` (lit, rend
  l'entrée et le formulaire), son enveloppe `formulaire_tva`, et le service tracé **générique sur l'usage** avec ses deux
  bras de trace, `report_type` porté par la variante. Alternatives : laisser 83-2a et 83-3a les extraire (refusé : deux
  fiches s'écrivaient « si 83-1 ne l'a pas », donc le même code pouvait naître deux fois). Réversible (refactor).
- **D-1b-2** — *Messages d'erreur en Fluent, quatre locales*, un par `reason`, comme `VAT_CODE_IN_USE` ; alternative :
  texte français en dur comme `VAT_YEAR_FILED` (refusé : le message est affiché tel quel à un utilisateur de langue
  allemande, italienne ou anglaise). Réversible.
- **D-1b-3** — *Numéro d'IDE du XML* : `Inscription` (`kesh-core`) ne le porte pas ; cette fille ne l'ajoute pas (83-5b
  le lit à `load_for_company` ou étend le type à sa validation). Sans effet sur le comportement de cette story.

### Choix de la validation P4 (commune à 83-1a et 83-1b)

- **D-1b-4** — *Taux lus pour toute ligne dont le code porte une catégorie, tous genres.* Revient sur la restriction
  aux genres `sale` et `acquisition` posée en P3 : 83-3a (base × taux des groupes d'achat) et 83-4a (TVA attendue d'un
  code d'achat partiellement déductible) lisent le `TauxParDate` de l'entrée ; restreint, il leur aurait manqué et
  l'écart base × taux d'un achat n'aurait jamais été vu. Sans effet sur les chiffres (la fonction pure ne lit que les
  taux des contributions 3xx et 38x). Alternative : une seconde lecture des taux dans 83-3a et 83-4a (refusée : deux
  lectures du même taux). Réversible.
- **D-1b-5** — *Types des paramètres des services* : `year: i32` (contrôlé dans le handler par `annee_du_chemin`),
  `period: &str` (segment brut, jugé par le service après `year_not_set`). Sans effet sur le comportement.

### Pièges

- **Aucune jointure base ↔ TVA** : `SUM` par code sur une jointure des lignes d'un groupe multiplierait ; la lecture
  rend des lignes, la fonction pure somme (83-1a, son AC-4).
- **Codes par nom** : voir 83-1a ; les tests e2e créent leurs codes ou les retrouvent par genre, chiffre, catégorie,
  juridiction.
- **Date du jour** : seulement par l'horloge (garde `date_du_jour_garde.rs` : aucun site neuf hors liste).
- **Factures non codées** : jusqu'à l'Epic 85, la validation d'une facture n'écrit **pas** de lignes codées
  (`kesh-db/tests/invoices_validate_vat.rs`) : une vente facturée ne compte au formulaire qu'une fois son écriture
  recodée (Epic 82). C'est voulu (le formulaire ne lit que le grand livre codé) ; Q-1-2.
- **`tracer` est exhaustif** : la variante neuve de `DetailsTrace` impose ses deux bras, **écrits tous deux dans cette
  story** (affichage `report.generated`, export `report.exported` avec `format`, AC-6 et AC-7) : 83-2a ne touche plus
  au service ni à `tracer`.
- **Placement** : `DetailsTrace`, `Rapport::nouveau` et `tracer` sont privés à `services/rapports.rs` : le service tracé
  y vit ; la lecture, elle, vit dans `services/formulaire_tva.rs` (le pool de `Lecture` n'y est visible que des
  services).
- **Horloge de test** : `common::horloge::avec_horloge`, pas la variable `KESH_TEST_INSTANT` (AC-1).
- **Diminutions (décision du décideur TVA du 2026-12-06)** : le chiffre et le taux d'une diminution sont ceux que rend
  83-1a (code de la ligne diminuée ; chiffre et taux anciens d'une vente ancienne tant que le formulaire les porte) ;
  la lecture ne les recalcule pas. Le taux ancien d'une telle ligne se lit comme tout taux, à la date que 83-1a
  demande (`taux_des_lignes`, AC-6) : si 83-1a demande le taux à la date de l'opération d'origine, `TauxParDate` doit
  le porter — à relire à l'étape 0 au contrat livré par 83-1a. Les tests #391 (AC-9) gardent la vente imposable et
  sa diminution au 235.
- **Contrat de 83-1a** : si le Dev Agent Record de 83-1a déclare un écart au contrat (section *Dépendances*
  ci-dessous), le suivre ; ne rien recalculer ici.

### Splitting préventif

`kesh-db`, `kesh-api`, `kesh-i18n` (catalogues) et `docs/` : quatre modules, sous le seuil de cinq. Fille née du découpage de 83-1 (C-0-6).

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `kesh-db/tests/vat_form_repository.rs` | filtre `CH` (ligne `DE` non lue ; écriture mixte `CH`/`DE` : la seule ligne `CH` est lue) ; `rates_not_valid` refuse toujours un taux désactivé ; différés non lus ; code désactivé lu ; bornes `BETWEEN` incluses ; autre société non lue ; ordre (deux exercices, même période) ; taux désactivé relu, chevauchement actif/désactivé, `ALaDate` = `active = TRUE AND ` + `Historique` (`vat_rates`) ; taux mémoïsés (deux catégories, deux dates) ; taux d'un code d'achat à catégorie présent dans le `TauxParDate` ; `form_box` `Some(-1)` d'un `VatCode` construit en mémoire → `DbError::Invariant` (`#[test]` sans base de `code_du_formulaire`, ou de `code_lu`, AC-6 ; la base l'interdisant) ; ligne en devise (si non e2e) |
| `kesh-api/tests/vat_form_e2e.rs` | liste des périodes ×4 périodicités ; 409 ×4 `reason` ; 404 ; 400 `year` ; motifs ↔ messages (deux sens) ; provisoire à horloge arrêtée (`avec_horloge`) ; `DE` sans effet (JSON comparé) ; code désactivé compté ; groupe à plusieurs lignes `tax` ; #391 (T1/T3, contre-passation) ; #1605 (journal Banque) ; #390 (facture non codée) ; années 2023 et 2025 ; deux taux dans l'année ; taux désactivé après passation ; acquisitions deux taux → 2 lignes 383 et `merge_acquisitions` ; jours inscrits ; trace `report.generated` (session et clé d'API) ; rôle Consultation admis ; écriture mixte `CH`/`DE` ; invariant TVA-0005 et Σ contributions = chiffre dans chaque test |
| `kesh-api/tests/services_motif.rs` | ligne 20 : `formulaire_tva_affichage` (trace par la route) ; effectifs recomptés |
| `kesh-api` (test d'intégration du service, fichier au choix du développement) | bras export de la variante : `report.exported`, clé `format`, `pdf` et `csv`, rendu factice ; messages de `VAT_FORM_UNAVAILABLE` ↔ `MotifFormulaireIndisponible::ALL` et clés des quatre locales |

## Dépendances

| Story | Ce que la fiche en attend | État |
|---|---|---|
| **83-1a** | le contrat ci-dessous (types et fonctions publics de `kesh-core`) ; **cette fille en dépend** | drafted |
| 81-1a | `vat_codes` (`kind`, `form_box`, `rate_category`, `active`), jeu suisse, routes des codes | done, fusionnée |
| 81-1c | juridiction des codes, taux et inscriptions ; rôles `ForeignVat*` (fixtures `DE`) | done, fusionnée |
| 81-2a | `find_for_category_at_date(juridiction, catégorie, date)` (prédicat `active`, validation d'un document) : le décompte y **ajoute** sa lecture historique dans le même fichier, variante `PorteeTaux::Historique` sur le même fragment de dates et le même corps (AC-5, C-1-17, C-1-21) ; garde `vat_rates_acces_garde.rs` | done, fusionnée |
| 81-3 | `vat_years` (méthode, périodicité, mode, arrondi), `vat_registrations`, `load_for_company`, `year_has_filed_period` (non lu) | done, fusionnée |
| 81-4a | colonnes de ligne codée, contre-passation qui recopie | done, fusionnée |
| 81-4b | contrôles (rang 6 : côté des comptes de TVA), scission | done, fusionnée |
| 81-5a, 81-5b, 81-1b, 81-1d, 81-2b, 81-6 | écrans : aucune attente | done |
| 82 (épic parallèle, 2.5 et recodage) | lignes codées des prestataires et des écritures existantes : le formulaire les compte sans rien attendre de leur code | en développement ; aucune dépendance de code |
| 83-5a | `kesh_vat::tax::merge_acquisitions` (test e2e de l'AC-9) | done |
| 83-2 (83-2a, 83-2b), 83-6 | 83-2a : le service tracé **générique sur l'usage** (AC-6, livré ici), `EXIGENCES_FORMULAIRE_TVA.export`, lignes d'export de `services_motif.rs` ; 83-2b lit `FormulaireTva` et la liste des périodes ; 83-6 (partie A) retire l'ancien rapport | backlog, dépendent de 83-1b |
| 83-3 (83-3a) | `formulaire_tva_et_entree` (AC-6, livré ici ; son `TauxParDate` couvre les codes d'achat, D-1b-4), `EXIGENCES_FORMULAIRE_TVA`, la variante de `DetailsTrace` à `report_type` paramétré — privée à `services/rapports.rs` : le service tracé de la concordance s'y écrit aussi | backlog |
| 83-4 | ajoutera motifs et part déductible aux 410/415/420 sur cette structure | backlog |
| 83-5b | convertira `FormulaireTva` en `kesh_vat::VatReturn` (383 agrégé par la crate, `merge_acquisitions` ; texte du 280 composé des libellés des codes, lus dans l'entrée de `formulaire_tva_et_entree`, 83-1a C-1a-11 ; UID lu aux inscriptions) ; **refuse** un formulaire qui porte un avertissement `blocking` | backlog |

### Le contrat consommé de 83-1a

Le tableau complet est dans la fiche 83-1a (*Dépendances*, « Le contrat livré à 83-1b ») et fait foi. Cette fille
emploie : `PeriodeCalendaire`, `periodes_de_l_annee`, `periode`, `bornes_assujetties`, `est_provisoire`,
`motif_d_indisponibilite` (les trois contrôles de l'AC-2, jamais réécrits), `MotifFormulaireIndisponible` (et
`From<MotifNonAssujetti>`), `LigneCodeeLue` (construite par `lignes_codees_suisses`), `CodeDuFormulaire` (une seule
construction, celle que 83-1a a choisie ; `form_box` `i16` de la colonne converti en `u16` par
`VatCode::form_box_u16`, une valeur qui ne convertit pas étant un `DbError::Invariant`, AC-6, C-1a-12), `TauxParDate` (rempli par `taux_des_lignes`), `EntreeFormulaire`
(assemblée par `formulaire_tva_et_entree`), `calculer_formulaire`, `FormulaireTva` (corps de la route ; `period` aux
mêmes noms que la liste de l'AC-3), `CodeAvertissementFormulaire::ALL` et `est_bloquant()` (assertions e2e : aucun
code ni caractère bloquant recopié), et `CHIFFRES_DU_FORMULAIRE` (assertions de l'invariant sur `figures`).

## Notes de version

*(à assembler à la release ; la rupture de l'ancienne route est écrite par 83-6 ; ces notes couvrent toute la story
83-1, 83-1a comprise)*

- **Ajouté** — Le formulaire de décompte de TVA (méthode effective) se calcule depuis les lignes codées du grand
  livre : `GET /api/v1/vat-periods/{year}` (périodes de l'année selon sa périodicité) et
  `GET /api/v1/vat-periods/{year}/{period}/form` (chiffres 200 à 910, ventes et acquisitions par taux, impôt dû ou
  avoir, et, pour chaque chiffre, les lignes comptées). Une diminution de contre-prestation compte dans la période de
  son écriture ; une écriture compte quelle que soit sa provenance (#390, #391, #1605).
- **À savoir** — Seules les lignes **codées** comptent. Jusqu'aux documents codés, une vente facturée n'entre au
  formulaire qu'une fois son écriture recodée. Le formulaire n'est servi qu'en méthode effective et en
  contre-prestations convenues ; une année non réglée, non assujettie, en TDFN, en taux forfaitaire ou en
  contre-prestations reçues est refusée par `409 VAT_FORM_UNAVAILABLE`, qui en dit la raison.

## Questions produit (registre, numéros inchangés)

Suivies ici : **Q-1-2** (tranchée par le mainteneur : l'ancien rapport est remplacé dans cette release par 83-2, sans
dépréciation ni note de « limite provisoire » ; une vente facturée n'entre au formulaire qu'une fois recodée — l'« À
savoir » ci-dessus le dit), **Q-1-5** (contre-prestations reçues refusées jusqu'à l'Epic 87, même pour une année sans
ligne différée, AC-2). Q-1-1, Q-1-6 et Q-1-7 sont suivies par 83-1a. **Q-1-3 et Q-1-8 sont tranchées par le décideur
TVA le 2026-12-06** et confiées au développement de 83-1a : une diminution hérite du code de la ligne diminuée
(exportation négative au 200 et au 220, jamais au 235 ; 235 réservé aux ventes imposables) ; une diminution d'une vente
ancienne va au chiffre et au taux anciens tant que le formulaire les porte. **Q-1-4 est tranchée** le même jour (deux
familles d'acquisitions, déduction au 400 ou au 405 selon le code) et appliquée par 83-4a (partie B).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (modèle A), skill `bmad-dev-story`, mode non interactif.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-83/e831b/`.

**Étape 0.** Le Change Log et les Pièges renvoient deux fois « à l'étape 0 » (fiche, l. 383 et l. 517), au même
point : si 83-1a demande le taux d'une diminution ancienne à la date de l'opération d'origine, `TauxParDate` doit le
porter. Relu au contrat livré par 83-1a : la diminution d'une vente ancienne ne lit **pas** `TauxParDate` à une date
ancienne, mais l'historique, `kesh-core/src/accounting/vat_form.rs:1201-1204` —
`let mut anciens: Vec<&TauxHistorique> = e.historique_des_taux.iter().filter(|h| h.categorie == categorie &&
h.au.is_some_and(|au| au < date))` (`ventes_anciennes_des_groupes`). `TauxParDate` reste donc lu aux seules dates
d'écriture des lignes ; l'historique est rempli par la lecture (`vat_form::historique_des_taux`, C-1b-3), et le test
e2e `la_diminution_d_une_vente_ancienne_au_chiffre_ancien` le prouve (revue P1 de 83-1a, L7).

**Gates réellement exécutés** (chiffres relevés aux journaux) :

| Gate | Commit | Résultat |
|---|---|---|
| Phase rouge, place 1 : nextest `binary(vat_form_repository) \| binary(vat_form_e2e) \| binary(services_motif) \| test(le_predicat_du_document)` (`rouge.log`) | non commité (ébauches `todo!`) | 59 exécutés, **27 passés, 32 échecs** (les ébauches) |
| Même filtre, place 1 (`vert1.log`) | `6910ad8fb` (arbre identique, avant commit) | **59 / 59** |
| `cargo fmt --all -- --check` | `970afde19` | vert |
| `cargo clippy --workspace --all-targets -- -D warnings` (`clippy.log`) | `6910ad8fb` | rouge : 1 erreur, `type_complexity` dans `vat_form_e2e.rs` |
| idem (`clippy2.log`) | `970afde19` (dernier commit de code) | **vert** |
| nextest complète, place 1, profil ci (`final.log`, serveur dev2) | `970afde19` | **7869 exécutés, 7869 passés** (6 lents), 23 ignorés |
| gate frontend (`front.sh 1b final`) | `970afde19` | check, lint-i18n-ownership, build verts ; **test:unit rouge** : 2 échecs sur 7413 (417 fichiers), `vat-refusals.test.ts` — la garde de la § 10 de `api-external.md` (liste close des codes `VAT_*`) ne connaissait pas les deux codes neufs ; corrigé en `716e0b0a5` |
| Vitest ciblé `vat-refusals.test.ts` (`vitest-refus.log`) | `716e0b0a5` (avant commit, arbre identique) | 4 / 4 |
| gate frontend (`front.sh 1b final2`) | `716e0b0a5` (dernier commit de code ; backend inchangé depuis `970afde19`) | **vert** : check, lint-i18n-ownership, test:unit **7413 / 7413** (417 fichiers), build |
| E2E Playwright | — | **non lancé** : aucune spec touchée ni neuve (aucun écran ; T5 de la fiche) |

**Reprises croisées** (`kesh-gate-logs/epic-tva/epic-83/reprises-croisees.md`), points de 83-1b et leur traitement :

| Point | Traitement |
|---|---|
| Notes de version : « la rupture … écrite par 83-2 » → 83-6 | section de la fiche hors du Dev Agent Record, non modifiée par l'agent de développement : **à reporter par l'orchestrateur** (« la rupture de l'ancienne route est écrite par 83-6 ») ; la phrase de `docs/api-external.md` qui annonce le retrait porte un repère neutre (« 83-2 : retirer… », à relire par 83-6) |
| AC-7 — liste réelle du travail dans `services_motif.rs` (variante `Svc`, cinq `match`, boucles `SERVICES`, `poser_livres` avec année réglée) | fait : `Svc::FormulaireTva`, `Dem::PeriodeTva`, bras explicites de `dem_defaut`, `portee_exigee`, `usage_export`, `jouer`, `requete` ; `SERVICES` à dix ; `poser_livres` inscrit la société et règle `ANNEE_TVA` (effective, trimestrielle, convenues) ; C-1b-6 |
| Cas (c) et boucles d'export (export non monté par la route) | cas (c-val) `continue`, cas (c-lec) période `9` (`Params::periode_inexistante`) ; `usage_export` en `Option<Usg>`, `Some(Usg::Pdf)` pour le formulaire : les boucles d'export (AC8 (d), (e), AC9 (a), (c)) jouent le **service**, jamais la route ; la ligne 20 de la table (par la route) est l'affichage seul |
| Garde `ac10_vi` 16 → 17 | fait (`services.len() == 17`, message nommant `formulaire_tva.rs de la 83-1b`) |
| l. 409 « 83-2c » → « 83-6, partie A » pour le retrait | tableau des dépendances, hors du Dev Agent Record : **à reporter par l'orchestrateur** |
| Écarts de 83-1a : `historique_des_taux` rempli de tous les taux `CH`, noms des types, conversions, `test-support` déjà activé | suivis (C-1b-3) ; noms réels employés |
| Revue P1 de 83-1a, L7 : un historique vide désactive Q-1-8 sans rien dire | la lecture le remplit toujours ; e2e diminution 2024 d'une vente 2023 → chiffre de 2023 à 7,7 % |
| 83-4a P4 : les e2e d'acquisition de 83-1b posent `formBox` | **non applicable avant 83-4a** : le code fusionné de 83-1a refuse une acquisition à chiffre posé (C-1a-20) ; les e2e d'acquisition sont sans `formBox` et 83-4a les adapte à son étape 0 (C-1b-9) |

### Completion Notes List

**Ce qui est livré :**

- `kesh-db` — `vat_rates` : `PorteeTaux::Historique` (réservée au décompte), le fragment des dates écrit une fois
  (`macro_rules! fragment_des_dates`, `PREDICAT_A_LA_DATE` = `active = TRUE AND ` + `PREDICAT_HISTORIQUE`),
  `find_for_category_at_date_historique` sur le corps commun `taux_de_categorie` (ordre `active DESC, id DESC` en
  historique), `historique_du_decompte` (tous les taux d'une juridiction, `jurisdiction = ?` lié), commentaire de module
  réécrit (deux accès datés, un prédicat). `vat_codes::find_by_ids_for_company` (sans filtre `active`).
  `vat_lines::code_du_formulaire` (pure, publique, `form_box_u16` sans seconde conversion, invariant si la conversion
  échoue). `repositories/vat_form.rs` (neuf) : `lignes_codees_suisses` (requête partie des lignes codées, jointures
  `journal_entries` / `vat_codes` / `accounts`, `jurisdiction = ?` lié à `JURIDICTION_DU_FORMULAIRE`, `vat_role IN (?,
  ?)` liés à `VatLineRole::Base/Tax`, `vat_codes.company_id = journal_entries.company_id`, aucun filtre `active`,
  aucun `SUM` ni jointure ligne-ligne, tri date / numéro / écriture / rang, énumérations en types de `kesh-core`,
  invariant sinon), `codes_des_lignes`, `taux_des_lignes` (mémoïsé par (catégorie, date), tout genre),
  `historique_des_taux`.
- `kesh-api` — erreurs `VatFormUnavailable` (`409`, `details { reason, year, period[, method] }`) et
  `VatPeriodNotFound` (`404`, `details { year, period, periodicity, count }`), `message_formulaire_indisponible`
  (exhaustive sur `MotifFormulaireIndisponible`) ; clés Fluent dans les quatre locales (quatre motifs et
  `error-vat-period-not-found`). `services/formulaire_tva.rs` (neuf) : `formulaire_tva_et_entree_sur` (sur une
  connexion), `formulaire_tva_et_entree`, `formulaire_tva`, `periodes_de_l_annee_tva` ; seuls `year_not_set` et la
  forme du numéro y sont jugés, méthode / mode / couverture par `motif_d_indisponibilite` de 83-1a.
  `services/rapports.rs` : `EXIGENCES_FORMULAIRE_TVA`, `DetailsTrace::PeriodeTva`, ses deux bras de `tracer`, deux
  fonctions d'audit neuves, `formulaire_tva_rapport<U: Usage>`. `routes/vat_periods.rs` (neuf), montage dans les
  routes authentifiées (`lib.rs`), `annee_du_chemin` rendue `pub(crate)`. `kesh-vat` en dev-dépendance (test de
  l'AC-9).
- Tests : `kesh-db/tests/vat_form_repository.rs` (13 tests), test pur du prédicat dans `vat_rates.rs`,
  `kesh-api/tests/vat_form_e2e.rs` (17 tests), `services_motif.rs` (ligne 20, dixième service, `usage_export` en
  `Option`, cas (c), garde `ac10_vi` à 17, deux handlers à `HANDLERS_MIGRES`).
- `docs/api-external.md` : ligne du tableau, note ¹ᵉ, deux codes d'erreur ; la garde frontend de ce tableau
  (`vat-refusals.test.ts`, liste close `AUTRES_CODES_VAT`) reçoit les deux codes (hors des modules de la fiche, exigé
  par la garde ; seul fichier du frontend touché).

**Tests d'abord** : les tests de `kesh-db`, d'e2e et de `services_motif` ont été écrits avant le code de lecture et
des services (ébauches `todo!` dans `vat_form.rs` et `code_du_formulaire`), constatés rouges (`rouge.log` : 59
exécutés, 27 passés, 32 échecs — tous sur les ébauches ; les 27 passés sont les gardes et refus qui précèdent toute
lecture), puis verts au premier passage du code (`vert1.log` : 59 / 59). Le changement de `vat_rates.rs`
(`Historique`, corps commun) a été écrit **avec** son test pur, sans phase rouge séparée.

**Écarts à la fiche** : aucun écart de comportement. Formes de signatures (C-1b-2) : `taux_des_lignes` prend `&mut
MySqlConnection` (plusieurs requêtes), les autres lectures un exécuteur ; corps public sur connexion
`formulaire_tva_et_entree_sur` en plus (C-1b-1) ; liste des périodes servie par `periodes_de_l_annee_tva`. Deux
fonctions d'audit au lieu d'« une fonction d'audit neuve » (C-1b-5). Le test d'une ligne en devise est un test
`kesh-db` (choix laissé par l'AC-9). Aucun manuel, aucun écran, aucune capture (aucun contrôle visible, la fiche
l'exclut) ; aucun registre de routes ou d'audit touché (`audit_route_registry.rs` ne compte que les routes
mutantes ; actions `report.generated` / `report.exported` déjà libellées) ; `sitesTotal` inchangé (aucune clé
d'écran) ; aucune migration ni compteur de migration.

**Compteurs recomptés à la source** : `grep -cE '^        num: [0-9]+,' crates/kesh-api/tests/services_motif.rs` → 20
(assertion : vingt lignes, dix-neuf couples) ; `ls crates/kesh-api/src/services/*.rs | wc -l` → 17 ; clés
`error-vat-form-unavailable-*` : 4 dans chacune des quatre locales, `error-vat-period-not-found` : 1 dans chacune.
Garde des numéros 3xx sur les fichiers neufs de production (`grep -nE "\b3[0-9]{2}\b"` sur `vat_form.rs` de
`kesh-db`, `services/formulaire_tva.rs`, `routes/vat_periods.rs`) : aucune occurrence ; sur les lignes ajoutées de
production, une seule, un numéro d'issue en commentaire (`#395`).

### File List

- `Cargo.lock` (modifié : `kesh-vat` dans les dépendances de `kesh-api`)
- `crates/kesh-db/src/repositories/mod.rs` (modifié)
- `crates/kesh-db/src/repositories/vat_form.rs` (neuf)
- `crates/kesh-db/src/repositories/vat_rates.rs` (modifié)
- `crates/kesh-db/src/repositories/vat_codes.rs` (modifié)
- `crates/kesh-db/src/repositories/vat_lines.rs` (modifié)
- `crates/kesh-db/tests/vat_form_repository.rs` (neuf)
- `crates/kesh-api/Cargo.toml` (modifié : dev-dépendance `kesh-vat`)
- `crates/kesh-api/src/errors.rs` (modifié)
- `crates/kesh-api/src/lib.rs` (modifié)
- `crates/kesh-api/src/routes/mod.rs` (modifié)
- `crates/kesh-api/src/routes/vat_periods.rs` (neuf)
- `crates/kesh-api/src/routes/vat_settings.rs` (modifié : `annee_du_chemin` en `pub(crate)`)
- `crates/kesh-api/src/services/mod.rs` (modifié)
- `crates/kesh-api/src/services/formulaire_tva.rs` (neuf)
- `crates/kesh-api/src/services/rapports.rs` (modifié)
- `crates/kesh-api/tests/services_motif.rs` (modifié)
- `crates/kesh-api/tests/vat_form_e2e.rs` (neuf)
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` (modifiés)
- `docs/api-external.md` (modifié)
- `frontend/src/lib/features/journal-entries/vat-refusals.test.ts` (modifié : les deux codes neufs dans la liste close
  `AUTRES_CODES_VAT` de la garde de la § 10)
- `_bmad-output/implementation-artifacts/83-1b-formulaire-effectif-lecture-routes.md` (cette fiche)
- `_bmad-output/implementation-artifacts/epic-83-choix-autonomes.md` (C-1b-1 à C-1b-9)

## Change Log

- 2026-12-06 — Fiche née du **découpage** de 83-1 (validée en P1 et P2 ; signal de la P2 : un MEDIUM recyclé de la P1
  et la taille, dix-huit AC) ; décision de l'orchestrateur, registre C-0-6. Coupure par crate, sans cycle : cette
  fille porte `kesh-db`, `kesh-api` et `docs/` (AC-2 à AC-4, AC-14 à AC-16 de la mère, la lecture historique des taux
  de l'AC-7, et les tests `kesh-db` et e2e des AC-5 à AC-13 bis) ; elle dépend de 83-1a. Porte les `closes` de la PR
  (#390, #391, #1605) et les notes de version. Statut `drafted` ; validation à lancer.
- 2026-12-06 — **Validation P3** (première passe sur la fille ; passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 4 MEDIUM,
  10 LOW avant remédiation, tous remédiés. MEDIUM : (1) le contrat que 83-2a et 83-3a attendent (variante qui rend
  l'entrée, service tracé générique sur l'usage, `report_type` paramétré, ligne de `services_motif.rs`) n'était ni livré
  ni tranché — AC-6, AC-7, T2, Dépendances, D-1b-1 ; (2) les messages d'erreur de l'API (`409`, `404`) sans clés Fluent
  dans les quatre locales — AC-2, T2, D-1b-2 ; (3) le test de l'horloge nommait `KESH_TEST_INSTANT` au lieu de
  `common::horloge::avec_horloge` (patron réel de `horloge_routes_e2e.rs`) et risquait de rougir sous le gate rejoué à
  instant décalé — AC-1 ; (4) aucun test d'écriture mixte `CH`/`DE` (note internationale § 7) — AC-4. LOW : numéro de
  `period` canonique ; ordre des motifs de la liste et bornes toujours calculées ; ligne citée `:40` → `:41` ; rôles de
  ligne liés et non littéraux ; valeurs illisibles en `DbError::Invariant` ; taux lus pour les seuls genres `sale` et
  `acquisition` ; lecture sur une seule connexion ; bornes de la trace (calendaires) et refus sans trace ; `Historique`
  réservée au décompte, `rates_not_valid` inchangé ; lignes au tableau des codes d'erreur de `api-external.md` ; numéro
  d'IDE (D-1b-3). Aucun MEDIUM ne vient d'une remédiation des passes P1 et P2 de la mère (conception d'origine du
  découpage). Pas de signal de splitting (quatre modules). Statut laissé à `drafted` (MEDIUM rendus : une passe P4 est à lancer).
- 2026-12-06 — **Validation P4 (commune à 83-1a et 83-1b)** (passe complète, modèle B ; les deux fiches relues ensemble
  contre leurs P3 faites séparément, le code de la tête et les fiches 83-2/83-2a, 83-3a, 83-4a, 83-5b) : **0 CRITICAL,
  0 HIGH, 4 MEDIUM, 8 LOW** avant remédiation, tous remédiés. MEDIUM : (1) 83-1b restreignait en P3 la lecture des
  taux aux genres `sale` et `acquisition`, alors que 83-3a (base × taux d'un achat, `avertissements_du_groupe`,
  `vat_lines.rs:534`, `:567`) et 83-4a (TVA attendue d'un achat partiellement déductible) lisent le `TauxParDate` de
  l'entrée — recyclage de la P3 de 83-1b ; 83-1b AC-6 (tous genres, test `kesh-db`), D-1b-4, et le contrat de 83-1a ;
  (2) 83-1b AC-2 et AC-3 laissaient « une fonction du service, ou une fonction pure ajoutée par 83-1a si son
  développement l'a fait » alors que 83-1a livre `motif_d_indisponibilite` (C-1a-1) et que 83-1b doit l'appeler ; le
  contrat consommé de 83-1b l'omettait, avec `CodeAvertissementFormulaire::ALL`, `est_bloquant` et
  `CHIFFRES_DU_FORMULAIRE` — recyclage (remédiations simultanées des deux P3, non croisées) ; (3) le générateur des
  propriétés, privé à `vat_form_tests.rs`, n'était visible ni de `vat_concordance.rs` (83-3a) ni de `kesh-api`
  (83-5b), qui le réemploient — recyclage de la P3 de 83-1a (C-1a-4, C-1a-8) ; module `vat_form_generateur.rs` sous
  feature `test-support` sans dépendance, extensible (AC-6, T1, C-1a-9) ; (4) les noms des champs de `period` du
  formulaire n'étaient pas écrits (83-2 et la liste de 83-1b disent `calendarFrom`/`from`, 83-5b `registeredFrom`) —
  conception d'origine ; AC-14 et contrat. LOW : champs `box` (mot réservé de Rust) nommés `chiffre` avec
  `serde(rename)` et code d'avertissement typé (C-1a-10) ; contribution d'impôt sans taux hors des cinq chiffres
  (`(0, 0)`, propriété) ; agrégation du 383 par la génération de `kesh-vat` (`lib.rs:185`), non par 83-5b ; texte du
  280 fait des libellés (choix C-5b-11), `label` porté par `CodeDuFormulaire` (C-1a-11) ; types des paramètres des
  services (`year: i32`, `period: &str`, D-1b-5) ; conversion `form_box` `i16` → `u16` ; ligne citée `:40` restée
  dans les Dev Notes de 83-1b. Valeurs grepées dans les deux fiches après patch. Choix C-1a-1 à C-1a-11 et D-1b-1 à
  D-1b-5 reportés au registre. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-1ab-validate-p4.md`. Statut laissé à
  `drafted` : des MEDIUM ont été rendus, une passe de plus est nécessaire (remédiations du contrat non relues).
- 2026-12-06 — **Validation P5 (ciblée sur la P4, commune à 83-1a et 83-1b)** (passe ciblée, modèle A ; une seule lentille : les remédiations du commit `6aba1972f`, relues au code de la tête) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW** avant remédiation, tous remédiés. Les remédiations M1 à M4 de la P4 et les LOW 1 à 8 sont justes au code et cohérentes entre les deux fiches (taux de tout genre, `motif_d_indisponibilite` appelé par 83-1b, générateur sous `test-support`, noms des champs de `period`, `chiffre`/`serde(rename = "box")`, effet `(0, 0)`, 383 agrégé par `kesh-vat`, `label`, types des paramètres), valeurs grepées dans les deux fiches : seules restent les entrées historiques des Change Logs. MEDIUM : (1) la remédiation du LOW 6 de la P4 (conversion `form_box` `i16` → `u16`) écrivait une conversion neuve (`u16::try_from`, valeur négative en `DbError::Invariant`) alors que `VatCode::form_box_u16` existe (`vat_code.rs:72`, employée par `routes/vat_codes.rs:419`, `:645`, `:742`) et qu'elle avale une valeur hors `u16` en `None` (le code retomberait au chiffre dérivé, sans le dire) ; et le test « `form_box` négatif » était inatteignable par insertion (`chk_vat_codes_form_box`, 100 à 999) — recyclage de la P4 ; 83-1b AC-6, contrat consommé, tests ; 83-1a AC-14 ; C-1a-12. LOW : feature `test-support` absente de la tâche T1 (pas de section `[features]` à `kesh-core/Cargo.toml` ; l'auto-dépendance de développement du patron `kesh-qrbill` y est sans objet, `cfg(test)` suffit) ; fonction de lecture des codes sans nom (`codes_des_lignes`) ; signature de `inscription_a_la_date` (rend l'inscription, dont `statut_a_la_date` a besoin) ; règle des codes `outside` détachée de son paragraphe par la P4 (remise avant l'invariant) ; commande de recompte `grep -c 'num:'` de `services_motif.rs` qui rend 21 pour 19 lignes (remplacée) ; écriture mixte `CH`/`DE` à poser en deux groupes (rang 9, un groupe ne porte qu'un code). Rapport : `kesh-gate-logs/epic-tva/epic-83/83-1ab-validate-p5.md`. Statut laissé à `drafted` : un MEDIUM a été rendu (une passe de plus est nécessaire ; sa remédiation ne touche que des textes de fiche).
- 2026-12-06 — **Validation P6 (ciblée sur la P5, commune à 83-1a et 83-1b)** (passe ciblée, modèle B ; une seule lentille : les remédiations du commit `8b9957951`, relues au code de la tête) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW** avant remédiation, tous remédiés. Remédiations de la P5 justes au code : `VatCode::form_box_u16` (`vat_code.rs:72`, `self.form_box.and_then(|b| u16::try_from(b).ok())`), `chk_vat_codes_form_box` (`20261203000001_vat_codes.sql:69`), `code_lu(c: &VatCode)` (`repositories/vat_lines.rs:44`, la conversion s'y applique) ; `kesh-core/Cargo.toml` sans `[features]`, patron `kesh-qrbill/Cargo.toml:27`, `kesh-api/Cargo.toml:157`, `resolver = "3"` ; générateur sous `cfg(any(test, feature = "test-support"))` réemployable par 83-3a (même crate) et 83-5b (dev-dépendance à feature) ; `statut_a_la_date` (`vat_settings.rs:541-548`) clone l'inscription trouvée, d'où `-> Option<&Inscription>` ; `grep -cE '^        num: [0-9]+,'` rend 19, `grep -c 'num:'` 21 (`:364`, `:1755`), assertion `:795`, commentaire `:4` ; rang 9 `vat_lines.rs:698`. LOW : (1) la construction qui lève `DbError::Invariant` n'avait pas de nom, si bien que le test « en mémoire » n'avait rien d'appelable sans base : `code_du_formulaire(&VatCode)` pure et publique (ou `code_lu`), AC-6 et tableau des tests ; (2) écriture mixte en deux groupes : la ligne `DE` seule de son groupe tombe au rang 10 (`vat_lines.rs:700-706`) sans base déclarée — écrit, et le rang 10 ajouté au repli ; (3) 83-3a (AC-13, dépendances) place encore le générateur dans `vat_form_tests.rs` en `pub(crate)`, contre C-1a-9 (réemploi possible, texte de 83-3a à aligner à sa prochaine passe ; note ajoutée à C-1a-9). Valeurs grepées dans les deux fiches (`try_from`, `négatif`, `grep -c 'num:'`, `Cargo.toml:32`) : seules restent C-1a-12 (alternative écartée) et les entrées historiques. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-1ab-validate-p6.md`. Aucun finding au-dessus de LOW : validation terminée, statut `ready-for-dev`.
- 2026-12-06 — **Décisions du décideur TVA (2026-12-06)** appliquées : Q-1-3 et Q-1-8 tranchées (règle des diminutions :
  code de la ligne diminuée, exportation négative au 200 et au 220 et jamais au 235, 235 réservé aux ventes imposables ;
  vente ancienne au chiffre et au taux anciens tant que le formulaire les porte), confiées au développement de 83-1a ;
  Q-1-4 tranchée, appliquée par 83-4a (partie B). Modifiés : paragraphe des questions produit et table « Choix et
  questions » (Q-1-3, Q-1-4, Q-1-8 ne sont plus « suivies » mais tranchées) ; Pièges : la lecture ne recalcule pas le
  chiffre d'une diminution, le taux ancien se lit à la date que demande 83-1a (à relire à l'étape 0). Aucun AC changé.
  Statut inchangé.
- 2026-12-06 — **Développement** (agent de développement, modèle A ; skill `bmad-dev-story`, mode non interactif).
  Étape 0 : les deux renvois « à l'étape 0 » (l. 383, l. 517) relus au code de 83-1a — la diminution ancienne lit
  `historique_des_taux`, non `TauxParDate` (`kesh-core/src/accounting/vat_form.rs:1201-1204`, citée au Dev Agent
  Record). Tests d'abord (59 tests ciblés, 32 rouges sur les ébauches, puis 59 verts). Livré : lecture `kesh-db`
  (`vat_form.rs`, `PorteeTaux::Historique`, `find_for_category_at_date_historique`, `historique_du_decompte`,
  `find_by_ids_for_company`, `code_du_formulaire`), services `formulaire_tva` et `formulaire_tva_rapport`, routes
  `/vat-periods`, refus `409`/`404` en quatre locales, trace `vat-form`, `services_motif.rs` (ligne 20, dixième
  service), `docs/api-external.md` ; et, exigé par une garde du frontend, les deux codes neufs dans
  `vat-refusals.test.ts`. Choix C-1b-1 à C-1b-9 au registre. Gates : clippy vert ; nextest complète 7869 / 7869 ;
  gate frontend au dernier commit (Dev Agent Record). Deux reprises croisées touchent des sections hors du Dev Agent
  Record (notes de version : « 83-2 » → « 83-6 » ; dépendances, l. 415 : « 83-2c » → « 83-6, partie A ») : à
  reporter par l'orchestrateur. Statut `review`.
- 2026-12-07 — **Revue de code P1** (passe complète, modèle B ; rapport : `kesh-gate-logs/epic-tva/epic-83/83-1b-review-p1.md`) :
  0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW ; prémisse de chacun relue au code, aucun rejet. **Corrigés** : M-1 — test
  `formulaire_tva_services_publics_motif` (`services_motif.rs`) : refus MCP sans portée et sans `BooksRead`, avant la
  lecture (société inexistante), contrôle positif MCP et API, exécution sur une `Lecture` en lecture seule, pour les
  quatre services publics (`periodes_de_l_annee_tva`, `formulaire_tva_et_entree[_sur]`, `formulaire_tva`) ; L-1 —
  `formulaire_tva_et_entree` lit sur un `ReadSnapshot` (doc du module et de `services/mod.rs` alignés) ; L-2 — liste
  de `services/mod.rs` (nom `periodes_de_l_annee_tva`, `formulaire_tva_et_entree_sur`) ; L-3 — garde lexicale
  `PorteeTaux::Historique` réservée à `find_for_category_at_date_historique` et `taux_de_categorie`
  (`vat_rates_acces_garde.rs`, avec sondes) ; L-4 — liste close des appelants de `historique_du_decompte` (même
  garde, avec sondes) ; L-5 — branches préparées pour 83-3a gardées et commentées ; L-6 — replis français à
  apostrophe typographique ; L-7 — `invariants` appelé après chaque formulaire à 200 de `vat_form_e2e.rs`. Valeurs
  grepées (noms de fonctions, `PorteeTaux::Historique`, replis) : aucune autre copie. **Fichiers de production
  touchés** : `services/formulaire_tva.rs`, `services/mod.rs` (doc), `errors.rs` (replis). **Renvoyé en issue** :
  rien. Le test de M-1 n'a pas été éprouvé par mutation (exigence retirée). Gates : fmt ; clippy workspace vert ;
  nextest ciblée `kesh-api` (`services_motif`, `vat_rates_acces_garde`, `vat_form_e2e`, lib, `textes_coherents`,
  `services_rollout` ; `kesh-db` non touché) 140 / 140 ; pas de frontend ni d'écran touchés (ni `front.sh` ni E2E).
  Boucle non close : le correctif touche la production (L-1) — passe ciblée à lancer.

## Correspondance mère → filles

Chaque élément de la fiche 83-1 va dans une fille et une seule ; un AC de la mère coupé entre calcul pur et lecture
ou e2e apparaît sur deux lignes, chacune sa part.

### Critères d'acceptation

| Mère | Part | Fille |
|---|---|---|
| AC-1 | périodes, `periode`, bornes assujetties et leurs tests | 83-1a AC-1 |
| AC-2 | règle « provisoire » pure (`est_provisoire`, entrée `aujourd_hui`) et tests purs | 83-1a AC-14 (puce 2) |
| AC-2 | horloge injectable, garde de la date du jour, e2e à horloge arrêtée (`avec_horloge`), période future servie | 83-1b AC-1 |
| AC-3 | `MotifFormulaireIndisponible` (liste fermée, chaînes, `From<MotifNonAssujetti>`) | 83-1a AC-2 |
| AC-3 | refus `409`/`404`/`400`, ordre des contrôles, messages, contrôles de méthode, mode, couverture | 83-1b AC-2 |
| AC-4 | route de liste | 83-1b AC-3 |
| AC-5 | défense en profondeur de la fonction pure, `VAT_FORM_FOREIGN_LINE_IGNORED`, test pur `DE` | 83-1a AC-3 |
| AC-5 | clause `jurisdiction = ?` liée, pas de filtre `active`, `company_id` lié, test du code désactivé, e2e `DE` | 83-1b AC-4 |
| AC-6 | règle ligne à ligne, base déclarée, différés ignorés, tests purs | 83-1a AC-4 |
| AC-6 | test e2e (groupe à plusieurs lignes `tax`) ; différés exclus par la lecture | 83-1b AC-9, AC-6 |
| AC-7 | chiffre à la date, regroupement (chiffre, taux), taux requis pour 3xx/38x seulement, avertissements, garde 3xx, tests purs 2023/2024 et deux taux | 83-1a AC-5 |
| AC-7 | `PorteeTaux::Historique`, `find_for_category_at_date_historique`, commentaire de module, tests `kesh-db`, e2e 2023/2025 et deux taux | 83-1b AC-5 |
| AC-8 | règle des ventes, 235, 205, 289, 299, invariant en propriété, 900/910 | 83-1a AC-6 |
| AC-8 | #391 (T1/T3, contre-passation) et invariant dans chaque e2e | 83-1b AC-9 |
| AC-9 | acquisitions, constante 400, `est_cote_impot_prealable` `pub`, lignes non agrégées, test pur deux taux | 83-1a AC-7 |
| AC-9 | e2e deux taux → deux lignes 383 et `merge_acquisitions` | 83-1b AC-9 |
| AC-10 | impôt préalable et corrections | 83-1a AC-8 |
| AC-10 bis | inventaire des non-résolus, tableau, propriété, `blocking` | 83-1a AC-9 |
| AC-11 | 500, 510, arrondi par `kesh-vat` | 83-1a AC-10 |
| AC-12 | `Decimal` exact, CHF, `amount_currency` non porté | 83-1a AC-11 |
| AC-12 | test d'une ligne en devise lue par le dépôt | 83-1b AC-9 |
| AC-13 | `lines`, champs, contributions, propriété Σ contributions = chiffre | 83-1a AC-12 |
| AC-13 | ordre de lecture ; #1605, #390 ; assertion Σ dans chaque e2e | 83-1b AC-6, AC-9 |
| AC-13 bis | jours inscrits dans la fonction pure, `inscription_a_la_date`, tests purs | 83-1a AC-13 |
| AC-13 bis | lecture sur la période calendaire ; e2e | 83-1b AC-6, AC-9 |
| AC-14 | puce 1 (module, types, `calculer_formulaire`, `CodeDuFormulaire`) et puce 4 (forme du résultat) | 83-1a AC-14 |
| AC-14 | puce 2 (`kesh-db/src/repositories/vat_form.rs`) et puce 3 (service `formulaire_tva`) | 83-1b AC-6 |
| AC-15 | route du formulaire, trace | 83-1b AC-7 |
| AC-16 | documentation | 83-1b AC-8 |

### Tâches

| Mère | Fille |
|---|---|
| T1 (`kesh-core`) | 83-1a T1 |
| T2 (`kesh-db`) | 83-1b T1 |
| T3 (`kesh-api`) | 83-1b T2 |
| T4 (e2e) | 83-1b T3 |
| T5 (`docs/api-external.md`) | 83-1b T4 |
| T6 (gates) | 83-1a T2 (gates de `kesh-core`) et 83-1b T5 (gates, recompte des compteurs) |

### Tests prescrits

| Mère | Fille |
|---|---|
| ligne `kesh-core` (`vat_form.rs`) | 83-1a, intégralement (plus : provisoire, deux lignes 38x, deux taux 303, sérialisation) |
| ligne `kesh-db/tests/vat_form_repository.rs` | 83-1b, intégralement |
| ligne `kesh-api/tests/vat_form_e2e.rs` | 83-1b, intégralement (plus : code désactivé, groupe à plusieurs `tax`, années, taux désactivé, jours inscrits, assertions d'invariant) |

### Choix et questions (numéros du registre inchangés)

| Élément | Fille |
|---|---|
| C-1-2, C-1-4, C-1-5, C-1-6, C-1-7, C-1-8, C-1-10, C-1-15, C-1-18, C-1-19, C-1-20, C-1-22, C-1-24 | 83-1a |
| C-1-1, C-1-3, C-1-9, C-1-11, C-1-12, C-1-13, C-1-14, C-1-16, C-1-17, C-1-21, C-1-23 | 83-1b |
| Q-1-1, Q-1-6, Q-1-7 | 83-1a |
| Q-1-3, Q-1-8 (tranchées le 2026-12-06) | 83-1a (calcul) |
| Q-1-4 (tranchée le 2026-12-06) | 83-4a, partie B |
| Q-1-2, Q-1-5 | 83-1b |
| Découpage | C-0-6 (registre) |

### Autres sections

| Mère | Fille |
|---|---|
| Story, conception recopiée (points 1 à 8) | points 2, 3, 5, 7 → 83-1a ; point 8 (API) → 83-1b ; points 1, 4, 6 dans les deux (règle de fond commune, sans contradiction) |
| Exigences de l'orchestrateur | réparties, chaque fille les siennes |
| Dev Notes — ancien rapport, patron de rapport, entité `VatCode`, taux, réglages `kesh-db`, colonnes, horloge, année du chemin | 83-1b |
| Dev Notes — codes, chiffres datés, réglages `kesh-core`, lignes codées `kesh-core`, `kesh-vat` | 83-1a |
| Pièges — 235/TVA-0005, double base, taux absent, codes par nom, 500 du formulaire et du XML | 83-1a |
| Pièges — jointure base ↔ TVA, date du jour, factures non codées, `tracer` exhaustif | 83-1b |
| Splitting préventif (signal P2) | C-0-6 ; chaque fille note sa taille |
| Dépendances | réparties ; 83-1b dépend de 83-1a (contrat dans 83-1a) |
| Notes de version | 83-1b seule |
| Change Log P1, P2 | restent dans la mère (historique), non recopiés |

- **Revue de code P2** (2026-12-07, passe ciblée sur `aec93dae4`, modèle A) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW —
  boucle de revue terminée. Lot des LOW par l'orchestrateur : P2-1 (la documentation de `services/mod.rs` et de
  `formulaire_tva.rs` dit que `periodes_de_l_annee_tva` n'ouvre pas d'instantané) et P2-2 (paragraphe soudé) corrigés,
  commentaires seulement ; P2-3 (exigence extérieure de `formulaire_tva_et_entree` non éprouvée seule, car
  `formulaire_tva_et_entree_sur` re-exige) accepté tel quel : pas de trou, la double exigence est voulue. Trend : P1
  complète 0/0/1/7 → P2 ciblée 0/0/0/3. Gate final : voir l'entrée suivante.
- **Gate final** (2026-12-07, à `8fd3de4d1`, après la remédiation P1 et le lot P2, commentaires seulement) : nextest
  complète, place 1, 7874/7874, 23 ignorés ; clippy du workspace vert à `aec93dae4` ; front.sh vert à `716e0b0a5`
  (frontend inchangé depuis). Statut : done.
