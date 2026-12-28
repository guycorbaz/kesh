# Story 120-1 : une référence QR qui désigne une facture de Kesh écarte la règle d'affectation (#2092)

Status: review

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
- **D4 — L'écran avertit, il ne diagnostique pas** : la référence QR est celle de telle facture, dans tel état ; aucune règle n'a été appliquée ; vérifiez. Kesh ne peut pas savoir si le client a payé deux fois, réglé une autre facture avec une vieille référence ou payé d'avance : il ne l'affirme donc pas. Les cas et leurs gestes sont au manuel, une seule fois. L'avis est un second code de `notice`, posé seulement s'il ne reste **aucune** candidate, avec ou sans règle. L'invariant « `notice` posée ⇒ `candidates` vide » tient.
- **D5 — Aucun geste manuel n'est fermé.** *Écriture manuelle*, *Éclater*, *Rattacher à une écriture existante* et *Régler des factures…* restent offerts et acceptés comme aujourd'hui.
- **D6 — Kesh avertit au lieu d'appliquer la règle, même quand la facture désignée est déjà payée** (décision de Guy du 2026-12-28). Un locataire qui paie chaque mois avec une ancienne référence demande donc un geste à la main tant qu'aucune facture n'est proposée.
- **D7 — Un court texte explicatif suit l'avis** (décision de Guy du 2026-12-28, sur la variante simple : « oui, mais ajoute tout de même un petit texte explicatif »). Un seul texte, vrai pour les quatre états : le paiement concerne *peut-être* la facture (sa référence la désigne) ; une règle ne touche jamais une facture (`accept_one_rule` écrit la banque et le compte de la règle) ; la fiche montre le montant et la date, brouillon compris. Aucun geste détaillé ni promesse ; le renvoi au manuel passe des quatre avis à ce texte, pour ne l'écrire qu'une fois.

### Table des cas

« Masque » : la règle n'est ni proposée ni acceptée.

| Cas | Masque ? | Suite |
|---|---|---|
| Facture validée non soldée : paiement partiel, tardif, anticipé ou supérieur | oui | avis `open` |
| Facture payée, par des règlements ou par *Solder le reste* | oui | avis `paid` |
| Facture annulée | oui | avis `cancelled` |
| Brouillon, ou facture dévalidée | oui | avis `draft` |
| Facture d'une autre société | non | rien de neuf : Kesh n'en dit rien, pas même son existence |
| Facture introuvable (brouillon supprimé, QRR d'une autre installation) | non | rien de neuf |
| QRR de type relevé (`KeshQrrKind::Statement`) | non | rien de neuf : elle ne désigne pas une facture |
| Facture émise hors de Kesh, QRR de l'original | oui (AC-3) | comme une facture de Kesh, selon son état |
| Facture émise hors de Kesh, QRR de Kesh sur un rappel | oui | idem : la QRR porte l'identifiant de la facture |
| Référence d'original qui n'est pas une QRR (RF…, texte libre) | non | angle mort 1 |
| Transaction **sortante** | **jamais** | rien de neuf : la QRR d'un débit est celle du fournisseur. Un fournisseur qui utilise Kesh aurait les mêmes numéros de société et de pièce |
| Crédit d'une carte de crédit | non | rien de neuf : aucune facture client ne s'y règle |
| Transaction en devise, ou de montant nul | non | rien de neuf : une règle ne s'y accepte déjà pas |
| Facture de loyer, ou autre, **sans QRR** (compte sans QR-IBAN) | non | rien de neuf : Kesh n'a rien à lire. Une facture au montant et au bon client reste candidate, et masque la règle comme aujourd'hui |

### Les gestes, pour le manuel

Une liste courte, écrite **une seule fois**. Chaque geste existe déjà et a été relu au code. Les tests en jouent une partie : T-f, l'écriture manuelle et l'éclatement ; T-g, le règlement depuis la fiche puis le rattachement (paiement partiel, paiement tardif) ; T-h, le passage par le 2030 puis le règlement par ce compte (paiement anticipé, paiement supérieur) ; T-i, *Annuler le solde*. Les autres lignes ne sont pas jouées, en particulier l'annulation d'un règlement puis la reprise de la première ligne.

| Ce que le paiement est | Geste |
|---|---|
| **Ce virement est déjà saisi dans Kesh** (un règlement ou une écriture faits pour lui) | *Rattacher à une écriture existante*. S'il n'y est pas proposé, annulez ce règlement depuis la fiche (\S annuler-reglement), ou contre-passez cette écriture (\S contre-passation), puis suivez la ligne qui convient. Un règlement en espèces, ou déjà rapproché d'une autre transaction, est un autre paiement : ne l'annulez pas |
| **Cette facture, en partie ou en retard** | *Enregistrer un règlement* sur sa fiche, par *Virement bancaire* sur le compte qui a reçu l'argent, à la date du paiement ; puis *Rattacher à une écriture existante* |
| **Cette facture, à un petit écart près** | *Régler des factures…* (conditions : \S reglement-groupe) |
| **Cette facture, payée nettement en trop, ou avant sa date** | *Écriture manuelle* de tout le paiement vers **2030 « Acomptes de clients »** (à créer s'il manque, \S reglement-groupe) ; puis *Enregistrer un règlement* sur la fiche, par *Espèces ou autre compte* et ce compte 2030, à la date du paiement, ou à celle de la facture si elle est postérieure. Saisissez le montant reçu, au plus ce que le client doit encore, frais de rappel compris ; Kesh ne compare pas au montant reçu. Le surplus éventuel reste au 2030 : vous le devez au client |
| **Plusieurs factures d'un seul virement** | *Régler des factures…* |
| **Une autre facture, avec une ancienne référence** (ordre permanent) | suivez pour cette autre facture la ligne qui convient, et faites corriger la référence par le client |
| **Une facture pas encore émise** | *Écriture manuelle* vers le 2030 ; réglez la facture par ce compte une fois validée |
| **Une somme que vous ne facturez pas** | *Écriture manuelle* vers le compte de produit qui convient |
| **Un double paiement, ou une facture annulée** | *Écriture manuelle* vers le 2030, jusqu'au remboursement ou à l'imputation sur une autre facture |
| **Une facture au reste soldé sans paiement** | *Annuler le solde* sur la fiche (\S annuler-reglement), puis suivez la ligne qui convient |
| **Une facture en brouillon** | validez-la, rechargez la page, puis suivez la ligne qui convient |

La première ligne passe avant toutes les autres : le manuel le dit en tête de liste (« Contrôlez d'abord que ce virement même n'est pas déjà saisi dans Kesh »).

Relu au code et au manuel :
- le **2030** est déjà le compte que le manuel nomme pour le trop-perçu d'un client (`reconciliation-bancaire.tex:246`, `% R1243`) : passif à court terme, à créer, car les plans livrés ne l'ont pas. Le manuel y renvoie, il ne le redit pas ;
- `settle_invoice` accepte par `InternalAccount` tout compte actif et imputable en CHF autre que la créance (`invoice_settlements_write.rs:256`) ; il refuse un montant au-delà du reste dû et des frais de rappel, et le dialogue une date antérieure à celle de la facture (`SettleInvoiceDialog.svelte:237`) ;
- *Régler des factures…* refuse une facture **seule** au montant exact (`single_invoice_refusal`, `grouped_settlements.rs:664`) et une facture datée de plus d'un jour après le paiement : il n'est donc conseillé ni pour un paiement tardif, ni pour un paiement anticipé ;
- le rattachement ne contrôle pas la date du règlement : c'est à l'utilisateur de saisir celle du paiement, le dialogue proposant le jour même ;
- il ne propose qu'un règlement par virement **sur le même compte bancaire**, égal au paiement ou inférieur de 5 centimes au plus, et une écriture que si son montant est exact (`reconciliation_link.rs:155-196`). Un règlement borné au reste dû pour un client qui a payé plus, ou un virement saisi facture par facture, n'y figure donc pas : passer alors une écriture manuelle compterait la banque deux fois, d'où l'annulation d'abord ;
- les refus d'annulation (exercice clos, période verrouillée, compte clos) et leurs remèdes sont déjà au manuel, `sec:annuler-reglement` : la liste y renvoie.

## Critères d'acceptation

1. **Règle non proposée.** Crédit en CHF, hors carte de crédit, dont la valeur lue est une QRR de Kesh de type facture, de la société courante, et dont la facture existe : `GET` des propositions ne rend aucune candidate `rule` pour cette transaction.
2. **Même valeur lue que la notation** : `coalesce(reference, end_to_end_id, transaction_id)`, blancs retirés et contrôle vérifié par `read_qrr`. La lecture est une fonction publique de `M`, que `reference_score` emploie aussi : la règle du `coalesce` ne s'écrit pas deux fois.
3. **Facture émise hors de Kesh.** Si la valeur lue est une QRR valide, **égale**, blancs ignorés, à `external_payment_reference` d'une facture de la société, cette facture est la désignée. Ce contrôle passe **avant** celui de l'identifiant (ordre de `M:109-119`) : l'original peut venir d'une autre installation de Kesh. Si plusieurs la portent : validée non soldée d'abord, puis le plus petit identifiant.
4. **Règle refusée à l'acceptation** (appel direct, page ancienne) : la proposition va dans `failed[]`, HTTP 200, `RECONCILIATION_RULE_MASKED`, `details { reason: "invoice_designated_by_reference", invoiceId, invoiceNumber, invoiceState }`. Rien n'est écrit, la transaction reste en attente.
5. **Avis.** Si la ligne n'a plus aucune candidate, `notice = { code: "invoice_designated_by_reference", invoiceId, invoiceNumber, invoiceState }`. `invoiceNumber` est nul pour un brouillon jamais validé. `invoiceState` vaut `open`, `paid`, `draft` ou `cancelled` ; `cancelled` l'emporte sur `paid` (une facture annulée peut garder `paid_at`). `paid` couvre aussi un reste soldé sans paiement, comme l'état *Payée* du manuel.
6. **L'avis `supplier_invoice_in_payment_batch` garde son JSON à l'identique.**
7. **Les autres candidates restent** (D3) : une autre facture du montant exact est toujours proposée et s'accepte ; il n'y a alors pas d'avis. La facture désignée, si elle est candidate, est proposée comme aujourd'hui.
8. **L'écran** affiche l'avis à la place de « Aucune correspondance », avec un lien vers la fiche de la facture. Il dit le fait et l'état, en deux phrases au plus, sans numéro de compte ni diagnostic (D4) ; dessous, un court texte explicatif, le même pour les quatre états (D7). Les quatre boutons de geste restent actifs.
9. **Manuel** : la règle et la liste des gestes, une seule fois. **Guide de l'API** : la raison neuve, le code neuf et le changement ⚠️.
10. **Témoins négatifs** : chaque ligne « non » ou « jamais » de la table laisse la règle proposée **et** acceptée, sauf « devise ou montant nul », au comportement inchangé : en devise, règle non proposée, acceptation refusée en `RECONCILIATION_CURRENCY_MISMATCH` ; montant nul, règle proposée comme aujourd'hui, acceptation refusée en `VALIDATION_ERROR`.
11. **Rien n'est fermé** : sur une transaction masquée, l'écriture manuelle et l'éclatement s'acceptent.

## Correctif

**`M`.** Extraire `pub fn reference_lue(tx: &BankTransaction) -> &str` (le `coalesce` actuel), réexportée par `lib.rs`. `reference_score` l'appelle.

**`kesh-db`, `repositories/reconciliation.rs`.** Par l'identifiant : `find_invoice_by_id_for_company` (`:1130`) existe et suffit. Par la référence externe : une fonction neuve, `find_invoice_by_external_qrr(executor, company_id, qrr)`, en lecture ordinaire, qui compare la référence stockée, blancs retirés, à la QRR sans blancs. Retirer **tous** les blancs, insécables compris, comme la notation : `REGEXP_REPLACE` avec une classe Unicode, ou, à défaut, filtrer en SQL sur `external_payment_reference IS NOT NULL` et comparer en Rust. Aucun index neuf : la requête est bornée par `company_id` et ne part que pour un crédit qui porte une QRR.

**`RS`.**
- `async fn facture_designee(conn, company_id, tx) -> Result<Option<Invoice>, DbError>` : rend `None` pour un débit, un montant nul ou une devise ; sinon AC-3, puis AC-1. **Une seule fonction** pour `get_proposals` et `load_rule_mask`.
- `rule_mask_for` reçoit la facture désignée en quatrième argument. Trois appels dans `load_rule_mask` (`:596`, `:609`, `:630`), deux dans `get_proposals` (`:1716`, `:1791`), plus les tests unitaires. Mettre à jour son doc-comment : « Inventaire clos de ce que l'acceptation ne rejoue pas » (le cas désigné par QRR est désormais rejoué), et la phrase « ne lit les factures payées » (vraie pour les autres critères seulement).
- `load_rule_mask` : la lecture vient après la sortie anticipée de la carte de crédit.
- `get_proposals` : l'étape de notation (`.map(|(tx, documents)| …`, `RS:1687`) est une fermeture **synchrone**. La facture désignée se lit donc plus tôt, au chargement des documents (vers `:1540-1585`), et voyage dans `TxDocuments::Client`, même sans règle active. La même exclusion de la carte de crédit s'y applique. L'avis se pose **après** l'ajout des candidates `vat_liability`, et seulement si `candidates` est vide.
- `ProposalNotice` devient un `enum` serde : `#[serde(tag = "code", rename_all = "snake_case", rename_all_fields = "camelCase")]`, deux variantes. La constante `NOTICE_SUPPLIER_INVOICE_IN_PAYMENT_BATCH` disparaît ou reste selon ses autres emplois (`grep`). Un test unitaire fige le JSON des deux variantes (AC-6).

**`F`.**
- `reconciliation.types.ts:151` : `ProposalNotice` devient une union discriminée par `code`.
- `ReconciliationProposals.svelte:1033` : une branche par code. L'avis neuf cite la facture par son numéro, à défaut `#id`, avec un lien (route résolue comme les autres liens vers une fiche de facture).
- `failed-proposal-label.ts:838` : la raison neuve, avant le texte générique.

**Textes neufs**, dans les quatre catalogues, à côté des clés voisines. `{ $invoice }` est le numéro ou `#id`. Une clé littérale par état, jamais composée avec `invoiceState` : les gardes de l'i18n relèvent les littéraux.

`reconciliation-labels-notice-invoice-designated-open`
- fr : Ce paiement porte la référence QR de la facture { $invoice }, encore ouverte : Kesh n’a appliqué aucune règle d’affectation. Vérifiez à quoi il correspond.
- de : Diese Zahlung trägt die QR-Referenz der Rechnung { $invoice }, die noch offen ist: Kesh hat keine Zuordnungsregel angewendet. Prüfen Sie, wofür sie bestimmt ist.
- en : This payment carries the QR reference of invoice { $invoice }, which is still open: Kesh has not applied any assignment rule. Check what it is for.
- it : Questo pagamento porta il riferimento QR della fattura { $invoice }, ancora aperta: Kesh non ha applicato alcuna regola di assegnazione. Verificare a che cosa corrisponde.

`reconciliation-labels-notice-invoice-designated-paid`
- fr : Ce paiement porte la référence QR de la facture { $invoice }, déjà payée : Kesh n’a appliqué aucune règle d’affectation. Vérifiez à quoi il correspond et s’il est déjà au journal.
- de : Diese Zahlung trägt die QR-Referenz der Rechnung { $invoice }, die bereits bezahlt ist: Kesh hat keine Zuordnungsregel angewendet. Prüfen Sie, wofür sie bestimmt ist und ob sie schon im Journal steht.
- en : This payment carries the QR reference of invoice { $invoice }, which is already paid: Kesh has not applied any assignment rule. Check what it is for and whether it is already in the journal.
- it : Questo pagamento porta il riferimento QR della fattura { $invoice }, già pagata: Kesh non ha applicato alcuna regola di assegnazione. Verificare a che cosa corrisponde e se figura già nel giornale.

`reconciliation-labels-notice-invoice-designated-cancelled`
- fr : Ce paiement porte la référence QR de la facture { $invoice }, annulée : Kesh n’a appliqué aucune règle d’affectation. Vérifiez à quoi il correspond et s’il est déjà au journal.
- de : Diese Zahlung trägt die QR-Referenz der Rechnung { $invoice }, die storniert ist: Kesh hat keine Zuordnungsregel angewendet. Prüfen Sie, wofür sie bestimmt ist und ob sie schon im Journal steht.
- en : This payment carries the QR reference of invoice { $invoice }, which is cancelled: Kesh has not applied any assignment rule. Check what it is for and whether it is already in the journal.
- it : Questo pagamento porta il riferimento QR della fattura { $invoice }, annullata: Kesh non ha applicato alcuna regola di assegnazione. Verificare a che cosa corrisponde e se figura già nel giornale.

`reconciliation-labels-notice-invoice-designated-draft`
- fr : Ce paiement porte la référence QR de la facture { $invoice }, qui est un brouillon : Kesh n’a appliqué aucune règle d’affectation. Vérifiez à quoi il correspond.
- de : Diese Zahlung trägt die QR-Referenz der Rechnung { $invoice }, die ein Entwurf ist: Kesh hat keine Zuordnungsregel angewendet. Prüfen Sie, wofür sie bestimmt ist.
- en : This payment carries the QR reference of invoice { $invoice }, which is a draft: Kesh has not applied any assignment rule. Check what it is for.
- it : Questo pagamento porta il riferimento QR della fattura { $invoice }, che è una bozza: Kesh non ha applicato alcuna regola di assegnazione. Verificare a che cosa corrisponde.

`reconciliation-labels-notice-invoice-designated-link` (le lien, sous l'avis)
- fr : Ouvrir la facture
- de : Rechnung öffnen
- en : Open the invoice
- it : Aprire la fattura

`reconciliation-labels-notice-invoice-designated-explanation` (sous le lien, le même pour les quatre états)
- fr : Ce paiement concerne peut-être cette facture. Une règle d’affectation l’enregistrerait sans tenir compte de la facture. Ouvrez la facture, puis comparez son montant et sa date avec ceux du paiement. La marche à suivre est au manuel, chapitre « Réconciliation bancaire ».
- de : Diese Zahlung betrifft vielleicht diese Rechnung. Eine Zuordnungsregel würde sie buchen, ohne die Rechnung zu berücksichtigen. Öffnen Sie die Rechnung und vergleichen Sie dann Betrag und Datum mit denen der Zahlung. Das Vorgehen steht im Handbuch, Kapitel « Réconciliation bancaire ».
- en : This payment may concern this invoice. An assignment rule would record it without taking the invoice into account. Open the invoice, then compare its amount and date with those of the payment. The steps are in the manual, chapter « Réconciliation bancaire ».
- it : Questo pagamento riguarda forse questa fattura. Una regola di assegnazione lo registrerebbe senza tenere conto della fattura. Aprire la fattura, poi confrontarne importo e data con quelli del pagamento. Il procedimento è nel manuale, capitolo « Réconciliation bancaire ».

`reconciliation-failed-rule-masked-designated`
- fr : La règle n’est pas appliquée : ce paiement porte la référence QR de la facture { $invoice }. Rechargez la page et vérifiez à quoi il correspond.
- de : Die Regel wird nicht angewendet: Diese Zahlung trägt die QR-Referenz der Rechnung { $invoice }. Laden Sie die Seite neu und prüfen Sie, wofür sie bestimmt ist.
- en : The rule is not applied: this payment carries the QR reference of invoice { $invoice }. Reload the page and check what it is for.
- it : La regola non è applicata: questo pagamento porta il riferimento QR della fattura { $invoice }. Ricaricare la pagina e verificare a che cosa corrisponde.

**Gardes** : `CLES_QUI_CITENT` (`ecriture-manuelle-i18n.test.ts:38`) ne change pas, aucun de ces textes ne cite le geste ; `sitesTotal` (`i18n-keys.test.ts:2055`) se recompte depuis la garde ; `notice-inventory.test.ts` et `textes_coherents.rs` se rejouent.

## Tests (rouges d'abord)

**`crates/kesh-api/tests/reconciliation_e2e.rs`**, avec les aides `setup_301b`, `tx_301b`, `rule_301b`, `client_invoice_301b`, `proposals_301b`, `accept_301b`. Modèle : `a_qr_reference_masks_a_rule_for_a_slightly_overpaid_invoice` (`:13006`), qui doit rester vert avec sa raison `invoice_slightly_overpaid`.

- **T-a (la reproduction)** : facture de 1000, crédit de 400 portant sa QRR (`build_qrr`), règle qui correspond. Aujourd'hui, la règle est proposée et s'accepte. Attendu : aucune candidate, avis `open` ; l'acceptation est refusée avec la raison neuve, aucune écriture, transaction en attente.
- **T-b** : un cas par état et motif : supérieur (de **plus** de 5 centimes, sinon `invoice_slightly_overpaid` masque déjà), tardif, anticipé, soldée par règlement, soldée par *Solder le reste*, annulée, brouillon (numéro nul), dévalidée ; QRR dans `end_to_end_id` ; QRR avec blancs.
- **T-c** : facture émise ailleurs, d'un montant **différent** du paiement (candidate, elle masquerait déjà la règle et le test ne serait pas rouge), par la QRR de l'original (écrite avec et sans blancs), puis par la QRR de Kesh ; QRR d'original de forme Kesh dont l'identifiant est celui d'une autre facture : c'est la facture externe qui est désignée.
- **T-d** : les témoins de l'AC-10, un par ligne de la table. Chacun vérifie que la règle est proposée **et** acceptée, sans quoi il passerait à vide ; la devise et le montant nul se vérifient selon l'AC-10. Pour « autre société », la QRR porte **une autre société** et un identifiant de facture qui existe **dans la société courante** : sinon le filtre SQL cacherait la mutation.
- **T-e** : deuxième facture du montant exact du paiement : proposée, sans avis, et elle s'accepte ; la règle reste refusée.
- **T-f** : sur la transaction de T-a, l'écriture manuelle passe ; sur une autre, l'éclatement.
- **T-g** : règlement partiel depuis la fiche, puis rattachement ; la facture garde le bon reste dû. De même pour un paiement tardif du montant exact.
- **T-h** : écriture manuelle vers un compte 2030 créé par le test, puis règlement de la facture par ce compte. Paiement anticipé : facture payée, 2030 à zéro. Paiement supérieur : facture payée, 2030 créditeur du surplus.
- **T-i** : *Solder le reste*, puis *Annuler le solde*, avec un paiement **partiel** : l'avis passe de `paid` à `open`. Avec un paiement égal au reste rouvert, dans la fenêtre, la facture redevient candidate et il n'y a pas d'avis.
- La carte de crédit : à côté de `une_regle_d_une_carte_n_est_pas_masquee_par_une_facture_trop_payee` (`reconciliation_carte_credit_e2e.rs`).

**Unitaires** : `rule_mask_for` (priorité des raisons), JSON de `ProposalNotice`, `reference_lue`.

**Vitest** : l'avis par état (le texte ne contient ni numéro de compte ni « deux fois »), le lien, le repli `#id`, les quatre boutons présents ; le libellé du refus ; replis égaux au catalogue.

**Mutations à jouer** : retirer le filtre de société ; retirer la garde de la carte de crédit à la proposition ; ne brancher que la proposition ; inverser l'ordre de l'AC-3. Chacune doit rougir.

## Manuel et guide de l'API

- `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` :
  - `:50` (la règle non proposée) : le cas de la référence QR et ses exceptions (débit, carte de crédit, facture sans référence QR) ;
  - **la liste des gestes** ci-dessus, placée là et **une seule fois**. `:32`, `:182`, `:308` et la puce « La référence ne fait que classer les factures déjà candidates » y renvoient. Cette puce conseille aujourd'hui, pour toute facture hors critères, le règlement depuis la fiche puis le rattachement : c'est faux pour un paiement anticipé, à corriger ;
  - une phrase sur la TVA selon les contre-prestations reçues : un paiement mis d'abord au 2030 déclare sa TVA à la date du **règlement** de la facture, non à celle de l'encaissement ;
  - `:308` (application des règles) : ajouter ce refus à la liste, et retirer « Depuis la version 0.14.0 » (le corps du manuel ne date pas) ;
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

- [x] **T0** Étape 0 : revérifier les lignes citées ; `grep` des tests existants qui acceptent une règle sur un crédit portant une QRR.
- [x] **T1** Tests T-a à T-i. Rouges d'abord : T-a, T-b, T-c, le refus de la règle dans T-e, l'avis dans T-i. Témoins, verts dès le départ : T-d, T-f, T-g, T-h, la seconde facture de T-e. (AC 1, 3 à 5, 7, 10, 11)
- [x] **T2** `reference_lue`, requête externe, `facture_designee`, `RuleMask`, `ProposalNotice`. (AC 1 à 7)
- [x] **T3** Écran, libellé du refus, quatre catalogues, gardes. (AC 8)
- [x] **T4** Manuel (règle et liste des gestes) et guide de l'API. (AC 9)
- [ ] **T5** Recette visuelle : l'avis dans ses quatre états, sur une base de démonstration ; captures hors du dépôt.
- [ ] **T6** Mutations, gate ciblé, puis gate complet (`kesh-db` touché).

## Notes de version

*Modifié*
- ⚠️ **API et réconciliation** : une règle d'affectation n'est plus proposée ni acceptée pour un paiement reçu dont la référence QR désigne une de vos factures, même si le montant ou la date ne correspondent pas, et même si la facture est déjà payée, annulée ou en brouillon. L'acceptation est refusée par `RECONCILIATION_RULE_MASKED`, avec la raison neuve `invoice_designated_by_reference`. Un ordre permanent qui porte une ancienne référence peut demander un geste à la main : le manuel donne les cas.

*Corrigé*
- Un paiement partiel, en trop ou tardif d'une facture pouvait être passé en produit par une règle, la facture restant due. L'écran nomme maintenant la facture et son état, et vous laisse décider (#2092).

## Angles morts assumés

1. Une référence d'original qui n'est pas une QRR (RF…, texte libre) ne masque la règle que si la facture est chargée, comme aujourd'hui. De même une QRR d'original citée ailleurs que dans la valeur lue (dans `details`, ou dans un identifiant quand `reference` est remplie) : la notation l'y cherche, le masque neuf non. L'étendre demanderait de comparer chaque texte de la transaction à toutes les factures externes.
2. Une QRR d'un autre outil peut, par coïncidence, avoir la forme de celles de Kesh et désigner une facture existante. La règle est alors écartée ; les gestes manuels restent.
3. Les pages PayPal, Wise et Stripe appliquent les règles par un autre chemin : hors du périmètre.
4. L'état d'une facture annulée ne dit pas si un paiement est déjà au journal (données anciennes ; Kesh refuse aujourd'hui l'avoir d'une facture encaissée). L'avis demande de le vérifier, sans le faire lui-même.
5. **TVA selon les contre-prestations reçues** : un paiement passé par le 2030 déclare sa TVA à la date du règlement de la facture. L'écart avec l'encaissement ne compte que si un changement de période les sépare. Aucun calcul ne change ici ; dit au manuel.
6. Une facture commise après la naissance de la vue de la transaction du lot n'est pas vue : même tolérance que les autres masques.
7. **Coût** : chaque crédit à référence QR de la page demande une lecture des factures de la société (aucun index sur la référence de l'original ; `REGEXP_REPLACE` ne s'applique qu'aux externes). **Mesuré** en SQL, station chargée, 5000 factures, 50 références sans correspondance : 175 à 180 ms avec 500 externes, 205 à 265 ms avec 2500, 235 à 415 ms avec 5000. **Extrapolé** à proportion, non mesuré, si toutes les lignes portent une référence QR : le double pour une page de 100 (le défaut), 1,8 à 4,2 s pour 500 (le plafond). Aucun effet sur les comptes ; une seule requête par page si cela gêne un jour.
8. Des frais de rappel payés seuls, après le principal et avec la même référence QR, n'ont pas de ligne à eux dans la liste des gestes : l'avis dit la facture payée.

## Relevé hors périmètre

Quand la QRR désigne la facture A et qu'une facture B a le montant exact, B reste proposée, sans que l'écran signale la contradiction. C'est voulu ici (D3) ; un avertissement sur B serait un autre sujet.

## Questions au Project Lead

Aucune question ouverte. Q1 (ordre permanent portant l'ancienne référence d'une facture payée) est tranchée : décision D6, de Guy, le 2026-12-28.

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-28 | Rédaction (Opus 5.6). Prémisse confirmée à la lecture du code ; aucun test exécuté. |
| 2026-12-28 | Validation, passe 1 (complète) : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 7 LOW, tous remédiés. Paiement anticipé séparé du tardif, reste soldé en perte distingué du double paiement, parcours complets jusqu'au règlement, AC-10 satisfaisable ; textes écrits dans les quatre langues. |
| 2026-12-28 | Validation, passe 2 (ciblée) : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 8 LOW, tous remédiés. **Premier recyclage** : les quatre MEDIUM viennent des textes et parcours de la passe 1. **Variante simple** retenue : l'avis dit le fait et l'état, sans diagnostic ni geste ; les cas vont au manuel, une fois ; un seul compte, le 2030 déjà nommé au manuel, remplace le compte d'attente et l'éclatement. Q1 tranchée par Guy (D6). |
| 2026-12-28 | Validation, passe 3 (complète) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW, texte seul, tous remédiés. La liste des gestes tient en une ligne par cas ; un règlement déjà saisi qui ne se rattache pas s'annule d'abord. |
| 2026-12-28 | Validation, passe 4 (ciblée) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW, texte seul, tous remédiés. La première ligne ne vise que **ce virement même** : le règlement d'un autre paiement ne s'annule pas ; le 2030 est « à créer s'il manque » ; ce que jouent T-f à T-i est dit exactement. |
| 2026-12-28 | Développement, étape 1 (Opus 5.6) : tests, correctif, textes des quatre langues, manuel et guide de l'API écrits ; rien compilé ni exécuté. |
| 2026-12-28 | Revue de code, passe 1 (complète, Sonnet 5.6) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW, tous traités. M1, L1, L2 : textes du manuel. L3 : la garde du débit de `facture_designee` évite des requêtes mais ne change aucun résultat, ses deux appelants écartant déjà les débits ; elle reste, sa mutation est remplacée par celle de la carte de crédit. L4 (mesuré) et L5 : angles morts 7 et 8. |
| 2026-12-28 | Revue de code, passe 2 (ciblée, Opus 5.6) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW, tous traités, textes et fiche seulement. M1 : l'interdit d'*Écriture manuelle* est borné aux comptes de charge et de produit dans l'application des règles et au guide de l'API, comme dans la FAQ. Les libellés de refus plus anciens des catalogues visent une facture fournisseur ou un écart de quelques centimes, où leur geste est juste : inchangés. |
| 2026-12-28 | Revue de code, passe 3 (ciblée, Sonnet 5.6) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW, tous traités, textes et fiche seulement. **Recyclage du texte, variante simple** : une seule borne pour le montant du règlement ; la règle « une écriture manuelle ne règle aucune facture » s'écrit une fois, dans la section de la réconciliation, et la FAQ, l'application des règles et le guide de l'API y renvoient. Relu au code : aucune écriture ne règle une facture, pas même vers le 2030 ; c'est le règlement qui suit, par n'importe quel compte actif et imputable en francs, sauf le compte débiteurs. |
| 2026-12-28 | Revue de code terminée, passe 4 (ciblée, Opus 5.6) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, textes corrigés sans passe de plus. Tendance des findings au-dessus de LOW : 1, 1, 1, 0 ; aucun ne portait sur le code. Modèles : Sonnet, Opus, Sonnet, Opus. |
| 2026-12-28 | **Contenu neuf décidé par Guy : une boucle de revue neuve s'ouvre ici.** Texte explicatif sous l'avis (D7), quatre langues, une phrase au manuel. Fait sur la branche de la story, avancée à la tête de l'epic qui réunit les quatorze stories. |
| 2026-12-28 | Même boucle, avant la revue : le texte explicatif est récrit en phrases courtes, sur consigne de l'orchestrateur (« une règle l'enregistrerait sans en tenir compte » se lisait mal). Quatre langues, repli, test, manuel et section des textes ; le sens ne change pas. Le chapitre cité est le titre du manuel ; l'écran, lui, s'intitule « Réconciliation ». |
| 2026-12-28 | Boucle du texte explicatif, passe 1 (complète, Sonnet 5.6) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW, de texte seulement, corrigés sans passe de plus : pronom ambigu en allemand et en anglais, mention « en français » du manuel dans trois langues, phrase du manuel complétée, AC-8 accordé avec D7. Revue terminée. |
| 2026-12-28 | Gate ciblé vert et cinq mutations rouges sur `2bbc3edb7` ; décomptes au Dev Agent Record. Statut `review` : gate complet et E2E sur la tête finale de la 0.32.0, captures à la séance commune. |

## Dev Agent Record

### Agent Model Used

Opus 5.6 (`claude-opus-5-6`).

### Debug Log References

- Rouge du correctif, sur le commit des tests : treize tests, huit rouges (T-a, T-b, la valeur lue, T-c deux fois, T-e, T-i, la carte), cinq verts (T-d deux fois, T-f, T-g, T-h).
- Rouge du texte explicatif : cinq tests rouges sur 192 (les quatre états et l'égalité des replis au catalogue).
- Vert sur `4fd2e9dbc` (textes seulement) : Vitest `reconciliation` et `shared`, 2105 tests ; `npm run check` sans erreur ; lint i18n ; `kesh-i18n`, 46 tests ; `le_manuel` de `kesh-db`. `textes_coherents` et `mcp_matrice_manuel`, 89 tests, verts sur la tête suivante, qui n'ajoute qu'une ligne à cette fiche ; un premier essai avait un rouge, la base de test ayant disparu au redémarrage du conteneur.
- Vert du correctif, sur `2bbc3edb7`, au serveur d'exécution, base neuve : `kesh-api`, 461 tests de treize binaires choisis, dont 167 de `reconciliation_e2e`, 9 de `reconciliation_carte_credit_e2e` et 87 de `textes_coherents` ; `kesh-reconciliation` et `kesh-i18n` en entier, 193 tests ; `kesh-db`, 7 tests de sources et du manuel ; `fmt` et clippy sans avertissement ; Vitest complet, 12 874 tests dans 700 fichiers ; `npm run check` sans erreur (32 avertissements, 6 fichiers) ; lint i18n et build. Aucun échec.
- **Mutations**, cinq posées, cinq rouges sur l'assertion visée, sans erreur de compilation, source restaurée à chaque fois :
  - filtre de la société sur la référence de Kesh, puis filtre de la société en SQL sur l'original : `sans_facture_designee_la_regle_s_applique_comme_avant` ;
  - garde de la carte de crédit : `une_regle_d_une_carte_n_est_pas_ecartee_par_une_reference_qr` ;
  - acceptation non branchée : `une_reference_qr_d_acompte_ecarte_la_regle` et `une_autre_facture_au_montant_exact_reste_proposee` ;
  - ordre de l'AC-3 : `la_reference_de_l_original_passe_avant_l_identifiant`.
- **Pas encore vus** : gate complet et E2E sur la tête finale de la 0.32.0 ; les captures (T5) ; le PDF du manuel, régénéré à la release.

### Completion Notes List

- T0 : lignes citées exactes. Aucun test existant relevé n'accepte une règle sur un crédit portant une QRR qui désigne une facture non candidate. `la_reference_de_l_original_met_sa_facture_en_tete` ne regarde que les candidates.
- Les tests sont dans un commit à part, avant le correctif, pour voir le rouge ; les tests unitaires de `reference_lue`, de `rule_mask_for` et du JSON des avis vont avec le correctif, dont ils emploient les types.
- Écart mineur à la fiche : `facture_designee` rend une petite structure (`FactureDesignee` : identifiant, numéro, état), non l'`Invoice` entière. L'avis et le refus en tirent les mêmes champs.
- La lecture de `get_proposals` se fait avant la notation, sur une connexion du pool rendue aussitôt ; aucune requête pour un crédit sans QRR.
- `sitesTotal` vaut 6735 sur la branche avancée à la tête de l'epic, texte explicatif compris : confirmé par la garde.
- Le module `rule_mask_tests` est inscrit à la liste close de `crates/kesh-db/tests/lexique_sondes.rs`.
- `REGEXP_REPLACE` et le motif `[\h\v]+` retirent bien l'espace insécable et la tabulation sur la MariaDB de développement (sonde directe). T-c est vert. T6 reste ouverte pour le seul gate complet, joué avec l'E2E sur la tête finale de la 0.32.0 ; T5 attend les captures.

### File List

- `crates/kesh-reconciliation/src/matching.rs`, `crates/kesh-reconciliation/src/lib.rs`
- `crates/kesh-db/src/repositories/reconciliation.rs`, `crates/kesh-db/tests/lexique_sondes.rs`
- `crates/kesh-api/src/routes/reconciliation.rs`
- `crates/kesh-api/tests/reconciliation_e2e.rs`, `crates/kesh-api/tests/reconciliation_carte_credit_e2e.rs`
- `crates/kesh-i18n/locales/{fr,de,en,it}-CH/messages.ftl`
- `frontend/src/lib/features/reconciliation/` : `ReconciliationProposals.svelte`, `ReconciliationProposals.test.ts`, `failed-proposal-label.ts`, `failed-proposal-label.test.ts`, `reconciliation.types.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex`, `docs/manual/fr/chapitres/utilisateur/faq-et-depannage-utilisateur.tex`, `docs/api-external.md`
