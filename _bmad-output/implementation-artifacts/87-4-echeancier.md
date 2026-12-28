# Story 87-4 : L'échéancier de la TVA

Status: done

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception). Fiche écrite le 2026-12-10 en
mode non interactif, en même temps que les fiches 87-5a et 87-5b, qui peuvent encore bouger : elle s'appuie sur les
**noms partagés** du fichier d'epic (`_bmad-output/planning-artifacts/epic-87-recu-periodes-acomptes.md`) et écrit à
la section « Dépendances » ce qu'elle attend de chacune et des Epics 83, 84, 85, 86 et 104, pour que la validation
le recontrôle. Story découpée au kickoff (serveur et écran dans une seule story, déclaré au kickoff) : elle ne se
découpe pas davantage (voir « Dérogation à la règle de splitting »). **Aucune migration.** Les choix sont sous « Choix
autonomes et questions produit » (`C-4-k`, `Q-4-k`), à reporter au registre par l'orchestrateur. 87-4 se développe la
première (C-0-1) ; les Epics 104 (ex-TVA-4b) et 85 sont repris dans la branche de l'epic depuis le 2026-12-17 (fusions
`8fc4dc290` et `a3e000764`) : elle se branche sur ce qu'ils ont livré. Les doc-comments du code de l'Epic 104 disent encore
« Story tva4b-k » ; ses fiches se nomment `104-k`.*

## Story

En tant qu'**utilisateur d'une société assujettie à la TVA (tout rôle, Lecteur compris)**,
je veux **voir, pour une année, chaque échéance de la TVA — remise et paiement de chaque période, décompte annuel,
date limite des corrections de l'exercice et finalisation, acomptes — avec son statut (déposé, en brouillon, à faire,
en retard ; payé quand Kesh le sait), la date de départ de l'intérêt moratoire d'une échéance manquée, et un
avertissement quand le chiffre d'affaires franchit le seuil de libération**,
afin de **ne manquer aucun délai de l'AFC sans tenir de calendrier à part, en sachant que Kesh signale et ne calcule
ni l'intérêt ni l'assujettissement à ma place**.

## Contexte

- **Ligne du fichier d'epic** : « route et écran : remise et paiement de chaque période (60 jours, art. 71 et 86),
  décompte annuel (fin février), corrections de l'exercice (période du 180e jour, finalisation au 240e, art. 72),
  acomptes (art. 86a) ; intérêt moratoire signalé avec sa date de départ ; seuil de libération averti (art. 10) ;
  manuel ; captures ». Dépend de TVA-4 (84-3a). Principe 6 du fichier d'epic : « L'échéancier signale, il ne calcule
  pas l'intérêt moratoire (l'AFC le facture) ; le seuil de libération est averti, jamais imposé. »
- **Conception** § 3.3 (l'échéancier), § 6.3 (acomptes : 30 mai, 30 août, 30 novembre ; 30 août en TDFN), § 0
  principe 5 (refuser l'impossible, avertir sur le discutable), § 2.2 dernière ligne (avertir quand le chiffre
  d'affaires de l'année franchit le seuil de libération).
- **Droit** (`droit-tva.md`) : § 6 — remise (art. 71 LTVA) et paiement (art. 86 al. 1) dans les 60 jours qui suivent
  la fin de la période ; exemple T3 2026 dû le 29.11.2026, « l'usage 30.11 est à confirmer » ; intérêt moratoire
  « dû sans sommation » (art. 87 al. 1) ; intérêt rémunératoire d'un remboursement dès le 61e jour (art. 88 al. 4) ;
  taux et seuil de 100 CHF à confirmer (§ 11.6). § 3.2 — décompte annuel « avant la fin février de l'année
  suivante » ; acomptes (art. 86a) : un quart aux 30 mai, 30 août et 30 novembre en effective et au taux forfaitaire
  (minimum 500 CHF), une moitié au 30 août en TDFN (minimum 1 000 CHF) ; retard d'acompte : intérêt moratoire (art. 87
  al. 1bis). § 7.1 et § 7.3 — corrections : période qui contient le 180e jour après la fin de l'**exercice
  commercial** (art. 72 al. 1), finalisation au 240e jour. § 5 — libération sous 100 000 CHF de chiffre d'affaires
  (art. 10 al. 2 let. a), compté sur les contre-prestations **convenues**, hors TVA, prestations non exclues
  (al. 2bis) ; fin de la libération quand le seuil est atteint (art. 14 al. 3) ; une baisse s'annonce (al. 5).
- **Registre** : C-0-8 (échéancier calculé à la lecture, sans table ; « 60 jours » calculé, constante nommée ;
  l'usage d'une date arrondie reste à confirmer), **C-0-12** (un seul calcul de l'échéance et du statut de paiement
  d'un décompte : celui de 104-3, `vat_payment::echeance_du_paiement` et `statut_du_paiement` ; 87-4 les réemploie, n'en
  écrit pas de second), Q-0-3 (seuil de libération averti dans les deux sens, jamais de
  refus, calcul approché depuis les codes de vente, approximation écrite), Q-0-5 (intérêt moratoire signalé avec sa
  date de départ, le lendemain de l'échéance, sans calcul ni taux).

### Ce qui existe et se réemploie (DRY), lu au code de la branche `epic/tva-7-recu` (la tête n'est pas citée : elle bouge ; L-g de l'étape 0)

- **Les délais de l'art. 71 et de l'art. 72 sont déjà calculés** par la concordance annuelle (84-5),
  `crates/kesh-core/src/accounting/vat_annual.rs` :
  - `JOURS_DE_CORRECTION = 180` (`:48`), `JOURS_DE_FINALISATION = 240` (`:51`), `JOURS_DE_REMISE = 60` (`:55`) ;
  - `echeance_de_remise(p, periodicite)` (`:865-873`) : fin + 60 jours, dernier jour de février de l'année suivante
    pour la périodicité annuelle — **la** règle de l'échéance, que 104-5 (C-5-4) annonce que 87-4 lira aussi ;
  - `delais_de_correction(exercices, year, periodicite_suivante, periodicite_de_l_annee, aujourd_hui)`
    (`:982-1020`) → `Vec<DelaiDeCorrection>` (`:899-913` : exercice, `correction_day`, `deadline_period`,
    `filing_due`, `finalized_on`, `finalized`, `deadline_passed`, `status`), un par exercice qui chevauche l'année, ou
    un seul supposé sur le 31 décembre ; `statut_du_delai` (`:917`) ;
  - `ExerciceResume` (`:65-71`).
  87-4 **n'écrit aucun** de ces calculs une seconde fois : elle les appelle.
- **Les périodes et leur statut de dépôt sont déjà servis** par `GET /api/v1/vat-returns?year=` (84-3a) :
  `crates/kesh-api/src/services/depots_tva.rs`, `depots_de_l_annee(acces, lecture, year, period)` (`:667`) →
  `DepotsDeLAnnee { year, periodicity, periods: Vec<PeriodeEtDepot>, returns: Vec<ResumeDuDepot> }` (`:611`) ;
  `PeriodeEtDepot` (`:575`) aplatit `PeriodeDeLaListe` (`services/formulaire_tva.rs:212`, bornes calendaires et
  assujetties, `provisional`, `available`, `unavailableReason`) et porte `filing: StatutDepot` (`:153` : `none`,
  `draft`, `filed`, `reopened`, `currentReturnId`, `draftId`, `revision`, `filedAt`), calculé par la règle pure
  `statut_de_la_periode` (`:166`) ; `ResumeDuDepot` (`:584`) porte `amount_due` (montant confirmé, posé par
  104-3) et `computed_amount_due`. Une année non réglée rend `periods: []`, `periodicity: null`, sans `409`
  (`:672-680`). **87-4 part de cette fonction** (une seule lecture des décomptes, une seule règle du statut de dépôt).
- **Les exercices et la périodicité de l'année suivante** se lisent déjà pour les délais :
  `crates/kesh-api/src/services/concordance_annuelle.rs`, `exercices_sur` (`:279-302`, privée) et le début de
  `notices_de_la_concordance_avec` (`:436-450`, sous l'enveloppe `notices_de_la_concordance` `:417-425` : exercices, `vat_settings::load_for_company_on`, périodicité de `year + 1`,
  appel de `delais_de_correction`). 87-4 extrait ce bloc en **une** fonction `pub(crate) async fn
  delais_de_l_annee_sur(conn, company_id, year, periodicite, aujourd_hui) -> Result<Vec<DelaiDeCorrection>,
  AppError>`, appelée par la concordance (comportement inchangé, ses tests restent verts) et par l'échéancier.
- **Le paramètre `year` unique** est jugé à la main, à l'identique, dans deux handlers : `list_vat_returns`
  (`routes/vat_returns.rs:237`) et `get_annual_reconciliation` (`:486`). 87-4 serait la troisième copie :
  elle extrait `pub(crate) fn annee_unique(paires: &[(String, String)]) -> Result<i32, AppError>` (mêmes messages,
  `annee_du_chemin` au bout) et l'emploie aux trois sites (C-4-9). **Lieu (L-a de l'étape 0)** : un module neuf
  `crates/kesh-api/src/services/parametres.rs`, qui reçoit aussi `annee_du_chemin` (déplacée de
  `routes/vat_settings.rs:321`, réexportée là par `pub(crate) use` : ses appelants et son test ne changent pas) ; le
  service de l'échéancier n'importe ainsi rien de `routes` (aucune inversion de couche), et les deux handlers l'appellent
  depuis `services` (C-4-25).
- **Les lignes codées et leurs codes** se lisent par `kesh_db::repositories::vat_form::lignes_codees_suisses`
  (`crates/kesh-db/src/repositories/vat_form.rs:59`) et `codes_des_lignes` (`:179`), comme le fait
  `entree_de_la_periode_sur` (`services/formulaire_tva.rs:146-167`) ; `LigneCodeeLue` (`vat_form.rs` de kesh-core,
  `:421` : entre autres `vat_code_id`, `vat_role`, `debit`, `credit`) ; `CodeLu { kind, …, form_box }`
  (`crates/kesh-core/src/accounting/vat_lines.rs:121-136`) ; `VatCodeKind::Sale` (`vat_codes.rs:31-43`) ;
  `VatLineRole::{Base, Tax, BaseDeferred, TaxDeferred}` (`vat_lines.rs:46-55`) ; `CHIFFRE_EXCLUES = 230`
  (`vat_form.rs:72`). ⚠️ **`lignes_codees_suisses` ne lit que les rôles `Base` et `Tax`** (`WHERE … l.vat_role IN (?, ?)`
  liés à `VatLineRole::Base` et `Tax`, `vat_form.rs` de kesh-db, `:79`) : elle ne rend **aucune** ligne
  différée, ce que le formulaire exige (il ne compte jamais un rôle différé). L'échéancier doit donc la compléter (AC-6),
  sans changer ce qu'elle rend au formulaire. `codes_des_lignes` rend une `HashMap<i64, CodeDuFormulaire>` (`:179`) et
  `CodeDuFormulaire.lu` porte `kind` et `form_box`.
- **Le réglage de l'année** : `ReglageAnnee { year, method, periodicity, consideration, … }`
  (`vat_settings.rs:326-339`), `VatMethod::{Effective, NetTaxRate, FlatRate}` (`vat_codes.rs:120-127`),
  `VatPeriodicity` (`vat_settings.rs:46-55`) ; les inscriptions (`Inscription`, `bornes_assujetties`,
  `vat_form.rs:300`) ; `vat_settings::load_for_company_on`.
- **La forme d'un avertissement servi** : `Notice { code, params, message }` et `notice()` / `cle_de_la_notice`
  (`services/depots_tva.rs:1513-1547`), patron des notices de la concordance (`notice_traduite`,
  `concordance_annuelle.rs:304`).
- **L'horloge** : `Lecture::aujourd_hui()` (`services/poignees.rs:62`), date du jour de Zurich, injectable en test
  (`KESH_TEST_INSTANT`, Epic 35) ; côté écran, `todayInZurich` (`frontend/src/lib/shared/utils/local-date.ts:37`)
  ne sert qu'à **choisir l'année à lire** quand l'adresse n'en porte pas (la route exige `year`, AC-9) ; la date du jour
  affichée et tout statut sont ceux que sert le serveur (`today`), pour qu'ils ne divergent jamais (C-4-6).
- **Le seuil de libération existe déjà** : `SEUIL_LIBERATION` (`crates/kesh-core/src/accounting/vat_settings.rs:272`,
  100 000, art. 10 al. 2 let. a, tenu par un test de 81-3). 87-4 le réemploie ; elle ne définit pas de second seuil.
- **L'échéance et le statut du paiement d'un décompte** (Epic 104, 104-3 AC-21 et AC-22, C-0-12 ; **livrés et repris
  dans la branche**, `crates/kesh-core/src/accounting/vat_payment.rs:712` et `:761`) : `vat_payment::echeance_du_paiement(kind, periode: &PeriodeCalendaire,
  periodicite: VatPeriodicity, montant: Decimal, depose_le: NaiveDate) -> Option<NaiveDate>` (annuel/concordance et montant
  nul → `None` ; montant positif → `echeance_de_remise` ; remboursement → `depose_le` + `JOURS_DE_REMISE`, l'intérêt
  rémunératoire courant dès le 61e jour suivant la réception du décompte, art. 88 al. 4) et `vat_payment::statut_du_paiement(
  rapproche: bool, montant: Decimal, echeance: Option<NaiveDate>, aujourd_hui: NaiveDate) -> StatutDuPaiement { status ∈
  open | paid | overdue | nothing_due, interest_from }` (104-3 AC-22 : `paid` prime ; sinon un `montant` nul → `nothing_due`,
  sans intérêt ; sinon `overdue` si `aujourd_hui > echeance`, `interest_from = echeance + 1 jour`).
  Ce sont **les** règles ; 87-4 les appelle (AC-2, AC-4, AC-5). Le sens d'un montant a son type :
  `vat_payment::Direction { Payment, Refund }` (`vat_payment.rs:440-453`, `as_str` : `payment`, `refund`).
- **La composition de ces règles pour une version existe aussi, côté kesh-api** (Epic 104, `crates/kesh-api/src/services/
  paiement_tva.rs`) :
  - `comparaison_de(v: &VatReturnRecord, remplacee: Option<&VatReturnRecord>) -> Result<Comparaison, AppError>`
    (`:101-113`) : le montant de comparaison par `vat_payment::montant_de_comparaison` (`vat_payment.rs:145-179`) —
    l'impôt de la version pour une initiale ou une concordance, **le delta avec la version remplacée pour un rectificatif**
    (`basis = delta`, le total de la période à part, `period_total`) ; un rectificatif sans version remplacée rend
    `409 VAT_RETURN_SUPERSEDED_MISSING` ;
  - `echeance_et_statut(v, comparaison: &Comparaison, aujourd_hui) -> Result<Option<(Option<NaiveDate>, StatutDuPaiement)>,
    AppError>` (`:176-209`) : `None` pour un brouillon ; sinon le montant utilisé (`amount_due` confirmé, sinon
    `comparaison.computed_amount_due`), `depose_le` (`jour_suisse(filed_at)`), la période et la périodicité **de
    l'enregistrement**, `rapproche = payment_entry_id.is_some()`, puis les deux fonctions de `vat_payment` ;
  - le détail `GET /vat-returns/{id}` les appelle (`services/depots_tva.rs:878-902`) pour servir `paymentDueDate`,
    `paymentStatus` et `interestFrom` (`:771-778`), avec deux tolérances écrites à la main : trois `null` pour un
    rectificatif dont la version remplacée manque (invariant rompu), sauf `paid` si le paiement est rapproché.
  ⚠️ **`ResumeDuDepot.computed_amount_due` n'est pas ce montant** : il vaut `montant_calcule(&instantane)`
  (`depots_tva.rs:640`, `:110`), le **total** de la période pour un rectificatif (contrat de `GET /vat-returns`,
  `docs/api-external.md` § « Les décomptes déposés »), alors que l'échéance et le statut du détail se jugent sur le
  **delta**. Juger le paiement d'une période sur `ResumeDuDepot` rendrait, pour un rectificatif à delta nul non
  confirmé, `open` ou `overdue` là où le détail rend `nothing_due` : deux statuts pour une version (C-0-12).
- **Le contrat des services de lecture** (`crates/kesh-api/src/services/mod.rs`, règles R1 à R8) : `(&ContexteAcces,
  &Lecture, demande)`, `acces.exiger(EXIGENCE)` en première instruction, une `Exigence` nommée par opération (patron
  `EXIGENCE_LIRE_DEPOT`, `depots_tva.rs:77`, `portee_mcp: None`), refus et contrôle positif sur une `Lecture` en lecture
  seule (R7), handler inscrit à `HANDLERS_MIGRES` de `crates/kesh-api/tests/services_motif.rs` (R8, `:2845`).
- **L'écran voisin** : *Mensuel → Décompte TVA* (`frontend/src/routes/(app)/vat/+page.svelte`, entrée de menu
  `routes/(app)/+layout.svelte:151`, `nav-vat-form`), `VatFormScreen.svelte` (état dans l'adresse, `vat-form-url.ts`,
  `buildVatFormSearch`), la vue d'ensemble des dépôts `lib/features/vat-returns/VatFilingYearOverview.svelte`
  (statut par repère **et** texte, lien vers la période), libellés `vatFormPeriodLabel`
  (`lib/features/vat-form/vat-form-labels.ts`), `vatReturnStatusLabel` (`lib/features/vat-returns/vat-returns-labels.ts`),
  dates `formatSwissDate` (`lib/shared/utils/swiss-date.ts:67`), montants `formatReportAmount`.
- **Le manuel** : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `\subsection{Décompte TVA}`
  (`sec:decompte-tva`, `:522`), `\subsubsection{La concordance annuelle}` (`sec:concordance-tva`, `:687`), puis les
  sections de l'Epic 104 : `sec:pieces-depot-tva` (`:711`), `sec:decompte-tva-comptabiliser` (`:733`) et
  `sec:decompte-tva-payer` (`:761`, l'échéance et le statut du paiement), et `\subsection{Codes TVA}` (`:779`).
- **L'API externe** : `docs/api-external.md`, tableau des droits (`:248-249`, lignes « Décompte de TVA » et
  « Décomptes de TVA déposés »), section « Les décomptes déposés » (`:3049`), et son paragraphe « Échéance et statut du paiement »
  (Epic 104), qui décrit `paymentDueDate`, `paymentStatus` et `interestFrom` du détail.

### Ce qui manque

Aucune vue ne réunit les échéances : la date de remise n'est calculée que pour la période de dépôt d'une correction
(84-5), l'échéance et le statut de paiement ne sont servis que par le détail d'une version (`GET /vat-returns/{id}`,
Epic 104), les acomptes et le seuil de libération n'existent pas.

## Acceptance Criteria

### Le calcul, pur — `crates/kesh-core/src/accounting/vat_calendar.rs` (neuf, tests dans `vat_calendar_tests.rs`)

**AC-1 — Un module pur, sans I/O ni horloge.** La date du jour est un argument. Le module réemploie
`echeance_de_remise`, `delais_de_correction`, `periodes_de_l_annee` (`vat_form.rs:280`), `est_provisoire`,
`SEUIL_LIBERATION` (`vat_settings.rs:272`) et, de l'Epic 104, `vat_payment::{echeance_du_paiement,
statut_du_paiement, Direction}` (C-0-12) sans les recopier, et n'écrit aucun nom de code du jeu suisse (les chiffres se nomment par
les constantes de `vat_form`, les genres par `VatCodeKind`). Constantes **propres à ce module**, nommées et documentées
(source à l'article) :

| Constante | Valeur | Source |
|---|---|---|
| `ACOMPTES_EFFECTIVE` | `[(1, 5, 30), (2, 8, 30), (3, 11, 30)]` (séquence, mois, jour) | art. 86a LTVA ; `droit-tva.md` § 3.2 |
| `ACOMPTES_TDFN` | `[(1, 8, 30)]` | idem |
| `PART_D_ACOMPTE_EFFECTIVE`, `PART_D_ACOMPTE_TDFN` | 1/4, 1/2 | idem |
| `MINIMUM_D_ACOMPTE_EFFECTIVE`, `MINIMUM_D_ACOMPTE_TDFN` | 500, 1 000 | idem (réemployés par 87-5a) |
| `MONTANT_SUPPOSE_DU` | 1 | montant **positif de convention** passé à `statut_du_paiement` pour la seule remise non faite (`filingInterestFrom`, AC-10), dont Kesh ne connaît pas le montant : seul son signe y compte (C-4-20) ; un acompte saisi passe son propre montant (AC-5), un acompte légal n'appelle pas `statut_du_paiement` |

**Ne sont pas définis ici** (un seul site chacun) : le seuil de libération (`SEUIL_LIBERATION`, existant), le délai
avant l'intérêt (« dès le lendemain de l'échéance » est dans `statut_du_paiement`, que `statut_d_acompte` appelle), et
la composition de l'échéance et du statut d'une **version** déposée (montant de comparaison, montant utilisé, jour du
dépôt), qui reste dans `paiement_tva` (kesh-api, AC-4, C-4-22). Le calcul de la remise et des délais de correction reste
celui de `vat_annual` ; le module n'ajoute aucun `Days::new(60)`. *(La branche « si l'Epic 104 n'est pas reprise, 87-4 pose
`vat_payment.rs` » est retirée à l'étape 0 : le module est livré, `vat_payment.rs:712` et `:761`.)*

**AC-2 — Les échéances de remise et de paiement.**
- **Remise** : `filingDue` = `echeance_de_remise(p, periodicite)` (art. 71 : fin + 60 jours ; dernier jour de février de
  l'année suivante en périodicité annuelle). Exemples testés (T-1, valeurs recomptées à la main) : T1 2027 → 30.05.2027 ;
  T3 2026 → 29.11.2026 (l'exemple du droit) ; janvier 2027 en mensuel → 01.04.2027 ; janvier 2028 → 31.03.2028 (année
  bissextile) ; S2 2027 → 29.02.2028 (31 jours de janvier, 29 de février) ; T2 2027 → 29.08.2027 ; année 2027 en annuel →
  29.02.2028 (dernier jour de février, non fin + 60) ; année 2026 en annuel → 28.02.2027.
- **Paiement d'un décompte déposé** : `paymentDueDate` est l'échéance que sert le détail de la **version courante** de la
  période (`currentReturnId`) pour son propre `paymentDueDate` — **la même fonction, sur les mêmes faits** (AC-4) :
  `paiement_tva::comparaison_de(v, remplacee)` puis `paiement_tva::echeance_et_statut(v, &comparaison, today)`, `v` étant
  l'enregistrement `VatReturnRecord` de la version et `remplacee` celui de la version qu'elle remplace (`supersedes_id`),
  tous deux lus dans `list_by_year_on` (AC-11 étape 5). Le montant qui fixe l'échéance est donc le montant **de
  comparaison** de l'Epic 104 : `amount_due` confirmé s'il est posé, sinon `Comparaison.computed_amount_due` — l'impôt de
  la version pour une initiale, **le delta avec la version remplacée pour un rectificatif** (`basis = delta`), et, une
  fois 87-5a livrée, le **reste à payer** de l'initiale d'une année `yearly` (acomptes payés déduits par
  `comparaison_de`, 87-5a AC-10 ; négatif : l'AFC rembourse le trop-versé). ⚠️ **Jamais `ResumeDuDepot.computed_amount_due`**,
  qui porte le total de la période pour un rectificatif (Contexte). 87-4 ne recalcule rien (C-4-21, C-4-22). Résultat,
  par `vat_payment::echeance_du_paiement` : montant positif → l'échéance de remise de la période (un rectificatif garde
  celle de sa période) ; **remboursement → `depose_le` + 60 jours** (l'intérêt rémunératoire court dès le 61e jour suivant
  la réception du décompte, art. 88 al. 4) ; montant nul → `None` (`paymentDueDate: null`, `payment.status =
  "nothing_due"`). L'échéance est servie une fois, au niveau de la période, et non répétée dans `payment`.
  87-4 n'écrit **aucune** fonction d'échéance de paiement (C-0-12).
- **Période sans version déposée** (rien à payer encore, signe inconnu) : `paymentDueDate` = `filingDue` (l'échéance
  légale d'un impôt dû, art. 86 al. 1) ; `payment` est `null`.
- Le décompte annuel de la concordance (`kind = annual`) n'est pas une période de la liste : ses délais sont
  `correctionDeadlines`, son échéance de paiement est fixée par l'AFC (Q-5-1 de 104-5, `None`).

**AC-3 — Le statut d'échéance d'une période.** `statut_d_echeance(depot: &StatutDeDepot, inscrite: bool, fin_de_periode,
echeance, aujourd_hui) -> StatutDEcheance`, énumération fermée de **sept** valeurs sérialisée en `snake_case` :

| Statut | Condition (dans cet ordre) |
|---|---|
| `not_registered` | `inscrite = false` : aucun jour de la période n'est couvert par une inscription, soit les bornes assujetties **absentes** (`from = null`, `PeriodeDeLaListe.from`, `services/formulaire_tva.rs:216`, `bornes_assujetties` à `None`) **quel que soit `unavailableReason`** : aucune échéance n'y court. ⚠️ Le motif ne suffit pas : `motif_d_indisponibilite` (`vat_form.rs:398-412`) juge la méthode, puis le mode, **avant** l'inscription, si bien qu'une période sans inscription d'une année TDFN ou en reçu porte `method_not_served` ou `consideration_not_served`, jamais `not_registered`. Une période **inscrite** indisponible pour la méthode ou le mode (TDFN, reçu, tant que 87-3a et l'Epic 86 ne servent pas leur formulaire) se lit normalement, car ses échéances courent (C-4-12) |
| `filed` | une version courante déposée (`filing.status = "filed"`) |
| `reopened` | la version courante est rouverte (un rectificatif est à déposer ; `draftId` dit s'il est commencé) |
| `overdue` | aucune version courante déposée et `aujourd_hui > echeance` (un brouillon n'y change rien : `draftId` reste servi) |
| `draft` | un brouillon existe, échéance non passée |
| `to_file` | période terminée (`fin_de_periode < aujourd_hui`), rien de commencé, échéance non passée |
| `upcoming` | période en cours ou à venir (`fin_de_periode >= aujourd_hui`, règle de `est_provisoire`, `vat_form.rs:319` : le champ servi `provisional` de la période, calculé sur sa fin assujettie) |

`StatutDeDepot` est l'entrée minimale de la fonction (`status`, `draft_id` ; le service la remplit depuis
`StatutDepot`, `depots_tva.rs:153`), et `inscrite` = `from.is_some()` de la période servie : `kesh-core` ne dépend pas de `kesh-api`. Le jour de l'échéance lui-même n'est
pas en retard (`>` strict ; mutation M-1).

**AC-4 — Le statut de paiement, quand Kesh le sait (C-0-12, C-4-22).** Le statut de paiement d'une période est
**celui du détail de sa version courante**, calculé par la même fonction : l'échéancier n'écrit aucune composition des
faits de paiement (pas de `FaitsDePaiement` ni de `paiement_de_la_periode` en kesh-core).
- **Extraction (kesh-api, `services/paiement_tva.rs`)** : le bloc du détail (`services/depots_tva.rs:878-902` — brouillon
  → rien ; rectificatif sans version remplacée → `paid` si le paiement est rapproché, rien sinon ; sinon `comparaison_de`
  puis `echeance_et_statut`) devient `pub fn paiement_de_la_version(v: &VatReturnRecord, remplacee:
  Option<&VatReturnRecord>, aujourd_hui: NaiveDate) -> Result<Option<PaiementDeLaVersion>, AppError>`, avec
  `PaiementDeLaVersion { comparaison: Option<Comparaison>, montant: Option<Decimal>, echeance: Option<NaiveDate>,
  statut: StatutPaiement, interest_from: Option<NaiveDate> }`. Le détail l'appelle (ses trois champs `paymentDueDate`,
  `paymentStatus`, `interestFrom` **inchangés**, tests existants verts sans modification, AC-21) ; l'échéancier aussi.
  Le montant utilisé (`amount_due` confirmé, sinon `comparaison.computed_amount_due`, C-3-16 de 104-3) s'écrit **une**
  fois, `pub fn montant_utilise(v, comparaison) -> Decimal`, que `echeance_et_statut` et `paiement_de_la_version`
  appellent (aucune seconde écriture de `amount_due.unwrap_or(…)`).
- `status` ∈ `open`, `paid`, `overdue`, `nothing_due` : ceux de `statut_du_paiement` (104-3 AC-22), tels quels ; 87-4
  n'ajoute **aucun** statut ni règle du montant nul ; `rapproche` = `payment_entry_id` posé (104-4 : `paid` prime,
  `interest_from = null`) ;
- `direction` ∈ `payment`, `refund`, `null` : **la seule valeur ajoutée**, par la fonction pure
  `vat_calendar::sens_du_montant(montant: Decimal) -> Option<vat_payment::Direction>` (positif → `Payment`, négatif →
  `Refund`, nul → `None` ; sérialisée par `Direction::as_str`, aucun second type de sens), appliquée au montant utilisé
  (`PaiementDeLaVersion.montant`) ; `null` aussi quand ce montant est inconnu (rectificatif sans version remplacée,
  rapproché) **et pour un rectificatif dont le montant n'est pas confirmé** (`amount_due` absent), comme le panneau
  Paiement (`sensDu`, `VatReturnPaymentPanel.svelte:91-95`) : les deux écrans disent alors les mêmes mots (« Payé »,
  phrase `-neutral` du retard ; L-e de l'étape 0, C-4-26) ; pour un remboursement en `overdue`, `interestFrom` est la date dès laquelle l'AFC doit l'intérêt
  rémunératoire (même champ, sens donné par `direction`, Q-4-2) ;
- `amountDue` = le montant **confirmé** (`null` tant qu'il ne l'est pas : l'écran le dit) ; `comparison` = le montant de
  comparaison de l'Epic 104, à la forme qu'a déjà la proposition (`ComparaisonRendue { basis, computedAmountDue,
  periodTotal }`, `paiement_tva.rs:337`, une seule conversion de `Comparaison` vers sa forme rendue, partagée avec
  la proposition, `proposition_du_paiement`, `paiement_tva.rs:486-490` ; `comparaison_lue` rend une `Comparaison`) : `basis` `return` ou `delta`, `computedAmountDue` signé (le delta pour un rectificatif ; le reste à
  payer de l'initiale `yearly` après 87-5a), `periodTotal` le total de la période d'un rectificatif ; `comparison: null`
  quand il n'y a rien à comparer (rectificatif sans version remplacée). Il n'y a **pas** de statut « montant non
  confirmé » : le retard se juge sur le montant utilisé, comme 104-3 ;
- `interestFrom` vient de `statut_du_paiement` (échéance + 1 jour, `overdue` seulement) ; **aucun montant d'intérêt** n'est
  calculé, ni taux, ni seuil de 100 CHF (l'AFC les applique).
- Pas de version courante, ou `paiement_de_la_version` rend `None` → `payment = null` (Kesh ne sait pas).
- **Correspondance des noms** (L-2 de la relecture, écrite à l'API, AC-18) : `paymentDueDate` de la période ↔
  `paymentDueDate` du détail ; `payment.status` ↔ `paymentStatus` ; `payment.interestFrom` ↔ `interestFrom` ;
  `payment.comparison` ↔ `comparison` de `GET …/payment/proposal`. Pour une même version et un même jour, les valeurs sont
  identiques (T-28).

**AC-5 — Les acomptes attendus.** `acomptes_attendus(reglage: &ReglageAnnee) -> Vec<AcompteAttendu { sequence,
due_date, share }>` : vide si la périodicité n'est pas `yearly` (art. 86a ne vise que le décompte annuel) ; trois
(30 mai, 30 août, 30 novembre de l'année, part 1/4) en `effective` et en `flat_rate` ; un (30 août, part 1/2) en
`net_tax_rate`. `statut_d_acompte(due_date, saisi: Option<(bool, Decimal)>, aujourd_hui) -> StatutDAcompte { status,
interest_from }` : `saisi = None` → `expected` (acompte légal, non saisi, jamais « en retard » : Kesh ne sait pas si l'AFC
l'a facturé) ; `saisi = Some((rapproche, montant))` (acompte saisi par 87-5a : `rapproche` = `payment_entry_id` posé,
`montant` = son `amount`) → `vat_payment::statut_du_paiement(rapproche, montant, Some(due_date), aujourd_hui)` (un acompte
saisi est toujours positif, `chk_vat_instalments_amount` de 87-5a AC-1 : jamais `nothing_due`) : `open`, `paid`
ou `overdue` avec `interest_from` (art. 87 al. 1bis) — **aucune seconde règle du retard**. 87-5a y branche les acomptes
saisis (Dépendances, D-5a).

**AC-6 — Le chiffre d'affaires du seuil, approché.** Trois fonctions pures, et l'approximation écrite dans leur
doc-comment, au manuel et à l'API :
- `chiffre_d_affaires_par_codes(lignes: &[LigneCodeeLue], codes: &HashMap<i64, CodeDuFormulaire>) -> Decimal` (le type de
  `codes_des_lignes`) : somme, crédit − débit, des lignes de rôle `Base` **et** `BaseDeferred` dont le code est de genre
  `Sale` (`codes[id].lu.kind`) et dont le chiffre posé (`lu.form_box`) n'est pas `CHIFFRE_EXCLUES` (230, prestations
  exclues) — hors TVA par construction (les lignes `Tax` ne comptent pas ; les genres `Outside` — subventions, dons — non
  plus), diminutions nettées (une base au débit diminue). Les deux rôles de base comptent ensemble : en reçu, la validation
  écrit la base en `BaseDeferred` (87-1a), le règlement d'un code imposable ne la déplace pas (il écrit une ligne `tax`
  avec `vat_base_amount`) et celui d'un code sans impôt la déplace de `BaseDeferred` vers `Base` (C-0-4) : la somme des
  deux la compte **une** fois, au moment convenu, comme le veut l'al. 2bis (T-14, T-14b) ;
- `a_des_ventes_codees(lignes, codes) -> bool` : au moins une ligne `Base` ou `BaseDeferred` de genre `Sale` dans
  l'intervalle (quel qu'en soit le chiffre) ;
- `chiffre_d_affaires_par_produits(mouvement_des_produits: Decimal) -> Decimal` : l'identité documentée — le mouvement net
  (crédit − débit) des comptes de type `Revenue` de l'année (approximation : y entrent les produits financiers et
  exceptionnels, et la TVA si les produits sont comptabilisés TVA comprise).

**Le choix de la base — une seule règle**, `choisir_le_chiffre(par_codes: Decimal, a_des_ventes_codees: bool,
mouvement_des_produits: Decimal) -> Option<Chiffre { amount, basis }>` : `basis = vat_codes` dès qu'une vente codée existe
dans l'année ; sinon `revenue_accounts` si le mouvement des produits n'est pas nul ; sinon `None`. (Une année dont les ventes
ne portent pas de code — avant l'Epic 81, ou d'une société qui ne les code pas — ne se lit pas comme un chiffre nul.)

**Lecture** : `lignes_codees_suisses` ne rend que `Base` et `Tax` (Contexte) ; 87-4 en **extrait** la requête dans
`lignes_codees_des_roles(executor, company_id, du, au, roles: [VatLineRole; 2])` (kesh-db, `vat_form.rs` ; la requête et
`LigneBrute::lue` communes), que `lignes_codees_suisses` appelle avec `[Base, Tax]` (ce qu'elle rend au formulaire est
**inchangé** : le formulaire ne lit jamais un rôle différé) et que l'échéancier appelle avec `[Base, BaseDeferred]`. La
requête extraite garde **toutes** les colonnes de `LigneCodeeLue`, dont `account_type: AccountType` (Epic 85, 85-8a1,
`vat_form.rs:438` de kesh-core, lu par `lignes_codees_suisses`).

**AC-7 — Les notices de l'échéancier, liste close.** `notices(f: &FaitsDeLEcheancier) -> Vec<NoticeEcheancier { code,
params }>` (message traduit par l'API), dans cet ordre, constante `NOTICE_CODES` ; `FaitsDeLEcheancier { year,
aujourd_hui, inscrit, reglage_present, chiffre: Option<Chiffre>, mouvement_des_produits, delais: &[DelaiDeCorrection],
periodes_infra_annuelles: bool }`, où `inscrit` = au moins un jour de l'année civile est couvert par une inscription
(`bornes_assujetties` de l'année civile) :

| Code | Quand | `params` |
|---|---|---|
| `VAT_CALENDAR_THRESHOLD_REACHED` | `inscrit = false` et `chiffre.amount >= SEUIL_LIBERATION` (Q-0-3 (i) ; art. 14 al. 3 : la libération prend fin, l'inscription s'annonce dans les 30 jours, art. 66) | `{ year, turnover, threshold, basis }` |
| `VAT_CALENDAR_BELOW_THRESHOLD` | `inscrit = true`, l'année est **terminée** (`31.12 < aujourd_hui`), `chiffre.amount < SEUIL_LIBERATION` **et** `mouvement_des_produits < SEUIL_LIBERATION` (Q-0-3 (ii) ; art. 14 al. 5 : une baisse s'annonce, faute de quoi la libération est réputée renoncée ; la seconde condition évite d'annoncer une baisse sur des ventes non codées, que le chiffre par les codes ne voit pas) | `{ year, turnover, threshold, basis }` |
| `VAT_CALENDAR_YEAR_NOT_SET` | `inscrit = true` et `reglage_present = false` (périodes inconnues) | `{ year }` |
| `VAT_CALENDAR_PERIODICITY_ASSUMED` | un délai de correction porte `periodicity_assumed` (84-5 ; **forcé** pour une année sans réglage quand la période de dépôt tombe dans cette année, AC-11 étape 3) | `{ year, fiscalYearName }` |
| `VAT_CALENDAR_DUE_DATE_UNCONFIRMED` | `periodes_infra_annuelles` (au moins une période listée inscrite et périodicité infra-annuelle, revue de code P3 ; C-0-8 : « 60 jours » calculé, l'usage d'une date arrondie restant à confirmer) ; l'écran affiche « — » pour les dates d'une période non inscrite | `{}` |

`basis` ∈ `vat_codes`, `revenue_accounts`. Le seuil se compare à `>=` (« atteint », art. 14 al. 3 ; mutation M-4). Jamais de
refus, jamais de blocage : signaler (principe 6). **Angles morts écrits** (manuel, API, doc-comment) : le seuil de
100 000 CHF est celui des entreprises ; celui des organisations sans but lucratif (autre lettre du même alinéa) n'est pas
relu dans `droit-tva.md` et n'est pas servi (comme en 81-3) ; la prévision à douze mois n'est pas calculée ; un code de
genre `Sale` au chiffre 280 (autres déductions) compte au chiffre approché ; les ventes au chiffre 221 (prestations à
l'étranger, dont la vente de services à un assujetti de l'UE avec mention d'autoliquidation de l'Epic 85, 85-6b1) y
comptent aussi, ce qui est voulu (l'al. 2bis compte le chiffre d'affaires réalisé en Suisse et à l'étranger).

### La route — `GET /api/v1/vat-calendar?year=`

**AC-8 — Lecture, tous rôles.** Route inscrite aux routes authentifiées de lecture
(`crates/kesh-api/src/lib.rs`, bloc des routes TVA de lecture `:1550-1575`, après `vat-returns/{id}/xml`, avec son
commentaire « Story 87-4 ») ; handler `crates/kesh-api/src/routes/vat_calendar.rs` (neuf) ; service
`crates/kesh-api/src/services/echeancier_tva.rs` (neuf). Tout rôle authentifié (Lecteur compris), clés d'API `read`
comprises, comme `GET /vat-returns` ; exigences `EXIGENCES_FORMULAIRE_TVA.affichage` et `EXIGENCE_LIRE_DEPOT`
(celles des deux lectures réemployées). **Lecture sans trace** (comme `GET /vat-periods/{year}` et
`GET /vat-returns?year=`) : aucune entrée d'audit, aucune inscription à `audit_route_registry.rs` (qui ne liste que
les écritures). Aucun outil MCP (C-4-10). **Contrat des services (R1 à R8)** : le service
`echeancier_tva::echeancier(acces, lecture, paires: &[(String, String)])` (les paramètres de requête bruts, passés tels
quels par le handler) n'a ni `AppState` ni type d'Axum, **commence par**
`acces.exiger(EXIGENCE_LIRE_ECHEANCIER)` (constante nommée à côté du service : `role_api: Role::Consultation`, `portee_mcp:
None`, patron `EXIGENCE_LIRE_DEPOT`) — avant la validation de l'année (`annee_unique(paires)`, qui finit par `annee_du_chemin`, **dans
le service** : R6, « la validation de la demande vit dans le service ») et avant toute lecture (R7 : refus avant la
validation et avant la lecture) ; le handler
`get_vat_calendar` est inscrit à `HANDLERS_MIGRES` de `crates/kesh-api/tests/services_motif.rs` ; le test de refus (canal
MCP, quelles que soient les portées, `Forbidden` avant toute lecture, société inexistante comprise) et le contrôle positif
(API, sur une `Lecture` en lecture seule) sont écrits (T-26).

**AC-9 — Paramètres.** `year` requis, une seule fois, borné par `annee_du_chemin` (AC « année unique » extraite,
Contexte) : absent → `400 VALIDATION_ERROR` « year : paramètre requis » ; répété → « year : le paramètre ne peut être
donné qu'une fois » ; hors bornes ou non numérique → le refus de `annee_du_chemin`. Aucun autre paramètre lu (un
paramètre inconnu est ignoré, comme sur `GET /vat-returns`).

**AC-10 — La réponse.** `200`, `camelCase`, montants en chaînes au centime (`normalize`), dates `AAAA-MM-JJ` :

```json
{
  "year": 2027,
  "today": "2028-03-02",
  "setting": { "method": "effective", "periodicity": "quarterly", "consideration": "agreed" },
  "registered": true,
  "periods": [
    { "number": 1, "calendarFrom": "2027-01-01", "calendarTill": "2027-03-31",
      "from": "2027-01-01", "till": "2027-03-31", "available": true, "unavailableReason": null,
      "filingDue": "2027-05-30", "paymentDueDate": "2027-05-30",
      "filing": { "status": "filed", "currentReturnId": 41, "draftId": null, "revision": 1, "filedAt": "…" },
      "deadlineStatus": "filed", "filingInterestFrom": null,
      "payment": { "status": "paid", "direction": "payment", "amountDue": "1234.55",
                   "comparison": { "basis": "return", "computedAmountDue": "1234.55", "periodTotal": null },
                   "interestFrom": null } }
  ],
  "correctionDeadlines": [ /* DelaiDeCorrection de 84-5, tel quel */ ],
  "instalments": null,  /* année trimestrielle sans acompte saisi (règle ci-dessous) */
  "turnover": { "amount": "84500.00", "basis": "vat_codes", "threshold": "100000.00" },
  "notices": [ { "code": "VAT_CALENDAR_DUE_DATE_UNCONFIRMED", "params": {}, "message": "…" } ]
}
```

- `registered` : `true` si au moins un jour de l'année civile est couvert par une inscription (l'`inscrit` de l'AC-7) ;
- `setting` : `null` pour une année sans réglage ; `periods` : `[]` alors (comme `depots_de_l_annee`), mais
  `correctionDeadlines`, `turnover` et `notices` restent servis ;
- `periods` : une entrée par période de `depots_de_l_annee` (même ordre, mêmes champs aplatis, `filing` tel quel),
  augmentée de `filingDue`, `paymentDueDate` (AC-2), `deadlineStatus` (AC-3), `filingInterestFrom`, `payment` (AC-4 ; `null`
  sans version courante ou quand `paiement_de_la_version` ne rend rien) ; `filingInterestFrom` : pour
  `deadlineStatus = overdue` (rien de déposé), `vat_payment::statut_du_paiement(false, MONTANT_SUPPOSE_DU, Some(filingDue),
  today).interest_from` (le lendemain de l'échéance, **servi** pour que l'écran ne calcule aucune date), sinon `null` ; une
  période **sans inscription** (`from: null`, quel que soit `unavailableReason`) garde ses dates mais `deadlineStatus:
  "not_registered"` ; une période **inscrite** indisponible pour un autre motif (`method_not_served`,
  `consideration_not_served`) garde son statut d'échéance ordinaire (AC-3, C-4-12) ;
- le **décompte annuel** est la période unique d'une année `yearly` (échéance fin février, AC-2) ; la concordance
  annuelle (`kind = annual`) n'est pas une échéance de remise : ses délais sont `correctionDeadlines` ;
- `instalments` : `null` si la périodicité n'est pas `yearly` **et** qu'aucun acompte n'est saisi pour l'année ; sinon, pour une
  année `yearly`, `source: "legal"` et les acomptes de l'AC-5 (`amount`, `instalmentId` à `null`), par exemple, en `effective` :
  `{ "source": "legal", "items": [ { "sequence": 1, "dueDate": "2027-05-30", "share": "0.25", "amount": null,
  "instalmentId": null, "status": "expected", "interestFrom": null }, … ] }`. **87-5a** passe `source` à
  `"recorded"` dès qu'un acompte est saisi pour l'année — **même hors `yearly`**, ou sans réglage (87-5a AC-15, Q-5a-4 : un
  acompte admis ne disparaît pas de l'échéancier ; alors les seuls acomptes saisis, aucun légal) (Dépendances, D-5a) ; le champ `source` et les champs `amount`, `instalmentId` existent dès 87-4 pour que le contrat
  ne change pas ;
- `turnover` : le chiffre d'affaires approché de l'AC-6 (`choisir_le_chiffre`) et sa base ; `null` si l'année n'a ni vente
  codée ni mouvement des produits ;
- `notices` : AC-7, message traduit dans la **langue de l'installation** (la locale globale d'`errors::t_args`,
  `errors.rs:94` ; C-4a-17 de 84-4a : il n'y a pas de langue par utilisateur côté serveur) par `depots_tva::notice()` (patron 84-4a, **réemployée telle
  quelle**) : sa clé est `cle_de_la_notice(code)`, soit `vat-return-notice-<code en minuscules à tirets>` (ici
  `vat-return-notice-vat-calendar-threshold-reached`, etc.) ; aucune seconde fabrique de clés.

**AC-11 — D'où viennent les faits (le service).** `echeancier_tva::echeancier(acces, lecture, paires)` (AC-8 : `paires` brutes, l'année est validée dans le service après l'exigence), **lecture seule**,
sans transaction d'écriture (`depots_de_l_annee` prend sa propre connexion de lecture ; les autres lectures partagent une
connexion de `lecture.pool().acquire()`) : première instruction `acces.exiger(EXIGENCE_LIRE_ECHEANCIER)` (AC-8), puis `year = annee_unique(paires)?` (AC-9 ; elle finit par `annee_du_chemin`) et
1. `depots_tva::depots_de_l_annee(acces, lecture, year, None)` — périodes, statuts de dépôt, versions (`returns`) ;
2. le réglage et les inscriptions par `vat_settings::load_for_company_on` (le réglage est `None` sans ligne
   `vat_years` ; **pas** de `409 year_not_set` : l'échéancier d'une année non réglée se lit) ;
3. `delais_de_l_annee_sur` (extraite de la concordance, Contexte) avec la périodicité de l'année, ou, sans réglage,
   `VatPeriodicity::Quarterly` supposée : **le service force `deadline_period.periodicity_assumed = true` sur les délais
   d'une année sans réglage dont la période de dépôt tombe dans cette année** (`deadline_period.year == year`). Motif, lu
   à `delai_de` (`vat_annual.rs:927-945`) : un jour de correction de l'année même prend la périodicité de l'année
   (`false`, alors qu'elle est ici supposée) ; un jour de l'année suivante prend la périodicité **réglée** de l'année
   suivante (`false`, à juste titre : elle n'est pas supposée) ou, sans réglage, la marque déjà (`true`) ; au-delà, déjà
   `true`. Forcer tous les délais signalerait comme supposée une périodicité réglée (C-4-4, C-4-15) ;
4. le chiffre d'affaires, **toujours les deux lectures** : `lignes_codees_des_roles(…, [Base, BaseDeferred])` sur 1.1–31.12
   + `codes_des_lignes` + `chiffre_d_affaires_par_codes` + `a_des_ventes_codees`, et `account_balances::revenue_movement(
   conn, company_id, du, au)` (AC-12) ; puis `choisir_le_chiffre` (AC-6) ;
5. le paiement de la **version courante** d'une période (`currentReturnId`) : les enregistrements `VatReturnRecord` de
   l'année, `vat_returns::list_by_year_on(conn, company_id, year)` (`vat_returns.rs:1260`, une lecture pour l'année,
   toutes versions et tous statuts), la version retrouvée par `id`, la version qu'elle remplace par `supersedes_id` dans
   la même liste ; puis `paiement_tva::paiement_de_la_version(v, remplacee, today)` (AC-4, C-4-22). `ResumeDuDepot`
   n'est **ni lu pour le paiement, ni modifié** (la réponse de `GET /vat-returns` reste la même, AC-21) ;
6. assemblage par les fonctions pures des AC-2 à AC-7.
`company_id` vient de `acces` à chaque lecture (multi-société, AC-15).

**AC-12 — Le mouvement des produits (kesh-db).** `crates/kesh-db/src/repositories/account_balances.rs`, à côté de
`balances_as_of` (`:109`) : `pub async fn revenue_movement(conn: &mut MySqlConnection, company_id: i64, from:
NaiveDate, to: NaiveDate) -> Result<Decimal, DbError>` — `SUM(credit) − SUM(debit)` des lignes des écritures de la
société datées de l'intervalle, sur les comptes de la société de type `Revenue` (`AccountType::Revenue.as_str()` lié,
jamais un littéral), montants en monnaie principale (colonnes `debit`/`credit` des lignes), `0` si aucune ligne.
Lecture ordinaire, non verrouillante. Test en base (T-20) : deux sociétés, un compte de produit, un compte d'actif,
une écriture hors intervalle → seule la bonne somme. **Étape 0** : chercher d'abord une lecture existante de la même
somme (rapports, `kesh-report/src/income_statement.rs` lit par exercice, `ReportPeriod.fiscal_year_id` ; ne convient
pas à l'année civile) ; si une fonction équivalente existe sur l'intervalle de dates, la réemployer et le dire au
Change Log.

### L'écran — *Mensuel → Échéancier TVA*

**AC-13 — La page.** `frontend/src/routes/(app)/vat/calendar/+page.svelte` (titre « Échéancier TVA — Kesh »,
`<svelte:head>` : l'inventaire `titres-d-onglet.test.ts` le contrôle) et `+page.ts` (`ssr = false`, patron de
`vat/+page.ts`) ; entrée de menu `{ i18nKey: 'nav-vat-calendar', fallback: 'Échéancier TVA', href: '/vat/calendar' }`
juste après `nav-vat-form` (`+layout.svelte:151`), tous rôles. Dossier `frontend/src/lib/features/vat-calendar/` :
`vat-calendar.types.ts`, `vat-calendar.api.ts` (`fetchVatCalendar(year)`), `vat-calendar-labels.ts`,
`VatCalendarScreen.svelte`, et leurs tests Vitest.

**AC-14 — Ce que l'écran montre.**
1. **L'année** dans l'adresse (`?year=`, entrée d'historique poussée au choix, patron `vat-form-url.ts`) ; sans
   `year`, l'année de `todayInZurich()` (elle ne sert qu'à choisir l'année à lire, comme 87-5b C-5b-8 : aucun statut ni aucune
   date n'en dérive) ; le sélecteur propose les années réglées (`GET /vat-settings`) et
   l'année courante. Le jour de référence affiché est `today` servi par la réponse (C-4-6), « au JJ.MM.AAAA ».
2. **Le réglage** de l'année en une ligne (méthode, périodicité, mode : libellés existants `vat-method-label.ts`
   et ceux des réglages) ou, sans réglage, l'avis `VAT_CALENDAR_YEAR_NOT_SET` avec, pour l'Administrateur, le lien
   vers *Paramètres → TVA* (patron de l'état vide de `VatFormScreen`).
3. **Le tableau des périodes** (`data-testid="vat-calendar-periods"`), une ligne par période
   (`data-testid="vat-calendar-period"`, `data-period`, `data-deadline-status`, `data-payment-status`) : libellé de
   la période (`vatFormPeriodLabel`), échéance de remise et de paiement (`formatSwissDate`), statut d'échéance (badge
   à repère visuel **et** texte, jamais la couleur seule — patron `VatFilingYearOverview`), statut de paiement et
   montant, ou « — » quand `payment` est `null`. Le **statut de paiement réemploie l'Epic 104, sans clé neuve** : libellé
   `vatReturnPaymentStatusLabel(status, direction === 'refund')` (`vat-returns-labels.ts:276-294`, « Reçu » pour un
   remboursement payé), ton `vatPaymentStatusTone` (`vat-return-status-tone.ts`) dans la pastille commune `StatusBadge`
   (aucune pastille faite à la main : l'inventaire `pastilles-inventory.test.ts` n'y gagne aucune ligne), type
   `VatPaymentStatus` (`vat-returns.types.ts:146`). Le montant est le montant utilisé (`amountDue`, sinon
   `comparison.computedAmountDue`) en « 1'234.55 à payer à l'AFC » / « à recevoir de l'AFC » (réemploi de
   `vatReturnPayablePhrase`) ; pour `comparison.basis = "delta"`, il est dit « différence avec la version remplacée » et le
   total de la période (`periodTotal`) en regard, comme le panneau Paiement du décompte (`sec:decompte-tva-payer`). Pour `deadlineStatus = overdue` (rien de déposé) : « Si un impôt est dû, l'intérêt moratoire court depuis le
   JJ.MM.AAAA (art. 87 LTVA) ; Kesh ne le calcule pas, l'AFC le facture. » (`filingInterestFrom` servi ; seule phrase
   d'intérêt neuve) ; pour `payment.status = overdue`, **les phrases du panneau Paiement de l'Epic 104, réemployées**
   (`VatReturnPaymentPanel.svelte:356-376`) : `vat-returns-payment-overdue-payment` (« L'échéance du { $date } est passée :
   un intérêt moratoire court depuis le { $from }… », `date` = `paymentDueDate`, `from` = `payment.interestFrom` servi)
   pour `direction = payment`, `vat-returns-payment-overdue-refund` (intérêt rémunératoire, Q-4-2) pour `refund`,
   `vat-returns-payment-overdue-neutral` sinon — aucune seconde phrase du retard de paiement (C-4-24). Montant non confirmé
   (`amountDue: null`) : « montant à confirmer » et le montant calculé en regard. Le libellé de la période mène à `/vat?year=…&period=…`
   (`buildVatFormSearch`) ; une version courante, à `/vat?returnId=…` (lien de 84-4b).
4. **Les corrections de l'exercice** (`data-testid="vat-calendar-corrections"`) : pour chaque délai, l'exercice (ou
   « fin d'exercice supposée au 31.12 »), la période de dépôt, son échéance (`filingDue`), la finalisation
   (`finalizedOn`) et le statut (`open`, `finalized`, `deadline_passed`) ; lien vers la concordance annuelle
   (`sec` existante de l'écran du décompte, adresse de 84-5).
5. **Les acomptes** (`data-testid="vat-calendar-instalments"`, affichés quand `instalments` n'est pas `null` : année `yearly`, ou
   acompte saisi, 87-5a) : séquence, échéance,
   part (« un quart de l'impôt attendu »), montant ou « facturé par l'AFC », statut ; avec `source = "legal"`, la
   phrase « Échéances légales : saisissez les acomptes facturés par l'AFC pour suivre leur paiement. » (le lien vers
   la saisie arrive avec 87-5b, Dépendances D-5b ; 87-4 n'affiche aucun lien mort).
6. **Le seuil** : le chiffre d'affaires approché et sa base (« d'après les ventes codées » / « d'après les comptes
   de produits »), et les notices servies (`notices[].message`, avis `border-warning` pour les deux notices de seuil,
   avis d'information pour les autres) ; une phrase fixe : « Chiffre approché, hors TVA, prestations exclues non
   comptées : il ne remplace pas votre propre calcul (art. 10 LTVA). »
7. **Règle d'interface** (décision du 2026-12-10) : l'écran est en **lecture seule** et n'ouvre **aucun formulaire ni
   dialogue** — ni panneau, ni fenêtre de création : seul le sélecteur d'année est un champ ; les saisies d'acomptes sont
   celles de 87-5b (panneau de la page, hors de cette fiche).
8. **Aucun calcul de date ni de statut côté client** : tout vient du serveur (mutation M-7). États de chargement,
   d'erreur (`errorMessageOf`) et de réponse tardive (jeton de requête, patron `VatFormScreen`).

### Transverses

**AC-15 — Multi-société.** Toute lecture porte `company_id` ; deux sociétés aux réglages et décomptes différents
rendent chacune les leurs (T-22) ; aucune donnée d'une autre société n'entre dans `turnover`.

**AC-16 — RBAC.** Lecteur, Comptable, Administrateur : `200` ; non authentifié : `401` ; clé `read` : `200`. Aucune
route d'écriture. L'écran n'offre aucun geste.

**AC-17 — i18n, quatre locales** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), un bloc
`# Story 87-4` : `nav-vat-calendar`, les libellés de l'écran (`vat-calendar-*` : titre, colonnes, sept statuts
d'échéance, le statut d'acompte `expected` (les statuts de paiement `open`, `paid`, `overdue`, `nothing_due` d'une période
**et** d'un acompte saisi sont les clés `vat-returns-payment-status-*` de l'Epic 104, réemployées, aucune clé
`vat-calendar-*` pour eux ; de même les trois phrases du retard de paiement `vat-returns-payment-overdue-*`), phrases
d'intérêt, phrase du seuil, phrase des échéances légales, bases du chiffre d'affaires), les cinq messages de notices
(`vat-return-notice-vat-calendar-*`, la fabrique de clés de 84-4a). Traductions
réelles dans les quatre langues (pas de copie française). `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts` (`:1738`, 5490 à la reprise de l'Epic 85) **recompté** depuis la source après l'ajout. Garde des notices :
chaque code de `NOTICE_CODES` a sa clé `cle_de_la_notice(code)` dans les quatre catalogues (test Rust, patron
`chaque_notice_a_sa_phrase_et_l_inconnue_une_phrase_neutre`, `concordance_annuelle.rs:1009`).

**AC-18 — `docs/api-external.md`.** Ligne « Échéancier de la TVA » au tableau des droits (`GET /vat-calendar?year=`,
lecture, *depuis la release de l'Epic 87*) et une section « L'échéancier de la TVA — `GET /api/v1/vat-calendar` » :
paramètres, forme de la réponse, statuts (énumérations fermées), règle des 60 jours et de fin février, approximation
du chiffre d'affaires (y compris les ventes au chiffre 221, prestations à l'étranger, autoliquidation de l'Epic 85
comprise), notices, ce que la route ne fait pas (aucun calcul d'intérêt, aucun refus), `payment` à `null` sans version
courante, `instalments.source` (`legal` ; `recorded` depuis 87-5a). Elle renvoie au paragraphe « Échéance et statut du
paiement » des décomptes déposés : le statut et l'échéance de paiement d'une période sont ceux du détail de sa version
courante, et elle écrit la **correspondance des noms** de l'AC-4 (`paymentDueDate`, `payment.status` ↔ `paymentStatus`,
`payment.interestFrom` ↔ `interestFrom`, `payment.comparison` ↔ `comparison` de la proposition).

**AC-19 — Manuel FR.** `rapports-comptables.tex`, **après `sec:decompte-tva-payer`** (`:761`, dernière sous-section du
décompte avant `\subsection{Codes TVA}`, `:779` ; l'Epic 104 a inséré `sec:pieces-depot-tva`,
`sec:decompte-tva-comptabiliser` et `sec:decompte-tva-payer` après `sec:concordance-tva`) : `\subsubsection{L'échéancier}`
(`\label{sec:echeancier-tva}`) — ce que l'écran montre, la règle des 60 jours (art. 71 et 86 LTVA) et de fin février,
l'usage d'une date arrondie à confirmer, les statuts, l'intérêt moratoire **signalé** (art. 87), les corrections de
l'exercice (art. 72 : renvoi à `sec:concordance-tva`), les acomptes légaux (art. 86a), le seuil de libération
(art. 10, 14 ; chiffre approché, jamais un refus). Le statut de paiement renvoie à `sec:decompte-tva-payer` (même
statut que le panneau Paiement). Renvoi depuis `sec:decompte-tva`. Une figure (capture de
l'AC-20 retenue) dans `docs/manual/fr/screenshots/`. **`.tex` seulement, aucun PDF.** Manuel d'administration non
touché.

**AC-20 — Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`, jointes au Dev Agent
Record et au prompt de revue) : (a) année trimestrielle, une période déposée, une en retard, une à venir ;
(b) année annuelle avec ses trois acomptes légaux ; (c) année non réglée avec l'avis du seuil atteint ; (d) une
période en retard de paiement avec la phrase de l'intérêt ; (e) un rectificatif dont le delta est nul : « Rien à payer »
(le statut du détail).

**AC-21 — Aucune migration, aucun changement de contrat existant.** Route neuve seulement ; l'extraction de
`annee_unique` et de `delais_de_l_annee_sur` ne change aucun message ni aucune réponse des routes existantes (leurs
tests restent verts sans modification).

## Tasks / Subtasks

- [x] **T0 — Étape 0 (recontrôle, cité au Change Log, lignes relues)** : (a) les lignes citées au Contexte
  (`vat_annual.rs:865`, `:982`, `depots_tva.rs:575-667`, `:878-902`, `concordance_annuelle.rs:279`, `:417`,
  `vat_returns.rs:237`, `:486`, `vat_settings.rs:272`, `paiement_tva.rs:101-113`, `:176-209`, `:337`) ; (b)
  `lignes_codees_suisses` lit **`Base` et `Tax` seulement** : relire la requête, extraire `lignes_codees_des_roles` (AC-6) ;
  le formulaire ne doit rien lire de différé ; (c) l'Epic 104 est repris (`vat_payment.rs`, `paiement_tva.rs`,
  `payment_entry_id`) : relire les signatures réelles de `comparaison_de`, `echeance_et_statut`, `Direction`,
  `ComparaisonRendue` avant d'extraire `paiement_de_la_version` (AC-4) ; si 87-5a a déjà étendu `comparaison_de` (acomptes),
  `paiement_de_la_version` suit sa signature ; (d) une lecture du mouvement des produits sur un intervalle existe-t-elle
  (AC-12) ; (e) les règles R1 à R8 de `services/mod.rs` et `HANDLERS_MIGRES` de `services_motif.rs` (AC-8).
  (AC-2, AC-4, AC-6, AC-8, AC-11, AC-12)
- [x] **T1 — Tests d'abord** (section « Tests prescrits ») : écrits, constatés rouges (ou ne compilant pas) sans le
  code. (tous)
- [x] **T2 — kesh-core** : module `vat_calendar.rs` et `vat_calendar_tests.rs`, déclarés dans `accounting/mod.rs` ;
  constantes, fonctions des AC-1 à AC-7. (AC-1–AC-7)
- [x] **T3 — kesh-db** : `account_balances::revenue_movement` et son test en base ; `vat_form::lignes_codees_des_roles`
  (extraction, `lignes_codees_suisses` inchangée) et son test. (AC-6, AC-12)
- [x] **T4 — kesh-api** : `annee_unique` extraite (trois sites) ; `delais_de_l_annee_sur` extraite (concordance
  inchangée) ; `paiement_tva::{paiement_de_la_version, montant_utilise}` extraites et appelées par le détail (réponse
  inchangée) et par l'échéancier, la conversion de `Comparaison` vers `ComparaisonRendue` partagée avec `proposition_du_paiement` ; service `echeancier_tva.rs` (`EXIGENCE_LIRE_ECHEANCIER`, R1 à R8), route `vat_calendar.rs`, déclarations dans
  `routes/mod.rs` et `services/mod.rs`, route dans `lib.rs`, handler inscrit à `HANDLERS_MIGRES` ; traduction des notices
  par `depots_tva::notice()`. (AC-8–AC-11, AC-15, AC-16, AC-21)
- [x] **T5 — Frontend** : page, menu, dossier `vat-calendar`, Vitest. (AC-13, AC-14)
- [x] **T6 — i18n** : quatre locales, `sitesTotal` recompté. (AC-17)
- [x] **T7 — Docs** : `docs/api-external.md`, manuel FR (`.tex`), figure. (AC-18, AC-19)
- [x] **T8 — Captures** (AC-20).
- [x] **T9 — Mutations** (section « Mutations prescrites ») : chacune jouée, rougeur relevée au Change Log, code
  rétabli. (AC-2–AC-7, AC-14)
- [x] **T10 — Gates** au dernier commit de code (`CLAUDE.md` § *Test Locally First* ; la story touche un dépôt
  `kesh-db` : gate complet même en cours de boucle) : `cargo fmt`, `clippy -D warnings`, nextest, Vitest,
  `npm run check`, `lint-i18n-ownership`, `build`, E2E partiel (`vat-calendar.spec.ts` et les specs TVA voisines) ;
  `gate-ci` et E2E complet à la fin de l'epic.

## Dev Notes

### Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**Unitaires, `crates/kesh-core/src/accounting/vat_calendar_tests.rs`**

- **T-1** échéances (AC-2) : les huit exemples de remise de l'AC-2, valeurs écrites en dur (recomptées à la main au test,
  non recalculées par la fonction testée) ; `paymentDueDate` d'une période sans version = `filingDue` pour toutes les périodes des
  quatre périodicités de 2027 et 2028. `sens_du_montant` : positif → `Payment`, négatif → `Refund`, zéro → `None`.
- **T-2** statut d'échéance (AC-3), table : chacune des sept valeurs, et les bornes — le jour de l'échéance (pas en
  retard), le lendemain (en retard) ; un brouillon après l'échéance → `overdue` avec `draftId` servi ; une période
  rouverte après l'échéance → `reopened` (le rectificatif n'a pas d'échéance propre, Q-4-3) ; la fin de période
  égale au jour → `upcoming` ; `not_registered` pour `from = null` quel que soit le motif (AC-3) — une période `consideration_not_served`
  et une période `method_not_served` **inscrites** gardent `upcoming`, `to_file` ou `overdue` selon leurs dates ; une
  période **sans inscription** d'une année `net_tax_rate` (motif servi `method_not_served`, `from = null`) →
  `not_registered` (mutation M-12).
- **T-3** `paiement_de_la_version` (AC-4 ; test de kesh-api sur des enregistrements construits, sans base, à côté des tests
  de `paiement_tva`) : brouillon → `None` ; montant confirmé et montant calculé seul (`amountDue: null`, statut sur le
  calculé) ; nul → `nothing_due` ; payé avant et après l'échéance (`paid`, `interestFrom` nul) ; ouvert ; en retard
  (`interest_from = échéance + 1`) ; **remboursement déposé le 15.10.2026, au 16.12.2026 → `overdue`, `direction: refund`,
  `interestFrom` = 15.12.2026** (61e jour après le dépôt) ; au 14.12.2026 → `open` ; **rectificatif dont le delta est nul et
  le total de la période positif, non confirmé, échéance passée → `nothing_due`, `comparison.basis = delta`,
  `computedAmountDue` = 0, `periodTotal` servi** (mutation M-17) ; rectificatif sans version remplacée → `paid` si
  rapproché (`comparison: null`, `direction: null`), `None` sinon ; pour chaque cas, les trois champs du détail
  (`paymentDueDate`, `paymentStatus`, `interestFrom`) égalent ceux de `paiement_de_la_version` (les tests existants du
  détail restent verts sans modification).
- **T-4** acomptes (AC-5) : `effective` et `flat_rate` → trois dates et part 1/4 ; `net_tax_rate` → 30 août et 1/2 ;
  `quarterly`, `monthly`, `half_yearly` → vide ; `statut_d_acompte` : `expected` jamais en retard, même le 1er décembre ;
  `Some((false, 1500))` après l'échéance → `overdue` et `interest_from` = échéance + 1 ; le jour de l'échéance → `open` ;
  `Some((true, 1500))` → `paid`.
- **T-5** notices (AC-7) : ordre de `NOTICE_CODES` ; non inscrit à exactement 100 000.00 → atteint ; 99 999.99 → aucune ;
  inscrit, année terminée, chiffre par les codes 99 999.99 **et** produits 99 999.99 → `BELOW_THRESHOLD` ; inscrit, année
  terminée, chiffre par les codes 0 sur des ventes non codées et produits 250 000 → **aucune** (la garde des produits) ;
  inscrit, année en cours → aucune ; inscrit sans réglage → `YEAR_NOT_SET` ; `DUE_DATE_UNCONFIRMED` absente pour une année
  `yearly` seule.
- **T-6** `delais` : pour une année et des exercices donnés, l'échéancier rend exactement `delais_de_correction(…)`
  (aucune seconde écriture du calcul).
- **T-13** chiffre d'affaires par codes (AC-6 ; les `LigneCodeeLue` des fixtures de T-13, T-14 et T-14b remplissent
  `account_type`, `Revenue` pour une vente, champ de l'Epic 85) : une vente imposable (crédit 1 000), une diminution (débit 100), une
  vente exclue au chiffre 230 (crédit 500, ignorée), une ligne `Tax` (ignorée), un achat (ignoré) → 900.
- **T-14** reçu, code sans impôt : validation `BaseDeferred` crédit 1 000 ; reclassement `BaseDeferred` débit 400 et `Base`
  crédit 400 → 1 000 (compté une fois).
- **T-14b** reçu, code imposable : validation `BaseDeferred` crédit 1 000, règlement partiel (une ligne `tax` avec
  `vat_base_amount`, aucune ligne de base) → 1 000 ; `a_des_ventes_codees` vrai pour une seule ligne `BaseDeferred`.
- **T-15** `choisir_le_chiffre` (AC-6) : ventes codées → `vat_codes` même si le chiffre est nul ; aucune vente codée et
  mouvement des produits non nul → `revenue_accounts` ; ni l'un ni l'autre → `None`.

**Base de données, `crates/kesh-db/tests/account_balances_repository.rs`** (fichier existant ou neuf, patron des
tests `#[sqlx::test(migrations = "./test-schema")]`)

- **T-20** `revenue_movement` (AC-12) : deux sociétés, produit et actif, écriture hors intervalle, débit sur un produit
  (diminue) → la somme exacte ; société sans ligne → `0`.
- **T-20b** `lignes_codees_des_roles` (AC-6) : une écriture portant des lignes `base`, `tax`, `base_deferred`,
  `tax_deferred` : `[Base, BaseDeferred]` rend les deux bases, `lignes_codees_suisses` rend **exactement** ce qu'elle rendait
  (`base` et `tax`, aucun rôle différé) ; une autre société et un code d'une autre juridiction n'y sont pas.

**API, `crates/kesh-api/tests/vat_calendar_e2e.rs`** (neuf ; horloge fixée par `KESH_TEST_INSTANT`, patron des tests
de l'Epic 35)

- **T-21** forme (AC-10) : année trimestrielle réglée, inscription, un décompte déposé en T1 (montage par les routes de
  84-3a), un brouillon en T2, aujourd'hui le 2027-09-01 → T1 `filed`, T2 `overdue` (échéance 29.08 passée, `filingInterestFrom` = 30.08.2027) avec
  `draftId`, T3 `upcoming`, T4 `upcoming` ; `filingDue` et `paymentDueDate` égaux ; `instalments: null` ;
  `DUE_DATE_UNCONFIRMED` présente.
- **T-22** multi-société (AC-15) : la même année dans deux sociétés, réglages différents (trimestriel / annuel) → chacune
  les siens, et le `turnover` de chacune ne compte que ses lignes.
- **T-23** année non réglée : `setting: null`, `periods: []`, `correctionDeadlines` servis (fin supposée au 31.12),
  société non inscrite au chiffre de produits ≥ 100 000 → `VAT_CALENDAR_THRESHOLD_REACHED`, `basis:
  "revenue_accounts"` ; l'année suivante non réglée non plus : chaque délai porte `periodicity_assumed: true` (et la notice
  `VAT_CALENDAR_PERIODICITY_ASSUMED`). **T-23b** : année non réglée, exercice clos au 30.06 (jour de correction le 27.12 de
  la même année) → `periodicity_assumed: true` (forcé) ; exercice au 31.12 et année suivante réglée en mensuel → le délai
  garde `periodicity_assumed: false` et la période de dépôt mensuelle de l'année suivante (rien n'est forcé ; mutation
  M-13).
- **T-24** année annuelle `net_tax_rate` → une période, échéance le dernier jour de février suivant, un acompte légal
  au 30 août, `source: "legal"`.
- **T-25** paramètres (AC-9) : sans `year`, `year` répété, `year=abc`, `year=99999` → `400` et leurs messages
  (identiques à `GET /vat-returns`, assertion sur le même texte).
- **T-26** RBAC (AC-16) : Lecteur `200`, sans session `401`, clé `read` `200` ; **R7** (AC-8) : canal MCP, aucune portée
  puis toutes les portées, `Forbidden` **avant** la validation de `year` (absent ou non numérique : sans l'exigence, `400`
  le trahirait) et **avant** toute lecture (société inexistante : sans l'exigence, `409` ou `200` le trahirait) ; contrôle positif sur une `Lecture` en lecture seule (patron `formulaire_tva_services_publics_motif`,
  `services_motif.rs`).
- **T-27** non-régression des extractions (AC-21) : `GET /vat-returns` et `GET /vat-returns/annual-reconciliation`
  rendent les mêmes refus de `year` qu'avant (tests existants verts, cités au Change Log) et la concordance les mêmes
  délais.
- **T-28** (paiement servi, Epic 104 repris) : un décompte déposé, montant confirmé, non payé, échéance passée →
  `payment.status = "overdue"`, `interestFrom` = échéance + 1 ; payé (paiement rapproché par la route de 104-4) → `paid` ;
  un remboursement déposé → `paymentDueDate` = jour de dépôt + 60 ; montant non confirmé → `amountDue: null`, statut sur le
  montant calculé ; **montant utilisé nul** (confirmé à zéro, ou calculé nul sans confirmation) → `paymentDueDate: null`,
  `payment.status = "nothing_due"`, `interestFrom: null`, même échéance de remise passée (mutation M-14) ; **un rectificatif
  déposé (réouverture puis dépôt par les routes de 84-4a) sans changement de chiffre, échéance passée** → `nothing_due`,
  comme `GET /vat-returns/{id}` du même rectificatif au même jour (assertion sur les deux réponses : `paymentStatus`,
  `paymentDueDate`, `interestFrom` égaux à `payment.status`, `paymentDueDate`, `payment.interestFrom` ; mutation M-17).
  Ajouté à T-28 **par 87-5a** quand elle le met à jour (87-5a AC-15) : une initiale `yearly` dont les acomptes payés
  couvrent l'impôt → reste nul → `nothing_due`, et dont ils excèdent l'impôt → reste négatif → `direction: refund`.
- **T-29** notices traduites : le `message` de chaque notice est la phrase de la locale **de l'installation** (une
  installation montée en `de-CH` ; patron de `crates/kesh-api/tests/i18n_e2e.rs` (32-1d) : le message égale le rendu
  `de-CH` de la clé et diffère du `fr-CH`) ; garde Rust : chaque code a sa clé `vat-return-notice-vat-calendar-*` dans les quatre catalogues.

**Vitest, `frontend/src/lib/features/vat-calendar/`**

- **T-30** `VatCalendarScreen.test.ts` : rendu des sept statuts d'échéance (texte et `data-deadline-status`), de
  `payment: null` (« — »), des quatre statuts de paiement, de la phrase d'intérêt avec la date **servie** (fixtures dont
  `interestFrom` et `filingInterestFrom` ne sont pas `paymentDueDate + 1` → l'écran affiche la valeur servie : mutation M-7 ;
  remboursement : phrase de l'intérêt rémunératoire), des acomptes légaux et de leur phrase, des acomptes saisis (fixture
  `source: "recorded"` d'une année `quarterly` : la section s'affiche, montants, aucune phrase des échéances légales ;
  AC-14 (5)), des notices ; liens de période et de version ; état sans réglage avec et sans le lien Administrateur ;
  **année par défaut** (AC-14 (1), C-4-6) : page sans `?year=`, horloge du test fixée au 2027-12-31 23:30 UTC (déjà le
  1er janvier 2028 à Zurich) → l'appel porte `year=2028` ; la réponse servie porte `today: "2028-03-02"` → l'écran affiche
  « au 02.03.2028 », non la date du poste (mutation M-16). Ce cas **impose `TZ=UTC`** (un fuseau où le 2027-12-31 à
  23:30 UTC est encore en 2027 : sous `Europe/Zurich`, l'année locale et celle de Zurich coïncident et la moitié « année » de M-16
  survit, quoi qu'on fasse) ; le moyen (fichier de test à part joué en processus séparés, ou affectation de `process.env.TZ` avant
  tout usage de `Date` — un worker à fils ne la prend pas en compte ; le pool par défaut de Vitest 4, `forks`, que
  `frontend/vite.config.ts` ne change pas, la prend en compte) se choisit et s'écrit au Change Log à l'étape 0, et le test
  vérifie sa propre condition pour ne pas passer à vide : sous l'horloge fixée, `new Date().getFullYear() === 2027` (condition
  exacte pour que la moitié « année » rougisse ; `getTimezoneOffset() === 0` en est une forme suffisante).
- **T-31** `vat-calendar.api.test.ts` : URL `/api/v1/vat-calendar?year=2027`, réponse typée.
- **T-32** `vat-calendar-labels.test.ts` : chaque valeur des énumérations a un libellé ; une valeur inconnue est rendue
  brute (patron `vatReturnStatusLabel`) ; les statuts de paiement ne sont **pas** dans `vat-calendar-labels.ts` (l'écran appelle
  `vatReturnPaymentStatusLabel` et `vatPaymentStatusTone` de l'Epic 104 : un test de l'écran le vérifie par le texte
  « Reçu » d'un remboursement payé).

**E2E, `frontend/tests/e2e/vat-calendar.spec.ts`** (neuf ; montage par l'API, patron `vat-returns.spec.ts`)

- **T-40** l'entrée de menu mène à la page ; année trimestrielle avec un décompte déposé : la ligne T1 dit « Déposé » ;
  le lien de la période ouvre le décompte ; changement d'année par le sélecteur (adresse mise à jour) ; année annuelle :
  trois acomptes légaux affichés.

### Mutations prescrites (chacune jouée, rougeur relevée au Change Log, code rétabli)

- **M-1** `aujourd_hui > echeance` → `>=` dans `statut_d_echeance` → T-2.
- **M-2** `paymentDueDate` d'une période sans version recalculée par `p.au + Days::new(60)` au lieu de `filingDue`
  (`echeance_de_remise`) → T-1 (périodicité annuelle) et T-24.
- **M-9** `paiement_de_la_version` juge un remboursement sur `filingDue` au lieu de `echeance_du_paiement` (dépôt + 60) → T-3.
- **M-10** `lignes_codees_suisses` rend aussi les rôles différés (le formulaire les compterait) → T-20b.
- **M-11** `choisir_le_chiffre` ignore `a_des_ventes_codees` (chiffre nul sur des ventes non codées) → T-15, T-5.
- **M-3** `ACOMPTES_TDFN` remplacée par `ACOMPTES_EFFECTIVE` → T-4, T-24.
- **M-4** seuil `>=` → `>` → T-5 (100 000.00 exact).
- **M-5** filtre du chiffre 230 retiré → T-13.
- **M-6** rôle `BaseDeferred` retiré de la somme → T-14.
- **M-7** l'écran calcule `interestFrom` ou `filingInterestFrom` (date d'échéance + 1) au lieu de lire la valeur servie → T-30.
- **M-8** `company_id` retiré de la requête de `revenue_movement` → T-20, T-22.
- **M-12** `not_registered` jugé sur `unavailableReason = "not_registered"` au lieu de `from = null` → T-2.
- **M-14** le montant utilisé n'est pas passé à `statut_du_paiement` (ou `nothing_due` retiré) : un décompte à payer nul reste
  `open` puis `overdue` → T-28, T-3.
- **M-13** le service force `periodicity_assumed` sur **tous** les délais d'une année sans réglage → T-23b.
- **M-15** `MONTANT_SUPPOSE_DU` mis à 0 : `statut_du_paiement` rend `nothing_due` et `filingInterestFrom` tombe à `null` → T-21.
- **M-17** l'échéancier juge le paiement d'une période sur `ResumeDuDepot.computed_amount_due` (total de la période d'un
  rectificatif) au lieu de `paiement_de_la_version` (delta) → T-3, T-28.
- **M-16** l'écran tire l'année par défaut de `new Date().getFullYear()` (horloge du poste, non Zurich) ou affiche sa propre
  date du jour au lieu de `today` servi → T-30. Deux moitiés : la moitié « date du jour »
  (`today` servi non affiché) rougit sous tout fuseau ; la moitié « année » (`getFullYear()`) ne rougit que sous `TZ=UTC`, que T-30
  impose (sous `Europe/Zurich` elle survit par construction : l'exiger rouge serait inatteignable) ; le moyen retenu s'écrit au
  Change Log.

### Inventaire

L'AC ne ferme pas de classe de défauts d'écriture : la story **n'écrit rien** (aucun `INSERT`, `UPDATE`, `DELETE`).
L'inventaire utile est celui des **calculs de délai** : après la story, `grep -rn "Days::new(JOURS_DE_REMISE)\|+ 60\|Days::new(60)" crates/`
ne doit rendre que `echeance_de_remise` (`vat_annual.rs:870`) et la branche « remboursement » de
`vat_payment::echeance_du_paiement` (`vat_payment.rs:725`, `depose_le` + `JOURS_DE_REMISE`, 104-3 AC-21 : le seul second
site, écrit) ; tout autre
site est soit l'appel d'une de ces fonctions, soit nommé au Change Log avec sa raison (relevé à l'étape 0, recompté à la fin).
De même pour le **statut de paiement d'une version** : après la story, `grep -rn "echeance_et_statut(\|comparaison_de(" crates/`
ne rend, hors tests, que `paiement_de_la_version`, `comparaison_lue` (proposition du PDF) et le `PUT …/payment`
(`routes/vat_returns.rs`) — le détail et l'échéancier passent par `paiement_de_la_version`.

### Fichiers

- Neufs : `crates/kesh-core/src/accounting/{vat_calendar.rs, vat_calendar_tests.rs}`,
  `crates/kesh-api/src/routes/vat_calendar.rs`, `crates/kesh-api/src/services/echeancier_tva.rs`,
  `crates/kesh-api/tests/vat_calendar_e2e.rs`, `frontend/src/routes/(app)/vat/calendar/{+page.svelte, +page.ts}`,
  `frontend/src/lib/features/vat-calendar/*`, `frontend/tests/e2e/vat-calendar.spec.ts`, une figure sous
  `docs/manual/fr/screenshots/`.
- Modifiés : `crates/kesh-core/src/accounting/mod.rs`, `crates/kesh-db/src/repositories/account_balances.rs` (+ son
  test), `crates/kesh-db/src/repositories/vat_form.rs` (+ son test), `crates/kesh-api/tests/services_motif.rs`, `crates/kesh-api/src/{lib.rs, routes/mod.rs, services/mod.rs, routes/vat_returns.rs, services/concordance_annuelle.rs, services/paiement_tva.rs, services/depots_tva.rs}`,
  `crates/kesh-i18n/locales/*/messages.ftl`, `frontend/src/routes/(app)/+layout.svelte`,
  `frontend/src/lib/shared/i18n-keys.test.ts`, `docs/api-external.md`,
  `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`.
- Aucun fichier de migration, aucun PDF, pas de `CHANGELOG.md`.

### Dérogation à la règle de splitting

La story touche six modules (kesh-core, kesh-db, kesh-api, frontend, catalogues i18n, documentation) — au-delà de la
borne de cinq de la règle de splitting préventif. **Dérogation** : serveur et écran ont été réunis au kickoff (ligne
du fichier d'epic) ; kesh-db ne porte qu'**une** lecture de dix lignes (AC-12) ; i18n et documentation sont les
accompagnements obligatoires de tout contrôle visible ; le calcul est pur et réemploie trois fonctions existantes.
Découpage possible si la validation le juge nécessaire (proposé, **non appliqué**) : 87-4a (calcul pur, lecture,
route, API externe) puis 87-4b (écran, manuel, captures, E2E). Risque accepté : une revue de code sur deux couches.

### Project Structure Notes

- Le module pur suit le nommage `vat_*.rs` de `kesh-core/src/accounting` et le patron « tests à côté »
  (`vat_annual_tests.rs`).
- Le service suit les noms français de `services/` (`concordance_annuelle.rs`, `depots_tva.rs`).
- La page s'ajoute sous `routes/(app)/vat/` ; un `+page.svelte` neuf impose son `<title>` (inventaire 71-2a).

### References

- Conception : `conception-finale.md` § 0 (principes 5, 6), § 2.2, **§ 3.3**, § 6.3 ; `droit-tva.md` § 3.2, § 5,
  **§ 6**, § 7.1, § 7.3, § 11.6.
- Fichier d'epic : principes 6 et 8, noms partagés (route), ligne 87-4, interfaces (Epic 84 : « dates limites de la
  concordance annuelle (84-5), réemployées par l'échéancier »).
- Registre : C-0-1, C-0-8, Q-0-3, Q-0-5.
- Code : lignes citées au Contexte.
- `CLAUDE.md` : § Test Locally First (exception `kesh-db`), § Recette visuelle, § Le prompt d'une passe doit nommer le
  manuel, § Inventorier les sites non résolus, § Règle de splitting préventif.

## Dépendances (ce que la fiche attend, à recontrôler par la validation et à l'étape 0)

- **D-84 — Epic 84 (fait foi, sur la branche)** : `echeance_de_remise`, `delais_de_correction`, `DelaiDeCorrection`
  (84-5) ; `depots_de_l_annee`, `StatutDepot`, `statut_de_la_periode`, `ResumeDuDepot.amount_due` (84-3a) ; lien
  `/vat?returnId=` (84-4b). Rien à attendre de plus.
- **D-83 — Epic 83** : `lignes_codees_suisses`, `codes_des_lignes`, `periodes_de_l_annee`, `est_provisoire`,
  `vat-form-url.ts` (83-1a, 83-1b, 83-2b) — sur la branche.
- **D-4b — Epic 104 (livré, repris dans la branche le 2026-12-17, `8fc4dc290` ; C-0-12)** : (a)
  `vat_returns.payment_entry_id` (104-1, migration `20261215000001_vat_return_payment.sql`) et son champ dans
  `VatReturnRecord` (`entities/vat_return.rs:81`) ; (b) `amount_due` confirmé par `PUT …/payment` (104-3) ; (c) **une seule
  règle de l'échéance et du statut du paiement** : `vat_payment::echeance_du_paiement` et `statut_du_paiement` (104-3
  AC-21, AC-22), composées pour une version par `paiement_tva::comparaison_de` et `echeance_et_statut` ; 87-4 en extrait
  `paiement_de_la_version` (le bloc du détail, AC-4, C-4-22) et n'en définit aucune autre ; `direction` est la seule valeur
  ajoutée (`sens_du_montant`, sur `vat_payment::Direction`) ; (d) l'écran réemploie `vatReturnPaymentStatusLabel`,
  `vatPaymentStatusTone`, `VatPaymentStatus` (104-5). `payment` est servi dès 87-4 ; T-28 est obligatoire.
- **D-5a — 87-5a (fiche sœur)** : (a) la table `vat_instalments` ; (b) l'échéancier passe `instalments.source` à
  `"recorded"` quand l'année porte au moins un acompte saisi — **même hors `yearly`** ou sans réglage (87-5a AC-15) —, et
  rend alors les acomptes saisis (`instalmentId`, `amount`, `dueDate`, `status` par `statut_d_acompte` avec `saisi =
  Some((payment_entry_id posé, amount))`, AC-5) **à la place** des
  acomptes légaux, par une fonction pure de `vat_calendar` ou de son module, sans route neuve ; (c) le paiement des
  périodes passe par `paiement_de_la_version`, que 87-5a étend pour les acomptes (`comparaison_de` gagne leur total) :
  l'échéancier en est un **appelant** à inscrire au tableau de 87-5a (AC-10) ; (d) réemploie `ACOMPTES_*`, `PART_D_ACOMPTE_*`, `MINIMUM_D_ACOMPTE_*`
  (aucune seconde définition des dates ni des minimums).
- **D-5a bis — 87-5a AC-10** : le **reste à payer** de la version initiale `yearly` (acomptes payés imputés) est le
  `computed_amount_due` de la comparaison que rend `comparaison_de` une fois étendue par 87-5a ; l'échéancier le reçoit
  par `paiement_de_la_version` pour l'échéance, le statut et `payment.comparison.computedAmountDue` (AC-2, AC-4, C-4-21),
  sans le recalculer ; si 87-5a n'est pas livrée, c'est l'impôt calculé entier et rien ne change à 87-4.
- **D-5b — 87-5b (fiche sœur)** : le lien de la section des acomptes vers l'écran de saisie (`/vat/instalments?year=`)
  et, par ligne d'acompte saisi, vers l'acompte ; la phrase des échéances légales y gagne son lien. 87-4 ne pose
  aucun lien vers une page qui n'existe pas encore.
- **D-85 — Epic 85 (repris, `a3e000764`)** : aucune attente de comportement (les documents codés écrivent des lignes codées
  que l'AC-6 lit comme les autres) ; deux faits à connaître : `LigneCodeeLue.account_type` (85-8a1), que l'extraction garde
  et que les fixtures remplissent (AC-6, T-13) ; les ventes au chiffre 221 avec autoliquidation (85-6b1) comptent au chiffre
  approché, écrit dans l'approximation (AC-7, AC-18).
- **D-86 — Epic 86 (TDFN)** : la méthode `net_tax_rate` existe dès l'Epic 81 (acomptes de l'AC-5) ; aucune attente.
  Angle mort écrit : en TDFN, si les bases de vente sont saisies TVA comprise, le chiffre d'affaires approché les
  compte TVA comprise (l'al. 2bis veut hors TVA).
- **D-87 — 87-1a, 87-3a** : les rôles différés existent (Epic 81) ; AC-6 les compte dès 87-4 (T-14 par lignes
  construites). Le mode (convenu, reçu) ne change aucune date.

## Notes de version

- **Échéancier de la TVA** (*Mensuel → Échéancier TVA*) : pour chaque année, les échéances de remise et de paiement
  de chaque période (60 jours après sa fin ; fin février pour le décompte annuel), la date limite des corrections de
  l'exercice et la finalisation, les acomptes légaux du décompte annuel, avec leur statut (déposé, brouillon, à
  faire, en retard ; payé quand Kesh suit le paiement). Une échéance manquée dit depuis quand l'intérêt moratoire
  court — Kesh ne le calcule pas, l'AFC le facture. Kesh avertit quand le chiffre d'affaires de l'année franchit le
  seuil de libération de 100 000 CHF (chiffre approché, jamais un refus).
- **API** : route neuve `GET /api/v1/vat-calendar?year=` (lecture, tous rôles et clés `read`). Aucun changement d'un
  comportement existant.

## Choix autonomes et questions produit

### Choix

- **C-4-1** — **Le calcul vit dans `kesh-core/src/accounting/vat_calendar.rs`**, et réemploie `vat_annual` (délais) et
  `depots_de_l_annee` (statuts de dépôt) au lieu de les recalculer. Alternative : tout calculer dans le service
  (doublon de la règle du statut de dépôt).
- **C-4-2** — **Échéance de remise : `echeance_de_remise` ; échéance de paiement d'un décompte déposé :
  `vat_payment::echeance_du_paiement`, par `paiement_de_la_version`** (C-0-12, 104-3, C-4-22) : art. 71 et 86 al. 1 donnent le même délai pour un impôt dû, mais
  un remboursement court depuis le dépôt. Aucune fonction de paiement propre à 87-4. Si l'usage « date arrondie » se
  confirme (C-0-8), un seul site change (`echeance_de_remise`). *(Revue P1 : la rédaction d'origine écrivait une seconde
  `echeance_de_paiement`.)*
- **C-4-3** — **Statut `overdue` avant `draft`** : un brouillon commencé ne rend pas un délai passé moins passé ;
  `draftId` reste servi pour le lien. Alternative : `draft` prioritaire (masquerait le retard).
- **C-4-4** — **Année sans réglage** : `200` et non `409` (comme `GET /vat-returns`) ; délais de correction calculés en
  périodicité trimestrielle supposée et marqués `periodicity_assumed` quand la périodicité de leur période de dépôt est
  supposée (C-4-15). Motif : l'échéancier sert aussi à voir qu'une
  année n'est pas réglée, et à l'avertissement du seuil d'une société non inscrite.
- **C-4-5** — **Chiffre d'affaires du seuil** : par les codes de vente (rôles `Base` et `BaseDeferred`, hors chiffre
  230) **dès qu'une vente codée existe dans l'année** ; par le mouvement des comptes de produits sinon (AC-6, C-4-13). Approximation
  écrite partout (al. 2bis : prestations non exclues, hors TVA, convenu). Alternative : comptes de produits partout
  (ignorerait les codes que l'Epic 81 a posés pour cela).
- **C-4-6** — **La date du jour est celle du serveur** (`today` servi), l'écran ne la calcule pas : statut et date
  affichés ne divergent jamais (fuseau, horloge du poste). Seule l'**année par défaut** de l'écran, quand l'adresse n'en porte
  pas, vient de `todayInZurich()` (la route exige `year`, AC-9 ; une lecture de plus pour la connaître n'apporterait rien :
  seul le 31 décembre ou le 1er janvier peut la décaler, et le sélecteur la corrige) — *reprise de 87-5b P1*.
- **C-4-7** — **Acompte légal jamais « en retard »** : Kesh ne sait pas si l'AFC l'a facturé ; seul un acompte saisi
  (87-5a) peut l'être.
- **C-4-8** — **Page à part** (*Mensuel → Échéancier TVA*, `/vat/calendar`) plutôt qu'une section de l'écran du
  décompte : l'échéancier couvre l'année entière, les corrections d'exercice et les acomptes, et doit se lire même
  sans réglage. Alternative : onglet de *Décompte TVA* (écran déjà chargé).
- **C-4-9** — **`annee_unique` extraite** (troisième copie évitée) et **`delais_de_l_annee_sur` extraite** de la
  concordance, comportements inchangés.
- **C-4-10** — **Aucun outil MCP** pour l'échéancier (comme les décomptes déposés, Epic 84) ; à rouvrir avec la
  question 11 de la conception.
- **C-4-11** — **Notice `VAT_CALENDAR_DUE_DATE_UNCONFIRMED`** servie tant que l'usage d'une date arrondie n'est pas
  confirmé (C-0-8), dès qu'au moins une période listée est inscrite et que la périodicité est infra-annuelle (revue de
  code P3) ; l'écran affiche « — » pour les dates d'une période non inscrite ; elle disparaît en retirant une ligne de
  `notices`.
- **C-4-12** — **Statut `not_registered`** pour une période sans aucun jour inscrit (bornes assujetties absentes,
  `from = null`, quel que soit le motif servi — le motif `not_registered` ne paraît qu'en méthode effective et convenu ;
  aucune échéance n'y court), plutôt que de l'omettre : la liste des périodes reste celle de
  `GET /vat-returns`. Les périodes indisponibles pour un autre motif (méthode ou mode non encore servis) gardent leurs
  échéances.
- **C-4-13** — **Base du chiffre d'affaires** : `vat_codes` dès qu'une vente codée existe dans l'année, `revenue_accounts`
  sinon (et non selon l'inscription) ; le message « sous le seuil » exige en plus que le mouvement des produits soit lui
  aussi sous le seuil. Motif : des livres d'avant le codage ne doivent pas annoncer une baisse sur un chiffre nul.
- **C-4-14** — **Lecture des bases différées** : `lignes_codees_suisses` reste ce qu'elle est (le formulaire ne lit aucun
  rôle différé) ; la requête s'extrait dans `lignes_codees_des_roles`, que l'échéancier appelle avec `[Base, BaseDeferred]`.
- **C-4-15** — **Périodicité supposée** : le service marque `periodicity_assumed` sur les délais d'une année sans réglage
  dont la période de dépôt tombe dans cette année, que le calcul de 84-5 ne marque pas ; un délai dont la période de dépôt
  est dans une année suivante réglée garde `false` (sa périodicité est connue). *(Revue P2 : la P1 forçait tous les délais.)*
- **C-4-19** — **Faits de paiement lus sur l'enregistrement** (`VatReturnRecord` par `list_by_year_on`, version courante
  et version remplacée) : `paiement_de_la_version` les prend tels que le détail les prend, sans ajouter de champ à
  `ResumeDuDepot` (contrat de `GET /vat-returns` inchangé). Alternative : ajouter `paymentEntryId` à la liste (changement
  de contrat hors périmètre).
- **C-4-16** — **Contrat des services** : exigence nommée `EXIGENCE_LIRE_ECHEANCIER` (`Consultation`, `portee_mcp: None`),
  handler au registre `HANDLERS_MIGRES`, tests de refus et de contrôle positif (R1 à R8). La validation de `year` vit dans
  le service, après l'exigence (R6, R7) : le service reçoit les paramètres bruts (*revue P3 : la P2 l'avait laissée au handler*).
- **C-4-20** — **`MONTANT_SUPPOSE_DU`** (1, constante nommée de `vat_calendar`) : `statut_du_paiement` prend un montant
  (104-3 AC-22) ; pour une remise manquée, Kesh n'a pas de montant à lui donner, et seul le signe y compte. Une constante
  nommée plutôt qu'un `1` à l'appel de `filingInterestFrom` ; aucune seconde règle du retard. Alternative : calculer le
  lendemain de l'échéance dans l'échéancier (second site de la règle). *(Revue P4 : la signature de la P1 omettait le montant.)*
  Un **acompte saisi**, lui, passe son propre montant (`statut_d_acompte(due_date, saisi: Option<(bool, Decimal)>, …)`, AC-5),
  comme l'attend 87-5a (AC-7, AC-15, D-4 (a) : « le montant de l'acompte ») ; un acompte légal n'appelle pas
  `statut_du_paiement` (`expected`). *(Revue P5 : la P4 passait la constante pour l'acompte aussi, contre 87-5a.)*
- **C-4-21** — **Le montant de comparaison servi tel quel** : `payment.comparison` vient de `comparaison_de` (par
  `paiement_de_la_version`) ; après 87-5a, c'est le reste à payer de l'initiale `yearly` ; pour un rectificatif, le delta.
  L'échéancier ne lit jamais `ResumeDuDepot.computed_amount_due` pour le paiement (un seul site du reste, 87-5a AC-10).
  *(Reprise croisée de 87-5a P1 ; réécrit à l'étape 0 : la rédaction d'origine lisait `ResumeDuDepot`, qui porte le total
  d'un rectificatif.)*
- **C-4-22** — **Le paiement d'une version, une seule composition** : le bloc du détail (`depots_tva.rs:878-902`) devient
  `paiement_tva::paiement_de_la_version`, appelé par le détail et par l'échéancier, avec `montant_utilise` et la conversion
  `Comparaison` → `ComparaisonRendue` partagées. Motif : C-0-12 (un seul calcul de l'échéance et du statut), et les deux
  tolérances du détail (rectificatif sans version remplacée) seraient sinon recopiées. Alternative : appeler
  `comparaison_de` et `echeance_et_statut` depuis l'échéancier en recopiant les tolérances (seconde copie d'une règle) ;
  ou une composition pure en kesh-core (`paiement_de_la_periode` de la rédaction d'origine), doublon de `echeance_et_statut`.
- **C-4-23** — **Noms des champs de paiement** : `paymentDueDate` (comme le détail ; la rédaction d'origine disait
  `paymentDue`), `payment.status` et `payment.interestFrom` groupés sous `payment` (l'échéancier sert aussi `filing`) ;
  `payment.comparison` à la forme de la proposition. La correspondance s'écrit à l'API (AC-18). Alternative : aplatir en
  `paymentStatus`, `interestFrom` (collision avec `filingInterestFrom` plus difficile à lire).
- **C-4-17** — **Date de départ de l'intérêt d'une remise manquée** servie par le serveur (`filingInterestFrom`) : l'écran
  ne calcule aucune date.
- **C-4-18** — **Seuil réemployé** : `SEUIL_LIBERATION` de 81-3, aucun second seuil ; les seuils des organisations sans but
  lucratif ne sont pas servis (angle mort écrit).

- **C-4-25** — **`annee_unique` et `annee_du_chemin` dans `services/parametres.rs`** (L-a de l'étape 0) : la validation
  de `year` vit dans le service (R6) ; la laisser dans `routes` ferait importer une route par un service. `annee_du_chemin`
  y est déplacée et réexportée par `routes/vat_settings.rs` (appelants inchangés). Alternative : importer
  `routes::vat_returns::annee_unique` depuis le service (inversion de couche).
- **C-4-26** — **Sens d'un rectificatif non confirmé : `null`** (L-e de l'étape 0) : le panneau Paiement de l'Epic 104 ne
  donne pas de sens à un rectificatif sans montant confirmé (`sensDu`) ; l'échéancier fait de même, pour que les deux
  écrans disent les mêmes mots (libellé « Payé » et non « Reçu », phrase neutre du retard). Statut, échéance et
  `interestFrom` restent ceux du détail. Alternative : le signe du delta (deux écrans, deux mots pour un même fait).
- **C-4-24** — **Phrases du retard de paiement réemployées** de l'Epic 104 (`vat-returns-payment-overdue-payment`,
  `-refund`, `-neutral`), avec l'échéance et la date servies : l'échéancier et le panneau Paiement disent le même retard
  avec les mêmes mots ; seule la phrase de la remise manquée (`filingInterestFrom`, aucun montant connu) est neuve.
  Étendu à l'étape 0 depuis M-3 de la relecture (même motif que les libellés de statut). L'écran des acomptes (87-5b) les
  réemploie pour un acompte en retard.

### Questions produit

- **Q-4-1** — **Date arrondie** (« 30.11 » plutôt que 29.11 pour le T3) : tranché « fin + 60 jours » (la loi), signalé
  par une notice (C-4-11), comme le dit C-0-8. À confirmer par le décideur TVA.
- **Q-4-2** — **Remboursement en retard** : `interestFrom` dit alors depuis quand l'AFC doit l'intérêt rémunératoire
  (art. 88 al. 4 : dès le 61e jour **suivant la réception du décompte**, soit le lendemain de `depose_le` + 60 jours, et non
  de la fin de période + 60), phrase propre à l'écran ; aligné sur Q-3-5 de 104-3 et Q-5-3 de 104-5. À confirmer.
- **Q-4-3** — **Échéance d'un rectificatif** : l'échéancier ne lui donne pas d'échéance propre ; la période rouverte
  affiche `reopened` (Q-5-2 de 104-5 tranche l'échéance de son paiement à l'écran du décompte).
- **Q-4-4** — **Seuil sur une année en cours** : « atteint » se signale dès qu'il l'est (art. 14 al. 3 : la libération
  prend fin quand le seuil est atteint ou prévisible) ; « sous le seuil » seulement pour une année terminée. La
  prévision à douze mois n'est pas calculée (angle mort écrit).
- **Q-4-5** — **Annonce de l'assujettissement** (30 jours, art. 66) : la notice du seuil la rappelle en une phrase, sans
  date calculée (Kesh ne sait pas quand l'activité a commencé).

## Dev Agent Record

### Agent Model Used

Modèle A (agent de développement de l'Epic 87), mode non interactif.

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/epic-87/e874/` : `clippy-2.log`, `cible-2.log` (nextest ciblée),
`final2.log` (nextest complète), `final2/front-*.log` (front.sh), `e2e-final/`, `e2e-final2/` (E2E partiel),
`mut-core.log`, `mut-api.log`, `mut-front.log` (mutations), `vitest-gardes.log`, `vitest-2.log`. Captures :
`kesh-gate-logs/epic-tva/epic-87/87-4/captures/87-4-{a..e}-*.png`. Script des mutations :
`kesh-gate-logs/epic-tva/epic-87/tmp/e874/muter.py`.

### Completion Notes List

**Ce qui est livré** (commits `ebeed78d8`, `4809e18b1`, `eff17935d`, puis `a41d65c38`, spec du menu ; dernier commit de code
`eff17935d`, le suivant ne touche qu'une spec E2E) :

- **kesh-core** `vat_calendar.rs` (pur) : `echeances_de_la_periode` (remise par `echeance_de_remise`, paiement sans
  version = remise), `sens_du_montant`, `EtatDeDepot`/`StatutDeDepot`, `statut_d_echeance` (sept statuts),
  `interet_de_remise_depuis` (par `statut_du_paiement` sur `MONTANT_SUPPOSE_DU`), `delais_de_l_echeancier` (périodicité
  supposée forcée dans l'année seulement), `acomptes_attendus`, `statut_d_acompte`, `chiffre_d_affaires_par_codes`,
  `a_des_ventes_codees`, `chiffre_d_affaires_par_produits`, `choisir_le_chiffre`, `notices` (`NOTICE_CODES`),
  `annee_inscrite`, `est_infra_annuelle` ; constantes de l'AC-1.
- **kesh-db** : `account_balances::revenue_movement` (aucune lecture équivalente sur un intervalle n'existait : le
  compte de résultat lit par exercice) ; `vat_form::lignes_codees_des_roles` extraite, `lignes_codees_suisses`
  l'appelle avec `[Base, Tax]` (comportement inchangé, tests existants verts).
- **kesh-api** : `services/parametres.rs` (`annee_du_chemin` déplacée, réexportée par `routes/vat_settings.rs` ;
  `annee_unique`, employée par `list_vat_returns`, `get_annual_reconciliation` et l'échéancier, C-4-25) ;
  `concordance_annuelle::delais_de_l_annee_sur` (la concordance passe par `delais_de_l_annee_avec_exercices`, qui rend
  aussi les exercices dont ses notices ont besoin : une seule lecture des délais) ; `paiement_tva::{montant_utilise,
  PaiementDeLaVersion, paiement_de_la_version, comparaison_rendue}`, appelés par le détail (`detail_de`, ses trois
  champs inchangés) et par l'échéancier, la conversion partagée avec la proposition ; `services/echeancier_tva.rs`
  (`EXIGENCE_LIRE_ECHEANCIER`, R1 à R8, notices traduites par `depots_tva::notice`) ; `routes/vat_calendar.rs`,
  route `GET /api/v1/vat-calendar` (lecture, sans trace) ; `get_vat_calendar` inscrit à `HANDLERS_MIGRES`.
- **Frontend** : page `/vat/calendar` (titre, `ssr = false`), entrée de menu après *Décompte TVA*, dossier
  `lib/features/vat-calendar/` ; `vatPaymentOverduePhrase` (nommée comme le demande C-5b-13) dans
  `vat-returns-labels.ts`, seule écriture des trois phrases du retard, appelée par le panneau Paiement (refactorisé)
  et par l'échéancier.
- **i18n** : bloc `# Story 87-4` dans les quatre catalogues (58 clés, traductions réelles), dont les cinq
  `vat-return-notice-vat-calendar-*` ; gardes recomptées par elles-mêmes : `sitesTotal` 5490 → 5545,
  `CANDIDATES_ATTENDUES` 250 → 255 (`conforme` 228), `COUPLES_ATTENDUS` 48 → 49.
- **Docs** : `docs/api-external.md` (ligne du tableau des droits, section « L'échéancier de la TVA »), manuel FR
  `\subsubsection{L'échéancier}` (`sec:echeancier-tva`) après `sec:decompte-tva-payer`, renvoi depuis
  `sec:decompte-tva`, figure `screenshots/tva-echeancier.png` (capture (a)). Aucun PDF.

**Gates réellement exécutés** (scripts de l'epic, place 2 / dev4) :

- `cargo fmt --all -- --check` : vert ; `cargo clippy --workspace --all-targets -D warnings` : vert (`clippy-2`).
- nextest ciblée (`cible-2`) : 1208 exécutés, 1208 passés.
- **nextest complète au dernier commit de code** (`final2`, `eff17935d`) : **9356 exécutés, 9356 passés, 32 ignorés**.
  (La première complète, `final`, au commit `4809e18b1` : 9355/9356, un rouge `lexique_sondes` — le `mod tests` sans
  corps de `vat_calendar.rs` à inscrire —, corrigé.)
- **front.sh** (`final2`) : `check` vert, `lint-i18n-ownership` vert, `test:unit` **9546 passés (537 fichiers)**, `build`
  vert. (Le premier passage, `final`, rendait la propriété des clés — clés d'autres écrans employées par l'échéancier —
  et un sélecteur E2E figé sur un libellé traduit : corrigés.)
- **E2E partiel** (port 3866) : `e2e-final` au commit `eff17935d` — `vat-calendar`, `vat-returns`,
  `vat-return-settlement`, `vat-form`, `sidebar-navigation` : 27 passés, 4 rouges (AC-B5 du menu latéral : le groupe
  *Mensuel* compte une entrée de plus) ; spec du menu corrigée (neuf entrées, `nav-link-vat-calendar`), puis
  `e2e-final2` (`sidebar-navigation`, `vat-calendar`) : voir la ligne suivante.
- `e2e-final2` au commit `a41d65c38` (`sidebar-navigation`, `vat-calendar`) : **28 passés, 0 rouge**. Les trois autres
  specs du partiel (`vat-returns`, `vat-return-settlement`, `vat-form`) étaient vertes à `e2e-final`, au dernier commit
  de code ; `a41d65c38` ne touche qu'une spec E2E.

**Mutations jouées** (chacune appliquée puis le code rétabli, `muter.py`) — toutes rouges :
M-1 → `t2_statut_d_echeance_table` ; M-2 → `t1_paiement_sans_depot_egale_la_remise_partout` ; M-3 →
`t4_acomptes_attendus` ; M-4 → `t5_notices_du_seuil` ; M-5 → `t13_chiffre_par_codes` ; M-6 → `t14_…`, `t14b_…` ;
M-11 → `t15_choisir_le_chiffre` ; M-13 → `t6_periodicite_supposee_forcee_dans_l_annee_seulement` ; M-15 →
`t2_interet_de_remise_le_lendemain_de_l_echeance` ; M-8 → `t20_revenue_movement_sur_l_intervalle`, `t22_deux_societes` ;
M-9 → `t3_remboursement_depuis_le_depot`, `t28_montant_nul_remboursement_et_rectificatif` ; M-10 →
`t20b_lignes_codees_des_roles` (et six tests existants de `vat_form_repository`) ; M-12 →
`t2_non_inscrite_quel_que_soit_le_motif` (test API ajouté pour elle : la règle vit dans le service) ; M-14 →
`t3_montant_nul_rien_a_payer`, `t3_rectificatif_delta_nul`, `t28_…` ; M-17 → `t3_rectificatif_delta_nul`, `t28_…` ;
M-7 → `VatCalendarScreen.test.ts` (date servie) ; M-16 « date du jour » → `VatCalendarScreen.test.ts` et
`.tz.test.ts` ; M-16 « année » (`getFullYear()`) → `VatCalendarScreen.tz.test.ts` (sous `TZ=UTC`, condition vérifiée par
le test).

**Écarts à la fiche** :

- *Tests d'abord* : les tests de chaque AC ont été écrits avec leur code, dans la même étape, sans exécution
  intermédiaire sur un code absent ; la rougeur de chaque test est établie par les mutations ci-dessus, non par un
  passage rouge préalable.
- T-28 « payé par la route de 104-4 » : le paiement est marqué rapproché par SQL (`payment_entry_id` posé), comme le font
  les tests de l'Epic 104 (`vat_return_payment_e2e.rs`, `marquer_paye`).
- T-20 vit dans `crates/kesh-db/tests/account_balances.rs` (fichier existant).
- T-29 : notice `DUE_DATE_UNCONFIRMED` contrôlée en `de-CH` (une installation montée en allemand), message égal au rendu
  `de-CH` de sa clé et différent du `fr-CH` ; la garde des quatre catalogues est le test unitaire
  `chaque_notice_a_sa_cle_dans_les_quatre_catalogues` (`echeancier_tva.rs`).
- La notice `PERIODICITY_ASSUMED` dit « des corrections de { $fiscalYearName } » et non « de l'exercice … » : la garde
  `exercice-en-double.test.ts` (#1864) refuse le mot redoublé (le nom d'un exercice le porte déjà).
- `services_motif.rs` : le compte des fichiers de `services/` passe de 25 à 27 (`echeancier_tva.rs`, `parametres.rs`) ;
  `lexique_sondes.rs` gagne le `mod tests` sans corps de `vat_calendar.rs`.
- Le menu *Mensuel* compte neuf entrées : `sidebar-navigation.spec.ts` (AC-B5) mis à jour.

**Choix pris au développement** : C-4-25 (`services/parametres.rs`), C-4-26 (sens `null` d'un rectificatif non
confirmé, aligné sur le panneau) — écrits sous « Choix autonomes » ; la phrase du retard extraite en
`vatPaymentOverduePhrase` (C-4-24 tenu par une fonction et non par trois copies : la garde de propriété des clés
l'exigeait) ; clés propres `vat-calendar-settings-link` et `vat-calendar-ask-admin` pour l'état sans réglage (même
motif). Une année sans chiffre (`turnover: null`) ne reçoit pas `BELOW_THRESHOLD`, même inscrite et terminée : des
livres absents ne se lisent pas comme une baisse (prolonge C-4-13).

**Périodes déposées et gels (consigne du décideur TVA du 2026-12-17)** : l'échéancier ne lève et n'emploie aucun des
refus `VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED`, `VAT_RATE_FROZEN`. Il ne suppose pas qu'une période déposée est figée : le
paiement d'une période se juge sur les **instantanés déposés** (version courante et version remplacée, par
`paiement_de_la_version`), jamais sur le grand livre du jour ; quand ces refus deviendront des avertissements, un écart
entre le grand livre et une période déposée ne change ni l'échéance, ni le statut, ni le delta servis. Le chiffre
d'affaires approché, lui, lit le grand livre du jour (lignes codées, produits) : il suit les écritures, déposées ou non,
ce qui est voulu pour un seuil.

**Questions produit** : aucune nouvelle ; Q-4-1 à Q-4-5 inchangées.

**Issues à ouvrir** : aucune.

**Revue de code P1 (remédiation)** — voir le Change Log du 2026-12-17 (« Remédiation de la revue de code P1 ») : charte
d'interface lue (`charte-interface.md`, `charte-interface-ecarts.md` de `origin/main`) et appliquée à l'écran (TA1, TA2,
TA3, TA5, TA6, TA7, CO6) ; écart restant écrit (ME4/EP5 : les notices restent des encadrés faits main, le composant
`Notice` n'existe pas). Gates de la remédiation : voir `done/87-4-remed-p1.md`.

### File List

- modifié : `crates/kesh-api/src/lib.rs`
- modifié : `crates/kesh-api/src/routes/mod.rs`
- neuf : `crates/kesh-api/src/routes/vat_calendar.rs`
- modifié : `crates/kesh-api/src/routes/vat_returns.rs`
- modifié : `crates/kesh-api/src/routes/vat_settings.rs`
- modifié : `crates/kesh-api/src/services/concordance_annuelle.rs`
- modifié : `crates/kesh-api/src/services/depots_tva.rs`
- neuf : `crates/kesh-api/src/services/echeancier_tva.rs`
- modifié : `crates/kesh-api/src/services/mod.rs`
- modifié : `crates/kesh-api/src/services/paiement_tva.rs`
- neuf : `crates/kesh-api/src/services/parametres.rs`
- modifié : `crates/kesh-api/tests/services_motif.rs`
- neuf : `crates/kesh-api/tests/vat_calendar_e2e.rs`
- modifié : `crates/kesh-core/src/accounting/mod.rs`
- neuf : `crates/kesh-core/src/accounting/vat_calendar.rs`
- neuf : `crates/kesh-core/src/accounting/vat_calendar_tests.rs`
- modifié : `crates/kesh-db/src/repositories/account_balances.rs`
- modifié : `crates/kesh-db/src/repositories/vat_form.rs`
- modifié : `crates/kesh-db/tests/account_balances.rs`
- modifié : `crates/kesh-db/tests/lexique_sondes.rs`
- modifié : `crates/kesh-db/tests/vat_form_repository.rs`
- modifié : `crates/kesh-i18n/locales/de-CH/messages.ftl`
- modifié : `crates/kesh-i18n/locales/en-CH/messages.ftl`
- modifié : `crates/kesh-i18n/locales/fr-CH/messages.ftl`
- modifié : `crates/kesh-i18n/locales/it-CH/messages.ftl`
- neuf : `frontend/src/lib/features/vat-calendar/VatCalendarScreen.svelte`
- neuf : `frontend/src/lib/features/vat-calendar/VatCalendarScreen.test.ts`
- neuf : `frontend/src/lib/features/vat-calendar/VatCalendarScreen.tz.test.ts`
- neuf : `frontend/src/lib/features/vat-calendar/vat-calendar-labels.test.ts`
- neuf : `frontend/src/lib/features/vat-calendar/vat-calendar-labels.ts`
- neuf : `frontend/src/lib/features/vat-calendar/vat-calendar.api.test.ts`
- neuf : `frontend/src/lib/features/vat-calendar/vat-calendar.api.ts`
- neuf : `frontend/src/lib/features/vat-calendar/vat-calendar.test-helper.ts`
- neuf : `frontend/src/lib/features/vat-calendar/vat-calendar.types.ts`
- modifié : `frontend/src/lib/features/vat-returns/VatReturnPaymentPanel.svelte`
- modifié : `frontend/src/lib/features/vat-returns/vat-returns-labels.ts`
- modifié : `frontend/src/lib/shared/i18n-keys.test.ts`
- modifié : `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`
- modifié : `frontend/src/lib/shared/i18n-replis-objets.test.ts`
- modifié : `frontend/src/routes/(app)/+layout.svelte`
- neuf : `frontend/src/routes/(app)/vat/calendar/+page.svelte`
- neuf : `frontend/src/routes/(app)/vat/calendar/+page.ts`
- modifié : `frontend/tests/e2e/sidebar-navigation.spec.ts`
- neuf : `frontend/tests/e2e/vat-calendar.spec.ts`
- modifié : `docs/api-external.md`
- modifié : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`
- neuf : `docs/manual/fr/screenshots/tva-echeancier.png`
- modifié : `_bmad-output/implementation-artifacts/87-4-echeancier.md`

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), mode non interactif.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B) : 0 CRITICAL, 1 HIGH, 7 MEDIUM, 8 LOW avant remédiation ;
  tous issus de la fiche d'origine (aucun recyclage : première passe). Statut laissé `drafted` (findings au-dessus de LOW).
  Remédié : **H1** C-0-12 appliqué — AC-1, AC-2, AC-4, AC-5, Contexte, D-4b, C-4-2, Q-4-2 : plus de seconde
  `echeance_de_paiement` ni `statut_de_paiement`, appel de `vat_payment::{echeance_du_paiement, statut_du_paiement}`
  (tva4b-3), échéance d'un remboursement = dépôt + 60 jours (et non fin de période + 60), statut `not_set` retiré,
  `nothing_due` et `direction` ajoutés par une composition pure, `JOURS_AVANT_L_INTERET` retiré ; **M1** `SEUIL_DE_LIBERATION`
  → `SEUIL_LIBERATION` existant (`vat_settings.rs:272`, C-4-18) ; **M2** `lignes_codees_suisses` ne lit que `Base` et `Tax` :
  extraction de `lignes_codees_des_roles`, AC-6, AC-11, T-14b, T-20b, M-10 (C-4-14) ; **M3** `not_registered` réservé au seul
  motif `not_registered` (méthode et mode non servis gardent leurs échéances), AC-3, AC-10, T-2 (C-4-12) ; **M4**
  `periodicity_assumed` forcé pour une année sans réglage (AC-11 étape 3, T-23, C-4-15) ; **M5** contrat des services R1 à R8 :
  `EXIGENCE_LIRE_ECHEANCIER`, `HANDLERS_MIGRES`, test de refus MCP (AC-8, T-26, C-4-16) ; **M6** base du chiffre d'affaires
  (`choisir_le_chiffre`, garde des produits de `BELOW_THRESHOLD`, `registered` défini, AC-6, AC-7, T-5, T-15, C-4-13) ; **M7**
  `filingInterestFrom` servi pour une remise manquée (AC-10, AC-14, T-30, C-4-17). LOW : clés des notices
  `vat-return-notice-vat-calendar-*` (fabrique réemployée, AC-10, AC-17) ; échéance du T2 2027 recomptée (29.08, non
  30.08) ; `codes` en `HashMap` ; références de lignes (`LigneCodeeLue :421`, `vat_annual.rs:870`) ; « une connexion »
  précisé (AC-11) ; `FaitsDeLEcheancier` défini ; inventaire des délais nommant le site de remboursement de tva4b-3 ;
  angles morts du seuil écrits (organisations sans but lucratif, chiffre 280). Propagation : valeurs `echeance_de_paiement`,
  `not_set`, `SEUIL_DE_LIBERATION`, `JOURS_AVANT`, `30.08`, `vat-calendar-notice`, `cinq statuts` regrepées sur la fiche
  entière.
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle A, lentille : la remédiation de la P1) : 0 CRITICAL, 0 HIGH,
  4 MEDIUM, 3 LOW avant remédiation. Deux MEDIUM viennent de la remédiation P1 (recyclage), deux de la fiche d'origine.
  Statut laissé `drafted`. Remédié : **M1** (recyclage de M3 P1) `not_registered` jugé sur le motif servi, alors que
  `motif_d_indisponibilite` (`vat_form.rs:398-412`) juge méthode et mode avant l'inscription : une période sans inscription
  d'une année TDFN ou en reçu serait sortie `overdue` ; jugé désormais sur `from = null` (bornes assujetties absentes),
  paramètre `inscrite` de `statut_d_echeance` (AC-3, AC-10, T-2, M-12, C-4-12) ; **M2** (recyclage de M4 P1) `periodicity_assumed`
  forcé sur tous les délais d'une année sans réglage signalait comme supposée la périodicité réglée de l'année suivante
  (`delai_de`, `vat_annual.rs:927-945`) ; forcé seulement quand la période de dépôt tombe dans l'année (AC-7, AC-11 étape 3,
  T-23, T-23b, M-13, C-4-4, C-4-15) ; **M3** (origine) `rapproche` et la périodicité tirés de `ResumeDuDepot`, qui ne porte ni
  `payment_entry_id` ni `periodicity` : lus sur `VatReturnRecord` par `vat_returns::list_by_year_on` (`vat_returns.rs:726`),
  liste inchangée (AC-2, AC-11 étape 5, C-4-19) ; **M4** (origine) notices « dans la langue de l'utilisateur » : la traduction
  est celle de l'installation (`errors.rs:94`, C-4a-17) ; AC-10 et T-29 corrigés. LOW : `HANDLERS_MIGRES` à `:2843` ; R6
  (l'année analysée par le handler, comme `list_vat_returns`) au lieu de « avant la validation de l'année » ; `paymentDue: null`
  pour un montant nul et `Paiement.due` servi une seule fois (AC-2). Propagation : valeurs `unavailableReason =
  "not_registered"`, `langue de l'utilisateur`, `locale de l'utilisateur`, `tous les délais`, `2840`, `avant la validation`
  regrepées sur la fiche entière (restes légitimes : M-12, motifs de C-4-15 et de l'étape 3).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C, lentille : la remédiation de la P2) : 0 CRITICAL, 0 HIGH,
  2 MEDIUM, 3 LOW avant remédiation. Les deux MEDIUM sont des recyclages de la P2 ou un résidu de la P1 qu'elle n'a pas relevé.
  Statut laissé `drafted` (MEDIUM remédiés, passe suivante requise). Remédié : **M1** (résidu de M3 P1, non relevé par la P2)
  T-2 disait encore « `not_registered` pour le seul motif `not_registered` », contraire à AC-3 et à M-12 : réécrit sur
  `from = null` quel que soit le motif ; **M2** (recyclage de L2 P2) la P2 avait laissé la validation de `year` au handler,
  contraire à R6 (« la validation de la demande vit dans le service ») et à R7 (refus de l'exigence avant la validation et
  avant la lecture) : AC-8 (service `echeancier(acces, lecture, paires)`, `exiger` puis `annee_unique`), T-26, C-4-16 ;
  **L1** `migration 20261214000001` de D-4b remplacée par `20261215000001_vat_return_payment.sql` (`tva4b-1`, ligne 46 et
  AC-4 ; la branche `epic/tva-4b-comptabiliser` la cite sous ce nom) ; **L2** `periodicity` de `VatReturnRecord` est un
  `String` de l'entité (AC-11 étape 5) ; **L3** T-29 pointait un « patron des tests des notices de 84-4a et 84-5 » non localisé :
  remplacé par `crates/kesh-api/tests/i18n_e2e.rs` (32-1d), vérifié. Vérifié sans finding : M2 (`delai_de`,
  `vat_annual.rs:927-945`, la condition « année de dépôt = année » équivaut à `jour.year() == year`) ; M3 (`list_by_year_on`,
  `vat_returns.rs:726`, champs `period_start`, `period_end`, `periodicity`, `payment_entry_id` d'après tva4b-1 AC-4 ; `ResumeDuDepot`
  sans `periodicity` ni `payment_entry_id`) ; M4 (`errors.rs` `I18N` initialisée à `config.locale`, `main.rs:360`) ; M1 (`motif_d_indisponibilite`,
  `vat_form.rs:398-412`, ordre méthode → mode → inscription) ; `HANDLERS_MIGRES` à `services_motif.rs:2843` ; propagation des
  valeurs P2 regrepée sur la fiche (restes légitimes : M-12, C-4-12, C-4-15, étape 3).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B, lentille : la remédiation de la P3 et les reprises croisées) :
  0 CRITICAL, 0 HIGH, 5 MEDIUM, 2 LOW avant remédiation. Statut laissé `drafted` (MEDIUM remédiés, passe suivante requise). Les
  remédiations de la P3 (T-2 sur `from = null`, service `echeancier(acces, lecture, paires)`, R6/R7, T-26, nom de migration
  `20261215000001`) sont justes au code et à la fiche ; deux MEDIUM sont des résidus de remédiations passées, trois des reprises
  croisées jamais appliquées. Remédié : **M1** (recyclage de H1 P1) `statut_du_paiement` écrit à trois arguments alors que
  tva4b-3 AC-22 le fait à quatre (`rapproche, montant, echeance, aujourd_hui`) et rend lui-même `nothing_due` : Contexte, AC-4
  (87-4 n'ajoute plus que `direction`), AC-5, AC-10 (`filingInterestFrom`), D-4b, constante `MONTANT_SUPPOSE_DU`, C-4-20, M-14 ;
  **M2** (recyclage de M2 P3) AC-11 portait encore `echeancier(acces, lecture, year)` : alignée sur AC-8 (`paires`, `year =
  annee_unique(paires)?` après l'exigence ; `annee_unique` finit par `annee_du_chemin`) ; **M3** (origine ; reprise de 87-5b P1)
  l'écran sans `year` prenait l'année de `today`, servi par une route qui exige `year` : année par défaut de `todayInZurich()`,
  statuts et date toujours servis (Contexte, AC-14 (1), C-4-6) ; **M4** (origine ; reprise de 87-5a P1) `instalments` servi dès
  qu'un acompte est saisi, même hors `yearly` ou sans réglage (AC-10, AC-14 (5)) ; **M5** (origine ; reprise de 87-5a P1)
  `computed_amount_due` devient le reste à payer de l'initiale `yearly` : AC-2, AC-4, D-5a bis, C-4-21. LOW : T-28 gagne
  `nothing_due` et le reste à payer (reprise) ; règle d'interface écrite (AC-14 (7) : écran en lecture seule, aucun formulaire ni
  dialogue). Propagation : valeurs `statut_du_paiement(`, `nothing_due`, `todayInZurich`, `(acces, lecture, year`, `instalments`
  regrepées sur la fiche entière (restes légitimes : historique des Change Log P1 à P3).
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle A, lentille : la remédiation de la P4) : 0 CRITICAL, 0 HIGH,
  3 MEDIUM, 4 LOW avant remédiation. Statut laissé `drafted` (MEDIUM remédiés, passe suivante requise). Remédiations de la P4
  justes au code et aux fiches : `statut_du_paiement` à quatre arguments et `nothing_due` rendu par tva4b-3 (tva4b-3 AC-22,
  `tva4b-3-reference-rf-montant-serveur.md:345`), AC-11 sur `paires`, `todayInZurich` (`local-date.ts:37`), `instalments` hors
  `yearly` (87-5a AC-15), `computed_amount_due` reste à payer (87-5a AC-10, tableau des sites). Remédié : **M1** (recyclage de
  M1 P4) `statut_d_acompte` passait `MONTANT_SUPPOSE_DU` pour un acompte saisi, alors que 87-5a (AC-7, AC-15, D-4 (a)) lui
  fournit le montant de l'acompte ; la table des constantes et C-4-20 disaient aussi « acompte légal » (qui n'appelle pas
  `statut_du_paiement`) et « trois appels » (un seul) : signature `statut_d_acompte(due_date, saisi: Option<(bool, Decimal)>,
  aujourd_hui)` (AC-5, T-4, D-5a (b)), constante réservée à `filingInterestFrom` (table, C-4-20) ; **M2** (origine, survivant
  des P1 à P4) l'exemple JSON de l'AC-10 servait des acomptes légaux pour une année `quarterly`, contre la règle de la même
  AC : `instalments: null` dans l'exemple, la forme `legal` donnée sous la règle ; **M3** (recyclage de M3 P4) l'année par
  défaut tirée de `todayInZurich()` n'avait aucun test : T-30 (passage d'année à Zurich, `today` servi affiché), M-16. LOW :
  D-5a (b) gagne « même hors `yearly` » ; la clause « après 87-5a » de T-28 dite jouée par 87-5a ; T-30 gagne les acomptes
  saisis d'une année `quarterly` ; M-15 (`MONTANT_SUPPOSE_DU` à 0 → T-21) ; indentation de l'AC-2. Propagation : valeurs
  `MONTANT_SUPPOSE_DU`, `paid: Option<bool>`, `Some(rapproche)`, `trois appels`, `acompte légal ou saisi`, `"instalments": {`
  regrepées sur la fiche entière (aucun reste hors Change Log).
- 2026-12-10 — **Validation P6** (passe ciblée (P6), modèle C, lentille : la remédiation de la P5) : 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 0 LOW avant remédiation. Le MEDIUM est un recyclage de la P5 (M-16 et T-30, écrits par la remédiation). Remédiations
  de la P5 contrôlées : `statut_d_acompte(due_date, saisi, aujourd_hui)` juste au code (`statut_du_paiement`, `open`/`paid`/`overdue`,
  `chk_vat_instalments_amount` de 87-5a AC-1, l. 139 de `87-5a-acomptes-serveur.md`) et cohérent avec AC-5, T-4, D-5a (b), C-4-20 ;
  `MONTANT_SUPPOSE_DU` réservé à `filingInterestFrom` (table, AC-10, M-15, C-4-20) ; exemple JSON de l'AC-10 (`instalments: null`
  en `quarterly`, règle de la même AC et T-21) ; T-30 (passage d'année à Zurich : 2027-12-31 23:30 UTC = 1er janvier 2028 00:30 à
  Zurich, exact ; `todayInZurich` existe, `local-date.ts:37`) ; M-15 (T-21 rougit à `filingInterestFrom` absent) ; la clause « après
  87-5a » de T-28 et D-5a (b) « même hors `yearly` » sont justes. **M1** (recyclage de la P5, M-16 et T-30) : la moitié « année »
  de M-16 ne rougit que sous un fuseau de l'exécution autre que Zurich ; une mutation qui survit sur le poste de développement
  (Zurich) n'est pas une mutation jouée. Remédié : T-30 impose son fuseau (choix écrit au Change Log à l'étape 0) et M-16 se joue
  sous `TZ=Europe/Zurich` et sous `TZ=UTC`, rouge sous les deux. Propagation : `TZ=UTC`, `getFullYear`, `M-16` regrepés sur la fiche
  entière (aucun autre reste). Statut laissé `drafted` : la passe a rendu un MEDIUM (remédié ; passe suivante requise).
- 2026-12-10 — **Validation P7** (passe ciblée (P7), modèle B, lentille : la remédiation de la P6) : 0 CRITICAL, 0 HIGH, 1 MEDIUM,
  0 LOW avant remédiation. Le MEDIUM est un recyclage de la P6 (M-16 et T-30). **M1** : la P6 exigeait M-16 « rouge sous
  `TZ=Europe/Zurich` et sous `TZ=UTC` », or sous Zurich `new Date().getFullYear()` rend 2028 à 2027-12-31 23:30 UTC (00:30 le
  2028-01-01 à Zurich), comme `todayInZurich` : la moitié « année » survit par construction, l'exigence était inatteignable.
  Remédié : T-30 impose `TZ=UTC` et vérifie son propre fuseau (pas de passage à vide), M-16 sépare ses deux moitiés (date servie :
  tout fuseau ; année : `TZ=UTC` seulement) ; le moyen d'imposer le fuseau (worker à fils ignorant `process.env.TZ`) est renvoyé à
  l'étape 0 du développement. Contrôlé sans finding : la remédiation P6 pour le reste, `todayInZurich` (`local-date.ts:37`), l'absence
  de `TZ` dans `frontend/vite.config.ts`, aucun `%` ni formulaire (décisions du 2026-12-10 sans objet), reprises croisées
  de 87-4 (signature `statut_d_acompte`, `nothing_due`, `instalments` hors `yearly`) déjà appliquées. Propagation : `TZ=`, `getFullYear`,
  `M-16`, `rouge sous` regrepés sur la fiche entière. Statut laissé `drafted` : la passe a rendu un MEDIUM.
- 2026-12-10 — **Validation P8** (passe ciblée (P8), modèle A, lentille : la remédiation de la P7) : 0 CRITICAL, 0 HIGH, 0 MEDIUM,
  2 LOW avant remédiation. Contrôlé sans finding : T-30 sous `TZ=UTC` (à 2027-12-31 23:30 UTC, `getFullYear()` rend 2027 sous UTC,
  2028 à Zurich : la moitié « année » de M-16 rougit ; la moitié « date du jour » rougit sous tout fuseau, `today` servi
  2028-03-02 différant de la date du poste) ; M-16 en deux moitiés, cohérente avec T-30, C-4-6 et AC-14 (1) ; `todayInZurich`
  (`frontend/src/lib/shared/utils/local-date.ts`, fuseau `Europe/Zurich` explicite) ; reprises croisées de 87-4 déjà appliquées ;
  aucun taux en `%`, écran sans formulaire (AC-14 (7)). **L1** : la parenthèse « un worker à fils ne la prend pas en compte »
  pouvait se lire comme visant la configuration du dépôt ; or le pool par défaut de Vitest 4 est `forks` (« resolved.pool ??=
  "forks" » dans la distribution 4.1.12) et `frontend/vite.config.ts` ne fixe pas `pool` : précisé dans T-30. **L2** : la
  vérification `new Date(…).getTimezoneOffset() === 0` laissait l'instant en blanc ; la condition exacte est, sous l'horloge
  fixée, `new Date().getFullYear() === 2027` (le décalage nul en reste une forme suffisante) : T-30 l'écrit. Propagation :
  `getTimezoneOffset`, `worker à fils`, `forks` regrepés sur la fiche entière (l'entrée P7 du Change Log, relevé daté, laissée
  telle quelle). Aucun MEDIUM : statut passé à `ready-for-dev`.
- 2026-12-17 — **Étape 0 du développement : réalignement sur les Epics 104 et 85** (relecture `etape0-relecture-4-5a-5b-6`,
  points vérifiés au code de la branche, tête `ca6d3c0db`). Statut laissé `ready-for-dev`. Appliqués : **H-1** le paiement
  d'une période se juge sur le montant de comparaison de l'Epic 104 (delta pour un rectificatif,
  `paiement_tva.rs:101-113`, `vat_payment.rs:145-179`), non sur `ResumeDuDepot.computed_amount_due` (`depots_tva.rs:640`,
  total de la période) : Contexte, AC-2, AC-4, AC-11 étape 5, C-4-21, T-3, T-28, M-17 neuve ; **M-1** la composition
  `paiement_de_la_periode(FaitsDePaiement)` est retirée : le bloc du détail (`depots_tva.rs:878-902`, `echeance_et_statut`,
  `paiement_tva.rs:176-209`) s'extrait en `paiement_tva::paiement_de_la_version`, appelé par le détail et l'échéancier ;
  `direction` par `sens_du_montant` sur `vat_payment::Direction` (`vat_payment.rs:440-453`) ; `payment.comparison` à la
  forme `ComparaisonRendue` (`paiement_tva.rs:337`) (AC-1, AC-4, T4, Inventaire, Fichiers, C-4-22) ; **M-2** la branche
  « Epic 104 absent » est retirée (`vat_payment.rs:712`, `:761`, `entities/vat_return.rs:81` lus) : AC-1, AC-4, AC-11,
  AC-20 (d), T0, T-1, T-28 obligatoire, Fichiers, Inventaire, D-4b, D-5a (c) ; **M-3** statuts de paiement par
  `vatReturnPaymentStatusLabel`, `vatPaymentStatusTone`, `VatPaymentStatus` et `StatusBadge` (`vat-returns-labels.ts:276-294`,
  `vat-return-status-tone.ts`, `vat-returns.types.ts:146`), aucune clé neuve ; seul le statut d'acompte `expected` est neuf
  (AC-14 (3), AC-17, T-32) ; étendu, par le même motif, aux phrases du retard de paiement du panneau Paiement
  (`vat-returns-payment-overdue-*`, `VatReturnPaymentPanel.svelte:356-376`, C-4-24). LOW : **L-1** lignes recalées (`vat_returns.rs:237`, `:486`, `lib.rs:1550-1575`,
  `services_motif.rs:2845`, `vat_returns.rs:1260`, `depots_tva.rs:584`, `:667`, `:153`, `:1513-1547`,
  `concordance_annuelle.rs:417-446`, `vat_form.rs:179`, et voisines : `:575`, `:611`, `:166`, `:672-680`, `:79`,
  `concordance_annuelle.rs:1009`, `i18n-keys.test.ts:1738`, manuel `:522`, `:687`, `:779`, API `:248-249`, `:3049`) ;
  **L-2** `paymentDue` renommé `paymentDueDate` (comme le détail) et correspondance des noms écrite (AC-4, AC-18, C-4-23) ;
  **L-3** la section du manuel se place après `sec:decompte-tva-payer` (`:761`) et y renvoie (AC-19) ; **L-4**
  `account_type` gardé par l'extraction et rempli par les fixtures (AC-6, T-13, D-85) ; **L-5** ventes au chiffre 221
  (autoliquidation, 85-6b1) écrites dans l'approximation (AC-7, AC-18, D-85). Transverse : `tva4b-k` → `104-k`,
  `epic/tva-4b-comptabiliser` → `epic/104-comptabiliser`, « TVA-4b » → « Epic 104 » hors Change Log. Aucun point écarté.
  Propagation : `paymentDue`, `paiement_de_la_periode`, `FaitsDePaiement`, `ResumeDuDepot`, `D-4b`, `tva4b`, `TVA-4b`,
  `quatre statuts` regrepés sur la fiche (restes légitimes : Change Log, et les mentions qui disent pourquoi
  `ResumeDuDepot` n'est pas lu) et sur 87-5a, 87-5b, 87-6.
- 2026-12-17 — **Étape 0 du développement (recontrôle et LOW de la passe ciblée `87-4-etape0-ciblee-p1`)**, au code de
  la branche `story/87-4-echeancier` (partie de `0594d3f1b`). Lignes relues : `vat_annual.rs:48-55` (constantes),
  `:865-873` (`echeance_de_remise`), `:927-976` (`delai_de`), `:982-1020` (`delais_de_correction`) ; `vat_payment.rs:440-453`
  (`Direction`), `:712-731` (`echeance_du_paiement`), `:733-781` (`StatutPaiement`, `statut_du_paiement`) ; `vat_form.rs`
  (kesh-core) `:280` (`periodes_de_l_annee`), `:300-317` (`bornes_assujetties`), `:319` (`est_provisoire`), `:421-449`
  (`LigneCodeeLue`, `account_type` à `:438`), `:461-469` (`CodeDuFormulaire`), `:72` (`CHIFFRE_EXCLUES`) ;
  `vat_settings.rs:272` (`SEUIL_LIBERATION`), `:313-339` (`Inscription`, `ReglageAnnee`) ; `vat_form.rs` (kesh-db) `:58-91`
  (requête `IN (?, ?)` liée à `Base` et `Tax`), `:94-163` (`LigneBrute::lue`), `:168-187` (`codes_des_lignes`) ;
  `account_balances.rs:109-160` (`balances_as_of`, aucune somme de produits sur un intervalle : T0 (d), `revenue_movement`
  s'écrit) ; `depots_tva.rs:77` (`EXIGENCE_LIRE_DEPOT`), `:153-191` (`StatutDepot`, `statut_de_la_periode`), `:575-611`,
  `:667-725` (`depots_de_l_annee`), `:878-902` (bloc du paiement du détail), `:1513-1547` (`Notice`, `cle_de_la_notice`,
  `notice`) ; `paiement_tva.rs:101-113` (`comparaison_de`), `:176-209` (`echeance_et_statut`), `:337-343`
  (`ComparaisonRendue`), `:358-369` (`comparaison_lue`), `:486-490` (conversion de la proposition) ;
  `concordance_annuelle.rs:279-302` (`exercices_sur`), `:417-450` ; `routes/vat_returns.rs:237-266`, `:486-507` (deux
  copies du jugement de `year`) ; `routes/vat_settings.rs:303-305` (`champ`), `:321-331` (`annee_du_chemin`) ;
  `services/mod.rs:33-80` (R1 à R8) ; `services_motif.rs:1814-1900` (patron), `:2845` (`HANDLERS_MIGRES`) ;
  `formulaire_tva.rs:212-221` (`PeriodeDeLaListe`, `from` à `:216`). Aucun écart de signature avec la fiche ; 87-5a n'a
  pas encore étendu `comparaison_de` (T0 (c)). LOW appliqués : **L-a** `annee_unique` et `annee_du_chemin` dans
  `services/parametres.rs` (Contexte, C-4-25) ; **L-b** `:216` ; **L-c** `notices_de_la_concordance_avec` (`:436-450`) ;
  **L-d** conversion partagée avec `proposition_du_paiement` (AC-4, T4), exigence à `:77` ; **L-e** `direction: null`
  pour un rectificatif non confirmé, comme le panneau (AC-4, C-4-26) ; **L-f** déjà corrigé au fichier d'epic
  (`0594d3f1b`) ; **L-g** tête retirée du Contexte. **Fuseau de T-30 (choisi ici)** : un fichier de test à part,
  `VatCalendarScreen.tz.test.ts`, qui affecte `process.env.TZ = 'UTC'` en tête, avant tout usage de `Date` (pool
  `forks`, défaut de Vitest 4, `vite.config.ts` ne le change pas : Node relit `TZ` à l'affectation) ; le test vérifie
  sa condition (`new Date().getFullYear() === 2027` sous l'horloge fixée).
- 2026-12-17 — **Développement** (`bmad-dev-story`, modèle A) : AC-1 à AC-21 implémentés (détail au Dev Agent Record) ;
  choix neufs C-4-25 (`services/parametres.rs`) et C-4-26 (sens d'un rectificatif non confirmé) ; phrase du retard de
  paiement réunie dans `vatPaymentOverduePhrase` (panneau Paiement et échéancier) ; dix-sept mutations jouées (dix-huit
  passages, M-16 en deux moitiés), toutes rouges ; gates au dernier commit de code : fmt, clippy, nextest complète (9356/9356), front.sh (9546 Vitest), E2E
  partiel. Inventaires de la fiche recomptés : `grep -rn "Days::new(JOURS_DE_REMISE)\|+ 60\|Days::new(60)" crates/*/src`
  ne rend, hors commentaires, que `vat_annual.rs:870` et `vat_payment.rs:725` ; `grep -rn "echeance_et_statut(\|comparaison_de("`
  ne rend, hors définitions et tests, que `paiement_de_la_version` (`paiement_tva.rs:258-259`), `comparaison_lue`
  (`:438`) et le `PUT …/payment` (`routes/vat_returns.rs:1478`). Statut passé à `review`.
- 2026-12-17 — **Remédiation de la revue de code P1** (`87-4-review-p1.md`, 0/0/8/17 ; modèle A). Chaque prémisse
  relue au code avant correction. **M1** : sans exercice, la notice `PERIODICITY_ASSUMED` nomme « l'exercice supposé clos
  au 31.12 » (clé `vat-calendar-fiscal-year-assumed-ref`), plus de place vide ; tests `t23c_…` (API) et
  `periodicite_supposee_sans_exercice_et_periodicite_nommee`. **M2** : la périodicité supposée (celle de l'année, trimestrielle
  sans réglage, comme `delai_de`) est servie (`params.periodicity`) et nommée dans les quatre catalogues
  (`FaitsDeLEcheancier.periodicite_supposee`). **M3** : une année sans jour inscrit n'a ni délai de correction
  (`delais_de_l_echeancier(…, inscrit)`), ni notice `PERIODICITY_ASSUMED`, ni bloc « année non réglée » : l'écran dit
  `vat-calendar-not-registered` et masque les corrections ; pour une société inscrite sans réglage, la notice
  `YEAR_NOT_SET` n'est plus répétée sous le bloc (filtrée à l'écran, servie par l'API). **M4** : angle mort **écrit**
  (doc-comment du module, manuel, API), non compté : le règlement d'une vente en mode reçu écrit une ligne `tax` avec
  `vat_base_amount` pour une base déjà comptée en `BaseDeferred` à la validation ; compter la base déclarée des groupes
  sans base la compterait deux fois (le calcul du formulaire, `vat_form.rs:1594`, ne lit pas les rôles différés et n'a
  pas ce problème). **M5** : T-28 gagne un second rectificatif à delta non nul (8.10), non confirmé → `direction: null`,
  statut et dates égaux au détail ; fixture Vitest alignée (remboursement confirmé d'un côté, rectificatif non confirmé
  au sens `null` et phrase neutre de l'autre). **M6** : capture refaite sur une base sans exercice 2020-2030
  (préréglage `with-company-no-fy`, exercices annuels créés), sans notice de la base de test ; légende récrite sur ce
  que montre l'image. **M7** : E2E indépendante de la date (seules les années Y−1 et Y−2 sont déposées), plus aucune
  assertion sous `if`, capture (d) distincte (la ligne du T1). **M8** : charte lue et appliquée (voir le Dev Agent
  Record). LOW : **L2** acomptes légaux bornés à l'inscription ; **L3** aucun montant pour « Rien à payer » ; **L4**
  chargement suivant grisé (`aria-busy`), « Réessayer » ; **L5** corrections vides dites ; **L6** italien « il limite » ;
  **L7** un mouvement des produits négatif ne fait pas de chiffre ; **L8** `annee_inscrite` calculée une fois ; **L9**
  angle mort des deux lectures écrit (module, API) ; **L10** garde `Drop` de la langue dans T-29 ; **L11** écriture de
  virement des produits écrite en angle mort (manuel, API) ; **L12** seconde condition de `BELOW_THRESHOLD` au manuel ;
  **L13** montant confirmé positif en retard par HTTP (T-28) ; **L14** seconde société réelle (T-20b) ; **L15** rôle
  Comptable (T-26) ; **L16** fait au registre par l'orchestrateur ; **L1** et **L17** hors périmètre (texte d'issue au
  rapport `done/87-4-remed-p1.md`). Note sans finding appliquée : `params.year` de `PERIODICITY_ASSUMED` précisé à l'API.
  Mutations neuves jouées : M-18 (filtre de C-4-26 retiré) → `t28_…` ; M-19 (délais servis à une année non inscrite) →
  `t6_…`, `t23_…` ; M-20 (fin supposée non nommée) → `periodicite_supposee_…`, `t23c_…` ; toutes rouges. Compteur
  `sitesTotal` recompté par la garde : 5545 → 5551. Statut laissé `review`.
- 2026-12-18 — **Remédiation de la revue de code P2** (`87-4-review-p2.md`, 0/0/1/5 ; modèle A). **N1** : la spec E2E
  n'asserte plus le retard du T4 de Y−1 (échéance au 01.03 de Y) : T2 et T3 en retard, T4 « à déposer » ou « en
  retard » ; en-tête de la spec corrigé. **L-a** : l'angle mort M4 précisé au manuel, à l'API et au module — les deux
  cas se distinguent par groupe (`tax_deferred` + `tax` au règlement, `tax` seul pour la vente), non ligne à ligne ;
  lecture non faite (issue proposée). **L-b** : textes d'issue des angles morts M4, L9 et L11 au rapport
  `done/87-4-remed-p2.md`. **L-c** : `marquer_paye` (T-21/T-28) confirme d'abord le montant par `PUT …/payment`, puis
  pose `payment_entry_id` en montant `version`, comme `mark_paid_in_tx`. **L-d** : la colonne Montant ne dit « à payer »
  ou « à recevoir » que si `direction` est servi (rectificatif non confirmé : « montant à confirmer » seul) ; test
  Vitest et mutation M-21 rouge. **L-e** : une année sans aucun jour inscrit le dit, réglée ou non (manuel et écran
  accordés) ; test et mutation M-22 rouge. Gates au dernier commit de code `db594d4b0` : fmt, clippy, nextest ciblée
  98/98 (`vat_calendar_e2e`, tests du module, `textes_coherents`), `front.sh` (Vitest 9554), E2E partiel 31/31.
  `sitesTotal` inchangé (5551, garde verte). Statut laissé `review`.
- 2026-12-18 — **Remédiation de la revue de code P3** (`87-4-review-p3.md`, passe ciblée, 0/0/0/1 ; LOW du périmètre
  touchant la production, corrigé dans la story) : les dates d'une période `not_registered` s'affichent « — » ;
  l'avis `DUE_DATE_UNCONFIRMED` n'est servi que si au moins une période listée est inscrite (et la périodicité
  infra-annuelle). Tests : Vitest (« — » à la place des échéances) et HTTP `t2c_annee_reglee_sans_periode_inscrite` ;
  mutations M-23 (condition de l'avis) et M-24 (dates affichées). Commit `21100cdda`.
- 2026-12-18 — **Revue de la passe P4** (`87-4-review-p4.md`, ciblée, 0/0/0/1) : L-1 appliqué, documentation seule
  (API, manuel, fiche : condition de l'avis « au moins une période listée inscrite et périodicité infra-annuelle », et
  « — » pour les dates d'une période non inscrite).
- 2026-12-18 — **Synthèse de la boucle de revue de code** : P1 complète 0/0/8/17 (modèle A) → P2 complète sur la
  remédiation 0/0/1/5 (modèle B) → P3 ciblée 0/0/0/1 (modèle A) → P4 ciblée 0/0/0/1 (modèle B). Les MEDIUM de la P1
  venaient du développement d'origine ; celui de la P2 (N1, date du T4 dans l'E2E) venait de la remédiation de M7.
  La boucle se clôt sur deux passes sans finding au-dessus de LOW ; les deux derniers LOW sont corrigés (P3 :
  production, relue par la P4 ; P4 : documentation seule). Issues proposées hors périmètre : L1, L17 (P1), M4, L9, L11
  (P2), textes aux rapports `done/87-4-remed-p1.md` et `done/87-4-remed-p2.md`. Statut passé à `done`.
- 2026-12-21 — **Reprise de l'Epic 85 finale : DateInput/NativeSelect** (règle D1 de la charte, #1897). La garde
  `formulaires-inventory.test.ts` de l'Epic 85 refusait le `<select>` brut du sélecteur d'année de
  `VatCalendarScreen.svelte` : il passe à `NativeSelect` (même `id`, `data-testid="vat-calendar-year-select"`,
  `value` et `onchange` ; l'année affichée suit toujours l'adresse). Aucun champ de date sur l'écran. Tests inchangés.
