# Story tva4b-6 : Le rapprochement et l'écriture de décompte à l'écran

Status: done

*Epic TVA-4b « Comptabiliser et payer le décompte de TVA » (numéro d'epic à attribuer, clés provisoires `tva4b-…`),
story « Comptabiliser et payer » (TVA-4.3) de la conception, refs #397. Fiche écrite le 2026-12-10 en mode non
interactif ; les choix sont sous « Choix autonomes et questions produit » (`C-6-k`, `Q-6-k`), à reporter au
registre par l'orchestrateur. Story découpée au kickoff (serveur : tva4b-1 à tva4b-4 ; écran du décompte :
tva4b-5) : celle-ci est l'**écran du rapprochement, la fiche d'écriture et l'écran de concordance**, plus un champ de
lecture sur le détail d'une écriture (C-6-1) et le genre de pièce neuf des postes ouverts (AC-21). Les attentes envers les fiches sœurs, écrites en même temps, sont à la
section **Dépendances** et se recontrôlent à l'étape 0 du développement (T0).*

## Story

En tant que **Comptable ou Administrateur** d'une société assujettie qui a déposé un décompte de TVA, l'a
comptabilisé et a confirmé sa référence RF et son montant,
je veux **voir, à l'écran de réconciliation, la transaction bancaire du paiement (ou du remboursement) proposée
contre ce décompte, l'accepter, et pouvoir l'annuler** ; **reconnaître l'écriture de décompte sur sa fiche** (de
quelle période, lien vers le décompte, pourquoi elle ne se modifie pas, et le PDF du portail comme justificatif) ; et
**voir, dans la concordance d'une période, une écriture de décompte d'une autre période signalée comme écart**,
afin que **le paiement de la TVA passe par le rapprochement ordinaire, jamais d'office, et que le lien entre les
livres et le décompte déposé se voie depuis chaque bout**.

En tant qu'utilisateur en **Consultation**, je vois la fiche d'écriture, ses justificatifs et la concordance, sans
aucun geste d'écriture (la page de réconciliation lui reste fermée comme aujourd'hui).

## Contexte

- **Conception § 6.3** : « Le paiement passe par le rapprochement bancaire ordinaire, qui **propose** l'appariement par
  la référence RF et le montant. » « Le PDF du portail est le justificatif de cette écriture. » **§ 6.2** : les
  pièces « s'affichent comme justificatifs de l'écriture de décompte (`GET /api/v1/journal-entries/:id/documents`) ».
  **§ 3.2** : la concordance liste « une écriture de décompte d'une autre période ». **§ 0 principe 6** : un
  appariement propose, il ne crée jamais (`CLAUDE.md`, § « Un appariement automatique propose, il ne crée jamais »).
- **Fichier d'epic** (noms partagés) : proposition `vat_liability` du rapprochement, cible générique (décompte
  déposé ; l'Epic 87 y ajoute l'acompte) ; propriété `DocumentKind::VatReturn`, motif `OwnedByVatReturn` ; audit
  `vat_return.paid` et `vat_return.payment_cancelled` (posés par tva4b-4, rien d'audité ici) ; routes de
  réconciliation existantes, aucune route neuve.
- **Registre** : C-0-3 (lignes tirées de l'instantané), C-0-5 (annuler la comptabilisation par contre-passation,
  refusée si le paiement est rapproché), C-0-9 (proposition générique), Q-0-2 (référence et montant figés une fois
  payé), Q-0-3 (paiement partiel : score plus bas, écart signalé à l'acceptation ; pas de paiement groupé).
- **Ce qui existe au code** (relevé au worktree, lignes citées en Dev Notes) :
  - la liste des propositions `ReconciliationProposals.svelte` affiche `candidates[0]` par genre (règle, facture
    client, facture fournisseur) et construit le corps d'*Accepter* par genre ; le patron à recopier est celui de la
    **facture fournisseur** (Story 30-1b) : badge, libellé, montant, `data-candidate-type` ;
  - le dialogue unique `CancelReconciliationDialog.svelte` dit, selon `kind` de `GET /reconciliation/transactions/{id}`,
    ce que l'annulation défait (règlement client, fournisseur, groupé, écriture propre) ;
  - `failed-proposal-label.ts` traduit chaque code de `failed[]` (69 codes à la Story 84-2, inventaire en tête de fichier) ;
  - la fiche d'écriture `routes/(app)/journal-entries/[id]/+page.svelte` traduit les motifs de contre-passation et de
    modification (`blocker-messages.ts`, `switch` exhaustifs), le gel de TVA (`vatReturnFreezeOf`, lien
    `/vat?returnId=…`, Story 84-4b) et le document d'une facture fournisseur (`sourceDocument`, Story 30-2c) ; elle
    **ne montre pas** la liste générale des justificatifs (`EntryDocuments.svelte`, monté seulement au Journal et au
    Grand livre, Story 55-3b) ;
  - les justificatifs : `EntryDocumentKind = 'invoice' | 'creditNote' | 'supplierDocument'`, lecteurs par genre
    dans `entry-documents.ts` (`switch` exhaustifs) ;
  - la concordance : `CONCORDANCE_KIND_LABELS` (`vat-concordance-labels.ts`) doit égaler `GenreEcartConcordance::ALL`
    (garde G33 (g), `textes_coherents.rs`) ; la section `VatConcordanceSection.svelte` liste les écarts sans lien
    vers un décompte.

## Acceptance Criteria

### A. Le rapprochement — la proposition `vat_liability`

*Forme du serveur, relue à la validation P1 dans la fiche **tva4b-4** (AC-2, AC-5, AC-9, AC-15), qui fait foi ; T0 la
recontrôle au code livré.* La candidate porte `candidateType: "vat_liability"` et un objet **`vatLiability`** :
`{ target: { kind, id }, direction: "payment" | "refund", rfReference | null, amountDue (signé, chaîne),
amountGap | null (signé, chaîne), referenceMatched, vatReturn: { year, period, periodicity, kind, revision, status, periodStart,
periodEnd } | null }` (`vatReturn` vaut `null` pour une cible qui n'est pas un décompte — l'Epic 87 y met
`vatInstalment`, frère de `vatReturn` — : le type front le déclare nullable et rien ne le lit hors du cas `vat_return` ;
`periodicity` est fournie par tva4b-4 aux trois objets (C-4-18 de sa fiche ; voir Dépendances D-4 et AC-14). Le corps d'acceptation est `{ type: "vat_liability", bankTransactionId, target: { kind, id } }`
(aucune `version`, aucun `vatReturnId` à plat) ; `accepted[]` porte `vatLiability: { target, direction, amountGap,
referenceMatched }` ; `GET /reconciliation/transactions/{id}` et la réponse d'annulation portent `kind:
"vat_liability"` et `vatLiability: { target, direction, vatReturn: { year, period, periodicity, kind, revision } }`. La cible est
**générique** (`target.kind`, `vat_return` aujourd'hui ; l'Epic 87 y ajoute `vat_instalment`) : l'écran ne code aucune
valeur de `kind` en dehors d'un seul `switch` (AC-1), qui choisit **la référence et les phrases** de la cible — libellé
de la ligne (AC-1), écart (AC-2), bilan (AC-4), refus communs (AC-5), confirmation et toast d'annulation (AC-6) —,
avec, pour une valeur inconnue, des phrases **neutres** qui ne nomment jamais un décompte (C-6-14).

1. **AC-1 — La ligne proposée.** Une proposition dont `candidates[0].candidateType === 'vat_liability'` s'affiche dans
   la colonne *Proposition* avec : un badge « TVA » (couleur propre, **violette** — les badges existants sont la règle,
   bleu, et la facture fournisseur, ambre ; la facture client n'en porte pas —, contraste AA contrôlé par axe dans
   l'E2E) ; le libellé **« Paiement du décompte TVA { $cible } »** pour `direction = payment`, **« Remboursement du décompte
   TVA { $cible } »** pour `refund`, où `{ $cible }` vient de **`vatLiabilityTargetLabel(vatLiability)`**, **posée par cette
   story** (C-0-16 du registre) dans le module neuf **`reconciliation/vat-liability-label.ts`** (le nom et le fichier que
   l'Epic 87, 87-5b AC-6, attend ; 87 y **ajoute** le cas `vat_instalment`, sans la recréer). Elle reçoit le type
   structurel minimal `{ target: { kind, id }, vatReturn?: VatReturnRef | null }`, que portent la candidate, la vue
   d'annulation et la réponse d'annulation : un `switch` sur `target.kind` dont le seul cas connu est `vat_return`, qui
   rend `vatReturnRefLabel(vatReturn)` (AC-14 ; `vatReturn` absent ou `null` : « n° { $id } » par `target.id` ; pour un `kind` inconnu, le libellé de cible rendu est « la dette de TVA », jamais le `kind` brut). Le
   **même** `switch` (une fonction de phrases par cible, même module) choisit les phrases de l'AC-2, de l'AC-4, de
   l'AC-5 (codes communs) et de l'AC-6 : variante « décompte » pour `vat_return`, variante **neutre** sinon — **une
   valeur de `kind` inconnue ne se libelle jamais comme un décompte** : la ligne dit alors « Paiement de TVA proposé
   (cible « { $kind } » n° { $id }) » (clé `reconciliation-vat-liability-unknown-target`) et reste acceptable, le corps
   recopiant la cible telle quelle (AC-3, C-6-12) ;
   le **montant confirmé** (`amountDue` **sans son signe** : le sens est dit par le libellé ; retrait du `-` de tête de la
   chaîne par l'aide `unsignedAmountString`, opération sur la chaîne et non calcul, puis `formatAmountString` ; l'aide vit
   dans `vat-returns/vat-returns-labels.ts`, partagée avec tva4b-5 AC-11 qui retire le même signe, C-6-16) ; la
   **référence RF** confirmée quand elle existe (`formatRfReference` de tva4b-5, T3 de cette fiche-là) ; le score
   (`ScoreBadge`, inchangé). Pour `target.kind = vat_return`, le libellé de période est un **lien** vers le décompte
   (`vatReturnHref(target.id)` = `/vat?returnId={id}`, AC-14), ouvert dans le même onglet. `data-testid="candidate-top-1"`,
   `data-candidate-type="vat_liability"`, `data-target-kind`, `data-target-id`. Aucun calcul de montant à l'écran.
2. **AC-2 — L'écart de montant, signalé et dit dans son sens.** Quand `amountGap` est non vide et non nul (la valeur
   `null` est le cas sans écart ; une chaîne de zéros, défensivement, aussi — test de chaîne, non calcul), la ligne
   l'affiche sous le libellé, en texte (jamais en couleur seule), selon le **signe de la chaîne** (positif : la
   transaction dépasse le montant confirmé) : « Le montant de la transaction dépasse de { $gap } le montant confirmé du
   décompte ({ $amountDue }) : si vous acceptez, l'écart reste au compte de décompte. » / « … est inférieur de { $gap }
   au montant confirmé … ». `{ $gap }` et `{ $amountDue }` sont les valeurs sans signe (`unsignedAmountString`). Ces
   deux phrases sont la variante `vat_return`, choisie par le `switch` de l'AC-1 ; pour une cible inconnue, la variante
   neutre : « Le montant de la transaction dépasse de { $gap } le montant confirmé ({ $amountDue }) : … » / « … est
   inférieur de … » (aucun « décompte »). Ligne
   `data-testid="candidate-vat-liability-gap"`. Elle ne bloque rien (signaler, jamais bloquer ; Q-0-3). Quand
   `referenceMatched` est faux (proposition au montant seul, score 0,40), la ligne le dit : « Proposé d'après le montant
   seulement : aucune référence RF correspondante n'a été trouvée. » (`data-testid="candidate-vat-liability-amount-only"`)
   — le score le laisse deviner, la phrase le dit.
3. **AC-3 — Accepter.** *Accepter (N)* envoie, pour cette ligne, `{ type: 'vat_liability', bankTransactionId, target }`
   où `target` est **recopié de la candidate** (`{ kind, id }`, jamais saisi ni reconstruit), dans le même lot que les
   autres genres, sans dialogue propre. La branche s'ajoute à la chaîne de `onAccept`
   (`ReconciliationProposals.svelte:647-674`) avant le `throw` final ; le type `AcceptProposalInput` gagne la variante.
   Les gardes existantes s'appliquent telles quelles : la garde « déjà comptabilisée » (`AlreadyBookedConfirmDialog`),
   le refus d'un versement de prestataire, la case grisée d'une ligne sans candidate.
4. **AC-4 — Le bilan de l'acceptation.** Un élément de `accepted[]` qui porte `vatLiability` ajoute au bilan, sous le
   compteur, une ligne par paiement accepté : « Décompte TVA { $cible } : paiement rapproché. » (ou « remboursement
   rapproché »), avec, si `amountGap` est non nul, « — écart de { $gap } laissé au compte de décompte ». **La période
   n'est pas dans `accepted[]`** : la ligne la lit de la candidate qui a servi au corps (`proposals`, retrouvée par
   `bankTransactionId`, **relevée avant** la relecture `load()` du lot, comme `failedTx` relève les transactions) ; à
   défaut (candidate introuvable), « n° { $id } » par `target.id` (AC-1). Ces phrases sont la variante `vat_return`
   du `switch` de l'AC-1, choisie par `accepted[].vatLiability.target.kind` ; pour une cible inconnue, la variante
   neutre : « Paiement de TVA rapproché (cible « { $kind } » n° { $id }). » / « Remboursement de TVA rapproché (…). »,
   écart compris, sans « décompte ». `data-testid="reconciliation-vat-liability-accepted"`.
   Le bilan **survit à la relecture qui suit le lot** (même mécanisme que `acceptedWarnings`, `:166`, `:677`) **et se
   remet à zéro avec `clearBatchReport()`** (`:184-190`, ouverture de tout nouveau bilan : lot, écriture manuelle,
   éclatement) — un test le prouve pour les deux.
5. **AC-5 — Les refus.** Chaque code que tva4b-4 pose dans `failed[]` pour une proposition `vat_liability` reçoit un
   libellé traduit dans `failed-proposal-label.ts` (`switch` existant), qui lit ses `details` quand le code en porte. Les
   codes (tva4b-4, AC-8 et D-6.1) : `VAT_RETURN_NOT_FOUND`, `VAT_RETURN_NOT_FILED`, `VAT_PAYMENT_NOT_CONFIRMED`,
   `VAT_RETURN_NOTHING_DUE`, `VAT_RETURN_PAID` (`details: { vatReturnId, paymentEntryId }`),
   `VAT_LIABILITY_NO_LONGER_MATCHES` (`details: { target, rfReference, amountDue }`), `VAT_SETTLEMENT_ACCOUNT_MISSING` —
   **sept codes neufs** au relevé du 2026-12-10 ; **l'inventaire se refait à T0** par la commande de l'en-tête du
   fichier appliquée aux fichiers de tva4b-4 (`reconciliation_vat.rs` et les aides partagées), non de mémoire, et
   l'en-tête est **recompté** (« **N codes** », ventilé : 69 à 84-2, + les sept de cette story, + ceux que d'autres
   epics auront ajoutés avant), jamais incrémenté. Clés : `reconciliation-failed-vat-*` ; un code dont une sœur pose
   déjà le texte serveur le réemploie au lieu d'un second texte (patron `error-account-in-foreign-currency` du même
   fichier) — `error-vat-return-not-filed` (84-6a, relevé par tva4b-1) et `error-vat-settlement-account-missing`
   (tva4b-1), relues à T0. Les deux codes **communs à toute cible** (`VAT_LIABILITY_NO_LONGER_MATCHES`,
   `VAT_SETTLEMENT_ACCOUNT_MISSING`) ne nomment pas « décompte » : la cible de `details.target` est dite par
   `vatLiabilityTargetLabel` quand `details` la porte, sinon « la dette de TVA » ; leurs phrases sont choisies par le même `switch`
   que les autres (C-6-14) : pour `vat_return`, la variante « du décompte TVA { $cible } » (`details` ne porte pas `vatReturn` :
   la cible vaut alors « n° { $id } », soit « du décompte TVA n° 12 »), pour toute autre valeur de `kind` la variante neutre « la dette de TVA », sans « décompte » ;
   les cinq autres (`VAT_RETURN_*`, `VAT_PAYMENT_NOT_CONFIRMED`) sont propres au décompte et le nomment. Les refus de `reconciliation.rs` que la proposition partage
   (`RECONCILIATION_TRANSACTION_NOT_DEBIT`, `…_NOT_CREDIT`, `PERIOD_LOCKED`…) ont déjà leurs libellés. Un code inconnu
   garde le repli actuel (code brut).
6. **AC-6 — Annuler le rapprochement.** Quand `GET /reconciliation/transactions/{id}` rend `kind: 'vat_liability'` avec
   `vatLiability` (`target.kind = vat_return`), le dialogue `CancelReconciliationDialog.svelte` dit : « Une écriture
   inverse datée du { $date } (date de l'écriture du rapprochement) sera passée dans l'exercice « { $fiscalYear } », le
   paiement du décompte TVA { $cible } sera retiré et le décompte redeviendra à payer ; la transaction redeviendra à
   rapprocher. » (`direction = refund` : « … le remboursement du décompte TVA { $cible } sera retiré et le décompte
   redeviendra en attente de remboursement ; … »), `{ $cible }` venant de `vatLiabilityTargetLabel` — variante
   `vat_return` du `switch` de l'AC-1, qui choisit la phrase selon `target.kind` et `direction`. Pour une valeur de
   `target.kind` inconnue, la phrase générique de l'écriture propre (`reconciliation-cancel-confirm-entry`). La phrase de
   TVA de l'écriture propre (`vatText`, `:261`) n'est **pas** montrée (`kind !== 'entry'`, déjà le cas : l'écriture de
   paiement ne porte ni ligne ni code de TVA, banque ↔ compte de décompte) — un test le fixe. Les refus de l'annulation
   restent ceux du serveur (`reconciliationCancelErrorMessage`), sans code neuf attendu ; si tva4b-4 en ajoute un, il
   reçoit son libellé ici. Le toast de succès (`reconciliationCancelDoneMessage`, `reconciliation-cancel.ts`) nomme le
   décompte quand la réponse porte `vatLiability` de cible `vat_return`, **selon `direction`** (comme la confirmation) :
   « Rapprochement annulé : le décompte TVA { $cible } est de nouveau à payer. » (`payment`) / « Rapprochement annulé :
   le décompte TVA { $cible } est de nouveau en attente de remboursement. » (`refund`) ; pour une cible inconnue, le
   toast générique existant (`reconciliation-cancel-done`). Clés `reconciliation-cancel-done-vat-liability-*`.
7. **AC-7 — Sans fuite d'un genre à l'autre.** Les trois rendus existants (règle, facture, facture fournisseur), le
   corps de leurs acceptations et les phrases d'annulation des autres genres sont **inchangés** (tests existants
   verts sans retouche ; un test neuf prouve qu'une liste mêlant les quatre genres envoie quatre corps distincts).
   **Le rendu de la colonne se ferme** : sa branche finale `{:else}` (`:938`) rend aujourd'hui **toute** candidate qui
   n'est ni règle ni facture fournisseur comme une facture client ; elle devient la branche explicite
   `candidateType === 'invoice'`, et un genre inconnu (serveur plus récent) rend une ligne neutre — le code brut du
   genre et le score —, jamais « #null ». `onAccept` garde son `throw` final pour ce genre ; pour que ce `throw` ne fasse
   pas échouer tout le lot, une ligne d'un genre inconnu se traite comme une ligne sans candidate : cochable pour
   *Rejeter*, mais `selectionHasUnmatched` (`:617-619`) la compte, si bien qu'*Accepter* est grisé et le dit (patron de la
   Story 29-6 ; C-6-15).

### B. La fiche d'écriture — l'écriture de décompte

8. **AC-8 — L'écriture reconnue.** Le détail `GET /api/v1/journal-entries/{id}` gagne le champ additif
   **`vatSettlement`** (C-6-1), **de la forme exacte de `settledVatReturn` de tva4b-2** (`{ vatReturnId, year, period,
   periodicity, kind, revision, periodStart, periodEnd }`, `ReferenceDeDecompte` de `kesh-core`, tva4b-2 AC-1 : **un seul
   type serveur**, réemployé, non redéfini — ni `version` (nom du verrou optimiste, tva4b-2 C-2-13) ni `status`),
   quand l'écriture est la `settlement_entry_id` d'un décompte de la société, `null` sinon (toujours présent sur le
   détail, absent de la liste, comme `sourceDocument`). Lu dans la **même transaction de lecture** que les motifs
   (`services/ecritures.rs:263-277`), filtré par `company_id` **et** `settlement_entry_id` ; une écriture d'une autre
   société reste un `404` (inchangé). Un décompte dont la comptabilisation a été annulée (`settlement_entry_id` remis à
   `NULL`, C-0-5) ne désigne plus l'écriture : `null`.
9. **AC-9 — Le bandeau de la fiche.** Si `vatSettlement` est présent, la fiche affiche, sous les renvois croisés et
   au-dessus du bloc du document fournisseur, **« Écriture de décompte de la TVA — {période} »**
   (`vatReturnRefLabel`, genre compris pour un rectificatif ou une concordance) et un lien **« Voir le décompte »**
   vers `vatReturnHref(vatReturnId)` (`data-testid="entry-vat-settlement"`, `entry-vat-settlement-link`). Visible pour
   **tout rôle** (lecture seule ; Consultation comprise, qui lit les décomptes), aussi pendant que la fiche n'est pas en
   édition.
10. **AC-10 — Lecture seule, avec sa cause.** Le code de motif `OWNED_BY_VAT_RETURN` (tva4b-1, AC-19) entre dans
    `ReversalBlocker` (`journal-entries.types.ts:178-186`) et donc dans `ModificationBlocker` ; il est traduit par
    `reversalBlockerLabel` (et `modificationBlockerLabel`, par le cas commun) avec **la clé et le texte que tva4b-1 pose
    dans les quatre catalogues** — `journal-entries-reverse-blocked-vat-return`, « Cette écriture est l'écriture de
    décompte d'un décompte de TVA : annulez la comptabilisation depuis le décompte, qui indique si c'est possible. » —
    **cette story n'écrit ni la clé ni le texte** (une clé écrite deux fois dans un catalogue, de deux textes, est un
    défaut de catalogue : le repli français de `blocker-messages.ts` recopie celui de tva4b-1, relu à T0) ; il rejoint
    `OWNERSHIP_BLOCKERS` (`line-attributes-offer.ts:41-50` : libellé et projets gardés) et le cas `stale` d'`editRefusalOutcome`
    (`form-helpers.ts:176-191`). *Modifier*, *Supprimer* et *Contre-passer* restent absents (le serveur rend
    `modifiable: false`, `reversable: false`) ; les gels (`editPermission`, `edit-permission-messages.ts`) restent
    affichés comme aujourd'hui, sans retouche : l'écriture de décompte datée d'une période déposée porte aussi le gel
    de TVA (lien « Voir le décompte déposé », 84-4b), et les blocs coexistent (le motif dit où corriger, le gel dit ce
    qui reste permis ; deux liens vers le même décompte, assumé). La clé du motif entre dans `blocker-messages-keys.test.ts`
    (les deux tables).
11. **AC-11 — Les justificatifs sur la fiche.** Si `vatSettlement` est présent, la fiche offre un bouton
    **« Justificatifs »** (`data-testid="entry-documents-open"`) qui ouvre le dialogue existant `EntryDocuments`
    (`openFor(entry.id, entryDocumentsTitle(entry.entryNumber), bouton)`) : une instance montée sur la fiche, rien de
    dupliqué. Le genre neuf (tva4b-2, AC-7 : `kind: 'vatReturnDocument'`, `id` = la pièce, `vatReturnId`, `documentKind` ∈
    `xml_sent`/`portal_pdf`/`other`, `fileName`, `number: null`) entre dans le code des justificatifs **par leurs six
    sites**, relevés à `entry-documents.ts` et `EntryDocumentsViewer.svelte` (`grep -nE "switch|kind"` à T0) :
    (a) `EntryDocumentKind` et `EntryDocument` (`reports.types.ts:570-590`) gagnent la valeur et les champs facultatifs
    `vatReturnId`, `documentKind` ; (b) **`entryDocumentLoader` et `readerOf` ne reçoivent plus `(kind, id)` mais le
    justificatif** : la lecture d'une pièce de décompte exige `vatReturnId`, que `(kind, id)` ne porte pas — le lecteur
    est `downloadVatReturnDocument(vatReturnId, id)` de 84-6b (D-6b) ; la visionneuse tient `vatReturnId` parmi ses
    primitives dérivées (`kind`, `id`, `pdfStatus`) ; (c) `entryDocumentFileName` : `fileName`, à défaut
    `decompte-tva-{id}` ; (d) `entryDocumentKindLabel` : « Pièce du décompte TVA », **précisé par le genre de pièce avec
    la table `VAT_RETURN_DOCUMENT_KIND_LABELS` de 84-6b** (« XML envoyé », « PDF du portail », « Autre pièce » : aucune
    seconde table, DRY) ; (e) `entryDocumentItemLabel` : le genre précisé, puis le nom du fichier, **sans numéro**
    (`number` est nul pour ce genre : le repli actuel `#{id}` montrerait l'identifiant interne de la pièce) — une clé
    à variables `reports-nav-documents-item-vat-return-document` (« { $kind } — { $fileName } », à défaut du nom
    « { $kind } »), patron de `reports-nav-documents-item-file` ; (f) `entryDocumentErrorMessage` : pour ce genre, une erreur d'API affiche **le message du serveur**
    (`410 VAT_RETURN_DOCUMENT_GONE` : « une seule traduction par refus, celle de 84-6a », 84-6b C-6b-2 — aucun texte
    neuf ici). Un XML s'affiche par le lien « Télécharger » de `DocumentPreview` (type non affichable, comportement
    existant). **Ordre** : celui du serveur (genre, puis identifiant, tva4b-2) est respecté ; la **pièce sélectionnée
    d'office** est le PDF du portail quand la liste en porte un (`preferredDocument(documents)`, fonction pure de
    `entry-documents.ts`, qui rend sinon `documents[0]`, comportement actuel), pour que le justificatif attendu s'affiche
    sans clic (C-6-9). Le Journal et le Grand livre (icône `hasDocuments`) montrent les mêmes pièces sans autre
    changement.
12. **AC-12 — La contre-passation de l'écriture de décompte.** L'écriture inverse passée par `DELETE …/settlement`
    (C-0-5) n'est pas une écriture de décompte (`vatSettlement: null`) : elle garde le renvoi « Contre-passe
    l'écriture n° … » existant, rien de plus (C-6-6).

### C. La concordance — une écriture de décompte d'une autre période

13. **AC-13 — L'écart affiché.** Un écart de genre `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` (tva4b-2, AC-3 ; son libellé dans
    `CONCORDANCE_KIND_LABELS` est **posé par tva4b-2**, que la garde G33 (g) oblige) s'affiche dans la liste existante
    avec, dans la cellule *Genre*, la mention « décompte {période} » et un lien vers ce décompte
    (`vatReturnHref(settledVatReturn.vatReturnId)`), lus du champ `settledVatReturn` de l'écart (forme `VatReturnRef`,
    AC-14) ; `data-testid="vat-concordance-settlement-link"`. Sans `settledVatReturn` (serveur antérieur ou champ absent),
    le libellé seul, sans lien. Le type `ConcordanceKind` (`vat-concordance.types.ts`) gagne la valeur ; le pied de la
    liste (sommes d'effets) est inchangé : l'effet de l'écart est celui du serveur. Si la section porte un résumé « à
    faire » (la phrase des lignes sans code, `sansCode`, `VatConcordanceSection.svelte:91,259`), aucune phrase neuve n'y
    est ajoutée (C-6-7).
### D. Commun

14. **AC-14 — Une seule référence de décompte.** Le type `VatReturnRef` (`{ year, period, periodicity: string,
    kind, revision?: number, periodStart?, periodEnd?, vatReturnId? }` : les champs des formes du serveur —
    `settledVatReturn` et `vatSettlement` complets ; `vatLiability.vatReturn` sans `vatReturnId`, l'id
    étant `target.id`) et le helper **`vatReturnRefLabel(ref)`** vivent dans `vat-returns/vat-returns-labels.ts` :
    période par `vatAnnualPeriodLabel` (existant, `vat-returns/vat-annual.ts:59`) pour `initial` et `correction`,
    suivie du genre pour `correction` (« Trimestre 2 de 2026 — Décompte rectificatif, version 2 », `version` étant ici la
    `revision` du serveur, jamais le verrou optimiste) ; pour `annual`, « Concordance annuelle {year} ». `periodicity` est fournie aux trois objets par tva4b-4 (C-4-18) : `vatAnnualPeriodLabel` la lit telle quelle, sans repli pour son absence ; son repli pour une valeur inconnue reste celui du helper (`vat-annual.ts:59`). S'y ajoute **`vatReturnHref(id)`** (`/vat?returnId={id}`), écrite par
    l'écrivain canonique de l'adresse de l'écran, `buildVatFormSearch({ year: null, period: null, box: null, rate:
    null, returnId: id })` (`vat-form/vat-form-url.ts`), comme le fait déjà `vat-returns-labels.ts:176` — aucun gabarit
    littéral de plus ; le lien du gel de TVA de la fiche (`journal-entries/[id]/+page.svelte:767`, 84-4b, littéral) passe
    à `vatReturnHref`, même adresse, tests de 84-4b verts sans retouche. Les écrans (AC-1, AC-9, AC-13, AC-20, AC-21) et le dialogue (AC-6)
    l'emploient ; aucun autre gabarit de période n'est écrit. Si tva4b-5 crée déjà un tel helper (D-5), celui-là est
    réemployé et ce critère se réduit à son emploi.
15. **AC-15 — i18n.** Toute chaîne neuve passe par `i18nMsg` à clé **littérale** (gardes des clés à variables), dans les
    quatre catalogues (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), préfixes
    `reconciliation-vat-liability-*`, `reconciliation-cancel-confirm-vat-liability-*`,
    `reconciliation-cancel-done-vat-liability-*`, `reconciliation-failed-vat-*`, `journal-entries-vat-settlement-*`,
    `reports-nav-documents-kind-vat-return`, `reports-nav-documents-item-vat-return-document`,
    `vat-form-concordance-settlement-*`, `vat-returns-ref-*`, `open-items-document-vat-return`. **Ne sont pas écrits ici** :
    `journal-entries-reverse-blocked-vat-return` (tva4b-1), le libellé du genre d'écart (tva4b-2), les libellés des
    genres de pièce (84-6b), le message de `VAT_RETURN_DOCUMENT_GONE` (84-6a), les textes serveur réemployés par l'AC-5
    (`error-vat-return-not-filed`, `error-vat-settlement-account-missing`). `sitesTotal`
    (`frontend/src/lib/shared/i18n-keys.test.ts`) est **relevé par la garde** (« expected N to be M ») et commenté avec sa
    ventilation, jamais additionné à la main.
16. **AC-16 — Manuel FR.** `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` : un paragraphe
    « Le paiement d'un décompte de TVA » (`\label{sec:matching-tva}`) dans *Algorithme de matching* — ce qui est
    proposé (référence RF confirmée, montant, sens), la proposition au montant seul, l'écart signalé, l'acceptation, ce que
    fait l'annulation ; renvois vers `\ref{sec:depot-tva}` et `\ref{sec:decompte-tva-payer}` (tva4b-5). Un taux cité en exemple s'écrit « 8,1 % » (décision du mainteneur du 2026-12-10) ; aucun formulaire n'est décrit (C-0-18). Une phrase dans
    *Annuler un rapprochement* (`\label{sec:annuler-rapprochement}`). `rapports-comptables.tex`, *Concordance*
    (`sec:decompte-tva-concordance`) : l'écart « écriture de décompte d'une autre période », sa cause (date choisie hors de
    la période, C-0-8) et son remède, et le bloc des écritures de décompte écartées. `ecritures-comptables.tex` :
    l'écriture de décompte reconnue sur sa fiche, pourquoi elle ne se modifie pas, ses justificatifs. `.tex` seulement,
    **aucun PDF** (règle des fichiers communs). Chaque phrase se vérifie contre le code livré (axe « manuel » des passes
    de revue).
17. **AC-17 — Captures.** Captures (thème clair) prises sur une base de démonstration, hors dépôt
    (`kesh-gate-logs/…`, `KESH_E2E_CAPTURES_DIR`) : la ligne proposée sans écart, avec écart, au montant seul, en
    remboursement ; le bilan après acceptation ; le dialogue d'annulation ; la fiche de l'écriture de décompte (bandeau,
    motif, bouton) ; le dialogue des justificatifs avec le PDF du portail ; l'écart de concordance avec son lien et le
    bloc des écritures écartées ; une ligne de poste ouvert du compte de décompte. Jointes au Dev Agent Record et au
    prompt de la revue de code.
18. **AC-18 — RBAC et multi-société.** Aucune route neuve. Le champ `vatSettlement` suit les droits du détail (tout rôle
    authentifié, clés en lecture comprises : `EXIGENCE_DETAIL`, `services/ecritures.rs:49-52`) et ne lit que la société du
    contexte (test d'une seconde société : `404` inchangé, et un décompte d'une autre société ne désigne jamais
    l'écriture). L'écran de réconciliation garde son accès actuel (Comptable, Administrateur). Aucun geste d'écriture
    neuf : **rien à auditer** dans cette story (`vat_return.paid` et `vat_return.payment_cancelled` sont posés par
    tva4b-4) ; l'E2E vérifie leur présence au journal d'audit après acceptation et annulation (contrat de tva4b-4 vu
    de bout en bout).
19. **AC-19 — `docs/api-external.md`.** Le paragraphe « Le détail d'une écriture » (`:1674`) documente `vatSettlement`
    (forme, `null`, décompte annulé) ; § « Les justificatifs d'une écriture » (`:1676`) : rien si tva4b-2 l'a écrit
    (tva4b-2, AC-9), sinon la puce du genre neuf. Version : « *depuis la release de l'Epic TVA-4b* ».

### E. Compléments de la validation P1 (sites que la première rédaction omettait)

20. **AC-20 — L'exclusion, visible : `settlementEntries`.** Le résultat de la concordance (tva4b-2, AC-2) porte
    `settlementEntries` : les écritures de décompte **écartées** de la comparaison, chacune `{ entryId, entryNumber,
    entryDate, state, settledVatReturn, effectTaxDue, effectInputTax }` (`state` ∈ `live` | `cancelled` | `reversal`).
    L'écran les montre dans un bloc **sous la liste des écarts**, présent **seulement si la liste est non vide** (champ
    absent d'un serveur antérieur : pas de bloc) : titre « Écritures de décompte écartées de la comparaison », phrase
    « L'écriture de décompte solde la TVA de sa période : elle n'est pas une opération imposable, elle n'entre ni dans le
    grand livre ni dans les écarts. », puis un tableau — écriture n° (lien par le composant existant `EntryLink`, déjà importé par la section, `:20`), date, état
    (« en vigueur », « annulée », « contre-passation » ; valeur inconnue, brute), décompte (`vatReturnRefLabel` + lien),
    effets (`formatReportAmount`, chaînes du serveur). `data-testid="vat-concordance-settlement-entries"` et
    `vat-concordance-settlement-entry`. Le bloc n'entre ni dans le pied, ni dans le statut, ni dans le décompte « N
    écarts » : aucun calcul. *(Sans lui, l'exclusion serait visible à l'API seulement : tva4b-2 l'avait signalé à sa
    validation, C-6-11.)*

21. **AC-21 — Les postes ouverts.** Le serveur sert `document.type = "vatReturn"` pour une ligne du compte de décompte
    (tva4b-1, AC-19, `document_owners` : `id` = le décompte, `number` nul) : `DocumentType`
    (`open-items/open-items.types.ts:12-17`) gagne `'vatReturn'` ; `documentHref` (`open-items.ts:117-135`) rend
    `vatReturnHref(doc.id)` ; `documentLabel` (`open-items-labels.ts`) rend « décompte TVA » (clé
    `open-items-document-vat-return`) ; `noCheckboxLabel` (`:115`) traite `vatReturn` comme `bankTransaction` — la phrase
    « son lettrage suit sa pièce et ses règlements » serait fausse (le lettrage manuel d'une ligne du compte de décompte
    est permis, tva4b-1 C-1-8). Sans cela, la cellule *Pièce* d'une telle ligne reste vide (le défaut du `switch` rend
    `''`). Tests : `open-items.test.ts`, `open-items-labels.test.ts`, `OpenItemsTable.test.ts`.

## Tasks / Subtasks

- [x] **T0 — Recontrôle des dépendances** (avant toute ligne) : lire au code livré de tva4b-1, tva4b-2, tva4b-4,
  tva4b-5 et 84-6b les noms exacts attendus en D-1 à D-6b (candidate `vatLiability`, corps d'acceptation, `kind`
  d'annulation, codes de `failed[]`, genre de justificatif, genre d'écart, `settledVatReturn`, `settlementEntries`,
  motif, clé du motif, helper de période, lecteur de pièce, `VAT_RETURN_DOCUMENT_KIND_LABELS`, `formatRfReference`,
  `periodicity` de `vatLiability.vatReturn`) ; écrire au Change Log les écarts et la ligne lue (`grep -nF`). Un nom
  différent : la fiche suit le code, sans renommer chez la sœur.
- [x] **T1 — Tests d'abord** (AC-1 à AC-15, AC-20, AC-21) : écrire les tests Vitest et Rust ci-dessous ; les lancer
  rouges sans le code (gate ciblé), consigner le rouge.
- [x] **T2 — Serveur : `vatSettlement`** (AC-8, AC-18, AC-19) — *retirée si une sœur l'a déjà livré (T0)*.
  - [x] `kesh-db` : `vat_returns::find_settlement_ref_of_entry(executor, company_id, entry_id) -> Option<ReferenceDeDecompte>`
    (une requête, `WHERE company_id = ? AND settlement_entry_id = ?`, index `uq_vat_returns_settlement_entry` de tva4b-1),
    dans `repositories/vat_returns.rs` ; le type `ReferenceDeDecompte` et sa conversion depuis une ligne sont ceux de
    tva4b-2 (AC-1), **réemployés** — pas de seconde structure.
  - [x] `kesh-api/src/services/ecritures.rs` : champ `decompte_tva` de `DetailEcriture`, lu dans la transaction de
    `detail` (après `piece_source`) ; la garde `get_journal_entry_reads_in_one_transaction` couvre la lecture.
  - [x] `routes/journal_entries.rs` : `vat_settlement: Option<…>` (camelCase, la sérialisation de `ReferenceDeDecompte`) ;
    `docs/api-external.md`.
  - [x] Le serveur MCP (`mcp/outils/ecritures.rs`) n'expose pas le champ (C-6-1, écrit).
- [x] **T3 — Référence de décompte** (AC-14) : `VatReturnRef`, `vatReturnRefLabel`, `vatReturnHref` (par
  `buildVatFormSearch`) et `unsignedAmountString` (C-6-16 ; réemployée si tva4b-5 l'a déjà écrite) dans
  `vat-returns-labels.ts`.
- [x] **T4 — Rapprochement** (AC-1 à AC-7) : types (`reconciliation.types.ts` : `CandidateType`, champ `vatLiability` de
  la candidate, variante d'`AcceptProposalInput`, `vatLiability` d'`AcceptedProposal`, `kind` et `vatLiability` de
  `ReconciliationTransactionResponse` et de `CancelReconciliationResponse`) ; rendu fermé, corps, bilan (relevé de la
  candidate avant `load()`, remise à zéro par `clearBatchReport`) dans `ReconciliationProposals.svelte` ;
  `vatLiabilityTargetLabel` et les phrases par cible dans le module neuf `reconciliation/vat-liability-label.ts`
  (C-0-16, C-6-14) ; genre de candidate inconnu compté par `selectionHasUnmatched` (C-6-15) ; libellés de
  `failed-proposal-label.ts` (en-tête recompté) ; phrase et toast d'annulation, selon la cible et le sens
  (`CancelReconciliationDialog.svelte`, `reconciliation-cancel.ts`).
- [x] **T5 — Fiche d'écriture** (AC-8 à AC-12) : type `vatSettlement` et motif `OWNED_BY_VAT_RETURN`
  (`journal-entries.types.ts`), `blocker-messages.ts` (repli recopié de tva4b-1), `line-attributes-offer.ts`,
  `form-helpers.ts`, `blocker-messages-keys.test.ts` ; bandeau, lien et bouton *Justificatifs* dans
  `routes/(app)/journal-entries/[id]/+page.svelte` (une instance d'`EntryDocuments` ; le lien du gel de TVA, `:767`,
  passe à `vatReturnHref`, AC-14) ; genre neuf dans
  `reports.types.ts`, `entry-documents.ts` (les six sites de l'AC-11, signature du lecteur) et
  `EntryDocumentsViewer.svelte`.
- [x] **T6 — Concordance** (AC-13, AC-20) : `settledVatReturn`, `settlementEntries` et la valeur de `ConcordanceKind`
  dans `vat-concordance.types.ts` ; mention, lien et bloc dans `VatConcordanceSection.svelte`.
- [x] **T6 bis — Postes ouverts** (AC-21) : `open-items.types.ts`, `open-items.ts`, `open-items-labels.ts`.
- [x] **T7 — i18n** (AC-15) : quatre catalogues ; `sitesTotal` relevé par la garde.
- [x] **T8 — Manuel FR et `docs/api-external.md`** (AC-16, AC-19), `.tex` seulement.
- [x] **T9 — E2E** `frontend/tests/e2e/reconciliation-vat-liability.spec.ts` (ci-dessous) et captures (AC-17).
- [x] **T10 — Gates** : par story (`CLAUDE.md` ; consigne du mainteneur « par story : nextest + front + E2E
  partiel ; gate-ci et E2E complet en fin d'epic ») : `fmt`, `clippy` du workspace, nextest des binaires touchés
  (`kesh-db` touché par T2 : **gate nextest complet**, exception `kesh-db` de `CLAUDE.md`), `npm run check`,
  `lint-i18n-ownership`, `test:unit`, `build`, les specs E2E de la réconciliation, de la fiche, de la TVA et des postes
  ouverts.
- [x] **T11 — Notes de version** recopiées à la section ci-dessous ; aucun `CHANGELOG.md`.
- *Ordre conseillé (dérogation de splitting, ci-dessous)* : **6a** = T3, T4, la part rapprochement de T7 à T9 ; **6b** =
  T2, T5, T6, T6 bis, le reste. Deux séries de commits, chacune avec son gate ciblé, une seule revue de code par partie.

## Tests prescrits (écrits avant le code)

**Vitest**
- `ReconciliationProposals.test.ts` : (a) une candidate `vat_liability` débit → badge, « Paiement du décompte TVA
  Trimestre 2 de 2026 », montant sans signe, RF, lien `/vat?returnId=…` ; (b) remboursement (`amountDue` négatif) →
  « Remboursement… », montant sans `-` ; (c) `amountGap` positif → « dépasse de », négatif → « inférieur de », `null` et
  `"0.00"` → absente ; `referenceMatched: false` → la phrase du montant seul ; (d) *Accepter* envoie `{ type:
  'vat_liability', bankTransactionId, target }` avec `target` **recopié** (kind inconnu compris : recopié tel quel, ligne
  libellée « cible inconnue ») ; (e) lot mixte des quatre genres → quatre corps distincts ; (f) bilan d'un `accepted[]`
  portant `vatLiability` : période lue de la candidate relevée avant `load()`, repli « n° id » ; il survit à la
  relecture et `clearBatchReport()` l'efface ; (g) ligne `vat_liability` signalée « déjà comptabilisée » → la
  confirmation existante ; (h) candidate d'un `candidateType` inconnu → ligne neutre, jamais « #null », et, cochée,
  *Accepter* grisé (aucun `throw` de lot) ; (i) `target.kind` inconnu (avec `vatReturn: null`) → ligne, écart et bilan
  aux phrases neutres : **aucune** ne contient « décompte ».
- `failed-proposal-label.test.ts` : chacun des sept codes, avec et sans `details` ; les deux codes communs avec un
  `details.target` de `kind` `vat_return` → « du décompte TVA n° { $id } », de `kind` inconnu → aucun « décompte » ; décompte des codes recompté.
- `vat-liability-label.test.ts` : `vatLiabilityTargetLabel` (décompte = `vatReturnRefLabel` exactement ; `vatReturn`
  nul → « n° id » ; `kind` inconnu → « la dette de TVA ») ; la fonction de phrases rend la variante décompte et la variante neutre.
- `CancelReconciliationDialog.test.ts` : `kind = 'vat_liability'` → phrase paiement / remboursement, sans `vatText` ;
  `target.kind` inconnu → phrase de l'écriture propre ; les phrases des autres genres inchangées.
- `reconciliation-cancel.test.ts` : toast nommant le décompte, `payment` (« à payer ») et `refund` (« en attente de
  remboursement ») ; cible inconnue → toast générique.
- `blocker-messages.test.ts`, `blocker-messages-keys.test.ts`, `line-attributes-offer.test.ts`,
  `form-helpers.test.ts` : `OWNED_BY_VAT_RETURN` (libellé, clé, garde de propriété, `stale`).
- `journal-entry-page.test.ts` : `vatSettlement` présent → bandeau, lien, bouton *Justificatifs* (rôle Consultation
  compris) ; absent → rien ; motif `OWNED_BY_VAT_RETURN` affiché, *Modifier*/*Contre-passer* absents.
- `entry-documents.test.ts`, `EntryDocumentsViewer.test.ts` : lecteur (appelé avec `vatReturnId` **et** l'id de la
  pièce), nom, libellé de genre par `documentKind`, `preferredDocument` (PDF du portail d'abord, `documents[0]` sinon,
  listes sans pièce de décompte inchangées), erreur `410` rendue par le message du serveur ; signature du lecteur
  des trois genres existants inchangée en comportement.
- `VatConcordanceSection.test.ts` : écart `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` avec `settledVatReturn` → lien ; sans →
  libellé seul ; pied inchangé ; `settlementEntries` non vide → bloc (trois états, valeur inconnue brute, liens),
  vide ou absent → aucun bloc, statut et « N écarts » inchangés.
- `vat-returns-labels.test.ts` : `vatReturnRefLabel` pour `initial`, `correction` (révision), `annual`, périodicité
  inconnue (repli du helper) ; `vatReturnHref` (égale à l'adresse de `buildVatFormSearch`) ; `unsignedAmountString`
  (`"-12.50"` → `"12.50"`, `"12.50"` inchangé, chaîne vide).
- `open-items.test.ts`, `open-items-labels.test.ts`, `OpenItemsTable.test.ts` : un poste de type `vatReturn` (lien
  `/vat?returnId=`, libellé « décompte TVA », sans la phrase « son lettrage suit sa pièce »).

**Rust** (`crates/kesh-api/tests/`, fichier du détail existant ou `journal_entry_vat_settlement_e2e.rs`)
- l'écriture de décompte d'un décompte comptabilisé → `vatSettlement` complet (forme de `settledVatReturn`) ; écriture
  ordinaire → `null` ; après `DELETE …/settlement` → `null` sur l'écriture d'origine et sur son inverse ; seconde société
  → `404` ; un décompte d'une autre société dont `settlement_entry_id` vaudrait le même identifiant est impossible (clé
  étrangère) mais la requête filtre `company_id` : test de la requête du dépôt avec deux sociétés.

**E2E** `reconciliation-vat-liability.spec.ts` (montage de `reconciliation-supplier.spec.ts`, fixture CAMT synthétique
`camt053_v04_minimal.xml` réécrite en `DBIT` avec la référence RF du décompte dans `<Strd><CdtrRefInf><Ref>`) :
1. par l'API : réglages TVA effective, écritures codées d'une période dédiée à la spec (année et période non employées
   par `vat-returns.spec.ts` ni `vat-return-correction.spec.ts`, nommées en tête), `fileVatReturnViaApi`, pièce
   `portal_pdf` jointe (`POST …/documents`), comptabilisation par l'aide `settleVatReturnViaApi(ctx, id, version)` de
   tva4b-5 (`vat-form-fixtures.ts`, sa T9 ; réemployée, non recopiée), `PUT …/payment` (RF ISO 11649 valide, montant) ;
2. import du relevé ; *Réconciliation* → la ligne proposée (AC-1), capture ; *Accepter* → bilan (AC-4) ; le décompte
   dit « payé » (écran de tva4b-5, ou `GET /vat-returns/{id}` : `paymentEntryId` posé) ; `vat_return.paid` au journal
   d'audit ;
3. fiche de l'écriture de décompte : bandeau, lien vers le décompte, motif, *Justificatifs* → le PDF du portail
   affiché ;
4. détail de l'import → *Annuler le rapprochement* → phrase d'AC-6 → confirmé → le décompte redevient à payer
   (`paymentEntryId` nul), `vat_return.payment_cancelled` au journal, la ligne revient à la réconciliation ;
5. (second test) une comptabilisation datée hors de sa période (C-0-8) → la concordance de la période de la date liste
   l'écart avec son lien (AC-13), et la concordance de la période du décompte montre l'écriture dans le bloc des écritures
   écartées (AC-20) ;
6. (troisième test, court) le poste ouvert du compte de décompte, lu à l'écran des postes ouverts : sa pièce est un lien
   vers le décompte (AC-21).
Montants, références et contreparties uniques par exécution. Un décompte déposé ne se supprime pas
(`VAT_RETURN_IMMUTABLE`) : la spec part de `seedTestState('with-company')` et ne nettoie que ce qui se défait
(rapprochement, import). Axe sur la ligne et le dialogue.

## Mutations prescrites (règles critiques)

- `onAccept` : supprimer la branche `vat_liability` → (d) et (e) rougissent ; envoyer `invoiceId` au lieu de `target`, ou
  reconstruire `target` au lieu de le recopier → (d) rougit.
- `vatSettlement` : retirer le filtre `company_id` de la requête du dépôt → le test à deux sociétés rougit ; lire hors
  de la transaction de `detail` → la garde `get_journal_entry_reads_in_one_transaction` rougit.
- `OWNED_BY_VAT_RETURN` retiré d'`OWNERSHIP_BLOCKERS` → `line-attributes-offer.test.ts` rougit ; retiré du `switch` →
  le type-check (`npm run check`) rougit.
- Écart d'AC-2 affiché quand `amountGap` vaut `null` ou `"0.00"` → (c) rougit ; signe lu à l'envers → (c) rougit.
- Phrase de TVA montrée pour `kind = 'vat_liability'` → test du dialogue rougit.
- Cible de `kind` inconnu libellée comme un décompte (ligne, écart, bilan, refus communs) → (d), (i) et le test des
  libellés rougissent.
- Toast d'annulation sans lecture de `direction` → le cas `refund` de `reconciliation-cancel.test.ts` rougit.
- Genre de candidate inconnu non compté par `selectionHasUnmatched` → (h) rougit.
- Lecteur appelé avec `(kind, id)` sans `vatReturnId` → test du lecteur rougit.
- `settlementEntries` compté dans le pied ou dans « N écarts » → test de la section rougit.
- `noCheckboxLabel` sans l'exception `vatReturn` → test des postes ouverts rougit.

## Inventaire des sites non résolus (genres affichés)

L'écran reçoit cinq listes fermées où cette story ajoute une valeur. Pour chacune, les sites qui **ne résolvent
pas** la valeur neuve, à lister à T0 par grep et à résoudre ou écrire comme angle mort :
- `candidateType` : `grep -rnF "candidateType" frontend/src` — relevé du 2026-12-10, hors tests : seuls
  `ReconciliationProposals.svelte:647-674` (chaîne de `onAccept`, `throw` final : sûr) et `:877-956` (rendu :
  **la branche finale `{:else}` rend toute valeur non reconnue comme une facture** — fermée par l'AC-7) lisent la valeur ;
  `reconciliation.types.ts:27-30` la déclare ; aucun autre fichier. Un site de prestataire (`provider/…`) ne reçoit pas
  `vat_liability` (réconciliation générique seule) : angle mort assumé, écrit.
- `kind` du rapprochement : `grep -rnF "grouped_settlement" frontend/src` — `CancelReconciliationDialog.svelte`
  (`:104`, `:128`, `:138`, `:156`, `:203-245`, `:262`), `reconciliation-cancel.ts` ; chaque site dit ce qu'il fait d'un
  `vat_liability` (aucun n'en fait quelque chose de faux : tous testent l'égalité avec un genre précis, le repli est la
  phrase de l'écriture propre, **sans** `vatText` puisque `kind !== 'entry'`).
- `EntryDocumentKind` : les trois `switch` d'`entry-documents.ts` (`readerOf` `:40-49`, `entryDocumentFileName` `:70-80`,
  `entryDocumentKindLabel` `:93-103`), `entryDocumentItemLabel` (`:110-121`) et `entryDocumentErrorMessage` (`:130-141`,
  tests de `kind` par `if`), `EntryDocumentsViewer.svelte` (`isNotIssuedInvoice` ne concerne que `invoice` ; les
  primitives `kind`/`id`) ; tout `switch` sans `default` fait rougir le type-check (voulu).
- `DocumentType` des postes ouverts : `documentHref` (`open-items.ts:117-135`, `default` : `never`), `documentLabel`
  (`open-items-labels.ts`, idem), `noCheckboxLabel` (`:115`, test `!== 'bankTransaction'` : **site qui ne résout pas** la
  valeur neuve, AC-21) ; `DocumentCell.svelte` n'a pas de `switch`.
- `ConcordanceKind` / `CONCORDANCE_KIND_LABELS` : la garde G33 (g) tient la table ; `VatConcordanceSection.svelte` lit
  `kind` (`sansCode`, `data-kind`) sans `switch` ; la valeur neuve s'y affiche par la table.

## Dev Notes

### Code existant à lire (lignes au 2026-12-10, worktree `epic/tva-4b-comptabiliser`)

- Rapprochement : `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte` (en-tête `:1-70`,
  `onAccept` `:628-691`, `clearBatchReport` `:184-190`, rendu des candidates `:871-960`, bilan des échecs `:1150-1170`) ;
  `reconciliation.types.ts` (`CandidateType` `:27`, `ReconciliationCandidate`, `AcceptProposalInput` `:132`,
  `AcceptedProposal` `:177`, `ReconciliationTransactionResponse.kind` `:341`, `CancelReconciliationResponse` `:401`) ;
  `failed-proposal-label.ts` (en-tête d'inventaire, **69 codes** à 84-2, 87 `case`) ;
  `CancelReconciliationDialog.svelte` (`confirmText` `:195-250`, `vatText` `:261`) ; `reconciliation-cancel.ts` ;
  page hôte de l'annulation : `routes/(app)/bank-import/[id]/+page.svelte:175-225` ; libellés de pièce réemployables :
  `supplier-invoices/supplier-invoice-label.ts`.
- Fiche d'écriture : `routes/(app)/journal-entries/[id]/+page.svelte` (boutons `:668-720`, motifs `:722-790`, renvois
  croisés `:840-862`, document fournisseur `:864-900`) ; `journal-entries.types.ts` (`ReversalBlocker` `:178`,
  `JournalEntryDetailResponse`, `EditPermission`) ; `blocker-messages.ts` ; `line-attributes-offer.ts:41-62` ;
  `form-helpers.ts:176-191` ; `edit-permission-messages.ts` (gel de TVA, inchangé).
- Justificatifs : `reports/EntryDocuments.svelte` (`openFor`, snippet `entryDocumentsButton`),
  `EntryDocumentsViewer.svelte`, `entry-documents.ts`, `reports.types.ts:570-590` ; `DocumentPreview.svelte` (PDF et
  images affichés, autres types : lien de téléchargement).
- Concordance : `vat-form/VatConcordanceSection.svelte` (liste `:196-250`), `vat-concordance.types.ts`,
  `vat-concordance-labels.ts` (forme imposée par G33 (g) : une entrée par ligne, aucun commentaire dans le bloc).
- Postes ouverts : `open-items/open-items.types.ts:12-17`, `open-items.ts:117-135`, `open-items-labels.ts:105-170`.
- Décomptes : `vat-returns/vat-returns-labels.ts` (`vatReturnKindLabel` `:43`), `vat-returns/vat-annual.ts:59`
  (`vatAnnualPeriodLabel`), `vat-form/vat-form-labels.ts:122` ; lien `/vat?returnId=` (`journal-entries/[id]/+page.svelte:767`,
  Story 84-4b).
- Serveur du détail : `crates/kesh-api/src/routes/journal_entries.rs:337` (`source_document`, patron du champ),
  `:705-736` (`get_journal_entry`) ; `services/ecritures.rs:220-283` (`DetailEcriture`, `detail`) ; dépôt
  `crates/kesh-db/src/repositories/vat_returns.rs` (84-1) ; `imported_supplier_invoices::find_source_document_of_entry`
  (`:409`, patron de la lecture).

### Ce qui doit être préservé

Les trois genres de candidates, leurs corps, la garde « déjà comptabilisée » et celle du versement de prestataire ;
les phrases d'annulation existantes ; le bloc du gel de TVA de la fiche (84-4b AC-15) ; l'icône des justificatifs du
Journal et du Grand livre ; la forme de `vat-concordance-labels.ts` (G33 (g)) ; le comportement des trois lecteurs de
justificatifs existants.

### Garde-fous

- **Aucun calcul de montant à l'écran** (chaînes décimales du serveur, `formatAmountString`/`formatReportAmount`) :
  seuls le retrait du `-` de tête et le test du signe se font **sur la chaîne** (`unsignedAmountString`).
- **Aucune clé calculée** : un appel `i18nMsg` à clé littérale par libellé (gardes i18n).
- `switch` exhaustifs avec affectation à `never` et retour `''` (patron de `blocker-messages.ts`).
- Les PDF des manuels ne se commitent pas (fichiers communs) ; `CHANGELOG.md` non plus.
- Aucun nom de code du jeu suisse en dur : la période vient de la référence de décompte, la juridiction n'est pas
  nommée.
- **Un seul texte par clé** : les clés posées par une sœur (`journal-entries-reverse-blocked-vat-return`, libellé du
  genre d'écart, genres de pièce) se **lisent**, ne s'écrivent pas ici.
- **Règle d'interface du mainteneur (C-0-18)** : cette story n'ajoute **aucun formulaire**. Ses dialogues sont des
  confirmations (`CancelReconciliationDialog`, `AlreadyBookedConfirmDialog`, existants) ou la visionneuse existante des
  justificatifs (`EntryDocuments`, sans champ de saisie) : ils restent des dialogues. La fiche d'écriture garde sa page
  entière. Aucun taux n'est affiché (règle « 8,1 % », C-0-17, sans objet ici).

### Dérogation à la règle de splitting

*Jugée à la validation P1 (signal déclaré au Project Lead, non appliqué : C-0-10 interdit de découper sans accord).* La
story touche plus de cinq modules au sens de la règle : côté écran, six dossiers de fonctionnalité (`reconciliation`,
`journal-entries`, `reports`, `vat-form`, `vat-returns`, `open-items`) et, par T2, `kesh-api` et `kesh-db`. Elle est
gardée entière, comme découpée au kickoff : chaque site d'écran est une **branche de plus dans une liste fermée
existante** (patron de la facture fournisseur, Story 30-1b ; patron du document fournisseur, Story 30-2c), sans règle
métier neuve — les règles sont dans tva4b-1, tva4b-2 et tva4b-4 ; T2 est une lecture d'une ligne. Risque accepté : une
revue large ; atténuations : l'inventaire des sites non résolus, **l'ordre 6a/6b des tâches** (deux séries de commits à
gate ciblé, chaque partie revue à part : la partie rapprochement ne dépend que de tva4b-4 et la partie fiche/concordance
que de tva4b-1 et tva4b-2, seuls `vat-returns-labels.ts` et les catalogues leur sont communs). **Recommandation à
l'orchestrateur** : le découpage en deux fiches (6a rapprochement ; 6b fiche d'écriture, concordance, postes ouverts,
`vatSettlement`) est sain — les deux moitiés ne partagent aucune règle — et devient le choix par défaut si la première
revue de code remonte un MEDIUM sur plus de deux dossiers.

### Project Structure Notes

Fichiers neufs : `frontend/tests/e2e/reconciliation-vat-liability.spec.ts`,
`frontend/src/lib/features/reconciliation/vat-liability-label.ts` et son test (C-0-16) ; éventuellement
`crates/kesh-api/tests/journal_entry_vat_settlement_e2e.rs`. Tous les autres sont modifiés. Aucune migration.

### References

- Conception (hors dépôt) § 0 (5, 6), § 3.2, § 6.2, § 6.3 ; fichier d'epic (noms partagés, ligne tva4b-6) ; registre
  C-0-3, C-0-5, C-0-8, C-0-9, Q-0-2, Q-0-3.
- `CLAUDE.md` : § Recette visuelle, § E2E, § Un appariement automatique propose, § Pattern batch, § Travailler à
  plusieurs développeurs (fichiers communs), § Review Iteration Rule (axe manuel).

## Dépendances (à recontrôler à la validation et à T0)

*Relevées à la validation P1 dans les fiches sœurs telles que validées ; chaque nom est recontrôlé à T0 au code livré.*

- **D-1 — tva4b-1** (AC-19, AC-20) : `DocumentKind::VatReturn` → `ReversalBlocker::OwnedByVatReturn`, code sérialisé
  **`OWNED_BY_VAT_RETURN`**, rendu par `reversalBlockedBy` **et** `modificationBlockedBy` du détail ; clé
  `journal-entries-reverse-blocked-vat-return` **et son texte** posés par tva4b-1 dans les quatre catalogues (AC-10) ;
  `document_owners` rend `type = "vatReturn"` pour une ligne du compte de décompte (AC-21 ici) ; le recodage et
  l'appariement excluent l'écriture de décompte (rien à l'écran) ; `settlement_entry_id` remis à `NULL` par
  `DELETE …/settlement` ; index `uq_vat_returns_settlement_entry` (T2). tva4b-1 ne porte **aucun** changement d'écran.
  Les refus de forme des routes `…/settlement` (`400 VALIDATION_ERROR`, JSON, C-1-17 de tva4b-1) ne touchent pas cet
  écran : seul l'E2E les appelle, par l'aide de tva4b-5, avec des corps valides.
- **D-2 — tva4b-2** : (a) `GET /journal-entries/{id}/documents` rend les pièces du dépôt sous `kind: "vatReturnDocument"`,
  `id` = la pièce, **`vatReturnId`**, `documentKind`, `fileName`, `number: null`, tri genre puis identifiant ; (b) genre
  d'écart `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` avec son libellé dans `CONCORDANCE_KIND_LABELS` et les quatre catalogues ;
  (c) `settledVatReturn` de l'écart et de chaque entrée de `settlementEntries` (`{ vatReturnId, year, period,
  periodicity, kind, revision, periodStart, periodEnd }` — **`revision`, non `version`**) ; (d) **`settlementEntries`**
  `{ entryId, entryNumber, entryDate, state, settledVatReturn, effectTaxDue, effectInputTax }` — **cette story le montre
  (AC-20)** ; (e) `ReferenceDeDecompte` (`kesh-core`), réemployé par T2 ; (f) sa section de `docs/api-external.md`.
- **D-3 — tva4b-3** : `PUT …/payment` et la RF confirmée (montage de l'E2E seulement).
- **D-4 — tva4b-4** (AC-2, AC-5, AC-9, AC-12, AC-15, D-6.1) : forme exacte reprise en tête des critères (candidate
  `vatLiability.{target, direction, rfReference, amountDue, amountGap, referenceMatched, vatReturn}`, corps `{ type,
  bankTransactionId, target }`, `accepted[].vatLiability`, `kind` et `vatLiability` d'annulation, sept codes de
  `failed[]`, audit `vat_return.paid` et `vat_return.payment_cancelled`). **Reprise faite par tva4b-4** (C-4-18 de sa fiche) : `vatReturn` des trois
  objets (`candidate`, vue, réponse d'annulation) porte `periodicity`, que l'écran lit sans repli.
- **D-5 — tva4b-5** : l'écran du décompte (lien d'arrivée `/vat?returnId=`, statut payé ou ouvert visible) ;
  `formatRfReference` (T3 de tva4b-5, `vat-returns-labels.ts`), réemployée ; l'aide E2E `settleVatReturnViaApi(ctx, id,
  version)` (`vat-form-fixtures.ts`, tva4b-5 T9), réemployée ; le retrait du `-` de tête du montant (tva4b-5 AC-11) par
  `unsignedAmountString`, une seule aide pour les deux fiches (C-6-16) ; `sec:decompte-tva-payer` (manuel) ; s'il
  crée un helper de libellé de décompte, cette story le réemploie (AC-14) ; tva4b-5 ne touche ni la page de
  réconciliation, ni la fiche d'écriture, ni la concordance, ni le motif `OWNED_BY_VAT_RETURN`.
- **D-6b — 84-6b** (Epic 84, à développer) : `downloadVatReturnDocument(vatReturnId, docId)` dans
  `vat-returns/vat-return-documents.api.ts` — **le type de retour n'est pas fixé par 84-6b** (sa fiche décrit lecture
  par `getBlob` puis téléchargement) : à T0, si la fonction déclenche le téléchargement au lieu de rendre le `Blob`,
  un lecteur `getBlob` équivalent s'écrit ici sur `GET /api/v1/vat-returns/{id}/documents/{docId}` (84-6a), sans copier
  la lecture des en-têtes de 84-6b ; `VAT_RETURN_DOCUMENT_KIND_LABELS` (même module), réemployée.
- **Epic 83** : 83-3b (section de concordance) ; **Epic 84** : 84-3b et 84-4b (lien `/vat?returnId=`, gel de TVA de la
  fiche), 84-6a (route de la pièce, `410 VAT_RETURN_DOCUMENT_GONE`) ; **Epic 86** : aucune attente (TDFN et forfait
  refusés en amont, aucune proposition à afficher) ; **Epic 87** : 87-5b AC-6 attend ici `vatLiabilityTargetLabel`
  (nom, rôle et fichier `reconciliation/vat-liability-label.ts`, AC-1 ; C-0-16) : l'Epic 87 y **ajoute le cas**
  `vat_instalment` (référence et phrases) au lieu de la créer, et la branche de rendu `data-target-kind` ; `vatReturn`
  y vaut `null` (87-5a met `vatInstalment` à côté) ; limite écrite ici : tant que 87 n'est pas fusionnée, un
  `target.kind` autre que `vat_return` se rend avec les phrases neutres et reste acceptable.

## Choix autonomes et questions produit

- **C-6-1** — Le lien de l'écriture vers son décompte passe par un **champ additif `vatSettlement` du détail**, posé
  par cette story (T2), patron de `sourceDocument` (Story 30-2c), **de la forme de `settledVatReturn`** (tva4b-2) et
  du type `ReferenceDeDecompte` de `kesh-core` (réemploi). Alternatives : coder l'identifiant dans
  `reversalBlockedLabel` (détourne un libellé) ; chercher le décompte depuis l'écran par une liste (requête de plus,
  ambiguë) ; un type de plus avec `version` et `status` (la rédaction d'origine : faux ami du verrou optimiste). Si une
  sœur l'a déjà livré, T2 se retire (T0). Le serveur MCP n'expose pas le champ (son détail est un DTO propre ; ajout
  possible plus tard). Réversible avant fusion.
- **C-6-2** — Une seule référence de décompte (`VatReturnRef`, `vatReturnRefLabel`, `vatReturnHref`) pour tous les
  emplois (DRY), dans `vat-returns-labels.ts`, réemployant `vatAnnualPeriodLabel`.
- **C-6-3** — L'écart de montant se **signale dans la ligne** et au bilan, **sans dialogue de confirmation** :
  l'acceptation par lot reste un clic, la phrase dit le sens de l'écart et ce qui reste au compte de décompte (signaler,
  jamais bloquer). Alternative : dialogue à l'acceptation (plus lourd, aucune certitude d'erreur).
- **C-6-4** — Le libellé de la période est un lien vers le décompte dans la ligne proposée, la fiche et la
  concordance : une seule URL (`/vat?returnId=`), celle de 84-4b, écrite par `vatReturnHref`.
- **C-6-5** — Les justificatifs s'ouvrent sur la fiche par l'instance existante d'`EntryDocuments` (bouton), plutôt
  qu'une liste inline : même dialogue qu'au Journal. Offert seulement pour une écriture de décompte (le bouton pour
  toute écriture à justificatifs serait une évolution générale, hors périmètre).
- **C-6-6** — L'inverse d'une écriture de décompte n'est pas signalée comme telle : après annulation,
  `settlement_entry_id` est nul ; le journal d'audit (`vat_return.settlement_cancelled`) et le renvoi de contre-passation
  suffisent.
- **C-6-7** — Concordance : la période liée est montrée dans la cellule du genre ; aucune phrase de synthèse neuve dans
  le résumé « à faire ».
- **C-6-8** — Badge « TVA » d'une couleur propre (violet ; contraste AA vérifié par axe dans l'E2E), distinct des badges
  règle (bleu) et facture fournisseur (ambre).
- **C-6-9** — *(validation P1)* L'ordre des justificatifs est celui du serveur ; **la pièce sélectionnée d'office** est
  le PDF du portail quand il existe (`preferredDocument`), plutôt qu'un tri côté client. Motif : le justificatif attendu
  (conception § 6.2) s'affiche sans clic, sans toucher à l'ordre ni aux trois autres genres. Alternative : le tri du
  serveur seul (le XML, non affichable, s'ouvrirait d'abord). Réversible : une fonction pure.
- **C-6-10** — *(validation P1)* Le bilan d'une acceptation lit la période de **la candidate relevée avant la relecture**,
  non d'un champ de `accepted[]` (qui ne porte pas la période). Alternative : demander `vatReturn` à `accepted[]`
  (reprise chez tva4b-4, plus lourde pour une information que l'écran a déjà). Repli sûr : « n° id ».
- **C-6-11** — *(validation P1)* Les écritures de décompte écartées de la concordance **se montrent** dans un bloc
  (AC-20), sans entrer dans le pied ni le statut. Motif : rien n'est retranché en silence (tva4b-2, « pourquoi exclure
  plutôt que lister »). Alternative : aucun bloc (visible à l'API seulement) — écartée, c'était le trou signalé par
  tva4b-2.
- **C-6-12** — *(validation P1)* Une cible de `kind` inconnu (acompte de l'Epic 87 avant sa fusion, serveur plus récent)
  se **rend neutre et reste acceptable** : le corps recopie la cible telle quelle. Alternative : la griser (refuser
  d'accepter ce que l'écran ne sait pas dire) — écartée : le serveur est l'autorité de la cible, et un paiement de TVA
  proposé par le serveur ne se bloque pas à l'écran.
- **C-6-13** — *(validation P1)* Les postes ouverts reçoivent le type `vatReturn` ici (demande de tva4b-1) ; l'exception
  de `noCheckboxLabel` suit le lettrage manuel permis (tva4b-1 C-1-8).
- **C-6-14** — *(validation P2)* Les phrases qui nomment la cible (ligne, écart, bilan, refus communs, confirmation et
  toast d'annulation) sont **choisies par le `switch` sur `target.kind`** de `vat-liability-label.ts`, la référence les
  remplissant ; une valeur inconnue prend une variante neutre (« TVA », « la dette de TVA »), jamais « décompte ».
  Alternative : un seul gabarit à référence (« le paiement de { $cible } ») — écartée : l'article et l'accord changent
  avec la cible (« du décompte » / « de l'acompte », « redeviendra à payer » dit de l'un ou de l'autre) dans les quatre
  langues, si bien qu'un gabarit unique serait faux quelque part ; c'est la forme que 87-5b AC-6 décrit (« variante
  choisie par le même `switch` »). Réversible : une fonction pure.
- **C-6-15** — *(validation P2)* Une candidate d'un `candidateType` inconnu se traite comme une ligne sans candidate
  (cochable pour *Rejeter*, *Accepter* grisé et dit), au lieu d'être acceptable : l'écran ne sait construire aucun corps
  pour elle, et le `throw` d'`onAccept` ferait échouer tout le lot. Alternative : la masquer (perte d'information).
- **C-6-16** — *(validation P2)* `unsignedAmountString` vit dans `vat-returns/vat-returns-labels.ts`, partagée avec
  tva4b-5 (AC-11, même retrait du `-` de tête) ; la première story développée l'écrit, l'autre la réemploie (DRY).
  Alternative : une aide par fiche (deux copies d'une même règle).
- **Q-6-1** — Faut-il proposer le paiement **à l'écran du décompte** aussi (bouton « Rapprocher »)? Tranché non :
  le rapprochement ordinaire est le seul chemin du paiement (conception § 6.3, C-0-9) ; l'écran du décompte
  (tva4b-5) dit le statut et renvoie à la réconciliation.
- **Q-6-2** — Un remboursement (créance) proposé contre un crédit : libellé « Remboursement du décompte TVA … » ;
  l'intérêt rémunératoire (art. 88 al. 4 LTVA) n'est ni calculé ni affiché (comme l'intérêt moratoire, Q-0-4).

*Choix pris au développement (2026-12-13), sans effet sur une règle métier :*

- **C-6-17** — *(charte d'interface, P1/CO1/CO2, écart à C-6-8)* Le badge « TVA » est la **pastille commune**
  `StatusBadge`, **ton neutre** (jetons `--color-badge-neutral*`), et non une pastille violette faite à la main : la
  garde `pastilles-inventory.test.ts` (inventaire clos qui ne fait que raccourcir) refuse toute pastille faite main de
  plus (rouge au gate frontend, corrigé par `58f909a1e`), et la charte (`main`,
  PR #2081) n'admet que des jetons sémantiques (CO1) aux sens fixés (CO2), et aucun jeton violet n'existe hors de la
  palette des graphiques (CO7). Le gris neutre se distingue des badges existants (règle bleu, facture fournisseur
  ambre), dit « information sans conséquence », et son contraste est tenu par la garde `theme-contrastes` ; l'E2E le
  vérifie par axe (`color-contrast`). Alternatives : un jeton violet neuf dans `app.css` (un sens de couleur de plus,
  hors charte) ; le violet brut de Tailwind (CO1). Réversible : une classe.
- **C-6-18** — `VAT_SETTLEMENT_ACCOUNT_MISSING` réemploie le texte serveur `error-vat-settlement-account-missing`
  (tva4b-1) ; `VAT_RETURN_NOT_FOUND` réemploie `error-vat-return-not-found`. `VAT_RETURN_NOT_FILED` ne réemploie
  **pas** `error-vat-return-not-filed` (AC-5 l'envisageait) : ce texte parle de joindre une pièce, faux au
  rapprochement ; une clé propre `reconciliation-failed-vat-return-not-filed(-generic)` le remplace. Le premier code
  commun a `details: null` (C-4-22) : sa phrase ne nomme que le **rôle** du compte (« Décompte TVA »), jamais la cible.
- **C-6-19** — L'écart du bilan (AC-4) est une **seconde phrase** (« Écart de { $gap } laissé au compte de
  décompte. ») après « Décompte TVA … : paiement rapproché. », plutôt qu'un tiret au milieu de la phrase : quatre
  langues, une phrase entière chacune. Choisie par le même `switch` (variante neutre « … au compte de la dette de
  TVA », sans « décompte »).
- **C-6-20** — La confirmation d'annulation dit « sera passée dans « { $fiscalYear } » » comme les quatre phrases
  existantes du dialogue, et non « dans l'exercice « … » » (AC-6) : même gabarit pour tous les genres (P3 de la charte).
- **C-6-21** — Le libellé d'une pièce du dépôt dans la liste des justificatifs : « Pièce du décompte TVA (PDF du
  portail) — fichier.pdf » — le genre de l'entrée, précisé entre parenthèses par le libellé du genre de pièce de 84-6b
  (`vatReturnDocumentKindLabel`, une seule table), clé `reports-nav-documents-kind-vat-return-precise`.
- **C-6-22** — *Modifier les attributs* n'est **jamais** offert sur une écriture de décompte (`isVatSettlementEntry`,
  `line-attributes-offer.ts`) : son libellé et ses projets sont gardés (garde de propriété), et le serveur refuse
  aussi tout attribut de TVA (`409 OWNED_BY_VAT_RETURN`, rang 5 bis de `line_attributes.rs`). Sans ce choix, le bouton
  s'offrait (TVA « ouverte ») pour un refus certain. Limite écrite : la paire d'une comptabilisation annulée, que le
  serveur refuse de même, se lit `ALREADY_REVERSED` / `IS_A_REVERSAL` et garde le bouton (refus du serveur dans le
  dialogue).
- **C-6-23** — `vatSettlement` est **facultatif** au type front (`vatSettlement?: … | null`) bien que toujours servi :
  un serveur antérieur ne le porte pas, et les fixtures des tests existants restent inchangées. Le serveur le sert
  toujours (test Rust : la clé présente à `null`). La conversion d'une ligne `vat_returns` en `ReferenceDeDecompte`
  est **extraite** de `vat_concordance.rs` (`ReferenceDeDecompteBrute`, `COLONNES_DE_LA_REFERENCE`) et partagée avec
  `vat_returns::find_settlement_ref_of_entry` (DRY, T2) : un seul type, une seule conversion.

*Choix pris à la revue de code P1 (2026-12-13) :*

- **C-6-24** — *(M1 ; remplace la limite écrite de C-6-22, qui reste telle quelle ci-dessus)* La paire d'une
  comptabilisation annulée se nomme sur le détail par un second champ additif, `vatSettlementCancelledOf: { vatReturnId,
  role: "cancelled" | "reversal" } | null`, lu dans la transaction de lecture du détail par
  `vat_returns::find_cancelled_settlement_pair_of_entry` — **seule** requête de cette lecture, que la garde des
  attributs (rang 5 bis de `line_attributes.rs`) emploie désormais aussi (DRY). `isVatSettlementEntry` le lit : la
  paire n'offre plus *Modifier les attributs*. Alternative : étendre `vatSettlement` à la paire (faux ami : la fiche
  la montrerait comme écriture de décompte en vigueur, contre AC-8). Réversible : un champ additif.
- **C-6-25** — *(M2)* Sur l'écriture de décompte et sur sa paire (`isVatSettlementEntry`), la phrase du remède du gel
  de TVA (84-4b) n'est pas montrée ; le lien vers le décompte déposé reste. Le motif dit le seul remède (annuler la
  comptabilisation).
- **C-6-26** — *(Q-0-5, décision du mainteneur)* Un décompte déposé non comptabilisé reste proposé, sans refus ; la
  candidate porte `vatLiability.vatReturn.settled` (champ additif, `PayableFacts::Return.settled` lu de
  `settlement_entry_id`), et l'écran avertit — sur la ligne (lien *Comptabiliser le décompte* vers le décompte) et sur
  le panneau *Paiement* du décompte (lien *Comptabiliser* vers le panneau de l'écriture de décompte, au-dessus) —
  seulement quand le champ vaut `false` (un serveur antérieur n'avertit pas) et, au panneau, quand le montant
  confirmé est non nul et le paiement non rapproché. Alternative : un `notice` de proposition (réservé aux propositions
  sans candidate, C-4-20). Réversible.
- **C-6-27** — *(M3)* Au montant seul, deux phrases : référence confirmée non retrouvée (la phrase d'origine) ; aucune
  référence confirmée (`rfReference: null`, toujours le cas d'un remboursement) — « Proposé d'après le montant :
  aucune référence RF n'a été confirmée. », neutre (aucun « décompte »).
- **C-6-28** — *(revue de code P2, M1 ; décision de l'orchestrateur ; amende C-6-26)* L'avertissement de Q-0-5 ne
  paraît que si *Comptabiliser* est ouvert à **cette version** : un seul champ servi par le serveur,
  `settlementPending` (`VatReturnRecord::settlement_pending` : statut `filed`, méthode effective, `settlement_entry_id`
  nul — les conditions de `controler_l_etat`, sans ses refus), sur la candidate (`vatLiability.vatReturn`, il
  **remplace** `settled`, servi depuis la P1 seulement, jamais publié) et sur le détail du décompte (`GET
  /vat-returns/{id}`) ; les deux écrans le lisent (`=== true`). Une version rouverte, remplacée ou de méthode non servie
  reste proposée, sans avertissement (Q-0-5 tenu : jamais un refus). Le lien du panneau n'est montré qu'à un rôle qui
  écrit (L1, NA4) ; la ligne prend le ton d'attention du panneau (L2, CO2). Alternative : relire statut et méthode à
  l'écran (deux règles à tenir égales). Réversible : champ additif.

## Notes de version

- **Réconciliation** : le paiement (ou le remboursement) d'un décompte de TVA déposé est **proposé** par sa référence
  RF et son montant confirmés (ou, à défaut de référence retrouvée ou confirmée, par le montant seul, ce que la ligne
  dit) ; un décompte déposé pas encore comptabilisé est proposé aussi, avec un avertissement et un lien vers
  *Comptabiliser* (de même sur le panneau de paiement du décompte) quand la comptabilisation lui est ouverte (ni
  rouvert, ni remplacé, méthode effective) ; un écart de montant est signalé dans son sens ;
  l'acceptation et l'annulation passent par les gestes habituels.
- **Fiche d'écriture** : l'écriture de décompte se reconnaît (« Écriture de décompte de la TVA — période »), mène
  au décompte, dit pourquoi elle ne se modifie pas (sans conseiller d'écriture correctrice), et montre le PDF du
  portail et les autres pièces du dépôt comme justificatifs (*Voir les justificatifs*) ; l'écriture d'une
  comptabilisation annulée et sa contre-passation n'offrent plus *Modifier les attributs*.
- **Décompte TVA, concordance** : une écriture de décompte d'une autre période est listée comme écart, avec un lien
  vers son décompte ; les écritures de décompte écartées de la comparaison sont nommées sous la liste.
- **Postes ouverts** : une ligne du compte de décompte renvoie à son décompte.
- **API** : champs additifs `vatSettlement` et `vatSettlementCancelledOf` sur `GET /journal-entries/{id}`, et
  `settlementPending` sur `GET /vat-returns/{id}` et sur `vatLiability.vatReturn` des propositions de
  rapprochement ; aucun changement d'un comportement
  existant.

## Dev Agent Record

### Agent Model Used

Agent de développement (skill `bmad-dev-story`, mode non interactif), 2026-12-13.

### Debug Log References

Journaux sous `kesh-gate-logs/epic-tva/epic-84b/e84b6/` : `rouge-6a.log`, `rouge-6b.log` (phase rouge),
`vert-6a.log`, `vert-cible.log`, `vert-cible2.log`, `badge.log` (Vitest ciblés), `check.log`, `clippy.log`,
`final.log` (nextest complète), `final/` et `final2/` (gate frontend), `e2e-final/`, `e2e-final2/` (E2E partiel).
Captures : `kesh-gate-logs/epic-tva/epic-84b/tva4b-6/captures/` (le dossier reçoit aussi celles des autres specs
du run partiel ; celles de la story : `01-ligne-proposee`, `02-ligne-ecart`, `03-ligne-montant-seul`,
`04-ligne-remboursement`, `05-bilan`, `06-dialogue-annulation`, `07-fiche-ecriture-de-decompte`,
`08-justificatifs`, `09-concordance-ecart-autre-periode`, `10-concordance-ecritures-ecartees`,
`11-poste-ouvert-decompte`).

### Completion Notes List

**Étape 0 (T0) — lignes lues au code livré, et ce qui en suit.**
- tva4b-4 (`a1e1f54a8`) : `reconciliation_vat.rs:56-67` (`VatLiabilityKindInput`, seul `vat_return`),
  `:117-143` (`CandidateVatReturn` avec `periodicity`, C-4-18 ; `vatReturn` **non nul** au serveur — le type front le
  déclare nullable pour l'Epic 87), `:218-237` (`VatReturnRef`, `VatLiabilityView`, `direction` au sens de la
  transaction, C-4-21), `:286-292` (`AcceptedVatLiability`), `:354-371` (codes et `details` : `{ vatReturnId }`,
  `VAT_RETURN_PAID` + `paymentEntryId`, `VAT_RETURN_NOT_FOUND` sans `details`), `:484-491`
  (`VAT_LIABILITY_NO_LONGER_MATCHES` + `{ target, rfReference, amountDue }`), `:505` (`VAT_SETTLEMENT_ACCOUNT_MISSING`,
  `details: None`) ; `reconciliation.rs:269`, `:648` (champs additifs, omis hors genre). Aucun code neuf de
  l'annulation (`reconciliation_cancel.rs`). Relevé des codes : `grep -ohE '"[A-Z][A-Z_]{4,}"' reconciliation_vat.rs`
  → douze littéraux, sept neufs ; `reconciliation.rs` 40 littéraux `error_code:`, inchangé par tva4b-4 → 76 codes.
  `vat_liabilities.rs:289-290` : un décompte est proposé déposé, montant confirmé non nul, non payé — la
  comptabilisation n'est **pas** exigée (le manuel le dit).
- tva4b-2 : `kesh-report/src/documents.rs:67-139` (`vatReturnDocument`, `vatReturnId`, `documentKind`) ;
  `kesh-core/.../vat_concordance.rs:221` (`SETTLEMENT_ENTRY_OF_OTHER_PERIOD`), `:304-316` (`ReferenceDeDecompte`),
  `:331-339` (`EcritureDeDecompteExclue`), `:440-442`, `:468` ; clé du genre d'écart et `CONCORDANCE_KIND_LABELS`
  posés (reprise croisée « readerOf / ConcordanceKind » : faite).
- tva4b-1 : `kesh-api/src/errors.rs:3562-3565` (clé et texte de `OWNED_BY_VAT_RETURN`, recopiés en repli) ;
  `kesh-db/src/repositories/journal_entries.rs:3581` (`vatReturn` des postes ouverts) ;
  `line_attributes.rs:35-43`, `:600-618` (attribut de TVA refusé en 5 bis → C-6-22).
- tva4b-5 : `vat-returns-labels.ts:250` (`unsignedAmountString`), `:295` (`formatRfReference`), réemployées ;
  `vat-form-fixtures.ts:86` (`settleVatReturnViaApi`), réemployée ; `rapports-comptables.tex:775` disait « sera
  proposé » sans renvoi → « est proposé (\S\ref{sec:matching-tva}) ».
- 84-6b : `downloadVatReturnDocument` déclenche le téléchargement → lecteur `fetchVatReturnDocument(returnId, docId)`
  écrit (D-6b), l'URL partagée ; `vat-return-documents.ts:29` (`VAT_RETURN_DOCUMENT_KIND_LABELS`) lu par
  `vatReturnDocumentKindLabel`.
- Charte d'interface (`main`, PR #2081) lue : P1/CO1/CO2 → badge par `StatusBadge` neutre (C-6-17, écart à C-6-8).
  **Écarts laissés** (écrans touchés, non mis en entier sur la charte) : `/reconciliation` (NA4, CO1/CO3, BO5, TA4 —
  lignes `/reconciliation` du fichier des écarts), fiche d'écriture (TE3, EP1 : en-tête de fiche à créer), section
  *Concordance* (TA1, tableau fait main comme la liste existante), postes ouverts (CO1, TA1). Les éléments neufs
  emploient les composants existants (`StatusBadge`, `Button`, `EntryLink`, `LINK_CLASS`) ; le tableau neuf de la
  concordance porte `scope="col"` (TA3).
- Registre : C-0-16, C-0-17, C-0-18 respectés.

**Implémenté.** Les AC-1 à AC-21. Serveur : `vat_returns::find_settlement_ref_of_entry` (conversion partagée avec la
concordance, C-6-23), `DetailEcriture::decompte_tva`, `vatSettlement` du détail, MCP inchangé. Écran : module
`vat-liability-label.ts` (un `switch` par cible, variante neutre), ligne, corps, bilan, refus, annulation, genre de
candidate inconnu non acceptable ; fiche (bandeau, lien, *Justificatifs*, motif, *Modifier les attributs* jamais
offert — C-6-22) ; justificatifs (lecteur par le justificatif, PDF du portail d'office) ; concordance (lien, bloc) ;
postes ouverts. i18n : 51 clés neuves × 4 locales ; `sitesTotal` 5315 → **5374**, `CANDIDATES_ATTENDUES`
245 → **249** (`conforme` 222), `CLES_RELEVEES` 533 → **534**, relevés par les gardes. Manuel FR (trois `.tex`, aucun
PDF), `docs/api-external.md`.

**Gates réellement exécutés** (dernier commit de code `a0173be7f` ; le Rust n'a plus changé après `9123f689d`).
- Phase rouge : `rouge-6a.log` — 27 rouges sur 395 tests (6 fichiers ; `vat-liability-label.test.ts` sans module) ;
  `rouge-6b.log` — 17 rouges sur 283 (13 fichiers). ⚠️ `vat-returns-labels.ts` (T3) écrit avant son test : ses tests
  sont passés verts d'emblée.
- `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert (`clippy.log`).
- nextest complète (place 2, `final.log`) : **9015 passés, 29 ignorés**, 0 échec (dont
  `detail_porte_le_decompte_de_l_ecriture_de_decompte`, `get_journal_entry_reads_in_one_transaction`).
- Gate frontend `front.sh 6 final2` : `check` 0 erreur (31 avertissements préexistants), `lint-i18n-ownership` vert,
  `test:unit` **514 fichiers, 9114 tests verts**, `build` vert. (Premier passage `final/` : 1 rouge,
  `pastilles-inventory.test.ts` — badge fait main ; corrigé par `58f909a1e`.)
- E2E partiel (place 2, port 3876) : `e2e-final`, 12 specs (réconciliation, annulation, fournisseur, comptabilisation
  et pièces du décompte, concordance, écritures, gels, attributs, postes ouverts, justificatifs) : **62 passés,
  1 échec, 6 ignorés** — l'échec, le second test de la spec neuve (réglages TVA reposés → `409`), corrigé par
  `a0173be7f` ; `e2e-final2` : `reconciliation-vat-liability` **2 passés**.

**Mutations.** Aucune mutation isolée n'a été jouée après le vert. La phase rouge, sur le code sans les branches
neuves, vaut pour les mutations « branche absente » de la fiche (corps `vat_liability`, genre inconnu non compté,
motif `OWNED_BY_VAT_RETURN`, lecteur sans `vatReturnId`, `noCheckboxLabel`, bloc, phrases neutres) : chacun de ces
tests était rouge. Non jouées : filtre `company_id` retiré (couvert par l'assertion `b_id` du test Rust), lecture
hors transaction (garde lexicale verte), signe et `null`/`"0.00"` de l'écart (cas (c), non mutés).

**Écart de méthode.** Les tests neufs de `vat-returns-labels.test.ts`, `CancelReconciliationDialog.test.ts` et
`reconciliation-cancel.test.ts` ont été ajoutés en fin de fichier par la ligne de commande, non par l'outil
d'édition : contenu relu et vert, signalé.

**Mutations jouées à la revue de code P1** (2026-12-13, sur `db772517c`, une à la fois, dans un worktree détaché
jetable `e84b-6-mut`, retiré ensuite ; chacune « test de mutation : modifie temporairement X pour vérifier que le test
Y rougit, puis restaure par git checkout », commandes exactes et sorties dans
`kesh-gate-logs/epic-tva/epic-84b/e84b6/mut/` — `run-front.py`, `front-mutations.log`, `run-rust.sh`,
`rust-mutations.log`). Vitest ciblé (un fichier) sous `mem-guard` ; Rust : nextest ciblée sous `place.sh 2`, clé `6`,
cible cargo partagée de l'epic, base remise à zéro avant chaque run. **31 jouées (26 Vitest, 5 Rust), 31 tuées, aucune refusée** ; témoin
Rust sans mutation : 3/3 verts.

| Mutation | Test qui rougit |
|---|---|
| P1-M1 : `isVatSettlementEntry` sans `vatSettlementCancelledOf` | `line-attributes-offer.test.ts` (paire) |
| P1-L4a : côté `reversalBlockedBy` retiré ; côté `modificationBlockedBy` retiré (deux mutations) | `line-attributes-offer.test.ts` (un seul motif) |
| P1-M2 : phrase du remède toujours montrée | `journal-entry-page.test.ts` (2 tests) |
| P1-L4d : clic *Voir les justificatifs* sans `openFor` | `journal-entry-page.test.ts` |
| P1-M3 : phrase « aucune référence confirmée » jamais choisie | `ReconciliationProposals.test.ts` (c bis) |
| P1-Q05 : avertissement de la ligne pour `settled` absent ; avertissement retiré (deux mutations) | `ReconciliationProposals.test.ts` (c ter) |
| P1-Q05 : panneau sans la condition `settlementEntryId === null` | `VatReturnPaymentPanel.test.ts` |
| P1-L3 : `acceptableCandidate` accepte `vat_liability` sans objet ; branche « incomplète » retirée (deux) | `ReconciliationProposals.test.ts` (h bis) |
| P1-L4b : `detailTarget` sans contrôle de l'entier | `failed-proposal-label.test.ts` |
| P1-L4c : `readerOf` sans contrôle de `vatReturnId` | `entry-documents.test.ts` |
| P1-L7 : texte fr de `VAT_PAYMENT_NOT_CONFIRMED` rendu à « référence RF et montant » | `failed-proposal-label.test.ts` |
| Story : branche `vat_liability` d'`onAccept` retirée ; cible reconstruite au lieu de recopiée | `ReconciliationProposals.test.ts` (6 tests ; (d)) |
| Story : candidate non relevée avant la relecture (bilan) | `ReconciliationProposals.test.ts` (f) |
| Story : écart `"0.00"` affiché | `ReconciliationProposals.test.ts` (c) |
| Story : `KNOWN_CANDIDATE_TYPES` sans `vat_liability` | `ReconciliationProposals.test.ts` (6 tests) |
| Story : `selectionHasUnmatched` sur « aucune candidate » seulement | `ReconciliationProposals.test.ts` (h) |
| Story : `vatText` montré pour `vat_liability` | `CancelReconciliationDialog.test.ts` (3 tests) |
| Story : toast d'annulation sans `direction` | `reconciliation-cancel.test.ts` |
| Story : `preferredDocument` → premier document | `entry-documents.test.ts` |
| Story : écritures écartées comptées au pied de la concordance | `VatConcordanceSection.test.ts` |
| Story : `noCheckboxLabel` sans l'exception `vatReturn` | `OpenItemsTable.test.ts` |
| Story : libellé d'une cible inconnue → « décompte » | `vat-liability-label.test.ts` |
| Rust R1 : `find_settlement_ref_of_entry` sans filtre `company_id` | `detail_porte_le_decompte_de_l_ecriture_de_decompte` |
| Rust R2 : `find_cancelled_settlement_pair_of_entry` sans filtre `company_id` (branche `reversal_entry_id`) | idem |
| Rust R3 : la paire lue sur le pool, hors de la transaction du détail | `get_journal_entry_reads_in_one_transaction` |
| Rust R4 : `settled` toujours vrai | `q05_un_decompte_non_comptabilise_reste_propose_et_le_dit` |
| Rust R5 : rôles de la paire inversés | `detail_porte_le_decompte_de_l_ecriture_de_decompte` |

### File List

- `crates/kesh-db/src/repositories/vat_concordance.rs`, `crates/kesh-db/src/repositories/vat_returns.rs`
- `crates/kesh-api/src/services/ecritures.rs`, `crates/kesh-api/src/routes/journal_entries.rs`,
  `crates/kesh-api/src/mcp/outils/ecritures.rs`, `crates/kesh-api/tests/vat_return_settlement_e2e.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/src/lib/features/reconciliation/` : `vat-liability-label.ts` et `.test.ts` (neufs),
  `ReconciliationProposals.svelte`, `CancelReconciliationDialog.svelte`, `failed-proposal-label.ts`,
  `reconciliation-cancel.ts`, `reconciliation.types.ts` et leurs tests
- `frontend/src/lib/features/journal-entries/` : `journal-entries.types.ts`, `blocker-messages.ts`,
  `line-attributes-offer.ts`, `form-helpers.ts` et leurs tests (`blocker-messages-keys.test.ts` compris)
- `frontend/src/lib/features/reports/` : `reports.types.ts`, `entry-documents.ts`, `EntryDocumentsViewer.svelte` et
  leurs tests
- `frontend/src/lib/features/vat-form/` : `vat-concordance.types.ts`, `VatConcordanceSection.svelte` et son test
- `frontend/src/lib/features/vat-returns/` : `vat-returns-labels.ts` et son test, `vat-return-documents.api.ts`
- `frontend/src/lib/features/open-items/` : `open-items.types.ts`, `open-items.ts`, `open-items-labels.ts` et leurs
  tests
- `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`, `journal-entry-page.test.ts`
- `frontend/src/lib/shared/` : `i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts`, `i18n-un-repli-par-cle.test.ts`
- `frontend/tests/e2e/reconciliation-vat-liability.spec.ts` (neuf)
- `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/{reconciliation-bancaire,rapports-comptables,ecritures-comptables}.tex`
- revues de code P1 et P2 (Q-0-5, `settlementPending`) : `crates/kesh-db/src/entities/vat_return.rs`,
  `crates/kesh-db/src/repositories/vat_liabilities.rs`, `crates/kesh-reconciliation/src/vat_liability.rs`,
  `crates/kesh-api/src/routes/reconciliation_vat.rs`, `crates/kesh-api/src/services/depots_tva.rs`,
  `crates/kesh-api/tests/reconciliation_vat_liability_e2e.rs`, `frontend/src/lib/features/vat-returns/`
  (`VatReturnPaymentPanel.svelte` et son test, `vat-returns.types.ts`)
- cette fiche

## Change Log

- 2026-12-10 — Fiche créée (mode non interactif), statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B), contre la conception, le fichier d'epic, le registre, le
  code du worktree et les fiches sœurs tva4b-1 à tva4b-5, tva4b-7, 84-6a, 84-6b, 83-3a, 88-2 et l'Epic 87 (87-5b).
  **Décompte avant remédiation : 0 CRITICAL, 1 HIGH, 9 MEDIUM, 3 LOW**, tous remédiés dans cette entrée ; tous viennent
  de la fiche d'origine (première passe, aucun recyclage). Statut **laissé à `drafted`** (un HIGH et neuf MEDIUM : une
  passe P2 est due).
  - **HIGH** — la forme attendue de tva4b-4 (D-4) était une hypothèse que sa fiche validée contredit : corps d'acceptation
    `{ vatReturnId, version… }` → `{ type, bankTransactionId, target: { kind, id } }` ; champs à plat (`vatReturnId`,
    `amountDue`, `gap`) → objet `vatLiability { target, direction, rfReference, amountDue, amountGap, referenceMatched,
    vatReturn }` ; `accepted[].vatReturnId` inexistant → `accepted[].vatLiability` ; sept codes de `failed[]` à nommer.
    Récrits : AC-1 à AC-6, tests, mutations, D-4.
  - **MEDIUM** — (M1) `VatReturnRef` donnait `version` pour la `revision` du serveur (tva4b-2 C-2-13) et exigeait une
    `periodicity` que `vatLiability.vatReturn` ne porte pas → AC-14 : champs facultatifs, repli « année / n », reprise
    demandée à tva4b-4 ; (M2) la clé `journal-entries-reverse-blocked-vat-return` était écrite ici **et** par tva4b-1,
    avec deux textes → ici, lue et non écrite (AC-10, AC-15) ; (M3) les `settlementEntries` exclus de la concordance
    n'étaient montrés nulle part (signalé par tva4b-2) → AC-20 ; (M4) `DocumentType 'vatReturn'` des postes ouverts, demandé
    par tva4b-1, oublié, et la phrase « son lettrage suit sa pièce » fausse pour lui → AC-21 ; (M5) justificatifs :
    `entryDocumentLoader(kind, id)` ne peut porter `vatReturnId`, six sites et non quatre (`entryDocumentItemLabel`,
    `entryDocumentErrorMessage`, la visionneuse), libellés des genres de pièce et texte du `410` recopiés de 84-6b et
    84-6a (DRY), « PDF en tête » opposé à l'ordre du serveur → AC-11, C-6-9 ; (M6) le bilan nommait une période que
    `accepted[]` ne porte pas, et `clearBatchReport` l'oubliait → AC-4, C-6-10 ; (M7) l'écart signé dans une phrase,
    sentinelle `"0.00"` alors que le serveur rend `null`, montant « valeur absolue » sans aide, proposition au montant seul
    non dite → AC-2, AC-1 ; (M8) `vatSettlement` redéfinissait la référence de décompte (avec `version` et `status`) au
    lieu de réemployer `ReferenceDeDecompte` de tva4b-2 → AC-8, T2, C-6-1 ; (M9) une cible de `kind` inconnu aurait été
    libellée comme un décompte, et la branche finale `{:else}` du rendu (`:931`) rend toute valeur inconnue comme une
    facture « #null » ; `vatLiabilityTargetLabel` (nom attendu par 87-5b) → AC-1, AC-7, C-6-12.
  - **LOW** — « trois badges existants » (il y en a deux) ; « 67 codes » (69 à la Story 84-2) ; dérogation de splitting :
    **jugée**, gardée, avec ordre 6a/6b des tâches et recommandation de découpage (signal déclaré, non appliqué).
  - Grep des valeurs : `vatReturnId` (corps, accepted), `\bgap\b`, `version`, `67`, « trois badges », `AC-1[4-9]` (renvois
    internes renumérotés : AC-14 à AC-19 inchangés, AC-20 et AC-21 ajoutés en fin ; aucun renvoi des fiches sœurs à un
    numéro de cette fiche ne bouge : tva4b-5 cite l'AC-16, tva4b-2 l'AC-13).
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle A), braquée sur la remédiation de la P1 (`03a92aa39`),
  contre le code du worktree, tva4b-1, tva4b-2, tva4b-4, tva4b-5, 87-5b, le registre (C-0-16 à C-0-18) et les reprises
  croisées. **Décompte avant remédiation : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 9 LOW**, tous remédiés dans cette entrée. Les
  deux MEDIUM viennent de la remédiation de la P1 (recyclage). Statut **laissé à `drafted`** (deux MEDIUM : une passe
  de plus est due).
  - **MEDIUM** — (M1) la fermeture du genre de cible inconnu (M9 de la P1) ne valait qu'à la ligne (AC-1) et à la
    confirmation d'annulation (AC-6) : la phrase d'écart (AC-2, « du décompte »), le bilan (AC-4, « Décompte TVA … », et
    son repli « Décompte TVA n° id »), les refus communs (AC-5) et le toast nommaient un décompte pour toute cible, et
    `vatReturn` était typé non nul alors qu'il vaut `null` pour une autre cible (87-5a) ; reprise de 87-5b (gabarit des
    phrases) non appliquée → AC-1 (module `reconciliation/vat-liability-label.ts`, C-0-16, type structurel minimal,
    phrases choisies par le même `switch`), AC-2, AC-4, AC-5, AC-6, tests (i), mutations, C-6-14 ; (M2) le toast
    d'annulation ajouté par la P1 disait « de nouveau à payer » quel que soit le sens, faux pour un remboursement
    (`direction` ignorée, alors que la confirmation la lit) → AC-6, test, mutation.
  - **LOW** — `vatReturnHref` écrivait l'adresse en littéral à côté de `buildVatFormSearch` (`vat-form-url.ts`, déjà
    employé par `vat-returns-labels.ts:176`), et « une seule écriture … qui ne se récrit pas » laissait le littéral
    de 84-4b (`+page.svelte:767`) → AC-14, T3, T5 ; `unsignedAmountString` rangée dans un « module de formatage des
    montants de la réconciliation » qui n'existe pas (`formatAmountString` est dans `open-items-labels.ts:96`), et
    tva4b-5 AC-11 retire le même signe → `vat-returns-labels.ts`, C-6-16 ; préfixes i18n manquants (refus, toast à
    variantes, libellé d'élément) et textes serveur réemployables (`error-vat-return-not-filed`,
    `error-vat-settlement-account-missing`) → AC-5, AC-15 ; aide E2E `settleVatReturnViaApi` de tva4b-5 non réemployée →
    E2E, D-5 ; lien d'écriture du bloc d'AC-20 par `EntryLink` (`VatConcordanceSection.svelte:20`) ; règle d'interface
    (C-0-18) non déclarée → Garde-fous (aucun formulaire, dialogues de confirmation ou visionneuse) ; une candidate
    d'un genre inconnu cochée faisait échouer tout le lot par le `throw` d'`onAccept` → AC-7, `selectionHasUnmatched`
    (`:617-619`), C-6-15 ; libellé d'élément d'une pièce de décompte : `number` nul aurait donné « #id » → AC-11 (e) ;
    l'entrée P1 ci-dessus cite la branche finale du rendu à `:931`, le code et l'AC-7 la placent à `:938`
    (`ReconciliationProposals.svelte`, relu ce jour ; annotation, l'entrée P1 n'est pas récrite).
  - **Reprises croisées** : forme de tva4b-4 et noms de tva4b-2 (entrée « tva4b-6 : forme de tva4b-4 ») vérifiés
    appliqués ; « AC-16 cite sec:decompte-tva-concordance, le label existant est sec:concordance-tva » **vérifiée et non
    appliquée** : les deux labels existent (`rapports-comptables.tex:559` « Concordance » d'une période, où vivent les
    genres d'écart ; `:679` « La concordance annuelle ») et l'écart de cette story est de la concordance d'une période —
    `sec:decompte-tva-concordance` est juste ; renvoi `sec:decompte-tva-payer` présent ; `400 VALIDATION_ERROR` des
    routes `…/settlement` : sans effet à l'écran, écrit en D-1 ; gabarit à référence de 87-5b : C-6-14 (une phrase par
    cible, choisie par le `switch`) ; décisions du mainteneur du 2026-12-10 : aucun taux affiché, aucun formulaire.
  - **Splitting** : la sévérité baisse (1 HIGH et 9 MEDIUM → 2 MEDIUM), mais les deux MEDIUM sont du recyclage (nés de
    la remédiation P1, même famille que M9) : signal déclaré à l'orchestrateur, non appliqué (C-0-10, C-0-15) ; la
    recommandation de découpage 6a/6b reste écrite.
  - Grep des valeurs : « décompte » dans les phrases de cible (AC-1, AC-2, AC-4, AC-5, AC-6), `Décompte TVA n°`,
    `de nouveau à payer`, `fonction unique de`, `module de formatage`, `/journal-entries/{entryId}`,
    `reconciliation-cancel-done-vat-liability`, `/vat?returnId=`, `vatReturn:` (nullabilité) ; restes légitimes : les
    variantes « décompte » du cas `vat_return`, l'adresse citée comme valeur de `vatReturnHref`.
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C), braquée sur la remédiation de la P2 (`8f6059841`) :
  rendus de `ReconciliationProposals.svelte` relus (badges `:879` bleu, `:921` ambre ; `selectionHasUnmatched`
  `:617-619` ; chaîne d'`onAccept` `:628-672` ; `{:else}` `:938`), `CancelReconciliationDialog.svelte:261` (`vatText`),
  `reconciliation-cancel.ts:124` et `:148`, `journal-entries/[id]/+page.svelte:767`, `vat-form/vat-form-url.ts:62`
  (`buildVatFormSearch`), `vat-returns-labels.ts:176`, `vat-annual.ts:59`, `open-items-labels.ts:96`,
  `VatConcordanceSection.svelte:20` et `:219` (`EntryLink`) ; tva4b-4 (C-4-18, codes et `details` lignes 238-248,
  `amount_gap` ligne 165) ; tva4b-2 (`settledVatReturn`) ; tva4b-5 (`formatRfReference`, `settleVatReturnViaApi`) ;
  ligne tva4b-6 du fichier d'epic ; registre C-0-16 à C-0-18 ; reprises croisées. Les remédiations de la P2 sont
  justes au code (sites et lignes cités vérifiés) ; **aucune n'a introduit de défaut**.
  **Décompte avant remédiation : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW**, tous remédiés dans cette entrée. Le MEDIUM
  vient de la remédiation de la P1 (repli « année / n » né de M1 de la P1), non de la P2 ; le LOW L2 vient de la P2 (recyclage mineur). Statut **laissé à `drafted`** (un MEDIUM : une passe P4 est due).
  - **MEDIUM** — (M1) la `periodicity` de `vatLiability.vatReturn` était traitée comme absente : intro de la section A
    (« tant qu'elle manque, le libellé de période se replie »), AC-14 (repli « année / n » et type `periodicity?`),
    D-4 (« à faire reprendre par tva4b-4 »), test `vat-returns-labels.test.ts` (« périodicité absente »). tva4b-4 l'a
    livrée (C-4-18, « reprise de tva4b-6 », aux trois objets) : la reprise était acquise, la fiche ne le disait pas.
    → intro, candidate et réponse d'annulation (`periodicity` ajoutée), AC-14 (`periodicity: string`, repli retiré
    pour l'absence ; le repli du helper pour une valeur inconnue reste le sien), D-4 (reprise faite), tests.
  - **LOW** — (L1) AC-5 : « + les neufs de cette story » contredisait « sept codes neufs » (AC-5, D-4, tests) → « les
    sept ». (L2) `vatLiabilityTargetLabel` d'un `kind` inconnu : le test (`vat-liability-label.test.ts`) disait « brut »,
    C-6-14 et AC-5 disent « la dette de TVA » ; c'était le `switch` de la P2 (M1) sans son `else` — recyclage mineur →
    AC-1 (libellé neutre écrit) et test corrigé ; la ligne d'un `kind` inconnu (AC-1) ne l'appelle pas et reste à
    « cible « { $kind } » n° { $id } ». (L3) reprise de 87-5b P3 (AC-6 : unifier la variable en `{ $cible }`) non
    appliquée : cinq sites `{ $period }` (AC-6, toast d'annulation, C-6-14 déjà neutre) → `{ $cible }`.
  - **Reprises croisées** : vérifiées appliquées — forme de tva4b-4, noms de tva4b-2, `settlementEntries`, `revision`,
    gabarit par cible (C-6-14), toast selon `direction`, `vatReturn` nullable, ligne tva4b-6 du fichier d'epic
    (postes ouverts et `settlementEntries`), `sec:decompte-tva-concordance`, `EntryLink`. Appliquées par cette
    passe : `periodicity` (tva4b-4 C-4-18), `{ $cible }` (87-5b P3). Restent hors de cette fiche (§ *À reprendre
    ailleurs* du rapport).
  - **Splitting** : pas de signal (sévérité 2 MEDIUM → 1 MEDIUM, aucun MEDIUM ne naît de la P2 ; la recommandation
    6a/6b reste écrite).
  - **Grep des valeurs** : `\$period`, `neufs`, `périodicité absente`, `année / n`, `à faire reprendre`, `kind` inconnu
    « brut », `periodicity?`, `vatReturn: { year, period` (tous les sites) ; restes légitimes : « année / n » dans
    Change Log des passes passées (inchangé), `vatAnnualPeriodLabel` (repli du helper, `vat-annual.ts:59`).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B), braquée sur la remédiation de la P3 (`fb93d5cc8`) :
  `periodicity` (tva4b-4 C-4-18, AC-5 et AC-15 de sa fiche, valeurs `monthly`/`quarterly`/`half_yearly`/`yearly` égales
  aux clés de `VAT_FORM_PERIOD_LABELS`, `vat-form-labels.ts:78-82`, et signature de `vatAnnualPeriodLabel`,
  `vat-annual.ts:59`), les sept codes (absents de `failed-proposal-label.ts` : neufs pour la table), le libellé d'un
  `kind` inconnu (AC-1, test), `{ $cible }` (AC-6, toast), `{:else}` `ReconciliationProposals.svelte:938` ; reprises
  croisées de la fiche relues une à une. Les remédiations de la P3 sont justes au code et cohérentes avec tva4b-4 ;
  **aucune n'a introduit de MEDIUM**. **Décompte avant remédiation : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**, tous
  remédiés dans cette entrée (LOW de rédaction, hors recyclage grave : L1 prolonge la remédiation L3 de la P3).
  - **LOW** — (L1) `{cible}` (AC-1, AC-4) et `{ $cible }` (AC-6) : deux graphies de la même variable, la P3 n'ayant
    unifié qu'AC-6 → `{ $cible }` partout. (L2) refus communs (AC-5) : pour `details.target.kind = vat_return` la
    phrase n'était pas écrite (la cible seule rendait « n° { $id } », sans nom) → variante « du décompte TVA
    { $cible } » choisie par le même `switch` (C-6-14), neutre sinon ; test ajouté. (L3) reprise croisée « 8,1 % et
    règle d'interface dans les textes de manuel » non appliquée à AC-16 → phrase ajoutée.
  - **Reprises croisées** : toutes vérifiées appliquées ou appliquées ici (voir L3) ; restent hors de la fiche celles du
    rapport (§ *À reprendre ailleurs*).
  - **Splitting** : pas de signal (0 MEDIUM) ; la recommandation 6a/6b reste écrite.
  - **Grep des valeurs** : `{cible}`, `\$period`, `periodicity`, `n° { $id }`, `8,1`, `la dette de TVA` ; restes
    légitimes : « année / n » aux Change Log des passes passées.
- 2026-12-13 — **Développement** (statut `review`). Étape 0 au code livré de tva4b-1, 2, 4, 5 et 84-6b (lignes citées
  au Dev Agent Record) ; écarts à la fiche, suivant le code ou la charte : badge « TVA » par `StatusBadge` neutre et non
  violet (C-6-17, charte CO1 et inventaire clos des pastilles) ; `VAT_RETURN_NOT_FILED` sans réemploi de
  `error-vat-return-not-filed` (texte faux au rapprochement, C-6-18) ; écart du bilan en seconde phrase (C-6-19) ;
  confirmation « passée dans « … » » comme les autres genres (C-6-20) ; libellé précisé d'une pièce (C-6-21) ;
  *Modifier les attributs* jamais offert sur l'écriture de décompte (C-6-22, site non prévu par la fiche) ;
  conversion de la référence de décompte extraite et partagée, `vatSettlement` facultatif au type front (C-6-23) ;
  phrases neutres de l'écart et du bilan : « compte de la dette de TVA » (la phrase de la fiche nommait le « compte
  de décompte », qui contient « décompte » et rougissait le test (i)) ; un décompte est proposé sans être comptabilisé
  (`vat_liabilities.rs:289-290`), le manuel le dit. Commits `702f838f5`, `9123f689d`, `dfa45a1ee`, `58f909a1e`,
  `a0173be7f`.
- 2026-12-13 — **Revue de code P1** (passe complète, modèle A), sur `5b6c3ba14`. **Décompte : 0 CRITICAL, 0 HIGH,
  3 MEDIUM, 8 LOW**, tous du périmètre ; plus la décision du mainteneur Q-0-5, mise en œuvre dans ce lot. Prémisse de
  chaque finding relue au code avant correctif (lignes citées ci-dessous). Commit de code `db772517c`. Statut laissé
  à `review` (trois MEDIUM : une passe de plus est due).
  - **M1** (corrigé) — prémisse lue : `line-attributes-offer.ts`, `isVatSettlementEntry` ne lisait que
    `OWNED_BY_VAT_RETURN` ; `line_attributes.rs:604-608` (rang 5 bis) refuse la paire par
    `decompte_d_une_paire_annulee`. Remède (C-6-24) : `vat_returns::find_cancelled_settlement_pair_of_entry`, requête
    unique partagée avec le rang 5 bis ; `vatSettlementCancelledOf` sur le détail (route, service, MCP inchangé) ;
    garde `get_journal_entry_reads_in_one_transaction` étendue ; `isVatSettlementEntry` le lit. Tests :
    `detail_porte_le_decompte_de_l_ecriture_de_decompte` étendu (champ présent à `null`, rôles `cancelled` et
    `reversal` après `DELETE …/settlement`, lecture filtrée par société, `404` d'une autre société sur l'inverse),
    `line-attributes-offer.test.ts` (paire : jamais de bouton ; témoin hors décompte), page. `docs/api-external.md`,
    manuel (`ecritures-comptables.tex`).
  - **M2** (corrigé) — prémisse lue : `+page.svelte:770-775`, `vatReturnFreezeRemedy()` sans condition. Remède
    (C-6-25) : `vatFreezeRemedyShown` (= `!isVatSettlementEntry`) ; le lien reste. Tests de page (écriture de décompte
    et paire sous `VAT_PERIOD_FILED` : phrase absente, lien présent ; écriture ordinaire : phrase présente) ; E2E
    (fiche : phrase absente) ; manuel ; capture 07 refaite.
  - **M3** (corrigé) — prémisse lue : `vat_liabilities.rs` `eligibilite` ne refuse que l'absence de montant ;
    `vat_liability.rs:16-22` (référence vide → note 0). Remède (C-6-27) : clé `…-amount-only-no-reference` (quatre
    locales) ; manuel `reconciliation-bancaire.tex` (« quand son montant a été confirmé », référence facultative, les
    deux phrases) ; test (c bis) ; capture 04 refaite sur un état du serveur (crédit, sans référence, 40 %).
  - **Q-0-5** (mis en œuvre, C-6-26) — `PayableFacts::Return.settled`, `vatLiability.vatReturn.settled` ;
    avertissement et lien sur la ligne et sur le panneau *Paiement* ; quatre clés × quatre locales ; manuel
    (`reconciliation-bancaire.tex`, `rapports-comptables.tex`), `docs/api-external.md` ; test serveur
    `q05_un_decompte_non_comptabilise_reste_propose_et_le_dit` (faux, vrai après comptabilisation, faux après son
    annulation, acceptation sans refus) ; tests d'écran (c ter) et `VatReturnPaymentPanel.test.ts` ; E2E (captures 12
    et 13, contraste par axe).
  - **LOW, en un lot** — L1 : variantes de l'E2E rendues possibles (score de la note, écart cohérent avec le montant
    confirmé, remboursement sur un crédit sans référence) ; L2 : XML envoyé joint dans l'E2E, liste de deux pièces, PDF
    `aria-current`, limite du rendu PDF écrite dans la spec ; L3 : « Proposition incomplète » (clé neuve), test (h bis) ;
    L4 : quatre cas Vitest (un seul motif, cible mal formée, pièce sans `vatReturnId`, clic *Voir les justificatifs*) ;
    L5 : la phrase des critères ouverte par « Une facture candidate … (le paiement d'un décompte de TVA se note sur les
    deux du paragraphe précédent) » ; L6 : bouton « Voir les justificatifs » (quatre locales, manuel), P1/EP5 (bandeau
    fait main, avertissement du panneau) et P3 portés au fichier d'epic, § *Reprises pour l'epic d'écran* ; L7 :
    `VAT_PAYMENT_NOT_CONFIRMED` parle du montant seul (quatre locales), test ; L8 : gates rejoués à la tête, ci-dessous.
  - **Rejeté** : aucun. **Renvoyé en issue** : aucun (le reste de L6 — badge et bandeaux faits main — va à l'epic
    d'écran par le fichier d'epic, déjà au fichier des écarts de la charte).
  - **i18n** : six clés neuves × quatre locales, quatre textes changés ; `sitesTotal` 5374 → **5380**, relevé par la
    garde. Grep des valeurs : « Justificatifs » (libellé de bouton), « référence RF et (le|son) montant … confirm »,
    « ne sont pas confirmés », `isVatSettlementEntry`, « garde le bouton », « écriture correctrice » ; restes légitimes :
    le titre de paragraphe du manuel « La référence RF et le montant » (panneau de saisie) et la phrase générale du gel
    (`rapports-comptables.tex:627`).
  - **Gates réellement exécutés** (code à `db772517c`) : `cargo fmt --all -- --check` vert ; clippy
    `--workspace --all-targets -D warnings` vert (`e84b6/clippy-p1.log`) ; nextest **complète** (place 2,
    `e84b6/review-p1.log`) : **9016 passés, 29 ignorés**, 0 échec ; `front.sh 6 review-p1` : `check` 0 erreur
    (31 avertissements préexistants), `lint-i18n-ownership` vert, `test:unit` **514 fichiers, 9130 tests verts**,
    `build` vert ; E2E partiel (place 2, port 3876, `e2e-p1`) : `reconciliation-vat-liability`, `vat-return-correction`,
    `vat-return-settlement` — **4 passés**, 0 échec. Captures : `kesh-gate-logs/epic-tva/epic-84b/tva4b-6/captures-p1/`
    (01 à 13 de la story ; 12 et 13 neuves). Mutations : 31 jouées, 31 tuées (table au Dev Agent Record).
  - **Écarts de méthode, déclarés** : deux blocs de test ont été écrits hors de l'outil d'édition — l'extension de
    `detail_porte_le_decompte_de_l_ecriture_de_decompte` (`vat_return_settlement_e2e.rs`, remplacement par un script
    Python) et le bloc Q-0-5 de `VatReturnPaymentPanel.test.ts` (ajout en fin de fichier par la ligne de commande) ;
    contenus relus, `cargo fmt` et Vitest verts. Un fichier de différence temporaire a été écrit sous `/tmp` pour monter
    un premier worktree de mutation, puis supprimé avec ce worktree (sans effet ; les mutations ont été jouées sur le
    commit).
- **Revue de code P2** (passe complète bornée au diff de la remédiation P1, modèle A) : **0 CRITICAL, 0 HIGH,
  1 MEDIUM, 5 LOW**, tous du périmètre. Remédiation au commit `0fc2f79db`.
  - **M1** (corrigé, C-6-28, décision de l'orchestrateur) — prémisse lue : `vat_liabilities.rs` `settled:
    v.settlement_entry_id.is_some()` ; `find_payable` admet `status <> draft` ; `decompte_ecriture.rs`
    `controler_l_etat` refuse `status != Filed` puis `controler_methode` `NetTaxRate | FlatRate` ; l'écran lisait
    `settled === false` (ligne) et `settlementEntryId === null` (panneau). Remède : un seul champ servi par le serveur,
    `settlementPending` (`VatReturnRecord::settlement_pending` : `filed`, méthode effective, `settlement_entry_id` nul),
    sur la candidate (il **remplace** `vatReturn.settled`, jamais publié) et sur `GET /vat-returns/{id}` ; les deux
    écrans le lisent (`=== true`). Tests : `kesh-db` `settlement_pending_seulement_quand_le_geste_est_ouvert` (brouillon,
    rouvert, remplacé, TDFN, forfait, comptabilisé, statut inconnu) ; HTTP `q05_…` récrit (candidate et détail :
    vrai, faux après comptabilisation, vrai après son annulation) et `m1_en_attente_seulement_si_le_geste_est_ouvert`
    (méthodes non servies, rouvert, remplacé : faux sur la candidate et le détail, toujours proposé et accepté ;
    rectificatif déposé : vrai) ; Vitest (c ter) (vrai, faux, absent, rouvert, remplacé) et panneau (rouvert, remplacé,
    TDFN, forfait, comptabilisé, absent). `docs/api-external.md` (« cette version », les deux sites) ; manuel
    (`reconciliation-bancaire.tex`, `rapports-comptables.tex` : « déposé », ni rouvert ni remplacé, méthode effective).
    Q-0-5 tenu : aucun refus.
  - **LOW, en un lot** — L1 : lien *Comptabiliser* du panneau sous `writable` (Consultation et lecture seule : phrase
    sans lien), test ; L2 : la ligne prend le ton d'attention du panneau (`border-warning bg-warning-soft`), test ;
    L3 : `\emph{Comptabiliser le décompte}~;` ; L4 : « ne porte aucun des deux champs. Champs additifs » ; L5 : positive
    de `find_cancelled_settlement_pair_of_entry` pour la société A (les deux rôles) dans
    `detail_porte_le_decompte_de_l_ecriture_de_decompte`.
  - **Rejeté** : aucun. **Renvoyé en issue** : aucun.
  - **Grep des valeurs** : `vatReturn.settled`, `vatReturn?.settled`, `["settled"]` de la candidate, `settled?:
    boolean`, `settled: bool` (`PayableFacts`, `CandidateVatReturn`) — plus aucun site hors des entrées passées de ce
    Change Log ; `settled` restant légitime : l'état de `GET …/settlement` (`state`, `settled: { entry, … }`). Aucune
    clé i18n changée (`sitesTotal` inchangé, 5380) ; manuels DE/IT/EN sans ce paragraphe.
  - **Mutations** (worktree détaché jetable `e84b-6-mut` sur `0fc2f79db`, créé puis retiré ; une à la fois, restaurée
    par `git checkout`, journaux `e84b6/mut/front-mutations-p2.log`, `rust-mutations-p2.log`) : témoins `P2-base`
    verts (front 144/144, Rust 4/4) ; Vitest — ligne : champ absent pris pour vrai, relecture du statut, condition
    retirée, ton gris ; panneau : ancienne règle (`settlementEntryId === null`), champ absent pris pour vrai, condition
    retirée, lien sans `writable` — **8/8 tuées** ; Rust — `settlement_pending` sans le statut, sans la méthode, sans
    l'écriture ; candidate et détail sur l'ancienne règle ; paire de la société A rendue vide — **6/6 tuées**.
  - **Gates réellement exécutés** (code à `0fc2f79db`) : `cargo fmt --all` ; clippy `--workspace --all-targets -D
    warnings` vert (`e84b6/clippy-p2.log`) ; nextest **complète** (place 2, `e84b6/review-p2.log`) : **9018 passés,
    29 ignorés**, 0 échec ; `front.sh 6 review-p2` : `check` 0 erreur (31 avertissements préexistants),
    `lint-i18n-ownership` vert, `test:unit` **514 fichiers, 9131 tests verts**, `build` vert ; E2E partiel (place 2,
    port 3876) : `reconciliation-vat-liability` et `vat-return-settlement` (`e2e-p2`, **3 passés**) puis
    `vat-return-correction` (`e2e-p2-correction`, **1 passé**), 0 échec. Captures refaites sous
    `kesh-gate-logs/epic-tva/epic-84b/tva4b-6/captures-p2/` (12 : la ligne au ton d'attention ; 13 : le panneau),
    relues.
  - **Écart de méthode, déclaré** : une première rédaction de `docs/api-external.md` a été faite par un script de
    remplacement, aussitôt annulée (`git checkout` du fichier) et refaite par l'outil d'édition ; le commit de la
    remédiation (`0fc2f79db`) a été suivi d'un commit de fiche (`b4339bb6e`) parti sans cette entrée, ajoutée par le
    commit suivant.
- 2026-12-13 — **Revue de code P3** (passe ciblée sur `0e22f3422..d88b39011`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 2 LOW —
  **boucle close**. L-P3-1 (`settlementPending` vrai pour un delta nul, que la comptabilisation refuse) et L-P3-2 (lien de
  la ligne de rapprochement hors de `writable`, sans effet établi) : texte d'issue prêt, non ouvert (registre de
  l'orchestrateur, entrée 19). Tendance de la revue : P1 complète (modèle A) 0/0/3/8 → P2 complète (modèle A, bornée au
  diff) 0/0/1/5 → P3 ciblée 0/0/0/2. Statut `done`.
