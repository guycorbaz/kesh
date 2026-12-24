# Story 84-2 : Le gel des décomptes déposés

Status: review

<!-- Fiche écrite le 2026-12-07 par l'agent de fiche de l'Epic 84 (bmad-create-story, mode non interactif).
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : 84 — Les décomptes TVA déposés (TVA-4 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md`). **Branche** : `story/84-2-gel-decomptes-deposes`,
partie de `epic/tva-4-depots` **après la fusion de 84-1**. **Issue** : aucune. **Migration** : non. **Dépend de** :
84-1 (tables `vat_returns`, `vat_return_lines`, dépôt `kesh-db`), Epic 88 (88-2 : `kesh_core::accounting::freezes`,
`edit_permission`, `writer_refusal`, variante inerte `Gel::VatReturnFiled`), Epic 82 (geste « attributs de ligne »,
recodage), Epic 83 (83-1b : le décompte lit les taux en portée `Historique`). Aucune route du dépôt (84-3a) : les
tests posent des décomptes déposés par le dépôt de 84-1.

**Source** : conception finale de la TVA opposable (hors dépôt) — § 1.3 (*Le gel par écriture*), § 4 (*Ce qui
distingue un ajustement d'une erreur, c'est la date*), **§ 6.1** (*L'action « J'ai déposé ce décompte »*), § 7.2 (*Le
plus strict l'emporte*), § 7.3, § 8 (*Le recodage refuse ce que refusent les gels*), § 9.2 (TVA-4), § 11 risques 5 et
10 ; registre de l'Epic 88, C-2-11 (noms provisoires à aligner). La fiche recopie ce qu'elle en retient : elle fait foi
pour le développement.

### Dérogation à la règle de splitting

*Constat* : la story touche `kesh-core` (la table des gels), `kesh-db` (faits, écrivains, taux), `kesh-api`
(conversion des refus, lots, projection de l'écran), `kesh-i18n` et `frontend` (deux causes et leur phrase) — cinq
modules, le seuil ; à la granularité des modules métier, davantage (`freezes`, dépôts `journal_entries`,
`line_attributes`, `project_reassignment`, `vat_recoding`, `vat_rates`, `vat_returns`, routes de lots).

*Justification* : la story est déjà le découpage du kickoff (84-2 sans écran de dépôt, 84-3b pour le formulaire). Le
gel ne vaut que s'il est posé **sur tous les écrivains à la fois** (risque 5 : un chemin qui contourne la garde
contourne le gel) ; une moitié appliquée laisserait un chemin ouvert que l'inventaire clos (AC-11) rougirait. La
partie frontend est petite et forcée : le `switch` exhaustif de `freezeCauseLabel` ne compile plus dès que la cause
change de nom (AC-9). Même raisonnement que les dérogations de 88-1b et 88-2, sur les mêmes fichiers.

*Risque accepté* : une revue de code longue. *Atténuation* : deux séries de commits, relues chacune par son lot de
tests — (série 1) table, faits, écrivains, geste « attributs », lots (AC-1 à AC-8, AC-11) ; (série 2) taux figés,
écran, i18n, documentation (AC-9, AC-10, AC-12 à AC-14). Si la revue de la série 1 rend un finding de sévérité
stagnante ou croissante, l'orchestrateur décide d'en faire une story propre.

## Story

En tant que **comptable d'une société assujettie**,
je veux que **Kesh refuse, partout où une écriture peut changer, ce qui modifierait un décompte de TVA que j'ai
déposé**,
afin que **le décompte déposé se reproduise toujours depuis le grand livre, et qu'une erreur ne passe jamais en
silence dans une période déjà déclarée** (art. 70 al. 1 LTVA ; conception § 4 et § 6.1).

## Contexte

**Ce qui existe** (au code de la branche, lignes à la rédaction) :

- `crates/kesh-core/src/accounting/freezes.rs` — la table des gels de l'Epic 88 : `Gel` (`:174`), dont la variante
  **inerte** `Gel::VatReturnFiled { period_start, period_end }` (`:190`), rang 2 (`:218`), cause `VAT_RETURN_FILED`
  (`:233`), étiquette `None` (`:248`) ; `verdict_of` (`:341`, ligne `VatReturnFiled` : montants refusés, TVA refusée,
  autres permis, `:356-357`) ; `edit_permission` (`:406`) ; `writer_refusal` (`:441`) ; `GelFacts` (`:461`), dont
  `vat_returns_filed: Vec<(NaiveDate, NaiveDate)>` **toujours vide** (`:471-472`) ; `EtatEcriture { date,
  account_ids }` (`:479`) ; `gels_from_facts` (`:488`, qui émet `VatReturnFiled` par la seule **date**, `:503-510`) ;
  `classify_update` (`:562`), qui ne rend jamais `VatAttributes` (doc `:552`).
- `crates/kesh-db/src/repositories/journal_entries.rs` — `refusal_of` (`:1917`), dont le bras `VatReturnFiled`
  journalise et rend `DbError::Invariant` (`:1935-1944`) ; `refuse_frozen` (`:1954`) ; les trois écrivains :
  création `create_in_tx_inner` (`:652` ; rang précoce `:785-797`, position du verrou `:845-857`, contrôles de TVA
  2-ter après les comptes `:895`), modification `update_in_tx` (`:2547` ; rang précoce `:2638`, lignes d'avant 6-bis
  `:2687`, contrôles de TVA 6-ter `:2716`, `let geste = update_gesture(…)` `:2757`, position du verrou `:2777`),
  suppression `delete_in_tx` (`:3037` ; position du verrou `:3153`) ; les faits de l'écran `screen_freeze_facts` /
  `screen_freeze_facts_many` (`:2073`, `:2098`, `vat_returns_filed: Vec::new()` `:2190`, type `FaitsEcran` `:2086`) ;
  `modification_state` (`:2224`) ; `update_gesture` (`:2358`) et `vat_columns_match` (`:2375`) ; le test
  `refusal_of` qui attend `Invariant` pour la variante inerte (`:4114-4123`).
- `crates/kesh-db/src/repositories/project_reassignment.rs` — `entry_gel_facts_in_tx` (`:414`), « **point d'accroche
  de TVA-4.1** : `vat_returns_filed` se remplit ici, et nulle part ailleurs » (`:412`), `vat_returns_filed:
  Vec::new()` (`:534`) ; lue par le geste « attributs de ligne » (`line_attributes::apply_in_tx`, pas 7 et 8,
  `:616-676`), par l'exposition (`period_exposure_in_tx`, `:304`) et par la réaffectation.
- `crates/kesh-db/src/repositories/vat_recoding.rs` — la page du recodage lit le verdict `VatAttributes` par
  `screen_freeze_facts_many` (`:536-546`, `:699`) ; ses applications passent par `line_attributes::apply_in_tx`
  (`:1561`, `:1775`) ; `refus_d_element` (`:1184`) classe les refus d'élément du lot.
- `crates/kesh-db/src/repositories/vat_rates.rs` — `create_for_company` (`:602`), `update_for_company` (`:637`,
  champs `label`, `valid_to`, `active` ; `rate` et `category` figés), `deactivate_for_company` (`:681`) ; appelés par
  `crates/kesh-api/src/routes/vat.rs` (`:358`, `:450`, `:497`) sous la sentinelle de société, et par l'installation du
  jeu suisse (`vat_codes.rs:654`). Le décompte lit les taux en portée `Historique` (actif ou non, `:85-95`).
- `crates/kesh-api/src/routes/journal_entries.rs` — `FreezeCauseResponse::from(&Gel)` (`:372`, bras
  `VatReturnFiled => None` `:385`).
- `crates/kesh-api/src/errors.rs` — `details_d_element` (`:2229`), `account_frozen_details` (`:2645`),
  `account_frozen_message` (`:2666`).
- Lots : `routes/reconciliation.rs` (`account_frozen_failed_proposal` `:686`, bras `:930`, `:3824`, `:5042`),
  `routes/provider_accept.rs:1586`, `repositories/grouped_settlements.rs` (`GroupRefusal::AccountFrozen` `:284`,
  conversion `:1314`) et `routes/reconciliation_group.rs` (rang 27, `:1097`).
- `crates/kesh-api/tests/journal_frozen_inventory.rs` — l'**inventaire clos** des écrivains du journal (88-1b,
  AC-10 ; 82-2a, AC-10) : neuf couples `(fichier, fonction)` et quatre inventaires par appelant.
- Frontend : `journal-entries.types.ts:261-268` (`FreezeCauseCode`, `VAT_RETURN_FILED` « réservé »),
  `edit-permission-messages.ts:33-37` (sa phrase) et `:126-146` (phrase de ce qui reste permis),
  `vat-recoding.ts` (`causeDeRefus`, `remedeGel`), `vat-recoding.test.ts:421`.
- i18n : `journal-entries-freeze-vat-return-filed` dans les quatre locales (`fr-CH/messages.ftl:566`).

**Ce qui manque** : le gel ne se construit jamais. Il faut (a) **lire** les décomptes déposés ; (b) distinguer les
**deux portées** de la conception, que la variante unique et sa règle par date ne savent pas dire :

| Portée (conception § 6.1) | Ce qui est figé | Exception |
|---|---|---|
| **(a) les écritures comptées** par un décompte déposé, **quelle que soit leur date** | montants et attributs de TVA (`PUT`, `DELETE`, recodage) | les autres attributs (journal, libellé, comptes analytiques, lettrage) |
| **(b) la période déposée et non rouverte** | toute ligne **codée** datée de la période : créée, modifiée, supprimée ou recodée | une écriture **sans** ligne codée ; une contre-passation datée d'une période ouverte |

## Acceptance Criteria

### La table (kesh-core)

**AC-1 — Deux variantes, alignées sur les codes de la conception (C-2-1).** `Gel::VatReturnFiled` est remplacée par :

- `Gel::VatReturnFrozen { vat_return_id: i64, period_start: NaiveDate, period_end: NaiveDate }` — l'écriture est
  comptée par ce décompte déposé ; `code()` = `"VAT_RETURN_FROZEN"` ;
- `Gel::VatPeriodFiled { vat_return_id: i64, period_start: NaiveDate, period_end: NaiveDate, lignes_codees: bool }`
  — la date de l'état est dans la période de ce décompte déposé ; `lignes_codees` dit si l'état porte au moins une
  ligne codée ; `code()` = `"VAT_PERIOD_FILED"`.

Les codes de cause égalent les codes d'erreur (contrairement au gel de compte, `ACCOUNT_FROZEN_FULL` / `ACCOUNT_FROZEN`).
`label()` rend `None` pour les deux ; `frozen_by()` `None`. **Rangs** (`Gel::rank`), du plus strict au moins strict :
`FiscalYearClosed` 0, `LaterFiscalYearClosed` 1, **`VatReturnFrozen` 2**, **`VatPeriodFiled` 3**,
`AccountFrozenFull` 4, `PeriodLocked` 5, `AccountFrozenAmounts` 6. Le doc-comment du module (« Le rang », `:41-56`)
et celui de la variante sont réécrits : plus de « inerte », plus de « provisoire ».

**AC-2 — La ligne de la table (`verdict_of`).** Une ligne, deux variantes, aucune autre table :

| Gel | `Amounts` | `VatAttributes` | `OtherAttributes` |
|---|---|---|---|
| `VatReturnFrozen` | refusé | refusé | permis |
| `VatPeriodFiled { lignes_codees: true }` | refusé | refusé | permis |
| `VatPeriodFiled { lignes_codees: false }` | **permis** | refusé | permis |

Le tableau du doc-comment de `verdict_of` (`:330-340`) reçoit les trois lignes. La règle « une écriture sans ligne
codée reste permise » vit donc **dans la table**, portée par le gel (C-2-2) ; `VatAttributes` est refusé même sans
ligne codée, car le geste ferait porter un code à une ligne de la période.

**AC-3 — Les faits et l'état (`GelFacts`, `EtatEcriture`, `gels_from_facts`).**

- Nouveau type `pub struct FiledVatReturn { pub id: i64, pub period_start: NaiveDate, pub period_end: NaiveDate,
  pub annual: bool, pub filed_at: NaiveDateTime }` (`annual` = genre `annual`, la concordance ; `filed_at` : l'instant
  du dépôt, lu par l'exception ci-dessous) ; `GelFacts.vat_periods_reopened: Vec<ReopenedVatPeriod>` (nouveau, vide
  par défaut), avec `pub struct ReopenedVatPeriod { pub period_start: NaiveDate, pub period_end: NaiveDate, pub
  reopened_at: NaiveDateTime }` — les versions de période `reopened` (genre `initial` ou `correction`) qui couvrent
  les dates jugées (Q-2-5).
- `GelFacts.vat_returns_filed: Vec<FiledVatReturn>` — les décomptes **déposés** dont la période peut couvrir les
  dates des états jugés (portée b) ; `GelFacts.vat_returns_counting: Vec<FiledVatReturn>` (nouveau) — les décomptes
  **déposés** qui comptent l'écriture (portée a). Les deux vides par défaut.
- `EtatEcriture` reçoit `pub coded: bool` : l'état porte au moins une ligne codée (`vat_code_id` non `NULL` en base,
  `vat.is_some()` dans un corps — C-2-7).
- `gels_from_facts`, dans l'ordre du rang : après les gels d'exercice, un `VatReturnFrozen` par décompte de
  `vat_returns_counting` (**sans** condition de date) ; puis un `VatPeriodFiled` par décompte de `vat_returns_filed`
  dont `period_start <= etat.date <= period_end` (**bornes incluses**), `lignes_codees = etat.coded` ; puis les gels
  de compte et le verrou, inchangés. Exception (Q-2-5) : un décompte `annual` n'émet ni `VatReturnFrozen` ni
  `VatPeriodFiled` pour un état dont la date tombe (bornes incluses) dans une `vat_periods_reopened` **rouverte après le
  dépôt de cette concordance** (`reopened_at > annual.filed_at`, comparaison stricte). Une période rouverte **avant** ce
  dépôt et **restée** rouverte n'existe plus par les routes : au dépôt de la concordance, 84-5 regèle ces périodes
  (`Reopened → Filed`, `mark_reopened_refiled_in_tx` de 84-1 ; C-0-16). Ce cas n'est atteignable qu'en construction
  directe (faits fabriqués d'un test pur de `kesh-core`) ; la règle le laisse gelé par la concordance, et il reste testé
  comme défense. Les deux cas réels : une période rouverte **après** la concordance (`reopened_at > filed_at`) n'est pas
  gelée par la concordance ; une période **regelée** par la concordance est au statut `filed` : elle est gelée par sa
  propre version (portées a et b) **et** par la concordance.
  **Ordre des gels de même rang** (déterministe : il décide de la cause rendue et de son remède) : les décomptes de
  période (`annual = false`) d'abord, par `period_start` puis `id` croissants, la concordance en dernier — la
  réouverture d'un décompte de période est un remède, celle d'une concordance n'existe pas (84-4a) ; la lecture de
  l'AC-5 trie ses deux listes ainsi, en Rust.
- Le doc-comment de `GelFacts` ne dit plus « toujours vide » ; celui d'`edit_permission` (« Points d'accroche »,
  `:398-405`) dit où les faits se remplissent (AC-5).

**AC-4 — `update_gesture` rend `VatAttributes` (C-2-4).** Un `PUT` dont la date, les comptes, les montants et la
partie en devise sont identiques (ligne à ligne, dans l'ordre) mais dont les attributs de TVA d'une ligne diffèrent
(`!vat_columns_match`) est classé `VatAttributes` — non plus `OtherAttributes`. La règle s'écrit **une fois**, dans
`update_gesture` (`journal_entries.rs:2358`) : `classify_update` garde sa signature (il ne voit que les montants) et
`update_gesture` y ajoute la comparaison des colonnes de TVA par `vat_columns_match`. Les doc-comments qui disent
« `VatAttributes` s'y ajoutera à l'intégration de TVA-1.4 » (`freezes.rs:161-163`, `:553`) sont mis à jour.
⚠️ Effet nul sur les gels existants, à prouver par les tests de précédence restés verts sans changement d'assertion :
pour un écrivain (`writer_refusal`), `VatAttributes` et `OtherAttributes` ont le même sort sous exercice clos (refus,
même cause), gel complet (refus), verrou de période (accusé = refus) et gel des montants (permis) ; seul le décompte
déposé les distingue. `is_no_op_change` reste juste (il exige déjà `vat_columns_match`).

### Les faits, lus en base (kesh-db)

**AC-5 — Une lecture, écrite ici dans le module de 84-1, trois lectrices.** 84-1 ne livre pas les lectures du gel
(84-1 AC-8, C-1-19 : trois lectures verrouillantes de plus auraient fait deux codes de la même requête) : 84-2 les écrit,
**une fois**, dans `crates/kesh-db/src/repositories/vat_returns.rs`, sur les index et la constante de statut de 84-1 :

- `filed_freeze_facts_in_tx(conn, company_id, entry_ids: &[i64], dates: &[NaiveDate], lecture: Lecture) ->
  Result<VatFreezeFacts, DbError>`, avec `VatFreezeFacts { filed: Vec<FiledVatReturn>, counting: BTreeMap<i64,
  Vec<FiledVatReturn>>, reopened: Vec<ReopenedVatPeriod> }` : (i) `filed` — les décomptes **au statut `filed`** dont
  `[period_start, period_end]` contient l'une des `dates` (bornes incluses) : faits `vat_returns_filed` ; (ii)
  `counting` — par écriture de `entry_ids`, les décomptes **au statut `filed`** dont `vat_return_lines` porte une ligne
  de cette écriture (`journal_entry_id`, jamais `journal_entry_line_id` — C-2-3) : faits `vat_returns_counting` ;
  (iii) `reopened` — les versions de période **au statut `reopened`** qui couvrent l'une des `dates` : faits
  `vat_periods_reopened`. `FiledVatReturn` et `ReopenedVatPeriod` sont les types de `kesh-core` (AC-3) : aucune
  conversion intermédiaire ; les listes sont triées en Rust (AC-3, ordre des gels de même rang).
- `Lecture::Verrouillante` pour les écrivains et le geste, `Lecture::Conseil` pour l'écran (patron
  `freeze_bounds_in_tx`) : une fonction, jamais une copie « d'écran ».
- Index attendus de 84-1 : `idx_vat_returns_company_status_period (company_id, status, period_start, period_end)` et
  `idx_vat_return_lines_company_entry (company_id, journal_entry_id)`.
- Si, à l'étape 0, la fiche 84-1 fusionnée porte déjà des lectures du gel sous d'autres noms (les anciens noms de
  84-1 à la validation P1 de cette story, que 84-3a et 84-4a citaient ; l'harmonisation de l'epic les a alignées sur
  `filed_freeze_facts_in_tx`), 84-2 les remplace par celle-ci (une fonction, un code) et l'écrit au Change Log, ligne
  lue citée.

**Ce que rend le statut** : seul `filed` gèle ; `draft`, `reopened`, `superseded` ne sont **jamais** un gel (une
réouverture dégèle par son seul statut — 84-4a n'a rien à appeler). Tous les genres (`initial`, `correction`,
`annual`) sont lus de même (C-2-8), à une exception près, jugée dans `gels_from_facts` (AC-3) : une concordance
(`annual`) déposée ne gèle pas un état daté d'une période rouverte **après** son dépôt (Q-2-5) — les périodes
rouvertes sortent de la même lecture verrouillante (`GelFacts.vat_periods_reopened`, avec `reopened_at`). Une
fonction, `filed_freeze_facts_in_tx`, et **deux requêtes SQL au plus**, par `IN (…)` : (1) par les `dates`, sur
`vat_returns` — elle rend les listes (i) `filed` et (iii) `reopened`, triées par statut en Rust ; (2) par les
`entry_ids`, jointure `vat_return_lines` → `vat_returns` — elle rend la liste (ii) `counting`, et n'est pas émise
quand `entry_ids` est vide (création). Aucune lecture sans écriture ni date ; filtre `company_id` sur chaque table lue
(M7).

⛔ **Ce que verrouille la lecture `Verrouillante` (C-0-8, C-2-11) — et pourquoi le filtre de statut ne s'écrit pas
seul dans le SQL.** Un dépôt, une réouverture ou un rectificatif en cours tient **sa** ligne `vat_returns` `FOR UPDATE`
(rang 4 de la numérotation unique des verrous — 1 société, 2 `vat_years`, 3 exercices au dépôt, 4 `vat_returns`,
5 écritures ; C-0-8 précisé par C-0-13 — ; le brouillon tant qu'il n'est pas encore `filed`) avant de recalculer l'instantané. Une lecture
`WHERE status = 'filed'` servie par `idx_vat_returns_company_status_period (company_id, status, period_start, period_end)` ne
touche **pas** la ligne de ce brouillon : elle ne l'attend pas, ne voit rien de déposé, et une ligne codée créée
pendant le dépôt échapperait **à la fois** à l'instantané (calculé avant son `COMMIT`) et au gel. La lecture
verrouillante porte donc sur les statuts **susceptibles de changer** — `status IN ('draft', 'filed', 'reopened')`,
`LOCK IN SHARE MODE` (les constantes de `VatReturnStatus`, jamais des littéraux ; `superseded` est terminal) —, et
garde `filed` **après** la lecture, en Rust. Ainsi : un écrivain arrivé avant le verrou du dépôt tient la ligne du
brouillon en partagé, le dépôt l'attend et son recalcul voit la ligne codée (périmé : 84-3a, `VAT_RETURN_STALE` ; un
brouillon périmé se dépose toujours, avec accusé — C-0-15 —, le recalcul servant à l'écart signalé) ; un
écrivain arrivé après attend le `COMMIT` du dépôt, lit `filed` et refuse. Même raisonnement pour une réouverture
(`filed` → `reopened`, l'écrivain attend et lit `reopened` : permis) et pour la lecture par écriture (la jointure
verrouille les lignes `vat_returns` des décomptes qui comptent l'écriture, brouillon compris). La lecture `Conseil`
filtre directement dans le SQL : `status IN ('filed', 'reopened')` pour la requête par dates (les périodes rouvertes
servent l'exception de la concordance), `status = 'filed'` pour la requête par écriture. **Si 84-1 a écrit le filtre `filed` dans le SQL de sa lecture verrouillante,
84-2 l'écrit correctement dès l'origine** (M10).

**Pourquoi elle reste nécessaire avec le verrou des exercices du dépôt (C-0-13).** `lock_for_filing_in_tx` verrouille les
exercices de la période **avant** la ligne `vat_returns` : un écrivain qui tient l'exercice de sa date attend le dépôt
(ou le précède et le fait attendre) sans passer par la ligne du brouillon — c'est ce verrou qui sérialise création,
`PUT` et suppression avec un dépôt. La lecture verrouillante des statuts garde trois rôles : (a) la **réouverture**
(`filed` → `reopened`) ne prend aucun exercice : l'écrivain doit attendre sa ligne et lire `reopened` ; la
**regel** d'une période par le dépôt de la concordance (`reopened` → `filed`, C-0-16) en prend, elle : ce dépôt tient
les exercices de l'année (rang 3) et, au rang 4, toutes les versions de l'année (`lock_for_filing_in_tx` d'un `annual`) ;
la lecture verrouillante n'y ajoute qu'une défense pour une date hors de ces exercices (rôle (b)), et le test de la regel
attend par les exercices comme par la ligne, sans distinguer les deux ; (b) l'écrivain
dont la date tombe hors des exercices que le dépôt a verrouillés (écriture comptée datée d'un autre exercice, geste
« attributs ») ; (c) la défense en profondeur si l'ordre de 84-1 dérivait. **Empreinte de verrous** : sous REPEATABLE
READ la lecture parcourt, par `status IN (…)`, les entrées d'index jusqu'à `period_start <= date` et y pose des
verrous partagés (quelques lignes par société : au plus deux versions non remplacées par période — la rouverte et son brouillon rectificatif —, douze périodes par an au plus en périodicité mensuelle, plus la concordance) ; la jointure aux lignes en pose sur
`vat_return_lines` (immuables après le dépôt) — coût accepté, écrit ici pour que la revue ne le découvre pas.
**Attente de 84-1** : l'ordre est exercices (rang 3) **puis** lignes `vat_returns` (rang 4). La fiche 84-1 y est
désormais alignée (`lock_for_filing_in_tx` : rangs 1 à 5) ; l'ordre inverse serait un interblocage **certain** à chaque
chevauchement (l'écrivain tient l'exercice et attend la ligne du brouillon, le dépôt tient la ligne et attend
l'exercice), non plus aléatoire — d'où le test ici (AC-6, concurrence : aucun rejeu requis). Ses lectrices :

1. les **écrivains** du journal (AC-6), sous le verrou de l'exercice qu'ils tiennent déjà ;
2. `entry_gel_facts_in_tx` (`project_reassignment.rs:414`), qui remplit `vat_returns_filed`,
   `vat_returns_counting` et `vat_periods_reopened` de chaque `EntryGelFacts` (dates : la date de l'écriture) — y compris
   pour la réaffectation analytique et l'exposition, qui ne jugent que `OtherAttributes` (permis par les deux gels) :
   une lecture partagée de plus, acceptée, pour une seule fonction (C-2-18) ; `EntryGelFacts` reçoit le
   drapeau `coded` de l'écriture **avant** le geste, lu sur les lignes déjà verrouillées (`LockedLine` reçoit
   `vat_code_id`, même `SELECT … FOR UPDATE`, sans seconde lecture) ;
3. `screen_freeze_facts` / `screen_freeze_facts_many` (`journal_entries.rs:2073`, `:2098`), en `Conseil` ;
   `FaitsEcran` devient une structure nommée (`faits`, `date`, `comptes`, `coded`) — la lecture des lignes y ajoute
   `vat_code_id IS NOT NULL`.

**AC-6 — Les écrivains : création, modification, suppression.** Chacun lit les faits de l'AC-5 et les juge par
`refuse_frozen` (une décision `writer_refusal` par appel, comme 88-2) ; `refusal_of` convertit les deux gels
(AC-7). Positions, et précédence complète qui en résulte :

- **Création** (`create_in_tx_inner`, par où passent **toutes** les créations — saisie, conversion, contre-passation,
  validation et règlement des pièces, avoirs, factures fournisseur, lots de paiement, soldes de départ,
  rapprochements et leurs règles, prestataires, réévaluation, clôture) : faits lus pour la date de l'écriture (aucune
  écriture comptée : elle n'existe pas) ; jugés dans **l'appel de la position du verrou** (`:845`), état `coded` =
  une ligne du corps porte `vat`. Précédence : `NotFound` → `FISCAL_YEAR_CLOSED` → `LATER_FISCAL_YEAR_CLOSED` →
  `DATE_OUTSIDE_FISCAL_YEAR` → **`VAT_PERIOD_FILED`** → `ACCOUNT_FROZEN` (complet) → `PERIOD_LOCKED` →
  `ACCOUNT_FROZEN` (montants) → comptes (étape 2) → devises → contrôles de TVA (2-ter) → … La contre-passation
  recopie les codes (C-4-10) : datée du jour dans une période ouverte, elle passe ; datée de l'origine dans une
  période déposée (annulations `OriginDate`), elle est refusée `VAT_PERIOD_FILED`, comme `PERIOD_LOCKED` la refuse
  sous la borne.
- **Modification** (`update_in_tx`) : le calcul `let geste = update_gesture(…)` remonte **juste après l'étape 6-bis**
  (les lignes d'avant lues, la provenance des cours résolue), et un **appel propre** de `refuse_frozen`, étape
  « 6-bis-tva », se place **avant les contrôles de TVA (6-ter)** : faits lus pour l'écriture (comptée ?) et les deux
  dates ; états « avant » (`coded` = une ligne d'avant porte un code) puis « après » (`coded` = une ligne du corps
  porte `vat`). Précédence : … `DATE_OUTSIDE_FISCAL_YEAR` (5) → projets et comptes (6) → devises (6-bis) →
  **`VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED`** (6-bis-tva) → contrôles de TVA (6-ter) → `ACCOUNT_FROZEN` complet
  (6-quater) → `PERIOD_LOCKED` (7) → `ACCOUNT_FROZEN` montants (7-gel) → lettrage (7-bis) → no-op (8). Motif de la
  position : un état figé parle avant un contenu refusé (« code inactif » sur une écriture comptée enverrait corriger
  la mauvaise chose) ; les gels de compte et le verrou gardent leur position, leurs tests de précédence restent verts.
  En particulier : changer un montant, la date, un compte, une ligne ou un code d'une écriture comptée →
  `VAT_RETURN_FROZEN` ; ne changer que le journal, le libellé ou les comptes analytiques → permis (C-2-3) ; un `PUT`
  identique → no-op ; déplacer hors de la période une écriture comptée → refusé (état « avant ») ; y faire entrer une
  écriture codée, ou ajouter un code à une écriture de la période → `VAT_PERIOD_FILED` (`attempted` = la date de
  l'état qui refuse) ; changer les montants d'une écriture **sans code** de la période → permis.
- **Suppression** (`delete_in_tx`, par la route et par la dévalidation d'une facture ou d'une facture fournisseur,
  quel que soit `enforce_ownership`) : faits lus pour l'écriture et sa date, jugés dans l'appel de la position du
  verrou (`:3153`), geste `Amounts`. Écriture comptée → `VAT_RETURN_FROZEN` ; écriture codée de la période →
  `VAT_PERIOD_FILED` ; écriture sans code de la période → permise.

Les doc-comments « # Ordre des refus » de `update` et de la suppression, la précédence écrite à l'étape 1-a de
`create_in_tx_inner` (`:762-767`) et les précédences recopiées dans `kesh-db/src/errors.rs` (`UnvalidationBlocker`,
`SupplierUnvalidationBlocker`, `:769`, `:844`) reçoivent les deux codes.

**AC-7 — Les refus (`DbError`, HTTP).** Deux variantes neuves de `DbError` (`crates/kesh-db/src/errors.rs`), avec leur
ligne dans `error_code()` (`:3474`) :

- `VatReturnFrozen { vat_return_id, period_start, period_end }` → **`409 VAT_RETURN_FROZEN`**, `details { vatReturnId,
  periodStart, periodEnd }` ;
- `VatPeriodFiled { vat_return_id, period_start, period_end, attempted }` → **`409 VAT_PERIOD_FILED`**, `details
  { vatReturnId, periodStart, periodEnd, attempted }`.

Dates en ISO dans `details`, en forme suisse dans le `message` (traduit, AC-12). **Un seul constructeur** chacune :
`refusal_of` (`journal_entries.rs:1917`), dont le bras `Invariant` disparaît (et le test `:4114` attend désormais les
deux refus). `kesh-api/src/errors.rs` : une fonction `vat_freeze_details(&DbError) -> Option<Value>`, seule source des
`details` pour la réponse HTTP, `details_d_element` (`:2229`) et les lots (AC-8). Pour tout acteur, Administrateur et
clés compris (aucun accusé ne lève ces gels : seule la réouverture du décompte, 84-4a).

**AC-8 — Le geste « attributs de ligne », le recodage, les lots.**

- `line_attributes::apply_in_tx` : pas 8, l'état jugé porte `coded` = une ligne **avant ou après** le geste porte un
  code (la date ne change pas) ; les faits viennent d'`entry_gel_facts_in_tx` (AC-5). Recoder une ligne d'une écriture
  comptée → `VAT_RETURN_FROZEN` ; coder une ligne d'une écriture de la période déposée → `VAT_PERIOD_FILED` ; ne changer
  que le libellé ou un compte analytique d'une écriture comptée → permis. La clé d'ex æquo (`:664`) reste celle du rang.
- Recodage (route de lot, `vat_recoding`) : ses applications passent par `apply_in_tx` (aucune garde à ajouter) ;
  `refus_d_element` (`vat_recoding.rs:1184`) classe `VatReturnFrozen` et `VatPeriodFiled` en refus d'élément
  (`failed[]` avec le code et `details` de l'AC-7, jamais une erreur de requête) ; la page et l'appariement lisent le
  verdict `VatAttributes` par les faits d'écran (AC-5) : une écriture de la période déposée y est annoncée refusée,
  cause `VAT_PERIOD_FILED` (la table la refuse sans ligne codée, AC-2), sans attendre le clic.
- Lots (*Pattern batch* de `CLAUDE.md`) : tout site de production qui porte un bras `DbError::AccountFrozen` pour en
  faire un refus **par proposition** ou de domaine reçoit le symétrique pour les deux gels, par **un** constructeur
  `vat_freeze_failed_proposal(bank_transaction_id, &DbError) -> Option<FailedProposal>` à côté
  d'`account_frozen_failed_proposal` (`reconciliation.rs:686`). Sites relevés à la rédaction, à recontrôler à
  l'étape 0 par `grep -rn "AccountFrozen" crates/kesh-api/src crates/kesh-db/src` (hors tests) :
  `reconciliation.rs:930`, `:3824`, `:5042` ; `provider_accept.rs:1586` ; `grouped_settlements.rs:1314` → variante
  neuve `GroupRefusal::VatFrozen { error: …, }` (une variante portant le code et les champs de l'AC-7, ou deux —
  choix du développement, écrit au Change Log), rang 28 (et 29) dans `reconciliation_group.rs:1097` et son bras de conversion en `FailedProposal` (`:518`), ligne au test
  `every_refusal_has_its_code_and_details`. Les autres occurrences (`letterings.rs:860`, `:2636`,
  `accounts.rs:4708`, `vat_recoding.rs:1833`, `journal_entries.rs:4097`) sont des constructions ou des tests,
  classées comme telles au Change Log. Aucun refus d'une proposition n'escalade en erreur HTTP de la requête.

### Les taux figés

**AC-9 — `409 VAT_RATE_FROZEN` (C-2-9, C-2-10).** Une ligne **comptée** est une ligne de `vat_return_lines` d'un
décompte au statut `filed` de la société ; elle **relève** d'un taux si sa `rate_category` (colonne **par valeur** de
84-1, C-1-1 : l'instantané fait foi, `vat_codes` n'est pas relu) égale la catégorie du taux **et** que le taux porte la juridiction du formulaire
(`vat_form::JURIDICTION_DU_FORMULAIRE` : le formulaire ne compte que les lignes de cette juridiction,
`vat_form.rs:50`, `:78`) — un taux d'une autre juridiction ne relève d'aucune ligne comptée et passe sans lecture.
Est refusé, avec `DbError::VatRateFrozen { vat_rate_id:
Option<i64>, vat_return_id, period_start, period_end, entry_date }` → `409 VAT_RATE_FROZEN`, `details { vatRateId,
vatReturnId, periodStart, periodEnd, entryDate }` (la ligne comptée de plus petite date, puis de plus petit
décompte), tout changement d'un taux qui modifierait le taux résolu à la date d'une ligne comptée qui en relève :

- `update_for_company` : changement de `valid_to` → l'intervalle entre l'ancienne et la nouvelle fin (`NULL` = +∞,
  borne de fin exclusive) contient la date d'une ligne comptée ; changement d'`active` (dans un sens ou l'autre) →
  la validité `[valid_from, valid_to)` en contient une ; le **libellé seul** est toujours permis ;
- `deactivate_for_company` : la validité en contient une ;
- `create_for_company` : la validité du taux créé en contient une (route `POST /vat-rates` et installation du jeu
  suisse, `vat_codes.rs:654`).

Raccourcir la validité d'un taux **après** la dernière ligne comptée reste permis : c'est le geste d'un changement de
taux légal (Q-2-2). Le contrôle vit **dans les trois fonctions du dépôt**, après la lecture du taux et la vérification
de version, avant l'`UPDATE`/`INSERT` — la lecture `counted_line_in_rate_range_in_tx(tx, company_id,
rate_category, from, to: Option<NaiveDate>)` (écrite par 84-2 dans le module de 84-1, AC-5 : bornes **incluses**,
`Lecture::Verrouillante`, index `idx_vat_return_lines_company_category_date`), qui ne lit pas `vat_rates` (garde
`vat_rates_acces_garde.rs` inchangée). Elle (i) rend la **première** ligne comptée (plus petite date, puis plus petit
décompte) — `Option<LigneCompteeDuTaux { vat_return_id, period_start, period_end, entry_date }>` — et non un booléen,
faute de quoi les `details` de `VAT_RATE_FROZEN` ne se remplissent pas ; (ii) reçoit l'intervalle des taux, semi-ouvert
(`[valid_from, valid_to)`, `vat_rates.rs:16-17`), converti une fois en bornes incluses (`to = fin − 1 jour`, `None`
pour `+∞`) par une fonction pure testée (veille et jour de la fin). Les trois fonctions du dépôt s'appellent **après la
sentinelle** que leurs routes prennent en début de transaction (`routes/vat.rs`) : la lecture verrouillante attend un
dépôt ou une réouverture concurrents, qui tiennent la même sentinelle. Les routes `vat.rs` ne changent pas, sinon leur
documentation. Les codes TVA comptés sont déjà gardés : un code employé ne change ni de genre, ni de chiffre, ni de
catégorie (`409 VAT_CODE_IN_USE`, `routes/vat_codes.rs:747-756`) — rien à ajouter, écrit à l'inventaire (AC-11).

### L'écran

**AC-10 — La cause montrée par `editPermission`.** `modification_state` et la page du recodage passent l'état
`coded` lu (AC-5) ; `FreezeCauseResponse::from` (`routes/journal_entries.rs:372`) rend, pour les deux gels, `label:
null` et `details { "vatReturnId", "periodStart", "periodEnd" }`. **Aucun motif** neuf de `modificationBlockedBy` :
comme sous gel des montants, *Modifier* reste offert (journal, libellé et comptes analytiques modifiables) et
`editPermission.amounts` dit que les montants ne changent plus (C-2-6). Frontend, le strict nécessaire pour rester
juste et vert (le formulaire qui grise aussi la TVA est de 84-3b) :

- `FreezeCauseCode` (`journal-entries.types.ts:261-268`) : `VAT_RETURN_FILED` remplacé par `VAT_RETURN_FROZEN` et
  `VAT_PERIOD_FILED` ; `FreezeCause.details` reçoit `vatReturnId`, `periodStart`, `periodEnd` ;
- `freezeCauseLabel` (`edit-permission-messages.ts:33`) : deux bras, dates en forme suisse (`formatSwissDate`) ;
- `editPermissionNotice` (`:126-146`) : une cause `VAT_RETURN_FROZEN` ou `VAT_PERIOD_FILED` sur écriture modifiable
  dit « Seuls le journal, le libellé et les comptes analytiques restent modifiables : ni les montants ni les codes
  TVA. » (clé neuve), jamais la phrase qui annonce le code TVA corrigeable ;
- `editRefusalOutcome` (`form-helpers.ts:174`) : `VAT_RETURN_FROZEN` et `VAT_PERIOD_FILED` → `stay` (la saisie ou
  la date est en cause ; recharger la fiche perdrait la saisie), comme `ACCOUNT_FROZEN` ; le message du serveur
  (AC-12) dit le motif ;
- `failedProposalLabel` (`reconciliation/failed-proposal-label.ts`, `case 'ACCOUNT_FROZEN'` `:415`) : deux bras,
  `VAT_PERIOD_FILED` (une acceptation par lot datée d'une période déposée : le cas réel) et `VAT_RETURN_FROZEN`
  (défensif), qui lisent `details.periodStart` et `details.periodEnd` en date suisse, avec un repli sans dates ;
  `failed-proposal-label.test.ts` et le décompte des codes en commentaire se **recomptent** (le relevé des littéraux
  de `reconciliation.rs` gagne les deux codes de `vat_freeze_failed_proposal`) ;
- dévalidations (`supplier-invoice-unvalidate.ts`, `invoice-cancel.ts` et la page de la facture) : la dévalidation
  qui rend `409 VAT_RETURN_FROZEN` montre le message du serveur ; si un bras exhaustif (`never`) force un cas, il le
  reçoit — relevé à l'étape 0, ligne lue citée ; les prédictions de lecture restent un angle mort (AC-11) ;
- `vat-recoding.ts` : `causeDeRefus` reconnaît les deux codes quand `details` porte les dates (phrase de la cause) ;
  `remedeGel` rend `null` pour eux (le remède, rouvrir le décompte, vient avec 84-4b) ; `vat-recoding.test.ts:421`
  suit.

### Inventaire clos et sites non résolus

**AC-11 — L'inventaire des écrivains juge aussi le gel de TVA.** `crates/kesh-api/tests/journal_frozen_inventory.rs` :
chaque entrée du `REGISTRE` reçoit un second statut, **pour le gel de TVA**, avec sa raison non vide (le diff dans
les deux sens est inchangé ; une entrée sans statut de TVA ne compile pas). Statuts attendus :

| Site | Gel de TVA |
|---|---|
| `journal_entries.rs` `insert_lines` | gardée par ses appelants (création, modification) |
| `create_in_tx_inner` | gardée : faits de l'AC-5, position du verrou (AC-6) |
| `update_in_tx` | gardée : étape 6-bis-tva (AC-6) |
| `delete_in_tx` | gardée : position du verrou (AC-6) |
| `delete_all_by_company` | exception : démontage des tests (inchangé) |
| `letterings.rs` `create_group_inner`, `dissolve_group_inner` | hors du gel : le lettrage est un « autre attribut », permis par la table (conception § 6.1) |
| `project_reassignment.rs` `reassign_lines_in_tx` | hors du gel : le compte analytique est un « autre attribut » |
| `line_attributes.rs` `write_attributes_in_tx` | gardée par `apply_in_tx` (`VatAttributes`, faits d'`entry_gel_facts_in_tx`) |

Le doc-comment du test dit qu'il couvre les deux familles de gels, et ses angles morts restent ceux de 88-1b.

**Sites hors du journal, inventaire clos** (chacun résolu ou écrit comme angle mort assumé, au Change Log, ligne lue
citée) :

| Site | Sort |
|---|---|
| taux (`vat_rates.rs` : création, modification, désactivation) | **résolu** : AC-9 |
| codes TVA (`routes/vat_codes.rs` `update_vat_code`, `delete`) | **résolu par l'existant** : `VAT_CODE_IN_USE` (un code compté est employé par sa ligne d'écriture, figée par l'AC-6) |
| réglages par année (`vat_settings`, `vat_years` : méthode, périodicité, mode, date d'autorisation, référence d'une année qui porte un décompte déposé) | **résolu par l'existant, branché par 84-1** : `vat_settings::year_has_filed_period` (`vat_settings.rs:147-170`, point d'accroche `ACCROCHE-TVA-4`, branché par 84-1 AC-11 sur `filed_at IS NOT NULL`) fait refuser `VAT_YEAR_FILED` par les trois routes (`routes/vat_settings.rs:536`, `:864`, `:945`) dès qu'un champ gouverné change (`ReglageAnnee::gouverne_autrement`, `kesh-core/src/accounting/vat_settings.rs:346`) ; les deux conventions (prix TTC, arrondi aux 5 centimes) restent libres (C-3-13 de l'Epic 81) — l'instantané garde son `rounding_5ct`. 84-2 n'y ajoute rien (Q-2-4) |
| restauration d'installation (`kesh-db/src/backup.rs`) | angle mort assumé : elle remplace la base entière, `vat_returns` et `vat_return_lines` compris (inventaire de 84-1) — l'état restauré est cohérent ; ni gel ni dégel à juger |
| rejeu post-restauration (`post_restore.rs`) | angle mort assumé : aucun rejeu n'écrit le journal (registre de 88-1b) ; la migration de 84-1 est DDL seul |
| remise à zéro de la démo (`kesh-seed`) | hors périmètre : remplace la société de démonstration entière |
| imports bancaires (CAMT, CSV, prestataires) | n'écrivent pas le journal ; l'acceptation passe par la création (AC-6) |
| prédictions de lecture qui n'annoncent pas le gel : `SettlementCancelBlocker` / `cancelBlockedBy` (annulations `OriginDate`), `blockers[]` de l'aperçu de réévaluation, `reversal_blockers` | **non résolues**, angle mort assumé (« la lecture n'annonce pas `VAT_PERIOD_FILED`, le geste le rend au clic ») ; une issue à ouvrir (« À reporter »), comme celles de 88-1b |
| serveur MCP | lecture seule ; ne projette pas `editPermission` (à recontrôler à l'étape 0 : `grep -rn "edit_permission\|EditPermission" crates/kesh-api/src/mcp`) |

**AC-12 — i18n, quatre locales.** Clés neuves (fr-CH, de-CH, it-CH, en-CH ; repli Svelte et repli Rust égaux à la
valeur fr-CH, garde G9 de `textes_coherents.rs`) :

- serveur : `journal-entries-vat-return-frozen` (« Cette écriture est comptée dans le décompte de TVA déposé du
  { $periodStart } au { $periodEnd } : ni ses montants ni ses codes TVA ne se modifient, et elle ne se supprime pas.
  Corrigez par une écriture datée d'une période ouverte, ou faites rouvrir le décompte par un administrateur. »),
  `journal-entries-vat-period-filed` (« La période de TVA du { $periodStart } au { $periodEnd } est déposée : aucune
  ligne codée datée du { $attempted } ne s'y crée, ne s'y modifie ni ne s'y recode. Datez la correction dans une
  période ouverte, ou faites rouvrir le décompte par un administrateur. »), `vat-rate-frozen` (« Ce taux sert à une
  ligne comptée dans le décompte de TVA déposé du { $periodStart } au { $periodEnd } (écriture du { $entryDate }) :
  ce changement modifierait ce décompte. ») ;
- lots (`failed[]`, libellés de l'écran de rapprochement) : `reconciliation-failed-vat-period-filed` (« La période de
  TVA du { $start } au { $end } est déposée : aucune écriture codée ne peut y être datée. »),
  `reconciliation-failed-vat-period-filed-generic` (« Cette date tombe dans une période de TVA déposée : aucune
  écriture codée ne peut y être datée. »), `reconciliation-failed-vat-return-frozen` et
  `reconciliation-failed-vat-return-frozen-generic` (« Cette écriture est comptée dans un décompte de TVA déposé : elle
  ne se modifie plus. ») — le patron des clés `reconciliation-failed-account-frozen(-generic)` ;
- écran : `journal-entries-freeze-vat-return-filed` **renommée** `journal-entries-freeze-vat-return-frozen` (« Le
  décompte de TVA déposé du { $start } au { $end } compte cette écriture. ») — jamais affichée jusqu'ici (C-2-12) ;
  `journal-entries-freeze-vat-period-filed` (« La période de TVA du { $start } au { $end } est déposée : une ligne
  codée n'y entre plus. ») ; `journal-entries-freeze-remaining-other-attributes` (AC-10).

`sitesTotal` (`i18n-keys.test.ts:1606`) se **recompte** depuis la source ; `npm run lint-i18n-ownership` vert.

**AC-13 — Documentation.**

- `docs/api-external.md` : codes de cause (`:464`, retirer « `VAT_RETURN_FILED` réservé », ajouter les deux codes et
  leurs `details`) ; le tableau des refus du `PUT` (`:488-493`) et la note de changement de contrat (`:499`) reçoivent
  `409 VAT_RETURN_FROZEN` et `409 VAT_PERIOD_FILED`, avec leur position ; la suppression, la création, le
  `PATCH …/line-attributes`, le lot de recodage (`failed[]`) et les lots de rapprochement de même ; les routes
  `/vat-rates` (`POST`, `PUT`, `DELETE`) reçoivent `409 VAT_RATE_FROZEN`, et la dévalidation d'une facture et d'une
  facture fournisseur (qui supprime l'écriture) `409 VAT_RETURN_FROZEN` / `VAT_PERIOD_FILED` à leur tableau de refus. ⚠️ Changement de contrat (des gestes qui
  réussissaient sont refusés), *depuis la release de l'Epic 84*.
- Manuel FR (`.tex` seul, **sans PDF**) : `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`, § « Pourquoi
  une écriture est en lecture seule » (`:332-397`) — une ligne « Décompte de TVA déposé » au tableau des gels
  (montants refusés, code TVA refusé, autres attributs permis, levée : réouverture du décompte), le paragraphe
  `:359-361` (« n'est pas encore en vigueur ») récrit : les deux portées, l'écriture sans code permise, la correction
  par une écriture datée d'une période ouverte ; la phrase de la fiche. Le chapitre des taux (s'il en a un : `grep -rn
  "taux" docs/manual/fr/chapitres/administration/*.tex`) dit le refus `VAT_RATE_FROZEN` et le geste permis
  (raccourcir après la dernière ligne comptée). `securite.tex` : un point « Un décompte de TVA déposé » à côté de celui du gel de compte (`:122`), et la liste des
  refus de la dévalidation (`:77`) reçoit `409 VAT_RETURN_FROZEN` ; les sections de la dévalidation du manuel
  utilisateur de même (`grep -rn "verrou de période" docs/manual/fr/chapitres/utilisateur/*.tex` pour les relever).
- Contrôle du PDF : non régénéré ici (release seulement) ; la passe de revue contrôle le `.tex`.

**AC-14 — Captures d'écran** (thème clair, base de démonstration jetable, décompte posé par le dépôt de 84-1 ou par
SQL sur cette base, jamais sur 8888/8889) : fiche d'une écriture **comptée** (cause et phrase de ce qui reste
permis) ; fiche d'une écriture **sans code** datée d'une période déposée (rien sur les montants, la cause en « Aussi »
s'il y a lieu, ou la phrase de la table) ; dialogue *Modifier les attributs* d'une écriture comptée (cellules de TVA
fermées, libellé ouvert) ; page du recodage avec une écriture refusée `VAT_PERIOD_FILED`. Rangées hors du dépôt
(`kesh-gate-logs/epic-tva/epic-84/e842/captures/`), jointes au Dev Agent Record et au prompt de la revue.

## Tasks / Subtasks

- [x] T0 — Étape 0 : recontrôler au code chaque ligne citée (Change Log, ligne lue citée) ; lire la fiche de 84-1
  telle que fusionnée (noms, index, fonction de dépôt et ses verrous — Dépendances) ; `grep -rn "VatReturnFiled\|
  vat_returns_filed\|VAT_RETURN_FILED" crates frontend/src docs` ; `grep -rn "AccountFrozen" crates/kesh-api/src
  crates/kesh-db/src` ; `grep -rn "CancellationDating::OriginDate" crates/kesh-db/src crates/kesh-api/src` ; relire les sites frontend du
  code `ACCOUNT_FROZEN` (`grep -rn "ACCOUNT_FROZEN" frontend/src --include=*.ts --include=*.svelte`) : chacun reçoit les
  deux codes neufs ou se classe au Change Log (AC-10).
- [x] T1 — Tests d'abord (rouges sans le code) : `freezes.rs` (AC-1 à AC-3), dépôt (AC-5, AC-6, AC-8, AC-9), API
  (AC-7, AC-8, AC-10), inventaire (AC-11), Vitest (AC-10).
- [x] T2 — Série 1 : table et faits (AC-1 à AC-4), lecture (AC-5), écrivains (AC-6), refus (AC-7), geste et lots
  (AC-8), inventaire (AC-11).
- [x] T3 — Série 2 : taux (AC-9), écran et frontend (AC-10), i18n (AC-12), documentation (AC-13), captures (AC-14).
- [x] T4 — Mutations prescrites (ci-dessous), chacune rouge puis défaite ; propagation du symptôme (grep des codes et
  du nom renommé sur tout le dépôt, quatre locales, manuel).
- [x] T5 — Gates au dernier commit de code : nextest **complète** (patch `kesh-db`), `front.sh`, `fmt` + `clippy`
  workspace ; E2E partiel `journal-entry-freezes.spec.ts`, `journal-entry-line-attributes.spec.ts`,
  `vat-recoding.spec.ts` (non-régression ; aucune spec neuve — C-2-15).

## Tests prescrits

**kesh-core (`freezes.rs`, `mod tests`)** — table complète des deux variantes × trois gestes, `lignes_codees` vrai et
faux (AC-2) ; `gels_from_facts` : borne de début, borne de fin, veille et lendemain (bornes incluses), état sans code
(`lignes_codees: false`), comptage émis quelle que soit la date, ordre émis = rang ; rang complet 0 à 6
(`codes_and_labels_of_the_causes` et le test de rang mis à jour) ; `writer_refusal` : `VatReturnFrozen` +
`AccountFrozenFull` → le décompte ; `VatPeriodFiled` + `PeriodLocked` → la période ; `FiscalYearClosed` +
`VatReturnFrozen` → l'exercice ; `edit_permission` sous `VatReturnFrozen` + gel des montants : `OtherAttributes`
permis, `VatAttributes` refusé par le décompte ; concordance (`annual: true`) et état daté d'une période de
`vat_periods_reopened` rouverte **après** `filed_at` → aucun gel du décompte annuel, mais un décompte de période
déposé sur la même date gèle toujours ; période rouverte **avant** `filed_at` (instants égaux compris) et restée
rouverte — cas inatteignable par les routes depuis C-0-16 (84-5 la regèle au dépôt), bâti ici par faits fabriqués et
gardé comme défense — ou état hors des périodes rouvertes → gel annuel émis ; période regelée par la concordance (sa
version au statut `filed`, plus aucune `vat_periods_reopened` sur la date) → gel par sa propre version **et** par la
concordance ; ordre des gels de même rang : décomptes de période par `period_start`
puis `id`, la concordance en dernier (la cause rendue par `edit_permission` est celle du décompte de période). Le test `verdict_of_the_eighteen_cells`
(`freezes.rs:883`) change de nom et de compte avec la table.

**kesh-db (`crates/kesh-db/tests/vat_return_freezes.rs`, neuf ; décomptes posés par le dépôt de 84-1)** :
création codée dans la période → `VatPeriodFiled` (bornes) ; sans code → permise ; codée hors période → permise ;
décompte `draft`, `reopened`, `superseded` → aucun gel ; autre société → aucun gel ; `PUT` d'une écriture comptée :
montant, date (sortie de la période), compte, ligne ajoutée, **code seul** → `VatReturnFrozen` ; libellé, journal,
compte analytique → permis ; identique → no-op ; `PUT` d'une écriture sans code de la période : montants → permis,
ajout d'un code → `VatPeriodFiled` ; écriture codée déplacée **dans** la période → `VatPeriodFiled`, `attempted` = la
nouvelle date ; suppression comptée (route et `invoices::unvalidate`) → `VatReturnFrozen` ; `apply_in_tx` : code
d'une ligne comptée → `VatReturnFrozen`, code posé sur une écriture sans code de la période → `VatPeriodFiled`,
libellé d'une comptée → permis ; contre-passation `/reverse` datée du jour (période ouverte) → permise ; annulation
`OriginDate` d'une écriture codée de la période → `VatPeriodFiled` ; précédence : exercice clos avant le décompte,
décompte avant gel complet et verrou de période, et, au `PUT`, `VatReturnFrozen` avant un refus des contrôles de TVA
(code inactif dans le corps) ; taux (AC-9) : fin raccourcie avant une ligne comptée → `VatRateFrozen`, après la
dernière → permis, libellé seul → permis, désactivation → refusée, création couvrant une ligne comptée → refusée,
autre catégorie ou juridiction → permis, décompte `reopened` → permis. **Concurrence** (aides
`test_fixtures::attendre_une_requete_en_cours`, `sonde_verrou_nowait`) : un dépôt (`lock_for_filing_in_tx` non
commité, qui tient les exercices de la période puis le brouillon) fait **attendre** la création d'une ligne codée datée
de sa période, qui rend `VatPeriodFiled` après le `COMMIT` du dépôt ; une création codée qui tient l'exercice fait
attendre `lock_for_filing_in_tx` (le recalcul de 84-3a voit alors la ligne) ; un dépôt et une création codée de la même
période, lancés ensemble, se terminent **sans interblocage** (aucun rejeu : l'ordre C-0-13 est tenu) ; un brouillon
verrouillé par `lock_for_update_in_tx` **sans** les exercices (suppression d'un brouillon, rectificatif) fait attendre
la création d'une ligne codée datée de sa période (la lecture verrouillante des statuts, rôle (c) de l'AC-5) ; une
réouverture non commitée (aucun exercice) fait attendre un `PUT` d'une écriture comptée, qui passe après son `COMMIT` ;
un `PUT` d'une écriture comptée et le dépôt qui la verrouille, lancés ensemble : l'un des deux est rejoué (cycle
écriture/exercice rompu par InnoDB, `retry_on_deadlock`), l'état final est celui d'un ordre sériel. **Concordance** : concordance déposée puis période rouverte **après** → ligne codée de cette période permise,
écriture comptée par la seule concordance et datée de cette période permise ; période rouverte **avant** le dépôt, puis
concordance déposée par la séquence de 84-5 (`lock_for_filing_in_tx`, `mark_filed_in_tx`,
`mark_reopened_refiled_in_tx` — C-0-16) → la période est regelée (`filed`) : ligne codée refusée `VAT_PERIOD_FILED`
(cause : sa propre version, rendue avant la concordance), écriture comptée par la seule concordance refusée
`VAT_RETURN_FROZEN` ; puis la même période rouverte de nouveau (`reopened_at > filed_at`) → permise ; hors de toute
période rouverte → refusée. Le cas d'une période restée rouverte au dépôt de la concordance ne se bâtit pas ici (aucune
route ne le produit) : il est couvert par le test pur de `kesh-core`. Tests de précédence existants (88-1b, 88-2) verts **sans changement d'assertion** (AC-4).

**kesh-api (`crates/kesh-api/tests/vat_return_freezes_e2e.rs`, neuf)** : `409 VAT_RETURN_FROZEN` et `details` au
`PUT` et au `DELETE` ; `409 VAT_PERIOD_FILED` au `POST /journal-entries` et au `PATCH …/line-attributes` ; lot de
recodage : `failed[]` porteur du code, `200` ; une acceptation de rapprochement par règle codée : `failed[]` porteur du
code ; `409 VAT_RATE_FROZEN` sur `PUT` et `DELETE /vat-rates/{id}` ; `GET /journal-entries/{id}` : `editPermission`
avec les causes et `details` ; un acteur clé d'API refusé de même. Test unitaire du `failed[]` dans
`reconciliation.rs` (patron `account_frozen_is_reported_as_a_business_refusal`, `:7848`) et ligne au test des rangs de
`reconciliation_group.rs`.

**Frontend (Vitest)** : `edit-permission-messages.test.ts` (deux causes, phrase de ce qui reste permis, dates
suisses) ; `vat-recoding.test.ts` (`causeDeRefus`, `remedeGel`) ; `i18n-keys.test.ts` recompté.

**Mutations prescrites** (chacune doit rougir au moins un test nommé au Change Log) : M1 `gels_from_facts` ignore
`vat_returns_counting` ; M2 borne de fin exclusive (`<` au lieu de `<=`) ; M3 `update_gesture` ne rend jamais
`VatAttributes` ; M4 le filtre de statut de la liste `filed` admet `reopened` ; M5 `lignes_codees` toujours vrai (une écriture sans code
de la période refusée) ; M6 `lignes_codees` ignoré par la table (montants toujours permis sous `VatPeriodFiled`) ;
M7 filtre `company_id` retiré de la lecture des faits ; M8 contrôle du taux sur la seule nouvelle fin (au lieu de
l'intervalle entre les deux fins) ; M9 l'appel 6-bis-tva déplacé après 6-ter (le test de précédence du `PUT` rougit) ;
M10 la lecture verrouillante filtre `status = 'filed'` dans le SQL (le test du brouillon verrouillé par
`lock_for_update_in_tx` sans les exercices rougit) ; M11 l'exception de la concordance retirée (le test « concordance
puis période rouverte après » rougit) ; M12 la comparaison `reopened_at > filed_at` devenue `>=` ou retirée (le test pur de
`kesh-core` de la période rouverte avant le dépôt de la concordance, faits fabriqués, instants égaux compris, rougit) ; M13 l'ordre des gels de même rang inversé (la
concordance avant le décompte de période : le test d'ordre rougit).

## Dépendances

**Ce que 84-2 attend de 84-1** (à recontrôler par la validation, puis à l'étape 0) :

1. les tables et colonnes de la fiche 84-1 (AC-2, AC-3) : `vat_returns` (`id`, `company_id`, `period_start`,
   `period_end`, `kind`, `status` ∈ {`draft`, `filed`, `reopened`, `superseded`}, `filed_at` et `reopened_at` — lus
   par l'AC-3 et l'AC-5, borne `reopened_at > filed_at`) et `vat_return_lines`
   (`vat_return_id`, `company_id`, `journal_entry_id`, `journal_entry_line_id`, `entry_number`, `entry_date`,
   `vat_code_id`, `rate_category` — colonne ajoutée par 84-1, C-1-1, lue par l'AC-9) ;
2. **les index de 84-1** : `idx_vat_return_lines_company_entry (company_id, journal_entry_id)` (portée a),
   `idx_vat_returns_company_status_period (company_id, status, period_start, period_end)` (portée b, lu par `status IN (…)`, AC-5)
   et `idx_vat_return_lines_company_category_date (company_id, rate_category, entry_date)` (AC-9) — sans eux chaque
   `PUT` balaie les instantanés, et la lecture verrouillante poserait ses verrous sur toute la table ;
3. `journal_entry_line_id` documenté comme **informatif** (il peut désigner une ligne remplacée par un `PUT`
   d'attributs permis, ou réécrite après une réouverture) : le gel lit `journal_entry_id` ;
4. le module `crates/kesh-db/src/repositories/vat_returns.rs`, avec de quoi **créer un brouillon et le déposer** dans
   un test (`create_draft_in_tx`, `lock_for_update_in_tx`, `lock_for_filing_in_tx`, `mark_filed_in_tx`,
   `mark_reopened_in_tx`, `mark_reopened_refiled_in_tx` — la transition `reopened → filed` de C-0-16, qui fait
   réapparaître une version `filed`, donc un gel ; les tests de
   84-2 n'emploient aucune route), **sans** les lectures du gel : 84-1 les laisse à 84-2 (84-1 AC-8, C-1-19), qui y
   écrit `filed_freeze_facts_in_tx` (AC-5) et `counted_line_in_rate_range_in_tx` (AC-9) ;
5. **l'ordre unique des verrous** (C-0-8 précisé par C-0-13) : tout geste qui change le statut d'un décompte prend 1) la
   ligne `companies` (sentinelle), 2) la ligne `vat_years (company_id, year)`, 3) pour le dépôt, les exercices qui
   chevauchent la période (`FOR UPDATE`, par `start_date`), 4) la ou les lignes `vat_returns` visées `FOR UPDATE` (pour le dépôt d'une concordance `annual` : toutes les versions
   de l'année, C-0-16), 5) les
   écritures comptées — et **recalcule l'instantané après**, sur une vue ouverte après ces verrous (84-3a, *Séquence
   du dépôt*). 84-2 **exige** le verrou des exercices par le dépôt, **avant** les lignes `vat_returns` : c'est lui qui
   sérialise création, `PUT` et suppression avec un dépôt ; la lecture verrouillante des statuts (AC-5) couvre la
   réouverture (aucun exercice) et les dates hors des exercices verrouillés ;
6. le type d'entité du statut (`VatReturnStatus`, 84-1 AC-6) avec sa chaîne SQL, pour que les statuts lus s'écrivent
   par la constante et non en littéral.

**Ce que 84-2 attend de 84-3a** : rien de plus que d'appeler la transition de 84-1 ; les codes `409` et leurs `details`
existent après 84-2 (aucun mappage à refaire) ; sa section de `docs/api-external.md` renvoie à celle de 84-2 pour le
gel. La **proposition du verrou de période** reste de 84-3a (le gel tient sans elle).

**Ce que 84-2 attend de 84-3b** : le **formulaire** d'écriture grise aussi les champs de TVA quand
`editPermission.vatAttributes.verdict !== 'allowed'` (aujourd'hui seuls `amounts` le font, `JournalEntryForm.svelte:208`) ;
l'**E2E** de la fiche d'une écriture comptée, une fois le dépôt possible par l'écran ; les captures du formulaire.

**Ce que 84-2 attend de 84-4a** : que la réouverture passe le statut à `reopened` et le rectificatif déposé l'ancien
à `superseded` — le gel suit le statut sans autre appel. Un rectificatif déposé refige la période et ses lignes comptées.

**Ce que 84-2 attend de 84-5** : qu'une concordance déposée ait `period_start` = début et `period_end` = fin de
l'année de TVA, et qu'elle dise quelles lignes son instantané compte ; 84-2 la gèle comme tout décompte (C-2-8),
sauf sur les dates d'une période rouverte après elle (Q-2-5) ; qu'à son dépôt elle regèle, dans la même transaction,
les périodes de l'année encore rouvertes (`mark_reopened_refiled_in_tx`, C-0-16) — le gel suit alors leur statut
`filed` sans autre appel ; et que la réouverture d'une période reste possible après une concordance déposée (84-4a,
C-0-12 ; conception § 4, dernière ligne).

**84-6a, 84-6b** : aucune attente (les pièces ne touchent pas le journal).

**Epic 83** : 83-1b (le formulaire lit les taux en portée `Historique`) — la règle des taux (AC-9) en dépend : un taux
désactivé compte encore ; aucune attente neuve. **Epic 88, Epic 82** : le code existant, cité au Contexte.

## Dev Notes

- **Ne refais pas le gel de l'Epic 88** : une table (`verdict_of`), deux lectrices (`edit_permission`,
  `writer_refusal`), une fabrique de gels (`gels_from_facts`), une conversion (`refusal_of`). Les deux variantes s'y
  ajoutent ; aucune décision de gel n'est écrite ailleurs (le contrôle des taux, AC-9, n'est pas un gel d'écriture :
  il protège l'instantané d'un autre côté, et ne lit pas la table).
- **Générique** : aucun code du jeu suisse en dur ; « ligne codée » = `vat_code_id` présent, quel que soit le rôle
  (Q-2-7) ; la catégorie d'une ligne comptée se lit sur l'instantané (`rate_category`), la juridiction par la
  constante `JURIDICTION_DU_FORMULAIRE` (AC-9). Toutes les périodicités et les deux modes (le gel lit
  des dates de période, non une périodicité).
- **Le gel par écriture** (conception § 1.3) : la portée (a) se lit par `journal_entry_id` ; une écriture comptée par
  une seule de ses lignes est figée entière.
- **Ordre des verrous (C-0-8, C-0-13)** : société → `vat_years (company_id, year)` → exercices qui chevauchent la
  période (`FOR UPDATE`, par `start_date`) → lignes `vat_returns` → écritures. Les écrivains du journal tiennent déjà
  l'exercice avant de lire `vat_returns` : la création tient l'exercice `FOR UPDATE` (`journal_entries.rs:689-691`)
  **sans** prendre la sentinelle (elle ne la prend que par la validation des projets, `:681-684`, avant l'exercice) ; le
  `PUT` tient l'écriture, puis la sentinelle si des projets sont nouveaux, puis l'exercice (`:2446-2459`) ; la
  suppression, l'écriture jointe à l'exercice ; le geste « attributs », la sentinelle puis les exercices
  (`entry_gel_facts_in_tx`). La lecture des faits de TVA vient **après** ces verrous, en partagé : sous-suite de
  l'ordre, aucun cycle ne passe par `vat_returns` ni `vat_years` (aucun écrivain ne prend `vat_years`). Les rôles du
  verrou des exercices du dépôt et de la lecture verrouillante des statuts sont à l'AC-5. **Cycle connu, sur les
  écritures et non sur `vat_returns`** : un dépôt tient les exercices puis verrouille les écritures comptées
  (`lock_for_filing_in_tx`), un `PUT`, une suppression ou une contre-passation tient l'écriture puis demande
  l'exercice — InnoDB le rompt (1213) et les deux côtés rejouent (`retry_on_deadlock` : `PUT`
  `routes/journal_entries.rs:1900`, geste « attributs » `:2119`, suppression `:2167`, création `:1251`, contre-passation
  `:763` et `:800` — lignes lues à la validation P2 ; recontrôler à l'étape 0, et le rejeu du dépôt de 84-3a). Les
  autres appelants de `create_in_tx` (règlements, lots, prestataires) ne tiennent aucune écriture existante avant
  l'exercice : hors du cycle. La lecture ne fait pas naître l'instantané `REPEATABLE READ` de la création (lecture
  verrouillante, comme les bornes de gel de 88-1b) — la placer avec la lecture des bornes de compte (`:700-716` de la
  création, `freeze_bounds_in_tx`), non avant l'étape 0-bis.
- **Audit** : aucun geste neuf n'écrit ; un refus n'écrit rien (rollback). **RBAC** : aucune route neuve ; les refus
  valent pour tout rôle et toute clé. **Multi-société** : chaque lecture filtre `company_id` (M7).
- **Gates** : tout patch `kesh-db` impose une nextest complète ; la base se remet à zéro avant (script `nextest.sh`).
- Fichiers touchés : `kesh-core/src/accounting/freezes.rs` ; `kesh-db/src/repositories/{journal_entries,
  project_reassignment, line_attributes, vat_recoding, vat_rates, vat_returns, grouped_settlements}.rs`,
  `kesh-db/src/errors.rs` ; `kesh-api/src/errors.rs`, `routes/{journal_entries, reconciliation, provider_accept,
  reconciliation_group}.rs` ; `kesh-api/tests/journal_frozen_inventory.rs` et les deux fichiers de test neufs ;
  `kesh-i18n/locales/*/messages.ftl` ; frontend `journal-entries.types.ts`, `edit-permission-messages.ts`,
  `vat-recoding.ts` et leurs tests, `i18n-keys.test.ts` ; `docs/api-external.md` ; manuel FR (`.tex`).

### References

- Conception § 1.3, § 4, § 6.1, § 7.2, § 7.3, § 8, § 9.2, § 11 (risques 5, 10) ; fichier d'epic, noms partagés.
- Fiches `88-1b-refus-account-frozen.md` (AC-4 à AC-10 : le patron des écrivains, des lots et de l'inventaire),
  `88-2-le-plus-strict-l-emporte.md` ; registre de l'Epic 88, C-2-11 ; fiches 82-2a (geste) et 82-3b (recodage).

## Choix autonomes et questions produit

**Choix** (sans effet sur le comportement décrit par la conception ; l'orchestrateur les reporte au registre) :

- **C-2-1** — Deux variantes, `VatReturnFrozen` (rang 2) et `VatPeriodFiled` (rang 3), aux codes de la conception,
  plutôt qu'une variante à deux sens : les deux portées n'ont ni le même fait (écriture comptée / date dans la
  période) ni le même refus HTTP. Le compté parle avant la période : il est plus précis (il nomme l'écriture). Les
  gels suivants descendent d'un rang ; seuls des tests lisent les numéros. Réversible avant la release.
- **C-2-2** — `VatPeriodFiled` porte `lignes_codees` et la table en dépend (montants permis sans ligne codée) : la
  règle « une écriture sans ligne codée reste permise » vit dans la table, et l'écran prédit juste le refus du
  recodage d'une écriture sans code (`VatAttributes` refusé). Alternative écartée : n'émettre le gel que pour un état
  codé — l'écran annoncerait alors « permis » le recodage que le geste refuse.
- **C-2-3** — Un `PUT` qui ne change que le journal, le libellé ou les comptes analytiques d'une écriture comptée est
  **permis** (table de l'Epic 88, `OtherAttributes` permis ; même régime que le gel des montants) ; le gel se lit par
  `journal_entry_id`, si bien qu'un remplacement des lignes ne le perd pas, et l'instantané, par valeur, ne change
  pas. Question Q-2-1.
- **C-2-4** — `update_gesture` distingue `VatAttributes` par `vat_columns_match`, sans changer `classify_update` :
  la comparaison des colonnes de TVA est déjà écrite dans `kesh-db` (DRY).
- **C-2-5** — `GelFacts.vat_returns_filed` change de type (`FiledVatReturn`) et `vat_returns_counting` s'ajoute,
  plutôt qu'un seul champ : les deux faits ne se lisent pas de la même façon (date / écriture). `vat_periods_reopened`
  porte `reopened_at` (Q-2-5).
- **C-2-6** — Aucun motif neuf de `modificationBlockedBy` : *Modifier* reste offert, comme sous gel des montants ;
  `editPermission` dit ce qui est figé.
- **C-2-7** — « Ligne codée » = `vat_code_id` présent (corps : `vat.is_some()`), le prédicat de
  `controle_tva_requis` ; la contre-passation, qui recopie les codes, est jugée comme toute création.
- **C-2-8** — Tous les genres de décompte déposé gèlent de même, concordance annuelle comprise, sauf la concordance
  sur les dates d'une période rouverte après elle (Q-2-5).
- **C-2-9** — Taux : refus quand le changement **déplace le taux résolu** à la date d'une ligne comptée (intervalle
  entre les deux fins ; validité entière pour l'activation, la désactivation et la création) ; libellé permis.
  Question Q-2-2.
- **C-2-10** — Le contrôle des taux vit dans les trois fonctions du dépôt (comme la garde de juridiction, C-1c-23), si
  bien que l'installation du jeu suisse en hérite.
- **C-2-11** — Concurrence (réécrit à la validation P1, aligné sur C-0-8) : lecture verrouillante des faits chez
  les écrivains, portant sur les statuts `draft`, `filed`, `reopened` (filtre `filed` en Rust), si bien qu'elle attend
  la ligne d'un décompte en cours de dépôt, de réouverture ou de rectificatif, que C-0-8 fait verrouiller au rang 3
  avant le recalcul. Alternative écartée (première rédaction) : faire verrouiller par le dépôt les exercices de la
  période — contraire à l'ordre de C-0-8 côté écrivains (exercice puis `vat_returns`) et absent de 84-1 et 84-3a.
  *(Annoté à la validation P2 : C-0-13 a tranché dans l'autre sens — société → `vat_years` → exercices → `vat_returns` →
  écritures, le dépôt verrouille les exercices **avant** ses lignes ; la lecture verrouillante des statuts reste, pour
  la réouverture, les dates hors des exercices verrouillés et la défense en profondeur, AC-5.)* Réversible avant la
  release. *(Annoté à l'harmonisation de l'epic : le « rang 3 » ci-dessus est, dans la numérotation unique des verrous
  (1 société, 2 `vat_years`, 3 exercices au dépôt, 4 `vat_returns`, 5 écritures ; C-0-8 précisé par C-0-13), le
  rang 4.)*
- **C-2-12** — La clé d'écran réservée est renommée (`…-vat-return-frozen`), jamais affichée jusqu'ici ; neuf clés
  s'ajoutent (AC-12) : trois serveur, quatre de lots (`reconciliation-failed-vat-*`), deux d'écran
  (`journal-entries-freeze-vat-period-filed`, `journal-entries-freeze-remaining-other-attributes`), dans chacune des
  quatre locales.
- **C-2-13** — `label` `None`, dates dans `details` : l'écran met les dates en forme suisse, comme le verrou de
  période.
- **C-2-14** — Lots : un constructeur `vat_freeze_failed_proposal` partagé, et une variante de `GroupRefusal` au
  dernier rang, sur le patron de 88-1b.
- **C-2-15** — Aucune spec E2E neuve : sans route de dépôt (84-3a), un décompte ne se pose pas par l'interface ; les
  tests HTTP en Rust couvrent la frontière, l'E2E vient avec 84-3b.
- **C-2-16** — L'inventaire clos des écrivains reçoit un statut de TVA par entrée, plutôt qu'un second test : un seul
  registre, un site neuf se classe pour les deux gels à la fois.
- **C-2-17** (validation P2) — Les lectures du gel (`filed_freeze_facts_in_tx`, `counted_line_in_rate_range_in_tx`) sont
  écrites par 84-2 dans le module de 84-1, **une** fonction de faits à trois listes (deux requêtes SQL au plus, AC-5) et un retour de la première ligne
  comptée, comme 84-1 AC-8 et C-1-19 le disent (ces deux textes écrivent « une requête » : la fonction est une, les requêtes deux, à aligner dans 84-1) ; la première rédaction de cette fiche les attendait de 84-1 sous
  d'autres noms (84-1 les a retirées depuis). Alternative écartée : trois lectures dans 84-1, plus une sans verrou ici
  (deux codes d'une même requête). Réversible avant la fusion de 84-1.
- **C-2-18** (validation P2) — Gels de même rang : décomptes de période d'abord, concordance en dernier ; la réaffectation
  analytique et l'exposition lisent les faits de TVA comme les autres lectrices, bien qu'elles ne jugent que
  `OtherAttributes` (permis) : une fonction, une lecture partagée de plus. Alternative écartée : un paramètre « sans
  TVA » à `entry_gel_facts_in_tx` (deux comportements d'une fonction que 88-1b et 82-2a tiennent pour unique).

**Questions produit** (tranchées comme le dirait la conception ; le développement suit la proposition) :

- **Q-2-1** — Conception § 6.1 : « le `PUT` et le `DELETE` sont refusés », mais aussi « les attributs hors TVA restent
  modifiables » (§ 7.2 : autres attributs permis). Proposé : `PUT` d'attributs hors TVA permis (C-2-3). Suivi : permis.
- **Q-2-2** — Un taux couvrant des lignes comptées « ne se modifie plus » : proposé que raccourcir sa validité
  **après** la dernière ligne comptée reste permis, faute de quoi aucun changement de taux légal ne serait saisissable.
  Suivi : permis.
- **Q-2-3** — Mode reçu (TVA-7, non livré) : les lignes de rôle différé, datées d'une période déposée, sont-elles
  exemptées de la portée (b) ? Proposé : non, aucune exemption tant que TVA-7 n'est pas conçu en détail. Suivi : non.
- **Q-2-4** — Changer les réglages d'une année (méthode, périodicité, mode, date d'autorisation, référence) qui porte
  un décompte déposé : déjà refusé (`VAT_YEAR_FILED`) dès que 84-1 branche `year_has_filed_period` (84-1 AC-11) ;
  84-2 n'y ajoute rien. Suivi : résolu par l'existant (réécrit à la validation P1 : la première rédaction le disait
  non résolu et demandait une issue).
- **Q-2-5** — Une concordance annuelle déposée ferme toute l'année aux lignes codées (« elle ne se corrige plus »,
  art. 72 LTVA), **sauf** sur les dates d'une période **rouverte après son dépôt** : la conception (§ 4, dernière ligne :
  « erreur plus ancienne → décompte rectificatif de la période, jusqu'à prescription », art. 72 al. 2 et art. 42 LTVA)
  garde cette voie ouverte après la concordance, que le gel ne doit pas murer (C-0-12 : la période se rouvre, avec
  avertissement). Une période déjà rouverte **avant** le dépôt de la concordance ne reste plus rouverte : au dépôt,
  84-5 la regèle (`Reopened → Filed`, `mark_reopened_refiled_in_tx` de 84-1 ; C-0-16), ses corrections étant déclarées
  par la concordance ; elle est alors gelée par sa propre version déposée **et** par la concordance, et une ligne codée
  ajoutée ensuite ne peut plus manquer au delta déclaré (le double compte que C-0-14 demande d'éviter). Une erreur
  trouvée ensuite la fait rouvrir de nouveau (C-0-12) ; la nouvelle réouverture réécrit `reopened_at` (arbitrage A1),
  d'où `reopened_at > filed_at` : la règle ci-dessous la laisse
  ouverte. Le cas d'une période rouverte avant le dépôt **et restée** rouverte n'est atteignable qu'en construction
  directe (faits fabriqués d'un test pur de `kesh-core`) ; la règle le garde fermé par la concordance, testé comme
  défense. Règle, écrite une fois à la conversion des faits (AC-3) : un
  décompte de genre `annual` ne produit aucun fait — ni gel de période ni gel d'écriture — pour un état dont la date
  est couverte par une version `reopened` de période dont `reopened_at` est **strictement postérieur** à
  `annual.filed_at`. Les versions de période déposées gèlent comme avant. Les deux instants viennent de l'horloge
  injectable de l'API (84-1, C-1-14) ; les tests posent des instants distincts, sauf le test pur de la borne (instants
  égaux, M12). Suivi : oui, avec cette exception (complétée aux validations P1 et P2 ; la seconde fixe la borne
  temporelle, que 84-4a AC-7 (5) suppose pour une réouverture après la concordance ; à l'harmonisation de l'epic, la
  période « restée rouverte » que supposait 84-5 AC-17 (a) a disparu au profit de la regel de C-0-16, la borne restant
  inchangée).
- **Q-2-6** — La désactivation d'un taux ne change pas le formulaire (portée `Historique`) ; elle est pourtant refusée
  quand le taux couvre une ligne comptée (« ne se supprime plus »). Proposé : refus, la voie étant de raccourcir la
  validité. Suivi : refus.

- **Q-2-7** — Juridiction d'une « ligne codée » : le formulaire déposé ne compte que les lignes de la juridiction du
  formulaire (`vat_form.rs:78`) ; une ligne d'un code étranger datée d'une période suisse déposée ne le changerait pas.
  Aujourd'hui tout code est suisse (création `jurisdiction = 'CH'` seule, `vat_codes.rs:264-274`, juridiction non
  modifiable) : 84-2 garde « ligne codée = `vat_code_id` présent » (C-2-7). Proposé : quand un code étranger pourra
  exister, la portée (b) se bornera aux codes de `JURIDICTION_DU_FORMULAIRE` (issue à ouvrir). Suivi : code présent.

**À reporter** (issues à ouvrir par l'orchestrateur) : prédictions de lecture qui n'annoncent pas `VAT_PERIOD_FILED`
(AC-11) ; portée (b) bornée à la juridiction du formulaire quand un code étranger existera (Q-2-7).

## Notes de version

- ⚠️ **Changement de contrat de l'API** : une écriture comptée dans un décompte de TVA déposé refuse le `PUT` qui
  change ses montants ou ses codes TVA, et la suppression (`409 VAT_RETURN_FROZEN`) ; une ligne codée datée d'une
  période déposée et non rouverte est refusée à la création, à la modification, au recodage et à la suppression
  (`409 VAT_PERIOD_FILED`), dans les lots en `failed[]` ; un taux qui couvre une ligne comptée ne change plus de
  validité et ne se désactive plus (`409 VAT_RATE_FROZEN`). Journal, libellé et comptes analytiques restent
  modifiables ; une écriture sans code TVA reste permise ; une contre-passation datée d'une période ouverte aussi.
- La fiche d'une écriture dit quand un décompte de TVA déposé la fige, et ce qui reste modifiable.

## Change Log

- 2026-12-07 — Fiche créée (`drafted`), mode non interactif.
- 2026-12-07 — **Validation P1** (passe complète, modèle A) : **0 CRITICAL, 1 HIGH, 3 MEDIUM, 3 LOW**, tous de la
  fiche d'origine (aucun recyclage). Remédiés : (H1) concurrence — la lecture verrouillante filtrant `filed` dans le
  SQL n'attendait pas un dépôt en cours (le brouillon verrouillé n'est pas lu), si bien qu'une ligne codée créée
  pendant le dépôt échappait à l'instantané et au gel ; la fiche faisait reposer la sérialisation sur un verrou des
  exercices par le dépôt, absent de 84-1 et 84-3a et contraire à C-0-8 → AC-5 (statuts `draft`, `filed`, `reopened`
  verrouillés, `filed` gardé en Rust), Dépendance 5 et Dev Notes alignées sur C-0-8, C-2-11 réécrit, tests de
  concurrence, M10 ; (M1) noms de 84-1 — lectures, index, colonnes (`rate_category`), retour booléen sans `details`,
  bornes incluses contre validité semi-ouverte → AC-5, AC-9, Dépendances 1, 2, 4, 6 ; (M2) réglages d'année déposée
  déjà refusés (`VAT_YEAR_FILED`, `year_has_filed_period` branché par 84-1) → inventaire et Q-2-4 réécrits, issue
  retirée ; (M3) la concordance déposée murait la correction d'une erreur ancienne par période rouverte (conception
  § 4, dernière ligne) → Q-2-5, AC-3 (`annual`, `vat_periods_reopened`), AC-5, tests, M11 ; (L1) lignes citées
  (`freezes.rs:471-472`, `journal-entries.types.ts:261-268`) ; (L2) juridiction d'une ligne codée → Q-2-7 ; (L3) nom
  du test de la table. Statut : `drafted` (findings au-dessus de LOW).

- 2026-12-07 — **Validation P2** (passe complète, modèle B) : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 3 LOW**. Recyclage : trois
  des cinq MEDIUM viennent de la remédiation P1 (M1 : lectures attendues de 84-1 sous des noms que 84-1 a retirés
  depuis ; M2 : ordre des verrous écrit avant C-0-13 ; M3 : exception de la concordance sans borne temporelle) ; deux
  viennent de la fiche d'origine (M4 ordre des gels de même rang, M5 frontend et libellés des lots). Remédiés :
  (M1) AC-5 réécrit — une lecture `filed_freeze_facts_in_tx` à trois listes (déposés couvrant, comptés par écriture,
  périodes rouvertes), écrite ici dans le module de 84-1 (84-1 AC-8, C-1-19), AC-9 `counted_line_in_rate_range_in_tx`,
  index `idx_vat_returns_company_status_period`, Dépendances 2 et 4, C-2-17 ; (M2) Dépendance 5, AC-5 (rôles du verrou
  des exercices et de la lecture des statuts, empreinte de verrous), Dev Notes (ordre C-0-13, cycle écriture/exercice,
  `retry_on_deadlock` lus), tests de concurrence, M10, C-2-11 annoté ; (M3) Q-2-5, AC-3 (`ReopenedVatPeriod`,
  `FiledVatReturn.filed_at`), AC-5, tests, M12, C-2-5 — période rouverte avant le dépôt de la concordance : fermée
  (84-5 AC-17 (a)), après : ouverte (84-4a AC-7 (5)) ; (M4) AC-3 (ordre déterministe), tests, M13, C-2-18 ; (M5)
  AC-10 (`editRefusalOutcome`, `failedProposalLabel`, dévalidations), AC-12 (quatre clés `reconciliation-failed-vat-*`),
  AC-13 (`securite.tex`, dévalidation à `api-external.md`), T0 ; (L1) lignes citées (`refus_d_element` `:1184`,
  `FreezeCauseResponse::from` `:372`, `details_d_element` `:2229`) et site de conversion `reconciliation_group.rs:518` ;
  (L2) lecture des taux appelée après la sentinelle, verrouillante (AC-9) ; (L3) réaffectation lisant les faits de TVA
  (C-2-18). Valeurs des symptômes grepées dans toute la fiche après les patches (`filed_returns_`,
  `idx_vat_returns_company_status_start`, `filed_lines_exist`, `n'exige **pas**`). Statut : `drafted` (des MEDIUM ont
  été trouvés : passe P3 requise). Rapport : `kesh-gate-logs/epic-tva/epic-84/84-2-validate-p2.md` (hors dépôt).

- **2026-12-07 — Harmonisation de l'epic (orchestrateur)** — alignement sur la table des interfaces de l'harmonisation
  et sur C-0-15 et C-0-16 (arbitrages A1, A2). (1) C-0-16 / A1 : la règle `reopened_at > filed_at` (Q-2-5) est gardée ;
  le cas « période rouverte avant le dépôt de la concordance et restée rouverte » n'existe plus par les routes (84-5
  regèle ces périodes, `mark_reopened_refiled_in_tx`) : AC-3, tests `kesh-core` et `kesh-db`, M12, Q-2-5 et la
  dépendance envers 84-5 le disent atteignable seulement par faits fabriqués (test pur, gardé en défense), et ajoutent
  les deux cas réels (période rouverte après la concordance : non gelée par elle ; période regelée, statut `filed` :
  gelée par sa version et par la concordance) ; AC-5 : la regel est attendue par la lecture verrouillante comme une
  réouverture. Les renvois à 84-5 AC-17 (a) qui supposaient la période restée rouverte sont réécrits. (2) Rangs de
  verrou de la numérotation unique (C-0-8 précisé par C-0-13) : lignes `vat_returns` au rang 4 (AC-5, C-2-11 annoté) ;
  84-1 aligné (exercices rang 3 avant versions rang 4) ; Dépendance 5 : toutes les versions de l'année pour une
  concordance. (3) Anciens noms des lectures du gel : 84-3a et 84-4a sont alignés sur `filed_freeze_facts_in_tx`
  (phrase au passé, anciens noms retirés du texte vivant). (4) Dépendances 1 (`filed_at`, `reopened_at`) et 4
  (`lock_for_update_in_tx`, `mark_reopened_refiled_in_tx`). (5) `VAT_RETURN_STALE` : un brouillon périmé se dépose
  toujours avec accusé (C-0-15). (6) AC-5 : une fonction, deux requêtes SQL au plus (par dates : listes `filed` et
  `reopened` ; par écriture : `counting`, omise sans écriture) — C-2-17 aligné ; la lecture `Conseil` lit aussi
  `reopened` par dates (l'exception de la concordance en a besoin à l'écran) ; C-2-12 recompté depuis AC-12 : neuf
  clés neuves (trois serveur, quatre de lots, deux d'écran) et une renommée, par locale.

- **2026-12-07 — Validation P3 (ciblée sur l'harmonisation)** — passe ciblée, modèle C, une lentille : la remédiation
  de l'harmonisation de l'epic (`5bad6c58a`) et, avant elle, celle de P2, relues contre le code (inchangé depuis la P2 :
  `git diff --stat ddbaccc5e HEAD -- crates frontend/src` vide ; `freezes.rs:190`, `:218`, `:472`, `:503`,
  `bank_accounts.rs:2165`, `retry_on_deadlock` `routes/journal_entries.rs:763`, `:800`, `:1251`, `:1900` relus), la table des
  interfaces partagées, C-0-8 à C-0-16, 84-1, 84-4a et 84-5. **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW**, aucun recyclage
  au-dessus de LOW. Noms, formes et propriétaires de la fiche conformes à la table (§ 2 et les lignes de 84-2 des
  autres sections : `Gel::VatReturnFrozen` / `VatPeriodFiled`, `FiledVatReturn`, `ReopenedVatPeriod`,
  `filed_freeze_facts_in_tx`, `counted_line_in_rate_range_in_tx`, codes `409` et `details`, lecture `Conseil` A8,
  règle de la concordance C-0-16 / Q-2-5). Valeurs des symptômes grepées dans toute la fiche (`VatReturnFiled`,
  `VAT_RETURN_FILED`, `filed_returns_`, `rang 3`, `restée rouverte`) : les occurrences restantes sont des états du code
  lu, des renvois historiques annotés ou le rang 3 des exercices. Remédiés (LOW, dans la fiche) : (L1) empreinte de
  verrous — « douze périodes » ignorait le brouillon rectificatif à côté de la version rouverte ; (L2) rôle (a) de la
  lecture verrouillante — la regel par une concordance ne « prend aucun exercice » : ce dépôt tient les exercices de
  l'année et toutes les versions, la lecture n'y ajoute qu'une défense ; (L3) C-2-17 attribuait à 84-1 « une fonction de
  faits à trois listes, deux requêtes » alors que 84-1 écrit « une requête » ; (L4) mutation M4 précisée (liste `filed`,
  la lecture `Conseil` lisant `reopened` par dates). À reprendre dans d'autres fiches : 84-1 AC-8 et C-1-19 (« une
  requête » → une fonction, deux requêtes SQL au plus), ligne 84-2 de ses Dépendances (« `filed` seul » : la lecture
  rend aussi la liste `reopened`, qui ne gèle pas). Statut : `ready-for-dev`. Rapport :
  `kesh-gate-logs/epic-tva/epic-84/84-2-validate-p3.md` (hors dépôt).

- **2026-12-07 — Développement, étape 0 (T0)** — lignes relues au code de la branche (qui porte 84-1, non
  encore fusionnée dans l'epic) et sort donné :
  - `freezes.rs` : `Gel::VatReturnFiled` (`:190`, rang 2 `:218`, code `:233`, étiquette `:248`), `verdict_of`
    `:356-357`, `GelFacts.vat_returns_filed: Vec<(NaiveDate, NaiveDate)>` `:472` toujours vide,
    `gels_from_facts` par la seule date `:503-510` — conformes à la fiche ; remplacés (AC-1 à AC-3).
  - `journal_entries.rs` : `refusal_of` bras `Invariant` (`:1935-1944`), `screen_freeze_facts_many`
    `vat_returns_filed: Vec::new()` (`:2190`), type `FaitsEcran` tuple (`:2086`), `update_gesture` (`:2358`),
    `vat_columns_match` (`:2375`), test `:4114` — conformes ; remplacés (AC-4 à AC-7).
  - `project_reassignment.rs:412` (« point d'accroche de TVA-4.1 ») et `:534` ; `vat_recoding.rs:536`, `:699`,
    `:1184` ; `routes/journal_entries.rs:385` ; `errors.rs` (`details_d_element` `:2229`) — conformes.
  - **Lectures du gel dans le module de 84-1** (AC-5, dernier alinéa) : le module `vat_returns.rs` de 84-1 ne
    porte **aucune** lecture du gel (« Écrites par la Story 84-2 dans ce module (C-1-19) », en-tête du module) ;
    rien à remplacer, `filed_freeze_facts_in_tx` et `counted_line_in_rate_range_in_tx` écrites ici. Index de 84-1
    présents (migration `:130`, `:171`, `:172`). `lock_for_filing_in_tx` (`vat_returns.rs:424`) tient les rangs 1
    à 5 dans l'ordre C-0-13 (exercices avant `vat_returns`) — Dépendance 5 tenue.
  - `grep -rn "AccountFrozen" crates/kesh-api/src crates/kesh-db/src` : sites de production qui en font un refus
    de lot — `reconciliation.rs` (`project_error_to_failed_proposal`, `supplier_payment_error_to_failed_proposal`,
    voie unitaire `:5042`), `provider_accept.rs` `entry_refusal`, `grouped_settlements.rs:1314` → chacun reçoit
    `vat_freeze_failed_proposal` ou les variantes `GroupRefusal::VatReturnFrozen` / `VatPeriodFiled` (deux
    variantes, choix du développement, rangs 28 et 29) ; les autres (`letterings.rs:860`, `:2636`,
    `accounts.rs:4708` constructeur, `vat_recoding.rs:1836` et `journal_entries.rs:4097` tests) sont des
    constructions ou des tests, laissés.
  - `grep -rn "CancellationDating::OriginDate"` : sept fichiers (`invoice_settlements_write`, `grouped_settlements`,
    `settlement_cancellation`, `reconciliation_cancel`, `journal_entries`, `supplier_invoices`,
    `services/factures.rs`) — tous passent par `reverse_in_tx(_owned)` → `create_in_tx_inner`, qui juge le gel.
  - Frontend, `grep -rn "ACCOUNT_FROZEN" frontend/src` : `form-helpers.ts:201` (`editRefusalOutcome`) et
    `JournalEntryForm.svelte:1257` reçoivent les deux codes ; `failed-proposal-label.ts:415` deux bras ;
    `supplier-invoice-unvalidate.ts:174` n'a **pas** de bras `never` (`default` = repli générique) → la page de
    la facture fournisseur montre le message du serveur pour les deux codes ; la page de la facture client montre
    déjà `err.message` ; `vat-recoding.ts:380-446` (`causeDeRefus`, `phraseDeGel`) ; `open-items-labels.ts:202`
    et `blocker-messages.ts` ne reçoivent pas ces codes (aucun geste de ces écrans ne les rend) — classés.
  - MCP : `grep -rn "edit_permission\|EditPermission" crates/kesh-api/src/mcp` → aucun site.
  - `retry_on_deadlock` : `routes/journal_entries.rs:763`, `:800`, `:1251`, `:1900`, `:2119` — inchangés.
  - `reprises-croisees.md` (lignes 10, 11, 22, 32, 41, 42, 48, 52, 57, 59) et `interfaces-partagees.md` (§ 2,
    A8) : noms et formes suivis tels quels ; la borne `reopened_at > filed_at` testée à la milliseconde
    (instants égaux compris).
- **2026-12-08 — Développement terminé (`review`)** — deux séries de commits (code et tests `67ca4d2bb`, docs
  `daf793911`), deux fusions de `story/84-1-schema-persistance` sans conflit (`b87a4fd66`, `a34d9aed9`), puis les
  corrections des gates (`13d1f6d37`, `3450b45e0`, `5e4c49db9`, `f7c905cea`, `f3e90a803`). Gates : nextest complète
  8492/8492 (place 1, après l'incident de la place 2), front.sh vert (8030 tests), E2E partiel 5/5, mutations M1 à
  M13 (M10 survit, expliqué au Dev Agent Record). Choix C-2-19 à C-2-23 au Dev Agent Record.

- **2026-12-08 — Revue de code P1** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW**, tous du
  périmètre, toutes prémisses vérifiées au code ; tous corrigés, aucun rejeté. Rapport :
  `kesh-gate-logs/epic-tva/epic-84/84-2-review-p1.md` (hors dépôt).
  - **M1** (lecture verrouillante par la clé primaire : verrous partagés sur les décomptes des autres sociétés ;
    survie de M10) — prémisse confirmée (`ORDER BY id").push(verrou)` lu dans `filed_freeze_facts_in_tx`).
    Corrigé dans `vat_returns.rs` : la requête par dates force `idx_vat_returns_company_status_period` et ne trie
    plus (tri en Rust) ; les deux jointures (par écriture, par catégorie de taux) passent par `STRAIGHT_JOIN`, l'index
    de la ligne forcé et la clé primaire du décompte forcée (`eq_ref`). `create_in_tx_inner` ne lit plus les faits de
    TVA sans ligne codée (`journal_entries.rs`, étape 1-tva). Plans relevés par `EXPLAIN` sur le serveur de la place
    1 : `range` sur l'index de statut, `range` puis `eq_ref PRIMARY` pour les jointures. Test neuf
    `la_lecture_ne_tient_pas_les_decomptes_d_une_autre_societe` (création, `PUT` et suppression de A sous les
    décomptes de B tenus `FOR UPDATE`) : **rouge** sous l'ancien plan (`ORDER BY id`, sans index forcé), vert
    corrigé. **M10 rejouée sous le nouveau plan : tuée** (`un_brouillon_verrouille_fait_attendre_la_creation_codee`
    rougit). Les tables posées pour les tests de montée portent les trois index (`tests/common/mod.rs`).
  - **M2** (chemin de la station et nom du serveur de base au Dev Agent Record) — prémisse confirmée ; retirés
    (« un répertoire temporaire hors de `/tmp` », « la place 1 »). Fiche grepée : plus aucun chemin de la station ni
    nom de serveur.
  - **L1** — la phrase de ce qui reste permis juge aussi `vatAttributes` refusé par un gel de TVA (écriture sans
    code d'une période déposée sous gel des montants d'un compte) ; cas Vitest neuf.
  - **L2** — `journal-entries-vat-period-filed` dit la suppression, dans les quatre locales et au repli Rust (G9).
  - **L3** — clippy rejoué au dernier commit Rust.
  - **L4** — test neuf du dépôt et de la création codée lancés ensemble : **le premier passage a rendu un
    interblocage (1213)** — le dépôt tient la sentinelle `companies` et attend l'exercice, la création tient
    l'exercice et l'insertion prend le verrou partagé de clé étrangère sur `companies`. Cycle de l'ordre de 84-1,
    hors de `vat_returns` ; la fiche attendait « aucun rejeu », c'est faux. Le test vérifie désormais que les deux
    gestes se terminent sous `retry_on_deadlock` (celui des routes) ; à reprendre par 84-3a (route de dépôt
    enveloppée du rejeu, déjà prescrit par 84-1). Capture de la page du recodage faite
    (`4-recodage-ecriture-periode-deposee.png`). Les captures sont rangées sous `epic-84/84-2/captures/` et non sous
    `epic-84/e842/captures/` comme le dit l'AC-14 : seul le dossier change. Restent non écrits, déclarés : la
    suppression par `invoices::unvalidate` côté dépôt, la course du `PUT` d'une écriture comptée contre le dépôt
    qui la verrouille, et la regel attendue par la lecture.
  - **L5** — `seed_default_swiss_rates_in_tx` écrit comme angle mort assumé des taux figés (doc-comment :
    onboarding et démo, avant tout dépôt ; `INSERT IGNORE`).
  - Gates : fmt ; clippy workspace `-D warnings` rc=0 (au commit `7db79b790`) ; **nextest complète 8494/8494, 25
    ignorés** (place 1, au commit `7db79b790`) ; E2E partiel 5/5 (journal-entry-freezes 2, line-attributes 1,
    vat-recoding 1, capture du recodage) ; **front.sh vert** au commit `7db79b790` (check, lint-i18n-ownership,
    build ; test:unit 441 fichiers, **8031 tests**). Un premier passage de front.sh avait rougi sur la garde
    `e2e-selecteurs-traduits` à cause de la spec de capture temporaire (non commitée, supprimée) : relancé sans elle.

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 84 (mode non interactif).

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-84/e842/` : `clippy4.log`, `cible3.log`, `cible4.log`,
`final2.log` (nextest complète), `final2/front-*.log`, `e2e-final/e2e.log`, mutations `m1…m13.log`, `m10b.log`.

**Incident de station (2026-12-08, ~00:47)** : manque de mémoire global du noyau — le serveur de base de la place 2
tué, gestionnaire systemd de l'utilisateur arrêté, `/tmp` en dépassement de quota. Travail suspendu jusqu'au
rétablissement ; **changement de place autorisé par l'orchestrateur : toutes les exécutions avec base ont tourné sur
la place 1**, avec un répertoire temporaire hors de `/tmp`.

### Completion Notes List

**Gates réellement exécutés** :

- `cargo fmt --all -- --check` : vert (à chaque commit de code).
- `clippy --workspace --all-targets -D warnings` (`clippy4`, après les deux fusions de 84-1, au commit `a34d9aed9`) :
  rc=0. Les commits suivants ne touchent que des tests et `kesh-i18n/src/loader.rs` (module de test) : compilés et
  passés par la nextest complète.
- **nextest complète, profil `ci`, place 1** (`final2`, au commit `f7c905cea`) : **8492 exécutés, 8492 passés, 25
  ignorés**. La première nextest complète (`final`, au commit `5e4c49db9`) avait rendu 11 rouges, tous du fait de la
  story : 9 tests de montée de schéma (`migrations_upgrade_path`, `lettering_documents_backfill`,
  `grouped_settlements::the_upgrade_keeps_…`) qui sèment par le dépôt courant sur une base d'avant la 84-1 — les
  écrivains lisent désormais `vat_returns` (corrigé : tables posées le temps du semis, `tests/common/mod.rs`,
  `tables_decomptes_tva`, patron de `colonne_miroir`) — et 2 gardes i18n (`les_prescriptions_de_reouverture_*` :
  « faites rouvrir le décompte » n'est pas une réouverture d'exercice → les deux clés exemptées, comme
  `bank-accounts-*`). Nextest ciblée `cible4` sur ces binaires : 129/129.
- Nextest ciblée `cible3` (avant ces corrections) : 811/813 — deux rouges corrigés : `RANGS` du test des refus de
  groupe (28 → 30) et une écriture identique refusée par la règle anti-doublon dans `seul_le_statut_depose_gele`
  (montant distinct).
- **front.sh** (`final2`, au commit `f3e90a803`, dernier commit de code) : check, lint-i18n-ownership, test:unit
  (**441 fichiers, 8030 tests**), build — tous rc=0. Le premier passage avait rendu 2 rouges de `vat-refusals.test.ts`
  (les trois codes neufs au tableau de la § 10) : liste close complétée.
- **E2E partiel, place 1** (`e2e-final`, port 3842) : `journal-entry-freezes.spec.ts` (2), `journal-entry-line-
  attributes.spec.ts` (1), `vat-recoding.spec.ts` (1) et la spec de captures temporaire : **5/5**.
- Vitest ciblé (5 fichiers) : 276/276 ; `sitesTotal` recompté par la garde : 4798 → **4805** (+7).

**Mutations** (chacune posée par l'outil d'édition puis retirée, arbre vérifié propre) :

| Mutation | Rouge |
|---|---|
| M1 comptage ignoré | 5 tests kesh-core (`the_counting_return_freezes_whatever_the_date`, …) |
| M2 borne de fin exclusive | `the_filed_period_is_inclusive_and_carries_the_coded_state`, `gels_from_facts_builds_every_freeze` |
| M3 jamais `VatAttributes` | `le_put_d_une_ecriture_comptee`, `le_put_dans_une_periode_deposee`, `les_precedences` |
| M4 `reopened` admis dans `filed` | `seul_le_statut_depose_gele`, `la_concordance_…`, `une_reouverture_en_cours_…` |
| M5 `lignes_codees` toujours vrai | `a_writer_creates_an_uncoded_entry_in_a_filed_period` (+2) |
| M6 table ignore `lignes_codees` | `verdict_of_the_twenty_four_cells` (+2) |
| M7 filtre `company_id` retiré | `seul_le_statut_depose_gele` |
| M8 seule la nouvelle fin | `les_taux_figes`, `les_taux_figes_par_http` (+ test pur `la_plage_va_…`) |
| M9 6-bis-tva après 6-ter | `les_precedences` |
| M10 `filed` filtré dans le SQL verrouillant | **survit** au test du brouillon verrouillé (voir écart) ; ne rougit que `la_concordance_…` quand la liste perd aussi `reopened` |
| M11 exception de la concordance retirée | `the_annual_return_spares_a_period_reopened_after_it` |
| M12 `>=` | `the_annual_return_freezes_a_period_reopened_before_or_at_its_filing` |
| M13 ordre inversé | `same_rank_order_puts_period_returns_first_and_the_annual_return_last` |

**Tests neufs** (de la base de la branche à `HEAD`) : kesh-core `freezes` 26 tests (dont 10 neufs, 1 renommé) ;
`kesh-db/tests/vat_return_freezes.rs` 14 ; `kesh-db` `vat_rates::taux_figes` 2 ; `kesh-api/tests/
vat_return_freezes_e2e.rs` 2 ; `reconciliation.rs` 1 ; lignes ajoutées aux tests des rangs de groupe, de `refusal_of`,
de l'inventaire et de G9 ; Vitest : `edit-permission-messages` (+5 cas), `form-helpers` (+2), `failed-proposal-label`
(+3), `vat-recoding` (+1).

**Écarts à la fiche** :

- T1 « tests d'abord » : les tests de `kesh-core` ont été écrits avec le code ; leur pouvoir de rougir est établi par
  les mutations M1, M2, M5, M6, M11 à M13. Les tests de dépôt et d'API ont tourné pour la première fois après le
  code (la station a été indisponible) ; leur pouvoir de rougir est établi par M3, M4, M7 à M9.
- **M10 survit au test du brouillon verrouillé** : sur une table de test minuscule, la lecture verrouillante parcourt
  la clé primaire (`ORDER BY id`) et pose son verrou partagé sur la ligne du brouillon même quand le statut est
  filtré dans le SQL ; l'écrivain attend donc dans les deux cas. Le test a été renforcé (l'écrivain doit attendre
  jusqu'au `ROLLBACK`), mais il ne distingue pas M10. La forme « statuts susceptibles de changer, `filed` gardé en
  Rust » reste celle du code ; le risque ne vaut que pour un plan d'exécution par l'index de statut (table chargée).
- Non testés : `invoices::unvalidate` côté dépôt (la garde vit dans `delete_in_tx`, que la route teste) ; les
  concurrences « `PUT` d'une écriture comptée contre le dépôt qui la verrouille » (rejeu) et la regel attendue par la
  lecture ; le lot de recodage et l'acceptation de rapprochement par HTTP (couverts par les tests unitaires des
  constructeurs `vat_freeze_failed_proposal`, `GroupRefusal` et par `refus_d_element`).
- Capture de la page du recodage avec une écriture refusée : non faite (année de TVA à monter sur la base E2E) ; les
  trois autres captures sont faites.
- `Lecture` passe de `pub(crate)` à `pub` (réexportée par `vat_returns` pour les lectures publiques du gel).

**Choix** (à reporter au registre) :

- C-2-19 — `reconciliation-failed-vat-return-frozen` porte les dates (`{ $start }`, `{ $end }`) ; la variante
  `-generic` non (patron des clés `account-frozen`).
- C-2-20 — Sous un décompte déposé, la phrase de ce qui reste permis ne dit jamais le code TVA corrigeable : « ni les
  montants ni les codes TVA » si l'écriture est modifiable ou le bouton des attributs offert, « lecture seule » sinon.
- C-2-21 — L'exposition de la réaffectation (`period_exposure_in_tx`) ne retient que les gels qui ne permettent pas
  `OtherAttributes` : un décompte déposé ne l'expose pas.
- C-2-22 — `GroupRefusal` reçoit **deux** variantes (`VatReturnFrozen`, `VatPeriodFiled`, rangs 28 et 29), miroir des
  deux `DbError`.
- C-2-23 — Les tests de montée de schéma posent `vat_returns` et `vat_return_lines` réduites aux colonnes lues le
  temps d'un semis (patron des colonnes de `colonne_miroir`).

**Captures** (thème clair, base E2E jetable, décompte posé par SQL puis retiré) :
`kesh-gate-logs/epic-tva/epic-84/84-2/captures/` — `1-fiche-ecriture-comptee.png` (cause, phrase de ce qui reste
permis, « Aussi : » la période), `2-fiche-ecriture-sans-code-periode-deposee.png`,
`3-dialogue-attributs-ecriture-comptee.png` (cellules de TVA fermées avec leur cause, libellé ouvert).

### File List

- `crates/kesh-core/src/accounting/freezes.rs`
- `crates/kesh-db/src/errors.rs`
- `crates/kesh-db/src/repositories/{journal_entries,project_reassignment,line_attributes,vat_recoding,vat_rates,vat_returns,grouped_settlements,accounts}.rs`
- `crates/kesh-db/tests/{vat_return_freezes.rs (neuf), edit_permission_writers.rs, common/mod.rs}`
- `crates/kesh-api/src/errors.rs`, `crates/kesh-api/src/routes/{journal_entries,reconciliation,provider_accept,reconciliation_group}.rs`
- `crates/kesh-api/tests/{vat_return_freezes_e2e.rs (neuf), journal_frozen_inventory.rs, textes_coherents.rs}`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, `crates/kesh-i18n/src/loader.rs`
- `frontend/src/lib/features/journal-entries/{journal-entries.types.ts,edit-permission-messages.ts,edit-permission-messages.test.ts,form-helpers.ts,form-helpers.test.ts,JournalEntryForm.svelte,vat-refusals.test.ts}`
- `frontend/src/lib/features/reconciliation/{failed-proposal-label.ts,failed-proposal-label.test.ts}`
- `frontend/src/lib/features/vat-recoding/{vat-recoding.ts,vat-recoding.test.ts}`
- `frontend/src/lib/shared/i18n-keys.test.ts`, `frontend/src/routes/(app)/supplier-invoices/[id]/+page.svelte`
- `docs/api-external.md`, `docs/manual/fr/chapitres/administration/securite.tex`,
  `docs/manual/fr/chapitres/utilisateur/{ecritures-comptables,facturation,factures-fournisseurs-et-paiements}.tex`
- `_bmad-output/implementation-artifacts/84-2-gel-decomptes-deposes.md`
