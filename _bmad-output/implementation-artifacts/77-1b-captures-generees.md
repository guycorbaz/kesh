# Story 77-1b : Captures d'écran générées pour les manuels — l'outil, sa garde et les captures du chapitre de la facturation (#1507)

Status: drafted

*Fiche rédigée le 2026-12-02 (Opus 5.5) selon le gabarit de `bmad-create-story`, dans le worktree `kesh-77-1` (branche
`story/77-1-guide-et-pilote-facturation`, partie de `epic/77-documentation-langage-clair` à `98cbc2308`), à côté de la
77-1a dont elle est la seconde moitié. Son développement se fera sur une branche propre,
`story/77-1b-captures-generees`, partie de l'epic **après la fusion de la 77-1a** (elle place ses captures dans les
parties (b) du chapitre réécrit). Décision du Project Lead du 2026-12-02 (D11 du fichier d'epic). **Aucune migration,
aucun code de production, aucun changement d'API** : un script de test, une garde de test, des images et le manuel.
Aucune commande lancée pour écrire la fiche, hors lectures.*

*Décisions du Project Lead du 2026-12-03 (inscrites ici, à reporter au fichier d'epic par l'orchestrateur) :
**(D22) les captures se recadrent sur ce que décrit chaque section** (formulaire, bouton, message), non sur des écrans
entiers ; un écran entier n'entre que sur décision du Project Lead ; **(D23) aucune mention « depuis la version X »**
dans le corps du manuel. Dépendance : la 77-1b ne s'appuie pas sur la commande `ci` de la 77-1c (AC3).*

## Story

En tant qu'utilisateur qui suit une procédure du manuel, je veux voir l'écran ou le bouton dont parle l'étape, afin de
le reconnaître du premier coup.

En tant que mainteneur, je veux que ces captures se régénèrent par un geste de release (D21) et qu'une capture périmée
se détecte, afin qu'aucune ne montre un écran qui a changé.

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
  - **Base dédiée** (validation P4, B9) : `_test/reset` vide la base. Le lanceur travaille sur une base
    `kesh_captures_<clé>`, jamais sur la base de dev partagée ni sur celle d'un autre agent (`CLAUDE.md`) ; il **refuse**
    de partir si la base de l'installation n'est pas de ce nom, ou si `KESH_TEST_MODE` n'est pas `true`.
  - **La sonde d'horloge** (B13) vit dans `tests/e2e/`, hors du `testDir` de la configuration des captures : le lanceur la
    joue par `npx playwright test --config playwright.config.ts tests/e2e/horloge-sonde.spec.ts` (fichier de
    configuration nommé), puis lance les captures par `playwright.captures.config.ts`.
- **C2 — Une base déterministe.** Le script part d'une installation vierge : onboarding, `seed-demo`, puis les données
  du chapitre créées **par l'API** (contacts, articles, factures, un règlement, un rappel), avec des valeurs fictives
  fixes et des dates explicites. L'horloge du navigateur est figée (`page.clock`). **Le jour du serveur** se fige par la
  recette de l'horloge décalée de `docs/testing.md` (le backend lancé sous un instant donné, ligne 134 à `34e48cb25`) :
  aucun code de production, le serveur de production ne lisant pas `KESH_TEST_INSTANT`
  (`crates/kesh-api/src/horloge.rs`). Instant proposé : un jour ouvré fixe, le même à chaque release. MariaDB reste à
  l'heure réelle : ce qu'elle date (journal d'audit) ne paraît pas dans une capture, ou se masque, et l'agent liste
  chaque élément masqué. Retenu par le Project Lead le 2026-12-02 (D13).
  - **La recette, telle que `docs/testing.md` l'écrit** (lignes 124 à 134) : le backend construit à l'heure réelle
    (`cargo` et `rustc` ne tournent jamais sous faketime), puis lancé (`target/debug/kesh-api`, montage de § *Prérequis
    Playwright local*) sous `TZ=Europe/Zurich NO_FAKE_STAT=1 FAKETIME_SKIP_CMDS=rustc,cargo faketime
    --exclude-monotonic -f '@<instant>'`, borné par `timeout`. L'horloge part de l'instant et **avance** : le jour est
    figé, non l'heure. Le runner Playwright tourne sous la même commande ; `page.clock` ne s'ajoute pas (une seule
    horloge pour le navigateur et le runner, celle de la recette).
  - **Le sens de l'instant et la session** (validation P2). Le jeton de rafraîchissement est écrit avec l'horloge du
    serveur (décalée) et jugé par `NOW(3)` de MariaDB (**réel**) : `FIND_ACTIVE_BY_TOKEN_SQL`,
    `crates/kesh-db/src/repositories/refresh_tokens.rs:59` à `61` (`expires_at > NOW(3)`). Un instant **antérieur** au
    jour réel (ce que devient tout instant fixe après sa première release) fait naître un jeton **déjà expiré** pour la
    base. **Quand il est lu** (corrigé en validation P3, lu au code) : non à chaque chargement de page, mais seulement
    quand `/me` rend 401. `authState.hydrate()` (`frontend/src/lib/app/stores/auth.svelte.ts`, lignes 364 à 380)
    n'appelle `tryRefresh` que sur ce 401 ; tant que le cookie d'accès `kesh_access_token` vit (`Max-Age` =
    `jwt_expiry`, 15 minutes par défaut, `KESH_JWT_EXPIRY_MINUTES` de 1 à 1440, `routes/auth.rs:72` ; jeton jugé par
    l'horloge décalée du serveur), un `page.goto` ou un `page.reload()` garde la session. La perte survient **au premier
    renouvellement**, une fois le jeton d'accès échu : c'est là que `NOW(3)` réel juge un `expires_at` né dans le passé.
    `docs/testing.md` (ligne 134) ne l'a rencontré que sous des instants **futurs** (2027), où l'expiration ne mord pas.
    **L'étape 0 tranche, preuve à l'appui**, entre : (i) un instant **postérieur** au jour réel de toute génération
    prévue (`2029-06-15`, déjà nommé à `docs/testing.md` ; les dates visibles des captures sont alors fictives, ce que le
    guide dit ; **le choix de l'année visible relève du Project Lead**, voir « Questions au Project Lead », B10), ou (ii) un instant fixe passé, avec un `KESH_JWT_EXPIRY_MINUTES` de l'installation jetable plus long que
    toute la génération, pour qu'aucun renouvellement n'ait lieu, et le lanceur borné par `timeout` à cette durée.
    **Preuve exigée avant toute capture** : la sonde du jour, puis une **sonde de session** qui **force le
    renouvellement** — connexion, retrait du seul cookie d'accès (`context.clearCookies({ name: 'kesh_access_token' })`,
    Playwright 1.59 du dépôt), `page.reload()`, la page doit rester connectée (le renouvellement a réussi). Une sonde
    qui recharge sans retirer le cookie d'accès resterait verte sous un instant passé et ne prouverait rien. Rouge, le
    lanceur s'arrête sans écrire d'image. Sous l'option (ii), la sonde est rouge par construction : la preuve est alors
    la durée de la génération, mesurée, inférieure à `KESH_JWT_EXPIRY_MINUTES`, écrite au Dev Agent Record.
  - **Les niveaux de rappel** (validation P2) : le seed des **trois niveaux par défaut est paresseux**, au premier accès à
    la configuration (`crates/kesh-db/migrations/20260714000001_dunning_config.sql`, commentaire des lignes 15 à 19 ;
    aucun `INSERT` dans le fichier). Le script appelle donc la configuration des rappels (`routes/dunning_levels.rs`)
    avant de créer le rappel du chapitre ; il ne pose pas de niveaux à la main.
  - **L'ordre des étapes du lanceur** (validation P2) : la sonde `horloge-sonde.spec.ts` appelle `seedTestState('with-company')`,
    qui **vide la base** puis la remplit (`POST /api/v1/_test/seed`) ; l'installation qu'elle laisse a franchi
    l'onboarding, et `seed-demo` y est refusé (`StepAlreadyCompleted`, étape ≠ 2). Le lanceur joue donc : 1) la sonde du
    jour ; 2) `POST /api/v1/_test/reset` (préréglage `fresh` : le seul utilisateur `changeme`, `KESH_TEST_MODE`) ;
    3) l'onboarding jusqu'à l'étape 2, connecté comme cet utilisateur ; 4) la **sonde de session**, sur cette même
    connexion (validation P3 : jouée avant le `reset`, elle prouverait la session d'un utilisateur que le `reset` efface) ;
    5) `seed-demo` ; 6) les données du chapitre. Un seul instant de faketime pour toutes les étapes.
  - **Le jour se prouve avant toute capture** : le lanceur joue d'abord la sonde `tests/e2e/horloge-sonde.spec.ts` avec
    `KESH_SONDE_JOUR_ATTENDU=<jour de l'instant>` (sans la variable, la sonde ne vérifie que l'accord des horloges, que
    trois horloges réelles satisfont aussi) ; rouge, il s'arrête sans écrire d'image.
  - **Ce que la base doit porter, au-delà de `seed-demo`** (qui crée société, plan, exercice et réglages de
    facturation, mais **aucun** compte bancaire, contact ni facture ; `crates/kesh-seed/src/lib.rs`) : un compte
    bancaire **principal** à QR-IBAN de test (sans lui, pas de QR-facture) ; des contacts fictifs avec e-mail, langue
    et civilité ; des articles ; des factures dont l'échéance précède le jour figé (pour l'échéancier et les
    rappels) ; un règlement partiel ; les niveaux de rappel (défauts à vérifier à l'étape 0, sinon posés par l'API).
    Les quatre `KESH_SMTP_*` factices du montage sont **obligatoires** : sans elles, `featureFlags.smtpConfigured` est
    faux et le bouton d'envoi reste grisé (`frontend/src/routes/(app)/invoices/[id]/+page.svelte`, ligne 1145) ; en
    `KESH_TEST_MODE`, le boot substitue alors un `MockMailer` (aucun envoi réel). La capture de la fenêtre d'envoi se
    prend avant tout envoi.
  - **L'heure qui avance** : toute heure affichée (« Envoyée le … à 10 h 03 ») varie d'une exécution à l'autre ; elle se
    masque comme les dates de MariaDB, et l'agent la liste.
- **C3 — Thème clair, cadre fixe, capture recadrée** (D22). Fenêtre de 1280 × 800, thème clair (Kesh n'a pas de thème
  sombre). **Chaque capture se recadre sur l'élément que décrit la section** (le formulaire, la modale, le bouton, l'avis,
  le message) par `locator.screenshot()` : **le recadrage est obligatoire**. Une capture de l'écran entier
  (`page.screenshot()`) n'entre pas ; elle n'entre que sur **décision du Project Lead**, inscrite au Change Log de la
  story de chapitre (validation P4, B1). **Le facteur d'échelle se choisit par capture** pour tenir la borne de D20 : une
  capture peut prendre l'échelle 2 si l'élément fait 800 pixels de large au plus (largeur finale ≤ 1600) ; sinon
  l'échelle 1. Le manifeste (C4) porte l'échelle de chaque capture.
  - **Forme technique** (validation P2) : le facteur d'échelle de Playwright (`deviceScaleFactor`) se règle **par
    contexte**, non par capture. Le script ouvre un contexte par échelle du manifeste (1 et 2), ou prend l'échelle 1 dans
    un contexte à 2 par `screenshot({ scale: 'css' })` ; il connecte chaque contexte à part (cookie de session). Le script
    **mesure la largeur finale avant d'écrire** (`boundingBox().width × échelle ≤ 1600`) et s'arrête en nommant la
    capture, au lieu de laisser G28 rougir plus tard.
  - **Le poids** : à l'échelle 2, un PNG sans perte peut dépasser la borne de C5 (200 000 octets). Aucune quantification
    n'entre sans décision du Project Lead : la capture qui dépasse passe à l'échelle 1 (manifeste) ou se recadre plus
    serré, et le lanceur dit laquelle.
- **C4 — Un manifeste.** Les captures se déclarent dans **un fichier de données**, `docs/manual/captures.json` (nom du
  fichier, langue, route, **élément recadré (obligatoire, D22)**, échelle, étiquette de la section du manuel), **lu à la fois** par le script
  de capture (import JSON en TypeScript) et par G28 (`serde_json`, déjà dépendance de `kesh-api`). Une table écrite en
  TypeScript obligerait la garde Rust à analyser du TypeScript : une seule source, un seul format. Le nom du fichier
  égale celui de l'appel `\keshscreenshot`. Une capture neuve s'ajoute au manifeste et au manuel dans le même commit.
  - **Les sélecteurs** (validation P4, B7) : l'élément se désigne par **rôle** (`getByRole`) ou par un **`data-testid`
    déjà présent** dans `frontend/src` ; jamais par un texte français (il casserait la génération des autres langues, D11).
    Un élément qui n'offre aucune prise ne se corrige pas ici (aucun code de production, aucun `data-testid` ajouté) : il
    s'ouvre en CR (`enhancement`), et la capture reste en attente avec sa raison.
  - **Le tampon de génération** (B2) : le lanceur écrit dans `docs/manual/captures.stamp.json` la **version de Kesh** (celle
    du binaire qui a servi) et le **commit** de la génération. G28 refuse un tampon dont la version est antérieure à
    `\keshVersion` (`kesh-style.sty`).
- **C5 — Le poids borné.** Chaque PNG : largeur de 1600 pixels au plus, poids de 200 Ko au plus (décision du Project
  Lead du 2026-12-02, D20). **« Ko » vaut 1 000 octets** (validation P2) : la garde G28 compare à **200 000 octets**,
  et le lanceur aussi ; le PNG existant le plus lourd pèse 174 299 octets. Le script compresse sans perte avec ce que la station porte déjà ; rien ne s'installe sans le Project Lead.
  La recette relève le poids du PDF avant et après.
  - **Ce que la station porte** (relevé de la validation P1) : ImageMagick (`magick`, `convert`) et `pdftoppm` ; ni
    `optipng`, ni `oxipng`, ni `pngcrush`, ni `zopflipng`. ImageMagick écrit par défaut des blocs de date
    (`date:create`, `date:modify`) qui changent à chaque exécution : la recompression passe par `-strip` et
    `-define png:exclude-chunks=date,time`, sans quoi AC1 (images identiques à l'octet) ne tient pas.
  - **Les 23 PNG existants** tiennent déjà dans les bornes (le plus large : 1600 pixels ; le plus lourd : 170 Ko,
    `md-comptes-propres.png`) et sont tous appelés par le manuel : G28 ne rougit pas sur eux à sa pose.
- **C6 — La macro devient commune et accepte une largeur.** `\keshscreenshot[largeur]{fichier}{légende}` (**forme non flottante**, B6 : `center` et `\captionof{figure}`, ou `[H]` ;
  l'actuel `figure[htbp]` pourrait renvoyer à la page suivante une capture recadrée qui doit suivre son étape, et échoue
  dans un encadré `tcolorbox` : « Not in outer par mode ») passe dans
  `docs/manual/shared/kesh-style.sty` (le manuel d'administration pourra s'en servir) ; largeur par défaut 0,85 du texte,
  plus petite pour une capture partielle. Le chemin reste relatif au manuel (`screenshots/` de sa langue) : les autres
  locales se généreront plus tard par le même script (D11), dans `docs/manual/<langue>/screenshots/`. La macro ne
  repose plus sur le `\graphicspath` du préambule du manuel utilisateur (que le manuel d'administration n'a pas) :
  elle nomme `screenshots/#1` et `screenshots/_placeholder` elle-même, chemins relatifs au dossier de compilation
  (`cd fr/` de la règle `%.pdf` du `Makefile`). **Le `Makefile`** (B8) : la règle `%.pdf` ne dépend pas de
  `screenshots/*.png` ; une ligne de dépendance de `fr/user-manual.pdf` sur les PNG fait qu'un PNG régénéré reconstruit le
  PDF.
- **C7 — La garde G28** dans `crates/kesh-api/tests/textes_coherents.rs` (fichier de test seul), adossée comme les autres
  à une assertion positive (fichier lu, au moins N appels trouvés) :
  1. chaque appel `\keshscreenshot` des manuels français a son fichier dans `screenshots/`, **sauf** une liste fermée
     d'appels en attente (les 25 marqués `% TODO capture` moins ceux que la story remplace) : la liste ne fait que
     décroître, et un fichier présent qui y figure encore est une erreur ;
  2. chaque PNG de `screenshots/` (hors `_placeholder.png`) est appelé par un manuel ;
  3. chaque PNG est soit au manifeste du script (C4), soit dans une liste fermée « faites à la main, à régénérer » (les
     23 actuelles), qui ne fait que décroître ; **chaque story de chapitre régénère celles de son chapitre, recadrées (D22),
     et les retire de la liste** (B12 : `dashboard.png`, par exemple, est un écran entier) ;
  4. chaque PNG respecte les bornes de C5 (largeur lue dans l'en-tête PNG, poids du fichier : 200 000 octets au plus) ;
  5. **le manifeste est cohérent** (validation P2 : sans cette branche, une entrée sans fichier, un doublon ou une
     échelle fausse ne rougissaient nulle part) : le JSON se lit et porte au moins N entrées (assertion positive) ;
     chaque nom de fichier y est **unique** ; chaque **échelle** vaut 1 ou 2 ; chaque entrée a son PNG dans
     `screenshots/` **sauf** si son appel figure dans la liste `EN_ATTENTE` ; **aucun nom n'est à la fois au manifeste et
     dans la liste « faites à la main »** (une capture générée en sort) ; chaque **étiquette de section** nommée existe
     comme `\label{…}` dans un manuel de `manuels_fr()` ; chaque nom du manifeste est appelé par un manuel ; chaque
     **langue** vaut `fr` tant que la garde ne lit que `docs/manual/fr/` (validation P3 : une entrée `de` ne serait
     contrôlée nulle part) ; **chaque entrée porte un champ `element` non vide** (D22, B1) ; **le tampon de génération**
     (C4) existe et sa version n'est pas antérieure à `\keshVersion` (B2).

  Elle se déclare dans la table des gardes en tête du fichier (le numéro G28 est libre : `grep -rn G28 crates/` ne rend
  rien à `34e48cb25`). Chaque branche de refus a sa sonde sur des données fabriquées, et chacune a été vue rouge.

  **Lecture précise** (validation P1) :
  - un appel se reconnaît sur le source brut, **hors commentaire** (`%` non échappé avant lui sur la ligne), avec ou
    sans largeur facultative (`\keshscreenshot[0.6]{f.png}{…}`, C6) ; la définition de la macro dans `kesh-style.sty`
    n'est pas un appel ; les fichiers lus sont ceux de `manuels_fr()` (le glossaire reste dans l'annexe du manuel utilisateur : aucun fragment
    inclus, B11) ;
  - `_placeholder.png` n'est ni un appel ni une capture ;
  - « la liste ne fait que décroître » ne se prouve pas sans l'historique : chaque liste fermée est **épinglée par son
    effectif** (`assert_eq!(EN_ATTENTE.len(), N)`, `assert_eq!(FAITES_A_LA_MAIN.len(), 23)`), si bien qu'une entrée
    ajoutée oblige à changer le nombre, visible en revue ; l'effectif de `EN_ATTENTE` se recompte depuis le manuel
    réécrit par la 77-1a (les appels `% TODO capture` y bougent), et non depuis les 25 de `34e48cb25` ;
  - la largeur se lit dans l'en-tête PNG (octets 16 à 19 du bloc `IHDR`, gros-boutiste) après contrôle de la signature ;
    un fichier de `screenshots/` qui n'est pas un PNG est une erreur ;
  - les captures d'une langue autre que le français n'existent pas encore : la garde ne lit que `docs/manual/fr/`.

## Critères d'acceptation

- **AC1** — `scripts/captures-manuel.sh` monte ou vérifie l'installation jetable, lance le script de capture et écrit
  les PNG du manifeste ; deux exécutions successives donnent des images **identiques à l'octet**, ou les différences sont
  expliquées (anticrénelage) et bornées ; la preuve va au Dev Agent Record. **Détecteur d'écart** (B2) : après régénération, `git status --porcelain
  docs/manual/fr/screenshots` est vide quand rien n'a changé à l'écran ; un PNG qui diffère signale un écran modifié. Le
  lanceur écrit le tampon de génération (C4). Le lanceur joue d'abord la sonde
  d'horloge avec `KESH_SONDE_JOUR_ATTENDU` (C2) et s'arrête sans écrire d'image si elle rougit ; la preuve de ce rouge
  (instant volontairement faux) va au Dev Agent Record. Il suit l'ordre des étapes de C2 (sonde du jour, `reset`,
  onboarding, **sonde de session**, `seed-demo`, données). La sonde de session force le renouvellement (cookie d'accès
  retiré, C2) ; sa preuve de rouge (un instant antérieur au jour réel) et, sous l'instant retenu, sa preuve de vert vont
  au Dev Agent Record — ou, si l'étape 0 retient l'option (ii), la durée mesurée de la génération contre
  `KESH_JWT_EXPIRY_MINUTES`.
- **AC2** — Les captures du chapitre pilote existent et sont générées : au moins `facture-nouvelle.png`,
  `facture-envoi-email.png`, `facture-echeancier.png`, `rappels-liste.png`, et les captures de la **liste fermée** inscrite à l'étape 0 (une proposition est dans « Questions au Project Lead », B5),
  **toutes recadrées** (D22). `facture-qrbill.png` (un PDF) se rend depuis
  le PDF que Kesh produit pour la facture de démonstration, ou reste en attente avec sa raison (choix à l'étape 0).
- **AC3** — Chaque capture est placée dans la partie (b) de sa section, avec une légende qui suit le guide de rédaction
  (`docs/manual/guide-de-redaction.md`, livré par la 77-1a) ; aucune capture n'est en partie (a) ou (c), ce que la
  commande `structure` du script de la 77-1a contrôle, et la légende est mesurée par le script de la 77-1a : `python3 -I scripts/langage-clair.py structure` puis `mesure`
  avec `--label sec:facturation` restent verts (B4 : la commande `ci` n'existe qu'à la 77-1c, la 77-1b n'en dépend pas).
- **AC4** — La macro est dans `kesh-style.sty` avec sa largeur facultative ; `make user`, `make admin` et
  `make brochure` compilent ; les appels existants (48 à `34e48cb25`, recomptés sur le manuel réécrit par la 77-1a)
  rendent comme avant, hors ceux que la story remplace. **Un appel à l'intérieur d'un `keshetapes`** est compilé, et le PDF
  aplati relu : la capture suit son étape (B6).
- **AC5** — G28 (C7) est verte, et chacune de ses branches a été vue rouge (capture retirée, PNG orphelin, PNG hors
  manifeste et hors liste, PNG trop large ou trop lourd, et les sept refus du manifeste de C7 : manifeste illisible ou
  sous son effectif, entrée sans fichier, doublon, échelle hors de {1, 2}, nom à la fois au manifeste et dans la liste
  « à la main », étiquette inexistante, nom du manifeste qu'aucun manuel n'appelle, langue autre que `fr`) **et les deux refus neufs : entrée sans `element` (D22), tampon périmé (B2)**, consigné.
- **AC6** — Aucune donnée réelle : sociétés, personnes, IBAN et montants fictifs ; IBAN et QR-IBAN de test.
- **AC7** — Le poids du PDF du manuel utilisateur avant et après est relevé ; s'il croît de plus de 1 Mo, l'agent le
  dit et propose une borne plus basse.
- **AC8** — Le guide de rédaction reçoit la procédure : comment ajouter une capture (manifeste, appel, régénération), et son
  §7 est mis à jour : **capture recadrée, écran entier seulement sur décision du Project Lead** (D22).
- **AC9** — `docs/manual/README.md` dit comment régénérer les captures, **pas à pas** (B3) : sur la branche
  `release/AAAA-MM-JJ`, après l'intégration des epics, lancer `scripts/captures-manuel.sh`, contrôler `git status
  --porcelain docs/manual/fr/screenshots` et le tampon (B2), **commiter les PNG dans la branche de release**, puis
  `make fr` pour le PDF. La régénération entre dans la liste des gestes de
  chaque release (D21), mais `CLAUDE.md` ne se modifie pas ici : l'orchestrateur l'y écrit (D18).
- **AC10** — Recette (hors du dépôt, `kesh-gate-logs/e77/77-1b/`) : les pages du chapitre avec leurs captures, et la
  sortie du lanceur.

## Tâches

- [ ] **Étape 0** : **inscrire la liste fermée des captures** (fichier, étiquette, élément) une fois arbitrée par le Project
  Lead (B5, B10) ; relire la fiche au code ; vérifier le montage jetable (`docs/testing.md`) ; jouer la recette de l'horloge
  décalée sur l'installation jetable (C2) ; choisir le rendu de `facture-qrbill.png`.
- [ ] T1 — La garde G28 et ses sondes, rouges d'abord (AC5). Commit.
- [ ] T2 — La macro commune (AC4). Commit.
- [ ] T3 — Le script, sa configuration, le lanceur et le manifeste (AC1). Commit.
- [ ] T4 — Les captures du pilote et leur placement (AC2, AC3, AC6, AC7). Commit.
- [ ] T5 — Guide et README (AC8, AC9), recette (AC10). Commit et poussée à chaque étape.

## Gates

Une garde de test change et un script du frontend s'ajoute : **gate complet** au dernier commit
(`station-place scripts/test-fast.sh` puis `station-place scripts/gate-ci.sh <base>`), frontend
(`station-place scripts/mem-guard.sh npm --prefix frontend run check`, puis `… run test:unit`), et un **E2E complet**
qui montre que la suite ne lance pas le script de capture et garde ses seuls échecs attendus. Toute compilation, tout
test, toute compilation LaTeX (`station-place make -C docs/manual user admin brochure`) et chaque exécution du lanceur de
captures passent par `station-place` (`~/.local/bin/station-place`, qui remplace `flock /tmp/station-heavy.lock`) ; la
construction du backend reste hors de faketime (C2).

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
`scripts/captures-manuel.sh` (neuf), `docs/manual/captures.json` (neuf, manifeste, C4),
`crates/kesh-api/tests/textes_coherents.rs` (garde G28),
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

## Validation P1

*Passe P1 du 2026-12-02 (`bmad-create-story validate`, adversariale), Opus 5.5, contexte frais, sur la fiche à
`2a858b880` ; base du code : `34e48cb25`. Lectures et commandes en lecture seule ; aucun gate, aucune capture, aucune
compilation lancés.*

**Décompte : 1 HIGH, 5 MEDIUM (V2 à V6), 2 LOW (V7, V8) — 8 findings**, tous corrigés dans la fiche par ce commit.

| # | Sév. | Constat (preuve) | Correctif |
|---|---|---|---|
| V1 | HIGH | C3 permettait l'échelle 2 sur une fenêtre de 1280 pixels : un écran entier ferait 2560 pixels, au-delà de la borne de D20, et G28 (C7, branche 4) l'aurait refusé ; AC2 devenait intenable pour toute capture d'écran entier. | C3 : échelle par capture, portée au manifeste. |
| V2 | MEDIUM | Le manifeste en table TypeScript aurait obligé G28, en Rust, à analyser du TypeScript (deux lecteurs d'une même donnée, l'un fragile). | C4 : `docs/manual/captures.json`, lu par les deux. |
| V3 | MEDIUM | C2 ne disait pas ce que la base doit porter : `seed-demo` ne crée ni compte bancaire (pas de QR-facture sans compte principal), ni contact, ni facture ; sans les `KESH_SMTP_*`, le bouton d'envoi reste grisé (`invoices/[id]/+page.svelte:1145`). | C2 : liste des données, SMTP factice et `MockMailer`. |
| V4 | MEDIUM | La recette de l'horloge décalée fige le jour, pas l'heure, et ne se prouve que par la sonde avec `KESH_SONDE_JOUR_ATTENDU` ; C2 mêlait `page.clock` et la recette (deux horloges), sans preuve du jour avant capture. | C2, AC1 : une horloge, la sonde d'abord, arrêt sans image. |
| V5 | MEDIUM | AC1 (images identiques à l'octet) contre C5 : le seul outil de la station, ImageMagick, écrit des blocs de date ; aucun compresseur PNG dédié n'est installé. L'heure qui avance sous faketime change aussi les écrans. | C5, C2 : `-strip`, `exclude-chunks`, heures masquées. |
| V6 | MEDIUM | G28 imprécise : appels en commentaire, largeur facultative de C6, définition de la macro, et « la liste ne fait que décroître » sans moyen de le prouver ; l'effectif des appels en attente bouge avec la réécriture de la 77-1a. | C7 (lecture précise, listes épinglées par leur effectif). |
| V7 | LOW | La macro commune reposait sur le `\graphicspath` du seul manuel utilisateur. | C6. |
| V8 | LOW | Gates sans `station-place` ; `make brochure` absent alors que le style est partagé. | Gates, AC4. |

**Contrôles qui n'ont rien trouvé** : les 23 PNG existants tiennent dans les bornes de D20 (largeur et poids lus par
l'en-tête et la taille) et sont tous appelés : G28 ne rougit pas à sa pose ; les comptes de la fiche (48 appels,
25 en attente, 23 PNG, 2,2 Mo) sont justes à `34e48cb25` ; `testDir: 'tests/e2e'` et `testMatch` du
`playwright.config.ts` n'atteignent pas `tests/captures/` ; `seed_demo` crée bien l'exercice de l'année du jour
(`kesh-seed/src/lib.rs:288`) ; le serveur servi ne lit pas `KESH_TEST_INSTANT` (`docs/testing.md`, ligne 119) ;
G28 est un numéro libre ; G26 ne voit d'une image que son chemin (fichier non UTF-8), d'où l'exigence de données
fictives (AC6) ; D13, D20 et D21 sont inscrites, et la story ne touche pas `CLAUDE.md` (D18).

**Axes exercés** : D11, D13, D18, D20, D21 contre la fiche ; le script de capture et son isolement de la suite E2E ; le
manifeste et sa lecture par G28 ; G28 et ses listes fermées ; les bornes des captures contre la fenêtre et l'échelle ;
les PNG existants ; la base de démonstration (`seed-demo`, données manquantes, SMTP) ; la recette de l'horloge décalée
et sa sonde ; le déterminisme (compression, heures) ; la macro commune et ses chemins ; l'emploi de `station-place`.

**Axes non exercés** : aucune capture n'a été prise ni la recette de l'horloge jouée (étape 0 du développement) ; les
niveaux de rappel par défaut (étape 0) ; le rendu de `facture-qrbill.png` depuis le PDF (choix de l'étape 0) ; le
manuel n'a pas été compilé ni aplati.

**Statut** : la passe rend des findings au-dessus de LOW ; la fiche reste `drafted`. Une passe P2, en contexte frais,
sur **Sonnet**, est à lancer. La 77-1b dépend en outre de la 77-1a (macro, guide, script) : sa P2 suit celle de la 77-1a.

## Validation P2

*Passe P2 du 2026-12-02 (`bmad-create-story validate`, adversariale, complète), Sonnet 5.5, contexte frais, sur la fiche
à `3eafcaf4b` ; base du code : `34e48cb25`. Lectures en lecture seule ; aucune capture, aucune compilation, aucun gate.*

**Décompte : 0 HIGH, 3 MEDIUM (Y1 à Y3), 2 LOW (Y4, Y5) — 5 findings**, tous corrigés dans la fiche par ce commit.

| # | Sév. | Constat (preuve) | Correctif |
|---|---|---|---|
| Y1 | MEDIUM | L'instant fixe de C2 devient **passé** après la première release ; le jeton de rafraîchissement, daté par le serveur décalé, est jugé par `NOW(3)` réel (`refresh_tokens.rs:59-61`, `expires_at > NOW(3)`), donc né expiré ; le frontend renouvelle la session au démarrage de chaque page (`api-client.ts`, `tryRefresh`) : chaque `page.goto` perdrait la session. `docs/testing.md` n'a connu que des instants futurs. La sonde du jour ne le voit pas. | C2 (sens de l'instant, sonde de session), AC1. |
| Y2 | MEDIUM | C2 était inexécutable dans son ordre : la sonde `horloge-sonde.spec.ts` appelle `seedTestState('with-company')`, qui vide la base et franchit l'onboarding ; `seed-demo` y est refusé (étape ≠ 2, `onboarding.rs:259`). | C2 (ordre : sonde, `_test/reset`, onboarding, `seed-demo`, données), AC1. |
| Y3 | MEDIUM | G28 ne contrôlait pas le manifeste : une entrée sans PNG, un doublon, une échelle fausse, un nom à la fois au manifeste et dans la liste « à la main », une étiquette inexistante passaient tous. | C7 (cinquième branche), AC5. |
| Y4 | LOW | C3 et C5 : `deviceScaleFactor` se règle par contexte, non par capture ; « écran entier » non défini (fenêtre ou page) ; « 200 Ko » ambigu (le plus lourd existant : 174 299 octets) ; aucun repli quand un PNG à l'échelle 2 dépasse la borne et qu'aucun compresseur n'est installé. | C3 (forme technique, poids), C5. |
| Y5 | LOW | Niveaux de rappel : la fiche les renvoyait à l'étape 0 ; le seed est paresseux (aucun `INSERT` dans la migration), un premier accès à la configuration suffit. | C2 (niveaux de rappel). |

**Contrôles qui n'ont rien trouvé** : le montage SMTP factice et le `MockMailer` en `KESH_TEST_MODE`
(`main.rs:362-363`, `docs/testing.md` lignes 214 et 229), le bouton d'envoi grisé sans `smtpConfigured`
(`invoices/[id]/+page.svelte:1144-1145`, réservé à `canManage`) ; `seed_demo` ne crée ni compte bancaire, ni contact, ni
facture (`kesh-seed/src/lib.rs`) et prend l'année du jour (ligne 288) ; `POST /api/v1/onboarding/seed-demo` existe à
l'étape 2 ; `CreateBankAccountBody` porte `qrIban` et `isPrimary` (`bank_accounts.rs`) ; `playwright.config.ts` :
`testDir: 'tests/e2e'`, `testMatch` `spec`, donc `tests/captures/` n'est pas lancé par la suite ; G28 est un numéro libre
(`grep -rn G28` : rien) ; 48 appels, 25 `% TODO capture`, 23 PNG, largeur maximale 1600 pixels : comptes justes ; le
manuel d'administration n'appelle aucune capture ; `manuels_fr()` n'est lue que par la garde G28 une fois étendue (dépend
de la 77-1a, F3) ; D13, D20, D21 inscrites, `CLAUDE.md` non touché (D18).

**Axes exercés** : l'échelle et la fenêtre contre la borne de 1 600 pixels ; le poids contre l'outillage de la station ;
le manifeste JSON lu par le script et par G28 (branches, doublons, échelle, chevauchement avec la liste « à la main ») ;
les données requises (compte QR-IBAN principal, SMTP factice, niveaux de rappel) ; la sonde d'horloge et son ordre avec la
remise à zéro de la base ; la **session sous horloge décalée** (jeton de rafraîchissement, `NOW(3)`) ; les effectifs
épinglés de G28 (`EN_ATTENTE`, `FAITES_A_LA_MAIN` = 23) ; l'isolement du script de la suite E2E ; la macro commune.

**Axes non exercés** : aucune capture prise ni recette d'horloge jouée (étape 0 du développement) ; le rendu de
`facture-qrbill.png` depuis le PDF (choix de l'étape 0) ; la compilation de la macro commune ; la tenue de Chromium
sous `faketime` (la sonde le prouve à l'étape 0) ; le comportement réel de la session sous un instant passé (déduit du
code, à prouver par la sonde de session) ; le contenu de l'effectif `EN_ATTENTE` après la réécriture de la 77-1a (dépend
d'elle).

**Statut** : la passe rend 3 MEDIUM ; la fiche reste `drafted`. Une passe P3 (Opus, contexte frais) est à lancer sur ce
commit, après celle de la 77-1a.

## Validation P3

*Passe P3 du 2026-12-02 (`bmad-create-story validate`, adversariale, complète), Opus 5.5, contexte frais, sur la fiche
à `ab51eb6be`, après la P3 de la 77-1a (`d281caca2`) ; base du code : `34e48cb25` (`crates/` identique). Lectures en
lecture seule ; aucune capture, aucune compilation, aucun gate, aucune commande `gh`.*

**Décompte : 0 HIGH, 1 MEDIUM (Z1), 2 LOW (Z2, Z3) — 3 findings**, tous corrigés dans la fiche par ce commit.

| # | Sév. | Constat (preuve) | Correctif |
|---|---|---|---|
| Z1 | MEDIUM | La P2 (Y1) disait que le frontend renouvelle la session « au démarrage de chaque chargement de page ». Faux au code : `hydrate()` (`auth.svelte.ts:364-380`) n'appelle `tryRefresh` que si `/me` rend 401 ; le cookie `kesh_access_token` (`Max-Age` = `jwt_expiry`, 15 min par défaut, `routes/auth.rs:72`) est jugé par l'horloge décalée du serveur. La sonde de session prescrite (connexion, `page.reload()`) reste donc **verte sous un instant passé** : elle ne prouve rien, et la preuve de rouge exigée par l'AC1 est impossible à obtenir. L'option (ii) (« connexion par l'API, sans `page.goto` après elle ») était incohérente : toute capture demande au moins un chargement de page. | C2 (mécanisme, option (ii) réécrite, sonde qui retire le cookie d'accès), AC1. |
| Z2 | LOW | AC5 ne demandait le rouge que de cinq des refus du manifeste : manquaient « manifeste illisible ou sous son effectif » et « nom qu'aucun manuel n'appelle » ; le champ `langue` n'était contrôlé nulle part. | C7 (langue `fr`), AC5 (sept refus). |
| Z3 | LOW | La sonde de session n'avait pas de place dans l'ordre numéroté de C2 ; jouée avant le `reset`, elle prouverait la session d'un utilisateur que le `reset` efface. | C2 (étape 4, après l'onboarding), AC1. |

**Contrôles qui n'ont rien trouvé** (lus au code) : `FIND_ACTIVE_BY_TOKEN_SQL` juge `expires_at > NOW(3)`
(`refresh_tokens.rs:59-61`), et `expires_at` est l'échéance d'inactivité écrite à l'horloge de l'application
(`set_idle_deadline`, ligne 277) : sous un instant futur, le jeton reste valide pour la base ; l'ordre sonde → `reset` →
onboarding → `seed-demo` tient : la sonde appelle `seedTestState('with-company')` (`horloge-sonde.spec.ts:42`), le
préréglage `fresh` ne laisse que l'utilisateur `changeme` (`test_endpoints.rs:17`, `test_fixtures.rs:469-487`, société
provisoire), et `seed_demo` refuse hors de l'étape 2 (`onboarding.rs:258-260`) ; G28 reste un numéro libre ; la largeur
du PNG aux octets 16 à 19 est juste (signature de 8 octets, longueur et type du bloc `IHDR`) ;
`screenshot({ scale: 'css' })` existe dans Playwright 1.59. **Contrôle croisé** : la 77-1a excluait la légende de
`\keshscreenshot` de la mesure, contre l'AC3 de cette fiche ; corrigé dans la 77-1a (P3, X7), l'AC3 tient.

**Recyclage** : **le signal est présent, en recul.** En P2, deux MEDIUM sur trois naissaient des corrections de la P1
(Y2 de la sonde posée par V4, Y3 du manifeste posé par V2) ; Y1 était d'origine. En P3, le seul MEDIUM (Z1) naît de la
correction Y1 de la P2. La sévérité maximale est égale (MEDIUM), mais le nombre décroît : findings 8, 5, 3 ; MEDIUM 5, 3,
1. À déclarer au Project Lead avec celui de la 77-1a.

**Axes exercés** : la session sous horloge figée (jeton de rafraîchissement, cookie d'accès, échéance d'inactivité,
chemin de `hydrate`) ; l'ordre sonde → `reset` → onboarding → `seed-demo` (préréglages, garde d'étape) ; les branches de
G28 sur le manifeste, une par une, contre l'AC5 ; la lecture de la largeur PNG ; l'accord avec la 77-1a (macro,
mesure de la légende, `manuels_fr()` étendu au glossaire) ; le recyclage.

**Axes non exercés** : aucune capture prise, aucune recette d'horloge jouée (étape 0) ; la tenue de Chromium sous
`faketime` ; le rendu de `facture-qrbill.png` ; la compilation de la macro commune ; le comportement d'un instant
**futur** sur les autres comparaisons entre horloges (limites de connexion, purge du démarrage) : la sonde du jour et
celle de session le montreront à l'étape 0.

**Statut** : la passe rend 1 MEDIUM ; la fiche reste `drafted`. Une passe P4 (Sonnet), en contexte frais, est à lancer
sur ce commit, après celle de la 77-1a.

## Questions au Project Lead

Trois points que la validation P4 ne tranche pas ; chacun avec la recommandation de l'orchestrateur.

- **B10 — L'année visible des captures.** L'option (i) de C2 fixe l'instant au 2029-06-15 : des dates de 2029 paraissent
  au manuel. *Recommandation* : une année plausible et neutre, l'année courante plus un, fixée une fois pour toutes, pour
  que les captures ne changent pas à chaque release.
- **B5 — La liste fermée des captures du pilote** (fichier, étiquette de section, élément). *Recommandation* : une capture
  par étape de tâche qui montre un contrôle à l'écran, aucune pour les parties « Rien à faire ». **Proposition**, écrite
  d'après les parties (b) du chapitre à `34e48cb25` (37 parties (b), 12 `keshetapes`, 4 « Rien à faire » ; à recompter sur
  le chapitre réécrit par la 77-1a) :

  | Fichier | Étiquette de section | Élément recadré |
  |---|---|---|
  | `facture-nouvelle.png` | section de la création d'une facture | formulaire de la facture (rôle `form`) |
  | `facture-envoi-email.png` | section de l'envoi par e-mail | fenêtre d'envoi (rôle `dialog`) |
  | `facture-echeancier.png` | section de l'échéancier | tableau de l'échéancier (rôle `table`) |
  | `rappels-liste.png` | section des rappels | liste des rappels (rôle `table`) |
  | `facture-qrbill.png` | section de la QR-facture | volet de paiement rendu depuis le PDF, ou reste en attente (étape 0) |

  Les étiquettes exactes se relèvent sur le chapitre réécrit ; les captures des autres tâches suivent la
  recommandation (une par étape qui montre un contrôle) et s'ajoutent au tableau à l'étape 0, une fois arbitrées.

## Validation P4

*Passe P4 du 2026-12-03 (`bmad-create-story validate`, adversariale, complète), **Opus 5.5**, contexte frais, sur la fiche
à `e408285dc` ; base du code : `34e48cb25`. Rapport : `kesh-gate-logs/e77/77-1b-1c-validation.md`. Lectures en lecture
seule ; aucune capture, aucune compilation, aucun gate.*

**Décompte : 2 HIGH (B1, B2), 5 MEDIUM (B3 à B7), 6 LOW (B8 à B13) — 13 findings.** B1 à B4, B6 à B9, B11 à B13
corrigés dans la fiche ; **B5 et B10 renvoyés au Project Lead** (« Questions au Project Lead »).

| # | Sév. | Constat | Traitement |
|---|---|---|---|
| B1 | HIGH | Le recadrage n'était pas imposé (C3 admettait l'écran entier ; AC2 « de préférence partielle ») ; décision du 2026-12-03 non inscrite. | D22, C3, C4 (`element` obligatoire), C7 (branche), AC2, AC5, AC8 |
| B2 | HIGH | Rien ne détecte une capture périmée ; « seules » contredit D21. | Tampon de génération (C4), G28 (C7), détecteur `git status` (AC1), story |
| B3 | MEDIUM | Régénération à la release non décrite. | AC9 (pas à pas) |
| B4 | MEDIUM | AC3 exigeait `ci`, qui n'existe qu'à la 77-1c. | AC3 : `structure` et `mesure` |
| B5 | MEDIUM | AC2 non vérifiable : effectif des captures non dit. | Question au Project Lead (proposition) |
| B6 | MEDIUM | La macro reste un flottant. | C6 (non flottante), AC4 |
| B7 | MEDIUM | Aucune stratégie de sélecteurs. | C4 (rôle, `data-testid` existant, CR sinon) |
| B8 | LOW | `Makefile` sans dépendance aux PNG. | C6 |
| B9 | LOW | `_test/reset` sans base dédiée. | C1 (`kesh_captures_<clé>`, refus) |
| B10 | LOW | Année visible laissée à l'agent. | Question au Project Lead |
| B11 | LOW | « glossaire inclus » : aucun fragment. | C7 |
| B12 | LOW | 23 PNG à la main non recadrés. | C7 |
| B13 | LOW | Sonde hors du `testDir` des captures. | C1 |

**Modèle** : cette P4 a tourné sur Opus comme la P3, contrairement à la règle d'alternance ; la P5 ira à Sonnet.

**Axes non exercés** (déclarés par la passe) : aucune compilation LaTeX ni lecture du PDF aplati (tenue de la macro non
flottante, `Overfull`) ; aucune capture prise ni recette d'horloge jouée ; les 25 `% TODO capture` hors du pilote non
examinés un par un.

**Statut** : la passe rend 2 HIGH ; la fiche reste `drafted`. Une passe P5 (Sonnet, contexte frais) est à lancer.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-02 — fiche rédigée (Opus 5.5), statut `drafted` ; née de la scission de la story 1 au kickoff (D11).
- 2026-12-02 — décisions du Project Lead du 2026-12-02 inscrites (Q1 à Q3 → D13, D20, D21) : C2, C5 et AC9 mis à jour.
- 2026-12-02 — validation P1 (Opus 5.5, contexte frais) : 1 HIGH, 5 MEDIUM, 2 LOW, corrigés dans la fiche (C2 à C7,
  AC1, AC3, AC4, Gates, Dev Notes). Statut maintenu `drafted` ; P2 sur Sonnet à lancer.
- 2026-12-02 — validation P2 (Sonnet 5.5, contexte frais) : 0 HIGH, 3 MEDIUM, 2 LOW, corrigés dans la fiche (C2, C3, C5,
  C7, AC1, AC5). Tendance : 8 (P1) puis 5 (P2) ; aucun reclassement. Statut maintenu `drafted` : P3 sur Opus à lancer.
- 2026-12-02 — validation P3 (Opus 5.5, contexte frais) : 0 HIGH, 1 MEDIUM, 2 LOW, corrigés dans la fiche (C2, C7, AC1,
  AC5). Tendance : 8, 5, 3 ; MEDIUM : 5, 3, 1. Signal de recyclage présent mais en recul (Z1 né de la correction Y1), à
  déclarer au Project Lead. Aucun reclassement. Statut maintenu `drafted` : P4 sur Sonnet à lancer.
- 2026-12-03 — décisions du Project Lead du 2026-12-03 inscrites : D22 (captures recadrées sur ce que décrit la section,
  écran entier sur décision seulement) et D23 (aucune mention « depuis la version X » dans le corps du manuel).
- 2026-12-03 — validation P4 (Opus 5.5, contexte frais) : 2 HIGH, 6 LOW, 5 MEDIUM (13 findings), corrigés dans la fiche
  (C1, C3, C4, C6, C7, AC1 à AC5, AC8, AC9, tâches) sauf B5 et B10, posés au Project Lead (« Questions au Project Lead »,
  avec recommandation). Tendance : 8, 5, 3, 13 ; MEDIUM : 5, 3, 1, 5 ; la hausse vient de la décision du 2026-12-03, non
  des corrections précédentes. **P4 jouée sur Opus comme la P3, contrairement à la règle d'alternance ; la P5 ira à
  Sonnet.** Statut maintenu `drafted`.
- 2026-12-04 — note de passe (validation P1 de la 77-0) : la 77-0 coupe le manuel en chapitres et prend la garde **G29** ; **G28 reste à cette fiche**. Lignes 28 et 165 : la macro `\keshscreenshot` reste dans le préambule du maître, et la dépendance du `Makefile` reste compatible (D9 de la 77-0). À relire à la prochaine passe.
