# Story 116-4b : solde de l'Epic 116 — une liste des propositions lisible

Status: in-progress

*Rédigée le 2026-12-29, sur le code relu à `60e0f0882` (branche des loyers) et comparé à la 0.32.0 en intégration
(`08dea5c20`). Née de la coupe de la 116-4 (Change Log). Validation terminée, trois passes.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md` (plafond du solde, décidé : quatre issues ; la 116-4a et la
116-4b en portent une chacune). Issue : **#2278**. Commits : `refs #2278`, aucun mot-clé de fermeture. **Ni migration, ni règle
métier, ni changement d'API.** Release : celle des loyers.

**Dépend de** : la 116-2b close (elle modifie le même fichier) et la reprise de la 0.32.0. Elle n'attend ni la 80-3, ni la 116-4a.

## Récit

En tant que petit bailleur,
je veux lire sans effort la liste des paiements proposés,
afin d'accepter les loyers reçus en sachant ce que j'accepte.

## État des lieux (relu au code)

**P** = `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte`.

- Table écrite à la main, en-têtes sans `scope`, colonne de sélection sans nom (P 1261-1275) ; liste vide en simple paragraphe (P 1155).
- Six sites de couleur brute dans P : compteur de réussite (1130), erreur de lecture (1154), pastilles *Règle* (1377) et *Facture
  fournisseur* (1419), « déjà comptabilisée » (1785), titre « Échecs partiels » (1901) ; et tout `ScoreBadge.svelte`.
- Jusqu'à quatre boutons de texte de 12 px à la suite (P 1641-1700).
- `ScoreBadge.test.ts` recopie la formule des seuils au lieu de rendre le composant : changer un seuil le laisse vert.
- `ui/table` pose déjà `scope="col"` sur ses en-têtes, mais aussi `whitespace-nowrap` sur chaque cellule (`table-cell.svelte`), et
  enveloppe la table d'un conteneur qui défile (`overflow-x-auto`, `table.svelte`). Le panneau *Traiter l'écart* est **dans** une ligne (P
  1733-1756) et sa liste de comptes est en `absolute` : elle y serait coupée. Le dépôt connaît le piège (`TransactionSplitModal.svelte`, #1181).
- `Notice` n'a que deux tons, `erreur` et `attention`, et enveloppe son texte dans un `<p>` : ni une réussite, ni une liste n'y entrent.

## Décisions de la fiche

- **D1** — Cible de chaque site de couleur :

| Site | Cible |
|---|---|
| compteur de réussite | texte, jeton `text-success` |
| erreur de lecture, échec d'un geste | `Notice` `erreur`, tels que la 0.32.0 les a faits |
| pastille *Règle* | `StatusBadge` `info` |
| pastille *Facture fournisseur* | `StatusBadge` `warning` |
| « déjà comptabilisée » | `Notice` `attention`, `id` et `data-testid` gardés |
| titre « Échecs partiels » | texte, jeton `text-error` ; la liste ne change pas |
| score | `StatusBadge` : D3 |
| *Accepter* (`text-white`, 1167) et *Rejeter*, au-dessus de la liste | composant `Button`, plein et `outline` ; *Afficher aussi les plus anciennes* reste en l'état |

  L'inventaire des pastilles range *Règle*, *Facture fournisseur* et le score parmi les « étiquettes », hors de `StatusBadge`. Elles y passent
  quand même : ce sont les dernières couleurs brutes de l'écran, et le composant donne leurs tons sans en créer un autre.

- **D2** — Les gestes d'une ligne **restent des boutons à texte** : ils sont rares, et la charte (BO5) les veut en toutes lettres. Ils passent au
  composant `Button` et se rangent dans la dernière colonne, dans un bloc `flex flex-wrap`. Un `Button` éteint ne reçoit plus la souris :
  leur bulle `title` est retirée, la raison restant lisible dans l'avis sous la ligne, que `aria-describedby` désigne. Ni menu « Plus », ni icône. L'issue parle de TA9 : la PR qui la ferme le dit.
  Forme (passe 2 de la revue de code) : `variant="link"`, `size="xs"`, `px-0` — sans cadre (BO2), pour que la place aille au texte à
  comparer. **Écart à AC9 de la charte** : la cible fait 24 px de haut (le minimum WCAG), et non 32 px (Expert) ou 44 px (Guidé) ; la
  densité de la liste passe avant.
- **D3** — Score : 90 % et plus en vert, de 70 à 89 % en jaune, au-dessous en rouge, **comme aujourd'hui** (tons `success`, `warning`,
  `danger`). Ni les seuils ni le sens des couleurs ne changent.
- **D4** — **Toutes les cellules sauf date, montant et score passent à la ligne** (`whitespace-normal`, patron de la liste des baux), lignes de
  panneaux et d'avis (`colspan`) comprises.
- **D5** — La table est enveloppée d'un `<div class="[&>[data-slot=table-container]]:overflow-visible">` : la liste des comptes du panneau d'écart
  n'est pas rognée. Le composant commun ne change pas.

## Critères d'acceptation

1. La table est `ui/table`, chaque en-tête a `scope="col"`, la colonne de sélection a un nom lisible par un lecteur d'écran.
2. *Contrepartie* et *Proposition* passent à la ligne. À 1280 px, une proposition à phrase longue (loyer à choisir, code TVA, écart) n'élargit
   pas la page : `main.scrollWidth <= main.clientWidth`. C'est `main` qui défile, jamais le document.
3. La liste vide est un `EmptyState`, au même texte.
4. Plus aucune couleur brute dans P ni dans `ScoreBadge.svelte` ; chaque site a la cible de D1.
5. Les gestes de ligne gardent leur libellé, leur ordre, leurs conditions, leur raison d'être éteints (l'avis sous la ligne) et leur
   `data-testid`.
6. Les scores 90, 89, 70 et 69 % rendent les tons vert, jaune, jaune, rouge, éprouvés sur le composant **rendu**.
7. Accepter, rejeter, choisir une facture, confirmer un client : même comportement ; les specs E2E `reconciliation-*` passent sans changer
   d'attente métier.
8. **#2279 tient après la fusion** : une liste illisible montre l'avis et *Réessayer* ; l'échec d'un geste (`gestureError`) laisse la liste affichée.
9. **#2281 tient après la fusion** : dans le panneau d'écart (`GapTreatmentPanel.svelte`), *Annuler* puis *Confirmer*, à droite, en `Button` ;
   le compte de l'écart est dans un `FormField`.
10. Panneau d'écart ouvert sur la **dernière** ligne : la liste des comptes se voit en entier, au besoin en faisant défiler la page ; le tableau
    ne la coupe pas.

## Tâches

- [x] **T0 — Reprise.** Après la 0.32.0 et la 116-2b, relire les lignes citées. **Contrôler que la fusion a gardé les deux corrections** : AC 8
  dans P (la branche des loyers porte encore l'ancienne forme, 1153-1154) et AC 9 dans `GapTreatmentPanel.svelte`, avec leurs tests.
- [x] **T1 — Tests d'abord, rouges** : P (AC 1 à 5), avec une sonde des couleurs brutes dont on prouve qu'elle voit un cas posé exprès ;
  `ScoreBadge.test.ts` récrit en test de rendu (AC 6).
- [x] **T2 — Table, vide, cellules** (AC 1 à 3).
- [x] **T3 — Couleurs, pastilles, score, boutons** (AC 4 à 6).
- [x] **T4 — Inventaires** recomptés : `tableaux-inventory.test.ts` (P en sort), `notice-inventory.test.ts`,
  `pastilles-inventory.test.ts` (P et `ScoreBadge` sortent de la table `RESTE`), `sitesTotal`.
- [x] **T5 — Mutations**, chacune rouge : seuil du score déplacé ; `scope` retiré ; nom de la colonne de sélection retiré ; couleur brute
  remise ; raison d'un bouton éteint retirée ; cellule de texte laissée sur une ligne ; *Réessayer* retiré.
- [ ] **T6 — E2E** : toutes les specs `reconciliation-*`, et un contrôle neuf de l'AC 10, rouge sans l'enveloppe de D5 :
  `toBeInViewport({ ratio: 1 })` sur la liste après défilement, ou clic sur la dernière option. `toBeVisible` passerait sur une liste coupée.
  L'AC 2 se mesure de même dans le navigateur.
- [x] **T7 — Manuel**, `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` (le `.tex` seul) : les trois couleurs du score, leurs
  seuils, et qu'un score faible demande une vérification, non une correction. Contrôler ce que le chapitre dit déjà des pastilles.
- [ ] **T8 — Recette visuelle**, thème clair, base de démonstration, captures hors du dépôt, avant et après, à 1280 px : proposition par règle,
  facture fournisseur, loyer ambigu, phrase longue, déjà comptabilisée, les trois scores, réussite, échecs partiels, liste vide, liste
  illisible, panneau d'écart, sa liste de comptes ouverte sur la dernière ligne.
- [ ] **T9 — Gates** : ciblés pendant la boucle ; gate complet et E2E complet au dernier commit de code.

Deux modules : `features/reconciliation`, `kesh-i18n` ; aucun composant commun ne change.

## Écarts laissés

- Pagination : #695.

## Issues de l'epic non retenues

| Issue | État | Raison |
|---|---|---|
| #2279, #2281 | **corrigées** dans la 0.32.0 (120-6a, 120-7b) | Contrôle à la reprise (AC 8, 9). |
| #2047 | **corrigée** dans la 0.32.0 (120-3) | À fermer avec elle. |
| #2280 | présente | *Régler des factures…* (`GroupSettlementModal.svelte`, 1519 lignes) : un chantier, pas un solde. Reste telle quelle pour cette release (réponse de l'orchestrateur, 2026-12-29). |
| #76 | présente en partie | Le choix entre plusieurs loyers y répond pour les loyers seulement. |
| #2218, #2333, #2334 | présentes | TVA : au contributeur de la TVA. |

## Angles morts assumés

- **A1** — Sur un écran étroit, la page défile de côté, comme aujourd'hui.
- **A2** — L'avis « déjà comptabilisée » est un `role="status"`, le rôle que `Notice` impose au ton `attention` : présent dès l'affichage de la
  liste, il peut être annoncé en rafale, ou pas du tout, selon le lecteur d'écran. Le bouton éteint le désigne de toute façon.

## Hors périmètre

Toute règle de rapprochement ; les fenêtres de la réconciliation ; le règlement depuis une facture (116-4a) ; le serveur.

## Question au Project Lead, qui ne bloque pas

- **Q1** — Un score sous 70 % est **rouge**. Le passer en **gris**, car une ressemblance faible n'est pas une erreur ? La story garde le
  rouge sans réponse ; un oui change un ton, un test, la phrase du manuel et les notes de version.

## Notes de version

- La liste des propositions de réconciliation est plus lisible : les textes longs passent à la ligne, et les couleurs sont celles du reste de Kesh.

## Dev Agent Record

### Modèle

Claude Opus 5.6.

### T0 — reprise (tête `260c916cd`)

- AC 8 : P porte l'avis `reconciliation-error` avec *Réessayer* et `gestureError` hors des branches de la liste ; cinq tests « un échec garde la
  liste (120-6a, #2279) ». AC 9 : `GapTreatmentPanel.svelte` a *Annuler* puis *Confirmer* en `Button`, à droite, et son compte dans un
  `FormField` ; deux tests (120-7b). Rien n'était à refaire.

### Contrôles joués sur la station, le 2026-12-29

- **Tests d'abord** : 21 rouges avant le code, sonde des couleurs brutes verte.
- **Vitest complet**, `npm run check` (0 erreur), `lint-i18n-ownership`, `npm run build` : verts avant la revue de code ; les contrôles d'après sont donnés passe par passe plus bas.
- **`textes_coherents`** et **`kesh-i18n`** (nextest) : verts.
- **Mutations**, chacune rouge puis restaurée : seuil 90 → 89, seuil 70 → 69, `scope` retiré, `scope="row"`, nom de la colonne de sélection
  retiré, couleur brute remise, `aria-describedby` d'un bouton éteint retiré, `id` de l'avis retiré, contrepartie, proposition et lignes fusionnées
  laissées sur une ligne, *Réessayer* retiré (caché), enveloppe de D5 retirée. Une première écriture de « `scope` retiré » (`scope={undefined}`) survivait :
  le composant y remet son défaut, elle ne mutait rien ; rejouée avec `scope={null}`.

**Non joués** : l'E2E (AC 2 et AC 10 mesurés au navigateur, specs existantes), les captures, le gate complet, la construction du manuel. Le poste serveur est
prêt : `kesh-gate-logs/s116-4b/poste-116-4b.sh` (port 3166). Il rejoue l'AC 10 sans l'enveloppe de D5, qui doit rougir, et prend les captures
« avant » sur l'ancien écran.

### Revue de code, passe 2 — densité (M1, L1 à L4)

- **Gestes de ligne** : `Button` `link`, `xs` (24 px), `px-0`, à la place de `outline` `sm` ; la charte admet un bouton discret (BO2) et demande
  des boutons en texte (BO5). `pr-4` retiré : `ui/table` pose la gouttière (16 px). Aucune largeur posée sur la colonne des actions.
- **Mesures**, le 2026-12-29 (reprises à la passe 3), à 1280 px, Chromium sur `vite dev` sans serveur, API interceptée, police Inter chargée,
  données de la spec, en français. Mode **Guidé** (celui de l'E2E et des captures, table de 1008 px) sauf mention ; Contrepartie / Proposition /
  Actions, puis hauteurs de ligne :

  | | avant la story | retenu | retenu, mode Expert (1024 px) |
  |---|---|---|---|
  | lignes simples (scores) | 132 / 255 / 346 ; 40 px | 137 / 254 / 343 ; **57 px** | 138 / 259 / 354 ; 57 px |
  | formes longues | 161 / 348 / 208 ; 60 à 256 px | 156 / 297 / 260 ; 81 à 281 px | 158 / 306 / 265 ; 81 à 281 px |

  Marge du second rang de boutons sur une ligne simple : **8 px** en Guidé, 18,7 px en Expert. Elle était de 0,55 px en Guidé à la passe 2
  (`gap-x-3`) et de 2,7 px avec `gap-x-2` seul : la colonne des actions perd en plus sa marge de droite (`pr-0`), au bord de la table. Aucune
  largeur posée, les colonnes de texte non touchées.
- **Écart assumé** : sur les formes longues, *Proposition* reste 51 px sous sa largeur d'avant la story en Guidé, et les gestes tiennent sur
  trois rangs. Deux rangs partout demandent une colonne d'environ 345 px, l'ancien écran en donnait 208 (trois rangs lui aussi). Une largeur
  fixée (`w-[22rem]`, mesurée à la passe 2, mode Expert) tenait deux rangs, au prix de 64 px de *Proposition* et de la communication coupée.
- **En allemand**, les gestes tiennent sur trois rangs même sur une ligne simple (calcul de la revue, passe 3 : environ 400 px nécessaires ;
  non mesuré au navigateur) ; rien ne déborde.
- **L1** : pas de filet entre une ligne et son avis ou son panneau. **L2** : l'AC 10 et la recette défilent `main` puis le document. **L3** :
  nom de quatre fois quarante-huit caractères dans le panneau de choix ; sans la correction, le débordement mesuré est de 424 px. **L4** :
  « jaune ».
- La spec ajoute un contrôle : une ligne simple a 60 px au plus (mode Guidé). Non jouée au serveur : E2E et captures restent à faire (T6, T8).

### Contrôles après la passe 3, le 2026-12-29, sur la station, au commit de code `f296a5052`

- Vitest complet : 13378 sur 13378, 717 fichiers. `npm run check` : 0 erreur, 32 avertissements. `lint-i18n-ownership` : vert.
- Binaire `ReconciliationProposals.test.ts` : 237 sur 237 ; mutations rouges puis restaurées : filet retiré d'un panneau (écart, choix) au-dessus
  d'un avis, filet remis sous la ligne au panneau d'écart, `px-0` sur le montant, `px-0` sur les actions.
- Non rejoués : `npm run build`, Rust, E2E, captures, gate complet.

### Choix et écarts

- **Le manuel dit « jaune »**, non « orange » : c'est le mot qu'il emploie déjà pour ce ton (*En retard*, chapitre Facturation) ; fond `#fde68a`.
- **Le manuel promettait la bulle** que D2 retire (« la souris posée sur le bouton en redit la raison ») : phrase corrigée.
- **`reconciliation-already-booked-provider.spec.ts`** attendait cette bulle (`title`) : il attend désormais la description du bouton. Seule attente d'une
  spec existante qui change.
- **Gestes de ligne** : `Button` (forme revue à la passe 2, ci-dessus). La bulle d'aide de *Régler des factures…*, bouton actif, reste.
- **Test du libellé d'une règle (56-3)** : il comparait les blancs du source ; il compare le texte lu, l'indentation du fichier ayant changé.
- **AC 10** : le test fait défiler `main`, non la liste (`scrollIntoView` ferait défiler aussi un conteneur qui coupe, et passerait à tort).
- **Données des captures** : inventées, servies par interception (affichage seul) ; l'AC 10 tourne sur de vraies données.
- **Clé neuve** : `reconciliation-cols-select`, quatre langues ; `sitesTotal` 7164 → 7165.

### Fichiers

`ReconciliationProposals.svelte` et `.test.ts`, `ScoreBadge.svelte` et `.test.ts`, `already-booked.ts` (commentaire) ; `tableaux-`, `notice-`,
`pastilles-inventory.test.ts`, `i18n-keys.test.ts` ; quatre `messages.ftl` ; `reconciliation-bancaire.tex` ; `reconciliation-list-readable.spec.ts` (neuf),
`reconciliation-already-booked-provider.spec.ts`.

## Change Log

- 2026-12-29 : **revue de code terminée en quatre passes** (CRITICAL/HIGH/MEDIUM/LOW) : Sonnet 0/0/1/5, Opus 0/0/1/4, Opus 0/0/1/6, Sonnet 0/0/0/2 ; les deux derniers LOW (exemption `pr-0` refusée aux avis et aux panneaux, phrase de la fiche) corrigés. Restent l'E2E sur cette tête, les captures et le gate complet, avec l'intégration.
- 2026-12-29 : revue de code, passe 3 (Opus, ciblée) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW, tous traités. M1 : `gap-x-2` et `pr-0` sur les
  actions, remesurés en mode Guidé. L1, L2 : écarts dits ci-dessus et en D2 ; L3 : filets testés ; L4, L5 : texte ; L6 : *Contrôles*. Du code de
  production a changé : une passe ciblée reste à faire.
- 2026-12-29 : revue de code, passe 2 (ciblée) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW, tous traités (Dev Agent Record, *Revue de code,
  passe 2*). La dernière remédiation touche du code de production : une passe ciblée reste à faire.
- 2026-12-29 : revue de code, passe 1 (Sonnet, complète) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW. M1 : la spec de recette ferme la liste des comptes
  avant *Annuler*. L1 : un mot insécable se coupe aussi dans les panneaux et l'avis. L2 : le panneau d'écart entre au test de l'AC 2. L3 : angle
  mort A2, `Notice` n'admettant pas d'autre rôle. L4 et L5 se jugent sur les captures. Contrôles ciblés seulement, E2E non joué.
- 2026-12-29 : développement, T0 à T5 et T7 ; specs et poste serveur écrits, non joués (T6, T8, T9 ouverts).
- 2026-12-29 : **validation terminée**, trois passes en contextes frais. Tendance : passe 1 (sur la 116-4 entière) 0/0/9/7 ; passe 2 (Opus,
  complète) 0/0/1/5 ; passe 3 (Sonnet, ciblée) 0/0/0/2, deux précisions de test appliquées. Aucun reclassement.
- 2026-12-29 : validation, passe 2 (Opus, complète) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW, prémisses relues au code dans les deux arbres. M1 : le
  conteneur de `ui/table` aurait coupé la liste des comptes et rendu l'AC 2 toujours vrai (D5, AC 10). LOW 1 à 4 appliqués ; LOW 5, les lignes
  citées à relire à la reprise, était déjà à T0. Passe 3 à faire.
- 2026-12-29 : validation, passe 1 complète de la 116-4 : 0 CRITICAL, 0 HIGH, 9 MEDIUM, 7 LOW. **Fiche coupée** en 116-4a (#2277) et 116-4b
  (#2278). Portés ici, prémisses relues au code : M6 (#2281 est le panneau d'écart, non la liste affichée), M7 (cible site par site), M8
  (`whitespace-nowrap`) ; un LOW (`ScoreBadge.test.ts`), et le plafond, dit dans les deux fiches.
- 2026-12-29 : le score garde ses couleurs, Q1 ne bloque plus.
- 2026-12-29 : fiche 116-4 rédigée ; dettes de l'epic relues au code à `60e0f0882` et à la 0.32.0 en intégration.
