# Story 77-33 : README — une vitrine lisible, en images (#1507)

Status: drafted

*Fiche rédigée le 2026-12-04 (Opus 5.5), selon `bmad-create-story`, au gabarit des fiches de l'Epic 77, sur les
décisions du Project Lead du 2026-12-04 (section « Décisions du Project Lead »). **Découpée de la 77-32 (vitrine) le
2026-12-04 à 23 h 30, sur décision du Project Lead : le README sort de la vitrine et passe en premier.** La 77-32 garde
la page d'accueil du site, sa feuille de route et la brochure, et dépend de cette story. Clé : **77-33**, le prochain
numéro libre (77-32 est la vitrine) ; l'ordre de passage ne suit pas le numéro. **Branche `story/77-33-readme`, partie
de `origin/main` à `895fa7357`** (la PR #1902 de la 77-0 n'était pas fusionnée). **Aucune migration, aucun code de
production, aucun changement d'API, aucun E2E.** Changent : `README.md`, un jeu d'images, des gardes de texte,
`CLAUDE.md`, le rappel de `scripts/prepare-release.sh`, deux renvois de `docs/guide-developpeur.md`. Aucune compilation ni aucun gate lancé pour écrire la fiche.*

## Motif

« Des utilisateurs potentiels sont probablement en train de lire ces docs […] j'aimerais éviter de plomber Kesh »
(Project Lead, 2026-12-04). Le README est la première page que voit un visiteur du dépôt. Aujourd'hui, il y lit une
quarantaine de puces chargées de numéros d'issue et de version, un démarrage rapide de développeur, puis un tableau de
releases et d'epics. Le Project Lead veut le voir vite.

## Dérogations aux règles de l'epic (décision du Project Lead du 2026-12-04)

- **D18 de l'epic (« aucune story de l'epic ne modifie `CLAUDE.md` »)** : cette story réécrit les règles de `CLAUDE.md`
  qui citent la feuille de route du README (PL5). Exception dite au fichier d'epic.
- **Entrée dans `main`** : PR directe vers `main`, comme la 77-0, la story pouvant partir dans la v0.24.1 (PL10, choix
  provisoire à confirmer par Guy, Q1).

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
| 144-153 | Documentation | à garder ; ne reçoit pas le lien de la brochure (PL11) |
| 154-177 | Architecture (« Multi-tenant (Story 6.2) », « Recherche full-text (Story 7.4) ») | l. 163 porte `FK vers \`companies.id\``, fragment assumé de G18 |
| 178-215 | Développement, Tests | à garder, raccourcis |
| 216-276 | Feuille de route | tableau des versions et des epics ; l. 218 « Le projet suit… » et la ligne « E19 Comptabilité analytique par projet » sont des exceptions de G25 |
| 277-287 | Contribuer, Licence | à garder |

Aucune image, aucun lien vers la brochure.

### Brochure publiée

Les PDF sont joints aux releases depuis la décision du 2026-12-01 (`CLAUDE.md` point 4-ter) : `gh release view v0.24.0`
liste `kesh-brochure-0.24.0.pdf`, `kesh-manuel-utilisateur-0.24.0.pdf`, `kesh-manuel-administrateur-0.24.0.pdf`.
`docs/manual/README.md` l. 116 dit encore le contraire (« ils ne sont pas joints à la release GitHub ») : corrigé ici.
Ils sont joints **à la main** : `release.yml` n'attache aucun fichier (#746). Le README ne lie pas la brochure
(PL11).

### Captures existantes (`kesh-gate-logs/ux-audit/`, hors dépôt)

Index : `ux-audit/index.md`. 368 captures de la v0.24.0, instance jetable (image `gcorbaz/kesh:0.24.0`, base `kesh_ux`),
démo `kesh-seed` complétée par `ux-audit/outil/peupler.sh` (contacts « Atelier Dubois SA », « Boulangerie Rochat
Sàrl », « Claire Martin », « Studio Bianchi » ; IBAN d'exemple `CH9300762011623852957`, `CH4431999123000889012`).
**Deux valeurs de ces sources ne sont pas inventées** (H1) : `peupler.sh` l. 48 crée le fournisseur « Swisscom
Services SA », à l'adresse d'une entreprise réelle, avec deux factures (SC-5520, SC-5521) ; `kesh-seed`
(`crates/kesh-seed/src/lib.rs` l. 254) pose l'IDE `CHE109322551`, imprimé dans le bloc émetteur du PDF d'une facture
(donc sur `facture-qr.png`), dont le titulaire n'est pas vérifié. D4 et D9 les traitent.
Thème clair, fr-CH, 1440 px, page entière, **avec** le menu latéral, le bandeau « Instance de démonstration — données
fictives » et le pied de page « Kesh v0.24.0 ».

| Capture | Usage | Constat |
|---|---|---|
| `quotidien__home__charge__1440.png` (164 Ko) | accueil et graphiques | **à reprendre** (M7) : telle quelle, elle montre une barre « Revenus » négative en décembre (environ −2'400, l'avoir de I5), cinq mois vides, un seul poste à 95,7 % et une ligne « 6940 Différences d'arrondi 0.02 ». La carte « Comptes bancaires » montre un « Écart » rouge (défaut relevé par l'audit, `issues/03-p2-ecart-accueil-releve-manuel.md`) : hors cadre |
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
  « installation directe : voir le manuel » renverrait à rien. Pourtant l'installation depuis les sources est possible :
  le binaire sert `frontend/build` par `static_dir` (`lib.rs` l. 290-303, `Dockerfile` l. 49-50). Q2 (b), issue (c).
- **Constat E2 — l'image n'est pas épinglée** : le compose du tag `v0.24.0` désigne `gcorbaz/kesh:latest` (l. 245).
  **Décision de Guy (PL9) : il reste ainsi** ; le README conseille de fixer la version (D5).
- **Écart E3** : « Système d'exploitation » (l. 122-133) dit macOS « officiellement supporté », puis réserve la
  production à Linux. **Fait l'objet d'une issue** (PL10).

### Gardes qui lisent le README (`crates/kesh-api/tests/textes_coherents.rs`)

| Garde | Ce qu'elle lit au README | Ce qui casse |
|---|---|---|
| G2 (« Réglages ») | interdit « Réglages » ; **positif** `dans les Paramètres` (l. 46) | le positif, si la puce part |
| G4 | ni Sterchi, ni KMU, ni import fictif | rien |
| G4-ter | forme « NNNN Nom » juste (positif global ≥ 6) | rien, sauf légende fautive |
| G5 | interdit « dossier surveillé » ; **positif** `import lancé depuis l'écran` (l. 61) | le positif |
| G7 | toute référence `#N` est un lien ; **positif** ≥ 1 lien | rouge « lecture à vide » si plus aucune issue n'est citée |
| G18 | fragment assumé `FK vers \`companies.id\`` (l. 163), compté une fois ; `MULTI_SOCIETE_TOTAL = 25` | rouge si la phrase change ou part |
| G19 | URL `raw.githubusercontent.com/guycorbaz/kesh/<réf>` = `v<\keshVersion>` | ne voit pas `releases/download/` (hors périmètre ici : PL11) |
| G25 | « projet » hors exceptions (elle compare des **mots**, non des sens) ; README **> 100 lignes** ; exception périmée = rouge | rouge sur `Le projet suit` et `E19 Comptabilité analytique par projet` ; `Structure du projet` attendu sur 2 lignes ; tout « projet » neuf rougit (« projet open source » aussi) |
| G26 | contenu et chemins de tout fichier versionné | un nom d'image ou une légende qui nommerait un tiers |

Aucun autre test ne **lit** le README (`grep -rlnE 'README\.md' crates frontend/src frontend/tests scripts .github` ne
rend en plus que `frontend/src/lib/shared/i18n-harvest.test.ts` l. 37, une sonde qui garde `README.md` **hors** de son
périmètre, sans effet ici).

### Sites qui citent la feuille de route du README (hors `_bmad-output/`, `CHANGELOG.md`)

| Site | Sort |
|---|---|
| `CLAUDE.md` l. 349 : « `README.md` et `CLAUDE.md` peuvent nommer les epics » | reformulé (D8) |
| `docs/guide-developpeur.md` l. 42 (« le démarrage rapide ») et l. 68 (« `README.md` § *Démarrage rapide* », qui lui prête déjà un `cargo run -p kesh-api` que la section n'a pas) | la section est fondue dans « Développement » : renvois corrigés (D8) |
| `CLAUDE.md` l. 350 : « À chaque commit : la Feuille de route de `README.md` reflète l'état du projet… » | disparaît (D8) |
| `CLAUDE.md` l. 355, point 1 : « `README.md` — feuille de route et « Fonctionnalités » » | reformulé (D8) |
| `CLAUDE.md` l. 358-359, point 4-bis | inchangé ici : le lien de la brochure vient avec la 77-32 (PL11) |
| `scripts/prepare-release.sh` l. 18-20 et l. 350 | rappel remplacé (D8) |
| `docs/manual/README.md` l. 116 et 121 | corrigés (D8) ; l. 116 dit que les PDF sont joints **à la main** (`release.yml` n'attache aucun fichier, #746) |
| `textes_coherents.rs` l. 688, commentaire de G5 | mis à jour avec le positif |
| `CLAUDE.md` l. 356 (point 2, site), `docs/manual/README.md` l. 108 (brochure), `website/README.md` l. 18 | **à la 77-32** |
| `docs/guide-developpeur.md` l. 139 (« une feuille de route par release ») | parle du kanban fermé, non du README : hors périmètre |

## Décisions du Project Lead (2026-12-04)

- **PL1 — Le README sort de la vitrine** et devient une story à part, qui passe en premier (23 h 30).
- **PL2 — Plan** : une ouverture courte et la capture de l'accueil avec ses graphiques ; les fonctionnalités
  principales, concises et groupées par usage ; deux ou trois autres captures (facture avec QR, rapprochement,
  rapport) ; l'installation ; un lien vers la brochure (reporté à la 77-32, PL11) ; les sections techniques gardées, raccourcies et placées plus
  bas ; **la feuille de route retirée** (elle existe ailleurs : releases GitHub, `CHANGELOG.md`, site). Un texte
  agréable à lire, qui donne envie.
- **PL3 — Lien vers la brochure actuelle** (celle de la v0.24.0), à rebasculer plus tard vers la brochure réécrite par
  la 77-32. *Remplacée par PL11 (2026-12-04 au soir) : le README ne lie pas encore la brochure.*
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

### Décisions du Project Lead du 2026-12-04 au soir (validation P1)

- **PL8 — Retirer toute promesse qui n'existe pas**, car « c'est dangereux ». Le README ne promet rien que le code de
  `main` ne prouve. Chaque phrase du README a sa preuve, au code ou au manuel (AC 7, D9).
- **PL9 — `docker-compose.yml` reste sur `latest`** (E2 est retiré). La partie *Installer Kesh* conseille de **fixer la
  version de l'image** (`gcorbaz/kesh:X.Y.Z`) plutôt que `latest`, en une phrase qui en donne la raison : choisir le
  moment des mises à jour, et faire sa sauvegarde avant (D5).
- **PL10 — Choix provisoires de l'orchestrateur, à confirmer par Guy au matin** :
  Q1 : PR directe vers `main`, la story pouvant partir dans la v0.24.1 ;
  Q2 : formulation (b), « possible depuis les sources, pas encore documentée », avec une issue (c) pour l'écrire au
  manuel ; E3 (macOS) fait l'objet d'une issue ;
  Q3 : lien versionné, tenu par G19 (il passe à la 77-32, PL11) ;
  Q4 : gate complet Rust à la clôture, pas d'E2E.
- **PL11 — Le README ne lie pas encore la brochure** (tranché par l'orchestrateur en application de PL8). La brochure de
  la v0.24.0 porte des promesses fausses (« partenaire Kesh certifié via notre annuaire en ligne », « fiduciaire gérant
  plusieurs dossiers ») et la liste des releases que PL2 retire du README. **Le lien vers la brochure passe à la 77-32**,
  qui la refait sans ces promesses ; **l'extension de G19 à `releases/download/` passe avec lui** (D6, D7).
- **PL12 — Aucune donnée réelle dans les images (H1).** « Source fictive » veut dire une valeur **inventée**, non une
  valeur qui vient d'un script (D9).

## Décisions de la fiche (à confirmer par la validation)

- **D1 — Périmètre.** `README.md` ; `website/img/vitrine/` (les images) ; `crates/kesh-api/tests/textes_coherents.rs` ;
  `CLAUDE.md` (D8) ; `scripts/prepare-release.sh` (texte de l'en-tête et du rappel) ; `docs/manual/README.md` (l. 116,
  121) ; `docs/guide-developpeur.md` (l. 42 et 68). **Ni** le site, **ni** la brochure (que le README ne lie pas, PL11),
  **ni** les manuels (77-32 et 77-17).
- **D2 — Plan du README**, dans l'ordre :
  1. titre, badges, **ouverture** de deux ou trois phrases : ce qu'est Kesh, pour qui, et ce qui le distingue (suisse,
     gratuit, chez vous) ;
  2. `accueil-graphiques.png`, légendée ;
  3. **« Ce que fait Kesh »**, groupé par usage, trois à six groupes de deux à quatre puces d'une ligne (25 mots au
     plus) : *Facturer* (factures avec QR-facture, rappels, avoirs, envoi par e-mail) ; *Payer ses fournisseurs*
     (factures fournisseurs, fichier de paiement pain.001) ; *Suivre la banque* (import CAMT.053 et CSV, rapprochement
     proposé, jamais imposé, lettrage et postes ouverts) ; *Tenir les comptes* (partie double, plan comptable suisse,
     TVA, comptes analytiques, rapports, multi-devises, clôture d'exercice et report à nouveau, documents à traiter :
     chaque fonction n'entre que si le code de `main` la prouve) ; *Garder la main* (auto-hébergé, export complet,
     sauvegarde, API à clés en lecture, ou en lecture et écriture, et serveur MCP qui lit les livres, sans rien écrire
     dans les livres). **Langues** : « interface en quatre langues, une langue par installation » ; les manuels sont en
     français ; **le sélecteur de langue n'est pas promis** (#710 est ouverte). Ni numéro d'issue, ni version, ni
     refus : les règles restent au manuel. **Aucune promesse** (PL8) : une phrase sans preuve (AC 7) sort ;
  4. **« En images »** : `facture-qr.png`, `rapprochement.png`, `bilan.png`, légendées ;
  5. **« Installer Kesh »** (D5) ;
  6. **« Documentation »** : manuel utilisateur, manuel d'administration, guide de l'API, liés dans le dépôt, comme
     aujourd'hui. **Pas de lien vers la brochure** (D6, PL11) ;
  7. plus bas, raccourcies : Pile technique, Développement (qui reçoit l'ancien démarrage rapide du développeur, avec
     `cargo run -p kesh-api`, `docker-compose.dev.yml` et `npm run dev`), Tests, Structure du projet (**sans**
     `charts/`, qui n'existe pas, et **avec** `scripts/` et `website/` ; on raccourcit en ne citant que ce qui existe,
     lu à l'étape 0), « Une société par installation » (ancien « Multi-tenant », qui se lit comme une promesse de
     plusieurs sociétés), Architecture, Contribuer, Licence. **Ces parties techniques ne portent plus aucun numéro de
     story, d'epic ou de version de Kesh** : « Story 33-1b », « Story 10-1 D3 », « Story 6.2 », « Story 6.1 »,
     « story 1.5 », « Story 7.4 », « Régression v0.1 » s'effacent (D8 de l'epic, D3).
  La table des matières suit. **Le README garde plus de 100 lignes** (G25 « lu à vide ») : ne pas vider les parties
  techniques pour raccourcir. **La partie Architecture garde la phrase `FK vers \`companies.id\`` mot pour mot**, ou
  G18 change avec elle (D7).
- **D3 — Ton.** Le guide de rédaction (`docs/manual/guide-de-redaction.md`) sert de référence : 25 mots par phrase au
  plus, voix active, un terme par notion (glossaire de l'annexe du manuel utilisateur), aucun nom de tiers (§ 14,
  G26), ni numéro d'issue ni version dans le texte (§ 13). Le README parle à « vous ». Ni superlatif invérifiable ni
  promesse : chaque phrase du README a sa preuve, au code de `main` ou au manuel (PL8, AC 7) ; la conformité légale relève du comptable
  (`CLAUDE.md` § *Priorités des défauts*) : écrire « QR-facture selon la norme SIX 2.2 », non « conforme au droit ».
- **D4 — Les images.** Un seul jeu, dans **`website/img/vitrine/`** : GitHub Pages ne publie que `website/`
  (`deploy-pages.yml`, `path: ./website`), et un jeu rangé ailleurs ne servirait pas au site. Le README les cite en
  chemin relatif `website/img/vitrine/<nom>.png` ; la 77-32 les reprendra pour le site (`img/vitrine/…`) et la brochure
  (`../../../website/img/vitrine/…`). PNG, **1600 pixels de large et 200 Ko au plus** chacun (D20 de l'epic),
  métadonnées retirées (`magick … -strip`, `-colors 256` si le poids l'exige ; `pngquant` et `optipng` ne sont pas sur
  la station).

  | Fichier | Contenu | Source |
  |---|---|---|
  | `accueil-graphiques.png` | les cartes « Revenus et dépenses par mois » et « Principaux postes de charges » | **reprise** sur une année de démonstration plus fournie (M7, ci-dessous), puis recadrage |
  | `facture-qr.png` | le PDF d'une facture de la démo : en-tête **du PDF** (bloc émetteur) et section de paiement QR | **à prendre** : PDF téléchargé depuis une facture validée de la démo, `pdftoppm -r 150`, recadré |
  | `rapprochement.png` | l'écran *Réconciliation* avec au moins une proposition et son score | **à refaire** (recette ci-dessous) |
  | `bilan.png` | le bilan (actifs, passifs, capitaux propres) | recadrage de `mensuel__reports__charge__1440.png` |

  **Conditions de prise** : instance jetable (voir « Lancement » ci-dessous), image de la dernière version publiée, démo
  `kesh-seed` complétée par une **copie** de `peupler.sh` (H1), thème clair, fr-CH ; jamais une installation réelle, ni
  `~/kesh/`, ni les API de production. **Le cadre exclut** le menu latéral, le bandeau de démonstration, l'**en-tête de
  l'application** (nom d'utilisateur) et le pied de page (version) ; l'en-tête du PDF d'une facture, lui, reste visible.

  **Lancement de l'instance jetable (M2)** : `ux-audit/outil/` n'a ni lanceur ni `docker run`, et `peupler.sh` suppose
  le port 3198, l'onboarding « démo » déjà fait et la connexion `changeme/changeme`. L'étape 0 écrit donc la recette
  au Dev Agent Record, ou renvoie à un script existant qu'elle nomme : image `gcorbaz/kesh:<dernière version>`,
  `mariadb:10.11`, variables d'environnement (jamais de valeur réelle), port 3198, onboarding en mode démonstration,
  puis la copie de `peupler.sh`. Chemins relatifs à `kesh-gate-logs/`, jamais un chemin de la station.

  **Données réelles (H1, PL12)** :
  - **Fournisseur de `peupler.sh`.** Aucune image ne montre « Swisscom Services SA ». Pour les reprises, le fournisseur
    est **renommé** dans une **copie** de `peupler.sh` tenue hors du dépôt (`kesh-gate-logs/`), par exemple « Télécom
    Démo SA », avec une adresse **inventée**. Le script versionné de l'audit n'est pas modifié.
  - **IDE de la démo `CHE-109.322.551`.** Deux options, au choix de la validation, selon ce que montre le cadre :
    (1) **masquer** l'IDE au cadrage, si le recadrage de `facture-qr.png` le permet sans perdre le bloc émetteur ;
    (2) **le remplacer** dans l'instance jetable par un IDE manifestement fictif, du type `CHE-000.000.000`, si la
    validation l'accepte (la clé de contrôle d'un IDE de ce type est sans titulaire). **Critère de choix** : on prend
    (1) tant que le cadre reste lisible, (2) sinon ; dans les deux cas, aucun IDE qui puisse désigner une entreprise
    réelle n'apparaît sur une image. Le choix et la valeur employée vont au Dev Agent Record.
  - Le relevé de D9 couvre aussi le téléphone, l'e-mail, le site et tout nom d'entreprise ou de logiciel tiers.

  **Recette du rapprochement (M1)** : les relevés de `scripts/fixtures/recette/` ne conviennent pas (`releve-A.xml` et
  `releve-B.xml` portent « Dupont & Fils », qui n'est pas un contact de la démo, et des montants — 100, 1000, 1300, 200,
  50 — qui ne concordent avec aucune facture ouverte). Le score est `0.50 × montant + 0.40 × référence + 0.10 × contact`
  (`crates/kesh-reconciliation/src/matching.rs` l. 183). On importe donc une **ligne par `POST /api/v1/bank-imports/manual`**,
  comme `peupler.sh` l. 113 : montant égal au reste dû d'une facture **ouverte** de la démo (I6, par calcul à 972.90,
  ou I3 à 648.60 ; à vérifier à l'étape 0 sur l'instance), contrepartie portant le nom du contact, référence QR
  facultative. La ligne de 2'594.40 de la capture actuelle ne trouve rien parce que I5 a reçu un avoir. La capture
  montre au moins une proposition avec son score. La commande exacte va au Dev Agent Record.

  **Reprise de l'accueil sur une année plus fournie (M7)** : l'image actuelle ne donne pas envie (barre négative, mois
  vides, un poste dominant, une ligne d'arrondi). On prépare, **dans l'instance jetable**, des factures et des charges
  sur **plusieurs mois**, **aucun revenu négatif** (aucun avoir sur la période montrée), plusieurs postes de charges ;
  la copie de `peupler.sh` du lot H1 peut les porter. La recette (commandes, dates) va au Dev Agent Record.

  La recette de prise (commandes, fichier ou ligne importé, date) va au Dev Agent Record, pour la régénération suivante
  (D21 de l'epic). La 77-1b posera plus tard l'outil officiel de capture : cette story ne l'anticipe pas.
- **D5 — « Installer Kesh »** (PL4), en quelques lignes :
  1. « La manière la plus simple d'installer Kesh est Docker : `docker compose` avec l'image publiée `gcorbaz/kesh`. »
  2. Les étapes du manuel d'administration, en bref : télécharger `docker-compose.yml` et `.env.example` au tag de la
     dernière version (URL `raw.githubusercontent.com/guycorbaz/kesh/v<version>/…`, tenues par G19) ; remplir le
     secret et les deux mots de passe ; `docker compose up -d` ; ouvrir Kesh et créer l'administrateur à `/setup`.
  3. **Une phrase qui conseille de fixer la version de l'image** (PL9) : « Fixez la version de l'image
     (`gcorbaz/kesh:X.Y.Z`) plutôt que `latest` : vous choisissez le moment des mises à jour et vous faites votre
     sauvegarde avant. » Le `docker-compose.yml` du dépôt reste sur `latest` ; le README n'affirme pas qu'il est
     épinglé. La phrase est vraie du code (le compose désigne bien `latest`, l. 245) et du manuel (sauvegarde avant
     toute mise à jour) ;
  4. Un renvoi au manuel d'administration pour le détail (reverse proxy, Synology, sauvegardes, mise à jour).
  5. Une phrase, en second plan, sur l'installation sans Docker, **formulation (b) de Q2** : « L'installation directe
     est possible depuis les sources, mais elle n'est pas encore documentée. » Pas de renvoi au manuel pour ce point ;
     une issue (c) l'écrit au manuel, et le README y renverra ensuite.
- **D6 — Pas de lien vers la brochure** (PL11, M6). La brochure de la v0.24.0 porte des promesses fausses et la liste
  des releases ; le README ne la lie pas. **La 77-32 la refait sans les promesses, puis le README la liera** : le lien
  `releases/download/vX.Y.Z/kesh-brochure-X.Y.Z.pdf`, l'extension de G19 à cette forme (Markdown et attribut `href`) et
  sa mutation passent **à la 77-32**. Les PDF sont joints à la release **à la main** (`release.yml` n'attache rien,
  #746) : le `curl -sIL` à 200 du lien est un geste d'après release de la 77-32. Pour cette story, la section
  « Documentation » lie les manuels dans le dépôt, comme aujourd'hui (aucun écart à justifier : il n'y a plus de
  lien de brochure à comparer). **Ligne à ajouter à la fiche 77-32 (non modifiée ici)** : « le README lie la brochure
  refaite (`releases/download/…`), G19 s'étend à cette forme, le lien se rebascule d'après la version ; ce lien est le
  seul que la 77-32 pose au README ; le D1 de la 77-32 ne met pas `README.md` en périmètre pour une autre raison, et
  son D6 (« aucun geste nécessaire ») s'harmonise avec ». Q3 : lien versionné, tenu par G19, à la 77-32.
- **D7 — Gardes** (PL7) :
  - **Positif de lecture commun** (G2, G5, G7) : le README contient `## Ce que fait Kesh`. Sa mutation (retirer ce
    titre) rougit les trois gardes : elle entre à AC 9.
  - **G2** : le négatif « Réglages » reste ; le positif `dans les Paramètres` devient le positif de lecture commun, qui
    ne dépend d'aucune puce de vitrine ; le commentaire le dit.
  - **G4**, **G4-ter** : inchangées ; la revue lit les légendes.
  - **G5** : le négatif reste ; même positif de lecture ; le commentaire de la l. 688 suit.
  - **G7** : la règle reste (toute référence `#N` est un lien) ; le positif « ≥ 1 lien » devient le même positif de
    lecture, puisque le README ne cite plus d'issue. Une référence nue reste rouge.
  - **G18** : le fragment `FK vers \`companies.id\`` reste ; s'il change, `MULTI_SOCIETE_ASSUME` et `MULTI_SOCIETE_TOTAL`
    changent dans le même commit, avec la preuve rouge puis verte. Aucun texte neuf ne dit « multi-société » ni
    « multi-tenant ».
  - **G19** : **inchangée ici** (PL11). Son extension à `releases/download/` passe à la 77-32 avec le lien de la
    brochure. Le README garde ses URL `raw.githubusercontent.com/…/v<version>/…` (compose et `.env.example`), que G19
    tient déjà.
  - **G25** : elle compare des **mots**, non des sens : tout « projet » neuf rougit (« projet open source » aussi), ce
    que D7 dit au dev, et le texte neuf l'évite. Les exceptions `Le projet suit` et `E19 Comptabilité analytique par
    projet` sortent ; `Structure du projet` reprend son nombre réel de lignes ; l'**exception d'ancre**
    `structure-du-projet` reste valide tant que la table des matières garde cette ancre ; README > 100 lignes.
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
  - point 1 de l'audit : « `README.md` — « Ce que fait Kesh » et les captures de `website/img/vitrine/` (données de
    démonstration inventées seulement, reprises quand un écran montré change) » ;
  - le point 4-bis reste tel quel (le lien de la brochure vient avec la 77-32, PL11) ; le point 2 (site) aussi.
  `scripts/prepare-release.sh` : l'en-tête (l. 18-20) et le rappel (l. 350) deviennent « Vérifier le README (« Ce que
  fait Kesh » et les captures) ». `docs/manual/README.md` : l. 116 dit que les PDF sont joints à la release **à la
  main**, nommés avec la version (point 4-ter) ; l. 121 « Le `README.md` du repo (fonctionnalités, installation) ».
  `docs/guide-developpeur.md` : l. 42 et l. 68 renvoient à la section « Développement » du README (qui contient
  `cargo run -p kesh-api`, `docker-compose.dev.yml` et `npm run dev`), non plus au « Démarrage rapide ».
- **D9 — Aucune donnée réelle, aucune promesse sans preuve** (PL5, PL8, PL12).
  - **Les images.** La revue ouvre chaque image à pleine taille et liste chaque nom, IBAN, montant, adresse, **IDE,
    téléphone, e-mail, site** et tout **nom d'entreprise ou de logiciel tiers** visibles, avec leur source (`kesh-seed`,
    copie de `peupler.sh`, ligne importée à la main). **« Source fictive » veut dire une valeur inventée**, non une
    valeur qui vient d'un script : « Swisscom Services SA » vient de `peupler.sh` et reste exclu (D4). Un IBAN est
    admis s'il est un exemple publié par SIX. Une valeur dont on ne prouve pas qu'elle est inventée arrête la story.
    G26 ne voit pas l'intérieur d'un PNG (« compté et sauté ») : la revue humaine est le seul filet, d'où cette
    liste.
  - **Le texte.** Le relevé de l'AC 10 liste **chaque phrase** du README avec sa preuve (fichier et ligne du code de
    `main`, ou chapitre du manuel). Une phrase sans preuve sort.
- **D10 — Gate.** En boucle : `cargo nextest run -E 'binary(textes_coherents)'` (par `scripts/mem-guard.sh`). La règle de
  l'epic demande le gate complet à toute story qui change une garde : gate complet Rust à la clôture, pas d'E2E
  (PL10, choix provisoire, Q4).

## Acceptance Criteria

1. Le README suit le plan de D2 : ouverture courte, capture de l'accueil, « Ce que fait Kesh » groupé par usage (puces
   d'une ligne, 25 mots au plus, sans numéro d'issue ni de version), trois captures légendées, « Installer Kesh »,
   « Documentation » (manuels et guide de l'API, **sans la brochure**), puis les parties techniques raccourcies, sans
   numéro de story, d'epic ou de version de Kesh ; plus de « Feuille de route », ni dans le texte ni dans la table des
   matières ; plus de 100 lignes.
2. « Installer Kesh » suit D5 : Docker d'abord, étapes conformes au manuel d'administration (§ « Méthode recommandée :
   Docker Compose »), la phrase qui conseille de fixer la version de l'image et en donne la raison (PL9), renvoi au
   manuel, installation depuis les sources « possible, pas encore documentée ». Les constats E1 et E3 sont au Dev Agent
   Record et en issue (E1 : écrire l'installation au manuel ; E3 : macOS) ; E2 est retiré (PL9).
3. Le README ne contient aucun lien vers la brochure ni vers `releases/download/` (D6, PL11) ; la ligne à ajouter à la
   fiche 77-32 est écrite à D6.
4. Quatre images dans `website/img/vitrine/`, chacune ≤ 200 Ko et ≤ 1600 px de large, sans menu, bandeau, **en-tête de
   l'application** ni pied de page (l'en-tête du PDF d'une facture reste visible) ; recette de prise, de lancement de
   l'instance, du rapprochement (M1) et de l'accueil plus fourni (M7) au Dev Agent Record, sans chemin de la station.
5. La liste de D9 (images) est au Dev Agent Record ; **toute valeur est inventée** ; aucune image ne montre « Swisscom »
   ni l'IDE `CHE-109.322.551` (D4, H1) ; l'option retenue pour l'IDE est écrite.
6. `CLAUDE.md`, `scripts/prepare-release.sh`, `docs/manual/README.md` et `docs/guide-developpeur.md` suivent D8, sans
   annotation ; `grep -niE 'feuille de route' CLAUDE.md` ne rend plus rien qui vise le README ; `grep -n 'Démarrage
   rapide' docs/guide-developpeur.md` ne rend plus de renvoi au README.
7. **Chaque phrase du README a sa preuve** (PL8) : le Dev Agent Record porte, pour chaque phrase, le fichier et la ligne
   du code de `main`, ou le chapitre du manuel, qui la prouve ; une phrase sans preuve est retirée.
8. Gardes G2, G4, G4-ter, G5, G7, G18, G19 (inchangée), G25, G26 vertes dans leur forme de D7 ; G30 neuve, avec son
   entrée au tableau en tête de `textes_coherents.rs`.
9. Mutations, chacune rouge puis verte, fichier restauré et *touché* : image citée absente (G30 a) ; image non citée
   (b) ; image de 201 Ko ou de 1601 px (c) ; `## Feuille de route` remis (d) ; `## Ce que fait Kesh` retiré (positif de
   G2, G5, G7) ; version de l'URL `raw.githubusercontent.com` du README différente de `\keshVersion` (G19) ; `#123` nu
   au README (G7) ; README réduit à 100 lignes (G25). Journal dans `kesh-gate-logs/e77/77-33/`.
10. Gate : `binary(textes_coherents)` vert, et le gate complet Rust (PL10, à confirmer par Guy).

## Tasks / Subtasks

- [ ] **Tâche 0 — Relevé** (AC 6, 8) : refaire les `grep` du contexte sur la base du moment ; relire les réponses à
      Q1 à Q4 ; vérifier au calcul les restes dus de I3 et I6 ; écrire la recette de lancement (M2).
- [ ] **Tâche 1 — Gardes d'abord, rouges** (AC 8, 9) : G30 et ses témoins ; positifs de G2, G5, G7 ; exceptions de G25.
- [ ] **Tâche 2 — Images** (AC 4, 5) : instance jetable, copie de `peupler.sh` (fournisseur renommé, IDE), année plus
      fournie, recadrages, `facture-qr.png` et `rapprochement.png`, compression, mesures, relevé des données.
- [ ] **Tâche 3 — README** (AC 1, 2, 3, 7) : et le relevé phrase par phrase, avec ses preuves.
- [ ] **Tâche 4 — `CLAUDE.md` et sites voisins** (AC 6), dont `docs/guide-developpeur.md`.
- [ ] **Tâche 5 — Mutations et gate** (AC 9, 10).
- [ ] **Tâche « manuel »** : les règles visibles que le README énonce (refus, bornes, droits) figurent au manuel ; le
      relevé de l'AC 7 le vérifie.

## Dev Notes

- **Le README se lit sur GitHub** : les images en chemin relatif s'affichent sur la page du dépôt et sur la page d'une
  branche. Une largeur d'affichage peut se fixer par `<img src="…" width="…">` si la taille native déborde.
- **Pas de lien de brochure ici** (PL11) : l'angle mort « lien posé avant l'envoi manuel du PDF » (`release.yml`
  n'attache rien, #746) et le `curl -sIL` d'après release appartiennent à la 77-32.
- **Recoupements** : la 77-0 (`textes_coherents.rs`, PR #1902) — le second arrivé résout ; la 77-32 (vitrine) reprend
  le jeu d'images et G30 de cette story (et pose elle-même l'extension de G19, PL11) ; l'Epic 91 — aucun fichier commun, les captures évitent le menu.

### Project Structure Notes

- Modules de production touchés : **aucun**. Fichiers : `README.md`, `website/img/vitrine/*.png`,
  `crates/kesh-api/tests/textes_coherents.rs`, `CLAUDE.md`, `scripts/prepare-release.sh` (texte),
  `docs/manual/README.md`.
- **Passes de validation et de revue** : le prompt **nomme le manuel** (`CLAUDE.md` § *Le prompt d'une passe doit
  NOMMER le manuel*) : le manuel d'administration, PDF compris (`pdftotext admin-manual.pdf - | tr '\n' ' ' | tr -s ' '`),
  contre D5 ; les manuels contre chaque phrase du README (AC 7). Il cite le guide de rédaction. Axes obligatoires :
  données inventées (D9, chaque image ouverte), preuve de chaque phrase (PL8), gardes et mutations, sites de la feuille de route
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

Réponses **provisoires de l'orchestrateur** (PL10), à confirmer par Guy au matin :

- **Q1 — Entrée dans `main`** : PR directe vers `main`, la story pouvant partir dans la v0.24.1.
- **Q2 — Installation sans Docker (E1)** : formulation (b), « possible depuis les sources, pas encore documentée » ;
  issue (c) pour l'écrire au manuel. E2 est retiré (Guy garde `latest`, PL9). E3 (macOS) : une issue.
- **Q3 — Lien de la brochure** : lien versionné tenu par G19, **à la 77-32** (PL11).
- **Q4 — Gate** : gate complet Rust à la clôture, pas d'E2E.

## Notes de version

« Le README présente Kesh en images : ce qu'il fait, à quoi il ressemble, comment l'installer avec Docker. »

## Change Log

- 2026-12-04 : fiche rédigée (Opus 5.5), découpée de la 77-32 sur décision du Project Lead (23 h 30). Validation à
  lancer (P1 Opus, puis modèles alternés ; le prompt nomme le manuel d'administration).
- 2026-12-04 : validation P1 (Opus) 0/1/7/12, remédiée en un lot (Sonnet 5.5) : H1, M1 à M5, M7 et L1 à L12 appliqués
  (L11 : ligne à ajouter à la 77-32, D6) ; M6 tranché par l'orchestrateur (le README ne lie pas la brochure, PL11).
  Décisions PL8 à PL12 du Project Lead (2026-12-04 au soir) : aucune promesse sans preuve, `latest` conservé avec le
  conseil de fixer la version, choix provisoires Q1 à Q4, aucune donnée réelle dans les images. Le décompte de la
  passe est celui du rapport `kesh-gate-logs/e77/77-33/validation-P1.md`, non recompté ici. Les axes non exercés par
  la passe (PDF du manuel d'administration, guide de rédaction, manuel utilisateur) restent à exercer en P2.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
