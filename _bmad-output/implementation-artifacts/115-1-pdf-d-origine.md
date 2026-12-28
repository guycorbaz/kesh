# Story 115-1 : le PDF d'origine d'une facture

Status: done

*Fiche rédigée le 2026-12-26, validée le 2026-12-26 en trois passes ; Epic 115
(`planning-artifacts/epic-115-factures-externes.md`), numéro provisoire. Une migration, non breaking. Dépend de 41-1 à 41-4a,
réunies dans `epic/41-pieces`. Code lu sur `237b9adfc`. Commits `refs #1609`.*

## Story

En tant que comptable, je veux joindre à une facture le PDF que mon client a réellement reçu quand un autre outil l'a émis,
afin que Kesh le garde tel quel et ne le remplace jamais par le sien.

**Ici** : la migration, la route, les gels, l'audit. **Pas ici** : les écrans (115-2b) et `freeze=false` (115-2a), la création d'une
facture externe (115-3b).

**Le bloc M1** (remplacer un PDF déjà présent) est accepté (amendement ci-dessous). Tout ce qui en
dépend porte la marque **[M1]** : le paramètre `replace`, le champ `replaced`, une colonne du tableau des cas, AC9, T5, des
tests et des limites.

## Amendement du 2026-12-26 — le PDF remplacé est conservé

**Décidée le 2026-12-26** par le mainteneur : le PDF remplacé devient une pièce de l'écriture de la facture, et cette pièce s'efface comme
les autres, avec sa trace à l'audit. [M1] n'a plus à rester retirable ; la marque ne sert plus qu'à la lecture.

**[M1] est décidé** (question P-1 de l'epic) : le remplacement reste, aux conditions de la fiche — geste explicite, audit, `DeleteDocument` permis par les gels,
jamais envoyée par Kesh. Le mainteneur y ajoute : le PDF remplacé est **conservé, retrouvable, et suit la sauvegarde et l'import**. Cette section
l'emporte sur l'AC9 et T5 (« l'ancien fichier reste sur le disque ») : un fichier que plus rien ne désigne n'est ni visible, ni sauvegardé.

**Où** : dans la transaction du remplacement, l'ancien PDF devient une **pièce de l'écriture de vente** (`journal_entry_documents`, Epic 41).

| | Pièce de l'écriture (retenu) | Colonnes `replaced_pdf_*` sur `invoices` | Table à part |
|---|---|---|---|
| Coût | aucune migration ; liste, téléchargement, export CSV, sauvegarde et import existent | migration, sauvegarde, export, écran ; un seul PDF gardé | migration, sauvegarde, export, droits et écran neufs |
| Limite | se détache et s'efface comme toute pièce | le second remplacement perd le premier | une seconde liste de pièces à côté de la première |

**Vérifié au code** (Epic 41 et branche de la story) :

1. *Toujours une écriture.* Une facture validée en a une (`chk_invoices_validated_has_je`), et l'avoir ne change que le statut (`credit_notes.rs:1115`) : l'annulée
   garde la sienne. Aucune requête relue ne crée d'annulée sans écriture ; si le cas se présentait, erreur interne, rien n'est remplacé.
2. *Doublon.* `UNIQUE (journal_entry_id, sha256)` : si l'écriture porte déjà ce contenu, `find_same_in_tx` rend cette pièce et rien ne s'ajoute. Son nom ne change pas.
   Le nouvel original peut lui aussi être déjà une pièce : sans effet.
3. *Limite de 50.* Seule la route la tient (`exiger_une_place`), non la base. Le remplacement la respecte : `409 JOURNAL_ENTRY_DOCUMENT_LIMIT`, rien n'est remplacé.
4. *Gels.* `AttachDocument` et `DeleteDocument` sont déjà exigés tous deux ; ajouter la pièce ne demande rien de plus. Verrous : `insert_in_tx` reprend celui de
   l'écriture, déjà tenu.
5. *Dévalider ensuite.* `delete_in_tx` détache les pièces (`detach_in_tx`) : l'ancien PDF passe aux « Pièces à rattacher », avec le numéro, la date et le libellé de l'écriture.
   La revalidation crée une autre écriture et ne le reprend pas : l'utilisateur le rattache. C'est la règle de toutes les pièces.
6. *Effacer.* Un comptable peut effacer cette pièce comme une autre : refusé sous exercice clos, postérieur clos, période verrouillée ou gel complet ; audité avec
   l'empreinte. Une pièce **à rattacher** n'a plus d'écriture, donc plus de gel. Acceptable, et dit au manuel : l'interdire demanderait une marque en base, donc une migration.
7. *Sauvegarde et import.* `FILE_REFERENCES` porte `journal_entry_documents` (`backup.rs:734`), rattachée ou non : la ligne et le fichier suivent. Le fichier a déjà le bon
   nom, `<empreinte>.pdf`, dans le même dossier : rien à recopier.

**Règle.** `joindre`, quand il remplace :

- lit l'ancien fichier (`read_document`) et recalcule son empreinte (`sha256_of`) : `invoices` ne garde pas sa taille, que la pièce exige ;
- cherche le doublon, contrôle la place, insère la pièce, puis pose l'original. Un échec annule tout ;
- **nom** : « Facture F-2026-0012 - PDF remplacé le 26.12.2026.pdf », à la date de Zurich, par une clé des quatre catalogues dans la langue de l'installation, puis `nom_de_la_piece` ;
- vaut pour un PDF de Kesh **et** pour un original remplacé ;
- **ancien fichier absent ou altéré** : il n'y a rien à conserver. Le remplacement passe, sans pièce ; l'audit garde l'empreinte et le dit. Une
  autre erreur de lecture (droits, disque) arrête tout : le fichier existe peut-être encore ;
- réponse : `replacedDocumentId`, la pièce, ou `null`. Audit : `invoice.original_pdf_attached` porte les deux empreintes, l'ancienne origine et cet identifiant ; une pièce ajoutée
  écrit aussi `journal_entry.document_added`, comme toute pièce.

| Test | Mutation qui doit le faire rougir |
|---|---|
| Remplacer un PDF de Kesh, puis l'original : à chaque fois, une pièce de l'écriture, mêmes octets au téléchargement, nom attendu, deux audits | ne garder que le PDF de Kesh ; ne rien insérer |
| Remplacer A par B, B par A, puis A par B : deux pièces, sans erreur ; à 50 pièces, un PDF déjà gardé passe | insérer sans chercher le doublon : seul le cas des 50 pièces rougit, l'unicité en base rattrape l'autre |
| 50 pièces : `409`, PDF et audit inchangés ; 49 : remplacé | contrôle de place retiré ; « original posé avant » est **équivalente** : la transaction annule les deux |
| Deux remplacements simultanés : deux `200`, deux pièces, trois traces avec la première pose | — |
| Le nom porte la date de Zurich, à 23:30 UTC la veille | date UTC |
| Ancien fichier effacé du disque : remplacé, `replacedDocumentId: null`, l'audit le dit | insérer la pièce quand même |
| Remplacer, dévalider : la pièce est « à rattacher », avec son contexte ; la rattacher après revalidation | — |
| Remplacer, sauvegarder, restaurer sur une base et un dossier neufs : l'ancien PDF se télécharge, mêmes octets | — |

**Textes** : une clé (le nom), quatre catalogues ; guide (`replacedDocumentId`, où l'ancien PDF se trouve) ; manuel, `facturation.tex` et « Pièces à rattacher »
(`ecritures-comptables.tex:505`).

**Migration de la story** : son horodatage se pose après la coupure de la 0.30.0 et après la dernière migration de `main` (question P-5). `20270110000001` est
provisoire ; rien n'est publié, le fichier se renomme avec ses compagnons, et les bases de développement se reconstruisent.

**Limite.** Seul un **remplacement** conserve. Dévalider détache toujours un PDF de Kesh, sans pièce, comme aujourd'hui : l'écriture disparaît dans le même geste. Il en va de même d'un
original qu'une correction du brouillon détache. L'empreinte reste à l'audit, et le fichier sur le disque.

*À développer dans un commit à part, puis une passe ciblée sur ce commit.*

## La route

`PUT /api/v1/invoices/{id}/original-pdf`, `multipart`, un champ `file` ; **[M1]** `?replace=true`. Comptable, Administrateur,
clé `read-write`. Rien au serveur MCP. Réponse `200` : `{ invoiceId, sha256, sizeBytes, duplicate }`, et **[M1]** `replaced`.

| Code | Statut | Quand |
|---|---|---|
| `NOT_FOUND` | 404 | facture inconnue ou d'une autre société |
| `INVOICE_NOT_VALIDATED` (existant, message à relire : il parle de générer un PDF) | 400 | facture en brouillon |
| `JOURNAL_ENTRY_DOCUMENT_INVALID`, `_TOO_LARGE` (existants) | 400, 413 | formulaire mal formé, fichier vide ; plus de 10 Mio |
| `INVOICE_ORIGINAL_PDF_INVALID` | 400 | le fichier n'est pas un PDF |
| `JOURNAL_ENTRY_DOCUMENT_FROZEN` (existant) | 409 | un gel de l'écriture de vente refuse le geste ; la cause en `details` |
| `INVOICE_ORIGINAL_PDF_EMAILED` | 409 | Kesh a déjà envoyé la facture par courriel |
| `INVOICE_ORIGINAL_PDF_DIFFERENT` | 409 | un autre PDF est déjà présent ; **[M1]** et `replace=true` n'est pas donné |
| `INVOICE_ORIGINAL_PDF_MISSING` | 409 | Kesh devrait rendre le PDF d'une facture `external` validée qui n'en a pas, ou refiger un original perdu |

## Les cas demandés

| Cas | Sans PDF figé : joindre | Un autre PDF est figé : remplacer **[M1]** |
|---|---|---|
| Exercice clos, ou exercice postérieur clos | permis | refusé : rouvrir l'exercice |
| Période verrouillée | permis | refusé |
| Décompte de TVA déposé | permis | permis |
| Compte gelé complètement | refusé | refusé |
| Facture annulée par un avoir | permis | permis, sous les mêmes gels |
| **Facture envoyée par courriel depuis Kesh** | refusé | refusé |

Les quatre premières lignes sont la table du moteur pour `AttachDocument` et `DeleteDocument` (`freezes.rs:373-434`) :
joindre un original, c'est joindre une pièce. La story n'ajoute aucune règle de gel.

**Envoyée par Kesh** : le client a reçu le PDF de Kesh, c'est lui le document émis. Un autre original contredirait l'envoi.
Le PDF est alors normalement figé ; un envoi antérieur au gel des PDF ne l'est pas, et la règle vaut aussi pour lui.

**Brouillon** : refusé ici, `external` ou non. La 115-3b l'ouvre au brouillon **créé** comme externe.

## Prémisses vérifiées au code

1. **Les cinq contrôles de l'Epic 41** sont dans `routes/journal_entry_documents.rs`, privés sauf `MAX_BYTES` : la taille et le formulaire
   (`lire_le_formulaire`, `MAX_BYTES`), le nom nettoyé (`nom_de_la_piece`), les gels (`gels_de_l_ecriture`,
   `exiger_le_geste`), les verrous (`depot::lock_entry_in_tx`). Le type vient de `detect_signature`
   (`document_storage.rs:142`). Ils se rendent visibles dans la crate ; ils ne se copient pas.
2. `store_document` (`document_storage.rs:419`) nomme le fichier par son empreinte et répare un fichier absent ou altéré.
3. `issued_invoice_pdf.rs` est le seul chemin vers le PDF d'une facture, au téléchargement (`invoice_pdf.rs:50`) et à l'envoi
   (`invoice_email.rs:884`). Au téléchargement, un PDF figé est servi avant tout contrôle de statut (`:104-109`). **À l'envoi, une
   facture non validée est refusée avant** (`invoice_email.rs`, et `Usage::Send` au service). `refreeze` (`:238`) rend un **nouveau**
   document quand le fichier manque.
4. `freeze_pdf` (`repositories/invoices.rs`) n'écrit que si `pdf_storage_path IS NULL`, et ne change pas `version`.
5. `unvalidate` (`invoices.rs:1958`) verrouille la facture, puis supprime l'écriture ; son `UPDATE` remet les quatre
   colonnes `pdf_*` à `NULL`.
   L'instantané d'audit porte `pdfSha256`, « trace du document détaché » (`:157-159`).
6. `chk_invoices_frozen_pdf` exige les quatre colonnes ensemble, `pdf_language` comprise.
7. Une colonne neuve d'`invoices` se décide à deux endroits gardés par un test : l'export CSV (en-tête exhaustif,
   `csv_tables.rs`) et la projection de `services/factures.rs`.
8. `FILE_REFERENCES` (`backup.rs:730`) porte déjà le PDF des factures : la sauvegarde ne change pas.
9. `refreezable` ne sort pas dans la réponse : il choisit entre deux messages du `410` (`errors.rs:5144-5168`). Celui de
   `false` dit « facture annulée » et « seule sa restauration le répare » : faux pour un original.

## Critères d'acceptation

- **AC1 — Joindre** un PDF à une facture validée ou annulée. Kesh garde les octets reçus. Le téléchargement et l'envoi par
  courriel rendent **ces octets**, avant comme après un redémarrage. `pdfOrigin` vaut `external` dans la réponse d'une
  facture, `kesh` pour toute autre.
- **AC2 — Le fichier** : un PDF, reconnu à ses octets et non à son nom ; 10 Mio au plus ; nom nettoyé, écrit au seul audit.
- **AC3 — Rien ne s'écrit pour rien.** Requête mal formée, trop grosse, fichier d'un autre type ou facture inconnue : ni
  fichier, ni ligne, ni trace.
- **AC4 — Même PDF** déjà présent : `200`, `duplicate: true`, aucun audit ; un fichier perdu est réparé. Si c'est Kesh qui
  avait figé ce contenu, `pdfOrigin` reste `kesh`.
- **AC5 — Gels et cas** : le tableau ci-dessus, jugé par le moteur sur l'écriture de vente. **Ordre** : facture inconnue,
  brouillon, gel de `AttachDocument`, même PDF, envoyée par courriel, autre PDF ; **[M1]** puis `replace`, gel de
  `DeleteDocument`.
- **AC6 — Kesh ne rend jamais le PDF d'une facture `external`.**
  - *Fichier perdu* : `410 INVOICE_PDF_GONE`, avec un troisième message : « Le PDF d'origine de cette facture est introuvable :
    le fichier {sha256}.pdf manque… Restaurez-le depuis la sauvegarde, ou joignez de nouveau le même
    fichier (un brouillon se valide d'abord). » Il vaut aussi pour une facture annulée, où l'on peut joindre tout de suite.
  - *« Refiger »* un original perdu : `409 INVOICE_ORIGINAL_PDF_MISSING`, rien n'est rendu. Intact ou altéré : les réponses
    d'aujourd'hui, `INVOICE_PDF_PRESENT` et `INVOICE_PDF_INTEGRITY`.
  - *Sans PDF référencé*, facture validée : le même `409` au téléchargement et à l'envoi. Brouillon ou annulée :
    `INVOICE_NOT_VALIDATED`, comme aujourd'hui.
- **AC7 — Dévalider** une facture `external` garde l'original ; revalidée, elle rend les mêmes octets. Pendant le brouillon, le
  téléchargement rend l'original et l'envoi reste refusé. L'instantané d'audit de la dévalidation porte `pdfOrigin`, qui dit si
  le document est resté. Une facture `kesh` perd son PDF, comme aujourd'hui.
- **AC7-bis — Une correction qui contredit l'original le détache** *(revue de code P1, M-1)*. Au brouillon `external` :

  | Change | L'original |
  |---|---|
  | le client, la date, la base ou la TVA d'un taux (prix, quantité, taux) | se détache : les quatre `pdf_*` sont vidées, `external` reste |
  | le libellé, le compte de produit, le code TVA, l'échéance, les conditions, le projet, la case d'autoliquidation, une ligne partagée au même montant | reste |

  Revalidée, la facture rend `409 INVOICE_ORIGINAL_PDF_MISSING` au téléchargement, à l'envoi et à « Refiger », jusqu'à ce qu'on
  joigne le bon PDF. Cela passe **sans [M1]** : aucun PDF n'est présent, et une facture envoyée ne se dévalide pas. L'empreinte
  détachée est au « avant » d'`invoice.updated` ; le fichier reste sur le disque. Revenir à la valeur d'avant ne le rattache pas.
- **AC8 — Concurrence.** Un original joint pendant que Kesh rend son PDF : un seul des deux est posé, et le PDF servi est
  toujours celui de la base. Deux originaux différents : un `200`, un `409`. Un interblocage est rejoué.
- **AC9 — [M1] Remplacer.** Avec `?replace=true`, un autre PDF déjà présent, de Kesh ou d'origine, est remplacé, jugé par
  `DeleteDocument`. L'ancien PDF devient une pièce de l'écriture de vente (amendement) ; l'audit porte les deux empreintes et l'ancienne origine.
  `replaced: true`.
- **AC10 — Audit** `invoice.original_pdf_attached`, sur l'entité `invoice`, dans la même transaction, attribué à l'utilisateur
  ou à la clé : nom, taille, empreinte. `pdf_frozen_at` est l'instant du dépôt, par `NOW(3)` comme au gel de Kesh.
- **AC11** — La `version` de la facture, son écriture et sa TVA ne changent pas. Aucune route existante ne change pour une
  facture `kesh`, sauf le champ ajouté `pdfOrigin`.

## Tâches

- [x] **T0** — Relire les lignes citées à la tête de la branche ; recompter les inventaires à la source.
- [x] **T1 — Tests rouges** (tableau ci-dessous).
- [x] **T2 — Migration** `20270110000001_invoice_external.sql` : la **seule** colonne `pdf_origin VARCHAR(8) NOT NULL DEFAULT
  'kesh'` et son `CHECK`, comparé en `BINARY` comme `pdf_language`, sinon `External` passerait et Kesh le lirait comme non
  externe. DDL seul. L'entité `Invoice` et l'export CSV la portent, en fin de ligne ; `InvoiceResponse` rend `pdfOrigin` ; la
  projection MCP l'ignore. Suivent `migrations.sha384`, `test-schema/`, `docs/migrations-idempotence-audit.md`
  recompté, les sites positionnels (P6), les colonnes admises absentes d'une sauvegarde antérieure.
- [x] **T3 — La route**, dans `routes/invoice_original_pdf.rs`, sur le plan de `post_document`
  (`journal_entry_documents.rs:525`) : formulaire et type ; lecture préalable, qui refuse aussi un
  brouillon ; fichier écrit une fois, hors du rejeu ;
  transaction sous `retry_app_on_deadlock`. **Verrous** : la facture d'abord (`FOR UPDATE`, première instruction), comme
  `unvalidate`, puis `lock_entry_in_tx` et la suite de 41-4a. Vérifier cet ordre contre le règlement et l'avoir. Une facture
  sans écriture n'a aucun gel à juger. Limite de corps posée sur la route. `pdf_language` : la langue du client, faute
  de lire le PDF ; le guide le dit.
- [x] **T4 — Le PDF émis** : `issued_invoice_pdf.rs` refuse de rendre une facture `external`, dans `get_or_freeze` **et** dans
  `render_and_pose`, qui relit la facture ; la garde reste là, `render_document` servant aussi aux rappels. `refreeze` refuse
  quand le fichier manque. Le `410` choisit entre trois messages par un motif, au lieu du booléen ; `freeze_pdf` et `refreeze_pdf` exigent
  aussi `pdf_origin = 'kesh'`, en défense : les gardes d'avant suffisent, aucun test ne vise celle-ci seule ; `unvalidate` ne vide `pdf_*` que pour `kesh`, dans
  son `UPDATE` unique, et `invoice_snapshot_json` gagne `pdfOrigin`. Corriger la documentation de `freeze_pdf`, qui dit
  qu'un brouillon n'a jamais de PDF.
- [x] **T5 — [M1]** `replace=true` : le second geste, l'audit à deux empreintes. Un commit à part.
- [x] **T6 — Textes** : quatre codes neufs, le troisième message du `410`, une action d'audit, quatre catalogues. « PDF
  d'origine » passe d'abord au glossaire. Relire dans ce contexte les phrases réemployées, écrites pour une pièce d'écriture :
  gel, taille, formulaire. De même `INVOICE_NOT_VALIDATED`, qui parle de générer un PDF. Au besoin, les tourner pour les deux usages, sans en ajouter.
- [x] **T7 — Inventaires** : registre des routes et compte de `securite.tex:156`, `audit_labels.rs`, écrivains du dossier si
  l'inventaire en compte un de plus.
- [x] **T7-bis — Manuel (`.tex` seul) et guide.** Chaque site dit ce qui change pour un PDF d'origine :

  | Site | À dire |
  |---|---|
  | `utilisateur/facturation.tex:785-792` | Kesh garde le PDF joint ; un original perdu se restaure ou se rejoint, il ne se refige pas |
  | `:800` | une facture annulée jamais figée peut recevoir son original |
  | `:805` et `:1397` | la dévalidation garde l'original, et **la limite** : après correction, vérifiez qu'il correspond encore |
  | `:1418` | un document remis hors de Kesh peut être joint |
  | `administration/sauvegarde-et-restauration.tex:35-40` | même remède : restaurer ou rejoindre, jamais refiger, fichier altéré compris |
  | `docs/api-external.md` | la route, ses codes et ses droits (`:243`) ; `pdfOrigin` ; le `410` ; « Dévalider » (`:1287`), avec la même limite ; `pdf_language` |

- [x] **T8 — Gates**.

## Tests et mutations

Neufs, dans `kesh-api/tests/invoice_original_pdf_e2e.rs`, sauf mention. `invoice_frozen_pdf_e2e.rs` et `invoice_pdf_e2e.rs`
restent **inchangés** et verts : c'est la preuve de l'AC11.

| Test | Mutation qui doit le faire rougir |
|---|---|
| Joindre, télécharger, envoyer : mêmes octets (AC1) ; `version`, écriture et TVA inchangées (AC11) | servir un rendu quand l'origine est `external` ; `version + 1` à la pose |
| Brouillon : `400 INVOICE_NOT_VALIDATED`, ni fichier ni trace ; facture annulée sans PDF : joint (AC1, AC3, AC5) | accepter un brouillon ; exiger `validated` |
| PDF figé par Kesh, puis original déjà joint : un autre PDF rend `409 INVOICE_ORIGINAL_PDF_DIFFERENT`, empreinte et origine inchangées (AC5) | écraser sans condition |
| PNG nommé `.pdf`, corps vide, 10 Mio et un octet, facture inconnue : code, ni fichier ni trace (AC2, AC3) | type tiré du nom ; fichier écrit avant la lecture préalable |
| Même PDF deux fois, puis fichier effacé du disque et rejoint ; même contenu qu'un PDF figé par Kesh : l'origine reste `kesh` (AC4) | audit écrit au doublon ; origine changée au doublon |
| Consultation et clé `read` : `403`, ni fichier ni trace | route montée parmi les lectures |
| Clé `read-write` : **une** entrée `invoice.original_pdf_attached`, attribuée à la clé, avec le nom nettoyé, la taille et l'empreinte (AC2, AC10) | acteur écrit sans la clé ; nom reçu écrit tel quel |
| Exercice clos, postérieur clos, période verrouillée, décompte déposé : joint ; gel complet : refusé (AC5) | juger par `DeleteDocument` |
| Envoyée par courriel, avec et sans PDF figé : refusé (AC5) | ne tester que la présence du PDF |
| Facture `external` au fichier perdu, validée puis annulée : `410` et le troisième message, « Refiger » refusé, aucun fichier neuf ; fichier intact : `INVOICE_PDF_PRESENT` (AC6) | garder les deux messages ; retirer la garde de `refreeze` |
| Facture `external` sans PDF, posée en SQL : `409` au téléchargement et à l'envoi ; brouillon : `INVOICE_NOT_VALIDATED` (AC6) | retirer la garde du rendu |
| Dévalider puis revalider, les deux origines ; pendant le brouillon, télécharger rend l'original et envoyer est refusé ; `pdfOrigin` à l'instantané (AC7) | vider toujours ; ne vider jamais |
| Client, date, prix, taux à base égale : détaché, `409` partout, aucun courriel, empreinte à l'audit, puis un autre PDF joint sans remplacer (AC7-bis) | ignorer chacun ; ne comparer que la base ; rendre l'origine à `kesh` |
| Rien, libellé, compte, échéance, ligne partagée : gardé ; facture de Kesh corrigée : rendue comme avant (AC7-bis) | détacher toujours |
| Original posé entre le rendu et la pose de Kesh, forcé par `pose` (`issued_invoice_pdf.rs:185`) : l'original est servi (AC8) | `freeze_pdf` sans ses deux gardes, PDF absent et origine `kesh` |
| Deux originaux différents, original contre dévalidation : le test tient lui-même le verrou de la facture pendant que l'autre part (AC8) | retirer le verrou de la facture |
| Original contre règlement : les deux aboutissent. Non-régression, comme le rejeu d'un interblocage, que rien ne provoque ici (AC8) | — |
| **[M1]** Avec `replace`, PDF de Kesh remplacé, original remplacé ; deux empreintes à l'audit (AC9) | ignorer `replace` |
| **[M1]** Remplacer sous exercice clos, postérieur clos, verrou : refusé ; décompte déposé : permis (AC9) | juger par `AttachDocument` |
| Sauvegarde puis restauration avec un original : mêmes octets, `external` gardé | — |
| Réimport d'une sauvegarde sans la colonne : `kesh` partout ; `External` refusé par le `CHECK` | `CHECK` sans `BINARY` |

## Gates ciblés

`cargo fmt`, `cargo clippy` sur le workspace. **La story touche une migration et un dépôt : gate complet**, même entre les
passes de revue. Frontend : `npm run check`, `lint-i18n-ownership`, `test:unit` pour les catalogues. E2E complet à la clôture.

## Captures

Aucune : aucun écran ne change.

## Limites

- Kesh ne lit pas le PDF : il ne vérifie ni le numéro, ni les montants, ni les mentions.
- **Après une dévalidation, l'original peut ne plus correspondre** à un libellé ou à une échéance corrigés : il reste, et l'envoi le
  joint tel quel. Le client, la date et les montants, eux, le détachent (AC7-bis). Kesh compare la facture à elle-même, jamais au
  PDF. Au manuel et au guide : vérifier l'original après toute correction. **[M1]** S'il ne correspond plus, on le remplace après la revalidation.
- **Original perdu pendant le brouillon** : il se rejoint après la revalidation, et le message du `410` le dit. Altéré, il se
  rejoint de même, mais la réponse est une erreur `500`, qui ne le dit pas.
- **Original altéré** : « Refiger » rend `INVOICE_PDF_INTEGRITY`, dont le message parle d'écarter le fichier puis de refiger. Pour un original,
  rejoindre le même fichier le répare ; le manuel le dit.
- **Mauvais fichier joint** : on le remplace, tant que l'exercice est ouvert et que Kesh ne l'a pas envoyé.
- **PDF remplacé dont le fichier manque ou est altéré** : rien à conserver, seule son empreinte reste à l'audit.
- **Le même, alors que l'écriture porte déjà ce contenu** : `replacedDocumentId` vaut `null`, sans désigner cette pièce.
- **Arrondi aux 5 centimes** : le réglage changé entre dévalidation et revalidation change le total sans modifier le brouillon ; l'original
  reste donc joint, à vérifier.
- **Dévalider détache le PDF remplacé** avec l'écriture : il passe aux pièces à rattacher, et ne revient pas seul.
- **[M1]** Un envoi **en cours** n'est pas encore marqué : un remplacement au même instant peut passer. `unvalidate` a la même
  limite.
- Rejoindre un original perdu alors qu'un compte est gelé complètement rend `409`, mais le fichier est déjà réparé sur le disque : il
  s'écrit avant la transaction, comme en 41-4a.
- Un PDF précédé d'octets parasites est refusé : `%PDF-` doit être en tête, comme partout dans Kesh.
- Jusqu'à la 115-2b, la fiche propose encore « Refiger » à un administrateur pour un original perdu ; Kesh refuse et dit pourquoi.
- Une facture en réalité émise ailleurs, mais envoyée par Kesh, garde le PDF de Kesh. Son original se joint à l'écriture, par
  l'Epic 41.
- Le fichier d'une requête refusée après la lecture préalable reste sur le disque, sans référence, comme en 41-4a.

## Fichiers

`kesh-db` : la migration et ses compagnons, `entities/invoice.rs`, `repositories/invoices.rs`. `kesh-api` :
`routes/invoice_original_pdf.rs` (neuf), `routes/journal_entry_documents.rs` (visibilité), `routes/issued_invoice_pdf.rs`,
`routes/invoices.rs`, `services/factures.rs`, `exports/csv_tables.rs`, `lib.rs`, `errors.rs`, `audit_labels.rs`, les tests qui
construisent une `Invoice`. Quatre catalogues, glossaire, guide de l'API, `securite.tex`.

*Croisement* : la TVA (Epics 86, 87) touche `invoices.rs`, `csv_tables.rs`, `factures.rs`, `lib.rs` et les migrations. Le
second arrivé garde les deux côtés et **recompte**.
La 80-2a (trois colonnes sur `invoices`) et la 70-5 (factures créées depuis un modèle) touchent la même table et le même dépôt.

## Dev Agent Record

Développée le 2026-12-26. Commits de code : `e674c6a06` (base et dépôt), `5a359b88d` (la route et les textes),
`746b528cb` ([M1]), `e162a2900` (montages de test) et sa mise en forme. Reprise de la revue P1 : `6c2e546d0`, `60db68c72`,
`1feea6799`, `ba97897df`. Amendement : `37a184d19`, `c1d0d08cb` (textes), `5d1557f34` (import manquant).

**Ce qui a tourné**
- **À `746b528cb`** : fmt, clippy (workspace) verts ; `kesh-db`, `kesh-api`, `kesh-i18n`, `kesh-reconciliation` et `kesh-report`
  entiers, 8335 sur 8340, 26 ignorés ; les 22 tests de `invoice_original_pdf_e2e` verts ; `npm run check`,
  `npm run lint-i18n-ownership`, Vitest 10915 (609 fichiers) verts.
- **Les cinq échecs.** Quatre dans `kesh-db` (`grouped_settlements`, `lettering_documents_backfill`) : les montages qui
  s'arrêtent avant cette migration ne posaient pas `pdf_origin`, que le dépôt lit ; corrigés dans `e162a2900`. Le cinquième,
  `piece_jointe_d_une_autre_societe_non_rendue` (`kesh-report`), **reste rouge et ne vient pas de cette story** : le test pose
  une pièce sur l'écriture d'une autre société, ce que `insert_in_tx` refuse désormais. Le test et le dépôt sont les mêmes
  sur `epic/41-pieces` ; à corriger là.
- **À `e162a2900`** : clippy (workspace) vert ; `kesh-db` entier, 2548 sur 2548, 3 ignorés. `fmt` y relevait une ligne, corrigée
  dans le commit suivant, sans autre changement ; `kesh-api` n'a pas été rejouée après `746b528cb`, seul un fichier de test de
  `kesh-db` ayant changé.
- **Mutations** à `746b528cb` : 24 sur 24 rouges, chacune sur son test (les 22 et 23 portent sur [M1]).
- **Reprise de la revue P1, à `1feea6799`** : fmt, clippy (workspace) verts ; `kesh-db` et `kesh-api` entiers, 7786 sur 7787, 25
  ignorés. L'échec, `le_vocabulaire_analytique_est_compte_analytique` (mot du manuel et du guide), est corrigé dans `ba97897df`. Mutations
  7, 16, 17, 22 et 25 à 32 : 12 sur 12 rouges.
- **Amendement, à `5d1557f34`** : fmt, clippy (workspace), `lint-i18n-ownership` verts ; `invoice_original_pdf_e2e` 27 sur 27 ; `kesh-db`
  et `kesh-api` entiers, 7791 sur 7791, 25 ignorés ; Vitest `src/lib/shared` 915 sur 915, le reste non rejoué.
- **Après les LOW de la P2**, sur la base commune `epic/115-base-tva` à `10454ab53` : clippy (workspace) vert ; nextest du workspace, 10762 sur
  10764, 43 ignorés. Les deux échecs, deux décomptes de tests à reporter, sont corrigés dans `7803a15fe` ; lot ciblé rejoué, 145 sur 145.
  Les 28 tests de `invoice_original_pdf_e2e` y sont verts.
- **À `a1d2f07ed`, le 2026-12-27** : fmt et clippy (workspace) verts ; nextest ciblé de `kesh-api`, `kesh-report` et `kesh-db`, 614 sur 614. Mutations de l'amendement (22, 23, 33 à 40) : 9 sur 10 rouges ; la 37, verte, est équivalente (ci-dessous).
- Non lancés : `gate-ci` et l'E2E complet, à la clôture de l'epic. PDF des manuels non régénérés.

**Écarts et choix**
- **Numéro de version** : le guide n'en porte aucun, et le manuel d'administration dit « la version qui suit la 0.30.0 » ; à
  nommer à la release.
- **Textes partagés reformulés** pour servir aux deux usages : facture non validée, compte gelé, fichier trop gros, champ répété.
  Celui de la suppression sous gel ne change que dans [M1].
- **« Déjà envoyée »** dit que le PDF envoyé reste celui de la facture : l'original peut lui-même avoir été envoyé par Kesh.
- **Le gel se juge avant le doublon** : un compte entièrement gelé refuse même de reposer un fichier perdu.
- `InvoiceResponse` expose `pdfOrigin`, non l'empreinte.
- Une facture externe sans PDF répond `INVOICE_ORIGINAL_PDF_MISSING` à « Refiger », comme au téléchargement.
- La course contre la dévalidation se joue par du SQL dans la transaction tenue ; aucun test ne provoque la reprise après un
  interblocage.
- **Amendement** : joindre une pièce et garder un PDF remplacé passent par la même fonction, `ajouter_sous_verrou` ; un fichier altéré
  est traité comme un fichier absent. À 50 pièces, un PDF déjà gardé ne demande pas de place.
- « Original posé avant la pièce » (mutation 37) est équivalente, la transaction annulant les deux : sortie du lot.
- `ecritures-comptables.tex`, « Pièces à rattacher », complété après la fusion de l'Epic 41.
- Le manuel dit « par l'API » jusqu'à la 115-2b.

## Notes de version

*(Changement additif ; une migration, non breaking.)* Le PDF d'origine d'une facture établie hors de Kesh se joint par l'API,
`PUT /api/v1/invoices/{id}/original-pdf` ; Kesh le sert et l'envoie tel quel à la place du sien, et le garde quand la facture
repasse en brouillon. `?replace=true` remplace un PDF déjà présent ; l'ancien devient une
pièce de l'écriture de vente (`replacedDocumentId`). Changer le client, la date ou un montant du brouillon détache l'original, à rejoindre après la validation. La réponse d'une facture et l'export CSV disent d'où vient
le PDF (`pdfOrigin`, `pdf_origin`).

## Change Log

- **2026-12-26 — validation P1** : 0 CRITICAL, 0 HIGH, 5 MEDIUM, 13 LOW, chaque prémisse relue au code. Les dix-huit sont
  corrigés, aucun écarté. L-4 et L-11 le sont par une limite écrite : juger le gel avant d'écrire le fichier, ou chercher
  l'en-tête plus loin dans le fichier, changerait des contrôles communs avec l'Epic 41. Migration réduite à `pdf_origin` et datée
  du 10 janvier 2027.
- **2026-12-26 — validation P2** : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW, tous corrigés : deux lignes de test pour le statut admis et
  pour le refus d'un autre PDF, non marquée M1 ; L-1 et L-2 par le message du `410` et deux limites ; L-3 à L-7 au
  tableau des tests et aux tâches.
- **2026-12-26 — validation P3, ciblée** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, tous corrigés (message du `410` juste aussi pour une
  facture annulée, limite bornée au fichier perdu, renvoi à la 115-2b). Validation terminée, `ready-for-dev`. Trend : 5 MEDIUM, puis 2, puis 0.
- **2026-12-26, développement** — la migration, la route, [M1] dans son commit, 22 tests d'API, 24 mutations rouges. Statut
  `review`.
- **2026-12-26, revue de code P1** : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW, tous corrigés dans la story. M-1 : changer le client, la date ou
  un montant détache l'original (AC7-bis).
- **2026-12-26, amendement développé** — le PDF remplacé devient une pièce de l'écriture ; trois tests neufs à `invoice_original_pdf_e2e`, un
  à `admin_full_import_e2e`. Mutations et passe ciblée à faire.
- **2026-12-26, revue de code P2, ciblée** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW, tous repris (deux tests, trois textes, deux limites). Epic 41 fusionné.
- **2026-12-27** — lot ciblé vert et mutations de l'amendement jouées, à `a1d2f07ed`. Statut `done` ; `gate-ci` et E2E complet à la fin de l'epic.
