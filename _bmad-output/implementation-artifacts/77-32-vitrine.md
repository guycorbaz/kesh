# Story 77-32 : Vitrine — page d'accueil du site, feuille de route du site et brochure (#1507)

Status: drafted

*Fiche rédigée le 2026-12-04 (Opus 5.5), selon `bmad-create-story`, au gabarit des fiches de l'Epic 77, sur les
décisions du Project Lead du 2026-12-04 (section « Décisions du Project Lead »). Epic 77, grand epic par dérogation
(`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`). Clé : **77-32**, le prochain numéro libre.
**Le README en est sorti le 2026-12-04 à 23 h 30 (décision du Project Lead) : il forme la story 77-33, qui passe en
premier. Cette story dépend de la 77-33** : elle reprend son jeu d'images (`website/img/vitrine/`) et sa garde G30. Elle pose
elle-même le lien du README vers la brochure refaite et l'extension de G19 à `releases/download/` (D6 de la 77-33,
remédiation P1 au commit `73c820d5d`). Branche `story/77-32-vitrine`. **Base : `origin/release/2026-12-05b`** (qui porte la 77-33, `de6e5472b`, et la 77-0, entrée dans `main`
à `a3edf190c`) ; **`main` une fois la v0.24.1 fusionnée**. La fiche était partie de `895fa7357` : base périmée, corrigée à la validation P1. **Aucune migration, aucun code de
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
- **Entrée dans `main`** : Q1 tranchée dans le sens de la validation P1 (H1). Le site se publie depuis `main`
  (`deploy-pages.yml`, à chaque push qui touche `website/**`) : attendre la fin de l'Epic 77 retarderait la vitrine de
  plusieurs releases. **Le lien vers la brochure (README et site) n'entre que dans la branche de release qui régénère la
  brochure** (D6) ; le reste de la story peut entrer par PR directe.

## Story

En tant que personne qui découvre Kesh par son site ou sa brochure, je veux voir ce que Kesh fait, à quoi il ressemble,
ce qui vient ensuite et comment l'installer, afin de décider si je l'essaie.

## Contexte relevé (lu à `895fa7357`, numéros de ligne corrigés à la validation P1 sur `origin/release/2026-12-05b` ; à relire à l'étape 0)

### Site (`website/`, en anglais)

- `index.html` (242 lignes) : un bandeau de release en tête de page, de « v0.24.0 released » à « v0.17.0 », une
  quarantaine de lignes, puis la présentation. La carte « Multi-tenant & RBAC » et l'accroche « multi-tenant »
  promettent ce que l'interface ne fait pas : une installation porte une société (G18 le tient pour les textes français,
  non pour le site). Le « Quick start » est celui d'un développeur (`git clone`, `docker-compose.dev.yml`,
  `npm run dev`).
- `roadmap.html` (529 lignes) : chronologie v0.1 à v0.24, numéros de story (« 8-1a … ✓ done »), statuts « Done »,
  « In progress », « Backlog ».
- `website/README.md` l. 18 : « Visual epic timeline (v0.1 + v0.2) ».
- `about.html` : **entre au périmètre et au relevé** (H2, PL9 vise tout le site). Elle porte « Multi-tenant by design »,
  « Pixel-perfect », « Single-binary deployment », « required for automated reconciliation since 2018 », « shipped in
  v0.4 », « shipped in v0.3 » : chacune se prouve ou sort.
- `roadmap.html` l. 43 porte un **second paragraphe de limites** (« no year-end closing… Swiss VAT is not yet enforceable (ten critical issues remain open)… (#235) ») : il sort avec la chronologie (L2) ; son « ten critical issues » est démenti, les issues de TVA étant P2 depuis le 2026-11-21. Les limites vivent sur `index.html` (D3).
- `issues.html` : le lien « Roadmap » du menu reste ; hors périmètre.

### Brochure (`docs/manual/fr/marketing-brochure.tex`, 692 lignes ; PDF de la v0.24.0 : 56 Ko)

- § « Feuille de route » (l. 368-500) : « Déjà livré (v0.1 à v0.3.2) », puis des blocs par version. La l. 499 porte
  « documentation projet », exception de G25 ; la l. 600 renvoie à « la feuille de route détaillée ».
- Lignes 207, 317, 318 : quatre fragments assumés de G18, hors de la feuille de route.
- l. 95 : « fiduciaire gérant plusieurs dossiers clients » (une installation porte une société) ; **l. 203-209 : encadré
  « Fiduciaires »** ; l. 602 : « lancer une
  instance locale en moins de 5 minutes avec `docker compose up -d` » dans le clone ; l. 626-628 : « contactez un
  *partenaire Kesh certifié* via notre annuaire en ligne » — **aucun annuaire ni partenaire certifié n'existe à ma
  connaissance** (Q5).
- Aucune image. `docs/manual/Makefile` la construit depuis `fr/` (`make brochure`) ; sa règle `%.pdf` ne dépend que du
  `.tex`, de `kesh-style.sty` et du logo.

### Captures

**La 77-33 n'a livré que trois images** (`git ls-tree origin/release/2026-12-05b website/img/vitrine/`) :
`accueil-graphiques.png`, `bilan.png` et `plan-comptable.png` (127 762 octets, déjà cité par le README). **`facture-qr.png`
et `rapprochement.png` n'existent pas** : la décision PL14 de la 77-33 les renvoie à cette story, « avec un jeu de
démonstration entièrement fictif préparé à part ». Cette story les produit selon **D13**. Elle ne réutilise ni
`peupler.sh` ni les captures de `kesh-gate-logs/ux-audit/` : celles-ci portent « Swisscom Services SA » (`peupler.sh`
l. 48), l'IDE `CHE109322551` de `kesh-seed` (`crates/kesh-seed/src/lib.rs:254`, clé de contrôle valide, donc peut-être celui
d'une vraie entreprise), un téléphone `+41 21 123 45 67` et `https://example.ch` (l. 262-263, domaine non réservé).

### Installation : ce que dit le manuel d'administration (PL8)

Relevé à la fiche 77-33 : conforme sur Docker Compose (`docs/manual/fr/chapitres/administration/installation.tex`, le manuel étant coupé en chapitres par la 77-0 ; les l. 223-322 de `admin-manual.tex` sont périmées) ; **E1** aucune
installation sans Docker décrite ; **E2** image `latest` sous un compose daté ; **E3** macOS dit « officiellement
supporté » puis écarté de la production. Ces écarts vont à la 77-17 ou en issue, selon la réponse du Project Lead à la Q2
de la 77-33.

### Gardes qui lisent le site ou la brochure (`crates/kesh-api/tests/textes_coherents.rs`)

| Garde | Ce qu'elle lit | Ce qui casse |
|---|---|---|
| G2, G4, G5 | brochure (par `manuels_fr()`) : « Réglages », Sterchi, KMU, « dossier surveillé » interdits | rien (négatifs) |
| G4-ter | brochure : forme « NNNN Nom » juste | une légende fautive du plan comptable |
| G18 (l. 1688) | brochure : fragments assumés l. 207, 317, 318 ; `MULTI_SOCIETE_TOTAL = 25` (`MULTI_SOCIETE_ASSUME` l. 1586-1631) | rouge si un fragment change ou part, ou si un texte neuf dit « multi-société » ; **les quatre entrées de la brochure sortent (H3, D7)** |
| G19 (l. 1909) | `website/*.html` et les `.tex` : URL `raw.githubusercontent.com/…/<réf>` = `v<\keshVersion>` ; **posée ici** (D7) pour `releases/download/` ; la 77-33 l'a reportée (son D6) | rien, si les URL d'installation suivent le tag ; **étendue aux liens vers les manuels et la brochure (D6, D7)** |
| G25 (l. 3249) | brochure : « projet » hors exceptions ; exception périmée = rouge | rouge sur `documentation projet` (l. 499) quand la feuille de route sort |
| G26 | tout fichier versionné ; **ne lit pas l'intérieur des images** (L2) | une légende qui nommerait un tiers ; la liste d'empreintes ne contient pas les banques que la brochure nomme |
| G30 (77-33, l. 3962 pour l'extracteur) | images citées par le README, par `(?:\]\(\|src=")website/img/vitrine/` | à étendre au site et à la brochure, **deux formes de citation à nommer** (M3, D7) |
| G29 (77-0, dans `main`) | (f) liste fermée des fichiers qui nomment un chemin de manuel ; `textes_coherents.rs` est exclu du balayage (`g29_dans_le_balayage`, l. 4314-4319) | l'extension de G30 n'y entre pas ; le risque vient de `website/index.html`, `website/README.md` et `prepare-release.sh`, s'ils écrivent `docs/manual`, `admin-manual` (M2, D6) |

### Sites qui citent la feuille de route du site ou de la brochure

| Site | Sort |
|---|---|
| `CLAUDE.md` l. 355, point 2 de l'audit des docs | réécrit (PL6) |
| `scripts/prepare-release.sh` l. 350 (rappel, déjà repris par la 77-33 pour le README) | ajoute la feuille de route du site (D8) |
| `docs/manual/README.md` l. 202 : brochure, « mise à jour de la roadmap visible » | reformulé |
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

- **PL12 — Pas de flou** (Project Lead, 2026-12-04) : aucune capture n'est floutée ni masquée ; les données sont
  fictives, non cachées (D13).

## Décisions de la fiche (à confirmer par la validation)

- **D1 — Périmètre.** `website/index.html`, **`website/about.html`** (H2), `website/roadmap.html`, `website/README.md`,
  `docs/manual/fr/marketing-brochure.tex`, `website/img/vitrine/facture-qr.png` et `rapprochement.png` (D13), `README.md`
  (**pour le seul lien vers la brochure refaite, D6** : aucune autre ligne du README ne change ici), `CLAUDE.md` (point 2),
  `scripts/prepare-release.sh` (rappel), `docs/manual/README.md` (l. 202), `crates/kesh-api/tests/textes_coherents.rs`.
  **Ni** `issues.html`, **ni** les manuels. Les PDF ne se commitent pas : la brochure se régénère à la release.
- **D2 — Ton.** Le guide de rédaction (`docs/manual/guide-de-redaction.md`) sert de référence : 25 mots par phrase au
  plus, voix active, un terme par notion, aucun nom de tiers (§ 14, G26 ; **les noms techniques des parties techniques restent** : Docker, Rust, Axum, SvelteKit, MariaDB, Playwright ; la section « Built with BMAD » de `about.html`, qui nomme des modèles d'IA, est la **Q7**), ni numéro d'issue ni version dans le texte
  (§ 13). Ni superlatif invérifiable (« pixel-perfect », « conforme au Code des obligations ») ni promesse. La liste des
  fonctionnalités est **celle du README de la 77-33**, traduite pour le site (en anglais) : la revue les compare puce à
  puce.
- **D3 — Page d'accueil du site.** Le bandeau de release disparaît. L'ordre : accroche ; `accueil-graphiques.png` ;
  fonctionnalités groupées par usage ; `facture-qr.png`, `rapprochement.png`, `bilan.png` ; « Install Kesh » (D4) ;
  documentation et brochure (D6) ; contribution ; la pile technique peut rester, plus bas. La carte et l'accroche
  « Multi-tenant » se reformulent (« Roles and permissions », limités aux trois rôles : L3 ; aucune mention de données
  isolées par société). Images en `img/vitrine/<nom>.png`. **Les limites** (aucun exercice encore clôturé dans Kesh, TVA
  pas encore opposable) que portait le bandeau supprimé **restent dites sur le site**, en un paragraphe « Limits » en
  accord avec celui du README de la 77-33 (M6) ; ce paragraphe ne nomme aucun contributeur.
- **D4 — « Install Kesh » / « Installer Kesh »** (PL8), même contenu que la 77-33 (D5 de sa fiche) : Docker comme la
  manière la plus simple ; télécharger `docker-compose.yml` et `.env.example` au tag de la dernière version (URL
  `raw.githubusercontent.com/guycorbaz/kesh/v<version>/…`, tenues par G19) ; remplir le secret et les deux mots de
  passe ; `docker compose up -d` ; créer l'administrateur à `/setup` ; renvoi au manuel d'administration ; une phrase en
  second plan sur l'installation sans Docker, formulée comme la 77-33 l'aura tranché ; **une phrase de prérequis** (Linux, Docker ≥ 24, `prerequis-systeme.tex`) et **une mise en garde** (derrière un reverse proxy HTTPS, jamais le port 80 exposé directement ; rien d'exposé avant la création de l'administrateur à `/setup` : le premier qui l'atteint devient administrateur, `premier-demarrage.tex`), avec un renvoi aux chapitres `docs/manual/fr/chapitres/administration/…` (M3) ; **une phrase conseille de fixer la version de l'image**
  (`gcorbaz/kesh:X.Y.Z`) plutôt que `latest`, avec sa raison (PL11). Le parcours du développeur quitte
  la page d'accueil et la brochure.
- **D5 — Brochure.** La section « Feuille de route » (l. 368-500) disparaît, avec ses renvois (l. 499, 600). **Sortent
  aussi, sans option « mot pour mot » (H3)** : la promesse du sélecteur de langue (l. 318, « Un sélecteur … est prévu pour
  une version ultérieure », qu'aucun milestone ne porte), « Architecture multi-tenant » (l. 317) et l'encadré « Fiduciaires »
  (l. 203-209). Les banques nommées sortent du texte (PostFinance, Raiffeisen, UBS, Credit Suisse, Migros Bank, Twint Pro :
  L2) ; **G26 ne lit pas l'intérieur des images** : la revue contrôle à l'œil que les captures n'en nomment aucune. La
  brochure reçoit : une page « Kesh en un coup d'œil » avec `accueil-graphiques.png` en pleine largeur ; la liste des
  fonctionnalités principales (D2), en `multicols` ; `plan-comptable.png` (déjà livré par la 77-33) s'il se lit à la taille de la page ;
  « Installer Kesh » (D4) à la place de « Commencer avec Kesh » ou en tête de celle-ci. Images incluses par
  `\includegraphics{../../../website/img/vitrine/…}`, **sans** le repli `_placeholder` du manuel : une image manquante
  fait échouer `make brochure`. Les fragments de G18 (l. 207, 317, 318) **sortent** (H3) : G18 change avec eux (D7).
  Les promesses relevées (l. 95, 626-628) sortent (PL9), comme toute affirmation sans preuve (D12). **La couverture, les cartouches et le dos entrent au relevé (L7)** : cartouche « Conformité Code des obligations CH / Multilingue / Self-hosting Docker », « Conforme au Code des obligations suisse », « Souverain », « Kesh répond à tous ces critères », page « Pourquoi Kesh ? », et les phrases relevées par la P2 (« Kesh gère parfaitement… associations », « Plan comptable adapté aux associations », « Conservation 10 ans conforme OLICo, Art. 83b CC », « Journal d'audit centralisé », « financé par… prestations partenaires », « nom de domaine… 5–20 CHF/mois », « Idéal pour… fiduciaires multilingues », « Import bancaire et réconciliation en un clic »), chacune prouvée ou retirée. La version du cartouche et du pied de dos reste `\keshVersion`, que gère `prepare-release` : **choix de mise en page, non une promesse** (le § 13 du guide vise le corps du texte).
- **D6 — Le lien vers la brochure refaite** (report du D6 de la 77-33, remédiation P1 au commit `73c820d5d`). La 77-33
  a retiré du README tout lien vers la brochure : celle de la v0.24.0 porte des promesses fausses et la liste des
  releases. **Cette story pose le lien, une fois la brochure refaite** :
  - **ce lien n'entre que dans la branche de release qui régénère la brochure et relève `\keshVersion`** (H1) : fusionné
    seul dans `main`, il pointerait la brochure de la v0.24.0 (ses promesses, sa liste de releases) que la 77-33 a
    retirée pour cette raison, et le site se publie à chaque push sur `main`. Pas de PR directe pour ce commit ; à
    défaut, on le scinde du reste ;
  - le README (section « Documentation ») et la page d'accueil du site (attribut `href`) lient
    `https://github.com/guycorbaz/kesh/releases/download/vX.Y.Z/kesh-brochure-X.Y.Z.pdf`, où `X.Y.Z` vaut
    `\keshVersion` ; c'est la seule ligne que cette story change au README ;
  - **le site lie de même les manuels** par `releases/download/vX.Y.Z/kesh-manuel-administrateur-X.Y.Z.pdf` et
    `kesh-manuel-utilisateur-X.Y.Z.pdf` (M2) : un chemin relatif ne marche pas sur Pages, et `blob/main` peut être en avance
    sur l'image publiée. Cette forme n'écrit aucun des jetons que G29 (f) cherche ;
  - **G19 s'étend à ces formes** (D7), en Markdown et en attribut `href` : la version du tag et celle du nom de fichier
    égalent `\keshVersion`. Au bump de chaque release, la garde
    rougit tant que le lien n'a pas suivi, mais elle **ne réécrit aucune URL** : `prepare-release.sh` ne le fait pas (son rappel est manuel), le rappel de D8 demande de mettre à jour à la main les liens de brochure et de manuels (README et site) et les URL `raw` du site ;
  - **geste d'après release** : les PDF sont joints à la release **à la main** (`.github/workflows/release.yml`
    n'attache rien, #746). Après la publication, `curl -sIL <lien de la brochure>` doit rendre 200 ; un 404 dit que le
    PDF n'est pas joint. Ce geste s'écrit à `CLAUDE.md` (point 4-ter, D8) et au rappel de `scripts/prepare-release.sh`.
  Entre le tag et l'envoi du PDF, le lien pointe un fichier absent : angle mort assumé, couvert par ce geste.
  Alternatives écartées : le PDF du dépôt par `raw.githubusercontent.com` (téléchargé sans version dans le nom) ;
  `releases/latest` (aucune garde).
- **D7 — Gardes** (PL7) :
  - **G18** (H3) : les **quatre entrées de la brochure sortent** de `MULTI_SOCIETE_ASSUME` (`textes_coherents.rs:1586-1631`)
    et `MULTI_SOCIETE_TOTAL` passe de 25 à **19** (retrait de **6 occurrences**, 4 entrées : le total compte les occurrences du motif, non les entrées ; `entre plusieurs sociétés` + `plusieurs sociétés` = 2, `entre dossiers` + `sélecteur permettant de basculer` = 2, `est multi-société` = 1, `La bascule entre sociétés` = 1), **valeur recomptée depuis la source** à l'étape 0, dans le même commit que
    le texte, avec la preuve rouge puis verte.
  - **G19** : **étendue** à `github.com/guycorbaz/kesh/releases/download/v<A>/kesh-<nom>-<B>.pdf` pour **les trois noms de
    PDF** (`kesh-brochure`, `kesh-manuel-utilisateur`, `kesh-manuel-administrateur`, M2), en Markdown et en attribut
    `href` : `A` et `B` égalent `\keshVersion`. Positifs : au moins une telle URL lue au README et une dans
    `website/index.html` (brochure, et chaque manuel que le site lie). Mutations : une version du tag, puis du nom de
    fichier, différente de `\keshVersion` rougit (AC 7) ; un lien `href` seul (sans Markdown) est vu.
  - **G25** : l'exception `documentation projet` (brochure) sort ; aucun « projet » neuf au sens de l'axe analytique.
  - **G2, G4, G4-ter, G5, G26** : inchangées ; la revue lit les légendes.
  - **G30** (posée par la 77-33) s'étend (M3) : (a) se lit **par source** ; (b) (« chaque image du dossier est citée ») se lit sur l'**union README + site + brochure** (`facture-qr.png` et `rapprochement.png` n'étant citées que par le site ou la brochure), d'où l'**ordre des commits** : une image déposée sans sa citation rougit (b), image et citation entrent donc dans le même commit. (a) et (b) lisent aussi `website/*.html` et la brochure, **sous leurs deux
    formes de citation**, que l'extracteur actuel (`(?:\]\(|src=")website/img/vitrine/`, l. 3962) ne voit pas :
    `src="img/vitrine/x.png"` (site) et `\includegraphics[…]{../../../website/img/vitrine/x.png}` (brochure). Pour chaque
    source, **un positif de lecture** (un nombre minimal de citations lues : site, brochure), **des témoins** dans
    `la_vitrine_temoins` (une citation de chaque forme, vue ; une image absente, vue) et **une mutation par forme**
    (AC 7). (e) `index.html` ne porte **aucun `v\d+\.\d+\.\d+` hors des URL** (`/vX.Y.Z/`, `releases/download/`) : le bandeau
    écrit aussi « v0.23.1 — » et « v0.17.8 was » (L1) ; (f) `roadmap.html` ne porte ni « Done », ni numéro d'epic ou de
    story, ni date (`\b20\d\d\b` et noms de mois, anglais, L1) ; (g) la brochure n'a plus de section « Feuille de
    route ». **G29 (f)** : `textes_coherents.rs` est exclu de son balayage (l. 4314-4319) ; la garde ne se déclenche que si
    `website/index.html`, `website/README.md` ou `prepare-release.sh` écrivent un chemin de manuel : ils ne l'écrivent pas
    (liens `releases/download/`).
- **D8 — `CLAUDE.md` et sites voisins** (PL6, PL10), sans annotation : point 2 de l'audit des docs (**`website/about.html` y entre, L1** ; `website/README.md` et le rappel de `prepare-release.sh` la nomment aussi) : « `website/roadmap.html`
  ne montre que les fonctionnalités nouvelles prévues aux milestones, sans détail ni correction de bug ; une
  fonctionnalité livrée en sort à la release qui la livre. `website/index.html` et `website/about.html` présentent Kesh, sans annonce de release,
  et n'affirment rien que le code de `main` ne confirme ; `website/issues.html` aligné sur les labels GitHub. » Le rappel
  de `scripts/prepare-release.sh` ajoute « retirer de `website/roadmap.html` les fonctionnalités que vX livre » et
  « mettre à jour les liens de brochure et de manuels (README et site) et les URL `raw` du site » ; « après publication, joindre les PDF à la main (#746) puis `curl -sIL` du lien de la brochure : 200 attendu ». Le
  point 4-ter de `CLAUDE.md` reçoit la même phrase : « le lien du README et du site vers la brochure
  (`releases/download/vX.Y.Z/kesh-brochure-X.Y.Z.pdf`) répond 200 après l'envoi des PDF ; G19 tient sa version ». `docs/manual/README.md`
  l. 202 : « Brochure marketing : fonctionnalités principales, captures, installation » ; `website/README.md` l. 18 :
  « What comes next (soon, next, later) ».
- **D9 — Feuille de route du site** (PL10, Q4 tranchée). Trois colonnes, une par milestone : « Bientôt » (**le prochain
  milestone**), « Ensuite » (**le suivant**), « Plus tard » (milestone « Plus tard »), sans numéro ni date ; le site
  étant en anglais, elles s'affichent « Soon », « Next », « Later ». **La fiche ne code en dur aucun numéro de
  milestone** : ils se renomment (M5). **Source** : les issues de ces trois milestones portant `enhancement`, lues en
  lecture seule à l'étape 0 (`gh issue list --milestone … --label enhancement --state open --json title`). **Le label
  `enhancement` n'isole pas les fonctionnalités nouvelles** : il couvre aussi un défaut de texte (#1768), un défaut
  (#1706), une correction de sécurité (#173), l'outillage BMAD (#1786), des contrôles de cohérence (#1434, #1435) et une
  issue `documentation` (#402) ; « Plus tard » compte 119 issues ouvertes dont une soixantaine `enhancement`. On trie donc
  à la main, ligne à ligne, et l'on **regroupe par thème** ; ni `bug`, ni `known-failure`, ni dette, ni documentation,
  ni outillage. Une ligne par fonctionnalité, une phrase, sans numéro d'issue ni d'epic, sans statut.
  **La liste tirée est soumise au Project Lead avant toute publication** : c'est un engagement public (tâche 3, AC 2).
  Elle se joint aussi au prompt de la revue, avec le milestone de chaque ligne.
- **Proposition de complément à PL10, à soumettre au Project Lead (non adoptée, PL10 n'est pas réécrite).** La règle ne
  dit pas qu'à chaque release « Bientôt » reçoit le contenu du milestone qui devient courant et que « Ensuite » prend le
  suivant, ni que la page se refait quand un milestone change ou est renommé. Texte proposé, à ajouter à la règle de
  `CLAUDE.md` : « À chaque release, les colonnes se décalent (« Ensuite » devient « Bientôt »), et la page se refait
  d'après les milestones à chaque renommage de l'un d'eux. » À écrire aussi au rappel de `prepare-release.sh` si le
  Project Lead l'adopte (M6).
- **D10 — Aucune donnée réelle** (PL5) : comme D9 de la 77-33, étendu aux deux images neuves (D13) ; `plan-comptable.png`
  est celui de la 77-33, déjà relevé par elle.
- **D12 — Relevé des promesses** (PL9, M4, H2). **Périmètre : `website/index.html`, `website/about.html`,
  `website/roadmap.html` et la brochure.** Le relevé est **mécanique** (recette fixée ci-dessous, M2), non un jugement sur « ce qui affirme » : à
  l'étape 0, on extrait **toutes** les phrases du texte final, du `pdftotext` de la brochure (aplati, cartouche de
  couverture, tableaux et pieds de page compris) et du texte de chaque page HTML, **numérotées, une par ligne**, leur
  nombre écrit au journal ; chacune se classe dans `kesh-gate-logs/e77/77-32/promesses.md` : fichier et ligne, **preuve**,
  sort (gardée, reformulée, retirée). **La preuve vient du code** (fichier et ligne de `main`) ; **un chapitre de manuel ne
  compte comme preuve que s'il a été réécrit** (langage clair, sans encadré « À revoir ») ; un manuel ancien n'en est pas
  une. On reprend le relevé de la 77-33 pour les phrases identiques au README. Une phrase sans preuve sort. Le relevé se
  refait sur le texte final. Exemples déjà relevés : « partenaire Kesh certifié », « annuaire en ligne », « fiduciaire
  gérant plusieurs dossiers clients » (retirés) ; « pixel-perfect », « conforme au Code des obligations », « en moins de
  5 minutes », « multi-tenant » (à prouver, sinon retirés). Les phrases que la validation P1 a déjà trouvées sans preuve
  ou démenties sont au Change Log ; elles ne sont pas un relevé exhaustif.
  **Recette d'extraction (M2).**
  - **PDF** : `pdftotext marketing-brochure.pdf - | tr '\n' ' ' | tr -s ' '`, puis `pdfinfo` (titre, sujet : `pdftitle` et `pdfsubject` de `kesh-style.sty`). **HTML** : le texte visible **et** les attributs `title`, `alt`, `aria-label`, les `content` des `<meta>` (dont `description`, `index.html` l. 6-7) et le `<title>`.
  - **Unité** : la phrase, découpée sur `[.;:!?]` ; **chaque puce, chaque ligne de tableau (cartouches compris) et chaque titre** forment une unité à part, même sans verbe. Les artefacts d'icônes (`[lock]`, `A/B`, `→`, `::`, `§`) sont écartés au découpage, la règle écrite au journal.
  - **Seconde preuve indépendante** : un `grep -c` de mots-clés de promesse (« conforme », « partenaire », « certifié », « 100 », « entièrement », « automatique », « tous », « toutes », et leurs équivalents anglais pour le site) sur le texte brut, comparé au tableau : le nombre de hits sans ligne au tableau doit être nul. Le tableau et son nombre sortant du même extracteur, ils ne prouvent rien seuls.
  - **Critère de clôture** : la **liste fermée des phrases sans preuve**, **retirées** du texte, écrite au journal ; le relevé se refait sur le texte final et cette liste doit y être vide.
- **D13 — Jeu fictif de la facture et de la réconciliation** (C1, PL12). `facture-qr.png` et `rapprochement.png` se
  prennent, **dans cet ordre**, ainsi :
  1. **Instance jetable** selon la recette L7 de la 77-33, puis l'onboarding de démonstration. Le seed ne crée ni contact,
     ni facture, ni compte bancaire. **Ni `peupler.sh` ni les captures de `ux-audit`.**
  2. **Avant toute validation et tout rendu de PDF** : `UPDATE companies SET ide_number = NULL WHERE id = …;` (le CHECK
     `^CHE[0-9]{9}$` accepte NULL, `20260404000001_initial_schema.sql:21`, et l'API ne modifie pas l'IDE) ; téléphone et
     site à `null` par l'API `UpdateCompanyContactDetailsRequest` (une clé absente efface aussi, `routes/companies.rs:230-245`) ;
     e-mail de la société à NULL (ou une adresse en `example.org`, domaine réservé). **L'ordre compte** :
     `issued_invoice_pdf::get_or_freeze` fige le PDF au premier rendu (`invoice_pdf_service.rs:283`), et le PDF imprime
     ces six champs d'en-tête (`entete_de_la_societe`, l. 576-590).
  3. **Nom et adresse de la société** : « Démo SA », « Rue de la Démo » (seed, l. 120-131), manifestement fictifs.
  4. **Contacts** (noms et adresses) tirés de cette **liste fermée de noms manifestement fictifs**, hors de toute autre :
     « Exemple Client SA », « Dupont Démo SA », « Atelier Modèle Sàrl », « Muster Demo AG », « Test Fournisseur SA » ; adresses
     « Rue de l'Exemple 1 », « Rue du Modèle 2 », « Musterstrasse 3 », avec des NPA et localités génériques. Leurs IDE,
     téléphone et e-mail restent **vides**. Tout nom hors de la liste est refusé à la revue.
  5. **Compte bancaire** : `bank_name` est obligatoire (`bank_accounts.rs:80`) ; il prend « **Banque Exemple** », jamais un
     établissement réel. IBAN et QR-IBAN : les **exemples de la documentation SIX** (`CH93 0076 2011 6238 5295 7`,
     `CH44 3199 9123 0008 8901 2`), dits comme tels au journal.
  6. **Relevé de la réconciliation** : **saisi à la main** (`bank_statements_manual`), avec des libellés tirés de la liste
     du point 4. Pas de fichier CAMT : ses BIC, noms de contrepartie et références seraient à prouver fictifs un à un.
  7. **Le QR n'est pas décodé** (choix provisoire du 2026-12-05, validation P2, H1 ; **à confirmer par le Project Lead**).
     Le décodage du QR, introduit à la validation P1, était inexécutable (`scan-qr` prend un texte SPC déjà décodé, non un
     PDF) et recyclait la classe « données réelles » pour la troisième fois : par la règle du premier recyclage, on retient
     la variante la plus simple. **La preuve que le contenu du QR est fictif tient par construction** : `QrBillData`
     (l. 503-515) ne porte que des valeurs posées par la recette, le créancier « Démo SA » et « Rue de la Démo » (point 3),
     le débiteur tiré de la liste fermée (point 4), l'IBAN d'exemple SIX (point 5), le montant et la référence de la facture
     créée, le message « numéro de facture ». **Le Dev Agent Record consigne la liste des valeurs saisies** ; la revue
     visuelle de l'image confirme qu'aucune autre donnée n'y apparaît. L'IBAN SIX porte un clearing (00762) d'une banque
     réelle : l'image ne nomme cette banque nulle part, et l'IBAN n'est lisible que dans le QR et le bloc de paiement.
  8. **Pas de flou** (PL12, Project Lead, 2026-12-04) ni masquage : les données sont fictives, non cachées. Recadrage selon
     les règles de la 77-33 (sans menu, bandeau, en-tête ni pied de page), 1600 px et 200 Ko au plus.
  **Les images neuves viennent d'une autre instance que `accueil-graphiques.png` et `bilan.png`** : leurs chiffres ne sont pas liés, ce que la revue visuelle accepte (PL5 : un seul jeu de **données fictives**, non un seul jeu de chiffres).
  **Risque déclaré** : la classe « données réelles » a recyclé **deux fois dans la 77-33**, puis une troisième fois ici (décodage du QR, validation P2). Cette fiche adopte donc
  **d'emblée la variante simple** : champs facultatifs à NULL, relevé saisi à la main, liste fermée de noms ; aucun
  masquage, aucune réutilisation d'un jeu existant.
- **D11 — Gate.** En boucle : `cargo nextest run -E 'binary(textes_coherents)'` et `make -C docs/manual brochure` (par
  `scripts/mem-guard.sh`). La règle de l'epic demande le gate complet à toute story qui change une garde : même réponse
  qu'à la Q4 de la 77-33.

## Acceptance Criteria

1. **Site, accueil** : aucun texte de release ; accroche, captures du jeu de la 77-33 et de D13, fonctionnalités (D2),
   « Install Kesh » (D4), lien vers la brochure (D6, branche de release) ; plus de « multi-tenant » ; paragraphe de
   limites en accord avec le README (D3).
2. **Site, feuille de route** : seulement les fonctionnalités nouvelles du prochain milestone, du suivant et de « Plus
   tard », en « Bientôt », « Ensuite », « Plus tard » (« Soon », « Next », « Later »), sans date, sans numéro de
   milestone, d'epic, d'issue ou de story, sans « Done », sans correction de bug (D9). **La liste tirée des issues a été
   soumise au Project Lead et approuvée avant publication** (engagement public).
3. **Brochure** : plus de section « Feuille de route » ni de liste de releases ; plus de sélecteur de langue promis, de
   « multi-tenant » ni d'encadré « Fiduciaires » (H3) ; une page avec la capture de l'accueil et ses graphiques ; les
   fonctionnalités principales ; le plan comptable si lisible ; « Installer Kesh » (D4) ; `make -C docs/manual brochure`
   vert ; le PDF produit (hors dépôt) relu, pages et poids notés au Dev Agent Record.
4. **Images** : aucune copie ; `facture-qr.png` et `rapprochement.png` produites selon D13 (journal des étapes 1 à 7, liste des valeurs saisies
   au Dev Agent Record, sans flou) ; toutes respectent les bornes de la 77-33 (200 Ko, 1600 px, sans menu, bandeau ni pied de
   page) ; données relevées selon D10.
5. **`CLAUDE.md`** (point 2), `scripts/prepare-release.sh`, `docs/manual/README.md` et `website/README.md` suivent D8,
   sans annotation.
6. **Gardes** : G2, G4, G4-ter, G5, G18 (`MULTI_SOCIETE_TOTAL` recompté, preuve rouge puis verte), G19 (trois noms de
   PDF), G25, G26 vertes ; G30 étendue (D7 : deux formes de citation, un positif par source, témoins), son entrée au
   tableau mise à jour.
7. **Mutations**, chacune rouge puis verte, fichier restauré et *touché* : image citée par le site (`src="img/vitrine/…"`),
   puis par la brochure (`\includegraphics`) absente (G30 a, **une mutation par forme**) ; `v0.24.0 released` remis dans `index.html` (e) ; « Done » ou « Epic 68 » remis dans `roadmap.html` (f) ;
   section « Feuille de route » remise dans la brochure (g) ; lien de brochure du README, puis du site, à une version
   (de tag ou de nom de fichier) différente de `\keshVersion` (G19) ; image retirée de la brochure (`make brochure` rouge : par **`make -B brochure`** ou un `touch` du `.tex`, la règle `%.pdf` ne dépendant pas des images ; `-halt-on-error` fait échouer xelatex sur une image absente ; `make brochure` réécrit `fr/marketing-brochure.pdf`, **suivi par git** : `git checkout -- docs/manual/fr/marketing-brochure.pdf` après chaque essai, pour tenir « aucun PDF commité »).
   Journal dans `kesh-gate-logs/e77/77-32/`.
8. **Exactitude** : chaque fonctionnalité citée se rattache à un chapitre du manuel, cité au Dev Agent Record ; rien
   n'est promis qui ne soit dans `main` ; les promesses sans preuve ont disparu (PL9, AC 11).
9. **Installation** : la page d'accueil et la brochure disent la même chose que le README de la 77-33 et que le manuel
   d'administration, **prérequis et mise en garde compris** (M3).
10. **Gate** : `binary(textes_coherents)` vert, `make -C docs/manual brochure` vert, et le gate que Q4 de la 77-33
    retient. Aucun PDF commité.
11. **Promesses** (PL9, D12) : le tableau couvre **chaque phrase** de `website/index.html`, `website/about.html`,
    `website/roadmap.html` et de la brochure finales (extraction mécanique, nombre au journal) ; chacune porte une preuve
    au code de `main` (ou à un chapitre de manuel réécrit), ou elle a disparu du texte. La revue tire au hasard au moins
    dix lignes du tableau et en relit la preuve ; elle cherche aussi une phrase absente du tableau.
12. **Version de l'image** (PL11) : la page d'accueil et la brochure conseillent de fixer `gcorbaz/kesh:X.Y.Z` plutôt
    que `latest`, en une phrase avec sa raison ; le `docker-compose.yml` n'a pas changé.
13. **Lien de la brochure** (D6) : **posé uniquement dans la branche de release qui régénère la brochure et relève
    `\keshVersion`** (jamais fusionné seul dans `main`, H1) ; le README et la page d'accueil lient la brochure refaite
    sous la forme `releases/download/vX.Y.Z/kesh-brochure-X.Y.Z.pdf`, le site lie les manuels de même ; G19 étendue
    la tient ; le geste `curl -sIL` à 200 d'après
    release est écrit à `CLAUDE.md` (point 4-ter) et au rappel de `prepare-release.sh`, avec le rappel que les PDF se
    joignent à la main (#746).

## Tasks / Subtasks

- [ ] **Tâche 0 — Relevé** : reprendre `origin/release/2026-12-05b` (puis `main` après la v0.24.1) ; refaire les `grep` et
      les numéros de ligne du contexte ; recompter `MULTI_SOCIETE_ASSUME` et `MULTI_SOCIETE_TOTAL` ; extraire les phrases
      (D12) ; relire les réponses aux questions.
- [ ] **Tâche 1 — Gardes d'abord, rouges** (AC 6, 7) : G30 étendue (deux formes, positifs, témoins), G18 recomptée,
      exception de G25, G19 sur les trois noms de PDF.
- [ ] **Tâche 2 — Jeu fictif et images** (AC 4, D13) : instance jetable, NULL des champs d'en-tête avant tout rendu, liste
      fermée, « Banque Exemple », relevé manuel, liste des valeurs saisies consignée (le QR n'est pas décodé, D13 point 7), recadrage sans flou.
- [ ] **Tâche 3 — Site** (AC 1, 2) : `index.html` (D3, D4 ; limites), `about.html` (D12), `roadmap.html` (D9) ;
      `website/README.md`. **La liste de la feuille de route est soumise au Project Lead avant publication.**
- [ ] **Tâche 3 bis — Manuel** : écrire au manuel d'administration, ou noter à la 77-17, toute règle visible que le site ou la
      brochure annonce (`CLAUDE.md` § Qualité du code).
- [ ] **Tâche 4 — Brochure** (AC 3, 8, 9) selon D5 ; `make -C docs/manual brochure` ; relire le PDF.
- [ ] **Tâche 5 — `CLAUDE.md` et sites voisins** (AC 5).
- [ ] **Tâche 6 — Mutations et gate** (AC 7, 10).
- [ ] **Tâche 7 — Lien de la brochure** (AC 13) : dans la branche de release seulement, après régénération de la brochure.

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

- **Q1 — tranchée le 2026-12-05** (validation P1, H1) : le lien vers la brochure entre par la branche de release ; le
  reste peut entrer par PR directe.
- **Q6 — à soumettre au Project Lead** : la liste de la feuille de route (D9) avant publication, et le complément à PL10
  (D9, M6).
- **Q4 — tranchée le 2026-12-04 au soir** (PL10) : la feuille de route suit les milestones, fonctionnalités nouvelles
  seulement (D9).
- **Q5 — tranchée le 2026-12-04 au soir** (PL9) : les promesses sans preuve sortent (D12).

- **Q7 — à soumettre au Project Lead** (L8) : la section « Built with BMAD » de `website/about.html`, qui nomme des modèles d'IA (Opus, Sonnet, Haiku) : la garder, la réduire ou la retirer. Le guide (§ 14) n'y répond pas pour les outils de développement ; en attendant, la section n'est pas touchée et entre au relevé (D12).
- **À signaler sans trancher** : `CLAUDE.md` dit `pain.001.001.03`, la brochure et `kesh-payment` disent `pain.001.001.09`.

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
- 2026-12-05 : validation P1 (Opus) 1/3/6/4, remédiée en un lot : 1 CRITICAL, 3 HIGH, 6 MEDIUM, 4 LOW. C1 : décision D13 (jeu
  fictif, ordre en huit points, QR décodé par `scan-qr`, liste fermée de noms) et PL12 « pas de flou » (Project Lead,
  2026-12-04) ; **risque déclaré au Project Lead : la classe « données réelles » a recyclé deux fois dans la 77-33**, la
  fiche adopte d'emblée la variante simple (champs à NULL, relevé manuel, liste fermée). H1 : lien de la brochure par la
  branche de release seulement (Q1 tranchée). H2 : `about.html` au périmètre et au relevé. H3 : sélecteur de langue promis,
  « multi-tenant » et « Fiduciaires » sortent ; G18 recomptée (25 à 21, valeur fausse, corrigée en 19 à la validation P2). M1 : base `origin/release/2026-12-05b`, images et
  lignes corrigées. M2 : liens des manuels par `releases/download/`, G19 sur trois noms de PDF. M3 : G30 deux formes,
  positifs, témoins, mutations. M4 : relevé mécanique, preuve au code. M5 : milestones sans numéro, liste soumise au
  Project Lead. M6 : limites gardées sur le site, complément à PL10 proposé (non adopté). L1 à L4 appliqués (L2 : G26 ne
  lit pas l'intérieur des images). Phrases trouvées sans preuve par le rapport, à relever à l'étape 0 : conformité Code des
  obligations (démentie par #235 et #98), rapports « dans les 4 langues » (#1426), « Multilingue à 100 % », « Facturation
  client en lot », « Suivi des cotisations membres et dons », « Compatible avec toutes les applications e-banking »,
  chiffres (« 605 lignes documentées », SHA-256 des exports, « 10–100× », « 50–150 Ko », « moins d'une heure », « moins de
  5 minutes »), partenaires, « Pixel-perfect », « multi-tenant » et les phrases d'`about.html`. Axes non exercés par la
  validation : PDF de la brochure aplati, manuel d'administration contre D4, guide de rédaction, Epic 91, aspect des images,
  fixtures CAMT, G4-ter ; la passe suivante les reprend.
- 2026-12-05 : validation P2 (Sonnet) 0/1/3/9, remédiée en un lot ; recyclage (décodage du QR) : variante simple
  provisoire, preuve par construction, à confirmer par le Project Lead (D13 point 7 ; le QR n'est plus décodé, la liste
  des valeurs saisies va au Dev Agent Record). M1 : G18 vaut 19 (6 occurrences), la valeur « 21 » de la P1 était fausse.
  M2 : recette d'extraction et seconde preuve (D12). M3 : prérequis et mise en garde (D4), références de ligne du manuel
  corrigées. L1 à L9 appliqués ; Q7 ouverte (section « Built with BMAD »).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

**Valeurs saisies pour les images D13** (à remplir au développement : société, contacts de la liste fermée, « Banque Exemple », IBAN d'exemple SIX, montant, référence, message ; la revue visuelle confirme qu'aucune autre donnée n'apparaît).

### File List
