# Orchestration des agents — consignes communes et verrou de gate

Ce document porte les consignes que l'orchestrateur cite dans **chaque** prompt d'agent quand une epic
est menée en mode autonome, plusieurs stories en parallèle, chacune dans son worktree : agent de
fiche, de développement, lentille de revue, remédiateur. Elles ont été rodées sur les Epics 15, 26
et 27, et ne vivaient jusqu'au kickoff de l'Epic 28 que dans la mémoire de travail de
l'orchestrateur — c'est-à-dire hors de tout historique (perdues une fois dans `/tmp` au crash du
2026-10-09, reconstituées depuis le journal).

Elles **complètent** le `CLAUDE.md`, qui fait foi : en cas d'écart, c'est lui qui gagne, et l'écart
se corrige ici.

*(Versé au dépôt le 2026-10-13, Story 28-0 — action A8 de la rétrospective de l'Epic 15, B6 de celle
de l'Epic 26, Q5 de celle de l'Epic 27. Complété le 2026-10-23, Story 31-0 — action C2 de la
rétrospective de l'Epic 29 : les consignes que les prompts communs des Epics 29 et 30 portaient
hors du dépôt — défaut voisin, mots-clés de fermeture, recette visuelle, symétrique client,
privilèges de la base, lentilles sans fichier. Complété le 2026-10-24, rétrospective de l'Epic 31 :
écritures dans le worktree seulement (§ 2.1), prémisse vérifiée au code et remédiations de
l'orchestrateur (§ 3), lentilles sans redirection (§ 6), contrôle de fuite avant le push (§ 9).)*

**Conventions de ce document.** `<clé>` désigne la clé courte de la story (`281` pour la 28-1) ;
`<worktree>` le répertoire du worktree assigné ; `$GATE_LOGS` le répertoire **commun** des journaux
de gate et des rapports de lentille, placé **à côté** des worktrees et hors de toute cible cargo
(sur la station de dev : `kesh-gate-logs/`, voisin de `kesh/` et des `kesh-<clé>/`).

---

## 1. Autonomie et registre des choix

1. **Aucune question** à Guy ni à l'orchestrateur en cours de travail : trancher, puis écrire le
   choix au registre de l'epic, `_bmad-output/implementation-artifacts/epic-<N>-choix-autonomes.md`
   — contexte, option retenue, alternatives écartées, réversibilité —, numéroté `C-<story>-<k>`.
2. **Le registre se met à jour par UNION**, jamais par écrasement : chaque branche y ajoute ses
   entrées, et la fusion réunit celles de `main` et de la branche. Un numéro en doublon se
   **renumérote**, il ne s'écrase pas. La même règle vaut pour `sprint-status.yaml`.
3. **Le rapport final** de l'agent porte : les commits produits, les gates **réellement exécutés**
   avec leurs chiffres, les choix consignés, et les actions **demandées** à l'orchestrateur (push,
   PR avec ses mots-clés `closes`/`refs`, issues à ouvrir).

## 2. Interdits absolus

Sauf autorisation écrite dans le prompt de l'agent :

- `git push`, et toute commande `gh` qui **écrit** (`pr`, `merge`, `issue create|edit|close`,
  `comment`) ;
- `scripts/prepare-release.sh`, `git tag`, `cargo publish` ;
- `git checkout`, `switch`, `reset --hard`, `rebase` **hors du worktree assigné** ;
- `docker restart`, `stop` ou `compose down` du MariaDB de dev partagé : son datadir est en tmpfs
  (cf. `docs/testing.md` § *Base de dev jetable*), l'arrêter **efface les bases de tous les
  agents** ;
- créer le conteneur de dev ailleurs que **depuis le dépôt principal** (l'orchestrateur seul le
  recrée, ci-dessous) : son montage `./scripts/mariadb-init` est relatif au répertoire de
  lancement, et un worktree supprimé laisse un montage vide (cf. `docs/testing.md` § *Base de dev
  jetable*, point 1 ; prévention : #699) ;
- **toute recréation du conteneur par un agent** — `docker compose … up -d --force-recreate
  mariadb` compris, même depuis le dépôt principal : elle efface les bases de tous les agents ;
  seul l'orchestrateur la fait, hors gate ;
- tout **`GRANT` ou `REVOKE` manuel** sur le MariaDB de dev partagé : un droit manquant se signale
  à l'orchestrateur. C'est ce geste, répété sans trace, qui a masqué douze jours un montage vide
  (2026-10-11 → 2026-10-23) et rendu vertes des sondes qui exigeaient un privilège absent de la
  production (§ 6.1) ;
- `pkill` ou `killall` à motif large — cf. § 4.

Le push, les PR, les merges et les issues reviennent à l'orchestrateur ; l'agent les **demande**. Seule
exception, quand le prompt l'écrit : le push de **sa seule branche `story/…`**, à chaque étape (§ 8.1).

### 2.1 Écrire dans son worktree, et nulle part ailleurs

Sans exception, pour tout agent :

- **Toute destination d'écriture est un chemin absolu** sous le worktree assigné ou sous `$GATE_LOGS`
  — `-o`, `>`, `cp`, `mv`, `tee` compris. Jamais de chemin relatif pour une écriture.
- **Chaîner par `&&`, jamais par `;`**, après un `cd` ou un `mkdir` : `cd X && commande`.
- **Une commande préalable refusée** (par les permissions ou en échec) **arrête l'agent** : il ne
  poursuit pas « ailleurs », il le signale dans son rapport.
- **Un sous-dossier de travail temporaire par agent**, au nom de sa clé (`<dossier temporaire>/<clé>/`),
  créé au départ : scripts de mutation, extraits et sorties y vont tous, jamais à la racine du
  dossier que les agents d'une même session partagent. *(Motif : deux collisions le 2026-12-29, dont
  un script de mutation du même nom écrit par deux agents.)*
- **Le dépôt principal est en lecture seule** pour tout agent ; ses fichiers non versionnés (`.env`,
  `target/`…) n'ont pas de copie.
- **Un agent de fiche n'exécute ni `docker`, ni `docker compose`, ni `curl`** : il établit au code et
  à la lecture ; ce qui doit être essayé se prescrit au développement.

*(Incident du 2026-10-24, Story 31-4 : l'agent de fiche a voulu essayer `docker compose config` dans
un dossier jeté ; son `mkdir` a été refusé, son `cd` a échoué, et ses `curl -o` ont écrit dans le
dépôt principal — `docker-compose.yml` écrasé, restauré par git, et `.env`, non versionné, **perdu**.
Ces règles vivaient depuis dans les prompts communs, hors dépôt ; versées à la rétrospective de
l'Epic 31.)*

⛔ **Interdire l'écriture ne suffit pas : il faut nommer les commandes qui écrivent.** Une lentille à
qui l'on avait dit « n'écris aucun fichier » a lancé `scripts/prepare-release.sh`, qui a bumpé les
dix crates (cf. `CLAUDE.md` § *Une passe qui ne déclare pas ses axes exercés…*). Une autre a
exécuté un script `python3` en lecture seule malgré l'interdit d'exécuter (Epic 27) : le prompt
d'une lentille nomme `python3` parmi les interdits.

## 3. Processus

Le `CLAUDE.md` **tel qu'écrit** : boucles `validate` et `review` jusqu'à 0 MEDIUM+ ou 8 passes ;
Sonnet ↔ Opus pour les passes complètes, Haiku pour la passe ciblée seulement ; gate complet **et**
E2E complet au **dernier commit de code** ; ne déclarer que ce qui a tourné ; recompter les
décomptes ; greper le symptôme — la **valeur** — après chaque patch ; un commit par étape BMAD,
messages `refs #N`.

- **Ne jamais réécrire l'entrée d'une passe passée** en propageant un décompte : un compte rendu de
  passe est un relevé daté, il se corrige quand il était faux **à sa date** — et alors par une
  annotation datée —, jamais pour le mettre à jour. *(Epic 27 : une propagation a réécrit l'entrée
  P3 d'un Change Log, qui disait juste à sa date, tout en oubliant la note vivante qu'elle devait
  mettre à jour.)*
- **Une passe dont le résultat n'est pas écrit dans la fiche n'a pas eu lieu**, même si son prompt
  est versionné : elle ne compte pas dans la boucle.
- **Une boucle ne se clôt que sur une passe à 0 MEDIUM+**, même remédié hors production
  (`CLAUDE.md` § *La passe ciblée*, décision du 2026-10-23).
- **Périmètre minimal dès la fiche — le défaut voisin.** Un défaut découvert en écrivant une fiche
  ou en développant, hors de la story, **ne s'intègre que si sa correction est mécanique** ; sinon
  l'agent **demande l'issue** dans son rapport, et l'orchestrateur l'ouvre — même si elle fait
  remonter le compte (`CLAUDE.md` § *Priorités des défauts*, « on trace toujours »). *(Rétrospective
  de l'Epic 28, action B3 : deux élargissements révisés le jour même.)*
- **Messages de commit** : `refs #N` seulement ; ni `closes`, ni `fixes`, ni `resolves`, même en
  prose ou au futur, ni « validation close » — écrire « validation terminée » (`CLAUDE.md` § *Commits
  qui adressent une issue*).
- **Recette visuelle** : captures d'écran, thème clair seulement, de tout contrôle visible touché
  (`CLAUDE.md` § *Recette visuelle*).
- **Le symétrique existe peut-être déjà.** Avant d'écrire une fonction côté fournisseur, chercher
  son symétrique côté client (`grep -rn` sur le nom client), et inversement ; le réutiliser ou le
  généraliser (règle DRY). *(Epic 30.)*
- **Une règle qui écarte une candidate se relit sur ce qui prend sa place** — une autre facture,
  une règle d'affectation : sinon on fabrique un faux rattachement muet. *(Story 29-6.)*
- **La prémisse d'un finding, d'un arbitrage ou d'un signalement se vérifie au code avant d'être
  appliquée** — même pour un LOW, même quand c'est l'orchestrateur qui remédie, et dans la source
  d'une dépendance s'il le faut ; l'arbitrage cite la ligne lue. **La remédiation de l'orchestrateur
  passe ensuite sous une passe ciblée, comme une autre.** *(Rétrospectives des Epics 30, action A3,
  et 31, § 4.1 : une entrée `files/` retirée sur la foi d'un LOW sans lire `zip-2.4.2` a produit un
  HIGH ; trois autres remédiations de l'orchestrateur ont produit le défaut suivant.)*

## 4. Travail parallèle : base, port, cible, processus

1. **Une base et un port par worktree.** Bases `kesh_<clé>` et `kesh_e2e_<clé>`, créées par l'agent,
   migrées depuis **les migrations du worktree** (`sqlx migrate run --source
   crates/kesh-db/migrations`), seedées par `scripts/seed-dev-db.sql` ; port `KESH_PORT` attribué
   par l'orchestrateur. `DATABASE_URL` en variable d'environnement, **jamais** dans un `.env`
   commité. Le conteneur MariaDB, lui, est **partagé** : un agent ne le crée, ne le recrée ni ne
   le redémarre, et n'y pose aucun `GRANT`/`REVOKE` (§ 2) ; si le garde des droits
   (`scripts/check-dev-grants.sh`, lancé par `test-fast.sh`) rougit, l'agent le **signale** à
   l'orchestrateur au lieu de contourner.
2. **Recette E2E** : celle de `docs/testing.md` § *Prérequis Playwright local*, **à la lettre** —
   `KESH_COOKIE_SECURE=false`, `KESH_HOST=127.0.0.1`, `KESH_TEST_MODE=true` des deux côtés,
   `PLAYWRIGHT_HOST_PLATFORM_OVERRIDE=ubuntu24.04-x64`, `KESH_BACKEND_URL` sur le port attribué,
   `KESH_INBOX_DIR`, `KESH_DOCUMENTS_DIR`, les quatre `KESH_SMTP_*`, et `KESH_ADMIN_BACKUP_DIR` vers
   un répertoire inscriptible (son défaut `/data/backup` ne l'est pas hors Docker). Un montage
   reconstitué de tête rend 18 échecs au lieu de la baseline. ⚠️ **Des dossiers propres au worktree
   (`/tmp/kesh-e2e-<clé>/…`) se passent au backend ET au runner** : le runner lit `KESH_INBOX_DIR`
   et `KESH_DOCUMENTS_DIR` (`frontend/tests/e2e/helpers/inbox.ts`), avec pour défaut
   `/tmp/kesh-e2e/{inbox,documents}` — ceux de la recette ; s'il ne les reçoit pas, les specs qui
   déposent ou lisent un fichier visent un autre dossier que le backend et rougissent hors baseline
   (constaté à la Story 31-5 : quatre échecs).
3. **Une cible cargo par worktree** : `CARGO_TARGET_DIR=<worktree>/target`. Une cible partagée mêle
   les binaires de plusieurs branches (incident C82, Epic 15).
4. **Attendre le backend** en interrogeant `http://127.0.0.1:<port>/health` en boucle, avec délai ;
   identifier son processus par son **PID**, ou par un motif qui contient le port — jamais
   `pgrep kesh-api` nu.
5. **Tuer par PID uniquement.** Un `pkill -f kesh-api` a tué les backends des autres agents ; il tue
   aussi le shell appelant, dont la ligne de commande contient la chaîne cherchée.
6. **`node_modules` d'un nouveau worktree** : `cp -al` depuis le dépôt principal. Un lien
   symbolique casse Vitest.

## 5. Le verrou de gate — les gates lourds passent un par un

**Règle** : tout travail **lourd** s'exécute sous un verrou exclusif commun à tous les worktrees :

```sh
flock "$GATE_LOGS/.gate.lock" scripts/test-fast.sh
flock "$GATE_LOGS/.gate.lock" bash -c 'cmd1 && cmd2'     # plusieurs commandes
flock "$GATE_LOGS/.gate.lock" scripts/gate-ci.sh kesh_ci_<clé>   # la suite comme la CI
flock "$GATE_LOGS/.gate.lock" scripts/mem-guard.sh scripts/recette-montee.sh …   # montée et retour
```

Sont lourds : `scripts/test-fast.sh` complet, `cargo build --workspace`, Vitest complet, E2E
Playwright complet, une campagne de mutations, le `make` des manuels. Hors `test-fast.sh` (qui l'est
déjà), ils passent aussi sous `scripts/mem-guard.sh`. Le **backend E2E** se lance **dans** le verrou
et s'arrête — par PID — **avant** de le relâcher. Restent hors verrou : `cargo fmt`, `cargo clippy`
et les gates ciblés `cargo nextest run -E 'binary(x)'`.

**Pourquoi.** Le plafond de `mem-guard.sh` choisit le mort à l'intérieur d'**un** gate ; il ne borne
pas la **somme** de plusieurs. Le 2026-10-11 à 01:40, trois agents en gate simultané ont saturé la
tranche utilisateur, et `systemd-oomd` a tué la session — GNOME Shell compris (cf. `CLAUDE.md`
§ *Plafonds mémoire*). Depuis la pose du verrou, sur toute la reprise de l'Epic 26 puis tout l'Epic
27, trois stories actives à la fois : **aucun OOM**.

⚠️ Le verrou sérialise les gates, il ne les rend pas plus courts : une file de trois gates complets
attend. C'est le prix, et il est bas devant une session perdue.

### 5.1 Trois voies de verrou (depuis le 2026-11-11)

Décision de Guy du 2026-11-11 (« tu peux augmenter un peu le parallélisme »), appliquée sur tout
l'Epic 34 et l'intégration de la 0.17.6. Le travail lourd passe par **une commande par prise**, dans
l'une de trois voies :

| Voie | Ce qui y passe | Prise |
|---|---|---|
| **Base et Rust** | tout ce qui lance des tests contre MariaDB ou un backend : `scripts/test-fast.sh`, `scripts/gate-ci.sh`, `cargo nextest` / `cargo test`, mutations Rust, **E2E** (backend lancé dans la prise, descripteurs de verrou fermés, arrêté par son PID), `docker run` d'une image Kesh, recettes de montée | `flock /tmp/station-heavy.lock flock "$GATE_LOGS/.gate.lock" scripts/mem-guard.sh <commande>` |
| **Frontend et manuels** | sans base ni cargo : `npm run check`, `lint-i18n-ownership`, `test:unit` (ou un Vitest ciblé), `npm run build`, `make` des manuels, mutations frontend | `flock "$GATE_LOGS/.gate-front.lock" scripts/mem-guard.sh <commande>` |
| **Compilation seule** | ce qui ne touche pas MariaDB : `cargo build`, `cargo check`, `cargo clippy`, `cargo fmt` | **aucun verrou** : `scripts/mem-guard.sh <commande>` seul |

Les deux premières voies tournent ensemble ; `mem-guard` borne la station à trois exécutions de 8 Go,
si bien qu'une place reste libre pour une recette ou une mesure. `npm run build`, qui précède l'E2E,
passe par la voie frontend ; l'E2E lui-même reste dans la voie base. On lance `free -g` avant chaque
étape lourde, et on ne garde jamais une prise entre deux commandes.

### 5.2 Les fichiers que partagent des stories parallèles (C3)

Des stories développées en parallèle, chacune dans son worktree, écrivent dans les **mêmes fichiers**.
Chacune n'y écrit que **sa part** ; l'intégration les réunit, et c'est là que naissent les défauts.
Règles, tirées de l'intégration de la 0.17.6 :

- **`CHANGELOG.md`** : chaque story ajoute **une entrée** à la section `## [x.y.z] — Non publié`, sous
  *Ajouté*, *Modifié* ou *Corrigé* (jamais « Changé »). L'intégration garde **une seule section**,
  ces trois rubriques dans cet ordre, une entrée par story, l'avertissement de sauvegarde en tête —
  et relit la section après chaque résolution : une résolution de conflit peut **souder** deux
  lignes en une sans que rien ne rougisse (revue P1 de la 0.17.6, A-1).
- **`sprint-status.yaml`** : chaque story à son état **le plus avancé** ; une ligne `last_updated`
  neuve en tête, les anciennes gardées.
- **Registres de choix** (`e34-choix-autonomes-<clé>.md`) : mis à jour **par union**, jamais par
  écrasement ; un numéro en double se renumérote.
- **Compteurs de gardes** (`sitesTotal`, `CANDIDATES_ATTENDUES`, `conforme`, `CLES_RELEVEES`, point
  (vi) d'`audit_route_registry.rs`, tableau d'audit des migrations) : **recomptés depuis la source**
  après chaque fusion — valeur posée à zéro, garde lancée, valeur lue —, **jamais additionnés** de
  confiance. Une assertion fusionnée **sans conflit** peut être fausse après la fusion.
- **Notes et numéros partagés** (notes de bas de page d'`api-external.md`, numéros de migration) :
  deux stories peuvent prendre le même ; l'intégration renumérote et suit **tous** les renvois
  (`git grep` de la valeur), y compris dans les branches à venir.
- **PDF des manuels** : en conflit, garder l'un des deux sans valeur et les **régénérer à l'étape
  finale** ; seuls les `.tex` se fusionnent (maîtres et fichiers de chapitre de
  `docs/manual/fr/chapitres/` ; un report depuis un monolithe suit `docs/manual/README.md`).
- Chaque résolution non triviale s'écrit au journal de l'intégration (`kesh-gate-logs/<clé>/fusions.md`).

## 6. Lentilles de revue

- **Lecture seule** : aucune commande qui écrit, compile ou exécute, sauf mention contraire du
  prompt.
- **Rapport hors de toute cible cargo** : `$GATE_LOGS/<clé>-<validate|review>-p<n>-<R|F|B|E|A>.md`.
  **Jamais sous `target/`**, qu'un `cargo clean` efface — les rapports P1 de la 15-6c ont été perdus
  ainsi le 2026-10-09.
- Le rapport liste les **axes exercés et ceux qui ne l'ont pas été** ; toute affirmation de présence
  ou d'absence s'appuie sur une sortie `grep -nF` copiée.
- **Haiku** : ses MEDIUM qui reprochent au code **l'absence d'un livrable prescrit par la fiche**
  sont présumés **erreur de catégorie** — le livrable n'est pas encore écrit, ce n'est pas un défaut
  — et se vérifient au `grep -nF` avant tout patch. Quatre occurrences sur les Epics 15 et 27, toutes
  fausses. Vérifier un finding Haiku, c'est vérifier aussi **son remède**.
- **Aucun fichier hors du rapport.** Une lentille ne crée aucun fichier temporaire : elle compare
  par une commande enchaînée (pipe) et lit les PDF vers la sortie standard seulement —
  `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`. **Aucune redirection** (`>`, `>>`, `tee`), pas même
  vers un fichier « jetable », et aucun fichier dans le scratchpad : un fichier créé par erreur se
  déclare au rapport, il ne se supprime pas (supprimer, c'est écrire). *(Epic 29 : des lentilles ont
  écrit des fichiers `pdftotext` et retouché leur rapport par `sed`. Epic 31 : un `.noop` de 270 Ko
  créé par redirection dans `$GATE_LOGS`, un `sub.txt` dans le scratchpad.)*

### 6.1 Un test ne dépend d'aucun privilège que la production n'a pas

Un test ne lit **jamais** `information_schema.INNODB_TRX` ni `INNODB_LOCKS` : ces tables exigent le
privilège `PROCESS`, que l'utilisateur `kesh` du fichier versionné
`scripts/mariadb-init/01-dev-grants.sql` n'a pas. Pour observer une attente de verrou, employer les
sondes existantes : `sonde_verrou_nowait` (`crates/kesh-db/src/test_fixtures.rs`) ou
`attendre_une_requete_en_cours` (requête en cours dans `PROCESSLIST`, visible sans privilège pour
ses propres connexions). *(Rencontré deux fois, Stories 29-4 et 29-8 : ces sondes passaient en local
parce que des `GRANT` posés à la main donnaient au conteneur de dev plus de droits que le fichier
versionné.)* Depuis la Story 31-2 (action C3 de la rétrospective de l'Epic 29), l'écart est
**signalé** : `scripts/check-dev-grants.sh`, lancé par `test-fast.sh`, compare les droits réels de
`kesh` à ceux du fichier et s'arrête sur tout droit en plus ou en moins ; la CI emploie elle aussi
`kesh` avec ce même fichier. Ce garde a **trois angles morts**, écrits dans son en-tête et dans
`docs/testing.md` § *Base de dev jetable* : les droits du rôle `PUBLIC`, un compte posé pour un autre
hôte que `%` (il lit par le socket, le gate se connecte en TCP), et la règle « conteneur créé depuis le
dépôt principal », qu'il ne vérifie pas. Plus généralement, un réglage ou un droit
posé ailleurs que dans le chemin réel de la production ne prouve rien : la 29-4 voulait épingler un
réglage de session dans `create_pool`, que la production n'appelle jamais (#669).

## 7. Édition du code et mutations

- **Le code s'édite par l'outil d'édition, jamais par substitution de motifs** : ni `perl -pi`, ni
  `sed -i`, ni script `python3` de remplacement sur un fichier source. Sur l'Epic 27, un seul `\|`
  mal échappé dans un `perl` a inséré du texte en tête de **chaque ligne** d'un composant Svelte.
  Les scripts restent permis pour les artefacts de `_bmad-output/` quand l'outil d'édition ne
  convient pas, et pour les mutations.
- **Mutations** : motif vérifié **unique** avant toute écriture ; restauration par
  `git checkout -- <fichier>` **puis `touch <fichier>`** avant le gate suivant. Cargo compare des
  dates, pas des contenus : une source restaurée depuis une copie faite **avant** le build muté
  (`cp f f.bak … mv f.bak f`) est juste mais plus ancienne que le binaire, qui n'est pas
  recompilé — le gate suivant mesure alors la mutation, pas le code (revue P1 de la 25-4-b1 : un
  gate complet perdu, `git diff HEAD` vide). Un rouge qui reproduit le message d'une mutation
  récente se diagnostique d'abord par les dates.

## 8. Reprise après un crash

Quand la machine tombe (coupure, mémoire saturée, session perdue), les agents meurent sans prévenir et leurs processus
peuvent survivre sans parent. Du travail reste non commité dans des worktrees ; des exécutions de tests orphelines tiennent
le verrou de gate ; un agent qui avait rendu la main « en attendant ses gates » ne reprendra jamais de lui-même.

### 8.1 Les consignes qui évitent la perte

- **Un agent commite à chaque étape franchie** : test rouge, correctif vert, remédiation — et pas seulement quand il
  fait une pause. Un commit par étape (`CLAUDE.md` § *Commits, branches et push*) est aussi la sauvegarde du travail.
- **Un agent pousse sa seule branche `story/…` à chaque étape**, pour que le travail survive à la perte de la machine.
  C'est la seule exception à l'interdit de `git push` du § 2, et elle est écrite dans le prompt de l'agent. **Jamais** une
  branche d'epic, `main` ni un tag : ceux-là restent à l'orchestrateur.
- **Quand un agent rend la main avec un travail de fond en cours**, l'orchestrateur arme lui-même une attente sur sa fin
  (une surveillance du processus ou du journal de gate) : un agent rendu à l'orchestrateur ne reviendra pas seul.

### 8.2 La procédure de reprise

Dans cet ordre, **avant de commiter quoi que ce soit** :

1. **Lister les worktrees et leur état** : `git worktree list`, puis `git -C <worktree> status --short` pour chacun.
   Noter, pour chaque worktree, ce qui est modifié, non suivi, et le dernier commit.
2. **Chercher les processus orphelins** : les processus de test, de build ou de backend dont le répertoire de travail est
   un worktree (`ls -l /proc/<pid>/cwd`, ou `lsof -a -d cwd` sur la liste des processus `cargo`, `nextest`, `node`,
   `kesh-api`). Les identifier **par leur répertoire de travail et leur PID**, et les arrêter **par PID** (§ 4.5), jamais
   par motif.
3. **Chercher les verrous tenus** : `$GATE_LOGS/.gate.lock`, `$GATE_LOGS/.gate-front.lock` et le verrou commun de la
   station (`fuser` ou `lsof` sur chaque fichier de verrou). Un verrou tenu par un processus orphelin se libère en
   arrêtant ce processus, non en supprimant le fichier.
4. **Contrôler qu'aucune mutation n'est restée** : une campagne de mutations interrompue laisse du code volontairement
   faux dans l'arbre. Comparer le `git diff` de chaque worktree au Dev Agent Record de la story (ce que l'agent a déclaré
   avoir écrit) ; tout écart, surtout dans du code de production, se traite comme une mutation oubliée (§ 7 : restaurer
   par `git checkout -- <fichier>` puis `touch <fichier>`).
5. **Commiter seulement ensuite**, ce qui est établi légitime, par étapes lisibles.
6. **Remettre la base de gate à zéro** si un gate était en cours, puis **relancer** les agents et les gates interrompus,
   en relisant d'abord leurs journaux : un gate rouge laissé par le crash se lit avant d'être rejoué.

### 8.3 Pistes pour faire tourner beaucoup d'agents sur une station modeste

Conseils de contributeurs, à éprouver avant de les adopter ; ce ne sont pas des règles :

- **Une cible cargo par worktree**, avec `CARGO_INCREMENTAL=0` pour que la cible ne grossisse pas à chaque recompilation.
- **`CARGO_BUILD_JOBS` hérité de l'environnement écrase `jobs` de `.cargo/config.toml`** : deux gates parallèles peuvent
  alors saturer la mémoire. Vérifier que la variable n'est pas posée dans le shell qui lance un gate.
- **Une file des travaux lourds en deux voies** (§ 5.1), pour que la somme des gates reste sous le plafond mémoire.
- **Un serveur MariaDB de test par place** plutôt qu'un conteneur partagé, quand la station le permet.
- **`--innodb-undo-tablespaces=4 --innodb-undo-log-truncate=ON`** au démarrage de MariaDB : sans ces options, `ibdata1`
  grossit sans jamais rétrécir. Changer ces options oblige à recréer le conteneur de dev (réservé à l'orchestrateur, § 2).
- **Des gardes de fond** qui surveillent le disque, le tmpfs et la taille de `ibdata1`, pour arrêter les travaux avant la
  saturation plutôt qu'après.
- **Les mutations hors du dépôt** : jouer une mutation sur une copie du fichier hors de l'arbre de travail, plutôt que
  dans l'arbre lui-même, pour qu'un crash ne laisse pas de code muté parmi le travail à commiter.

## 9. Données réelles

Le dépôt et ses issues sont **publics**. Rien d'un relevé ou d'une pièce réelle de l'utilisateur —
IBAN, numéro de compte, solde, ligne de transaction, ni même un agrégat qui en dérive — n'entre
dans le dépôt, un commit, une issue, une fiche, un registre ou un prompt versionné. Les fixtures
sont **synthétiques**, posées **avant** le premier diagnostic sur un fichier réel ; un contrôle sur
le fichier réel se fait en local et se rapporte en « conforme » ou « non conforme », sans chiffre.
Les journaux de `$GATE_LOGS` peuvent contenir de tels agrégats : ils ne se versent jamais au dépôt.

**Le contrôle de fuite précède tout push** : l'orchestrateur cherche dans le diff de la branche les
valeurs réelles qu'il connaît (IBAN, numéros de compte) **avant** `git push`, non après l'ouverture de
la PR. *(Epic 31 : la PR #703 a été poussée avant le contrôle ; les IBAN du diff étaient des exemples
SIX, déjà présents sur `main` — aucune fuite, mais l'ordre était le mauvais.)*
