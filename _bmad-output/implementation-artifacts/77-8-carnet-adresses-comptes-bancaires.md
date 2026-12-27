# Story 77-8 : chapitres « Carnet d'adresses » et « Comptes bancaires » en langage clair (#1507)

Status: review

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
| R008 | Numéro TVA figé à la validation | repris de l'ancien texte ; `sec:facturation` |
| R009 | Langue héritée : celle de la société | `invoice_email.rs:71` |
| R011 | Motif du bouton grisé | page `contacts:633` |
| R012 à R014 | Longueurs et caractères invisibles | `contacts.rs:38-50, 419-448` |
| R016, R029 | IDE unique, archivés compris | `contacts.rs:608-626` ; page `contacts:473` |
| R017 à R025 | Adresse et pays | `address_input.rs:163-193` ; `contacts.rs:455-457` |
| R026 à R028 | Noms proches : vingt lus, cinq montrés, actifs seuls | page `contacts:437-440` |
| R1772, R030 à R033 | Personnes de contact | `contact_persons.rs:23-26, 96-119` ; `ContactPersonsManager.svelte` |
| R480 à R492, R045 | Conflit de version | page `contacts:780-1000` ; dépôt `contacts.rs:561, 772` |
| R1527 à R1530, R046 à R048 | Recherche, filtres, page de vingt | `kesh-db/src/util/search.rs` ; dépôt `contacts.rs:152-230` ; page `contacts:88, 386-395` |
| R049 à R052 | Archivage définitif | `kesh-api/src/lib.rs:952-967` (aucune route de réactivation) ; `invoices.rs:917` |
| R053 à R069 | Article : longueurs, prix, taux, code, compte | `products.rs:136-141, 316-347` ; page `products` |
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
| R081 à R093 | Carte pas à pas | repris de l'ancien texte ; `sec:releve-manuel`, `sec:rattacher-reglement`, `sec:import-csv` |
| R094, R095 | Défaire le prélèvement | repris de l'ancien texte ; `sec:annuler-rapprochement` |
| R096 à R103 | Clôture | dépôt `bank_accounts.rs:1500-1581` ; `bank_accounts.rs:2317-2412` ; page `bank-accounts:913, 1930` |
| R104 à R115 | Compte clos | `bank_imports.rs:1075, 1263` ; `bank_statements_manual.rs:464` ; `reconciliation.rs:2242, 5487, 5910, 6395` ; dépôts `invoice_settlements_write.rs:243`, `supplier_invoices.rs:3147`, `payment_batches.rs:351, 817` ; `docs/api-external.md:286` |
| R116 à R120 | Archivage | `bank_accounts.rs:2127-2240` ; dépôt `bank_accounts.rs:2070` |
| R121 à R126 | Conflit de version | page `bank-accounts:338, 1154, 1291` ; `BankAccountJournalLinkForm.svelte` |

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

- Marqueurs de règle distincts, comptés par `langage-clair.py structure` : 112 (*Carnet d'adresses*), 130 (*Comptes bancaires*). Aucun
  marqueur de l'ancien texte n'est perdu.
- `langage-clair.py mesure`, avant → après. *Carnet d'adresses* : 177 phrases, 18,5 mots en moyenne, 43 au-dessus de 25 → 276 phrases, 9,7
  mots, aucune. *Comptes bancaires* : 192 phrases, 24,2 mots, 71 au-dessus → 359 phrases, 8,8 mots, aucune. Glossaire : 0 terme ; structure :
  0 erreur.
- `make user` sur une copie hors du dépôt : code 0, aucune référence indéfinie ni double. Pages des deux chapitres regardées.
- `cargo test -p kesh-api --test textes_coherents` : premier passage rouge (80 réussis, 1 échec : G18, phrase « deux sociétés d’un même groupe » abrégée) ; phrase rétablie ; second passage vert (81 réussis, 0 échec). Ni gate complet ni E2E : aucun code touché.
- Lignes « repris de l'ancien texte » du relevé (R008, R081 à R095) : non relues au code, à contrôler en revue.
- Rien n'est poussé. Recette (PDF, mesures) : `kesh-gate-logs/e77/77-8/`.

## Change Log

- 2026-12-27 : fiche, réécriture ; garde rouge au premier passage (G18), phrase rétablie, second passage vert ; à relire. Le commit `5d3524233` la disait verte à tort.
