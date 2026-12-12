# Story 98.8 — Solde de l'Epic 100 : trois listes qu'on ne parcourt pas encore au clavier

Status: drafted

Epic 100 (« Socle de l'interface, suite », `epic-100` de `sprint-status.yaml`), story de solde (CLAUDE.md § *Priorités des défauts* : « une story de solde à la fin de chaque epic, seulement la dette des stories de l'epic, plafonnée par un nombre d'issues fixé au kickoff » ; plafond : **trois issues**, décision de Guy du 2026-12-08, `planning-artifacts/epic-98-socle-interface.md` l. 42 et Q5). Release visée : v0.27.0 (numéro provisoire). **Aucune migration, aucun changement d'API, aucune règle comptable.** Aucun libellé neuf attendu (voir C-3).

Issues retenues : trois issues, une par problème, nommées **A**, **B**, **C** ci-dessous, ouvertes par l'orchestrateur le 2026-12-12 : **A = #2060** (Échéancier, tri au clavier), **B = #2061** (Avoirs, ligne au clavier), **C = #2062** (Paiements fournisseurs, ligne de lot au clavier) ; bug, P3, milestone v0.27.0. Même défaut que **#1975** et **#1976** (98-4), sur trois écrans que la 98-4 a laissés au déploiement (`tableaux-inventory.test.ts:86-88`).

## Story

En tant que **personne qui tient ses comptes dans Kesh et qui travaille au clavier**,
je veux **trier l'échéancier, ouvrir un avoir et ouvrir un lot de paiement sans la souris**,
afin de **n'avoir plus de liste de factures, d'avoirs ou de paiements qu'un clavier ne sache parcourir**.

## Vérification préalable

Faite le 2026-12-12 sur `cf1151370` (tête de `epic/100-socle-interface-suite`, 98-4 à 98-6 et 100-1 fusionnées ; 98-7 close). À refaire à l'étape 0 du développement.

- **Les trois défauts sont vrais au code** : `routes/(app)/invoices/due-dates/+page.svelte:559-570` (quatre `<th onclick>` : ni `Tab`, ni `Entrée`, ni `aria-sort`) ; `routes/(app)/credit-notes/+page.svelte:60-63` et `routes/(app)/payment-batches/+page.svelte:343-346` (un `<tr onclick={() => goto(…)}>` : la ligne ne reçoit pas le focus, et aucun lien ne mène à la page). La garde les écrit comme dette : `tableaux-inventory.test.ts:86-88`.
- **Aucune issue ne les couvre** (`gh issue list --state all --search`, mots « Échéancier tri clavier », « Avoirs ligne clavier », « Paiements fournisseurs clavier ligne », « focus Suivant Précédent », « déploiement formulaire erreur champ » : seules #1975 et #1976, les modèles, ressortent). La 98-4 les nomme dans § *À tracer par l'orchestrateur* (« une issue par problème, si le Project Lead en est d'accord »).
- Les outils existent : `Table.SortHead` (`lib/components/ui/table/table-sort-head.svelte`, `aria-sort`, `Entrée` et `Espace`) pour **A** ; le motif des Factures fournisseurs pour **B** et **C** (`IconLink` « Voir » dans une dernière colonne, la ligne restant cliquable à la souris : `supplier-invoices/+page.svelte:336-377`).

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

- **A — « Échéancier des factures : le tri des colonnes ne se fait pas au clavier »** (`routes/(app)/invoices/due-dates/+page.svelte`). Les quatre `<th onclick>` (Date, Échéance, Client, Total TTC) deviennent des `Table.SortHead` (`direction` lue de `sortBy`/`sortDirection`, `onsort` rappelle `toggleSort`). Le tableau passe sur `Table.*` pour le seul en-tête si le reste du `<table>` ne s'y prête pas (voir C-1). Modules : composants `ui/table` (utilisé, non modifié) et la page.
- **B — « Avoirs : une ligne ne s'ouvre pas au clavier »** (`routes/(app)/credit-notes/+page.svelte`). Ajout d'une colonne *Actions* avec `IconLink` *Voir*, nom accessible « Voir l'avoir { $ref } » ; la ligne reste cliquable à la souris. Modules : la page.
- **C — « Paiements fournisseurs : une ligne de lot ne s'ouvre pas au clavier »** (`routes/(app)/payment-batches/+page.svelte`). Idem pour les lots : « Voir le lot #{ $id } ». Modules : la page.

### Pourquoi ces trois, et pas d'autres

Petites (une page chacune, composants existants), sans règle métier, sans migration, sans API, dans le module que l'epic a refait (le tableau commun de la 98-4), et la dette que la 98-4 elle-même a écrite à la garde. **B et C pèsent le même geste ; A un composant déjà livré.** Ordre de passage si l'échéance presse : C (le lot de paiement est ce que Guy utilise : pain.001), A, B.

## Ce qui ne change pas

Le tri par défaut, les paramètres d'adresse (`sortBy`, `sortDirection`), l'API, les routes, les droits, les statuts, les montants et dates affichés, la pagination, les filtres, le clic souris sur une ligne (l'ouverture reste celle d'aujourd'hui), les libellés d'en-tête existants.

## Décisions de conception

- **C-1. On ne reprend pas le tableau entier.** Seul ce qui rend le clavier possible change : les en-têtes de A, une colonne de plus en B et C. Le passage de ces `<table>` à `Table.*` entier (densité, `scope="col"`) est du déploiement de la 98-4 et ne se fait pas ici ; si `Table.SortHead` exige `Table.Header`, A passe **tout le tableau de l'échéancier** à `Table.*` et le dit au Dev Agent Record. Dans les trois cas, `tableaux-inventory.test.ts` se met à jour (les lignes 86-88 se retirent, la table des fichiers se raccourcit).
- **C-2. Le lien est un vrai lien** (`IconLink`, `href`), jamais un `<tr tabindex>` : la même règle que #1976 (`Tab` atteint le lien, `Entrée` l'ouvre, un lecteur d'écran l'annonce).
- **C-3. Libellés.** On réutilise la clé du *Voir* des Factures fournisseurs si son texte convient (`supplier-invoices-view-aria` porte « la facture { $ref } » : **pas réutilisable tel quel**) ; deux clés neuves au plus, dans les **quatre locales** (`credit-notes-view-aria`, `payment-batches-view-aria`) et la colonne *Actions* (`common-actions` s'il existe : relire au catalogue). Compteur `sitesTotal` de `i18n-keys.test.ts` à recompter depuis la source.

## Critères d'acceptation

1. **A** : à l'échéancier, `Tab` atteint chaque en-tête triable, `Entrée` et `Espace` trient, un second appui inverse le sens, `aria-sort` dit la colonne et le sens ; le tri et l'adresse sont ceux d'aujourd'hui.
2. **B** : aux Avoirs, `Tab` atteint un lien *Voir* par ligne et `Entrée` ouvre l'avoir ; le clic sur la ligne l'ouvre toujours.
3. **C** : aux lots de paiement, idem.
4. Le nom accessible de chaque lien dit **quelle** ligne il ouvre (numéro de l'avoir, ou `#id` du lot).
5. Aucune violation axe sur les trois listes peuplées.
6. Aucun défilement horizontal de la page à 1280 et 1024 px, dans les quatre langues (la colonne *Actions* ne pousse pas le tableau).
7. `tableaux-inventory.test.ts` n'écrit plus ces trois dettes (les lignes 86-88 retirées, la table de la garde recomptée depuis la source).
8. Le manuel dit ces règles (§ *Manuel*).
9. Les trois issues se ferment à la fusion de la release, non par un message de commit.

## Tâches

- [ ] **T0 — Étape 0** : relire au code les trois sites (lignes ci-dessus) et `table-sort-head.svelte` ; recompter les fichiers de `tableaux-inventory.test.ts` ; ouvrir les trois issues si l'orchestrateur ne l'a pas fait (**5 s au moins entre deux créations**, `gh api rate_limit` avant) et poser leurs numéros ici.
- [ ] **T1 — A** : tests Vitest rouges (en-têtes en `button`, `aria-sort`, `Entrée` appelle `toggleSort`), puis `Table.SortHead` ; E2E d'une touche au clavier.
- [ ] **T2 — B** : tests rouges (lien *Voir* nommé par ligne, ligne cliquable), puis la colonne *Actions* et `IconLink`.
- [ ] **T3 — C** : idem pour les lots.
- [ ] **T4 — Catalogues** : clés des quatre locales, `sitesTotal`, garde i18n.
- [ ] **T5 — Garde** : retirer les trois lignes de dette de `tableaux-inventory.test.ts`.
- [ ] **T6 — Manuel** : les trois règles (§ *Manuel*), PDF de contrôle aplati, jamais commité.
- [ ] **T7 — Recette visuelle** : captures (§ *Recette visuelle*).
- [ ] **T8 — Gate** : `scripts/test-fast.sh`, puis gate complet et E2E complet **au dernier commit de code** (CLAUDE.md § *Test Locally First*).

## Tests

- **Vitest** : un test par site, qui rougit si on remet un `<th onclick>` ou un `<tr onclick>` sans lien ; test de l'ordre de tabulation (lien *Voir* après la dernière cellule de données).
- **E2E** : `credit-notes.spec.ts` et `payment-batches.spec.ts` existent : y ajouter l'ouverture par `Tab` puis `Entrée` ; le tri de l'échéancier par `Tab`/`Entrée` dans la spec des factures ou une spec neuve nommée au développement. Sélecteurs sur `data-testid` et ids (garde KF-043).
- **Mutations** (rouges sur assertion, jamais sur compilation) : lien *Voir* retiré de la ligne ; `onsort` non branché ; `aria-sort` posé sur la mauvaise colonne.

## Recette visuelle

Un contrôle visible change (une colonne et ses icônes ; des en-têtes avec flèche de tri). Captures **thème clair**, 1280 px, mode Guidé et mode Expert, base de démonstration, hors dépôt (`kesh-gate-logs/e100/98-8/captures/`) : Avoirs avec la colonne *Actions* ; lots de paiement ; échéancier avec la flèche de tri sur chaque colonne triable ; états `focus-visible` du lien et d'un en-tête ; langue allemande (largeurs). À joindre au Dev Agent Record et au prompt de la revue.

## Manuel

Règles visibles à écrire (`docs/manual/fr/chapitres/utilisateur/` ; premier numéro `% Rnnn` libre, relu sur toutes les branches ; DE, IT et EN viendront plus tard) :

| Règle | Où |
|---|---|
| Échéancier : on trie en cliquant l'en-tête Date, Échéance, Client ou Total TTC, ou au clavier (*Tab* puis *Entrée* ou *Espace*) ; un second appui inverse le sens | `facturation.tex`, § échéancier |
| Avoirs : cliquer une ligne, ou son icône *Voir*, ouvre l'avoir ; au clavier, *Tab* puis *Entrée* sur l'icône | `facturation.tex`, § avoirs |
| Lots de paiement : idem | `factures-fournisseurs-et-paiements.tex`, § lots |

Le PDF se relit aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, motifs « échéancier », « trie », « avoir », « lot »). Manuel d'administration, brochure, fiche technique, site et README : `grep`, rien d'attendu. Un chapitre réécrit en langage clair (Epic 77) porte le style : phrases sans verbiage.

## Angles morts assumés

- **Le focus perdu quand *Suivant* s'éteint** (98-4) n'est pas traité ici (Q1).
- **Les 50 autres `<table>` écrits à la main** gardent leur allure et leurs défauts de clavier éventuels : un seul inventaire, celui de la garde.
- **Le tri n'est pas persistant au-delà de l'adresse** (comme aujourd'hui).

## Questions au Project Lead (Guy)

- **Q1 — Le focus qui se perd quand *Suivant* s'éteint (`Pagination`), le prendre au solde à la place de B ou de C ?** C'est un défaut né de la 98-4 (angle mort écrit « sans issue, à tracer »), de même genre. **Il demande de choisir où va le focus** (sur *Précédent*, sur la liste ?) : un choix de comportement, d'où la question. **Recommandation : non**, rester sur A, B, C (gestes mécaniques, sans choix) ; si tu le veux, il remplace C, et nous proposons *Précédent* quand *Suivant* s'éteint et inversement.
- **Q2 — Le périmètre « dette » de l'epic : des défauts que la 98-4 a **nommés** mais qui ne sont pas **nés** de son code comptent-ils ?** Lecture retenue ici : oui, car la 98-4 les a laissés exprès au déploiement et la garde les porte comme dette. Sans cette lecture, le solde serait vide (le reste est du déploiement ou des cas rares écrits). **Recommandation : oui.**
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

Trois pages frontend, un composant existant : sous le seuil de cinq modules. Aucune dérogation.

## Notes de version

- Au clavier, l'échéancier se trie, et les listes d'avoirs et de lots de paiement s'ouvrent par une icône *Voir* (*Tab* puis *Entrée*).

## Fichiers touchés (à confirmer à l'étape 0)

`frontend/src/routes/(app)/invoices/due-dates/+page.svelte`, `…/credit-notes/+page.svelte`, `…/payment-batches/+page.svelte` ; tests Vitest de ces pages ; `frontend/src/lib/components/ui/tableaux-inventory.test.ts` ; catalogues i18n (quatre locales) et `i18n-keys.test.ts` ; `frontend/tests/e2e/credit-notes.spec.ts`, `payment-batches.spec.ts` et la spec de l'échéancier ; `docs/manual/fr/chapitres/utilisateur/facturation.tex` et `factures-fournisseurs-et-paiements.tex`. Pas de `CHANGELOG.md` (assemblé à l'intégration), pas de PDF.

## Dev Agent Record

(à remplir au développement)

## Change Log

- 2026-12-12 — Fiche rédigée (Sonnet 5.5, `bmad-create-story`) ; inventaire de la dette des cinq stories ; trois issues proposées (A, B, C), non encore ouvertes ; Q1 à Q3 posées au Project Lead. Validation à lancer (première passe complète, jamais ciblée).
