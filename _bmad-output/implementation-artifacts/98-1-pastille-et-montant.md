# Story 98.1 — Une pastille d'état et un montant de même forme, sur les listes de factures

Status: done

Epic 98 (`planning-artifacts/epic-98-socle-interface.md`), release visée : v0.26.0 (18 décembre 2026, numéro provisoire). Issue : **#1970** (N1 du fichier d'epic). Aucune migration, aucun changement d'API, aucun libellé neuf.

## Story

En tant que **personne qui tient ses comptes dans Kesh**,
je veux **reconnaître d'un coup d'œil l'état d'une facture et lire ses montants en colonne**,
afin de **retrouver ce que je cherche sans lire chaque ligne, sur un écran agréable**.

## Vérification préalable

Faite le 2026-12-08 sur `94e3c5b51` : aucun composant commun de pastille ni de montant n'existe ; aucune issue trouvée, ouverte ou fermée, sur ce sujet (titres et corps). **Étape 0 du développement** : refaire les deux contrôles, et `git diff --name-only origin/main...<branche>` sur les branches actives pour les fichiers de § *Fichiers touchés*.

## Ce qui se lit au code

Lignes de `94e3c5b51`, chemins relatifs à `frontend/src`.

1. **Factures**, `routes/(app)/invoices/+page.svelte` : l'état est un **texte nu** (l. 428-433, `statusLabel(inv.status)`) ; *Validée* et *Annulée* ne se distinguent que par le mot. À côté, `DunningPausedBadge` (« Suspendu »), lui, est une pastille. Le total (l. 436) est en `font-mono`.
2. **Factures fournisseurs**, `routes/(app)/supplier-invoices/+page.svelte` : `badgeClass` (l. 156-167) donne un cadre carré ; *Validée* et *Payée* y ont **exactement la même allure**. Le brouillon est orange, alors que D1 le veut gris. Le total (l. 365) est aligné à droite, sans chiffres de même largeur.
3. **États possibles** : `InvoiceStatus` = `draft`, `validated`, `cancelled` (`features/invoices/invoices.types.ts:25`) ; `SupplierInvoiceStatus` = `draft`, `open`, `paid`, `cancelled` (`features/supplier-invoices/supplier-invoices.types.ts:14`). `open` s'affiche *Validée*.
4. **La forme ronde existe déjà** : `DunningPausedBadge` écrit `inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium`. `StatusBadge` la reprend : les deux pastilles d'une même ligne ont la même hauteur.
5. **Les couleurs du thème ne conviennent pas** : `text-success` mesure 3,30:1 sur blanc, et une couleur sur sa propre teinte moins encore. `warning-soft` et `error-soft` **ne sont pas définis** (#645) ; les définir ici colorerait d'autres écrans et ferait rougir `components/ui/jetons-non-definis.test.ts`. D'où des noms neufs, propres à la pastille.
6. **Outils de test** : `tests/e2e/helpers/contrast.ts` (`contrastRatio`, `parseHex`) et `tests/e2e/helpers/theme.ts` (`blocTheme`, `jetonDans`, `declareDans`), déjà employés par `components/ui/button/button-destructive.test.ts`.

## Décisions

### De Guy (2026-12-05)

- **D1, règle 3** : un état = une pastille de forme unique, couleur fixée par une table : brouillon gris, validée bleu, payée vert, annulée rouge atténué.
- **D1, règle 5** : montants à droite, chiffres de même largeur, séparateur ’.
- **I2** : l'aspect graphique doit être agréable.

### De Guy (2026-12-08, 15 h 35)

- **Q1 : oui.** Les écrans pilotes sont Factures, Factures fournisseurs et Comptes analytiques.
- **Q2 : oui.** Les couleurs et les filets changent partout dès maintenant, dans une allure sobre ; les captures lui sont montrées avant de continuer.
- **Q5 : oui.** Les neuf issues s'ouvrent ; la story de solde en prend trois au plus.
- L'epic part en **v0.26.0** avec ce qui sera prêt.

### Choix de l'orchestration (à juger comme tels)

- **C-1. Cinq tons** : `neutral`, `info`, `success`, `warning`, `danger`. Le ton est une affaire de présentation ; la correspondance état → ton vit dans le domaine. `warning` n'est pas employé par les deux listes : il est posé avec les autres parce que la 98-2 en a besoin pour « En retard ».

| Ton | Fond | Texte | Contraste calculé |
|---|---|---|---|
| `neutral` | `#e2e8f0` | `#475569` | 6,15:1 |
| `info` | `#dbeafe` | `#1e40af` | 7,15:1 |
| `success` | `#dcfce7` | `#166534` | 6,49:1 |
| `warning` | `#fef3c7` | `#92400e` | 6,37:1 |
| `danger` | `#fee2e2` | `#991b1b` | 6,80:1 |

  *Le fond de `neutral`, `#f1f5f9` (6,92:1) à la rédaction, est passé à `#e2e8f0` au développement : sur les captures, la pastille « Brouillon » se perdait dans le blanc (1,10:1 contre la page) à côté de la bleue et de la rouge (1,22:1). Elle mesure 1,23:1 et se voit autant qu'elles.*

- **C-2. Table des états** : facture `draft` → `neutral`, `validated` → `info`, `cancelled` → `danger` ; fournisseur `draft` → `neutral`, `open` → `info`, `paid` → `success`, `cancelled` → `danger`. `Record<…Status, StatusTone>` : un état ajouté au type sans ton ne compile pas. Une valeur inconnue venue du serveur prend `neutral` et garde son texte.
- **C-3. Les tables vont dans deux fichiers neufs** (`invoice-status-tone.ts`, `supplier-invoice-status-tone.ts`), non dans `invoice-helpers.ts` ni `supplier-invoice-helpers.ts`, que la 94-3 modifie.
- **C-4. `Amount` ne formate pas.** Il reçoit un texte déjà formaté et ne fixe que l'allure : police du texte, graisse moyenne (charte), `tabular-nums`, pas de retour à la ligne. L'alignement à droite reste à la cellule. Il ne peut donc changer **aucun chiffre**, et ne dépend pas de la 94-3.
- **C-5. Les classes Tailwind s'écrivent en entier** dans une table, jamais par morceaux assemblés : Tailwind ne voit pas `bg-badge-${ton}`.

## Critères d'acceptation

1. **AC1 — Une seule forme.** Étant donné les deux listes, quand elles affichent un état, alors chacun est rendu par `StatusBadge`, avec la même forme, la même taille (12 px) et le libellé traduit d'aujourd'hui, inchangé dans les quatre langues.
2. **AC2 — La couleur dit l'état.** Brouillon gris, validée bleu, annulée rouge atténué sur les deux listes ; payée vert sur les factures fournisseurs. *Validée* et *Payée* ne se confondent plus.
3. **AC3 — Le mot suffit.** L'état reste écrit en toutes lettres ; aucun état ne se lit à la seule couleur.
4. **AC4 — Lisible.** Pour chacun des cinq tons, le contraste du texte sur son fond, calculé depuis les valeurs d'`app.css`, est d'au moins 4,5:1.
5. **AC5 — Montants en colonne.** Les totaux des deux listes passent par `Amount` : chiffres de même largeur, police du texte (plus de `font-mono`), à droite, sur une ligne. Le texte affiché est **identique à l'octet** : `1’081.00` reste `1’081.00`, et un total à quatre décimales les garde.
6. **AC6 — Valeur inconnue.** Un état que l'interface ne connaît pas s'affiche en gris, sans erreur.
7. **AC7 — Rien d'autre ne change.** Les `data-testid` (`supplier-invoice-status-badge`, `invoice-row-total`, `supplier-invoice-row-total`, `invoice-paused-badge`) et `data-status` restent ; tri, filtres, pagination et droits aussi ; aucun autre écran ne change d'allure.
8. **AC8 — Pas de retour en arrière.** Une garde rougit si l'une des deux pages cesse de passer par les composants ou réécrit une pastille, ou la cellule du total en `font-mono`, à la main. Elle ne vise que ces éléments : les numéros de la page fournisseurs gardent leur `font-mono`.
9. **AC9 — Manuel.** Le manuel utilisateur dit, pour chaque liste, les états et leurs couleurs.
10. **AC10 — Captures.** Les captures avant et après de T6 existent et sont jointes.

## Tâches

- [x] **T0 — Étape 0** : § *Vérification préalable* ; relire les lignes citées ; `grep -rnE "supplier-invoice-status-badge|invoice-row-total|supplier-invoice-row-total" frontend/src frontend/tests` et noter chaque test qui lit une classe, une couleur ou un texte.
- [x] **T1 — Captures « avant »** (T6), prises sur la base de la branche avant tout changement.
- [x] **T2 — Tests rouges d'abord**, commités rouges, chacun pour la bonne raison (AC1 à AC6, AC8) :
  - `components/ui/status-badge/status-badge.test.ts` : un cas par ton (classes de fond et de texte exactes) ; forme commune ; texte rendu ; `data-*` transmis ; contraste des cinq paires lu dans `app.css` par `jetonDans` et `contrastRatio` ; chaque jeton déclaré. Sonde : une paire connue sous 4,5 (`#16a34a` sur blanc) est bien refusée par le calcul.
  - `components/ui/amount/amount.test.ts` : texte rendu sans modification (apostrophe ’, quatre décimales, montant négatif, devise) ; `tabular-nums` et `whitespace-nowrap` présents, `font-mono` absent.
  - `features/invoices/invoice-status-tone.test.ts` et `features/supplier-invoices/supplier-invoice-status-tone.test.ts` : la table C-2 écrite en toutes lettres, et la valeur inconnue.
  - Pages : étendre `invoices-list-page.test.ts` et `supplier-invoices-list-page.test.ts` : une ligne par état, ton attendu ; *Validée* et *Payée* de tons différents ; totaux inchangés.
  - Garde AC8, dans `status-badge.test.ts` : lecture du source des deux pages. Elle se prouve par une sonde qui contient l'ancien balisage, dont l'ancienne cellule `font-mono` du total.
- [x] **T3 — Composants** : dix jetons `--color-badge-<ton>` et `--color-badge-<ton>-text` dans le bloc `@theme` d'`app.css` ; `components/ui/status-badge/` et `components/ui/amount/`, chacun avec son `index.ts`, documentés (JSDoc : quand l'employer, quand non). Contrôler que les noms neufs passent `jetons-non-definis.test.ts` sans toucher sa table.
- [x] **T4 — Les deux pages** : remplacer les deux pastilles et les deux totaux ; retirer `badgeClass`. `DunningPausedBadge` reste tel quel, à côté.
- [x] **T5 — `/design-system`** : une section montrant les cinq tons et un montant en colonne.
- [x] **T6 — Recette visuelle** : captures **avant et après**, 1440 px et 1280 px, thème clair, base de démonstration jetable, hors du dépôt (`kesh-gate-logs/s98-1/{avant,apres}/`) :
  - une facture suspendue puis annulée (les deux pastilles côte à côte) ;
  - Factures : brouillon, validée, annulée, et une validée avec « Suspendu » ; montants de longueurs différentes, dont un au-delà de mille ;
  - Factures fournisseurs : brouillon, validée, payée, annulée (annulées affichées) ;
  - Factures fournisseurs en allemand, pour les libellés longs ;
  - `/design-system`, après seulement.

  Contrôler à l'œil : pastilles alignées entre elles, chiffres alignés au centime, texte lisible au survol de la ligne. Ces captures se montrent à Guy (Q2 de l'epic).
- [x] **T7 — Manuel** (`docs/manual/fr/chapitres/utilisateur/`, `.tex` seulement, aucun PDF ; guide de rédaction `docs/manual/guide-de-redaction.md`). Règles à écrire :
  - `facturation.tex`, liste des règles où figure celle du *Total TTC* (sous la règle R447) : la liste montre l'état par une pastille — *Brouillon* grise, *Validée* bleue, *Annulée* rouge clair ; le mot est toujours écrit ; la liste ne dit pas si une facture est payée, l'échéancier le dit (§ `sec:echeancier`) ; les montants sont alignés à droite, en chiffres de même largeur, les milliers séparés par « ’ » ; une facture suspendue puis annulée montre les deux pastilles, *Annulée* et *Suspendu* ;
  - `factures-fournisseurs-et-paiements.tex`, § `sec:brouillon-fournisseur` (l. 188-191) : « badge » devient « pastille » et les quatre couleurs sont dites, **pour la liste seulement** : la fiche garde son allure ;
  - numéro de règle `% Rnnn` : le premier libre **relu sur toutes les branches** au moment d'écrire (`main` va jusqu'à R455, des branches ouvertes jusqu'à R458 au moins).
- [x] **T8 — E2E** : étendre le test axe de la liste peuplée (`tests/e2e/invoices.spec.ts`, l. 222) pour qu'un brouillon et une annulée y soient visibles ; contrôle axe de la liste fournisseurs peuplée **borné aux pastilles** (les autres défauts de l'écran vont aux 98-2 à 98-4). Le contrôle fournisseurs va dans `supplier-invoice-draft-cycle.spec.ts`. Tests existants qui lisent ces éléments, à garder verts sans les changer : `supplier-invoices-list-page.test.ts` (l. 106-115), `invoices-list-page.test.ts` (l. 176), `supplier-invoice-draft-cycle.spec.ts` (l. 551 et 556), `invoices.spec.ts` (l. 150-163, 222-232 et 945) ; ils ne rougissent que si un `data-testid`, un `data-status` ou le texte bouge.
- [ ] **T9 — Gates** : gate ciblé entre les passes ; gate complet et E2E complet au dernier commit de code, selon le CLAUDE.md. Recompter `sitesTotal` (aucun changement attendu).

## Notes de version

- Listes des factures et des factures fournisseurs : l'état se lit à une pastille de couleur (brouillon gris, validée bleu, payée vert, annulée rouge clair) et les montants s'alignent en colonne.

## Angles morts assumés

- Les fiches (facture, facture fournisseur) et les autres listes gardent leurs anciennes pastilles : écrans pris par d'autres epics, ou déploiement à venir.
- La liste des Factures ne dit pas « payée » : question de contenu, hors socle.
- « Suspendu » garde sa couleur propre, proche du gris de *Brouillon* ; une facture suspendue puis annulée par un avoir montre *Annulée* et *Suspendu* côte à côte : la suspension ne teste pas l'état de la facture (`set_dunning_pause`) et l'avoir ne la lève pas. Sans effet sur les comptes ; écrit au manuel (T7) et pris en capture (T6), non codé.
- Les états de paiement de la fiche et de l'échéancier (*Payée*, *En retard*, *Partiellement payée*) gardent leur apparence ; leur ton se choisit dans la 98-2.
- Les filets noirs de la liste fournisseurs restent jusqu'à la 98-2.

## Suites proposées

- 98-2 : `PaymentStatusBadge` passe par `StatusBadge` ; garde de toutes les pastilles du dépôt.
- Déploiement : Avoirs, Paiements fournisseurs, puis chaque écran avec l'epic qui le touche.

## Fichiers touchés

Dans `frontend/src` : `app.css` ; `lib/components/ui/status-badge/` et `lib/components/ui/amount/` (neufs) ; `lib/features/invoices/invoice-status-tone.ts` et `lib/features/supplier-invoices/supplier-invoice-status-tone.ts` (neufs) ; `routes/(app)/invoices/+page.svelte`, `routes/(app)/supplier-invoices/+page.svelte` et leurs tests ; `routes/design-system/+page.svelte`. Puis `frontend/tests/e2e/invoices.spec.ts` et un spec fournisseurs ; `docs/manual/fr/chapitres/utilisateur/{facturation,factures-fournisseurs-et-paiements}.tex`.

Modules de production : trois (`components/ui` avec le thème, `invoices`, `supplier-invoices`). Pas de découpage.

## Questions au Project Lead

Aucune. Q1, Q2 et Q5 du fichier d'epic sont tranchées (§ *Décisions*) ; l'allure reste à juger par Guy sur les captures.

## Dev Agent Record

**Modèle** : Opus 5.5. Journaux et captures dans `kesh-gate-logs/s98-1/`, hors du dépôt.

**Rouge puis vert** (onze fichiers de test ciblés, 134 tests). Rouge commité (`415bd9873`), sur ébauches : 37 échoués, 97 verts, tous sur assertion (`rouge.log`). Après le code (`eabc90252`) : 134 verts (`vert.log`).

**Mutations** (`mutations.py`, `mutations.log`), sur `1ef5c49d0`, chacune restaurée par `git checkout`, arbre contrôlé propre ensuite : 14 jouées, **14 tuées**. Contraste de `warning` abaissé ; jeton `danger` retiré ; fond d'un ton emprunté à un autre ; forme non ronde ; classe reçue appliquée ; *Payée* du ton de *Validée* ; *Annulée* grise ; repli par `??` au lieu d'`Object.hasOwn` ; `Amount` en `font-mono` ; apostrophe remplacée ; état des factures en texte nu ; cellule du total en `font-mono` ; total fournisseur sans `Amount` ; pastille neuve écrite à la main sur un autre écran.

**Contrôles**, sur `1ef5c49d0` (les commits suivants ne touchent que les fiches) :
- `npm run check` : 0 erreur, 30 avertissements ; `lint-i18n-ownership` : réussi ; `test:unit` complet : 7074 verts, 398 fichiers ; `build` : réussi. `sitesTotal` inchangé (4279).
- `cargo nextest run -p kesh-api -E 'binary(textes_coherents)'` : 44 verts.
- E2E ciblé, trois passages. Premier (`invoices.spec`, `supplier-invoice-draft-cycle`, `dunning-roundtrip`, `design`) : 32 verts, 2 rouges (`invoices.spec.ts:132` et `:301`). Deuxième (`invoices.spec`, `supplier-invoice*`) : 44 verts, 3 rouges, **autres** que les premiers (`invoices.spec.ts:754` et `:961`, `supplier-invoice-duplicate.spec.ts:207`). Troisième, mêmes specs que le deuxième, même code : **47 verts, 0 rouge**.
- Cause des rouges : les trois traces du deuxième passage portent `net::ERR_NETWORK_CHANGED` et « Failed to fetch dynamically imported module », et la page « Erreur 500 » de SvelteKit : c'est la KF-053 (#478), Chromium annulant ses requêtes quand une interface réseau de la station change. Au premier passage, `:132` montre la même page ; le contexte de `:301` n'a pas été lu et sa trace n'est plus là. Les cinq tests sont verts au troisième passage. Aucun rejeu sur `main`.
- **Non lancés** : gate complet (`test-fast.sh`, `gate-ci.sh`) et E2E complet, à l'orchestrateur ; T9 reste ouverte pour cette raison. Les PDF du manuel n'ont pas été compilés.

**Captures** (base jetable `kesh_98_1`, données inventées, thème clair, 1440 et 1280 px), dans `avant/` et `apres/` au même cadrage : `factures`, `factures-fournisseurs`, `factures-fournisseurs-survol`, `factures-fournisseurs-allemand` ; `apres/design-system`. Regardées une à une. Le survol ne change rien à l'écran, avant comme après : `surface-hover` n'est pas défini (#645, 98-2).

**Écarts à la fiche** :
1. Fond de `neutral` : `#e2e8f0` au lieu de `#f1f5f9` (C-1) ; « Brouillon » s'effaçait sur le blanc. Contraste du texte 6,15:1.
2. L'inventaire clos de toutes les pastilles écrites à la main (`pastilles-inventory.test.ts` : 19 fichiers, 29 pastilles restantes) est livré ici, et non à la 98-2 : consigne de développement. La 98-2 raccourcit la table.
3. `data-testid="invoice-status-badge"` et `data-status` ajoutés à la liste des Factures, qui n'en avait pas.
4. `facturation.tex` : « badge » devient aussi « pastille » aux règles voisines R343, R345 et R362. Règles neuves : R459 et R460. « badge » reste pour les documents importés et la réconciliation, autres écrans.

**Fichiers** : ceux de § *Fichiers touchés*, plus `pastilles.test-helper.ts` et `pastilles-inventory.test.ts` dans `components/ui/status-badge/`.

## Change Log

- 2026-12-08 — Fiche créée (`drafted`) au kickoff de l'Epic 98, Opus 5.5. Aucun code, aucun test lancé ; contrastes calculés par la formule WCAG, non mesurés à l'écran.
- 2026-12-08 — **Validation P1** (Sonnet 5.5, passe complète, contexte frais) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW, boucle terminée. LOW de texte corrigés en un lot par l'orchestrateur, vérifiés par `grep` : angle mort de la facture suspendue puis annulée (prémisse relue au code : `set_dunning_pause` ne teste pas l'état, l'annulation par avoir ne touche pas `dunning_paused_at`) ; garde AC8 bornée ; deux phrases du manuel ; tests existants nommés ; états de paiement renvoyés à la 98-2. Statut `ready-for-dev` ; **le développement attend l'accord du Project Lead sur les écrans pilotes (Q1 du fichier d'epic)**.
- 2026-12-08 — **Étape 0 du développement** (Opus 5.5) : `origin/main` (`5876f60d3`) fusionné, documentation seulement, aucun fichier de `frontend/` changé depuis `94e3c5b51` : les lignes citées tiennent. Aucun composant commun de pastille ni de montant dans `components/ui` ; issue #1970 trouvée par son titre. Aucune branche active ne modifie les deux pages, `app.css` ni `/design-system` (les branches des Epics 65, 71, 89 et 90 qui les nomment sont déjà dans `main` par squash) ; `facturation.tex` et `factures-fournisseurs-et-paiements.tex` sont aussi modifiés par les Epics 80, 94, 95 et 96. Décisions de Guy du 2026-12-08 inscrites. Statut `in-progress`.
- 2026-12-08 — **Développement terminé** (Opus 5.5) : tests rouges commités, deux composants, deux listes, `/design-system`, manuel, contrôles axe, captures ; 14 mutations tuées sur 14. Contrôles et écarts au Dev Agent Record. Gate complet et E2E complet restent à lancer. Prompt de la revue P1 : `98-1-review-prompt-p1.md` (Sonnet, passe complète). Statut `review`.
- 2026-12-08 — **Revue de code P1** (Sonnet 5.5, passe complète, tête `868753c3c`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW, boucle terminée. LOW corrigé par l'orchestrateur : la garde des pastilles dit quoi faire quand elle rougit (message seul, fichier de test). Les deux rouges E2E du premier passage échouent à la connexion, sur `/login`, avant tout code de la story.
- 2026-12-08 — **Story terminée.** Gate complet et E2E complet sur le serveur d'exécution, sur `868753c3c` : 7479 tests Rust passés, 0 échec ; 7074 tests Vitest ; E2E 650 passés, 22 sautés, 7 échecs, les sept de la KF-029 et eux seuls. Depuis, seuls un message de test (`pastilles-inventory.test.ts`) et la fiche ont changé ; ce test est passé dans la suite Vitest complète de la 98-2, qui contient `c80db3927`.
