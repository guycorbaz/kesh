# Story 77-0 : Un fichier `.tex` par chapitre, pour le manuel utilisateur puis le manuel d'administration (#1507)

Status: ready-for-dev

*Fiche rédigée le 2026-12-04 (Sonnet 5.5), selon `bmad-create-story`, sur décision du Project Lead du 2026-12-03 :
découper le manuel utilisateur, puis le manuel d'administration, en un fichier `.tex` par chapitre, **juste après la
v0.24.0 et avant que d'autres stories touchent le manuel**. Epic 77, grand epic par dérogation
(`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`). **Base : `story/77-0-un-fichier-par-chapitre`
part de `main` au tag v0.24.0, et sa PR va directement vers `main`** (Q1, décision du Project Lead du 2026-12-04 ; section
« Dérogation » ci-dessous). La branche `epic/77-documentation-langage-clair` reprend ensuite `main`, et les fiches 77-1b et
77-1c avec elle.
**Aucune migration, aucun code de production (un test de `kesh-db` change), aucun changement d'API. Aucun mot du manuel ne change.** Aucune
compilation ni aucun gate lancé pour écrire la fiche. La validation P1 (Opus) a rejoué la coupe et la preuve : le
principe tient, quatre lecteurs étaient oubliés, remédiés ci-dessous. La validation P2 (Sonnet) en a trouvé un
cinquième (`la_forme_libre_nnnn_nom_est_juste_partout`, G4-ter) : la classe « lecteur oublié » a recyclé, et le Project
Lead a accordé le 2026-12-04 la variante simple, une liste fermée des lecteurs (§ D7 bis ; Change Log). La validation P3 (Opus)
l'a vue recycler une seconde fois ; le Project Lead a accordé le 2026-12-04 une variante plus simple encore (Change Log). **Principe du Project Lead (2026-12-04) : aucune taille n'est imposée
aux manuels** ; les contrôles anti-vide de la fiche ne bornent que le vide, jamais la taille (D17).*

## Dérogation règle de l'epic (décision du Project Lead du 2026-12-04)

L'Epic 77 est un grand epic par dérogation : il reste dans sa branche jusqu'à sa fin, et ses chapitres entrent dans les
releases au fil de l'eau. **La 77-0 est une seconde dérogation : elle entre seule dans `main`, avant les autres epics, alors
que l'Epic 77 reste un grand epic dans sa branche.** Raison : la documentation passe en premier, pour que chaque autre
epic reporte ses changements de manuel sur des chapitres déjà coupés (D15). `story/77-0` part de `main` au tag v0.24.0 ;
sa PR va vers `main`. Les autres epics qui touchent les manuels reprennent ensuite `main`. **Si autre chose touche les
manuels dans `main` avant la fusion de la 77-0**, on relance `couper` sur le nouveau `main` et l'on rejoue D5 contre cette
nouvelle base, au lieu de fusionner. Le fichier d'epic porte la même section.

## Story

En tant que rédacteur ou relecteur du manuel, je veux que chaque chapitre vive dans son fichier, afin que les stories
de l'epic 77 (une par chapitre ou deux) modifient des fichiers distincts : des diffs lisibles, des revues par fichier,
et des fusions sans conflit entre le travail de l'epic et les reports de `main`.

## Contexte relevé (lu au dépôt, à relire à l'étape 0)

**Les mesures ci-dessous datent de `35f683ce2` (v0.23.1) ; la base de la story est le tag v0.24.0 (Q1), et l'étape 0
les refait sur lui.** La v0.24.0 modifie les deux monolithes (environ +95/−23 lignes en tout) sans ajouter ni retirer de
`\section` ni de lecteur : les 40 noms de D2 restent valables.

- `docs/manual/fr/user-manual.tex` : 6603 lignes, **25 `\section`** (chapitres), préambule et page de garde jusqu'à la
  ligne 46 (`\tableofcontents`, `\clearpage`), `\clearpage` et `\end{document}` aux lignes 6599-6603.
  `docs/manual/fr/admin-manual.tex` : 4638 lignes, **15 `\section`**, même ossature (lignes 16-30 ; fin à 4638).
  **Les deux manuels n'ont ni `\chapter`, ni `\part`, ni `\appendix`** : le chapitre est le `\section`, et « Annexes »
  est un `\section` comme les autres.
- Chaque chapitre est précédé d'une bannière de commentaire `%%───…` : elle part avec lui.
- Le `Makefile` (`docs/manual/Makefile`) lance `xelatex` **depuis `fr/`** (`cd $(dir $<)`), et sa règle `%.pdf` ne
  connaît que `shared/kesh-style.sty` et `shared/kesh-logo.svg` : un fichier de chapitre modifié ne ferait pas
  reconstruire le PDF. Il stabilise sur `.aux`, `.toc`, `.out` du seul fichier maître.
- **Aucun `\input` n'existe aujourd'hui** dans les manuels. Le glossaire comptable est une `\subsection` de l'annexe du
  manuel utilisateur : il suit son chapitre « Annexes » dans son fichier.
- Les lecteurs des `.tex` (inventaire par `grep -rnE "user-manual|admin-manual|manual/fr"`, hors `_bmad-output/`,
  complété par la validation P1 sur `crates`, `scripts`, `.github`, `website`, `frontend`, `Dockerfile`,
  `prepare-release.sh` : les deux derniers ne lisent aucun `.tex`) :
  - **`crates/kesh-api/tests/common/manuel.rs` existe déjà** et est inclus par `#[path]` dans `textes_coherents`,
    `configuration_transmise` et `audit_route_registry` : c'est la place du helper de D7 (`mcp_matrice_manuel` l'inclura aussi) ;
  - `crates/kesh-api/tests/textes_coherents.rs` : `lire()` (ligne 51) lit un fichier brut ; `manuels_fr()` (ligne 58)
    lit les trois sources et **compte les `.tex` de `docs/manual/fr`** (garde « un `.tex` n'est pas gardé ») ;
    une centaine de sites passent le nom du manuel à `lire()`, aux listes `G25_DOCUMENTS` (ligne 2783),
    `MULTI_SOCIETE_ASSUME` et à la table des exceptions (`fichier: "docs/manual/fr/admin-manual.tex"`, lignes 2818 à
    2895) : ces **noms de fichier restent des clés** ; seul le texte lu change. `fichiers_sous("docs/manual", .tex)`
    de G19 (ligne 1849) est récursif : il lira directement les chapitres, rien à changer ;
  - `crates/kesh-api/tests/configuration_transmise.rs` : a **son propre `lire()` (ligne 369)**, distinct de celui de
    `textes_coherents` ; trois sites lisent `MANUEL_ADMIN` (lignes 3177, 3245, 3502) puis passent par
    `manuel::sections_synology` ; ligne 1200, il liste les `.tex` de `docs/manual/fr` par `read_dir` **non récursif** ;
  - **`crates/kesh-api/tests/textes_coherents.rs`, lignes 622 à 648 (`la_forme_libre_nnnn_nom_est_juste_partout`,
    G4-ter)** : lit `docs/manual/fr/admin-manual.tex` par `racine().join(r)` puis `std::fs::read_to_string`, **sans
    passer par `lire()` ni par `fichiers_sous`** ; après la coupe, il lirait un maître sans texte, et son positif
    actuel serait rempli par le code Svelte et Rust : vert à vide (cinquième lecteur, relevé de la
    validation P2). Il lit désormais ses `.tex` par `lire()`, et son positif devient un positif de lecture (D7) ;
  - `crates/kesh-api/tests/audit_route_registry.rs`, ligne 1344 (`le_manuel_dit_le_compte_du_registre`) : lit le maître
    d'administration, **rougira** sans l'assemblage ;
  - `crates/kesh-api/tests/mcp_matrice_manuel.rs` (ligne 123) : lit `admin-manual.tex` pour la matrice du serveur MCP ;
  - **`crates/kesh-db/src/repositories/vat_rates.rs`, lignes 388 à 418** (test G1 des taux de TVA) : lit
    `user-manual.tex` par `read_to_string` (rougira), et son contrôle des « taux périmés » parcourt `docs/manual/fr` par
    un `read_dir` **non récursif** avec `assert!(lus >= 3)` : après la coupe, il lirait trois maîtres vides de texte et
    **passerait à vide**. C'est un autre crate et un fichier de repository : **l'exception `kesh-db` de CLAUDE.md impose
    le gate complet** (le « zéro module » de la première rédaction était faux) ;
  - `scripts/langage-clair.py` : lit un `.tex` par son chemin (`--label`, `--lignes A-B`) ; sa docstring et le guide
    de rédaction (§10) donnent `user-manual.tex` en exemple ; sa commande `glossaire` cherche `sec:glossaire-comptable`
    **dans le fichier mesuré lui-même** (lignes 333 à 335) : elle échoue sur un chapitre (D8) ;
  - **`scripts/synology/recette.sh`, ligne 31 (`MANUEL=…/admin-manual.tex`) et ligne 199** : la fonction `listing` lit le
    maître et fait `assert len(b)==1` ; elle **échoue à coup sûr** après la coupe : correction obligatoire, non angle
    mort (D7) ;
  - `scripts/tests/ci-seuls-artefacts.test.sh` (ligne 118) : ne cite qu'un chemin fictif `docs/manual/fr/x.tex`,
    **sans lecture** : rien à changer ;
  - `exports_global_e2e.rs:2371` : doc-comment, ne lit rien ;
  - `docs/manual/Makefile`, `docs/manual/README.md`, `docs/manual/guide-de-redaction.md`,
    `docs/manual/shared/gabarit-section.tex`, `README.md` (liens vers les PDF, inchangés).
  - **Sites de documentation** (relevé de la validation P2, à résoudre site par site à l'étape 0, résolu ou angle
    mort assumé) : `docs/guide-developpeur.md` lignes 124 (`docs/manual/fr/*.tex`) et 222 ;
    `docs/agents-orchestration.md` ligne 229 ; `docs/user-guide/fr/getting-started.md` ligne 3 (descriptif,
    probablement inchangé).
  L'étape 0 refait ce `grep` **et** un second, plus large (`grep -rn "\.tex"` hors `target/`, `node_modules/` et
  `_bmad-output/`), **et un troisième sur les formes de lecture** (`racine().join(`, `read_to_string(`, `read_dir`,
  `include_str!` appliqués à un chemin de manuel) : tout site qui contourne `lire()` s'y voit. Un lecteur oublié se voit
  à la première lecture à vide ; **la garde G29 (f) de D7 bis rattrape ensuite un fichier neuf qui nomme un chemin de
  manuel**, sans fermer la classe : l'angle mort est écrit à D7 bis.
- **Les fiches 77-1b et 77-1c** (statut `drafted`) deviennent fausses par endroits ; **la présente passe a relevé
  ces endroits dans une note de passe de chacune** (une ligne, pour leur prochaine validation) et ne réécrit rien d'autre :
  77-1c, lignes 38-39, 81, 96-101 et 216 (glossaire « aucun `.tex` neuf », données TOML qui nomment `user-manual.tex`) ;
  77-1b, lignes 28 et 165 (la macro `\keshscreenshot` reste dans le préambule du maître ; la dépendance du `Makefile`
  reste compatible avec D9). **Le numéro de garde G28 est celui de la 77-1b** : la 77-0 prend **G29** (relevé :
  `grep -n "G29" crates/kesh-api/tests/textes_coherents.rs` et les fiches 77-x ne rendent rien).

## Décisions de la fiche (à confirmer par la validation)

- **D1 — `\input`, pas `\include`.** `\include` force un `\clearpage` avant et après chaque fichier, écrit un `.aux`
  par fichier (que la stabilisation du `Makefile` ne lit pas), ne s'emboîte pas et obéit à `\includeonly` : il change
  la pagination, donc le PDF, ce que la story s'interdit. `\input` insère le texte à l'endroit exact, sans saut de
  page ni `.aux`, et son résultat est celui du fichier d'origine. *Si la validation retient `\include`, la preuve
  d'identité (D4) ne tient plus : le PDF changerait.* Une compilation partielle (`\includeonly`) n'est pas un besoin : la
  mesure de la 77-1a travaille sur le fichier de chapitre seul.
- **D2 — Emplacement et noms : une liste fermée, fixée à la coupe, à source unique.**
  `docs/manual/fr/chapitres/utilisateur/<nom>.tex` et `docs/manual/fr/chapitres/administration/<nom>.tex`. Les 40 noms
  sont ceux que la validation P1 a obtenus en rejouant la coupe (`split.py`, titre sans accent, minuscules, tout
  non-alphanumérique devenu un tiret, tirets de bout retirés) ; **ils s'inscrivent dans une liste fermée, dans l'ordre
  du maître**, et non comme un calcul sur le titre. **Source unique** : le fichier
  de données `docs/manual/chapitres.txt`, une ligne `<manuel>/<nom>` par chapitre (`utilisateur/premiers-pas`,
  `administration/securite`…), les lignes vides et celles qui commencent par `#` ignorées ; **lu par
  `scripts/manuel-decoupe.py` (coupe, assemblage, recoupe) et par la garde G29 de `textes_coherents.rs`** (une lecture
  de lignes, sans analyseur TOML : le test Rust ne dépend d'aucune bibliothèque de plus). La liste n'est écrite nulle
  part ailleurs, ni en Python ni en Rust ; les 40 noms ci-dessous sont son contenu initial.
  **Tenue de la liste à l'ajout d'un chapitre (D2 du Project Lead, 2026-12-04)** : quand une fonctionnalité nouvelle
  ajoute un chapitre, **`docs/manual/chapitres.txt` se met à jour dans la même story**, le fichier `.tex` du chapitre et
  sa ligne `\input` du maître avec. G29 rougit sur un fichier de chapitre absent de la liste, **et** sur une ligne de la
  liste dont le fichier est absent, avec un message qui dit quoi mettre à jour (« ajouter la ligne
  `<manuel>/<nom>` à `docs/manual/chapitres.txt` » ou « retirer la ligne, ou créer le fichier »). La règle s'écrit dans
  cette fiche, au guide de rédaction et au `README.md` du manuel (D10), et **comme tâche « manuel » type des fiches
  futures** : « nouveau chapitre : liste de G29 (`docs/manual/chapitres.txt`) ». Utilisateur (25) : `bienvenue-dans-kesh`,
  `premiers-pas`, `onboarding`, `tableau-de-bord`, `gestion-de-votre-compte`, `plan-comptable`, `ecritures-comptables`,
  `exercices-comptables`, `comptabilite-multi-devises`, `carnet-d-adresses`, `facturation`,
  `factures-fournisseurs-et-paiements`, `comptes-bancaires`, `import-bancaire`, `reconciliation-bancaire`,
  `lettrage-et-postes-ouverts`, `rapports-comptables`, `comptabilite-analytique`, `exports-de-souverainete`,
  `isolation-des-donnees-par-societe`, `tracabilite-journal-d-audit`, `l-agent-ia-et-le-serveur-mcp`,
  `faq-et-depannage-utilisateur`, `conseils-d-utilisation-au-quotidien`, `annexes`. Administration (15) :
  `a-propos-de-ce-manuel`, `presentation-de-kesh`, `prerequis-systeme`, `installation`, `configuration`,
  `premier-demarrage`, `sauvegarde-et-restauration`, `mise-a-jour-de-kesh`, `securite`, `le-serveur-mcp`,
  `monitoring-et-logs`, `conformite-legale-suisse`, `depannage`, `maintenance`, `annexes`. **Le nom ne dépend plus du
  titre après la coupe** : l'epic réécrit des chapitres, titres compris, et un renommage forcé à chaque changement de
  titre ferait perdre à Git la détection de renommage, l'historique que cette décision veut garder ; un nouveau
  chapitre ajoute un nom à la liste, sa story le dit. **Pas de préfixe numérique** : l'ordre est celui des `\input`
  du fichier maître. Deux dossiers, car « Annexes » existe dans les deux manuels.
- **D3 — Le fichier maître** (`user-manual.tex`, `admin-manual.tex`) garde le préambule, la page de garde, la table des
  matières, **toute la queue à partir du dernier `\clearpage`** (`\clearpage`, `\keshversionnote`, `\end{document}`),
  et **une ligne `\input{chapitres/<manuel>/<nom>}` par chapitre**, dans
  l'ordre actuel, sans autre ligne entre la première et la dernière que des lignes vides ou de commentaire (G29 (d bis)) ;
  **le dernier chapitre finit à la ligne qui précède ce dernier
  `\clearpage`**. Le chemin est relatif à `fr/`, répertoire où xelatex tourne.
- **D4 — Coupe mécanique, par un script versionné** : `scripts/manuel-decoupe.py` (Python, `python3 -I`), **commité**
  (les branches qui modifient encore les monolithes se reportent mécaniquement, D15). Trois modes :
  `couper` (une fois : à la bannière `%%───` qui précède chaque `\section`, avec la liste de D2),
  `assembler` (D7, le même algorithme que `texte_manuel_assemble`, pour les scripts), `recouper` (D15). **Interface
  fixée** : `manuel-decoupe.py couper <utilisateur|administration> [--racine <dossier>]` (lit le maître monolithique,
  écrit les chapitres et le maître court ; code 0, ou 2 si un `\section` n'a pas de nom dans la liste ou inversement) ;
  `assembler <maître.tex>` (texte assemblé **sur la sortie standard**, octet pour octet ; code 2 si un fichier est
  absent) ; `recouper <manuel> <monolithe.tex> [--racine <dossier>]` (D15 ; **récrit le maître en entier**, préambule,
  lignes `\input`, queue, et les chapitres ; refuse, code 2, toute ligne `^(<<<<<<<|=======|>>>>>>>)`, tout
  `\section` sans nom dans la liste, **et tout monolithe dont le nombre de `\section` diffère du nombre de lignes de la liste pour ce manuel**, avec un
  message : l'attribution des chapitres aux noms est positionnelle, et un ajout ou un retrait de chapitre pendant un report
  se fait à la main, cas rare écrit à D15). **Règle de l'assembleur** : le contenu d'un fichier remplace la ligne `\input`
  (saut de ligne compris) ; on ne retire un `\n` final **que s'il est présent** (jamais `[:-1]` sans condition, qui
  mangerait un octet à un fichier sans saut de ligne final). Chaque fichier se
  termine par exactement le saut de ligne de sa dernière ligne ; aucun octet n'est ajouté ni retiré, aucun espace de fin
  corrigé, aucun commentaire déplacé. **Ni le script de coupe ni son test ne tournent en CI** (comme le script de
  preuve) : c'est dit ; la garde permanente est G29. La coupe se fait **à deux commits** : le premier (manuel utilisateur), le second
  (manuel d'administration), chacun avec sa preuve, pour que la revue lise le diff de l'un avant l'autre.
- **D5 — La preuve d'identité est un script versionné**, `scripts/manuel-identite.sh <réf-git>`, qui rejoue la
  preuve contre n'importe quel commit de référence (le tag v0.24.0 pour cette story ; une référence **postérieure** à la
  coupe fonctionne aussi). Il s'écrit **en shell** (`set -uo pipefail`, comme `scripts/synology/recette.sh`), emploie les
  outils déjà requis par les manuels (`xelatex`, `pdftotext`) et `python3 -I` pour l'assemblage. Il exige `xelatex` et
  `pdftotext` et **échoue bruyamment** s'ils manquent (jamais « vert » à vide). **Extraction asymétrique** :
  le côté **référence** par `git archive <réf> docs/manual | tar -x`, le côté **candidat** par l'**arbre de travail**
  (`git ls-files -co --exclude-standard docs/manual | tar -c -T - | tar -x`, ou copie directe) : un `git archive HEAD`
  côté candidat rendrait invisibles les modifications non commitées (la mutation 1) et les chapitres nouveaux non
  suivis. Dans un dossier temporaire hors du dépôt, avec `shared/` **et
  `screenshots/`** (24 PNG versionnés : sans eux, `\keshscreenshot` retombe sur `_placeholder` à 0,70 de largeur au lieu
  de 0,85 et les pages bougent, faux rouge) ; la version découpée se compile **elle aussi hors du dépôt** (les
  `fr/*.pdf` y sont versionnés) ; les deux côtés sont assemblés par `manuel-decoupe.py assembler` (une référence
  déjà coupée donne alors la même chose qu'une référence monolithique). Trois contrôles, pour chacun des deux manuels :
  1. **Texte source assemblé** : le maître dont chaque `\input` est remplacé par le contenu du fichier est
     **identique octet pour octet** à la source assemblée de la référence.
  2. **PDF** : les deux sources compilées avec les passes du `Makefile` ; `pdftotext -layout` **aplati**
     (`tr '\n' ' ' | tr -s ' '`) **et** `pdftotext -layout` **brut** : deux diffs **vides** (l'aplati cache les retours à
     la ligne d'une même page). Le nombre de pages est égal.
  3. **Références** : `.toc` et `.out` identiques, et l'ensemble des paires `\newlabel` de `.aux` identique ; **aucune**
     ligne du `.log` final de la version découpée ne correspond à `Rerun to get|Rerun LaTeX|Please rerun|Label\(s\) may
     have changed` (le motif du `Makefile`), à `There were undefined references` ni à `multiply defined`. **Pas de
     « Rerun » seul** : un `.log` propre en porte cinq (bannière et messages d'information de `rerunfilecheck`).
  **Exception datée (2026-12-04) : les fins de fichier.** `utilisateur/facturation.tex` et `administration/installation.tex`
  ne finissent pas par une ligne vide : TeX peut y voir une espace de fin de ligne de plus après l'`\input`. **Si la
  preuve PDF bouge pour cette seule cause**, on ajoute une ligne vide en fin de ces deux fichiers ; le texte assemblé
  change alors d'autant, ce que le contrôle 1 de cette même preuve constate et que l'on écrit au Dev Agent Record comme
  une exception (la coupe n'est plus octet pour octet sur ces deux fichiers, et le texte rendu reste identique).
  Codes de sortie : 0 identique, 1 écart (le diff est affiché), 2 emploi ou outil manquant. **Où il tourne** : à la
  main, par le développeur et la revue (journal dans `kesh-gate-logs/e77/77-0/`), et par `manuel-identite.test.sh` ;
  ni `ci.yml` (qui appelle les tests un par un) ni `gate-ci.sh` ne lancent ce test, la CI ne compilant pas de
  LaTeX : **c'est dit, pas supposé** ; la garde permanente est G29 (D6).
- **D6 — Une garde permanente dans `textes_coherents.rs`** (**G29**, numéro libre), indépendante de la référence :
  pour chaque manuel, (a) toutes les lignes `^\input\{chapitres/<manuel>/…\}$` (**regex ancrée** : un `%\input` en
  commentaire compte comme absent) du maître désignent un fichier existant ; (b) chaque fichier de
  `chapitres/<manuel>/` est cité par **un et un seul** `\input` ; (c) chaque fichier de chapitre contient **un seul**
  `\section`, compté avec le même motif que (d) (`^\s*\\section\{`, hors commentaires) (le nom du fichier est
  contrôlé par (g), non par (c)) ; (d) le maître ne
  contient plus **aucun** `\section` ni `\subsection`, **motif ancré en début de ligne, espaces de tête admis**
  (`^\s*\\section\{`, `^\s*\\subsection\{` : un `\section` indenté est vu ; les lignes de commentaire restent
  ignorées) ; (e) témoins sur textes fabriqués pour (a) à (d), (d bis) et (f) à (i),
  comme les autres gardes du fichier ; (f) **liste fermée des lecteurs** (D7 bis) ; (g) **la liste et les fichiers
  concordent** (D2) : un fichier de chapitre absent de `docs/manual/chapitres.txt`, ou une ligne de la liste dont le
  fichier est absent, fait rougir, avec le message qui dit quoi mettre à jour ; **(g) refuse aussi une ligne en double
  et tout `\r` dans la liste** ; (h) **aucun marqueur de conflit**
  (`^(<<<<<<<|=======|>>>>>>>)`) dans un chapitre ni dans un maître (un marqueur se compilerait comme du texte, sans
  que rien ne le voie) ; **(i) l'ordre des `\input` du maître est égal à l'ordre des lignes de la liste pour ce manuel**
  (sans quoi l'attribution positionnelle de `recouper` glisserait d'un nom, sans que rien rougisse). **(a) à (d), (d bis),
  (h) et (i) lisent le maître et les chapitres bruts** (lecture directe, non `lire()`,
  qui assemble) ; **(d) ignore les lignes de commentaire** (`^\s*%`) ; **(d bis) : entre le premier et le dernier
  `\input` du maître, seules des lignes `\input`, vides ou de commentaire** (du texte glissé entre deux `\input`
  échapperait à (d), qui ne voit que `\section` et `\subsection`). **Les minimums anti-vide** (nombre de
  chapitres lus, texte assemblé non vide) **se dérivent de la liste** (D17) : jamais un nombre en dur. **Ce sont tous des
  positifs de lecture** : nombre de `\section{` lus égal au nombre de lignes de la liste pour le manuel, et chaque
  fichier lu non vide ; **aucun compte de contenu**. Un test sans
  chapitre lu (nombre nul) **échoue** : jamais de vert à vide. **Angle mort assumé** : un
  `\input` imbriqué dans un chapitre n'est pas suivi (cas rare, écrit au test).
- **D7 — Les lecteurs lisent le manuel assemblé.** Une fonction unique, `texte_manuel_assemble(maître: &str) -> String`,
  remplace chaque ligne `\input{chapitres/…}` d'un maître par le contenu du fichier. **Elle vit dans
  `crates/kesh-api/tests/common/manuel.rs`** (déjà inclus par `#[path]` dans `textes_coherents`, `configuration_transmise`
  et `audit_route_registry` ; **`mcp_matrice_manuel` l'inclut à son tour par `#[path]`**), non recopiée. **`vat_rates.rs`
  est dans un autre crate (`kesh-db`) et ne peut pas inclure ce helper** : il **ne passe pas par l'assemblage** (voir
  ci-dessous). Les lecteurs se câblent : `lire()` de `textes_coherents` (pour tout chemin `docs/manual/fr/*-manual.tex` :
  **les cent sites existants, leurs clés de fichier et leurs listes ne changent pas** ; `manuels_fr()` compte encore trois
  maîtres `.tex`) ; **G4-ter** (`la_forme_libre_nnnn_nom_est_juste_partout`) lit ses `.tex` par `lire()`, non plus par
  `racine().join` ; **le `lire()` propre de `configuration_transmise`** : **un second nom, `lire_assemble`**, que seuls les
  trois sites `MANUEL_ADMIN` (lignes 3177, 3245 et 3502) emploient ; `lire` reste brut. Son corpus (ligne 1200, `corpus_texte`)
  lit le **maître brut plus les chapitres** (marche récursive, triée) : **chaque texte est lu une fois** ;
  **`audit_route_registry.rs:1344`** ; `mcp_matrice_manuel.rs` ; **`vat_rates.rs`** (lit **directement les chapitres** :
  parcours récursif de `chapitres/**`, repère cherché dans n'importe quel fichier, sans assemblage ; non-vacuité
  dérivée de la liste, D17) ; **`scripts/synology/recette.sh`** (sa fonction `listing` lit le manuel d'administration
  assemblé, par `manuel-decoupe.py assembler`). **Positif et mutation de chaque lecteur** (à écrire au test) :
  `lire()` de `textes_coherents` : positif durci de `manuels_fr()` (ci-dessous), mutation « `lire()` ne remplace rien » ;
  G4-ter : **positif de lecture** (le `controles >= 6` restreint aux `.tex` est retiré : mesuré, il vaut 0 pour
  `admin-manual.tex`, donc impossible, et c'est un compte de contenu, contraire à D17) : le texte lu pour
  `admin-manual.tex` contient autant de `\section{` que la liste compte de lignes `administration/…` ; mutation « lecture
  du maître seul » ; `lire_assemble` de `configuration_transmise` : `sections_synology` trouve ses sections,
  mutation idem ; son corpus : un texte présent seulement dans un chapitre, et nombre de textes lus ≥ longueur de la
  liste + 3 ; `audit_route_registry` : le compte du registre se trouve dans le texte assemblé ; `mcp_matrice_manuel` :
  la matrice se trouve ; `vat_rates.rs` : nombre de fichiers lus ≥ longueur de la liste, chacun lu et non vide, et
  parcours **récursif** (la mutation le rend non récursif, ou lit le maître seul : le nombre lu tombe aux seuls
  maîtres, sous la longueur de la liste). **`manuels_fr()` est durci de façon permanente** : pour les deux manuels, le texte assemblé
  contient `\begin{document}`, **un jeton propre au dernier chapitre** (par exemple `\label{sec:glossaire-comptable}` pour
  l'utilisateur, un jeton propre à `administration/annexes` pour l'administration, choisis à l'étape 0), et un nombre
  de `\section{` **égal au nombre de lignes de la liste** pour ce manuel (dérivé, non écrit en dur) ; **chaque fichier
  de la liste est lu et non vide**. **Source unique : les lecteurs de `docs/manual/chapitres.txt` sont
  `scripts/manuel-decoupe.py`, G29, `manuels_fr()`, `vat_rates.rs` (autre crate : il lit la liste par un chemin relatif,
  lecture de lignes) et le corpus de `configuration_transmise` ; ils dérivent leurs minimums de la liste, sans la recopier.** Les positifs « lu à
  vide » propres à d'autres tests (« Comptes analytiques », « Kesh fournit trois plans comptables ») **restent**.
- **D7 bis — Liste fermée des lecteurs (G29 (f), décision du Project Lead du 2026-12-04 : la variante la plus simple).** La garde
  G29 cherche **tout chemin vers `docs/manual` ou `manual/fr`, sous toutes ses formes** : les jetons `user-manual`,
  `admin-manual`, `docs/manual`, `manual/fr`, **et `\.tex\b`** (qui couvrent un `read_dir("docs/manual/fr")`, un `glob` Python, un chemin
  construit par `format!` ou `concat!`, et un glob ou un `find` sur `*.tex` ; mesuré : hors `docs/`, aucun fichier
  versionné ne porte `\.tex\b` sans porter déjà un autre jeton). **Le balayage porte sur tout `git ls-files`, hors `docs/`, `_bmad-output/` et les
  fichiers `.tex` eux-mêmes** (donc aussi `.github/`, `frontend/`, `website/` et les `Makefile`). **Une ligne de
  commentaire** est une ligne dont le premier caractère non blanc ouvre `//` (ce qui couvre `///`) ou `#` : elle est
  ignorée, et le doc-comment de `exports_global_e2e.rs:2371` ne fait pas rougir ; **les lignes `#` d'un fichier Markdown
  sont donc ignorées aussi**. **Un fichier qui n'est pas de l'UTF-8** (PDF, PNG) **est ignoré** (lecture en octets, rien
  à chercher). Un
  fichier qui matche et qui n'est pas dans la liste fermée fait rougir la garde, avec un message qui dit quoi faire :
  **passer par `lire()` ou `texte_manuel_assemble`, ou s'ajouter à la liste en justifiant** (une phrase de justification
  par entrée, écrite à côté). Contenu initial : `textes_coherents.rs`, `configuration_transmise.rs`,
  `audit_route_registry.rs`, `mcp_matrice_manuel.rs`, `common/manuel.rs`, `vat_rates.rs`, `scripts/synology/recette.sh`,
  `scripts/langage-clair.py`, `scripts/manuel-decoupe.py`, `scripts/manuel-identite.sh` et leurs tests de script, **et
  quatre entrées que le balayage rend aussi (relevé de la validation P4), chacune avec sa justification** :
  `.gitignore` (ses lignes qui écartent les artefacts de compilation des manuels : il ne lit rien), `README.md` (liens
  vers les PDF, aucune lecture), `CLAUDE.md` (cite les chemins des manuels dans ses règles ; aucune story ne le
  modifie, D11) et `scripts/tests/ci-seuls-artefacts.test.sh` (chemin fictif `docs/manual/fr/x.tex`, sans lecture).
  `textes_coherents.rs` est **exclu du balayage** (c'est le fichier de la garde) et ne figure donc pas à la liste ;
  `docs/manual/Makefile` est sous `docs/`, hors balayage, et ne figure pas non plus. L'étape 0 complète la liste par le
  relevé.
  **Second angle mort assumé** : un chemin **assemblé sans aucun des jetons** (par exemple
  `racine().join("docs").join("manual")` ou `["docs", "manual"].join("/")`) n'est vu par aucun jeton ; le filet est le
  même (les positifs de lecture).
  **Angle mort assumé (règle des cas rares, décision du 2026-12-04).** Une lecture brute **ajoutée à l'intérieur d'un
  fichier déjà autorisé** n'est pas vue par (f) : l'unité de contrôle est le fichier. Le filet est l'ensemble des
  positifs de lecture dérivés de la liste (D7), qui rougissent quand un lecteur lit à vide. (f) rattrape un fichier
  neuf qui nomme un chemin de manuel ; il **ne ferme pas** la classe « lecteur oublié », et la fiche ne l'affirme pas.
- **D8 — `scripts/langage-clair.py`** : la 77-0 n'y change que ce qui casse. L'interface `--label` et `--lignes`
  reste ; **la commande reçoit le fichier de chapitre** (`docs/manual/fr/chapitres/utilisateur/facturation.tex`), et
  `--lignes A-B` compte dans ce fichier. Si le script lit un maître et un `--label` qui ne s'y trouve plus, il
  **échoue avec un message qui nomme le dossier des chapitres** (code 2), au lieu de ne rien mesurer. **Le glossaire**
  (`sec:glossaire-comptable`) se lit dans `chapitres/utilisateur/annexes.tex`, non dans le fichier mesuré : une option
  `--glossaire` dont la valeur par défaut est **toujours `<dossier parent du dossier du fichier mesuré>/utilisateur/annexes.tex`**
  (le glossaire est dans l'annexe du manuel utilisateur, jamais dans celle de l'administration, qui n'a pas
  `sec:glossaire-comptable`), **avec un test** (rouge d'abord : aujourd'hui, `glossaire` sur `facturation.tex --label sec:facturation` sort 1
  avec « étiquette introuvable : sec:glossaire-comptable »). Les trois exemples de la docstring et du guide (§10) passent
  aux fichiers de chapitre. **« Avant »** : `--label sec:facturation` rejoué **sur le tag v0.24.0** (et non
  `--lignes 1722-2351`, dont la moyenne 11,2 et la médiane 11 diffèrent de 10,9 et 10 mesurées par étiquette). « Après » :
  la même commande sur le chapitre coupé ; **mêmes chiffres, numéros de ligne exclus** (la ligne 1751 devient 29) ;
  relevé de preuve au Dev Agent Record.
- **D9 — `Makefile`.** Les deux PDF dépendent de leurs chapitres :
  `fr/user-manual.pdf: $(wildcard fr/chapitres/utilisateur/*.tex)` et son pendant `administration`. Le `%.pdf` générique
  garde ses prérequis. Un chapitre modifié reconstruit le PDF (preuve : `make -n user` après `touch` d'un chapitre
  annonce la reconstruction ; après un `touch` du seul PDF, rien). La stabilisation continue de ne lire que
  `.aux`, `.toc`, `.out` : `\input` n'en crée pas d'autres. `make clean` n'a rien à supprimer de plus.
- **D10 — Documentation.** `docs/manual/README.md` (l'arborescence : les deux dossiers `chapitres/`, une phrase sur
  l'ordre dans le maître) ; `docs/manual/guide-de-redaction.md` : **une phrase** sous le point sur le gabarit et dans
  §10 (« un chapitre vit dans `docs/manual/fr/chapitres/<manuel>/<nom>.tex` ; la mesure lui prend ce fichier »), et les
  trois exemples du §10 ; **`docs/manual/README.md` annonce aussi `scripts/manuel-decoupe.py`, la procédure de D15,
  la source unique `docs/manual/chapitres.txt` et la règle « nouveau chapitre : liste de G29 » (D2), et dit que chaque
  fichier de chapitre finit par le saut de ligne de sa dernière ligne, tel qu'à la coupe (`utilisateur/facturation.tex` et `administration/installation.tex` ne finissent pas par une ligne vide) : un éditeur qui retire ou ajoute une ligne finale change le texte assemblé (pas le PDF) et fait
  rougir D5 (1)** ; le guide de rédaction porte la même règle « nouveau chapitre » ; `docs/manual/shared/gabarit-section.tex` : une ligne de commentaire disant que la
  section, dans un manuel, est le contenu d'un fichier de chapitre. Aucune autre phrase du guide ne change.
  **Sites de documentation relevés** : `docs/guide-developpeur.md` lignes 124 et 222 et
  `docs/agents-orchestration.md` ligne 229 se corrigent (le manuel est un dossier de chapitres) ;
  `docs/user-guide/fr/getting-started.md` ligne 3, descriptif, est un angle mort assumé si l'étape 0 confirme qu'il ne
  dit rien de faux.
- **D11 — Hors périmètre.** `de/`, `it/`, `en/` (un `README.md` chacun, aucun `.tex`) ; la brochure
  (`marketing-brochure.tex`, 692 lignes, pas un manuel de chapitres) ; le guide de l'API ; tout mot, toute étiquette
  `\label`, toute règle du manuel ; `CLAUDE.md` (D18 de l'epic : aucune story ne le modifie) ; les PDF (aucun
  commit de PDF).
- **D12 — Aucune règle visible ne change ; rien à écrire au manuel.** La règle « toute règle visible s'écrit au
  manuel » (CLAUDE.md) ne s'applique pas : le texte rendu est identique, ce que D5 prouve. La tâche « manuel » de la
  fiche se réduit à cette preuve, et la revue l'audite à ce titre.
- **D13 — Notes de version : aucune.** Changement interne de la documentation, sans effet pour l'utilisateur ni
  l'administrateur ; pas d'entrée de CHANGELOG (assemblé depuis les *Notes de version* des fiches : celle-ci n'en
  porte pas).
- **D14 — Ordre dans l'epic et dans `main`.** La 77-0 passe **avant** toute autre story de l'epic qui touche le manuel
  (77-1b, 77-1c, 77-2 et suivantes), **et entre dans `main` avant les autres epics** (Q1 tranchée, section « Dérogation »).
  Elle est la seule story de l'epic qui déplace du texte ; les suivantes le réécrivent sur place.
- **D15 — Les branches qui modifient encore les monolithes.** Relevé de la validation P3, par `git log
  origin/main..origin/<b> -- docs/manual/fr/user-manual.tex docs/manual/fr/admin-manual.tex` (le squash le rend
  **indicatif**, à réconcilier à l'étape 0 par `git diff $(git merge-base origin/main b) b -- docs/manual/fr/*-manual.tex`).
  **À reporter** : `epic/70-factures-recurrentes` (avec `story/70-1-produits-types-et-prix-dates` et
  `story/70-1c-droits-prix-serveur`), `epic/79-corrections-1211`, l'epic 74 (Beat ; aucune branche dans `origin` à ce
  jour), `epic/72`, `epic/68`, la voie de Beat, et `epic/77` elle-même (les fiches 77-1b et 77-1c). **Sortent de la liste** :
  `epic/67-ecritures-justes-suite` et `story/76-5-taux-tva-fournisseur` (dans la v0.24.0) et `epic/78-bugs-simples` (déjà
  publiée). L'étape 0 relève à nouveau, branche par branche. Après la coupe, chacune entre en conflit
  sur le maître. **Cas rare écrit ici** : un report qui ajoute ou retire un chapitre se fait à la main (`recouper` refuse,
  code 2, un nombre de `\section` différent du nombre de lignes de la liste) ; on édite le maître, la liste et le fichier, puis G29 (g),
  (i) et D5 (1) le contrôlent. **Procédure de report, par la branche qui reporte** (geste Git compris) :
  (0) `git merge origin/main` ; sur les deux maîtres en conflit, **`git checkout origin/main -- docs/manual/fr/user-manual.tex
  docs/manual/fr/admin-manual.tex`** (le maître de `main`, court), les chapitres de `main` étant déjà là ;
  (1) `manuel-decoupe.py assembler` sur le `main` coupé donne le monolithe de `main` ; (2) fusion à trois voies
  `git merge-file -p <monolithe de main> <monolithe au merge-base> <monolithe de la branche>` (ces deux derniers sont des
  fichiers d'avant la coupe, extraits par `git show`) ; **le code de sortie de `merge-file` est le nombre de conflits :
  non nul, on résout à la main le fichier produit avant de continuer** ; (3) `manuel-decoupe.py recouper` récrit le
  maître **et** redistribue le résultat dans les chapitres (liste de D2) ; **il refuse, code 2, un monolithe dont le
  nombre de `\section` diffère du nombre de lignes de la liste pour ce manuel** : un chapitre nouveau est le cas rare
  écrit plus haut, fait à la main ; **il refuse toute ligne de marqueur de conflit** (sans quoi l'étape (4) serait
  verte, la comparaison se faisant avec un résultat qui contient les marqueurs) ; (4) `scripts/manuel-identite.sh`
  n'est pas applicable à la tête obtenue (la référence a changé) : on contrôle à la place le texte assemblé (D5,
  contrôle 1) contre le résultat de (2), puis `git add`. Le garde-fou contre un texte remis dans le maître est G29 (d),
  contre un marqueur oublié G29 (h). **Variante du contributeur à commit unique** : `git rebase --onto origin/main
  <ancien commit> <branche>` produit le même conflit sur le maître ; on suit (0) à (4) sur le commit rejoué. Le script
  de coupe étant versionné (D4), le report est mécanique ; un conflit de texte du `merge-file` se résout à la main,
  comme toujours. **La procédure est prouvée** (AC 12), non seulement écrite.
- **D16 — Annonce.** À l'entrée de la 77-0 dans `main`, message de synchronisation « [Kesh synchro] Epic 77 : fusion »
  (forme fixe de CLAUDE.md : fichiers et modules = `docs/manual/fr/*-manual.tex` coupés en 40 chapitres,
  `scripts/manuel-decoupe.py`, `manuel-identite.sh`, G29, les lecteurs de D7 ; migrations : aucune ; dépendances :
  chaque epic qui touche le manuel, 70, 72, 68, 74, 79 et la voie de Beat, reprend `main` puis reporte par D15 ; le 67
  est dans la v0.24.0). **L'orchestrateur envoie ce message et annonce l'ordre d'entrée : la 77-0 entre dans `main` en
  premier (Q1, tranchée le 2026-12-04).**

- **D17 — Aucune taille imposée aux manuels (Project Lead, 2026-12-04).** Le Project Lead préfère un document plus gros,
  clair et complet. **Aucun seuil ne borne la taille par le haut, aucun contrôle ne rougit parce qu'un manuel grandit.**
  Les contrôles de non-vacuité de la fiche (G29, `manuels_fr()`, `vat_rates.rs`, le corpus de `configuration_transmise`,
  AC 5) **ne bornent que le vide** et **ne sont pas des nombres en dur** (ni `> 1000` lignes, ni `≥ 43`, ni « 5
  `\section` ») : ils se **dérivent de la liste fermée** (nombre de fichiers lus ≥ longueur de la liste ; chaque
  fichier de la liste lu et non vide ; un jeton propre au dernier chapitre ; nombre de `\section` égal au nombre de
  lignes de la liste). Un manuel qui gagne un chapitre, ou dont un chapitre double, ne fait rougir rien.

## Acceptance Criteria

1. Le manuel utilisateur compte, **au jour de la coupe**, **25 fichiers** dans `docs/manual/fr/chapitres/utilisateur/` et le manuel
   d'administration **15** dans `…/administration/`, nommés selon D2 ; `user-manual.tex` et `admin-manual.tex` ne
   contiennent plus ni `\section` ni `\subsection`, et une ligne `\input` par chapitre, dans l'ordre d'origine.
2. `scripts/manuel-identite.sh v0.24.0` sort **0** pour les deux manuels : source assemblée identique octet pour
   octet ; `pdftotext -layout` aplati **et brut** sans écart ; même nombre de pages ; `.toc` et `\newlabel` identiques ;
   aucun motif du contrôle 3 de D5 au `.log` final. Le journal est dans
   `kesh-gate-logs/e77/77-0/`, hors du dépôt, et sa ligne de verdict est citée au Dev Agent Record.
3. **Mutation 1 (mot changé)** : changer un mot dans un fichier de chapitre fait sortir le script en **1**, avec le diff
   du texte assemblé et du texte du PDF ; le fichier restauré, il resort en 0 (*toucher le fichier après la
   restauration*, la mutation ne doit pas laisser un binaire périmé : ici, un PDF recompilé).
4. **Mutation 2 (`\input` retiré)** : retirer une ligne `\input` du maître fait rougir le contrôle 1 du script
   **et** la garde G29 (b) ; **mutation 3 (chapitre renommé)** : un fichier dont le nom n'est plus dans la liste fermée
   de D2 fait rougir G29 (g) ; **mutation 4** : un `\section` remis dans un maître fait rougir G29 (d) ; **mutation 5
   (lecture à vide)** : **pour chaque lecteur de D7**, la mutation nommée à D7 (lecture du seul maître, ou parcours
   non récursif) fait rougir **son** positif de lecture (nombre de `\section{` lus égal au nombre de lignes de la liste,
   fichiers lus non vides) ; pour G4-ter, la lecture du maître seul fait rougir ce positif ; en particulier `vat_rates.rs` remis à un parcours non récursif, ou
   à la lecture du seul maître, fait rougir son contrôle « fichiers lus ≥ longueur de la liste ». **Mutation 6** :
   un **fichier neuf** qui nomme un chemin de manuel (`user-manual`, `docs/manual`, `manual/fr`…) sans être dans la liste
   de G29 (f) fait rougir (f) avec son message (la lecture brute ajoutée dans un fichier déjà autorisé n'est pas vue :
   angle mort assumé, D7 bis) ;
   **mutation 7** : un fichier de chapitre ajouté sans ligne dans `docs/manual/chapitres.txt`, puis une ligne
   ajoutée sans fichier, une ligne en double, une ligne en CRLF, font rougir G29 (g), avec le message de D2 ; **mutation 8** : un marqueur `<<<<<<<` dans un
   chapitre fait rougir G29 (h) ; **mutation 9** : une ligne de la liste déplacée (ordre différent des `\input` du
   maître) fait rougir G29 (i) ; **mutation 10** : du texte glissé entre deux `\input` du maître fait rougir G29 (d bis) ;
   **mutation 11** : un second `\section` ajouté dans un fichier de chapitre fait rougir G29 (c) ; **mutation 12** : un
   `\section` **indenté** remis dans un maître fait rougir G29 (d).
   Chaque mutation est restaurée et le gate repasse au vert.
5. Les gardes de `textes_coherents.rs` qui lisent les manuels (G2, G4-bis, **G4-ter (son site de lecture passe par
   `lire()`, et son positif devient un positif de lecture, D7)**, G12, G18, G18-bis, G19, G20,
   G22, G23, G25, G26, G27 et celles que l'étape 0 relève au-delà de cette liste) sont **vertes**, leur logique
   inchangée **sauf le site de lecture de G4-ter** ; `mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry`
   (`le_manuel_dit_le_compte_du_registre`) et le test de `vat_rates.rs` (fichiers lus ≥ longueur de la liste) aussi ;
   `scripts/synology/recette.sh` lit le manuel assemblé. Une garde qui n'aurait lu qu'un maître et
   passe à vide est un défaut : les positifs de D7 le prouvent. **Preuve de non-vacuité, contrôle de développement**
   (versé au Dev Agent Record, **non permanent** : il rougirait au premier changement de manuel d'une story 77-x ; le
   permanent est le positif durci de `manuels_fr()`, D7) : le nombre d'**octets**
   (`.len()`) du texte rendu par `lire(…)` pour **chacun des deux manuels** est égal à la taille du `.tex` de la
   référence (`git show … | wc -c`), et l'**empreinte** du texte assemblé par Rust (`texte_manuel_assemble`) égale
   celle de l'assemblage Python (`manuel-decoupe.py assembler`), pour les deux manuels. **Aucun de ces contrôles ne
   borne la taille** (D17).
6. `scripts/langage-clair.py mesure|glossaire|structure` sur `chapitres/utilisateur/facturation.tex --label
   sec:facturation` rend **les mêmes chiffres, numéros de ligne exclus**, que `--label sec:facturation` rejoué sur le tag v0.24.0 (D8) ;
   `glossaire` lit `chapitres/utilisateur/annexes.tex` et son test existe ; sur un maître sans chapitre, il sort en 2 avec le message de D8.
7. `make -n user` et `make -n admin` annoncent la reconstruction après un `touch` d'un chapitre (D9) ; `make fr`
   produit les trois PDF, **non commités** : il écrase les PDF versionnés, qu'un
   `git checkout -- docs/manual/fr/*.pdf` restaure ensuite.
8. `docs/manual/README.md`, le guide de rédaction (§10 et la phrase de D10) et le commentaire du gabarit disent où
   vivent les chapitres ; `grep -rn "user-manual.tex --\|user-manual.tex --label" docs scripts` ne trouve plus de
   mesure donnée sur le maître.
9. **Propagation** (§ *Propagation post-patch* de CLAUDE.md) : le `grep` du symptôme (un chemin de manuel lu comme un
   seul fichier) est refait sur tout le dépôt hors `_bmad-output/`, et **chaque site** est résolu ou nommé comme
   angle mort assumé ; les occurrences de `_bmad-output/` (fiches et rétrospectives passées) ne se corrigent pas :
   ce sont des archives.
10. **Gate complet** (exception `kesh-db` de CLAUDE.md : `vat_rates.rs` est un fichier de repository) : fmt, clippy,
    nextest, puis `scripts/gate-ci.sh` au dernier commit de code, après remise à zéro de la base ; entre deux passes,
    gate ciblé `binary(textes_coherents)`, `binary(configuration_transmise)`, `binary(mcp_matrice_manuel)`,
    `binary(audit_route_registry)` et les tests de lib de `kesh-db`. Pas d'E2E ni de frontend (le frontend ne lit pas les
    manuels, le `Dockerfile` ne copie pas `docs/`, la CI ne compile pas de LaTeX) : la règle E2E de CLAUDE.md vise tout push
    qui touche du code exécutable ; **exemption accordée par le Project Lead le 2026-12-04 (Q2)**. **Le gate complet
    se rejoue sur une base `main`** (la branche part de `main` au tag v0.24.0). **Le story file n'affirme que ce qui a tourné.**
11. Aucun PDF n'est commité (`git diff --stat origin/main | grep -c pdf` vaut 0).
12. **La procédure de D15 est prouvée** : rejouée dans un clone jetable sur `origin/story/70-1c-droits-prix-serveur`
    (ou la branche vivante la plus touchée à l'étape 0), le texte assemblé après (3) est **égal** au résultat de la
    fusion à trois voies (2) ; un conflit simulé (marqueurs) fait **refuser** `recouper` ; le résultat compile hors
    dépôt. Le journal est dans `kesh-gate-logs/e77/77-0/`.
13. **Source unique et tenue des listes** (D2) : `docs/manual/chapitres.txt` est lu par `manuel-decoupe.py`, G29,
    `manuels_fr()`, `vat_rates.rs` et le corpus de `configuration_transmise`, **et par aucun autre lecteur connu** (non contrôlé : G29 (f) ne cherche que les jetons de chemin des manuels, pas
    `chapitres.txt` ; angle mort assumé, un lecteur de plus de la liste ne fausse rien) ; ces cinq lecteurs
    dérivent leurs minimums de la liste, sans la recopier, et figurent à la liste de G29 (f) pour ce fichier ; la règle « nouveau chapitre : liste de G29 » figure à la fiche, au guide de rédaction et au
    README du manuel. **Aucune taille n'est imposée** (D17) : aucun nombre en dur ne borne un manuel.

## Tasks / Subtasks

- [ ] **Tâche 0 — Relevé** (AC : 9)
  - [ ] Refaire les deux `grep` de « Contexte relevé » ; ajouter tout lecteur trouvé à la liste de D7 ;
        **relever les branches vivantes qui touchent les monolithes** (D15) ; **refaire les mesures du « Contexte relevé »
        sur le tag v0.24.0 et relancer `couper` sur le `main` du moment si autre chose a touché les manuels** (section
        « Dérogation »).
  - [ ] `scripts/synology/recette.sh` : correction obligatoire (D7), non un choix.
  - [ ] Helper de D7 : `crates/kesh-api/tests/common/manuel.rs` (relevé fait, à confirmer).
  - [ ] Mesurer la **référence** : compiler le tag v0.24.0 (les deux manuels, extraits par `git archive`, `screenshots/` compris)
        et conserver `pdftotext` aplati et brut, `.toc`, `\newlabel`, nombre de pages, ainsi que `langage-clair.py
        --label sec:facturation`, dans `kesh-gate-logs/e77/77-0/avant/`.
- [ ] **Tâche 1 — Le script de preuve d'abord, rouge** (AC : 2, 3)
  - [ ] Écrire `scripts/manuel-identite.sh` (D5) et un test `scripts/tests/manuel-identite.test.sh` sur un dépôt
        fabriqué minuscule (un maître, deux chapitres) : vert quand identique, **rouge** quand un mot change, quand un
        `\input` manque, **quand un mot change dans l'arbre de travail sans être commité (code 1, D5)**, quand
        `xelatex` est absent (code 2).
  - [ ] Le lancer sur le dépôt non coupé sort 0 : ce n'est **pas** un témoin de non-vacuité (vrai par construction) ;
        **la non-vacuité vient de la mutation 1** (AC 3).
  - [ ] Écrire `scripts/manuel-decoupe.py` (D4) et son test (coupe puis assemblage = identité, sur le dépôt fabriqué).
- [ ] **Tâche 2 — Gardes et lecteurs, rouges avant la coupe** (AC : 4, 5)
  - [ ] `texte_manuel_assemble` (dans `common/manuel.rs`) et son câblage dans les lecteurs de D7 (`lire()` des deux
        binaires, G4-ter, `audit_route_registry`, `mcp_matrice_manuel`, `vat_rates.rs`), `recette.sh` et `langage-clair.py` ;
        témoins sur textes fabriqués (un `\input` ; deux ; un `\input` d'un fichier absent qui **panique**).
  - [ ] Garde G29 (D6) et son entrée dans le tableau des gardes en tête du fichier ; elle est rouge tant que les
        chapitres n'existent pas, ou vide si l'on exclut le cas sans chapitre (décision au développement, dite).
        Ses témoins de (e) comprennent un `\section` **indenté**, vu par (c) dans un chapitre et par (d) dans un maître.
- [ ] **Tâche 3 — Coupe du manuel utilisateur** (AC : 1, 2)
  - [ ] Coupe par le script versionné (D4) et la liste `docs/manual/chapitres.txt` (D2) ; 25 fichiers ; un commit.
  - [ ] `scripts/manuel-identite.sh v0.24.0` : verdict au Dev Agent Record ; gardes vertes.
- [ ] **Tâche 4 — Coupe du manuel d'administration** (AC : 1, 2)
  - [ ] Idem, 15 fichiers ; un commit ; `scripts/synology/recette.sh` rejoué (D7).
- [ ] **Tâche 5 — Outillage et documentation** (AC : 6, 7, 8)
  - [ ] Rédiger la procédure de D15 dans `docs/manual/README.md` ; préparer le message de D16.
  - [ ] `Makefile` (D9), `scripts/langage-clair.py` (D8), README du manuel, guide de rédaction, gabarit (D10).
- [ ] **Tâche 6 — Mutations** (AC : 3, 4, 12)
  - [ ] Les douze mutations (la cinquième : lecture à vide de **chaque** lecteur ; 6 : fichier neuf hors liste ; 7 : liste et
        fichiers discordants, doublon, CRLF ; 8 : marqueur de conflit ; 9 : ligne de la liste déplacée, G29 (i) ; 10 :
        texte entre deux `\input`, G29 (d bis) ; 11 : second `\section` dans un chapitre, G29 (c) ; 12 : `\section`
        indenté dans un maître, G29 (d)), chacune restaurée ; *toucher le fichier* après chaque restauration.
  - [ ] Rejouer D15 dans un clone jetable (AC 12).
- [ ] **Tâche 7 — Manuel : aucune règle visible ne change** (D12)
  - [ ] Écrire au Dev Agent Record : « aucune règle visible ne change ; la preuve est AC 2 ». Pas de ligne `% R###`
        à ajouter ni à retirer : `grep -c '^%.*% R[0-9]'` identique avant et après sur les deux manuels.
  - [ ] **Tâche « manuel » type des fiches futures** (D2) : « nouveau chapitre : liste de G29
        (`docs/manual/chapitres.txt`) » ; la règle est écrite au README et au guide de rédaction (D10).
- [ ] **Tâche 8 — Gate** (AC : 10, 11)
  - [ ] Gate ciblé entre deux passes (AC 10 : quatre binaires `kesh-api` et lib `kesh-db`) ; `scripts/gate-ci.sh` **sur la base `main` (v0.24.0)**, au dernier commit de code, après remise à zéro de la base
        (CLAUDE.md § *Base de gate*) ; tout lourd par `station-place nice -n 19 scripts/mem-guard.sh …`.

## Dev Notes

- **Ce que la coupe ne doit pas casser** : les étiquettes `\label{sec:…}` (d'autres sections les citent par `\ref`) ;
  les blocs `% exemple-presentation` de G27 (ils vivent dans un chapitre : l'assemblage les retrouve) ; les
  marqueurs `% R###`, `% report epic 75`, `% report main` (commentaires de report, lus par des gardes) ; les
  fins de ligne et l'espace final de chaque ligne (la preuve est octet par octet).
- **`\input` et la fin de fichier** : chaque fichier de chapitre finit par le saut de ligne de sa dernière ligne, tel qu'à
  la coupe. Tous ne finissent pas par une ligne vide (`utilisateur/facturation.tex` finit par `s\n`,
  `administration/installation.tex` par `y\n`). La coupe reproduit l'original, et la preuve octet par octet le dira. Un
  éditeur qui retire ou ajoute une ligne finale change le texte assemblé.
- **Les `\ref` et `\label` inter-chapitres** résolvent comme avant : LaTeX lit un texte unique ; D5 (3) le prouve
  par `.aux` et `.log`.
- **Les deux compilations de la preuve** coûtent plusieurs passes `xelatex` chacune ; elles passent par
  `station-place nice -n 19 scripts/mem-guard.sh`, en arrière-plan, sans `timeout`.
- **Pas de `pdftotext` sur un PDF commité** : les PDF du dépôt (`fr/*.pdf`) ne servent pas de référence, ils datent de
  la dernière release ; la référence se recompile.
- **Risque nommé** : une garde qui lit le maître seul (et non l'assemblage) passerait à vide, puisque le maître ne
  porte plus de texte. D7 la prévient par le positif de lecture (AC 5) ; l'étape 0 inventorie les sites **qui ne
  résolvent pas** (CLAUDE.md § *Inventorier les sites NON RÉSOLUS*) : tout `read_to_string` ou `lire` d'un chemin de
  manuel, y compris par `format!` ou concaténation de chemin, que le `grep` des noms littéraux ne voit pas. La première
  rédaction en avait oublié quatre : un `read_dir` non récursif à minimum faible passe à vide, d'où la mutation 5.

### Project Structure Notes

- Aucun code de production touché : `docs/manual/`, `scripts/`, `crates/kesh-api/tests/` et un **test** de
  `crates/kesh-db/src/repositories/vat_rates.rs`. Modules (un crate dont le **code de production** change) : **zéro**, mais
  **l'exception `kesh-db` impose le gate complet** (AC 10).
- Passe de validation : le prompt nomme le manuel (CLAUDE.md § *Le prompt d'une passe doit NOMMER le manuel*) :
  ici, l'axe est « le PDF et le texte assemblé sont identiques », contrôlé par la passe elle-même en rejouant D5.
  Axes obligatoires : identité (D5 rejoué), lecteurs (inventaire des sites non résolus **et des formes de lecture qui
  contournent `lire()`**, liste fermée de G29 (f)), gardes (G29 et mutations), absence de taille imposée (D17),
  documentation (D10), absence de PDF commité, branches vivantes et procédure de report (D15).

### References

- [Source : `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` § *Livraison au fil des releases*,
  § *Contrôle commun à toutes les stories*]
- [Source : `docs/manual/Makefile`, règle `%.pdf` et boucle de stabilisation]
- [Source : `crates/kesh-api/tests/textes_coherents.rs`, `lire` (l. 51) et `manuels_fr` (l. 58)]
- [Source : `docs/manual/guide-de-redaction.md` §§ 5 et 10]
- [Source : décision du Project Lead du 2026-12-03 (story 77-0), rapportée par l'orchestrateur]

## Décisions du Project Lead sur les questions de la fiche (2026-12-04)

**Q1 — Ordre d'entrée dans `main` : tranchée le 2026-12-04.** La documentation passe en premier. `story/77-0` part de
`main` **au tag v0.24.0**, et sa PR va **directement vers `main`**, avant les autres epics, qui reprennent ensuite `main`
et reportent leurs changements de manuel par D15. Les 40 noms de D2 restent valables : la v0.24.0 n'ajoute aucun
`\section`. Si autre chose touche les manuels dans `main` avant la fusion, on relance `couper` sur le nouveau `main` et
l'on rejoue D5. Dérogation écrite en tête de fiche et au fichier d'epic ; D14, D15, D16 et AC 11 en tirent les conséquences.
D1 (`\input`) et D2 (emplacement et noms) restent des choix de la fiche.

**Q2 — Pas d'E2E ni de frontend pour cette story : exemption accordée le 2026-12-04.** Gate complet Rust seulement
(`gate-ci.sh`), **sur base `main`** (AC 10). La story ne change que la documentation, des scripts et des tests Rust, et
le frontend ne lit pas les manuels.

## Notes de version

Aucune (D13).

## Change Log

- 2026-12-04 : fiche rédigée (Sonnet 5.5). Validation à lancer (P1 Opus, modèles alternés ; le prompt nomme le manuel).
- 2026-12-04 : validation P1 (Opus) 0/3/5/11, remédiée : H1 quatre lecteurs oubliés (`vat_rates.rs`,
  `audit_route_registry`, `lire()` de `configuration_transmise`, `recette.sh`) et gate complet (exception `kesh-db`) ;
  H2 glossaire de `langage-clair.py` ; H3 script de coupe versionné, procédure de report D15, annonce D16, Q1 au Project Lead
  (recommandation : 77-0 la première) ; M1 garde G29 (G28 est à la 77-1b) ; M2 motifs du `.log` ; M3 extraction par
  `git archive` avec `screenshots/` ; M4 « avant » par `--label` sur `35f683ce2` ; M5 liste fermée de 40 noms ; L1 à L11
  appliqués. Les fiches 77-1b et 77-1c portent une note de passe (L10). Statut maintenu `drafted` ; P2 à lancer.
- 2026-12-04 : validation P2 (Sonnet) 0/1/5/7, remédiée ; recyclage (lecteur oublié) déclaré, variante liste fermée
  accordée par le Project Lead le 2026-12-04. H1 cinquième lecteur (G4-ter) câblé, G29 (f) à liste fermée des lecteurs
  (D7 bis) ; M1 `manuels_fr()` durci par un positif dérivé de la liste ; M2 positif et mutation par lecteur
  (mutations 5 à 8) ; M3 candidat = arbre de travail, `.out` comparé, cas non commité ; M4 D15 complétée (maître
  récrit, marqueurs refusés, gestes Git, variante `--onto`, AC 12, relevé des branches) ; M5 `vat_rates.rs` lit les
  chapitres directement, empreinte Rust/Python sur les deux manuels, règle du `\n` final ; L1 à L7 appliqués (tâche 3,
  AC 5 en contrôle de développement, Q2, sites de documentation, `lire_assemble`, G29 sur maîtres bruts et source
  unique `docs/manual/chapitres.txt`, ligne vide finale au README). Décisions du Project Lead du 2026-12-04 : D1 liste
  fermée des lecteurs ; D2 tenue de la liste à l'ajout d'un chapitre (G29 (g), tâche « manuel » type) ; D3 aucune
  taille imposée (D17 : minimums dérivés de la liste, jamais en dur). Une passe P3 (Opus) reste à lancer.
- 2026-12-04 : validation P3 (Opus) 0/0/5/5, remédiée ; deuxième recyclage (lecteur oublié) déclaré ; simplifications S1 à
  S3 accordées par le Project Lead le 2026-12-04 ; Q1 et Q2 tranchées. S1 (M2) : G29 (f) cherche `user-manual`,
  `admin-manual`, `docs/manual`, `manual/fr` dans tout `git ls-files` hors `docs/`, `_bmad-output/` et `.tex`, lignes de
  commentaire ignorées (L2) ; lecture brute ajoutée dans un fichier autorisé : angle mort assumé ; l'affirmation « ferme
  la classe » est retirée. S2 (M5) : `recouper` refuse un nombre de `\section` différent de celui de `main` ; G29 (i)
  (ordre des `\input` = ordre de la liste) et mutation 9. S3 (M3) : tous les positifs anti-vide sont des positifs de
  lecture dérivés de la liste, `controles >= 6` de G4-ter retiré (D7, AC 4, AC 5). Q1 (M1) : base `main` au tag v0.24.0,
  PR directe vers `main`, section « Dérogation », `35f683ce2` remplacé par le tag partout (D5, D8, AC 2, AC 6, tâche 0,
  D15), D15, D16 et AC 11 mis à jour. Q2 : pas d'E2E, gate complet sur base `main` (L5). M4 : AC 13 énumère les cinq
  lecteurs de `chapitres.txt`. L1 (fins de fichier), L3 (G29 (d bis), mutation 10), L4 (doublons et `\r` refusés par
  G29 (g)). Une passe P4 (Sonnet) reste due.
- 2026-12-04 : validation P4 (Sonnet) 0/0/0/8, LOW corrigés en un lot ; passe ciblée à suivre. L1 D15 (3) aligné sur le
  refus de `recouper` (nombre de `\section` ≠ lignes de la liste) ; L2 liste fermée de G29 (f) complétée de quatre
  entrées justifiées (`.gitignore`, `README.md`, `CLAUDE.md`, `scripts/tests/ci-seuls-artefacts.test.sh`), deux
  contradictions retirées (`Makefile`, `textes_coherents.rs`), forme d'une ligne de commentaire et fichiers non UTF-8
  écrits ; L3 jeton `\.tex\b` à (f) et second angle mort (chemin assemblé sans jeton) ; L4 `--glossaire` toujours
  `<dossier parent>/utilisateur/annexes.tex` ; L5 (c) ne garde que le `\section` unique, le nom va à (g), mutation 3 sur
  (g) ; L6 motif de (d) ancré en début de ligne ; L7 AC 13 « aucun autre lecteur connu » ; L8 étiquettes de passes
  retirées du corps. Point du rapport : exception datée de D5 pour les fins de fichier de `facturation.tex` et
  `installation.tex` (ligne vide ajoutée si la preuve PDF bouge).
- 2026-12-04 : passe ciblée P5 (Haiku, diff de `b9cb8e921`) 0/0/2/1 ; remédiée par l'orchestrateur (prémisses lues
  au texte de la fiche) : M1 la clause (c) n'avait plus de mutation depuis le déplacement du nom vers (g) → mutation 11 ;
  M2 le motif de (d) ancré en colonne 0 laissait passer un `\section` indenté → `^\s*\\section\{`, mutation 12 ;
  L7 l'AC 13 annonçait un contrôle de `chapitres.txt` qui n'existe pas → écrit « non contrôlé, angle mort assumé ».
  Passe ciblée P6 (Sonnet) à suivre sur ce seul commit.
- 2026-12-04 : passe ciblée P6 (Sonnet, diff de `39740deb0`) 0/0/0/2, LOW de texte corrigés et vérifiés par grep
  (motif de (c) aligné sur (d) ; témoin d'un `\section` indenté) : **validation terminée**, statut `ready-for-dev`.
  Tendance par passe : P1 0/3/5/11 (Opus), P2 0/1/5/7 (Sonnet), P3 0/0/5/5 (Opus), P4 0/0/0/8 (Sonnet), P5 ciblée
  0/0/2/1 (Haiku), P6 ciblée 0/0/0/2 (Sonnet). Deux recyclages (lecteur oublié) déclarés au Project Lead ; convergence
  par ses simplifications (liste fermée, refus de `recouper`, positifs dérivés de la liste, aucune taille imposée).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
