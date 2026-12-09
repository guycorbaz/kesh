# Story 96-1-lot-reglement-arrondi : un lot de paiement refuse une facture fournisseur au total sous le centime

Status: done

*Fiche rédigée le 2026-12-07 (Opus 5.5), reprise le même jour (agent de rédaction, Sonnet 5.5) après la décision de Guy. Workflow `bmad-create-story`, sans développement. Worktree `/home/gcorbaz/devel/kesh-e96`, branche `epic/96-corrections-p2` (la story se développera sur `story/96-1-lot-reglement-arrondi`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`. Release visée : v0.26.0 (provisoire). Issue : **#1844 (P2, `bug`, milestone v0.26.0)**. Ex-89-2.*

**Décision de Guy du 2026-12-07 : refuser, dans un lot de paiement, une facture fournisseur dont le total est sous le centime, avec un message qui dit comment la corriger.** C'est le remède B de la première rédaction ; le remède A (écart écrit au compte de différences d'arrondi) est écarté, ainsi que C (écart aux créanciers).

## Story

En tant que Project Lead qui paie ses fournisseurs par un fichier pain.001, je veux que **Kesh refuse de mettre dans un lot une facture dont le total a plus de deux décimales**, et me dise comment la corriger, pour que le règlement du lot écrive au compte de la banque exactement le montant que la banque débite (la somme des `InstdAmt`) et que chaque débit du relevé puisse se rapprocher de son écriture.

## Qui est réellement touché

- **Seules des factures fournisseur saisies avant la v0.17.0, ou restaurées d'une sauvegarde qui en porte, ont un total sous le centime.** Depuis la 0.17.0, chaque ligne tombe au centime (`purchase_line_total`, `crates/kesh-core/src/accounting/purchase.rs:56-69`, appelé par `purchase_lines_form`, `crates/kesh-db/src/repositories/supplier_invoices.rs:392`), la TVA est arrondie par ligne, et la revalidation d'une telle facture est refusée tant que ses lignes ne sont pas au centime (manuel, `factures-fournisseurs-et-paiements.tex` l. 513-515). **Aucun geste d'aujourd'hui n'en crée** (un seul `INSERT INTO supplier_invoices`, `:945`, passe par `purchase_lines_form` ; la complétion d'un document importé aussi). Il n'y a donc **aucun chemin d'ajout ou de modification de lignes à garder** : le refus se place à un seul endroit.
- **Le geste qui produit le défaut** : mettre une telle facture dans un lot, créer le lot, télécharger le fichier, confirmer. Le fichier et le total du lot portent le montant arrondi au centime (`instructed_amount`, `crates/kesh-payment/src/pain001/mod.rs:131`, demi-centime loin de zéro) ; le règlement écrit au compte de la banque le TTC exact (`pay_in_tx_as`, `supplier_invoices.rs:2698-2711`, la même variable `ttc` des deux côtés). L'écart est d'au plus un demi-centime par facture, **dans un sens ou dans l'autre** (100.0040 s'écrit 100.00 au fichier, 100.0050 s'écrit 100.01 : l'écart s'additionne ou se compense sur le lot, comme le dit le manuel), et le débit du relevé ne se rapproche d'aucune écriture : le rapprochement exige l'égalité exacte (`reconciliation_link.rs`, condition 3).
- **La saisie actuelle le permet encore** : `create_batch` ne contrôle pas le total (`validate_invoice_for_batch`, `payment_batches.rs:~560-700`). Le manuel écrit le défaut comme une limite (`factures-fournisseurs-et-paiements.tex` l. 509-514 et 822-834).
- **Les lots déjà créés** avec une telle facture ne changent pas (voir § *Un lot déjà créé*).

## Vérification préalable : le défaut est-il déjà corrigé ?

Relu au code de la branche le 2026-12-07 : **non, il est présent.** `gh issue view 1844` : ouverte, `bug`, `P2`, milestone `v0.26.0`, aucun commentaire. `confirm_batch` (`payment_batches.rs:733`, étape (3), l. 796-804) appelle `pay_in_tx` sans montant ; `create_batch` n'accepte que `NOT_FOUND`, `NOT_OPEN`, `NO_PAYMENT_COORDINATES`, `ALREADY_IN_GENERATED_BATCH`, `SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH`, IBAN invalides, écriture d'achat mal formée et compte de créance (`validate_invoice_for_batch`).

## Le remède retenu

**Où refuser : à la création du lot, par `validate_invoice_for_batch` (`crates/kesh-db/src/repositories/payment_batches.rs`), seul site.** La facture est lue `FOR UPDATE` avec son `total_amount` (déjà dans la ligne lue, `:~590`). Si `total_amount != kesh_payment::pain001::instructed_amount(total_amount)` (**la fonction du fichier**, jamais une règle recopiée ; comparaison décimale, l'échelle n'y compte pas), la facture va dans `failed[]` :

- **Code constant : `SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME`**, `details: { "totalAmount": "100.0040" }` (le total exact, à quatre décimales). Le pattern *FailedProposal* du CLAUDE.md s'applique : erreur propre à une facture, la requête rend **200**, les autres factures du lot sont créées ; l'identifiant métier est `supplierInvoiceId`.
- **Ordre des gardes** : après la retenue par un autre lot (`ALREADY_IN_GENERATED_BATCH`, `SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH`), avant la validation des IBAN. Une facture déjà dans un lot dit d'abord cela ; un test fige l'ordre.
- **Le refus nomme la facture** : l'écran des lots affiche déjà « Factures non incluses : *numéro de la facture* — *libellé du motif* » (`frontend/src/routes/(app)/payment-batches/+page.svelte:293-297`, `supplierInvoiceShortLabel`) ; le libellé neuf s'y ajoute (`failedItemLabel`, `frontend/src/lib/features/payment-batches/payment-batch-helpers.ts`). L'API nomme la facture par `supplierInvoiceId`.
- **La facture reste proposée à la sélection** (case à cocher de la liste des factures à payer, `+page.svelte:226-232`) : l'écran de sélection ne connaît pas le total au centime près (à vérifier : le total est dans la liste des factures, `SupplierInvoiceListItemResponse`), et la désactiver demanderait un état de plus. **Simplest : le refus à la création, avec son message, suffit** ; une case désactivée est une amélioration possible, hors de cette fiche.

**Texte du refus (français ; le même sens en DE, IT, EN, quatre catalogues) :**

> Total de { $amount } : plus de deux décimales (facture saisie avant la version 0.17.0). Repassez-la en brouillon, corrigez-la au centime, puis revalidez-la avant de la mettre dans un lot.

`{ $amount }` = `details.totalAmount`, le total **exact** (à quatre décimales : l'écran des lots montre 100.00 pour 100.0040, le libellé dit pourquoi la facture est refusée).

> DE : Gesamtbetrag { $amount }: mehr als zwei Dezimalstellen (vor Version 0.17.0 erfasste Rechnung). Setzen Sie sie auf Entwurf zurück, korrigieren Sie sie auf den Rappen genau und validieren Sie sie erneut, bevor Sie sie in einen Zahlungsstapel aufnehmen.
> IT : Totale { $amount }: più di due decimali (fattura registrata prima della versione 0.17.0). Riportatela in bozza, correggetela al centesimo e convalidatela di nuovo prima di inserirla in un lotto di pagamento.
> EN : Total { $amount }: more than two decimals (invoice entered before version 0.17.0). Set it back to draft, correct it to the cent, then validate it again before adding it to a payment batch.

Clé : `payment-batches-failed-supplier-invoice-total-not-at-centime` (écrite en toutes lettres, jamais construite par gabarit, comme les neuf autres du fichier).

**Comment corriger une telle facture** (le manuel l'écrit déjà, l. 515-533 : *la corriger au centime*, selon son état : validée → repasser en brouillon, corriger, revalider ; payée → annuler le règlement d'abord ; exercice clôturé → réouverture par un administrateur ; dans un lot pain.001 → annuler le lot ou libérer la facture ; réglée par un compte interne). Le message résume la voie la plus courante (facture validée) ; le manuel renvoie aux autres.

**Aucune migration.** Aucun changement de route ; un **cas neuf de `failed[]`** d'une route existante : ajout (`c`) mais un refus qu'une requête acceptée auparavant n'avait pas : ⚠️ aux notes de version, au titre « correction d'un comportement qui écrivait faux ».

## Un lot déjà créé avec une telle facture

**À la confirmation, rien ne change** : `confirm_batch` règle chaque facture à son TTC exact, comme aujourd'hui. Refuser la confirmation piégerait un lot dont le fichier a peut-être déjà été téléchargé et transmis à la banque. Le plus simple, retenu par défaut : **une phrase au manuel** (le lot créé avant cette version garde l'écart d'au plus un demi-centime par facture au compte de la banque jusqu'à la correction de la facture, comme le manuel le dit déjà l. 513-514 ; cas rare écrit et non codé, règle du 2026-12-04) — les l. 822-833 du manuel disent déjà l'effet et sont **réécrites** pour dire aussi que les nouveaux lots refusent la facture. Question à Guy : voir Q1.

## Ce qui se lit au code (inchangé, pour la validation)

- Une seule fonction d'arrondi : `instructed_amount` (`pain001/mod.rs:131`), employée par `generate_pain001` (`:164-167`), par `create_batch` (`payment_batches.rs:396-400`, total du lot) ; `payment_batch_items.amount` garde le montant brut (`:457-464`).
- Depuis la 89-1, le fichier est figé au premier téléchargement.
- Une facture au centime : aucun écart, **aucun comportement ne change** pour elle.
- Devises : les factures fournisseur sont en CHF ; sans objet pour ce remède.

## Décisions

- **D1 (Guy, 2026-12-07)** : refuser, dans un lot, une facture au total sous le centime ; message qui dit comment la corriger. Remède A écarté.
- **D2 (orchestrateur, proposé)** : refus à la création seulement ; code `SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME` ; prédicat par `instructed_amount` ; lots déjà créés inchangés.

**Question restante à Guy.** **Q1.** Un lot déjà créé (fichier peut-être téléchargé) qui porte une telle facture garde, à sa confirmation, l'écart au compte de la banque (une phrase au manuel) : êtes-vous d'accord, ou avez-vous un tel lot dans vos livres ? *(La production n'a pas été lue.)* Les anciennes questions Q1 à Q5 (remède A, compte d'arrondi) sont **sans objet**.

## Critères d'acceptation

1. **Refus.** Lot de deux factures dont l'une a un total à 100.0050 : l'autre est créée, la première est dans `failed[]` sous `SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME`, `details.totalAmount = "100.0050"`, réponse 200. Rouge sur `main` (la facture entre dans le lot).
2. **Lot dont toutes les factures sont refusées** : pas de lot (`batch: null`), comme aujourd'hui.
3. **Facture au centime** (100.00, 100.0000) : acceptée, écritures et fichier **identiques à la v0.25.0** (non-régression).
4. **Ordre des gardes** : une facture sous le centime déjà dans un lot `generated`, ou retenue par un lot confirmé, reçoit `ALREADY_IN_GENERATED_BATCH` ou `SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH`, non le code neuf ; une facture sous le centime dont l'IBAN est invalide reçoit le code neuf (avant `INVALID_IBAN`) ; une facture sans aucune coordonnée de paiement reçoit `NO_PAYMENT_COORDINATES` (garde antérieure, l. ~606), non le code neuf.
5. **Lot existant** : lot créé **avant** que la facture ne passe sous le centime, puis la facture amenée à 100.0040 (`crates/kesh-db/tests/support/sous_centime.rs`, `amener_sous_le_centime` : lignes, total **et écriture d'achat** à 100.0040) : sa confirmation est **inchangée** ; le test affirme le **crédit de banque à 100.0040** et le `InstdAmt` du fichier à 100.00. (Un total forgé seul, sans l'écriture d'achat, réglerait 100.00 et ne prouverait rien : `purchase_payable_line` lit `ttc` sur l'écriture.)
6. **Valeurs et mutations.** Totaux testés : **100.0040** (s'arrondit vers le bas : refusé), **100.0050** (vers le haut : refusé), **100.0000** et **100.00** (acceptés). Mutations nommées, chacune doit rougir : (a) garde retirée ; (b) garde placée avant les gardes de retenue (ordre de l'AC 4) ; (c) prédicat qui ne refuse que les arrondis vers le haut ; (d) prédicat par `round_dp(2)` recopié au lieu de `instructed_amount` (une garde de source le désigne).
7. **Écran** : le refus s'affiche sous « Factures non incluses », le numéro de la facture et le libellé dans la langue de l'utilisateur ; les quatre catalogues portent la clé (`lint-i18n-ownership`, `i18n-keys.test.ts`).
8. **Manuel et notes de version** : § T3 et T4.

## Tâches

*Tests rouges d'abord, commités rouges.*

- **T0. Reprise.** Rebaser `story/96-1-…` sur l'epic. **`supplier_invoices.rs` n'est plus touché** par cette story (seul `payment_batches.rs` l'est) : le recoupement avec le contributeur TVA (Epics 81 à 88) tombe pour ce fichier ; `payment_batches.rs` n'est pas dans sa liste (à reconfirmer sur ses branches avant la synchro).
- **T1. Tests rouges et tests existants.** **Trois tests existants cassent** : l'aide `lot_a_demi_centimes` (`crates/kesh-db/tests/payment_batches_repository.rs:436`) forge le total **avant** `create_batch` et attend un lot (`.batch.expect("lot créé")`) : la garde le refuse, `batch = None`, et paniquent `generate_pain001_xml_arrondit_les_montants_a_quatre_decimales` (`:464`), `un_lot_existant_garde_son_total` (`:492`) et `les_lignes_du_lot_gardent_le_montant_brut` (`:515`). **Correctif : créer le lot AVANT de forger** (facture, ligne de lot, écriture d'achat, par `amener_sous_le_centime`), comme l'AC 5. Nouveaux tests : AC 1 à 6 dans `payment_batches_repository.rs` (il ajoute le `#[path]` vers `support/sous_centime.rs` ; ce montage ne fait que 100.0040 : pour le 100.0050 des AC 1 et 6, forger `total_amount` seul suffit, la garde ne lit que lui) ; un test de route dans `crates/kesh-api/tests/` (le 200 et le code) ; Vitest `payment-batch-helpers.test.ts` (le libellé). AC 1 doit rougir sur `main`.
- **T2. Correctif.** `validate_invoice_for_batch` : la garde (étape après la retenue) ; `payment-batch-helpers.ts` : le `case` et le libellé ; les **quatre catalogues** `crates/kesh-i18n/locales/*/messages.ftl` (fr-CH, de-CH, it-CH, en-CH) ; JSDoc de `failedItemLabel` (« Huit codes » → recompté depuis la source) ; `sitesTotal` de `i18n-keys.test.ts` (l. 1469) et `CLES_RELEVEES` de `frontend/src/lib/shared/i18n-un-repli-par-cle.test.ts` (l. 315, 527 aujourd'hui : le préfixe `payment-batches-` est compté, une clé neuve le fait rougir) recomptés depuis la source.
- **T3. Manuel** (`factures-fournisseurs-et-paiements.tex`, toute règle visible, décision du 2026-12-01) : **réécrire** les passages qui disent le défaut comme une limite (l. 509-514 « Sauf dans un lot pain.001… », l. 822-834 dont la phrase « Le règlement du lot, lui, écrit… le montant exact » et la dernière : « Une facture enregistrée avant la version 0.17.0… entre dans un lot », et la liste de la § *La corriger au centime*) et écrire :
  - Kesh **refuse** une facture au total sous le centime dans un lot : motif « Total de *montant* : plus de deux décimales… » (le libellé de l'écran, une seule formule), facture nommée, les autres factures du lot créées ;
  - **comment la corriger**, un renvoi à la liste de la § *La corriger au centime* (l. 515-533), **à laquelle s'ajoute le verrou de période** : si la date de l'achat est sous le verrou, le repassage en brouillon est refusé (manuel l. 365-367) ; un administrateur le recule d'abord (la liste ne le nomme pas aujourd'hui) ;
  - qui peut créer un lot (droits inchangés) ;
  - **ce qui n'est pas corrigé** : un lot créé avant cette version, avec une telle facture, garde l'écart d'au plus un demi-centime par facture au compte de la banque à sa confirmation (une phrase) ;
  - le règlement d'une facture depuis sa fiche et par la réconciliation est inchangé : la facture refusée dans un lot **reste payable depuis sa fiche** (`pay` n'est pas refusé), et un exercice clôturé ou un verrou de période demandent un administrateur (au manuel, non dans le libellé) ;
  - **contrat** : ce refus neuf d'une requête jusque-là acceptée est une rupture annoncée ⚠️ aux notes de version (§ *Versions de l'API*) ; un code d'erreur neuf dans `failed[]` est un ajout au contrat, mais la release qui le porte relève du `b` ; la v0.26.0 provisoire l'étant déjà, sans effet ; le numéro se décide au tag.
  PDF aplati avant de greper (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) pour la passe de revue ; DE/IT/EN plus tard ; aucun PDF commité.
- **T4. Contrat de l'API** : `docs/api-external.md` : le code neuf dans les `failed[]` de `POST /api/v1/payment-batches` (`details.totalAmount`) ; **l. 868** (la phrase du lot créé avant : l'écart ne vaut plus que pour lui) ; **l. 1402** (« lisibles, payables et annulables » : payables **hors lot pain.001**).
- **T5. Notes de version** (ci-dessous) ; pas de CHANGELOG dans la story.
- **T6. Gates.** Gate ciblé entre deux passes (`fmt`, `clippy`, `nextest -E 'binary(payment_batches_repository)'`) ; **gate complet** avant tout push (repository de `kesh-db`) ; Vitest et `npm run check` ; E2E complet au dernier commit de code ; **recette visuelle : une capture** du refus sous « Factures non incluses » (base de démonstration, thème clair, hors dépôt).
- **T7. Validation** (`bmad-create-story validate`, contexte frais, modèles alternés) et revue de code ; chaque prompt nomme le manuel, PDF compris, et exige les axes exercés.

## Notes de version (pour le CHANGELOG, v0.26.0)

> ⚠️ **Lots de paiement : une facture fournisseur au total à plus de deux décimales est refusée** ([#1844](https://github.com/guycorbaz/kesh/issues/1844)). Le fichier pain.001 débite le montant arrondi au centime alors que le règlement écrivait le total exact : l'écart restait au compte de la banque et le débit ne se rapprochait pas. Une facture enregistrée avant la version 0.17.0 dont le total a plus de deux décimales est maintenant placée dans les factures non incluses, avec le motif « Total de *montant* : plus de deux décimales » : repassez-la en brouillon, corrigez-la au centime, puis revalidez-la. Les lots déjà créés ne sont pas modifiés.

*Aucune migration ; un cas neuf d'échec par facture (`SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME`).*

## Angles morts assumés (cas rares écrits, non codés)

- **Lot déjà créé** avec une telle facture : à sa confirmation le grand livre garde le TTC exact ; l'écart reste au compte de la banque jusqu'à la correction de la facture (au manuel, l. 513-514).
- **Facture sous le centime que l'écran propose encore** à la sélection : refus à la création, pas de case désactivée.
- **Règle d'arrondi du fichier** : elle reste `instructed_amount` ; un changement futur exigerait de relire cette fiche (écrit aussi en commentaire de la fonction).
- **Compte de la banque du grand livre en devise** : sans objet pour ce remède.

## Fichiers touchés (prévus)

Production : `crates/kesh-db/src/repositories/payment_batches.rs` (`validate_invoice_for_batch`) ; `frontend/src/lib/features/payment-batches/payment-batch-helpers.ts` ; catalogues `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` ; `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex` ; `docs/api-external.md`. Tests : `crates/kesh-db/tests/payment_batches_repository.rs`, un test de route, `payment-batch-helpers.test.ts`. Lecture seule : `crates/kesh-payment/src/pain001/mod.rs`. **Modules de production : `kesh-db`, `kesh-i18n`, frontend `payment-batches`** (trois). Plus de `supplier_invoices.rs`, `errors.rs` de `kesh-db` ni de `kesh-api` : le recoupement TVA tombe.

## Change Log

- 2026-12-07 — Fiche rédigée (Opus 5.5), statut `drafted` : remède A (écart au compte d'arrondi) recommandé, questions Q1 à Q5.
- 2026-12-07 — **Décision de Guy : remède B** (refuser la facture au total sous le centime dans un lot, avec un message de correction). Fiche reprise (agent de rédaction, Sonnet 5.5) : le refus se place à `validate_invoice_for_batch` seulement (aucune voie d'ajout de lignes sous le centime depuis la 0.17.0), code `SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME`, message en quatre langues, lots déjà créés inchangés (une phrase au manuel) ; critères et tâches ramenés à ce remède ; questions Q2 à Q5 retirées, Q1 reformulée ; modules : `supplier_invoices.rs` et les `errors.rs` ne sont plus touchés. Validation à lancer.
- 2026-12-07 — **Validation P1 (Opus 5.5, 0/0/1/6)**, remédiée. Chaque prémisse relue au code : M1 vraie (`lot_a_demi_centimes` `:436` forge avant `create_batch`, appels `:466`, `:494`, `:517` ; `purchase_payable_line` lit `ttc` sur l'écriture d'achat ; `support/sous_centime.rs` existe) → trois tests nommés, lot créé avant le forgeage, AC 5 sur le crédit de banque à 100.0040 ; L1 vraie (100.0040 s'arrondit vers le bas : « dans un sens ou dans l'autre ») ; L2 vraie (le manuel l. 513-514 dit la correction de la facture, non une écriture) ; L3 vraie (verrou de période, manuel l. 365-367, ajouté à la liste) ; L4 vraie (le libellé montre le total exact, `{ $amount }`, texte en quatre langues) ; L5 vraie (lignes du manuel 509-514 et 822-834 ; `api-external.md` l. 868 et 1402 ajoutées) ; L6 vraie (valeurs 100.0040, 100.0050, 100.0000, quatre mutations nommées). Aucun finding écarté.
- 2026-12-07 — **Validation P2 (Sonnet 5.5, 0/0/0/6), validation terminée.** Six LOW corrigés après lecture de chaque prémisse : L1 vraie (`CLES_RELEVEES = 527`, `i18n-un-repli-par-cle.test.ts:315`) ; L2 vraie (une seule formule, le libellé) ; L3 vraie (`NO_PAYMENT_COORDINATES` l. 606 précède la garde) ; L4 vraie (nom du fichier `payment-batch-helpers.ts`, `#[path]`, 100.0050 par total seul) ; L5 vraie (`pay` non refusé, au manuel) ; L6 (rupture annoncée ⚠️, `b` déjà porté par la release). Statut `in-progress`.
- 2026-12-07 — **Développement (Opus 5.5), statut `review`.** Tests rouges d'abord (5 neufs rouges sur 64, journal `kesh-gate-logs/e96/96-1/rouge.log`), puis la garde, le libellé, les compteurs, les mutations, le manuel et la capture. Écart à la fiche : les trois tests existants créent bien le lot avant de forger, mais forgent par SQL le total des factures, le montant brut des lignes du lot (que le fichier lit) et le total du lot, et non par `amener_sous_le_centime` : celui-ci ne monte que 100.0040, alors que ces tests éprouvent l'arrondi vers le haut (100.0050, 200.0050) ; `amener_sous_le_centime` sert à l'AC 5 seulement. Gates ciblés seulement, voir le Dev Agent Record ; **gate complet et E2E complet : non joués ici, à jouer sur le serveur d'exécution.**
- 2026-12-07 — **Revue de code P1 (Opus 5.5, 0/0/2/5), remédiée en un lot (modèle de développement : Sonnet 5.5).** Chaque prémisse relue au code. M1 vraie : `les_lignes_du_lot_gardent_le_montant_brut` relisait ce que l'aide forgeait ; supprimé ; la preuve « la ligne d'un lot neuf porte le montant de la facture » passe dans `create_batch_accepts_valid_invoices` (items `100.0000`, `200.0000`) ; les deux autres tests adaptés prouvent encore leur nom (le fichier arrondit les lignes lues ; un total de lot enregistré n'est pas réécrit au téléchargement). M2 vraie : « par la réconciliation » contredisait « ne la propose jamais pour un débit » (`pay_supplier_invoices_in_tx`, règlement groupé, est le seul chemin) ; le manuel nomme « Régler plusieurs factures » et rappelle l'écart (fiche : total exact à la banque ; groupé : fraction au compte d'arrondi). L1 vraie (`mise-a-jour-de-kesh.tex`, « payable » corrigé). L2 vraie (la ligne du lot est forgée à 100.0040 dans l'AC 5). L3 vraie (commentaires de test ; l'AC 3 confirme maintenant le lot et lit le solde de banque −200.00). L4 vraie (commentaire MEDIUM-4 rendu à son test ; « Deux de ces libellés »). L5 vraie (« entrent dans le lot », manuel et `api-external.md`). Fusion de `main` v0.25.1 (18c46d8d4) avant les gates : `sitesTotal` 4280 et `CLES_RELEVEES` 528 inchangés (vitest). Gates ciblés (fmt, clippy, nextest des binaires touchés et `textes_coherents`, vitest des trois fichiers, `npm run check`) : voir ci-dessous ; mutations non rejouées (la remédiation ne change pas ce qu'elles visent : la garde de production est intacte). Prompt de la passe ciblée P2 : `96-1-review-prompt-p2-ciblee.md`. **Gate complet et E2E complet : toujours à jouer sur le serveur d'exécution.**
- 2026-12-08 — **Revue de code P2, passe ciblée (Sonnet 5.5, 0/0/0/2), boucle terminée.** Prémisses relues au code, deux LOW de texte corrigés et vérifiés par `grep` : L1 (manuel : « Ce paiement ne change rien à l'écart » contredisait le règlement groupé, qui passe la fraction au compte d'arrondi, `grouped_settlements.rs`, `rounding_account_for_write`), L2 (commentaire de l'AC 5 : la ligne du lot est forgée par l'`UPDATE` du test, non par `amener_sous_le_centime`). Axe non exercé par la passe, repris par l'orchestrateur : `sitesTotal` vaut 4280 (`i18n-keys.test.ts:1470`), contrôlé à l'exécution par le gate. Tendance : 0/0/2/5 puis 0/0/0/2 ; modèles : Opus, puis Sonnet en passe ciblée. Gate complet et E2E complet à passer sur idefix.
- 2026-12-08 — **Gate complet vert, story terminée**, sur idefix, tête `6bd5dcda3` (run `20261208-082143`) : gate-ci 7485 passés, 0 échoué ; frontend 7023 tests Vitest passés ; E2E complet 650 passés, 22 ignorés, 7 échoués. Les sept échecs sont ceux de la KF-029 (#97), contrôlés fichier par fichier : `mode-expert` 26 et 41, `onboarding-path-b` 65 et 92, `onboarding` 57, 77 et 150.

## Dev Agent Record

### Agent
Opus 5.5, un seul agent, sans sous-agent.

### Rouge d'abord
`nextest -E 'binary(payment_batches_repository) | binary(payment_batches_telechargement_e2e)'` sur la base sans garde (`kesh-gate-logs/e96/96-1/rouge.log`) : **64 tests, 59 verts, 5 rouges** — `une_facture_au_total_sous_le_centime_est_refusee_les_autres_creees` (AC 1, 6), `un_lot_dont_toutes_les_factures_sont_sous_le_centime_n_existe_pas` (AC 2), `la_garde_du_centime_vient_apres_les_retenues_et_avant_les_iban` (AC 4), `la_garde_du_centime_emploie_la_fonction_du_fichier` (garde de source), et `une_facture_au_total_sous_le_centime_est_refusee_en_200` (route, `kesh-api`). Verts d'emblée, comme prévu : `une_facture_au_centime_reste_acceptee` (AC 3) et `un_lot_existant_garde_l_ecart_a_sa_confirmation` (AC 5, non-régression), ainsi que les trois tests existants adaptés.

### Correctif
- `crates/kesh-db/src/repositories/payment_batches.rs`, `validate_invoice_for_batch` : `if total_amount != kesh_payment::pain001::instructed_amount(total_amount)` refuse la facture dans `failed[]` (`SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME`, `details.totalAmount` = `total_amount.to_string()`, quatre décimales), **après** `ALREADY_IN_GENERATED_BATCH` et `SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH`, **avant** `INVALID_QR_IBAN` / `INVALID_IBAN`. Aucune migration.
- Frontend : `failedItemLabel` (`case` neuf, `{ $amount }` = `details.totalAmount`), JSDoc recomptée depuis la source (10 `case`, 11 clés : « Dix codes », « onze clés »). Clé `payment-batches-failed-supplier-invoice-total-not-at-centime` dans les quatre catalogues, texte exact de la fiche.
- Compteurs recomptés par la garde elle-même : `sitesTotal` **4279 → 4280** (`i18n-keys.test.ts:1469`), `CLES_RELEVEES` **527 → 528** (`i18n-un-repli-par-cle.test.ts:315`) ; chacun a rougi (`expected 4280 to be 4279`, `expected 528 to be 527`) avant d'être relevé.

### Mutations (`kesh-gate-logs/e96/96-1/mutations-final.log`, binaire `payment_batches_repository`, 39 tests)
Chacune appliquée, constatée rouge, défaite par copie de l'original puis `touch`, `git diff` du fichier vide ensuite ; un run complet après restauration (`apres-restauration.log`) confirme le vert.
- (a) garde retirée (`if false && …`) : **3 rouges** (AC 1/6, AC 2, AC 4).
- (b) garde placée avant les gardes de retenue : **1 rouge** (AC 4, `la_garde_du_centime_vient_apres_les_retenues_et_avant_les_iban`).
- (c) prédicat qui ne refuse que les arrondis vers le haut (`instructed_amount(t) > t`) : **1 rouge** (le cas 100.0040 de AC 1/6).
- (d) prédicat par `round_dp(2)` recopié : **1 rouge**, la garde de source `la_garde_du_centime_emploie_la_fonction_du_fichier` (aucun test de comportement ne le distingue : `round_dp(2)` refuse aussi 100.0040 et 100.0050). Un premier run de (d) a été tué par le plafond mémoire pendant la compilation (`mutation-d-tue-oom.log`) et rejoué seul.

### Gates ciblés (verts)
- `cargo fmt --all -- --check` : vert. `cargo clippy --workspace --all-targets -- -D warnings` : vert (`clippy.log`).
- `nextest -E 'binary(payment_batches_repository) | binary(payment_batches_telechargement_e2e) | binary(textes_coherents)'` : **108 tests, 108 verts** (`vert.nextest.log`).
- Frontend : `npm run check` 0 erreur (30 avertissements antérieurs) ; `lint-i18n-ownership` PASS ; `test:unit` **393 fichiers, 7023 tests verts** ; `npm run build` vert.
- **Non joués** : gate complet (un repository de `kesh-db` change : obligatoire, sur le serveur d'exécution), E2E Playwright complet.

### Recette visuelle
`kesh-gate-logs/e96/96-1/capture/lot-refus-sous-le-centime.png` (script `capture.mjs` à côté) : écran des lots, build statique, API interceptée, données inventées, thème clair. Le refus s'affiche sous « Factures non incluses » : « AF-2026-0012 — Total de 100.0040 : plus de deux décimales (facture saisie avant la version 0.17.0). Repassez-la en brouillon, corrigez-la au centime, puis revalidez-la avant de la mettre dans un lot. », alors que la liste montre 100.00 pour cette facture ; le lot créé avec l'autre facture est annoncé au-dessus. Regardée : texte lisible, non tronqué.

### Manuel et contrat
`factures-fournisseurs-et-paiements.tex` : § *Une facture fournisseur au total sous le centime* réécrite (le lot refuse la facture : motif, total exact, facture nommée, autres factures créées, aucun lot si toutes refusées, ordre des gardes, droits inchangés, lot déjà créé non modifié, paiement depuis la fiche inchangé) ; verrou de période ajouté à la liste *La corriger au centime* ; § *Les montants du fichier* réécrite (la facture n'entre plus dans un lot). `docs/api-external.md` : paragraphe ⚠️ du code neuf, phrase du lot créé avant, « payables hors lot pain.001 ». Aucun PDF, pas de CHANGELOG. **Non fait, hors fiche** : relecture du PDF aplati (passe de revue), DE/IT/EN.

### File List
Production : `crates/kesh-db/src/repositories/payment_batches.rs` ; `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ; `frontend/src/lib/features/payment-batches/payment-batch-helpers.ts`.
Tests : `crates/kesh-db/tests/payment_batches_repository.rs` ; `crates/kesh-api/tests/payment_batches_telechargement_e2e.rs` ; `frontend/src/lib/features/payment-batches/payment-batch-helpers.test.ts` ; `frontend/src/lib/shared/i18n-keys.test.ts` ; `frontend/src/lib/shared/i18n-un-repli-par-cle.test.ts`.
Documentation : `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex` ; `docs/api-external.md` ; cette fiche ; `_bmad-output/implementation-artifacts/sprint-status.yaml`.
Modules de production touchés : `kesh-db`, `kesh-i18n`, frontend `payment-batches` (trois, comme prévu).
