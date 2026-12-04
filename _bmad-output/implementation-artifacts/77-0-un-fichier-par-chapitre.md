# Story 77-0 : Un fichier `.tex` par chapitre, pour le manuel utilisateur puis le manuel d'administration (#1507)

Status: drafted

*Fiche rédigée le 2026-12-04 (Sonnet 5.5), selon `bmad-create-story`, sur décision du Project Lead du 2026-12-03 :
découper le manuel utilisateur, puis le manuel d'administration, en un fichier `.tex` par chapitre, **juste après la
release v0.23.1 et avant que d'autres stories touchent le manuel**. Epic 77, grand epic par dérogation
(`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`). Base : `epic/77-documentation-langage-clair`
reprise sur `main` à `35f683ce2` (v0.23.1) ; aucun fichier de `docs/`, `crates/` ou `scripts/` ne diffère de `main`.
Branche de développement : `story/77-0-un-fichier-par-chapitre`, partie de l'epic.
**Aucune migration, aucun code de production, aucun changement d'API. Aucun mot du manuel ne change.** Aucune
compilation ni aucun gate lancé pour écrire la fiche.*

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
- Les lecteurs des `.tex` (inventaire par `grep -rnE "user-manual|admin-manual|manual/fr"`, hors `_bmad-output/`) :
  - `crates/kesh-api/tests/textes_coherents.rs` : `lire()` (ligne 51) lit un fichier brut ; `manuels_fr()` (ligne 58)
    lit les trois sources et **compte les `.tex` de `docs/manual/fr`** (garde « un `.tex` n'est pas gardé ») ;
    une centaine de sites passent le nom du manuel à `lire()`, aux listes `G25_DOCUMENTS` (ligne 2783),
    `MULTI_SOCIETE_ASSUME` et à la table des exceptions (`fichier: "docs/manual/fr/admin-manual.tex"`, lignes 2818 à
    2895) : ces **noms de fichier restent des clés** ; seul le texte lu change ;
  - `crates/kesh-api/tests/configuration_transmise.rs` (ligne 1200) : liste les `.tex` de `docs/manual/fr` par
    `read_dir`, **non récursif** ;
  - `crates/kesh-api/tests/mcp_matrice_manuel.rs` (ligne 123) : lit `admin-manual.tex` pour la matrice du serveur MCP ;
  - `scripts/langage-clair.py` : lit un `.tex` par son chemin (`--label`, `--lignes A-B`) ; sa docstring et le guide
    de rédaction (§10) donnent `user-manual.tex` en exemple ;
  - `scripts/synology/recette.sh` (ligne 31, `MANUEL=…/admin-manual.tex`) : à lire à l'étape 0, il extrait du manuel
    d'administration ;
  - `scripts/tests/ci-seuls-artefacts.test.sh` (ligne 118) : ne cite qu'un chemin fictif `docs/manual/fr/x.tex`,
    **sans lecture** : rien à changer ;
  - `docs/manual/Makefile`, `docs/manual/README.md`, `docs/manual/guide-de-redaction.md`,
    `docs/manual/shared/gabarit-section.tex`, `README.md` (liens vers les PDF, inchangés).
  L'étape 0 refait ce `grep` **et** un second, plus large (`grep -rn "\.tex"` hors `target/`, `node_modules/` et
  `_bmad-output/`) : un lecteur oublié se voit à la première lecture à vide.
- **Les fiches 77-1b et 77-1c** (statut `drafted`) décrivent un chemin `user-manual.tex` et un glossaire « sans
  fichier `.tex` neuf, donc aucune garde de `manuels_fr()` à changer » ; la 77-0 rend cette phrase fausse. **Leurs
  validations relisent cette fiche** : la 77-1c lit désormais les fichiers de chapitre (D3 ci-dessous) ; la 77-1b
  place ses captures dans la partie (b) du chapitre, qui est dans son fichier. Cette story ne modifie pas ces fiches.

## Décisions de la fiche (à confirmer par la validation)

- **D1 — `\input`, pas `\include`.** `\include` force un `\clearpage` avant et après chaque fichier, écrit un `.aux`
  par fichier (que la stabilisation du `Makefile` ne lit pas), ne s'emboîte pas et obéit à `\includeonly` : il change
  la pagination, donc le PDF, ce que la story s'interdit. `\input` insère le texte à l'endroit exact, sans saut de
  page ni `.aux`, et son résultat est celui du fichier d'origine. *Si la validation retient `\include`, la preuve
  d'identité (D4) ne tient plus : le PDF changerait.* Une compilation partielle (`\includeonly`) n'est pas un besoin : la
  mesure de la 77-1a travaille sur le fichier de chapitre seul.
- **D2 — Emplacement et noms.** `docs/manual/fr/chapitres/utilisateur/<nom>.tex` et
  `docs/manual/fr/chapitres/administration/<nom>.tex`. `<nom>` est le titre du chapitre sans accent, en minuscules, mots
  joints par des tirets (`facturation.tex`, `sauvegarde-et-restauration.tex`, `l-agent-ia-et-le-serveur-mcp.tex`).
  **Pas de préfixe numérique** : l'ordre est celui des `\input` du fichier maître, et renuméroter à chaque chapitre
  inséré ferait renommer des fichiers dont la revue suit l'historique. Deux dossiers, car « Annexes » existe dans les deux
  manuels. Une garde (D6) impose que le nom corresponde au slug du `\section` qu'il porte.
- **D3 — Le fichier maître** (`user-manual.tex`, `admin-manual.tex`) garde le préambule, la page de garde, la table des
  matières, `\clearpage`, `\end{document}`, et **une ligne `\input{chapitres/<manuel>/<nom>}` par chapitre**, dans
  l'ordre actuel, chacune précédée de rien d'autre. Le chemin est relatif à `fr/`, répertoire où xelatex tourne.
- **D4 — Coupe mécanique.** Un script jetable, **non commité** (Python, lancé par `python3 -I`, dans
  `kesh-gate-logs/e77/77-0/`), coupe à la bannière `%%───` qui précède chaque `\section` ; chaque fichier se termine
  par exactement le saut de ligne de sa dernière ligne ; aucun octet n'est ajouté ni retiré, aucun espace de fin
  corrigé, aucun commentaire déplacé. La coupe se fait **à deux commits** : le premier (manuel utilisateur), le second
  (manuel d'administration), chacun avec sa preuve, pour que la revue lise le diff de l'un avant l'autre.
- **D5 — La preuve d'identité est un script versionné**, `scripts/manuel-identite.sh <réf-git>`, qui rejoue la
  preuve contre n'importe quel commit de référence (`35f683ce2` pour cette story, la tête de `main` plus tard). Il
  s'écrit **en shell** (`set -uo pipefail`, comme `scripts/synology/recette.sh`), emploie les outils déjà requis
  par les manuels (`xelatex`, `pdftotext`) et `python3 -I` pour l'assemblage. Il exige `xelatex` et `pdftotext` et
  **échoue bruyamment** s'ils manquent (jamais « vert » à vide). Trois contrôles, pour chacun des deux manuels :
  1. **Texte source assemblé** : le fichier maître dont chaque `\input` est remplacé par le contenu du fichier est
     **identique octet pour octet** au `.tex` de la référence (`git show <réf>:docs/manual/fr/<manuel>.tex`).
  2. **PDF** : les deux sources compilées (la référence dans un répertoire temporaire hors du dépôt, avec `shared/`
     copié à côté, les passes du `Makefile`), puis `pdftotext -layout` **aplati** (`tr '\n' ' ' | tr -s ' '`) : diff
     **vide**. Le nombre de pages est égal.
  3. **Références** : `.toc` identique, et l'ensemble des paires `\newlabel` de `.aux` identique ; **aucune**
     ligne « undefined », « multiply defined » ni « Rerun » dans le `.log` final de la version découpée.
  Codes de sortie : 0 identique, 1 écart (le diff est affiché), 2 emploi ou outil manquant.
- **D6 — Une garde permanente dans `textes_coherents.rs`** (G28), indépendante de la référence : pour chaque manuel,
  (a) toutes les lignes `\input` du maître désignent un fichier existant ; (b) chaque fichier de
  `chapitres/<manuel>/` est cité par **un et un seul** `\input` ; (c) chaque fichier de chapitre contient **un seul**
  `\section` et son nom est le slug de son titre ; (d) le maître ne contient plus **aucun** `\section` ni `\subsection`
  (le texte n'est pas revenu dans le maître) ; (e) témoins sur textes fabriqués pour (a) à (d), comme les autres
  gardes du fichier. Un test sans chapitre lu (nombre nul) **échoue** : jamais de vert à vide.
- **D7 — Les lecteurs lisent le manuel assemblé.** Une fonction unique, `texte_manuel_assemble(maître: &str) -> String`,
  remplace chaque ligne `\input{chapitres/…}` d'un maître par le contenu du fichier. Elle vit dans un module de test
  commun (`crates/kesh-api/tests/commun/…`, ou le module déjà partagé par ces binaires : **à relever à l'étape 0**,
  `kesh-api` n'a pas de crate de test commun si le relevé ne le trouve pas : dans ce cas le helper est dupliqué par
  `#[path]`, pas recopié). `lire()` l'appelle pour tout chemin `docs/manual/fr/*-manual.tex` : **les cent sites existants
  de `textes_coherents.rs` ne changent donc pas, ni leurs clés de fichier, ni leurs listes** ; `manuels_fr()` compte
  encore trois maîtres `.tex` (la garde « un `.tex` n'est pas gardé » ne lit que le niveau de `docs/manual/fr`, inchangée) ;
  `mcp_matrice_manuel.rs` lit le manuel d'administration par la même fonction ; `configuration_transmise.rs`, qui
  liste les `.tex` de `docs/manual/fr` pour un inventaire de textes, **ajoute** ceux de `chapitres/**` (marche récursive,
  trié) en gardant le maître. Les positifs « lu à vide » existants (`contains("\\begin{document}")`, « Comptes
  analytiques », « Kesh fournit trois plans comptables ») **restent** : ils prouvent que l'assemblage ne perd rien.
- **D8 — `scripts/langage-clair.py`** : la 77-0 n'y change que ce qui casse. L'interface `--label` et `--lignes`
  reste ; **la commande reçoit le fichier de chapitre** (`docs/manual/fr/chapitres/utilisateur/facturation.tex`), et
  `--lignes A-B` compte dans ce fichier. Si le script lit un maître et un `--label` qui ne s'y trouve plus, il
  **échoue avec un message qui nomme le dossier des chapitres** (code 2), au lieu de ne rien mesurer. Les trois
  exemples de la docstring et du guide (§10) passent aux fichiers de chapitre. Le glossaire est dans
  `chapitres/utilisateur/annexes.tex`. La mesure « avant » de la 77-1a (`--lignes 1722-2351`) se retrouve par
  `--label sec:facturation` sur le nouveau fichier : **mêmes chiffres**, relevé de preuve au Dev Agent Record.
- **D9 — `Makefile`.** Les deux PDF dépendent de leurs chapitres :
  `fr/user-manual.pdf: $(wildcard fr/chapitres/utilisateur/*.tex)` et son pendant `administration`. Le `%.pdf` générique
  garde ses prérequis. Un chapitre modifié reconstruit le PDF (preuve : `make -n user` après `touch` d'un chapitre
  annonce la reconstruction ; après un `touch` du seul PDF, rien). La stabilisation continue de ne lire que
  `.aux`, `.toc`, `.out` : `\input` n'en crée pas d'autres. `make clean` n'a rien à supprimer de plus.
- **D10 — Documentation.** `docs/manual/README.md` (l'arborescence : les deux dossiers `chapitres/`, une phrase sur
  l'ordre dans le maître) ; `docs/manual/guide-de-redaction.md` : **une phrase** sous le point sur le gabarit et dans
  §10 (« un chapitre vit dans `docs/manual/fr/chapitres/<manuel>/<nom>.tex` ; la mesure lui prend ce fichier »), et les
  trois exemples du §10 ; `docs/manual/shared/gabarit-section.tex` : une ligne de commentaire disant que la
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

## Acceptance Criteria

1. Le manuel utilisateur compte **25 fichiers** dans `docs/manual/fr/chapitres/utilisateur/` et le manuel
   d'administration **15** dans `…/administration/`, nommés selon D2 ; `user-manual.tex` et `admin-manual.tex` ne
   contiennent plus ni `\section` ni `\subsection`, et une ligne `\input` par chapitre, dans l'ordre d'origine.
2. `scripts/manuel-identite.sh 35f683ce2` sort **0** pour les deux manuels : source assemblée identique octet pour
   octet ; `pdftotext` aplati sans écart ; même nombre de pages ; `.toc` et `\newlabel` identiques ; aucun
   « undefined », « multiply defined » ni « Rerun » au `.log` final. Le journal est dans
   `kesh-gate-logs/e77/77-0/`, hors du dépôt, et sa ligne de verdict est citée au Dev Agent Record.
3. **Mutation 1 (mot changé)** : changer un mot dans un fichier de chapitre fait sortir le script en **1**, avec le diff
   du texte assemblé et du texte du PDF ; le fichier restauré, il resort en 0 (*toucher le fichier après la
   restauration*, la mutation ne doit pas laisser un binaire périmé : ici, un PDF recompilé).
4. **Mutation 2 (`\input` retiré)** : retirer une ligne `\input` du maître fait rougir le contrôle 1 du script
   **et** la garde G28 (b) ; **mutation 3 (chapitre renommé)** : un fichier dont le nom n'est plus le slug de son
   `\section` fait rougir G28 (c) ; **mutation 4** : un `\section` remis dans un maître fait rougir G28 (d).
   Chaque mutation est restaurée et le gate repasse au vert.
5. Les gardes de `textes_coherents.rs` qui lisent les manuels (G2, G4-bis, G4-ter, G12, G18, G18-bis, G19, G20,
   G22, G23, G25, G26, G27 et celles que l'étape 0 relève au-delà de cette liste) sont **vertes sans changement de
   leur logique** ; `mcp_matrice_manuel` et `configuration_transmise` aussi. Une garde qui n'aurait lu qu'un maître et
   passe à vide est un défaut : les positifs de D7 le prouvent. **Preuve de non-vacuité** : le nombre de caractères
   lus par `lire("docs/manual/fr/user-manual.tex")` est égal à la taille du `.tex` de la référence (`git show … | wc -c`).
6. `scripts/langage-clair.py mesure|glossaire|structure` sur `chapitres/utilisateur/facturation.tex --label
   sec:facturation` rend **les mêmes chiffres** que sur le chapitre pilote avant la coupe (relevé de la 77-1a au
   Dev Agent Record, ou rejoué sur la référence) ; sur un maître sans chapitre, il sort en 2 avec le message de D8.
7. `make -n user` et `make -n admin` annoncent la reconstruction après un `touch` d'un chapitre (D9) ; `make fr`
   produit les trois PDF, **non commités**.
8. `docs/manual/README.md`, le guide de rédaction (§10 et la phrase de D10) et le commentaire du gabarit disent où
   vivent les chapitres ; `grep -rn "user-manual.tex --\|user-manual.tex --label" docs scripts` ne trouve plus de
   mesure donnée sur le maître.
9. **Propagation** (§ *Propagation post-patch* de CLAUDE.md) : le `grep` du symptôme (un chemin de manuel lu comme un
   seul fichier) est refait sur tout le dépôt hors `_bmad-output/`, et **chaque site** est résolu ou nommé comme
   angle mort assumé ; les occurrences de `_bmad-output/` (fiches et rétrospectives passées) ne se corrigent pas :
   ce sont des archives.
10. Le gate complet `kesh-api` est vert (le binaire `textes_coherents`, `configuration_transmise`, `mcp_matrice_manuel`,
    puis `scripts/gate-ci.sh` ; pas d'E2E ni de frontend : aucun code de l'application, accord à confirmer par
    le Project Lead comme pour la 77-1a). **Le story file n'affirme que ce qui a tourné.**
11. Aucun PDF n'est commité (`git diff --stat origin/epic/… | grep -c pdf` vaut 0).

## Tasks / Subtasks

- [ ] **Tâche 0 — Relevé** (AC : 9)
  - [ ] Refaire les deux `grep` de « Contexte relevé » ; ajouter tout lecteur trouvé à la liste de D7.
  - [ ] Lire `scripts/synology/recette.sh` (extraction du manuel d'administration) et décider : lire le maître
        assemblé par la même fonction, ou nommer un angle mort.
  - [ ] Relever, dans `crates/kesh-api/tests/`, où placer le helper de D7 (module commun déjà présent ou `#[path]`).
  - [ ] Mesurer la **référence** : compiler `35f683ce2` (les deux manuels) et conserver `pdftotext` aplati, `.toc`,
        `\newlabel`, nombre de pages, dans `kesh-gate-logs/e77/77-0/avant/`.
- [ ] **Tâche 1 — Le script de preuve d'abord, rouge** (AC : 2, 3)
  - [ ] Écrire `scripts/manuel-identite.sh` (D5) et un test `scripts/tests/manuel-identite.test.sh` sur un dépôt
        fabriqué minuscule (un maître, deux chapitres) : vert quand identique, **rouge** quand un mot change, quand un
        `\input` manque, quand `xelatex` est absent (code 2).
  - [ ] Le lancer sur le dépôt non coupé : il sort 0 (le maître sans `\input` est son propre assemblage) — **témoin de
        non-vacuité**.
- [ ] **Tâche 2 — Gardes et lecteurs, rouges avant la coupe** (AC : 4, 5)
  - [ ] `texte_manuel_assemble` et son câblage dans `lire()`, `mcp_matrice_manuel`, `configuration_transmise` (D7) ;
        témoins sur textes fabriqués (un `\input` ; deux ; un `\input` d'un fichier absent qui **panique**).
  - [ ] Garde G28 (D6) et son entrée dans le tableau des gardes en tête du fichier ; elle est rouge tant que les
        chapitres n'existent pas, ou vide si l'on exclut le cas sans chapitre (décision au développement, dite).
- [ ] **Tâche 3 — Coupe du manuel utilisateur** (AC : 1, 2)
  - [ ] Script de coupe jetable (D4) ; 25 fichiers ; un commit.
  - [ ] `scripts/manuel-identite.sh 35f683ce2` : verdict au Dev Agent Record ; gardes vertes.
- [ ] **Tâche 4 — Coupe du manuel d'administration** (AC : 1, 2)
  - [ ] Idem, 15 fichiers ; un commit ; `scripts/synology/recette.sh` rejoué si l'étape 0 l'a touché.
- [ ] **Tâche 5 — Outillage et documentation** (AC : 6, 7, 8)
  - [ ] `Makefile` (D9), `scripts/langage-clair.py` (D8), README du manuel, guide de rédaction, gabarit (D10).
- [ ] **Tâche 6 — Mutations** (AC : 3, 4)
  - [ ] Les quatre mutations, chacune restaurée ; *toucher le fichier* après chaque restauration.
- [ ] **Tâche 7 — Manuel : aucune règle visible ne change** (D12)
  - [ ] Écrire au Dev Agent Record : « aucune règle visible ne change ; la preuve est AC 2 ». Pas de ligne `% R###`
        à ajouter ni à retirer : `grep -c '^%.*% R[0-9]'` identique avant et après sur les deux manuels.
- [ ] **Tâche 8 — Gate** (AC : 10, 11)
  - [ ] Gate ciblé entre deux passes ; `scripts/gate-ci.sh` au dernier commit de code, après remise à zéro de la base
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
  manuel, y compris par `format!` ou concaténation de chemin, que le `grep` des noms littéraux ne voit pas.

### Project Structure Notes

- Aucun module de production touché : `docs/manual/`, `scripts/`, `crates/kesh-api/tests/` seulement. Modules
  (au sens de CLAUDE.md : un crate dont le **code de production** change) : **zéro**.
- Passe de validation : le prompt nomme le manuel (CLAUDE.md § *Le prompt d'une passe doit NOMMER le manuel*) :
  ici, l'axe est « le PDF et le texte assemblé sont identiques », contrôlé par la passe elle-même en rejouant D5.
  Axes obligatoires : identité (D5 rejoué), lecteurs (inventaire des sites non résolus), gardes (G28 et mutations),
  documentation (D10), absence de PDF commité.

### References

- [Source : `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` § *Livraison au fil des releases*,
  § *Contrôle commun à toutes les stories*]
- [Source : `docs/manual/Makefile`, règle `%.pdf` et boucle de stabilisation]
- [Source : `crates/kesh-api/tests/textes_coherents.rs`, `lire` (l. 51) et `manuels_fr` (l. 58)]
- [Source : `docs/manual/guide-de-redaction.md` §§ 5 et 10]
- [Source : décision du Project Lead du 2026-12-03 (story 77-0), rapportée par l'orchestrateur]

## Questions pour le Project Lead

Aucune : D1 (`\input`) et D2 (emplacement et noms) sont des choix de la fiche, à confirmer par la validation.

## Notes de version

Aucune (D13).

## Change Log

- 2026-12-04 : fiche rédigée (Sonnet 5.5). Validation à lancer (P1 Opus, modèles alternés ; le prompt nomme le manuel).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
