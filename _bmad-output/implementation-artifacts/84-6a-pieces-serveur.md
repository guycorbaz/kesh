# Story 84-6a : Les pièces du dépôt, côté serveur

Status: done

*Epic 84 « Les décomptes TVA déposés » (TVA-4 de la conception). Fiche écrite le 2026-12-07 en mode non
interactif ; les choix sont écrits sous « Choix autonomes et questions produit » (C-6a-k, Q-6a-k), à reporter au
registre par l'orchestrateur. Story déjà découpée au kickoff (C-0-6) : l'écran est 84-6b. **Périmètre réduit à la
validation P2 par C-0-11** (registre) : la référence RF, le montant confirmé, `PUT …/payment`, le contrôle ISO 11649
et la proposition par la lecture du texte du PDF sortent de la story et rejoignent « Comptabiliser et payer » (#397,
hors epic, C-0-3).*

## Story

En tant que **Comptable ou Administrateur** d'une société assujettie,
je veux **joindre à un décompte TVA déposé le XML envoyé, le PDF rendu par le portail de l'AFC et toute autre pièce
reçue**,
afin que **chaque dépôt soit conservé avec ses pièces pendant le délai légal (art. 70 al. 2-3 LTVA) et restauré avec
elles par la sauvegarde complète**.

## Contexte

- **Conception § 6.2** : chaque dépôt garde à part le XML envoyé, le PDF du portail (un seul PDF de trois pages :
  données, partie paiement avec l'IBAN de l'AFC et la référence SCOR, formulaire) et toute autre pièce. Pièces
  emportées par le `.keshbackup`. Aucune suppression (conservation 10 ans, 20 ans pour les immeubles : art. 70
  al. 2-3 et 42 al. 6 LTVA ; `droit-tva.md` § 8). La demande de la référence RF et du montant, et leur préremplissage
  par la lecture du PDF (une proposition), sont de « Comptabiliser et payer » (C-0-11).
- **Registre** : C-0-5 et Q-0-1 (table propre `vat_return_documents`, l'Epic 41 n'étant pas livré ; #1609 en
  référence du modèle des pièces) ; C-0-2 (la table naît dans la migration unique de 84-1) ; C-0-3 (comptabiliser et
  payer hors de l'epic : les pièces ne deviennent pas encore justificatifs d'une écriture) ; **C-0-11** (RF, montant
  et proposition sortis) ; C-0-8 et C-0-13 (ordre des verrous, rangs 1 à 5 de la table des interfaces de
  l'harmonisation) ; C-0-10 (`VAT_RETURN_NOT_FOUND`) ; C-0-16 (transition `reopened → filed` au dépôt d'une
  concordance, à l'inventaire de l'AC-16).
- **Noms partagés** (fichier d'epic) : table `vat_return_documents` (`vat_return_id`, `company_id`, `kind`
  `xml_sent|portal_pdf|other`, `storage_path`, `original_filename`, `mime_type`, `size_bytes`, `sha256`,
  `uploaded_at`, `uploaded_by`) ; colonne `vat_returns.xml_sha256` ; routes `GET|POST /{id}/documents`,
  `GET /{id}/documents/{docId}` ; audit `vat_return.document_added` ; code `VAT_RETURN_IMMUTABLE` (suppression d'un
  dépôt, 84-3a). **Les colonnes `vat_returns.rf_reference`, `amount_due` et la route `PUT /{id}/payment`, l'audit
  `vat_return.payment_set` ne sont plus de cette story** : les colonnes restent déclarées par la migration de 84-1,
  `NULL` et inertes, aucun code de 84-6a ne les lit ni ne les écrit.
- **Écarts aux noms partagés, motivés** : codes de refus neufs propres à cette story (`VAT_RETURN_NOT_FILED`,
  `VAT_DOCUMENT_INVALID_TYPE`, `VAT_DOCUMENT_TOO_LARGE`, `VAT_RETURN_DOCUMENT_NOT_FOUND`,
  `VAT_RETURN_DOCUMENT_GONE`) — le fichier d'epic ne liste que les refus du gel et du dépôt ; et **aucune route de
  suppression de pièce** au lieu d'un `409 VAT_RETURN_IMMUTABLE` (C-6a-4).

## Acceptance Criteria

### Dépôt d'une pièce — `POST /api/v1/vat-returns/{id}/documents`

1. **AC-1 — Forme.** Requête `multipart/form-data` à deux champs : `kind` (texte : `xml_sent`, `portal_pdf` ou
   `other`) et `file` (le fichier, avec son nom d'origine). Un champ manquant, un `kind` hors liste, un champ inconnu
   ou un second `file` → `400 VALIDATION_ERROR`, message qui nomme le champ. Fichier vide → `400 VALIDATION_ERROR`.
2. **AC-2 — Taille bornée.** Au-delà de `VAT_DOCUMENT_MAX_BYTES` (10 Mio), déclarée **une seule fois**, sous cette
   forme exacte, dans `crates/kesh-api/src/routes/vat_return_documents.rs` :
   `pub(crate) const VAT_DOCUMENT_MAX_BYTES: usize = 10 * 1024 * 1024;` (la garde Vitest de 84-6b lit cette ligne ;
   aucune copie ailleurs, la couche de `lib.rs` l'importe) → `413 VAT_DOCUMENT_TOO_LARGE`, que le dépassement soit vu par la couche `DefaultBodyLimit`
   de la route (borne + 64 Kio d'enveloppe multipart) ou par le contrôle du handler sur les octets reçus. Rien n'est
   écrit (ni fichier ni ligne).
3. **AC-3 — Type contrôlé par le contenu, jamais par le nom ni par le `Content-Type` du client.**
   - `xml_sent` : XML **bien formé** en UTF-8 (BOM toléré), un seul élément racine, aucune déclaration `DOCTYPE` ;
     « bien formé » = lu jusqu'à la fin par `quick-xml` avec la vérification des balises fermantes active (réglage
     par défaut, posé explicitement) et **toute erreur d'échappement ou d'entité non définie comptée comme mal
     formé** : `quick-xml` rend les textes et valeurs d'attribut **bruts** à la lecture d'événements, et ne signale
     une entité inconnue qu'au déséchappement, que le contrôle doit donc **appeler explicitement** — sur chaque
     texte, `quick_xml::escape::unescape` (patron `kesh-import/src/camt053/mod.rs:359`), sur chaque valeur
     d'attribut, `Attribute::unescape_value` (quick-xml 0.42) ; une erreur de l'un ou de l'autre est un XML mal
     formé ; enregistré `application/xml`, extension `xml`.
   - `portal_pdf` : commence par `%PDF-` ; `application/pdf`, `pdf`.
   - `other` : PDF, PNG ou JPEG reconnus aux octets de tête (règle partagée, AC-12), ou XML bien formé selon la règle
     ci-dessus ; le type enregistré est celui **détecté**.
   - Sinon → `400 VAT_DOCUMENT_INVALID_TYPE`, `details: { kind, detected }` (`detected` : `pdf`, `png`, `jpeg`, `xml`
     ou `unknown`). Un fichier nommé `x.pdf` contenant du XML, envoyé en `portal_pdf`, est refusé ; le même envoyé en
     `other` est accepté comme `application/xml`.
4. **AC-4 — Statut du décompte.** Une pièce se joint à un décompte `filed`, `reopened` ou `superseded`. Un brouillon
   (`draft`) → `409 VAT_RETURN_NOT_FILED` (C-6a-3). Décompte inconnu ou d'une autre société → `404
   VAT_RETURN_NOT_FOUND` (C-0-10 : variante de 84-3a, réemployée, non doublée). Le statut se lit **sous verrou**
   dans la transaction qui insère la pièce, dans l'ordre unique des rangs de verrou (C-0-8 précisé par C-0-13) : un
   **seul appel**, `lock_for_update_in_tx(tx, company_id, id)` (84-1), qui prend **lui-même** le rang 1 (sentinelle
   de la société, par `bank_accounts::acquire_company_sentinel_lock`, `kesh-db/src/repositories/bank_accounts.rs:2165`),
   le rang 2 (ligne `vat_years (company_id, year)` `FOR UPDATE`) et le rang 4 (les versions de la période du décompte,
   `FOR UPDATE`) ; les rangs 3 et 5 (exercices, écritures) sont du dépôt seul et ne sont pas pris. La story ne fait
   **aucun appel séparé** à `acquire_company_sentinel_lock` et n'écrit pas de variante qui sauterait un rang (l'ajout
   d'une pièce ne change aucun statut, mais le rang 2 ne coûte qu'une attente sur un geste de la même année). La
   sentinelle (rang 1) est **nécessaire** et non de forme : l'`INSERT` dans
   `vat_return_documents` pose un verrou partagé de clé étrangère sur la ligne `companies` ; pris après la ligne
   `vat_returns`, il croiserait le dépôt et la réouverture (société puis décompte) et rendrait un interblocage ;
   c'est pourquoi `lock_for_update_in_tx` la prend en tête. La
   transaction, qui rend un `AppError`, est enveloppée de `retry_app_on_deadlock` (`kesh-api/src/retry.rs:40`,
   opération nommée, comme `vat_returns::file` de 84-3a) par défense ; `retry_on_deadlock` de `kesh-db` rend un
   `DbError` et ne s'y emploie pas.
5. **AC-5 — Stockage.** Le fichier est écrit dans le dossier des documents (`KESH_DOCUMENTS_DIR`) par
   `document_storage::store_document`, sous le nom **`{sha256}.{ext}`** (C-6a-1) : jamais le nom d'origine dans un
   chemin, jamais le chemin dans une réponse. La ligne porte `storage_path`, `original_filename` (borné à 255 octets
   par `truncate_bytes`, caractères de contrôle retirés), `mime_type` détecté, `size_bytes`, `sha256` (hex minuscule,
   64 caractères), `uploaded_by` = l'utilisateur de la session (`CurrentUser.user_id`, `middleware/auth.rs:39` ; pour
   une clé d'API, l'utilisateur qui la porte — la trace d'audit, elle, nomme la clé), `company_id` = la société de la
   session. `uploaded_at` = l'horloge injectable de l'API (`kesh-api/src/horloge.rs:21`, même principe que les
   horodatages de transition de 84-1, dont la liste nomme `created_at`, `filed_at` et `reopened_at` : `uploaded_at` est
   passé par l'appelant au même titre, converti en `NaiveDateTime` UTC), jamais le défaut SQL `CURRENT_TIMESTAMP(3)` (ce défaut ne sert qu'aux insertions SQL directes des tests) ;
   le tri de la liste (AC-9) en dépend.
   **Réponse** (`201`, ou `200` pour un doublon, AC-6) : l'enveloppe
   `{ document: VatReturnDocument, duplicate, xmlMatchesSnapshot, warnings: [{ code, message, details? }] }`, où
   `VatReturnDocument` est la forme de la liste (AC-9) ; `warnings` est un tableau, vide s'il n'y a rien à signaler
   (arbitrage A6).
6. **AC-6 — Pièce identique.** La base porte `UNIQUE (vat_return_id, sha256)` (84-1, AC-4, C-1-11), **sans** `kind`.
   Si le décompte porte déjà une pièce de même `sha256`, **quel que soit son `kind`**, la requête rend cette pièce
   existante (avec **son** `kind`, qui peut différer de celui demandé) avec `200` et `duplicate: true`, sans nouvelle
   ligne ni nouvelle trace d'audit ; si le `kind` demandé diffère, la réponse porte en plus l'avertissement
   `{ code: "VAT_DOCUMENT_ALREADY_ATTACHED", message, details: { existingKind, requestedKind } }`, signalé, non
   refusé. Sinon `201` et `duplicate: false`. (Rejouer un envoi dont la réponse s'est perdue ne crée pas de doublon ;
   le verrou de l'AC-4 ferme la course de deux envois simultanés ; une `UniqueConstraintViolation` qui surviendrait
   malgré tout est relue et rendue comme doublon, jamais en `500`.)
7. **AC-7 — XML envoyé ≠ instantané : signalé, jamais refusé.** Pour `xml_sent`, la réponse porte
   `xmlMatchesSnapshot` (au niveau de l'enveloppe et dans `document`) : `true` si `sha256` = `vat_returns.xml_sha256`,
   `false` sinon, `null` si le décompte n'a pas de `xml_sha256`. À `false`, la réponse porte l'avertissement
   `{ code: "VAT_XML_SENT_DIFFERS", message }` et la trace d'audit `matches_snapshot: false`. La pièce est enregistrée
   dans tous les cas. Pour les autres genres, `xmlMatchesSnapshot` vaut `null` (champ présent, forme fixe de
   l'arbitrage A6) ; pour un doublon, il suit le `kind` de la pièce existante.
8. **AC-8 — Ordre et atomicité.** Ordre : contrôle de forme, taille et type (aucune I/O) → **lecture préalable sans
   verrou** du décompte (société de la session ; `404 VAT_RETURN_NOT_FOUND`, `409 VAT_RETURN_NOT_FILED` dès ici, pour
   qu'un identifiant inconnu ou un brouillon n'écrive aucun fichier) → écriture du fichier (idempotente, nom par
   contenu) → transaction : `lock_for_update_in_tx` (rangs 1, 2 et 4, sentinelle comprise ; AC-4), contrôle du statut
   (relu), recherche du doublon, insertion, audit `vat_return.document_added` → commit. Seul un statut changé entre la
   lecture préalable et le verrou (impossible aujourd'hui : aucune transition ne ramène à `draft`) laisserait un
   fichier sans ligne, angle mort écrit (C-6a-8). L'audit porte `details : { document_id, kind, original_filename,
   sha256, size_bytes, mime_type, matches_snapshot? }`, entité `vat_return`, identifiant du décompte, auteur =
   utilisateur ou clé d'API (`NewAuditLogEntry::from_current_user`).

### Lecture — `GET /api/v1/vat-returns/{id}/documents` et `GET …/documents/{docId}`

9. **AC-9 — Liste.** Rend un **tableau nu** (arbitrage A6, sans enveloppe) de `VatReturnDocument`, triés par
   `uploaded_at` puis `id` croissants : `VatReturnDocument = { id, kind, originalFilename, mimeType, sizeBytes,
   sha256, uploadedAt, uploadedBy: { id, username }, xmlMatchesSnapshot }`, `xmlMatchesSnapshot` recalculé pour
   `xml_sent` et `null` pour les autres genres. Ni `storage_path` ni chemin. Décompte inconnu
   ou d'une autre société → `404 VAT_RETURN_NOT_FOUND`. Tout statut, brouillon compris (liste vide).
   **Lectures par un service** (règles R1 à R3 de `services/mod.rs` ; C-3a-12 de 84-3a : « lectures par un service,
   écritures au handler ») : la liste et la lecture de la pièce à télécharger passent par des fonctions du service
   des décomptes de 84-3a (`services/depots_tva.rs`), première instruction `acces.exiger(EXIGENCE_LIRE_DEPOT)?`
   (constante de 84-3a, réemployée : même rang que `GET /{id}`), patron `services::pieces::lire_entiere`
   (`services/pieces.rs:180`) ; le handler ne garde que la présentation (en-têtes, octets).
10. **AC-10 — Téléchargement.** Rend les octets avec `Content-Type` = `mime_type` enregistré,
    `Content-Disposition: attachment` (nom d'origine en repli ASCII et en `filename*=UTF-8''…`, la fonction de
    `imported_supplier_invoices.rs` extraite et partagée, AC-12), `X-Content-Type-Options: nosniff`. Pièce inconnue,
    d'un autre décompte ou d'une autre société → `404 VAT_RETURN_DOCUMENT_NOT_FOUND` (la requête filtre
    `company_id`, `vat_return_id` **et** `id`). Ligne présente, fichier absent → `410 VAT_RETURN_DOCUMENT_GONE`,
    jamais `500` ; fichier présent mais d'empreinte différente → `410 VAT_RETURN_DOCUMENT_GONE` aussi (le fichier
    n'est plus la pièce conservée ; la vérification se fait à la lecture).

### Aucune suppression

11. **AC-11 — Pas de route de suppression.** `DELETE /api/v1/vat-returns/{id}/documents/{docId}` n'est pas monté
    (`405`, la ligne et le fichier restent : test). Aucune fonction de production n'écrit `DELETE FROM
    vat_return_documents` ni ne supprime un fichier du dossier des documents ; inventaire de l'AC-16.

### Transverses

12. **AC-12 — DRY.** (a) Détection du type par les octets de tête : une fonction partagée
    `document_storage::detect_content_kind(&[u8]) -> ContentKind` remplace `magic_matches` de
    `inbox_import.rs:898` (comportement de l'import inchangé, ses tests verts) ; `mime_for_ext` gagne `xml`.
    (b) `content_disposition` et `rfc5987_encode` (`imported_supplier_invoices.rs:802`, `:821`) déplacés dans
    `document_storage.rs` (ou un module `http_download.rs`), appelés par les deux routes. (c) Le service de lecture
    de pièce réemploie le patron de `services/pieces.rs`, sans le copier.
13. **AC-13 — `.keshbackup`.** Les pièces sont emportées et restaurées : la colonne
    `vat_return_documents.storage_path`/`sha256` est lue (a) à l'export par `read_referenced_files`
    (`kesh-db/src/backup.rs:602`, troisième requête séparée, jamais d'`UNION`) et (b) à l'import par
    `ParsedBackup::referenced_files` (`kesh-api/src/admin_backup/import.rs:115`, troisième triplet) ; le test
    `colonnes_storage_path_inventaire_clos` (`backup.rs:2736`) liste la troisième colonne. Les sauvegardes
    automatique et d'avant mise à jour suivent (même `build_keshbackup`). À la restauration, l'empreinte de chaque
    pièce est vérifiée par `restore_document` (existant) et une pièce manquante est comptée au bilan. Si 84-1 a déjà
    fait (a), (b) et le test (reprise croisée : elle le doit, sinon son gate rougit), cette story n'ajoute que les
    tests de bout en bout (Dépendances).
14. **AC-14 — Multi-société et RBAC.** `POST …/documents` : Comptable et Administrateur, Consultation `403`, clé
    `read-write` admise, clé `read` `403 API_KEY_READ_ONLY`. `GET` liste et téléchargement : tout rôle authentifié de
    la société, toute clé (comme le formulaire de décompte et les justificatifs d'une écriture, C-6a-10). Chaque
    requête filtre la société de la session ; un identifiant d'une autre société rend `404` (`VAT_RETURN_NOT_FOUND`
    pour le décompte, `VAT_RETURN_DOCUMENT_NOT_FOUND` pour la pièce), jamais `403`.
15. **AC-15 — Contrat et documentation.** `docs/api-external.md` décrit les trois routes (forme, codes, rôles,
    clés, idempotence de l'AC-6, avertissements, absence de suppression) dans la section des décomptes déposés de
    84-3a ; la route mutante est inscrite au registre `tests/audit_route_registry.rs` (audit : tracée ; rejeu :
    `SansEcritureAuJournal`) et les compteurs de ses assertions **recomptés** ; les codes neufs (refus et
    avertissements : `VAT_XML_SENT_DIFFERS`, `VAT_DOCUMENT_ALREADY_ATTACHED`) ont leur message dans les quatre
    locales ; l'action d'audit `vat_return.document_added` est dans `audit_labels::ACTIONS` avec son libellé dans les
    quatre locales (`audit-log-action-vat-return-document-added`).
16. **AC-16 — Inventaire des sites qui écrivent un décompte déposé ou ses pièces** (ensemble clos, Dev Notes) : tout
    `UPDATE vat_returns`, `DELETE FROM vat_returns`, `DELETE FROM vat_return_documents`, `UPDATE
    vat_return_documents` du code de production de `crates/` est soit dans la liste écrite (et gardé), soit un angle
    mort assumé ; un test de garde (`tests/vat_returns_ecritures_closes.rs`, lecture des sources) rougit sur un site
    neuf ; elle connaît les trois transitions d'un non-brouillon (`filed → reopened`, `reopened → superseded` et
    `reopened → filed`, cette dernière par `mark_reopened_refiled_in_tx` de 84-1, C-0-16). Pour cette story : aucun
    `UPDATE vat_returns` n'est ajouté (l'insertion d'une pièce ne touche pas la ligne
    du décompte : test qui compare la ligne entière avant/après), et il n'existe aucun `UPDATE`/`DELETE` sur
    `vat_return_documents` hors de la restauration (`TABLES_TO_TRUNCATE`).
17. **AC-17 — Manuel.** Administration (`chapitres/administration/sauvegarde-et-restauration.tex`, ligne 17 et
    section `.keshbackup`) : le dossier des documents porte aussi les pièces des décomptes TVA déposés, emportées et
    vérifiées par la sauvegarde complète. Utilisateur (`rapports-comptables.tex`) : cette story **crée** la
    sous-section « Les pièces du dépôt », `\label{sec:pieces-depot-tva}`, sous `sec:decompte-tva`, après
    `sec:depot-tva` (« Déposer un décompte », 84-3a), et y écrit les règles : ce qu'on peut joindre, la règle de type,
    la conservation, l'absence de suppression et son motif légal, l'empreinte gardée et vérifiée, l'avertissement d'un
    XML envoyé différent ; 84-6b la complète avec l'écran. Sécurité
    (`chapitres/administration/securite.tex`, à la suite de ce qu'écrit 84-3a) : les rangs des trois routes (lecture
    tous rôles et toute clé ; pièce : Comptable et Administrateur, clé `read-write`) et l'action d'audit ; tout
    compteur d'actions ou de routes de ce fichier **recompté** à la source. `docs/api-external.md` : gardes G25 et
    G26 de `textes_coherents.rs` vertes. `.tex` seul, aucun PDF ; l'écran et ses captures sont 84-6b.

## Tasks / Subtasks

- [x] **T0 — Étape 0 (recontrôle)** : lire ce qu'ont livré 84-1 et 84-3a (Dépendances) ; citer au Change Log les
  lignes lues (entité `VatReturnDocumentRecord`, `lock_for_update_in_tx`, code de décompte introuvable, forme du
  détail, AC-13 déjà fait ou non). `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` sans objet (aucune
  migration).
- [x] **T1 — kesh-db, tests d'abord** (AC-4, AC-6, AC-9, AC-13, AC-16 ; **nextest complète obligatoire**)
  - [ ] Dépôt `repositories/vat_return_documents.rs` si 84-1 ne l'a pas écrit : `insert_in_tx`
    (reçoit `uploaded_at: NaiveDateTime`, instant de l'horloge injectable, AC-5 : jamais le défaut SQL),
    `find_same_in_tx(company, return, sha)` (sans `kind` : clé unique de 84-1, AC-6), `list_by_return(company, return)`,
    `find_scoped(company, return, doc)`. Aucune fonction de suppression ni de mise à jour.
  - [ ] `lock_for_update_in_tx` (84-1, rangs 1, 2 et 4 : elle prend elle-même la sentinelle, `vat_years` et les
    versions de la période ; rien à écrire ici, et aucun appel séparé à `acquire_company_sentinel_lock`). Si 84-1
    ne la livre pas à la reprise, le signaler au Change Log, sans l'écrire sous un autre nom.
  - [ ] `backup.rs` (AC-13) : la troisième requête de `read_referenced_files` et la colonne de la garde
    `colonnes_storage_path_inventaire_clos` sont **écrites par 84-1** (C-1-23, tableau des interfaces § 1,
    sauvegarde) ; ici, rien à écrire, sauf si 84-1 ne les a pas livrées à la reprise (le signaler au Change Log).
    Le test d'export qui voit la pièce (patron `backup.rs:2700-2726`) est `read_referenced_files_lit_les_pieces_tva`,
    **écrit par 84-1** (C-1-23, d) : aucun second test d'export ici ; le seul test de sauvegarde de cette story est le
    test 12 de bout en bout (Tests prescrits, kesh-api). Si 84-1 ne l'a pas livré à la reprise, l'écrire sous ce nom.
- [x] **T2 — kesh-api, primitives** (AC-3, AC-5, AC-10, AC-12)
  - [ ] `document_storage.rs` : `ContentKind`, `detect_content_kind`, `mime_for_ext("xml")`,
    `content_disposition` partagé ; `inbox_import.rs` appelle `detect_content_kind`. La garde
    `appelants_de_store_document_inventaire_clos` (`document_storage.rs:588`) gagne
    `kesh-api/src/routes/vat_return_documents.rs` (écrivain neuf du dossier des documents, dont la sauvegarde lit la
    colonne : AC-13).
  - [ ] Contrôle XML bien formé (`quick-xml = "0.42"`, déjà au `Cargo.lock` par `kesh-import/Cargo.toml:14` : seule
    l'arête `kesh-api → quick-xml` s'ajoute) : racine unique, pas de `DOCTYPE`, UTF-8, déséchappement lu (AC-3).
- [x] **T3 — kesh-api, routes** (AC-1 à AC-11, AC-14)
  - [ ] `routes/vat_return_documents.rs` (fichier propre, pour ne pas croiser `routes/vat_returns.rs` de 84-3a) :
    `post_document`, `list_documents`, `get_document` ; les deux lectures appellent des fonctions de
    `services/depots_tva.rs` (84-3a) sous `EXIGENCE_LIRE_DEPOT` (AC-9) ; l'écriture reste au handler (C-3a-12),
    après le contrôle du rôle.
  - [ ] `lib.rs` : POST dans `comptable_routes` (avec `DefaultBodyLimit::max(VAT_DOCUMENT_MAX_BYTES + 64 Kio)`),
    GET dans `authenticated_routes`. Aucune route `DELETE` sur les pièces.
  - [ ] `errors.rs` : variantes et réponses des cinq codes de refus (motif `SourceDocumentGone`, `errors.rs:6167`) ;
    `map_multipart_err` local qui rend `VAT_DOCUMENT_TOO_LARGE` (motif `bank_imports.rs:891`).
  - [ ] `VAT_DOCUMENT_MAX_BYTES` déclarée ici, une seule fois, sous la forme de l'AC-2.
  - [ ] Réponses : enveloppe du `POST` `{ document, duplicate, xmlMatchesSnapshot, warnings }` (AC-5), tableau nu de
    `VatReturnDocument` pour la liste (AC-9).
  - [ ] Avertissements `{ code, message, details? }` (messages i18n côté serveur ; `details` porté par
    `VAT_DOCUMENT_ALREADY_ATTACHED { existingKind, requestedKind }`).
- [x] **T4 — Sauvegarde, côté import** (AC-13) : le troisième triplet de `admin_backup/import.rs:115` est **écrit par
  84-1** (tableau des interfaces § 1, sauvegarde) ; repris ici seulement si 84-1 ne l'a pas livré (même signalement
  que T1) ; tests de bout en bout (Tests prescrits, kesh-api, 12).
- [x] **T5 — Audit, registres, i18n** (AC-8, AC-15) : `audit_labels::ACTIONS`, libellé quatre locales,
  `audit_route_registry.rs` (une entrée, compteurs recomptés), messages d'erreur quatre locales
  (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/`), `sitesTotal` de `i18n-keys.test.ts` recompté si une clé
  frontend est touchée (aucune attendue : l'écran est 84-6b).
- [x] **T6 — Garde de l'AC-16** : `tests/vat_returns_ecritures_closes.rs`.
- [x] **T7 — Documentation** (AC-15, AC-17) : `docs/api-external.md`, manuel administration
  (`sauvegarde-et-restauration.tex`, `securite.tex`) et utilisateur (sous-section `sec:pieces-depot-tva`) (`.tex`).
- [x] **T8 — Gates** au dernier commit de code : `cargo fmt`, clippy workspace, **nextest complète** (place 2),
  `front.sh` (aucun fichier frontend attendu, mais `lint-i18n-ownership` lit les catalogues), aucun E2E Playwright
  (aucun écran) ; ne déclarer que ce qui a tourné, avec ses chiffres.

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**kesh-db** (`#[sqlx::test(migrations = "./test-schema")]`) :
- `piece_ne_modifie_pas_le_decompte` : ligne `vat_returns` entière lue avant/après l'insertion d'une pièce, aucune
  colonne ne diffère (`rf_reference` et `amount_due` restent `NULL`).
- `pieces_listees_par_societe_et_decompte` (deux sociétés, deux décomptes).
- `colonnes_storage_path_inventaire_clos` et `read_referenced_files_lit_les_pieces_tva` : **écrits par 84-1**
  (C-1-23) ; 84-6a ne les duplique pas et ne les renomme pas (repris ici seulement si 84-1 ne les a pas livrés, AC-13).

**kesh-api, intégration** (`tests/vat_return_documents_e2e.rs`, `KESH_DOCUMENTS_DIR` temporaire) :
1. dépôt `portal_pdf` sur un décompte `filed` → `201`, enveloppe `{ document, duplicate: false,
   xmlMatchesSnapshot: null, warnings: [] }`, fichier `{sha}.pdf` présent, octets identiques, ligne
   conforme (`rf_reference` et `amount_due` toujours `NULL`; `uploaded_at` égal à l'instant de l'horloge de test,
   `horloge::horloge_de_test` remplacée par une horloge arrêtée, jamais l'heure système ni le défaut SQL), audit `vat_return.document_added` avec ses détails ;
2. même fichier rejoué → `200`, `duplicate: true`, une seule ligne, une seule trace ; les mêmes octets XML envoyés
   en `xml_sent` puis en `other` → `200`, `duplicate: true`, `kind` = `xml_sent`, avertissement
   `VAT_DOCUMENT_ALREADY_ATTACHED`, une seule ligne (jamais `500`) ; décompte inconnu → `404 VAT_RETURN_NOT_FOUND`
   et **aucun fichier** écrit dans le dossier (AC-8) ;
3. `xml_sent` identique à l'instantané → `xmlMatchesSnapshot: true`, aucun avertissement ; un octet changé →
   `false`, `VAT_XML_SENT_DIFFERS`, pièce enregistrée, audit `matches_snapshot: false` ;
4. types : PDF en `xml_sent`, XML en `portal_pdf`, texte brut en `other`, XML mal formé, XML avec `DOCTYPE`, XML à
   balise non fermée, XML à entité non définie (`&inconnue;` dans un texte) → `400 VAT_DOCUMENT_INVALID_TYPE` et
   `details.detected` ; `x.pdf` contenant du PNG en `other` → `201`, `image/png` ;
5. taille : `VAT_DOCUMENT_MAX_BYTES + 1` → `413 VAT_DOCUMENT_TOO_LARGE`, aucun fichier ni ligne ; exactement la borne
   → `201` ;
6. brouillon → `409 VAT_RETURN_NOT_FILED` ; `reopened` et `superseded` → `201` ;
7. multipart : sans `kind`, `kind` inconnu, deux `file`, fichier vide → `400` ;
8. liste : tableau nu de `VatReturnDocument`, triée, sans chemin, `xmlMatchesSnapshot: null` hors `xml_sent`,
   `uploadedBy: { id, username }` ; téléchargement : en-têtes (`Content-Type`, `attachment`, `filename*`, `nosniff`), nom
   accentué ; fichier supprimé du disque → `410 VAT_RETURN_DOCUMENT_GONE` ; fichier altéré → `410` ;
9. multi-société : décompte et pièce d'une société B vus depuis A → `404 VAT_RETURN_NOT_FOUND` sur les trois routes
   (et aucun fichier écrit par le POST) ; `docId` d'un autre décompte de A → `404 VAT_RETURN_DOCUMENT_NOT_FOUND` ;
10. RBAC : Consultation → `403` sur POST, `200` sur les GET ; clé `read` → `403` POST ; clé `read-write` → POST `201`
    (audit `actor_type = api_key`) ;
11. `DELETE …/documents/{docId}` → `405`, ligne et fichier présents ;
12. sauvegarde : export `.keshbackup` d'une base qui porte une pièce TVA → l'archive contient `files/{sha}.pdf` ;
    import dans une installation neuve (dossier vide) → fichier restauré, empreinte vérifiée, téléchargement `200` ;
    archive dont la pièce TVA est altérée → refus de l'import existant (même chemin que pour un document
    fournisseur), la pièce nommée.

**Garde** `tests/vat_returns_ecritures_closes.rs` (AC-16) et registre d'audit (AC-15).

## Mutations prescrites (règles critiques ; chacune doit faire rougir au moins un test, relevé au Change Log)

1. Détection par extension au lieu du contenu → test 4.
2. Retirer le filtre `vat_return_id` de `find_scoped` → test 9 (`docId` d'un autre décompte).
3. Retirer le filtre `company_id` de la liste → test 9.
4. Rendre `xmlMatchesSnapshot` toujours `true` → test 3.
5. Faire refuser (`409`) un XML différent → test 3.
6. Retirer la troisième requête de `read_referenced_files` → test 12 et `read_referenced_files_lit_les_pieces_tva`.
7. Ne pas lire l'erreur d'entité du XML (ignorer le déséchappement) → test 4 (entité non définie).
8. Remplacer `lock_for_update_in_tx` par une variante qui saute un rang : sauter le rang 4 (versions de la période,
   `FOR UPDATE`) n'est pas détectable par un test déterministe — angle mort écrit, contrôlé en revue ; sauter le
   rang 1 (sentinelle de société) : test de montage par `sonde_verrou_nowait` (`test_fixtures.rs:730`) — pendant
   l'insertion d'une pièce retenue avant son commit, la ligne `companies` est tenue (la sonde échoue) ; sans le
   rang 1, la sonde passe.
9. `uploaded_at` laissé au défaut SQL `CURRENT_TIMESTAMP(3)` (ou à l'heure système) au lieu de l'horloge injectable →
   test 1 (`uploaded_at` égal à l'instant de l'horloge arrêtée).

## Dev Notes

### État du code lu (worktree, branche `epic/tva-4-depots`)

- **Stockage des documents** : `crates/kesh-api/src/document_storage.rs` — `store_document` (`:90-133`) écrit
  `{sha256}.{ext}` de façon atomique (`write_atomically`, `:166-187`), refuse un contenu vide et une extension non
  sûre ; `read_document` (`:142-158`) distingue absent / chemin invalide / I/O ; `open_document` (`:199`), `sha256_of`
  (`:215`), `document_is_intact` (`:233`), `restore_document` (`:290-…`). `mime_for_ext` (`:55`) : pdf, png, jpg
  seulement. Le nom par contenu est **exigé par la sauvegarde** : `classer_les_pieces`
  (`admin_backup/export.rs:182-230`) met en anomalie tout chemin dont le préfixe n'est pas l'empreinte déclarée,
  et `NOM_DE_PIECE` = `^[0-9a-f]{64}\.[a-z0-9]{1,8}$` (`export.rs:177`). Un nom aléatoire casserait l'export.
- **Lecture servie** : `imported_supplier_invoices.rs:768-790` (`serve_document` : `410` sur fichier absent),
  `:802-820` (`content_disposition`), `:821-…` (`rfc5987_encode`) — privées, à partager (AC-12b).
- **Multipart existant** : `routes/bank_imports.rs:467-640` (`parse_multipart`, champs nommés), `:891-904`
  (`map_multipart_err` : `PAYLOAD_TOO_LARGE` → `BankImportTooLarge`) ; limite par route : `lib.rs:1092-1107`
  (`DefaultBodyLimit::max`). Contrôle de type par octets de tête : `inbox_import.rs:572-588`, `:898-905`.
- **Sauvegarde format 2** : export `kesh-db/src/backup.rs:569-627` (`ReferencedFile`, `read_referenced_files` `:602`,
  deux requêtes, dédoublonnage Rust, **jamais d'`UNION`** : collation insensible à la casse) ; garde
  `colonnes_storage_path_inventaire_clos` (`:2736-2759`) ; import `admin_backup/import.rs:108-145`
  (`referenced_files`), restauration `:502-560`, contrôle des manquantes `:563-580`. ⚠️ La migration de 84-1 crée
  `vat_return_documents.storage_path` : la garde `colonnes_storage_path_inventaire_clos` rougit dès 84-1 ; c'est
  pourquoi l'AC-13 accepte que 84-1 ait déjà fait les deux lectures.
- **Sentinelle de société** : `bank_accounts::acquire_company_sentinel_lock`
  (`kesh-db/src/repositories/bank_accounts.rs:2165`) ; le `SELECT … FOR UPDATE` de `companies.rs:1223` lit en plus
  `books_locked_through` : ce n'est pas la sentinelle à réemployer. Elle est prise par `lock_for_update_in_tx`
  (84-1, rang 1), jamais appelée directement par cette story.
- **Services de lecture** : `services/pieces.rs:180` (`lire_entiere`, patron) ; `services/depots_tva.rs` (84-3a).
- **Justificatifs d'une écriture** : `kesh-report/src/documents.rs` (cinq rattachements, aucune table de pièces
  jointes ; `GET /api/v1/journal-entries/{id}/documents`, `lib.rs:1393`). La branche « pièces d'un décompte →
  écriture de décompte » appartient à la story *Comptabiliser et payer* (C-0-3) : **ne pas** l'ajouter ici.
- **Rôles** : `comptable_routes` (`lib.rs:671`), `authenticated_routes` (`lib.rs:1358`) ; le formulaire de décompte
  est lu par tout rôle (`lib.rs:1449-1460`). Refus d'une clé : `API_KEY_READ_ONLY` (middleware, méthodes mutantes).
- **Audit** : `audit_labels.rs` (`ENTITY_TYPES` `:24`, `ACTIONS` triées, `message_key` `:281`) ; registre des routes
  mutantes `tests/audit_route_registry.rs` (`:984`, `:1283`).
- **Noms de fichiers** : `routes/provider_imports.rs:868` `FILENAME_MAX_BYTES`, `:883` `truncate_bytes`.
- **Hors périmètre depuis C-0-11** (rien à lire, rien à écrire ici) : `Iban::validate_mod97`
  (`kesh-core/src/types/iban.rs:238`), `qr_decode.rs` (`PDFIUM_LOCK`), lecture de texte par pdfium, `kesh-core`
  (aucun fichier touché).

### Ce qui doit être préservé

- L'import de la boîte de réception (même refus, mêmes codes) après l'extraction de `detect_content_kind`.
- Le téléchargement des documents fournisseur (mêmes en-têtes) après l'extraction de `content_disposition`.
- La sauvegarde : aucun changement de format (le manifeste format 2 compte déjà les fichiers ; une pièce TVA est un
  fichier de plus) ; une sauvegarde antérieure à la migration (sans la table) reste refusée par l'inventaire, comme
  aujourd'hui.

### Inventaire de l'AC-16 (à recompter au code de la branche à l'étape 0)

| Site | Écrit | Garde |
|---|---|---|
| dépôt 84-1/84-3a (« J'ai déposé ») | statut `draft → filed`, instantané | 84-1 (transition gardée) |
| réouverture et version rectificative 84-4a | `filed → reopened`, `reopened → superseded`, motif | 84-4a |
| regel au dépôt d'une concordance 84-5 (`mark_reopened_refiled_in_tx` de 84-1, C-0-16) | `reopened → filed`, `version` ; colonnes de réouverture et de dépôt inchangées | 84-1 (transition gardée), appel par 84-5 seule |
| suppression d'un brouillon 84-3a | `DELETE FROM vat_returns` | `status = 'draft'` (84-3a) ; pièces impossibles sur un brouillon (AC-4) |
| *Comptabiliser et payer* (hors epic) | `rf_reference`, `amount_due`, `settlement_entry_id` (colonnes déclarées par 84-1, `NULL` dans tout l'epic) | à sa story (C-0-11) |
| restauration (`TABLES_TO_TRUNCATE`, import d'installation) | tout | geste d'installation, hors gel (angle mort assumé de la conception § 11, risque 5) |

Aucun `UPDATE` ni `DELETE` sur `vat_return_documents` hors de la restauration (`TABLES_TO_TRUNCATE`). La garde ne fait que fermer cet
ensemble : elle ne dit rien de plus que les stories qui écrivent les sites.

### Sécurité

- Jamais de chemin construit depuis le nom d'origine ; jamais de `storage_path` dans une réponse.
- XML : `quick-xml` ne résout aucune entité externe ; le refus du `DOCTYPE` ferme en plus les bombes d'entités.
- Téléchargement en `attachment` + `nosniff` : un XML ou un PDF n'est pas rendu dans l'origine de Kesh.
- Le PDF n'est pas lu ni interprété par Kesh (aucune extraction de texte depuis C-0-11) : il est conservé tel quel,
  contrôlé aux seuls octets de tête.
- Taille bornée deux fois (couche et handler).

### Périmètre et découpage

Depuis C-0-11, la story touche trois crates (`kesh-db` : dépôt des pièces et sauvegarde ; `kesh-api` : routes,
stockage, import de sauvegarde, services ; `kesh-i18n` : messages) et la documentation : **au plus cinq modules**
(règle de splitting préventif), aucune dérogation à écrire. La section « Dérogation à la règle de splitting » de la
rédaction d'origine, et le signal de découpage de la validation P1, n'ont plus d'objet : le découpage est fait
(C-0-11). Les fonctions pures (`CreditorReference`, proposition du montant) n'existent plus dans cette story.

### Dépendances (à recontrôler à la validation et à l'étape 0)

- **84-1** (schéma) : table `vat_return_documents` avec les colonnes des noms partagés, `sha256 CHAR(64)`,
  `kind` en `CHECK` des trois valeurs, `size_bytes BIGINT` avec `CHECK (size_bytes >= 0)` (84-1, AC-4 : le refus du
  fichier vide est donc de cette story, AC-1), `UNIQUE (vat_return_id, sha256)` sans `kind` (C-1-11 : d'où l'AC-6),
  FK `vat_return_id → vat_returns(id)` `ON DELETE RESTRICT`, FK `uploaded_by → users`, index de la FK sur
  `vat_return_id` (aucun index `(company_id, vat_return_id)` : la liste filtre la société sur les lignes d'un seul
  décompte, l'index de la FK suffit) ; colonne `vat_returns.xml_sha256 CHAR(64) NULL` ; entités `VatReturnRecord`,
  `VatReturnDocumentRecord` (suffixe `Record`, C-1-7) ; `lock_for_update_in_tx(tx, company_id, id) -> VatReturnRecord`
  (84-1, rangs 1, 2 et 4, sentinelle comprise) ; la transition `reopened → filed` (`mark_reopened_refiled_in_tx`,
  C-0-16), à l'inventaire de l'AC-16 ; la table à l'inventaire
  du `.keshbackup` ; **si possible** la lecture des pièces dans `read_referenced_files` et `referenced_files` et la
  garde `colonnes_storage_path_inventaire_clos` (sinon 84-6a, AC-13). `rf_reference` et `amount_due` restent `NULL`
  et inertes (C-0-9, C-0-11).
- **84-3a** (routes du dépôt) : `routes/vat_returns.rs` ; code `404 VAT_RETURN_NOT_FOUND` (C-0-10) ; `xml_sha256`
  écrit au dépôt = empreinte des octets exacts du XML servi par `GET /{id}/xml` (C-3a-1 ; sinon l'AC-7 signale à
  tort) ; le service `services/depots_tva.rs` et sa constante `EXIGENCE_LIRE_DEPOT` (C-3a-12, AC-9 ici) ; entité
  d'audit `vat_return` dans `ENTITY_TYPES` (premier écrit : `vat_return.created`) ; section « décomptes déposés » de
  `docs/api-external.md` et paragraphe de `securite.tex`. Le montant calculé (`montant_calcule`, 84-3a) n'est pas
  utilisé ici.
- **84-2** (gel) : le gel porte sur les lignes d'écriture ; l'ajout d'une pièce n'écrit ni ligne ni écriture et ne
  passe par aucun chemin de `modification_guard` ; la clé d'audit de ses refus n'est pas réutilisée.
- **84-4a** : les statuts `reopened` et `superseded` (pièces admises, AC-4).
- **84-6b** (écran) : consomme l'enveloppe du `POST` (`document`, `duplicate`, `xmlMatchesSnapshot`, `warnings`),
  le tableau de `VatReturnDocument` de la liste et la constante `VAT_DOCUMENT_MAX_BYTES` (garde Vitest, AC-2) ;
  textes des avertissements à l'écran (les messages serveur servent l'API) ; complète la sous-section
  `sec:pieces-depot-tva` avec l'écran ; captures. `PUT …/payment` et `paymentProposal` sont sortis des deux fiches
  par C-0-11.
- **Epic 83** : 83-5b (XML servi) pour l'empreinte de l'AC-7 ; aucune autre attente.

### Project Structure Notes

- Neufs : `crates/kesh-api/src/routes/vat_return_documents.rs`,
  `crates/kesh-api/tests/vat_return_documents_e2e.rs`, `crates/kesh-api/tests/vat_returns_ecritures_closes.rs`,
  éventuellement `crates/kesh-db/src/repositories/vat_return_documents.rs`.
- Modifiés : `kesh-db/src/backup.rs`, `kesh-api/src/{document_storage.rs, inbox_import.rs, errors.rs, lib.rs,
  audit_labels.rs}`, `kesh-api/src/routes/{mod.rs, imported_supplier_invoices.rs}`,
  `kesh-api/src/admin_backup/import.rs`, `kesh-api/Cargo.toml` (`quick-xml`),
  `kesh-api/src/services/depots_tva.rs` (deux lectures), `kesh-api/tests/audit_route_registry.rs`, locales
  `kesh-i18n` (quatre), `docs/api-external.md`, trois chapitres du manuel FR (`sauvegarde-et-restauration.tex`,
  `securite.tex`, `rapports-comptables.tex` : sous-section `sec:pieces-depot-tva`).
- Aucune migration ; aucun fichier `kesh-core` ; aucun fichier frontend ; aucun `CHANGELOG.md` ; aucun PDF de manuel.

### References

- Conception finale § 0 (principes 5, 6), § 6.1, § 6.2, § 9.2, § 11 (risque 5), § 12 TVA-4.2 ; `droit-tva.md` § 8
  (conservation).
- Fichier d'epic `_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md` (noms partagés, ligne 84-6a) ;
  registre `epic-84-choix-autonomes.md` (C-0-2, C-0-3, C-0-5, C-0-8, C-0-10, C-0-11, C-0-13, C-0-16, Q-0-1, Q-0-3) ; table des interfaces de
  l'harmonisation de l'epic (rangs de verrou, § Pièces, arbitrage A6).
- `CLAUDE.md` § Review Iteration Rule (inventaire des sites non résolus), § Issue Tracking Rule.
- Stories antérieures : 12-5b/12-5c (stockage par contenu, `410`), 31-1a (sauvegarde format 2), 30-2c, 55-3a.

## Notes de version

- **Ajouté** — Les pièces d'un décompte TVA déposé : le XML envoyé, le PDF rendu par le portail de l'AFC et toute
  autre pièce se joignent au décompte (`POST /api/v1/vat-returns/{id}/documents`), se listent et se téléchargent ;
  leur type est contrôlé par leur contenu ; elles ne se suppriment pas (conservation légale) et sont emportées et
  vérifiées par la sauvegarde complète. Un XML envoyé qui n'est pas celui du dépôt est signalé.
- Aucun changement de contrat d'une route existante.

## Choix autonomes et questions produit

### Choix

- **C-6a-1** — Nom de fichier **par contenu** `{sha256}.{ext}` (primitive existante `store_document`) plutôt qu'un
  nom aléatoire. Motif : la sauvegarde exige que le préfixe soit l'empreinte (`classer_les_pieces`) ; le nom n'est
  devinable que par qui possède déjà le fichier, et aucun chemin ne sort par l'API. Alternative : nom aléatoire et
  évolution du format de sauvegarde. Réversible : non sans migration de fichiers.
- **C-6a-2** — `DefaultBodyLimit` et borne de **10 Mio** (constante, comme l'import bancaire par défaut), sans
  variable d'environnement neuve. Réversible. *(Précisé par l'harmonisation de l'epic : fichier et forme fixés,
  `pub(crate) const VAT_DOCUMENT_MAX_BYTES: usize = 10 * 1024 * 1024;` dans
  `crates/kesh-api/src/routes/vat_return_documents.rs`, une seule déclaration, AC-2.)*
- **C-6a-3** — Pièces **refusées sur un brouillon** (`409 VAT_RETURN_NOT_FILED`, code neuf) : un brouillon
  se supprime (84-3a) et une pièce ne se supprime pas ; un PDF du portail n'existe qu'après l'envoi. Admises sur
  `filed`, `reopened`, `superseded` (une lettre de l'AFC peut viser une version remplacée).
- **C-6a-4** — **Aucune route de suppression** de pièce (`405`) plutôt qu'un `DELETE` qui rendrait toujours `409
  VAT_RETURN_IMMUTABLE` : aucun chemin de code à garder, un registre de routes mutantes plus court ; le refus de
  suppression d'un dépôt reste `VAT_RETURN_IMMUTABLE` (84-3a). Réversible (ajout d'une route).
- **C-6a-5** — *(Retirée par C-0-11 à la validation P2 : `PUT …/payment`, fermé aux clés d'API, sort de la story et
  son choix suit « Comptabiliser et payer ».)* `POST …/documents` reste ouvert à une clé `read-write` (ajout de
  pièce, rien ne sort). Réversible.
- **C-6a-6** — *(Retirée par C-0-11 : lecture du texte du PDF par pdfium sortie de la story ; elle suit
  « Comptabiliser et payer ».)*
- **C-6a-7** — *(Retirée par C-0-11 : `CreditorReference` et la proposition de montant suivent « Comptabiliser et
  payer ». `kesh-vat` reste sans dépendance, fiche tva3-5a, D1.)*
- **C-6a-8** — Fichier écrit **avant** la transaction : un refus tardif (statut changé entre-temps) laisse un fichier
  sans ligne, inoffensif (nom par contenu, aucune fuite, sauvegarde qui ne l'emporte pas) — même angle mort que
  l'import de la boîte de réception. Alternative : écrire après le commit (fichier manquant possible : pire).
- **C-6a-9** — Pièce identique (même décompte et même `sha256` ; le `kind` n'entre pas dans l'identité, C-6a-15) :
  réponse idempotente `200 duplicate: true` plutôt qu'un refus, pour qu'un envoi rejoué ne crée ni doublon ni erreur.
- **C-6a-10** — Lecture des pièces ouverte à **tout rôle authentifié** et à toute clé, comme le formulaire de
  décompte et les justificatifs d'une écriture ; écriture réservée à Comptable et Administrateur. À aligner sur le
  rôle de `GET /vat-returns/{id}` de 84-3a.
- **C-6a-11** — *(Retirée par C-0-11 : la confirmation de paiement suit « Comptabiliser et payer ».)*
- **C-6a-12** — Avertissements portés par la réponse (`warnings: [{code, message}]`) et par l'audit, jamais en
  refus : XML envoyé différent, pièce déjà jointe sous un autre genre (C-6a-15). *(Les avertissements de montant et
  de RF sortent avec C-0-11.)* *(Remplacé par l'arbitrage A6 / harmonisation de l'epic : forme
  `warnings: [{ code, message, details? }]`, `details` porté par `VAT_DOCUMENT_ALREADY_ATTACHED { existingKind,
  requestedKind }` ; enveloppe du `POST` `{ document, duplicate, xmlMatchesSnapshot, warnings }`, liste en tableau nu
  de `VatReturnDocument` — AC-5, AC-6, AC-9.)*
- **C-6a-13** — Fichier altéré au téléchargement : `410` comme un fichier absent (la pièce conservée n'est plus là),
  plutôt que servir des octets qui ne sont plus la pièce.
- **C-6a-14** (validation P1) — **Pas de pièce `xml_sent` posée d'office au dépôt** (réponse à Q-3a-3 de 84-3a) : la
  pièce `xml_sent` est le fichier **réellement envoyé**, que seul l'utilisateur détient ; le XML de l'instantané se
  régénère à volonté (`GET /{id}/xml`) et son empreinte est déjà gardée (`xml_sha256`). Le poser d'office ferait
  passer l'instantané pour la preuve de l'envoi et rendrait l'AC-7 vide. Alternative : le poser d'office en
  `other`. Réversible.
- **C-6a-15** (validation P1) — Doublon reconnu sur `(décompte, sha256)` quel que soit le `kind` (clé unique de 84-1,
  C-1-11) : la pièce existante est rendue avec son `kind` et un avertissement si le `kind` demandé diffère, plutôt
  qu'un refus ou une seconde ligne (que la base interdit). Réversible seulement par migration (clé unique).
- **C-6a-16** (validation P1) — Sentinelle de société en tête de la transaction d'écriture (C-0-8, rang 1) : le
  verrou de clé étrangère que pose l'`INSERT` d'une pièce sur `companies` impose de la prendre en premier. Coût : la
  sérialisation des gestes d'écriture d'une même société, déjà la règle du dépôt. *(Précisé par l'harmonisation de
  l'epic, C-0-13 : la sentinelle est prise par `lock_for_update_in_tx` de 84-1 lui-même, rangs 1, 2 et 4 ; aucun
  appel séparé à `acquire_company_sentinel_lock`, AC-4.)*
- **C-6a-17** (validation P2) — Le contrôle « XML bien formé » compte comme malformée toute erreur de déséchappement
  (entité non définie) : `quick-xml` ne signale pas ces cas à la seule lecture des événements ; un XML qu'un autre
  lecteur refuserait ne doit pas être conservé comme « XML envoyé » sans que l'utilisateur le sache. Alternative :
  n'exiger que la structure. Réversible.

### Questions produit

- **Q-6a-3** — Les **fichiers** des pièces d'un décompte entrent-ils dans l'export de souveraineté (ZIP global) ?
  La **table** `vat_return_documents` y entre déjà par 84-1 (`vat_return_documents.csv`, C-1-15) ; le ZIP global
  n'emporte aujourd'hui aucun fichier, et les fichiers restent dans la seule sauvegarde complète (C-1-15). Suivi : non
  pour les fichiers dans cette story.
- **Q-6a-4** — Taille maximale de 10 Mio : suffisante pour un scan joint en `other` ? Suivi : oui.
- *(Q-6a-1 — texte réel du PDF du portail — et Q-6a-2 — confirmation du paiement par une clé d'API — sortent avec
  C-0-11 : elles suivent « Comptabiliser et payer ».)*

## Dev Agent Record

### Agent Model Used

Agent de développement (mode non interactif), skill `bmad-dev-story` suivie à la lettre de son prompt.

### Debug Log References

Journaux des gates sous `kesh-gate-logs/epic-tva/epic-84/e846a/` (hors dépôt).

### Completion Notes List

- **Étape 0** : voir l'entrée du Change Log du 2026-12-09 (lignes lues et ce qui en est fait).
- **Écrit** : dépôt `kesh-db` `repositories/vat_return_documents.rs` (`insert_in_tx`, `find_same_in_tx`,
  `list_by_return`, `find_scoped` ; aucune suppression ni mise à jour ; `uploaded_at` passé par l'appelant) ;
  `document_storage` : `ContentKind`, `detect_content_kind`, `xml_bien_forme`, `mime_for_ext("xml")`,
  `content_disposition` partagé (retiré de `imported_supplier_invoices.rs`), `inbox_import::magic_matches` sur
  `detect_signature` (les seules signatures, sans lecture XML, depuis la revue P1, L4 ; `detect_content_kind` = signatures puis XML) ; route `routes/vat_return_documents.rs` (`post_document`, `list_documents`,
  `get_document`, `enregistrer_piece_in_tx` publique pour la sonde de verrou) ; lectures au service
  `depots_tva` (`GenreDePiece`, `PieceDuDepot`, `pieces_du_depot`, `piece_a_servir`,
  `piece_de_l_enregistrement`, `concordance_avec_l_instantane`) ; cinq codes de refus (`errors.rs`) ; action
  d'audit ; registre des routes (compteurs recomptés) ; i18n quatre locales ; garde de l'AC-16 ; docs.
- **Non écrit, déjà livré par 84-1** (AC-13, T1, T4) : la troisième requête de `read_referenced_files`
  (`backup.rs:651`), le troisième triplet de `ParsedBackup::referenced_files` (`import.rs:121`), la garde
  `colonnes_storage_path_inventaire_clos` (`backup.rs:2839`) et `read_referenced_files_lit_les_pieces_tva`
  (`backup.rs:2780`). Ici, le seul test de sauvegarde est le test 12 de bout en bout.
- **Aucun fichier frontend** ; aucune clé frontend : `sitesTotal` non touché. Aucun écran, donc **aucune capture** (les
  captures sont de 84-6b, fiche AC-17). Aucun E2E Playwright touché ni neuf (aucune spec à lancer).

### File List

- `crates/kesh-db/src/repositories/vat_return_documents.rs` (neuf)
- `crates/kesh-db/src/repositories/mod.rs`, `crates/kesh-db/src/repositories/vat_returns.rs` (`COLONNES_PIECES` en `pub(crate)`)
- `crates/kesh-db/tests/vat_return_documents_repository.rs` (neuf)
- `crates/kesh-api/src/routes/vat_return_documents.rs` (neuf), `crates/kesh-api/src/routes/mod.rs`
- `crates/kesh-api/src/document_storage.rs`, `crates/kesh-api/src/inbox_import.rs`,
  `crates/kesh-api/src/routes/imported_supplier_invoices.rs`
- `crates/kesh-api/src/services/depots_tva.rs`, `crates/kesh-api/src/errors.rs`, `crates/kesh-api/src/lib.rs`,
  `crates/kesh-api/src/audit_labels.rs`, `crates/kesh-api/Cargo.toml` (`quick-xml` promue des dev-dependencies)
- `crates/kesh-api/tests/vat_return_documents_e2e.rs` (neuf), `crates/kesh-api/tests/vat_returns_ecritures_closes.rs`
  (neuf), `crates/kesh-api/tests/audit_route_registry.rs`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `docs/api-external.md`, `docs/manual/fr/chapitres/administration/{sauvegarde-et-restauration,securite}.tex`,
  `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`

## Change Log

- 2026-12-07 — Fiche créée (mode non interactif), statut `drafted`.
- 2026-12-07 — **Validation P1** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 8 LOW, tous issus de la
  fiche d'origine (aucun recyclage : première passe). Remédié dans la fiche : (M1) doublon reconnu sur
  `(décompte, sha256)` sans `kind`, aligné sur `UNIQUE (vat_return_id, sha256)` de 84-1, avertissement
  `VAT_DOCUMENT_ALREADY_ATTACHED`, jamais `500` (AC-6, C-6a-15, test 2) ; (M2) ordre des verrous C-0-8 : sentinelle
  de société avant la ligne `vat_returns` (le verrou de clé étrangère de l'`INSERT` sur `companies` aurait croisé le
  dépôt), `retry_on_deadlock` (AC-4, AC-15, C-6a-16, mutation 12) ; (M3) `404 VAT_RETURN_NOT_FOUND` explicite
  partout (C-0-10, codes dédiés vérifiés à `errors.rs:2287`) ; (M4) montant attendu tiré de l'instantané de 84-1
  (`totals.payableRounded`/`payable`), jamais `amount_due` (C-0-9), plus de cas conditionnel « à défaut » (AC-14,
  T1, Dépendances) ; (M5) lectures par le service de 84-3a sous `EXIGENCE_LIRE_DEPOT` (règles R1-R3, C-3a-12 ;
  AC-10, T4) ; (M6) `securite.tex` (rangs, deux actions d'audit, compteurs recomptés) et gardes G25/G26 (AC-22).
  LOW remédiés : garde `appelants_de_store_document_inventaire_clos` nommée (T3) ; Dépendances 84-1 corrigées
  (`size_bytes >= 0`, pas d'index `(company_id, vat_return_id)`, `DECIMAL(19,4)`, entités `…Record`) ; Q-3a-3
  tranchée (C-6a-14) ; Q-6a-3 alignée sur C-1-15 ; lecture préalable sans verrou pour qu'un identifiant inconnu
  n'écrive aucun fichier (AC-9) ; `uploaded_by` d'une clé d'API précisé (AC-5) ; angle mort pdfium sans délai écrit
  (Sécurité) ; signal de découpage déclaré à l'orchestrateur (Dérogation). Statut laissé `drafted`.
- 2026-12-07 — **Validation P2** (passe complète, modèle B) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 3 LOW avant
  remédiation (hors le changement de périmètre C-0-11, appliqué d'abord et non compté comme finding). **C-0-11
  appliqué** : retrait de la référence RF, du montant confirmé, de `PUT …/payment`, du contrôle ISO 11649, de la
  proposition par la lecture du PDF (anciens AC-8, AC-12 à AC-16, extraction pdfium, `kesh-core`, factorisation du
  mod 97, codes `VAT_RF_REFERENCE_INVALID`, `VAT_RETURN_PAYMENT_LOCKED`, avertissements de montant et de RF, audit
  `vat_return.payment_set`, T1 et ses tests, mutations 1 à 3, 9, 11, C-6a-5/6/7/11 marqués retirés, Q-6a-1/2) ; les
  AC sont renumérotés de 1 à 17 (AC-12 DRY, AC-13 sauvegarde, AC-14 RBAC, AC-15 contrat, AC-16 inventaire, AC-17
  manuel) ; la section de dérogation au splitting est supprimée (trois crates, au plus cinq modules). Findings :
  (M1, fiche d'origine, non recyclage) la sentinelle de société citait `companies.rs:1223`, un `SELECT
  books_locked_through … FOR UPDATE` d'un autre usage, alors que `bank_accounts::acquire_company_sentinel_lock`
  (`bank_accounts.rs:2165`) existe et que 84-3a l'emploie : DRY, remédié (AC-4, T1, Dev Notes) ; (M2, fiche
  d'origine) « XML bien formé » non décidable pour les entités non définies (la lecture d'événements ne les signale
  pas) : critère précisé, test et mutation 7 ajoutés (AC-3, C-6a-17) ; (L1) `services/pieces.rs:180` cité à la
  place de `imported_supplier_invoices.rs:112` ; (L2) `lib.rs:1092` ; (L3) `xmlMatchesSnapshot` absent hors
  `xml_sent` (AC-7). Aucun des MEDIUM ne vient d'une remédiation de la P1. L'entrée P1 ci-dessus, relevé daté,
  garde ses anciens numéros d'AC (AC-10, AC-14, AC-22…) et ses mutations d'avant renumérotation. Grep de la valeur
  après retrait : `payment`, `rfReference`, `amount_due`, `paymentProposal`, `pdfium`, `mod 97` ne subsistent que
  dans les renvois à C-0-11, aux colonnes inertes et à l'inventaire. Statut laissé `drafted` : deux MEDIUM, et le
  retrait de périmètre est une réécriture que la passe suivante doit relire.
- 2026-12-07 — **Validation P3 (ciblée sur la P2)**, passe ciblée, modèle C. Une lentille : la remédiation de la P2
  (C-0-11, M1, M2, L1 à L3, C-6a-17) relue au code (`grep -nF` et lecture ciblée) et contre les fiches 84-1, 84-3a,
  84-6b et le registre. Décompte : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 2 LOW**. Remédié dans la fiche :
  (M1, recyclage de la P1 : le texte de la P1 sur la transaction de dépôt citait `retry_on_deadlock`, `DbError` de
  `kesh-db`, pour une transaction qui rend un `AppError` ; remplacé par `retry_app_on_deadlock`
  (`kesh-api/src/retry.rs:40`), comme 84-3a, AC-4) ; (M2, remédiation de la P2 : la lecture « déséchappée pendant
  la lecture » était fausse pour `quick-xml` 0.42, qui rend les textes et attributs bruts et ne signale l'entité
  inconnue qu'au déséchappement ; AC-3 nomme désormais l'appel explicite, `quick_xml::escape::unescape` (patron
  `kesh-import/src/camt053/mod.rs:359`) et `Attribute::unescape_value`) ; (L1) l'étape 2 de l'ordre des verrous
  (AC-4) était un tiret sans sens : elle est nommée « sautée » avec son motif (C-0-8 ne l'exige que pour un geste
  qui change un statut) ; (L2) références `document_storage.rs` `:142` (et non `:141`) et `:290` (et non `:286`),
  `open_document`, `sha256_of` et `document_is_intact` précisées au code. **Vérifié sans écart** : `acquire_company_
  sentinel_lock` (`bank_accounts.rs:2165`) et l'emploi par 84-3a ; `companies.rs:1223` (autre usage, confirmé) ;
  `services/pieces.rs:180` ; `lib.rs:1092-1107` ; `inbox_import.rs:898` ; `imported_supplier_invoices.rs:802`
  et `:821` ; `document_storage.rs:55`, `:90`, `:588` ; `backup.rs:602`, `:2736` ; `import.rs:115` ;
  `export.rs:177` ; `middleware/auth.rs:39` ; `errors.rs:6167` ; `retry.rs:152` ; `test_fixtures.rs:730` ;
  `quick-xml = "0.42"` (`kesh-import/Cargo.toml:14`) ; codes de refus identiques à ceux de 84-6b. **Retrait C-0-11** :
  aucun résidu de la référence RF, du montant confirmé, de `PUT …/payment`, d'ISO 11649, de la lecture pdfium ni de
  la proposition dans la fiche, hors renvois à « Comptabiliser et payer », colonnes inertes et historique. Hors
  fiche, à reporter : la fiche 84-6b attend encore `PUT …/payment` et `paymentProposal` ; les choix C-6a-1 à C-6a-17
  ne sont pas encore au registre (C-6a-5/6/7/11 à marquer retirés, C-6a-17 à ajouter). Statut laissé `drafted` :
  deux MEDIUM, dont un de la P2 ; passe suivante à demander.
- 2026-12-07 — **Validation P4 (ciblée sur la P3)**, passe ciblée, modèle C. Une lentille : la remédiation de la P3
  (M1 `retry_app_on_deadlock`, M2 déséchappement explicite, L1 étape 2 « sautée », L2 références `document_storage.rs`)
  relue au code (`grep -nF`, lecture ciblée) et contre 84-1, 84-3a, 84-6b et le registre. Décompte : **0 CRITICAL,
  0 HIGH, 1 MEDIUM, 0 LOW**. Remédié dans la fiche : (M1, défaut introduit par la P3 dans le paragraphe qu'elle a
  réécrit) l'AC-4, étape 3, nommait `trouver_pour_maj_in_tx` (« 84-1 D-1 »), fonction absente de 84-1 (aucune
  occurrence du nom, aucune décision D-1 dans 84-1) ; 84-1 nomme `lock_for_update_in_tx` (tableau des fonctions de
  la persistance, verrous 1 à 3 de l'ordre C-0-8), et sa ligne 84-6a (l. 665) l'emploie déjà. Remplacé par ce nom.
  **Vérifié sans écart** : `retry_app_on_deadlock` (`kesh-api/src/retry.rs:40`, opération nommée, `is_app_deadlock`
  à `:29`) et `retry_on_deadlock` de `kesh-db` (`retry.rs:152`, rend `DbError`) ; `quick_xml::escape::unescape`
  (`quick-xml` 0.42.0, `src/escape.rs:236`, rend `Result<Cow, EscapeError>`) et `Attribute::unescape_value`
  (`src/events/attributes.rs:264`) présents dans le registre cargo, `quick-xml` = 0.42.0 au `Cargo.lock` ;
  `kesh-import/src/camt053/mod.rs:359` et `:879` emploient `unescape` ; `acquire_company_sentinel_lock` (`bank_accounts.rs:2165`)
  et son emploi par 84-3a (4 occurrences) ; `vat_returns::file` nommée comme opération de 84-3a. La mention
  `retry_on_deadlock` de la ligne de la validation P1 (l. 491) est un relevé daté : laissée telle quelle. 84-6b ne
  porte plus `PUT …/payment` que sous forme de négation. Hors fiche, rien à signaler. Statut laissé `drafted` :
  un MEDIUM, corrigé sans toucher la production ; passe suivante à demander, selon la règle (aucune boucle close
  sur un MEDIUM).
- 2026-12-07 — **Validation P5 (ciblée sur la P4)**, passe ciblée, modèle C. Une lentille : la remédiation de la P4
  (M1, `lock_for_update_in_tx` à la place de `trouver_pour_maj_in_tx` dans l'AC-4, étape 3) relue au code et contre
  84-1 et 84-3a, et recherche de la valeur corrigée sur toute la fiche. Décompte : **0 CRITICAL, 0 HIGH, 2 MEDIUM,
  0 LOW**. Remédié dans la fiche : (M1, remédiation de la P4 incomplète) `trouver_pour_maj_in_tx` (« 84-1 D-1 »)
  subsistait en trois sites, T0 (lignes à citer au Change Log), T1 (une fonction à « écrire sous ce nom » si 84-1 ne
  la livre pas, ce qui aurait créé un second verrou homonyme de celui de 84-1) et Dépendances 84-1 ; remplacés par
  `lock_for_update_in_tx` (84-1, verrous 1 à 3 de C-0-8). Aucune décision D-1 n'existe dans 84-1 ni au registre.
  (M2, défaut introduit par la P4 : l'AC-4 disait « 2) la ligne `vat_years` **sautée** » et, dans la même phrase,
  « `lock_for_update_in_tx`, verrous 1 à 3 de C-0-8 », alors que 84-1 (l. 315-333) fait prendre à cette fonction la
  sentinelle, `vat_years (company_id, year)` et toutes les versions du décompte.) Choix retenu : la story emploie
  `lock_for_update_in_tx` telle que 84-1 la définit et ne sort pas `vat_years` ; le verrou ne coûte qu'une attente
  sur un geste de la même année, sans effet sur le contenu (sans-effet sur le comportement du produit, non au
  registre). **Vérifié sans écart** : `retry_app_on_deadlock` (`kesh-api/src/retry.rs:40`, `is_app_deadlock` `:29`),
  `retry_on_deadlock` de `kesh-db` (`retry.rs:152`, `DbError`), `acquire_company_sentinel_lock`
  (`bank_accounts.rs:2165`), `quick_xml::escape::unescape` et `quick-xml` 0.42.0 au `Cargo.lock` (`:3106`),
  `services/pieces.rs:180` (`lire_entiere`), `document_storage.rs:90` (`store_document`), `vat_returns::file` (84-3a
  l. 186, 366, 480), `EXIGENCE_LIRE_DEPOT` (84-3a l. 247), `C-3a-12` et `C-3a-11` (84-3a). Fonctions de 84-1 citées
  par la fiche : `lock_for_update_in_tx`, `VatReturnRecord`, `VatReturnDocumentRecord`, `UNIQUE (vat_return_id,
  sha256)` (C-1-11), `read_referenced_files` et `TABLES_TO_TRUNCATE` (sauvegarde), tous présents. Les noms
  `insert_in_tx`, `find_same_in_tx`, `list_by_return`, `find_scoped` ne sont pas dans 84-1 : ils sont de 84-6a, T1,
  « si 84-1 ne l'a pas écrit ». **Hors fiche, à reprendre par 84-1** (non modifiée ici) : ses l. 112-113, 351, 601 et
  665 attribuent encore à 84-6a `rf_reference`, `amount_due` et `set_payment_in_tx`, retirés par C-0-11 ; sa l. 665
  écrit `rf_reference` et `amount_due` au lieu de « aucune colonne de paiement ». Statut laissé `drafted` : deux
  MEDIUM, corrigés sans toucher la production ; passe suivante à demander.
- **2026-12-07 — Harmonisation de l'epic (orchestrateur)** — Fiche alignée sur la table des interfaces de
  l'harmonisation (§ Pièces, rangs de verrou) et sur les décisions C-0-13 et C-0-16. (1) `VAT_DOCUMENT_MAX_BYTES` :
  fichier et forme fixés, `pub(crate) const VAT_DOCUMENT_MAX_BYTES: usize = 10 * 1024 * 1024;` dans
  `routes/vat_return_documents.rs`, une seule déclaration, lue par la garde Vitest de 84-6b (AC-2, T3, C-6a-2
  annoté). (2) Arbitrage A6 : enveloppe du `POST` `{ document: VatReturnDocument, duplicate, xmlMatchesSnapshot,
  warnings: [{ code, message, details? }] }` (AC-5) ; liste en tableau nu de `VatReturnDocument` avec
  `uploadedBy: { id, username }` et `xmlMatchesSnapshot` `null` hors `xml_sent` (AC-9 ; AC-7 : le champ est présent
  et `null` pour les autres genres, au lieu d'absent) ; `details` de `VAT_DOCUMENT_ALREADY_ATTACHED` dans
  l'avertissement (AC-6, T3, tests 1 et 8, C-6a-12 annoté). (3) Verrous : `lock_for_update_in_tx` de 84-1 prend
  lui-même les rangs 1 (sentinelle), 2 (`vat_years`) et 4 (versions de la période) ; aucun appel séparé à
  `acquire_company_sentinel_lock` ; « verrous 1 à 3 de C-0-8 » remplacé par la numérotation des rangs (AC-4, AC-8,
  T1, Dépendances, Dev Notes, C-6a-16 annoté) ; mutation 8 reformulée en variante qui saute un rang. (4) Inventaire
  de l'AC-16 : transition `reopened → filed` (C-0-16, `mark_reopened_refiled_in_tx` de 84-1, appelée par 84-5 au
  dépôt de la concordance), que la garde `vat_returns_ecritures_closes.rs` doit connaître ; colonnes de paiement
  dites déclarées par 84-1 et `NULL` dans tout l'epic. (5) Dépendance 84-6b : la mention périmée de `PUT …/payment`
  et `paymentProposal` remplacée (C-0-11 appliqué aux deux fiches) par ce que 84-6b consomme. (6) Manuel : la story
  crée la sous-section « Les pièces du dépôt », `\label{sec:pieces-depot-tva}`, sous `sec:decompte-tva` après
  `sec:depot-tva`, avec les règles (conservation, aucune suppression, empreinte) ; 84-6b l'écran (AC-17, T7,
  Project Structure Notes). Contexte et References citent C-0-13, C-0-16 et l'arbitrage A6. Entrées passées du
  Change Log non modifiées ; statut laissé `drafted`.
- 2026-12-07 — **Validation P6 (ciblée sur l'harmonisation)**, passe ciblée, modèle C. Une lentille : la remédiation de
  l'harmonisation (commit `5bad6c58a`) relue au code (`grep -nF` et lectures ciblées : `acquire_company_sentinel_lock`
  `kesh-db/src/repositories/bank_accounts.rs:2165`, `retry_app_on_deadlock` `kesh-api/src/retry.rs:40`, `lire_entiere`
  `services/pieces.rs:180`, `quick_xml::escape::unescape` `kesh-import/src/camt053/mod.rs:359`, `sonde_verrou_nowait`
  `kesh-db/src/test_fixtures.rs:730`, `appelants_de_store_document_inventaire_clos` `document_storage.rs:588`,
  `read_referenced_files` `backup.rs:602`, `colonnes_storage_path_inventaire_clos` `backup.rs:2736`, `import.rs:115`) et
  contre la table des interfaces partagées (§ 1 à § 6), les décisions C-0-8, C-0-10, C-0-11, C-0-13, C-0-16 et la
  fiche 84-1 (AC-4, ordre des verrous, horodatages, sauvegarde l. 424-436). Décompte : **0 CRITICAL, 0 HIGH, 1 MEDIUM,
  2 LOW**. Remédié dans la fiche : (M1, défaut de propriété, non introduit par l'harmonisation : T1, T4 et la liste des
  tests prescrits attribuaient à 84-6a, sans condition, la troisième requête de `read_referenced_files`, le troisième
  triplet de `ParsedBackup::referenced_files`, la colonne de `colonnes_storage_path_inventaire_clos` et le test
  `read_referenced_files_lit_les_pieces_tva`, alors que la table des interfaces (§ 1, propriétaire 84-1), C-1-23 et
  84-1 (l. 424-436 : « 84-6a n'a plus qu'à écrire les pièces ») les donnent à 84-1 ; seul AC-13 était conditionnel.
  Remédié : propriété 84-1, reprise ici seulement si 84-1 ne les livre pas, tests de bout en bout seuls) ; (L1) Dev Notes
  « hors de la dernière ligne », phrase sans sens et contraire à AC-16, remplacée par « hors de la restauration
  (`TABLES_TO_TRUNCATE`) » ; (L2) `uploaded_at` sans source fixée : passé de l'horloge injectable de l'API (AC-5), règle
  des horodatages de 84-1, le défaut SQL ne servant qu'aux insertions de test ; le tri de la liste (AC-9) en dépend.
  **Vérifié sans écart** : la table des interfaces (§ 6 : routes, enveloppe, tableau nu, refus, avertissements, audit,
  `VAT_DOCUMENT_MAX_BYTES`), le rang 1, 2 et 4 de `lock_for_update_in_tx` (84-1 l. 359), les rangs de C-0-13, les trois
  transitions de la garde de l'AC-16 (table § 1, C-0-16), les références de code de l'harmonisation, la fiche 84-6b
  (enveloppe, tableau, constante, codes). **Hors fiche, à reporter** : 84-1 l. 426 et 794 citent un « AC-18 » de 84-6a,
  qui n'en a que dix-sept (la sauvegarde y est attribuée à 84-1, comme ici). Statut laissé `drafted` : un MEDIUM.
- 2026-12-07 — **Validation P7 (ciblée sur la P6)**, passe ciblée, modèle C. Une lentille : la remédiation de la P6
  (commit `816ea99ea`), relue au code (`kesh-api/src/horloge.rs:21`, `AppState.horloge` `lib.rs:129`) et contre 84-1
  (C-1-23, l. 424-436 ; règle d'horloge l. 325 ; AC-4 l. 193) et la table des interfaces. Valeurs greppées dans la fiche :
  `read_referenced_files`, `referenced_files`, `colonnes_storage_path_inventaire_clos`, `uploaded_at`, `horloge`, `AC-13`.
  Décompte : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW**. Remédié : (M1, défaut introduit par la P6) T1 prescrivait encore
  « test d'export qui voit la pièce (patron `backup.rs:2700-2726`) : seul test de sauvegarde de cette story », alors que ce
  test est `read_referenced_files_lit_les_pieces_tva`, écrit par 84-1 (C-1-23, d), et que les tests prescrits et AC-13
  disaient « n'ajoute que les tests de bout en bout » : doublon possible et contradiction ; T1 nomme désormais le test de
  84-1 et ne garde que le test 12 de bout en bout ; (L1) la P6 citait « la règle des horodatages de 84-1 » pour
  `uploaded_at`, or 84-1 (l. 325) ne nomme que `created_at`, `filed_at`, `reopened_at` : citation corrigée et signature
  `insert_in_tx(…, uploaded_at: NaiveDateTime)` précisée en T1. **Vérifié sans écart** : « hors de la restauration
  (`TABLES_TO_TRUNCATE`) » cohérent avec AC-16 et la table de la garde ; tri de la liste (AC-9) sur `uploaded_at` puis `id` ;
  propriété de la sauvegarde conforme à 84-1 ; mutation 6 ; fiche 84-6b non touchée. **À reprendre par 84-1** (non
  modifiée) : l. 325, étendre la liste d'horloge à `uploaded_at` (passé par 84-6a), l. 426 et 794 « AC-18 » inexistant
  (84-6a n'a que dix-sept AC). Statut laissé `drafted` : un MEDIUM.
- 2026-12-07 — **Validation P8 (ciblée sur la P7)**, passe ciblée, modèle C (huitième et dernière passe permise). Une
  lentille : la remédiation de la P7 (commit `11f54bfc7`) relue au code et contre 84-1 : `read_referenced_files_lit_les_pieces_tva`
  et `colonnes_storage_path_inventaire_clos` (84-1 l. 424-436, C-1-23 d), règle d'horloge de 84-1 l. 325-328
  (`created_at`, `filed_at`, `reopened_at`, convertis en `NaiveDateTime`), `kesh-api/src/horloge.rs:20-21`, `AppState.horloge`
  `kesh-api/src/lib.rs:123-130`. Valeurs greppées dans la fiche : « seul test », « test d'export », `2700-2726`,
  « horodatages », `AC-18` (sans occurrence hors du Change Log et des renvois à 84-1), `uploaded_at`. Décompte :
  **0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW**. Remédié dans la fiche : (M1, défaut de testabilité laissé par la P7 : la
  source de `uploaded_at` était fixée (AC-5) mais aucun test ni mutation ne la pinait, le défaut SQL `CURRENT_TIMESTAMP(3)`
  pouvait revenir sans qu'un test rougisse, alors que AC-9 trie sur cette colonne) : test 1 de bout en bout vérifie
  `uploaded_at` égal à l'instant de l'horloge arrêtée (`horloge::horloge_de_test` remplacée), mutation 9 ajoutée
  (défaut SQL ou heure système → test 1). **Vérifié sans écart** : le test d'export `read_referenced_files_lit_les_pieces_tva`
  et la garde `colonnes_storage_path_inventaire_clos` sont bien écrits par 84-1 ; T1, T4, AC-13 et la liste des tests
  prescrits ne se contredisent plus (le seul test de sauvegarde de 84-6a est le test 12) ; `uploaded_at` cité à la
  règle d'horloge de 84-1 en termes exacts ; aucun « AC-18 » résiduel dans la fiche (17 AC). **Hors fiche, à reprendre
  par 84-1 (non modifiée ici)** : l. 325, étendre la liste « `created_at`, `filed_at`, `reopened_at` » à `uploaded_at`
  (passé par 84-6a) ; l. 428 et 796, « AC-18 » de 84-6a qui n'existe pas. Axes non exercés : compilation et tests
  (interdits par les consignes), fiches 84-2, 84-3a, 84-3b, 84-4a, 84-4b, 84-5, 84-6b. **Recontrôle à l'étape 0 du
  développement** (ligne lue : 84-6a, AC-5 et test 1, à recontrôler contre le code livré par 84-1 pour la source de
  l'horloge). Statut laissé `drafted` : un MEDIUM, remédié sans toucher la production ; passe suivante à demander.

- **Clôture de la validation au plafond (orchestrateur, 2026-12-07)** — Huit passes faites ; la P8 a rendu un MEDIUM (test de la source de `uploaded_at`) remédié dans la fiche sans toucher la production. Clôture au plafond selon la règle du `CLAUDE.md` (« une validation peut se clore au plafond de huit passes sur des MEDIUM corrigés ») : **recontrôle obligatoire à l'étape 0 du développement**, ligne lue citée au Change Log — test 1 (`uploaded_at` égal à l'horloge arrêtée) et mutation 9, confrontés au code livré par 84-1 (règle des horodatages). Statut `ready-for-dev`.

- **2026-12-09 — Développement, étape 0 (recontrôle, lignes lues)**.
  (1) **Horloge de `uploaded_at`** (recontrôle exigé par la clôture au plafond) : `routes/vat_return_documents.rs:263`
  `let uploaded_at = horloge.maintenant().naive_utc();`, lu dans la transaction **après** `lock_for_update_in_tx`
  (C-0-18), l'horloge étant `&*state.horloge` (`AppState.horloge`, `kesh-api/src/horloge.rs:21`) ; jamais `Utc::now()`
  ni le défaut SQL. Doc du dépôt de 84-1 (`kesh-db/src/repositories/vat_returns.rs:12-15`) : « `created_at`, `filed_at`
  et `reopened_at` sont passés par l'appelant » ; `insert_in_tx` de 84-6a reçoit `uploaded_at` au même titre. Test 1 et
  mutation 9 : `piece_du_portail_jointe_a_un_depot` compare `CAST(uploaded_at AS CHAR)` à l'instant de l'horloge arrêtée.
  (2) **Entité** `VatReturnDocumentRecord` : `kesh-db/src/entities/vat_return.rs:178` (11 colonnes, `uploaded_at:
  NaiveDateTime`) — réemployée. (3) **Verrou** `lock_for_update_in_tx(tx, company_id, id) -> VatReturnRecord`
  (`vat_returns.rs:221`, rangs 1, 2 et 4, sentinelle prise par `sentinelle_et_localisation`) — appelé seul, aucun appel
  séparé à la sentinelle. (4) **Introuvable** : `AppError::VatReturnNotFound { vat_return_id }` (`errors.rs:1103`,
  `404 VAT_RETURN_NOT_FOUND`, C-0-10) — la reprise croisée « 84-3a a choisi `404 NOT_FOUND` » est caduque : le code livré
  est bien `VAT_RETURN_NOT_FOUND`. (5) **AC-13 déjà fait par 84-1** : `backup.rs:651` (troisième requête), `import.rs:121`
  (troisième triplet), `colonnes_storage_path_inventaire_clos` (`backup.rs:2839`), `read_referenced_files_lit_les_pieces_tva`
  (`backup.rs:2780`) : rien réécrit ici. (6) **P6** : aucune migration, `grep migrations.len()` sans objet.
  (7) **Interfaces partagées** § 6 : constante sous la forme exacte (`routes/vat_return_documents.rs`), enveloppe du
  `POST`, tableau nu, codes de refus et d'avertissement, audit — conformes. (8) **Reprises croisées** : l. 8 (pas de
  `DELETE`, 405) appliquée ; l. 27 (`VAT_DOCUMENT_MAX_BYTES`, `details { existingKind, requestedKind }`) appliquée ;
  l. 69 (pièces de la concordance `annual`) : la route ne regarde pas le genre, test
  `concordance_annuelle_porte_ses_pieces` ; après la fusion de 84-5 (`a4ae2d9c5`, fusion `6212a4c55`), le manuel de
  84-5 (« Le fichier envoyé et la confirmation du portail se joignent au dépôt comme pièces ») est rendu vrai.
  (9) Registre : aucune décision C-0-* contredite.
- **2026-12-09 — Écarts et choix du développement**. **C-6a-18** : la signature PDF de `detect_content_kind` est
  `%PDF-` (AC-3) ; `inbox_import::magic_matches` la partage et passe de `%PDF` à `%PDF-` (en-tête ISO 32000 ; aucun
  test ni fichier réel n'est concerné). Alternative : garder `%PDF` à l'import seul (deux règles). Réversible.
  **C-6a-19** : `Attribute::unescape_value` est dépréciée en quick-xml 0.42 (clippy `-D warnings` la refuserait) :
  `normalized_value(XmlVersion::Implicit1_0)`, même résolution des entités prédéfinies, est employée ; et les références
  d'entité, émises à part (`Event::GeneralRef`) depuis 0.39, sont résolues explicitement (caractère ou entité prédéfinie,
  sinon mal formé) — l'`unescape` du texte de la fiche reste appelé. **C-6a-20** : `details` ajoutés aux refus neufs
  (`VAT_RETURN_NOT_FILED { vatReturnId, status }`, `VAT_DOCUMENT_TOO_LARGE { maxBytes }`, `VAT_RETURN_DOCUMENT_NOT_FOUND
  { vatReturnId, documentId }`, `VAT_RETURN_DOCUMENT_GONE { documentId }`), la fiche n'en fixant pas. **C-6a-21** : nom
  d'origine absent → `piece.<ext>` plutôt qu'un refus. **C-6a-22** : `enregistrer_piece_in_tx` publique (sonde de verrou
  de la mutation 8 sur la transaction de la route elle-même). Clés des avertissements :
  `vat-return-document-warning-*` (pas d'espace de noms `warning-`). Tests écrits avant le code mais compilés après
  (aucune commande cargo permise avant la libération de la cible) : le rouge se constate par les mutations.
- **2026-12-09 — Revue de code P1** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW**, toutes
  prémisses vérifiées au code. Corrigés (commit `1574614a6`) : **M1** — la garde de l'AC-16 énumérait des formes
  (motif `UPDATE\s+vat_returns…`) et laissait passer l'upsert, `TRUNCATE`, la suppression multi-tables, la jointure
  d'un `UPDATE`, les accents graves : réécrite sur le classeur du dépôt `kesh_db::sql_lexical` (`est_ecriture`,
  `tables_nommees`, `premier_mot_cle`) et l'analyse lexicale partagée `kesh-db/tests/lexique`, liste close par
  `(fichier, fonction, verbe, table)` insertions comprises, `INSERT … ON DUPLICATE KEY UPDATE` classé à part et
  jamais admis ; anti-test-muet sur chacune des formes. **L1** blanc avant la déclaration XML refusé (cas ajouté à
  `xml_bien_forme_refuse`). **L2** nom de l'auteur illisible après le commit : `null` et `warn`, plus de `500` pour
  une pièce enregistrée. **L3** borne du message tirée de la constante (`{ $maxMib }`, quatre locales, `t_args`) ;
  `api-external.md` et le manuel gardent « 10 Mio », valeur documentée (accepté). **L4** `detect_signature` (octets de
  tête seuls) pour l'import de la boîte de réception, `detect_content_kind` = signatures puis XML ; écart à la lettre
  de l'AC-12 (a) (« `detect_content_kind` remplace `magic_matches` ») : la règle partagée est la même fonction de
  signatures, l'import ne lit pas en XML ce qu'il refuse ; C-6a-18 vaut pour `detect_signature`. **L5** fiche
  `review`, T0 à T7 cochées (T8 au relevé des gates). **L6** champ multipart sans nom nommé « (sans nom) ».
- **2026-12-09 — Revue de code P2** (passe ciblée sur `1574614a6`, modèle B) : **0/0/0/5**. Corrigés : L1 (fiche :
  statut, cases, entrées P1/P2, Dev Agent Record juste sur `detect_signature`, commité) ; L2 (`taille_bornee` asserte
  le message exact « … de 10 Mio. » et l'absence de `{`/`$` : la variable résolue ; une borne réécrite en dur à la
  même valeur reste invisible, accepté) ; L3 (test du champ sans nom par un corps multipart écrit à la main ; le nom
  `null` après une panne de base, non provocable, accepté sans test) ; L4 (commentaire du détecteur : « la lecture la
  plus riche », non une union). Renvoyé : L5 (`vat_return_lines` hors de la garde) en texte d'issue au rapport.
- **2026-12-10 — Gates** (au commit `07ae0bf6a`, dernier commit de code Rust). `cargo fmt --check` vert ;
  `clippy --workspace --all-targets -D warnings` vert (à `bf84e92ac`, code Rust de `07ae0bf6a` identique hors tests,
  compilés par la nextest) ; **nextest complète** (profil ci, place 1, base remise à zéro) : **8757 passés, 0 échec**,
  28 ignorés, 1529 s. nextest ciblée d'abord : deux attentes de test fausses corrigées (`07ae0bf6a` : repli ASCII de
  « été » qui garde le « t » ; le doublon d'un `xml_sent` différent porte aussi `VAT_XML_SENT_DIFFERS`, AC-7 ; le refus
  d'import d'une pièce altérée est le refus existant, au message générique, la pièce n'étant nommée qu'au journal du
  serveur — écart au test 12 de la fiche, qui la voulait nommée dans la réponse). **Mutations** (relevées sur les
  binaires ciblés, journaux `e846a/mut/`) : 1 (extension) → test 4 ; 2 (filtre `vat_return_id`) → test 9 et
  `pieces_listees_par_societe_et_decompte` ; 3 (filtre `company_id` de la liste) → `pieces_listees_par_societe_et_decompte`
  seul (le test 9 passe : le décompte est contrôlé par société avant la liste) ; 4 (toujours `true`) → tests 2 et 3 ;
  5 (refus du XML différent) → tests 2 et 3 ; 7 (entité ignorée) → `xml_bien_forme_refuse` et test 4 ; 9 (heure système)
  → test 1. Non rejouées : 6 (code de 84-1, tenu par `read_referenced_files_lit_les_pieces_tva`) et 8 (sonde verte
  sans mutation, deux tests). **Gate frontend** (`front.sh 6a final`) : check vert, lint-i18n-ownership vert, build
  vert, **test:unit rouge : 2 échecs / 8417** (`vat-refusals.test.ts` : la garde du tableau des codes `VAT_*` de la § 10
  de `api-external.md` ne connaissait pas les cinq refus neufs) ; corrigé (codes ajoutés à `AUTRES_CODES_VAT`,
  commit suivant) **sans relance** (pause demandée par l'orchestrateur) : le gate frontend reste à rejouer. Aucun E2E :
  aucune spec ni aucun écran touchés. T8 non cochée tant que le gate frontend n'a pas été rejoué.
- **2026-12-10 — Gate frontend rejoué** (`front.sh 6a final2`, à `5b75b5278`, npm seul) : check, lint-i18n-ownership,
  build verts ; **test:unit 8417/8417** (473 fichiers). T8 cochée : tous les gates du dernier commit de code sont verts
  (nextest complète 8757/8757 à `07ae0bf6a`, code Rust inchangé depuis ; aucun E2E, aucune spec ni écran touchés).
