# Story 74-4b : la bulle d'information d'un compte dans les saisies

Status: done

Epic : `_bmad-output/planning-artifacts/epic-74-nos-defauts.md`, § *74-4*. Sœur : `74-4a-bulle-compte-donnees-et-rapports.md`
(découpage et motif : § *Découpage de la 74-4* de la 74-4a, C-744-1). Même branche `story/74-4-bulle-compte`, **après**
la 74-4a, dont elle pose le composant `AccountInfo` (propriété `newTab` comprise) sans le modifier. Les commits disent
« 74-4b ». Issue : **#1852** (avec la 74-4a). Modules : `features/journal-entries`, `components/invoices`, `features/supplier-invoices`,
`routes/(app)/journal-entries` — quatre.

**Rollout mécanique** : quatre sites, un composant déjà livré et testé ; aucune route, aucune clé i18n, aucune règle
métier.

## Story

En tant que comptable qui saisit une écriture ou une facture,
je veux la même « i » à côté du compte choisi sur une ligne,
afin de vérifier le solde et les derniers mouvements du compte avant d'enregistrer, sans perdre ce que j'ai tapé.

## Vérification préalable (relevé au code de `e25cc1fcd`)

| Site | Ligne lue | Constat |
|---|---|---|
| Formulaire d'écriture | `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte:1022-1037` | `<td>` du compte : `AccountAutocomplete` (`value={line.accountId}`), puis l'avertissement `line-account-unusable` ; date : `entryDate` (`:170`, `$state`, liée au champ `:942`) ; liste des comptes : `accounts` (propriété) |
| Vue d'une écriture | `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte:753-768` | `AccountLink` du libellé du compte, `at={{ fiscalYearId: entry.fiscalYearId }}` ; date de l'écriture `entry.entryDate` ; page en lecture |
| Formulaire de facture | `frontend/src/lib/components/invoices/InvoiceForm.svelte:1209-1220` | compte de produit facultatif d'une ligne (`line.revenueAccountId ?? null` ; `null` = le compte par défaut de la société, `invoiceSettings?.defaultRevenueAccountId`) ; date : `date` (`:193`) |
| Facture fournisseur | `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte:1109-1117` | compte de charge d'une ligne : un `<select>` (`bind:value={line.expenseAccountId}`, options `{a.number} {a.name}`) |
| Écriture en édition | `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte:609` | le même `JournalEntryForm`, `initialEntry` posé : la « i » et `newTab` y arrivent par D2 |
| Garde des modifications | `grep -rln guardUnsavedChanges frontend/src` : réglages, réglages de facturation, comptes bancaires, lien comptable d'un compte bancaire, réévaluation, durée de session — parmi d'autres, jamais le formulaire d'écriture, ni celui de facture, ni celui de facture fournisseur | **ni** le formulaire d'écriture **ni** celui de facture ne sont gardés : un lien suivi dans le même onglet y perdrait la saisie |
| Échap | `grep -n Escape` dans `JournalEntryForm.svelte`, `InvoiceForm.svelte`, `routes/(app)/journal-entries/+page.svelte` et `[id]/+page.svelte` : une seule occurrence, un commentaire (`InvoiceForm.svelte:1315`, la modale d'envoi) | aucun gestionnaire d'Échap de page que la bulle détournerait |

## Décisions

- **D1 — Formulaires : liens dans un nouvel onglet** (`newTab`, D9 de la 74-4a). Ni le formulaire d'écriture ni celui de
  facture n'ont la garde des modifications non enregistrées ; la poser sur eux changerait le départ de toute la page
  (menu, *Retour*), hors du périmètre (enhancement « h » de l'Epic 56). Le nouvel onglet garantit la saisie. (C-744-13)
- **D2 — Formulaire d'écriture** : la « i » à droite du champ de compte de chaque ligne, dans la même cellule
  (conteneur `flex`, le champ garde sa largeur), rendue seulement quand la ligne a un compte ; `date` = `entryDate` s'il
  est une date ISO valide d'une année de 1000 à 9999 (D10 bis de la 74-4a), sinon le paramètre `date` est omis et le serveur
  prend le jour (le filtre vit dans `AccountInfo`, D10 bis de la 74-4a ; le champ peut être vide pendant la frappe) ; nom = celui du compte dans
  `accounts`. (C-744-14)
- **D3 — Vue d'une écriture** : la « i » après le lien du compte de chaque ligne ; `date` = `entry.entryDate` ; même
  onglet (page en lecture). (C-744-15)
- **D4 — Formulaire de facture** : la « i » à droite du compte de produit, pour le compte **effectif** de la ligne
  (`line.revenueAccountId`, sinon le compte par défaut des réglages quand il est connu) ; rien si aucun ; `date` = date
  de la facture (même repli que D2). (C-744-16)
- **D4 bis — Formulaire de facture fournisseur** : la « i » à droite du `<select>` du compte de charge de chaque ligne,
  quand un compte est choisi ; `date` = date de la facture (même repli) ; `newTab`. (C-744-19)
- **D4 ter — Ordre de *Tab*** (revue P1, E7) : la « i » est un bouton atteignable au clavier ; dans une saisie, elle
  ajoute un arrêt de *Tab* juste après le champ du compte de chaque ligne. C'est le prix d'une bulle ouvrable au
  clavier (D7 de la 74-4a) ; dit au manuel.
- **D5 — Hors 74-4b** : les autres champs `AccountAutocomplete` (fiche produit, assistants TVA et conversion, fenêtres
  de la réconciliation) — liste de D11 de la 74-4a, issue demandée.

## Acceptance Criteria

1. **AC-1 — Formulaire d'écriture (Vitest).** Dans un test de `JournalEntryForm` (fichier existant de création ou neuf) :
   une ligne sans compte n'a pas de « i » ; le compte choisi, la « i » paraît, `title` = nom du compte, et son ouverture
   demande `date` = la date saisie ; date effacée → paramètre `date` omis ; les liens de la bulle portent `target="_blank"`. La
   description et les montants saisis restent après ouverture et fermeture de la bulle. *Mutations* : `newTab` retiré
   → rouge ; date ignorée (toujours le jour) → rouge. Même vérification en **édition** (`JournalEntryForm.edit.test.ts`) :
   la « i » d'une ligne relue, `date` = date de l'écriture relue.
2. **AC-2 — Vue d'une écriture (Vitest).** Chaque ligne a sa « i », date = date de l'écriture, liens sans `target`.
   *Mutation* : date = fin de l'exercice → rouge.
3. **AC-3 — Formulaire de facture (Vitest).** Compte explicite : sa « i » ; compte `null` avec défaut connu : la « i » du
   compte par défaut ; aucun : rien ; `date` = date de la facture ; `newTab`. *Mutation* : compte par défaut ignoré →
   rouge.
3 bis. **AC-3 bis — Facture fournisseur (Vitest).** Compte de charge choisi : sa « i », `date` = date de la facture,
   `newTab` ; aucun compte : rien. *Mutation* : « i » rendue sans compte → rouge.
4. **AC-4 — E2E, saisie conservée.** Dans `frontend/tests/e2e/account-info.spec.ts` (spec de la 74-4a) : nouvelle
   écriture, description et montants tapés, un compte choisi ; la « i » s'ouvre au clic, montre le nom ; *Échap* la
   ferme ; *Entrée* sur le bouton la rouvre ; « Ouvrir le grand livre » ouvre un **nouvel onglet** (événement `popup`)
   sur le grand livre du compte ; bulle rouverte, un clic dans un champ qu'elle ne couvre pas (le libellé : le montant de
   la ligne peut se trouver sous la bulle) la ferme, la frappe suivante tombe dans ce champ (focus non repris, D7 de la 74-4a) ; dans l'onglet d'origine, la description, le compte et les montants sont **intacts**,
   et l'écriture s'enregistre ensuite normalement.
5. **AC-5 — Manuel FR.** Le paragraphe de la 74-4a reçoit une phrase : dans une saisie (écriture, facture, facture
   fournisseur), la « i »
   suit le champ de compte et ses liens s'ouvrent dans un nouvel onglet, la saisie reste. `.tex` seulement.
6. **AC-6 — Recette visuelle.** Capture, thème clair : la bulle ouverte sur le formulaire d'écriture, saisie visible
   derrière (`kesh-gate-logs/epic-74/74-4/captures/`).

## Tasks / Subtasks

- [x] T0 — Relire les lignes du tableau à la tête de la branche (après la 74-4a).
- [x] T1 — Tests Vitest (AC-1 à AC-3), rouges d'abord.
- [x] T2 — Les quatre sites.
- [x] T3 — E2E (AC-4), manuel (AC-5), capture (AC-6).
- [x] T4 — Gates avec ceux de la 74-4a (même dernier commit de code) ; statut `review`.

## Dev Notes

- Aucune clé i18n neuve : celles de la 74-4a suffisent ; `sitesTotal` inchangé par cette fiche (relevé par la garde).
- Les fichiers touchés sont de gros composants : n'y changer que le balisage de la cellule du compte et une dérivation
  de date ; aucun autre comportement.

### Note de version (pour le CHANGELOG, à la release)

**Ajouté** — La même « i » suit le compte d'une ligne dans le formulaire d'écriture, la vue d'une écriture, le
formulaire de facture et celui de facture fournisseur ; depuis un formulaire, ses liens s'ouvrent dans un nouvel onglet, la saisie reste.

## Change Log

- 2026-12-03 — Revue de code terminée avec la 74-4a (P1 à P5, détail dans sa fiche) ; gates finaux verts ; statut `done`.

- 2026-12-03 — Revue de code P1 (avec la 74-4a, entrée détaillée dans sa fiche) : tests de la facture fournisseur et
  de la vue d'une écriture rendus capables de rougir (A4), enveloppe `flex` dans `InvoiceForm` (E6), *Tab* hors de la
  bulle (E1), arrêt de *Tab* déclaré (D4 ter, E7) ; mutations des quatre sites jouées, toutes rouges.

- 2026-12-03 — Développement avec la 74-4a, gates verts ; statut `review`.
- 2026-12-03 — Validation P4 (avec la 74-4a) : 0/0/0/4, boucle terminée.
- 2026-12-03 — Validation P3 (avec la 74-4a) : date omise (L3), clic à côté (M2), facture fournisseur (L5).
- 2026-12-03 — Validation P2 (avec la 74-4a) : L8 (inventaire de la garde), L9 (années).
- 2026-12-03 — Validation P1 (avec la 74-4a) : facture fournisseur ajoutée (M7, C-744-19), mode édition nommé (L9).
- 2026-12-03 — Fiche créée (`ready-for-dev`), sœur de la 74-4a.

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (contexte de la fiche), 2026-12-03.

### Debug Log References

Ceux de la 74-4a (`kesh-gate-logs/epic-74/74-4/`).

### Completion Notes List

- Sites : `JournalEntryForm.svelte` (création et édition), `routes/(app)/journal-entries/[id]/+page.svelte`,
  `InvoiceForm.svelte` (compte effectif, fonction `effectiveRevenueAccountId`), `SupplierInvoiceForm.svelte` (compte de
  charge, la cellule de la grille devient un conteneur `flex`).
- Tests Vitest : `JournalEntryForm.account-info.test.ts` (création, date saisie puis effacée → paramètre omis, nouvel
  onglet, saisie intacte ; édition, date de l'écriture relue — dans ce fichier plutôt que dans
  `JournalEntryForm.edit.test.ts`, pour ne pas ajouter les simulations d'authentification et de lecture à ce dernier) ;
  `journal-entry-page.test.ts` (AC-2) ; `InvoiceForm.account-info.test.ts` (AC-3) ;
  `SupplierInvoiceForm.account-info.test.ts` (AC-3 bis).
- E2E : `account-info.spec.ts`, second test (AC-4) : nouvel onglet sur le grand livre, saisie intacte, clic dans le
  libellé — champ que la bulle ne couvre pas — qui ferme la bulle et garde la frappe, écriture enregistrée.
- Manuel : le paragraphe de la 74-4a nomme les saisies (écriture, fiche, facture, facture fournisseur) et le nouvel
  onglet.
- Capture : `74-4-saisie-ouverte.png`.
- Gates : ceux de la 74-4a (même commit de code).

### File List

- `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte`, `JournalEntryForm.account-info.test.ts` (neuf)
- `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`, `journal-entry-page.test.ts`
- `frontend/src/lib/components/invoices/InvoiceForm.svelte`, `InvoiceForm.account-info.test.ts` (neuf)
- `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte`, `SupplierInvoiceForm.account-info.test.ts`
  (neuf)
