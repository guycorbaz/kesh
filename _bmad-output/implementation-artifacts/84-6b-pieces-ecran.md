# Story 84-6b : Les pièces du dépôt, l'écran

Status: done

*Epic 84 « Les décomptes TVA déposés » (TVA-4 de la conception). Fiche écrite le 2026-12-07 en mode non
interactif ; les choix sont écrits sous « Choix autonomes et questions produit » (C-6b-k, Q-6b-k), à reporter au
registre par l'orchestrateur. Story déjà découpée au kickoff (C-0-6) : le serveur est 84-6a, cette story est
l'écran seul ; périmètre réduit par C-0-11 à la validation P1 (pièces seulement : ni référence RF ni montant). Les attentes envers les fiches sœurs sont à la section « Dépendances » et se recontrôlent à l'étape 0
(T0).*

## Story

En tant que **Comptable ou Administrateur** d'une société assujettie,
je veux **joindre au décompte TVA que je viens de déposer le XML envoyé et le PDF rendu par le portail de l'AFC (ou
toute autre pièce), voir les pièces conservées et les télécharger**,
afin que **chaque dépôt garde ses preuves dans Kesh pendant le délai légal**.

En tant qu'utilisateur en **Consultation**, je veux voir les pièces d'un dépôt et les télécharger, sans pouvoir en
ajouter.

## Contexte

- **Conception § 6.2** : chaque dépôt garde à part le XML envoyé, le PDF du portail et toute autre pièce. Aucune
  suppression (art. 70 al. 2-3 et 42 al. 6 LTVA : 10 ans, 20 ans pour les immeubles).
- ⚠️ **Périmètre réduit par C-0-11 (registre, appliqué à la validation P1)** : la **référence RF, le montant
  confirmé, leur proposition par la lecture du PDF et le panneau « Paiement »** ne sont **plus** de cette story :
  ils rejoignent « Comptabiliser et payer » (#397, hors epic, C-0-3). Cette story ne rend aucun contrôle de paiement,
  n'appelle aucun `PUT …/payment`, ne lit pas `amountDue`, `rfReference`, `settlementEntryId` ni le montant attendu.
  Les colonnes `rf_reference` et `amount_due` restent `NULL`.
- **Serveur (84-6a, fiche `84-6a-pieces-serveur.md`, réduite par C-0-11)** : `POST /api/v1/vat-returns/{id}/documents`
  (multipart `kind` + `file`, réponse `201`, ou `200` doublon, `{ document: VatReturnDocument, duplicate,
  xmlMatchesSnapshot, warnings: [{ code, message, details? }] }`), `GET …/documents` (tableau nu de
  `VatReturnDocument`), `GET …/documents/{docId}` (octets, `Content-Disposition`, `410 VAT_RETURN_DOCUMENT_GONE` si le
  fichier n'est plus la pièce, `404 VAT_RETURN_DOCUMENT_NOT_FOUND`). Pièces admises sur `filed`, `reopened`, `superseded` ; brouillon
  refusé (`409 VAT_RETURN_NOT_FILED`). Pas de route de suppression (C-6a-4). Écriture : Comptable et Administrateur ;
  lecture : tout rôle.
- **Écran du dépôt (84-3b, fiche `84-3b-depot-ecran.md`)** : le panneau de la période `VatFilingPanel.svelte`
  (dossier `frontend/src/lib/features/vat-returns/`, clés `vat-returns-*`), monté par `VatFormScreen.svelte` de 83-2b,
  qui rend un brouillon (84-3b AC-5) ou un décompte déposé en lecture seule (AC-8 ; rouvert, AC-10) et laisse le
  repère `<!-- 84-6b : pièces -->` (84-3b C-3b-5, D-5) ; 84-4b lit une version passée par la même vue (84-4b D-3,
  D-7). **Écran de la concordance (84-5 AC-21)** : la section `VatAnnualReconciliation.svelte`, même dossier, qui
  montre la concordance déposée (`annual.filedId`). Cette story **ajoute un panneau** (les pièces) à ces deux vues et
  ne crée aucune page.
- **Registre** : C-0-3 (comptabiliser et payer hors de l'epic : les pièces ne sont pas encore les justificatifs d'une
  écriture), C-0-5 (table propre), C-0-10 (`404 VAT_RETURN_NOT_FOUND`), C-0-11 (périmètre ci-dessus).
- **Principe « Kesh signale, ne bloque pas »** : un XML différent de l'instantané est un avertissement, jamais un
  refus ; une pièce déjà jointe n'est pas une erreur.
- **Contrat de l'API** : inchangé par cette story (elle consomme 84-6a). `docs/api-external.md` n'est pas modifié ;
  T0 vérifie que la section de 84-6a décrit bien les champs que l'écran lit (Dépendances).

## Acceptance Criteria

### Place et état

1. **AC-1 — Un panneau sur tout décompte non brouillon, période ou concordance.** `VatReturnDocumentsPanel.svelte`
   (`data-testid="vat-return-documents"`), propriétés `returnId`, `status`, `onStale` (aucune autre : le panneau lit
   ses propres données ; `onStale` est reçu de l'hôte : dans `VatFilingPanel`, le rappel `onStale()` que 84-3b passe
   aux panneaux insérés — son `onUpdated(vatReturn)` n'est pas pris, joindre une pièce ne change pas le décompte ;
   dans `VatAnnualReconciliation`, sa relecture de `…/annual-reconciliation`). Quand `status` ∈ {`filed`, `reopened`, `superseded`}, il rend le panneau **Pièces du
   dépôt** ; pour un brouillon (`draft`), pas de liste ni de formulaire : une phrase
   `vat-returns-documents-after-filing` (« Les pièces se joignent une fois le décompte déposé. »). Il est monté
   (une ligne chacun, C-6b-13) : (a) dans `VatFilingPanel.svelte` de 84-3b, au repère `<!-- 84-6b : pièces -->` de la
   lecture seule (décompte déposé ou rouvert, `returnId` = le décompte affiché, jamais le brouillon qui le
   surmonte), et dans la branche du brouillon (phrase) ; la lecture d'une version remplacée (84-4b, même vue) le rend
   sans autre code ; (b) dans `VatAnnualReconciliation.svelte` de 84-5, au repère
   `<!-- 84-6b : pièces (concordance) -->`, sous le bandeau « Concordance déposée »
   (`returnId` = `annual.filedId`, `status` = `filed`, câblé : c'est juste, car une concordance déposée ne se rouvre
   ni ne se remplace — aucun rectificatif d'un `annual`, aucune seconde concordance pour l'année, C-0-12 ; refus
   `VAT_RETURN_NOT_REOPENABLE` `annual_not_correctable` de 84-4a —, si bien qu'elle reste toujours `filed`) et sous
   le brouillon de concordance (phrase) : une concordance
   est un dépôt comme un autre (conception § 6.2 « chaque dépôt » ; 84-6a admet tout `kind`). Vitest : rendus pour
   les quatre statuts ; montage dans les deux vues hôtes (un rendu de chacune, fixture déposée → panneau présent,
   brouillon → phrase).
2. **AC-2 — Lecture à l'ouverture, sans course.** Le panneau lit `GET …/documents` au montage et après chaque ajout
   (réussi ou d'issue inconnue) ; une réponse arrivée pour un décompte précédent (l'utilisateur a changé de période
   ou de version en vol) est ignorée (numéro de lecture, patron `openSeq` de `reports/EntryDocuments.svelte:50-66`).
   Un envoi part vers le `returnId` lu au clic ; si `returnId` change pendant l'envoi, le formulaire est remis à zéro
   pour le nouveau décompte, et la réponse de l'ancien envoi ne fait qu'une notification (ni relecture de la liste
   affichée, ni message sous le formulaire). États : chargement (`role="status"`), erreur (`role="alert"`, `errorMessageOf`), liste vide
   (`vat-returns-documents-none`, « Aucune pièce jointe pour ce dépôt. »), liste. Vitest : les quatre états et la
   réponse périmée ignorée.

### La liste des pièces

3. **AC-3 — Colonnes.** Un tableau (`$lib/components/ui/table`), une ligne par pièce dans l'ordre de la réponse
   (`uploadedAt` puis `id`, tri du serveur, non retrié) : **genre** (libellé de `VAT_RETURN_DOCUMENT_KIND_LABELS` :
   « XML envoyé », « PDF du portail », « Autre pièce »), **nom** (`originalFilename`, texte échappé, aucun `@html`),
   **taille** (`formatBackupSize(sizeBytes, locale)`, `admin-backup/backup-format.ts:13`, unités décimales : la borne de
   10 Mio s'y lit « 10,5 Mo », C-6b-12), **date** (`formatSwissDateTime`, `shared/utils/swiss-date.ts:79`, heure de
   Zurich — le formateur que 84-3b emploie dans le même panneau pour la date du dépôt, C-6b-14), **auteur**
   (`uploadedBy.username`), **empreinte** abrégée par `shortHash` (`vat-returns-labels.ts`, fonction de 84-3b, réemployée ici : 12 premiers
   caractères suivis de « … », C-6b-5), l'empreinte entière en `title` et dans le libellé accessible, et le bouton **Télécharger**. Vitest : chaque colonne, nom accentué et nom contenant `<b>` rendus en texte.
4. **AC-4 — Le XML envoyé qui n'est pas celui de l'instantané.** Pour une pièce `xml_sent` dont
   `xmlMatchesSnapshot === false`, la ligne porte un avertissement visible (icône et texte
   `vat-returns-documents-xml-differs`, « Ce XML n'est pas celui que Kesh a figé au dépôt : vérifiez que c'est bien
   le fichier envoyé. »), avec la couleur d'avertissement de Kesh (jeton existant, pas de couleur en dur) ;
   `true` : une mention discrète `vat-returns-documents-xml-matches` (« Identique au XML du dépôt ») ; `null` ou
   absent : rien. Ce n'est **jamais** un refus ni un blocage. Vitest : les trois valeurs.
5. **AC-5 — Aucune suppression, et pourquoi.** Aucun bouton, lien ni menu de suppression d'une pièce (Vitest : aucun
   élément interactif — rôles `button`, `link`, `menuitem` — dont le nom accessible ou le `data-testid` contient
   « supprimer », `delete`, `remove` ; la note de conservation, du texte, n'est pas concernée). Sous la liste, une note
   permanente `vat-returns-documents-retention` : « Les pièces d'un dépôt ne se suppriment pas : la loi impose de les
   conserver dix ans (vingt pour les pièces relatives aux immeubles, art. 70 al. 2-3 LTVA). Une pièce jointe par erreur reste ; joignez la bonne à
   côté. »
6. **AC-6 — Téléchargement.** Le bouton lit `GET …/documents/{docId}` par `apiClient.getBlob`
   (`shared/utils/api-client.ts:655`, jeton et renouvellement compris), puis `triggerDownload` avec le nom de
   `parseContentDispositionFilename` et, à défaut, `originalFilename` (`shared/utils/download.ts:26`, `:65` — aucune
   huitième copie ; patron `payment-batches/payment-batches.api.ts:72-76`). Pendant la lecture, le bouton est
   inactif. Refus, affichés par `notifyError` avec le message du serveur (`errorMessageOf`, C-6b-2 : une seule
   traduction par refus, celle de 84-6a) : `410 VAT_RETURN_DOCUMENT_GONE` → message du serveur (la conduite à tenir —
   restaurer la sauvegarde complète — est au manuel, AC-14) ; `404 VAT_RETURN_DOCUMENT_NOT_FOUND` → message du serveur
   **et** relecture de la liste (la pièce n'est plus là pour cette vue) ; toute autre erreur de même.
   Vitest : nom tiré de l'en-tête, repli sur le nom d'origine, `410 VAT_RETURN_DOCUMENT_GONE`,
   `404 VAT_RETURN_DOCUMENT_NOT_FOUND` avec relecture, bouton inactif pendant
   la lecture.

### Ajouter une pièce

7. **AC-7 — Le formulaire d'ajout (Comptable et Administrateur).** Un choix du **genre** (trois boutons radio,
   `xml_sent`, `portal_pdf`, `other`, libellés de l'AC-3, aucun présélectionné tant qu'aucune pièce n'existe ; puis
   présélection du premier genre que le décompte n'a pas encore, dans l'ordre `xml_sent`, `portal_pdf`, `other`),
   une zone de dépôt ou de choix de fichier (patron `bank-import/BankImportUpload.svelte:403-437` : zone cliquable,
   touche Entrée ou Espace, glisser-déposer, `<input type="file" class="hidden">`,
   `data-testid="vat-return-documents-file-input"`), et le bouton **Joindre**, inactif tant qu'un genre et un
   fichier ne sont pas choisis ou qu'un envoi est en cours. `accept` suit le genre (`.xml,application/xml,text/xml` ;
   `.pdf,application/pdf` ; `.pdf,.png,.jpg,.jpeg,.xml`) : une aide, non un contrôle (C-6b-3).
8. **AC-8 — Contrôle de taille et de vide côté écran.** Avant tout envoi : un fichier de **0 octet** →
   `vat-returns-documents-empty-file` ; un fichier de plus de `VAT_DOCUMENT_MAX_BYTES` (10 Mio = 10 × 1 048 576
   octets, constante exportée de `vat-return-documents.ts`) → `vat-returns-documents-too-large` (« Ce fichier
   dépasse { $max } : Kesh n'accepte pas de pièce plus grande. », `$max` = `formatBackupSize(VAT_DOCUMENT_MAX_BYTES,
   locale)`) ; aucun appel réseau dans les deux cas. **Exactement** la borne : envoyé. Une **garde Vitest** lit
   `crates/kesh-api/src/routes/vat_return_documents.rs` (fichier fixé par 84-6a, qui y déclare
   `pub(crate) const VAT_DOCUMENT_MAX_BYTES: usize = 10 * 1024 * 1024;` une seule fois ; présence recontrôlée à T0)
   et en extrait la déclaration `const VAT_DOCUMENT_MAX_BYTES` (toute visibilité admise : rien, `pub`, `pub(crate)` ;
   type entier quelconque — tolérance de la garde, la forme attendue reste celle de 84-6a) : sa valeur est un produit d'entiers
   littéraux (`10 * 1024 * 1024`, séparateurs `_` admis), évalué par la garde ; la garde **échoue** (elle ne saute
   jamais) si le fichier est introuvable, si le fichier ne porte pas **exactement une** telle déclaration, ou si sa
   valeur n'est pas un produit d'entiers littéraux, puis exige l'égalité avec la constante de l'écran (une borne qui
   dérive d'un côté rougit).
   Vitest : 0 octet, borne, borne + 1 (aucun `fetch`).
9. **AC-9 — L'envoi.** `apiClient.postFormData` (`api-client.ts:682`) sur `/api/v1/vat-returns/{id}/documents`,
   **avec `{ retry: false, timeoutMs: VAT_DOCUMENT_UPLOAD_TIMEOUT_MS }`** (5 minutes, constante de
   `vat-return-documents.ts` : le délai par défaut de 30 s coupe un envoi de 10 Mio sur une ligne lente alors que le
   serveur l'écrit, C-6b-9), `FormData` à deux champs `kind` et `file` (nom d'origine conservé), rien d'autre.
   Réponse :
   - `201` → notification `vat-returns-documents-added` (« Pièce jointe. »), liste relue, formulaire remis à zéro
     (fichier vidé, `input.value = ''` pour pouvoir rejoindre le même fichier) ;
   - `200` avec `duplicate: true` → notification d'information `vat-returns-documents-duplicate` (« Cette pièce est
     déjà jointe à ce dépôt. »), liste relue, aucune erreur ; si les `warnings` portent
     `VAT_DOCUMENT_ALREADY_ATTACHED` (même fichier déjà joint sous **un autre genre** : le serveur rend la pièce
     existante avec **son** genre, 84-6a AC-6), la notification d'avertissement
     `vat-returns-documents-already-attached` (« Ce fichier était déjà joint comme { $existing } : il y reste sous ce
     genre. », `$existing` = libellé de `details.existingKind` par `VAT_RETURN_DOCUMENT_KIND_LABELS`) remplace
     l'information ;
   - `xmlMatchesSnapshot === false` (genre `xml_sent`, ou `warnings` portant `VAT_XML_SENT_DIFFERS`) → en plus,
     l'avertissement de l'AC-4 en notification (`notifyWarning`) ;
   - tout autre code de `warnings`, inconnu de l'écran → son `message` (traduit par le serveur) en notification
     d'avertissement (table exportée `VAT_DOCUMENT_WARNING_LABELS`, repli sur le `message` du serveur).
   Vitest : forme exacte du `FormData` et options de l'appel, les deux réponses, les trois avertissements, le code
   inconnu.
10. **AC-10 — Les refus du serveur et l'issue inconnue.** Le texte affiché est celui du serveur (`errorMessageOf`,
    déjà traduit dans la locale), **placé sous le formulaire d'ajout** (`role="alert"`) et non en simple
    notification ; le formulaire garde le genre et le fichier choisis. Codes connus : `413 VAT_DOCUMENT_TOO_LARGE`
    et `400 VAT_DOCUMENT_INVALID_TYPE` (le fichier ne correspond pas au genre — le message du serveur le dit, et
    l'écran ajoute `vat-returns-documents-invalid-type-hint` : « Vérifiez le genre choisi : un PDF du portail doit
    être un PDF, un XML envoyé un fichier XML. ») ; `409 VAT_RETURN_NOT_FILED` (cas défensif : aucune transition ne
    ramène un dépôt au brouillon, 84-6a AC-8 ; il ne naît que d'une vue désaccordée) → le décompte est relu par
    `onStale` (AC-1 ; dans `VatFilingPanel`, le rappel `onStale()` que 84-3b passe aux panneaux insérés ; dans
    `VatAnnualReconciliation`, la relecture de `…/annual-reconciliation`, 84-5 AC-21) ; `400 VALIDATION_ERROR`,
    `404 VAT_RETURN_NOT_FOUND` (décompte introuvable ou d'une autre société), autre → message tel quel. **Issue inconnue** (`isUnknownOutcome`, `shared/utils/unknown-outcome.ts:29` : délai,
    coupure, 502, 504) : la pièce a peut-être été écrite ; la liste est **relue** et le message
    `vat-returns-documents-unknown-outcome` (« La réponse n'est pas arrivée. Vérifiez la liste : si la pièce n'y
    figure pas, joignez-la de nouveau (un même fichier ne se joint jamais deux fois). ») s'affiche sous le formulaire,
    fichier et genre conservés. Vitest : chaque code, formulaire conservé, `onStale` appelé pour
    `VAT_RETURN_NOT_FILED`, relecture et message sur `TIMEOUT`.

### Transverses

11. **AC-11 — RBAC à l'écran.** Écriture des pièces = `Admin` ou `Comptable`, par `canWriteVatReturns(role)`, que
    84-3b exporte de `vat-returns/vat-returns-access.ts` (surface commune) : réemployée, jamais recréée — aucune copie
    en ligne de plus dans ce panneau (la règle est déjà copiée, `exchange-rates-access.ts:16`, `accounts/freeze.ts:31`…). Rôle lu par
    `authState.currentUser?.role` (`lib/app/stores/auth.svelte.ts:127`). Consultation : liste et téléchargement
    seulement, pas de formulaire d'ajout. Le serveur reste l'autorité (`403` affiché par `errorMessageOf` s'il
    arrive). Vitest : trois rôles. E2E : un utilisateur Consultation ne voit pas le formulaire d'ajout (test 3).
12. **AC-12 — Multi-société.** Aucun identifiant de société dans les appels : la société est celle de la session.
    Après un changement de société, la vue de 84-3b est relue et le panneau avec elle (aucun cache propre). Un `404`
    `VAT_RETURN_NOT_FOUND` (décompte d'une autre société, URL recopiée) → message d'erreur du panneau, sans plantage.
13. **AC-13 — i18n, quatre locales.** Toutes les clés neuves `vat-returns-documents-*` (préfixe du dossier
    `vat-returns/`, règle `frontend/scripts/lint-i18n-ownership.js:157-176`) dans
    `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, bloc `# Story 84-6b` ; les tables exportées
    (`VAT_RETURN_DOCUMENT_KIND_LABELS`, `VAT_DOCUMENT_WARNING_LABELS`) inscrites à `MOTIFS_DYNAMIQUES` de
    `frontend/src/lib/shared/i18n-keys.test.ts` (`:1689`, patron `imported-supplier-invoices/error-label.ts`) ;
    `sitesTotal` (`:1606`) **recompté par la garde** et annoté. Allemand, italien, anglais : traductions réelles, non
    des copies françaises (garde existante). Les clés à variables (`vat-returns-documents-too-large` : `$max` ;
    `vat-returns-documents-already-attached` : `$existing`) portent les mêmes variables dans les quatre locales
    (`lib/shared/i18n-entrees-a-variables.test.ts`), et leur repli Svelte égale la valeur fr-CH
    (`i18n-repli-divergent-actif.test.ts`).
14. **AC-14 — Manuel utilisateur FR (`.tex` seul, aucun PDF).** Dans `docs/manual/fr/chapitres/utilisateur/
    rapports-comptables.tex`, à la suite de la sous-section « Déposer un décompte » de 84-3b (`\label{sec:depot-tva}`,
    sous `sec:decompte-tva`, `:521` à la tête lue ; 84-3b AC-13), la sous-section **« Les pièces du dépôt »**
    (`\label{sec:pieces-depot-tva}`, inchangé ; 84-6a la crée et y écrit les règles de conservation, cette story y
    écrit l'écran) : quoi joindre après le dépôt sur le portail (le XML envoyé, le PDF du
    portail, toute autre pièce), pour une période comme pour la concordance annuelle, comment (genre, fichier,
    Joindre ; taille maximale de 10 Mio, soit environ 10,5 Mo ; type contrôlé par le contenu), le fichier déjà joint
    (jamais en double), l'avertissement d'un XML différent, le téléchargement, le fichier qui n'est plus la pièce
    conservée (restaurer la sauvegarde complète, renvoi au manuel d'administration), l'absence de suppression et son
    motif légal. **Ne parle ni de référence RF ni de montant à confirmer** (C-0-11 : « Comptabiliser et payer »).
    Fusionner avec le texte utilisateur de 84-6a AC-17 (aucun doublon : une seule description, l'écran la complète).
    Renvois de `sec:depot-tva` et de « La concordance annuelle » (`\label{sec:concordance-tva}`, 84-5 AC-27) vers
    `sec:pieces-depot-tva`. Le PDF est
    contrôlé à la release, non ici.
15. **AC-15 — Captures (thème clair), hors dépôt**, sous `kesh-gate-logs/epic-tva/epic-84/e846b/captures/`, sur une
    base de démonstration jetable : (a) brouillon (phrase de l'AC-1) ; (b) déposé sans pièce (liste vide, formulaire
    d'ajout) ; (c) genre choisi, fichier sélectionné ; (d) refus de taille côté écran ; (e) refus de type du serveur
    (avec l'indication) ; (f) liste avec un XML identique, un XML différent (avertissement) et un PDF ; (g) fichier
    déjà joint sous un autre genre (avertissement) ; (h) issue inconnue (message sous le formulaire) ; (i)
    Consultation ; (j) concordance annuelle déposée avec son panneau (si 84-5 est fusionnée au développement ; sinon
    Vitest seul, écrit au Dev Agent Record). Jointes au Dev Agent Record et au prompt de revue.

## Tasks / Subtasks

- [x] **T0 — Étape 0 (recontrôle des Dépendances)**, lignes lues citées au Change Log : forme livrée des réponses
  de 84-6a après C-0-11 (`{ document: VatReturnDocument, duplicate, xmlMatchesSnapshot, warnings }` du `POST`,
  tableau nu du `GET`, `sizeBytes`, `xmlMatchesSnapshot` de `VatReturnDocument`, `details` des avertissements, codes),
  présence de `pub(crate) const VAT_DOCUMENT_MAX_BYTES: usize = 10 * 1024 * 1024;` dans
  `crates/kesh-api/src/routes/vat_return_documents.rs` (vérification, non incertitude), composants de 84-3b
  (`VatFilingPanel.svelte`, son repère `<!-- 84-6b : pièces -->`, les rappels `onUpdated(vatReturn)` et `onStale()`
  qu'il passe aux panneaux insérés, `canWriteVatReturns` exporté de `vat-returns-access.ts`), la section de 84-5
  (`VatAnnualReconciliation.svelte`, repère `<!-- 84-6b : pièces (concordance) -->`, état « concordance déposée »,
  relecture), l'aide E2E `fileVatReturnViaApi(ctx, year, period)` de `helpers/vat-form-fixtures.ts` (84-3b),
  sections du manuel `sec:depot-tva` (84-3b), `sec:pieces-depot-tva` (84-6a) et `sec:concordance-tva` (84-5),
  section `api-external.md` de 84-6a, présence des trois tables de 84-1 dans `TABLES_TO_TRUNCATE`
  (`kesh-db/src/backup.rs`, la remise à zéro de `seedTestState`). Toute divergence : adapter cette fiche au Change
  Log, sans toucher au serveur.
- [x] **T1 — Tests d'abord** (Vitest, rouges sans le code) : `vat-return-documents.test.ts`,
  `VatReturnDocumentsPanel.test.ts` (AC-1 à AC-13).
- [x] **T2 — Types et appels** (`vat-returns/vat-return-documents.types.ts`, `vat-return-documents.api.ts`) :
  `listVatReturnDocuments`, `addVatReturnDocument`, `downloadVatReturnDocument` ; types `VatReturnDocument`,
  `VatReturnDocumentKind`, `VatReturnWarning`. (AC-6, AC-9)
- [x] **T3 — Règles pures** : `vat-return-documents.ts` (constantes `VAT_DOCUMENT_MAX_BYTES` et
  `VAT_DOCUMENT_UPLOAD_TIMEOUT_MS`, `checkDocumentFile`, `defaultKind`, `acceptFor`, tables de libellés) ;
  `canWriteVatReturns` réemployé de `vat-returns-access.ts` et `shortHash` réemployée de `vat-returns-labels.ts` (84-3b, C-6b-5), toutes deux
  non recréées. (AC-3, AC-8, AC-9, AC-11)
- [x] **T4 — Composant** `VatReturnDocumentsPanel.svelte` (props `returnId`, `status`, `onStale`) ; montage dans
  `VatFilingPanel.svelte` (repère `<!-- 84-6b : pièces -->` de la lecture seule, et branche du brouillon ; `onStale`
  = le rappel `onStale()` de l'hôte) et dans `VatAnnualReconciliation.svelte` (repère
  `<!-- 84-6b : pièces (concordance) -->` : concordance déposée, brouillon de concordance) — une ligne chacun. (AC-1 à AC-12)
- [x] **T5 — i18n** quatre locales, `MOTIFS_DYNAMIQUES`, `sitesTotal` recompté (AC-13).
- [x] **T6 — E2E** `frontend/tests/e2e/vat-return-documents.spec.ts` (ci-dessous).
- [x] **T7 — Manuel** (AC-14).
- [x] **T8 — Captures** (AC-15).
- [x] **T9 — Mutations** jouées et consignées (rouge constaté, code rétabli).
- [x] **T10 — Gates** au dernier commit de code : `front.sh 6b final` (check, lint-i18n-ownership, test:unit,
  build) et `place.sh 2 e2e.sh 6b final <port> vat-return-documents.spec.ts` (`<port>` : un port libre, jamais 8888
  ni 8889 — `e2e.sh` refuse un port déjà servi ; + les specs de 84-3b et de 84-5 touchées par le montage, `vat-returns.spec.ts` et `vat-annual-reconciliation.spec.ts`). Aucun fichier Rust :
  la nextest n'est pas exigée par cette story ; la déclarer « non lancée ». Ne déclarer que ce qui a tourné, avec ses
  chiffres.

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**Vitest — règles pures**
- `checkDocumentFile` : 0 octet → `empty` ; `VAT_DOCUMENT_MAX_BYTES` → `ok` ; `+1` → `tooLarge`.
- garde de borne : lit `crates/kesh-api/src/routes/vat_return_documents.rs` (84-6a), évalue le produit d'entiers et compare
  à `VAT_DOCUMENT_MAX_BYTES` ; **échoue** sur fichier absent, déclaration absente ou d'une forme non évaluable
  (test de la garde elle-même sur trois textes synthétiques).
- `shortHash` : pas de test propre ici (testée par 84-3b dans `vat-returns-labels.test.ts`, C-3b-14) ; l'usage est testé au composant (AC-3).
- `defaultKind` : aucune pièce → `null` ; XML présent → `portal_pdf` ; XML et PDF → `other`.

**Vitest — composant** (`@testing-library/svelte`, `fetch` simulé)
- AC-1 quatre statuts ; AC-2 états et réponse périmée ; AC-3 colonnes et échappement ; AC-4 trois valeurs ;
  AC-5 aucune action de suppression ; AC-6 téléchargement (nom, repli, `410 VAT_RETURN_DOCUMENT_GONE`,
  `404 VAT_RETURN_DOCUMENT_NOT_FOUND`) ; AC-7 bouton inactif ; AC-8
  aucun appel au-dessus de la borne ; AC-9 `FormData` exact, options `retry: false` et délai, réponses `201` et
  `200` (genre différent, XML différent, code inconnu) ; AC-10 refus placés, `onStale`, issue inconnue ; AC-11 trois
  rôles ; AC-1 montage dans `VatFilingPanel` et `VatAnnualReconciliation` ; AC-2 `returnId` changé pendant un envoi
  (formulaire remis à zéro, liste du nouveau décompte non relue par l'ancienne réponse).

**E2E Playwright** (`vat-return-documents.spec.ts`, cinq scénarios ; un seul fichier, `workers: 1`, état partagé ; mise en
place **par l'API** comme celle de 84-4b AC-20 — `seedTestState('with-company')`, jeu suisse, inscription, année
précédente par `todayInZurich` réglée `effective`, `quarterly`, `agreed`, une vente codée au T1, `POST
/api/v1/vat-returns`, `POST …/{id}/file` ; la base — jeu suisse, inscription, année, exercice couvrant la date de la
vente, codes retrouvés par genre, chiffre et catégorie — par `helpers/vat-form-fixtures.ts` (83-2b, 84-3b D-6 (e)) ;
le brouillon et le dépôt par l'API par `fileVatReturnViaApi(ctx, year, period)` du même fichier (84-3b, rend l'id ;
seule aide « décompte déposé », aucune `helpers/vat-returns.ts`, aucune copie en ligne) ; puis `/vat?year=…&period=1` pour atteindre le décompte déposé). `seedTestState` remet **toute** la base à zéro (`truncate_all`) :
le dépôt laissé par la spec ne gêne aucune autre ; aucun nettoyage, et aucune année « propre » à chercher.
1. **Ajouter le PDF du portail** : sur le détail du décompte déposé, choisir « PDF du portail », `setInputFiles` d'un
   PDF synthétique produit dans le test (octets `%PDF-1.4…`, aucune pièce réelle), Joindre → la ligne apparaît (genre,
   nom, taille, auteur, empreinte abrégée) ; relu par l'API `GET …/documents` : une pièce, même `sha256` que le
   tampon ; le même fichier rejoint sous « Autre pièce » → avertissement « déjà joint comme PDF du portail », toujours
   une seule ligne.
2. **Télécharger** : `page.waitForEvent('download')` sur le bouton de la pièce ; nom suggéré = nom d'origine ;
   octets = tampon envoyé.
3. **Consultation** (`createUser(page, 'Consultation')`) : la liste et Télécharger visibles, pas de formulaire
   d'ajout.
4. **XML différent** : télécharger par l'API le XML de l'instantané (`GET …/xml`), le joindre en « XML envoyé » →
   mention « identique » ; le même avec un octet changé → avertissement visible sur la ligne.
5. **Refus réels du serveur** : un PNG joint en « PDF du portail » → message du serveur et indication de genre sous
   le formulaire, aucune ligne ajoutée ; un fichier de 10 Mio + 1 → refus de l'écran, aucun appel (écoute des
   requêtes).

## Mutations prescrites (chacune doit faire rougir au moins un test, relevé au Change Log)

1. Contrôle de taille en `>=` au lieu de `>` → Vitest borne exacte.
2. `xmlMatchesSnapshot === false` non signalé → Vitest AC-4 et E2E 4.
3. Le formulaire d'ajout visible pour Consultation → Vitest AC-11 et E2E 3.
4. Un bouton de suppression ajouté → Vitest AC-5.
5. Réponse périmée non ignorée → Vitest AC-2.
6. L'envoi sans `retry: false` ni délai long → Vitest AC-9 (options de l'appel).
7. Issue inconnue sans relecture de la liste → Vitest AC-10.
8. L'avertissement `VAT_DOCUMENT_ALREADY_ATTACHED` ignoré → Vitest AC-9 et E2E 1.
9. La garde de borne qui saute quand la déclaration est absente → test de la garde.
10. Le panneau non monté dans `VatAnnualReconciliation` → Vitest AC-1 (montage dans la vue de la concordance).

## Dev Notes

### État du code lu (worktree, branche `epic/tva-4-depots`, tête `85a89c51c`)

- **Aucun écran de TVA déposée n'existe encore** : `frontend/src/lib/features/` n'a pas de `vat-returns/`,
  `frontend/src/routes/(app)/` n'a pas de `vat/` (83-2b le crée), aucun fichier ne cite `vat-returns`. Cette story
  s'insère dans `VatFilingPanel.svelte` (84-3b) et `VatAnnualReconciliation.svelte` (84-5), décrits par leurs fiches
  (validation P2 de 84-6b : lus dans `84-3b-depot-ecran.md` AC-1, AC-2, AC-8, C-3b-5, D-5 et `84-5-concordance-
  annuelle.md` AC-21).
- **Envoi de fichier** : `shared/utils/api-client.ts:682` `postFormData` (le navigateur pose le `Content-Type`
  multipart ; délai par défaut de 30 s, `CallOptions` `:76-90`, rejeu des seules méthodes idempotentes —
  `retry: false` explicite par prudence) ; `bank-import/bank-import.api.ts:60-79` (construction du `FormData`) ;
  `bank-import/BankImportUpload.svelte:403-437` (zone de dépôt accessible, input caché) ; contrôle de taille côté
  écran : `supplier-invoices/SupplierInvoiceForm.svelte:467` (15 Mo, notification) — ici le refus s'affiche sous le
  formulaire (AC-10), pas en simple notification.
- **Issue inconnue** : `shared/utils/unknown-outcome.ts:29` `isUnknownOutcome` (`TIMEOUT`, `NETWORK_ERROR`, 502, 504).
- **Téléchargement** : `shared/utils/download.ts:26` `parseContentDispositionFilename`, `:65` `triggerDownload` —
  l'en-tête du fichier interdit une huitième copie ; `apiClient.getBlob` `api-client.ts:655` ;
  patron `payment-batches/payment-batches.api.ts:72-76`.
- **Justificatifs d'une écriture (Epic 55)** : `reports/EntryDocuments.svelte` (dialogue, numéro d'ouverture
  `openSeq` `:50-66` contre les réponses périmées, états chargement/erreur/vide) et `EntryDocumentsViewer.svelte`.
  Cette story n'affiche pas d'aperçu intégré (C-6b-4) et ne branche pas les pièces sur les justificatifs d'une
  écriture (C-0-3).
- **Erreurs** : `shared/utils/error-message.ts:59` `errorMessageOf` (message serveur traduit, repli générique) ;
  `shared/utils/notify.ts:33-58` (`notifySuccess`, `notifyInfo`, `notifyWarning`, `notifyError`) ; carte de codes
  exportée et gardée : `imported-supplier-invoices/error-label.ts`.
- **Formats** : `admin-backup/backup-format.ts:13` `formatBackupSize` (unités décimales, `value /= 1000`) ;
  `shared/utils/swiss-date.ts:79` `formatSwissDateTime` (Zurich, celui de 84-3b).
- **Rôles** : `authState.currentUser?.role` (`lib/app/stores/auth.svelte.ts:127`), type `Role` = `'Admin' |
  'Comptable' | 'Consultation'` (`lib/shared/types/user.ts:3`) ; la règle « Admin ou Comptable » est déjà copiée
  plusieurs fois (`line-attributes-offer.ts:73`, `exchange-rates-access.ts:16`, `accounts/freeze.ts:31`,
  `OpenItemsScreen.svelte:107-109`…) : ne pas en ajouter une de plus en ligne (AC-11).
- **i18n** : catalogues partagés front et serveur `crates/kesh-i18n/locales/*/messages.ftl` ; propriété des clés
  par préfixe de dossier (`lint-i18n-ownership.js:157`, `:176`) ; `i18n-keys.test.ts:1606` `sitesTotal` = 4798 à la
  tête lue, `:1689` `MOTIFS_DYNAMIQUES`.
- **E2E** : `helpers/test-state.ts:79` `seedTestState` (remise à zéro complète) et `:174` `authedApiContext`,
  `helpers/api-fixtures.ts:37` `createUser` ; `setInputFiles` avec tampon `backup-restore-new-install.spec.ts:329-333`.
  Le harnais (`e2e.sh`) pose `KESH_DOCUMENTS_DIR` et `KESH_TEST_MODE` ; l'hôte n'a pas besoin de pdfium (aucune
  lecture du PDF dans cette story).
- **Manuel** : `rapports-comptables.tex:521` `sec:decompte-tva` (texte d'avant l'Epic 83, récrit par 83-6 ;
  84-3b y pose `sec:depot-tva`, 84-6a « Les pièces du dépôt » `sec:pieces-depot-tva`, 84-5 « La concordance
  annuelle » `sec:concordance-tva`).

### Ce qui doit être préservé

- `VatFilingPanel.svelte` (84-3b), `VatAnnualReconciliation.svelte` (84-5) et leurs tests : le montage ne change ni
  leurs données ni leurs rappels.
- `download.ts`, `api-client.ts` inchangés (consommés, non modifiés).
- Les gardes i18n (`lint-i18n-ownership`, `i18n-keys.test.ts`) vertes après recompte.

### Inventaire des sites qui écrivent (classe : « l'écran n'écrit que par ses boutons »)

Ensemble clos des appels mutants de `frontend/src/lib/features/vat-returns/` posés par cette story :
`addVatReturnDocument` (bouton Joindre). Aucun autre `post`, `put`, `patch`, `delete` vers `…/documents`, et aucun
appel à `…/payment` (C-0-11). Garde Vitest : lit les sources du dossier, compte les appels à `addVatReturnDocument`
(un seul site d'appel, dans le gestionnaire du bouton), l'absence de toute occurrence de `/payment` dans les fichiers
de cette story, et l'absence de tout `apiClient.delete` vers `/documents`. Angle mort assumé : un appel construit
dynamiquement (chaîne calculée) ; contrôlé en revue.

### Sécurité

- Noms de fichiers rendus en texte (aucun `@html` : `grep -rn '@html' frontend/src/lib/features/vat-returns` vide au
  Dev Agent Record).
- Téléchargement en fichier (jamais ouvert dans l'origine de Kesh) ; aucune URL objet conservée.
- L'écran ne juge pas le type du fichier (le serveur le juge au contenu) : un nom de fichier ou un `accept` ne sont
  jamais une preuve.

### Pas de dérogation à la règle de splitting

Modules touchés (décompte des reprises croisées : `frontend` est un paquet npm, `kesh-i18n` une crate, `docs/`
n'est pas un module) : `frontend` (dossier `vat-returns/` de 84-3b, une ligne dans `VatFilingPanel` et une dans
`VatAnnualReconciliation`, `i18n-keys.test.ts`, une spec E2E) et `kesh-i18n` (quatre catalogues) — deux
modules, plus un chapitre du manuel ; aucun crate Rust. Pas de découpage ; la story est plus petite depuis C-0-11.

### Dépendances (à recontrôler à la validation et à l'étape 0)

- **84-6a** (serveur, après C-0-11) — attendu exactement :
  - `POST /api/v1/vat-returns/{id}/documents` multipart `kind` (`xml_sent|portal_pdf|other`) + `file` ; réponse
    `201` ou `200` (doublon) : `{ document: VatReturnDocument, duplicate: boolean, xmlMatchesSnapshot: boolean | null,
    warnings: [{ code, message, details? }] }` (arbitrage A6 : la pièce sous `document`) ; avertissements
    `VAT_XML_SENT_DIFFERS` et `VAT_DOCUMENT_ALREADY_ATTACHED` (`details: { existingKind, requestedKind }`) ;
    **aucun `paymentProposal`** ;
  - `GET …/documents` : **tableau nu** (arbitrage A6, pas de `{ items }`) de `VatReturnDocument` = `{ id, kind,
    originalFilename, mimeType, sizeBytes, sha256, uploadedAt, uploadedBy: { id, username }, xmlMatchesSnapshot }`
    (`xmlMatchesSnapshot` `null` hors `xml_sent`) trié par le serveur ;
  - `GET …/documents/{docId}` : octets, `Content-Disposition` avec `filename*`, `410 VAT_RETURN_DOCUMENT_GONE`,
    `404 VAT_RETURN_DOCUMENT_NOT_FOUND` ;
  - codes `VAT_DOCUMENT_TOO_LARGE` (`413`), `VAT_DOCUMENT_INVALID_TYPE` (`400`, `details.detected`),
    `VAT_RETURN_NOT_FILED` (`409`), `VAT_RETURN_NOT_FOUND` (`404`) ;
  - constante `pub(crate) const VAT_DOCUMENT_MAX_BYTES: usize = 10 * 1024 * 1024;` (10 Mio), déclarée une seule
    fois dans `crates/kesh-api/src/routes/vat_return_documents.rs` (fixé par 84-6a), lue par la garde (AC-8) ;
  - messages d'erreur serveur dans les quatre locales (l'écran les affiche tels quels).
- **84-3a / 84-1** — le détail `GET /api/v1/vat-returns/{id}` porte `status` et `version` ; les trois tables de 84-1
  sont dans `TABLES_TO_TRUNCATE`. **Aucun montant attendu ni champ de paiement n'est attendu** (C-0-11).
- **84-3b** (écran du dépôt, fiche lue à la validation P2) — dossier `frontend/src/lib/features/vat-returns/`, clés
  `vat-returns-*` (C-3b-1) ; `VatFilingPanel.svelte` et son repère `<!-- 84-6b : pièces -->` dans la lecture seule
  (AC-8, C-3b-5, D-5) ; les rappels `onUpdated(vatReturn)` et `onStale()` qu'il passe aux panneaux insérés (le
  panneau des pièces prend `onStale` seul) ; `canWriteVatReturns(role)` exporté de `vat-returns-access.ts`
  (réemployé, AC-11) ; la fonction `shortHash` (abréviation de l'empreinte de son AC-8, exportée de `vat-returns-labels.ts` par 84-3b, C-3b-14 et C-6b-5) ; l'aide E2E `fileVatReturnViaApi(ctx, year, period)` de `helpers/vat-form-fixtures.ts` (rend l'id) ; la
  sous-section `sec:depot-tva` du manuel.
- **84-5** (concordance annuelle) — `VatAnnualReconciliation.svelte` (AC-21) : repère
  `<!-- 84-6b : pièces (concordance) -->`, état « concordance déposée » (`annual.filedId`, toujours `filed` :
  C-0-12), brouillon de concordance, relecture de `…/annual-reconciliation` (rappel `onStale`) ; section du manuel
  « La concordance annuelle », `\label{sec:concordance-tva}` (AC-27), qui renvoie à `sec:pieces-depot-tva`. Si 84-5 n'est pas fusionnée au développement : le montage (b) de l'AC-1 et la
  capture (j) attendent (arrêt partiel signalé au Dev Agent Record).
- **84-4a / 84-4b** — statuts `reopened` et `superseded` ; 84-4b (D-3, D-7) montre le panneau à la lecture d'une
  version passée par la même vue, sans le modifier.
- **Epic 83** — 83-2b (page `/vat`) ; 83-5b (le XML de l'instantané servi, pour l'E2E 4 via `GET …/xml` de 84-3a).
  Aucune autre attente.

### Project Structure Notes

- Neufs : `frontend/src/lib/features/vat-returns/{VatReturnDocumentsPanel.svelte, vat-return-documents.ts,
  vat-return-documents.types.ts, vat-return-documents.api.ts}` et leurs `.test.ts` ;
  `frontend/tests/e2e/vat-return-documents.spec.ts` (aucune aide E2E neuve).
- Modifiés : `VatFilingPanel.svelte` (84-3b) et `VatAnnualReconciliation.svelte` (84-5), une ligne chacun ;
  `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`,
  `frontend/src/lib/shared/i18n-keys.test.ts`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`
  (sous-section `sec:pieces-depot-tva`).
- Aucun fichier Rust, aucune migration, aucun `CHANGELOG.md`, aucun PDF, `docs/api-external.md` inchangé.

### References

- Conception finale § 0 (principes), § 6.2, § 12 TVA-4.2 ; `droit-tva.md` § 6 et § 8.
- Fichier d'epic (noms partagés, ligne 84-6b) ; registre (C-0-3, C-0-5, C-0-10, C-0-11, C-0-12) ; table des
  interfaces de l'harmonisation de l'epic (arbitrage A6).
- Fiche `84-6a-pieces-serveur.md`, fiche `84-3b-depot-ecran.md` (AC-2, AC-8, AC-13, C-3b-5, D-5), fiche
  `84-4b-rectificatif-ecran.md` (D-3, D-7), fiche `84-5-concordance-annuelle.md` (AC-21,
  AC-27).
- `CLAUDE.md` § « Un appariement automatique propose, il ne crée jamais » (sans objet depuis C-0-11 : plus de
  lecture du PDF), § Recette visuelle, § E2E.

## Notes de version

- **Ajouté** — Sur un décompte TVA déposé, la liste de ses pièces (genre, nom, taille, date, auteur, empreinte) :
  joindre le XML envoyé, le PDF rendu par le portail de l'AFC ou une autre pièce, et les télécharger ; de même
  pour une concordance annuelle déposée. Un XML envoyé
  qui n'est pas celui que Kesh a figé au dépôt est signalé ; un fichier déjà joint ne se joint pas deux fois. Les
  pièces ne se suppriment pas (conservation légale).

## Choix autonomes et questions produit

### Choix

- **C-6b-1** — Un **panneau** inséré dans les vues qui montrent un décompte (`VatFilingPanel` de 84-3b,
  `VatAnnualReconciliation` de 84-5 ; C-6b-13), plutôt qu'une page ou un onglet propres : les pièces se lisent avec
  le décompte qu'elles concernent. Réversible.
- **C-6b-2** — Les **refus du serveur** s'affichent par le message déjà traduit du serveur (`errorMessageOf`), sous
  le formulaire ; seuls les avertissements et les états propres à l'écran ont des textes d'écran (tables exportées,
  gardées). Motif : une seule traduction par refus. Réversible.
- **C-6b-3** — L'écran **ne contrôle pas le type** (le serveur le juge au contenu, 84-6a AC-3) : il ne contrôle que
  le vide et la taille ; `accept` n'est qu'une aide. Motif : une règle de type en double divergerait.
- **C-6b-4** — **Pas d'aperçu intégré** du PDF (téléchargement seul) : le besoin est la conservation ; l'aperçu de
  `EntryDocumentsViewer` viendra quand les pièces seront les justificatifs de l'écriture de décompte (C-0-3).
  Réversible.
- **C-6b-5** — Empreinte abrégée à **12 caractères**, entière en infobulle et en libellé accessible — la forme de
  l'empreinte du XML de 84-3b AC-8 ; une seule fonction d'abréviation pour le dossier, `shortHash`, **exportée de `vat-returns-labels.ts` par
  84-3b** (C-3b-14, développée avant cette story, ordre de l'epic) et réemployée ici, non recréée. *(Décision de l'orchestrateur,
  validation P4 : renverse la remédiation de la validation P3, qui l'avait exportée de `vat-return-documents.ts` ;
  reprise à 84-3b, à reporter au registre.)*
- **C-6b-6** — Genre présélectionné : le premier que le décompte n'a pas encore (XML, puis PDF, puis autre).
- **C-6b-7** *(validation P1)* — **Périmètre réduit par C-0-11** : plus de panneau de paiement, de référence RF, de
  montant confirmé ni de proposition par le PDF ; elles reviennent avec « Comptabiliser et payer ». Motif : décision
  de l'orchestrateur au registre. Remplace les anciens C-6b-5 à C-6b-9 et Q-6b-1.
- **C-6b-8** *(validation P1)* — Un fichier déjà joint sous **un autre genre** est signalé par un avertissement
  d'écran (`VAT_DOCUMENT_ALREADY_ATTACHED`), non par une erreur : la pièce existante garde son genre (84-6a AC-6).
  Motif : « signaler, jamais bloquer » ; sans lui, l'utilisateur verrait une ligne d'un autre genre que celui choisi,
  sans explication.
- **C-6b-9** *(validation P1)* — L'envoi porte **`retry: false` et un délai de 5 minutes**, et une **issue inconnue**
  relit la liste (`isUnknownOutcome`). Motif : le délai par défaut (30 s) coupe un envoi de 10 Mio sur une ligne
  lente alors que le serveur peut l'écrire ; la déduplication par empreinte rend le renvoi sans danger, mais
  l'utilisateur doit savoir qu'il faut regarder la liste d'abord. Alternative : délai de 60 minutes
  (`LONG_OPERATION_TIMEOUT_MS`), trop long pour un envoi de 10 Mio. Réversible.
- **C-6b-10** *(validation P1)* — L'E2E repart de `seedTestState` (remise à zéro complète) : aucune année « propre »
  ni nettoyage du dépôt (la rédaction d'origine s'inquiétait de `retirerInscriptions`, que `truncate_all` rend sans
  objet).
- **C-6b-11** *(validation P1)* — La garde de la borne de taille **échoue** quand elle ne trouve pas ou ne sait pas
  évaluer la déclaration serveur : une garde qui saute est muette. La forme attendue est écrite aux Dépendances de cette fiche (section 84-6a) ; la fiche 84-6a ne la fixe pas encore
  (rapport de la validation P2). *(Remplacé par l'harmonisation de l'epic : 84-6a fixe
  `pub(crate) const VAT_DOCUMENT_MAX_BYTES: usize = 10 * 1024 * 1024;` dans
  `crates/kesh-api/src/routes/vat_return_documents.rs` ; la garde lit ce fichier et échoue toujours plutôt que de
  sauter ; T0 en vérifie la présence.)*
- **C-6b-12** *(validation P1)* — La taille s'affiche par `formatBackupSize` (unités décimales) : la borne de 10 Mio
  se lit « 10,5 Mo » à l'écran et au manuel (« 10 Mio, soit environ 10,5 Mo »). Alternative : un formateur binaire
  neuf, écarté (DRY, aucun besoin).
- **C-6b-13** *(validation P2)* — Le panneau est monté **aussi dans la vue de la concordance annuelle** (84-5,
  `VatAnnualReconciliation.svelte`) : une concordance déposée est un dépôt, avec son XML de type 3 envoyé et le PDF du
  portail, que la loi fait conserver comme les autres (conception § 6.2 « chaque dépôt » ; 84-6a admet tout `kind`).
  Propriétés minimales (`returnId`, `status`, `onStale`) pour que les deux hôtes le montent sans adapter leurs
  données ; `onStale` est la relecture que chaque hôte possède déjà (84-3b n'expose aucun rappel de ce nom).
  Alternative : panneau réservé aux périodes, la concordance sans pièce à l'écran ; écartée (oubli de conservation).
  Réversible. *(Remplacé en partie par l'harmonisation de l'epic : `VatFilingPanel` (84-3b) passe `onUpdated(vatReturn)`
  et `onStale()` aux panneaux insérés ; le panneau des pièces reçoit `onStale` de l'hôte. Dans
  `VatAnnualReconciliation` (repère `<!-- 84-6b : pièces (concordance) -->`), `status` = `filed` est câblé à juste
  titre : une concordance ne se rouvre ni ne se remplace, C-0-12.)*
- **C-6b-14** *(validation P2)* — La date d'une pièce par `formatSwissDateTime`, le formateur de la date du dépôt de
  84-3b dans le même panneau, plutôt que `formatInstant` de la rédaction d'origine : deux formats de date côte à côte
  divergeraient. Réversible.

### Questions produit

- **Q-6b-2** — Faut-il un aperçu du PDF du portail dans Kesh ? Suivi : non pour cet epic (C-6b-4).
- **Q-6b-3** — La référence RF et le montant du paiement (anciens AC-11 à AC-13) : à reprendre à « Comptabiliser et
  payer » (Q-0-3 du registre). Suivi : oui, hors de cette story.

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (modèle A), mode non interactif.

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/epic-84/e846b/` : `vitest-rouge.log` (rouge
constaté, trois fichiers de test sans leurs modules), `vitest-1.log` à `vitest-3.log`,
`vitest-i18n*.log`, `check.log`, `lint.log`, `mut1.log` à `mut10.log`.

### Completion Notes List

- **Gates réellement exécutés** (sans cargo : la cible de l'epic est prise par 84-6a, contrainte de la
  station ; aucune commande cargo, nextest, `front.sh`, `npm run build` ni E2E lancée à ce stade) :
  - Vitest ciblé `src/lib/features/vat-returns`, `src/lib/shared`, `src/lib/features/vat-form`
    (`vitest-3.log`) : **1046 passés, 1 rouge sur 1047**, 80 fichiers — le rouge est la garde de la
    borne de taille (AC-8), qui lit `crates/kesh-api/src/routes/vat_return_documents.rs`, livré par
    84-6a et absent de cette branche tant que 84-6a n'y est pas fusionnée : elle échoue, comme la
    fiche l'exige (« elle ne saute jamais »). Elle a été vérifiée à vide sur la source de 84-6a lue
    par `git show story/84-6a-pieces-serveur:…` (`pub(crate) const VAT_DOCUMENT_MAX_BYTES: usize =
    10 * 1024 * 1024;`, une seule déclaration) et sur ses trois textes synthétiques.
  - `npm run check` : 0 erreur, 31 avertissements, aucun dans `vat-returns/` (`check.log`).
  - `npm run lint-i18n-ownership` : PASS (`lint.log`).
  - **Non lancés à cette date** : nextest, `front.sh 6b final`, E2E, captures — en attente de
    `cible-libre-6b` et de la fusion de 84-6a dans la branche. *(Lancés le 2026-12-10, ci-dessous.)*
- **Gates finals, 2026-12-10, après la fusion de `epic/tva-4-depots` (tête `9026c6ae5`, 84-6a et
  release v0.26.0)**, au dernier commit de code `13815eb1e` :
  - `cargo fmt --all -- --check` : vert ; `cargo clippy --workspace --all-targets -D warnings`
    (`e846b/clippy.log`) : vert, 0 avertissement.
  - nextest complète, profil ci, place 1 (dev2, base remise à zéro par `nextest.sh`), au commit de
    fusion `fd775cc44` (`e846b/final.log`) : **8808 exécutés, 8808 passés**, 28 ignorés. Le commit
    `13815eb1e` ne touche qu'un fichier Svelte (aucun Rust).
  - `front.sh 6b final2` au commit `13815eb1e` : check 0 erreur (31 avertissements, aucun dans
    `vat-returns/`), lint-i18n-ownership PASS, test:unit **8918/8918** (507 fichiers), build vert.
    Le premier passage (`final`, au commit précédent) avait rendu 1 rouge sur 8918 : la garde #1953
    (`montants-sans-intl.test.ts`) refusait l'`Intl.NumberFormat` du correctif L1, remplacé par
    `formatSwissAmount` (le nombre d'octets s'écrit « 10’485’760 »).
  - E2E partiel, place 1, port 3849 (`e846b/e2e-final/`) : `vat-return-documents.spec.ts` (6 tests),
    `vat-returns.spec.ts`, `vat-annual-reconciliation.spec.ts` : **8 passés sur 8**.
  - Captures (thème clair) a à j sous `kesh-gate-logs/epic-tva/epic-84/84-6b/captures/` (hors dépôt),
    produites par l'E2E. Limite vue sur la capture (f) : à la largeur de la capture, le tableau des
    pièces défile horizontalement (`overflow-x-auto`) ; les colonnes *Empreinte* et *Télécharger* sont
    hors du cadre de l'image, non de l'écran.
  - Volets E2E des mutations 2, 3 et 8 : couverts par les tests E2E 4, 3 et 1, verts sur le code
    rétabli (mutations non rejouées en E2E).
- **Mutations** (T9), chacune appliquée à l'outil d'édition, rouge constaté, code rétabli par
  `git checkout --` du fichier : (1) `>=` → « exactement la borne → ok » et « exactement la borne :
  envoyé » rouges ; (2) XML différent non signalé → AC-4 « false » rouge ; (3) formulaire pour
  Consultation → AC-11 rouge ; (4) bouton « Supprimer » → AC-5 rouge ; (5) réponse périmée non
  ignorée → AC-2 rouge ; (6) envoi sans `retry: false` ni délai → AC-9 (client) rouge ; (7) issue
  inconnue sans relecture → AC-10 rouge ; (8) `VAT_DOCUMENT_ALREADY_ATTACHED` ignoré → AC-9 rouge ;
  (9) garde qui rend la borne quand la déclaration manque → « échoue sur une déclaration absente »
  rouge ; (10) panneau retiré de `VatAnnualReconciliation` → AC-1 (concordance) rouge. Les volets
  E2E des mutations 2, 3 et 8 attendent l'E2E.
- `grep -rn '{@html' frontend/src/lib/features/vat-returns` : seules des mentions en commentaire
  (`VatReturnFiledView`, `VatReturnReopenDialog`) ; aucune directive. Gardé par
  `vat-return-documents.test.ts` (commentaires exclus).
- Inventaire des sites qui écrivent : un seul appel à `addVatReturnDocument`, dans le panneau ;
  aucun `/payment` dans les fichiers de la story ; aucun `apiClient.delete|put|patch` vers
  `/documents` (garde Vitest).
- i18n : 29 clés `vat-returns-documents-*` dans les quatre catalogues (bloc `# Story 84-6b`),
  traductions réelles ; `MOTIFS_DYNAMIQUES` 27 → 29 préfixes, `sitesGabarit` 28 → 30,
  `sitesTotal` 5173 → **5201** relevé par la garde (« expected 5201 to be 5173 ») ;
  `i18n-libelle-en-dur.test.ts` : candidates 238 → **241**, `conforme` 211 → 214, relevés par la
  garde.

### File List

Neufs :
- `frontend/src/lib/features/vat-returns/VatReturnDocumentsPanel.svelte`
- `frontend/src/lib/features/vat-returns/VatReturnDocumentsPanel.test.ts`
- `frontend/src/lib/features/vat-returns/vat-return-documents.ts`
- `frontend/src/lib/features/vat-returns/vat-return-documents.test.ts`
- `frontend/src/lib/features/vat-returns/vat-return-documents.api.ts`
- `frontend/src/lib/features/vat-returns/vat-return-documents.api.test.ts`
- `frontend/src/lib/features/vat-returns/vat-return-documents.types.ts`
- `frontend/tests/e2e/vat-return-documents.spec.ts`

Modifiés :
- `frontend/src/lib/features/vat-returns/VatFilingPanel.svelte` (deux montages : lecture seule, brouillon)
- `frontend/src/lib/features/vat-returns/VatAnnualReconciliation.svelte` (deux montages : déposée, brouillon)
- `frontend/src/lib/features/vat-returns/VatFilingSection.svelte` (vue d'une version passée, D-6b-1)
- `frontend/src/lib/features/vat-returns/{VatFilingPanel,VatFilingPanel.correction,VatFilingSection,VatFilingSection.correction,VatAnnualReconciliation}.test.ts` (simulation du client des pièces ; tests de montage)
- `frontend/src/lib/shared/i18n-keys.test.ts`, `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`
- `frontend/tests/e2e/vat-annual-reconciliation.spec.ts` (commentaire d'en-tête seulement)
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`

## Change Log

- 2026-12-07 — Fiche créée (mode non interactif), statut `drafted`.
- 2026-12-07 — **Validation P1** (passe complète, modèle B) : 0 CRITICAL, 1 HIGH, 4 MEDIUM, 5 LOW avant remédiation.
  Remédié : **HIGH** — alignement sur C-0-11 (panneau de paiement, `PUT …/payment`, référence RF, montant,
  proposition par le PDF, verrou `settlementEntryId`, tables et mutations s'y rapportant, E2E 2, captures et manuel
  correspondants retirés ; AC renumérotés de 1 à 15) ; **MEDIUM** — issue inconnue et délai de l'envoi (AC-9, AC-10,
  C-6b-9), avertissement `VAT_DOCUMENT_ALREADY_ATTACHED` et table des avertissements (AC-9, C-6b-8), prémisses de
  l'E2E (remise à zéro par `seedTestState`, accès au détail, port ; C-6b-10), forme de la garde de la borne (AC-8,
  C-6b-11) ; **LOW** — chemin du store d'authentification, unités de `formatBackupSize` (C-6b-12), portée du test de
  l'AC-5, `404` du téléchargement, citation de spec E2E devenue sans objet. Aucun MEDIUM+ ne vient d'une remédiation
  antérieure (première passe). Statut laissé `drafted`. Rapport : `84-6b-validate-p1.md`.

- 2026-12-07 — **Validation P2** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 9 LOW avant remédiation.
  Les deux MEDIUM viennent de la fiche d'origine (aucun recyclage d'une remédiation de la P1). Remédié : **(M1)** la
  concordance annuelle déposée n'avait pas de panneau de pièces (la fiche ne montait le panneau que dans la vue des
  périodes, alors que 84-5 AC-21 montre la concordance dans `VatAnnualReconciliation.svelte` et que la conception
  § 6.2 vise « chaque dépôt ») : AC-1 étendu (deux montages, propriétés `returnId`, `status`, `onStale`), C-6b-13,
  T4, tests, mutation 10, capture (j), manuel, Dépendances 84-5 ; **(M2)** branchement écrit contre une 84-3b qui
  n'existait pas : la fiche 84-3b, lue, n'expose ni « vue du détail », ni rappel `onStale`, ni fonction d'accès
  exportée, ni aide E2E « décompte déposé » ; hôte nommé (`VatFilingPanel.svelte`, repère `<!-- 84-6b : pièces -->`,
  branche du brouillon), `onStale` = sa relecture existante (84-3b AC-2), `canWriteVatReturns` dans
  `vat-returns-access.ts` (AC-11), aide E2E bâtie sur `vat-form-fixtures.ts` et extraite de
  `vat-return-correction.spec.ts` plutôt qu'une seconde copie (T6), T0, Dépendances 84-3b et 84-4b réécrites.
  **LOW** remédiés : renvoi au manuel serveur `84-6a AC-22` devenu AC-17 depuis la renumérotation de 84-6a, et
  sous-section placée après `sec:depot-tva` (AC-14) ; `410` affiché par le message du serveur et non par un texte
  d'écran, conformément à C-6b-2 (clé `vat-returns-documents-gone` retirée) ; date par `formatSwissDateTime` comme
  84-3b (C-6b-14) ; une seule abréviation d'empreinte avec 84-3b AC-8 (C-6b-5) ; garde de la borne (visibilité,
  exactement une déclaration) ; variables `$max`/`$existing` et repli sous les gardes i18n (AC-13) ; envoi en vol
  quand le décompte affiché change (AC-2) ; citation de l'art. 70 al. 2-3 LTVA ; `409 VAT_RETURN_NOT_FILED` dit
  défensif (AC-10) ; décompte des modules de splitting aligné sur les reprises croisées. Grep des valeurs après
  patch (`formatInstant`, `vue du détail`, `vat-returns-documents-gone`, `AC-22`, `canWriteVatReturnDocuments`,
  `art. 70 LTVA`) : aucun résidu hors C-6b-14 qui nomme l'ancien formateur. À reprendre ailleurs (rapport) : 84-6a
  (forme et fichier de `VAT_DOCUMENT_MAX_BYTES`, enveloppe de la réponse du `POST`), 84-3b (fonction d'accès et
  abréviation exportées, relecture nommée), 84-5 (repère de montage, renvoi du manuel). Statut laissé `drafted`.
  Rapport : `84-6b-validate-p2.md`.
- **2026-12-07 — Harmonisation de l'epic (orchestrateur)** — Alignement sur la table des interfaces de
  l'harmonisation : (1) `VAT_DOCUMENT_MAX_BYTES` lue par la garde Vitest dans
  `crates/kesh-api/src/routes/vat_return_documents.rs` (`pub(crate) const … : usize = 10 * 1024 * 1024;`, fixé par
  84-6a) ; le chemin n'est plus une incertitude, T0 le vérifie seulement (AC-8, T0, tests, Dépendances, C-6b-11
  annoté) ; (2) arbitrage A6 : `POST` → `{ document: VatReturnDocument, duplicate, xmlMatchesSnapshot, warnings }`,
  `GET …/documents` → tableau nu, `VatReturnDocument.xmlMatchesSnapshot` (`null` hors `xml_sent`), taille `sizeBytes`
  partout ; les « T0 adapte » retirés (Contexte, AC-3, T0, Dépendances) ; (3) codes complets :
  `410 VAT_RETURN_DOCUMENT_GONE`, `404 VAT_RETURN_NOT_FOUND` (C-0-10) et `404 VAT_RETURN_DOCUMENT_NOT_FOUND`
  (Contexte, AC-6, AC-10, AC-12, tests) ; (4) surfaces communes de 84-3b : `canWriteVatReturns(role)` exporté de
  `vat-returns-access.ts` réemployé, plus de création conditionnelle (AC-11, T3, Project Structure Notes) ;
  `VatFilingPanel` passe `onUpdated(vatReturn)` et `onStale()` aux panneaux insérés, le panneau reçoit `onStale` de
  l'hôte (AC-1, AC-10, T4, Dépendances, C-6b-13 annoté) ; `shortHash` décidé dans `vat-return-documents.ts` (T3,
  C-6b-5 annoté) ; (5) E2E par `fileVatReturnViaApi(ctx, year, period)` de `helpers/vat-form-fixtures.ts` (84-3b),
  aucune `helpers/vat-returns.ts` ni extraction depuis la spec de 84-4b (E2E, splitting, Dépendances 84-4b, Project
  Structure Notes, References) ; (6) manuel : sous-section « Les pièces du dépôt », `\label{sec:pieces-depot-tva}`
  inchangé, 84-6a y écrit les règles et cette story l'écran, renvoi depuis « La concordance annuelle »
  (`sec:concordance-tva`, 84-5) (AC-14, Dev Notes, Dépendances 84-5) ; (7) concordance : repère
  `<!-- 84-6b : pièces (concordance) -->` et `status` = `filed` câblé, justifié par C-0-12 (une concordance ne se
  rouvre ni ne se remplace) (AC-1, T4, Dépendances 84-5). Aucune décision de produit changée ; statut laissé
  `drafted`.
- 2026-12-07 — **Validation P3** (passe ciblée sur l'harmonisation, modèle C) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW
  avant remédiation. Les remédiations de l'harmonisation sont justes au code et aux fiches sœurs : `VAT_DOCUMENT_MAX_BYTES`
  (84-6a, lignes 54 et 454), enveloppe du `POST` et tableau nu du `GET` (84-6a AC-6, AC-7, AC-9), codes `410`/`404`
  (84-6a, C-0-10), `canWriteVatReturns`, `onUpdated`/`onStale` et `fileVatReturnViaApi` (84-3b, surfaces laissées aux
  sœurs), repère de la concordance (84-5), citations de `formatBackupSize`, `formatSwissDateTime`, `getBlob`,
  `postFormData`, `CallOptions`, `isUnknownOutcome`, `triggerDownload`, `errorMessageOf`, `notifyWarning` et
  `currentUser` : vérifiées au worktree. **MEDIUM** — `shortHash` (AC-3, T3, Dépendances 84-3b, C-6b-5) : la fiche
  promettait « une seule fonction d'abréviation » et laissait 84-3b en rédiger une seconde, dans le même dossier
  (contre la règle DRY de `CLAUDE.md`) ; `shortHash` est exportée et 84-3b la réemploie (reprise à 84-3b).
  **LOW** — le décompte des scénarios E2E disait « neuf » pour cinq scénarios numérotés (« cinq », corrigé). Grep de
  la valeur après patch (`shortHash`, `abréviation`, `neuf`) : aucun résidu dans cette fiche. À reprendre ailleurs
  (rapport) : 84-3b (AC-8 réemploie `shortHash`) ; `reprises-croisees.md` (ligne « 84-6b attend `expectedAmount` »,
  périmée depuis C-0-11) ; epic-84 (ligne 91 : dépendances de 84-6b sans 84-5). Statut laissé `drafted`.
- 2026-12-07 — **Validation P4** (« Validation P4 (ciblée sur la P3) », passe ciblée, modèle C) : 0 CRITICAL, 0 HIGH, 1 MEDIUM,
  0 LOW au-dessus de la remédiation. Décision de l'orchestrateur appliquée : `shortHash` appartient à 84-3b (développée
  avant 84-6b, ordre de l'epic) ; 84-6b la réemploie au lieu de l'exporter de `vat-return-documents.ts` — renversement de
  la remédiation MEDIUM de la P3 (AC-3, T3, Dépendances 84-3b, C-6b-5 ; test unitaire de `shortHash` retiré d'ici, l'usage
  reste testé au composant). Les autres remédiations de la P3 sont justes au code (citations vérifiées au worktree,
  `formatBackupSize` `backup-format.ts:13`, `formatSwissDateTime` `swiss-date.ts:79`, `isUnknownOutcome` `unknown-outcome.ts:29`,
  `triggerDownload` `download.ts:65`, `errorMessageOf` `error-message.ts:59`, `currentUser` `auth.svelte.ts:127`,
  `VAT_DOCUMENT_MAX_BYTES` 84-6a AC-2, ligne 54 — la ligne 454 citée en P3 est une ligne de Change Log de 84-6a, citation
  corrigée ici) ; le décompte des scénarios E2E (cinq, numérotés 1 à 5) est juste.
  **MEDIUM** (ouvert, hors fiche) — la fiche 84-3b ne nomme pas `shortHash` : son AC-8 dit « raccourcie aux douze premiers
  caractères » sans fonction exportée, alors que 84-6b dépend désormais de son export. Reprise à 84-3b (AC-8 : nommer et
  exporter `shortHash` depuis son dossier `vat-returns/`, tests de la forme 64 → 12 + « … » ; 84-6b ne la teste plus).
  Grep de la valeur après patch (`shortHash`, `abréviation`, `neuf`) : aucun résidu dans cette fiche (le « neuf » restant,
  ligne du Change Log de la 84-6b, désigne un choix écarté). **À reprendre ailleurs** (rapport) : 84-3b (AC-8, ci-dessus) ;
  `epic-84-choix-autonomes.md` C-6b-5 (« `shortHash` vit dans `vat-return-documents.ts` ») et `reprises-croisees.md` ligne
  « Abréviation d'empreinte » (déjà à jour) : registre à corriger par l'orchestrateur. Statut laissé `drafted` : un
  MEDIUM ouvert, dans 84-3b.
- 2026-12-07 — **Validation P5** (« Validation P5 (ciblée sur la P4) », passe ciblée, modèle C) : contexte frais, une lentille, braquée sur la remédiation de la P4 (commit `cd79f17ee`). **Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW, corrigé.** Le MEDIUM de la P4 (84-3b n'exporte pas `shortHash`) est levé : 84-3b le livre en C-3b-14 (validation P6 de 84-3b, `7325c37a6`), en AC-8, en T3 et par un test Vitest dans `vat-returns-labels.test.ts` ; la décision de l'orchestrateur (84-6b réemploie, ne recrée pas) concorde avec cette fiche. LOW, corrigé : la fiche ne nommait pas le fichier de l'export (AC-3 l. 91-92, T3 l. 242, test l. 266, Dépendances 84-3b l. 412, C-6b-5 l. 471), et la phrase « qui ne la nomme pas encore » était devenue fausse ; remplacée par le renvoi à `vat-returns-labels.ts` et à C-3b-14. Grep de la valeur après patch (`shortHash`, `abréviation`, `vat-returns-labels`, « ne la nomme pas ») : aucun résidu dans cette fiche. Vérifié aux fiches sœurs sans écart : `canWriteVatReturns` (84-3b l. 203) et `fileVatReturnViaApi` (84-3b l. 212) nommés et exportés là-bas ; `VAT_DOCUMENT_MAX_BYTES` (84-6a AC-2, l. 54) inchangé. Axes non exercés : pas de compilation, pas de test, pas de lecture du code de 84-3b ni de 84-6a (fiches non développées). **À reprendre ailleurs** (hors fiche, rapport) : `epic-84-choix-autonomes.md`, C-6b-5, à vérifier au registre contre C-3b-14. Statut : `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-09 — **Développement (étape 0, tests d'abord, code, i18n, manuel, E2E écrite, mutations)**, statut
  `in-progress`. **T0, lignes lues** (worktree à `a4ae2d9c5`, branche de 84-6a lue par `git show
  story/84-6a-pieces-serveur:…`, en lecture seule) :
  - `crates/kesh-api/src/routes/vat_return_documents.rs` (84-6a) : « `pub(crate) const VAT_DOCUMENT_MAX_BYTES:
    usize = 10 * 1024 * 1024;` », une seule déclaration ; `PieceAjoutee { document, duplicate,
    xml_matches_snapshot, warnings }` (`rename_all = "camelCase"`) ; avertissements
    `VAT_DOCUMENT_ALREADY_ATTACHED` (`details: { existingKind, requestedKind }`, seulement quand le genre
    diffère) et `VAT_XML_SENT_DIFFERS` ; `201` / `200` doublon ; `exiger_un_depot` (brouillon →
    `409 VAT_RETURN_NOT_FILED`) ; `list_documents` → `Json<Vec<PieceDuDepot>>` (tableau nu) ; `get_document` →
    `410 VAT_RETURN_DOCUMENT_GONE` (fichier absent ou empreinte différente), `Content-Disposition`
    par `document_storage::content_disposition`. **Conforme** à la fiche.
  - `services/depots_tva.rs` (84-6a) : `PieceDuDepot { id, kind, original_filename, mime_type, size_bytes,
    sha256, uploaded_at: NaiveDateTime, uploaded_by: AuteurDePiece, xml_matches_snapshot: Option<bool> }`,
    `AuteurDePiece { id, username: Option<String> }`. **Écart mineur** : `username` peut être `null` (non dit
    par la fiche) → l'écran affiche « — » (testé). `uploadedAt` sans décalage, lu comme UTC par
    `formatSwissDateTime` (`swiss-date.ts:79`, inchangé).
  - `errors.rs` (84-6a) l. 1176-1200 : `413 VAT_DOCUMENT_TOO_LARGE`, `400 VAT_DOCUMENT_INVALID_TYPE { kind,
    detected }`, `404 VAT_RETURN_DOCUMENT_NOT_FOUND`, `410 VAT_RETURN_DOCUMENT_GONE`. Conformes.
  - `docs/api-external.md` (84-6a) l. 247 et § « Les pièces du dépôt » l. 2975-3030 : routes, rôles,
    exemple de réponse (`sizeBytes`, `xmlMatchesSnapshot`), `VAT_DOCUMENT_ALREADY_ATTACHED` décrits.
    Inchangé ici, comme la fiche le dit.
  - `VatFilingPanel.svelte` (84-3b) l. 12-14 (rappels `onUpdated`/`onStale` passés aux panneaux insérés),
    l. 527 « `<!-- 84-6b : pièces (brouillon) -->` », l. 646 « `<!-- 84-6b : pièces -->` » ;
    `vat-returns-access.ts:10` `canWriteVatReturns` ; `vat-returns-labels.ts:236` `shortHash` (« Réemployée
    par 84-6b ») ; `VatAnnualReconciliation.svelte` l. 593-610 (deux repères `<!-- 84-6b : pièces
    (concordance) -->`, `filedId`, `draftId`, `relire()`) ; `helpers/vat-form-fixtures.ts:66`
    `fileVatReturnViaApi` ; `backup.rs` l. 67-69 (trois tables à `TABLES_TO_TRUNCATE`). Conformes.
  - **Écart D-6b-1** : la fiche dit que la lecture d'une version remplacée (84-4b) rend le panneau « sans
    autre code » par `VatFilingPanel`. Au code, une version passée s'affiche dans `VatFilingSection.svelte`
    (l. 309, `<VatReturnFiledView vatReturn={version} …>`), hors de `VatFilingPanel`. Le panneau y est
    donc monté par une ligne de plus (`status={version.status}`, `onStale` = `reload()` de la section) :
    sans elle, une pièce ne se joindrait jamais à une version remplacée depuis l'écran (conception § 6.2,
    84-6a admet `superseded`).
  - Manuel : `rapports-comptables.tex` `sec:depot-tva` l. 597, `sec:concordance-tva` l. 679 ; 84-6a crée
    `sec:pieces-depot-tva` **après** `sec:concordance-tva` (diff de sa branche). **Écart D-6b-2** : la
    sous-section est placée là où 84-6a la met (non juste après `sec:depot-tva`, AC-14), pour ne faire
    qu'une description ; son texte de règles est repris mot pour mot, une phrase d'introduction près
    (« Elles se joignent depuis l'écran … ou par l'API »), et l'écran le complète. ⚠️ La fusion de 84-6a
    dans cette branche donnera un conflit sur ce paragraphe : le résoudre en gardant la version de
    84-6b, qui contient celle de 84-6a.
  - `reprises-croisees.md` l. 14-15, 27, 29, 39-40, 49, 58, 69 et `interfaces-partagees.md` § 6 (l. 84-94)
    et l. 100-104 : lus ; la l. 69 (le manuel de 84-5 promet de joindre les pièces d'une concordance) est
    rendue vraie par le montage dans `VatAnnualReconciliation` et le renvoi de `sec:concordance-tva`.
  - **Autres écarts** : (D-6b-3) les tests des hôtes (`VatFilingPanel*.test.ts`, `VatFilingSection*.test.ts`,
    `VatAnnualReconciliation.test.ts`) simulent désormais le client des pièces, leurs assertions
    inchangées, et portent les tests de montage de l'AC-1 ; (D-6b-4) clés d'écran que la fiche ne
    nommait pas : titre, colonnes, légende du genre, zone de dépôt, nom accessible de l'empreinte et
    du bouton, `vat-returns-documents-empty-file` (« Ce fichier est vide : choisissez la pièce
    elle-même. ») ; (D-6b-5) tests du client dans un fichier propre, `vat-return-documents.api.test.ts`
    (forme du `FormData`, options, nom du téléchargement), le composant simulant le client.
  - **Choix** (à reporter au registre) : **C-6b-15** — la présélection du genre se refait à chaque lecture
    de la liste tant que l'utilisateur n'a pas choisi lui-même (remise à zéro après un envoi réussi) ;
    réversible. **C-6b-16** — le contrôle du vide et de la taille se fait dès le choix du fichier
    (message sous le formulaire, *Joindre* inactif), puis de nouveau au clic ; alternative : au clic
    seul, écartée (l'utilisateur apprendrait le refus plus tard) ; réversible. **C-6b-17** — deux tables
    de libellés à clé composée (`vat-returns-documents-kind-<genre>`, `vat-returns-documents-<avertissement>`),
    le second préfixe gardant les noms de clés de la fiche (`…-already-attached`, `…-xml-differs`) ;
    la ligne d'un XML différent et la notification passent par la même fonction
    (`vatDocumentWarningLabel`), une seule traduction.
  - Questions produit : aucune neuve.
  - ⚠️ Écart de méthode, signalé : une insertion (`untrack` dans l'effet du panneau) a été faite par un
    court script de remplacement au lieu de l'outil d'édition ; le résultat est relu et testé ; toutes
    les autres modifications sont faites à l'outil d'édition.
  - Gates : voir le Dev Agent Record (Vitest ciblé, `npm run check`, lint i18n, mutations ; front.sh,
    E2E et captures en attente de `cible-libre-6b` et de la fusion de 84-6a).
- 2026-12-09 — **Revue de code P1** (passe complète, modèle A, lecture seule ; rapport `84-6b-review-p1.md`) :
  0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW. Corrigés en un lot (commit `3b8c0987f`), sans compiler :
  - **L1** — message de taille contradictoire entre 10,00 et 10,49 Mo décimaux : la borne se dit en Mio
    et en octets exacts (`vat-returns-documents-too-large` : « dépasse la taille maximale de { $mib } Mio
    ({ $max } octets) », mêmes variables dans les quatre locales). Test : fichier de 10 486 000 octets,
    le message ne contient plus « 10,5 Mo ».
  - **L2** — commentaire de `VatFilingSection.svelte` (version passée « sans geste d'écriture ») amendé :
    seules ses pièces s'y joignent (D-6b-1).
  - **L3** — le nom accessible de la zone de dépôt dit le fichier choisi
    (`vat-returns-documents-file-chosen`). Test : `aria-label` avant et après le choix.
  - **L4** — bouton *Réessayer* (`vat-returns-documents-retry`) sur l'erreur de lecture ; le formulaire
    d'ajout ne paraît qu'une fois la liste lue. Test : erreur → pas de formulaire → *Réessayer* → liste
    et formulaire ; le test du `returnId` changé en vol attend le formulaire du nouveau décompte.
  - **L5** — `VAT_DOCUMENT_ALREADY_ATTACHED` sans `details.existingKind` textuel : repli sur le message du
    serveur. Test dans `vat-return-documents.test.ts`.
  - **L6** — garde de la borne rouge jusqu'à la fusion de 84-6a : laissée (échec voulu, C-6b-11), à
    rejouer à l'intégration avec les gardes i18n.
  - i18n : `sitesTotal` 5201 → **5203**, relevé par la garde (« expected 5203 to be 5201 ») ; 31 clés
    `vat-returns-documents-*` par locale. *(Annoté le 2026-12-10, revue P2 F1 : faux à sa date —
    `grep -c '^vat-returns-documents-'` rend **32** dans chacune des quatre locales, 30 + 2 neuves.)*
  - Gates du lot (sans cargo) : Vitest vat-returns + shared + vat-form (`vitest-p1.log`) : 1049 passés,
    2 rouges sur 1051 avant le recompte de `sitesTotal` ; après (`vitest-p1b.log` : gardes i18n, règles,
    panneau) : 132 passés, 1 rouge sur 133, la garde L6 seule *(annoté le 2026-12-10, revue P2 F3 : ce
    journal ne nomme que le fichier rouge ; que `i18n-keys.test.ts` ait passé après le recompte n'y est
    pas vérifiable — c'est le rejeu `vitest-fusion2.log`, au reporter `verbose`, qui l'établit après la
    fusion de 84-6a, onze tests de `i18n-keys.test.ts` nommés verts)* ; `npm run check` : 0 erreur. Les tests de
    L1, L3, L4, L5 assertent la forme neuve et rougiraient sans leur correctif. Grep de « 10,5 Mo » dans
    l'écran : seule la colonne de taille d'une pièce de 10 500 000 octets (test AC-3), juste.
  - Une passe ciblée sur ce lot reste à faire (le correctif touche la production).
- 2026-12-10 — **Revue de code P2** (ciblée sur le lot de la P1, modèle B ; rapport
  `84-6b-review-p2.md`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW. Traités : **F1** (le Change Log de la P1
  disait 31 clés par locale ; il y en a 32) et **F3** (le journal `vitest-p1b.log` ne nomme pas les
  fichiers verts) par deux annotations datées dans l'entrée de la P1 (`3f52638a6`), F3 levé par le
  rejeu `vitest-fusion2.log` au reporter `verbose`. Non traités : **F2** (la condition du repli de
  L5 nomme le code `VAT_DOCUMENT_ALREADY_ATTACHED` en plus de la table ; facultatif, sans défaut
  fonctionnel, laissé) ; **F4** (division entière de `maxMib` côté 84-6a, latente tant que la borne
  est un multiple de 1 Mio ; hors de cette story).
- 2026-12-10 — **Fusion de `epic/tva-4-depots`** (tête `9026c6ae5` : 84-6a, release v0.26.0 des
  Epics 81-83, gels 88, jetons de 98-2) dans la branche (`fd775cc44`). Conflits : quatre catalogues
  (les deux blocs gardés, 84-6a puis 84-6b) ; manuel `sec:pieces-depot-tva` (version de 84-6b, qui
  contient le texte de 84-6a, D-6b-2) ; compteurs relevés par les gardes après la fusion, non
  additionnés : `sitesTotal` **5226** (« expected 5226 to be 5196 »), candidates des libellés en dur
  **242**, `conforme` **215** (« expected 242 to be 239 »). Après la fusion : la garde de la borne
  (L6) est verte (elle lit la source de 84-6a) ; l'encart du XML différent prend les jetons de la
  release (`border-warning`, `bg-warning-soft`, `text-warning`, comme `VatReturnXmlButton`) ;
  l'assistant `espaces` du test du panneau n'écrit plus d'espace fin (garde G1 de
  `gardes-assertions.test.ts`, classe `\s`) — ce changement de deux lignes a été appliqué par une
  copie d'un fichier préparé (`awk`, diff relu), l'outil d'édition ne sachant pas viser les espaces
  insécables littéraux : écart de méthode signalé.
- 2026-12-10 — **Correctif de gate** (`13815eb1e`) : la garde #1953 (`montants-sans-intl.test.ts`)
  interdit `Intl.NumberFormat` hors de deux exemptions ; le nombre d'octets du message de L1 passe par
  `formatSwissAmount(new Big(…), 0)` (« 10’485’760 octets »), le formateur de Kesh.
- 2026-12-10 — **Règle d'interface du 10.12** (formulaire de quatre champs ou plus dans un panneau de
  la page) : vérifiée — le panneau des pièces est une section de la page (deux champs : genre et
  fichier), jamais une fenêtre ; aucun dialogue.
- 2026-12-10 — **Gates finals** au dernier commit de code `13815eb1e` : voir le Dev Agent Record
  (fmt, clippy, nextest 8808/8808, front.sh 8918/8918, E2E 8/8, captures a à j). Statut **`review`**.
