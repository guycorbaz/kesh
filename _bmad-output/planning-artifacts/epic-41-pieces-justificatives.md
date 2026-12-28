# Epic 41 — Les pièces justificatives des écritures

*Conception du 2026-12-25, avant kickoff ; **version 4** du même jour : les décisions du mainteneur sur toutes les questions
posées, complétée après sa relecture.* Branche `epic/41-pieces-justificatives`. **Version acceptée par le mainteneur** : 41-2
commence ; 41-1 commence quand il a reçu ses critères 1 et 3 récrits (AC1 et AC6 de la fiche). Le modèle servira aussi à l'epic suivant (factures
clients émises hors de Kesh, #1609).

**Source** : issue #235 (P2, à livrer avant la clôture de l'exercice 2026) ; art. 957a et 958f CO ; Olico.

**Type de release** : `b` — **une migration** (une table neuve, DDL seul, non breaking,
`kesh_version_min_required` inchangé). Contrat de l'API : ajouts seulement, prouvés route par route plus bas.

Toutes les références de code valent pour `main` au commit `f2859c9e2` ; rien n'a été exécuté.

## But

1. Joindre un ou plusieurs documents, **de n'importe quel type**, à **n'importe quelle écriture**, à l'écran et par
   l'API ; les retrouver, et voir sur place les PDF et les images. L'usage visé est la comptabilité sans papier.
2. Poser le modèle que l'epic de #1609 reprendra pour garder le PDF d'origine d'une facture externe.

---

## Le modèle de pièce commun

*Section autonome, version 4 du 2026-12-25.*

### En bref

Une **pièce** est un fichier nommé par son contenu, plus une ligne en base qui dit à quelle écriture il se rattache.
On ajoute **une table** pour les écritures, sans déplacer l'existant.

- **Joindre** est permis, sauf sous gel complet d'un compte. **Effacer** l'est tant que les livres ne sont pas arrêtés. Les
  deux sont jugés par le moteur des gels, comme tout geste sur une écriture.
- **Exercice clos : aucune pièce ne s'efface**, jointe avant ou après la clôture. Si l'exercice est rouvert, elle
  redevient effaçable.
- **Effacer retire la ligne et laisse le fichier sur le disque.** Kesh ne supprime toujours aucun fichier.
- Une pièce dont l'écriture disparaît devient **à rattacher**, et garde le souvenir de son écriture.

### Ce qui existe déjà

| Élément | Ce qu'il fait | Référence |
|---|---|---|
| Union des justificatifs | Six branches déduites des factures, avoirs, factures fournisseur et décomptes de TVA. Aucune table de pièces jointes. | `crates/kesh-report/src/documents.rs:191-271` |
| Genres et état du PDF | `invoice`, `creditNote`, `supplierDocument`, `vatReturnDocument` (codes 0 à 3) ; `pdfStatus`, énumération ouverte | `documents.rs:65-139` |
| `hasDocuments` | Vrai si l'union rend au moins une ligne ; au journal et au grand livre, en JSON | `documents.rs:296` ; appels : `journal_report.rs:208`, `general_ledger.rs:957` |
| Liste d'une écriture | `GET /api/v1/journal-entries/{id}/documents`, tout rôle, clés en lecture comprises ; aucun outil MCP | `crates/kesh-api/src/lib.rs:1527` ; `routes/journal_entries.rs:786-798` ; `services/ecritures.rs:61-68` |
| Visionneuse | Un bouton par écriture, une liste s'il y a plusieurs pièces, l'aperçu ; elle choisit la route de lecture d'après `kind` | `frontend/src/lib/features/reports/EntryDocuments.svelte`, `EntryDocumentsViewer.svelte`, `entry-documents.ts:55-190` |
| Aperçu | PNG et JPEG en `<img>` (l. 107-113), PDF en `<iframe>` (l. 114-120), **repli : un lien « Télécharger »** pour tout autre type (l. 121-129) | `frontend/src/lib/features/imported-supplier-invoices/DocumentPreview.svelte` |
| Page d'une écriture | N'affiche que le document de la facture fournisseur, et les justificatifs d'une écriture de décompte | `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte:900-960` |
| Stockage | Un dossier, fichiers `<sha256>.<ext>`, trois écrivains tenus par un inventaire clos ; aucun fichier n'y est jamais effacé | `crates/kesh-api/src/document_storage.rs:345-375, 933-985` |
| Sauvegarde | Emporte les fichiers que **trois** colonnes référencent ; la liste est écrite **deux fois** | `crates/kesh-db/src/backup.rs:736-781` ; `crates/kesh-api/src/admin_backup/import.rs:119-149` |

Deux manques constatés en lisant, repris par la story zéro : `store_document` ne synchronise pas le **dossier**, alors
que l'import le fait (`admin_backup/import.rs:514-522`) ; le document d'une facture fournisseur est servi **sans
`nosniff`** (`routes/imported_supplier_invoices.rs:760-788`), au contraire des pièces de TVA
(`routes/vat_return_documents.rs:522`).

### Table

`journal_entry_documents` :

| Colonne | Type | Pourquoi elle est là |
|---|---|---|
| `id` | `BIGINT` | clé |
| `company_id` | `BIGINT` | une pièce à rattacher n'a plus d'écriture d'où déduire sa société |
| `journal_entry_id` | `BIGINT NULL` | l'écriture ; `NULL` : à rattacher |
| `storage_path` | `VARCHAR(512)` | le fichier, `<sha256>.<ext>` |
| `sha256` | `CHAR(64)` | contrôle à la lecture, à la sauvegarde et à la restauration |
| `original_filename` | `VARCHAR(255)` | nom et extension rendus au téléchargement |
| `size_bytes` | `BIGINT` | affichée ; volume des sauvegardes |
| `uploaded_at`, `uploaded_by` | `DATETIME(3)`, `BIGINT` | quand la preuve est entrée, et par qui |
| `former_entry_number`, `former_entry_date`, `former_entry_description` | `BIGINT`, `DATE`, `VARCHAR(500)`, tous `NULL` | l'écriture disparue : le contexte du bandeau |

- `UNIQUE (journal_entry_id, sha256)` ; clés étrangères `RESTRICT` vers la société et l'utilisateur, et
  **`ON DELETE SET NULL`** vers l'écriture.
- `CHECK` : empreinte `BINARY sha256 REGEXP '^[0-9a-f]{64}$'`, comme pour les pièces de TVA
  (`20261211000001_vat_returns.sql:204`) : sans `BINARY`, la collation laisserait passer des majuscules ; taille
  positive ; nom et chemin non vides.
- L'exercice n'est pas une colonne : c'est celui de l'écriture, et, pour une pièce à rattacher, celui que couvre
  `former_entry_date`. Rien ne peut donc diverger. Aucune colonne ne dit si la pièce est arrivée après une clôture.

### Tout type de document

**Aucune liste blanche.** Seul un fichier vide est refusé (`document_storage.rs:372-377`).

| Contenu, **reconnu à ses octets** | Stocké sous | Servi comme | Aperçu |
|---|---|---|---|
| PDF | `.pdf` | `application/pdf` | oui |
| PNG, JPEG | `.png`, `.jpg` | `image/png`, `image/jpeg` | oui |
| tout le reste, HTML, SVG et XML compris | **`.bin`** | `application/octet-stream` | non : lien « Télécharger » |

- `.bin` passe déjà les contrôles de nom de la sauvegarde (`admin_backup/export.rs:177-184`) et du stockage
  (`document_storage.rs:330-343`) : rien à assouplir.
- Le type se lit par `detect_signature` (`document_storage.rs:140`), non par `detect_content_kind`, qui reconnaît
  aussi le XML.
- Le nom d'origine est nettoyé **en gardant l'extension** ; la troncature actuelle coupe la fin
  (`routes/provider_imports.rs:883-889`).
- Limite assumée : Kesh n'inspecte ni macros, ni archives, ni virus. Il rend le fichier tel quel.

**Rien ne s'exécute dans l'origine de Kesh.** Toute pièce part avec `Content-Disposition: attachment` et
`X-Content-Type-Options: nosniff`. Ce que fait le lecteur PDF du navigateur s'éprouve : c'est le premier critère de la
première story.

### Bornes de volume

| Borne | Valeur | Refus |
|---|---|---|
| Taille d'un fichier | 10 Mio, comme les pièces de TVA (`routes/vat_return_documents.rs:69`) | `413` |
| Fichiers par requête | un | `400` |
| Pièces par écriture | **50**, comptées sous le verrou de l'écriture | `409` |

Pas de borne sur le total : elle refuserait une preuve à un moment arbitraire. Le total pèse sur les sauvegardes, voir
plus bas.

### Joindre et effacer, dans le moteur des gels

`verdict_of` est la seule table qui décide d'un gel (`crates/kesh-core/src/accounting/freezes.rs:351-408`). On y
ajoute **deux gestes** à l'énumération `Gesture` (l. 162-173) : `AttachDocument` et `DeleteDocument`.

| Gel | Joindre | Effacer |
|---|---|---|
| exercice clos | permis | **refusé** |
| exercice postérieur clos | permis | **refusé** |
| écriture comptée par un décompte déposé | permis | permis |
| période de TVA déposée | permis | permis |
| gel complet d'un compte | **refusé** | **refusé** |
| verrou de période | permis | **refusé** |
| gel des montants d'un compte | permis | permis |

Toutes les cases sont décidées par le mainteneur. Aucune ne demande d'accusé.

- **Joindre sous exercice clos ou verrou** : une pièce s'ajoute et ne change rien aux livres. Une pièce jointe là par
  erreur ne s'efface qu'une fois l'exercice rouvert, ou le verrou reculé.
- **Joindre sous gel complet** : ce gel met l'écriture en lecture seule. Pour joindre, un administrateur le lève.
- **Exercice postérieur clos** : cas presque inaccessible, la clôture exigeant que les exercices antérieurs soient clos
  (`repositories/fiscal_years.rs:1535-1541`).

Ce que cela change dans le code :

- Le `match` a une ligne générale, `(Gel::AccountFrozenFull { .. }, _) => Refuse`, et une autre pour le gel des
  montants : elles couvrent déjà les deux gestes comme voulu. Le compilateur exige les autres cases.
- `EditPermission` (l. 413-475) reçoit deux champs ; `editPermission` du détail d'une écriture reçoit donc
  `attachDocument` et `deleteDocument`. L'écran y lit ce qu'il offre, et la cause d'un refus.
- Les faits se lisent par les fonctions existantes : `lock_entries_and_lines_in_tx` et `entry_gel_facts_in_tx`
  (`repositories/project_reassignment.rs:164, 442`), puis `gels_from_facts` et `writer_refusal`. **Aucune règle de gel
  n'est écrite ailleurs.**
- Un refus rend `409 JOURNAL_ENTRY_DOCUMENT_FROZEN` avec la cause dans `details`, de la forme de `editPermission`. Les
  messages existants parlent d'écritures « ajoutées ou modifiées » : ils ne conviennent pas ici.

**Une pièce à rattacher n'a pas d'écriture, donc pas de gel** : elle s'efface toujours, même si `former_entry_date` tombe
dans un exercice clos ou une période verrouillée. Elle ne justifie plus rien.

Joindre ne change pas la `version` de l'écriture : une saisie en cours dans un autre onglet n'est pas perdue.

### Effacer

Une transaction : la ligne est supprimée, l'audit écrit (nom, taille, empreinte, écriture, auteur). **Le fichier
reste.** L'écran demande confirmation. **Remplacer**, c'est effacer et joindre.

Conséquences, à dire au manuel :

- Le contenu effacé **reste sur le disque du serveur** et dans les sauvegardes antérieures jusqu'à une purge. Un
  document qui n'aurait jamais dû entrer dans Kesh n'est donc pas détruit par ce geste.
- Il n'est plus dans les `.keshbackup` suivants, sauf si une autre pièce porte le même contenu.
- Un dump de la base, même ancien, retrouve toujours ses fichiers dans le dossier courant : la recommandation du
  manuel reste juste (`sauvegarde-et-restauration.tex:20-21`).

**La purge** des fichiers que rien ne référence est un geste d'administration ultérieur, **hors de cet epic**. Elle se
fera en un seul endroit, sous `backup_lock`, et devra s'occuper des fichiers écrits dont la transaction n'est pas
encore validée. La liste unique des références, posée ici, lui servira.

### L'écriture disparaît

- **Supprimée**, ou facture **dévalidée**, qui supprime la sienne : tout passe par `delete_in_tx`
  (`repositories/journal_entries.rs:3266-3455`, seul chemin de production ; la remise à zéro d'une démonstration vide
  toutes les tables). Juste avant le `DELETE` (l. 3448), un
  `UPDATE` recopie dans les pièces le numéro, la date et le libellé de l'écriture ; la clé étrangère met ensuite
  `journal_entry_id` à `NULL`. Copier à cet instant, et non quand on joint, donne la date et le libellé à jour.
- Cette suppression est déjà refusée sous exercice clos, période verrouillée ou gel complet : une pièce ne se détache
  jamais d'une écriture arrêtée.
- **Contre-passée** ou **modifiée** : rien ne bouge.

**Le bandeau « Pièces à rattacher »** paraît au Journal tant qu'il y en a. Chaque ligne montre le fichier et son
contexte : « écriture n° 142 du 15.03.2026, *Loyer mars* ». On rattache à une écriture choisie, ou l'on efface. Kesh
ne choisit jamais l'écriture.

**La clôture n'efface rien.** Sa confirmation annonce combien de pièces de cet exercice sont à rattacher et renvoie au
bandeau ; elle ne bloque pas. Elles restent rattachables et effaçables après. L'écran compte lui-même, avec la liste
et `former_entry_date` : la route de clôture ne change pas.

### Rattacher, et les collisions

| Cas | Réponse |
|---|---|
| L'écriture cible porte déjà ce contenu (`UNIQUE`) | `200`, `duplicate: true`, avec la pièce qui y est déjà ; la ligne à rattacher, devenue inutile, est supprimée ; l'audit l'écrit sous `document_deleted`, avec la pièce gardée |
| Écriture ou pièce d'une autre société | `404`, comme si elle n'existait pas |
| Pièce déjà rattachée, par un autre geste au même moment | `409 JOURNAL_ENTRY_DOCUMENT_ALREADY_ATTACHED` |
| Écriture d'un autre exercice que l'ancienne | permis : seule la cible est jugée par les gels, au geste « joindre » |
| Écriture cible à sa borne de 50 | `409`, sauf si elle porte déjà ce contenu : le doublon se juge avant la borne |

Rattacher vide les trois colonnes `former_…`. La source n'ayant plus d'écriture, **un seul exercice est verrouillé** : le
cas de deux exercices pris dans des ordres opposés ne se présente pas. Déplacer une pièce d'une écriture à une autre n'est
pas offert : on efface et l'on joint.

**Même fichier joint deux fois** : à la même écriture, `200` et `duplicate: true`, avec la pièce existante, sans ligne ni
audit de plus ; à une autre, c'est permis. Une violation d'unicité (erreur 1062), que le verrou devrait rendre impossible,
rend la même réponse, pour joindre comme pour rattacher.

### Ordre des verrous

**Joindre, rattacher, effacer** :

1. l'écriture, puis ses lignes (`FOR UPDATE`) ;
2. son exercice, puis les exercices postérieurs clos ;
3. ses comptes, en partagé ;
4. les décomptes de TVA, en partagé ;
5. la pièce, en dernier.

- L'écriture d'abord, comme à la suppression d'une écriture, qui finit aussi par les pièces ; le reste suit
  `entry_gel_facts_in_tx`.
- **L'écriture peut avoir disparu.** `lock_entries_and_lines_in_tx` rendrait alors un `500` : elle tient une écriture
  absente pour une incohérence (`project_reassignment.rs:192-198`). La transaction commence donc par sa propre lecture
  verrouillante de l'écriture, dans la société. Absente : `404` pour joindre et rattacher.
- **Pour effacer**, l'écriture se trouve à partir de la pièce : on lit la pièce sans verrou, **avant** la transaction, on
  verrouille l'écriture, puis on relit la pièce verrouillée. Si l'écriture a disparu, ou si la pièce en a changé, on
  recommence dans une transaction **neuve**, trois tours en tout. Après le dernier, la réponse est
  `409 OPTIMISTIC_LOCK_CONFLICT`, et rien n'est effacé. Pièce disparue : `404`. Une pièce devenue « à rattacher » s'efface
  alors sans gel.
- **Deux boucles emboîtées, pour effacer** : la boucle de relecture est dehors, le rejeu d'interblocage dedans. Chacun des
  trois tours relit la pièce, puis appelle `retry_app_on_deadlock`, qui donne à la transaction du tour trois essais en tout. Un
  interblocage encore là après ces essais sort tout de suite, comme sur toutes les routes de Kesh ; il n'ouvre pas de tour.
- **Pour joindre et rattacher**, on juge dans cet ordre : l'écriture existe, la pièce est encore à rattacher (rattacher
  seulement), les gels, le doublon, la borne de 50. Renvoyer un fichier déjà joint rend donc `200`,
  même à la cinquantième pièce. Rien ne se lit dans la transaction avant le verrou de l'écriture : la base compterait sur
  une image périmée.
- La borne du verrou de période se lit sans verrou, comme à la suppression d'une écriture.
- Des cycles connus subsistent avec la clôture, le lettrage et les gestes qui verrouillent la société avant l'écriture
  (compte analytique, attributs de ligne, dépôt d'un décompte de TVA), l'insertion d'une pièce prenant la société
  en partagé. Les trois routes passent donc par `retry_app_on_deadlock`
  (`kesh-api/src/retry.rs:40`), comme les pièces de TVA. Le fichier s'écrit une fois, hors de la boucle de rejeu.

**`backup_lock`** a **quatre** preneurs : la sauvegarde automatique (`auto_backup.rs:728`), l'export
(`routes/admin.rs:82`), l'import (`routes/admin.rs:294`) et l'écriture des cours
(`exchange_rates/recuperation.rs:288`, après `rate_fetch_lock`). Le commentaire de `lib.rs:115-122` n'en nomme que
trois ; la story zéro le corrige. **Joindre, rattacher et effacer ne le prennent pas**, puisqu'aucun fichier ne
disparaît : l'export lit la base dans un instantané, et tout fichier que cet instantané désigne existe encore. Règle
écrite pour la suite : qui en aura besoin le prend **avant** tout verrou de ligne.

Une écriture de données qui croise une restauration complète est un risque de toutes les routes de Kesh, non de
celles-ci ; il n'est ni aggravé ni traité ici.

### Droits et audit

| Qui | Lire | Joindre, rattacher, effacer |
|---|---|---|
| Consultation, clé en lecture seule | oui | non |
| Comptable, Administrateur, clé `read-write` | oui | oui |

Rien n'est exposé au serveur MCP. Audit : `journal_entry.document_added`, `journal_entry.document_attached`,
`journal_entry.document_deleted`, attribués à l'utilisateur ou à la clé. `document_attached` et
`document_deleted` recopient le numéro, la date et le libellé de l'ancienne écriture, que la ligne perd. L'entité auditée
est la **pièce** (`journal_entry_document`), qui existe toujours à cet instant ; l'écriture est dans le détail. Le
détachement n'a pas d'entrée à lui : la suppression de l'écriture en a une, et la pièce porte son contexte.

### Stockage

Fichier d'abord, transaction ensuite, comme pour les pièces de TVA. Transaction annulée : le fichier reste, sans effet.
À la lecture, l'empreinte est recalculée ; fichier absent ou altéré : `410`. Joindre de nouveau le même fichier le
répare.

### Sauvegarde et restauration

Un défaut ici est un **P1**.

1. **Une seule liste** des références de fichiers (table, colonne du chemin, colonne de l'empreinte), dans
   `kesh-db::backup`, lue par l'export et par l'import. La garde existe : `colonnes_storage_path_inventaire_clos` rougit
   si une colonne `*storage_path*` apparaît ailleurs (`backup.rs:3072`) ; elle comparera la liste au
   schéma.
2. **`.keshbackup`** : format 2 inchangé ; la table et ses fichiers s'y ajoutent, pièces à rattacher comprises.
3. **Archive antérieure à la table** : acceptée, table vide (`Absence::Table`).
4. **Sauvegarde d'avant migration** : prise sur l'ancien schéma, elle saute la table ou la colonne absente, comme pour la TVA
   (`backup.rs:912`). **Elle seule** (`Inventaire::SchemaPresent`) : dans toute autre sauvegarde (`Inventaire::Binaire`), une
   absence fait échouer la sauvegarde. Un fichier ne manque donc jamais en silence.
5. **Version antérieure** : elle refuse la base migrée et l'archive neuve. Le retour passe par la sauvegarde d'avant.
6. **Taille** : chaque sauvegarde emporte toutes les pièces. 1000 pièces de 500 Kio ajoutent environ 0,5 Gio à
   **chacune**, donc à chaque sauvegarde automatique conservée. L'import est borné à 2048 Mio par défaut, non l'export.
   L'écran signale déjà une sauvegarde trop grosse (`routes/admin.rs:45, 119` ; `AutoBackupSection.svelte:572`) ; le
   manuel dira comment relever la limite, proxy compris, et prévoir le disque.
7. **Preuve exigée** : joindre un PDF et un `.bin`, effacer, supprimer une écriture, clore, sauvegarder, restaurer à
   neuf, comparer empreintes, contexte et verdicts ; importer une archive de la dernière version publiée ; monter depuis
   son image.

L'export de souveraineté (CSV) reçoit les métadonnées, sans les fichiers, comme pour les autres pièces.

### Routes et codes

| Route | Effet |
|---|---|
| `POST /api/v1/journal-entries/{id}/documents` | joint un fichier (`multipart`, champ `file`) : `201`, ou `200` et `duplicate` |
| `GET /api/v1/journal-entry-documents` | les pièces à rattacher, avec leur ancienne écriture |
| `GET /api/v1/journal-entry-documents/{docId}` | le fichier, que la pièce ait une écriture ou non |
| `POST /api/v1/journal-entry-documents/{docId}/attach` | `{ journalEntryId }` : rattache |
| `DELETE /api/v1/journal-entry-documents/{docId}` | efface : `204` |

| Code | Statut | Quand |
|---|---|---|
| `JOURNAL_ENTRY_DOCUMENT_NOT_FOUND` | 404 | pièce inconnue ou d'une autre société |
| `JOURNAL_ENTRY_DOCUMENT_GONE` | 410 | fichier absent ou altéré |
| `JOURNAL_ENTRY_DOCUMENT_FROZEN` | 409 | refus d'un gel ; la cause est dans `details` |
| `JOURNAL_ENTRY_DOCUMENT_ALREADY_ATTACHED` | 409 | pièce déjà rattachée |
| `JOURNAL_ENTRY_DOCUMENT_LIMIT` | 409 | 50 pièces sur l'écriture |
| `JOURNAL_ENTRY_DOCUMENT_TOO_LARGE` | 413 | plus de 10 Mio |
| `JOURNAL_ENTRY_DOCUMENT_INVALID` | 400 | fichier vide, champ manquant ou répété |

**Genre neuf** dans la liste des justificatifs : `kind: "entryDocument"`, code 4, trié en dernier ; `id` est celui de
la pièce, `number` vaut `null`, `fileName` est le nom d'origine. Lecture par
`GET /journal-entry-documents/{id}`.

### Le contrat n'est qu'étendu

| Route existante | Ce qui change | Ce qui ne change pas |
|---|---|---|
| `GET /journal-entries/{id}/documents` | des éléments `entryDocument`, après les autres | les éléments existants, leur ordre, leurs champs ; tableau vide sans pièce |
| `GET /reports/journals`, grand livre | `hasDocuments` vrai aussi pour une pièce jointe | la forme de la réponse |
| `GET /journal-entries/{id}` | `editPermission.attachDocument` et `.deleteDocument` | tous les champs présents, `sourceDocument` compris |
| `DELETE /journal-entries/{id}`, dévalidations | les pièces deviennent à rattacher | requête, réponse, codes, refus |
| `POST /fiscal-years/{id}/close`, `GET …/closing-checks` | rien | tout |
| `GET /supplier-invoices/{id}/source-document`, `GET /imported-supplier-invoices/{id}/source-document` | l'en-tête `nosniff` en plus | corps, type, nom, codes |
| pièces d'un décompte de TVA, PDF des factures et avoirs | rien | tout |
| export CSV | un fichier de plus dans l'archive | les autres |

**Un point à dire aux clients de l'API** : celui qui refuse une valeur inconnue de `kind` doit accepter la nouvelle.
`vatReturnDocument` a été ajouté de la même façon en 0.27.0 (`docs/api-external.md:2114-2134`).

*Preuve attendue* : `journal_entry_documents_e2e.rs` reste vert **sans modification** ; `edit_permission_e2e.rs`
compare l'objet entier (l. 206) et ne change que par l'ajout des deux champs. Le document fournisseur **sans contrôle
d'empreinte** garde ce comportement : le corriger ferait répondre `410` là où la route répond `200`. À ouvrir en issue.

### Ce que disent les textes

- Art. 957a al. 2 CO : justification de chaque enregistrement par une pièce, et traçabilité ; l'al. 3 admet la pièce
  électronique. Art. 958f CO : conservation dix ans dès la fin de l'exercice.
- Art. 3 Olico : une modification doit être apparente ; art. 9 : un disque est un support modifiable, admis sous
  conditions.

*Notre lecture, non un avis de droit.* Ajouter une preuve après la clôture n'est interdit par aucun de ces textes.
Effacer un fichier joint par erreur est défendable, avec la trace d'audit ; effacer une **vraie** pièce ne l'est pas, et
Kesh ne sait pas distinguer les deux : la confirmation le dit. Que l'effacement soit permis sous TVA déposée ne dispense
pas de garder la pièce. Ne pas promettre une conformité Olico au manuel.

*Vérification* : art. 958f relu le 2026-12-25 sur une reproduction non officielle et sur le portail PME de la
Confédération ; le reste vient de la recherche du dépôt (`research-swiss-co-958f.md`). Fedlex n'a pas pu être lu.

### Les tables existantes : garder

Accepté à la relecture. `vat_return_documents`, `imported_supplier_invoices` et les colonnes `pdf_*` de `invoices`
restent : les fondre demanderait une migration breaking sur des livres réels, sans gain visible. On unifie le **code** :
liste des références et fonction de service.

### Ce que #1609 demandera de plus

Sans le concevoir ici ; son code attend la réunion des Epics 86 et 87.

1. **Le PDF émis reste un PDF**, dans les colonnes `pdf_*` de `invoices`, que le téléchargement, le courriel, la
   sauvegarde et les justificatifs lisent déjà. Il ne s'efface pas par ce chemin.
2. **Une origine** (`kesh` ou `external`), que `PdfStatus` prévoit déjà (`documents.rs:96-109`). Kesh **refuse** de
   reconstruire un PDF externe, même absent.
3. **La dévalidation** met `pdf_*` à `NULL` (`repositories/invoices.rs:2110`) : elle ne doit pas perdre un original
   externe.
4. **#1713 s'y traite** : un clic dans la visionneuse peut aujourd'hui figer une facture dont l'état a changé depuis
   l'ouverture. La route de lecture qui refuse de figer est la même que celle dont le PDF externe a besoin.
5. **Un identifiant externe**, unique par société : même contenu, `200` ; contenu différent, `409`. La cohabitation avec
   la numérotation de Kesh reste à décider.
6. **Une écriture existante désignée** : aucune écriture créée ; Kesh avertit d'un écart et ne choisit jamais.

---

## Écrans

- **Page d'une écriture** : un bloc « Pièces justificatives » réunit pièces jointes et justificatifs déduits : aperçu ou
  téléchargement, « Joindre une pièce » (plusieurs fichiers, envoyés l'un après l'autre), « Effacer » avec confirmation.
  « Effacer » refusé par un gel est **désactivé, avec sa raison** ; joindre refusé, une phrase dit la cause à la place du
  bouton. En Consultation : la liste et l'aperçu, ni bouton ni phrase.
- **Journal** : le bandeau « Pièces à rattacher ».
- **Clôture** : une phrase de plus dans la confirmation (`settings/fiscal-years/+page.svelte:734-780`).
- **Après la saisie d'une écriture** : le message d'enregistrement porte un lien « Joindre une pièce ». Le formulaire ne
  change pas.
- **Joindre là où l'on ne peut pas effacer** : une phrase, près du bouton et avant l'envoi, dit que la pièce ne pourra pas
  être effacée, et pourquoi. L'écran lit **les deux verdicts** (`attachDocument` permis, `deleteDocument` refusé), jamais une
  liste de gels. La phrase est dans les quatre langues, et au manuel avec le tableau des gels.
- **Suppression d'une écriture** : une phrase dit que ses pièces resteront à rattacher.
- **Journal et grand livre des Rapports** : l'icône existante apparaît d'elle-même.

## Plan des stories

| Story | Contenu | Migration | Dépend de | Taille |
|---|---|---|---|---|
| **41-1 — Story zéro** | le socle, éprouvé sur les pièces existantes | non | — | S |
| **41-2 — Deux gestes de plus aux gels** | `AttachDocument`, `DeleteDocument` | non | — | S |
| **41-3 — La table et la sauvegarde** | migration, dépôt, détachement, `.keshbackup`, CSV | **oui** | 41-1 | M |
| **41-4a — Les routes** | joindre, lire, lister, rattacher, effacer ; codes, audit, droits, courses | non | 41-2, 41-3 | M |
| **41-4b — Les justificatifs** | genre `entryDocument` dans l'union, `hasDocuments`, #1741 | non | 41-3 ; **contrat** de 41-4a | S |
| **41-5 — Les écrans** | page d'une écriture, bandeau, clôture, manuel, E2E | non | 41-4a, 41-4b | M |
| **41-6 — Solde** | dette de l'epic, mesure d'un gros import, manuel d'administration | non | 41-5 | S |
| **41-7 — L'aperçu en lecture seule** | un PDF s'affiche page par page, sans rien d'actif ; commit distinct | non | — | M |

```
41-1 ──► 41-3 ──┬──► 41-4a ──┐
                │            ├──► 41-5 ──► 41-6
                └──► 41-4b ──┘
41-2 ──────────────► 41-4a
```

**En parallèle** : 41-1 avec 41-2, 41-4a avec 41-4b ; chaque paire n'a en commun que `docs/api-external.md`. 41-5 peut
commencer sur le contrat écrit ci-dessus, avec des réponses simulées. Le reste se suit : 41-1 et 41-3 touchent toutes deux
`backup.rs`.

**Pourquoi 41-4a et 41-4b.** D'un côté des écritures sous verrous, de l'autre une requête de lecture : aucun code commun.
41-4b dépend du **contrat** de 41-4a (la route de lecture d'une pièce), non de son code. Les deux sortent dans la même
release.

**Pourquoi garder 41-6.** Les règles du projet veulent une story de solde à la fin de chaque epic, et la fondre dans 41-5
mêlerait des écrans déjà nombreux à une dette que leur propre revue fera naître. **Sept stories** en tout, dont trois
moyennes ; aucune ne dépend plus d'une réponse.

### 41-1 — Story zéro : le socle

**But** : poser ce que toutes les pièces partagent, sur du code déjà en service, sans table ni route neuve. Si une idée
du modèle ne tient pas, on le voit ici.

*Pilote* : le document d'une facture fournisseur et la pièce d'un décompte de TVA, deux modules.

*Critères d'acceptation*

1. **Épreuve de l'aperçu, avant toute ligne de code** : un PDF sain s'affiche, puis des fichiers hostiles ouverts au même
   endroit ne lisent ni ne modifient rien dans Kesh. Chromium et Firefox, à fenêtre ; **Firefox à la main**, la suite E2E
   n'ayant que Chromium. Deux cas sont décidés d'avance :
   - **une action venue du PDF sans aucun geste de l'utilisateur** : l'epic s'arrête ;
   - **l'effet d'un clic de l'utilisateur** dans le PDF : une issue à part, et l'epic continue.

   Le résultat de l'épreuve est signalé au mainteneur sans détail. Un résultat qui n'est ni une protection établie ni l'un
   de ces deux cas lui est remis, et il décide. Verdicts : la fiche ; la méthode ne se publie pas.
2. Une seule fonction sert un fichier : type, nom, `attachment`, `nosniff`. Les deux routes pilotes l'emploient, le
   contrôle d'empreinte restant un choix de l'appelant.
3. Une seule liste des références de fichiers, lue par l'export et l'import, comparée au schéma par la garde existante.
   Une archive produite avant et après la refonte désigne les mêmes fichiers. À l'export, les références se tirent des
   colonnes réellement exportées, dans le même instantané, comme l'import les tire de l'archive
   (`admin_backup/import.rs:119-149`). **Une table ou une colonne absente n'est sautée que dans la sauvegarde d'avant mise à
   jour** (`Inventaire::SchemaPresent`) : une base d'avant les PDF figés se sauvegarde donc avant d'être migrée. **Dans toute
   autre sauvegarde (`Inventaire::Binaire`), la même absence la fait échouer** : sans ses fichiers, elle ne doit pas paraître
   complète. Un test pour chaque cas. C'est un choix de cette story, non une décision du mainteneur.
4. `store_document` synchronise le dossier. Un échec se journalise sans refuser, comme à l'import.
5. Le commentaire de `backup_lock` nomme ses quatre preneurs et l'ordre des verrous.

*Fichiers* : `kesh-db/src/backup.rs` ; `kesh-api/src/document_storage.rs`, `admin_backup/import.rs`,
`routes/imported_supplier_invoices.rs`, `routes/vat_return_documents.rs`, `lib.rs` (commentaire) ;
`docs/api-external.md` ; une spec E2E.

### 41-2 — Deux gestes de plus aux gels

La table de la § « Joindre et effacer », case par case, dans la documentation de `verdict_of` et dans son test
(`freezes.rs:1049`) ; deux champs dans `EditPermission` et dans la réponse. Les types de l'écran et les boutons
viennent en 41-5. `docs/api-external.md` le dit.

*Fichiers* : `kesh-core/src/accounting/freezes.rs` ; `kesh-api/src/routes/journal_entries.rs` (réponse),
`tests/edit_permission_e2e.rs` ; `docs/api-external.md`.

### 41-3 — La table et la sauvegarde

*Contenu* : la migration ; le dépôt `kesh-db` ; l'`UPDATE` de détachement dans `delete_in_tx` ; l'inventaire de la
sauvegarde ; le CSV ; l'aller-retour de restauration.

*Obligations à cocher dans la fiche*

- **P5** : une ligne dans `docs/migrations-idempotence-audit.md`, verdict `tracked-by-sqlx` ; les deux totaux (112
  aujourd'hui) et les compteurs **recomptés**.
- **P6** : relire les sites positionnels, onze fichiers rendus par
  `grep -rn "migrations.len()\|apply_migrations_up_to" crates/`, dont `migrations_upgrade_path.rs:200-205` et son total
  codé en dur.
- **P7** : aucune donnée écrite par la migration, donc rien à trier.
- **P8** : le fichier ne se modifie plus après publication.
- **`CHECK` de l'empreinte en `BINARY`**, avec un test qui insère une empreinte en majuscules et doit être refusé.
- **Schéma de test** : `test-schema/0001_schema_squash.sql` régénéré ; une ligne **ajoutée** à
  `kesh-db/migrations.sha384` ; `test_schema_guard.rs` vert ; la table ajoutée à la liste de `migrations_fresh_install.rs:30-69`.
- **Nombre de tables de l'export** : `TABLES_EXPORTEES` passe de 39 à 40 (`exports/global.rs:149`) ; la garde de
  colonnes suit (`csv_tables.rs:3657-3666`), et **G37** (`textes_coherents.rs`) refuse un nombre périmé dans l'écran, les
  catalogues, le manuel, le README et le site.
- Ordre de vidage (`TABLES_TO_TRUNCATE`, avant `journal_entries`, `backup.rs:87`), et `Absence::Table`. La remise à zéro
  d'une démonstration la videra d'office (`backup.rs:413-428`) : rien à y ajouter.
- SQL de retour en tête de migration.

*Fichiers* : `migrations/`, `migrations.sha384`, `test-schema/`, `docs/migrations-idempotence-audit.md`,
`kesh-db/src/backup.rs`, `repositories/journal_entry_documents.rs` (neuf),
`repositories/journal_entries.rs` (un `UPDATE`), `kesh-api/src/exports/`, tests de restauration.

### 41-4a — Les routes

Les cinq routes, leurs codes, l'audit, les droits ; joindre, rattacher et effacer **sous `retry_app_on_deadlock`**, fichier
écrit une seule fois, hors du rejeu ; l'inventaire des écrivains passe à quatre
(`document_storage.rs:974-981`) ; une épreuve par collision et une par course (joindre contre clore, effacer contre
supprimer l'écriture, deux rattachements).

*Fichiers* : `kesh-api/src/routes/journal_entry_documents.rs` (neuf), `lib.rs`, `document_storage.rs`, `errors.rs`, `audit_labels.rs`,
`tests/audit_route_registry.rs` ; `docs/api-external.md` ; catalogues.

### 41-4b — Les justificatifs

La septième branche de l'union, `hasDocuments`, le contrat de la liste. *Dépendance à écrire dans la fiche* : la route de
lecture de 41-4a, vers laquelle `entryDocument` renvoie. **#1741** y entre : `hasDocuments` ne se calcule
plus pour les exports et l'outil MCP qui ne s'en servent pas ; c'est la même requête, que cette story alourdit.

*Fichiers* : `kesh-report/src/documents.rs`, `journal_report.rs`, `general_ledger.rs` ; `kesh-api/src/services/rapports.rs`,
`mcp/outils/grand_livre.rs` ; `docs/api-external.md`.

### 41-5 — Les écrans

Les écrans ci-dessus ; le cas `entryDocument` dans les `switch` sans défaut de `entry-documents.ts` ; captures de chaque
état ; manuel utilisateur, avec le tableau des gels pour joindre et effacer ; E2E de bout en bout. « Pièce » et « à
rattacher » sont au glossaire de traduction depuis 41-4a, avant tout catalogue ; ils entrent ici à celui du manuel. **#1744** y entre **à condition** que les captures du grand livre soient
refaites par notre recette visuelle ; sinon elle reste ouverte.

*Croisement* avec la 0.29.1 : la story 114-6 modifie la page d'une écriture (vers les lignes 956 à 984), et les stories 114-3
à 114-6 le compteur `sitesTotal`. Garder les deux côtés, et recompter.

*Fichiers* : `frontend/src/lib/features/journal-entries/`, `features/reports/`,
`routes/(app)/journal-entries/`, `routes/(app)/settings/fiscal-years/+page.svelte` ; catalogues ; manuel utilisateur.

### 41-6 — Solde

Mesure d'un import de plus de 2 Gio, mémoire comprise ; manuel d'administration (volume, limite d'import, fichiers effacés
qui restent sur le disque) ; recette de montée, la table inscrite à sa liste ; dette de l'epic, plafonnée à **3 issues**, le
reste s'ouvrant en issue. **Notes de version**, qui portent en tête : le type de release (`b`, une migration) et
l'avertissement de faire une sauvegarde complète avant la mise à jour (base, `.keshbackup` **et** dossier des documents).

### Hors de l'epic

#1609 et, avec elle, **#1713** ; **#1730**, une évolution du champ `sourceDocument` ; la purge des fichiers ; la lecture
du contenu (OCR) ; l'antivirus ; joindre depuis le formulaire de saisie ; le filtre « écritures sans pièce » ; les pièces
sur les contacts et les transactions bancaires ; la signature et l'horodatage par un tiers.

## Migration

`crates/kesh-db/migrations/20261225000001_journal_entry_documents.sql`, `CREATE TABLE` seul, non breaking (P1 à P3).
**Postérieure à celle des loyers** : `20261224000002_leases.sql`, lue sur la branche `story/80-1c-code-tva-du-bail`, est la
plus récente des branches distantes connues localement ; celle de `main` est `20261217000001`. À recontrôler à
l'intégration.

## Fichiers communs

Chevauchements mesurés le 2026-12-25 sur les branches des Epics 86 et 87. **Tableau à reporter au kickoff**, remesuré ce
jour-là.

| Fichier ou module | Stories | Epic 86 | Epic 87 |
|---|---|---|---|
| `kesh-db/src/backup.rs` | 41-1, 41-3 | oui | oui |
| `kesh-db/src/repositories/journal_entries.rs` | 41-3 (un `UPDATE`) | oui | oui |
| `exports/csv_tables.rs`, `exports/global.rs` | 41-3 | oui | oui |
| `migrations/`, `test-schema/`, `docs/migrations-idempotence-audit.md` | 41-3 | oui | oui |
| `lib.rs`, `errors.rs`, `audit_labels.rs`, `tests/audit_route_registry.rs` | 41-1, 41-4a | oui | oui |
| `routes/journal_entries.rs`, page d'une écriture | 41-2, 41-5 | oui | — |
| `docs/api-external.md`, `docs/i18n-glossaire.md`, catalogues, `i18n-keys.test.ts` | 41-1 et 41-4b (guide), 41-2, 41-4a, 41-5, 41-6 | oui | oui |
| `package.json` et `package-lock.json` du frontend, catalogues, `i18n-keys.test.ts` | 41-7 | oui | oui |
| `freezes.rs`, `kesh-report/src/documents.rs`, `document_storage.rs`, `admin_backup/import.rs`, `features/reports/` | toutes | — | — |

Avec la 0.29.1, annoncés par le mainteneur : 114-1 modifie `docs/api-external.md` ; 114-2 les tests de `document_storage.rs`
(c'est #1111, qui sort donc de cet epic) ; 114-3 `errors.rs` ; 114-6 la page d'une écriture ; 114-3 à 114-6 `sitesTotal`.
Garder les deux côtés, et recompter. Aucune migration.

L'Epic 41 ne dépend pas des Epics 86 et 87 ; le second arrivé reprend `main` et recompte.

## Risques

| Risque | Parade |
|---|---|
| Un fichier hostile agit dans l'origine de Kesh (sécurité, **P1**) | premier critère de la story zéro : l'epic s'arrête si le fichier agit sans geste de l'utilisateur |
| Une pièce absente de la sauvegarde, ou une archive refusée (**P1**) | liste unique, échec plutôt que saut dans une sauvegarde ordinaire, garde contre le schéma, aller-retour de restauration |
| Une règle de gel recopiée hors du moteur | une seule table, `verdict_of`, lue par le moteur ; test des cases |
| Un chemin de suppression d'écriture qui oublierait le contexte | un seul chemin de production ; la clé étrangère garde la pièce dans tous les cas |
| Une vraie pièce effacée | confirmation, audit ; le fichier est encore sur le disque |
| Un document confidentiel qu'on croit détruit | dit à la confirmation et au manuel ; purge ultérieure |
| Sauvegarde trop grosse pour être réimportée (**P1**) | avertissement existant ; mesure et manuel en 41-6 |

## Décisions du mainteneur

| Sujet | Décision |
|---|---|
| Effacer | retire la ligne, laisse le fichier sur le disque ; purge ultérieure |
| Exercice clos | aucune pièce ne s'efface, jointe avant ou après ; effaçable si l'exercice est rouvert |
| Exercice postérieur clos, verrou de période, gel complet | effacer refusé |
| TVA déposée, gel des montants | joindre et effacer permis |
| Joindre | sans accusé sous exercice clos, exercice postérieur clos et verrou ; refusé sous gel complet |
| Pièce à rattacher | s'efface toujours, verrou de période compris |
| Pièces par écriture | 50 au plus |
| Épreuve de l'aperçu | une action venue du PDF sans aucun geste de l'utilisateur arrête l'epic ; l'effet d'un clic s'ouvre en issue à part, et l'epic continue ; le résultat est signalé sans détail |
| Joindre là où l'on ne peut pas effacer | l'écran le dit avant l'envoi, avec la cause ; « Effacer » refusé est désactivé avec sa raison ; ni l'un ni l'autre en Consultation |

## Non vérifié

- Le texte officiel sur Fedlex ; l'art. 70 LTVA, sur la conservation des pièces d'une période déposée.
- Ce que font les lecteurs PDF des navigateurs (critère 1 de 41-1).
- La mémoire et la durée d'un import de plusieurs Gio.
- Les issues #1713, #1730, #1741 et #1744 ont été lues dans des relevés antérieurs du dépôt ou de son triage, non
  sur GitHub ce jour.
- Aucun test ni aucune compilation n'a été lancé.

## Notes de version

*Assemblées par 41-6 depuis les fiches de l'epic, pour la release qui le porte.* Type de release : `b`.

⚠️ **Une migration** (`20261225000001_journal_entry_documents`, une table neuve ; aucune ligne existante réécrite ;
`kesh_version_min_required` inchangé). **Avant la mise à jour, la sauvegarde complète est obligatoire** : la base, un
`.keshbackup` **et** le dossier des documents. Le retour à la version précédente passe par elle, et ce qui a été saisi depuis
est alors perdu.

⚠️ **Pour les intégrations, sous `/api/v1`** — des ajouts seulement, à admettre par un client qui refuse l'inconnu :

- `GET /journal-entries/{id}/documents` peut rendre un genre de plus, `entryDocument` : un fichier joint à l'écriture.
- `GET /journal-entries/{id}` porte, dans `editPermission`, `attachDocument` et `deleteDocument` : peut-on joindre ou effacer une pièce.
- Le document d'une facture fournisseur et les PDF d'une facture et d'un avoir sont servis avec
  `X-Content-Type-Options: nosniff`.

### Ajouté

- **Des pièces jointes aux écritures** ([#235](https://github.com/guycorbaz/kesh/issues/235)) — la page d'une écriture réunit
  ses pièces justificatives : les factures et documents que Kesh connaît déjà, et les fichiers que vous y joignez, de tout
  type, jusqu'à 10 Mio chacun et 50 par écriture. Joindre reste permis dans un exercice clôturé ou une période verrouillée ;
  effacer y est refusé. Les rapports les montrent parmi les justificatifs.
- **Les pièces à rattacher** — quand une écriture disparaît, ses pièces restent : un bandeau de la liste des écritures les
  montre, et vous les rattachez à une autre écriture ou les effacez. Kesh propose, il ne rattache jamais seul.
- **L'aperçu des pièces est une lecture seule** — les PDF s'affichent page par page dans Kesh, avec un zoom, des barres de
  défilement et un bouton *Télécharger*. Pour chercher, copier du texte ou imprimer, téléchargez la pièce : vous recevez
  l'original, inchangé.
- **API : cinq routes** pour joindre une pièce, la lire, l'effacer, lister les pièces à rattacher et les rattacher.
- **Sauvegarde et export** — la sauvegarde complète emporte les pièces, lignes et fichiers ; l'archive CSV en donne la liste
  (`journal_entry_documents.csv`), sans les fichiers.

### Modifié

- **Construire le frontend depuis les sources** demande Node.js 22.13 ou plus récent. L'image Docker n'est pas concernée.

### Corrigé

- **Les exports du Journal et du grand livre** ne cherchent plus les justificatifs, dont ils ne se servent pas
  ([#1741](https://github.com/guycorbaz/kesh/issues/1741)).
- **La sauvegarde que Kesh écrit avant une mise à jour** réussit aussi sur une base d'avant les PDF figés.

### Limites

- Kesh ne lit pas ce que contient un fichier joint et ne le contrôle pas.
- Effacer une pièce ne libère pas de place : le fichier reste sur le disque du serveur et dans les sauvegardes déjà faites.
- Joindre un fichier dans Kesh ne dispense pas de garder l'original.
