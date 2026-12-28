# Story 41-4a : joindre, rattacher, effacer — les routes

Status: done

*Fiche rédigée le 2026-12-25. Epic 41 (`planning-artifacts/epic-41-pieces-justificatives.md`), issue #235. Aucune
migration. Dépend de 41-1 (`document_response`), 41-2 (les deux gestes) et 41-3 (la table). Code lu sur `f2859c9e2`.
Commits `refs #235`. La version 4 du modèle est acceptée par le mainteneur.*

## Story

En tant que comptable, je veux joindre un fichier à une écriture, le relire, l'effacer, ou le rattacher quand son écriture
a disparu, afin que mes livres et leurs preuves restent ensemble.

## Les cinq routes

| Route | Qui | Réponse |
|---|---|---|
| `POST /api/v1/journal-entries/{id}/documents`, `multipart`, un champ `file` | Comptable, Administrateur, clé `read-write` | `201`, ou `200` si l'écriture porte déjà ce contenu : `{ document, duplicate }` |
| `GET /api/v1/journal-entry-documents` | tout rôle, clé `read` | `200`, le tableau des pièces à rattacher, par `id` |
| `GET /api/v1/journal-entry-documents/{docId}` | tout rôle, clé `read` | les octets, attachée ou non |
| `POST /api/v1/journal-entry-documents/{docId}/attach`, `{ "journalEntryId" }` | comme joindre | `200`, `{ document, duplicate }` |
| `DELETE /api/v1/journal-entry-documents/{docId}` | comme joindre | `204` |

`document` : `{ id, journalEntryId, fileName, sizeBytes, contentType, sha256, uploadedAt, formerEntry }`. `formerEntry` vaut
`{ number, date, description }` pour une pièce à rattacher, `null` sinon.

| Code | Statut | Quand | `details` |
|---|---|---|---|
| `JOURNAL_ENTRY_DOCUMENT_NOT_FOUND` | 404 | pièce inconnue, ou d'une autre société | `documentId` |
| `JOURNAL_ENTRY_DOCUMENT_GONE` | 410 | fichier absent ou altéré | `documentId` |
| `JOURNAL_ENTRY_DOCUMENT_FROZEN` | 409 | un gel refuse le geste | `cause`, de la forme de `editPermission` |
| `JOURNAL_ENTRY_DOCUMENT_ALREADY_ATTACHED` | 409 | rattacher une pièce qui a une écriture | `documentId`, `journalEntryId` |
| `JOURNAL_ENTRY_DOCUMENT_LIMIT` | 409 | l'écriture a 50 pièces | `limit` |
| `JOURNAL_ENTRY_DOCUMENT_TOO_LARGE` | 413 | plus de 10 Mio | `maxBytes` |
| `JOURNAL_ENTRY_DOCUMENT_INVALID` | 400 | fichier vide ; champ `file` absent ou répété ; champ inconnu ; `multipart` absent ou illisible | `field`, `null` si aucun champ n'est en cause |

Une **écriture** inconnue ou d'une autre société rend `404 NOT_FOUND`, comme son détail. Un corps d'`attach`
mal formé rend `400 VALIDATION_ERROR`, comme ailleurs. Effacer une pièce que d'autres
gestes changent sans cesse d'écriture rend, après trois tours, `409 OPTIMISTIC_LOCK_CONFLICT`, code existant.

## Prémisses vérifiées au code

1. `routes/vat_return_documents.rs` est le précédent : borne de 10 Mio (`:69`) et enveloppe de 64 Kio, lecture du
   formulaire, lecture préalable avant d'écrire le fichier, fichier écrit **une fois** hors du rejeu,
   `retry_app_on_deadlock` (`:438`), empreinte vérifiée à la lecture. Il ne se copie pas pour les types : il en refuse,
   cette route non.
2. La limite de la requête se pose sur la route (`lib.rs:866-877`, `DefaultBodyLimit`). Le `GET` du même chemin existe dans
   un autre routeur (`lib.rs:1522-1527`), comme pour les pièces de TVA (`:1646-1655`).
3. `detect_signature` (`document_storage.rs:140`) reconnaît PDF, PNG et JPEG à leurs octets et rien d'autre.
   `store_document` (`:356`) refuse un contenu vide et une extension qui n'est pas de un à huit caractères alphanumériques.
4. `nom_d_origine` du précédent (`vat_return_documents.rs:198`) coupe la **fin** du nom, donc l'extension, par
   `truncate_bytes` (`provider_imports.rs:883-889`).
5. `lock_entries_and_lines_in_tx` tient une écriture absente pour une incohérence, donc un `500`
   (`project_reassignment.rs:192-198`) ; `entry_gel_facts_in_tx` (`:442`) lit les gels, en verrouillant exercices, comptes
   et décomptes dans cet ordre.
6. Trois inventaires se comptent à la main : les écrivains du dossier (`document_storage.rs:974-981`, trois) ; les routes
   à verbe mutant (`tests/audit_route_registry.rs`, 195 dans `lib.rs`, dont 187 tracées ; 159 sans écriture au journal ;
   47 rejouées parmi elles) ; les actions et entités d'audit (`audit_labels.rs`), que
   `tests/audit_label_registry.rs` compare à ce que le code écrit, **en toutes lettres**.
7. **Le manuel d'administration donne le compte des routes** (`securite.tex:156`), et un test le compare au registre.

## Critères d'acceptation

- **AC1 — Joindre** n'importe quel type de fichier. Le contenu décide du stockage et du type rendu : PDF, PNG, JPEG, ou
  `.bin` servi `application/octet-stream`, HTML, SVG et XML compris, quels que soient le nom et le type annoncés.
- **AC2 — Rien ne s'écrit pour rien.** Requête mal formée, trop grosse, ou écriture inconnue : ni ligne, ni fichier, ni
  trace.
- **AC3 — Nom.** Sans caractère de contrôle, invisible ni de sens d'écriture, rogné, au plus 255 octets **en gardant l'extension**, coupé entre deux
  caractères. Une extension de plus de 16 octets n'en est pas une : le nom se coupe à la fin. Vide, il devient `piece.<ext>` ; réduit à
  une extension, `piece` la précède.
- **AC4 — Lire** rend les octets joints, par `document_response` : `attachment`, `nosniff`, nom d'origine. Fichier absent ou
  altéré : `410`. Joindre de nouveau le même fichier à la même écriture le répare et rend `200`.
- **AC5 — Gels.** Joindre et rattacher demandent `attachDocument` à l'écriture cible, effacer demande `deleteDocument` à
  celle de la pièce, **par le moteur seul**. Un refus dit la cause qu'annonce `editPermission`, et ne change rien. Une pièce
  à rattacher s'efface toujours.
- **AC6 — Ordre des réponses** pour joindre et rattacher : écriture inconnue, pièce inconnue, pièce déjà rattachée, gel,
  doublon, borne de 50. Un doublon à la cinquantième pièce rend donc `200`, **au rattachement aussi**, et un doublon sous
  gel complet `409`.
- **AC7 — Rattacher** vide le contexte de l'ancienne écriture. Si la cible porte déjà ce contenu, la pièce à rattacher
  disparaît et `document` est celle qui reste, `duplicate: true`.
- **AC7-bis — Doublon.** Le `200` de joindre rend la pièce existante, `duplicate: true`, sans ligne ni audit de plus. Une
  violation d'unicité (1062) rend la même réponse que le doublon trouvé d'avance, pour joindre et pour rattacher, jamais un
  `500`.
- **AC8 — Effacer** supprime la ligne. Le fichier reste sur le disque, et sort de la sauvegarde suivante si rien d'autre ne
  le référence.
- **AC9 — Audit** dans la même transaction, attribué à l'utilisateur ou à la clé, sur l'entité **`journal_entry_document`**
  (l'identifiant de la pièce) : `journal_entry.document_added`, `.document_attached`, `.document_deleted`. Le détail porte
  nom, taille, empreinte, écriture ; les deux derniers, l'ancienne écriture quand il y en a une ; l'effacement d'un
  doublon, la pièce gardée. Un doublon joint n'écrit rien.
- **AC10 — Concurrence.** Aucune course ne dépasse 50 pièces, n'efface sous un gel, ni ne laisse une pièce sans écriture et
  sans contexte. Un interblocage est rejoué, comme partout. **Une exception** : un verrou de période posé pendant
  l'effacement même peut ne pas être vu, comme à la suppression d'une écriture.
- **AC11 — Droits** du tableau ; rien n'est exposé au serveur MCP ; l'écriture garde sa `version`.
- **AC12** — Aucune route existante ne change.

## Tâches

- [x] **T0** — Relire les lignes citées à la tête de la branche ; relever les comptes de la prémisse 6 à la source.
- [x] **T1 — Tests rouges** (tableau ci-dessous).
- [x] **T2 — Dépôt** `journal_entry_documents.rs` : trouver une pièce avec et sans verrou, trouver un doublon, compter,
  lister les pièces à rattacher, rattacher, effacer. Toutes filtrent sur la société. **Trois contrôles venus de la revue de
  code de la 41-3**, que la base n'impose pas :
  - **Société** : `insert_in_tx` et le rattachement vérifient, sous le verrou de l'écriture, que sa société est celle de la
    pièce. Une ligne qui les mêlerait échapperait au détachement (`detach_in_tx` filtre sur la société) et sortirait dans
    le CSV de l'autre société. Test : l'écriture d'une autre société, joindre et rattacher, `404` et aucune ligne.
  - **Verrous du détachement** : `detach_in_tx` s'exécute à chaque suppression d'écriture, même sans pièce ; en
    `REPEATABLE READ`, son `UPDATE` peut poser des verrous d'intervalle qu'une jonction concurrente attendrait. Lire son
    plan d'exécution, puis éprouver une suppression d'écriture contre une jonction à une **autre** écriture : les deux
    aboutissent, au besoin par le rejeu d'interblocage, sans `500`.
  - **Nom et chemin** : les `CHECK` de la table n'ôtent que les espaces (`TRIM`), un nom fait de tabulations les passe.
    C'est le nettoyage de l'AC3 qui tient la règle ; le cas entre au test des noms.
- [x] **T3 — Routes** `routes/journal_entry_documents.rs` et `lib.rs`. L'ordre des verrous est celui de la suppression : l'écriture
  et son exercice par une lecture verrouillante propre (absente : `404`), les exercices postérieurs, ses lignes, les faits des gels, la pièce. Les faits lus, on
  juge dans l'ordre de l'AC6. **Rien ne se lit dans la transaction avant le verrou de l'écriture.**
  - **La borne du verrou de période** est reçue par `entry_gel_facts_in_tx`, qui ne la lit pas. La lire **sans verrou**,
    dans la transaction, **après** le verrou de l'écriture, comme `journal_entries.rs:3381`. Ne pas prendre
    `lock_company_sentinel_in_tx` : elle mettrait tous les gestes de la société à la file.
  - **Effacer** lit la pièce avant la transaction. Attachée : l'écriture d'abord, puis la pièce relue verrouillée. À
    rattacher : la pièce seule, verrouillée. Si l'écriture a disparu, ou si la pièce a changé
    d'écriture, on recommence. Pièce disparue : `404`.
  - **Deux boucles emboîtées, pour effacer.** Dehors, trois tours au plus : lire la pièce, puis appeler
    `retry_app_on_deadlock` (`retry.rs:40`). Dedans, la transaction du tour, neuve à chaque essai, trois essais en tout
    sur interblocage. « À recommencer » est une **valeur** rendue par la transaction, annulée, non une erreur. Après le
    troisième tour : `409 OPTIMISTIC_LOCK_CONFLICT`, rien n'est effacé, aucun audit. Un interblocage qui survit à ses trois
    essais sort aussitôt, en `500` comme sur toutes les routes (`errors.rs:9783`) ; il n'ouvre pas un tour de plus.
  - **Joindre et rattacher** n'ont que le rejeu d'interblocage.
  - **Rattacher** : la règle « encore à rattacher » tient à la pièce lue verrouillée ; l'`UPDATE` ne la répète pas.
  - **1062**, pour joindre et rattacher : sous le verrou de l'écriture, la recherche du doublon suffit ; par défense, une
    violation d'unicité est rattrapée, comme dans `vat_return_documents.rs` (`enregistrer_piece_in_tx`). L'instruction seule
    a échoué, la transaction continue. Le doublon se relit par une lecture **verrouillante** (une lecture simple, sur l'image
    déjà prise, ne le verrait pas), puis suit le chemin du doublon trouvé d'avance : au rattachement, la pièce à rattacher
    disparaît et l'audit l'écrit (AC7, AC9).
  - Le fichier s'écrit une fois, hors du rejeu, après une lecture préalable de l'écriture. Le type servi vient de
    l'extension du chemin.
  - Le formulaire se reçoit en `Result<Multipart, MultipartRejection>` : `Multipart` nu laisserait axum répondre un `400`
    sans code. Le corps d'`attach` passe par l'extracteur maison (`extractors.rs`).
  - `GET` et `DELETE` de `/journal-entry-documents/{docId}` sont dans deux routeurs : même nom de paramètre, sinon leur
    réunion échoue au démarrage.
- [x] **T4 — Glossaire, puis erreurs.** D'abord `docs/i18n-glossaire.md`, avant tout catalogue, deux termes : **pièce**
  (*Beleg*, *documento*, *document*, relevés à `vat-returns-documents-none`) et **à rattacher** (*zuzuordnen*, *da collegare*,
  *to link*, d'après `reconciliation-link-button-label`). Puis sept codes. Le message du gel nomme le geste et la cause : une phrase pour joindre (gel complet),
  quatre pour effacer (exercice clos, exercice postérieur clos, verrou, gel complet), chacune disant quoi faire. Quatre
  catalogues.
- [x] **T5 — Inventaires** : les écrivains, trois à quatre ; `audit_labels.rs`, trois actions et une entité, à leur place
  dans l'ordre alphabétique, et leurs libellés dans les quatre catalogues ; le registre des routes, trois de plus, tracées,
  sans écriture au journal, rejouées, avec le commentaire du point (vi), et le total avec les routes de test, 200 à 203, à
  ses deux endroits (`:1535`, `:2025`) ; `docs/manual/fr/chapitres/administration/securite.tex:156`, deux phrases que le
  test contrôle : « 190 des 198 » et « 190 + 3 + 5 = 198 ».
- [x] **T6 — `docs/api-external.md`** : les cinq routes, après les justificatifs (`:2116`) ; leurs codes au § 10 ; les deux
  lectures **et** les trois écritures aux deux colonnes du tableau des droits (`:244`) ; le gel complet (`:2464`) refuse aussi de joindre et d'effacer une pièce.
  Deux phrases laissées par la 41-2, à « Modifier une écriture » : remplacer « les routes de ces gestes suivent dans la même
  version » par un renvoi aux routes ; et, là où le guide dit que le refus HTTP d'un gel de compte reste `409 ACCOUNT_FROZEN`,
  ajouter que joindre et effacer rendent `409 JOURNAL_ENTRY_DOCUMENT_FROZEN` pour tout gel. Même complément à la
  documentation de `Gel::code` (`freezes.rs`).
- [x] **T7 — Gates**.

Le manuel de l'utilisateur se complète en 41-5, avec les écrans.

## Tests et mutations

Tous **neufs**, dans `kesh-api/tests/journal_entry_attachments_e2e.rs`, sauf mention. Modèle : `vat_return_documents_e2e.rs`.
**`journal_entry_documents_e2e.rs` existe déjà** (les justificatifs) : il reste **inchangé** et vert, c'est la preuve de
l'AC12.

| Test | Mutation qui doit le faire rougir |
|---|---|
| PDF, PNG, JPEG, HTML nommé `.pdf`, XML, SVG : extension et type rendu | **M1** `detect_content_kind` au lieu de `detect_signature` ; **M2** type tiré du nom |
| Requêtes refusées (sans en-tête `multipart` et corps d'`attach` illisible compris) et écriture inconnue : code, ni ligne, ni fichier, ni trace | **M3** écrire le fichier avant la lecture préalable |
| Taille : exactement 10 Mio, `201` ; un octet de plus, puis 200 Kio de plus, `413` et `maxBytes`, ni fichier ni ligne | **M19** retirer `DefaultBodyLimit` de la route : la limite d'axum, 2 Mo, s'applique |
| Nom de 300 octets accentué, `a.` suivi de 300 caractères, nom de contrôle, nom absent (unitaire, dans la route) | **M4** `truncate_bytes` sur le nom entier |
| Lecture : octets, en-têtes ; fichier retiré puis altéré : `410` ; joint de nouveau : `200`, relisible | **M5** retirer la comparaison d'empreinte |
| Une case par gel et par geste, comparée à `editPermission` de la même écriture ; **rattacher** jugé comme joindre, sur la cible | **M6** effacer demande `AttachDocument` ; **M20** `attach` ne juge pas les gels |
| Pièce à rattacher dont l'ancienne date est dans un exercice clos ou sous le verrou : effacée | **M7** juger `former_entry_date` |
| Cinquante pièces : la suivante `409`, un doublon `200` ; doublon sous gel complet : `409` ; joindre et rattacher | **M8** compter avant de chercher le doublon |
| Effacer, et rattacher un doublon : le fichier est encore sur le disque | **M21** effacer aussi le fichier |
| Rattacher : contexte vidé ; doublon, une seule pièce reste ; déjà rattachée `409` ; cible inconnue `404` | **M9** ne pas vider `former_…` ; **M10** ne pas chercher le doublon au rattachement |
| Audit : action, entité, acteur, détail, pour chaque geste et pour le doublon ; l'audit mis en panne (déclencheur, comme `tests/common/panne_de_base.rs`), rien ne change | **M11** auditer après la validation de la transaction |
| Rôles, clés, autre société, pour chaque route ; `version` inchangée | **M12** retirer le filtre de société d'une lecture |
| **Course** : effacer pendant que l'exercice se clôt. Une transaction de test tient l'exercice, le clôt, valide : `409`, la pièce reste | **M13** juger sur la lecture de l'écran (`Lecture::Conseil`) au lieu d'`entry_gel_facts_in_tx` |
| **Course** : effacer pendant que l'écriture disparaît. Une transaction de test tient l'écriture, la supprime après `detach_in_tx`, valide : `204`, sans gel | **M14** rendre `404` quand l'écriture a disparu |
| **Course** : effacer une pièce à rattacher pendant qu'on la rattache. Une transaction de test tient la pièce, la rattache à une écriture d'un exercice clos, valide : `409` du gel, la pièce reste | **M18** ne pas comparer l'écriture relue à celle qui a été lue |
| **Course** : deux rattachements d'une pièce à deux écritures : un `200`, un `409` ; deux fichiers différents à la quarante-neuvième pièce : un `201`, un `409` | **M15** pièce lue sans verrou ; **M16** compter avant le verrou de l'écriture |
| **Course** : joindre, puis rattacher, pendant que l'écriture cible disparaît : `404`, aucune pièce attachée | **M17** `lock_entries_and_lines_in_tx` sans lecture préalable |
| *Ajoutées au développement et en revue* | |
| Audit et rattachement ; liste des pièces à rattacher ; fichier du doublon rattaché | **M11b** auditer le rattachement après la validation ; **M12b** liste sans filtre de société ; **M21b** effacer le fichier du doublon |
| Pièce et écriture de deux sociétés, au dépôt (`kesh-db/tests/journal_entry_documents_detach.rs`) | **M22** joindre, **M23** rattacher sans contrôle de la société |
| Joindre ne retient pas les lignes d'une autre écriture | **M24** lire les lignes sans `FORCE INDEX` |
| **Course** : joindre à la dernière écriture pendant une création, dans le même exercice, puis dans le suivant | **M25** l'écriture seule verrouillée d'abord ; **M26** exercices postérieurs verrouillés après les lignes |
| Noms : sens d'écriture et invisibles ; réduit à une extension (unitaire) | **M27** ne retirer que les contrôles ; **M28** garder `.pdf` |

- **Montage des courses à deux requêtes** : tenir un verrou commun (l'exercice pour M15, l'écriture pour M16), attendre les
  deux par `kesh_db::test_fixtures::attendre_des_requetes_en_cours`, avec
  `au_moins = 2`, puis relâcher ; précédent `invoice_settlement_response_e2e.rs:779`. Lancées ensemble sans cela, elles peuvent se suivre et ne rien prouver.
- **Joindre contre clore** n'a pas de test : joindre est permis avant comme après.
- Non testés : le `409` après trois tours et la violation d'unicité rattrapée, qu'aucun montage déterministe n'atteint sans
  code propre au test.

Contenus fictifs seulement.

## Gates ciblés

- `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings`.
- **La story touche un dépôt : gate complet** à chaque passe de revue qui touche `kesh-db`. Une passe qui ne touche que
  `kesh-api` : `cargo nextest run -p kesh-api -E 'binary(journal_entry_attachments_e2e) |
  binary(journal_entry_documents_e2e) | binary(edit_permission_e2e) | binary(audit_route_registry) |
  binary(audit_label_registry) | binary(audit_acteur_garde) | binary(date_du_jour_garde) |
  binary(dates_recues_garde) | binary(admin_pat_denied_e2e) | binary(mcp_gardes_lexicales) | binary(textes_coherents)'`, et
  `cargo nextest run -p kesh-api --lib` pour les tests unitaires de la route, d'`errors.rs` et de `document_storage`.
- Frontend : `npm run lint-i18n-ownership` et `npm run test:unit`, pour les catalogues. E2E complet à la clôture.

## Captures

Aucune : aucun écran ne change. Les textes d'erreur sont relus dans les quatre langues.

## Limites

- Le fichier d'une requête refusée **après** la lecture préalable (gel, borne) reste sur le disque, sans référence : même
  sort que pour les pièces de TVA. La purge est hors de l'epic.
- MariaDB 10.11, la version épinglée. Avec l'isolation stricte par défaut des versions 11.6 et suivantes (#669), une
  relecture verrouillée pourrait échouer autrement : à revoir au changement de version, avec les autres routes.
- Kesh n'inspecte pas le contenu. Une pièce s'efface de Kesh, non du disque ni des sauvegardes antérieures.
- `GET /journal-entries/{id}/documents` ne montre pas encore ces pièces : 41-4b. Les deux sortent dans la même release.

## Fichiers

`kesh-db/src/repositories/journal_entry_documents.rs`, `letterings.rs` (`books_locked_through` rendue publique),
`project_reassignment.rs` (le `FORCE INDEX`) ; `kesh-core/src/accounting/freezes.rs` (documentation) ;
`kesh-api/src/routes/journal_entry_documents.rs` (neuf),
`routes/mod.rs`, `lib.rs`, `errors.rs`, `audit_labels.rs`, `document_storage.rs` (l'inventaire) ;
`kesh-api/tests/journal_entry_attachments_e2e.rs` (neuf), `audit_route_registry.rs` ;
`kesh-db/tests/journal_entry_documents_detach.rs` ; quatre catalogues ;
`docs/api-external.md`, `docs/i18n-glossaire.md` ; `securite.tex`.

*Croisement* : 41-4b touche aussi `docs/api-external.md`, comme la 114-1 de la 0.29.1 ; la 114-3 touche `errors.rs`. Garder
les deux côtés. Toute branche qui ajoute une route mutante change les mêmes
comptes : le second arrivé **recompte**.

## Dev Agent Record

Développée le 2026-12-26. Commits de code : `b6a89ff36`, `57e91efa6`, `5d6802495`, `80cec0efa`, `6990ba3f8`.

**Ce qui a tourné**
- **Gate complet à `80cec0efa`** : fmt, clippy (workspace) verts ; nextest 9973 sur 9973, 39 ignorés.
- **À `6990ba3f8`**, qui ne change ensuite en production que le repli du nom et des commentaires : fmt, clippy (workspace)
  verts ; tests ciblés, `kesh-db` 14 sur 14, `kesh-api` 326 sur 326 ; Vitest 10915 (609 fichiers). Pas de second gate complet.
- **Mutations** : 31 au total, toutes rouges au moins une fois sur leur test. M4, M15, M24 à M28 à `6990ba3f8` ; M6, M10,
  M12, M12b, M13, M14, M16, M17, M18, M20, M22, M23 à `80cec0efa` ; les autres à `57e91efa6` seulement.
- `npm run lint-i18n-ownership` à la première version du code. `gate-ci` et l'E2E complet : à la clôture de l'epic.

**Écarts et choix**
- **Ordre des verrous** : celui de la suppression, non « l'écriture puis ses lignes » de la première fiche (revue P1, L1).
- **`FORCE INDEX`** dans `lock_entries_and_lines_in_tx`, qui sert aussi le changement de compte analytique d'une facture : même
  résultat, moins de lignes verrouillées. Quand l'écriture porte une grande part des lignes de la table, MariaDB parcourait
  la clé primaire et les verrouillait toutes. Avant ce correctif, `course_supprimer_une_ecriture_contre_joindre_a_une_autre`
  a rendu quelques `500` à joindre, vus pendant des mutations sans rapport ; la cause est probable, **non établie**. Ce test,
  rejoué seul 40 fois à `80cec0efa`, est vert 40 fois.
- **M10** est tuée par le test de la borne de 50 : ailleurs, la défense du 1062 rend la même réponse.
- **M13** lit l'exercice avant le verrou : après lui, une lecture ordinaire verrait déjà la clôture.
- **`detach_in_tx`** : par `EXPLAIN`, son `UPDATE` prend l'index de l'empreinte ou, quand la société a très peu de pièces, celui de
  la société ; il fait alors attendre une jonction à une autre écriture, sans cycle trouvé. Laissé tel quel.
- Cinq textes pour `JOURNAL_ENTRY_DOCUMENT_INVALID`, un par motif.
- **Voulu** : joindre à une écriture d'un exercice clos verrouille aussi les exercices postérieurs ouverts, jusqu'au premier
  clos, comme la suppression ; une attente plus large, aucun refus.
- Des cycles hérités restent possibles, rejoués : dépôt d'un décompte de TVA, dévalidation d'une facture fournisseur annulée,
  règlement.

## Notes de version

*(Changement additif.)* Cinq routes : joindre un fichier de tout type, jusqu'à 10 Mio, à une écriture, le relire,
l'effacer, lister les pièces dont l'écriture a disparu et les rattacher. Effacer est refusé dans un exercice clos ou une
période verrouillée.

## Change Log

- **2026-12-25** — Fiche rédigée.
- **2026-12-25, validation P1** (complète) — 0 CRITICAL, 0 HIGH, 4 MEDIUM, 14 LOW, corrigés. Les MEDIUM : le fichier de
  tests existait déjà et doit rester inchangé ; une mutation équivalente, et la course qu'elle devait garder sans test ;
  la lecture de la borne du verrou de période, non dite ; un formulaire illisible aurait rendu un `400` sans code.
- **2026-12-25, validation P2** (complète) — 0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW, corrigés. Les MEDIUM : la borne de 10 Mio
  sans test, et le gel au rattachement non prouvé, avec une mutation équivalente. Signal de découpage : même sévérité qu'en
  P1, mais défauts d'origine distincts, en nombre décroissant ; la fiche ne se découpe pas.
- **2026-12-25, passe ciblée P3** (la correction de P2) — 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW : **validation terminée**.
  Les LOW sont corrigés dans le texte.
- **2026-12-25, version 4 acceptée par le mainteneur** — précisions demandées : la réponse d'*Effacer* après le dernier tour et
  l'emboîtement des boucles (T3) ; le `200` et le 1062 (AC7-bis), qui se rattrape désormais au rattachement aussi ; les deux
  termes au glossaire (T4). Passe ciblée P4 sur ces changements : 0/0/0/8 sur l'ensemble des fiches, corrigés ; ici, la
  relecture verrouillante après un 1062 et le compte des essais. **Validation terminée.**
- **2026-12-26, après la revue de code de la 41-3** — trois contrôles ajoutés à T2 : société de l'écriture égale à celle de
  la pièce, verrous du détachement contre une jonction concurrente, nom fait de caractères blancs.
- **2026-12-26, développement** — cinq routes, 23 tests d'API, un test au dépôt, deux tests unitaires.
- **2026-12-26, revue de code P1** (complète, sur `5d6802495`) — 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW, corrigés dans
  `80cec0efa` : exercice avant les lignes, noms sans caractères cachés, vocabulaire, guide, fiche.
- **2026-12-26, revue ciblée P2** (sur `80cec0efa`) — 0 CRITICAL, 0 HIGH, 3 MEDIUM, 4 LOW. Les MEDIUM : trois tests de
  concurrence ne tuaient pas leur mutation (M15, M24, M26) ; montages déterministes dans `6990ba3f8`. L1, L2 et L4 corrigés ; L3 :
  comportement voulu, écrit ci-dessus. `6990ba3f8` reste à relire en passe ciblée.
- **2026-12-26, revue ciblée P3** (sur `6990ba3f8`) — 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW : boucle terminée. Les LOW L1 à L4
  (motif d'attente d'un test, commentaires de tests, replis du nom au guide d'API) sont repris par la 41-6 ; L5, antérieur et
  hors périmètre (nettoyage du nom dans les autres dépôts), se trace à la fin de l'epic. Le dernier nextest complet porte sur
  `80cec0efa` ; le gate complet de la tête se joue à la fin de l'epic.
