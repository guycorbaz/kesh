# Epic 104 — Comptabiliser et payer le décompte de TVA

> **Numéro d'epic : 104** (attribué par le mainteneur le 2026-12-11). Renommé à la fin de l'epic, le 2026-12-14, avant
> ses gates de fin : clés `tva4b-N-…` → `104-N-…` (fiches, prompts de validation, `sprint-status.yaml`), fichier
> d'epic et registre (`epic-tva4b-…` → `epic-104-…`). Le code, les tests, les catalogues i18n, le manuel et
> `docs/api-external.md` gardent leurs mentions historiques « Story tva4b-N », qui désignent la story `104-N`. La
> migration garde son nom (`20261215000001_vat_return_payment.sql`, P8). Branche : `epic/104-comptabiliser`, créée sur
> la tête de `epic/tva-4b-comptabiliser`, qui est gardée.


*Kickoff du 2026-12-10.* **Numéro d'epic à attribuer par le mainteneur** : clés provisoires `104-…` (comme les
clés `tva8-…` de l'Epic 88 avant l'attribution de son numéro) ; à l'attribution, fiches et registre se renomment, et la
migration garde son nom d'origine (P8). Story « Comptabiliser et payer » (TVA-4.3) de la conception de la TVA
opposable, sortie de l'Epic 84 avec l'accord du mainteneur (registre de l'Epic 84, C-0-3 et C-0-11). Branche
`epic/tva-4b-comptabiliser`, partie de la tête de `epic/tva-4-depots` (`75f6a73c5` : Epics 81, 82, 88-gels, une partie
de l'Epic 83, et les stories 84-1 à 84-5 de l'Epic 84 ; 84-6a, 84-6b et 84-7 encore à développer). L'epic n'entre dans
`main` que terminé, après l'Epic 84 ou avec lui.

**Source** : la conception finale de la TVA opposable (document hors dépôt) — § 0 (principes 5 et 6), § 3.2
(concordance : « une écriture de décompte d'une autre période »), § 4 (corrections : seul le delta se comptabilise),
**§ 6.1, § 6.2 et § 6.3** (dépôt, pièces, comptabiliser et payer), § 7.2 (le plus strict l'emporte), § 9, § 11,
§ 12 section *TVA-4* (ligne 4.3) — et ses notes de droit (art. 86 al. 1 LTVA : paiement dans les 60 jours ; art. 87 :
intérêt moratoire ; art. 88 al. 4 : intérêt rémunératoire d'un remboursement). Les fiches recopient ce qu'elles en
retiennent : elles font foi pour le développement.

**Type de release** : `b` — **une migration** (DDL seul, non breaking, `kesh_version_min_required` inchangé) et des
**changements de contrat limités, additifs** (nuancé le 2026-12-10 après les validations) : routes neuves ; refus neufs
limités aux objets neufs (l'écriture de décompte appartient au décompte, son `PUT` et son `DELETE` directs sont refusés
— motif `OWNED_BY_VAT_RETURN` — comme ceux d'une écriture de facture) ; ⚠️ mais aussi des **valeurs neuves dans des
listes fermées existantes** (motif de blocage `OWNED_BY_VAT_RETURN`, genre d'écart de concordance
`SETTLEMENT_ENTRY_OF_OTHER_PERIOD`, genre de justificatif d'écriture, sorte de proposition `vat_liability`, valeur
`nature` de l'outil MCP des postes ouverts, type de document `vatReturn`) et des **champs jusqu'ici toujours nuls qui se
remplissent** (`rfReference`, `amountDue`, `settlementEntryId` d'un décompte ; champs `paymentEntryId`,
`paymentDueDate`, `paymentStatus`, `interestFrom` ajoutés au détail). Un client qui traite ces listes comme fermées
doit prévoir la valeur inconnue : à écrire en tête des notes de version.
L'epic sort avec l'Epic 84 ou après lui.

## Principes retenus de la conception

1. **Kesh propose, l'utilisateur confirme** : l'écriture de décompte est une proposition (aperçu, date, comptes) que
   l'utilisateur confirme ; la référence RF et le montant lus dans le PDF du portail sont une proposition ; le
   paiement est **proposé** au rapprochement bancaire par la référence RF et le montant, jamais rapproché d'office.
2. **Une écriture par décompte, datée de la fin de la période** : en méthode effective, le mouvement **déclaré** (les
   lignes comptées de l'instantané, `vat_return_lines`) sur la TVA due et l'impôt préalable passe au compte de
   décompte (rôle `VatSettlement`). Le solde du compte de décompte est la dette envers l'AFC, ou la créance d'un
   remboursement. Cette écriture se passe à chaque période (elle remplace une écriture de clôture annuelle).
3. **Rectificatif et concordance : seul le delta** se comptabilise — ce qui manque entre l'instantané de la version et
   ce que les écritures de décompte déjà passées pour la période (ou l'année) ont porté (C-0-4).
4. **TDFN et taux forfaitaire** : l'impôt calculé passe au compte de décompte contre un compte de produit ou de charge
   choisi. **Branché par l'Epic 86** : dans cet epic, la proposition le dit et ne propose rien (C-0-6).
5. **Le PDF du portail est le justificatif** de l'écriture de décompte : les pièces du dépôt (84-6a) s'affichent
   comme justificatifs de l'écriture (`GET /api/v1/journal-entries/:id/documents`).
6. **Un seul moteur de gels** : l'écriture de décompte et son annulation passent par `edit_permission` (Epic 88) ;
   aucun geste ne contourne les verrous existants (verrou de période, exercice clos, gel de compte, décompte déposé).
7. **Générique** : toutes les périodicités, convenu et reçu (le reçu ne change rien au décompte : les rôles différés
   ne sont jamais comptés, Epic 87), toutes les sortes de dépôt (`initial`, `correction`, `annual`) ; aucun nom de code
   du jeu suisse en dur ; signaler, jamais bloquer, sauf certitude.

## Noms partagés (contrat de l'epic — une fiche qui s'en écarte le dit et le motive)

**Migration** (104-1, une seule) : `crates/kesh-db/migrations/20261215000001_vat_return_payment.sql` —
`vat_returns.payment_entry_id BIGINT NULL`, clé étrangère vers `journal_entries(id)` `ON DELETE RESTRICT`, index ;
et **`vat_return_settlement_cancellations`** (historique des comptabilisations annulées : `id`, `company_id`,
`vat_return_id`, `journal_entry_id` — l'écriture de décompte annulée —, `reversal_entry_id` — sa contre-passation —,
`cancelled_at`, `cancelled_by` ; clés étrangères `ON DELETE RESTRICT` ; aucune suppression), pour que la concordance
reconnaisse toujours une écriture de décompte annulée et son inverse (C-0-11) ; DDL seul. `settlement_entry_id`, `rf_reference` (contrainte `chk_vat_returns_rf_reference` déjà posée) et
`amount_due` sont déclarées par la migration de l'Epic 84 (`20261211000001_vat_returns.sql`, lignes 67, 69, 75) et
restent telles quelles (P8).

**Propriété des écritures** : variante **`DocumentKind::VatReturn`** (`crates/kesh-db/src/repositories/journal_entries.rs`,
`enum DocumentKind`), motif de contre-passation `OwnedByVatReturn`, pour `vat_returns.settlement_entry_id` ; la
justification provisoire de `crates/kesh-db/tests/journal_entries_modification.rs` (« déclarée, jamais écrite dans
l'Epic 84 ») est remplacée (entrée 8 des issues à ouvrir de l'Epic 84, traitée ici). L'écriture de paiement reste
possédée par sa transaction bancaire (`bank_transactions.matched_entry_id`) ; `payment_entry_id` la désigne.

**Routes** (préfixe `/api/v1/vat-returns/{id}`) :
- `GET …/settlement` — proposition de l'écriture de décompte (lignes, date proposée, delta, avertissements) et, si
  elle existe, l'écriture passée ;
- `POST …/settlement` — passer l'écriture proposée (`{ version, date?, roundingAccountId? }`), Comptable ou
  Administrateur ;
- `DELETE …/settlement` — annuler la comptabilisation (contre-passation, C-0-5) ;
- `GET …/payment/proposal` — référence RF et montant lus dans le PDF du portail (proposition) ;
- `PUT …/payment` — référence RF et montant confirmés (`{ version, rfReference, amountDue }`) ; nom réservé par le
  fichier d'epic de l'Epic 84.

Le rapprochement bancaire propose le paiement par ses routes existantes (`/api/v1/reconciliation/…`) : une sorte de
proposition neuve, **`vat_liability`** (dette ou créance envers l'AFC), dont la cible est un décompte déposé —
générique pour que l'Epic 87 y branche les acomptes (`vat_instalments`) sans route neuve.

**Refus** (codes stables) : `409 VAT_RETURN_NOT_FILED` (comptabiliser ou payer un brouillon), `409
VAT_RETURN_ALREADY_SETTLED`, `409 VAT_RETURN_NOT_SETTLED` (annuler ce qui n'est pas comptabilisé), `409
VAT_SETTLEMENT_PAID` (annuler une comptabilisation dont le paiement est rapproché), `409 VAT_RETURN_PAID` (changer la
référence ou le montant d'un décompte payé), `409 VAT_SETTLEMENT_METHOD_NOT_SERVED` (TDFN, taux forfaitaire, jusqu'à
l'Epic 86), `400 VAT_RF_REFERENCE_INVALID` (ISO 11649), `400 VAT_SETTLEMENT_ACCOUNT_MISSING` (aucun compte de rôle
`VatSettlement` utilisable), `409 VAT_RETURN_SUPERSEDED_MISSING` (un rectificatif dont la version remplacée manque
n'a pas de montant à comparer, 104-3, C-3-29) ; les refus des gels existants (`PERIOD_LOCKED`, exercice clos, `ACCOUNT_FROZEN`,
`VAT_RETURN_FROZEN`…) inchangés ; `404 VAT_RETURN_NOT_FOUND` (Epic 84, C-0-10). Les fiches précisent et peuvent
ajouter un code, en le disant.

**Audit** : `vat_return.settled`, `vat_return.settlement_cancelled`, `vat_return.payment_set` (nom réservé par l'Epic
84), `vat_return.paid` (rapprochement accepté), `vat_return.payment_cancelled` (rapprochement annulé).

## Stories

| Story | Contenu | Issues | Migration | Dépend de |
|---|---|---|---|---|
| 104-1 — L'écriture de décompte, côté serveur | migration ; calcul pur (kesh-core) des lignes proposées depuis l'instantané, par compte de TVA, contre le compte de décompte ; écart d'arrondi aux 5 centimes sur un compte choisi ; delta d'un rectificatif ou d'une concordance ; `GET`/`POST`/`DELETE …/settlement` ; propriété `DocumentKind::VatReturn` ; gels ; audit ; RBAC ; TDFN et forfait signalés | refs #397 | **oui** | 84-1, 84-3a, 84-4a, 84-5 |
| 104-2 — L'écriture de décompte dans la concordance et comme pièce | concordance (83-3a) : l'écriture de décompte de la période exclue du mouvement comparé, celle d'une autre période listée comme écart ; justificatifs : les pièces du dépôt rendues par `GET /journal-entries/:id/documents` pour l'écriture de décompte ; `.keshbackup` relu (rien de neuf à emporter, à vérifier) | refs #397 | non | 104-1, 83-3a, 84-6a |
| 104-3 — Référence RF et montant à payer, côté serveur | `PUT …/payment` (contrôle ISO 11649, montant signé, verrou optimiste, audit) ; `GET …/payment/proposal` (lecture du texte du PDF du portail : proposition) ; écart au montant calculé (chiffres 500/510) signalé | refs #397 | non | 84-1, 84-3a, 84-6a |
| 104-4 — Le paiement proposé au rapprochement, côté serveur | proposition `vat_liability` (référence RF dans la référence structurée ou le texte de la transaction, montant, sens : paiement ou remboursement) ; acceptation : écriture banque ↔ compte de décompte, `payment_entry_id` posé ; annulation du rapprochement qui le retire ; lots en `failed[]` ; audit ; cible générique pour les acomptes (Epic 87) | refs #397 | non | 104-1, 104-3 |
| 104-5 — L'écran du décompte : comptabiliser et payer | sur le décompte déposé (84-3b) : *Comptabiliser* (aperçu de l'écriture, date, compte d'arrondi, confirmation), lien vers l'écriture, annulation ; panneau *Paiement* (référence RF et montant, proposition du PDF, écart signalé, statut ouvert, payé, en retard ou rien à payer, échéance du paiement à 60 jours) ; manuel ; captures ; E2E | refs #397 | non | 104-1, 104-3, 84-3b, 84-6b |
| 104-6 — Le rapprochement et l'écriture de décompte à l'écran | proposition `vat_liability` à l'écran de rapprochement (libellé, décompte visé, acceptation ; libellé unique `vatLiabilityTargetLabel`, C-0-16) ; postes ouverts (type `vatReturn`) ; bloc des écritures de décompte exclues à la concordance ; fiche d'écriture : « écriture de décompte de la période … », pièces du dépôt comme justificatifs ; écart « écriture de décompte d'une autre période » à l'écran de concordance ; manuel ; captures ; E2E | refs #397 | non | 104-1, 104-2, 104-4, 104-5, 84-4b, 84-6b |
| 104-7 — Solde | dette des stories (plafond ci-dessous) ; manuel et `docs/api-external.md` relus d'un tenant ; notes de version assemblées | closes #397 (porté par la PR) | non | toutes |

**Sept stories**, solde compris : epic de fonctionnalité nouvelle, au-delà de la borne de six des epics de correction,
ce que ce kickoff déclare (§ *Travailler à plusieurs développeurs*) ; découpage serveur, puis écran, fait au kickoff ;
aucune fiche ne se découpe davantage sans accord de l'orchestrateur.

**Ordre de développement** : 104-1, 104-3 (parallélisables : l'un ne touche pas l'autre), 104-2, 104-4,
104-5, 104-6, 104-7. Les fiches se valident en parallèle ; le développement attend la fusion de 84-6a dans
`epic/tva-4-depots` pour 104-2 et 104-3 (lecture des pièces), et se reprend de cette branche avant.

## Story de solde — plafond

**Plafond : 2 issues** de dette des stories de l'epic. Les LOW de revue dans le périmètre se corrigent dans la story
(règle du mainteneur du 2026-11-27) ; le reste s'ouvre en issue (« on trace toujours »).

## Issues peu coûteuses des modules touchés

Aucune liste relue au kickoff (pas d'accès à GitHub pour ce travail) ; demandée au mainteneur dans le message de
début. Si elle arrive, 104-7 en prend une parmi les P3 et P4 du rapprochement bancaire ou des écrans de TVA.

## Interfaces avec les autres epics

- **Epic 84** (même release ou précédente) : tables `vat_returns`, `vat_return_lines`, `vat_return_documents` ;
  instantané `figures` et `vat_return_lines` (une ligne par ligne comptée, chiffre et taux, C-1-1) ; statuts et
  `revision` ; delta par chiffre du rectificatif (84-4a) et de la concordance (84-5, `declaredDelta`) ; pièces
  `portal_pdf` (84-6a) ; écran du décompte (84-3b) et panneau des pièces (84-6b).
- **Epic 83** : concordance (83-3a, `crates/kesh-core/src/accounting/vat_concordance.rs`), qui ne connaît pas encore
  l'écriture de décompte (vérifié au kickoff : aucune occurrence de « décompte » au sens de l'écriture dans ce module).
- **Epic 86 (TDFN)** : branche l'écriture contre un compte choisi ; 104-1 lui laisse un point d'entrée nommé dans la
  fiche (variante de méthode, refus `VAT_SETTLEMENT_METHOD_NOT_SERVED` à lever).
- **Epic 87** (acomptes, `vat_instalments`) : paye ses acomptes par la proposition `vat_liability` de 104-4 (cible
  « acompte ») ; les acomptes payés au débit du compte de décompte s'imputent d'eux-mêmes sur le solde ; l'écran du
  décompte annuel montre « reste à payer » (Epic 87, 87-5b).

## Fichiers communs (déclarés au kickoff)

| Fichier ou module | Stories | Autres epics connus |
|---|---|---|
| `crates/kesh-db/migrations/`, `test-schema/`, `migrations.sha384`, `docs/migrations-idempotence-audit.md` | 104-1 | 84 ; 85, 86, 87 à venir ; tout epic à migration ; compteurs recomptés après fusion |
| `crates/kesh-db/src/repositories/journal_entries.rs` (`DocumentKind`, `document_owners`, `reversal_blockers`), `crates/kesh-db/tests/journal_entries_modification.rs` | 104-1 | 81, 82, 84, 88 ; 51 |
| `crates/kesh-db/src/repositories/vat_returns.rs`, `crates/kesh-db/src/entities/vat_return.rs`, `crates/kesh-api/src/services/depots_tva.rs`, routes `vat_returns` | 104-1, 104-3, 104-4 | 84 |
| `crates/kesh-core/src/accounting/` (calcul de l'écriture, concordance) | 104-1, 104-2 | 83, 84, 86 |
| `crates/kesh-reconciliation/` (module neuf `vat_liability.rs`), `crates/kesh-db/src/repositories/{reconciliation,reconciliation_cancel,vat_liabilities}.rs`, `crates/kesh-api/src/routes/reconciliation*.rs`, `crates/kesh-api/tests/{bank_account_closed_inventory,audit_label_registry}.rs` | 104-4 | 74, 87 |
| `GET /journal-entries/:id/documents` (`kesh-report/src/documents.rs` et sa route) | 104-2 | 41, #1609 |
| `crates/kesh-api/src/lib.rs` (registres de routes), `audit_route_registry.rs`, `audit_labels.rs`, `admin_pat_denied_e2e.rs`, `dates_recues_garde.rs` | 104-1, 104-3 (104-4 : `audit_labels.rs` seulement, sans route ni date reçue) | 84, 87 |
| `frontend/src/lib/features/vat…/` (écran du décompte), écran de rapprochement, fiche d'écriture | 104-5, 104-6 | 83, 84, 87 |
| catalogues i18n (quatre locales), `sitesTotal` de `i18n-keys.test.ts` | toutes | tous : un bloc par story, compteur recompté |
| `docs/manual/fr/…` (chapitre TVA), `docs/api-external.md` | toutes | tous ; PDF régénérés à la release seulement |
| `sprint-status.yaml`, registre des choix | toutes | un bloc par epic |

**Ordre des migrations, constat du 2026-12-14 (gates de fin d'epic)** — relevé par `git ls-tree` des branches
voisines : `20261212000001_remember_device.sql` (`origin/story/2067-rester-connecte` : `ALTER TABLE refresh_tokens`,
`ALTER TABLE _kesh_installation_settings`), `20261212000002_difference_rounding_threshold.sql`
(`origin/epic/101-corrections-0270` : `ALTER TABLE company_invoice_settings`) et `20261214000001_vat_documents.sql`
(Epic 85, branches locales `story/85-2` à `story/85-7b`, même contenu : `ALTER TABLE` de `company_invoice_settings`,
`contacts`, `products`, `invoices`, `invoice_lines`, `credit_notes`, `credit_note_lines`, `supplier_invoices`,
`supplier_invoice_lines`, clés vers `vat_codes`). Aucune version ne collisionne avec la nôtre,
`20261215000001_vat_return_payment.sql` (aucune autre branche ne porte ce numéro), qui passe après les trois. La nôtre ne
touche que `vat_returns` (colonne `payment_entry_id`, `UNIQUE` sur `settlement_entry_id`) et sa table neuve
`vat_return_settlement_cancellations`, avec des clés vers `companies`, `journal_entries`, `users`, `vat_returns` : aucune
des trois ne lit ni n'altère ces tables, et la nôtre ne lit ni n'altère les leurs. À noter pour l'intégration des
Epics 85 et 101 entre eux (hors de cet epic) : les deux altèrent `company_invoice_settings`.

## Reprises pour l'epic d'écran (écarts à la charte d'interface)

Relevés au développement de 104-6 (2026-12-13), contre la charte d'interface de `main` (PR #2081) ; déjà portés au
fichier des écarts de la charte (`charte-interface-ecarts.md`), à rattacher à l'epic d'écran qui l'appliquera :
`/reconciliation` (NA4, CO1, CO3, BO5, TA4) ; fiche d'écriture (TE3, EP1) ; tableau de la concordance (TA1) ; postes
ouverts (CO1, TA1). 104-6 suit la charte pour ce qu'elle ajoute (badge « TVA » par `StatusBadge`, ton neutre, C-6-17)
sans reprendre les écrans existants. Revue de code P1 de 104-6 (L6) : P1/EP5 — le bandeau de l'écriture de décompte
sur sa fiche (`entry-vat-settlement`) et l'avertissement « décompte non comptabilisé » du panneau de paiement d'un
décompte (Q-0-5) sont des éléments faits main, le composant `Notice` n'existant pas encore ; à reprendre quand l'epic
d'écran le créera. P3 — le badge « TVA » neutre (gris) diffère des badges règle (bleu) et facture fournisseur (ambre)
faits main de `/reconciliation`, écart déjà au fichier des écarts (CO1/CO3).
Revue de code P1 de 104-7 (L1) : deux des trois captures du recodage (Epic 82) sont prises par les E2E existants
(`tva-recodage-apercu.png`, `tva-recodage-appariement.png`) ; la troisième, `tva-recodage-compte-rendu.png`
(`ecritures-comptables.tex`, « le compte rendu, avec une écriture refusée et le rejeu de l'accusé »), n'a pas d'état
correspondant dans `vat-recoding.spec.ts` (son compte rendu n'a aucune écriture refusée, et la capture pleine page
de l'accusé superpose l'en-tête fixe) : à prendre par l'epic d'écran, ou sa légende à récrire ; le manuel garde
l'emplacement vide d'ici là.

## Notes de version

*Assemblées par la Story 104-7 (AC-11) depuis les « Notes de version » des fiches 104-1 à 104-7, dédoublonnées ;
le `CHANGELOG.md` s'écrit à la release, depuis ce texte. La tête suit le* Type de release *ci-dessus.*

- ⚠️ **Sauvegarde complète avant la mise à jour** (base, `.keshbackup` **et** dossier des documents). La release porte
  une migration, `20261215000001_vat_return_payment` : une colonne `vat_returns.payment_entry_id` et une table
  d'historique `vat_return_settlement_cancellations`, DDL seul, non breaking, `kesh_version_min_required` inchangé ;
  comme toute migration, la version précédente refuse de démarrer sur une base qui la porte. Retour : la sauvegarde.
  Le `.keshbackup` emporte la table et la colonne neuves ; une sauvegarde d'avant la migration se réimporte, avec un
  historique d'annulations vide.
- ⚠️ **Contrat de l'API : ajouts, et des valeurs neuves dans des listes fermées.** Routes neuves (ci-dessous). Refus
  neuf limité à un objet neuf : l'écriture de décompte appartient à son décompte, son `PUT`, son `DELETE`, sa
  contre-passation directe et la pose d'un code TVA sont refusés (`409 OWNED_BY_VAT_RETURN`), comme ceux d'une écriture
  de facture. **Champs jusqu'ici toujours nuls qui se remplissent** : `amountDue` et `rfReference` du décompte (par la
  confirmation du paiement), `settlementEntryId` (par la comptabilisation). **Champs ajoutés** : `paymentEntryId`,
  `paymentDueDate`, `paymentStatus`, `interestFrom`, `settlementPending` au détail d'un décompte ; `vatSettlement` et
  `vatSettlementCancelledOf` à `GET /journal-entries/{id}` ; `settlementEntries` et `settledVatReturn` à la
  concordance. **Valeurs neuves de listes fermées**, qu'un client strict doit accepter : motif de blocage
  `OWNED_BY_VAT_RETURN` ; genre d'écart de concordance `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` ; genre de justificatif
  d'écriture `vatReturnDocument` ; type de pièce et `nature` `vatReturn` des postes ouverts (outil MCP
  `kesh_postes_ouverts` compris) ; `candidateType`, `type` d'acceptation et `kind` d'annulation `vat_liability` au
  rapprochement.
- ⚠️ **Limites assumées** : la méthode des taux de la dette fiscale nette et celle des taux forfaitaires ne sont pas
  encore comptabilisées (refus nommé `VAT_SETTLEMENT_METHOD_NOT_SERVED`, message à l'écran) — leur paiement, lui, se
  propose comme un autre ; un paiement groupé de plusieurs décomptes n'est pas proposé ; Kesh signale l'intérêt
  moratoire ou rémunératoire, il ne le calcule pas.

### Ajouté

- **Comptabiliser un décompte de TVA déposé**, à l'écran (*Mensuel* → *Décompte TVA*, *Comptabiliser…*) et par
  l'API (`GET`, `POST`, `DELETE /api/v1/vat-returns/{id}/settlement`) : Kesh propose l'écriture de décompte — TVA due
  et impôt préalable déclarés passés au compte de décompte, écart d'arrondi aux 5 centimes sur un compte choisi,
  datée de la fin de la période (déplacée, et dit, par un exercice clos, un verrou ou un gel) —, et, pour un
  rectificatif ou une concordance annuelle, le seul delta ; l'utilisateur voit l'aperçu, confirme, et peut annuler par
  contre-passation datée de l'écriture. Lien vers l'écriture passée. Les avertissements de la proposition (date
  déplacée, date hors de la période, lignes qui ne concordent pas, version précédente non comptabilisée, période déjà
  couverte par une concordance, ligne sur un compte sans rôle de TVA) **signalent, sans refuser**. Confirmer passe
  l'écriture vue : la proposition porte une empreinte (`fingerprint`), et si elle a changé entre-temps, Kesh refuse
  (`409 VAT_SETTLEMENT_PROPOSAL_CHANGED`) en rendant la nouvelle proposition (`details.proposal`), sans rien passer.
- **La référence RF et le montant à payer** d'un décompte déposé : `PUT /api/v1/vat-returns/{id}/payment` et le
  panneau *Paiement* les enregistrent (référence contrôlée selon ISO 11649, montant à payer ou à recevoir) et
  signalent, sans refuser, un écart avec le montant calculé ; `GET /api/v1/vat-returns/{id}/payment/proposal` et
  *Proposer depuis le PDF du portail* les proposent d'après le PDF joint au dépôt, sans rien enregistrer. Une fois le
  paiement rapproché, ils ne se changent plus.
- **Échéance et statut du paiement** au détail du décompte et à l'écran : 60 jours après la fin de la période (art. 86
  al. 1 LTVA), fin février en périodicité annuelle, aucune pour une concordance annuelle, 60 jours après le dépôt pour
  un remboursement ; un rectificatif garde l'échéance de sa période ; statut ouvert, payé, en retard ou rien à payer ;
  premier jour de retard (`interestFrom`) ; aucun intérêt calculé.
- **Payer le décompte par le rapprochement bancaire** : le débit qui paie l'AFC — ou le crédit qui rembourse — est
  **proposé** avec le décompte qu'il vise, reconnu par le montant confirmé et la référence RF (facultative : un
  remboursement se propose par son montant) ; jamais rapproché d'office. L'accepter passe l'écriture banque ↔ compte
  de décompte et marque le décompte payé ; annuler le rapprochement défait les deux. Un écart de montant est signalé
  dans son sens. Un décompte déposé pas encore comptabilisé est proposé aussi, avec un avertissement et un lien vers
  *Comptabiliser* (de même sur le panneau de paiement).
- **Concordance** : l'écriture de décompte datée dans la période de son décompte, et une comptabilisation annulée avec
  son inverse, sont écartées de la comparaison et nommées à part ; une écriture de décompte datée d'une autre période
  paraît comme écart, avec un lien vers son décompte.
- **Fiche d'écriture et justificatifs** : l'écriture de décompte se reconnaît (« Écriture de décompte de la TVA —
  période »), mène au décompte, dit pourquoi elle ne se modifie pas, et montre le PDF du portail et les autres pièces
  du dépôt comme justificatifs (`hasDocuments` au journal et au grand livre) ; aux postes ouverts, une ligne du compte
  de décompte renvoie à son décompte.
- **Audit** : `vat_return.settled`, `vat_return.settlement_cancelled`, `vat_return.payment_set`, `vat_return.paid`,
  `vat_return.payment_cancelled`, au nom de la clé d'API le cas échéant.

### Modifié

- L'écriture de décompte appartient à son décompte (`409 OWNED_BY_VAT_RETURN`) ; l'écriture d'une comptabilisation
  annulée et sa contre-passation n'offrent plus *Modifier les attributs*.
- `amountDue` et `rfReference` du décompte portent les valeurs confirmées (`null` avant) ; aucun champ retiré.
- Documentation : le manuel utilisateur, le manuel d'administration et le contrat de l'API relus d'un tenant contre
  le code de l'epic (comptabiliser, payer, rapprocher) ; taux écrits « 8,1 % » dans le manuel. Le manuel dit aussi
  que l'annulation d'une pièce d'une période dont le décompte est déposé dans Kesh est refusée jusqu'à la réouverture
  du décompte, dont le rectificatif reprend l'écart, et que l'écriture de décompte prend le compte du rôle
  « Décompte TVA » du plan comptable, non le compte de décompte de la page Facturation.

### Corrigé

- La comptabilisation d'une version rouverte ou remplacée — qui a bien été déposée — ne dit plus « ce décompte n'est
  pas déposé » : le refus `VAT_RETURN_NOT_FILED` dit qu'elle est rouverte (son rectificatif se comptabilise) ou
  remplacée (le rectificatif déposé se comptabilise) ; code et `details` inchangés.
- L'annulation d'une comptabilisation dont le paiement est rapproché renvoie au détail de l'import bancaire, où se
  trouve *Annuler le rapprochement*, et non à l'écran de rapprochement ; l'aide des écritures de décompte écartées
  de la concordance dit qu'elles sortent de la comparaison, non du grand livre.

## Décisions du mainteneur

- Comptabiliser et payer sort de l'Epic 84 dans un epic à part (accord transmis le 2026-12-08) ; la référence RF et le
  montant suivent cet epic (C-0-11 de l'Epic 84) ; conception générique ; signaler, jamais bloquer, sauf certitude ;
  un décompte déposé gèle ses écritures.

## Choix du kickoff (orchestrateur)

Au registre `_bmad-output/implementation-artifacts/epic-104-choix-autonomes.md` : C-0-1 à C-0-9, questions Q-0-1 à
Q-0-3.
