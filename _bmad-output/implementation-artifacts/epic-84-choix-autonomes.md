# Epic 84 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; un numéro en double se renumérote).
Les choix ci-dessous ne changent pas le comportement du produit tel que la conception le décrit ; les questions
produit sont écrites à part, et le développement suit la proposition de la conception en attendant.

## Choix

- **C-0-1** (kickoff, 2026-12-07) — La tête de `epic/82-saisie-recodage` (`828a010ad`, `ready-for-release` ; elle
  contient l'Epic 81, la partie « gels » de l'Epic 88 et `main` v0.25.1) est fusionnée dans `epic/tva-4-depots` au
  kickoff. Motif : le gel des décomptes se branche sur `edit_permission` de l'Epic 88 (variante inerte
  `Gel::VatReturnFiled`), et doit refuser aussi les gestes de l'Epic 82 (`PATCH …/line-attributes`, recodage) ;
  l'Epic 83 prévoit la même fusion à sa fin. Alternatives : fusionner l'Epic 88 seul (23 fichiers en conflit contre
  12, et sans les gestes de l'Epic 82) ; attendre la branche de release (le gel ne se testerait pas). Réversible :
  non (fusion), sans effet sur le produit : les quatre epics sortent ensemble ou dans cet ordre.
- **C-0-2** (kickoff) — **Une seule migration** pour les trois tables (`vat_returns`, `vat_return_lines`,
  `vat_return_documents`), dans 84-1, au lieu de deux (conception § 9.1 : TVA-4.1 et TVA-4.2). Motif : principe 7 de
  la conception (toutes les valeurs déclarées dès la première migration) ; un seul squash, un seul `sha384`, une
  seule ligne d'audit ; les pièces arrivent dans la même release. Alternative : seconde migration en 84-6a.
  Réversible : avant la fusion de 84-1 seulement (P8).
- **C-0-3** (kickoff) — **Comptabiliser et payer** (conception TVA-4.3, #397) reste hors de l'epic : le périmètre
  transmis couvre le stockage, le gel, les correctifs et les pièces, en dix stories au plus. `settlement_entry_id`
  est déclaré par la migration ; la story suit dans un epic à part. Les pièces s'affichent à l'écran du décompte en
  attendant l'écriture de décompte. Proposé au mainteneur dans le message de début.
- **C-0-4** (kickoff) — Le numéro de version d'un décompte (conception : `version`) s'appelle **`revision`** ;
  `version` reste le verrou optimiste, comme partout dans Kesh. Réversible avant la migration.
- **C-0-5** (kickoff) — Les pièces ont leur **table propre** (`vat_return_documents`, conception § 6.2), rangées dans
  le dossier des documents avec leur `sha256` et emportées par le `.keshbackup` comme les documents fournisseur et les
  PDF figés : le modèle de pièces justificatives de l'Epic 41 (#235) n'est livré nulle part (ni `main` v0.25.1 ni une
  branche connue), et Kesh n'a aucune table de pièces jointes (`kesh-report/src/documents.rs`). Quand l'Epic 41
  livrera le sien, les pièces s'y rattacheront (justificatifs de l'écriture de décompte). Question Q-0-1.
- **C-0-6** (kickoff) — **Dix stories**, solde compris (84-1, 84-2, 84-3a, 84-3b, 84-4a, 84-4b, 84-5, 84-6a, 84-6b,
  84-7), découpage préventif fait au kickoff (serveur, puis écran) ; aucune fiche ne se découpe davantage sans accord
  de l'orchestrateur.
- **C-0-7** (kickoff) — Les correctifs empruntent les deux voies de la conception, sans geste nouveau pour la
  première : une **écriture correctrice datée d'une période ouverte** (contre-passation ou écriture neuve) entre dans
  le décompte de cette période ; une **erreur à corriger dans sa période** passe par la réouverture et le décompte
  rectificatif (84-4a) ; à la clôture, par la concordance annuelle (84-5).

- **C-0-8** (orchestrateur, après les fiches de la vague 1) — **Ordre unique des verrous** de tout geste qui change
  le statut d'un décompte (brouillon, dépôt, suppression, réouverture, rectificatif, concordance) : 1) ligne
  `companies` de la société (`FOR UPDATE`, sentinelle existante) ; 2) ligne `vat_years (company_id, year)` ; 3) les
  lignes `vat_returns` visées ; 4) s'il le faut, les exercices puis les écritures. *(Annoté à la validation P1 de 84-2 : la création d'une écriture ne prend pas la sentinelle de société ; les
  écrivains du journal lisent les faits du gel par une lecture verrouillante des lignes `vat_returns` aux statuts
  `draft`, `filed` et `reopened` — le statut `filed` filtré en Rust —, si bien qu'ils attendent un dépôt en cours ;
  ils ne prennent pas la sentinelle et passent sous `retry_on_deadlock`.)* Remplace les ordres divergents
  des premières fiches (C-1-13, C-2-11, C-3a-11, C-4a-4). Motif : un seul ordre, aucun cycle.
- **C-0-9** (orchestrateur) — `amount_due` reste **NULL** au dépôt et ne s'écrit qu'à la confirmation de l'utilisateur
  (`PUT …/payment`, 84-6a) ; le montant calculé par Kesh vit dans l'instantané (chiffres 500/510). Remplace C-3a-8.
  Motif : la conception fait confirmer le montant par l'utilisateur.
- **C-0-10** (orchestrateur) — Introuvable ou d'une autre société : `404 VAT_RETURN_NOT_FOUND` (code dédié, comme
  les autres ressources de Kesh qui en ont un) — à vérifier au code ; si Kesh rend partout `404 NOT_FOUND`, garder
  celui-là. Aligne 84-3a (C-3a-15) et 84-6a.

- **C-0-11** (orchestrateur, sur le signal de découpage de la validation P1 de 84-6a) — La **référence RF, le montant
  confirmé et leur proposition par la lecture du PDF du portail** (`PUT …/payment`, contrôle ISO 11649, lecture du
  texte du PDF) sortent de 84-6a et de 84-6b et rejoignent la story « Comptabiliser et payer » (#397, hors epic,
  C-0-3), qui en a l'usage (paiement proposé par la référence RF au rapprochement). 84-6a garde les pièces et la
  sauvegarde, 84-6b leur écran. Les colonnes `rf_reference` et `amount_due` restent déclarées par la migration,
  NULL. Motif : 84-6a touchait plus de cinq modules ; la découper portait l'epic à onze stories, au-delà de la borne
  de dix. Les PDF du portail (quittance, bulletin de versement) restent conservés comme pièces. Question Q-0-3.

- **C-0-12** (orchestrateur, question soulevée par la validation P1 de 84-4a) — Une **concordance annuelle déposée ne
  ferme pas** la réouverture d'une période de l'année : une erreur trouvée après elle se corrige par le décompte
  rectificatif de sa période jusqu'à la prescription (conception § 4, ligne « Erreur plus ancienne » ; art. 72 al. 2
  LTVA), avec un **avertissement** qui le dit. Ce qui ne se corrige plus, c'est la concordance elle-même (aucun
  rectificatif d'un `annual`, aucune seconde concordance déposée pour l'année). Le gel tenu par une concordance
  porte sur ses propres lignes comptées et se lève comme les autres par la réouverture de la période concernée.
  Remplace tout refus de réouverture « après concordance » des premières fiches. Question Q-0-4.

- **C-0-13** (orchestrateur, validations P1 de 84-2 et 84-3a, fiche 84-5) — **Ordre des verrous précisé** (complète
  C-0-8) : société → `vat_years (company_id, year)` → exercices qui chevauchent la période (`FOR UPDATE`, par
  `start_date`) → lignes `vat_returns` → écritures. Les écrivains du journal prennent l'exercice puis lisent
  `vat_returns` en lecture verrouillante : sous-suite du même ordre, sans cycle ; c'est le verrou des exercices qui
  sérialise un dépôt avec eux.
- **C-0-14** (orchestrateur, écart entre 84-4a D-4 et 84-5) — La concordance annuelle **admet une période rouverte
  sans rectificatif** (conception § 4 : corrections datées dans leur période, seul le delta se dépose) et refuse
  seulement s'il existe un brouillon en attente pour une période de l'année. 84-4a ne refuse pas la concordance
  pendant une réouverture. Au dépôt de la concordance, 84-5 dit ce que deviennent les périodes de l'année encore
  rouvertes, de sorte qu'un rectificatif ultérieur ne compte pas deux fois ce que la concordance a déjà déclaré.

- **C-0-15** (orchestrateur, Q-3b-5) — « J'ai déposé ce décompte » **enregistre un fait** : un brouillon dont le XML a
  été envoyé au portail se dépose toujours sur son instantané, **avec accusé**, même si le grand livre ou le réglage
  de l'année a changé depuis ; Kesh avertit qu'un rectificatif sera probablement nécessaire (et l'écrit à l'audit).
  Seul un refus de certitude demeure : version optimiste périmée, décompte qui n'est plus un brouillon, période déjà
  déposée. Remplace le refus « sans accusé possible si le réglage a changé » de 84-3a (C-3a-6, Q-3a-4) ; la
  concordance annuelle suit la même règle (84-5 C-5-8 à revoir).

- **C-0-16** (orchestrateur, impasse relevée par la validation P2 de 84-5) — **Au dépôt de la concordance annuelle,
  les versions de l'année encore `reopened` repassent `filed`** dans la même transaction (audit : leurs corrections
  sont déclarées par la concordance ; `reopened_at` et `reopen_reason` restent jusqu'à une éventuelle réouverture suivante, qui les remplace — l'audit `vat_return.reopened` de celle-ci consigne l'instant et le motif remplacés ; annoté après la validation P4 de 84-1). La période est
  alors regelée, comme après un rectificatif. Une erreur trouvée ensuite se corrige en la rouvrant de nouveau
  (C-0-12) : `reopened_at > filed_at` de la concordance, donc le gel par date de la concordance ne s'applique pas à
  elle (règle de 84-2), et son rectificatif est signalé comme pouvant recouper ce que la concordance a déclaré. Aucune
  période ne reste donc murée. Remplace C-5-15 et C-5-16 de 84-5 sur ce point. C'est une transition `reopened →
  filed` de plus, à déclarer dans 84-1 (transitions gardées) et à inventorier au registre des écritures sur un
  décompte déposé (C-1-18).

### Choix des fiches (reportés par union, tels qu'ils sont dans les fiches au 2026-12-07)

**84-1 — schéma et persistance** (`84-1-schema-persistance.md`)

- **C-1-1** (84-1) — `vat_return_lines` : une ligne par (ligne d'écriture comptée, chiffre, taux), `amount` = part impôt,
  `base_amount` = part base, ligne `form_box NULL` pour une ligne comptée sans contribution ; colonnes ajoutées aux noms
  partagés : `entry_number`, `line_amount`, `rate_category`. Motif : l'instantané doit reproduire chaque chiffre et les
  lignes gelées. Réversible avant la fusion (P8).
- **C-1-2** (84-1) — Aucune clé étrangère des lignes vers `journal_entries`, `journal_entry_lines`, `accounts`,
  `vat_codes` : instantané par valeur, une écriture supprimée après réouverture ne doit pas être bloquée par une version
  `superseded`. Alternative écartée : FK `RESTRICT`.
- **C-1-3** (84-1) — Unicité par colonne générée `current_slot` et clé `(company_id, year, period, current_slot)` sans
  `kind` : garde en base plutôt que sous verrou seul.
- **C-1-4** (84-1) — `CHECK` croisés lâches (pas de `filed ⇒ reopen_* NULL`, pas de `correction ⇒ supersedes_id NOT NULL`) :
  les cas hors Kesh ou l'annulation d'une réouverture ne demanderont pas d'élargir une contrainte (breaking).
- **C-1-5** (84-1) — Formats persistés propres (`InstantaneDecompte`, `LigneInstantanee`, clé `format`), découplés de la
  sérialisation d'API de `FormulaireTva` ; conversion retour vers `FormulaireTva` pour un seul chemin XML.
- **C-1-6** (84-1) — `period_start`/`period_end` = bornes calendaires (les bornes assujetties restent dans le JSON) : le
  gel couvre toute la période.
- **C-1-7** (84-1) — Entités suffixées `Record` (`kesh_vat::model::VatReturn` existe déjà).
- **C-1-8** (84-1) — `amount_due` reste NULL jusqu'à la confirmation, hors de l'epic (C-0-9, C-0-11) ; le solde calculé
  vit dans `figures.totals`.
- **C-1-9** (84-1) — FK `RESTRICT` (non `CASCADE`) des lignes vers `vat_returns` ; `delete_draft_in_tx` supprime les
  lignes explicitement : aucune suppression en cascade d'un décompte.
- **C-1-10** (84-1) — `account_number` et `vat_code` en `VARCHAR(32)` : une largeur future des tables sources ne tronquera
  pas l'instantané.
- **C-1-11** (84-1) — `UNIQUE (vat_return_id, sha256)` sur les pièces : même pièce deux fois au même décompte = doublon ;
  à deux décomptes, permis.
- **C-1-12** (84-1) — Codes neufs `VAT_RETURN_DRAFT_EXISTS`, `VAT_RETURN_PERIOD_MISMATCH`, `VAT_RETURN_KIND_MISMATCH`,
  `VAT_RETURN_REOPEN_REASON_REQUIRED` pour les refus hors des noms partagés (exposition HTTP en 84-3a / 84-4a) ; la
  correction d'une version non rouverte rend `VAT_RETURN_NOT_CORRECTABLE` (84-4a).
- **C-1-13** (84-1) — *Remplacé par C-0-8, précisé par C-0-13.* Première rédaction : `vat_returns` puis écritures comptées
  (cycle avec le `PUT` rejoué par `retry_on_deadlock`).
- **C-1-14** (84-1) — Horodatages des transitions (`created_at`, `filed_at`, `reopened_at`) passés par l'appelant (horloge
  injectable), sans repli sur `CURRENT_TIMESTAMP(3)`.
- **C-1-15** (84-1) — Les trois tables sont exportées en CSV (souveraineté, conservation) ; les fichiers des pièces
  restent dans la seule sauvegarde.
- **C-1-16** (84-1) — Année « déposée » pour `VAT_YEAR_FILED` : un décompte ayant `filed_at` (déposé, rouvert ou remplacé,
  concordance comprise).
- **C-1-17** (84-1, validation P1) — Refus typés `RefusDecompte` portés par `DbError::VatReturnRefused` et un bras du
  mappeur de l'API (`409`, code et `details` de base) ; ordre des refus de création fixé (genre, déjà déposé, non
  corrigeable, période, brouillon existant). Motif : `IllegalStateTransition(String)` est « log-only ».
- **C-1-18** (84-1, validation P1) — Inventaire clos des écritures d'une ligne non brouillon : transitions, puis
  `rf_reference`, `amount_due`, `settlement_entry_id` (hors epic) ; rien d'autre. Complété par C-0-16 : troisième
  transition `reopened → filed` (`mark_reopened_refiled_in_tx`).
- **C-1-19** (84-1, validation P1) — Les lectures des faits du gel sont écrites par 84-2 dans le module de 84-1 ; 84-1
  livre les index et la constante de statut (DRY : une requête, `Lecture` verrouillante ou conseil).
- **C-1-20** (84-1, validation P1) — Pas de remplacement d'instantané en place (`replace_draft_snapshot_in_tx` retiré) :
  84-3a et 84-4a recalculent en supprimant puis recréant le brouillon.
- **C-1-21** (84-1, validation P1) — L'en-tête figé du XML (`EnteteFige`) est stocké dans l'instantané (`header`), calculé
  par 84-3a : seule place possible (aucune colonne), pour un XML déterministe.
- **C-1-22** (84-1, validation P1, ordre précisé par C-0-13) — Le dépôt prend lui-même les verrous de C-0-8 (sentinelle,
  `vat_years`, exercices au dépôt, versions de la période, écritures comptées) et localise `(year, period)` d'un `id` par
  lecture verrouillante après la sentinelle ; un seul ordre, tenu en un seul endroit.
- **C-1-23** (84-1, validation P1) — La sauvegarde lit les fichiers des pièces dès cette story (`read_referenced_files`,
  `ParsedBackup::referenced_files`, garde de l'inventaire clos) ; 84-6a l'accepte (AC-18).
- **C-1-24** (84-1, développement) — `RefusDecompte::NonCorrigeable { status, kind, revision }` porte des `Option` :
  une correction sans version remplacée (`supersedes_id` absent) n'a ni statut, ni genre, ni révision à dire ; le
  bras générique rend alors `details` à `null`. Les noms de la table des interfaces sont tenus ; 84-4a, qui part
  toujours d'une version rouverte, lit `Some(…)`. Réversible avant la fusion.
- **C-1-25** (84-1, développement) — `formulaire_de_l_instantane` est **infaillible** : les codes d'avertissement (et
  toutes les énumérations de l'instantané) sont contrôlés à la **lecture** de l'instantané
  (`InstantaneDecompte::depuis_json`, `VatReturnRecord::instantane`), un code inconnu y est une erreur
  (`ErreurInstantane::Lecture`, `DbError::Invariant`), jamais un défaut. `CodeAvertissementFormulaire` a désormais un
  `FromStr` (Epic 83) : il est employé, `vat_form.rs` n'est pas modifié.
- **C-1-26** (84-1, développement) — Les trois appels de `year_has_filed_period` des routes des réglages passent à la
  forme sur connexion `year_has_filed_period_on` (C-3-31, préventif : le corps lit désormais la base).
- **C-1-27** (84-1, développement) — Gardes d'inventaire de `journal_entries_modification.rs` : la clé
  `vat_returns.settlement_entry_id` est triée comme « déclarée, jamais écrite dans l'Epic 84 » (C-0-3) ; la story
  « Comptabiliser et payer » devra la classer dans `DocumentKind` / `document_owners` quand elle l'écrira. Les
  colonnes `vat_return_lines.journal_entry_id` / `journal_entry_line_id` sont déclarées sans clé (instantané par
  valeur, C-1-2 ; le gel est de 84-2). La sauvegarde ne lit `vat_return_documents` que si la table est à
  l'inventaire lu (sauvegarde d'avant mise à jour d'une base antérieure).

**84-2 — gel des décomptes déposés** (`84-2-gel-decomptes-deposes.md`)

- **C-2-1** (84-2) — Deux variantes, `VatReturnFrozen` (rang 2) et `VatPeriodFiled` (rang 3), plutôt qu'une à deux sens :
  fait et refus HTTP différents ; le compté parle avant la période. Réversible avant la release.
- **C-2-2** (84-2) — `VatPeriodFiled` porte `lignes_codees` ; la règle « une écriture sans ligne codée reste permise »
  vit dans la table, l'écran prédit juste le refus du recodage d'une écriture sans code.
- **C-2-3** (84-2) — Un `PUT` qui ne change que journal, libellé ou comptes analytiques d'une écriture comptée est permis
  (`OtherAttributes`) ; le gel se lit par `journal_entry_id`. Question Q-2-1.
- **C-2-4** (84-2) — `update_gesture` distingue `VatAttributes` par `vat_columns_match`, sans changer `classify_update`
  (DRY).
- **C-2-5** (84-2) — `GelFacts.vat_returns_filed` change de type (`FiledVatReturn`), `vat_returns_counting` s'ajoute,
  `vat_periods_reopened` porte `reopened_at` (Q-2-5) : deux faits qui ne se lisent pas pareil.
- **C-2-6** (84-2) — Aucun motif neuf de `modificationBlockedBy` : *Modifier* reste offert, `editPermission` dit ce qui est
  figé.
- **C-2-7** (84-2) — « Ligne codée » = `vat_code_id` présent (`vat.is_some()`), prédicat de `controle_tva_requis` ; la
  contre-passation est jugée comme toute création.
- **C-2-8** (84-2) — Tous les genres de décompte déposé gèlent de même, concordance comprise, sauf elle sur les dates
  d'une période rouverte après elle (Q-2-5).
- **C-2-9** (84-2) — Taux : refus quand le changement déplace le taux résolu à la date d'une ligne comptée ; libellé
  permis. Question Q-2-2.
- **C-2-10** (84-2) — Le contrôle des taux vit dans les trois fonctions du dépôt (comme la garde de juridiction), si bien
  que l'installation du jeu suisse en hérite.
- **C-2-11** (84-2, réécrit en P1, annoté en P2 et à l'harmonisation) — Concurrence : lecture verrouillante des faits chez
  les écrivains (statuts `draft`, `filed`, `reopened`, filtre `filed` en Rust), alignée sur C-0-8 / C-0-13 ; le « rang 3 »
  d'origine est le rang 4 de la numérotation unique.
- **C-2-12** (84-2) — Clé d'écran réservée renommée (`…-vat-return-frozen`) ; neuf clés s'ajoutent dans les quatre
  locales (trois serveur, quatre de lots, deux d'écran).
- **C-2-13** (84-2) — `label` `None`, dates dans `details` ; l'écran les met en forme suisse.
- **C-2-14** (84-2) — Lots : constructeur partagé `vat_freeze_failed_proposal` et variante de `GroupRefusal` au dernier
  rang, patron de 88-1b.
- **C-2-15** (84-2) — Aucune spec E2E neuve (pas de route de dépôt avant 84-3a) ; les tests HTTP Rust couvrent la
  frontière, l'E2E vient avec 84-3b.
- **C-2-16** (84-2) — L'inventaire clos des écrivains reçoit un statut de TVA par entrée plutôt qu'un second test : un
  seul registre pour les deux gels.
- **C-2-17** (84-2, validation P2) — Les lectures du gel sont écrites par 84-2 dans le module de 84-1 : une fonction de
  faits à trois listes (deux requêtes SQL au plus) et un retour de la première ligne comptée ; 84-1 les a retirées.
- **C-2-18** (84-2, validation P2) — Gels de même rang : décomptes de période d'abord, concordance en dernier ;
  réaffectation analytique et exposition lisent les faits de TVA comme les autres lectrices (pas de paramètre « sans TVA »).

**84-3a — dépôt, serveur** (`84-3a-depot-serveur.md`)

- **C-3a-1** (84-3a) — Le brouillon fige tout ce qui fait le XML (formulaire et en-tête : UID, nom, instant de génération
  de l'horloge, version du binaire, texte 280) : XML déterministe, `xml_sha256` = celui du fichier téléchargé.
- **C-3a-2** (84-3a) — Un brouillon ne naît que s'il produit un XML : `409 VAT_XML_FORM_NOT_FILEABLE`, `422
  VAT_XML_REJECTED` à la création (certitude : non déposable par fichier).
- **C-3a-3** (84-3a) — Période non finie refusée à la création et au dépôt (`409 VAT_RETURN_PERIOD_NOT_ENDED`, code neuf) ;
  jugée par `form.period.provisional` ; l'aperçu du formulaire reste servi. Q-3a-1.
- **C-3a-4** (84-3a) — Un seul brouillon par période : `409 VAT_RETURN_DRAFT_EXISTS` avec `details.existingId` ; pour
  recalculer, supprimer puis recréer.
- **C-3a-5** (84-3a) — `POST /` ne crée que `kind = initial` (défaut) ; `correction` et `annual` → `400 VALIDATION_ERROR`
  (84-4a, 84-5 élargissent) ; période avec version déposée → `409 VAT_RETURN_ALREADY_FILED`.
- **C-3a-6** (84-3a) — *Remplacé par C-0-15 (arbitrage A5).* Règle vivante : tout écart rend `409 VAT_RETURN_STALE`
  `acknowledgeable: true` ; avec `acknowledgeStale: true` le dépôt se fait sur l'instantané, `staleAcknowledged: true`,
  audit `stale_acknowledged`/`stale` ; seuls refus de certitude : version périmée, plus un brouillon, période déjà déposée.
- **C-3a-7** (84-3a) — `filed_at` = instant du geste (horloge de l'application), non une date saisie ; la quittance du
  portail dit quand. Réversible.
- **C-3a-8** (84-3a) — *Remplacé par C-0-9, précisé par C-0-11.* `amount_due` reste NULL dans tout l'epic ; montant calculé
  rendu à part (`computedAmountDue`, C-3a-18).
- **C-3a-9** (84-3a) — `roundPayableTo5ct` facultatif à la création, défaut le réglage de l'année ; appliqué au formulaire
  avant conversion par `avec_arrondi` (`arrondir_solde`), même fonction au recalcul du dépôt : l'arrondi n'est jamais une
  cause de péremption.
- **C-3a-10** (84-3a) — `businessReferenceId` du XML = `kesh-<from>_<till>-<type>-<id>` (≤ 48 caractères), calculé non
  stocké ; `typeOfSubmission` par `kind` (1, 2, 3), `match` exhaustif sans joker.
- **C-3a-11** (84-3a, récrit en P1/P2, annoté à l'harmonisation) — Sérialisation selon l'ordre unique C-0-8 / C-0-13
  (rangs 1 à 5), tenue par les fonctions de 84-1 ; `retry_app_on_deadlock` en défense seulement ; bornes de la période lues
  avant la transaction.
- **C-3a-12** (84-3a) — Lectures par un service (`services/depots_tva.rs`, fonctions pures comprises), écritures au
  handler (`routes/vat_returns.rs`) : règle R4 des services.
- **C-3a-13** (84-3a) — Le téléchargement du XML d'un dépôt est tracé (`report.exported`, `details_json` complet) après un
  rendu réussi ; les lectures `GET` ne tracent pas.
- **C-3a-14** (84-3a) — `year` obligatoire à `GET /` (`400 VALIDATION_ERROR` sinon) : la réponse porte le statut de dépôt
  de chaque période de l'année.
- **C-3a-15** (84-3a, récrit en P1, C-0-10) — Introuvable ou d'une autre société : `404 VAT_RETURN_NOT_FOUND`
  (`details: { vatReturnId }`), code dédié comme les autres ressources de Kesh.
- **C-3a-16** (84-3a) — La suppression d'un brouillon est physique (ligne et lignes d'instantané) ; l'audit
  `vat_return.draft_deleted` garde l'essentiel ; verrou optimiste par corps `{ version }`.
- **C-3a-17** (84-3a) — Le XML d'un dépôt relu après mise à jour du binaire est régénéré depuis l'instantané ; le compte
  rendu porte `matchesFiledSha256` ; la pièce `xml_sent` reste la preuve. Q-3a-2.
- **C-3a-18** (84-3a, validation P1) — Le montant calculé se rend à part (`montant_calcule` = `totals.payableRounded` de
  l'instantané, `computedAmountDue`, audit `computed_amount_due`) ; `amount_due` reste celui que l'utilisateur confirme.
- **C-3a-19** (84-3a, validation P1, complétée par A3) — Une seule fonction construit un brouillon (`creer_brouillon_in_tx`),
  appuyée sur `enregistrer_brouillon_in_tx` et `entete_fige_de_la_societe` que 84-5 réemploie pour la concordance.
- **C-3a-20** (84-3a, validation P1) — L'en-tête figé vit dans l'instantané (`header`, structure `EnteteFige` de 84-1) ;
  `generationTime` en secondes Unix UTC, `created_at` jamais lu pour le XML.
- **C-3a-21** (84-3a, validation P2) — Précisions : libellés d'auteur = `username` lu par `find_by_id_in_company`, `null` si
  disparu, sans jointure neuve ; `period` hors `1..=12` → `400` ; une `ErreurInstantane` est un invariant rompu
  (`AppError::Internal`).
- **C-3a-22** (84-3a, validation P3) — L'en-tête figé se calcule à partir d'un jour et d'un texte, non de la seule
  horloge : `entete_fige_de_la_societe(tx, acces, horloge, jour, texte_280)` ; l'UID est celui de l'inscription suisse
  couvrant `jour` (`None` : `AppError::Internal` à la création, écart accusable au dépôt). 84-5 donne le dernier jour de
  l'année et le texte du 280 du delta (C-5-20). Alternatives écartées : recevoir le formulaire ; trois fonctions.
  Réversible.
- **C-3a-23** (84-3a, développement) — `delta_entre_instantanes` et `DeltaDecompte` (84-4a AC-11, C-4a-13) sont
  **livrés par 84-3a** dans `kesh-core/src/accounting/vat_returns.rs`, à la forme que fixe la fiche 84-4a (figures dans
  l'ordre de `CHIFFRES_DU_FORMULAIRE` puis croissant, `suppliesPerRate`/`acquisitions` par `(box, category, rate)`,
  six totaux, aucun `amountDue`), avec ses tests : le brouillon périmé en a besoin avant 84-4a. 84-4a la réemploie au
  lieu de l'écrire (reprise croisée). Alternative écartée : une comparaison propre à 84-3a (contraire à « une seule
  fonction de delta »). Réversible.
- **C-3a-24** (84-3a, développement) — Les lignes du brouillon périmé se comparent par **(écriture, rang de la ligne
  parmi ses lignes comptées)**, toutes valeurs comprises sauf l'identifiant de ligne : un `PUT` réécrit les lignes sous
  des identifiants neufs (`journal_entry_line_id` est informatif, 84-1), et ne compte donc pas comme « ajoutée +
  retirée ». Forme de `details` : `linesAdded`, `linesRemoved`, `linesChanged` (nombres de lignes d'écriture) et
  `lineIds: { added, removed, changed }` (au plus vingt identifiants chacun) ; `rates[]` porte `list`
  (`suppliesPerRate`/`acquisitions`) ; `reason` = `{ code, reason? }`. Une écriture dont deux lignes codées changent
  compte deux lignes modifiées. Réversible.
- **C-3a-25** (84-3a, développement) — `vat_xml::Entete` gagne `product_version` (83-5b y met `VERSION_DU_PRODUIT`,
  le dépôt la version figée) et la production du XML est extraite en `vat_xml::produire_xml` (pure) ; le compte rendu
  enveloppé passe par `valeur_de_l_en_tete_de` (mêmes bornes). Comportement de 83-5b inchangé. La trace du XML d'un
  dépôt est une **sœur** de celle de 83-5b (`tracer_export_xml_depot_tva`), l'insertion commune
  (`inserer_export_xml`) ; ligne 25 de `TABLE_DES_TRACES` (service `DepotTva`, hors de `SERVICES` : jamais servi au
  MCP).
- **C-3a-26** (84-3a, développement) — `VAT_RETURN_NOT_CORRECTABLE` est déclaré ici (`AppError::VatReturnNotCorrectable`,
  clé `error-vat-return-not-correctable`, quatre locales) pour le démêlage du dépôt (AC-14) ; 84-4a le réemploie à la
  création d'un rectificatif.
- **C-3a-27** (84-3a, revue de code P1, application de C-0-20) — Le refus de certitude d'un réglage changé ou disparu
  garde le code `VAT_RETURN_STALE` et la forme des écarts ; `reason` y vaut l'objet `{ "code": "settings_changed" }`
  (même forme que les autres raisons, `{ code, reason? }`), `acknowledgeable: false`, message propre
  (`error-vat-return-stale-settings-changed`, quatre locales). `Ecarts::acknowledgeable()` en est la seule règle.
  Alternative écartée : `reason` en chaîne nue (deux formes pour un même champ). Réversible.
- **C-3a-28** (84-3a, revue de code P1, L1) — L'appariement des lignes du brouillon périmé (C-3a-24) passe d'abord par
  l'identifiant de ligne resté le même, puis, pour les lignes restantes de chaque écriture, par leur rang : une ligne
  retirée d'une écriture qui en garde d'autres est « retirée » sous son propre identifiant.

**84-3b — dépôt, écran** (`84-3b-depot-ecran.md`)

- **C-3b-1** (84-3b) — Dossier propre `lib/features/vat-returns/`, branché sur l'écran du décompte par une seule balise
  `VatFilingSection` (liste lue une fois) ; clés `vat-returns-*`.
- **C-3b-2** (84-3b) — Statuts dans une vue d'ensemble des périodes de l'année, non dans les options du sélecteur de 83-2b,
  qui reste tel quel.
- **C-3b-3** (84-3b) — Panneau rendu hors de la branche « formulaire servi » : un décompte déposé reste lisible si le
  formulaire n'est plus servi.
- **C-3b-4** (84-3b) — Chiffres d'un dépôt rendus par `VatFormFigures.svelte` extrait du formulaire (propriété
  `interactive`), sans changement de comportement ; `VatReturnFiledView.svelte` livrée ici (A4).
- **C-3b-5** (84-3b) — Panneau d'un brouillon générique sur `kind` ; deux repères laissés à 84-4b et 84-6b.
- **C-3b-6** (84-3b) — Brouillon périmé découvert au geste « J'ai déposé » : dialogue sans accusé puis état « périmé » avec
  case d'accusé toujours offerte (C-0-15) ; `acknowledgeable` non lu par l'écran.
- **C-3b-7** (84-3b) — Verrou de période proposé une seule fois, juste après le dépôt (`booksLock.canAdvance`), sans
  recalcul côté client.
- **C-3b-8** (84-3b) — Libellés de statut par un `switch` littéral, sans clé composée (aucun site de gabarit neuf).
- **C-3b-9** (84-3b) — *Préparer le dépôt* désactivé avec sa raison, le serveur reste juge ; ses refus s'affichent par leur
  message traduit et relisent la liste.
- **C-3b-10** (84-3b) — Arrondi du brouillon = celui de l'année, aucune case à l'écran (`roundPayableTo5ct` non envoyé).
- **C-3b-11** (84-3b) — Auteur lu par un libellé rendu par le serveur (`filedByLabel`), jamais par la liste des utilisateurs
  (fermée au Lecteur).
- **C-3b-12** (84-3b) — Spec E2E neuve `vat-returns.spec.ts` (elle dépose, donc gèle), aides partagées avec
  `vat-form.spec.ts`.
- **C-3b-13** (84-3b, validation P5) — 84-3b livre `vatReturnNoticeLabel` réduit au repli (aucun cas de code, phrase
  générique `vat-returns-notice-unknown`, `console.warn`) et `VAT_RETURN_NOTICE_CODES` vide ; 84-4b ajoute ses cinq cas
  et 84-5 le sien (A-7), sans récrire la fonction. Réversible.
- **C-3b-14** (84-3b, validation P6) — `shortHash` (douze premiers caractères suivis de « … », l'empreinte entière en
  `title`) est livrée par 84-3b dans `vat-returns-labels.ts`, avec son test Vitest ; 84-6b la réemploie (C-6b-5).

**84-4a — rectificatif, serveur** (`84-4a-rectificatif-serveur.md`)

- **C-4a-1** (84-4a) — Corps `{ version, motif }` (mot de toutes les levées de Kesh), colonne `reopen_reason`. Réversible
  avant publication.
- **C-4a-2** (84-4a) — Code neuf `VAT_RETURN_NOT_CORRECTABLE` (raison unique `not_reopened`) ; le brouillon déjà présent
  réemploie `VAT_RETURN_DRAFT_EXISTS`.
- **C-4a-3** (84-4a) — Delta calculé à la lecture, non stocké (instantanés immuables, aucune divergence).
- **C-4a-4** (84-4a) — *Remplacé par C-0-8 précisé par C-0-13* (la version d'origine prenait `vat_years` en premier).
- **C-4a-5** (84-4a) — Rectificatif réservé à `POST /{id}/corrections` ; `POST /` refuse `kind = correction`.
- **C-4a-6** (84-4a) — Brouillon rectificatif supprimé : même `revision` au suivant (révisions déposées sans trou).
- **C-4a-7** (84-4a) — Pas d'action d'audit `vat_return.superseded` : le remplacement s'écrit aux `details` de
  `vat_return.filed` du rectificatif.
- **C-4a-8** (84-4a) — Filtre `period` ajouté à `GET /` pour l'historique plutôt qu'une route `…/history`.
- **C-4a-9** (84-4a) — `notices` à la réouverture (cinq codes en tout, C-4a-12 et C-4a-14) : signaler, jamais bloquer.
- **C-4a-10** (84-4a) — Une seule fonction de delta, dans `kesh-core`, sur deux `InstantaneDecompte` ; 84-3a, 84-4a, 84-5
  la réemploient.
- **C-4a-11** (84-4a) — Classement au registre des routes `SansEcritureAuJournal` pour les deux routes neuves, enveloppées
  quand même.
- **C-4a-12** (84-4a) — Deux notices de prescription exclusives : `PRESCRIPTION_LIKELY` (5 ans) puis
  `PRESCRIPTION_ABSOLUTE` (10 ans, art. 42 al. 6 LTVA), la seconde remplaçant la première.
- **C-4a-13** (84-4a) — Nom partagé du delta `delta_entre_instantanes(precedent, courant) -> DeltaDecompte` dans
  `vat_returns.rs` ; le montant d'un delta se lit dans `totals`.
- **C-4a-14** (84-4a) — Application de C-0-12 : la réouverture n'est jamais refusée pour cause de concordance ; elle donne
  la notice `ANNUAL_RECONCILIATION_FILED` (`annualReturnId` passe aux `params`).
- **C-4a-15** (84-4a, validation P3) — Arrondi du rectificatif = celui de la version rouverte ; le corps de
  `POST /{id}/corrections` n'en porte pas.
- **C-4a-16** (84-4a, validation P4, bornée en P5) — `reopened_at` se lit dans la transaction, après les verrous (C-0-18) ;
  si la concordance de l'année est déjà déposée et que l'instant lu ne lui est pas strictement postérieur,
  `reopened_at = filed_at + 1 ms`. Motif : la borne stricte `reopened_at > filed_at` de 84-2 (Q-2-5). Alternative écartée :
  borne `>=` côté 84-2.
- **C-4a-17** (84-4a, développement) — Chaque notice porte en plus `message`, son texte traduit dans la langue de
  l'installation (clés `vat-return-notice-*`, quatre locales) : `[{ code, params, message }]`, ajout de champ seulement.
  Motif : AC-6 et AC-21 demandent des messages traduits côté serveur ; l'écran (84-4b) peut retraduire par `code`.
  Alternative : `{ code, params }` seul, clés serveur inutilisées ; écartée. Réversible avant publication.
- **C-4a-18** (84-4a, développement) — `declaredDelta` de `ANNUAL_RECONCILIATION_FILED` vaut `[]` tant que 84-5 n'a pas
  écrit `InstantaneDecompte.annual` ; la fonction `notices_d_etat` est le seul site à compléter. Le test « `declaredDelta`
  non vide » (AC-8) passe à 84-5.
- **C-4a-19** (84-4a, développement) — Les tests de bout en bout du rectificatif (`vat_returns_corrections_e2e.rs`) posent
  la concordance annuelle par SQL (84-5 absente) et recopient quatre petits assistants de requête de
  `vat_returns_e2e.rs` plutôt que de les déplacer dans `common/` (84-3a encore en développement : éviter un conflit).
  À regrouper dans `common::tva` à la fusion de l'epic.
- **C-4a-20** (84-4a, développement) — Le motif de la réouverture est contrôlé par la route (clés
  `error-vat-return-reopen-motif-*`) avant la transaction ; `mark_reopened_in_tx` (84-1) le recontrôle en défense.

**84-4b — rectificatif, écran** (`84-4b-rectificatif-ecran.md`)

- **C-4b-1** (84-4b) — Dialogue de réouverture à part, patron `AccountUnfreezeDialog.svelte`, refus en `role="alert"`.
- **C-4b-2** (84-4b) — *Rouvrir* caché (non désactivé) pour le Comptable, avec une phrase « un administrateur doit le
  rouvrir ».
- **C-4b-3** (84-4b) — Delta affiché tel que servi, sans soustraction côté client (une seule source de vérité).
- **C-4b-4** (84-4b) — Lignes du delta toutes rendues, écarts non nuls mis en évidence ; « Aucun écart » si tout est nul.
- **C-4b-5** (84-4b) — La version lue est dans l'adresse (`returnId`, ajouté à `vat-form-url.ts`) : Retour du navigateur,
  lien depuis la fiche d'écriture, partage.
- **C-4b-6** (84-4b) — L'E2E corrige l'écriture par l'API et vérifie à l'écran les effets (cause disparue, delta).
- **C-4b-7** (84-4b) — Préparer le rectificatif n'est jamais automatique après la réouverture (le brouillon fige le grand
  livre) ; l'écran dit de corriger d'abord.
- **C-4b-8** (84-4b, récrit en P2) — Les `notices` ont leurs libellés côté écran par un `switch` littéral
  (`vatReturnNoticeLabel`), car elles portent des liens d'action.
- **C-4b-9** (84-4b) — Le remède du gel de TVA est donné sur la fiche d'écriture et au recodage (lien vers la version
  déposée, deux voies de C-0-7).
- **C-4b-10** (84-4b, récrit en P2) — Auteurs par le libellé du serveur, jamais par la liste des utilisateurs ; libellé nul
  = variante sans nom.
- **C-4b-11** (84-4b) — Paramètre d'adresse `returnId` et non `version` (verrou optimiste, C-0-4).
- **C-4b-12** (84-4b) — Aucun montant confirmé à l'écran : `amount_due` reste NULL dans l'epic ; montant calculé lu dans
  l'instantané.
- **C-4b-13** (84-4b) — *Remplacé par A4* : `VatReturnFiledView.svelte` est livrée par 84-3b ; 84-4b la réemploie sans
  l'extraire.
- **C-4b-14** (84-4b) — *Remplacé par C-0-16.* Règle vivante : l'avertissement du dialogue et la phrase avant *Préparer le
  rectificatif* se déduisent de la présence d'une concordance `filed` dans `returns[]` ; signaux, jamais refus.
- **C-4b-15** (84-4b, développement) — Libellés des totaux de l'écart : impôt dû 399, préalable 479, montant à payer 500
  (510 « avoir » quand le montant courant est négatif), et le montant arrondi sous le même libellé suivi de « (arrondi) ».
  Alternative : un libellé fixe par total ; écartée (un avoir se nomme avoir). Réversible.
- **C-4b-16** (84-4b, développement) — Refus `already_reopened` : le dialogue se ferme et le message du serveur s'affiche
  dans le panneau (tableau de l'AC-10), la période relue « Rouverte » ; l'étape 7 de l'AC-20 (« message dans le
  dialogue ») suit le tableau. Les refus qui gardent le dialogue ouvert : `not_filed`, `superseded` (avec « Ouvrir la
  version déposée ») et toute raison inconnue. Réversible.
- **C-4b-17** (84-4b, développement) — Les notices sont rendues par un composant commun `VatReturnNotices.svelte`
  (phrase, `declaredDelta`, lien), employé aussi par l'étape « après le dépôt » de `VatReturnFileDialog` (DRY ; ses
  `data-testid` gardés). Le verrou envoyé à la réouverture est relu par `GET /{id}` à l'ouverture du dialogue.
- **C-4b-18** (84-4b, développement) — La vue d'une version passée est rendue par la section (`VatFilingSection`), qui
  réemploie `VatReturnFiledView` et `VatReturnDelta` sans composant parallèle ; l'historique se lit lui-même
  (`listVatReturnsOfPeriod`) et se relit à chaque relecture de la section. `/vat?returnId=<id>` seul est résolu par
  `VatFormScreen` (lecture de la version, année et période écrites sans entrée d'historique).

**84-5 — concordance annuelle** (`84-5-concordance-annuelle.md`)

- **C-5-1** (84-5) — Delta = grand livre de l'année − Σ des dernières versions déposées, par la même fonction que le
  formulaire (période 0) et la fonction de delta de 84-4a ; égalité par période contrôlée.
- **C-5-2** (84-5) — L'instantané d'une concordance porte le delta, ses lignes sont les lignes du delta signées : XML par
  le chemin commun, gel voit les écritures corrigées.
- **C-5-3** (84-5) — Période rouverte sans rectificatif admise, base = version rouverte. *Seconde moitié remplacée par
  C-0-16* : la période repasse `filed` au dépôt et est regelée.
- **C-5-4** (84-5) — Code neuf `VAT_ANNUAL_RECONCILIATION_NOT_READY` (`period_not_filed`, `period_draft_pending`,
  `no_difference`) ; période requise sans version déposée = refus. Q-5-2.
- **C-5-5** (84-5) — Delta nul : pas de brouillon (`no_difference`). Q-5-4.
- **C-5-6** (84-5) — 500/510 du delta = delta des impôts non arrondis, arrondi selon le réglage de la concordance.
- **C-5-7** (84-5) — Accusé `acknowledgeIrreversible: true` exigé au dépôt (`409 VAT_ANNUAL_IRREVERSIBLE` sinon, code
  neuf), pour que l'avertissement atteigne aussi les clients de l'API.
- **C-5-8** (84-5, réécrit en P2, C-0-15) — Concordance périmée : accusé toujours possible ; dépôt sur l'instantané avec
  accusé, avertissement « rectificatif probable » et accusé d'irréversibilité en plus.
- **C-5-9** (84-5) — Délais calculés à la lecture depuis les exercices qui chevauchent l'année (le plus proche d'abord ; à
  défaut, fin d'année civile supposée) ; aucun ne bloque.
- **C-5-10** (84-5) — La route XML du grand livre garde le refus du type 3 (`needs_filed_returns`), `details` et message
  renvoyant à la concordance ; ajout seul au contrat.
- **C-5-11** (84-5) — Route de lecture `GET /api/v1/vat-returns/annual-reconciliation?year=` (route statique à côté de
  `{id}`) : la comparaison se lit avant tout brouillon.
- **C-5-12** (84-5) — Année non finie : refus de préparer (`VAT_RETURN_PERIOD_NOT_ENDED` réemployé) ; exercice encore
  ouvert : notice seule (`FISCAL_YEAR_OPEN`).
- **C-5-13** (84-5) — Préparer et déposer une concordance : Comptable et Administrateur ; l'irréversibilité est portée par
  l'accusé, non par un rang. Q-5-3.
- **C-5-14** (84-5, réécrit en P1/P2, annoté) — Gel de la concordance : règle de 84-2 (borne `reopened_at > filed_at`
  gardée par C-0-16) ; cette story n'écrit aucune règle de gel.
- **C-5-15** (84-5) — *Remplacé par C-0-16.* Première rédaction : périodes rouvertes laissées `reopened` au dépôt avec notice
  `PERIOD_REOPENED`. Règle vivante : regel à `filed` au dépôt, `refiled` à l'audit, notice `PERIOD_REOPENED`.
- **C-5-16** (84-5, validation P2) — *Remplacé en partie par C-0-16* : la symétrie « une période `reopened` n'est jamais
  gelée par la concordance » n'est pas retenue ; la borne `reopened_at > filed_at` de 84-2 est gardée.
- **C-5-17** (84-5, validation P3) — Après le dépôt, la lecture de la concordance montre aussi ce qu'elle a déclaré
  (`declared`, `periods[].declaredDelta`, `periods[].changedSinceAnnual`, colonne d'écran *Déclaré par la
  concordance*) ; aucune soustraction (elle supposerait tranchée Q-5-6). Réversible (champs additifs).
- **C-5-18** (84-5, validation P3) — Repli du portail pour le type 3 : le tableau des différences imprimé tient lieu de
  modèle de saisie manuelle (notice `PORTAL_IMPORT_UNCONFIRMED`) ; pas de PDF de la concordance dans cette story ; issue à
  ouvrir par l'orchestrateur si le portail refuse le type 3.
- **C-5-19** (84-5, validation P3, tranché par C-0-17) — La regel s'écrit à l'audit de la concordance seule
  (`refiled_return_ids` dans les `details` de `vat_return.filed`) ; aucune action d'audit neuve ; le détail de la version
  regelée garde `reopenedAt` et `reopenReason` avec `status = filed`.
- **C-5-20** (84-5, validation P4) — En-tête figé de la concordance : `jour` = dernier jour assujetti de l'année ;
  `texte_280` = texte de 83-5b appliqué aux lignes du delta au chiffre 280, `None` si le delta du 280 est nul. Alternative
  écartée : toujours `None`.
- **C-5-21** (84-5, validation P4) — `changedSinceAnnual` : `(returnId, revision)` différent de `annual.basis`, ou
  (`status = reopened` et `reopened_at > annual.filedAt`) ; fonction pure de `vat_annual.rs`.

**84-6a — pièces, serveur** (`84-6a-pieces-serveur.md`)

- **C-6a-1** (84-6a) — Nom de fichier par contenu `{sha256}.{ext}` (primitive `store_document`) : la sauvegarde exige le
  préfixe = empreinte. Réversible : non sans migration de fichiers.
- **C-6a-2** (84-6a) — Borne de 10 Mio en constante (`VAT_DOCUMENT_MAX_BYTES`, `vat_return_documents.rs`), sans variable
  d'environnement neuve.
- **C-6a-3** (84-6a) — Pièces refusées sur un brouillon (`409 VAT_RETURN_NOT_FILED`, code neuf) ; admises sur `filed`,
  `reopened`, `superseded`.
- **C-6a-4** (84-6a) — Aucune route de suppression de pièce (`405`) plutôt qu'un `DELETE` qui rendrait toujours `409`.
- **C-6a-5** (84-6a) — *Retirée par C-0-11* pour `PUT …/payment` ; `POST …/documents` reste ouvert à une clé `read-write`.
- **C-6a-6** (84-6a) — *Retirée par C-0-11* : lecture du texte du PDF par pdfium, suit « Comptabiliser et payer ».
- **C-6a-7** (84-6a) — *Retirée par C-0-11* : `CreditorReference` et proposition de montant ; `kesh-vat` reste sans
  dépendance.
- **C-6a-8** (84-6a) — Fichier écrit avant la transaction : un refus tardif laisse un fichier sans ligne, inoffensif (nom
  par contenu).
- **C-6a-9** (84-6a) — Pièce identique (même décompte, même `sha256`) : réponse idempotente `200 duplicate: true`.
- **C-6a-10** (84-6a) — Lecture des pièces ouverte à tout rôle authentifié et à toute clé ; écriture réservée à Comptable
  et Administrateur.
- **C-6a-11** (84-6a) — *Retirée par C-0-11* : confirmation de paiement.
- **C-6a-12** (84-6a) — Avertissements portés par la réponse et l'audit, jamais en refus ; forme précisée par A6
  (`warnings: [{ code, message, details? }]`, enveloppe `{ document, duplicate, xmlMatchesSnapshot, warnings }`).
- **C-6a-13** (84-6a) — Fichier altéré au téléchargement : `410` comme un fichier absent.
- **C-6a-14** (84-6a, validation P1) — Pas de pièce `xml_sent` posée d'office au dépôt (réponse à Q-3a-3) : seul
  l'utilisateur détient le fichier réellement envoyé.
- **C-6a-15** (84-6a, validation P1) — Doublon reconnu sur `(décompte, sha256)` quel que soit le `kind` : pièce existante
  rendue avec avertissement si le `kind` diffère.
- **C-6a-16** (84-6a, validation P1) — Sentinelle de société en tête de la transaction d'écriture (C-0-8, rang 1), prise par
  `lock_for_update_in_tx` de 84-1 (C-0-13).
- **C-6a-17** (84-6a, validation P2) — Le contrôle « XML bien formé » compte comme malformée toute erreur de
  déséchappement (entité non définie).

**84-6b — pièces, écran** (`84-6b-pieces-ecran.md`)

- **C-6b-1** (84-6b) — Un panneau inséré dans les vues qui montrent un décompte (`VatFilingPanel`,
  `VatAnnualReconciliation`), plutôt qu'une page propre.
- **C-6b-2** (84-6b) — Refus du serveur affichés par leur message déjà traduit (`errorMessageOf`) ; textes d'écran
  réservés aux avertissements et états propres à l'écran.
- **C-6b-3** (84-6b) — L'écran ne contrôle pas le type (le serveur le juge au contenu) : seulement le vide et la taille.
- **C-6b-4** (84-6b) — Pas d'aperçu intégré du PDF (téléchargement seul).
- **C-6b-5** (84-6b) — Empreinte abrégée à 12 caractères, entière en infobulle ; `shortHash` est livrée
  par 84-3b (développée avant) et réemployée ici (décision de l'orchestrateur après la P3 de 84-6b).
- **C-6b-6** (84-6b) — Genre présélectionné : le premier que le décompte n'a pas encore (XML, PDF, autre).
- **C-6b-7** (84-6b, validation P1) — Périmètre réduit par C-0-11 : plus de panneau de paiement, RF, montant confirmé ni
  proposition par le PDF. Remplace les anciens C-6b-5 à C-6b-9 et Q-6b-1.
- **C-6b-8** (84-6b, validation P1) — Un fichier déjà joint sous un autre genre est signalé par un avertissement d'écran
  (`VAT_DOCUMENT_ALREADY_ATTACHED`), non par une erreur.
- **C-6b-9** (84-6b, validation P1) — Envoi avec `retry: false` et délai de 5 minutes ; issue inconnue relit la liste
  (`isUnknownOutcome`) ; la déduplication par empreinte rend le renvoi sans danger.
- **C-6b-10** (84-6b, validation P1) — L'E2E repart de `seedTestState` : aucune année « propre » ni nettoyage du dépôt.
- **C-6b-11** (84-6b, validation P1) — La garde de la borne de taille échoue quand elle ne trouve pas la déclaration
  serveur ; forme fixée par 84-6a à l'harmonisation.
- **C-6b-12** (84-6b, validation P1) — Taille affichée par `formatBackupSize` (unités décimales) : « 10 Mio, soit environ
  10,5 Mo ».
- **C-6b-13** (84-6b, validation P2) — Le panneau est monté aussi dans `VatAnnualReconciliation` (propriétés minimales
  `returnId`, `status`, `onStale`) ; remplacé en partie à l'harmonisation (`onUpdated`, `onStale` passés par l'hôte).
- **C-6b-14** (84-6b, validation P2) — Date d'une pièce par `formatSwissDateTime`, comme la date du dépôt de 84-3b.

### Arbitrages de l'harmonisation

Fixés à l'harmonisation des neuf fiches (table des interfaces partagées du 2026-12-07) ; A8 confirmé par l'orchestrateur.

- **A-1** (84-1) — C-0-16 dans 84-1 : quatrième transition `Reopened → Filed` par `mark_reopened_refiled_in_tx`, appelée
  par 84-5 seule ; `lock_for_filing_in_tx` d'un `annual` verrouille au rang 4 toutes les versions de l'année ;
  `reopened_*` restent (historique, borne de 84-2).
- **A-2** (84-4a, 84-5) — `ANNUAL_RECONCILIATION_FILED { year, annualReturnId, filedAt, declaredDelta }` ;
  `reopenedBeforeFiling` retiré (jamais vrai sous C-0-16) ; `declaredDelta` = `[{ box, amount }]` lu dans `annual`.
- **A-3** (84-3a, 84-5) — Construction commune d'un brouillon : 84-3a livre `entete_fige_de_la_societe` et
  `enregistrer_brouillon_in_tx` ; 84-5 les appelle pour la concordance.
- **A-4** (84-3b, 84-4b) — `VatReturnFiledView.svelte` livrée par 84-3b ; 84-4b la réemploie sans l'extraire.
- **A-5** (84-3a, 84-3b) — `acknowledgeable` reste au contrat de `VAT_RETURN_STALE`, toujours `true` (C-0-15) ; clé
  `error-vat-return-stale-not-acknowledgeable` supprimée.
- **A-6** (84-6a) — `GET /{id}/documents` rend un tableau nu ; le `POST` enveloppe la pièce sous `document`.
- **A-7** (84-4b, 84-5) — `PERIOD_REOPENED` ne sort que de la concordance ; 84-5 ajoute son code et sa clé à
  `VAT_RETURN_NOTICE_CODES` ; 84-4b garde ses cinq codes, repli générique pour tout code inconnu.
- **A-8** (84-2) — Lecture `Conseil` du gel : par dates `status IN ('filed','reopened')`, par écriture `filed` seul
  (confirmé par l'orchestrateur).
- **A-9** (84-1) — Refus de `mark_reopened_refiled_in_tx` : `annual_id` absent ou autre société → `NotFound` ; genre autre
  ou autre année → `GenreIncompatible` ; concordance non `filed` → `Immuable { status }`.
- **A-10** (fichier d'epic) — Ordre de développement : 84-6a consomme 84-3a ; si 83-5b tarde, 84-3a attend et rien de 84-3a
  à 84-6b ne passe avant ; l'orchestrateur corrige la phrase du fichier d'epic.
- **A-11** (84-1, 84-4a) — `MotifRequis` : défense de 84-1, inatteignable par la route (motif blanc refusé avant en `400`) ;
  sinon `409 VAT_RETURN_REOPEN_REASON_REQUIRED`.
- **A-12** (84-5) — Course concordance / rectificatif : si la concordance est déposée avant la création du rectificatif, la
  période est regelée ; la création rend `409 VAT_RETURN_NOT_CORRECTABLE` (`not_reopened`) ; rouvrir de nouveau (C-0-12).


- **C-0-17** (orchestrateur, question de la validation P3 de 84-5) — Les versions regelées au dépôt d'une concordance
  (C-0-16) ne reçoivent pas d'action d'audit propre : l'audit `vat_return.filed` de la concordance porte dans ses
  `details` la liste des versions regelées (`refiled_return_ids`, avec leur `reopened_at` et `reopen_reason`).
  Motif : un seul geste de l'utilisateur, une seule entrée ; aucune action neuve au registre d'audit.
- **C-0-18** (orchestrateur) — Tous les instants d'un geste de statut (`filed_at`, `reopened_at`, `created_at`)
  se lisent dans la transaction, **après** les verrous (84-3a, 84-4a, 84-5) ; les tests de la borne
  `reopened_at > filed_at` emploient des instants distincts et un cas d'égalité (84-4a C-4a-16).

- **C-0-19** (orchestrateur, 2026-12-08) — `epic/tva-3-xml` est reprise dans `epic/tva-4-depots` **dès la fusion de
  83-5b** (`c66827d75`, fusion `17277f491`), avant la fin de l'Epic 83 : 84-3a réemploie la production du XML de
  83-5b, et toutes les stories suivantes dépendent de 84-3a. La reprise de fin d'Epic 83 (83-6) se fera comme prévu,
  avant les gates de fin d'epic. Gates de la fusion : nextest 8561/8561, frontend vert (Vitest 8166).

- **C-0-20** (orchestrateur, revue de code P1 de 84-3a, M1 ; amende C-0-15) — Le dépôt accusé d'un brouillon périmé
  reste possible quand **le grand livre** a changé ; il est **refusé** (refus de certitude, non accusable) quand **le
  réglage de l'année** a changé depuis le brouillon (méthode, périodicité, mode, ou année supprimée) : la période de
  l'instantané n'existe plus dans le réglage courant, et le dépôt rendrait l'année « déposée » (`VAT_YEAR_FILED`) sur
  un réglage qu'on ne pourrait plus rétablir. L'utilisateur rétablit le réglage (permis tant que rien n'est déposé),
  puis dépose ; s'il a déjà envoyé le fichier au portail avec l'ancien réglage, c'est ce réglage qui est le bon.
  Refus `409 VAT_RETURN_STALE` avec `reason: settings_changed` et `acknowledgeable: false`. 84-3b, 84-4a, 84-5
  s'alignent.

## Questions produit

- **Q-0-1** (kickoff) — Pièces du dépôt : table propre maintenant (C-0-5), rattachées au modèle de l'Epic 41 quand il
  existera. Convient-il, ou faut-il attendre l'Epic 41 ? Suivi : table propre.
- **Q-0-2** (kickoff) — Comptabiliser et payer (#397) : epic à part, dans la même release que l'Epic 84 ou la
  suivante ? Suivi : hors de l'epic (C-0-3).
- **Q-0-3** (orchestrateur) — Référence RF et montant confirmés : avec « Comptabiliser et payer » (C-0-11) plutôt
  qu'avec les pièces. Suivi : oui.
- **Q-0-4** (orchestrateur) — Après une concordance annuelle déposée, une période de l'année reste rectifiable
  (erreur plus ancienne, avertissement) ; la concordance ne se corrige plus. Suivi : oui (C-0-12).

### Questions produit des fiches (tranchées comme le dirait la conception ; le développement suit le « Suivi »)

- **Q-1-1** (84-1) — Exporter l'historique des dépôts dans l'export de souveraineté ? Suivi : oui (C-1-15).
- **Q-1-2** (84-1) — Second « Préparer le dépôt » sur une période avec brouillon : refus ou retour du brouillon ? Suivi :
  refus `409 VAT_RETURN_DRAFT_EXISTS` avec `details.existingId` (tranché par 84-3a, C-3a-4).
- **Q-1-3** (84-1) — Une concordance annuelle déposée gèle-t-elle les écritures qu'elle compte ? Suivi : oui, tous les genres
  gèlent (84-2, C-2-8) ; une concordance ne se rouvre pas.
- **Q-2-1** (84-2) — `PUT` d'attributs hors TVA sur une écriture comptée : permis (C-2-3), malgré « le `PUT` est refusé »
  de la conception § 6.1. Suivi : permis.
- **Q-2-2** (84-2) — Raccourcir la validité d'un taux après la dernière ligne comptée : permis, faute de quoi aucun
  changement de taux légal ne serait saisissable. Suivi : permis.
- **Q-2-3** (84-2) — Mode reçu (TVA-7, non livré) : lignes de rôle différé exemptées de la portée (b) ? Suivi : non, aucune
  exemption avant conception détaillée.
- **Q-2-4** (84-2) — Changer les réglages d'une année qui porte un décompte déposé : déjà refusé (`VAT_YEAR_FILED`,
  84-1 AC-11). Suivi : résolu par l'existant.
- **Q-2-5** (84-2) — Une concordance déposée ferme l'année aux lignes codées, sauf sur les dates d'une période rouverte
  après son dépôt (`reopened_at` strictement postérieur à `annual.filed_at`) ; règle écrite une fois à la conversion des
  faits ; une période rouverte avant le dépôt est regelée (C-0-16). Suivi : oui, avec cette exception.
- **Q-2-6** (84-2) — La désactivation d'un taux couvrant une ligne comptée est refusée (la voie : raccourcir la validité).
  Suivi : refus.
- **Q-2-7** (84-2) — Juridiction d'une « ligne codée » : aujourd'hui tout code est suisse ; ligne codée = `vat_code_id`
  présent (C-2-7) ; borner à la juridiction du formulaire quand un code étranger existera (issue à ouvrir). Suivi : code
  présent.
- **Q-3a-1** (84-3a) — Refuser brouillon et dépôt d'une période non terminée, ou avertir ? Suivi : refus (certitude,
  art. 71 al. 1 LTVA ; le gel bloquerait la saisie de fin de période).
- **Q-3a-2** (84-3a) — XML régénéré après mise à jour pouvant différer de l'empreinte : suffit-il de le signaler
  (`matchesFiledSha256`) ? Suivi : oui, la pièce `xml_sent` fait foi.
- **Q-3a-3** (84-3a) — Garder d'office le XML de l'instantané comme pièce `xml_sent` ? Suivi : non (tranchée par 84-6a,
  C-6a-14).
- **Q-3a-4** (84-3a) — Brouillon périmé : dépôt avec accusé, réglage changé refusé sans accusé. *Remplacée par C-0-15 /
  A-5* : le changement de réglage ne refuse plus ; accusé toujours possible.
- **Q-3b-1** (84-3b) — Le bouton *XML* du formulaire (83-5b) reste à côté du XML du brouillon ; le libeller « aperçu » ?
  Suivi : gardé tel quel, le manuel dit lequel déposer ; « aperçu » proposé en 84-7 si le mainteneur le veut.
- **Q-3b-2** (84-3b) — Reproposer le verrou de période à chaque ouverture d'un décompte déposé ? Suivi : non.
- **Q-3b-3** (84-3b) — Le dialogue de dépôt n'exige pas de confirmation saisie. Suivi : oui (patron des autres
  confirmations).
- **Q-3b-4** (84-3b) — Brouillon périmé dont seul l'en-tête a changé : accusé exigé comme pour les autres écarts. Suivi :
  oui (le serveur décide).
- **Q-3b-5** (84-3b, validation P1) — Brouillon périmé au réglage changé : *tranchée par C-0-15* ; le dépôt enregistre un
  fait, avec accusé et avertissement « rectificatif probable » ; plus de branche « non accusable » à l'écran.
- **Q-4a-1** (84-4a) — Annuler une réouverture sans déposer : geste proposé (Administrateur, motif, instantané inchangé,
  aucun brouillon). Suivi : hors de cette story, issue à ouvrir ; le manuel dit la limite.
- **Q-4a-2** (84-4a) — Corrections après la concordance : *tranchée par C-0-12* ; période rouvrable avec notice
  `ANNUAL_RECONCILIATION_FILED` ; risque de double déclaration signalé, non empêché (Q-0-4). Suivi : avertissement seul.
- **Q-4a-3** (84-4a) — Prescription signalée, jamais refusée (`PRESCRIPTION_LIKELY`, `PRESCRIPTION_ABSOLUTE`). Suivi :
  avertissement seul.
- **Q-4a-4** (84-4a, validation P3) — Rectificatif d'une période restée rouverte à la concordance : *remplacée par C-0-16 /
  A-2*. Règle vivante : rouvrir de nouveau, notice `ANNUAL_RECONCILIATION_FILED` avec `declaredDelta`. Suivi :
  avertissement seul.
- **Q-4b-1** (84-4b) — Liste de confirmation avant de préparer le rectificatif ? Suivi : non (signaler, jamais bloquer).
- **Q-4b-2** (84-4b) — Échéance de dépôt du rectificatif à l'écran ? Suivi : non dans cette story.
- **Q-4b-3** (84-4b) — Notices recalculées à la relecture d'une période rouverte ? Suivi : non (rendues au geste seul, le
  manuel le dit).
- **Q-4b-4** (84-4b) — Rectificatif d'une période rouverte déjà déclarée par la concordance : *tranchée par C-0-16* ; plus
  d'écart entre 84-4a et 84-5.
- **Q-5-1** (84-5) — Période rouverte et concordance : corriger dans la période et déclarer par la concordance sans
  rectificatif. Suivi : la conception (admis, notice `PERIOD_REOPENED`).
- **Q-5-2** (84-5) — Période déposée hors de Kesh : concordance refusée (`period_not_filed`) ; geste « enregistrer un
  décompte déposé hors de Kesh » en issue à ouvrir. Suivi : refus.
- **Q-5-3** (84-5) — Réserver le dépôt d'une concordance à l'Administrateur ? Suivi : non (Comptable aussi, accusé exigé).
- **Q-5-4** (84-5) — Delta nul : refus du brouillon ou « marquer l'année concordée » ? Suivi : refus ; geste de fermeture
  éventuel en issue.
- **Q-5-5** (84-5) — Exercice qui ne coïncide pas avec l'année civile : tous les délais, le plus proche en tête. Suivi : oui.
- **Q-5-6** (84-5, validation P1) — Rectificatif après la concordance : type 2 de `F_p − D_p` plutôt que `F_p` ? Suivi
  provisoire : non, période entière, avertissement avec `declaredDelta` ; à confirmer, issue à ouvrir.
- **Q-5-7** (84-5, validation P2) — Période rouverte avant le dépôt de la concordance : gelée ou non ? *Tranchée par
  C-0-16* : regelée au dépôt, borne de 84-2 gardée, nouvelle réouverture pour une correction.
- **Q-6a-3** (84-6a) — Les fichiers des pièces dans l'export de souveraineté ? La table y entre (C-1-15), pas les fichiers.
  Suivi : non dans cette story. *(Q-6a-1 et Q-6a-2 sortent avec C-0-11.)*
- **Q-6a-4** (84-6a) — Taille maximale de 10 Mio suffisante pour un scan joint en `other` ? Suivi : oui.
- **Q-6b-1** (84-6b) — *Remplacée par C-6b-7 (C-0-11)* : référence RF et montant confirmé suivent « Comptabiliser et payer ».
- **Q-6b-2** (84-6b) — Aperçu du PDF du portail dans Kesh ? Suivi : non pour cet epic (C-6b-4).
- **Q-6b-3** (84-6b) — Référence RF et montant du paiement : à reprendre à « Comptabiliser et payer » (Q-0-3). Suivi : oui,
  hors de cette story.

### Fiche 84-7 (solde, 2026-12-10)

- **C-7-1** — `transaction_lourde` extraite dans `tests/common/interblocage.rs` (DRY), non recopiée.
- **C-7-2** — Le test probabiliste dépôt ↔ écriture ne garde que l'absence de 500 ; la preuve du rejeu vient des deux tests déterministes.
- **C-7-3** — Au dépôt d'un brouillon rectificatif orphelin, la raison reste `not_reopened` ; ajout de `annualReturnId` et d'un message propre, sans nouvelle raison dans la liste close.
- **C-7-4** — Kesh ne supprime pas le brouillon orphelin d'office : notice `CORRECTION_DRAFT_ORPHANED` au dépôt de la concordance, l'utilisateur supprime (proposer sans créer ni détruire).
- **C-7-5** — La notice porte un lien seulement s'il n'y a qu'un brouillon.
- **C-7-6** — `HorlogeReglable` réservée aux tests ; `common::tva::etat` reçoit une `Arc<dyn Horloge>`.
- **C-7-7** — Le même test pour l'instant du dépôt est recommandé, non exigé.
- **C-7-8** — Volet multi-société ajouté aux tests de l'entrée 22.
- **C-7-9** — Aucune issue « peu coûteuse » prise : le plafond de trois est atteint, et la liste n'a pas été fournie.
- **C-7-10** — Test Playwright de la notice seulement si son coût est faible ; sinon Vitest et le test Rust.
- **Q-7-1** — Marquer à l'écran un brouillon devenu sans objet ? Non dans cette story ; issue P4.
- **Q-7-2** — Refuser la concordance quand un brouillon est en attente ? Non (C-0-15, C-5-8) ; la notice suffit.

- **C-0-21** (orchestrateur, 2026-12-12, règle d'interface du mainteneur du 10.12 : un formulaire de quatre champs ou plus s'ouvre dans un panneau de la page) — Dialogues de l'Epic 84 vérifiés : dépôt (`VatReturnFileDialog`, deux cases), réouverture (`VatReturnReopenDialog`, un motif), suppression d'un brouillon (aucun champ), confirmation de la concordance (cases) ; les pièces (84-6b) sont un panneau de la page. Aucun n'atteint quatre champs : rien à adapter. 84-7 n'ajoute pas de dialogue de quatre champs ou plus.
