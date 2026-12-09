# Story 74-4a : la bulle d'information d'un compte — ses données, et les Rapports

Status: done

Epic : `_bmad-output/planning-artifacts/epic-74-nos-defauts.md`, § *74-4 — Bulle d'information « i » sur un compte*.
Branche `story/74-4-bulle-compte`, partie de `epic/74-nos-defauts` à `e25cc1fcd` (74-1, 74-3 et 74-5 fusionnées).
Issue : **#1852** (`enhancement`). Les commits
disent « 74-4a ».

**Proposition du contributeur, soumise au mainteneur** : la story est développée jusqu'au statut `review` ; la boucle de
revue de code n'est lancée qu'avec son accord (fichier d'epic, § *Gates*).

## Découpage de la 74-4 (règle de splitting préventif)

La 74-4 touchait, d'un bloc, **neuf** modules de premier niveau : `kesh-report`, `kesh-api`, `kesh-i18n`,
`frontend/src/lib/features/reports`, `frontend/src/lib/shared/navigation`, `frontend/src/lib/features/journal-entries`,
`frontend/src/lib/components/invoices`, `frontend/src/lib/features/supplier-invoices`,
`frontend/src/routes/(app)/journal-entries`. Plus de cinq : découpée avant la
fiche (`CLAUDE.md` § *Règle de splitting préventif*), sur le motif « pattern, puis rollout » :

| Fiche | Objet | Modules |
|---|---|---|
| **74-4a** (celle-ci) | la lecture serveur, le composant `AccountInfo`, les Rapports (`AccountLink` des vues, `LedgerIconLink`) | `kesh-report`, `kesh-api`, `kesh-i18n`, `features/reports`, `shared/navigation` (une propriété d'`EntryLink`) — **cinq** |
| **74-4b** | la bulle dans les saisies : formulaire d'écriture (création et édition), vue d'une écriture, formulaires de facture et de facture fournisseur | `features/journal-entries`, `components/invoices`, `features/supplier-invoices`, `routes/(app)/journal-entries` — **quatre**, pose mécanique du composant |

Les deux fiches vivent dans la même branche, l'une après l'autre ; la 74-4b dépend de la 74-4a. Le plafond de l'epic
(six stories) n'est pas dépassé : une story découpée n'en ajoute pas (précédents 36-3b, 35-8a1). Choix C-744-1.

## Story

En tant que comptable qui lit un rapport,
je veux, à côté du numéro d'un compte, une petite icône « i » qui ouvre une bulle avec le nom du compte, son solde
d'ouverture de l'exercice, son solde à la date du rapport, ses cinq derniers mouvements et un lien vers son grand livre,
afin de voir de quoi le compte est fait sans quitter la page ni perdre ma place.

## Vérification préalable (relevé au code de `e25cc1fcd`)

| Point | Ligne lue | Constat |
|---|---|---|
| Lien de compte des Rapports | `frontend/src/lib/features/reports/AccountLink.svelte:92-96` | `title` natif « Voir le détail dans le grand livre » ou « Voir cette écriture… » ; seul site de `ledgerHref` des vues (garde DRY, en-tête `:2-5`) |
| Icône « Grand livre » d'un champ | `LedgerIconLink.svelte:20-29,40-55` | `accountId`, `testId`, et `from`/`to` **ou** `at` (`LinkPeriodAt`) ; rien sans compte |
| Lien d'écriture | `frontend/src/lib/shared/navigation/EntryLink.svelte:28-43` | sans `title` (D9 de l'Epic 56) ; aucune propriété `target` |
| Grand livre JSON | `crates/kesh-api/src/routes/reports.rs:374-386` (`get_general_ledger`) → `services/rapports.rs:946-979` | **trace chaque consultation** (`Rapport::afficher`, `:563-566`, `tracer` → audit) |
| Lecture sans trace (précédent) | `services/rapports.rs:1108-1130` (`EXIGENCE_SYNTHESE_ACCUEIL`, `synthese_accueil`), `routes/reports.rs:350-364` (`homepage_summary`, sans préfixe `get_`) | « une trace par visite noierait le journal » (C-e332-11) |
| Garde des handlers de rapport | `crates/kesh-api/tests/services_motif.rs:2873-2896` | les handlers `get_…` et `export_…` de `routes/reports.rs` : **neuf** de chaque ; un handler sans ces préfixes n'y entre pas |
| Ouverture d'un compte | `crates/kesh-report/src/general_ledger.rs:415-466` (`opening_balance`), règle `opening_from` | bilan : cumul depuis l'origine ; résultat : depuis le début de l'exercice |
| Lignes d'un compte | `general_ledger.rs:506-517` (`LIGNES_DU_COMPTE`, `ORDRE_DES_LIGNES`), `:556-584` (`fetch_lines`, `LIMIT ? OFFSET ?`), `:616-680` (`fetch_totals`, `COUNT(*)`) | lecture par page bon marché ; tout est privé au module |
| Exercice en cours à une date | `general_ledger.rs:384-404` (`fiscal_year_current_at`) | le dernier exercice commencé au plus tard ce jour-là |
| Droits des rapports | `services/rapports.rs:139-171` | affichage : `Role::Consultation` (tous les rôles) ; portée MCP `BooksRead` |
| Popover | `bits-ui` 2.16.5 (`frontend/package.json`) : `Popover.Trigger` rend `type="button"`, `aria-expanded`, `aria-haspopup="dialog"` ; `Popover.Content` : piège du focus, Échap, retour du focus au déclencheur | aucun composant `popover` dans `components/ui/` ; aucune dépendance neuve ; ce sont les défauts de la bibliothèque, écartés en D7 et C-744-23 (bouton natif sans `Popover.Trigger`, `trapFocus={false}`) |

**Conséquence** : le grand livre a les chiffres, mais une bulle qui l'appellerait écrirait **une trace d'audit à chaque
ouverture**, et il faudrait **deux** requêtes (le nombre de lignes d'abord, puis la dernière page ; au-delà de la
première page, le générateur relit toutes les lignes sautées pour le solde progressif, `general_ledger.rs:965-971`).
D'où une lecture additive, sans trace (D1).

## Décisions

- **D1 — Une lecture additive, sans trace, une requête par ouverture** : `GET /api/v1/accounts/{id}/summary?date=AAAA-MM-JJ`.
  Lecture seule, aucune migration. Elle ne trace pas, sur le précédent de la synthèse de l'accueil : une trace par
  bulle ouverte noierait le journal d'audit. Le grand livre (ouvert depuis la bulle) trace comme avant. (C-744-2)
- **D2 — La période** : l'exercice **en cours à la date** (`fiscal_year_current_at` : le dernier commencé au plus tard
  ce jour-là, que la date soit dans ses bornes ou après) ; la période va de son premier jour à la date. Sans exercice
  commencé à cette date, la période commence à la date elle-même et `fiscalYear` est `null`. `date` absente : la date du
  jour à Zurich (`Lecture::aujourd_hui`). (C-744-3)
- **D3 — Les chiffres** : `opening` est le solde d'ouverture au premier jour de la période, par la règle du grand livre
  (`opening_balance`) ; `balance` = `opening` + mouvements de la période, signés du côté naturel du compte (`signed`).
  `amount` d'un mouvement : `signed(type, débit, crédit)`, du même signe que le solde qu'il augmente. `balanceSide` :
  le côté naturel du compte (`debit` pour actif et charge, `credit` pour passif et produit, `is_debit_natured`), comme
  la section du grand livre. Compte en devise :
  `currency`, `openingCurrency`, `balanceCurrency` en plus (même règle sur les montants en devise) ; les mouvements
  restent en CHF. (C-744-4)
- **D4 — Les cinq derniers mouvements** : les lignes du compte sur la période, dans l'ordre du grand livre
  (`ORDRE_DES_LIGNES`), les **cinq dernières**, rendues **de la plus récente à la plus ancienne** ; `movementCount`
  dit le total. Une ligne = un mouvement (une écriture qui touche deux fois le compte paraît deux fois, comme au grand
  livre). (C-744-5)
- **D5 — Code dans `kesh-report`** : un module neuf `account_summary.rs` ; les aides privées du grand livre qu'il emploie
  (`select_accounts`, `fiscal_year_current_at`, `opening_balance`, `fetch_totals`, `fetch_lines`, `RawLine`,
  `RawAccount`, `Exercice`) passent `pub(crate)`, sans changer de corps. Aucune requête recopiée. (C-744-6)
- **D6 — Droits** : exigence `EXIGENCE_RESUME_COMPTE` = `Role::Consultation`, **jamais servie au MCP** (comme la synthèse
  de l'accueil) ; clés d'API `read` admises (méthode `GET`). Tous les rôles lisent les rapports : **tous** voient la
  « i ». Compte d'une autre société ou inconnu : `404 NOT_FOUND`. (C-744-7)
- **D7 — Le composant** : `frontend/src/lib/features/reports/AccountInfo.svelte`, sur `bits-ui` `Popover` (aucune
  dépendance neuve) : un bouton « i » (`Info` de `@lucide/svelte`, cible 24 × 24 px comme `LedgerIconLink`) ; **aucune
  requête avant l'ouverture**, **une** à chaque ouverture (pas de cache : les chiffres d'une saisie qui vient d'être
  enregistrée doivent paraître) ; une réponse arrivée après fermeture, ou pour une ouverture précédente, est ignorée.
  Survol : le `title` natif du bouton est **le nom du compte seul** quand la page le connaît ; sinon le libellé générique
  « Informations sur le compte ». Nom accessible : « Informations sur le compte {numéro} » (ou générique sans numéro).
  **Montage paresseux** : jusqu'à la première ouverture, la « i » n'est qu'un `<button type="button">` natif (il tient
  lui-même `aria-haspopup="dialog"`, `aria-expanded`, et `aria-controls` seulement ouverte) ; le `Popover` de `bits-ui` n'est monté qu'à la
  première ouverture, ancré sur ce bouton (`customAnchor`), dans un `Popover.Portal` (la bulle n'hérite ni du
  `font-mono` ni du `text-right` des cellules, ni du `<header>` du grand livre) ; un second clic sur la « i » la ferme.
  **Bulle non modale** (`trapFocus={false}`) : *Échap* ou un lien la ferment et rendent le focus à la « i »
  (`onCloseAutoFocus`) ; un **clic à côté** la ferme **sans reprendre le focus** — dans une saisie, le champ cliqué le
  garde et la frappe suivante y tombe ; *Tab* après le dernier lien de la bulle la ferme et passe au champ qui suit la « i », *Maj+Tab* avant le premier la ferme et rend le focus à la « i » (revue P1, E1 : la bulle vit en fin de `<body>`, le focus partait sinon en fin de document). Mécanisme : `onCloseAutoFocus` ne
  connaît pas la cause de la fermeture ; un indicateur posé par `onInteractOutside` (sauf pour un clic sur la « i »
  elle-même, exclu par `preventDefault`) la lui donne, remis à zéro à chaque fermeture ; le `button.focus()` explicite
  couvre aussi les navigateurs où un clic ne focalise pas un bouton. Comportements voulus de la non-modalité : (a) un
  focus sorti par *Tab* ferme la bulle (revue P1, E1) ; (b) *Échap*, écouté au document, ferme la bulle même tapé dans un autre
  champ, et rend alors le focus à la « i » ; (c) à l'ouverture, le focus va au premier lien de la bulle, ou à la bulle elle-même tant que la lecture n'est pas revenue (revue P1, A15). Un journal de milliers de
  lignes ne porte ainsi que des boutons natifs.
  Clavier : *Entrée* et *Espace* ouvrent (bouton natif), *Échap* ferme et rend le focus au bouton. `bits-ui` ne pose ni rôle ni nom sur le contenu d'un `Popover`
  (`popover.svelte.js` : `id`, `tabindex`, `data-state` seulement) : le composant les pose lui-même, `role="dialog"` et
  `aria-labelledby` vers le nom du compte (ou, tant qu'il n'est pas lu, vers un titre générique) ; le chargement et
  l'erreur s'annoncent dans une région `role="status"` toujours présente. `Popover.Root` et contenu sont montés à la
  première ouverture ; avant, un `<button>` natif seul par ligne. (C-744-8, C-744-20)
- **D8 — Contenu de la bulle** : en tête, le **nom** (le numéro n'y est pas répété) ; puis « Solde d'ouverture de
  l'exercice {nom} » (ou « Solde d'ouverture au {date} » sans exercice), « Solde au {date} », la ligne en devise s'il y a
  lieu ; « Derniers mouvements » : date, libellé (lien vers l'écriture, `EntryLink`, sans `title` — D9 de l'Epic 56),
  montant — le texte du lien est le libellé de l'écriture, `#{numéro}` en repli défensif (la colonne est
  `NOT NULL` avec un `CHECK` de non-vacuité : le cas ne se produit pas), tronqué à la largeur de la bulle
  (`truncate`) ; `entryNumber` et `fiscalYearName` servent l'API (le numéro n'est unique que par exercice) ; « Aucun
  mouvement sur l'exercice jusqu'au {date}. » s'il n'y en a pas (sans exercice : « Aucun mouvement
  jusqu'au {date}. ») ; enfin « Ouvrir le grand livre »
  (`AccountLink`, période de la bulle : du premier jour de la période à la date). Un clic sur un lien ferme la bulle.
  « Solde actuel » de la demande se lit **solde à la date du contexte** (fin de la période du rapport, date d'une
  saisie, sinon le jour) : sur un compte de résultat dans un rapport d'une sous-période, la bulle montre le cumul de
  l'exercice jusqu'à cette date, non le chiffre de la ligne ; le libellé « Solde au {date} » le dit. (C-744-9, C-744-17)
- **D9 — Une saisie n'est jamais perdue** : la bulle ne navigue pas ; seuls ses liens le font. Propriété `newTab` du
  composant : ses liens s'ouvrent alors dans un **nouvel onglet** (`target="_blank" rel="noopener"`, mention lue par
  les lecteurs d'écran « (s'ouvre dans un nouvel onglet) », clé `common-link-new-tab` rendue en `sr-only` par
  `AccountLink` et `EntryLink` eux-mêmes : `EntryLink` vit hors de `features/`, d'où l'espace `common-*`). Elle sert aux formulaires de saisie (74-4b), où la garde des
  modifications non enregistrées (D12 de l'Epic 56) n'est pas posée. Pour cela, `AccountLink` et `EntryLink` reçoivent
  une propriété facultative `newTab` (défaut faux : rendu inchangé). Sur une page gardée (réglages), le lien de la bulle
  passe par la garde, comme tout lien. Le clic sur un lien ferme la bulle, `newTab` compris : `EntryLink` a déjà une
  propriété `onclick`, `AccountLink` en reçoit une (facultative, rendu inchangé sans elle). (C-744-10)
- **D9 bis — Dialogues** (C-744-21) : aucun site couvert n'est dans un dialogue ; les sites en dialogue (fenêtres de la
  réconciliation, règlement d'une facture) sont hors de la story (D11), une bulle dans un `Dialog` de `bits-ui`
  (piège de focus imbriqué) restant à éprouver avec eux.
- **D10 — Les sites de la 74-4a** : les `AccountLink` de **compte** des vues des Rapports — balance des comptes (1),
  compte de résultat (2), bilan (3), lignes groupées (1), journaux (1), titre d'une section du grand livre (1) —, date =
  fin de la période du rapport, nom = celui de la ligne ; et **`LedgerIconLink`**, qui pose la « i » à droite de son
  icône : ses **onze** sites en héritent sans être touchés (réglages de facturation ×3, devises ×3, liste des écritures
  ×2 — un seul rendu à la fois —, postes ouverts, dépenses par compte analytique ×2). Date de `LedgerIconLink` : `to`
  pour `from`/`to`, `date` pour `at: { date }`, celle du jour sinon. **Écart déclaré** : `LedgerIconLink` ne connaît
  pas le nom du compte et ses sites ne sont pas touchés : le survol y donne le libellé générique « Informations sur le
  compte », non le nom ; le nom est lu dans la bulle ouverte (le champ voisin l'affiche déjà). De même le nom
  accessible y est générique (« Informations sur le compte », sans numéro) : trois « i » d'une même page de réglages
  portent le même nom (revue P1, A12). (C-744-11)
- **D10 bis — Date d'une saisie** (C-744-22) : le filtre vit dans le composant ; une date illisible ou hors des années
  1000 à 9999 (saisie partielle, « 0002-03-04 ») n'est pas envoyée — le paramètre `date` est **omis** — le serveur la refuserait (`borner`) — : la bulle prend alors le jour.
- **D11 — Sites non couverts, listés** (une issue est demandée pour ceux qui ne vont pas à la 74-4b). Inventaire par
  « compte affiché ou saisi », non par composant (`grep -rln "a\.number} \|\.number} {\|acc\.number}\|account\.number}"
  --include=*.svelte frontend/src`, plus les trois composants) : contreparties du
  grand livre (`GeneralLedgerView.svelte:564`, liste de numéros dans une cellule) ; rapport TVA (`VatReportView.svelte:150`) ;
  note de compte miroir (`MirrorOfNote.svelte:43`, dans une phrase) ; `AccountLink` hors des Rapports (comptes
  bancaires, avoir, facture, plan comptable, réconciliation, règles, lettrage, accueil, contrôles de clôture,
  réévaluation) ; les autres champs `AccountAutocomplete` (fiche produit, assistants TVA et conversion, trois fenêtres
  de la réconciliation) ; les `<select>` et listes de comptes : règlement d'une facture client
  (`SettleInvoiceDialog.svelte`), règle d'affectation (`RuleFormModal.svelte`), lien comptable d'un compte bancaire
  (`BankAccountJournalLinkForm.svelte`), comptes de change d'un compte en devise (`AccountCurrencyFields.svelte`),
  compte miroir (`AccountMirrorField.svelte`), compte de paiement d'une facture fournisseur
  (`supplier-invoices/[id]/+page.svelte`), page PayPal, filtre de compte des Rapports (`reports/+page.svelte`), groupes
  du plan comptable, soldes de départ, accueil, assistant d'installation. La **saisie d'une facture fournisseur**
  (`SupplierInvoiceForm.svelte`, compte de charge d'une ligne) va à la 74-4b. (C-744-12)
- **D12 — Pas de ligne au `CHANGELOG.md`** : *Note de version* ci-dessous (règle des fichiers communs).

## Contrat de la lecture

`GET /api/v1/accounts/{id}/summary` ; paramètre facultatif `date` (`AAAA-MM-JJ`, bornée comme les autres dates reçues,
`borner`) ; `200` :

```json
{
  "accountId": 12, "number": "1020", "name": "Banque", "accountType": "Asset", "active": true,
  "date": "2026-12-03",
  "fiscalYear": { "id": 3, "name": "2026", "startDate": "2026-01-01", "endDate": "2026-12-31" },
  "from": "2026-01-01",
  "balanceSide": "debit",
  "opening": "1000.0000",
  "balance": "1234.5000",
  "movementCount": 42,
  "lastMovements": [
    { "lineId": 901, "entryId": 77, "entryDate": "2026-11-30", "entryNumber": 41, "fiscalYearName": "2026",
      "description": "Loyer", "debit": "0.0000", "credit": "800.0000", "amount": "-800.0000" }
  ]
}
```

Compte en devise : `currency`, `openingCurrency`, `balanceCurrency` en plus (omis sinon). Montants en chaînes
décimales, comme les rapports. Erreurs : date illisible → `400`, corps texte (rejet de la requête par Axum, comme les
autres rapports : `crates/kesh-api/tests/reports_e2e.rs:890`) ; date hors plage (année < 1000 ou > 9999) →
`400 VALIDATION_ERROR` (`borner_opt`) ; `401` ; `404 NOT_FOUND`.

## Acceptance Criteria

Chaque critère nomme la mutation qui doit le faire rougir ; le Dev Agent Record dit, pour chacune, qu'elle a été jouée
et le test rouge relevé (ou pourquoi elle ne l'est pas).

### Serveur

1. **AC-1 — La période et les soldes.** Test d'intégration (fichier neuf `crates/kesh-api/tests/account_summary_e2e.rs`,
   montage en dépôts) : deux exercices **décalés** (2025-04-01 → 2026-03-31, 2026-04-01 → 2027-03-31), un compte de
   bilan et un compte de produits mouvementés sur les deux (une vente le 2025-06-01, donc entre le début du premier
   exercice et le 1er janvier ; une le 2026-02-15, entre le 1er janvier et le début du second exercice ; puis le
   2026-05-01), dont **une écriture datée exactement du 2026-06-30** et une
   du 2026-07-01 ; `date=2026-06-30` : `fiscalYear` le second, `from` = `2026-04-01`, `opening` du compte de bilan =
   cumul du premier exercice, celui du compte de produits = 0 ; `balance` = `opening` + mouvements du 1er avril au
   30 juin, **écriture du 30 juin comprise** (dans `balance`, `movementCount` et `lastMovements`), celle du 1er juillet
   exclue. Cas des soldes de départ : une OD datée du premier jour du **premier** exercice → `opening` = 0, l'écriture
   est un mouvement (limite C-744-18, tenue). *Mutations* : `from` pris au 1er janvier de l'année civile (le compte de
   produits ouvrirait à un montant non nul) → rouge ; borne `<=` de la date remplacée par `<` → rouge (l'écriture du
   30 juin manque).
2. **AC-2 — Les cinq derniers.** Sept lignes sur la période : `lastMovements` en rend cinq, la plus récente d'abord,
   les deux plus anciennes absentes ; `movementCount` = 7 ; deux lignes de même date suivent l'ordre du grand livre
   (numéro d'écriture). Trois lignes seulement : les trois, décalage borné à `max(0, n − 5)`. `amount` : signe du côté
   naturel — un crédit sur un compte d'actif est négatif, un crédit sur un compte de **produits** (lignes posées dans le
   même montage) est positif. *Mutations* :
   les cinq premières au lieu des cinq dernières → rouge ; ordre non renversé → rouge ; `amount` = débit − crédit sur un
   compte de produits → rouge.
3. **AC-3 — Date absente, date hors exercice.** Sans `date` : la date du jour de l'horloge de test, lue par
   `common::jour::aujourd_hui_test()` (motif de `homepage_summary_e2e.rs:236-240` ; la garde
   `crates/kesh-api/tests/date_du_jour_garde.rs` n'admet pas d'autre forme). `date`
   après la fin du dernier exercice : cet exercice, période jusqu'à la date. `date` avant tout exercice : `fiscalYear`
   `null`, `from` = `date`, aucun mouvement. *Mutation* : `fiscal_year_containing` au lieu de `fiscal_year_current_at`
   → le cas « après la fin » rougit.
4. **AC-4 — Compte en devise.** Un compte USD : `currency`, `openingCurrency`, `balanceCurrency` présents et justes ;
   absents pour un compte CHF (clé omise, non `null`).
5. **AC-5 — Droits, société, sans trace.** Consultation, Comptable, Administrateur : `200` ; clé d'API `read` : `200` ;
   compte d'une autre société : `404` ; identifiant inconnu : `404` ; `date=2026-13-01` : `400` ;
   `date=0999-12-31` : `400` et `error.code` = `VALIDATION_ERROR`. Aucune ligne neuve au
   journal d'audit après dix lectures (comparé au nombre avant). Test de service à côté de `synthese_accueil_motif`
   (`services_motif.rs`) : `EXIGENCE_RESUME_COMPTE.portee_mcp == None`, refus MCP quelle que soit la portée, lecture
   positive sur une `Lecture` **en lecture seule** (`lecture_seule`). `balanceSide` asserté (`debit` sur la banque,
   `credit` sur le compte de produits, AC-1).
   *Mutations* : `afficher()` (trace) ajoutée au service → rouge ; filtre `company_id` retiré de la lecture du compte →
   le `404` d'une autre société rougit.
6. **AC-6 — Gardes du dépôt.** Le tableau des services de `crates/kesh-api/src/services/mod.rs` reçoit sa ligne ;
   `crates/kesh-api/tests/dates_recues_garde.rs` reçoit l'entrée de classe B
   `("routes/reports.rs", "AccountSummaryQuery", "date", ClasseB)` (le `borner_opt(query.date, "date")` du handler en
   est la preuve, la garde la cherche au fichier) et `COMPTE_CHAMPS` passe de 74 à 75 ;
   `ac10_*` et les autres gardes de `services_motif.rs` passent sans exemption neuve (le handler n'appelle ni le pool ni
   `AppState` hors des poignées). `docs/api-external.md` : une sous-section neuve (contrat ci-dessus, « sans trace »,
   « jamais servi au MCP », période de D2, les cinq derniers de D4).

### Composant et Rapports

7. **AC-7 — Aucune requête avant l'ouverture, une par ouverture.** Vitest `AccountInfo.test.ts` (neuf), appel réseau
   simulé : monté, **aucun** appel ; ouvert, **un** appel `GET /api/v1/accounts/12/summary?date=2026-06-30` ; fermé puis
   rouvert, **un** de plus. Le bouton n'est pas un déclencheur `bits-ui` (`data-popover-trigger` absent) : montage
   paresseux de D7. Une réponse lente d'une première ouverture, arrivée après une seconde ouverture, n'écrase pas
   la seconde. Date illisible ou hors des années 1000 à 9999 : aucune date envoyée (D10 bis). *Mutations* : lecture
   lancée au montage → rouge ; garde de la réponse périmée retirée → rouge ; `Popover.Trigger` rendu d'office → rouge.
8. **AC-8 — Contenu.** Ouvert : le nom (et non le numéro) en tête ; « Solde d'ouverture de l'exercice 2026 » et
   « Solde au 30.06.2026 » avec les montants formatés (`formatReportAmount`) ; les cinq mouvements (date suisse, libellé
   lien vers `/journal-entries/{entryId}`, montant) ; « Ouvrir le grand livre » vers
   `ledgerHref(id, from, date)` ; liste vide : « Aucun mouvement sur l'exercice jusqu'au 30.06.2026. » ; erreur : le
   message d'échec, la bulle reste ouverte. Sans exercice : « Solde d'ouverture au {date} » et, liste vide,
   « Aucun mouvement jusqu'au {date}. ». Compte en devise : la ligne
   en devise (`formatCurrencyAmount`). *Mutations* : numéro rendu en tête → rouge ; liste non renversée côté écran (si
   le composant retrie) — sans objet si l'ordre du serveur est rendu tel quel, à dire au Dev Agent Record.
9. **AC-9 — Accessibilité.** Le bouton porte `aria-label` « Informations sur le compte 1020 », `aria-expanded`
   (`false` puis `true`), `aria-haspopup` ; le contenu ouvert porte `role="dialog"` et `aria-labelledby` vers le nom ;
   la région `role="status"` porte le chargement puis l'erreur ; *Échap* ferme et rend le focus au bouton ; le `title`
   est le nom seul (« Banque »), le libellé générique sans nom ; bulle ouverte, un clic dans un champ extérieur la ferme
   et le focus **reste** dans ce champ. *Mutations* : `button.focus()` sans condition → rouge ; `trapFocus` par défaut
   → rouge (en jsdom, le `pointerdown` du clic à côté porte des coordonnées non nulles — `isClickTrulyOutside` compare
   au rectangle nul du contenu — et le test attend le délai de 10 ms de `bits-ui`) ; `title` « 1020 — Banque » → rouge ;
   `aria-label` sans numéro → rouge ; `role` retiré → rouge.
10. **AC-10 — `newTab`.** Avec `newTab`, les liens de la bulle (mouvements et grand livre) portent `target="_blank"` et
    `rel="noopener"` et la mention lue par les lecteurs d'écran ; sans, aucun des deux attributs. `AccountLink.test.ts`
    et `EntryLink.test.ts` : la propriété ajoute les attributs, son absence ne change rien au rendu existant.
    *Mutation* : `newTab` ignoré par `EntryLink` → rouge.
11. **AC-11 — Les sites des Rapports.** Tests des vues existants étendus (un par vue suffit) : chaque ligne de compte de
    la balance, du compte de résultat, du bilan (par section et par groupes), du journal et le titre d'une section du
    grand livre portent une « i » (`data-testid="account-info-{numéro}"` ou équivalent stable), dont le `title` est le nom
    de la ligne et dont l'ouverture demande `date` = fin de la période du rapport. `LedgerIconLink.test.ts` : la « i »
    suit l'icône quand un compte est donné, rien sinon ; `from`/`to` → `date=to` ; `at: { date }` → cette date ;
    `at: { today: true }` → date du jour ; `title` générique (écart de D10). *Mutations* : date = début de la période → rouge ; « i » rendue sans compte
    dans `LedgerIconLink` → rouge.
12. **AC-12 — i18n.** Clés neuves `reports-account-info-*` (et `common-link-new-tab`, employée par `EntryLink` hors de
    `features/`) dans les **quatre** locales (`fr-CH`, `de-CH`, `it-CH`,
    `en-CH`), à variables Fluent (aucune concaténation) ; `lint-i18n-ownership` vert (clés `reports-*` employées dans
    `features/reports` seulement) ; `sitesTotal` de `i18n-keys.test.ts` **recompté par la garde** (valeur relevée au
    Dev Agent Record, non incrémentée de tête) ; `i18n-un-repli-par-cle.test.ts`, `parity_between_locales` et
    `textes_coherents.rs` verts.
13. **AC-13 — E2E.** Spec neuve `frontend/tests/e2e/account-info.spec.ts` : sur la balance des comptes d'un exercice
    seedé, le bouton « i » d'un compte mouvementé s'ouvre au clic, montre le nom, les deux soldes, au moins un mouvement
    et « Ouvrir le grand livre » ; *Échap* ferme, le focus revient au bouton ; *Entrée* le rouvre ; le lien du grand
    livre ouvre le grand livre du compte. Aucune requête `…/summary` avant le premier clic (`page.on('request')`).
    Sélecteurs par `data-testid` et rôles, pas de libellé traduit (garde KF-043).
14. **AC-14 — Manuel FR.** `docs/manual/fr/user-manual.tex`, après le paragraphe « Les liens de compte et le bouton
    *Retour* » : un paragraphe « La bulle d'information d'un compte » (où paraît la « i », ce que montre la bulle, la
    période, « solde à la date », *Échap*, le survol qui donne le nom, les liens, l'absence de trace, la limite du
    premier exercice de C-744-18) ; le PDF n'est pas commité (règle des
    fichiers communs). Le `.tex` compile (`latexmk` jouée, sortie au Dev Agent Record, PDF non commité).
15. **AC-15 — Recette visuelle.** Captures, thème clair, base de démonstration : bulle fermée (la « i » dans la balance),
    bulle ouverte sur un rapport ; rangées hors dépôt (`kesh-gate-logs/epic-74/74-4/captures/`). Coût : temps de rendu du
    rapport des journaux de la démonstration avant et après la story, relevé au Dev Agent Record.

## Tasks / Subtasks

- [x] T0 — Relire les lignes du tableau de vérification à la tête de la branche ; écart → Change Log.
- [x] T1 — Tests d'abord : `account_summary_e2e.rs` (AC-1 à AC-5), test de service (AC-5), Vitest `AccountInfo.test.ts`,
  extensions `AccountLink.test.ts`, `EntryLink.test.ts`, `LedgerIconLink.test.ts`, tests des vues (AC-7 à AC-11) ; les
  voir rouges.
- [x] T2 — `kesh-report` : `account_summary.rs`, aides `pub(crate)`, export dans `lib.rs` (D3 à D5).
- [x] T3 — `kesh-api` : service `resume_compte` et `EXIGENCE_RESUME_COMPTE` (`services/rapports.rs`), handler
  `account_summary` (`routes/reports.rs`, sans préfixe `get_`), route dans le bloc des lectures tous rôles de `lib.rs`,
  ligne du tableau de `services/mod.rs`, entrée de `dates_recues_garde.rs` et `COMPTE_CHAMPS` (D1, D2, D6, AC-6).
- [x] T4 — Frontend : types et `getAccountSummary` (`reports.types.ts`, `reports.api.ts`), `AccountInfo.svelte`,
  `newTab` d'`AccountLink` et d'`EntryLink`, sites des vues et `LedgerIconLink` (D7 à D10).
- [x] T5 — i18n quatre locales ; `sitesTotal` recompté.
- [x] T6 — `docs/api-external.md` ; manuel FR (`.tex` seulement).
- [x] T7 — E2E `account-info.spec.ts` ; captures.
- [x] T8 — Gates (ci-dessous) ; Dev Agent Record ; statut `review`.

## Dev Notes

### Ce qui ne change pas

- Le grand livre, ses exports, sa trace ; le `title` d'`AccountLink` (« Voir le détail dans le grand livre ») ; le rendu
  d'`EntryLink` et d'`AccountLink` sans `newTab`.
- Aucune migration (91 + celles des epics depuis : non recomptées ici, aucune ajoutée).
- Aucun outil MCP.

### Coût

Six requêtes SQL courtes par ouverture (compte, exercice ×2, ouverture, totaux, cinq lignes) ; aucune au montage d'une
page. Par ligne d'un rapport, un `<button>` natif seulement (montage paresseux, D7) : le coût d'un journal de milliers
de lignes est celui d'autant de boutons.

### Limites assumées

- **Lecture non transactionnelle** : le compte des lignes puis la page `OFFSET n − 5` sont deux requêtes ; une écriture
  passée entre les deux décale la fenêtre d'une ligne (la bulle suivante est juste). Sans conséquence sur les soldes.
- **Premier exercice tenu dans Kesh** : les soldes de départ sont une écriture OD datée du premier jour de l'exercice
  (`crates/kesh-api/src/routes/opening_balances.rs:6-7`) ; l'ouverture ne somme que les écritures **antérieures** à ce
  jour (`opening_balance`, `entry_date < from`), si bien que la bulle y montre « Solde d'ouverture : 0.00 » et
  l'écriture de départ parmi les mouvements — comme le grand livre et la balance des comptes. Aucune marque ne
  distingue cette écriture d'une autre OD du même jour : un autre calcul serait une règle neuve, hors de la story. Dit
  au manuel (AC-14) et tenu par un cas de test (AC-1). (C-744-18)

- Un compte de **groupe** (non imputable, parent) n'a pas de lignes propres : sa bulle montre 0, comme son grand livre.
- Les mouvements sont en CHF même pour un compte en devise (le solde en devise est donné).
- `LedgerIconLink` avec `at: { fiscalYearId }` : date du jour (la fin de l'exercice n'est pas résolue pour la bulle).

### Gates (prompt de la story)

Ciblés pendant le travail. Au dernier commit de code : `cargo fmt --check`, `clippy -D warnings`, nextest sur le
workspace (base de gate du worktree remise à zéro), frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`),
E2E partiel : specs touchées, `account-links*`, `reports*`, `journal-entries*`.

### Note de version (pour le CHANGELOG, à la release)

**Ajouté** — Une icône « i » à côté du numéro d'un compte dans les Rapports, et à côté de l'icône « Grand livre » des
champs de compte, ouvre une bulle : nom du compte, solde d'ouverture de l'exercice, solde à la date du rapport, cinq
derniers mouvements (chacun ouvre son écriture) et « Ouvrir le grand livre ». API : `GET /api/v1/accounts/{id}/summary`
(lecture seule, sans trace, tous les rôles, non servie au MCP).

### Texte proposé pour l'issue (ouverte depuis : #1852)

> **Bulle d'information « i » sur un compte** (`enhancement`, P3). Partout où un compte s'affiche, une petite icône
> « i » ouvre sans quitter la page une bulle : nom du compte, solde d'ouverture de l'exercice, solde à la date du
> contexte, cinq derniers mouvements (liens vers les écritures), « Ouvrir le grand livre ». Survol : le nom seul.
> Remplace l'infobulle « numéro — nom » prévue au découpage de l'Epic 74. Stories 74-4a (données, Rapports) et 74-4b
> (saisies).

### Questions au mainteneur

Q-744-1 (nouvel onglet au lieu de la garde), Q-744-2 (premier exercice), Q-744-3 (lecture sans trace) : registre
`epic-74-choix-autonomes.md`, § *Questions au mainteneur (Story 74-4)*.

### References

- Fichier d'epic, § 74-4 ; registre `epic-74-choix-autonomes.md` (C-744-*).
- `epic-56-liens-de-compte.md` : D9 (liens d'écriture sans `title`), D12 (garde), D14 (icône d'un champ).
- `CLAUDE.md` § *Recette visuelle*, § *Test Locally First*, § *Travailler à plusieurs développeurs*.

## Change Log

- 2026-12-03 — **Reprise de l'epic** après la revue (`edae83849` : 74-1, 74-2 et 74-5 revues) ; conflits : `sprint-status.yaml`
  (les deux côtés : 74-4a/74-4b `done`, 74-5 `done`) et le commentaire de `sitesTotal` (les deux gardés ; valeur
  **4139** inchangée, confirmée par la garde). Gates ciblés : fmt, clippy du workspace verts
  (`revue/clippy-apres-fusion-final.log`) ; nextest `account_summary_e2e`, `reconciliation_compte_prestataire_e2e`,
  `reconciliation_versement_deja_passe_e2e`, `textes_coherents`, `services_motif`, `dates_recues_garde`, `kesh-i18n`,
  `kesh-db`, `kesh-report` sur dev4 : **2518/2518** (`revue/apres-fusion-final.log`) ; Vitest `shared`, `reports`,
  `reconciliation` et les quatre fichiers des saisies **104 fichiers, 1802 tests**, `lint-i18n-ownership` PASS
  (`revue/vitest-apres-fusion-final.log`).

- 2026-12-03 — **Revue de code P5** (ciblée sur `9f6992605`, une lentille, autre modèle que la P4,
  `74-4-review-prompt-p5-ciblee.md`) : **0/0/0/2**, rien au-dessus de LOW, aucune ligne de production touchée par le
  lot relu. **Boucle de revue de code terminée** : P1 complète 0/0/9/25 → P2 complète 0/0/1/13 → P3 ciblée 0/0/1/3
  → P4 ciblée 0/0/0/2 (LOW corrigés en un lot, test seul) → P5 ciblée 0/0/0/2 ; modèles alternés (P1 et P3 d'un
  modèle, P2 et P4 d'un autre, P5 du premier ; aucune passe complète au petit modèle). LOW de la P5 laissés : T1 (le
  commentaire de la mutation M20 dit « le focus va au champ désactivé », alors que jsdom le refuse et que le repli le
  rend à la « i » : le test rougit pour la bonne raison, le commentaire est inexact) ; T2 (`render` hors du `try` de
  l'aide de test : seulement des échecs en cascade après un premier échec). Statut `done`.
- 2026-12-03 — **Gates finaux** de la boucle : nextest du workspace sur dev4, base remise à zéro, profil `ci`, au
  commit `e0c174d13` (dernier changement Rust) : **7338 passés, 20 ignorés** (`revue/full-nextest-final.log`) ; frontend
  au commit `9f6992605` (dernier commit de code) : `check` 0 erreur (30 avertissements, préexistants),
  `lint-i18n-ownership` PASS, `test:unit` **378 fichiers, 6659 tests**, `build` vert (`revue/front-final/`) ; E2E
  partiel (les vingt specs de `e2e-specs.txt`) au même commit : **137 passés, 6 ignorés, 0 échec**
  (`revue/e2e-partiel-final/`).

- 2026-12-03 — **Revue de code P4** (ciblée sur `5adbc7896`, une lentille, autre modèle que la P3,
  `74-4-review-prompt-p4-ciblee.md`) : **0/0/0/2**, rien au-dessus de LOW. LOW corrigés en un lot (`9f6992605`, test
  seul, refs #1852) : T1 (le test du `fieldset` désactivé scindé ; mutation M23 — retour à `fieldset[disabled]` — rouge
  sur le test du lien, M20 rouge sur celui du champ : `revue/mut-front-p4.out`) ; T2 (l'aide `tabHorsDeLaBulle`
  démonte et nettoie dans un `finally`). Vitest `AccountInfo.test.ts` **18/18** (`revue/vitest-cible-p4.log`). Passe
  ciblée P5 sur ce lot.

- 2026-12-03 — **Revue de code P3** (ciblée sur `e0c174d13`, une lentille, autre modèle que la P2,
  `74-4-review-prompt-p3-ciblee.md`) : **0/0/1/3**. Remédié (`5adbc7896`, refs #1852) :
  - MEDIUM T1 : le correctif B1/E1 de la P2 n'avait aucun test capable de rougir (le champ `hidden` du test était
    déjà écarté avant lui ; la mutation M19 retirait aussi `[hidden]`). Trois tests Vitest neufs — champ d'un
    `fieldset` désactivé sauté (et son lien gardé), élément que `checkVisibility` dit invisible sauté, cible qui refuse
    le focus → la « i » — et trois mutations rouges (M20 `:disabled` retiré, M21 `checkVisibility` retiré, M22 repli
    retiré : `revue/mut-front-p3.out`). Le « test avec un champ masqué » de l'entrée P2 ne couvrait que le filtre
    `[hidden]` d'avant : précisé ici.
  - LOW corrigés : T2 (`:disabled` au lieu de `fieldset[disabled]` : les liens d'un `fieldset` désactivé restent
    tabulables) ; T3 (repli par `contains`, une cible qui délègue son focus à un enfant n'est pas reprise) ; T4
    (caractères manquants du manuel : cinq fois ✓).
  - Gates ciblés : Vitest `AccountInfo.test.ts` **17/17** (`revue/vitest-cible-p3.log`). Aucun fichier Rust touché.

- 2026-12-03 — **Revue de code P2** (complète, trois lentilles, autre modèle, `74-4-review-prompt-p2.md`) :
  **0/0/1/13** bruts (B 0/0/0/4, E 0/0/0/3, A 0/0/1/6 ; B1 et E1 convergents). Remédié (`e0c174d13`, refs #1852) :
  - MEDIUM A1 : l'E2E et le manuel modifiés par la P1 n'avaient pas tourné après elle. Rejoués : E2E
    `account-info.spec.ts` au commit `c04fd1314` (code de la P1) **2/2**, *Tab* hors de la bulle constaté dans Chromium
    (`revue/e2e-account-info-p1/`) ; `latexmk -xelatex` hors du dépôt **226 pages**, sans erreur (cinq avertissements
    « caractère manquant », tous ✓ U+2713, les mêmes qu'avant la story — annoté à la P3, T4 ; PDF non commité ;
    `revue/latexmk-p2.log`). La phrase du Change Log P1
    « Vitest et E2E » valait pour le code, l'E2E n'ayant tourné qu'ensuite : précisé ici.
  - LOW corrigés : B1/E1 (*Tab* : cible visible seulement — `hidden`, `inert`, `fieldset` désactivé, `checkVisibility` —,
    « i » introuvable ou cible qui refuse le focus → la « i » ; test avec un champ masqué) ; B4 (quatre décimales
    assertées) ; A3 (mutation « numéro en tête » jouée, rouge, et « champ masqué non sauté », rouge :
    `revue/mut-front-p2.out`) ; A4 (exemple du contrat en quatre décimales, quatorze tests, AC-4 de la 74-4b, commentaire
    de `sitesTotal`) ; A5 (registre C-744-24) ; A6 (focus entrant dans la bulle asserté) ; E2 (manuel : le solde court
    depuis le début de l'exercice) ; E3 (= A4).
  - LOW laissés : B2 (JSDoc de `downloadReport` détaché avant la story, hors périmètre) ; B3 (`LedgerIconLink` sans
    `newTab` : pages de réglages gardées ; `testId` de repli jamais employé par un site) ; A2 (sites non couverts de
    D11 : issue proposée au rapport de la boucle) ; A7 (= A6 de la P1).
  - Gates ciblés : fmt vert ; nextest `account_summary_e2e` sur dev4 **7/7** (`revue/cible-p2.log`) ; Vitest
    `AccountInfo`, `i18n-keys` **25/25** (`revue/vitest-cible-p2.log`).

- 2026-12-03 — **Revue de code P1** (complète, trois lentilles B/E/A, `74-4-review-prompt-p1.md`) : **0/0/9/25** bruts
  (B 0/0/3/7, E 0/0/1/7, A 0/0/5/11 ; B1 et A1, B3 et A4 convergents : sept MEDIUM distincts). Remédié (`5fa15471e`, refs #1852) :
  - MEDIUM : B1/A1 (manuel : survol générique de l'icône d'un champ) ; B2 (montage paresseux mesuré par une enveloppe
    de `Popover.Root`, vingt « i », aucun `Root` avant l'ouverture) ; B3/A4 (facture fournisseur et vue d'une écriture :
    lecture réussie, `target` asserté) ; A2 (mutations Rust G — filtre de société retiré —, H — `fiscal_year_containing` —,
    I — borne `<` —, E rejouée : toutes rouges, `revue/mut-p1.out`) ; A3 (dix-sept mutations du frontend, toutes rouges,
    `revue/mut-front-p1.out`) ; A5 (une « i » testée par vue : compte de résultat, bilan, lignes groupées, journaux,
    grand livre ; mutation « date = début de la période » rouge dans chacune, `revue/mut-p1-vue-*.log`) ; E1 (*Tab* au
    bout de la bulle la ferme et passe au champ qui suit la « i », *Maj+Tab* au début rend la « i » ; Vitest et E2E).
  - LOW corrigés dans la story : B4 (JSDoc orphelin), B7/A8 (le sélecteur traduit dit dans l'en-tête de la spec), B8
    (`expect.poll`), B9 (vue d'une écriture : même onglet asserté), B10 (exercice relu absent = aucun exercice), A7 (nom
    asserté en E2E), A9 (chargement annoncé), A10 (guide : champs, quatre décimales, marque de version ; corps du `404`
    asserté, identique pour l'inconnu), A11 (manuel : date du contexte), A12 (nom accessible générique déclaré, D10),
    A15 (`getAccountSummary`, D7 (c)), A16 (écriture du 30 juin dans `lastMovements`), E2 (sans objet après E1), E3
    (manuel : compte miroir), E6 (enveloppe `flex` dans `InvoiceForm`), E7 (arrêt de *Tab* déclaré, 74-4b D4 ter).
  - LOW laissés, avec motif : A6 (coût non chronométré ; le montage paresseux est désormais **mesuré** par Vitest, ce
    qui borne le coût par ligne à un `<button>` natif) ; A13 (« exercice Exercice CI… », rédaction préexistante,
    hors périmètre) ; A14 (gates après la reprise de l'epic : rejoués en entier à la fin de la boucle) ; B5 (la « i »
    d'un `LedgerIconLink` reste quand l'icône est masquée : la bulle fonctionne, date du jour) ; B6 (réglages : pages
    gardées, D12 de l'Epic 56) ; E4 (coût de `OFFSET` : issue proposée) ; E5 (lecture non transactionnelle, limite
    déjà déclarée) ; E8 (brouillon de compte : la bulle suit le compte enregistré de la ligne).
  - Mutation « trace ajoutée » non jouée : structurellement impossible, le service reçoit une `Lecture` sans `Trace`.
  - Gates ciblés : fmt et clippy du workspace verts (`revue/clippy-p1.log`) ; nextest `account_summary_e2e`,
    `services_motif`, `dates_recues_garde`, `kesh-report` sur dev4, base remise à zéro : **378/378** (`revue/cible-p1.log`) ;
    Vitest ciblé (`reports`, `shared`, les quatre fichiers des saisies) **78 fichiers, 1136 tests** (`revue/vitest-cible-p1.log`).

- 2026-12-03 — Développement (`74d8e2a3e`, `dc6bc3eed`, `3ad023dde`), reprise de l'epic (`fd7b5f1fa`, 74-2 fusionnée),
  gates verts (Dev Agent Record) ; statut `review`. Pas de boucle de revue de code avant l'accord du mainteneur.
- 2026-12-03 — Validation P4 (ciblée sur `1e7865cc0`) : 0/0/0/4. **Boucle de validation terminée** (P1 0/0/7/10 →
  P2 0/0/2/11 → P3 ciblée 0/0/2/6 → P4 ciblée 0/0/0/4 ; modèles alternés). LOW corrigés dans la fiche : L1 (tableau
  Popover), L2 (mécanisme de la distinction des fermetures), L3 (comportements (a) à (c) de la non-modalité), L4
  (piège jsdom de l'AC-9). Aucune ligne de code de production touchée par ces corrections.
- 2026-12-03 — Validation P3 (ciblée sur `459f71150`) : 0/0/2/6. Remédié : M1 (D7 sans contradiction : `Popover.Root`
  monté à la première ouverture), M2 (bulle non modale, clic à côté sans reprise du focus, AC-9, AC-4 de la 74-4b) ;
  LOW L1 (neuf modules), L2 (repli défensif), L3 (D10 bis : paramètre omis), L4 (mouvement de février), L5 (C-744-21,
  C-744-22, questions citées, facture fournisseur dans la note de version et l'AC-5 de la 74-4b), L6 (`aria-controls`
  ouverte seulement). Le code de développement suit (non commité à la date de la passe).
- 2026-12-03 — Validation P2 (complète, autre modèle, même prompt) : 0/0/2/11. Remédié : M1 (garde
  `dates_recues_garde.rs`, AC-6, T3), M2 (montage paresseux du `Popover`, D7, coût, AC-7) ; LOW L1 (registre : onze,
  quatre modules, C-744-12 élargi), L2 (`balanceSide` défini et asserté), L3 (`onclick` d'`AccountLink`, la bulle se
  ferme aussi en `newTab`), L4 (texte du lien, repli `#numéro`), L5 (`Popover.Portal`), L6 (D9 bis, dialogues), L7
  (question au mainteneur, registre), L8 (74-4b), L9 (D10 bis, années 1000 à 9999), L10 (dates du montage), L11
  (lecture seule ; limite non transactionnelle).
- 2026-12-03 — Validation P1 (complète, `74-4-bulle-compte-validation-prompt-p1.md`) : 0/0/7/10. Remédié : M1 (AC-1
  décalé dès le montage), M2 (écriture du jour même), M3 (contrat des `400`), M4 (premier exercice : limite C-744-18,
  manuel, cas de test), M5 (survol générique de `LedgerIconLink`, écart déclaré), M6 (`role="dialog"`, nom, région
  d'état), M7 (inventaire par compte affiché ; facture fournisseur à la 74-4b) ; LOW L1 (onze), L2 (horloge de test),
  L3 (`max(0, n − 5)`, trois lignes), L4 (message sans exercice), L5 (`common-link-new-tab`), L6 (nom de serveur
  retiré), L7 (coût du journal relevé), L8 (C-744-17), L9 et L10 (74-4b, AC-2). Le prompt nomme du code non commité
  présent dans le worktree : le développement a été amorcé avant la fin de la validation ; il suit la fiche telle que
  remédiée.
- 2026-12-03 — Fiche créée (`ready-for-dev`) ; 74-4 découpée en 74-4a et 74-4b (C-744-1).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (contexte de la fiche), 2026-12-03.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-74/74-4/` : `full-nextest.log`, `front-final/`, `front-apres-fusion/`,
`e2e-partiel/`, `e2e-account-info/`, `apres-fusion.log`, `mut.out` et `mut-*.log`, `mutations.txt`, `latexmk.log`,
`clippy-1.log`, `clippy-apres-fusion.log` ; scripts `env.sh`, `place2.sh` (place 2 de `heavy.sh`, serveur de base de
données de la place seul), `nextest.sh`, `front.sh`, `e2e.sh`, `mut.sh` ; captures dans `captures/`.

### Completion Notes List

**T0.** Lignes du tableau relues à `e25cc1fcd` (et décalages corrigés à la création : `opening_balance:415`,
`fetch_lines:556`, `fetch_totals:616`, boucle des lignes sautées `:965`).

**Ordre.** Le développement a été amorcé pendant la boucle de validation (les passes P1 à P4 le signalent) ; il a été
mis au niveau de chaque remédiation (exercices décalés, février, `0999`, montage paresseux, bulle non modale, date
omise) avant le commit de code `74d8e2a3e`.

**Serveur.** `crates/kesh-report/src/account_summary.rs` (neuf) sur les aides du grand livre passées `pub(crate)`,
sans changer leurs corps ; `rapports::resume_compte` et `EXIGENCE_RESUME_COMPTE` ; handler `account_summary` (sans
préfixe `get_`) ; route `GET /api/v1/accounts/{id}/summary` dans le bloc des lectures tous rôles ; ligne du tableau de
`services/mod.rs` ; entrée de classe B de `dates_recues_garde.rs`, `COMPTE_CHAMPS` 74 → 75. Tests :
`account_summary_e2e.rs` (sept tests, AC-1 à AC-5, montage par les dépôts) ; `resume_compte_motif` dans
`services_motif.rs` (refus MCP, lecture sur `Lecture` en lecture seule).

**Mutations Rust** (`mut.sh`, binaire `account_summary_e2e` et `resume_compte_motif`, toutes **rouges**) : A `from` au
1er janvier (3 rouges) ; B les cinq premières (1) ; C ordre non renversé (1) ; D `amount` = débit − crédit (1) ; E
aucun exercice (`fiscal_year_containing`-like, 6) ; F portée MCP ouverte (1). Non jouées : borne `<` de la date
(couverte par l'écriture du 30 juin, assertion du solde) ; trace ajoutée (couverte par le décompte d'audit de l'AC-5).

**Frontend.** `AccountInfo.svelte` (bouton natif, `Popover` monté à la première ouverture, `customAnchor`, portail,
`role="dialog"`, région `role="status"`, non modale), `getAccountSummary`, types ; `newTab` et `onclick` d'`AccountLink`,
`newTab` d'`EntryLink` (mention `common-link-new-tab`) ; neuf sites des vues, `LedgerIconLink`. Tests Vitest :
`AccountInfo.test.ts` (onze tests au développement, quatorze après la revue P1), extensions d'`AccountLink`, `EntryLink`, `LedgerIconLink`, `TrialBalanceView`.
Mutations Vitest jouées : `button.focus()` sans condition → rouge ; `trapFocus` par défaut → rouge ; les autres sont
nommées dans les tests et vues rouges pendant l'écriture (requête au montage, réponse périmée, `title` avec numéro).
Gardes ajustées à la source : `sitesTotal` **4120 → 4135** (relevé « expected 4135 to be 4120 »), puis **4139** après
la reprise de l'epic (74-2 : 4124 + 15, confirmé par la garde) ; `i18n-libelle-en-dur` **178 → 179** candidates
(`buttonLabel`, conforme 158) ; `local-date-guard` : la validation de la date passe par `isIsoDate` existant, aucun
`Date` dans le composant ; `e2e-selecteurs-traduits` : bouton de validation par `data-testid`.

**Coût (AC-15).** Non chronométré : le montage paresseux rend un `<button>` natif par ligne, sans `Popover.Root`
(Vitest : aucun `data-popover-trigger`) ; le rapport des journaux de l'E2E partiel (`reports*`) n'a pas ralenti au
point de rougir. Mesure fine laissée à la revue si elle la demande.

**Documentation.** `docs/api-external.md` (sous-section « Le résumé d'un compte ») ; manuel FR, paragraphe « La bulle
d'information d'un compte » (`latexmk -xelatex` hors du dépôt, 224 pages, sans erreur ; PDF non commité).

**Gates.**
- au commit de code `74d8e2a3e` : `cargo fmt --check`, `clippy -D warnings` verts ; nextest du workspace sur la base de
  la place 2 remise à zéro, profil `ci` : **7328 passés, 20 ignorés** (`full-nextest.log`) ;
- au commit `dc6bc3eed` (gardes du frontend) : frontend — `check` 0 erreur (30 avertissements, préexistants), `lint-i18n-ownership`
  PASS, `test:unit` **378 fichiers, 6626 tests** verts, `build` vert (`front-final/`) ;
- E2E partiel (20 specs : `account-info`, `account-links*`, `reports*`, `journal-entries`, `journal-entry-unknown-outcome`,
  `invoice-revenue-account`, `invoices`, `supplier-invoices`, `supplier-invoice-draft-cycle`, `open-items`) :
  **136 passés, 1 échec, 6 ignorés** (`e2e-partiel/`) ; l'échec était la spec neuve (un clic visait un champ couvert
  par la bulle), corrigée par `3ad023dde` (test seul) et rejouée : **2/2** (`e2e-account-info/`) ;
- après la reprise de l'epic (`fd7b5f1fa`, 74-2 fusionnée ; conflits : les quatre catalogues et `sitesTotal`, les deux
  côtés gardés) : Vitest ciblé `src/lib/shared`, `reports`, `reconciliation` **99 fichiers, 1721 tests** verts ;
  `lint-i18n-ownership` PASS ; fmt et clippy verts ; nextest ciblé (`kesh-i18n`, `account_summary_e2e`,
  `textes_coherents`, `services_motif`, `dates_recues_garde`, `reconciliation_versement_deja_passe_e2e`, base de la
  place 2 remise à zéro) **135/135** (`apres-fusion.log`) ; frontend complet **378 fichiers, 6647 tests**, `check` et
  `build` verts (`front-apres-fusion/`).

**Recette visuelle** (thème clair, base `with-company` de l'E2E) : `74-4-rapport-fermee.png`,
`74-4-rapport-ouverte.png`, `74-4-saisie-ouverte.png`.

**Issue demandée** : les sites non couverts (D11, C-744-12). Texte de l'issue de la story : § *Texte proposé*.

### File List

- `crates/kesh-report/src/account_summary.rs` (neuf), `general_ledger.rs`, `lib.rs`
- `crates/kesh-api/src/lib.rs`, `routes/reports.rs`, `services/mod.rs`, `services/rapports.rs`
- `crates/kesh-api/tests/account_summary_e2e.rs` (neuf), `services_motif.rs`, `dates_recues_garde.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/src/lib/features/reports/AccountInfo.svelte` (neuf), `AccountInfo.test.ts` (neuf), `AccountLink.svelte`,
  `AccountLink.test.ts`, `LedgerIconLink.svelte`, `LedgerIconLink.test.ts`, `reports.api.ts`, `reports.types.ts`,
  `TrialBalanceView.svelte`, `TrialBalanceView.test.ts`, `IncomeStatementView.svelte`, `BalanceSheetView.svelte`,
  `GroupedReportRows.svelte`, `JournalReportView.svelte`, `GeneralLedgerView.svelte`
- `frontend/src/lib/shared/navigation/EntryLink.svelte`, `EntryLink.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts`
- `frontend/tests/e2e/account-info.spec.ts` (neuf)
- `docs/api-external.md`, `docs/manual/fr/user-manual.tex`
