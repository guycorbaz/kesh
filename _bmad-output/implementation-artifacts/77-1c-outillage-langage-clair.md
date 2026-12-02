# Story 77-1c : Outillage du langage clair — mesure complète du script, liste fermée en CI et contrôle des versions et des issues (#1507)

Status: drafted

*Fiche rédigée le 2026-12-02 (Sonnet 5.5) par découpage de la fiche 77-1a, sur décision du Project Lead du 2026-12-02
(règle de splitting préventif : la validation de la 77-1a recyclait ses défauts dans l'outillage seul, 3 MEDIUM en P2
puis en P3, dont deux sur trois nés des corrections précédentes). Worktree `kesh-77-1`, branche
`story/77-1-guide-et-pilote-facturation` ; le développement se fera sur une branche propre,
`story/77-1c-outillage-langage-clair`, partie de `epic/77-documentation-langage-clair` **après la fusion de la 77-1a**
(base du code : `34e48cb25`, à relire à l'étape 0). Epic 77, grand epic par dérogation
(`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`).
**Aucune migration, aucun code de production, aucun changement d'API.** Aucune compilation ni aucun gate lancé pour
écrire la fiche.*

*Ce que la 77-1a livre et que cette story reprend* : le guide de rédaction, le gabarit en trois parties, le glossaire
(dans l'annexe existante du manuel utilisateur), le chapitre pilote de la facturation réécrit, et un **premier**
`scripts/langage-clair.py`, employé comme simple outil (commandes `mesure`, `glossaire`, `structure`, règles de base, ni
test ni fichier de données ni CI). Cette story le complète, le teste, le met en CI et le rend exact sur les cas fins.

## Story

En tant que rédacteur ou relecteur de la documentation de Kesh, je veux que la mesure des phrases, des paragraphes, du
glossaire et de la structure tourne dans la CI sur les chapitres déjà réécrits, afin qu'un chapitre réécrit ne
redevienne pas illisible sans que personne le voie.

## Contexte relevé

- **Le script de la 77-1a** (`scripts/langage-clair.py`) mesure sans bloquer : phrases au-dessus du seuil, paragraphes de
  plus de cinq phrases, termes à éviter, parties manquantes. Il n'a ni test, ni fichier de données, ni code de sortie
  contractuel. Les chiffres « avant » et « après » du pilote sont au Dev Agent Record de la 77-1a.
- **Le chapitre pilote** (`\label{sec:facturation}`, posée par la 77-1a) est le seul chapitre de la liste fermée au
  départ.
- **Le glossaire** vit dans l'annexe existante du manuel utilisateur (`\subsection{Glossaire comptable}`), en entrées
  `\keshterme{terme}{définition}{termes à éviter}` : **aucun fichier `.tex` neuf**, donc aucune garde de
  `textes_coherents.rs` à changer (décision de la 77-1a, F3). Le script lit l'annexe par son étiquette.
- **Le branchement en CI** : le job `backend` de `.github/workflows/ci.yml` est requis pour la fusion ; `docs/ci.md`
  le décrit (ligne 38 à `34e48cb25`). `scripts/gate-ci.sh` ne rejoue que `cargo test` : il n'a pas à changer
  (`gate-ci.test.sh` ne lit que la ligne `run: cargo test`, la boucle des migrations et le seed ; relevé de la P2 de la
  77-1a).
- **La 77-1b** (captures générées) s'appuie sur la commande `structure` (aucune capture hors de la partie (b)) et sur la
  mesure de la légende de `\keshscreenshot` ; la mesure de la légende s'écrit **ici** (C5). Si la 77-1b est développée
  avant cette story, elle emploie la commande `structure` de la 77-1a et ne s'appuie pas sur `ci`.

## Décisions de la fiche (à confirmer par la validation)

Reprises de la fiche 77-1a (F4, F3 conséquence 1, F7, AC14, AC15) et renumérotées.

- **C1 — Le script** `scripts/langage-clair.py` (Python 3, bibliothèque standard seule, lancé par `python3 -I`), quatre
  commandes :
  - `mesure <fichier> [--section <étiquette>]` : découpe en phrases (règles C5), compte les mots, rend le nombre de
    phrases, la médiane, le maximum, **chaque phrase au-dessus du seuil et chaque paragraphe de plus de cinq phrases,
    avec sa ligne** ;
  - `glossaire <fichier> [--section <étiquette>]` : chaque terme à éviter trouvé, avec sa ligne et le terme retenu ;
  - `structure <fichier> --section <étiquette>` : chaque `\subsection` du chapitre porte les trois parties, dans
    l'ordre ;
  - `ci` : les trois contrôles sur chaque chapitre de la liste fermée (C2), et rien d'autre.

  Code de sortie non nul dès qu'une phrase dépasse le seuil, qu'un paragraphe dépasse cinq phrases, qu'un terme à
  éviter paraît ou qu'une partie manque, dans la portée demandée.
- **C2 — La CI lance le script** (décision du Project Lead du 2026-12-02, D16) sur la seule **liste fermée** des chapitres
  réécrits, qui croît au fil de l'epic : chaque story de chapitre y ajoute le sien ; un chapitre hors liste n'est ni
  mesuré ni bloqué.
  - **La liste fermée et les exceptions** vivent dans **un seul fichier de données**, `docs/manual/langage-clair.toml`
    (lu par `tomllib`, bibliothèque standard) : la liste des chapitres contrôlés, chacun par son **étiquette**, et les
    exceptions (fichier, étiquette, début de la phrase, raison). Le guide renvoie à ce fichier, sans le recopier. Une
    entrée se retire seulement par décision écrite au Change Log de la story qui la retire. La liste contient d'abord le
    seul chapitre `sec:facturation`.
  - **Identification du chapitre** : par étiquette, jamais par titre (le titre du pilote peut changer).
  - **Le branchement** : une étape au **début** du job `backend` de `ci.yml` (l'étape tourne avant la compilation, pour
    échouer tôt), qui lance `bash scripts/tests/langage-clair.test.sh` puis `python3 -I scripts/langage-clair.py ci`.
    `docs/ci.md` décrit l'étape et la commande locale à lancer avant un push qui touche un chapitre de la liste. Cette
    commande locale entrera au `CLAUDE.md` par l'orchestrateur (D18) : la story le signale au Dev Agent Record, sans
    écrire `CLAUDE.md`.
  - **Markdown** : le guide de l'API (`docs/api-external.md`) n'entre qu'à la 77-26. Le script **refuse** un fichier
    `.md` avec un message clair (« Markdown pris en charge à partir de la story 77-26 ») : aucun code non testé.
- **C3 — Les gardes de `textes_coherents.rs` qui nomment un manuel en dur** (`manuels_fr()`, G4-bis, G25) ne changent
  **que si** le glossaire sort un jour de l'annexe pour devenir un fichier à part. Décision de la 77-1a : il reste dans
  l'annexe, donc **rien à changer ici**. La story le **vérifie** : le glossaire reste dans `user-manual.tex`, lu par
  chacune de ces gardes, et la commande `glossaire` du script le lit par l'étiquette de l'annexe. Si un fichier à part
  s'impose en cours de route, la story applique ce que la 77-1a avait prévu pour cette voie (voir « Findings repris »,
  W1, X1, X4) : liste fermée des fragments inclus dans `manuels_fr()` avec assertion positive, glossaire ajouté à la
  table de G4-bis et à `G25_DOCUMENTS` avec sa propre preuve de lecture (au moins N entrées `\keshterme`, non le seuil de
  100 lignes), ligne de dépendance du `Makefile`, une sonde rouge par garde élargie, et gate complet.
- **C4 — Le contrôle automatique d'AC15** (D17 : numéros d'issue et mentions de version retirés des chapitres réécrits)
  entre dans la commande `ci`, pour chaque chapitre de la liste :
  - aucun numéro d'issue : `\\#[0-9]` ne se trouve nulle part dans l'extrait (de la ligne de `\label` du chapitre à la
    ligne qui précède le `\section` suivant) ;
  - mentions de version : le motif `(version|la|Kesh|vers)[~ ]+(\\textbf\{)?v?[0-9]+\.[0-9]+(\.[0-9]+)?` (celui de la
    77-1a, F7, qui voit 42 mentions sur le pilote à `34e48cb25` là où `version~?[ ]?[0-9]+…` n'en voyait que 29) ne
    trouve que les mentions **déclarées** dans `langage-clair.toml` (celles qui conditionnent une règle sur données
    anciennes, chacune avec la règle qu'elle conditionne) ; toute autre mention est une erreur ;
  - les tournures « jusqu'à la », « à partir de la », « depuis la » hors d'un numéro de version restent permises
    (« jusqu'à la validation ») : le motif exige le numéro.
- **C5 — Les règles de mesure fines**, définies pour ne bloquer ni trop ni trop peu (reprises de la 77-1a, F4, et
  validées par ses passes P1 à P3) :
  - **Unité de phrase.** Une phrase se termine par `.`, `!` ou `?` (le deux-points et le point-virgule ne la coupent
    pas) ; elle se termine aussi, sans ponctuation, à chaque `\item`, **au début** et à la fin d'un environnement de
    liste ou d'encadré (`\begin{itemize}`, `enumerate`, `description`, `keshetapes`, `keshnote`, `keshwarning`,
    `keshtip`), à une ligne vide, à chaque cellule de tableau (`&` **non échappé** : `\&` est du texte, « Müller \&
    Söhne » ; `\\`) et à chaque titre. Sans le **début** d'environnement, l'amorce d'une liste (« Le refus nomme son
    motif~: ») se collerait au premier item, souvent long, et le script rougirait à tort. Les titres (`\section`,
    `\subsection`, `\subsubsection`, `\paragraph{…}`, titre facultatif d'un encadré) ne sont pas des phrases.
  - **Le texte hors mots** : toute séquence de contrôle sans argument de texte (`\keshAttention\ `, `\faLightbulb\ `,
    `\medskip`, `\noindent`, `\S`, `\,`, `\ `) se retire avant le décompte, et le titre d'un encadré,
    `[title={\faLightbulb\ …}]`, est lu **accolades imbriquées comprises** (un analyseur d'accolades, non une expression
    régulière non gourmande).
  - **Ce qui ne coupe pas une phrase** : une liste fermée d'abréviations (`p.~ex.`, `ex.`, `cf.`, `art.`, `Art.`,
    `al.`, `ch.`, `env.`, `etc.` suivi d'une minuscule, `S~4.1.1`, `n\textsuperscript{o}`) ; un point entre deux
    chiffres (`2.6\%`, `4'950.00`, `0.17.5`) ; `\ldots`, `...` suivis d'une minuscule.
  - **Ce qui compte pour un mot** : une suite séparée par des blancs (l'espace insécable `~` est un blanc), après retrait
    des commandes de mise en forme (`\textbf`, `\emph`… dépliées) ; `l'exercice` compte un mot ; `---`, `--` et la
    ponctuation isolée, zéro. **Comptent pour un seul mot** : le contenu d'un `\texttt`, `\keshcommand`, `\keshpath`,
    `\keshkey`, `\url`, `\href` (son texte), une formule `$…$`, un renvoi `\S\ref{…}` et **une citation d'un message de
    l'écran entre guillemets** `«~…~»` (l'utilisateur ne peut pas la raccourcir ; sa ponctuation interne ne coupe pas).
    Les guillemets se lisent **avec leur profondeur**, comme les accolades : le pilote en imbrique deux fois (à
    `34e48cb25`, ligne 1871) ; une expression non gourmande fermerait la citation au guillemet intérieur et couperait la
    suite. **Angle mort assumé** : le script ne peut pas savoir qu'un texte entre guillemets est bien un message de
    l'écran ; une longue phrase d'explication mise entre guillemets passerait pour un mot. Le guide **réserve les
    guillemets aux textes de l'écran** (règle 8 de son AC1), et la revue le relit ; un test borne seulement la forme
    (guillemets non appariés = erreur de lecture).
  - **Exclus de la mesure** : `lstlisting`, `verbatim`, les commentaires `%`, les arguments de `\label`, `\ref`,
    `\input`, `\includegraphics`, et le **nom de fichier** de `\keshscreenshot` ; sa **légende** (dernier argument) se
    mesure comme une phrase à part (la 77-1b, AC3, s'appuie sur cette mesure ; exclue, une légende échapperait au
    guide). Les **tableaux se mesurent cellule par cellule** (la partie (c) range ses règles en tableau).
  - **Seuils** : 20 mots pour chaque item de l'environnement `keshetapes` (une étape) ; 25 partout ailleurs ;
    **cinq phrases au plus par paragraphe** (D19), un paragraphe étant un bloc entre deux lignes vides hors des listes,
    ou un `\item`.
  - **Glossaire** : recherche d'un terme à éviter insensible à la casse, aux bornes de mot, au singulier et au pluriel
    (`s`/`x` final) ; mêmes exclusions que la mesure, plus l'annexe du glossaire elle-même.
  - **Structure** : le chapitre va de son `\label` à la `\section` suivante ; un texte d'introduction avant la première
    `\subsection` est admis (trois phrases au plus) ; chaque `\subsection` porte `\keshconcept`, `\keshmiseenoeuvre` et
    `\keshregles`, dans cet ordre, une fois chacun ; un `\subsubsection` y est une erreur (les parties occupent ce
    niveau), de même qu'un `\paragraph{…}` (titre en continu) ; un `\keshscreenshot` hors de la partie (b) est une
    erreur (D11).

  **Tests** : `scripts/tests/langage-clair.test.sh`, sur des fixtures écrites pour eux, chaque cas vu rouge : une phrase
  à 25 et à 26 mots ; une étape `keshetapes` à 20 et à 21 mots ; un paragraphe de cinq et de six phrases ; une liste
  d'items sans point (chaque item mesuré seul) ; chaque abréviation de la liste fermée ; un nombre décimal ; une citation
  «~…~» de 40 mots dans une phrase de 10 ; une formule `$\uparrow$` ; un `\texttt{NUMBER\_FORMAT\_\allowbreak
  UNRENDERABLE}` ; l'amorce d'une liste (« … cas suivants~: » puis `\begin{itemize}`) comptée à part du premier item ;
  un `\keshAttention\ ` et un `\faLightbulb\ ` sans effet sur le décompte ; un `[title={\faLightbulb\ …}]` à accolades
  imbriquées ; un tableau dont une cellule dépasse le seuil ; un `lstlisting` ignoré ; un commentaire `%` ignoré ; un
  terme à éviter dans un `\texttt` ignoré, au pluriel trouvé ; une sous-section sans partie (c) ; une capture en partie
  (a) ; une exception du fichier de données qui lève un dépassement, et une exception orpheline (sa phrase n'existe
  plus) qui fait échouer ; un fichier `.md` refusé ; une citation à guillemets imbriqués comptée pour un mot ; un `\&`
  qui ne coupe pas la phrase ; une légende de `\keshscreenshot` de 26 mots trouvée, son nom de fichier ignoré ; un
  numéro d'issue `\#123` dans un chapitre de la liste trouvé ; une mention de version non déclarée trouvée, une mention
  déclarée admise ; une mention « jusqu'à la validation » admise.

## Critères d'acceptation

- **AC1 — Script.** `scripts/langage-clair.py` rend les quatre commandes de C1, avec les règles de C5 ;
  `bash scripts/tests/langage-clair.test.sh` passe, et **chaque cas de test a été vu rouge** (le seuil changé à 26,
  l'exclusion des listings retirée…), consigné au Dev Agent Record.
- **AC2 — La mesure en CI** (D16). `docs/manual/langage-clair.toml` liste le seul chapitre `sec:facturation` ;
  l'étape du job `backend` lance les tests du script puis `langage-clair.py ci` ; `docs/ci.md` la décrit. Preuve au Dev
  Agent Record : `python3 -I scripts/langage-clair.py ci` vert sur la branche, et rouge quand une phrase de 30 mots est
  ajoutée au pilote dans une copie de travail (puis retirée) ; une phrase de 30 mots ajoutée à un **autre** chapitre ne
  le fait pas rougir.
- **AC3 — Le pilote passe.** Sur le chapitre réécrit par la 77-1a : `mesure` ne rend **aucune** phrase au-dessus du
  seuil ni aucun paragraphe de plus de cinq phrases, `glossaire` **aucun** terme à éviter, `structure` **aucune** partie
  manquante ni capture hors de la partie (b), avec les règles fines de C5 (qui peuvent révéler des dépassements que le
  premier script ne voyait pas : ils se corrigent dans le texte, ou se déclarent comme exceptions avec leur raison).
  Une citation de l'écran entre guillemets n'en demande pas, puisqu'elle compte pour un mot.
- **AC4 — Versions et issues, contrôlées** (D17, C4). Sur le chapitre réécrit, `ci` ne trouve **aucun** numéro d'issue
  et **aucune** mention de version hors de celles que `langage-clair.toml` déclare (chacune avec la règle qu'elle
  conditionne). Preuve : une mention non déclarée ajoutée dans une copie de travail fait rougir `ci`. Le chapitre se lit
  entre ses bornes (de sa ligne de `\label` à la ligne qui précède le `\section` suivant), extraites par le script, et
  les décomptes portent sur cet extrait, non sur le manuel entier.
- **AC5 — Gardes inchangées.** `textes_coherents`, `configuration_transmise` et
  `le_manuel_cite_les_taux_poses_par_kesh` restent verts sans modification (C3) ; le Dev Agent Record le dit, avec le
  contrôle que le glossaire est toujours dans `user-manual.tex`. Si la voie du fichier à part est prise, C3 s'applique en
  entier et le gate est complet.
- **AC6 — Aucune régression de la CI.** `scripts/tests/gate-ci.test.sh` reste vert (aucune garde de `ci.yml` ne lit
  l'étape neuve) ; le filtre `scripts/ci-seuls-artefacts.sh` n'est pas touché ; `docs/ci.md` est cohérent avec
  `ci.yml`.

## Tâches

- [ ] **Étape 0** : relire la fiche contre le code à la base de la branche (script livré par la 77-1a, annexe du
  glossaire, `ci.yml`, `docs/ci.md`) ; confirmer que le glossaire est dans l'annexe (C3).
- [ ] T1 — Écrire les tests du script, rouges d'abord (AC1). Commit au rouge.
- [ ] T2 — Compléter le script jusqu'au vert, fichier de données compris (AC1, AC3). Commit.
- [ ] T3 — Ajouter le contrôle des versions et des issues (AC4). Commit.
- [ ] T4 — Brancher la CI et décrire l'étape dans `docs/ci.md` (AC2, AC6). Commit.
- [ ] T5 — Gate complet, preuves au Dev Agent Record, poussée de la branche à chaque étape franchie.

## Gates

Story d'outillage : aucun code de production, mais `ci.yml` change : **gate complet au dernier commit**. Toute
compilation et tout test passent par la place de la station, `station-place` (`~/.local/bin/station-place`), et par
`scripts/mem-guard.sh` :
- entre deux étapes : `bash scripts/tests/langage-clair.test.sh`, `python3 -I scripts/langage-clair.py ci` et
  `bash scripts/tests/gate-ci.test.sh` (légers : sans place) ;
- au dernier commit : `station-place scripts/test-fast.sh`, puis `station-place scripts/gate-ci.sh <base>` (base remise
  à zéro selon `CLAUDE.md` § *Base de gate*, par l'orchestrateur ou sur une base `kesh_ci_<clé>`). E2E : sans objet
  (aucun écran ni code du frontend ne change). Gate ciblé des gardes du manuel, si la voie du fichier à part est prise :
  `station-place scripts/mem-guard.sh cargo nextest run -E 'binary(textes_coherents) | binary(configuration_transmise)'`
  et `… -p kesh-db -E 'test(le_manuel_cite_les_taux_poses_par_kesh)'`.

## Notes de version (à reprendre au CHANGELOG à l'intégration)

Aucune : outillage interne (CI et scripts), sans effet sur l'utilisateur.

## Dev Notes

### Modules touchés (règle de splitting) — aucun module de production

Fichiers : `scripts/langage-clair.py` (complété), `scripts/tests/langage-clair.test.sh` (neuf),
`docs/manual/langage-clair.toml` (neuf), `.github/workflows/ci.yml` (une étape du job `backend`), `docs/ci.md`, et, **si
le glossaire devient un fichier à part seulement**, `crates/kesh-api/tests/textes_coherents.rs` (fichier de test seul) et
`docs/manual/Makefile`. **`CLAUDE.md` ne change pas** (D18).

### Ce qui doit rester vrai

- Le script ne mesure que la liste fermée (`ci`) ; un chapitre hors liste n'est jamais bloqué.
- Les gardes de `textes_coherents.rs` restent vertes et ne s'affaiblissent pas.
- Aucun nom de logiciel ou d'entreprise tiers dans les fichiers neufs (G26 les lit).

### Prémisses à confirmer à l'étape 0

- Le glossaire est dans l'annexe `\subsection{Glossaire comptable}` du manuel utilisateur (décision de la 77-1a).
- `python3` de `ubuntu-24.04` fournit `tomllib` (Python 3.11 et plus ; relevé de la P2 de la 77-1a).
- Le `\label{sec:facturation}` existe sur le pilote (posé par la 77-1a).

### Références

- Fiche mère : `77-1a-guide-gabarit-glossaire-pilote.md` (sections « Validation P1 » à « Validation P3 », « Découpage du
  2026-12-02 »).
- Décisions : `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (D16 à D19).
- CR : #1507.
- Gardes : `crates/kesh-api/tests/textes_coherents.rs` ; inventaire clos des sites qui nomment un manuel en dur : tableau
  de la « Validation P3 » de la 77-1a.

## Findings repris des validations de la 77-1a (P1 à P3)

Ceux qui concernent l'outillage, déjà corrigés dans le texte ci-dessus ; la fiche mère garde le détail et l'historique.

| # | Passe | Sév. | Constat | Où il est traité ici |
|---|---|---|---|---|
| V3 | P1 | MEDIUM | Règles de mesure indéfinies : unité de phrase sur listes sans point, abréviations, mot, citations de l'écran, formules, `\texttt`, tableaux, seuil de 20 mots mal borné. | C5, tests |
| V4 | P1 | MEDIUM | Le seuil de paragraphe (D19) n'était pas mesuré. | C1, C5 |
| V5 | P1 | MEDIUM | D16 sans mise en œuvre : emplacement de la liste fermée, étape de CI, identification stable, Markdown. | C2, AC2 |
| V13 | P1 | LOW | Le `Makefile` ne connaît pas le glossaire comme dépendance (sans objet tant que le glossaire reste dans l'annexe). | C3 |
| W1 | P2 | MEDIUM | Gardes qui nomment `user-manual.tex` en dur (G4-bis, `G25_DOCUMENTS`) : un glossaire sorti du manuel leur échapperait. | C3 (voie du fichier à part) |
| W2 | P2 | MEDIUM | Fin de phrase au **début** d'un environnement de liste ; séquences sans argument ; titre d'encadré à accolades imbriquées. | C5, tests |
| W3 | P2 | MEDIUM | D17 sans contrôle (numéros d'issue et versions). | C4, AC4 |
| W5 | P2 | LOW | Un texte long entre guillemets passerait pour un mot. | C5 (angle mort assumé) |
| W6 | P2 | LOW | Le `\paragraph{…}` n'était pas traité par `structure`. | C5 |
| W7 | P2 | LOW | Dépendance du glossaire au `Makefile` : une ligne seule, sans toucher à `%.pdf`. | C3 (voie du fichier à part) |
| X1 | P3 | MEDIUM | G25 exige plus de 100 lignes par document ; le glossaire en a une cinquantaine. | C3 (preuve de lecture propre) |
| X2 | P3 | MEDIUM | Le motif d'AC15 ne voyait que 29 des 42 mentions de version ; « jusqu'à la » interdit du français courant ; bornes de l'extrait non dites. | C4, AC4 |
| X4 | P3 | LOW | La troisième colonne du glossaire est lue par les gardes négatives : aucun terme qu'une garde interdit. | C3 ; règle du guide (77-1a) |
| X5 | P3 | LOW | Guillemets imbriqués. | C5, tests |
| X6 | P3 | LOW | `\&` ne coupe pas la phrase ; `~` est un blanc. | C5, tests |
| X7 | P3 | LOW | La légende de `\keshscreenshot` se mesure, son nom de fichier non. | C5, tests |

**Signal de recyclage** : ces findings portent sur des **critères de contrôle**, non sur le texte à écrire ; leur
regroupement dans une story propre est la réponse du Project Lead du 2026-12-02. Les passes de validation de cette
fiche commencent à zéro (P1 sur un contexte frais).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-02 — fiche rédigée (Sonnet 5.5), statut `drafted`, par découpage de la 77-1a (décision du Project Lead du
  2026-12-02) : script complet et ses tests, liste fermée en CI, gardes (si le glossaire sort de l'annexe), contrôle
  automatique des versions et des issues, règles de mesure fines. Part de la 77-1a fusionnée. Aucune passe de validation
  encore.
