# Story 77-1a : Guide de rédaction, gabarit de section, glossaire contrôlé et chapitre pilote de la facturation (#1507)

Status: drafted

*Fiche rédigée le 2026-12-02 (Opus 5.5) selon le gabarit de `bmad-create-story`, worktree `kesh-77-1`, branche
`story/77-1-guide-et-pilote-facturation` partie de `epic/77-documentation-langage-clair` à `98cbc2308` (base `main` :
`34e48cb25`). Epic 77, grand epic par dérogation (`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`).
**Aucune migration, aucun code de production, aucun changement d'API.** Aucune compilation ni aucun gate lancé pour
écrire la fiche ; les mesures citées sont des estimations grossières faites en lecture seule.*

*Découpage : la story 1 de l'epic (D5) reçoit au kickoff une décision de plus, les captures générées (D11). Elle se
scinde en **77-1a** (cette fiche : guide, gabarit, glossaire, mesure, chapitre pilote réécrit) et **77-1b** (outil de
capture, garde des captures, captures du pilote ; fiche `77-1b-captures-generees.md`). Motif : la validation de la 77-1a
est rédactionnelle (phrases, concepts, règles contre le code) ; celle de la 77-1b est technique (harnais de test, base de
démonstration, date figée, garde Rust). Les mêler fait recycler une validation sur deux lentilles. La 77-1a garde le
chapitre pilote, pour que le Project Lead juge le texte sur pièce (D5) sans attendre l'outil de capture ; la 77-1b y
ajoute les captures.*

## Story

En tant qu'utilisateur de Kesh qui lit le manuel pour facturer, relancer un client ou annuler une facture, je veux des
sections courtes qui traitent un seul sujet, avec ce que c'est, comment faire et les règles qui s'appliquent, afin de
trouver la marche à suivre sans relire trois fois une phrase de cent mots.

En tant que rédacteur ou relecteur de la documentation de Kesh, je veux un guide de rédaction, un gabarit, un glossaire et
une mesure outillée, afin que chaque chapitre suivant se réécrive et se contrôle de la même façon.

## Contexte relevé (à `34e48cb25`)

- **Le chapitre pilote** : `\section{Facturation QR Bill}`, `docs/manual/fr/user-manual.tex` lignes **1722 à 2351**
  (630 lignes), jusqu'à `\section{Factures fournisseurs et paiements}` (ligne 2352). Sous-sections actuelles :

  | Ligne | Sous-section | Étiquette |
  |---|---|---|
  | 1724 | Création d'une facture (et l'exemple d'une agence web, 1742) | — |
  | 1759 | Validation d'une facture (paragraphes : arrondi à 5 centimes, montant minimum, comptes des réglages) | — |
  | 1785 | Vos coordonnées sur la facture | `sec:coordonnees-emetteur` |
  | 1815 | Le numéro de client sur la facture | `sec:numero-client` |
  | 1837 | Numérotation des factures | — |
  | 1852 | Génération du PDF avec QR Bill (paragraphe : caractères d'une QR-facture) | — |
  | 1887 | Le PDF émis est figé | `sec:pdf-fige` |
  | 1906 | Envoyer une facture par e-mail (modèles, 1953 ; langue et civilité, 1974) | `sec:envoi-email` |
  | 1988 | Échéancier des factures | — |
  | 2009 | Enregistrer et annuler un règlement (166 lignes) | `sec:reglement-client` |
  | 2175 | Relancer les débiteurs (ce que réclame un rappel, suspendre, historique) | `sec:relances-user` |
  | 2211 | Avoirs et notes de crédit | `sec:avoirs` |
  | 2268 | Supprimer ou dévalider une facture | `sec:suppression-facture` |

- **Densité** (estimation grossière, à remplacer par le script de la story) : environ 490 phrases, médiane 21 mots, la
  plus longue 139 mots, environ 190 phrases au-dessus de 25 mots. Exemple : l'item « Lignes de facture » de la création
  d'une facture tient en un seul `\item` qui mêle sept concepts (types de lignes, commentaire, ordre des lignes,
  accessibilité, taux désactivé, lecture du prix, place sur la page).
- **Les huit étiquettes** du tableau sont citées ailleurs dans le manuel (`\S\ref{…}`, par exemple aux lignes 246, 706,
  980, 1014, 1238, 1277, 1628 du manuel à `34e48cb25`). Elles se conservent.
- **Les captures du chapitre** : cinq appels `\keshscreenshot`, tous sur l'image d'attente (`facture-nouvelle.png`,
  `facture-qrbill.png`, `facture-envoi-email.png`, `facture-echeancier.png`, `rappels-liste.png`). Ils restent tels
  quels dans cette story ; la 77-1b les remplace par des captures générées. Une capture déplacée suit son concept vers
  la partie (b).
- **Le glossaire existant** : l'annexe `\subsection{Glossaire comptable}` du manuel utilisateur (ligne 5820, une liste
  `description` de 34 termes) et le glossaire de traduction `docs/i18n-glossaire.md` (lemmes fr-CH relevés dans les
  catalogues). Le manuel d'administration a son propre `\subsection{Glossaire}` (ligne 4535).
- **Le titre du chapitre** dit « QR Bill » ; le corps dit aussi « QR-facture ». Un terme par notion (D2) : le glossaire
  tranche (proposition : « QR-facture », terme de l'écran fr-CH, à confirmer à l'étape 0 contre le catalogue).
- **Issues de documentation** : aucune des 57 issues ouvertes étiquetées `documentation` (relevé par titre du
  2026-12-02) ne vise ce chapitre. #1264 parle d'un texte d'écran (catalogues i18n), hors périmètre. À recontrôler à
  l'étape 0 : `gh issue list --label documentation --state open --search "facture"`, puis « rappel », « avoir »,
  « règlement », « QR » (lecture seule).
- **Issue peu coûteuse du même module** (règle du 2026-11-26) : **#1782** (P4), le titre des encadrés `keshwarning`
  mesure 3,19:1 sur blanc (`\definecolor{keshWarning}{HTML}{D97706}`, `kesh-style.sty:86`, employé en `coltitle` à la
  ligne 310). Le gabarit touche ce fichier : elle entre dans la story.

## Décisions de la fiche (à confirmer par la validation)

- **F1 — Le guide** vit dans `docs/manual/guide-de-redaction.md`. Markdown : il se lit sur la forge et dans un prompt,
  sans compilation. Il ne se publie pas en PDF.
- **F2 — Le gabarit** : trois macros de partie dans `docs/manual/shared/kesh-style.sty`, et un exemple commenté dans
  `docs/manual/shared/gabarit-section.tex` (non compilé dans les manuels, compilable seul pour la recette) :
  - `\keshconcept` : intertitre non numéroté « Ce que c'est », hors table des matières ;
  - `\keshmiseenoeuvre` : intertitre « Comment faire » ;
  - `\keshregles` : intertitre « Règles et limites » ;
  - un environnement `keshetapes` (liste numérotée, style commun) pour les étapes de la partie (b).

  Les intitulés exacts des trois intertitres se décident à l'étape 0 et s'écrivent au guide. Chaque concept est une
  `\subsection` ; ses trois parties suivent, dans cet ordre. Une partie sans contenu s'écrit quand même, avec une phrase
  qui le dit (« Aucune règle propre à ce sujet. »), pour que la structure se contrôle. Le guide décrit aussi la forme
  du gabarit pour le guide de l'API (Markdown : `###` par partie ; la mise en œuvre y est une requête et sa réponse) et
  pour le manuel d'administration (la mise en œuvre y est une suite de commandes).
- **F3 — Le glossaire** vit dans **un seul fichier source**, `docs/manual/fr/glossaire-comptable.tex`, fait d'entrées
  `\keshterme{terme}{définition}{termes à éviter}`. L'annexe du manuel utilisateur l'inclut par `\input` : le PDF
  affiche le terme et sa définition, pas la troisième colonne. Le script de contrôle lit le même fichier. Pas de copie
  Markdown : une seule source (DRY). Les 34 entrées actuelles s'y reportent sans changer leur sens ; la story ajoute
  celles du chapitre pilote. Chaque terme fr-CH égale le lemme de `docs/i18n-glossaire.md` et le libellé du catalogue
  fr-CH quand l'écran le nomme.
- **F4 — La mesure** : un script `scripts/langage-clair.py` (Python 3, bibliothèque standard seule, lancé par
  `python3 -I`), trois commandes :
  - `mesure <fichier> [--section <étiquette ou titre>]` : découpe en phrases (commandes LaTeX ou Markdown retirées ;
    listings, blocs de code, tableaux de valeurs et URL exclus), compte les mots, rend le nombre de phrases, la médiane,
    le maximum et **chaque phrase au-dessus du seuil avec sa ligne** ; seuils : 20 mots dans une partie (b), 25 ailleurs ;
  - `glossaire <fichier> [--section …]` : chaque terme à éviter trouvé, avec sa ligne et le terme retenu ;
  - `structure <fichier> --section …` : chaque `\subsection` du chapitre porte les trois parties, dans l'ordre.

  Code de sortie non nul dès qu'une phrase dépasse le seuil, qu'un terme à éviter paraît ou qu'une partie manque, dans
  la portée demandée. Tests : `scripts/tests/langage-clair.test.sh`, sur des fixtures écrites pour eux (une phrase à 25
  et à 26 mots, une abréviation « p. ex. » qui ne coupe pas la phrase, un listing ignoré, un terme à éviter dans un
  `\texttt` ignoré, une sous-section sans partie (c)). **La CI lance le script** (décision du Project Lead du
  2026-12-02, D16) sur la seule liste fermée des chapitres réécrits ; cette story y inscrit le chapitre pilote.
- **F5 — Le pilote** se réécrit en place, dans `user-manual.tex`, entre les mêmes bornes. Structure proposée (un concept
  par sous-section ; l'agent la confirme ou l'ajuste à l'étape 0, et l'écrit au Dev Agent Record) :
  1. La facture client et ses états (brouillon, validée, réglée) ;
  2. Créer une facture ;
  3. Les lignes de facture (types, commentaire, ordre, prix, place sur la page) ;
  4. Valider une facture (arrondi à 5 centimes, montant minimum, comptes des réglages) ;
  5. Vos coordonnées sur la facture — `sec:coordonnees-emetteur` ;
  6. Le numéro de client — `sec:numero-client` ;
  7. La numérotation des factures ;
  8. Le PDF et sa QR-facture (caractères admis) ;
  9. Le PDF figé — `sec:pdf-fige` ;
  10. Envoyer une facture par e-mail — `sec:envoi-email` ;
  11. Les modèles d'e-mail, la langue et la civilité du contact ;
  12. L'échéancier ;
  13. Enregistrer un règlement — `sec:reglement-client` ;
  14. Annuler un règlement, solder le reste ;
  15. Envoyer un rappel — `sec:relances-user` ;
  16. Suspendre les rappels d'une facture, leur historique ;
  17. L'avoir — `sec:avoirs` ;
  18. Dévalider ou supprimer une facture — `sec:suppression-facture`.

  L'exemple d'une agence web reste, dans la partie (a) ou (b) de « Créer une facture ». Le chapitre garde son rang et
  son étiquette éventuelle ; son titre suit le glossaire.
- **F6 — Aucune règle ne se perd.** Avant d'écrire, l'agent relève **chaque règle visible** du texte actuel (refus,
  borne, message, effet) dans un tableau du Dev Agent Record : règle, ligne actuelle, section d'arrivée (partie (c)),
  et **son site dans le code** (fichier et ligne, lus au code à la base de la branche). Une règle que le code dément
  ne se recopie pas : l'écart s'écrit au Dev Agent Record et devient une issue `documentation` (à ouvrir par
  l'orchestrateur), ou un bug si le code est faux. Une règle du code que le texte omettait s'ajoute en partie (c)
  (règle du Project Lead du 2026-12-01 : toute règle visible au manuel).
- **F7 — Les mentions de version et d'issue** (« depuis la version 0.17.5 », « (\#710) ») : le chapitre pilote les
  retire toutes (décision du Project Lead du 2026-12-02, D17) ; l'historique reste au `CHANGELOG.md` et dans les notes de
  version. Le guide écrit la règle. Les autres chapitres les gardent jusqu'à leur propre réécriture.

## Critères d'acceptation

- **AC1 — Guide.** `docs/manual/guide-de-redaction.md` existe et dit, chacun avec un exemple avant et après tiré du
  manuel :
  1. le fondement : ISO 24495-1 (langage clair) ;
  2. les seuils chiffrés : 25 mots au plus par phrase de description, 20 au plus par étape de procédure ; un paragraphe
     de cinq phrases au plus (décision du Project Lead du 2026-12-02, D19) ;
  3. une idée par phrase, une action par étape ; la voix active ; l'impératif dans les procédures ;
  4. un terme par notion, tiré du glossaire ; ni tournure idiomatique ni sous-entendu ;
  5. un concept par section et les trois parties (D3), avec ce que chacune contient pour chaque type de document
     (manuel utilisateur, manuel d'administration, guide de l'API) ;
  6. la place des règles visibles : la partie (c), en liste ou en tableau ;
  7. la place des captures : la partie (b), une par tâche, de préférence partielle (D11) ;
  8. la façon de nommer un élément d'écran : son libellé exact du catalogue fr-CH, sous une seule forme typographique ;
  9. les exclusions de la mesure (listings, code, tableaux de valeurs, URL) ;
  10. la façon de mesurer et de contrôler (commandes du script, F4) ;
  11. une ligne qui demande de citer le guide dans chaque prompt de développement et de revue de l'epic (D10).
- **AC2 — Gabarit.** Les trois macros et l'environnement `keshetapes` existent dans `kesh-style.sty`, documentés en
  commentaire ; `docs/manual/shared/gabarit-section.tex` montre une section complète ; `make user` et `make admin`
  compilent sans erreur. Aucune autre section des manuels ne change de rendu (hors #1782 et le pilote).
- **AC3 — Glossaire.** `docs/manual/fr/glossaire-comptable.tex` porte les 34 entrées actuelles, plus chaque notion du
  chapitre pilote (au moins : facture, brouillon, valider, dévalider, avoir, rappel, frais de rappel, règlement, reste
  dû, solder, échéance, échéancier, QR-facture, PDF figé, débiteur, numéro de client, compte de produit), chacune avec
  ses termes à éviter. L'annexe du manuel utilisateur l'inclut par `\input` et rend les mêmes définitions qu'avant pour
  les 34 entrées (comparaison du texte de l'annexe, PDF aplati, avant et après). Chaque terme fr-CH concorde avec
  `docs/i18n-glossaire.md` ; un écart s'écrit au Dev Agent Record.
- **AC4 — Script.** `scripts/langage-clair.py` rend les trois commandes de F4 ; `bash scripts/tests/langage-clair.test.sh`
  passe, et **chaque cas de test a été vu rouge** (le seuil changé à 26, l'exclusion des listings retirée…), consigné.
- **AC5 — Le pilote mesuré.** Sur le chapitre réécrit : `mesure` ne rend **aucune** phrase au-dessus du seuil,
  `glossaire` **aucun** terme à éviter, `structure` **aucune** partie manquante. Toute exception (une citation exacte
  d'un message d'erreur de plus de 25 mots, par exemple) se déclare dans une liste fermée du guide, avec sa raison.
- **AC6 — Un concept par section.** Chaque `\subsection` du chapitre traite un seul concept (F5) ; aucun `\item` ni
  paragraphe n'en mêle deux. La revue le vérifie section par section.
- **AC7 — Aucune règle perdue.** Le tableau de F6 couvre toutes les règles du texte de départ ; chacune est en partie (c)
  du chapitre réécrit, ou écartée avec sa preuve (code qui la dément) ; chacune porte son site dans le code.
- **AC8 — Renvois.** Les huit étiquettes se conservent ; le journal de `make user` ne porte ni « undefined references »
  ni « Rerun » à la dernière passe ; le PDF aplati ne contient pas « ?? ». Les renvois des autres chapitres vers le
  pilote lisent encore juste (une phrase qui renvoie à « l'encadré *Avoir ou dévalidation ?* » nomme un élément qui
  existe).
- **AC9 — Gardes vertes.** `cargo nextest run -E 'binary(textes_coherents)'` (kesh-api) et le test
  `le_manuel_cite_les_taux_poses_par_kesh` (kesh-db, `vat_rates.rs`) sont verts. Points connus :
  - **G12** compte « en commençant par le plus récent » : **8** occurrences à la base, **7** exigées ; une est dans le
    pilote (ligne 2130). La réécriture la garde mot pour mot, ou la garde tombe à 7 sans marge (à déclarer) ;
  - **G4-bis / G4-ter** : les formes « 1100 Débiteurs », « 3000 Ventes », « 3200 Prestations de services » du pilote
    restent justes contre les plans livrés ;
  - **G25** (« compte analytique », jamais « projet »), **G2** (« Paramètres », jamais « Réglages »), **G19** (URL au
    tag), **G26** (aucun nom de tiers ; le guide et le glossaire sont des fichiers publics, lus par la garde).
- **AC10 — Mise en page.** Le nombre d'avertissements « Overfull \hbox » de `make user` ne croît pas (journal avant et
  après) ; aucun listing ni tableau du chapitre n'est coupé par un saut de page (#731 n'est pas réglée ici : relecture
  du PDF).
- **AC11 — #1782.** Le titre des encadrés `keshwarning` atteint un contraste d'au moins 4,5:1 sur blanc (valeur et calcul
  au Dev Agent Record) ; le cadre et le fond gardent leur teinte ou s'y accordent ; les deux manuels recompilent.
- **AC12 — Recette** (hors du dépôt, `kesh-gate-logs/e77/77-1a/`) : le PDF du chapitre **avant** (base `34e48cb25`) et
  **après**, pages extraites du PDF complet d'après la table des matières ; la sortie de `mesure` avant et après ; le
  journal de compilation. Le Project Lead juge le chapitre sur ces pièces (D5) ; la story ne se clôt qu'après son avis,
  et les stories 77-2 et suivantes ne commencent pas avant.
- **AC13 — Aucun PDF commité.** Les PDF régénérés pour la recette ne se commitent pas (`git status` le montre) ; ils se
  régénèrent à la release.

## Tâches

- [ ] **Étape 0** : relire la fiche contre le code à la base de la branche ; recontrôler les issues de documentation du
  chapitre (lecture seule) ; trancher les intitulés des parties et la structure F5 ; relever le tableau des règles (F6).
- [ ] T1 — Écrire le guide (AC1). Commit.
- [ ] T2 — Écrire les macros, l'environnement et l'exemple (AC2) ; corriger #1782 (AC11). Commit.
- [ ] T3 — Écrire le glossaire et brancher l'annexe (AC3). Commit.
- [ ] T4 — Écrire le script et ses tests, rouges d'abord (AC4). Commit au rouge, puis au vert.
- [ ] T5 — Mesurer le chapitre **avant** (recette) ; réécrire le chapitre section par section (AC5 à AC8), un commit
  par groupe de sections.
- [ ] T6 — Gardes (AC9), compilation et mise en page (AC10), recette (AC12). Commit et poussée de la branche à chaque
  étape franchie.

## Gates

Story de documentation : aucun code exécutable de production. Les gardes lisent pourtant les `.tex` :
- `cargo nextest run -E 'binary(textes_coherents)'` et
  `cargo nextest run -p kesh-db -E 'test(le_manuel_cite_les_taux_poses_par_kesh)'`, par `scripts/mem-guard.sh` ;
- `bash scripts/tests/langage-clair.test.sh` ;
- `make -C docs/manual user admin` (copie de travail ; PDF non commités) ;
- au dernier commit, le gate complet n'est pas exigé (aucun binaire ne change hors des tests lus), sauf si une garde
  change : alors gate complet. E2E : sans objet (aucun écran ne change).

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel utilisateur : le chapitre de la facturation (factures, rappels, avoirs) est réécrit en langage clair. Chaque
  section traite un seul sujet, en trois parties : ce que c'est, comment faire, les règles et les limites. Les phrases
  sont courtes et les procédures, numérotées.
- Le glossaire comptable du manuel utilisateur fixe un terme par notion.
- Les encadrés « Attention » des manuels ont un titre plus lisible (#1782).

## Décisions du Project Lead (2026-12-02)

Réponses du Project Lead du 2026-12-02 aux quatre questions de la fiche (fichier d'epic, D16 à D19) :

- **Q1 → D16 — Le script de mesure tourne en CI**, mais il **ne bloque que les chapitres déjà réécrits**, selon une
  **liste fermée** qui croît au fil de l'epic. Cette story pose le branchement, avec le seul chapitre pilote dans la
  liste (F4).
- **Q2 → D17 — Les numéros d'issue sont retirés des manuels**, et les mentions « depuis la version X » quittent le
  corps du texte ; l'historique reste au `CHANGELOG.md` et dans les notes de version. Ce retrait se fait au fil de la
  réécriture de chaque chapitre : ici, le seul chapitre pilote (F7).
- **Q3 → D18 — `CLAUDE.md`** recevra le renvoi au guide et la règle du 2026-12-01, par l'orchestrateur, avec
  l'allègement de `CLAUDE.md`. **Cette story ne modifie pas `CLAUDE.md`.**
- **Q4 → D19 — Un paragraphe compte cinq phrases au plus.** Le seuil s'écrit au guide (AC1) et se mesure (F4).

## Dev Notes

### Modules touchés (règle de splitting) — aucun module de production

Fichiers : `docs/manual/guide-de-redaction.md` (neuf), `docs/manual/shared/kesh-style.sty`,
`docs/manual/shared/gabarit-section.tex` (neuf), `docs/manual/fr/glossaire-comptable.tex` (neuf),
`docs/manual/fr/user-manual.tex` (chapitre pilote et annexe du glossaire), `scripts/langage-clair.py` (neuf),
`scripts/tests/langage-clair.test.sh` (neuf), éventuellement `docs/manual/Makefile` (cible `mesure`) et
`docs/manual/README.md` (une ligne vers le guide). Aucun crate ni domaine du frontend ne change.

### Ce qui doit rester vrai

- Les étiquettes `\label{sec:…}` du chapitre, et le sens de chaque renvoi vers elles.
- Les phrases que les gardes contrôlent (AC9).
- Le manuel d'administration ne change que par le style commun (macros neuves sans effet, #1782).
- Aucun nom de logiciel ou d'entreprise tiers dans les fichiers neufs (G26 les lit ; `docs/` n'est pas exclu).
- Aucune donnée réelle dans les exemples : sociétés, personnes et montants fictifs, comme dans le manuel actuel.

### Prémisses à confirmer à l'étape 0

- Les bornes du chapitre (1722 à 2351) et la liste des renvois vers ses étiquettes, relues à la base de la branche.
- Le libellé fr-CH des écrans et boutons cités (« Créer un avoir », « Rappels », « Échéancier », « Facturer ») dans
  `crates/kesh-i18n/locales/fr-CH/` et le menu `frontend/src/routes/(app)/+layout.svelte` (lignes 107 à 109 à la base).
- Le décompte de G12 (8) et son seuil (7).

### Références

- Décisions : `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (D1 à D11).
- CR : #1507.
- Gardes : `crates/kesh-api/tests/textes_coherents.rs` (table des gardes en tête de fichier) ;
  `crates/kesh-db/src/repositories/vat_rates.rs` (`le_manuel_cite_les_taux_poses_par_kesh`).
- Glossaire de traduction : `docs/i18n-glossaire.md`.
- Montage de la compilation : `docs/manual/README.md`, `docs/manual/Makefile`.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-02 — fiche rédigée (Opus 5.5), statut `drafted` ; scission 77-1a / 77-1b au kickoff (D11).
- 2026-12-02 — décisions du Project Lead du 2026-12-02 inscrites (Q1 à Q4 → D16 à D19) : F4, F7 et AC1 mis à jour.
