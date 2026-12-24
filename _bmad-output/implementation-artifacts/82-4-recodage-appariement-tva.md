# Story 82-4 : Recodage — appariement des lignes de TVA (fiche mère)

Status: split

<!-- Fiche écrite le 2026-12-05 par l'agent de fiche de l'Epic 82 (bmad-create-story, mode non interactif), sur
     `epic/82-saisie-recodage` à `6ae7fbb3d`. Découpée dès la fiche (règle de splitting préventif, choix C-82-4-1) :
     filles `82-4a-appariement-tva-serveur.md` et `82-4b-appariement-tva-ecran.md`, même dossier. Les lignes citées
     valent à `6ae7fbb3d` pour la branche de l'epic, à `816e77980` pour `epic/tva-8-gels` et à `d8b50bd2a` pour
     `story/tva1-4a-ligne-codee-schema` ; elles se relisent à T0 de chaque fille. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`). **Conception** : § 0 (principes 5 et 6), § 1.3 (groupes,
contrôles, avertissement base × taux), § 1.4 (TDFN : aucune ligne de TVA), § 1.5 (reçu : rôles différés), § 3.1
(déductibilité), § 7.2, § 7.3, § 8 (point 3 : « dans une écriture qui porte déjà une ligne sur un compte de TVA, Kesh
propose le groupe base ↔ TVA quand la TVA vaut base × taux à un centime près par ligne. Sinon, il la laisse “à
rattacher” »), § 11 (risques 8 et 9), § 12 (ligne TVA-2.4). **Issues** : aucune. **Migration** : **aucune** — une
migration exigée par l'une des filles serait un défaut de la fiche. **Type** : ajouts au contrat de l'API (routes
neuves de la famille `/api/v1/vat-recoding/`), release `c`.

## Story (périmètre d'ensemble)

En tant qu'**Administrateur ou Comptable d'une société assujettie dont les écritures passées portent déjà la TVA sur
un compte de TVA, mais sans code**, je veux que Kesh **me propose de lier chaque ligne de TVA à sa base** (code, rôle
`tax`, groupe) **quand le montant le prouve** — la TVA vaut base × taux à un centime près par ligne de base, d'une seule
façon possible —, que je **confirme par lots**, et qu'il **laisse « à rattacher »**, avec la raison, ce qu'il ne peut
pas décider seul, afin que **le décompte tiré du grand livre (TVA-3) compte la TVA de ces écritures** sans qu'aucun lien
ne soit posé sans mon accord ni deviné.

## Découpage (règle de splitting préventif, appliquée dès la fiche)

La story entière toucherait **cinq modules** (`kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend`) — à la borne —
avec un serveur (règle d'appariement pure, lecture paginée, application par lots) et un écran (aperçu, sélection,
accusé, compte rendu). Même découpage que 82-3 (C-82-3-1) et 82-2 (C-82-0-4) ; choix C-82-4-1 :

| Fille | Contenu | Modules | Dépend de (exigée) |
|---|---|---|---|
| **82-4a** — Appariement, serveur | règle pure d'appariement (bases candidates, TVA attendue par la fonction de l'avertissement de 81-4b, bijection, raisons « à rattacher ») ; `GET /api/v1/vat-recoding/pairings`, `POST /api/v1/vat-recoding/pairings/apply` (lot borné, une transaction, un point de sauvegarde par écriture, geste de 82-2a) — sur la mécanique de lecture et de lot de 82-3b, réemployée | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` (4), et `frontend` pour une ligne d'un test (garde de 81-5a, C-82-4a-14) : 5 au plus | 82-2a, 82-3b, 81-4a, 81-4b, 81-3, 81-2a, 81-1a, 88-2 |
| **82-4b** — Appariement, écran | second onglet « Lignes de TVA à apparier » de la page de recodage de 82-3c (`/journal-entries/vat-recoding`) : aperçu par écriture (paires proposées, lignes à rattacher et leur raison), sélection, accusé, lots, compte rendu — sur les composants de 82-3c, réemployés | `frontend`, `kesh-i18n` (2) | 82-4a, 82-3c ; 81-1b, 88-2, 82-2b (lien vers le dialogue d'attributs) |

Ordre : 82-4a après 82-2a et 82-3b ; 82-4b après 82-4a et 82-3c. **Aucun second écran ni seconde famille de routes** :
l'appariement est un onglet de l'écran du recodage et deux routes de `/api/v1/vat-recoding/`.

Cette fiche mère ne se développe pas.

## Ce que la règle décide (résumé ; le détail fait foi dans 82-4a, AC-1)

- **Lignes de TVA à apparier** : lignes **sans code** sur un compte de rôle `VatPayable` ou `VatRecoverable` (81-4a).
  Une ligne sur un compte **différé** (`VatPayableDeferred`, `VatRecoverableDeferred`) reste à rattacher (TVA-7).
- **Bases candidates** : dans une écriture qui porte déjà une ligne codée, les **groupes de bases déjà codés** sans
  ligne `tax` ; dans une écriture entièrement sans code, les lignes hors comptes de TVA **dont 81-4b propose un code**
  (défaut du compte ou équivalent, `proposer_code`), regroupées par code — même partage que 82-3b (`ENTRY_PARTLY_CODED`,
  C-82-3b-13). Un code sans catégorie de taux (exclu, hors champ) n'a pas de TVA : jamais une base candidate. **Kesh ne
  cherche jamais un autre code** que celui posé ou proposé (« plusieurs codes au même taux » ne se départagent pas).
- **Concordance** : même sens, genre compatible (`sale` ↔ `VatPayable`, `purchase` ↔ `VatRecoverable`), et
  |TVA − attendu| ≤ 0,01 × max(1, lignes de base), l'attendu étant **celui de l'avertissement de 81-4b** (taux de la
  catégorie à la date, part déductible seule sur `VatRecoverable` quand `deductible_pct` < 100) : un appariement proposé
  ne déclenche jamais `VAT_AMOUNT_DEVIATION`.
- **Certitude** : une ligne de TVA s'apparie si elle concorde avec **un seul** ensemble de bases, et que cet ensemble ne
  concorde avec **aucune autre** ligne de TVA de l'écriture. Sinon : à rattacher (`NO_BASE`, `NO_MATCH`, `AMBIGUOUS`,
  `SEVERAL_CODES`, `RATE_MISSING`, `DEFERRED_VAT_ACCOUNT`) ; à l'échelle de l'écriture, `RECEIVED_MODE`,
  `NET_RATE_VAT_LINE` (TDFN, taux forfaitaire : une ligne de TVA y est refusée, une écriture saisie à la main se corrige par `PUT`, l'écriture d'une pièce ou une contre-passation, que la garde d'écriture du `PUT` refuse, attend TVA-6) et
  `NOT_ASSESSED` (date non assujettie).
- **Application** : par le geste de 82-2a (gels, accusé, contrôles de 81-4b, audit) ; le serveur **recalcule**
  l'appariement sous verrou et refuse l'élément si ce n'est plus celui confirmé (`VAT_PAIRING_NO_LONGER_MATCHES`).

## Dépendances (vue d'ensemble ; le détail est dans chaque fille)

| Story | Ce que l'appariement en attend | État au 2026-12-05 |
|---|---|---|
| **82-2a** (geste, serveur) | `line_attributes::apply_in_tx` et son contrat par appel (AC-9, C-82-2-18 : rien d'écrit sur un refus, points de sauvegarde au choix de l'appelant ; C-82-2-19 : comptes lus sans refus de validité) ; refus `LINE_ATTRIBUTES_CLOSED_PERIOD(_ADMIN_ONLY)` ; audit `journal_entry.line_attributes_changed` | fiche **`ready-for-dev`** (validation P8 faite) |
| **82-3b** (recodage, serveur) | module `vat_recoding.rs` (kesh-core : `attribuer_groupes`, `premiere_annee_assujettie_reglee` ; kesh-db : lecture de page, `screen_freeze_facts_many`, application en lot, `refus_d_element`, `RefusRecodage`), projection des écritures (`entries[]`), contrôles à blanc, bornes du lot, `FailedRecoding` et la fonction de détails partagée, raison `VAT_LINE_TO_PAIR` | fiche **`drafted`** (validation P4 faite) |
| **82-3c** (recodage, écran) | page `/journal-entries/vat-recoding`, `VatRecodingScreen.svelte`, `etatEcriture`, `corpsApplication`, `motifRefus`, filtres, pagination, accusé, compte rendu | fiche **`drafted`** (validation P4 faite) |
| **81-4a** (ligne codée, schéma) | colonnes `journal_entry_lines.vat_*`, `LineVat`, `VatLineRole`, `AccountRole::is_vat_account` (`crates/kesh-db/src/entities/account.rs:158` sur sa branche) | code **en revue**, non fusionnée |
| **81-4b** (proposition, contrôles) | `proposer_code`, `controler_lignes`, `CodeLu`, le calcul de l'attendu de l'AC-5 (avertissement base × taux, part déductible) | fiche **`drafted`** |
| **81-3**, **81-2a**, **81-1a** | statut à la date (méthode, convenu / reçu), taux daté, codes (genre, catégorie, `deductible_pct`) | **fusionnées** |
| **88-2** | `edit_permission`, `gels_from_facts`, `Gesture::VatAttributes`, `freezeCauseLabel` (par 82-3b et 82-3c) | **done** sur `epic/tva-8-gels`, non fusionnée |

## Notes de version (assemblées depuis les filles)

Voir les sections *Notes de version* de 82-4a et 82-4b.

## Choix autonomes et questions produit (de la fiche mère)

### Choix

- **C-82-4-1** — **Découpage en deux filles** (serveur, écran), comme 82-3 et 82-2. Contexte : cinq modules, à la borne ;
  un serveur à règle pure, lot et lecture paginée, et un écran. Alternative : une story sous dérogation (cinq modules) —
  écartée : la règle vise la taille, et l'écran attend 82-3c, le serveur 82-3b, qui ne se livrent pas ensemble.
  Réversible sans changer l'API.
- **C-82-4-2** — **Même famille de routes et même écran que 82-3** : deux routes neuves sous `/api/v1/vat-recoding/`
  (`pairings`, `pairings/apply`) plutôt qu'un paramètre de plus aux routes de 82-3b, dont le corps (`vatCodeId` par ligne,
  rôle `base` posé par le serveur) ne dit pas un lien base ↔ TVA ; un onglet de la page de 82-3c plutôt qu'une page.
  La mécanique (page, faits de gel en lot, contrôles à blanc, boucle à points de sauvegarde, détails des refus) est
  **celle de 82-3b, réemployée** (DRY) — ce que 82-3b doit écrire réemployable (ci-dessous, Q-82-4-1).

### Questions produit

- **Q-82-4-1** — **Partage entre 82-3 et 82-4 d'une écriture qui porte une ligne de TVA sans code.** Aujourd'hui (fiche
  82-3b), 82-3 propose un code `base` sur ses lignes hors comptes de TVA ; l'aperçu de 82-3c y affiche alors
  l'avertissement « TVA oubliée » (`VAT_AMOUNT_DEVIATION`, `found` `0.00`, groupe sans ligne `tax`), et la base codée
  attend l'appariement. Proposé : 82-3b ajoute à `raison_d_ecriture` une raison `VAT_LINE_TO_PAIR` (l'écriture porte une
  ligne sans code sur un compte de TVA) qui retient ses propositions ; 82-4 est alors **seule** à coder ces écritures, en
  posant d'un geste la base et sa TVA quand la concordance le prouve. 82-4a est écrite pour fonctionner dans les deux cas
  (bases déjà codées par 82-3, ou proposées par 82-4 elle-même). **Réponse** *(validation P1 de 82-4a)* : retenue —
  82-3b ajoute `VAT_LINE_TO_PAIR` à sa validation P2 (C-82-3b-15) ; une base n'est plus codée par 82-3 dans une telle
  écriture que si l'utilisateur choisit le code à la main (admis, non proposé), cas que 82-4a apparie comme un groupe
  existant.

## Change Log

- 2026-12-05 — Fiche créée et découpée dès la fiche (agent de fiche, mode non interactif) : deux filles 82-4a (4 modules)
  et 82-4b (2), statut `split` ; choix C-82-4-1, C-82-4-2 ; question Q-82-4-1.
- 2026-12-05 — Mise à jour par la **validation P1 de 82-4a** (rapport `82-4a-validate-p1.md`) : états des dépendances
  (82-2a validation P4 faite, 82-3b validation P2 faite, `refus_d_element`, `RefusRecodage`, `VAT_LINE_TO_PAIR`) ; réponse
  à Q-82-4-1 (C-82-3b-15). Aucun changement de découpage ; statut `split` inchangé.
- 2026-12-05 — Mise à jour par la **validation P3 de 82-4a** (rapport `82-4a-validate-p3.md`) : états des dépendances
  (82-2a validation P6, 82-3b validation P3, 82-3c validation P3) ; la phrase de `NET_RATE_VAT_LINE` ne promet plus un
  `PUT` pour l'écriture d'une pièce ou une contre-passation (garde d'écriture du `PUT`), alignée sur 82-4a depuis sa
  validation P1. 82-4a compte cinq modules au plus (une ligne d'un test du paquet `frontend`, C-82-4a-14) : aucun
  changement de découpage ; statut `split` inchangé.
- 2026-12-05 — Mise à jour par la **validation P4 de 82-4a** (rapport `82-4a-validate-p4.md`) : états des dépendances
  (82-2a `ready-for-dev`, 82-3b validation P4, 82-3c validation P4). Aucun changement de découpage ; statut `split` inchangé.
