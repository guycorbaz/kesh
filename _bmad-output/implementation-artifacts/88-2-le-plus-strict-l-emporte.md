# Story 88-2 : Le plus strict l'emporte — une seule fonction de décision des gels, et la cause à l'écran

Status: done

<!-- Fiche écrite le 2026-12-03 par l'orchestrateur de l'epic (bmad-create-story, mode non interactif).
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : TVA-8 — Gels de compte et emboîtement des gels (numéro provisoire ; fichier
`_bmad-output/planning-artifacts/epic-88-gels.md`). **Branche** : `story/88-2-le-plus-strict-l-emporte`, partie
de `epic/tva-8-gels` **après la fusion de 88-1b**. **Issue** : aucune. **Migration** : non. **Dépend de** : 88-1b
(module `kesh_core::accounting::freezes`, `DbError::AccountFrozen`, gardes aux rangs de l'AC-5 bis). Le gel
« décompte déposé » (TVA-4.1) n'existe pas encore : il a sa place dans la fonction (AC-1), inerte.

**Splitting préventif** : `kesh-core` (fonction), `kesh-db` (faits et appels, `modification_blocker`), `kesh-api`
(projection de la fiche d'écriture), `kesh-i18n`, `frontend` (fiche d'écriture) — cinq modules, le seuil : la story
n'est pas découpée. Le module `kesh-api` comprend la route, le service de lecture partagé avec le serveur MCP et la
garde lexicale qui le surveille ; la fiche reste à la limite de la règle : si l'ampleur du code l'impose au développement,
le frontend et le manuel (AC-7, AC-8, AC-10) se détachent en une story sœur, sans changer l'API. ⚠️ À la granularité
des modules métier de premier niveau (§ *Règle de splitting préventif* de `CLAUDE.md`), la story en touche davantage :
`kesh-core/accounting/freezes` ; dépôts `journal_entries`, `letterings`, `project_reassignment` ; `kesh-api`
`routes/journal_entries`, `services/ecritures`, `mcp/outils/ecritures` ; frontend `journal-entries` ; catalogues i18n.
**Dérogation écrite**, section ci-dessous.

### Dérogation règle de splitting *(ajoutée à la validation P4)*

*Justification* : la story remplace une logique de décision par **une** table (AC-1) que tous ses lecteurs — les trois
écrivains, la réaffectation, le lettrage manuel, l'écran — doivent appeler ensemble ; une moitié appliquée laisserait
deux tables en service, exactement ce que la story supprime, et l'écart assumé entre `writer_refusal` et
`edit_permission` (AC-1 bis) ne se teste qu'avec les deux. Même raisonnement que la dérogation de 88-1b, sur les
mêmes fichiers ; branche d'epic sans fusion intermédiaire vers `main` (registre, C-kickoff-3). *Risque accepté* : une
revue de code longue. *Atténuation* : deux séries de commits relues chacune par son lot de tests — (série 1) fonction,
faits, écrivains, réaffectation, lettrage (AC-1 à AC-5) ; (série 2) `modification_state`, projection, service de
lecture, fiche d'écriture, manuel (AC-6 à AC-10) ; la série 2 devient une story propre (88-2b) si la revue de code de
la série 1 rend un finding de sévérité stagnante ou croissante, décision de l'orchestrateur.

## Story

En tant que **comptable**,
je veux que **Kesh décide d'une seule façon si un geste sur une écriture est permis, permis avec accusé ou refusé,
quel que soit le gel en cause, et me dise lequel**,
afin de **comprendre pourquoi une écriture est en lecture seule et ce qu'il me reste permis d'y faire**, et que deux
gels qui se superposent ne se contredisent jamais.

## Contexte

**La conception** (§ 7.2, hors dépôt) :

| Gel | Portée | Montants | Attributs TVA | Autres attributs | Levée |
|---|---|---|---|---|---|
| Verrou de période (société) | écritures datées ≤ borne | refusés | avec accusé de l'Administrateur | avec accusé | Administrateur, motif |
| Exercice clos | l'exercice | refusés | refusés | avec accusé (comme 36-16a) | réouverture |
| Gel complet de compte | lignes du compte ≤ borne, donc leur écriture | refusés | refusés | refusés | Administrateur, motif |
| Gel des montants | lignes du compte ≤ borne, donc leur écriture | refusés | permis | permis | Administrateur, motif |
| Décompte déposé | écritures comptées, quelle que soit leur date, et lignes codées de la période | refusés | refusés | permis | réouverture du décompte |

« Une seule fonction de décision (`edit_permission(entry)`) combine ces cinq gels et rend, pour chaque geste, le refus
le plus strict **avec sa cause**. L'écran dit pourquoi une écriture est en lecture seule. »

**Ce qui existe** : les gels d'exercice (`FiscalYearClosed`, `LaterFiscalYearClosed` — un exercice postérieur clos,
le bilan étant cumulatif, Story 15-12b) et le verrou de période (`PeriodLocked`) sont jugés à plusieurs rangs de trois
écrivains (`create_in_tx_inner`, `update_in_tx`, `delete_in_tx`), et `modification_blocker` les reprend pour l'écran
(`modificationBlockedBy` / `modificationBlockedLabel`, `crates/kesh-api/src/routes/journal_entries.rs`). Le gel de
compte arrive par 88-1b, au rang du verrou de période. La réaffectation analytique (`project_reassignment`, 36-16a)
juge l'« exposition » aux périodes closes (accusé de l'Administrateur) ; le lettrage manuel a sa propre règle de
période (au moins une ligne ouverte), qui n'est **pas** un gel de l'écriture et ne change pas ici.

## Acceptance Criteria

### La fonction

**AC-1 — `edit_permission`** (`kesh_core::accounting::freezes`, sans I/O), la **seule** table de décision des gels :

- `Gel` (cause), avec ses champs : `FiscalYearClosed { fiscal_year_name: Option<String> }` (`Some` à l'écran seul,
  `None` chez les écrivains, qui n'en ont pas l'usage — `DbError::FiscalYearClosed` n'a pas de champ — et ne lisent pas
  le nom : AC-3), `LaterFiscalYearClosed {
  fiscal_year_id, fiscal_year_name }` (l'identifiant, parce que `DbError::LaterFiscalYearClosed` le porte
  — `journal_entries.rs`, `update_in_tx` étape 2-bis : `fiscal_year_id: later.id` — et que la conversion de l'AC-3 ne
  peut pas l'inventer ; `DbError::FiscalYearClosed`, sans champ, n'en demande pas), `VatReturnFiled { period_start, period_end }` (**inerte** jusqu'à TVA-4.1 : jamais construit en
  production, tests seulement ; doc-comment qui le dit), `AccountFrozenFull { account_id, account_number, through }`,
  `PeriodLocked { through }`, `AccountFrozenAmounts { account_id, account_number, through }`. Un `Gel` ne porte **pas** la
  date tentée (`attempted`) : elle appartient au geste, que l'écrivain connaît (AC-3) ;
- `Gesture` : `Amounts` (créer, supprimer, changer date, compte ou montant), `VatAttributes`, `OtherAttributes`.
  ⚠️ **Ce type remplace `EntryGesture` de 88-1b** (`Create`, `ChangeAmounts` et `Delete` deviennent `Amounts` ;
  `ChangeAttributes` devient `OtherAttributes` ; `is_no_op_change`, que 88-1b écrit sur « `classify_update` rend
  `ChangeAttributes` », lit désormais `OtherAttributes`) : `classify_update` rend un `Gesture` (`Amounts` ou `OtherAttributes` — *report de la validation P4 de 88-1b,
orchestrateur : le journal est un attribut, C-1b-8* ;
  `VatAttributes` s'y ajoutera à l'intégration de TVA-1.4, quand la ligne porte des attributs de TVA), et la fonction
  `refuses(FreezeLevel, EntryGesture)` de 88-1b est **supprimée** au profit de `verdict_of` — une seule table, ses
  tests unitaires repris dans ceux de l'AC-9. `level_at` et `FrozenBy` de 88-1b restent ; `entry_freeze`, qui ne rend
  que le gel **le plus strict** (`Option<FrozenBy>`), est **étendue** pour rendre **au plus un `FrozenBy` par niveau**
  (le compte gelé complètement de plus petit numéro, puis le compte gelé en montants de plus petit numéro, même ordre
  déterministe que 88-1b) : ce sont eux qui produisent les `Gel` de compte (`AccountFrozenFull`,
  `AccountFrozenAmounts`) — sans quoi une écriture sous gel complet d'un compte et gel des montants d'un autre ne
  montrerait que le premier, et la ligne « Aussi : … » de l'AC-7 manquerait le second ;
- `Verdict` : `Allowed`, `NeedsAcknowledgement(Gel)`, `Refused(Gel)` ;
- `fn verdict_of(&Gel, Gesture) -> Verdict` : **la table de la conception, ligne à ligne**, testée exhaustivement (six
  gels × trois gestes, dix-huit cases). Les deux gels d'exercice partagent **une seule ligne** — la conception n'en écrit
  qu'une (« Exercice clos »), et la réaffectation analytique (`period_exposure_in_tx`) traite l'exercice clos et
  l'exercice postérieur clos de même — :

  | Gel | `Amounts` | `VatAttributes` | `OtherAttributes` |
  |---|---|---|---|
  | `FiscalYearClosed`, `LaterFiscalYearClosed` | refusé | refusé | accusé |
  | `VatReturnFiled` (inerte) | refusé | refusé | permis |
  | `AccountFrozenFull` | refusé | refusé | refusé |
  | `PeriodLocked` | refusé | accusé | accusé |
  | `AccountFrozenAmounts` | refusé | permis | permis |

- `fn edit_permission(gels: &[Gel]) -> EditPermission` : pour chaque geste, le verdict le plus strict (`Refused` >
  `NeedsAcknowledgement` > `Allowed`) et, à verdict égal, la cause de **rang** le plus strict ; plus la liste de tous les
  gels actifs, du plus strict au moins strict, dans le champ `freezes` d'`EditPermission` (champ du contrat de l'API,
  AC-6 : nom anglais, comme le reste du contrat). « Actifs » = ceux que construit `gels_from_facts` sur les faits lus
  (AC-2) : comme aujourd'hui dans `modification_blocker`, l'exercice postérieur clos ne se cherche que si l'exercice de
  l'écriture est ouvert, si bien que la liste ne porte pas les deux gels d'exercice à la fois — aucune lecture de plus.
- **Rang** (du plus strict au moins strict), écrit en tête du module avec son motif : `FiscalYearClosed`,
  `LaterFiscalYearClosed` (levée par réouverture d'un exercice), `VatReturnFiled` (réouverture du décompte),
  `AccountFrozenFull` (refuse tout, Administrateur et motif), `PeriodLocked` (attributs avec accusé, Administrateur et
  motif), `AccountFrozenAmounts` (attributs permis). Ce rang est celui des refus des écrivains (AC-3) : il garde la
  précédence existante (exercice clos, exercice postérieur clos, …, verrou de période) et place les gels de compte
  comme 88-1b (AC-5 bis). *(La conception range le refus du décompte déposé dans `modification_guard`, donc avant le
  rang de réévaluation ; TVA-4.1 décidera du rang d'écriture de ce refus, le rang ci-dessus ne fixant ici que
  l'ordre des causes à verdict égal — note d'intégration.)*

**AC-1 bis — Ce que veut dire `NeedsAcknowledgement` pour un écrivain.** Un accusé n'existe que dans les gestes qui
l'offrent (la réaffectation analytique, AC-4). Les écrivains du journal — `create_in_tx_inner`, `update_in_tx`,
`delete_in_tx` — n'ont **aucun canal d'accusé** : pour eux, **tout verdict autre que `Allowed` est un refus**.
Conséquence voulue et testée : un `PUT` d'attributs seuls sur une écriture d'un exercice clos ou d'une période
verrouillée reste refusé (`FISCAL_YEAR_CLOSED`, `PERIOD_LOCKED`), comme aujourd'hui ; seuls les gels de compte, dont le
verdict d'attributs est `Allowed` (montants) ou `Refused` (complet), changent ce qu'un `PUT` d'attributs peut faire.

**La cause d'un refus d'écrivain se choisit au rang, non au verdict.** Pour un écrivain, `Refused` et
`NeedsAcknowledgement` valent tous deux refus ; la cause rendue est donc celle du **premier gel dans l'ordre du rang**
(AC-1) dont le verdict pour le geste n'est pas `Allowed` — fonction pure `writer_refusal(gels: &[Gel], Gesture) -> Option<usize>`
du module `freezes`, construite sur `verdict_of` (aucune seconde table), qui rend l'**indice**, dans la tranche reçue,
du gel retenu : le minimum de (rang, indice). ⚠️ **Un seul appel par position, sur la tranche des deux états.** Au `PUT`,
l'écrivain concatène les gels de l'état « avant » puis ceux de l'état « après » (AC-2) et tient, parallèlement, la date
tentée de chaque gel ; l'indice rendu donne la cause **et** son `attempted`. Deux appels, un par état, ne
conviendraient pas : ils jugeraient le verrou de période de l'état « avant » avant le gel complet de l'état « après »,
alors que le rang (88-1b, AC-5 bis : le gel complet avant le verrou) veut l'inverse. À rang égal, l'indice départage :
l'état « avant » se juge avant l'état « après ». *Exemple testé (AC-9)* : un `PUT` dont l'ancienne date est sous le
verrou de période et dont l'état « après » est sous gel complet rend `ACCOUNT_FROZEN` (niveau `full`,
`attempted` = nouvelle date). C'est l'ordre des refus existants (exercice
clos avant tout le reste). ⚠️ Elle **diffère** de la cause que rend `edit_permission` pour l'écran quand les verdicts
diffèrent : sous exercice clos **et** gel complet, un `PUT` d'attributs seuls est refusé `FISCAL_YEAR_CLOSED` (rang),
alors que `editPermission.otherAttributes` dit `refused` par `ACCOUNT_FROZEN_FULL` (verdict le plus strict) — les deux
sont des refus, l'écran les cite tous deux (`freezes`), et le motif d'écran `modificationBlockedBy` dit, lui,
`FISCAL_YEAR_CLOSED`, au rang de l'écrivain. Pour le geste `Amounts`, tous les gels refusent : les deux causes
coïncident toujours. Écart testé (AC-9).

**AC-2 — Faits.** *(Report de la validation P2 de 88-1b, orchestrateur : la lecture des bornes de 88-1b prend
déjà un mode de lecture, verrouillante ou non — l'écran la réutilise en mode non verrouillant, sans seconde fonction ;
`manual_dissolution_step` reçoit `any_frozen: Option<bool>` de 88-1b.)* *(Report de la validation P1 de 88-1b, orchestrateur : la construction des faits réutilise la
lecture des bornes scopée par société de 88-1b, AC-3 — aucune seconde lecture.)* Deux fonctions, et seulement deux :

- une fonction **pure** `gels_from_facts(&GelFacts, état: EtatEcriture) -> Vec<Gel>` (DRY : le **seul** endroit où des
  faits deviennent des `Gel`), où `EtatEcriture { date, account_ids }` est **un** état de l'écriture — une date **et
  les comptes de ses lignes à cette date** ; `GelFacts` porte l'exercice (statut, et nom facultatif : écran seul,
  AC-3) et l'exercice postérieur clos
  s'il y en a un (**facultatifs** : le lettrage manuel, AC-4, n'en fournit pas), la borne du verrou de période, les
  bornes des comptes concernés (88-1b, AC-3), et la liste de décomptes déposés (toujours vide jusqu'à TVA-4.1). Les
  gels de compte se calculent **compte par compte à la date de leur état** (`level_at`, `entry_freeze`), jamais sur le
  produit des dates et des comptes de deux états ;
- une fonction de **dépôt**, **pour l'écran seul**, qui lit ces faits pour une écriture **existante** (exercice et son
  nom, exercice postérieur clos, `companies.books_locked_through`, bornes des comptes de ses lignes, **scopés par
  `company_id`**), **sans verrou** (`Lecture::Conseil`, dans la transaction de lecture, comme `modification_blocker`) ;
  son seul appelant de production est `modification_state` (AC-6). ⛔ **Les écrivains ne l'appellent pas** : ils lisent
  leurs faits à leurs rangs actuels (paragraphe suivant, AC-3) — verrou de l'exercice à l'étape 1 / 1-ter / 2, borne
  des livres en lecture ordinaire, bornes des comptes par `accounts::freeze_bounds_in_tx` en `Lecture::Verrouillante`
  (`LOCK IN SHARE MODE`, 88-1b AC-3) après `before_lines` —, ce qu'une lecture groupée ne pourrait pas respecter sans
  déplacer des verrous ou des refus. *(Validation P4 : la version précédente donnait aussi à cette fonction un mode
  `Verrouillante` « pour les écrivains », contredit par le paragraphe suivant.)* ⚠️ Deux conséquences : (a) la fonction
  de lecture des bornes de 88-1b (`accounts::freeze_bounds_in_tx`, AC-3 de sa fiche) **reçoit déjà le mode de lecture
  en paramètre** depuis la validation P2 de 88-1b (report de l'orchestrateur après la P3 de 88-1b) : l'écran
  l'appelle en `Conseil`, les écrivains en `Verrouillante` — sans quoi l'écran poserait un verrou partagé dans la
  transaction de lecture, ou une seconde lecture des bornes naîtrait ; (b) l'énumération `Lecture`, aujourd'hui
  **privée** au module `journal_entries`, est rendue `pub(crate)` par 88-1b (AC-3 de sa fiche) ; 88-2 la
  réutilise.

Les écrivains jugent aussi des états qui **n'existent pas encore** : la création (date et comptes proposés) et l'état
**après** d'un `PUT` (nouvelle date, nouveaux comptes). Ils lisent alors les faits **là où ils les lisent aujourd'hui**
(AC-3) et appellent `gels_from_facts` **une fois par état** : un état à la création (date et comptes proposés) et à la
suppression (date et comptes de l'écriture), **deux** au `PUT` — avant (ancienne date, comptes de `before_lines`) et
après (nouvelle date, comptes du corps) ; aucune seconde construction de `Gel` n'existe. Chaque gel reste attaché à
**son** état, dont l'écrivain tire la date tentée (`attempted`) : les gels des deux états du `PUT` se concatènent en une
seule tranche, « avant » puis « après », jugée par **un** appel de `writer_refusal` (AC-1 bis) — à rang égal, l'état
« avant » se juge avant l'état « après » (88-1b, AC-5 ; aujourd'hui `update_in_tx` étape 7 : `for attempted in
[old_date, updated.entry_date]`).
*Exemple qui doit passer (AC-9)* : un `PUT` qui déplace une écriture d'un compte non gelé, daté avant la borne, vers un
compte gelé jusqu'à cette borne, daté après elle — aucun des deux états n'est gelé ; le produit des dates et des comptes
le refuserait à tort.

### Les écrivains

**AC-3 — Une décision, aux rangs existants.** Dans `create_in_tx_inner`, `update_in_tx` et `delete_in_tx`, **chaque**
refus de gel — exercice clos, exercice postérieur clos, gel complet, verrou de période, gel des montants — se décide par
**un appel à `writer_refusal`** (AC-1 bis, construite sur `verdict_of`), sur le geste `Amounts` (création, suppression,
modification qui change date, compte ou montant) ou sur celui que rend `classify_update` (`OtherAttributes`, pour un
`PUT` d'attributs seuls) ; l'écrivain convertit la cause rendue en `DbError` (`FiscalYearClosed`,
`LaterFiscalYearClosed`, `AccountFrozen`, `PeriodLocked`), en y ajoutant la date tentée de l'état qui porte ce gel
(AC-2, AC-1 bis : l'indice rendu désigne le gel et son état ; `Gel::LaterFiscalYearClosed` porte l'identifiant de
l'exercice que `DbError::LaterFiscalYearClosed` demande, AC-1). La logique propre au gel de compte que 88-1b a écrite dans les dépôts est **remplacée** par cet appel, sans
doublon. Les rangs des refus ne changent pas, et il y a **deux positions d'appel** dans chaque écrivain :

1. **le rang précoce des exercices** (création : étapes 1 et 1-a ; `PUT` : étapes 2 et 2-bis ; suppression : étapes 3 et
   2-bis, `journal_entries.rs`) — appel sur les **seuls gels d'exercice** : `gels_from_facts` reçoit un `GelFacts`
   qui ne porte **que** l'exercice et l'exercice postérieur clos (⛔ ni la borne des livres, pourtant déjà lue à
   l'étape 0-bis de la création et 1-quater du `PUT`, ni bornes de compte, ni décompte : sans quoi `PERIOD_LOCKED`
   parlerait à ce rang), avant `modification_guard` et les autres refus intermédiaires (`DATE_OUTSIDE_FISCAL_YEAR`,
   pièce, réévaluation, version). ⚠️ Au `PUT`, le geste **n'est pas encore connu** à ce rang : `classify_update` a besoin de
   `before_lines`, lu à l'étape 6-bis, **à ne pas avancer** (son rang est documenté, sous le verrou de l'écriture). Le
   `PUT` juge donc ici le geste `OtherAttributes`, le moins exigeant : un gel d'exercice n'y est jamais `Allowed`
   (verdict « accusé », refus pour l'écrivain), la cause est celle qu'aurait rendue le vrai geste ; le vrai geste est
   jugé à la seconde position. À la création, le gel d'exercice postérieur ne se lit aujourd'hui que si l'exercice de
   l'écriture est ouvert (`find_later_closed`, dans le bras du `match`) : cette lecture conditionnelle reste, l'appel
   précoce se faisant sur les gels lus à ce point (exercice clos seul, puis exercice postérieur clos) ;
2. **la position du verrou de période** (création : étape 1-bis ; `PUT` : étape 7 ; suppression : étape 3-quater) —
   **un** appel sur **tous** les gels (verrou de période, gel complet, gel des montants), avant la marque de lettrage (étapes 7-bis et 3-quinquies, qui restent le dernier refus, C126). *(Validation P5)* Les gels d'exercice n'y figurent pas : s'il y en avait un,
   la position précoce aurait déjà refusé, aucun gel d'exercice n'étant `Allowed` pour aucun geste ; les faits
   d'exercice ne sont donc pas conservés d'une position à l'autre.

Le nom de l'exercice que porte `Gel::FiscalYearClosed` (`Option<String>`, AC-1) **ne se lit qu'à l'écran** : colonne
`fy.name` ajoutée à la jointure de lecture de `modification_state` (AC-6 ; aujourd'hui `SELECT fy.status,
fy.start_date, je.entry_date FROM journal_entries je JOIN fiscal_years fy …` de `modification_blocker`, qu'aucun test
ne reconnaît par fragment), non par une lecture de plus. Les **écrivains ne le lisent pas** et construisent
`FiscalYearClosed { fiscal_year_name: None }` : leurs requêtes d'exercice ne changent pas. ⛔ Elles sont reconnues **à
leur texte** par des tests de concurrence — la requête de l'étape 1-ter du `PUT` par le fragment **entier** `"SELECT
status, start_date, end_date, multi_currency FROM fiscal_years"` (`journal_entry_reversal_e2e.rs` et
`journal_entries_modification.rs`), celle de la création par `"multi_currency FROM fiscal_years"`
(`rejeu_interblocage_e2e.rs`), d'autres par `["FROM fiscal_years", "FOR UPDATE"]` (`reconciliation_e2e.rs`,
`project_reassignment_e2e.rs`) et la jointure de l'étape 2 de la suppression par `["je.fiscal_year_id", "FOR UPDATE"]`
(`journal_entries_modification.rs`) : une colonne ajoutée à la requête du `PUT`, quelle que soit sa place, ferait
expirer l'attente de ces tests ; c'est pourquoi les écrivains ne lisent pas le nom. La requête de l'étape 1 du `PUT`
(`je.version`, `FOR UPDATE`) n'est pas touchée non plus. *(Validation P4 : la version précédente ajoutait la colonne
aux requêtes des écrivains en affirmant ces fragments intacts, ce qui est faux pour les deux premiers.)*

Un test unitaire prouve que l'appel précoce rend la **même cause** que l'appel complet quand un gel d'exercice est
présent, **pour les trois gestes** **et** que l'appel précoce sur `OtherAttributes` rend la cause de l'appel complet
sur chacun des trois gestes (le cas du `PUT`, dont le vrai geste n'est connu qu'à la seconde position) — il tient au
rang : les gels d'exercice sont premiers et jamais `Allowed`.

**La conversion en `DbError`** est **une** fonction du dépôt (p. ex. `refusal_of(&Gel, attempted) -> DbError`) : les
gels de compte passent par le constructeur unique de `DbError::AccountFrozen` de 88-1b (AC-2 de sa fiche,
`freeze_refusal`), qu'elle appelle — aucune seconde construction ; `VatReturnFiled`, inerte, rend `DbError::Invariant`
avec un message qui le dit et un `tracing::error!` (⛔ pas d'`unreachable!()`, § *Pattern batch* de `CLAUDE.md`). Les tests de précédence
existants (et ceux de 88-1b) restent verts sans modification de leurs assertions ; l'inventaire clos de 88-1b
(`journal_frozen_inventory.rs`, AC-10) renvoie désormais, pour ses entrées `Gardee(…)`, à `edit_permission` et à la
fonction de conversion, et son registre est mis à jour dans le même commit.

**AC-4 — Les gestes d'attributs existants.** *(Report de la validation P1 de 88-1b, orchestrateur : la
réaffectation juge le gel complet **avant** `refuse_if_exposed`, rang fixé par 88-1b ; la dissolution manuelle passe
par l'étape ajoutée à `manual_dissolution_step` par 88-1b, que l'appel à la fonction remplace sans changer son
rang.)*

- **Réaffectation analytique** (`project_reassignment`) : pour chaque écriture qui changerait (`entries_that_change`),
  `edit_permission` sur `OtherAttributes`. `Refused` → le refus de sa cause (`AccountFrozen`, seul gel qui refuse les
  « autres attributs ») ; il se juge **au rang de 88-1b (AC-8) : après le calcul de l'exposition (`period_exposure_in_tx`),
  *avant* son refus (`refuse_if_exposed`) et avant tout `UPDATE`** — un refus que l'accusé ne lève pas parle avant celui
  qu'il lève : sous gel complet **et** exposition non accusée, la réponse est `409 ACCOUNT_FROZEN`, non le
  `403`/`409` de l'exposition (test, AC-9).
  `NeedsAcknowledgement` → le régime d'accusé actuel, **inchangé** : l'exposition (nombre d'écritures, noms des exercices,
  borne), qui alimente le dialogue d'accusé, reste calculée par `period_exposure_in_tx` et appliquée par
  `refuse_if_exposed` ; `edit_permission` n'y décide **que** du refus par gel de compte, de sorte qu'il n'existe pas deux
  sources de l'accusé. Comme le lettrage, la réaffectation ne construit que les `Gel` de **compte** (`gels_from_facts`, `GelFacts` sans
  exercice, sans borne de période, sans décompte), sur les bornes des comptes de 88-1b : `period_exposure_in_tx` ne rend
  aujourd'hui qu'un agrégat (`ClosedPeriodExposure` : nombre, noms, borne) et garde pour elle les statuts par exercice —
  la faire rendre des faits par écriture, pour y construire des `Gel` d'exercice dont la décision n'aurait que faire,
  serait une refonte de plus ; la fonction reste inchangée, aucune lecture de plus, l'ordre des verrous du module ne
  change pas. Un test prouve la **concordance** des deux sources : sur des fixtures (exercice clos, exercice postérieur
  clos, période verrouillée, écriture libre), pour toute écriture **sans gel de compte**, la fonction `edit_permission`,
  alimentée par des faits que **le test** lit, rend `OtherAttributes` = `NeedsAcknowledgement` si et seulement si
  `period_exposure_in_tx` la compte (sous gel complet, le verdict est `Refused`, et le refus de compte l'emporte).
  Le refus propre au gel de compte écrit par 88-1b est remplacé par cet appel.
- **Lettrage manuel** (`letterings::create_group_inner`, `dissolve_group_inner`, 88-1b AC-7) : le lettrage manuel
  **n'obtient de `edit_permission` que son refus par gel complet**. Il construit les `Gel` de **compte seulement**
  (`GelFacts` sans exercice, sans borne de période, sans décompte : champs facultatifs, AC-2), juge le geste
  **`OtherAttributes`** (le lettrage est un attribut, conception § 7.1 ; ⛔ jamais `Amounts`, sous lequel le gel des
  montants rendrait `Refused` et fermerait un lettrage que 88-1b, AC-7, permet) et
  ne lit **que** `Refused` : il ne consulte ni exercice, ni verrou de période, ni décompte, dont les verdicts d'attributs
  (`NeedsAcknowledgement`) fermeraient à tort un lettrage que sa règle de période (`any_line_in_open_period`,
  `LetteringAllLinesInClosedPeriods`) permet aujourd'hui sur une écriture d'exercice clos ou de période verrouillée ; cette
  règle reste la sienne. Mode système : aucun refus, comme 88-1b. Un test fixe qu'un lettrage manuel sur une ligne
  dont l'écriture est en période verrouillée, sans gel de compte, passe encore.

**AC-5 — Le point d'accroche de TVA-2.2 et TVA-4.1** : un doc-comment de `edit_permission` dit que le geste
« attributs de ligne » (TVA-2.2) l'appellera sur `VatAttributes` et `OtherAttributes`, et que le dépôt d'un décompte
(TVA-4.1) y ajoutera `VatReturnFiled` à la construction des faits (AC-2) ; aucune autre table que `verdict_of` ne
décide d'un gel, et `edit_permission` (écran, réaffectation, lettrage manuel, AC-4) et `writer_refusal` (écrivains du
journal, AC-1 bis) sont
ses deux seules lectrices. Les noms `VatReturnFiled` et `VAT_RETURN_FILED` sont **provisoires** : la conception nomme
les refus du décompte déposé `409 VAT_RETURN_FROZEN` (écritures comptées) et `409 VAT_PERIOD_FILED` (ligne codée d'une
période déposée) ; TVA-4.1 aligne la variante et la cause sur ces refus (peut-être deux variantes), ce qui ne change
rien ici, la variante étant inerte.

### L'écran

**AC-6 — Projection.** Seule la lecture d'une écriture, `GET /api/v1/journal-entries/{id}`
(`JournalEntryDetailResponse`, `crates/kesh-api/src/routes/journal_entries.rs`), porte le champ additif
`editPermission` — **ni la liste, ni les réponses du `POST` et du `PUT`** (`JournalEntryResponse`), qui ne portent pas
non plus `modificationBlockedBy` : l'écran relit la fiche après un geste. Forme :

```
"editPermission": {
  "amounts":         { "verdict": "allowed" | "needsAcknowledgement" | "refused", "cause": Cause | null },
  "vatAttributes":   { … },
  "otherAttributes": { … },
  "freezes": [ Cause, … ]         // tous les gels actifs, du plus strict au moins strict
}
Cause = { "code", "label", "details": { … } | null }
```

Codes de cause : `FISCAL_YEAR_CLOSED`, `LATER_FISCAL_YEAR_CLOSED`, `ACCOUNT_FROZEN_FULL`, `PERIOD_LOCKED`,
`ACCOUNT_FROZEN_AMOUNTS` (`VAT_RETURN_FILED` réservé). ⚠️ Ce sont des **causes** d'écran, non des codes d'erreur :
l'erreur HTTP reste `409 ACCOUNT_FROZEN` (88-1b). `label` est une chaîne **non traduite** (nom de l'exercice ;
borne `AAAA-MM-JJ` ; numéro du compte pour un gel de compte) et `details` porte les données structurées que la fiche met
en forme suisse : `{ "accountId", "accountNumber", "through" }` pour un gel de compte, `{ "through" }` pour le verrou de
période, `{ "fiscalYearName" }` pour un exercice, `null` sinon. **Un seul calcul, une seule fonction de dépôt** :
`journal_entries::modification_state(tx, company_id, id) -> ModificationState { blocker: Option<ModificationBlocker>,
permission: EditPermission }` lit les faits **une fois** (fonction de dépôt de l'AC-2, `Lecture::Conseil` du module
`journal_entries`), construit `EditPermission`, puis le motif d'écran sur ce même `EditPermission` pour ses rangs de gel
(ci-dessous) ; `modification_blocker` garde sa signature pour son autre appelant
(`kesh-db/tests/journal_entries_foreign_currency.rs`) et n'est plus qu'une enveloppe (`modification_state(…).blocker`).
Le service de lecture appelle **`modification_state` seul**, à la place de `modification_blocker` (sans quoi les faits
se liraient deux fois).

**Le motif d'écran `modificationBlockedBy` / `modifiable` se définit sur la même fonction.** Rangs inchangés (exercice
clos, exercice postérieur clos, garde d'écriture, réévaluation, verrou de période, lettrage), avec **une** insertion : le
gel complet, **juste avant** `PERIOD_LOCKED`, sous un code neuf `ACCOUNT_FROZEN_FULL` — **quatorzième valeur** de
`modificationBlockedBy`, `modifiable` à `false`, étiquette `modificationBlockedLabel` = numéro du compte ; un `PUT` est
alors refusé quel que soit son corps. *(Validation P5, DRY)* Le code et l'étiquette d'un gel complet s'écrivent **une
fois** : `ModificationBlocker::AccountFrozenFull { account_number }` reprend le code `ACCOUNT_FROZEN_FULL` et l'étiquette
(numéro du compte) de la cause de `editPermission`, par la même fonction (p. ex. `Gel::code()` et `Gel::label()` de
`kesh-core`, que la projection de la route et `ModificationBlocker` appellent) — pas deux tables de chaînes. Le gel des montants **ne produit aucun motif** : `modifiable` reste `true`, car un
`PUT` d'attributs y passe (AC-8) ; c'est `editPermission.amounts` qui dit qu'on n'y supprime ni ne déplace rien.
Conséquences à tenir dans le même commit : la variante `ModificationBlocker::AccountFrozenFull` et son `code()` /
`label()` (`crates/kesh-db/src/errors.rs`), les doc-comments « treize valeurs » (`errors.rs`, `routes/journal_entries.rs`),
le type et le test « exactement treize codes » (`journal-entries.types.ts`, `blocker-messages.test.ts`,
`blocker-messages-keys.test.ts`), et le décompte des codes vus dans `journal_entry_reversal_e2e.rs`.

**Le service de lecture** (`services::ecritures::detail`, partagé par la route et le serveur MCP) : sa structure
`DetailEcriture` gagne l'`EditPermission` ; le serveur MCP **ne l'expose pas** (sa sortie ne change pas). *(Validation P5)* Son
destructuring de `DetailEcriture` (`mcp/outils/ecritures.rs`) est **exhaustif, sans `..`** : il nomme le champ neuf avec
`_`, comme `blocage_modification: _`, faute de quoi il ne compile plus. La garde lexicale
`get_journal_entry_reads_in_one_transaction` (couples module–lecteur, **un** appel par lecteur, dans la transaction) voit
son couple `("journal_entries", "modification_blocker")` **remplacé** par `("journal_entries", "modification_state")`,
qui lit en `Lecture::Conseil` (l'énumération du dépôt, à ne pas confondre avec le type `Lecture` des services) —
**aucun `FOR UPDATE` ni `LOCK IN SHARE MODE`** : `tests/services_rollout.rs` exécute ce service
(`Svc::EcrituresDetail`) sur une connexion en lecture seule, où MariaDB refuse le `SELECT … FOR UPDATE` (erreur 1792,
mesurée par ce test) — le comportement du `LOCK IN SHARE MODE` n'y est pas mesuré, raison de plus pour n'en poser
aucun —, et doit rester vert sans modification de ses assertions (`tests/services_motif.rs` n'exécute pas ce service ;
il n'est pas concerné). Dans
`services/mod.rs`, la liste qui énumère les lecteurs du détail est mise à jour, **et** la phrase « un seul `FOR UPDATE` :
la branche `Lecture::Verrouillante` de `journal_entries::lettering_guard`, non prise » nomme aussi la branche
verrouillante (non prise, `LOCK IN SHARE MODE`) de la lecture des bornes de compte, en disant « un seul verrou
possible par lecteur, aucun pris » plutôt que « un seul `FOR UPDATE` ».

**AC-7 — Fiche d'écriture** (`frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`, messages de
`frontend/src/lib/features/journal-entries/blocker-messages.ts`, catalogues `crates/kesh-i18n/locales/*/messages.ftl`) :
quand le geste `amounts` est refusé, la fiche dit la cause la plus stricte (une phrase traduite, avec le compte et la
date en forme suisse pour un gel de compte, mis en forme à partir de `details`), puis ce qui reste permis (« le journal,
le libellé et les projets restent modifiables » pour un gel des montants — le journal est un attribut, C-1b-8, comme au
formulaire de l'AC-8 et aux notes de version ; si la question produit Q2 du registre est tranchée autrement, la phrase,
le formulaire et les notes changent ensemble ; « l'écriture est en lecture seule » pour un gel complet, un gel
d'exercice ou le verrou de période, sous lesquels le `PUT` refuse tout, AC-1 bis — sans « tout », la contre-passation
restant offerte selon `reversable`), et, s'il y a plusieurs gels, les autres en une ligne (« Aussi : … »). Le motif de `modificationBlockedBy` et la phrase de
`editPermission` ne se répètent pas (la fiche n'affiche pas deux fois la même cause, comme `showModificationReason`) :
~~règle, quand le code de `modificationBlockedBy` égale celui de `editPermission.amounts.cause` (exercice clos, exercice
postérieur clos, verrou de période, `ACCOUNT_FROZEN_FULL`), seule la phrase de `editPermission` s'affiche (elle dit en
plus ce qui reste permis) ; sinon les deux (p. ex. une pièce et un gel des montants).~~ *(Amendé à la revue de code P1,
M1 et M2 :)* le **motif** de `modificationBlockedBy` garde la parole, avec son remède (contre-passation, réouverture,
levée du gel) — sans quoi le remède des motifs existants disparaissait et le message `ACCOUNT_FROZEN_FULL` n'était
jamais affiché. Quand son code égale celui de `editPermission.amounts.cause`, la phrase de `editPermission` ne répète
pas la cause et n'ajoute que « Aussi : … » s'il y a d'autres gels ; sinon elle dit la cause, puis ce qui reste permis.
« Seuls le journal, le libellé et les comptes analytiques restent modifiables » ne s'affiche que si `modifiable` est
vrai : sous gel des montants avec un autre motif (pièce, lettrage, réévaluation), la phrase nomme le gel sans rien
annoncer de modifiable. Test Vitest de chaque cas.
**Rôle et mode** *(validation P5)* : comme les boutons et le motif de `modificationBlockedBy` (« Rôle Consultation :
aucun des trois, sans motif », C-15-8-14, commentaire du gabarit de la fiche), les phrases de `editPermission` se
rendent **dans le même bloc** que ce motif — `entry && canWrite && !editing` (`[id]/+page.svelte`) — donc jamais pour le
rôle Consultation ni pendant l'édition (où le formulaire porte ses propres explications, AC-8) ; test Vitest : rôle
Consultation sous gel complet, aucune phrase ; mode édition, aucune phrase. Le code neuf `ACCOUNT_FROZEN_FULL` entre dans
`modificationBlockerLabel` (`blocker-messages.ts`, `switch` dont le `default` affecte à `never`) ; son étiquette, le
numéro du compte, est **portée par le message** : le code s'ajoute à `MODIFICATION_LABEL_IN_MESSAGE` (pas de suffixe
en double), et le test `blocker-messages.test.ts` qui fige cet ensemble à deux codes suit. Le type TypeScript
de la lecture d'une écriture (`JournalEntryDetailResponse`, `journal-entries.types.ts`) gagne `editPermission` (et le
type `Cause`) ; ses fixtures de tests le portent.
Les quatre catalogues, dont les replis (`i18nMsg`) égaux à la valeur fr-CH de leur clé et **un seul repli par clé**
(gardes `i18n-un-repli-par-cle.test.ts` et `lint-i18n-ownership`) ; `sitesTotal` recompté ; tests Vitest (une écriture par cause, et une à deux gels) ; un E2E
partiel (gel complet et gel des montants vus à la fiche) ; **captures** thème clair (gel complet, gel des montants, deux
gels) sous `kesh-gate-logs/epic-tva/tva-8/captures/`.

**AC-8 — La fiche sous gel.** Les boutons se décident sur `editPermission`, non sur `modifiable` seul :

- *Modifier* : offert si `modifiable` (donc sous gel des montants) ; non offert sous gel complet (`modifiable` faux).
- *Supprimer* : offert **si et seulement si** `editPermission.amounts.verdict` est `allowed` **et** (`modifiable`, ou
  la règle de réévaluation de `canDeleteEntry`, `form-helpers.ts`) — sous gel des montants, *Supprimer* n'est **pas**
  offert (sans ce terme, `modifiable` vrai l'offrirait pour un refus certain, `409 ACCOUNT_FROZEN`). Test Vitest de
  `canDeleteEntry` : gel des montants, gel complet, réévaluation sous gel. *(Validation P5)* `canDeleteEntry` prend
  `editPermission` dans son premier argument (champ **requis** du type, AC-6) : ses assertions actuelles
  (`fx-support.test.ts`, lignes 197 à 202) sont reprises avec un `editPermission` sans gel dans leurs fixtures, **sans
  changer leurs valeurs attendues** ; un `editPermission` absent (bundle périmé face à un serveur plus ancien) vaut
  « non offert ».
- Le **`PUT` d'attributs seuls** : sous gel des montants, le formulaire d'édition (`JournalEntryForm.svelte`, ouvert
  par la fiche en mode édition avec `initialEntry={entry}`, la lecture détaillée qui porte `editPermission` : aucune
  prop de plus ; tests à côté de `JournalEntryForm.edit.test.ts`) rend non modifiables la date, les
  comptes, les montants, la partie en devise d'une ligne (montant en devise, cours — `classify_update` les compare, un
  changement y vaut `Amounts`) et l'ajout, le retrait ou l'ordre des lignes (désactivés, avec l'explication), et laisse
  le journal, le libellé et les projets. Test Vitest
  et E2E (modifier le libellé d'une écriture gelée en montants : `200`).

### Tests et documentation

**AC-9 — Tests.** Unitaires : la table (AC-1, dix-huit cases), le rang, la combinaison de deux et trois gels, l'appel
précoce contre l'appel complet pour les trois gestes (AC-3), la conversion de verdict en refus d'écrivain et son écart
assumé avec `edit_permission` (exercice clos et gel complet, `OtherAttributes` : `FiscalYearClosed` pour
`writer_refusal`, `AccountFrozenFull` pour `edit_permission` — AC-1 bis), `entry_freeze` à deux niveaux (un `Gel` par
niveau, AC-1), `gels_from_facts` sur deux états sans produit croisé (AC-2). Dépôt et API : le `PUT` de l'exemple de
l'AC-2 (compte non gelé avant la borne → compte gelé après elle) passe, et un `PUT` dont seul l'état « avant » est gelé
rend `attempted` = ancienne date ; un `PUT` dont l'ancienne date est sous le verrou de période et l'état « après » sous
gel complet rend `ACCOUNT_FROZEN` (`full`, `attempted` = nouvelle date : un seul appel sur la tranche des deux
états, AC-1 bis) ; une réaffectation sous gel complet **et** exposition non accusée rend `409 ACCOUNT_FROZEN`, rien
d'écrit (AC-4) ; la conversion d'un `Gel::LaterFiscalYearClosed` en `DbError` conserve l'identifiant de l'exercice ; pour
chaque écrivain, une écriture sous deux gels à la fois (verrou de période et gel complet ; exercice clos et gel des
montants) rend la cause du rang le plus strict ; un `PUT` d'attributs seuls sous exercice clos, sous verrou de période
et sous gel complet est refusé, sous gel des montants il passe (`200`), qu'il change le libellé, les projets ou le
journal (C-1b-8) ; réaffectation et lettrage selon l'AC-4 ; la
projection `editPermission` et le motif `ACCOUNT_FROZEN_FULL` traversent la frontière HTTP (test e2e de l'API), et le
serveur MCP rend sa sortie inchangée.

**AC-10 — Documentation.** `docs/manual/fr/user-manual.tex` : une sous-section « Pourquoi une écriture est en lecture
seule » — le tableau des gels (sans le décompte déposé, qui arrive avec TVA-4), le plus strict l'emporte, ce que dit la
fiche, ce qui reste permis sous gel des montants, et un renvoi à la sous-section « Geler un compte » de 88-1a.
`docs/api-external.md` : le champ `editPermission` et ses codes de cause ; le motif `ACCOUNT_FROZEN_FULL` à la liste des
valeurs de `modificationBlockedBy` (paragraphe du `GET /journal-entries/{id}`, qui dit « borne du verrou ou code de
lettrage », et son étiquette : le numéro du compte) ; le paragraphe sur la suppression (« dans le même cadre qu'elle se
modifie »), qui doit dire que le gel des montants refuse la suppression sans fermer la modification. *(Validation P5)*
⛔ **Ni `ACCOUNT_FROZEN_FULL` ni les autres causes ne s'inscrivent aux tableaux de refus** (le tableau de seize lignes du
`PUT`, celui du `DELETE`, la table générale des codes d'erreur) : ce sont des causes d'écran, non des codes d'erreur ;
le refus HTTP reste `ACCOUNT_FROZEN`, que 88-1b y inscrit (AC-14 de sa fiche). Le paragraphe du `GET` dit aussi que
`modifiable: true` n'ouvre pas tous les gestes — sous gel des montants, `editPermission.amounts` dit qu'on n'y déplace ni
ne supprime rien — et, *(validation P6)* réciproquement, que `editPermission` ne décrit que les **gels** : un verdict
`allowed` n'ouvre pas un geste que `modifiable: false` ferme pour un autre motif (pièce, réévaluation, lettrage, contre-
passation). PDF non commité.

## Tasks / Subtasks

- [x] T0 — Relire, avant d'écrire, et citer les lignes lues : (a) les noms et signatures **réels** du module `freezes`
  tel que 88-1b les a livrés (`EntryGesture`, `refuses`, `entry_freeze`, `classify_update`), et la signature de sa
  lecture des bornes (`freeze_bounds_in_tx` : mode de verrou, AC-2) ; (b) les rangs des trois
  écrivains (`journal_entries.rs` : `update_in_tx` étapes 2 à 7-bis, `delete_in_tx` étapes 2 à 3-quinquies,
  `create_in_tx_inner` étapes 1 à 1-bis) ; (c) `modification_blocker` ; (d) `services::ecritures::detail`, sa garde
  lexicale et les tests de lecture seule ; (e) `period_exposure_in_tx` / `refuse_if_exposed` ; (f) la règle de période du
  lettrage manuel ; (g) l'état de TVA-1.4 si l'epic TVA-1 est déjà fusionné (colonnes de TVA de la ligne).
- [x] T1 — Tests rouges (AC-9, AC-7, AC-8).
- [x] T2 — Fonction, rang, retrait de `refuses` (AC-1, AC-1 bis), faits (AC-2).
- [x] T3 — Écrivains et gestes d'attributs (AC-3, AC-4, AC-5) ; `modification_blocker`, `ModificationBlocker`,
  service de lecture et garde lexicale (AC-6).
- [x] T4 — Projection API, fiche d'écriture, formulaire, `canDeleteEntry` (AC-6 à AC-8) ; captures.
- [x] T5 — Manuel, `api-external.md` (AC-10).
- [x] T6 — Gates au dernier commit de code : nextest complète (la story touche `kesh-db`), gate frontend, E2E partiel.

## Dev Notes

- *(Report de la validation P2 de 88-1b)* Le classement `stay` d'`ACCOUNT_FROZEN` dans `editRefusalOutcome`
  (`form-helpers.ts`) est posé par 88-1b ; 88-2 ne le refait pas.

- Ne pas déplacer les rangs documentés des refus (« ne pas réordonner ») : la fonction décide, les écrivains gardent
  leurs positions ; il n'y a que **deux** positions d'appel (AC-3).
- `modificationBlockedBy` garde ses valeurs et en gagne **une** (`ACCOUNT_FROZEN_FULL`, AC-6) ; `editPermission` est
  additif. Un client qui ne connaît pas la valeur neuve lit `modifiable: false` : c'est le comportement voulu.
- Le décompte déposé n'existe pas : ne pas créer de table ni de lecture ; la variante est inerte.
- Les **autres prédictions de lecture** qui n'annoncent pas `ACCOUNT_FROZEN` (`SettlementCancelBlocker`, `blockers[]`
  de l'aperçu de réévaluation, `manually_letterable` des postes ouverts — 88-1b, AC-9 bis) **ne sont pas reprises
  ici** : cette story ne traite que la fiche d'écriture (`modification_blocker`) ; elles restent des angles morts écrits
  par 88-1b, une issue chacune (registre, « Issues à ouvrir »).
- Aucune migration : P1 à P8 sans objet ; aucune table neuve, donc rien pour le `.keshbackup` ni le schéma de test.
- Le rôle (Consultation, Comptable, Administrateur) et la clé d'API ne changent rien au calcul : `editPermission` décrit
  l'écriture, non l'acteur ; lectures scopées par société, comme `modification_blocker`.
- Deux concurrences à ne pas défaire : l'écran **conseille** sans verrou, l'écrivain **tranche** sous verrou (AC-2) ;
  l'ordre des verrous de 88-1b (exercice, puis comptes en partagé) ne change pas.
- Conflit attendu à l'intégration avec TVA-1 (1.4) et TVA-2 (2.2) sur `journal_entries.rs` et sur la fiche d'écriture :
  `classify_update` devra rendre `VatAttributes` pour un `PUT` qui ne change que le code ou le rôle de TVA d'une ligne.

## Notes de version

- **Ajouté** — La fiche d'une écriture dit pourquoi elle est en lecture seule (exercice clos, verrou de période, gel
  complet ou des montants d'un compte), ce qui reste permis, et les autres gels. Sous gel des montants, le libellé, le
  journal et les projets restent modifiables. Champ `editPermission` (additif) sur la lecture d'une écriture ;
  `modificationBlockedBy` gagne la valeur `ACCOUNT_FROZEN_FULL` (écriture sur un compte gelé complètement).

## Change Log

- 2026-12-03 — Fiche écrite (orchestrateur).
- 2026-12-03 — **Validation P1 (modèle B)** : 0 CRITICAL, 2 HIGH, 9 MEDIUM, 5 LOW avant remédiation (rapport de
  passe : `kesh-gate-logs/epic-tva/tva-8/88-2-validate-p1.md`). Remédié dans la fiche : HIGH — accusé et lettrage
  (AC-1 bis, AC-4 : `NeedsAcknowledgement` est un refus pour les écrivains du journal ; le lettrage manuel ne lit que le
  refus par gel complet) ; MEDIUM — deux positions d'appel et un seul appelant (AC-3), ligne unique des gels d'exercice
  et champs des `Gel` (AC-1), faits d'états hypothétiques et date tentée (AC-1, AC-2), `Gesture` remplace `EntryGesture`
  et `refuses` (AC-1), motif d'écran, quatorzième valeur et bouton *Supprimer* (AC-6, AC-8), cause structurée (AC-6),
  projection du seul `GET` détail et lignes de `api-external.md` (AC-6, AC-10), service de lecture, serveur MCP et garde
  lexicale (AC-6), réaffectation : une seule source de l'accusé (AC-4) ; LOW — registre de l'inventaire (AC-3), note de
  taille (en-tête), rang du décompte déposé (AC-1), T0 détaillée, fichiers de catalogue et tests de décompte des codes
  (AC-6, AC-7). Aucune entrée de passe passée n'a été réécrite.
- 2026-12-03 — **Validation P2 (modèle A)** : 0 CRITICAL, 1 HIGH, 5 MEDIUM, 7 LOW avant remédiation (rapport de passe :
  `kesh-gate-logs/epic-tva/tva-8/88-2-validate-p2.md`) ; priorité donnée aux remédiations de la P1 et aux reports de
  l'orchestrateur. Remédié dans la fiche : HIGH — `gels_from_facts` par **état** (date et comptes de cet état), gels
  attachés à leur état et date tentée tirée de lui (AC-2 ; la version « union des dates » refusait à tort un `PUT` vers
  un compte gelé daté après sa borne et perdait `attempted`, contre 88-1b AC-2 et AC-5) ; MEDIUM — cause d'un refus
  d'écrivain choisie au rang (`writer_refusal`), écart assumé et testé avec `edit_permission` sous `OtherAttributes`
  (AC-1 bis, AC-3, AC-5, AC-9) ; geste inconnu du `PUT` au rang précoce (`before_lines` à l'étape 6-bis) jugé en
  `OtherAttributes` (AC-3) ; un seul calcul pour l'écran par `modification_state`, `modification_blocker` en enveloppe,
  couple de la garde lexicale remplacé (AC-6) ; `entry_freeze` étendue à un gel par niveau (AC-1) ; lecture des bornes
  de 88-1b paramétrée par le mode de verrou, `Lecture` rendue `pub(crate)` (AC-2) ; LOW — nom de l'exercice lu dans les
  requêtes existantes (AC-3), phrase « un seul `FOR UPDATE` » de `services/mod.rs` (AC-6), test de concordance borné aux
  écritures sans gel de compte et faits déjà lus par la réaffectation (AC-4), `GelFacts` à exercice facultatif pour le
  lettrage (AC-2, AC-4), champs de devise et lignes figés au formulaire (AC-8), noms provisoires du décompte déposé
  (AC-5), autres prédictions non reprises (Dev Notes), T0 (a). Changements proposés à 88-1b et au registre : rapport
  de passe, section « À reporter ». Aucune entrée de passe passée n'a été réécrite.
- 2026-12-03 — **Validation P3 (modèle B)** : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 2 LOW avant remédiation (rapport de passe :
  `kesh-gate-logs/epic-tva/tva-8/88-2-validate-p3.md`) ; priorité donnée aux remédiations des passes P1 et P2.
  Remédié dans la fiche : MEDIUM — `Gel::LaterFiscalYearClosed` sans l'identifiant que `DbError::LaterFiscalYearClosed`
  exige (AC-1, AC-3) ; `writer_refusal` sans signature ni moyen de porter l'état (« avant »/« après ») qui produit le
  gel : un seul appel sur la tranche des deux états, indice rendu, exemple testé (AC-1 bis, AC-2, AC-3, AC-9) ;
  contradiction interne de l'AC-4 sur le rang de la réaffectation (le gel complet parle **avant** `refuse_if_exposed`,
  comme 88-1b AC-8 et la note de tête de l'AC-4) ; faits « déjà lus » de la réaffectation inexistants
  (`period_exposure_in_tx` ne rend qu'un agrégat) : gels de compte seulement, concordance testée sur fixtures (AC-4,
  AC-9) ; LOW — fragments des tests de concurrence de la suppression (AC-3), gardes i18n des replis (AC-7). Aucune
  entrée de passe passée n'a été réécrite.
- 2026-12-03 — **Validation P4 (modèle A)** : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 9 LOW avant remédiation (rapport de passe :
  `kesh-gate-logs/epic-tva/tva-8/88-2-validate-p4.md`) ; priorité donnée aux remédiations de P1 à P3 et aux reports de
  l'orchestrateur, affirmations sur le code relues au dépôt. Remédié dans la fiche : MEDIUM — le nom de l'exercice
  ajouté aux requêtes d'exercice des écrivains aurait cassé les tests de concurrence qui reconnaissent la requête de
  l'étape 1-ter du `PUT` à son texte entier (`journal_entry_reversal_e2e.rs`, `journal_entries_modification.rs`) :
  `Gel::FiscalYearClosed { fiscal_year_name: Option<String> }`, nom lu à l'écran seul, requêtes des écrivains
  inchangées (AC-1, AC-2, AC-3) ; la fonction de dépôt des faits avait un mode `Verrouillante` « pour les écrivains »
  que le paragraphe suivant contredisait — écran seul, `Conseil` (AC-2) ; le geste du lettrage manuel n'était pas nommé
  (`Amounts` aurait fermé le lettrage sous gel des montants) — `OtherAttributes` (AC-4) ; dérogation écrite à la règle
  de splitting à la granularité des modules métier, comme 88-1b (en-tête). LOW — `GelFacts` de l'appel précoce sans
  borne des livres (AC-3) ; test de l'appel précoce sur `OtherAttributes` (AC-3) ; fonction de conversion unique, appui
  sur le constructeur de 88-1b, bras de `VatReturnFiled` (AC-3) ; `services_motif.rs` n'exécute pas le service, 1792
  mesurée sur `FOR UPDATE` seulement, phrase de `services/mod.rs` (AC-6) ; règle de non-répétition des deux motifs
  (AC-7) ; `JournalEntryForm.svelte` nommé (AC-8) ; `is_no_op_change` (AC-1) ; « gels actifs » sans lecture de plus,
  lecteurs de `edit_permission` (AC-1, AC-5). Changements proposés au registre : rapport de passe, section « À
  reporter ». Aucune entrée de passe passée n'a été réécrite.
- 2026-12-03 — **Validation P5 (modèle B)** : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW avant remédiation (rapport de passe :
  `kesh-gate-logs/epic-tva/tva-8/88-2-validate-p5.md`) ; priorité donnée aux remédiations de P1 à P4, affirmations sur
  le code relues au dépôt. Remédié dans la fiche : MEDIUM — les phrases de `editPermission` ignoraient la règle du rôle
  Consultation et du mode édition (« aucun des trois, sans motif », C-15-8-14) : rendues dans le bloc du motif,
  `canWrite && !editing`, test Vitest (AC-7) ; l'AC-10 inscrivait `ACCOUNT_FROZEN_FULL` à « la table des codes » de
  `docs/api-external.md`, alors que c'est une cause d'écran et non un code d'erreur : exclu des tableaux de refus, et
  `modifiable: true` nuancé au paragraphe du `GET` (AC-10). LOW — destructuring exhaustif du serveur MCP (AC-6) ; gels
  d'exercice absents de la seconde position d'appel (AC-3) ; signature de `canDeleteEntry`, type `editPermission` requis
  et fixtures (AC-7, AC-8) ; code et étiquette d'un gel écrits une fois (AC-6) ; `MODIFICATION_LABEL_IN_MESSAGE` et son
  test (AC-7) ; la lecture détaillée déjà passée au formulaire en `initialEntry` (AC-8) ; nuance du paragraphe du `GET`
  (AC-10). Aucune entrée de passe passée n'a été réécrite.
- 2026-12-03 — **Validation P6 (modèle A)** : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW avant remédiation (rapport de passe :
  `kesh-gate-logs/epic-tva/tva-8/88-2-validate-p6.md`) ; priorité donnée aux remédiations de P1 à P5 et au report de
  l'orchestrateur (journal compté comme attribut, C-1b-8), affirmations sur le code relues au dépôt. Remédié dans la
  fiche : MEDIUM — la phrase d'écran du gel des montants omettait le journal, que le formulaire (AC-8) et les notes de
  version laissent modifiable : phrase alignée, lien à la question produit Q2 (AC-7). LOW — phrase des gels d'exercice et
  du verrou de période précisée, « tout est en lecture seule » ramené à « l'écriture » (contre-passation encore offerte)
  (AC-7) ; test du `PUT` qui ne change que le journal sous gel des montants (AC-9) ; `editPermission` ne décrit que les
  gels, `allowed` n'ouvre pas ce que `modifiable: false` ferme (AC-10). Signalés sans changement : nom de champ `gels`
  dans un contrat en anglais ; deux fichiers attribués à 88-2 par le fichier d'epic que la fiche ne touche pas
  (rapport de passe, « À reporter »). Aucune entrée de passe passée n'a été réécrite.

- 2026-12-03 — **Validation P7 (modèle B)** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW avant remédiation (rapport de passe :
  `kesh-gate-logs/epic-tva/tva-8/88-2-validate-p7.md`) ; priorité donnée aux remédiations de P5 et P6 (relues au dépôt :
  rangs et étapes des trois écrivains, `modification_blocker`, service de lecture et garde lexicale, destructuring du
  serveur MCP, `canDeleteEntry`, `MODIFICATION_LABEL_IN_MESSAGE`, fragments des tests de concurrence, paragraphes de
  `api-external.md`) et à la décision C-2-22 du registre. Remédié dans la fiche : LOW — le champ de la liste des gels
  actifs de `editPermission` se nomme `freezes`, non `gels` (AC-1, AC-1 bis, AC-6 ; toutes les occurrences de la valeur
  greppées, une seule restant, dans l'entrée de la passe P6, laissée telle quelle). Signalé sans changement : phrase de
  l'AC-1 sur `classify_update` à coupure de ligne maladroite (rédaction, sans effet). Aucune entrée de passe passée n'a
  été réécrite.
- 2026-12-05 — **Développement (bmad-dev-story, agent, mode non interactif)**, branche
  `story/tva8-2-le-plus-strict-l-emporte` depuis `63487abee`. Étape 0 (T0), lignes lues : (a) `freezes.rs` de 88-1b —
  `pub fn refuses(level: FreezeLevel, gesture: EntryGesture) -> bool`, `pub fn entry_freeze(date, comptes) ->
  Option<FrozenBy>`, `pub fn classify_update(…) -> EntryGesture` ; `accounts.rs` — `pub(crate) async fn
  freeze_bounds_in_tx(conn, company_id, account_ids: &[i64], lecture: Lecture)` (`LOCK IN SHARE MODE` / sans verrou),
  `Lecture` déjà `pub(crate)` ; (b) `update_in_tx` étapes 2 (`if fy_status == "Closed"`), 2-bis, 6-ter à 7-gel, 7-bis ;
  `delete_in_tx` étapes 3, « 2-bis, verdict », 3-ter-bis à 3-quater-bis, 3-quinquies ; `create_in_tx_inner` étapes 1,
  1-a (`find_later_closed` dans le bras ouvert du `match`), 1-ter, 1-bis, 1-quater ; (c) `modification_blocker` —
  `SELECT fy.status, fy.start_date, je.entry_date FROM journal_entries je JOIN fiscal_years fy …` ; (d)
  `services::ecritures::detail` — `journal_entries::modification_blocker(&mut tx, company.id, id)`, couple
  `("journal_entries", "modification_blocker")` de la garde lexicale ; (e) `period_exposure_in_tx(tx, company_id,
  changing, books_locked_through) -> ClosedPeriodExposure`, `refuse_if_exposed(&exposure, may_acknowledge,
  acknowledge)` ; `refuse_if_frozen` → `accounts::first_full_freeze_in_tx` ; (f) lettrage manuel : rang 4 bis
  `any_line_in_open_period(&lines, &exercices, borne)`, puis rang 4 ter `group_full_freeze` ; (g) TVA-1 non fusionné
  dans la branche (aucune colonne `vat_code_id` dans les migrations) : `VatAttributes` reste non rendu par
  `classify_update`. Commits : `a2a2a1d8f` (tests rouges), `e426dba27` (série 1), `34abc7c63` (série 2), `37f16669e`
  (docs), `c4c00a5ef` (gardes i18n), puis la revue de code P1 ci-dessous.
- 2026-12-05 — **Revue de code P1 (orchestrateur) remédiée** (`10c826650`, dernier commit de code) : 0 CRITICAL, 0 HIGH,
  3 MEDIUM, 3 LOW (`kesh-gate-logs/epic-tva/tva-8/88-2-review-p1.md`), prémisses vérifiées au code. M1 — « Seuls le
  journal, le libellé et les comptes analytiques restent modifiables » seulement si `modifiable` ; M2 — le motif de
  `modificationBlockedBy` garde la parole et son remède, la phrase des gels n'ajoute que ce qu'il ne dit pas ;
  **AC-7 amendé** en conséquence (texte barré gardé, amendement daté) ; manuel en accord ; M3 — captures, E2E partiel,
  ce Dev Agent Record, statut `review` ; L1 — espace après `=` (quatre catalogues) ; L2 —
  `ModificationBlocker::account_frozen_full` (n'accepte qu'un gel complet) et `debug_assert!` dans `code()` ; L3 —
  fixture Vitest sous exercice clos avec un `editPermission` réaliste. Passe suivante à décider par l'orchestrateur
  (la remédiation touche la production).

- 2026-12-05 — **Revue de code, synthèse (boucle close)** : P1 complète (modèle A) 0/0/3/3 → remédiation `10c826650`
  (M1 phrase « restent modifiables » seulement si la modification reste offerte ; M2 motif d'écran et remède gardés,
  `ACCOUNT_FROZEN_FULL` atteignable, AC-7 amendé ; M3 captures, E2E, Dev Agent Record ; L1 à L3) → P2 ciblée sur
  `10c826650` (modèle C) 0/0/1/3, son MEDIUM (statut et Dev Agent Record) levé par `5f0c8acbf`, sans code ; P2-L2 (le
  manuel promettait « rouvrir l'exercice ») et P2-L3 (titre d'un test E2E) corrigés par l'orchestrateur, doc et titre
  seuls ; P2-L1 (variante `ModificationBlocker::AccountFrozenFull` publique, constructeur filtrant testé) accepté.
  Gates au dernier commit de code `10c826650` : nextest complète **7515 passés, 20 ignorés** (`logs/2-final-p1`, dev2) ;
  frontend vert ; E2E partiel **40 passés, 6 ignorés** (`logs/2-e2e`). Captures `captures/2-*.png` (quatre).

## Dev Agent Record

### Agent Model Used

Agent de développement (mode non interactif), modèle A.

### Implementation Plan

- `kesh-core::accounting::freezes` : `Gesture` (remplace `EntryGesture`), `Gel` (six variantes, `rank`, `code`,
  `label`, `frozen_by`), `Verdict`, `verdict_of` (la table, dix-huit cases), `EditPermission`, `edit_permission`,
  `writer_refusal`, `GelFacts`, `FiscalYearFact`, `EtatEcriture`, `gels_from_facts` ; `entry_freeze` rend un gel par
  niveau ; `refuses` supprimée.
- `kesh-db` : `refusal_of` (conversion unique), `refuse_frozen` (un appel à `writer_refusal` sur la tranche des états),
  `fiscal_year_facts` (rang précoce) ; deux positions d'appel par écrivain, rangs inchangés ; `modification_state` +
  `screen_freeze_facts` (`Conseil`), `modification_blocker` en enveloppe ; `first_full_freeze_in_tx` décide par
  `edit_permission(..).other_attributes == Refused` (lettrage manuel et réaffectation) ; `entry_frozen_by` supprimée ;
  `ModificationBlocker::AccountFrozenFull(Gel)`.
- `kesh-api` : `EditPermissionResponse` sur le seul `GET` détail ; `DetailEcriture.permission` ; MCP `permission: _` ;
  garde lexicale sur `modification_state` ; `services/mod.rs` reformulé.
- Frontend : types, `edit-permission-messages.ts`, motif `ACCOUNT_FROZEN_FULL`, fiche (phrase des gels dans le bloc
  `canWrite && !editing`), `canDeleteEntry` sur `editPermission.amounts`, formulaire figé sous gel des montants.

### Debug Log References

- Tests rouges : `kesh-gate-logs/epic-tva/tva-8/logs/2-rouge-core.log` (116 erreurs de compilation, API absente),
  `logs/2-rouge-front.log` (11 échecs Vitest sur 114).
- Gate ciblé en cours : `logs/2-cible-db.log` — 126 passés (binaires `edit_permission_writers`,
  `account_freezes_refusals`, `edit_permission_e2e`, `journal_frozen_inventory`, tests `kesh_db` et `kesh_core` ciblés).
- Gates au commit `c4c00a5ef` (avant la revue P1) : nextest complète `logs/2-final.log` — 7514 passés (1 flaky retenté
  passé : `mcp_transport_e2e::abandon_au_delai_le_permis_reste_pris`, hors périmètre), 20 ignorés ; gate frontend
  `logs/2-final/` — check 0 erreur, lint-i18n-ownership PASS, Vitest 7020/7020 (393 fichiers), build OK.
- **Gates au dernier commit de code `10c826650`** : nextest complète `logs/2-final-p1.log` — **7515 passés, 20
  ignorés**, rc 0 (dev2) ; gate frontend `logs/2-final-p1/` — check 0 erreur, lint-i18n-ownership PASS, **Vitest
  7018/7018 (393 fichiers)**, build OK ; **E2E partiel** `logs/2-e2e/e2e.log` (port 3481, dev4) — **40 passés, 6
  ignorés, 0 échec**, specs `journal-entry-freezes.spec.ts` (neuve), `account-frozen-refusal.spec.ts` (88-1b,
  modifiée), `journal-entries.spec.ts`, `fx-entries.spec.ts`, `journal-entry-unknown-outcome.spec.ts`. Le nextest et
  l'E2E finaux ont été relancés par l'orchestrateur (seuil de mémoire de la station abaissé), mêmes étiquettes.
- Captures (thème clair, hors dépôt) : `kesh-gate-logs/epic-tva/tva-8/captures/2-gel-complet.png`,
  `2-deux-gels.png`, `2-gel-montants.png`, `2-gel-montants-formulaire.png` (relues).

### Completion Notes List

- AC-1 à AC-10 couverts ; aucune migration (P1–P8 sans objet). `sitesTotal` 4273 → 4284 (+11), libellés en dur
  188 → 189 (`ecartee` 22), recomptés par les gardes.
- **Écarts à la fiche** : AC-7 amendé à la revue P1 (le motif garde la parole) ; textes d'écran en « comptes
  analytiques », non « projets » (G25, C-2-24) ; `ModificationBlocker::AccountFrozenFull` porte le `Gel` (C-2-23) ; clé
  du formulaire `journal-entries-form-amounts-frozen` (le préfixe `journal-entry-form-` est refusé par
  `lint-i18n-ownership` pour une clé neuve) ; l'E2E de 88-1b ouvre le formulaire avant de poser le gel (C-2-27).
- Choix : C-2-23 à C-2-30 au registre `epic-88-choix-autonomes.md`.
- Écart de méthode : un test MCP a été ajouté à `mcp_outils_e2e.rs` par `cat >>` (ajout en fin de fichier, non par
  l'outil d'édition), relu ensuite ; tout le reste par l'outil d'édition (et `cargo fmt`).
- Non couvert par un test : le `PUT` de libellé d'une écriture **en devise** sous gel des montants (cours ou provenance
  recalculés vaudraient `Amounts`) — angle signalé par la revue P1, axe non exercé.

### File List

- `crates/kesh-core/src/accounting/freezes.rs`
- `crates/kesh-db/src/errors.rs`
- `crates/kesh-db/src/repositories/accounts.rs`
- `crates/kesh-db/src/repositories/journal_entries.rs`
- `crates/kesh-db/src/repositories/project_reassignment.rs`
- `crates/kesh-db/tests/edit_permission_writers.rs` (neuf)
- `crates/kesh-api/src/routes/journal_entries.rs`
- `crates/kesh-api/src/services/ecritures.rs`
- `crates/kesh-api/src/services/mod.rs`
- `crates/kesh-api/src/mcp/outils/ecritures.rs`
- `crates/kesh-api/tests/edit_permission_e2e.rs` (neuf)
- `crates/kesh-api/tests/journal_entry_reversal_e2e.rs`
- `crates/kesh-api/tests/journal_frozen_inventory.rs`
- `crates/kesh-api/tests/mcp_outils_e2e.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/src/lib/features/journal-entries/journal-entries.types.ts`
- `frontend/src/lib/features/journal-entries/blocker-messages.ts`
- `frontend/src/lib/features/journal-entries/edit-permission-messages.ts` (neuf)
- `frontend/src/lib/features/journal-entries/form-helpers.ts`
- `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte`
- `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`
- Tests frontend : `edit-permission-messages.test.ts` (neuf), `JournalEntryForm.amounts-frozen.test.ts` (neuf),
  `blocker-messages.test.ts`, `blocker-messages-keys.test.ts`, `fx-support.test.ts`,
  `routes/(app)/journal-entries/[id]/journal-entry-page.test.ts`, `lib/shared/i18n-keys.test.ts`,
  `lib/shared/i18n-libelle-en-dur.test.ts`
- E2E : `frontend/tests/e2e/journal-entry-freezes.spec.ts` (neuf), `frontend/tests/e2e/account-frozen-refusal.spec.ts`
- Docs : `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`,
  `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex`, `docs/api-external.md` (PDF non commité)
- Registre : `_bmad-output/implementation-artifacts/epic-88-choix-autonomes.md` ; `sprint-status.yaml`
