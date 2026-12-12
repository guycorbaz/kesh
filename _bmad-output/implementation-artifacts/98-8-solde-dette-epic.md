# Story 98.8 — Solde de l'Epic 100 : trois listes qu'on ne parcourt pas encore au clavier

Status: drafted

Epic 100 (« Socle de l'interface, suite », `epic-100` de `sprint-status.yaml`), story de solde (CLAUDE.md § *Priorités des défauts* : « une story de solde à la fin de chaque epic, seulement la dette des stories de l'epic, plafonnée par un nombre d'issues fixé au kickoff » ; plafond : **trois issues**, décision de Guy du 2026-12-08, `planning-artifacts/epic-98-socle-interface.md` l. 42 et Q5). Release visée : v0.27.0 (numéro provisoire). **Aucune migration, aucun changement d'API, aucune règle comptable.** **Trois libellés neufs** dans les quatre locales (voir C-3).

Issues retenues : trois issues, une par problème (Q2 tranchée par Guy le 2026-12-12 : la story prend **#2060, #2061 et #2062**), nommées **A**, **B**, **C** ci-dessous, ouvertes par l'orchestrateur le 2026-12-12 : **A = #2060** (Échéancier, tri au clavier), **B = #2061** (Avoirs, ligne au clavier), **C = #2062** (Paiements fournisseurs, ligne de lot au clavier) ; bug, P3, milestone v0.27.0. Même défaut que **#1975** et **#1976** (98-4), sur trois écrans que la 98-4 a laissés au déploiement (`tableaux-inventory.test.ts:86-88`).

## Story

En tant que **personne qui tient ses comptes dans Kesh et qui travaille au clavier**,
je veux **trier l'échéancier, ouvrir un avoir et ouvrir un lot de paiement sans la souris**,
afin de **n'avoir plus de liste de factures, d'avoirs ou de paiements qu'un clavier ne sache parcourir**.

## Vérification préalable

Faite le 2026-12-12 sur `cf1151370` (tête de `epic/100-socle-interface-suite`, 98-4 à 98-6 et 100-1 fusionnées ; 98-7 close). À refaire à l'étape 0 du développement.

- **Les trois défauts sont vrais au code** : `routes/(app)/invoices/due-dates/+page.svelte:559-570` (quatre `<th onclick>` : ni `Tab`, ni `Entrée`, ni `aria-sort`) ; `routes/(app)/credit-notes/+page.svelte:60-63` et `routes/(app)/payment-batches/+page.svelte:343-346` (un `<tr onclick={() => goto(…)}>` : la ligne ne reçoit pas le focus, et aucun lien ne mène à la page). La garde les écrit comme dette : `tableaux-inventory.test.ts:86-88`.
- **Aucune issue ne les couvre** (`gh issue list --state all --search`, mots « Échéancier tri clavier », « Avoirs ligne clavier », « Paiements fournisseurs clavier ligne », « focus Suivant Précédent », « déploiement formulaire erreur champ » : seules #1975 et #1976, les modèles, ressortent). La 98-4 les nomme dans § *À tracer par l'orchestrateur* (« une issue par problème, si le Project Lead en est d'accord »).
- Les outils existent : `Table.SortHead` (`lib/components/ui/table/table-sort-head.svelte`, `aria-sort`, `Entrée` et `Espace`) pour **A** ; le motif des Factures fournisseurs pour **B** et **C** (`IconLink` « Voir » dans une dernière colonne, la ligne restant cliquable à la souris : `supplier-invoices/+page.svelte:336-377`), **gardé par `openFromRow`** (`supplier-invoices/+page.svelte:139-142`, hors de la plage citée : `if (e.target instanceof Element && e.target.closest('a, button')) return;`), sans quoi un `Ctrl`+clic sur *Voir* ouvrirait un onglet **et** ferait quitter la liste (B et C portent aujourd'hui un `onclick={() => goto(…)}` nu : `credit-notes/+page.svelte:63`, `payment-batches/+page.svelte:346`).
- **L'échéancier démonte son tableau à chaque relecture, et le garde exprès** : `due-dates/+page.svelte:549` `{#if loading}` et `:215` `loading = true` dans `load()`, que l'`$effect` (`:263-275`) relance dès que `sortBy` ou `sortDirection` change, et que `:327` (`await load()` après un règlement) et `rereadAfterSettle` (`:130`) rappellent. Le masquage est une garantie : « tant que la liste n'a pas été relue, ses montants sont périmés : aucun « Régler » n'est offert » (`:107-108`), prouvée par le test A1-2 de `due-dates-page.test.ts` (`:408-432`). Un en-tête devenu bouton disparaît donc à l'`Entrée` et le focus retombe en haut de la page : **A ne serait corrigée qu'à moitié**. La 98-4 a gardé le tableau aux Factures (`invoices/+page.svelte:458`), qui n'ont pas cette garantie ; ici, **décision de Guy du 2026-12-12 (variante B)** : on ne garde pas le tableau, on **rend le focus** au bouton de l'en-tête trié une fois la liste relue. Voir C-4.
- **`Table.SortHead` n'exige pas `Table.Header`** : il rend un `Head`, donc un `<th>` (`table-sort-head.svelte:41`, `table-head.svelte:14`). Il se pose dans un `<thead>` fait main.

## Inventaire de la dette de l'epic

Relevé dans les fiches des cinq stories (§ *Angles morts assumés*, *À tracer*, *Hors périmètre*, Change Logs) et leurs rapports (`kesh-gate-logs/e100/`), puis confronté à GitHub.

| Origine | Dette | Issue existante | Décision |
|---|---|---|---|
| 98-4 | Échéancier : quatre `<th onclick>`, tri impossible au clavier | aucune | **Retenue (A)** |
| 98-4 | Avoirs : ligne qui ne s'ouvre pas au clavier | aucune | **Retenue (B)** |
| 98-4 | Paiements fournisseurs (lots) : idem | aucune | **Retenue (C)** |
| 98-4 | Le focus se perd quand *Suivant* ou *Précédent* s'éteint (`Pagination`) | aucune | Écartée de ce solde, **Q1** |
| 98-4 | 53 fichiers à `<table>` encore à la main | aucune (déploiement « avec l'epic qui touche chaque écran ») | Hors solde : trop gros |
| 98-5 | `<select>` bruts, formulaires à `<label>` enveloppant : déploiement « une issue par écran » ; retrait de `ui/select` | aucune | Hors solde : un écran par story |
| 98-6 / 98-5 | Déploiement du champ de date : **#1897** (P4, « Plus tard ») | #1897 | Hors solde : trop gros |
| 98-6 | Calendrier déroulant : **#2057** (P4, « Plus tard ») | #2057 | Hors solde : fonction neuve |
| 98-6 | Requête déjà en vol, texte illisible perdu à la réouverture, indication de format dans le `placeholder` seul, etc. | — | Angles morts assumés par décision de Guy (cas rares) : pas d'issue |
| 98-5 | « Nouveau » actif pendant l'envoi, trim JS/Rust, Échap hors du panneau, parent archivé, deux onglets | — | Idem : écrits, non codés (décision du 2026-12-04) |
| 98-5 | **#1369** (409 qui reboucle, P3), **#950** (« Erreur serveur (422) », P3), les deux en v0.27.0 | #1369, #950 | Hors solde : défauts nés avant l'epic, **une issue par story** de correction (modifient des règles de `submit()`) |
| 98-7 | Déploiement du toast durable aux dialogues (19 fichiers, « 98-7b et suivantes ») | aucune | Hors solde : stories de 5 modules au plus |
| 98-7 | Migration des ~60 `toast.error` directs et garde (écart ME2) ; bouton de fermeture 20 px (AC9) ; toast sans teinte (P4, CO4) | aucune | Hors solde : campagne de conformité à la charte |
| 100-1 | Libellés de PDF de rapports en français : **#1426** (P4) ; **#426** (comptes de clôture typés `Expense`) ; cinq angles morts d'impression | #1426, #426 | Hors solde : règle comptable, ou cas rares écrits |
| Epic 98 (98-2, 98-3 — release v0.26.0) | **#1998** (liste vide, bord pointillé 1,23:1, P4, v0.27.0) | #1998 | Hors solde : née des stories **déjà publiées** ; reste à l'epic de nettoyage |

**Le constat honnête** : l'epic ne laisse presque pas de dette *née* de son code (les LOW ont été corrigés dans les stories, les cas rares sont écrits) ; ce qu'il laisse est du **déploiement** (gros) et trois défauts **nommés par la 98-4 comme à tracer**. Le solde ne retient que ces trois, les seules candidates petites et sûres : n'en prendre aucune autre.

## Issues retenues (#2060, #2061, #2062)

Toutes trois : label `bug`, priorité **P3** (même niveau que #1975 et #1976), milestone **v0.27.0**, sans migration ni changement d'API, une seule route frontend chacune, aucun module hors `frontend/` (routes de l'application et manuel).

- **A — « Échéancier des factures : le tri des colonnes ne se fait pas au clavier »** (`routes/(app)/invoices/due-dates/+page.svelte`). Les quatre `<th onclick>` (Date, Échéance, Client, Total TTC) deviennent des `Table.SortHead` (`direction` lue de `sortBy`/`sortDirection` par une petite fonction `sortOf(col)` sur le modèle de celle des Factures, `invoices/+page.svelte:272` : la page porte `'Asc' | 'Desc'` (`due-dates/+page.svelte:94`), le composant attend `'asc' | 'desc' | null` ; `onsort` rappelle `toggleSort`), et **le focus revient sur le bouton de l'en-tête trié une fois la liste relue** (C-4 ; le tableau reste masqué pendant la relecture, comme aujourd'hui). Le reste du `<table>` reste fait à la main (voir C-1). Modules : composants `ui/table` (utilisé, non modifié) et la page.

- **B — « Avoirs : une ligne ne s'ouvre pas au clavier »** (`routes/(app)/credit-notes/+page.svelte`). Ajout d'une colonne *Actions* avec `IconLink` *Voir*, nom accessible « Voir l'avoir { $ref } » ; la ligne reste cliquable à la souris. Modules : la page.
- **C — « Paiements fournisseurs : une ligne de lot ne s'ouvre pas au clavier »** (`routes/(app)/payment-batches/+page.svelte`). Idem pour les lots : « Voir le lot #{ $id } ». Modules : la page.

### Pourquoi ces trois, et pas d'autres

Petites (une page chacune, composants existants), sans règle métier, sans migration, sans API, dans le module que l'epic a refait (le tableau commun de la 98-4), et la dette que la 98-4 elle-même a écrite à la garde. **B et C pèsent le même geste ; A un composant déjà livré.** Ordre de passage si l'échéance presse : C (le lot de paiement est ce que Guy utilise : pain.001), A, B.

## Ce qui ne change pas

Le tri par défaut, les paramètres d'adresse (`sortBy`, `sortDirection`), l'API, les routes, les droits, les statuts, les montants et dates affichés, la pagination, **les filtres**, **le règlement** (`{#if loading}` de l'échéancier, `due-dates/+page.svelte:549`, reste tel quel : la liste est masquée pendant toute relecture, tri, filtre ou règlement, et la garantie « aucun *Régler* sur une liste non relue », `:107-108`, est intacte), le clic souris sur une ligne (l'ouverture reste celle d'aujourd'hui), les libellés d'en-tête existants. Le test A1-2 de `due-dates-page.test.ts` (`:408-432`, absence de `due-dates-settle-5` pendant la relecture) **ne change pas**.

## Décisions de conception

- **C-1. On ne reprend pas le tableau entier.** Seul ce qui rend le clavier possible change : les quatre en-têtes de A, une colonne de plus en B et C. Le passage de ces `<table>` à `Table.*` entier (densité, `scope="col"`) est du déploiement de la 98-4 et ne se fait pas ici ; `Table.SortHead` n'exige pas `Table.Header` (il rend un `<th>`), donc **aucun des trois `<table>` ne quitte `TABLES_A_LA_MAIN`** (`tableaux-inventory.test.ts:67, 70, 74` : la table ne change pas). Conséquence assumée à l'échéancier : `Table.Head` apporte `px-2 font-medium text-foreground whitespace-nowrap` (`table-head.svelte:14`), à côté de `<th class="py-2 pr-2">` ; les quatre en-têtes triables n'auront pas tout à fait l'allure des cinq autres. Écart accepté, capturé à la recette (angle mort assumé) ; si Guy préfère le tableau entier sur `Table.*`, c'est une autre story (déploiement). `tableaux-inventory.test.ts`, côté (b) `CLICS` : la ligne 87 (échéancier) se **retire** ; les lignes 86 (avoirs) et 88 (lots) **se réécrivent sur le modèle de la ligne 89** (`{ tr: 1 }` conservé, commentaire « à la souris ; le lien « Voir » de la ligne le double »), puisque la ligne reste cliquable et que la garde compte tout `onclick` d'élément de tableau, lien présent ou non (`tableaux-inventory.test.ts:167-177`). **La garde ne prouve donc pas le lien** : retirer le lien *Voir* ne la rougirait pas ; ce sont les tests Vitest par page (T2, T3) qui le prouvent.
- **C-2. Le lien est un vrai lien** (`IconLink`, `href`), jamais un `<tr tabindex>` : la même règle que #1976 (`Tab` atteint le lien, `Entrée` l'ouvre, un lecteur d'écran l'annonce). **La ligne garde sa souris par `openFromRow`**, reprise de `supplier-invoices/+page.svelte:139-142` (une fonction par page, ou une aide partagée si le DRY la justifie à l'étape 0) : un clic venu d'un `a` ou d'un `button` de la ligne ne rappelle pas `goto`. Le nom accessible d'un avoir sans numéro suit la règle de la cellule : **numéro de l'avoir, ou `#id` à défaut** (`creditNoteNumber: string | null`, `credit-notes.types.ts:42` ; `credit-notes/+page.svelte:65`).
- **C-3. Libellés : trois clés neuves, dans les quatre locales** (fr-CH, de-CH, it-CH, en-CH : douze entrées). **Deux gardes à compte exact** : `i18n-keys.test.ts` (`sitesTotal`) et `lib/shared/i18n-un-repli-par-cle.test.ts` (`CLES_RELEVEES`, ci-dessous). Relu au catalogue fr-CH : aucune clé existante ne convient (`supplier-invoices-view-aria` et `invoice-list-view-aria` disent « la facture { $ref } » ; `common-actions` n'existe pas, et le dépôt écrit une clé *Actions* par écran : `invoice-col-actions` `messages.ftl:719`, `supplier-invoices-col-actions` `:3398`…). Variante la plus simple, retenue : **`credit-notes-view-aria`** (« Voir l'avoir { $ref } »), **`payment-batches-view-aria`** (« Voir le lot { $ref } », `$ref` = `#id`) et **une seule `common-actions`** (« Actions ») partagée par les deux colonnes, plutôt que deux clés `*-col-actions` identiques (DRY). Quatre sites d'appel neufs (un nom accessible et un en-tête par page) : **`sitesTotal` de `i18n-keys.test.ts` passe de 4337 à 4341** (`i18n-keys.test.ts:1506`), à recompter depuis la garde au développement (`expected … to be …`) ; fusions éventuelles comprises. **Seconde garde : `frontend/src/lib/shared/i18n-un-repli-par-cle.test.ts`** relève les clés par préfixes (dont `payment-batches-`) et exige `CLES_RELEVEES` exact (`:324`, **533** relevé) : `payment-batches-view-aria` (littéral, repli littéral) y entre, **533 → 534** (`credit-notes-` et `common-` n'y figurent pas), à recompter par la garde (`expected 534 to be 533`) ; ajouter au commentaire d'historique la ligne « Story 98-8 (#2061, #2062) : **533 → 534**, relevé par la garde (`expected 534 to be 533`) — `payment-batches-view-aria` », comme l'a fait la 98-4 (`:321-322`). La variante B (C-4) ne touche aucun libellé : le décompte reste +4. Le lint `lint-i18n-ownership` ne porte que sur `src/lib/features` (`scripts/lint-i18n-ownership.js`) : les routes n'y sont pas soumises.
- **C-4. Le tableau de l'échéancier reste masqué pendant toute relecture, et le focus revient au bouton trié** (décision de Guy du 2026-12-12, variante B, après le recyclage de la validation P2). `{#if loading}` (`due-dates/+page.svelte:549`) **ne change pas** : tri, filtres et règlement relisent la liste derrière « Chargement… », et aucun *Régler* n'est offert sur une liste non relue (`:107-108`). Ce que la page ajoute : quand la relecture vient d'un **tri** (clavier ou souris), `toggleSort` mémorise la colonne triée (`sortFocusCol`) avant que l'`$effect` n'appelle `load()` ; une fois la liste relue (`loading = false`) et `await tick()` (import de `svelte`, absent aujourd'hui), la page focalise le bouton de **cet** en-tête, retrouvé par un `data-testid` stable (`due-dates-sort-<colonne>`, passé à `Table.SortHead`, qui le pose sur le bouton), puis vide la mémoire. Cas sans bouton à focaliser (relecture en échec, liste vide, relecture supplantée par un autre chargement) : aucun focus forcé, la mémoire est vidée. Un tri n'est pas la seule cause d'une relecture : un filtre ou un règlement ne mémorise rien, donc ne déplace pas le focus. Le commentaire de `table-sort-head.svelte:10-11` (« la page garde le tableau affiché… ») est à nuancer au développement : il dit la règle des Factures, non celle de l'échéancier.

## Critères d'acceptation

1. **A** : à l'échéancier, `Tab` atteint chaque en-tête triable, `Entrée` et `Espace` trient, un second appui inverse le sens, `aria-sort` dit la colonne et le sens ; le tri, ses sens de départ et l'adresse sont ceux d'aujourd'hui.
1-bis. **A, le focus revient** : après un tri (`Entrée`, `Espace` ou clic sur un en-tête), **une fois la liste relue, le focus est sur le bouton de l'en-tête trié** ; la liste reste masquée pendant la relecture, comme aujourd'hui (« Chargement… », aucun *Régler* sur une liste non relue), et un filtre ou un règlement ne déplace pas le focus (C-4).
2. **B** : aux Avoirs, `Tab` atteint un lien *Voir* par ligne et `Entrée` ouvre l'avoir ; le clic sur la ligne l'ouvre toujours, **une seule fois** ; un clic (même `Ctrl`+clic) sur le lien ou son icône n'appelle pas `goto` de la ligne (C-2).
3. **C** : aux lots de paiement, idem.
4. Le nom accessible de chaque lien dit **quelle** ligne il ouvre (numéro de l'avoir, ou `#id` de l'avoir à défaut de numéro ; `#id` du lot).
4-bis. **Le focus se voit** : le lien *Voir* et l'en-tête triable au clavier portent l'anneau de `:focus-visible` (`app.css:173`) ; vérifié à la recette (capture).
5. Aucune violation axe sur les trois listes peuplées (test E2E par liste, voir § *Tests*).
6. Aucun défilement horizontal de la page à 1280 et 1024 px, dans les quatre langues (la colonne *Actions* ne pousse pas le tableau) : mesure E2E `scrollWidth <= clientWidth` sur les trois listes peuplées, aux deux largeurs ; les quatre langues se contrôlent à la recette visuelle (le texte de l'avoir et du lot varie par locale, pas la structure).
7. `tableaux-inventory.test.ts` : la ligne 87 (échéancier) est **retirée** ; les lignes 86 (avoirs) et 88 (lots) sont **réécrites** sur le modèle de la ligne 89 (`{ tr: 1 }` gardé, « le lien « Voir » de la ligne le double »), puisque la ligne reste cliquable (C-1) ; `TABLES_A_LA_MAIN` ne change pas. La garde ne prouvant pas le lien, AC2 et AC3 reposent sur les tests Vitest par page.
8. Le manuel dit ces règles (§ *Manuel*).
9. Les trois issues se ferment à la fusion de la release, non par un message de commit.

## Tâches

- [ ] **T0 — Étape 0** : relire au code les trois sites (lignes ci-dessus) et `table-sort-head.svelte` ; recompter les fichiers de `tableaux-inventory.test.ts` ; vérifier que les trois issues #2060, #2061 et #2062 sont ouvertes (milestone v0.27.0) ; recompter `sitesTotal` (4337) ; relever à nouveau le premier marqueur `% R` libre sur toutes les branches.
- [ ] **T1 — A** : tests Vitest rouges (en-têtes en `button`, `aria-sort`, `Entrée` appelle `toggleSort`, **le focus : « après un tri, le focus est sur le bouton de l'en-tête trié une fois la liste relue »** — lecture retenue par une promesse, puis libérée ; `document.activeElement` est le bouton `due-dates-sort-<colonne>` de la colonne triée, nœud retrouvé après relecture, car le tableau a été remonté ; modèle d'attente `invoices-list-page.test.ts:610-622`), puis `Table.SortHead` (avec `data-testid="due-dates-sort-<colonne>"`), `sortOf`, mémoire de la colonne triée avant `load()` et restauration du focus après `loading = false` et `await tick()` (C-4) ; `{#if loading}` **inchangé** ; E2E au clavier (`invoices_echeancier.spec.ts`).
- [ ] **T2 — B** : tests rouges (lien *Voir* nommé par ligne, y compris l'avoir sans numéro ; ligne cliquable, **une fois** ; clic et `Ctrl`+clic sur le lien ou son icône : `goto` non appelé, modèle `supplier-invoices-list-page.test.ts` « AC7 »), puis la colonne *Actions*, `IconLink` et `openFromRow`.
- [ ] **T3 — C** : idem pour les lots (nom « Voir le lot #id » ; une ligne portant la marque « fichier téléchargé » garde son lien).
- [ ] **T4 — Catalogues** : les trois clés de C-3 dans les quatre locales, `sitesTotal` (4337 recompté par la garde, +4 attendu) et `CLES_RELEVEES` de `lib/shared/i18n-un-repli-par-cle.test.ts` (533 recompté, 534 attendu, ligne d'historique ajoutée au commentaire).
- [ ] **T5 — Garde** : retirer la ligne 87 (échéancier) et réécrire les lignes 86 et 88 sur le modèle de la ligne 89 (C-1) dans `tableaux-inventory.test.ts`.
- [ ] **T6 — Manuel** : les règles de § *Manuel* (marqueurs, sort de R451), PDF de contrôle aplati, jamais commité.
- [ ] **T7 — Recette visuelle** : captures (§ *Recette visuelle*).
- [ ] **T7-bis — AC5 et AC6** : les deux E2E de § *Tests* (axe, absence de défilement horizontal).
- [ ] **T8 — Gate** : `scripts/test-fast.sh`, puis gate complet et E2E complet **au dernier commit de code** (CLAUDE.md § *Test Locally First*).

## Tests

- **Vitest** (fichiers existants à étendre, relevés le 2026-12-12) : `routes/(app)/credit-notes/credit-notes-list-page.test.ts`, `routes/(app)/payment-batches/payment-batches-page.test.ts` (`payment-batches-dates-page.test.ts` ne porte que les dates), `routes/(app)/invoices/due-dates/due-dates-page.test.ts`. Un test par site, qui rougit si on remet un `<th onclick>` ou un `<tr onclick>` sans lien ; ordre de tabulation (lien *Voir* après la dernière cellule de données) ; **AC1-bis** (focus rendu après un tri, T1) ; le test existant **A1-2** (`due-dates-page.test.ts:408-432`) reste tel quel et doit rester vert (la liste est toujours masquée pendant la relecture) ; **AC2** (un `goto`, clic et `Ctrl`+clic sur le lien) ; **AC4** (nom accessible, avoir sans numéro compris) ; garde `tableaux-inventory.test.ts` (AC7).
- **E2E** : `credit-notes.spec.ts`, `payment-batches.spec.ts` et `invoices_echeancier.spec.ts` existent (relevé : aucune ne charge `@axe-core/playwright` ; le modèle est `invoices.spec.ts:2, 258`) : y ajouter l'ouverture par `Tab` puis `Entrée` (avoirs, lots), le tri de l'échéancier par `Tab`/`Entrée` avec le focus qui reste, **AC5** (une vérification `AxeBuilder` par liste peuplée, sur trois tests) et **AC6** (`document.documentElement.scrollWidth <= clientWidth` à 1280 et 1024 px, par liste). Sélecteurs sur `data-testid` et ids (garde KF-043).
- **Mutations** (rouges sur assertion, jamais sur compilation) : lien *Voir* retiré de la ligne ; `onsort` non branché ; `aria-sort` posé sur la mauvaise colonne ; **la restauration du focus retirée** (la mémoire de la colonne ou le `focus()` après `tick()`) : le test « après un tri, le focus est sur le bouton de l'en-tête trié une fois la liste relue » rougit (AC1-bis) ; **garde `closest('a, button')` retirée de `openFromRow`** (AC2) ; `sortOf` qui inverse les sens.

## Recette visuelle

Un contrôle visible change (une colonne et ses icônes ; des en-têtes avec flèche de tri). Captures **thème clair**, 1280 px, mode Guidé et mode Expert, base de démonstration, hors dépôt (`kesh-gate-logs/e100/98-8/captures/`) : Avoirs avec la colonne *Actions* ; lots de paiement ; échéancier avec la flèche de tri sur chaque colonne triable, **dans le sens croissant et le sens décroissant** (flèche vers le haut, puis vers le bas) ; états `focus-visible` du lien et d'un en-tête ; **bulle d'aide de *Voir* au focus** ; une ligne de lot portant la marque « fichier téléchargé » ; un avoir sans numéro (`#id`) ; l'allure des quatre en-têtes triables à côté des cinq autres (C-1) ; langue allemande (largeurs). À joindre au Dev Agent Record et au prompt de la revue.

## Manuel

Règles visibles à écrire (`docs/manual/fr/chapitres/utilisateur/` ; DE, IT et EN viendront plus tard). **Marqueurs `% Rnnn`** : premier numéro libre relevé sur `HEAD` et toutes les branches `origin/*` le 2026-12-12 : **R1260** (maximum relevé : R1259, `plan-comptable.tex:46`) ; à relire au développement ; un marqueur par règle : R1260 (échéancier), R1261 (avoirs), R1262 (lots).

| Règle | Où |
|---|---|
| Échéancier : on trie en cliquant l'en-tête *Date*, *Échéance*, *Client* ou *Total TTC*, ou au clavier (*Tab* puis *Entrée* ou *Espace*) ; **sens de départ** : croissant pour *Date*, *Échéance* et *Client*, décroissant pour *Total TTC* (`toggleSort`, `due-dates/+page.svelte:287-297`) ; un second appui inverse le sens, une flèche le montre ; **tout tri ramène à la première page** ; la liste est relue derrière « Chargement… », puis le focus revient sur l'en-tête trié | `facturation.tex`, `\subsection{L'échéancier}` (`sec:echeancier`, l. 752), liste de règles où figure `% R451` |
| Avoirs : cliquer une ligne, ou son icône *Voir*, ouvre l'avoir ; au clavier, *Tab* puis *Entrée* sur l'icône ; l'icône est nommée par le numéro de l'avoir, ou `#id` s'il n'en a pas | `facturation.tex`, `\subsection{L'avoir}` (`sec:avoirs`, l. 1085) |
| Lots de paiement : idem, icône nommée « Voir le lot #id » | `factures-fournisseurs-et-paiements.tex`, section *Paiements par fichier pain.001* (`sec:paiements-fournisseurs`, l. 662-663) |

**Sort de R451** : la ligne « Cliquer l'en-tête *Total TTC* trie l'échéancier sur le total TVA comprise » (`facturation.tex:768`, `% R451`) **reste telle quelle** : c'est la règle du total TVA comprise, qu'on ne répète pas ; la règle de tri générale (quatre colonnes, sens, clavier, première page) s'écrit en **une ligne neuve** (`% R1260`) juste avant elle ; les avoirs prennent R1261, sans la contredire. Le chapitre des lots ne porte aucun marqueur `% R` aujourd'hui (`grep -c '^% R'` : 0 ; les marqueurs sont en fin de ligne) : on y en pose un (R1262, celui des lots), comme aux autres chapitres, pour que la règle se retrouve. Le chapitre des factures fournisseurs écrit déjà le tri de sa colonne (`factures-fournisseurs-et-paiements.tex:167`) : le modèle de phrase.

Le PDF se relit aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, motifs « échéancier », « trie », « avoir », « lot »). Manuel d'administration, brochure, fiche technique, site et README : `grep`, rien d'attendu. Un chapitre réécrit en langage clair (Epic 77) porte le style : phrases sans verbiage.

## Angles morts assumés

- **Le focus perdu quand *Suivant* s'éteint** (98-4) n'est pas traité ici (Q1).
- **Les 50 autres `<table>` écrits à la main** gardent leur allure et leurs défauts de clavier éventuels : un seul inventaire, celui de la garde.
- **Le tri n'est pas persistant au-delà de l'adresse** (comme aujourd'hui).
- **Le focus rendu après un tri n'est pas forcé quand il n'y a plus de bouton à focaliser** (relecture en échec, liste vide, relecture supplantée par un autre chargement) : le focus reste où le navigateur le met ; cas rare, sans effet sur les comptes ; écrit, non codé (décision de Guy du 2026-12-04).
- **Les quatre en-têtes triables de l'échéancier n'ont pas tout à fait l'allure des cinq autres** (`Table.Head` : `px-2 font-medium text-foreground`, C-1) ; capturé à la recette, résorbé par le déploiement du tableau commun.

## Questions au Project Lead (Guy)

- **Q1 — Le focus qui se perd quand *Suivant* s'éteint (`Pagination`), le prendre au solde à la place de B ou de C ?** C'est un défaut né de la 98-4 (angle mort écrit « sans issue, à tracer »), de même genre. **Il demande de choisir où va le focus** (sur *Précédent*, sur la liste ?) : un choix de comportement, d'où la question. **Recommandation : non**, rester sur A, B, C (gestes mécaniques, sans choix) ; si tu le veux, il remplace C, et nous proposons *Précédent* quand *Suivant* s'éteint et inversement.
- **Q2 — Le périmètre « dette » de l'epic : des défauts que la 98-4 a **nommés** mais qui ne sont pas **nés** de son code comptent-ils ?** Lecture retenue ici : oui, car la 98-4 les a laissés exprès au déploiement et la garde les porte comme dette. Sans cette lecture, le solde serait vide (le reste est du déploiement ou des cas rares écrits). **Tranchée par Guy le 2026-12-12 : oui, la story prend #2060, #2061 et #2062.**
- **Décision de Guy du 2026-12-12 (recyclage, validation P2)** : pour l'échéancier, **variante B** : on ne garde pas le tableau pendant les relectures (la garantie « aucun *Régler* sur une liste non relue » reste entière) ; le focus revient sur le bouton de l'en-tête trié une fois la liste relue (C-4). Plus de question ouverte à ce sujet.
- **Q3 — #1998 (P4, v0.27.0, liste vide au bord pointillé trop pâle) au solde ?** Née des stories 98-2 et 98-3, **déjà publiées** : hors du plafond de « la dette des stories de l'epic ». **Recommandation : non**, epic de nettoyage de la semaine.

## Hors solde, avec milestone proposé

| Issue | Raison | Milestone |
|---|---|---|
| #1897 (champ de date, 26 fichiers restants de la garde `dates-inventory`) | trop gros pour un solde : une story de déploiement par lot, avec revue | « Plus tard » (déjà) ; stories de déploiement à planifier |
| #2057 (calendrier déroulant) | fonction neuve | « Plus tard » (déjà) |
| #1369, #950 | défauts de comportement de `submit()` : une issue par story de correction | v0.27.0 (déjà), stories de correction |
| #1998 | née des stories 98-2/98-3 | v0.27.0 (déjà), epic de nettoyage |
| #1426, #426 | traduction du PDF des rapports ; règle comptable | « Plus tard » |
| Focus de `Pagination` | Q1 | — (issue à ouvrir si Q1 écarte le solde : P4, « Plus tard ») |
| Déploiements des 98-4, 98-5, 98-7 | une issue par écran ou par lot de 5 modules | « Plus tard », à ouvrir par l'orchestrateur |

## Splitting

Trois pages frontend, un composant existant, la garde `ui/` et le manuel : sous le seuil de cinq modules. Aucune dérogation.

## Notes de version

- Au clavier, l'échéancier se trie, et les listes d'avoirs et de lots de paiement s'ouvrent par une icône *Voir* (*Tab* puis *Entrée*).

## Fichiers touchés (à confirmer à l'étape 0)

`frontend/src/routes/(app)/invoices/due-dates/+page.svelte`, `…/credit-notes/+page.svelte`, `…/payment-batches/+page.svelte` ; tests Vitest de ces pages ; `frontend/src/lib/components/ui/tableaux-inventory.test.ts` ; catalogues i18n (quatre locales), `i18n-keys.test.ts` et `frontend/src/lib/shared/i18n-un-repli-par-cle.test.ts` ; le commentaire de `frontend/src/lib/components/ui/table/table-sort-head.svelte` (`:10-11`, à nuancer) ; `frontend/tests/e2e/credit-notes.spec.ts`, `payment-batches.spec.ts` et la spec de l'échéancier ; `docs/manual/fr/chapitres/utilisateur/facturation.tex` et `factures-fournisseurs-et-paiements.tex`. Pas de `CHANGELOG.md` (assemblé à l'intégration), pas de PDF.

## Dev Agent Record

(à remplir au développement)

## Change Log

- 2026-12-12 — Fiche rédigée (Sonnet 5.5, `bmad-create-story`) ; inventaire de la dette des cinq stories ; trois issues proposées (A, B, C), non encore ouvertes ; Q1 à Q3 posées au Project Lead. Validation à lancer (première passe complète, jamais ciblée).
- 2026-12-12 — **Validation P1 (Opus)** 0 CRITICAL / 2 HIGH / 4 MEDIUM / 8 LOW (tête `e4fa0cbee`, rapport `kesh-gate-logs/e100/98-8/validation-P1.md`) ; prémisses relues au code avant correction. **H1** : l'échéancier démontait son tableau à chaque relecture (`due-dates:549`, `:215`, `:263-275`) : C-4 neuf (modèle C-9 de la 98-4), AC1-bis, test de focus (T1), mutation `{#if loading}` remis. **H2** : AC7, C-1 et T5 réécrits : ligne 87 retirée, lignes 86 et 88 sur le modèle de la 89 (la garde compte tout `onclick`, `tableaux-inventory.test.ts:167-177`, et ne prouve pas le lien : les tests Vitest le prouvent). **M1** : `openFromRow` (`supplier-invoices:139-142`) nommée à la vérification préalable et à C-2, test du `Ctrl`+clic, mutation de la garde `closest`. **M2** : en-tête corrigé ; C-3 fixe trois clés (`credit-notes-view-aria`, `payment-batches-view-aria`, `common-actions` partagée, absente du catalogue), douze entrées, `sitesTotal` 4337 à 4341 (à recompter), lint d'ownership non applicable aux routes. **M3** : manuel : sens de départ par colonne, retour à la première page, focus ; R451 inchangée, règle neuve à part ; marqueurs R1260 à R1262 (R1259 maximum relevé). **M4** : AC5 et AC6 mappés à des E2E nommés (T7-bis), fichiers Vitest et specs existants nommés. **L1** `sortOf` nommée en A. **L2** prémisse de C-1 corrigée (`SortHead` n'exige pas `Table.Header`) ; écart d'allure des en-têtes accepté, angle mort assumé. **L3** nom accessible d'un avoir sans numéro : `#id` (C-2, AC4). **L4** AC4-bis (focus visible). **L5** T0 et entrée précédente : issues ouvertes (#2060 à #2062). **L6** section des lots nommée (`sec:paiements-fournisseurs`), marqueur posé au chapitre des lots. **L7** recette complétée (sens décroissant, bulle de *Voir* au focus, marque « fichier téléchargé », avoir sans numéro). **L8** angle mort assumé (*Régler* pendant la relecture). Aucun choix de périmètre tranché : Q1 à Q3 inchangées, Q2 reste ouverte à Guy. **Tendance** : 0/2/4/8. Passe suivante : **P2 complète, Sonnet**.
- 2026-12-12 — **Validation P2 (Sonnet)** 0 CRITICAL / 1 HIGH / 1 MEDIUM / 3 LOW (tête `4b957feb0`, rapport `kesh-gate-logs/e100/98-8/validation-P2.md`) ; prémisses relues au code avant correction (`due-dates/+page.svelte:549, :107-108, :327, :130` ; `invoices/+page.svelte:272` ; `i18n-un-repli-par-cle.test.ts:324` ; `due-dates-page.test.ts:408-432`). **H1 (recyclage, né de C-4 : garder le tableau pendant toute relecture défaisait « aucun *Régler* sur une liste non relue » et rougissait A1-2)** : au premier recyclage, variante simple proposée au Project Lead ; **Guy décide la variante B le 2026-12-12** : `{#if loading}` inchangé, liste masquée pendant toute relecture, et le focus revient sur le bouton de l'en-tête trié une fois la liste relue (mémoire de la colonne avant `load()`, `focus()` après `loading = false` et `await tick()`, `data-testid` stable). C-4, AC1-bis, T1, test Vitest de focus, mutation (restauration du focus retirée), § *Ce qui ne change pas* et § *Angles morts* réécrits ; l'angle mort « *Régler* cliquable pendant la relecture » est retiré ; A1-2 ne change pas (dit). **M1** : garde `lib/shared/i18n-un-repli-par-cle.test.ts` nommée (C-3, T4, Fichiers touchés), `CLES_RELEVEES` 533 → 534 (`payment-batches-view-aria`), ligne d'historique à ajouter. **L1** : `sortOf` des Factures est à `invoices/+page.svelte:272` (non `:466`). **L2 et L3** sans objet avec la variante B (`grep -nF "Régler"` et `"filtre"` : plus aucune phrase ne parle d'un tableau gardé pendant la relecture ; les filtres et le règlement ne changent pas). **Q2** tranchée : oui, #2060, #2061 et #2062. `sitesTotal` : +4 inchangé (la variante B ne touche aucun libellé). **Tendance** : P1 0/2/4/8, P2 0/1/1/3. Passe suivante : **P3 complète (Opus)**, la remédiation touchant du code de production prévu (une page).
