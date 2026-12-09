# Story 82-3b : Recodage — les lignes sans code, proposées puis recodées par lots (serveur)

Status: done

<!-- Fille de `82-3-recodage-defauts-application.md` (mère `split`, 2026-12-05, choix C-82-3-1). Fiche écrite le
     2026-12-05 par l'agent de fiche de l'Epic 82 (bmad-create-story, mode non interactif), sur `epic/82-saisie-recodage`
     à `e23b2671d`. Les lignes citées valent à `e23b2671d` pour la branche de l'epic, à `816e77980` pour
     `epic/tva-8-gels` et à `d8b50bd2a` pour `story/tva1-4a-ligne-codee-schema` ; elles se relisent à T0. Statut
     `drafted` jusqu'à la clôture de la boucle de validation. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 ; fichier `_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Conception** : § 0 (principes 1, 3, 4, 6), § 1.3 (ordre de proposition, groupes), § 7.2, § 7.3, § 8 (points 2 et 4,
et « le recodage refuse ce que refusent les gels »), § 9.2 (ligne TVA-2 : « route de recodage »), § 11 (risques 5, 7, 8),
§ 12 ligne TVA-2.3. **Branche** : `story/82-3b-recodage-application-serveur`, partie de `epic/82-saisie-recodage`.
**Issues** : aucune (`refs` seulement si une issue naît en cours de route ; aucun mot-clé de fermeture). **Migration** :
**aucune**. **Type** : ajout au contrat de l'API (deux routes neuves), release `c`.

**Modules touchés (crates Rust et paquets npm) : quatre, plus un fichier de test du frontend (cinq, C-82-3b-19)** — `kesh-core` (première année assujettie réglée, attribution
des groupes, classement d'une ligne candidate : fonctions pures), `kesh-db` (lecture paginée des lignes sans code, faits
de gel d'écran en lot, orchestration du lot), `kesh-api` (deux routes, registres, documentation), `kesh-i18n` (messages
serveur). L'écran est la fille 82-3c. **Plus** un fichier de test du **frontend** (classement des quatre codes `VAT_RECODING_*` dans la garde de 81-5a, AC-5, C-82-3b-19) : **cinq** modules, **à** la borne, non au-dessus ; pas de découpage de plus.

## Dépendances

⛔ **Aucun développement ne commence avant que les stories marquées « exigée » soient fusionnées dans
`epic/82-saisie-recodage`** (directement, ou par la fusion de leur branche d'epic). T0 relit au code ce que la fiche en
attend ; tout écart s'écrit au Change Log avant la première ligne de code.

| Story | Exigée pour | Ce que la fiche en attend | État au 2026-12-05 |
|---|---|---|---|
| **82-2** (geste « attributs de ligne » ; **en cours de découpage** en 82-2a, serveur, et 82-2b, écran : la fiche serveur est `82-2a-attributs-de-ligne-serveur.md`, relue à la validation P1 de cette fiche) | l'application (AC-4), les contrôles à blanc (AC-3) | `crates/kesh-db/src/repositories/line_attributes.rs` : `apply_in_tx(tx, &Ctx { company_id, acteur, may_acknowledge, acknowledge, books_locked_through }, &[EntryAttributesChange]) -> Result<Vec<AppliedEntry>, LineAttributesError>` (AC-9 de sa fiche : l'appelant ouvre la transaction, prend la sentinelle **une fois** par `lock_company_sentinel_in_tx` et passe dans `Ctx.books_locked_through` la borne qu'elle rend ; la fonction verrouille, contrôle la `version` et les `lineId` (`DbError::LineAttributesUnknownLine { position }`), refuse la réévaluation, juge les gels par `edit_permission` sur `Gesture::VatAttributes`, applique les contrôles de 81-4b à l'écriture après modification, écrit **en place**, audite `journal_entry.line_attributes_changed` ; un refus nomme l'écriture, `LineAttributesError { entry_id, error: DbError }`) ; `Change<LineVat>` à trois états ; refus `LineAttributesClosedPeriod(_AdminOnly)` (AC-5) ; `version` incrémentée par écriture qui change (AC-7) ; la **fonction de dépôt des contrôles de TVA** extraite de 81-4b (AC-6, C-82-2-15, nom à fixer à son T0, p. ex. `controler_tva_in_tx`) et sa conversion « lignes en base → `LigneACoder` » ; inscription au `REGISTRE` de `journal_frozen_inventory.rs` (AC-10). ⚠️ Noms susceptibles de bouger avec le découpage de 82-2 : `Ctx` (champ `books_locked_through` ajouté à sa validation P1), `apply_one`, la fonction extraite des contrôles ; sa phrase « un lot (82-3) rejoue par `retry_with` » ne vaut pas ici (C-82-3b-6 : une écriture par appel, rejeu de la route par `retry_app_on_deadlock`) | 82-2a **`ready-for-dev`** (validation terminée ; *validation P5*), non fusionnée |
| **81-4a** (ligne codée, schéma) | tout | colonnes `journal_entry_lines.vat_code_id`, `vat_role`, `vat_group`, `vat_base_amount` (contraintes `chk_jel_vat_all_or_none`, `chk_jel_vat_group` 1-999) ; `LineVat`, `VatLineRole::Base` ; `accounts.default_vat_code_id` ; `AccountRole::is_vat_account` (AC-1 à AC-4 de sa fiche) | code **en revue**, non fusionnée |
| **81-4b** (proposition, contrôles) | tout | `vat_lines::proposer_code(EntreeProposition) -> Proposition { code_id: Option<i64>, source: Option<SourceProposition> }` (AC-2 : défaut actif et valide pour la méthode, sinon son équivalent, non assujetti → seulement un défaut hors champ ou `sale` sans catégorie) ; `vat_lines::controler_lignes(lignes: &[LigneACoder], statut, codes: &HashMap<i64, CodeLu>, codes_avant: &HashSet<i64>, taux: &HashMap<String, Option<Decimal>>) -> Result<Vec<AvertissementTva>, RefusTva>` (AC-2, AC-4, AC-5) ; `LigneACoder` porte, par ligne, le **rôle et le type du compte** (`AccountRole`, `AccountType` de kesh-core, lus en texte et analysés ; valeur inconnue → `DbError::Invariant`) ; `CodeLu`, `RefusTva`, `CodeRefusTva`, `AvertissementTva` ; la part non déductible de la scission est une **ligne ordinaire sans attribut** sur le compte de la charge (AC-5, C-4-18) | fiche **`drafted`** |
| **81-3** (réglages par année) | tout | `vat_settings::load_for_company` (`crates/kesh-db/src/repositories/vat_settings.rs:31`) ; `statut_a_la_date` et `couverture` (`crates/kesh-core/src/accounting/vat_settings.rs:469`, `:339`) | **fusionnée** (`done`) |
| **81-2a** (taux à la date) | contrôles à blanc (AC-3) | `vat_rates::find_for_category_at_date` (`crates/kesh-db/src/repositories/vat_rates.rs:226`), seul accès daté aux taux | **fusionnée** |
| **81-1a** (codes) | tout | `vat_codes::list_by_company` (`crates/kesh-db/src/repositories/vat_codes.rs:53`), `list_equivalences_by_company` (`:73`) | **fusionnée** (`done`) |
| **88-2** (le plus strict l'emporte) | verdicts d'écran (AC-3) | `freezes::{gels_from_facts, edit_permission, Gesture::VatAttributes, GelFacts, EtatEcriture}` (`crates/kesh-core/src/accounting/freezes.rs:157`, `:406`, `:461`, `:479`, `:488` sur `epic/tva-8-gels`) ; `screen_freeze_facts` (`crates/kesh-db/src/repositories/journal_entries.rs:1926`, même branche : faits **sans verrou**, en `Lecture::Conseil`) ; `GestureVerdictResponse` et `FreezeCauseResponse` (`crates/kesh-api/src/routes/journal_entries.rs:299`, `:309`, même branche) | **done** sur `epic/tva-8-gels`, ni dans `main` ni dans la branche de l'epic |
| **81-5a** (formulaire codé) | AC-5 (garde du § 10), AC-1 (`groupFor`) | la garde Vitest sur le tableau des codes `VAT_*` du § 10 de `docs/api-external.md` et sa liste en dur `AUTRES_CODES_VAT` (fiche 81-5a, AC-8) ; `groupFor` de `vat-lines.ts` (AC-4, C-5-3) ; *(validation P5)* **exigée pour la garde** : sans elle, la ligne à ajouter n'a pas de fichier, et la fusion ultérieure de 81-5a dans la branche de l'epic y rougirait la garde sur les quatre codes (C-82-0-8) ; `groupFor` n'est relu que pour sa règle | fiche **`drafted`** (T0 relit la forme de la garde et le fichier de test qui porte `AUTRES_CODES_VAT`, vraisemblablement `vat-refusals.test.ts`, fiche 81-5a, AC-13) |
| **82-3a** (défauts des comptes) | **non exigée** | les défauts se posent aussi par le `PUT` d'un compte (81-4a, 81-5b) ; 82-3a ne fait qu'aider à les poser | fiche **`drafted`** |

**Si 81-5a manque au démarrage** *(validation P6)* : elle est exigée pour la garde (ci-dessus) — on **attend** aussi, la
story n'écrit pas de ligne au § 10 sans le fichier où la classer (C-82-0-8) ; la fiche 82-4a la tient pour conditionnelle,
écart déclaré à l'orchestrateur.

**Si 82-2 ou l'Epic 88 manquent au démarrage** : on **attend** — la story ne réécrit ni le geste ni la décision des gels
(C-82-0-1 du registre). La lecture (AC-2, AC-3) dépend de 88-2 pour ses verdicts ; elle ne se livre pas sans eux.

## Story

En tant qu'**Administrateur ou Comptable d'une société assujettie**, je veux **choisir une période (à partir de la
première année assujettie réglée) et des comptes**, voir **les lignes sans code TVA** de ces écritures avec **le code
que Kesh propose** (défaut du compte, ou son équivalent pour la méthode de l'année) et **ce qui empêcherait de les
recoder**, puis **confirmer par lots**, afin que **les écritures passées avant le codage — factures, avoirs et factures
fournisseur validées comprises — portent leur code** et comptent au décompte tiré du grand livre (TVA-3), sans
qu'aucun code ne soit posé sans ma confirmation ni qu'un gel soit contourné.

## Contexte

- **Conception § 8, point 2** : « sur une période choisie (à partir de la première année assujettie réglée) et des
  comptes choisis, Kesh liste les lignes sans code et le code qu'il propose, en tenant compte des équivalences de
  méthode. La confirmation applique le lot par le geste du § 7.3. » **Point 4** : les documents déjà validés se
  recodent **par leurs écritures**, de la même façon (le code sur leurs **lignes de document** n'existe qu'en TVA-5, qui
  ajoute `invoice_lines.vat_code_id` : hors de cette story, C-82-3b-9). « Le recodage refuse ce que refusent les gels
  (§ 7.2) ». **§ 11, risque 8** : « lots bornés, une transaction par lot, l'audit, et un aperçu avant d'appliquer ».
  **§ 11, risque 7** : la concordance se borne aux années assujetties réglées — d'où la borne basse.
- **Le geste existe (82-2)** : `line_attributes::apply_in_tx` juge **et** écrit, gels et contrôles de TVA compris. Cette
  story **ne réécrit aucun contrôle** : elle **lit** (liste, proposition, aperçu des verdicts et des contrôles, à blanc)
  et **appelle** le geste (C-82-2-2 de 82-2 : « 82-3 ouvre sa propre route de lot et fixe la borne »).
- **Les gels, ce que la liste montre** (table de 88-2, geste `VatAttributes`) : exercice clos ou exercice postérieur
  clos → **refusé** (« rouvrez l'exercice ») ; gel complet d'un compte de l'écriture → **refusé** ; verrou de période →
  **avec accusé de l'Administrateur** ; gel des montants → **permis** ; écriture de réévaluation de change → **refusée**
  (82-2, AC-3 pas 4). Une ligne d'une écriture refusée est montrée, **non sélectionnable**, avec sa cause.
- **Le patron du lot** : `CLAUDE.md` § *Pattern batch — FailedProposal per-proposal* ; points de sauvegarde par élément
  dans une transaction (`crates/kesh-api/src/routes/reconciliation.rs:2236-2237`, `accept_batch` `:2192` ;
  `crates/kesh-db/src/repositories/grouped_settlements.rs:45`, `:438`, et sa fonction `refuse` : un `ROLLBACK TO
  SAVEPOINT` en échec remonte en erreur, jamais en refus).
- **Paire contre-passée** (82-2, Q-82-2-3) : recoder une écriture sans sa contre-passation laisse deux codes différents.
  Le geste ne l'impose pas ; la liste **nomme le partenaire** et l'écran les sélectionne ensemble (82-3c).
- **Ce qu'un code `base` posé après coup ne sait pas dire** *(validation P1)* — trois cas où la proposition fausserait le
  décompte, et que la liste dit au lieu de proposer (AC-1, `raison_d_ecriture`) :
  - **contre-prestations reçues** : « la TVA naît du règlement » (art. 39 al. 2 LTVA ; `droit-tva.md` § 2) ; une
    écriture de facture d'une année en reçu s'écrit en rôles **différés** et se transfère au règlement (conception
    § 1.5), ce que TVA-7 livre (81-4a refuse les rôles différés, `VAT_ROLE_DEFERRED_NOT_SUPPORTED`). Un `base` posé à la
    date de la facture la compterait dans la mauvaise période. Une année se règle déjà en `received` (81-3,
    `VatConsideration::Received`, `crates/kesh-core/src/accounting/vat_settings.rs:100`) : ses lignes ne se recodent
    pas ici (C-82-3b-11) ;
  - **TDFN et taux forfaitaire** : la base est le montant **TVA comprise** et l'écriture n'a **aucune** ligne de TVA
    (conception § 1.4) ; une écriture d'une telle année qui porte une ligne sur un compte de TVA a été tenue « en
    effective » : coder sa ligne de produit poserait une base hors TVA (chiffre 200 trop bas). Elle se corrige d'abord
    (`PUT`), puis se recode (C-82-3b-12) ;
  - **écriture déjà codée en partie** : une ligne sans code d'une écriture qui en porte une codée est un choix de la
    saisie — la part non déductible de la scission de 81-4b (ligne ordinaire sans attribut sur le compte de la charge,
    C-4-18), ou une ligne laissée sans code à dessein. La proposer en `base` doublerait la base. Elle reste codable à la
    main, sans proposition (C-82-3b-13).

## Acceptance Criteria

**AC-1 — Fonctions pures (`kesh-core`), et la place des pièces réemployées par 82-4.**
- `vat_settings::premiere_annee_assujettie_reglee(inscriptions: &[Inscription], annees: &[ReglageAnnee]) -> Option<i32>`
  (`crates/kesh-core/src/accounting/vat_settings.rs`, à côté de `couverture`, `:339`) : la plus petite année réglée
  dont `couverture(inscriptions, année)` vaut `Couverture::Full` ou `Couverture::Partial` (non `Couverture::None` :
  `couverture` rend l'énumération `Couverture`, non une `Option`) ; aucune → `None`. Tests : aucune année ; année réglée
  sans inscription ; inscription commencée en cours d'année ; deux années, la première non couverte.
- Module neuf `crates/kesh-core/src/accounting/vat_recoding.rs` :
  - `attribuer_groupes(existantes: &[LigneCodee { code_id, role, group }], nouvelles: &[(line_id, code_id)]) ->
    Result<Vec<(line_id, i16)>, DepassementGroupes>` — **la règle du « groupe par code » de la saisie** (81-5a, AC-4,
    C-5-3, `groupFor` de `frontend/src/lib/features/journal-entries/vat-lines.ts`), la même des deux côtés *(validation
    P1)* : une ligne neuve prend le **plus petit groupe porté par une ligne `base` de son code** dans l'écriture ; sinon
    le **plus petit numéro libre** de 1 à 999, **libre = porté par aucune ligne de l'écriture, ligne `tax` comprise,
    quel que soit son code**, ni déjà attribué dans l'appel ; deux lignes neuves du même code partagent leur groupe
    (conception § 1.3 : « deux bases au même code partagent une ligne de TVA, deux codes en ont deux ») ; aucun numéro
    libre → `Err`. ⛔ **Une ligne neuve ne rejoint jamais le groupe d'une ligne `tax` sans base** : lier une base à une
    ligne de TVA est l'**appariement** (conception § 8, point 3 : « quand la TVA vaut base × taux à un centime près …
    sinon, il la laisse à rattacher »), qui est 82-4. Tests : écriture sans code ; deux codes ; un code déjà présent en
    `base` (groupe repris) ; un code présent dans deux groupes de bases (le plus petit) ; un code présent en `tax` seule
    (groupe **non** repris, numéro libre qui saute celui de la `tax`) ; dépassement.
  - `raison_d_ecriture(statut: &StatutTva, faits: &FaitsEcriture) -> Option<RaisonSansProposition>` avec
    `FaitsEcriture { porte_une_ligne_codee, porte_une_ligne_de_compte_de_tva, porte_une_ligne_de_tva_sans_code }`
    *(validation P1 ; P2 : struct, et `VatLineToPair`, demande de 82-4a, C-82-0-7)* — ce qui, à la date de l'écriture,
    retient **toute** proposition sur ses lignes, dans cet ordre : `ReceivedMode` (assujettie, réglage de l'année en
    `VatConsideration::Received`, C-82-3b-11) ; `NetRateVatLine` (assujettie, méthode `VatMethod::NetTaxRate` ou
    `VatMethod::FlatRate`, et l'écriture porte une ligne sur un compte de TVA, C-82-3b-12) ; `VatLineToPair` (l'écriture
    porte une ligne sur un compte de TVA **sans code** : sa base et sa TVA se rattachent ensemble par l'appariement
    de 82-4, non par une proposition de base seule, C-82-3b-15) ; `EntryPartlyCoded` (l'écriture porte au moins une
    ligne codée, C-82-3b-13) ; sinon `None`. Tests par branche et par ordre (reçu et partiellement codée →
    `ReceivedMode` ; ligne de TVA sans code et partiellement codée → `VatLineToPair`).
  - `classer_candidate(entree: &EntreeProposition, proposition: &Proposition) -> Option<RaisonSansProposition>`
    *(validation P1 : la signature `(Proposition, &StatutTva)` ne distinguait pas un compte sans défaut d'un défaut non
    valide, `Proposition` ne portant que `code_id` et `source`)* — `None` si `proposition.code_id` est posé ; sinon, dans
    cet ordre : `NoDefault` (l'entrée ne porte aucun défaut de compte) ; `NotAssessed` (statut `NonAssujetti` à la date :
    81-4b ne propose alors qu'un défaut actif hors champ ou `sale` sans catégorie, jamais un équivalent) ;
    `DefaultNotValid` (défaut inactif ou non valide pour la méthode, sans équivalent actif et valide). Tests par cas,
    dont non assujettie avec un défaut inactif (`NotAssessed`).
  - `RaisonSansProposition` et sa représentation JSON (`NO_DEFAULT`, `NOT_ASSESSED`, `DEFAULT_NOT_VALID`,
    `RECEIVED_MODE`, `NET_RATE_VAT_LINE`, `VAT_LINE_TO_PAIR`, `ENTRY_PARTLY_CODED`) : **une** énumération, lue par la
    liste et par l'application (AC-4, pas 3).
  - **Réemploi par 82-4** *(validation P2, C-82-0-7 ; validation P3 : le crate de chaque pièce, C-82-3b-17)* : la
    projection d'une écriture de la liste, l'aperçu (`screen_freeze_facts_many`, contrôles à blanc), la boucle de lot
    (points de sauvegarde, `refus_d_element`) et `FailedRecoding` avec sa fonction de détails s'écrivent **génériques
    sur l'élément** (paramètre de type ou fermeture qui juge et applique **une** écriture). ⚠️ Ces pièces lisent la
    base ou des types de `kesh-db` et de `kesh-api` : elles **ne sont pas** dans ce module pur de `kesh-core`, qui ne
    porte que les fonctions ci-dessus. Leur place, une seule chacune : **`kesh-db`**, `repositories/vat_recoding.rs`
    — lecture de la page et projection en types de dépôt, contrôles à blanc, la boucle (`pub async fn
    appliquer_lot<E, T, F>(tx, elements: &[E], id: fn(&E) -> i64, appliquer: F) -> Result<Vec<(i64, Result<T,
    DbError>)>, DbError>` ou équivalent, nom fixé au développement : un `SAVEPOINT` par élément, `refus_d_element`,
    l'interblocage remonté avant tout retour au point de sauvegarde), `refus_d_element` et les bornes
    `MAX_RECODING_ENTRIES`, `MAX_RECODING_LINES`, `MAX_RECODING_PAGE_LINES` (constantes `pub`) ; `screen_freeze_facts_many`
    dans `repositories/journal_entries.rs` (AC-3) ; **`kesh-api`**, `routes/vat_recoding.rs` — les formes JSON de la
    projection, `FailedRecoding` et sa construction depuis un `DbError` refusé, par la fonction de détails partagée
    avec la réponse unitaire, qui vit dans `kesh-api/src/errors.rs` (AC-4) : `kesh-db` ne dépend pas de `kesh-api`, et
    `FailedRecoding` ne peut donc pas naître dans le dépôt. La route de 82-4 vit dans le même crate et les réemploie.
    Test : la boucle reçoit une fermeture d'essai (autre geste) et rend, par la route, la même forme `{ accepted,
    failed }`.

**AC-2 — La lecture : `GET /api/v1/vat-recoding/lines`.** Administrateur et Comptable (`comptable_routes`,
`crates/kesh-api/src/lib.rs:651`) ; Consultation → `403` (rôle). Clés d'API : celles d'un Administrateur ou d'un
Comptable sont admises **quelle que soit leur portée** — la garde de portée ne refuse aux clés `read` que les méthodes
mutantes (`crates/kesh-api/src/middleware/auth.rs:140-147`, `is_safe_method`), et une lecture n'a pas à s'en écarter
*(validation P1 : la fiche annonçait un `403` pour une clé `read-only` sur cette lecture, que le code ne rend pas)* ;
une clé d'un utilisateur Consultation → `403` (rôle). Test : clé `read` d'un Comptable → `200` ; Consultation → `403`.
Paramètres :

| Paramètre | Sens |
|---|---|
| `from`, `to` (exigés, `AAAA-MM-JJ`) | bornes **incluses** de `entry_date` ; champs `NaiveDate` d'une structure de requête `#[derive(Deserialize)]` portant `#[serde(deserialize_with = "crate::dates_recues::date")]`, lue par `routes::vat::requete` (`crates/kesh-api/src/routes/vat.rs:53` : `400 VALIDATION_ERROR` JSON nommant le paramètre, plage 1000-9999 comprise) — le patron des `GET` datés (`reports.rs:722`, `vat.rs:45`), *validation P3*, au lieu d'une analyse à la main ; `from > to` → `400 VALIDATION_ERROR` nommant `to` |
| `accountIds` (facultatif, entiers séparés par des virgules, 200 au plus ; au-delà, ou élément non entier → `400 VALIDATION_ERROR` nommant `accountIds`) | comptes choisis ; **absent** = les comptes de la société qui portent un défaut (`default_vat_code_id IS NOT NULL`) ; un compte d'une autre société ou inconnu → `400 VALIDATION_ERROR` nommant `accountIds` ; un compte de TVA cité → `400 VALIDATION_ERROR` (ses lignes relèvent de l'appariement, 82-4) |
| `cursor` (facultatif) | curseur opaque rendu par la page précédente (`nextCursor`) ; mal formé → `400 VALIDATION_ERROR` |
| `limit` (facultatif, 1-200, défaut 50 ; 0 ou au-delà de 200 → `400 VALIDATION_ERROR` nommant `limit`, jamais écrêté — *validation P5* : écart assumé au `clamp` des listes paginées existantes, `credit_notes.rs:163`, `payment_batches.rs:246`, pour suivre le refus d'`accountIds` au-delà de 200 dans la même requête, C-82-3b-20 ; test : `limit=0` et `limit=201` → `400`) | écritures par page |

- **Borne basse** : `firstAssessedYear` = `premiere_annee_assujettie_reglee` sur `load_for_company` ; `from` antérieur au
  1er janvier de cette année → `400 VAT_RECODING_BEFORE_FIRST_YEAR`, `details: { "firstAssessedYear": 2024 }`, message
  `error-vat-recoding-before-first-year` — rendu par le handler en `DbError::VatRecodingRefused(BeforeFirstYear { year:
  Some(…) })` et le bras de cette variante d'`AppError::into_response` (AC-4), **une** réponse pour la lecture et le
  refus d'élément *(validation P3 : la fiche annonçait `400 VALIDATION_ERROR` avec des `details` et un message propre,
  ce que `AppError::Validation(String)`, `crates/kesh-api/src/errors.rs:195`, ne porte pas)*. **Aucune année** → `200` avec `firstAssessedYear: null`, `entries: []` et
  `totals.linesWithoutCode: 0` (l'écran dit « réglez d'abord une année de TVA » ; C-82-3b-2).
- **Lignes candidates** : `vat_code_id IS NULL`, écriture de la société datée dans `[from, to]`, compte dans la sélection,
  compte **hors comptes de TVA**. **Écritures listées** : celles qui portent au moins une candidate, triées par
  (`entry_date`, `id`) croissants, paginées par curseur (`nextCursor` `null` à la dernière page) ; index
  `idx_journal_entries_company_date` (`crates/kesh-db/migrations/20260412000001_journal_entries.sql:33`) pour la
  période, `idx_jel_entry` pour les lignes de chaque écriture ; `idx_jel_vat_code (vat_code_id, entry_id)` de 81-4a (sa migration `20261204000001_journal_lines_vat.sql:77`
  sur sa branche) **ne sert pas** le filtre « sans code » *(validation P4 : `vat_code_id IS NULL` y couvre presque toutes les lignes de toutes les sociétés ; l'optimiseur part des écritures de la société et de la période)* ; le plan des deux requêtes (page et `COUNT`) se relève à l'`EXPLAIN` au
  développement, sur une base synthétique de quelques dizaines de milliers de lignes (conception § 11, risque 11), et
  s'écrit au Dev Agent Record.
- **Réponse** :

```json
{
  "firstAssessedYear": 2024,
  "totals": { "linesWithoutCode": 1834 },
  "entries": [
    { "entryId": 812, "entryNumber": 41, "entryDate": "2024-03-04", "journal": "Achats", "description": "…",
      "version": 2, "reversesEntryId": null, "reversesEntryNumber": null,
      "reversedByEntryId": 950, "reversedByEntryNumber": 77,
      "vatAttributes": { "verdict": "allowed", "cause": null },
      "fxRevaluation": false,
      "lines": [
        { "lineId": 2301, "lineOrder": 1, "accountId": 60, "accountNumber": "4000", "debit": "100.00", "credit": "0.00",
          "vat": null, "candidate": true,
          "proposal": { "vatCodeId": 12, "source": "account", "group": 1 } },
        { "lineId": 2302, "lineOrder": 2, "accountId": 5, "accountNumber": "1020", "debit": "0.00", "credit": "100.00",
          "vat": null, "candidate": false }
      ],
      "check": { "warnings": [] }
    }
  ],
  "nextCursor": "MjAyNC0wMy0wNDo4MTI"
}
```

  - `totals.linesWithoutCode` : nombre de candidates du **filtre entier** (un `COUNT`), non de la page ;
  - chaque écriture rend **toutes ses lignes** (contexte de l'aperçu), `candidate` marquant celles du filtre ; `vat` =
    l'attribut actuel, **dans la forme de `JournalEntryLineResponse` de 81-4a** (omis quand la ligne n'en porte pas,
    selon cette forme relue à T0 ; l'exemple ci-dessus l'écrit `null` pour la lisibilité) ;
  - `proposal` (candidates seulement) : `vatCodeId` et `source` (`account` | `equivalence`) de
    `proposer_code(EntreeProposition { saisi: None, article: None, defaut: le défaut du compte, equivalences, statut à
    la date de l'écriture })` ; `group` = `attribuer_groupes` sur les codes proposés de l'écriture ; sans proposition :
    `{ "vatCodeId": null, "reason": "NO_DEFAULT" | "NOT_ASSESSED" | "DEFAULT_NOT_VALID" | "RECEIVED_MODE" |
    "NET_RATE_VAT_LINE" | "VAT_LINE_TO_PAIR" | "ENTRY_PARTLY_CODED" }` — `raison_d_ecriture` d'abord (elle retient toutes les propositions
    de l'écriture), puis `classer_candidate` par ligne (AC-1) ; ⛔ aucune proposition n'est faite sur une écriture que
    `raison_d_ecriture` retient, même si le défaut du compte est valide ;
  - `reversesEntryId` / `reversedByEntryId`, et leurs numéros `reversesEntryNumber` / `reversedByEntryNumber` (l'écran
    écrit « contre-passée par n° … », 82-3c AC-3) : la paire contre-passée (`journal_entries.reverses_entry_id`,
    `crates/kesh-db/src/entities/journal_entry.rs:144`), lus **même hors de la page** (une lecture pour la page) ;
  - `vatAttributes` : le verdict du geste `VatAttributes` (`allowed`, `needsAcknowledgement`, `refused`) et sa cause,
    **forme `GestureVerdictResponse` de 88-2 réemployée** (code d'écran, libellé non traduit, `details`) ;
  - `fxRevaluation` : `true` pour une écriture de réévaluation — refusée par le geste quel que soit l'attribut.
    *(Validation P2)* Le critère est celui de `has_revaluation_line` (`crates/kesh-db/src/repositories/journal_entries.rs:139`,
    `BINARY rate_source = 'revaluation'`), mais cette fonction est **privée et unitaire** : la liste lit `rate_source`
    avec les lignes de la page (une requête, ou une requête en lot `entry_id IN (…)`), jamais une lecture par écriture ;
    le critère s'extrait en une fonction pure partagée avec `has_revaluation_line` (DRY) ;
  - **`check` sans contrôle à blanc** *(validation P4, demande de 82-4a P3)* : `check` est **toujours présent** ; pour une écriture **sans aucune proposition** (aucune candidate proposée : défaut absent, raison de l'écriture, non assujettie…), **refusée** par les gels (`vatAttributes.verdict` = `refused`) ou **de réévaluation** (`fxRevaluation: true`), rien n'y serait posé : `check` = `{ "warnings": [] }`, aucun contrôle de 81-4b n'est joué et aucune lecture de plus n'est faite ; le refus des gels se lit à `vatAttributes`, jamais à `check.refusal`. Test : une écriture de chaque cas rend `{ "warnings": [] }`.
  - `check` (AC-3) : `{ "warnings": [ … ] }` ou `{ "refusal": { "code": "VAT_…", "line": n, "group": g, "reason": r } }`
    *(validation P2, demande de 82-3c)* : `line` = `lineOrder` (1-based) de la ligne refusée **dans l'écriture** (le
    rang `LigneACoder.rang` de 81-4b, le même que `details.line` du refus unitaire de 82-2a), à rapprocher de
    `lines[].lineOrder` ; `group` = `null` quand le refus ne concerne pas un groupe ; `reason` (`not_registered` |
    `year_not_set`) présent **seulement** pour le refus de rang 3 (date non assujettie), omis sinon ; `code` est un
    code de 81-4b (`VAT_CODE_NOT_FOUND` … `VAT_TAX_LINE_WITHOUT_BASE`), jamais un message ;
  - **Taille d'une page** *(validation P2)* : une page rend au plus `MAX_RECODING_PAGE_LINES` = 5000 lignes (toutes
    lignes comptées) : elle s'arrête **avant** l'écriture qui dépasserait la borne (la première est toujours rendue,
    `MAX_LINES_PER_ENTRY` = 500) et `nextCursor` reprend à celle-ci ; sans cela `limit` = 200 et des écritures pleines
    rendraient 100 000 lignes. Test : écritures de 500 lignes, page de moins de `limit` écritures ;
  - **Comptes archivés** *(validation P2)* : la sélection par défaut (`default_vat_code_id IS NOT NULL`) **inclut** les
    comptes archivés — le recodage historique en a (82-2a n'en refuse aucun) ; test.
- Tests e2e (`crates/kesh-api/tests/vat_recoding_e2e.rs`) : filtre par période et par comptes ; comptes par défaut
  (absents) ; compte de TVA cité → `400` ; lignes déjà codées absentes ; ligne d'un compte de TVA jamais candidate ;
  pagination (deux pages, curseur, dernière page) ; borne basse (`400 VAT_RECODING_BEFORE_FIRST_YEAR`,
  `details.firstAssessedYear`) ; société sans
  année (`200` vide) ; *(validation P6)* `limit=0`, `limit=201`, `accountIds` à 201 éléments → `400 VALIDATION_ERROR` nommant le paramètre, jamais écrêtés ; proposition par défaut et par équivalence (année réglée en TDFN où l'équivalent du défaut est
  un code de vente valide pour la TDFN, créé avec son équivalence par l'API de 81-1a, sans dépendre des activités de
  TVA-6) ; date non assujettie (inscription commencée en juillet : ligne de mars `NOT_ASSESSED`, défaut hors champ proposé) ;
  facture validée (son écriture listée, ses lignes de produit candidates) ; paire contre-passée nommée (identifiants et
  numéros) ; **année en reçu** (facture validée : ses lignes listées, `RECEIVED_MODE`, aucune proposition) ; **année en
  TDFN** dont l'écriture porte une ligne sur un compte de TVA (`NET_RATE_VAT_LINE`), et la même sans ligne de TVA
  (proposition faite) ; **écriture déjà codée en partie** (scission de 81-4b : la part non déductible listée,
  `ENTRY_PARTLY_CODED`, aucune proposition) ; **écriture à ligne de TVA sans code** (`VAT_LINE_TO_PAIR`, aucune
  proposition, lignes listées) ; multi-société (aucune écriture, ligne ni compte d'une autre société,
  `accountIds` étranger → `400`).

**AC-3 — L'aperçu : verdicts des gels et contrôles à blanc.**
- **Gels** : les faits d'écran se lisent **sans verrou**, dans la **transaction de lecture** de la route (instantané
  unique), par une fonction **en lot** `screen_freeze_facts_many(conn, company_id, entry_ids) -> HashMap<i64,
  (GelFacts, NaiveDate, Vec<i64>)>` écrite dans `journal_entries.rs` à côté de `screen_freeze_facts` (`:1926` sur la
  branche de l'Epic 88), qui est **réécrite sur elle** (DRY, une seule lecture des faits d'écran ; ses consommateurs
  — `modification_state`, la projection `editPermission` — inchangés, leurs tests verts sans retouche). Requêtes en
  nombre **borné** pour une page (exercices de la page, exercice postérieur clos par exercice distinct, borne des livres
  une fois, bornes des comptes de toutes les lignes en une lecture `freeze_bounds_in_tx(…, Lecture::Conseil)`), non une
  série par écriture : test structurel (compteur de requêtes, ou revue nommée au prompt). Puis, par écriture,
  `edit_permission(&gels_from_facts(&faits, EtatEcriture { date, account_ids }))` → verdict de `Gesture::VatAttributes`.
  **L'écran conseille, le geste tranche** : le verdict de la liste ne vaut que conseil ; l'application rejuge sous verrou
  (82-2).
- **Contrôles de TVA à blanc** : pour une écriture **non refusée** qui porte au moins une proposition, l'écriture
  **après** pose des codes proposés (rôle `base`, groupes de l'AC-1) passe par `vat_lines::controler_lignes` (81-4b),
  avec le statut à la date (`statut_a_la_date`, réglages lus **une fois** par la page), les codes de la société (lus
  une fois, `CodeLu`), `codes_avant` = codes de l'écriture avant, les taux par catégorie à la date
  (`find_for_category_at_date`, **mémorisés** par couple catégorie-date dans la page — *amendé le 2026-12-06 (revue P2, L-1) : lus en une requête par juridiction sur l'intervalle des dates de la page, `periodes_des_categories` puis `taux_resolu`, C-82-3b-d7*), et, pour chaque ligne, le
  **rôle et le type de son compte** (`LigneACoder.role`, `.account_type`, 81-4b AC-2 ; lus **en une requête** pour les
  comptes de toutes les lignes de la page, analysés comme 81-4b les analyse : valeur inconnue → `DbError::Invariant`)
  *(validation P2 : par `line_attributes::lire_roles_types_in_tx` de 82-2a, AC-6, **sans seconde lecture** ; mais cette
  fonction y est `LOCK IN SHARE MODE`, ce qu'une transaction de lecture ne doit pas prendre — elle bloquerait la pose
  d'un gel de compte. Elle prend un paramètre `Lecture` comme `freeze_bounds_in_tx`
  (`accounts.rs:4429` sur `epic/tva-8-gels` ; `Lecture::Conseil` ici, `Verrouillante` pour le geste) — *validation P6* :
  **c'est 82-2a qui l'écrit** (sa validation P4, paramètre `lecture: Lecture`), cette story ne la modifie pas ; test : la lecture de la page ne prend aucun verrou partagé)*. *(Validation P3, au contrat de 82-2a
  en sa validation P4 :)* 82-2a bâtit `lire_roles_types_in_tx(conn, company_id, account_ids)` sur la requête de
  `accounts::lock_types_by_ids_in_tx` (`crates/kesh-db/src/repositories/accounts.rs:547` : `FORCE INDEX (PRIMARY)`,
  `ORDER BY id`, `LOCK IN SHARE MODE` fixe, sur `&mut Transaction`) ; le paramètre `Lecture` porte donc sur le **seul
  suffixe** de cette requête partagée (`LOCK IN SHARE MODE` ou rien, patron de `freeze_bounds_in_tx`, `:4442-4443`), le
  texte SQL restant un. `Lecture` est `pub(crate)` (`crates/kesh-db/src/repositories/journal_entries.rs:1835` sur
  `epic/tva-8-gels`) : une fonction `pub` qui le prend en paramètre déclencherait `private_interfaces` (rouge sous
  `-D warnings`) — `lire_roles_types_in_tx` devient `pub(crate)`, comme `freeze_bounds_in_tx` (ses appelants, 82-2a et
  cette story, sont tous dans `kesh-db`), ou `Lecture` devient `pub` ; *(validation P4)* **fixé** par 82-2a (validation P5, L1 : `pub(crate)`, dans `line_attributes`, paramètre `Lecture` déjà écrit à sa fiche) — T0 relit, ne choisit plus ; écart seulement au Change Log
  *(validation P1 : la fiche omettait cette entrée, sans laquelle les rangs « ligne de base sur un compte de TVA » et
  « vente au débit d'une charge » ne se jugent pas)*. **DRY** : les `LigneACoder` se construisent par la **même
  conversion** « ligne en base → `LigneACoder` » que la fonction de dépôt des contrôles extraite par 82-2 (AC-6 de sa
  fiche, C-82-2-15 : `line_attributes::lignes_a_coder`, `controler_tva_in_tx`, noms confirmés à T0), appelée ici sur des données lues en lot — aucune seconde construction de l'entrée de 81-4b ; si
  82-2 ne l'expose pas sous une forme pure, cette story l'en extrait (T0). Refus → `check.refusal` (code de 81-4b, rang
  de la ligne dans l'écriture) ; sinon `check.warnings`. **Aucune écriture** en base, aucun audit.
- La page entière se lit dans **une** transaction de lecture (patron des lectures d'écran de 88-2, « une transaction,
  pas une connexion »). ⚠️ *(Validation P1)* Trois lecteurs cités ne prennent aujourd'hui que le pool :
  `vat_codes::list_by_company` et `list_equivalences_by_company` (`crates/kesh-db/src/repositories/vat_codes.rs:53-56`,
  `:73-76`, `pool: &MySqlPool`) et `vat_rates::find_for_category_at_date` (`crates/kesh-db/src/repositories/vat_rates.rs:226-227`).
  La story les rend **génériques sur l'exécuteur** (patron de `vat_settings::load_for_company` /
  `load_for_company_on`, `crates/kesh-db/src/repositories/vat_settings.rs:31`, `:44`), sans changer leurs appelants ni
  leurs tests — ou réemploie la variante sur connexion que 82-2 (fonction des contrôles) ou 81-4b en aura écrite (T0 ;
  aucune seconde copie). Les réglages se lisent par `load_for_company_on(&mut *tx, …)`, converties par `VatRegistration::inscription()` et `VatYear::reglage()` (`crates/kesh-db/src/entities/vat_settings.rs:37` ; la seconde rend `Option` — `:75`, `None` pour une énumération inconnue, que l'appelant rend en `DbError::Invariant`), non par une conversion neuve.
- Tests : chaque cause de la table (exercice clos → `refused` `FISCAL_YEAR_CLOSED` ; postérieur clos ; gel complet ;
  verrou → `needsAcknowledgement` ; gel des montants → `allowed`) ; réévaluation ; un refus à blanc (code de vente au
  débit d'une charge : défaut de vente posé sur un compte de charge, refus rang de 81-4b, qui exige le rôle et le type
  du compte lus) ; les avertissements *(validation P3, qui corrige la P1)* : une proposition ne porte que sur une
  écriture **sans ligne codée** (AC-1, `ENTRY_PARTLY_CODED`) **et sans ligne sur un compte de TVA** (`VAT_LINE_TO_PAIR`,
  `NET_RATE_VAT_LINE`) : aucun groupe de l'aperçu ne porte donc de ligne `tax` (le « groupe repris d'une ligne de TVA
  déjà codée » n'existe pas à l'aperçu : AC-1 ne reprend que le groupe d'une **base**). Mais 81-4b avertit aussi d'un
  **groupe sans ligne `tax`** (AC-5 de sa fiche, C-4b-v1-4 : méthode effective, code à `rate_category`, attendu non nul →
  `VAT_AMOUNT_DEVIATION` sur la première ligne `base` du groupe, `found` = `"0.00"`, « la TVA oubliée ») : en méthode
  effective, **toute** proposition d'un code imposable sur une telle écriture rend cet avertissement, et c'est voulu —
  une écriture de produit ou de charge sans ligne de TVA, codée au taux normal, dit une TVA non comptabilisée, que
  l'utilisateur corrige (autre code, hors champ ou exonéré, ou `PUT`) avant de confirmer. Tests : méthode effective,
  défaut imposable sur une écriture sans ligne de TVA → `check.warnings` porte `VAT_AMOUNT_DEVIATION` (`found`
  `"0.00"`) ; défaut hors champ ou exonéré (sans `rate_category`) → `check.warnings: []` ; TDFN (aucune ligne de TVA
  attendue, conception § 1.4) → `[]` ; catégorie sans taux à la date → `VAT_RATE_MISSING_AT_DATE` ; une page de 200
  écritures sans croissance du nombre de requêtes par écriture.

**AC-4 — L'application : `POST /api/v1/vat-recoding/apply`.** Mêmes rôles que l'AC-2 ; clés d'API d'un Administrateur ou
d'un Comptable de portée `read-write` seulement — une clé `read` est refusée en `403` par la garde de portée
(`crates/kesh-api/src/middleware/auth.rs:145`, méthode mutante) *(validation P3)*. Corps :

```json
{
  "entries": [
    { "entryId": 812, "version": 2, "lines": [ { "lineId": 2301, "vatCodeId": 12 } ] },
    { "entryId": 950, "version": 1, "lines": [ { "lineId": 2702, "vatCodeId": 12 } ] }
  ],
  "acknowledgeClosedPeriods": false
}
```

- `vatCodeId` **exigé** pour chaque ligne : le code proposé (accepter) ou un autre (corriger) ; une ligne non envoyée
  n'est pas touchée (laisser sans code). Rôle **`base`** posé par le serveur, groupe **attribué par le serveur**
  (`attribuer_groupes` sur l'état **verrouillé**) : le client n'envoie ni rôle ni groupe (C-82-3b-4).
- Refus de forme, **avant toute lecture**, `400 VALIDATION_ERROR` : `entries` absent ou vide ; plus de
  **`MAX_RECODING_ENTRIES` = 200** écritures ou plus de **`MAX_RECODING_LINES` = 1000** lignes au total (constantes
  nommées, C-82-3b-5) ; `entryId` en double ; `lineId` en double (dans tout le lot) ; écriture sans ligne ; champ
  absent ou non entier. `acknowledgeClosedPeriods` facultatif (défaut `false`).
- **Traitement** — une transaction ; la sentinelle de société prise **une fois** (`lock_company_sentinel_in_tx`,
  `crates/kesh-db/src/repositories/project_reassignment.rs:93`), la borne des livres qu'elle rend passée dans
  `Ctx.books_locked_through` (82-2a, AC-9 : `apply_in_tx` ne la relit pas) ; les réglages de TVA lus **une fois** sous
  la sentinelle (`load_for_company_on`) *(amendé le 2026-12-06, revue P2, L-1 : relus à chaque écriture, `reglages_on`, C-82-3b-d8)* ; les écritures **triées par `entryId` croissant** ; pour chacune,
  `SAVEPOINT sp_<entryId>`, puis, dans une fonction de dépôt `vat_recoding::apply_entry_in_tx` (module neuf
  `crates/kesh-db/src/repositories/vat_recoding.rs`) :
  1. écriture et lignes **`FOR UPDATE`** dans l'ordre du patron (`lock_entries_and_lines_in_tx`, `:149`, ou la lecture
     verrouillée que 82-2 en a tirée — relue à T0, réemployée, non recopiée), pour lire l'état sur lequel les groupes
     s'attribuent ; absente ou d'une autre société → élément refusé `NOT_FOUND` — par la variante qui rend
     `DbError::NotFound` que 82-2a écrit (pas 2 de son AC-3) : la fonction du patron rend `DbError::Invariant` (erreur du
     lot, `500`) pour une écriture demandée absente, *validation P3*. `apply_in_tx` reprend ces verrous
     (déjà tenus : sans effet) et rejuge la `version` et les `lineId` : cette story **ne les rejuge pas** de son côté
     (DRY, *validation P1*) — un `lineId` étranger rend le refus de 82-2 (`LineAttributesUnknownLine`, `400
     VALIDATION_ERROR` en réponse unitaire), une `version` périmée son `OPTIMISTIC_LOCK_CONFLICT` ;
  2. date antérieure au 1er janvier de la première année assujettie réglée → `VAT_RECODING_BEFORE_FIRST_YEAR`
     (`details.firstAssessedYear`) ; *(validation P3)* société **sans** année assujettie réglée (`premiere_annee_assujettie_reglee`
     rend `None`) → chaque écriture refusée de même, `BeforeFirstYear { year: None }`, `details.firstAssessedYear: null`
     (la lecture rend alors une liste vide, AC-2 ; un client qui envoie quand même un lot n'écrit rien) ;
  3. `raison_d_ecriture` (AC-1) à la date de l'écriture : `RECEIVED_MODE` → `VAT_RECODING_RECEIVED_MODE` ;
     `NET_RATE_VAT_LINE` → `VAT_RECODING_NET_RATE_VAT_LINE` (`details.method`) ; `VAT_LINE_TO_PAIR` et
     `ENTRY_PARTLY_CODED` **ne refusent pas** : le code a été choisi par l'utilisateur, la raison ne retenait que la
     proposition (C-82-3b-13, C-82-3b-15). *(Validation P2)* Les faits (`FaitsEcriture`) se tirent des lignes verrouillées
     du pas 1 et des rôles de leurs comptes, lus **sans verrou** (`lire_roles_types_in_tx` avec `Lecture::Conseil`) :
     une lecture partagée avant les exercices de `apply_in_tx` romprait l'ordre des verrous (écriture, exercices,
     comptes) de 82-2a ; un rôle de compte changé entre-temps n'a pas d'effet de gel (les contrôles de 81-4b, sous
     verrou, rejugent) ;
  4. ligne citée **déjà codée** → `VAT_RECODING_LINE_ALREADY_CODED` (`details.lineId` ; *validation P4* : ce pas précède le jugement de la `version` par `apply_in_tx` ; une ligne codée entre-temps par un autre rend donc ce code et non `OPTIMISTIC_LOCK_CONFLICT`, tous deux justes ; une `version` périmée sans autre écart rend le conflit) ; *(validation P2)* les pas 4 et 5 **ignorent** un `lineId` absent des lignes
     verrouillées (le refus est celui de 82-2a, `LineAttributesUnknownLine`) ;
  5. groupes par `attribuer_groupes` (aucun numéro libre : **inatteignable**, une écriture portant au plus
     `MAX_LINES_PER_ENTRY` = 500 lignes pour 999 numéros — `DbError::Invariant`, erreur du lot, **sans code
     `VAT_RECODING_*`** : *validation P2*, un code public mort aurait coûté un message, une ligne de § 10 et une entrée
     de table à l'écran) ;
  6. `line_attributes::apply_in_tx(tx, &ctx, &[EntryAttributesChange { entry_id, version, description: None, lines:
     [{ line_id, vat: Change::Set(LineVat { code_id, role: Base, group, base_amount: None }), project_id:
     Change::Unchanged }] }])` — **une** écriture par appel : `version`, `lineId`, réévaluation, gels
     (`VatAttributes`), accusé, contrôles de 81-4b, `UPDATE` en place, audit, tout y est jugé ; son refus devient
     l'élément refusé **s'il en est un** (ci-dessous).
- **Refus d'élément ou erreur du lot** *(validation P1)* — une fonction nommée, `refus_d_element(&DbError) -> bool`,
  **`match` exhaustif sans bras `_`** (un variant neuf de `DbError` doit y être classé, patron du « garde-fou défensif »
  du Pattern batch), testée par variant : refus d'élément = les refus métier d'une écriture (`NotFound`,
  `OptimisticLockConflict`, `FiscalYearClosed`, `LaterFiscalYearClosed`, `AccountFrozen`, la réévaluation,
  `LineAttributesClosedPeriod(_AdminOnly)`, `LineAttributesUnknownLine`, `VatLineRefused`, et les refus de cette
  story, **une variante neuve `DbError::VatRecodingRefused(RefusRecodage)`** — patron de `VatLineRefused(RefusTva)` —
  où `RefusRecodage` ∈ `BeforeFirstYear { year: Option<i32> }`, `LineAlreadyCoded { line_id }`, `ReceivedMode`, `NetRateVatLine {
  method }`, avec leurs bras exhaustifs de `DbError::error_code` et d'`AppError::into_response`, *validation P2* ;
  *(validation P3, demande de 82-4a)* l'énumération est **ouverte à 82-4a**, qui y ajoute `PairingNoLongerMatches {
  tax_line_id }` (`409 VAT_PAIRING_NO_LONGER_MATCHES`, refus d'élément) avec ses bras : `refus_d_element` classe la
  variante entière `VatRecodingRefused(_)` en refus d'élément, si bien qu'une variante de `RefusRecodage` ajoutée
  s'y range sans retouche, et seuls `error_code`, `into_response` et le message se complètent ; statuts
  du § 10 : `400` pour `VAT_RECODING_BEFORE_FIRST_YEAR`, `409` pour les trois autres — le `400` est aussi le statut de la
  lecture hors borne (AC-2, *validation P3*) ; aucun n'est le statut de `POST …/apply`, qui répond `200`, mais colonne exigée par la garde de 81-5a ; messages `error-vat-recoding-*` de
  l'AC-6) ; tout le reste (`Sqlx`, `Invariant` dont `VatReturnFiled` inerte, connexion…) est une **erreur du lot**, rendue
  telle quelle, sans `ROLLBACK TO SAVEPOINT` ni écriture suivante. ⛔ **Un interblocage n'est jamais un refus
  d'élément** : `is_deadlock_error(&e.error)` (`kesh_db::retry`) est testé **avant** toute autre chose et remonte en
  `AppError::Database(DbError::Sqlx(_))`, que `retry_app_on_deadlock` (`crates/kesh-api/src/retry.rs:40`) reconnaît et
  rejoue — transaction neuve, sentinelle reprise ; la `version` rend le rejeu sûr. Sans cette règle, un 1213 absorbé
  en refus d'élément ferait échouer le `ROLLBACK TO SAVEPOINT` suivant (1305, la transaction étant déjà annulée) en
  `500` au lieu d'un rejeu — ce que `accept_batch` a dû corriger (`crates/kesh-api/src/routes/reconciliation.rs:2281-2291`,
  #480). La route n'emploie donc **pas** `retry_with` ni l'exemption `RETRY_WITH_AUTORISE` du registre : un 1305 qui
  surviendrait malgré tout (aucun chemin connu) est une erreur `500`.
  Un refus d'élément : `ROLLBACK TO SAVEPOINT sp_<entryId>` puis l'écriture suivante ; **les autres ne sont pas
  annulées**. Succès : `RELEASE SAVEPOINT sp_<entryId>` (patron `accept_batch`, `reconciliation.rs:2267`).
- **Ordre des verrous** : appelée une écriture à la fois, `apply_in_tx` prend, pour chaque écriture, l'écriture puis ses
  exercices `FOR UPDATE` — l'ordre global du lot n'est donc pas celui de 36-16a (toutes les écritures, puis les
  exercices par `start_date`) : un cycle avec une réaffectation concurrente est possible, borné par le rejeu ; il
  s'écrit à la ligne de cette séquence au Pattern 5 (AC-5).
- **Durée du lot et verrous** *(validation P5 ; LOW de la P4 déclaré remédié sans l'être)* : les verrous pris pour une
  écriture (écriture, lignes, exercices, comptes, et la sentinelle de société pour tout le lot) sont tenus jusqu'au
  `COMMIT` du lot, **y compris pour un élément refusé** : InnoDB ne libère pas, au `ROLLBACK TO SAVEPOINT`, les verrous de
  lignes pris après le point de sauvegarde. Un lot plein (`MAX_RECODING_ENTRIES`, `MAX_RECODING_LINES`) fait donc attendre,
  pendant toute sa durée, les écrivains concurrents de la société qui prennent la sentinelle ou ces lignes ; cette durée se mesure au développement sur un lot plein
  (Dev Agent Record) et, si elle approche `innodb_lock_wait_timeout` des écrivains concurrents, les bornes du lot
  baissent (C-82-3b-5, *validation P6* : où s'écrivent les suites d'un abaissement) — jamais le lot ne se coupe en plusieurs
  transactions. La mesure est une tâche de T4.
- **L'accusé** (régime de 82-2, AC-5) : `may_acknowledge` = Administrateur **en session** (pas de clé d'API) ; une écriture
  d'une période verrouillée sans accusé → élément refusé `LINE_ATTRIBUTES_CLOSED_PERIOD` (Administrateur) ou
  `LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY` (autre auteur), `details` de `ClosedPeriodExposure` ; avec accusé,
  appliquée. L'accusé se donne **pour le lot** (un booléen), il ne vaut que pour les écritures qui l'exigent.
- **Erreurs globales seulement** (patron batch de `CLAUDE.md`) : `401`, `403`, `400` de forme (y compris les **bornes du
  lot**, `MAX_RECODING_ENTRIES` et `MAX_RECODING_LINES` ; la borne basse de la première année, elle, se juge par
  écriture, pas 2), `500`. Un **interblocage** annule toute la transaction : il remonte avant tout retour au point de
  sauvegarde (`refus_d_element`, ci-dessus) et la route est rejouée en entier (`retry_app_on_deadlock`,
  `crates/kesh-api/src/retry.rs:40`), la `version` rendant le rejeu sûr ; un `ROLLBACK TO SAVEPOINT` en échec remonte en
  `500`, jamais en refus d'élément. `DbError::Invariant` (dont `VatReturnFiled` inerte, 82-2 AC-4) → erreur globale.
- **Réponse** `200` :

```json
{
  "accepted": [ { "entryId": 812, "version": 3, "lines": [ { "lineId": 2301, "vatCodeId": 12, "group": 1 } ],
                  "warnings": [] } ],
  "failed": [ { "entryId": 950, "errorCode": "FISCAL_YEAR_CLOSED", "details": null } ]
}
```

  `FailedRecoding { entry_id, error_code, details }` : identifiant métier, `errorCode` = `DbError::error_code` du refus
  (constante, jamais un message interpolé), `details` structuré — pris à la **même** source que la réponse d'erreur
  unitaire de 82-2 pour ce code (une fonction de détails partagée, extraite de la traduction de `kesh-api/src/errors.rs`
  si elle n'existe pas ; aucune table recopiée ; C-82-3b-6). `warnings` : ceux de 81-4b pour l'écriture (forme de 82-2,
  AC-2), omis quand vides.
  **Ensemble clos des `errorCode` d'un élément refusé** *(validation P2, demande de 82-3c)* — il s'écrit au § 10 et au
  doc-comment de `refus_d_element` : `NOT_FOUND`, `OPTIMISTIC_LOCK_CONFLICT`, `FISCAL_YEAR_CLOSED`,
  `LATER_FISCAL_YEAR_CLOSED`, `ACCOUNT_FROZEN`, `ENTRY_IS_FX_REVALUATION`, `LINE_ATTRIBUTES_CLOSED_PERIOD`,
  `LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY`, `LINE_ATTRIBUTES_UNKNOWN_LINE` (tous `DbError::error_code`, noms relus à T0 ; *validation P4* : `LINE_ATTRIBUTES_UNKNOWN_LINE` est **fixé** par 82-2a (AC-5, validation P6, C-82-2a-p6-2), que sa route traduit en `400 VALIDATION_ERROR` et que le lot rend tel quel ; T0 relit seulement la ligne),
  les codes `VAT_*` de 81-4b (`VatLineRefused`, `details.line` = rang, forme de 82-2a) et les quatre `VAT_RECODING_*` —
  plus `VAT_PAIRING_NO_LONGER_MATCHES`, que 82-4a ajoute à l'ensemble avec sa variante (sa route seule le rend). Un
  test relie l'ensemble à `refus_d_element` : chaque variante classée « refus d'élément » rend un code de la liste.
  **Pas de message traduit dans `failed[]` ni dans `check.refusal`** : seul le **code** et `details` (C-82-3b-14).
- **Audit** : celui du geste, **une entrée `journal_entry.line_attributes_changed` par écriture recodée**, écrite par
  `apply_in_tx` avant le `COMMIT`, effacée avec le point de sauvegarde pour une écriture refusée. Aucune action neuve
  (C-82-3b-7). *(Validation P5 ; LOW de la P4 déclaré remédié sans l'être)* **Acteur** : `Ctx.acteur` =
  `Acteur::from(&current_user)` (`crates/kesh-api/src/audit.rs:38`), jamais `Acteur::utilisateur` (garde
  `crates/kesh-api/tests/audit_acteur_garde.rs`) : un lot envoyé par une clé `read-write` trace chaque entrée en
  `actor_type = 'api_key'` avec sa clé (`NewAuditLogEntry::par`, `crates/kesh-db/src/entities/audit_log.rs:263`, dans
  `apply_in_tx`) ; test e2e : lot par clé d'un Comptable → entrées `api_key`.
- Tests e2e : lot de trois écritures, la deuxième dans un exercice clos → deux recodées (codes, rôles `base`, groupes,
  `version` + 1, audit), la deuxième dans `failed`, intacte ; version périmée ; ligne déjà codée ; ligne d'une autre
  écriture ; date avant la borne ; société sans année réglée (`failed` `VAT_RECODING_BEFORE_FIRST_YEAR`,
  `details.firstAssessedYear: null`) ; période verrouillée (Administrateur en session sans accusé → `failed`
  `LINE_ATTRIBUTES_CLOSED_PERIOD` ; avec accusé → recodée ; Comptable → `…_ADMIN_ONLY` ; Administrateur par clé →
  `…_ADMIN_ONLY`) ; gel complet → `ACCOUNT_FROZEN` ; gel des montants → recodée ; refus de 81-4b (code d'une autre
  société → `VAT_CODE_NOT_FOUND` ; code de vente au débit d'une charge) ; correction (un autre code que la proposition) ;
  facture validée recodée (ses montants, son lettrage, ses identifiants de ligne inchangés) ; paire contre-passée
  dans le même lot ; groupe repris d'une **base** déjà codée du même code (écriture déjà codée en partie, code choisi :
  recodée, `warnings` `VAT_AMOUNT_DEVIATION` quand le groupe porte sa ligne de TVA) ; méthode effective, code imposable
  sur une écriture sans ligne de TVA → recodée, `warnings` `VAT_AMOUNT_DEVIATION` (`found` `"0.00"`, *validation P3*) ; code d'une ligne `tax` seule
  **non** rejoint (numéro libre) ; année en reçu → `failed` `VAT_RECODING_RECEIVED_MODE` ; année en TDFN, écriture à
  ligne de TVA → `failed` `VAT_RECODING_NET_RATE_VAT_LINE` ; 201 écritures / 1001 lignes / doublons → `400` ;
  Consultation et clé `read-only` → `403` ; multi-société (écriture d'une autre société → `failed` `NOT_FOUND`, aucune
  fuite de ses données) ; **rien d'écrit** pour un élément refusé (version, `updated_at`, lignes, audit) ;
  **interblocage** (test de dépôt : `refus_d_element` rend `false` pour un 1213 et pour chaque variant non métier ;
  test de route : un interblocage provoqué sur la deuxième écriture rejoue le lot entier, aucun `500`, aucune écriture
  dans `failed` pour lui).

**AC-5 — Inventaires, registres, documentation.**
- **Inventaire clos des écrivains** (`crates/kesh-api/tests/journal_frozen_inventory.rs`, Epic 88) : la story **n'écrit
  aucun `UPDATE journal_entry_lines` ni `UPDATE journal_entries`** de son cru ; elle appelle `apply_in_tx`. *(Validation P4)* 82-2a inscrit sa fonction d'écriture privée en `GardeeParAppelants` et ouvre un inventaire par appelant (d) dont **le seul appelant est `apply_in_tx`** (82-2a, AC-10) : la boucle de cette story appelle `apply_in_tx`, non la fonction d'écriture, et **n'a rien à y ajouter** ; T0 relit que l'inventaire (d) ne liste pas les appelants de `apply_in_tx`. *(Validation P5)* L'analyseur relève aussi les **littéraux** (`ecritures_du_texte`, `journal_frozen_inventory.rs:223` sur `epic/tva-8-gels`) : les lectures `FOR UPDATE` n'y comptent pas (`:633`), mais un message d'`Invariant` de cette story qui citerait « UPDATE journal_entries » y entrerait — les messages ne citent pas de SQL d'écriture. Un test de dépôt prouve que le refus du gel **s'exécute** par ce chemin (gel
  complet → `failed` `ACCOUNT_FROZEN`, rien d'écrit).
- **Registre des routes** (`crates/kesh-api/tests/audit_route_registry.rs`) : `("post", "vat_recoding::apply", Traced,
  Rejouee)` (nom à confirmer ; patron des lignes `journal_entries::*`, `:588`). Le registre ne porte que les routes
  **mutantes** (`LIB_ROUTES`, « Les routes mutantes de `crates/kesh-api/src/lib.rs` », `:495-496`) : la lecture n'y entre
  pas *(validation P1 : la fiche y inscrivait aussi le `GET`)*.
- **`dates_recues_garde.rs`** *(validation P2 : la P1 écrivait que `from` et `to` « s'inscrivent à la garde » ;
  validation P3 : `from` et `to` deviennent des champs `NaiveDate` d'une structure `Deserialize`, AC-2)* : la garde
  relève les champs `NaiveDate` des items `Deserialize` ; ceux-ci portent `dates_recues::date`, elle les voit et les
  accepte — **aucune** entrée `EXCEPTIONS` (une entrée sans cible la fait rougir). Deux tests dans
  `dates_bornes_e2e.rs` (date hors 1000-9999 → `400` nommant le paramètre), patron de ses cas `vat-settings` et du
  paramètre `date` de `GET /api/v1/vat-rates`.
- **`audit_route_registry.rs`, volet (c)** : le nom `retry_app_on_deadlock` figure dans le **corps du handler**, non dans
  une fonction auxiliaire ; preuve dynamique : un test de `rejeu_interblocage_e2e.rs` (patron des routes `AppError`).
- `admin_pat_denied_e2e.rs` : aucune entrée (routes du Comptable).
- **Pattern 5** (`docs/MULTI-TENANT-SCOPING-PATTERNS.md`, table « Where This Applies ») : la séquence de l'application
  (sentinelle, écritures par `id` croissant, celle de `apply_in_tx` écriture par écriture, et le cycle possible avec la
  réaffectation de 36-16a, AC-4 « Ordre des verrous ») s'y ajoute.
- **`docs/api-external.md`** : section « Recoder les écritures sans code TVA — `GET /api/v1/vat-recoding/lines`,
  `POST /api/v1/vat-recoding/apply` » (borne basse, filtre, proposition et équivalences, toutes les lignes et
  `candidate`, verdict des gels et contrôles à blanc « conseil, non garantie », pagination, forme du lot, rôle `base` et
  groupe attribués par le serveur, accusé, `{ accepted, failed }` et codes par élément, audit par écriture, ce que la
  route ne fait pas : lignes des comptes de TVA (82-4), lignes de document (TVA-5), exercice clos, années en reçu
  (TVA-7), écritures d'une année en TDFN ou au taux forfaitaire qui portent une ligne de TVA) ; les raisons sans
  proposition (dont `VAT_LINE_TO_PAIR`, avec renvoi vers la section de l'appariement de 82-4) ; l'ensemble clos des
  `errorCode` d'un élément ; tableau des codes d'erreur (§ 10, forme `` | `statut` | `VAT_…` | ``) :
  `VAT_RECODING_BEFORE_FIRST_YEAR` (`400`, réponse de la lecture hors borne et élément de `failed[]`),
  `VAT_RECODING_LINE_ALREADY_CODED`, `VAT_RECODING_RECEIVED_MODE`,
  `VAT_RECODING_NET_RATE_VAT_LINE` (`409`, rendus dans `failed[]`) ; **cette story classe elle-même les quatre dans `AUTRES_CODES_VAT`** de la garde de 81-5a (ce ne sont pas des refus de ligne du formulaire ; une ligne par code, dans un fichier de test du frontend, **même commit** que les lignes du tableau : aucune fusion ne laisse la garde rouge, C-82-0-8 ; `npm run test:unit` entre au gate de la story, T6 ; C-82-3b-19) ; 82-3c n'a plus qu'à relire le classement, et 82-4a classe de même `VAT_PAIRING_NO_LONGER_MATCHES` ; paragraphe « Interblocages » : la
  route s'ajoute aux routes rejouées.
- **Manuel, captures, E2E Playwright** : aucun contrôle visible dans cette story — ils sont à 82-3c (AC-10 de sa fiche :
  `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`), qui présente aussi les raisons et codes neufs de
  cette fiche *(validation P1)*.
- **Tableau des ressources** (§ 7 de `docs/api-external.md`) *(validation P4)* : une ligne « Recodage TVA » (lecture `GET /vat-recoding/lines`, ouverte aux clés `read` d'un Administrateur ou d'un Comptable ; écriture `POST /vat-recoding/apply`, `read-write`), « *depuis la release de l'Epic 82* ».
- **Serveur MCP** : inchangé (lecture seule, aucun outil d'écriture ; C-82-2-12).

**AC-6 — i18n serveur.** Messages (`crates/kesh-i18n/locales/*/messages.ftl`, quatre locales) : `error-vat-recoding-before-first-year`
(argument : l'année ; rendu aussi par le `400` global de la lecture, AC-2 ; *validation P3* : la lecture ne le rend
qu'avec une année — sans année, elle répond `200` vide —, la forme sans année, « aucune année de TVA n'est réglée », ne
sert qu'au bras exhaustif pour `year: None`, par un sélecteur Fluent sur l'argument), `error-vat-recoding-line-already-coded`,
`error-vat-recoding-received-mode`, `error-vat-recoding-net-rate-vat-line` — un message par code, exigé par les bras
exhaustifs d'`AppError::into_response` ; **seul le premier est rendu en pratique** (le `400` de la lecture) : les autres
ne servent qu'à un refus d'élément qui s'échapperait (défense) — pas de clé `too-many-groups` (AC-4, pas 5) ; dans
`failed[]`, le client lit le **code** et `details`, jamais un message (patron batch, C-82-3b-14), et 82-3c traduit les
codes et les sept raisons sans proposition côté client *(validation P1 : la phrase « les codes d'élément qui
n'ont pas de réponse d'erreur unitaire en ont une pour l'écran » ne disait pas lesquels)*.

## Tasks / Subtasks

- [ ] **T0 — Relire au code les dépendances avant de commencer** (aucune ligne de code avant) : 82-2 fusionnée — sous
  le nom que son découpage lui aura donné (82-2a) — (`apply_in_tx`, `Ctx` et son `books_locked_through`,
  `EntryAttributesChange`, `Change`, `LineAttributesError`, la liste de ses variantes de `DbError` pour
  `refus_d_element`, la fonction de dépôt des contrôles de TVA et sa conversion en `LigneACoder`, statut au `REGISTRE` de
  l'inventaire, lecture verrouillée des lignes, fonction de détails des refus) ; 81-4a et 81-4b fusionnées (`LineVat`,
  `proposer_code` et sa forme d'entrée, `controler_lignes`, `LigneACoder` et l'analyse du rôle et du type des comptes,
  `CodeLu`, forme de `JournalEntryLineResponse.vat`, `idx_jel_vat_code`) ; 81-5a (`groupFor`, la règle du groupe par
  code que `attribuer_groupes` reprend ; *validation P5* : la garde du § 10, sa forme de ligne et le fichier qui porte
  `AUTRES_CODES_VAT`, où s'ajoutent les quatre `VAT_RECODING_*`, AC-5) ; les lecteurs de codes et de taux sur pool seul (AC-3) ; Epic 88 fusionné
  (`screen_freeze_facts`, `freeze_bounds_in_tx`, `GestureVerdictResponse`) ; 81-3 (`load_for_company`, `couverture`).
  Relire les lignes citées et la libération des points de sauvegarde dans `reconciliation.rs`. Écarts au Change Log,
  ligne lue citée. Si 82-2 ou l'Epic 88 manquent : **attendre**.
- [ ] **T1 — Fonctions pures** (AC-1) : tests rouges d'abord.
- [ ] **T2 — Lecture** (AC-2) : requête des candidates, `COUNT`, curseur, paires, proposition ; tests e2e.
- [ ] **T3 — Aperçu** (AC-3) : `screen_freeze_facts_many` et la réécriture de `screen_freeze_facts` sur elle (tests 88-2
  verts sans retouche), contrôles à blanc (rôle et type des comptes, conversion partagée avec 82-2), lecteurs de codes et de taux rendus
  génériques sur l'exécuteur, taux mémorisés *(amendé le 2026-12-06 : périodes lues par intervalle, C-82-3b-d7)* ; tests.
- [ ] **T4 — Application** (AC-4) : `vat_recoding::apply_entry_in_tx`, route, points de sauvegarde, `refus_d_element` et rejeu,
  `raison_d_ecriture` au pas 3, détails des refus partagés ; tests e2e (dont « rien d'écrit » par refus) ; *(validation
  P6)* **mesure de la durée d'un lot plein** (200 écritures, 1000 lignes, dont des refus) contre `innodb_lock_wait_timeout`,
  au Dev Agent Record, et abaissement des bornes selon C-82-3b-5 si elle l'approche.
- [ ] **T5 — Registres, i18n, documentation** (AC-5, AC-6).
- [ ] **T6 — Gates** : par story, nextest (gate complet : dépôts de `kesh-db` touchés, ciblage interdit en boucle) ; le
  frontend n'est touché que par le classement des quatre codes dans la garde de 81-5a : `npm run test:unit`, `npm run check` et `lint-i18n-ownership` entrent au gate ; `gate-ci` et E2E complet à la fin de l'epic. Base de gate remise à zéro avant tout gate complet.
  Propagation après chaque correctif : greper `vat-recoding`, `VAT_RECODING_`, `MAX_RECODING_`, `RECEIVED_MODE`,
  `NET_RATE_VAT_LINE`, `VAT_LINE_TO_PAIR`, `ENTRY_PARTLY_CODED`, `refus_d_element`, `AUTRES_CODES_VAT`, les valeurs `200` et
  `1000` dans les fichiers de la story, `screen_freeze_facts` sur code, fiche, i18n et `docs/api-external.md`.

## Dev Notes

### L'existant, lu au code

- **Réglages** (branche de l'epic) : `load_for_company` `crates/kesh-db/src/repositories/vat_settings.rs:31`,
  `status_at_on` `:82` (deux requêtes par date : la page ne l'appelle pas par écriture, elle charge une fois et juge par
  `statut_a_la_date`, `crates/kesh-core/src/accounting/vat_settings.rs:469`) ; `couverture` `:339`.
- **Codes** : `list_by_company` `crates/kesh-db/src/repositories/vat_codes.rs:53`, `list_equivalences_by_company` `:73`
  (les deux sur `&MySqlPool`, `:54`, `:74` : à rendre génériques, AC-3), `find_by_id_for_company` `:108`.
- **Taux** : `find_for_category_at_date` `crates/kesh-db/src/repositories/vat_rates.rs:226` (sur `&MySqlPool`, `:227`).
- **Années** : `VatConsideration::Received` `crates/kesh-core/src/accounting/vat_settings.rs:100` ; `VatMethod`
  (`Effective`, `NetTaxRate`, `FlatRate`) `crates/kesh-core/src/accounting/vat_codes.rs:97`.
- **Garde de portée des clés** : `crates/kesh-api/src/middleware/auth.rs:145` (clé `read` refusée sur les seules
  méthodes mutantes).
- **Écritures** : `has_revaluation_line` `crates/kesh-db/src/repositories/journal_entries.rs:139` ; `reverses_entry_id`
  `crates/kesh-db/src/entities/journal_entry.rs:144` ; `MAX_LINES_PER_ENTRY` = 500
  (`crates/kesh-api/src/routes/journal_entries.rs:496`) : un lot de 1000 lignes tient au moins deux écritures pleines.
- **Patron du geste** : `crates/kesh-db/src/repositories/project_reassignment.rs` (`lock_company_sentinel_in_tx` `:93`,
  `lock_entries_and_lines_in_tx` `:149`).
- **Lot** : `accept_batch` `crates/kesh-api/src/routes/reconciliation.rs:2192`, points de sauvegarde `:2236-2237` ;
  `grouped_settlements.rs` `:45` (nom constant), `:438` (`SAVEPOINT`), fonction `refuse` (échec du retour au point de
  sauvegarde → `Err`).
- **Epic 88** (`epic/tva-8-gels`, `816e77980`) : `screen_freeze_facts` `crates/kesh-db/src/repositories/journal_entries.rs:1926`,
  `modification_state` (doc « une transaction, pas une connexion ») ; `freezes.rs` `Gesture` `:157`, `Gel::rank` `:214`,
  `edit_permission` `:406`, `GelFacts` `:461`, `gels_from_facts` `:488` ; `EditPermissionResponse`,
  `GestureVerdictResponse`, `FreezeCauseResponse` `crates/kesh-api/src/routes/journal_entries.rs:287`, `:299`, `:309`.
- **Routes** : `comptable_routes` `crates/kesh-api/src/lib.rs:651` ; `dates_recues::date` (`crates/kesh-api/src/dates_recues.rs:43`) et `routes::vat::requete` (`crates/kesh-api/src/routes/vat.rs:53`).

### Pièges

- **Ne rien juger deux fois** : la décision des gels est `edit_permission`, les contrôles de TVA sont ceux de 81-4b, le
  geste est `apply_in_tx`. La lecture **conseille** avec les mêmes fonctions ; l'application **tranche** par le geste.
- **Ne pas recoder les lignes des comptes de TVA** : elles relèvent de l'appariement (82-4). Une base codée ici peut être
  liée plus tard à une ligne de TVA par 82-4 : le groupe attribué ici est celui que 82-4 reprendra (groupe par code).
  Le recodage ne place **jamais** une base dans le groupe d'une ligne `tax` sans base (AC-1) : ce serait apparier sans
  le contrôle base × taux de la conception § 8, point 3.
- **Ne pas proposer ce que le grand livre ne peut pas dire** : reçu (rôles différés, TVA-7), TDFN ou taux forfaitaire
  avec ligne de TVA (base hors TVA), écriture déjà codée en partie (part non déductible) — `raison_d_ecriture`, une
  fonction, lue par la liste et par l'application.
- **N+1 requêtes** : charger les réglages, codes, équivalences et défauts **une fois** par requête ; faits de gel en
  lot ; taux mémorisés *(amendé le 2026-12-06 : périodes lues par intervalle, C-82-3b-d7)*.
- **Point de sauvegarde et interblocage** : InnoDB annule la transaction entière sur un interblocage ; c'est pourquoi
  l'interblocage se reconnaît **avant** le `ROLLBACK TO SAVEPOINT`, qui échouerait (1305) : erreur globale, rejouée,
  jamais un refus d'élément (`refus_d_element`, AC-4).
- **L'accusé par clé d'API** : jamais (`may_acknowledge` exige la session), même pour un Administrateur.
- **Les montants ne changent pas** : le geste l'assure ; un test d'égalité avant / après (82-2, AC-7) s'étend au lot.

### Fichiers communs (avec d'autres stories ou epics)

- `crates/kesh-db/src/repositories/journal_entries.rs` (`screen_freeze_facts`, propriété de l'Epic 88) : la fonction en
  lot s'ajoute, la fonction unitaire se réécrit sur elle sans changer son contrat — à dire au responsable de l'Epic 88
  s'il y travaille encore.
- `crates/kesh-core/src/accounting/vat_settings.rs` (81-3, fusionnée) : une fonction ajoutée.
- Registres (`audit_route_registry.rs`, `journal_frozen_inventory.rs`), catalogues i18n,
  `docs/api-external.md` : un bloc par story, compteurs recomptés après la fusion.
- *(Validation P5)* Le fichier de test du frontend qui porte `AUTRES_CODES_VAT` (81-5a ; 82-4a y classe aussi
  `VAT_PAIRING_NO_LONGER_MATCHES`) : une ligne par code, conflit résolu en gardant les deux côtés.

### References

- Conception § 0, § 1.3, § 7.2, § 7.3, § 8, § 9.2, § 11 (risques 5, 7, 8), § 12 TVA-2.3.
- Fiches : 82-2 (AC-1 à AC-10, C-82-2-2, Q-82-2-3, Q-82-2-4), 81-4a (AC-1 à AC-4), 81-4b (AC-1 à AC-5), 81-3 (AC-9),
  88-2 (AC-1, AC-4 à AC-6) ; mère 82-3.
- `CLAUDE.md` § *Pattern batch*, § *Un appariement automatique propose*, § *Migration breaking policy* (aucune migration).

## Notes de version

*Ajout, sans migration.* **Recoder les écritures sans code TVA** : sur une période choisie à partir de la première
année de TVA réglée, et sur les comptes choisis (par défaut, ceux qui portent un code par défaut), Kesh liste les
lignes sans code avec le code qu'il propose — le défaut du compte, ou son équivalent pour la méthode de l'année — et dit
ce qui empêcherait de les recoder (exercice clos, compte gelé, période verrouillée à confirmer par un Administrateur).
Vous confirmez par lots ; chaque écriture recodée est tracée à l'audit, les montants ne changent pas, et les factures,
avoirs et factures fournisseur validées se recodent par leurs écritures. Ne se recodent pas ici : les années décomptées
selon les contre-prestations reçues, et, en TDFN ou au taux forfaitaire, les écritures qui portent une ligne de TVA.
API : `GET /api/v1/vat-recoding/lines`,
`POST /api/v1/vat-recoding/apply` (lot de 200 écritures et 1000 lignes au plus, réponse `{ accepted, failed }`, clés
`read-write`).

## Choix autonomes et questions produit

### Choix

- **C-82-3b-1** — Deux routes neuves sous `/api/v1/vat-recoding/` (lecture paginée, application) plutôt qu'une route de
  lot sur `/journal-entries` : le recodage est une opération de TVA sur un filtre, non un geste sur une écriture.
- **C-82-3b-2** — Borne basse = 1er janvier de la **première année réglée couverte par une inscription** ; société sans
  telle année → `200` vide (`firstAssessedYear: null`), non une erreur : l'écran guide. Alternative : `409` — un état
  de la société n'est pas une erreur du client.
- **C-82-3b-3** — Comptes **par défaut** = ceux qui portent un code par défaut (sans eux, les lignes de banque et de
  bilan inonderaient la liste) ; un compte cité explicitement est listé même sans défaut (lignes « sans proposition »,
  codables à la main). Les comptes de TVA sont exclus (82-4).
- **C-82-3b-4** — Le serveur pose **`base`** et **attribue le groupe** (un groupe par code dans l'écriture, repris d'une
  ligne **`base`** de ce code s'il en est, sinon le plus petit numéro libre — la règle de `groupFor` de 81-5a, AC-4 ;
  jamais le groupe d'une ligne `tax` sans base, ce qui serait l'appariement de 82-4 sans son contrôle base × taux,
  *validation P1*) ; le client ne choisit qu'un code. Alternative : groupe envoyé par le client — deux sources du
  groupe, et un client pourrait lier une base au mauvais groupe.
- **C-82-3b-5** — Lot borné à **200 écritures et 1000 lignes** (un appel ≈ une page de l'écran à la taille maximale) ;
  pages de 50 écritures par défaut, 200 au plus. *(Validation P6)* **Si la durée mesurée d'un lot plein (AC-4, « Durée du
  lot et verrous ») impose d'abaisser les bornes** : les constantes `MAX_RECODING_ENTRIES` et `MAX_RECODING_LINES`
  changent seules, et la même modification propage la valeur (greper `200` et `1000`, T6) au tableau de la § 10, aux tests
  de borne (201 / 1001), à `limit` et à `accountIds` si la page doit suivre, et à la fiche 82-3c (découpage de l'envoi et
  choix 50 / 100 / 200), que l'orchestrateur est averti de rouvrir ; l'abaissement s'écrit au Change Log.
- **C-82-3b-6** — **Patron batch** (`{ accepted, failed }`, un point de sauvegarde par écriture, une transaction par lot),
  non le tout-ou-rien de `apply_in_tx` sur un lot : une écriture gelée entre l'aperçu et la confirmation ne doit pas
  faire échouer les 199 autres. `apply_in_tx` est appelée **une écriture à la fois**, ce que sa signature permet.
  Conforme à `CLAUDE.md` § *Pattern batch* ; l'accusé, propre à chaque écriture exposée, devient un refus d'élément.
  *(Validation P1)* Le rejeu est celui de la route (`retry_app_on_deadlock`), l'interblocage étant reconnu **avant**
  le retour au point de sauvegarde (`refus_d_element`) ; la piste `retry_with` sur `LineAttributesError` que décrit
  82-2a (AC-9) vaut pour un appel de lot tout-ou-rien, que cette story n'emploie pas.
- **C-82-3b-7** — Aucune action d'audit neuve : l'entrée du geste par écriture (avant / après) est la trace. Alternative :
  une entrée de lot (période, comptes, nombres) — redondante ; à ajouter si le mainteneur la veut (Q-82-3b-2).
- **C-82-3b-8** — L'aperçu lit **toutes les lignes** de chaque écriture listée (contexte, contrôles à blanc sur
  l'écriture entière), `candidate` marquant celles du filtre.
- **C-82-3b-9** — Les **lignes de document** (`invoice_lines`, `credit_note_lines`, `supplier_invoice_lines`) ne reçoivent
  pas de code : la colonne n'existe qu'en TVA-5 (migration de cet epic-là). Conception § 8, point 4 : « le code s'y pose
  avec le recodage » — reporté à TVA-5, qui recopiera le code de l'écriture recodée (question au mainteneur Q-82-3b-1).
- **C-82-3b-10** — Le verdict et les contrôles de l'aperçu sont un **conseil** (lecture sans verrou) ; l'application
  rejuge sous verrou par le geste. Patron de `editPermission` (88-2).
- **C-82-3b-11** *(validation P1)* — **Années en contre-prestations reçues** : aucune proposition (`RECEIVED_MODE`) et
  l'application refuse (`VAT_RECODING_RECEIVED_MODE`). Contexte : la TVA y naît du règlement (art. 39 al. 2 LTVA) ; un
  `base` posé à la date d'une facture la compterait dans la période de la facture, et les rôles différés qui le
  diraient juste sont refusés jusqu'à TVA-7 (`VAT_ROLE_DEFERRED_NOT_SUPPORTED`, 81-4a). Alternatives : ne retenir que
  les écritures de pièces (factures, avoirs, factures fournisseur) et laisser recoder les écritures de caisse ou de
  banque, que la conception garde en rôles ordinaires (§ 1.5) — écartée ici : une écriture manuelle « débiteur à
  produit » est une créance sans pièce, que Kesh ne distingue pas d'une vente au comptant par une règle générique ;
  poser des rôles ordinaires et laisser TVA-7 les reprendre — écartée : un décompte faux entre-temps. Réversible :
  TVA-7 (7.1, 7.3) lèvera ce refus en posant les rôles différés. Une ligne isolée reste codable par le geste de 82-2,
  sous la responsabilité de l'utilisateur (Q-82-3b-5).
- **C-82-3b-12** *(validation P1)* — **TDFN et taux forfaitaire, écriture à ligne de TVA** : aucune proposition
  (`NET_RATE_VAT_LINE`) et l'application refuse (`VAT_RECODING_NET_RATE_VAT_LINE`). Contexte : la base y est le montant
  TVA comprise et l'écriture n'a pas de ligne de TVA (conception § 1.4) ; coder la ligne de produit d'une écriture tenue
  avec une ligne de TVA poserait une base hors TVA au chiffre 200. L'écriture se corrige d'abord (`PUT`), puis se
  recode. Alternative : proposer quand même et avertir — écartée : « Kesh refuse l'impossible » (§ 0, principe 5), et
  une base TVA comprise ne peut pas se lire sur cette écriture.
- **C-82-3b-13** *(validation P1)* — **Écriture déjà codée en partie** : ses lignes sans code sont listées sans
  proposition (`ENTRY_PARTLY_CODED`) ; un code choisi par l'utilisateur s'y applique. Contexte : la part non déductible
  de la scission (81-4b, C-4-18) est une ligne ordinaire sans attribut sur le compte de la charge ; la proposer en
  `base` doublerait la base du groupe. Alternative : exclure ces lignes de la liste — écartée : la concordance (TVA-3)
  les montrerait comme « à recoder » sans que l'écran les montre.
- **C-82-3b-14** *(validation P2, tranche Q-82-3c-2)* — **Aucun message traduit dans `failed[]` ni `check.refusal`** : la
  table close de motifs est côté client (C-82-3c-8 de 82-3c confirmé). Raisons : le patron batch de `CLAUDE.md` veut un
  `error_code` constant et un `details`, jamais un texte ; le serveur n'aurait de langue qu'à la requête et traduirait des
  codes que l'écran présente de toute façon par sa table ; l'ensemble des codes est clos et écrit (AC-4). Alternative :
  `message` par élément — une seconde source de texte à tenir en quatre langues. Réversible : champ ajouté plus tard.
- **C-82-3b-15** *(validation P2, demande de 82-4a, C-82-0-7)* — **`VAT_LINE_TO_PAIR`** : une écriture qui porte une ligne
  sur un compte de TVA sans code n'a pas de proposition de base seule (l'appariement de 82-4 rattache base et TVA
  ensemble et contrôle base × taux) ; le recodage ne la **refuse pas** : un code choisi à la main s'applique (comme
  C-82-3b-13). Alternative : refuser — écartée, l'utilisateur peut coder à la main une base sans TVA liée.
- **C-82-3b-16** *(validation P2)* — **Réemploi par 82-4** : projection, aperçu, boucle de lot, `FailedRecoding`, détails
  et bornes écrits génériques sur l'élément (AC-1, dernier point). Réversible : refactor interne.
- **C-82-3b-17** *(validation P3)* — **Le crate de chaque pièce réemployée** : fonctions pures dans `kesh-core`
  (`vat_recoding.rs`) ; lecture, contrôles à blanc, boucle de lot, `refus_d_element` et bornes dans `kesh-db`
  (`repositories/vat_recoding.rs`, `screen_freeze_facts_many` dans `journal_entries.rs`) ; formes JSON, `FailedRecoding`
  et la fonction de détails partagée avec la réponse unitaire dans `kesh-api` (`routes/vat_recoding.rs`, `errors.rs`).
  Contexte : `FailedRecoding.details` vient de la traduction de `kesh-api/src/errors.rs`, que `kesh-db` ne voit pas.
  Alternative : détails construits dans `kesh-db` — une seconde table de détails, que la réponse unitaire ne lirait pas
  (DRY). Réversible : déplacement interne. 82-4a l'attend dans `kesh-db` (ligne de dépendance de sa fiche) : à corriger
  là-bas, par l'orchestrateur.
- **C-82-3b-18** *(validation P3)* — **La borne basse, une réponse** : la lecture hors borne rend `400
  VAT_RECODING_BEFORE_FIRST_YEAR` (`details.firstAssessedYear`), le même code et les mêmes `details` que l'élément refusé
  de l'application, par la même variante `DbError::VatRecodingRefused`. Alternative : `400 VALIDATION_ERROR` — ne porte
  ni `details` ni message propre (`AppError::Validation(String)`). Une société sans année réglée : lecture `200` vide,
  application qui refuse chaque écriture (`year: None`, `details.firstAssessedYear: null`) — la borne se juge par
  écriture (AC-4, pas 2), jamais par un `400` global, que le patron batch réserve à la forme de la requête.
- **C-82-3b-19** *(validation P4, C-82-0-8)* — **Les quatre `VAT_RECODING_*` sont classés dans `AUTRES_CODES_VAT` par cette story**, non par 82-3c : les lignes du § 10 (tableau relevé par la garde de 81-5a, tous statuts) rougiraient `npm run test:unit` dès la fusion de 82-3b. Coût : un cinquième module (un fichier de test du frontend), à la borne ; pas de découpage. Alternative : ne pas écrire de lignes au tableau (`failed[]` en sections, comme 82-5a, C-82-5-26) — écartée : la lecture hors borne rend un vrai `400` de requête. Réversible : une ligne par code.
- **C-82-3b-20** *(validation P5)* — **`limit` hors de 1-200 refusé en `400 VALIDATION_ERROR`**, non écrêté comme dans les
  listes paginées existantes (`credit_notes.rs:163`, `payment_batches.rs:246`, `.clamp(1, 200)`) : la même requête refuse
  déjà `accountIds` au-delà de 200, et un client qui demande 500 écritures doit savoir qu'il n'en reçoit pas 500 sans
  compter la page. L'écran (82-3c) n'envoie que 50, 100 ou 200. Alternative : écrêter — muet. Réversible : assouplir
  plus tard ne casse aucun client.


### Questions produit

- **Q-82-3b-1** — **Lignes de document et TVA-5** : quand `invoice_lines.vat_code_id` naîtra, faudra-t-il recopier sur
  les lignes d'une facture déjà validée le code posé sur son écriture par ce recodage ? Proposé : oui, par TVA-5
  (5.x), d'après le compte et le taux de chaque ligne ; à inscrire à sa fiche.
- **Q-82-3b-2** — Une entrée d'audit **de lot** (qui, période, comptes, nombres recodés et refusés) en plus des entrées
  par écriture ? Proposé : non (C-82-3b-7).
- **Q-82-3b-3** — **Factures à plusieurs taux sur un même compte de produit** : la proposition vient du défaut du compte
  (taux normal) ; une écriture de facture dont une partie est au taux réduit reçoit la mauvaise proposition, que
  l'utilisateur corrige ligne par ligne (82-3c), et que l'appariement (82-4) révèlera (TVA ≠ base × taux). Proposé :
  s'en tenir là ; une proposition tirée du taux des lignes de la facture serait une règle de plus, à TVA-5.
- **Q-82-3b-4** — **Exercice clos** (82-2, Q-82-2-4) : ses lignes sont listées non recodables ; le recodage historique
  d'un exercice clos exige sa réouverture. Proposé : suivre la conception (§ 7.2).
- **Q-82-3b-5** *(validation P1)* — **Recodage d'une année en reçu** : le refus de C-82-3b-11 vaut jusqu'à TVA-7. Faut-il
  que TVA-7 (7.1 ou 7.3) offre le recodage des années en reçu passées (rôles différés posés sur les écritures de pièces,
  transferts au règlement) ? Proposé : oui, à inscrire à la fiche de TVA-7 ; d'ici là, le recodage s'arrête aux années
  en convenu.
- **Q-82-3b-6** *(validation P1)* — **82-3c** doit présenter les trois raisons neuves (`RECEIVED_MODE`,
  `NET_RATE_VAT_LINE`, `ENTRY_PARTLY_CODED`) et les deux codes neufs (`VAT_RECODING_RECEIVED_MODE`,
  `VAT_RECODING_NET_RATE_VAT_LINE`), et le numéro de la contre-passation (`reversedByEntryNumber`) : à reporter à sa fiche
  par l'orchestrateur (cette passe ne la touche pas).
  *(Validation P2)* Mise à jour : **sept** raisons (`VAT_LINE_TO_PAIR` ajoutée) et **quatre** codes `VAT_RECODING_*`
  (`TOO_MANY_GROUPS` retiré), classés à `AUTRES_CODES_VAT` ; `check.refusal.line` = `lineOrder` ; ensemble clos des
  `errorCode` (AC-4) ; pas de message dans `failed[]` (C-82-3b-14, Q-82-3c-2 tranchée : table client).
  *(Validation P3)* Mise à jour : la lecture hors borne rend `400 VAT_RECODING_BEFORE_FIRST_YEAR` (non `VALIDATION_ERROR`,
  C-82-3b-18) ; à l'application, `details.firstAssessedYear` peut être `null` (société sans année) ; en méthode
  effective, l'aperçu d'un code imposable sur une écriture sans ligne de TVA porte `check.warnings`
  `VAT_AMOUNT_DEVIATION` (`found` `"0.00"`, AC-3) — l'écran l'affiche, il n'est pas vide par construction.

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 82 (bmad-dev-story, mode non interactif).

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/epic-82/` : `e823b-clippy1..4.log`, `e823b/complet1.log` (nextest
complète, premier passage, 10 rouges corrigés), `e823b/cible1.log`, `e823b/cible2.log` (page bornée et mesure du lot
plein), `e823b/final.log` (nextest finale), `e823b/final/` (gate frontend), `e823b/e2e-final/` (E2E partiel),
`e823b-final.out` (résumé).

### Completion Notes List

- **Tests d'abord** : les tests de `premiere_annee_assujettie_reglee` ont été constatés rouges (compilation refusée,
  fonction absente) avant le code ; **écart** : ceux de `vat_recoding.rs` (kesh-core), du dépôt et de l'API ont été
  écrits en même temps que le code, puis vus rouges au premier passage de la nextest complète (`complet1.log` : 3 e2e
  du lot et la page bornée rouges, corrigés côté tests — colonne `actor_api_key_id`, doublon probable de montage).
- **AC-1** : `premiere_annee_assujettie_reglee` (`kesh-core/src/accounting/vat_settings.rs`) ; module pur
  `kesh-core/src/accounting/vat_recoding.rs` (`attribuer_groupes`, `raison_d_ecriture` et `FaitsEcriture`,
  `classer_candidate`, `RaisonSansProposition` et sa forme JSON) ; 20 tests unitaires. Pièces réemployées par 82-4 :
  `kesh-db/src/repositories/vat_recoding.rs` (lecture, aperçu, `appliquer_lot` générique sur l'élément par le trait
  `GesteDeLot`, `refus_d_element` exhaustif sans `_`, bornes `MAX_RECODING_*`), `screen_freeze_facts_many`
  (`journal_entries.rs`), `kesh-api/src/routes/vat_recoding.rs` (formes JSON, `FailedRecoding`, `reponse_de_lot`
  générique) et `errors::details_d_element`.
- **AC-2 / AC-3** : `GET /api/v1/vat-recoding/lines` — une transaction de lecture, aucun verrou (test
  `la_lecture_d_une_page_ne_tient_aucun_verrou`), requêtes en nombre borné (test `une_page_lit_en_un_nombre_borne_de_requetes`,
  compteur `Questions` de la session : même nombre pour 3 et 30 écritures sur les mêmes dates — les taux se lisent une fois
  par (juridiction, catégorie, date) distincts, la mémoire que prescrit la fiche) ; `screen_freeze_facts` réécrite sur
  `screen_freeze_facts_many` (tests 88-2 verts sans retouche, et test d'égalité lot / unitaire).
- **AC-4** : `POST /api/v1/vat-recoding/apply` — lot `READ COMMITTED`, sentinelle et réglages une fois,
  `SAVEPOINT sp_<rang>`, `apply_entry_in_tx` (pas 1 à 6), le geste de 82-2a par écriture, rejeu
  `retry_app_on_deadlock("vat_recoding::apply")` dans le corps du handler (preuve dynamique `interblocage_rejoue`).
- **Mesure du lot plein (T4)** : 200 écritures, 1000 lignes, 20 refus de version — **5,431 s** pour
  `innodb_lock_wait_timeout` = 50 s (test ignoré `mesure_d_un_lot_plein`, lancé une fois, `cible2.log`). Moins du
  quart du délai : **les bornes ne baissent pas** (C-82-3b-5).
- **`EXPLAIN` sur base synthétique de quelques dizaines de milliers de lignes : non relevé** (écart) — la fiche
  l'attend au Dev Agent Record ; à relever à la revue ou à l'intégration (les requêtes partent de
  `idx_journal_entries_company_date` par le filtre société et période, et des lignes par `idx_jel_entry`).
- **`EXPLAIN` relevé à la revue de code P1 (M-3)** — serveur de test de la place 1 (MariaDB 10.11.19), base jetable
  `kesh_e823b_explain` (migrations, semis, puis jeu synthétique : deux sociétés, 15 000 écritures de 3 lignes chacune
  par société, soit **30 000 écritures et 90 000 lignes**, dates réparties sur 2020-2030, une ligne de produit sur trois
  sans code, compte de produit à défaut ; `ANALYZE TABLE` passé). Les deux requêtes telles que `lire_page` les forme
  (un compte retenu, page de 201). Scripts et sortie complète hors dépôt : `e823b/explain-donnees.sql`,
  `e823b/explain-requetes.sql`, `e823b/explain.log`.
  - **`COUNT`** (année 2024) : `je` en `range` sur `idx_journal_entries_company_date` (`Using index`, 1352 lignes
    lues), puis `jel` en `ref` sur `idx_jel_entry` (3 lignes par écriture, filtre `vat_code_id IS NULL` et compte
    appliqué sur la ligne). Sur toute la période (2020-2030) : 15 000 écritures lues — **linéaire en la période de la
    société**, jamais en la table entière (l'autre société n'est pas lue).
  - **Page** (année 2024) : même accès `range` sur `idx_journal_entries_company_date`, `EXISTS` réécrit en semi-jointure
    (`FirstMatch(je)`) sur `idx_jel_entry`, sous-requête du nombre de lignes `DEPENDENT SUBQUERY` sur
    `uq_jel_entry_order` (`Using index`, 3 lignes par écriture) ; `Using filesort` pour `ORDER BY entry_date, id`
    (l'index est `entry_date DESC`). 601 écritures lues pour 201 rendues. Avec curseur : `range` sur la même clé
    (`key_len` 19, la date bornée par le curseur), 677 lignes estimées. Toute la période : 605 lues pour 201 rendues.
  - **Conclusion** : aucun parcours de table, aucun `idx_jel_vat_code` (conforme à la fiche : il ne sert pas ce filtre) ;
    le coût dominant est le `COUNT` du filtre entier, proportionnel aux écritures de la période choisie. Rien à indexer
    pour cette story.
- **AC-5** : registre des routes (`vat_recoding::apply_recoding`, `Traced`, `Rejouee` ; compteurs recomptés :
  182 routes, 173 tracées, 35 rejouées, 186 avec les routes de test), `securite.tex` (173 des 182, 173 + 4 + 5 = 182),
  `dates_bornes_e2e.rs` (deux sondes `from`, `to`), `dates_recues_garde.rs` (`COMPTE_CHAMPS` 84 → 86, relevé par la
  garde), `services_motif.rs` (le `begin_read_committed` du lot), Pattern 5, `docs/api-external.md` (section, § 7,
  § 10 — quatre lignes —, paragraphe des interblocages), `AUTRES_CODES_VAT` (+ 4, même commit que le § 10),
  inventaire des écrivains : rien à ajouter (aucun SQL d'écriture neuf).
- **AC-6** : quatre messages × quatre locales ; `error-vat-recoding-before-first-year` porte un sélecteur
  (`year` ou `none`), inscrit à `SELECTEURS_RESOLUS_COTE_SERVEUR` (`kesh-i18n/src/loader.rs`) — un **cinquième crate**
  touché pour sa garde (écart au décompte des modules, sans code de production).
- **Gardes du dépôt rencontrées** : les tests du dépôt sont en module **en ligne** dans `vat_recoding.rs` (et non en
  fichier `#[path]`), car `audit_acteur_garde.rs` (angle mort 2) et `chf_line_lexical.rs` lisent un fichier de `src`
  entier comme de la production ; aucun SQL sur `vat_rates` dans les tests (garde `vat_rates_acces_garde.rs`).
- **Écarts déclarés à la fiche** : C-82-3b-d1 à d6 du registre (trait au lieu d'une fermeture ; `sp_<rang>`,
  identifiants ≤ 0 refusés, `READ COMMITTED` ; `from`/`to` en `Option` exigés par le handler ; curseur hexadécimal ;
  `est_ligne_de_reevaluation` partagée et `lock_full_in_tx` `pub(crate)` ; `details_d_element`). L'équivalence de
  méthode du test e2e est posée par SQL, non par l'API de 81-1a. Aucun manuel ni capture : aucun contrôle visible
  (82-3c).
- **Gates** : voir l'entrée du Change Log de fin de développement (chiffres relevés aux journaux).

### File List

- `crates/kesh-core/src/accounting/mod.rs`, `vat_settings.rs`, `vat_settings_tests.rs`, `vat_recoding.rs` (neuf),
  `vat_recoding_tests.rs` (neuf)
- `crates/kesh-db/src/errors.rs`, `repositories/mod.rs`, `repositories/journal_entries.rs`,
  `repositories/line_attributes.rs`, `repositories/vat_codes.rs`, `repositories/vat_recoding.rs` (neuf),
  `repositories/vat_rates.rs` et `tests/vat_rates_at_date.rs` (revue de code P1)
- `crates/kesh-api/src/errors.rs`, `lib.rs`, `routes/mod.rs`, `routes/journal_entries.rs`, `routes/vat_recoding.rs` (neuf)
- `crates/kesh-api/tests/vat_recoding_e2e.rs` (neuf), `audit_route_registry.rs`, `dates_bornes_e2e.rs`,
  `dates_recues_garde.rs`, `services_motif.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, `crates/kesh-i18n/src/loader.rs`
- `frontend/src/lib/features/journal-entries/vat-refusals.test.ts`
- `docs/api-external.md`, `docs/MULTI-TENANT-SCOPING-PATTERNS.md`, `docs/manual/fr/chapitres/administration/securite.tex`
- `_bmad-output/implementation-artifacts/epic-82-choix-autonomes.md`, cette fiche, `sprint-status.yaml`

## Change Log

- 2026-12-05 — Fiche créée (agent de fiche, mode non interactif), fille de 82-3 : six AC, quatre modules (pas de découpage
  de plus), dépendances 82-2 (fiche), 81-4a (en revue), 81-4b (fiche), 81-3, 81-2a, 81-1a (fusionnées), 88-2 (done sur sa
  branche, non fusionnée). Choix C-82-3b-1 à C-82-3b-10, questions Q-82-3b-1 à Q-82-3b-4. Statut `drafted`, validation à
  lancer.
- 2026-12-05 — **Validation P1** (revue adversariale, passe complète, contexte frais ; rapport `82-3b-validate-p1.md`
  au dossier des journaux de l'epic) : **0 CRITICAL, 1 HIGH, 9 MEDIUM, 8 LOW** avant remédiation, tous venus de la
  conception d'origine de la fiche (première passe : aucun recyclage). Remédiés : H1 (années en contre-prestations
  reçues : aucune proposition, refus `VAT_RECODING_RECEIVED_MODE`, C-82-3b-11, Q-82-3b-5) ; M1 (TDFN et taux forfaitaire,
  écriture à ligne de TVA : `NET_RATE_VAT_LINE`, refus `VAT_RECODING_NET_RATE_VAT_LINE`, C-82-3b-12) ; M2 (écriture déjà
  codée en partie, part non déductible de la scission : `ENTRY_PARTLY_CODED`, C-82-3b-13) ; M3 (`attribuer_groupes`
  alignée sur `groupFor` de 81-5a : jamais le groupe d'une ligne `tax`, plus petit numéro libre) ; M4
  (`classer_candidate` prend l'entrée de la proposition ; `raison_d_ecriture` neuve) ; M5 (contrôles à blanc : rôle et
  type des comptes, conversion en `LigneACoder` partagée avec 82-2) ; M6 (lecteurs de codes et de taux sur pool seul,
  rendus génériques pour la transaction de lecture) ; M7 (`refus_d_element` exhaustif, interblocage reconnu avant le
  retour au point de sauvegarde, rejeu par `retry_app_on_deadlock`) ; M8 (interface de 82-2a : `Ctx.books_locked_through`,
  `version` et `lineId` jugés par `apply_in_tx`, non rejugés) ; M9 (clés `read` admises sur la lecture). LOW : registre
  des routes sans le `GET`, `Couverture::None`, « bornes du lot », numéros de la paire contre-passée, manuel et captures
  à 82-3c, `idx_jel_vat_code` et `EXPLAIN`, cycle de verrous avec 36-16a au Pattern 5, AC-6 précisé. Modules : quatre,
  inchangés (pas de découpage). Q-82-3b-6 (à reporter à 82-3c). Statut laissé `drafted` : des findings au-dessus de LOW
  appellent une passe P2 (contexte frais, autre modèle).
- 2026-12-05 — **Validation P2** (revue adversariale, passe complète, contexte frais ; rapport `82-3b-validate-p2.md`) :
  **0 CRITICAL, 0 HIGH, 6 MEDIUM, 9 LOW** avant remédiation. Origine : M1 à M5 et LOW de la conception d'origine de la
  fiche ou de ses interfaces (aucun ne naît d'une remédiation de la P1, sauf M1 en partie : la P1 avait posé la lecture
  des rôles sans en regarder le verrou) ; M6 vient de la demande de 82-4a. Remédiés : M1 (la lecture des rôles et types de
  82-2a est `LOCK IN SHARE MODE` : paramètre `Lecture`, `Conseil` à la liste et au pas 3 ; source des faits de
  `raison_d_ecriture` au pas 3) ; M2 (les refus `VAT_RECODING_*` : variante `DbError::VatRecodingRefused`, statuts du § 10,
  classement à `AUTRES_CODES_VAT` ; `TOO_MANY_GROUPS` retiré, inatteignable à 500 lignes par écriture : `Invariant`) ;
  M3 (Q-82-3c-2 tranchée, C-82-3b-14 : pas de message dans `failed[]`, ensemble clos des `errorCode` écrit) ; M4
  (`dates_recues_garde.rs` ne voit pas une chaîne analysée à la main : tests de `dates_bornes_e2e.rs`) ; M5 (`fxRevaluation`
  lu en lot, non par `has_revaluation_line`, privée et unitaire) ; M6 (`VAT_LINE_TO_PAIR`, `FaitsEcriture`, réemploi par
  82-4, C-82-3b-15 et -16, test « groupe repris d'une ligne de TVA » précisé). LOW : `check.refusal.line` = `lineOrder` et
  `reason`, plafond de lignes par page, comptes archivés par défaut, pas 4-5 tolérants à un `lineId` étranger, corps du
  handler et test de rejeu, noms des fonctions de 82-2a, conversions `inscription()` / `reglage()`, renvoi à 82-4 dans
  l'API. Modules : quatre, inchangés. Statut laissé `drafted` : des MEDIUM appellent une passe P3.
- 2026-12-05 — **Validation P3** (revue adversariale, passe complète, contexte frais ; rapport `82-3b-validate-p3.md`) :
  **0 CRITICAL, 0 HIGH, 4 MEDIUM, 9 LOW** avant remédiation. Origine : M1 vient d'une remédiation de la P1 (« une page
  rend `check.warnings: []` ») et M2 d'une remédiation de la P2 (C-82-3b-16) — **recyclage**, signal de découpage déclaré
  au mainteneur (modules : quatre, inchangés ; défauts distincts, non un même défaut revenu) ; M3 de la conception
  d'origine, rendue contradictoire par la table des statuts de la P2 ; M4 de la conception d'origine. Remédiés : M1
  (81-4b avertit d'un groupe sans ligne `tax` en méthode effective, C-4b-v1-4 : l'aperçu d'un code imposable sur une
  écriture sans ligne de TVA porte `VAT_AMOUNT_DEVIATION`, tests de l'AC-3 et de l'AC-4 récrits) ; M2 (les pièces
  réemployées par 82-4 ne peuvent pas vivre dans le module pur de `kesh-core` ; crate de chacune écrit, `FailedRecoding`
  et ses détails dans `kesh-api`, C-82-3b-17) ; M3 (la lecture hors borne rend `400 VAT_RECODING_BEFORE_FIRST_YEAR` par
  la variante de l'application, `AppError::Validation(String)` ne portant ni `details` ni message propre, C-82-3b-18) ;
  M4 (application sans année réglée : `BeforeFirstYear { year: None }`, refus par écriture, message à deux formes).
  LOW remédiés : `from` et `to` par une structure `Deserialize` et `routes::vat::requete` (patron des `GET` datés, la
  garde des dates les voit) ; `accountIds` au-delà de 200 ; clés `read` refusées au `POST` ; `NOT_FOUND` par la variante
  de 82-2a (la fonction du patron rend `Invariant`) ; `error_code` de `LineAttributesUnknownLine` à fixer avec 82-2a ;
  contrat de `lire_roles_types_in_tx` au regard de 82-2a P4 (requête de `lock_types_by_ids_in_tx`, `Lecture`
  `pub(crate)`, `private_interfaces`) ; `VatYear::reglage()` rend `Option` ; `grouped_settlements.rs:438` ; citation du
  doc-comment de la garde des dates. À reporter par l'orchestrateur : 82-4a (place de `FailedRecoding`, ligne
  `dates_recues_garde.rs` périmée), 82-3c (code de la borne, `firstAssessedYear: null`, avertissements de l'aperçu),
  82-2a (paramètre `Lecture` de `lire_roles_types_in_tx`, `error_code` de `LineAttributesUnknownLine`). Statut laissé
  `drafted` : des MEDIUM appellent une passe P4. Ajout, à la demande de l'orchestrateur (82-4a P1) : `RefusRecodage` ouvert à
  `PairingNoLongerMatches { tax_line_id }` (`409 VAT_PAIRING_NO_LONGER_MATCHES`), ajoutée par 82-4a, dans l'ensemble clos.
- 2026-12-05 — **Validation P4** (revue adversariale, passe complète, contexte frais ; rapport `82-3b-validate-p4.md`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 8 LOW** avant remédiation. Origine : le MEDIUM vient d'une remédiation de la P2 (M2 : lignes du § 10 classées « à 82-3c ») — **recyclage**, sans défaut des remédiations de la P3 (relues au code : `requete`, `dates_recues::date`, `VatYear::reglage`, `Couverture`, `Lecture`, `is_safe_method` conformes) ; les LOW viennent de la conception d'origine ou de la mise à jour de 82-2a. Remédiés : M1 (la story classe elle-même ses quatre codes dans `AUTRES_CODES_VAT`, 81-5a ajoutée aux dépendances, gate frontend, cinquième module à la borne, C-82-3b-19, C-82-0-8) ; LOW : `LINE_ATTRIBUTES_UNKNOWN_LINE` et `lire_roles_types_in_tx` `pub(crate)` fixés par 82-2a ; inventaire des écrivains (l'appelant est `apply_in_tx`) ; `limit` hors bornes ; `idx_jel_vat_code` ne sert pas le filtre ; pas 4 avant le jugement de la `version` ; durée du lot et verrous sous point de sauvegarde ; audit par clé d'API ; ligne du § 7. Statut laissé `drafted` : un MEDIUM appelle une passe P5. À reporter par l'orchestrateur : 82-3c (classement déjà fait), 82-4a (classe `VAT_PAIRING_NO_LONGER_MATCHES`).
- 2026-12-05 — **Validation P5** (passe ciblée, une lentille : chasse aux régressions des commits de la P4 — la remédiation
  et son complément `check` ; contexte frais ; rapport `82-3b-validate-p5.md`, prompt versionné
  `82-3b-validate-prompt-p5.md`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW** avant remédiation. **Complément de la P4 non
  inscrit à son entrée, inscrit ici** : `check` toujours présent, `{ "warnings": [] }` pour une écriture sans proposition,
  refusée par les gels ou de réévaluation (AC-2, demande de 82-4a P3 ; relu : cohérent avec AC-3, 82-3c et 82-4a). Origine :
  le MEDIUM vient de la remédiation de la P4 — **recyclage** (le compte rendu, non le code) : (M1) l'entrée P4 déclarait
  remédiés deux LOW, « durée du lot / verrous » et « audit par clé d'API », dont la fiche ne portait aucune ligne (diff de
  la P4 relu) → écrits : puce « Durée du lot et verrous » de l'AC-4 (verrous tenus jusqu'au `COMMIT`, même pour un élément
  refusé : InnoDB ne les libère pas au `ROLLBACK TO SAVEPOINT` ; durée d'un lot plein mesurée au développement) et acteur
  de l'audit (`Acteur::from(&current_user)`, `audit.rs:38` ; `actor_type = 'api_key'` ; test e2e). LOW remédiés : (L1)
  81-5a « exigée » sans motif, alors que 82-4a la tient pour conditionnelle → motif écrit (C-82-0-8), fichier de la
  garde nommé à relire ; (L2) T0, propagation de T6 et « Fichiers communs » ignoraient la garde et `AUTRES_CODES_VAT` ;
  (L3) résidu « ou l'obtient de 82-2a à son T0 » (paramètre `Lecture`, déjà écrit par 82-2a) et état « 82-2a en
  validation » périmé (`ready-for-dev`) ; (L4) `limit` refusé hors bornes, écart non écrit au `clamp` des listes
  existantes (`credit_notes.rs:163`, `payment_batches.rs:246`) et sans test → C-82-3b-20, test ; (L5) inventaire des
  écrivains : les littéraux comptent (`journal_frozen_inventory.rs:223`, `:633` sur `epic/tva-8-gels`) ; (L6) complément
  `check` absent du Change Log (ci-dessus). Relus sans finding : `LINE_ATTRIBUTES_UNKNOWN_LINE` (82-2a `:262`, C-82-2a-p6-2),
  `lire_roles_types_in_tx` `pub(crate)` (82-2a `:368-372`), `GardeeParAppelants` et inventaire (d) (82-2a `:451-456` ;
  `journal_frozen_inventory.rs:91`), `idx_jel_entry` (`20260412000001_journal_entries.sql:50`), `idx_jel_vat_code`
  (`20261204000001_journal_lines_vat.sql:77` sur la branche de 81-4a), pas 4 avant `apply_in_tx`, ligne du § 7 (forme
  « depuis la release de l'Epic 82 » de 82-1a et 82-5a), garde de 81-5a (fiche 81-5a, AC-8 : tous statuts, égalité
  exacte), cinq modules à la borne. Signal de splitting : recyclage du compte rendu, modules inchangés (cinq) — déclaré
  au mainteneur. Statut laissé `drafted` : un MEDIUM appelle une passe P6.
- 2026-12-05 — **Validation P6** (passe ciblée, une lentille : chasse aux régressions du commit de la P5 ; contexte frais ;
  rapport `82-3b-validate-p6.md`, prompt versionné `82-3b-validate-prompt-p6.md`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW**
  avant remédiation. L'entrée P5 ne déclare rien qui ne soit au diff (relu : sept remédiations, toutes présentes). Relus au
  code sans finding : `Acteur::from(&current_user)` (`audit.rs:38`), `NewAuditLogEntry::par` (`audit_log.rs:263`), garde
  `audit_acteur_garde.rs` (motif `Acteur::utilisateur(`), `lock_company_sentinel_in_tx` (`project_reassignment.rs:93`,
  `FOR UPDATE`, tenue jusqu'au `COMMIT`), `clamp(1, 200)` de `credit_notes.rs:163` et `payment_batches.rs:246`,
  `ecritures_du_texte` (`journal_frozen_inventory.rs:223`, `:633` sur `epic/tva-8-gels` : production hors commentaires, les
  lectures `FOR UPDATE` n'y comptent pas), 82-2a (`lire_roles_types_in_tx(…, lecture: Lecture)`, statut `ready-for-dev`),
  garde de 81-5a (AC-8, `vat-refusals.test.ts` à l'AC-13). Origine : aucun MEDIUM ; les LOW viennent de la remédiation de la P5
  (recyclage de rédaction, sans défaut de code ni de droit). Remédiés : (L1) phrase contradictoire laissée par la P5 au
  contrat de `lire_roles_types_in_tx` (« cette story lui fait prendre un paramètre … ou l'obtient … c'est fait ») →
  « 82-2a l'écrit, cette story ne la modifie pas » ; (L2) « les bornes du lot baissent (C-82-3b-5) » : C-82-3b-5 ne disait
  rien de l'abaissement → ses suites écrites (constantes, § 10, tests 201 / 1001, 82-3c) ; (L3) la mesure de la durée d'un
  lot plein n'était dans aucune tâche → T4 ; (L4) `limit=0` / `201` et `accountIds` à 201 absents de la liste des tests e2e
  de l'AC-2 → ajoutés ; (L5) 81-5a « exigée » sans règle si elle manque, 82-4a la tenant pour conditionnelle → « on attend »
  écrit aux Dépendances, écart déclaré à l'orchestrateur (82-4a à aligner ou à garder conditionnelle, choix de
  l'orchestrateur). Signal de splitting : aucun (cinq modules, à la borne ; pas de recyclage de sévérité). Statut passé à
  `ready-for-dev` : aucun finding au-dessus de LOW.
- 2026-12-06 — **T0 / étape 0 du développement** (agent de développement), relu au code sur la branche partie de
  `7ec063969`, lignes citées : 82-2a **fusionnée** — `apply_in_tx` (`crates/kesh-db/src/repositories/line_attributes.rs:461`),
  `Ctx { company_id, acteur, may_acknowledge, acknowledge, books_locked_through }` (`:163-173`), `EntryAttributesChange`
  (`:151`), `Change` à trois états (`:120`), `LineAttributesError { entry_id, error }` (`:189`), `lignes_a_coder` (`:296`,
  la conversion « lignes en base → `LigneACoder` »), `lire_roles_types_in_tx(conn, company_id, ids, lecture: Lecture)`
  `pub(crate)` (`:327`), la lecture verrouillée `lock_full_in_tx` (`:359`, privée — **écart** : rendue `pub(crate)` pour
  le pas 1, C-82-3b-d5 ; elle rend `Err(id)` pour une écriture absente, que le pas 1 traduit en `NOT_FOUND`, la fonction
  du patron `lock_entries_and_lines_in_tx` de `project_reassignment.rs:159` n'étant pas employée) ;
  `vat_lines::controler_tva_in_tx` (`crates/kesh-db/src/repositories/vat_lines.rs:145`) — non appelé par l'aperçu, qui
  joue la fonction pure `controler_lignes` sur des réglages, codes et taux lus une fois (N+1 évité ; `controler_tva_in_tx`
  relit le statut par appel) ; `DbError::LineAttributesUnknownLine` → `LINE_ATTRIBUTES_UNKNOWN_LINE`
  (`crates/kesh-db/src/errors.rs`, `error_code`) ; inventaire (d) : `write_attributes_in_tx` `GardeeParAppelants("apply_in_tx, …")`
  (`crates/kesh-api/tests/journal_frozen_inventory.rs:168-172`), les appelants de `apply_in_tx` n'y sont pas listés :
  rien à ajouter. Epic 88 **fusionnée** : `screen_freeze_facts` (`journal_entries.rs:2063`), `Lecture` `pub(crate)`
  (`:1972`), `freeze_bounds_in_tx` (`accounts.rs:4661`), `GestureVerdictResponse` (`routes/journal_entries.rs:356`).
  81-4a/81-4b fusionnées : `JournalEntryLineResponse.vat` omis sans TVA (`skip_serializing_if`, `routes/journal_entries.rs:232-235`) ;
  `proposer_code(EntreeProposition)` (`kesh-core/src/accounting/vat_lines.rs:224`). Lecteurs : `vat_codes::list_by_company_in_tx`
  existe déjà (82-3a, `vat_codes.rs:75`) — réemployé ; `list_equivalences_by_company` reçoit sa variante `_in_tx` sur le même
  patron ; `find_for_category_at_date` est déjà générique (et prend la juridiction, 81-1c, `vat_rates.rs:255`). 81-5a :
  la garde est `frontend/src/lib/features/journal-entries/vat-refusals.test.ts:13` (`AUTRES_CODES_VAT`). **Écart déclaré**
  (leçon de la revue P1 de 82-3a, M-1, M-2, C-82-3b-d2) : `SAVEPOINT sp_<rang>` (non `sp_<entryId>`), identifiants ≤ 0
  refusés en `400`, transaction du lot en `READ COMMITTED`.
- 2026-12-06 — **Développement terminé** (agent de développement) : T0 à T6 ; aucune migration. Branche reprise de
  `epic/82-saisie-recodage` avant les gates finaux (`2888ad86a`, conflit de `vat-refusals.test.ts` résolu par union :
  les sept codes de l'assistant de 82-1a et les quatre `VAT_RECODING_*`). **Gates réellement exécutés**, au dernier
  commit de code `52194b316` : `cargo fmt --check` vert ; `cargo clippy --workspace --all-targets -D warnings` vert
  (`e823b-clippy4.log`, avant les deux derniers commits de tests, ceux-ci repassés par la nextest) ; nextest complète
  (place 1, base remise à zéro) **8084/8084**, 21 ignorés (`e823b/final.log`) — le premier passage
  (`complet1.log`) rendait 10 rouges, tous de la story (gardes du dépôt et tests), corrigés ; nextest ciblée de la
  page bornée et de la mesure du lot plein 2/2 (`cible2.log` : **5,431 s** pour 200 écritures / 1000 lignes, délai
  d'attente 50 s) ; gate frontend : `check`, `lint-i18n-ownership`, `test:unit` **7511/7511 (423 fichiers)**, `build`
  verts (`e823b/final/`) ; E2E partiel (aucune spec touchée ni neuve : la story n'a pas d'écran) — `smoke.spec.ts` et
  `account-vat-defaults.spec.ts`, **3/3** (`e823b/e2e-final/`). Non exécutés : `gate-ci` et E2E complet (fin
  d'epic) ; `EXPLAIN` sur base synthétique (écart, au Dev Agent Record). Statut `review`.
- 2026-12-06 — **Revue de code P1** (passe complète, modèle A, contexte frais, lecture seule ; rapport
  `82-3b-review-p1.md`) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW**. Prémisses relues au code avant correction, toutes
  vraies (aucun rejet). Corrigés, en un lot :
  - **M-1** (lectures de taux croissant avec les dates distinctes de la page ; `taux_a_la_date` faisait un
    `find_for_category_at_date` par (juridiction, catégorie, date)) : fonction de dépôt neuve
    `vat_rates::periodes_des_categories` (une requête par juridiction pour l'intervalle des dates de la page, prédicat
    de `PorteeTaux::ALaDate` lié à `(au, du)`, `jurisdiction = ?` comme l'exige la garde des accès) et résolution en
    mémoire `vat_rates::taux_resolu` ; `MemoTaux` retiré. Tests : `une_page_lit_en_un_nombre_borne_de_requetes` passe à
    des dates **toutes distinctes** (3 puis 30 écritures, une semaine d'écart) ; `periodes_et_taux_resolu_egalent_la_lecture_datee`
    (`vat_rates_at_date.rs`, 32 comparaisons à chaque borne, taux désactivé, futur, catégorie absente, casse, autre
    juridiction, intervalle). Rouge sans le correctif : établi par lecture (l'ancienne mémoire lit une fois par date
    distincte : 27 lectures de plus pour 30 dates), **non exécuté** sur l'ancien code. C-82-3b-d7 au registre.
  - **M-2** (tests manquants) : `une_page_s_arrete_avant_de_depasser_la_borne_de_lignes` (onze écritures de 500 lignes :
    dix rendues, 5000 lignes, `nextCursor` sur la dixième, reprise sur la onzième sans curseur) et
    `un_compte_archive_a_defaut_est_retenu_par_defaut` (compte archivé à défaut : retenu, ligne candidate, proposition
    `Compte`). Tests du code existant, sans correctif de production.
  - **M-3** (`EXPLAIN`) : relevé sur le serveur de la place 1, base jetable de 30 000 écritures et 90 000 lignes (deux
    sociétés) ; plans au Dev Agent Record (accès `range` sur `idx_journal_entries_company_date`, lignes par
    `idx_jel_entry`, aucun parcours de table ; rien à indexer).
  - **L-1** : réglages de TVA relus à chaque écriture du lot (`apply_entry_in_tx`, pas 2) ; `GesteRecodage` ne porte
    plus que le contexte ; C-82-3b-d8 au registre (précise C-82-3b-d2), doc-comment de la route.
  - **L-2** : l'équivalence du test `proposition_par_equivalence_en_tdfn` est créée par `POST /api/v1/vat-codes` (81-1a),
    réponse contrôlée ; l'`INSERT` direct est retiré.
  - **L-3** : clé `read` d'un utilisateur Consultation → `403` (`roles_et_cles_de_la_lecture`).
  - **L-4** : table des rôles et types des comptes construite une fois par page, avant la boucle.
  - **L-6** : `docs/api-external.md`, `accepted` et `failed` dans l'ordre des `entryId` croissants, non celui de la
    requête.
  - **L-5** (`plan-comptable.tex:465-466`, « ligne par ligne ») : **non corrigé ici**, pour 82-3c (AC-10 de sa fiche).
  Aucun renvoi en issue. Valeurs grepées après correctif (`mémoris`, `MemoTaux`, `catégorie-date`, « réglages une
  fois ») : seules copies, l'AC-3 et l'AC-4 de cette fiche (écarts déclarés par C-82-3b-d7 et -d8, texte des AC laissé)
  et le doc-comment de la route (corrigé). Écart de procédure : un doc-comment de module de `vat_rates.rs` a été modifié
  par un script de remplacement au lieu de l'outil d'édition (contenu relu au diff). **Gates réellement exécutés** :
  `cargo fmt --check` vert ; `cargo clippy --workspace --all-targets -D warnings` vert (`e823b-clippy-rp1.log`) ;
  nextest **complète** (place 1, base remise à zéro) **8087/8087**, 21 ignorés (`e823b/review-p1.log`), les six tests
  neufs ou modifiés compris. Frontend non touché (pas de gate frontend), aucun écran (pas d'E2E). Statut laissé
  `review` : des MEDIUM appellent une passe P2.
- 2026-12-06 — **Revue de code P2** (passe complète, modèle B, contexte frais, lecture seule ; rapport
  `82-3b-review-p2.md`) — décompte **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW**, tous du périmètre, tous corrigés, aucun
  rejeté, aucun renvoyé en issue. **Aucune ligne de production modifiée.**
  - **L-1** : notes d'amendement datées dans l'AC-3, l'AC-4, T3 et la ligne de risque (relevés datés laissés).
  - **L-2** : limite de collation documentée dans le doc-comment de `taux_resolu` (la catégorie se compare à la casse
    près, non aux accents), figée par le test `taux_resolu_ne_compare_la_categorie_qu_a_la_casse`.
  - **L-3** : test `periodes_aux_bornes_de_l_intervalle` (`[2024-01-01, 2024-01-01]` rend le seul 8,10 ;
    `[2023-12-31, 2023-12-31]` le seul 7,70 ; comparés à la lecture datée).
  - **L-4** : phrase ajoutée à C-82-3b-d8 (fenêtre réduite à une écriture, non supprimée).
  Valeurs grepées après correctif (`mémoris`, « réglages une fois ») : seules copies restantes, les relevés datés du Dev
  Agent Record, laissés. **Gates réellement exécutés** : `cargo fmt --all --check` vert ; `cargo clippy -p kesh-db
  --all-targets -D warnings` vert (clippy du workspace entier non rejoué : seuls `kesh-db` et son binaire de test sont
  touchés) ; nextest ciblée `binary(vat_rates_at_date)` (place 1, base remise à zéro) **16/16** (`e823b/review-p2.log`),
  les deux tests neufs compris (un premier essai du test d'accents a rougi sur une clé unique du semis, corrigé dans le
  test). Nextest complète non rejouée (précisions de l'orchestrateur : lot sans code de production, un doc-comment seul
  dans `vat_rates.rs`). Frontend non touché, aucun écran.
- 2026-12-07 — **Clôture** (orchestrateur). Boucle de revue close : P1 0/0/3/6 → P2 0/0/0/4 (remédiée sans code de
  production : un commentaire, deux tests, des notes de fiche et de registre ; nextest ciblée `vat_rates_at_date`
  16/16, clippy `kesh-db` vert). La nextest complète du dernier commit de code (`282952a6a`) est verte (8087/8087) ;
  le commit `fbe40ced4` ne touche que des tests et un commentaire de `kesh-db` : la nextest complète n'est pas rejouée
  pour lui (choix C-82-0-15). Statut : **`done`**.
