# Epic 115 — Les factures clients émises hors de Kesh

*Conception du 2026-12-26, avant kickoff ; numéro confirmé le 2026-12-26.* Branche `epic/115-factures-externes`, partie de
`epic/41-pieces` (`237b9adfc`).

**Source** : issue #1609 ; **#1713** s'y traite aussi. Le modèle de pièce est celui de l'Epic 41
(`epic-41-pieces-justificatives.md`, § *Ce que #1609 demandera de plus*).

**Type de release** : `b` — **deux migrations** (115-1 et 115-3b), colonnes ajoutées à `invoices`, non breaking,
`kesh_version_min_required` inchangé. Contrat de l'API : ajouts seulement.

Les références de code valent pour `237b9adfc`, sauf mention contraire. Rien n'a été exécuté.

## But

1. Garder dans Kesh le **PDF d'origine** d'une facture émise ailleurs, y compris pour une facture déjà comptabilisée.
2. **Enregistrer** une facture émise ailleurs, avec son numéro et son PDF, à l'écran et par l'API, avec l'écriture et la
   TVA justes.
3. Kesh **ne régénère ni ne modifie jamais** ce PDF.

Pour toute société qui facture avec un autre outil : boutique en ligne, logiciel de métier, ancien logiciel.

## La conception en bref

- **Pas de second type de facture.** Une facture externe est une facture de Kesh : brouillon, validation, règlement,
  rappels, avoir, rapports. L'écriture et la TVA sortent du même code que les autres, `validate_invoice`
  (`crates/kesh-db/src/repositories/invoices.rs:2664`). Elles sont donc justes dans les mêmes cas, et refusées dans les
  mêmes cas.
- **Le numéro d'origine est posé dès le brouillon.** La validation reprend déjà un numéro présent sans toucher au compteur
  (même fonction, étape 4) : c'est ce qui sert aux factures dévalidées.
- **Le PDF d'origine occupe les colonnes `pdf_*`**, que le téléchargement, le courriel, la sauvegarde et les justificatifs
  lisent déjà. Une colonne dit qu'il ne vient pas de Kesh.
- **Trois gestes, chacun rejouable** : créer le brouillon, joindre le PDF, valider. Pas de route « tout en un ».

### Colonnes ajoutées à `invoices`

| Colonne | Story | Type | Rôle |
|---|---|---|---|
| `pdf_origin` | 115-1 | `VARCHAR(8) NOT NULL DEFAULT 'kesh'`, `kesh` ou `external` | qui produit le PDF ; à `external`, Kesh n'en rend jamais |
| `external_request_sha256` | 115-3b | `CHAR(64) NULL` | non nul : la facture a été **créée** comme externe ; empreinte du contenu reçu |
| `external_total` | 115-3b | `DECIMAL(19,4) NULL` | total TVA comprise imprimé sur l'original |
| `external_vat_total` | 115-3b | `DECIMAL(19,4) NULL` | TVA imprimée sur l'original |
| `external_payment_reference` | 115-3b | `VARCHAR(140) NULL` | la référence de paiement de l'original |

Une contrainte lie l'empreinte et les deux totaux : tous nuls ou tous présents, et alors `pdf_origin = 'external'`.
Joindre un original à une facture numérotée par Kesh ne change que `pdf_origin` : ses autres règles restent celles de Kesh.

### Routes

| Route | Effet |
|---|---|
| `PUT /api/v1/invoices/{id}/original-pdf` | joint l'original (`multipart`, champ `file`) ; `?replace=true` pour remplacer |
| `POST /api/v1/invoices` | accepte un objet facultatif `external` : `{ number, totalInclVat, vatTotal, paymentReference?, vatRounding? }` |
| `POST /api/v1/invoices/{id}/validate` | inchangée ; ses contrôles tiennent compte de `external` |
| `GET /api/v1/invoices/{id}/pdf` | inchangée par défaut ; `?freeze=false` : lit un PDF déjà émis, sinon refuse sans rien figer |

Sans `external`, `POST /invoices` se comporte exactement comme aujourd'hui.

## Les règles, une par cas

| Cas | Règle | D'où elle vient |
|---|---|---|
| **Kesh et le PDF externe** | jamais rendu, ni au téléchargement, ni à l'envoi, ni par « Refiger », même si le fichier manque. Absent : `409 INVOICE_ORIGINAL_PDF_MISSING`. Perdu sur le disque : `410`, dont le message dit de restaurer ou de rejoindre le même fichier | demande de #1609 ; aujourd'hui `refreeze` rend un nouveau document (`routes/issued_invoice_pdf.rs`) |
| **Le fichier** | un PDF, reconnu à ses octets, 10 Mio au plus, gardé octet pour octet ; Kesh ne lit pas son contenu | Epic 41 |
| **Joindre** | facture validée ou annulée ; brouillon créé comme externe, à partir de la 115-3b. Refusé si Kesh l'a envoyée par courriel : `409 INVOICE_ORIGINAL_PDF_EMAILED` ; jugé par le geste `AttachDocument` des gels sur l'écriture de vente. Droits des pièces : Comptable, Administrateur, clé `read-write` | Epic 41 |
| **Même original rejoint** | `200`, rien n'est écrit | idempotence |
| **Autre PDF déjà présent** | `409 INVOICE_ORIGINAL_PDF_DIFFERENT` ; avec `replace=true`, jugé comme un effacement (`DeleteDocument`). L'ancien PDF devient une pièce de l'écriture de vente : conservé, retrouvable, sauvegardé ; les deux empreintes vont à l'audit. Refusé de même après un envoi par Kesh | Epic 41 ; P-1, décidée le 2026-12-26 |
| **Exercice clos** | joindre : permis. Remplacer, créer avec écriture : refusé | gels existants (`freezes.rs`, `verdict_of`) |
| **Décompte de TVA déposé** | joindre et remplacer : permis. Valider une facture codée datée de la période : `409 VAT_PERIOD_FILED`, comme toute facture | gels existants |
| **Verrou de période, gel complet** | la table de l'Epic 41, sans ajout | idem |
| **Numéro déjà pris** | unique par société, toutes factures confondues (`uq_invoices_number`). Même contenu : `200` avec la facture existante et `alreadyRecorded: true`. Contenu différent, ou facture numérotée par Kesh : `409 INVOICE_EXTERNAL_NUMBER_TAKEN` | base ; P-2, décidée le 2026-12-26 |
| **« Même contenu »** | l'empreinte de la **demande** normalisée, non l'état actuel de la facture : corriger ensuite le brouillon dans Kesh ne casse pas un rejeu | — |
| **Numérotation de Kesh** | une facture externe ne consomme aucun numéro. À la saisie, un numéro que le format en vigueur pourrait encore attribuer est refusé : `409 INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE`, qui dit quoi faire : un préfixe chez l'émetteur, ou un autre format dans Kesh (115-3b). Filet : si le compteur y arrive malgré tout, par exemple après un changement de format, la validation de la facture de Kesh est refusée et le message nomme le numéro (115-3a) ; rien n'est sauté en silence | `into_number_duplicate`, `errors.rs:3653` |
| **Date d'un brouillon externe** | peut changer d'exercice : son numéro n'appartient à aucune séquence de Kesh | exception à la garde de `update`, `invoices.rs:1639` |
| **Total** | recalculé par Kesh depuis les lignes et comparé à l'original. Écart de 5 centimes au plus, écart de TVA compris : porté par la ligne d'arrondi existante. Au-delà : `400 INVOICE_EXTERNAL_TOTAL_MISMATCH`, avec les deux montants. Jamais d'ajustement muet | T1, confirmée le 2026-12-26 |
| **TVA imprimée** | recalculée par Kesh avec la règle d'arrondi de l'original (`vatRounding`) et comparée. Un centime d'écart au plus par ligne taxée, cinq au plus : accepté, signalé, gardé (`external_vat_total`). Au-delà : `400 INVOICE_EXTERNAL_VAT_MISMATCH`, avec les deux montants, qui nomme `vatRounding` | T2, confirmée le 2026-12-26 ; § *La TVA imprimée* |
| **Arrondi à 5 centimes, montant minimum** | les réglages de la société ne s'appliquent pas : la facture est déjà émise | — |
| **Client** | désigné par l'appelant ; jamais créé ni deviné | règle du dépôt sur les appariements |
| **Dévalider** | garde le numéro **et** l'original ; mêmes empêchements qu'aujourd'hui. Le brouillon se corrige ensuite librement ; changer le client, la date ou un montant détache l'original, et la facture attend le bon avant tout envoi (115-1, AC7-bis) | aujourd'hui `pdf_*` repasse à `NULL` (`invoices.rs:2110`) |
| **Supprimer un brouillon externe** | permis, comme tout brouillon ; le numéro redevient libre, le fichier reste sur le disque | `invoices.rs:1798` |
| **Avoir** | un avoir de Kesh s'établit sur une facture externe comme sur une autre, avec le numéro et le PDF de Kesh. Enregistrer un avoir **émis ailleurs** est hors de l'epic | `repositories/credit_notes.rs:519` |
| **QR-facture** | Kesh n'en produit pas pour la facture. La référence de l'original se garde, pour reconnaître le paiement | — |
| **Paiement** | la référence du relevé égale à celle de l'original met cette facture en tête des propositions, parmi celles que le montant et les dates admettent ; le numéro d'une facture créée comme externe y compte en mot entier, de six caractères au moins (« Facture 2026-118 »). L'utilisateur valide, comme aujourd'hui | `kesh-reconciliation/src/matching.rs:86` rend `0` pour toute QRR qui n'est pas de Kesh |
| **Rappels** | inchangés : un rappel est un document de Kesh, avec la QR de Kesh sur son compte principal. Il cite le numéro d'origine | `invoice_pdf_service::render_document` |
| **Courriel** | envoie l'original ; sans original, refusé | `invoice_email.rs:884` |
| **Lecture dans les Rapports** | la visionneuse lit avec `freeze=false` : consulter ne fige plus rien (#1713). Non figée : `409 INVOICE_PDF_NOT_FROZEN`, code existant | — |
| **Lignes** | une ligne par code TVA et compte de produit suffit ; prix **hors taxe**, comme toute facture de Kesh | prix TTC non servis (`accounting/pied.rs`, `TypeNonServi`) ; question T3 |
| **Monnaie** | celle des factures de Kesh ; aucune autre n'est ajoutée | — |

### Le cas d'une année déjà comptabilisée

- **La facture existe dans Kesh** : on lui joint son original (115-1, 115-2b). Aucune écriture ne bouge.
- **Seule l'écriture existe** (vente saisie ou importée) : le PDF se joint **à l'écriture**, par l'Epic 41. Rien à ajouter.
- **Ni l'une ni l'autre** : on crée la facture externe (115-3b), si l'exercice et la période sont ouverts.

Le modèle prévoyait aussi une facture reliée à une **écriture désignée**. La proposition est de ne pas la livrer ici
(P-3, décidée le 2026-12-26).

## Découpage

**Huit stories, solde comprise : au-delà des six d'un epic de correction.** C'est un epic de **fonctionnalité nouvelle**, qui peut les dépasser à condition
de le dire. Six étaient prévues ; deux ont été coupées pour rester courtes. La 115-2, parce que sa page facture croise la TVA et le reste non. La 115-3,
parce que deux de ses gestes sont utiles avant elle. Le contenu de l'epic n'a pas grandi. 115-1 et 115-2a rendent service seules.

| Story | Contenu | Dépend de l'Epic 41 | Dépend de la TVA (Epics 86, 87) | Départ |
|---|---|---|---|---|
| **115-1** Le PDF d'origine | migration de `pdf_origin` ; route `original-pdf` ; joindre, remplacer, gels, audit ; aucun rendu ni refigeage d'un externe ; la dévalidation garde l'original | oui : 41-1 à 41-4a, réunies | non ; `unvalidate` touché aux mêmes environs, fusion simple attendue | **dès maintenant sur `epic/41-pieces`** |
| **115-2a** Lire sans figer | `freeze=false` (#1713) ; la visionneuse des Rapports et du bloc des pièces l'emploie | oui : 41-5, pour la visionneuse | non | après 115-1 et 41-5 |
| **115-2b** La page facture | joindre, remplacer, « PDF d'origine » ou « Original manquant », aussi après une correction ; avertissement sur un brouillon | par le client des pièces de 41-5 | **oui** : 145 lignes de la page | après 115-1, en parallèle avec 115-3b |
| **115-3a** Numéro en double nommé, original manquant | le message de doublon nomme le numéro ; `pdfStatus: missing` et sa phrase dans la visionneuse | oui : 41-5, par 115-2a | non | après 115-1 et 115-2a |
| **115-3b** Créer et valider par l'API | migration des quatre colonnes `external_*` ; objet `external` ; numéro, empreinte, `200` et `409` ; refus d'un numéro de la suite de Kesh ; contrôle du total et de la TVA ; validation ; guide de l'API | par 115-1 | **oui** : `validate_invoice`, `create`, les codes | après 115-1 et 115-3a, en parallèle avec 115-2b |
| **115-4** Créer à l'écran | « Facture émise ailleurs » dans le formulaire : numéro, totaux, arrondi, référence, PDF ; joindre l'original à un brouillon externe depuis sa page | par 115-2b | oui, par 115-3b | après 115-2b et 115-3b |
| **115-5** Reconnaître le paiement | la référence de l'original classe les propositions de rapprochement ; l'utilisateur valide toujours | non | oui, par 115-3b | après 115-3b |
| **115-6** Solde | dette de l'epic (3 issues au plus), recette de montée, manuel relu en entier, notes de version | — | — | en dernier |

- **Base** : `epic/115-base-tva` réunit les pièces (41) et la TVA (#2289 est la PR qui suit #2269). L'epic n'attend plus l'entrée de la TVA dans `main`. Les
  115-1, 115-2a et 115-3a, développées, y entrent d'abord.
- **Ordre** : 115-1, 115-2a, 115-3a ; puis **115-2b (écran) et 115-3b (serveur) en parallèle** ; puis **115-4 (écran) et 115-5 (serveur) en parallèle** ; 115-6.
  La 115-5 ne demande que la 115-3b. Fichiers communs des paires : les quatre catalogues, `facturation.tex` (115-2b et 115-3b) et les totaux des gardes, à recompter.
- **Si l'échéance presse** : 115-1 à 115-3b forment une livraison complète pour qui passe par l'API ; 115-4 et 115-5
  sortent sans rien défaire, puis la solde.
- Chaque story porte ses textes (quatre langues), sa section de manuel et ses tests ; 115-2a, 115-2b, 115-3a et 115-4 livrent leurs
  captures d'écran.

### Les tests de collision de numéro (115-3b)

Un test par cas, chacun avec sa mutation dans la fiche.

| Cas | Attendu |
|---|---|
| Le numéro envoyé est déjà celui d'une facture de Kesh | `409 INVOICE_EXTERNAL_NUMBER_TAKEN` ; rien n'est créé |
| Le même envoi est répété, l'un après l'autre puis en même temps | `200` avec la facture existante ; **une** seule facture |
| Le numéro envoyé est au rang suivant de Kesh, ou plus loin | `409 INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE`, numéro et format nommés ; rien n'est créé |
| Le numéro envoyé a la forme de Kesh, à un rang déjà dépassé et libre | accepté |
| Le format change **après** la saisie et la suite de Kesh arrive sur un numéro externe | validation refusée par le code existant, dont le message nomme désormais le numéro ; le compteur ne bouge pas |
| Une facture externe est créée et validée entre deux factures de Kesh | la suite de Kesh n'est pas consommée : la seconde prend le numéro qui suit la première |

## Migrations

Deux, chacune dans la story qui s'en sert :

Leurs horodatages sont **provisoires** : ils se posent après la coupure de la 0.30.0 (estimée du 15 au 18 janvier 2027) et après la dernière migration de `main`.

- **115-1**, `20270110000001_invoice_external.sql` : `pdf_origin` et son `CHECK`.
- **115-3b**, `20270111000001_invoice_external_fields.sql` : les quatre colonnes `external_*` et leur contrainte. Leur forme
  est fixée par P-2, T1 et T2, décidées le 2026-12-26.

- Non breaking (P1 à P3) : colonnes nullables ou avec défaut, DDL seul, aucune donnée écrite (P7 sans objet).
- Une sauvegarde antérieure se réimporte : le défaut `kesh` et les `NULL` y sont exacts.
- `pdf_language` reste exigée par `chk_invoices_frozen_pdf` : elle reçoit la langue du client, comme aujourd'hui, et le
  guide dit qu'elle n'est pas lue dans le PDF.
- **Ordre** : datées après la release du 7 janvier, donc après l'Epic 41 (`20261225000001`), la TVA, les loyers et la 80-2a, qui
  ajoute aussi trois colonnes à `invoices`. À recontrôler à l'intégration.
- À mettre à jour avec chacune : `migrations.sha384`, `test-schema/`, `docs/migrations-idempotence-audit.md` (totaux
  recomptés) et les sites positionnels (P6).

## Fichiers communs

Mesuré le 2026-12-26 contre `epic/41-pieces`. « TVA » : `epic/tva-tdfn-et-recu` (`716a63bb6`). « 114 » : `origin/main`
(`a18bbb494`), entré depuis.

| Fichier ou module | Stories | TVA | 114 |
|---|---|---|---|
| `kesh-db/src/repositories/invoices.rs` | 115-1 (`unvalidate`, gel du PDF), 115-3b (création, `update`, validation) | **oui**, 149 lignes, surtout la validation | — |
| table `invoices` et `repositories/invoices.rs`, **hors TVA** : la **80-2a** (release du 7 janvier) y ajoute trois colonnes, bail, période et unicité ; la **70-5** crée des factures depuis un modèle | 115-1, 115-3b | — | — |
| `kesh-db/src/entities/invoice.rs` | 115-1, 115-3b | — | — |
| `kesh-api/src/routes/issued_invoice_pdf.rs`, `invoice_pdf.rs`, `invoice_email.rs` | 115-1, 115-2a | — | — |
| `kesh-api/src/routes/invoices.rs` | 115-1 (réponse), 115-3b | oui, 55 lignes | — |
| `kesh-api/src/services/factures.rs` (projection MCP exhaustive) | 115-1, 115-3b | oui, 28 lignes | — |
| `kesh-api/src/exports/csv_tables.rs` (une colonne, puis quatre) | 115-1, 115-3b | **oui**, 405 lignes | — |
| `lib.rs`, `errors.rs`, `audit_labels.rs`, `tests/audit_route_registry.rs` | 115-1, 115-3a (`errors.rs`), 115-3b | **oui** | `errors.rs`, 7 lignes |
| `migrations/`, `migrations.sha384`, `test-schema/`, audit des migrations | 115-1, 115-3b | **oui** | — |
| `kesh-report/src/documents.rs` (`PdfStatus`) | 115-3a | — | — |
| `kesh-reconciliation/src/matching.rs` | 115-5 | — | — |
| `frontend/.../invoices/[id]/+page.svelte` | 115-2b | **oui**, 145 lignes | oui, 35 lignes, et ses tests |
| `frontend/.../components/invoices/InvoiceForm.svelte` | 115-4 | oui, 12 lignes | — |
| `frontend/src/lib/features/invoices/`, `features/reports/` | 115-2a, 115-2b, 115-3a, 115-4 | la première | — |
| `docs/api-external.md` | 115-1, 115-2a, 115-3a, 115-3b | **oui**, 1 390 lignes | oui |
| catalogues, `i18n-keys.test.ts`, manuels `.tex` | toutes | **oui** | oui |

Avec l'Epic 41 encore ouvert, 41-5 et 41-6 touchent `features/reports/`, le guide et les catalogues : 115-1 n'y écrit que
ce que sa route exige.

## Risques

| Risque | Parade |
|---|---|
| Kesh sert un PDF recomposé à la place de l'original (**P1**) | un seul point de passage, `issued_invoice_pdf` ; test de chaque entrée : téléchargement, envoi, refigeage, deux essais concurrents |
| L'original perdu à la dévalidation (**P1**) | test dévalider puis revalider, mêmes octets |
| Livres différents de la facture remise au client (**P1**) | total et TVA exigés et comparés ; refus au-delà de 5 centimes sur le total ; sur la TVA, d'un centime par ligne taxée, cinq au plus |
| Facture créée deux fois par un rejeu (**P1**) | numéro unique et empreinte ; test de deux créations concurrentes |
| La validation change pour les factures ordinaires | tests existants verts **sans modification** ; aucune branche neuve hors `external` |
| Sauvegardes plus lourdes | mesure de 41-6 ; avertissement existant |

## Questions

### Produit — pour le mainteneur

**Les cinq sont décidées le 2026-12-26**, comme recommandé ; ce que le mainteneur ajoute est en gras. « P-1 » à « P-5 » sont des questions, à ne pas confondre avec « P1 » (priorité d'un défaut, règle de migration ou passe de revue).

| | Question | Recommandation |
|---|---|---|
| **P-1** (« M1 » dans la fiche 115-1) | Kesh a déjà figé **son** PDF sur une facture en réalité émise ailleurs (un téléchargement suffit). Peut-on le remplacer par l'original ? | **Oui**, si Kesh ne l'a jamais envoyée par courriel, avec confirmation et audit. Comme un effacement, c'est refusé sous exercice clos : il faut le rouvrir. Sans ce geste, une facture déjà téléchargée depuis Kesh ne peut pas recevoir son original, et un original devenu faux après une correction ne se change plus. **Ajout : le PDF remplacé est conservé, retrouvable, et suit la sauvegarde et l'import** ; il devient une pièce de l'écriture (115-1, amendement ; lieu proposé, à confirmer) |
| **P-2** | Le modèle prévoyait un identifiant externe distinct du numéro. Le **numéro** de facture peut-il en tenir lieu ? | **Oui** : il est déjà unique par société, et l'appelant a une chose de moins à gérer. Deux outils aux mêmes numéros reçoivent un `409` et doivent les distinguer par un préfixe |
| **P-3** | Facture reliée à une **écriture désignée** : la reporter ? | **Oui**. Joindre le PDF à l'écriture couvre la preuve. Relier une facture demanderait des règles propres pour la dévalidation, qui supprime l'écriture, pour la TVA et pour l'avoir. À ouvrir en issue si le suivi du paiement de telles ventes est voulu. **Le manuel dit qu'elle ne figure alors ni dans la liste des factures, ni dans leur suivi de paiement** (115-4) |
| **P-4** | Valider une facture externe **sans** son PDF ? | **Permettre, avec un avertissement** à la validation et « Original manquant » sur la fiche. Refuser bloquerait l'écriture pour une pièce qui peut arriver plus tard. **Le PDF s'ajoute après la validation** |
| **P-5** | Numéro 115 et rang dans les releases | La release qui suit la 0.30.0 ; 115-1 à 115-3b d'abord. **Numéro 115 confirmé ; même release que l'Epic 41 ; les deux migrations se datent après la coupure de la 0.30.0** |

### TVA — pour la partie TVA

| | Question | Recommandation |
|---|---|---|
| **T1**, confirmée le 2026-12-26 | L'écart de total de 5 centimes au plus va-t-il au compte de différences d'arrondi, **sans** TVA ? | **Oui**, comme l'arrondi à 5 centimes de Kesh : l'effet sur l'impôt reste sous un demi-centime par facture. Sans compte d'arrondi réglé, refus existant. Examen ci-dessous |
| **T2**, confirmée le 2026-12-26 | La TVA imprimée diffère d'un centime ou deux de celle que Kesh recalcule. L'impôt imprimé fait-il foi, ou Kesh recalcule-t-il et signale-t-il ? | **Kesh recalcule** avec la règle d'arrondi de l'original, signale l'écart, et **refuse au-delà d'un centime par ligne taxée, cinq au plus**. Un impôt imprimé vraiment trop élevé, dû selon l'art. 27 al. 2, n'entre donc jamais dans les livres sans être vu. Examen ci-dessous |
| **T3**, confirmée le 2026-12-26 | L'outil d'origine calcule souvent depuis des prix **TTC**, que Kesh ne sert pas encore. Suffit-il d'accepter une ligne hors taxe par code ? | **Oui** pour cet epic : prix à quatre décimales, et les totaux sont contrôlés |
| **T4**, confirmée le 2026-12-26 | Kesh ne lit pas l'original : il ne vérifie ni ses mentions ni le numéro TVA imprimé. Suffit-il de l'écrire au manuel ? | **Oui** |

### La TVA imprimée — l'examen de T2 et T1

**Les textes** (LTVA, RS 641.20, état au 1er janvier 2025 ; info TVA 16 de l'AFC, ch. 2.5, publié le 5 janvier 2024 ;
info TVA 15, ch. 1.4, lues en allemand) :

- **Art. 27 al. 1** : qui n'est pas inscrit au registre, ou recourt à la procédure de déclaration, ne fait pas figurer
  l'impôt sur ses factures.
- **Art. 27 al. 2** : qui fait figurer l'impôt sans en avoir le droit, ou un taux ou un montant **trop élevé**, en est
  redevable, sauf s'il corrige la facture (al. 4) ou rend crédible que la Confédération n'a subi aucun préjudice. L'AFC le
  dit dans les mêmes termes, et cite le cas du destinataire qui n'a pas déduit l'impôt.
- **Un montant trop bas** n'est pas visé : l'impôt se calcule sur la contre-prestation effective (art. 24 al. 1), et le
  décompte applique le taux au total des contre-prestations (info TVA 15, ch. 1.4).
- **L'arrondi** : aucune règle trouvée dans la LTVA, l'OTVA ni ces chapitres. Rien ne dit si un centime d'arrondi est un
  montant « trop élevé ».

**Exemple.** Trois lignes de 10.10 hors taxe à 8,1 %. L'impôt exact est 30.30 × 8,1 % = 2.4543.

| | TVA imprimée | Total |
|---|---|---|
| L'original arrondit **par ligne** : 3 × 0.82 | 2.46 | 32.76 |
| Le même calcul **par taux** | 2.45 | 32.75 |

Avec le bon `vatRounding`, Kesh retrouve l'original au centime : il n'y a **plus d'écart**. C'est le cas ordinaire. L'écart
ne reste que si l'outil d'origine suit une autre règle, par exemple s'il part de prix TTC (T3).

**Le décompte ne départage pas les deux règles.** Kesh déclare base × taux, soit 2.4543 ici, quel que soit le montant
passé au compte de TVA. Cet écart d'arrondi entre facture et décompte existe déjà pour les factures que Kesh émet.

| | A. L'impôt imprimé fait foi, dans une tolérance | B. Kesh recalcule et signale |
|---|---|---|
| **Livres** | TVA due = 2.46 | TVA due = 2.45 si le mauvais arrondi est donné ; 0.01 à l'arrondi |
| **Validation** | l'impôt par taux devient une **donnée** : il en faut un montant imprimé par taux, et chaque calcul de total (validation, règlement, reste dû, liste, courriel, échéancier) doit le connaître, en Rust et en SQL | aucun calcul changé : deux comparaisons et la ligne d'arrondi existante |
| **Décompte** | inchangé ; la concordance montre 2.46 contre 2.4543 | inchangé ; la concordance montre 2.45 contre 2.4543 |
| **Avoir** | il recalcule l'impôt de la vente et refuse s'il ne le retrouve pas (`SALE_VAT_NOT_FOUND`) : à changer aussi | rien : il reprend l'écriture de vente |
| **Impôt imprimé trop élevé** | comptabilisé dans la tolérance, mais **pas déclaré** pour autant | signalé dans la tolérance, refusé au-delà |

**Conclusion : B, avec une borne serrée.** A coûte bien plus sans changer ce qui est déclaré. La borne est un centime par
ligne taxée, cinq au plus, et non 5 centimes par facture : sur une ligne de 10.00, 0.81 à 8,1 % et 0.77 à 7,7 % ne diffèrent que de
4 centimes, et un taux faux passerait. Reste à confirmer : que les centimes signalés n'ont pas à être déclarés en plus.

**T1, le même examen.** L'original compte 99.97 hors taxe à 8,1 %, soit 8.10 de TVA et 108.07 ; il imprime 108.05, arrondi à 5 centimes.

| | Écart dans la contre-prestation | Écart au compte d'arrondi, sans TVA |
|---|---|---|
| **Écriture** | débiteur 108.05 ; vente 99.95 ; TVA 8.10 | débiteur 108.05 ; vente 99.97 ; TVA 8.10 ; arrondi 0.02 au débit |
| **Impôt déclaré** | 108.05 / 1.081 × 8,1 % = 8.0963 | 99.97 × 8,1 % = 8.0976 |
| **Validation** | changer le montant d'une ligne, donc la facture reçue | rien : la ligne d'arrondi existe |
| **Décompte** | base différente des lignes | rien |
| **Avoir** | à adapter | rien : il reprend déjà l'arrondi |

À la lettre de l'art. 24 al. 1, l'écart fait partie de la contre-prestation. Son effet est au plus de
0.05 × 8,1 / 108,1 = 0,4 centime d'impôt par facture, dans un sens ou dans l'autre. **Conclusion : le compte d'arrondi**, comme
pour les factures de Kesh.

## Décidé sans question

Une règle existante tranche : droits, taille, gels et audit des pièces (Epic 41) ; période de TVA déposée et exercice clos
à la création ; codes TVA, TDFN et contre-prestations reçues, hérités de la validation ; client jamais créé d'office ; un
avoir par facture ; rien d'exposé en écriture au serveur MCP.

## Hors de l'epic

Écriture désignée (P-3) ; avoirs émis ailleurs ; import par lot ou par fichier ; lecture du PDF (OCR, QR) ; commandes et
stocks ; prix TTC ; autres monnaies ; purge des fichiers.

## Non vérifié

- L'état des issues #1609 et #1713 sur GitHub, et l'objectif d'issues, à compter au kickoff.
- Que `VARCHAR(140)` convienne à toutes les références de paiement.
- Les conflits réels avec la branche de la TVA : comptés en lignes, aucune fusion d'essai.
- La LTVA est lue dans son état au 1er janvier 2025 ; aucune version plus récente n'a pu être ouverte. L'AFC est lue aux
  chapitres cités, non en entier.

## Notes de version

*Assemblées par 115-6 depuis les fiches de l'epic, pour la release qui le porte.* Type de release : `b`. À joindre à la reprise de
`main` : la TVA et l'Epic 41, sur lesquels cet epic est bâti, sortent en 0.32.0 avec leurs propres notes.

⚠️ **Deux migrations** (`20270110000001_invoice_external`, `20270111000001_invoice_external_fields` : cinq colonnes ajoutées aux
factures ; aucune ligne existante réécrite ; `kesh_version_min_required` inchangé). **Avant la mise à jour, la sauvegarde complète
est obligatoire** : la base, un `.keshbackup` **et** le dossier des documents. Le retour à la version précédente passe par elle, et
ce qui a été saisi depuis est alors perdu.

⚠️ **Pour les intégrations, sous `/api/v1`** — des ajouts seulement, à admettre par un client qui refuse l'inconnu :

- Une facture porte `pdfOrigin` (`kesh` ou `external`) et, si elle a été émise ailleurs, l'objet `external` ; la liste, `createdAsExternal`.
- `pdfStatus`, parmi les justificatifs d'une écriture, peut valoir `missing` : l'original d'une facture émise ailleurs n'est pas joint.
- Un numéro déjà attribué est rendu dans `details.number` du refus.
- L'archive CSV gagne cinq colonnes, en fin de ligne de `invoices.csv`.

### Ajouté

- **Enregistrer une facture émise ailleurs** ([#1609](https://github.com/guycorbaz/kesh/issues/1609)) — dans *Nouvelle facture*, la
  case *Facture émise ailleurs* : le numéro, les montants et le PDF de l'original. Kesh passe l'écriture et la TVA, compare
  l'original avec son propre calcul et refuse un écart trop grand. Le nom du PDF peut proposer le numéro et le total. Une même facture
  envoyée deux fois n'est jamais créée deux fois.
- **Le PDF d'origine** — il se joint à la facture depuis sa page ; Kesh le garde, le sert et l'envoie tel quel, et ne produit plus le
  sien. Remplacer un PDF garde l'ancien parmi les pièces de l'écriture. Changer le client, la date ou un montant détache
  l'original : la page le dit, et la facture ne part pas par e-mail sans lui.
- **Le paiement se reconnaît** — au rapprochement, une facture émise ailleurs est proposée quand le paiement cite sa référence ou son
  numéro, motif libre compris, même si le numéro y figure sans le nom du client ou du produit. Kesh propose, vous acceptez.
- **API** — `external` à `POST /invoices`, `PUT /invoices/{id}/original-pdf`, et `GET /invoices/{id}/pdf?freeze=false`, qui lit un PDF
  sans figer la facture.

### Corrigé

- **Ouvrir les justificatifs d'une écriture** ne fige plus une facture
  ([#1713](https://github.com/guycorbaz/kesh/issues/1713)).
- **Un numéro déjà attribué** est nommé dans le refus de valider une facture ou de créer un avoir.
- **L'écriture d'une transition de TVA** (art. 106 OTVA) montre la facture concernée parmi ses justificatifs.

### Limites

- Kesh ne lit pas le contenu du PDF et ne le compare pas aux montants saisis.
- Le numéro et les montants de l'original ne se corrigent pas : un administrateur supprime le brouillon, puis on le saisit de nouveau.
- Les lignes se saisissent hors taxe, en CHF ; les avoirs émis ailleurs ne sont pas pris en charge.
- Un paiement partiel, ou qui règle plusieurs factures, n'est pas proposé par sa référence.
