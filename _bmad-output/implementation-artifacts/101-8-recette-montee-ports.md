# Story 101-8 : Le test de la recette de montée réserve ses ports — deux exécutions simultanées ne se gênent plus (#1499)

Status: ready-for-dev

*Fiche rédigée le 2026-12-10 (`bmad-create-story`), worktree `/home/gcorbaz/devel/kesh-101-8`, branche `story/101-8-recette-montee-ports`, partie de `origin/epic/101-corrections-0270` (`4c0c4ecb7`). Issue **#1499** (P3, `technical-debt`, milestone v0.27.0). **Décision de Guy du 2026-12-10** : #1499 a sa story dédiée. Validation à suivre, par l'orchestrateur. Tout le code cité est lu à `4c0c4ecb7` ; le développement relit chaque `chemin:ligne` à sa propre base.*

## Story

En tant que mainteneur qui lance plusieurs copies du test de la recette de montée (campagne de mutations, lancement hors verrou à côté d'un gate),
je veux que chaque copie réserve ses deux ports avant de s'en servir,
afin qu'aucune copie ne voie le port de l'autre et ne s'arrête sur un faux rouge.

## Contexte : ce que le code fait aujourd'hui

1. **Le choix des ports** — `scripts/tests/recette-montee.test.sh:400-410` : `ports_a_l_ecoute` (`:402`) lit `ss -ltn` ; `port_libre` (`:403-408`) avance de 2 tant que le port est à l'écoute ; `PA=$(port_libre 23310)` (`:409`) et `PB=$(port_libre 23410)` (`:410`). « Libre » veut dire « personne n'écoute à l'instant » : **rien ne réserve** le port. Deux copies lancées ensemble lisent `ss` avant que l'une n'écoute et prennent les mêmes `PA` et `PB`.
2. **Où la collision éclate** — le crochet de la phase 2 écoute réellement sur `PORT_BASE + 1` pendant 30 s (`:911-915`) ; le script sous test refuse un port déjà à l'écoute (`scripts/recette-montee.sh:153-157`, `refus "port $p déjà pris"`) et relève à la fin un port de la recette resté à l'écoute (`:308-310`). Une copie voit donc le port de l'autre.
3. **Le symptôme « arrêt sans résumé » est déjà traité** : #1547 est fermée ; `fin_du_test` (`:21-37`, la fonction à `:25`) compte un arrêt avant le résumé comme un échec et nomme la dernière ligne de la sortie. **Cette story ne touche pas à ce mécanisme**, mais le remède ci-dessous n'y ajoute rien : le `trap … EXIT` est **déjà posé** (`:37`) et rend `rm -rf "$WORK"` (`:34`) ; il reste tel quel, le noyau relâchant les verrous à la sortie du processus, sur tous les chemins.
4. **Les autres ressources partagées** : la racine jetable est unique (`mktemp -d /tmp/recette-montee-test.XXXXXX`, `:19`) ; `ecouter` (`:497-509`) laisse le système choisir son port (`bind(("127.0.0.1",0))`) ; les ports 23310 / 23410 n'apparaissent nulle part ailleurs dans `scripts/tests` ni `crates/*/tests/*` (à regreper à la base du développement). Ensemble clos : **les ports seuls**.
5. **L'enveloppe** — `crates/kesh-db/tests/recette_montee_script.rs` lance le test sous `timeout -k 10 600` et exige « aucune assertion en échec ». Le test dure 337 à 389 s (`docs/testing.md`, mesures du 2026-11-24, à relire). Une copie qui **attendrait** l'autre dépasserait les 600 s : un verrou global bloquant est exclu.
6. **Où la collision se produit** : pas entre deux gates (sérialisés par `.gate.lock`, `docs/agents-orchestration.md` § 5.1) mais dans une **campagne de mutations** qui lance plusieurs copies, et dans tout lancement hors verrou.

## Conception retenue (reprise de `49-5-lot-c-reporte-1499.md`, lu sur `22b24fd55`)

Source : `git show 22b24fd55:_bmad-output/implementation-artifacts/49-5-lot-c-reporte-1499.md` (D-C1 à D-C4, AC-C1 à AC-C4, V3-1 à V3-4). Ce qu'elle prescrit, et ce qui change ici :

- **D1 — Réserver le port par un verrou `flock` pris dans le shell principal.** `port_libre` ne s'appelle plus en substitution de commande (un descripteur ouvert dans `$(…)` se ferme à la sortie du sous-shell, le verrou tombe avant l'usage). Appel direct, résultat dans une variable globale : `port_libre 23310; PA=$PORT_RESERVE`, puis `port_libre 23410 2; PB=$PORT_RESERVE` (largeur 2 : `PB` et `PB + 1`, que le crochet de `:911` fait écouter). Descripteurs gardés dans un tableau global (`VERROUS_PORTS+=("$fd")`), jamais fermés avant la fin du processus.
- **D1b — Seul `p` se verrouille ; `p + 1` ne se contrôle qu'à `ss`** (variante simple, décidée à la validation P1, V1-2). `port_libre` avance de 2 et les deux chaînes partent de nombres pairs (23310, 23410) : un candidat est toujours pair, `p + 1` toujours impair, et aucune copie ne prend jamais un impair pour candidat. Un verrou sur `p + 1` n'aurait donc jamais de vis-à-vis ; il serait sans effet, et sans test possible. À écrire en commentaire au-dessus de `port_libre`.
- **D2 — Pour chaque candidat `p`** : `exec {fd}>"$DOSSIER/port-$p.lock"` puis `flock -n "$fd"`. **Sous `set -euo pipefail` (`:11`), tout `flock -n`, toute ouverture et tout `grep -c` (code 1 quand le décompte est 0) se gardent par `if` ou `|| true`** : un échec nu arrêterait le test (le défaut même de l'issue). Candidat refusé (verrou pris ou écoute sur `p` ou `p + 1`) : relâcher le descripteur ouvert pour lui (`exec {fd}>&-`), `p=$((p + 2))`. Ouverture impossible (dossier squatté, droits) : message et `exit 2`, jamais en silence. **Boucle bornée** : au plus 50 candidats par appel, puis message et `exit 2` ; `command -v flock` en tête de la section (échec net, message et `exit 2`, si l'outil manque : sans cela, un `flock` absent, code 127, serait pris pour « port tenu » et la boucle tournerait jusqu'aux 600 s de l'enveloppe). `ss` contrôle `p` et, en largeur 2, `p + 1` ; le candidat est sauté si l'un écoute.
- **D3 — Dossier des verrous** : variable `KESH_RECETTE_TEST_VERROUS`, relue à chaque appel ; défaut `/tmp/kesh-recette-montee-test-$(id -u)` (`mkdir -p`, mode 700). Les fichiers de verrou **ne se retirent pas** (retirer un fichier dont le verrou vient d'être relâché rouvre la course) : à écrire en commentaire au-dessus de `port_libre`. Un verrou peut survivre quelques secondes à la sortie (les processus de fond du test, écoutes de 30 et 60 s, héritent du descripteur) : la copie suivante saute au port d'après, **sans effet sur le verdict** ; à écrire aussi en commentaire.
- **D4 — Étape 0 du développement** : relire que `exec 3>&1` / `3>&-` (`scripts/recette-montee.sh`, autour de `:317`, `:409`, `:423` à `4c0c4ecb7` à recontrôler) ne touchent que le descripteur 3 et que la relance `env -i … bash` (`:86-97`) ne ferme pas les descripteurs ≥ 10. Si la relecture contredit D1, **s'arrêter et le signaler**.
- **Écartées** : un verrou sur `p + 1` (sans effet, D1b) ; un verrou global qui refuse la seconde copie (un lancement rougit parce qu'un autre tourne : le défaut même) ; un verrou global bloquant (dépasse l'enveloppe de 600 s) ; des ports tirés par le système puis relâchés (course, et `PB + 1` doit suivre `PB`) ; garder `$(…)` et verrouiller après coup (fenêtre de course).
- **Simplification décidée à la fiche (premier recyclage de la 49-5).** La 49-5 a recyclé trois fois sur les **tests** du remède (tenants `flock` de fond, `kill`/`wait` sous `set -e`, PID parent de `flock`, `q`/`r` à pas 1 : V3-1 à V3-4). Cette fiche **n'écrit aucun processus de fond dans TP-1** : les verrous de test se tiennent par le shell principal lui-même (`exec {fd}>…; flock -n`) et se contrôlent par `flock -n <fichier> true`, qui **rouvre** le fichier (une description de fichier ouverte partagée ne conflit pas). V3-1 et V3-2 deviennent sans objet. Si le Project Lead préfère la conception à tenants de fond, la reprendre de la 49-5, remèdes V3-1 à V3-4 compris.

## Critères d'acceptation

1. **AC-1** — `port_libre` réserve chaque port par un verrou exclusif non bloquant pris dans le shell principal, gardé par `if` ; appelé directement aux deux sites (`:409`, `:410`) et rendant `PORT_RESERVE`. `git grep -n '\$(port_libre' -- scripts` est **vide** (témoin positif : `git grep -n 'port_libre' -- scripts` en rend les définitions et appels). Aucune garde n'est écrite dans le test : les appels directs sont couverts par TP-1 (i) et M5.
2. **AC-2** — seul `p` est verrouillé ; `p + 1` (largeur 2, pour `PB`) est contrôlé à `ss` avec `p`, et un écouteur sur `p + 1` fait sauter le candidat (le verrou de `p`, déjà pris, est relâché avant le candidat suivant). Le commentaire de `port_libre` dit pourquoi `p + 1` n'a pas de verrou (D1b). Gardé par le cas (v) d'AC-3 et la mutation M7 d'AC-4.
3. **AC-3 (TP-1, sans processus de fond)** — dans une section « ports » du test shell, chaque cas dans un dossier de verrous propre (`KESH_RECETTE_TEST_VERROUS="$WORK/verrous-tp1-<cas>" port_libre …`, affectation préfixée), sur des ports **distincts par cas**, hors de 23310 / 23410, attentes **relatives au port rendu** : (i) après l'appel, `flock -n <fichier du port rendu> true` **échoue** (verrou tenu par le shell principal) ; (ii) un second appel sur le même dossier et le même point de départ rend un port **différent et supérieur** (le port tenu est sauté) ; (iii) témoin positif : sur un port jamais réservé, `flock -n` réussit ; (iv) la variable est lue : deux dossiers distincts rendent le même port au départ, un seul dossier le saute ; (v) `p + 1` écouté : dans un sous-shell, `ports_a_l_ecoute` redéfinie pour rendre `p + 1` (aucun processus de fond), `port_libre <p> 2` rend un port **supérieur à `p`**, et `ports_a_l_ecoute` ne rendant rien, il rend `p` (témoin positif) . TP-1 ne touche jamais le dossier par défaut ni 23310 / 23410 : deux copies jouent TP-1 en même temps sans se voir. Le nettoyage reste celui de `fin_du_test` (`rm -rf "$WORK"` déjà en tête).
4. **AC-4 (mutations, rouge prouvé)** — M4 : `port_libre` sans verrou → TP-1 (i), (ii) **et** (iv) rouges ; M5 : l'ouverture et le `flock` enfermés dans un sous-shell **à l'intérieur** de `port_libre` (comme la 49-5) → TP-1 (i), (ii) **et** (iv) rouges (le port n'est plus tenu par le shell principal) ; M6 : `port_libre` ignore `KESH_RECETTE_TEST_VERROUS` → TP-1 (i) et (iv) rouges, (ii) reste vert (ses deux appels partagent alors le dossier par défaut) ; M7 : `ss` ne contrôle que `p`, non `p + 1` → TP-1 (v) rouge. Le motif de chaque mutation se lit sur le journal, exactement. Pas de « toucher le fichier » : l'enveloppe Rust relit le script à l'exécution, rien n'est compilé. Journaux des mutations dans un seul dossier, `kesh-gate-logs/e101/101-8/`.
5. **AC-5 (TP-2, deux copies en même temps)** — **une seule invocation**, prise comme la voie « Base et Rust » (`docs/agents-orchestration.md` § 5.1) : `flock /tmp/station-heavy.lock flock "$GATE_LOGS/.gate.lock" scripts/mem-guard.sh bash -c 'bash scripts/tests/recette-montee.test.sh > t6-copie1.log 2>&1 & bash scripts/tests/recette-montee.test.sh > t6-copie2.log 2>&1 & wait'` (deux copies dans **une** place de `mem-guard`). Chaque copie imprime au démarrage `PA`, `PB` et un horodatage, et un horodatage à la fin (lignes ajoutées au test par T2) : le journal `kesh-gate-logs/e101/101-8/tp2-deux-copies.log` **prouve le recouvrement** ; chaque copie rend « aucune assertion en échec » et 0, `PA` et `PB` distincts. **TP-2 rouge d'abord** : mêmes deux copies sur `4c0c4ecb7`, qui n'imprime pas `PA`/`PB` : le recouvrement se prouve alors par des `date` dans le `bash -c` extérieur, et le verdict par les journaux (au moins une copie sans résumé ou en échec) ; si deux tirages ne reproduisent pas, le dire au Dev Agent Record (le rouge reste porté par M4 et M5). Durée de chaque copie notée (lancé directement, le test n'a pas l'enveloppe de 600 s).
6. **AC-6 (documentation)** — `docs/testing.md` dit que deux copies simultanées prennent des ports distincts (verrou par port, shell principal), qu'une campagne de mutations peut en lancer plusieurs sans collision de ports, et nomme `KESH_RECETTE_TEST_VERROUS` ; la mention « une campagne de mutations les joue une à une » (à regreper : `git grep -n -iE 'deux copies|en même temps se g|mêmes ports' -- docs scripts CLAUDE.md`) est corrigée ou retirée ; elle ajoute que `KESH_RECETTE_TEST_VERROUS` ne s'exporte pas (elle ne sert qu'à TP-1, en affectation préfixée), et que l'enveloppe la retire. `docs/testing.md:720` porte aussi « avant la Story 49-1d […] il prenait 99 à 104 s » : historique daté et exact, **conservé et justifié au Dev Agent Record**. `docs/ci.md:117` ajoute `flock` (`util-linux`, présent sur `ubuntu-latest` et à la station) à la liste `python3`, `ss`, `jq`, `realpath`, `md5sum`, `timeout`, **et corrige dans le même patch** la valeur périmée de la même ligne (« 99 à 104 s sous nextest », « une à deux minutes à la suite ») sur les mesures de `docs/testing.md` (337 à 389 s, avec sa date). Greper les **valeurs** (`99 à 104`, `une à deux minutes`) sur tout le dépôt et traiter chaque site, ou le justifier au Dev Agent Record.
   - **Enveloppe** : `crates/kesh-db/tests/recette_montee_script.rs:27-31` retire déjà les `KESH_*` du test ; y ajouter `env_remove("KESH_RECETTE_TEST_VERROUS")` si elle ne le fait pas (une valeur héritée fragmenterait l'espace des verrous sans bruit) ; la preuve : la variable exportée à une valeur piège avant `cargo nextest run -E 'binary(recette_montee_script)'`, test vert, dossier piège vide.
7. **AC-7 (manuel)** — tâche « manuel » : la recette de montée est un outil de release, citée au manuel d'administration (`mise-a-jour-de-kesh.tex:232`, `:273`, `:294`) sans ses ports ni son test ; vérifier par `grep` (PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) qu'aucun manuel ne décrit ces ports ; le résultat s'écrit au Dev Agent Record. Aucune règle visible pour l'utilisateur ne change.

## Tâches

- [ ] **T0** — Étape 0 : relire D4 et regreper les ports et les sites cités à la base courante (AC-1).
- [ ] **T1** — TP-2 rouge (AC-5), journal `kesh-gate-logs/e101/101-8/tp2-rouge.log`. Commit `refs #1499`.
- [ ] **T2** — D1 à D3 : `port_libre`, sites `:409` / `:410`, commentaires (AC-1, AC-2) ; lignes du test imprimant `PA`, `PB` et les horodatages (AC-5) ; `env_remove` de l'enveloppe (AC-6).
- [ ] **T3** — TP-1 (AC-3), puis M4, M5, M6, M7 (AC-4), journaux `m4.log` à `m7.log` sous `kesh-gate-logs/e101/101-8/`.
- [ ] **T4** — TP-2 vert (AC-5).
- [ ] **T5** — Documentation (AC-6) et vérification du manuel (AC-7).
- [ ] **T6** — Gates : `shellcheck` au seuil de la CI (`scripts/shellcheck-scripts.sh`, `docs/testing.md`), `cargo fmt`/`clippy`, `cargo nextest run -E 'binary(recette_montee_script)'` ; gate complet au push. Le Dev Agent Record n'affirme que ce qui a tourné.

## Notes de développement

- `exec {fd}>"$f"` alloue un descripteur ≥ 10 qui n'existe que dans le shell qui l'a ouvert : d'où l'appel direct. **Ne pas toucher `scripts/recette-montee.sh`** (script de la release) : seul son test change.
- `grep` du test s'écrit `/usr/bin/grep` (alias de l'environnement) ; `ss -ltn` sous `pipefail` : jamais `… | grep -q` (voir le commentaire de `recette-montee.sh:149-150`).
- **Estimation** (reprise de la 49-5) : 2 h 30, dont au moins 6 × 6 min de temps machine. Lancer les temps machine tôt (TP-2 rouge, TP-2 vert, M4, M5, M6, M7). Gates lourds sous `scripts/mem-guard.sh` et le verrou `.gate.lock`.
- **Limite assumée** : un dossier de verrous squatté par un autre compte arrête le test avec un message (cas théorique sur la station).
- Notes de version (pour le CHANGELOG, assemblé à l'intégration) : outillage seul, sans effet pour l'utilisateur.

### Références

- `49-5-lot-c-reporte-1499.md` (sur `22b24fd55`), `49-1d-types-de-lignes-recette-montee.md:944` et `:1496-1502` ; `docs/testing.md` § *La recette de montée et de retour* ; `docs/agents-orchestration.md` § 5.1 ; #1499, #1547 (fermée).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-10 | Fiche rédigée (`bmad-create-story`) ; statut `ready-for-dev`. Validation à suivre. |
| 2026-12-10 | validation P1 (Opus) 0/0/2/7 ; remédiée |
| 2026-12-10 | validation P2 (Sonnet) 0/0/1/4 ; décision de Guy (garde statique retirée) ; remédiée |
