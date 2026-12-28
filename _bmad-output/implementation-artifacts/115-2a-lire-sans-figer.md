# Story 115-2a : lire une facture sans la figer

Status: done

*Fiche rédigée le 2026-12-26, validée le même jour en deux passes. Epic 115 (`planning-artifacts/epic-115-factures-externes.md`).
Aucune migration. Dépend de 115-1 et de 41-5 (visionneuse). Code lu sur `237b9adfc` (serveur) et `b5cda9b05` (écrans).
Commits `refs #1713`. La 115-2 est coupée : la page facture est en 115-2b.*

## Story

En tant qu'utilisateur, je veux ouvrir les justificatifs d'une écriture sans jamais émettre une facture, afin que regarder mes
livres ne les change pas.

## Le défaut

La visionneuse ne lit une facture que si la liste la dit `frozen` ; sinon elle affiche « PDF pas encore émis ». Mais la liste
peut dater : si la facture a été dévalidée puis revalidée entre-temps, `GET /invoices/{id}/pdf` en fige un nouveau PDF. Le guide
de l'API l'écrit, et le manuel promet le contraire : l'ouvrir depuis les rapports « ne la fige pas »
(`rapports-comptables.tex:487`).

## La règle

`GET /api/v1/invoices/{id}/pdf?freeze=false` : rend un PDF **déjà figé**, sinon refuse. **Rien ne s'écrit**, ni fichier, ni
colonne, ni trace.

| État de la facture | `freeze=false` |
|---|---|
| PDF figé, de Kesh ou d'origine, quel que soit le statut | `200`, les mêmes octets que sans le paramètre |
| Fichier perdu ou altéré | les réponses d'aujourd'hui, `410` ou `500` |
| Brouillon ou annulée, sans PDF | `400 INVOICE_NOT_VALIDATED`, comme aujourd'hui |
| Validée, `external`, sans PDF | `409 INVOICE_ORIGINAL_PDF_MISSING` (115-1) |
| Validée, de Kesh, non figée | `409 INVOICE_PDF_NOT_FROZEN`, code existant : « Cette facture n'a pas encore de PDF figé… » |
| Valeur autre que `true` ou `false` | `400 VALIDATION_ERROR` |

Absent ou `true` : le comportement d'aujourd'hui, inchangé.

## Prémisses vérifiées au code

1. `get_or_freeze` (`routes/issued_invoice_pdf.rs`) sert un PDF figé, puis contrôle le statut, puis rend et pose. Seul le dernier
   pas écrit. Son paramètre `Usage` (`Download`, `Send`) dit déjà ce que veut l'appelant.
2. `INVOICE_PDF_NOT_FROZEN` existe, en `409` (`errors.rs:5186`), dans les quatre langues ; seul `refreeze` le rend.
3. Une seule visionneuse, `EntryDocumentsViewer.svelte`, sert le Journal, le Grand livre et le bloc des pièces d'une écriture
   (`EntryPieces.svelte`). Elle lit par `readerOf` (`features/reports/entry-documents.ts`), qui appelle `fetchInvoicePdf`.
4. `fetchInvoicePdf` (`invoices.api.ts:216`) sert **aussi** au bouton de la page facture, qui, lui, doit figer.
5. `pdfErrorMessage` (`shared/utils/pdf-error.ts`) ne connaît pas `INVOICE_PDF_NOT_FROZEN` : la visionneuse dirait seulement
   « Le document n’a pas pu être affiché. » Les manuels, eux, annoncent « PDF pas encore émis », texte de
   `reports-nav-documents-not-issued`, que la visionneuse montre déjà quand la liste dit la facture non figée.
6. Un original joint donne `pdfStatus: frozen` : `PdfStatus` lit la présence du fichier (`kesh-report/src/documents.rs`). Aucune
   valeur neuve n'est nécessaire ici.

## Critères d'acceptation

- **AC1** — Le tableau ci-dessus, à tout rôle qui lit la facture et à une clé `read`.
- **AC2** — Avec `freeze=false`, aucun fichier, aucune colonne et aucune trace ne changent, quelle que soit la réponse. `HEAD` compris.
- **AC3** — Sans le paramètre, ou avec `freeze=true`, rien ne change : le premier téléchargement fige.
- **AC4** — La visionneuse lit toujours avec `freeze=false`. Une facture dévalidée puis revalidée depuis l'ouverture de la liste
  n'est pas figée ; la visionneuse montre le texte existant « PDF pas encore émis : … ».
- **AC5** — La visionneuse n'appelle toujours pas le serveur pour une facture que la liste dit non figée.
- **AC6** — Le bouton de la page facture garde son comportement.

## Tâches

- [x] **T0** — Relire les lignes citées à la tête de la branche, 41-5 et 115-1 réunies.
- [x] **T1 — Tests rouges** (tableau ci-dessous).
- [x] **T2 — Serveur** : une valeur `Usage::Read`, qui s'arrête avant le rendu, après le contrôle du statut et la garde
  `external` ; le paramètre dans `invoice_pdf.rs`, reçu en `Result<Query<…>, QueryRejection>` et passé
  par `requete` (`routes/vat.rs:54`) : un `Query` nu refuserait sans code.
- [x] **T3 — Écran** : une option au lecteur existant, `fetchInvoicePdf(id, { freeze: false })`, que `readerOf` emploie ; sans elle,
  l'adresse ne change pas, et la page facture non plus. `entryDocumentErrorMessage` rend, pour `INVOICE_PDF_NOT_FROZEN`, le texte
  `reports-nav-documents-not-issued`, écrit **une fois** dans une fonction que la visionneuse appelle aussi. `pdf-error.ts` ne
  change pas. À adapter : les assertions d'arguments de `EntryDocumentsViewer.test.ts` (`:92`, `:168`, `:183`, `:293`), et l'interception
  de `reports-entry-documents.spec.ts` (`:216`, `:233`), ancrée en fin d'adresse, qui ne prendrait plus `?freeze=false`.
  L'E2E a besoin d'une facture validée et figée : déplacer `factureValidee` et `figer` de `reports-entry-documents.spec.ts` vers
  `tests/e2e/helpers/`, sans les copier.
- [x] **T4 — Guide de l'API** (`docs/api-external.md`) : le paramètre à la ligne « Factures » (`:243`), « depuis la version … » ;
  `INVOICE_PDF_NOT_FROZEN` à la table des codes (vers `:4148`) ; le paragraphe `:2133`, où `freeze=false` remplace le conseil de
  relire la liste, et la limite ci-dessous. Le manuel ne change pas : sa promesse devient vraie.
- [x] **T4-bis — Commentaires** qui disent que seul `pdfStatus` garde du gel, ou que tout téléchargement fige : `invoice_pdf.rs:9-13`,
  `issued_invoice_pdf.rs:9-14`, `kesh-report/src/documents.rs:110-113`, `audit_route_registry.rs:809-814`, `reports.types.ts`,
  `entry-documents.ts`, `EntryDocumentsViewer.svelte`, `invoices.api.ts`.
- [x] **T5 — Gates**.

Aucun texte neuf dans les catalogues.

## Tests et mutations

| Test | Mutation qui doit le faire rougir |
|---|---|
| Validée non figée, `freeze=false` : `409`, colonnes nulles, aucun fichier, aucune trace ; `HEAD` de même (AC1, AC2) | ignorer le paramètre |
| Figée : mêmes octets avec et sans le paramètre, facture validée, **annulée**, et **brouillon qui garde son original** ; Consultation et clé `read` admises (AC1) | exiger `validated` avant le PDF figé, comme `Send` |
| Fichier perdu : `410` ; altéré : `500` ; rien n'est écrit (AC1, AC2) | rendre `NOT_FROZEN` quand le fichier manque |
| Brouillon ; annulée sans PDF ; `external` sans PDF, en SQL : leur code propre (AC1) | rendre `NOT_FROZEN` pour tout |
| `freeze=non` : `400 VALIDATION_ERROR` ; `freeze=true` et absent : la facture se fige (AC3) | défaut inversé |
| Vitest : la visionneuse lit avec `{ freeze: false }` ; le client met `?freeze=false` à l'adresse, et rien sans l'option (AC4, AC6) | option oubliée dans `readerOf` ; toujours l'envoyer |
| Vitest : le refus `INVOICE_PDF_NOT_FROZEN` montre « PDF pas encore émis » (AC4) | retirer le cas |
| Vitest existants : facture dite non figée, `fetchInvoicePdf` jamais appelé (`EntryDocumentsViewer.test.ts:139`, `EntryPieces.test.ts:159`) (AC5) | retirer la garde `isNotIssuedInvoice` |
| E2E, dans `entry-pieces.spec.ts`, sur la page de l'écriture d'une vente au PDF figé : la liste s'affiche sans rien lire ; dévalider et revalider par l'API ; *Voir* montre « PDF pas encore émis », et `pdfFrozenAt` reste nul (AC4) | option oubliée dans `readerOf` |

Les tests existants restent verts, sauf les assertions d'arguments et l'interception nommées en T3, à adapter.

## Gates ciblés

`cargo fmt`, `cargo clippy` ; `cargo nextest run -p kesh-api -E 'binary(invoice_frozen_pdf_e2e) | binary(invoice_original_pdf_e2e) |
binary(invoice_pdf_e2e) | binary(textes_coherents)'`. Frontend : `check`, `lint-i18n-ownership`, `test:unit`, `build`. E2E complet à
la clôture.

## Captures

Une : la visionneuse sur une facture qui n'est plus figée.

## Limites

- Un Kesh antérieur à cette version, ou un nom de paramètre mal écrit, **ignore** `freeze=false` et fige. Le guide le dit, et garde
  aux clients d'une version antérieure le conseil de ne lire que `frozen`.
- `GET /credit-notes/{id}/pdf` n'est pas concerné : un avoir ne se fige pas.
- Un client de l'API qui n'emploie pas `freeze=false` fige toujours au premier téléchargement. C'est le contrat actuel.
- Une facture externe validée **sans** PDF ne peut naître qu'en 115-3b. La liste la dirait `notFrozen`, et la visionneuse
  « son prochain téléchargement le figera », ce qui serait faux : la 115-3a, livrée avant, ajoute la valeur `missing` et sa phrase.

## Fichiers

`kesh-api/src/routes/issued_invoice_pdf.rs`, `invoice_pdf.rs` et leurs tests ; `frontend/src/lib/features/invoices/invoices.api.ts`,
`features/reports/entry-documents.ts`, `EntryDocumentsViewer.svelte` et leurs tests, deux specs E2E ; `docs/api-external.md`.

*Croisement* : de ces fichiers, la TVA ne touche que le guide de l'API : garder les deux côtés.

## Dev Agent Record

Code écrit le 2026-12-26, `fdd37d97c`.

**Ce qui a tourné**
- Front, à `c5d618086` : Vitest ciblé, 117 sur 117 ; mutations du front des 115-2a et 115-3a, 6 sur 6 rouges.
- Serveur, sur la base commune `epic/115-base-tva` à `10454ab53` : clippy (workspace) vert ; nextest du workspace, 10762 sur
  10764, 43 ignorés. Les deux échecs, deux décomptes de tests à reporter, sont corrigés dans `7803a15fe` ; lot ciblé rejoué, 145 sur 145.
  Les tests neufs du serveur y sont verts, celui de l'écriture hors du fil asynchrone compris.
- À `a1d2f07ed`, le 2026-12-27, correctifs de la revue compris : fmt et clippy (workspace) verts ; nextest ciblé de `kesh-api`, `kesh-report` et `kesh-db`, 614 sur 614 ; mutations du serveur, 6 sur 6 rouges ; Vitest ciblé, 40 sur 40 ;
  E2E `entry-pieces`, `reports-entry-documents`, `invoice-frozen-pdf`, `invoice-unvalidate`, `invoice-validation-pdf` et
  `invoice-original-pdf`, 22 sur 22 ; capture relue (journal de gate, hors du dépôt).
- Non lancés : `gate-ci` et l'E2E complet, à la fin de l'epic.

**Écarts et choix**
- Tests et code écrits ensemble, sans compilation la nuit : le rouge se constate par les mutations, non avant le code.
- **Joindre une pièce écrit hors du fil asynchrone** (reprise de la revue P2 de la 115-1, L-7) : `post_document` et la route de
  l'original partagent `ecrire_le_fichier`. Le test lit la source, l'effet ne s'observant pas. La route des pièces de
  TVA et l'import du dossier de réception (`inbox_import.rs:734`) gardent ce défaut, antérieur et hors périmètre : une issue est à ouvrir.
- `factureValidee`, `figer` et `prixUnique` passent dans `tests/e2e/helpers/factures.ts`.

## Notes de version

*(Changement additif, sans migration.)* `GET /api/v1/invoices/{id}/pdf?freeze=false` rend le PDF d'une facture sans jamais la
figer, ou refuse (`409 INVOICE_PDF_NOT_FROZEN`). Ouvrir les justificatifs d'une écriture n'émet plus jamais une facture, même si
elle a été dévalidée puis revalidée entre-temps (#1713).

## Change Log

- **2026-12-26 — validation P1** : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 8 LOW, tous corrigés. M-1 et M-2 : la facture annulée et le brouillon
  à l'original entrent au tableau des tests, l'E2E se joue sur la page de l'écriture. L-2 et L-3 : une option au lecteur existant et le
  texte existant, à la place d'une fonction neuve et d'une seconde phrase.
- **2026-12-26 — validation P2** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, tous corrigés (une assertion de plus à adapter, deux aides d'E2E à
  partager, deux lignes citées). Validation terminée, `ready-for-dev`. Trend : 2 MEDIUM, puis 0.
- **2026-12-26, développement** — serveur, écran, guide et tests écrits ; Vitest ciblé vert, le reste au lot du 2026-12-27.
- **2026-12-27 — revue de code P1, complète** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW. Corrigés : la version au guide ; l'import du dossier
  nommé dans l'issue ; le test du fil asynchrone balaie `src/`, avec ou sans préfixe, et exige l'appel dans le `spawn_blocking` ;
  l'empreinte des tests lit le contenu des fichiers ; un refus du serveur s'annonce (`role="status"`, `DocumentPreview.svelte`, seule
  ligne de production).
- **2026-12-27** — lot ciblé, mutations du serveur, E2E touchées et capture verts. Statut `review`.
- **2026-12-28** — gates de fin d'epic verts à `abe01953f`, hors `s2302` (test de durée, rouge aussi sur la 0.30.0) et les sept de la KF-029 ; détail à la fiche 115-6. Statut `done`. *(Annoté le 2026-12-28 : `abe01953f` n'est pas au dépôt publié ; le code de la tête publiée `3da59808f` lui est identique.)*
