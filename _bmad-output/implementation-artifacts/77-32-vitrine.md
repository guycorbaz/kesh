# Story 77-32 : Vitrine — page d'accueil du site, feuille de route du site et brochure (#1507)

Status: drafted

*Fiche rédigée le 2026-12-04 (Opus 5.5), selon `bmad-create-story`, au gabarit des fiches de l'Epic 77, sur les
décisions du Project Lead du 2026-12-04 (section « Décisions du Project Lead »). Epic 77, grand epic par dérogation
(`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`). Clé : **77-32**, le prochain numéro libre.
**Le README en est sorti le 2026-12-04 à 23 h 30 (décision du Project Lead) : il forme la story 77-33, qui passe en
premier. Cette story dépend de la 77-33** : elle reprend son jeu d'images (`website/img/vitrine/`) et sa garde G30. Elle pose
elle-même le lien du README vers la brochure refaite et l'extension de G19 à `releases/download/` (D6 de la 77-33,
remédiation P1 au commit `73c820d5d`). Branche `story/77-32-vitrine`, partie de `origin/main` à `895fa7357` ; elle reprendra la branche
de la 77-33 (ou `main`, une fois la 77-33 fusionnée) avant son développement. **Aucune migration, aucun code de
production, aucun changement d'API, aucun E2E.** Aucune compilation ni aucun gate lancé pour écrire la fiche.*

## Motif

« Des utilisateurs potentiels sont probablement en train de lire ces docs […] j'aimerais éviter de plomber Kesh »
(Project Lead, 2026-12-04). La page d'accueil du site ouvre sur une quarantaine de lignes d'annonces de release ; sa
feuille de route est une chronologie des versions et des stories ; la brochure liste les releases. Un lecteur neuf y lit
un historique, non un produit.

## Dérogations aux règles de l'epic (décision du Project Lead du 2026-12-04)

- **D4 de l'epic (« la brochure est exclue »)** : cette story touche la brochure, sur décision du Project Lead. La
  brochure reste hors de la liste fermée que la CI mesure (D16) ; le guide de rédaction s'y applique comme référence,
  mesuré à la main.
- **D18 de l'epic (« aucune story de l'epic ne modifie `CLAUDE.md` »)** : cette story réécrit le point 2 de l'audit des
  docs (PL6). La 77-33 réécrit les règles qui visent le README.
- **Entrée dans `main`** : à trancher (Q1). Le site se publie depuis `main` (`deploy-pages.yml`, à chaque push qui
  touche `website/**`) : attendre la fin de l'Epic 77 retarderait la vitrine de plusieurs releases.

## Story

En tant que personne qui découvre Kesh par son site ou sa brochure, je veux voir ce que Kesh fait, à quoi il ressemble,
ce qui vient ensuite et comment l'installer, afin de décider si je l'essaie.

## Contexte relevé (lu au dépôt à `895fa7357`, à relire à l'étape 0)

### Site (`website/`, en anglais)

- `index.html` (242 lignes) : un bandeau de release en tête de page, de « v0.24.0 released » à « v0.17.0 », une
  quarantaine de lignes, puis la présentation. La carte « Multi-tenant & RBAC » et l'accroche « multi-tenant »
  promettent ce que l'interface ne fait pas : une installation porte une société (G18 le tient pour les textes français,
  non pour le site). Le « Quick start » est celui d'un développeur (`git clone`, `docker-compose.dev.yml`,
  `npm run dev`).
- `roadmap.html` (529 lignes) : chronologie v0.1 à v0.24, numéros de story (« 8-1a … ✓ done »), statuts « Done »,
  « In progress », « Backlog ».
- `website/README.md` l. 18 : « Visual epic timeline (v0.1 + v0.2) ».
- `about.html`, `issues.html` : le lien « Roadmap » du menu reste ; hors périmètre.

### Brochure (`docs/manual/fr/marketing-brochure.tex`, 692 lignes ; PDF de la v0.24.0 : 56 Ko)

- § « Feuille de route » (l. 368-500) : « Déjà livré (v0.1 à v0.3.2) », puis des blocs par version. La l. 499 porte
  « documentation projet », exception de G25 ; la l. 600 renvoie à « la feuille de route détaillée ».
- Lignes 207, 317, 318 : quatre fragments assumés de G18, hors de la feuille de route.
- l. 95 : « fiduciaire gérant plusieurs dossiers clients » (une installation porte une société) ; l. 602 : « lancer une
  instance locale en moins de 5 minutes avec `docker compose up -d` » dans le clone ; l. 626-628 : « contactez un
  *partenaire Kesh certifié* via notre annuaire en ligne » — **aucun annuaire ni partenaire certifié n'existe à ma
  connaissance** (Q5).
- Aucune image. `docs/manual/Makefile` la construit depuis `fr/` (`make brochure`) ; sa règle `%.pdf` ne dépend que du
  `.tex`, de `kesh-style.sty` et du logo.

### Captures

Le jeu vient de la 77-33 (`website/img/vitrine/` : `accueil-graphiques.png`, `facture-qr.png`, `rapprochement.png`,
`bilan.png`). Le plan comptable (PL4, « éventuellement ») n'y est pas : il se recadre depuis
`kesh-gate-logs/ux-audit/captures/administration__accounts__charge__1440.png` (496 Ko, à compresser), dans les
conditions de prise de la 77-33 (D4 de sa fiche). La page *Plan comptable* change de groupe dans le menu à la tranche 1
(Epic 91), non de contenu ; le menu sort du cadre.

### Installation : ce que dit le manuel d'administration (PL8)

Relevé à la fiche 77-33 : conforme sur Docker Compose (§ « Méthode recommandée », l. 223-322) ; **E1** aucune
installation sans Docker décrite ; **E2** image `latest` sous un compose daté ; **E3** macOS dit « officiellement
supporté » puis écarté de la production. Ces écarts vont à la 77-17 ou en issue, selon la réponse du Project Lead à la Q2
de la 77-33.

### Gardes qui lisent le site ou la brochure (`crates/kesh-api/tests/textes_coherents.rs`)

| Garde | Ce qu'elle lit | Ce qui casse |
|---|---|---|
| G2, G4, G5 | brochure (par `manuels_fr()`) : « Réglages », Sterchi, KMU, « dossier surveillé » interdits | rien (négatifs) |
| G4-ter | brochure : forme « NNNN Nom » juste | une légende fautive du plan comptable |
| G18 | brochure : fragments assumés l. 207, 317, 318 ; `MULTI_SOCIETE_TOTAL = 25` | rouge si un fragment change ou part, ou si un texte neuf dit « multi-société » |
| G19 | `website/*.html` et les `.tex` : URL `raw.githubusercontent.com/…/<réf>` = `v<\keshVersion>` ; étendue par la 77-33 à `releases/download/` | rien, si les URL d'installation suivent le tag |
| G25 | brochure : « projet » hors exceptions ; exception périmée = rouge | rouge sur `documentation projet` (l. 499) quand la feuille de route sort |
| G26 | tout fichier versionné | une légende qui nommerait un tiers |
| G30 (77-33) | images citées par le README | à étendre au site et à la brochure (D7) |
| G29 (77-0, pas encore dans `main`) | (f) liste fermée des fichiers qui nomment un chemin de manuel | G30 étendue nomme la brochure : elle entre dans la liste de (f) si la 77-0 est fusionnée |

### Sites qui citent la feuille de route du site ou de la brochure

| Site | Sort |
|---|---|
| `CLAUDE.md` l. 356, point 2 de l'audit des docs | réécrit (PL6) |
| `scripts/prepare-release.sh` l. 350 (rappel, déjà repris par la 77-33 pour le README) | ajoute la feuille de route du site (D8) |
| `docs/manual/README.md` l. 108 : brochure, « mise à jour de la roadmap visible » | reformulé |
| `website/README.md` l. 18 | reformulé |
| brochure l. 369-500, 499, 600 | réécrits (D5) |

## Décisions du Project Lead (2026-12-04)

- **PL1 — README** : sorti de cette story le 2026-12-04 à 23 h 30, vers la 77-33, qui passe en premier. Cette story
  rebascule le lien du README vers la brochure réécrite (D6).
- **PL2 — Site, `website/index.html`.** Le texte sur la release en cours **quitte** la page d'accueil, qui présente
  Kesh.
- **PL3 — Feuille de route du site, `website/roadmap.html`.** Seulement ce qui va être fait, sans trop de détails ; ce
  qui est déjà fait n'y figure plus. Pas de dates promises, seulement un ordre (« bientôt », « ensuite », « plus
  tard »). Pas de numéros d'epic.
- **PL4 — Brochure.** La liste des releases et de leurs fonctionnalités **disparaît**. S'y ajoutent une partie de la
  capture de l'accueil avec ses graphiques, éventuellement le plan comptable, et une liste des fonctionnalités
  principales, le tout agréable à lire et qui incite à la lecture.
- **PL5 — Captures** : uniquement des données de démonstration ; un seul jeu pour le README, le site et la brochure ;
  des écrans que la tranche 1 du menu ne touche pas ; la revue vérifie qu'aucune donnée réelle n'apparaît.
- **PL6 — `CLAUDE.md`** : le point 2 de l'audit des docs devient « `website/roadmap.html` ne montre que ce qui vient ;
  un élément livré en sort à la release qui le livre ». Les autres sites qui citent la feuille de route se relèvent.
- **PL7 — Gardes** : toutes celles qui lisent `website/` ou la brochure se relèvent ; la fiche dit comment.
- **PL8 — Installation** : sur la page d'accueil du site et dans la brochure, Docker d'abord, comme la manière la plus
  simple (`docker compose` avec l'image publiée `gcorbaz/kesh`), quelques étapes, renvoi au manuel d'administration ;
  l'installation directe en second plan, avec un renvoi au manuel. Les écarts du manuel se relèvent sans le réécrire.

## Décisions du Project Lead du 2026-12-04 au soir

- **PL9 — Les promesses sans preuve sortent.** « Enlève les promesses qui n'existent pas : c'est dangereux. » Le
  « partenaire Kesh certifié », l'« annuaire en ligne », la « fiduciaire gérant plusieurs dossiers » sortent, ainsi que
  **toute autre affirmation de la brochure ou du site que le code de `main` ne confirme pas**. Un relevé exhaustif,
  phrase par phrase, de ce que la brochure et le site promettent, chaque promesse avec sa preuve au code ou au manuel ;
  ce qui n'a pas de preuve sort (D12, AC 11).
- **PL10 — La feuille de route du site s'aligne sur les milestones** (v0.25.0, v0.26.0, « Plus tard »), sans entrer
  dans le détail, et **ne mentionne que les nouvelles fonctionnalités**, jamais les bugs à corriger. Intitulés :
  « Bientôt », « Ensuite », « Plus tard » — les milestones, sans leur numéro ni leur date. La règle du `CLAUDE.md`
  s'écrit : « `website/roadmap.html` ne montre que les fonctionnalités nouvelles prévues aux milestones, sans détail ni
  correction de bug ; une fonctionnalité livrée en sort à la release qui la livre. » Elle remplace le texte de PL6.
- **PL11 — Le `docker-compose.yml` qui tire `latest` reste tel quel.** La documentation qui parle d'installation dit
  simplement **qu'il est préférable de fixer la version de l'image** (`gcorbaz/kesh:X.Y.Z`) plutôt que `latest`, avec une
  phrase sur la raison (un compose daté avec une image plus récente que lui, et une mise à jour qui arrive sans qu'on
  l'ait choisie, migration comprise). Ici : la page d'accueil du site et la brochure (D4). Le README : reporté à la 77-33
  par l'orchestrateur. Le manuel d'administration : **point du chapitre « Installation », story 77-17** (écart E2), non
  réécrit ici.

## Décisions de la fiche (à confirmer par la validation)

- **D1 — Périmètre.** `website/index.html`, `website/roadmap.html`, `website/README.md`,
  `docs/manual/fr/marketing-brochure.tex`, `website/img/vitrine/plan-comptable.png` (si retenu), `README.md` (**pour le seul
  lien vers la brochure refaite, D6** : aucune autre ligne du README ne change ici), `CLAUDE.md` (point 2), `scripts/prepare-release.sh` (rappel), `docs/manual/README.md`
  (l. 108), `crates/kesh-api/tests/textes_coherents.rs`. **Ni** `about.html`, **ni** `issues.html`, **ni** les manuels.
  Les PDF ne se commitent pas : la brochure se régénère à la release.
- **D2 — Ton.** Le guide de rédaction (`docs/manual/guide-de-redaction.md`) sert de référence : 25 mots par phrase au
  plus, voix active, un terme par notion, aucun nom de tiers (§ 14, G26), ni numéro d'issue ni version dans le texte
  (§ 13). Ni superlatif invérifiable (« pixel-perfect », « conforme au Code des obligations ») ni promesse. La liste des
  fonctionnalités est **celle du README de la 77-33**, traduite pour le site (en anglais) : la revue les compare puce à
  puce.
- **D3 — Page d'accueil du site.** Le bandeau de release disparaît. L'ordre : accroche ; `accueil-graphiques.png` ;
  fonctionnalités groupées par usage ; `facture-qr.png`, `rapprochement.png`, `bilan.png` ; « Install Kesh » (D4) ;
  documentation et brochure (D6) ; contribution ; la pile technique peut rester, plus bas. La carte et l'accroche
  « Multi-tenant » se reformulent (« Roles and permissions », données isolées par société). Images en
  `img/vitrine/<nom>.png`.
- **D4 — « Install Kesh » / « Installer Kesh »** (PL8), même contenu que la 77-33 (D5 de sa fiche) : Docker comme la
  manière la plus simple ; télécharger `docker-compose.yml` et `.env.example` au tag de la dernière version (URL
  `raw.githubusercontent.com/guycorbaz/kesh/v<version>/…`, tenues par G19) ; remplir le secret et les deux mots de
  passe ; `docker compose up -d` ; créer l'administrateur à `/setup` ; renvoi au manuel d'administration ; une phrase en
  second plan sur l'installation sans Docker, formulée comme la 77-33 l'aura tranché ; **une phrase conseille de fixer la version de l'image**
  (`gcorbaz/kesh:X.Y.Z`) plutôt que `latest`, avec sa raison (PL11). Le parcours du développeur quitte
  la page d'accueil et la brochure.
- **D5 — Brochure.** La section « Feuille de route » (l. 368-500) disparaît, avec ses renvois (l. 499, 600). La brochure
  reçoit : une page « Kesh en un coup d'œil » avec `accueil-graphiques.png` en pleine largeur ; la liste des
  fonctionnalités principales (D2), en `multicols` ; `plan-comptable.png` si elle se lit à la taille de la page ;
  « Installer Kesh » (D4) à la place de « Commencer avec Kesh » ou en tête de celle-ci. Images incluses par
  `\includegraphics{../../../website/img/vitrine/…}`, **sans** le repli `_placeholder` du manuel : une image manquante
  fait échouer `make brochure`. Les fragments de G18 (l. 207, 317, 318) restent mot pour mot, ou G18 change avec eux.
  Les promesses relevées (l. 95, 626-628) sortent (PL9), comme toute affirmation sans preuve (D12).
- **D6 — Le lien vers la brochure refaite** (report du D6 de la 77-33, remédiation P1 au commit `73c820d5d`). La 77-33
  a retiré du README tout lien vers la brochure : celle de la v0.24.0 porte des promesses fausses et la liste des
  releases. **Cette story pose le lien, une fois la brochure refaite** :
  - le README (section « Documentation ») et la page d'accueil du site (attribut `href`) lient
    `https://github.com/guycorbaz/kesh/releases/download/vX.Y.Z/kesh-brochure-X.Y.Z.pdf`, où `X.Y.Z` vaut
    `\keshVersion` ; c'est la seule ligne que cette story change au README ;
  - **G19 s'étend à cette forme** (D7), en Markdown et en attribut `href` : la version du tag et celle du nom de fichier
    égalent `\keshVersion`. Au bump de chaque release, la garde rougit tant que le lien n'a pas suivi : le lien se
    rebascule ainsi d'après la version, sans geste de plus ;
  - **geste d'après release** : les PDF sont joints à la release **à la main** (`.github/workflows/release.yml`
    n'attache rien, #746). Après la publication, `curl -sIL <lien de la brochure>` doit rendre 200 ; un 404 dit que le
    PDF n'est pas joint. Ce geste s'écrit à `CLAUDE.md` (point 4-ter, D8) et au rappel de `scripts/prepare-release.sh`.
  Entre le tag et l'envoi du PDF, le lien pointe un fichier absent : angle mort assumé, couvert par ce geste.
  Alternatives écartées : le PDF du dépôt par `raw.githubusercontent.com` (téléchargé sans version dans le nom) ;
  `releases/latest` (aucune garde).
- **D7 — Gardes** (PL7) :
  - **G18** : fragments de la brochure gardés ; s'ils changent, `MULTI_SOCIETE_ASSUME` et `MULTI_SOCIETE_TOTAL` changent
    dans le même commit, avec la preuve rouge puis verte.
  - **G19** : **étendue** à `github.com/guycorbaz/kesh/releases/download/v<A>/kesh-brochure-<B>.pdf`, en Markdown et en
    attribut `href` : `A` et `B` égalent `\keshVersion`. Positifs : au moins une telle URL lue au README et une dans
    `website/index.html`. Mutations : une version du tag, puis du nom de fichier, différente de `\keshVersion` rougit
    (AC 7) ; un lien `href` seul (sans Markdown) est vu.
  - **G25** : l'exception `documentation projet` (brochure) sort ; aucun « projet » neuf au sens de l'axe analytique.
  - **G2, G4, G4-ter, G5, G26** : inchangées ; la revue lit les légendes.
  - **G30** (posée par la 77-33) s'étend : (a) et (b) lisent aussi `website/*.html` et la brochure ; (e) `index.html` ne
    porte plus de bandeau de release (aucun `v\d+\.\d+\.\d+ released`) ; (f) `roadmap.html` ne porte ni « Done », ni
    numéro d'epic ou de story, ni date ; (g) la brochure n'a plus de section « Feuille de route ». Si la 77-0 est
    fusionnée, G30 entre dans la liste fermée de G29 (f), puisqu'elle nomme la brochure.
- **D8 — `CLAUDE.md` et sites voisins** (PL6, PL10), sans annotation : point 2 de l'audit des docs : « `website/roadmap.html`
  ne montre que les fonctionnalités nouvelles prévues aux milestones, sans détail ni correction de bug ; une
  fonctionnalité livrée en sort à la release qui la livre. `website/index.html` présente Kesh, sans annonce de release,
  et n'affirme rien que le code de `main` ne confirme ; `website/issues.html` aligné sur les labels GitHub. » Le rappel
  de `scripts/prepare-release.sh` ajoute « retirer de `website/roadmap.html` les fonctionnalités que vX livre » et
  « après publication, joindre les PDF à la main (#746) puis `curl -sIL` du lien de la brochure : 200 attendu ». Le
  point 4-ter de `CLAUDE.md` reçoit la même phrase : « le lien du README et du site vers la brochure
  (`releases/download/vX.Y.Z/kesh-brochure-X.Y.Z.pdf`) répond 200 après l'envoi des PDF ; G19 tient sa version ». `docs/manual/README.md`
  l. 108 : « Brochure marketing : fonctionnalités principales, captures, installation » ; `website/README.md` l. 18 :
  « What comes next (soon, next, later) ».
- **D9 — Feuille de route du site** (PL10, Q4 tranchée). Trois colonnes, une par milestone : « Bientôt » (milestone
  v0.25.0), « Ensuite » (v0.26.0), « Plus tard » (milestone « Plus tard »), sans numéro ni date ; le site étant en
  anglais, elles s'affichent « Soon », « Next », « Later ». **Source** : les issues de ces trois milestones portant
  `enhancement` (nouvelle fonctionnalité), lues en lecture seule à l'étape 0 (`gh issue list --milestone … --label
  enhancement --state open --json title`) ; ni `bug`, ni `known-failure`, ni dette, ni documentation. Une ligne par
  fonctionnalité, une phrase, sans numéro d'issue ni d'epic, sans statut. Des issues voisines se regroupent en une
  fonctionnalité. La liste tirée se joint au prompt de la revue, avec le milestone de chaque ligne.
- **D10 — Aucune donnée réelle** (PL5) : comme D9 de la 77-33, étendu à `plan-comptable.png`.
- **D12 — Relevé des promesses** (PL9). À l'étape 0, chaque phrase de `website/index.html` et de la brochure qui affirme
  ce que Kesh fait, garantit ou offre (fonction, norme, conformité, service, partenaire, délai, chiffre) entre dans un
  tableau `kesh-gate-logs/e77/77-32/promesses.md` : la phrase, son fichier et sa ligne, sa preuve (fichier et ligne du
  code de `main`, ou section du manuel qui la décrit et qui est elle-même vraie), et son sort (gardée, reformulée,
  retirée). Une phrase sans preuve sort. Le relevé se refait sur le texte final. Exemples déjà relevés : « partenaire
  Kesh certifié », « annuaire en ligne », « fiduciaire gérant plusieurs dossiers clients » (retirés) ; « pixel-perfect »,
  « conforme au Code des obligations », « en moins de 5 minutes », « multi-tenant » (à prouver, sinon retirés).
- **D11 — Gate.** En boucle : `cargo nextest run -E 'binary(textes_coherents)'` et `make -C docs/manual brochure` (par
  `scripts/mem-guard.sh`). La règle de l'epic demande le gate complet à toute story qui change une garde : même réponse
  qu'à la Q4 de la 77-33.

## Acceptance Criteria

1. **Site, accueil** : aucun texte de release ; accroche, captures du jeu de la 77-33, fonctionnalités (D2), « Install
   Kesh » (D4), lien vers la brochure (D6) ; plus de « multi-tenant ».
2. **Site, feuille de route** : seulement les fonctionnalités nouvelles des milestones v0.25.0, v0.26.0 et « Plus
   tard », en « Bientôt », « Ensuite », « Plus tard » (« Soon », « Next », « Later »), sans date, sans numéro de
   milestone, d'epic, d'issue ou de story, sans « Done », sans correction de bug (D9).
3. **Brochure** : plus de section « Feuille de route » ni de liste de releases ; une page avec la capture de l'accueil
   et ses graphiques ; les fonctionnalités principales ; le plan comptable si lisible ; « Installer Kesh » (D4) ;
   `make -C docs/manual brochure` vert ; le PDF produit (hors dépôt) relu, pages et poids notés au Dev Agent Record.
4. **Images** : aucune copie ; `plan-comptable.png`, s'il entre, respecte les bornes de la 77-33 (200 Ko, 1600 px, sans
   menu, bandeau ni pied de page) ; données relevées selon D10.
5. **`CLAUDE.md`** (point 2), `scripts/prepare-release.sh`, `docs/manual/README.md` et `website/README.md` suivent D8,
   sans annotation.
6. **Gardes** : G2, G4, G4-ter, G5, G18, G19, G25, G26 vertes ; G30 étendue (D7), son entrée au tableau mise à jour.
7. **Mutations**, chacune rouge puis verte, fichier restauré et *touché* : image citée par le site ou la brochure absente
   (G30 a) ; `v0.24.0 released` remis dans `index.html` (e) ; « Done » ou « Epic 68 » remis dans `roadmap.html` (f) ;
   section « Feuille de route » remise dans la brochure (g) ; lien de brochure du README, puis du site, à une version
   (de tag ou de nom de fichier) différente de `\keshVersion` (G19) ; image retirée de la brochure (`make brochure` rouge).
   Journal dans `kesh-gate-logs/e77/77-32/`.
8. **Exactitude** : chaque fonctionnalité citée se rattache à un chapitre du manuel, cité au Dev Agent Record ; rien
   n'est promis qui ne soit dans `main` ; les promesses sans preuve ont disparu (PL9, AC 11).
9. **Installation** : la page d'accueil et la brochure disent la même chose que le README de la 77-33 et que le manuel
   d'administration.
10. **Gate** : `binary(textes_coherents)` vert, `make -C docs/manual brochure` vert, et le gate que Q4 de la 77-33
    retient. Aucun PDF commité.
11. **Promesses** (PL9, D12) : le tableau des promesses couvre chaque phrase affirmative de `website/index.html` et de
    la brochure finales ; chacune porte une preuve au code de `main` ou au manuel, ou elle a disparu du texte. La revue
    tire au hasard au moins dix lignes du tableau et en relit la preuve ; elle cherche aussi une phrase affirmative
    absente du tableau.
12. **Version de l'image** (PL11) : la page d'accueil et la brochure conseillent de fixer `gcorbaz/kesh:X.Y.Z` plutôt
    que `latest`, en une phrase avec sa raison ; le `docker-compose.yml` n'a pas changé.
13. **Lien de la brochure** (D6) : le README et la page d'accueil lient la brochure refaite sous la forme
    `releases/download/vX.Y.Z/kesh-brochure-X.Y.Z.pdf` ; G19 étendue la tient ; le geste `curl -sIL` à 200 d'après
    release est écrit à `CLAUDE.md` (point 4-ter) et au rappel de `prepare-release.sh`, avec le rappel que les PDF se
    joignent à la main (#746).

## Tasks / Subtasks

- [ ] **Tâche 0 — Relevé** : reprendre la branche de la 77-33 (ou `main`) ; refaire les `grep` du contexte ; relire
      les réponses aux questions.
- [ ] **Tâche 1 — Gardes d'abord, rouges** (AC 6, 7) : G30 étendue, exception de G25, positif de G19.
- [ ] **Tâche 2 — Plan comptable** (AC 4), si retenu.
- [ ] **Tâche 3 — Site** (AC 1, 2) : `index.html` (D3, D4, D6), `roadmap.html` (D9), `website/README.md`.
- [ ] **Tâche 4 — Brochure** (AC 3, 8, 9) selon D5 ; `make -C docs/manual brochure` ; relire le PDF.
- [ ] **Tâche 5 — `CLAUDE.md` et sites voisins** (AC 5).
- [ ] **Tâche 6 — Mutations et gate** (AC 7, 10).

## Dev Notes

- **Le site se publie depuis `main`**, à chaque push qui touche `website/**` : la page d'accueil change en ligne dès la
  fusion, sans tag.
- **La brochure et les images** : la règle `%.pdf` du `Makefile` ne dépend pas des images ; une image changée ne
  reconstruit pas le PDF sans `make clean`. Ajouter les images en dépendance est permis, non exigé.
- **Le texte du site, en anglais, et celui de la brochure, en français**, disent la même chose que le README.
- **Après cette story**, tout epic qui livre un élément de la feuille de route le retire de `roadmap.html` à sa release
  (D8).

### Project Structure Notes

- Modules de production touchés : **aucun**.
- **Recoupements** : la 77-33 (dont cette story dépend) ; la 77-0 (`textes_coherents.rs`, G29) ; l'Epic 91 — aucun
  fichier commun.
- **Passes de validation et de revue** : le prompt **nomme le manuel** (`CLAUDE.md` § *Le prompt d'une passe doit
  NOMMER le manuel*) : le manuel d'administration (§ Installation) contre D4 ; les manuels contre chaque fonctionnalité
  citée ; la **brochure, PDF compris**, aplatie par `pdftotext marketing-brochure.pdf - | tr '\n' ' ' | tr -s ' '`. Il cite
  le guide de rédaction. Axes obligatoires : données fictives, exactitude des promesses, gardes et mutations, sites de la
  feuille de route (`grep` refait), installation, ton. Il interdit `scripts/prepare-release.sh` et toute commande `gh`
  qui écrit.

### References

- [Source : fiche 77-33 (README), branche `story/77-33-readme`]
- [Source : `CLAUDE.md` § *Documentation à synchroniser* (point 2)]
- [Source : `crates/kesh-api/tests/textes_coherents.rs` — G18 (l. 1427-1690), G19 (l. 1836), G25 (l. 2749-3290)]
- [Source : `docs/manual/guide-de-redaction.md` §§ 2, 13, 14, 15]
- [Source : `_bmad-output/planning-artifacts/epic-91-nettoyage-menu-parametres.md` (branche `epic/91-…`), § 91-1a et 91-1b]

## Questions pour le Project Lead

- **Q1 — Entrée dans `main`** : PR directe vers `main`, après la 77-33, sans attendre la fin de l'Epic 77 ?
- **Q4 — tranchée le 2026-12-04 au soir** (PL10) : la feuille de route suit les milestones, fonctionnalités nouvelles
  seulement (D9).
- **Q5 — tranchée le 2026-12-04 au soir** (PL9) : les promesses sans preuve sortent (D12).

(Les questions Q2 et Q3 — installation sans Docker, forme du lien de la brochure — et le gate sont posés à la 77-33 ;
cette story suit ses réponses.)

## Notes de version

« La page d'accueil du site et la brochure présentent Kesh en images, avec ses fonctionnalités principales et son
installation par Docker. La feuille de route du site ne montre plus que ce qui vient. »

## Change Log

- 2026-12-04 : fiche rédigée (Opus 5.5) sur les décisions du Project Lead du 2026-12-04.
- 2026-12-04, 23 h 30 : le README sort de cette story vers la 77-33, qui passe en premier (décision du Project Lead) ;
  le jeu d'images, G30 et l'extension de G19 partent avec lui ; cette story en dépend. Validation à lancer après celle
  de la 77-33.
- 2026-12-04 : report du D6 de la 77-33 (remédiation P1, `73c820d5d`) : le lien du README vers la brochure refaite,
  l'extension de G19 à `releases/download/` et le `curl -sIL` d'après release passent ici (D1, D6, D7, D8, AC 7, AC 13).
- 2026-12-04 au soir : décisions PL9 à PL11 du Project Lead reportées — promesses sans preuve retirées et relevé
  exhaustif (D12, AC 11) ; feuille de route alignée sur les milestones, fonctionnalités nouvelles seulement (D8, D9,
  AC 2 ; Q4 tranchée) ; version de l'image à fixer, compose inchangé (D4, AC 12 ; manuel à la 77-17). Q5 tranchée.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
