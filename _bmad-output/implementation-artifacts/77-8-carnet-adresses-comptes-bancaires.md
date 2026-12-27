# Story 77-8 : chapitres « Carnet d'adresses » et « Comptes bancaires » en langage clair (#1507)

Status: done

*Fiche courte du 2026-12-27, branche `docs/77-8-carnet-adresses-comptes-bancaires`, partie de `main` (`d739ad788`). Aucun code, aucune
migration, aucune clé i18n, aucun E2E. Seuls les `.tex` se commitent.*

## Motif

Les deux chapitres mêlent la tâche, la règle et le détail technique (codes d'erreur, corps de l'API) dans des paragraphes longs, sans les
trois parties du guide. Mesures avant et après : Dev Agent Record.

## Périmètre

| Fichier (`docs/manual/fr/chapitres/utilisateur/`) | Sort |
|---|---|
| `carnet-d-adresses.tex` | réécrit : douze sections en trois parties |
| `comptes-bancaires.tex` | réécrit : quatorze sections |
| `bienvenue-dans-kesh.tex` | deux lignes de plus à la note des chapitres réécrits |
| `annexes.tex` | « Version 0.19.1 » reçoit deux mentions de version sorties du corps |
| `annexes.tex`, `reconciliation-bancaire.tex` | un renvoi repointé chacun (`sec:carnet-adresses`, `sec:ou-compte-propose`), rien d'autre |

Étiquettes gardées, toutes citées ailleurs : `sec:carnet-adresses`, `sec:client-reste-client`, `sec:conflit-contact`,
`sec:recherche-contacts`, `sec:catalogue-produits`, `sec:comptes-bancaires`, `sec:solde-ouverture-compte-bancaire`, `sec:carte-credit`,
`sec:tenir-carte`, `sec:clore-compte-bancaire`, `sec:conflit-compte-bancaire`. Marqueurs gardés : R480 à R497, R1527 à R1531, R1721,
R1722, R1749 à R1751, R1772, R1810, R1981, R1982. Les autres se numérotent par chapitre depuis R001.

La liste fermée du langage clair (D16) n'existe pas encore (77-1c non développée). `chapitres.txt` ne change pas.

**Recoupements.** `story/118-8-lot-de-rappels-delai` et `story/116-6-nom-du-payeur` ne touchent aucun des deux chapitres ; la 116-6 et la
77-4 ajoutent aussi une ligne à la note de `bienvenue-dans-kesh.tex` (garder tous les côtés). **`story/118-3-contact-en-double` ajoute au carnet
une note `sec:creation-contact-sans-reponse` (R2019 à R2021)** : son code n'est pas dans `main`, elle n'est donc pas écrite ici. À la fusion, en faire une
section en trois parties, après « Éviter un contact en double », étiquette et marqueurs gardés.

## Relevé des règles

`contacts.rs`, `products.rs`, `bank_accounts.rs`, `reconciliation.rs`… : `crates/kesh-api/src/routes/`. Pages : `frontend/src/routes/(app)/<page>/+page.svelte`.
`format.ts`, `credit-card.ts` : `frontend/src/lib/features/bank-accounts/`. « dépôt » : `crates/kesh-db/src/repositories/`.

### Carnet d'adresses

| Règle | Contenu | Preuve |
|---|---|---|
| R1749, R1750 | Droits de saisie | page `contacts:64`, `products:66, 731, 831` |
| R001, R493 à R497 | Panneau, colonnes, clavier | page `contacts` (panneau) ; composant `page-panel:56` (Échap) |
| R002, R004 | Type et *Client* par défaut ; civilité d'une personne seulement (absente de l'ancien texte) | page `contacts:499, 686, 1339-1347` |
| R003, R034 à R044 | Rôles, client verrouillé | `contacts.rs:695` et suivantes ; page `contacts:735, 963` |
| R005 à R007, R015 | IDE et numéro TVA | `contacts.rs:348-376` |
| R008 | Numéro TVA figé à la validation | dépôt `invoices.rs:3037-3059` |
| R009 | Langue héritée : celle de la société | `invoice_email.rs:71` |
| R011 | Motif du bouton grisé | page `contacts:633` |
| R012 à R014, R086 | Longueurs, caractères invisibles, e-mail mal formé | `contacts.rs:38-50, 419-468` ; `contact_persons.rs:107-112` |
| R016, R029 | IDE unique, archivés compris | `contacts.rs:608-626` ; page `contacts:473` |
| R017 à R025 | Adresse et pays | `address_input.rs:163-193` ; `contacts.rs:455-457` |
| R026 à R028 | Noms proches : vingt lus, cinq montrés, actifs seuls | page `contacts:437-440` |
| R1772, R085, R030 à R033 | Personnes de contact | `contact_persons.rs:23-26, 96-119` ; `ContactPersonsManager.svelte` |
| R480 à R492, R045 | Conflit de version | page `contacts:780-1000` ; dépôt `contacts.rs:561, 772` |
| R1527 à R1530, R046 à R048 | Recherche, filtres, page de vingt | `kesh-db/src/util/search.rs` ; dépôt `contacts.rs:152-230` ; page `contacts:88, 386-395` |
| R049 à R052 | Archivage définitif | `kesh-api/src/lib.rs:952-967` (aucune route de réactivation) ; `invoices.rs:917` |
| R053 à R069, R087 | Article : longueurs, prix, taux, code, compte | `products.rs:136-141, 316-347` ; page `products` (`:947`, description coupée) |
| R070 à R077 | Modification, taux désactivé, conflit, archivage | `products.rs:654` ; page `products:642, 683, 701, 1159-1175` |
| R1531, R078, R079 | Recherche et tri du catalogue | `products.rs:388` ; page `products:374, 802-821` |
| R080 à R084 | Délai et conditions | `contacts.rs:44-50, 493, 554-575` ; `invoices.rs:891, 1050-1083` |

### Comptes bancaires

| Règle | Contenu | Preuve |
|---|---|---|
| R1751 | Droits | page `bank-accounts:105` |
| R001 | Assistant terminé | `bank_accounts.rs:377-381` |
| R002 | Un seul compte principal | `bank_accounts.rs:1585-1591` ; dépôt `bank_accounts.rs:1598` |
| R003, R009 | QR-IBAN | `bank_accounts.rs:664-680` ; page `bank-accounts:968` ; `messages.ftl` (aide du champ) |
| R004 à R006, R011 | Lien au plan | `format.ts` (`linkableLedgerAccounts`) ; `bank_accounts.rs:1030-1093` ; `BankAccountJournalLinkForm.svelte` |
| R007, R076 | Comptes de prestataire | page `bank-accounts:715` ; `provider.ts:71` |
| R010, R013 à R021 | Nom et description | `bank_accounts.rs:545-604` ; `format.ts` (`bankAccountName`) |
| R022 à R026, R1981, R1982 | Montants, liens, bascules, départ de page | `format.ts` (`formatChfBalance`) ; page `bank-accounts:441-491, 518-544` |
| R027 à R037, R038 à R044 | Solde d'ouverture et ses refus | `bank_accounts.rs:1140-1230, 1414-1420, 1703-1840` ; page `bank-accounts:184-190, 1903` ; `messages.ftl:1572-1584` |
| R045 à R054 | Lecture du montant | `format.ts` (`openingAmountKind`) ; `opening-amount-cases.json` |
| R055 à R062 | Carte | `bank_accounts.rs:518-537, 684-717, 1871` ; dépôt, entité `bank_account.rs:47-53` |
| R012, R063 à R067 | Numéro de carte complet | `kesh-core/src/card_number.rs:1-59` ; `bank_accounts.rs:431` |
| R068, R069 | CAMT.053 par IBAN | `bank_imports.rs:971-978, 1095` |
| R071, R1810, R078 à R080 | Jamais un règlement client sur une carte | dépôt `invoice_settlements_write.rs:246` ; `reconciliation.rs:1515, 3365` ; `reconciliation_group.rs:983` ; `credit-card.ts:39` |
| R073, R077 | Comptes qui débitent un lot | `payment-batch-helpers.ts:24` |
| R081 à R084, R087 à R093 | Carte pas à pas | `sec:releve-manuel`, `sec:rattacher-reglement`, `sec:import-csv` ; `LinkSettlementModal.svelte:456-460` ; relus par la revue P1 |
| R085, R086 | Écriture d'un achat, règlement d'une facture fournisseur | voir *Relecture au code de la passe P1* |
| R094, R095 | Défaire le prélèvement | dépôt `reconciliation_cancel.rs:521-597` |
| R096 à R103 | Clôture | dépôt `bank_accounts.rs:1500-1581` ; `bank_accounts.rs:2317-2412` ; page `bank-accounts:913, 1930` |
| R104 à R115 | Compte clos | `bank_imports.rs:1075, 1263` ; `bank_statements_manual.rs:464` ; `reconciliation.rs:2242, 5487, 5910, 6395` ; dépôts `invoice_settlements_write.rs:243`, `supplier_invoices.rs:3147`, `payment_batches.rs:351, 817` ; `docs/api-external.md:286` |
| R116 à R120 | Archivage | `bank_accounts.rs:2127-2240` ; dépôt `bank_accounts.rs:2070` |
| R121 à R127 | Conflit de version | page `bank-accounts:338, 1154, 1291` ; `BankAccountJournalLinkForm.svelte` |

### Relecture au code de la passe P1

Règles que la revue P1 n'avait pas relues, relues une à une par le développeur. « faux » : corrigé.

| Règle (carnet) | Preuve | Verdict |
|---|---|---|
| R007 | `kesh-core/src/accounting/vat_settings.rs:955-969` ; page `contacts:541-543` | exact |
| R009 | `invoice_email.rs:71` | exact |
| R025 | `address_input.rs:14-17, 62-65` | exact |
| R040, R041 | dépôt `contacts.rs:690-745` ; aucun rattrapage dans `post_restore.rs` | exact |
| R042 | `docs/api-external.md:906-913` | exact |
| R043 | dépôt `contacts.rs:584-597` (décompte lu sans verrou) | exact |
| R045 | `contact-conflict.ts:181-186` | exact |
| R052 | `invoices.rs:906-922` | exact |
| R056, R057 | `vat.rs:147-177` ; dépôt `vat_rates.rs:133, 854-859` | exact |
| R062, R063 | `InvoiceForm.svelte:368-369, 622, 900-902` ; page `products:1083-1107` | exact |
| R083 | `InvoiceForm.svelte:555-560` ; `invoices.rs:66, 1050-1095` | **faux** : la reprise se fait au choix du client, non pour tout champ vide |
| R491, R492 | page `contacts:796-863, 930-975` | exact |
| R493 à R497 | page `contacts:1286-1290, 1551, 1664-1668` ; `page-panel.svelte` | exact |
| R1721, R1722 | page `contacts:1141-1150`, `products:780-792` | exact |

| Règle (comptes) | Preuve | Verdict |
|---|---|---|
| R015, R016 | `bank_accounts.rs:565-590` (aucune unicité) ; ni `payment_batches.rs` ni `invoice_pdf_service.rs` ne lisent la description | exact |
| R021, R067 | `bank_accounts.rs:565-590, 623-627` | exact |
| R033 | page `bank-accounts:647-655, 1039-1062` | exact |
| R035 à R037 | `bank_accounts.rs:1795-1815` ; `onboarding.rs` (aucun solde) | exact |
| R038 à R040, R043 | dépôt `opening_complement.rs:298-306, 749-786` ; `bank_accounts.rs:1774-1789` | exact |
| R041, R042 | dépôt `opening_complement.rs:263-295` ; dépôt `journal_entries.rs:806, 3301` | exact |
| R068 à R070 | `bank_imports.rs:971-980, 1084-1095` ; `credit-card.ts` | exact |
| R072, R086 | dépôt `supplier_invoices.rs:3095-3270` (débit créanciers, crédit du compte lié) ; `reconciliation.rs:4126-4260` | exact |
| R074 | `invoice_pdf_service.rs:374` ; dépôt `bank_accounts.rs:106-114` | exact |
| R077 | `payment-batch-helpers.ts:27-34` | exact |
| R078, R085 | `kesh-reconciliation/src/manual.rs:85-131` (débit : charge au débit, dette au crédit ; crédit : l'inverse) ; `reconciliation.rs:4948`, règle d'affectation | exact |
| R079, R080, R1810 | dépôt `reconciliation_link.rs:380-418` (aucun contrôle du type) ; `reconciliation.rs:1515, 3365` | exact |
| R099 | `bank_accounts.rs:2395, 2435` | exact |
| R104, R105 | `csv_tables.rs:750-799` ; dépôt `accounts.rs:2331-2470` (aucun refus pour un compte lié) | exact |
| R107 | dépôt `bank_accounts.rs:1535-1548`, `payment_batches.rs:1024-1045, 1067-1100` | **faux** : un compte clos n'a aucun lot « généré » à annuler ; restent le fichier et la libération |
| R108, R109 | aucun composant hors de la page ne lit `closedOn` ; dépôt `bank_accounts.rs:1012-1059, 1226-1280` | exact |
| R110 à R114 | `bank_imports.rs:1075, 1263` ; dépôts `bank_imports.rs:757`, `reconciliation_cancel.rs:1119`, `invoice_settlements_write.rs:244, 1641`, `supplier_invoices.rs:3740, 4059`, `payment_batches.rs:351, 817` | exact |
| R122 | `bank-account-conflict.ts:26-40` ; page `bank-accounts:1700, 2003` | exact |

## Retiré ou corrigé

- « Les prix TTC viendront » : promesse, retirée. Le prix d'un article est hors taxe.
- « Ce que la carte ne fait pas (encore) », « ne sait pas encore joindre », « ne relisent pas encore » : promesses à demi-mot, tournées
  en limites présentes.
- « Ces avertissements n'empêchent jamais d'enregistrer » : faux pour un IDE déjà pris, que Kesh refuse. Vrai du seul nom.
- Mentions de version du corps (0.17.4, 0.17.6, 0.19.1), numéro d'issue (« #984 »), codes d'erreur et noms de routes : retirés ; l'API
  a son guide (`docs/api-external.md`). La note sur la route de l'assistant (`POST /onboarding/bank-account`) sort aussi : elle ne concerne pas
  l'utilisateur de l'écran.
- Noms de banque et de réseaux de cartes : remplacés par « Banque Exemple » ou retirés. « CO art. 958f » : retiré.

## Ajouté (vrai dans le code, absent de l'ancien texte)

- La civilité d'une personne ; une personne de contact ne se modifie pas ; un contact et un article archivés ne se rétablissent pas.
- Prix d'un article limité à un milliard ; recherche du catalogue limitée à 100 caractères.
- Un conflit à la modification d'un article fait perdre la saisie.

## Défauts du code vus en chemin (non corrigés)

- `error-contact-archived` (`messages.ftl:3066`) dit « Réactivez-le avant d'envoyer… » : ni écran ni route ne réactivent un contact.
- Article : un conflit de version ferme le formulaire et perd la saisie, contrairement au contact et au compte bancaire.
- L'aide du champ *Taux TVA*, « Taux suisses en vigueur depuis le 01.01.2024 », est figée (`messages.ftl:721`).
- « Cette action est irréversible v0.1 » : numéro de version dans la confirmation d'archivage (`messages.ftl`, `bank-accounts-confirm-archive`).
- La description refusée d'un compte bancaire l'est en français dans les quatre langues (`bank_accounts.rs:571-585`).
- *Lier* et *Délier* ne relisent pas le compte sur un conflit de version.
- Titre d'onglet « Catalogue — Kesh » en français en dur.

## Notes de version

Manuel utilisateur : les chapitres « Carnet d'adresses » et « Comptes bancaires » sont réécrits en langage clair. Un tableau dit où chaque
compte bancaire et chaque carte de crédit sont proposés.

## Dev Agent Record

- Marqueurs de règle distincts, comptés par `langage-clair.py structure` : 115 (*Carnet d'adresses*), 131 (*Comptes bancaires*). Aucun
  marqueur de l'ancien texte n'est perdu.
- `langage-clair.py mesure`, avant → après. *Carnet d'adresses* : 177 phrases, 18,5 mots en moyenne, 43 au-dessus de 25 → 282 phrases, 9,8
  mots, aucune. *Comptes bancaires* : 192 phrases, 24,2 mots, 71 au-dessus → 366 phrases, 8,9 mots, aucune. Glossaire : 0 terme ; structure :
  0 erreur.
- `make user` sur une copie hors du dépôt : code 0, aucune référence indéfinie ni double. Pages des deux chapitres regardées.
- `cargo test -p kesh-api --test textes_coherents` : premier passage rouge (80 réussis, 1 échec : G18, phrase « deux sociétés d’un même groupe » abrégée) ; phrase rétablie ; second passage vert (81 réussis, 0 échec). Rejoué après la remédiation P1, sur l'arbre qui porte aussi la 77-4 : 81 réussis, 0 échec. Ni gate complet ni E2E : aucun code touché.
- Toutes les règles sont relues au code, par la revue P1 ou par le développeur (tableaux ci-dessus).
- Rien n'est poussé. Recette (PDF, mesures) : `kesh-gate-logs/e77/77-8/`.

## Change Log

- 2026-12-27 : fiche, réécriture ; garde rouge au premier passage (G18), phrase rétablie, second passage vert ; à relire. Le commit `5d3524233` la disait verte à tort.
- 2026-12-27 : la branche de la 77-4 est fusionnée dans celle-ci (une seule PR pour les deux) ; seul conflit, la note de
  `bienvenue-dans-kesh.tex`, les deux côtés gardés.
- 2026-12-27 : revue de code P1 (complète, Sonnet) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 12 LOW. Les quatorze prémisses, relues au code, sont
  exactes ; tout est corrigé en un lot.
  - M1 (R102), M2 (R127, règle rétablie). L1 à L5, L7 à L12 : corrigés. L4 de la 77-4 : R090 renvoie à `sec:releve-et-ecart`.
  - L6 : les deux R1772 étaient dans le carnet, aucun autre chapitre ne le porte ; la seconde ligne devient R085.
  - L9 (R107) : réécrite plutôt que retirée, car le fichier d'un lot confirmé se télécharge encore et ses factures se libèrent encore.
  - Règles non relues par la revue : toutes relues au code. Une fausse de plus, R083 (carnet), corrigée.
  - Contrôles : mesure, glossaire et structure à 0 ; `make user` code 0, aucune référence indéfinie ; garde des textes 81 sur 81 ; pages
    touchées regardées. Une passe ciblée suit.
- 2026-12-27 : passe P2 (ciblée, Opus) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW. Prémisses relues au code, exactes ; corrigés en un lot.
  - M1 : la règle fausse des conditions de paiement (R083) restait dans `facturation.tex` (R417) : réécrite, cette seule ligne
    (`InvoiceForm.svelte:555`, `invoices.rs:1062-1086`). La recherche de propagation manquait à la P1. Faite sur `docs/manual/fr`, le
    catalogue fr-CH et `docs/api-external.md`, par le sujet (« conditions de paiement », `paymentTerms`) puis par la tournure (« vide… reprend ») :
    aucun autre site.
  - L1 (R083), L2 (R107, `payment_batches.rs:1390-1405`), L3 (R102) : textes de la revue.
  - Contrôles : mesure, glossaire et structure à 0 sur *Tableau de bord*, *Carnet d'adresses* et *Comptes bancaires* (*Facturation* et
    l'annexe gardent leurs dépassements antérieurs) ; `make user` code 0, aucune référence indéfinie ; textes changés relus dans le PDF ; garde
    des textes : 81 réussis, 0 échec, un seul passage.
- 2026-12-27 : passe 3 courte (Sonnet) sur `7a97441b3`, 0/0/0/1 (R418, cas rare : échéance et conditions vidées à la main à la création ; angle mort assumé). Revue terminée. Modèles : Sonnet, Opus, Sonnet.
- 2026-12-27 : la CI de la PR #2295 a rougi sur `le_manuel_cite_les_taux_poses_par_kesh` (kesh-db), qui cherche « \textbf{Taux TVA} » : repère rétabli à R057, le fait n'avait pas disparu. `textes_coherents` ne suffit donc pas : les autres tests qui lisent le manuel sont dans kesh-db, kesh-api (`mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry`).
