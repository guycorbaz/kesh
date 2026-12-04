# Story 77-33 : README — une vitrine lisible, en images (#1507)

Status: drafted

*Fiche rédigée le 2026-12-04 (Opus 5.5), selon `bmad-create-story`, au gabarit des fiches de l'Epic 77, sur les
décisions du Project Lead du 2026-12-04 (section « Décisions du Project Lead »). **Découpée de la 77-32 (vitrine) le
2026-12-04 à 23 h 30, sur décision du Project Lead : le README sort de la vitrine et passe en premier.** La 77-32 garde
la page d'accueil du site, sa feuille de route et la brochure, et dépend de cette story. Clé : **77-33**, le prochain
numéro libre (77-32 est la vitrine) ; l'ordre de passage ne suit pas le numéro. **Branche `story/77-33-readme`, partie
de `origin/main` à `895fa7357`** (la PR #1902 de la 77-0 n'était pas fusionnée). **Aucune migration, aucun code de
production, aucun changement d'API, aucun E2E.** Changent : `README.md`, un jeu d'images, des gardes de texte,
`CLAUDE.md` et le rappel de `scripts/prepare-release.sh`. Aucune compilation ni aucun gate lancé pour écrire la fiche.*

## Motif

« Des utilisateurs potentiels sont probablement en train de lire ces docs […] j'aimerais éviter de plomber Kesh »
(Project Lead, 2026-12-04). Le README est la première page que voit un visiteur du dépôt. Aujourd'hui, il y lit une
quarantaine de puces chargées de numéros d'issue et de version, un démarrage rapide de développeur, puis un tableau de
releases et d'epics. Le Project Lead veut le voir vite.

## Dérogations aux règles de l'epic (décision du Project Lead du 2026-12-04)

- **D18 de l'epic (« aucune story de l'epic ne modifie `CLAUDE.md` »)** : cette story réécrit les règles de `CLAUDE.md`
  qui citent la feuille de route du README (PL5). Exception dite au fichier d'epic.
- **Entrée dans `main`** : à trancher (Q1). Proposition : comme la 77-0, PR directe vers `main`.

## Story

En tant que personne qui découvre Kesh sur GitHub (indépendant, trésorier d'association, petite entreprise), je veux
voir en une minute ce que fait Kesh, à quoi il ressemble et comment l'installer, afin de décider si je l'essaie.

## Contexte relevé (lu au dépôt à `895fa7357`, à relire à l'étape 0)

### README.md (287 lignes)

| Lignes | Partie | Constat |
|---|---|---|
| 1-12 | titre, badges, accroche d'une phrase | à garder |
| 14-25 | table des matières | suit le nouveau plan |
| 27-72 | Fonctionnalités | une quarantaine de puces, jusqu'à 3000 caractères ; 43 liens d'issue dans le fichier ; mentions « (v0.24.0) » ; l. 46 porte `dans les Paramètres` (positif de G2), l. 61 `import lancé depuis l'écran` (positif de G5) |
| 73-80 | Pile technique | à garder, plus bas |
| 81-121 | Démarrage rapide | parcours du **développeur** (Rust, Node, `docker-compose.dev.yml`, `npm run dev`) ; l'image publiée vient en second (« Image Docker (production) ») : l'inverse de PL4 |
| 123-143 | Structure du projet | à garder, raccourcie |
| 144-153 | Documentation | à garder ; reçoit le lien de la brochure |
| 154-177 | Architecture (« Multi-tenant (Story 6.2) », « Recherche full-text (Story 7.4) ») | l. 163 porte `FK vers \`companies.id\``, fragment assumé de G18 |
| 178-215 | Développement, Tests | à garder, raccourcis |
| 216-276 | Feuille de route | tableau des versions et des epics ; l. 218 « Le projet suit… » et la ligne « E19 Comptabilité analytique par projet » sont des exceptions de G25 |
| 277-287 | Contribuer, Licence | à garder |

Aucune image, aucun lien vers la brochure.

### Brochure publiée

Les PDF sont joints aux releases depuis la décision du 2026-12-01 (`CLAUDE.md` point 4-ter) : `gh release view v0.24.0`
liste `kesh-brochure-0.24.0.pdf`, `kesh-manuel-utilisateur-0.24.0.pdf`, `kesh-manuel-administrateur-0.24.0.pdf`.
`docs/manual/README.md` l. 116 dit encore le contraire (« ils ne sont pas joints à la release GitHub ») : corrigé ici.

### Captures existantes (`/home/gcorbaz/devel/kesh-gate-logs/ux-audit/`, hors dépôt)

Index : `ux-audit/index.md`. 368 captures de la v0.24.0, instance jetable (image `gcorbaz/kesh:0.24.0`, base `kesh_ux`),
démo `kesh-seed` complétée par `ux-audit/outil/peupler.sh` (contacts « Atelier Dubois SA », « Boulangerie Rochat
Sàrl », « Claire Martin », « Studio Bianchi » ; IBAN d'exemple `CH9300762011623852957`, `CH4431999123000889012`).
Thème clair, fr-CH, 1440 px, page entière, **avec** le menu latéral, le bandeau « Instance de démonstration — données
fictives » et le pied de page « Kesh v0.24.0 ».

| Capture | Usage | Constat |
|---|---|---|
| `quotidien__home__charge__1440.png` (164 Ko) | accueil et graphiques | réutilisable **recadrée** sur les deux cartes de graphiques ; la carte « Comptes bancaires » montre un « Écart » rouge (défaut relevé par l'audit, `issues/03-p2-ecart-accueil-releve-manuel.md`) : hors cadre |
| `mensuel__reports__charge__1440.png` | rapport (bilan) | réutilisable recadrée sur le bilan |
| `mensuel__reconciliation__charge__1440.png` | rapprochement | **à refaire** : deux lignes « Aucune correspondance », aucune proposition |
| `quotidien__invoices-1__charge__1440.png` | facture | la fiche n'a **pas** de QR-facture : elle est dans le PDF ; **à prendre** depuis le PDF |

La tranche 1 de la réorganisation du menu (Epic 91, 91-1a et 91-1b) change le menu latéral et les pages de Paramètres.
Elle ne touche ni l'accueil, ni le PDF d'une facture, ni le rapprochement, ni les rapports. **Le menu apparaît sur
toutes les captures : il sort du cadre** (D4).

### Installation : ce que dit le manuel d'administration (PL4)

`docs/manual/fr/admin-manual.tex`, non réécrit ici (son chapitre *Installation* relève de la 77-17) :

- **Conforme** : § « Méthode recommandée : Docker Compose » (l. 223-322) — l'image `gcorbaz/kesh`, `docker-compose.yml`
  et `.env.example` téléchargés au tag `v\keshVersion`, le secret et les deux mots de passe MariaDB à remplir,
  `docker compose up -d`, contrôle par `/health`. Synology, Caddy et Traefik sont des variantes du même chemin.
- **Écart E1 — aucune installation sans Docker n'est décrite.** « Logiciels requis » (l. 135-143) pose Docker et
  Compose comme requis. Le seul « hors Docker » est le `cargo run` du développeur (l. 213, 771-772, 1699). Un renvoi
  « installation directe : voir le manuel » renverrait à rien (Q2).
- **Écart E2 — l'image n'est pas épinglée** : le compose du tag `v0.24.0` désigne `gcorbaz/kesh:latest` (l. 245) ;
  installé plus tard, il tire une image plus récente que lui. Signalé (Q2).
- **Écart E3** : « Système d'exploitation » (l. 122-133) dit macOS « officiellement supporté », puis réserve la
  production à Linux. Signalé (77-17).

### Gardes qui lisent le README (`crates/kesh-api/tests/textes_coherents.rs`)

| Garde | Ce qu'elle lit au README | Ce qui casse |
|---|---|---|
| G2 (« Réglages ») | interdit « Réglages » ; **positif** `dans les Paramètres` (l. 46) | le positif, si la puce part |
| G4 | ni Sterchi, ni KMU, ni import fictif | rien |
| G4-ter | forme « NNNN Nom » juste (positif global ≥ 6) | rien, sauf légende fautive |
| G5 | interdit « dossier surveillé » ; **positif** `import lancé depuis l'écran` (l. 61) | le positif |
| G7 | toute référence `#N` est un lien ; **positif** ≥ 1 lien | rouge « lecture à vide » si plus aucune issue n'est citée |
| G18 | fragment assumé `FK vers \`companies.id\`` (l. 163), compté une fois ; `MULTI_SOCIETE_TOTAL = 25` | rouge si la phrase change ou part |
| G19 | URL `raw.githubusercontent.com/guycorbaz/kesh/<réf>` = `v<\keshVersion>` | ne voit pas `releases/download/` |
| G25 | « projet » hors exceptions ; README **> 100 lignes** ; exception périmée = rouge | rouge sur `Le projet suit` et `E19 Comptabilité analytique par projet` ; `Structure du projet` attendu sur 2 lignes |
| G26 | contenu et chemins de tout fichier versionné | un nom d'image ou une légende qui nommerait un tiers |

Aucun autre test ne lit le README (`grep -rlnE 'README\.md' crates frontend/src frontend/tests scripts .github`).

### Sites qui citent la feuille de route du README (hors `_bmad-output/`, `CHANGELOG.md`)

| Site | Sort |
|---|---|
| `CLAUDE.md` l. 345 : « `README.md` et `CLAUDE.md` peuvent nommer les epics » | reformulé (D8) |
| `CLAUDE.md` l. 350 : « À chaque commit : la Feuille de route de `README.md` reflète l'état du projet… » | disparaît (D8) |
| `CLAUDE.md` l. 355, point 1 : « `README.md` — feuille de route et « Fonctionnalités » » | reformulé (D8) |
| `CLAUDE.md` l. 358-359, point 4-bis | s'étend au lien de la brochure (D8) |
| `scripts/prepare-release.sh` l. 18-20 et l. 350 | rappel remplacé (D8) |
| `docs/manual/README.md` l. 116 et 121 | corrigés (D8) |
| `textes_coherents.rs` l. 688, commentaire de G5 | mis à jour avec le positif |
| `CLAUDE.md` l. 356 (point 2, site), `docs/manual/README.md` l. 108 (brochure), `website/README.md` l. 18 | **à la 77-32** |
| `docs/guide-developpeur.md` l. 139 (« une feuille de route par release ») | parle du kanban fermé, non du README : hors périmètre |

## Décisions du Project Lead (2026-12-04)

- **PL1 — Le README sort de la vitrine** et devient une story à part, qui passe en premier (23 h 30).
- **PL2 — Plan** : une ouverture courte et la capture de l'accueil avec ses graphiques ; les fonctionnalités
  principales, concises et groupées par usage ; deux ou trois autres captures (facture avec QR, rapprochement,
  rapport) ; l'installation ; un lien vers la brochure ; les sections techniques gardées, raccourcies et placées plus
  bas ; **la feuille de route retirée** (elle existe ailleurs : releases GitHub, `CHANGELOG.md`, site). Un texte
  agréable à lire, qui donne envie.
- **PL3 — Lien vers la brochure actuelle** (celle de la v0.24.0), à rebasculer plus tard vers la brochure réécrite par
  la 77-32.
- **PL4 — Installation** : Docker d'abord, comme la manière la plus simple (`docker compose` avec l'image publiée
  `gcorbaz/kesh`), quelques étapes, renvoi au manuel d'administration. L'installation directe sur un serveur, sans
  Docker, en second plan, avec un simple renvoi au manuel d'administration. Le manuel se vérifie sur ce point ; ses
  écarts se relèvent sans le réécrire.
- **PL5 — Captures** : uniquement des données de démonstration, jamais de données réelles ; réutiliser celles de
  `kesh-gate-logs/ux-audit/captures/` ou les refaire dans les mêmes conditions ; images légères ; **un seul jeu**, rangé
  dans le dépôt, qui servira aussi au site et à la brochure ; des écrans que la tranche 1 du menu ne touche pas. La
  revue vérifie qu'aucune donnée réelle n'apparaît.
- **PL6 — `CLAUDE.md`** : la règle sur la feuille de route du README se réécrit, sans annotation ; les autres sites qui
  la citent se relèvent.
- **PL7 — Gardes** : toutes celles qui lisent le README s'adaptent ; la fiche dit comment.

## Décisions de la fiche (à confirmer par la validation)

- **D1 — Périmètre.** `README.md` ; `website/img/vitrine/` (les images) ; `crates/kesh-api/tests/textes_coherents.rs` ;
  `CLAUDE.md` (D8) ; `scripts/prepare-release.sh` (texte de l'en-tête et du rappel) ; `docs/manual/README.md` (l. 116,
  121). **Ni** le site, **ni** la brochure, **ni** les manuels (77-32 et 77-17).
- **D2 — Plan du README**, dans l'ordre :
  1. titre, badges, **ouverture** de deux ou trois phrases : ce qu'est Kesh, pour qui, et ce qui le distingue (suisse,
     gratuit, chez vous) ;
  2. `accueil-graphiques.png`, légendée ;
  3. **« Ce que fait Kesh »**, groupé par usage, trois à cinq groupes de deux à quatre puces d'une ligne (25 mots au
     plus) : *Facturer* (factures avec QR-facture, rappels, avoirs, envoi par e-mail) ; *Payer ses fournisseurs*
     (factures fournisseurs, fichier de paiement pain.001) ; *Suivre la banque* (import CAMT.053 et CSV, rapprochement
     proposé, jamais imposé) ; *Tenir les comptes* (partie double, plan comptable suisse, TVA, comptes analytiques,
     rapports) ; *Garder la main* (auto-hébergé, quatre langues, export complet, sauvegarde, API et serveur MCP en
     lecture). Ni numéro d'issue, ni version, ni refus : les règles restent au manuel ;
  4. **« En images »** : `facture-qr.png`, `rapprochement.png`, `bilan.png`, légendées ;
  5. **« Installer Kesh »** (D5) ;
  6. **« Documentation »** : manuel utilisateur, manuel d'administration, **brochure** (D6), guide de l'API ;
  7. plus bas, raccourcies : Pile technique, Développement (qui reçoit l'ancien démarrage rapide du développeur, avec
     `docker-compose.dev.yml` et `npm run dev`), Tests, Structure du projet, Architecture, Contribuer, Licence.
  La table des matières suit. **Le README garde plus de 100 lignes** (G25 « lu à vide ») : ne pas vider les parties
  techniques pour raccourcir. **La partie Architecture garde la phrase `FK vers \`companies.id\`` mot pour mot**, ou
  G18 change avec elle (D7).
- **D3 — Ton.** Le guide de rédaction (`docs/manual/guide-de-redaction.md`) sert de référence : 25 mots par phrase au
  plus, voix active, un terme par notion (glossaire de l'annexe du manuel utilisateur), aucun nom de tiers (§ 14,
  G26), ni numéro d'issue ni version dans le texte (§ 13). Le README parle à « vous ». Ni superlatif invérifiable ni
  promesse : chaque puce se rattache à un chapitre du manuel (AC 7) ; la conformité légale relève du comptable
  (`CLAUDE.md` § *Priorités des défauts*) : écrire « QR-facture selon la norme SIX 2.2 », non « conforme au droit ».
- **D4 — Les images.** Un seul jeu, dans **`website/img/vitrine/`** : GitHub Pages ne publie que `website/`
  (`deploy-pages.yml`, `path: ./website`), et un jeu rangé ailleurs ne servirait pas au site. Le README les cite en
  chemin relatif `website/img/vitrine/<nom>.png` ; la 77-32 les reprendra pour le site (`img/vitrine/…`) et la brochure
  (`../../../website/img/vitrine/…`). PNG, **1600 pixels de large et 200 Ko au plus** chacun (D20 de l'epic),
  métadonnées retirées (`magick … -strip`, `-colors 256` si le poids l'exige ; `pngquant` et `optipng` ne sont pas sur
  la station).

  | Fichier | Contenu | Source |
  |---|---|---|
  | `accueil-graphiques.png` | les cartes « Revenus et dépenses par mois » et « Principaux postes de charges » | recadrage de `quotidien__home__charge__1440.png` |
  | `facture-qr.png` | le PDF d'une facture de la démo : en-tête et section de paiement QR | **à prendre** : PDF téléchargé depuis une facture validée de la démo, `pdftoppm -r 150`, recadré |
  | `rapprochement.png` | l'écran *Réconciliation* avec au moins une proposition et son score | **à refaire** |
  | `bilan.png` | le bilan (actifs, passifs, capitaux propres) | recadrage de `mensuel__reports__charge__1440.png` |

  **Conditions de prise** : instance jetable de l'audit (`ux-audit/outil/`), image de la dernière version publiée, démo
  `kesh-seed` complétée par `peupler.sh`, thème clair, fr-CH ; jamais une installation réelle, ni `~/kesh/`, ni les API
  de production. **Le cadre exclut** le menu latéral, le bandeau de démonstration, l'en-tête (nom d'utilisateur) et le
  pied de page (version). Pour le rapprochement, importer d'abord un relevé de démonstration dont un montant concorde
  avec une facture ouverte de la démo (relevés versionnés de `scripts/fixtures/recette/`, à vérifier à l'étape 0). La
  recette de prise (commandes, fichier importé, date) va au Dev Agent Record, pour la régénération suivante (D21 de
  l'epic). La 77-1b posera plus tard l'outil officiel de capture : cette story ne l'anticipe pas.
- **D5 — « Installer Kesh »** (PL4), en quelques lignes :
  1. « La manière la plus simple d'installer Kesh est Docker : `docker compose` avec l'image publiée `gcorbaz/kesh`. »
  2. Les étapes du manuel d'administration, en bref : télécharger `docker-compose.yml` et `.env.example` au tag de la
     dernière version (URL `raw.githubusercontent.com/guycorbaz/kesh/v<version>/…`, tenues par G19) ; remplir le
     secret et les deux mots de passe ; `docker compose up -d` ; ouvrir Kesh et créer l'administrateur à `/setup`.
  3. Un renvoi au manuel d'administration pour le détail (reverse proxy, Synology, sauvegardes, mise à jour).
  4. Une phrase, en second plan, sur l'installation sans Docker : **sa formulation dépend de Q2** (E1).
- **D6 — Le lien vers la brochure** (PL3) désigne le PDF joint à la release :
  `https://github.com/guycorbaz/kesh/releases/download/v0.24.0/kesh-brochure-0.24.0.pdf`. **G19 s'étend à cette forme** :
  la version du tag et celle du nom de fichier égalent `\keshVersion`. Au bump de la release suivante (point 4-bis), la
  garde rougit tant que le lien n'a pas suivi : **la rebascule vers la brochure réécrite par la 77-32 se fait d'elle-même
  à la release qui la porte.** Alternatives écartées : le PDF du dépôt par `raw.githubusercontent.com` (tenu par G19,
  mais téléchargé sans version dans le nom) ; `releases/latest` (sans entretien, un clic de plus, aucune garde). Q3.
- **D7 — Gardes** (PL7) :
  - **G2** : le négatif « Réglages » reste ; le positif `dans les Paramètres` devient un positif de lecture qui ne dépend
    d'aucune puce de vitrine (le README contient `## Ce que fait Kesh`) ; le commentaire le dit.
  - **G4**, **G4-ter** : inchangées ; la revue lit les légendes.
  - **G5** : le négatif reste ; même positif de lecture ; le commentaire de la l. 688 suit.
  - **G7** : la règle reste (toute référence `#N` est un lien) ; le positif « ≥ 1 lien » devient le même positif de
    lecture, puisque le README ne cite plus d'issue. Une référence nue reste rouge.
  - **G18** : le fragment `FK vers \`companies.id\`` reste ; s'il change, `MULTI_SOCIETE_ASSUME` et `MULTI_SOCIETE_TOTAL`
    changent dans le même commit, avec la preuve rouge puis verte. Aucun texte neuf ne dit « multi-société » ni
    « multi-tenant ».
  - **G19** : étendue à la forme de D6 (Markdown et attribut `href`, pour que la 77-32 l'emploie au site) ; positif : au
    moins une URL `releases/download/` lue au README.
  - **G25** : les exceptions `Le projet suit` et `E19 Comptabilité analytique par projet` sortent ; `Structure du projet`
    reprend son nombre réel de lignes ; README > 100 lignes ; aucun « projet » neuf au sens de l'axe analytique.
  - **G26** : noms d'images et légendes sans nom de tiers.
  - **G30 (neuve, « la vitrine »)** : (a) chaque image citée par le README existe dans `website/img/vitrine/` ; (b)
    chaque image du dossier est citée au moins une fois (par le README ; la 77-32 élargit la lecture au site et à la
    brochure) ; (c) chaque image pèse 200 Ko au plus et mesure 1600 pixels de large au plus (largeur lue dans l'en-tête
    PNG, sans dépendance neuve) ; (d) le README n'a plus de section « Feuille de route ». G28 est réservé à la 77-1b,
    G29 à la 77-0 ; si la 77-0 entre d'abord, vérifier que G30 n'entre pas dans le champ de G29 (f) (elle ne nomme pas
    de chemin de manuel).
- **D8 — `CLAUDE.md` et sites voisins** (PL6), réécrits sans annotation :
  - § *Documentation à synchroniser*, premier point : « Les documents pour l'utilisateur et l'intégrateur (manuels,
    guide de l'API, CHANGELOG, notes de version, README, site) ne nomment que des numéros de release, jamais un epic ;
    `CLAUDE.md` peut nommer les epics, chacun avec le lien de sa release. » ;
  - le point « À chaque commit : la « Feuille de route » de `README.md`… » **disparaît** ;
  - point 1 de l'audit : « `README.md` — « Ce que fait Kesh », les captures de `website/img/vitrine/` (données de
    démonstration seulement, reprises quand un écran montré change) et le lien vers la brochure » ;
  - point 4-bis : « … et le lien du README vers la brochure (`releases/download/vX.Y.Z/kesh-brochure-X.Y.Z.pdf`) porte la
    même version (G19) » ;
  - le point 2 (site) reste tel quel : la 77-32 le réécrit.
  `scripts/prepare-release.sh` : l'en-tête (l. 18-20) et le rappel (l. 350) deviennent « Vérifier que le lien de la
  brochure du README suit vX (G19 le contrôle) ». `docs/manual/README.md` : l. 116 dit que les PDF sont joints à la
  release, nommés avec la version (point 4-ter) ; l. 121 « Le `README.md` du repo (fonctionnalités, lien de la
  brochure) ».
- **D9 — Aucune donnée réelle** (PL5). La revue ouvre chaque image à pleine taille et liste chaque nom, IBAN, montant
  et adresse visibles, avec leur source (`kesh-seed`, `peupler.sh`, relevé de `scripts/fixtures/recette/`). Une valeur
  sans source fictive arrête la story.
- **D10 — Gate.** En boucle : `cargo nextest run -E 'binary(textes_coherents)'` (par `scripts/mem-guard.sh`). La règle de
  l'epic demande le gate complet à toute story qui change une garde : Q4.

## Acceptance Criteria

1. Le README suit le plan de D2 : ouverture courte, capture de l'accueil, « Ce que fait Kesh » groupé par usage (puces
   d'une ligne, 25 mots au plus, sans numéro d'issue ni de version), trois captures légendées, « Installer Kesh »,
   « Documentation » avec la brochure, puis les parties techniques raccourcies ; plus de « Feuille de route », ni dans le
   texte ni dans la table des matières ; plus de 100 lignes.
2. « Installer Kesh » suit D5 : Docker d'abord, étapes conformes au manuel d'administration (§ « Méthode recommandée :
   Docker Compose »), renvoi au manuel, installation sans Docker en second plan selon Q2. Les écarts E1 à E3 sont au Dev
   Agent Record et, si le Project Lead le retient, en issue.
3. Le lien de la brochure suit D6 et ouvre le PDF de la v0.24.0 (vérifié par `curl -sIL`, code 200).
4. Quatre images dans `website/img/vitrine/`, chacune ≤ 200 Ko et ≤ 1600 px de large, sans menu, bandeau, en-tête ni
   pied de page ; recette de prise au Dev Agent Record.
5. La liste de D9 est au Dev Agent Record ; aucune valeur sans source fictive.
6. `CLAUDE.md`, `scripts/prepare-release.sh` et `docs/manual/README.md` suivent D8, sans annotation ;
   `grep -niE 'feuille de route' CLAUDE.md` ne rend plus rien qui vise le README.
7. Chaque puce de « Ce que fait Kesh » cite, au Dev Agent Record, le chapitre du manuel qui la décrit.
8. Gardes G2, G4, G4-ter, G5, G7, G18, G19, G25, G26 vertes dans leur forme de D7 ; G30 neuve, avec son entrée au
   tableau en tête de `textes_coherents.rs`.
9. Mutations, chacune rouge puis verte, fichier restauré et *touché* : image citée absente (G30 a) ; image non citée
   (b) ; image de 201 Ko ou de 1601 px (c) ; `## Feuille de route` remis (d) ; lien de brochure à une autre version que
   `\keshVersion` (G19) ; `#123` nu au README (G7) ; README réduit à 100 lignes (G25). Journal dans
   `kesh-gate-logs/e77/77-33/`.
10. Gate : `binary(textes_coherents)` vert, et celui que Q4 retient.

## Tasks / Subtasks

- [ ] **Tâche 0 — Relevé** (AC 6, 8) : refaire les `grep` du contexte sur la base du moment ; relire les réponses à
      Q1 à Q4.
- [ ] **Tâche 1 — Gardes d'abord, rouges** (AC 8, 9) : G30 et ses témoins ; G19 étendue ; positifs de G2, G5, G7 ;
      exceptions de G25.
- [ ] **Tâche 2 — Images** (AC 4, 5) : instance jetable, recadrages, `facture-qr.png` et `rapprochement.png`,
      compression, mesures, relevé des données.
- [ ] **Tâche 3 — README** (AC 1, 2, 3, 7).
- [ ] **Tâche 4 — `CLAUDE.md` et sites voisins** (AC 6).
- [ ] **Tâche 5 — Mutations et gate** (AC 9, 10).

## Dev Notes

- **Le README se lit sur GitHub** : les images en chemin relatif s'affichent sur la page du dépôt et sur la page d'une
  branche. Une largeur d'affichage peut se fixer par `<img src="…" width="…">` si la taille native déborde.
- **Le lien de la brochure entre le tag et l'envoi du PDF** à la release pointe un fichier absent quelques minutes.
  Angle mort assumé.
- **La rebascule de PL3** n'est pas un geste à part : au bump de `\keshVersion`, G19 impose la nouvelle version au lien.
  Si la 77-32 sort dans une release, le lien désigne sa brochure.
- **Recoupements** : la 77-0 (`textes_coherents.rs`, PR #1902) — le second arrivé résout ; la 77-32 (vitrine) reprend
  le jeu d'images, G30 et G19 de cette story ; l'Epic 91 — aucun fichier commun, les captures évitent le menu.

### Project Structure Notes

- Modules de production touchés : **aucun**. Fichiers : `README.md`, `website/img/vitrine/*.png`,
  `crates/kesh-api/tests/textes_coherents.rs`, `CLAUDE.md`, `scripts/prepare-release.sh` (texte),
  `docs/manual/README.md`.
- **Passes de validation et de revue** : le prompt **nomme le manuel** (`CLAUDE.md` § *Le prompt d'une passe doit
  NOMMER le manuel*) : le manuel d'administration, PDF compris (`pdftotext admin-manual.pdf - | tr '\n' ' ' | tr -s ' '`),
  contre D5 ; les manuels contre chaque puce (AC 7). Il cite le guide de rédaction. Axes obligatoires : données
  fictives (D9, chaque image ouverte), exactitude des promesses, gardes et mutations, sites de la feuille de route
  (`grep` refait), installation (PL4), ton (D3). Il interdit `scripts/prepare-release.sh` et toute commande `gh` qui
  écrit.

### References

- [Source : `CLAUDE.md` § *Documentation à synchroniser* (points 1, 4-bis, 4-ter)]
- [Source : `crates/kesh-api/tests/textes_coherents.rs` — G2 (l. 159), G4 (l. 194), G4-ter (l. 606), G5 (l. 663),
  G7 (l. 731), G18 (l. 1427-1690), G19 (l. 1836), G25 (l. 2749-3290), G26 (l. 3377)]
- [Source : `docs/manual/guide-de-redaction.md` §§ 2, 13, 14, 15]
- [Source : `docs/manual/fr/admin-manual.tex` § Prérequis système (l. 120-145), § Installation (l. 221-322)]
- [Source : `kesh-gate-logs/ux-audit/index.md`, `ux-audit/outil/`]
- [Source : fiche 77-32 (vitrine), branche `story/77-32-vitrine`]

## Questions pour le Project Lead

- **Q1 — Entrée dans `main`** : PR directe vers `main`, comme la 77-0, à la prochaine release ? (recommandé)
- **Q2 — Installation sans Docker (E1)** : le manuel ne la décrit pas. (a) le README dit seulement que Docker est la
  voie documentée ; (b) il la dit « possible, non documentée à ce jour » ; (c) une issue l'écrit au manuel, puis le
  README y renvoie. Recommandation : (a) ou (b) maintenant, (c) en issue. E2 (image `latest` sous un compose daté) et
  E3 (macOS) : issue, ou 77-17 ?
- **Q3 — Lien de la brochure** : PDF de la release, avec version, tenu par G19 (D6, recommandé), ou `releases/latest` ?
- **Q4 — Gate** : la règle de l'epic exige le gate complet d'une story qui change une garde. Gate ciblé dans la boucle
  et un `gate-ci.sh` à la clôture (recommandé), ou exemption comme la 77-0 Q2 ?

## Notes de version

« Le README présente Kesh en images : ce qu'il fait, à quoi il ressemble, comment l'installer avec Docker. »

## Change Log

- 2026-12-04 : fiche rédigée (Opus 5.5), découpée de la 77-32 sur décision du Project Lead (23 h 30). Validation à
  lancer (P1 Opus, puis modèles alternés ; le prompt nomme le manuel d'administration).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
