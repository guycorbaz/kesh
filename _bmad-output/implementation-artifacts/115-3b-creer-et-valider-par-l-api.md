# Story 115-3b : créer et valider une facture externe par l'API

Status: done

**Après les 115-1 et 115-3a ; P-2 et P-4 décidées, T1 et T2 confirmées, le 2026-12-26.**

*Fiche rédigée le 2026-12-26, validée le même jour en deux passes ; Epic 115 (`planning-artifacts/epic-115-factures-externes.md`). Une migration,
non breaking. Dépend de 115-1 et de 115-3a ; se développe en parallèle avec la 115-2b et sort avec elle. Lignes citées de `epic/115-base-tva` (`013e20eb3`). Commits `refs #1609`.*

## Story

En tant que société qui facture avec un autre outil, je veux que cet outil enregistre ses factures dans Kesh par l'API, avec leur
numéro et leurs montants, afin que l'écriture et la TVA soient justes sans ressaisie, et qu'un envoi répété ne crée jamais
de doublon.

**Ici** : la création, le PDF joint au brouillon, la validation, le guide de l'API. **Pas ici** : le numéro nommé dans le message de doublon et
`pdfStatus: missing` (115-3a) ; l'écran (115-4), la reconnaissance du
paiement (115-5).

## Quatre points décidés le 2026-12-26

**T1, T2, P-2 et P-4 le sont telles que la fiche les suppose.** La dernière colonne n'a plus cours ; elle dit ce que chaque décision évite. La fiche suit la recommandation de l'epic. Chaque point tient en un endroit et un commit ; ce qui en dépend porte sa marque.

| | La fiche suppose | Où | Si la réponse est contraire |
|---|---|---|---|
| **[P-2]** | le **numéro** identifie la facture pour l'appelant | la recherche avant création, `uq_invoices_number` | une colonne `external_id`, unique par société ; la recherche se fait sur elle, un numéro déjà pris reste un `409`. L'empreinte reste : elle marque la facture **créée** comme externe (T2, AC11) |
| **[T1]**, confirmée | un écart de **5 centimes** au plus sur le total, écart de TVA compris, va au compte d'arrondi, sans TVA | une constante et l'arrondi figé | la constante tombe sous le centime : seules les fractions dues aux prix à quatre décimales passent encore. **[T2] change avec elle** : presque tout écart de TVA accepté donnerait un écart de total refusé, donc l'avertissement de TVA et le test « 2.46 en `per_rate` averti » tombent |
| **[T2]**, confirmée | Kesh **recalcule** la TVA ; un centime d'écart au plus par ligne taxée, cinq au plus | une comparaison et un avertissement | si l'impôt imprimé doit faire foi, la story se redécoupe : l'impôt par taux devient une donnée (epic, § *La TVA imprimée*, colonne A) |
| **[P-4]** | valider **sans** l'original est permis, avec un avertissement | un avertissement | `409 INVOICE_ORIGINAL_PDF_MISSING`, avant toute écriture |

## Les routes

**`POST /api/v1/invoices`** accepte un objet facultatif `external`. Sans lui, rien ne change.

| Champ | Règle |
|---|---|
| `number` | obligatoire ; espaces de bord retirés, 1 à 64 caractères, sans caractère de contrôle ni invisible ; chiffres de 0 à 9 |
| `totalInclVat`, `vatTotal` | obligatoires ; ceux de l'original ; positifs ou nuls, au centime, la TVA au plus égale au total |
| `paymentReference` | facultatif ; 140 caractères au plus, sans caractère de contrôle ni invisible ; gardé rogné, en NFC, comme il est comparé |
| `vatRounding` | facultatif ; `per_line` ou `per_rate`, celui de l'original ; par défaut `per_rate`, la règle des factures de Kesh |

Un champ inconnu **dans `external`** est refusé (`deny_unknown_fields`) : `paymentRef` écrit pour `paymentReference` ne se perd pas en silence.

Réponse : `201` à la création ; **[P-2]** `200` et la facture existante, dans son état du moment, si la même demande est déjà passée.
Ce `200` porte en plus `alreadyRecorded: true`, à la racine ; aucune autre réponse ne l'a. Un client qui ne lit que le corps, comme l'écran de
Kesh (115-4), sait ainsi que rien n'a été créé.

**`PUT /api/v1/invoices/{id}/original-pdf`** (115-1) s'ouvre au brouillon **créé** comme externe. Sur un brouillon, un PDF
déjà présent **ne se remplace pas** : un autre fichier rend `INVOICE_NOT_VALIDATED`, avec `replace=true` ou non, et rien n'est écrit ; le même fichier
reste un doublon, `200`. Garder l'ancien demande l'écriture de vente, qu'un brouillon n'a pas. Le remède : valider puis remplacer, ou refaire le brouillon.
`INVOICE_NOT_VALIDATED` garde son statut d'aujourd'hui, **400** (`errors.rs:5585`).

**`POST /api/v1/invoices/{id}/validate`** garde sa forme.

**La réponse d'une facture** gagne `external`, absent des autres factures : `{ totalInclVat, vatTotal, paymentReference,
totalDifference, vatDifference }`. Les deux écarts valent original moins calcul de Kesh.
Une ligne de `GET /api/v1/invoices` ne gagne que `createdAsExternal: true`, absent des autres : la confirmation de suppression, à l'écran, en a besoin
(115-4), et `pdfOrigin` ne suffit pas, puisqu'une facture de Kesh peut avoir reçu son original.

| Code | Statut | Quand |
|---|---|---|
| `VALIDATION_ERROR` (existant) | 400 | un champ d'`external` hors de sa règle |
| `INVOICE_EXTERNAL_NUMBER_INVALID` | 400 | *(ajouté le 2026-12-28, relecture de #2311)* le numéro hors de sa règle, dont un signe que la QR-facture refuse |
| `INVOICE_EXTERNAL_NUMBER_TAKEN` | 409 | **[P-2]** le numéro est celui d'une facture de Kesh, ou d'une autre demande ; `details` : `invoiceId` |
| `INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE` | 409 | la suite de Kesh pourrait encore attribuer ce numéro ; `details` : `number`, `format` |
| `INVOICE_EXTERNAL_VAT_MISMATCH` | 400 | **[T2]** écart de TVA au-delà de la borne |
| `INVOICE_EXTERNAL_TOTAL_MISMATCH` | 400 | **[T1]** écart de total au-delà de la borne |
| `NUMBER_FORMAT_UNRENDERABLE` (existant, cause `duplicate`) | 400 | filet : la numérotation de Kesh arrive malgré tout sur un numéro externe |

**Le message d'`INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE`** : « Le numéro « F-2026-0012 » suit le format de Kesh, « F-{YEAR}-{SEQ:04} », qui
l'attribuerait à une prochaine facture. Donnez un préfixe propre aux factures de l'autre outil, ou faites changer le format par
un administrateur dans Administration → Facturation. »

**Le message d'`INVOICE_EXTERNAL_VAT_MISMATCH`** nomme `vatRounding` comme première chose à vérifier, puis les taux.

Les deux codes d'écart portent en `details` les **quatre** montants : `totalInclVat`, `computedTotal`, `vatTotal`, `computedVat`. La TVA se
juge la première : son écart explique souvent celui du total.

Avertissements (`warnings`, comme ceux de la TVA) : **[T2]** `INVOICE_EXTERNAL_VAT_DIFFERENCE`, avec les deux montants, à la création
et à la validation ; **[P-4]** `INVOICE_ORIGINAL_PDF_MISSING` à la validation.

### Reprendre un envoi interrompu

L'appelant répète `POST /invoices`. Le `200` lui dit où il en est : `alreadyRecorded`, `status`, et `pdfFrozenAt` s'il a déjà joint l'original. Il reprend
à l'étape qui manque. Rejoindre le même PDF ne fait rien (115-1) ; valider une facture déjà validée est refusé comme
aujourd'hui, et ne change rien.

## Le numéro que Kesh pourrait encore attribuer

Sans ce refus, un numéro externe à venir sur la suite de Kesh arrêterait **toute** la facturation : la validation annule le compteur avec
le reste, et retombe chaque fois sur le même numéro. Le format par défaut, `F-{YEAR}-{SEQ:04}`, est de ceux qu'un autre outil emploie.

**La règle.** À la création, après la recherche d'un rejeu : refuser un numéro que le format **en vigueur** rend, pour un exercice de la
société, avec un rang **égal ou supérieur au prochain** de cet exercice (1 si le compteur n'existe pas).

- **Fonction pure**, à côté de `render` (`kesh-core/src/invoice_format.rs`), pour un exercice (année de début, nom). Les chiffres placés après
  le texte qui précède le compteur donnent un rang candidat, à chaque longueur possible (`{YEAR}{SEQ}`, `{SEQ}{YEAR}`). On
  **rend** le format avec ce rang et l'on compare au numéro, comme la base : ni casse, ni accents, ni formes de compatibilité. Le rendu tranche : aucune seconde grammaire.
- **Exercices** : ceux de la société. Aussi l'année de la facture, celle d'avant et celle d'après, prises comme année de début et comme nom,
  tant que des exercices n'en couvrent pas tous les jours : un exercice peut encore y commencer.
- **Lecture simple** du format et du prochain rang : ni verrou, ni numéro consommé.
- **Après le rejeu**, sinon un changement de format casserait un `200`. **Pas à la validation** : le numéro n'y est plus corrigeable.
- **Format enregistré sans compteur** (toléré, `validate_template_change`) : pas de rang à chercher, le rendu se compare directement au numéro.
- Un espace final du format s'ignore, comme le fait la base ; le numéro reçu est déjà rogné.
- Un rang **déjà dépassé** et libre est accepté : Kesh ne l'attribuera plus.

**Faux refus, assumés** : la société qui ne facture jamais dans Kesh et dont l'outil suit la même forme, refusée dès la première facture : un
administrateur change le format, **une fois**, et le guide le dit en tête de section ; un rang très lointain, ou un exercice clos ; un
format sans année, qui prend tout numéro de sa forme.

## Prémisses vérifiées au code

1. `validate_invoice` (`repositories/invoices.rs:2709`) reprend un numéro présent sans lire le compteur (`:3097`). L'écriture sort de trois
   chemins, codé, TDFN et ancien, tous alimentés par le même arrondi (`:2834-2869`) : l'écart d'une facture externe y entre
   sans toucher aux générateurs.
2. L'arrondi est `ArrondiPied::Calcule` d'après les réglages ; `ArrondiPied::Fige(montant)` existe (`accounting/pied.rs`). Le compte
   vient de `rounding_account_for_write`, avec son refus. L'avoir relit cette ligne et la compare au montant figé, sans
   borne (`invoice_settlements.rs:856`).
3. Le montant minimum (`:2850`) et l'arrondi à 5 centimes sont des réglages de la société : une facture déjà émise ne les suit pas.
4. Un montant de ligne garde **quatre** décimales (`:688-692`), donc le total calculé aussi. Pour une facture externe, le total dû
   est celui de l'original : même une fraction de centime va à l'arrondi, et demande le compte.
5. **Une garde lexicale** (`kesh-db/tests/pied_regle_des_pieces_neuves.rs`) exige que tout `NewInvoice` de production prenne la règle
   d'arrondi des pièces neuves, et `NewInvoice` est construit dans une soixantaine de fichiers de tests et quelques autres. La
   structure ne change donc pas : `external` passe **à côté**, `vatRounding` compris.
6. Un `INSERT` en double attend la première transaction, puis rend 1062 sur `uq_invoices_number`. Aujourd'hui, ce serait
   le `409 RESOURCE_CONFLICT` générique.
7. Le message `duplicate` énumère d'où vient le doublon (`errors.rs:4825`), sans connaître les factures externes. La 115-3a lui fait nommer le numéro.
8. Avant de valider, la route contrôle que les lignes tiennent dans le PDF **de Kesh** (`routes/invoices.rs:1353`) : sans objet
   pour une facture dont Kesh ne rend jamais le PDF.
9. `update` refuse de changer d'exercice un brouillon numéroté (`:1618`). `unvalidate` (`:1958`) garde le numéro et remet
   `rounding_amount` à zéro. `delete` ne supprime que les brouillons ; la route est réservée à l'administrateur (`lib.rs:440`).
10. L'aperçu de l'arrondi d'un brouillon passe par deux sites : `with_draft_rounding_preview` (`routes/invoices.rs:530`) et
    `services/factures.rs:357`.
11. Avant la 115-3a, `pdfStatus` n'a que `frozen` et `notFrozen` (`kesh-report/src/documents.rs:109`), d'après `pdf_storage_path IS NOT NULL`. La visionneuse
    tient toute autre valeur pour « pas encore émis », ce qui serait faux d'un original absent.
12. `tolerance_tva` (`accounting/vat_lines.rs:1387`) **ne convient pas** : elle rend au moins un centime, même sans ligne taxée. Et une ligne
    « chiffrée » l'est quel que soit son taux (`est_chiffree`, `sale_documents_vat.rs:272`).

## Critères d'acceptation

- **AC1 — Rien ne change sans `external`** : mêmes réponses, mêmes écritures, tests existants **inchangés**.
- **AC2 — Créer.** Le brouillon porte le numéro, les montants et la règle d'arrondi de l'original ; `pdfOrigin` vaut `external`. Le
  client est désigné par l'appelant, jamais créé. Les autres contrôles de la création valent tels quels.
- **AC3 — [P-2] Répéter.** La demande normalisée a une empreinte SHA-256, gardée sur la facture. Le numéro se cherche **avant** tout
  autre contrôle, celui de la suite de Kesh compris : la même demande rend `200` même si le client a été archivé ou le brouillon corrigé depuis, sans rien écrire. Autre demande, ou
  numéro de Kesh : `409`, rien n'est créé. Deux envois simultanés : un `201`, un `200`, **une** facture. Le `200` seul porte
  `alreadyRecorded: true`.
- **AC4 — [P-2] La demande normalisée** est ce que l'appelant a envoyé, après nettoyage et valeurs par défaut fixes : textes rognés,
  nombres sans zéros de fin, champ absent ou `null` omis. Un `vatRounding` omis entre dans l'empreinte comme la valeur
  littérale `per_rate`, non comme la constante des pièces neuves : la changer casserait les rejeux. Rien de ce que Kesh propose n'y entre, ni code TVA, ni échéance. Un
  champ ajouté plus tard à l'API ne change pas l'empreinte des demandes qui ne l'emploient pas.
- **AC5 — [T2] La TVA.** `vatTotal` est comparé à la TVA que Kesh calcule avec le `vatRounding` de l'original. Borne : un centime par
  ligne **taxée** (montant **et** taux positifs), **cinq centimes au plus**, zéro sans ligne taxée. En deçà, accepté et averti ;
  au-delà, refus. L'écriture porte la TVA de Kesh.
- **AC6 — [T1] Le total.** `totalInclVat` est comparé au total calculé. Un écart de 5 centimes au plus, **écart de TVA compris**, va à la ligne d'arrondi, sans TVA ;
  au-delà, refus. Le débiteur, le reste dû et `footer.total` valent **exactement** le total de l'original.
- **AC7 — Quand comparer.** À la création et à la validation, par la même fonction. Un `PUT` n'est pas refusé : la réponse montre les écarts, et la
  validation refuse. Les champs d'`external` ne se corrigent pas : supprimer le brouillon, qui libère le numéro, et le refaire.
- **AC8 — Valider.** Le numéro d'origine est repris, le compteur de Kesh n'est pas lu. Ni montant minimum, ni arrondi à 5 centimes de
  la société, ni capacité du PDF de Kesh. Tout le reste vaut : exercice ouvert, période de TVA déposée, codes, comptes. **[P-4]** Sans
  original, l'avertissement.
- **AC9 — Même écriture.** À lignes égales, l'écriture d'une facture externe est celle de Kesh, au libellé et à l'arrondi près : méthode
  effective, TDFN, contre-prestations reçues, société non assujettie.
- **AC10 — Numérotation de Kesh.** Une facture externe entre deux factures de Kesh ne consomme aucun numéro. Un numéro que Kesh pourrait
  encore attribuer est refusé à la saisie, `409`, selon la règle ci-dessus. Filet : si Kesh y arrive malgré tout, sa validation est
  refusée ; le message nomme le numéro (115-3a), dit qu'une facture émise ailleurs peut le porter, et le compteur ne bouge pas.
- **AC11 — Le brouillon** : joindre l'original est permis s'il a été créé comme externe, refusé sinon (115-1). Sa date peut changer
  d'exercice. `footer.total` est celui de l'original tant que l'écart est admis ; au-delà, celui de Kesh, sans arrondi. `totalTtc` et
  la liste gardent le total brut d'un brouillon, comme aujourd'hui (`routes/invoices.rs:351`).
- **AC12 — Dévalider, puis revalider** garde le numéro, l'original et les champs d'`external`, et refait les mêmes contrôles.
- **AC13 — Droits et audit** : Comptable, Administrateur, clé `read-write`, comme aujourd'hui ; rien en écriture au serveur MCP.
  `invoice.created` et les instantanés portent `external` ; un `200` n'écrit rien.

## Tâches

- [x] **T0** — Relire les prémisses à la tête de la branche ; recompter les inventaires.
- [x] **T1 — Tests rouges.**
- [x] **T2 — Migration** `20270111000001_invoice_external_fields.sql`, DDL seul : `external_request_sha256 CHAR(64) NULL`,
  `external_total` et `external_vat_total DECIMAL(19,4) NULL`, `external_payment_reference VARCHAR(140) NULL`. Un `CHECK` : `external_request_sha256`,
  `external_total` et `external_vat_total` tous nuls, et alors `external_payment_reference` nulle aussi ; ou tous les trois présents, et alors un
  `invoice_number` et `pdf_origin = 'external'`, la référence restant facultative. Compagnons :
  `migrations.sha384`, `test-schema/`, audit des migrations recompté, sites positionnels (P6), colonnes admises absentes
  d'une sauvegarde antérieure, export CSV. La projection MCP les ignore. L'horodatage, provisoire, se pose après la coupure de la 0.30.0 et suit la dernière
  migration de `main`.
- [x] **T3 — `kesh-core`** : deux fonctions pures. L'une compare un pied, un nombre de lignes taxées et les deux montants de l'original ; elle
  rend les écarts ou le refus, et les deux bornes n'existent que là. L'autre dit si un format peut rendre un numéro à un rang donné ou au-delà.
- [x] **T4 — Le dépôt** : la création reçoit `external` à côté de `NewInvoice` ; un seul corps pour les deux cas. Le 1062 sur
  `uq_invoices_number` se rattrape **après** l'annulation de la transaction : relire le numéro, puis `200` ou `409`. S'il a disparu
  entre-temps, laisser le conflit générique. `update` lève sa garde d'exercice si l'empreinte est présente ; `unvalidate` ne touche pas
  aux quatre colonnes.
- [x] **T5 — La validation** : pour une facture créée comme externe, comparer, puis `ArrondiPied::Fige(écart)` ; sauter le montant minimum
  et le contrôle de capacité. Même place dans l'ordre des refus : après la pièce à zéro, avant le compte d'arrondi. La garde de la
  pièce à zéro calcule aujourd'hui avec l'arrondi à 5 centimes de la société (étape 2 bis') : pour une externe, avec `Fige(0)`, sinon une
  facture de 0.02 serait refusée, contre l'AC8.
- [x] **T6 — La route** : normalisation, empreinte, recherche, suite de Kesh, puis le chemin existant. Le `200` se lit par `services::factures::detail`,
  comme un `GET`, et la route y ajoute `alreadyRecorded`. La liste lit `external_request_sha256 IS NOT NULL`. Aperçu de l'arrondi aux deux sites. `original-pdf` : le brouillon externe, qui n'a pas d'écriture, donc aucun gel à juger.
- [x] **T7 — Textes et guide** : quatre codes, deux avertissements (`invoice-warnings.ts` compris), quatre catalogues, glossaire.
  Le message de doublon d'une **facture** ajoute « ou sur une facture émise ailleurs » ; celui d'un avoir ne change pas. Les deux
  partagent aujourd'hui la clé `error-number-format-unrenderable-duplicate` : une seconde clé pour la facture, et sa ligne dans `textes_coherents.rs`. Le refus du compte d'arrondi
  absent dit « Le total de cette pièce est arrondi à 5 centimes » (`errors.rs:10529`), faux pour une fraction de centime : le tourner pour les deux cas. Au
  guide : la section « Enregistrer une facture émise ailleurs ». **En tête**, deux réglages à faire avant la première facture : un format de numéros
  distinct, et le compte d'arrondi. Puis l'exemple complet en trois gestes, la reprise d'un envoi, `vatRounding`, les
  deux bornes, une ligne hors taxe par code, le numéro partagé entre deux outils (un préfixe). **Corriger** deux phrases existantes du guide (`docs/api-external.md:1380-1381`) :
  « Toute facture créée prend `per_rate` », et `rounding`, « l'arrondi aux 5 centimes ». Au manuel, à la règle « Un numéro sert une fois
  dans la société » (`chapitres/utilisateur/facturation.tex:705`) : les factures venues d'un autre outil, et les deux remèdes au numéro refusé.
- [x] **T8 — Gates.**

## Tests et mutations

Neufs, dans `kesh-api/tests/invoice_external_e2e.rs`, sauf mention.

| Test | Mutation qui doit le faire rougir |
|---|---|
| Créer, joindre, valider par une clé `read-write` : numéro, total, écriture, mêmes octets au téléchargement (AC2, AC8, AC11) | tirer un numéro neuf ; refuser le brouillon externe |
| Brouillon externe avec PDF, autre fichier, avec et sans `replace=true` : refus, rien d'écrit, le message n'invite pas à remplacer ; le même PDF ensuite : `200`, doublon | laisser le remplacement atteindre `conserver_l_ancien` |
| **[P-2]** Numéro d'une facture de Kesh : `409`, rien n'est créé (AC3) | comparer la seule empreinte, sans le cas nul |
| **[P-2]** Même demande deux fois, puis après correction du brouillon, client archivé, validation, avoir : `200` et `alreadyRecorded`, aucun audit, une facture ; ni le `201` ni un `GET` ne portent le champ (AC3) | chercher après le contrôle du client ; comparer à l'état actuel ; rendre le champ partout |
| **[P-2]** Deux envois simultanés, le test tenant le premier avant sa validation de transaction : `201`, et `200` avec `alreadyRecorded` (AC3) | laisser passer le 1062 |
| **[P-2]** Un seul champ changé, un cas par champ : `409`. `10.0` et `10.00`, espaces de bord, `vatRounding` omis ou par défaut : `200` (AC4) | omettre un champ ; ne pas normaliser |
| **[P-2]** L'empreinte d'une demande fixe égale une valeur écrite dans le test (`kesh-api`, unitaire, AC4) | ajouter un champ nul à la forme normalisée |
| Numéro au rang suivant de Kesh, ou plus loin : `409`, numéro et format nommés, rien n'est créé ; autre casse, de même (AC10) | borne exclusive ; comparer en tenant compte de la casse |
| Rang dépassé et libre, autre préfixe : `201` (AC10) | refuser tout numéro de la forme |
| Facture datée d'une année sans exercice, au format de Kesh : `409` (AC10) | ne parcourir que les exercices existants |
| Rejeu après un changement de format qui rendrait ce numéro : `200` (AC3, AC10) | contrôler la suite avant le rejeu |
| `{YEAR}{SEQ}`, `{SEQ}{YEAR}`, `{FY}`, `{SEQ:04}` au-delà de 9999 format sans compteur, format finissant par une espace (`kesh-core`, unitaire) | n'essayer qu'une longueur de chiffres |
| Format changé **après** la saisie, Kesh arrive sur un numéro externe : `400`, numéro nommé, compteur inchangé ; un autre format, la validation passe (AC10) | consommer le numéro |
| Externe entre deux factures de Kesh : la seconde suit la première (AC10) | appeler le compteur pour l'externe |
| **[T2]** Trois lignes de 10.10 à 8,1 % : 2.46 en `per_line` sans écart ; 2.46 en `per_rate` averti ; quatre centimes d'écart refusés (AC5) | borne fixe de 5 centimes ; règle d'arrondi ignorée |
| **[T2]** Une ligne de 10.00 à 8,1 % et trois à 0 %, TVA imprimée 0.77 : refusée ; facture toute à 0 %, TVA 0.01 : refusée (AC5) | compter toutes les lignes chiffrées ; un centime au moins |
| **[T2]** Douze lignes de 1.05 à 8,1 %, 1.08 et 13.68 : en `per_rate`, refus **par la TVA**, dont le message nomme `vatRounding` ; en `per_line`, aucun écart (AC5, AC6) | borne sans plafond, le refus accuse alors le total |
| **[T1]** Écart de 5 centimes, de −5, de 6 ; fraction de centime ; compte d'arrondi absent (AC6) | borne exclusive ; écart perdu ; signe inversé |
| Liste : `createdAsExternal` pour l'externe, absent d'une facture de Kesh, même avec son original | lire `pdf_origin` |
| Débiteur, reste dû, liste et avoir égaux au total de l'original après un écart (AC6) | figer l'arrondi de la société |
| Arrondi à 5 centimes et montant minimum réglés : sans effet. Une facture de 0.02 : validée. Lignes trop hautes pour le PDF de Kesh : validé (AC8) | garder chacun des trois contrôles |
| `PUT` qui écarte le total : `200`, écarts à la réponse, total de Kesh ; puis valider : refus, rien d'écrit (AC7, AC11) | ne comparer qu'à la création ; forcer le total affiché |
| Même écriture que Kesh, quatre régimes de TVA (AC9) | comparer `vatTotal` à la TVA de l'écriture, nulle en TDFN, au lieu de celle du pied |
| Exercice clos, période déposée : mêmes refus qu'une facture ordinaire (AC8) | contourner la garde de période quand `external` est présent |
| Date changée d'exercice : permis pour l'externe, refusé pour une facture de Kesh dévalidée (AC11) | lever la garde pour tout numéro |
| Dévalider, revalider : numéro, original, champs ; supprimer le brouillon, puis le recréer : `201` (AC7, AC12) | vider les champs à la dévalidation |
| **[P-4]** Valider sans original : avertissement ; avec : aucun. Par l'API, `pdfStatus` `missing`, puis `frozen` (AC8) | avertir toujours |
| Consultation, clé `read` : `403` ; `external` mal formé, un cas par règle, champ inconnu compris : `400` (AC13) | une règle ôtée |
| Sauvegarde puis restauration ; réimport d'une sauvegarde sans les colonnes ; le `CHECK` refuse un état partiel (`kesh-db`) | `CHECK` sans l'empreinte |

## Gates ciblés

La story touche une migration et des dépôts : tests ciblés, puis un nextest complet, joué une fois à l'assemblage de l'epic. Vitest et `lint-i18n-ownership` pour les textes.
`gate-ci` et l'E2E complet, à la clôture de l'epic.

## Captures

Aucune : pas de contrôle neuf ; les avertissements ont déjà leur bloc à l'écran.

## Limites

- Kesh ne lit pas l'original : il ne compare que les montants donnés par l'appelant.
- **Le refus à la saisie ne voit pas** : un format changé après coup pour la forme de numéros externes déjà saisis, un exercice renommé sous
  `{FY}`, un exercice pas encore créé dont le nom n'est pas l'année ou qui
  commence plus d'un an après la date de la facture, une course avec un changement de réglage. Kesh refuse alors de valider ses
  factures jusqu'à ce qu'un administrateur change le format ; le message nomme le numéro, rien n'est sauté en silence.
- Ses faux refus sont écrits plus haut ; le remède est le même, une fois.
- Deux numéros qui ne diffèrent que par la casse ou les accents sont le même pour la base : `409`.
- Une clé ne peut pas supprimer un brouillon : un administrateur le fait.
- Prix TTC non servis : l'appelant donne une ligne hors taxe par code et par compte, à quatre décimales.
- La référence de paiement est gardée et rendue ; elle ne sert à rien avant la 115-5.
- Un numéro très court (« 12 ») se crée comme un autre. La borne qui l'empêche de désigner un paiement est à la 115-5 : six lettres ou chiffres au moins.
- L'égalité de deux numéros suit la base : `œ` vaut `oe`, `ß` vaut `ss`, une espace insécable vaut une espace ; `æ`, `ø`, `ł` et `đ` restent distincts.
- `external` envoyé dans un `PUT /invoices/{id}` est ignoré, comme tout champ inconnu de cette route ; le guide le dit.

## Fichiers

`kesh-core` : `accounting/` (la comparaison), `invoice_format.rs`. `kesh-db` : la migration et ses compagnons, `entities/invoice.rs`,
`repositories/invoices.rs`, `repositories/credit_notes.rs`, `errors.rs`. `kesh-api` : `routes/invoices.rs`,
`routes/invoice_original_pdf.rs`, `services/factures.rs`, `exports/csv_tables.rs`, `errors.rs`.
`frontend/src/lib/features/invoices/invoice-warnings.ts`. Quatre catalogues, glossaire, guide de l'API, `facturation.tex`.

*Croisement* : la **80-2a** ajoute trois colonnes à `invoices` et crée des factures de loyer ; la **70-5** en crée depuis un modèle. Les deux
passent par la création sans `external`, qui ne change pas. Le second arrivé garde les deux côtés et recompte les inventaires.

**Pas de coupe entre créer et valider** : entre les deux, un brouillon externe se validerait avec les réglages de la société, donc avec un total faux.

## Dev Agent Record

Développée le 2026-12-27, sur `epic/115-base-tva`. Compilée et testée avec la 115-5, dont la branche contient celle-ci.

**Ce qui a tourné**
- **À `8973b63d8`** (tête de la 115-5) : fmt, clippy (workspace) verts ; tests ciblés des deux stories (`kesh-core`, `kesh-i18n`, `kesh-reconciliation` entiers, et les binaires
  touchés de `kesh-api` et `kesh-db`), 1879 sur 1880 ; Vitest, trois fichiers de gardes et d'avertissements, 84 sur 84.
- **L'échec**, `l_empreinte_d_une_demande_ne_change_pas`, venait du test : il envoyait un montant en nombre JSON, que l'API refuse partout. Corrigé, code inchangé ; à `ac8d57ac3`, vert.
- **Mutations**, à `ac8d57ac3` : 35 sur 35 rouges.
- `lint-i18n-ownership` vert à l'écriture des textes.
- Non lancés : le nextest complet (à l'assemblage de l'epic), `gate-ci` et l'E2E complet (à sa clôture). PDF des manuels non régénérés.

**Suites des LOW de revue**
- P1, L6 (numéro très court) : la borne est à la 115-5, `DESIGNATION_MIN_ALNUM`, avec ses tests.
- P2, L1 (`repli_de_la_base`) : `le_numero_se_compare_comme_la_base` compare chaque paire à la base elle-même ; aucun écart.

## Change Log

- **2026-12-26** — validation P1 complète de la 115-3 : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW, tous repris. Refus à la saisie d'un numéro de la suite de
  Kesh ; borne de TVA aux seules lignes taxées, cinq centimes au plus. La story est coupée : le message de doublon et `pdfStatus: missing` passent en
  115-3a.
- **2026-12-26** — validation P2 : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW, tous repris. Validation terminée.
- **2026-12-26** — ajout venu de la validation de la 115-4 (son M1) : `alreadyRecorded` au `200`. Contrat complété, rien d'autre ne change ; à
  relire avec la passe ciblée de la 115-4.
- **2026-12-26** — passe ciblée sur `alreadyRecorded` : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW, repris (l'envoi simultané). Les questions produit de l'epic
  s'appellent désormais P-1 à P-5 (avant : M1 à M5).
- **2026-12-26** — passe ciblée : 0 finding, validation terminée. Ajout demandé ensuite par la 115-4 (validation P3, M1) : `createdAsExternal` aux lignes de la liste.
  À relire avec elle.
- **2026-12-26** — T1 et T2 confirmées, sans changement de règle.
- **2026-12-26** — P-2 et P-4 décidées, sans changement de règle.
- **2026-12-26** — lignes citées remises à jour sur la base avec la TVA ; n'attend plus ni la TVA dans `main` ni la 115-2b. Aucune règle changée.
- **2026-12-27** — règle ajoutée, trouvée en relisant la 115-4 (validation P5, son M1) et vérifiée au code : sur un brouillon, le remplacement du PDF atteindrait
  `conserver_l_ancien`, qui exige l'écriture de vente et rendrait un `500`. Un PDF présent sur un brouillon ne se remplace donc pas. La demande disait `409` ; le code
  existant `INVOICE_NOT_VALIDATED` est un `400`, gardé.
- **2026-12-27** — code écrit ; revue de code, à la lecture : P1 0 CRITICAL, 0 HIGH, 0 MEDIUM, 7 LOW, repris (L6 à la 115-5) ; P2 0, 0, 0, 1 LOW, repris. Boucle terminée.
- **2026-12-27** — compilée et testée ; trois tests corrigés, aucun code de production : le champ `email` d'un utilisateur, neuf dans la base commune ; les colonnes d'une sauvegarde
  0.17.6, recomptées ; un montant envoyé en nombre JSON.
- **2026-12-27** — revues de code, à la lecture : P1 0 CRITICAL, 0 HIGH, 0 MEDIUM, 7 LOW, dont L1 à L5 et L7 corrigés en un lot ; P2 ciblée sur ce lot 0/0/0/1. Statut `review`,
  porté à la clôture de l'epic (115-6).
- **2026-12-28** — gates de fin d'epic verts à `abe01953f`, hors `s2302` (test de durée, rouge aussi sur la 0.30.0) et les sept de la KF-029 ; détail à la fiche 115-6. Statut `done`. *(Annoté le 2026-12-28 : `abe01953f` n'est pas au dépôt publié ; le code de la tête publiée `3da59808f` lui est identique.)*
