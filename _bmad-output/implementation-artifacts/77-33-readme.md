# Story 77-33 : README — une vitrine lisible, en images (#1507)

Status: review

*Fiche rédigée le 2026-12-04 (Opus 5.5), selon `bmad-create-story`, au gabarit des fiches de l'Epic 77, sur les
décisions du Project Lead du 2026-12-04 (section « Décisions du Project Lead »). **Découpée de la 77-32 (vitrine) le
2026-12-04 à 23 h 30, sur décision du Project Lead : le README sort de la vitrine et passe en premier.** La 77-32 garde
la page d'accueil du site, sa feuille de route et la brochure, et dépend de cette story. Clé : **77-33**, le prochain
numéro libre (77-32 est la vitrine) ; l'ordre de passage ne suit pas le numéro. **Branche `story/77-33-readme`, partie
de `origin/main` à `895fa7357`** (la PR #1902 de la 77-0 n'était pas fusionnée). **Aucune migration, aucun code de
production, aucun changement d'API, aucun E2E.** Changent : `README.md`, un jeu d'images, des gardes de texte,
`CLAUDE.md`, le rappel de `scripts/prepare-release.sh`, deux renvois de `docs/guide-developpeur.md`, deux lignes de
`docs/manual/README.md`. Aucune compilation ni aucun gate lancé pour écrire la fiche.*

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
**Les valeurs de ces sources ne sont pas toutes inventées, et on ne peut pas le prouver** (H1) : `peupler.sh` l. 48
crée le fournisseur « Swisscom Services SA », à l'adresse d'une entreprise réelle, avec deux factures (SC-5520,
SC-5521), et pose d'autres noms plausibles d'entreprises (l. 42-49) ; `kesh-seed` (`crates/kesh-seed/src/lib.rs`
l. 254, 262-263) pose l'IDE `CHE109322551`, un téléphone et un site (`example.ch` n'est pas un domaine réservé).
**La classe « données réelles » a été recyclée deux fois (P2, P3) ; PL14 la ferme** en ne montrant aucune donnée
d'identité : le README n'a que trois captures de comptes et de montants (D4).
Thème clair, fr-CH, 1440 px, page entière, **avec** le menu latéral, le bandeau « Instance de démonstration — données
fictives » et le pied de page « Kesh v0.24.0 ».

| Capture | Usage | Constat |
|---|---|---|
| `quotidien__home__charge__1440.png` (164 Ko) | accueil et graphiques | **à reprendre** (M7) : telle quelle, elle montre une barre « Revenus » négative en décembre (environ −2'400, l'avoir de I5), cinq mois vides, un seul poste à 95,7 % et une ligne « 6940 Différences d'arrondi 0.02 ». La carte « Comptes bancaires » montre un « Écart » rouge (défaut relevé par l'audit, `issues/03-p2-ecart-accueil-releve-manuel.md`) : hors cadre |
| `mensuel__reports__charge__1440.png` | rapport (bilan) | réutilisable recadrée sur le bilan |
| `mensuel__reconciliation__charge__1440.png` | réconciliation bancaire | **sort du README** (PL14) : va à la brochure (77-32) |
| `quotidien__invoices-1__charge__1440.png` | facture | **sort du README** (PL14) : la facture avec sa QR-facture va à la brochure (77-32) |

La tranche 1 de la réorganisation du menu (Epic 91, 91-1a et 91-1b) change le menu latéral et les pages de Paramètres.
Elle ne touche ni l'accueil, ni le PDF d'une facture, ni le rapprochement, ni les rapports. **Le menu apparaît sur
toutes les captures : il sort du cadre** (D4).

### Installation : ce que dit le manuel d'administration (PL4)

`docs/manual/fr/admin-manual.tex`, non réécrit ici (son chapitre *Installation* relève de la 77-17) :

- **Conforme** : § « Méthode recommandée : Docker Compose » (cité par son titre et l'étiquette de son chapitre dans
  `docs/manual/chapitres.txt`, non par numéro de ligne : après la 77-0, `admin-manual.tex` n'est plus qu'un maître et
  les numéros de ligne de ce paragraphe disparaissent) — l'image `gcorbaz/kesh`, `docker-compose.yml`
  et `.env.example` téléchargés au tag `v\keshVersion`, le secret et les deux mots de passe MariaDB à remplir,
  `docker compose up -d`, contrôle par `/health`. Synology, Caddy et Traefik sont des variantes du même chemin.
- **Écart E1 — aucune installation sans Docker n'est décrite.** « Logiciels requis » (`chapitres/administration/prerequis-systeme.tex` l. 17-25) pose Docker et
  Compose comme requis. Le seul « hors Docker » est le `cargo run` du développeur. Un renvoi
  « installation directe : voir le manuel » renverrait à rien. Pourtant l'installation depuis les sources est possible :
  le binaire sert `frontend/build` par `static_dir` (`lib.rs` l. 290-303, `Dockerfile` l. 49-50). Q2 (b), issue (c).
- **Constat E2 — l'image n'est pas épinglée** : le compose du tag `v0.24.0` désigne `gcorbaz/kesh:latest` (l. 245).
  **Décision de Guy (PL9) : il reste ainsi** ; le README conseille de fixer la version (D5). Le manuel ne dit nulle
  part de le faire : il dit « remplacez le tag dans l'adresse », ce qui change le fichier téléchargé, non l'image
  (M2 de la P2) ; une issue l'écrit au manuel d'administration.
- **Écart E3** : « Système d'exploitation » (`chapitres/administration/prerequis-systeme.tex` l. 4-15) dit macOS « officiellement supporté », puis réserve la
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
| `docs/manual/README.md` l. 116 et 121 (211 et 215 dans la branche de la 77-0 : les hunks ne se chevauchent pas, à vérifier à la tâche 0) | corrigés (D8) ; l. 116 dit que les PDF sont joints **à la main** (`release.yml` n'attache aucun fichier, #746) |
| `textes_coherents.rs` l. 688, commentaire de G5 | mis à jour avec le positif |
| `CLAUDE.md` l. 356 (point 2, site), `docs/manual/README.md` l. 108 (brochure), `website/README.md` l. 18 | **à la 77-32** |
| `docs/guide-developpeur.md` l. 139 (« une feuille de route par release ») | parle du kanban fermé, non du README : hors périmètre |

## Décisions du Project Lead (2026-12-04)

- **PL1 — Le README sort de la vitrine** et devient une story à part, qui passe en premier (23 h 30).
- **PL2 — Plan** : une ouverture courte et la capture de l'accueil avec ses graphiques ; les fonctionnalités
  principales, concises et groupées par usage ; deux ou trois autres captures (facture avec QR, rapprochement,
  rapport) *(réduit à trois captures sans identité par PL14)* ; l'installation ; un lien vers la brochure (reporté à la 77-32, PL11) ; les sections techniques gardées, raccourcies et placées plus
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
- **PL13 — Décision de l'orchestrateur du 2026-12-04 : on n'emploie que des noms manifestement fictifs** (liste
  fermée, copie renommée de `peupler.sh`, `UPDATE companies`, décodage du QR, recette de réconciliation). *Motif* : le
  HIGH de la P2 naît du procédé « données réelles » de la P1. **Sans objet pour le README depuis PL14, qui prime sur
  elle** : plus aucun de ces procédés n'y subsiste.
- **PL14 — Décision du Project Lead (Guy), 2026-12-05 vers 0 h, au second recyclage de la classe « données
  réelles » ; elle prime sur PL13.** Le README ne montre que **trois captures, sans aucune donnée d'identité** :
  l'accueil avec ses graphiques (comptes et montants), le bilan (comptes et montants) et le plan comptable (comptes du
  plan PME de `kesh-seed`). **La facture avec sa QR-facture et la réconciliation bancaire sortent du README** : elles
  vont à la brochure (77-32), avec un jeu de démonstration entièrement fictif préparé à part (dépendance vers la 77-32,
  D6). La QR-facture reste citée dans le texte comme fonctionnalité, sans capture. *Motif* : la variante la plus
  simple ; une image sans donnée d'identité n'a rien à prouver fictif.

## Décisions de la fiche (à confirmer par la validation)

- **D1 — Périmètre.** `README.md` ; `website/img/vitrine/` (les images) ; `crates/kesh-api/tests/textes_coherents.rs` ;
  `CLAUDE.md` (D8) ; `scripts/prepare-release.sh` (texte de l'en-tête et du rappel) ; `docs/manual/README.md` (l. 116,
  121) ; `docs/guide-developpeur.md` (l. 42 et 68). **Ni** le site, **ni** la brochure (que le README ne lie pas, PL11),
  **ni** les manuels (77-32 et 77-17).
- **D2 — Plan du README** (PL14 : trois captures, sans la facture ni la réconciliation bancaire), dans l'ordre :
  1. titre, badges, **ouverture** de deux ou trois phrases : ce qu'est Kesh, pour qui, et ce qui le distingue (suisse,
     gratuit, chez vous) ;
  2. `accueil-graphiques.png`, légendée ;
  3. **« Ce que fait Kesh »**, groupé par usage, trois à six groupes de deux à quatre puces d'une ligne (25 mots au
     plus) : *Facturer* (factures avec QR-facture, rappels, avoirs, envoi par e-mail) ; *Payer ses fournisseurs*
     (factures fournisseurs, fichier de paiement pain.001) ; *Suivre la banque* (import CAMT.053 et CSV, réconciliation
     bancaire proposée, jamais imposée, lettrage et postes ouverts) ; la QR-facture se cite ici comme fonctionnalité,
     sans capture (PL14) ; *Tenir les comptes* (partie double, plan comptable suisse,
     TVA, comptes analytiques, rapports, multi-devises, clôture d'exercice et report à nouveau, documents à traiter :
     chaque fonction n'entre que si le code de `main` la prouve) ; *Garder la main* (auto-hébergé, export
     d'installation (`.keshbackup`), sauvegarde, API à clés en lecture, ou en lecture et écriture, et serveur MCP qui lit les livres, sans rien écrire
     dans les livres). **Langues** : « interface en quatre langues, une langue par installation » ; les manuels sont en
     français ; **le sélecteur de langue n'est pas promis** (#710 est ouverte). Ni numéro d'issue, ni version, ni
     refus : les règles restent au manuel. **Aucune promesse** (PL8) : une phrase sans preuve (AC 7) sort ;
  4. **« En images »** : `bilan.png` et `plan-comptable.png`, légendées (la légende suit le titre de l'écran) ;
  5. **« Installer Kesh »** (D5) ;
  6. **« Documentation »** : manuel utilisateur, manuel d'administration, guide de l'API, liés dans le dépôt, comme
     aujourd'hui. **Pas de lien vers la brochure** (D6, PL11). **Le README garde au moins un chemin de manuel dans le
     dépôt** (les liens `docs/manual/fr/*.pdf`) : G29 de la 77-0 en dépend (D7, M1). Le lien du guide
     `docs/user-guide/fr/getting-started.md` est **retiré** : il porte des affirmations de conformité que PL8 ne
     couvre pas ; une issue le concerne (L3, hors de cette story) ;
  7. plus bas, raccourcies : Pile technique, Développement (qui reçoit l'ancien démarrage rapide du développeur, avec
     `cargo run -p kesh-api`, `docker-compose.dev.yml` et `npm run dev`), Tests, Structure du projet (**sans**
     `charts/`, qui n'existe pas, et **avec** `scripts/` et `website/` ; on raccourcit en ne citant que ce qui existe,
     lu à l'étape 0), « Une société par installation » (ancien « Multi-tenant », qui se lit comme une promesse de
     plusieurs sociétés), Architecture, Contribuer, Licence. **Ces parties techniques ne portent plus aucun numéro de
     story, d'epic ou de version de Kesh** : « Story 33-1b », « Story 10-1 D3 », « Story 6.2 », « Story 6.1 »,
     « story 1.5 », « Story 7.4 », « Régression v0.1 » s'effacent (D8 de l'epic, D3).
  « QR Bill » devient « QR-facture » **partout** au README (l. 134 et 146 de l'actuel comprises : le guide § 4 et le
  glossaire déconseillent « QR Bill »).
  La table des matières suit. **Le README garde plus de 100 lignes** (G25 « lu à vide ») : ne pas vider les parties
  techniques pour raccourcir. **La partie Architecture garde la phrase `FK vers \`companies.id\`` mot pour mot**, ou
  G18 change avec elle (D7).
- **D3 — Ton.** Le guide de rédaction (`docs/manual/guide-de-redaction.md`) sert de référence : 25 mots par phrase au
  plus, voix active, un terme par notion (glossaire de l'annexe du manuel utilisateur), aucun nom de tiers (§ 14,
  G26) **dans « Ce que fait Kesh » et dans les légendes seulement** : Docker, Docker Compose, `gcorbaz/kesh`, MariaDB,
  Rust et SvelteKit restent nommés dans « Installer Kesh » et les parties techniques. Le comptage des 25 mots n'a
  aucun contrôle automatique (`scripts/langage-clair.py` ne lit que du `.tex`) : il se fait à la main, et son relevé
  va au Dev Agent Record. Ni numéro d'issue ni version dans le texte (§ 13). Le README parle à « vous ». Ni superlatif invérifiable ni
  promesse : chaque phrase du README a sa preuve, au code de `main` ou au manuel (PL8, AC 7) ; la conformité légale relève du comptable
  (`CLAUDE.md` § *Priorités des défauts*) : écrire « QR-facture selon la norme SIX 2.2 », non « conforme au droit ».
- **D4 — Les images** (PL14 : **trois captures, sans aucune donnée d'identité**). Un seul jeu, dans
  **`website/img/vitrine/`** : GitHub Pages ne publie que `website/` (`deploy-pages.yml`, `path: ./website`), et un jeu
  rangé ailleurs ne servirait pas au site. Le README les cite en chemin relatif `website/img/vitrine/<nom>.png` ; la
  77-32 les reprendra pour le site (`img/vitrine/…`) et la brochure (`../../../website/img/vitrine/…`). PNG, **1600
  pixels de large et 200 Ko au plus** chacun (D20 de l'epic), métadonnées retirées (`magick … -strip`, `-colors 256` si
  le poids l'exige ; `pngquant` et `optipng` ne sont pas sur la station).

  | Fichier | Contenu | Source |
  |---|---|---|
  | `accueil-graphiques.png` | les cartes « Revenus et dépenses par mois » et « Principaux postes de charges » (comptes et montants) | **prise** sur l'instance jetable enrichie (M7), route `/` |
  | `bilan.png` | le bilan (actifs, passifs, capitaux propres ; comptes et montants), route `/reports` | **prise** sur la même instance |
  | `plan-comptable.png` | le plan comptable : les comptes du plan PME de `kesh-seed` | **prise** sur la même instance (route `/accounts`) |

  **La facture avec sa QR-facture et la réconciliation bancaire ne sont plus des captures du README** (PL14). Elles
  vont à la brochure (77-32), avec un jeu de démonstration entièrement fictif préparé à part. La QR-facture reste citée
  dans le texte comme fonctionnalité, sans capture.

  **Les trois images sont prises sur la même instance**, après l'enrichissement de M7 : les chiffres de l'accueil et du
  bilan concordent.

  **Chaîne de capture (M3)** : `locator.screenshot()` Playwright d'une carte ou d'un tableau, ou `magick -crop` sur une
  page entière. Le script de prise est écrit dans `kesh-gate-logs/e77/77-33/` (`ux-audit/outil/lib.js` code en dur le
  chemin de la station et ne sait que des pages entières : on ne le réutilise pas tel quel) ; il ne cite aucun chemin
  de la station.

  **Conditions de prise** : instance jetable (voir « Lancement » ci-dessous), image de la dernière version publiée, démo
  `kesh-seed`, thème clair, fr-CH ; jamais une installation réelle, ni `~/kesh/`, ni les API de production. **Le cadre
  exclut** le menu latéral, le bandeau de démonstration, l'**en-tête de l'application** (nom d'utilisateur) et le pied
  de page (version).

  **Lancement de l'instance jetable (L7)** : `ux-audit/outil/` n'a ni lanceur ni `docker run`. La recette se compose de
  trois éléments nommés. Le modèle de `docker run` (image, `mariadb:10.11`, variables d'environnement, port) est
  `scripts/recette-montee.sh`. L'onboarding en mode démonstration passe par les routes `/api/v1/onboarding/language`,
  `/api/v1/onboarding/mode` et `/api/v1/onboarding/seed-demo`, dans cet ordre. Les variables d'environnement ne portent
  jamais de valeur réelle. La recette exacte (commandes, port) va au Dev Agent Record, chemins relatifs à
  `kesh-gate-logs/`, jamais un chemin de la station.

  **Enrichissement de l'année pour l'accueil (M7 de la P1)** : l'image de l'audit ne donne pas envie (barre négative,
  mois vides, un poste dominant, une ligne d'arrondi). On prépare, **dans l'instance jetable**, des écritures de revenus et de
  charges (`POST /api/v1/journal-entries`, aucune facture ni aucun contact) sur **plusieurs mois** et plusieurs postes de charges, sans autre donnée que des comptes, des montants et des
  dates. **Sur la période montrée, aucun avoir** (les deux avoirs de `peupler.sh` l. 88-91 ne sont pas posés) **et
  aucun arrondi** (`roundTo5Centimes=true`, `peupler.sh` l. 31, produit la ligne « 6940 Différences d'arrondi » : il
  n'est pas posé non plus), donc aucun revenu négatif. La recette (commandes, dates) va au Dev Agent Record.

  **Recadrage** : chaque image est recadrée sur le cadre défini ci-dessous, sans menu, bandeau, en-tête ni pied de
  page. Mesures (poids, largeur) au Dev Agent Record. **Cadre de chaque capture (L3)** :
  - `plan-comptable.png` : la page entière fait 1440 × 3776 px (86 comptes), trop haute et trop lourde ; le cadre va de
    la ligne « 1 Actifs » jusqu'aux environs du compte 2300 (environ une demi-hauteur), `-colors 256` si le poids
    l'exige ;
  - `accueil-graphiques.png` : les deux cartes « Revenus et dépenses » et « Principaux postes » sont côte à côte, donc
    un `magick -crop` de la bande horizontale qui les porte, non un `locator` d'une seule carte ;
  - `bilan.png` : onglet Bilan (l'onglet par défaut de `/reports`), recadré sur les tableaux ; jamais l'onglet « Balance
    âgée », qui montre un nom de contact.

  **Recette d'enrichissement et de lancement (L4)** :
  - `peupler.sh` n'est pas rejoué : l'instance part de `kesh-seed` seul (qui ne crée ni facture, ni écriture, ni
    arrondi) ;
  - les dates posées tombent dans l'exercice de l'année courante (`kesh-seed` crée « Exercice <année du jour> ») ;
  - les charges et les revenus passent par `POST /api/v1/journal-entries` : la voie la plus simple, sans contact, donc
    sans nom ;
  - l'administrateur se crée d'abord, par `KESH_ADMIN_USERNAME` et `KESH_ADMIN_PASSWORD` (modèle :
    `scripts/recette-montee.sh`) puis un `login` pour obtenir le jeton : les routes `/api/v1/onboarding/*` sont derrière
    l'authentification.

  La recette de prise (commandes, fichier ou ligne importé, date) va au Dev Agent Record, pour la régénération suivante
  (D21 de l'epic). La 77-1b posera plus tard l'outil officiel de capture : cette story ne l'anticipe pas.
- **D5 — « Installer Kesh »** (PL4), en quelques lignes :
  1. « La manière la plus simple d'installer Kesh est Docker : `docker compose` avec l'image publiée `gcorbaz/kesh`. »
  2. Les étapes du manuel d'administration, en bref : télécharger `docker-compose.yml` et `.env.example` au tag de la
     dernière version (URL `raw.githubusercontent.com/guycorbaz/kesh/v<version>/…`, tenues par G19) ; remplir le
     secret et les deux mots de passe ; `docker compose up -d` ; ouvrir Kesh et créer l'administrateur à `/setup`.
  3. **Une phrase qui dit le geste de fixer la version de l'image** (PL9, M2) : « Dans `docker-compose.yml`,
     remplacez `latest` par le numéro de version de la release, sans le `v` du tag (`gcorbaz/kesh:X.Y.Z`) : vous
     choisissez le moment des mises à jour et vous faites votre sauvegarde avant. » (L3 : les tags d'image s'écrivent
     sans `v`, `scripts/recette-montee.sh` l. 131, alors que les URL `raw…/vX.Y.Z/…` le portent.) Le `docker-compose.yml` du dépôt reste sur `latest` (`image:
     gcorbaz/kesh:latest`, en dur) ; le README n'affirme pas qu'il est épinglé. La phrase est vraie du code et, pour la
     sauvegarde avant mise à jour, du manuel ; **le manuel ne dit pas de fixer le tag** : une issue (M2) l'écrit au
     manuel d'administration (règle « toute règle visible s'écrit au manuel ») ;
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
  **Dépendance vers la 77-32 (PL14)** : la capture de la facture avec sa QR-facture et celle de la réconciliation
  bancaire sortent du README et vont à la brochure, avec un jeu de démonstration entièrement fictif préparé à part. La
  fiche 77-32 n'est pas modifiée ici : l'orchestrateur y reporte ce renvoi.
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
  - **G29 (de la 77-0, M1)** : son (f) est une liste fermée **dans les deux sens** ; `README.md` y figure avec la
    justification « liens vers les PDF des manuels » et G29 rougit s'il ne nomme plus aucun chemin de manuel
    (`docs/manual`, `user-manual`, `admin-manual`, `manual/fr`, `.tex`). **Le README garde donc au moins un chemin de
    manuel dans le dépôt** (les liens `docs/manual/fr/*.pdf`, D6). **Deux ordres d'entrée** avec la 77-0 :
    *77-33 d'abord* : le README garde ses liens, la 77-0 se rebase, résout le tableau d'en-tête (G29 et G30 en lignes
    voisines) et G29 reste vert ; *77-0 d'abord* : la 77-33 se rebase sur les 656 lignes changées de
    `textes_coherents.rs`, même résolution, et **G29 tourne après le rebase**. Dire à la 77-32 que son lien de brochure
    en `releases/download/` n'ôte pas ce chemin de manuel. `scripts/prepare-release.sh` (hors liste fermée) ne reçoit
    aucun chemin de manuel dans son texte neuf ; `CLAUDE.md` est déjà listé. **G29 n'existe ni dans `main` ni dans la
    branche de la story** (seule `origin/story/77-0-un-fichier-par-chapitre` la porte, PR non fusionnée) : sa mutation
    est **conditionnelle à l'ordre d'entrée** (M3 de la P3). Si la 77-0 est entrée la première, la mutation « liens de
    manuel retirés du README, G29 rouge » se joue après le rebase ; sinon, elle passe à la résolution du rebase de la
    77-0 (par celui qui entre le second), et le journal le dit. **L2 (P3)** : la justification de l'entrée de
    `CLAUDE.md` dans `G29_LECTEURS_AUTORISES` de la 77-0 (« aucune story ne le modifie ») devient fausse, la 77-33 le
    modifiant par la dérogation D18 : celui qui entre le second dans `main` la réécrit à la résolution. Point de
    vigilance : G29 ignore les lignes qui commencent par `#` ; le chemin de manuel du README reste dans une puce, non
    dans un titre.
  - **G30 (neuve, « la vitrine »)**, sur trois images (PL14) :
    - **Extraction.** La garde extrait les citations d'image du README sous **les deux formes**
      `![…](website/img/vitrine/x.png)` et `src="website/img/vitrine/x.png"`.
    - **Positif de lecture (M4).** Le dossier `website/img/vitrine/` existe, sinon la garde panique (jamais un
      `read_dir().ok()`) ; il contient au moins une image ; le README cite **au moins trois** images.
    - (a) Chaque image citée par le README existe dans le dossier.
    - (b) Chaque image du dossier est citée au moins une fois (par le README ; la 77-32 élargit la lecture au site et
      à la brochure).
    - (c) Chaque image pèse **204 800 octets au plus** (200 Ko valent 200 × 1024 octets) et mesure 1600 pixels de
      large au plus. La garde contrôle d'abord la signature PNG (8 octets) et le bloc `IHDR`, puis lit la largeur, le
      tout **en octets**, sans rien supposer sur UTF-8 ni dépendance neuve. La mutation de poids est placée au seuil
      plus un : **204 801 octets** (L5).
    - (d) Le README n'a plus de section « Feuille de route ».
    - G28 est réservé à la 77-1b, G29 à la 77-0 ; si la 77-0 entre d'abord, vérifier que G30 n'entre pas dans le champ
      de G29 (f) (elle ne nomme pas de chemin de manuel).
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
  - **Les images** (PL14). Les trois images ne montrent que des comptes, des montants, des dates et les libellés de
    l'interface. Une revue visuelle, image par image et à pleine taille, le confirme, et **aucune donnée d'identité**
    (nom, adresse, IBAN, IDE, téléphone, e-mail) n'y apparaît. G26 ne voit pas l'intérieur d'un PNG (« compté et
    sauté ») : la revue humaine est le seul filet.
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
   Docker Compose »), la phrase qui dit le geste de fixer la version de l'image (remplacer `latest` dans
   `docker-compose.yml`) et en donne la raison (PL9, M2), renvoi au manuel, installation depuis les sources « possible,
   pas encore documentée ». Les constats E1, E3 et M2 sont au Dev Agent Record et en issue (E1 : écrire l'installation
   au manuel ; E3 : macOS ; M2 : écrire au manuel d'administration le geste de fixer la version de l'image) ; E2 est
   retiré (PL9). Une issue de plus concerne `docs/user-guide/fr/getting-started.md` (L3 : affirmations de conformité
   non prouvées), que le README ne lie plus.
3. Le README ne contient aucun lien vers la brochure ni vers `releases/download/` (D6, PL11) ; la ligne à ajouter à la
   fiche 77-32 et la dépendance de PL14 sont écrites à D6.
4. Trois images dans `website/img/vitrine/` (`accueil-graphiques.png`, `bilan.png`, `plan-comptable.png`), chacune
   ≤ 204 800 octets et ≤ 1600 px de large, sans menu, bandeau, **en-tête de l'application** ni pied de page ; recette
   de lancement de l'instance (routes d'onboarding, modèle `docker run`), de l'accueil plus fourni (M7, sans avoir ni
   arrondi) et du recadrage au Dev Agent Record, sans chemin de la station ; **les trois images sont prises sur la
   même instance** (D4).
5. Le relevé de D9 (images) est au Dev Agent Record : une revue visuelle, image par image à pleine taille, confirme que
   les trois images ne montrent que des comptes, des montants, des dates et les libellés de l'interface, et qu'aucune
   donnée d'identité (nom, adresse, IBAN, IDE, téléphone, e-mail) n'y apparaît (PL14).
6. `CLAUDE.md`, `scripts/prepare-release.sh`, `docs/manual/README.md` et `docs/guide-developpeur.md` suivent D8, sans
   annotation ; `grep -niE 'feuille de route' CLAUDE.md` ne rend plus rien qui vise le README ; `grep -n 'Démarrage
   rapide' docs/guide-developpeur.md` ne rend plus de renvoi au README.
7. **Chaque phrase du README a sa preuve** (PL8) : le Dev Agent Record porte, pour chaque phrase, le fichier et la ligne
   du code de `main`, ou le chapitre du manuel, qui la prouve ; une phrase sans preuve est retirée.
8. Gardes G2, G4, G4-ter, G5, G7, G18, G19 (inchangée), G25, G26 vertes dans leur forme de D7 ; G30 neuve, avec son
   entrée au tableau en tête de `textes_coherents.rs`.
9. Mutations, chacune rouge puis verte, fichier restauré et *touché* : image citée absente (G30 a) ; image non citée
   (b) ; image de 204 801 octets ou de 1601 px (c) ; image citée par `<img src="…">` et absente du dossier (G30 a, forme
   `<img>`) ; README ne citant que deux images, la troisième retirée aussi du dossier (positif ≥ 3) ; fichier non PNG placé dans le dossier **et cité** (signature) ; dossier absent (panique) ; en-tête `IHDR` altéré dans une image citée (signature) ; `## Feuille de route` remis (d) ; `## Ce que fait Kesh` retiré (positif de G2, G5, G7) ; version de l'URL
   `raw.githubusercontent.com` du README différente de `\keshVersion` (G19) ; `#123` nu au README (G7) ; README réduit
   à 100 lignes (G25) ; **liens de manuel retirés du README (G29 rouge, M1) : conditionnelle à l'ordre d'entrée avec la
   77-0** (G29 n'existe pas dans `main` ; la mutation se joue après le rebase ou à la résolution du rebase de la 77-0,
   et le journal le dit, D7). Journal dans `kesh-gate-logs/e77/77-33/`.
10. Gate : `binary(textes_coherents)` vert, et le gate complet Rust (PL10, à confirmer par Guy).

## Tasks / Subtasks

- [x] **Tâche 0 — Relevé** (AC 6, 8) : refaire les `grep` du contexte sur la base du moment ; relire les réponses à
      Q1 à Q4 ; écrire la recette de lancement (L7) ; vérifier que les
      deux lignes de `docs/manual/README.md` ne se chevauchent pas avec la branche de la 77-0 ; l'ordre d'entrée avec
      la 77-0 (D7, G29).
- [x] **Tâche 1 — Gardes d'abord, rouges** (AC 8, 9) : G30 (positif, deux formes de citation, seuil en octets) et ses
      témoins ; positifs de G2, G5, G7 ; exceptions de G25.
- [x] **Tâche 2 — Images** (AC 4, 5) : instance jetable (routes d'onboarding, modèle `docker run`), année plus fournie
      sans avoir ni arrondi, les trois images sur la même instance (script dans `kesh-gate-logs/e77/77-33/`),
      recadrage, compression, mesures, revue visuelle (D9).
- [x] **Tâche 3 — README** (AC 1, 2, 3, 7) : et le relevé phrase par phrase, avec ses preuves.
- [x] **Tâche 4 — `CLAUDE.md` et sites voisins** (AC 6), dont `docs/guide-developpeur.md`.
- [x] **Tâche 5 — Mutations et gate** (AC 9, 10). Gate complet Rust à l'orchestrateur, sur le serveur d'exécution ; mutation G29 jouée à la reprise de `main` après la 77-0 (Change Log).
- [x] **Tâche « manuel »** : les règles visibles que le README énonce (refus, bornes, droits) figurent au manuel ; le
      relevé de l'AC 7 le vérifie. Le geste de fixer la version de l'image n'y figure pas encore : issue M2.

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
  `docs/manual/README.md`, `docs/guide-developpeur.md`.
- **Passes de validation et de revue** : le prompt **nomme le manuel** (`CLAUDE.md` § *Le prompt d'une passe doit
  NOMMER le manuel*) : le manuel d'administration, PDF compris (`pdftotext admin-manual.pdf - | tr '\n' ' ' | tr -s ' '`),
  contre D5 ; les manuels contre chaque phrase du README (AC 7). Il cite le guide de rédaction. Axes obligatoires :
  aucune donnée d'identité (D9, chaque image ouverte), preuve de chaque phrase (PL8), gardes et mutations, sites de la feuille de route
  (`grep` refait), installation (PL4), ton (D3). Il interdit `scripts/prepare-release.sh` et toute commande `gh` qui
  écrit.

### References

- [Source : `CLAUDE.md` § *Documentation à synchroniser* (points 1, 4-bis, 4-ter)]
- [Source : `crates/kesh-api/tests/textes_coherents.rs` — G2 (l. 159), G4 (l. 194), G4-ter (l. 606), G5 (l. 663),
  G7 (l. 731), G18 (l. 1427-1690), G19 (l. 1836), G25 (l. 2749-3290), G26 (l. 3377)]
- [Source : `docs/manual/guide-de-redaction.md` §§ 2, 13, 14, 15]
- [Source : `docs/manual/fr/admin-manual.tex` § Prérequis système (`chapitres/administration/prerequis-systeme.tex` l. 2-27), § Installation (`chapitres/administration/installation.tex` l. 2-103) — chapitres de `docs/manual/chapitres.txt` depuis la 77-0]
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
- 2026-12-04 : validation P2 (Sonnet) 0/1/6/7, remédiée ; premier recyclage (procédé données réelles), variante simple :
  liste fermée de noms fictifs (PL13, décision de l'orchestrateur à confirmer par Guy). M1 (G29, deux ordres d'entrée
  avec la 77-0), M2 (geste de fixer la version, issue au manuel d'administration), M3 à M6 et L1 à L7 appliqués ;
  L3 : le guide `getting-started` sort du README, issue à ouvrir. Le décompte est celui du rapport
  `kesh-gate-logs/e77/77-33/validation-P2.md`, non recompté ici.
- 2026-12-05 : validation P3 (Opus) 0/0/5/7, remédiée ; second recyclage (données réelles) : variante simple approuvée
  par le Project Lead, trois captures sans identité (PL14). Le README ne montre que l'accueil, le bilan et le plan
  comptable ; la facture avec sa QR-facture et la réconciliation bancaire vont à la brochure (dépendance vers la
  77-32). PL13 devient sans objet pour le README : M1, M2 et M5 tombent, ainsi que L1 qui en dépend. M3 (mutation G29
  conditionnelle à l'ordre d'entrée avec la 77-0), M4 (positif de G30, deux formes de citation, mutation `<img>`), L2
  (justification de `CLAUDE.md` dans G29), L3 (`gcorbaz/kesh:X.Y.Z`, sans le `v`), L4 (« réconciliation bancaire »),
  L5 (seuil de G30 en octets, signature PNG et `IHDR`), L6 (aucun avoir ni arrondi sur la période de l'accueil) et L7
  (routes d'onboarding et modèle `docker run`) appliqués. Le décompte est celui du rapport
  `kesh-gate-logs/e77/77-33/validation-P3.md`, non recompté ici.
- 2026-12-05 : validation P4 (Sonnet) 0/0/0/6, LOW corrigés en un lot ; passe ciblée à suivre.
- 2026-12-05 : passe ciblée P5 (Haiku, diff de `7ec009378`) 0/0/0/4, LOW de texte corrigés par l'orchestrateur et vérifiés par grep (cadre « défini ci-dessous », écritures au lieu de factures, mutations de G30 isolées et complétées : dossier absent, `IHDR`). **Validation terminée**, statut `ready-for-dev`. Tendance : P1 Opus 0/1/7/12, P2 Sonnet 0/1/6/7, P3 Opus 0/0/5/7, P4 Sonnet 0/0/0/6, P5 ciblée Haiku 0/0/0/4. Deux recyclages (données réelles), résolus par la variante simple PL14 approuvée par le Project Lead.
- 2026-12-05 : développement (Opus 5.5, `bmad-dev-story`) : trois captures, README réécrit, G30 et gardes adaptées, `CLAUDE.md` et sites voisins (D8), seize mutations rouges puis vertes ; gate ciblé `binary(textes_coherents)` vert (42), `fmt` et `clippy -p kesh-api` verts ; gate complet Rust à l'orchestrateur. Statut `review`.
- 2026-12-05 : revue de code — P1 (Sonnet) 0/0/2/5, remédiée par l'orchestrateur (langues nuancées, adresse et piège HTTP, version de l'image avant le démarrage, MariaDB à décommenter, URL d'installation aux rappels, G30 voit « Roadmap ») ; P2 ciblée (Haiku) 0/0/2/2, remédiée (« non relues » comme le manuel, réglage `KESH_COOKIE_SECURE` et bonne section, `\b` dans G30) ; P3 ciblée (Sonnet) 0/0/0/1, LOW de texte corrigé et vérifié par grep (« reverse proxy », terme du manuel). **Boucle de revue close.** README approuvé par le Project Lead sur aperçu.
- 2026-12-05 : reprise de `main` après la 77-0 (`a3edf190c`, merge sans rebase), conflits résolus en gardant les deux
  intentions : tableau d'en-tête de `textes_coherents.rs` (G29 puis G30) et corps (bloc G30 puis bloc G29) ;
  `docs/manual/README.md`, `docs/guide-developpeur.md` et `sprint-status.yaml` fusionnés sans conflit. Décision L2 :
  justification de `CLAUDE.md` dans `G29_LECTEURS_AUTORISES` réécrite (la 77-33 le modifie). Numéros de ligne de
  `admin-manual.tex` et `user-manual.tex` cités par la fiche reportés sur les fichiers de chapitre
  (`docs/manual/chapitres.txt`). Gate ciblé `binary(textes_coherents)` vert (44/44), `fmt` vert ; gate complet au push
  à l'orchestrateur. Mutation G29 jouée (AC 9) : les trois lignes de lien de manuel retirées du README rougissent
  G29 (f) (« README.md : dans la liste fermée des lecteurs, mais … ne nommant plus aucun chemin de manuel ») ; un simple
  changement du préfixe `docs/manual/fr/` ne suffit pas, le jeton `user-manual` restant. README restauré et touché, G29 vert.

## Dev Agent Record

### Agent Model Used

Opus 5.5 (`claude-opus-5-5`), 2026-12-05, worktree de la branche `story/77-33-readme`.

### Debug Log References

Journaux sous `kesh-gate-logs/e77/77-33/` (hors dépôt) : `gate-rouge-avant-readme.log`, `gate-vert-readme.log`,
`gate-final.log`, `clippy.log`, `fmt.log`, `mutations/journal.md` et un journal par mutation ; scripts `instance.sh`,
`onboarding.sh`, `ecritures.sh`, `capture.js`, `mutations.sh` ; aperçu rendu `apercu/README.html`.

### Completion Notes List

#### Tâche 0 — relevé

- Base : `origin/main` à `895fa7357`, branche à jour (`git pull --ff-only` : « Déjà à jour »).
- Q1 à Q4 : réponses provisoires de l'orchestrateur (PL10) appliquées telles quelles ; aucune réponse de Guy n'a changé
  depuis la validation.
- `docs/manual/README.md` : les deux lignes touchées sont **117** et 121 (la fiche disait 116 et 121). Les hunks de la
  branche `origin/story/77-0-un-fichier-par-chapitre` sont aux lignes 4, 16, 74 (insertion) et 151 : aucun chevauchement.
  `docs/guide-developpeur.md` : hunks de la 77-0 aux lignes 121 et 219, les miens aux lignes 42 et 68 : aucun
  chevauchement.
- **Ordre d'entrée avec la 77-0** : la PR #1902 est ouverte ; **la 77-33 entre la première** si elle est fusionnée avant.
  G29 n'existe pas dans cette branche : sa mutation (« liens de manuel retirés du README ») passe à la résolution du
  rebase de la 77-0, par celui qui entre le second (D7). Le README garde deux chemins de manuel
  (`docs/manual/fr/user-manual.pdf`, `docs/manual/fr/admin-manual.pdf`), dans des puces, non dans un titre. L2 : la
  justification de `CLAUDE.md` dans `G29_LECTEURS_AUTORISES` de la 77-0 est à réécrire par le second arrivé.

#### AC par AC

| AC | Preuve |
|---|---|
| 1 | `README.md` (267 lignes) : ouverture l. 12-15, capture de l'accueil l. 17-19, « Ce que fait Kesh » l. 35-79 (six groupes de trois ou quatre puces d'une ligne, plus long : 18 mots ; aucun `#N`, aucune version de Kesh), « En images » l. 81-91, « Installer Kesh » l. 93-120, « Documentation » l. 122-127 (deux manuels, guide de l'API, guide du développeur ; ni brochure ni `getting-started.md`), parties techniques l. 129-267 sans numéro de story, d'epic ni de version de Kesh (`grep -nE 'Story|story [0-9]|Epic|v0\.[0-9]' README.md` ne rend que les URL `raw…/v0.24.0/…` de l. 101-102). Plus de « Feuille de route » (G30 d, mutation M09). « QR Bill » : `grep -c 'QR Bill' README.md` = 0. |
| 2 | « Installer Kesh » suit D5 et le § « Méthode recommandée : Docker Compose » (`chapitres/administration/installation.tex` l. 4-103) : téléchargement au tag (l. 20-37 du chapitre), `KESH_JWT_SECRET` et les deux mots de passe MariaDB par `openssl rand -hex 32` (l. 41-47), `docker compose up -d` (l. 81), `/setup` (`frontend/src/routes/setup` ; `chapitres/administration/installation.tex` l. 52, « sans elles, l'administrateur se crée à l'écran /setup »). Phrase de l'image épinglée l. 115-116 ; renvoi au manuel l. 118 ; installation depuis les sources l. 120. Constats E1, E3, M2 et L3 : **issues à ouvrir par l'orchestrateur** (ci-dessous). |
| 3 | `grep -nE 'brochure|releases/download' README.md` : vide. La ligne pour la 77-32 et la dépendance de PL14 sont à D6 (inchangé). |
| 4 | Trois PNG dans `website/img/vitrine/` (mesures ci-dessous), recadrés sans menu, bandeau, en-tête ni pied de page, pris sur la même instance ; recette ci-dessous. |
| 5 | Revue visuelle à pleine taille ci-dessous. |
| 6 | Diff de `CLAUDE.md`, `scripts/prepare-release.sh` (en-tête l. 18-19, rappel l. 349), `docs/manual/README.md` (l. 117, 121), `docs/guide-developpeur.md` (l. 42, 68). `grep -niE 'feuille de route' CLAUDE.md` : vide. `grep -n 'Démarrage rapide' docs/guide-developpeur.md` : vide. Propagation : `git grep -niE 'feuille de route|démarrage rapide|README roadmap'` hors `_bmad-output`, `_bmad`, `CHANGELOG.md` ne rend, avec « README », que G30 elle-même et deux `README.md` de `docs/manual/de|it/` qui visent `_bmad-output` (hors périmètre) ; `website/README.md` l. 18 est à la 77-32. |
| 7 | Relevé phrase par phrase ci-dessous ; aucune phrase sans preuve n'est restée. |
| 8 | Gate ciblé `binary(textes_coherents)` : 42 tests, 42 verts (G2, G4, G4-ter, G5, G7, G18, G19, G25, G26, G30, témoins de G30). G30 a sa ligne au tableau d'en-tête. |
| 9 | Seize mutations, chacune rouge puis verte après restauration et `touch` (tableau ci-dessous). G29 : reportée (Tâche 0). |
| 10 | `binary(textes_coherents)` vert ; gate complet Rust : **à l'orchestrateur, sur le serveur d'exécution** (consigne du prompt). |

#### Images (AC 4, 5)

| Fichier | Taille | Poids | Cadre (sur la page entière 1440 px) |
|---|---|---|---|
| `accueil-graphiques.png` | 1200 × 582 px | 64 478 octets | `-crop 1200x582+232+462` : les cartes « Revenus et dépenses par mois » et « Principaux postes de charges » |
| `bilan.png` | 1168 × 692 px | 89 665 octets | `-crop 1168x692+248+330` : onglets, options, tableaux Actifs, Passifs, Capitaux propres (onglet Bilan) |
| `plan-comptable.png` | 1200 × 1130 px | 127 762 octets | `-crop 1200x1130+232+108` : titre, puis les comptes de « 1 Actifs » à « 2200 TVA due » |

Toutes avec `-strip`, sans `-colors 256` (inutile : chacune sous 204 800 octets).

**Revue visuelle (D9, PL14)**, chaque image ouverte à pleine taille le 2026-12-05 :
- `accueil-graphiques.png` : titres des cartes, « Exercice 2026 », axe des mois, montants, numéros et intitulés de
  comptes du plan PME, « Autres (7) ». Aucun nom, adresse, IBAN, IDE, téléphone ni e-mail. Aucune barre négative,
  aucun « 6940 Différences d'arrondi ».
- `bilan.png` : libellés des onglets et des options, période, numéros et intitulés de comptes, soldes. L'onglet
  « Balance âgée » n'apparaît que par son libellé ; son contenu n'est pas montré. Aucune donnée d'identité.
- `plan-comptable.png` : boutons de la page, numéros, intitulés, classes et rôles de comptes. Aucune donnée d'identité.
- Le nom de la société de démonstration (« Démo SA », en-tête) et le nom d'utilisateur sont **hors cadre**.

#### Recette de prise (D4, L4, L7) — pour la régénération

Scripts dans `kesh-gate-logs/e77/77-33/`, chemins relatifs à ce dossier ; valeurs toutes factices.

1. `instance.sh` — instance jetable, label `kesh.vitrine=77-33`, modèle `scripts/recette-montee.sh` :
   `docker run --rm -d --label kesh.vitrine=77-33 --memory=2g --tmpfs /var/lib/mysql -p 127.0.0.1:3417:3306
   -e MARIADB_ROOT_PASSWORD=… -e MARIADB_DATABASE=kesh -e MARIADB_USER=kesh -e MARIADB_PASSWORD=… mariadb:10.11`, puis
   `docker run --rm -d --label kesh.vitrine=77-33 --network host -e DATABASE_URL=mysql://kesh:…@127.0.0.1:3417/kesh
   -e KESH_HOST=127.0.0.1 -e KESH_PORT=8417 -e KESH_COOKIE_SECURE=false -e KESH_INBOX_DIR=/tmp/inbox
   -e KESH_DOCUMENTS_DIR=/tmp/documents -e KESH_ADMIN_BACKUP_DIR=/tmp/backup -e KESH_ADMIN_USERNAME=vitrine
   -e KESH_ADMIN_PASSWORD=… -e KESH_JWT_SECRET=… -e KESH_SMTP_*=… gcorbaz/kesh:0.24.0`, attente de `/health`
   (`"version":"0.24.0"`).
2. `onboarding.sh` — `POST /api/v1/auth/login` (jeton), puis `POST /api/v1/onboarding/language` `{"language":"FR"}`,
   `/mode` `{"mode":"expert"}`, `/seed-demo` : démo `kesh-seed`, plan PME, « Exercice 2026 » (2026-01-01 au 2026-12-31).
3. `ecritures.sh` — `POST /api/v1/journal-entries` seulement, aucune facture, aucun contact, aucun avoir, aucun arrondi :
   apport en capital (2026-01-03), matériel informatique (2026-01-10), emprunt (2026-02-01) ; de janvier à novembre 2026,
   chaque mois : prestations (3200) et ventes (3000) encaissées en banque, loyer (6000), salaires (5000), charges
   sociales (5700), téléphone (6510), licences (6570), énergie (6400), frais bancaires (6900) ; publicité (6600) sept
   mois, assurances (6300) chaque trimestre, achats de marchandises (4000) trois fois ; trois écritures de caisse et
   d'entretien. Revenus de 11 000 à 18 700 par mois, dépenses de 7 300 à 11 200 ; décembre vide (date de prise : 4
   décembre).
4. `capture.js` — `NODE_PATH=<frontend>/node_modules node capture.js http://127.0.0.1:8417 <sortie>` : Chromium,
   1440 × 900, `fr-CH`, `Europe/Zurich`, thème clair, connexion par l'écran, pages entières de `/`, `/reports` (onglet
   Bilan par défaut) et `/accounts`, avec les boîtes de `<main>` pour le cadre.
5. Recadrage `magick <page>.png -crop <cadre> +repage -strip website/img/vitrine/<nom>.png` (cadres ci-dessus).
6. Démontage : `docker stop <ID>` des deux conteneurs (`docker ps -q --filter label=kesh.vitrine=77-33`), contrôle à
   zéro conteneur ; jeton effacé.

#### Relevé phrase par phrase (AC 7, D3, D9)

Mots comptés à la main, aidé d'un script (code compté pour un mot) : plus longue phrase de la vitrine (l. 12-120),
21 mots (légende l. 19). Preuves au code de `main` (`895fa7357`) ou au manuel ; « lib.rs » désigne
`crates/kesh-api/src/lib.rs`, « admin » `docs/manual/fr/admin-manual.tex`, « user » `docs/manual/fr/user-manual.tex`.

| L. | Phrase | Preuve |
|---|---|---|
| 12 | logiciel de comptabilité suisse pour indépendants, associations et petites entreprises | trois plans livrés, `crates/kesh-core/src/chart_of_accounts/mod.rs` l. 301-303 (PME, association, indépendant) ; user § Bienvenue dans Kesh |
| 13 | partie double, factures avec QR-facture, suit votre banque | écritures équilibrées (user § Écritures comptables) ; `crates/kesh-qrbill/src/lib.rs` l. 1 ; `bank-imports` lib.rs l. 1001 |
| 15 | libre et gratuit ; installé sur votre serveur ; livres enregistrés chez vous | `LICENSE` (EUPL 1.2) ; `docker-compose.yml` (MariaDB locale, volume) ; admin § Installation |
| 19 | légende de l'accueil | capture ; `"/api/v1/reports/homepage-summary"` ; user § Tableau de bord |
| 39 | factures en PDF, QR-facture SIX 2.2 | `"/api/v1/invoices/{id}/pdf"` lib.rs l. 1360 ; `kesh-qrbill/src/lib.rs` l. 1, 12 |
| 40 | envoi par e-mail depuis Kesh | `"/api/v1/invoices/{id}/send-email"` lib.rs l. 956 ; user § Facturation |
| 41 | échéances et rappels | `"/api/v1/invoices/{id}/reminders"` lib.rs l. 1349, `"/api/v1/dunning/reminders"` ; route `/invoices/due-dates` |
| 42 | avoir qui passe son écriture | `"/api/v1/credit-notes"` lib.rs l. 773 ; user § Facturation (avoir, contre-passation) |
| 46 | factures reçues, compte de charge et TVA | `"/api/v1/supplier-invoices"` lib.rs l. 778 (lignes `expenseAccountId`, `vatRate`) ; user § Factures fournisseurs et paiements |
| 47 | documents PDF ou image, QR-facture lue quand il y en a une | `"/api/v1/inbox-import"` lib.rs l. 816 ; `crates/kesh-api/src/qr_decode.rs` ; user `sec:import-factures` (`chapitres/utilisateur/factures-fournisseurs-et-paiements.tex` l. 688-701) |
| 48 | fichier pain.001 importé dans l'e-banking | `"/api/v1/payment-batches/{id}/pain001"` lib.rs l. 1402 ; `crates/kesh-payment` (`pain.001.001.09`) ; user `sec:factures-fournisseurs` |
| 52 | relevés CAMT.053 ou CSV | `crates/kesh-import` ; lib.rs l. 1001 ; user `sec:import-bancaire` ; G20 |
| 53 | rapprochements proposés, acceptés ou refusés un à un | `"/api/v1/reconciliation/proposals"` lib.rs l. 1107, `/accept`, `/reject` ; user `sec:reconciliation` |
| 54 | lettrage, postes ouverts à une date | `"/api/v1/letterings"` lib.rs l. 707 ; `"/api/v1/accounts/{id}/open-items"` lib.rs l. 1301 ; user `sec:lettrage` |
| 58 | partie double, plan PME, indépendant ou association | `chart_of_accounts/mod.rs` l. 301-307 ; user § Plan comptable (« Kesh fournit trois plans comptables », G4) |
| 59 | TVA : taux, TVA sur les factures, rapport par période | `"/api/v1/vat-rates"` ; `crates/kesh-db/src/entities/invoice.rs` l. 85 (`vat_rate`) ; `"/api/v1/reports/vat"` lib.rs l. 1578 |
| 60 | comptes analytiques (immeuble, véhicule, activité) | `"/api/v1/projects"` lib.rs l. 1223 ; user § Comptabilité analytique |
| 61 | plusieurs devises, si activé | `"/api/v1/exchange-rates"` lib.rs l. 1267 ; user `sec:multi-devises` (réglage désactivé par défaut) |
| 65 | tableau de bord : revenus, dépenses, principaux postes | capture ; `homepage-summary` ; user § Tableau de bord |
| 66 | bilan, résultat, balance, journaux, grand livre en PDF ou CSV | `crates/kesh-api/src/routes/reports.rs` `validate_format` l. 273-281 (pdf, csv), appelé par `export_balance_sheet` l. 509, `export_income_statement` l. 648, `export_trial_balance` l. 904, `export_journal_report` l. 962, `export_general_ledger` l. 419 |
| 67 | balance âgée par ancienneté | `crates/kesh-report/src/aged_receivables.rs` l. 1-7 (non échu, 1-30, 31-60, 61-90, 90+ jours) ; export CSV seul (`validate_aged_export_format`), d'où la phrase sans « PDF » |
| 68 | clôture = verrou ; soldes reportés seuls | `"/api/v1/fiscal-years/{id}/close"` lib.rs l. 969 ; user `chapitres/utilisateur/exercices-comptables.tex` l. 67 (« La clôture est un simple verrou… report à-nouveau automatique ») |
| 72 | installé avec Docker sur votre serveur, livres enregistrés | `docker-compose.yml` (image `gcorbaz/kesh`, MariaDB) ; admin § Méthode recommandée |
| 73 | `.keshbackup` ; une sauvegarde chaque jour par défaut | `"/api/v1/admin/full-export"` lib.rs l. 400 ; `"/api/v1/admin/backup-schedule"` lib.rs l. 415 ; admin `chapitres/administration/sauvegarde-et-restauration.tex` l. 18 (« chaque jour, par défaut ») |
| 74 | API, clés lecture seule ou lecture et écriture | `crates/kesh-db/src/entities/api_key.rs` l. 21-42 (`read`, `read-write`) ; `"/api/v1/settings/api-keys"` ; `docs/api-external.md` |
| 75 | serveur MCP : un agent lit, sans rien écrire | admin `sec:mcp` (`chapitres/administration/le-serveur-mcp.tex` l. 4) (« en lecture seule des livres — aucun outil n'écrit dans les livres ») |
| 77 | trois rôles | `crates/kesh-db/src/entities/user.rs` l. 20-26 (Admin, Comptable, Consultation) ; libellé « Administrateur » du catalogue |
| 78 | quatre langues, une par installation | `crates/kesh-i18n/locales/{fr,de,it,en}-CH` ; `crates/kesh-api/src/config.rs` l. 883 (`KESH_LANG`) ; le sélecteur de langue n'est pas promis (#710) |
| 79 | manuels en français | `docs/manual/fr/` seuls rédigés ; `docs/manual/de|it/README.md` (« à compléter ») |
| 85, 89 | légendes du bilan et du plan comptable | captures ; `/reports` onglet « Bilan » ; plan PME (`crates/kesh-seed/src/lib.rs` l. 255, `OrgType::Pme`) |
| 91 | installation de démonstration, données inventées | recette ci-dessus (démo `kesh-seed`, écritures inventées) |
| 95 | Docker, `docker compose`, image `gcorbaz/kesh` | `docker-compose.yml` l. 46 ; admin `chapitres/administration/installation.tex` l. 6 (« Kesh est livré sous forme d'image Docker ») |
| 97-102 | téléchargement au tag | admin `chapitres/administration/installation.tex` l. 20-37 ; URL tenues par G19 |
| 105-106 | secret et deux mots de passe, `openssl rand -hex 32` | admin `chapitres/administration/installation.tex` l. 41-47 ; `.env.example` |
| 107-111 | `docker compose up -d` | admin `chapitres/administration/installation.tex` l. 79-82 |
| 113 | `/setup` crée l'administrateur | `frontend/src/routes/setup` ; admin `chapitres/administration/installation.tex` l. 52 (« sans elles, l'administrateur se crée à l'écran /setup ») |
| 115-116 | fixer `gcorbaz/kesh:X.Y.Z`, sans `v` ; choisir le moment, sauvegarde avant | `docker-compose.yml` l. 46 (`latest`) ; admin `chapitres/administration/mise-a-jour-de-kesh.tex` l. 11 (« image `gcorbaz/kesh:X.Y.Z` … poussées ») ; admin `sec:sauvegarde-avant-maj` ; le manuel ne dit pas de fixer le tag : issue M2 |
| 118 | le manuel donne le détail (HTTPS, NAS, sauvegardes, mises à jour) | admin `sec:reverse-proxy`, Synology (`chapitres/administration/sauvegarde-et-restauration.tex` l. 508), § Sauvegarde et restauration, `sec:mise-a-jour` |
| 120 | installation directe possible depuis les sources, non documentée | `crates/kesh-api/src/lib.rs` l. 290-303 (`static_dir`), `Dockerfile` l. 49-50 ; écart E1 (issue) |
| 124-127 | liens de documentation | fichiers présents : `docs/manual/fr/user-manual.pdf`, `admin-manual.pdf`, `docs/api-external.md`, `docs/guide-developpeur.md` |
| 131-135 | pile technique | `rust-toolchain.toml`, `Cargo.toml` (édition 2024), `frontend/package.json` ; MariaDB 10.7 minimum pour `NATURAL_SORT_KEY` (ancien README, story 33-1b) |
| 141-168 | développement | `docker-compose.dev.yml` (service `mariadb` en tmpfs, `kesh_dev`, service `kesh` sur `127.0.0.1:80`) ; `docs/guide-developpeur.md` § 3 ; `KESH_ADMIN_BACKUP_DIR` et `KESH_BACKEND_URL` repris de l'ancien README (l. 112) |
| 186-190 | workflow Git | `.github/workflows/ci.yml` l. 4, 8 (`push`, `pull_request`) ; `release.yml` l. 5 (`tags`) |
| 206-209 | tests SQLx et droits | `scripts/mariadb-init/01-dev-grants.sql` ; `scripts/check-dev-grants.sh` lancé par `test-fast.sh` |
| 237-244 | une société par installation | `crates/kesh-api/src/auth/jwt.rs` l. 27, 41-51 (`sub`, `role`, `company_id`) ; `docs/MULTI-TENANT-SCOPING-PATTERNS.md` ; G18 (fragment `FK vers \`companies.id\`` gardé mot pour mot) |
| 248-255 | recherche plein texte | `crates/kesh-db/migrations/20260430000001_kf005_fulltext_indexes.sql` ; `docs/search-patterns.md` |
| 259-267 | contribuer, licence | `docs/guide-developpeur.md` ; `LICENSE` |

**Tâche « manuel »** : le README n'énonce aucun refus ni aucune borne. Les deux règles qu'il pose sont au manuel :
la sauvegarde avant mise à jour (admin `sec:sauvegarde-avant-maj`), les rôles (admin `chapitres/administration/premier-demarrage.tex` l. 516-521, tableau des rôles). Le geste de fixer la version de l'image n'y figure pas encore : issue M2.

#### Mutations (AC 9) — `kesh-gate-logs/e77/77-33/mutations/journal.md`

Chaque mutation : appliquée par `mutations.sh`, gate ciblé filtré, restauration `git checkout -- README.md
website/img/vitrine` (et retrait des fichiers ajoutés), `touch` des fichiers, contrôle `git status --porcelain` vide,
gate de contrôle vert.

| # | Mutation | Garde | Muté | Restauré |
|---|---|---|---|---|
| M01 | `![x](website/img/vitrine/absente.png)` ajouté | G30 (a) « image citée absente … absente.png » | rouge | vert |
| M02 | `extra.png` copié dans le dossier | G30 (b) « citée nulle part : extra.png » | rouge | vert |
| M03a | `plan-comptable.png` porté à 204 801 octets | G30 (c) « 204801 octets, 204800 au plus » | rouge | vert |
| M03b | témoin du seuil : 204 800 octets | G30 | **vert** (attendu) | vert |
| M03c | `accueil-graphiques.png` remplacé par un PNG de 1601 px | G30 (c) « 1601 px de large » | rouge | vert |
| M03d | témoin du seuil : 1600 px | G30 | **vert** (attendu) | vert |
| M04 | `<img src="website/img/vitrine/fantome.png">` ajouté | G30 (a) forme `<img>` | rouge | vert |
| M05 | citation de `plan-comptable.png` retirée et fichier supprimé | G30 positif « cite 2 image(s) … 3 attendues » | rouge | vert |
| M06 | `faux.png` (texte) placé et cité | G30 (c) « signature PNG absente » | rouge | vert |
| M07 | dossier `website/img/vitrine` déplacé | G30 panique « illisible : No such file or directory » | rouge | vert |
| M08 | octet 12 de `bilan.png` altéré | G30 (c) « premier bloc autre que IHDR » | rouge | vert |
| M09 | `## Feuille de route` remis | G30 (d) | rouge | vert |
| M10 | `## Ce que fait Kesh` renommé | G2, G5, G7 : les trois rouges, positif absent | rouge | vert |
| M11 | une URL `raw…/v0.24.0/` passée à `v0.23.1` | G19 « réf v0.23.1, attendu v0.24.0 » | rouge | vert |
| M12 | `Voir #123.` ajouté | G7 « références d'issue sans lien : ["#123"] » | rouge | vert |
| M13 | README réduit à 100 lignes | G25 « README.md lu à vide » | rouge | vert |
| — | liens de manuel retirés du README | G29 (77-0) | **reportée** : G29 n'existe pas dans la branche (D7) | — |

#### Gates ciblés, tels qu'ils ont tourné

Tous par `nice -n 19 scripts/mem-guard.sh`, `CARGO_BUILD_JOBS=2`, cible `target/` du worktree.
- Gardes seules, avant le README : `cargo nextest run -p kesh-api --test textes_coherents -E 'binary(textes_coherents)'`
  — 42 tests, 37 verts, 5 rouges attendus (G2, G5, G7, G25, G30 ; témoins de G30 verts).
- Après le README : même commande — 42 tests, 42 verts.
- Final (après `CLAUDE.md` et les mutations) : même commande — 42 tests, 42 verts.
- `cargo fmt --all -- --check` : vert.
- `cargo clippy -p kesh-api --all-targets -- -D warnings` : vert.
- **Non lancés** : gate complet Rust (`cargo test --workspace`, `gate-ci.sh`), clippy du workspace entier, frontend,
  E2E — à l'orchestrateur (PL10, Q4 ; aucun code de production ni frontend touché).

#### Actions demandées à l'orchestrateur

- **Issues à ouvrir** (AC 2) : E1 — écrire au manuel d'administration l'installation depuis les sources, sans Docker
  (le README dira alors où la lire) ; E3 — « Système d'exploitation » du manuel d'administration dit macOS
  « officiellement supporté » puis réserve la production à Linux ; M2 — écrire au manuel d'administration le geste de
  fixer la version de l'image (`gcorbaz/kesh:X.Y.Z` dans `docker-compose.yml`) ; L3 —
  `docs/user-guide/fr/getting-started.md` porte des affirmations de conformité non prouvées (le README ne le lie plus).
- Reporter à la fiche 77-32 la ligne de D6 et la dépendance de PL14 (non modifiée ici).
- `sprint-status.yaml` : ligne `77-33-readme` passée à `review`, une ligne `last_updated` en tête.
- Gate complet Rust sur le serveur d'exécution ; PR vers `main` (Q1), corps avec `refs #1507` ou le mot-clé de fermeture choisi.

#### Écarts à la fiche

- `docs/manual/README.md` : ligne 117, non 116 (relevé de la tâche 0).
- `CLAUDE.md`, premier point de § *Documentation à synchroniser* : le texte de D8, suivi de l'attribution « (décisions
  de Guy des 2026-11-18 et 2026-12-04) », que la règle de `CLAUDE.md` exige pour une décision.
- « Ce que fait Kesh » a **six** groupes (D2 en permet trois à six) : *Voir clair* s'ajoute pour que *Tenir les
  comptes* garde quatre puces ; rôles et langues vont en deux phrases sous la liste. La balance âgée a sa propre puce :
  elle ne s'exporte qu'en CSV.
- Développement : la recette native pose `DATABASE_URL` et `KESH_JWT_SECRET` dans la commande (l'ancien README les
  laissait au `.env`).
- La longueur du tableau `G25_EXCEPTIONS` (16 → 14) a été changée par une substitution `sed` ancrée sur sa ligne,
  non par l'outil d'édition (§ 7 de `docs/agents-orchestration.md`) ; le diff ne porte que ce chiffre.
- G29 : mutation reportée (D7 le prévoit).

### File List

- `README.md` — réécrit (vitrine).
- `website/img/vitrine/accueil-graphiques.png` — neuf.
- `website/img/vitrine/bilan.png` — neuf.
- `website/img/vitrine/plan-comptable.png` — neuf.
- `crates/kesh-api/tests/textes_coherents.rs` — G2, G5, G7 (positif commun `README_POSITIF`), G25 (deux exceptions
  retirées, lignes du motif), G30 et ses témoins, ligne G30 au tableau d'en-tête.
- `CLAUDE.md` — § *Documentation à synchroniser* (D8).
- `scripts/prepare-release.sh` — en-tête et rappel (texte).
- `docs/manual/README.md` — l. 117 et 121.
- `docs/guide-developpeur.md` — l. 42 et 68.
- `_bmad-output/implementation-artifacts/77-33-readme.md` — cette fiche.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` — `77-33-readme: review`.
