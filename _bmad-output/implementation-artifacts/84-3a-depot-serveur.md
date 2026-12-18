# Story 84-3a — Le dépôt, côté serveur : `…/vat-returns`

Status: done

<!-- Fiche écrite par bmad-create-story le 2026-12-07, en autonomie, sur `epic/tva-4-depots` (tête 3d8c680f0 : Epics
81, 82, 88-gels et 83-1a, 83-1b, 83-2a, 83-4a, 83-5a fusionnés ; 83-5b en fiche `ready-for-dev`, non développée).
Lignes citées : ce commit. Les fiches sœurs 84-1 et 84-2 n'existaient pas à l'écriture : ce que cette story en attend
est à la section « Dépendances », et se recontrôle à l'étape 0 du développement (T0). -->

## Story

En tant qu'**assujetti à la TVA (ou son comptable) qui tient ses livres dans Kesh**,
je veux **figer le décompte d'une période dans un brouillon de dépôt, en télécharger le XML tiré de cet instantané,
puis dire à Kesh « j'ai déposé ce décompte »**,
afin que **ce que j'ai envoyé à l'AFC reste conservé tel quel, que Kesh me prévienne si le grand livre a changé entre
le brouillon et le dépôt, et que le dépôt gèle ce qu'il compte**.

- Epic **84** (« Les décomptes TVA déposés », TVA-4 de la conception), story **84-3a** du découpage du kickoff
  (C-0-6) : serveur seul ; l'écran est 84-3b. Fichier d'epic : `_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md`.
- **Modules touchés** (règle de splitting préventif) : `kesh-api` (routes, service, erreurs, registres, tests),
  `kesh-i18n` (quatre catalogues), `docs/` (`api-external.md`, manuel FR). `kesh-db` seulement si 84-1 ne livre pas une
  lecture attendue ou ne prend pas ses verrous dans l'ordre de C-0-13 (D-1, alors nextest complète) ; l'en-tête figé
  n'y mène plus (84-1 le porte, `EnteteFige`, C-1-21, C-3a-20). `kesh-vat` et le frontend ne changent pas. **Trois
  modules, quatre au plus** dans le pire cas : sous le seuil, sans dérogation.
- **Aucune migration** (celle de l'epic est 84-1). **Contrat de l'API** : routes neuves seulement (aucune route
  existante ne change de comportement dans cette story ; le gel, qui en change, est 84-2).
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.
- **Aucun contrôle visible** : pas de capture d'écran (l'écran est 84-3b).

## Ce que la conception demande (recopié, fait foi pour le développement)

Conception finale de la TVA opposable (hors dépôt) : § 0 (principes 5 et 6), § 4, § 5, **§ 6.1**, § 7.2, § 9.2,
§ 11 risque 5, § 12 TVA-4 ; fichier d'epic (noms partagés) ; fiche 83-5b (XML).

1. **`vat_returns` porte une ligne par dépôt, jamais réécrite après le dépôt** (*validation P5 : exceptions de la même
   phrase de 84-1 et de C-0-16 — le passage à `superseded` d'une version remplacée par une correction (AC-9 étape 7), et
   les colonnes de réouverture d'une version `filed` regelée, réécrites à chaque réouverture (84-4a AC-4)*) ; un instantané des réglages (méthode,
   périodicité, mode), `figures` par chiffre, `rounding_5ct`, `xml_sha256`, `amount_due`, `filed_at`, `filed_by` ;
   `vat_return_lines`, instantané **par valeur** des lignes comptées (§ 6.1).
2. **« J'ai déposé ce décompte »** gèle les écritures comptées et la période (84-2), et Kesh **propose** d'avancer
   `books_locked_through` à la fin de la période déposée, **sans l'imposer** (§ 6.1).
3. **Le XML** est celui d'eCH-0217 2.0.0 : `typeOfSubmission` 1 (premier dépôt), 2 (rectificatif, 84-4a), 3
   (concordance, 84-5) ; arrondi aux 5 centimes de 500/510 facultatif, « confirmé au dépôt » (§ 5).
4. **Kesh refuse l'impossible, avertit sur le discutable** (§ 0.5) ; **signaler, jamais bloquer, sauf certitude**
   (consignes de l'epic).
5. **Générique** : méthode effective servie ; TDFN et forfait refusés comme le formulaire jusqu'à l'Epic 86 ; toutes
   les périodicités ; aucun nom de code du jeu suisse en dur.
6. **Contrat** (§ 9.2) : routes neuves `/api/v1/vat-returns…` ; `docs/api-external.md` suit.
7. **Conservation** : un dépôt ne se supprime jamais (art. 70 LTVA) ; seul un brouillon se supprime.

## Contexte au code (relevé à la tête 3d8c680f0)

- **Le formulaire** : `crates/kesh-api/src/services/formulaire_tva.rs`.
  `formulaire_tva_et_entree_sur(conn, acces, aujourd_hui, year, period)` (`:112`) lit et calcule **sur une connexion
  donnée** — utilisable dans une transaction d'écriture (`&mut *tx`) ; ordre des refus : `year_not_set`
  (`reglage_et_inscriptions`, `:46`), `404 VAT_PERIOD_NOT_FOUND` (`periode_du_chemin`, `:91`), puis
  `motif_d_indisponibilite` (`kesh-core/src/accounting/vat_form.rs:398` : `method_not_served` pour TDFN/forfait,
  `consideration_not_served`, `not_registered`). `periodes_de_l_annee_tva` (`:216`) rend la liste des périodes
  (`PeriodesDeLAnnee`, `:201`). `inscriptions_suisses` (`:262`), `numero_tva_a_la_date` (`:277`).
  `cle_du_titre_d_avertissement` (`:291`).
- **Routes du formulaire** : `crates/kesh-api/src/routes/vat_periods.rs` (`get_vat_periods`, `get_vat_period_form`,
  `export_vat_period_form`) ; montées dans `authenticated_routes` (`crates/kesh-api/src/lib.rs:1449-1462`).
  `annee_du_chemin` (`routes/vat_settings.rs`) juge l'année (`400`).
- **Le formulaire calculé** : `FormulaireTva` (`vat_form.rs:810`, `Serialize` seul) — `period`
  (`PeriodeDuFormulaire`, `:734` : `calendar_from/till`, `from/till` assujetties, `provisional`), `consideration`,
  `round_payable_to_5ct`, `figures` (`MontantDuChiffre`), `supplies_per_rate`, `acquisitions` (`LigneParTaux`,
  `:758`), `totals` (`:771`), `lines` (`LigneDuFormulaire`, `:785`, avec `contributions`, `Contribution` `:525` :
  `chiffre`, `rate`, `part`, `amount`), `warnings` (`blocking`, `:697`). `est_provisoire(fin, aujourd_hui)` =
  `fin >= aujourd_hui` (`:319`).
- **La crate XML** : `kesh_vat::generate(&VatReturn, &Options) -> Result<Declaration, Rejection>`
  (`crates/kesh-vat/src/lib.rs:165`) ; `Declaration { xml: String, payable_tax: Amount, warnings }` (`:127`).
- **Exigences** : `EXIGENCES_FORMULAIRE_TVA` (`services/rapports.rs:173`, tous rôles, clés admises). Règles des
  services R1-R8 (`services/mod.rs`) : un service **lit** (`Lecture`) et trace (`Trace`), il n'écrit pas les livres ;
  les écritures se font au handler par transaction et dépôt `kesh-db` (patron : `routes/vat_settings.rs`, `:650` à
  `:900`, verrou optimiste `before.version != body.version` → `DbError::OptimisticLockConflict`, `:728`, audit
  `audit_log::insert_in_tx` dans la même transaction, `:468`).
- **RBAC** : `comptable_routes` (`lib.rs:671`, `require_comptable_role`, Admin hérite) ; `authenticated_routes`
  (`lib.rs:1358`, tous rôles). Clés d'API : une clé `read` n'atteint que les méthodes sûres
  (`middleware/auth.rs:188`, `is_safe_method`) ; une clé `read-write` atteint les `POST`/`DELETE` du rang de son
  créateur. Pas de `require_not_pat` (réservé aux routes d'administration).
- **Acteur d'audit** : `Acteur { user_id, api_key_id }` (`kesh-db/src/entities/audit_log.rs:173`) et
  `NewAuditLogEntry::for_actor(user_id, api_key_id, action, …)` (`:238`) — jamais `NewAuditLogEntry::user(` (garde
  `tests/audit_acteur_garde.rs`).
- **Verrou de période** : `companies.books_locked_through` (`entities/company.rs:190`) ; pose par
  `POST /api/v1/companies/current/books-lock` (`lib.rs:762`, Admin + Comptable, `routes/companies.rs:699`) ;
  `companies::lock_books` (`kesh-db/src/repositories/companies.rs:1204`) refuse une borne `>= aujourd'hui`
  (`BOOKS_LOCK_BOUND_NOT_PAST`, `:1217` à la tête `3d637db09`) et une borne `<=` la borne actuelle (même fonction,
  quelques lignes plus bas).
- **Accroche déjà posée pour les dépôts** : `vat_settings::year_has_filed_period` (`kesh-db/src/repositories/vat_settings.rs:161`,
  rend `false`, marqueur `ACCROCHE-TVA-4`) — branchée par 84-1 ; `GelFacts.vat_returns_filed` et
  `Gel::VatReturnFiled` (`kesh-core/src/accounting/freezes.rs:190`, `journal_entries.rs:1913`, `:2190`,
  `project_reassignment.rs:412`) — alimentés par 84-2. *(Harmonisation de l'epic : ce sont les noms lus au code à la
  tête citée ; 84-2 remplace `Gel::VatReturnFiled` par `Gel::VatReturnFrozen` (rang 2 du gel) et `Gel::VatPeriodFiled`
  (rang 3 du gel), et `GelFacts` devient `{ vat_returns_filed: Vec<FiledVatReturn>, vat_returns_counting,
  vat_periods_reopened }`, alimentés par la lecture `filed_freeze_facts_in_tx` (écrite par 84-2 dans le module de
  84-1).)*
- **Registres** : `crates/kesh-api/tests/audit_route_registry.rs` (tuples `(méthode, handler, Status, Rejeu)`,
  `:600-630` ; compte `traced` asserté à **176**, `:1374`) ; `crates/kesh-api/src/audit_labels.rs` (`ENTITY_TYPES`,
  `:24` ; `ACTIONS`, `:76`) et ses clés `audit-log-entity-*` / `audit-log-action-*` (`messages.ftl`, ex. `:3979`,
  `:5103`) ; `tests/services_motif.rs` (`TABLE_DES_TRACES`, `:439`).
- **SHA-256** : `sha2 = "0.10"` (`crates/kesh-api/Cargo.toml:55`) ; fonction à **réemployer** :
  `crate::exports::metadata::sha256_hex(&[u8]) -> String` (`exports/metadata.rs:93`, hexadécimal minuscule) — non le
  `format!("{:x}", Sha256::digest(bytes))` de `document_storage.rs:433`, patron local, ni `auth::api_key::sha256_hex`
  (jetons).
- **Verrou de société** : `bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id)`
  (`kesh-db/src/repositories/bank_accounts.rs:2165`, `SELECT id FROM companies WHERE id = ? FOR UPDATE`), la sentinelle
  publique que prennent déjà les écritures des réglages de TVA (`routes/vat_settings.rs:662`, `:724`, `:792`, `:856`,
  `:937`) — non `verrouiller_societe` (`mcp_prompts.rs:315`, privée). ⚠️ **Les écrivains du journal ne prennent pas
  cette sentinelle** : création, `PUT` et suppression verrouillent d'abord l'**exercice** (`fiscal_years … FOR UPDATE`,
  `journal_entries.rs:689-691`, `:2604-2606`, `:3047-3052`) et lisent `books_locked_through` sans verrou (`:741`). Ce
  qui sérialise un dépôt avec eux est donc le verrou des **exercices de la période** (84-2, item 5 de ses
  Dépendances), non celui de la société.
- **Documentation** : `docs/api-external.md` § 7 (tableau des ressources, ligne « Décompte de TVA », `:246`) ;
  manuel `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` § `sec:decompte-tva` (`:521`) ;
  `docs/manual/fr/chapitres/administration/securite.tex` (rôles et actions d'audit, ex. `:122`).

## Décisions de la fiche (C-3a-k : à reporter au registre par l'orchestrateur)

- **C-3a-1 — Le brouillon fige tout ce qui fait le XML.** À sa création, Kesh calcule le formulaire (même calcul que
  `…/form`) **et** l'en-tête du XML (UID, nom de la société, instant de génération = instant de l'**horloge de
  l'application** au moment de la création — non `created_at`, posé par la base —, `productVersion` du binaire, texte
  du chiffre 280), et les fige dans l'instantané (D-1, C-3a-20). Le XML de l'instantané est
  donc **déterministe** : deux téléchargements, avant ou après le dépôt, rendent les mêmes octets, et le
  `xml_sha256` calculé au dépôt est celui du fichier que l'utilisateur a téléchargé. Alternatives : recalculer l'en-tête
  à chaque téléchargement (le `sha256` changerait à chaque fois avec `generationTime`) ; garder les octets en base
  (aucune colonne dans les noms partagés ; la pièce `xml_sent` de 84-6a garde, elle, le fichier réellement envoyé).
  Réversible.
- **C-3a-2 — Un brouillon ne naît que s'il produit un XML.** La création génère une fois le XML (sans le garder) et
  refuse comme 83-5b : `409 VAT_XML_FORM_NOT_FILEABLE` (avertissement bloquant du formulaire) et `422 VAT_XML_REJECTED`
  (refus de la conversion ou de la crate). Certitude : un tel décompte ne peut pas être déposé par fichier. Motif :
  `GET …/xml` d'un brouillon ne peut alors échouer que sur un invariant rompu. Alternative : brouillon admis, refus au
  téléchargement ; écartée (un brouillon sans XML ne sert à rien et gèlerait la période au dépôt).
- **C-3a-3 — Période non finie : refusée à la création** (`409 VAT_RETURN_PERIOD_NOT_ENDED`, code neuf, motivé :
  absent des noms partagés). Une période est finie quand `est_provisoire(fin assujettie, aujourd'hui)` est faux, c'est-à-dire
  quand le jour de Zurich est **postérieur** à son dernier jour assujetti *(validation P2 : jugé par le drapeau
  `form.period.provisional` du formulaire calculé, qui replie sur la fin calendaire quand aucune borne assujettie
  n'existe, `vat_form.rs:1104` et `:1114` — aucune seconde dérivation ; `details.till` = `period.till` ou, à défaut, `calendar_till`)*. Certitude : le dépôt gèlerait la période
  (`VAT_PERIOD_FILED`, 84-2) alors que des opérations y sont encore à saisir ; et la loi place la remise du décompte
  **après** l'expiration de la période (« dans les 60 jours qui suivent l'expiration de la période de décompte »,
  art. 71 al. 1 LTVA, `droit-tva.md` § délais). Le formulaire et le XML de 83-5b restent servis pour une période provisoire (aperçu).
  Le contrôle est rejoué au dépôt (défense : il ne peut qu'être vrai, le temps avançant). Question Q-3a-1.
- **C-3a-4 — Un seul brouillon par période** : une seconde création pour une période qui a déjà un brouillon (tout
  `kind`) → `409 VAT_RETURN_DRAFT_EXISTS` (code neuf, motivé : absent des noms partagés), `details.existingId`. Pour
  recalculer, l'utilisateur supprime le brouillon et en crée un autre. Alternative : remplacer le brouillon en place ;
  écartée (deux utilisateurs se l'écraseraient en silence). Réversible.
- **C-3a-5 — `POST /` ne crée ici que `kind = initial`.** `kind` facultatif, défaut `initial` ; `correction` →
  `400 VALIDATION_ERROR` qui renvoie à `POST /{id}/corrections` (84-4a) ; `annual` → `400 VALIDATION_ERROR` (84-5
  élargit, avec la période `0`). Une période qui a une version déposée (statut `filed`, `reopened` ou `superseded`) →
  `409 VAT_RETURN_ALREADY_FILED`, `details: { existingId, status, revision }` (la correction passe par la réouverture,
  84-4a).
- **C-3a-6 — Brouillon périmé : accusé explicite, refus seulement sur certitude** *(rédaction d'origine ci-dessous :
  la règle vivante est celle de l'encadré « Remplacé par C-0-15 » qui la suit ; le refus « sans accusé possible » n'existe plus, sauf pour le réglage de l'année changé ou disparu, `acknowledgeable: false` — *amendé par C-0-20*)*. Au dépôt, Kesh recalcule le
  formulaire de la période **sur la connexion de la transaction**, après **tous** les verrous de C-3a-11 (la vue de
  lecture de la transaction ne doit s'ouvrir qu'après eux, AC-9), et le compare à
  l'instantané (chiffres, lignes par taux, ensemble des lignes comptées et de leurs valeurs) et à l'en-tête figé (UID,
  nom). Écart → `409 VAT_RETURN_STALE` (`acknowledgeable: true`, écarts listés) tant que la demande ne porte pas
  `acknowledgeStale: true` ; avec l'accusé, le dépôt se fait **sur l'instantané** (ce qui a été envoyé), l'audit écrit
  l'accusé et les écarts. **Certitude** (refus sans accusé possible, `acknowledgeable: false`) : le réglage de l'année
  a changé (méthode, périodicité ou mode de l'instantané différents du réglage actuel — **ou réglage disparu**, la
  suppression de l'année étant admise tant qu'aucune période n'est déposée —, **jugé avant tout recalcul**) ou
  le recalcul refuse (`409 VAT_FORM_UNAVAILABLE`, `404 VAT_PERIOD_NOT_FOUND`) — l'instantané ne décrit plus la période selon le réglage qui gouverne
  (§ 0.4). Alternative : refus systématique ; écartée par la consigne « signaler, jamais bloquer, sauf certitude ».
  *(Remplacé par C-0-15 / harmonisation de l'epic, arbitrage A5 : le brouillon périmé se dépose **toujours** avec
  accusé. Règle vivante : tout écart — chiffres, lignes, en-tête, réglage changé ou disparu, recalcul qui refuse — rend
  `409 VAT_RETURN_STALE` avec `acknowledgeable: true` (le champ reste au contrat, toujours vrai — *amendé par C-0-20 : faux pour `settings_changed`*) ; `settingsChanged`
  et `reason` restent informatifs (*amendé par C-0-20 : plus pour `settings_changed`*) ; avec `acknowledgeStale: true`, le dépôt se fait sur l'instantané,
  `staleAcknowledged: true`, audit `stale_acknowledged`/`stale`. Seuls refus de certitude au dépôt : version optimiste
  périmée, décompte qui n'est plus un brouillon, période déjà déposée — *amendé par C-0-20 : plus le réglage de l'année changé ou disparu, quatrième refus de certitude*.)* *(**Amendé par C-0-20**, revue de code P1 : le
  réglage de l'année changé ou disparu redevient un refus de certitude, `acknowledgeable: false`, `reason: { code:
  "settings_changed" }` ; règle vivante à l'AC-10.)*
- **C-3a-7 — `filed_at` est l'instant du geste** (horloge de l'application, `maintenant()`), non une date saisie : le
  geste dit « j'ai déposé », la quittance du portail (pièce de 84-6a) dit quand. Alternative : date saisie ; écartée
  (aucune source, et rien ne la contrôle). Réversible (champ facultatif ajoutable).
- **C-3a-8 — *Remplacé par C-0-9 (orchestrateur), validation P1.*** `amount_due` reste **`NULL`** à la création et
  au dépôt et dans tout l'epic ; seule la story « Comptabiliser et payer », hors epic, l'écrira (C-0-9, C-0-11 ; la
  rédaction de C-0-9 citait `PUT …/payment` de 84-6a, sorti de l'epic par C-0-11). Le montant que
  Kesh calcule vit dans l'instantané (`totals.payableRounded`, 500 positif, 510 négatif) et se rend à part
  (`computedAmountDue`, C-3a-18). *(La rédaction d'origine fixait `amount_due` au `payableTax` du XML dès la
  création.)*
- **C-3a-9 — `rounding_5ct`** : champ facultatif `roundPayableTo5ct` de la création, défaut le réglage de l'année
  (`FormulaireTva.round_payable_to_5ct`) ; il gouverne le XML de l'instantané, sans paramètre au téléchargement.
  *(Validation P1.)* Comme 84-1 tire l'arrondi **de l'instantané** (jamais d'un second argument), un choix différent du
  réglage s'applique **au formulaire avant sa conversion** : `round_payable_to_5ct` remplacé et `totals.payable_rounded`
  recalculé par `vat_form::arrondir_solde(payable, choix)` (`kesh-core/src/accounting/vat_form.rs:924`, la seule
  écriture de la règle), dans une fonction pure `avec_arrondi(FormulaireTva, bool) -> Result<FormulaireTva, AppError>`
  de `services/depots_tva.rs`. Le recalcul du dépôt (AC-10) passe par la **même** fonction avec l'arrondi de
  l'instantané : l'arrondi n'est jamais une cause de péremption. *(Validation P2 :* les chiffres 500 et 510 de `figures` sont le solde
**exact** (`vat_form.rs:1069-1070`), seul `totals.payable_rounded` s'arrondit : `avec_arrondi` ne touche donc pas
`figures`. `arrondir_solde` rend `Err(Overflow)` hors de portée : `avec_arrondi` garde alors le solde exact et
l'avertissement `BoxUnresolved` déjà posé par `calculer_formulaire` (`vat_form.rs:1050-1057`), sans erreur nouvelle ;
le XML est refusé comme à la lecture du formulaire.*)
- **C-3a-10 — `businessReferenceId` du XML d'un dépôt** : `kesh-<from>_<till>-<type>-<id>` (patron de C-5b-9 plus
  l'identifiant du dépôt, comme C-5b-9 le prévoit), ≤ 48 caractères ; calculé, non stocké (l'identifiant n'existe
  qu'après l'insertion). `typeOfSubmission` par `kind` : `initial` → 1, `correction` → 2, `annual` → 3 (contenu de
  delta servi par 84-5 ; jusque-là `409 VAT_XML_SUBMISSION_TYPE_NOT_SERVED`, inatteignable ici puisque `POST /` ne crée
  pas d'`annual`). `match` exhaustif, sans joker.
- **C-3a-11 — Sérialisation : l'ordre unique de C-0-8 et C-0-13** *(récrit à la validation P1 ; la rédaction
  d'origine ne prenait que la société puis le décompte ; réalignée à la validation P2 sur C-0-13, qui place les
  exercices avant les lignes `vat_returns`)*. Création, dépôt et suppression prennent, dans cet ordre : 1) la
  sentinelle de société (`acquire_company_sentinel_lock`) ; 2) la ligne `vat_years (company_id, year)` en
  `SELECT … FOR UPDATE` (même si elle manque : le verrou de l'intervalle suffit, et le refus `year_not_set` suit) ;
  3) au dépôt seulement, les **exercices** qui chevauchent la période (`FOR UPDATE`, par `start_date`) ; 4) les
  lignes `vat_returns` visées (par les fonctions de 84-1, `id` croissant) ; 5) au dépôt seulement, les **écritures
  comptées** (`lock_for_filing_in_tx`, 84-1 et 84-2). La création et la suppression ne prennent pas d'exercice (rang 3
  sauté). Deux créations concurrentes de la même période ne font donc pas deux brouillons, et deux dépôts concurrents
  pas deux versions déposées ; l'unicité partielle de 84-1 (`uq_vat_returns_slot`) le garde en plus. La sentinelle et
  `vat_years` sérialisent avec les réglages de TVA (qui prennent la même sentinelle) ; **les exercices** sérialisent
  avec les écrivains du journal (qui ne la prennent pas, Contexte), lesquels tiennent l'exercice puis lisent
  `vat_returns` en lecture verrouillante (84-2 AC-5) : leur ordre est une sous-suite du nôtre, **sans cycle**. Le
  dépôt reste enveloppé dans `retry_app_on_deadlock` (opération `vat_returns::file`, `crates/kesh-api/src/retry.rs:40`)
  comme **défense** (un ordre rompu par une story voisine, 84-1 C-1-13, 84-4a AC-13), non comme moyen. Les bornes de
  la période (`period_start`, `period_end`), immuables, sont localisées par `lock_for_filing_in_tx` elle-même (lecture
  verrouillante de la ligne `id` prise juste après la sentinelle, 84-1) pour que les exercices se prennent avant les
  lignes `vat_returns` — le handler ne les lit pas *(validation P3 : la rédaction d'origine les faisait lire avant la
  transaction par le handler, qui n'en a plus l'usage)* ; si `lock_for_filing_in_tx` livrée par 84-1 prend
  `vat_returns` puis les exercices (sa rédaction d'avant C-0-13), T0 la signale à l'orchestrateur et la réordonne
  (**nextest complète**) — voir « Repris de 84-1 » (Dépendances).
  *(Harmonisation de l'epic : numérotation unique des rangs 1 à 5 — 1 sentinelle, 2 `vat_years`, 3 exercices (dépôt
  seulement), 4 versions `vat_returns` de la période, 5 écritures comptées (dépôt seulement). La fiche 84-1 est
  alignée : ce sont **ses fonctions qui prennent les rangs** — `lock_for_filing_in_tx` les rangs 1 à 5, dans cet
  ordre ; `lock_for_update_in_tx` (donc `delete_draft_in_tx`) et `create_draft_in_tx` les rangs 1, 2 et 4, la
  sentinelle comprise ; `creer_brouillon_in_tx` prend elle-même le **rang 1** (sentinelle, fonction publique) avant de
  lire le formulaire, puis `create_draft_in_tx` prend les rangs 2 et 4 (et reprend la sentinelle, idempotente) : aucune
  fonction publique de 84-1 ni de `vat_settings` ne verrouille la ligne `vat_years` seule, et la sentinelle suffit à
  sérialiser la lecture du formulaire avec les écrivains des réglages, qui la prennent aussi. Le dépôt ne prend donc
  rien lui-même avant `lock_for_filing_in_tx`.)* *(Validation P3 : la rédaction de l'harmonisation donnait à
  `creer_brouillon_in_tx` les rangs 1 et 2, le rang 2 sans aucune fonction pour le prendre.)*
- **C-3a-12 — Lectures par un service, écritures au handler.** `services/depots_tva.rs` (neuf) porte les lectures
  (liste, détail, lignes, XML) avec leurs `Exigence`s, et les fonctions **pures** (instantané ↔ formulaire, écarts,
  type de dépôt). `routes/vat_returns.rs` (neuf) porte les trois écritures (transaction, dépôt 84-1, audit), comme
  `routes/vat_settings.rs`. Motif : règle R4 des services.
- **C-3a-13 — Le téléchargement du XML d'un dépôt est tracé** : `report.exported`, `details_json` `{ "report_type":
  "vat-return", "format": "xml", "vat_return_id", "year", "period", "kind", "revision", "status", "submission_type" }`,
  écrit après un rendu réussi, par la fonction de trace du XML de 83-5b (C-5b-16), élargie d'un paramètre de détails ou
  doublée d'une sœur dans `services/rapports.rs` (au choix de T0, écrit au Change Log). Ligne neuve à
  `TABLE_DES_TRACES`. Les lectures `GET /`, `GET /{id}`, `GET /{id}/lines` ne tracent pas (comme
  `GET /vat-periods/{year}`). Alternative : ne pas tracer ; écartée (tout export de Kesh se trace).
- **C-3a-14 — `year` obligatoire à `GET /`** (`400 VALIDATION_ERROR` sinon) : la réponse porte, pour chaque période
  de l'année, son statut de dépôt, ce qui n'a de sens que par année. Réversible (un appel sans année listerait tout).
- **C-3a-15 — Introuvable = `404 VAT_RETURN_NOT_FOUND`** *(récrit à la validation P1, C-0-10)*, y compris pour le
  décompte d'une autre société (aucune fuite d'existence), `details: { vatReturnId }`. Kesh donne un code dédié aux
  ressources qui en ont un (`FISCAL_YEAR_NOT_FOUND`, `crates/kesh-api/src/errors.rs:6017` ; `VAT_PERIOD_NOT_FOUND`,
  `:4934` ; `RECONCILIATION_RULE_NOT_FOUND`, `:5959`), et 84-6a l'attend (son AC-4). Variante `AppError::
  VatReturnNotFound { vat_return_id }`, rendue par le service et les handlers sur `None`/`DbError::NotFound` des
  lectures et des fonctions de 84-1. *(La rédaction d'origine rendait `404 NOT_FOUND` générique.)*
- **C-3a-16 — La suppression d'un brouillon est physique** (ligne et ses lignes d'instantané) : un brouillon n'est
  pas un dépôt et n'a rien à conserver ; l'audit `vat_return.draft_deleted` garde l'essentiel (année, période, `kind`,
  `revision`, montant calculé `computed_amount_due`, chiffres 500/510). Verrou optimiste par corps `{ version }`.
- **C-3a-17 — Le XML d'un dépôt relu après une mise à jour du binaire** est régénéré depuis l'instantané (en-tête
  figé, `productVersion` compris) ; si l'écrivain de la crate a changé, les octets peuvent différer : le compte rendu
  du téléchargement porte `matchesFiledSha256` (vrai, faux, ou `null` pour un brouillon), et le manuel le dit. La pièce
  `xml_sent` (84-6a) reste la preuve. Question Q-3a-2.
- **C-3a-18** *(validation P1)* — **Le montant calculé se rend à part, `amount_due` restant celui que l'utilisateur
  confirme** (C-0-9 ; *harmonisation : `NULL` dans tout l'epic, la confirmation revient à la story « Comptabiliser
  et payer », hors epic, C-0-11*) : fonction pure publique `montant_calcule(&InstantaneDecompte) -> Decimal` (`services/depots_tva.rs`)
  = `totals.payableRounded` de l'instantané (signé : 500 positif, 510 négatif ; à l'arrondi de l'instantané), rendue
  par `GET /{id}` et `GET /` sous `computedAmountDue`, et écrite à l'audit sous `computed_amount_due`. *(Validation P2 :
  la confirmation du montant et la référence RF sortent de l'epic, C-0-11 ; 84-6a n'a plus d'AC qui compare un montant
  confirmé. Le montant calculé reste servi tel quel à l'écran et à la story « Comptabiliser et payer ».)* Le `payableTax` du XML (calculé par la
  crate, C-5b-3) reste au compte rendu du téléchargement et à l'audit du dépôt (`xml_payable_tax`). Alternative : un
  champ calculé depuis le XML à chaque lecture ; écartée (génération à chaque `GET`). Réversible.
- **C-3a-19** *(validation P1)* — **Une seule fonction construit un brouillon depuis le formulaire**, paramétrable par
  `kind` et `supersedes_id` (la `revision` est rendue par `controler_creation` de 84-1) :
  `creer_brouillon_in_tx(tx, acces, horloge, year, period, kind, supersedes_id, arrondi) -> Result<VatReturnRecord,
  AppError>` dans `services/depots_tva.rs` (rang 1 de C-3a-11, puis 2 et 4 par `create_draft_in_tx` — la sentinelle qu'il reprend est
  **idempotente** pour un appelant qui la tient déjà, comme 84-4a —, formulaire sur la transaction, période finie, **contrôle de 84-1 `controler_creation`
  selon le `kind`**, en-tête figé, XML d'essai, conversion 84-1, `create_draft_in_tx`) ; `POST /` l'appelle avec
  `initial`, 84-4a (`POST /{id}/corrections`) avec `correction` (sa D-3). Elle n'écrit ni n'audite elle-même hors de la
  transaction passée (l'audit et le commit restent au handler, règle R4). Alternative : la création au handler ;
  écartée (84-4a la recopierait). *(Validation P2 : la rédaction de l'AC-2 (étape 5) codait le contrôle de l'`initial`
  — « une version déposée → `VAT_RETURN_ALREADY_FILED` » — et aurait refusé tout rectificatif, dont la période porte
  une version `reopened` ; le contrôle est celui de 84-1, qui connaît les cinq cas par genre.)*
  *(Harmonisation de l'epic, arbitrage A3 :)* `creer_brouillon_in_tx` repose sur une fonction commune, livrée par
  cette story dans le même module : **`enregistrer_brouillon_in_tx(tx, acces, horloge, kind, supersedes_id,
  instantane, lignes) -> Result<VatReturnRecord, AppError>`**, qui porte la fin de la construction — XML d'essai tiré
  de l'instantané (refus `409 VAT_XML_FORM_NOT_FILEABLE` / `422 VAT_XML_REJECTED`), `create_draft_in_tx` de 84-1
  (`created_at` de l'horloge) ; l'instantané qu'elle reçoit porte **déjà** son en-tête figé sous `header`, calculé
  une seule fois, avant la conversion, par **`entete_fige_de_la_societe(tx, acces, horloge, jour, texte_280) ->
  Result<EnteteFige, AppError>`** (même module, AC-4 ; signature précisée par C-3a-22). Elle ne lit ni ne calcule le
  formulaire. `creer_brouillon_in_tx` prend le rang 1, calcule le formulaire, l'en-tête puis l'instantané d'une
  période (`instantane_du_formulaire(&form, &codes, entete)`), fait son contrôle `controler_creation`, puis l'appelle ;
  84-5 appelle `entete_fige_de_la_societe` puis
  `enregistrer_brouillon_in_tx` pour la concordance (`kind = annual`, période `0`), avec l'instantané et les lignes
  qu'elle calcule elle-même (aucune extraction par 84-5 dans le code de cette story). Test d'intégration (`crates/kesh-api/tests/`, base `#[sqlx::test]`, la fonction
  appelée dans une transaction, `GET /{id}/xml` ensuite par la route) : un instantané construit à la main (sans
  formulaire de période), dont l'en-tête vient de `entete_fige_de_la_societe` sous horloge arrêtée, passé à
  `enregistrer_brouillon_in_tx` donne un brouillon dont l'en-tête est **celui reçu, inchangé**, et dont `GET /{id}/xml`
  rend le XML de cet instantané ; un instantané au XML refusé ne crée aucune ligne. Le XML d'essai porte une
  référence métier sans identifiant (l'identifiant n'existe qu'après l'insertion, C-3a-10) : le refus ne dépend jamais
  de la référence.
- **C-3a-22** *(validation P3)* — **L'en-tête figé se calcule à partir d'un jour et d'un texte, non de la seule
  horloge.** La signature de la table des interfaces, `entete_fige_de_la_societe(tx, acces, horloge)`, ne peut pas
  produire l'en-tête de C-3a-20 : l'UID est celui de l'inscription suisse qui couvre un **jour** donné
  (`numero_tva_a_la_date`, AC-4) et le texte du 280 vient du formulaire et de son entrée (C-5b-11), que la fonction ne
  reçoit pas. Signature retenue, dans `services/depots_tva.rs` : **`entete_fige_de_la_societe(tx, acces, horloge,
  jour: NaiveDate, texte_280: Option<String>) -> Result<EnteteFige, AppError>`** — `uid` = numéro de l'inscription
  suisse qui couvre `jour` (`None` : `AppError::Internal`, AC-4), `organisationName` = nom de la société lu sur la
  transaction, `generationTime` = `horloge.maintenant()` à la seconde, `productVersion` = `env!("CARGO_PKG_VERSION")`,
  `text280` = `texte_280` tel que reçu. L'appelant donne le jour et le texte : `creer_brouillon_in_tx`, pour une
  période, le dernier jour assujetti (`period.till`, à défaut `calendar_till`, comme C-3a-3) et le texte du 280 tiré
  du formulaire et de son entrée par la fonction de 83-5b (D-3 (c)) ; 84-5, pour la concordance, le dernier jour de sa
  période et le texte qu'elle décide (`None` admis). Au dépôt, l'`EnteteActuel` de l'AC-10 **ne passe pas par cette fonction pour
  l'UID** : elle rend `AppError::Internal` sur un UID absent, et au dépôt ce cas est un écart accusable, non un invariant
  rompu. Le dépôt lit l'UID par `numero_tva_a_la_date` (`Option`, sur la connexion de la transaction, au `jour` = fin
  assujettie du formulaire recalculé), et le nom de la société sur la transaction ; un UID `None` y est un écart
  `header.uid: true`, jamais `AppError::Internal` (réservé à la création, AC-4). Sans recalcul réussi (réglage changé ou
  disparu, recalcul qui refuse), le `jour` est inconnu : `header.uid` n'est pas comparé (`false`) — l'appelant passe alors
  dans `EnteteActuel` l'UID de l'instantané lui-même, comparaison neutre, sans second état dans le type —, le nom se compare
  toujours. *(Validation P5 : la rédaction P4 faisait lire l'UID du dépôt par cette fonction, qui rend `Internal` sur
  `None` — contradiction avec la règle de la création.)*
  Alternatives : lui faire recevoir le formulaire et son entrée (84-5 n'en a pas, la concordance n'a pas de période) ;
  trois fonctions séparées (uid, nom, texte) ; écartées (plus de code, même effet). Réversible. **84-5 et la table
  des interfaces partagées citent encore la forme à trois arguments : à aligner** (rapports de validation P3 et P4).
- **C-3a-20** *(validation P1)* — **L'en-tête figé vit dans l'instantané persisté** (`figures`, format de 84-1),
  sous une clé `header` : **`EnteteFige { uid, organisationName, generationTime, productVersion, text280 }`**, la
  structure de 84-1 (AC-5 item 4, C-1-21 ; noms et type **repris tels que 84-1 les définit**, non réécrits ici :
  `generationTime` est en **secondes Unix UTC** — la précision de `Timestamp::from_unix_seconds` de 83-5b —, `text280`
  facultatif). *(Validation P2 : la rédaction P1 annonçait l'en-tête absent de 84-1, des noms propres
  (`variousDeductionText`) et une milliseconde ; 84-1 le porte désormais, et `instantane_du_formulaire` en prend
  l'en-tête en troisième argument.)* `generationTime` = l'instant de l'horloge de l'application à la création,
  tronqué à la seconde. `created_at` (défaut de la base) n'est jamais lu pour le XML : sous une horloge arrêtée, il
  diffère de l'horloge de l'application. Si 84-1 est livrée sans l'en-tête, T0 l'arrête et le signale (rien à
  réécrire ici, **nextest complète**).
- **C-3a-21** *(validation P2)* — **Choix de précision, sans effet sur les règles de l'epic.** (a) Les libellés
  d'auteur `filedByLabel` et `reopenedByLabel` (attendus par 84-3b) sont le `username` lu par
  `users::find_by_id_in_company(pool, id, company_id)` (`kesh-db/src/repositories/users.rs:271`, existant, scopé à la
  société), `null` pour un utilisateur disparu ; **pas de jointure neuve** : une lecture par identifiant distinct du
  détail (au plus trois : `createdBy`, `filedBy`, `reopenedBy`), aucune dans la liste (forme courte). (b) `period` du
  corps hors `1..=12` → `400 VALIDATION_ERROR` qui nomme `period` (la période `0` de la concordance est ouverte par
  84-5, avec `kind = annual`). (c) Une `ErreurInstantane` de 84-1 (montant à plus de quatre décimales, hors
  `DECIMAL(19,4)`, taux ou code hors colonne) à la création comme au recalcul du dépôt est un **invariant rompu** :
  `AppError::Internal` journalisé, jamais un `4xx` ni un écart « périmé » ; Alternatives : refuser en `422` ; écartée
  (aucune entrée utilisateur ne peut la produire, les colonnes sources ont les mêmes bornes). Réversible.

## Critères d'acceptation

### Les routes et leurs rangs

**AC-1 — Sept routes, montées et rangées.** Dans `lib.rs` :
- `authenticated_routes` (tous rôles, clés `read` admises) : `GET /api/v1/vat-returns` (`?year=`),
  `GET /api/v1/vat-returns/{id}`, `GET /api/v1/vat-returns/{id}/lines`, `GET /api/v1/vat-returns/{id}/xml` ;
- `comptable_routes` (Comptable et Administrateur ; clés `read-write` du même rang ; une clé `read` arrêtée par
  `is_safe_method`) : `POST /api/v1/vat-returns`, `POST /api/v1/vat-returns/{id}/file`,
  `DELETE /api/v1/vat-returns/{id}`.
Chaque service exige sa constante (règle R3) : `EXIGENCE_LIRE_DEPOT` (`Role::Consultation`, `portee_mcp: None`) ;
`EXIGENCE_DEPOSER` (`Role::Comptable`, `portee_mcp: None`), contrôlée aussi par les handlers d'écriture avant toute
lecture. Société : `current_user.company_id`, jamais un paramètre ; un décompte d'une autre société → `404
VAT_RETURN_NOT_FOUND` (C-3a-15). Aucun outil MCP. Un même chemin porte des méthodes de deux groupes (`GET` et `POST` de
`/api/v1/vat-returns`, `GET` et `DELETE` de `/{id}`) : comme `lib.rs:410-419`, méthodes disjointes fusionnées au
merge des deux `Router`, sans second chemin (test : la route répond sur chaque méthode, et `405` sur les autres). Tests e2e (`crates/kesh-api/tests/vat_returns_e2e.rs`, neuf) :
Consultation lit (200) et reçoit `403` sur les trois écritures ; Comptable et Administrateur écrivent ; clé `read` :
`GET` 200, `POST` et `DELETE` `403 API_KEY_READ_ONLY` (`middleware/auth.rs:145`) ; clé `read-write` d'un Comptable :
`POST` 201 ; société B ne voit ni ne dépose ni ne supprime un décompte de la société A (`404 VAT_RETURN_NOT_FOUND`,
même corps qu'un identifiant inconnu), et `GET /?year=` de B ne le liste pas.

### Créer le brouillon

**AC-2 — `POST /api/v1/vat-returns`.** Corps `{ year: i32, period: u32, kind?: "initial", roundPayableTo5ct?: bool }`
(extraction par un extracteur de validation du dépôt, `impl_validation_extractor!`, pour un `400 VALIDATION_ERROR`
au format de l'API). **Ordre des contrôles**, chacun testé :
1. forme du corps (`400`) ; `kind` ≠ `initial` → `400` qui nomme `kind` (C-3a-5) ; `period` hors `1..=12` → `400`
   qui nomme `period` (C-3a-21 b) — **84-5 élargit `kind` à `annual`** (période `0`) ; **84-4a garde `correction`
   refusé en `400`**, le rectificatif se créant par `POST /{id}/corrections` ;
2. transaction ; `creer_brouillon_in_tx` (C-3a-19, que 84-4a réemploie) prend le rang 1 de C-3a-11 (sentinelle de
   société, `acquire_company_sentinel_lock`) ; les rangs 2 (`vat_years (company_id, year)`) et 4 (versions de la
   période) sont pris par `create_draft_in_tx` de 84-1, qui reprend la sentinelle, idempotente ; les étapes 3 à 7 sont les siennes (les
   étapes 6 et 7 par `enregistrer_brouillon_in_tx`, C-3a-19) ;
3. **exactement** les refus du formulaire, par `formulaire_tva_et_entree_sur(&mut *tx, …)` — `409
   VAT_FORM_UNAVAILABLE` (`year_not_set`, `not_registered`, `method_not_served` pour une année en TDFN ou en taux
   forfaitaire, avec `details.method`, `consideration_not_served`), `404 VAT_PERIOD_NOT_FOUND` ; aucun contrôle
   recopié ;
4. période non finie (`form.period.provisional`) → `409 VAT_RETURN_PERIOD_NOT_ENDED` (`details: { year, period,
   till }`) (C-3a-3) ;
5. **`controler_creation` de 84-1, selon le `kind`** (jamais un contrôle recopié ici : C-3a-19) : pour `initial`, une
   version déposée de la période → `409 VAT_RETURN_ALREADY_FILED` ; un brouillon → `409 VAT_RETURN_DRAFT_EXISTS`
   (C-3a-4, C-3a-5) ; les refus des autres genres (`correction` : `NonCorrigeable`, `PeriodeDifferente`) sont ceux de
   84-1, rendus par son bras du mappeur (AC-14) ; la lecture des versions de la période est ordinaire (la vue de la
   transaction s'ouvre à la lecture du formulaire (étape 3), après la sentinelle seule : `vat_years` et les versions de la période ne se verrouillent qu'à
   l'insertion, et ce sont les lectures verrouillantes de `create_draft_in_tx` qui font foi) et `create_draft_in_tx`
   refait le contrôle sous ses verrous ;
6. avertissement bloquant → `409 VAT_XML_FORM_NOT_FILEABLE`, refus de conversion ou de crate → `422
   VAT_XML_REJECTED`, **mêmes corps** que 83-5b (même fonction, D-3) ;
7. insertion par `create_draft_in_tx` de 84-1 (brouillon `status = draft`, `kind = initial`, `revision = 1`,
   réglages de l'instantané, `figures` avec l'en-tête figé (C-3a-20), lignes, `rounding_5ct` ; **`amount_due` `NULL`**,
   C-0-9), audit `vat_return.created`, commit ; `201`, corps = le décompte (AC-5), en-tête `Location`. Les refus de
   84-1 sont `DbError::VatReturnRefused(RefusDecompte)` (84-1 AC-7, C-1-17 ; **non** `IllegalStateTransition(code)`,
   que le mappeur rendrait en `409 ILLEGAL_STATE_TRANSITION` générique) : `DejaDepose { existing_id, status,
   revision }` → `VatReturnAlreadyFiled`, `BrouillonExistant { existing_id }` → `VatReturnDraftExists` (variantes de
   l'AC-14, avec leurs messages et leurs `details`), les autres refus par le bras générique de 84-1 ; une
   `UniqueConstraintViolation` (course sur
   `uq_vat_returns_slot`, impossible sous les verrous) → `409 VAT_RETURN_DRAFT_EXISTS`, jamais un 500.
Aucun refus n'écrit de trace ni de ligne. Tests e2e : chaque refus, dans l'ordre (un corps fautif sur une année non
réglée rend `400`, non `409`) ; une année en TDFN → `409 VAT_FORM_UNAVAILABLE` `method_not_served` (même corps que
`GET …/form`, comparé) ; une période en cours (horloge arrêtée sur son dernier jour, `common::horloge::avec_horloge`)
→ `409 VAT_RETURN_PERIOD_NOT_ENDED`, le lendemain → `201` ; deux créations de la même période → `201` puis `409
VAT_RETURN_DRAFT_EXISTS` avec `existingId`.

**AC-3 — L'instantané est le formulaire de `…/form`, ligne pour ligne.** Après création, pour la même période et la
même horloge : `GET /{id}` porte les chiffres, lignes par taux, acquisitions et totaux **égaux** à ceux de
`GET /api/v1/vat-periods/{year}/{period}/form` ; `GET /{id}/lines` porte les lignes d'instantané **telles que 84-1
les définit** (son AC-3 et C-1-1 : une ligne par couple (ligne d'écriture comptée, chiffre, taux), `amount` = Σ des
parts impôt, `base_amount` = Σ des parts base, et **une** ligne `form_box = null`, montants nuls, pour une ligne comptée
sans contribution), rendues en camelCase (`journalEntryId`, `journalEntryLineId`, `entryNumber`, `entryDate`,
`accountId`, `accountNumber`, `vatCodeId`, `vatCode`, `rateCategory`, `vatRole`, `lineAmount`, `formBox`, `rate`,
`amount`, `baseAmount`), égales aux valeurs du formulaire *(précisé à la validation P1 : la rédaction d'origine
disait « une par contribution »)*. Test e2e : ventes à deux taux, achat, acquisition, diminution (235), une ligne `DE` ignorée (absente de
l'instantané). **Mutation prescrite** : faire lire au service le formulaire par `formulaire_tva_et_entree` (autre
connexion, hors transaction) au lieu de `…_sur(&mut *tx, …)` — le test de cohérence de l'AC-8 (écriture concurrente)
doit rougir.

**AC-4 — L'en-tête figé (C-3a-1).** L'instantané garde UID (inscription suisse qui couvre le dernier jour assujetti,
`numero_tva_a_la_date`, lue sur la connexion de la transaction par `vat_settings::load_for_company_on`), nom de la
société, instant de génération (instant de l'horloge de l'application à la création, `horloge.maintenant()`, figé
sous `header.generationTime`, **à la seconde** (`EnteteFige` de 84-1, C-3a-20) — **jamais** `created_at`, posé par la
base ; jamais `Utc::now()` — garde `date_du_jour_garde.rs`), `productVersion` (`env!("CARGO_PKG_VERSION")`) et texte
du 280 (`text280`, C-5b-11, fonction de 83-5b) : les cinq champs de `EnteteFige`, rendus par
`entete_fige_de_la_societe(tx, acces, horloge, jour, texte_280)` (C-3a-22 : `jour` = dernier jour assujetti, qui choisit
l'inscription de l'UID ; le texte du 280 est donné par l'appelant) et passés à `instantane_du_formulaire`.
Un `None` d'UID est un invariant rompu (`AppError::Internal`, comme C-5b-7). Test e2e : changer le nom de la société
après la création ne change pas un octet du XML du brouillon ; sous une horloge arrêtée
(`common::horloge::avec_horloge`), `generationTime` du XML = l'instant de cette horloge à la création, tronqué à la
seconde.

### Lire

**AC-5 — `GET /{id}` : le décompte.** JSON camelCase : `id, year, period, periodStart, periodEnd, kind, revision,
status, method, periodicity, consideration, roundPayableTo5ct` (celui du brouillon, `rounding_5ct`), `figures`
(`[{ box, amount }]` dans l'ordre de `CHIFFRES_DU_FORMULAIRE`), `suppliesPerRate`, `acquisitions`, `totals`,
`computedAmountDue` (C-3a-18), `amountDue, xmlSha256, rfReference, filedAt, filedBy, filedByLabel, supersedesId,
settlementEntryId, reopenedAt, reopenedBy, reopenedByLabel, reopenReason, version, createdAt, createdBy, updatedAt` ;
montants en chaînes (convention de Kesh). **`filedByLabel` et `reopenedByLabel`** : le nom d'utilisateur de
`filedBy` / `reopenedBy` (C-3a-21 a ; `null` si l'utilisateur a disparu ou si le champ est nul), attendus par 84-3b.
Les champs d'autres stories (`amountDue`, `rfReference` — qui ne s'écrivent plus dans l'epic, C-0-11 —, `reopen*`,
`settlementEntryId`) sont rendus tels que la base les porte (nuls ici : `amountDue` reste `null` après le dépôt,
C-0-9). Lecture sans trace.
Test : chaque champ ; `amountDue` `null` et `computedAmountDue` = 500 (ou −510) de l'instantané, avant et après le
dépôt ; `404 VAT_RETURN_NOT_FOUND` pour un identifiant inconnu et pour une autre société.

**AC-6 — `GET /{id}/lines` : les lignes de l'instantané**, dans l'ordre de `list_lines` de 84-1 (`entry_date`,
`entry_number`, `journal_entry_line_id`, `form_box` — `null` en dernier —, `rate` décroissant ; aucun second tri
écrit ici) ; toutes rendues (pas de pagination : même volume que les `lines` du formulaire). Lecture sans trace ;
`404 VAT_RETURN_NOT_FOUND` comme l'AC-5.

**AC-7 — `GET /?year=` : les décomptes de l'année et le statut de chaque période.** `year` obligatoire (`400`
sinon, C-3a-14), jugé par `annee_du_chemin`. Réponse `{ year, periodicity, periods: [...], returns: [...] }` :
- `periodicity` *(validation P2, attendu par 84-3b)* : la périodicité du réglage de l'année (`monthly`, `quarterly`,
  `half_yearly`, `yearly` : `VatPeriodicity::as_str`, `vat_settings.rs:66`, valeurs de `PeriodesDeLAnnee.periodicity`,
  `formulaire_tva.rs:201`), `null` pour une année
  non réglée ;
- `returns` : tous les décomptes de la société dont `year` est l'année (brouillons, déposés, rouverts, remplacés),
  forme courte (`id, period, kind, revision, status, computedAmountDue, amountDue, filedAt, createdAt, version`),
  triés par période puis révision (ordre de `list_by_year` de 84-1) ; la concordance annuelle de 84-5 (période `0`,
  `kind = annual`) y figure comme les autres et n'entre dans aucune entrée de `periods` ;
- `periods` : pour une année réglée, les périodes de `periodes_de_l_annee_tva` (83-1b, réemployée telle quelle : bornes,
  `provisional`, `available`, `unavailableReason`), chacune avec `filing: { status, currentReturnId, revision,
  filedAt, draftId }` où `status` ∈ `none | draft | filed | reopened` : `filed`/`reopened` d'après la version la plus
  haute non `superseded` ; `draft` si seul un brouillon existe ; `draftId` quand un brouillon existe (un rectificatif
  en préparation d'une période rouverte, 84-4a, donne `reopened` et `draftId`) ; `none` sinon. Année non réglée :
  `periods: []` et `returns` tels quels (pas de `409` : la liste d'un dépôt passé reste lisible si le réglage
  disparaissait). La règle de statut est **une fonction pure** (`statut_de_la_periode(&[VatReturnResume]) ->
  StatutDepot`), testée sans base sur chaque combinaison, dont `superseded` + `filed` (→ `filed`, révision 2).
Lecture sans trace. Test e2e : année trimestrielle avec T1 déposé, T2 en brouillon, T3 et T4 sans rien ; année
mensuelle (douze périodes) ; année en TDFN : `periods` aux `unavailableReason = method_not_served`.

### Le XML de l'instantané

**AC-8 — `GET /{id}/xml`.** Rend le XML **de l'instantané**, jamais du grand livre courant : le service reconstruit
le `FormulaireTva` de l'instantané (fonction pure de 84-1 `formulaire_de_l_instantane(&InstantaneDecompte) ->
FormulaireTva`, D-1) et l'`Entete` depuis l'en-tête figé (`header`, C-3a-20), puis appelle
la production pure de 83-5b (D-3) avec `typeOfSubmission` par `kind` (C-3a-10), `businessReferenceId` de C-3a-10,
l'arrondi `rounding_5ct`. Réponse comme 83-5b : `200`, `application/xml; charset=utf-8`, `Content-Disposition` au nom
de la fonction de 83-5b (bornes du fichier, suffixe `-rectificatif` pour `kind = correction`), en-tête
`Kesh-Vat-Xml-Report` (même codage, mêmes bornes 3 072 / 4 096 octets) augmenté de `vatReturnId`, `status`,
`matchesFiledSha256` (C-3a-17) ; la remarque `PORTAL_500_510_FALSE_DIFFERENCE` toujours présente. Trace
`report.exported` de C-3a-13 après le rendu. **Tests e2e** :
(a) après création, modifier puis supprimer une écriture comptée (avant tout dépôt, aucun gel) : le XML du brouillon
ne change pas d'un octet (comparaison à celui téléchargé avant) — le test qui rougit si l'XML était tiré du grand livre ;
(b) deux téléchargements à des instants différents (horloge avancée) rendent les mêmes octets ;
(c) après le dépôt, `sha256(corps) == xmlSha256` du décompte et `matchesFiledSha256: true` ;
(d) `typeOfSubmission` = 1 pour un `initial` ; un `correction` posé par SQL direct (84-4a non encore livrée) rend 2
et le suffixe `-rectificatif` ;
(e) trace `report.exported` aux détails de C-3a-13, `actor_type = 'api_key'` pour une clé, aucune trace sur `404`.
**Mutation prescrite** : remplacer, dans le service, la reconstruction depuis l'instantané par un appel à
`formulaire_tva_et_entree` → (a) rougit.

### Déposer

**AC-9 — `POST /{id}/file` : « J'ai déposé ce décompte ».** Corps `{ version: i32, acknowledgeStale?: bool }`.
Ordre, chacun testé :
1. forme (`400`) ;
2. transaction (dans `retry_app_on_deadlock`, opération `vat_returns::file`) ; **première instruction** :
   `lock_for_filing_in_tx(tx, company_id, id, version)` de 84-1, qui prend elle-même les rangs 1 à 5 de C-3a-11
   **dans cet ordre (C-0-13)** : rang 1 sentinelle de société ; rang 2 `vat_years (company_id, year)` `FOR UPDATE` ;
   rang 3 **les exercices qui chevauchent la période** (`FOR UPDATE`, par `start_date`) ; rang 4 les versions
   `vat_returns` de la période ; rang 5 les écritures comptées. Le handler ne prend aucun verrou lui-même avant elle ni
   ne lit rien dans la transaction (une lecture ordinaire y ouvrirait la vue trop tôt). L'identifiant inconnu peut se
   juger avant la transaction, par `find_by_id` sur le pool — absent → `404` sans transaction.
   `lock_for_filing_in_tx` relit la ligne sous verrou : disparue ou absente → `404 VAT_RETURN_NOT_FOUND` ;
   `status ≠ draft` → `409 VAT_RETURN_ALREADY_FILED` (`details: { existingId, status, revision }`, `existingId` = l'id
   visé, comme C-3a-5 et l'AC-14) ; `version` ≠ → `409 OPTIMISTIC_LOCK_CONFLICT`.
   ⛔ **Aucune lecture ordinaire (non verrouillante) avant la fin de ces verrous** : en `REPEATABLE READ`, la première
   lecture ordinaire fixe la vue de la transaction ; ouverte plus tôt, elle cacherait au recalcul une écriture codée
   commise par un écrivain qui tenait l'exercice pendant que le dépôt l'attendait — le décompte serait déposé sans elle
   et **sans** `VAT_RETURN_STALE`, puis la ligne gelée par `VAT_PERIOD_FILED` (écart muet). La fiche 84-1 est alignée
   (toutes les lectures de `lock_for_filing_in_tx` verrouillantes, rang 3 avant le rang 4) ; T0 le recontrôle au code
   livré (Dépendances, « Repris de 84-1 ») ;
3. une autre version déposée de la période (statut `filed` ou `reopened` hors chaîne `supersedes_id` de ce
   brouillon) → `409 VAT_RETURN_ALREADY_FILED` (défense : C-3a-4/C-3a-5 l'empêchent à la création) ;
4. période non finie (fin assujettie de l'instantané, repli sur la fin calendaire, contre le jour de Zurich) → `409
   VAT_RETURN_PERIOD_NOT_ENDED` (défense) ;
5. recalcul et comparaison (AC-10), **par un `match` exhaustif sur le `kind`** : `initial` et `correction` par le
   formulaire de la période ; `annual` → bras réservé à 84-5 (`409 VAT_XML_SUBMISSION_TYPE_NOT_SERVED` d'ici là,
   inatteignable : aucun `annual` n'existe avant 84-5, C-3a-10) ; périmé sans accusé → `409 VAT_RETURN_STALE` ;
6. génération du XML de l'instantané (même fonction que l'AC-8), `xml_sha256` = SHA-256 hexadécimal minuscule de
   ses octets (`exports::metadata::sha256_hex`, Contexte) ;
7. `mark_filed_in_tx` de 84-1 : `status = filed`, `filed_at` = instant de l'horloge passé par l'appelant (C-3a-7,
   84-1 C-1-14), `filed_by`, `xml_sha256`, `version` + 1 ; `amount_due` non touché (`NULL`, C-0-9) ; pour un
   `correction`, la version précédente passe `superseded` (transition livrée par 84-1, appelée ici sans autre logique ;
   règle propre à 84-4a ; le refus `NonCorrigeable` de cet appel est démêlé ici en `409 VAT_RETURN_NOT_CORRECTABLE`,
   AC-14) ; audit `vat_return.filed` ; commit.
Réponse `200` : `{ vatReturn: <AC-5>, staleAcknowledged: bool, booksLock: { current, proposedThrough, canAdvance },
notices }` (`booksLock` : AC-11) ; `notices` (forme `[{ code, params }]`) est rendue par 84-4a (dépôt d'un rectificatif) et 84-5
(dépôt d'une concordance) — **vide pour un initial**. Tests e2e : dépôt nominal (`notices: []`) ; double dépôt (`409 VAT_RETURN_ALREADY_FILED`) ; version périmée (`409
OPTIMISTIC_LOCK_CONFLICT`) ; clé `read-write` → `actor_type = 'api_key'` à l'audit ; **vue de lecture tardive** : une
seconde connexion crée une écriture codée datée de la période et tient sa transaction ouverte (exercice verrouillé) ;
le dépôt, lancé alors, attend (`attendre_une_requete_en_cours`) ; la seconde connexion commit ; le dépôt rend `409
VAT_RETURN_STALE` (`linesAdded: 1`, `acknowledgeable: true`), non `200`. **Mutation prescrite** : placer une lecture
ordinaire du décompte avant `lock_for_filing_in_tx` (donc avant le verrou des exercices, rang 3) → ce test rougit.

**AC-10 — Brouillon périmé (C-3a-6).** *(⚠️ Amendé par C-0-20 : sur `acknowledgeable` et le réglage changé — test (iii) et mutation prescrite compris —, la règle vivante est le bloc « Amendé par C-0-20 » en fin d'AC, qui remplace le texte ci-dessous.)* La comparaison est une **fonction pure**
`ecarts(&instantane, &lignes_figees, &recalcule, &lignes_recalculees, &EnteteActuel) -> Ecarts`
(`services/depots_tva.rs`), où `recalcule` et `lignes_recalculees` sont le formulaire recalculé **converti par
`instantane_du_formulaire` de 84-1** (jamais une seconde conversion ; en-tête passé : celui de l'instantané, l'en-tête
se comparant à part ; `EnteteActuel` = `uid` (par `numero_tva_a_la_date`) et `organisationName`, lus comme dit C-3a-22) et
`lignes_figees` les `VatReturnLineRecord::ligne()` du brouillon (84-1 AC-6). Le delta par
chiffre n'est **pas réécrit ici** : `figures` se tire de `delta_entre_instantanes(&instantane, &recalcule)`
(`kesh-core`, 84-4a AC-11, la seule fonction de delta de l'epic ; reprises croisées), ses éléments de delta nul
écartés, `previous` → `snapshot`, `current` → `ledger`. Elle rend :
`figures: [{ box, snapshot, ledger }]` (chiffres qui diffèrent, `CHIFFRES_DU_FORMULAIRE` entiers comparés, 500/510
compris par `totals`), `rates` (lignes par taux qui diffèrent), `linesAdded`, `linesRemoved`, `linesChanged` (comptes,
et au plus vingt identifiants de ligne chacun), `header: { uid, organisationName }` (booléens) ; `settingsChanged`
(méthode, périodicité ou mode de l'instantané ≠ réglage actuel). Refus `409 VAT_RETURN_STALE`, `details: { ...Ecarts,
acknowledgeable }`. **Ordre** *(validation P1)* : le réglage de l'année est lu sous le verrou de `vat_years` et comparé
à l'instantané **avant** tout recalcul ; s'il diffère **ou a disparu** (année supprimée), `settingsChanged: true` et
aucun recalcul (une périodicité changée peut ne plus connaître le numéro de la période). Sinon le recalcul, appliqué à l'arrondi de l'instantané
(`avec_arrondi`, C-3a-9). Si le recalcul refuse (`409 VAT_FORM_UNAVAILABLE` ou `404 VAT_PERIOD_NOT_FOUND`),
`details.reason` reprend son code et son motif, `figures` vide ; ces refus ne remontent **jamais** tels quels du
dépôt. *(Harmonisation de l'epic, C-0-15, arbitrage A5 :)* **`acknowledgeable` est toujours `true`** *(amendé par C-0-20 : faux pour `settings_changed`, voir plus bas)* — le champ reste
au contrat ; `settingsChanged` et `reason` sont **informatifs** et ne rendent jamais le décompte inaccusable *(amendé par C-0-20 : sauf `settings_changed`, voir l'encadré « Amendé par C-0-20 » plus bas)*. Avec
`acknowledgeStale: true`, tout écart — recalcul qui refuse compris *(amendé par C-0-20 : mais non le réglage changé ou disparu)* — se dépose sur
l'instantané, `staleAcknowledged: true`, et l'audit porte `stale_acknowledged: true` et les écarts (`stale`). Les
seuls refus de certitude du dépôt restent la version optimiste périmée, le décompte qui n'est plus un brouillon et la
période déjà déposée (AC-9) *(amendé par C-0-20 : et le réglage de l'année changé ou disparu)*. Aucun écart : `acknowledgeStale` est sans effet (`staleAcknowledged: false`). *(Validation P2 : l'`ecart_des_chiffres` publique de la rédaction d'origine est retirée au profit de
`delta_entre_instantanes` de 84-4a ; 84-4a et 84-5 n'ont rien à reprendre d'ici.)*
Tests unitaires (sans base) : chaque nature d'écart seule ; une ligne au même montant mais au code changé
(`linesChanged`) ; une ligne au montant changé de 0,0001 ; aucun écart ; plus de vingt lignes (troncature, comptes
exacts). Tests e2e : (i) écriture comptée modifiée après la création → `409 VAT_RETURN_STALE`
(`acknowledgeable: true`, `linesChanged: 1`, chiffre 200 listé) ; avec accusé → `200`, `xmlSha256` = celui de
l'instantané (non du grand livre), audit à `stale_acknowledged: true` ; (ii) écriture codée neuve datée de la période
→ `linesAdded: 1` ; (iii) réglage de l'année passé en TDFN (périodicité semestrielle, la période 3 n'existant plus)
après la création → `409 VAT_RETURN_STALE` `acknowledgeable: true` (*amendé par C-0-20 : `acknowledgeable: false`, voir le bloc ci-dessous*), `settingsChanged: true` — jamais
`404 VAT_PERIOD_NOT_FOUND` —, puis, avec accusé, `200`, `staleAcknowledged: true`, `xmlSha256` = celui de
l'instantané, audit à `stale_acknowledged: true` et `stale.settings_changed: true` *(amendé par C-0-20 : ce « avec accusé, `200` » est remplacé par le test (iii) amendé plus bas — `409` non accusable, rien d'écrit)* ; de même l'année de réglage
supprimée après la création (aucune période déposée) → `409` *(amendé par C-0-20 : non accusable, `acknowledgeable: false`)*, `settingsChanged: true`, jamais `409
VAT_FORM_UNAVAILABLE` `year_not_set` tel quel, *(amendé par C-0-20 : `200` seulement après rétablissement du réglage, non « avec accusé »)* ; (iv) nom de la société changé seul →
`header.organisationName: true`, accusé requis (et, au test unitaire d'`ecarts`, un `EnteteActuel` à l'UID `None` donne `header.uid: true`, un UID identique à l'instantané `false`) ; (v) inscription retirée après la création (réglage inchangé) →
`409 VAT_RETURN_STALE` `acknowledgeable: true`, `reason` = `VAT_FORM_UNAVAILABLE`, puis `200` avec accusé ; (vi) brouillon créé avec `roundPayableTo5ct` contraire au réglage, rien changé au grand livre
→ dépôt `200` sans accusé, `staleAcknowledged: false`. **Mutation prescrite** : faire rendre `Ecarts` vide par la comparaison → (i) rougit ; ignorer
`settingsChanged` (le réglage changé n'est plus un écart) → (iii) rougit ; rendre `acknowledgeable: false` quand
`settingsChanged` ou `reason` → (iii) et (v) rougissent.
**Amendé par C-0-20** *(revue de code P1, décision de l'orchestrateur ; amende C-0-15 et l'arbitrage A5 pour le seul
réglage)* — la règle vivante est celle-ci, et elle remplace, dans ce qui précède, « `acknowledgeable` est toujours
`true` », « `settingsChanged` et `reason` sont informatifs » et « tout écart — réglage changé ou disparu … compris — se
dépose » : un réglage de l'année **changé ou disparu** depuis le brouillon (méthode, périodicité, mode, année supprimée)
est un **refus de certitude** : `409 VAT_RETURN_STALE`, `settingsChanged: true`, `reason: { code: "settings_changed" }`
(C-3a-27), **`acknowledgeable: false`**, message `error-vat-return-stale-settings-changed` ; l'accusé ne le lève pas
(rien n'est écrit). Tous les autres écarts — grand livre, en-tête, recalcul qui refuse (`reason` =
`VAT_FORM_UNAVAILABLE`, `VAT_PERIOD_NOT_FOUND`) — restent accusables (`acknowledgeable: true`). Les refus de certitude
du dépôt sont donc : version optimiste périmée, décompte qui n'est plus un brouillon, période déjà déposée, réglage
changé ou disparu. **Test (iii) amendé** : réglage changé (TDFN, semestriel) ou année supprimée → `409` non accusable,
avec et sans accusé, aucune trace ni dépôt ; le réglage rétabli, `200` sans accusé ; de même un **mode** changé seul et
un réglage changé **avec** un grand livre changé (revue P2, L-3). **Test (v) inchangé** (accusable). **Mutation
prescrite amendée** : rendre `acknowledgeable: true` quand `settingsChanged` (ou ignorer `settingsChanged`) → (iii)
rougit. **Appariement des lignes** (C-3a-24, C-3a-28) : d'abord par identifiant de ligne resté le même, puis, dans
chaque écriture, par rang parmi les lignes restantes ; il est **approximatif** quand un `PUT` réécrit une écriture en
retirant une de ses lignes (identifiants neufs) : la ligne retirée n'est pas identifiable, et l'écart se lit
« modifiée » et « retirée » sur les identifiants de rang (revue P2, L-4). Les comptes signalent toujours l'écart.

**AC-11 — Le verrou de période proposé, jamais posé.** `booksLock.current` = `books_locked_through` (lu dans la
transaction) ; `proposedThrough` = `period_end` du décompte si `current` est nul ou antérieur, **et** si
`period_end` < le jour de Zurich de l'horloge de l'application (condition de `lock_books`,
`BOOKS_LOCK_BOUND_NOT_PAST`, qui reçoit ce même jour) ; sinon `null` ; `canAdvance` =
`proposedThrough` non nul. Le dépôt **n'écrit pas** `books_locked_through` : l'avancer est le geste existant
`POST /api/v1/companies/current/books-lock` (même rang, déjà audité `books.locked`). Tests e2e : borne nulle →
proposée ; borne déjà au-delà de la fin → `null` ; après le dépôt, `books_locked_through` inchangé en base ; puis
l'appel à `books-lock` avec `proposedThrough` → `200`. **Mutation prescrite** : écrire la borne au dépôt → le test
« inchangé » rougit.

**AC-12 — Le dépôt gèle (avec 84-2).** Après le dépôt, un `PUT` d'une écriture comptée → `409 VAT_RETURN_FROZEN` et
la création d'une ligne codée datée de la période → `409 VAT_PERIOD_FILED` (codes de 84-2). Test e2e de bout en bout
dans `vat_returns_e2e.rs`, écrit dans cette story ; si 84-2 n'est pas encore fusionnée au moment du développement,
il est écrit et marqué `#[ignore = "84-2"]`, et l'orchestrateur le retire à l'intégration (écrit au Dev Agent Record).
**Verrou** (D-2, *récrit à la validation P1*) : test à deux connexions — la transaction de dépôt a passé
`lock_for_filing_in_tx` (exercices de la période tenus `FOR UPDATE`, pas encore commise) ; une seconde connexion à
`innodb_lock_wait_timeout = 1` tente la création d'une écriture codée datée de la période → elle attend sur
l'**exercice** puis échoue en 1205, elle ne passe pas (sonde : `kesh_db::test_fixtures::attendre_une_requete_en_cours`
et `sonde_verrou_nowait`, jamais `INNODB_TRX`, `docs/agents-orchestration.md` § 6.1). *(Validation P2 : la rédaction P1
affirmait que la garde de 84-2 ne lit que les décomptes `filed` et prescrivait une sonde négative « sans le verrou des
exercices, la seconde connexion passe » ; or la garde lit, en lecture verrouillante, les statuts `draft`, `filed` et
`reopened` (84-2 AC-5, C-0-8 annoté) et attendrait donc aussi la ligne du brouillon que le dépôt tient : la sonde ne
passerait pas. Ce test prouve la **sérialisation observable**, non lequel des deux verrous la tient ; l'ordre des
verrous (exercices avant `vat_returns`, C-0-13) se contrôle à T0, par la lecture de `lock_for_filing_in_tx` et son
doc-comment, et la vue tardive est gardée par le test et la mutation de l'AC-9.)*

### Supprimer

**AC-13 — `DELETE /{id}`.** Corps `{ version: i32 }`. Rangs 1, 2 et 4 de C-3a-11, pris par `delete_draft_in_tx` de
84-1 (par `lock_for_update_in_tx`, sentinelle comprise ; le rang 3, les exercices, et le rang 5 sont sautés). Brouillon seulement : `status ≠ draft` → `409 VAT_RETURN_IMMUTABLE` (`details: { status }`) ; `version`
≠ → `409 OPTIMISTIC_LOCK_CONFLICT` ; absent → `404 VAT_RETURN_NOT_FOUND`.
Suppression physique (C-3a-16) par `delete_draft_in_tx` de 84-1, audit `vat_return.draft_deleted`, `204`. Après suppression, une
nouvelle création de la période est admise. Tests e2e : chaque cas ; un dépôt déposé, rouvert ou remplacé (posés par
SQL direct pour les deux derniers) → `409 VAT_RETURN_IMMUTABLE`, la ligne et ses lignes d'instantané restent.
**Mutation prescrite** : retirer le contrôle de statut → le test du déposé rougit.

### Erreurs, audit, registres

**AC-14 — Erreurs.** Variantes neuves d'`AppError` (`errors.rs`), corps `coded_response` (patron
`VatFormUnavailable`, `errors.rs:4905`) : `VatReturnAlreadyFiled { existing_id, status, revision }` (409
`VAT_RETURN_ALREADY_FILED`), `VatReturnDraftExists { existing_id }` (409 `VAT_RETURN_DRAFT_EXISTS`),
`VatReturnPeriodNotEnded { year, period, till }` (409 `VAT_RETURN_PERIOD_NOT_ENDED`), `VatReturnStale(Ecarts)` (409
`VAT_RETURN_STALE`), `VatReturnImmutable { status }` (409 `VAT_RETURN_IMMUTABLE`), `VatReturnNotFound {
vat_return_id }` (404 `VAT_RETURN_NOT_FOUND`, C-3a-15 ; 84-6a la réemploie). Si 84-1 ou 84-2 déclare déjà l'une
de ces variantes (`VAT_RETURN_IMMUTABLE` est partagé avec 84-6a), elle est réemployée, non doublée (T0). Messages
traduits (AC-16). **Rapport avec le bras de 84-1** *(validation P2)* : 84-1 livre `DbError::VatReturnRefused(
RefusDecompte)` et son bras du mappeur (`409`, `code = refus.as_str()`, `details` camelCase, message
`error-illegal-state`) ; les routes de cette story **démêlent** `DejaDepose`, `BrouillonExistant` et `Immuable` vers
les variantes ci-dessus (messages et `details` propres, `existingId`, `status`, `revision`) avant que le mappeur ne les
voie, et laissent les autres refus (`VAT_RETURN_KIND_MISMATCH`, `VAT_RETURN_PERIOD_MISMATCH`, …) à son bras générique. **Une seule
exception, au dépôt** *(validation P4)* : le handler de `POST /{id}/file` — le nôtre, qui appelle `mark_filed_in_tx` — démêle
aussi `RefusDecompte::NonCorrigeable { status, kind, revision }` (version remplacée qui n'est plus `reopened`, défense
inatteignable sous les verrous) et le rend `409 VAT_RETURN_NOT_CORRECTABLE`, `details: { reason: "not_reopened", status,
kind, revision }` (`reason` calculé par le handler, corps identique à celui de 84-4a AC-8 (3)). Il n'y a pas d'autre
démêlage de `NonCorrigeable` dans cette story : `POST /` ne crée que des `initial` et ne peut pas le produire ; 84-4a
démêle de son côté `NonRouvrable`, à la réouverture seulement. Test : un refus par variante, le corps comparé champ par champ ; un refus non démêlé garde le corps du
bras de 84-1 ; `NonCorrigeable` au dépôt (test d'intégration du handler, version remplacée forcée hors `reopened` par une
construction directe) → corps `VAT_RETURN_NOT_CORRECTABLE` avec `reason: "not_reopened"`, non le corps générique.

**AC-15 — Audit.** Trois actions, entité `vat_return`, `entity_id` = id du décompte, acteur par `for_actor`
(clé comprise), écrites **dans la transaction** de l'écriture :
- `vat_return.created` : `{ year, period, kind, revision, period_start, period_end, method, periodicity,
  consideration, rounding_5ct, computed_amount_due, lines }` (nombre de lignes de l'instantané) ;
- `vat_return.filed` : `{ year, period, kind, revision, period_start, period_end, xml_sha256, computed_amount_due,
  xml_payable_tax, stale_acknowledged, stale }` (`stale` : les écarts de l'AC-10, **en snake_case comme tout `details` d'audit** — `figures`, `rates`, `lines_added`,
  `lines_removed`, `lines_changed`, `header`, `settings_changed`, `reason` — ou `null` ; *amendé par C-0-20 : un dépôt n'aboutit jamais avec `settings_changed` vrai, la clé est toujours `false` dans `vat_return.filed`*) ;
- `vat_return.draft_deleted` : `{ year, period, kind, revision, computed_amount_due }`.
(`computed_amount_due` : C-3a-18 ; aucune clé `amount_due`, colonne `NULL` dans tout l'epic, que seule la story
« Comptabiliser et payer », hors epic, écrira, C-0-9, C-0-11.)
Snake_case ; aucune donnée personnelle. `audit_labels.rs` : `vat_return` à `ENTITY_TYPES` et les trois actions à
`ACTIONS` (ordre trié) ; clés `audit-log-entity-vat-return`, `audit-log-action-vat-return-created`, `-filed`,
`-draft-deleted` dans les quatre catalogues ; la garde `tests/audit_label_registry.rs` reste verte.
`audit_route_registry.rs` : trois tuples `("post", "vat_returns::create_vat_return", Traced,
SansEcritureAuJournal)`, `("post", "vat_returns::file_vat_return", …)`, `("delete", "vat_returns::delete_vat_return",
…)`, commentaire de story ; **compteurs recomptés à la source** (`traced`, partitions de
`the_registry_partition_is_what_the_story_declares` et `the_replay_partition_is_what_the_story_declares`, messages et
commentaires datés) — jamais additionnés de confiance (l'ordre de fusion avec l'Epic 83 et les autres stories de
l'epic décide des nombres). Rejeu *(précisé à la validation P1)* : les trois routes n'écrivent pas au journal des
écritures, d'où `SansEcritureAuJournal` (`enum Rejeu`, `audit_route_registry.rs:504-518`) ; le dépôt est enveloppé
(C-3a-11), donc il entre à la liste des routes `SansEcritureAuJournal` rejouées quand même, point (vi) du doc-comment
(`:173`, « quarante-deux » à la tête, nombre et liste **recomptés** à la source après la fusion), avec son opération
`vat_returns::file` et son motif (cycle avec le `PUT`). La création et la suppression ne sont pas enveloppées (aucun
cycle : ni exercice ni écriture verrouillés). Tests e2e : une trace par geste réussi, aucune sur refus, la
trace d'un geste refusé après le verrou (stale, already filed) absente (rollback).

**AC-16 — i18n, quatre locales** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, bloc `# Story 84-3a`) :
`error-vat-return-not-found`, `error-vat-return-already-filed`, `error-vat-return-draft-exists`, `error-vat-return-period-not-ended` (variables
`$year`, `$period`, `$till` en date suisse), `error-vat-return-stale`, `error-vat-return-immutable` (aucune clé
« non accusable » que `error-vat-return-stale-settings-changed` (réglage changé, C-0-20, C-3a-27) ; le brouillon périmé reste accusable pour les autres écarts, C-0-15, arbitrage A5), et les quatre clés d'audit de l'AC-15. Textes FR : phrases pour l'utilisateur, qui disent
quoi faire (« Supprimez le brouillon et recréez-le pour reprendre les chiffres du grand livre » ; « Un décompte déposé
ne se supprime pas ; pour le corriger, rouvrez-le »). Aucun nom de code du jeu suisse dans les textes. Garde des clés :
chaque clé neuve dans les quatre catalogues (garde existante de `textes_coherents.rs` ou celle des erreurs). Le
frontend n'est pas touché : `sitesTotal` d'`i18n-keys.test.ts` inchangé (vérifié par `front.sh`, le test le recompte).

### Documentation

**AC-17 — `docs/api-external.md`.** Section neuve « Les décomptes déposés — `/api/v1/vat-returns` » (après les routes
du décompte de 83-1b/83-5b) : les sept routes, leurs corps et réponses, rangs et clés, ordre des contrôles, refus et
codes, le brouillon figé, le XML de l'instantané (déterministe, `businessReferenceId`, `matchesFiledSha256`), le
brouillon périmé et l'accusé, le verrou proposé (et l'appel à `books-lock`), la trace d'un téléchargement ;
« (*depuis la release de l'Epic 84*) » ; y compris `periodicity` de `GET /?year=`, `computedAmountDue`,
`filedByLabel` et `reopenedByLabel`. Ligne neuve au tableau des ressources (§ 7, à côté de `:246`). La ligne de
`409 VAT_YEAR_FILED` (`docs/api-external.md:2607`) perd « Les dépôts n'existent pas encore : ce refus ne se produit
pas avant leur arrivée » et dit qu'il suit un décompte déposé, rouvert ou remplacé (84-1 C-1-16), avec un renvoi à la
section neuve *(validation P1 ; 84-1 l'attend de cette story)*. Les codes neufs (`VAT_RETURN_NOT_FOUND`, refus de
l'AC-14) entrent au tableau des codes d'erreur. Gardes G25, G26 (`textes_coherents.rs`) vertes.

**AC-18 — Manuel FR (section serveur minimale ; `.tex` seul, aucun PDF).**
`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` : sous-section « Déposer un décompte »,
`\label{sec:depot-tva}`, dans `sec:decompte-tva` (cette story la crée), **minimale** (ce qu'est un dépôt figé, le XML tiré de l'instantané, le brouillon périmé — dont ce qu'implique un
accusé : une écriture ajoutée depuis le brouillon est gelée par la période mais **n'est pas** dans le décompte
déposé, qui se corrige ensuite par un rectificatif —, le
verrou proposé, aucune suppression d'un dépôt ; l'écran viendra avec 84-3b, qui la complète). `securite.tex` :
les rangs (lecture tous rôles ; brouillon, dépôt, suppression : Comptable et Administrateur, clés `read-write`) et
les trois actions d'audit ; tout compteur d'actions ou de routes de ce fichier recompté à la source. Le prompt de la
revue de code nomme le manuel (règle du `CLAUDE.md`).

### Gardes de source

**AC-19 — Générique et horloge.** Garde (patron `source_assainie`, comme AC-7 de 83-5b) sur `services/depots_tva.rs`
et `routes/vat_returns.rs` : aucun littéral de nom de code du jeu suisse, aucun littéral de chiffre 3xx/38x, aucun
`Utc::now()`/`Local::now()` (horloge de l'application seulement), aucun `NewAuditLogEntry::user(` ; témoin rouge sur
un texte fautif. Les chiffres se nomment par les constantes de `vat_form.rs`.

## Tâches

- [ ] **T0 — Étape 0 : recontrôle des dépendances** (Change Log, ligne lue citée) : D-1 (forme de l'instantané, dépôt
      84-1, `year_has_filed_period` branchée), D-2 (lecture verrouillante de la garde 84-2, codes), D-3 (fonctions
      publiques de 83-5b) ; écarts écrits, signatures livrées suivies. Si 83-5b n'est pas fusionnée dans
      `epic/tva-4-depots` : **arrêt**, signalé à l'orchestrateur — 84-3a attend 83-5b (sa dépendance). L'ordre de
      développement du fichier d'epic (corrigé à l'arbitrage A10 de l'harmonisation) dit : « 84-1, 84-2, puis 84-3a dès
      que 83-5b (route XML) est dans `epic/tva-3-xml` (84-6a dépend de 84-3a et ne peut pas passer avant) » : si 83-5b
      tarde, 84-3a attend et rien de 84-3a à 84-6b ne passe avant ; rien à décider ici.
- [ ] **T1 — Tests d'abord** : `vat_returns_e2e.rs` (AC-1 à AC-15), tests unitaires de `depots_tva.rs` (AC-7, AC-10,
      C-3a-10), garde de source (AC-19) ; tous rouges sans le code.
- [ ] **T2 — Service** `services/depots_tva.rs` : exigences, lectures (liste + statut des périodes, détail, lignes,
      XML tracé), `creer_brouillon_in_tx` (C-3a-19, réemployée par 84-4a) sur `enregistrer_brouillon_in_tx`
      (C-3a-19, arbitrage A3, appelée par 84-5 ; son test : instantané construit à la main), fonctions pures (`avec_arrondi`,
      `montant_calcule`, `ecarts` (qui s'appuie sur `delta_entre_instantanes` de 84-4a), `statut_de_la_periode`,
      `type_de_depot`, `reference_metier` ; libellés d'auteur (C-3a-21 a) ;
      les conversions de l'instantané sont celles de 84-1, jamais réécrites ici). (AC-2, AC-5 à AC-8, AC-10)
- [ ] **T3 — Routes** `routes/vat_returns.rs` + montage `lib.rs` (AC-1, AC-2, AC-9, AC-11, AC-13).
- [ ] **T4 — Erreurs** (`errors.rs`) et **i18n** quatre locales (AC-14, AC-16).
- [ ] **T5 — Audit et registres** : `audit_labels.rs`, `audit_route_registry.rs`, `services_motif.rs`
      (`TABLE_DES_TRACES`), compteurs recomptés (AC-13 de trace, AC-15).
- [ ] **T6 — Documentation** : `api-external.md`, `rapports-comptables.tex`, `securite.tex` (AC-17, AC-18).
- [ ] **T7 — Mutations** de l'AC-3, AC-8, AC-10, AC-11, AC-13 jouées et consignées (rouge constaté, code rétabli).
- [ ] **T8 — Gates** au dernier commit de code : nextest complète (`place.sh 2 … nextest.sh 3a final`), `front.sh 3a
      final` (aucun fichier front touché, mais la garde i18n), aucun E2E Playwright (aucune spec touchée) ; chiffres
      déclarés tels qu'ils ont tourné. Notes de version reportées.

## Dev Notes

### Ce que cette story ne fait pas
- Pas d'écran (84-3b), pas de réouverture ni de rectificatif (84-4a : `POST /{id}/reopen`, `POST /{id}/corrections`),
  pas de concordance (84-5), pas de pièces ni de référence RF (84-6a), pas d'écriture de décompte (hors epic, C-0-3).
- Pas de gel : 84-2 le fait ; cette story ne touche ni `modification_guard` ni `freezes.rs`.
- `books_locked_through` jamais écrit (AC-11).

### Séquence de la création (transaction unique)
```text
tx = pool.begin()
-- creer_brouillon_in_tx (C-3a-19) --
rang 1 acquire_company_sentinel_lock   (C-3a-11, C-0-8 ; idempotente) ; les rangs 2 (vat_years) et 4 : create_draft_in_tx
(entree, form) = formulaire_tva_et_entree_sur(&mut *tx, acces, aujourd_hui, year, period_str)   (refus du formulaire)
form = avec_arrondi(form, roundPayableTo5ct ou réglage)                            (C-3a-9)
période finie ?                                              (C-3a-3)
versions de la période (`list_by_year` de 84-1 sur tx, filtrée sur la période) → controler_creation (84-1, pur, selon le kind) → refus typés de 84-1
(instantane, lignes) = instantane_du_formulaire(&form, &entree.codes, entete) (84-1, `EnteteFige`, C-3a-20 ; Err → Internal, C-3a-21 c)
    (entete = entete_fige_de_la_societe(tx, acces, horloge, dernier jour assujetti, texte du 280 du formulaire), C-3a-22, calculé une seule fois avant la conversion ;
    `enregistrer_brouillon_in_tx` le reçoit dans l'instantané et ne le recalcule pas — arbitrage A3)
-- enregistrer_brouillon_in_tx(tx, acces, horloge, initial, None, instantane, lignes) (C-3a-19, arbitrage A3 ; 84-5 l'appelle aussi) --
entete = { uid (load_for_company_on + numero_tva_a_la_date), nom société, horloge.maintenant(), version, texte 280 } → instantane.header
produire le XML de l'instantané (83-5b, pur) → 409/422 (rien n'est gardé ; amount_due reste NULL, C-0-9, C-0-11)
create_draft_in_tx(tx, …, initial, None, &instantane, &lignes) (84-1 : rang 1 repris, idempotent, puis rang 2 vat_years
    FOR UPDATE, puis rang 4, versions de la période FOR UPDATE ; refait controler_creation sous ses verrous)
-- fin --
audit vat_return.created (for_actor) ; commit
```
`period` du chemin est un `u32` dans le corps : il est passé à `formulaire_tva_et_entree_sur` en chaîne
(`period.to_string()`), pour réemployer `periode_du_chemin` sans second contrôle.

### Séquence du dépôt
*(Récrit à la validation P1, réordonné à la P2 sur C-0-13, aligné à l'harmonisation de l'epic sur la fiche 84-1.)*
Identifiant inconnu jugé avant la transaction (pool, `find_by_id`) ; puis, dans `retry_app_on_deadlock` :
`lock_for_filing_in_tx` de 84-1, qui prend rang 1 sentinelle de société, rang 2 `vat_years` `FOR UPDATE`, rang 3
**exercices de la période `FOR UPDATE`**, rang 4 versions de la période, rang 5 écritures comptées ;
**puis** seulement les lectures ordinaires : réglage comparé (`settingsChanged`), recalcul sur `&mut *tx`, écarts.
Ce qui sérialise avec les écrivains du journal, c'est le verrou des **exercices** : un écrivain qui le tenait a commis
avant que le dépôt ne l'obtienne, et la vue de lecture, ouverte après, voit sa ligne (→ `VAT_RETURN_STALE`) ; un
écrivain qui arrive après attend le commit du dépôt, puis voit `filed` par sa lecture verrouillante (84-2) et refuse.
La garde de 84-2 lit, par `filed_freeze_facts_in_tx` (écrite par 84-2 dans le module de 84-1) en lecture
verrouillante, les statuts `draft`, `filed` et `reopened` (84-2 AC-5) : elle attend
donc aussi la ligne `draft` du dépôt ; le verrou des exercices n'en reste pas moins le rang 3 de l'ordre unique.

### Fichiers
- Neufs : `crates/kesh-api/src/services/depots_tva.rs`, `crates/kesh-api/src/routes/vat_returns.rs`,
  `crates/kesh-api/tests/vat_returns_e2e.rs`.
- Modifiés : `crates/kesh-api/src/lib.rs` (montage), `routes/mod.rs`, `services/mod.rs`, `errors.rs`,
  `audit_labels.rs`, `services/rapports.rs` (trace C-3a-13, si sœur), `tests/audit_route_registry.rs`,
  `tests/services_motif.rs`, `crates/kesh-i18n/locales/*/messages.ftl`, `docs/api-external.md`,
  `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `docs/manual/fr/chapitres/administration/securite.tex`.
- Éventuellement `crates/kesh-db/src/repositories/vat_returns.rs` (lecture manquante, D-1) → nextest complète.

### Pièges
- `FormulaireTva` n'est que `Serialize` : la reconstruction depuis l'instantané passe par la forme de 84-1 (D-1),
  jamais par une désérialisation ad hoc écrite ici en double.
- Le XML se produit **par la fonction de 83-5b** ; aucune seconde conversion formulaire → `VatReturn`.
- Montants : jamais `{:.2}` (garde `arrondi_centime_garde.rs`) ; `Decimal` comparé exactement dans `ecarts`.
- Une transaction qui rend un refus après le verrou fait `rollback` (aucune trace, aucune ligne).
- Ne pas confondre `revision` (version du décompte) et `version` (verrou optimiste) — C-0-4.
- `est_provisoire` se juge sur la fin **assujettie** (`period.till`), comme `periodes_de_l_annee_tva` (`:238`).

### Tests
- Bases de test : `#[sqlx::test]` sur le squash (84-1 l'a mis à jour) ; horloge arrêtée par
  `common::horloge::avec_horloge(state, instant)` ; jamais `KESH_TEST_INSTANT`.
- Fixtures : réglage d'année effectif trimestriel convenu, inscription suisse au numéro valide, codes du jeu suisse
  installés par la route d'installation (les noms de code ne s'écrivent pas dans le code de production ; dans les tests
  ils sont admis).

## Dépendances (à recontrôler à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 84-1 | *(Aligné sur la fiche 84-1 à la validation P1 ; ses noms font foi, ceux livrés au code davantage.)* (a) tables et colonnes de son AC-2 et AC-3, dont `figures` JSON, `rounding_5ct`, `amount_due` (`NULL` dans tout l'epic, écrit par la story « Comptabiliser et payer » hors epic, C-0-9, C-0-11 ; de même `rf_reference` et `settlement_entry_id`), `xml_sha256`, `filed_at`, `filed_by`, `revision`, `version`, `supersedes_id`, l'unicité `uq_vat_returns_slot` ; (b) `InstantaneDecompte` (persisté dans `figures`) et `LigneInstantanee`, conversions pures `instantane_du_formulaire(&FormulaireTva, &HashMap<i64, CodeDuFormulaire>, EnteteFige) -> Result<(InstantaneDecompte, Vec<LigneInstantanee>), ErreurInstantane>` et `formulaire_de_l_instantane(&InstantaneDecompte) -> FormulaireTva` (lignes vides) ; **plus l'en-tête figé** `header: EnteteFige { uid, organisationName, generationTime, productVersion, text280 }` (84-1 AC-5 item 4, C-1-21 ; C-3a-20) ; (c) les lignes d'instantané de son AC-3 (une par (ligne, chiffre, taux), une ligne `form_box = NULL` pour une ligne sans contribution) ; (d) le dépôt `vat_returns.rs` : `controler_creation` (pur), `create_draft_in_tx`, `delete_draft_in_tx`, `lock_for_filing_in_tx(tx, company_id, id, expected_version)` (rangs 1 à 5, sentinelle comprise ; **aucune lecture ordinaire** avant ses verrous, AC-9 ; exercices (rang 3) **avant** les versions `vat_returns` (rang 4), C-0-13), `lock_for_update_in_tx(tx, company_id, id)` (rangs 1, 2 et 4, sentinelle comprise), `mark_filed_in_tx` (horodatage de l'appelant), `find_by_id`, `list_by_year`, `list_lines`, refus en `DbError::VatReturnRefused(RefusDecompte)` (84-1 AC-7, C-1-17) ; `replace_draft_snapshot_in_tx` **n'est pas appelée** par cette story (C-3a-4 : supprimer puis recréer ; 84-1 C-1-20 la retire) ; (e) `year_has_filed_period` branchée (C-1-16). |
| **D-2** | 84-2 | *(Récrit à la validation P1, corrigé à la P2.)* Codes `409 VAT_RETURN_FROZEN` et `409 VAT_PERIOD_FILED` sur `PUT`/`DELETE` et création de ligne codée (variantes `Gel::VatReturnFrozen` et `Gel::VatPeriodFiled`, qui remplacent `Gel::VatReturnFiled` ; `GelFacts { vat_returns_filed: Vec<FiledVatReturn>, vat_returns_counting, vat_periods_reopened }`) ; la garde des écrivains lit les décomptes par `filed_freeze_facts_in_tx` (écrite par 84-2 dans le module de 84-1), aux statuts `draft`, `filed` et `reopened` en lecture verrouillante (`filed` filtré en Rust : 84-2 AC-5, C-0-8 annoté) **après** le verrou de l'exercice qu'ils tiennent ; la transition « déposer » prend rang 1 la sentinelle, rang 2 `vat_years`, rang 3 les **exercices** qui chevauchent la période `FOR UPDATE`, rang 4 les versions `vat_returns`, rang 5 les écritures (C-0-13) — l'ordre unique ; seuls les statuts `filed` gèlent (un `draft` ne gèle rien, mais sa ligne verrouillée fait attendre la garde, qui la lit). Dépendance 5 de 84-2 : le rang 3 (exercices) est pris par `lock_for_filing_in_tx` de 84-1 (livrée par 84-1, comme la fiche 84-1 le déclare), si bien que l'ordre des écrivains est une sous-suite du nôtre. Si 84-2 livre un autre mécanisme, T0 adapte la séquence du dépôt et les deux tests de concurrence (AC-9, AC-12). |
| **D-3** | 83-5b | Dans `crates/kesh-api/src/services/vat_xml.rs`, rendus `pub(crate)` : (a) `Entete` (UID, nom, instant, type, forme, application, référence, texte du 280) constructible ; (b) `vers_vat_return(&FormulaireTva, &Entete) -> Result<VatReturn, Vec<ConstatKesh>>` ; (c) le texte du 280 depuis le formulaire et son entrée (C-5b-11) ; (d) une production **pure** séparée de la lecture : `(FormulaireTva, Entete, Rounding) -> Result<(Declaration, CompteRendu), AppError>` rendant `409 VAT_XML_FORM_NOT_FILEABLE` / `422 VAT_XML_REJECTED` et le compte rendu (`ledgerPayable`, avertissements, remarque) ; si 83-5b l'a livrée fondue dans `xml_tva`, T0 l'en extrait **sans changer son comportement** (tests de 83-5b verts) ; (e) le codage de `Kesh-Vat-Xml-Report` (bornes C-5b-20) et la fonction de nom de fichier (suffixes, C-5b-22) ; (f) les variantes `AppError` `VatXmlFormNotFileable`, `VatXmlRejected`, `VatXmlSubmissionTypeNotServed` ; (g) la fonction de trace du XML (C-5b-16), à élargir pour C-3a-13 ; (h) les constantes `manufacturer`/`product` de `sendingApplication` (C-5b-8). |
| D-4 | 83-1b | `formulaire_tva_et_entree_sur` (`formulaire_tva.rs:112`) et `periodes_de_l_annee_tva` (`:216`) inchangées dans leur contrat (existantes). |
| D-5 | 84-4a, 84-5, 84-6a | 84-4a garde `correction` refusé en `400` à `POST /`, crée les `correction` (`POST /{id}/corrections`) par `creer_brouillon_in_tx` (C-3a-19), rend des `notices` au dépôt d'un rectificatif, et les dépose par `POST /{id}/file` de cette story (la transition `superseded` est au dépôt 84-1) ; elle réemploie `delta_entre_instantanes` (`kesh-core`, sa fonction, non une de cette story). 84-5 élargit `POST /` à `annual` (période `0`, qui est refusée ici en `400`, C-3a-21 b), construit la concordance par `enregistrer_brouillon_in_tx` (C-3a-19, arbitrage A3) avec l'instantané qu'elle calcule, sert le type 3 (bras de l'AC-9 étape 5) et rend ses `notices` au dépôt. 84-6a réemploie `VAT_RETURN_IMMUTABLE` et `VAT_RETURN_NOT_FOUND` pour les pièces ; `montant_calcule` (C-3a-18) n'a plus d'autre lecteur que l'écran et la story « Comptabiliser et payer » (C-0-11) ; le XML de l'instantané n'est **pas** gardé d'office comme pièce `xml_sent` (C-6a-14, réponse à Q-3a-3). 84-3b consomme les réponses de l'AC-5, AC-7, AC-9 (dont `booksLock`), AC-10. |

**Repris de 84-1 (résolu)** *(harmonisation de l'epic : la fiche 84-1 est alignée — `lock_for_filing_in_tx` prend les rangs 1 à 5 dans l'ordre, rang 3 exercices puis rang 4 versions ; `lock_for_update_in_tx` et `create_draft_in_tx` les rangs 1, 2 et 4, sentinelle comprise ; doc-comment à l'ordre C-0-13. T0 ne fait plus que recontrôler le code livré. Le relevé de la validation P2 suit, laissé tel quel, avec l'ancienne numérotation où les versions étaient « rang 3 » et les exercices « rang 4 ».)* — Relevé d'origine *(validation P2, signalé au rapport de validation)* : (1) `lock_for_filing_in_tx` et `lock_for_update_in_tx` prennent aujourd'hui, dans la rédaction de 84-1, les lignes `vat_returns` (rang 3) **avant** les exercices (rang 4) ; C-0-13 place les exercices avant les lignes `vat_returns` : la lecture verrouillante qui localise `(year, period)` d'un `id` devient inutile pour le dépôt (84-3a lit les bornes avant la transaction et prend elle-même la sentinelle, `vat_years` et les exercices), mais l'ordre interne de `lock_for_filing_in_tx` doit suivre C-0-13 ; (2) `delete_draft_in_tx` et `create_draft_in_tx` n'ont pas d'exercice à prendre ; (3) le doc-comment du module de 84-1 porte l'ordre C-0-13.

## Inventaire des sites non résolus (AC qui ferment une classe)

- **XML tiré du grand livre** (AC-8) : les sites qui produisent un XML de dépôt sont clos à deux — `GET /{id}/xml` et
  l'étape 6 du dépôt — et passent tous deux par la même fonction de service (`xml_de_l_instantane`) ; aucun appel à
  `formulaire_tva_et_entree*` n'existe dans `depots_tva.rs` hors de la création et du recalcul de l'AC-10
  (`grep -n "formulaire_tva_et_entree" crates/kesh-api/src/services/depots_tva.rs crates/kesh-api/src/routes/vat_returns.rs`,
  attendu : deux sites, au Dev Agent Record).
- **Écriture de `vat_returns` hors de ces routes** : aucune dans cette story ; les sites d'écriture du dépôt 84-1 sont
  appelés par `create_vat_return`, `file_vat_return`, `delete_vat_return` seuls (84-4a et 84-6a en ajouteront, chacun
  inventorié par sa fiche). Angle mort assumé : la restauration d'un `.keshbackup` (84-1).

## Notes de version (à assembler à la release)

- **Déposer un décompte de TVA** (API) : `POST /api/v1/vat-returns` fige le décompte d'une période terminée dans un
  brouillon ; `GET …/{id}/xml` en rend le fichier eCH-0217, toujours le même ; `POST …/{id}/file` enregistre le dépôt,
  signale un brouillon devenu différent du grand livre (accusé explicite) et propose d'avancer le verrou de période ;
  un dépôt ne se supprime jamais (`409 VAT_RETURN_IMMUTABLE`). Lecture : tous rôles ; dépôt : Comptable et
  Administrateur, clés `read-write`. Trois actions d'audit neuves (`vat_return.created`, `.filed`, `.draft_deleted`).
- Limite : une année en TDFN ou en taux forfaitaire ne se dépose pas encore (Epic 86) ; le décompte d'une période en
  cours non plus.

## Choix autonomes et questions produit

Choix : C-3a-1 à C-3a-22 ci-dessus (à reporter au registre ; C-3a-8 remplacé par C-0-9, C-3a-11 et C-3a-15 récrits sur C-0-8 et C-0-10, C-3a-11 réalignée sur C-0-13 à la validation P2 ; C-3a-21 neuve ; à l'harmonisation de l'epic : C-3a-6 remplacé par C-0-15, C-3a-8 précisé par C-0-11, C-3a-19 complétée par l'arbitrage A3, C-3a-11 annotée de la numérotation unique des rangs ; à la validation P3 : C-3a-22 neuve, signature de `entete_fige_de_la_societe`).

- **Q-3a-1** — Refuser le brouillon et le dépôt d'une période non terminée (C-3a-3), ou les admettre avec un
  avertissement ? Suivi : refus (certitude : la remise suit l'expiration de la période, art. 71 al. 1 LTVA, et le gel bloquerait la saisie de la fin de
  période).
- **Q-3a-2** — Le XML d'un dépôt régénéré après une mise à jour peut différer de l'empreinte enregistrée si l'écrivain
  a changé (C-3a-17). Suffit-il de le signaler (`matchesFiledSha256`), la pièce `xml_sent` faisant foi ? Suivi : oui.
- **Q-3a-3** — Garder automatiquement, au dépôt, le XML de l'instantané comme pièce `xml_sent` (84-6a), plutôt
  qu'attendre que l'utilisateur le joigne ? Suivi : **tranchée par 84-6a, C-6a-14 : non, pas de pièce posée d'office** ;
  l'utilisateur la joint.
- **Q-3a-4** — Un brouillon périmé se dépose sur l'instantané avec accusé (C-3a-6) ; un changement de réglage de
  l'année le refuse sans accusé. Convient-il ? Suivi : oui (conception § 0.4 et « signaler, jamais bloquer, sauf
  certitude »). *(Remplacé par C-0-15 / harmonisation de l'epic, arbitrage A5 : le changement de réglage ne refuse
  plus ; le brouillon périmé se dépose toujours avec accusé, `acknowledgeable` toujours `true`.)* *(**Amendée par
  C-0-20**, revue de code P1 : le réglage de l'année changé ou disparu refuse de nouveau le dépôt sans accusé possible
  (`acknowledgeable: false`) ; un grand livre changé reste accusable. Suivi : C-0-20.)*

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 84 (modèle A), en autonomie.

### Debug Log References

Journaux hors dépôt, `epic-84/e843a/` : `core-rouge.log` (tests du delta rouges avant le code), `core-vert.log`,
`cible1.log` à `cible3.log` (gates ciblés), `mutation1.log` à `mutation3.log`, `clippy-final2.log`, `final.log` puis
`final2.log` (nextest complète), `front-*.log` (gate frontend).

### Completion Notes List

**Étape 0 (T0) — lignes lues et ce qui en est fait.**
- D-1 (84-1, `crates/kesh-db/src/repositories/vat_returns.rs`) : `lock_for_filing_in_tx` (l. 432) prend bien la
  sentinelle puis `vat_years`, les **exercices** (rang 3) puis les versions (rang 4) et les écritures (rang 5), ses
  lectures toutes verrouillantes (`LOCK IN SHARE MODE` pour localiser la ligne, `verrouiller_rangs_2_a_4`) ;
  `create_draft_in_tx` (l. 273) reprend la sentinelle et rejoue `controler_creation` sous verrous ; `delete_draft_in_tx`
  contrôle le statut puis la version ; `mark_filed_in_tx` prend `filed_at` de l'appelant et rend `NonCorrigeable` pour
  un rectificatif dont la version remplacée n'est pas rouverte. `EnteteFige` et `instantane_du_formulaire(f, codes,
  header)` (kesh-core, l. 430 et 834) sont livrés. Rien à réordonner. **Écart** : `list_by_year` et `list_lines`,
  génériques sur `Acquire`, rendent non `Send` le futur d'un handler qui les appelle sur une transaction (les handlers
  `POST` refusaient de compiler) : ajout de `list_by_year_on` et `list_lines_on` (connexion donnée), les génériques
  les appellent (DRY) — patch `kesh-db`, d'où la nextest complète.
- D-2 (84-2) : fusionnée deux fois (`a8fb0c9e8`, puis jusqu'à `76c6145b9`) ; `filed_freeze_facts_in_tx`,
  `Gel::VatReturnFrozen` / `VatPeriodFiled` en place ; le test AC-12 n'est donc pas `#[ignore]`.
- D-3 (83-5b, `services/vat_xml.rs`) : la production était fondue dans `xml_tva_avec` : extraite en
  `produire_xml(form, entete, arrondi, traduire) -> XmlProduit` sans changer 83-5b (refus, compte rendu, trace) ;
  `Entete` gagne `product_version` (C-3a-25) ; `date_de_la_crate` rendue publique ; en-tête enveloppé par
  `valeur_de_l_en_tete_de` ; réponse par `routes::vat_periods::reponse_du_xml_avec`.
- Reprises croisées et table des interfaces : C-0-18 (`filed_at` lu après les verrous : fait), arbitrage A3
  (`entete_fige_de_la_societe` à cinq arguments, `enregistrer_brouillon_in_tx` : fait), `delta_entre_instantanes`
  attendue de 84-4a mais absente : **livrée ici** (C-3a-23). La table des interfaces cite encore
  `entete_fige_de_la_societe(tx, acces, horloge)` à trois arguments : la forme livrée est celle de C-3a-22.
- Message de l'orchestrateur (84-2) : le dépôt et une création d'écriture s'interbloquent réellement : la route de
  dépôt est sous `retry_app_on_deadlock` et le test `depot_et_creation_concurrents_aboutissent_tous_deux` est ajouté.

**Choix** (registre, par union) : C-3a-23 (delta livré par 84-3a), C-3a-24 (lignes comparées par écriture et rang ;
forme de `VAT_RETURN_STALE` : `linesAdded/Removed/Changed` nombres, `lineIds`, `rates[].list`, `reason { code,
reason? }`), C-3a-25 (extraction de la production du XML, `product_version`, trace sœur, ligne 25 de
`TABLE_DES_TRACES`), C-3a-26 (`VAT_RETURN_NOT_CORRECTABLE` déclaré ici).

**Écarts à la fiche.**
- AC-10 (i) : la modification d'une vente change sa base **et** sa TVA : deux lignes d'écriture modifiées
  (`linesChanged: 2`), non une.
- AC-12 (verrou) : la sonde à `innodb_lock_wait_timeout = 1` passe par `journal_entries::create` d'une écriture **sans**
  ligne codée (même premier verrou : l'exercice) ; elle échoue pendant la transaction de dépôt et passe après.
- `avec_arrondi` rend `FormulaireTva` (aucune erreur possible), non `Result`.
- Le `version` d'un brouillon neuf vaut **0** (défaut de la colonne de 84-1), non 1.
- Message de `VAT_RETURN_IMMUTABLE` : « … un administrateur le rouvre » (la garde G9 de `textes_coherents.rs` interdit
  « rouvrez-le »), et les trois refus qui prescrivent une réouverture ajoutés aux exemptions des gardes de
  `kesh-i18n` (patron de 84-2 : objet décompte, aucun exercice ni ordre).
- `crates/kesh-db/tests/vat_return_freezes.rs` : le `clone()` d'un `Acteur` (`Copy`) relevé par clippy après la première
  fusion venait de 84-2 ; corrigé par sa propre remédiation, reprise à la seconde fusion.
- Inventaire AC-8 : `grep -n "formulaire_tva_et_entree" depots_tva.rs vat_returns.rs` rend l'import et **deux** sites
  (création, recalcul du dépôt), aucun dans les routes.

**Mutations jouées (T7)**, code rétabli après chacune : (1) XML du service tiré du grand livre (AC-8), borne écrite au
dépôt (AC-11), contrôle de statut de la suppression retiré (AC-13) → rouges
`le_xml_du_brouillon_est_celui_de_l_instantane`, `le_depot_nominal_propose_le_verrou_sans_le_poser`,
`seul_un_brouillon_se_supprime` (3/27) ; (2) `ecarts` vide et réglage changé ignoré (AC-10) → rouges les six tests du
périmé (dont la vue tardive) ; (3) lecture ordinaire avant `lock_for_filing_in_tx` (AC-9) → rouge
`la_vue_du_recalcul_s_ouvre_apres_les_verrous` seul (1/27). Mutation de l'AC-3 non jouée telle quelle : un recalcul
sur une autre connexion **après** les verrous voit les mêmes lignes ; la vue tardive est tenue par la mutation (3).

**Gates** (chiffres tels qu'ils ont tourné) :
- `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert, 0 avertissement
  (`clippy-final2.log`, au commit `9c65bc664`, dernier commit de code Rust).
- **nextest complète** (place 1, profil ci, base remise à zéro) au commit `9c65bc664` : **8640/8640**, 27 ignorés,
  aucun rejeu (`final2.log`). Le passage précédent (`final.log`, au commit `308823cd2`) rendait 8631/8640 : les
  gardes `date_du_jour_garde` (littéral d'heure système dans la garde de source) et les deux gardes de réouverture de
  `kesh-i18n`, corrigées au commit `9c65bc664`.
- Gate frontend (`front.sh 3a final`, sur `9c65bc664`) : `check` vert (0 erreur), `lint-i18n-ownership` vert,
  `build` vert ; `test:unit` rouge (2/8179) sur la garde du § 10 de `api-external.md` (`vat-refusals.test.ts` : les
  sept codes `VAT_RETURN_*` neufs absents de `AUTRES_CODES_VAT`), corrigé au commit `9866067c6` ; **Vitest complet
  rejoué** sur `9866067c6` (`vitest-final.log`) : **8179/8179**, 456 fichiers. `sitesTotal` inchangé par cette story
  (4938, relevé par la garde à la fusion de 84-2).
- Gates ciblés pendant le développement : `cible3.log` (84/84, `vat_returns_e2e` et `textes_coherents`), `cible1.log`
  (`services_motif`, `audit_route_registry`, `audit_label_registry`, `vat_xml_e2e`, `vat_return_freezes`, lib
  `kesh-api` verts).
- Aucun E2E Playwright : aucune spec touchée ni neuve (l'écran est 84-3b). Aucune capture d'écran : aucun contrôle
  visible.

### File List

- Neufs : `crates/kesh-api/src/services/depots_tva.rs`, `crates/kesh-api/src/services/depots_tva_tests.rs`,
  `crates/kesh-api/src/routes/vat_returns.rs`, `crates/kesh-api/tests/vat_returns_e2e.rs`.
- Modifiés : `crates/kesh-core/src/accounting/vat_returns.rs` (+ `_tests.rs`), `crates/kesh-db/src/repositories/vat_returns.rs`,
  `crates/kesh-api/src/{lib.rs, errors.rs, audit_labels.rs, routes/mod.rs, routes/vat_periods.rs, services/mod.rs,
  services/rapports.rs, services/vat_xml.rs, services/vat_xml_tests.rs}`, `crates/kesh-api/tests/{audit_route_registry.rs,
  services_motif.rs}`, `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, `crates/kesh-i18n/src/loader.rs`,
  `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
  `docs/manual/fr/chapitres/administration/securite.tex`, `frontend/src/lib/shared/i18n-keys.test.ts` (fusion de 84-2),
  `frontend/src/lib/features/journal-entries/vat-refusals.test.ts` (garde du § 10),
  `_bmad-output/implementation-artifacts/epic-84-choix-autonomes.md`.

## Change Log

- 2026-12-07 — Fiche créée (`drafted`), en autonomie.
- 2026-12-07 — **Validation P1** (passe complète, modèle A) : **0 CRITICAL, 1 HIGH, 6 MEDIUM, 7 LOW**, tous de la
  fiche d'origine (aucun recyclage : première passe). Remédiés dans la fiche :
  H1 sérialisation du dépôt (le verrou de la ligne `draft` ne bloque pas la garde de 84-2, qui ne lit que les `filed` ;
  les écrivains du journal tiennent l'exercice, non la sentinelle de société, `journal_entries.rs:689-691`) → ordre
  C-0-8 avec `vat_years` et les exercices de la période, vue de lecture ouverte après les verrous, `retry_app_on_deadlock`,
  tests de concurrence AC-9 et AC-12 récrits (C-3a-11, AC-9, AC-12, D-2, Dev Notes) ;
  M1 `amount_due` aligné sur C-0-9/C-1-8 (`NULL` jusqu'à 84-6a), montant calculé rendu à part (C-3a-8 remplacé,
  C-3a-18, AC-2, AC-5, AC-7, AC-15) ; M2 `404 VAT_RETURN_NOT_FOUND` (C-0-10, `errors.rs:6017`, `:4934`, `:5959` ;
  C-3a-15, AC-1, AC-5, AC-6, AC-9, AC-13, AC-14, AC-16) ; M3 en-tête figé absent de l'instantané de 84-1 et
  `generationTime = created_at` (défaut de la base) contraire à l'horloge arrêtée (C-3a-1, C-3a-20, AC-4, D-1) ;
  M4 arrondi choisi à la création sans recalcul de `payable_rounded`, cause de péremption systématique
  (C-3a-9, `avec_arrondi` sur `arrondir_solde`, `vat_form.rs:924`, AC-10 (vi)) ; M5 fonction unique de construction du
  brouillon attendue par 84-4a (sa D-3) absente (C-3a-19, AC-2, T2, D-5) ; M6 recalcul du dépôt qui pouvait rendre
  `404 VAT_PERIOD_NOT_FOUND` tel quel après un changement de périodicité (réglage jugé avant le recalcul, AC-10 (iii),
  (v)) ; L1 granularité et tri des lignes alignés sur 84-1 (AC-3, AC-6) ; L2 `api-external.md:2607` (AC-17) ;
  L3 motif de C-3a-3 sourcé (art. 71 al. 1 LTVA) ; L4 sentinelle publique `acquire_company_sentinel_lock` ;
  L5 `403 API_KEY_READ_ONLY` nommé (AC-1) ; L6 point (vi) du registre de rejeu (AC-15) ; L7 `UniqueConstraintViolation`
  → `409 VAT_RETURN_DRAFT_EXISTS` (AC-2). Signal de découpage : aucun (trois à quatre modules). Statut laissé
  `drafted` (findings au-dessus de LOW). Rapport : hors dépôt.
- 2026-12-07 — **Validation P2** (passe complète, modèle B) : **0 CRITICAL, 0 HIGH, 6 MEDIUM, 12 LOW** avant remédiation.
  Recyclage (MEDIUM venus d'une remédiation de P1) : M1, M3, M4 ; M2 vient d'un changement ultérieur de 84-1 ; M5 et M6
  de la fiche d'origine et des reprises croisées. Remédiés dans la fiche :
  M1 ordre des verrous du dépôt réaligné sur C-0-13 (sentinelle, `vat_years`, **exercices**, puis lignes
  `vat_returns`, puis écritures ; la création et la suppression sautent les exercices) et sonde négative de l'AC-12
  retirée (la garde de 84-2 lit aussi les `draft`, la sonde n'aurait pas passé) (C-3a-11, AC-9, AC-12, AC-13, D-1, D-2,
  Dev Notes, « À reprendre de 84-1 ») ; M2 refus de 84-1 = `DbError::VatReturnRefused(RefusDecompte)`, non
  `IllegalStateTransition(code)`, et démêlage vers les variantes de l'AC-14 (AC-2, AC-14, D-1) ; M3 en-tête figé =
  `EnteteFige` déjà livré par 84-1, `generationTime` à la seconde, `instantane_du_formulaire(…, header)` (C-3a-20, AC-4,
  D-1, modules touchés) ; M4 `creer_brouillon_in_tx` utilisable par 84-4a : le contrôle de l'étape 5 est
  `controler_creation` de 84-1 selon le `kind` (il refusait toute correction), verrous idempotents (C-3a-19, AC-2) ;
  M5 `ecart_des_chiffres` retirée au profit de `delta_entre_instantanes` de 84-4a, `ecarts` à signature pure et
  complète (AC-10, T2, D-5) ; M6 `periodicity` en tête de `GET /?year=` et `filedByLabel` / `reopenedByLabel` au détail,
  par `users::find_by_id_in_company` (AC-5, AC-7, AC-17, C-3a-21 a). LOW : `period` hors `1..=12` → `400` (C-3a-21 b) ;
  période finie jugée par `form.period.provisional` (C-3a-3) ; `avec_arrondi` et le débordement, figures 500/510
  exactes (C-3a-9) ; réglage disparu = `settingsChanged` (C-3a-6, AC-10) ; `exports::metadata::sha256_hex` (Contexte,
  AC-9) ; chemin des sondes de verrou (AC-12) ; routes à méthodes de deux groupes (AC-1) ; concordance dans `returns`
  (AC-7) ; accusé et écriture ajoutée au manuel (AC-18) ; références à 84-6a et à Q-3a-3 alignées sur C-0-11 et
  C-6a-14 (C-3a-18, D-5, Q-3a-3) ; `ErreurInstantane` = `Internal` (C-3a-21 c) ; citations `lock_books`. Signal de
  découpage : aucun (trois à quatre modules ; la fiche reste longue, dix-neuf AC : à surveiller à la revue de code).
  Statut laissé `drafted` (six MEDIUM). Rapport : hors dépôt.
- **2026-12-07 — Harmonisation de l'epic (orchestrateur)** — fiche alignée sur la table des interfaces de
  l'harmonisation et sur les décisions C-0-9, C-0-11, C-0-13, C-0-15 du registre :
  (1) brouillon périmé toujours accusable (C-0-15, arbitrage A5) : C-3a-6 et Q-3a-4 annotés « remplacé », AC-10
  récrit (`acknowledgeable` toujours `true`, `settingsChanged` et `reason` informatifs, dépôt sur l'instantané avec
  accusé), tests (iii) et (v) passés de « refus même avec accusé » à « `409` accusable puis `200` avec accusé »,
  mutation ajoutée, clé `error-vat-return-stale-not-acknowledgeable` retirée (AC-16) ; seuls refus de certitude :
  version optimiste, non-brouillon, période déjà déposée ;
  (2) `VAT_RETURN_ALREADY_FILED` au dépôt d'un non-brouillon : `details { existingId, status, revision }` (AC-9) ;
  (3) codes du bras générique préfixés `VAT_RETURN_NOT_CORRECTABLE`, `VAT_RETURN_PERIOD_MISMATCH`, et 84-4a qui démêle
  `NonRouvrable`/`NonCorrigeable` (AC-14) ;
  (4) `amount_due` (et `rf_reference`, `settlement_entry_id`) `NULL` dans tout l'epic, écrit par la story
  « Comptabiliser et payer » hors epic (C-0-9, C-0-11) : C-3a-8, C-3a-18, AC-15, D-1 (a), séquence de création ;
  (5) arbitrage A3 : `enregistrer_brouillon_in_tx(tx, acces, horloge, kind, supersedes_id, instantane, lignes)` livrée
  ici, base de `creer_brouillon_in_tx`, appelée par 84-5 (C-3a-19, AC-2, T2, séquence, D-5, test) ;
  (6) gel : `Gel::VatReturnFrozen`/`Gel::VatPeriodFiled`, `GelFacts { vat_returns_filed: Vec<FiledVatReturn>,
  vat_returns_counting, vat_periods_reopened }` et la lecture `filed_freeze_facts_in_tx` nommés (Contexte, Dev Notes,
  D-2) ;
  (7) rangs de verrou numérotés 1 à 5 (C-0-13) : les fonctions de 84-1 prennent elles-mêmes leurs rangs
  (`lock_for_filing_in_tx` 1 à 5, `lock_for_update_in_tx`/`create_draft_in_tx` 1, 2, 4) — AC-2, AC-9, AC-13,
  séquences des Dev Notes, D-1, D-2 (Dépendance 5 de 84-2 : rang 3 pris par `lock_for_filing_in_tx`), « À reprendre
  de 84-1 » devenu « Repris de 84-1 (résolu) » ; T0 recopie l'ordre de développement du fichier d'epic et signale
  que son repli (« sinon 84-6a passe avant ») contredit la dépendance de 84-6a à 84-3a ;
  (8) `POST /` : 84-5 élargit à `annual`, 84-4a garde `correction` en `400` ; réponse du dépôt augmentée de `notices`
  (vide pour un initial) ; (9) aucune mention vivante de `404 NOT_FOUND` générique (C-3a-15 garde la sienne en
  historique) ; label `sec:depot-tva` du manuel nommé (AC-18). Statut inchangé (`drafted`).
- **2026-12-07 — Validation P3 (ciblée sur l'harmonisation)** (passe ciblée, modèle C ; lentille : la remédiation de
  l'harmonisation de l'epic, commit `5bad6c58a`, et la table des interfaces partagées) : **0 CRITICAL, 0 HIGH,
  2 MEDIUM, 8 LOW** avant remédiation, tous venus de l'harmonisation (recyclage : 10 sur 10) ; aucun défaut de la
  conception d'origine. Remédiés dans la fiche :
  M1 `entete_fige_de_la_societe(tx, acces, horloge)` (table des interfaces, arbitrage A3) ne pouvait produire ni l'UID
  (inscription qui couvre un **jour**, `numero_tva_a_la_date`) ni le texte du 280 (formulaire et entrée) : signature
  `(tx, acces, horloge, jour, texte_280)` (C-3a-22 neuve, C-3a-19, AC-4, AC-10 `EnteteActuel`, séquence) ; 84-5 et la
  table sont à aligner ;
  M2 `creer_brouillon_in_tx` « prenait les rangs 1 et 2 » alors qu'aucune fonction publique ne verrouille `vat_years`
  seule (84-1 ne l'expose qu'au sein de `create_draft_in_tx`, `lock_for_update_in_tx`, `lock_for_filing_in_tx`) :
  rang 1 par la sentinelle publique, rangs 2 et 4 par `create_draft_in_tx` (C-3a-11, C-3a-19, AC-2 étape 2, séquence).
  LOW : `stale.settingsChanged` du test (iii) contre la règle snake_case de l'AC-15 → `stale.settings_changed` et clés
  de `stale` énumérées (AC-10, AC-15) ; C-3a-11 faisait encore lire les bornes de la période par le handler (elles sont
  localisées par `lock_for_filing_in_tx`, 84-1) ; T0 citait l'ancien ordre de développement du fichier d'epic, corrigé
  entre-temps (A10) ; renvoi « (AC-11) » de `notices` ambigu ; corps d'origine de C-3a-6 (refus sans accusé,
  `acknowledgeable: false`) laissé sans marque de remplacement ; test de `enregistrer_brouillon_in_tx` dit « e2e » et
  attendant un en-tête « de l'horloge » alors que la fonction reçoit l'en-tête ; référence métier du XML d'essai sans
  identifiant non dite ; lecture des versions de la période (`list_by_year`) non nommée. Grep des valeurs
  (`acknowledgeable: false`, `non accusable`, `rangs 1 et 2`, `rang 2`, `À reprendre de 84-1`, `NOT_FOUND`,
  `PUT …/payment`, `ecart_des_chiffres`, `VatReturnFiled`) : les occurrences restantes sont des annotations
  « remplacé » ou des historiques datés. Ce que la passe n'a pas trouvé à redire : noms, formes et propriétaires de la
  § 3 de la table (routes, refus, audit, `notices`, `computedAmountDue`, labels d'auteur), C-0-8 à C-0-16, AC-9 contre
  la fiche 84-1 (`lock_for_filing_in_tx`, `mark_filed_in_tx`, `DejaDepose.existing_id` = l'id visé). Signal de
  découpage : aucun. Statut laissé `drafted` (deux MEDIUM : une P4 ciblée est requise sur ce seul commit). Rapport :
  hors dépôt.
- **2026-12-07 — Validation P4 (ciblée sur la P3)** (passe ciblée, modèle C ; lentille : la remédiation de la P3, commit
  `4f70c805e`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW** avant remédiation. MEDIUM : le démêlage de
  `RefusDecompte::NonCorrigeable` n'avait pas de propriétaire — l'AC-14 le laissait au bras générique de 84-1 (corps sans
  `reason`) tout en l'attribuant à 84-4a, alors que 84-4a (AC-14, T4) le place au handler de dépôt `POST /{id}/file`, qui
  est celui de cette fiche (appel de `mark_filed_in_tx`, `lock_for_filing_in_tx` ne le rend pas) : l'AC-9 étape 7 et
  l'AC-14 le démêlent désormais ici, en `409 VAT_RETURN_NOT_CORRECTABLE` `details.reason = "not_reopened"`, et nulle
  part ailleurs (`POST /` ne crée que des `initial`) ; test ajouté. LOW : (1) AC-2 étape 5 disait la vue de lecture
  ouverte « après la sentinelle et `vat_years` », résidu de la P3 (M2) — corrigé, `vat_years` n'étant plus pris avant ;
  (2) lecture de l'`EnteteActuel` au dépôt (C-3a-22, AC-10) : `jour` non défini quand le recalcul ne se fait pas, et UID
  absent possiblement rendu en `Internal` — précisé (après recalcul réussi seulement ; écart `header.uid`, accusable).
  Les remédiations M1 et M2 de la P3 sont justes au code (sentinelle publique `bank_accounts.rs:2165`, aucune fonction
  publique de `vat_years` seule ; les écrivains de réglages prennent la sentinelle : `vat_settings.rs:662` et suivants
  de `routes/`). Grep des valeurs (`acknowledgeable: false`, `rangs 1 et 2`, `settingsChanged`, `entete_fige_de_la_societe`) :
  seules occurrences de `acknowledgeable: false` restantes = rédaction d'origine de C-3a-6 (marquée remplacée, l. 149-152),
  sa mutation de test (AC-10) et des historiques datés ; aucune règle active. Reste à aligner hors de cette fiche : 84-5
  et la table des interfaces partagées (forme à trois arguments). Statut laissé `drafted` (un MEDIUM : une P5 ciblée est
  requise sur ce seul commit). Rapport : hors dépôt.
- **2026-12-07 — Validation P5 (ciblée sur la P4)** (passe ciblée, modèle C ; lentille : la remédiation de la P4, commit
  `8b739fffa`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW** avant remédiation. MEDIUM : la remédiation LOW (2) de la P4
  faisait lire l'UID du dépôt (AC-10, `EnteteActuel`) par `entete_fige_de_la_societe`, dont la signature (C-3a-22) rend
  `AppError::Internal` sur un UID absent : contradiction avec la règle « `Internal` réservé à la création ». Remédié
  (C-3a-22) : au dépôt, l'UID se lit par `numero_tva_a_la_date` (`Option`), un `None` est l'écart `header.uid: true` ; sans
  recalcul réussi, `header.uid` n'est pas comparé (`false`) et le nom se compare toujours ; AC-10 aligné. LOW : (1) la
  ligne 35 (« jamais réécrite après le dépôt ») ne disait pas ses exceptions, que 84-1 et C-0-16 portent (passage à
  `superseded` d'AC-9 étape 7 ; colonnes de réouverture, 84-4a AC-4) — annotée ; (2) AC-2 étape 5 situait l'ouverture de la
  vue de lecture « ici », alors que l'étape 3 lit déjà le formulaire dans la transaction — corrigé (étape 3). Vérifié juste :
  le démêlage `NonCorrigeable` de la P4 (AC-9 étape 7, AC-14, `reason: "not_reopened"`) est cohérent avec 84-4a AC-8 (3) et
  son ajout de la validation P4, et avec `mark_filed_in_tx` (84-1, table : `NonCorrigeable` sur une correction dont la
  version remplacée n'est pas `reopened`). Grep des valeurs : `entete_fige_de_la_societe` (douze occurrences dans la fiche,
  toutes alignées), `jamais réécrite`, `s'ouvre`. Hors de cette fiche, à reprendre : 84-5 (l. 215, 389, 769, 1142, forme à
  trois arguments) et la table des interfaces partagées (§ A3, même forme). Statut laissé `drafted` (un MEDIUM : une P6
  ciblée est requise sur ce seul commit). Rapport : hors dépôt.
- **2026-12-07 — Validation P6 (ciblée sur la P5)** (passe ciblée, modèle C ; lentille : la remédiation de la P5, commits
  `fc90987ff` et `a01af3a67`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW** avant remédiation. Vérifié juste : `numero_tva_a_la_date`
  (`formulaire_tva.rs:277`) prend les inscriptions et un jour et rend `Option<&str>` ; `load_for_company_on`
  (`vat_settings.rs:67`) existe ; C-3a-22, AC-4 (`Internal` à la création) et AC-10 (écart `header.uid` au dépôt) ne se
  contredisent plus ; l'annotation de la ligne 35 correspond à 84-1 (l. 33) et 84-4a (AC-4) ; l'étape 5 de l'AC-2 renvoie
  bien à l'étape 3. LOW remédié : « `header.uid` non comparé » sans recalcul n'avait pas de représentation dans
  `EnteteActuel` — l'appelant y passe l'UID de l'instantané (comparaison neutre) ; un test unitaire d'`ecarts` ajouté (AC-10).
  Grep des valeurs : `entete_fige_de_la_societe` (douze occurrences, alignées), `EnteteActuel`, `header.uid`. Hors de cette
  fiche, à reprendre : 84-5 (forme à trois arguments) et la table des interfaces partagées. Statut `ready-for-dev`. Rapport :
  hors dépôt.
- **2026-12-08 — Développement** (bmad-dev-story, en autonomie) : fusion de 84-2 (deux fois), service `depots_tva`,
  routes `vat_returns`, delta entre instantanés (kesh-core, C-3a-23), production pure du XML extraite de 83-5b
  (C-3a-25), lectures `*_on` de `kesh-db` (handlers `Send`), erreurs et i18n quatre locales, audit et registres,
  ligne 25 de la table des traces, manuel FR et `api-external.md` ; tests e2e (27), unitaires, garde de source ;
  mutations AC-8, AC-9, AC-10, AC-11, AC-13 jouées. Gates : Dev Agent Record. Statut `review`.
- **2026-12-09 — Revue de code P1** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 10 LOW**. Prémisses
  vérifiées au code, toutes justes. Corrigés (commit `ee9bbff7d`) :
  M1 (décision **C-0-20** de l'orchestrateur, amende C-0-15) : un réglage de l'année changé ou disparu depuis le
  brouillon refuse le dépôt, même accusé — `409 VAT_RETURN_STALE`, `acknowledgeable: false`, `reason: { code:
  "settings_changed" }`, message `error-vat-return-stale-settings-changed` (quatre locales) ; `Ecarts::acknowledgeable()`
  seule règle (C-3a-27) ; tests (iii) récrits (refus avec et sans accusé, rien d'écrit, puis réglage rétabli → `200`
  sans accusé) et unitaire ; manuel (« Le réglage TVA de l'année a changé ») et `api-external.md` (§ des dépôts et
  tableau des codes) alignés. Cette décision remplace, pour le réglage, la règle de l'harmonisation (AC-10 (iii),
  mutation « `acknowledgeable: false` quand `settingsChanged` » désormais attendue).
  M2 : tests par la route de `409 VAT_XML_FORM_NOT_FILEABLE` et `422 VAT_XML_REJECTED` à la création, corps égaux à
  ceux de `GET …/xml`, aucune ligne ni trace.
  LOW : L1 appariement des lignes par identifiant resté le même puis par rang (C-3a-28, test unitaire) ; L2
  commentaires du rejeu (moyen, non défense : cycle réel) dans la route et au point (vi) du registre ; L3 oracles des
  deux tests de concurrence précisés dans leurs doc-comments ; L4 aucun identifiant `0` (Internal journalisé, ou
  l'identifiant remplacé) ; L5 année du corps bornée par `annee_du_chemin` (cas ajouté) ; L6 `delete_draft_in_tx` rend
  le brouillon supprimé (kesh-db), la route ne verrouille plus deux fois ; L7 une version d'une autre périodicité ne se
  range sous aucune période de `GET /?year=` (assertion ajoutée) ; L8 détail rendu depuis l'enregistrement lu dans la
  transaction (`detail_de_l_enregistrement`) ; L9 sans changement (écart déjà écrit au Dev Agent Record) ; L10 test
  unitaire de `demeler_refus` sur un refus non démêlé. Rejeté : aucun. Renvoyé en issue : aucun (la remarque hors
  périmètre de L2, les autres écrivains en concurrence d'un dépôt, est proposée en texte d'issue au rapport).
  Gates (au commit `ee9bbff7d`) : fmt vert ; clippy workspace `-D warnings` vert, 0 avertissement ; **nextest
  complète 8645/8645**, 27 ignorés (`kesh-db` touché) ; `front.sh 3a review-p1` : check (0 erreur), lint-i18n-ownership,
  test:unit **8179/8179** (456 fichiers), build — tous verts.
- **2026-12-09 — Revue de code P2** (passe ciblée sur la remédiation P1, modèle A) : **0 CRITICAL, 0 HIGH, 2 MEDIUM,
  5 LOW** ; aucun défaut dans le code de production remédié. Corrigés (commit `28a72b874`, aucun changement de
  comportement) : M1 — la fiche amendée pour C-0-20 (AC-10 : règle vivante, tests (iii) et mutation prescrite amendés,
  (v) inchangé ; C-3a-6 et Q-3a-4 annotés « amendé par C-0-20 ») ; forme objet `reason: { code }` acceptée par
  l'orchestrateur. L-1 doc-comment d'`Ecarts.reason` ; L-3 test e2e d'un mode changé seul puis d'un réglage changé avec
  un grand livre changé (refus non accusables) ; L-4 l'appariement par rang dit approximatif après un `PUT` qui retire
  une ligne (AC-10 et doc-comment d'`apparier`) ; L-5 nouvelle signature de `delete_draft_in_tx` annotée à la fiche
  84-1 (table des fonctions). L-2 : sans correctif (journal de fmt désormais écrit, `fmt-p2.log` ; clippy rejoué après
  le commit). M2 (fiches 84-3b et 84-5) : à l'orchestrateur. Gates (au commit `28a72b874`) : `cargo fmt --check` vert
  (`fmt-p2.log`) ; clippy workspace `-D warnings` vert, 0 avertissement (`clippy-p2.log`, après le commit) ; nextest
  ciblée (`binary(vat_returns_e2e)` et tests `depots_tva` de la lib) **48/48** (`review-p2.log`) ; aucun fichier
  `kesh-db` ni `.ftl` touché.
- 2026-12-09 — **Validation ciblée C-0-20** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de l'orchestrateur `84f267a90` (propagation de C-0-20 aux fiches 84-3b, 84-5 et à la marque en tête d'AC-10). **Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW.** MEDIUM remédié : la section « Textes FR » disait qu'aucune clé « non accusable » n'existait ; elle nomme désormais `error-vat-return-stale-settings-changed` (C-0-20, C-3a-27). Vérifié sans écart : l'amendement de C-3a-6 et le bloc « Amendé par C-0-20 » d'AC-10 contre `depots_tva.rs` (`settings_changed`, `Ecarts::acknowledgeable`, `vat_returns.rs`) et `errors.rs` (clé livrée) ; C-3a-27 contre le code livré. Axes non exercés : pas de compilation, pas de test, pas de grep des `.ftl`. Statut inchangé.
- 2026-12-09 — **Validation ciblée C-0-20 (2)** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de l'orchestrateur `c4e384c35`. **Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW.** LOW remédié : deux formules vivantes de C-3a-6 (« toujours vrai », « informatifs ») sans marque d'amendement, et la clé d'audit `stale.settings_changed` de l'AC-15 devenue inatteignable à vrai, annotées « amendé par C-0-20 ». Vérifié sans écart : la section « Textes FR » amendée, le bloc d'AC-10, C-3a-27 contre `depots_tva.rs` (`reglage_change`, `Ecarts::acknowledgeable`) et `errors.rs`. Axes non exercés : pas de compilation, pas de test. Statut inchangé.
- 2026-12-09 — **Validation ciblée C-0-20 (3)** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de l'orchestrateur `22f64e48b`. **Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW.** LOW remédiés : la formule d'en-tête de C-3a-6 (« le refus sans accusé possible et `acknowledgeable: false` n'existent plus »), redevenue fausse depuis C-0-20, corrigée et marquée ; deux formules de la règle d'AC-10 (« `acknowledgeable` est toujours `true` », test (iii) « `acknowledgeable: true` »), non marquées, annotées « amendé par C-0-20 » (la règle vivante restait écrite plus bas, sans renvoi). Vérifié sans écart : la clé `error-vat-return-stale-settings-changed` (fr-CH, de, it, en) et le cas `settings_changed` contre `depots_tva.rs` et `errors.rs` ; grep des formules périmées (`toujours accusable`, `toujours possible`, `toujours \`true\``, `même case, même bouton`, `acknowledgeable: true`, `n'est pas lu`, `accusable`) dans les cinq fiches : les copies restantes sont des historiques datés ou portent la marque. Axes non exercés : pas de compilation, pas de test. Statut inchangé.
- 2026-12-09 — **Validation ciblée C-0-20 (4)** (passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de l'orchestrateur `40fd02d43`. **Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW.** LOW remédié : le test (iii) de l'AC-10 (« avec accusé, `200` », année supprimée « accusable ») et trois formules de la règle (« ne rendent jamais le décompte inaccusable », « tout écart — réglage changé ou disparu compris — se dépose », « seuls refus de certitude ») restaient non marquées à côté de l'encadré « Amendé par C-0-20 » ; marquées « amendé par C-0-20 » sans réécriture. Vérifié sans écart : la locale du `message` (instance, `init_error_i18n`, `main.rs:360`, `errors.rs:28` et `:81`), `settings_changed` et `acknowledgeable()` contre `depots_tva.rs`, la clé `error-vat-return-stale-settings-changed` des quatre locales, le grep des formules périmées dans les cinq fiches. Axes non exercés : aucune compilation ni test (consigne).
