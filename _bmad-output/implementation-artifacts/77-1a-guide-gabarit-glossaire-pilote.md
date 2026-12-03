# Story 77-1a : Guide de rédaction, gabarit de section, glossaire et chapitre pilote de la facturation (#1507)

Status: done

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

*Nouveau découpage du 2026-12-02 (Project Lead) : l'outillage de la mesure (script complet et testé, liste fermée en CI,
contrôle automatique des versions et des issues, règles fines) part à la **77-1c** (`77-1c-outillage-langage-clair.md`).
La 77-1a garde la rédaction : guide, gabarit, glossaire (dans l'annexe existante), chapitre pilote. Voir la section
« Découpage du 2026-12-02 » ; les sections de validation P1 à P3 restent telles, pour l'historique, et lisent la fiche
d'avant le découpage.*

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
  `description` de 33 termes) et le glossaire de traduction `docs/i18n-glossaire.md` (lemmes fr-CH relevés dans les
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

  **Forme technique, relevée contre `kesh-style.sty`** (validation P1) : les manuels sont de classe `article` ; le
  chapitre est un `\section`, le concept un `\subsection` (`\titleformat` lignes 136 à 147 ; `secnumdepth` par défaut :
  le `\subsubsection` est numéroté). Les trois intertitres se bâtissent sur **`\subsubsection*`** (non numéroté, hors
  table des matières et hors signets, style `\titleformat{\subsubsection}` existant), ce qui réserve ce niveau aux
  parties : un `\subsubsection` numéroté ne paraît plus dans un chapitre réécrit (le `\subsubsection{Le PDF émis est
  figé}` du pilote devient un `\subsection`, son étiquette `sec:pdf-fige` gardée). `keshetapes` se déclare par
  `\newlist{keshetapes}{enumerate}{1}` d'`enumitem` (chargé ligne 20), avec son propre `\setlist[keshetapes]` aligné
  sur `\setlist[enumerate,1]` (lignes 359 à 365), qu'il n'hérite pas. `\keshterme` (F3) s'y ajoute. Le style est partagé
  par les trois documents : `make brochure` doit compiler aussi (macros neuves sans effet sur elle).
  `gabarit-section.tex` se compile seul depuis `docs/manual/shared/` (`\usepackage{kesh-style}` y résout ; le logo de
  `\keshcover` n'y sert pas) et n'appelle pas `\keshscreenshot`, défini dans le préambule du manuel utilisateur
  jusqu'à la 77-1b.

  Les intitulés exacts des trois intertitres se décident à l'étape 0 et s'écrivent au guide. Chaque concept est une
  `\subsection` ; ses trois parties suivent, dans cet ordre. Une partie sans contenu s'écrit quand même, avec une phrase
  qui le dit (« Aucune règle propre à ce sujet. »), pour que la structure se contrôle. Le guide décrit aussi la forme
  du gabarit pour le guide de l'API (Markdown : `###` par partie ; la mise en œuvre y est une requête et sa réponse) et
  pour le manuel d'administration (la mise en œuvre y est une suite de commandes).
- **F3 — Le glossaire reste dans l'annexe existante du manuel utilisateur** (`\subsection{Glossaire comptable}`,
  `user-manual.tex`), **sans nouveau fichier `.tex`** (décision de la fiche du 2026-12-02, au découpage ; voir
  « Découpage du 2026-12-02 »). Chaque entrée devient `\keshterme{terme}{définition}{termes à éviter}` (macro définie
  dans `kesh-style.sty`, qui rend `\item[terme] définition` dans l'environnement `description` de l'annexe ; les termes
  à éviter se séparent par `;`) : le PDF affiche le terme et sa définition, pas la troisième colonne. Le script de
  mesure lit l'annexe par son étiquette, que la story pose (`\label{sec:glossaire-comptable}`, neuve). Pas de copie
  Markdown : une seule source (DRY). Les **33** entrées actuelles (`grep -c '\\item\['` sur l'annexe, à `34e48cb25`)
  s'y reportent sans changer leur sens ni leur texte (leurs mentions de version restent jusqu'à la 77-25, D17) ; la
  story ajoute celles du chapitre pilote. **Trois notions du pilote ont déjà leur entrée** (validation P3) : `Avoir
  (note de crédit)`, `Échéance` et `QR Bill`. Elles ne se dédoublent pas (un terme par notion, D2) : `Avoir` et
  `Échéance` gardent leur définition et reçoivent leur troisième colonne (« note de crédit » passe en terme à éviter de
  « avoir », ou reste un synonyme annoncé, choix écrit au Dev Agent Record) ; l'entrée `QR Bill` devient `QR-facture`,
  sa définition gardée, « QR Bill » passé en terme à éviter, et la définition de `QR-IBAN` dit « QR-facture » au lieu de
  « QR Bill ». Ces trois ou quatre entrées sont les **seules** exceptions de la comparaison « avant et après » de l'AC3,
  listées au Dev Agent Record avec leur texte avant et après. Chaque terme fr-CH égale le lemme de
  `docs/i18n-glossaire.md` et le libellé du catalogue fr-CH quand l'écran le nomme (le catalogue fr-CH dit
  « QR-facture » : 38 lignes, aucune « QR Bill » dans une valeur).
  - **Conséquences du choix de l'annexe**, à contrôler par la story :
    1. **Aucune garde de `textes_coherents.rs` ne change.** Le glossaire reste dans `user-manual.tex` : `manuels_fr()`
       (qui exige trois `.tex` portant chacun `\begin{document}`), G4-bis (numéros de compte en exemple), G25
       (« compte analytique », jamais « projet » ; seuil de 100 lignes par document) et les 15 sites qui nomment
       `user-manual.tex` en dur le lisent comme avant. L'agent le **vérifie** (`grep -n 'user-manual.tex'
       crates/kesh-api/tests/textes_coherents.rs`, 20 lignes à `34e48cb25`) et l'écrit au Dev Agent Record. **Le
       changement de ces gardes si le glossaire devient un jour un fichier à part passe à la 77-1c** (C3 de cette fiche).
    2. **Le `Makefile` ne change pas** : l'annexe est dans le `.tex` principal, déjà dépendance de
       `fr/user-manual.pdf`.
    3. **La troisième colonne ne porte aucun terme qu'une garde interdit** (validation P3) : l'annexe est lue par les
       gardes négatives de `manuels_fr()` (G2 « Réglages », G5 « dossier surveillé », G20, et G4 « Sterchi », « KMU »),
       par G25 (« projet », toute casse) et par G26 (noms de tiers). Un tel terme écrit comme « à éviter » les ferait
       rougir. Il ne s'y écrit donc pas : le guide (AC1, point 4) dit que ces termes sont interdits par la garde qu'il
       nomme, et la garde suffit à le contrôler. Aucune entrée du pilote (AC3) n'en appelle à `34e48cb25`.
    4. Le **manuel d'administration** a son propre `\subsection{Glossaire}` (`admin-manual.tex:4535`, 13 entrées), qui
       répète deux notions du glossaire comptable : « Journal d'audit (angl. audit log) » et « QR Bill ». Ce second
       glossaire reste hors de la story (annexes : 77-25, D14) ; l'écart (« QR Bill » contre « QR-facture ») s'écrit au
       Dev Agent Record et se règle à la 77-25.
- **F4 — La mesure est un simple outil** (découpage du 2026-12-02) : un script `scripts/langage-clair.py` (Python 3,
  bibliothèque standard seule, lancé par `python3 -I`), avec les commandes `mesure`, `glossaire` et `structure` et les
  règles de base (seuil de 25 mots par phrase, 20 par étape, cinq phrases par paragraphe, termes à éviter, parties
  présentes), **sans CI, sans garde, sans fichier de données ni suite de tests**. Il sert à écrire le chapitre pilote :
  les chiffres **avant** et **après** (nombre de phrases, médiane, maximum, phrases au-dessus du seuil) s'écrivent au
  Dev Agent Record. **Le script complet et testé, le fichier `docs/manual/langage-clair.toml`, l'étape de CI et les
  règles de mesure fines** (listes, séquences de contrôle, accolades imbriquées, guillemets, légende de capture)
  sont ceux de la **77-1c**, qui part de cette story fusionnée. Les phrases que le script de base compte à tort
  (listes, abréviations, citations) se **relisent à la main** et se notent au Dev Agent Record, sans bloquer.
  **Dérogation assumée à « tout ce qui se teste se teste »** (validation P4) : le script de base n'a aucun test, car la
  77-1c le remplace par la version testée ; il ne rend aucun verdict (ni garde ni CI) et ne sert qu'à chiffrer. Pour que
  ses chiffres ne reposent pas sur lui seul, l'agent **recoupe** le chiffre « avant » par une seconde méthode
  indépendante (dix phrases tirées au hasard, mots comptés par `wc -w`) et l'écrit au Dev Agent Record.
  *Le texte de la fiche d'avant le découpage, qui décrivait ces règles, est repris dans la 77-1c (C1 à C5) et reste lu
  dans les sections de validation ci-dessous.*
  - **Identification du chapitre** : par étiquette, jamais par titre (le titre du pilote change, F5). Le
    `\section{Facturation QR Bill}` n'a **aucune** étiquette à `34e48cb25` : la réécriture lui en pose une,
    `\label{sec:facturation}` (neuve, sans effet sur les renvois existants), que la 77-1c emploie.
  - **Structure vérifiée par la commande `structure`** : chaque `\subsection` porte `\keshconcept`, `\keshmiseenoeuvre` et
    `\keshregles`, dans cet ordre, une fois chacun ; ni `\subsubsection` ni `\paragraph{…}` (le pilote emploie ce
    dernier **sept fois** à `34e48cb25`, lignes 1772, 1774, 1776, 1871, 2189, 2203 et 2209 : titres en continu à
    remplacer) ; un `\keshscreenshot` hors de la partie (b) est une erreur (D11).
- **F5 — Le pilote** se réécrit en place, dans `user-manual.tex`, entre les mêmes bornes. Structure proposée (un concept
  par sous-section ; l'agent la confirme ou l'ajuste à l'étape 0, et l'écrit au Dev Agent Record) :
  1. La facture client et ses états (brouillon, validée, payée ; « Partiellement payée » à l'écran) ;
  2. Créer une facture (client choisi dans la liste, dates, remarques ; le compte bancaire principal) ;
  3. Les lignes de facture (ligne libre, depuis le catalogue, commentaire ; ordre ; prix et taux de TVA) ;
  4. Le compte de produit d'une ligne (recopie depuis le catalogue, compte par défaut, ventilation) ;
  5. Une facture tient sur une page (huit lignes imprimées au plus, refus à la validation) ;
  6. Valider une facture (comptes des paramètres : imputables, de bon type) ;
  7. Le total arrondi à 5 centimes ;
  8. Le montant minimum d'une facture ;
  9. Vos coordonnées sur la facture — `sec:coordonnees-emetteur` ;
  10. Corriger l'adresse et le nom de votre entreprise (et l'enregistrement refusé quand un autre a modifié la
      société entre-temps) ;
  11. Le numéro de client — `sec:numero-client` ;
  12. La numérotation des factures et des avoirs ;
  13. Le PDF et sa QR-facture (format, langue, compte principal) ;
  14. Les caractères admis par la QR-facture et ce que le PDF imprime ;
  15. La section de paiement (adresses, lignes à découper, raccourcis) ;
  16. Le PDF figé — `sec:pdf-fige` ;
  17. Envoyer une facture par e-mail — `sec:envoi-email` ;
  18. Les modèles d'e-mail ;
  19. La langue et la civilité du contact, l'adresse de réponse ;
  20. L'échéancier ;
  21. Enregistrer un règlement — `sec:reglement-client` (montant saisi, au centime, liste des règlements) ;
  22. Un règlement refusé ou incertain (envoi sans relecture, réponse perdue) ;
  23. Solder le reste ;
  24. Annuler un règlement ou un solde ;
  25. Le lettrage d'une facture soldée ;
  26. Envoyer un rappel — `sec:relances-user` (unitaire, par lot, manuel) ;
  27. Ce que réclame un rappel (reste dû, frais non comptabilisés) ;
  28. Suspendre les rappels d'une facture ;
  29. L'historique des rappels ;
  30. L'avoir — `sec:avoirs` (et ses refus) ;
  31. Supprimer un brouillon ;
  32. Dévalider une facture — `sec:suppression-facture` (et l'encadré « Avoir ou dévalidation ? »).

  Cette liste couvre chaque bloc du texte actuel (inventaire de la validation P1, ci-dessous) ; elle sépare ce que la
  première version mêlait (arrondi, montant minimum et comptes dans « Valider » ; annuler et solder ; modèles et
  langue ; suspension et historique). L'agent peut regrouper deux sujets voisins seulement s'ils forment un seul
  concept, avec sa raison au Dev Agent Record. L'étiquette `sec:suppression-facture` reste sur la dévalidation, que ses
  renvois visent (lignes 1735, 1764, 2214 : « dévalider », encadré *Avoir ou dévalidation ?*). L'exemple d'une agence
  web reste, dans la partie (a) ou (b) de « Créer une facture ». Le chapitre garde son rang, reçoit l'étiquette
  `sec:facturation` (F4), et son titre suit le glossaire.
- **F6 — Aucune règle ne se perd.** Avant d'écrire, l'agent relève **chaque règle visible** du texte actuel (refus,
  borne, message, effet) dans un tableau du Dev Agent Record : règle, ligne actuelle, section d'arrivée (partie (c)),
  et **son site dans le code** (fichier et ligne, lus au code à la base de la branche). Une règle que le code dément
  ne se recopie pas : l'écart s'écrit au Dev Agent Record et devient une issue `documentation` (à ouvrir par
  l'orchestrateur), ou un bug si le code est faux. Une règle du code que le texte omettait s'ajoute en partie (c)
  (règle du Project Lead du 2026-12-01 : toute règle visible au manuel).
  - **Chaque règle reçoit un identifiant stable** (`R001`, `R002`…) dans le tableau, et l'identifiant se répète en
    commentaire LaTeX à côté de sa ligne d'arrivée (`% R017`). L'inventaire « après » se recompte au code par
    `grep -o '% R[0-9]\{3\}'` sur le chapitre réécrit : son total, plus les règles écartées (avec leur preuve), égale le
    total « avant ». La revue de code refait ce compte, ventilation comprise (§ *Recompter*).
  - **Contradiction connue du texte actuel, à trancher au code** : la ligne 1735 dit qu'« une facture envoyée au client
    ou déjà remise (papier compris) » ne se dévalide pas ; la ligne 2323 dit qu'« un PDF téléchargé puis transmis à la
    main ne bloque pas la dévalidation ». Une seule des deux phrases est juste : le code tranche, et la phrase fausse
    s'écrit au tableau comme écartée. **Tranché en validation P2, au code** : `unvalidate`
    (`crates/kesh-db/src/repositories/invoices.rs:1637`) ne refuse « envoyée au client » que sur
    `current.emailed_at.is_some()` (ligne 1733) ; rien n'y lit une remise papier ni un PDF téléchargé, et le commentaire
    des lignes 1728 et 1729 le dit (« un PDF téléchargé puis transmis à la main ne laisse aucune trace »). **La ligne 2323 est
    juste ; « ou déjà remise (papier compris) » (ligne 1735) est fausse** et s'écarte, avec ce site pour preuve. L'étape 0
    le confirme et ne le rouvre pas. `docs/api-external.md:681` (« refus sec ») ne dit pas cette phrase : rien à y
    propager (`grep -rn "papier compris"` sur `docs/` et `README.md` : un seul site, le pilote).
  - **Règles du code que l'inventaire de la P1 ne nommait pas** (validation P2, à ajouter au tableau de l'étape 0, en
    partie (c)) : `unvalidate` refuse aussi une facture qui n'est pas validée (« seule une facture validée se dévalide »,
    `invoices.rs:1660`) et un `version` périmé (verrou optimiste) ; la précédence des refus est figée
    (`INVOICE_HAS_SETTLEMENTS → INVOICE_CREDITED → INVOICE_HAS_REMINDERS → INVOICE_EMAILED → MATCHED_BANK_TRANSACTION →
    …`) : le texte n'a pas à la donner, mais « le refus nomme toujours son motif » reste vrai. **Les droits** (rôles)
    forment des règles visibles : quatre sites à `34e48cb25` (lignes 2177, 2214, 2272 et 2289 : rôles *Comptable* et
    *Administrateur* des rappels, de l'avoir, de la suppression d'un brouillon, de la dévalidation), chacun au tableau.
    Au bloc 1735, deux règles de plus : l'écran *Taux de TVA* ne réactive pas un taux désactivé (→ 3), et le rappel d'une
    facture qui remplit juste sa page peut être refusé faute de place (→ 5 et 27).
  - **Noms de tiers** (règle de #1802, que G26 ne couvre que pour sa liste d'empreintes) : le texte actuel nomme des
    banques (ligne 1862 : la liste des e-banking compatibles) et un logiciel de traitement de texte (ligne 1828). La
    réécriture les retire ; la norme (directive SIX, ISO) reste nommée, comme référence et non comme produit.
- **F7 — Les mentions de version et d'issue** (« depuis la version 0.17.5 », « (\#710) ») : le chapitre pilote les
  retire toutes (décision du Project Lead du 2026-12-02, D17) ; l'historique reste au `CHANGELOG.md` et dans les notes de
  version. Le guide écrit la règle. Les autres chapitres les gardent jusqu'à leur propre réécriture.
  - **Relevé à `34e48cb25`** : 10 numéros d'issue dans le chapitre (`\#710` deux fois, `\#953`, `\#942`, `\#943`,
    `\#1400`, `\#957`, `\#401` deux fois, `\#477`) et **29 occurrences** de `version~X.Y` (recompté en validation P2 : `grep -o -E 'version~?[ ]?[0-9]+\.[0-9]+(\.[0-9]+)?'`
    sur le chapitre, dont 18 introduites par « depuis », « avant », « jusqu'à », « à partir de » ou « dès »). **Recompté
    en validation P3 : 42 mentions de version**, non 29 — ce motif exige le mot « version » suivi d'un chiffre et en
    manque **13** : « la 0.17.7 » (quatre fois, dont « vers la 0.17.7 »), « la 0.18.0 » (deux), « la 0.15.0 »,
    « Jusqu'à la 0.17.6 », « la v0.12.1 », « version v0.12.1 », « version v0.6 », « version \textbf{0.7} »,
    « (Kesh 0.12) ». Motif qui les voit toutes (sans prendre les prix `\texttt{0.125}` ni « QR Bill 2.2 ») :
    `grep -oE '(version|la|Kesh|vers)[~ ]+(\\textbf\{)?v?[0-9]+\.[0-9]+(\.[0-9]+)?'`. Une limite connue citée par
    son issue (`\#943`, `\#1400`, `\#401`, `\#477`) **reste une règle** : elle passe en partie (c), sans son numéro.
  - **Une mention de version qui conditionne une règle** n'est pas de l'historique : « une facture validée avant la
    version 0.12.1 », « un avoir émis avant la version 0.13 », « une sauvegarde d'avant la version 0.15.0 », « une
    société configurée avant la version 0.17.4 », « un nom saisi avant la version 0.19.1 ». Ces règles valent encore
    pour des données anciennes. Elles survivent en partie (c), réécrites par ce que l'utilisateur voit (« une facture
    dont la fiche ne porte pas *Document figé le* », « un pays enregistré qui n'est pas un code ISO connu ») ; quand la
    version est le seul repère qu'il ait, elle reste dans la règle, et chaque cas s'écrit au Dev Agent Record pour le
    jugement du Project Lead sur pièce (D5). Les mentions purement historiques (« depuis la version 0.18.0, … »,
    « jusqu'à la 0.17.6, … ») disparaissent.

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
  9. ce que la mesure exclut ou compte pour un mot (F4 : code, listings, commentaires, formules, renvois, URL,
     citations de l'écran) ; les tableaux, mesurés cellule par cellule ;
  10. la façon de mesurer et de contrôler (commandes du script, F4) ;
  11. une ligne qui demande de citer le guide dans chaque prompt de développement et de revue de l'epic (D10) ;
  12. pour **chaque règle** du guide, sa façon d'être contrôlée : **mesurée par le script** (seuils, paragraphe,
      glossaire, structure, place des captures) ou **relue en revue** (une idée par phrase, voix active, impératif,
      libellé exact de l'écran, un concept par section) ; aucune règle ne reste sans contrôle ;
  13. la place des mentions de version et des numéros d'issue (D17, F7) ;
  14. aucun nom de logiciel ou d'entreprise tiers ; une norme se nomme comme référence (F6).
- **AC2 — Gabarit.** Les trois macros et l'environnement `keshetapes` existent dans `kesh-style.sty`, documentés en
  commentaire ; `docs/manual/shared/gabarit-section.tex` montre une section complète et se compile seul ; `make user`,
  `make admin` et `make brochure` compilent sans erreur. Aucune autre section des manuels ne change de rendu (hors
  #1782, le pilote et l'annexe du glossaire, dont le texte rendu reste le même).
- **AC3 — Glossaire.** L'annexe `\subsection{Glossaire comptable}` du manuel utilisateur (étiquette
  `sec:glossaire-comptable`) porte les 33 entrées actuelles, plus chaque notion du chapitre pilote (au moins : facture,
  brouillon, valider, dévalider, avoir, rappel, frais de rappel, règlement, reste dû, solder, échéance, échéancier,
  QR-facture, PDF figé, débiteur, numéro de client, compte de produit), chacune en `\keshterme` avec ses termes à
  éviter. **Aucun nouveau fichier `.tex`.** Le PDF rend les mêmes définitions qu'avant pour les 33 entrées (comparaison
  du texte de l'annexe, PDF aplati, avant et après), hors les seules exceptions listées par F3 (`Avoir`, `Échéance`,
  `QR Bill` devenu `QR-facture`, `QR-IBAN`) : aucune notion n'a deux entrées. Chaque terme fr-CH concorde avec
  `docs/i18n-glossaire.md` ; un écart s'écrit au Dev Agent Record.
- **AC4 — Mesure du pilote, outil seul.** `scripts/langage-clair.py` (F4, règles de base) mesure le chapitre avant et
  après la réécriture ; **les chiffres avant et après** (phrases, médiane, maximum, phrases au-dessus de 25 mots,
  paragraphes de plus de cinq phrases) **sont au Dev Agent Record**, avec la commande. Pas de CI, pas de garde, pas de
  suite de tests du script : ils sont à la 77-1c.
- **AC5 — Le pilote mesuré.** Sur le chapitre réécrit : `mesure` ne rend **aucune** phrase au-dessus du seuil ni aucun
  paragraphe de plus de cinq phrases, `glossaire` **aucun** terme à éviter, `structure` **aucune** partie manquante ni
  capture hors de la partie (b). Un faux positif du script de base (liste, abréviation, citation de l'écran) se relit
  à la main et se note au Dev Agent Record ; la 77-1c fixera les exceptions déclarées.
- **AC15 — Issues et versions retirées** (D17, F7 ; validation P2). **Contrôlé à la main dans cette story** (commandes
  ci-dessous, résultats au Dev Agent Record) ; le contrôle automatique en CI est celui de la 77-1c. Sur le chapitre réécrit : `grep -o '\\#[0-9]\+' | wc -l` (et non `grep -c`, qui
  compte les lignes : 8 pour 10 numéros à `34e48cb25`) rend **0** (les 10 numéros d'issue de `34e48cb25` sont retirés, quatre limites citées par leur issue passées en partie (c)
  sans numéro) ; `grep -oE '(version|la|Kesh|vers)[~ ]+(\\textbf\{)?v?[0-9]+\.[0-9]+(\.[0-9]+)?'` (F7 ; **42** à
  `34e48cb25`) ne rend que les mentions qui **conditionnent une règle** (F7), **chacune listée** au Dev Agent Record
  avec la règle qu'elle conditionne, sinon **0** ; aucune mention historique (« depuis la 0.18.0 », « jusqu'à la
  0.17.6 »). Les tournures « jusqu'à la », « à partir de la », « depuis la » restent permises hors d'un numéro de
  version (« jusqu'à la validation »). **Le chapitre se lit entre ses bornes** : de la ligne de
  `\label{sec:facturation}` à la ligne qui précède le `\section` suivant, extraites par `awk` (commande écrite au Dev
  Agent Record), et les deux décomptes portent sur cet extrait, non sur le manuel entier (validation P3).
- **AC6 — Un concept par section.** Chaque `\subsection` du chapitre traite un seul concept (F5) ; aucun `\item` ni
  paragraphe n'en mêle deux. La revue le vérifie section par section.
- **AC7 — Aucune règle perdue.** Le tableau de F6 couvre toutes les règles du texte de départ ; chacune est en partie (c)
  du chapitre réécrit, ou écartée avec sa preuve (code qui la dément) ; chacune porte son site dans le code et son
  identifiant `R###`. Le compte « avant » égale le compte des `% R###` « après » plus les écartées, recompté au Dev
  Agent Record avec sa commande ; chaque bloc de l'inventaire de la validation P1 (ci-dessous) a au moins une règle au
  tableau, ou la raison de n'en avoir aucune.
- **AC8 — Renvois.** Les huit étiquettes se conservent ; le journal de `make user` ne porte ni « undefined references »
  ni « Rerun » à la dernière passe ; le PDF aplati ne contient pas « ?? ». Les renvois des autres chapitres vers le
  pilote lisent encore juste (une phrase qui renvoie à « l'encadré *Avoir ou dévalidation ?* » nomme un élément qui
  existe).
- **AC9 — Gardes vertes, sans les changer.** Aucune garde ne change (F3, conséquence 1) : les **gardes existantes de
  `textes_coherents.rs` restent vertes**. Les binaires qui lisent les manuels sont nommés pour le gate ciblé :
  `textes_coherents` et `configuration_transmise` (kesh-api ; le second lit tous les `.tex` de `docs/manual/fr`),
  `audit_route_registry` et `mcp_matrice_manuel` (manuel d'administration : style commun seul), et le test
  `le_manuel_cite_les_taux_poses_par_kesh` (kesh-db, `vat_rates.rs`, qui lit lui aussi tous les `.tex` et dont la ligne
  `\textbf{Taux TVA}`, ligne 1704, est hors du pilote). Points connus :
  - **`manuels_fr()`** : inchangée ; `docs/manual/fr` garde ses trois `.tex` (aucun fichier neuf) ;
  - **G12** compte « en commençant par le plus récent » sur `user-manual.tex` normalisé : **11** occurrences à la base
    (lignes 950, 1206, 1285, 2122, 2130, 2664, 2779, 2904, 4350, 4360, 5750 ; relevé de la validation P1), **7**
    exigées ; **deux** sont dans le pilote (2122-2123 et 2130). Hors du pilote, il en reste neuf : la réécriture n'est
    pas tenue de garder la formule, et la garde ne tombe pas à sa borne. **Signal pour l'epic** (validation P2) : le
    seuil de 7 s'approchera à mesure que les chapitres suivants se réécrivent (neuf occurrences hors du pilote ; si
    l'epic réécrit leurs chapitres, elles s'en iront avec) ; le fichier d'epic le note, et la story qui ferait tomber le
    compte sous 7 réécrit la garde (sa borne suit le texte), sans l'affaiblir ;
  - **Glossaire et gardes à liste propre** : l'annexe reste dans `user-manual.tex`, que G4-bis, `G25_DOCUMENTS` et les
    15 sites qui le nomment en dur lisent toujours ; la story le **relit** et l'écrit au Dev Agent Record (F3,
    conséquence 1). Le changement de ces gardes, si le glossaire devient un fichier à part, est à la 77-1c ;
  - **`le_manuel_cite_les_taux_poses_par_kesh`** lit **chaque** `.tex` de `docs/manual/fr` (glossaire compris) et refuse
    les taux périmés `2.5`, `3.7`, `7.7` suivis de `%` : le chapitre réécrit n'en cite aucun (aucun à `34e48cb25`) ;
  - **G4-bis / G4-ter** : les formes « 1100 Débiteurs », « 3000 Ventes », « 3200 Prestations de services » du pilote
    restent justes contre les plans livrés ;
  - **G25** (« compte analytique », jamais « projet »), **G2** (« Paramètres », jamais « Réglages »), **G19** (URL au
    tag), **G26** (aucun nom de tiers ; le guide et l'annexe du glossaire sont des fichiers publics, lus par la garde).
- **AC10 — Mise en page.** Le nombre d'avertissements « Overfull \hbox » de `make user` ne croît pas (journal avant et
  après) ; aucun listing ni tableau du chapitre n'est coupé par un saut de page (#731 n'est pas réglée ici : relecture
  du PDF).
- **AC11 — #1782.** Le titre des encadrés `keshwarning` atteint un contraste d'au moins 4,5:1 sur blanc (valeur et calcul
  au Dev Agent Record) ; le cadre et le fond gardent leur teinte ou s'y accordent ; les trois documents recompilent.
  Repère calculé en validation P1 (formule WCAG) : `D97706` donne 3,19:1, `B45309` 5,02:1, `92400E` 7,09:1.
- **AC12 — Recette** (hors du dépôt, `kesh-gate-logs/e77/77-1a/`) : le PDF du chapitre **avant** (base `34e48cb25`) et
  **après**, pages extraites du PDF complet d'après la table des matières ; la sortie de `mesure` avant et après ; le
  journal de compilation. Le Project Lead juge le chapitre sur ces pièces (D5) ; la story ne se clôt qu'après son avis,
  et les stories 77-2 et suivantes ne commencent pas avant.
- **AC13 — Aucun PDF commité.** Les PDF régénérés pour la recette ne se commitent pas (`git status` le montre) ; ils se
  régénèrent à la release.

## Tâches

- [x] **Étape 0** : relire la fiche contre le code à la base de la branche ; recontrôler les issues de documentation du
  chapitre (lecture seule) ; trancher les intitulés des parties et la structure F5 ; relever le tableau des règles (F6).
- [x] T1 — Écrire le guide (AC1). Commit.
- [x] T2 — Écrire les macros, l'environnement et l'exemple (AC2) ; corriger #1782 (AC11). Commit.
- [x] T3 — Écrire le glossaire dans l'annexe, en `\keshterme` (AC3). Commit.
- [x] T4 — Écrire le script de base (F4, AC4), employé comme simple outil. Commit.
- [x] T5 — Mesurer le chapitre **avant** (recette) ; réécrire le chapitre section par section (AC5 à AC8), un commit
  par groupe de sections.
- [x] T6 — Gardes (AC9, relues sans changement), compilation et mise en page (AC10), recette (AC12). Commit et
  poussée de la branche à chaque étape franchie.

## Gates

Story de documentation : aucun code de production, **aucune garde ni aucune CI ne change** (découpage du 2026-12-02).
Toute compilation et tout test passent par la place de la station, `station-place` (`~/.local/bin/station-place`, qui
remplace `flock /tmp/station-heavy.lock`), et par `scripts/mem-guard.sh` :
- entre deux étapes, gate ciblé :
  `station-place scripts/mem-guard.sh cargo nextest run -E 'binary(textes_coherents) | binary(configuration_transmise)'`
  et `station-place scripts/mem-guard.sh cargo nextest run -p kesh-db -E 'test(le_manuel_cite_les_taux_poses_par_kesh)'` ;
- `station-place make -C docs/manual user admin brochure` (copie de travail ; PDF non commités) ;
- au dernier commit : le même gate ciblé, vert sur la tête de la branche ; le gate complet (`station-place
  scripts/test-fast.sh`, puis `scripts/gate-ci.sh <base>`) est celui de la 77-1c, qui change la CI. Le story file
  n'écrit que ce qui a tourné. E2E : sans objet (aucun écran ni aucun code du frontend ne change).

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
  **liste fermée** qui croît au fil de l'epic. *(Depuis le découpage du 2026-12-02, c'est la 77-1c qui pose le
  branchement.)* Cette story posait le branchement, avec le seul chapitre pilote dans la
  liste (F4).
- **Q2 → D17 — Les numéros d'issue sont retirés des manuels**, et les mentions « depuis la version X » quittent le
  corps du texte ; l'historique reste au `CHANGELOG.md` et dans les notes de version. Ce retrait se fait au fil de la
  réécriture de chaque chapitre : ici, le seul chapitre pilote (F7).
- **Q3 → D18 — `CLAUDE.md`** recevra le renvoi au guide et la règle du 2026-12-01, par l'orchestrateur, avec
  l'allègement de `CLAUDE.md`. **Cette story ne modifie pas `CLAUDE.md`.**
- **Q4 → D19 — Un paragraphe compte cinq phrases au plus.** Le seuil s'écrit au guide (AC1) et se mesure (F4).
- **D20 — Aucun plafond de pages** (Project Lead, 2026-12-02) : « il n'est pas nécessaire de limiter à 25 pages ;
  je préfère une documentation un peu plus longue, mais facile à lire, claire et concise, avec des copies d'écran
  ou des parties de copies d'écran ». La lisibilité prime ; l'interligne actuel, aéré, est gardé. L'objectif
  « ≈ 25 pages » de la passe de concision tombe, et l'essai d'interligne 1,1 n'a plus d'objet. Écrite au guide,
  point 15.

## Dev Notes

### Modules touchés (règle de splitting) — aucun module de production

Fichiers : `docs/manual/guide-de-redaction.md` (neuf), `docs/manual/shared/kesh-style.sty`,
`docs/manual/shared/gabarit-section.tex` (neuf), `docs/manual/fr/user-manual.tex` (chapitre pilote et annexe du
glossaire), `scripts/langage-clair.py` (neuf, simple outil, F4), `docs/manual/README.md` (une ligne vers le guide).
**Ne changent pas** : `crates/kesh-api/tests/textes_coherents.rs`, `docs/manual/Makefile`, `.github/workflows/ci.yml`,
`docs/ci.md` (à la 77-1c, si besoin). Aucun code de production : ni `crates/*/src`, ni `frontend/src`. **`CLAUDE.md` ne
change pas** (D18).

### Ce qui doit rester vrai

- Les étiquettes `\label{sec:…}` du chapitre, et le sens de chaque renvoi vers elles.
- Les phrases que les gardes contrôlent (AC9).
- Le manuel d'administration ne change que par le style commun (macros neuves sans effet, #1782).
- Aucun nom de logiciel ou d'entreprise tiers dans les fichiers neufs ni dans le chapitre réécrit (G26 les lit ;
  `docs/` n'est pas exclu ; les noms que sa liste d'empreintes ignore se retirent aussi, F6).
- Aucune donnée réelle dans les exemples : sociétés, personnes et montants fictifs, comme dans le manuel actuel.

### Prémisses à confirmer à l'étape 0

- Les bornes du chapitre (1722 à 2351) et la liste des renvois vers ses étiquettes, relues à la base de la branche.
- Le libellé fr-CH des écrans et boutons cités (« Créer un avoir », « Rappels », « Échéancier », « Facturer ») dans
  `crates/kesh-i18n/locales/fr-CH/` et le menu `frontend/src/routes/(app)/+layout.svelte` (lignes 107 à 109 à la base).
- Le décompte de G12 (11, dont deux dans le pilote) et son seuil (7), relevés en validation P1.

### Références

- Décisions : `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (D1 à D11).
- CR : #1507.
- Gardes : `crates/kesh-api/tests/textes_coherents.rs` (table des gardes en tête de fichier) ;
  `crates/kesh-db/src/repositories/vat_rates.rs` (`le_manuel_cite_les_taux_poses_par_kesh`).
- Glossaire de traduction : `docs/i18n-glossaire.md`.
- Montage de la compilation : `docs/manual/README.md`, `docs/manual/Makefile`.

## Découpage du 2026-12-02

**Décision du Project Lead du 2026-12-02** (règle de splitting préventif) : la validation de cette fiche recyclait ses
défauts dans l'**outillage seul** (en P2 puis en P3, 3 MEDIUM chacune, dont deux sur trois nés des corrections
précédentes : V1 → W1 → X1, V3 → W2, W3 → X2). La fiche se découpe :

- **77-1a, la rédaction** (cette fiche, son nom gardé) : le guide de rédaction, le gabarit en trois parties (macros et
  `keshetapes` de `kesh-style.sty`) avec #1782, le glossaire, la **réécriture du chapitre pilote** de la facturation.
  Elle garde l'inventaire des 32 blocs de règles `R###` (F5, F6), les `\label`, la contradiction tranchée (la ligne 1735
  est fausse, la 2323 juste), le retrait des numéros d'issue et des « depuis la version X » du chapitre (F7, AC15, au
  contrôle manuel), et les gardes **existantes** de `textes_coherents.rs`, qui restent vertes. Le script
  `scripts/langage-clair.py` y est **un simple outil**, sans CI ni garde : les chiffres avant et après vont au Dev Agent
  Record (F4, AC4).
- **77-1c, l'outillage** (`77-1c-outillage-langage-clair.md`, nouvelle) : le script complet et testé, la **liste fermée en
  CI** (job `backend`, `docs/ci.md`, `docs/manual/langage-clair.toml`), les gardes qui nomment les manuels en dur
  (`manuels_fr()`, G4-bis, G25) **si** le glossaire devient un fichier à part, le **contrôle automatique d'AC15**
  (versions et issues), et les règles de mesure fines (listes, séquences de contrôle, accolades imbriquées,
  guillemets). Elle part de la 77-1a fusionnée. Les findings P1 à P3 qui la concernent y sont repris.

**Décision de la fiche — le glossaire dans l'annexe existante (point à régler du Project Lead).** Le glossaire en
fichier `.tex` à part (`glossaire-comptable.tex`) faisait rougir `manuels_fr()` (trois `.tex` exactement, chacun avec
`\begin{document}`), G4-bis (table propre) et G25 (`G25_DOCUMENTS`, seuil de 100 lignes). Deux voies : (1) inclure le
glossaire dans l'annexe existante du manuel, sans nouveau fichier ; (2) garder le fichier à part et changer ces trois
gardes au minimum. **Voie retenue : la 1.** Motif : elle ne touche aucune garde, ne demande ni ligne de `Makefile`, ni
fragment inclus, ni preuve de lecture propre, ni sonde rouge de plus ; les défauts de l'outillage venaient d'elle. Le
glossaire reste une source unique (l'annexe, en `\keshterme`), que le script lit par l'étiquette `sec:glossaire-comptable`.
Si un fichier à part s'impose plus tard, la voie 2 est écrite à la 77-1c (C3), avec les cinq contrôles des findings W1,
X1 et X4.

**Ce qui change dans la fiche** : F3 (annexe, sans fichier neuf, quatre conséquences relues), F4 (simple outil), AC3,
AC4, AC5, AC9, AC15 (contrôle manuel), Tâches (T4 : script de base), Gates (gate ciblé ; le gate complet est celui de la
77-1c), Dev Notes (fichiers touchés), et suppression d'AC14 (la mesure en CI, passée à la 77-1c, AC2). Les sections de
validation P1 à P3 ci-dessous gardent leur texte d'origine : elles lisent la fiche d'avant le découpage.

**Cohérence avec la 77-1b** : sa fiche cite le script de la 77-1a (commande `structure`) et la mesure de la légende de
`\keshscreenshot` (AC3), qui s'écrit à la 77-1c ; le point se règle à la validation de la 77-1b (voir la 77-1c, « Contexte
relevé »).

## Validation P4

*Passe P4 du 2026-12-02 (`bmad-create-story validate`, adversariale, complète), Sonnet 5.5, contexte frais, sur la
fiche **réduite à la rédaction** (commit `302e8a078`, base du code `34e48cb25`). Lectures et commandes en lecture
seule, hors les gates ci-dessous ; aucun code, aucun `gh` qui écrit, `CLAUDE.md` intact.*

**Décompte : 0 HIGH, 0 MEDIUM, 2 LOW (Y1, Y2) — 2 findings, corrigés dans la fiche par ce commit.** Tendance : 14, 8,
7, **2** ; MEDIUM : 10, 3, 3, **0**. Pas de signal de recyclage : les deux LOW ne naissent pas d'un correctif de la P3.

| # | Sév. | Constat (preuve) | Correctif |
|---|---|---|---|
| Y1 | LOW | AC15 prescrit `grep -c '\\#[0-9]'` pour les numéros d'issue : `-c` compte les lignes (8 sur le chapitre, lignes 1722 à 2351) et non les 10 numéros annoncés ; la cible 0 reste juste, mais le contrôle « avant » ne retrouve pas 10. | AC15 : `grep -o … \| wc -l`, avec la raison. |
| Y2 | LOW | F4 et AC4 laissent le script de base sans test, sans dire que c'est une dérogation à « tout ce qui se teste se teste » ni comment ses chiffres se recoupent. | F4 : dérogation écrite (script remplacé par la version testée de la 77-1c, aucun verdict) et recoupement du chiffre « avant » par une seconde méthode, au Dev Agent Record. |

**1. Périmètre après le découpage : cohérent.** Grep de `ci.yml`, `docs/ci.md`, `langage-clair.toml`, `G4-bis`, `G25`,
`manuels_fr`, `liste fermée`, `mutation`, `sonde`, `tomllib` et `gate-ci` sur les sections actives (lignes 1 à 480) :
chaque occurrence est une exclusion (« ne change pas », « passe à la 77-1c », « sans CI »), la conséquence 1 de F3
(gardes relues sans changement) ou l'historique du découpage. Aucun AC, aucune tâche ni aucune mutation n'exige la CI,
une garde modifiée ou un script testé. AC14 est retiré ; les Gates nomment le gate ciblé et `make`. La phrase de Q1
(« Cette story posait le branchement ») est suivie de son annotation de découpage : lisible, laissée.

**2. Glossaire dans l'annexe : tient.** `\subsection{Glossaire comptable}` existe (`user-manual.tex:5820`, liste
`description`, **33** `\item[` recomptés) ; elle n'a pas encore d'étiquette (`sec:glossaire-comptable` est bien neuve) ;
**`\keshterme` n'existe nulle part** (`grep` de `shared/` et `fr/` : vide) et se crée dans `kesh-style.sty` (F2, F3) ;
`enumitem` est chargé ligne 20 et `secnumdepth` reste par défaut, donc `\subsubsection*` est le bon niveau non numéroté.
**Les 20 lignes** de `textes_coherents.rs` qui nomment `user-manual.tex` (60, 172, 175, 221, 472, 677, 1395, 1399,
1405, 1486, 1496, 1501, 1677, 1918, 1922, 2762, 3231, 3233, 3841, 3845) lisent le même fichier, au même chemin : elles
restent vertes tant que le texte ne porte ni terme interdit ni « projet » (conséquence 3 de F3). `manuels_fr()` compte
trois `.tex` : inchangé. G12 : **11** occurrences sur le texte normalisé (seuil 7). Le catalogue fr-CH porte 38 lignes
« QR-facture » et aucune valeur « QR Bill » ; seules les lignes 5859 et 5860 du manuel disent encore « QR Bill ».

**3. Script réduit : suffisant, dérogation acceptable (Y2).** Les commandes `mesure`, `glossaire` et `structure`
suffisent aux chiffres avant et après (phrases, médiane, maximum, au-dessus du seuil, paragraphes longs) et à AC5. Sans
test, il déroge à CLAUDE.md ; c'est acceptable parce qu'il est jetable, qu'il ne porte aucun verdict en CI, que la 77-1c
le remplace par la version testée, et que le risque d'un chiffre faux se couvre par le recoupement ajouté.

**4. Inventaire, étiquettes, contradiction : conformes.** Les **32** blocs de F5 ont chacun une ligne au tableau
d'inventaire (numéros 1 à 32, recomptés par `awk`). Le chapitre tient aux lignes **1722 à 2351** : **sept**
`\paragraph{` (1772, 1774, 1776, 1871, 2189, 2203, 2209), **cinq** `\keshscreenshot`, **42** mentions de version,
**huit** lignes à numéro d'issue. Les huit `\label` existent (`sec:avoirs` et `sec:suppression-facture` sont sur la
ligne qui suit leur `\subsection`, aux lignes 2212 et 2269) ; `sec:pdf-fige` est sur un `\subsubsection` (1887) que F2
convertit ; `sec:facturation` est bien neuve. **Contradiction** : la ligne 1735 contient « papier compris », la 2323
« un PDF téléchargé puis transmis à la main » ; `unvalidate` (`invoices.rs:1637`) ne refuse « envoyée » que sur
`current.emailed_at.is_some()` (1733) et refuse un état non validé (1660) : **1735 fausse, 2323 juste**, tranché juste.
**AC15 manuel** : commandes exécutables telles quelles, au corrigé Y1 près.

**5. Gates de la passe : lancés, non terminés à ce commit.** Le gate ciblé (`textes_coherents`,
`configuration_transmise`, puis `le_manuel_cite_les_taux_poses_par_kesh`) et `make user admin brochure` attendaient une
place de la station (`station-place`) quand ce commit est parti ; la passe ne porte que sur la fiche, la branche ne
changeant ni manuel ni code depuis la base. **Rien n'est affirmé vert ici** ; le résultat se lit à
`/tmp/p4-gate1.log`, `/tmp/p4-gate2.log` et `/tmp/p4-make.log` et se reporte au Dev Agent Record à l'étape 0.

**Axes exercés** : périmètre résiduel (greps du point 1) ; glossaire (annexe, étiquette, macro, 33 entrées, catalogue
fr-CH, `docs/i18n-glossaire.md`) ; les 20 sites de `textes_coherents.rs` et `manuels_fr()` ; G12 ; inventaire des 32
blocs ; huit `\label` ; contradiction 1735/2323 contre `invoices.rs` ; bornes, paragraphes, captures, versions et
issues du chapitre ; macros et `enumitem` contre `kesh-style.sty` ; dérogation de test.
**Axes non exercés** : le contrôle de chaque règle du chapitre contre le code (étape 0 de F6) ; la conformité de chaque
libellé d'écran (étape 0) ; le PDF du manuel actuel aplati (la passe porte sur la fiche, non sur un texte réécrit) ;
les issues `documentation` du chapitre (étape 0) ; le contraste de #1782 (calcul de la P1, non refait).

## Validation P1

*Passe P1 du 2026-12-02 (`bmad-create-story validate`, adversariale), Opus 5.5, contexte frais (agent distinct de celui
qui a rédigé la fiche), à la tête `61c04013c` de la branche ; base du code : `34e48cb25` (le manuel est identique à
cette base, contrôlé par `diff`). Lectures et commandes en lecture seule ; aucun gate ni compilation lancés.*

**Décompte : 1 HIGH, 10 MEDIUM (V2 à V11), 3 LOW (V12 à V14) — 14 findings**, tous corrigés dans la fiche par ce
commit.

| # | Sév. | Constat (preuve) | Correctif |
|---|---|---|---|
| V1 | HIGH | Un `.tex` de plus dans `docs/manual/fr` fait rougir `manuels_fr()` (`textes_coherents.rs`, `assert_eq!(presents, manuels.len())` sur trois fichiers, chacun avec `\begin{document}`), donc toutes les gardes qui l'appellent ; et le texte du glossaire sortirait de leur lecture. La fiche ne le voyait pas et ne prévoyait pas de gate complet. | F3 (conséquence 1), AC3, AC9, Gates : garde changée, gate complet. |
| V2 | MEDIUM | AC9 : G12 compte **11** marqueurs (normalisation de `common/manuel.rs`), dont **deux** dans le pilote (2122-2123, 2130), et non 8 dont un ; la contrainte « mot pour mot » était sans objet. | AC9, Prémisses. |
| V3 | MEDIUM | F4 ne rendait pas les règles du guide mesurables sans faux blocage : unité de phrase sur des listes d'items sans point, abréviations, définition du mot, citations de l'écran, formules, `\texttt`, tableaux (« tableaux de valeurs » indéfini, et la partie (c) range ses règles en tableau), seuil de 20 mots mal borné (« partie (b) » contre « étape »). | F4, bloc « Ce que le script mesure », tests nommés. |
| V4 | MEDIUM | Le seuil de paragraphe (D19) n'était pas mesuré par le script, et le guide ne disait pas quelles règles se mesurent et lesquelles se relisent. | F4, AC1 (12), AC5. |
| V5 | MEDIUM | D16 sans mise en œuvre : ni emplacement de la liste fermée et des exceptions (la « liste du guide » aurait demandé au script de lire du Markdown), ni étape de CI, ni identification stable : le `\section` du pilote n'a **aucune** étiquette et son titre change. | F4 (fichier `langage-clair.toml`, étape du job `backend`, `sec:facturation`, Markdown refusé jusqu'à la 77-26), AC14. |
| V6 | MEDIUM | F5 omettait des blocs entiers du texte (compte de produit d'une ligne, remarques, limite d'une page, correction de l'adresse et du nom, modification concurrente, règlement sans relecture et réponse perdue, lettrage d'une facture soldée) et mêlait lui-même deux concepts dans quatre sections, contre AC6. | F5 réécrit (32 sous-sections). |
| V7 | MEDIUM | D17 contre F6 : une mention « avant la version X » conditionne des règles sur données anciennes ; la retirer sans règle de réécriture perdait la règle. Quatre limites connues ne sont citées que par leur issue. | F7 (relevé, règle de réécriture, cas au jugement du Project Lead). |
| V8 | MEDIUM | Le texte actuel nomme des banques (ligne 1862) et un logiciel (ligne 1828) ; G26 ne les voit pas (aucune empreinte, vérifié par `sha256sum`), et la fiche ne protégeait que les fichiers neufs. | F6, Dev Notes, AC1 (14). |
| V9 | MEDIUM | Le glossaire a **33** entrées, non 34 (`grep -c '\\item\['`) ; le manuel d'administration en a un second qui répète « Journal d'audit » et « QR Bill » : la source unique n'était pas définie à l'échelle des deux manuels. | F3 (conséquence 3), AC3. |
| V10 | MEDIUM | Contradiction interne du chapitre (lignes 1735 et 2323, la dévalidation d'une facture remise à la main) : F6 l'aurait recopiée. | F6. |
| V11 | MEDIUM | AC7 n'était pas recomptable : sans identifiant de règle, l'inventaire « après » ne se compare pas à l'inventaire « avant ». | F6 (`R###` et `% R###`), AC7. |
| V12 | LOW | Gabarit : niveau des intertitres, `\newlist` d'`enumitem`, compilation de `gabarit-section.tex` depuis `shared/`, brochure qui partage le style. | F2 (forme technique), AC2. |
| V13 | LOW | `Makefile` : le glossaire n'est pas une dépendance de `user-manual.pdf`. | F3 (conséquence 2). |
| V14 | LOW | Gates par `mem-guard` sans `station-place` ; binaires lecteurs des manuels incomplets (`configuration_transmise`, `audit_route_registry`, `mcp_matrice_manuel`). | Gates, AC9. |

**Inventaire des règles du chapitre « avant »** (blocs du texte à `34e48cb25`, chacun rattaché à sa sous-section de
F5 ; l'inventaire règle par règle, avec identifiants et sites dans le code, est l'étape 0 de F6) :

| Lignes | Bloc (règles visibles) | F5 |
|---|---|---|
| 1726-1731 | client choisi dans la liste (refus, message), date, échéance, numéro | 2 |
| 1735 | trois types de lignes, commentaire (vide refusé, facture de commentaires seuls non validable), ordre et ses boutons, taux désactivé, lecture du prix (`1.250` refusé), une page | 3, 5 |
| 1736 | compte de produit : recopie unique, défaut, figé à la validation | 4 |
| 1737-1740 | remarques ; compte bancaire principal | 2, 13 |
| 1742-1757 | exemple de l'agence web, variante ventilée | 2, 4 |
| 1761-1770 | trois états ; numéro gardé après dévalidation ; lien vers le grand livre | 1 |
| 1772 | arrondi à 5 centimes, réglage, compte d'arrondi requis | 7 |
| 1774 | montant minimum : seuil, égal admis, avoirs exclus, `1.250` refusé | 8 |
| 1776-1783 | comptes des paramètres : imputables, bon type, message, contrôle préventif, avoir non soumis | 6 |
| 1785-1805, 1807-1813 | coordonnées : champs facultatifs, 320 caractères, avoirs, raccourci à l'affichage, en-tête refusé | 9 |
| 1799-1803 | adresse et nom : bornes 70/16/35, refus jamais coupé, pays ISO, caractères, modification concurrente | 10 |
| 1815-1835 | numéro de client : facultatif, unique parmi les actifs, casse, accent, archivage, raccourci | 11 |
| 1837-1850 | numérotation : motif, compteur obligatoire, avoirs, 64 octets, unicité, trous, concurrence | 12 |
| 1852-1869 | PDF : norme, langue, compte principal, QR-IBAN | 13 |
| 1871-1873 | caractères admis, messages, 125 lettres, commentaire, caractères perdus | 14 |
| 1875-1885 | section de paiement : adresses, grille, raccourcis, ciseaux, PDF figé ancien | 15, 16 |
| 1887-1904 | PDF figé : gel, empreinte, avoir, restauration, dévalidation, rappels, rapports, fichier disparu, refigeage | 16 |
| 1906-1951 | envoi par e-mail : destinataire verrouillé, pièce jointe figée, « Envoyée », SMTP absent | 17 |
| 1953-1972 | modèles d'e-mail et leurs variables | 18 |
| 1974-1986 | langue, civilité, adresse de réponse | 19 |
| 1988-2007 | échéancier : catégories, reste dû, *Régler*, export | 20 |
| 2009-2027 | règlement sans relecture refusé ; réponse perdue | 22 |
| 2029-2064 | enregistrer : comptes refusés, partiel, trop-perçu, montant saisi, au centime, liste | 21 |
| 2067-2098 | solder le reste : natures, TVA, comptes, refus, annulation du solde | 23, 24 |
| 2100-2140 | annuler : contre-passation datée, refus et leurs motifs | 24 |
| 2142-2172 | lettrage d'une facture soldée ; pièces anciennes | 25 |
| 2175-2187 | rappels : rôles, unitaire, lot de 20, manuel, sans e-mail, double envoi, dernier niveau | 26 |
| 2189-2201 | ce que réclame un rappel ; frais non comptabilisés ; rappel PDF | 27 |
| 2203-2209 | suspension ; historique | 28, 29 |
| 2211-2266 | avoir : effets, compte de TVA (limite), refus (règlement, produit archivé, autres comptes), avoir total | 30 |
| 2268-2283 | suppression d'un brouillon, trou de numérotation | 31 |
| 2285-2349 | dévalidation : effets, neuf refus, journal d'audit, « Avoir ou dévalidation ? » | 32 |

L'inventaire « après » n'existe pas avant la réécriture : AC7 l'exige, recompté par identifiant, et la revue de code le
refait.

**Axes exercés** : les décisions D1 à D21 contre la fiche ; la mesurabilité de chaque règle du guide et les faux
blocages (formules, listes, code, tableaux, citations, abréviations) ; le gabarit contre `kesh-style.sty` (classe,
`\titleformat`, `enumitem`, encadrés, partage avec la brochure) et le `Makefile` ; le glossaire en une seule source
(annexe, manuel d'administration, `docs/i18n-glossaire.md`, catalogue fr-CH) ; les huit `\label` du chapitre et chacun
de leurs renvois (`grep` sur `docs/`, `crates/`, `scripts/`) ; G12 (décompte normalisé), G19 (aucune URL `raw` dans le
pilote ; `gabarit-section.tex` lu par la garde), G26 (empreintes, noms hors liste) ; tous les tests qui lisent les
manuels (`textes_coherents`, `configuration_transmise`, `audit_route_registry`, `mcp_matrice_manuel`, `vat_rates`) ;
l'inventaire des règles par bloc ; les numéros d'issue et mentions de version du chapitre ; le branchement en CI
(`ci.yml`, `gate-ci.sh`, filtre des artefacts) ; l'emploi de `station-place` ; le contraste de #1782 ; l'état des
issues #1507 et #1782 (ouvertes, lecture `gh` seule).

**Axes non exercés** : le contrôle de chaque règle contre le code (l'étape 0 de F6 le fait, règle par règle) ; la
conformité de chaque libellé d'écran cité au catalogue fr-CH et au menu (prémisse de l'étape 0) ; la recherche des
issues `documentation` du chapitre (étape 0) ; aucune compilation LaTeX ni aucun gate (interdits de la passe) ; le PDF
du manuel n'a pas été aplati, la passe portant sur la fiche et non sur un texte réécrit.

**Statut** : la passe rend des findings au-dessus de LOW ; la fiche reste `drafted`. Une passe P2, en contexte frais,
sur **Sonnet** (règle d'alternance), est à lancer sur ce commit.

## Validation P2

*Passe P2 du 2026-12-02 (`bmad-create-story validate`, adversariale, complète), Sonnet 5.5, contexte frais, sur la fiche
à `3eafcaf4b` ; base du code : `34e48cb25` (le manuel est identique, relu aux lignes citées). Lectures en lecture seule
(`grep`, `sed -n`, un calcul WCAG et un décompte Python hors dépôt) ; aucun gate, aucune compilation.*

**Décompte : 0 HIGH, 3 MEDIUM (W1 à W3), 5 LOW (W4 à W8) — 8 findings**, tous corrigés dans la fiche par ce commit.

| # | Sév. | Constat (preuve) | Correctif |
|---|---|---|---|
| W1 | MEDIUM | F3 disait que le glossaire « reste sous les gardes qui le lisaient ». Faux pour celles qui nomment `user-manual.tex` en dur : la table de G4-bis (`textes_coherents.rs:472`) et `G25_DOCUMENTS` (ligne 2761) ne passent pas par `manuels_fr()`. Le glossaire, sorti de `user-manual.tex`, échappait à « compte analytique, jamais projet » et aux numéros de compte en exemple. | F3 (conséquence 1), AC9. |
| W2 | MEDIUM | F4 ne faisait pas finir une phrase au **début** d'un environnement de liste : « Le refus nomme son motif~: » + `\begin{itemize}` se collait au premier item (2323, 2293). Faux blocage assuré. Séquences de contrôle sans argument (`\keshAttention\ `, `\faLightbulb\ `, `\medskip`) et titre d'encadré à accolades imbriquées non définis. | F4, tests nommés. |
| W3 | MEDIUM | D17 (F7) sans critère d'acceptation : rien ne contrôlait que les 10 numéros d'issue et les formules « depuis la version » avaient quitté le chapitre. | AC15 neuf, F7 (décompte 29 recompté). |
| W4 | LOW | La contradiction 1735 / 2323 n'était pas tranchée : le code la tranche (`invoices.rs:1733`, `emailed_at.is_some()`, seul critère) ; 2323 juste, « remise (papier compris) » fausse. Deux règles du code omises (état non validé, version périmée), les droits (4 sites) et deux règles du bloc 1735 absents de l'inventaire. | F6. |
| W5 | LOW | Citations entre guillemets : un texte long mis entre guillemets passerait pour un mot, et le script ne peut pas le vérifier. | F4 (angle mort assumé, règle relue). |
| W6 | LOW | Le `\paragraph{…}` (sept emplois dans le pilote) n'était pas traité par `structure`. | F4 (erreur de structure). |
| W7 | LOW | `Makefile` : la dépendance du glossaire doit s'ajouter par une ligne seule ; modifier la règle `%.pdf` risquait de changer `$<`. | F3 (conséquence 2). |
| W8 | LOW | G12 : 11 occurrences, 9 hors du pilote ; le seuil de 7 se rapprochera au fil de l'epic ; `vat_rates` lit aussi le glossaire. | AC9. |

**Contrôles qui n'ont rien trouvé** (lus au code) : le changement de `manuels_fr()` par liste fermée de fragments avec
assertion positive est sain (`manuels_fr()` appelée aux lignes 169, 201, 670, 1424 et 1908 ; la garde d'effectif
`presents == manuels.len()` est la seule qui rougit) ; `configuration_transmise::corpus_texte` (ligne 1200) et
`vat_rates` (ligne 408) lisent tous les `.tex` sans en fixer le nombre (`!tex.is_empty()`, `lus >= 3`), donc ne rougissent
pas ; aucun fragment de `MULTI_SOCIETE_ASSUME` ni exception de G25 (`user-manual.tex`) ne tombe dans le pilote ni dans
l'annexe (G18 : lignes 1355 et 5448 ; `MULTI_SOCIETE_TOTAL` = 23 inchangé) ; le branchement en CI (étape au début du job
`backend`, `python3` de `ubuntu-24.04`, `tomllib` ≥ 3.11) ne touche aucune garde de `ci.yml` (`gate-ci.test.sh` ne lit que
la ligne `run: cargo test`, la boucle des migrations et le seed) ; `docs/ci.md` décrit déjà le job `backend` (ligne 38) ;
les huit étiquettes existent aux lignes 1785, 1815, 1887, 1906, 2009, 2175, 2212 (`sec:avoirs`) et 2269
(`sec:suppression-facture`) — le tableau de la fiche donne 2211 et 2268, qui sont celles du `\subsection` — et leurs
renvois hors du chapitre existent (246, 706, 980, 1014, 1238, 1277, 1628, 4176 et suivants) ; `sec:facturation` n'existe
nulle part (`grep` sur `docs/`, `crates/`, `scripts/`) ; l'inventaire de 32 blocs couvre chaque `\subsection`,
`\subsubsection`, `\paragraph` et encadré du chapitre (balayage des 14 sous-sections, 1722 à 2351) ; aucun terme de
tiers hors lignes 1828 et 1862 ; les 5 `\keshscreenshot` du pilote sont les 5 `% TODO capture` annoncés ; 23 PNG et le
plus lourd à 174 299 octets ; contraste de #1782 recalculé (3,19 / 5,02 / 7,09) ; `keshWarning` sert aussi la brochure
(lignes 174, 176, 476) : changer la valeur la touche, ce que l'AC11 (« les trois documents recompilent ») couvre.

**Axes exercés** : `manuels_fr()` et toutes les gardes qui lisent un manuel (liste complète des 15 sites `user-manual.tex`,
G2, G4, G4-bis, G12, G18, G25, G27, `configuration_transmise`, `vat_rates`) ; le branchement en CI et `docs/ci.md` ; la
mesurabilité des règles de F4 sur le texte réel du chapitre (listes, encadrés, abréviations en usage : `cf.` 16 fois,
`ex.`, `p.~ex.`, formules, `\texttt`, guillemets) ; l'inventaire des 32 blocs par balayage des lignes ; le
`\label{sec:facturation}` et les huit autres ; la contradiction 1735 / 2323 au code (`unvalidate`) ; les mentions
« avant la version X » (29 occurrences, 10 numéros d'issue) ; G12 (11 occurrences dont 2 dans le pilote) ; la forme
technique du gabarit contre `kesh-style.sty` (lignes 20, 130 à 147, 304 à 313, 355 à 365) ; le `Makefile`.

**Axes non exercés** : le contrôle de chaque règle contre le code, règle par règle (étape 0 de F6, hors de portée d'une
validation de fiche) ; la conformité de chaque libellé d'écran cité au catalogue fr-CH ; l'exécution de la mesure sur le
texte (le script n'existe pas : les faux positifs listés sont ceux que la lecture du texte fait prévoir, non des
mesures) ; aucune compilation LaTeX ni aucun gate (interdits de la passe) ; le PDF n'a pas été aplati ; l'état des
issues #1507 et #1782 (aucune commande `gh`, par consigne).

**Statut** : la passe rend 3 MEDIUM ; la fiche reste `drafted`. Une passe P3 (changement de modèle : Opus), en contexte
frais, est à lancer sur ce commit (`bmad-create-story validate`, règle d'itération : arrêt à une passe sans finding
au-dessus de LOW).

## Validation P3

*Passe P3 du 2026-12-02 (`bmad-create-story validate`, adversariale, complète), Opus 5.5, contexte frais, sur la fiche
à `ab51eb6be` ; base du code : `34e48cb25` (`git diff --quiet 34e48cb25 HEAD -- crates` : identique ; le manuel aussi).
Lectures et calculs en lecture seule (`grep`, `sed -n`, analyses Python `-I` du chapitre extrait hors dépôt) ; aucun
gate, aucune compilation, aucune commande `gh`.*

**Décompte : 0 HIGH, 3 MEDIUM (X1 à X3), 4 LOW (X4 à X7) — 7 findings**, tous corrigés dans la fiche par ce commit.

| # | Sév. | Constat (preuve) | Correctif |
|---|---|---|---|
| X1 | MEDIUM | La P2 (W1) fait entrer le glossaire dans `G25_DOCUMENTS` ; or G25 exige de chaque document `texte.lines().count() > 100` (`textes_coherents.rs:3224`). Le glossaire, une entrée par ligne, en a une cinquantaine : G25 rougirait « lu à vide » sans défaut, et l'agent serait tenté d'abaisser le seuil pour tous. | F3 (conséquence 1 : preuve de lecture propre au glossaire, seuil gardé pour les autres), AC9. |
| X2 | MEDIUM | AC15 (né de W3) n'est pas exécutable. Son motif `version~?[ ]?[0-9]+\.[0-9]+` voit **29** des **42** mentions de version du chapitre : il manque « la 0.17.7 » (4), « la 0.18.0 » (2), « la 0.15.0 », « Jusqu'à la 0.17.6 », « la v0.12.1 », « version v0.12.1 », « version v0.6 », « version \textbf{0.7} », « (Kesh 0.12) » — dont la forme même que F7 cite comme historique. Et « aucune formule « jusqu'à la » » interdit du français ordinaire (« jusqu'à la mise », relevé dans le chapitre). Les bornes de l'extrait mesuré n'étaient pas dites. | F7 (décompte 42, motif), AC15 (motif, tournures permises, extrait entre bornes). |
| X3 | MEDIUM | AC3 demande, en plus des 33 entrées gardées **à l'identique**, une entrée pour « avoir », « échéance » et « QR-facture » ; les trois notions ont déjà la leur (`Avoir (note de crédit)`, `Échéance`, `QR Bill`). Soit deux entrées par notion (contre D2), soit le texte de l'annexe change (contre la comparaison de l'AC3). | F3 (pas de doublon, entrées existantes complétées, `QR Bill` → `QR-facture`), AC3 (exceptions listées). |
| X4 | LOW | La troisième colonne du glossaire sera lue par les gardes négatives (`manuels_fr()` : G2, G4, G5, G20 ; G25 ; G26) : un terme à éviter comme « Réglages » ou « projet » les ferait rougir. Piège latent, aucune entrée requise du pilote n'y tombe. | F3 (aucun terme interdit par une garde dans la troisième colonne ; le guide nomme la garde). |
| X5 | LOW | Citations à guillemets **imbriqués** (deux à la ligne 1871) : une lecture non gourmande ferme la citation au guillemet intérieur. | F4 (lecture avec profondeur), test. |
| X6 | LOW | `&` coupe une phrase, mais `\&` est du texte (ligne 1871) ; l'espace insécable `~` n'était pas dite blanc (« version~0.17.5 » compterait un mot). | F4, test. |
| X7 | LOW | F4 excluait les arguments de `\keshscreenshot`, légende comprise ; la 77-1b (AC3) affirme que `langage-clair.py ci` mesure la légende. | F4 (nom de fichier exclu, légende mesurée), test. |

**Inventaire clos des sites de `textes_coherents.rs` qui nomment un fichier du manuel français en dur** (relevé
`grep -n 'docs/manual\|user-manual\|admin-manual'` sur le fichier, 3 852 lignes à `34e48cb25` ; chaque site résolu) :

| Site (ligne) | Garde | Ce qu'il lit | Sort du glossaire |
|---|---|---|---|
| 58-88 | `manuels_fr()` | les trois manuels, effectif fermé | change (F3, fragment inclus) ; lu ensuite par ses appelants G2, G4, G5, G18, G20 (lignes 169, 201, 670, 1424, 1908) |
| 172 | G2, positive | `\emph{Paramètres}` (lignes 67, 424… hors pilote) | sans objet |
| 221-222 | G4, positives | « Kesh fournit trois plans comptables » (456) | sans objet |
| 472 | G4-bis, table propre | numéros de compte | **reçoit le glossaire** (F3) |
| 622-627 | G4-ter, liste propre | admin, brochure, README, guide d'API ; l'utilisateur est laissé à G4-bis | couvert par G4-bis, rien à ajouter |
| 677 | G5, positive | « L'import ne se déclenche pas tout seul » (2974) | sans objet |
| 706 | G6 | guide d'API et manuel d'administration | sans objet |
| 1395-1405 | G12 | marqueur normalisé, 11 occurrences dont 2 au pilote, 7 exigées | sans objet (AC9) |
| 1479-1576 | G18, fragments assumés | phrases nommées par fichier ; aucune au pilote ni à l'annexe (P2) | sans objet |
| 1677 | G18-bis | phrases de connexion (87, 99) | sans objet |
| 1828 | G19 | **tous** les `.tex` sous `docs/manual` | lit déjà le glossaire et `gabarit-section.tex` |
| 1918-1922 | G20, positives | « propre compte de banque » (375, 2042 au pilote, 2730, 2945, 4109) ; « Compte comptable lié » | la réécriture peut retirer 2042 : quatre sites restent |
| 2762 | G25, `G25_DOCUMENTS` | « projet » | **reçoit le glossaire**, avec sa preuve de lecture propre (X1) |
| 2797-2874 | G25, exceptions | manuel d'administration et brochure seuls | sans objet |
| 3231 | G25, positive | « Comptes analytiques » (5221) | sans objet |
| 3305 | G26 | fichiers versionnés (`git ls-files`) | lit le glossaire une fois commité |
| 3841 | G27 | bloc `% exemple-presentation` (4784-4802) | sans objet |

Hors du fichier : `configuration_transmise.rs:1200` et `vat_rates.rs:408` lisent tous les `.tex` (glossaire compris) ;
la positive de `vat_rates` (`\textbf{TVA due} : la TVA facturée`, ligne 5054 ; `\textbf{Taux TVA}`, 1704) est hors du
pilote ; `audit_route_registry`, `mcp_matrice_manuel`, `configuration_transmise.rs:3122` et
`scripts/synology/recette.sh:31` ne lisent que le manuel d'administration ; `ci-seuls-artefacts.test.sh:118` écrit un
`.tex` dans un dépôt jetable. Aucun autre lecteur (`grep -rln 'user-manual\.tex\|manual/fr'` sur `*.rs`, `*.ts`,
`*.sh`, `*.py`, `*.yml`, `Makefile`).

**Le script de mesure contre le chapitre actuel** (extrait 1722-2351, analysé en lecture seule) : environnements
présents — `itemize` (14), `enumerate` (2), `keshnote` (9), `keshwarning` (9), `keshtip` (5, dont un titre à accolades
imbriquées), `sloppypar` (1) ; ni tableau, ni note de bas de page, ni `lstlisting`. Séquences sans argument :
`\keshAttention` (3), `\medskip` (4), `\noindent` (4), `\ldots` (4), `\textbackslash` (1), `\faLightbulb` (1).
Abréviations employées : `cf.` (16), `etc.` (3), `ex.` (2), `p.~ex.`, `art.`, `Art.`, `al.`, `ch.` — toutes dans la
liste fermée. Guillemets : 77 ouvrants, 77 fermants, deux imbrications (X5). Avec X5 à X7 corrigés, la règle ne
produit pas de faux blocage prévisible ; les phrases longues restantes sont de vrais dépassements, que la réécriture
traite.

**Sondage des règles contre le code** (dix règles du chapitre, lues au code à `34e48cb25`) : huit lignes imprimées au
plus (`invoice_pdf_service.rs:93`) ; numéro de facture de 64 octets au plus (`kesh-core/src/invoice_format.rs:17-20`,
`errors.rs:2662`) ; `{SEQ:NN}` de 1 à 10 (`invoice_format.rs:34`, `MAX_SEQ_PADDING`) ; lot de rappels de 20
(`invoice_email.rs:945`, `REMINDER_BATCH_MAX`) ; e-mail de 320 caractères (`contacts.rs:41`) ; adresse 70 / localité 35
(`kesh-qrbill/src/types.rs:39-40`) ; montant minimum comparé au total arrondi, au centime, égal admis
(`invoices.rs:2305-2318`) ; dévalidation refusée hors statut validé (`invoices.rs:1659-1660`) ; refus « envoyée » sur
`emailed_at` seul (`invoices.rs:1733`) ; `1.234` ambigu (`frontend/src/lib/features/journal-entries/fx.ts:149`, lecteur
de montant partagé : le rattachement au champ de prix de la facture reste à confirmer à l'étape 0). **Dix sur dix
concordent.** **La contradiction est confirmée** : `unvalidate` (`invoices.rs:1637`) ne refuse « envoyée » que sur
`current.emailed_at.is_some()` (1733) ; le commentaire des lignes 1727 à 1729 dit qu'un PDF transmis à la main ne laisse
aucune trace ; la ligne 2323 du manuel est juste, « ou déjà remise (papier compris) » (1735) est faux.

**Recyclage** (règle de splitting préventif, à déclarer au Project Lead) : **le signal est présent.** En P2, deux
MEDIUM sur trois naissaient des corrections de la P1 (W1 corrigeait une phrase posée par V1 ; W2 précisait l'unité de
phrase posée par V3 ; W3 était d'origine, D17 sans AC). En P3, deux MEDIUM sur trois naissent des corrections de la P2
(X1 de W1, X2 de W3) ; X3 est d'origine (texte de la fiche rédigée). La sévérité maximale est égale d'une passe à
l'autre (MEDIUM), et le nombre de MEDIUM ne baisse pas (3, 3). Le découpage reste au jugement du Project Lead ; la
tendance d'ensemble décroît (14, 8, 7 findings), et les défauts nés des correctifs portent sur des **critères de
contrôle** (gardes, motifs), non sur le texte à écrire.

**Axes exercés** : l'inventaire clos des sites de `textes_coherents.rs` et des autres lecteurs du manuel ; chaque
assertion positive ou « lu à vide » contre un fichier de 50 lignes ; les gardes négatives contre la troisième colonne
du glossaire ; le script de mesure contre le texte réel (environnements, séquences sans argument, titres d'encadré,
guillemets, `&`, `~`, abréviations) ; AC15 et F7 recomptés (numéros d'issue : 10, confirmé ; mentions de version : 42) ;
dix règles contre le code ; la contradiction 1735 / 2323 ; les 33 entrées du glossaire contre la liste de l'AC3 ; la
légende des captures contre la 77-1b ; le recyclage.

**Axes non exercés** : le contrôle **de chaque** règle contre le code (dix sondées, l'étape 0 fait le reste) ; la
conformité de chaque libellé d'écran au catalogue fr-CH ; la recherche des issues `documentation` (aucune commande
`gh`, par consigne) ; aucune compilation LaTeX, aucun gate, aucun PDF aplati (le texte réécrit n'existe pas) ; le
script n'existe pas : l'analyse du chapitre est une simulation de ses règles, non une mesure.

**Statut** : la passe rend 3 MEDIUM ; la fiche reste `drafted`. Une passe P4 (Sonnet), en contexte frais, est à
lancer sur ce commit ; le signal de recyclage va d'abord au Project Lead.

## Dev Agent Record

### Agent Model Used

Opus 5.5 (`bmad-dev-story`, 2026-12-02), worktree `kesh-77-1`. Les quatre relevés de règles contre le code (étape 0,
F6) ont été faits par quatre agents de lecture (Sonnet 5.5), un par tranche du texte de départ ; leurs sites ont
été repris et, pour les points discutés, relus (`AccountLink.svelte`, contraste, glossaire).

### Debug Log References

Journaux et pièces hors du dépôt, `kesh-gate-logs/e77/77-1a/` : `mesures.md`, `mesure-avant.txt`,
`mesure-apres.txt`, `recoupement-phrases.txt`, `pilote-avant.pdf`, `pilote-apres.pdf`, `user-manual-{avant,apres}.pdf`
et `.texlog`, `make-*.log`, `gate-textes-coherents.log`, `glossaire-diff.txt`, `gabarit/` (compilation seule de
`gabarit-section.tex`).

### Completion Notes List

**Étape 0.**

- Base : `git diff --stat origin/main HEAD -- docs crates` vide à l'ouverture ; `origin/main` = `34e48cb25`.
- Bornes du chapitre confirmées (1722 à 2350, `\section{Factures fournisseurs et paiements}` à 2352).
- Issues `documentation` ouvertes (lecture `gh issue list --label documentation --state open --search <mot>`, mots
  facture, rappel, avoir, règlement, QR) : seule **#1065** vise ce chapitre (« rendre au compte son type d'origine »
  ne vaut pas pour une désignation jamais du bon type). Traitée dans la story (§ « Valider une facture » : la
  désignation d'un autre compte est la voie générale, le retour au type d'origine celle d'un compte retypé).
  #1264, #1275 (règlement et dé-rapprochement groupés), #1068, #1384 (fiche, code) et #1692, #709 (autres
  chapitres) sont hors périmètre. **À fermer par la PR, après revue : #1065.**
- Intitulés des trois parties : « Ce que c'est », « Comment faire », « Règles et limites » (redéfinissables par
  `\keshtitreconcept`, `\keshtitremiseenoeuvre`, `\keshtitreregles` pour les traductions).
- Structure F5 retenue avec quatre ajustements (36 sections au lieu de 32), chacun pour séparer deux concepts :
  « L'ordre des lignes » sort de « Les lignes de facture » ; « Une modification de la société faite entre-temps »
  sort de « Corriger l'adresse et le nom » ; « Ce que le PDF imprime » sort des caractères admis ; « Supprimer un
  brouillon » et « Dévalider une facture » restent séparés (F5, 31 et 32). Le chapitre s'ouvre sur un paragraphe
  d'introduction ; « Le prix et le taux de TVA d'une ligne » réunit les deux saisies chiffrées d'une ligne (un
  seul concept : ce que Kesh lit d'une ligne chiffrée).
- Libellés d'écran : relus au catalogue fr-CH par les relevés (*Ligne libre*, *Depuis catalogue*, *Commentaire*,
  *Valider*, *Dévalider*, *Supprimer*, *Créer un avoir*, *Échéancier*, *Rappels*, *Régler*, *Relire*, *Solder le
  reste*, *Annuler le solde*, *Refiger le document*, *Télécharger PDF*, *Suspendre les rappels*, *Reprendre les
  rappels*, *Carnet d'adresses*…). Deux écarts du texte de départ : le menu des contacts s'appelle *Carnet
  d'adresses* (FTL:122), non « Contacts » ; *Rappels* est une entrée du menu *Quotidien*, non un sous-menu de
  *Factures* (`+layout.svelte:107-109`). Le repli en dur du menu dit « Facturer » (`+layout.svelte:107`) quand
  le catalogue dit « Factures » (FTL:123) : écart de code, hors périmètre, **issue à ouvrir** (P4).
- Inventaire des règles : `77-1a-inventaire-regles.md` (annexe de ce Dev Agent Record), 416 règles `R###` avec
  ligne de départ, section d'arrivée et site dans le code, et 5 règles écartées avec leur preuve.

**Contradiction 1735 / 2323 (F6).** Confirmée au code : `unvalidate` ne refuse « envoyée » que sur
`current.emailed_at.is_some()` (`invoices.rs:1733`), et `emailed_at` n'est posé que par `mark_emailed`
(`invoices.rs:2843`). « ou déjà remise (papier compris) » est écartée ; un encadré de « Dévalider une facture »
(R415) dit qu'une facture remise à la main se dévalide.

**Écarts du texte de départ démentis par le code** (corrigés dans le chapitre ; aucune issue à ouvrir, le manuel
réécrit les corrige) : le champ « Remarques » n'existe pas ; l'échéancier n'a pas de fenêtre « à échoir dans les
30 jours » (filtres *Toutes*, *Impayées*, *En retard*, *Payées*). Nuances reprises : « exercice déclaré » devient
« exercice clôturé » ; le compte par défaut s'affiche suivi de « (défaut société) » ; une annulation de
règlement laisse la facture validée (non « repasse validée ») ; le double envoi d'un rappel n'est bloqué qu'à
l'écran (le serveur n'interdit pas un second envoi du même niveau : relevé, non une erreur du manuel réécrit).

**Glossaire (AC3).**

- 33 entrées converties en `\keshterme`, 14 ajoutées (brouillon, compte de produit, débiteur, dévalider,
  échéancier, facture, frais de rappel, numéro de client, PDF figé, rappel, règlement, reste dû, solder le
  reste, valider) : 47 entrées, `\label{sec:glossaire-comptable}` posé.
- Comparaison du texte de l'annexe, PDF aplati avant et après (`glossaire-diff.txt`) : seules des insertions, plus
  les deux remplacements prévus.
- Exceptions de F3, texte avant → après :
  - `QR Bill` → `QR-facture` (définition gardée, « Standard suisse 2020+ de facture avec QR code (SIX Group). ») ;
  - `QR-IBAN` : « IBAN spécial pour les paiements QR Bill avec référence structurée. » → « … pour les paiements
    par QR-facture avec référence structurée. » ;
  - `Avoir (note de crédit)` et `Échéance` : texte rendu inchangé ; troisième colonne ajoutée.
- Choix pour « note de crédit » : terme à éviter dans le corps du texte ; il reste annoncé comme synonyme dans
  le titre de l'entrée, que l'AC3 interdit de changer.
- Concordance avec `docs/i18n-glossaire.md` :
  - facture, avoir, brouillon, valider, dévalider, échéance, règlement, QR-facture et numéro de client égalent
    les lemmes ;
  - écart : le lemme « rappel / relance » est double ; le glossaire comptable retient « rappel », comme l'écran,
    et met « relance » en terme à éviter ;
  - les autres termes ajoutés suivent les libellés du catalogue (« Reste dû », « Solder le reste », «
    Échéancier », « Frais de rappel »).
- Aucun terme interdit par une garde dans la troisième colonne (conséquence 3 de F3).
- Second glossaire du manuel d'administration (`admin-manual.tex`, entrée « QR Bill ») : écart avec « QR-facture »
  laissé à la 77-25.

**Gabarit (AC2) et #1782 (AC11).**

- `\keshconcept`, `\keshmiseenoeuvre` et `\keshregles` sont des `\subsubsection*` ; `keshetapes` vient de
  `\newlist` d'`enumitem`, avec son propre `\setlist` ; `\keshterme` rend `\item[{#1}] #2`.
- `gabarit-section.tex` se compile seul depuis `shared/` (journal sans erreur, `gabarit/compile.log`).
- #1782 : nouvelle couleur `keshWarningText` = `B45309`, employée en `coltitle` de `keshwarning`. Contraste sur
  blanc, formule WCAG (luminance relative, `(1,05)/(L+0,05)`) : `D97706` 3,19:1, `B45309` 5,02:1. Le cadre et le
  fond gardent `keshWarning`, et la brochure n'emploie pas `coltitle`.

**Mesure (AC4, AC5).** Le script a été corrigé pendant la réécriture, et la mesure « avant » refaite avec la version
finale :

- un `\paragraph` en continu est mesuré, non sauté ;
- une cellule de tableau compte comme une phrase ;
- un tableau ne compte pas comme un paragraphe ;
- « etc. » n'est pas une abréviation.

Commandes :

- avant : `python3 -I scripts/langage-clair.py mesure <copie de 34e48cb25>/docs/manual/fr/user-manual.tex --lignes 1722-2350 --detail` ;
- après : `python3 -I scripts/langage-clair.py mesure docs/manual/fr/user-manual.tex --label sec:facturation --detail`,
  puis `glossaire` et `structure`, avec les mêmes arguments.

| Mesure | Avant | Après |
|---|---|---|
| Phrases | 474 | 858 |
| Mots par phrase, moyenne / médiane | 23,5 / 20 | 10,7 / 10 |
| Plus longue | 127 mots (ligne 1847) | 25 mots |
| Au-dessus de 25 mots | 174 | 0 |
| Paragraphes de plus de 5 phrases | 19 | 0 |
| Erreurs de `structure` | 28 | 0 |
| Termes à éviter (`glossaire`) | — | 0 |
| Marqueurs `% R###` | — | 416 |

Les chiffres « après » ont été mesurés au commit de la réécriture. Les remédiations suivantes (#1065, R416) sont
remesurées au dernier commit, voir le Change Log.

Recoupement du chiffre « avant » par une méthode indépendante (PDF aplati par `pdftotext`, dix phrases tirées au
hasard avec la graine 77, mots comptés par `wc -w`) : 4 phrases sur 10 dépassent 25 mots, pour une moyenne de 28,2.
Le script donne 37 % au-dessus de 25 mots et une moyenne de 23,5. L'ordre de grandeur concorde ; `wc -w` compte en
plus la ponctuation isolée. Aucun faux positif du script n'est resté à relire sur le chapitre réécrit. Angle mort
déclaré : une citation « … » compte pour un mot.

**AC15 — issues et versions.** L'extrait du chapitre s'obtient par
`awk '/label\{sec:facturation\}/{p=1} /^\\section\{Factures fournisseurs/{p=0} p' docs/manual/fr/user-manual.tex`.

- `grep -o '\\#[0-9]\+' | wc -l` donne **0**.
- Le motif de F7 donne 8 occurrences :
  - 1 faux positif, « version 2.2 » de la norme de la QR-facture ;
  - 7 mentions qui conditionnent une règle sur des données anciennes, gardées parce que la version est le seul
    repère, et soumises au jugement du Project Lead (D5) :

| Mention | Règle conditionnée |
|---|---|
| version 0.12.1 | R213 : une facture envoyée avant cette version a pu être figée après coup |
| version 0.15.0 | R221 : une sauvegarde d'avant cette version n'emporte pas le fichier figé |
| version 0.12.1 | R312 : une facture créditée et réglée ne vient que de données d'avant cette version |
| version 0.13 | R327 : un avoir émis avant cette version sur un autre compte n'est pas lettré |
| version 0.12.1 | R327 : une facture créditée et réglée avant cette version n'est pas lettrée |
| version 0.13 | R331 : les pièces soldées avant cette version ont été lettrées par la mise à jour |
| version 0.12 | R333 : une facture réglée avant cette version porte « payée » sans règlement |

Les mentions d'une version comme seule condition d'un réglage ont été réécrites par ce que l'utilisateur voit :

- « société configurée avant la version 0.17.4 » devient « Si le pays enregistré n'est pas un code connu » ;
- « nom saisi avant la version 0.19.1 » devient « Kesh refuse un caractère que la QR-facture n'admet pas » ;
- « sous-comptes créés avant la version 0.22.0 » devient « Un compte désigné qui porte des sous-comptes » ;
- le format sans compteur et le contrôle préventif ne nomment plus de version.

**AC7 — recompte.** 416 marqueurs `% R###` dans le chapitre, tous distincts ; la liste du chapitre et celle de
l'inventaire sont identiques (`diff` vide). L'inventaire compte 416 règles gardées ou ajoutées (dont 37 marquées
« ajoutée ») et 5 écartées, avec leur preuve. Commandes dans l'inventaire, § « Recompte ».

**AC8 — renvois.**

- Les huit étiquettes sont conservées, et `sec:facturation` est posée. Étiquettes neuves : `sec:lignes-facture`,
  `sec:numerotation-factures`, `sec:langue-civilite`, `sec:rappel-reclame`, `sec:annuler-reglement`.
- Les deux renvois d'autres chapitres qui citaient le titre « Supprimer ou dévalider une facture » (lignes 1065 et
  1148) nomment « Dévalider une facture » et portent `\S\ref{sec:suppression-facture}`.
- Le manuel d'administration cite « Relancer les débiteurs » : ce titre est gardé pour la section des rappels.
- L'encadré « Avoir ou dévalidation ? » existe.
- Le journal de `make user` ne porte aucune référence indéfinie. La seule ligne « Rerun » est la bannière du paquet
  `rerunfilecheck`, présente aussi avant. Le PDF aplati ne contient aucun « ?? ».

**AC10 — mise en page.**

- Les Overfull \hbox « in paragraph » passent de 43 avant à 43 après (un débordement de 0,64 pt, à la ligne de
  R324, a été corrigé).
- Les Overfull « detected at line » de la table des matières passent de 89 à 125. Les numéros 11.10 à 11.36 y
  débordent de 3,3 pt : c'est un défaut du style existant, qui touche toute section de plus de neuf
  sous-sections.
- Je n'ai pas changé le style de la table des matières : l'AC2 interdit de changer le rendu des autres sections.
  Le point est signalé au Project Lead, qui décide. AC10 n'est donc **pas** tenu à la lettre.
- Relecture du PDF : les quatre tableaux du chapitre ne sont pas coupés, et le chapitre ne porte aucun listing.

**AC9 — gardes.** Aucune garde n'a été changée. Les 20 lignes de `textes_coherents.rs` qui nomment
`user-manual.tex` lisent le même fichier, sans changement (`grep -n 'user-manual.tex'`, 20 lignes). Points relus
dans le texte réécrit :

- G12 : « en commençant par le plus récent » est gardé deux fois dans le chapitre (R314, R320) ;
- G25 : aucun « projet » (« compte analytique archivé », R064) ;
- G2 : aucun « Réglages » ;
- G4-bis : comptes 1100, 2200, 3000, 3200, 3200.1, comme avant ;
- G26 : aucun nom de tiers (les banques et le logiciel de traitement de texte sont retirés) ;
- G19 : aucune URL `raw`.

Les gates réellement exécutés sont dans le Change Log.

**Actions demandées à l'orchestrateur.**

- Ouvrir une issue P4 : le repli en dur du menu « Facturer » (`+layout.svelte:107`) diffère du catalogue
  « Factures ».
- Fermer #1065 par la PR, après revue.
- Arbitrage du Project Lead sur la table des matières (AC10).
- Jugement du Project Lead sur pièce (AC12).

**Remédiation de la revue de code P1 (0 CRITICAL, 0 HIGH, 11 MEDIUM, 14 LOW), en un lot.** Chaque prémisse lue au
code avant correction :

- M1 : le compte analytique est porté par la facture (`invoices.rs` du dépôt, 2244-2261, `invoice_before.project_id`)
  → R064 « Une facture dont le compte analytique est archivé ne se valide pas » ; champ *Compte analytique
  (optionnel)* présenté dans « Créer une facture » (étape, R419, R420 ; `InvoiceForm.svelte:255, 960-990`).
- M2 : R276 « compte bancaire », R317 « compte comptable ». M3 : R153 rend la condition de `{YEAR}`.
- M4 : libellés exacts *Envoyer un rappel*, *Envoyer le rappel*, *Envoyer les rappels sélectionnés* (FTL:3055, 3065,
  3072), aux trois procédures. M5 : § 28 (a), écriture inverse datée du règlement ou du solde (FTL:953-954).
- M6 : R389 dit le geste. M7 : guide § 8, *Quotidien* → *Échéancier* (`+layout.svelte:101-108`).
- M8 : voix active appliquée, règle du guide inchangée. Passives « est/sont/reste(nt) refusé(e)(s) » dans le
  chapitre : 26 → 0 ; « Kesh refuse » : 12 → 50 (`grep -c` entre les bornes du chapitre). Restent des participes
  adjectifs (« un PDF refusé dans un lot ») et les titres « Un règlement refusé… », « Un avoir refusé… ».
- M9 : entrée « Avoir » : « annule entièrement », « Kesh n'émet pas d'avoir partiel ».
- M10 : puces fusionnées, chacune lisible seule, deux marqueurs `% R### % R###` sur une même puce : R099+R101,
  R154+R155, R157+R158, R180+R181, R198+R199, R273+R274, R300+R301, R302+R303, R331+R332 ; puces rendues autonomes
  sans fusion : R112, R123, R177, R186, R279, R285, R370, R373 (et R156, R178, R179, R182, R183, R329). Pas de
  tableau : les puces suffisent.
- M11 : section neuve « Un avoir refusé pour un compte archivé » (`sec:avoir-compte-archive`, § 35, R383-R390, trois
  parties) ; § 34 y renvoie ; les sections suivantes deviennent 36 et 37.
- L1 : versions retirées de R312, R327 (second membre), R333 ; R213 par *Document figé le* postérieur à *Envoyée
  le* ; gardées R221, R327 (premier membre), R331. L2 : R090 rend le seuil saisi avant la 0.19.1.
- L3 : R185 vérifiée à `pdf.rs:1393-1430` (`texte_de_commentaire`) : tout caractère hors WinAnsi retiré (« − »,
  grec sauf µ, flèches, émojis, invisibles), tout autre blanc imprimé comme une espace.
- L4 : *Conditions de paiement* (R417, R418 ; `routes/invoices.rs:59, 659-662`, `pdf.rs:864-873`).
- L5, L6 : guide § 2 (exemple « après » avec « moins avec un récapitulatif ») et § 1 (principes d'ISO 24495-1, dont
  « pertinent »).
- L7, glossaire : « Grand livre » ; « QR-facture » sans « SIX Group » ni « 2020+ » ; « Écriture en partie double »
  fusionnée dans « Partie double » ; « Contre-passation » et « Mise en demeure » ajoutées. 47 → 48 entrées.
- L8 (#1839) et L14 (table des matières) : non touchés, comme demandé.
- L9 : gabarit aligné (« ni numéro définitif ni écriture comptable », texte et entrée), compilé seul.
- L10 : répétitions de R010 (concept du § 1) et de R020 (concept du § 2) retirées. L11 : « serveur » → « Kesh »
  (R004, R035, R290).
- L12 : rendus le renvoi `sec:paiements-fournisseurs` et l'encadré de l'avoir partiel (§ 34), « Pourquoi deux gestes »
  (§ 37, sans repère de version), « en cabinet, un collègue » (R390), « la valeur complète reste sur la fiche » (R142),
  « la facture reste en brouillon » (R065), le rapprochement d'une transaction entrante (§ 1, état *Payée*), « elle ne
  disparaît jamais en silence » (R345).
- L13 : R421 (règlement) et R422 (solde) : un jour de tolérance (`invoice_settlements_write.rs:173, 617`), calendrier
  borné à la date de facture (`SettleInvoiceDialog.svelte:344`, `WriteOffDialog.svelte:208`), message FTL:1018.

**Exceptions à l'AC3 ajoutées par la remédiation** (texte de l'annexe avant → après) :

- `Avoir (note de crédit)` : « Document qui annule tout ou partie d'une facture émise (l'inverse d'une facture). » →
  « Document qui annule entièrement une facture émise (l'inverse d'une facture). Kesh n'émet pas d'avoir partiel. »
  (contradiction avec R379) ;
- `QR-facture` : « Standard suisse 2020+ de facture avec QR code (SIX Group). » → « Standard suisse de facture avec
  code QR. » (aucun nom de tiers, guide § 14) ;
- `Grand-livre` → `Grand livre` (graphie du chapitre et de la section `sec:grand-livre`) ;
- `Partie double` absorbe `Écriture en partie double`, retirée (un terme par notion) : « Principe selon lequel toute
  opération s'enregistre sur au moins deux comptes, la somme des débits égalant celle des crédits. Une écriture en
  partie double respecte ce principe. »

**Mesure après la remédiation** (`--label sec:facturation`) : 896 phrases, moyenne 11,0, médiane 11, plus longue
25 mots, 0 au-dessus de 25, 0 paragraphe de plus de cinq phrases ; `glossaire` 48 entrées, 0 terme à éviter ;
`structure` 37 sous-sections, 0 erreur, 422 marqueurs distincts. Inventaire : 422 règles (43 « ajoutée ») et
5 écartées ; `diff` vide entre les marqueurs du chapitre et le tableau.

**Remédiation de la revue de code P2 (0 CRITICAL, 0 HIGH, 6 MEDIUM, 12 LOW), en un lot.** Chaque prémisse lue au
code avant correction :

- M1 (R421, R422) : la tolérance d'un jour n'existe que par l'API (`invoice_settlements_write.rs:173` et `:617`) ;
  les dialogues refusent toute date antérieure (`SettleInvoiceDialog.svelte:180`, `WriteOffDialog.svelte:103`,
  `min={invoiceDate}`). Texte : « À l'écran, aucune date antérieure à la date de facture. Par l'API, Kesh tolère
  un jour d'avance. » L'écart est tracé par **#1842** (« Règlement d'une facture : l'API tolère un jour d'avance
  sur la date de facture, l'écran aucun »). La recherche demandée (`gh issue list --search "tolère un jour"`) ne
  la rend pas, l'index de recherche n'ayant pas encore pris l'issue ouverte le jour même : elle a été trouvée par
  la liste des issues ouvertes, en lecture seule.
- M2 (R389) : rôle repris → `ACCOUNT_ROLE_ALREADY_ASSIGNED` → dialogue *Réactiver sans le rôle*
  (`accounts/+page.svelte:568-575, 1078-1091` ; FTL:298-299 ; `clear_role`, `accounts.rs` de kesh-db 2244-2257).
  Le geste est décrit dans R389 ; l'ancien geste (retirer le rôle du nouveau compte) est retiré. R390 relue :
  toujours vraie. Le § du plan comptable (`sec:plan-comptable-archivage`, ligne 699) ne décrit pas ce dialogue ;
  il n'est pas touché ici (hors du chapitre pilote) : à reprendre à sa réécriture.
- M3 : quatre états (*Annulée* : `invoice-status-cancelled`, `credit_notes.rs:843` ; ni règlement, ni envoi, ni
  suppression : `invoice_settlements_write.rs:155, 600`, R228, R393), plus *Partiellement payée* à l'écran.
- M4 : titre « Rappeler les débiteurs », étiquette `sec:relances-user` gardée.
- M5 : `needspace` est installé (`kpsewhich needspace.sty`). `kesh-style.sty` charge `needspace` et définit
  `\keshdebuttroisparties` / `\keshfintroisparties` : entre les deux, chaque `\subsection` est précédée de
  `\Needspace{7\baselineskip}`. Le chapitre de la facturation s'ouvre et se ferme par elles ; les autres chapitres
  ne changent pas. Le guide (§ 5) et le gabarit les nomment. La protection n'a pas pu se placer dans
  `\keshconcept` : la coupure tombe entre le titre de la sous-section et l'intertitre, déjà composé.
- M6 (§ 35) : le compte de TVA due contrôlé est le compte désigné aujourd'hui
  (`credit_notes.rs:545`, `settings.default_vat_payable_account_id`). Concept corrigé ; le geste de la TVA n'est
  plus écrit que dans « Comment faire » ; R388 dit le fait, sans le geste.
- L1 R404 ; L2 R302 « ne vise pas » ; L3 « gel » et « refigeage » retirés (R178, R206, R209, R214, R235), libellé
  *Refiger le document* gardé (FTL:2928) ; L4 libellés d'écran en italique (R006, R010, R043, R049, R077, R079,
  R124, R125, R127, R179, R218, R260, R263, R299, R333, R343, R345, R363, R375, R420, § 11, § 12, § 29) ;
  L5 R157 (code d'erreur retiré), R178, R182 à R185 lisibles seules ; L6 R006, R188, R216 au présent ; L7 R118
  renvoie à `sec:pdf-qr-facture` (étiquette neuve), phrase du compte principal retirée de l'exemple du § 2 ;
  L8 § 30 (*Rappel~2*, ton donné par le modèle d'e-mail, niveau 3 = mise en demeure par défaut :
  `company_dunning_settings.rs:150`, `email_template_defaults.rs:66-103`) et R342 ; L9 glossaire ; L10 R073 ;
  L11 R003 ; L12 R065, R163, R212, R399, R401, R402.

**Exceptions à l'AC3 ajoutées par la remédiation P2** (annexe du glossaire) :

- `Avoir (note de crédit)` → `Avoir` (le terme à éviter « note de crédit » ne figure plus dans le terme lui-même) ;
- `Compte analytique` : entrée neuve ;
- `Reste dû` : « … le total moins les règlements. » → « … le total moins les règlements. Solder le reste le ramène
  à zéro. » ;
- `Mise en demeure` : « Dans Kesh, c'est le niveau 3 par défaut. » ajouté.

**Mesure après la remédiation P2** (`--label sec:facturation`) : 909 phrases, moyenne 11,0, médiane 11, plus longue
25 mots, 0 au-dessus de 25, 0 paragraphe de plus de cinq phrases ; `glossaire` 49 entrées, 0 terme à éviter ;
`structure` 37 sous-sections, 0 erreur, 422 marqueurs distincts (422 marqueurs). Inventaire : 422 règles
(43 « ajoutée ») et 5 écartées ; `diff` vide entre les marqueurs du chapitre et le tableau.

**Passe de concision (décision du Project Lead du 2026-12-02).**

- Guide : point 15 neuf, *Concision* (une règle écrite une fois puis renvoyée, aucune phrase d'annonce, refus voisins
  en tableau « Kesh refuse… / Pourquoi / Que faire », le mot juste, fusion de deux règles à marqueurs gardés). **Le
  « Comment faire » sans geste reste** (le contrôle `structure` exige les trois parties) **et tient en une phrase**
  (« Rien à faire : … ») ; le point 5 le dit. Ligne de contrôle ajoutée au point 12. Ajouté en fin de guide pour ne
  pas renuméroter les points cités par l'historique de cette fiche.
- Style, entre `\keshdebuttroisparties` et `\keshfintroisparties` seulement : les trois intertitres deviennent des
  `\paragraph*` en début de ligne (gras, couleur primaire), le texte suit sur la même ligne ; « Comment faire » et
  « Règles et limites » sont précédés d'un `\Needspace{3\baselineskip}`, la `\subsection` d'un
  `\Needspace{6\baselineskip}` (7 avant : l'intertitre ne prend plus sa ligne) ; `itemize` (niveau 1) et
  `keshetapes` passent à `topsep` 0,15em, `itemsep` 0. `\keshfintroisparties` rend le `\paragraph`, les intertitres et
  les espacements d'origine. Environnement neuf `keshrefus` (`xltabular`, coupable d'une page à l'autre, en-tête
  répété), paquet `xltabular` chargé.
- Chapitre : phrases d'annonce retirées (ouverture du chapitre), « Comment faire » sans geste en une phrase,
  redites retirées au profit de renvois (R242 → R093, R336 → R229, R304/R382 courts), 91 lignes à plusieurs
  marqueurs (dont 5 lignes de tableau ; 10 avant la passe) et sept tableaux de refus (détail : inventaire, *Passe
  de concision* ; liste des groupes recoupée au chapitre, `diff` vide). Les colonnes « Que faire » sans remède dans le
  texte vérifié portent « — » : aucun remède inventé. Lus au code pendant la passe : R281
  (`invoice_settlements_write.rs:336-344`), R006 (`invoices/[id]/+page.svelte:342-354`).
- R404 n'est plus porté qu'une fois (la puce des rôles l'avait en double après fusion) : 422 marqueurs, 422 distincts.

**Mesure après la passe de concision** (détail : `kesh-gate-logs/e77/77-1a/mesures-concision.md`) : mots au PDF
11 795 → 9 343 (−20,8 %) ; pages 37 → 28 ; `mesure` 912 → 752 phrases, moyenne 11,1 → 10,5, plus longue 25, 0
au-dessus de 25, 0 paragraphe de plus de cinq phrases ; `structure` 37 sous-sections, 0 erreur, 422 marqueurs
distincts, `diff` vide avec l'inventaire ; `glossaire` 49 entrées, 0 terme. L'objectif (≈ 25 %, ≈ 25 pages) n'est
pas tenu en entier ; un essai d'interligne 1,1 dans la seule zone en trois parties donne 26 pages, **non appliqué**,
laissé à l'arbitrage du Project Lead. *(Arbitré le 2026-12-02, D20 : aucun plafond de pages, interligne gardé.)*

**Remédiation de la revue P4 de la concision (2026-12-02, un lot)** — revue 0/0/3/9. Chaque prémisse relue au code
et au catalogue fr-CH avant l'écriture (détail et sites : inventaire, *Remédiation de la revue P4*).
- M1 : remèdes écrits pour R409 (annuler le rapprochement, FTL:47), R413 (verrou reculé par un administrateur,
  comme R319) et R414 (délettrer, FTL:497). Lu au passage : le doc-comment de `invoices::unvalidate`
  (`invoices.rs:1611-1614`) tient le refus R414 pour inatteignable par la dévalidation. *(La ligne a été
  gardée alors ; la passe ciblée du 2026-12-02 l'a retirée et écartée, voir le Change Log final.)*
- M2 : R408, « le client l'a reçue » (FTL:46) ; R410 et R411 séparés, chacun son motif (FTL:492, FTL:493) ; R411
  ajoute la réouverture des exercices suivants par un administrateur, comme R314.
- M3 : le guide borne la fusion (point 15 : au plus deux marqueurs, jamais deux sujets ni deux rôles ; point 6
  accordé). Cinq lignes à trois marqueurs et 19 fusions à sujets ou rôles différents défaites ; 72 lignes à deux
  marqueurs restent, aucune à trois.
- L1 : « Pourquoi » défini au guide (une raison, jamais le contenu du message) ; motifs réécrits sur 18 lignes de tableau (R039, R044, R065, R068, R109+R110,
  R111, R270, R275, R281, R282, R300+R301, R302+R303, R317, R319, R408, R410, R411, R422). L2 à L9
  corrigés (R062 ; R270 un motif par cas ; R281 sans « idem », avec sa condition et le lieu, repris pour R300,
  R301, R061, R158 ; R157 et R158 autonomes ; R040+R041 ; R090 ; `1'250`, « Compte principal », « Reste dû » ;
  R304/R381/R382, étiquette `sec:solder-reste` ; « Chaque refus nomme son motif. » rattaché au tableau).
- Guide : « Que faire » cherche le remède au catalogue et au chapitre avant d'écrire « — » ; « Comment faire »
  peut tenir en une phrase ; D20 (aucun plafond de pages) écrite au point 15.

Mesure après la remédiation (chapitre 1722-2817) : `mesure` 763 phrases, moyenne 10,7, plus longue 25 mots, 0
au-dessus de 25, 0 paragraphe de plus de cinq phrases ; `glossaire` 49 entrées, 0 terme ; `structure` 37
sous-sections, 0 erreur, 422 marqueurs distincts ; `diff` des marqueurs avec l'inventaire vide
(`kesh-gate-logs/e77/77-1a/marqueurs-diff-p4.txt`).

### Clôture (2026-12-03)

- **gate-ci vert sur idefix** à la tête `257aeb8ae` : 7285 passés, 0 échoué ; journal
  `kesh-gate-logs/idefix/20261202-194438-story_77-1-guide-et-pilote-facturation-tout/` (`gate-ci.log`).
- **Frontend et E2E arrêtés avec l'accord du Project Lead du 2026-12-03.** Raison : la story ne touche aucun code de
  l'application (manuel, guide, `kesh-style.sty`, `scripts/langage-clair.py`, fiches). L'E2E complet tournera au gate
  de la release.
- `python3 scripts/langage-clair.py --help` s'exécute (code 0) ; `mesure` sur le chapitre (lignes 1722-2817) : plus
  longue phrase 25 mots, 0 au-dessus, 0 paragraphe de plus de cinq phrases. L'outil n'a pas de test propre.
- Livraison partielle de l'Epic 77 : chapitre pilote seul, release du 2026-12-04 (décision du Project Lead du
  2026-12-03) ; 77-1b et 77-1c restent `drafted`.

### File List

- `docs/manual/guide-de-redaction.md` (neuf)
- `docs/manual/README.md` (une ligne vers le guide)
- `docs/manual/shared/kesh-style.sty` (gabarit en trois parties, `keshetapes`, `\keshterme`, #1782,
  `\keshdebuttroisparties` et `\keshfintroisparties` ; passe de concision : intertitres en début de ligne, listes
  resserrées, `keshrefus`, `xltabular`)
- `docs/manual/shared/gabarit-section.tex` (neuf)
- `docs/manual/fr/user-manual.tex` (chapitre de la facturation réécrit, annexe du glossaire, deux renvois aux
  lignes 1065 et 1148)
- `scripts/langage-clair.py` (neuf, outil de base)
- `_bmad-output/implementation-artifacts/77-1a-inventaire-regles.md` (neuf, inventaire des règles)
- `_bmad-output/implementation-artifacts/77-1a-guide-gabarit-glossaire-pilote.md` (cette fiche)

## Change Log

- 2026-12-02 — fiche rédigée (Opus 5.5), statut `drafted` ; scission 77-1a / 77-1b au kickoff (D11).
- 2026-12-02 — décisions du Project Lead du 2026-12-02 inscrites (Q1 à Q4 → D16 à D19) : F4, F7 et AC1 mis à jour.
- 2026-12-02 — validation P1 (Opus 5.5, contexte frais) : 1 HIGH, 10 MEDIUM, 3 LOW, corrigés dans la fiche (F2 à F7,
  AC1 à AC3, AC5, AC7, AC9, AC11, AC14 neuf, Gates, Dev Notes). Statut maintenu `drafted` ; P2 sur Sonnet à lancer.
- 2026-12-02 — validation P2 (Sonnet 5.5, contexte frais) : 0 HIGH, 3 MEDIUM, 5 LOW, corrigés dans la fiche (F3, F4, F6,
  F7, AC9, AC15 neuf). Tendance : 14 (P1) puis 8 (P2) ; aucun reclassement. Statut maintenu `drafted` : P3 sur Opus à
  lancer.
- 2026-12-02 — validation P3 (Opus 5.5, contexte frais) : 0 HIGH, 3 MEDIUM, 4 LOW, corrigés dans la fiche (F3, F4, F7,
  AC3, AC9, AC15). Tendance : 14, 8, 7 ; MEDIUM : 10, 3, 3. Signal de recyclage présent (X1 et X2 nés des corrections
  W1 et W3), à déclarer au Project Lead. Aucun reclassement. Statut maintenu `drafted` : P4 sur Sonnet à lancer.
- 2026-12-02 — découpage (Project Lead, règle de splitting préventif) : l'outillage part à la 77-1c ; la 77-1a garde la
  rédaction (guide, gabarit, glossaire, pilote). Glossaire inclus dans l'annexe existante (aucune garde changée).
  AC14 retiré (passé à la 77-1c, AC2). Statut maintenu `drafted` ; la validation reprend sur le périmètre réduit.
- 2026-12-02 — validation P4 (Sonnet 5.5, contexte frais, fiche réduite) : 0 HIGH, 0 MEDIUM, 2 LOW corrigés (AC15, F4).
  Tendance : 14, 8, 7, 2 ; MEDIUM : 10, 3, 3, 0. Aucun finding au-dessus de LOW : statut `ready-for-dev`.
- 2026-12-02 — développement (`bmad-dev-story`, Opus 5.5) : guide de rédaction, gabarit en trois parties et #1782,
  glossaire en `\keshterme` (47 entrées), script de base, chapitre pilote réécrit (36 sections, 416 règles `R###`,
  5 écartées), #1065 traitée. Mesure au dernier commit (`--label sec:facturation`) : 861 phrases, moyenne 10,7,
  médiane 10, plus longue 25 mots, 0 au-dessus de 25, 0 paragraphe de plus de 5 phrases ; `structure` 0 erreur ;
  `glossaire` 0 terme. Gates **exécutés** : `station-place scripts/mem-guard.sh cargo nextest run -p kesh-api -E
  'binary(textes_coherents)'` 40 tests, 40 verts, sur l'état de `d454e1b2a` ; `make user` (dernier état, 2 passes,
  stable), `make admin brochure` verts ; `gabarit-section.tex` compilé seul. **Non exécutés** dans cette story :
  `configuration_transmise`, `audit_route_registry`, `mcp_matrice_manuel`, `le_manuel_cite_les_taux_poses_par_kesh`
  (le chapitre ne cite aucun taux `2.5`, `3.7`, `7.7` : `grep` vide). PDF restaurés, aucun commité. AC10 non tenu
  à la lettre (table des matières, voir Completion Notes). Statut `review`.
- 2026-12-02 — remédiation de la revue de code P1 (0 CRITICAL, 0 HIGH, 11 MEDIUM, 14 LOW), en un lot, commit
  `c9b167310` : M1 à M11 et L1 à L13 corrigés (L8 → #1839 et L14, table des matières, non touchés) ; détail et
  exceptions neuves de l'AC3 au Dev Agent Record. Section neuve `sec:avoir-compte-archive` (37 sous-sections) ;
  règles R417 à R422 ajoutées : 422 marqueurs, 422 distincts, `diff` vide avec l'inventaire (43 « ajoutée »).
  Mesure : 896 phrases, plus longue 25 mots, 0 au-dessus de 25, 0 paragraphe de plus de 5 phrases ; `glossaire`
  48 entrées, 0 terme ; `structure` 0 erreur. Gates **exécutés** sur `c9b167310` : `station-place nice -n 19
  scripts/mem-guard.sh cargo nextest run -p kesh-api -E 'binary(textes_coherents)'` 40 tests, 40 verts
  (`kesh-gate-logs/e77/77-1a/gate-textes-coherents-p1.log`) ; `make user` vert (3 passes, stable, aucune référence
  indéfinie, aucun « ?? » au PDF aplati ; Overfull « in paragraph » 43 → 41, table des matières une ligne de plus,
  L14) ; `gabarit-section.tex` compilé seul. PDF restauré, aucun commité. `pilote-apres.pdf` régénéré : PDF entier,
  `qpdf` absent. Statut maintenu `review` : la remédiation touche le texte du manuel, une passe de revue suivante
  est à lancer.
- 2026-12-02 — remédiation de la revue de code P2 (0 CRITICAL, 0 HIGH, 6 MEDIUM, 12 LOW), en un lot : commit
  `87ef9e7d4` (chapitre, glossaire, style, inventaire), puis `c3ea2846e` (guide § 5, gabarit, Dev Agent Record) et
  ce Change Log. M1 à M6 et L1 à L12 corrigés ; détail et exceptions neuves de l'AC3 au Dev Agent Record. Écart
  écran / API des dates tracé par #1842. Tendance de la revue de code : P1 0/0/11/14, P2 0/0/6/12. Mesure :
  909 phrases, plus longue 25 mots, 0 au-dessus de 25, 0 paragraphe de plus de 5 phrases ; `glossaire` 49 entrées,
  0 terme ; `structure` 37 sous-sections, 0 erreur, 422 marqueurs distincts, `diff` vide avec l'inventaire. Gates
  **exécutés** sur `87ef9e7d4` : `station-place nice -n 19 scripts/mem-guard.sh cargo nextest run -p kesh-api -E
  'binary(textes_coherents)'` 40 tests, 40 verts (`kesh-gate-logs/e77/77-1a/gate-textes-coherents-p2.log` ; la
  garde ne lit ni le guide ni le gabarit, changés ensuite) ; `make user` vert (2 passes, stable, aucune référence
  indéfinie, aucun « ?? » au PDF aplati ; Overfull « in paragraph » 41 → 41, total 169 → 169) ; PDF aplati page
  par page : **aucun titre de sous-section ni intertitre seul en bas de page** dans le chapitre (pages 81 à 117),
  11.7, 11.12, 11.14, 11.18 et 11.34 suivis de leur « Ce que c'est » ; `gabarit-section.tex` compilé seul, vert.
  `pilote-apres.pdf` (PDF entier) et `user-manual-p2.texlog` dans `kesh-gate-logs/e77/77-1a/` ; PDF du dépôt
  restauré, aucun commité. Statut maintenu `review` : la remédiation touche le texte du manuel et le style, une
  passe de revue suivante est à lancer.
- 2026-12-02 — remédiation de la revue de code P3 (0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW), en un lot, prémisses lues au
  code. M1 : le rapprochement tolère un jour (`reconciliation.rs:288, 547`) ; R421 le dit, R422 non (le rapprochement
  ne solde pas), inventaire corrigé. M2 : § 11.35, les trois étapes valent aussi pour le compte de TVA due archivé ;
  désigner un autre compte n'est que l'exception, et le réglage vaut pour les factures suivantes. L1 : « Relancer les
  débiteurs » (`admin-manual.tex:1603`, seul site du dépôt) devient « Rappeler les débiteurs ». L2 : le fait de la
  TVA de l'avoir n'est dit qu'au concept du § 11.35 ; R374 et R388 y renvoient. L4, L5, L6 corrigés (§ 11.1, 11.11,
  11.18, 11.25). L3 : voir la ligne de gates. **Signal de recyclage déclaré au Project Lead** : les deux MEDIUM de la
  P3 naissent des corrections M1 et M6 de la P2 (affirmer un fait sur l'écran sans contrôler les autres chemins, ni
  la portée d'un remède). Tendance de la revue de code : P1 0/0/11/14, P2 0/0/6/12, P3 0/0/2/6. Mesure : 912
  phrases, plus longue 25 mots, 0 au-dessus de 25 ; `glossaire` 49 entrées, 0 terme ; `structure` 37 sous-sections,
  0 erreur, 422 marqueurs distincts. Statut maintenu `review` : le patch touche le texte du manuel, passe suivante
  à lancer.
- 2026-12-02 — passe de concision (décision du Project Lead du 2026-12-02, Opus 5.5) : commit `12ac15e7e` (guide,
  point 15 *Concision* ; style compact des sections en trois parties), puis le chapitre, l'environnement
  `keshrefus` (`xltabular`), l'inventaire et cette fiche. Aucune règle retirée : 422 marqueurs, 422 distincts,
  `diff` vide avec l'inventaire ; 91 lignes à plusieurs marqueurs, sept tableaux de refus. Mesure : mots au PDF
  11 795 → 9 343 (−20,8 %), pages 37 → 28, 912 → 752 phrases, plus longue 25 mots, 0 au-dessus de 25, 0 paragraphe
  de plus de 5 phrases ; `structure` 0 erreur ; `glossaire` 49 entrées, 0 terme. Objectif (≈ 25 %, ≈ 25 pages) non
  tenu en entier ; essai d'interligne 1,1 (26 pages) non appliqué, à arbitrer. Gates **exécutés** : `make user admin
  brochure` verts (2 passes, stables ; aucune référence indéfinie, aucun « ?? », Overfull 169 → 169) ;
  `gabarit-section.tex` compilé seul, vert. Garde `textes_coherents` lancée sur l'état final du chapitre
  (`kesh-gate-logs/e77/77-1a/gate-textes-coherents-concis.log`) : **résultat non connu à l'écriture de cette ligne**.
  PDF du dépôt restaurés, aucun commité. Statut maintenu `review` : le patch touche le texte et le style, une passe
  de revue est à lancer.
- 2026-12-02 — décision D20 du Project Lead (aucun plafond de pages, lisibilité d'abord, interligne aéré gardé)
  inscrite au guide (point 15) et à la fiche ; remédiation de la revue P4 de la concision (0/0/3/9, Opus 5.5), en un
  lot, commit `3fd56288c` : M1 (remèdes R409, R413, R414), M2 (R408 ; R410 et R411 séparés, réouverture pour R411),
  M3 (fusion bornée au guide : deux marqueurs au plus, jamais deux sujets ni deux rôles ; 5 lignes à trois marqueurs
  et 19 fusions défaites, 72 lignes à deux marqueurs restent), L1 à L9 et les deux ajouts au guide. Prémisses relues
  au code et au catalogue fr-CH (sites : inventaire, *Remédiation de la revue P4*). Mesure (chapitre 1722-2817) :
  763 phrases, plus longue 25 mots, 0 au-dessus de 25, 0 paragraphe de plus de 5 phrases ; `glossaire` 49 entrées,
  0 terme ; `structure` 37 sous-sections, 0 erreur, 422 marqueurs distincts ; `diff` des marqueurs vide. Gates
  **exécutés** : `make user admin brochure` vert (manuel utilisateur, 2 passes, stable ; admin et brochure à jour,
  rien à refaire) ; aucune référence indéfinie ; Overfull 169 → 170, six dans le chapitre, aucun sur une ligne
  modifiée. Chapitre extrait : `kesh-gate-logs/e77/77-1a/pilote-concis.pdf`, 29 pages (28 avant), 9 625 mots
  au PDF (9 343 avant ; la hausse vient des remèdes et des motifs écrits, D20 l'admet). PDF du dépôt restaurés.
  Garde `textes_coherents` **verte**, 40 tests sur 40, sur `3fd56288c`
  (`kesh-gate-logs/e77/77-1a/gate-textes-coherents-p4.log`). Statut maintenu `review` : le patch touche le texte du manuel, une
  passe ciblée est à lancer.
- 2026-12-02 — passe ciblée sur la remédiation de la revue P4 : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 1 LOW ; un lot.
  M1 : R414 (ligne « une écriture dont une ligne est lettrée » de « Dévalider une facture ») **retirée du chapitre
  et écartée**, preuve : `invoices.rs:1611-1620` (`ENTRY_LETTERED` inatteignable : une facture lettrée a un
  règlement ou un avoir, refusés avant), `journal_entries.rs:1719-1721`, `letterings.rs:1100-1112` et 1752-1790.
  L'inventaire la range parmi les règles écartées (6) ; 421 règles gardées + 6 écartées = 427 ; l'entrée du
  2026-12-02 qui disait « la ligne reste » est annotée. M2 : le chemin de R410 lu au code : la route
  (`unvalidate_invoice_handler`) renvoie l'erreur de la base telle quelle, `errors.rs:6819` la traduit en
  `FISCAL_YEAR_CLOSED` avec le texte **générique** `error-fiscal-year-closed-generic` (FTL:364, sans conseil), et
  l'écran de la facture (`invoices/[id]/+page.svelte`, `confirmUnvalidate`) affiche `err.message` tel quel ;
  `blocker-messages.ts:90` (« Corrigez-la par une contre-passation ») n'est pas sur ce chemin (écran des
  écritures). R410 garde donc le conseil du manuel, « corrigez par un avoir ». Pour R411, le message affiché
  (`error-later-fiscal-year-closed`, FTL:494) dit « contre-passation » : le remède du manuel l'annonce, « le message
  dit contre-passation : c'est l'avoir ». L1 : motifs variés, R275 « on n'encaisse plus sur un tel compte »,
  R317 « le plan comptable ne l'accepte plus en imputation », R413 « la dévalidation supprime l'écriture, que le
  verrou protège ». Mesure (`--label sec:facturation`, lignes 1722-2816) : 760 phrases, moyenne 10,7, plus longue
  25 mots, 0 au-dessus de 25, 0 paragraphe de plus de 5 phrases ; `structure` 37 sous-sections, 0 erreur, 421
  marqueurs distincts, `diff` vide avec l'inventaire ; `glossaire` 49 entrées, 0 terme. `make user` vert (2 passes,
  stable). Chapitre extrait (pages 81-109) : `kesh-gate-logs/e77/77-1a/pilote-concis.pdf`, 29 pages, 9 673 mots ;
  PDF du dépôt restaurés. Garde `textes_coherents` : lancée en arrière-plan, journal
  `kesh-gate-logs/e77/77-1a/gate-textes-coherents-cible.log`, résultat non connu à l'écriture. Statut maintenu
  `review` ; une issue P4 pour un message propre à la facture (R410) est proposée à Guy, non ouverte.
- 2026-12-03, décision du Project Lead : le chapitre pilote ne porte plus aucune mention de version. Les quatre
  mentions restantes (0.19.1, 0.15.0, deux fois 0.13) sont réécrites en règle d'aujourd'hui, marqueurs R090,
  R221, R327 et R331 intacts. Une annexe nouvelle, `sec:evolutions-par-version`, dit ce qui a changé version
  par version (0.19.1, 0.15.0, 0.13.0, vérifiées au CHANGELOG). Guide de rédaction : point 13 (la version va à
  l'annexe) et point 5 (introduction de section : trois phrases visées, cinq au plus). Mesure `sec:facturation` :
  plus longue 25 mots, 0 au-dessus, 0 paragraphe de plus de 5 phrases ; `structure` 0 erreur ; `glossaire` 0 terme ;
  aucune mention `version 0.x` dans le chapitre ; `make user` vert ; PDF du dépôt restauré.
- 2026-12-03 : annexe par version : passes ciblées Sonnet (0/0/1/2), Haiku (0/1/1/0) et Sonnet (0/0/2/1) sur ses ajouts successifs, toutes corrigées par l'orchestrateur (texte seul, vérifié par grep et décompte) : la fenêtre de quinze versions est dite sans promettre une couverture complète ; les entrées 0.15.0 et 0.13.0, hors de cette fenêtre, sont retirées (leurs règles restent dans le chapitre, sans version) ; l'entrée 0.19.1 reprend la portée exacte du CHANGELOG (prix d'article, montant minimal). Signal de recyclage sur l'annexe (trois passes, défauts nés de la correction précédente), déclaré au Project Lead.
- 2026-12-03 : clôture, statut `done` ; gate-ci vert (7285 passés), frontend et E2E non lancés (accord du Project Lead, aucun code de l'application).
