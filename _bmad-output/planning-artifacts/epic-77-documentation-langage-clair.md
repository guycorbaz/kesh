# Epic 77 — Documentation en langage clair

*Kickoff du 2026-12-02 (décisions du Project Lead du 2026-12-02). Branche `epic/77-documentation-langage-clair`, partie de
`origin/main` à `34e48cb25`. Porte la CR #1507. **Grand epic par dérogation**, sur plusieurs releases (section
« Dérogation »). **Aucune migration. Aucun code de production. Aucune rupture de l'API.** Documentation seule, plus
l'outillage qui la mesure et la contrôle (scripts, gardes de test, harnais de capture).*

## Objet

Rendre les manuels et le guide de l'API **faciles à lire** : phrases courtes, une idée par phrase, un concept par
section, et chaque règle visible de Kesh écrite au manuel. Le moyen : un guide de rédaction, un gabarit de section en
trois parties, un glossaire comptable contrôlé, une mesure outillée, puis la réécriture chapitre par chapitre. Le texte
s'illustre de captures d'écran générées. L'epic finit par deux fiches aide-mémoire.

## Décisions du Project Lead (2026-12-02)

- **D1** — **L'Epic 77, documentation en langage clair**, s'ouvre. Il porte #1507.
- **D2** — **Le langage clair** suit ISO 24495-1 et des règles mesurables : phrases de 20 à 25 mots au plus, une idée
  par phrase, la voix active, l'impératif pour les procédures, et un glossaire comptable contrôlé (un terme par notion).
- **D3** — **La structure de chaque section** : **un concept par section**, jamais deux concepts mêlés. Chaque section
  suit trois parties :
  - (a) **le concept** : ce que c'est, à quoi il sert, les règles que Kesh applique ;
  - (b) **la mise en œuvre** : des étapes numérotées, une action par étape, à l'impératif ;
  - (c) **les règles et limites** : refus, bornes, messages d'erreur, en liste ou en tableau.

  La règle « toute règle visible au manuel » vit dans la partie (c). Chaque type de document a sa partie « mise en
  œuvre ».
- **D4** — **Le périmètre** : le manuel utilisateur, le manuel d'administration et le guide de l'API
  (`docs/api-external.md`). **La brochure est exclue.** L'ordre : le manuel utilisateur, puis l'administration, puis
  l'API.
- **D5** — **La story 1** : le guide de rédaction, le gabarit de section en trois parties, le glossaire comptable, et
  **le chapitre pilote de la facturation** (factures, rappels, avoirs), réécrit. Le Project Lead le juge sur pièce
  avant la suite.
- **D6** — **Les stories suivantes** : un ou deux chapitres chacune. Leur revue mesure la longueur des phrases, vérifie
  la séparation des concepts et contrôle chaque règle contre le code. Les issues ouvertes de documentation de chaque
  chapitre s'y traitent.
- **D7** — **Les traductions DE, IT et EN** viennent **après** la version française simplifiée.
- **D8** — **Grand epic par dérogation**, sur plusieurs releases. **Exception à « un epic entre dans `main` une seule
  fois »** : chaque chapitre réécrit entre dans une release dès qu'il est prêt, puisque c'est de la documentation seule.
- **D9** — **Deux fiches aide-mémoire** d'une page recto-verso, en **dernière story** :
  - « Les gestes courants » : facture fournisseur, facture client, rappel, import de relevé, rapprochement, écriture ;
    pour chaque geste, le chemin de menu, les étapes clés et un renvoi au manuel ;
  - « Fin de mois et fin d'exercice » : une liste à cocher jusqu'à la clôture.

  Elles sont en LaTeX, au style des manuels, jointes à chaque release en PDF. Chaque ligne renvoie à une section du
  manuel, et la revue vérifie que les chemins de menu existent encore dans le code.
- **D10** — **Dès que le guide existe**, il est cité dans chaque prompt de développement et de revue.
- **D11** — **Illustrer les manuels de captures d'écran, entières ou partielles** (décision du Project Lead du
  2026-12-02, ajoutée au kickoff) :
  - **les captures sont générées**, jamais faites à la main : un script du harnais E2E du frontend les prend sur une
    base de démonstration déterministe (`kesh-seed`), à date figée, en thème clair, et les recadre sur l'élément
    utile (un formulaire, un bouton, un avis) ; elles se régénèrent à chaque release ;
  - **elles se placent dans la partie « mise en œuvre »**, avec parcimonie : une capture par tâche, de préférence
    partielle ;
  - **une garde vérifie** que chaque capture appelée par le manuel existe, et que chaque capture est employée ;
  - **langues** : le français d'abord ; les autres locales se génèrent plus tard avec les traductions, par le même
    script ;
  - **taille** : surveiller le poids du PDF, avec une compression PNG et une résolution bornée ;
  - la story 1 pose l'outil, avec les captures du chapitre pilote de la facturation.

Règle reprise : **toute règle visible s'écrit au manuel** (décision du Project Lead du 2026-12-01, pas encore écrite au
`CLAUDE.md` de `main` ; voir D18). Dans cet epic, elle vit dans la partie (c) de chaque section (D3).

## Décisions du Project Lead sur les questions du lancement (2026-12-02)

Le Project Lead a tranché le 2026-12-02 les dix questions posées au lancement (quatre de ce fichier, quatre de la fiche
77-1a, deux propres à la fiche 77-1b ; la question de la date figée était commune aux deux fichiers).

- **D12 — Le guide de l'API se découpe par taille**, et non chapitre par chapitre : §1 à §6 ensemble, §7 en deux, §8 à
  §10 et « Voir aussi » ensemble (stories 77-26 à 77-29).
- **D13 — La date du serveur pour les captures** se fige par la recette de l'horloge décalée de `docs/testing.md`, sans
  code de production (fiche 77-1b, C2).
- **D14 — Les annexes des deux manuels** tiennent dans une seule story (77-25).
- **D15 — Les traductions DE, IT et EN forment un epic à part**, plus tard, après la version française simplifiée (D7).
  Elles sortent de l'estimation de cet epic.
- **D16 — Le script de mesure tourne en CI**, mais il **ne bloque que les chapitres déjà réécrits**, selon une **liste
  fermée** qui croît au fil de l'epic : chaque story de chapitre y ajoute le sien. Un chapitre hors de la liste n'est ni
  mesuré ni bloqué par la CI. La 77-1a pose le branchement en CI, avec le seul chapitre pilote dans la liste.
- **D17 — Les numéros d'issue sont retirés des manuels.** Les mentions « depuis la version X » quittent le corps du
  texte ; l'historique reste au `CHANGELOG.md` et dans les notes de version. Ce retrait se fait **au fil de la réécriture
  de chaque chapitre**, jamais en un lot sur les chapitres non réécrits.
- **D18 — `CLAUDE.md`** recevra le renvoi au guide de rédaction et la règle du 2026-12-01 (« toute règle visible s'écrit
  au manuel »), ainsi que le geste de D21. C'est le travail de l'orchestrateur, avec l'allègement de `CLAUDE.md` :
  **aucune story de l'epic ne modifie `CLAUDE.md`**.
- **D19 — Un paragraphe compte cinq phrases au plus.** Le seuil s'écrit au guide et se mesure par le script.
- **D20 — Les captures** font au plus **1600 pixels de large** et **200 Ko** chacune.
- **D21 — La régénération des captures** entre dans la liste des gestes de chaque release (écrite au `CLAUDE.md` par
  l'orchestrateur, D18).

## Inventaire du périmètre (relevé du 2026-12-02 à `34e48cb25`)

Les deux manuels sont de classe `article` : leur niveau « chapitre » est `\section`. `grep -n '\\chapter'
docs/manual/fr/*.tex` ne rend **rien** ; l'inventaire se fait par `grep -n '^\\section{'`. Le guide de l'API se découpe
en parties `## N.`. Les lignes sont celles du source, à titre d'ordre de grandeur.

**Manuel utilisateur** (`docs/manual/fr/user-manual.tex`, 5934 lignes) — **25 chapitres** :

| # | Chapitre | Lignes |
|---|---|---|
| U1 | Bienvenue dans Kesh | 28 |
| U2 | Premiers pas | 139 |
| U3 | Onboarding | 60 |
| U4 | Tableau de bord | 146 |
| U5 | Gestion de votre compte | 32 |
| U6 | Plan comptable | 316 |
| U7 | Écritures comptables | 418 |
| U8 | Exercices comptables | 145 |
| U9 | Comptabilité multi-devises | 279 |
| U10 | Carnet d'adresses (contacts, catalogue produits, conditions de paiement) | 110 |
| U11 | **Facturation QR Bill** (pilote) | 630 |
| U12 | Factures fournisseurs et paiements | 867 |
| U13 | Comptes bancaires | 195 |
| U14 | Import bancaire | 603 |
| U15 | Réconciliation bancaire | 363 |
| U16 | Lettrage et postes ouverts | 200 |
| U17 | Rapports comptables | 630 |
| U18 | Comptabilité analytique | 100 |
| U19 | Exports de souveraineté | 125 |
| U20 | Isolation des données par société | 18 |
| U21 | Traçabilité (journal d'audit) | 149 |
| U22 | L'agent IA et le serveur MCP | 58 |
| U23 | FAQ et dépannage utilisateur | 113 |
| U24 | Conseils d'utilisation au quotidien | 45 |
| U25 | Annexes | 117 |

**Manuel d'administration** (`docs/manual/fr/admin-manual.tex`, 4577 lignes) — **15 chapitres** :

| # | Chapitre | Lignes |
|---|---|---|
| A1 | À propos de ce manuel | 41 |
| A2 | Présentation de Kesh | 47 |
| A3 | Prérequis système | 101 |
| A4 | Installation | 499 |
| A5 | Configuration | 555 |
| A6 | Premier démarrage | 517 |
| A7 | Sauvegarde et restauration | 968 |
| A8 | Mise à jour de Kesh | 835 |
| A9 | Sécurité | 186 |
| A10 | Le serveur MCP | 312 |
| A11 | Monitoring et logs | 140 |
| A12 | Conformité légale suisse | 102 |
| A13 | Dépannage | 101 |
| A14 | Maintenance | 60 |
| A15 | Annexes | 82 |

**Guide de l'API** (`docs/api-external.md`, 1779 lignes) — **12 parties** : §1 Vue d'ensemble, §2 Authentification,
§3 Créer et gérer ses clés, §4 Portées, §5 URL de base et périmètre, §6 Exemples (ensemble ≈ 225 lignes) ; **§7
Ressources disponibles (≈ 1370 lignes)** ; §8 Sécurité, §8 bis Sémantique du `PUT`, §9 Limitations connues, §10 Gestion
des erreurs, « Voir aussi » (ensemble ≈ 185 lignes).

**Total : 52 chapitres** (25 + 15 + 12).

Mesure de départ du pilote (estimation grossière, découpage aux ponctuations fortes, commandes LaTeX retirées, au
2026-12-02) : le chapitre Facturation compte environ 490 phrases, médiane 21 mots, la plus longue 139 mots, **environ
190 phrases au-dessus de 25 mots**. Le manuel utilisateur entier : environ 3660 phrases, environ 1470 au-dessus de 25
mots, la plus longue 379 mots. Le script de la story 77-1a remplacera cette estimation par une mesure reproductible.

Captures : le manuel utilisateur appelle **48 captures** par la macro `\keshscreenshot` (d'où deux `\includegraphics`
seulement, dans la définition de la macro) ; **23 PNG** existent dans `docs/manual/fr/screenshots/` ; **25 appels**
retombent sur `_placeholder.png`, marqués `% TODO capture`. Le dossier pèse 2,2 Mo ; le PDF du manuel utilisateur,
2,8 Mo. Le chapitre Facturation appelle cinq captures, toutes en attente :
`facture-nouvelle.png`, `facture-qrbill.png`, `facture-envoi-email.png`, `facture-echeancier.png`,
`rappels-liste.png`. Aucun outil ne génère les captures existantes.

## Section de lancement

- **Fichiers et modules touchés** :
  - `docs/manual/fr/user-manual.tex`, `docs/manual/fr/admin-manual.tex`, `docs/api-external.md` (réécriture) ;
  - `docs/manual/shared/kesh-style.sty` (macros du gabarit, story 77-1a) ;
  - `docs/manual/guide-de-redaction.md` et `docs/manual/glossaire.md` (neufs, story 77-1a) ;
  - `scripts/` : la mesure des phrases et le contrôle du glossaire (77-1a), le lancement des captures (77-1b) ;
  - `frontend/tests/` : le script de capture, hors des specs E2E (77-1b) ;
  - `crates/kesh-api/tests/` : `manuels_fr()` qui lit le glossaire inclus (77-1a) et la garde des captures (77-1b) —
    fichiers de test seulement ;
  - `.github/workflows/ci.yml` (une étape du job `backend`) et `docs/ci.md` : la mesure en CI (77-1a, D16) ;
  - `docs/manual/langage-clair.toml` (liste fermée des chapitres contrôlés et exceptions, 77-1a) et
    `docs/manual/captures.json` (manifeste des captures, 77-1b) ;
  - `docs/manual/fr/screenshots/` : captures générées ;
  - `docs/manual/Makefile` : cibles de mesure et de captures, si la fiche le retient ;
  - les aide-mémoire, `docs/manual/fr/aide-memoire-*.tex` (dernière story).
- **Aucune migration.** **Aucun code de production** : ni `crates/*/src`, ni `frontend/src`. Une story qui en
  découvrirait le besoin le dit au Project Lead et sort ce besoin en issue ou en CR, sans l'écrire.
- **Aucune rupture de l'API** : le guide change de forme, non de contrat.
- **Release visée** : le pilote (77-1a) pour la release du vendredi **2026-12-11** au plus tôt, s'il est jugé ; puis un
  à quatre chapitres par release (section « Dérogation »). Numéro attribué au tag ; documentation seule : `c` monte.
- **Dépendances** : aucune en amont. **Recouvrement à arbitrer** : tout epic qui touche un manuel ou le guide de l'API
  (règle « toute règle visible au manuel ») écrit dans les mêmes fichiers. Le second arrivé résout en gardant les deux
  intentions ; un chapitre réécrit par l'Epic 77 reçoit les ajouts des autres epics **dans sa forme nouvelle** (partie
  (c) en premier lieu). Les fichiers communs (`sprint-status.yaml`, compteurs des gardes) suivent le tableau du
  `CLAUDE.md`.
- **Issues** : #1507 (CR, le porteur). Les issues ouvertes étiquetées `documentation` (57 au 2026-12-02, `gh issue list
  --label documentation`) se répartissent par chapitre à la fiche de chaque story, après contrôle de couverture. Ne
  relèvent pas de l'epic : les issues qui visent des fiches BMAD, des commentaires de code, le README ou les catalogues
  i18n (par exemple #1264, texte d'écran).
- **Brochure** : exclue (D4). Ses phrases ne sont ni mesurées ni réécrites.

## Découpage en stories

Règle : un ou deux chapitres par story (D6), dans l'ordre de D4. Les chapitres très longs (plus de 800 lignes)
peuvent se scinder à la fiche, par la règle de splitting. Les clés ci-dessous sont provisoires jusqu'à la fiche.

| Story | Contenu | Chapitres |
|---|---|---|
| **77-0-un-fichier-par-chapitre** | un fichier `.tex` par chapitre, manuels utilisateur (25) puis d'administration (15), par `\input` ; preuve d'identité du PDF par script, gardes adaptées ; **avant toute autre story qui touche le manuel** (décision du Project Lead du 2026-12-03) | — |
| **77-1a-guide-gabarit-glossaire-pilote** | guide de rédaction, gabarit en trois parties, glossaire (dans l'annexe existante), **chapitre pilote Facturation réécrit** ; le script de mesure n'y est qu'un outil | U11 |
| **77-1b-captures-generees** | outil de capture, garde des captures, captures du chapitre pilote ; dépend de la 77-1a | U11 (captures) |
| **77-1c-outillage-langage-clair** | script de mesure complet et testé, liste fermée en CI (D16), contrôle automatique des versions et des issues (D17), règles de mesure fines ; part de la 77-1a fusionnée | — |

*Découpage du 2026-12-02 (Project Lead, règle de splitting préventif) : la validation de la fiche 77-1a recyclait ses
défauts dans l'outillage seul (3 MEDIUM en P2 et en P3, deux sur trois nés des corrections précédentes) ; l'outillage
passe à la 77-1c, et la 77-1a garde la rédaction. Le glossaire reste dans l'annexe du manuel, sans fichier `.tex` neuf, ce
qui évite de toucher `manuels_fr()`, G4-bis et G25. L'epic compte ainsi une story de plus (estimation : 33 stories, voir
ci-dessous).*
| 77-2 | Bienvenue, Conseils d'utilisation au quotidien | U1, U24 |
| 77-3 | Premiers pas, Onboarding | U2, U3 |
| 77-4 | Tableau de bord, Gestion de votre compte | U4, U5 |
| 77-5 | Plan comptable | U6 |
| 77-6 | Écritures comptables | U7 |
| 77-7 | Exercices comptables, Comptabilité multi-devises | U8, U9 |
| 77-8 | Carnet d'adresses, Comptes bancaires (U10 mêle trois concepts : contacts, catalogue, conditions de paiement ; à séparer en sections) | U10, U13 |
| 77-9 | Factures fournisseurs et paiements (scission possible) | U12 |
| 77-10 | Import bancaire | U14 |
| 77-11 | Réconciliation bancaire, Lettrage et postes ouverts | U15, U16 |
| 77-12 | Rapports comptables | U17 |
| 77-13 | Comptabilité analytique, Exports de souveraineté | U18, U19 |
| 77-14 | Isolation des données par société, Traçabilité | U20, U21 |
| 77-15 | L'agent IA et le serveur MCP, FAQ et dépannage | U22, U23 |
| 77-16 | À propos de ce manuel, Présentation de Kesh | A1, A2 |
| 77-17 | Prérequis système, Installation | A3, A4 |
| 77-18 | Configuration | A5 |
| 77-19a, 77-19b | Premier démarrage, scindée le 2026-12-12 sur décision de Guy : premier accès (77-19a), e-mail et rappels (77-19b) | A6 |
| 77-20 | Sauvegarde et restauration (scission possible) | A7 |
| 77-21 | Mise à jour de Kesh (scission possible) | A8 |
| 77-22 | Sécurité, Le serveur MCP | A9, A10 |
| 77-23 | Monitoring et logs, Conformité légale suisse | A11, A12 |
| 77-24 | Dépannage, Maintenance | A13, A14 |
| 77-25 | Annexes des deux manuels | U25, A15 |
| 77-26 | Guide de l'API : §1 à §6 (parties courtes, groupées par taille) | API §1–§6 |
| 77-27 | Guide de l'API : §7, première moitié des ressources | API §7 |
| 77-28 | Guide de l'API : §7, seconde moitié des ressources | API §7 |
| 77-29 | Guide de l'API : §8 à §10 et « Voir aussi » | API §8–§10 |
| 77-30 | Les deux fiches aide-mémoire (D9) | — |
| 77-31 | Story de solde de l'epic | — |
| 77-32 | Vitrine : page d'accueil du site, feuille de route du site, brochure (décisions du Project Lead du 2026-12-04 ; touche la brochure malgré D4) ; dépend de la 77-33 | — |
| 77-33 | README en vitrine (découpée de la 77-32 le 2026-12-04, passe en premier ; réécrit des règles de `CLAUDE.md` malgré D18, décision du Project Lead du 2026-12-04) | — |

**Estimation : 34 stories** (77-0, 77-1a, 77-1b et 77-1c, 28 stories de chapitres, les aide-mémoire, la solde), **35 environ** si
les trois chapitres les plus longs (U12, A7, A8) se scindent. Le guide de l'API ne suit pas la règle « un ou deux
chapitres » à la lettre : ses parties §1 à §6 sont courtes, et §7 compte à lui seul environ 1370 lignes ;
il se découpe par taille (D12). Les annexes des deux manuels tiennent dans la seule 77-25 (D14). Les traductions DE, IT
et EN ne sont pas des stories de cet epic : elles forment un epic à part, plus tard (D15).

Les captures (D11) des chapitres suivants entrent dans la story de chaque chapitre, par l'outil de la 77-1b : une
capture par tâche, de préférence partielle.

## Dérogation

**Raison.** L'epic réécrit 52 chapitres, environ 12 300 lignes de source, avec une revue par chapitre qui mesure les
phrases, vérifie la séparation des concepts et contrôle chaque règle contre le code. Il ne tient ni dans la borne de six
stories ni dans une release. Le découper en une quinzaine d'epics de deux à trois stories multiplierait les kickoffs et
les fichiers d'epic sans rien gagner : toutes les stories suivent le même guide, le même gabarit et la même revue.

**Nombre de releases estimé : 9** (fourchette de 7 à 11). Base : 32 stories ; trois à quatre stories de chapitre par
release planifiée du vendredi, en parallèle des autres epics ; une release sans le Project Lead ne part pas. Calendrier
indicatif : le pilote à la release du 2026-12-11 au plus tôt, après le jugement du Project Lead (D5) ; le manuel
utilisateur sur quatre à cinq releases ; l'administration sur deux à trois ; l'API et les aide-mémoire sur deux. Les
traductions (D7) n'entrent pas dans cette estimation : elles relèvent d'un epic ultérieur.

**Exception à « un epic entre dans `main` une seule fois »** (D8). Chaque chapitre réécrit entre dans une release dès
qu'il est prêt, sans attendre la fin de l'epic. Procédure :

1. une story close se fusionne dans `epic/77-documentation-langage-clair`, comme toute story ;
2. à la coupure du vendredi, la branche de release fusionne l'epic **dans son état du moment** : seules des stories
   closes y sont, chacune revue et mesurée ; un chapitre à moitié réécrit n'y est jamais ;
3. après le squash de la release dans `main`, la branche d'epic **reprend `main` aussitôt**
   (`git rebase --onto origin/main <ancien sommet intégré> epic/77-documentation-langage-clair`, comme la PR d'un
   contributeur), pour éviter les faux conflits du squash ; les stories en cours reprennent l'epic ;
4. l'epic garde l'état `in-progress` jusqu'à sa dernière story ; ses issues entrent au milestone de la release qui
   porte leur chapitre, non à « Plus tard ».

Ce qui reste de la règle : les gates de la release (gate complet et E2E complet) se rejouent sur l'ensemble intégré,
comme pour tout epic ; une story de l'Epic 77 qui change une garde de test (`crates/kesh-api/tests/`) ou le harnais de
capture passe le gate complet de la story avant sa clôture. Les PDF ne se commitent jamais dans `epic/…` ni dans
`story/…` : ils se régénèrent à la release.

### Dérogation datée du 2026-12-04 : la 77-0 entre seule dans `main`

Décision du Project Lead du 2026-12-04 (Q1 de la fiche 77-0). La 77-0 (un fichier `.tex` par chapitre) est une seconde
dérogation : elle entre **seule** dans `main`, avant les autres epics, alors que l'Epic 77 reste un grand epic dans sa
branche. `story/77-0` part de `main` au tag v0.24.0 et sa PR va directement vers `main` ; les autres epics qui touchent
les manuels reprennent ensuite `main` et reportent leurs changements par la procédure de la fiche (D15). La branche
`epic/77` reprend `main` après la fusion, avec les fiches 77-1b et 77-1c. Si autre chose touche les manuels dans `main`
avant cette fusion, on relance la coupe sur le nouveau `main` et l'on rejoue la preuve d'identité.

## Livraison au fil des releases (décisions du Project Lead du 2026-12-03)

Chaque release porte les chapitres réécrits qui sont prêts, même si le manuel n'est pas fini. Quatre règles :

1. **L'unité est le chapitre.** Un chapitre entre dans une release quand sa boucle de revue est close et son gate
   vert. Un chapitre à moitié réécrit n'entre jamais.
2. **Deux sortes de marques, selon le problème :**
   - un **contenu faux ou douteux** (une règle qui ne correspond plus au code) reçoit un encadré visible
     « À revoir », à l'endroit en cause, pour que le lecteur le voie ;
   - une **rédaction ancienne** (style, phrases longues, captures manquantes) ne reçoit pas d'encadré par paragraphe.
     Une note unique en tête de chaque manuel liste les chapitres déjà réécrits ; elle se met à jour à chaque release.
     Le détail reste en commentaires LaTeX (invisibles au PDF) et dans les fiches.
3. **Le glossaire vaut dès qu'un terme y entre.** Quand un chapitre réécrit fixe ou change un terme, les chapitres
   anciens qui l'emploient reçoivent la même correction ponctuelle, dans la même release, sans être réécrits.
4. **Les mentions « depuis la version X » des chapitres anciens** disparaissent avec leur réécriture, pas en un lot à
   part.

## Contrôle commun à toutes les stories

- Le **guide de rédaction** (`docs/manual/guide-de-redaction.md`, dès la 77-1a) est cité dans chaque prompt de
  développement et de revue (D10), avec le manuel (`CLAUDE.md` § *Le prompt d'une passe doit NOMMER le manuel*).
- Chaque story de chapitre ajoute son chapitre à la **liste fermée** des chapitres que la CI mesure et bloque (D16).
- Chaque chapitre réécrit perd ses numéros d'issue et ses mentions « depuis la version X » (D17) ; les autres chapitres
  les gardent jusqu'à leur propre réécriture.
- Un paragraphe compte cinq phrases au plus (D19) ; une capture, 1600 pixels de large et 200 Ko au plus (D20).
- Aucune story ne modifie `CLAUDE.md` (D18).
- La revue de chaque story exerce trois axes obligatoires : la **mesure** (script de la 77-1a, seuils du guide), la
  **séparation des concepts** (une section, un concept ; parties (a), (b), (c) présentes), et **chaque règle contre le
  code** (partie (c) : refus, bornes, messages, lus au code avec fichier et ligne).
- Les gardes de `crates/kesh-api/tests/textes_coherents.rs` qui lisent les manuels restent vertes : G2, G4-bis,
  G4-ter, G12, G18, G18-bis, G19, G20, G22, G23, G25, G26, G27 ; une réécriture qui déplace une phrase contrôlée garde
  son contenu, ou la garde change dans la même story, avec sa preuve.
- Les étiquettes `\label{sec:…}` existantes se conservent : d'autres sections les citent.
- **Recette** : le PDF du chapitre avant et après, et la mesure avant et après, déposés dans
  `kesh-gate-logs/e77/<story>/`, hors du dépôt.

## Questions pour le Project Lead

Aucune question ouverte : les dix questions du lancement sont tranchées (D12 à D21, décisions du 2026-12-02).
