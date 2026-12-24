# Story 84-5 — La concordance annuelle

Status: done

<!-- Fiche écrite par bmad-create-story le 2026-12-07, en autonomie (mode non interactif), sur `epic/tva-4-depots`
(tête 680a8a9b3 ; le code de `crates/`, `frontend/` et `docs/` y est identique à 3d8c680f0 : Epics 81, 82, la partie
« gels » de l'Epic 88 et 83-1a, 83-1b, 83-2a, 83-4a, 83-5a fusionnés ; 83-2b et 83-5b non développées). Fiches sœurs
lues : 84-1, 84-2, 84-3a, 84-4a, 84-6a ; 84-3b et 84-4b n'existaient pas. Ce que cette story attend de chacune est à la
section « Dépendances » et se recontrôle à la validation et à l'étape 0 (T0). Lignes citées : ce commit. -->

## Story

En tant qu'**assujetti à la TVA qui clôt ses comptes de l'année**,
je veux que Kesh compare, **chiffre par chiffre**, la **dernière version déposée de chaque période** de l'année de TVA
au **grand livre de l'année entière**, me liste les écarts par chiffre et par période, puis me prépare le **seul delta**
en XML `typeOfSubmission = 3` et l'enregistre quand je dis l'avoir déposé,
afin de corriger dans le délai légal (art. 72 LTVA) les erreurs trouvées à la clôture, sans rien déclarer deux fois,
en sachant avant le dépôt qu'**une concordance ne se corrige plus**.

- Epic **84** (« Les décomptes TVA déposés », TVA-4 de la conception), story **84-5** du découpage du kickoff (C-0-6).
  Fichier d'epic : `_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md`, ligne 84-5.
- **Serveur et écran** dans la même story (découpage du kickoff) ; modules : voir § « Modules et taille (règle de
  splitting) ».
- **Aucune migration** (celle de l'epic est 84-1, qui déclare déjà `kind = annual` et `period = 0`).
- **Contrat de l'API** : ajouts (une route de lecture, `kind = annual` admis à `POST /api/v1/vat-returns`, XML type 3
  servi, codes neufs) et **un comportement levé** : le type 3 n'est plus « non servi » dans Kesh (C-5b-4 de l'Epic 83).
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.

## Ce que la conception et le droit demandent (recopié, fait foi pour le développement)

- **Conception § 4**, ligne « Erreur trouvée à la clôture » : « **concordance annuelle**, `typeOfSubmission = 3` :
  comparaison, chiffre par chiffre, de la dernière version déposée de chaque période au grand livre de l'année ;
  corrections datées dans leur période (périodes rouvertes comme ci-dessus) ; seul le **delta** se dépose ; Kesh dit
  avant le dépôt qu'une concordance ne se corrige plus » (art. 72 LTVA ; eCH-0217, ch. 3.1, 7.3). « Ce qui distingue un
  ajustement d'une erreur, c'est la date de l'écriture » : une écriture codée datée d'une période déposée n'est admise
  que si la période est rouverte.
- **Conception § 3.3** (échéancier) : « la date limite des corrections de l'exercice, soit la période qui contient le
  180e jour après la fin de l'exercice (art. 72 al. 1 LTVA), et la finalisation au 240e jour ». Kesh **affiche** ; il ne
  bloque pas.
- **Conception § 5** : `typeOfSubmission` 1, 2 ou 3 ; « l'import des types 2 et 3 n'est confirmé par aucune page de
  l'AFC. Si le portail les refuse, le PDF de Kesh sert de modèle à une saisie manuelle » ; arrondi aux 5 centimes de
  500/510 facultatif ; validation XSD au gate local.
- **Droit** (`droit-tva.md` § 7.1 et 7.3) : le délai court depuis la fin de l'**exercice commercial**, non de la période
  fiscale ; la concordance porte « uniquement les différences constatées (delta) » de l'année ; « rien à déposer si rien
  n'est faux » ; « il n'est pas possible d'apporter de corrections à la concordance annuelle » ; elle porte toujours sur
  la période fiscale (l'année civile, art. 34 al. 2 LTVA) entière ; finalisation à 240 jours ; un rattrapage porte
  intérêt depuis l'échéance de la période d'origine ; le paiement d'une différence porte le motif « J<année> ».
- **Consignes de l'epic** : un décompte déposé ne se réécrit jamais ; signaler, jamais bloquer, sauf certitude ;
  générique (toutes périodicités, années partielles ; aucun nom de code du jeu suisse en dur) ; ordre unique des verrous
  (C-0-8, précisé par C-0-13 : société → `vat_years` → exercices → `vat_returns` → écritures) ; C-0-12 (réouverture
  permise après la concordance, avec avertissement) ; C-0-14 (période rouverte admise, sort au dépôt dit ici) ;
  C-0-16 (au dépôt de la concordance, les périodes encore rouvertes repassent `filed`).

## Contexte au code (relevé à 680a8a9b3)

- **Le calcul du formulaire** (83-1a/83-1b) — `crates/kesh-core/src/accounting/vat_form.rs` :
  `calculer_formulaire(&EntreeFormulaire) -> FormulaireTva` (`:949`), pur ; `EntreeFormulaire` (`:490`) porte une
  `periode: PeriodeCalendaire` quelconque (`:259`, `numero`, `du`, `au`) ; `PeriodeDuFormulaire.number` vient de
  `e.periode.numero` (`:1108`), rien d'autre dans le calcul ne lit le numéro (grep `numero` : `:261`, `:287-294`,
  `:1108`) — **une période annuelle (`numero = 0`, 1er janvier – 31 décembre) se calcule donc par la même fonction**.
  Les groupes base ↔ TVA sont par `(entry_id, vat_group)` (`ventes_anciennes_des_groupes`, `:1519`) : une écriture a une
  seule date, un groupe ne chevauche jamais deux périodes ; les chiffres sont des sommes de contributions de lignes :
  Σ des formulaires des périodes = formulaire de l'année, à vérifier par test (AC-6). `periode(year, periodicity, n)`
  (`:287`) refuse `n = 0` ; `periodes_de_l_annee` (`:280`) ; `bornes_assujetties(&PeriodeCalendaire, &[Inscription])`
  (`:300`) ; `est_provisoire(fin, aujourd_hui)` = `fin >= aujourd_hui` (`:319`) ; `motif_d_indisponibilite` (`:398`) ;
  `CHIFFRES_DU_FORMULAIRE` (`:109`) ; `FormulaireTva` (`:810`).
- **Le service du formulaire** — `crates/kesh-api/src/services/formulaire_tva.rs` : `reglage_et_inscriptions`
  (`:46`, refus `year_not_set`), `periode_du_chemin` (`:91`), `formulaire_tva_et_entree_sur(conn, acces,
  aujourd_hui, year, period: &str)` (`:112` ; lit `lignes_codees_suisses(du, au)`, `codes_des_lignes`,
  `taux_des_lignes`, `historique_des_taux` puis `calculer_formulaire`), `formulaire_tva_et_entree` (`:150`, instantané de
  lecture `ReadSnapshot`), `periodes_de_l_annee_tva` (`:216`), `inscriptions_suisses` (`:262`),
  `numero_tva_a_la_date` (`:277`). Refus `AppError::VatFormUnavailable` (`errors.rs:1059`, rendu `:4905`).
- **La crate XML** — `crates/kesh-vat/src/model.rs:65-81` `SubmissionType::{FirstFiling, Corrective,
  AnnualReconciliation}`, `code()` 1/2/3 ; `checks.rs:68` `PERIOD_MONTHS_ANNUAL_RECONCILIATION = 12`, contrôle
  TVA-0003 de la durée (`:534-540`, **avertissement**, non refus) pour le type 3 ; montants signés (`Amount(i64)`,
  `amount.rs:23` ; borne de quinze chiffres en valeur absolue, `checks.rs:314`) : un delta négatif s'écrit. TVA-0005
  (`:363`, linéaire : tient pour un delta). **Aucun refus du type 3 dans la crate** : le refus de C-5b-4 est dans la
  route XML du grand livre de 83-5b (`services/vat_xml.rs`, non encore sur la branche).
- **Les réglages et inscriptions** — `kesh-db/src/repositories/vat_settings.rs` : `load_for_company_on`
  (`:67`, inscriptions et années sur une connexion), `year_has_filed_period` (`:161` ; aujourd'hui un témoin qui rend
  `Ok(false)`, `:169` ; branchée par 84-1, compte `annual`, C-1-16). `VatYear::reglage()` (`entities/vat_settings.rs:81`).
- **Les exercices** — `entities/fiscal_year.rs:104` `FiscalYear { start_date, end_date, status, name }` ;
  `repositories/fiscal_years.rs:1293` `list_by_company(pool, company_id)` (pool seulement ; suffisant : les délais sont
  un signal, lus hors transaction, C-5-9).
- **Le patron des routes statiques à côté d'un `{id}`** : `/api/v1/vat-codes/swiss-set` et `/api/v1/vat-codes/{id}`
  (`lib.rs:370-375`, axum 0.8, `matchit 0.8.4`) — une route `…/vat-returns/annual-reconciliation` cohabite avec
  `…/vat-returns/{id}`.
- **Gel** — `crates/kesh-core/src/accounting/freezes.rs` (au code relevé : `Gel::VatReturnFiled`, `:190` ;
  `GelFacts.vat_returns_filed`, `:461-473`) : branché par 84-2, qui remplace `Gel::VatReturnFiled` par
  `Gel::VatReturnFrozen { vat_return_id, period_start, period_end }` et `Gel::VatPeriodFiled { vat_return_id,
  period_start, period_end, lignes_codees }`, porte `GelFacts.vat_returns_filed: Vec<FiledVatReturn>` (`FiledVatReturn
  { id, period_start, period_end, annual, filed_at }`) et lit les faits par `filed_freeze_facts_in_tx` ; il lit **tous
  les genres** de décompte `filed`, concordance comprise (84-2 C-2-8, Q-2-5) — cette story n'y touche pas.
- **Écran** — aucune page de TVA au code (`frontend/src/routes/(app)/` n'a pas de `vat/`) : la page `/vat`
  (`VatFormScreen.svelte`, `lib/features/vat-form/`) est de 83-2b, la liste des décomptes de l'année et les composants
  de dépôt de 84-3b. Dialogue : `frontend/src/lib/components/ui/dialog/`. Lien d'écriture :
  `lib/shared/navigation/EntryLink.svelte` (83-2b le réemploie).
- **Manuel** — `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:521` (`\subsection{Décompte TVA}`,
  `sec:decompte-tva`). **API** — `docs/api-external.md:246` (ressource « Décompte de TVA »), `:2348` (note ¹ᵉ),
  `:2580` (`VAT_FORM_UNAVAILABLE`).

## Le modèle de la concordance (décisions structurantes)

```
Année de TVA Y, périodes requises p1…pn (celles qu'une inscription couvre au moins un jour)

S_p  = instantané de la DERNIÈRE VERSION DÉPOSÉE de p : statut `filed` ou `reopened` (jamais `superseded`, jamais
       `draft`) — `find_current_for_period` de 84-1
F_p  = formulaire du grand livre de p, maintenant
F_Y  = formulaire du grand livre de l'année entière (période `numero = 0`, 1.1–31.12, bornes assujetties), même calcul

delta de l'année  D   = F_Y − Σ S_p      (chiffres, lignes par taux, impôt dû, impôt préalable)
delta par période D_p = F_p − S_p        (affiché ; Σ D_p = D, contrôlé, AC-6)
lignes du delta   L   = lignes du grand livre − lignes des S_p, agrégées par (écriture, compte, code, rôle, chiffre,
                        taux) — signées (AC-5.3)
500/510 de D          = (impôt dû de D) − (impôt préalable de D), arrondi aux 5 ct si choisi — jamais un delta
                        d'arrondis
chiffres 500 et 510   d'un delta (de l'année ou d'une période) = `max(payable, 0)` et `max(−payable, 0)` du delta
                        (fonction `chiffres_de_solde`, AC-5.5) — **jamais** la différence des chiffres 500/510 des
                        formulaires : ces deux chiffres ne sont pas additifs (`vat_form.rs:1069-1070`, `payable.max(0)`
                        et `(−payable).max(0)`) ; un impôt dû en T1 et un remboursement en T2 donnent deux chiffres
                        non nuls dont la différence n'est pas le solde de l'année
```

- La concordance est un `vat_returns` `kind = annual`, `period = 0`, `revision = 1`, `period_start`/`period_end` =
  1er janvier / 31 décembre de Y (bornes **calendaires**, C-1-6 ; ce que 84-2 attend pour geler toute l'année), bornes
  assujetties dans l'instantané. Son instantané (`InstantaneDecompte` de 84-1) **porte le delta** : `figures`,
  `suppliesPerRate`, `acquisitions`, `totals` = D ; ses `vat_return_lines` = L. Le XML de l'instantané (84-3a, chemin
  commun) est donc, sans autre conversion, le delta en type 3.
- **Les corrections** suivent la conception § 4 : l'erreur se corrige **à sa date, dans sa période rouverte**
  (réouverture de 84-4a) ; elle entre dans F_p et donc dans D. La période rouverte n'a pas besoin de rectificatif : la
  concordance déclare son delta (C-5-3, Q-5-1). Une écriture correctrice datée d'une période ouverte (C-0-7) entre dans
  le décompte de cette période, non dans la concordance.
- **Après le dépôt** (règle **C-0-12** de l'orchestrateur, qui remplace la consigne « plus aucune réouverture ») : la
  concordance déposée **ne se corrige plus** — aucun rectificatif d'une concordance, aucune seconde concordance de
  l'année ; elle gèle ce qu'elle compte (84-2 : bornes de l'année, lignes L), **sauf** sur les dates d'une période dont
  la version courante est `reopened` **avec `reopened_at > filed_at` de la concordance** (règle de 84-2, Q-2-5, C-2-8 :
  elle vit dans la conversion des faits de 84-2, nulle part ici ; C-0-12 : « le gel tenu par une concordance … se lève
  comme les autres par la réouverture de la période concernée »). Sous C-0-16, aucune période ne reste rouverte au
  dépôt : toute période `reopened` après lui l'a été après lui, et la borne temporelle de 84-2 la dégèle. La
  **réouverture d'une période** de l'année **reste permise, avec un avertissement** (AC-15) : le rectificatif qui
  suivrait est signalé comme pouvant recouper ce que la concordance a déjà déclaré pour cette période (84-4a AC-6).
- **Le sort des périodes encore rouvertes au dépôt de la concordance (C-0-14, C-0-16).** Dans la transaction du
  dépôt, elles **repassent `filed`** : séquence `lock_for_filing_in_tx` (84-1 ; rang 4 = **toutes** les versions de
  l'année pour un `annual`, arbitrage A1) → contrôles → `mark_filed_in_tx` → `mark_reopened_refiled_in_tx(tx,
  company_id, year, annual_id)` (84-1, transition `Reopened → Filed`, la quatrième de 84-1, admise seulement au dépôt
  d'une concordance). `reopened_at`, `reopened_by` et `reopen_reason` restent (historique, et borne de 84-2). Leurs
  corrections sont **déclarées par la concordance**, qui fige pour chacune le delta déclaré D_p (`annual.basis`) ;
  l'audit `vat_return.filed` de la concordance liste les versions regelées (`refiled_return_ids: [{ return_id,
  period, revision, reopened_at, reopen_reason }]`, C-0-17). La période regelée est **gelée** comme après un rectificatif (sa version courante est `filed`). Kesh le dit
  **à la création et au dépôt** (notice `PERIOD_REOPENED`, avec D_p — au dépôt, celui de l'instantané déposé, AC-12.5 : « ces périodes rouvertes sont regelées au dépôt
  de la concordance ; leurs corrections sont déclarées par elle »). Une erreur trouvée ensuite se corrige en rouvrant
  **de nouveau** la période (C-0-12, 84-4a) : `reopened_at > filed_at` de la concordance, donc la concordance ne la
  gèle plus (84-2) ; son rectificatif porte la notice `ANNUAL_RECONCILIATION_FILED` avec `declaredDelta` = D_p
  (AC-15), de sorte que l'utilisateur sache, chiffre par chiffre, ce qu'un rectificatif pourrait compter deux fois.
  Le contenu du XML de type 2 reste la période entière (substitution, 84-4a) : le retrancher relève de la question
  Q-5-6.

## Critères d'acceptation

### A. Le calcul (kesh-core, pur)

**AC-1 — Module `crates/kesh-core/src/accounting/vat_annual.rs`** (tests dans `vat_annual_tests.rs`, patron
`vat_form.rs` / `vat_form_tests.rs`), déclaré dans `accounting/mod.rs`. Aucune I/O, aucune horloge lue (la date du
jour est un argument). Il réemploie, sans les recopier : `periodes_de_l_annee`, `bornes_assujetties`,
`motif_d_indisponibilite`, `calculer_formulaire` (83-1a) ; `InstantaneDecompte`, `LigneInstantanee`,
`instantane_du_formulaire` (84-1) ; `delta_entre_instantanes(precedent, courant) -> DeltaDecompte` de 84-4a (AC-11 et
C-4a-13 de 84-4a, nom fixé ; la seule fonction de delta par chiffre de l'epic). Types propres au module (définis ici,
`Serialize` quand ils sortent par l'API) : `ExerciceResume { id, name, start, end }` ; `VersionResume { id, period, kind,
revision, status }` ; `BaseDePeriode { periode: PeriodeCalendaire, version: VersionResume, instantane:
InstantaneDecompte, lignes: Vec<LigneInstantanee>, grand_livre: InstantaneDecompte /* F_p converti */ }`.

**AC-2 — La période annuelle.** `periode_de_l_annee(year) -> PeriodeCalendaire` (`numero = 0`, 1er janvier,
31 décembre) ; `periodes_requises(reglage, inscriptions) -> Vec<PeriodeCalendaire>` = les périodes de
`periodes_de_l_annee(year, periodicity)` dont `bornes_assujetties` n'est pas `None`. Tests : année entière, inscription
qui commence le 15 mai en trimestriel (T1 exclu, T2 à T4 requis, bornes assujetties de l'année du 15 mai au 31
décembre), inscription qui finit le 30 septembre, inscription à trou (T2 sans aucun jour couvert : exclu), mensuel,
semestriel, annuel (une seule période requise).

**AC-3 — L'entrée d'une période tirée de celle de l'année.** `entree_de_la_periode(&EntreeFormulaire,
&PeriodeCalendaire) -> EntreeFormulaire` : même réglage, mêmes inscriptions, codes, taux et historique ; `lignes`
filtrées sur `du <= entry_date <= au`, dans l'ordre. Une seule lecture du grand livre pour l'année (AC-9) donne ainsi
F_Y et chaque F_p. Test e2e (AC-17 (b)) : F_p ainsi calculé égale `GET …/vat-periods/{year}/{p}/form` pour chaque
période, à la même horloge.

**AC-4 — L'état de préparation**, fonction pure `preparation(requises, versions: &[VersionResume], annual:
Option<VersionResume>) -> Preparation` (`VersionResume` : `id, period, kind, revision, status`), qui rend :
- `bases` : pour chaque période requise, la version de base (`filed` ou `reopened`, la plus haute révision non
  `superseded`), ou rien ;
- `blocking` : liste fermée (testée) `period_not_filed` (périodes requises sans base), `period_draft_pending`
  (périodes requises qui portent un brouillon, `initial` ou `correction`, avec son id), `annual_draft_exists`,
  `annual_filed` ;
- `reopened` : les périodes dont la base est `reopened`.
Une version d'une période **non requise** (déposée avant une fin d'inscription, par exemple) n'entre pas dans les
bases et produit la notice `PERIOD_OUTSIDE_REGISTRATION` (AC-8). Test de table de chaque cas et de leurs combinaisons ;
`superseded` + `filed` → base = la `filed` ; `reopened` seule → base = la `reopened`.

**AC-5 — Le delta de l'année et ses lignes.**
1. `somme_des_instantanes(&[&InstantaneDecompte]) -> InstantaneDecompte` (chiffres, lignes par taux par clé
   `(chiffre, catégorie, taux)`, totaux `taxDue`, `inputTax`, `acquisitionBase`, `acquisitionTax` ; montants `Decimal`
   exacts) ;
2. `instantane_de_la_concordance(f_annee: &InstantaneDecompte, bases: &[BaseDePeriode], round_5ct: bool) ->
   InstantaneDecompte` : période `{ year, number: 0, periodicity, calendrier 1.1–31.12, bornes assujetties de l'année,
   provisional: false }`, `method`, `consideration`, `roundPayableTo5ct = round_5ct` ; `figures`, `suppliesPerRate`,
   `acquisitions` = `f_annee − Σ bases` par `delta_entre_instantanes` de 84-4a (`somme_des_instantanes` en
   `precedent`, `f_annee` en `courant` ; `previous` → `filed`, `current` → `ledger`), **sauf les chiffres 500 et 510**,
   posés par `chiffres_de_solde(payable)` (item 5) ; une ligne par taux dont base **et** impôt
   sont nuls est retirée ; `totals.taxDue`, `inputTax`, `acquisitionBase`, `acquisitionTax` = deltas ; `payable =
   taxDue − inputTax` ; `payableRounded` = `payable` arrondi aux 5 ct en faveur de l'assujetti si `round_5ct` (la
   fonction d'arrondi de 83-1a, réemployée), sinon `payable` — **jamais** la différence des `payableRounded` des
   versions (C-5-6) ; `warnings` = ceux de `f_annee` (un avertissement bloquant du grand livre bloque la concordance
   comme un dépôt, 84-3a C-3a-2) ; `corrections`, `nonDeductible` = ceux de `f_annee` filtrés sur les écritures des
   lignes du delta ; champ neuf `annual` (AC-5.4) ; l'en-tête figé `header` (84-3a C-3a-20 : UID, nom, instant de
   génération, texte du 280) n'est **pas** calculé ici (fonction pure) : il est calculé par
   `entete_fige_de_la_societe` de 84-3a (cinq arguments, C-3a-22 ; ceux de la concordance : AC-11 étape 8, C-5-20) et posé dans l'instantané avant `enregistrer_brouillon_in_tx` (AC-11 étape 8),
   comme pour tout décompte ;
3. `lignes_du_delta(grand_livre: &[LigneInstantanee], deposees: &[LigneInstantanee]) -> Vec<LigneInstantanee>` : clé
   d'agrégation `(journal_entry_id, account_id, vat_code_id, vat_role, form_box, rate)` — **jamais**
   `journal_entry_line_id`, qui est informatif (84-1 : un `PUT` d'attributs permis sur une écriture déposée remplace
   ses lignes, d'où de nouveaux identifiants à montants égaux ; une clé par ligne ferait naître une paire de lignes
   opposées dans une période déposée et non rouverte, et casserait la propriété (b)) ; chaque côté est d'abord sommé
   par clé ; pour chaque clé de l'union, `line_amount`, `amount`, `base_amount` = grand livre − déposée (0 d'un côté
   absent) ; **clé dont `amount` et `base_amount` ont une différence nulle → omise** (`line_amount` est informatif,
   84-1 : il se répète sur chaque ligne d'instantané d'une même ligne d'écriture ; une ligne sans contribution,
   `form_box = None`, n'a que des montants nuls et n'entre jamais dans le delta : elle n'a rien à déclarer) ; colonnes
   descriptives (`journal_entry_line_id`,
   `entry_date`, `entry_number`, `account_number`, `vat_code`, `rate_category` — celle-ci lue par `VAT_RATE_FROZEN`,
   84-2) prises de la première ligne du grand livre pour la clé si
   elle y est, sinon de la déposée ; ordre de 84-1 (date, numéro, ligne, chiffre, taux décroissant) ;
4. `InstantaneDecompte.annual: Option<BaseDeLaConcordance>` (`#[serde(default, skip_serializing_if =
   "Option::is_none")]`, `format` inchangé à `1` tant qu'aucun décompte n'est publié — règle de 84-1), qui fige **à la création du brouillon** (un
instantané ne se réécrit pas : le dépôt ne le touche pas) :
   `basis: [{ period, periodFrom, periodTill, returnId, revision, status, figures: [{ box, filed, ledger, delta }],
   totals: { taxDue, inputTax, payable } }]` (une entrée par période requise : le delta par période D_p, chiffres non
   nuls seulement), `reopenedPeriods`. `None` pour `initial` et `correction`.
5. `chiffres_de_solde(payable: Decimal) -> (Decimal /* 500 */, Decimal /* 510 */)` = `(max(payable, 0), max(−payable,
   0))` : seule écriture de la règle de § « Le modèle » pour un **delta** ; employée par `instantane_de_la_concordance`
   (D) et pour chaque D_p (`annual.basis[].figures`, AC-10 `periods[].figures`). Les lignes 500 et 510 du tableau de
   l'AC-10 prennent `filed` = `chiffres_de_solde(Σ payable des bases)`, `ledger` = `chiffres_de_solde(payable de F_Y)`
   et `delta` = `chiffres_de_solde(Δ payable)` : le delta n'est **pas** `ledger − filed` sur ces deux lignes (le solde
   se lit à `totals.payable`).
6. `delta_declare_de_la_periode(annual: &BaseDeLaConcordance, period: u32) -> Vec<MontantDeclare>` (`MontantDeclare
   { box, amount }`, camelCase) : les chiffres non nuls du delta D_p de `basis` pour la période, vide si la période
   n'y figure pas *(validation P3)*. **Seule** source du `declaredDelta` de l'epic : la notice `PERIOD_REOPENED` du
   dépôt (AC-12.5) et la notice `ANNUAL_RECONCILIATION_FILED` de 84-4a (AC-15) l'appellent sur l'instantané de la
   concordance ; aucun site ne relit `basis` à la main. Test : période présente avec delta, présente sans delta,
   absente.
7. `modifiee_depuis_la_concordance(basis: &BaseDeLaConcordance, courante: &VersionResume, reopened_at:
   Option<NaiveDateTime>, filed_at: NaiveDateTime, period: u32) -> bool` *(validation P4, C-5-21)* : règle de
   `changedSinceAnnual` ; table : inchangée, regelée au dépôt (statut `filed` contre `reopened` compté),
   rouverte depuis (`reopened_at > filed_at`), rouverte avant le dépôt puis regelée, rectifiée depuis.
Tests de propriété (générateur `vat_form_generateur`, feature `test-support`, 83-1a) : (a) `F_Y` calculé sur
l'entrée de l'année égale `somme_des_instantanes(instantanés des F_p)` sur chaque chiffre **hors 500 et 510** (non
additifs, § « Le modèle »), ligne par taux et total `taxDue`, `inputTax`, `payable`, `acquisitionBase`,
`acquisitionTax` (hors `payableRounded` et `warnings`) ; un cas écrit : T1 à payer et T2 à rembourser, 500 et 510 de
l'année calculés par `chiffres_de_solde` du `payable` de l'année et différents des sommes des 500 et 510 des périodes ;
(b) si chaque base égale l'instantané de son F_p, le delta est nul partout et `lignes_du_delta` est
vide, y compris quand une écriture d'une période déposée a reçu un `PUT` d'attributs permis qui a renouvelé ses
lignes (identifiants changés, montants égaux) ; (c) pour chaque chiffre fixe (sans taux) hors 289/299/500/510, Σ(`amount` + `base_amount`) des lignes du delta
de ce chiffre égale le delta du chiffre ; pour chaque (chiffre, taux), Σ des bases et des impôts des lignes du delta
égalent la ligne par taux du delta ; (d) `payable = taxDue − inputTax` exactement ; avec deux périodes déposées
arrondies aux 5 ct, un grand livre inchangé donne `payable = 0` (pas de delta d'arrondi). Cas écrits : une vente
ajoutée dans un T2 rouvert ; une vente supprimée ; une ligne recodée d'un taux à un autre (deux lignes du delta, signes
opposés) ; une ligne au montant changé de 0,0001 ; un avoir (235) ajouté ; une acquisition corrigée ; un recodage entre deux codes de même chiffre et de même taux (deux
lignes opposées, delta nul, `NO_DIFFERENCE`) ; une ligne sans contribution ajoutée (aucune ligne du delta).

**AC-6 — Σ des deltas par période = delta de l'année.** `ecart_de_ventilation(&InstantaneDecompte /* D */, &[BaseDePeriode])
-> Vec<u16>` rend les chiffres où Σ D_p ≠ D (attendu : vide ; voir AC-5 (a)) — **hors 500 et 510**, non additifs : le
solde se contrôle par `Σ payable des D_p = payable de D` (un chiffre `500` ou `510` rendu pour cause de solde en
désaccord). Non vide en production → notice
`PERIOD_SPLIT_MISMATCH` (AC-8), jamais un refus (le delta de l'année fait foi, comme le dit la conception :
« au grand livre de l'année »).

**AC-7 — Les délais de l'art. 72 LTVA.** `delais_de_correction(exercices: &[ExerciceResume], year, periodicite_suivante:
Option<VatPeriodicity>, periodicite_de_l_annee: VatPeriodicity, aujourd_hui) -> Vec<DelaiDeCorrection>` ; pour chaque
exercice qui chevauche l'année civile Y (`start <= 31.12.Y` et `end >= 1.1.Y`), par fin croissante :
`{ fiscalYearId, fiscalYearName, fiscalYearEnd, correctionDay = fin + 180 jours, deadlinePeriod: { year, period, from,
till } (la période de l'année de TVA du jour 180 qui le contient, selon la périodicité de cette année si elle est
réglée, sinon celle de Y avec periodicityAssumed: true), filingDue = échéance de remise de cette période (60 jours
après sa fin, art. 71 LTVA ; pour la périodicité **annuelle**, le dernier jour de février de l'année qui suit, page AFC
« Décompte annuel », droit-tva § 3.2 — une seule fonction pure `echeance_de_remise(periode, periodicite)`), finalizedOn =
fin + 240 jours, finalized: bool, deadlinePassed: bool, status: "open" | "finalized" | "deadline_passed" }`.
`finalized` = `aujourd_hui > finalizedOn` ; `deadlinePassed` = `aujourd_hui > filingDue` ; `status` = `deadline_passed`
si `deadlinePassed`, sinon `finalized` si `finalized`, sinon `open`. ⚠️ Les deux bornes ne sont pas ordonnées d'office :
en mensuel, trimestriel et semestriel, la période du jour 180 finit au plus tôt ce jour-là, donc `filingDue >=
finalizedOn` et l'état passe par `finalized` (l'AFC tient l'année pour finalisée, la correction reste possible dans le
décompte de la période du jour 180 jusqu'à `filingDue`) ; en annuel, `filingDue` (fin février) peut précéder
`finalizedOn` et l'état passe alors d'`open` à `deadline_passed`. Aucun exercice ne chevauche Y → un seul délai
calculé sur la fin de l'année civile, `fiscalYearId: null`, `assumedFiscalYearEnd: true`. « 180e jour qui suit la
fin » = fin + 180 jours (le jour suivant la fin est le jour 1). Tests : exercice civil 2026 → jour 180 = 2027-06-29,
période T2 2027 en trimestriel (dépôt dû le 2027-08-29), jour 240 = 2027-08-28 : `open` le 2027-08-28, `finalized` le
2027-08-29, `deadline_passed` le 2027-08-30 ; exercice juillet–juin (deux exercices chevauchent Y, deux délais, le plus
proche d'abord) ; année bissextile ; mensuel ; annuel (échéance fin février, y compris un 29 février) ; année suivante
non réglée ; pour chaque borne (`finalizedOn`, `filingDue`), le statut la veille, le jour même et le lendemain.
**Aucun de ces délais ne bloque** (AC-11, AC-12).

**AC-8 — Les notices** (liste fermée testée, `[{ code, params }]`, messages traduits) :
`PERIOD_REOPENED` (`params: { periods: [{ period, declaredDelta }] }`) — voir ci-dessous ; `FISCAL_YEAR_OPEN` (`{ fiscalYearName }`) — un exercice qui chevauche Y n'est pas clos : la
concordance s'établit après la clôture des comptes ; `CORRECTION_DEADLINE_PASSED` (`{ filingDue }`) ;
`PERIOD_FINALIZED` (`{ finalizedOn }`) — l'AFC tient l'année pour finalisée (émise dès `finalized`, même si
`filingDue` n'est pas passé) ; `PERIOD_SPLIT_MISMATCH` (`{ boxes }`) ;
`PERIOD_OUTSIDE_REGISTRATION` (`{ periods }`) ; `PORTAL_IMPORT_UNCONFIRMED` (toujours présente : l'import du type 3 n'est
confirmé par aucune page de l'AFC ; si le portail le refuse, le **tableau des différences** de la section, colonne
*Différence*, sert de modèle à une saisie manuelle — le PDF du formulaire d'une période ne porte pas le delta, et la
concordance n'a pas de PDF propre, C-5-18) ; `NO_DIFFERENCE` (le delta est nul : rien à
déposer, AC-11 — « nul » = tous les chiffres, toutes les lignes par taux et tous les totaux du delta à zéro ; les lignes du delta,
qui par construction (AC-5.3) ont un `amount` ou un `base_amount` non nul, ne peuvent se compenser que si deux clés
s'annulent chiffre par chiffre — un recodage entre deux codes de même chiffre et de même taux, qui ne change rien à
déclarer : le delta est alors nul et la notice dit que les lignes ne changent aucun chiffre). Une fonction pure `notices(…)` les rend dans cet ordre. `PERIOD_REOPENED` porte, par période,
`declaredDelta` (chiffres non nuls de D_p, `[{ box, amount }]`) et dit, à la création comme au dépôt : « ces périodes
rouvertes sont regelées au dépôt de la concordance ; leurs corrections sont déclarées par elle » (C-0-14, C-0-16) —
jamais « ne recevront plus de rectificatif » (C-0-12 : une période regelée se rouvre de nouveau).

### B. Le serveur (kesh-api)

**AC-9 — Une seule fonction de service qui calcule la concordance.** `services/concordance_annuelle.rs` (neuf) :
`concordance_annuelle_sur(conn: &mut MySqlConnection, acces: &ContexteAcces, aujourd_hui, year, round_5ct: bool) ->
Result<ConcordanceCalculee, AppError>` (`ConcordanceCalculee { reglage, annee: InstantaneDecompte /* F_Y */, bases:
Vec<BaseDePeriode>, preparation: Preparation, instantane: InstantaneDecompte /* D */, lignes: Vec<LigneInstantanee>,
notices }`), appelée par la lecture (AC-10), la création (AC-11) et le recalcul du dépôt
(AC-12) — **aucun second chemin**. `round_5ct` est passé à `instantane_de_la_concordance` : la lecture passe celui du
réglage de l'année (`reglage.round_payable_to_5ct`), la création celui du corps (ou le défaut de 84-3a), le recalcul
du dépôt **celui de l'instantané** (`roundPayableTo5ct` du brouillon, patron `avec_arrondi` de 84-3a C-3a-9) — sans
quoi un arrondi différent ferait naître un faux périmé sur `payableRounded` *(validation P3)*. Ordre : `EXIGENCES_FORMULAIRE_TVA.affichage` et `EXIGENCE_LIRE_DEPOT` (84-3a) ;
`reglage_et_inscriptions` (`year_not_set`) ; `motif_d_indisponibilite(reglage, periode_de_l_annee, inscriptions)`
(`409 VAT_FORM_UNAVAILABLE`, mêmes `reason` que `…/form` : `not_registered`, `method_not_served`,
`consideration_not_served`) ; **une** lecture du grand livre de l'année (`lignes_codees_suisses(1.1, 31.12)`, codes,
taux, historique) → `EntreeFormulaire` de l'année → F_Y, puis chaque F_p par `entree_de_la_periode` ; les versions de
l'année (84-1 `list_by_year` sur la même connexion) et les lignes de chaque base (`list_lines`) ; `preparation`,
`instantane_de_la_concordance`, `lignes_du_delta`, `notices`. Pour cela, `formulaire_tva.rs` **extrait** de
`formulaire_tva_et_entree_sur` (`:112`) une fonction privée qui lit et calcule pour une `PeriodeCalendaire` donnée ; les
deux appelants (période, année) la partagent ; `formulaire_tva_et_entree_sur` garde son contrat et ses tests (D-8).
Les délais (AC-7) se lisent par `fiscal_years::list_by_company` (pool) et `load_for_company_on` (année Y + 1), hors
du calcul figé (C-5-9).

**AC-10 — `GET /api/v1/vat-returns/annual-reconciliation?year=Y`** (lecture ; `authenticated_routes`, tous rôles,
clés `read` admises, comme `…/form` ; société de la session). `year` obligatoire et jugée par `annee_du_chemin`
(`400`). Sur un instantané de lecture (`ReadSnapshot`, patron `formulaire_tva_et_entree`). Réponse `200` :
`{ year, from, till, method, periodicity, consideration, roundPayableTo5ct, ready, provisional, blocking: [{ code,
params }], notices: [...], deadlines: [...], annual: { draftId, filedId, filedAt } | null, figures: [{ box, filed,
ledger, delta }] (ordre de CHIFFRES_DU_FORMULAIRE, tous les chiffres ; lignes 500 et 510 selon AC-5.5), suppliesPerRate, acquisitions (clé chiffre,
catégorie, taux ; filed, ledger, delta de la base et de l'impôt), totals: { taxDue, inputTax, payable, payableRounded }
(chacun filed, ledger, delta ; payableRounded du delta seul), periods: [{ period, from, till, required, filing:
{ status, currentReturnId, revision, filedAt, draftId } (forme et statuts de `periods[].filing` de `GET /?year=` de
84-3a, réemployée telle quelle ; `draftId` donne le lien du brouillon en attente), figures: [{ box, filed, ledger,
delta }] (non nuls), linesDelta }],
lines: [lignes du delta, forme de GET /{id}/lines] }`. `blocking` reprend `preparation` et ajoute `year_not_ended`
quand `est_provisoire(fin assujettie de l'année, aujourd'hui)` (le dernier jour assujetti n'est pas passé) ;
`provisional = year_not_ended || period_not_filed` (le delta affiché compte alors une période absente pour zéro, ce que
le texte dit) ; `ready = blocking vide && !NO_DIFFERENCE`. Une année dont la concordance est **déposée** rend la
comparaison du moment et `annual.filedId` (lecture d'archive : le delta figé se lit par `GET /{id}`) ; la comparaison
du moment compte encore, dans sa colonne `delta`, ce que la concordance a déjà déclaré — la lire seule ferait prendre un
écart déclaré pour un écart ouvert. D'où, **quand `annual.filedId` est posé** *(validation P3, C-5-17)* : chaque
élément de `figures` et `totals.payable` portent `declared` (le delta du chiffre, ou du solde, de l'instantané de la
concordance déposée ; `null` sans concordance déposée), et chaque élément de `periods` porte `declaredDelta`
(`delta_declare_de_la_periode`, AC-5.6) et `changedSinceAnnual` (booléen, règle de C-5-21 : la version courante de la
période n'est plus celle que `annual.basis` a comptée — `(returnId, revision)` différents, rectificatif déposé depuis —,
**ou** elle est `reopened` avec `reopened_at` postérieur à `annual.filedAt`, réouverture depuis la concordance ; son
rectificatif reprend la période entière, Q-5-6). Kesh ne soustrait rien (une soustraction supposerait tranchée la question Q-5-6) ; l'écran
montre les deux colonnes et le dit. Lecture sans
trace (comme `GET …/form`). Tests e2e : année trimestrielle T1–T4 déposées sans écart (`NO_DIFFERENCE`, `ready:
false`) ; vente ajoutée dans T2 rouvert (delta au chiffre 200, ligne par taux, impôt dû, `PERIOD_REOPENED`, une ligne
du delta) ; T3 absent (`period_not_filed`, `provisional`) ; T4 avec un brouillon rectificatif (`period_draft_pending`
avec son id) ; année en cours (`year_not_ended`) ; année en TDFN (`409 VAT_FORM_UNAVAILABLE` `method_not_served`, même
corps que `…/form`) ; année non réglée (`409`, `year_not_set`) ; `year` absent ou illisible (`400`) ; Consultation et
clé `read` → `200` ; concordance déposée : `figures[].declared` égal au delta de son instantané, `declared: null`
avant le dépôt, `changedSinceAnnual` faux (T2 regelée au dépôt comprise), vrai après la réouverture seule de T2 (état d'horloge postérieur au dépôt), toujours vrai après son rectificatif.

**AC-11 — Créer le brouillon : `POST /api/v1/vat-returns` avec `kind = annual`.** Corps `{ year, period: 0, kind:
"annual", roundPayableTo5ct?: bool }` (l'extracteur de 84-3a ; `kind = annual` avec `period ≠ 0`, ou `period = 0` sans
`kind = annual` → `400 VALIDATION_ERROR` qui nomme le champ ; `roundPayableTo5ct` absent → la valeur par défaut que
84-3a applique à `POST /`). Rangs de `POST /` (84-3a : Comptable et Administrateur, clés `read-write`). Ordre, chacun
testé :
1. forme (`400`) ;
2. transaction ; verrous dans l'ordre **C-0-8 / C-0-13**, avant toute lecture ordinaire : rang 1, `companies` de la
   société `FOR UPDATE`, puis rang 2, `vat_years (company_id, year)` `FOR UPDATE` (absente → le refus `year_not_set` de
   l'étape 3), par
   les **mêmes** helpers que `creer_brouillon_in_tx` de 84-3a (`acquire_company_sentinel_lock` et son verrou de
   `vat_years`, idempotents : aucune seconde écriture de l'ordre ; T0 relève leurs noms) ; **aucun verrou de ligne sur
   les versions des autres périodes** : tout geste qui change un statut (dépôt, réouverture, rectificatif, suppression
   de brouillon) tient la sentinelle (C-0-8), si bien que leur lecture après elle est cohérente ; les versions de la
   période `0` sont verrouillées par `create_draft_in_tx` (84-1, rang 4) ; la création n'est pas un dépôt : ni
   exercices ni écritures (rangs 3 et 5, « dépôt seulement ») — une écriture commise après la lecture est
   rattrapée par le périmé du dépôt (AC-12) ;
3. `concordance_annuelle_sur(&mut *tx, acces, aujourd_hui, year, round_5ct)` (`round_5ct` du corps ou défaut de 84-3a ;
   refus `409 VAT_FORM_UNAVAILABLE`) ;
4. `year_not_ended` → `409 VAT_RETURN_PERIOD_NOT_ENDED` (code de 84-3a, `details: { year, period: 0, till }`) ;
5. concordance déjà déposée → `409 VAT_RETURN_ALREADY_FILED` ; brouillon de concordance → `409
   VAT_RETURN_DRAFT_EXISTS` (codes de 84-1/84-3a, `existingId`) ;
6. `period_not_filed` ou `period_draft_pending` → `409 VAT_ANNUAL_RECONCILIATION_NOT_READY` (code neuf, C-5-4),
   `details: { reason, periods: [{ period, reason, returnId? }] }`, `reason` ∈ `period_not_filed`,
   `period_draft_pending` (le premier rencontré dans cet ordre ; `periods` les liste tous) ;
7. delta nul → `409 VAT_ANNUAL_RECONCILIATION_NOT_READY`, `reason: no_difference` (C-5-5) ;
8. **construction commune du brouillon** (DRY, 84-3a C-3a-19 et C-3a-20, arbitrage A3 précisé) : l'en-tête figé est
   calculé **avant** par `entete_fige_de_la_societe(tx, acces, horloge, jour, texte_280) -> Result<EnteteFige,
   AppError>` (84-3a, C-3a-22) avec `jour` = **dernier jour assujetti de l'année** (`period.till` de l'instantané, bornes
   assujetties ; il choisit l'inscription de l'UID, `Internal` si aucune) et `texte_280` = le texte de 83-5b (C-5b-11)
   composé sur **les lignes du delta au chiffre 280** (C-5-20) ;
   cette story pose ce `header` dans l'instantané qu'elle a calculé (D), puis appelle
   `enregistrer_brouillon_in_tx(tx, acces, horloge, kind /* Annual */, supersedes_id /* None */, instantane, lignes)`
   **livrée par 84-3a** (sur elle repose `creer_brouillon_in_tx`), qui reçoit un instantané portant déjà `header` et
   fait le XML d'essai de l'instantané (fonction de 83-5b par 84-3a, type 3) → `409 VAT_XML_FORM_NOT_FILEABLE` / `422
   VAT_XML_REJECTED`, mêmes corps (84-3a C-3a-2), puis l'insertion (étape 9). Cette story n'extrait rien du code de
   84-3a et ne recopie aucune de ces étapes ;
9. insertion, faite par `enregistrer_brouillon_in_tx`, au moyen de `create_draft_in_tx(tx, company_id, user_id,
   created_at /* horloge */, Annual, None, &instantane, &lignes_du_delta)` (84-1) ;
   **C-0-18** : `aujourd_hui` (étapes 3 et 4), `header.generationTime` (étape 8) et `created_at` (étape 9) se lisent
   à l'horloge **après** les verrous de l'étape 2, dans la transaction, jamais à l'entrée de la requête ;
   audit `vat_return.created`, `details: { year, period: 0, kind: "annual", revision: 1, period_start, period_end,
   method, periodicity, consideration, rounding_5ct, lines, basis: [{ period, return_id, revision, status }], notices:
   [codes] }` ; commit. Réponse `201` : le décompte (forme de `GET /{id}`, AC-13) et `notices`.
Enveloppe `retry_app_on_deadlock("vat_returns::create_annual")` si 84-3a enveloppe `POST /` (même classement au
registre). Aucun refus n'écrit de trace ni de ligne. Tests e2e : chaque refus dans l'ordre ; création nominale (un T2
rouvert corrigé) : `kind = annual`, `period = 0`, bornes 1.1–31.12, `figures` = delta, lignes = lignes du delta,
`annual.basis` ; deux créations simultanées → `201` et `409 VAT_RETURN_DRAFT_EXISTS`.

**AC-12 — Déposer : `POST /api/v1/vat-returns/{id}/file` d'une concordance.** Le chemin commun de 84-3a (verrous,
`404 VAT_RETURN_NOT_FOUND`, statut, verrou optimiste, XML de l'instantané, `xml_sha256`, `mark_filed_in_tx`, audit
`vat_return.filed`), avec, pour `kind = annual` seulement :
1. verrous **C-0-8 / C-0-13** pris par le chemin commun de 84-3a (`lock_for_filing_in_tx` de 84-1), avant toute
   lecture ordinaire : rang 1 société, rang 2 `vat_years (company_id, year)`, rang 3 **exercices qui chevauchent
   l'année civile** (bornes 1.1–31.12 de la concordance, `FOR UPDATE`, `start_date` croissant), rang 4 lignes
   `vat_returns` — pour un `annual`, **toutes les versions de l'année** (arbitrage A1, C-0-16 : la regel de l'étape 5
   écrit des versions d'autres périodes, qui doivent être tenues avant les écritures pour que l'ordre reste une
   sous-suite) —, rang 5 écritures des lignes du delta. Le verrou des exercices est **indispensable ici** : il
   sérialise le dépôt avec tout écrivain du journal de l'année (C-0-13), en particulier dans une période rouverte,
   que la concordance ne gèle pas avant son dépôt ; sans lui, une ligne codée commise pendant l'attente échapperait
   au recalcul et au périmé. `mark_reopened_refiled_in_tx` ne prend aucun verrou neuf. Si 84-1 livre l'ordre
   « `vat_returns` puis exercices » au lieu de celui de C-0-13, ou un rang 4 limité à la période 0, T0 le signale
   (À reprendre de 84-1) ;
2. **accusé d'irréversibilité obligatoire** : corps `{ version, acknowledgeIrreversible: true }` ; absent ou faux →
   `409 VAT_ANNUAL_IRREVERSIBLE` (code neuf, C-5-7), `details: { year }`, message « Une concordance annuelle ne se corrige
   plus : … » ; contrôlé **après** les refus de statut et de version, **avant** le recalcul ;
3. recalcul par `concordance_annuelle_sur(&mut *tx, acces, aujourd_hui, year, round_5ct = roundPayableTo5ct de
   l'instantané)` (sur la connexion de la transaction, après les verrous), **précédé** de la comparaison du réglage de
   l'année à celui de l'instantané (méthode, périodicité, mode), lu sous le verrou de `vat_years` comme le fait 84-3a
   AC-10 : réglage changé ou disparu → `settingsChanged: true` et **aucun recalcul** (une périodicité changée change
   l'ensemble des périodes requises) ;
4. **périmé — le dépôt enregistre un fait (C-0-15, C-5-8)** : **toute** différence entre l'instantané et le recalcul
   (la fonction `ecarts(&instantane, &lignes_figees, &recalcule, &lignes_recalculees, &EnteteActuel)` de 84-3a, AC-10
   de 84-3a, appelée **telle quelle** : `recalcule` = l'instantané D recalculé — déjà un `InstantaneDecompte`, aucune
   conversion, l'en-tête de l'instantané y étant posé comme 84-3a le prescrit, l'en-tête se comparant à part par
   `EnteteActuel`, dont l'UID se lit au `jour` = dernier jour assujetti du **recalcul** (`period.till` de l'instantané
   recalculé ; sans recalcul, `header.uid` n'est pas comparé, 84-3a C-3a-22) —, `lignes_recalculees` = les lignes du delta recalculées, `lignes_figees` = les lignes du
   brouillon ; **et** `settingsChanged` ci-dessus ; **et** l'ensemble `(period, returnId, revision)` des bases ; **et** un recalcul qui rend désormais
   `period_draft_pending` ou `period_not_filed` ; **et** un recalcul qui refuse, `409 VAT_FORM_UNAVAILABLE`) → `409
   VAT_RETURN_STALE`, **`acknowledgeable: true`** (l'accusé est possible, comme 84-3a après C-0-15 : le
   fichier est déjà parti au portail ; **amendé par C-0-20** : sauf `settingsChanged`, qui refuse sans accusé
   possible, `acknowledgeable: false`, `reason: { code: "settings_changed" }`, comme 84-3a ; `acknowledgeStale`
   n'y change rien), `details` = les écarts de 84-3a plus `basisChanged` (booléen), `blocking` (liste
   `[{ code, params }]` de l'état recalculé, vide hors `period_draft_pending`/`period_not_filed`) et, si le recalcul a
   refusé, `reason`. Avec `acknowledgeStale: true` (et `acknowledgeIrreversible: true`, étape 2), le dépôt se fait **sur
   l'instantané**, `staleAcknowledged: true`, `xml_sha256` = celui de l'instantané ; sans écart, `acknowledgeStale`
   est sans effet (`staleAcknowledged: false`). Seuls refus de certitude : version optimiste périmée (`409
   OPTIMISTIC_LOCK_CONFLICT`), version qui n'est plus un brouillon (`409 VAT_RETURN_ALREADY_FILED`), autre
   concordance déjà déposée pour l'année (`409 VAT_RETURN_ALREADY_FILED`, défense de l'étape 3 du chemin commun de
   84-3a, « période déjà déposée » de C-0-15 ; inatteignable sous l'unicité et `controler_creation`), accusé
   d'irréversibilité absent (étape 2) ;
5. dépôt, dans la transaction : `mark_filed_in_tx` de la concordance, puis **`mark_reopened_refiled_in_tx(tx,
   company_id, year, annual_id)`** (84-1, C-0-16) : chaque version de l'année encore `reopened` repasse `filed`
   (`version + 1` ; `reopened_at`, `reopened_by`, `reopen_reason`, `filed_at`, `filed_by` inchangés) ; audit
   `vat_return.filed`, `details` (snake_case) enrichis de `{ kind: "annual", irreversible_acknowledged: true, basis:
   [{ period, return_id, revision, status }], notices,
   stale_acknowledged, ecarts (si périmé accusé), basis_changed, refiled_return_ids: [{ return_id, period, revision,
   reopened_at, reopen_reason }] }` (C-0-17 : `reopened_at` et `reopen_reason` lus sur les versions rendues par
   `mark_reopened_refiled_in_tx` ; la liste est vide si aucune période n'était rouverte ; aucune entrée d'audit par
   version regelée) —
   l'avertissement « rectificatif probable » (84-3b : `staleAcknowledged: true`) est ainsi écrit à l'audit ; la
   réponse porte `notices`. **Source des notices au dépôt** *(validation P3)* : `PERIOD_REOPENED` liste **les versions
   rendues par `mark_reopened_refiled_in_tx`** (non la liste `reopened` d'un calcul), et son `declaredDelta` par
   période est lu dans **l'instantané déposé** (`annual.basis`, par `delta_declare_de_la_periode`, AC-5.6) — ce qui a
   été envoyé au portail, jamais le D_p du recalcul, qui diffère quand le périmé est accusé ; tableau vide pour une
   période rouverte après la création du brouillon (son D_p de l'instantané est nul : elle était alors `filed` et
   gelée, absente de `annual.reopenedPeriods` ; ses corrections éventuelles ne sont pas dans l'instantané :
   l'avertissement « rectificatif probable » du périmé le dit). Les autres notices
   (`FISCAL_YEAR_OPEN`, délais, `PORTAL_IMPORT_UNCONFIRMED`…) viennent du recalcul ; l'audit écrit les mêmes codes.
   `filed_at` de la concordance est l'instant de l'horloge lu **après** `lock_for_filing_in_tx` (C-0-18, qui vaut
   pour tout instant d'un geste de statut) : la borne `reopened_at > filed_at` de 84-2 suit alors l'ordre réel des
   gestes, que les verrous sérialisent — une période rouverte avant le dépôt a un `reopened_at` antérieur à son
   `filed_at`, donc regelée **et** gelée ; avec un instant lu avant les verrous, elle serait regelée sans être gelée.
   Pour la réouverture qui suit, 84-4a (C-4a-16, AC-4) lit son instant après ses verrous **et** porte `reopened_at` à
   `filed_at` + 1 ms si l'instant lu ne dépasse pas celui de la concordance : cette story n'a rien à y reprendre, elle
   le teste (AC-16 (1), AC-17 (a)). Les périodes
   regelées sont gelées comme après un rectificatif (C-0-16 ; remplace « une période `reopened` le reste » de C-5-15).
Réponse de 84-3a (`booksLock` : `proposedThrough` = 31.12.Y si les conditions de 84-3a AC-11 tiennent ; aucune
période de l'année ne reste `reopened` après le dépôt (C-0-16), si bien qu'une période rouverte ne rend plus
`canAdvance: false` — aucun paramètre propre à la concordance dans la fonction de 84-3a). Tests e2e :
dépôt nominal ; brouillon préparé avec `roundPayableTo5ct: false` sur une année réglée aux 5 ct, grand livre inchangé → dépôt `200` sans périmé (recalcul à l'arrondi de l'instantané) ; réglage de l'année changé depuis le brouillon → `409 VAT_RETURN_STALE`, `settingsChanged: true`, **non accusable** (C-0-20 : `acknowledgeable: false`, refusé même avec `acknowledgeStale: true` et `acknowledgeIrreversible: true`, rien d'écrit ; réglage rétabli → `200`) ; sans accusé (`409 VAT_ANNUAL_IRREVERSIBLE`, rien d'écrit) ; un rectificatif de T1 déposé entre le
brouillon et le dépôt (`409 VAT_RETURN_STALE`, `basisChanged: true`, `acknowledgeable: true` ; **avec**
`acknowledgeStale: true` et `acknowledgeIrreversible: true` → `200`, `staleAcknowledged: true`, `xmlSha256` = celui de
l'instantané, audit `stale_acknowledged: true`) ; une ligne codée ajoutée dans un T2 rouvert après le brouillon (`409
VAT_RETURN_STALE`, `acknowledgeable: true`, écart listé ; avec accusé, `200`) ; un brouillon rectificatif créé entre
le brouillon et le dépôt (`409 VAT_RETURN_STALE`, `blocking: [period_draft_pending]` ; avec accusé, `200`) ; une
inscription changée qui fait refuser le recalcul, réglage inchangé (`409 VAT_RETURN_STALE`, `reason`,
`acknowledgeable: true`) ;
**vue de lecture tardive** (patron de 84-3a AC-9) : une seconde connexion crée une ligne
codée dans un T2 rouvert et tient sa transaction (exercice verrouillé) ; le dépôt de la concordance attend, puis rend
`409 VAT_RETURN_STALE` après le commit de l'autre, non `200` ; après le dépôt, `GET /{id}/xml` a `sha256 == xmlSha256` ; un `initial` déposé par le même
chemin ne demande aucun accusé (non-régression) ; **regel (C-0-16)** : T2 rouvert avant le dépôt → après le dépôt, la
version de T2 est `filed` (`version` + 1, `reopened_at` et `reopen_reason` inchangés ; ligne comparée colonne par
colonne avant et après, hors `status`, `version`, `updated_at` : `figures`, `xml_sha256`, `filed_at`, `filed_by`
intacts, et ses `vat_return_lines` intactes — un décompte déposé ne se réécrit jamais), l'audit `vat_return.filed` de
la concordance porte `refiled_return_ids: [{ return_id, period: 2, revision, reopened_at, reopen_reason }]` (valeurs égales à celles de la version de T2), la réponse la notice `PERIOD_REOPENED` avec le
`declaredDelta` de l'instantané ; T3 rouvert **après** la création du brouillon et corrigé, dépôt périmé accusé →
T3 listée à `PERIOD_REOPENED` avec `declaredDelta: []` (instantané), non le delta recalculé ; un échec
après `mark_filed_in_tx` (injecté) annule aussi la regel (même transaction) ; `DELETE /{id}` de la concordance
déposée → `409 VAT_RETURN_IMMUTABLE` (84-3a), rien d'écrit.

**AC-13 — Lire une concordance.** `GET /{id}` (84-3a) d'une version `annual` rend la forme commune, `delta: null`
(84-4a) et `annual: { basis, reopenedPeriods }` (lu de l'instantané) ; `GET /{id}/lines` rend les lignes du delta
(signées) ; la liste `GET /?year=` de 84-3a porte la concordance dans `returns` (période 0) — `periods` n'en dit rien.
Test : chaque champ, et `404 VAT_RETURN_NOT_FOUND` pour une autre société.

**AC-14 — Le type 3 servi.**
1. `GET /api/v1/vat-returns/{id}/xml` d'une version `annual` : `typeOfSubmission = 3`
   (`SubmissionType::AnnualReconciliation`), `reportingPeriodFrom/Till` = bornes assujetties de l'année, contenu =
   le delta de l'instantané (montants négatifs compris), `Content-Disposition` au suffixe `-concordance` (fonction de nom
   de fichier de 83-5b, élargie d'un suffixe) ; le bras `annual` de la correspondance `kind → SubmissionType` de 84-3a
   (C-3a-10) cesse de rendre `409 VAT_XML_SUBMISSION_TYPE_NOT_SERVED`. Tests : XML d'une concordance à delta mixte
   (positif au 200, négatif au 400) passe `kesh_vat::generate` (contrôles TVA-0003 à TVA-0007 ; TVA-0003 rend un
   avertissement, non un refus, pour une année partielle) et, au gate local, la validation **XSD** 2.0.0 (patron 83-5b ;
   journal consigné) ; `500`/`510` du XML : calculés par la crate (83-5b C-5b-3, jamais ceux de l'instantané), et
comparés à `payableRounded` du delta par la comparaison de 83-5b AC-8 (écart = avertissement, non refus) ; égaux sur les
fixtures dont l'impôt des lignes est exactement base × taux.
2. La route XML du grand livre `…/vat-periods/{year}/{period}/xml?submissionType=3` (83-5b) **garde** son refus
   `409 VAT_XML_SUBMISSION_TYPE_NOT_SERVED` (un delta ne se tire pas d'une période du grand livre) ; `details` gagne
   `annualReconciliation: "/api/v1/vat-returns/annual-reconciliation?year=<year>"` et le message dit d'utiliser la
   concordance annuelle (C-5-10). Test : le refus et son `details`.

**AC-15 — Après la concordance : avertir, ne pas refuser (C-0-12).** Sous les verrous C-0-8 :
1. la réouverture (`POST /{id}/reopen`, 84-4a) d'une période dont l'année porte une concordance `filed` **passe** —
   y compris celle d'une période regelée par le dépôt de la concordance (C-0-16 : sa version est `filed`, elle se
   rouvre comme une autre) — et rend la notice `ANNUAL_RECONCILIATION_FILED` de 84-4a (AC-5, AC-6 : `params: { year,
   annualReturnId, filedAt, declaredDelta }`, arbitrage A2 : `reopenedBeforeFiling` retiré, il vaudrait toujours
   `false` sous C-0-16), dont cette story **calcule** le seul paramètre `declaredDelta` (= `[{ box, amount }]`, les
   chiffres non nuls du delta D_p de **cette** période lus dans `InstantaneDecompte.annual` de la concordance par
   `delta_declare_de_la_periode`, AC-5.6 — tableau vide si la concordance n'a rien déclaré pour elle), écrit aussi aux `details` de l'audit `vat_return.reopened`
   (`declared_delta`) ;
2. la création d'un brouillon rectificatif (`POST /{id}/corrections`) et son dépôt rendent la même notice (dans la
   réponse, et au dépôt dans les `details` de `vat_return.filed`) ; aucun refus ;
3. **refusés** (certitude, « ne se corrige plus ») : la réouverture d'une version `kind = annual` (84-4a, raison
   `annual_not_correctable`), un rectificatif d'une concordance, une seconde concordance de l'année (AC-11 étape 5).
La notice appartient à la liste fermée de 84-4a (AC-6 de 84-4a, déjà réécrite selon C-0-12) ; cette story n'ajoute
que le calcul d'un seul paramètre, `declaredDelta`, et sa lecture d'`annual.basis` (T0 recontrôle au code, ligne lue
citée, que 84-4a ne refuse plus). Tests de bout en bout : réouverture après la concordance (`200`, notice avec le
delta déclaré) ; rectificatif déposé ensuite (notice) ; période **encore rouverte au dépôt** de la concordance :
`filed` après le dépôt (C-0-16), puis rouverte **de nouveau** (`200`, notice avec le `declaredDelta` figé dans
l'instantané, sans `reopenedBeforeFiling`), puis son rectificatif (même notice) ; réouverture de la concordance
elle-même (`409 VAT_RETURN_NOT_REOPENABLE`, `annual_not_correctable`).

**AC-16 — Concurrence** (deux connexions réellement simultanées, patron des tests de rejeu) : (1) dépôt de la
concordance contre réouverture d'une période de l'année : l'un gagne ; si la réouverture gagne, le dépôt rend `409
VAT_RETURN_STALE` ou passe selon que l'instantané a changé (il ne change pas : la base rouverte garde son instantané —
le dépôt passe, notice `PERIOD_REOPENED`, et **la période rouverte est regelée** par lui, C-0-16 : `filed` après
coup, listée à `refiled_return_ids`) ; si le dépôt gagne, la réouverture passe avec la notice `ANNUAL_RECONCILIATION_FILED`
(scénario porté de 84-4a AC-17 (4), réécrit par C-0-12) et la période reste `reopened` (`reopened_at > filed_at`) —
ce que garantit l'instant de chaque geste lu **après** ses verrous (C-0-18 : AC-12.5 pour le dépôt, C-4a-16 de 84-4a
pour la réouverture) ; **les instants suivent l'ordre des verrous, non celui du lancement** *(validation P4)* : le
geste qui prend les verrous en second porte l'instant le plus tardif. Le test impose l'ordre par une transaction qui
tient la sentinelle (patron `attendre_une_requete_en_cours`) et donne à chaque geste son état `avec_horloge` en
conséquence — **réouverture gagnante : instant du dépôt postérieur à celui de la réouverture** (période regelée et
gelée, `reopened_at < filed_at`) ; **dépôt gagnant : instant de la réouverture postérieur** (`reopened_at >
filed_at`). Donner à la réouverture un instant postérieur dans la première branche ferait naître une période regelée
et non gelée : un artefact du test, non du produit. Cas témoin à instants **égaux** (concordance déposée, réouverture
sous la même horloge arrêtée) : `reopened_at = filed_at` + 1 ms (84-4a AC-4), la période est écrivable. Une horloge
**avancée par le test** (`Arc<Mutex<…>>`, aide de `tests/common/`) pendant que le geste attend ses verrous rend
visible l'instant lu avant ou après eux : mutation 20 *(annoté le 2026-12-09, revue de code P3 : cette horloge
avancée est celle du test `l_instant_du_depot_est_lu_apres_les_verrous`, qui garde M20 ; les deux branches
concurrentes de l'AC-16 (1) emploient des horloges arrêtées et ne la gardent pas)* ;
(2) dépôt de la concordance contre création d'un brouillon rectificatif d'une période rouverte : si le brouillon
gagne, le dépôt rend `409 VAT_RETURN_STALE` (`blocking: [period_draft_pending]`, `acknowledgeable: true`, C-0-15 ;
avec l'accusé il passe) ; si le dépôt gagne, la période est regelée (C-0-16) et la création du brouillon rend
`409 VAT_RETURN_NOT_CORRECTABLE` (`reason: "not_reopened"`, 84-4a) : il faut rouvrir de nouveau la période, ce qui
passe avec la notice `ANNUAL_RECONCILIATION_FILED` (C-0-12, AC-15) — jamais une concordance déposée qui ignore un
brouillon commis avant elle **sans que l'utilisateur l'ait su et accusé** ; (3) deux dépôts de la même
concordance : un `200`, un `409` ; une seule entrée d'audit `vat_return.filed`.

**AC-17 — Gel, cohérence et lecture (bout en bout, `crates/kesh-api/tests/vat_annual_e2e.rs`, neuf).** (a) Après le
dépôt : `PUT` d'une écriture d'une ligne du delta datée d'une période non rouverte → `409 VAT_RETURN_FROZEN` ; ligne
codée créée à une date d'une période non rouverte de l'année → `409 VAT_PERIOD_FILED` (84-2) ; une période
**rouverte avant le dépôt** est `filed` après lui (C-0-16) et **gelée** : ligne codée à sa date → `409
VAT_PERIOD_FILED`, `PUT` d'une écriture de ses lignes → `409 VAT_RETURN_FROZEN` ; **rouverte de nouveau** ensuite
(C-0-12, `reopened_at > filed_at` de la concordance — par un état d'horloge **postérieure** à celle du dépôt, et de
même sous la **même** horloge arrêtée : 84-4a porte alors `reopened_at` à `filed_at` + 1 ms, la période n'est donc pas
gardée gelée par l'égalité des instants), elle accepte la ligne codée et la modification d'une écriture
datée de cette période, même comptée par la concordance (règle de 84-2), et son rectificatif rend
`ANNUAL_RECONCILIATION_FILED` avec `declaredDelta` ; (b) F_p
de l'AC-3 = `…/form` pour chaque période ; (c) **mutation prescrite** : faire lire au recalcul du **dépôt** le grand
livre hors de la transaction (`formulaire_tva_et_entree`, instantané de lecture du pool) → le test « vue de lecture
tardive » de l'AC-12 rougit ; (d) le delta déposé ne change plus quand le grand livre change après coup (par une
écriture d'une autre année).

**AC-18 — Multi-société et RBAC.** Société B : la lecture de l'AC-10 ne voit ni les versions ni les écritures de A ;
`GET`, `file`, `xml` d'une concordance de A → `404 VAT_RETURN_NOT_FOUND` ; le verrou se prend sur la `vat_years` **de la société**.
Consultation : `GET` 200, `POST` 403 ; clé `read` : `POST` 403 ; clé `read-write` d'un Comptable : création et dépôt
→ `actor_type = 'api_key'` à l'audit.

**AC-19 — Erreurs, audit, registres.** Variantes d'`AppError` (`errors.rs`, patron `VatFormUnavailable`, `:1059`,
`:4905`) : `VatAnnualReconciliationNotReady { reason, periods }` (409), `VatAnnualIrreversible { year }` (409) ;
`VatReturnStale` reçoit `basisChanged` et `blocking` (additifs). Aucune action d'audit neuve (le fichier d'epic n'en déclare pas) ;
les `details` enrichis sont décrits à l'AC-11 et à l'AC-12. `crates/kesh-api/tests/audit_route_registry.rs` : la route
`GET` n'est pas mutante ; si la création d'une concordance passe par un handler distinct de `create_vat_return`, son
tuple est ajouté ; **compteurs recomptés à la source**. `TABLE_DES_TRACES` (`tests/services_motif.rs`) : rien de neuf
(la trace du XML est celle de 84-3a, `details.kind = "annual"`, `submission_type: 3`).

**AC-20 — Gardes de source** (patron `source_assainie`, comme 84-3a AC-19) sur `vat_annual.rs`,
`services/concordance_annuelle.rs` : aucun littéral de nom de code du jeu suisse, aucun chiffre 3xx/38x en dur (les
chiffres par `CHIFFRES_DU_FORMULAIRE` et les constantes nommées), aucun `Utc::now()`/`Local::now()`, aucun
`NewAuditLogEntry::user(` ; aucun `{:.2}` (garde `arrondi_centime_garde.rs`) ; témoin rouge.

### C. L'écran (frontend)

**AC-21 — La section « Concordance annuelle » de l'écran du décompte.** Dans la vue « année » de la page `/vat`
(83-2b, liste des décomptes de 84-3b), une section `VatAnnualReconciliation.svelte` dans le dossier de fonctionnalité
de 84-3b (attendu : `frontend/src/lib/features/vat-returns/`, D-5), clés `vat-returns-annual-*`. Elle appelle
`GET …/annual-reconciliation?year=` à l'affichage de l'année (fonction neuve dans le client d'API de 84-3b) et montre,
dans l'ordre :
1. **les délais** (AC-7) : pour chaque exercice, « Corrections au plus tard dans le décompte du {période} (dû le
   {filingDue}) ; année finalisée par l'AFC le {finalizedOn} », avec l'état (*ouvert*, *délai dépassé*, *finalisée*) en
   texte, jamais en couleur seule ;
2. **ce qui manque** (`blocking`) : périodes non déposées (lien « Préparer le dépôt » vers la période, geste de 84-3b),
   brouillons en attente (lien vers le brouillon), année pas finie (« disponible après le {till} ») ;
3. **les notices** (AC-8), traduites ;
4. **le tableau par chiffre** : chiffre (libellés de `vat-form-labels.ts`, 83-2b, réemployés), *Déposé*, *Grand livre*,
   *Différence* ; lignes par taux ; impôt dû, impôt préalable, solde ; les chiffres sans différence repliables ; avec
   `provisional` : un avis « chiffres provisoires : … » ; le tableau s'imprime lisiblement (feuille de style
   d'impression, chiffres et montants seuls), modèle de la saisie manuelle au portail (`PORTAL_IMPORT_UNCONFIRMED`,
   C-5-18) ; **concordance déposée** (C-5-17) : une colonne *Déclaré par la concordance* (`declared`) s'ajoute, avec la
   phrase « La différence se lit contre la dernière version déposée de chaque période ; la concordance a déjà déclaré
   la colonne « Déclaré par la concordance ». Une période rectifiée depuis la concordance (repérée) reprend la période entière. » et, par
   période, la mention *modifiée depuis la concordance* quand `changedSinceAnnual` ;
5. **les différences par période** (repliées) : pour chaque période, sa version de base (révision, statut, *rouverte*)
   et ses chiffres non nuls ;
6. **les lignes du delta** (repliées) : date, écriture (`EntryLink`, l'écriture s'ouvre, la ligne surlignée, Retour
   rend la section, patron des Epics 55-56), compte, code, chiffre, taux, différence de base et d'impôt ;
7. **les gestes** (`canWriteVatReturns(role)` de 84-3b, seule condition d'écriture ; masqués pour la Consultation) :
   *Préparer la concordance* (actif si `ready`) → `POST` ; sur le brouillon : *Télécharger le XML* (type 3), *Supprimer
   le brouillon* (le dialogue de suppression de 84-3b, `VatReturnDeleteDialog`), *J'ai déposé cette concordance* ;
   une concordance déposée : bandeau « Concordance annuelle déposée le {filedAt} : elle ne se corrige plus ;
   une période de {year} peut encore être rouverte, avec un avertissement. » *(amendé à la revue de code P1, M2,
   selon C-0-12 ; la première rédaction disait « l'année ne se corrige plus dans Kesh »)*, XML téléchargeable, aucun geste d'écriture ; la nature s'écrit par
   `vatReturnKindLabel` de 84-3b (« Concordance annuelle ») ;
8. **les pièces du dépôt** (84-6b AC-1 (b), C-6b-13) : `VatReturnDocumentsPanel` monté **sous le bandeau
   « Concordance déposée »** (`returnId` = `annual.filedId`, `status` = `filed`, `onStale` = la relecture de
   `…/annual-reconciliation` de cette section) et, sur le brouillon de concordance, la phrase que le panneau rend pour
   un brouillon ; un repère `<!-- 84-6b : pièces (concordance) -->` marque l'endroit si 84-6b n'est pas encore fusionnée ;
9. **les notices d'état venues d'ailleurs** : la réouverture ou le rectificatif d'une période après la concordance
   rendent `ANNUAL_RECONCILIATION_FILED` avec `declaredDelta` (AC-15) ; 84-4b ignore les paramètres qu'elle ne
   connaît pas (`vatReturnNoticeLabel`) : **cette story** étend l'affichage de cette notice, dans le composant de
   notices de 84-4b, d'une liste des chiffres déclarés (libellé du chiffre, montant suisse ; rien quand `declaredDelta`
   est vide) et d'un lien vers la concordance (`/vat?returnId=<annualReturnId>`, 84-4b D-5) — sans changer les
   assertions de 84-4b. **Arbitrage A7** : la notice `PERIOD_REOPENED` ne sort que de la concordance ; cette story
   ajoute son code à `VAT_RETURN_NOTICE_CODES` et sa clé `vat-returns-notice-period-reopened` à
   `vatReturnNoticeLabel` (fichier `vat-returns-labels.ts` de 84-4b) ; 84-4b garde ses cinq codes.
Montants par les formateurs suisses existants (83-2b), jamais de flottant. Aucun `@html`.

**AC-22 — La confirmation d'irréversibilité.** *J'ai déposé cette concordance* ouvre le dialogue de dépôt de 84-3b
(`VatReturnFileDialog`, DRY : ses étapes *brouillon périmé* et *verrou proposé* ne se recopient pas ; à T0, si ses
propriétés ne permettent ni un texte d'étape 1 propre, ni une case d'accusé de plus, ni un champ de plus dans le corps
envoyé, 84-5 les ajoute comme propriétés **facultatives** sans changer les assertions de 84-3b — un composant frère
qui réimporte ces étapes est le repli, jamais une copie de leur rendu). Son **étape 1** est celle de la concordance, non
celle d'une période (le texte « la période du … au … : aucune ligne codée n'y entre plus » ne dit ni l'année entière,
ni l'irréversibilité, ni la regel des périodes rouvertes, C-0-16) : titre, texte « Une concordance annuelle ne se
corrige plus, ni à l'AFC ni dans Kesh. Après ce geste, une seconde concordance de {year} n'est plus possible ; les
périodes encore rouvertes sont regelées, leurs corrections étant déclarées par la concordance ; rouvrir ensuite une
période de {year} reste permis, mais son rectificatif pourrait redéclarer ce que cette concordance déclare. Le paiement
d'une différence porte le motif « J{year} ». », la remarque sur l'import non confirmé
(`PORTAL_IMPORT_UNCONFIRMED`), une case *J'ai compris* qui seule active *Confirmer* ; *Confirmer* envoie
`acknowledgeIrreversible: true`. Sur `409 VAT_RETURN_STALE` accusable (C-0-15 ; `acknowledgeable: false` → phrase du réglage changé, ni case ni bouton, comme 84-3b amendée par C-0-20) : l'étape *brouillon
périmé* de 84-3b (écarts listés, `basisChanged` dit « une période déposée ou rectifiée a changé », `blocking`
`period_draft_pending` dit « un brouillon de rectificatif attend dans la période {period} »), la case « J'ai déposé les
chiffres du brouillon ; je les enregistre tels quels. » qui seule active *Enregistrer le dépôt*, et l'avertissement
`vat-returns-annual-stale-rectificatif-probable` : « Ces chiffres diffèrent de vos livres. Une concordance ne se
corrige plus : ce qui manque se déclarera par le décompte rectificatif de sa période. Gardez une copie du fichier que
vous avez envoyé à l'AFC. » ; le renvoi porte `acknowledgeStale: true` **et** `acknowledgeIrreversible: true`. Autres
refus rendus par leur message traduit : `VAT_ANNUAL_RECONCILIATION_NOT_READY` (création), `OPTIMISTIC_LOCK_CONFLICT`,
`VAT_RETURN_ALREADY_FILED`. Après le dépôt, proposition d'avancer le verrou de période (`VatBooksLockProposal` de
84-3b, réemployé, props `booksLock`, `onDone` ; absente quand `canAdvance` est faux selon les conditions de 84-3a — une
période rouverte n'en est plus une après le dépôt, AC-12).

**AC-23 — Tests frontend.** Vitest : états de la section (prête, non prête par chaque raison, sans différence,
provisoire, brouillon, déposée (colonne *Déclaré par la concordance*, période *modifiée depuis la concordance*), Consultation sans gestes, erreurs), le dialogue (case requise, corps envoyé), les
fonctions pures (`vat-annual.ts` : lignes non nulles, statut des délais, libellés) ; titres et rôles. E2E
`frontend/tests/e2e/vat-annual-reconciliation.spec.ts` (mise en place par l'API : `fileVatReturnViaApi` de 84-3b
(`frontend/tests/e2e/helpers/vat-form-fixtures.ts`), seule aide « décompte déposé » — aucune aide de 84-4b ;
réouverture par l'API, patron de
`journal-entry-vat-codes.spec.ts` : jeu suisse, réglage trimestriel d'une année **passée** à l'horloge du serveur,
quatre décomptes déposés, T2 rouvert par l'API, une vente ajoutée dans T2) : la section montre la différence au 200 et
la notice de période rouverte ; *Préparer* → brouillon ; téléchargement du XML (`typeOfSubmission` 3 lu dans le
fichier) ; dialogue sans case → *Confirmer* inactif ; avec case → déposée, bandeau, panneau des pièces (84-6b) ;
brouillon périmé (un rectificatif de T1 déposé par l'API entre *Préparer* et *Confirmer*) → étape « périmé », case,
avertissement, dépôt accepté ; écriture d'une période **non rouverte** (T1) → formulaire d'écriture en lecture seule
(cause « décompte déposé ») ; après le dépôt, T2 (rouverte avant lui) est **regelée** (C-0-16) : statut « déposé »
dans la liste des périodes, écriture de T2 en lecture seule (cause « décompte déposé ») ; T2 rouverte **de nouveau**
par l'API → écriture de T2 modifiable ; Consultation : aucun geste.
Cas ajouté à `vat-return-correction.spec.ts` de 84-4b (D-5 de 84-4b) : réouverture d'une période après la concordance
(*Rouvrir* offert, phrase « une concordance annuelle est déposée », notice `ANNUAL_RECONCILIATION_FILED` avec les
chiffres déclarés et son lien vers la concordance, qui s'ouvre sur `/vat?returnId=<concordance>`).

**AC-24 — Captures d'écran** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`, jointes au Dev
Agent Record et au prompt de revue de code) : `01-concordance-non-prete` (période manquante), `02-concordance-prete`
(tableau, période rouverte), `03-differences-par-periode`, `04-lignes-du-delta`, `05-dialogue-irreversible`,
`06-concordance-deposee` (avec le panneau des pièces), `07-delai-depasse`, `08-sans-difference`,
`09-concordance-perimee` (étape « périmé » du dialogue).

### D. Textes et documentation

**AC-25 — i18n, quatre locales** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, bloc `## Story 84-5`) :
erreurs `error-vat-annual-reconciliation-not-ready` (une clé par raison), `error-vat-annual-irreversible`,
le message mis à jour de `VAT_XML_SUBMISSION_TYPE_NOT_SERVED` (aucune clé pour un refus de réouverture « après
concordance » : C-0-12 l'a supprimé, la raison `annual_not_correctable` est celle de 84-4a) ; les huit notices (dont
`vat-returns-notice-period-reopened`, arbitrage A7) ; les
clés `vat-returns-annual-*` de l'écran, dont `vat-returns-annual-stale-rectificatif-probable` ; les libellés
du `blocking` et de `basisChanged` à l'étape « périmé ». Textes FR qui
disent quoi faire ; « concordance annuelle » toujours en entier (la « concordance » de 83-3, entre le formulaire et
les comptes de TVA, est une autre chose : aucun texte ne les confond). Garde des clés (quatre catalogues) ;
`sitesTotal` d'`frontend/src/lib/shared/i18n-keys.test.ts` (`:1606`) **recompté par la garde**, jamais additionné ;
`npm run lint-i18n-ownership` vert.

**AC-26 — `docs/api-external.md`.** Dans la section des décomptes déposés (84-3a) : la route de lecture, `kind =
annual` à `POST /` (corps, ordre des refus), l'accusé `acknowledgeIrreversible` au dépôt, le périmé accusable (`acknowledgeStale` + `acknowledgeIrreversible`, `basisChanged`, `blocking`, C-0-15 ; sauf réglage de l'année changé, non accusable, `acknowledgeable: false`, C-0-20),
`annual` au détail, les lignes du delta signées (agrégées par écriture, compte, code, rôle, chiffre et taux), le type 3
et ses montants négatifs, le refus de rectificatif **d'une concordance** et l'avertissement (non le refus) à la
réouverture et au rectificatif d'une période après elle (`filedAt`, `declaredDelta`), la notice `PERIOD_REOPENED` à
la création et au dépôt, la regel au dépôt des périodes encore rouvertes (C-0-16 : `filed` après le dépôt, gelées,
rouvrables de nouveau), la lecture d'une année à concordance déposée (`declared`, `periods[].declaredDelta`, `periods[].changedSinceAnnual`, C-5-17 ; repli du portail par le tableau imprimé, C-5-18), les délais (signalés, statuts `open`, `finalized`, `deadline_passed`), les codes `VAT_ANNUAL_RECONCILIATION_NOT_READY` et `VAT_ANNUAL_IRREVERSIBLE` au
tableau des erreurs (voisin de `:2580`), la mise à jour du refus du type 3 de la route du grand livre, la mention
`(*depuis la release de l'Epic 84*)` ; gardes G25, G26 (`textes_coherents.rs`) vertes.

**AC-27 — Manuel FR** (`.tex` seul, aucun PDF) : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, dans
`sec:decompte-tva` (`:521`), après la sous-section « Corriger un décompte déposé » (`\label{sec:decompte-tva-corriger}`,
84-4a/84-4b), une sous-section « La concordance annuelle », `\label{sec:concordance-tva}`, avec un renvoi vers « Les
pièces du dépôt » (`sec:pieces-depot-tva`, 84-6b)
: quand (après la clôture, délai du 180e jour, finalisation au 240e, calculés depuis l'exercice), ce que Kesh compare
(dernière version déposée de chaque période contre le grand livre de l'année), corriger une erreur à sa date dans une
période rouverte, le delta seul, le XML type 3 et l'import non confirmé par l'AFC (repli : saisie manuelle depuis le tableau des différences imprimé, C-5-18), la colonne *Déclaré par la concordance* après le dépôt (C-5-17), l'irréversibilité et ce qu'elle
ferme (seconde concordance, rectificatif de la concordance ; gel de ce qu'elle compte ; une période encore rouverte au
dépôt est regelée, ses corrections déclarées par la concordance — C-0-16) et ce qu'elle laisse ouvert avec un
avertissement (réouverture d'une période, regelée comprise, C-0-12 ; son rectificatif éventuel pourrait redéclarer le
montant affiché — Q-5-6), ce qui
empêche de préparer (période non déposée, brouillon, année
pas finie, aucune différence), le motif de paiement « J<année> », la limite des périodes déposées hors de Kesh (Q-5-2) ;
captures référencées si le chapitre en porte. `securite.tex` : relu ; rangs inchangés (Comptable et Administrateur)
ajoutés à la liste des gestes s'il en tient une, compteurs recomptés. Le prompt de revue nomme le manuel et le PDF
(contrôlé à la release).

## Tâches

- [ ] **T0 — Étape 0 : recontrôler les Dépendances** au code de la branche (84-1, 84-2, 84-3a, 84-4a, 84-3b, 84-4b,
      83-2b, 83-5b fusionnées ? noms réels ?) ; chaque écart et sa résolution au Change Log, ligne lue citée. Si 84-3a ou
      83-5b manquent : **arrêt**, signalé à l'orchestrateur. Points à lire au code, par `grep -nF` : le dépôt d'un
      périmé est-il accusable pour tout écart sauf le réglage changé, qui refuse sans accusé (C-0-15 amendé par C-0-20, 84-3a) ? 84-1 livre-t-elle la
      transition `Reopened → Filed`, `mark_reopened_refiled_in_tx` et le rang 4 « année entière » de
      `lock_for_filing_in_tx` pour un `annual` (C-0-16, A1 ; sinon arrêt) ? 84-3a livre-t-elle
      `enregistrer_brouillon_in_tx` (A3) ? le gel de 84-2 lève-t-il les périodes rouvertes avec la borne
      `reopened_at > filed_at` de la concordance (règle gardée, constat seul, aucun arrêt) ?
      `ANNUAL_RECONCILIATION_FILED` porte-t-elle `{ year, annualReturnId, filedAt, declaredDelta }` sans
      `reopenedBeforeFiling` (84-4a, A2) ? `VatReturnFileDialog` accepte-t-il un texte d'étape 1, une case et un champ
      de corps de plus (AC-22) ? le repère `<!-- 84-6b : pièces (concordance) -->` (ou le panneau de 84-6b) est-il en
      place ? le chemin commun du dépôt (84-3a, C-3a-7, qui ne le dit pas encore) lit-il `filed_at` **après**
      `lock_for_filing_in_tx` (C-0-18 ; AC-12.5) et la réouverture (84-4a, C-4a-16) porte-t-elle `reopened_at` à
      `filed_at` + 1 ms quand l'instant lu ne dépasse pas celui de la concordance (AC-4 de 84-4a) ? sinon, la
      concordance le fait pour son dépôt et l'écart est signalé à l'orchestrateur (constat, aucun arrêt) ; `ecarts` de 84-3a prend-elle bien deux
      `InstantaneDecompte` (AC-12.4) ?
- [ ] **T1 — Tests d'abord**, rouges sans le code : `vat_annual_tests.rs` (AC-2 à AC-8), `vat_annual_e2e.rs` (AC-10 à
      AC-19), Vitest et E2E (AC-23), garde de source (AC-20).
- [ ] **T2 — `kesh-core`** : `vat_annual.rs` (AC-1 à AC-8) ; champ `annual` d'`InstantaneDecompte` (84-1, additif).
- [ ] **T3 — Service** : extraction partagée dans `formulaire_tva.rs` ; `services/concordance_annuelle.rs` (AC-9).
- [ ] **T4 — Routes** : `GET …/annual-reconciliation` (montage `authenticated_routes`, **avant** ou à côté de
      `…/{id}` — l'ordre n'importe pas en axum 0.8, le test le vérifie) ; branche `annual` de `POST /` et de
      `POST /{id}/file` (84-3a) ; bras `annual` du XML ; refus de rectificatif (84-4a) ; refus du type 3 de 83-5b mis à
      jour. (AC-10 à AC-15)
- [ ] **T5 — Erreurs, audit, registres, i18n serveur** (AC-19, AC-25).
- [ ] **T6 — Écran** : `VatAnnualReconciliation.svelte`, `vat-annual.ts`, client d'API, dialogue (AC-21, AC-22).
- [ ] **T7 — Tests frontend, E2E, captures** (AC-23, AC-24).
- [ ] **T8 — Documentation** : `api-external.md`, `rapports-comptables.tex`, `securite.tex` (AC-26, AC-27).
- [ ] **T9 — Mutations** jouées et consignées (rouge constaté, code rétabli).
- [ ] **T10 — Gates** au dernier commit de code : `cargo fmt`, clippy workspace, nextest **complète** (`place.sh 2 …
      nextest.sh 5 final` ; obligatoire si `crates/kesh-db/` est touché, et de toute façon au dernier commit),
      `front.sh 5 final`, E2E partiel (`vat-annual-reconciliation.spec.ts` et les specs de 84-3b/84-4b touchées) sous
      `place.sh 2` ; validation XSD consignée ; ne déclarer que ce qui a tourné, avec ses chiffres.

## Dev Notes

### Ce que cette story ne fait pas
- Pas de comptabilisation du delta ni de paiement (« Comptabiliser et payer », hors de l'epic, C-0-3) : le motif
  « J<année> » est seulement dit au manuel et au dialogue.
- Pas de nouveau gel : la concordance déposée gèle par le moteur de 84-2 (genre non filtré, C-2-8) ; la regel des
  périodes rouvertes (C-0-16) passe par la fonction de 84-1, non par une écriture propre.
- Pas de geste « marquer l'année concordée sans dépôt » ni « enregistrer un décompte déposé hors de Kesh »
  (Q-5-2, Q-5-4).
- Aucune migration ; `kesh-db` n'est touché que si une lecture attendue de 84-1 manque (alors nextest complète).

### Séquence de la création (transaction unique)
```text
tx = pool.begin()
companies FOR UPDATE ; vat_years (company, Y) FOR UPDATE   (helpers de creer_brouillon_in_tx, idempotents)
                                                    (C-0-8 / C-0-13 ; création : ni exercices ni écritures ;
                                                     versions de la période 0 : create_draft_in_tx, rang 4)
c = concordance_annuelle_sur(&mut *tx, acces, aujourd_hui, Y, round_5ct)   // une lecture du grand livre, F_Y, F_p, bases
refus : year_not_ended → déjà déposée / brouillon → not_ready (period_not_filed, period_draft_pending) → no_difference
header = entete_fige_de_la_societe(tx, acces, horloge, dernier jour assujetti de l'année, texte du 280 des lignes du delta) ; c.instantane.header = header   (84-3a, C-3a-22, arbitrage A3 ; instants lus ici, après les verrous, C-0-18)
enregistrer_brouillon_in_tx(tx, acces, horloge, Annual, None, c.instantane, c.lignes)   (84-3a)
    → XML d'essai type 3 → 409/422 ; 84-1 create_draft_in_tx(created_at, Annual, None, …)
audit vat_return.created ; commit
```
Au **dépôt** (AC-12), dans une transaction :
```text
lock_for_filing_in_tx(tx, company_id, id, expected_version)   (84-1 ; rangs 1 à 5 : société, vat_years,
                                       exercices qui chevauchent l'année, TOUTES les versions vat_returns de
                                       l'année (annual, A1), écritures des lignes du delta)
contrôles : statut, version, acknowledgeIrreversible, réglage (settingsChanged), recalcul à l'arrondi de l'instantané,
           périmé (C-0-15) ; filed_at = horloge lue ici, après les verrous
mark_filed_in_tx(tx, company_id, id, user_id, filed_at, xml_sha256)
mark_reopened_refiled_in_tx(tx, company_id, year, id) → versions regelées   (84-1, C-0-16 ; aucun verrou neuf)
audit vat_return.filed (… refiled_return_ids: [{ return_id, period, revision, reopened_at, reopen_reason }]) ; commit
```
La vue de lecture de la transaction s'ouvre à sa première lecture non verrouillante, qui suit les verrous : une
écriture commise avant eux est vue (même raisonnement que 84-3a, « Séquence du dépôt »).

### Pièges
- **`revision` ≠ `version`** (C-0-4) ; la concordance a `revision = 1` et ne se « révise » jamais.
- **La base d'une période** est `filed` **ou** `reopened` : ne pas filtrer `status = 'filed'` (ce serait le filtre du
  gel, non celui de la concordance). `superseded` jamais.
- **500/510** : delta des impôts non arrondis, puis arrondi de la concordance ; jamais la différence des
  `payableRounded` des périodes (la faveur d'arrondi des périodes n'est pas reprise) ; **ni la différence des chiffres
  500 et 510** des formulaires (`payable.max(0)` : non additifs, AC-5.5) — le delta d'un chiffre se calcule partout
  ailleurs par `delta_entre_instantanes`, mais pas ces deux-là.
- **Périmé, accusé, irréversible** : deux accusés distincts (`acknowledgeStale`, `acknowledgeIrreversible`), contrôlés
  dans cet ordre (irréversible avant le recalcul, périmé après) ; le périmé ne se refuse sans accusé possible
  que si le réglage de l'année a changé (C-0-15, amendée par C-0-20) ; le dépôt se fait sur l'instantané, jamais sur le recalcul.
- **Les deux « concordances »** : la `…/concordance` de 83-3 (formulaire contre comptes de TVA) n'a rien à voir ;
  noms de fichiers, de fonctions et de clés : `annual` / `concordance_annuelle`, jamais `concordance` seul.
- **Années partielles** : `from/till` du XML = bornes assujetties ; TVA-0003 en avertissement ; une période non
  requise n'est jamais exigée.
- **Horloge** : `state.horloge` (jour de Zurich) ; jamais `Utc::now()`.
- **Montants** : `Decimal` exacts, chaînes à l'API, jamais `{:.2}`.
- **Le XSD et les montants négatifs** : relu à la validation P1, le type `amountType` du XSD 2.0.0 est un `xs:decimal`
  à deux décimales **sans borne de signe** (seul `percentType`, les taux, a `minInclusive 0`) : un delta négatif est
  valide. Si la validation XSD refuse pourtant un montant négatif, **arrêter** et le signaler à l'orchestrateur — ne
  pas tronquer ni reporter en silence.
- **Lignes du delta** : clé d'agrégation sans `journal_entry_line_id` (AC-5.3) — une clé par ligne crée de faux écarts
  après un `PUT` d'attributs permis.
- **Délais** : `filingDue` et `finalizedOn` ne sont pas ordonnés en périodicité annuelle (AC-7) ; ne jamais déduire
  l'un de l'autre.

### Tests prescrits
- `kesh-core` : AC-2 à AC-8 (tables, propriétés, cas écrits).
- `kesh-api/tests/vat_annual_e2e.rs` : AC-9 à AC-19 ; horloge arrêtée par `common::horloge::avec_horloge` — ⚠️ tout
  scénario « réouverture après le dépôt de la concordance » (AC-15, AC-16 (1), AC-17 (a)) prend un **second** état
  `avec_horloge` sur un instant postérieur pour la réouverture (la borne `reopened_at > filed_at` est stricte ; sous
  la même horloge, 84-4a porte `reopened_at` à `filed_at` + 1 ms, un cas témoin le constate) ; l'ordre des instants
  suit celui des verrous (AC-16 (1)) ; l'aide `horloge_avancee` (instant modifiable par le test, `tests/common/`)
  sert la mutation 20 ; bases
  `#[sqlx::test]` sur le squash (84-1) ; fixtures : réglage effectif convenu, inscription suisse valide, jeu suisse par
  la route d'installation (noms de codes admis dans les tests seulement).
- Frontend : AC-23.

### Mutations prescrites (chacune rougit au moins un test nommé au Change Log)
1. La base d'une période retient seulement `filed` (oublie `reopened`) → AC-10 (T2 rouvert) rougit.
2. La base retient aussi `superseded` → test de propriété (b) avec rectificatif rougit (double compte).
3. `payableRounded` du delta = différence des `payableRounded` des bases → AC-5 (d) rougit.
4. `lignes_du_delta` inverse le signe → AC-5 (c) rougit.
5. Le refus `period_not_filed` retiré → AC-11 rougit.
6. L'accusé d'irréversibilité ignoré → AC-12 rougit.
7. L'accusé du périmé ignoré pour une concordance (refus même avec `acknowledgeStale: true`) → AC-12 (rectificatif intercalé, avec accusé) rougit ; le dépôt d'un périmé sans accusé admis → le même test rougit.
8. Le grand livre lu hors transaction au recalcul du dépôt → AC-17 (c) (vue de lecture tardive de l'AC-12) rougit.
12. `lignes_du_delta` clé par `journal_entry_line_id` → AC-5 (b) (lignes renouvelées par un `PUT` d'attributs) rougit.
13. Le statut des délais teste `finalized` avant `deadline_passed` → AC-7 (lendemain de `filingDue`) rougit.
14. Le dépôt de la concordance sans le verrou des exercices → AC-12 (vue de lecture tardive) rougit.
9. Le bras `annual` du XML rend 1 ou 2 → AC-14 rougit.
10. La notice `ANNUAL_RECONCILIATION_FILED` absente à la réouverture après la concordance → AC-15 rougit ; la
    réouverture d'une version `annual` admise → AC-15 (3) rougit.
11. `delais_de_correction` compte depuis la fin de l'année civile au lieu de l'exercice → AC-7 (exercice juillet–juin)
    rougit.
15. Le dépôt de la concordance oublie la regel (`mark_reopened_refiled_in_tx` non appelée) → AC-12 (regel : T2
    `filed`, `refiled_return_ids`) et AC-17 (a) (période rouverte avant le dépôt gelée après lui) rougissent.
16. La regel hors de la transaction du dépôt (après le commit) → AC-12 (échec injecté après `mark_filed_in_tx`)
    rougit.
17. `ANNUAL_RECONCILIATION_FILED` sans `declaredDelta` après une nouvelle réouverture d'une période regelée → AC-15
    rougit.
18. Le `declaredDelta` de `PERIOD_REOPENED` au dépôt tiré du recalcul au lieu de l'instantané → AC-12 (T3 rouvert après
    la création, périmé accusé) rougit.
19. Le recalcul du dépôt fait à l'arrondi du réglage au lieu de celui de l'instantané → un test AC-12 (brouillon
    préparé sans arrondi aux 5 ct sur une année qui l'a, grand livre inchangé : dépôt sans périmé) rougit.
20. Le `filed_at` du dépôt lu **avant** `lock_for_filing_in_tx` → AC-16 (1) (réouverture gagnante, horloge avancée
    pendant l'attente des verrous : période regelée et non gelée) rougit. *(Annoté le 2026-12-09, revue de code
    P3 : au développement, M20 est gardée par `l_instant_du_depot_est_lu_apres_les_verrous` (horloge avancée
    pendant l'attente de la sentinelle) ; les tests concurrents de l'AC-16 (1) emploient deux horloges arrêtées,
    qui rendent le même instant avant ou après les verrous, et ne discriminent donc pas M20.)*

### Inventaire des sites non résolus
Classe : « un chemin qui choisit une version par période pour la concordance, ou qui produit un XML de type 3 ».
À inventorier à l'étape 0 et au Dev Agent Record (`grep -rn "AnnualReconciliation\|VatReturnKind::Annual\|kind.*annual"
crates/ frontend/src --include=*.rs --include=*.ts --include=*.svelte`), chaque site classé « résolu » ou « angle mort
assumé » :
1. `preparation` (base `filed`/`reopened`) — résolu ici ;
2. le XML (`GET /{id}/xml`, étape du dépôt) — seul producteur du type 3 ; la route du grand livre refuse (AC-14) ;
3. les faits du gel (84-2) — `filed`, genres non filtrés : la concordance gèle, hors des périodes `reopened` avec
   `reopened_at > filed_at` de la concordance (Q-2-5) ;
3-bis. la regel au dépôt (`mark_reopened_refiled_in_tx`, C-0-16) — seul chemin `reopened → filed`, appelé par le dépôt
   d'une concordance seule — résolu ici ;
4. `year_has_filed_period` (84-1) — compte la concordance ;
5. la réouverture (84-4a) et le rectificatif après la concordance — avertissent (AC-15, C-0-12) ; la réouverture et le
   rectificatif d'une concordance — refusés ;
6. la liste `GET /?year=` (84-3a) — porte la concordance dans `returns`, non dans `periods` ;
7. le `.keshbackup`, la restauration et l'export de souveraineté (84-1) — toutes les versions, genre compris.
Un site non classé est un finding de revue.

### Modules et taille (règle de splitting)
*(Recompté à la validation P1, règle des reprises croisées : `frontend` est un paquet, `kesh-i18n` une crate, `docs/`
n'est pas un module.)* La story touche **quatre modules** : `kesh-core` (calcul pur, champ `annual` de l'instantané),
`kesh-api` (service, routes, erreurs, tests, production XML de 83-5b), `kesh-i18n` (quatre catalogues) et `frontend`
(section, dialogue, tests, E2E) ; `kesh-vat` n'est pas touché (le type 3 et les montants signés y sont déjà). `kesh-db`
n'est touché que si une lecture de 84-1 manque (cinq : toujours sous la borne). Aucune dérogation n'est donc requise
par le nombre de modules. ⚠️ **Signal de taille** (déclaré à l'orchestrateur) : 27 critères, serveur et écran, calcul
pur et concurrence — la story est la plus grosse de l'epic. **Décision de l'orchestrateur (rappelée à la validation P2) :
la story reste une seule, pas de 84-5a / 84-5b** (l'epic reste à dix stories) ; la taille se tient par l'ordre des
tâches (T2 à T5 serveur, T6 à T7 écran) et par les réemplois (dialogue, panneau des pièces, notices : AC-21, AC-22).
Le signal reste déclaré : si la revue de code la fait boucler sans converger, le découpage 84-5a (AC-1 à AC-20, AC-25
côté serveur, AC-26) / 84-5b (AC-21 à AC-24, AC-25 côté écran, AC-27) est la ligne de coupe naturelle.

### Références
- Conception `conception-finale.md` (hors dépôt) § 0, § 3.3, § 4, § 5, § 6.1, § 7.2, § 9.2, § 12 TVA-4 (4.5).
- `droit-tva.md` (hors dépôt) § 3.1, § 7.1 à 7.3, § 9.3, § 9.4.
- `_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md` (noms partagés ; ligne 84-5) ;
  `epic-84-choix-autonomes.md` (C-0-3, C-0-4, C-0-6, C-0-7, C-0-8, C-0-10, C-0-12, C-0-13, C-0-14, C-0-15, C-0-16) ;
  fiches 84-1, 84-2,
  84-3a, 84-3b, 84-4a, 84-4b, 84-6a ;
  `83-5b-route-xml.md` C-5b-4, Q-5b-2.
- CLAUDE.md § Review Iteration Rule, § Priorités des défauts, § Test Locally First, § Travailler à plusieurs
  développeurs, § Migration breaking policy (aucune migration ici).

## Dépendances (à recontrôler à la validation et à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 84-1 | `kind = annual` ⇔ `period = 0` (`chk_vat_returns_annual`) ; unicité `(company_id, year, period, current_slot)` (une concordance en brouillon, une déposée) ; `controler_creation` admet `Annual` en période 0 (révision 1) et refuse une seconde concordance déposée ; `create_draft_in_tx` pour `Annual`, `supersedes_id = None` ; `list_by_year`, `find_current_for_period`, `list_lines`, `find_by_id` sur une connexion de transaction ; `InstantaneDecompte` + `instantane_du_formulaire` + `formulaire_de_l_instantane` ; **le champ `annual` s'ajoute à `InstantaneDecompte`** (additif, `format` 1 tant que rien n'est publié) ; `vat_return_lines` sans contrainte de signe (montants du delta négatifs) ; `year_has_filed_period` compte `annual` (C-1-16). **C-0-16, arbitrage A1** : 84-1 livre la **quatrième transition** `Reopened → Filed` (`VatReturnStatus::peut_passer_a`, admise seulement au dépôt d'une concordance ; inventaire C-1-18 `reopened → filed`) et la fonction `mark_reopened_refiled_in_tx(tx, company_id, year, annual_id) -> Vec<VatReturnRecord>` (sans verrou neuf ; `status = 'filed'`, `version + 1` sur les versions `reopened` de l'année, `period >= 1` ; `reopened_at`, `reopened_by`, `reopen_reason`, `filed_at`, `filed_by` inchangés) ; `lock_for_filing_in_tx` d'un `annual` verrouille au rang 4 **toutes** les versions de l'année. T0 le lit au code ; s'il manque : arrêt, À reprendre de 84-1. |
| **D-2** | 84-2 | Une concordance `filed` gèle comme tout décompte (C-2-8) : `VAT_PERIOD_FILED` sur toute date de `[period_start, period_end]` = l'année calendaire ; `VAT_RETURN_FROZEN` sur les écritures de ses lignes ; `VAT_RATE_FROZEN` sur la catégorie et la date de ses lignes — **sauf** (Q-2-5 de 84-2, écrite à la conversion des faits) pour un état dont la date tombe dans une période dont la version courante est `reopened` **avec `reopened_at > filed_at` de la concordance** : ni `Gel::VatPeriodFiled` ni `Gel::VatReturnFrozen` du fait de la concordance. **Cette borne temporelle est la règle** (C-0-16, table des interfaces de l'harmonisation) : une période rouverte avant le dépôt ne le reste plus (regelée au dépôt), si bien que l'impasse relevée à la validation P2 n'existe plus ; T0 n'a plus d'arrêt à faire sur ce point. Noms lus au code : `Gel::VatReturnFrozen`, `Gel::VatPeriodFiled`, `GelFacts.vat_returns_filed: Vec<FiledVatReturn>` (`annual`, `filed_at`), `vat_periods_reopened` (`ReopenedVatPeriod { period_start, period_end, reopened_at }`), lecture `filed_freeze_facts_in_tx`. Cette story s'y range (C-5-14, C-0-16) et n'y touche pas. *(Écart relevé à la validation P2 — la règle symétrique C-5-16 contre la borne de 84-2 — résolu par C-0-16 : la borne de 84-2 est gardée.)* Ce que 84-2 attend de 84-5 (bornes de l'année, lignes comptées dites) est tenu : bornes calendaires 1.1–31.12, lignes = lignes du delta (agrégées, `journal_entry_id` renseigné). |
| **D-3** | 84-3a | `POST /` élargi à `annual` par cette story (84-3a C-3a-5 le prévoit) ; chemin commun `POST /{id}/file` dans lequel s'insère l'accusé d'irréversibilité pour `annual` (le périmé reste **accusable**, C-0-15, sauf réglage changé refusé sans accusé, C-0-20 ; **84-3a doit avoir appliqué C-0-15** à sa C-3a-6 et à son AC-10 — à la validation P2 elle refuse encore sans accusé possible le réglage changé : T0 le relève, À reprendre de 84-3a *(résolu à l'harmonisation de l'epic : 84-3a est alignée sur C-0-15, `acknowledgeable` reste au contrat de `VAT_RETURN_STALE`, toujours `true` à cette date, arbitrage A5 ; puis `false` pour `settings_changed`, C-0-20)*) ; fonction des écarts (AC-10 de 84-3a) réemployée ; bras `annual` de la correspondance `kind → SubmissionType` (C-3a-10) levé ici ; `VAT_RETURN_PERIOD_NOT_ENDED`, `VAT_RETURN_DRAFT_EXISTS`, `VAT_RETURN_ALREADY_FILED`, `VAT_RETURN_STALE` réemployés ; `EXIGENCE_LIRE_DEPOT` ; **ordre des verrous C-0-8 / C-0-13** (société, `vat_years`, exercices de la période au dépôt, `vat_returns`, écritures) pris par 84-3a pour toute version — non plus « société puis décompte » (C-3a-11, remplacé) ; `enregistrer_brouillon_in_tx(tx, acces, horloge, kind, supersedes_id, instantane, lignes) -> Result<VatReturnRecord, AppError>` **livrée par 84-3a** (reçoit un instantané qui porte déjà `header` ; XML d'essai, insertion ; `creer_brouillon_in_tx` repose sur elle, arbitrage A3) et `entete_fige_de_la_societe(tx, acces, horloge) -> Result<EnteteFige, AppError>` (en-tête figé de C-3a-20, calculé avant), appelées par la concordance (AC-11 étape 8) — rien à extraire ici ; `404 VAT_RETURN_NOT_FOUND` (C-0-10) ; `ecarts(&instantane, &lignes_figees, &recalcule, &lignes_recalculees, &EnteteActuel)` (AC-10 de 84-3a) appelée avec deux `InstantaneDecompte` (le recalcul de la concordance en est déjà un), précédée de la comparaison du réglage sous le verrou de `vat_years` (`settingsChanged`), recalcul à l'arrondi de l'instantané (C-3a-9) ; instant du dépôt (`filed_at`) lu après `lock_for_filing_in_tx` (AC-12.5). |
| **D-4** | 84-4a | La fonction **publique** du delta par chiffre `delta_entre_instantanes` (AC-11 et C-4a-13 de 84-4a, `kesh-core`, module de 84-1) ; réouverture d'une version `annual` refusée (`annual_not_correctable`) ; **C-0-12** : la réouverture d'une période après une concordance déposée **passe avec un avertissement** — notice `ANNUAL_RECONCILIATION_FILED` (`{ year, annualReturnId, filedAt, declaredDelta }`, AC-5 et AC-6 de 84-4a ; arbitrage A2 : `reopenedBeforeFiling` retiré ; `declaredDelta` = `[{ box, amount }]` non nuls de D_p, calculé par cette story depuis `InstantaneDecompte.annual`, AC-15) ; audit `vat_return.reopened` + `declared_delta`. **C-0-14** (tranché par l'orchestrateur) : la concordance **admet** une période rouverte sans rectificatif et ne refuse que pour un brouillon en attente (C-5-3) ; 84-4a ne refuse pas la concordance pendant une réouverture. Le scénario de concurrence AC-17 (4) de 84-4a est porté ici (AC-16 (1)). |
| **D-5** | 84-3b | La vue « année » de `/vat` avec la liste des décomptes et le statut des périodes ; le dossier de fonctionnalité (attendu `lib/features/vat-returns/`) et son client d'API (création, dépôt, suppression, téléchargement du XML) ; le geste « Préparer le dépôt » d'une période (lien depuis `blocking`) ; le composant de proposition du verrou de période `VatBooksLockProposal.svelte` (`booksLock`, `onDone`) ; `VatReturnFileDialog.svelte`, `VatReturnDeleteDialog.svelte`, `canWriteVatReturns(role)`, `vatReturnKindLabel` ; l'aide E2E `fileVatReturnViaApi(ctx, year, period)` (`frontend/tests/e2e/helpers/vat-form-fixtures.ts`) ; la cause « décompte déposé » au formulaire d'écriture. |
| **D-6** | 84-4b | L'historique et l'état *rouverte* d'une période à l'écran ; la sous-section manuel « Corriger un décompte déposé » (`sec:decompte-tva-corriger`, créée par 84-4a, complétée par 84-4b) avant la nôtre ; aucune aide E2E attendue de 84-4b (`fileVatReturnViaApi` de 84-3b suffit). |
| **D-7** | 83-2b | La page `/vat`, `vat-form-labels.ts` (libellés des chiffres), les formateurs de montants, `EntryLink` et le Retour. |
| **D-8** | 83-1b | `formulaire_tva_et_entree_sur` (`formulaire_tva.rs:112`) se laisse extraire en une fonction par `PeriodeCalendaire` sans changer son contrat (tests de 83-1b verts) ; `periodes_de_l_annee_tva` inchangée. |
| **D-9** | 83-5b | La production pure `(FormulaireTva, Entete, Rounding)` (84-3a D-3 (d)) accepte `SubmissionType::AnnualReconciliation` et des montants négatifs ; la fonction de nom de fichier reçoit le suffixe `-concordance` ; la route du grand livre garde son refus du type 3 (`details` enrichi ici) ; le texte du 280 tiré du formulaire de l'année ; le test XSD réemployé pour le type 3. |

## Choix autonomes et questions produit

- **C-5-1 — Delta = grand livre de l'année − Σ des dernières versions déposées**, calculé par la **même** fonction que
  le formulaire (période `numero = 0`) et la fonction du delta de 84-4a ; le delta par période est affiché, et leur
  égalité contrôlée (notice si elle manque). Alternative : Σ des deltas par période comme seule source ; écartée (la
  conception compare « au grand livre de l'année »). Réversible.
- **C-5-2 — L'instantané d'une concordance porte le delta**, ses lignes sont les **lignes du delta** signées : le XML
  sort du chemin commun de 84-3a sans conversion propre, et le gel de 84-2 voit les écritures corrigées.
  Alternative : lignes = tout le grand livre de l'année (instantané incohérent avec ses chiffres). Réversible avant
  publication.
- **C-5-3 — Une période rouverte sans rectificatif est admise** ; sa base est la version rouverte ; elle reste
  `reopened` après la concordance, **non gelée** par elle (84-2 Q-2-5 ; sort précisé par C-5-15). Suit la conception
  § 4 et C-0-14. Q-5-1. *(Remplacé par C-0-16 / harmonisation de l'epic, sur la seconde moitié : la période rouverte
  est admise et sa base est la version rouverte, mais au dépôt de la concordance elle repasse `filed`
  (`mark_reopened_refiled_in_tx`, 84-1) et se trouve regelée ; elle se rouvre de nouveau pour une correction
  ultérieure.)*
- **C-5-4 — Code neuf `VAT_ANNUAL_RECONCILIATION_NOT_READY`** (raisons `period_not_filed`, `period_draft_pending`,
  `no_difference`), hors des noms partagés : aucun code partagé ne dit « la concordance ne peut pas encore se
  préparer ». Une période requise sans version déposée est un **refus** (certitude : le delta compterait la période
  entière, deux fois si elle a été déposée hors de Kesh). Q-5-2.
- **C-5-5 — Delta nul : pas de brouillon** (`no_difference`) — « rien à déposer si rien n'est faux ». Q-5-4.
- **C-5-6 — 500/510 du delta** = delta des impôts non arrondis, arrondi selon le réglage de la concordance ; la faveur
  d'arrondi des périodes n'est pas reprise.
- **C-5-7 — Accusé `acknowledgeIrreversible: true` exigé au dépôt** d'une concordance (`409 VAT_ANNUAL_IRREVERSIBLE`
  sinon, code neuf) : l'avertissement « ne se corrige plus » atteint aussi les clients de l'API. Alternative :
  avertissement à l'écran seul. Réversible.
- **C-5-8 — Concordance périmée : accusé possible, sauf réglage changé (amendé par C-0-20)** *(réécrit à la validation P2, C-0-15 de l'orchestrateur ;
  la première rédaction refusait sans accusé possible, `acknowledgeable: false`)*. « J'ai déposé cette concordance »
  enregistre un fait, comme le dépôt d'une période : le fichier du delta est déjà parti au portail ; le refuser forcerait
  à supprimer le brouillon et à en préparer un autre qui ne dirait plus ce qui a été envoyé. Le dépôt se fait donc
  **sur l'instantané**, avec accusé (`acknowledgeStale`), l'avertissement « rectificatif probable » (écrit à l'audit) et
  l'accusé d'irréversibilité en plus (C-5-7). Ce qui reste refusé (certitude) : version optimiste périmée, décompte qui
  n'est plus un brouillon. L'irréversibilité est déjà portée par l'accusé de C-5-7 et par la voie de repli que C-0-12
  laisse ouverte (le rectificatif de la période) ; elle ne justifie pas de refuser d'enregistrer un fait.
  *Amendé par C-0-20 (revue de code P1 de 84-3a)* : le réglage de l'année changé ou supprimé depuis le brouillon
  (`settingsChanged`) refuse aussi, sans accusé possible (`acknowledgeable: false`, `reason: { code:
  "settings_changed" }`) : déposer rendrait l'année « déposée » sur un réglage qu'on ne pourrait plus rétablir.
- **C-5-16 — Gel d'une période rouverte : la règle symétrique** *(validation P2)*. Une période dont la version courante
  est `reopened` n'est gelée par la concordance **ni** pour les lignes codées ni pour les écritures comptées, qu'elle
  ait été rouverte avant ou après le dépôt de la concordance. Motif : une période rouverte avant le dépôt qui resterait
  gelée n'aurait aucun remède (sa version ne se rouvre plus ; la concordance ne se rouvre pas) alors que C-0-12 et
  l'art. 72 al. 2 LTVA gardent la voie du rectificatif ; le double compte que redoutait la règle asymétrique existe
  déjà par le rectificatif (C-0-12, notice `declaredDelta`). Alternative : la borne temporelle `reopened_at >
  filed_at` de 84-2 (en vigueur à la validation P2 de 84-2) ; écartée (impasse). Réversible. **Contredit 84-2 tel
  qu'écrit** : À reprendre de 84-2 (AC-3, Q-2-5, M12) ; question Q-5-7. *(Remplacé par C-0-16 / harmonisation de
  l'epic : la borne temporelle de 84-2, `reopened_at > filed_at` de la concordance, est **gardée** ; l'impasse
  disparaît parce qu'aucune période ne reste rouverte au dépôt — elle y est regelée. Règle vivante : une période dont
  la version courante est `reopened` avec `reopened_at > filed_at` de la concordance n'est pas gelée par elle ; toute
  autre date de l'année l'est.)*
- **C-5-9 — Délais calculés à la lecture, non stockés**, depuis les exercices de Kesh qui chevauchent l'année civile
  (un délai par exercice, le plus proche d'abord ; à défaut, fin de l'année civile, signalée comme supposée) ; lus hors
  transaction (signal). Aucun ne bloque.
- **C-5-10 — La route XML du grand livre garde le refus du type 3** (`needs_filed_returns`), `details` et message
  renvoyant à la concordance annuelle : le type 3 est servi, mais seulement depuis une concordance (un delta ne sort
  pas d'une période). Ajout seul au contrat.
- **C-5-11 — Route de lecture `GET /api/v1/vat-returns/annual-reconciliation?year=`** (route statique à côté de
  `{id}`, précédent `vat-codes/swiss-set`), hors des noms partagés, motivée : la comparaison se lit avant tout
  brouillon. Alternative : sous `/vat-periods/{year}/…` (moins clair : elle lit des dépôts).
- **C-5-12 — Année non finie : refus de préparer** (`VAT_RETURN_PERIOD_NOT_ENDED`, réemployé), la lecture restant
  servie (provisoire). Exercice encore ouvert : notice seule (`FISCAL_YEAR_OPEN`).
- **C-5-13 — Rangs** : préparer et déposer une concordance, Comptable et Administrateur (rangs du dépôt de 84-3a) ;
  l'irréversibilité est portée par l'accusé, non par un rang. Q-5-3.
- **C-5-14 — Gel de la concordance : la règle de 84-2, sans qu'elle soit écrite ici** *(réécrit à la validation P1,
  précisé à la P2)*. La concordance
  gèle par date (l'année) et par ses lignes, sauf sur les dates d'une période dont la version courante est `reopened`,
  avant comme après son dépôt (C-5-16 ; C-0-12 : « se lève comme les autres par la réouverture de la période
  concernée » ; 84-2 Q-2-5 et C-2-8 pour le moteur — mais **84-2 borne aujourd'hui dans le temps** ce que C-5-16 ne
  borne pas, D-2). Cette story n'écrit aucune règle de gel. *(La première rédaction proposait de ne dégeler que les
  périodes rouvertes **après** la concordance et de geler toujours ses lignes : une période restée rouverte au dépôt
  aurait été murée pour de bon — sa version, déjà `reopened`, ne se rouvre plus, et son rectificatif n'aurait pu porter
  aucune correction —, ce qui contredisait C-0-12 et Q-2-5.)* *(Harmonisation de l'epic, C-0-16 : la règle de 84-2
  est la borne temporelle `reopened_at > filed_at` de la concordance, gardée ; « avant comme après son dépôt » et le
  renvoi à C-5-16 ne valent plus — une période rouverte avant le dépôt y est regelée. Le reste de l'entrée vaut : cette
  story n'écrit aucune règle de gel.)*
- **C-5-15 — Sort des périodes encore rouvertes au dépôt de la concordance (C-0-14).** Elles restent `reopened`
  (aucune transition neuve dans 84-1) et écrivables (C-5-14) ; leurs corrections sont déclarées par la concordance, qui
  fige le delta déclaré par période D_p dans `annual.basis`. Pour qu'un rectificatif ultérieur ne compte pas deux fois
  ce qu'elle a déclaré **sans que l'utilisateur le sache** : notice `PERIOD_REOPENED` au dépôt (« aucun rectificatif
  n'est nécessaire pour ces corrections ») et `declaredDelta` dans la notice `ANNUAL_RECONCILIATION_FILED` de toute
  réouverture ou de tout rectificatif ultérieur de la période (AC-15). Le XML de type 2 reste la période entière
  (substitution, 84-4a AC-6 : « ne retranche rien ») ; le retranchement de D_p est la question Q-5-6. Kesh ne refuse
  pas (rien n'est certain : l'AFC peut avoir besoin du rectificatif). Alternatives : refuser la concordance pendant
  une réouverture (contredit C-0-14) ; geler la période rouverte (première rédaction de C-5-14, écartée) ; faire passer la version rouverte
  à un statut neuf au dépôt (transition hors de 84-1, sans gain). Réversible. *(Remplacé par C-0-16 / harmonisation de
  l'epic, arbitrage A1 : au dépôt, dans la même transaction, les versions de l'année encore `reopened` repassent
  `filed` — séquence `lock_for_filing_in_tx` (rang 4 = toutes les versions de l'année) → contrôles →
  `mark_filed_in_tx` → `mark_reopened_refiled_in_tx(tx, company_id, year, annual_id)`, transition `Reopened → Filed`
  livrée par 84-1 ; `reopened_at`, `reopen_reason` restent ; audit `refiled_return_ids: [{ return_id, period, revision,
  reopened_at, reopen_reason }]` (forme fixée ensuite par C-0-17) ;
  la période regelée est gelée comme après un rectificatif ; notice `PERIOD_REOPENED` : « ces périodes rouvertes sont
  regelées au dépôt de la concordance ; leurs corrections sont déclarées par elle ». Une correction ultérieure passe
  par une nouvelle réouverture, dont le rectificatif porte `ANNUAL_RECONCILIATION_FILED { year, annualReturnId,
  filedAt, declaredDelta }`.)*
- **C-0-16 (rappel, registre de l'epic) — Regel des périodes rouvertes au dépôt de la concordance.** Règle vivante de
  cette story, qui remplace C-5-15 et C-5-16 : voir § « Le modèle », AC-12 étapes 1 et 5, AC-15, AC-17 (a). Elle
  rend sans objet la notion de période « restée rouverte » après le dépôt : `booksLock.canAdvance` ne dépend plus
  d'une période rouverte (aucune ne le reste), et `ANNUAL_RECONCILIATION_FILED` ne porte plus `reopenedBeforeFiling`
  (arbitrage A2).
- **C-5-17 — Après le dépôt, la lecture montre aussi ce que la concordance a déclaré** *(validation P3)*. La
  comparaison du moment (dernière version déposée de chaque période contre le grand livre) compterait, sans autre
  indication, le delta déjà déclaré comme un écart ouvert. Kesh ajoute `declared` (par chiffre et au solde, lu dans
  l'instantané de la concordance déposée), `periods[].declaredDelta` et `periods[].changedSinceAnnual`, et l'écran une
  colonne *Déclaré par la concordance* ; il ne soustrait rien, car la soustraction supposerait tranchée Q-5-6 (le
  rectificatif d'une période après la concordance reprend la période entière). Alternatives : masquer la comparaison
  après le dépôt (on ne verrait plus une erreur trouvée ensuite, qui se corrige par rectificatif, C-0-12) ; soustraire
  le déclaré (faux pour une période rectifiée depuis). Réversible (champs additifs).
- **C-5-18 — Repli du portail pour le type 3 : le tableau des différences imprimé** *(validation P3)*. La conception
  (§ 5, risque 4) fait du PDF de Kesh le modèle d'une saisie manuelle si le portail refuse l'import ; le PDF du
  formulaire d'une période ne porte pas le delta. Cette story ne crée pas de PDF de la concordance (un module de
  rapport de plus, hors de la taille de la story) : le tableau de la section, imprimable, en tient lieu, et la notice
  `PORTAL_IMPORT_UNCONFIRMED` le dit. Alternative : un PDF du delta au format du formulaire (`kesh-report`) ; à
  ouvrir en issue par l'orchestrateur si le portail refuse le type 3 à l'usage. Réversible.
- **C-5-19 — La regel s'écrit à l'audit de la concordance seule** *(validation P3, constat ; tranché par C-0-17 de
  l'orchestrateur, validation P4)*. `refiled_return_ids: [{ return_id, period, revision, reopened_at, reopen_reason }]`
  figure dans les `details` de `vat_return.filed` de la concordance, et aucune action d'audit neuve n'est ajoutée (le
  fichier d'epic n'en déclare pas : un seul geste, une seule entrée) ; une recherche d'audit par l'entité de la
  version regelée ne la trouve donc pas sous son propre id. Le détail `GET /{id}` de la version regelée garde
  `reopenedAt` et `reopenReason` avec `status = filed`, ce qui la signale. Réversible.
- **C-5-20 — En-tête figé de la concordance : le jour et le texte du 280** *(validation P4)*. C-3a-22 fait de
  `entete_fige_de_la_societe(tx, acces, horloge, jour, texte_280)` une fonction à cinq arguments et laisse à 84-5 de
  dire `jour` et `texte_280` (« le texte qu'elle décide, `None` admis »). `jour` = le dernier jour assujetti de l'année
  (`period.till` de l'instantané : l'UID est celui de l'inscription qui couvre ce jour, comme pour une période). `texte_280`
  = la fonction de texte de 83-5b (C-5b-11 : libellés distincts des codes, triés, joints par `; `, 50 caractères)
  appliquée aux **lignes du delta** au chiffre 280, `None` si le delta du 280 est nul ; la crate admet un texte de
  0 à 50 caractères (`checks.rs:297-298`). T0 lit la signature de cette fonction (si elle ne prend que le formulaire et
  son entrée, on lui passe une entrée réduite aux lignes du delta). Alternative : toujours `None` ; écartée (le portail
  verrait un chiffre 280 sans texte). Réversible.
- **C-5-21 — `changedSinceAnnual`** *(validation P4)*. La version de base d'une période ne change pas à la seule
  réouverture (même `returnId`, même `revision`, statut `reopened`), et comparer le statut ferait croire changée une
  période regelée au dépôt (`annual.basis` porte le statut compté, `reopened`, alors qu'elle est devenue `filed`).
  Règle : `(returnId, revision)` ≠ ceux de `annual.basis` **ou** (`status = reopened` **et** `reopened_at >
  annual.filedAt`). Fonction pure de `vat_annual.rs`, testée sur : inchangée, regelée au dépôt, rouverte depuis,
  rouverte puis rectifiée. Réversible (champ de lecture).
- **Q-5-1 — Période rouverte et concordance.** Corriger l'erreur dans la période rouverte et la déclarer par la
  concordance, sans rectificatif (conception § 4), ou exiger le rectificatif d'abord (84-4a D-4) ? **Suivi : la
  conception** (admis, notice `PERIOD_REOPENED`).
- **Q-5-2 — Période déposée hors de Kesh** (avant l'adoption de Kesh, sur papier ou au portail). La concordance est
  refusée (`period_not_filed`). Faut-il un geste « enregistrer un décompte déposé hors de Kesh » (chiffres saisis,
  pièce jointe) ? **Suivi : refus ; issue à ouvrir par l'orchestrateur** ; limite au manuel et aux notes de version.
- **Q-5-3 — Réserver le dépôt d'une concordance à l'Administrateur ?** **Suivi : non** (Comptable aussi, accusé exigé).
- **Q-5-4 — Delta nul** : refuser le brouillon (rien à déposer) ou permettre de « marquer l'année concordée » pour la
  fermer dans Kesh ? **Suivi : refus** ; le geste de fermeture sans dépôt, s'il est voulu, en issue.
- **Q-5-5 — Délai d'un exercice qui ne coïncide pas avec l'année civile** : tous les délais affichés, le plus proche en
  tête. Convient-il ? **Suivi : oui.**
- **Q-5-7 — Période rouverte avant le dépôt de la concordance : gelée ou non ?** *(validation P2)* La fiche 84-2 la
  garde gelée (borne `reopened_at > filed_at`), cette fiche la laisse écrivable (C-5-16). **Suivi : écrivable** (sans
  quoi aucune correction n'y entrerait plus ; son rectificatif redéclarerait de toute façon le delta déclaré, signalé).
  À confirmer par l'orchestrateur ; si 84-2 est maintenue, AC-17 (a) et le scénario de l'AC-15 « période encore rouverte
  au dépôt » changent. **Tranché par C-0-16** (harmonisation de l'epic) : ni gelée-et-murée ni écrivable — la période
  est regelée au dépôt (`filed`), la borne de 84-2 est gardée, et une correction ultérieure passe par une nouvelle
  réouverture ; AC-15 et AC-17 (a) réécrits en conséquence.
- **Q-5-6 — Rectificatif d'une période après la concordance** *(validation P1, C-0-14)*. Le rectificatif (type 2) se
  substitue au dépôt de la période ; si l'AFC tient la concordance à part, il redéclare le delta D_p que la
  concordance a déjà déclaré pour cette période. Faut-il que Kesh prépare alors un type 2 de `F_p − D_p` (ce que
  l'AFC n'a pas encore reçu) au lieu de `F_p` ? Aucune page de l'AFC ne le dit. **Suivi provisoire : non** — le type 2
  reste la période entière (84-4a), Kesh avertit avec le montant (`declaredDelta`) ; la sur-déclaration se corrige par
  contestation, une sous-déclaration serait plus grave. À confirmer par le mainteneur ou l'AFC ; une issue à ouvrir par
  l'orchestrateur. *(Harmonisation de l'epic, C-0-16 : la question vaut désormais pour le rectificatif d'une période
  regelée puis rouverte de nouveau après la concordance ; la notice qui avertit est `ANNUAL_RECONCILIATION_FILED`
  avec `declaredDelta`, arbitrage A2.)*

## Notes de version (à assembler à la release)

- **Ajouté** — La **concordance annuelle** de la TVA : Kesh compare, chiffre par chiffre, la dernière version déposée
  de chaque période au grand livre de l'année, liste les écarts par chiffre, par période et par ligne, signale le délai
  de l'art. 72 LTVA (période du 180e jour après la fin de l'exercice, finalisation au 240e) et prépare le **seul delta**
  en XML eCH-0217 `typeOfSubmission = 3` (`GET /api/v1/vat-returns/annual-reconciliation?year=…`, `POST
  /api/v1/vat-returns` avec `kind: "annual"`, section « Concordance annuelle » de l'écran du décompte). Une erreur se
  corrige à sa date dans sa période rouverte, et la concordance la déclare.
- ⚠️ **Irréversible** — Le dépôt d'une concordance exige un accusé (`acknowledgeIrreversible`) ; une concordance ne se
  corrige plus et ne se dépose qu'une fois par année ; elle gèle ce qu'elle compte, hors des périodes rouvertes après son dépôt. Rouvrir
  ensuite une période reste permis, avec un avertissement (le rectificatif pourrait redéclarer le delta déjà déclaré,
  montant affiché). Une période encore rouverte au dépôt est regelée par lui : ses corrections sont déclarées par la
  concordance, et une correction ultérieure passe par une nouvelle réouverture. Une concordance dont les livres ont changé depuis la préparation se dépose quand même, sur ce qui a été
  envoyé, avec un accusé et un avertissement (le fichier est déjà parti au portail).
- **Contrat de l'API** — ajouts : la route de lecture, `kind = annual`, codes `VAT_ANNUAL_RECONCILIATION_NOT_READY` et
  `VAT_ANNUAL_IRREVERSIBLE`, notice `ANNUAL_RECONCILIATION_FILED` à la réouverture et au rectificatif (avec
  `declaredDelta`), `basisChanged` et `blocking` de `VAT_RETURN_STALE` (accusables, sauf réglage changé : C-0-20), `declared` et `changedSinceAnnual` à la lecture d'une année dont la concordance est déposée ; le **type 3 est servi** depuis une concordance (fin de la limite de l'Epic 83) ; la route XML du
  grand livre garde son refus du type 3 et renvoie à la concordance.
- **Limites** — une période déposée hors de Kesh empêche la concordance (Q-5-2) ; un delta nul ne se dépose pas ;
  l'import du type 3 au portail n'est confirmé par aucune page de l'AFC (si le portail le refuse, le tableau des différences de l'écran, imprimé, sert de modèle à la saisie manuelle ; la concordance n'a pas de PDF propre) ; la
  comptabilisation et le paiement de la différence (motif « J<année> ») suivent avec « Comptabiliser et payer ».

## Dev Agent Record

### Agent Model Used

Agent de développement de l'orchestrateur (mode non interactif) ; l'écran a été écrit par un sous-agent sous sa direction, sur un brief et un contrat serveur écrits, relu et commité par l'agent principal.

### Debug Log References

Journaux hors dépôt : `kesh-gate-logs/epic-tva/epic-84/e845/` (`core*.log`, `check*.log`, `cible1.log`, `cible2.log`, `mut*.log`, `mutA.log`, `clippy*.log`, `final/`, `final*.log`, `e2e-final*`).

### Completion Notes List

**Étape 0 (T0), lignes lues au code** (tête de départ `5e2c5b77e`) :
- C-0-20 : `depots_tva.rs`, `Ecarts::acknowledgeable` = `!self.settings_changed` ; `ecarts_du_brouillon_in_tx` pose `reason: { code: "settings_changed" }` sans recalcul — repris tel quel par la concordance (`ecarts_de_la_concordance_in_tx`).
- 84-1 : `VatReturnStatus::peut_passer_a` admet `(Reopened, Filed)` (`vat_returns.rs:134`) ; `mark_reopened_refiled_in_tx(tx, company_id, year, annual_id)` (`repositories/vat_returns.rs:635`) ; `lock_for_filing_in_tx` d'un `annual` verrouille au rang 4 toute l'année (`period = None` si `annuel`, `:440-447`) et au rang 3 les exercices de 1.1–31.12 (bornes `period_start/end` = bornes calendaires de l'instantané). Aucun arrêt.
- 84-3a : `enregistrer_brouillon_in_tx(tx, acces, horloge, kind, supersedes_id, instantane, lignes)` et `entete_fige_de_la_societe(tx, acces, horloge, jour, texte_280)` (cinq arguments) présents ; `ecarts(&instantane, &lignes_figees, &recalcule, &lignes_recalculees, &EnteteActuel)` prend deux `InstantaneDecompte` ; `filed_at` lu après `lock_for_filing_in_tx` (« Étape 7 … après les verrous (C-0-18) », `routes/vat_returns.rs`). `creer_brouillon_in_tx` ne prend que le rang 1 (reprises croisées, l. 54) : la concordance fait de même.
- 84-2 : borne stricte `r.reopened_at > d.filed_at` (`freezes.rs:596`) — constat, gardée.
- 84-4a : `ANNUAL_RECONCILIATION_FILED { year, annualReturnId, filedAt, declaredDelta: [] }` sans `reopenedBeforeFiling` (`notices_d_etat`) ; `instant_de_reouverture` porte `filed_at + 1 ms`. `declaredDelta` est désormais calculé ici.
- 83-5b : `texte_du_280(f, codes)` ne prend que le formulaire et ses codes : la concordance lui passe le formulaire de l'année réduit aux lignes des écritures du delta au 280, chiffres remplacés par ceux du delta (C-5-20).
- 84-3b n'était pas fusionnée dans l'epic : `story/84-3b-depot-ecran` (tête `231d57e51`, revue de code P1 remédiée) a été fusionnée dans cette branche (`b9aa977a6`, conflits résolus par union : catalogues, `loader.rs`, `sitesTotal`). `VatReturnFileDialog` n'avait ni texte d'étape 1, ni case, ni champ de corps de plus : propriétés facultatives ajoutées (AC-22).
- 84-4b, 84-6b : non développées — repère `<!-- 84-6b : pièces (concordance) -->` posé ; AC-21 (9) et le cas de `vat-return-correction.spec.ts` non faits (voir Écarts).
- Reprises croisées lues : l. 9, 12, 18, 23-26, 33, 36, 40-44, 52-60, 63-66 ; interfaces partagées § 1 à § 7 et arbitrages A1, A2, A3, A7, A9, A12. Noms employés tels quels.

**Inventaire des sites non résolus** (`grep -rn "AnnualReconciliation\|VatReturnKind::Annual\|kind.*annual"`) : 1 `preparation` — résolu ; 2 XML (`type_de_depot` → type 3 ; route du grand livre refuse, `annualReconciliation`) — résolu ; 3 faits du gel (84-2) — inchangés, borne gardée ; 3-bis regel (`mark_reopened_refiled_in_tx` appelée par le dépôt d'un `annual` seul) — résolu ; 4 `year_has_filed_period` — inchangé (84-1) ; 5 réouverture et rectificatif après la concordance — avertissent (`declaredDelta` calculé), réouverture d'un `annual` refusée (84-4a) ; 6 liste `GET /?year=` — concordance dans `returns` (testé) ; 7 sauvegarde et export — inchangés (84-1), angle mort non retesté ici.

**Mutations jouées** (code rétabli, `kesh-core` revert : 899/899 verts) : M1 (base `filed` seule) → `la_preparation_table_des_cas` ; M3 (`payableRounded` = différence des arrondis) → `le_payable_arrondi_du_delta…`, `propriete_b…`, `propriete_d…` ; M4 (signe inversé) → sept tests dont `propriete_c_et_d…` ; M12 (clé par ligne) → `la_cle_des_lignes…`, `propriete_b…` ; M13 (ordre du statut) → `le_statut_veille_jour_lendemain` et deux autres ; M11 (fin de l'année civile) → `delais_exercice_juillet_juin_deux_delais` ; lot A (une exécution, lignes de panique distinctes) : M6 (accusé ignoré) → `le_depot_exige_l_accuse_puis_regele_le_t2` ; M17 (`declaredDelta` vide) → `apres_la_concordance_le_gel_puis_la_reouverture_qui_avertit` ; M5 (`period_not_filed` retiré) → `la_creation_et_ses_refus_dans_l_ordre`. **Survivante** : M19 (recalcul à l'arrondi du réglage) — `ecarts` de 84-3a ne compare pas `totals.payableRounded`, donc un arrondi différent ne fait naître aucun faux périmé : la mutation est équivalente (le risque que la fiche voulait couvrir n'existe pas). **Non jouées** : M2 (sans objet : la base est une seule version par période, choisie à la révision la plus haute), M7, M8, M9, M10, M14, M15, M16, M18, M20 (temps de compilation ; M14 ne rougirait pas le test « vue de lecture tardive » tel qu'écrit : l'insertion de l'autre écrivain tient déjà le verrou partagé de la clé étrangère sur la société, le dépôt attend dès sa sentinelle).

**Écarts à la fiche** :
1. Tests `kesh-core` écrits avec le code, non avant : le rouge n'a pas été constaté avant le code ; les mutations tiennent lieu de preuve que les tests mordent. Tests serveur écrits avant leur première exécution, rouges au premier passage pour leurs propres défauts (5 sur 1071), corrigés.
2. `somme_des_instantanes(modele, parties)` et `instantane_de_la_concordance(f_annee, bases, lignes, round_5ct)` prennent un argument de plus que la fiche (le modèle de la somme vide ; les lignes du delta pour filtrer corrections et parts non déductibles) ; `ExerciceResume` porte `closed` (notice `FISCAL_YEAR_OPEN`) ; `ecart_de_ventilation(d, bases, sans_base)` reçoit les F_p des périodes sans base ; `concordance_annuelle_sur` prend `round_5ct: Option<bool>` (`None` → réglage).
3. Lecture : lignes par taux en `{ box, category, rate, filedBase, ledgerBase, deltaBase, filedTax, ledgerTax, deltaTax }` ; `periods[].linesDelta` = nombre de lignes du delta datées de la période ; `periods` couvre toutes les périodes de la périodicité (`required`).
4. Notices de la concordance traduites côté serveur sous `vat-return-notice-*` (patron `cle_de_la_notice` de 84-4a) et côté écran sous `vat-returns-annual-notice-*` (le lint de propriété refuse une clé serveur à l'écran).
5. AC-21 (9) et le cas ajouté à `vat-return-correction.spec.ts` (84-4b) non faits : 84-4b non développée ; `ANNUAL_RECONCILIATION_FILED` porte bien `declaredDelta` côté serveur, son affichage reste à 84-4b.
6. AC-24 : captures 07 et 08 non prises (01 à 06 et 09 prises par la spec E2E) ; AC-16 (1) et (2) (concurrence dépôt/réouverture avec horloge avancée) non écrits ; AC-16 (3) et la vue de lecture tardive écrits. *(Annoté le 2026-12-09, revue de code P2 : AC-16 (1) et (2) sont désormais écrits, deux branches chacun, en deux connexions réellement simultanées ordonnées par la sentinelle — voir le Change Log « Revue de code P2 ».)*
7. Validation XSD du type 3 non consignée (le XML de la concordance passe `kesh_vat::generate` par l'essai de la création ; aucun test XSD dédié n'a été ajouté). *(Annoté le 2026-12-09, revue de code P2 : test `le_xml_d_une_concordance_est_valide_contre_le_xsd` ajouté à la revue P1, ignoré par défaut, rejoué au gate local avec le XSD 2.0.0 : « valide » (`r1-xsd.log`).)*
8. Deux assertions de 84-3b changées par l'arbitrage A7 (`VAT_RETURN_NOTICE_CODES` vide → `['PERIOD_REOPENED']` ; sonde de notice inconnue `PERIOD_REOPENED` → `W_Z`) ; une de 84-1 (`annual` n'est plus un champ inconnu) ; une de 83-5b (`details` du refus du type 3 gagne `annualReconciliation`).

**Gates réellement exécutés** (place 2, dev4) :
- `cargo fmt --all -- --check` : vert (au dernier commit de code).
- clippy workspace `-D warnings` (`clippy2.log`) : vert, à `3ea9c8621` + lifetime élidé (`17f641365`).
- `kesh-core` (`core5.log`, puis `core-restaure.log` après mutations) : 899/899.
- nextest ciblées : `cible1` 1066/1071 (5 rouges, défauts des tests eux-mêmes, corrigés) ; `cible2` 1144/1144 (vat_annual_e2e, vat_returns_e2e, vat_returns_corrections_e2e, vat_xml_e2e, vat_return_freezes_e2e, textes_coherents, audit_route_registry, lib kesh-api).
- **nextest complète** (`final.log`, profil ci, à `17f641365`) : **8719 exécutés, 8716 passés, 3 rouges, 27 ignorés** — `services_motif::ac10_vi_services_sans_axum_ni_app_state` (compte de fichiers de `services/`, 22 → 23) et deux gardes de `kesh-i18n` (`les_prescriptions_de_reouverture_*`, clé `vat-returns-annual-file-irreversible` à exempter) ; corrigés par `15f519ee0` (tests seulement), rejoués en ciblé (`final2-cible.log`) : **72/72**. La suite complète n'a pas été rejouée après ce commit de tests.
- `front.sh 5 final` (à `3ea9c8621`) : check vert (0 erreur, 31 avertissements hors périmètre), lint-i18n-ownership vert, build vert, **test:unit 8310/8312** (467 fichiers) — deux compteurs de `i18n-libelle-en-dur.test.ts` (232 → 237, conforme 206 → 211), relevés par la garde et corrigés (`17f641365`), fichier rejoué 41/41 ; dossier `vat-returns/` rejoué 122/122 après le correctif d'accessibilité (`775791916`), `npm run check` vert.
- **E2E partiel** (`e2e-final2`, au dernier commit de code `775791916`) : **5/5** — `vat-annual-reconciliation.spec.ts`, `vat-returns.spec.ts`, `vat-form.spec.ts`, `journal-entry-freezes.spec.ts` (2). La première exécution (`e2e-final`) rendait `vat-form.spec.ts` rouge sur une violation axe (`list` : `role="status"` sur des `li` de la section) — corrigée.
- Captures (thème clair) : `kesh-gate-logs/epic-tva/epic-84/84-5/captures/` — 01 à 06 et 09 (07 délai dépassé et 08 sans différence non mises en scène).

**Choix** (à reporter au registre) : C-5-22 — le dépôt d'une concordance passe par le même handler que tout dépôt (bras `annual`), sans `retry` propre (84-3a enveloppe déjà `POST …/file`) ; la création n'est pas enveloppée (84-3a n'enveloppe pas `POST /`). C-5-23 — `400` d'une période incompatible avec le genre nomme `period` (et `kind` dans le message, pour l'assertion de 84-3a). C-5-24 — l'écran monte la section après le panneau de la période, dans `VatFilingSection`, seulement pour une année réglée. C-5-25 — dialogue : propriétés facultatives de `VatReturnFileDialog` plutôt qu'un composant frère.

**Questions produit** : aucune neuve ; Q-5-2, Q-5-4, Q-5-6 restent à tracer en issues (textes au rapport).

### File List

- `crates/kesh-core/src/accounting/vat_annual.rs` (neuf), `vat_annual_tests.rs` (neuf), `mod.rs`, `vat_returns.rs` (champ `annual`), `vat_returns_tests.rs`
- `crates/kesh-api/src/services/concordance_annuelle.rs` (neuf), `depots_tva.rs`, `depots_tva_tests.rs`, `formulaire_tva.rs`, `vat_xml.rs`, `vat_xml_tests.rs`, `mod.rs`
- `crates/kesh-api/src/routes/vat_returns.rs`, `routes/vat_periods.rs`, `errors.rs`, `lib.rs`
- `crates/kesh-api/tests/vat_annual_e2e.rs` (neuf), `vat_xml_e2e.rs`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, `crates/kesh-i18n/src/loader.rs` (fusion 84-3b)
- `frontend/src/lib/features/vat-returns/VatAnnualReconciliation.svelte`, `.test.ts`, `vat-annual.ts`, `vat-annual.test.ts` (neufs) ; `vat-returns.api.ts`, `.api.test.ts`, `vat-returns.types.ts`, `vat-returns-labels.ts`, `.labels.test.ts`, `VatReturnFileDialog.svelte`, `.test.ts`, `VatFilingSection.svelte`, `.test.ts`, `vat-returns.test-helper.ts` ; `vat-form/VatFormScreen.test.ts` ; `journal-entries/vat-refusals.test.ts` ; `shared/i18n-keys.test.ts`
- `frontend/tests/e2e/vat-annual-reconciliation.spec.ts` (neuf)
- `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `docs/manual/fr/chapitres/administration/securite.tex`

## Change Log

- 2026-12-07 — Fiche créée (bmad-create-story, mode non interactif), statut `drafted`.
- 2026-12-07 — **Validation P1** (passe complète, modèle A) : **0 CRITICAL, 1 HIGH, 6 MEDIUM, 8 LOW**, tous de la fiche
  d'origine (première passe ; quatre naissent de décisions de l'orchestrateur postérieures à la fiche : C-0-13, C-0-14,
  et la réécriture de 84-4a selon C-0-12). Remédiés dans la fiche :
  **H1** gel et périodes rouvertes — la fiche gelait par la concordance une période restée rouverte à son dépôt (par
  date et par lignes) : cette période, déjà `reopened`, ne pouvait plus se rouvrir ni recevoir de correction (contredit
  C-0-12 et 84-2 Q-2-5) ; et le sort de ces périodes demandé par C-0-14 n'était pas dit → C-5-14 réécrit (règle de 84-2
  telle quelle), C-5-15 neuf (sort au dépôt : restent `reopened`, écrivables, corrections déclarées, `PERIOD_REOPENED`
  avec `declaredDelta`), Q-5-6 neuve (retrancher D_p d'un type 2 ultérieur ?), « Le modèle », AC-8, AC-12.5, AC-15,
  AC-17 (a), D-2, C-5-3, notes de version, manuel. **M1** verrous sans les exercices de C-0-13 au dépôt (seul verrou qui
  sérialise avec les écrivains du journal d'une période rouverte) → AC-11.2, AC-12.1, séquence, test « vue de lecture
  tardive », mutation 14. **M2** AC-15 et D-4 périmés face à 84-4a (refus déjà remplacé par la notice, paramètres
  `{ year, annualReturnId }`, écart « D-4 » déjà tranché par C-0-14 ; `PERIOD_REOPENED` disait « ne recevront plus de
  rectificatif ») → AC-15, D-4, AC-8. **M3** AC-16 (2) « jamais les deux » contredit C-0-12 → réécrit. **M4** AC-7 :
  statuts mal définis (`filingDue >= finalizedOn` en mensuel, trimestriel, semestriel, d'où un test « veille et
  lendemain » contradictoire) et échéance annuelle fausse (fin février, non +60 jours) → statut ordonné, booléens,
  `echeance_de_remise`, tests bornés, mutation 13. **M5** `lignes_du_delta` clé par `journal_entry_line_id`
  (informatif selon 84-1) : faux écarts après un `PUT` d'attributs permis → clé d'agrégation par écriture, compte,
  code, rôle, chiffre, taux ; `NO_DIFFERENCE` défini ; propriété (b) étendue ; mutation 12. **M6** en-tête figé
  (C-3a-20) absent de l'instantané, `creer_brouillon_in_tx` non réemployée (reprise croisée), comparaison du périmé
  sur un type que `ecarts` ne prend pas → AC-5.2, AC-11.8 (extraction des étapes communes), AC-12.4, D-3.
  LOW remédiés : `create_draft_in_tx` sans `created_at` ; `year_has_filed_period` encore témoin (`:169`) ; décompte des
  modules (quatre, `docs/` n'en est pas un) et signal de taille avec regroupement proposé ; AC-17 (c) visait la
  création au lieu du dépôt ; XSD relu (`amountType` signé) ; défaut de `roundPayableTo5ct` ; références (C-0-12 à
  C-0-14, 84-3b, 84-4b) ; `api-external.md` complété (AC-26). Statut laissé `drafted` (passe suivante requise).
- 2026-12-07 — **Validation P2** (passe complète, modèle B) : **0 CRITICAL, 2 HIGH, 6 MEDIUM, 9 LOW** avant remédiation.
  Origines : H1 d'une décision d'orchestrateur postérieure à la fiche (C-0-15) ; H2 de la remédiation H1 de la P1 (sa
  lecture de 84-2, devenue fausse après la validation P2 de 84-2 : recyclage) ; M1, M3 à M6 de la fiche d'origine (M5 :
  la remédiation M5 de la P1 sur `NO_DIFFERENCE` laissait un delta de chiffres nuls déposable : recyclage) ; M2 de la
  remédiation M2 de la P1 (paramètres de la notice relus sur une version antérieure de 84-4a : recyclage).
  Remédiés dans la fiche : **H1** C-0-15 appliquée — le périmé d'une concordance se dépose toujours sur l'instantané avec
  accusé (`acknowledgeable: true`), `period_draft_pending` / `period_not_filed` / recalcul refusé au dépôt deviennent des
  causes de périmé (`blocking`, `reason`, `basisChanged`), audit `stale_acknowledged`, étape « périmé » du dialogue,
  AC-12.3-5 et tests, AC-16 (2), AC-22, AC-23, AC-26, C-5-8 réécrit, mutation 7, notes de version, D-3. **H2** gel d'une
  période rouverte avant le dépôt : 84-2 (borne `reopened_at > filed_at`) contredit cette fiche et mène à une impasse →
  C-5-16 (règle symétrique), Q-5-7, D-2 et C-5-14 corrigés, T0 et À reprendre de 84-2. **M1** chiffres 500/510 non
  additifs (`vat_form.rs:1069-1070`) : AC-5.2, AC-5.5 `chiffres_de_solde`, AC-5 (a), AC-6, AC-10, § Le modèle, Pièges.
  **M2** AC-15 et D-4 : `filedAt` et `reopenedBeforeFiling` sont déjà de 84-4a, seul `declaredDelta` s'ajoute. **M3** le
  montant déclaré promis au manuel n'était affiché par aucune fiche, et les attentes de 84-4b D-5 (cas de spec, lien
  vers la concordance) étaient sans suite → AC-21 (9), AC-23. **M4** montage du panneau des pièces de 84-6b absent →
  AC-21 (8), AC-23, AC-24. **M5** `NO_DIFFERENCE` et clé des lignes du delta (ligne sans contribution, recodage de même
  chiffre) → AC-5.3, AC-8, cas écrits. **M6** DRY du dialogue de dépôt (`VatReturnFileDialog` de 84-3b) et son texte
  d'étape 1, faux pour une concordance → AC-22. LOW remédiés : clé i18n obsolète (refus de réouverture, C-0-12) ;
  verrou de ligne de toute l'année sans fonction nommée (sentinelle suffisante, AC-11.2, AC-12.1, séquence) ; types non
  définis (`BaseDePeriode`, `ConcordanceCalculee`, `ExerciceResume`) ; colonne descriptive `rate_category` du delta ;
  500/510 du XML (crate, non `payableRounded`) ; nom `delta_entre_instantanes` à l'AC-1 ; `booksLock` non proposé tant
  qu'une période est rouverte ; « figé au dépôt » (figé à la création) ; paragraphe de découpage mis en accord avec la
  décision de l'orchestrateur. Propagation : valeurs `acknowledgeable`, `accusable`, `NOT_READY`, `500`, `510`, `filedAt`
  greppées sur toute la fiche. Statut laissé `drafted` (des HIGH et MEDIUM ont été rendus : passe suivante requise).
- **2026-12-07 — Harmonisation de l'epic (orchestrateur)** — Fiche alignée sur la table des interfaces de
  l'harmonisation et sur le registre (C-0-10, C-0-15, C-0-16 ; arbitrages A1, A2, A3, A5, A7). **C-0-16 / A1** : au dépôt
  de la concordance, dans la même transaction, les versions de l'année encore `reopened` repassent `filed`
  (`lock_for_filing_in_tx`, rang 4 = toutes les versions de l'année → contrôles → `mark_filed_in_tx` →
  `mark_reopened_refiled_in_tx`, quatrième transition de 84-1) ; audit `refiled: [{ return_id, period, revision }]` ;
  la période regelée est gelée, une correction ultérieure passe par une nouvelle réouverture ; la borne
  `reopened_at > filed_at` de 84-2 est la règle (D-2 : plus d'arrêt en T0) — « Le modèle », AC-8, AC-12 (verrous,
  étape 5, `booksLock.canAdvance` sans cas « période rouverte », test de regel), AC-15, AC-16 (1) et (2) (si le dépôt
  gagne, le brouillon rectificatif est refusé `VAT_RETURN_NOT_CORRECTABLE`, la période étant regelée), AC-17 (a),
  AC-22, AC-23, AC-26, AC-27, T0, séquences, mutations 15 à 17, inventaire 3-bis, D-1, D-2, Q-5-6, Q-5-7, notes de
  version ; C-5-3, C-5-14, C-5-15, C-5-16 annotés « remplacé », entrée de rappel C-0-16. **Notice `PERIOD_REOPENED`** :
  texte « ces périodes rouvertes sont regelées au dépôt de la concordance ; leurs corrections sont déclarées par
  elle », à la création et au dépôt. **A2** : `ANNUAL_RECONCILIATION_FILED { year, annualReturnId, filedAt,
  declaredDelta }`, `reopenedBeforeFiling` retiré ; un seul paramètre calculé ici ; `vat_return.reopened` gagne
  `declared_delta` (AC-15, D-4). **A3 (précisé)** : la création calcule l'en-tête par `entete_fige_de_la_societe`
  (84-3a), le pose dans son instantané, puis appelle `enregistrer_brouillon_in_tx` livrée par 84-3a (XML d'essai,
  insertion), plus d'extraction (AC-5.2, AC-11 étape 8, D-3, séquence). **A7** : `PERIOD_REOPENED` ne sort que de la
  concordance ; son code et la clé `vat-returns-notice-period-reopened` s'ajoutent à `VAT_RETURN_NOTICE_CODES` /
  `vatReturnNoticeLabel` de 84-4b (`vat-returns-labels.ts`), qui garde ses cinq codes (AC-21 (9), AC-25). **A5** : D-3 annoté résolu (84-3a alignée sur C-0-15). **C-0-10** :
  `404 VAT_RETURN_NOT_FOUND` (AC-12, AC-13, AC-18). Audit en snake_case (`basis[].return_id`). Gel : noms de 84-2
  (`Gel::VatReturnFrozen`, `Gel::VatPeriodFiled`, `GelFacts.vat_returns_filed: Vec<FiledVatReturn>`,
  `filed_freeze_facts_in_tx`). Rangs de verrou numérotés 1 à 5 (AC-11.2, AC-12.1). Écran : `VatBooksLockProposal`
  (84-3b), aide E2E `fileVatReturnViaApi` de 84-3b seule (D-5, D-6, AC-23). Manuel : « La concordance annuelle »,
  `\label{sec:concordance-tva}`, après « Corriger un décompte déposé » (`sec:decompte-tva-corriger`), renvoi vers
  « Les pièces du dépôt » (`sec:pieces-depot-tva`) ; repère `<!-- 84-6b : pièces (concordance) -->` confirmé. Statut
  laissé `drafted`.
- 2026-12-07 — **Validation P3** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 6 LOW** avant
  remédiation. Origines : M1 et M2 de l'harmonisation de l'epic (C-0-16, recyclage) ; M3 de la remédiation M6 de la P1
  (recyclage) ; M4 et M5 de la fiche d'origine. Lignes lues au code (tête `99e2bbbcf`, code identique à `680a8a9b3`) :
  `vat_form.rs:949, 490, 259, 287, 300, 319, 924, 1069-1070, 1108` ; `formulaire_tva.rs:112, 119` ;
  `routes/vat_settings.rs:321` ; `lib.rs:370-374` ; `errors.rs:1059, 4905` ; `vat_settings.rs:161, 169` ;
  `fiscal_years.rs:1293` ; `checks.rs:68, 536` ; `tests/common/horloge.rs:15` (horloge arrêtée) ;
  `api-external.md:246, 2348, 2580` ; `i18n-keys.test.ts:1606` — toutes justes. Remédiés dans la fiche :
  **M1** source des notices au dépôt non dite (le `declaredDelta` de `PERIOD_REOPENED` pouvait venir du recalcul, qui
  diffère de ce qui a été envoyé quand le périmé est accusé) → AC-12.5 : périodes = versions rendues par
  `mark_reopened_refiled_in_tx`, `declaredDelta` lu dans l'instantané déposé ; fonction unique
  `delta_declare_de_la_periode` (AC-5.6), réemployée par AC-15 ; test et mutation 18 ; « Le modèle ». **M2** borne
  stricte `reopened_at > filed_at` de 84-2 : sous l'horloge arrêtée des tests, dépôt et réouverture ont le même instant
  (période restée gelée, tests AC-15, AC-16 (1), AC-17 (a) faux) ; et, en production, un instant lu avant les verrous
  peut inverser l'ordre réel des deux gestes → instant du dépôt lu après `lock_for_filing_in_tx` (AC-12.5, séquence,
  D-3), second état `avec_horloge` postérieur pour toute réouverture après le dépôt et cas témoin à instants égaux
  (AC-16 (1), AC-17 (a), Tests prescrits), T0, À reprendre de 84-4a. **M3** AC-12.4 appelait `ecarts` sur
  `formulaire_de_l_instantane` (conversion à l'envers : `ecarts` prend deux `InstantaneDecompte`) et le recalcul du
  dépôt n'avait pas l'arrondi de l'instantané (`concordance_annuelle_sur` sans paramètre d'arrondi : faux périmé sur
  `payableRounded`) ni la comparaison préalable du réglage de 84-3a → signature `round_5ct` (AC-9), AC-11.3, AC-12.3-4
  (`settingsChanged`, aucun recalcul si le réglage a changé), D-3, tests, mutation 19. **M4** après le dépôt, la lecture
  de l'AC-10 montrait le delta déjà déclaré comme un écart ouvert → `declared`, `periods[].declaredDelta`,
  `changedSinceAnnual`, colonne *Déclaré par la concordance* (AC-10, AC-21 (4), AC-23, AC-26, AC-27, C-5-17, notes de
  version). **M5** repli de la conception (§ 5, risque 4 : saisie manuelle depuis le PDF de Kesh) impossible pour le
  type 3, aucun PDF ne portant le delta → tableau des différences imprimable, notice `PORTAL_IMPORT_UNCONFIRMED`
  récrite (AC-8, AC-21 (4), AC-27, C-5-18, notes de version). LOW remédiés : résidu « hors des périodes rouvertes » aux
  notes de version ; forme `periods[].filing` alignée sur celle de 84-3a (`currentReturnId`, `filedAt`, `draftId`) ;
  refus de certitude « période déjà déposée » (C-0-15) nommé à l'AC-12.4 ; test de regel colonne par colonne
  (`figures`, `xml_sha256`, lignes intactes) et `DELETE` d'une concordance déposée (`VAT_RETURN_IMMUTABLE`) ; fonction
  du `declaredDelta` nommée (M1) ; regel absente de l'audit par entité de la version regelée, constat (C-5-19). Test
  « réglage qui fait refuser le recalcul » scindé (réglage → `settingsChanged`, inscription → `reason`). Propagation :
  valeurs `formulaire_de_l_instantane`, `PDF du formulaire`, `concordance_annuelle_sur(`, `returnId, revision`,
  `hors des périodes rouvertes`, `declaredDelta` greppées sur toute la fiche. Signal de splitting : sévérité en baisse
  (P1 1 H, P2 2 H, P3 0 H), aucun nouveau signal ; celui de taille reste déclaré. Statut laissé `drafted` (des MEDIUM
  ont été rendus : passe suivante requise).
- 2026-12-07 — **Validation P4 (ciblée sur la P3)** — passe ciblée, modèle C : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 3 LOW**
  avant remédiation. Origines : M1 et M2 de la remédiation M2 de la P3 (recyclage : la borne d'égalité et les tests
  d'horloge, relus contre 84-4a C-4a-16 postérieure) ; M3 du registre (C-0-17, non encore appliquée) ; M4 de la
  remédiation M6 de la P1 (recyclage : la signature à cinq arguments de 84-3a C-3a-22 n'était pas reprise) ; M5 de la
  remédiation M4 de la P3 (recyclage : `changedSinceAnnual` mal défini). Lignes lues au code (tête `5c6277cfe`) :
  `vat_form.rs:287, 300, 319, 924, 949, 993-1000, 1064-1070` ; `tests/common/horloge.rs:15` ; `checks.rs:68, 297-298` ;
  `vat_settings.rs:161` ; `fiscal_years.rs:1293` ; `formulaire_tva.rs:112` ; `i18n-keys.test.ts:1606` — justes ; fiches
  lues : 84-3a (C-3a-7, C-3a-22, AC-4, AC-9, AC-10, liste `periods[].filing`), 84-4a (AC-4, AC-5, C-4a-16), 84-1
  (tableau de l'AC-7), 83-5b (C-5b-10, C-5b-11), registre (C-0-17, C-0-18). Remédiés dans la fiche :
  **M1** l'égalité des instants ne garde pas le gel : 84-4a (C-4a-16, AC-4) porte `reopened_at` à `filed_at` + 1 ms ; la
  fiche prescrivait un cas témoin « période gelée à instants égaux », qui rougirait → AC-12.5, AC-16 (1), AC-17 (a),
  Tests prescrits, T0 (plus d'« À reprendre de 84-4a »). **M2** deux états `avec_horloge` à instants fixes ne
  modélisent pas l'ordre des verrous (réouverture gagnante avec un instant postérieur : période regelée et non gelée,
  artefact) et ne distinguent pas un instant lu avant ou après les verrous → les instants suivent l'ordre des verrous,
  horloge avancée par le test, mutation 20 (AC-16 (1), Tests prescrits). **M3** C-0-17 : `refiled_return_ids: [{
  return_id, period, revision, reopened_at, reopen_reason }]` à tous les sites vivants, C-5-19 tranché. **M4**
  `entete_fige_de_la_societe(tx, acces, horloge, jour, texte_280)` : `jour` et texte du 280 de la concordance non dits,
  jour de l'UID de `EnteteActuel` non dit → AC-5.2, AC-11 étape 8, AC-12.4, séquence, C-5-20. **M5**
  `changedSinceAnnual` : ni la réouverture seule ni la regel ne changent `(returnId, revision)`, et le statut compté
  est `reopened` → règle C-5-21, fonction pure (AC-5.7), AC-10 et test. LOW remédiés : C-0-18 aux instants de la
  création (`aujourd_hui`, `generationTime`, `created_at`, AC-11) ; libellé de colonne de la phrase de l'AC-21 ;
  justification du tableau vide de `PERIOD_REOPENED` (D_p nul, non seulement « absente de `reopenedPeriods` »).
  Propagation : valeurs `refiled`, `refiled_return_ids`, `entete_fige_de_la_societe`, `avec_horloge`, `À reprendre de
  84-4a`, `égaux`, `changedSinceAnnual`, `Déclaré` greppées sur toute la fiche. À reprendre ailleurs : 84-3a (C-3a-7,
  AC-9 étape 7 : `filed_at` lu après `lock_for_filing_in_tx`, C-0-18 ; C-3a-22 : `jour` et `texte_280` de la
  concordance fixés par 84-5, C-5-20) ;
  orchestrateur : C-5-20, C-5-21 au registre. Signal de splitting : sévérité en baisse puis plateau (P3 5 M, P4 5 M,
  tous de recyclage mais distincts), aucun nouveau signal ; celui de taille reste déclaré. Statut laissé `drafted`
  (des MEDIUM ont été rendus : passe suivante requise).
- 2026-12-07 — **Validation P5 (ciblée sur la P4)** — passe ciblée, modèle C : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW**
  avant remédiation. Remédiations de la P4 relues au code et aux fiches dont elles dépendent : M1 (84-4a C-4a-16 et AC-4 :
  `reopened_at` porté à `filed_at` + 1 ms, borne stricte de 84-2 respectée), M2 (ordre des verrous, horloge avancée,
  mutation 20), M3 (C-0-17 : `refiled_return_ids` aux sites vivants ; les seules occurrences `refiled` restantes sont dans
  des entrées datées de Change Log, laissées telles quelles), M4 (signature à cinq arguments de 84-3a C-3a-22, `jour` =
  dernier jour assujetti, texte du 280 = C-5b-11, limite de 50 caractères tenue par `checks.rs:297-298`), M5 (C-5-21, règle
  `(returnId, revision)` ou `reopened_at > annual.filedAt`, sans contradiction avec AC-10 ni AC-5.7). Valeurs greppées
  sur la fiche (`refiled`, `entete_fige_de_la_societe`, `avec_horloge`, `égaux`, `À reprendre de 84-4a`, `Déclaré`,
  `changedSinceAnnual`, `filedAt`) : copies vivantes toutes corrigées. LOW remédiés : l'ordre des mutations 19 et 20 de
  l'inventaire (20 était listée avant 19). LOW restant, non remédié : C-5-20 prévoit un T0 conditionnel sur la signature
  de `entete_fige_de_la_societe` alors que 84-3a C-3a-22 l'a déjà fixée (`jour`, `texte_280`) ; sans effet sur le
  comportement, T0 le lira. Signal de splitting : aucun nouveau signal (plateau P3 5 M, P4 5 M, P5 0 M). Statut passé à
  `ready-for-dev` : aucun finding au-dessus de LOW.
- 2026-12-09 — **Validation ciblée C-0-20** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de l'orchestrateur `84f267a90` (propagation de C-0-20). **Décompte : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 1 LOW.** MEDIUM remédiés, dans la fiche, par un amendement daté « amendé par C-0-20 » : AC-26 (périmé accusable, sauf réglage changé), D-3 (ligne de dépendance), Notes de version (« toujours accusable »). LOW remédié : T0 demandait si le périmé est accusable « réglage changé compris » ; la question est posée selon C-0-20. Vérifié sans écart : AC-12 et C-5-8 (amendés inline, `acknowledgeable: false`, `reason: { code: "settings_changed" }`) contre `depots_tva.rs` (`settings_changed`, `Ecarts::acknowledgeable`) et `errors.rs` (`error-vat-return-stale-settings-changed`). Axes non exercés : pas de compilation, pas de test, pas de grep des `.ftl`. Statut inchangé (`ready-for-dev`).
- 2026-12-09 — **Validation ciblée C-0-20 (4)** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de l'orchestrateur `40fd02d43`. **Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW.** Aucun amendement : AC-26, C-5-8, D-3 et les tests e2e sont alignés sur C-0-20 ; `acknowledgeable: true` restant (basisChanged, `blocking`, recalcul refusé) concerne des causes accusables. Axes non exercés : aucune compilation ni test.
- 2026-12-09 — **Développement** (bmad-dev-story, mode non interactif). Étape 0 au Dev Agent Record (lignes lues citées). `kesh-core` (`vat_annual.rs`, champ `annual`), service `concordance_annuelle.rs`, routes (lecture, `kind = annual`, dépôt avec accusé et regel, type 3), écran (section, dialogue), i18n quatre locales, `api-external.md`, manuel FR (`rapports-comptables.tex`, `securite.tex`). Fusion de `story/84-3b-depot-ecran` dans la branche (prérequis de l'écran). Gates, mutations, écarts et choix au Dev Agent Record. Statut passé à `review`.
- 2026-12-09 — **Revue de code P1** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 6 MEDIUM, 8 LOW**. Prémisses vérifiées au code. Corrigés :
  **M1** les notices de la concordance prenaient, à l'étape « après le dépôt » du dialogue, la phrase générique (`vatReturnNoticeLabel`) → propriété facultative `noticeLabel` de `VatReturnFileDialog`, la section y passe `vatAnnualNoticeLabel` ; test Vitest (`noticeLabel`) et assertion E2E du texte de `PORTAL_IMPORT_UNCONFIRMED` après le dépôt. **M2** bandeau « l'année ne se corrige plus dans Kesh », contraire à C-0-12 → « Concordance annuelle déposée le … : elle ne se corrige plus ; une période de {year} peut encore être rouverte, avec un avertissement. », quatre locales, repli Svelte, Vitest et E2E ; *AC-21 (7) de cette fiche est amendé en ce sens* (le texte d'origine précédait C-0-12). **M4** le test de la vue de lecture tardive fait désormais **modifier** une ligne existante par l'autre écrivain (exercice tenu, aucun verrou de clé étrangère) : le dépôt attend au rang 3 ; test neuf `l_instant_du_depot_est_lu_apres_les_verrous` (horloge avancée pendant l'attente de la sentinelle, C-0-18, AC-16 (1)) ; test neuf `apres_le_depot_le_rectificatif_d_une_periode_regelee_exige_une_reouverture` (AC-16 (2), branche « dépôt d'abord » ; la branche « brouillon d'abord » est le cas séquentiel déjà testé). Doc-comment corrigé (L8). **M5** tests neufs : `un_echec_apres_le_depot_annule_la_regel` (déclencheur qui fait échouer l'audit du dépôt : concordance encore brouillon, T2 encore rouvert), `le_delta_declare_du_depot_vient_de_l_instantane` (T3 rouvert après la création : `declaredDelta: []`), `le_xml_d_une_concordance_a_delta_mixte` (type 3, montant négatif) et `le_xml_d_une_concordance_est_valide_contre_le_xsd` (ignoré par défaut, patron de `vat_xml_xsd.rs`). **M6** garde de source AC-20 étendue à `vat_annual.rs` et `concordance_annuelle.rs`.
  **M3 non changé** (arbitrage de l'orchestrateur) : le manuel décrit la release complète ; 84-6a et 84-6b livreront « Les pièces du dépôt » (reprise croisée écrite pour elles).
  LOW du périmètre corrigés en un lot : L2 (de-CH « Diese werden », serveur et écran), L3 (`hors_inscription` : versions `filed`/`reopened` seules, test), L4 (regel comparée colonne par colonne hors `status`/`version`/`updated_at`, lignes comptées, `reopened_at` de l'audit), L5 (nextest complète rejouée), L6 (solde hors de portée de l'arrondi : solde exact et avertissement bloquant, test), L7 (`notice_traduite` : bras `NO_DIFFERENCE` nommé, code inconnu → phrase neutre et `tracing::error!`, test), L8. **Renvoyé en issue** : L1 (brouillon rectificatif orphelin après une regel accusée).
  Mutations jouées (rouge constaté, code rétabli) : M14 (rang 3 retiré, dans `kesh-db`) → `la_vue_de_lecture_tardive_rend_le_depot_perime` ; M20 (`filed_at` lu avant les verrous) → `l_instant_du_depot_est_lu_apres_les_verrous` ; M18 (`declaredDelta` du recalcul) → `le_delta_declare_du_depot_vient_de_l_instantane` (une exécution, `r1-mutB.log`). **M8 non jouée** : le recalcul ne reçoit que la transaction (`ecarts_de_la_concordance_in_tx(tx, …)`) ; le muter supposerait de changer la signature du service, et une lecture faite après les verrous verrait la même donnée commise — mutation non discriminable en boîte noire. **M16** : le test exerce l'atomicité ; la mutation « regel après le commit » n'a pas été écrite.
  Gates : `cargo fmt --check` vert ; clippy workspace `-D warnings` vert (`clippy-p1.log`) ; kesh-core 901/901 ; nextest ciblée `r1-cible` 1105/1105 ; XSD (`r1-xsd`, répertoire local) : 3/3, le XML de la concordance à delta mixte « valide » ; **nextest complète `review-p1` : 8727/8727, 28 ignorés** ; `front.sh 5 review-p1` : check, lint, build verts, test:unit **8313/8313** (467 fichiers) ; E2E partiel au dernier commit de code : au rapport de la remédiation (`done/84-5-remed-p1.md`).
- 2026-12-09 — **Revue de code P2** (passe ciblée sur `faf598903`, `73619a727`, modèle B) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW**.
  **M1 corrigé** : l'entrée P1 ci-dessus présentait comme AC-16 (1) et (2) un test à un seul geste et un test séquentiel. *(Annotation de l'entrée P1, datée : `l_instant_du_depot_est_lu_apres_les_verrous` garde C-0-18 et la mutation 20 côté dépôt seulement ; `apres_le_depot_le_rectificatif_d_une_periode_regelee_exige_une_reouverture` est séquentiel.)* AC-16 est désormais écrit en **deux connexions réellement simultanées**, l'ordre imposé par une transaction qui tient la sentinelle (rang 1 de tout geste de statut), le second geste attendant derrière le premier (`attendre_des_requetes_en_cours`, deux requêtes comptées), servis dans l'ordre de la file du verrou : (1) `concurrence_reouverture_gagnante_puis_depot` (réouverture du T1 à l'horloge du premier geste, dépôt à une horloge postérieure : dépôt 200 sans périmé, T1 regelé et listé à `PERIOD_REOPENED` et `refiled_return_ids`, `reopened_at < filed_at`, ligne codée du T1 refusée `VAT_PERIOD_FILED`) et `concurrence_depot_gagnant_puis_reouverture` (dépôt d'abord, réouverture à une horloge postérieure : `ANNUAL_RECONCILIATION_FILED`, T1 `reopened`, `reopened_at > filed_at`, ligne codée du T1 acceptée) ; (2) `concurrence_brouillon_gagnant_puis_depot` (brouillon 201, dépôt `409 VAT_RETURN_STALE` accusable avec `blocking: period_draft_pending`, puis 200 avec l'accusé) et `concurrence_depot_gagnant_puis_brouillon` (dépôt 200, brouillon `409 VAT_RETURN_NOT_CORRECTABLE` `not_reopened`, T2 `filed`). Les deux branches sont déterministes (l'ordre de service suit l'ordre d'attente sur la ligne `companies`) ; aucun amendement d'AC-16 ni de D-4 n'est nécessaire. Les instants de chaque geste suivent l'ordre des verrous (horloges distinctes), C-0-18.
  **LOW** : L1 — Écarts 6 et 7 du Dev Agent Record annotés (AC-16 écrit, XSD rejoué). L2 — doc-comment de `un_echec_apres_le_depot_annule_la_regel` précisé (discrimine une regel hors transaction ou un dépôt commité à part, non une regel déplacée après le commit). L3 — mutations **rejouées une à une** (`r2-m18`, `r2-m20`, `r2-m14`), chacune un seul rouge : M18 → `le_delta_declare_du_depot_vient_de_l_instantane` ; M20 → `l_instant_du_depot_est_lu_apres_les_verrous` ; M14 (rang 3 retiré dans `kesh-db`, rétabli, aucun diff) → `la_vue_de_lecture_tardive_rend_le_depot_perime`. L4 — motif de M8, corrigé : la mutation était faisable (un appel de `concordance_annuelle_sur` sur l'instantané de lecture du pool dans `deposer`) ; elle n'a pas été jouée parce qu'une lecture faite après les verrous (`lock_for_filing_in_tx` est la première instruction de `deposer`) voit la même donnée commise : non discriminable en boîte noire. L5 — renvoyé en issue (création refusée et rendu à l'écran d'un `BoxUnresolved` sans ligne quand le solde du delta sort de la portée de l'arrondi). L6 (M3 de la P1, pièces du dépôt) : à recontrôler à l'intégration de l'epic, hors de cette passe.
  Production non touchée (tests et fiche seulement) ; `kesh-db` seulement le temps de M14. Gates : `cargo fmt --check` vert, clippy workspace vert (`clippy-p2.log`), nextest ciblée `binary(vat_annual_e2e)` **30/30** (`r2-cible`, avant les mutations) et après leur rétablissement (`r2-final`, voir le rapport `done/84-5-remed-p2.md`).
- 2026-12-09 — **Revue de code P3** (passe ciblée sur `2340610cb`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW** — boucle close. LOW corrigés : L1 (prescription de la mutation 20 et AC-16 annotées, datées : M20 est gardée par `l_instant_du_depot_est_lu_apres_les_verrous`, non par les tests concurrents à horloges arrêtées) ; L3 (le code `PERIOD_REOPENED` est asserté avant la lecture de `params.periods` dans `concurrence_reouverture_gagnante_puis_depot` et `le_delta_declare_du_depot_vient_de_l_instantane`). L2 en issue (tenue par l'orchestrateur). L4 : gates complets au dernier commit, au rapport `done/84-5-final.md`.
- 2026-12-09 — **Intégration** : fusion de `epic/tva-4-depots` (84-4b, tête `3b3a06289`) dans la branche de la story, commit de fusion `83b0cccef`.
  - Douze conflits, résolus en gardant les deux intentions :
    - `EXEMPTEES` par union : 39 entrées, dans les deux listes ;
    - `VAT_RETURN_NOTICE_CODES` : les cinq codes de 84-4a, puis `PERIOD_REOPENED` ;
    - le dialogue de dépôt passe par `VatReturnNotices` (84-4b), qui reçoit une prop facultative `label` (le `noticeLabel` de 84-5) ;
    - la concordance est montée après l'historique de la période.
  - Compteurs relevés par les gardes après la fusion : `sitesTotal` **5173** ; libellés en dur **238**, dont 27 écartés et 211 conformes.
  - Revue du code d'intégration : **0/0/1/4**.
    - MEDIUM corrigé : `VatFilingSection.correction.test.ts` (84-4b) simule désormais `getAnnualReconciliation` et `createAnnualReconciliation`.
    - LOW-1 corrigé : la phrase « reste rouverte jusqu'au dépôt d'un rectificatif » nomme aussi la concordance annuelle (quatre locales, repli Svelte, manuel FR).
    - LOW-3 corrigé : la phrase générique « les écarts… » n'apparaît plus sur le brouillon périmé d'une concordance (test ajouté).
    - LOW-2 et LOW-4 rendus en textes d'issue : l'historique ne dit rien de la regel ; le `declaredDelta` de `PERIOD_REOPENED` manque à la réponse du dépôt.
