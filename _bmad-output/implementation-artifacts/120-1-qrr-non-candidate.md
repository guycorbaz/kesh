# Story 120-1 : une référence QR qui désigne une facture de Kesh écarte la règle d'affectation (#2092)

Status: draft

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.32.0 (provisoire). Sans migration, sans changement d'écriture ni de TVA. ⚠️ Le contrat de l'API change : une raison de refus et un avis neufs (AC-9).*

## Story

En tant qu'utilisateur qui rapproche ses paiements,
je veux qu'un paiement dont la référence QR désigne une de mes factures ne soit jamais passé en produit par une règle,
afin que l'argent d'une facture ne soit pas compté deux fois, la facture restant due.

## Comment lire cette fiche

Chemins : `RS` = `crates/kesh-api/src/routes/reconciliation.rs` ; `M` = `crates/kesh-reconciliation/src/matching.rs` ; `F` = `frontend/src/lib/features/reconciliation`. QRR : référence QR à 27 chiffres.

**Prémisse relue : retenue.** Une QRR de Kesh porte le type de pièce, la société et l'identifiant de la facture (`read_qrr`). Mais `Invoice::reference_score` (`M:98-146`) ne la lit que contre les factures **déjà chargées**, celles dont le reste dû égale le paiement à cinq centimes près et dont la date tombe dans la fenêtre. Un acompte, un paiement en trop ou un paiement tardif ne charge pas la facture désignée. Alors :

- `get_proposals` (`RS:1789-1791`) ne pose pas `rule_masked`, et propose la règle avec un score de 100 % ;
- `load_rule_mask` (`RS:577`), rejoué par l'acceptation (`RS:5311`), ne la voit pas non plus : la règle s'accepte, le paiement va en produit et la facture reste due.

## Décisions de conception

- **D1 — Le critère est l'identité, non la candidature.** Si la QRR d'un crédit désigne une facture existante de la société, la règle n'est ni proposée ni acceptée, que la facture soit candidate ou non, et quel que soit son état.
- **D2 — Un seul critère pour la proposition et l'acceptation** : `rule_mask_for`, avec une variante `RuleMask::InvoiceDesignated`. Elle est jugée **en dernier** : les raisons existantes (`invoice_slightly_overpaid` comprise) gardent leur priorité et leurs tests.
- **D3 — Seule la règle est écartée.** Les autres factures candidates restent proposées : un ordre permanent réemploie souvent la QRR d'une ancienne facture pour payer la suivante.
- **D4 — L'écran dit pourquoi et quoi faire**, par un second code de `notice`, posé seulement s'il ne reste **aucune** candidate, avec ou sans règle. L'invariant « `notice` posée ⇒ `candidates` vide » tient.
- **D5 — Aucun geste manuel n'est fermé.** *Écriture manuelle*, *Éclater*, *Rattacher à une écriture existante* et *Régler des factures…* restent offerts et acceptés comme aujourd'hui.

### Table des cas

« Masque » : la règle n'est ni proposée ni acceptée.

| Cas | Masque ? | Ce que l'utilisateur fait |
|---|---|---|
| Facture validée, paiement partiel | oui | *Enregistrer un règlement* sur la fiche de la facture, puis *Rattacher à une écriture existante* |
| Facture validée, montant supérieur | oui | petit écart, ou plusieurs factures payées ensemble : *Régler des factures…* ; au-delà : *Éclater* ou *Écriture manuelle* (voir ci-dessous) |
| Facture validée, paiement hors de la fenêtre de dates | oui | régler depuis la fiche, puis rattacher ; ou *Régler des factures…* |
| Facture déjà soldée | oui | rattacher si ce paiement est le règlement déjà saisi ; sinon, c'est un double paiement, à rembourser ou à imputer : *Écriture manuelle* vers un compte de dette envers le client |
| Facture annulée | oui | *Écriture manuelle* vers un compte de dette envers le client : somme à rembourser ou à imputer |
| Brouillon, ou facture dévalidée | oui | valider la facture, puis recharger la page |
| Facture d'une autre société | non | rien de neuf : Kesh n'en dit rien, pas même son existence |
| Facture introuvable (brouillon supprimé, QRR d'une autre installation) | non | rien de neuf |
| QRR de type relevé (`KeshQrrKind::Statement`) | non | rien de neuf : elle ne désigne pas une facture |
| Facture émise hors de Kesh, QRR de l'original | oui (AC-3) | comme une facture de Kesh, selon son état |
| Facture émise hors de Kesh, QRR de Kesh sur un rappel | oui | idem : la QRR porte l'identifiant de la facture |
| Référence d'original qui n'est pas une QRR (RF…, texte libre) | non | angle mort 1 |
| Transaction **sortante** | **jamais** | rien de neuf : la QRR d'un débit est celle du fournisseur. Un fournisseur qui utilise Kesh aurait les mêmes numéros de société et de pièce |
| Crédit d'une carte de crédit | non | rien de neuf : aucune facture client ne s'y règle |
| Transaction en devise, ou de montant nul | non | rien de neuf : aucune règle ne s'y applique |
| Facture de loyer, ou autre, **sans QRR** (compte sans QR-IBAN) | non | rien de neuf : Kesh n'a rien à lire. Une facture au montant et au bon client reste candidate, et masque la règle comme aujourd'hui |

**Montant supérieur, au-delà du petit écart.** Le règlement depuis la fiche refuse un montant au-delà du reste dû et des frais de rappel. L'utilisateur répartit donc la somme par *Éclater* : le reste dû sur un compte d'attente, le surplus sur un compte de dette envers le client ; puis il règle la facture par *Espèces ou autre compte* depuis ce compte d'attente. T0 rejoue ce parcours contre le code avant que le manuel ne l'écrive ; s'il est refusé quelque part, le manuel décrit celui qui passe.

## Critères d'acceptation

1. **Règle non proposée.** Crédit en CHF, hors carte de crédit, dont la valeur lue est une QRR de Kesh de type facture, de la société courante, et dont la facture existe : `GET` des propositions ne rend aucune candidate `rule` pour cette transaction.
2. **Même valeur lue que la notation** : `coalesce(reference, end_to_end_id, transaction_id)`, blancs retirés et contrôle vérifié par `read_qrr`. La lecture est une fonction publique de `M`, que `reference_score` emploie aussi : la règle du `coalesce` ne s'écrit pas deux fois.
3. **Facture émise hors de Kesh.** Si la valeur lue est une QRR valide, **égale**, blancs ignorés, à `external_payment_reference` d'une facture de la société, cette facture est la désignée. Ce contrôle passe **avant** celui de l'identifiant (ordre de `M:109-119`) : l'original peut venir d'une autre installation de Kesh. Si plusieurs la portent : validée non soldée d'abord, puis le plus petit identifiant.
4. **Règle refusée à l'acceptation** (appel direct, page ancienne) : la proposition va dans `failed[]`, HTTP 200, `RECONCILIATION_RULE_MASKED`, `details { reason: "invoice_designated_by_reference", invoiceId, invoiceNumber, invoiceState }`. Rien n'est écrit, la transaction reste en attente.
5. **Avis.** Si la ligne n'a plus aucune candidate, `notice = { code: "invoice_designated_by_reference", invoiceId, invoiceNumber, invoiceState }`. `invoiceNumber` est nul pour un brouillon jamais validé. `invoiceState` vaut `open`, `paid`, `draft` ou `cancelled` ; `cancelled` l'emporte sur `paid` (une facture annulée peut garder `paid_at`).
6. **L'avis `supplier_invoice_in_payment_batch` garde son JSON à l'identique.**
7. **Les autres candidates restent** (D3) : une autre facture du montant exact est toujours proposée et s'accepte ; il n'y a alors pas d'avis. La facture désignée, si elle est candidate, est proposée comme aujourd'hui.
8. **L'écran** affiche l'avis à la place de « Aucune correspondance », avec un lien vers la fiche de la facture et le geste propre à son état. Les quatre boutons de geste restent actifs.
9. **Guide de l'API** : la raison neuve, le code neuf et le changement ⚠️ y sont décrits.
10. **Témoins négatifs** : chaque ligne « non » ou « jamais » de la table laisse la règle proposée **et** acceptée.
11. **Rien n'est fermé** : sur une transaction masquée, l'écriture manuelle et l'éclatement s'acceptent.

## Correctif

**`M`.** Extraire `pub fn reference_lue(tx: &BankTransaction) -> &str` (le `coalesce` actuel), réexportée par `lib.rs`. `reference_score` l'appelle.

**`kesh-db`, `repositories/reconciliation.rs`.** Par l'identifiant : `find_invoice_by_id_for_company` (`:1130`) existe et suffit. Par la référence externe : une fonction neuve, `find_invoice_by_external_qrr(executor, company_id, qrr)`, en lecture ordinaire, qui compare `REPLACE(external_payment_reference, ' ', '')` à la QRR sans blancs. Aucun index neuf : la requête est bornée par `company_id` et ne part que pour un crédit qui porte une QRR.

**`RS`.**
- `async fn facture_designee(conn, company_id, tx) -> Result<Option<Invoice>, DbError>` : rend `None` pour un débit, un montant nul ou une devise ; sinon AC-3, puis AC-1. **Une seule fonction** pour `get_proposals` et `load_rule_mask`.
- `rule_mask_for` reçoit la facture désignée en quatrième argument. Trois appels dans `load_rule_mask` (`:596`, `:609`, `:630`), deux dans `get_proposals` (`:1716`, `:1791`), plus les tests unitaires. Mettre à jour son doc-comment : « Inventaire clos de ce que l'acceptation ne rejoue pas » (le cas désigné par QRR est désormais rejoué), et la phrase « ne lit les factures payées » (vraie pour les autres critères seulement).
- `load_rule_mask` : la lecture vient après la sortie anticipée de la carte de crédit.
- `get_proposals` : la même exclusion de la carte de crédit. L'avis se pose **après** l'ajout des candidates `vat_liability`, et seulement si `candidates` est vide.
- `ProposalNotice` devient un `enum` serde : `#[serde(tag = "code", rename_all = "snake_case", rename_all_fields = "camelCase")]`, deux variantes. La constante `NOTICE_SUPPLIER_INVOICE_IN_PAYMENT_BATCH` disparaît ou reste selon ses autres emplois (`grep`). Un test unitaire fige le JSON des deux variantes (AC-6).

**`F`.**
- `reconciliation.types.ts:151` : `ProposalNotice` devient une union discriminée par `code`.
- `ReconciliationProposals.svelte:1033` : une branche par code. L'avis neuf cite la facture par son numéro, à défaut `#id`, avec un lien (route résolue comme les autres liens vers une fiche de facture).
- `failed-proposal-label.ts:838` : la raison neuve, avant le texte générique.

**Textes neufs**, dans les quatre catalogues, à côté des clés voisines ; `{ $invoice }` est le numéro ou `#id` :

| Clé | fr-CH |
|---|---|
| `reconciliation-labels-notice-invoice-designated-open` | La référence QR de ce paiement désigne la facture { $invoice }, dont le reste dû ou les dates ne correspondent pas. Paiement partiel : enregistrez le règlement depuis la fiche de la facture, puis rattachez-y la transaction. Petit écart, ou plusieurs factures payées ensemble : « Régler des factures… ». Montant nettement supérieur : « Éclater » ou « Écriture manuelle ». |
| `reconciliation-labels-notice-invoice-designated-paid` | La référence QR de ce paiement désigne la facture { $invoice }, déjà payée. Si son règlement est déjà saisi, rattachez-y la transaction. Si le client a payé une autre facture avec cette référence, réglez celle-là. Sinon, il a payé deux fois : passez la somme par une écriture manuelle vers un compte de dette envers lui. |
| `reconciliation-labels-notice-invoice-designated-draft` | La référence QR de ce paiement désigne la facture { $invoice }, qui est un brouillon. Validez-la, puis rechargez la page. Si ce paiement ne la règle pas, passez-le par une écriture manuelle. |
| `reconciliation-labels-notice-invoice-designated-cancelled` | La référence QR de ce paiement désigne la facture { $invoice }, annulée. La somme est à rembourser ou à imputer à une autre facture : passez-la par une écriture manuelle vers un compte de dette envers le client. |
| `reconciliation-failed-rule-masked-designated` | La règle n’est pas appliquée : la référence QR de ce paiement désigne la facture { $invoice }. Rechargez la page et traitez cette facture. N’utilisez « Écriture manuelle » que si ce paiement ne la règle pas. |

Allemand, anglais et italien : reprendre les noms des gestes tels que les boutons les portent (« Rechnungen begleichen… », « Aufteilen », « Manuelle Buchung » ; “Settle invoices…”, “Split”, “Manual entry” ; « Salda fatture… », « Suddividi », « Registrazione manuale ») et les états `invoice-status-*`.

**Gardes à compléter** : `CLES_QUI_CITENT` (`ecriture-manuelle-i18n.test.ts:38`) reçoit les cinq clés, qui citent toutes le geste ; `sitesTotal` (`i18n-keys.test.ts:2055`) se recompte depuis la garde ; `notice-inventory.test.ts` et `textes_coherents.rs` se rejouent.

## Tests (rouges d'abord)

**`crates/kesh-api/tests/reconciliation_e2e.rs`**, avec les aides `setup_301b`, `tx_301b`, `rule_301b`, `client_invoice_301b`, `proposals_301b`, `accept_301b`. Modèle : `a_qr_reference_masks_a_rule_for_a_slightly_overpaid_invoice` (`:13006`), qui doit rester vert avec sa raison `invoice_slightly_overpaid`.

- **T-a (la reproduction)** : facture de 1000, crédit de 400 portant sa QRR (`build_qrr`), règle qui correspond. Aujourd'hui, la règle est proposée et s'accepte. Attendu : aucune candidate, avis `open` ; l'acceptation est refusée avec la raison neuve, aucune écriture, transaction en attente.
- **T-b** : un cas par état et motif : supérieur, hors fenêtre, soldée, annulée, brouillon (numéro nul), dévalidée ; QRR dans `end_to_end_id` ; QRR avec blancs.
- **T-c** : facture émise ailleurs, par la QRR de l'original (écrite avec et sans blancs), puis par la QRR de Kesh ; QRR d'original de forme Kesh dont l'identifiant est celui d'une autre facture : c'est la facture externe qui est désignée.
- **T-d** : les témoins de l'AC-10, un par ligne de la table. Chacun vérifie que la règle est proposée **et** acceptée, sans quoi il passerait à vide.
- **T-e** : deuxième facture du montant exact du paiement : proposée, sans avis, et elle s'accepte ; la règle reste refusée.
- **T-f** : sur la transaction de T-a, l'écriture manuelle passe ; sur une autre, l'éclatement.
- **T-g** : parcours conseillé de bout en bout : règlement partiel depuis la fiche, puis rattachement ; la facture garde le bon reste dû.
- La carte de crédit : à côté de `une_regle_d_une_carte_n_est_pas_masquee_par_une_facture_trop_payee` (`reconciliation_carte_credit_e2e.rs`).

**Unitaires** : `rule_mask_for` (priorité des raisons), JSON de `ProposalNotice`, `reference_lue`.

**Vitest** : l'avis par état, le lien, le repli `#id`, les quatre boutons présents ; le libellé du refus ; replis égaux au catalogue.

**Mutations à jouer** : retirer le filtre de société ; retirer la garde du débit ; ne brancher que la proposition ; inverser l'ordre de l'AC-3. Chacune doit rougir.

## Manuel et guide de l'API

- `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` :
  - `:50` (la règle non proposée) : le cas de la référence QR et ses exceptions (débit, carte de crédit, facture sans référence QR) ;
  - un tableau court, état de la facture → geste, placé là et **une seule fois** ; `:32`, `:308` et `:182` y renvoient ;
  - `:308` (application des règles) : ajouter ce refus à la liste, et retirer « Depuis la version 0.14.0 » (le corps du manuel ne date pas) ;
  - une phrase sur l'ordre permanent qui porte une ancienne référence : si aucune facture n'est proposée, la règle ne joue plus, et le paiement se traite à la main ; faire corriger la référence par le payeur.
  - Chaque règle neuve porte un marqueur `% R###` tiré du plus grand du manuel plus un.
- `docs/api-external.md` : `:2239` (« un seul code de `notice` à ce jour »), `:2243` (règle masquée), `:2266` (rejeu du masquage : quatrième raison).
- Les PDF ne se commitent pas dans l'epic.

## Recoupements

- **Epic 80 et 116 (loyers, v0.33.0)** modifient `RS` et `M` (nom du payeur, numéro lu dans la communication). Conflits attendus dans `get_proposals` et `reference_score` ; garder les deux intentions. À la réunion, une ligne masquée par la QRR ne doit pas perdre son avis au profit du leur.
- **Epic 72** modifie aussi `M` ; son contenu de la 72-0 est déjà dans la base.
- **120-2** : aucun fichier commun, sauf `docs/api-external.md` (sections distinctes).

## Règle de splitting

Cinq modules au sens du code de production : `kesh-reconciliation`, `kesh-db`, `kesh-api`, `kesh-i18n`, domaine `reconciliation` du frontend. À la borne, sans la dépasser. Si la validation recycle, retirer d'abord l'AC-3, qui emporte `kesh-db`, et l'écrire en limite.

## Tâches

- [ ] **T0** Étape 0 : revérifier les lignes citées ; `grep` des tests existants qui acceptent une règle sur un crédit portant une QRR ; jouer le parcours « montant supérieur » contre le code.
- [ ] **T1** Tests T-a à T-g, vus rouges (T-d, T-f vus verts : ce sont des témoins). (AC 1, 3 à 5, 7, 10, 11)
- [ ] **T2** `reference_lue`, requête externe, `facture_designee`, `RuleMask`, `ProposalNotice`. (AC 1 à 7)
- [ ] **T3** Écran, libellé du refus, quatre catalogues, gardes. (AC 8)
- [ ] **T4** Manuel et guide de l'API, chaque règle de la table. (AC 9)
- [ ] **T5** Recette visuelle : l'avis dans ses quatre états, sur une base de démonstration ; captures hors du dépôt.
- [ ] **T6** Mutations, gate ciblé, puis gate complet (`kesh-db` touché).

## Notes de version

*Modifié*
- ⚠️ **API et réconciliation** : une règle d'affectation n'est plus proposée ni acceptée pour un paiement reçu dont la référence QR désigne une de vos factures, même si le montant ou la date ne correspondent pas, et même si la facture est déjà payée, annulée ou en brouillon. L'acceptation est refusée par `RECONCILIATION_RULE_MASKED`, avec la raison neuve `invoice_designated_by_reference`. Un ordre permanent qui porte une ancienne référence peut demander un geste à la main.

*Corrigé*
- Un paiement partiel, en trop ou tardif d'une facture pouvait être passé en produit par une règle, la facture restant due. L'écran nomme maintenant la facture et dit quoi faire (#2092).

## Angles morts assumés

1. Une référence d'original qui n'est pas une QRR (RF…, texte libre) ne masque la règle que si la facture est chargée, comme aujourd'hui. L'étendre demanderait de comparer chaque texte de la transaction à toutes les factures externes.
2. Une QRR d'un autre outil peut, par coïncidence, avoir la forme de celles de Kesh et désigner une facture existante. La règle est alors écartée ; les gestes manuels restent.
3. Les pages PayPal, Wise et Stripe appliquent les règles par un autre chemin : hors du périmètre.
4. Une facture commise après la naissance de la vue de la transaction du lot n'est pas vue : même tolérance que les autres masques.

## Relevé hors périmètre

Quand la QRR désigne la facture A et qu'une facture B a le montant exact, B reste proposée, sans que l'écran signale la contradiction. C'est voulu ici (D3) ; un avertissement sur B serait un autre sujet.

## Questions au Project Lead

- **Q1 — Ordre permanent portant une ancienne référence.** Un locataire paie chaque mois avec la QRR d'une facture déjà soldée, sans qu'une nouvelle facture existe, et une règle « loyer » passait le paiement. Après cette story, la règle est écartée chaque mois, et le geste est manuel. *Recommandation : accepter.* Laisser jouer la règle sur une facture soldée reviendrait à passer en produit un double paiement.

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-28 | Rédaction (Opus 5.6). Prémisse confirmée à la lecture du code ; aucun test exécuté. |

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
