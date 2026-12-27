# Story 80-5a-bis : état du mois, validation en lot, QR-facture, serveur

Status: done (close le 2026-12-27)

*Née le 2026-12-26 de la coupe de la 80-5a, décidée par le Project Lead le même jour. Son contenu a été écrit et relu
dans la 80-5a (passes 1 et 2 de sa validation) ; rien n'y est neuf, sauf ce que son Change Log déclare, dont les
**montants de l'état du mois**, décidés après coup. Sources : la fiche
80-5a et son état des lieux, le fichier d'epic (§ « La période dans la QR-facture »), le modèle
(`modele-baux-charges.md`, § 5.1, § 5.2, I5). Elle suppose la 80-5a fusionnée.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (versant loyers ; elle reste ouverte
après l'epic). Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.31.0** (numéro provisoire jusqu'au
tag), **la même que la 80-5a, qui ne se publie pas sans elle**. Branche :
`story/80-5a-bis-etat-validation-en-lot-serveur`, partie de `epic/80-baux-loyers` après la 80-5a. **Aucune migration.**
Dépend de : 80-5a. Bloque : 80-5b (et, par elle, 80-5c).

## Ce qui est déjà décidé

- **D1 — La validation en lot** ne prend que des **factures de loyer** (`lease_kind = 'rent'`) ; l'**état du mois** ne
  simule rien (décisions reprises de la 80-2a, Q6 et Q2), **montant à facturer excepté** (D5).
- **D2 — Compte rendu facture par facture** : `{ accepted, failed }`, statut 200.
- **D3 — Un changement de périodicité ne prend effet qu'à une limite de période** (modèle, I5).
- **D4 — La période figure dans le message de la QR-facture** (fichier d'epic) ; le numéro ne se coupe jamais.
- **D5 — L'état du mois porte les montants**, « afin de savoir ce que l'on valide et d'avoir un contrôle » (Project Lead,
  2026-12-26) : le montant de chaque facture à préparer, celui de chaque facture faite, brouillon compris, et l'adresse
  incomplète du locataire. Le montant annoncé vient des **mêmes fonctions que la préparation**.
- **D6 — On ne valide que ce que l'on a vu** : la validation en lot porte la version affichée de chaque facture ; un
  brouillon changé depuis est refusé, seul. La validation d'une facture depuis sa fiche ne change pas.
- **D7 — Un loyer peut-être déjà facturé à la main se valide seul, depuis sa facture** (Project Lead, 2026-12-26).
  L'avertissement de la 80-5a (D16) reste visible jusqu'à la validation, et la validation en lot laisse ce brouillon de
  côté. Aucun refus : la validation d'une facture depuis sa fiche ne change pas.

## Story

En tant que bailleur,
je veux voir d'un coup d'œil où en sont les loyers d'un mois, montants compris, et valider en lot les brouillons préparés,
afin de facturer mes loyers en un geste, avec la période sur le paiement de chaque locataire.

## État des lieux

Celui de la 80-5a (relu au code à `9ac3502c0`), dont : `validate_invoice_handler`
(`routes/invoices.rs`) ; `controler_la_capacite_du_pdf`, `qr_message_prefix_for`, `QR_MESSAGE_MAX_CHARS`,
`qr_unstructured_message`, `build_qrbill_inputs` (`routes/invoice_pdf_service.rs`) ; `lease_vat_code_issue` ;
`leases::update` ; `adresse_complete`, que la 80-5a rend `pub(crate)` et qui ne juge que le NPA et la localité. Relu en
plus le 2026-12-26 : `compute_total` (`crates/kesh-db/src/repositories/invoices.rs`, privée) fait
`invoices.total_amount`, le total **net**, `DECIMAL(19,4)` ; `pdf_storage_path` non nul marque un PDF figé (`is_frozen`,
`routes/issued_invoice_pdf.rs`) ; `invoices::validate_invoice` verrouille la facture (`FOR UPDATE`) et n'y juge que le
statut ; toute modification d'un brouillon incrémente `version`. Les messages du serveur et les textes de l'écran sont
dans la même langue, celle de l'installation. À relire au T0 sur le code de la 80-5a livrée, en particulier le helper «
erreur → (code, message, détails) » (80-5a, AC-11), réemployé ici.

## Modules touchés (règle de splitting préventif)

**Trois** : `kesh-db`, `kesh-api`, `kesh-i18n`. Aucune règle neuve dans `kesh-core` : la limite de période (AC-3) compose
`periode_de_la_grille` (80-4b, AC-6), et le montant annoncé (AC-1), `lignes_de_la_periode` (80-5a, AC-5).

## Critères d'acceptation

Les noms de codes, de routes et de fonctions sont des propositions ; un nom changé se change partout.

1. **AC-1 — `GET /api/v1/leases/invoices?month=`** (tout rôle, clé de lecture comprise ; mêmes bornes que la
   préparation) : `LeaseInvoicesMonth { month, vatYearNotSet, leases: [{ leaseId, unitLabel, buildingName, contact, due,
   periodStart, periodEnd, nextPeriodStart, netAmount, standingOrder, archived, tenantAddressIncomplete, invoice,
   otherInvoices, vatCodeIssue }] }`. Y figurent tout bail **non archivé en vigueur** ce mois-là, et tout bail,
   **archivé ou non**, dont une facture de loyer **non annulée** couvre le mois. Un bail dont l'objet ou l'immeuble est
   archivé y figure comme les autres. Hors des dates du bail, `due` est faux et `periodStart` et `periodEnd` sont nuls.
   **`due` : une période du bail commence ce mois-là, facturée ou non** ; il ne dit donc pas s'il reste quelque chose à
   faire. `invoice` est la facture de loyer dont la période **couvre** le mois, **quel que soit son statut, annulée
   comprise**, `{ id, version, status, invoiceNumber, periodStart, periodEnd, totalNet }` ou `null`. Il y en a une au
   plus, puisqu'une facture annulée garde sa période (80-5a, AC-6 et AC-16). Un trimestre jamais facturé se voit donc
   aussi les deux mois suivants. `vatCodeIssue` : `lease_vat_code_issue` à la date de la période, sans règle recopiée,
   seulement si rien n'est facturé. Les trois champs du contrôle (D5) :
   - `netAmount`, chaîne décimale : ce que la préparation de ce mois facturerait à ce bail, hors taxe. Il n'est posé que
     si `due` est vrai **et** `invoice` nul ; `null` sinon, et `null` si le régime des charges n'est pas servi (80-5a,
     AC-5). Il n'a **aucun calcul à lui** : les lignes sortent de la fonction qui construit celles du brouillon (80-5a,
     AC-5 et AC-12), avant tout jugement de TVA, qui ne change pas le net ; la somme, de `compute_total`, rendue publique,
     qui écrit déjà `invoices.total_amount`. Pour un même état de la fiche, il est donc égal au
     `totalNet` d'`accepted[]` ;
   - `invoice.totalNet` : `invoices.total_amount` de la facture **telle qu'elle est**, prix modifié compris, jamais
     recalculé depuis le bail ;
   - `tenantAddressIncomplete` : `adresse_complete` refuse l'adresse du locataire, lue au carnet d'adresses
     d'aujourd'hui ; **faux** si le PDF de `invoice` est figé, puisqu'il s'imprime tel qu'émis, ou si `invoice` est
     annulée, puisqu'elle ne s'imprimera pas.

   **`otherInvoices`** (D7), `[{ id, invoiceNumber, status }]`, liste vide sinon : les factures que la préparation
   signale par `LEASE_OTHER_INVOICE_IN_PERIOD`, trouvées par **la même fonction** (80-5a, AC-13), jamais par une seconde
   règle. `invoiceNumber` est nul tant que la facture n'a jamais été validée (une facture dévalidée garde son
   numéro) ; `status` vaut `draft` ou `validated`. La liste se juge dans deux cas :
   - *à préparer* (`due` vrai, `invoice` nul) : sur la période annoncée, avec le compte du loyer du bail ;
   - *en brouillon* : sur la période de la facture, avec le ou les comptes de **ses lignes de loyer**, que le compte du
     bail ait changé depuis ou non.

   Il est vide partout ailleurs, dès la validation comprise. Il est relu à chaque appel : l'autre facture annulée,
   supprimée ou sortie de la période, l'avertissement **tombe de lui-même**. L'état ne simule toujours rien : il lit une
   facture qui existe.

   **Ordre** de `leases` : identifiant de bail croissant, celui de la préparation. Lectures groupées, aucune écriture.
   Pas d'autre simulation : le locataire archivé, un taux manquant et le refus du rang 6 ne se voient qu'au compte
   rendu. Un bail que la préparation refusera pour l'une de ces raisons, ou pour son code TVA, porte quand même son
   montant : il reste à facturer.
2. **AC-2 — `POST /api/v1/leases/invoices/validate`**, corps `{ "invoices": [{ "invoiceId", "version" }] }`, 1 à 500 ;
   deux lignes identiques n'en font qu'une, le même identifiant sous deux versions : `400`, comme un nombre hors bornes.
   AC-11 de la 80-5a vaut ici : une erreur propre à une facture, interblocage épuisé compris, va dans `failed[]` ; seuls
   les 5xx de l'installation restent globaux ; aucun `unreachable!()`. Comptable et Administrateur, clé d'API d'écriture
   comprise, comme `validate_invoice_handler` ; clé de lecture : `403`. Traitement par identifiant croissant, qui est
   l'ordre des numéros. Réponse `200` `{ accepted: [{ invoiceId, invoiceNumber, contactMarkedClient, warnings }],
   failed: [{ invoiceId, errorCode, message, details }] }` ; `contactMarkedClient` a le sens qu'il a à la validation
   d'une facture (la case « Client » vient d'être cochée). Introuvable → `INVOICE_NOT_FOUND`, facture d'une autre
   société comprise ; facture qui n'est pas de loyer (`lease_kind` autre que `'rent'`, une facture `statement` comprise)
   → `LEASE_INVOICE_NOT_FROM_LEASE` ; sinon **le même chemin** que `validate_invoice_handler`, factorisé : capacité du
   PDF, `validate_invoice`, `retry_on_deadlock`. Ses refus (`VAT_CODE_REQUIRED`, exercice absent, écritures
   verrouillées…) vont dans `failed[]` avec leur code **et leur message** (80-5a, AC-11) ; les codes propres au lot ont
   un message nul ; ses avertissements dans `warnings`. **Version** (D6) : jugée sous le verrou que `validate_invoice`
   prend déjà, après le statut ; un écart → `OPTIMISTIC_LOCK_CONFLICT` dans `failed[]`, rien n'est écrit pour cette
   facture. **La forme** : `validate_invoice` ouvre elle-même sa transaction ; son corps passe donc dans une fonction
   interne à version attendue facultative, que `validate_invoice` appelle sans version, signature inchangée, et le lot
   avec la sienne. La validation unitaire garde son comportement. **Loyer peut-être déjà facturé** (D7) : le
   serveur en juge lui-même, par la fonction de l'AC-1, après la version, dans la même transaction et une fois la
   facture verrouillée. S'il en trouve une, la facture n'est pas validée et va dans `failed[]` sous
   `LEASE_INVOICE_SET_ASIDE`, `details { invoiceIds }`, message nul. Une facture faite à la main **depuis l'affichage**
   est donc vue. C'est une issue propre à une facture : la réponse reste `200`, et les autres se valident. Ce jugement
   vit dans la fonction interne, avec la version attendue, pour le seul lot ; `validate_invoice` ne le fait pas.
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
5. **AC-5 — Guide de l'API** (`docs/api-external.md`) : les deux routes, leurs codes et `details`, la relance ; pour
   l'état, le sens exact de `netAmount` (quand il est nul, hors taxe), d'`invoice.totalNet` et de
   `tenantAddressIncomplete`, et qu'une facture de plusieurs mois revient dans l'état de chaque mois qu'elle couvre,
   mais **ne se compte que dans celui où commence `invoice.periodStart`** ; pour la validation, la version et son refus
   ; `otherInvoices`, sa règle de reconnaissance, et `LEASE_INVOICE_SET_ASIDE`, qui **n'est pas une erreur à corriger** :
   ce brouillon se valide, s'il est dû, par `POST /api/v1/invoices/{id}/validate` ;
   `message` dans `failed[]`, et la liste, à part, des codes qui n'en ont pas ; et, au
   § « Fiches de bail », `LEASE_PERIODICITY_NOT_AT_BOUNDARY`, avec sa place dans « Ce qui se contrôle au `PUT` ».
6. **AC-6 — Textes** : la clé lue par le serveur `lease-qr-period-rent` et le message du refus global de la périodicité,
   quatre locales, et `textes_coherents.rs`. Les codes neufs de `failed[]` n'ont pas de message au serveur : leurs
   libellés viennent avec l'écran, à la 80-5c (80-5a, AC-11).
7. **AC-7 — Manuel** : tâche T5 ; toute phrase déjà écrite sur la validation en lot est vraie à la livraison, preuve
   citée au Dev Agent Record.

## Tests et mutations

Tests rouges d'abord. Noms proposés :

- `kesh-db`, `tests/lease_invoices_repository.rs` : `periodicite_changee_hors_limite_refusee`,
  `periodicite_changee_a_la_limite_acceptee`, `periodicite_apres_une_facture_annulee_refusee` (la dernière facture,
  annulée, compte).
- `kesh-api`, `tests/lease_invoices_e2e.rs` : `validation_melant_succes_et_refus` (une réussite, un exercice absent, des
  écritures verrouillées par `PERIOD_LOCKED`, un total nul ; chaque refus avec son message),
  `brouillon_change_depuis_l_affichage_refuse` (prix changé après la lecture de l'état : refusé, resté brouillon, sans
  numéro ; les autres passent), `meme_facture_sous_deux_versions_refusee`, `facture_ordinaire_refusee_au_lot` (et une
  facture `statement`, posée en SQL direct), `facture_d_une_autre_societe_introuvable` (`INVOICE_NOT_FOUND`, la facture
  reste brouillon), `version_jugee_sous_le_verrou` (une transaction du test tient la facture et change sa version ;
  l'appel du lot part, et n'a pas répondu tant qu'elle est ouverte ; elle se valide, le lot rend
  `OPTIMISTIC_LOCK_CONFLICT`), `validation_en_lot_liste_vide_ou_trop_longue_refusee` (0 et 501 : `400`),
  `validation_en_lot_doublons_fusionnes` ; `brouillon_signale_laisse_de_cote` (le brouillon signalé reste brouillon,
  sans numéro, `invoiceIds` juste ; les autres se valident ; réponse `200`), `autre_facture_nee_apres_l_affichage_vue`
  (créée entre la lecture de l'état et la validation), `brouillon_signale_se_valide_depuis_sa_fiche` ; état du mois :
  `autre_facture_signalee_a_preparer_puis_en_brouillon` (mêmes identifiants que l'avertissement de la préparation, avec
  le numéro et le statut ; vide une fois le brouillon validé), `avertissement_leve_quand_l_autre_facture_disparait` (brouillon supprimé, puis facture
  validée annulée par un avoir ; le lot valide alors le brouillon), `autre_facture_non_reconnue` (autre contact, autre
  compte, date et échéance hors de la période : liste vide), `compte_du_bail_change_avertissement_garde`,
  `trimestre_manque_sans_autre_facture` (vu en février, `due` faux : liste vide),
  `client_de_deux_baux_les_deux_brouillons_laisses` (une facture à la main, deux brouillons laissés de côté, chacun
  validable depuis sa fiche), `etat_par_bail_croissant`,
  `trimestre_non_facture_visible_les_mois_suivants`, `etat_ne_montre_pas_l_autre_societe` (l'autre société a un bail en
  vigueur **et** un bail archivé avec une facture non annulée), `bail_archive_et_facture_visible_dans_l_etat`
  (`archived` vrai, faux pour un bail actif ; négatifs : bail archivé sans facture, bail archivé dont la facture est
  annulée), `bail_hors_de_ses_dates_mais_facture_visible_dans_l_etat` (bail actif, fin ramenée avant une période
  facturée), `objet_archive_bail_visible_dans_l_etat` (l'objet, puis l'immeuble), `code_tva_juge_seulement_sans_facture`
  (`vatCodeIssue` nul dès qu'une facture existe) ; montants : `due_reste_vrai_une_fois_facture`,
  `montant_annonce_egal_au_brouillon_prepare` (un bail mensuel, un bail mensuel à code imposable, à 8,1 %, et un
  trimestre dont le loyer change au deuxième mois : `netAmount` lu avant = `totalNet` d'`accepted[]` =
  `invoice.totalNet` lu après, comparés en décimaux), `montant_nul_si_rien_a_preparer` (bail non dû ce mois ; période
  déjà facturée ; régime forfait posé en SQL direct, sans `500`), `montant_porte_malgre_un_refus_a_venir` (locataire
  archivé ; code TVA désactivé), `total_net_suit_le_brouillon_modifie` (prix d'une ligne baissé),
  `adresse_incomplete_signalee_puis_levee`, `adresse_incomplete_tue_si_le_pdf_est_fige`,
  `adresse_incomplete_tue_si_la_facture_est_annulee` ; droits et clés des deux routes ; audit.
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
| M10 | montant annoncé calculé à part : loyer du premier mois fois le nombre de mois | `montant_annonce_egal_au_brouillon_prepare` |
| M11 | `netAmount` rendu aussi quand la période est facturée | `montant_nul_si_rien_a_preparer` |
| M12 | `invoice.totalNet` recalculé depuis le bail | `total_net_suit_le_brouillon_modifie` |
| M13 | condition du PDF figé retirée de `tenantAddressIncomplete` | `adresse_incomplete_tue_si_le_pdf_est_fige` |
| M14 | contrôle de la version retiré de la validation en lot | `brouillon_change_depuis_l_affichage_refuse` |
| M15 | `netAmount` rendu TVA comprise | `montant_annonce_egal_au_brouillon_prepare` |
| M16 | message du refus non transmis dans `failed[]` | `validation_melant_succes_et_refus` |
| M17 | `due` rendu faux une fois la période facturée | `due_reste_vrai_une_fois_facture` |
| M18 | version comparée à la lecture faite avant la transaction, et non sous le verrou | `version_jugee_sous_le_verrou` |
| M19 | `otherInvoices` vidé dès que le brouillon existe | `autre_facture_signalee_a_preparer_puis_en_brouillon` |
| M20 | jugement de l'autre facture retiré de la validation en lot | `brouillon_signale_laisse_de_cote` |
| M21 | le même jugement placé dans `validate_invoice`, donc aussi pour une facture seule | `brouillon_signale_se_valide_depuis_sa_fiche` |
| M22 | facture annulée encore comptée comme autre facture | `avertissement_leve_quand_l_autre_facture_disparait` |
| M23 | brouillon jugé sur le compte actuel du bail, non sur ses lignes | `compte_du_bail_change_avertissement_garde` |

## Tâches

- [x] **T0 — Départ** : relire la 80-5a livrée et ses noms ; vérifier que la 80-4b a bien mis `update_lease` sous
  `retry_on_deadlock` (absent aujourd'hui de `routes/leases.rs`), dont dépend le verrou de l'AC-3 ; contrôler que les
  lignes d'un brouillon, et la recherche d'une autre facture de loyer dans la période, sortent chacune d'une seule
  fonction, que l'état du mois et la validation peuvent appeler, et la factoriser sinon ; base
  `kesh_80_5a_bis` jetable.
- [x] **T1 — Tests rouges** ; commit.
- [x] **T2 — Périodicité** (AC-3) ; commit.
- [x] **T3 — État et validation en lot** (AC-1, AC-2) ; registre des routes (`LIB_ROUTES`, une route mutante) ; commit.
- [x] **T4 — QR-facture, textes, guide de l'API** (AC-4 à AC-6) ; commit.
- [x] **T5 — Manuel** (`.tex` seulement ; marqueurs à la suite du plus grand, recompté), à la suite de la sous-section
  « Préparer les factures du mois » de la 80-5a. **Chaque règle une fois**, renvoi ailleurs. Le
  manuel n'écrit pas « le lot » : il dit « les loyers du mois », nom de l'écran (80-5c, AC-1) :
  - validation des loyers du mois : factures de loyer seulement, 500 au plus, numéros par ordre de préparation, chacune
    acceptée ou refusée seule ; un brouillon changé depuis l'affichage est refusé, on relit et on relance ; exercice à
    créer avant le lot de son premier mois ; pour un mois dont les écritures sont verrouillées, les brouillons se
    préparent mais ne se valident pas ; une facture refaite à la main n'y entre pas ; un brouillon au total nul y
    revient en refus (sous R532) ;
  - **un loyer peut-être déjà facturé à la main** : Kesh le signale tant que le brouillon n'est pas validé, et la
    validation du mois le laisse de côté.
    - *Ce qu'il reconnaît* (**seul endroit du manuel** où la règle s'écrit ; la phrase de la 80-5a y renvoie) : une facture sans bail, en brouillon ou validée, au même locataire, dont la date **ou**
      l'échéance tombe dans la période, avec une ligne sur le compte de produit du loyer. Une ligne sans compte vaut
      le compte de produit par défaut.
    - *Ce qu'il ne reconnaît pas* : une facture à un autre contact (le conjoint, par exemple) ou sur un autre compte ;
      une facture datée **et** payable avant le mois qu'elle paie (du 20 décembre, payable le 31, pour janvier) ; une
      facture faite à la main pour plusieurs mois, hors des mois de sa date et de son échéance (de janvier à mars,
      datée et payable en janvier : février et mars ne sont pas signalés) ; une facture faite **après** la validation du
      loyer ; un loyer noté par une simple écriture.
    - *Quand il signale à tort* : une facture datée d'un mois et payable le suivant compte pour les deux. Un locataire de
      deux baux au même compte, et une seule facture à la main : les deux brouillons sont laissés de côté. Un bail
      trimestriel : une facture à la main du trimestre suffit. Le reste d'un loyer, facturé à la main plus tard, signale
      le loyer du mois où il est daté ou payable. Rien n'est bloqué : chaque brouillon se valide depuis sa facture. Une
      place de parc facturée à la main chaque mois met le loyer de côté chaque mois : lui faire un bail, ou lui donner un
      autre compte de produit.
    - *Que faire* : si les deux factures sont dues, valider le brouillon depuis sa facture. S'il est en trop, ne pas le
      valider : un brouillon n'entre pas dans les comptes. Un administrateur peut le supprimer, mais la prochaine
      préparation de ce mois le recrée, toujours signalé. L'autre facture annulée ou supprimée, l'avertissement disparaît ;
  - **quand valider** : les loyers du mois suivant se valident **avant le 25**. Un locataire peut payer dès le 25 du mois
    précédent, et le rapprochement ne propose qu'une facture validée (Epic 116) ;
  - changement de périodicité à une limite de période seulement ; préparer d'abord les mois manquants : après le
    changement, un mois sauté n'est plus proposé et se facture à la main ;
  - qui figure dans l'état du mois : les baux en vigueur, non archivés, et tout bail, archivé ou terminé, tant qu'une
    facture de loyer non annulée couvre ce mois ;
  - les montants de l'état du mois : hors taxe ; à facturer d'après la fiche d'aujourd'hui, ou inscrits sur la facture
    faite ; l'adresse incomplète, tant que le PDF n'est pas émis ; une facture de plusieurs mois se compte une seule fois,
    dans le mois où sa période commence ;
  - ce que l'état du mois n'annonce pas, dont une facture refaite à la main après un avoir (le mois reste « annulé »),
    et une période que la préparation refusera parce que les dates du bail ont changé après une facture : son montant
    s'affiche, le compte rendu dit pourquoi elle ne se prépare pas, et le reste se facture à la main ;
  - la validation en lot coche « Client » sur le contact qui ne l'est pas encore (renvoi à la règle de la validation) ;
  - période dans la QR, non dans le rappel ni sur une facture refaite à la main ;
  - droits : Comptable et Administrateur valident ; tout rôle lit l'état.

  Administration : `mise-a-jour-de-kesh.tex`, § « Passer à la 0.31.0 » (deux routes) ; `securite.tex` (compte du
  registre).
- [x] **T6 — Mutations** M1 à M23, et recette du PDF (message de la QR d'une facture d'un mois, d'un trimestre et d'une
  facture ordinaire ; captures sur données inventées, hors du dépôt) ; commit.
- [x] **T7 — Gates** : base remise à zéro, gate complet même en cours de boucle (`kesh-db`), contrôles du frontend, E2E
  complet au dernier commit de code ; Dev Agent Record ; push de la branche `story/…`.

## Dev Notes

- **Ordre des verrous** : `leases::update` prend société, compte, objet, fiche **et contact**, puis factures (80-5a, Dev
  Notes).
- **Angles morts assumés** : une panne au milieu de la validation en lot rend une erreur globale alors que des factures
  sont déjà validées ; la relance est sûre, les validées reviennent en refus de statut. Une date dans le message de la
  QR peut contenir un numéro de facture court (`reference_score`, fausse **proposition**, jamais une écriture).
  `version_jugee_sous_le_verrou` ne peut pas observer l'attente du verrou (`INNODB_TRX` demande un privilège que le compte
  de test n'a pas) : il constate que le lot n'a pas répondu, puis juge le verdict. Il ne rougit jamais à tort.
- **L'autre facture, à la validation** : lecture simple après le verrou de la facture, sans verrou de plus, pour ne pas
  inverser l'ordre avec `leases::update`. Elle voit toute facture enregistrée à cet instant, brouillon compris, parce que
  la transaction s'ouvre sur ce verrou : `lease_kind` et la version se lisent sur la ligne verrouillée, **aucune lecture
  avant elle**. *Angle mort assumé* :
  une facture faite à la main dans la même fraction de seconde. L'état du mois ne la montre plus ensuite, puisque le
  brouillon est validé. Il en va de même d'une facture faite à la main après la validation : D7 s'arrête là, le manuel
  le dit.
- **Pattern batch** : `LEASE_INVOICE_SET_ASIDE` dépend d'une seule proposition, n'interrompt pas les autres et porte un
  code constant ; il a donc sa place dans `failed[]`.
- **Périmètre exclu** : PDF du lot (80-5b) ; écran (80-5c) ; règlement et rapprochement (Epic 116).
- **Recoupements** : `invoice_pdf_service.rs` avec la story de #2218 ; `validate_invoice_handler`, factorisé, avec les
  Epics 86 et 87 : à annoncer au contributeur avant le développement.

## Questions au Project Lead

Aucune ouverte. Tranchées le 2026-12-26 :

- l'état du mois porte les montants et l'adresse incomplète (Q1 de la 80-5c ; D5) ;
- l'avertissement d'un loyer déjà facturé à la main reste affiché jusqu'à la validation, et la validation du mois laisse
  ce brouillon de côté (Q4 de la 80-5c ; D7).

## Notes de version

- **Factures de loyer** : les brouillons d'un mois se valident en lot, chacun accepté ou refusé seul ; un brouillon
  modifié depuis l'affichage est refusé, et un loyer qui semble déjà facturé à la main reste de côté ; Kesh montre où en
  sont les loyers du mois, avec leurs montants. La période figure dans le message de la QR-facture.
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

- 2026-12-26 — **Contenu neuf décidé par le Project Lead** après la fin de la validation : l'aperçu du lot affiche les
  montants, « afin de savoir ce que l'on valide et d'avoir un contrôle ». Trois champs de lecture à l'AC-1 (`netAmount`,
  `invoice.totalNet`, `tenantAddressIncomplete`), leur part des AC-5 et AC-7, cinq tests, mutations M10 à M13. Aucune
  route, aucune écriture, aucun module de plus. **Une boucle neuve s'ouvre ici, déclarée à cette date** ; elle porte sur
  ce seul contenu, et la fiche revient à `backlog` jusqu'à sa passe. Après l'ajout : 7 critères, 8 tâches, 13 mutations,
  aucune question ouverte.

- 2026-12-26 — **Boucle neuve, passe 1** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt, `kesh-gate-logs/e80/`).
  Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 2 (A1, A2), LOW 4 (A3 à A6). Prémisses relues au code, aucun
  écarté, tous corrigés. **Changent le contrat** : version vue de chaque facture à la validation en lot (A1, D6) ;
  `message` dans `failed[]` (A2, avec une phrase à la 80-5a, AC-11). **Précisions** : `due` défini (A3) ; tests du code
  imposable et du montant d'un bail qui sera refusé (A4) ; exercice absent et écritures verrouillées, testés et au manuel
  (A5) ; pas d'avis d'adresse sur une facture annulée (A6). La remédiation de B1 (80-5b) y change une phrase du guide et
  une du manuel : une facture se compte dans le mois où sa période commence. Après la passe : 7 critères, 8 tâches,
  17 mutations, aucune question ouverte.

- 2026-12-26 — **Boucle neuve, passe 2** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt,
  `kesh-gate-logs/e80/`). Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 7 (A7 à A13). Prémisses relues au
  code, aucun écarté, tous corrigés. **Change le contrat** : une facture `statement` est refusée au lot comme une
  facture ordinaire (A11). **Précisions** : une seule facture par mois, annulée comprise (A7) ; version jugée sous le
  verrou, test et M18 (A8) ; ordre des baux (A9) ; forme de la fonction interne (A10) ; facture d'une autre société
  introuvable (A12) ; montant annoncé d'une période qui ne se préparera pas, écrit au manuel et non codé (A13). **Portés
  aussi** : release 0.31.0 ; valider avant le 25, demandé par l'Epic 116 ; « les loyers du mois » au manuel (C11). Le
  MEDIUM C2 de la 80-5b est soumis au Project Lead. Tendance : passe 1, 2 MEDIUM et 4 LOW ; passe 2, 0 et 7. Après la
  passe : 7 critères, 8 tâches, 18 mutations.

- 2026-12-26 — **Contenu neuf décidé par le Project Lead** (« oui » à la recommandation sur C2 ; D7) : `otherInvoiceIds`
  dans l'état du mois, `LEASE_INVOICE_SET_ASIDE` à la validation en lot, leur part du guide et du manuel, six tests,
  mutations M19 à M22. Le serveur juge lui-même : la seule omission par l'écran ne verrait pas une facture faite depuis
  l'affichage. Aucune route, aucune migration, aucun module de plus : **trois**. **Une boucle neuve s'ouvre ici,
  déclarée à cette date.** Après l'ajout : 7 critères, 8 tâches, 22 mutations, aucune question ouverte.

- 2026-12-26 — **Boucle neuve (D7), passe 1** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e80/`), remédiée par Opus 5.6. Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 2 (A1, A2), LOW 3
  (A3 à A5). Prémisses relues au code, aucun écarté, tous corrigés. **A1**, corrigé à la source (80-5a, AC-13) : compte
  effectif, et échéance reconnue comme la date (choix de l'orchestrateur, conforme à la décision du Project Lead).
  **A2** : `otherInvoices` porte le numéro et le statut ; `details` garde les identifiants. **LOW** : fausses alertes et
  leur sortie au manuel, test des deux baux (A3) ; facture faite après la validation, et facture de plusieurs mois (A4) ;
  « à préparer » défini, et brouillon jugé sur ses propres lignes, M23 (A5). Aucun recyclage : A1 vient de la règle de la
  80-5a. Après la passe : trois modules, 7 critères, 8 tâches, 23 mutations, aucune question ouverte.

- 2026-12-26 — **Boucle neuve (D7), passe 2** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt,
  `kesh-gate-logs/e80/`), remédiée par Opus 5.6. Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 4 (B1 à B4),
  aucun réfuté, tous de texte, contrôlés au `grep` : numéro d'une facture dévalidée (B1) ; facture datée et payable avant
  son mois, au manuel (B2) ; règle écrite une seule fois, ici (B3) ; aucune lecture avant le verrou (B4).
  **Validation terminée**, sur une passe sans finding au-dessus de LOW. Tendance (MEDIUM, LOW) : boucle précédente, 2 et 4,
  puis 0 et 7 ; boucle D7, 2 et 3 (Opus 5.6), puis 0 et 4 (Fable 5.2). Trois modules, 7 critères, 8 tâches,
  23 mutations, aucune question ouverte.

- 2026-12-27 — **Développement** (Opus 5.6). Les règles R2060 et R2061 de la 80-5a prennent R2130 et R2131, une branche
  parallèle ayant pris les leurs ; les règles neuves vont de R2132 à R2159. Portés ici sur demande de l'orchestrateur :
  les cinq LOW de la passe 2 de la revue de la 80-5a, et cinq tests de `kesh-db` que sa migration rompait. **La 80-5a se
  clôt avec le gate complet de cette story, qui la contient.**

- 2026-12-27 — **Revue de code, passe 1** (complète, contexte frais, Sonnet 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e80/`), remédiée par Opus 5.6. CRITICAL 0, HIGH 0, MEDIUM 2, LOW 4. Prémisses relues au code, aucun
  écarté, tous corrigés en un lot. **M1** : test du lot avec une ligne plus haute qu'une page, mutation M25. **M2** : le
  guide annonce `INVOICE_LINES_DO_NOT_FIT_PDF`, à sa vraie place dans l'ordre des contrôles (après la version) et avec ses
  détails ; les autres codes de ce tableau et de celui de la 80-5a, relus un à un au code, sont justes. **L1** : test de
  concurrence de la périodicité, déterministe (il guette la requête qui attend l'objet), mutation M26. **L2** : écrit en
  commentaire, sans code, les clés étrangères retenant le contact d'une facture. **L3** : `netAmount` à quatre décimales,
  comme `totalNet`. **L4** : une facture annulée n'est jamais signalée, dit R2138.

- 2026-12-27 — **Revue de code, passe 2** (ciblée sur `9a2ab307c`, contexte frais, Opus 5.6 ; même dossier de rapports).
  CRITICAL 0, HIGH 0, MEDIUM 0, LOW 3, corrigés sans toucher au code de production : **la boucle se clôt**. **L1** : le
  test de M25 tient aussi l'ordre des refus (version et genre avant la capacité), mutations M27 et M28 rouges. **L2** :
  interblocage entre la suppression d'un brouillon, non rejouée, et le contrôle de la périodicité, écrit aux
  « Interblocages connus » de `leases.rs`. **L3** : la clé italienne de la périodicité dit « voi », comme ses voisines.
  Tendance (MEDIUM, LOW) : 2 et 4 (Sonnet 5.6), puis 0 et 3 (Opus 5.6). Contrôles ciblés : fmt, clippy du workspace,
  `kesh-api` 153 (loyers, textes), `kesh-i18n` 45, `kesh-db` 54 (loyers, baux), tous verts. **Gate complet en file sur
  la tête poussée**, qui vaut aussi pour la 80-5a.
- 2026-12-27 — **clôture** : gate complet et E2E complet verts, communs à la réunion des loyers : `gate-ci.sh` 10 364 passés, 0 échec, 43 ignorés sur `c9837f7df` ; E2E 926 passés, 28 ignorés, 7 échecs, tous de la KF-029, sur `7e04451b4` (la fiche de la 80-5b seule les sépare).

## Dev Agent Record

### Agent Model Used

Opus 5.6 (développement), 2026-12-26 et 2026-12-27.

### Debug Log References

Journaux des contrôles ciblés et des mutations : hors dépôt. PDF et captures de la recette : `kesh-gate-logs/s80-5a-bis/`,
données inventées.

### Completion Notes List

**T0.** `update_lease` est bien sous `retry_on_deadlock`. Les lignes du brouillon et la recherche d'une autre facture sortent
chacune d'une seule fonction (`lignes_du_brouillon`, factorisée ici ; `autres_factures`, qui rend désormais le numéro et le
statut), que la préparation, l'état du mois et la validation appellent. Base employée : `kesh_80_5a`, non `kesh_80_5a_bis`.

**Ordre du travail.** Les tests ont été écrits et commités avant le code, mais **ils n'ont pas été joués rouges** : la file
de la station était occupée. Les mutations seules prouvent qu'ils rougissent.

**Écarts à la fiche, sans effet sur le comportement voulu.**
- La fonction interne à version facultative (`valider`) sert `validate_invoice`, inchangée, et `validate_rent_invoice`,
  pour le lot. Celle-ci rend `Result<Result<_, RefusDuLotDeLoyers>, DbError>` : deux refus propres au lot, sans message.
- Sous le verrou, l'ordre est : introuvable, pas un loyer, statut, version, autre facture. La capacité du PDF se contrôle
  avant la transaction, seulement si la facture est un loyer à la version vue ; sinon le verrou donne le refus juste.
- L'enveloppe de rejeu est écrite dans le corps du handler : la garde du registre des routes ne lit que lui.
- La lecture verrouillante de la périodicité est un `MAX` sous `LOCK IN SHARE MODE`, tout statut compris.
- M8 est jouée en deux (objet, puis immeuble) ; **M24 s'ajoute** : la période non transmise au PDF, qui fait rougir
  `qr_d_un_loyer_porte_sa_periode`.

**Cinq tests de la 80-5a corrigés ici**, en un commit de tests séparé, assertions inchangées. Sa migration les rompait et
le gate ciblé de la 80-5a ne les jouait pas. `grouped_settlements` : la facture d'avant la montée naît en SQL, aux colonnes
de l'époque. `lettering_documents_backfill` (trois tests) : colonnes de bail posées le temps du semis, retirées avant la
montée, procédé du fichier ; un `INSERT` ne suffirait pas, le commentaire dit pourquoi. `open_items` : les deux copies de
lignes excluent les colonnes engendrées. Balayage du workspace (schéma partiel suivi d'un appel au dépôt, copie de toutes
les colonnes) : aucun autre site.

**AC-7, phrases du manuel et leur preuve** (tests de `lease_invoices_e2e`, sauf mention) : R2132 et R2133,
`periodicite_*` (`lease_invoices_repository` et la route) ; R2134, `droits_et_cles_de_l_etat_et_du_lot` et
`etat_aux_bornes_de_la_preparation` ; R2135, `bail_archive_et_facture_visible_dans_l_etat` et
`bail_hors_de_ses_dates_mais_facture_visible_dans_l_etat` ; R2136, `montant_annonce_egal_au_brouillon_prepare` et
`total_net_suit_le_brouillon_modifie` ; R2137, `trimestre_non_facture_visible_les_mois_suivants` ; R2138,
`adresse_incomplete_*` ; R2140, `montant_porte_malgre_un_refus_a_venir` ; R2142, `droits_et_cles_de_l_etat_et_du_lot` ;
R2143, `facture_ordinaire_refusee_au_lot` et `validation_en_lot_liste_vide_ou_trop_longue_refusee` ; R2144 à R2146, R2157
et R2159, `validation_melant_succes_et_refus` ; R2147, les trois `qr_*` de `invoice_pdf_service` et
`qr_d_un_loyer_porte_sa_periode` ; R2148 à R2155, `autre_facture_*`, `brouillon_signale_*`,
`avertissement_leve_quand_l_autre_facture_disparait`, `compte_du_bail_change_avertissement_garde` et
`client_de_deux_baux_les_deux_brouillons_laisses` ; R2156, `brouillon_change_depuis_l_affichage_refuse` ; R2158,
`lot_relance_ou_double_une_seule_validation`. Sans test : R2139 (facture refaite à la main après un avoir) et R2141
(valider avant le 25), qui disent une limite et un conseil.

**Mutations M1 à M24** (M8 en deux), appliquées une à une par un script, fichier restauré et touché : **toutes rouges** sur
le test nommé.

**Recette du PDF** : un mois, un trimestre et une facture ordinaire ; message relu dans le texte des trois PDF et, pour le
trimestre, à l'œil (`qr-1`, trimestre ; `qr-2`, mois ; `qr-3`, ordinaire). Les trois codes QR ont été lus par un décodeur
(`jsqr`, déjà présent) : message conforme. Les deux manuels se construisent en copie, hors du dépôt, sans renvoi cassé ; un seul
nombre a changé depuis dans `securite.tex` (203 + 3 + 5 = 211).

**Remédiation de la passe 1**, gates ciblés : `cargo fmt --check` et `cargo clippy --workspace --all-targets` verts ;
`kesh-api`, 263 tests verts (baux, loyers, validation et PDF, gardes) ; `kesh-db`, 54 verts (loyers, baux). Mutations M25
(contrôle neutralisé, puis appel retiré) et M26 rouges ; M10 et M15, récrites sur la fonction modifiée, et M14, rejouées
rouges. Manuel non reconstruit depuis : R2138 seule a changé, d'une incise.

**Contrôles joués au développement** (gates ciblés seulement). Au dernier commit de code (`9202c07d5`) : `cargo fmt --check` et
`cargo clippy --workspace --all-targets` ; `lease_invoices_e2e`, `leases_e2e`, `audit_route_registry`, `services_motif`,
`textes_coherents`, `lease_invoices_repository`, `leases_repository`. À `6c94b24c4`, dernier commit de code de production :
`kesh-api`, 502 tests des binaires de factures, de baux et des gardes, un rouge (le compte du registre) corrigé depuis ;
`kesh-db` entier, 2612 tests, cinq rouges corrigés depuis (195 verts sur les binaires touchés) ; frontend,
`lint-i18n-ownership`, `check` et 394 tests i18n verts. Tests unitaires de `kesh-api`, import, export, sauvegarde et rejeu :
1353 verts. `kesh-i18n` : 45 verts. Le premier passage avait quatre rouges : trois inventaires, et un code d'erreur
mal attendu par un test.

**Non joué (T7)** : gate complet, `gate-ci.sh`, E2E complet, à la charge de l'orchestrateur.

**Q5 reste ouverte** (facture de plusieurs mois et TVA) : le repli de la 80-5a est inchangé.

**À annoncer au contributeur** : `validate_invoice_handler` et `invoices::validate_invoice` sont remaniés (capacité du PDF
et corps de la validation factorisés), à recouper avec les Epics 86 et 87.

### File List

- `_bmad-output/implementation-artifacts/80-5a-bis-etat-validation-en-lot-serveur.md`
- `_bmad-output/implementation-artifacts/80-5a-lot-par-periode-serveur.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `crates/kesh-api/src/errors.rs`
- `crates/kesh-api/src/lib.rs`
- `crates/kesh-api/src/routes/invoice_pdf_service.rs`
- `crates/kesh-api/src/routes/invoices.rs`
- `crates/kesh-api/src/routes/issued_invoice_pdf.rs`
- `crates/kesh-api/src/routes/lease_invoices.rs`
- `crates/kesh-api/src/routes/leases.rs`
- `crates/kesh-api/tests/audit_route_registry.rs`
- `crates/kesh-api/tests/lease_invoices_e2e.rs`
- `crates/kesh-api/tests/services_motif.rs`
- `crates/kesh-api/tests/textes_coherents.rs`
- `crates/kesh-db/src/errors.rs`
- `crates/kesh-db/src/repositories/contacts.rs`
- `crates/kesh-db/src/repositories/invoices.rs`
- `crates/kesh-db/src/repositories/lease_invoices.rs`
- `crates/kesh-db/src/repositories/leases.rs`
- `crates/kesh-db/tests/common/mod.rs`
- `crates/kesh-db/tests/grouped_settlements.rs`
- `crates/kesh-db/tests/lease_invoices_repository.rs`
- `crates/kesh-db/tests/lettering_documents_backfill.rs`
- `crates/kesh-db/tests/open_items.rs`
- `crates/kesh-i18n/locales/de-CH/messages.ftl`
- `crates/kesh-i18n/locales/en-CH/messages.ftl`
- `crates/kesh-i18n/locales/fr-CH/messages.ftl`
- `crates/kesh-i18n/locales/it-CH/messages.ftl`
- `docs/api-external.md`
- `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex`
- `docs/manual/fr/chapitres/administration/securite.tex`
- `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex`
