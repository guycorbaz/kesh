# Story 77-1b : Captures d'écran générées pour les manuels — l'outil, sa garde et les captures du chapitre de la facturation (#1507)

Status: drafted

*Fiche rédigée le 2026-12-02 (Opus 5.5) selon le gabarit de `bmad-create-story`, dans le worktree `kesh-77-1` (branche
`story/77-1-guide-et-pilote-facturation`, partie de `epic/77-documentation-langage-clair` à `98cbc2308`), à côté de la
77-1a dont elle est la seconde moitié. Son développement se fera sur une branche propre,
`story/77-1b-captures-generees`, partie de l'epic **après la fusion de la 77-1a** (elle place ses captures dans les
parties (b) du chapitre réécrit). Décision du Project Lead du 2026-12-02 (D11 du fichier d'epic). **Aucune migration,
aucun code de production, aucun changement d'API** : un script de test, une garde de test, des images et le manuel.
Aucune commande lancée pour écrire la fiche, hors lectures.*

## Story

En tant qu'utilisateur qui suit une procédure du manuel, je veux voir l'écran ou le bouton dont parle l'étape, afin de
le reconnaître du premier coup.

En tant que mainteneur, je veux que ces captures se régénèrent seules à chaque release, afin qu'aucune ne montre un écran
qui a changé.

## Contexte relevé (à `34e48cb25`)

- **La macro** `\keshscreenshot{fichier}{légende}` est définie dans le préambule de `docs/manual/fr/user-manual.tex`
  (lignes 15 à 23) : elle inclut `screenshots/<fichier>` à 85 % de la largeur, ou retombe sur `_placeholder.png` si le
  fichier manque. D'où **deux** `\includegraphics` seulement dans le manuel, tous deux dans la macro. Le manuel
  d'administration n'a ni la macro ni capture.
- **48 appels** `\keshscreenshot` au manuel utilisateur ; **23 PNG** dans `docs/manual/fr/screenshots/` (hors
  `_placeholder.png`), faits à la main (Epics 37 et 47) ; **25 appels** retombent sur l'image d'attente, marqués
  `% TODO capture`. Le dossier pèse 2,2 Mo ; le PDF du manuel utilisateur, 2,8 Mo.
- **Le chapitre pilote** appelle cinq captures, toutes en attente : `facture-nouvelle.png` (ligne 1728),
  `facture-qrbill.png` (1854, un **PDF**, non un écran), `facture-envoi-email.png` (1908), `facture-echeancier.png`
  (1992), `rappels-liste.png` (2179). Les lignes bougent avec la réécriture de la 77-1a.
- **Aucun outil de capture n'existe.** Des specs E2E prennent des captures pour les recettes visuelles
  (`frontend/tests/e2e/credit-card-statement.spec.ts`, `sidebar-navigation.spec.ts`), hors du dépôt.
- **La base de démonstration** : `kesh-seed` s'appelle par `POST /api/v1/onboarding/seed-demo`
  (`crates/kesh-api/src/routes/onboarding.rs:240`, à l'étape 2 de l'onboarding). `seed_demo` reçoit `aujourd_hui` et
  crée l'exercice **de l'année du jour** (`crates/kesh-seed/src/lib.rs:288`). Il ne crée aucune facture.
- **Le harnais E2E** : `frontend/playwright.config.ts` (locale `fr-CH`, fuseau Europe/Zurich, `testDir: 'tests/e2e'`,
  `testMatch` sur `*.spec.ts`) ; montage local : `docs/testing.md` § *Prérequis Playwright local*.

## Décisions de la fiche (à confirmer par la validation)

- **C1 — Un script de capture, hors de la suite E2E.** `frontend/tests/captures/manuel.captures.ts`, avec sa propre
  configuration `frontend/playwright.captures.config.ts` (même locale, même fuseau, `testDir` et `testMatch` propres) :
  la suite E2E ne le lance pas, et le script ne compte pas dans le décompte des échecs attendus. Un lanceur
  `scripts/captures-manuel.sh` le lance contre une installation jetable montée selon `docs/testing.md`, sous
  `scripts/mem-guard.sh`, et écrit dans `docs/manual/fr/screenshots/`.
- **C2 — Une base déterministe.** Le script part d'une installation vierge : onboarding, `seed-demo`, puis les données
  du chapitre créées **par l'API** (contacts, articles, factures, un règlement, un rappel), avec des valeurs fictives
  fixes et des dates explicites. L'horloge du navigateur est figée (`page.clock`). **Le jour du serveur** se fige par la
  recette de l'horloge décalée de `docs/testing.md` (le backend lancé sous un instant donné, ligne 134 à `34e48cb25`) :
  aucun code de production, le serveur de production ne lisant pas `KESH_TEST_INSTANT`
  (`crates/kesh-api/src/horloge.rs`). Instant proposé : un jour ouvré fixe, le même à chaque release. MariaDB reste à
  l'heure réelle : ce qu'elle date (journal d'audit) ne paraît pas dans une capture, ou se masque, et l'agent liste
  chaque élément masqué. Retenu par le Project Lead le 2026-12-02 (D13).
- **C3 — Thème clair, cadre fixe.** Fenêtre de 1280 × 800, facteur d'échelle 2 au plus, thème clair (Kesh n'a pas de
  thème sombre). Chaque capture se **recadre sur l'élément utile** (`locator.screenshot()` sur le formulaire, la
  modale, le bouton ou l'avis), sauf quand la tâche montre un écran entier.
- **C4 — Un manifeste.** Le script déclare ses captures dans une table (nom du fichier, route, élément recadré, tâche du
  manuel). Le nom du fichier égale celui de l'appel `\keshscreenshot`. Une capture neuve s'ajoute au manifeste et au
  manuel dans le même commit.
- **C5 — Le poids borné.** Chaque PNG : largeur de 1600 pixels au plus, poids de 200 Ko au plus (décision du Project
  Lead du 2026-12-02, D20). Le script compresse sans perte avec ce que la station porte déjà ; rien ne s'installe sans le Project Lead.
  La recette relève le poids du PDF avant et après.
- **C6 — La macro devient commune et accepte une largeur.** `\keshscreenshot[largeur]{fichier}{légende}` passe dans
  `docs/manual/shared/kesh-style.sty` (le manuel d'administration pourra s'en servir) ; largeur par défaut 0,85 du texte,
  plus petite pour une capture partielle. Le chemin reste relatif au manuel (`screenshots/` de sa langue) : les autres
  locales se généreront plus tard par le même script (D11), dans `docs/manual/<langue>/screenshots/`.
- **C7 — La garde G28** dans `crates/kesh-api/tests/textes_coherents.rs` (fichier de test seul), adossée comme les autres
  à une assertion positive (fichier lu, au moins N appels trouvés) :
  1. chaque appel `\keshscreenshot` des manuels français a son fichier dans `screenshots/`, **sauf** une liste fermée
     d'appels en attente (les 25 marqués `% TODO capture` moins ceux que la story remplace) : la liste ne fait que
     décroître, et un fichier présent qui y figure encore est une erreur ;
  2. chaque PNG de `screenshots/` (hors `_placeholder.png`) est appelé par un manuel ;
  3. chaque PNG est soit au manifeste du script (C4), soit dans une liste fermée « faites à la main, à régénérer » (les
     23 actuelles), qui ne fait que décroître ;
  4. chaque PNG respecte les bornes de C5 (largeur lue dans l'en-tête PNG, poids du fichier).

  Elle se déclare dans la table des gardes en tête du fichier. Chaque branche de refus a sa sonde sur des données
  fabriquées, et chacune a été vue rouge.

## Critères d'acceptation

- **AC1** — `scripts/captures-manuel.sh` monte ou vérifie l'installation jetable, lance le script de capture et écrit
  les PNG du manifeste ; deux exécutions successives donnent des images **identiques à l'octet**, ou les différences sont
  expliquées (anticrénelage) et bornées ; la preuve va au Dev Agent Record.
- **AC2** — Les captures du chapitre pilote existent et sont générées : au moins `facture-nouvelle.png`,
  `facture-envoi-email.png`, `facture-echeancier.png`, `rappels-liste.png`, et une capture par tâche de la partie (b)
  des sections réécrites par la 77-1a, **de préférence partielle** (D11). `facture-qrbill.png` (un PDF) se rend depuis
  le PDF que Kesh produit pour la facture de démonstration, ou reste en attente avec sa raison (choix à l'étape 0).
- **AC3** — Chaque capture est placée dans la partie (b) de sa section, avec une légende qui suit le guide de rédaction
  (`docs/manual/guide-de-redaction.md`, livré par la 77-1a) ; aucune capture n'est en partie (a) ou (c).
- **AC4** — La macro est dans `kesh-style.sty` avec sa largeur facultative ; `make user` et `make admin` compilent ; les
  48 appels existants rendent comme avant (hors ceux que la story remplace).
- **AC5** — G28 (C7) est verte, et chacune de ses branches a été vue rouge (capture retirée, PNG orphelin, PNG hors
  manifeste et hors liste, PNG trop large ou trop lourd), consigné.
- **AC6** — Aucune donnée réelle : sociétés, personnes, IBAN et montants fictifs ; IBAN et QR-IBAN de test.
- **AC7** — Le poids du PDF du manuel utilisateur avant et après est relevé ; s'il croît de plus de 1 Mo, l'agent le
  dit et propose une borne plus basse.
- **AC8** — Le guide de rédaction reçoit la procédure : comment ajouter une capture (manifeste, appel, régénération).
- **AC9** — `docs/manual/README.md` dit comment régénérer les captures. La régénération entre dans la liste des gestes de
  chaque release (D21), mais `CLAUDE.md` ne se modifie pas ici : l'orchestrateur l'y écrit (D18).
- **AC10** — Recette (hors du dépôt, `kesh-gate-logs/e77/77-1b/`) : les pages du chapitre avec leurs captures, et la
  sortie du lanceur.

## Tâches

- [ ] **Étape 0** : relire la fiche au code ; vérifier le montage jetable (`docs/testing.md`) ; jouer la recette de l'horloge
  décalée sur l'installation jetable (C2) ; choisir le rendu de `facture-qrbill.png`.
- [ ] T1 — La garde G28 et ses sondes, rouges d'abord (AC5). Commit.
- [ ] T2 — La macro commune (AC4). Commit.
- [ ] T3 — Le script, sa configuration, le lanceur et le manifeste (AC1). Commit.
- [ ] T4 — Les captures du pilote et leur placement (AC2, AC3, AC6, AC7). Commit.
- [ ] T5 — Guide et README (AC8, AC9), recette (AC10). Commit et poussée à chaque étape.

## Gates

Une garde de test change et un script du frontend s'ajoute : **gate complet** au dernier commit (`scripts/test-fast.sh`
puis `scripts/gate-ci.sh`), frontend (`npm run check`, `npm run test:unit`), et un **E2E complet** qui montre que la
suite ne lance pas le script de capture et garde ses seuls échecs attendus.

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel utilisateur montre les écrans de la facturation par des captures générées automatiquement, refaites à
  chaque version.

## Décisions du Project Lead (2026-12-02)

Réponses du Project Lead du 2026-12-02 aux trois questions de la fiche (fichier d'epic, D13, D20, D21, et D18) :

- **Q1 → D13 — La date du serveur** se fige par la recette de l'horloge décalée de `docs/testing.md`, sans code (C2).
- **Q2 → D20 — Les bornes** : 1600 pixels de large et 200 Ko au plus par capture (C5, C7).
- **Q3 → D21 — La régénération des captures** entre dans la liste des gestes de chaque release. Elle s'écrit au
  `CLAUDE.md` par l'orchestrateur (D18) : **cette story ne modifie pas `CLAUDE.md`** (AC9).

## Dev Notes

### Modules touchés (règle de splitting) — aucun module de production

Fichiers : `frontend/tests/captures/` et `frontend/playwright.captures.config.ts` (neufs, outillage de test),
`scripts/captures-manuel.sh` (neuf), `crates/kesh-api/tests/textes_coherents.rs` (garde G28),
`docs/manual/shared/kesh-style.sty` (macro), `docs/manual/fr/user-manual.tex` (préambule et appels du pilote),
`docs/manual/fr/screenshots/` (PNG), `docs/manual/guide-de-redaction.md`, `docs/manual/README.md`.

### Ce qui doit rester vrai

- La suite E2E et son décompte d'échecs attendus ne changent pas.
- Aucun nom de logiciel ou d'entreprise tiers dans les fichiers publics (G26), ni dans les captures (données fictives).
- Les PDF ne se commitent pas dans la branche ; les PNG, si (ce sont des sources du manuel).

### Références

- Décision D11 : `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`.
- Story précédente : `77-1a-guide-gabarit-glossaire-pilote.md`.
- Montage : `docs/testing.md` § *Prérequis Playwright local* ; `CLAUDE.md` § *Recette visuelle*.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-02 — fiche rédigée (Opus 5.5), statut `drafted` ; née de la scission de la story 1 au kickoff (D11).
- 2026-12-02 — décisions du Project Lead du 2026-12-02 inscrites (Q1 à Q3 → D13, D20, D21) : C2, C5 et AC9 mis à jour.
