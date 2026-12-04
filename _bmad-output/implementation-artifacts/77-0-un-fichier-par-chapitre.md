# Story 77-0 : Un fichier `.tex` par chapitre, pour le manuel utilisateur puis le manuel d'administration (#1507)

Status: drafted

*Fiche rédigée le 2026-12-04 (Sonnet 5.5), selon `bmad-create-story`, sur décision du Project Lead du 2026-12-03 :
découper le manuel utilisateur, puis le manuel d'administration, en un fichier `.tex` par chapitre, **juste après la
release v0.23.1 et avant que d'autres stories touchent le manuel**. Epic 77, grand epic par dérogation
(`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`). Base : `epic/77-documentation-langage-clair`
reprise sur `main` à `35f683ce2` (v0.23.1) ; aucun fichier de `docs/`, `crates/` ou `scripts/` ne diffère de `main`.
Branche de développement : `story/77-0-un-fichier-par-chapitre`, partie de l'epic.
**Aucune migration, aucun code de production (un test de `kesh-db` change), aucun changement d'API. Aucun mot du manuel ne change.** Aucune
compilation ni aucun gate lancé pour écrire la fiche. La validation P1 (Opus) a rejoué la coupe et la preuve : le
principe tient, quatre lecteurs étaient oubliés, remédiés ci-dessous (Change Log).*

## Story

En tant que rédacteur ou relecteur du manuel, je veux que chaque chapitre vive dans son fichier, afin que les stories
de l'epic 77 (une par chapitre ou deux) modifient des fichiers distincts : des diffs lisibles, des revues par fichier,
et des fusions sans conflit entre le travail de l'epic et les reports de `main`.

## Contexte relevé (lu au dépôt, à relire à l'étape 0)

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
  L'étape 0 refait ce `grep` **et** un second, plus large (`grep -rn "\.tex"` hors `target/`, `node_modules/` et
  `_bmad-output/`) : un lecteur oublié se voit à la première lecture à vide.
- **Les fiches 77-1b et 77-1c** (statut `drafted`) deviennent fausses par endroits ; **la présente passe a relevé
  ces endroits dans une note de passe de chacune** (une ligne, pour leur prochaine validation) et ne réécrit rien d'autre :
  77-1c, lignes 38-39, 81, 96-101 et 216 (glossaire « aucun `.tex` neuf », données TOML qui nomment `user-manual.tex`) ;
  77-1b, lignes 28 et 165 (la macro `\keshscreenshot` reste dans le préambule du maître ; la dépendance du `Makefile`
  reste compatible avec D9). **Le numéro de garde G28 est celui de la 77-1b** : la 77-0 prend **G29** (M1 ; relevé :
  `grep -n "G29" crates/kesh-api/tests/textes_coherents.rs` et les fiches 77-x ne rendent rien).

## Décisions de la fiche (à confirmer par la validation)

- **D1 — `\input`, pas `\include`.** `\include` force un `\clearpage` avant et après chaque fichier, écrit un `.aux`
  par fichier (que la stabilisation du `Makefile` ne lit pas), ne s'emboîte pas et obéit à `\includeonly` : il change
  la pagination, donc le PDF, ce que la story s'interdit. `\input` insère le texte à l'endroit exact, sans saut de
  page ni `.aux`, et son résultat est celui du fichier d'origine. *Si la validation retient `\include`, la preuve
  d'identité (D4) ne tient plus : le PDF changerait.* Une compilation partielle (`\includeonly`) n'est pas un besoin : la
  mesure de la 77-1a travaille sur le fichier de chapitre seul.
- **D2 — Emplacement et noms : une liste fermée, fixée à la coupe.**
  `docs/manual/fr/chapitres/utilisateur/<nom>.tex` et `docs/manual/fr/chapitres/administration/<nom>.tex`. Les 40 noms
  sont ceux que la validation P1 a obtenus en rejouant la coupe (`split.py`, titre sans accent, minuscules, tout
  non-alphanumérique devenu un tiret, tirets de bout retirés) ; **ils s'inscrivent dans le script de coupe comme liste
  fermée, dans l'ordre du maître**, et non comme un calcul sur le titre. Utilisateur (25) : `bienvenue-dans-kesh`,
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
  l'ordre actuel, chacune précédée de rien d'autre ; **le dernier chapitre finit à la ligne qui précède ce dernier
  `\clearpage`**. Le chemin est relatif à `fr/`, répertoire où xelatex tourne.
- **D4 — Coupe mécanique, par un script versionné** : `scripts/manuel-decoupe.py` (Python, `python3 -I`), **commité**
  (les branches qui modifient encore les monolithes se reportent mécaniquement, D15). Trois modes :
  `couper` (une fois : à la bannière `%%───` qui précède chaque `\section`, avec la liste fermée de D2),
  `assembler` (D7, le même algorithme que `texte_manuel_assemble`, pour les scripts), `recouper` (D15). Chaque fichier se
  termine par exactement le saut de ligne de sa dernière ligne ; aucun octet n'est ajouté ni retiré, aucun espace de fin
  corrigé, aucun commentaire déplacé. La coupe se fait **à deux commits** : le premier (manuel utilisateur), le second
  (manuel d'administration), chacun avec sa preuve, pour que la revue lise le diff de l'un avant l'autre.
- **D5 — La preuve d'identité est un script versionné**, `scripts/manuel-identite.sh <réf-git>`, qui rejoue la
  preuve contre n'importe quel commit de référence (`35f683ce2` pour cette story ; une référence **postérieure** à la
  coupe fonctionne aussi). Il s'écrit **en shell** (`set -uo pipefail`, comme `scripts/synology/recette.sh`), emploie les
  outils déjà requis par les manuels (`xelatex`, `pdftotext`) et `python3 -I` pour l'assemblage. Il exige `xelatex` et
  `pdftotext` et **échoue bruyamment** s'ils manquent (jamais « vert » à vide). **Extraction des deux côtés par
  `git archive <réf> docs/manual | tar -x`** dans un dossier temporaire hors du dépôt, avec `shared/` **et
  `screenshots/`** (24 PNG versionnés : sans eux, `\keshscreenshot` retombe sur `_placeholder` à 0,70 de largeur au lieu
  de 0,85 et les pages bougent, faux rouge) ; la version découpée se compile **elle aussi hors du dépôt** (les
  `fr/*.pdf` y sont versionnés) ; les deux côtés sont assemblés par `manuel-decoupe.py assembler` (une référence
  déjà coupée donne alors la même chose qu'une référence monolithique). Trois contrôles, pour chacun des deux manuels :
  1. **Texte source assemblé** : le maître dont chaque `\input` est remplacé par le contenu du fichier est
     **identique octet pour octet** à la source assemblée de la référence.
  2. **PDF** : les deux sources compilées avec les passes du `Makefile` ; `pdftotext -layout` **aplati**
     (`tr '\n' ' ' | tr -s ' '`) **et** `pdftotext -layout` **brut** : deux diffs **vides** (l'aplati cache les retours à
     la ligne d'une même page). Le nombre de pages est égal.
  3. **Références** : `.toc` identique, et l'ensemble des paires `\newlabel` de `.aux` identique ; **aucune**
     ligne du `.log` final de la version découpée ne correspond à `Rerun to get|Rerun LaTeX|Please rerun|Label\(s\) may
     have changed` (le motif du `Makefile`), à `There were undefined references` ni à `multiply defined`. **Pas de
     « Rerun » seul** : un `.log` propre en porte cinq (bannière et messages d'information de `rerunfilecheck`).
  Codes de sortie : 0 identique, 1 écart (le diff est affiché), 2 emploi ou outil manquant. **Où il tourne** : à la
  main, par le développeur et la revue (journal dans `kesh-gate-logs/e77/77-0/`), et par `manuel-identite.test.sh` ;
  ni `ci.yml` (qui appelle les tests un par un) ni `gate-ci.sh` ne lancent ce test, la CI ne compilant pas de
  LaTeX : **c'est dit, pas supposé** ; la garde permanente est G29 (D6).
- **D6 — Une garde permanente dans `textes_coherents.rs`** (**G29**, numéro libre, M1), indépendante de la référence :
  pour chaque manuel, (a) toutes les lignes `^\input\{chapitres/<manuel>/…\}$` (**regex ancrée** : un `%\input` en
  commentaire compte comme absent) du maître désignent un fichier existant ; (b) chaque fichier de
  `chapitres/<manuel>/` est cité par **un et un seul** `\input` ; (c) chaque fichier de chapitre contient **un seul**
  `\section`, et son nom figure dans la **liste fermée de D2** (le nom ne se déduit pas du titre) ; (d) le maître ne
  contient plus **aucun** `\section` ni `\subsection` ; (e) témoins sur textes fabriqués pour (a) à (d), comme les autres
  gardes du fichier. Un test sans chapitre lu (nombre nul) **échoue** : jamais de vert à vide. **Angle mort assumé** : un
  `\input` imbriqué dans un chapitre n'est pas suivi (cas rare, écrit au test).
- **D7 — Les lecteurs lisent le manuel assemblé.** Une fonction unique, `texte_manuel_assemble(maître: &str) -> String`,
  remplace chaque ligne `\input{chapitres/…}` d'un maître par le contenu du fichier. **Elle vit dans
  `crates/kesh-api/tests/common/manuel.rs`** (déjà inclus par `#[path]` dans `textes_coherents`, `configuration_transmise`
  et `audit_route_registry` ; **`mcp_matrice_manuel` l'inclut à son tour par `#[path]`**), non recopiée. Les quatre
  lecteurs oubliés se câblent : `lire()` de `textes_coherents` (pour tout chemin `docs/manual/fr/*-manual.tex` : **les cent
  sites existants, leurs clés de fichier et leurs listes ne changent pas** ; `manuels_fr()` compte encore trois maîtres
  `.tex`) ; **le `lire()` propre de `configuration_transmise`** (lignes 3177, 3245 et 3502 passent par lui) ; son inventaire
  (ligne 1200) **ajoute** les `.tex` de `chapitres/**` (marche récursive, triée) en gardant le maître ;
  **`audit_route_registry.rs:1344`** ; `mcp_matrice_manuel.rs` ; **`vat_rates.rs`** (lit le texte assemblé et parcourt
  `chapitres/**` **récursivement**, avec un minimum de textes lus de **≥ 43** — 3 maîtres plus 40 chapitres —, non ≥ 3) ;
  **`scripts/synology/recette.sh`** (sa fonction `listing` lit le manuel d'administration assemblé, par
  `manuel-decoupe.py assembler`). Les positifs « lu à vide » existants (`contains("\\begin{document}")`, « Comptes
  analytiques », « Kesh fournit trois plans comptables ») **restent** : ils prouvent que l'assemblage ne perd rien.
- **D8 — `scripts/langage-clair.py`** : la 77-0 n'y change que ce qui casse. L'interface `--label` et `--lignes`
  reste ; **la commande reçoit le fichier de chapitre** (`docs/manual/fr/chapitres/utilisateur/facturation.tex`), et
  `--lignes A-B` compte dans ce fichier. Si le script lit un maître et un `--label` qui ne s'y trouve plus, il
  **échoue avec un message qui nomme le dossier des chapitres** (code 2), au lieu de ne rien mesurer. **Le glossaire**
  (`sec:glossaire-comptable`) se lit dans `chapitres/utilisateur/annexes.tex`, non dans le fichier mesuré : une option
  `--glossaire` dont la valeur par défaut se déduit du dossier du fichier mesuré (`chapitres/utilisateur/annexes.tex` à
  côté), **avec un test** (rouge d'abord : aujourd'hui, `glossaire` sur `facturation.tex --label sec:facturation` sort 1
  avec « étiquette introuvable : sec:glossaire-comptable »). Les trois exemples de la docstring et du guide (§10) passent
  aux fichiers de chapitre. **« Avant »** : `--label sec:facturation` rejoué **sur `35f683ce2`** (et non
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
  trois exemples du §10 ; **`docs/manual/README.md` annonce aussi `scripts/manuel-decoupe.py` et la procédure de D15** ; `docs/manual/shared/gabarit-section.tex` : une ligne de commentaire disant que la
  section, dans un manuel, est le contenu d'un fichier de chapitre. Aucune autre phrase du guide ne change.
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
- **D14 — Ordre dans l'epic.** La 77-0 passe **avant** toute autre story de l'epic qui touche le manuel (77-1b,
  77-1c, 77-2 et suivantes). Elle est la seule story de l'epic qui déplace du texte ; les suivantes le réécrivent sur place.
- **D15 — Les branches qui modifient encore les monolithes.** Relevé de la validation P1 : `story/70-1c-droits-prix-serveur`
  (+19 lignes dans `user-manual.tex`, et `admin-manual.tex`), `epic/70`, `story/70-1` ; peut-être aussi `epic/67`,
  `epic/78`, `story/76-5` (le squash rend `main...b` peu fiable : **à vérifier à l'étape 0**, branche par branche, par
  `git diff $(git merge-base origin/main b) b -- docs/manual/fr/*-manual.tex`). Après la coupe, chacune entre en conflit
  sur le maître. **Procédure de report, par la branche qui reporte** : (1) `manuel-decoupe.py assembler` sur le
  `main` coupé donne le monolithe de `main` ; (2) fusion à trois voies `git merge-file -p <monolithe de main>
  <monolithe au merge-base> <monolithe de la branche>` (ces deux derniers sont des fichiers d'avant la coupe) ;
  (3) `manuel-decoupe.py recouper` redistribue le résultat dans les chapitres (liste fermée de D2 ; un `\section` nouveau
  exige un nom ajouté) ; (4) `scripts/manuel-identite.sh` n'est pas applicable à la tête obtenue (la référence a changé) :
  on contrôle à la place le texte assemblé (D5, contrôle 1) contre le résultat de (2). Le garde-fou contre un texte
  remis dans le maître est G29 (d). Le script de coupe étant versionné (D4), le report est mécanique ; un conflit de
  texte du `merge-file` se résout à la main, comme toujours.
- **D16 — Annonce.** À l'entrée de la 77-0 dans `main`, message de synchronisation « [Kesh synchro] Epic 77 : fusion »
  (forme fixe de CLAUDE.md : fichiers et modules = `docs/manual/fr/*-manual.tex` coupés en 40 chapitres,
  `scripts/manuel-decoupe.py`, `manuel-identite.sh`, G29, les lecteurs de D7 ; migrations : aucune ; dépendances :
  chaque epic qui touche le manuel, 67, 70, 74, 79 et la voie de Beat, reporte par D15). **L'orchestrateur envoie ce
  message ; il n'annonce pas l'ordre d'entrée tant que Q1 n'est pas tranchée.**

## Acceptance Criteria

1. Le manuel utilisateur compte **25 fichiers** dans `docs/manual/fr/chapitres/utilisateur/` et le manuel
   d'administration **15** dans `…/administration/`, nommés selon D2 ; `user-manual.tex` et `admin-manual.tex` ne
   contiennent plus ni `\section` ni `\subsection`, et une ligne `\input` par chapitre, dans l'ordre d'origine.
2. `scripts/manuel-identite.sh 35f683ce2` sort **0** pour les deux manuels : source assemblée identique octet pour
   octet ; `pdftotext -layout` aplati **et brut** sans écart ; même nombre de pages ; `.toc` et `\newlabel` identiques ;
   aucun motif du contrôle 3 de D5 au `.log` final. Le journal est dans
   `kesh-gate-logs/e77/77-0/`, hors du dépôt, et sa ligne de verdict est citée au Dev Agent Record.
3. **Mutation 1 (mot changé)** : changer un mot dans un fichier de chapitre fait sortir le script en **1**, avec le diff
   du texte assemblé et du texte du PDF ; le fichier restauré, il resort en 0 (*toucher le fichier après la
   restauration*, la mutation ne doit pas laisser un binaire périmé : ici, un PDF recompilé).
4. **Mutation 2 (`\input` retiré)** : retirer une ligne `\input` du maître fait rougir le contrôle 1 du script
   **et** la garde G29 (b) ; **mutation 3 (chapitre renommé)** : un fichier dont le nom n'est plus dans la liste fermée
   de D2 fait rougir G29 (c) ; **mutation 4** : un `\section` remis dans un maître fait rougir G29 (d) ; **mutation 5
   (lecture à vide)** : un lecteur de D7 remis à la lecture du seul maître (par exemple `vat_rates.rs` avec son
   `lus >= 3`) fait rougir son test de non-vacuité. Chaque mutation est restaurée et le gate repasse au vert.
5. Les gardes de `textes_coherents.rs` qui lisent les manuels (G2, G4-bis, G4-ter, G12, G18, G18-bis, G19, G20,
   G22, G23, G25, G26, G27 et celles que l'étape 0 relève au-delà de cette liste) sont **vertes sans changement de
   leur logique** ; `mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry`
   (`le_manuel_dit_le_compte_du_registre`) et le test de `vat_rates.rs` (minimum de textes lus ≥ 43) aussi ;
   `scripts/synology/recette.sh` lit le manuel assemblé. Une garde qui n'aurait lu qu'un maître et
   passe à vide est un défaut : les positifs de D7 le prouvent. **Preuve de non-vacuité** : le nombre d'**octets**
   (`.len()`) du texte rendu par `lire("docs/manual/fr/user-manual.tex")` est égal à la taille du `.tex` de la référence
   (`git show … | wc -c`).
6. `scripts/langage-clair.py mesure|glossaire|structure` sur `chapitres/utilisateur/facturation.tex --label
   sec:facturation` rend **les mêmes chiffres, numéros de ligne exclus**, que `--label sec:facturation` rejoué sur `35f683ce2` (D8) ;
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
    qui touche du code exécutable, **l'accord du Project Lead reste à obtenir**. **Le story file n'affirme que ce qui a tourné.**
11. Aucun PDF n'est commité (`git diff --stat origin/epic/… | grep -c pdf` vaut 0).

## Tasks / Subtasks

- [ ] **Tâche 0 — Relevé** (AC : 9)
  - [ ] Refaire les deux `grep` de « Contexte relevé » ; ajouter tout lecteur trouvé à la liste de D7 ;
        **relever les branches vivantes qui touchent les monolithes** (D15).
  - [ ] `scripts/synology/recette.sh` : correction obligatoire (D7), non un choix.
  - [ ] Helper de D7 : `crates/kesh-api/tests/common/manuel.rs` (relevé fait, à confirmer).
  - [ ] Mesurer la **référence** : compiler `35f683ce2` (les deux manuels, extraits par `git archive`, `screenshots/` compris)
        et conserver `pdftotext` aplati et brut, `.toc`, `\newlabel`, nombre de pages, ainsi que `langage-clair.py
        --label sec:facturation`, dans `kesh-gate-logs/e77/77-0/avant/`.
- [ ] **Tâche 1 — Le script de preuve d'abord, rouge** (AC : 2, 3)
  - [ ] Écrire `scripts/manuel-identite.sh` (D5) et un test `scripts/tests/manuel-identite.test.sh` sur un dépôt
        fabriqué minuscule (un maître, deux chapitres) : vert quand identique, **rouge** quand un mot change, quand un
        `\input` manque, quand `xelatex` est absent (code 2).
  - [ ] Le lancer sur le dépôt non coupé sort 0 : ce n'est **pas** un témoin de non-vacuité (vrai par construction) ;
        **la non-vacuité vient de la mutation 1** (AC 3).
  - [ ] Écrire `scripts/manuel-decoupe.py` (D4) et son test (coupe puis assemblage = identité, sur le dépôt fabriqué).
- [ ] **Tâche 2 — Gardes et lecteurs, rouges avant la coupe** (AC : 4, 5)
  - [ ] `texte_manuel_assemble` (dans `common/manuel.rs`) et son câblage dans les quatre lecteurs de D7 (`lire()` des deux
        binaires, `audit_route_registry`, `mcp_matrice_manuel`, `vat_rates.rs`), `recette.sh` et `langage-clair.py` ;
        témoins sur textes fabriqués (un `\input` ; deux ; un `\input` d'un fichier absent qui **panique**).
  - [ ] Garde G29 (D6) et son entrée dans le tableau des gardes en tête du fichier ; elle est rouge tant que les
        chapitres n'existent pas, ou vide si l'on exclut le cas sans chapitre (décision au développement, dite).
- [ ] **Tâche 3 — Coupe du manuel utilisateur** (AC : 1, 2)
  - [ ] Script de coupe jetable (D4) ; 25 fichiers ; un commit.
  - [ ] `scripts/manuel-identite.sh 35f683ce2` : verdict au Dev Agent Record ; gardes vertes.
- [ ] **Tâche 4 — Coupe du manuel d'administration** (AC : 1, 2)
  - [ ] Idem, 15 fichiers ; un commit ; `scripts/synology/recette.sh` rejoué (D7).
- [ ] **Tâche 5 — Outillage et documentation** (AC : 6, 7, 8)
  - [ ] Rédiger la procédure de D15 dans `docs/manual/README.md` ; préparer le message de D16.
  - [ ] `Makefile` (D9), `scripts/langage-clair.py` (D8), README du manuel, guide de rédaction, gabarit (D10).
- [ ] **Tâche 6 — Mutations** (AC : 3, 4)
  - [ ] Les cinq mutations (la cinquième : lecture à vide d'un lecteur), chacune restaurée ; *toucher le fichier* après chaque restauration.
- [ ] **Tâche 7 — Manuel : aucune règle visible ne change** (D12)
  - [ ] Écrire au Dev Agent Record : « aucune règle visible ne change ; la preuve est AC 2 ». Pas de ligne `% R###`
        à ajouter ni à retirer : `grep -c '^%.*% R[0-9]'` identique avant et après sur les deux manuels.
- [ ] **Tâche 8 — Gate** (AC : 10, 11)
  - [ ] Gate ciblé entre deux passes (AC 10 : quatre binaires `kesh-api` et lib `kesh-db`) ; `scripts/gate-ci.sh` au dernier commit de code, après remise à zéro de la base
        (CLAUDE.md § *Base de gate*) ; tout lourd par `station-place nice -n 19 scripts/mem-guard.sh …`.

## Dev Notes

- **Ce que la coupe ne doit pas casser** : les étiquettes `\label{sec:…}` (d'autres sections les citent par `\ref`) ;
  les blocs `% exemple-presentation` de G27 (ils vivent dans un chapitre : l'assemblage les retrouve) ; les
  marqueurs `% R###`, `% report epic 75`, `% report main` (commentaires de report, lus par des gardes) ; les
  fins de ligne et l'espace final de chaque ligne (la preuve est octet par octet).
- **`\input` et la fin de fichier** : la dernière ligne d'un fichier de chapitre garde son saut de ligne. Si un chapitre
  se terminait sans saut de ligne dans l'original (cas du dernier avant `\clearpage`), la coupe le reproduit, et la
  preuve octet par octet le dira.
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
  Axes obligatoires : identité (D5 rejoué), lecteurs (inventaire des sites non résolus), gardes (G29 et mutations),
  documentation (D10), absence de PDF commité, branches vivantes et procédure de report (D15).

### References

- [Source : `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` § *Livraison au fil des releases*,
  § *Contrôle commun à toutes les stories*]
- [Source : `docs/manual/Makefile`, règle `%.pdf` et boucle de stabilisation]
- [Source : `crates/kesh-api/tests/textes_coherents.rs`, `lire` (l. 51) et `manuels_fr` (l. 58)]
- [Source : `docs/manual/guide-de-redaction.md` §§ 5 et 10]
- [Source : décision du Project Lead du 2026-12-03 (story 77-0), rapportée par l'orchestrateur]

## Questions pour le Project Lead

**Q1 — Ordre d'entrée dans `main`.** Les branches `epic/70` (dont `story/70-1c-droits-prix-serveur`), `story/70-1` et peut-être
`epic/67`, `epic/78`, `story/76-5` modifient encore les monolithes. **Recommandation de l'orchestrateur : la 77-0 entre la
première dans la branche de la prochaine release ; chaque autre epic (70, 67, 74, 79) y reporte ensuite ses changements
de manuel par la procédure de D15.** La fiche est écrite **sous réserve** de cette décision, qui revient au Project Lead ;
l'orchestrateur ne l'annonce pas avant qu'elle soit prise (D16). D1 (`\input`) et D2 (emplacement et noms) restent des
choix de la fiche.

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

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
