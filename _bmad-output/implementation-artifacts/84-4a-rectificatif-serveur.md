# Story 84-4a — Le décompte rectificatif, côté serveur

Status: done

<!-- Fiche écrite par bmad-create-story le 2026-12-07, en autonomie, sur `epic/tva-4-depots` (tête 3d8c680f0 : kickoff
de l'Epic 84 ; Epics 81, 82, la partie « gels » de l'Epic 88 et quatre stories de l'Epic 83 fusionnées). Aucune fiche
sœur de l'Epic 84 n'existait à l'écriture : leurs types, fonctions et routes sont cités par les **noms partagés** du
fichier d'epic ; ce que cette story attend de chacune est à la section « Dépendances » et se recontrôle à l'étape 0 du
développement. Lignes citées : ce commit. Validation à lancer. -->

## Story

En tant qu'**assujetti à la TVA qui a déposé le décompte d'une période et y trouve une erreur**,
je veux que l'**Administrateur rouvre ce décompte avec un motif**, que j'écrive la correction **à sa vraie date dans
la période**, puis que je dépose un **décompte rectificatif de la période entière** qui remplace le précédent,
afin de corriger l'erreur hors du décompte ordinaire (art. 129 OTVA), en gardant chaque version déposée lisible avec
son XML, et en connaissant l'écart, chiffre par chiffre, entre l'ancienne et la nouvelle version.

## Contexte

- **Le droit** (`droit-tva.md` § 7) : une **erreur** ne se reporte pas dans le décompte suivant (art. 129 OTVA :
  « en dehors des décomptes ordinaires ») ; elle se corrige par un **décompte rectificatif** de la période
  (« Korrekturabrechnung », `typeOfSubmission = 2`), « rempli intégralement comme lors du premier dépôt, auquel il se
  substitue » ; on peut corriger une correction, « la dernière correction déposée fait alors foi » ; « rétroactivement
  jusqu'à 5 ans » (art. 72 al. 2 et art. 42 al. 1 LTVA, prescription relative de 5 ans dès la fin de la période
  fiscale, absolue de 10 ans, al. 6). La **concordance annuelle** (`typeOfSubmission = 3`, 84-5) « ne se corrige
  plus ». Un **ajustement** de contre-prestation (art. 41 LTVA) n'est pas une erreur : il s'écrit daté de la période où
  il est comptabilisé, sans réouverture (C-0-7).
- **La conception** (§ 4, ligne « Erreur trouvée en cours d'année » et « Erreur plus ancienne » ; § 6.1 « La
  réouverture ») : réouverture par l'**Administrateur**, avec **motif**, audit `vat_return.reopened` ; elle dégèle les
  écritures de la période, **et seulement elles** ; le dépôt suivant refige la période ; nouvelle version figée,
  l'ancienne passe `superseded` et reste lisible avec son XML et ses pièces. Le **delta** est « comptabilisé » par
  TVA-4.3 (« Comptabiliser et payer », hors de cet epic, C-0-3) : cette story le **calcule et l'expose** seulement.
- **Le fichier d'epic** fixe les noms : `vat_returns.kind` (`initial`, `correction`, `annual`), `revision` (numéro de
  version du décompte de la période, C-0-4 — **à ne pas confondre** avec `version`, le verrou optimiste),
  `status` (`draft`, `filed`, `reopened`, `superseded`), `supersedes_id`, `reopened_at`, `reopened_by`,
  `reopen_reason` ; refus `VAT_RETURN_NOT_REOPENABLE`, `VAT_RETURN_STALE`, `VAT_RETURN_IMMUTABLE` ; routes
  `POST /api/v1/vat-returns/{id}/reopen` et `POST /api/v1/vat-returns/{id}/corrections` ; audit `vat_return.reopened`.
  Le registre ajoute : introuvable ou d'une autre société → `404 VAT_RETURN_NOT_FOUND` (C-0-10) ; ordre unique des
  verrous (C-0-8) ; `amount_due` `NULL` jusqu'à la confirmation (C-0-9, et jamais lu ici : C-0-11) ; **une concordance
  annuelle déposée ne ferme pas la réouverture d'une période de l'année** (C-0-12 : elle est signalée, jamais
  refusée ; ce qui ne se corrige plus, c'est la concordance elle-même). Les fiches sœurs ajoutent
  `VAT_RETURN_DRAFT_EXISTS` (84-1 C-1-12, 84-3a C-3a-4), que cette story réemploie.

### Le cycle de vie d'une période (ce que cette story ajoute en gras)

```
initial r1 : draft ──file──▶ filed ──**reopen**──▶ **reopened** ──(r2 filed)──▶ **superseded**
                                                     │
                       **corrections** ▼
correction r2 : draft ──file──▶ filed ──**reopen**──▶ reopened ──(r3 filed)──▶ superseded …
```

Une quatrième transition, `reopened → filed`, existe dans l'epic (C-0-16) mais **n'est pas de cette story** : 84-5 la
joue, au dépôt d'une concordance, sur les versions encore `reopened` de l'année (`mark_reopened_refiled_in_tx`, 84-1).

Invariant : par `(company_id, year, period)` hors concordance (`period ≥ 1`), **au plus une** version `filed`, **au
plus une** version `reopened`, **au plus un** brouillon ; une version `reopened` existe seulement si aucune version
`filed` n'existe pour la période ; la version `filed` (ou, pendant une réouverture, la version `reopened`) est celle de
plus haute `revision` parmi les non-brouillons.

## Critères d'acceptation

### La réouverture

**AC-1 — `POST /api/v1/vat-returns/{id}/reopen`.** Corps `{ "version": <i32>, "motif": "<texte>" }`. Route
d'**administration** (`admin_routes` de `crates/kesh-api/src/lib.rs:333`, à côté de
`/api/v1/fiscal-years/{id}/reopen`, `lib.rs:583`) : Administrateur seul, **fermée aux clés d'API**
(`ensure_not_pat`, `403 API_KEY_ADMIN_FORBIDDEN`, comme `reopen_fiscal_year`, `routes/fiscal_years.rs:556`). Société de
`current_user.company_id` ; un `id` inconnu ou d'une autre société → `404 VAT_RETURN_NOT_FOUND` (C-0-10) **avant** le
contrôle du motif (anti-énumération, patron `fiscal_years.rs:558-563` ; un corps qui ne se lit pas du tout est rejeté
par l'extracteur, comme dans ce patron). Ordre des contrôles : rôle et clé d'API (`403`), existence (`404`), motif
(`400`), puis, en transaction, les verrous dans l'ordre de l'AC-13 (C-0-8), les états (`409`, AC-3), puis le
verrou optimiste (`409 OPTIMISTIC_LOCK_CONFLICT`). L'existence se lit **avant** la transaction, par `find_by_id` sur
le pool (patron de 84-3a AC-9) ; `lock_for_update_in_tx` (84-1) relit ensuite la ligne sous verrou, et sa disparition
rend le même `404`.

**AC-2 — Le motif.** `trim()`, puis non vide (`400 VALIDATION_ERROR`, clé `error-vat-return-reopen-motif-empty`) et au
plus 500 scalaires Unicode (`chars().count()`, `400`, clé `error-vat-return-reopen-motif-too-long`) — mêmes bornes que
la réouverture d'exercice (`REOPEN_MOTIF_MAX`, `fiscal_years.rs:565-579`). Le motif enregistré est le motif *trimé*.

**AC-3 — Ce qui se rouvre : la dernière version déposée d'une période, et elle seule.** Se rouvre une version
`status = filed` de `kind ∈ {initial, correction}`. Tout autre cas → `409 VAT_RETURN_NOT_REOPENABLE` avec
`details: { reason, year, period, revision }`, `reason` dans la **liste fermée** (testée) :

| `reason` | Cas |
|---|---|
| `not_filed` | brouillon (`draft`) — un rectificatif en brouillon ne se rouvre pas, il se modifie ou se supprime |
| `already_reopened` | version déjà `reopened` (deuxième réouverture, concurrente ou non) |
| `superseded` | version remplacée par un rectificatif déposé — seule la dernière version déposée fait foi |
| `annual_not_correctable` | `kind = annual` : une concordance annuelle ne se corrige plus (art. 72 LTVA, page AFC ; C-0-12) |

**Priorité** (une seule raison par refus, testée) : `annual_not_correctable` d'abord (genre `annual`, quel que soit le
statut) ; puis, selon le statut, `not_filed`, `already_reopened`, `superseded`. **Une concordance annuelle déposée
pour l'année n'est pas une raison de refus** (C-0-12) : elle donne une `notice` (AC-6). Les raisons se jugent par la route sur la ligne verrouillée ; le refus de
`mark_reopened_in_tx` (84-1), `DbError::VatReturnRefused(RefusDecompte::NonRouvrable { status, kind })`, n'est qu'une
défense : la route le démêle **avant** le bras générique `vat_return_db_refusal` de 84-1 et rend
`409 VAT_RETURN_NOT_REOPENABLE` en calculant elle-même `details.reason` (depuis `status` et `kind`), `year`, `period` et
`revision` (jamais le corps générique `existingId/status/kind/revision`).

Message traduit par `reason` (quatre locales), qui dit **quoi faire** (ex. `superseded` : « rouvrez la version
N, la dernière déposée »).

**AC-4 — L'effet de la réouverture.** Dans **une** transaction : `status` `filed → reopened`, `reopened_at` (instant de
l'horloge de l'application, jamais l'heure système, **lu dans la transaction, après la prise des verrous de l'AC-13** et
non à l'entrée de la requête, C-4a-16 ; si la concordance de l'année est déjà déposée et que cet instant ne lui est pas strictement postérieur, `reopened_at` est porté à son `filed_at` + 1 ms), `reopened_by` (utilisateur), `reopen_reason` (motif trimé), `version + 1` ;
**rien d'autre** ne change dans la ligne ni dans ses `vat_return_lines` et `vat_return_documents` (un décompte déposé ne
se réécrit jamais : figures, `xml_sha256`, `filed_at`, `filed_by` intacts — test qui compare la ligne avant et après,
colonne par colonne, hors `status`, `reopened_at`, `reopened_by`, `reopen_reason`, `version` et la colonne technique
`updated_at`, que le serveur SQL tient ; test de l'horloge : une réouverture bloquée sur la sentinelle pendant le dépôt
d'une concordance, dont l'instant d'entrée précède le `filed_at` de celle-ci, reçoit un `reopened_at` **strictement
postérieur** à ce `filed_at` ; second test, horloge figée sur ce `filed_at` : `reopened_at = filed_at + 1 ms`). Audit `vat_return.reopened`, entité `vat_return`, id de la
version, `details: { year, period, revision, kind, motif, notices: [codes], replaced_reopened_at, replaced_reopen_reason }` (snake_case ;
`replaced_*` : l'instant et le motif d'une réouverture antérieure que celle-ci remplace, la version ayant été regelée
par la concordance — C-0-16 —, `null` à la première réouverture ; test des deux cas ; 84-5 y ajoute
`declared_delta`, les chiffres déclarés par la concordance pour la période — ajout de champ seulement), acteur de la
session. Réponse `200` :
le détail de la version (forme de `GET /{id}` de 84-3a, `reopenedByLabel` compris — reprise croisée « libellés
d'auteur ») et `notices` (AC-6).

**AC-5 — Après la concordance annuelle déposée, la période se rouvre encore (C-0-12).** Une version `kind = annual`,
`status = filed` pour `(company_id, year)` de la version visée **ne refuse pas** la réouverture : une erreur trouvée
après la concordance se corrige par le décompte rectificatif de sa période, jusqu'à la prescription (conception § 4,
ligne « Erreur plus ancienne » ; art. 72 al. 2 LTVA). Elle produit la `notice` `ANNUAL_RECONCILIATION_FILED` (AC-6).
Ce qui ne se corrige plus, c'est la concordance elle-même : `annual_not_correctable` (AC-3), et aucune seconde
concordance (84-5). Le dégel suit le moteur des gels (84-2, Q-2-5, C-0-16) : une concordance `filed` ne gèle pas un
état daté d'une période dont la version courante est `reopened` **avec `reopened_at > filed_at` de la concordance**
(AC-7 (5)) ; une période rouverte **avant** le dépôt de la concordance ne peut plus rester rouverte (84-5 la regèle à
ce dépôt, `Reopened → Filed`, C-0-16), si bien que toute réouverture vivante d'une année à concordance déposée est
postérieure à ce dépôt, **par son instant** (`reopened_at > filed_at`, strict, DATETIME(3)) : l'instant se lit après les
verrous (AC-4, C-4a-16), faute de quoi l'ordre des verrous ne dirait rien de l'ordre des instants. La concordance est lue **après** les verrous de
l'AC-13 : déposer une concordance prend la sentinelle de société (C-0-8), si bien qu'aucun dépôt n'est en cours pendant la
lecture et que la `notice` dit l'état vrai à l'instant de la réouverture, qu'une concordance concurrente soit déposée
avant ou après. Règle écrite au
manuel et à `docs/api-external.md` : une période se rouvre même après la concordance ; son rectificatif déclare
l'écart **entier** entre le grand livre et la version remplacée, y compris ce que la concordance a déjà déclaré
(AC-6).

**AC-6 — Ce que Kesh signale à la réouverture, sans bloquer.** `notices` (liste fermée testée, `[{ code, params }]`,
messages traduits), écrites aussi dans les `details` de l'audit :
- `BOOKS_LOCK_COVERS_PERIOD` (`params: { booksLockedThrough, periodEnd }`) : le verrou de période de la société
  (`companies.books_locked_through`) couvre encore une date de la période ; pour y écrire la correction, l'Administrateur
  le lève (`POST /api/v1/companies/current/books-lock/release`, motif) — Kesh ne le lève pas d'office (« le plus strict
  l'emporte », conception § 7.2) ;
- `FISCAL_YEAR_CLOSED_IN_PERIOD` (`params: { fiscalYearNames }`, liste) : un exercice qui chevauche la période est clos
  (la période peut en toucher deux) ; la correction exige sa réouverture ;
- `ANNUAL_RECONCILIATION_FILED` (`params: { year, annualReturnId, filedAt, declaredDelta }`) *(C-0-12, C-0-16)* : une
  concordance annuelle est déposée pour l'année ; la période se rouvre quand même (erreur plus ancienne, art. 72 al. 2
  LTVA), mais la concordance a pu déclarer déjà une part de l'écart : le rectificatif de la période déclare l'écart
  entier entre le grand livre et la version remplacée, et ne retranche rien de la concordance. À l'utilisateur de
  s'assurer qu'il ne déclare pas deux fois la même différence (principe 5 de la conception : avertir, non refuser).
  `filedAt` = `filed_at` de la concordance ; `declaredDelta` = `[{ box, amount }]`, les chiffres **non nuls** que la
  concordance a déclarés pour la période, lus dans son instantané (`InstantaneDecompte.annual`) et calculés par 84-5 ;
  tableau vide si la concordance n'a rien déclaré pour la période. Aucun drapeau « rouverte avant le dépôt » (arbitrage
  A2) : sous C-0-16, aucune période ne reste rouverte après le dépôt d'une concordance (84-5 la regèle,
  `Reopened → Filed`, par `mark_reopened_refiled_in_tx` de 84-1), si bien qu'une version `reopened` d'une année à
  concordance déposée a toujours été rouverte **après** ce dépôt. Un `declaredDelta` non vide dit à l'utilisateur ce que
  son rectificatif redéclarerait s'il reprend une correction déjà déclarée par la concordance (Q-4a-4) ;
- `PRESCRIPTION_LIKELY` (`params: { year, prescribedFrom }`) : la période fiscale (année civile de `year`) est finie
  depuis plus de 5 ans au jour de Zurich (`prescribedFrom = 1er janvier de year + 6`) ; la créance est probablement
  prescrite (art. 42 al. 1 LTVA), sauf interruption que Kesh ne connaît pas ;
- `PRESCRIPTION_ABSOLUTE` (`params: { year, absolutelyPrescribedFrom }`) : la période est finie depuis plus de 10 ans
  (`absolutelyPrescribedFrom = 1er janvier de year + 11`, art. 42 al. 6 LTVA) ; **aucune interruption ne la prolonge**.
  Elle **remplace** `PRESCRIPTION_LIKELY` (jamais les deux ensemble).
Le rectificatif créé (AC-8) et son dépôt (AC-14) rendent les mêmes `notices` d'état (`ANNUAL_RECONCILIATION_FILED`,
`PRESCRIPTION_*`), car le risque de double déclaration se juge à la préparation du brouillon et au dépôt autant qu'à la
réouverture (84-5 AC-15 (2)). Une seule fonction, **`notices_d_etat(...)`** de `crates/kesh-api/src/services/depots_tva.rs`
(le service de 84-3a), calcule ces notices d'état pour les trois gestes (DRY), sur la transaction, après les verrous de
l'AC-13 ; la réouverture y ajoute `BOOKS_LOCK_COVERS_PERIOD` et `FISCAL_YEAR_CLOSED_IN_PERIOD`.

**AC-7 — Le dégel : la période rouverte et elle seule.** Le moteur des gels (84-2) ne compte comme gel
`Gel::VatReturnFrozen` ou `Gel::VatPeriodFiled` (84-2 C-2-1, qui remplacent `Gel::VatReturnFiled`) que les versions
**`status = filed`** (lecture `filed_freeze_facts_in_tx(conn, company_id, entry_ids, dates, lecture: Lecture)`, écrite
par 84-2 dans le module de dépôt de 84-1, 84-2 AC-5) : une version `reopened`, `superseded` ou `draft`
ne gèle rien. Conséquences, chacune testée de bout en bout (`kesh-api/tests`) :
1. après réouverture du T1, le `PUT` et le `DELETE` d'une écriture **comptée** par la version rouverte passent (sous
   réserve des autres gels) ; une ligne codée **créée** datée du T1 passe ; le `PATCH …/line-attributes` (attributs de
   TVA) et le recodage d'une ligne du T1 passent ;
2. une écriture comptée par le décompte **déposé** du T2 (non rouvert) reste refusée (`409 VAT_RETURN_FROZEN`), et une
   ligne codée datée du T2 reste refusée (`409 VAT_PERIOD_FILED`) — « seulement elles » ;
3. un autre gel qui couvre le T1 (verrou de période, exercice clos, gel de compte) refuse toujours, avec **sa** cause
   (« le plus strict l'emporte ») ;
4. `GET /api/v1/journal-entries/{id}` d'une écriture du T1 rend une `editPermission` **sans** la cause du décompte
   déposé tant que la période est rouverte, et **avec** elle après le dépôt du rectificatif ;
5. **concordance annuelle déposée** (C-0-12, 84-2 Q-2-5) : T1 rouvert après elle → une ligne codée datée du T1 et le
   recodage d'une ligne du T1 passent (la concordance ne gèle pas les dates d'une période rouverte après son dépôt,
   `reopened_at > filed_at`, 84-2, C-0-16 ; **test de la borne (C-4a-16) : l'horloge injectable est figée sur le `filed_at`
   de la concordance** ; la réouverture reçoit `filed_at` + 1 ms, jamais l'égalité) ; une ligne codée
   datée du T2 (période non rouverte) reste refusée ; une écriture comptée par la seule concordance **et datée du T2**
   reste refusée (`409 VAT_RETURN_FROZEN`) ; après le dépôt du rectificatif du T1, une ligne codée datée du T1 est de
   nouveau refusée (`409 VAT_PERIOD_FILED`, par le rectificatif déposé).

### Le brouillon rectificatif

**AC-8 — `POST /api/v1/vat-returns/{id}/corrections`.** Corps `{ "version": <i32> }` (verrou optimiste de la version
rouverte). Rôle : celui de la création d'un brouillon de 84-3a (`POST /`, Comptable ou Administrateur ; mêmes règles
de clé d'API que lui — Dépendances). **Ordre des contrôles**, chacun testé :
1. rôle (`403`) ; forme du corps (`400`) ; `{id}` inconnu ou d'une autre société → `404 VAT_RETURN_NOT_FOUND` (C-0-10) ;
2. transaction ; verrous dans l'ordre de l'AC-13 (C-0-8) ;
3. `{id}` n'est pas la version **rouverte** → `409 VAT_RETURN_NOT_CORRECTABLE`, `details: { reason: "not_reopened",
   status, kind, revision }` (liste fermée d'une raison, testée : brouillon, déposée, remplacée, concordance) ; jugé par
   la route sur la ligne verrouillée, **seul émetteur de ce corps** ; le refus de 84-1 (`DbError::VatReturnRefused(
   RefusDecompte::NonCorrigeable { status, kind, revision })`, rendu par `controler_creation`) n'est qu'une défense,
   **inatteignable** ici (la version est verrouillée entre ce jugement et l'insertion) : `creer_brouillon_in_tx` rend des
   `AppError` (84-3a), si bien que la route ne peut pas démêler ce refus ; atteint, il sort par le bras générique
   `vat_return_db_refusal` de 84-1 (sans `details.reason`), ce qu'un test pur de la défense constate, sans route ;
4. `version` du corps ≠ celle de la version rouverte → `409 OPTIMISTIC_LOCK_CONFLICT` (contrôlé par la route sur la
   ligne verrouillée : `create_draft_in_tx` de 84-1 ne prend pas la version de la version remplacée) ;
5. puis **exactement** les refus de la création de 84-3a, **dans son ordre** et par le même chemin,
   `creer_brouillon_in_tx` (C-3a-19 ; AC-2 de 84-3a, étapes 3 à 6) : `409 VAT_FORM_UNAVAILABLE`, `404
   VAT_PERIOD_NOT_FOUND` ; (la période étant déjà déposée, `VAT_RETURN_PERIOD_NOT_ENDED` ne peut pas se produire) ; un
   brouillon existe déjà pour la période → `409 VAT_RETURN_DRAFT_EXISTS`, `details.existingId` — **le code et la
   variante d'`AppError` de 84-3a** (C-3a-4, 84-1 C-1-12), non un code propre au rectificatif ; `409
   VAT_XML_FORM_NOT_FILEABLE`, `422 VAT_XML_REJECTED`. La route n'écrit **aucun** contrôle de brouillon propre avant
   cet appel (DRY : l'ordre est celui de 84-3a, test d'une paire « brouillon existant et formulaire indisponible » qui
   rend le refus du formulaire, comme `POST /`) ;
6. insertion par `create_draft_in_tx` (84-1, `kind = correction`, `supersedes_id`), appelée par `creer_brouillon_in_tx(tx,
   acces, horloge, year, period, kind, supersedes_id, arrondi)` de 84-3a (via `enregistrer_brouillon_in_tx`, arbitrage
   A3), audit, commit.

**Arrondi** (paramètre `arrondi` de `creer_brouillon_in_tx`) : celui de l'instantané de la version rouverte
(`roundPayableTo5ct`), jamais un champ du corps — le rectificatif se compare chiffre à chiffre, `payableRounded`
compris, à la version qu'il remplace, et un changement d'arrondi y paraîtrait comme un écart (C-4a-15). Test : version
rouverte à l'arrondi à 5 centimes → rectificatif au même arrondi.

Effet : un brouillon `kind = correction`, `status = draft`, `revision = revision de la version rouverte + 1` (rendue par
`controler_creation` de 84-1), `supersedes_id = id de la version rouverte`, mêmes `year`, `period`, `period_start`,
`period_end` ; **instantané neuf** de la **période entière** (chiffres et lignes comptées tirés du grand livre
**maintenant**, sur la connexion de la transaction), en-tête du XML figé à la création (84-3a C-3a-1), `amount_due`
`NULL` (C-0-9), construit par **la même fonction** que le brouillon initial de 84-3a, `creer_brouillon_in_tx` — aucun second
constructeur (DRY ; seuls les arguments `kind`, `supersedes_id` et `arrondi` diffèrent ; la `revision` n'est pas un
paramètre : `creer_brouillon_in_tx` la tient de `controler_creation`). Audit `vat_return.created`, `details` de 84-3a
(snake_case, 84-3a AC-15, qui portent déjà `kind` et `revision`) complétés de `supersedes_id` et `notices` (codes).
Réponse `201` : le détail du
brouillon, avec son `delta` (AC-11) et les `notices` d'état de l'AC-6 (`ANNUAL_RECONCILIATION_FILED`,
`PRESCRIPTION_*`). La version rouverte n'est pas modifiée (pas même `version`).

**Période déclarée par la concordance** (Q-4a-4, C-0-12, C-0-16) : la création d'un rectificatif depuis une version
`reopened` d'une année dont la concordance est déposée — réouverture nécessairement postérieure à ce dépôt, une
période rouverte avant lui ayant été regelée par 84-5 — **n'est pas refusée** (C-0-12 : avertir, non refuser), même si
la concordance a déclaré des corrections de cette période ; elle rend `ANNUAL_RECONCILIATION_FILED` avec son
`declaredDelta` (non vide quand la concordance a déclaré des chiffres de la période), qui dit ce que le rectificatif
redéclarerait. Test (concordance qui déclare un delta pour T1, T1 rouvert après elle, rectificatif → notice avec
`declaredDelta` non vide ; même cas sans delta déclaré → `declaredDelta: []`).

**AC-9 — `POST /api/v1/vat-returns` (84-3a) ne crée pas de rectificatif.** `kind = correction` dans le corps de
`POST /` → `400 VALIDATION_ERROR` qui nomme `kind` et renvoie à `POST /{id}/corrections` ; un brouillon `initial` pour
une période qui a une version `filed`, `reopened` ou `superseded` reste refusé par 84-3a (`409
VAT_RETURN_ALREADY_FILED`, Dépendances). Test des deux.

**AC-10 — Le brouillon rectificatif suit le chemin commun.** Lecture (`GET /{id}`, `GET /{id}/lines`), XML
(`GET /{id}/xml`), refus du brouillon périmé et accusé (`VAT_RETURN_STALE`, `acknowledgeStale`, 84-3a C-3a-6, accusé
possible depuis C-0-15, sauf réglage de l'année changé : refus de certitude, C-0-20) et suppression
(`DELETE /{id}`, brouillon seulement, audit `vat_return.draft_deleted`) sont **ceux de 84-3a**, sans branche propre au
rectificatif sauf le type du XML (AC-12) et le remplacement au dépôt (AC-14). Supprimer le brouillon rectificatif
laisse la période **rouverte** ; un nouveau `POST /{id}/corrections` sur la version rouverte repart d'un instantané
neuf avec la **même** `revision` (la révision d'un brouillon supprimé n'est jamais déposée : pas de trou dans les
révisions déposées). Test.

### Le delta par chiffre

**AC-11 — Calculé et exposé, non comptabilisé.** Une **fonction pure** de `kesh-core` (aucune I/O), dans le module de
84-1 (`crates/kesh-core/src/accounting/vat_returns.rs`), nommée **`delta_entre_instantanes(precedent:
&InstantaneDecompte, courant: &InstantaneDecompte) -> DeltaDecompte`** (C-4a-13), calcule `delta = courant − precedent`
entre les chiffres de la version remplacée (`supersedes_id`) et ceux du rectificatif. C'est **la seule** fonction de
delta par chiffre de l'epic : 84-3a la réemploie (après `instantane_du_formulaire` pour le grand livre recalculé, sans
fonction de delta propre), et 84-5 aussi (D-4) :
- `figures` : un élément par chiffre de l'**union** des chiffres des deux instantanés, dans l'ordre de
  `CHIFFRES_DU_FORMULAIRE` (`crates/kesh-core/src/accounting/vat_form.rs:109`) puis, pour un chiffre hors de cette
  liste, croissant ; un chiffre absent d'un côté vaut `0` ; `{ box, previous, current, delta }` ;
- `suppliesPerRate` et `acquisitions` : un élément par clé `(box, category, rate)` de l'union, `{ box, category, rate,
  previousBase, currentBase, deltaBase, previousTax, currentTax, deltaTax }` ;
- `totals` : `taxDue`, `inputTax`, `payable`, `payableRounded`, `acquisitionBase`, `acquisitionTax`, chacun
  `{ previous, current, delta }` (le montant **calculé** par Kesh est `payable`/`payableRounded`, les chiffres 500/510 ;
  `payableRounded` est ce que 84-3a rend sous `computedAmountDue`, C-3a-18).
**Aucun champ `amountDue`** : la colonne `amount_due` reste `NULL` (C-0-9, C-0-11 : sa confirmation sort de l'epic), et
une fonction pure sur deux instantanés ne la lit pas ; le montant se lit dans `totals`.

Montants `Decimal` exacts (jamais de flottant), à l'échelle des instantanés (jusqu'à quatre décimales, 84-1), aucun
arrondi. Exposé dans `GET /{id}`
d'une version `kind = correction` (brouillon ou déposée, ou remplacée) sous `delta: { supersededId, revision,
previousRevision, figures, suppliesPerRate, acquisitions, totals }` ; `delta: null` pour `initial` et `annual`.
Calculé **à la lecture** depuis les deux instantanés (qui ne changent plus une fois déposés), **non stocké**
(aucune colonne : la migration de 84-1 ne la prévoit pas, et une valeur dérivée stockée pourrait diverger). La
fonction est **publique** pour que 84-5 (concordance annuelle, delta du grand livre contre les dernières versions
déposées) et la story « Comptabiliser et payer » la réemploient (DRY). Aucune écriture comptable n'est produite.

### Le XML du rectificatif

**AC-12 — `typeOfSubmission = 2`.** `GET /api/v1/vat-returns/{id}/xml` (84-3a) d'une version `kind = correction`, quel
que soit son statut, rend un XML eCH-0217 dont `generalInformation/typeOfSubmission` vaut `2`
(`SubmissionType::Corrective`, `crates/kesh-vat/src/model.rs:69`) et dont le contenu est le **décompte entier** de la
période tiré de l'instantané du rectificatif (comme le dit 83-5b, C-5b-4 : type 2 = contenu du type 1, seul le type
change) ; `kind = initial` → `1`. Test : à en-tête égal (même UID, même nom de société, même binaire), le XML d'un
rectificatif et celui de la version qu'il remplace ne diffèrent que par `typeOfSubmission`, `generationTime`,
`businessReferenceId` (qui porte l'id et le type, 84-3a C-3a-10) et les montants qui ont changé ;
chaque XML produit passe la validation de la crate `kesh-vat` (contrôles TVA-0003 à TVA-0007 de 83-5a) et, au gate
local, le XSD (comme 83-5b).

### Le dépôt du rectificatif

**AC-13 — L'ordre unique des verrous (C-0-8, précisé par C-0-13).** La réouverture (AC-4), la création d'un rectificatif (AC-8) et le
dépôt d'une version (`POST /{id}/file` de 84-3a) prennent, dans leur transaction et **dans cet ordre** : 1) la ligne
`companies` de la société (`bank_accounts::acquire_company_sentinel_lock`, `crates/kesh-db/src/repositories/
bank_accounts.rs:2165`, la sentinelle existante) ; 2) la ligne `vat_years (company_id, year)` (`FOR UPDATE` ; **aucune
ligne n'est pas une erreur** : le verrou d'intervalle suffit, comme le posent 84-1 et 84-3a C-3a-11 — la fiche ne
déclare pas d'invariant « la ligne existe », que rien ne garantit après une restauration) ; 3) au dépôt seulement,
les exercices qui chevauchent la période (`FOR UPDATE`, `start_date` croissant) ; 4) **toutes** les lignes
`vat_returns` de la période (`FOR UPDATE`, `id` croissant ; au dépôt d'une concordance `annual`, toutes les versions de
l'année, C-0-16 — geste de 84-5) ; 5) au dépôt seulement, les écritures comptées (`FOR UPDATE`, `id` croissant) — ordre
**C-0-13**, qui précise C-0-8 en plaçant les exercices avant `vat_returns` ; `lock_for_filing_in_tx` de 84-1 est
aligné sur ces rangs 1 à 5. Un geste saute des rangs, il ne les inverse jamais. La réouverture et la création d'un
rectificatif prennent les rangs 1, 2 et 4 (`lock_for_update_in_tx`), ni exercice ni écriture. **Les fonctions de 84-1 prennent ces verrous elles-mêmes** (`lock_for_update_in_tx`,
`create_draft_in_tx`, `lock_for_filing_in_tx`, `mark_reopened_in_tx` ; reprendre la sentinelle est sans effet) : la
route n'écrit **aucun** `SELECT … FOR UPDATE` propre ; elle appelle `lock_for_update_in_tx` en tête de sa transaction
(avant toute lecture ordinaire : la vue de lecture naît après les verrous, 84-1 « Ordre unique des verrous »), juge les
états sur la ligne rendue, puis lit les faits de l'AC-5 et de l'AC-6. Même ordre partout ; 84-3a et 84-5 s'y alignent
(registre C-0-8). Les deux routes neuves sont enveloppées dans `crate::retry::retry_app_on_deadlock`
(`crates/kesh-api/src/retry.rs:40`), opérations `vat_returns::reopen` et `vat_returns::create_correction`, la
transaction entière étant refaite à chaque tentative. Au registre `crates/kesh-api/tests/audit_route_registry.rs`, elles
sont classées **`SansEcritureAuJournal`** (elles n'écrivent pas au journal comptable, comme
`fiscal_years::reopen_fiscal_year` et `accounts::unfreeze_account`, `:604`, `:624`, qui sont pourtant enveloppées) et
inscrites au doc-comment du module parmi les routes enveloppées sans écriture au journal, opérations nommées (patron du
paragraphe « Story 88-1a », `:407-412`) — C-4a-11.

**AC-14 — Au dépôt d'un rectificatif, la version remplacée passe `superseded`, dans la même transaction.** Le dépôt
(`POST /{id}/file` de 84-3a) d'un brouillon `kind = correction` fait, dans **sa** transaction, `mark_filed_in_tx` de 84-1, qui passe **d'abord** la
version remplacée `reopened → superseded` (`version + 1`), **puis** le brouillon `filed` (chemin commun de 84-3a :
`filed_at`, `filed_by`, `xml_sha256`, refus du périmé) — aucune seconde logique de remplacement ni seconde garde dans
cette story : si la version remplacée n'est plus `reopened` (cas impossible sous les verrous), le refus de 84-1
`DbError::VatReturnRefused(RefusDecompte::NonCorrigeable { status, kind, revision })` est démêlé par le handler de
dépôt avant le bras générique `vat_return_db_refusal` et rendu `409 VAT_RETURN_NOT_CORRECTABLE`, `details: { reason:
"not_reopened", status, kind, revision }` (le handler calcule `details.reason` ; même corps qu'à l'AC-8). **Rien d'autre**
ne change dans la version remplacée hors `status`, `version` et `updated_at` (`reopen_reason`, `reopened_at`,
`reopened_by`, figures, lignes intacts ; ses pièces
ne sont ni retirées ni modifiées — 84-6a peut en ajouter, sur une version `reopened` ou `superseded`, hors de cette
transaction). Audit `vat_return.filed` du rectificatif, `details` de 84-3a (snake_case, 84-3a AC-15) enrichis de
`supersedes_id`, `notices` (codes, AC-6) et `delta_totals` — les six totaux du delta (AC-11) sous des clés
**snake_case** écrites par la fonction de conversion `delta_totals_pour_audit(&DeltaDecompte) -> serde_json::Value`
(service `services/depots_tva.rs`), jamais par la sérialisation camelCase de `DeltaDecompte` :
`{ tax_due, input_tax, payable, payable_rounded, acquisition_base, acquisition_tax }`, chacun `{ previous, current,
delta }` (`kind` et `revision` y sont déjà ; aucun montant confirmé : `amount_due` `NULL`, C-0-9, C-0-11). La réponse
du dépôt d'un rectificatif porte les `notices` d'état de l'AC-6 (84-5 AC-15 (2)) —
**pas** d'action d'audit neuve (le fichier d'epic n'en déclare pas). Si l'une des
deux écritures échoue, aucune ne reste (test par injection d'échec ou par refus du périmé sans accusé : la version
remplacée reste `reopened`).

**AC-15 — Le regel.** Dès le dépôt du rectificatif, les écritures qu'il compte et les lignes codées datées de la
période sont de nouveau gelées (84-2 lit la version `filed`) ; les écritures comptées par la version remplacée et non
par le rectificatif (ex. une écriture supprimée ou dédatée pendant la réouverture, ou contre-passée et remplacée) ne
sont **plus** gelées par elle (version `superseded`). Tests de bout en bout : une écriture comptée par r1 et par r2 →
`409 VAT_RETURN_FROZEN` après le dépôt de r2 ; une écriture créée pendant la réouverture et comptée par r2 → refusée ;
une écriture datée d'une **autre** période, comptée par r1 seulement parce qu'elle y était datée avant d'être
dédatée pendant la réouverture, n'est plus gelée par r1 (elle l'est seulement par le décompte de sa nouvelle période
s'il est déposé).

### L'historique

**AC-16 — Les versions d'une période.** `GET /api/v1/vat-returns?year=Y&period=P` (filtre `period` **ajouté** à la
liste de 84-3a, entier `0..=12`, `400 VALIDATION_ERROR` sinon). Forme de la réponse : **celle de 84-3a** (AC-7 de 84-3a,
`{ year, periods, returns }`) ; avec `period`, `returns` ne porte que les versions de cette période et `periods` que
cette période (vide pour `0`) ; sans `period`, rien ne change au filtrage. `returns` rend **toutes** les versions,
brouillon compris, triées par période puis `revision` croissante ; la forme courte de 84-3a, **telle qu'elle la livre** (ses champs
font foi, `computedAmountDue` compris), est **complétée**, avec ou sans filtre (ajout de champs seulement), de `filedBy`, `supersedesId`, `supersededById` (dérivé : l'id de la version dont `supersedes_id` vaut la
sienne, `null` sinon), `reopenedAt`, `reopenedBy`, `reopenReason`, et des **libellés d'auteur** `filedByLabel` et
`reopenedByLabel` (rendus par le serveur, patron `actorLabel` du journal d'audit, `null` pour un utilisateur supprimé ou
une valeur absente ; reprise croisée « libellés d'auteur », 84-3b C-3b-11, 84-4b AC-12 : l'écran ne lit pas
`/api/v1/users`, réservé à l'Administrateur ; si 84-3a les livre déjà à la forme courte, ils sont réemployés, non
doublés). `GET /{id}`,
`GET /{id}/lines` et `GET /{id}/xml` lisent une version **`superseded` ou `reopened`** comme une version `filed` (aucun
refus par statut ; test explicite par statut) : « l'ancienne reste lisible avec son XML et ses pièces ». Lecture
ouverte aux rôles de lecture des décomptes de 84-3a ; société de la session (une version d'une autre société → `404
VAT_RETURN_NOT_FOUND`).

### Transverse

**AC-17 — Concurrence (tests de bout en bout, deux requêtes réellement simultanées sur deux connexions, patron des
tests de rejeu existants).**
1. Deux réouvertures simultanées de la même version (même `version`) : une `200`, l'autre `409 VAT_RETURN_NOT_REOPENABLE`
   `already_reopened` (sérialisées par les verrous de l'AC-13, les états se jugent avant la version : AC-1), **une
   seule** entrée d'audit `vat_return.reopened`.
2. Réouverture pendant un rectificatif en brouillon : rouvrir la version `reopened` → `already_reopened` ; rouvrir le
   brouillon → `not_filed`.
3. Deux `POST /{id}/corrections` simultanés : un `201`, l'autre `409 VAT_RETURN_DRAFT_EXISTS` ; un seul brouillon en
   base.
4. Réouverture du T1 simultanée au dépôt d'une concordance de l'année (dès que 84-5 existe ; sinon test du seul
   contrôle AC-5, et ce cas porté à 84-5) : **les deux réussissent**, dans l'un ou l'autre ordre (C-0-12), sérialisés par
   la sentinelle ; la `notice` `ANNUAL_RECONCILIATION_FILED` est présente si et seulement si la concordance a été
   déposée en premier ; si la réouverture passe la première, le dépôt de la concordance regèle le T1 (`filed`,
   C-0-16) ; jamais d'écriture de `vat_returns` hors de l'ordre de verrous.
5. Dépôt d'une concordance simultané à `POST /{id}/corrections` du T1 rouvert (84-5, arbitrage A12) : sérialisés par la
   sentinelle ; si la concordance passe la première, elle regèle le T1 et la création rend `409
   VAT_RETURN_NOT_CORRECTABLE` (`not_reopened`) ; si la création passe la première, le brouillon existe et la
   concordance est refusée (brouillon en attente, C-0-14) — jamais un rectificatif sur une version regelée.
6. Invariant de l'en-tête (« au plus une version `filed` par période ») vérifié après chaque scénario.

**AC-18 — Multi-société.** Chaque route neuve et le filtre `period` sont scopés par `current_user.company_id` ; test
avec deux sociétés : rouvrir, créer un rectificatif, lire l'historique ou le delta d'une version de l'autre société →
`404 VAT_RETURN_NOT_FOUND` ; aucune fuite dans la liste. Les verrous de l'AC-13 se prennent sur les lignes `companies`
et `vat_years` **de la société**.

**AC-19 — RBAC et clés d'API.** Réouverture : Administrateur seul (Comptable → `403`, Lecteur → `403`, clé d'API de
tout rôle → `403 API_KEY_ADMIN_FORBIDDEN`) — ajoutée au bloc clos de `crates/kesh-api/tests/admin_pat_denied_e2e.rs`
(`:111-117`, à côté de `/api/v1/fiscal-years/1/reopen`) ; **le nombre de constructeurs du bloc `admin_routes`**
(69 à la tête, `lib.rs:333`, `admin_pat_denied_e2e.rs:46`, `:825`) et la liste des couples sont **recomptés à la source**
après chaque fusion, jamais incrémentés de confiance. Rectificatif : rôles et clés de `POST /` de 84-3a. Historique
et delta : rôles de lecture de 84-3a.

**AC-20 — Audit et registres.** `vat_return.reopened` ajouté à `ACTIONS` de `crates/kesh-api/src/audit_labels.rs`
(ordre alphabétique, `:76`) avec son libellé dans les quatre locales ; les deux routes mutantes neuves inscrites au
registre `crates/kesh-api/tests/audit_route_registry.rs` (`Traced`, `SansEcritureAuJournal`, enveloppe déclarée au
doc-comment du module : AC-13), et les assertions de partition **recomptées depuis la source** (jamais `+2` de
confiance) ; le libellé du journal d'audit
montre le motif (test sur le rendu de `details`).

**AC-21 — Textes.** Codes et messages : `VAT_RETURN_NOT_REOPENABLE` (quatre raisons), `VAT_RETURN_NOT_CORRECTABLE` (une
raison, `not_reopened` ; `VAT_RETURN_DRAFT_EXISTS` et `VAT_RETURN_NOT_FOUND` réemploient les clés de 84-3a, sans
doublon), motif vide et trop long, cinq `notices`, le libellé d'audit — **quatre locales** (`fr-CH`, `de-CH`, `it-CH`,
`en-CH` de `crates/kesh-i18n/locales/*/messages.ftl`, bloc propre à la story, commentaire `## Story 84-4a`) ; aucun nom
de code du jeu suisse en dur dans le code de production (les chiffres passent par `CHIFFRES_DU_FORMULAIRE` et les
instantanés). Aucun contrôle visible n'est ajouté (l'écran est 84-4b) : pas de capture d'écran.

**AC-22 — Documentation.** `docs/api-external.md` : dans la section des décomptes déposés de 84-3a, les deux routes, le
corps, les refus et leurs raisons, les `notices`, le filtre `period`, la forme de `delta`, la règle « une période se
rouvre même après la concordance, avec avertissement » (C-0-12), le type 2 du XML, et la mention `(*depuis la release de l'Epic 84*)`. Manuel FR
(`.tex` seulement, **aucun PDF**) : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, dans la section du
décompte TVA, cette story **crée** la sous-section « Corriger un décompte déposé », `\label{sec:decompte-tva-corriger}`, sous
`sec:decompte-tva` (`\subsection{Décompte TVA}`, `:521`), **après** « Déposer un décompte » (`sec:depot-tva`, 84-3a),
avec les règles : la réouverture (qui rouvre, motif, ce qui se dégèle et seulement cela), le rectificatif (période
entière, le dépôt qui regèle, la version remplacée lisible, le delta, l'erreur contre l'ajustement, la concordance
déposée qui n'interdit pas la réouverture mais avertit du risque de double déclaration par les chiffres qu'elle a
déclarés, les périodes rouvertes regelées au dépôt de la concordance), la prescription (relative et absolue,
signalées) ; 84-4b la complète par l'écran ; `docs/manual/fr/chapitres/administration/securite.tex:70`, la liste des routes
d'administration fermées aux clés : « réouverture d'un décompte de TVA déposé ». Le PDF se contrôle à la release
(CLAUDE.md § « Le prompt d'une passe doit NOMMER le manuel »).

## Tâches

- [x] **T0 — Étape 0 : recontrôler les Dépendances** au code de la branche (84-1, 84-2, 84-3a fusionnées ? noms réels ?)
  et écrire au Change Log, ligne lue citée, chaque écart et sa résolution. (tous AC)
- [x] **T1 — Tests d'abord** (rouges sans le code) : `kesh-core` (delta), `kesh-db` (transitions), `kesh-api/tests`
  (`vat_returns_corrections_e2e.rs`, neuf). (AC-3, 4, 7, 8, 11, 14, 15, 17) *(Écrits et commités avant le code ;
  exécution rouge non constatée, aucun test `kesh-db` neuf — rien n'y change ; Dev Agent Record, écart 1.)*
- [x] **T2 — `kesh-core` : delta pur.** Fonction publique et ses types `Serialize` (camelCase) ; tests de table et de
  propriété (AC-11). (AC-11)
- [x] **T3 — `kesh-db` : réemployer, ne pas refaire.** Le dépôt `vat_returns` de 84-1 livre `mark_reopened_in_tx`,
  `create_draft_in_tx` (`kind = correction`, `supersedes_id`, révision rendue par `controler_creation`) et
  `mark_filed_in_tx` (remplacement `reopened → superseded` puis dépôt) : aucune seconde fonction. Ajouts éventuels, dans
  ce seul fichier : la lecture de la concordance déposée de l'année (AC-5, AC-6 : une `notice`, et non plus un refus) si 84-1 ne la
  livre pas ; les verrous de l'AC-13 sont **ceux de 84-1** (`lock_for_update_in_tx`), non refaits ici. ⛔ Patch `kesh-db` → **nextest complète**. (AC-3, 4, 5, 8, 13, 14)
- [x] **T4 — `kesh-api` : service et routes.** Handlers `reopen_vat_return` et `create_vat_return_correction` dans le
  module de routes de 84-3a ; montage (`admin_routes` pour reopen ; groupe de `POST /` pour corrections) ; `notices`
  par `notices_d_etat(...)` et `delta_totals_pour_audit` dans `services/depots_tva.rs` ; filtre `period` ; `delta` au
  détail ; `AppError` neufs et leur rendu (`crates/kesh-api/src/errors.rs`, patron de `VatFormUnavailable`), et le
  démêlage de `RefusDecompte::NonRouvrable` (handler de réouverture, qui appelle `mark_reopened_in_tx` lui-même) et de
  `RefusDecompte::NonCorrigeable` au dépôt (handler de `POST /{id}/file` de 84-3a, qui appelle `mark_filed_in_tx`)
  avant le bras générique `vat_return_db_refusal` (`details.reason`, AC-3, AC-14) ; à la création du rectificatif, le
  corps `not_reopened` vient du seul jugement de la route (AC-8 (3)). (AC-1, 2, 6, 8, 9, 11, 14, 16, 18, 19)
- [x] **T5 — Gel : vérifier, ne pas refaire.** Lire la lecture des faits de 84-2 (`filed_freeze_facts_in_tx(conn,
  company_id, entry_ids, dates, lecture: Lecture)`, écrite par 84-2 dans le module de dépôt `vat_returns` de 84-1,
  appelée par `entry_gel_facts_in_tx`, `project_reassignment.rs:414`, et par les écrivains du journal) : après la
  lecture verrouillante (qui voit les statuts susceptibles de changer, 84-2 AC-5), elle ne retient que `filed` pour
  `vat_returns_filed`/`vat_returns_counting`,
  et rend les bornes et `reopened_at` des versions `reopened` à `vat_periods_reopened` (exception de la concordance,
  `reopened_at > filed_at` de la concordance, Q-2-5, C-0-16). Si oui,
  seuls les tests AC-7/AC-15 ; sinon, corriger **à cet endroit seulement** et le dire au Change Log. (AC-7, 15)
- [x] **T6 — XML type 2.** Vérifier la correspondance `kind → SubmissionType` de 84-3a ; tests AC-12. (AC-12)
- [x] **T7 — Audit, registres, i18n.** (AC-20, 21)
- [x] **T8 — Documentation.** `docs/api-external.md`, manuel FR `.tex` (sous-section `sec:decompte-tva-corriger`
  créée), `securite.tex`. (AC-22)
- [x] **T9 — Gates** (consignes de l'epic) : `cargo fmt`, clippy workspace, nextest **complète** (place 2), gate
  frontend (`front.sh`, catalogues touchés), aucun E2E Playwright neuf (aucun écran) ; ne déclarer que ce qui a tourné.

## Dev Notes

### Ce qui existe, au code (lignes de 3d8c680f0)

- **Le moteur des gels** — `crates/kesh-core/src/accounting/freezes.rs` : `Gel::VatReturnFiled { period_start,
  period_end }` (`:190`), rang 2 (`:218`), code de cause `VAT_RETURN_FILED` (`:233`), verdicts (`:356-357` :
  `VatAttributes` refusé, `OtherAttributes` permis), `edit_permission` (`:406`), `writer_refusal` (`:441`),
  `GelFacts.vat_returns_filed: Vec<(NaiveDate, NaiveDate)>` « toujours vide jusqu'à TVA-4.1 » (`:461-473`),
  `gels_from_facts` (`:488`, boucle `:503`). Inerte en production : `refusal_of` rend `Invariant` s'il est construit
  (`crates/kesh-db/src/repositories/journal_entries.rs:1913-1945`) ; faits construits vides à
  `journal_entries.rs:2190` et `project_reassignment.rs:534` ; accroche unique déclarée
  `project_reassignment.rs:412` (« `vat_returns_filed` se remplit **ici**, et nulle part ailleurs »). **84-2** branche
  tout cela, en remplaçant `Gel::VatReturnFiled` par `Gel::VatReturnFrozen` (rang 2) et `Gel::VatPeriodFiled` (rang 3)
  (84-2 C-2-1) ; cette story **n'y ajoute rien** sauf si la requête de 84-2 ne filtrait pas `status = 'filed'` (T5).
- **L'accroche des réglages** — `crates/kesh-db/src/repositories/vat_settings.rs:147-170`, `year_has_filed_period`
  (rend `false`, marqueur `ACCROCHE-TVA-4`, garde `crates/kesh-db/tests/vat_settings_repository.rs:302`). Réécrite par
  84-1 ou 84-2. Attendu : une période **rouverte** ou **remplacée** compte comme déposée pour cette garde (Dépendances
  D-6).
- **Le modèle du geste de levée** — la réouverture d'exercice (`routes/fiscal_years.rs:549-579` : `ensure_not_pat`,
  404 d'abord, motif trimé, `REOPEN_MOTIF_MAX` 500) et la levée d'un gel de compte (Epic 88 :
  `routes/accounts.rs:1026-1068`, `unfreeze_account`, enveloppe `retry_app_on_deadlock("accounts::unfreeze")` ; dépôt
  `crates/kesh-db/src/repositories/accounts.rs:4562`, `unfreeze` : motif trimé et non vide, transaction, ligne prise
  `FOR UPDATE`, refus `IllegalStateTransition` qui disent quoi faire, audit `account.unfrozen` par
  `NewAuditLogEntry::par(acteur, …)`). Montage admin : `lib.rs:583-601` (exercice, verrou de période, gel de compte).
  Reprendre ces patrons, ne pas en inventer un.
- **Le formulaire** — `crates/kesh-api/src/services/formulaire_tva.rs:150` `formulaire_tva_et_entree` (instantané de
  lecture cohérent, `ContexteAcces`, `Lecture`) ; `FormulaireTva` (`crates/kesh-core/src/accounting/vat_form.rs:810`),
  `MontantDuChiffre` (`:749`), `LigneParTaux` (`:758`), `TotauxDuFormulaire` (`:771`), `CHIFFRES_DU_FORMULAIRE`
  (`:109`). Le brouillon de 84-3a fige un `FormulaireTva` ; le rectificatif passe par le même constructeur.
- **Le XML** — `crates/kesh-vat/src/model.rs:65-81` `SubmissionType::{FirstFiling, Corrective,
  AnnualReconciliation}` et `code()` ; écrivain `write` (`crates/kesh-vat/src/xml.rs:85`). La route du grand livre
  `…/vat-periods/{year}/{period}/xml` (83-5b) n'est **pas encore** sur cette branche (`lib.rs:1449-1460` : `periods`,
  `form`, `form/export`) ; le XML d'un décompte déposé est celui de l'**instantané** (`GET /vat-returns/{id}/xml`,
  84-3a), non du grand livre, mais il se produit par les fonctions pures de 83-5b (`vers_vat_return`, `Entete`), que
  84-3a exige (D-7).
- **Erreurs** — `OPTIMISTIC_LOCK_CONFLICT` (`crates/kesh-api/src/errors.rs:6327-6329`) ; refus de valeur par code
  (`errors.rs:8330-8360`, liste blanche de clés).
- **Clés d'API fermées** — `crates/kesh-api/tests/admin_pat_denied_e2e.rs:111-117` (bloc clos) ;
  `docs/manual/fr/chapitres/administration/securite.tex:70` (liste en prose des gestes réservés).

### Ce que la story change, et ce qu'elle préserve

- **Change** : deux routes neuves, un filtre de liste, un champ `delta` au détail, la branche « remplacer » du dépôt,
  trois transitions de statut (`filed → reopened`, `reopened → superseded`, création `correction`).
- **Préserve** : le dépôt d'une version `initial` (84-3a) se comporte exactement comme avant (test de non-régression :
  dépôt d'un T2 initial pendant que le T1 est rouvert) ; aucune ligne `vat_returns` déposée n'est réécrite hors des
  colonnes de statut, de réouverture et de `version` ; les refus de gel des autres périodes ; le XML d'un `initial`
  (type 1).

### Pièges

- **`revision` ≠ `version`** (C-0-4) : le corps porte `version` (verrou) ; la réponse porte les deux.
- **Pas de seconde table de décision** des gels : la seule règle neuve est « un statut autre que `filed` ne gèle pas »,
  et elle vit dans la requête des faits de 84-2.
- **Le motif ne s'interpole pas** dans un code d'erreur ni dans une clé i18n ; il va dans `reopen_reason` et dans les
  `details` de l'audit.
- **La période rouverte n'enlève pas la garde des réglages** (D-6) : changer la méthode d'une année dont une période a
  été déposée reste refusé (`VAT_YEAR_FILED`), même pendant la réouverture.
- **La version rouverte ne disparaît pas de l'échéancier** : la période « a été déposée » ; c'est 84-3b/84-4b qui
  affichent « rouverte ».
- **Ne pas lever le verrou de période d'office** (AC-6) : signaler seulement.
- **Horloge** : `state.horloge` (jour de Zurich) pour `reopened_at` et la prescription ; jamais `Utc::now()` direct ;
  `reopened_at` se lit **dans la transaction, après les verrous** (C-4a-16), donc dans la fermeture que
  `retry_app_on_deadlock` rejoue.
- **Rejeu sur interblocage** : le dépôt `kesh-db` ouvre et conclut sa transaction à chaque tentative et refait tous ses
  contrôles (patron `accounts::unfreeze`).

### Tests prescrits (rouges sans le code)

`kesh-core` (module du delta) :
- delta à chiffres égaux → tous nuls ; un chiffre changé ; un chiffre présent d'un seul côté (vaut 0 de l'autre) ;
  ordre de `CHIFFRES_DU_FORMULAIRE` puis croissant ; clés `(box, category, rate)` d'une ventilation par taux présentes
  d'un seul côté ; aucun champ `amountDue` (AC-11) ; propriété : `previous + delta = current` pour chaque élément, et
  `delta(a, a) = 0`, `delta(a, b) = −delta(b, a)` (générateur de 83-1a, `vat_form_generateur.rs:40`).

`kesh-db` (tests `#[sqlx::test]` sur le squash) — seulement pour ce que cette story ajoute au dépôt (la lecture de la
concordance de l'année, si 84-1 ne la livre pas, T3) ; les verrous sont ceux de 84-1 (`lock_for_update_in_tx`, rangs
1, 2, 4 ; AC-13), que cette story ne refait pas ; les transitions elles-mêmes sont testées par 84-1 (AC-12 de 84-1) et,
de bout en bout, ci-dessous :
- réouverture : `filed → reopened` ; refus de chaque raison de AC-3, dans l'ordre de priorité ; colonnes intactes hors
  `status`, `reopened_at`, `reopened_by`, `reopen_reason`, `version`, `updated_at` ; audit écrit ; verrou optimiste périmé.
- rectificatif : `revision + 1`, `supersedes_id`, instantané neuf, arrondi de la version rouverte (C-4a-15) ;
  `not_reopened` ; `VAT_RETURN_DRAFT_EXISTS` après les refus du formulaire (ordre de 84-3a).
- dépôt d'un rectificatif : remplacée `superseded` dans la même transaction ; échec du dépôt (périmé) → remplacée
  reste `reopened` ; invariant « au plus une `filed` ».

`kesh-api/tests/vat_returns_corrections_e2e.rs` (neuf) : AC-1 (404 autre société avant le corps), AC-2, AC-3 (quatre
raisons), AC-4, AC-5 (réouverture après la concordance, notice), AC-6 (cinq notices, prescription relative et absolue), AC-7 (cinq points), AC-8, AC-9, AC-10, AC-11 (delta au détail, `null`
pour `initial`), AC-12 (type 2 et diff des XML), AC-14 (notices au dépôt, `delta_totals` en snake_case), AC-8 (période déclarée
par la concordance, rouverte après elle : `declaredDelta` non vide, puis vide), AC-15 (trois écritures), AC-16 (historique, libellés d'auteur, lecture par
statut), AC-17 (six scénarios), AC-18, AC-19, AC-20 (audit et motif rendu).

### Mutations prescrites (chacune doit faire rougir au moins un test nommé au Change Log)

1. La requête des faits de gel retient aussi `status = 'reopened'` → AC-7 (1) rougit.
2. Elle retient aussi `superseded` → AC-15 (troisième écriture) rougit.
3. Le dépôt d'un rectificatif ne passe pas la remplacée à `superseded` (ou le fait hors de la transaction) → AC-14 et
   l'invariant rougissent.
4. `reopen` accepte une version `superseded` → AC-3 `superseded` rougit.
5. La réouverture refuse (ou la `notice` `ANNUAL_RECONCILIATION_FILED` manque) quand une concordance est déposée
   (C-0-12) → AC-5, AC-7 (5) et AC-17 (4) rougissent.
6. Le delta inverse le signe (`remplacée − rectificatif`) → test de propriété et AC-11 rougissent.
7. `kind = correction` rend `typeOfSubmission = 1` → AC-12 rougit.
8. Le rectificatif réemploie `revision` sans `+ 1` → AC-8 rougit (84-1 n'a pas d'unicité sur `revision` : seul le
   test le voit).
9. Les verrous de l'AC-13 sont retirés de `reopen` → AC-17 (1) ou (4) rougit (au moins par l'invariant ou l'audit
   double).
10. `POST /{id}/corrections` rend un code propre au lieu de `VAT_RETURN_DRAFT_EXISTS` → AC-17 (3) rougit.

### Inventaire des sites non résolus (classe : « un chemin qui fait foi d'une version qui ne fait plus foi »)

Ensemble clos des lecteurs de `vat_returns` qui choisissent **une** version par période, à inventorier au code à
l'étape 0 (`grep -rn "vat_returns" crates/ --include=*.rs`) et à classer chacun « résolu » (filtre `status = 'filed'`,
ou lecture de toutes les versions voulue) ou « angle mort assumé », au Change Log :
1. les faits du gel (84-2) — `filed` seul ;
2. `year_has_filed_period` (garde des réglages) — `filed`, `reopened`, `superseded`, `annual` compris : vrai dès qu'une
   version de l'année a `filed_at` non nul (D-6) ;
3. la liste et le statut de chaque période (84-3a/84-3b) — dernière version non brouillon ;
4. le refus d'un brouillon `initial` sur une période déjà déposée (84-3a) — `filed`, `reopened`, `superseded` ;
5. la concordance annuelle (84-5) — la dernière version déposée de chaque période, c'est-à-dire `filed` **ou**
   `reopened`, jamais `superseded` ni `draft` (84-5 AC-4) ; à son dépôt, les versions `reopened` de l'année repassent
   `filed` (`mark_reopened_refiled_in_tx`, C-0-16), si bien qu'aucune n'est encore `reopened` après lui ;
6. le `.keshbackup` et la restauration (84-1) — toutes les versions, statuts inclus ;
7. l'export de souveraineté, s'il exporte `vat_returns` — toutes les versions.
Un site non classé est un finding de revue.

### Dérogation à la règle de splitting

Non requise : la story touche quatre crates (`kesh-core` pour le delta, `kesh-db`, `kesh-api`, `kesh-i18n`) et la
documentation, soit cinq modules au plus ; elle est déjà le découpage « serveur » du kickoff (C-0-6).

### Références

- Conception `conception-finale.md` (hors dépôt) § 4, § 5, § 6.1, § 7.2, § 9.2, § 11 risque 5, § 12 TVA-4 (4.4).
- `droit-tva.md` (hors dépôt) § 7.1 à 7.3 (art. 72, 42 LTVA ; art. 129 OTVA ; pages AFC « Décompte de rectification »
  et « Concordance annuelle »).
- `_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md` (noms partagés ; ligne 84-4a).
- `_bmad-output/implementation-artifacts/epic-84-choix-autonomes.md` (C-0-3, C-0-4, C-0-7).
- `_bmad-output/implementation-artifacts/83-5b-route-xml.md` C-5b-4 (type 2 = décompte entier).
- `_bmad-output/implementation-artifacts/88-2-le-plus-strict-l-emporte.md` et `epic-88-choix-autonomes.md` C-2-11.
- CLAUDE.md § Review Iteration Rule, § Priorités des défauts, § Migration breaking policy (aucune migration ici),
  § Test Locally First, § Travailler à plusieurs développeurs.

## Dépendances (à recontrôler à la validation et à l'étape 0)

- **D-1 — 84-1 (schéma et dépôt), tel que sa fiche le prescrit.** Les colonnes du fichier d'epic, dont `kind`,
  `revision`, `status`, `supersedes_id`, `reopened_at`, `reopened_by`, `reopen_reason` (`VARCHAR(500)`), `version` ;
  l'unicité partielle `uq_vat_returns_slot (company_id, year, period, current_slot)` (au plus une version `filed` ou
  `reopened`, au plus un brouillon) et `UNIQUE (supersedes_id)` — non une unicité sur `revision` ; le module pur
  `kesh-core/src/accounting/vat_returns.rs` (`VatReturnStatus::peut_passer_a`, `controler_creation`,
  `InstantaneDecompte`) ; le dépôt `vat_returns.rs` : `lock_for_update_in_tx(tx, company_id, id) -> VatReturnRecord`
  (rangs 1, 2, 4 ; prend lui-même la sentinelle), `mark_reopened_in_tx` (`Filed → Reopened`, motif non blanc),
  `create_draft_in_tx` (`kind = correction` avec `supersedes_id`), `lock_for_filing_in_tx` et `mark_filed_in_tx`
  (remplacement puis dépôt), `find_by_id`, `list_by_year`. Cette story les **appelle** sans les doubler. 84-1
  (alignée à sa validation P1) fait rendre `RefusDecompte::NonCorrigeable { status, kind, revision }` à
  `controler_creation` pour une correction dont la version n'est pas rouverte, et refuse la réouverture d'un `annual`
  (`RefusDecompte::NonRouvrable { status, kind }`), tous deux sous `DbError::VatReturnRefused(…)` : la route juge l'état
  sur la ligne verrouillée avant l'appel et calcule `details.reason` (C-4a-2) ; elle démêle `NonRouvrable` (réouverture)
  avant le bras générique `vat_return_db_refusal`, le handler de dépôt démêle `NonCorrigeable` (AC-14) ; à la création,
  le refus de `controler_creation` n'est qu'une défense inatteignable (AC-8 (3)) ; ses verrous sont ceux de l'AC-13 (rangs
  1 à 5, `lock_for_filing_in_tx` aligné). Le `.keshbackup`
  emporte toutes les versions et tous les statuts.
- **D-2 — 84-2 (gel).** La lecture `filed_freeze_facts_in_tx(conn, company_id, entry_ids, dates, lecture: Lecture)`
  (écrite par 84-2 dans le module de dépôt de 84-1) qui remplit `GelFacts.vat_returns_filed` et `GelFacts.vat_returns_counting` ne retient que `status = 'filed'`
  (84-2 AC-5), et `GelFacts.vat_periods_reopened` porte les périodes rouvertes et leur `reopened_at` (84-2 AC-3, Q-2-5),
  tous genres compris (C-2-8, dont découle l'AC-5) ; règle de la concordance (84-2, C-0-16) : une concordance `filed` ne
  gèle pas un état daté d'une période dont la version courante est `reopened` avec `reopened_at > filed_at` de la
  concordance ; variantes `Gel::VatReturnFrozen` et `Gel::VatPeriodFiled` (C-2-1) ; codes `VAT_RETURN_FROZEN` et
  `VAT_PERIOD_FILED` sur tous les chemins ; cause montrée par `editPermission`. Si 84-2 retient d'autres statuts, T5
  corrige à son endroit unique.
- **D-3 — 84-3a (routes du dépôt).** Un module de routes `vat_returns` ; `POST /` (rôles, clés d'API, refus
  `VAT_RETURN_ALREADY_FILED` d'un `initial` sur une période qui a une version `filed`, `reopened` ou `superseded`) et
  **une seule fonction** qui construit un brouillon depuis le formulaire, `creer_brouillon_in_tx(tx, acces, horloge,
  year, period, kind, supersedes_id, arrondi)` (la révision vient de `controler_creation`), bâtie sur
  `enregistrer_brouillon_in_tx` (arbitrage A3) ; `GET /` (liste, filtre `year`), `GET /{id}`, `GET /{id}/lines`, `GET /{id}/xml` qui choisit
  `typeOfSubmission` par `kind` et **ne refuse aucun statut** ; `POST /{id}/file` (périmé, verrou de période proposé,
  audit `vat_return.filed`), qui appelle `mark_filed_in_tx` de 84-1 (remplacement compris, garde « remplacée toujours
  rouverte » comprise) et que cette story étend des `details` d'audit et des `notices` d'état (AC-14) ;
  `DELETE /{id}` (brouillon seul). Alignements déjà faits par la validation P1 de 84-3a (verrous C-0-8, `404 VAT_RETURN_NOT_FOUND`,
  `amount_due` `NULL`, `creer_brouillon_in_tx`). 84-3a n'a pas de fonction de delta propre : elle réemploie
  `delta_entre_instantanes` de l'AC-11 (C-4a-10, C-4a-13).
- **D-4 — 84-5 (concordance).** Reprend l'ordre des verrous (AC-13, rangs 1 à 5 ; rang 4 = toutes les versions de
  l'année) au dépôt d'une concordance et réemploie la fonction du delta (AC-11). Le sort d'une période `reopened` ou
  d'un brouillon rectificatif de l'année est tranché par le registre (C-0-14, C-0-16) : la conception (§ 4, « Erreur
  trouvée à la clôture ») fait écrire les corrections à leur date « périodes rouvertes comme ci-dessus » puis déposer
  le seul delta ; la concordance refuse seulement s'il existe un brouillon en attente pour une période de l'année. **Réciproque (C-0-12)** : cette
  story ne refuse plus la réouverture après la concordance ; 84-5 n'oppose donc plus « aucune période ne se rouvre
  plus » (84-5, « Après le dépôt »), et une concordance **brouillon** dont une base change (réouverture, puis
  rectificatif déposé) se juge périmée par 84-5. **C-0-14, C-0-16** : 84-5 admet une période rouverte sans rectificatif ; au dépôt
  de la concordance, dans la même transaction (`lock_for_filing_in_tx`, `mark_filed_in_tx`, puis
  `mark_reopened_refiled_in_tx` de 84-1), les versions `reopened` de l'année repassent `filed` (`Reopened → Filed`) :
  leurs corrections sont déclarées par la concordance, et aucune période ne reste rouverte après ce dépôt. Une erreur
  trouvée ensuite se corrige en rouvrant de nouveau la période (C-0-12) ; cette story n'oppose aucun refus de son côté
  et signale le rectificatif d'une période déclarée par la concordance (Q-4a-4). 84-5 calcule le `declaredDelta` des
  `params` de `ANNUAL_RECONCILIATION_FILED` (lu dans `InstantaneDecompte.annual`, AC-6) et ajoute `declared_delta` aux
  `details` de `vat_return.reopened` (AC-4).
- **D-5 — 84-4b (écran).** Consomme AC-1, AC-8, AC-11, AC-16 tels quels ; les `notices` et les raisons de refus sont
  des listes fermées qu'il traduit par les clés serveur.
- **D-6 — Garde des réglages.** `year_has_filed_period` (accroche `vat_settings.rs:161`, réécrite par 84-1 ou 84-2)
  compte une année dont une version (concordance comprise) a `filed_at` non nul : `filed`, `reopened` ou `superseded`.
- **D-7 — Epic 83.** 83-1 (formulaire, déjà sur la branche) ; 83-5a (`kesh-vat`, déjà là) ; 83-5b est requise **par
  84-3a**, donc par cette story : le XML de l'instantané passe par ses fonctions pures (`vers_vat_return`, `Entete`,
  84-3a D-3 ; 84-1 « Dépendances ») ; la route XML du grand livre, elle, n'est pas appelée ici.

## Choix autonomes et questions produit

- **C-4a-1 — Corps `{ version, motif }`** (et non `reason`) : le mot `motif` est celui de toutes les levées de Kesh
  (`fiscal_years`, `books-lock/release`, `freeze/release`) ; la colonne reste `reopen_reason` (nom partagé).
  Alternative : `reason` ; écartée (incohérence de l'API). Réversible avant publication.
- **C-4a-2 — Code neuf `VAT_RETURN_NOT_CORRECTABLE`** (raison unique `not_reopened`), hors de la liste des noms
  partagés : `VAT_RETURN_NOT_REOPENABLE` dit autre chose (la version ne se rouvre pas). Le brouillon déjà présent
  réemploie `VAT_RETURN_DRAFT_EXISTS` de 84-1/84-3a (validation P1 : la fiche d'origine en faisait une raison
  `draft_exists` de ce code, ce qui doublait un code existant). Réversible avant publication.
- **C-4a-3 — Delta calculé à la lecture, non stocké** : aucune colonne prévue, instantanés immuables, aucune
  divergence possible. Alternative : colonne JSON ; écartée (migration P8 hors de 84-1, valeur dérivée).
- **C-4a-4 — Verrous** : remplacé par **C-0-8**, précisé par **C-0-13** (validation P3 : exercices avant `vat_returns`, au dépôt), du registre (société, puis `vat_years (company_id, year)`, puis les
  lignes `vat_returns`, puis les écritures), que l'AC-13 applique. La version d'origine prenait `vat_years` en premier.
- **C-4a-5 — Rectificatif réservé à `POST /{id}/corrections`** ; `POST /` refuse `kind = correction` (AC-9) : la
  correction naît toujours d'une version rouverte, avec `supersedes_id`.
- **C-4a-6 — Brouillon rectificatif supprimé : même `revision` au suivant** (AC-10) — les révisions déposées se
  suivent sans trou.
- **C-4a-7 — Pas d'action d'audit `vat_return.superseded`** : le remplacement s'écrit aux `details` de
  `vat_return.filed` du rectificatif (le fichier d'epic n'en déclare pas). Alternative : action neuve ; écartée pour
  rester dans les noms partagés.
- **C-4a-8 — Filtre `period` ajouté à `GET /`** pour l'historique, plutôt qu'une route `…/history` : additif, une seule
  liste.
- **C-4a-9 — Des `notices` à la réouverture** (verrou de période, exercice clos, prescription probable ; complétées
  par C-4a-12 et C-4a-14 : cinq codes en tout, AC-6) : signaler, jamais bloquer (principe 5 ; § 7.2 « le plus strict
  l'emporte »).
- **C-4a-10 — Une seule fonction de delta, dans `kesh-core`** (module de 84-1, sur deux `InstantaneDecompte`),
  `delta_entre_instantanes` : 84-3a la réemploie (sans fonction de delta propre), 84-4a et 84-5 aussi. Motif : DRY,
  fonction pure, et 84-5 lit les mêmes instantanés. Alternative : la garder dans le service de 84-3a ; écartée (une
  fonction pure du domaine dans `kesh-api`, et deux formes de delta).
- **C-4a-11 — Classement au registre des routes : `SansEcritureAuJournal`** pour les deux routes neuves, enveloppées
  quand même (AC-13), comme `fiscal_years::reopen_fiscal_year` et `accounts::unfreeze_account` : `Rejouee` est réservé
  aux routes qui écrivent au journal comptable.
- **C-4a-12 — Deux notices de prescription, exclusives** : `PRESCRIPTION_LIKELY` (relative, 5 ans) puis
  `PRESCRIPTION_ABSOLUTE` (10 ans, art. 42 al. 6 LTVA), la seconde remplaçant la première. Motif : au-delà de 10 ans,
  le texte « sauf interruption » serait faux. Alternative : une seule notice avec un drapeau ; écartée (deux messages
  distincts, traduits). Réversible.
- **C-4a-13 — Nom partagé du delta** : `delta_entre_instantanes(precedent, courant) -> DeltaDecompte`, dans
  `kesh-core/src/accounting/vat_returns.rs`. Motif : 84-3a, 84-5 et l'écran réemploient une fonction que seule cette
  fiche décrit ; sans nom, chacune inventerait le sien. Le montant d'un delta se lit dans `totals` (jamais `amount_due`,
  C-0-11). Réversible jusqu'au développement.
- **C-4a-14 — Application de C-0-12** : la réouverture n'est jamais refusée pour cause de concordance déposée ; elle
  donne `ANNUAL_RECONCILIATION_FILED`. La raison `annual_reconciliation_filed` et le champ `details.annualReturnId`
  du refus (première rédaction) disparaissent ; `annualReturnId` passe aux `params` de la notice.
- **C-4a-15 — Arrondi du rectificatif = celui de la version rouverte** (validation P3) : `creer_brouillon_in_tx` prend
  un `arrondi` ; le corps de `POST /{id}/corrections` n'en porte pas, l'instantané de la version rouverte le fournit.
  Motif : le delta compare `payableRounded` ; un changement d'arrondi y paraîtrait comme un écart sans erreur.
  Alternative : champ `roundPayableTo5ct` facultatif au corps ; écartée (deux versions d'une même période à deux
  arrondis). Réversible avant publication.
- **C-4a-16 — `reopened_at` lu après les verrous** (validation P4). 84-2 compare **strictement** `reopened_at` au
  `filed_at` de la concordance (Q-2-5) : l'ordre des verrous ordonne les gestes, non leurs instants. Une réouverture qui
  lit l'horloge à l'entrée de la requête, puis attend la sentinelle pendant le dépôt d'une concordance, aurait un
  `reopened_at` antérieur à ce `filed_at` : la période, rouverte, resterait gelée par la concordance (impasse que
  C-0-16 écarte). Option retenue : l'instant se lit dans la transaction, après `lock_for_update_in_tx`. Alternative :
  borne `>=` côté 84-2 ; écartée (égalité des instants : une période regelée avant la réouverture ne se distinguerait
  plus). Réversible avant le développement. Pour 84-2 et 84-5 : aucune action, hors du test d'horloge (AC-7 (5)).
  *Validation P5 (MEDIUM) : l'ordre des verrous ne garantit pas l'ordre des instants au millième près. La sentinelle est
  rendue au commit de la concordance ; une réouverture qui lit l'horloge dans la même milliseconde que ce `filed_at`
  aurait un `reopened_at` égal, non strictement postérieur, et resterait gelée. Borne ajoutée à l'AC-4 : si la
  concordance de l'année est déjà déposée (lue dans la transaction, sentinelle tenue) et que l'instant lu ne lui est pas
  strictement postérieur, `reopened_at = filed_at + 1 ms`. Une réouverture antérieure au dépôt n'est pas touchée (elle
  est regelée, C-0-16). Test : horloge figée sur le `filed_at` (AC-4, AC-7 (5)).*
- **Q-4a-1 — Annuler une réouverture sans déposer.** La conception ne prévoit aucun geste qui regèle une période
  rouverte sans nouveau dépôt ; un Administrateur qui rouvre par erreur laisse la période dégelée jusqu'au dépôt d'un
  rectificatif. Proposition : un geste « annuler la réouverture » (Administrateur, motif), permis seulement si
  l'instantané recalculé égale celui de la version rouverte et qu'aucun brouillon rectificatif n'existe. **Suivi : hors
  de cette story**, à tracer en issue par l'orchestrateur (« on trace toujours ») ; le manuel dit la limite.
- **Q-4a-2 — Corrections après la concordance annuelle** *(tranchée par C-0-12 ; la première rédaction refusait la
  réouverture)*. Une période se rouvre **même après** une concordance déposée, avec la `notice`
  `ANNUAL_RECONCILIATION_FILED` : l'art. 72 al. 2 LTVA et la conception (§ 4, « Erreur plus ancienne : décompte
  rectificatif de la période, jusqu'à prescription ») admettent la correction d'une erreur plus ancienne, et l'AFC
  accepte des rectificatifs « rétroactivement jusqu'à 5 ans » (`droit-tva.md` § 7.3) ; ce qui « ne se corrige plus »
  (AFC), c'est la concordance elle-même. Le moteur des gels le permet (84-2 Q-2-5). Reste un **risque de double
  déclaration** : le rectificatif déclare l'écart entier entre le grand livre et la version remplacée, dont une part a pu
  l'être par la concordance — signalé (notice, manuel), non empêché ; la notice donne les chiffres que la concordance a déclarés pour la période
(`declaredDelta`, arbitrage A2), sans retrancher quoi que ce soit du rectificatif. **Question au
  mainteneur** (Q-0-4) : faut-il, à terme, retrancher de l'écart d'un rectificatif ce que la concordance déclare déjà
  pour la période ? **Suivi : avertissement seul.**
- **Q-4a-3 — Prescription.** Signalée, jamais refusée : `PRESCRIPTION_LIKELY` (5 ans dès la fin de l'année civile ;
  une interruption que Kesh ne connaît pas peut la prolonger, art. 42 al. 1 LTVA) puis `PRESCRIPTION_ABSOLUTE` (10 ans,
  art. 42 al. 6 : aucune interruption n'y change rien, C-4a-12). **Suivi : avertissement seul.**

- **Q-4a-4 — Rectificatif d'une période restée rouverte au dépôt de la concordance** *(validation P3 ; C-0-14 confie
  à 84-5 le sort de ces périodes)*. 84-5 en fait la base de la concordance, qui déclare leurs corrections (C-5-3) ; un
  rectificatif ultérieur les redéclarerait avec certitude. Kesh ne le refuse pas (C-0-12, principe 5 : la loi admet
  le rectificatif jusqu'à la prescription, et une erreur neuve de cette période n'aurait pas d'autre voie, la version
  étant déjà `reopened`) ; il le signale par `ANNUAL_RECONCILIATION_FILED` avec `reopenedBeforeFiling: true`, à la
  création et au dépôt. **Suivi : avertissement seul** ; le texte de la notice `PERIOD_REOPENED` de 84-5 (« ne
  recevront plus de rectificatif ») et le gel par date d'une telle période (84-5 C-5-14 contre 84-2 Q-2-5) sont à
  aligner par ces fiches (« À reprendre ailleurs » de la validation P3). *(Remplacé par C-0-16 / harmonisation de
  l'epic, arbitrage A2 : au dépôt de la concordance, les versions `reopened` de l'année repassent `filed`
  (`mark_reopened_refiled_in_tx` de 84-1, appelée par 84-5) ; aucune période ne reste rouverte après ce dépôt, et le
  drapeau `reopenedBeforeFiling` disparaît.)* **Règle vivante** : une erreur trouvée après la concordance se corrige en
  rouvrant la période de nouveau (C-0-12) ; cette réouverture est postérieure au dépôt (`reopened_at > filed_at` de la
  concordance), si bien que la concordance ne gèle pas les dates de la période (84-2) ; le rectificatif est permis, à
  la création et au dépôt, avec la notice `ANNUAL_RECONCILIATION_FILED`, dont `declaredDelta` (`[{ box, amount }]`,
  calculé par 84-5) dit ce que la concordance a déjà déclaré pour la période. **Suivi : avertissement seul.**

## Notes de version (à assembler à la release)

- **Ajouté** — Le **décompte rectificatif** d'une période déposée : l'Administrateur rouvre la dernière version
  déposée, avec un motif inscrit au journal d'audit (`POST /api/v1/vat-returns/{id}/reopen`) ; la période et les
  écritures que cette version comptait sont dégelées, et elles seules ; un brouillon rectificatif de la période entière
  se prépare (`POST /api/v1/vat-returns/{id}/corrections`), son XML est en `typeOfSubmission = 2` ; à son dépôt, il
  remplace la version précédente, qui reste lisible avec son XML et ses pièces, et la période est de nouveau gelée.
  L'historique des versions d'une période se lit par `GET /api/v1/vat-returns?year=…&period=…`, et l'écart chiffre par
  chiffre entre deux versions est rendu au détail d'un rectificatif (`delta`), sans écriture comptable.
- ⚠️ **Limites** — une concordance annuelle ne se rouvre ni ne se corrige (`409 VAT_RETURN_NOT_REOPENABLE`,
  `annual_not_correctable`) ; une période se rouvre même après la concordance, avec un avertissement : le rectificatif
  déclare l'écart entier, dont une part a pu l'être déjà par la concordance (Q-4a-2) ; une réouverture ne s'annule pas
  sans déposer de rectificatif (Q-4a-1) ; les prescriptions (5 ans, 10 ans) sont signalées, non contrôlées ; la
  comptabilisation du delta suit avec « Comptabiliser et payer ».
- **Contrat de l'API** — ajouts seulement (deux routes, un filtre, des champs à la liste, un champ `delta`, codes
  `VAT_RETURN_NOT_REOPENABLE` et `VAT_RETURN_NOT_CORRECTABLE`).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (modèle A), mode non interactif.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-84/e844a/` : `cible1.log`, `cible2.log` (nextest ciblées),
`clippy-*.log`, `final.log` (première nextest complète, rouges de 84-3a), `final2.log` (nextest complète verte),
journal de `front.sh 4a final`.

### Completion Notes List

**Ce qui est livré.**
- `POST /api/v1/vat-returns/{id}/reopen` (`admin_routes`, `ensure_not_pat`) : 404 sur le pool avant le motif, motif
  trimé borné à 500 scalaires (clés `error-vat-return-reopen-motif-*`), transaction rejouée
  (`vat_returns::reopen`) : `lock_for_update_in_tx` d'abord, raison de refus jugée sur la ligne verrouillée
  (`raison_de_non_reouverture`, priorité `annual_not_correctable`), verrou optimiste, concordance lue après les verrous,
  `reopened_at` = `instant_de_reouverture` (milliseconde, `filed_at` + 1 ms si nécessaire), notices
  (`notices_de_reouverture`), `mark_reopened_in_tx` de 84-1 (son `NonRouvrable` démêlé avant le bras générique), audit
  `vat_return.reopened` (`year, period, revision, kind, motif, notices, replaced_reopened_at, replaced_reopen_reason`).
  Réponse : le détail et `notices`.
- `POST /api/v1/vat-returns/{id}/corrections` (groupe de `POST /`, `EXIGENCE_DEPOSER`) : 404, transaction rejouée
  (`vat_returns::create_correction`), `lock_for_update_in_tx`, `not_reopened` jugé par la route (seul émetteur),
  verrou optimiste, puis `creer_brouillon_in_tx` de 84-3a (`Correction`, `supersedes_id`, arrondi de la version
  rouverte), notices d'état, audit `vat_return.created` (détails de 84-3a factorisés dans `details_de_creation`, plus
  `supersedes_id`, `notices`). `201`, détail avec `delta` et `notices`, `Location`.
- Dépôt (`POST /{id}/file`, 84-3a) : pour un rectificatif, notices d'état à la réponse, audit enrichi de
  `supersedes_id`, `notices`, `delta_totals` (`delta_totals_pour_audit`, snake_case). L'initial reste inchangé
  (`notices: []`).
- Service `depots_tva.rs` : `Notice { code, params, message }`, `NOTICE_CODES`, `notice_de_prescription`,
  `raison_de_non_reouverture`, `refus_de_reouverture`, `concordance_deposee_in_tx`, `notices_d_etat`,
  `notices_de_reouverture`, `instant_de_reouverture`, `delta_totals_pour_audit`, `DeltaDuDepot`, `delta_du_depot` ;
  détail : `delta` ; liste : filtre `period` (`0..=12`) et champs `filedBy`, `filedByLabel`, `supersedesId`,
  `supersededById`, `reopenedAt`, `reopenedBy`, `reopenedByLabel`, `reopenReason` (libellés lus une fois par auteur).
- `AppError::VatReturnNotReopenable { reason, year, period, revision }`, message par raison (quatre locales).
- `kesh-core` : la fonction de delta existait (84-3a, C-3a-23) ; ajout des tests de propriété sur le générateur
  (`previous + delta = current`, `delta(a, a) = 0`, antisymétrie) et d'une ligne par taux présente d'un seul côté.
- `kesh-db` : **aucune modification** (T3 : les fonctions de 84-1 suffisent ; la concordance déposée se lit par
  `list_by_year_on`). T5 : `filed_freeze_facts_in_tx` ne retient que `filed` pour `filed`/`counting` et rend les
  `reopened` hors `annual` à `reopened` (lu dans `kesh-db/src/repositories/vat_returns.rs`, branches « `status ==
  Filed` » puis « `Reopened && kind != annual` ») — rien à corriger.
- Registres : `ACTIONS` (`vat_return.reopened`), `audit_route_registry.rs` (deux routes `Traced`,
  `SansEcritureAuJournal`, point (vi) : 45 rejouées ; comptes recomptés par la garde : 190 routes lib, 181 tracées,
  156 sans écriture, 195 avec les routes de test), `admin_pat_denied_e2e.rs` (70 couples, répartition (15, 55)),
  `securite.tex` (« 181 des 190 », « 181 + 4 + 5 = 190 », route de réouverture fermée aux clés), gardes G8 de
  `kesh-i18n` (cinq clés exemptées, union avec les trois de 84-3a : 25).
- i18n quatre locales, bloc `# Story 84-4a` : quatre raisons, deux motifs, cinq notices (`vat-return-notice-*`),
  libellé d'audit. La notice d'exercice clos dit la borne et l'ordre exigés par la garde G8.
- Docs : `docs/api-external.md` (§ « Corriger un décompte déposé », tableau des familles) ; manuel FR,
  `\subsubsection{Corriger un décompte déposé}\label{sec:decompte-tva-corriger}` après `sec:depot-tva` ;
  `securite.tex`. Aucun PDF.

**Gates réellement exécutés** :
- `cargo fmt --all -- --check` : vert (à `2955f9ad8`).
- `cargo clippy --workspace --all-targets -- -D warnings` : vert (`clippy-final.log`, à `88d29c841`) ; ensuite, seuls
  deux fichiers de test Rust ont changé (constante 195 d'`audit_route_registry.rs`, union des `EXEMPTEES` de
  `loader.rs`), compilés par la nextest qui suit, **sans clippy rejoué** (compilation Rust interdite par
  l'orchestrateur, disque).
- nextest complète, profil ci, place 1 : **8656 exécutés, 8656 passés, 27 ignorés** (`final2.log`, à `2955f9ad8`,
  dernier commit de code). La précédente (`final.log`, à `88d29c841`) : 8646/8656, rouges de 84-3a
  (`date_du_jour_garde` ×7, gardes G8 ×2) et un compte du registre (195), corrigés depuis.
- nextest ciblées : `cible1` 1190/1197 puis `cible2` 1193/1197 (comptes et 84-3a, corrigés).
- `front.sh 4a final` (catalogues `.ftl` touchés) : chiffres au rapport `done/dev-4a.md`.
- E2E Playwright : aucun (aucun écran, aucune spec touchée — AC-21, T9).

**Écarts à la fiche et au prompt.**
1. *Tests d'abord, rouges non constatés* : tests écrits et commités avant le code (`788bc149f`), mais non exécutés en
   rouge (verrou lourd de la station occupé ; le lancement a été arrêté pour ne pas bloquer le code). Aucune mutation de
   la liste prescrite n'a été jouée (verrou, puis compilation interdite). Au relu, les mutations 1 à 8 et 10 sont visées
   par des assertions directes des tests e2e ; la 9 (verrous retirés) par le test de concurrence seulement.
   *(Corrigé à la revue de code P1, M1 : faux — la mutation 9 **survivait** au test de concurrence, car
   `mark_reopened_in_tx` reprend lui-même les verrous et la défense de la route convertit le refus de 84-1 en
   `already_reopened` ; et l'ordre « concordance et instant lus après les verrous » (C-4a-16) n'était gardé par aucun
   test, l'horloge des tests étant arrêtée. Test ajouté à la remédiation :
   `la_reouverture_lit_la_concordance_et_l_instant_apres_les_verrous`, qui rougit sous la mutation 9 et sous une
   lecture de la concordance avant les verrous — par raisonnement sur le code, la mutation n'a pas été jouée.)*
2. *Édition par script* : plusieurs fichiers source (`depots_tva.rs`, `routes/vat_returns.rs`, `errors.rs`, `lib.rs`,
   les quatre `.ftl`) ont été modifiés par des scripts de remplacement exact (unicité vérifiée) et `cargo fmt`, contre
   la consigne « outil d'édition seulement ». Diff relu.
3. `declaredDelta` vaut `[]` (C-4a-18) : 84-5 le calculera ; le test « non vide » de l'AC-8 passe à 84-5.
4. AC-17 (4) et (5) (concurrence avec le dépôt d'une concordance) : portés à 84-5.
5. AC-8 (5) « paire brouillon existant et formulaire indisponible » : non testée (le réglage d'une année déposée ne
   se change plus, `VAT_YEAR_FILED`) ; l'ordre est celui de `creer_brouillon_in_tx`, appelé tel quel.
6. Le refus `superseded` ne cite pas le numéro de la dernière version (« rouvrez la dernière version déposée »).
7. Les tests de bout en bout posent la concordance par SQL et recopient quatre petits assistants (C-4a-19).
8. Les notices portent `message` en plus de `code` et `params` (C-4a-17, ajout de champ).

**Choix** : C-4a-17 à C-4a-20, versés au registre par union.

### File List

- `crates/kesh-api/src/routes/vat_returns.rs` (modifié)
- `crates/kesh-api/src/services/depots_tva.rs` (modifié)
- `crates/kesh-api/src/services/depots_tva_tests.rs` (modifié)
- `crates/kesh-api/src/errors.rs` (modifié)
- `crates/kesh-api/src/lib.rs` (modifié)
- `crates/kesh-api/src/audit_labels.rs` (modifié)
- `crates/kesh-api/tests/vat_returns_corrections_e2e.rs` (neuf)
- `crates/kesh-api/tests/admin_pat_denied_e2e.rs` (modifié)
- `crates/kesh-api/tests/audit_route_registry.rs` (modifié)
- `crates/kesh-core/src/accounting/vat_returns_tests.rs` (modifié)
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` (modifiés)
- `crates/kesh-i18n/src/loader.rs` (modifié)
- `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
  `docs/manual/fr/chapitres/administration/securite.tex` (modifiés)
- `_bmad-output/implementation-artifacts/epic-84-choix-autonomes.md` (C-4a-17 à C-4a-20)

## Change Log

- 2026-12-07 — Fiche créée (bmad-create-story, mode non interactif), statut `drafted`.
- 2026-12-07 — **Validation P1** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 12 MEDIUM, 8 LOW**, tous de la
  fiche d'origine (aucun recyclage : première passe). Remédiés dans la fiche : ordre des verrous aligné sur C-0-8
  (société, `vat_years`, `vat_returns`, écritures ; AC-13, C-4a-4 remplacé) ; `404 VAT_RETURN_NOT_FOUND` (C-0-10 ;
  AC-1, AC-8, AC-16, AC-18) ; brouillon déjà présent → `VAT_RETURN_DRAFT_EXISTS` de 84-1/84-3a, `VAT_RETURN_NOT_CORRECTABLE`
  réduit à `not_reopened` (AC-8, AC-17, AC-21, C-4a-2) ; noms des gels de 84-2 (`Gel::VatReturnFrozen`,
  `Gel::VatPeriodFiled`, `filed_freeze_facts_in_tx` ; AC-7, T5, Dev Notes) ; Dépendances recalées sur les fiches
  écrites (D-1 : fonctions de 84-1 réemployées, unicité `current_slot` et non `revision` ; D-2 ; D-3 : écarts de 84-3a ;
  D-4 : 84-5 tranche les périodes rouvertes, conception § 4 ; D-7 : 83-5b requise par 84-3a) ; T3 « réemployer, ne pas
  refaire » ; une seule fonction de delta dans `kesh-core` sur `InstantaneDecompte` (AC-11, C-4a-10) ; registre des
  routes `SansEcritureAuJournal` et non `Rejouee` (AC-13, AC-20, C-4a-11) ; ordre des contrôles et refus de la création
  de 84-3a au rectificatif, verrou optimiste de la version rouverte par la route, `amount_due` `NULL` (AC-8) ; forme de
  la liste filtrée par période (AC-16) ; priorité des raisons de refus (AC-3) ; motif de l'AC-5 corrigé (84-2 C-2-8)
  et Q-4a-2 posée en question au mainteneur (art. 72 al. 2 LTVA, conception § 4). LOW remédiés : `amountDue` retiré
  de l'audit du dépôt et précisé (C-0-9) ; `totals` complétés ; diff des XML « à en-tête égal » ; AC-17 (1)
  déterministe ; pièces de 84-6a sur une version remplacée ; `403` en tête de l'ordre ; lignes `xml.rs:85` et
  `audit_labels.rs:76`. LOW non remédié : prescription absolue (10 ans) non distinguée de la relative (signalée au
  rapport). Statut : `drafted` (des MEDIUM ont été rendus : passe suivante requise).
- 2026-12-07 — **Validation P2** (passe complète, modèle B) : **0 CRITICAL, 0 HIGH, 7 MEDIUM, 7 LOW**. Sept MEDIUM : un
  de la fiche d'origine (prescription absolue absente), six venus de la P1 ou de l'écart entre la P1 et les décisions
  postérieures du registre (recyclage : refus de réouverture après concordance maintenu par la P1 alors que C-0-12 le
  remplace ; `amountDue` du delta contraire à C-0-11 ; patron de verrou de société et nom `filed_freeze_facts_in_tx` écrits à la
  P1 sans être confrontés au code et à 84-1/84-2 ; casse des `details` d'audit). Remédiés dans la fiche : **C-0-12
  appliqué** (AC-3 : quatre raisons ; AC-5 : la réouverture n'est jamais refusée pour cause de concordance, elle donne la
  notice `ANNUAL_RECONCILIATION_FILED` ; AC-7 (5), AC-17 (4), mutation 5, Q-4a-2 tranchée, D-4, notes de version, C-4a-14) ;
  risque de double déclaration du rectificatif après concordance signalé (AC-6, AC-8) ; delta sans `amountDue`, fonction
  nommée `delta_entre_instantanes` (AC-11, C-4a-13) ; AC-13 recalée sur le code (`acquire_company_sentinel_lock`,
  `bank_accounts.rs:2165` et non un `verrouiller_societe` privé de `mcp_prompts.rs`), verrous pris par les fonctions de
  84-1, ligne `vat_years` absente = verrou d'intervalle et non `Internal` (84-1, 84-3a C-3a-11) ; `details` d'audit en
  snake_case (84-3a AC-15) ; prescription absolue ajoutée (`PRESCRIPTION_ABSOLUTE`, C-4a-12). LOW remédiés : garde
  « remplacée toujours rouverte » retirée de l'AC-14 (déjà dans `mark_filed_in_tx`, DRY) ; paiement de 84-6a retiré de
  l'AC-14 (C-0-11) ; forme courte de la liste renvoyée aux champs de 84-3a (`computedAmountDue`) ; décompte des 69
  constructeurs d'`admin_routes` à recompter (AC-19) ; `404 VAT_PERIOD_NOT_FOUND` et `creer_brouillon_in_tx` nommés à
  l'AC-8 ; `fiscalYearNames` (liste) ; D-1/D-3 mis à jour sur 84-1 et 84-3a validées. Noms de lectures de gel corrigés
  (T5, D-2, AC-7). Statut : `drafted` (des MEDIUM ont été rendus : passe suivante requise).
- 2026-12-07 — **Validation P3** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 7 MEDIUM, 7 LOW**. MEDIUM : trois
  venus de la P2 (recyclage ou omission de la remédiation : ordre C-0-13 non appliqué à l'AC-13 alors qu'il précédait
  la P2 ; `params` de `ANNUAL_RECONCILIATION_FILED` et notice au dépôt non alignés sur 84-5 AC-15 ; `delta: { totals }`
  de l'audit en camelCase contre la règle snake_case posée par la P2) ; quatre de la fiche d'origine (ordre des refus
  de l'AC-8 contraire à celui de `creer_brouillon_in_tx` de 84-3a, brouillon existant jugé après le formulaire ;
  rectificatif d'une période restée rouverte au dépôt de la concordance non traité, C-0-14 ; arrondi du rectificatif
  non dit ; libellés d'auteur `filedByLabel`/`reopenedByLabel` absents de l'historique, attendus par 84-4b). Remédiés :
  AC-13 à l'ordre C-0-13 (exercices avant `vat_returns` au dépôt ; C-4a-4 annoté) ; AC-6 (`params` `{ year,
  annualReturnId, filedAt, reopenedBeforeFiling }`, `declaredDelta` ajouté par 84-5 ; notices d'état aussi au dépôt,
  une seule fonction) ; AC-8 (ordre de 84-3a : formulaire, puis brouillon existant, puis XML ; arrondi de la version
  rouverte, C-4a-15 ; version rouverte avant la concordance signalée, Q-4a-4) ; AC-14 (`delta_totals` en snake_case par
  conversion nommée, `supersedes_id` au lieu de `superseded_id`, notices au dépôt) ; AC-16 (libellés d'auteur) ; AC-4
  (libellé à la réponse). LOW remédiés : colonnes intactes nommées (cinq et `updated_at`, AC-4, AC-14, tests) ; D-3
  sans la garde retirée par la P2 ; C-4a-9 « trois notices » ; delta à l'échelle des instantanés (quatre décimales) ;
  C-0-15 cité (AC-10, AC-14 « sans accusé ») ; T3 « et non plus un refus » ; clés `kind`/`revision` déjà portées par
  84-3a. Incohérences d'autres fiches signalées au rapport de la passe (84-1, 84-2, 84-3a, 84-4b, 84-5). Statut :
  `drafted` (des MEDIUM ont été rendus : passe suivante requise).
- **2026-12-07 — Harmonisation de l'epic (orchestrateur)** — Fiche alignée sur la table des interfaces de
  l'harmonisation et sur C-0-16 (arbitrages A1, A2, A3). **C-0-16 / A2** : aucune période ne reste rouverte après le
  dépôt d'une concordance (84-5 la regèle, `Reopened → Filed`, `mark_reopened_refiled_in_tx` de 84-1) ;
  `ANNUAL_RECONCILIATION_FILED` porte `{ year, annualReturnId, filedAt, declaredDelta }`, `reopenedBeforeFiling`
  retiré, `declaredDelta` = `[{ box, amount }]` non nuls calculé par 84-5 depuis `InstantaneDecompte.annual` (AC-6) ;
  rectificatif d'une période déclarée par la concordance permis avec cette notice (AC-8, Q-4a-4 annotée « remplacé »
  avec sa règle vivante, Q-4a-2) ; règle du gel de la concordance écrite comme 84-2 (`reopened_at > filed_at`, AC-5,
  AC-7 (5), T5, D-2) ; D-4 réécrite (dépôt de la concordance qui regèle) ; AC-17 (4) et inventaire (point 5) complétés ;
  `declared_delta` ajouté par 84-5 aux `details` de `vat_return.reopened` (AC-4). **Gel** : lectures
  `filed_returns_counting_entries_in_tx`/`filed_returns_covering_in_tx` remplacées par `filed_freeze_facts_in_tx`
  (84-2, module de 84-1, paramètre `Lecture` ; AC-7, T5, D-2). **Delta** : 84-3a réemploie `delta_entre_instantanes`
  (AC-11, D-3, C-4a-10). **Refus de 84-1** nommés (`DbError::VatReturnRefused(RefusDecompte::NonRouvrable { status,
  kind })`, `RefusDecompte::NonCorrigeable { status, kind, revision }`), démêlés par la route avant le bras générique
  `vat_return_db_refusal`, `details.reason` calculé par elle (AC-3, AC-8, AC-14, T4, D-1). **A3** :
  `creer_brouillon_in_tx(tx, acces, horloge, year, period, kind, supersedes_id, arrondi)`, la révision venant de
  `controler_creation`, bâtie sur `enregistrer_brouillon_in_tx` (AC-8, D-3). **Verrous** (C-0-8, C-0-13) : rangs 1 à 5
  de la table, `lock_for_filing_in_tx` aligné, rang 4 = toute l'année au dépôt d'une concordance ; les verrous sont ceux
  de 84-1, que la story ne refait pas (AC-13, tests `kesh-db`) ; `lock_for_update_in_tx` ajouté à D-1. **Noms** :
  `notices_d_etat(...)` et `delta_totals_pour_audit(&DeltaDecompte) -> serde_json::Value` dans
  `services/depots_tva.rs` (AC-6, AC-14, T4). **Manuel** : la story crée la sous-section « Corriger un décompte
  déposé », `\label{sec:decompte-tva-corriger}`, sous `sec:decompte-tva` après `sec:depot-tva`, avec les règles
  (réouverture, rectificatif, prescription) ; 84-4b la complète par l'écran (AC-22, T8). Statut inchangé : `drafted`.
- 2026-12-07 — **Validation P4 (ciblée sur l'harmonisation)** — passe ciblée, modèle C : **0 CRITICAL, 0 HIGH, 2
  MEDIUM, 5 LOW** avant remédiation. MEDIUM, tous deux écrits par l'harmonisation : (1) AC-8 (3), T4, D-1 faisaient
  démêler par la route `NonCorrigeable` avant le bras générique, alors que la création passe par
  `creer_brouillon_in_tx`, qui rend des `AppError` (84-3a) : démêlage irréalisable, défense inatteignable ; remédié (la
  route est seul émetteur du corps `not_reopened`, la défense sort par le bras générique ; le démêlage reste à la
  réouverture et au dépôt, où le handler appelle lui-même `mark_reopened_in_tx` / `mark_filed_in_tx`) ; (2) la règle
  « toute réouverture vivante est postérieure à la concordance » (AC-5, Q-4a-4, C-0-16) tenait de l'ordre des verrous, non
  des instants, alors que 84-2 compare `reopened_at > filed_at` strictement (DATETIME(3)) : remédié par C-4a-16 (instant
  lu après les verrous, AC-4) et le test d'horloge (AC-4, AC-7 (5)). LOW remédiés : phrase de l'AC-22 tronquée par
  l'harmonisation ; quatrième transition `reopened → filed` (84-5) absente du cycle de vie ; inventaire et D-6 sans
  « `annual` compris » (table des interfaces) ; scénario A12 (concordance contre `POST /corrections`) sans test, AC-17 (6) ;
  Piège « Horloge ». Valeur grepée : `reopenedBeforeFiling`, `filed_returns_`, `ecart_des_chiffres`, `superseded_id`,
  `VatReturnFiled`, `amountDue` — seules occurrences restantes dans des entrées historiques ou annotées. Citations
  relues au code (`lib.rs:333`, `:583`, `retry.rs:40`, `bank_accounts.rs:2165`, `audit_route_registry.rs:604/624`,
  `admin_pat_denied_e2e.rs:46/112/825`, `vat_form.rs:109`, `model.rs:69`, `fiscal_years.rs:549-579`, `securite.tex:70`,
  `rapports-comptables.tex:521`). Incohérences d'autres fiches : voir le rapport. Statut : `drafted` (deux MEDIUM
  rendus : une passe de plus est requise, § Review Iteration Rule).
- 2026-12-07 — **Validation P5 (ciblée sur la P4)** — passe ciblée, modèle C : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW**
  au-dessus de LOW. MEDIUM : la borne `reopened_at > filed_at` (AC-4, AC-7 (5), C-4a-16) est posée comme invariant
  absolu, alors que la sentinelle est rendue au commit de la concordance et que l'horloge n'a qu'une précision de la
  milliseconde (DATETIME(3)) : une réouverture dans la même milliseconde aurait `reopened_at = filed_at`, non strictement
  postérieur, et resterait gelée. Remédié : borne `filed_at + 1 ms` lue dans la transaction (AC-4), test à horloge figée
  sur le `filed_at` (AC-4, AC-7 (5)), C-4a-16 annoté. Les autres remédiations de la P4 ont été relues au code et aux
  fiches (`creer_brouillon_in_tx` 84-3a L217-222 rend des `AppError` ; `C-0-14`, `A12` dans `interfaces-partagees.md`
  L140 ; `84-2` L149 et L760) : justes, sans défaut introduit. Incohérences d'autres fiches signalées au rapport, non
  remédiées ici. Statut : `drafted` (un MEDIUM rendu : une passe de plus est requise, § Review Iteration Rule).
- 2026-12-07 — **Validation P6 (ciblée sur la P5)** — passe ciblée, modèle C : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW**.
  Remédiation de la P5 (borne `filed_at` + 1 ms, AC-4, AC-7 (5), C-4a-16) relue : juste (comparaison stricte de 84-2
  L149, DATETIME(3), sentinelle tenue), cohérente avec C-0-16 ; aucune copie restante de l'ancienne formulation (grep
  de `milliseconde`, `strictement post`, `+ 1 ms`). LOW remédié : le registre C-0-16 annoté dit que l'audit
  `vat_return.reopened` consigne l'instant et le motif remplacés d'une version regelée qui se rouvre, et la fiche ne le
  disait pas : `replaced_reopened_at` et `replaced_reopen_reason` ajoutés aux `details` (AC-4, test des deux cas) ;
  « même règle » ambigu retiré, test d'égalité des instants ajouté à l'AC-4. Statut : `ready-for-dev`.
- 2026-12-08 — **Développement (étape 0)** — Lectures et suites données :
  - `reprises-croisees.md` l. 62 : « `delta_entre_instantanes` / `DeltaDecompte` livrés par 84-3a dans kesh-core
    (C-3a-23) — 84-4a les réemploie ; `AppError::VatReturnNotCorrectable` et sa clé déclarés par 84-3a (C-3a-26) » →
    réemployés tels quels (T2 réduit aux tests de propriété ; aucun code de delta écrit).
  - `reprises-croisees.md` l. 61 : « la route de réouverture borne le motif à 500 caractères » → AC-2 (`MOTIF_MAX`).
  - `reprises-croisees.md` l. 47, 55, 59 : « `vat_return.reopened` consigne la réouverture précédente écrasée (motif,
    instant) » → `replaced_reopened_at`, `replaced_reopen_reason` (test `la_reouverture_d_une_version_regelee…`).
  - `reprises-croisees.md` l. 52, 57 : instant lu après les verrous, `filed_at` + 1 ms → `instant_de_reouverture`.
  - `interfaces-partagees.md` l. 32 (`lock_for_update_in_tx`, `mark_reopened_in_tx(tx, company_id, id,
    expected_version, user_id, reopened_at, reason)`, `mark_filed_in_tx`) : signatures conformes au code de 84-1
    (`kesh-db/src/repositories/vat_returns.rs`) ; appelées sans les doubler.
  - `interfaces-partagees.md` l. 52 (`creer_brouillon_in_tx(tx, acces, horloge, year, period, kind, supersedes_id,
    arrondi)`) : conforme (`arrondi: Option<bool>`, passé `Some(round_payable_to_5ct)` de la version rouverte).
  - `interfaces-partagees.md` l. 66-68 (routes, refus, notices `[{ code, params }]`) : appliqués ; `message` ajouté
    (C-4a-17).
  - `interfaces-partagees.md` l. 43 (`filed_freeze_facts_in_tx`) et T5 : la lecture ne retient que `filed` pour les
    gels, `reopened` hors `annual` pour l'exception — conforme, rien à corriger.
  - `interfaces-partagees.md` l. 34 (`year_has_filed_period`, `filed_at IS NOT NULL`) : conforme (D-6, inventaire
    point 2, résolu).
  - Inventaire des sites qui choisissent une version (Dev Notes) : 1 gel — résolu (`filed`) ; 2 garde des réglages —
    résolu (`filed_at IS NOT NULL`) ; 3 liste/statut de 84-3a — résolu (`statut_de_la_periode`, version la plus haute
    `filed`/`reopened`) ; 4 refus d'un initial (84-3a, `controler_creation`) — résolu (testé : période déposée et
    rouverte → `VAT_RETURN_ALREADY_FILED`) ; 5 concordance (84-5) — absente, angle mort assumé jusqu'à 84-5 ; 6
    `.keshbackup` — toutes les versions (84-1) ; 7 export de souveraineté — toutes les versions (84-1).
  - Aucune contradiction avec une décision C-0-* relevée.
- 2026-12-08 — **Développement** — Tests (`788bc149f`), code (`ee9125ea1`), docs (`e94874b1d`), comptes et gardes
  (`6f1c684cc`, `8f01156ed`) ; 84-3a fusionnée trois fois (`8e31e43f7`, `308823cd2`, `9c65bc664` ; conflit
  `loader.rs` résolu par union). Gates et écarts : Dev Agent Record. Statut : `review`.
- 2026-12-09 — **Validation ciblée C-0-20** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de l'orchestrateur `84f267a90` (propagation de C-0-20). **Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW.** MEDIUM remédié : AC-10 disait l'accusé « toujours possible depuis C-0-15 » ; la formule porte désormais l'exception du réglage de l'année changé (refus de certitude, C-0-20). Vérifié sans écart : le renvoi à 84-3a pour `VAT_RETURN_STALE` et `acknowledgeStale` (AC-10 hérite de la règle amendée de 84-3a). Axes non exercés : pas de compilation, pas de test. Statut inchangé (`ready-for-dev`). *(Annoté le 2026-12-09 à la fusion de l'epic dans la branche de développement : la
  fiche était déjà en `review` sur cette branche ; statut gardé.)*
- 2026-12-09 — **Revue de code P1** (passe complète, modèle A ; rapport hors dépôt `84-4a-review-p1.md`) :
  **0 CRITICAL, 0 HIGH, 2 MEDIUM, 8 LOW.** Avant la remédiation : fusion d'`epic/tva-4-depots` (`63b7229fb`, 84-3a
  fusionnée, C-0-20 propagée ; `baeaeda39`, conflits résolus par union, `sitesTotal` 4938 relevé par la garde) ;
  `reprises-croisees.md` lu : C-0-20 vaut pour le dépôt d'un rectificatif (même chemin `POST /{id}/file` ; aucun test ni
  texte de 84-4a ne suppose un réglage changé accusable, vérifié) ; `VAT_RETURN_NOT_REOPENABLE` ajouté au tableau de la
  § 10 d'`api-external.md` et à `AUTRES_CODES_VAT` de `vat-refusals.test.ts` ; `interfaces-partagees.md` aligné sur
  `entete_fige_de_la_societe` à cinq arguments (84-5 l'était déjà).
  - **M1** (prémisse vérifiée : `mark_reopened_in_tx` reprend `lock_for_update_in_tx`, la défense de la route convertit
    `NonRouvrable` en `already_reopened`) — corrigé : Dev Agent Record annoté (la mutation 9 survivait), et test neuf
    `la_reouverture_lit_la_concordance_et_l_instant_apres_les_verrous` (une transaction tient la sentinelle et pose une
    concordance déposée après l'horloge ; la réouverture attend, puis rend la notice et `reopened_at = filed_at + 1 ms`).
    Il rougit, par raisonnement sur le code, sous la mutation 9 et sous une lecture de la concordance ou de l'instant
    avant les verrous ; **aucune mutation jouée**. Le scénario symétrique (réouverture d'abord, puis dépôt de la
    concordance qui regèle) reste à 84-5 (AC-17 (4)).
  - **M2** — corrigé : tests neufs `le_rectificatif_perime_et_la_version_rouverte` (AC-10 rectificatif périmé sans accusé →
    `409 VAT_RETURN_STALE` ; AC-14 rien ne reste : remplacée `reopened`, version inchangée, rectificatif `draft`, aucun
    `vat_return.filed` de plus ; puis accusé → `superseded` ; AC-16 `/lines` et `/xml` d'une version `reopened` ; AC-20
    `GET /audit-log` rend `actionLabel` traduit et `details.motif`), `la_reouverture_degele_attributs_et_recodage` et
    `…_sous_la_concordance` (AC-7 (1) et (5) : `PATCH …/line-attributes` et recodage refusés avant, admis après la
    réouverture ; le T2 refusé sous la concordance).
  - **L1** corrigé : `supersededById` ne retient qu'une version déposée (`filed_at` non nul) ; doc API alignée ; test.
  - **L2** corrigé côté API (`declaredDelta` vide tant que la concordance n'est pas servie) ; le manuel, qui décrit la
    release complète (84-5 comprise), est à recontrôler à l'intégration de l'epic.
  - **L3** corrigé : statut du rectificatif établi (exercice rouvert le temps du geste), notices asserties à la création
    **et** au dépôt.
  - **L4** corrigé : les quatre messages de refus comparés (quatre distincts).
  - **L5** corrigé : le refus `superseded` nomme la dernière version déposée (clé
    `error-vat-return-not-reopenable-superseded-latest`, quatre locales, exemptée des gardes G8 — 26) ; test.
  - **L6** rejeté : prémisse fausse — `periode_du_filtre` rend « `period : « x » n'est pas une période de 0 à 12` », la
    forme exacte de `champ` (`vat_settings.rs:303-305`, `{nom} : {message}`).
  - **L7** (discipline) : déclaré ; clippy workspace rejoué au commit de la remédiation.
  - **L8** hors périmètre : texte d'issue au rapport de remédiation.
  - En plus (patron de 84-3a, revue P1 L8) : les réponses de la réouverture et du rectificatif sont bâties depuis
    l'enregistrement lu dans la transaction (`detail_de_l_enregistrement`).
  Gates réellement passés, au commit de code `f55d16827` : `cargo fmt` vert ; clippy workspace vert (`clippy-p1.log`) ;
  nextest ciblée 1077/1077 (`cible-p1`) ; **nextest complète 8666/8666, 27 ignorés** (`review-p1b`, après `cargo clean
  -p kesh-import -p kesh-payment` : la première, `review-p1`, rendait 25 rouges de fixtures introuvables, cible
  déplacée depuis un worktree supprimé) ; `front.sh` vert : check, lint-i18n, build, test:unit 8179/8179 (456 fichiers).
  Statut : `review`.
- 2026-12-09 — **Revue de code P2** (passe ciblée sur la remédiation de la P1, modèle B ; rapport hors dépôt
  `84-4a-review-p2.md`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**, tous du périmètre, corrigés en un lot :
  - **L1** (sur-déclaration) — l'entrée « Revue de code P1 » ci-dessus disait le test rouge sous « une lecture de la
    concordance **ou de l'instant** avant les verrous » : seule la concordance est discriminante ; l'horloge des tests
    étant arrêtée, l'instant lu avant ou après les verrous est le même, et l'ordre de sa lecture n'est gardé que par le
    code (horloge qui avance : 84-5). Le doc-comment du test le dit désormais ; l'entrée P1 n'est pas réécrite.
  - **L2** — test neuf `le_refus_superseded_nomme_la_derniere_de_trois_versions` (r1 → r2 → r3 : rouvrir r1 ou r2 nomme
    la version 3, ni la première trouvée, ni une version remplacée).
  - **L3** — **mutation 9 jouée une fois** : lecture de la version par `find_by_id` sur le pool au lieu de
    `lock_for_update_in_tx` dans `rouvrir`. Résultat (`e844a/mutation9.log`) : 
    `la_reouverture_lit_la_concordance_et_l_instant_apres_les_verrous` **rouge** (notices `[]` au lieu de
    `["ANNUAL_RECONCILIATION_FILED"]`, trois essais), `deux_reouvertures_et_deux_rectificatifs_simultanes` **vert** (comme
    la P1 l'avait établi). Code rétabli à l'identique (`git diff` de la production vide) avant les gates.
  Aucun code de production touché par cette remédiation (test et fiche seuls). Gates réellement passés (au commit
  `1e2a5207a`) : `cargo fmt` vert ; clippy workspace vert (`clippy-p2.log`) ; nextest ciblée
  `binary(vat_returns_corrections_e2e)` **15/15** (`review-p2`). Statut : `review`.
- 2026-12-09 — **Revue de code P3 (ciblée sur la P2, modèle C)** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, aucun en production. LOW-1 : le test à trois versions ne départage pas « compte aussi les `superseded` » de « dernière déposée » (mêmes valeurs sur tout état atteignable) — limite assumée, aucun état atteignable ne les sépare. LOW-2 : l'entrée P2 écrit « trois essais » pour la mutation 9, le journal `mutation9.log` n'en porte qu'un (annoté ici, l'entrée P2 n'est pas réécrite). Boucle close (aucun finding au-dessus de LOW, aucune production touchée depuis la P1). Fusionnée dans l'epic (orchestrateur).
