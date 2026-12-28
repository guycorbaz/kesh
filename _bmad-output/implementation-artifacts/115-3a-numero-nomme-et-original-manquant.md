# Story 115-3a : le numéro en double nommé, l'original manquant signalé

Status: done

*Fiche rédigée le 2026-12-26, issue de la coupe de la 115-3 (validation P1). Epic 115 (`planning-artifacts/epic-115-factures-externes.md`). Aucune migration. Dépend de 115-1 (`pdf_origin`) et de 115-2a (visionneuse) ; **n'attend pas la TVA**. Code lu à
`5f05becb0`, qui part de `epic/41-pieces`. Commits `refs #1609`.*

## Story

En tant qu'utilisateur, je veux que Kesh me dise quel numéro est déjà pris et quel original manque, afin de savoir quoi corriger.

Deux gestes courts, avant la création par l'API (115-3b), qui s'appuie sur les deux.

## Le défaut

1. Quand le format produit un numéro déjà attribué, le message dit le format et l'exercice, **non le numéro**
   (`kesh-api/src/errors.rs:4433`). `into_number_duplicate` (`kesh-db/src/errors.rs:3653`) ne le reçoit pas. Il sert aux factures
   (`invoices.rs:3236`) et aux avoirs (`credit_notes.rs:1070`).
2. `pdfStatus` n'a que `frozen` et `notFrozen` (`kesh-report/src/documents.rs:109`, `:356`), selon que le PDF est là ou non. Une facture émise ailleurs
   et sans PDF serait dite `notFrozen`, et la visionneuse promettrait que « son prochain téléchargement » le figera : faux, Kesh ne rend jamais ce PDF.

## Critères d'acceptation

- **AC1** — Une validation de facture ou une création d'avoir refusée pour un numéro en double (`NUMBER_FORMAT_UNRENDERABLE`, cause `duplicate`)
  **nomme le numéro**, dans le message et dans `details.number`. Statut, code, `document` et `cause` ne changent pas ; `number` est absent des
  autres causes. Rien n'est écrit, le compteur ne bouge pas.
- **AC2** — Une facture validée dont `pdf_origin` vaut `external` et qui n'a pas de PDF a `pdfStatus: "missing"`. Avec son PDF : `frozen`. Une facture de
  Kesh : comme aujourd'hui.
- **AC3** — Pour `missing`, la visionneuse dit « L'original de cette facture manque : joignez-le depuis la facture. » et ne lit rien.
- **AC4** — Un client qui ne connaît pas `missing` ne casse pas : l'énumération est annoncée ouverte, et seul `frozen` se lit.

## Tâches

- [x] **T0** — Relire les lignes citées à la tête de la branche.
- [x] **T1** — Tests rouges. L'aide `assert_unrenderable` (`number_format_unrenderable_e2e.rs:290`) exige `details` égal à `{document, cause}` : elle
  apprend `number`, pour la seule cause `duplicate`.
- [x] **T2** — `into_number_duplicate` reçoit le numéro de ses deux appelants ; `NumberFormatUnrenderable` le porte ; message et `details`. Le test
  unitaire de `kesh-db/src/errors.rs:4019` prend la nouvelle signature.
- [x] **T3** — `PdfStatus::Missing`, lu dans la même requête que `pdf_storage_path`. Mettre à jour les commentaires qui n'annoncent que deux valeurs
  (`documents.rs:111-135`, `reports.types.ts`, vers `:547`).
- [x] **T4** — La visionneuse (`entry-documents.ts`, `EntryDocumentsViewer.svelte`), le type de `reports.types.ts`.
- [x] **T5** — Quatre catalogues : la phrase du doublon et celle de l'original manquant ; `textes_coherents.rs:1191` tient la première. Guide de
  l'API : `details.number`, les trois valeurs de `pdfStatus`, et, pour `missing` (`docs/api-external.md:2133`), que `GET /invoices/{id}/pdf` rend
  `409 INVOICE_ORIGINAL_PDF_MISSING` sans rien figer. **Manuel** (`.tex` seul), au paragraphe des justificatifs
  (`chapitres/utilisateur/rapports-comptables.tex:487`) : une facture émise ailleurs dont l'original manque, ce que dit la visionneuse, et où le joindre.
- [x] **T6** — Gates.

## Tests et mutations

| Test | Mutation qui doit le faire rougir |
|---|---|
| Doublon à la validation d'une facture, puis à la création d'un avoir : numéro dans le message et dans `details` (`number_format_unrenderable_e2e.rs`, AC1) | passer le format à la place du numéro ; passer un autre numéro depuis l'avoir |
| Numéro trop long : pas de `details.number` (AC1) | le rendre toujours |
| Facture `external` sans PDF, état posé en SQL comme en 115-1 : `missing` ; avec PDF : `frozen` ; facture de Kesh sans PDF : `notFrozen` (`kesh-report/tests/documents.rs`, AC2) | tirer l'état du seul chemin ; de la seule origine |
| Le même état, lu par la route : la chaîne `"missing"` dans la réponse (`journal_entry_documents_e2e.rs`, patron `:338`, AC2) | renommer la valeur |
| Visionneuse : phrase propre à `missing`, aucun lecteur appelé ; valeur inconnue, comme aujourd'hui (Vitest, AC3, AC4) | la phrase de `notFrozen` |

## Gates ciblés

`cargo fmt`, `cargo clippy`. Un dépôt est touché : **gate complet** même entre les passes de revue. Frontend : `check`,
`lint-i18n-ownership`, `test:unit`, `build` ; E2E `reports-entry-documents.spec.ts`. E2E complet au dernier commit de code.

## Captures

Une : la visionneuse devant une facture sans original.

## Limites

- Aucun geste de Kesh ne produit `missing` avant la 115-3b : l'état se pose en SQL dans les tests.
- Le message de doublon ne parle pas encore des factures émises ailleurs : la 115-3b l'ajoute, quand elles existent.
- Une facture **annulée** sans PDF n'est pas listée parmi les justificatifs (`documents.rs:188`) ; cela ne change pas.

## Fichiers

`kesh-db/src/errors.rs`, `repositories/invoices.rs`, `repositories/credit_notes.rs` ; `kesh-api/src/errors.rs` ; `kesh-report/src/documents.rs` ;
`frontend/src/lib/features/reports/` ; quatre catalogues ; `docs/api-external.md` ; `rapports-comptables.tex`.

*Croisement* : la TVA touche aussi `errors.rs`, les catalogues, le guide et la validation d'une facture : garder les deux côtés.

## Dev Agent Record

Code écrit le 2026-12-26, `c5d618086`.

**Ce qui a tourné**
- Front, à `c5d618086` : Vitest ciblé, 117 sur 117 ; mutations du front des 115-2a et 115-3a, 6 sur 6 rouges.
- Serveur, sur la base commune `epic/115-base-tva` à `10454ab53` : clippy (workspace) vert ; nextest du workspace, 10762 sur
  10764, 43 ignorés. Les deux échecs, deux décomptes de tests à reporter, sont corrigés dans `7803a15fe` ; lot ciblé rejoué, 145 sur 145.
  Les tests neufs du serveur y sont verts (`missing`, numéro en double).
- À `a1d2f07ed`, le 2026-12-27, correctifs de la revue compris : fmt et clippy (workspace) verts ; nextest ciblé de `kesh-api`, `kesh-report` et `kesh-db`, 614 sur 614 ; mutations du serveur, 6 sur 6 rouges ; E2E
  `reports-entry-documents` et `entry-pieces` verts ; capture relue (journal de gate, hors du dépôt).
- Non lancés : l'E2E d'une facture sans original (`entry-pieces.spec.ts`, branche d'assemblage, `c703f988a`), `gate-ci` et l'E2E
  complet, à la fin de l'epic.

**Écarts et choix**
- Tests et code écrits ensemble, sans compilation la nuit : le rouge se constate par les mutations, non avant le code.
- **Liste qui date** : si le serveur répond `INVOICE_ORIGINAL_PDF_MISSING` à la lecture, la visionneuse montre la même phrase
  que pour `missing` (non demandé par la fiche, une ligne et un test).
- Le guide dit aussi `number` aux deux routes concernées, et le manuel à la règle du numéro refusé (`facturation.tex`).
- La capture simule la réponse de la liste, aucun geste de Kesh ne produisant l'état.

## Notes de version

*(Changement additif, sans migration.)* Quand une facture ou un avoir est refusé parce que son numéro est déjà attribué, le message
dit lequel ; l'API le rend dans `details.number`. Les justificatifs d'une écriture disent qu'une facture émise hors de Kesh n'a pas
son PDF d'origine : `pdfStatus: "missing"`, valeur nouvelle d'une énumération ouverte.

## Change Log

- **2026-12-26** — fiche créée par la coupe de la 115-3.
- **2026-12-26** — validation P1 complète : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW, tous repris (manuel, guide, tests). Le LOW 5 est repris dans la
  115-3b, qui attend désormais la 115-2b. Passe ciblée à suivre.
- **2026-12-26** — validation P2 ciblée : 0 finding. Validation terminée.
- **2026-12-26, développement** — serveur, écran, catalogues, guide, manuel et tests écrits ; Vitest ciblé vert, le reste au lot du
  2026-12-27.
- **2026-12-27 — revue de code P1, complète** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW. Corrigés : le manuel, au PDF figé, dit aussi
  l'original manquant ; un E2E ouvre une facture sans original créée par l'API de la 115-3b, écrit dans la branche d'assemblage.
- **2026-12-27** — lot ciblé, mutations du serveur, E2E touchées et capture verts. Statut `review`.
- **2026-12-28** — gates de fin d'epic verts à `abe01953f`, hors `s2302` (test de durée, rouge aussi sur la 0.30.0) et les sept de la KF-029 ; détail à la fiche 115-6. Statut `done`. *(Annoté le 2026-12-28 : `abe01953f` n'est pas au dépôt publié ; le code de la tête publiée `3da59808f` lui est identique.)*
