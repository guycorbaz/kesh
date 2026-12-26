# Story 87-6c : L'avertissement du différé remis, au dé-rapprochement et à l'annulation d'un paiement fournisseur

Status: done

*Epic 87 « Contre-prestations reçues, périodes et acomptes ». Fiche courte ajoutée le 2026-12-25 (fichier d'epic, ligne
87-6c ; décision de l'orchestrateur : un manque de notre propre fonction, corrigé dans l'epic et non ouvert en issue).
Angle mort d'origine : table « laissé ouvert » de `87-6a1-solde-serveur.md` (ligne « M-3 (revue P1), les autres chemins
qui remettent de la TVA au différé après la transition »), qui proposait une issue P2 ; cette fiche la remplace.
**Simplifiée après la validation P3** (décision du coordinateur du 2026-12-25) : la story garde l'avertissement au
dé-rapprochement, l'avertissement à l'annulation d'un paiement fournisseur et le côté de l'avertissement ; les deux
avertissements valent, comme pour l'annulation client, quand une **transition écrite est active**. Aucune migration,
aucune route neuve ; **deux ajouts additifs au contrat** (`warnings` dans deux réponses, `details.side`). Choix sous
« Choix » (C-6c-k).*

## Story

En tant que **comptable d'une société qui passe des contre-prestations reçues aux convenues**,
je veux **être averti, quand je dé-rapproche un règlement ou que j'annule le paiement d'une facture fournisseur, que ce geste
remet au compte différé une TVA que le décompte de l'année au convenu ne compte plus**,
afin de **ne pas déposer un décompte faux sans le savoir, comme l'annulation d'un règlement client me le dit déjà**.

## Contexte (lu au code, `790251f46` de 87-6a1 et `619ebb965` de 87-6a2 ; l'étape 0 relit tout au code fusionné)

- L'annulation d'un règlement client rend `warnings[]` avec `VAT_DEFERRED_RESTORED_AFTER_TRANSITION`, `details { tax, year,
  period }` (`routes/invoices.rs:1976-1991`, `:2033-2043`). Le calcul est
  `vat_mode_transitions::differe_remis_apres_transition_in(conn, company_id, cote, reversal_entry_id, settled_on)`
  (`kesh-db/src/repositories/vat_mode_transitions.rs:1646` ; `:1642` en `619ebb965`) : `tax` = les lignes `tax_deferred`
  de **cette** contre-passation, du côté `cote` ; `year` = la **première** transition reçu → convenu **active** d'une année
  postérieure au règlement ; `period` = 1. Il est appelé par l'enveloppe `invoice_settlements_write::cancel_settlement`
  (`:2059`), **non** par `cancel_settlement_in_tx` (`:1796`).
- **Dé-rapprochement** : `POST /api/v1/reconciliation/transactions/{id}/cancel` (`routes/reconciliation.rs:7152`), réponse
  `CancelReconciliationResponse` (`:7083`) **sans `warnings`**. `reconciliation_cancel::cancel_in_tx` (`:1009`) appelle, à
  son étape (6), `invoice_settlements_write::cancel_settlement_in_tx` (`:1244`) ou `supplier_invoices::cancel_settlement_in_tx`
  (`:1262`) ; un groupe part plus tôt vers `grouped_settlements::cancel_in_tx` (`:1035` ; client `:2176`, fournisseur
  `supplier_cancel_in_tx` `:2378`), **une** contre-passation pour tout le groupe (`GroupedCancellation`, `:2141`). Un
  retrait seul (`unlink_only`) ne contre-passe rien.
- **Annulation d'un paiement fournisseur** : `POST /api/v1/supplier-invoices/{id}/settlement/cancel`
  (`routes/supplier_invoices.rs:1310`), réponse `CancelSupplierSettlementResponse` (`:1296`) **sans `warnings`** ; enveloppe
  `supplier_invoices::cancel_settlement` (`:4381`) sur `cancel_settlement_in_tx` (`:4186`).
- Écran : la fiche de la facture client retient l'avertissement (`invoices/[id]/+page.svelte:510`, `retenir`/`prendre`,
  table `invoice-warnings.ts:83`) ; la fiche fournisseur a un bandeau d'avertissements (`supplier-invoices/[id]/+page.svelte:333`,
  `:999`) que l'annulation du paiement (`doCancelSettlement`, `:449`) n'alimente pas ; le dialogue du dé-rapprochement
  (`CancelReconciliationDialog.svelte`, qui remet déjà toute la réponse par `onSuccess(result)`, `:290`) est monté par
  `bank-import/[id]/+page.svelte:218` et par `invoices/[id]/+page.svelte` (~`:2040`, rappel `afterReconciliationCancelled`
  `:473`, qui n'en lit rien) ; `InvoiceWarnings` itère déjà par indice (`InvoiceWarnings.svelte:36`).
- **La transition passée vide** (validations P1 à P3) : une confirmation vide n'écrit rien (`routes/vat_mode_transitions.rs:163-166`),
  `transition_active_in` (`:403`) rend `None`, et l'avertissement se tait (`annees.is_empty()`, `:1662`). Après une
  annulation (court-circuit `annees.is_empty()` : `:1662` ; `:1657` en `619ebb965`), la transition redevient `proposed`
  avec la pièce (`transition_tva.rs:138`, `:141`) et le signal « transition
  non passée » de 87-3b AC-10 l'annonce sur la concordance ; une période du 1.1 déposée bloque la transition
  (`period_filed`, `transition_tva.rs:158`, texte « rouvrez-la d'abord », fr-CH:7132), un décompte déposé se rouvre
  (`POST /vat-returns/{id}/reopen`, `depots_tva.rs:1634`). **Ce cas reste aux signaux existants** (AC-0) ; l'avertissement
  n'est pas étendu.
- **Borne de dépôt** : une contre-passation `OriginDate` dans une période déposée est refusée `VAT_PERIOD_FILED`
  (`journal_entries.rs:871-874`).

## Modules (six : dérogation de coût, C-6c-7, acceptée par l'orchestrateur le 2026-12-25)

`kesh-db` (AC-1, AC-2), `kesh-api` (AC-3), `frontend/src/lib/features/reconciliation` (AC-4 ; écran
`routes/(app)/bank-import/[id]` compris), `frontend/src/lib/features/supplier-invoices` (AC-5 ; écran
`routes/(app)/supplier-invoices/[id]` compris), `frontend/src/lib/features/invoices` (AC-4, AC-11 : fiche client
`invoices/[id]`, nom du côté dans `invoice-warnings.ts`), **`kesh-i18n`** (AC-11 : deux clés neuves, quatre locales).
`kesh-core` et la concordance (`differe_sans_objet_in`) ne sont pas touchés. `docs/api-external.md` et le manuel sont
écrits par 87-6b.

## Acceptance Criteria

0. **La transition passée vide reste aux signaux existants** (décision du coordinateur après la validation P3 : aucune
   extension du code). Trois tests, (1) à (3), joués à l'étape 0 sur le code fusionné, **verts sur le code existant** ;
   **si l'un rougit, l'agent de développement s'arrête et prévient le coordinateur — on n'étend pas le code** (C-6c-5).
   (1) **Rust** (`vat_mode_transitions_e2e.rs`, horloge réglable), client **et** fournisseur : 2027 en reçu, 2028 au
   convenu, 2027/2 non déposée ; encaissement (paiement) de 1081 le 10.4.2027, aucune autre pièce ; transition 2028
   confirmée vide (200, rien d'écrit) ; annulation en 2028, contre-passée au 10.4.2027. Attendu :

   | moment | 2027/2 | différé au 31.12.2027 | 2028/1 | transition 2028 |
   |---|---|---|---|---|
   | règlement du 10.4.2027 | 81 | 0 | 0 | vide, confirmée, rien d'écrit |
   | annulation en 2028 | 0 | 81 | 0 | `proposed`, la pièce, 81 ; signal « non passée » (87-3b AC-10) |
   | reconfirmation | 0 | 81 transitionnés au 1.1.2028 | **81** | `posted` |

   (TVA due côté client, impôt préalable côté fournisseur.) `warnings` de l'annulation : **vide** côté client ; côté
   fournisseur, **absent** à l'étape 0 (la réponse n'a pas encore le champ), tableau vide après l'AC-3 ; concordance 2028/1
   `balanced`, sans `remaining_after_transition`.
   (2) **E2E Playwright** (horloge réelle, années relatives ; `annee` = l'année du jour à Zurich) : **période de la
   transition déjà déposée** — `annee − 2` en reçu, `annee − 1` au convenu (période `annee − 1`/1 toujours finie, exercices
   du seed) ; encaissement de 1081 en `annee − 2`, transition `annee − 1` confirmée vide, dépôt de `annee − 1`/1, puis
   annulation (contre-passation en `annee − 2`, non déposée) → le signal « non passée » ; le panneau dit « rouvrez-la
   d'abord » ; **réouverture** du décompte `annee − 1`/1 par l'**Administrateur** (`POST /api/v1/vat-returns/{id}/reopen`,
   `vat_returns.rs:884`), **reconfirmation**, puis 81 en `annee − 1`/1 lus sur le **calcul vivant** de la période
   (formulaire et totaux de la période, non la version rouverte, qui garde ses chiffres déposés). Les refus de la
   réouverture (`raison_de_non_reouverture`, `depots_tva.rs`) sont relus à l'étape 0 ; le montage dépose une version
   `filed`, qui se rouvre.
   (3) Borne : **2027/2 déposée** → l'annulation (les trois gestes) est refusée `VAT_PERIOD_FILED`, rien n'est écrit (Rust).
1. **Un seul calcul, dans les formes `_in_tx`** (DRY, C-6c-1). Étape 0 : relire les sites du Contexte, ligne lue au Change
   Log. L'appel descend de l'enveloppe `cancel_settlement` dans `invoice_settlements_write::cancel_settlement_in_tx`, après
   la contre-passation, dans la même transaction ; `SettlementCancellation` porte le résultat.
   `supplier_invoices::cancel_settlement_in_tx` fait de même (`SupplierSettlementCancellation`, date = celle du paiement,
   lue au code) ; `grouped_settlements::cancel_in_tx` et `supplier_cancel_in_tx` l'appellent une fois sur la
   contre-passation du groupe, à la **date de l'écriture du groupe, lue en base** (`journal_entries.entry_date`), et
   `GroupedCancellation` porte le résultat ; `ReconciliationCancellation` (`reconciliation_cancel.rs:848`) le reçoit de
   chaque bras (rien pour un retrait seul, une écriture propre ou un paiement de TVA). L'enveloppe client lit le champ au
   lieu de rappeler la fonction ; les deux tests au JSON exact de l'annulation client
   (`encaissement_annule_apres_la_transition`, `deux_encaissements_annules_apres_la_transition`, `:2744`, `:2821`) ne
   reçoivent que `side`. La condition (transition **active**, première année qui qualifie) ne change pas.
2. **Les deux côtés d'une facture fournisseur** (C-6c-2). Côté fournisseur, le calcul se fait pour l'achat
   (`VatRecoverableDeferred`) **et** pour la vente (`VatPayableDeferred` : l'impôt sur les acquisitions,
   `vat_transfert::cote_de_la_ligne`, `vat_transfert.rs:394`), **en un seul appel** qui lit une fois les transitions et les
   réglages (signature à deux côtés, seul changement admis à la fonction) ; un côté sans TVA remise ne rend rien.
   `DiffereRemis` (`:1628`) reçoit le côté ; le résultat devient une liste (au plus deux). Côté client, la vente seule.
3. **Les réponses** (ajout additif, `warnings` toujours présent, tableau vide si rien, comme 87-6a1) :
   `CancelReconciliationResponse.warnings` et `CancelSupplierSettlementResponse.warnings`, une entrée par côté,
   `{ code: "VAT_DEFERRED_RESTORED_AFTER_TRANSITION", details: { tax, year, period, side } }`, `side` = `sale` | `purchase`
   (ajouté aussi à l'annulation client, additif). La construction de l'entrée vit **une fois**, à côté de
   `WARNING_DEFERRED_RESTORED_AFTER_TRANSITION` (`routes/invoices.rs:1990`), et sert les trois routes. Aucune annulation
   n'est jamais refusée pour lui ; ni audit ni RBAC ne changent (routes existantes, Comptable+).
4. **Écran du dé-rapprochement — une seule règle aux deux écrans** (C-6c-6) : l'écran de la réconciliation
   (`bank-import/[id]`) et la fiche de la facture client (`invoices/[id]`, `afterReconciliationCancelled` qui lit désormais
   le résultat) montrent les avertissements par `InvoiceWarnings` (DRY), persistants jusqu'au geste suivant (non un toast)
   — notice de la page à la réconciliation, bandeau de la fiche client. **Unitaire** : retenus aussi sous `clePiece` de
   la pièce (`retenir` puis `warnings = prendre(…)`, patron `invoices/[id]:511-512`), que sa fiche lit à l'ouverture
   (`supplier-invoices/[id]:333`). **Groupe** : un total par côté pour l'écriture du groupe, **sans répartition par pièce**
   (un prorata serait deviné) ; l'appelant rend, **sous** `InvoiceWarnings`, la liste des pièces du groupe
   (`cancelledInvoices`, réponse `kind = grouped_settlement` : numéro, lien), au même endroit des deux écrans, et pose
   `warnings` directement, **sans `retenir`** : aucune fiche ne le retient. Type : `CancelReconciliationResponse`
   (`reconciliation.types.ts`) reçoit `warnings?: DocumentWarning[]`.
5. **Fiche de la facture fournisseur** : `doCancelSettlement` (`supplier-invoices/[id]/+page.svelte:449`) retient
   `res.warnings` et alimente le bandeau existant (`:999`) ; le type de la réponse (`supplier-invoices.api.ts:122` et ses
   types) reçoit `warnings`. Le bandeau n'est effacé qu'au geste suivant, comme sur la fiche client.
6. **Tests serveur** (`vat_mode_transitions_e2e.rs`, horloge réglable, figures **en dur**, chiffrées à la main au Change
   Log avant d'écrire le test) — facture client 1081 (1000 + 81 à 8,1 %) ; **2027/2 non déposée** ; **une pièce ouverte
   témoin** (facture client T de 1081, non réglée en 2027) rend la transition 2028 non vide (+81 de TVA due en 2028/1 pour T) :
   (a) **dé-rapprochement unitaire** : encaissement de 540,50 du 10.4.2027 né d'un rapprochement, transition 2028,
   dé-rapprochement en 2028 → un avertissement `tax = "40.50"`, `year = 2028`, `period = 1`, `side = "sale"` ; TVA due
   2027/2 +40,50 puis 0, 2028/1 +40,50 (pièce) +81 (T) ; (b) **groupe client** : factures de 1081 et de 540,50 soldées
   entières par **un** règlement groupé le 10.4.2027 (aucune transitionnée), dé-rapprochement en 2028 → un avertissement
   `tax = "121.50"`, `side = "sale"` ; TVA due 2027/2 : 121,50 puis 0 ; (b bis) **groupe fournisseur**
   (`supplier_cancel_in_tx`) : achats de 1081 et de 540,50 payés groupés le 10.4.2027 → `tax = "121.50"`,
   `side = "purchase"` ; impôt préalable 2027/2 : 121,50 puis 0 ; (c) **paiement fournisseur annulé** : achat 1081 payé le
   10.4.2027 (impôt préalable 81 en 2027/2), annulé en 2028 → `tax = "81.00"`, `side = "purchase"` ; 2027/2 : 81 puis 0 ;
   (d) **le même par dé-rapprochement unitaire** ; (e) **acquisition** : prestation de 1000 à 8,1 %, entièrement
   déductible, payée le 10.4.2027 → deux entrées, `81.00` `side = "sale"` (impôt sur les acquisitions) et `81.00`
   `side = "purchase"` (impôt préalable) ; (f) **retrait seul**, et une **annulation sans changement de mode** (2027 et
   2028 en reçu) → `warnings` vide. Mutations, chacune rouge puis rétablie : appel retiré au chemin du dé-rapprochement
   unitaire client ((a)) et fournisseur ((d)), au bras groupé client ((b)) et fournisseur ((b bis)) ; côté vente omis
   côté fournisseur ((e)) ; date du groupe remplacée par le jour ((b)).
7. **Les témoins durables couvrent ces gestes** (vérification, non correction) : pour (a) à (e), la concordance de 2028/1
   (`GET /api/v1/vat-periods/2028/1/concordance`, bloc des différés) rend l'écart `remaining_after_transition`, la pièce
   nommée, avec ses montants (pour (e), les deux côtés). **Angle mort, écrit pour 87-7** : l'écart s'efface dès qu'un
   nouveau règlement fait repasser la TVA dans **sa** période ; rien ne dit alors que 2028/1, peut-être déjà déposée, la
   manquait — témoin suffisant tant que la pièce reste ouverte. Le signalement `redeferral_required` (87-6a1 AC-10) :
   **pour (a)** (pièce transitionnée au reste d'alors), il est **attendu** à une transition convenu → reçu suivante (comme
   l'affirme `encaissement_annule_apres_la_transition` : 40,50 / 500, non `already_deferred`) ; **pour (c)** (pièce sans
   part transitionnée), il ne la vise pas (`already_deferred` ; sa TVA repasse au règlement). Constatés par un test d'une
   transition 2029 convenu → reçu. Un écart s'arrête et se signale au coordinateur (C-6c-4).
8. **Tests d'écran** (Vitest) : dialogue (avertissement remis à l'appelant ; aucun si `warnings` vide ou absent) ; notice
   de la réconciliation (unitaire ; groupe avec la liste des pièces) ; bandeau de la fiche client après un dé-rapprochement
   fait depuis elle ; bandeau de la fiche fournisseur après l'annulation du paiement (un côté, deux côtés). Mutations :
   `warnings` non retenus à la fiche fournisseur ; `afterReconciliationCancelled` qui ignore le résultat ; groupe retenu
   sur une fiche.
9. **E2E de bout en bout** (Playwright, serveur réel à l'horloge réelle, `fr_CH`), dans `vat-mode-transition.spec.ts` (à
   côté de l'E2E de 87-6a2, `:404`) ; années relatives, transition en **`annee − 1`** (`annee − 2` en reçu), pour ne pas
   dépendre d'une année en cours non finie : (i) dé-rapprochement d'un encaissement client depuis l'écran de
   réconciliation (transition non vide par une pièce témoin) : la notice dit le montant de TVA, `annee − 1`, période 1,
   puis la concordance de `annee − 1`/1 montre l'écart ; (ii) annulation du paiement d'une facture fournisseur depuis sa
   fiche : le bandeau dit 81, puis la concordance ; (iii) dé-rapprochement depuis la **fiche client** : le bandeau ;
   (iv) le chemin de l'AC-0 (2). Montants et totaux par période vérifiés par l'API dans le même test.
10. **Gates** (consigne du 20.12) : `cargo fmt --check`, `clippy -D warnings` ; **nextest complète** (dépôts `kesh-db`
    touchés) par `nextest.sh` ; `front.sh` complet ; `textes_coherents` et gardes i18n (`sitesTotal` relevé par la garde) ;
    E2E partiel par `e2e.sh` (specs `vat-mode-transition`, `reconciliation-cancel`, `vat-received-supplier-payment`) sur un
    port libre de l'epic (3866 à 3870) ; contrôles enchaînés en un seul lancement ; captures (thème clair, hors dépôt) de la
    notice et des bandeaux. Une passe ciblée par correctif de production.
11. **Le côté, à l'écran** (décision du coordinateur, validation P2 de 87-6b, M-2 : 87-6c porte le côté, 87-6b le texte
    neutre). **Règle** : le côté se nomme quand l'avertissement concerne une **facture fournisseur** — sur sa fiche
    (`ctx.piece === 'supplier-invoice'`), et à la réconciliation ou sur la fiche client quand la réponse est
    `kind === 'supplier_settlement'`, ou `kind === 'grouped_settlement'` avec `cancelledInvoices[].kind ===
    'supplier_invoice'` (`reconciliation_group.rs:653`) (l'appelant passe alors `piece: 'supplier-invoice'` à
    `InvoiceWarnings`) ; pour une facture client, jamais. **Forme** : `texteDAvertissement` enveloppe le texte de
    l'avertissement (clé existante, texte de 87-6b) dans l'une de **deux clés neuves**, une par côté, chacune à un seul
    site de gabarit (garde de cardinalité i18n), paramètre `{ $texte }` :
    `invoices-warning-deferred-restored-side-purchase` — fr-CH « Impôt préalable — { $texte } », de-CH « Vorsteuer —
    { $texte } », it-CH « Imposta precedente — { $texte } », en-CH « Input tax — { $texte } » ;
    `invoices-warning-deferred-restored-side-sale` — fr-CH « Impôt sur les acquisitions — { $texte } », de-CH
    « Bezugsteuer — { $texte } », it-CH « Imposta sull'acquisto — { $texte } », en-CH « Acquisition tax — { $texte } ».
    Tests Vitest : fournisseur un côté, deux côtés, client sans nom ; mutation : nom posé pour une facture client → rouge.

## Tasks / Subtasks

- [x] **T0 — Étape 0** : branche partie de l'epic après la fusion de 87-6a1 et 87-6a2 ; lignes du Contexte relues, citées
  au Change Log ; charte d'interface lue (`git show origin/main:_bmad-output/planning-artifacts/charte-interface.md` et
  `charte-interface-ecarts.md`) ; **tests de l'AC-0 (1) et (2) joués** : verts, on continue ; rouges, arrêt et coordinateur ;
  figures de l'AC-6 chiffrées à la main.
- [x] **T1 — Tests d'abord** (AC-6 à AC-9, AC-11), vus rouges — hors AC-9 (iv), le chemin de l'AC-0 (2), vert dès
  l'étape 0.
- [x] **T2 — Serveur** (AC-1 à AC-3), puis **écran** (AC-4, AC-5, AC-11).
- [x] **T3 — Mutations** et **gates** (AC-10) au dernier commit de code.

## Dev Notes

- `differe_remis_apres_transition_in` (87-6a1, C-6a1-10) ne change qu'au côté (AC-2) ; sa condition (transition active,
  première année qui qualifie) et sa règle « la TVA que **cette** annulation remet » valent telles quelles.
- **Angle mort assumé, l'autre sens** : convenu → reçu, l'annulation d'un règlement d'une pièce au convenu ne remet rien
  au différé (aucune ligne `tax_deferred`) ; le report de la TVA d'une créance ouverte relève de `redeferral_required` et
  de 87-7.
- **Angle mort assumé, la transition passée vide** : l'avertissement se tait ; le signal de 87-3b AC-10 et le panneau
  de la transition (avec « rouvrez-la d'abord » si la période est déposée) le portent, prouvés par l'AC-0. Nommé au
  manuel par 87-6b.
- **Inventaire des gestes qui remettent un règlement ou un paiement (ensemble clos)**, relevé par `grep` de
  `DELETE FROM invoice_settlements`, `CLEAR_SETTLEMENT_SQL`, `reverse_in_tx`, `reverse_owned_in_tx` : annulation d'un
  règlement ou d'un solde client (87-6a1) ; dé-rapprochement unitaire client et fournisseur, groupé client et fournisseur,
  annulation d'un paiement fournisseur (cette fiche) ; annulation d'une facture fournisseur payée (refusée si l'impôt a été
  transféré, `SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER`, ou si elle est transitionnée) ; avoir et dévalidation (refusés sur
  une pièce réglée) ; écriture propre et paiement de TVA (aucun différé lu) ; règlement détaché et contre-passation
  générique (gelés ou sans lignes différées) ; annulation d'un décompte de TVA et lots de paiement (aucun différé). Aucun
  autre geste ; l'étape 0 recontrôle ce relevé au code fusionné.
- Le pattern batch ne s'applique pas : les deux routes traitent une seule pièce (un groupe est une écriture).
- La lecture se fait **dans** la transaction du geste, après la contre-passation, avant le commit : aucune lecture neuve
  hors transaction, aucun verrou neuf.
- Règle de splitting : six modules, dérogation de coût C-6c-7.

## Dépendances

- **Après la fusion de 87-6a1 puis de 87-6a2 dans `epic/tva-7-recu`** : la fonction, le code d'avertissement, la clé et
  l'affichage de la fiche client en viennent. L'agent de 87-6a1 reste seul auteur de son calcul jusqu'à sa fusion ;
  87-6c change ensuite le seul côté (AC-2), sur le code fusionné, sans rouvrir la revue de 87-6a1.
- **87-6b avance en parallèle** et reprend cette story à sa fin : contrat (`docs/api-external.md:1417`, dont la phrase « Le
  dé-rapprochement … ne porte pas cet avertissement », qui devient fausse ; `side`), manuel, texte neutre de
  l'avertissement, limite de la transition passée vide.
- **Côté et texte** : 87-6c porte le côté (`details.side` et son affichage, AC-11) ; 87-6b porte le texte neutre sur le geste.
- Registre et `sprint-status.yaml` (`backlog` pour une fiche `ready-for-dev`, C-6c-k à reporter) : à l'orchestrateur.
- 87-7 (P1, juste après la release de l'epic) reste seule à corriger la TVA (Kesh signale ici, n'écrit rien).

## Notes de version

Rien d'assemblé ici (87-6b). Ligne visible :
- *Corrigé* : dé-rapprocher un règlement ou annuler le paiement d'une facture fournisseur après le passage aux
  contre-prestations convenues avertit, comme l'annulation d'un règlement client, que la TVA remise au compte différé
  n'est plus comptée dans le décompte de l'année ; pour une facture fournisseur, l'avertissement nomme l'impôt préalable
  ou l'impôt sur les acquisitions.

## Choix

- **C-6c-1** (choix) — Le calcul descend dans les formes `_in_tx` des deux annulations de règlement et du groupe, pour qu'un
  seul appel serve la fiche et le dé-rapprochement (seule la lecture de la facture reste dans l'enveloppe, C-e334-9).
- **C-6c-2** (choix) — Une facture fournisseur à impôt sur les acquisitions remet deux TVA ; une entrée par côté,
  `details.side` additif, plutôt qu'une somme qui ne dirait rien.
- **C-6c-3** (choix, amendé à la validation P3) — Le texte de l'avertissement reste la clé existante (texte neutre écrit
  par 87-6b) ; cette story ne crée que les deux clés du côté (AC-11).
- **C-6c-4** (choix) — L'AC-7 vérifie les témoins, ne les corrige pas : un écart (concordance muette, ou signalement qui
  manquerait) est une TVA déclarée fausse sans signe, P1 : arrêt et signal au coordinateur.
- **C-6c-5** (décision du coordinateur, 2026-12-25, après la validation P3) — Transition passée vide : aucune extension ;
  les signaux existants la couvrent, prouvés par l'AC-0 ; un test rouge arrête la story et prévient le coordinateur.
- **C-6c-6** (choix) — Un groupe ne répartit pas son avertissement par pièce : total par côté, pièces listées sous
  l'avertissement, au même endroit des deux écrans ; aucune fiche ne le retient.
- **C-6c-7** (choix, **accepté par l'orchestrateur le 2026-12-25**) — Six modules (`kesh-i18n` pour les deux clés de
  l'AC-11) : dérogation de coût, bornée à deux clés en quatre locales, sans logique dans le catalogue.

### Questions produit

Aucune.

## Dev Agent Record

### Agent Model Used

Modèle A.

### Debug Log References

Journaux hors dépôt, dossier `e876c/` des gates de l'epic : `etape0-run1.log`, `etape0b.log` et `etape0b-e2e/` (étape 0) ;
`mut-*.log`, `mf1` à `mf5.log` (mutations) ; `final*.log`, `final/`, `e2e-final/` (gates). Captures : `87-6c/captures/`.

### Completion Notes List

- **Étape 0 (AC-0), verte avant tout code de production Rust** : `etape0b.log` (63 tests, 55 passés, 8 rouges) — les trois
  tests de l'AC-0 (1) client, (1) fournisseur et (3) passent ; `etape0b-e2e` — l'E2E de l'AC-0 (2) passe, celui de l'AC-9
  (i à iii) est rouge comme attendu. Aucune extension du code (C-6c-5). Le premier passage (`etape0-run1.log`, 10 rouges)
  portait en plus des erreurs de **montage de mes tests** : facture à plus de trente jours du mouvement, tiers sans nom
  commun pour un rapprochement partiel, attendu de concordance ci-après.
- **Attendu de l'AC-0 (1) client précisé, décision du coordinateur** : après la reconfirmation, le bloc des comptes
  différés est **absent** (non `balanced`) — année au convenu et comptes différés soldés, règle de 87-3a.
- **`warnings` de l'AC-0 (1) fournisseur** : à l'étape 0 la réponse n'a pas le champ, et le test l'attendait absent.
  L'attendu est passé à `[]` après l'AC-3, **avant** le commit : `320911271` porte donc déjà l'attendu final, et le vert de
  `etape0b` vaut pour la version antérieure du test.
- **Rouge constaté avant le code** : `etape0b` pour (b), (b bis), (c), (d), (e) et le retrait seul (champ absent). (a) et
  « sans changement de mode » y étaient rouges par leur montage, corrigé ensuite ; (a) est prouvé par sa mutation. Les
  tests Vitest ont été écrits après l'écran : prouvés par leurs mutations, non par un rouge préalable.
- **Montants chiffrés à la main (AC-6, taux 8,1 %, tous conformes)** :

  | cas | calcul | avertissement | période du règlement 2027/2 |
  |---|---|---|---|
  | (a) client, 540,50 sur 1081 | 540,50 × 8,1 / 108,1 | 40,50 `sale` | due 40,50 puis 0 ; 2028/1 : 40,50 + 81 (T) = 121,50 |
  | (b) groupe client, 1081 + 540,50 | 81 + 40,50 | 121,50 `sale` | due 121,50 puis 0 ; 2028/1 : 81 (T) |
  | (b bis) groupe fournisseur | 81 + 40,50 | 121,50 `purchase` | préalable 121,50 puis 0 |
  | (c) paiement annulé, (d) dé-rapproché | 1000 × 8,1 % | 81 `purchase` | préalable 81 puis 0 |
  | (e) acquisition de 1000 | 1000 × 8,1 %, deux fois | 81 `sale`, 81 `purchase` | due 81 et préalable 81, puis 0 |

  AC-7 : l'écart `remaining_after_transition` nomme la pièce dans les cinq cas ; à la transition 2029, (a) est signalée
  (40,50 sur une base de 500, non `already_deferred`), (c) est `already_deferred`.
- **Mutations**, chacune jouée seule, rouge, puis rétablie :

  | mutation | test rouge (seul, côté Rust) |
  |---|---|
  | résultat omis, dé-rapprochement unitaire client | (a) |
  | résultat omis, dé-rapprochement unitaire fournisseur | (d) |
  | résultat omis, groupe client | (b) |
  | résultat omis, groupe fournisseur | (b bis) |
  | côté vente omis des côtés fournisseur | (e) |
  | date du groupe remplacée par un jour de 2028 | (b) |
  | validation ramenée à `&[Cote::Achat]` (revue P1, M-1) | `acquisition_validee_apres_la_transition` |
  | `warnings` non retenus à la fiche fournisseur | 2 tests Vitest (`mf1.log`) |
  | `afterReconciliationCancelled` ignore le résultat | 2 tests Vitest (`mf2.log`) |
  | groupe retenu sur une fiche | 2 tests Vitest (`mf3.log`) |
  | côté nommé pour une facture client | 2 tests Vitest (`mf4.log`) |
  | `piece` non transmis sur la fiche client (revue P1, L-4) | 1 test Vitest (`mf5.log`) |

  Les journaux Rust sont `mut-a`, `-d`, `-b`, `-bbis`, `-e`, `-date` et `-m1`. Pour cinq d'entre eux (`mut-b`, `-bbis`, `-d`,
  `-date`, `-e`), la sortie `.out` (non le `.log`) porte l'avis « cible reprise d'un autre worktree » de `cible_propre`. Le script a alors nettoyé les
  crates du workspace dans la cible partagée et touché les sources du worktree, d'où une recompilation complète de la
  mutation, sans effet sur le verdict.

- **C-6c-8** (choix de développement, **retenu par le coordinateur** à la revue P1, M-1) — La **validation** d'une facture
  fournisseur après la transition signale aussi les **deux côtés** (`COTES_FOURNISSEUR`) : une acquisition rend `sale` puis
  `purchase`. Motif : pour une acquisition, la dette et la déduction vont ensemble (C-0-22) ; n'en nommer qu'une ne dirait
  que la moitié de la TVA portée au différé. Ajout additif à `POST /supplier-invoices/{id}/validate`, repris au contrat par
  87-6b (T4).
- **C-6c-9** (choix de développement) — `SettlementCancellation.settled_on`, qui ne servait qu'à ce calcul dans
  l'enveloppe, cède la place à `deferred_restored`. L'annulation unitaire client passe la date déjà tenue (revue P1, L-2) ;
  le groupe et le fournisseur lisent la date de l'écriture de règlement en base.
- **Date du règlement illisible (revue P1, L-3)** : `date_du_reglement_illisible_l_annulation_aboutit` appelle la fonction
  dans une transaction (trace, liste vide, transaction validée). Angle mort : l'échec ne se provoque pas par une route, la
  contre-passation lisant la même ligne juste avant.
- **Capture 87-6c-08** (groupe fournisseur, deux côtés) : obtenue sur une réponse **simulée** dans la spec E2E ; les
  montants du serveur pour ces cas sont prouvés par les tests Rust.
- **Gates au dernier commit de code `7d41db3c3`** : `fmt --check` et `clippy -D warnings` verts ; nextest complète **10224
  passés sur 10224**, 41 ignorés ; `front.sh` vert (`check`, `lint-i18n-ownership`, `test:unit` **11255** tests en 629
  fichiers, `build`), `check` à 0 erreur et 32 avertissements, aucun neuf (même nombre et mêmes fichiers que le dernier
  journal de 87-6a2, `e876a2/final4/front-check.log` du 25.12 à 07:41, et que `npm run check` rejoué à `18d789674`) ;
  **E2E partiel : 45 passés, 1 échec**, sur sept specs (`vat-mode-transition`, `reconciliation-cancel`,
  `reconciliation-group`, `invoices-settlement-cancel`, `supplier-invoices`, `vat-received-supplier-payment`,
  `vat-received-settlement`). L'E2E complet n'a pas été joué.
- ⚠️ **L'échec E2E, laissé ouvert et signalé au coordinateur** : `vat-received-settlement.spec.ts:201` (« différé
  incohérent ») attend « ne se solde pas » ; pour un compte sans rôle (`wrong_side`), le message est un autre depuis
  `6afab9112` (87-6a1), et la spec n'a pas suivi. L'attente est donc périmée depuis `6afab9112`, et non touchée ici ; elle
  est corrigée dans l'epic par `3b5e4e4fc` (sur `epic/tva-7-recu`), absent de cette branche, et passera au vert à la
  fusion de 87-6c dans l'epic.
- **Écarts de procédé** : trois tests Vitest préexistants attendaient le texte d'avant `a7272e08e`, réalignés ici puis
  réconciliés à la fusion ; un premier ajout au fichier de tests Rust fait hors de l'outil d'édition a été défait et refait
  avec lui.

### File List

Relevé par `git diff --name-status af1ecaab6 7d41db3c3`.

- `crates/kesh-db/src/repositories/` : `vat_mode_transitions.rs`, `invoice_settlements_write.rs`, `supplier_invoices.rs`,
  `grouped_settlements.rs`, `reconciliation_cancel.rs`, `invoices.rs`
- `crates/kesh-api/src/routes/` : `invoices.rs`, `supplier_invoices.rs`, `reconciliation.rs`
- `crates/kesh-api/tests/vat_mode_transitions_e2e.rs`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `frontend/src/lib/features/invoices/` : `invoice-warnings.ts`, `invoice-warnings.test.ts`
- `frontend/src/lib/features/reconciliation/` : `reconciliation-cancel-warnings.ts` et `.test.ts` (neufs),
  `ReconciliationCancelPieces.svelte` (neuf), `cancel-reconciliation-stub.test-helper.ts` (neuf),
  `CancelReconciliationDialogStub.test.svelte`, `CancelReconciliationDialog.test.ts`, `reconciliation.types.ts`
- `frontend/src/lib/features/supplier-invoices/supplier-invoices.types.ts`
- `frontend/src/lib/features/vat-form/` : `VatDeferredConcordance.svelte`, `VatDeferredConcordance.test.ts` (libellé de
  87-6b, `4ed8f87ef`)
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/src/routes/(app)/bank-import/[id]/` : `+page.svelte`, `bank-import-detail-page.test.ts`
- `frontend/src/routes/(app)/invoices/[id]/` : `+page.svelte`, `invoice-reminder-fees-page.test.ts`
- `frontend/src/routes/(app)/supplier-invoices/[id]/` : `+page.svelte`, `supplier-settlement-page.test.ts`,
  `supplier-invoice-draft-page.test.ts`
- `frontend/tests/e2e/vat-mode-transition.spec.ts`

## Change Log

- 2026-12-25 — Fiche créée (`ready-for-dev`) par l'agent de fiche, sur la décision de l'orchestrateur (fichier d'epic, ligne
  87-6c). Sites lus au code de `790251f46` (87-6a1) et de `619ebb965` (87-6a2) ; relue par son auteur, sans passe de
  validation.
- 2026-12-25 — **Validation P1** (`87-6c-validate-p1.md`) : 0 CRITICAL, 2 HIGH, 5 MEDIUM, 7 LOW, remédiés dans ce lot. H-1
  (transition vide) : AC-0 neuve (C-6c-5) ; verdict provisoire lu au code : déclaration fausse par période, sauf
  reconfirmation ; pièce ouverte témoin ; sites du calcul de 87-6a1. H-2 : (b) réécrit. M-1 : AC-7, `redeferral_required`
  attendu pour (a), non pour (c). M-2 : site du dialogue et test du bandeau client. M-3 : groupe sans répartition (C-6c-6).
  M-4 : E2E en années relatives. M-5 : (b bis) et mutations des quatre bras. LOW : L-1 à L-7. Une passe de plus est due.
- 2026-12-25 — **Validation P2** (`87-6c-validate-p2.md`) : 0 CRITICAL, 1 HIGH, 2 MEDIUM, 7 LOW, remédiés dans ce lot. H-1 :
  verdict de la P1 trop fort (la reconfirmation rend 2028/1 juste) ; AC-0 réécrite (tableau attendu, concordance
  inchangée, avertissement étendu par `details.transition`). M-1 : bornes de dépôt. M-2 : une règle aux deux écrans. Côté
  porté par cette story (AC-11, six modules). LOW : L-1 à L-7. Une passe de plus est due.
- 2026-12-25 — **Validation P3** (`87-6c-validate-p3.md`) : 0 CRITICAL, 1 HIGH, 6 MEDIUM, 7 LOW. **Fiche simplifiée** sur
  décision du coordinateur : l'extension de l'avertissement (variantes `to_confirm` et `period_filed`,
  `details.transition`, levée du court-circuit `annees.is_empty()`, années lues sur les réglages) est **retirée** ; la
  transition passée vide reste aux signaux existants, prouvés par deux tests (AC-0 (1) Rust, client et fournisseur ;
  AC-0 (2) E2E de la période déposée : réouverture, reconfirmation, montants justes) ; un test rouge arrête la story
  (C-6c-5). **Tombent avec l'extension** : H-1 (avertissement avant la date de la transition), M-2 (« à nouveau » et autres
  blocages), M-4 (titre du manuel des variantes), M-5 pour sa part sur les variantes, M-6 (prédicat « la proposition
  contient la pièce ») ; L-1 (`transition` aux tests JSON), L-5 (plusieurs années : la condition reste « la première »),
  L-7 pour sa part sur les variantes. **Remédiés** : M-1 (le second témoin ne dit que ce qu'il dit ; l'E2E suit
  « rouvrez-la d'abord »), M-3 (E2E en `annee − 1`), M-5 pour le côté (règle de décision et forme, deux clés, AC-11), L-2
  (témoins de (b), (b bis), (e)), L-4 (« impôt sur les acquisitions »), L-6 (liste des pièces sous l'avertissement,
  groupe non retenu), L-7 (mutation du nom de côté). L-3 (« avant de déposer » faux si la période est déposée) passe à
  87-6b (son M-1). Une passe de plus est due.
- 2026-12-25 — **Validation P4** (`87-6c-validate-p4.md`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW, corrigés dans la fiche sans
  passe de plus (la boucle se clôt sur une passe sans finding au-dessus de LOW) : L-1 (trois tests, verts à l'étape 0 ;
  T1 hors AC-9 (iv)), L-2 (`warnings` fournisseur absent à l'étape 0, vide après l'AC-3), L-3 (règle du groupe
  fournisseur par `cancelledInvoices[].kind`), L-4 (réouverture par l'Administrateur, lecture vivante de la période),
  L-5 (C-6c-7 acceptée par l'orchestrateur), L-6 (`:1657` en `619ebb965`). **Trend** P1 0/2/5/7, P2 0/1/2/7, P3 0/1/6/7,
  P4 0/0/0/6 (CRITICAL/HIGH/MEDIUM/LOW). Statut `ready-for-dev`.
- 2026-12-25 — **Développement** (modèle A), `320911271` (tests) et `b0ccab008` (code). Étape 0 verte, aucune extension du
  code. Lignes du Contexte relues au code fusionné `253dfebe8` : calcul client dans l'enveloppe
  (`invoice_settlements_write.rs:2059`), `cancel_settlement_in_tx` (`:1796` client, `supplier_invoices.rs:4199`
  fournisseur), groupe (`grouped_settlements.rs:2141`, `:2351`, `:2507`), `ReconciliationCancellation`
  (`reconciliation_cancel.rs:848`), réponses (`routes/reconciliation.rs:7083`, `routes/supplier_invoices.rs:1296`).
  **Écart avec la fiche** : l'entrée d'avertissement se construit dans `vat_mode_transitions.rs` (dépôt), non dans
  `routes/invoices.rs`. L'inventaire des gestes est refait par `grep` : aucun geste de plus. Décision du coordinateur :
  l'attendu « bloc des comptes différés absent » de l'AC-0 (1) client.
- 2026-12-25 — **Revue de code P1** : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW. M-1 : l'avertissement des deux côtés à la
  validation est **gardé** (C-6c-8, Dev Agent Record), testé et muté. L-2 : date connue passée à l'unitaire client
  (C-6c-9). L-3 : date illisible testée. L-4 : `piece` transmis sur la fiche client. L-1 : non fait dans ce lot, repris
  ci-dessous. Remédiation `6256940b1` (libellé de la concordance de 87-6b) et `7d41db3c3`, après la fusion de 87-6a1 et
  87-6a2 finales (`f25111dd7`).
- 2026-12-25 — **Revue de code P2 ciblée** (`b0ccab008..7d41db3c3`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW. M-1
  (documentaire) : fiche non tenue. Remédié ici, sans code : Dev Agent Record, File List, choix C-6c-8 et C-6c-9, statut
  `review`. Reste ouvert : l'échec E2E de `vat-received-settlement.spec.ts:201`, antérieur à cette story.
- 2026-12-25 — **Revue de code P3 ciblée** (fiche à `18d789674`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW, tous documentaires,
  remédiés ici sans code. M-1 : l'attente de `vat-received-settlement.spec.ts:201` est périmée depuis `6afab9112` et
  corrigée dans l'epic par `3b5e4e4fc` (la fiche la disait à tort identique à l'epic). L-1 : avis « cible reprise » de cinq
  journaux de mutation. L-2 : journaux des mutations Vitest nommés. L-3 : 32 avertissements de `check`, aucun neuf.
- 2026-12-25 — **Revue de code P4 ciblée** (fiche à `203be5802`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW. **Boucle close.**
  L-1, documentaire et introduit par le remède du L-1 de la P3 : l'avis « cible reprise » est dans les sorties `.out`
  des cinq mutations, non dans leurs `.log` ; corrigé au Dev Agent Record par le coordinateur, au commit de fusion dans
  l'epic. **Trend** de la revue de code : P1 0/0/1/4, P2 0/0/1/0, P3 0/0/1/3, P4 0/0/0/1 (modèles B, B, C, B). Fusion dans
  `epic/tva-7-recu` ; l'attente E2E de `vat-received-settlement.spec.ts:201` y est déjà corrigée (`3b5e4e4fc`). Statut
  `done` au gate de fin d'epic (gate d'intégration regroupé avec celui de 87-6b, décision du coordinateur).
- 2026-12-25 — **Fin d'epic** (coordinateur) : la story est fusionnée dans l'epic, dont la revue du code d'intégration de 87-6b et 87-6c rend 0/0/0/4. Le gate de fin d'epic est vert au commit `5b6153266` (journaux `e87epic/fin-*`) :
  - nextest : 10224 passés, 41 ignorés ;
  - XSD eCH-0217 : 3/3 ;
  - gate-ci : 10246 passés, 0 échec, 45 ignorés ;
  - front : vert, Vitest 11255 (629 fichiers) ;
  - E2E complet fr_CH : 901 passés, 28 ignorés, 9 échecs. Ce sont les sept de la KF-029 et deux de pollution d'état, `supplier-invoice-vat-codes.spec.ts:323` et `vat-assistant.spec.ts:373`, verts au rejeu isolé (17/17).
  Revue d'intégration : L-1, L-3 et L-4 corrigés au commit de documentation de fin d'epic ; L-2 (test « `sale` seul » d'une acquisition à part déductible nulle) écrit à la jonction 86×87. Statut `done`.
