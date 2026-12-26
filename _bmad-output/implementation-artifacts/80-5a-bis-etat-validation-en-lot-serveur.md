# Story 80-5a-bis : état du mois, validation en lot, QR-facture, serveur

Status: ready-for-dev (validation terminée le 2026-12-26 ; passe 4 ciblée sans finding, boucle héritée de la 80-5a)

*Née le 2026-12-26 de la coupe de la 80-5a, décidée par le Project Lead le même jour. Son contenu a été écrit et relu
dans la 80-5a (passes 1 et 2 de sa validation) ; rien n'y est neuf, sauf ce que son Change Log déclare. Sources : la fiche
80-5a et son état des lieux, le fichier d'epic (§ « La période dans la QR-facture »), le modèle
(`modele-baux-charges.md`, § 5.1, § 5.2, I5). Elle suppose la 80-5a fusionnée.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (versant loyers ; elle reste ouverte
après l'epic). Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.30.0** (numéro provisoire jusqu'au
tag), **la même que la 80-5a, qui ne se publie pas sans elle**. Branche :
`story/80-5a-bis-etat-validation-en-lot-serveur`, partie de `epic/80-baux-loyers` après la 80-5a. **Aucune migration.**
Dépend de : 80-5a. Bloque : 80-5b.

## Ce qui est déjà décidé

- **D1 — La validation en lot** ne prend que des factures nées d'un bail ; l'**état du mois** ne simule rien (décisions
  reprises de la 80-2a, Q6 et Q2).
- **D2 — Compte rendu facture par facture** : `{ accepted, failed }`, statut 200.
- **D3 — Un changement de périodicité ne prend effet qu'à une limite de période** (modèle, I5).
- **D4 — La période figure dans le message de la QR-facture** (fichier d'epic) ; le numéro ne se coupe jamais.

## Story

En tant que bailleur,
je veux voir d'un coup d'œil où en sont les loyers d'un mois et valider en lot les brouillons préparés,
afin de facturer mes loyers en un geste, avec la période sur le paiement de chaque locataire.

## État des lieux

Celui de la 80-5a (relu au code à `9ac3502c0`), dont : `validate_invoice_handler`
(`routes/invoices.rs`) ; `controler_la_capacite_du_pdf`, `qr_message_prefix_for`, `QR_MESSAGE_MAX_CHARS`,
`qr_unstructured_message`, `build_qrbill_inputs` (`routes/invoice_pdf_service.rs`) ; `lease_vat_code_issue` ;
`leases::update`. À relire au T0 sur le code de la 80-5a livrée, en particulier le helper « erreur → (code, détails) »
(80-5a, AC-11), réemployé ici.

## Modules touchés (règle de splitting préventif)

**Trois** : `kesh-db`, `kesh-api`, `kesh-i18n`. Aucune règle neuve dans `kesh-core` : la limite de période (AC-3) compose
`periode_de_la_grille` (80-4b, AC-6).

## Critères d'acceptation

Les noms de codes, de routes et de fonctions sont des propositions ; un nom changé se change partout.

1. **AC-1 — `GET /api/v1/leases/invoices?month=`** (tout rôle, clé de lecture comprise ; mêmes bornes que la
   préparation) :
   `LeaseInvoicesMonth { month, vatYearNotSet, leases: [{ leaseId, unitLabel, buildingName, contact, due, periodStart,
   periodEnd, nextPeriodStart, standingOrder, archived, invoice, vatCodeIssue }] }`. Y figurent
   tout bail **non archivé en vigueur** ce mois-là, et tout bail, **archivé ou non**, dont une facture de loyer **non
   annulée** couvre le mois. Un bail dont l'objet ou l'immeuble est archivé y figure comme les autres. Hors des dates du
   bail, `due` est faux et `periodStart` et `periodEnd` sont nuls. `invoice` est la facture de loyer dont la période
   **couvre** le mois, `{ id, status, invoiceNumber, periodStart, periodEnd }` ou `null` : un trimestre jamais
   facturé se voit donc aussi les deux mois suivants. `vatCodeIssue` : `lease_vat_code_issue` à la date de la période,
   sans règle recopiée, seulement si rien n'est facturé. Pas de simulation : le locataire archivé, un taux manquant,
   l'adresse incomplète et le refus du rang 6 ne se voient qu'au compte rendu.
2. **AC-2 — `POST /api/v1/leases/invoices/validate`**, corps `{ "invoiceIds": [...] }`, 1 à 500, doublons fusionnés,
   sinon `400`. AC-11 de la 80-5a vaut ici : une erreur propre à une facture, interblocage épuisé compris, va
   dans `failed[]` ; seuls les 5xx de l'installation restent globaux ; aucun `unreachable!()`. Comptable et
   Administrateur, clé d'API d'écriture comprise, comme `validate_invoice_handler` ; clé de lecture : `403`. Traitement
   par identifiant croissant, qui est l'ordre des numéros. Réponse `200`
   `{ accepted: [{ invoiceId, invoiceNumber, contactMarkedClient, warnings }],
   failed: [{ invoiceId, errorCode, details }] }` ; `contactMarkedClient` a le sens qu'il a à la validation d'une facture
   (la case « Client » vient d'être cochée). Introuvable →
   `INVOICE_NOT_FOUND` ; sans bail → `LEASE_INVOICE_NOT_FROM_LEASE` ; sinon **le même chemin** que
   `validate_invoice_handler`, factorisé : capacité du PDF, `validate_invoice`, `retry_on_deadlock`. Ses refus
   (`VAT_CODE_REQUIRED`, exercice absent…) vont dans `failed[]` avec leur code, ses avertissements dans `warnings`.
3. **AC-3 — Périodicité**, dans `leases::update`, sous le verrou de la fiche, après lecture verrouillante de ses factures
   `rent` : `billingMonths` ou `billingAnchorMonth` ne change que si le bail n'a aucune facture de loyer, ou si le
   lendemain de la dernière période facturée, **quel que soit le statut** de la facture, commence une période de la
   **nouvelle** grille ; sinon `409 LEASE_PERIODICITY_NOT_AT_BOUNDARY`, `details { invoicedThrough }`. Ce refus est le
   **dernier** du `PUT`, après le chevauchement (80-4b, AC-14). Un mois sauté avant le changement n'est plus à facturer
   pour aucun mois : le manuel le dit (T5), rien ne se code.
4. **AC-4 — Message de la QR** d'une facture `rent` : `Facture F-2027-0001, loyer du 01.02.2027 au 28.02.2027` — la
   période **entière**, dans la langue du document, ASCII seulement. Au-delà de 140 caractères, la période tombe, puis le
   préfixe se raccourcit ; **le numéro ne se coupe jamais**. Un rappel et une facture ordinaire sont inchangés. Une
   facture `statement` garde le message ordinaire.
5. **AC-5 — Guide de l'API** (`docs/api-external.md`) : les deux routes, leurs codes et `details`, la relance ; et, au
   § « Fiches de bail », `LEASE_PERIODICITY_NOT_AT_BOUNDARY`, avec sa place dans « Ce qui se contrôle au `PUT` ».
6. **AC-6 — Textes** : la clé lue par le serveur `lease-qr-period-rent` et le message du refus global de la périodicité,
   quatre locales, et `textes_coherents.rs`. Les codes neufs de `failed[]` n'ont pas de message au serveur : leurs
   libellés viennent avec l'écran, à la 80-5b (80-5a, AC-11).
7. **AC-7 — Manuel** : tâche T5 ; toute phrase déjà écrite sur la validation en lot est vraie à la livraison, preuve
   citée au Dev Agent Record.

## Tests et mutations

Tests rouges d'abord. Noms proposés :

- `kesh-db`, `tests/lease_invoices_repository.rs` : `periodicite_changee_hors_limite_refusee`,
  `periodicite_changee_a_la_limite_acceptee`, `periodicite_apres_une_facture_annulee_refusee` (la dernière facture,
  annulée, compte).
- `kesh-api`, `tests/lease_invoices_e2e.rs` : `validation_melant_succes_et_refus`, `facture_ordinaire_refusee_au_lot`,
  facture d'une autre société, `validation_en_lot_liste_vide_ou_trop_longue_refusee` (0 et 501 : `400`),
  `validation_en_lot_doublons_fusionnes` ; état du mois : `trimestre_non_facture_visible_les_mois_suivants`,
  `etat_ne_montre_pas_l_autre_societe` (l'autre société a un bail en vigueur **et** un bail archivé avec une facture non
  annulée), `bail_archive_et_facture_visible_dans_l_etat` (`archived` vrai, faux pour un bail actif ; négatifs : bail
  archivé sans facture, bail archivé dont la facture est annulée),
  `bail_hors_de_ses_dates_mais_facture_visible_dans_l_etat` (bail actif, fin ramenée avant une période facturée),
  `objet_archive_bail_visible_dans_l_etat` (l'objet, puis l'immeuble), `code_tva_juge_seulement_sans_facture`
  (`vatCodeIssue` nul dès qu'une facture existe) ; droits et clés des deux routes ; audit.
- `invoice_pdf_service.rs`, unitaires : la plus longue des quatre langues avec un numéro ASCII de 64 caractères, et
  `is_ascii()` exigé du message **entier** dans les quatre langues (les marques d'isolation des deux dates ne se voient
  pas à l'œil) ;
  `qr_la_periode_tombe_avant_le_numero` (entrée artificielle) ; le rappel inchangé.

Mutations (appliquer, constater le rouge, restaurer, **toucher le fichier**) :

| | Mutation | Test qui rougit |
|---|---|---|
| M1 | contrôle de la limite de période retiré | `periodicite_changee_hors_limite_refusee` |
| M2 | `LEASE_INVOICE_NOT_FROM_LEASE` retiré | `facture_ordinaire_refusee_au_lot` |
| M3 | refus d'une facture rendu global à la validation | `validation_melant_succes_et_refus` |
| M4 | numéro coupé avant la période | `qr_la_periode_tombe_avant_le_numero` |
| M5 | filtre de société retiré de la lecture de l'état | `etat_ne_montre_pas_l_autre_societe` |
| M6 | bail archivé et facturé écarté de l'état | `bail_archive_et_facture_visible_dans_l_etat` |
| M7 | bail actif facturé hors de ses dates écarté de l'état | `bail_hors_de_ses_dates_mais_facture_visible_dans_l_etat` |
| M8 | filtre `active` posé sur l'objet, puis sur l'immeuble, à la lecture de l'état | `objet_archive_bail_visible_dans_l_etat` |
| M9 | factures annulées écartées du contrôle de périodicité | `periodicite_apres_une_facture_annulee_refusee` |

## Tâches

- [ ] **T0 — Départ** : relire la 80-5a livrée et ses noms ; base `kesh_80_5a_bis` jetable.
- [ ] **T1 — Tests rouges** ; commit.
- [ ] **T2 — Périodicité** (AC-3) ; commit.
- [ ] **T3 — État et validation en lot** (AC-1, AC-2) ; registre des routes (`LIB_ROUTES`, une route mutante) ; commit.
- [ ] **T4 — QR-facture, textes, guide de l'API** (AC-4 à AC-6) ; commit.
- [ ] **T5 — Manuel** (`.tex` seulement ; marqueurs à la suite du plus grand, recompté), à la suite de la sous-section
  « Préparer les factures du mois » de la 80-5a. **Chaque règle une fois**, renvoi ailleurs :
  - validation en lot : factures de loyer seulement, 500 au plus, numéros par ordre de préparation, chacune acceptée ou
    refusée seule ; exercice à créer avant le lot de son premier mois ; une facture refaite à la main n'y entre pas ; un
    brouillon au total nul y revient en refus (sous R532) ;
  - changement de périodicité à une limite de période seulement ; préparer d'abord les mois manquants : après le
    changement, un mois sauté n'est plus proposé et se facture à la main ;
  - qui figure dans l'état du mois : les baux en vigueur, non archivés, et tout bail, archivé ou terminé, tant qu'une facture de loyer
    non annulée couvre ce mois ;
  - ce que l'état du mois n'annonce pas, dont une facture refaite à la main après un avoir (le mois reste « annulé ») ;
  - la validation en lot coche « Client » sur le contact qui ne l'est pas encore (renvoi à la règle de la validation) ;
  - période dans la QR, non dans le rappel ni sur une facture refaite à la main ;
  - droits : Comptable et Administrateur valident ; tout rôle lit l'état.

  Administration : `mise-a-jour-de-kesh.tex`, § « Passer à la 0.30.0 » (deux routes) ; `securite.tex` (compte du
  registre).
- [ ] **T6 — Mutations** M1 à M9, et recette du PDF (message de la QR d'une facture d'un mois, d'un trimestre et d'une
  facture ordinaire ; captures sur données inventées, hors du dépôt) ; commit.
- [ ] **T7 — Gates** : base remise à zéro, gate complet même en cours de boucle (`kesh-db`), contrôles du frontend, E2E
  complet au dernier commit de code ; Dev Agent Record ; push de la branche `story/…`.

## Dev Notes

- **Ordre des verrous** : `leases::update` prend société, compte, objet, fiche **et contact**, puis factures (80-5a, Dev
  Notes).
- **Angles morts assumés** : une panne au milieu de la validation en lot rend une erreur globale alors que des factures
  sont déjà validées ; la relance est sûre, les validées reviennent en refus de statut. Une date dans le message de la
  QR peut contenir un numéro de facture court (`reference_score`, fausse **proposition**, jamais une écriture).
- **Périmètre exclu** : écran et PDF du lot (80-5b) ; règlement et rapprochement (Epic 116).
- **Recoupements** : `invoice_pdf_service.rs` avec la story de #2218 ; `validate_invoice_handler`, factorisé, avec les
  Epics 86 et 87 : à annoncer au contributeur avant le développement.

## Questions au Project Lead

Aucune.

## Notes de version

- **Factures de loyer** : les brouillons d'un mois se valident en lot, chacun accepté ou refusé seul ; Kesh montre où en
  sont les loyers du mois. La période figure dans le message de la QR-facture.
- **Guide de l'API** : routes `GET /api/v1/leases/invoices` et `POST /api/v1/leases/invoices/validate` (ajout).

## Change Log

- 2026-12-26 — Fiche née de la coupe de la 80-5a (anciens AC-14, AC-15, AC-17 pour la périodicité, AC-19, et leur part
  d'AC-20 à AC-22). Ajoutés à la coupe : deux tests nommés de l'état du mois et la mutation M5. Trois modules, 7 critères,
  8 tâches (T0 à T7), 5 mutations, aucune question.

- 2026-12-26 — **Validation, passe 2 de la 80-5a** (rapport hors dépôt, `kesh-gate-logs/e80/`), dont deux LOW portent
  sur ce contenu : L10 (bail archivé et facturé visible dans l'état du mois, test et mutation M6) et L14 (panne au
  milieu de la validation en lot, écrite). Après la passe : 7 critères, 8 tâches, 6 mutations, aucune question. La
  fiche, née de la coupe, attend sa première lecture à elle seule.

- 2026-12-26 — **Validation, passe 3** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt, `kesh-gate-logs/e80/`).
  La boucle est **héritée de la 80-5a** : c'est la troisième passe de ce contenu, la première de la fiche seule ; le
  plafond de huit passes se compte depuis la première passe de la 80-5a. CRITICAL 0, HIGH 0, MEDIUM 0, LOW 7 (B1 à B7),
  aucun réfuté, tous corrigés en un lot. **Changent le comportement** : un bail actif facturé hors de ses dates figure
  dans l'état du mois (B1) ; `contactMarkedClient` dans `accepted[]` (B2). **Texte et tests** : partage global et par
  facture (B2) ; `is_ascii()` (B3) ; place du refus de périodicité, mois sauté au manuel, guide (B4) ; tests nommés, M7
  à M9 (B5) ; limite de période composée, sans règle neuve dans `kesh-core` (B6) ; sites et ordre des verrous (B7).
  Tendance : passe 1, 4 MEDIUM et 15 LOW ; passe 2, 1 et 7 (fiche d'avant la coupe) ; passe 3, 0 et 7 (et 6 à la 80-5a).
  Après la passe : 7 critères, 8 tâches, 9 mutations, aucune question.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
