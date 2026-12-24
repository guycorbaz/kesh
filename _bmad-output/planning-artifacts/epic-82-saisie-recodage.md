# Epic 82 — Saisie assistée et recodage

*Kickoff le 2026-12-05.* Numéro attribué par le mainteneur le 2026-12-04 (les epics TVA-2 à TVA-8 de la conception
deviennent 82 à 88). Branche `epic/82-saisie-recodage`, partie de `epic/tva-1-codes` (Epic 81) à `15dc5f644` : elle
**s'empile sur l'Epic 81** et sera rebasée ou fusionnée quand celui-ci entrera dans `main`. Deuxième des huit epics de
la TVA opposable. L'epic n'entre dans `main` que terminé.

**État de préparation.** Les fiches s'écrivent et se valident **avant** la fin de l'Epic 81, contre son modèle tel
qu'il est sur `epic/tva-1-codes` (81-1a, 81-2a, 81-3 fusionnées) et dans les fiches ouvertes de ses stories (81-1b,
81-2b, 81-4a, 81-4b, 81-5a, 81-5b). **Aucun développement ne commence** avant la fusion, dans la branche de l'epic, des
stories de l'Epic 81 dont chaque fiche dépend (colonne *Dépend de*) ; l'étape 0 du développement relit au code ce que
la fiche suppose de ces stories.

**Source** : la conception finale de la TVA opposable (document de conception hors dépôt, § 0, § 1.3, § 1.4, § 3.1
« déductibilité », § 7.2, § 7.3, § 8, § 9.2, § 10, § 11 risques 5 et 8, § 12 section *TVA-2*). Les fiches recopient
ce qu'elles en retiennent : elles font foi pour le développement.

**Type de release** : `c` — **aucune migration**, aucune rupture du contrat de l'API : des routes neuves (assistant de
saisie TVA, `PATCH /api/v1/journal-entries/:id/line-attributes`, recodage) et, à l'acceptation des transactions de
prestataire et par les règles de rapprochement, des lignes codées là où le compte de contrepartie porte un défaut.
L'epic ne se publie qu'avec l'Epic 81 ou après lui (il en lit les colonnes) ; la conception propose de publier 81 et
82 ensemble (question 13 de la conception).

## Principes retenus de la conception

1. **Un appariement propose, il ne crée jamais** (conception § 0, principe 6 ; `CLAUDE.md` § *Un appariement
   automatique propose…*) : le recodage et l'appariement base ↔ TVA sont des **propositions**, confirmées lot par lot ;
   ce qui n'est pas certain va dans une liste « à rattacher ».
2. **Le compte propose, la ligne décide** : la proposition d'un code suit l'ordre de 81-4b (code saisi, article,
   défaut du compte, équivalent pour la méthode à la date) ; changer le défaut d'un compte ne touche aucune ligne.
3. **Le réglage de l'année gouverne** : méthode, convenu ou reçu, assujettissement, convention de prix (`prices_include_vat`)
   se lisent à la date de chaque écriture (`vat_settings::status_at`, 81-3).
4. **Les attributs se modifient sans remplacer les lignes** (conception § 1.3 et § 7.3) : le `PUT` d'une écriture
   remplace toutes ses lignes ; le geste « attributs de ligne » ne le fait pas, et c'est le socle du recodage et du
   gel des montants de l'Epic 88.
5. **Kesh ne recalcule pas la TVA facturée** : la TVA déductible est celle qui a été facturée ; un écart de plus d'un
   centime par ligne de base avertit sans refuser (81-4b).
6. **Le recodage de masse est borné** : lots bornés, une transaction par lot, aperçu avant application, audit
   (conception § 11, risque 8).

## Stories

| Story | Contenu | Issues | Migration | Dépend de |
|---|---|---|---|---|
| 82-1 — Assistant de TVA côté serveur | l'assistant d'achat passe au serveur et écrit des lignes codées ; saisie « TTC + TVA facturée » ou « HT » selon la convention de l'année ; assistant de vente pour l'écriture manuelle ; le calcul frontal (`vat-purchase.ts`) retiré | refs #396 (b, c pour la saisie manuelle) | non | 81-3, 81-4a, 81-4b, 81-5a |
| 82-2 — Geste « attributs de ligne » | `PATCH /api/v1/journal-entries/:id/line-attributes` : code, rôle, groupe, base, libellé et projet modifiés **sans remplacer les lignes** (patron de la réaffectation analytique 36-16a) ; contrôles de 81-4b ; contrôle des gels (verrou de période, exercice clos, gels de compte de l'Epic 88 par `edit_permission`), accusé, audit | — | non | 81-4a, 81-4b ; Epic 88 (88-2) |
| 82-3 — Recodage : défauts et application | défauts proposés par compte (classe et rôle) ; lignes sans code d'une période et de comptes choisis, listées avec leur code proposé (équivalences comprises), confirmées par lot par le geste de 82-2 | — | non | 82-2, 81-3, 81-4b, 81-5b |
| 82-4 — Recodage : appariement des lignes de TVA | groupes base ↔ TVA proposés dans les écritures existantes qui portent une ligne sur un compte de TVA (TVA = base × taux à un centime près par ligne) ; liste « à rattacher » | — | non | 82-2, 81-2a, 81-4b |
| 82-5 — Prestataires et règles de rapprochement codés | à l'acceptation d'une transaction PayPal, Stripe ou Wise et par une règle de rapprochement : code proposé par le compte de contrepartie, ligne de TVA si la méthode l'exige | refs #1605 | non | 81-3, 81-4a, 81-4b |
| 82-6 — Solde | dette des stories 82-1 à 82-5, plafonnée (ci-dessous) | — | non | 82-1 à 82-5 |

Les clés définitives des fiches suivent ce tableau ; une story découpée par la règle de splitting préventif garde sa
ligne au statut `split` et ses filles prennent un suffixe.

### Découpage à la préparation (2026-12-05)

Les cinq stories de fonctionnalité ont toutes été découpées par la règle de splitting préventif (serveur et écran ne
se revoient pas ensemble ; 82-3 portait deux fonctionnalités) :

| Fille | Contenu | Modules | Dépend de (Epic 81, 88 et sœurs) |
|---|---|---|---|
| 82-1a — Assistant de TVA, route | `POST /api/v1/journal-entries/vat-assistant` (propose des lignes codées, n'écrit rien), `vat_from_gross`, `compte_tva_designe`, `find_by_company` | kesh-core, kesh-db, kesh-api, kesh-i18n | 81-3 (fusionnée), 81-4a, 81-4b |
| 82-1b — Assistant de TVA, écran | `VatAssistant.svelte` (achat ou vente), retrait de `vat-purchase.ts`, remplace l'AC-9 de 81-5a | frontend, kesh-i18n | 82-1a ; 81-5a, 81-1b, 81-2b |
| 82-2a — Attributs de ligne, serveur | `PATCH …/line-attributes`, `line_attributes::apply_in_tx` (par lot, transaction de l'appelant), contrôles de 81-4b sur l'écriture entière, gels par `edit_permission` | kesh-db, kesh-api, kesh-i18n | 81-4a, 81-4b, 81-3 ; **88-1a, 88-1b, 88-2** |
| 82-2b — Attributs de ligne, écran | bouton *Modifier les attributs* de la fiche d'écriture, dialogue, phrases des gels | frontend, kesh-i18n | 82-2a ; 81-5a, 81-1b ; 88-2 |
| 82-3a — Défauts des comptes | proposition par type et rôle, indication `vatDefault` des trois plans livrés, lot `POST /api/v1/accounts/vat-defaults`, page `/accounts/vat-defaults` | kesh-core, kesh-db, kesh-api, kesh-i18n, frontend | 81-1a (fusionnée), 81-4a, 81-5a, 81-5b |
| 82-3b — Recodage, serveur | `GET /api/v1/vat-recoding/lines`, `POST /api/v1/vat-recoding/apply` (lots bornés, points de sauvegarde), mécanique réemployée par 82-4a | kesh-core, kesh-db, kesh-api, kesh-i18n, frontend (un test de garde) | 82-2a ; 81-3, 81-4b, 81-5a ; 88-2 |
| 82-3c — Recodage, écran | page `/journal-entries/vat-recoding`, coque à onglets et pièces réemployées par 82-4b | frontend, kesh-i18n | 82-3b ; 81-1b, 81-5a ; 88-2 |
| 82-4a — Appariement, serveur | `GET /api/v1/vat-recoding/pairings`, `POST …/pairings/apply`, bijection stricte base ↔ TVA, « à rattacher » | kesh-core, kesh-db, kesh-api, kesh-i18n, frontend (un test de garde) | 82-2a, 82-3b ; 81-2a, 81-4a, 81-4b, 81-5a ; 88-2 |
| 82-4b — Appariement, écran | onglet « Lignes de TVA à apparier » de la page de 82-3c | frontend, kesh-i18n | 82-4a, 82-3c, 82-2b |
| 82-5a — Prestataires et règles, serveur | code proposé à l'acceptation PayPal, Stripe, Wise et par les règles de rapprochement ; impôt préalable sur choix explicite seulement | kesh-core, kesh-db, kesh-reconciliation, kesh-api | 81-3, 81-4a, 81-4b ; 82-1a (fonctions partagées) |
| 82-5b — Prestataires et règles, écrans | choix du code dans les revues et sous le candidat de règle | frontend, kesh-i18n | 82-5a ; 81-1b, 81-5a |

**Ordre** : 82-1a, 82-2a, 82-3a et 82-5a peuvent partir ensemble dès leurs dépendances fusionnées ; puis 82-1b,
82-2b, 82-3b et 82-5b ; puis 82-3c et 82-4a ; enfin 82-4b, et la solde.

### Dérogation à la borne de six stories

L'epic compte **douze stories** (onze filles et la solde) au lieu de six : le découpage préventif des cinq stories de
la conception, sans rien ajouter au périmètre. Même motif que la dérogation acceptée pour l'Epic 81 (2026-12-04) ;
à confirmer par le mainteneur (Q-82-0-3).

## Dépendance à l'Epic 88

La conception place le geste « attributs de ligne » en TVA-2 (story 2.2) et fait dépendre le gel de compte (8.1) de
lui. L'Epic 88 a été construit en parallèle sur `epic/tva-8-gels` et **fournit déjà** la fonction de décision
`kesh_core::accounting::freezes::edit_permission` avec les gestes `VatAttributes` et `OtherAttributes` (88-2, AC-5 :
« le geste attributs de ligne (TVA-2.2) l'appellera ») ; l'Epic 88 n'écrit pas le geste, pour qu'il n'existe pas
deux fois. **82-2 appelle donc `edit_permission`** : son développement attend que l'Epic 88 soit dans `main`, ou
fusionné dans la branche de cet epic (choix C-82-0-1 du registre).

## Story de solde — plafond

**Plafond : 3 issues** de dette des stories de l'epic. Les LOW de revue dans le périmètre se corrigent dans la story
(règle du mainteneur du 2026-11-27) ; les autres s'écrivent au registre comme issues à ouvrir (« on trace toujours »).

## Issues peu coûteuses des modules touchés

Aucune déclarée au kickoff : la liste des P3 et P4 des modules touchés n'a pas pu être relue (pas d'accès GitHub pour
ce travail). Question au mainteneur ; la story de solde peut en absorber si la liste arrive.

## Fichiers communs (déclarés au kickoff)

| Fichier ou module | Stories | Autres epics connus |
|---|---|---|
| `crates/kesh-db/src/repositories/journal_entries.rs` (`modification_guard`, `PUT`, lecture des lignes) | 82-1, 82-2 | **81** (81-4a, 81-4b : colonnes et contrôles des lignes codées) ; **88** (88-1b, 88-2 : gardes de gel, `modification_blocker`) ; 84 (TVA-4.1, gel du décompte déposé) ; 51 |
| `crates/kesh-db/src/repositories/project_reassignment.rs` (patron du geste, verrous, exposition) | 82-2 | **88** (88-1b, 88-2 : refus par gel de compte dans la réaffectation) |
| `crates/kesh-core/src/accounting/freezes.rs` (`edit_permission`, `Gesture::VatAttributes`, `OtherAttributes`) | 82-2 (lecture seule) | **88** (le propriétaire ; 84 y branchera le décompte déposé) |
| `crates/kesh-core/src/accounting/vat_lines.rs` (`proposer_code`, `controler_lignes`, `scinder_tva`) | 82-1, 82-2, 82-3, 82-4, 82-5 (appels) | **81** (81-4a, 81-4b : le propriétaire) |
| `crates/kesh-api/src/routes/journal_entries.rs` (route `PATCH …/line-attributes`) | 82-2 | **81** (81-4a, 81-4b) ; **88** (88-2 : `editPermission` de la fiche) |
| `crates/kesh-api/src/services/ecritures.rs`, `crates/kesh-api/src/mcp/outils/ecritures.rs` | 82-2 | **88** (88-2) |
| `crates/kesh-api/src/routes/vat_codes.rs` (route de proposition) et route neuve de recodage | 82-1, 82-3, 82-4 | **81** (81-1a, 81-4b) |
| `crates/kesh-api/src/routes/provider_accept.rs`, `crates/kesh-db/src/repositories/reconciliation_rules.rs`, `routes/reconciliation*.rs` | 82-5 | **88** (88-1b : refus des lots) ; 74 (corrections des prestataires) ; 86 (TVA-6 : TDFN sans ligne de TVA) |
| registres de structure des routes et de l'audit (`audit_route_registry.rs`, `audit_label_registry.rs`, `admin_pat_denied_e2e.rs`, `dates_recues_garde.rs`), inventaire clos des écrivains (`journal_frozen_inventory.rs` de l'Epic 88) | 82-1, 82-2, 82-3 | **81**, **88** : tout epic à route neuve ; le geste de 82-2 est un écrivain de `journal_entry_lines` à inscrire à l'inventaire |
| `frontend/src/lib/features/journal-entries/` (`JournalEntryForm.svelte`, `vat-purchase.ts`, assistant), fiche d'écriture | 82-1, 82-2 | **81** (81-5a) ; **88** (88-2 : cause à l'écran) ; 51 |
| `frontend/src/routes/(app)/settings/` ou écran neuf de recodage, écran des comptes | 82-3, 82-4 | **81** (81-1b, 81-3, 81-5b) ; **88** (88-1a : écran du plan comptable) |
| écran d'acceptation des prestataires et des règles de rapprochement | 82-5 | 74 |
| garde des codes de refus de TVA de 81-5a (`AUTRES_CODES_VAT`, tableau de la § 10 de `docs/api-external.md`) | 82-3b, 82-4a (classent leurs codes), 82-5a (documente hors du tableau) | **81** (81-5a : le propriétaire) |
| `frontend/…/journal-entries/blocker-messages.ts`, `edit-permission-messages.ts` (phrases des gels), `ecritures-comptables.tex` (sous-section des gels) | 82-2b | **88** (88-2 : le propriétaire) |
| `crates/kesh-db/tests/opening_types_sous_verrou_lexical.rs`, `accounts::lock_types_by_ids_in_tx` | 82-2a | 37-1 (garde existante) |
| `company_invoice_settings::find_by_company`, `vat_tax_account::compte_tva_designe`, `vat_from_gross` (fonctions partagées, écrites par la première story qui arrive) | 82-1a, 82-5a | 88-3 (`vat_from_gross`) |
| `CancelReconciliationDialog.svelte` (phrase d'annulation), `securite.tex` (compteurs du registre d'audit et phrase d'annulation) | 82-5b ; 82-1a, 82-3a, 82-3b, 82-4a (compteurs) | tout epic à route neuve : compteurs recomptés après fusion |
| catalogues i18n (quatre locales), `sitesTotal` de `i18n-keys.test.ts` | toutes | tous : un bloc par story, compteur recompté |
| `docs/manual/fr/chapitres/utilisateur/*.tex`, `admin-manual.tex`, `docs/api-external.md` | toutes | tous ; PDF régénérés à la release seulement |
| `sprint-status.yaml`, registre des choix | toutes | un bloc par epic |

Aucune migration : `crates/kesh-db/migrations/`, le schéma de test et l'audit d'idempotence ne sont pas touchés.

## Notes de version

*À assembler à la release depuis les « Notes de version » des fiches.* Sans migration ; à publier avec l'Epic 81 ou
après lui.

## Questions au mainteneur (ouvertes)

Celles de la conception (§ 13, question 13 : publier 81 et 82 ensemble) ; s'y ajoutent celles des fiches, reportées
au registre `_bmad-output/implementation-artifacts/epic-82-choix-autonomes.md`.
