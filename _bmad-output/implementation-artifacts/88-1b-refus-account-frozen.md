# Story 88-1b : Refus `ACCOUNT_FROZEN` sur tous les chemins d'écriture

Status: done

<!-- Fiche écrite le 2026-12-03 par l'orchestrateur de l'epic (bmad-create-story, mode non interactif).
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : TVA-8 — Gels de compte et emboîtement des gels (numéro provisoire ; fichier
`_bmad-output/planning-artifacts/epic-88-gels.md`). **Branche** : `story/88-1b-refus-account-frozen`, partie de
`epic/tva-8-gels` **après la fusion de 88-1a**. **Issue** : aucune. **Migration** : non. **Dépend de** : 88-1a
(les deux bornes `accounts.frozen_full_through`, `frozen_amounts_through`, l'entité `Account`). **Bloque** : 88-2.

**Splitting préventif** : `kesh-core` (décision pure), `kesh-db` (gardes), `kesh-api` (erreur, refus par proposition
des lots, test d'inventaire), `kesh-i18n` (message), `frontend` (message d'erreur) — cinq crates ou paquets, le seuil
à cette granularité. ⚠️ À la granularité des modules métier de premier niveau (§ *Règle de splitting préventif* de
`CLAUDE.md`), la story en touche davantage : dépôts `journal_entries`, `letterings`, `project_reassignment`,
`accounts`, `grouped_settlements` ; routes `reconciliation`, `reconciliation_group`, `provider_accept`, `letterings` ;
fonctionnalités frontend `journal-entries`, `reconciliation`, `supplier-invoices`, `provider`, `open-items`, `shared`. **Dérogation
écrite**, section ci-dessous. L'écran qui dit **pourquoi** une écriture est en lecture seule est en 88-2.

### Dérogation règle de splitting *(ajoutée à la validation P2)*

*Justification* : le rang des refus (AC-5 bis), la lecture unique des bornes (AC-3) et l'inventaire clos (AC-10) ne se
tiennent qu'ensemble — un écrivain laissé sans garde met l'inventaire au rouge, et la décision unique de 88-2 les
remplace tous d'un geste. Le fichier d'epic réunit déjà 88-1a, 88-1b et 88-2 sur une branche d'epic sans
fusion intermédiaire vers `main` (registre, C-kickoff-3). *Risque accepté* : une boucle de revue longue sur une fiche large.
*Atténuation* : le développement se livre en **deux séries de commits** relues chacune par son lot de tests — (série 1)
décision pure, erreur, lecture des bornes, création, modification, suppression, lots, frontend ; (série 2) lettrage,
réaffectation, prédictions, inventaires — et la revue de code peut se faire série par série. Si la validation de code
rend un finding de sévérité stagnante ou croissante, la série 2 devient une story propre (88-1c), décidée par
l'orchestrateur.

## Story

En tant que **comptable**,
je veux que **Kesh refuse toute écriture qui créerait, modifierait ou supprimerait une ligne d'un compte gelé datée
jusqu'à la borne**, en me disant quel compte et jusqu'à quand,
afin qu'**un compte rapproché ou clôturé ne puisse plus changer en silence**, quel que soit l'écran ou la route
employé.

## Contexte

**La conception** (§ 1.3, § 7.1, § 11 risque 5, hors dépôt) :

- **Le gel se vérifie au niveau de l'écriture.** La modification d'une écriture **remplace toutes ses lignes**
  (`journal_entries::update_in_tx`, `DELETE FROM journal_entry_lines WHERE entry_id = ?` puis réinsertion). Un gel
  tenu par identifiant de ligne se perdrait au premier `PUT`. Une écriture est gelée dès qu'**une** de ses lignes
  porte un compte gelé et que la **date de l'écriture** est au plus la borne.
- **Gel complet** : l'écriture est en lecture seule — ni création, ni modification, ni suppression, ni geste sur ses
  attributs.
- **Gel des montants** : création, suppression, et toute modification du montant, du compte ou de la date refusées ;
  les attributs restent modifiables.
- **Une contre-passation datée après la borne reste permise.**
- **Risque 5** : un geste qui contournerait la garde (import, rejeu, restauration) contournerait le gel. La revue doit
  énumérer **tous les chemins d'écriture** sur `journal_entry_lines`, en inventoriant les sites non gardés (§
  *Inventorier les sites NON RÉSOLUS* de `CLAUDE.md`).

**Le geste « attributs de ligne »** (`PATCH …/line-attributes`) n'est pas écrit ici : il appartient à TVA-2.2
(registre, C-kickoff-2). D'ici là, sous gel des montants, le `PUT` d'une écriture qui ne change ni sa date, ni ses
comptes, ni ses montants (seulement le journal, le libellé, les projets) reste permis (AC-5).

## Acceptance Criteria

### Décision pure

**AC-1 — Module `kesh_core::accounting::freezes`** (nom à confirmer au code, sans I/O) :

- `AccountFreeze { full_through: Option<NaiveDate>, amounts_through: Option<NaiveDate> }` ;
- `FreezeLevel::{Full, Amounts}` ; `fn level_at(&AccountFreeze, date) -> Option<(FreezeLevel, NaiveDate)>` : `Full`
  si `date ≤ full_through`, sinon `Amounts` si `date ≤ amounts_through`, sinon rien (seuil **inclusif**, comme le
  verrou de période) ; la borne rendue est celle qui s'applique ;
- `fn entry_freeze(date, comptes: &[(account_id, account_number, AccountFreeze)]) -> Option<FrozenBy>` : le niveau le
  plus strict sur les comptes de l'écriture (`Full` avant `Amounts`), et, à niveau égal, le compte au plus petit numéro
  (ordre des chaînes `accounts.number`, puis `account_id` en cas d'égalité : déterministe) — `FrozenBy { account_id,
  account_number, level, through }` ;
  *(Report de la validation P2 de 88-2, orchestrateur : 88-2 étend cette fonction à **un gel par niveau** — le
  plus strict et, s'il existe, celui de l'autre niveau —, pour que l'écran nomme tous les gels ; la forme ci-dessus
  suffit à cette story.)*
- `EntryGesture::{Create, ChangeAmounts, ChangeAttributes, Delete}` et `fn refuses(FreezeLevel, EntryGesture) ->
  bool` : `Full` refuse les quatre ; `Amounts` refuse `Create`, `ChangeAmounts`, `Delete`, et admet
  `ChangeAttributes` ;
- `fn classify_update(avant, après) -> EntryGesture` : `ChangeAttributes` si la date, le nombre de lignes et, ligne à
  ligne dans l'ordre, le compte, le débit, le crédit et la partie en devise (montant, cours, provenance) sont
  identiques ; sinon `ChangeAmounts` (des lignes identiques dans un autre ordre comptent comme `ChangeAmounts` :
  choix conservateur, écrit au doc-comment). **Le journal est un attribut**, comme le libellé et les projets : la
  conception (§ 7.1) ne le nomme pas parmi les attributs modifiables sous gel des montants, et `is_no_op_change` le
  compare à part des montants ; changer l'écriture de journal ne touche ni compte, ni montant, ni date, mais déplace
  l'écriture d'un total à l'autre du rapport « Journal ». Choix inscrit au registre (C-1b-8, alternative écartée : le
  journal compte comme un montant ; question produit Q2) ; le gel complet le refuse comme tout `PUT`. ⚠️ DRY : `is_no_op_change` (`journal_entries.rs`) compare déjà ces
  champs ; la comparaison « montants » ne s'écrit qu'une fois — `is_no_op_change` = « `classify_update` rend
  `ChangeAttributes` » **et** journal, libellé et projets identiques —, sur une vue des lignes propre à `kesh-core`
  (le dépôt la construit depuis `JournalEntryLine` et `NewJournalEntryLine`) ;
- tests unitaires de la table complète (deux niveaux × quatre gestes × date avant, à, après la borne ; deux comptes
  gelés à des niveaux différents ; classification de chaque champ qui change, journal compris).

Ce module est **le seul** endroit où se décide qu'un gel de compte refuse un geste ; 88-2 l'étend en fonction
unique de tous les gels (ne pas dupliquer sa logique dans les dépôts). **Reprise par 88-2** (orchestrateur, report de la
validation P1 de 88-2) : `EntryGesture` et `refuses` y sont remplacés par `Gesture` et `verdict_of` ; les entrées
du registre de l'inventaire (AC-10) qui citent une fonction de garde de cette story seront mises à jour par 88-2.

### Refus

**AC-2 — Erreur.** `DbError::AccountFrozen { account_id, account_number, level, frozen_through, attempted }`
(`crates/kesh-db/src/errors.rs`, code `ACCOUNT_FROZEN` à la table de `DbError::error_code()`) → `409 ACCOUNT_FROZEN`
(`crates/kesh-api/src/errors.rs` ; ⚠️ `PERIOD_LOCKED` y est un `400` : ne pas recopier son statut), `details` = `{
"accountId", "accountNumber", "level": "full" | "amounts", "frozenThrough": "AAAA-MM-JJ", "attempted":
"AAAA-MM-JJ" }`, message traduit dans les quatre locales (« Le compte 1020 est gelé jusqu'au 31.12.2026 … »), qui
dit le niveau (gel complet : l'écriture est en lecture seule ; gel des montants : seuls les attributs restent
modifiables) — deux messages, ou une variante Fluent sur `level`. Aucun
texte français dans l'erreur `DbError` (code + détails seulement ; le texte de repli de `kesh-api/src/errors.rs` suit
le patron de `PERIOD_LOCKED` : dates en forme suisse, repli égal à la valeur fr-CH de la clé **et inscrit à la table
fermée G9** de `kesh-api/tests/textes_coherents.rs`, `les_replis_rust_suivent_le_catalogue`, entrée `errors.rs`, comme
`journal-entries-period-locked` — chaque clé du message, avec ses paramètres). `attempted` est la date de l'état gelé : la date de l'écriture à la création et à la
suppression ; au `PUT`, l'ancienne date si c'est l'état « avant » qui refuse, la nouvelle sinon (AC-5). **Un seul
constructeur** (DRY) : une fonction de dépôt unique (p. ex. `freeze_refusal(FrozenBy, attempted) -> DbError`, à côté de
la lecture de l'AC-3) construit `DbError::AccountFrozen` ; les cinq écrivains (création, modification, suppression,
lettrage, réaffectation) l'appellent, aucun ne l'écrit à la main.

**AC-3 — Lecture des bornes, sous verrou partagé.** Une **seule** fonction de dépôt (DRY), p. ex.
`accounts::freeze_bounds_in_tx(tx, company_id, account_ids)`, lit `number`, `frozen_full_through` et
`frozen_amounts_through` des comptes donnés **avec `LOCK IN SHARE MODE`** (⛔ pas `FOR SHARE`, refusé par MariaDB
10.11 — doc de `validate_lines_accounts_in_tx`), dans la transaction du geste, **scopée par `company_id`**
(`WHERE company_id = ? AND id IN (…)`) : un compte d'une autre société n'y a pas de borne et ne livre jamais son
numéro (KF-002 — sans ce filtre, le gel complet, jugé **avant** le contrôle d'appartenance de l'étape 2 à la
création, nommerait le compte d'une autre société). La pose et la levée (88-1a) prennent le compte `FOR UPDATE`,
si bien qu'un gel et un geste sur le même compte se sérialisent — pas de fenêtre, à la différence du verrou de
période. `validate_lines_accounts_in_tx` n'est **pas** étendue (son rang, l'étape 2 de la création, vient après le
rang du gel complet). Comptes lus, par geste : création — les comptes des lignes ; `PUT` — l'union des comptes des
lignes anciennes (`before_lines`, étape 6-bis) et nouvelles, en un appel ; suppression — les comptes des lignes de
l'écriture ; lettrage et réaffectation — les comptes de **toutes** les lignes des écritures concernées (et non des
seules lignes du groupe, qui sont toutes sur un même compte : le gel peut venir d'un autre compte de l'écriture), ces
lignes lues sous le verrou d'écriture que le geste tient déjà. **Deux modes de lecture, une seule fonction** : la
fonction prend le mode de lecture en paramètre (verrouillante, `LOCK IN SHARE MODE`, pour les gestes ; **non
verrouillante** pour la lecture détaillée du lettrage, `find_group_detail`, qui n'ouvre aucune transaction d'écriture —
même patron que `lettering_guard(…, Lecture::Verrouillante | Lecture::Conseil)`, `journal_entries.rs` ; le paramètre
est cette même énumération `Lecture`, aujourd'hui privée au module `journal_entries` (`enum Lecture`, sans `pub`),
**rendue `pub(crate)` à sa place** dès cette story (sans la déplacer : 88-2 la désigne ainsi) — non une seconde
énumération ; 88-2, AC-2 (b), s'appuie sur ce même type. ⚠️ Le doc-comment de `Lecture::Verrouillante` dit
aujourd'hui `FOR UPDATE` (le lettrage) : il est réécrit — « lecture verrouillante, dont le verrou est celui de
l'appelant (`FOR UPDATE` pour les lignes du lettrage, `LOCK IN SHARE MODE` pour les bornes d'un compte) » —, et la
fonction des bornes fait le `match` sur `Verrouillante` / `Conseil` pour choisir sa clause ; la phrase « Privé au
module … ses trois appelants sont ici » du doc-comment de `Lecture` devient fausse et est réécrite — visible du crate,
appelants dans `journal_entries` et `accounts`) : le refus
du geste et la prédiction de la lecture lisent les mêmes bornes par le même code. **Liste vide** : la fonction rend un résultat vide **sans requête** pour une liste de comptes vide
(`IN ()` est une erreur de syntaxe, et la lecture de la création précède le refus d'une écriture sans ligne, étape 2,
`DbError::Invariant`, qui garde son rang). **Aucune lecture de bornes en mode
`System`** du lettrage (AC-7) : elle n'y servirait à rien et ajouterait un verrou partagé sur des chemins — règlement,
contre-passation — qui tiennent déjà un compte `FOR UPDATE` puis l'exercice.

**AC-4 — Création** (`create_in_tx_inner`, par où passent toutes les créations : saisie, documents, règlements,
rapprochements, prestataires, réévaluation, ouverture, conversion, contre-passation) : une ligne sur un compte gelé
(l'un ou l'autre niveau) à la date de l'écriture → `AccountFrozen`, au rang de l'AC-5 bis. Les bornes des comptes des
lignes se lisent donc **après** le verrou de l'exercice (étape 1) et **avant** l'évaluation du verrou de période
(étape 1-bis), par la fonction de l'AC-3, distincte de `validate_lines_accounts_in_tx` (ordre des verrous inchangé :
exercice, puis comptes en partagé ; **la lecture se fait en tête, le refus se juge à son rang** — gel complet entre
`DateOutsideFiscalYear` (fin du bloc de l'étape 1-a) et l'étape 1-bis, gel des montants juste après elle —, comme la
borne de période, lue à l'étape 0-bis et évaluée à l'étape 1-bis) ; un compte inconnu **ou d'une autre société** n'y a pas de borne, son refus reste
celui de l'étape 2 (un compte archivé de la société, gelé, rend en revanche `ACCOUNT_FROZEN` avant
`INACTIVE_OR_INVALID_ACCOUNTS` : conséquence assumée du rang, testée). Une contre-passation datée après la borne passe (sa date est
celle de la contre-passation) ; datée au plus la borne, elle est refusée comme toute création.
**Selon la datation** (`ReversalDating` / `CancellationDating`, `journal_entries.rs`) : `/reverse` est datée **du jour**
(`Today`) et `/reverse-at-next-fiscal-year-start` du premier jour de l'exercice suivant — elles passent dès que cette
date dépasse la borne ; les annulations depuis la fiche (règlement ou solde client, paiement fournisseur, facture
fournisseur), l'annulation d'un règlement groupé (`grouped_settlements::cancel_in_tx` et sa variante fournisseur) et
le dé-rapprochement sont datées de **l'écriture d'origine** (`OriginDate`, Story 63-1 et 53-6a ; liste à recontrôler à
l'étape 0 par `grep -rn "CancellationDating::OriginDate" crates/kesh-db/src crates/kesh-api/src`) :
l'origine étant gelée à la borne ou en deçà, leur contre-passation l'est aussi et elles sont **refusées**
(`ACCOUNT_FROZEN`), exactement comme `PERIOD_LOCKED` les refuse sous la borne des livres — la levée du gel (88-1a)
précède alors l'annulation. Ce refus n'est annoncé par aucune lecture (`cancelBlockedBy`, AC-9 bis). **Position de la
lecture des bornes** : juste après le verrou de l'exercice (étape 1), **avant** la lecture ordinaire de la borne des
livres (étape 0-bis) ; étant une lecture verrouillante, elle ne fait pas naître l'instantané `REPEATABLE READ`, que
l'étape 0-bis continue de faire naître après l'attente de l'exercice (comme l'exige son doc-comment).

**AC-5 — Modification** (`update_in_tx`) : l'écriture **avant** (date ancienne, comptes anciens) et **après** (date
nouvelle, comptes nouveaux) sont évaluées ; le geste est classé par `classify_update` ; refus si l'un des deux états
est gelé à un niveau qui refuse ce geste. En particulier : gel complet avant → tout `PUT` refusé, identique compris ; gel des
montants → seul un `PUT` qui ne change que le journal, le libellé ou les projets passe ; déplacer une écriture
**dans** la période gelée d'un compte (nouvelle date ≤ borne) ou y **ajouter** une ligne sur un compte gelé →
refusé. Rang : celui de l'AC-5 bis, autour du verrou de période (étape 7), **avant** la marque de lettrage (étape 7-bis,
qui doit rester le dernier refus — C126) ; à chaque niveau, l'état « avant » se juge avant l'état « après » (comme
l'ancienne date avant la nouvelle à l'étape 7). Les bornes se lisent après l'étape 6-bis (`before_lines`) et avant
l'étape 7. `classify_update` s'applique aux lignes **après** le contrôle central des lignes en devise (étape 6-bis,
`controler_lignes`, qui résout la provenance des cours dans `updated.lines`), comme `is_no_op_change` — jamais sur le
corps brut de la requête. Le court-circuit no-op (étape 8) ne change pas : un `PUT` identique sur une écriture gelée
complètement est **refusé** (lecture seule veut dire lecture seule, et le doc-comment de `update` le dit déjà des
gels : « un `PUT` identique sur une écriture gelée rend le refus ») ; sous gel des montants seul, il reste un no-op
(`classify_update` rend `ChangeAttributes`) — registre C-1b-2, testé.

**AC-5 bis — Rang du gel parmi les refus.** Dans les trois écrivains (création, modification, suppression), le gel
de compte se place **au rang du verrou de période** : le gel **complet** juste **avant** `PeriodLocked`, le gel **des
montants** juste **après** — classement de 88-2 (« le plus strict l'emporte » : le gel complet refuse tout, attributs
compris, et se lève comme le verrou ; le verrou de période admet les attributs avec accusé ; le gel des montants les
admet sans accusé). Aucun autre refus ne change de rang ; les tests de précédence existants restent verts sans
modification de leurs assertions ; un test par écrivain fixe l'ordre complet : gel complet, **puis** verrou de
période, **puis** gel des montants (une écriture sous les trois rend `ACCOUNT_FROZEN` niveau `full` ; sous verrou et
gel des montants, `PERIOD_LOCKED`). Au `PUT`, le rang vaut **sur les deux états** : chaque niveau se juge sur l'état
« avant » puis « après » avant de passer au niveau suivant — test : une ancienne date sous le verrou de période et un
état « après » sous gel complet rendent `ACCOUNT_FROZEN` niveau `full`, `attempted` = nouvelle date (même exemple que
88-2, AC-1 bis). Les doc-comments qui écrivent l'ordre des refus reçoivent le rang : « # Ordre des refus » de
`update` et de la suppression (`journal_entries.rs`, lignes 1979 et 2340 à la rédaction), la précédence écrite au
commentaire de l'étape 1-a de `create_in_tx_inner`, et les précédences recopiées dans `kesh-db/src/errors.rs`
(`UnvalidationBlocker`, `SupplierUnvalidationBlocker` : « les refus de `delete_in_tx` … `PERIOD_LOCKED`,
`ENTRY_LETTERED` »).

**AC-6 — Suppression** (`delete_in_tx`, par la route et par la dévalidation d'une facture) : écriture gelée (l'un ou
l'autre niveau) → `AccountFrozen`, au rang de l'AC-5 bis autour du verrou de période (étape 3-quater), avant la marque
de lettrage (étape 3-quinquies), **quel que soit `enforce_ownership`** (la garde vit dans `delete_in_tx`, non chez
l'appelant — même règle que le drapeau, doc de `delete_in_tx`). Toute suppression de pièce qui passe par
`delete_in_tx` en hérite. Appelants relevés à la rédaction (à recontrôler à l'étape 0) : `delete_by_id` (la route,
`true`), `invoices::unvalidate` (`invoices.rs`, `false`), `supplier_invoices::unvalidate_in_tx`
(`supplier_invoices.rs`, deux appels `false` : la contre-passation, puis l'achat). **Lecture des comptes** : `delete_in_tx`
ne lit les lignes qu'à l'étape 4 (`lines_of_entry_sql()`, après la marque de lettrage) ; la garde du gel, placée avant
l'étape 3-quater, a besoin des comptes plus tôt. Une **seule** lecture des lignes (DRY), déplacée juste avant la garde
du gel complet (après 3-ter, l'écriture étant tenue `FOR UPDATE`, donc ses lignes stables), sert à la fois la garde et
l'instantané de l'étape 4 ; la marque de lettrage (3-quinquies) garde sa lecture verrouillante propre.

**AC-7 — Lettrage** (`letterings::create_group_inner`, `dissolve_group_inner`) : en mode **manuel**, une ligne du
groupe dont l'écriture est gelée **complètement** → `AccountFrozen` (le gel des montants n'empêche pas le lettrage).
En mode **système** (synchronisation d'une pièce, contre-passation : `Mode::System`), **aucun refus par le gel** : ces
lettrages accompagnent un geste déjà jugé (la contre-passation, permise après la borne ; le règlement, daté de son
jour), et les refuser rendrait impossible de régler une facture dont la créance est gelée, ou de contre-passer une
écriture gelée **par `/reverse` ou `/reverse-at-next-fiscal-year-start`** — ce que la conception permet expressément ;
les annulations depuis la fiche et le dé-rapprochement, datés de l'origine, restent refusés par la création de leur
contre-passation (AC-4) avant tout lettrage : l'exemption ne les rend pas permises, elle ne vaut que pour les gestes
que la création laisse passer. Choix au registre (C-1b-1), avec cet argument ; question produit Q1.

**Rang, en mode manuel.** Création (`create_group_inner`) : rang **4 ter**, juste après la règle des périodes (rang 4
bis, `LetteringAllLinesInClosedPeriods`) et avant la pièce (rang 5) ; dissolution (`dissolve_group_inner`) : après le
refus 3 (règle des périodes), dernier refus avant `Allowed`. Pour la dissolution, le refus entre dans la fonction
d'ordre partagée `manual_dissolution_step` (un fait de plus, `any_frozen: Option<bool>`, demandé après la période — la fonction pure change de signature, ses
appelants et ses tests de table suivent ; une étape neuve de `DissolutionStep` qui demande ce fait, sur le patron de
`NeedOwnership` et `NeedPeriod`, pour garder l'évaluation paresseuse ; une variante de `ManualDissolutionBlocker`, dont
le code est celui d'`ACCOUNT_FROZEN`, lu par `ManualDissolutionBlocker::code()` sur une variante de remplissage de
`DbError::AccountFrozen`, comme `LineOwnedByDocument` — d'où la ligne `ACCOUNT_FROZEN` de `DbError::error_code()`,
`errors.rs`, écrite à l'AC-2 ; la variante ne porte aucune donnée (`Copy`) : la dissolution garde le `FrozenBy` lu à
l'étape neuve, sur le patron de `refus_proprietaire`, et construit le refus par `freeze_refusal` quand l'étape rend ce
motif, jamais depuis la variante), pour que la lecture détaillée (`find_group_detail`, `manualDissolutionBlockedBy`) et le
geste ne divergent pas — c'est la raison d'être de cette fonction (Story 15-1c-0, AC15) ; la valeur neuve de
`manualDissolutionBlockedBy` est additive (`docs/api-external.md`) — et l'écran la lit (AC-13, lettrage). La prédiction `manually_letterable` de la vue des
postes ouverts (`letterings/open_items.rs`) n'est **pas** étendue : angle mort écrit au Change Log, issue à ouvrir
(« À reporter » du registre). Rangs et nouvelle étape écrits aux doc-comments des deux fonctions ; un test de
précédence par geste.

**AC-8 — Réaffectation analytique** (`project_reassignment::reassign_invoice`, Story 36-16a — seul geste de ce patron
présent au code à la rédaction ; les Stories 36-16b et 36-16c n'y sont pas) : une écriture de l'ensemble qui
changerait (`entries_that_change`) gelée **complètement** → `AccountFrozen`, avant tout `UPDATE`. Rang : après le
calcul de l'exposition (étape 6, exercices verrouillés) et **avant** son refus (`refuse_if_exposed`, étape 7) — un
refus que l'accusé ne lève pas parle avant celui qu'il lève, et c'est le classement de 88-2 (`Refused` l'emporte sur
`NeedsAcknowledgement`), qui ne devra donc pas déplacer ce rang ; écrit dans la liste « Ordre des verrous et des
refus » du doc-comment du module. La garde est une fonction **générique** du module (sur `changing`), pour que les
gestes futurs du patron en héritent. Le gel des montants ne l'empêche pas. Les comptes des lignes : `LockedLine` ne
porte aujourd'hui que `id`, `entry_id` et `project_id` (`lock_entries_and_lines_in_tx`, `SELECT id, entry_id,
project_id FROM journal_entry_lines … FOR UPDATE`) ; `account_id` s'ajoute à cette liste de colonnes (mêmes lignes,
même verrou), plutôt qu'une seconde lecture des lignes.

**AC-9 — Lots.** Tout site de production de `kesh-api/src` **et de `kesh-db/src`** qui porte un bras dédié à
`DbError::PeriodLocked` pour le convertir en refus **par proposition** (`failed[]` en `200`, § *Pattern batch* de
`CLAUDE.md`) ou en refus de domaine (p. ex. `grouped_settlements.rs`, qui convertit `DbError::PeriodLocked` en
`GroupRefusal::PeriodLocked`, traduit ensuite par `reconciliation_group.rs` avec son rang numéroté) reçoit un bras
`AccountFrozen` symétrique, code `ACCOUNT_FROZEN`, mêmes `details` qu'en AC-2 (variante de domaine neuve s'il le faut,
rang ajouté à la table des rangs et à ses tests). Inventaire par
`grep -rn "PeriodLocked" crates/kesh-api/src crates/kesh-db/src` (sans le préfixe `DbError::`, pour voir aussi les
conversions de domaine), hors tests, chaque site cité au Change Log avec son traitement — y compris ceux qui ne sont
pas des lots (réponse d'erreur, prédictions de l'AC-9 bis) et sont classés comme tels. Aucun `AccountFrozen` d'une
proposition n'escalade en erreur HTTP de la requête.

**AC-9 bis — Prédictions de lecture.** Plusieurs lectures **annoncent** un refus que le geste rendra (`*Blocker` de
`kesh-db/src/errors.rs` portant une variante `PeriodLocked` : `ModificationBlocker`, `SettlementCancelBlocker` ;
`blockers[]` de l'aperçu de réévaluation, `fx_revaluation.rs` ; `manualDissolutionBlockedBy`, AC-7 ; et le verdict
de datation `ReversalDateVerdict::PeriodLocked` que lit la queue commune des annulations, `settlement_cancellation.rs`,
qui ne connaît pas le gel). Inventaire clos par le même grep, **complété** d'un second, car les prédictions du
lettrage ne nomment pas `PeriodLocked` : `grep -rn "AllLinesInClosedPeriods\|manually_letterable"
crates/kesh-api/src crates/kesh-db/src` (hors tests ; il rend `manual_dissolution_step`, `manually_letterable` de
`letterings/open_items.rs` et sa recopie MCP `lettrable_a_la_main`, `mcp/outils/postes_ouverts.rs`) ; pour chacune : `modification_blocker` → **88-2** (AC-6 de sa fiche), rien ici ;
`manual_dissolution_step` → étendue ici (AC-7) ; les autres → **angle mort écrit** au Change Log (« la lecture
n'annonce pas `ACCOUNT_FROZEN`, le geste le rend au clic »), une issue à ouvrir par prédiction (« À reporter » du
registre). Le geste reste la seule autorité : aucune prédiction n'autorise.

### Inventaire clos des écrivains

**AC-10 — Test `crates/kesh-api/tests/journal_frozen_inventory.rs`**, sur le patron de
`bank_account_closed_inventory.rs` (module partagé `kesh-db/tests/lexique/mod.rs`) : il lit les sources de production
de `crates/kesh-db/src/` et `crates/kesh-api/src/` hors blocs `#[cfg(test)]` et hors commentaires, extrait tout
littéral qui porte `INSERT [IGNORE] INTO`, `REPLACE INTO`, `UPDATE` ou `DELETE FROM` visant `journal_entries` ou
`journal_entry_lines`, le rattache à sa fonction englobante, et exige que chaque couple `(fichier, fonction)` figure au
registre avec un statut **et une raison non vide** — diff dans les deux sens (site neuf non classé : rouge, en le
nommant ; entrée sans site : rouge). Le nom de table se reconnaît au mot entier (`journal_entry_number_sequences`,
qui commence comme `journal_entr…`, n'est pas visé). La clé est le couple `(fichier, fonction)` : les fonctions homonymes `insert_lines` de `invoices.rs` et de
`supplier_invoices.rs` écrivent d'autres tables et ne sont pas visées. Statuts : `Gardee(<fonction de garde et AC>)`,
`GardeeParAppelants(<appelants>)`, `Exception(<raison>)`. Sites relevés à la rédaction (à confirmer au code) :
`journal_entries.rs` — `insert_lines` (gardée par ses deux seuls appelants, `create_in_tx_inner` et
`update_in_tx`), `create_in_tx_inner`, `update_in_tx`, `delete_in_tx`, `delete_all_by_company` (exception : démontage
des tests ; fonction `pub`, **aucun appelant de production** à la rédaction — recontrôler à l'étape 0 par
`grep -rn "delete_all_by_company(" crates --include=*.rs` hors `tests/` et hors blocs de test — : la raison de
l'exception le dit, et un appelant de production futur est un contournement du gel que seule la revue verrait ; le
doc-comment du test l'écrit parmi ses angles morts) ; `letterings.rs` — `create_group_inner`, `dissolve_group_inner` ;
`project_reassignment.rs` — `reassign_lines_in_tx` (ses deux `UPDATE`, lignes et `version`) : fonction **publique**
qui n'a pas de garde propre — la garde de l'AC-8 vit chez son seul appelant, `reassign_invoice` (ligne 517 à la
rédaction) —, d'où le statut `GardeeParAppelants(reassign_invoice)` et l'inventaire par appelant (c) ci-dessous.

**Inventaires par appelant** (sur le patron du second inventaire de `bank_account_closed_inventory.rs`), diff dans
les deux sens, chaque appel hors tests avec sa raison : (a) les appelants de `insert_lines` **de `journal_entries.rs`**
(deux à la rédaction, lignes 864 et 2242, hors le test) ; (b) les sites qui
**construisent** `letterings::Mode::System` — le motif cherché est la construction `Mode::System {` hors des
filtrages de `match` (`create_group_inner` et `dissolve_group_inner` portent chacune un bras `Mode::System { … }` qui
**consomme** le mode, `letterings.rs` lignes 1176 et 1398 : ils ne sont pas des sites, et un extracteur naïf les
compterait) — le lettrage système **n'est pas** jugé par le gel (AC-7), c'est donc un
drapeau de contournement, et un futur appelant l'obtiendrait sans que rien ne rougisse ; relevés à la rédaction :
`sync_document_in_tx` et `dissolve_document_in_tx` (`letterings.rs`), `supplier_invoices.rs` (repassage en
brouillon), `reverse_in_tx_inner` (`journal_entries.rs`), chacun avec le geste déjà jugé qu'il accompagne ; (c) les
appelants de `project_reassignment::reassign_lines_in_tx` (un à la rédaction, `reassign_invoice`) — une fonction
publique qu'un futur geste du patron (36-16b, 36-16c) appellerait sans la garde de l'AC-8, sans que rien ne rougisse ;
chaque appelant doit appeler la garde générique de l'AC-8 avant elle, raison écrite au registre.

Le doc-comment du test écrit ses **angles morts**, comme son patron : nom de table non littéral (la restauration
d'installation, `backup.rs` ; la remise à zéro de la démo, `kesh-seed`, de plus hors des deux crates) ; SQL hors des
deux crates lues, dont le **rejeu post-restauration** (fichiers SQL chargés par `include_str!` dans `post_restore.rs`) —
aucun rejeu de production n'écrit aujourd'hui `journal_entries` ni `journal_entry_lines` : le registre
`POST_RESTORE_BACKFILLS` ne porte que `20261106000001`, qui lit `journal_entries` sans l'écrire ; le backfill du
lettrage `20261010000001` (qui écrit `journal_entry_lines.lettering_key`) n'est plus qu'au registre
`RETIRED_BACKFILLS`, réservé aux tests, et `20261010000002` est exemptée (`EXEMPT_MIGRATIONS`), jamais rejouée ; un
backfill futur qui écrirait ces tables échapperait au test, d'où l'angle mort écrit — ; requête assemblée de plusieurs
littéraux ; appel par chemin importé. Il écrit aussi pourquoi les **écritures par clé étrangère** n'y sont pas : la
seule action référentielle qui écrit `journal_entry_lines` est `fk_jel_entry … ON DELETE CASCADE`, déclenchée par une
suppression de `journal_entries` que l'inventaire tient déjà (`delete_in_tx`, `delete_all_by_company`) ; `fk_jel_account`
et `fk_jel_project` n'ont ni `ON DELETE SET NULL` ni `ON UPDATE CASCADE`, et aucune clé étrangère vers
`journal_entries` n'est en cascade depuis `companies` ou `fiscal_years` (schéma de test, à recontrôler à l'étape 0) —
une action référentielle neuve sur ces tables échapperait au test.

### Tests

**AC-11 — Tests de dépôt** (fichier neuf `crates/kesh-db/tests/account_freezes_refusals.rs`) : pour chaque geste des
AC-4 à AC-8, un test **refusé** (complet et montants, selon la table de l'AC-1) qui vérifie que **rien n'est écrit**
(lignes, en-tête, version, audit) et un test **permis** à la même borne (date du lendemain, autre compte, gel des
montants pour un attribut) ; la contre-passation datée après la borne d'une écriture gelée complètement (`Today`), **et son
lettrage système** ; **par contraste**, l'annulation d'un règlement client et le dé-rapprochement (datés de
l'origine) dont l'écriture d'origine est gelée à la borne : `ACCOUNT_FROZEN`, rien d'écrit ; le règlement d'une facture dont la ligne de créance est gelée complètement (lettrage système
permis) ; la sérialisation : une pose de gel concurrente d'une création sur le même compte (deux connexions) — l'une
attend l'autre, et le résultat est cohérent (création refusée si la pose a commité avant, ou pose après une création
commitée). 

**AC-12 — Tests de l'API** : le `409 ACCOUNT_FROZEN` et ses `details` traversent la frontière HTTP pour
`POST /journal-entries`, `PUT`, `DELETE`, `POST /letterings`, `DELETE /letterings/{key}`, la réaffectation d'une
facture (`POST /invoices/{id}/reassign-project`), et **`POST /journal-entries/{id}/reverse` permis** d'une écriture
gelée dont le jour dépasse la borne (par contraste avec une annulation depuis la fiche, refusée), par session et par clé d'API `read-write` (le gel vaut pour tout
acteur, Administrateur compris : seule la levée lui est réservée) ; un lot de rapprochement
(`POST /reconciliation/accept`) rend `ACCOUNT_FROZEN` dans `failed[]` en `200`, et un règlement groupé le rend par son
refus de groupe (AC-9).

**AC-13 — Frontend.** Inventaire des sites de production qui traitent `PERIOD_LOCKED` par son code :
`grep -rln "PERIOD_LOCKED" frontend/src` hors `*.test.ts` (quatorze fichiers relevés à la rédaction, dont
`journal-entries/form-helpers.ts`, `JournalEntryForm.svelte`, `blocker-messages.ts` (prédiction : 88-2),
`reconciliation/failed-proposal-label.ts`, `reconciliation/reconciliation-cancel.ts`,
`shared/utils/settlement-cancel-blocked.ts`, `supplier-invoices/invoice-cancel.ts`,
`supplier-invoices/supplier-invoice-unvalidate.ts` et trois pages `[id]/+page.svelte`) ; chacun reçoit
`ACCOUNT_FROZEN` (compte et borne en forme suisse) **ou** est cité au Change Log comme retombant sur le message du
serveur, déjà traduit, ou comme relevant de 88-2. La table de libellés des refus par proposition,
`failed-proposal-label.ts`, reçoit le code. `provider/provider-labels.ts` **n'est pas touché** : il ne traduit que ses
codes propres (`PROVIDER_COMMON_FAILED_CODES`) et délègue tous les autres à `failedProposalLabel` (DRY : ne pas y
recopier `ACCOUNT_FROZEN`) ; c'est son test, `provider-labels.test.ts`, qui suit — la liste des fonctions que
`provider_accept.rs` importe de `reconciliation.rs` (sept à la rédaction, huit si la fonction du refus par proposition
d'`ACCOUNT_FROZEN` y est importée) et la liste `CODES_MOTEUR`. Les **décomptes de codes** écrits et testés se
recomptent depuis la source.
**Lettrage** *(ajouté à la validation P5 : le grep de `PERIOD_LOCKED` ne trouve pas ces sites, les refus du lettrage
ne le nomment pas)* — la valeur neuve de `manualDissolutionBlockedBy` (AC-7) est lue par l'écran des postes ouverts :
le type `ManualDissolutionBlocker` (`open-items/open-items.types.ts`, union fermée de trois codes) la reçoit, et
`dissolutionBlockerLabel` (`open-items/open-items-labels.ts`, `switch` exhaustif dont la branche `default` rend `''`)
lui donne son texte — sans quoi `LetteringGroupPanel.svelte` masquerait *Délettrer* sous une explication vide. Le
texte est générique (la prévision ne porte que le code, ni compte ni borne) et, comme les trois autres, celui d'une
clé du serveur ou d'une clé propre déclarée ; test Vitest de la table. Les refus du `POST` et du `DELETE` du lettrage
(`OpenItemsScreen.svelte`, `isStaleRefusal` : tout `409` recharge la liste) retombent sur le message du serveur, à citer
au Change Log. La prévision de l'écran `letterBlocker` (`open-items/open-items.ts`, recopie de `manually_letterable`)
n'annonce pas le gel : angle mort au Change Log, à joindre à l'issue de `manually_letterable` (AC-9 bis).
Textes dans les quatre catalogues, `npm run lint-i18n-ownership` vert, `sitesTotal` de `i18n-keys.test.ts` recompté.
Dans `editRefusalOutcome` (`journal-entries/form-helpers.ts`), `ACCOUNT_FROZEN` est classé **`stay`** : la saisie est
en cause (date ou compte déplacé dans la période gelée), le formulaire reste ouvert et le message du serveur
s'affiche ; recharger (`stale`) perdrait la saisie, et l'explication d'un gel survenu entre-temps est celle de 88-2.
Tests Vitest des sites modifiés. Un test E2E partiel : modifier une écriture d'un compte gelé dans la fiche d'écriture
→ le message s'affiche ; **capture** du message (état d'écran touché), thème clair, sous
`kesh-gate-logs/epic-tva/tva-8/captures/`.

### Documentation

**AC-14** — `docs/manual/fr/user-manual.tex`, sous-section « Geler un compte » (88-1a) : ce qui est refusé, à
quel niveau, la contre-passation permise, le lettrage et le règlement permis ; la phrase de 88-1a qui annonçait le
refus à venir est retirée. `docs/api-external.md` : `409 ACCOUNT_FROZEN` à la table des codes (§ 10), ses `details`,
les routes concernées (sections `PUT` et `DELETE` d'une écriture, lettrage, dévalidation d'une facture, annulation de
règlement et de facture fournisseur, réaffectation analytique ; **les deux tableaux de refus du lettrage** et la liste
ordonnée dont `manualDissolutionBlockedBy` suit l'ordre ; **les annulations datées de l'origine refusées sous gel** ;
**toute création** d'écriture, en un paragraphe sur le patron de celui de `LATER_FISCAL_YEAR_CLOSED` (« garde toutes
les écritures du journal … toute création », section du `PUT` d'une écriture) ; la liste des refus de la passation de
la réévaluation, qui nomme `400 PERIOD_LOCKED`, et ses `blockers[]`, qui n'annoncent pas le gel — AC-9 bis),
le refus par proposition des lots et le refus de groupe du règlement groupé, la valeur neuve de
`manualDissolutionBlockedBy` (AC-7) ; les prédictions qui ne l'annoncent pas (AC-9 bis) ; ⚠️ changement de contrat (un
geste qui réussissait est refusé, sur un compte gelé seulement). PDF non commité.
*(Report de la validation P2 de 88-1a, orchestrateur : `docs/manual/fr/admin-manual.tex`, section *Conformité
OLICo Art. 9* — ajouter le gel de compte à l'énumération de ce qui fige une écriture.)*

## Tasks / Subtasks

- [x] T0 — Relire les points renvoyés « à l'étape 0 » ; citer les lignes lues.
- [x] T1 — Tests rouges : unitaires (AC-1), dépôt (AC-11), API (AC-12), inventaire (AC-10), Vitest (AC-13).
- [x] T2 — Module pur (AC-1), erreur (AC-2), lecture des bornes (AC-3).
- [x] T3 — **Série 1** : gardes de création, modification et suppression (AC-4 à AC-6) ; lots (AC-9) ; frontend (AC-13).
- [x] T4 — **Série 2** : lettrage et réaffectation (AC-7, AC-8), écran du lettrage compris (AC-13, *Lettrage*) ;
  prédictions (AC-9 bis) ; inventaires (AC-10), qui ne
  passent au vert qu'ici (les écrivains du lettrage et de la réaffectation restent sans garde en fin de série 1).
- [x] T5 — Manuel, `api-external.md` (AC-14).
- [x] T6 — Gates au dernier commit de code : nextest complète, gate frontend, E2E partiel.

## Dev Notes

- Le rang des refus est documenté avec soin dans `journal_entries.rs` (« ne pas réordonner ») : insérer le gel aux
  rangs prescrits, sans déplacer les refus existants ; les tests de précédence existants restent verts **sans**
  modification de leurs assertions.
- La lecture `LOCK IN SHARE MODE` des comptes anciens d'un `PUT` ou d'une suppression se fait **après** le verrou de
  l'écriture (premier acte de la transaction, à ne pas devancer : voir la doc de `update`).
- Verrous neufs : le lettrage et la réaffectation prennent désormais des comptes en partagé **après** leurs
  exercices ; le `PUT` y ajoute les comptes de ses lignes **anciennes** (l'étape 6 ne verrouillait que les nouvelles), et
  `delete_in_tx`, qui ne prenait aucun compte, prend ceux de l'écriture après son verrou d'écriture et d'exercice (étape
  2) — routes rejouées relevées : `DELETE /journal-entries/{id}` (`retry_on_deadlock("journal_entries::delete", …)`,
  `routes/journal_entries.rs` ligne 1235), dévalidation d'une facture (`routes/invoices.rs` ligne 1046), repassage en
  brouillon d'une facture fournisseur (`routes/supplier_invoices.rs` ligne 947) (cycle hérité exercice ↔ compte avec le règlement client et le complément 25-7, qui
  tiennent un compte `FOR UPDATE` puis l'exercice). Vérifier que leurs routes sont rejouées (`retry_on_deadlock`,
  routes `Rejouee`) et l'écrire à « Ordre des verrous » des doc-comments touchés. *(Relevé à la validation P2 : les
routes du lettrage sont enveloppées par `retry_on_deadlock` — `routes/letterings.rs` lignes 215 et 275 — et la
réaffectation aussi, `routes/invoices.rs` ligne 1484 ; reste à confirmer à l'étape 0 qu'aucun autre appelant de
`create_in_tx_inner`, `update_in_tx` ou `delete_in_tx` n'est sans rejeu.)* La pose et la levée (88-1a) ne
  prennent que le compte, mais leur verrou exclusif en attente peut fermer un cycle avec un écrivain qui lit plusieurs
  comptes en partagé : elles sont rejouées (`retry_app_on_deadlock`, report de la validation P3 de 88-1a), et la
  lecture des bornes se fait **dans l'ordre des `id`** (`ORDER BY id`, comme `check_fx_accounts_in_tx`) pour réduire
  ces cycles.
- **`docs/MULTI-TENANT-SCOPING-PATTERNS.md`, Pattern 5 (« Where This Applies »)** : le registre des ordres de verrous
  est lui aussi écrit hors du code, et la story en rend plusieurs phrases fausses. À mettre à jour dans cette story :
  les lignes du tableau du `PUT` et du `DELETE /journal-entries/{id}`, de `POST` / `DELETE /letterings` (comptes en
  partagé, par `id`, ajoutés après les exercices), la puce du `PUT` (comptes des lignes **anciennes** et nouvelles), la
  puce du `DELETE` (« It takes neither the `companies` sentinel, nor a project, nor an account » — elle prend désormais
  les comptes de l'écriture en partagé, après son verrou d'écriture et d'exercice), la puce des lettrages, et une
  ligne pour la réaffectation analytique si elle est absente (`grep -n "reassign_invoice\|reassign-project\|project_reassignment"
  docs/MULTI-TENANT-SCOPING-PATTERNS.md` n'en rend aucune à la rédaction). Anglais, comme le fichier.
- Ne pas confondre avec `DbError::AccountsNotPostable`, `InactiveOrInvalidAccounts` ni la garde du compte miroir
  (Story 47-1), qui refusent un compte, non une date.
- L'epic TVA-1 (1.4) touche aussi `journal_entries.rs` (colonnes de TVA sur la ligne) : conflit attendu à
  l'intégration ; la comparaison de `classify_update` devra alors inclure les attributs de TVA **comme attributs**
  (ils ne changent pas le geste en `ChangeAmounts`) — note pour l'intégration, au registre.

## Notes de version

- **Ajouté** — Un compte gelé refuse, jusqu'à sa borne, la création, la modification et la suppression des écritures
  qui le touchent (gel complet : aussi le lettrage manuel et la réaffectation analytique) ; la contre-passation datée
  après la borne, et le lettrage qu'elle ou un règlement entraîne, restent permis. L'annulation d'un règlement (groupé
  compris) ou d'une facture fournisseur et le dé-rapprochement, datés de l'écriture d'origine, sont refusés tant que cette écriture est
  gelée : lever le gel d'abord.
- ⚠️ **Contrat de l'API** : `409 ACCOUNT_FROZEN` (`details.accountId`, `accountNumber`, `level`, `frozenThrough`,
  `attempted`) sur un geste qui réussissait, pour un compte gelé seulement ; dans `failed[]` pour les lots.

## Change Log

- 2026-12-03 — Fiche écrite (orchestrateur).
- 2026-12-03 — **Validation P1 (modèle A)**, revue adversariale complète (conception, code, `CLAUDE.md`, fiches
  sœurs). Décompte avant remédiation : **0 CRITICAL, 1 HIGH, 8 MEDIUM, 13 LOW**. Remédié dans la fiche : H1 lecture
  des bornes scopée par société (AC-3, AC-4) ; M1 contradiction AC-3/AC-4 sur le lieu de la lecture à la création
  (fonction unique dédiée, `validate_lines_accounts_in_tx` non étendue) ; M2 lettrage et réaffectation : comptes de
  toutes les lignes des écritures (AC-3) ; M3 rang du lettrage manuel et prédiction de la dissolution par
  `manual_dissolution_step` (AC-7) ; M4 rang de la réaffectation avant `refuse_if_exposed`, aligné sur 88-2 (AC-8) ;
  M5 inventaire des lots étendu à `kesh-db` (`grouped_settlements.rs`) et aux conversions de domaine (AC-9) ; M6
  prédictions de lecture inventoriées (AC-9 bis) ; M7 inventaires par appelant (`insert_lines`, `Mode::System`) et
  sites relevés (AC-10) ; M8 frontend : quatorze sites et tables de codes comptées, au lieu d'un site unique (AC-13).
  LOW, tous remédiés : ordre du test de l'AC-5 bis ; `C-1b-k` → `C-1b-1` ; 36-16b et 36-16c absentes du code ;
  `attempted` au `PUT` ; ordre des numéros de compte ; capture exigée ; `DELETE /letterings/{key}` et clé d'API à
  l'AC-12 ; mot entier au détecteur (`journal_entry_number_sequences`) ; rejeu post-restauration nommé ; DRY
  `classify_update` / `is_no_op_change` ; appelants de `delete_in_tx` cités ; i18n (`sitesTotal`, propriété des
  clés) ; verrous neufs (Dev Notes). Changements proposés au registre : rapport de passe, section « À reporter ».
- 2026-12-03 — **Validation P2 (modèle B)**, revue adversariale complète, remédiations de la P1 relues contre le code.
  Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 9 LOW**. Remédié dans la fiche : M1 les annulations
  datées de l'origine (`OriginDate`) sont refusées sous gel, seules `/reverse` et `/reverse-at-next-fiscal-year-start`
  passent — AC-4, AC-7 (portée de l'exemption), AC-11, AC-12, Notes de version ; M2 la lecture des bornes prend un mode
  de lecture (verrouillante / non verrouillante) pour la prédiction de `find_group_detail`, signature de
  `manual_dissolution_step` — AC-3, AC-7 ; M3 dérogation écrite à la règle de splitting, livraison en deux séries de
  commits. LOW, tous remédiés : classification après 6-bis (AC-5) ; position de la lecture et instantané (AC-4) ;
  aucune lecture de bornes en mode système (AC-3) ; inventaires `insert_lines` homonymes et constructions
  `Mode::System` contre motifs de `match` (AC-10) ; `ACCOUNT_FROZEN` classé `stay` à `editRefusalOutcome` (AC-13) ;
  tableaux de refus de `api-external.md` (AC-14) ; constructeur unique de `DbError::AccountFrozen` (AC-2) ; verdict
  `ReversalDateVerdict` aux prédictions (AC-9 bis) ; routes rejouées relevées (Dev Notes). Remédiations de la P1
  contrôlées au code : H1 (filtre de société), M1 à M8 conformes aux lignes citées, sans régression relevée. Changements
  proposés au registre : rapport de passe, section « À reporter ».
- 2026-12-03 — **Validation P3 (modèle A)**, revue adversariale complète, remédiations de P1, P2 et reports de
  l'orchestrateur relus contre le code. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 11 LOW**. Remédié
  dans la fiche : M1 l'angle mort du rejeu post-restauration affirmait que `post_restore.rs` rejoue les backfills du
  lettrage — faux au code (`20261010000001` n'est qu'à `RETIRED_BACKFILLS`, `20261010000002` est exemptée ; seul
  `20261106000001` est au registre, sans écrire le journal) — AC-10 ; M2 `reassign_lines_in_tx`, publique et sans garde
  propre, classée `GardeeParAppelants(reassign_invoice)` avec un inventaire par appelant (c) — AC-10. LOW, tous
  remédiés : « `PUT` effectif » contredisait le refus du `PUT` identique (AC-5) ; annulation d'un règlement groupé
  (`OriginDate`) ajoutée aux annulations refusées (AC-4, Notes de version) ; second grep des prédictions du lettrage,
  que `PeriodLocked` ne trouve pas (AC-9 bis) ; `account_id` absent de `LockedLine` (AC-8) ; étape neuve de
  `DissolutionStep` (AC-7) ; énumération `Lecture` réutilisée, non doublée (AC-3) ; verrous neufs du `PUT` et de la
  suppression et leurs routes rejouées (Dev Notes) ; `provider-labels.ts` non touché, son test suit (AC-13) ; rang sur
  les deux états du `PUT` et doc-comments d'ordre des refus (AC-5 bis) ; toute création et réévaluation dans
  `api-external.md` (AC-14) ; message qui dit le niveau (AC-2). Remédiations de P1 et P2 contrôlées au code (rangs des
  trois écrivains, lignes 864 et 2242, 1176 et 1398, routes rejouées, `OriginDate` des annulations) : conformes. Changements
  proposés au fichier d'epic et au registre : rapport de passe, section « À reporter ».
- 2026-12-03 — **Validation P4 (modèle B)**, revue adversariale complète, remédiations de P1 à P3 et reports de
  l'orchestrateur relus contre le code. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW**. Remédié
  dans la fiche : M1 le registre des ordres de verrous `docs/MULTI-TENANT-SCOPING-PATTERNS.md` (Pattern 5), dont la
  puce du `DELETE` (« ni compte ») devient fausse par la story, est ajouté aux documents à mettre à jour (Dev Notes) ;
  M2 le **journal** compté comme attribut sous gel des montants, silencieux jusque-là et absent de la liste de la
  conception (§ 7.1), est écrit en choix à inscrire au registre (AC-1). LOW, tous remédiés : lecture des lignes de
  `delete_in_tx` avant la garde, une seule lecture réutilisée par l'instantané (AC-6) ; `Lecture` rendue `pub(crate)`
  à sa place et doc-comment de `Verrouillante` réécrit (`FOR UPDATE` contre `LOCK IN SHARE MODE`, AC-3) ; repli du
  message inscrit à la table G9 de `textes_coherents.rs` (AC-2) ; `delete_all_by_company`, publique, sans appelant de
  production, raison d'exception complétée (AC-10) ; tâches T3 et T4 alignées sur les deux séries de la dérogation.
  Remédiations de P1 à P3 contrôlées au code (rangs des trois écrivains, 864 et 2242, 1176 et 1398, constructions de
  `Mode::System` — 1775, 1888, `supplier_invoices.rs:1888`, `journal_entries.rs:3996` —, `LockedLine`, routes rejouées,
  `OriginDate`, sept fonctions de `provider_accept.rs`, quatorze fichiers `PERIOD_LOCKED` du frontend) : conformes.
  Changements proposés au registre : rapport de passe, section « À reporter ».
- 2026-12-03 — **Validation P5 (modèle A)**, revue adversariale complète, remédiations de P1 à P4 relues contre le
  code. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW**. Remédié dans la fiche : M1 la valeur
  neuve de `manualDissolutionBlockedBy` (AC-7) n'avait pas de lecteur à l'écran — le type `ManualDissolutionBlocker`
  (`open-items.types.ts`) et le `switch` exhaustif de `dissolutionBlockerLabel` (`open-items-labels.ts`, branche
  `default` à `''`), hors de l'inventaire par `PERIOD_LOCKED` — : AC-13 (*Lettrage*), avec la prévision `letterBlocker`
  en angle mort, liste des fonctionnalités frontend et T4. LOW, tous remédiés : la dissolution reconstruit le refus
  depuis le `FrozenBy` gardé, non depuis la variante sans donnée, et `DbError::error_code()` reçoit le code (AC-7,
  AC-2) ; actions référentielles des clés étrangères écrites parmi les angles morts de l'inventaire (AC-10) ; choix
  du journal cité au registre (C-1b-8, Q2) et dans la table des tests (AC-1) ; statut `409` d'`ACCOUNT_FROZEN` distingué
  du `400` de `PERIOD_LOCKED` (AC-2). Remédiations de P1 à P4 contrôlées au code (étapes 0-bis, 1, 1-a, 1-bis de la
  création ; 6-bis, 7, 7-bis du `PUT` ; 3-bis à 3-quinquies de la suppression ; `Lecture` privée et doc de
  `Verrouillante` ; `LockedLine` ; écrivains littéraux du journal, tous rattachés aux fonctions citées ; constructions de
  `Mode::System` ; routes rejouées ; sites `OriginDate` du grep de l'AC-4, dans les sept fichiers des annulations nommées) : conformes. Changements proposés au registre :
  rapport de passe, section « À reporter ».

- 2026-12-03 — **Validation P6 (modèle B)**, revue adversariale complète, remédiations de P1 à P5 relues contre le
  code. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**. Remédié dans la fiche : doc-comment de
  `Lecture` (« Privé au module ») devenu faux par la visibilité `pub(crate)` (AC-3) ; lecture des bornes sur liste de
  comptes vide, qui précède le refus d'une écriture sans ligne de la création (AC-3) ; lecture en tête et jugement au
  rang, rang du gel écrit par rapport à `DateOutsideFiscalYear` et à l'étape 1-bis (AC-4). Remédiations de P1 à P5
  contrôlées au code (étapes 0-bis, 1, 1-a, 1-bis, 2, 2-bis de la création ; 6-bis, 7, 7-bis, 8 du `PUT` ; 2, 3-ter à
  3-quinquies, 4 de la suppression ; écrivains littéraux hors tests de `journal_entries`, `letterings`,
  `project_reassignment` ; sept fonctions importées par `provider_accept.rs` ; quatorze fichiers `PERIOD_LOCKED` du
  frontend ; constructions de `Mode::System`) : conformes. Changements proposés au fichier d'epic : rapport de passe,
  section « À reporter ».

- 2026-12-04 — **Développement** (agent, `bmad-dev-story`, non interactif), en deux séries de commits comme le prescrit
  la dérogation (série 1 : `7e89d4fb3` ; série 2 : `5d8c184c8`) ; tests rouges d'abord (`74ced81fe`). **Étape 0**,
  lignes relues :
  - `grep -rn "CancellationDating::OriginDate" crates/kesh-db/src crates/kesh-api/src` : `invoice_settlements_write.rs:1278`,
    `supplier_invoices.rs:3067, 3234, 3662, 3766`, `grouped_settlements.rs:1659, 1714, 1849, 2038`,
    `reconciliation_cancel.rs:450, 462, 472, 942, 959, 978`, `settlement_cancellation.rs:214`, `services/factures.rs:594`
    — les annulations nommées à l'AC-4, aucune autre ;
  - `grep -rn "delete_all_by_company(" crates --include=*.rs` hors `tests/` : définition `journal_entries.rs:2637` et
    appels dans le seul `mod tests` du même fichier — **aucun appelant de production** ;
  - appelants de `delete_in_tx` : `delete_by_id` (`journal_entries.rs:2325`, `true`), `invoices.rs:1812` (`false`),
    `supplier_invoices.rs:1924, 1926` (`false`, contre-passation puis achat) — conformes ;
  - schéma de test : `fk_jel_entry … ON DELETE CASCADE` (seule cascade sur `journal_entry_lines`), `fk_jel_account`,
    `fk_jel_project` sans action, `fk_journal_entries_company` / `_fiscal_year` sans cascade
    (`test-schema/0001_schema_squash.sql:950-984`) — conforme à l'angle mort de l'AC-10 ;
  - routes rejouées : `retry_on_deadlock` à `routes/journal_entries.rs:579, 616, 954, 1195, 1235`,
    `routes/invoices.rs:995, 1046, 1331, 1410, 1484, 1622`, `routes/supplier_invoices.rs:947, 976, 1007, 1042`,
    `routes/letterings.rs:215, 275`, `routes/accounts.rs:991, 1021` (pose et levée) — aucun appelant de
    `create_in_tx_inner`, `update_in_tx` ou `delete_in_tx` sans rejeu relevé ;
  - constructions de `Mode::System {` : `letterings.rs:1775` (`sync_document_in_tx`), `1888`
    (`dissolve_document_in_tx`), `supplier_invoices.rs:1888` (`unvalidate_in_tx_with_policy`), `journal_entries.rs:3996`
    (`reverse_in_tx_inner`) ; bras de filtrage `letterings.rs:1176, 1398`.
  **Inventaire AC-9** (`grep -rn "PeriodLocked" crates/kesh-api/src crates/kesh-db/src`, hors tests) : lots —
  `reconciliation.rs` `project_error_to_failed_proposal`, `supplier_payment_error_to_failed_proposal`, la voie par règle
  (`if let` d'`accept_one_rule`), `provider_accept.rs::entry_refusal`, `grouped_settlements.rs` (conversion en
  `GroupRefusal`) + `reconciliation_group.rs` (traduction, rang 26) → bras `AccountFrozen` ajouté à chacun ; réponse
  d'erreur `errors.rs` (bras HTTP, `409`) ; prédictions `errors.rs:6524, 7265, 7333`
  (`SettlementCancelBlocker::PeriodLocked`), `settlement_cancellation.rs` (`ReversalDateVerdict`), `fx_revaluation.rs:611`
  (`blockers[]`), `journal_entries.rs` `modification_blocker` → classés prédictions (AC-9 bis) ; le reste : définitions,
  doc-comments, tests. **AC-9 bis** : `modification_blocker` → 88-2 ; `manual_dissolution_step` → étendue (refus 4,
  `NeedFreeze`) ; `SettlementCancelBlocker` / `cancelBlockedBy`, `ReversalDateVerdict`, `blockers[]` de la
  réévaluation, `manually_letterable` (`letterings/open_items.rs`), sa recopie MCP `lettrable_a_la_main` et la prévision
  frontend `letterBlocker` → **angles morts** : « la lecture n'annonce pas `ACCOUNT_FROZEN`, le geste le rend au clic »
  (issues à ouvrir, rapport). **AC-13, sites frontend `PERIOD_LOCKED`** : `form-helpers.ts` (`stay`) et
  `JournalEntryForm.svelte` (bras explicite, message du serveur) modifiés ; `failed-proposal-label.ts` reçoit le code ;
  `blocker-messages.ts`, `journal-entries.types.ts` → 88-2 (prédiction) ; `reconciliation-cancel.ts`,
  `settlement-cancel-blocked.ts`, `invoice-cancel.ts`, `supplier-invoice-unvalidate.ts`, `reconciliation.types.ts`,
  `journal-entries.api.ts` et les trois pages `[id]/+page.svelte` → **retombent sur le message du serveur** (C-1b-14) ;
  lettrage : `open-items.types.ts`, `open-items-labels.ts` modifiés, `OpenItemsScreen.svelte` (tout `409` recharge)
  retombe sur le message du serveur. Écart rencontré au gate complet : neuf tests qui sèment par le dépôt courant une
  base d'avant la migration 88-1a (`migrations_upgrade_path`, `lettering_documents_backfill`, `grouped_settlements`)
  rougissaient sur `Unknown column 'frozen_full_through'` — colonnes du gel ajoutées au patron des colonnes posées le
  temps du semis (`tests/common/mod.rs`, `1421645b4`).

- 2026-12-04 — **Revue de code P1** (passe complète, trois lentilles, modèle A) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW**,
  tous dans le périmètre, remédiés par l'orchestrateur (`43c91fb48`, `e2464ea84`). M1 : le repassage en brouillon d'une
  facture fournisseur gelée tombait sur le message générique (`supplierInvoiceUnvalidateMessage`) — `ACCOUNT_FROZEN`
  ajouté à `SUPPLIER_INVOICE_UNVALIDATE_CODES`, clé `supplier-invoices-unvalidate-blocked-account-frozen` (quatre
  locales), test Vitest ; C-1b-14 corrigée au registre. M2 : le détecteur de l'inventaire clos était une copie plus
  étroite — il juge désormais la suite du littéral depuis chaque verbe par `kesh_db::sql_lexical` (`est_ecriture`,
  `tables_nommees`) : `INSERT` sans `INTO`, `DELETE alias FROM`, `UPDATE … JOIN`, `TRUNCATE` vus, testés
  (`the_detector_sees_the_wider_forms`) ; le patron `bank_account_closed_inventory.rs` garde sa copie (issue au
  registre). L1 doc-comment de `Lecture` ; L2 message du gel complet qui ne parle plus d'une écriture « en lecture
  seule » pour une création (quatre locales, repli Rust et son test) ; L3 test de sérialisation dans l'autre sens
  (`une_pose_attend_une_ecriture_en_vol_puis_passe`) ; L4 manuel (« quand l'une des écritures qu'il changerait est
  gelée ») ; L5 E2E sauté du 1er au 3 janvier, motif dit.

- 2026-12-04 — **Revue de code, synthèse (boucle close)** : P1 complète (modèle A) 0/0/2/5 → P2 complète sur la
  remédiation (modèle B) 0/0/0/7 → P3 ciblée sur la dernière remédiation `c1138a2ce` (modèle C) 0/0/0/1. P2 : F2 (message
  du gel des montants pour tout geste), F3 (vocabulaire de-CH et it-CH, « gesperrt » / « bloccato »), F4 (deux
  commentaires de décompte) corrigés ; F1 (test de sérialisation inverse qui simule l'écriture en vol), F5 (pas de test
  d'écran du repassage en brouillon gelé), F6 (tournure du message du gel complet) acceptés ; F7 recompté par le gate.
  P3-L1 (la phrase du gel des montants ne cite pas le lettrage ni les justificatifs, qui ne passent pas par le `PUT`)
  accepté. Gates au dernier commit de code `c1138a2ce` : nextest complète **7382 passés, 20 ignorés** (`logs/1b-final3`,
  dev4) ; frontend vert, Vitest **6609** (`logs/1b-final3`) ; E2E partiel **27 passés, 6 ignorés**
  (`account-frozen-refusal`, `accounts-freeze`, `journal-entries` ; `logs/1b-e2e-final`).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (consignes communes TVA-8).

### Implementation Plan

- `kesh-core::accounting::freezes` : `AccountFreeze`, `FreezeLevel`, `level_at`, `FrozenBy`, `entry_freeze`,
  `EntryGesture`, `refuses`, `LineAmounts`, `classify_update` (pur, sans I/O).
- `kesh-db` : `DbError::AccountFrozen` (`ACCOUNT_FROZEN`) ; dans `accounts.rs`, la lecture unique
  `freeze_bounds_in_tx(conn, company_id, ids, Lecture)` (scopée, `ORDER BY id`, `LOCK IN SHARE MODE` ou conseil,
  liste vide sans requête), `entry_frozen_by`, le constructeur unique `freeze_refusal`, et `first_full_freeze_in_tx`
  (lettrage, réaffectation) ; `Lecture` rendue `pub(crate)`. Création : lecture après le verrou de l'exercice, gel
  complet après `DateOutsideFiscalYear`, gel des montants après le verrou de période. `PUT` : bornes des comptes anciens
  et nouveaux après 6-bis, `update_gesture` (`classify_update`, partagé avec `is_no_op_change`, DRY), états avant puis
  après à chaque niveau. Suppression : lignes lues une fois (3-ter-bis), gel complet avant 3-quater, montants après.
  Lettrage manuel : rang 4 ter (création), refus 4 / étape `NeedFreeze` de `manual_dissolution_step` (dissolution et
  lecture détaillée, mode conseil). Réaffectation : `LockedLine.account_id`, garde générique `refuse_if_frozen` avant
  `refuse_if_exposed`. `GroupRefusal::AccountFrozen`.
- `kesh-api` : `409 ACCOUNT_FROZEN`, `account_frozen_details` (une forme pour HTTP et lots), message par niveau
  (`journal-entries-account-frozen-full` / `-amounts`, replis inscrits à G9) ; `account_frozen_failed_proposal` dans les
  quatre voies du lot, le moteur des prestataires et le refus de groupe.
- Frontend : `ACCOUNT_FROZEN` `stay`, bras du formulaire, libellé du lot (compte et borne en date suisse), quatrième
  motif de la prévision du délettrage.

### Debug Log References

Journaux sous `kesh-gate-logs/epic-tva/tva-8/logs/` : `1b-rouge-rust.log` (rouge : `DbError::AccountFrozen` et
`ManualDissolutionBlocker::AccountFrozen` absents, compilation), `1b-rouge-inventaire.log` (4/5, la garde de la
réaffectation absente), `1b-rouge-vitest.log` (6 rouges / 174), `1b-clippy.log`, `1b-cible.log`, `1b-final.log`
(9 rouges, colonnes du gel sur les semis anciens), `1b-fix-colonnes.log`, `1b-final2.log`, `1b-final2/`,
`1b-e2e/`, `1b-e2e-2/`.

### Completion Notes List

- Gates **réellement exécutés**, au dernier commit de code `1421645b4` :
  - `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert (0 avertissement).
  - nextest ciblée (`1b-cible`) : 557/557 ; nextest ciblée après correctif (`1b-fix-colonnes`) : 77/77.
  - **nextest complète** (`1b-final2`, profil ci, base remise à zéro) : **7380 exécutés, 7380 passés** (1 flaky passé
    au second essai : `kesh-db::recette_montee_script recette_montee_refuse_ce_qui_sort_de_son_perimetre_et_enchaine_ses_phases`,
    lenteur, hors périmètre), 20 ignorés — référence 88-1a 7336 : **+44 tests** (26 `account_freezes_refusals`, 4
    `account_frozen_refusals_e2e`, 5 `journal_frozen_inventory`, 6 unitaires `freezes`, 1 `errors.rs`, 1
    `reconciliation.rs`, 1 `reconciliation_group_e2e`). Le premier passage complet (`1b-final`) avait rendu 9 rouges,
    corrigés par `1421645b4`.
  - **Gate frontend** (`front.sh 1b-final2`) : check 0, lint-i18n-ownership 0, test:unit **6608/6608** (373 fichiers),
    build 0.
  - **E2E partiel** (`e2e.sh 1b-e2e 3481`, specs `account-frozen-refusal`, `accounts-freeze`, `journal-entries`) : 26
    passés, 6 ignorés, 1 échec hors périmètre (`journal-entries.spec.ts:797`, la page de connexion n'a pas chargé,
    `#username` introuvable en 30 s) ; **relance** (`1b-e2e-2`, mêmes specs) : **27 passés, 6 ignorés, 0 échec**.
- Capture (thème clair) : `kesh-gate-logs/epic-tva/tva-8/captures/1b-refus-ecriture-gelee.png` (fiche d'écriture,
  refus nommant le compte et la borne, formulaire resté ouvert).
- Écarts à la fiche : aucun sur le comportement. Le module pur a été écrit avec ses tests dans le même commit que les
  tests rouges (le rouge observé est celui des tests de dépôt, d'API, d'inventaire et Vitest). Les colonnes du gel ont
  dû être ajoutées au patron des semis anciens (`tests/common/mod.rs`), non prévu par la fiche.
- Choix : C-1b-9 à C-1b-14 au registre.
- Le critère de bascule vers 88-1c ne s'est pas présenté au développement (aucune revue encore).

### File List

- `crates/kesh-core/src/accounting/freezes.rs` (neuf), `crates/kesh-core/src/accounting/mod.rs`
- `crates/kesh-db/src/errors.rs`, `crates/kesh-db/src/repositories/{accounts,journal_entries,letterings,project_reassignment,grouped_settlements}.rs`
- `crates/kesh-db/tests/account_freezes_refusals.rs` (neuf), `crates/kesh-db/tests/common/mod.rs`
- `crates/kesh-api/src/errors.rs`, `crates/kesh-api/src/routes/{reconciliation,reconciliation_group,provider_accept}.rs`
- `crates/kesh-api/tests/account_frozen_refusals_e2e.rs` (neuf), `crates/kesh-api/tests/journal_frozen_inventory.rs`
  (neuf), `crates/kesh-api/tests/reconciliation_group_e2e.rs`, `crates/kesh-api/tests/textes_coherents.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/src/lib/features/journal-entries/{form-helpers.ts,form-helpers.test.ts,JournalEntryForm.svelte}`
- `frontend/src/lib/features/reconciliation/{failed-proposal-label.ts,failed-proposal-label.test.ts}`
- `frontend/src/lib/features/open-items/{open-items.types.ts,open-items-labels.ts,open-items-labels.test.ts}`
- `frontend/src/lib/features/provider/provider-labels.test.ts`
- `frontend/src/lib/shared/{i18n-keys.test.ts,i18n-un-repli-par-cle.test.ts}`
- `frontend/tests/e2e/account-frozen-refusal.spec.ts` (neuf)
- `docs/manual/fr/user-manual.tex`, `docs/manual/fr/admin-manual.tex`, `docs/api-external.md`,
  `docs/MULTI-TENANT-SCOPING-PATTERNS.md`
- `_bmad-output/implementation-artifacts/{88-1b-refus-account-frozen.md,sprint-status.yaml,epic-88-choix-autonomes.md}`
