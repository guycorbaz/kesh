# Story 82-2 : Le geste « attributs de ligne » — modifier code TVA, rôle, groupe, base, libellé et projet sans remplacer les lignes

Status: split

<!-- Fiche écrite le 2026-12-05 par l'agent de fiche de l'Epic 82 (bmad-create-story, mode non interactif), sur
     `epic/82-saisie-recodage` à `4b904e8f6`. Découpée à la validation P2 (décision de l'orchestrateur C-82-0-4, qui
     tranche Q-82-2-5) en deux filles, 82-2a (serveur) et 82-2b (écran). Cette fiche mère ne se développe pas : elle
     garde le contexte commun, les choix communs, la correspondance des AC et l'historique des passes P0 à P2. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`). **Conception** : § 1.3, § 7.2, § 7.3, § 8, § 9.2 (ligne
TVA-2), § 11 (risques 5 et 8), § 12 (ligne TVA-2.2). **Issues** : aucune. **Migration** : **aucune** (ni l'une ni
l'autre fille). **Type** : ajout au contrat de l'API (route neuve), release `c`.

## Découpage (décision de l'orchestrateur C-82-0-4, validation P2)

| Fille | Contenu | Modules | Dépend de (exigée) |
|---|---|---|---|
| **82-2a** — `82-2a-attributs-de-ligne-serveur.md` | `PATCH /api/v1/journal-entries/{id}/line-attributes` ; dépôt `line_attributes::apply_in_tx` / `apply_one` (le contrat que 82-3 et 82-4 consomment) ; gels par `edit_permission`, accusé, variantes `DbError` ; fonction de contrôle de TVA extraite de 81-4b (C-82-2-15) ; audit, registres, inventaire clos des écrivains, `docs/api-external.md` ; messages d'erreur du serveur | `kesh-db`, `kesh-api`, `kesh-i18n` (3) | 81-4a, 81-4b, 81-3, Epic 88 (88-1a, 88-1b, 88-2) |
| **82-2b** — `82-2b-attributs-de-ligne-ecran.md` | bouton « Modifier les attributs » et dialogue de la fiche d'écriture, accusé, i18n de l'écran, Vitest, E2E partiel, captures ; manuel utilisateur | `frontend`, `kesh-i18n` (2) | 82-2a, 88-2, 81-5a, 81-1b |

Ordre : 82-2a d'abord ; 82-2b suit, et ne change pas le contrat de 82-2a. 82-3 et 82-4 ne dépendent que de 82-2a.
**La fonction de contrôle de TVA extraite de 81-4b reste dans 82-2a** (C-82-2-15) ; la demande que 81-4b la livre
elle-même est une question pour l'Epic 81 (Q-82-2-6).

⚠️ **Pour l'écran, 82-2b fait foi** *(note du 2026-12-05, validation P4 de 82-2a, à la demande de l'orchestrateur après
la validation P3 de 82-2b)* : ce que cette mère dit de l'écran — C-82-2-9 (bouton « offert quand le `PUT` ne l'est
pas », soit pas deux boutons pour le même effet), la Story lue comme saisie du code, du rôle, du groupe et de la base, et
l'AC-11 d'origine avec sa capture du refus `403` d'un Comptable (historique des passes P0 et P1) — est remplacé par
82-2b : C-82-2-21 (deux boutons, *Modifier* et *Modifier les attributs*, sous gel des montants), C-82-2-22 (rôle et
groupe affichés et dérivés, non saisis ; l'API de 82-2a les reçoit toujours) et C-82-2-24 (dialogue informatif pour le
Comptable, `403` testé par réponse simulée, sans capture). Les entrées passées ne sont pas réécrites.

### Correspondance des AC

| Mère | Fille |
|---|---|
| AC-1 à AC-10 (route, réponse, ordre, gels, accusé, contrôles de TVA, écriture en place, audit, lot, inventaires et documentation) | 82-2a, AC-1 à AC-10 (mêmes numéros) |
| AC-11 (écran) | 82-2b, AC-1 |
| AC-12 (manuel) | 82-2b, AC-2 |
| T0 à T4, T7 | 82-2a, T0 à T4, T7 |
| T5, T6 | 82-2b, T1 à T5 |

## Story

En tant qu'**utilisateur qui tient les livres d'une société assujettie à la TVA** (et d'intégrateur qui passe par l'API),
je veux **corriger le code TVA, le rôle, le groupe ou la base déclarée d'une ligne, le libellé d'une écriture ou le projet
d'une ligne sans réécrire l'écriture** — y compris sur une écriture dont les montants sont gelés, ou, pour un
Administrateur qui le confirme, d'une période verrouillée —,
afin de **recoder les écritures existantes** (socle du recodage, 82-3 et 82-4) et de corriger un attribut **sans
toucher aux montants** que gèlent le verrou de période, l'exercice clos ou le gel de compte (conception § 7.1 à 7.3).

## Contexte

- **Le `PUT` remplace toutes les lignes** (`DELETE FROM journal_entry_lines WHERE entry_id = ?`,
  `crates/kesh-db/src/repositories/journal_entries.rs:2224`, puis `insert_lines`) : leurs identifiants changent, et tout
  ce qui tiendrait une ligne par son `id` se perdrait. Le geste de cette story **met à jour les lignes en place**
  (`UPDATE … WHERE id = ?`), identifiants, ordre, montants, comptes, lettrage et partie en devise intacts.
- **Le `PUT` n'a aucun canal d'accusé** (88-2, AC-1 bis) : sur une écriture d'une période verrouillée ou d'un exercice
  clos, il refuse même un changement d'attribut. Le geste est le seul chemin qui offre l'accusé de la table des gels
  (conception § 7.2 : verrou de période → attributs « avec accusé de l'Administrateur » ; exercice clos → attributs TVA
  refusés, autres attributs « avec accusé (comme 36-16a) »).
- **Le patron** est la réaffectation analytique d'une facture (Story 36-16a,
  `crates/kesh-db/src/repositories/project_reassignment.rs`) : sentinelle de société (`lock_company_sentinel_in_tx`,
  `:93`), écritures puis lignes `FOR UPDATE` par `id` croissant (`lock_entries_and_lines_in_tx`, `:149`), exercices
  `FOR UPDATE` par `start_date` puis exercice postérieur clos (`period_exposure_in_tx`, `:238`), refus de l'exposition
  (`refuse_if_exposed`, `:336` : `403` hors Administrateur en session, `409` sans accusé), `UPDATE`, audit, `COMMIT` —
  « aucun `UPDATE` ne précède » le dernier pas ; route rejouée sur interblocage
  (`crates/kesh-api/src/routes/invoices.rs:1509-1534`).
- **La décision des gels est unique** : `freezes::edit_permission` (Epic 88) ; cette story n'écrit aucune table de
  gels. **Les contrôles de TVA sont uniques** : ceux de 81-4b, appliqués à l'écriture **après** modification, et
  seulement quand le geste **change** un attribut de TVA (C-82-2-14).
- **Le geste n'infère jamais un code** (« un appariement propose, il ne crée jamais ») : il pose ce que le client
  envoie, sans défaut du compte ni équivalent de méthode ; la proposition d'un code est l'affaire de 81-4b (route de
  proposition) et du recodage (82-3).

Les dépendances détaillées sont dans chaque fille.

## Choix autonomes et questions produit

### Choix

- **C-82-2-1** — *Libellé* = le libellé de l'**écriture** (`journal_entries.description`). Contexte : la conception
  nomme « libellé » parmi les attributs, mais une ligne n'a pas de libellé (`JournalEntryLine`, `journal_entry.rs:152-188`)
  et en ajouter un exigerait une migration, exclue de l'epic. Alternative : libellé de ligne (migration, refusée).
  Réversible : un libellé de ligne futur s'ajouterait au corps (`lines[].description`).
- **C-82-2-2** — Route **unitaire** ; la fonction de dépôt `line_attributes::apply_in_tx` juge et applique un **lot** dans
  une transaction de l'appelant ; 82-3 a sa propre route de lot et fixe la borne. Contexte : la question du prompt
  (« plusieurs écritures ? »). Alternative : une route de lot ici (forme `{ accepted, failed }` ou tout-ou-rien, aperçu)
  — c'est la conception de 82-3, qui la décidera avec son écran. Réversible.
- **C-82-2-3** — `PATCH` à trois états par champ (absent / `null` / valeur), lignes désignées par `id`. Alternative : une
  liste complète d'attributs par ligne (sémantique de remplacement du `PUT`, qui retire ce qu'un client oublie) —
  écartée : c'est précisément le défaut du `PUT` que le geste évite.
- **C-82-2-4** — Le geste se classe `VatAttributes` (code, rôle, groupe, base) et/ou `OtherAttributes` (libellé, projet) ;
  une requête mixte juge les deux, le plus strict l'emporte. Conforme à 88-2 AC-5.
- **C-82-2-5** — La garde de propriété (`modification_guard`) vaut pour le libellé et le projet, **pas** pour les
  attributs de TVA ; le lettrage n'empêche rien ; la réévaluation refuse tout. Motif : recoder les écritures de pièces
  (conception § 8.4) ; la réimputation analytique d'une pièce ou d'une paire contre-passée a ses gestes (36-16a, Epic 51)
  qui maintiennent leurs invariants (projet de la pièce = projet de toutes ses lignes). Alternative : soumettre tout à la
  garde (bloquerait le recodage des factures) ; ne rien soumettre (désynchroniserait `invoices.project_id`).
- **C-82-2-6** — Accusé au régime de 36-16a, **codes neufs** `LINE_ATTRIBUTES_CLOSED_PERIOD(_ADMIN_ONLY)`, réponse par
  `closed_period_response` généralisée. Alternative : réutiliser les codes `PROJECT_REASSIGNMENT_*` (sens faux pour un
  code TVA).
- **C-82-2-7** — Ordre du patron 36-16a : `version` juste après le verrou de l'écriture, « rien à faire » avant les gels
  (200, rien d'écrit). Alternative : l'ordre du `PUT` (gels avant la version, no-op après tout) — écartée au profit du
  patron que nomme la conception ; un « rien à faire » sur une écriture gelée n'écrit rien.
- **C-82-2-8** — Contrôles de 81-4b sur l'écriture **entière après** modification, `codes_avant` = codes avant ; `details.line`
  = rang dans l'écriture.
- **C-82-2-9** — L'écran est **dans** cette story (bouton de la fiche, offert quand le `PUT` ne l'est pas) : sans lui,
  un code faux sur une écriture d'une période verrouillée n'aurait pas d'interface avant 82-3, qui est un écran de lot.
  Échappatoire : détacher l'écran en `82-2b` sans changer l'API. *(Validation P2 : remplacé par le découpage C-82-0-4 ;
  l'écran est à 82-2b, sans changement de l'API.)* *(Annoté le 2026-12-05, validation P6 de 82-2a, sur le signal de la
  P4 de 82-2b : « offert quand le `PUT` ne l'est pas » ne vaut plus — 82-2b C-82-2-21 offre les deux boutons,
  *Modifier* et *Modifier les attributs*, sous gel des montants ; le texte d'origine reste ci-dessus comme historique.)*
- **C-82-2-10** — Audit `journal_entry.line_attributes_changed` avec les instantanés du `PUT` (`entry_snapshot_json`).
  Alternative : un diff par ligne (plus court, mais un second format d'instantané).
- **C-82-2-11** — Une fonction `entry_gel_facts_in_tx` du patron lit les faits par écriture sous les verrous de
  `period_exposure_in_tx`, qui est réécrite sur elle (une lecture, deux consommateurs).
- **C-82-2-12** — Serveur MCP inchangé (lecture seule).
- **C-82-2-13** — Corps sans `description` ni ligne → `400` (erreur de client), non un « rien à faire ».
- **C-82-2-14** *(validation P1)* — Les contrôles de TVA ne courent que si le geste **change** un attribut de TVA (pose,
  changement, retrait). Contexte : 81-4b refuse, même sur un `PUT` de libellé seul, une écriture dont un code est devenu
  invalide pour la méthode ou la date (rangs 3 et 4, hors exception du rang 2), et exclut les contre-passations à la
  création ; appliquer cela à un libellé ou un projet corrigé refuserait un geste inoffensif sur des écritures que
  Kesh a lui-même laissées passer. Alternative : juger la TVA à chaque geste (cohérent avec le `PUT`, mais ferme la
  correction d'un libellé sur une contre-passation ou sur un exercice dont le réglage a changé). Réversible : un
  déclencheur plus large n'est qu'une condition.
- **C-82-2-15** *(validation P1)* — La story **extrait** le branchement de `controler_lignes` de 81-4b en une fonction
  de dépôt, sans changement de comportement des deux appelants de 81-4b. Contexte : 81-4b ne livre que des contrôles en
  ligne dans `create_in_tx_inner` et `update_in_tx`, sur des lignes à enregistrer. Alternative : recopier le branchement
  (refusé, DRY) ; faire livrer la fonction par 81-4b (meilleur si sa fiche s'amende avant son développement : à
  proposer à l'orchestrateur, Q-82-2-5 ; à la validation P2, question à l'Epic 81, Q-82-2-6). Réversible. L'extraction
  reste dans 82-2a.
- **C-82-2-16** *(validation P1)* — Corps lu par un extracteur de la famille `impl_validation_extractor`, champs
  étrangers capturés (`flatten`) et refusés par leur nom, non `deny_unknown_fields` (qui rend le `422` d'Axum, sans nom de
  champ). Réversible.

### Questions produit

- **Q-82-2-1** — **Recouvrement avec l'Epic 51** (48-2a, « réimputation d'une écriture manuelle ») : ce geste change déjà
  le projet d'une ligne d'une écriture libre (ni pièce, ni contre-passée). Proposition : 48-2a, quand il se fera,
  appelle `line_attributes::apply_in_tx` et n'y ajoute que la règle de la paire contre-passée ; à dire au responsable de
  l'Epic 51 (fichiers communs : `project_reassignment.rs`, `routes/journal_entries.rs`).
- **Q-82-2-2** — **Le `PUT` et les attributs de TVA sous gel** : `freezes::classify_update` classe aujourd'hui un `PUT` qui
  ne change qu'un code en `OtherAttributes` (`VatAttributes` « s'ajoutera à l'intégration de TVA-1.4 ») ; sous exercice
  clos le `PUT` refuse de toute façon (pas d'accusé), mais sous **gel des montants** un `PUT` de code passerait, ce que la
  table permet aussi. Proposition : l'ajout de `VatAttributes` au classement du `PUT` se fait au raccord de l'Epic 88 avec
  81-4a, non dans 82-2.
- **Q-82-2-3** — **Paire contre-passée** : recoder l'origine sans sa contre-passation laisse deux codes différents. Le
  geste ne l'impose pas ; proposition : 82-3 et 82-4 proposent les deux écritures dans le même lot.
- **Q-82-2-4** — **Exercice clos** : la table refuse tout attribut de TVA (réouverture nécessaire), ce qui borne le
  recodage historique de 82-3 aux exercices ouverts. Proposition : suivre la conception (§ 7.2) ; la concordance (TVA-3)
  se borne de toute façon aux années assujetties réglées.
- **Q-82-2-5** *(validation P1)* — **Taille et découpage** : quatre modules, sous la borne de cinq, mais douze AC, un dépôt
  à lot, la réécriture d'un morceau de 36-16a (`period_exposure_in_tx`), l'extraction d'un branchement de 81-4b et un écran
  qui attend 81-5a et 81-1b (fiches `drafted`). Proposition : détacher l'écran (AC-11, AC-12 pour sa part) en `82-2b`
  dès maintenant plutôt que sur échappatoire, la fiche mère devenant `82-2a` (serveur) ; et demander à 81-4b de livrer
  elle-même la fonction de dépôt de l'AC-6 (C-82-2-15), faute de quoi 82-2 l'extrait. Décision de l'orchestrateur ;
  cette fiche reste en une seule story. *(Tranchée à la validation P2 par l'orchestrateur, C-82-0-4 : découpage en 82-2a
  et 82-2b ; l'extraction reste dans 82-2a ; la demande à 81-4b devient Q-82-2-6.)*
- **Q-82-2-6** *(validation P2)* — question pour l'Epic 81 (81-4b livre-t-elle elle-même la fonction de contrôle de TVA
  de dépôt ?) : texte complet dans 82-2a.

## Change Log

- 2026-12-05 — Fiche créée (agent de fiche, mode non interactif) : douze AC, quatre modules (pas de découpage,
  échappatoire écran → `82-2b`), dépendances 81-3 (fusionnée), 81-4a (en revue), 81-4b (fiche), 81-5a et 81-1b (écran),
  Epic 88 (88-1a, 88-1b, 88-2 done sur leur branche, non fusionnés). Choix C-82-2-1 à C-82-2-13, questions Q-82-2-1 à
  Q-82-2-4. Statut `drafted`, validation à lancer.
- 2026-12-05 — **Validation P1** (revue adversariale, passe complète, contexte frais ; rapport
  `82-2-validate-p1.md`) : **0 CRITICAL, 1 HIGH, 6 MEDIUM, 10 LOW** avant remédiation, tous venus de la conception
  d'origine de la fiche (aucun recyclage : première passe). Remédiés : H1 (AC-6 réécrit : la fonction de dépôt et la
  « condition d'entrée » de 81-4b n'existent pas sous cette forme et excluent les contre-passations → extraction,
  C-82-2-15, tableau des dépendances) ; M1 (déclencheur des contrôles de TVA : seulement si le geste change la TVA,
  C-82-2-14) ; M2 (troisième variante `DbError`, `LineAttributesUnknownLine`) ; M3 (corps `400` par extracteur de la
  famille `impl_validation_extractor` et champs étrangers capturés, C-82-2-16) ; M4 (transaction, `COMMIT`, `Ctx`,
  `apply_one` et rejeu typé) ; M5 (réemploi de `journal_entries::refusal_of`) ; M6 (phrase « libellé depuis la pièce »
  fausse, écran et manuel) ; LOW : AC-1 « pas 4 » → pas 2, cause d'un refus (rang, gestes en jeu), ordre du refus de
  projet par rapport au `PUT`, requête mixte sur une pièce, bouton à champs tous désactivés, message à pluriel,
  point d'accroche de TVA-4.1, cycle écriture ↔ sentinelle, tests TDFN / non assujetti / rôle différé / scission,
  `period_exposure_in_tx` laissée « inchangée » par 88-2. Q-82-2-5 (découpage). Statut laissé `drafted` : un finding
  au-dessus de LOW appelle une passe P2 (contexte frais, modèle différent).
- 2026-12-05 — **Validation P2** (revue adversariale, passe complète, contexte frais ; rapport `82-2-validate-p2.md`).
  **Découpage d'abord** (décision de l'orchestrateur C-82-0-4, qui tranche Q-82-2-5) : la fiche passe `split` ; filles
  `82-2a-attributs-de-ligne-serveur.md` (AC-1 à AC-10, trois modules) et `82-2b-attributs-de-ligne-ecran.md` (AC-11 et
  AC-12 de la mère, deux modules) ; la fonction de contrôle de TVA extraite de 81-4b reste dans 82-2a (C-82-2-15), la
  demande que 81-4b la livre devient la question Q-82-2-6 pour l'Epic 81. Findings avant remédiation, comptés par fille :
  **82-2a : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 5 LOW** ; **82-2b : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW**. Un MEDIUM vient de la
  remédiation P1 (H1 : lecture des comptes par `validate_lines_accounts_in_tx`, qui refuse un compte archivé) —
  recyclage déclaré ; les trois autres de la conception d'origine. Tous remédiés dans les filles (détail à leur Change
  Log). Les deux filles restent `drafted` : une passe P3 par fille.
- 2026-12-05 — **Annotation (validation P6 de 82-2a)** : C-82-2-9 annotée en ligne (remplacée, pour l'écran, par
  C-82-2-21 de 82-2b : deux boutons sous gel des montants), sur le signal de la P4 de 82-2b ; texte d'origine conservé.
